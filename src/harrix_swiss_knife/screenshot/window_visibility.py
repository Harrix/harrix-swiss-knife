"""Hide and restore application Windows during screenshot capture."""

from __future__ import annotations

import sys
from dataclasses import dataclass, replace
from typing import TYPE_CHECKING, Literal

from PySide6.QtCore import Qt, QTimer
from PySide6.QtWidgets import QApplication, QDialog, QMessageBox, QWidget
from shiboken6 import isValid

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

if sys.platform == "win32":
    import ctypes

HSK_SCREENSHOT_UI_PROP = "hsk_screenshot_ui"

ConcealMode = Literal["hide", "opacity"]

_HWND_TOPMOST = -1
_HWND_NOTOPMOST = -2
_SWP_NOSIZE = 0x0001
_SWP_NOMOVE = 0x0002
_SWP_SHOWWINDOW = 0x0040
_ASFW_ANY = -1
_GWL_EXSTYLE = -20
_WS_EX_TRANSPARENT = 0x00000020
_WS_EX_LAYERED = 0x00080000
_POINTER_BYTES_64 = 8
_REPIN_MODAL_DELAYS_MS = (0, 50)
PREVIEW_FOREGROUND_DELAYS_MS = (0, 50, 150)
_MAX_POPUP_CLOSE = 8
_MAX_POPUP_DEFER_ATTEMPTS = 3


@dataclass(frozen=True)
class ConcealedWindow:
    """State needed to restore a window after screenshot capture."""

    widget: QWidget
    mode: ConcealMode
    opacity: float = 1.0
    modality: Qt.WindowModality = Qt.WindowModality.NonModal
    transparent_for_mouse: bool = False
    was_active: bool = False
    stay_on_top: bool = False


@dataclass(frozen=True)
class SuspendedModal:
    """Modality snapshot so a leftover dialog cannot block region drawing."""

    widget: QWidget
    modality: Qt.WindowModality
    transparent_for_mouse: bool


def bring_window_to_foreground(
    widget: QWidget,
    *,
    delays_ms: tuple[int, ...] | None = None,
    keep_topmost: bool = False,
) -> None:
    """Raise `widget` now and again after Windows focus races.

    Args:

    - `widget` (`QWidget`): Window that should stay in front.
    - `delays_ms` (`tuple[int, ...] | None`): Extra pin delays. Defaults to
      `_REPIN_MODAL_DELAYS_MS`. Pass `()` to raise once without a timer.
    - `keep_topmost` (`bool`): If `True`, leave the HWND topmost after activation
      (screenshot overlay). Defaults to `False`.

    """
    _bring_to_foreground(widget, keep_topmost=keep_topmost)
    if delays_ms is None:
        delays_ms = _REPIN_MODAL_DELAYS_MS
    if delays_ms:
        _schedule_foreground(widget, delays_ms=delays_ms, keep_topmost=keep_topmost)


def claim_screenshot_keyboard(
    widget: QWidget,
    *,
    surfaces: Sequence[QWidget] | None = None,
) -> None:
    """Focus `widget` and grab the keyboard so Escape reaches screenshot UI.

    Region overlay and arrange dialogs are `Tool` Windows. On Windows they often
    stay behind the previous foreground window (for example a live Result
    `exec()` dialog), so Escape and clicks never arrive unless we pin the
    overlay surfaces topmost for the whole selection and take a keyboard grab.

    Args:

    - `widget` (`QWidget`): Overlay or arrange dialog that must receive Escape.
    - `surfaces` (`Sequence[QWidget] | None`): Extra fullscreen panes that must
      stay above concealed app Windows for mouse hit-testing.

    """
    widget.setFocusPolicy(Qt.FocusPolicy.StrongFocus)
    pin_screenshot_surfaces_topmost((widget, *(surfaces or ())))
    bring_window_to_foreground(widget, delays_ms=(), keep_topmost=True)
    widget.setFocus(Qt.FocusReason.ActiveWindowFocusReason)
    widget.grabKeyboard()


def close_active_popups() -> bool:
    """Close open menus and drop their mouse grab.

    A capture hotkey can fire while a menu popup owns the mouse. The region
    overlay then never receives clicks, so selection looks frozen.

    Returns:

    - `bool`: `True` when at least one popup was closed. The caller must return
      and retry after that popup loop unwinds.

    """
    app = QApplication.instance()
    if app is None:
        return False

    closed = False
    for _ in range(_MAX_POPUP_CLOSE):
        popup = app.activePopupWidget()
        if popup is None or not isValid(popup) or is_screenshot_ui(popup):
            break
        popup.close()
        closed = True
        app.processEvents()
    _release_foreign_input_grab()
    return closed


def defer_until_popups_close(retry: Callable[[], None], *, attempt: int) -> bool:
    """Close an open menu and run `retry` on the next event-loop turn.

    Returns:

    - `bool`: `True` when `retry` was scheduled and the caller must return now.

    """
    if attempt >= _MAX_POPUP_DEFER_ATTEMPTS:
        close_active_popups()
        return False
    if not close_active_popups():
        return False
    QTimer.singleShot(0, retry)
    return True


def has_visible_modal_dialog() -> bool:
    """Return whether a visible app modal dialog should stay in the screenshot.

    When capture runs with `hide_app=True`, a modal such as Finance Balance check
    would vanish and drop out of the snap list, so hover highlights the owner
    window instead. ShareX keeps that dialog visible.

    Returns:

    - `bool`: `True` when a non-screenshot modal dialog is on screen.

    """
    app = QApplication.instance()
    if app is None:
        return False
    modal = app.activeModalWidget()
    if modal is not None and modal.isVisible() and not is_screenshot_ui(modal):
        return True
    return any(
        widget.isVisible() and not is_screenshot_ui(widget) and _is_modal_dialog(widget)
        for widget in app.topLevelWidgets()
    )


def hide_app_windows() -> list[ConcealedWindow]:
    """Conceal visible top-level application Windows except screenshot UI.

    Modal dialogs are faded with opacity `0` instead of `hide()`, because
    hiding a modal `QDialog` ends its `exec()` loop as Rejected (e.g. Fill
    with AI source dialog while capturing a screenshot).

    When any modal dialog is visible, every other visible top-level window is
    also faded (not `hide()` / `show()`). `hide()` of a sibling such as
    Fitness, then `show()` after capture, often puts that window above a
    still-living `WindowModal` `QMessageBox`, which then blocks clicks while
    staying invisible.

    Modality is also set to NonModal and mouse events are ignored on faded
    dialogs. Note: Qt does not fully drop ApplicationModal blocking for a
    window that stays visible, so screenshot UI must still present itself as
    ApplicationModal on top (see `capture._capture_loop`).

    Returns:

    - `list[ConcealedWindow]`: Windows that were concealed and should be restored.

    """
    app = QApplication.instance()
    if app is None:
        return []

    # Finish table/list edits before focus moves to the overlay and before
    # processEvents can rebuild day-header proxies mid-closeEditor.
    from harrix_swiss_knife.apps.common.ui_helpers import end_open_item_view_editing  # noqa: PLC0415

    end_open_item_view_editing()

    candidates = [widget for widget in app.topLevelWidgets() if widget.isVisible() and not is_screenshot_ui(widget)]
    opacity_targets = _opacity_conceal_targets(candidates)
    active = _active_top_level()

    concealed: list[ConcealedWindow] = []
    for widget in candidates:
        was_active = widget is active
        stay_on_top = _has_stay_on_top(widget)
        if widget in opacity_targets:
            concealed.append(
                replace(_conceal_with_opacity(widget), was_active=was_active, stay_on_top=stay_on_top),
            )
        else:
            widget.hide()
            concealed.append(ConcealedWindow(widget, "hide", was_active=was_active, stay_on_top=stay_on_top))

    QApplication.processEvents()
    return concealed


def is_screenshot_ui(widget: QWidget) -> bool:
    """Return whether the widget belongs to the screenshot capture UI."""
    return bool(widget.property(HSK_SCREENSHOT_UI_PROP))


def mark_screenshot_ui(widget: QWidget) -> None:
    """Mark a widget so it is not hidden with the rest of the application."""
    widget.setProperty(HSK_SCREENSHOT_UI_PROP, True)  # noqa: FBT003


def pin_screenshot_surfaces_topmost(widgets: Sequence[QWidget]) -> None:
    """Keep screenshot overlay HWNDs above faded Result / tracker dialogs.

    `claim_screenshot_keyboard` used to flash `HWND_TOPMOST` then clear it with
    `HWND_NOTOPMOST` so `SetForegroundWindow` could run. That left Tool panes
    under a still-mapped Result HWND, which swallowed clicks so region drawing
    looked frozen. Pin and keep topmost for the whole overlay lifetime instead.

    """
    for widget in widgets:
        if not isValid(widget) or not widget.isVisible():
            continue
        widget.raise_()
        _set_native_topmost(widget, enabled=True)


def release_screenshot_keyboard(widget: QWidget) -> None:
    """Release a keyboard grab taken by `claim_screenshot_keyboard`.

    Args:

    - `widget` (`QWidget`): Overlay or arrange dialog that grabbed the keyboard.

    """
    if QWidget.keyboardGrabber() is widget:
        widget.releaseKeyboard()


def restore_app_windows(widgets: list[ConcealedWindow], *, activate: bool = True) -> None:
    """Restore Windows previously concealed by `hide_app_windows` and bring them forward.

    After a fullscreen capture overlay, other apps may sit on top of the Z-order.
    Restored widgets are raised and the window that started the capture (or its
    modal dialog) is activated so the user returns to Finance / Fill with AI /
    an error `QMessageBox` — not a stay-on-top sibling such as the command cards.

    Non-modal (`hide`) Windows are restored first; opacity-concealed owners
    next; modal dialogs last so they stay above the owner chain. Stay-on-top
    is cleared on siblings of the focus target so they cannot cover it.

    When `activate` is `False`, Windows are shown again but not focused. Use that
    when a screenshot preview will take the foreground next.

    Args:

    - `widgets` (`list[ConcealedWindow]`): Concealed Windows from `hide_app_windows`.
    - `activate` (`bool`): If `True`, focus the window that started capture.
      Defaults to `True`.

    """
    # Windows may be closed while the overlay runs (e.g. Git commit closed).
    alive = [item for item in widgets if isValid(item.widget)]
    hide_items = [item for item in alive if item.mode == "hide"]
    opacity_owners, opacity_modals = _split_opacity_items(alive)

    for item in hide_items:
        item.widget.show()
        item.widget.raise_()

    for item in [*opacity_owners, *opacity_modals]:
        _restore_opacity_item(item)

    for item in opacity_owners:
        if isValid(item.widget):
            item.widget.raise_()
    for item in opacity_modals:
        if isValid(item.widget):
            item.widget.raise_()

    QApplication.processEvents()

    if not activate:
        _drop_stay_on_top_except(alive, None)
        QApplication.processEvents()
        return

    focus_target = _pick_focus_target(alive)
    if focus_target is not None:
        _drop_stay_on_top_except(alive, focus_target)
        _bring_to_foreground(focus_target)
        QApplication.processEvents()
        # Show/raise of owners can land after the first raise; pin the modal again.
        _bring_to_foreground(focus_target)
        _schedule_foreground(focus_target)

    QApplication.processEvents()


def restore_modal_blocking(items: list[SuspendedModal]) -> None:
    """Restore modality and mouse handling after `suspend_modal_blocking`."""
    for item in items:
        if not isValid(item.widget):
            continue
        item.widget.setAttribute(
            Qt.WidgetAttribute.WA_TransparentForMouseEvents,
            item.transparent_for_mouse,
        )
        item.widget.setWindowModality(item.modality)
    QApplication.processEvents()


def suspend_modal_blocking() -> list[SuspendedModal]:
    """Drop modality on leftover dialogs so the screenshot overlay can receive input.

    A dialog shown with `setModal(True)` / `show()` (not `exec()`) stays
    ApplicationModal and blocks region drawing when keep-Windows leaves it on
    screen. Those Windows stay visible; only modality and mouse handling are
    cleared for the overlay pass.

    A `QMessageBox` already inside `exec()` is left alone.
    `setWindowModality(NonModal)` unmaps it and leaves that local event loop
    running after the overlay closes, so the app looks frozen and the dialog
    cannot be dismissed. The overlay's own `exec()` stacks above the message
    box and disables its native window for the capture, then Qt re-enables the
    box when the overlay returns. Other `QDialog.exec()` loops tolerate a
    modality change and are still suspended.

    Returns:

    - `list[SuspendedModal]`: Dialogs that must be restored after the overlay.

    """
    app = QApplication.instance()
    if app is None:
        return []

    suspended: list[SuspendedModal] = []
    for widget in app.topLevelWidgets():
        if not widget.isVisible() or is_screenshot_ui(widget) or not _is_modal_dialog(widget):
            continue
        if _message_box_exec_is_running(widget):
            continue
        suspended.append(
            SuspendedModal(
                widget,
                modality=widget.windowModality(),
                transparent_for_mouse=bool(widget.testAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)),
            ),
        )
        widget.setWindowModality(Qt.WindowModality.NonModal)
        widget.setAttribute(
            Qt.WidgetAttribute.WA_TransparentForMouseEvents,
            True,  # noqa: FBT003
        )
    QApplication.processEvents()
    return suspended


def _active_top_level() -> QWidget | None:
    """Return the top-level window that was focused when capture started.

    Returns:

    - `QWidget | None`: Active modal or window, or `None` when Qt has no focus.

    """
    app = QApplication.instance()
    if app is None:
        return None
    widget = app.activeModalWidget() or app.activeWindow()
    if widget is None or not isValid(widget):
        return None
    top = widget.window()
    if top is None or not isValid(top):
        return None
    return top


def _bring_to_foreground(widget: QWidget, *, keep_topmost: bool = False) -> None:
    """Raise `widget` in Qt and ask the OS to activate its native window."""
    if not isValid(widget):
        return
    if not widget.isVisible():
        widget.show()
    widget.raise_()
    widget.activateWindow()
    _force_foreground(widget, keep_topmost=keep_topmost)


def _conceal_with_opacity(widget: QWidget) -> ConcealedWindow:
    """Fade a top-level window without ending a nested `exec()` loop."""
    opacity = widget.windowOpacity()
    modality = widget.windowModality()
    was_transparent = bool(widget.testAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents))
    widget.setWindowOpacity(0.0)
    # Keep exec() alive, but do not leave an ApplicationModal blocker.
    widget.setWindowModality(Qt.WindowModality.NonModal)
    widget.setAttribute(
        Qt.WidgetAttribute.WA_TransparentForMouseEvents,
        True,  # noqa: FBT003
    )
    # Qt's WA_TransparentForMouseEvents is not enough against a sibling Tool
    # overlay: a still-mapped Result HWND can win OS hit-testing. Mark the
    # native window click-through so faded dialogs cannot steal the drag.
    _set_native_click_through(widget, enabled=True)
    # setWindowModality() can unmap QMessageBox; show() again so exec() stays
    # alive and restore can put the box back on top of Fitness.
    if not widget.isVisible():
        widget.show()
    return ConcealedWindow(
        widget,
        "opacity",
        opacity,
        modality=modality,
        transparent_for_mouse=was_transparent,
    )


def _drop_stay_on_top_except(widgets: list[ConcealedWindow], focus_target: QWidget | None) -> None:
    """Clear stay-on-top on siblings so they cannot cover the restored focus window.

    The command-cards overlay uses `WindowStaysOnTopHint`. After capture, raising
    Finance or its modal is not enough: the overlay would still paint in front.

    Args:

    - `widgets` (`list[ConcealedWindow]`): Concealed Windows from `hide_app_windows`.
    - `focus_target` (`QWidget | None`): Window that should stay in front after
      restore. When `None`, drop stay-on-top on every concealed window.

    """
    for item in widgets:
        if not isValid(item.widget):
            continue
        if focus_target is not None and item.widget is focus_target:
            continue
        if not item.stay_on_top:
            continue
        _set_stays_on_top(item.widget, enabled=False)


def _force_foreground(widget: QWidget, *, keep_topmost: bool = False) -> None:
    """Ask the OS to put the widget's native window in the foreground."""
    if sys.platform != "win32":
        return
    try:
        hwnd = int(widget.winId())
        if not hwnd:
            return
        user32 = ctypes.windll.user32
        kernel32 = ctypes.windll.kernel32
        flags = _SWP_NOMOVE | _SWP_NOSIZE | _SWP_SHOWWINDOW
        user32.AllowSetForegroundWindow(_ASFW_ANY)
        # TOPMOST flash: SetForegroundWindow is often denied after a fullscreen overlay.
        # Screenshot surfaces keep topmost so a live Result HWND cannot cover them.
        user32.SetWindowPos(hwnd, _HWND_TOPMOST, 0, 0, 0, 0, flags)
        if not keep_topmost:
            user32.SetWindowPos(hwnd, _HWND_NOTOPMOST, 0, 0, 0, 0, flags)

        foreground = user32.GetForegroundWindow()
        current_thread = kernel32.GetCurrentThreadId()
        process_id = ctypes.c_ulong(0)
        other_thread = user32.GetWindowThreadProcessId(foreground, ctypes.byref(process_id))
        attached = False
        if foreground and other_thread and other_thread != current_thread:
            attached = bool(user32.AttachThreadInput(current_thread, other_thread, True))  # noqa: FBT003
        user32.BringWindowToTop(hwnd)
        user32.SetForegroundWindow(hwnd)
        if attached:
            user32.AttachThreadInput(current_thread, other_thread, False)  # noqa: FBT003
    except (AttributeError, OSError, TypeError, ValueError):
        return


def _has_stay_on_top(widget: QWidget) -> bool:
    """Return whether `widget` has `WindowStaysOnTopHint`.

    Args:

    - `widget` (`QWidget`): Top-level window.

    Returns:

    - `bool`: `True` when the window is flagged to stay above others.

    """
    return bool(widget.windowFlags() & Qt.WindowType.WindowStaysOnTopHint)


def _is_64_bit() -> bool:
    """Return whether this process uses 64-bit pointers."""
    return ctypes.sizeof(ctypes.c_void_p) == _POINTER_BYTES_64


def _is_modal_dialog(widget: QWidget) -> bool:
    """Return whether `widget` is a modal dialog that must not be `hide()`'d."""
    if not isValid(widget) or not isinstance(widget, QDialog):
        return False
    return widget.isModal() or widget.windowModality() != Qt.WindowModality.NonModal


def _item_is_modal(item: ConcealedWindow) -> bool:
    """Return whether the concealed item was modal before fade-out.

    Args:

    - `item` (`ConcealedWindow`): Window state captured before concealment.

    Returns:

    - `bool`: `True` when the window should be treated as a modal dialog.

    """
    if item.modality != Qt.WindowModality.NonModal:
        return True
    if not isValid(item.widget):
        return False
    return _is_modal_dialog(item.widget)


def _message_box_exec_is_running(widget: QWidget) -> bool:
    """Return whether `widget` is a `QMessageBox` inside `exec()`.

    Changing modality there unmaps the box and sticks its local event loop.
    `WA_ShowModal` is set for the whole `exec()`. A plain `QDialog` does not
    have this problem and can still be suspended.

    Args:

    - `widget` (`QWidget`): Top-level window.

    Returns:

    - `bool`: `True` when `widget` is a message box whose `exec()` is running.

    """
    return isinstance(widget, QMessageBox) and bool(widget.testAttribute(Qt.WidgetAttribute.WA_ShowModal))


def _opacity_conceal_targets(candidates: list[QWidget]) -> set[QWidget]:
    """Return Windows that must be faded instead of `hide()`'d.

    Any visible modal dialog plus every other visible top-level window: a later
    `hide()` / `show()` of a sibling (Fitness, the main window, …) can land
    above a still-living `WindowModal` box and leave it unreachable.

    """
    if any(_is_modal_dialog(widget) for widget in candidates):
        return set(candidates)
    return set()


def _pick_focus_target(widgets: list[ConcealedWindow]) -> QWidget | None:
    """Prefer the active modal, then any modal, then the window that started capture.

    A `QMessageBox` can be unmapped by `setWindowModality` during conceal. It
    must still win focus so restore can `show()` it above Fitness.

    Without a modal, return to the window that was active when capture started
    (Finance), not the last widget in `topLevelWidgets()` (often the cards overlay).

    Args:

    - `widgets` (`list[ConcealedWindow]`): Concealed Windows from `hide_app_windows`.

    Returns:

    - `QWidget | None`: Window that should be activated after restore.

    """
    last_visible: QWidget | None = None
    active: QWidget | None = None
    for item in widgets:
        if not isValid(item.widget):
            continue
        if item.was_active:
            active = item.widget
        if item.widget.isVisible():
            last_visible = item.widget
    for item in reversed(widgets):
        if not isValid(item.widget):
            continue
        if _item_is_modal(item) and item.was_active:
            return item.widget
    for item in reversed(widgets):
        if not isValid(item.widget):
            continue
        if _item_is_modal(item):
            return item.widget
    if active is not None and isValid(active):
        return active
    if last_visible is not None and isValid(last_visible):
        return last_visible
    return None


def _release_foreign_input_grab() -> None:
    """Release a mouse or keyboard grab that is not part of the screenshot UI."""
    mouse = QWidget.mouseGrabber()
    if mouse is not None and isValid(mouse) and not is_screenshot_ui(mouse):
        mouse.releaseMouse()
    keyboard = QWidget.keyboardGrabber()
    if keyboard is not None and isValid(keyboard) and not is_screenshot_ui(keyboard):
        keyboard.releaseKeyboard()


def _restore_opacity_item(item: ConcealedWindow) -> None:
    """Restore modality, mouse handling, and opacity for one faded window.

    Args:

    - `item` (`ConcealedWindow`): Window state captured before concealment.

    """
    if not isValid(item.widget):
        return
    _set_native_click_through(item.widget, enabled=False)
    item.widget.setAttribute(
        Qt.WidgetAttribute.WA_TransparentForMouseEvents,
        item.transparent_for_mouse,
    )
    item.widget.setWindowModality(item.modality)
    item.widget.setWindowOpacity(item.opacity)
    if not item.widget.isVisible():
        item.widget.show()


def _schedule_foreground(
    widget: QWidget,
    *,
    delays_ms: tuple[int, ...] = _REPIN_MODAL_DELAYS_MS,
    keep_topmost: bool = False,
) -> None:
    """Pin `widget` again after Windows finishes activating the capture overlay's owner.

    Args:

    - `widget` (`QWidget`): Modal dialog that must stay above its owner.
    - `delays_ms` (`tuple[int, ...]`): Timer delays in milliseconds.
    - `keep_topmost` (`bool`): Forwarded to `_bring_to_foreground`.

    """

    def _pin() -> None:
        if not isValid(widget) or not widget.isVisible():
            return
        # Do not steal focus back to an owner (e.g. Finance) after a new modal
        # dialog (e.g. Add Purchases with AI) opened right after capture.
        if not keep_topmost:
            app = QApplication.instance()
            active_modal = app.activeModalWidget() if isinstance(app, QApplication) else None
            if (
                active_modal is not None
                and isValid(active_modal)
                and active_modal.isVisible()
                and active_modal is not widget
                and active_modal.window() is not widget
            ):
                return
        _bring_to_foreground(widget, keep_topmost=keep_topmost)

    for delay_ms in delays_ms:
        QTimer.singleShot(delay_ms, _pin)


def _set_native_click_through(widget: QWidget, *, enabled: bool) -> None:
    """Toggle `WS_EX_TRANSPARENT` so faded dialogs do not win OS hit-testing."""
    if sys.platform != "win32":
        return
    try:
        hwnd = int(widget.winId())
        if not hwnd:
            return
        user32 = ctypes.windll.user32
        if _is_64_bit():
            get_style = user32.GetWindowLongPtrW
            set_style = user32.SetWindowLongPtrW
        else:
            get_style = user32.GetWindowLongW
            set_style = user32.SetWindowLongW
        ex_style = int(get_style(hwnd, _GWL_EXSTYLE))
        if enabled:
            ex_style |= _WS_EX_TRANSPARENT | _WS_EX_LAYERED
        else:
            ex_style &= ~_WS_EX_TRANSPARENT
        set_style(hwnd, _GWL_EXSTYLE, ex_style)
    except (AttributeError, OSError, TypeError, ValueError):
        return


def _set_native_topmost(widget: QWidget, *, enabled: bool) -> None:
    """Pin or unpin a widget HWND in the topmost Z band."""
    if sys.platform != "win32":
        return
    try:
        hwnd = int(widget.winId())
        if not hwnd:
            return
        flags = _SWP_NOMOVE | _SWP_NOSIZE | _SWP_SHOWWINDOW
        insert_after = _HWND_TOPMOST if enabled else _HWND_NOTOPMOST
        ctypes.windll.user32.SetWindowPos(hwnd, insert_after, 0, 0, 0, 0, flags)
    except (AttributeError, OSError, TypeError, ValueError):
        return


def _set_stays_on_top(widget: QWidget, *, enabled: bool) -> None:
    """Toggle `WindowStaysOnTopHint` without losing geometry or visibility.

    Args:

    - `widget` (`QWidget`): Top-level window.
    - `enabled` (`bool`): Whether the window should stay above others.

    """
    if not isValid(widget):
        return
    if _has_stay_on_top(widget) == enabled:
        return
    was_visible = widget.isVisible()
    geometry = widget.geometry()
    flags = widget.windowFlags()
    if enabled:
        widget.setWindowFlags(flags | Qt.WindowType.WindowStaysOnTopHint)
    else:
        widget.setWindowFlags(flags & ~Qt.WindowType.WindowStaysOnTopHint)
    widget.setGeometry(geometry)
    if was_visible:
        widget.show()


def _split_opacity_items(widgets: list[ConcealedWindow]) -> tuple[list[ConcealedWindow], list[ConcealedWindow]]:
    """Split faded Windows into owners first and modal dialogs last.

    Args:

    - `widgets` (`list[ConcealedWindow]`): Concealed Windows from `hide_app_windows`.

    Returns:

    - `tuple[list[ConcealedWindow], list[ConcealedWindow]]`: Non-modal faded
      Windows, then modal dialogs.

    """
    owners: list[ConcealedWindow] = []
    modals: list[ConcealedWindow] = []
    for item in widgets:
        if item.mode != "opacity" or not isValid(item.widget):
            continue
        if _item_is_modal(item):
            modals.append(item)
        else:
            owners.append(item)
    return owners, modals
