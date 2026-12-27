---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `exercise_avif_lightbox.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `ExerciseAvifLightboxDialog`](#%EF%B8%8F-class-exerciseaviflightboxdialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `closeEvent`](#%EF%B8%8F-method-closeevent)
  - [⚙️ Method `done`](#%EF%B8%8F-method-done)
  - [⚙️ Method `empty_caption`](#%EF%B8%8F-method-empty_caption)
  - [⚙️ Method `eventFilter`](#%EF%B8%8F-method-eventfilter)
  - [⚙️ Method `keyPressEvent`](#%EF%B8%8F-method-keypressevent)
  - [⚙️ Method `resizeEvent`](#%EF%B8%8F-method-resizeevent)
  - [⚙️ Method `show_item`](#%EF%B8%8F-method-show_item)
- [🏛️ Class `LightboxAvifLabel`](#%EF%B8%8F-class-lightboxaviflabel)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-1)
  - [⚙️ Method `mouseDoubleClickEvent`](#%EF%B8%8F-method-mousedoubleclickevent)
  - [⚙️ Method `mouseMoveEvent`](#%EF%B8%8F-method-mousemoveevent)
  - [⚙️ Method `mousePressEvent`](#%EF%B8%8F-method-mousepressevent)
  - [⚙️ Method `mouseReleaseEvent`](#%EF%B8%8F-method-mousereleaseevent)
  - [⚙️ Method `paintEvent`](#%EF%B8%8F-method-paintevent)
  - [⚙️ Method `reset_zoom`](#%EF%B8%8F-method-reset_zoom)
  - [⚙️ Method `wheelEvent`](#%EF%B8%8F-method-wheelevent)
- [🔧 Function `parse_speed_text`](#-function-parse_speed_text)

</details>

## 🏛️ Class `ExerciseAvifLightboxDialog`

```python
class ExerciseAvifLightboxDialog(AppWindowLightboxDialog)
```

Browse exercise AVIF animations with the shared window lightbox chrome.

<details>
<summary>Code:</summary>

```python
class ExerciseAvifLightboxDialog(AppWindowLightboxDialog):

    def __init__(
        self,
        exercises: Sequence[str],
        *,
        avif_manager: AvifManager,
        current_index: int = 0,
        parent: QWidget | None = None,
        show_speed_slider: bool = False,
        complete_setup: bool = True,
    ) -> None:
        """Build a lightbox for `exercises` that have media.

        Args:

        - `exercises` (`Sequence[str]`): Exercise names in navigation order.
        - `avif_manager` (`AvifManager`): Loader for static and animated AVIF files.
        - `current_index` (`int`): Initial exercise index. Defaults to `0`.
        - `parent` (`QWidget | None`): Widget whose top-level window is covered.
        - `show_speed_slider` (`bool`): When `True`, show a speed slider for
          animated AVIFs (Fitness lightbox only). Defaults to `False`.
        - `complete_setup` (`bool`): When `False`, skip `finish_setup` so a
          subclass can attach extra panes first. Defaults to `True`.

        """
        names = [name for name in exercises if name]
        super().__init__(parent, item_count=len(names), current_index=current_index)
        self._exercises = names
        self._avif_manager = avif_manager
        self._loaded_size = QSize()
        self._reload_timer = QTimer(self)
        self._reload_timer.setSingleShot(True)
        self._reload_timer.timeout.connect(self._reload_current)
        self._speed = _SPEED_DEFAULT_PERCENT / 100.0
        self._speed_bar: QWidget | None = None
        self._speed_edit: QLineEdit | None = None
        self._speed_ok_button: QPushButton | None = None
        self._speed_slider: QSlider | None = None
        self._speed_value_label: QLabel | None = None

        self._label = LightboxAvifLabel(self)
        self._label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._label.setStyleSheet("background: transparent; border: none;")
        self.attach_content(self._label)
        if show_speed_slider:
            self._build_speed_controls()
        if complete_setup:
            self.finish_setup()

    def closeEvent(self, event: QCloseEvent) -> None:  # noqa: N802
        """Stop the lightbox animation when the dialog is closed."""
        self._stop_avif()
        super().closeEvent(event)

    def done(self, result: int) -> None:
        """Stop the lightbox animation when `exec` finishes."""
        self._stop_avif()
        super().done(result)

    def empty_caption(self) -> str:
        """Caption when there are no exercises."""
        return "No exercise image to display"

    def eventFilter(self, watched: QObject, event: QEvent) -> bool:  # noqa: N802
        """Commit or cancel the inline speed field, then keep the overlay fitted."""
        if watched is self._speed_edit and isinstance(event, QKeyEvent):
            if event.key() == Qt.Key.Key_Escape:
                self._cancel_speed_edit()
                return True
            if event.key() in {Qt.Key.Key_Return, Qt.Key.Key_Enter}:
                self._commit_speed_edit()
                return True
        return super().eventFilter(watched, event)

    def keyPressEvent(self, event: QKeyEvent) -> None:  # noqa: N802
        """Apply the speed field on Enter without closing the lightbox."""
        if event.key() in {Qt.Key.Key_Return, Qt.Key.Key_Enter}:
            if self._is_speed_editing():
                self._commit_speed_edit()
            event.accept()
            return
        super().keyPressEvent(event)

    def resizeEvent(self, event: QResizeEvent) -> None:  # noqa: N802
        """Reload AVIF frames after the overlay is resized."""
        super().resizeEvent(event)
        self._schedule_avif_reload()

    def show_item(self, index: int) -> None:
        """Load the exercise AVIF at `index`."""
        name = self._exercises[index]
        self.setWindowTitle(name)
        self.set_caption(f"{name}  ·  {index + 1} / {len(self._exercises)}")
        self._label.reset_zoom()
        self._reload_current()

    def _apply_speed(self, speed: float) -> None:
        clamped = max(_SPEED_MIN, min(_SPEED_MAX, round(float(speed), 2)))
        self._speed = clamped
        if self._speed_slider is not None:
            self._speed_slider.blockSignals(True)  # noqa: FBT003
            self._speed_slider.setValue(round(clamped * 100))
            self._speed_slider.blockSignals(False)  # noqa: FBT003
        if self._speed_value_label is not None:
            self._speed_value_label.setText(self._format_speed(clamped))
        self._avif_manager.set_animation_speed(AvifLabelKey.LIGHTBOX, clamped)

    def _begin_speed_edit(self) -> None:
        if self._speed_edit is None or self._speed_value_label is None:
            return
        self._speed_edit.setText(f"{self._speed:.2f}")
        self._speed_value_label.hide()
        self._speed_edit.show()
        if self._speed_ok_button is not None:
            self._speed_ok_button.show()
        self._speed_edit.setFocus()
        self._speed_edit.selectAll()
        self._position_controls()

    def _build_speed_controls(self) -> None:
        bar = QWidget(self)
        bar.setObjectName("lightboxSpeedBar")
        bar.setStyleSheet(
            "QWidget#lightboxSpeedBar { background: rgba(20, 20, 20, 180); border-radius: 7px; }"
            "QLabel { color: white; background: transparent; }"
            "QLineEdit { color: white; background: rgba(255, 255, 255, 30);"
            "border: 1px solid rgba(255, 255, 255, 140); border-radius: 4px; padding: 0 4px; }"
            "QPushButton#lightboxSpeedOk { color: white; background: rgba(47, 128, 237, 200);"
            "border: none; border-radius: 4px; padding: 2px 10px; }"
            "QPushButton#lightboxSpeedOk:hover { background: rgba(47, 128, 237, 240); }"
            "QSlider::groove:horizontal { height: 6px; background: rgba(255, 255, 255, 80);"
            "border-radius: 3px; }"
            "QSlider::handle:horizontal { width: 16px; height: 16px; margin: -5px 0;"
            "background: white; border-radius: 8px; }"
        )
        layout = QHBoxLayout(bar)
        layout.setContentsMargins(12, 6, 12, 6)
        layout.setSpacing(10)
        title = QLabel("Speed", bar)
        slider = QSlider(Qt.Orientation.Horizontal, bar)
        slider.setRange(_SPEED_MIN_PERCENT, _SPEED_MAX_PERCENT)
        slider.setValue(_SPEED_DEFAULT_PERCENT)
        slider.setSingleStep(5)
        slider.setPageStep(25)
        slider.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        slider.setFixedHeight(22)
        slider.setToolTip("Slow down or speed up the animation")
        slider.valueChanged.connect(self._on_speed_changed)
        value = _SpeedValueLabel(self._format_speed(self._speed), bar)
        value.setMinimumWidth(52)
        value.setAlignment(Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter)
        value.setCursor(Qt.CursorShape.PointingHandCursor)
        value.setToolTip("Double-click to enter speed")
        value.double_clicked.connect(self._begin_speed_edit)
        edit = QLineEdit(bar)
        edit.setMinimumWidth(52)
        edit.setAlignment(Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter)
        edit.setMaxLength(8)
        edit.hide()
        edit.installEventFilter(self)
        edit.editingFinished.connect(self._commit_speed_edit)
        ok = QPushButton("OK", bar)
        ok.setObjectName("lightboxSpeedOk")
        ok.setCursor(Qt.CursorShape.PointingHandCursor)
        ok.setAutoDefault(False)
        ok.setDefault(False)
        ok.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        ok.setFixedHeight(22)
        ok.hide()
        ok.clicked.connect(self._commit_speed_edit)
        layout.addWidget(title)
        layout.addWidget(slider, stretch=1)
        layout.addWidget(value)
        layout.addWidget(edit)
        layout.addWidget(ok)
        bar.hide()
        self._speed_bar = bar
        self._speed_edit = edit
        self._speed_ok_button = ok
        self._speed_slider = slider
        self._speed_value_label = value

    def _cancel_speed_edit(self) -> None:
        if self._speed_edit is None or self._speed_value_label is None:
            return
        self._speed_edit.hide()
        if self._speed_ok_button is not None:
            self._speed_ok_button.hide()
        self._speed_value_label.show()
        self._position_controls()

    def _commit_speed_edit(self) -> None:
        if self._speed_edit is None or self._speed_edit.isHidden():
            return
        parsed = parse_speed_text(self._speed_edit.text())
        self._cancel_speed_edit()
        if parsed is None:
            return
        self._apply_speed(parsed)

    def _format_speed(self, speed: float) -> str:
        return f"{speed:.2f}x"

    def _is_speed_editing(self) -> bool:
        return self._speed_edit is not None and not self._speed_edit.isHidden()

    def _on_speed_changed(self, percent: int) -> None:
        self._apply_speed(percent / 100.0)

    def _position_controls(self) -> None:
        super()._position_controls()
        if self._speed_bar is None or self._speed_bar.isHidden():
            return
        rect = self.chrome_rect()
        bar_width = min(420, max(280, rect.width() - 280))
        self._speed_bar.setFixedWidth(bar_width)
        self._speed_bar.adjustSize()
        y = self._caption.y() - self._speed_bar.height() - 10
        self._speed_bar.move(
            rect.x() + (rect.width() - bar_width) // 2,
            max(rect.y() + _SPEED_SIDE_MARGIN, y),
        )
        self._speed_bar.raise_()

    def _reload_current(self) -> None:
        if not self._exercises:
            return
        name = self._exercises[self._index]
        self._cancel_speed_edit()
        self._avif_manager.load_exercise_avif(name, self._label, AvifLabelKey.LIGHTBOX)
        self._loaded_size = self._label.size()
        self._sync_speed_controls()

    def _schedule_avif_reload(self) -> None:
        if self._label.width() < _MIN_RELOAD_EDGE or self._label.height() < _MIN_RELOAD_EDGE:
            return
        if self._loaded_size == self._label.size():
            return
        self._reload_timer.start(_RELOAD_DELAY_MS)

    def _stop_avif(self) -> None:
        if self._reload_timer.isActive():
            self._reload_timer.stop()
        self._avif_manager.stop_animation(AvifLabelKey.LIGHTBOX)

    def _sync_speed_controls(self) -> None:
        if self._speed_bar is None:
            return
        visible = self._avif_manager.has_animation_frames(AvifLabelKey.LIGHTBOX)
        self._speed_bar.setVisible(visible)
        if visible:
            self._apply_speed(self._speed)
        self._position_controls()
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, exercises: Sequence[str], *, avif_manager: AvifManager, current_index: int = 0, parent: QWidget | None = None, show_speed_slider: bool = False, complete_setup: bool = True) -> None
```

Build a lightbox for `exercises` that have media.

Args:

- `exercises` (`Sequence[str]`): Exercise names in navigation order.
- `avif_manager` (`AvifManager`): Loader for static and animated AVIF files.
- `current_index` (`int`): Initial exercise index. Defaults to `0`.
- `parent` (`QWidget | None`): Widget whose top-level window is covered.
- `show_speed_slider` (`bool`): When `True`, show a speed slider for
  animated AVIFs (Fitness lightbox only). Defaults to `False`.
- `complete_setup` (`bool`): When `False`, skip `finish_setup` so a
  subclass can attach extra panes first. Defaults to `True`.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        exercises: Sequence[str],
        *,
        avif_manager: AvifManager,
        current_index: int = 0,
        parent: QWidget | None = None,
        show_speed_slider: bool = False,
        complete_setup: bool = True,
    ) -> None:
        names = [name for name in exercises if name]
        super().__init__(parent, item_count=len(names), current_index=current_index)
        self._exercises = names
        self._avif_manager = avif_manager
        self._loaded_size = QSize()
        self._reload_timer = QTimer(self)
        self._reload_timer.setSingleShot(True)
        self._reload_timer.timeout.connect(self._reload_current)
        self._speed = _SPEED_DEFAULT_PERCENT / 100.0
        self._speed_bar: QWidget | None = None
        self._speed_edit: QLineEdit | None = None
        self._speed_ok_button: QPushButton | None = None
        self._speed_slider: QSlider | None = None
        self._speed_value_label: QLabel | None = None

        self._label = LightboxAvifLabel(self)
        self._label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._label.setStyleSheet("background: transparent; border: none;")
        self.attach_content(self._label)
        if show_speed_slider:
            self._build_speed_controls()
        if complete_setup:
            self.finish_setup()
```

</details>

### ⚙️ Method `closeEvent`

```python
def closeEvent(self, event: QCloseEvent) -> None
```

Stop the lightbox animation when the dialog is closed.

<details>
<summary>Code:</summary>

```python
def closeEvent(self, event: QCloseEvent) -> None:  # noqa: N802
        self._stop_avif()
        super().closeEvent(event)
```

</details>

### ⚙️ Method `done`

```python
def done(self, result: int) -> None
```

Stop the lightbox animation when `exec` finishes.

<details>
<summary>Code:</summary>

```python
def done(self, result: int) -> None:
        self._stop_avif()
        super().done(result)
```

</details>

### ⚙️ Method `empty_caption`

```python
def empty_caption(self) -> str
```

Caption when there are no exercises.

<details>
<summary>Code:</summary>

```python
def empty_caption(self) -> str:
        return "No exercise image to display"
```

</details>

### ⚙️ Method `eventFilter`

```python
def eventFilter(self, watched: QObject, event: QEvent) -> bool
```

Commit or cancel the inline speed field, then keep the overlay fitted.

<details>
<summary>Code:</summary>

```python
def eventFilter(self, watched: QObject, event: QEvent) -> bool:  # noqa: N802
        if watched is self._speed_edit and isinstance(event, QKeyEvent):
            if event.key() == Qt.Key.Key_Escape:
                self._cancel_speed_edit()
                return True
            if event.key() in {Qt.Key.Key_Return, Qt.Key.Key_Enter}:
                self._commit_speed_edit()
                return True
        return super().eventFilter(watched, event)
```

</details>

### ⚙️ Method `keyPressEvent`

```python
def keyPressEvent(self, event: QKeyEvent) -> None
```

Apply the speed field on Enter without closing the lightbox.

<details>
<summary>Code:</summary>

```python
def keyPressEvent(self, event: QKeyEvent) -> None:  # noqa: N802
        if event.key() in {Qt.Key.Key_Return, Qt.Key.Key_Enter}:
            if self._is_speed_editing():
                self._commit_speed_edit()
            event.accept()
            return
        super().keyPressEvent(event)
```

</details>

### ⚙️ Method `resizeEvent`

```python
def resizeEvent(self, event: QResizeEvent) -> None
```

Reload AVIF frames after the overlay is resized.

<details>
<summary>Code:</summary>

```python
def resizeEvent(self, event: QResizeEvent) -> None:  # noqa: N802
        super().resizeEvent(event)
        self._schedule_avif_reload()
```

</details>

### ⚙️ Method `show_item`

```python
def show_item(self, index: int) -> None
```

Load the exercise AVIF at `index`.

<details>
<summary>Code:</summary>

```python
def show_item(self, index: int) -> None:
        name = self._exercises[index]
        self.setWindowTitle(name)
        self.set_caption(f"{name}  ·  {index + 1} / {len(self._exercises)}")
        self._label.reset_zoom()
        self._reload_current()
```

</details>

## 🏛️ Class `LightboxAvifLabel`

```python
class LightboxAvifLabel(QLabel)
```

Centered AVIF surface that closes the lightbox on backdrop or double-click.

<details>
<summary>Code:</summary>

```python
class LightboxAvifLabel(QLabel):

    backdrop_clicked = Signal()

    def __init__(self, parent: QWidget | None = None) -> None:
        """Create the animation surface with fitted zoom."""
        super().__init__(parent)
        self._zoom = 1.0
        self._offset = QPointF()
        self._drag_start: QPointF | None = None
        self._drag_origin = QPointF()
        self._did_drag = False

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
        """Pan the enlarged animation while dragging."""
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
        """Start panning when pressing the displayed animation."""
        if event.button() == Qt.MouseButton.LeftButton and self._pixmap_rect().contains(event.position().toPoint()):
            self._drag_start = event.position()
            self._drag_origin = QPointF(self._offset)
            self._did_drag = False
            event.accept()
            return
        super().mousePressEvent(event)

    def mouseReleaseEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Finish panning or close after a click outside the displayed pixmap."""
        if event.button() != Qt.MouseButton.LeftButton:
            super().mouseReleaseEvent(event)
            return
        was_dragging = self._drag_start is not None
        did_drag = self._did_drag
        self._drag_start = None
        self._did_drag = False
        if was_dragging or did_drag:
            event.accept()
            return
        pixmap_rect = self._pixmap_rect()
        if pixmap_rect.isNull() or not pixmap_rect.contains(event.position().toPoint()):
            self.backdrop_clicked.emit()
            event.accept()
            return
        super().mouseReleaseEvent(event)

    def paintEvent(self, event: QPaintEvent) -> None:  # noqa: N802
        """Draw the fitted animation, or a zoomed and panned copy."""
        if self._zoom == 1.0 and self._offset.isNull():
            super().paintEvent(event)
            return
        pixmap = self.pixmap()
        if pixmap is None or pixmap.isNull():
            super().paintEvent(event)
            return
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform, on=True)
        target = QRectF(self._pixmap_rect())
        painter.drawPixmap(target, pixmap, QRectF(pixmap.rect()))

    def reset_zoom(self) -> None:
        """Return to the fitted size and clear pan."""
        self._zoom = 1.0
        self._offset = QPointF()
        self._drag_start = None
        self._did_drag = False
        self.update()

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
        self._zoom_by(factor, event.position())
        event.accept()

    def _pixmap_rect(self) -> QRect:
        pixmap = self.pixmap()
        if pixmap is None or pixmap.isNull():
            return QRect()
        dpr = pixmap.devicePixelRatio() or 1.0
        width = max(1.0, pixmap.width() / dpr) * self._zoom
        height = max(1.0, pixmap.height() / dpr) * self._zoom
        center = QPointF(self.rect().center()) + self._offset
        return QRect(
            int(center.x() - width / 2),
            int(center.y() - height / 2),
            max(1, int(width)),
            max(1, int(height)),
        )

    def _zoom_by(self, factor: float, anchor: QPointF) -> None:
        old_zoom = self._zoom
        new_zoom = max(_MIN_ZOOM, min(_MAX_ZOOM, old_zoom * factor))
        if new_zoom == old_zoom:
            return
        center = QPointF(self.rect().center())
        relative = anchor - center - self._offset
        self._offset = anchor - center - relative * (new_zoom / old_zoom)
        self._zoom = new_zoom
        self.update()
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None = None) -> None
```

Create the animation surface with fitted zoom.

<details>
<summary>Code:</summary>

```python
def __init__(self, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        self._zoom = 1.0
        self._offset = QPointF()
        self._drag_start: QPointF | None = None
        self._drag_origin = QPointF()
        self._did_drag = False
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

Pan the enlarged animation while dragging.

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

Start panning when pressing the displayed animation.

<details>
<summary>Code:</summary>

```python
def mousePressEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        if event.button() == Qt.MouseButton.LeftButton and self._pixmap_rect().contains(event.position().toPoint()):
            self._drag_start = event.position()
            self._drag_origin = QPointF(self._offset)
            self._did_drag = False
            event.accept()
            return
        super().mousePressEvent(event)
```

</details>

### ⚙️ Method `mouseReleaseEvent`

```python
def mouseReleaseEvent(self, event: QMouseEvent) -> None
```

Finish panning or close after a click outside the displayed pixmap.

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
        if was_dragging or did_drag:
            event.accept()
            return
        pixmap_rect = self._pixmap_rect()
        if pixmap_rect.isNull() or not pixmap_rect.contains(event.position().toPoint()):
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

Draw the fitted animation, or a zoomed and panned copy.

<details>
<summary>Code:</summary>

```python
def paintEvent(self, event: QPaintEvent) -> None:  # noqa: N802
        if self._zoom == 1.0 and self._offset.isNull():
            super().paintEvent(event)
            return
        pixmap = self.pixmap()
        if pixmap is None or pixmap.isNull():
            super().paintEvent(event)
            return
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform, on=True)
        target = QRectF(self._pixmap_rect())
        painter.drawPixmap(target, pixmap, QRectF(pixmap.rect()))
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
        self.update()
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
        self._zoom_by(factor, event.position())
        event.accept()
```

</details>

## 🔧 Function `parse_speed_text`

```python
def parse_speed_text(text: str) -> float | None
```

Parse a playback-speed multiplier from `text`.

Accepts a plain number, an optional trailing `x`, and a comma decimal.

Args:

- `text` (`str`): Raw field text.

Returns:

- `float | None`: Parsed speed, or `None` when the text is not a number.

<details>
<summary>Code:</summary>

```python
def parse_speed_text(text: str) -> float | None:
    cleaned = text.strip().removesuffix("x").removesuffix("X").replace(",", ".").strip()
    if not cleaned:
        return None
    try:
        return float(cleaned)
    except ValueError:
        return None
```

</details>
