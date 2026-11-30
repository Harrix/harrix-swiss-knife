---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `window_visibility.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `ConcealedWindow`](#%EF%B8%8F-class-concealedwindow)
- [🏛️ Class `SuspendedModal`](#%EF%B8%8F-class-suspendedmodal)
- [🔧 Function `bring_window_to_foreground`](#-function-bring_window_to_foreground)
- [🔧 Function `claim_screenshot_keyboard`](#-function-claim_screenshot_keyboard)
- [🔧 Function `close_active_popups`](#-function-close_active_popups)
- [🔧 Function `defer_until_popups_close`](#-function-defer_until_popups_close)
- [🔧 Function `has_visible_modal_dialog`](#-function-has_visible_modal_dialog)
- [🔧 Function `hide_app_windows`](#-function-hide_app_windows)
- [🔧 Function `is_screenshot_ui`](#-function-is_screenshot_ui)
- [🔧 Function `mark_screenshot_ui`](#-function-mark_screenshot_ui)
- [🔧 Function `pin_screenshot_surfaces_topmost`](#-function-pin_screenshot_surfaces_topmost)
- [🔧 Function `release_screenshot_keyboard`](#-function-release_screenshot_keyboard)
- [🔧 Function `restore_app_windows`](#-function-restore_app_windows)
- [🔧 Function `restore_modal_blocking`](#-function-restore_modal_blocking)
- [🔧 Function `suspend_modal_blocking`](#-function-suspend_modal_blocking)

</details>

## 🏛️ Class `ConcealedWindow`

```python
class ConcealedWindow
```

State needed to restore a window after screenshot capture.

<details>
<summary>Code:</summary>

```python
class ConcealedWindow:

    widget: QWidget
    mode: ConcealMode
    opacity: float = 1.0
    modality: Qt.WindowModality = Qt.WindowModality.NonModal
    transparent_for_mouse: bool = False
    was_active: bool = False
    stay_on_top: bool = False
```

</details>

## 🏛️ Class `SuspendedModal`

```python
class SuspendedModal
```

Modality snapshot so a leftover dialog cannot block region drawing.

<details>
<summary>Code:</summary>

```python
class SuspendedModal:

    widget: QWidget
    modality: Qt.WindowModality
    transparent_for_mouse: bool
```

</details>

## 🔧 Function `bring_window_to_foreground`

```python
def bring_window_to_foreground(widget: QWidget, *, delays_ms: tuple[int, ...] | None = None, keep_topmost: bool = False) -> None
```

Raise `widget` now and again after Windows focus races.

Args:

- `widget` (`QWidget`): Window that should stay in front.
- `delays_ms` (`tuple[int, ...] | None`): Extra pin delays. Defaults to
  `_REPIN_MODAL_DELAYS_MS`. Pass `()` to raise once without a timer.
- `keep_topmost` (`bool`): If `True`, leave the HWND topmost after activation
  (screenshot overlay). Defaults to `False`.

<details>
<summary>Code:</summary>

```python
def bring_window_to_foreground(
    widget: QWidget,
    *,
    delays_ms: tuple[int, ...] | None = None,
    keep_topmost: bool = False,
) -> None:
    _bring_to_foreground(widget, keep_topmost=keep_topmost)
    if delays_ms is None:
        delays_ms = _REPIN_MODAL_DELAYS_MS
    if delays_ms:
        _schedule_foreground(widget, delays_ms=delays_ms, keep_topmost=keep_topmost)
```

</details>

## 🔧 Function `claim_screenshot_keyboard`

```python
def claim_screenshot_keyboard(widget: QWidget, *, surfaces: Sequence[QWidget] | None = None) -> None
```

Focus `widget` and grab the keyboard so Escape reaches screenshot UI.

Region overlay and arrange dialogs are `Tool` Windows. On Windows they often
stay behind the previous foreground window (for example a live Result
`exec()` dialog), so Escape and clicks never arrive unless we pin the
overlay surfaces topmost for the whole selection and take a keyboard grab.

Args:

- `widget` (`QWidget`): Overlay or arrange dialog that must receive Escape.
- `surfaces` (`Sequence[QWidget] | None`): Extra fullscreen panes that must
  stay above concealed app Windows for mouse hit-testing.

<details>
<summary>Code:</summary>

```python
def claim_screenshot_keyboard(
    widget: QWidget,
    *,
    surfaces: Sequence[QWidget] | None = None,
) -> None:
    widget.setFocusPolicy(Qt.FocusPolicy.StrongFocus)
    pin_screenshot_surfaces_topmost((widget, *(surfaces or ())))
    bring_window_to_foreground(widget, delays_ms=(), keep_topmost=True)
    widget.setFocus(Qt.FocusReason.ActiveWindowFocusReason)
    widget.grabKeyboard()
```

</details>

## 🔧 Function `close_active_popups`

```python
def close_active_popups() -> bool
```

Close open menus and drop their mouse grab.

A capture hotkey can fire while a menu popup owns the mouse. The region
overlay then never receives clicks, so selection looks frozen.

Returns:

- `bool`: `True` when at least one popup was closed. The caller must return
  and retry after that popup loop unwinds.

<details>
<summary>Code:</summary>

```python
def close_active_popups() -> bool:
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
```

</details>

## 🔧 Function `defer_until_popups_close`

```python
def defer_until_popups_close(retry: Callable[[], None], *, attempt: int) -> bool
```

Close an open menu and run `retry` on the next event-loop turn.

Returns:

- `bool`: `True` when `retry` was scheduled and the caller must return now.

<details>
<summary>Code:</summary>

```python
def defer_until_popups_close(retry: Callable[[], None], *, attempt: int) -> bool:
    if attempt >= _MAX_POPUP_DEFER_ATTEMPTS:
        close_active_popups()
        return False
    if not close_active_popups():
        return False
    QTimer.singleShot(0, retry)
    return True
```

</details>

## 🔧 Function `has_visible_modal_dialog`

```python
def has_visible_modal_dialog() -> bool
```

Return whether a visible app modal dialog should stay in the screenshot.

When capture runs with `hide_app=True`, a modal such as Finance Balance check
would vanish and drop out of the snap list, so hover highlights the owner
window instead. ShareX keeps that dialog visible.

Returns:

- `bool`: `True` when a non-screenshot modal dialog is on screen.

<details>
<summary>Code:</summary>

```python
def has_visible_modal_dialog() -> bool:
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
```

</details>

## 🔧 Function `hide_app_windows`

```python
def hide_app_windows() -> list[ConcealedWindow]
```

Conceal visible top-level application Windows except screenshot UI.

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

<details>
<summary>Code:</summary>

```python
def hide_app_windows() -> list[ConcealedWindow]:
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
```

</details>

## 🔧 Function `is_screenshot_ui`

```python
def is_screenshot_ui(widget: QWidget) -> bool
```

Return whether the widget belongs to the screenshot capture UI.

<details>
<summary>Code:</summary>

```python
def is_screenshot_ui(widget: QWidget) -> bool:
    return bool(widget.property(HSK_SCREENSHOT_UI_PROP))
```

</details>

## 🔧 Function `mark_screenshot_ui`

```python
def mark_screenshot_ui(widget: QWidget) -> None
```

Mark a widget so it is not hidden with the rest of the application.

<details>
<summary>Code:</summary>

```python
def mark_screenshot_ui(widget: QWidget) -> None:
    widget.setProperty(HSK_SCREENSHOT_UI_PROP, True)  # noqa: FBT003
```

</details>

## 🔧 Function `pin_screenshot_surfaces_topmost`

```python
def pin_screenshot_surfaces_topmost(widgets: Sequence[QWidget]) -> None
```

Keep screenshot overlay HWNDs above faded Result / tracker dialogs.

[`claim_screenshot_keyboard`](#-function-claim_screenshot_keyboard) used to flash `HWND_TOPMOST` then clear it with
`HWND_NOTOPMOST` so `SetForegroundWindow` could run. That left Tool panes
under a still-mapped Result HWND, which swallowed clicks so region drawing
looked frozen. Pin and keep topmost for the whole overlay lifetime instead.

<details>
<summary>Code:</summary>

```python
def pin_screenshot_surfaces_topmost(widgets: Sequence[QWidget]) -> None:
    for widget in widgets:
        if not isValid(widget) or not widget.isVisible():
            continue
        widget.raise_()
        _set_native_topmost(widget, enabled=True)
```

</details>

## 🔧 Function `release_screenshot_keyboard`

```python
def release_screenshot_keyboard(widget: QWidget) -> None
```

Release a keyboard grab taken by [`claim_screenshot_keyboard`](#-function-claim_screenshot_keyboard).

Args:

- `widget` (`QWidget`): Overlay or arrange dialog that grabbed the keyboard.

<details>
<summary>Code:</summary>

```python
def release_screenshot_keyboard(widget: QWidget) -> None:
    if QWidget.keyboardGrabber() is widget:
        widget.releaseKeyboard()
```

</details>

## 🔧 Function `restore_app_windows`

```python
def restore_app_windows(widgets: list[ConcealedWindow], *, activate: bool = True) -> None
```

Restore Windows previously concealed by [`hide_app_windows`](#-function-hide_app_windows) and bring them forward.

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

- `widgets` (`list[ConcealedWindow]`): Concealed Windows from [`hide_app_windows`](#-function-hide_app_windows).
- `activate` (`bool`): If `True`, focus the window that started capture.
  Defaults to `True`.

<details>
<summary>Code:</summary>

```python
def restore_app_windows(widgets: list[ConcealedWindow], *, activate: bool = True) -> None:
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
```

</details>

## 🔧 Function `restore_modal_blocking`

```python
def restore_modal_blocking(items: list[SuspendedModal]) -> None
```

Restore modality and mouse handling after [`suspend_modal_blocking`](#-function-suspend_modal_blocking).

<details>
<summary>Code:</summary>

```python
def restore_modal_blocking(items: list[SuspendedModal]) -> None:
    for item in items:
        if not isValid(item.widget):
            continue
        item.widget.setAttribute(
            Qt.WidgetAttribute.WA_TransparentForMouseEvents,
            item.transparent_for_mouse,
        )
        item.widget.setWindowModality(item.modality)
    QApplication.processEvents()
```

</details>

## 🔧 Function `suspend_modal_blocking`

```python
def suspend_modal_blocking() -> list[SuspendedModal]
```

Drop modality on leftover dialogs so the screenshot overlay can receive input.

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

<details>
<summary>Code:</summary>

```python
def suspend_modal_blocking() -> list[SuspendedModal]:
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
```

</details>
