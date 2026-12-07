---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `drop_zone_drag_feedback.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `ensure_window_file_drag_probe`](#-function-ensure_window_file_drag_probe)
- [🔧 Function `external_file_drag_active`](#-function-external_file_drag_active)
- [🔧 Function `mime_has_local_files`](#-function-mime_has_local_files)
- [🔧 Function `watch_external_file_drag`](#-function-watch_external_file_drag)

</details>

## 🔧 Function `ensure_window_file_drag_probe`

```python
def ensure_window_file_drag_probe(widget: QWidget) -> None
```

Make `widget`'s top-level window accept file drags for highlight feedback.

<details>
<summary>Code:</summary>

```python
def ensure_window_file_drag_probe(widget: QWidget) -> None:
    window = widget.window()
    if window is None or window.property(_WINDOW_PROBE_PROP):
        return
    probe = _WindowFileDragProbe(window)
    window.setAcceptDrops(True)
    window.installEventFilter(probe)
    window.setProperty(_WINDOW_PROBE_PROP, probe)
    _monitor()  # ensure the app filter is installed
```

</details>

## 🔧 Function `external_file_drag_active`

```python
def external_file_drag_active() -> bool
```

Return whether a local-file drag is currently over the application.

<details>
<summary>Code:</summary>

```python
def external_file_drag_active() -> bool:
    return _monitor().active
```

</details>

## 🔧 Function `mime_has_local_files`

```python
def mime_has_local_files(event: QDragEnterEvent | QDragMoveEvent | QDropEvent) -> bool
```

Return `True` when `event` carries at least one local file URL.

<details>
<summary>Code:</summary>

```python
def mime_has_local_files(event: QDragEnterEvent | QDragMoveEvent | QDropEvent) -> bool:
    try:
        mime = event.mimeData()
    except RuntimeError:
        return False
    if mime is None or not mime.hasUrls():
        return False
    try:
        return any(bool(url.toLocalFile()) for url in mime.urls())
    except RuntimeError:
        return False
```

</details>

## 🔧 Function `watch_external_file_drag`

```python
def watch_external_file_drag(owner: QObject, on_active: Callable[[bool], None]) -> None
```

Call `on_active` while local files are dragged over the app.

Subscription lasts until `owner` is destroyed. Also arms a top-level window
probe so empty chrome (not only the drop target) keeps the highlight alive.

<details>
<summary>Code:</summary>

```python
def watch_external_file_drag(owner: QObject, on_active: Callable[[bool], None]) -> None:
    if owner.property(_OWNER_WATCH_PROP):
        return
    owner.setProperty(_OWNER_WATCH_PROP, True)  # noqa: FBT003
    monitor = _monitor()
    monitor.add_listener(owner, on_active)
    if isinstance(owner, QWidget):
        ensure_window_file_drag_probe(owner)
    if monitor.active:
        on_active(True)  # noqa: FBT003
```

</details>
