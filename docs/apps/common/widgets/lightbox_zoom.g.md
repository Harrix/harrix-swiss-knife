---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `lightbox_zoom.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `ZoomImageView`](#%EF%B8%8F-class-zoomimageview)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `clear_image`](#%EF%B8%8F-method-clear_image)
  - [⚙️ Method `mouseDoubleClickEvent`](#%EF%B8%8F-method-mousedoubleclickevent)
  - [⚙️ Method `mouseMoveEvent`](#%EF%B8%8F-method-mousemoveevent)
  - [⚙️ Method `mousePressEvent`](#%EF%B8%8F-method-mousepressevent)
  - [⚙️ Method `mouseReleaseEvent`](#%EF%B8%8F-method-mousereleaseevent)
  - [⚙️ Method `paintEvent`](#%EF%B8%8F-method-paintevent)
  - [⚙️ Method `reset_zoom`](#%EF%B8%8F-method-reset_zoom)
  - [⚙️ Method `set_pixmap`](#%EF%B8%8F-method-set_pixmap)
  - [⚙️ Method `wheelEvent`](#%EF%B8%8F-method-wheelevent)
  - [⚙️ Method `zoom (property)`](#%EF%B8%8F-method-zoom-property)
  - [⚙️ Method `zoom_by`](#%EF%B8%8F-method-zoom_by)

</details>

## 🏛️ Class `ZoomImageView`

```python
class ZoomImageView(QWidget)
```

Fit a pixmap, then zoom with Ctrl+wheel and pan by dragging.

<details>
<summary>Code:</summary>

```python
class ZoomImageView(QWidget):

    backdrop_clicked = Signal()

    def __init__(self, parent: QtWidget | None = None) -> None:
        """Create an empty zoomable picture surface."""
        super().__init__(parent)
        self.setMouseTracking(True)
        self.setCursor(Qt.CursorShape.ArrowCursor)
        self._pixmap = QPixmap()
        self._message = ""
        self._zoom = 1.0
        self._offset = QPointF()
        self._drag_start: QPointF | None = None
        self._drag_origin = QPointF()
        self._did_drag = False

    def clear_image(self, message: str = "") -> None:
        """Remove the picture and show `message` when it is not empty."""
        self._pixmap = QPixmap()
        self._message = message
        self.reset_zoom()

    def mouseDoubleClickEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Close the lightbox on a left double-click."""
        if event.button() == Qt.MouseButton.LeftButton:
            self._drag_start = None
            self._did_drag = False
            self.backdrop_clicked.emit()
            event.accept()
            return
        super().mouseDoubleClickEvent(event)

    def mouseMoveEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Pan the enlarged picture while dragging."""
        if self._drag_start is not None:
            delta = event.position() - self._drag_start
            if abs(delta.x()) + abs(delta.y()) >= _DRAG_THRESHOLD:
                self._did_drag = True
            self._offset = self._drag_origin + delta
            self.update()
            event.accept()
            return
        super().mouseMoveEvent(event)

    def mousePressEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Start panning when pressing the displayed picture."""
        if event.button() == Qt.MouseButton.LeftButton and self._image_rect().contains(event.position()):
            self._drag_start = event.position()
            self._drag_origin = QPointF(self._offset)
            self._did_drag = False
            if self._zoom > 1.0:
                self.setCursor(Qt.CursorShape.ClosedHandCursor)
            event.accept()
            return
        super().mousePressEvent(event)

    def mouseReleaseEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Finish panning or close after a backdrop click."""
        if event.button() != Qt.MouseButton.LeftButton:
            super().mouseReleaseEvent(event)
            return
        was_dragging = self._drag_start is not None
        did_drag = self._did_drag
        self._drag_start = None
        self._did_drag = False
        self.setCursor(Qt.CursorShape.OpenHandCursor if self._zoom > 1.0 else Qt.CursorShape.ArrowCursor)
        if was_dragging or did_drag:
            event.accept()
            return
        if not self._image_rect().contains(event.position()):
            self.backdrop_clicked.emit()
            event.accept()
            return
        super().mouseReleaseEvent(event)

    def paintEvent(self, event: QPaintEvent) -> None:  # noqa: ARG002, N802
        """Draw the fitted or zoomed picture, or the load message."""
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform, on=True)
        if self._pixmap.isNull():
            if self._message:
                painter.setPen(QColor("#FFFFFF"))
                painter.drawText(self.rect(), int(Qt.AlignmentFlag.AlignCenter), self._message)
            return
        target = self._image_rect()
        painter.drawPixmap(target, self._pixmap, QRectF(self._pixmap.rect()))

    def reset_zoom(self) -> None:
        """Return to the fitted size and clear pan."""
        self._zoom = 1.0
        self._offset = QPointF()
        self._drag_start = None
        self._did_drag = False
        self.setCursor(Qt.CursorShape.ArrowCursor)
        self.update()

    def set_pixmap(self, pixmap: QPixmap | None) -> None:
        """Show `pixmap` at the fitted size."""
        self._message = ""
        self._pixmap = QPixmap() if pixmap is None else QPixmap(pixmap)
        self.reset_zoom()

    def wheelEvent(self, event: QWheelEvent) -> None:  # noqa: N802
        """Zoom around the pointer when Ctrl is held."""
        if not event.modifiers() & Qt.KeyboardModifier.ControlModifier:
            event.ignore()
            return
        delta = event.angleDelta().y()
        if delta == 0:
            event.ignore()
            return
        factor = _ZOOM_STEP if delta > 0 else 1.0 / _ZOOM_STEP
        self.zoom_by(factor, anchor=event.position())
        event.accept()

    @property
    def zoom(self) -> float:
        """Current zoom factor. `1.0` is the fitted size."""
        return self._zoom

    def zoom_by(self, factor: float, *, anchor: QPointF | None = None) -> None:
        """Change zoom while keeping `anchor` fixed on the view."""
        old_zoom = self._zoom
        new_zoom = max(_MIN_ZOOM, min(_MAX_ZOOM, old_zoom * factor))
        if new_zoom == old_zoom:
            return
        center = QPointF(self.rect().center())
        pointer = anchor if anchor is not None else center
        relative = pointer - center - self._offset
        self._offset = pointer - center - relative * (new_zoom / old_zoom)
        self._zoom = new_zoom
        self.setCursor(Qt.CursorShape.OpenHandCursor if self._zoom > 1.0 else Qt.CursorShape.ArrowCursor)
        self.update()

    def _fit_size(self) -> tuple[float, float]:
        if self._pixmap.isNull():
            return 0.0, 0.0
        max_w = max(100.0, float(self.width() - _MARGIN_X * 2))
        max_h = max(100.0, float(self.height() - _MARGIN_TOP - _MARGIN_BOTTOM))
        width = float(self._pixmap.width())
        height = float(self._pixmap.height())
        if width <= 0 or height <= 0:
            return 0.0, 0.0
        scale = min(max_w / width, max_h / height, 1.0)
        return width * scale, height * scale

    def _image_rect(self) -> QRectF:
        width, height = self._fit_size()
        if width <= 0 or height <= 0:
            return QRectF()
        width *= self._zoom
        height *= self._zoom
        center = QPointF(self.rect().center()) + self._offset
        return QRectF(center.x() - width / 2, center.y() - height / 2, width, height)
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QtWidget | None = None) -> None
```

Create an empty zoomable picture surface.

<details>
<summary>Code:</summary>

```python
def __init__(self, parent: QtWidget | None = None) -> None:
        super().__init__(parent)
        self.setMouseTracking(True)
        self.setCursor(Qt.CursorShape.ArrowCursor)
        self._pixmap = QPixmap()
        self._message = ""
        self._zoom = 1.0
        self._offset = QPointF()
        self._drag_start: QPointF | None = None
        self._drag_origin = QPointF()
        self._did_drag = False
```

</details>

### ⚙️ Method `clear_image`

```python
def clear_image(self, message: str = '') -> None
```

Remove the picture and show `message` when it is not empty.

<details>
<summary>Code:</summary>

```python
def clear_image(self, message: str = "") -> None:
        self._pixmap = QPixmap()
        self._message = message
        self.reset_zoom()
```

</details>

### ⚙️ Method `mouseDoubleClickEvent`

```python
def mouseDoubleClickEvent(self, event: QMouseEvent) -> None
```

Close the lightbox on a left double-click.

<details>
<summary>Code:</summary>

```python
def mouseDoubleClickEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        if event.button() == Qt.MouseButton.LeftButton:
            self._drag_start = None
            self._did_drag = False
            self.backdrop_clicked.emit()
            event.accept()
            return
        super().mouseDoubleClickEvent(event)
```

</details>

### ⚙️ Method `mouseMoveEvent`

```python
def mouseMoveEvent(self, event: QMouseEvent) -> None
```

Pan the enlarged picture while dragging.

<details>
<summary>Code:</summary>

```python
def mouseMoveEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        if self._drag_start is not None:
            delta = event.position() - self._drag_start
            if abs(delta.x()) + abs(delta.y()) >= _DRAG_THRESHOLD:
                self._did_drag = True
            self._offset = self._drag_origin + delta
            self.update()
            event.accept()
            return
        super().mouseMoveEvent(event)
```

</details>

### ⚙️ Method `mousePressEvent`

```python
def mousePressEvent(self, event: QMouseEvent) -> None
```

Start panning when pressing the displayed picture.

<details>
<summary>Code:</summary>

```python
def mousePressEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        if event.button() == Qt.MouseButton.LeftButton and self._image_rect().contains(event.position()):
            self._drag_start = event.position()
            self._drag_origin = QPointF(self._offset)
            self._did_drag = False
            if self._zoom > 1.0:
                self.setCursor(Qt.CursorShape.ClosedHandCursor)
            event.accept()
            return
        super().mousePressEvent(event)
```

</details>

### ⚙️ Method `mouseReleaseEvent`

```python
def mouseReleaseEvent(self, event: QMouseEvent) -> None
```

Finish panning or close after a backdrop click.

<details>
<summary>Code:</summary>

```python
def mouseReleaseEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        if event.button() != Qt.MouseButton.LeftButton:
            super().mouseReleaseEvent(event)
            return
        was_dragging = self._drag_start is not None
        did_drag = self._did_drag
        self._drag_start = None
        self._did_drag = False
        self.setCursor(Qt.CursorShape.OpenHandCursor if self._zoom > 1.0 else Qt.CursorShape.ArrowCursor)
        if was_dragging or did_drag:
            event.accept()
            return
        if not self._image_rect().contains(event.position()):
            self.backdrop_clicked.emit()
            event.accept()
            return
        super().mouseReleaseEvent(event)
```

</details>

### ⚙️ Method `paintEvent`

```python
def paintEvent(self, event: QPaintEvent) -> None
```

Draw the fitted or zoomed picture, or the load message.

<details>
<summary>Code:</summary>

```python
def paintEvent(self, event: QPaintEvent) -> None:  # noqa: ARG002, N802
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform, on=True)
        if self._pixmap.isNull():
            if self._message:
                painter.setPen(QColor("#FFFFFF"))
                painter.drawText(self.rect(), int(Qt.AlignmentFlag.AlignCenter), self._message)
            return
        target = self._image_rect()
        painter.drawPixmap(target, self._pixmap, QRectF(self._pixmap.rect()))
```

</details>

### ⚙️ Method `reset_zoom`

```python
def reset_zoom(self) -> None
```

Return to the fitted size and clear pan.

<details>
<summary>Code:</summary>

```python
def reset_zoom(self) -> None:
        self._zoom = 1.0
        self._offset = QPointF()
        self._drag_start = None
        self._did_drag = False
        self.setCursor(Qt.CursorShape.ArrowCursor)
        self.update()
```

</details>

### ⚙️ Method `set_pixmap`

```python
def set_pixmap(self, pixmap: QPixmap | None) -> None
```

Show `pixmap` at the fitted size.

<details>
<summary>Code:</summary>

```python
def set_pixmap(self, pixmap: QPixmap | None) -> None:
        self._message = ""
        self._pixmap = QPixmap() if pixmap is None else QPixmap(pixmap)
        self.reset_zoom()
```

</details>

### ⚙️ Method `wheelEvent`

```python
def wheelEvent(self, event: QWheelEvent) -> None
```

Zoom around the pointer when Ctrl is held.

<details>
<summary>Code:</summary>

```python
def wheelEvent(self, event: QWheelEvent) -> None:  # noqa: N802
        if not event.modifiers() & Qt.KeyboardModifier.ControlModifier:
            event.ignore()
            return
        delta = event.angleDelta().y()
        if delta == 0:
            event.ignore()
            return
        factor = _ZOOM_STEP if delta > 0 else 1.0 / _ZOOM_STEP
        self.zoom_by(factor, anchor=event.position())
        event.accept()
```

</details>

### ⚙️ Method `zoom (property)`

```python
def zoom(self) -> float
```

Current zoom factor. `1.0` is the fitted size.

<details>
<summary>Code:</summary>

```python
def zoom(self) -> float:
        return self._zoom
```

</details>

### ⚙️ Method `zoom_by`

```python
def zoom_by(self, factor: float, *, anchor: QPointF | None = None) -> None
```

Change zoom while keeping `anchor` fixed on the view.

<details>
<summary>Code:</summary>

```python
def zoom_by(self, factor: float, *, anchor: QPointF | None = None) -> None:
        old_zoom = self._zoom
        new_zoom = max(_MIN_ZOOM, min(_MAX_ZOOM, old_zoom * factor))
        if new_zoom == old_zoom:
            return
        center = QPointF(self.rect().center())
        pointer = anchor if anchor is not None else center
        relative = pointer - center - self._offset
        self._offset = pointer - center - relative * (new_zoom / old_zoom)
        self._zoom = new_zoom
        self.setCursor(Qt.CursorShape.OpenHandCursor if self._zoom > 1.0 else Qt.CursorShape.ArrowCursor)
        self.update()
```

</details>
