---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `places_preview.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `PlacesScreenshotPreview`](#%EF%B8%8F-class-placesscreenshotpreview)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `clear_preview`](#%EF%B8%8F-method-clear_preview)
  - [⚙️ Method `mouseDoubleClickEvent`](#%EF%B8%8F-method-mousedoubleclickevent)
  - [⚙️ Method `resizeEvent`](#%EF%B8%8F-method-resizeevent)
  - [⚙️ Method `set_screenshot`](#%EF%B8%8F-method-set_screenshot)

</details>

## 🏛️ Class `PlacesScreenshotPreview`

```python
class PlacesScreenshotPreview(QWidget)
```

Show the archived leaderboard screenshot for the selected Places row.

<details>
<summary>Code:</summary>

```python
class PlacesScreenshotPreview(QWidget):

    open_requested = Signal(object)

    def __init__(self, parent: QWidget | None = None) -> None:
        """Create an empty preview panel."""
        super().__init__(parent)
        self._path: Path | None = None
        self._source_pixmap: QPixmap | None = None
        self.setObjectName("placesScreenshotPreview")
        self.setMinimumWidth(280)
        self.setSizePolicy(QSizePolicy.Policy.Preferred, QSizePolicy.Policy.Expanding)
        self.setStyleSheet(
            f"""
            QWidget#placesScreenshotPreview {{
                background: {SURFACE};
                border: 1px solid {INPUT_BORDER};
                border-radius: 6px;
            }}
            """
        )

        layout = QVBoxLayout(self)
        layout.setContentsMargins(10, 10, 10, 10)
        layout.setSpacing(8)

        self._caption = QLabel(self)
        self._caption.setWordWrap(True)
        self._caption.setStyleSheet(f"color: {MUTED_TEXT}; border: none; background: transparent;")
        layout.addWidget(self._caption)

        self._image = QLabel(self)
        self._image.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._image.setMinimumSize(200, 240)
        self._image.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._image.setStyleSheet("border: none; background: transparent;")
        self._image.setCursor(Qt.CursorShape.PointingHandCursor)
        layout.addWidget(self._image, stretch=1)

        self._hint = QLabel("Double-click to open fullscreen.", self)
        self._hint.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._hint.setStyleSheet(f"color: {MUTED_TEXT}; border: none; background: transparent;")
        layout.addWidget(self._hint)

        self.clear_preview()

    def clear_preview(self, message: str = "Select a place row to preview its screenshot.") -> None:
        """Show the empty state."""
        self._path = None
        self._source_pixmap = None
        self._caption.setText(message)
        self._image.clear()
        self._image.setText("")
        self._hint.setVisible(False)

    def mouseDoubleClickEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Ask the host to open the current screenshot in a lightbox."""
        if event.button() == Qt.MouseButton.LeftButton and self._path is not None:
            self.open_requested.emit(self._path)
            event.accept()
            return
        super().mouseDoubleClickEvent(event)

    def resizeEvent(self, event: QResizeEvent) -> None:  # noqa: N802
        """Keep the fitted pixmap in sync with the panel size."""
        super().resizeEvent(event)
        self._apply_scaled_pixmap()

    def set_screenshot(self, path: Path | None, *, caption: str = "") -> None:
        """Load `path` into the preview, or show empty state when missing."""
        if path is None or not path.is_file():
            if path is not None:
                message = "Screenshot file was not found on disk."
            else:
                message = caption or "Select a place row to preview its screenshot."
            self.clear_preview(message)
            return
        pixmap = load_image_pixmap(path) or QPixmap(str(path))
        if pixmap is None or pixmap.isNull():
            self.clear_preview(f"Could not load screenshot:\n{path.name}")
            return
        self._path = path
        self._source_pixmap = pixmap
        self._caption.setText(caption.strip() or path.name)
        self._hint.setVisible(True)
        self._apply_scaled_pixmap()

    def _apply_scaled_pixmap(self) -> None:
        pixmap = self._source_pixmap
        if pixmap is None or pixmap.isNull():
            return
        max_w = max(80, self._image.width() - 8)
        max_h = max(80, self._image.height() - 8)
        display = pixmap
        if pixmap.width() > max_w or pixmap.height() > max_h:
            display = pixmap.scaled(
                max_w,
                max_h,
                Qt.AspectRatioMode.KeepAspectRatio,
                Qt.TransformationMode.SmoothTransformation,
            )
        self._image.setPixmap(display)
        self._image.setText("")
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None = None) -> None
```

Create an empty preview panel.

<details>
<summary>Code:</summary>

```python
def __init__(self, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        self._path: Path | None = None
        self._source_pixmap: QPixmap | None = None
        self.setObjectName("placesScreenshotPreview")
        self.setMinimumWidth(280)
        self.setSizePolicy(QSizePolicy.Policy.Preferred, QSizePolicy.Policy.Expanding)
        self.setStyleSheet(
            f"""
            QWidget#placesScreenshotPreview {{
                background: {SURFACE};
                border: 1px solid {INPUT_BORDER};
                border-radius: 6px;
            }}
            """
        )

        layout = QVBoxLayout(self)
        layout.setContentsMargins(10, 10, 10, 10)
        layout.setSpacing(8)

        self._caption = QLabel(self)
        self._caption.setWordWrap(True)
        self._caption.setStyleSheet(f"color: {MUTED_TEXT}; border: none; background: transparent;")
        layout.addWidget(self._caption)

        self._image = QLabel(self)
        self._image.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._image.setMinimumSize(200, 240)
        self._image.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._image.setStyleSheet("border: none; background: transparent;")
        self._image.setCursor(Qt.CursorShape.PointingHandCursor)
        layout.addWidget(self._image, stretch=1)

        self._hint = QLabel("Double-click to open fullscreen.", self)
        self._hint.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._hint.setStyleSheet(f"color: {MUTED_TEXT}; border: none; background: transparent;")
        layout.addWidget(self._hint)

        self.clear_preview()
```

</details>

### ⚙️ Method `clear_preview`

```python
def clear_preview(self, message: str = 'Select a place row to preview its screenshot.') -> None
```

Show the empty state.

<details>
<summary>Code:</summary>

```python
def clear_preview(self, message: str = "Select a place row to preview its screenshot.") -> None:
        self._path = None
        self._source_pixmap = None
        self._caption.setText(message)
        self._image.clear()
        self._image.setText("")
        self._hint.setVisible(False)
```

</details>

### ⚙️ Method `mouseDoubleClickEvent`

```python
def mouseDoubleClickEvent(self, event: QMouseEvent) -> None
```

Ask the host to open the current screenshot in a lightbox.

<details>
<summary>Code:</summary>

```python
def mouseDoubleClickEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        if event.button() == Qt.MouseButton.LeftButton and self._path is not None:
            self.open_requested.emit(self._path)
            event.accept()
            return
        super().mouseDoubleClickEvent(event)
```

</details>

### ⚙️ Method `resizeEvent`

```python
def resizeEvent(self, event: QResizeEvent) -> None
```

Keep the fitted pixmap in sync with the panel size.

<details>
<summary>Code:</summary>

```python
def resizeEvent(self, event: QResizeEvent) -> None:  # noqa: N802
        super().resizeEvent(event)
        self._apply_scaled_pixmap()
```

</details>

### ⚙️ Method `set_screenshot`

```python
def set_screenshot(self, path: Path | None, *, caption: str = '') -> None
```

Load `path` into the preview, or show empty state when missing.

<details>
<summary>Code:</summary>

```python
def set_screenshot(self, path: Path | None, *, caption: str = "") -> None:
        if path is None or not path.is_file():
            if path is not None:
                message = "Screenshot file was not found on disk."
            else:
                message = caption or "Select a place row to preview its screenshot."
            self.clear_preview(message)
            return
        pixmap = load_image_pixmap(path) or QPixmap(str(path))
        if pixmap is None or pixmap.isNull():
            self.clear_preview(f"Could not load screenshot:\n{path.name}")
            return
        self._path = path
        self._source_pixmap = pixmap
        self._caption.setText(caption.strip() or path.name)
        self._hint.setVisible(True)
        self._apply_scaled_pixmap()
```

</details>
