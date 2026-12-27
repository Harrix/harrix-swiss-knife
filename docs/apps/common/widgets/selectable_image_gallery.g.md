---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `selectable_image_gallery.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `CheckedImageGalleryDialog`](#%EF%B8%8F-class-checkedimagegallerydialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `checked_items`](#%EF%B8%8F-method-checked_items)
  - [⚙️ Method `resizeEvent`](#%EF%B8%8F-method-resizeevent)
  - [⚙️ Method `unchecked_items`](#%EF%B8%8F-method-unchecked_items)
  - [⚙️ Method `unselected_rejected`](#%EF%B8%8F-method-unselected_rejected)
- [🏛️ Class `RasterPathLightboxDialog`](#%EF%B8%8F-class-rasterpathlightboxdialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-1)
  - [⚙️ Method `show_item`](#%EF%B8%8F-method-show_item)
- [🏛️ Class `SelectableGalleryItem`](#%EF%B8%8F-class-selectablegalleryitem)
- [🏛️ Class `SelectableImageGallery`](#%EF%B8%8F-class-selectableimagegallery)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-2)
  - [⚙️ Method `checked_items`](#%EF%B8%8F-method-checked_items-1)
  - [⚙️ Method `items`](#%EF%B8%8F-method-items)
  - [⚙️ Method `set_all_checked`](#%EF%B8%8F-method-set_all_checked)
  - [⚙️ Method `set_items`](#%EF%B8%8F-method-set_items)
  - [⚙️ Method `unchecked_items`](#%EF%B8%8F-method-unchecked_items-1)
- [🏛️ Class `SelectableImageTile`](#%EF%B8%8F-class-selectableimagetile)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-3)
  - [⚙️ Method `is_checked`](#%EF%B8%8F-method-is_checked)
  - [⚙️ Method `item`](#%EF%B8%8F-method-item)
  - [⚙️ Method `mouseDoubleClickEvent`](#%EF%B8%8F-method-mousedoubleclickevent)
  - [⚙️ Method `set_checked`](#%EF%B8%8F-method-set_checked)

</details>

## 🏛️ Class `CheckedImageGalleryDialog`

```python
class CheckedImageGalleryDialog(QDialog)
```

Modal picker over image thumbnails with checkboxes and lightbox preview.

<details>
<summary>Code:</summary>

```python
class CheckedImageGalleryDialog(QDialog):

    def __init__(
        self,
        parent: QWidget | None,
        *,
        title: str,
        caption: str,
        items: Sequence[SelectableGalleryItem],
        accept_label: str = "Continue",
        unselected_skip_label: str | None = None,
        unselected_reject_label: str | None = None,
    ) -> None:
        """Build the gallery dialog for `items`.

        When both unselected labels are set, unchecking any tile replaces
        `accept_label` with those two actions.

        """
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self.setWindowTitle(title)
        self.resize(980, 720)

        root = QVBoxLayout(self)
        root.setSpacing(12)

        intro = QLabel(caption, self)
        intro.setWordWrap(True)
        intro.setStyleSheet(f"color: {MUTED_TEXT};")
        root.addWidget(intro)

        toolbar = QHBoxLayout()
        select_all = QPushButton("Select all", self)
        select_all.setStyleSheet(button_idle_qss())
        select_all.clicked.connect(lambda: self._gallery.set_all_checked(checked=True))
        select_none = QPushButton("Select none", self)
        select_none.setStyleSheet(button_idle_qss())
        select_none.clicked.connect(lambda: self._gallery.set_all_checked(checked=False))
        toolbar.addWidget(select_all)
        toolbar.addWidget(select_none)
        toolbar.addStretch(1)
        root.addLayout(toolbar)

        self._gallery = SelectableImageGallery(self)
        self._gallery.set_items(items)
        root.addWidget(self._gallery, stretch=1)

        buttons = QDialogButtonBox(self)
        self._button_box = buttons
        self._cancel_button = buttons.addButton("Cancel", QDialogButtonBox.ButtonRole.RejectRole)
        self._accept_button = buttons.addButton(accept_label, QDialogButtonBox.ButtonRole.AcceptRole)
        self._cancel_button.clicked.connect(self.reject)
        self._accept_button.clicked.connect(self.accept)
        self._unselected_rejected = True
        self._skip_unselected_button: QAbstractButton | None = None
        self._reject_unselected_button: QAbstractButton | None = None
        if unselected_skip_label and unselected_reject_label:
            self._skip_unselected_button = buttons.addButton(
                unselected_skip_label,
                QDialogButtonBox.ButtonRole.ActionRole,
            )
            self._reject_unselected_button = buttons.addButton(
                unselected_reject_label,
                QDialogButtonBox.ButtonRole.AcceptRole,
            )
            self._skip_unselected_button.clicked.connect(self._accept_skip_unselected)
            self._reject_unselected_button.clicked.connect(self._accept_reject_unselected)
            self._gallery.checked_changed.connect(self._sync_unselected_buttons)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)
        self._sync_unselected_buttons()
        self._order_gallery_buttons()

    def checked_items(self) -> list[SelectableGalleryItem]:
        """Return items still checked when the dialog was accepted."""
        return self._gallery.checked_items()

    def resizeEvent(self, event: QResizeEvent) -> None:  # noqa: N802
        """Keep the flow layout reflowing with the dialog width."""
        super().resizeEvent(event)
        self._gallery.updateGeometry()

    def unchecked_items(self) -> list[SelectableGalleryItem]:
        """Return items unchecked when the dialog was accepted."""
        return self._gallery.unchecked_items()

    def unselected_rejected(self) -> bool:
        """Return whether unchecked items should be treated as permanently rejected."""
        return self._unselected_rejected

    def _accept_reject_unselected(self) -> None:
        """Accept the dialog and mark unchecked items as rejected."""
        self._unselected_rejected = True
        self.accept()

    def _accept_skip_unselected(self) -> None:
        """Accept the dialog and leave unchecked items for the next import."""
        self._unselected_rejected = False
        self.accept()

    def _order_gallery_buttons(self) -> None:
        """Keep Cancel, skip, reject, and parse in dismissive-to-affirmative order."""
        layout = self._button_box.layout()
        if not isinstance(layout, QBoxLayout):
            return
        for button in (
            self._cancel_button,
            self._skip_unselected_button,
            self._reject_unselected_button,
            self._accept_button,
        ):
            if button is not None:
                layout.addWidget(button)

    def _sync_unselected_buttons(self) -> None:
        """Show skip and reject actions only while some tiles are unchecked."""
        skip_button = self._skip_unselected_button
        reject_button = self._reject_unselected_button
        if skip_button is None or reject_button is None:
            return
        has_unselected = bool(self._gallery.unchecked_items())
        self._accept_button.setVisible(not has_unselected)
        skip_button.setVisible(has_unselected)
        reject_button.setVisible(has_unselected)
        self._accept_button.setDefault(not has_unselected)
        reject_button.setDefault(has_unselected)
        skip_button.setDefault(False)
        skip_button.setAutoDefault(False)
        self._order_gallery_buttons()
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None, *, title: str, caption: str, items: Sequence[SelectableGalleryItem], accept_label: str = 'Continue', unselected_skip_label: str | None = None, unselected_reject_label: str | None = None) -> None
```

Build the gallery dialog for [`items`](#%EF%B8%8F-method-items).

When both unselected labels are set, unchecking any tile replaces
`accept_label` with those two actions.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        parent: QWidget | None,
        *,
        title: str,
        caption: str,
        items: Sequence[SelectableGalleryItem],
        accept_label: str = "Continue",
        unselected_skip_label: str | None = None,
        unselected_reject_label: str | None = None,
    ) -> None:
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self.setWindowTitle(title)
        self.resize(980, 720)

        root = QVBoxLayout(self)
        root.setSpacing(12)

        intro = QLabel(caption, self)
        intro.setWordWrap(True)
        intro.setStyleSheet(f"color: {MUTED_TEXT};")
        root.addWidget(intro)

        toolbar = QHBoxLayout()
        select_all = QPushButton("Select all", self)
        select_all.setStyleSheet(button_idle_qss())
        select_all.clicked.connect(lambda: self._gallery.set_all_checked(checked=True))
        select_none = QPushButton("Select none", self)
        select_none.setStyleSheet(button_idle_qss())
        select_none.clicked.connect(lambda: self._gallery.set_all_checked(checked=False))
        toolbar.addWidget(select_all)
        toolbar.addWidget(select_none)
        toolbar.addStretch(1)
        root.addLayout(toolbar)

        self._gallery = SelectableImageGallery(self)
        self._gallery.set_items(items)
        root.addWidget(self._gallery, stretch=1)

        buttons = QDialogButtonBox(self)
        self._button_box = buttons
        self._cancel_button = buttons.addButton("Cancel", QDialogButtonBox.ButtonRole.RejectRole)
        self._accept_button = buttons.addButton(accept_label, QDialogButtonBox.ButtonRole.AcceptRole)
        self._cancel_button.clicked.connect(self.reject)
        self._accept_button.clicked.connect(self.accept)
        self._unselected_rejected = True
        self._skip_unselected_button: QAbstractButton | None = None
        self._reject_unselected_button: QAbstractButton | None = None
        if unselected_skip_label and unselected_reject_label:
            self._skip_unselected_button = buttons.addButton(
                unselected_skip_label,
                QDialogButtonBox.ButtonRole.ActionRole,
            )
            self._reject_unselected_button = buttons.addButton(
                unselected_reject_label,
                QDialogButtonBox.ButtonRole.AcceptRole,
            )
            self._skip_unselected_button.clicked.connect(self._accept_skip_unselected)
            self._reject_unselected_button.clicked.connect(self._accept_reject_unselected)
            self._gallery.checked_changed.connect(self._sync_unselected_buttons)
        root.addWidget(buttons)
        apply_lucide_dialog_buttons(buttons)
        self._sync_unselected_buttons()
        self._order_gallery_buttons()
```

</details>

### ⚙️ Method `checked_items`

```python
def checked_items(self) -> list[SelectableGalleryItem]
```

Return items still checked when the dialog was accepted.

<details>
<summary>Code:</summary>

```python
def checked_items(self) -> list[SelectableGalleryItem]:
        return self._gallery.checked_items()
```

</details>

### ⚙️ Method `resizeEvent`

```python
def resizeEvent(self, event: QResizeEvent) -> None
```

Keep the flow layout reflowing with the dialog width.

<details>
<summary>Code:</summary>

```python
def resizeEvent(self, event: QResizeEvent) -> None:  # noqa: N802
        super().resizeEvent(event)
        self._gallery.updateGeometry()
```

</details>

### ⚙️ Method `unchecked_items`

```python
def unchecked_items(self) -> list[SelectableGalleryItem]
```

Return items unchecked when the dialog was accepted.

<details>
<summary>Code:</summary>

```python
def unchecked_items(self) -> list[SelectableGalleryItem]:
        return self._gallery.unchecked_items()
```

</details>

### ⚙️ Method `unselected_rejected`

```python
def unselected_rejected(self) -> bool
```

Return whether unchecked items should be treated as permanently rejected.

<details>
<summary>Code:</summary>

```python
def unselected_rejected(self) -> bool:
        return self._unselected_rejected
```

</details>

## 🏛️ Class `RasterPathLightboxDialog`

```python
class RasterPathLightboxDialog(AppWindowLightboxDialog)
```

Browse raster image paths inside the owner application window.

<details>
<summary>Code:</summary>

```python
class RasterPathLightboxDialog(AppWindowLightboxDialog):

    def __init__(
        self,
        paths: Sequence[Path],
        *,
        current_index: int = 0,
        parent: QWidget | None = None,
    ) -> None:
        """Build a multi-image lightbox for `paths`."""
        self._paths = [Path(path) for path in paths]
        super().__init__(parent, item_count=len(self._paths), current_index=current_index)
        self._label = QLabel(self)
        self._label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._label.setStyleSheet("background: transparent; border: none; color: white;")
        self.attach_content(self._label)
        self.finish_setup()

    def show_item(self, index: int) -> None:
        """Load and fit the image at `index`."""
        if not self._paths or index < 0 or index >= len(self._paths):
            self._label.clear()
            self._label.setText(self.empty_caption())
            self.set_caption("")
            return
        path = self._paths[index]
        pixmap = load_image_pixmap(path)
        rect = self.chrome_rect().adjusted(48, 64, -48, -72)
        max_w = max(100, rect.width())
        max_h = max(100, rect.height())
        if pixmap is None or pixmap.isNull():
            self._label.clear()
            self._label.setText(f"Could not load image:\n{path}")
        else:
            display = pixmap
            if pixmap.width() > max_w or pixmap.height() > max_h:
                display = pixmap.scaled(
                    max_w,
                    max_h,
                    Qt.AspectRatioMode.KeepAspectRatio,
                    Qt.TransformationMode.SmoothTransformation,
                )
            self._label.setPixmap(display)
        self.set_caption(f"{path.name}  ({index + 1}/{len(self._paths)})")
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, paths: Sequence[Path], *, current_index: int = 0, parent: QWidget | None = None) -> None
```

Build a multi-image lightbox for `paths`.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        paths: Sequence[Path],
        *,
        current_index: int = 0,
        parent: QWidget | None = None,
    ) -> None:
        self._paths = [Path(path) for path in paths]
        super().__init__(parent, item_count=len(self._paths), current_index=current_index)
        self._label = QLabel(self)
        self._label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._label.setStyleSheet("background: transparent; border: none; color: white;")
        self.attach_content(self._label)
        self.finish_setup()
```

</details>

### ⚙️ Method `show_item`

```python
def show_item(self, index: int) -> None
```

Load and fit the image at `index`.

<details>
<summary>Code:</summary>

```python
def show_item(self, index: int) -> None:
        if not self._paths or index < 0 or index >= len(self._paths):
            self._label.clear()
            self._label.setText(self.empty_caption())
            self.set_caption("")
            return
        path = self._paths[index]
        pixmap = load_image_pixmap(path)
        rect = self.chrome_rect().adjusted(48, 64, -48, -72)
        max_w = max(100, rect.width())
        max_h = max(100, rect.height())
        if pixmap is None or pixmap.isNull():
            self._label.clear()
            self._label.setText(f"Could not load image:\n{path}")
        else:
            display = pixmap
            if pixmap.width() > max_w or pixmap.height() > max_h:
                display = pixmap.scaled(
                    max_w,
                    max_h,
                    Qt.AspectRatioMode.KeepAspectRatio,
                    Qt.TransformationMode.SmoothTransformation,
                )
            self._label.setPixmap(display)
        self.set_caption(f"{path.name}  ({index + 1}/{len(self._paths)})")
```

</details>

## 🏛️ Class `SelectableGalleryItem`

```python
class SelectableGalleryItem
```

One gallery row: local image path plus optional caption and opaque key.

<details>
<summary>Code:</summary>

```python
class SelectableGalleryItem:

    path: Path
    checked: bool = True
    caption: str = ""
    key: str = ""
```

</details>

## 🏛️ Class `SelectableImageGallery`

```python
class SelectableImageGallery(QWidget)
```

Scrollable wrapping grid of selectable image thumbnails.

<details>
<summary>Code:</summary>

```python
class SelectableImageGallery(QWidget):

    checked_changed = Signal()

    def __init__(self, parent: QWidget | None = None) -> None:
        """Create an empty gallery; call `set_items` to fill it."""
        super().__init__(parent)
        self._tiles: list[SelectableImageTile] = []
        self._paths: list[Path] = []

        root = QVBoxLayout(self)
        root.setContentsMargins(0, 0, 0, 0)
        root.setSpacing(0)

        self._scroll = _WidthFillingScrollArea(self)
        self._scroll.setWidgetResizable(True)
        self._scroll.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        self._scroll.setFrameShape(QScrollArea.Shape.NoFrame)
        self._host = _FlowGalleryHost(self._scroll)
        self._flow = FlowLayout(self._host, margin=0, h_spacing=12, v_spacing=12)
        self._scroll.setWidget(self._host)
        root.addWidget(self._scroll)

    def checked_items(self) -> list[SelectableGalleryItem]:
        """Return currently checked gallery items."""
        return [tile.item() for tile in self._tiles if tile.is_checked()]

    def items(self) -> list[SelectableGalleryItem]:
        """Return all gallery items with current checkbox states."""
        return [tile.item() for tile in self._tiles]

    def set_all_checked(self, *, checked: bool) -> None:
        """Check or uncheck every tile."""
        for tile in self._tiles:
            tile.set_checked(checked=checked)
        self.checked_changed.emit()

    def set_items(self, items: Sequence[SelectableGalleryItem]) -> None:
        """Replace gallery contents with `items`."""
        while self._flow.count():
            taken = self._flow.takeAt(0)
            widget = taken.widget() if taken is not None else None
            if widget is not None:
                widget.deleteLater()
        self._tiles.clear()
        self._paths = [item.path for item in items]
        for item in items:
            tile = SelectableImageTile(item, self._host)
            tile.preview_requested.connect(self._on_preview_requested)
            tile.checked_changed.connect(self.checked_changed)
            self._flow.addWidget(tile)
            self._tiles.append(tile)
        self._scroll.updateGeometry()
        self._host.updateGeometry()

    def unchecked_items(self) -> list[SelectableGalleryItem]:
        """Return currently unchecked gallery items."""
        return [tile.item() for tile in self._tiles if not tile.is_checked()]

    def _on_preview_requested(self, path: object) -> None:
        if not isinstance(path, Path):
            return
        try:
            index = self._paths.index(path)
        except ValueError:
            index = 0
        dialog = RasterPathLightboxDialog(self._paths, current_index=index, parent=self.window())
        dialog.exec()
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None = None) -> None
```

Create an empty gallery; call [`set_items`](#%EF%B8%8F-method-set_items) to fill it.

<details>
<summary>Code:</summary>

```python
def __init__(self, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        self._tiles: list[SelectableImageTile] = []
        self._paths: list[Path] = []

        root = QVBoxLayout(self)
        root.setContentsMargins(0, 0, 0, 0)
        root.setSpacing(0)

        self._scroll = _WidthFillingScrollArea(self)
        self._scroll.setWidgetResizable(True)
        self._scroll.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        self._scroll.setFrameShape(QScrollArea.Shape.NoFrame)
        self._host = _FlowGalleryHost(self._scroll)
        self._flow = FlowLayout(self._host, margin=0, h_spacing=12, v_spacing=12)
        self._scroll.setWidget(self._host)
        root.addWidget(self._scroll)
```

</details>

### ⚙️ Method `checked_items`

```python
def checked_items(self) -> list[SelectableGalleryItem]
```

Return currently checked gallery items.

<details>
<summary>Code:</summary>

```python
def checked_items(self) -> list[SelectableGalleryItem]:
        return [tile.item() for tile in self._tiles if tile.is_checked()]
```

</details>

### ⚙️ Method `items`

```python
def items(self) -> list[SelectableGalleryItem]
```

Return all gallery items with current checkbox states.

<details>
<summary>Code:</summary>

```python
def items(self) -> list[SelectableGalleryItem]:
        return [tile.item() for tile in self._tiles]
```

</details>

### ⚙️ Method `set_all_checked`

```python
def set_all_checked(self, *, checked: bool) -> None
```

Check or uncheck every tile.

<details>
<summary>Code:</summary>

```python
def set_all_checked(self, *, checked: bool) -> None:
        for tile in self._tiles:
            tile.set_checked(checked=checked)
        self.checked_changed.emit()
```

</details>

### ⚙️ Method `set_items`

```python
def set_items(self, items: Sequence[SelectableGalleryItem]) -> None
```

Replace gallery contents with [`items`](#%EF%B8%8F-method-items).

<details>
<summary>Code:</summary>

```python
def set_items(self, items: Sequence[SelectableGalleryItem]) -> None:
        while self._flow.count():
            taken = self._flow.takeAt(0)
            widget = taken.widget() if taken is not None else None
            if widget is not None:
                widget.deleteLater()
        self._tiles.clear()
        self._paths = [item.path for item in items]
        for item in items:
            tile = SelectableImageTile(item, self._host)
            tile.preview_requested.connect(self._on_preview_requested)
            tile.checked_changed.connect(self.checked_changed)
            self._flow.addWidget(tile)
            self._tiles.append(tile)
        self._scroll.updateGeometry()
        self._host.updateGeometry()
```

</details>

### ⚙️ Method `unchecked_items`

```python
def unchecked_items(self) -> list[SelectableGalleryItem]
```

Return currently unchecked gallery items.

<details>
<summary>Code:</summary>

```python
def unchecked_items(self) -> list[SelectableGalleryItem]:
        return [tile.item() for tile in self._tiles if not tile.is_checked()]
```

</details>

## 🏛️ Class `SelectableImageTile`

```python
class SelectableImageTile(QWidget)
```

One checkbox thumbnail; double-click requests a fullscreen preview.

<details>
<summary>Code:</summary>

```python
class SelectableImageTile(QWidget):

    preview_requested = Signal(object)
    checked_changed = Signal()

    def __init__(self, item: SelectableGalleryItem, parent: QWidget | None = None) -> None:
        """Build a tile for `item`."""
        super().__init__(parent)
        self._item = item
        caption = item.caption.strip() or item.path.name
        self.setFixedWidth(_TILE_WIDTH)
        self.setCursor(Qt.CursorShape.PointingHandCursor)
        self.setToolTip(f"{item.path.name}\nDouble-click to preview")
        self.setStyleSheet(
            f"SelectableImageTile {{ border: 1px solid {INPUT_BORDER}; border-radius: 8px; background: #ffffff;}}"
        )

        root = QVBoxLayout(self)
        root.setContentsMargins(_TILE_PAD, _TILE_PAD, _TILE_PAD, _TILE_PAD)
        root.setSpacing(6)

        top = QHBoxLayout()
        top.setContentsMargins(0, 0, 0, 0)
        top.setSpacing(4)
        self._check = QCheckBox(self)
        self._check.setChecked(item.checked)
        self._check.toggled.connect(self._on_toggled)
        self._check.setText("")
        self._check.setToolTip(item.path.name)
        top.addWidget(self._check, 0, Qt.AlignmentFlag.AlignTop)
        self._caption = QLabel(caption, self)
        caption_font = QFont(self._caption.font())
        caption_font.setPointSize(_CAPTION_POINT_SIZE)
        self._caption.setFont(caption_font)
        self._caption.setWordWrap(True)
        self._caption.setAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignTop)
        self._caption.setStyleSheet(f"color: {MUTED_TEXT};")
        self._caption.setToolTip(item.path.name)
        top.addWidget(self._caption, 1)
        root.addLayout(top)

        self._image = QLabel(self)
        self._image.setFixedSize(_THUMB_SIDE, _THUMB_SIDE)
        self._image.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._image.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents, on=True)
        pixmap = load_image_pixmap(item.path)
        if pixmap is not None and not pixmap.isNull():
            self._image.setPixmap(
                pixmap.scaled(
                    QSize(_THUMB_SIDE, _THUMB_SIDE),
                    Qt.AspectRatioMode.KeepAspectRatio,
                    Qt.TransformationMode.SmoothTransformation,
                )
            )
        else:
            self._image.setText("?")
            self._image.setStyleSheet(f"color: {MUTED_TEXT};")
        root.addWidget(self._image, alignment=Qt.AlignmentFlag.AlignCenter)

    def is_checked(self) -> bool:
        """Return whether the tile checkbox is checked."""
        return self._check.isChecked()

    def item(self) -> SelectableGalleryItem:
        """Return the source gallery item with the current checked state."""
        return SelectableGalleryItem(
            path=self._item.path,
            checked=self._check.isChecked(),
            caption=self._item.caption,
            key=self._item.key,
        )

    def mouseDoubleClickEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Ask the gallery to open a lightbox for this tile."""
        if event.button() == Qt.MouseButton.LeftButton:
            self.preview_requested.emit(self._item.path)
            event.accept()
            return
        super().mouseDoubleClickEvent(event)

    def set_checked(self, *, checked: bool) -> None:
        """Set the checkbox without treating it as a user interaction side effect."""
        self._check.setChecked(checked)

    def _on_toggled(self, *_args: object) -> None:
        self.checked_changed.emit()
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, item: SelectableGalleryItem, parent: QWidget | None = None) -> None
```

Build a tile for [`item`](#%EF%B8%8F-method-item).

<details>
<summary>Code:</summary>

```python
def __init__(self, item: SelectableGalleryItem, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        self._item = item
        caption = item.caption.strip() or item.path.name
        self.setFixedWidth(_TILE_WIDTH)
        self.setCursor(Qt.CursorShape.PointingHandCursor)
        self.setToolTip(f"{item.path.name}\nDouble-click to preview")
        self.setStyleSheet(
            f"SelectableImageTile {{ border: 1px solid {INPUT_BORDER}; border-radius: 8px; background: #ffffff;}}"
        )

        root = QVBoxLayout(self)
        root.setContentsMargins(_TILE_PAD, _TILE_PAD, _TILE_PAD, _TILE_PAD)
        root.setSpacing(6)

        top = QHBoxLayout()
        top.setContentsMargins(0, 0, 0, 0)
        top.setSpacing(4)
        self._check = QCheckBox(self)
        self._check.setChecked(item.checked)
        self._check.toggled.connect(self._on_toggled)
        self._check.setText("")
        self._check.setToolTip(item.path.name)
        top.addWidget(self._check, 0, Qt.AlignmentFlag.AlignTop)
        self._caption = QLabel(caption, self)
        caption_font = QFont(self._caption.font())
        caption_font.setPointSize(_CAPTION_POINT_SIZE)
        self._caption.setFont(caption_font)
        self._caption.setWordWrap(True)
        self._caption.setAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignTop)
        self._caption.setStyleSheet(f"color: {MUTED_TEXT};")
        self._caption.setToolTip(item.path.name)
        top.addWidget(self._caption, 1)
        root.addLayout(top)

        self._image = QLabel(self)
        self._image.setFixedSize(_THUMB_SIDE, _THUMB_SIDE)
        self._image.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._image.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents, on=True)
        pixmap = load_image_pixmap(item.path)
        if pixmap is not None and not pixmap.isNull():
            self._image.setPixmap(
                pixmap.scaled(
                    QSize(_THUMB_SIDE, _THUMB_SIDE),
                    Qt.AspectRatioMode.KeepAspectRatio,
                    Qt.TransformationMode.SmoothTransformation,
                )
            )
        else:
            self._image.setText("?")
            self._image.setStyleSheet(f"color: {MUTED_TEXT};")
        root.addWidget(self._image, alignment=Qt.AlignmentFlag.AlignCenter)
```

</details>

### ⚙️ Method `is_checked`

```python
def is_checked(self) -> bool
```

Return whether the tile checkbox is checked.

<details>
<summary>Code:</summary>

```python
def is_checked(self) -> bool:
        return self._check.isChecked()
```

</details>

### ⚙️ Method `item`

```python
def item(self) -> SelectableGalleryItem
```

Return the source gallery item with the current checked state.

<details>
<summary>Code:</summary>

```python
def item(self) -> SelectableGalleryItem:
        return SelectableGalleryItem(
            path=self._item.path,
            checked=self._check.isChecked(),
            caption=self._item.caption,
            key=self._item.key,
        )
```

</details>

### ⚙️ Method `mouseDoubleClickEvent`

```python
def mouseDoubleClickEvent(self, event: QMouseEvent) -> None
```

Ask the gallery to open a lightbox for this tile.

<details>
<summary>Code:</summary>

```python
def mouseDoubleClickEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        if event.button() == Qt.MouseButton.LeftButton:
            self.preview_requested.emit(self._item.path)
            event.accept()
            return
        super().mouseDoubleClickEvent(event)
```

</details>

### ⚙️ Method `set_checked`

```python
def set_checked(self, *, checked: bool) -> None
```

Set the checkbox without treating it as a user interaction side effect.

<details>
<summary>Code:</summary>

```python
def set_checked(self, *, checked: bool) -> None:
        self._check.setChecked(checked)
```

</details>
