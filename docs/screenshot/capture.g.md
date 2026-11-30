---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `capture.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `capture_region`](#-function-capture_region)
- [🔧 Function `clear_pending_screen_freeze`](#-function-clear_pending_screen_freeze)
- [🔧 Function `grab_all_screens`](#-function-grab_all_screens)
- [🔧 Function `load_freeze_dir`](#-function-load_freeze_dir)
- [🔧 Function `prepare_capture_long_press_freeze`](#-function-prepare_capture_long_press_freeze)
- [🔧 Function `select_region`](#-function-select_region)
- [🔧 Function `set_pending_screen_freeze`](#-function-set_pending_screen_freeze)
- [🔧 Function `show_screenshot_preview`](#-function-show_screenshot_preview)
- [🔧 Function `shutdown_capture_worker`](#-function-shutdown_capture_worker)
- [🔧 Function `take_pending_screen_freeze`](#-function-take_pending_screen_freeze)
- [🔧 Function `warmup_capture_worker`](#-function-warmup_capture_worker)
- [🔧 Function `write_freeze_dir`](#-function-write_freeze_dir)

</details>

## 🔧 Function `capture_region`

```python
def capture_region(*, show_preview: bool = True, ocr_translate: bool = False, show_shutter_button: bool = True, hide_app: bool | None = None) -> QImage | None
```

Capture a screen region with a ShareX-like workflow.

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

Region selection runs in an isolated child process with its own
`QApplication`, so open modal dialogs in the tray app cannot freeze the
overlay. The optional preview window stays in-process and is non-modal so
later captures can add tabs to an already open preview.

Args:

- `show_preview` (`bool`): If `True`, displays the preview window after capture
  unless clipboard-only or OCR + translate is selected on the shutter bar.
- `ocr_translate` (`bool`): If `True`, starts with OCR + translate enabled
  (implies skipping the preview when left on).
- `show_shutter_button` (`bool`): If `True`, shows the mode-toggle shutter controls.
- `hide_app` (`bool | None`): If `True`, conceals application Windows before
  the grab. If `False` or `None`, they stay visible for the freeze, then are
  concealed while the child overlay runs.

Returns:

- `QImage | None`: Cropped image if captured, or `None` if the user cancelled.

<details>
<summary>Code:</summary>

```python
def capture_region(
    *,
    show_preview: bool = True,
    ocr_translate: bool = False,
    show_shutter_button: bool = True,
    hide_app: bool | None = None,
) -> QImage | None:
    app = QApplication.instance()
    if app is None:
        return None

    global _capture_in_progress  # noqa: PLW0603
    if _capture_in_progress:
        return None

    if hide_app is None:
        hide_app = False

    _capture_in_progress = True
    try:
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
            if session.hide_app or session.hidden:
                restore_app_windows(session.hidden, activate=not show_preview_now)

        if session.ocr_translate and image is not None and not image.isNull():
            _start_ocr_translate(image)
        elif session.show_preview and image is not None and not image.isNull():
            window = show_screenshot_preview(image)
            bring_window_to_foreground(window, delays_ms=PREVIEW_FOREGROUND_DELAYS_MS)

        return image
    finally:
        _capture_in_progress = False
```

</details>

## 🔧 Function `clear_pending_screen_freeze`

```python
def clear_pending_screen_freeze() -> None
```

Drop any unused long-press freeze (local and in the warm capture helper).

<details>
<summary>Code:</summary>

```python
def clear_pending_screen_freeze() -> None:
    global _daemon_freeze_armed, _pending_screen_freeze  # noqa: PLW0603
    _pending_screen_freeze = None
    _daemon_freeze_armed = False
    if _daemon_client is not None and _daemon_client.is_ready():
        _daemon_client.clear_freeze()
```

</details>

## 🔧 Function `grab_all_screens`

```python
def grab_all_screens() -> tuple[list[ScreenGrab], QRect]
```

Grab each monitor at native resolution.

A single overlay HWND uses the primary screen's DPI, so a 200% 4K monitor
next to a 100% ultrawide would only cover part of the 4K display. Each grab
is shown on its own fullscreen pane instead.

<details>
<summary>Code:</summary>

```python
def grab_all_screens() -> tuple[list[ScreenGrab], QRect]:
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
```

</details>

## 🔧 Function `load_freeze_dir`

```python
def load_freeze_dir(directory: Path) -> tuple[list[ScreenGrab], QRect] | None
```

Load a freeze written by [`write_freeze_dir`](#-function-write_freeze_dir), or `None` when invalid.

<details>
<summary>Code:</summary>

```python
def load_freeze_dir(directory: Path) -> tuple[list[ScreenGrab], QRect] | None:
    meta_path = directory / "freeze.json"
    if not meta_path.is_file():
        return None
    try:
        meta = json.loads(meta_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return None
    if not isinstance(meta, dict):
        return None
    screens_raw = meta.get("screens")
    if not isinstance(screens_raw, list):
        return None
    grabs: list[ScreenGrab] = []
    for item in screens_raw:
        if not isinstance(item, dict):
            continue
        file_name = item.get("file")
        if not isinstance(file_name, str) or not file_name.strip():
            continue
        pixmap = QPixmap(str(directory / file_name))
        if pixmap.isNull():
            continue
        try:
            x = int(item["x"])
            y = int(item["y"])
            width = int(item["w"])
            height = int(item["h"])
            dpr = float(item.get("dpr", 1.0))
        except (KeyError, TypeError, ValueError):
            continue
        grabs.append(
            ScreenGrab(
                geometry=QRect(x, y, width, height),
                dpr=dpr if dpr > 0 else 1.0,
                pixmap=pixmap,
            ),
        )
    if not grabs:
        return None
    try:
        geometry = QRect(int(meta["x"]), int(meta["y"]), int(meta["w"]), int(meta["h"]))
    except (KeyError, TypeError, ValueError):
        return None
    if geometry.isEmpty():
        return None
    return grabs, geometry
```

</details>

## 🔧 Function `prepare_capture_long_press_freeze`

```python
def prepare_capture_long_press_freeze() -> bool
```

Grab all screens now and store them for the next show-app overlay pass.

Call this before closing popups / opening the capture-action picker so open
menus and combos (HSK or foreign apps) are frozen before focus dismisses them.
Hide-app capture actions discard this stash and live-grab after concealing
Windows.

Returns:

- `bool`: `True` when at least one screen was frozen.

<details>
<summary>Code:</summary>

```python
def prepare_capture_long_press_freeze() -> bool:
    global _daemon_freeze_armed  # noqa: PLW0603
    if (
        not _prefer_inprocess_capture()
        and _daemon_client is not None
        and _daemon_client.is_ready()
        and _daemon_client.freeze()
    ):
        _daemon_freeze_armed = True
        return True
    grabs, geometry = grab_all_screens()
    if not grabs:
        clear_pending_screen_freeze()
        return False
    set_pending_screen_freeze(grabs, geometry)
    return True
```

</details>

## 🔧 Function `select_region`

```python
def select_region(*, show_shutter_button: bool = True, hide_app: bool | None = None) -> QRect | None
```

Select a screen region and return its global logical rectangle.

Same overlay workflow as [`capture_region`](#-function-capture_region), but does not crop an image or copy
to the clipboard. Used before screen recording. When `hide_app` is `None`,
Windows stay visible (same default as [`capture_region`](#-function-capture_region)); pass `True` to
conceal them for recording.

<details>
<summary>Code:</summary>

```python
def select_region(
    *,
    show_shutter_button: bool = True,
    hide_app: bool | None = None,
) -> QRect | None:
    app = QApplication.instance()
    if app is None:
        return None

    global _capture_in_progress  # noqa: PLW0603
    if _capture_in_progress:
        return None

    if hide_app is None:
        hide_app = False

    _capture_in_progress = True
    try:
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
            if session.hide_app or session.hidden:
                restore_app_windows(session.hidden, activate=True)

        return rect
    finally:
        _capture_in_progress = False
```

</details>

## 🔧 Function `set_pending_screen_freeze`

```python
def set_pending_screen_freeze(grabs: Sequence[ScreenGrab], geometry: QRect) -> None
```

Store a desktop freeze for the next `_capture_loop` / `_select_loop` pass.

<details>
<summary>Code:</summary>

```python
def set_pending_screen_freeze(grabs: Sequence[ScreenGrab], geometry: QRect) -> None:
    global _pending_screen_freeze  # noqa: PLW0603
    _pending_screen_freeze = (list(grabs), QRect(geometry))
```

</details>

## 🔧 Function `show_screenshot_preview`

```python
def show_screenshot_preview(image: QImage) -> QWidget
```

Open the preview dialog (lazy import keeps the capture helper free of WebEngine-adjacent UI).

<details>
<summary>Code:</summary>

```python
def show_screenshot_preview(image: QImage) -> QWidget:
    from harrix_swiss_knife.screenshot.preview_dialog import (  # noqa: PLC0415
        show_screenshot_preview as _show,
    )

    return _show(image)
```

</details>

## 🔧 Function `shutdown_capture_worker`

```python
def shutdown_capture_worker() -> None
```

Stop the persistent background capture helper on tray exit.

<details>
<summary>Code:</summary>

```python
def shutdown_capture_worker() -> None:
    global _daemon_client, _daemon_freeze_armed  # noqa: PLW0603
    _daemon_freeze_armed = False
    if _daemon_client is not None:
        _daemon_client.shutdown()
        _daemon_client = None
```

</details>

## 🔧 Function `take_pending_screen_freeze`

```python
def take_pending_screen_freeze() -> tuple[list[ScreenGrab], QRect] | None
```

Return and clear the pending freeze, or `None` when empty.

<details>
<summary>Code:</summary>

```python
def take_pending_screen_freeze() -> tuple[list[ScreenGrab], QRect] | None:
    global _pending_screen_freeze  # noqa: PLW0603
    pending = _pending_screen_freeze
    _pending_screen_freeze = None
    return pending
```

</details>

## 🔧 Function `warmup_capture_worker`

```python
def warmup_capture_worker() -> None
```

Start the background capture helper so the first screenshot opens instantly.

<details>
<summary>Code:</summary>

```python
def warmup_capture_worker() -> None:
    if _prefer_inprocess_capture() or QApplication.instance() is None:
        return
    _get_daemon_client().start()
```

</details>

## 🔧 Function `write_freeze_dir`

```python
def write_freeze_dir(grabs: Sequence[ScreenGrab], geometry: QRect, directory: Path) -> None
```

Persist per-monitor freezes as PNG + JSON for the capture child process.

<details>
<summary>Code:</summary>

```python
def write_freeze_dir(grabs: Sequence[ScreenGrab], geometry: QRect, directory: Path) -> None:
    directory.mkdir(parents=True, exist_ok=True)
    screens: list[dict[str, object]] = []
    for index, grab in enumerate(grabs):
        name = f"screen_{index}.png"
        path = directory / name
        grab.pixmap.toImage().save(str(path))  # format from .png suffix
        g = grab.geometry
        screens.append(
            {
                "file": name,
                "x": g.x(),
                "y": g.y(),
                "w": g.width(),
                "h": g.height(),
                "dpr": grab.dpr,
            },
        )
    meta = {
        "x": geometry.x(),
        "y": geometry.y(),
        "w": geometry.width(),
        "h": geometry.height(),
        "screens": screens,
    }
    (directory / "freeze.json").write_text(json.dumps(meta), encoding="utf-8")
```

</details>
