---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `ai_screenshot_fab.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `AiScreenshotFab`](#%EF%B8%8F-class-aiscreenshotfab)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `app_key (property)`](#%EF%B8%8F-method-app_key-property)
  - [⚙️ Method `apply_peer_overlap`](#%EF%B8%8F-method-apply_peer_overlap)
  - [⚙️ Method `eventFilter`](#%EF%B8%8F-method-eventfilter)
  - [⚙️ Method `hide_for_app`](#%EF%B8%8F-method-hide_for_app)
  - [⚙️ Method `moveEvent`](#%EF%B8%8F-method-moveevent)
  - [⚙️ Method `place_on_screen`](#%EF%B8%8F-method-place_on_screen)
  - [⚙️ Method `restore_default_position`](#%EF%B8%8F-method-restore_default_position)
  - [⚙️ Method `show_for_app`](#%EF%B8%8F-method-show_for_app)
- [🔧 Function `refresh_ai_screenshot_fab_overlap`](#-function-refresh_ai_screenshot_fab_overlap)
- [🔧 Function `set_ai_screenshot_fab_visible`](#-function-set_ai_screenshot_fab_visible)

</details>

## 🏛️ Class `AiScreenshotFab`

```python
class AiScreenshotFab(QWidget)
```

Circular stay-on-top camera control, draggable, with show/hide prefs.

Unparented `Tool` window so it does not minimize with the tracker window.
When another tracker FAB is also visible, shows an app caption and stacks
vertically to avoid covering the peer.

<details>
<summary>Code:</summary>

```python
class AiScreenshotFab(QWidget):

    def __init__(
        self,
        on_click: Callable[[], None],
        *,
        app_key: str,
        caption: str,
        object_prefix: str,
        settings: ModuleType,
        on_enabled_changed: Callable[..., None] | None = None,
    ) -> None:
        """Create the floating button for one tracker app."""
        super().__init__(None)
        self._on_click = on_click
        self._on_enabled_changed = on_enabled_changed
        self._app_key = app_key
        self._caption = caption
        self._object_prefix = object_prefix
        self._settings = settings
        self._labeled = False
        self._drag_active = False
        self._drag_moved = False
        self._drag_offset = QPoint()
        self._press_global = QPoint()

        self.setObjectName(f"{object_prefix}_ai_screenshot_fab")
        self.setWindowFlags(frameless_stay_on_top_flags())
        self.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground, on=True)
        self.setAttribute(Qt.WidgetAttribute.WA_ShowWithoutActivating, on=True)
        self.setFixedSize(FAB_SIZE, FAB_SIZE)

        button = QPushButton(self)
        button.setObjectName(f"{object_prefix}_ai_screenshot_fab_button")
        button.setFixedSize(FAB_SIZE, FAB_SIZE)
        button.setCursor(Qt.CursorShape.PointingHandCursor)
        button.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        button.setToolTip(f"Capture screen region for {caption} Add with AI · drag to move")
        button.setStyleSheet(self._fab_button_qss())
        button.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        apply_lucide_button_icon(button, _SCREENSHOT_ICON, icon_size=ICON_SIZE_LARGE)
        button.customContextMenuRequested.connect(self._show_context_menu)
        button.installEventFilter(self)

        layout = QHBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.addWidget(button)
        self._button = button

    @property
    def app_key(self) -> str:
        """Stable ID used to order stacked FABs (`finance`, `food`, …)."""
        return self._app_key

    def apply_peer_overlap(self, *, labeled: bool, stack_index: int, stack_count: int) -> None:
        """Show or hide the caption and stack when multiple FABs are visible."""
        if not isValid(self):
            return
        was_labeled = self._labeled
        self._set_labeled(labeled=labeled)
        if labeled and stack_count > 1:
            self._place_in_stack(stack_index=stack_index, stack_count=stack_count)
        elif was_labeled and not labeled and self.isVisible():
            self.place_on_screen()

    def eventFilter(self, watched: QObject, event: QEvent) -> bool:  # noqa: N802
        """Drag the floating window; treat a short press as a click."""
        if watched is not self._button:
            return super().eventFilter(watched, event)
        event_type = event.type()
        if event_type == QEvent.Type.MouseButtonPress and isinstance(event, QMouseEvent):
            if event.button() != Qt.MouseButton.LeftButton:
                return False
            self._drag_active = True
            self._drag_moved = False
            self._press_global = event.globalPosition().toPoint()
            self._drag_offset = self._press_global - self.frameGeometry().topLeft()
            # The filter consumes the press, so the button never grabs the mouse.
            self._button.grabMouse()
            return True
        if event_type == QEvent.Type.MouseMove and isinstance(event, QMouseEvent):
            if not self._drag_active or not (event.buttons() & Qt.MouseButton.LeftButton):
                return False
            global_pos = event.globalPosition().toPoint()
            if not self._drag_moved:
                delta = global_pos - self._press_global
                if abs(delta.x()) < _DRAG_THRESHOLD_PX and abs(delta.y()) < _DRAG_THRESHOLD_PX:
                    return True
                self._drag_moved = True
                self._button.setCursor(Qt.CursorShape.ClosedHandCursor)
            self.move(global_pos - self._drag_offset)
            self._refresh_drag_surface()
            return True
        if event_type == QEvent.Type.MouseButtonRelease and isinstance(event, QMouseEvent):
            if event.button() != Qt.MouseButton.LeftButton or not self._drag_active:
                return False
            moved = self._drag_moved
            self._drag_active = False
            self._drag_moved = False
            if self._button.mouseGrabber() is self._button:
                self._button.releaseMouse()
            self._button.setCursor(Qt.CursorShape.PointingHandCursor)
            self._refresh_drag_surface()
            if moved:
                self._finish_drag()
            else:
                self._on_click()
            return True
        return super().eventFilter(watched, event)

    def hide_for_app(self) -> None:
        """Hide when the tracker closes, leaves its tab, or the FAB is disabled."""
        if self._button.mouseGrabber() is self._button:
            self._button.releaseMouse()
        self._drag_active = False
        self._drag_moved = False
        self.hide()
        self._set_labeled(labeled=False)
        set_ai_screenshot_fab_visible(self, visible=False)

    def moveEvent(self, event: QMoveEvent) -> None:  # noqa: N802
        """Repaint the camera button so a drag cannot keep old screen pixels."""
        super().moveEvent(event)
        if self._drag_active:
            self._refresh_drag_surface()

    def place_on_screen(self, *, use_default: bool = False) -> None:
        """Place using the saved (clamped) position, or the right-edge default."""
        available = self._available_geometry()
        if available is None:
            return
        if use_default:
            point = self._settings.default_fab_top_left(
                size=FAB_SIZE,
                available=available,
                edge_margin=_EDGE_MARGIN,
            )
        else:
            point = self._settings.resolve_fab_top_left(
                size=FAB_SIZE,
                available=available,
                edge_margin=_EDGE_MARGIN,
            )
        width = self.width()
        height = self.height()
        if width != FAB_SIZE or height != FAB_SIZE:
            point = self._settings.clamp_fab_top_left(
                point.x() - (width - FAB_SIZE),
                point.y(),
                size=FAB_SIZE,
                available=available,
                width=width,
                height=height,
            )
        self.move(point)

    def restore_default_position(self) -> None:
        """Clear the saved position and pin to the default right-edge spot."""
        self._settings.clear_fab_position()
        if self._labeled:
            refresh_ai_screenshot_fab_overlap()
        else:
            self.place_on_screen(use_default=True)

    def show_for_app(self) -> None:
        """Show and re-place the floating control when enabled."""
        if not self._settings.load_fab_enabled():
            self.hide_for_app()
            return
        self.place_on_screen()
        self.show()
        self.raise_()
        set_ai_screenshot_fab_visible(self, visible=True)

    def _available_geometry(self) -> QRect | None:
        center = self.geometry().center() if self.isVisible() else QCursor.pos()
        screen = QGuiApplication.screenAt(center) or QGuiApplication.screenAt(QCursor.pos())
        if screen is None:
            screen = QGuiApplication.primaryScreen()
        if screen is None:
            return None
        return screen.availableGeometry()

    def _fab_button_qss(self) -> str:
        """Return QSS for a round or pill secondary plate with the camera icon."""
        radius = max(PANEL_RADIUS, FAB_SIZE // 2)
        button_id = f"{self._object_prefix}_ai_screenshot_fab_button"
        h_pad = _LABELED_H_PAD_PX if self._labeled else 0
        return (
            f"QPushButton#{button_id} {{"
            f" background-color: {SURFACE};"
            f" border: 1px solid {BUTTON_SECONDARY_BORDER};"
            f" border-radius: {radius}px;"
            f" color: {BUTTON_SECONDARY_FG};"
            f" min-height: {BUTTON_MIN_HEIGHT_PX}px;"
            f" padding: 0px {h_pad}px;"
            f"}}"
            f"QPushButton#{button_id}:hover {{"
            f" background-color: {BUTTON_SECONDARY_HOVER};"
            f"}}"
            f"QPushButton#{button_id}:pressed {{"
            f" background-color: {BUTTON_SECONDARY_PRESSED};"
            f"}}"
        )

    def _finish_drag(self) -> None:
        available = self._available_geometry()
        if available is not None:
            point = self._settings.clamp_fab_top_left(
                self.x(),
                self.y(),
                size=FAB_SIZE,
                available=available,
                width=self.width(),
                height=self.height(),
            )
            self.move(point)
        self._refresh_drag_surface()
        self._settings.save_fab_position(self.x(), self.y())

    def _labeled_width(self) -> int:
        text_width = self._button.fontMetrics().horizontalAdvance(self._caption)
        return max(FAB_SIZE, FAB_SIZE + text_width + (_LABELED_H_PAD_PX * 2))

    def _place_in_stack(self, *, stack_index: int, stack_count: int) -> None:
        available = self._available_geometry()
        if available is None:
            return
        width = self.width()
        height = self.height()
        total_height = stack_count * FAB_SIZE + (stack_count - 1) * _STACK_GAP_PX
        left = available.right() - width - _EDGE_MARGIN
        top = available.center().y() - total_height // 2 + stack_index * (FAB_SIZE + _STACK_GAP_PX)
        point = self._settings.clamp_fab_top_left(
            left,
            top,
            size=FAB_SIZE,
            available=available,
            width=width,
            height=height,
        )
        self.move(point)

    def _refresh_drag_surface(self) -> None:
        """Redraw the translucent button immediately after the window moves.

        Windows can leave a layered stay-on-top window showing the desktop from
        the previous position until the widget paints again.

        """
        if not isValid(self) or not isValid(self._button):
            return
        self._button.repaint()
        self.repaint()
        if sys.platform != "win32":
            return
        hwnd = int(self.winId())
        if hwnd:
            ctypes.windll.user32.RedrawWindow(hwnd, None, None, _RDW_REFRESH)

    def _set_labeled(self, *, labeled: bool) -> None:
        if self._labeled == labeled:
            if labeled:
                self._button.setText(self._caption)
            return
        self._labeled = labeled
        width = self._labeled_width() if labeled else FAB_SIZE
        self.setFixedSize(width, FAB_SIZE)
        self._button.setFixedSize(width, FAB_SIZE)
        self._button.setText(self._caption if labeled else "")
        self._button.setStyleSheet(self._fab_button_qss())
        apply_lucide_button_icon(self._button, _SCREENSHOT_ICON, icon_size=ICON_SIZE_LARGE)

    def _show_context_menu(self, pos: QPoint) -> None:
        menu = QMenu(self)
        show_action = menu.addAction("Show floating screenshot button")
        show_action.setCheckable(True)
        show_action.setChecked(self._settings.load_fab_enabled())
        restore_action = menu.addAction("Restore default position")
        chosen = menu.exec(self._button.mapToGlobal(pos))
        if chosen is show_action:
            enabled = show_action.isChecked()
            self._settings.save_fab_enabled(enabled=enabled)
            if self._on_enabled_changed is not None:
                self._on_enabled_changed(enabled=enabled)
            elif enabled:
                self.show_for_app()
            else:
                self.hide_for_app()
        elif chosen is restore_action:
            self.restore_default_position()
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, on_click: Callable[[], None], *, app_key: str, caption: str, object_prefix: str, settings: ModuleType, on_enabled_changed: Callable[..., None] | None = None) -> None
```

Create the floating button for one tracker app.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        on_click: Callable[[], None],
        *,
        app_key: str,
        caption: str,
        object_prefix: str,
        settings: ModuleType,
        on_enabled_changed: Callable[..., None] | None = None,
    ) -> None:
        super().__init__(None)
        self._on_click = on_click
        self._on_enabled_changed = on_enabled_changed
        self._app_key = app_key
        self._caption = caption
        self._object_prefix = object_prefix
        self._settings = settings
        self._labeled = False
        self._drag_active = False
        self._drag_moved = False
        self._drag_offset = QPoint()
        self._press_global = QPoint()

        self.setObjectName(f"{object_prefix}_ai_screenshot_fab")
        self.setWindowFlags(frameless_stay_on_top_flags())
        self.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground, on=True)
        self.setAttribute(Qt.WidgetAttribute.WA_ShowWithoutActivating, on=True)
        self.setFixedSize(FAB_SIZE, FAB_SIZE)

        button = QPushButton(self)
        button.setObjectName(f"{object_prefix}_ai_screenshot_fab_button")
        button.setFixedSize(FAB_SIZE, FAB_SIZE)
        button.setCursor(Qt.CursorShape.PointingHandCursor)
        button.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        button.setToolTip(f"Capture screen region for {caption} Add with AI · drag to move")
        button.setStyleSheet(self._fab_button_qss())
        button.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        apply_lucide_button_icon(button, _SCREENSHOT_ICON, icon_size=ICON_SIZE_LARGE)
        button.customContextMenuRequested.connect(self._show_context_menu)
        button.installEventFilter(self)

        layout = QHBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.addWidget(button)
        self._button = button
```

</details>

### ⚙️ Method `app_key (property)`

```python
def app_key(self) -> str
```

Stable ID used to order stacked FABs (`finance`, `food`, …).

<details>
<summary>Code:</summary>

```python
def app_key(self) -> str:
        return self._app_key
```

</details>

### ⚙️ Method `apply_peer_overlap`

```python
def apply_peer_overlap(self, *, labeled: bool, stack_index: int, stack_count: int) -> None
```

Show or hide the caption and stack when multiple FABs are visible.

<details>
<summary>Code:</summary>

```python
def apply_peer_overlap(self, *, labeled: bool, stack_index: int, stack_count: int) -> None:
        if not isValid(self):
            return
        was_labeled = self._labeled
        self._set_labeled(labeled=labeled)
        if labeled and stack_count > 1:
            self._place_in_stack(stack_index=stack_index, stack_count=stack_count)
        elif was_labeled and not labeled and self.isVisible():
            self.place_on_screen()
```

</details>

### ⚙️ Method `eventFilter`

```python
def eventFilter(self, watched: QObject, event: QEvent) -> bool
```

Drag the floating window; treat a short press as a click.

<details>
<summary>Code:</summary>

```python
def eventFilter(self, watched: QObject, event: QEvent) -> bool:  # noqa: N802
        if watched is not self._button:
            return super().eventFilter(watched, event)
        event_type = event.type()
        if event_type == QEvent.Type.MouseButtonPress and isinstance(event, QMouseEvent):
            if event.button() != Qt.MouseButton.LeftButton:
                return False
            self._drag_active = True
            self._drag_moved = False
            self._press_global = event.globalPosition().toPoint()
            self._drag_offset = self._press_global - self.frameGeometry().topLeft()
            # The filter consumes the press, so the button never grabs the mouse.
            self._button.grabMouse()
            return True
        if event_type == QEvent.Type.MouseMove and isinstance(event, QMouseEvent):
            if not self._drag_active or not (event.buttons() & Qt.MouseButton.LeftButton):
                return False
            global_pos = event.globalPosition().toPoint()
            if not self._drag_moved:
                delta = global_pos - self._press_global
                if abs(delta.x()) < _DRAG_THRESHOLD_PX and abs(delta.y()) < _DRAG_THRESHOLD_PX:
                    return True
                self._drag_moved = True
                self._button.setCursor(Qt.CursorShape.ClosedHandCursor)
            self.move(global_pos - self._drag_offset)
            self._refresh_drag_surface()
            return True
        if event_type == QEvent.Type.MouseButtonRelease and isinstance(event, QMouseEvent):
            if event.button() != Qt.MouseButton.LeftButton or not self._drag_active:
                return False
            moved = self._drag_moved
            self._drag_active = False
            self._drag_moved = False
            if self._button.mouseGrabber() is self._button:
                self._button.releaseMouse()
            self._button.setCursor(Qt.CursorShape.PointingHandCursor)
            self._refresh_drag_surface()
            if moved:
                self._finish_drag()
            else:
                self._on_click()
            return True
        return super().eventFilter(watched, event)
```

</details>

### ⚙️ Method `hide_for_app`

```python
def hide_for_app(self) -> None
```

Hide when the tracker closes, leaves its tab, or the FAB is disabled.

<details>
<summary>Code:</summary>

```python
def hide_for_app(self) -> None:
        if self._button.mouseGrabber() is self._button:
            self._button.releaseMouse()
        self._drag_active = False
        self._drag_moved = False
        self.hide()
        self._set_labeled(labeled=False)
        set_ai_screenshot_fab_visible(self, visible=False)
```

</details>

### ⚙️ Method `moveEvent`

```python
def moveEvent(self, event: QMoveEvent) -> None
```

Repaint the camera button so a drag cannot keep old screen pixels.

<details>
<summary>Code:</summary>

```python
def moveEvent(self, event: QMoveEvent) -> None:  # noqa: N802
        super().moveEvent(event)
        if self._drag_active:
            self._refresh_drag_surface()
```

</details>

### ⚙️ Method `place_on_screen`

```python
def place_on_screen(self, *, use_default: bool = False) -> None
```

Place using the saved (clamped) position, or the right-edge default.

<details>
<summary>Code:</summary>

```python
def place_on_screen(self, *, use_default: bool = False) -> None:
        available = self._available_geometry()
        if available is None:
            return
        if use_default:
            point = self._settings.default_fab_top_left(
                size=FAB_SIZE,
                available=available,
                edge_margin=_EDGE_MARGIN,
            )
        else:
            point = self._settings.resolve_fab_top_left(
                size=FAB_SIZE,
                available=available,
                edge_margin=_EDGE_MARGIN,
            )
        width = self.width()
        height = self.height()
        if width != FAB_SIZE or height != FAB_SIZE:
            point = self._settings.clamp_fab_top_left(
                point.x() - (width - FAB_SIZE),
                point.y(),
                size=FAB_SIZE,
                available=available,
                width=width,
                height=height,
            )
        self.move(point)
```

</details>

### ⚙️ Method `restore_default_position`

```python
def restore_default_position(self) -> None
```

Clear the saved position and pin to the default right-edge spot.

<details>
<summary>Code:</summary>

```python
def restore_default_position(self) -> None:
        self._settings.clear_fab_position()
        if self._labeled:
            refresh_ai_screenshot_fab_overlap()
        else:
            self.place_on_screen(use_default=True)
```

</details>

### ⚙️ Method `show_for_app`

```python
def show_for_app(self) -> None
```

Show and re-place the floating control when enabled.

<details>
<summary>Code:</summary>

```python
def show_for_app(self) -> None:
        if not self._settings.load_fab_enabled():
            self.hide_for_app()
            return
        self.place_on_screen()
        self.show()
        self.raise_()
        set_ai_screenshot_fab_visible(self, visible=True)
```

</details>

## 🔧 Function `refresh_ai_screenshot_fab_overlap`

```python
def refresh_ai_screenshot_fab_overlap() -> None
```

Re-apply captions and vertical stacking for all currently visible FABs.

<details>
<summary>Code:</summary>

```python
def refresh_ai_screenshot_fab_overlap() -> None:
    fabs = _alive_visible_fabs()
    labeled = len(fabs) > 1
    for index, fab in enumerate(fabs):
        fab.apply_peer_overlap(labeled=labeled, stack_index=index, stack_count=len(fabs))
```

</details>

## 🔧 Function `set_ai_screenshot_fab_visible`

```python
def set_ai_screenshot_fab_visible(fab: AiScreenshotFab, *, visible: bool) -> None
```

Register or unregister a visible FAB, then refresh peer overlap layout.

<details>
<summary>Code:</summary>

```python
def set_ai_screenshot_fab_visible(fab: AiScreenshotFab, *, visible: bool) -> None:
    _visible_fabs[:] = [ref for ref in _visible_fabs if ref() is not None and isValid(ref())]
    existing = {id(ref()) for ref in _visible_fabs if ref() is not None}
    if visible:
        if id(fab) not in existing:
            _visible_fabs.append(weakref.ref(fab))
    else:
        _visible_fabs[:] = [ref for ref in _visible_fabs if ref() is not None and id(ref()) != id(fab)]
    refresh_ai_screenshot_fab_overlap()
```

</details>
