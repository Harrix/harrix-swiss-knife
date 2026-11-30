---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `image_thumbnail_item.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `ImageThumbnailItem`](#%EF%B8%8F-class-imagethumbnailitem)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `display_side`](#%EF%B8%8F-method-display_side)
  - [⚙️ Method `mouseReleaseEvent`](#%EF%B8%8F-method-mousereleaseevent)
  - [⚙️ Method `set_display_bounds`](#%EF%B8%8F-method-set_display_bounds)
  - [⚙️ Method `set_display_side`](#%EF%B8%8F-method-set_display_side)
  - [⚙️ Method `set_marked_for_removal`](#%EF%B8%8F-method-set_marked_for_removal)

</details>

## 🏛️ Class `ImageThumbnailItem`

```python
class ImageThumbnailItem(QFrame)
```

Single image thumbnail with a compact remove (or soft-remove / undo) control.

The tile sizes itself to the scaled pixmap so tall or wide images stay fully
visible (aspect-fit). Bounds come from [`set_display_bounds`](#%EF%B8%8F-method-set_display_bounds) / [`set_display_side`](#%EF%B8%8F-method-set_display_side).

<details>
<summary>Code:</summary>

```python
class ImageThumbnailItem(QFrame):

    def __init__(
        self,
        image_path: str,
        *,
        on_hard_remove: Callable[[str], None],
        soft_remove: bool = False,
        on_soft_removal_changed: Callable[..., None] | None = None,
        parent: QWidget | None = None,
    ) -> None:
        """Build a thumbnail tile with remove / undo controls."""
        super().__init__(parent)
        self.image_path = image_path
        self._on_hard_remove = on_hard_remove
        self._soft_remove = soft_remove
        self._on_soft_removal_changed = on_soft_removal_changed
        self._marked_for_removal = False
        self._max_w = THUMB_SIZE_MIN
        self._max_h = THUMB_SIZE_MIN
        self._source_pixmap: QPixmap | None = None
        self.setFrameShape(QFrame.Shape.NoFrame)
        self.setStyleSheet("ImageThumbnailItem { border: none; background: transparent; }")
        self.setCursor(Qt.CursorShape.PointingHandCursor)
        self.setToolTip("Click to preview")

        grid = QGridLayout(self)
        grid.setContentsMargins(_PAD // 2, _PAD // 2, _PAD // 2, _PAD // 2)
        grid.setSpacing(0)

        self._thumb_label = QLabel()
        self._thumb_label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._thumb_label.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents, on=True)
        pixmap = load_image_pixmap(image_path)
        if pixmap is not None and not pixmap.isNull():
            self._source_pixmap = pixmap
        else:
            self._thumb_label.setText(Path(image_path).name)
        grid.addWidget(self._thumb_label, 0, 0)

        remove_btn = QToolButton()
        remove_btn.setObjectName("imageThumbRemove")
        remove_btn.setFixedSize(_REMOVE_BTN_SIZE, _REMOVE_BTN_SIZE)
        remove_btn.setIconSize(QSize(_REMOVE_ICON_SIZE, _REMOVE_ICON_SIZE))
        remove_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        remove_btn.setAutoRaise(True)
        remove_btn.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        remove_btn.setStyleSheet(_REMOVE_BUTTON_STYLE)
        remove_btn.setToolTip("Remove image" if not soft_remove else "Mark for removal")
        apply_lucide_button_icon(
            remove_btn,
            _REMOVE_ICON,
            icon_size=_REMOVE_ICON_SIZE,
            color=QColor(BUTTON_DANGER_BG),
        )
        remove_btn.clicked.connect(self._handle_remove_clicked)
        grid.addWidget(remove_btn, 0, 0, Qt.AlignmentFlag.AlignTop | Qt.AlignmentFlag.AlignRight)
        self._remove_button = remove_btn
        self._apply_pixmap()

    def display_side(self) -> int:
        """Return the larger bound used for aspect-fit scaling."""
        return max(self._max_w, self._max_h)

    def mouseReleaseEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Open lightbox on left click; ignore clicks on the remove button."""
        if event.button() == Qt.MouseButton.LeftButton:
            child = self.childAt(event.position().toPoint())
            if child is self._remove_button or (child is not None and self._remove_button.isAncestorOf(child)):
                super().mouseReleaseEvent(event)
                return
            show_image_lightbox(self.image_path, parent=self.window())
            event.accept()
            return
        super().mouseReleaseEvent(event)

    def set_display_bounds(self, max_width: int, max_height: int) -> None:
        """Fit the full image inside the given width and height without cropping."""
        # Allow below THUMB_SIZE_MIN when the drop zone is short — never clip.
        max_width = max(8, int(max_width))
        max_height = max(8, int(max_height))
        if max_width == self._max_w and max_height == self._max_h and self.width() > 0 and self.height() > 0:
            return
        self._max_w = max_width
        self._max_h = max_height
        self._apply_pixmap()

    def set_display_side(self, side: int) -> None:
        """Fit the full image inside a square bound of the given side length."""
        self.set_display_bounds(max(THUMB_SIZE_MIN, side), max(THUMB_SIZE_MIN, side))

    def set_marked_for_removal(self, *, marked: bool) -> None:
        """Gray out the thumbnail when marked for removal; show undo control."""
        if not self._soft_remove:
            return
        self._marked_for_removal = marked
        if marked:
            effect = QGraphicsOpacityEffect(self)
            effect.setOpacity(0.35)
            self.setGraphicsEffect(effect)
            self._remove_button.setStyleSheet(_UNDO_BUTTON_STYLE)
            apply_lucide_button_icon(
                self._remove_button,
                _UNDO_ICON,
                icon_size=_REMOVE_ICON_SIZE,
                color=QColor(BUTTON_SUCCESS_BG),
            )
            self._remove_button.setToolTip("Undo removal")
            self.setToolTip("Marked for removal — undo or save to delete from the note")
        else:
            self.setGraphicsEffect(None)  # ty: ignore[invalid-argument-type]
            self._remove_button.setStyleSheet(_REMOVE_BUTTON_STYLE)
            apply_lucide_button_icon(
                self._remove_button,
                _REMOVE_ICON,
                icon_size=_REMOVE_ICON_SIZE,
                color=QColor(BUTTON_DANGER_BG),
            )
            self._remove_button.setToolTip("Mark for removal")
            self.setToolTip("Click to preview")

    def _apply_pixmap(self) -> None:
        pixmap = self._source_pixmap
        content_w = max(8, self._max_w - _PAD)
        content_h = max(8, self._max_h - _PAD)
        if pixmap is None or pixmap.isNull():
            self.setFixedSize(self._max_w, self._max_h)
            return
        scaled = pixmap.scaled(
            content_w,
            content_h,
            Qt.AspectRatioMode.KeepAspectRatio,
            Qt.TransformationMode.SmoothTransformation,
        )
        self._thumb_label.setPixmap(scaled)
        self._thumb_label.setFixedSize(scaled.size())
        # Tile matches the visible pixmap so the drop zone cannot clip top/bottom.
        self.setFixedSize(scaled.width() + _PAD, scaled.height() + _PAD)

    def _handle_remove_clicked(self) -> None:
        if self._soft_remove:
            self.set_marked_for_removal(marked=not self._marked_for_removal)
            if self._on_soft_removal_changed is not None:
                self._on_soft_removal_changed(self.image_path, marked=self._marked_for_removal)
            return
        self._on_hard_remove(self.image_path)
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, image_path: str, *, on_hard_remove: Callable[[str], None], soft_remove: bool = False, on_soft_removal_changed: Callable[..., None] | None = None, parent: QWidget | None = None) -> None
```

Build a thumbnail tile with remove / undo controls.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        image_path: str,
        *,
        on_hard_remove: Callable[[str], None],
        soft_remove: bool = False,
        on_soft_removal_changed: Callable[..., None] | None = None,
        parent: QWidget | None = None,
    ) -> None:
        super().__init__(parent)
        self.image_path = image_path
        self._on_hard_remove = on_hard_remove
        self._soft_remove = soft_remove
        self._on_soft_removal_changed = on_soft_removal_changed
        self._marked_for_removal = False
        self._max_w = THUMB_SIZE_MIN
        self._max_h = THUMB_SIZE_MIN
        self._source_pixmap: QPixmap | None = None
        self.setFrameShape(QFrame.Shape.NoFrame)
        self.setStyleSheet("ImageThumbnailItem { border: none; background: transparent; }")
        self.setCursor(Qt.CursorShape.PointingHandCursor)
        self.setToolTip("Click to preview")

        grid = QGridLayout(self)
        grid.setContentsMargins(_PAD // 2, _PAD // 2, _PAD // 2, _PAD // 2)
        grid.setSpacing(0)

        self._thumb_label = QLabel()
        self._thumb_label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._thumb_label.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents, on=True)
        pixmap = load_image_pixmap(image_path)
        if pixmap is not None and not pixmap.isNull():
            self._source_pixmap = pixmap
        else:
            self._thumb_label.setText(Path(image_path).name)
        grid.addWidget(self._thumb_label, 0, 0)

        remove_btn = QToolButton()
        remove_btn.setObjectName("imageThumbRemove")
        remove_btn.setFixedSize(_REMOVE_BTN_SIZE, _REMOVE_BTN_SIZE)
        remove_btn.setIconSize(QSize(_REMOVE_ICON_SIZE, _REMOVE_ICON_SIZE))
        remove_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        remove_btn.setAutoRaise(True)
        remove_btn.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        remove_btn.setStyleSheet(_REMOVE_BUTTON_STYLE)
        remove_btn.setToolTip("Remove image" if not soft_remove else "Mark for removal")
        apply_lucide_button_icon(
            remove_btn,
            _REMOVE_ICON,
            icon_size=_REMOVE_ICON_SIZE,
            color=QColor(BUTTON_DANGER_BG),
        )
        remove_btn.clicked.connect(self._handle_remove_clicked)
        grid.addWidget(remove_btn, 0, 0, Qt.AlignmentFlag.AlignTop | Qt.AlignmentFlag.AlignRight)
        self._remove_button = remove_btn
        self._apply_pixmap()
```

</details>

### ⚙️ Method `display_side`

```python
def display_side(self) -> int
```

Return the larger bound used for aspect-fit scaling.

<details>
<summary>Code:</summary>

```python
def display_side(self) -> int:
        return max(self._max_w, self._max_h)
```

</details>

### ⚙️ Method `mouseReleaseEvent`

```python
def mouseReleaseEvent(self, event: QMouseEvent) -> None
```

Open lightbox on left click; ignore clicks on the remove button.

<details>
<summary>Code:</summary>

```python
def mouseReleaseEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        if event.button() == Qt.MouseButton.LeftButton:
            child = self.childAt(event.position().toPoint())
            if child is self._remove_button or (child is not None and self._remove_button.isAncestorOf(child)):
                super().mouseReleaseEvent(event)
                return
            show_image_lightbox(self.image_path, parent=self.window())
            event.accept()
            return
        super().mouseReleaseEvent(event)
```

</details>

### ⚙️ Method `set_display_bounds`

```python
def set_display_bounds(self, max_width: int, max_height: int) -> None
```

Fit the full image inside the given width and height without cropping.

<details>
<summary>Code:</summary>

```python
def set_display_bounds(self, max_width: int, max_height: int) -> None:
        # Allow below THUMB_SIZE_MIN when the drop zone is short — never clip.
        max_width = max(8, int(max_width))
        max_height = max(8, int(max_height))
        if max_width == self._max_w and max_height == self._max_h and self.width() > 0 and self.height() > 0:
            return
        self._max_w = max_width
        self._max_h = max_height
        self._apply_pixmap()
```

</details>

### ⚙️ Method `set_display_side`

```python
def set_display_side(self, side: int) -> None
```

Fit the full image inside a square bound of the given side length.

<details>
<summary>Code:</summary>

```python
def set_display_side(self, side: int) -> None:
        self.set_display_bounds(max(THUMB_SIZE_MIN, side), max(THUMB_SIZE_MIN, side))
```

</details>

### ⚙️ Method `set_marked_for_removal`

```python
def set_marked_for_removal(self, *, marked: bool) -> None
```

Gray out the thumbnail when marked for removal; show undo control.

<details>
<summary>Code:</summary>

```python
def set_marked_for_removal(self, *, marked: bool) -> None:
        if not self._soft_remove:
            return
        self._marked_for_removal = marked
        if marked:
            effect = QGraphicsOpacityEffect(self)
            effect.setOpacity(0.35)
            self.setGraphicsEffect(effect)
            self._remove_button.setStyleSheet(_UNDO_BUTTON_STYLE)
            apply_lucide_button_icon(
                self._remove_button,
                _UNDO_ICON,
                icon_size=_REMOVE_ICON_SIZE,
                color=QColor(BUTTON_SUCCESS_BG),
            )
            self._remove_button.setToolTip("Undo removal")
            self.setToolTip("Marked for removal — undo or save to delete from the note")
        else:
            self.setGraphicsEffect(None)  # ty: ignore[invalid-argument-type]
            self._remove_button.setStyleSheet(_REMOVE_BUTTON_STYLE)
            apply_lucide_button_icon(
                self._remove_button,
                _REMOVE_ICON,
                icon_size=_REMOVE_ICON_SIZE,
                color=QColor(BUTTON_DANGER_BG),
            )
            self._remove_button.setToolTip("Mark for removal")
            self.setToolTip("Click to preview")
```

</details>
