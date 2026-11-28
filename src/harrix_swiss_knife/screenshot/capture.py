"""Orchestration for ShareX-like region screenshot capture."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import TYPE_CHECKING

from PySide6.QtCore import QEventLoop, QRect, QTimer
from PySide6.QtWidgets import QApplication, QDialog

from harrix_swiss_knife.screenshot.dpi import ScreenGrab
from harrix_swiss_knife.screenshot.preview_dialog import show_screenshot_preview
from harrix_swiss_knife.screenshot.region_overlay import (
    RESULT_TOGGLE_ARRANGE,
    RESULT_TOGGLE_KEEP_WINDOWS,
    RegionOverlay,
)
from harrix_swiss_knife.screenshot.shutter_button import ArrangeModeDialog
from harrix_swiss_knife.screenshot.shutter_sound import play_screenshot_shutter_sound
from harrix_swiss_knife.screenshot.window_rects import list_snappable_window_rects
from harrix_swiss_knife.screenshot.window_visibility import (
    PREVIEW_FOREGROUND_DELAYS_MS,
    ConcealedWindow,
    bring_window_to_foreground,
    close_active_popups,
    hide_app_windows,
    restore_app_windows,
    restore_modal_blocking,
    suspend_modal_blocking,
)

if TYPE_CHECKING:
    from collections.abc import Iterable, Sequence

    from PySide6.QtGui import QImage
    from PySide6.QtWidgets import QWidget

_HIDE_SETTLE_MS = 200

# Optional freeze from a capture hotkey long-press (consumed by the next overlay pass).
_pending_screen_freeze: tuple[list[ScreenGrab], QRect] | None = None


@dataclass
class _HideSession:
    """Mutable hide/restore state so the shutter can toggle keep-Windows mid-capture."""

    hide_app: bool
    show_preview: bool = True
    ocr_translate: bool = False
    hidden: list[ConcealedWindow] = field(default_factory=list)

    def apply_keep_windows(self, *, keep: bool) -> None:
        should_hide = not keep
        if should_hide == self.hide_app:
            return
        if keep:
            if self.hidden:
                restore_app_windows(self.hidden, activate=False)
            self.hidden = []
            self.hide_app = False
        else:
            self.hidden = hide_app_windows()
            self.hide_app = True
        _wait_ms(_HIDE_SETTLE_MS)

    def exclude_hwnds(self) -> list[int]:
        return _hwnds_from_widgets(item.widget for item in self.hidden)


def capture_region(
    *,
    show_preview: bool = True,
    ocr_translate: bool = False,
    show_shutter_button: bool = True,
    hide_app: bool | None = None,
) -> QImage | None:
    """Capture a screen region with a ShareX-like workflow.

    Optionally hides application Windows for the whole session, freezes the desktop
    for region selection, copies the cropped region to the clipboard, restores
    Windows, and optionally shows a preview in the foreground.

    When `hide_app` is `None` or `False` (the default), application Windows stay
    visible for the grab so they appear in the freeze (for example a Result
    dialog or tracker). After the grab they are concealed for the overlay pass:
    a live modal HWND would sit above the Tool overlay and swallow clicks even
    with `WA_TransparentForMouseEvents`, which looks like a frozen selection.
    The keep-Windows shutter button can flip this during selection: the overlay
    closes, Windows are hidden or restored, and a fresh grab opens a new overlay.

    When `hide_app` is `True`, application Windows are concealed before the grab
    (in-app capture such as ImagePicker / Finance). A leftover modal result
    dialog (table, OCR, Finance) must not switch the shutter to keep-Windows:
    that left the dialog ApplicationModal on top of the overlay, so the next
    capture hotkey could not draw a region.

    When `show_shutter_button` is `True`, arrange, adjust, guides, keep-Windows,
    clipboard-only, OCR + translate, and close buttons are embedded in the
    selection overlay. Arrange removes the overlay so the desktop can be
    rearranged; clipboard-only skips the preview after capture; OCR + translate
    skips the preview and starts OCR/translate; adjust keeps the next selection
    editable (move/resize) until Enter or double-click; close cancels. A floating
    camera button returns to region selection with a fresh grab.

    Every capture overlay runs modally via `exec()`. The optional preview window is
    non-modal so later captures can add tabs to an already open preview.

    Args:

    - `show_preview` (`bool`): If `True`, displays the preview window after capture
      unless clipboard-only or OCR + translate is selected on the shutter bar.
    - `ocr_translate` (`bool`): If `True`, starts with OCR + translate enabled
      (implies skipping the preview when left on).
    - `show_shutter_button` (`bool`): If `True`, shows the mode-toggle shutter controls.
    - `hide_app` (`bool | None`): If `True`, conceals application Windows before
      the grab. If `False` or `None`, they stay visible.

    Returns:

    - `QImage | None`: Cropped image if captured, or `None` if the user cancelled.

    """
    app = QApplication.instance()
    if app is None:
        return None

    if hide_app is None:
        hide_app = False

    _prepare_freeze_for_capture(hide_app=hide_app)
    close_active_popups()
    session = _HideSession(
        hide_app=hide_app,
        show_preview=show_preview and not ocr_translate,
        ocr_translate=ocr_translate,
        hidden=hide_app_windows() if hide_app else [],
    )
    image: QImage | None = None
    try:
        if session.hide_app:
            _wait_ms(_HIDE_SETTLE_MS)
        image = _capture_loop(with_controls=show_shutter_button, session=session)
    finally:
        show_preview_now = session.show_preview and image is not None and not image.isNull()
        if session.hide_app:
            restore_app_windows(session.hidden, activate=not show_preview_now)

    if session.ocr_translate and image is not None and not image.isNull():
        _start_ocr_translate(image)
    elif session.show_preview and image is not None and not image.isNull():
        window = show_screenshot_preview(image)
        bring_window_to_foreground(window, delays_ms=PREVIEW_FOREGROUND_DELAYS_MS)

    return image


def clear_pending_screen_freeze() -> None:
    """Drop any unused long-press freeze."""
    global _pending_screen_freeze  # noqa: PLW0603
    _pending_screen_freeze = None


def grab_all_screens() -> tuple[list[ScreenGrab], QRect]:
    """Grab each monitor at native resolution.

    A single overlay HWND uses the primary screen's DPI, so a 200% 4K monitor
    next to a 100% ultrawide would only cover part of the 4K display. Each grab
    is shown on its own fullscreen pane instead.

    """
    app = QApplication.instance()
    if app is None:
        return [], QRect()

    screens = app.screens()
    primary = app.primaryScreen()
    if not screens or primary is None:
        return [], QRect()

    grabs: list[ScreenGrab] = []
    for screen in screens:
        grab = screen.grabWindow(0)
        if grab.isNull():
            continue
        dpr = screen.devicePixelRatio()
        grabs.append(
            ScreenGrab(
                geometry=screen.geometry(),
                dpr=dpr if dpr > 0 else 1.0,
                pixmap=grab,
            ),
        )
    return grabs, primary.virtualGeometry()


def prepare_capture_long_press_freeze() -> bool:
    """Grab all screens now and store them for the next show-app overlay pass.

    Call this before closing popups / opening the capture-action picker so open
    menus and combos (HSK or foreign apps) are frozen before focus dismisses them.
    Hide-app capture actions discard this stash and live-grab after concealing
    Windows.

    Returns:

    - `bool`: `True` when at least one screen was frozen.

    """
    grabs, geometry = grab_all_screens()
    if not grabs:
        clear_pending_screen_freeze()
        return False
    set_pending_screen_freeze(grabs, geometry)
    return True


def select_region(
    *,
    show_shutter_button: bool = True,
    hide_app: bool | None = None,
) -> QRect | None:
    """Select a screen region and return its global logical rectangle.

    Same overlay workflow as `capture_region`, but does not crop an image or copy
    to the clipboard. Used before screen recording. When `hide_app` is `None`,
    Windows stay visible (same default as `capture_region`); pass `True` to
    conceal them for recording.

    """
    app = QApplication.instance()
    if app is None:
        return None

    if hide_app is None:
        hide_app = False

    _prepare_freeze_for_capture(hide_app=hide_app)
    close_active_popups()
    session = _HideSession(
        hide_app=hide_app,
        show_preview=False,
        hidden=hide_app_windows() if hide_app else [],
    )
    rect: QRect | None = None
    try:
        if session.hide_app:
            _wait_ms(_HIDE_SETTLE_MS)
        rect = _select_loop(with_controls=show_shutter_button, session=session)
    finally:
        if session.hide_app:
            restore_app_windows(session.hidden, activate=True)

    return rect


def set_pending_screen_freeze(grabs: Sequence[ScreenGrab], geometry: QRect) -> None:
    """Store a desktop freeze for the next `_capture_loop` / `_select_loop` pass."""
    global _pending_screen_freeze  # noqa: PLW0603
    _pending_screen_freeze = (list(grabs), QRect(geometry))


def take_pending_screen_freeze() -> tuple[list[ScreenGrab], QRect] | None:
    """Return and clear the pending freeze, or `None` when empty."""
    global _pending_screen_freeze  # noqa: PLW0603
    pending = _pending_screen_freeze
    _pending_screen_freeze = None
    return pending


def _capture_loop(*, with_controls: bool, session: _HideSession) -> QImage | None:
    """Alternate between region selection and desktop-arrangement until done."""
    adjust_mode = False
    guides_mode = False
    ocr_translate = session.ocr_translate
    clipboard_only = not session.show_preview and not ocr_translate
    # Pending long-press freeze is only for show-app; hide-app always live-grabs.
    use_pending_freeze = not session.hide_app
    while True:
        window_rects = list_snappable_window_rects(exclude_hwnds=session.exclude_hwnds())
        grabs, geometry = _grabs_for_overlay_pass(use_pending=use_pending_freeze)
        use_pending_freeze = False
        if not grabs:
            return None

        overlay = RegionOverlay(
            grabs[0].pixmap,
            geometry,
            screen_grabs=grabs,
            with_shutter_controls=with_controls,
            window_rects=window_rects,
            keep_windows=not session.hide_app,
            clipboard_only=clipboard_only,
            ocr_translate=ocr_translate,
            adjust_mode=adjust_mode,
            guides_mode=guides_mode,
        )
        result = _exec_overlay(overlay, conceal_under=not session.hide_app)
        adjust_mode = overlay.adjust_mode
        guides_mode = overlay.guides_mode
        clipboard_only = overlay.clipboard_only
        ocr_translate = overlay.ocr_translate
        session.ocr_translate = ocr_translate
        session.show_preview = not clipboard_only and not ocr_translate

        if result == int(QDialog.DialogCode.Accepted):
            image = overlay.cropped_image
            if image is None or image.isNull():
                return None
            play_screenshot_shutter_sound()
            _copy_image_to_clipboard(image)
            return image

        if result == RESULT_TOGGLE_KEEP_WINDOWS:
            session.apply_keep_windows(keep=overlay.keep_windows)
            continue

        if result != RESULT_TOGGLE_ARRANGE:
            return None

        # Arrange mode: overlay is gone, app stays hidden, camera button floats on top.
        arrange = ArrangeModeDialog()
        if arrange.exec() != int(QDialog.DialogCode.Accepted):
            return None
        _wait_ms(_HIDE_SETTLE_MS)


def _copy_image_to_clipboard(image: QImage) -> None:
    clipboard = QApplication.clipboard()
    if clipboard is not None:
        clipboard.setImage(image)


def _exec_overlay(overlay: RegionOverlay, *, conceal_under: bool = False) -> int:
    """Run the overlay after clearing leftover modal event filters.

    When `conceal_under` is true (Show Main App / keep-Windows), application
    Windows are faded or hidden for the overlay only. They were already baked
    into the freeze; leaving a live Result/`exec()` dialog mapped lets that HWND
    sit above the Tool overlay and eat clicks so region drawing looks frozen.

    Faded dialogs also get native click-through, and overlay panes stay topmost
    for the whole `exec()` so OS hit-testing cannot prefer Result over the drag.

    """
    close_active_popups()
    stashed: list[ConcealedWindow] = []
    if conceal_under:
        stashed = hide_app_windows()
    suspended = suspend_modal_blocking()
    try:
        return overlay.exec()
    finally:
        restore_modal_blocking(suspended)
        if stashed:
            restore_app_windows(stashed, activate=False)


def _grabs_for_overlay_pass(*, use_pending: bool) -> tuple[list[ScreenGrab], QRect]:
    """Use a one-shot long-press freeze on the first pass, otherwise live-grab."""
    if use_pending:
        pending = take_pending_screen_freeze()
        if pending is not None:
            return pending
    return grab_all_screens()


def _hwnds_from_widgets(widgets: Iterable[QWidget]) -> list[int]:
    """Collect native window handles from Qt widgets (best-effort)."""
    handles: list[int] = []
    for widget in widgets:
        try:
            handle = int(widget.winId())
        except (AttributeError, RuntimeError, TypeError, ValueError):
            continue
        if handle:
            handles.append(handle)
    return handles


def _prepare_freeze_for_capture(*, hide_app: bool) -> None:
    """Decide whether the next overlay uses a pre-popup freeze or a live grab.

    Show-app keeps (or creates) a freeze before popups are closed so open combos
    stay in the frame. Hide-app discards any stash and will live-grab after Windows
    are concealed.

    """
    if hide_app:
        clear_pending_screen_freeze()
        return
    if _pending_screen_freeze is None:
        prepare_capture_long_press_freeze()


def _select_loop(*, with_controls: bool, session: _HideSession) -> QRect | None:
    """Alternate between region selection and desktop-arrangement until a rect is chosen."""
    adjust_mode = False
    guides_mode = False
    use_pending_freeze = not session.hide_app
    while True:
        window_rects = list_snappable_window_rects(exclude_hwnds=session.exclude_hwnds())
        grabs, geometry = _grabs_for_overlay_pass(use_pending=use_pending_freeze)
        use_pending_freeze = False
        if not grabs:
            return None

        overlay = RegionOverlay(
            grabs[0].pixmap,
            geometry,
            screen_grabs=grabs,
            with_shutter_controls=with_controls,
            window_rects=window_rects,
            keep_windows=not session.hide_app,
            clipboard_only=True,
            select_rect_only=True,
            adjust_mode=adjust_mode,
            guides_mode=guides_mode,
        )
        result = _exec_overlay(overlay, conceal_under=not session.hide_app)
        adjust_mode = overlay.adjust_mode
        guides_mode = overlay.guides_mode

        if result == int(QDialog.DialogCode.Accepted):
            rect = overlay.selected_rect
            if rect is None or rect.isEmpty():
                return None
            return QRect(rect)

        if result == RESULT_TOGGLE_KEEP_WINDOWS:
            session.apply_keep_windows(keep=overlay.keep_windows)
            continue

        if result != RESULT_TOGGLE_ARRANGE:
            return None

        arrange = ArrangeModeDialog()
        if arrange.exec() != int(QDialog.DialogCode.Accepted):
            return None
        _wait_ms(_HIDE_SETTLE_MS)


def _start_ocr_translate(image: QImage) -> None:
    """Run OCR + translate after the capture overlay has closed."""
    snapshot = image.copy()

    def run() -> None:
        from harrix_swiss_knife.actions.images.screenshot_region_translate import (  # noqa: PLC0415
            OnScreenshotRegionTranslate,
        )

        OnScreenshotRegionTranslate()(image=snapshot)

    QTimer.singleShot(0, run)


def _wait_ms(milliseconds: int) -> None:
    """Block the current call stack while keeping the Qt event loop running."""
    loop = QEventLoop()
    QTimer.singleShot(milliseconds, loop.quit)
    loop.exec()
