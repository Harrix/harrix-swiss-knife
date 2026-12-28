---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `image_lightbox_dialog.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `ImageLightboxDialog`](#%EF%B8%8F-class-imagelightboxdialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `keyPressEvent`](#%EF%B8%8F-method-keypressevent)
  - [⚙️ Method `mouseDoubleClickEvent`](#%EF%B8%8F-method-mousedoubleclickevent)
  - [⚙️ Method `resizeEvent`](#%EF%B8%8F-method-resizeevent)
- [🔧 Function `show_image_lightbox`](#-function-show_image_lightbox)

</details>

## 🏛️ Class `ImageLightboxDialog`

```python
class ImageLightboxDialog(QDialog)
```

Show an image at native size or fitted to the screen, with close / Escape.

<details>
<summary>Code:</summary>

```python
class ImageLightboxDialog(QDialog):

    def __init__(self, image_path: str | Path, parent: QWidget | None = None) -> None:
        """Build a modal dark overlay centered on the available screen."""
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self.setWindowTitle(Path(image_path).name)
        self.setWindowFlags(
            Qt.WindowType.Dialog | Qt.WindowType.FramelessWindowHint | Qt.WindowType.WindowStaysOnTopHint
        )
        self.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground, on=False)
        self.setStyleSheet("ImageLightboxDialog { background-color: rgba(0, 0, 0, 220); }")
        self.setCursor(Qt.CursorShape.ArrowCursor)

        screen = QGuiApplication.primaryScreen()
        if screen is not None:
            self.setGeometry(screen.availableGeometry())
        else:
            self.resize(1280, 720)

        pixmap = load_image_pixmap(image_path)
        image_view = ZoomImageView(self)
        if pixmap is not None and not pixmap.isNull():
            image_view.set_pixmap(pixmap)
        else:
            image_view.clear_image(f"Could not load image:\n{image_path}")
        image_view.backdrop_clicked.connect(self.accept)
        self._image_view = image_view

        layout = QVBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.addWidget(image_view, stretch=1)

        close_button = QPushButton(self)
        close_button.setIcon(create_lucide_icon(CLOSE_BUTTON_ICON, 22))
        close_button.setIconSize(QSize(22, 22))
        close_button.setFixedSize(_CLOSE_BUTTON_SIZE, _CLOSE_BUTTON_SIZE)
        close_button.setCursor(Qt.CursorShape.PointingHandCursor)
        close_button.setToolTip("Close")
        close_button.setStyleSheet(
            "QPushButton {"
            " background: rgba(40, 40, 40, 200);"
            " border: none;"
            " outline: none;"
            " border-radius: 8px;"
            " padding: 0;"
            "}"
            "QPushButton:hover { background: rgba(70, 70, 70, 230); }"
        )
        close_button.clicked.connect(self.accept)
        close_button.raise_()
        self._close_button = close_button
        self._position_close_button()

    def keyPressEvent(self, event: QKeyEvent) -> None:  # noqa: N802
        """Close the lightbox on Escape."""
        if event.key() == Qt.Key.Key_Escape:
            self.accept()
            return
        super().keyPressEvent(event)

    def mouseDoubleClickEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Close the lightbox on a left double-click of the backdrop."""
        if event.button() == Qt.MouseButton.LeftButton:
            self.accept()
            return
        super().mouseDoubleClickEvent(event)

    def resizeEvent(self, event: QResizeEvent) -> None:  # noqa: N802
        """Keep the close button pinned to the top-right corner."""
        super().resizeEvent(event)
        self._position_close_button()

    def _position_close_button(self) -> None:
        margin = 16
        self._close_button.move(self.width() - _CLOSE_BUTTON_SIZE - margin, margin)
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, image_path: str | Path, parent: QWidget | None = None) -> None
```

Build a modal dark overlay centered on the available screen.

<details>
<summary>Code:</summary>

```python
def __init__(self, image_path: str | Path, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        qt_modality.set_owner_window_modal(self)
        self.setWindowTitle(Path(image_path).name)
        self.setWindowFlags(
            Qt.WindowType.Dialog | Qt.WindowType.FramelessWindowHint | Qt.WindowType.WindowStaysOnTopHint
        )
        self.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground, on=False)
        self.setStyleSheet("ImageLightboxDialog { background-color: rgba(0, 0, 0, 220); }")
        self.setCursor(Qt.CursorShape.ArrowCursor)

        screen = QGuiApplication.primaryScreen()
        if screen is not None:
            self.setGeometry(screen.availableGeometry())
        else:
            self.resize(1280, 720)

        pixmap = load_image_pixmap(image_path)
        image_view = ZoomImageView(self)
        if pixmap is not None and not pixmap.isNull():
            image_view.set_pixmap(pixmap)
        else:
            image_view.clear_image(f"Could not load image:\n{image_path}")
        image_view.backdrop_clicked.connect(self.accept)
        self._image_view = image_view

        layout = QVBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.addWidget(image_view, stretch=1)

        close_button = QPushButton(self)
        close_button.setIcon(create_lucide_icon(CLOSE_BUTTON_ICON, 22))
        close_button.setIconSize(QSize(22, 22))
        close_button.setFixedSize(_CLOSE_BUTTON_SIZE, _CLOSE_BUTTON_SIZE)
        close_button.setCursor(Qt.CursorShape.PointingHandCursor)
        close_button.setToolTip("Close")
        close_button.setStyleSheet(
            "QPushButton {"
            " background: rgba(40, 40, 40, 200);"
            " border: none;"
            " outline: none;"
            " border-radius: 8px;"
            " padding: 0;"
            "}"
            "QPushButton:hover { background: rgba(70, 70, 70, 230); }"
        )
        close_button.clicked.connect(self.accept)
        close_button.raise_()
        self._close_button = close_button
        self._position_close_button()
```

</details>

### ⚙️ Method `keyPressEvent`

```python
def keyPressEvent(self, event: QKeyEvent) -> None
```

Close the lightbox on Escape.

<details>
<summary>Code:</summary>

```python
def keyPressEvent(self, event: QKeyEvent) -> None:  # noqa: N802
        if event.key() == Qt.Key.Key_Escape:
            self.accept()
            return
        super().keyPressEvent(event)
```

</details>

### ⚙️ Method `mouseDoubleClickEvent`

```python
def mouseDoubleClickEvent(self, event: QMouseEvent) -> None
```

Close the lightbox on a left double-click of the backdrop.

<details>
<summary>Code:</summary>

```python
def mouseDoubleClickEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        if event.button() == Qt.MouseButton.LeftButton:
            self.accept()
            return
        super().mouseDoubleClickEvent(event)
```

</details>

### ⚙️ Method `resizeEvent`

```python
def resizeEvent(self, event: QResizeEvent) -> None
```

Keep the close button pinned to the top-right corner.

<details>
<summary>Code:</summary>

```python
def resizeEvent(self, event: QResizeEvent) -> None:  # noqa: N802
        super().resizeEvent(event)
        self._position_close_button()
```

</details>

## 🔧 Function `show_image_lightbox`

```python
def show_image_lightbox(image_path: str | Path, parent: QWidget | None = None) -> None
```

Open a modal lightbox for `image_path`.

<details>
<summary>Code:</summary>

```python
def show_image_lightbox(image_path: str | Path, parent: QWidget | None = None) -> None:
    path = Path(image_path)
    if not path.is_file():
        return
    dialog = ImageLightboxDialog(path, parent=parent)
    dialog.exec()
```

</details>
