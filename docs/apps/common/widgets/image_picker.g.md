---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `image_picker.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `ImagePicker`](#%EF%B8%8F-class-imagepicker)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `capture_screenshot_region`](#%EF%B8%8F-method-capture_screenshot_region)
  - [⚙️ Method `configure_filename_row`](#%EF%B8%8F-method-configure_filename_row)
  - [⚙️ Method `eventFilter`](#%EF%B8%8F-method-eventfilter)
  - [⚙️ Method `get_image_bytes_and_mime`](#%EF%B8%8F-method-get_image_bytes_and_mime)
  - [⚙️ Method `get_image_path`](#%EF%B8%8F-method-get_image_path)
  - [⚙️ Method `get_image_paths`](#%EF%B8%8F-method-get_image_paths)
  - [⚙️ Method `get_images_bytes_and_mime`](#%EF%B8%8F-method-get_images_bytes_and_mime)
  - [⚙️ Method `get_pending_removed_paths`](#%EF%B8%8F-method-get_pending_removed_paths)
  - [⚙️ Method `has_image`](#%EF%B8%8F-method-has_image)
  - [⚙️ Method `keyPressEvent`](#%EF%B8%8F-method-keypressevent)
  - [⚙️ Method `mode (property)`](#%EF%B8%8F-method-mode-property)
  - [⚙️ Method `mousePressEvent`](#%EF%B8%8F-method-mousepressevent)
  - [⚙️ Method `paste_image_from_clipboard`](#%EF%B8%8F-method-paste_image_from_clipboard)
  - [⚙️ Method `refresh_filename_base`](#%EF%B8%8F-method-refresh_filename_base)
  - [⚙️ Method `reset_filename_row`](#%EF%B8%8F-method-reset_filename_row)
  - [⚙️ Method `set_hint_text`](#%EF%B8%8F-method-set_hint_text)
  - [⚙️ Method `set_image_path`](#%EF%B8%8F-method-set_image_path)
  - [⚙️ Method `set_image_paths`](#%EF%B8%8F-method-set_image_paths)
  - [⚙️ Method `set_on_paths_added`](#%EF%B8%8F-method-set_on_paths_added)
  - [⚙️ Method `set_quiet_idle`](#%EF%B8%8F-method-set_quiet_idle)
  - [⚙️ Method `set_save_dir`](#%EF%B8%8F-method-set_save_dir)
  - [⚙️ Method `showEvent`](#%EF%B8%8F-method-showevent)
- [🔧 Function `downscale_qimage`](#-function-downscale_qimage)
- [🔧 Function `is_image_file_path`](#-function-is_image_file_path)
- [🔧 Function `save_clipboard_image_to_temp_file`](#-function-save_clipboard_image_to_temp_file)
- [🔧 Function `save_qimage_to_temp_file`](#-function-save_qimage_to_temp_file)

</details>

## 🏛️ Class `ImagePicker`

```python
class ImagePicker(QWidget)
```

Configurable image picker for single, multi, or compact drop workflows.

<details>
<summary>Code:</summary>

```python
class ImagePicker(QWidget):

    image_changed = Signal()

    def __init__(
        self,
        parent: QWidget | None = None,
        *,
        mode: ImagePickerMode = ImagePickerMode.SINGLE,
        save_dir: Path | None = None,
        max_image_side: int | None = None,
        fallback_text_edit: QPlainTextEdit | None = None,
        on_paths: Callable[[list[str]], None] | None = None,
        on_double_click: Callable[[], None] | None = None,
        hint_text: str | None = None,
        extra_drop_targets: Sequence[QWidget] = (),
        accept_path: Callable[[str], bool] | None = None,
        show_label: bool = False,
        label_text: str = "",
        show_select_button: bool | None = None,
        show_add_button: bool | None = None,
        show_paste_button: bool | None = None,
        show_clear_button: bool | None = None,
        show_screenshot_button: bool | None = None,
    ) -> None:
        """Initialize the image picker.

        Args:

        - `mode`: `SINGLE`, `MULTI`, or `COMPACT`.
        - `save_dir`: When set, images are copied into `save_dir/img/`.
        - `max_image_side`: Optional downscale limit for stored / pasted images.
        - `fallback_text_edit`: Paste text here when clipboard has text (single mode).
        - `on_paths`: Compact-mode callback with dropped/pasted paths.
        - `on_double_click`: Optional callback for double-click on the drop zone.
        - `hint_text`: Override drop-area hint.
        - `extra_drop_targets`: Additional widgets that accept drops (compact).
        - `accept_path`: Optional path filter for drops; defaults to image extensions.
        - `show_label` / `label_text`: Optional label above the drop area.
        - Button flags: when `None`, defaults follow the mode.

        """
        super().__init__(parent)
        self._mode = mode
        self._save_dir = Path(save_dir) if save_dir else None
        self._max_image_side = max_image_side
        self._fallback_text_edit = fallback_text_edit
        self._on_paths = on_paths
        self._on_double_click = on_double_click
        self._hint_text = hint_text
        self._extra_drop_targets = list(extra_drop_targets)
        self._accept_path = accept_path or is_image_file_path
        self._show_label = show_label
        self._label_text = label_text

        self._show_select_button = (
            show_select_button if show_select_button is not None else mode == ImagePickerMode.SINGLE
        )
        self._show_add_button = show_add_button if show_add_button is not None else mode == ImagePickerMode.MULTI
        # Bottom "Paste" with label: single/multi only. Compact keeps emoji Paste on the zone only.
        self._show_paste_button = (
            show_paste_button if show_paste_button is not None else mode != ImagePickerMode.COMPACT
        )
        self._show_clear_button = show_clear_button if show_clear_button is not None else mode == ImagePickerMode.SINGLE
        # Compact: in-zone emoji. Single/multi: labeled button in the bottom row.
        self._show_screenshot_button = True if show_screenshot_button is None else show_screenshot_button

        self.image_path = ""
        self.image_paths: list[str] = []
        self._filename_line_edit: QLineEdit | None = None
        self._filename_row: ImageFilenameRow | None = None
        self._on_paths_added: Callable[[list[str]], None] | None = None
        self._thumbnail_items: list[ImageThumbnailItem] = []
        self._relayouting_thumbs = False
        self._marked_for_removal: set[str] = set()
        self._retired_paths: set[str] = set()
        self._single_soft_removable = False
        self._single_marked_for_removal = False
        self._clear_button: QPushButton | None = None
        self._drop_has_focus = False
        self._drop_dragging = False
        self._external_file_drag = False
        # Compact AI rows use a soft Fluent strip (hairline + fill), not a dashed card.
        self._quiet_idle = mode == ImagePickerMode.COMPACT

        self.setObjectName("image_picker")
        if mode == ImagePickerMode.COMPACT:
            self._setup_compact_ui()
        else:
            self._setup_picker_ui()
        bind_theme(self, self._refresh_drop_style)
        watch_external_file_drag(self, self._on_external_file_drag)

    def capture_screenshot_region(self) -> None:
        """Capture a screen region via `capture_region` and feed it into the picker."""
        image = capture_region(show_preview=False, show_shutter_button=True, hide_app=True)
        if image is None or image.isNull():
            return
        # Consume the returned image directly instead of round-tripping through
        # the OS clipboard (another app or ClipboardSvc can briefly lock it).
        self._ingest_qimage(image)

    def configure_filename_row(
        self,
        date_edit: QDateEdit | None,
        source_widget: QLineEdit | QComboBox | None = None,
        *,
        source_field_name: str | None = None,
        initial_base: str | None = None,
        lock_auto_sync: bool = False,
    ) -> None:
        """Add filename row synced with date and optional linked template field."""
        if self._mode == ImagePickerMode.COMPACT or not date_edit or not self._save_dir:
            return
        if self._filename_line_edit is not None:
            return

        row = ImageFilenameRow(
            multiple=self._mode == ImagePickerMode.MULTI,
            date_edit=date_edit,
            source_widget=source_widget,
            source_field_name=source_field_name,
            initial_base=initial_base,
            lock_auto_sync=lock_auto_sync,
        )
        self._filename_line_edit = row.line_edit
        self._filename_row = row
        layout = self.layout()
        if isinstance(layout, QVBoxLayout):
            # Insert before the button row (last item).
            layout.insertWidget(max(layout.count() - 1, 0), row)

    def eventFilter(self, watched: QObject, event: QEvent) -> bool:  # noqa: N802
        """Handle focus, click-to-focus, and Ctrl+V on the shared drop area."""
        drop = getattr(self, "_drop_area", None)
        if drop is None:
            return super().eventFilter(watched, event)

        focus_proxy_widgets = (
            drop,
            getattr(self, "_drop_hint", None),
            getattr(self, "_preview_label", None),
            getattr(self, "_thumbs_scroll", None),
            getattr(self, "_thumbs_container", None),
            getattr(self, "_zone_paste_button", None),
            getattr(self, "_zone_screenshot_button", None),
            getattr(self, "_drop_content", None),
        )
        if event.type() == QEvent.Type.MouseButtonPress and watched in focus_proxy_widgets:
            drop.setFocus(Qt.FocusReason.MouseFocusReason)

        if (
            event.type() == QEvent.Type.MouseButtonRelease
            and isinstance(event, QMouseEvent)
            and event.button() == Qt.MouseButton.LeftButton
            and watched is getattr(self, "_preview_label", None)
            and bool(self.image_path)
            and Path(self.image_path).is_file()
        ):
            show_image_lightbox(self.image_path, parent=self.window())
            return True

        double_click_widgets = (
            drop,
            getattr(self, "_drop_hint", None),
            getattr(self, "_drop_content", None),
            getattr(self, "_preview_label", None),
        )
        if (
            self._on_double_click is not None
            and event.type() == QEvent.Type.MouseButtonDblClick
            and isinstance(event, QMouseEvent)
            and event.button() == Qt.MouseButton.LeftButton
            and watched in double_click_widgets
        ):
            self._on_double_click()
            return True

        if watched is drop:
            if event.type() == QEvent.Type.FocusIn:
                self._drop_has_focus = True
                self._refresh_drop_style()
            elif event.type() == QEvent.Type.FocusOut:
                self._drop_has_focus = False
                self._refresh_drop_style()
            elif event.type() == QEvent.Type.DragEnter:
                self._drop_dragging = True
                self._refresh_drop_style()
            elif event.type() in {QEvent.Type.DragLeave, QEvent.Type.Drop}:
                self._drop_dragging = False
                self._refresh_drop_style()
            elif event.type() == QEvent.Type.Resize and self._mode == ImagePickerMode.MULTI:
                self._relayout_multi_thumbnails()
            elif (
                event.type() == QEvent.Type.KeyPress
                and isinstance(event, QKeyEvent)
                and event.key() == Qt.Key.Key_V
                and event.modifiers() == Qt.KeyboardModifier.ControlModifier
            ):
                self._paste_image_from_clipboard()
                return True
        scroll = getattr(self, "_thumbs_scroll", None)
        if (
            self._mode == ImagePickerMode.MULTI
            and scroll is not None
            and watched is scroll.viewport()
            and event.type() == QEvent.Type.Resize
        ):
            self._relayout_multi_thumbnails()
        return super().eventFilter(watched, event)

    def get_image_bytes_and_mime(self) -> tuple[bytes, str] | None:
        """Return bytes and MIME for the first selected image, or `None`."""
        images = self.get_images_bytes_and_mime()
        return images[0] if images else None

    def get_image_path(self) -> str:
        """Get the selected image path (relative to save_dir when configured)."""
        if self._mode == ImagePickerMode.MULTI:
            paths = self.get_image_paths()
            return paths[0] if paths else ""
        if not self.image_path or self._single_marked_for_removal:
            return ""
        return self._path_relative_to_save_dir(self.image_path)

    def get_image_paths(self) -> list[str]:
        """Return active image paths, relative to `save_dir` when configured."""
        if self._mode == ImagePickerMode.SINGLE:
            path = self.get_image_path()
            return [path] if path else []
        if self._mode == ImagePickerMode.COMPACT:
            return []
        return [
            self._path_relative_to_save_dir(path)
            for path in self.image_paths
            if path and path not in self._marked_for_removal
        ]

    def get_images_bytes_and_mime(self) -> list[tuple[bytes, str]]:
        """Read all selected image files as `(bytes, mime)` pairs."""
        if self._mode == ImagePickerMode.SINGLE:
            paths = [] if self._single_marked_for_removal or not self.image_path else [self.image_path]
        else:
            paths = [path for path in self.image_paths if path not in self._marked_for_removal]
        result: list[tuple[bytes, str]] = []
        for path_str in paths:
            if not path_str:
                continue
            path = Path(path_str)
            if not path.is_file():
                continue
            mime = _MIME_BY_SUFFIX.get(path.suffix.lower(), "image/png")
            try:
                data = path.read_bytes()
            except OSError:
                continue
            result.append((data, mime))
        return result

    def get_pending_removed_paths(self) -> list[str]:
        """Return absolute paths marked for deletion on save."""
        pending: set[str] = set(self._retired_paths)
        if self._mode == ImagePickerMode.SINGLE:
            if self._single_marked_for_removal and self.image_path:
                pending.add(self.image_path)
            return sorted(pending)
        pending.update(path for path in self.image_paths if path in self._marked_for_removal)
        return sorted(pending)

    def has_image(self) -> bool:
        """Return `True` if at least one image is selected."""
        if self._mode == ImagePickerMode.MULTI:
            return any(Path(path).is_file() for path in self.image_paths)
        return bool(self.image_path) and Path(self.image_path).is_file()

    def keyPressEvent(self, event: QKeyEvent) -> None:  # noqa: N802
        """Handle Ctrl+V to paste image from clipboard."""
        if event.key() == Qt.Key.Key_V and event.modifiers() == Qt.KeyboardModifier.ControlModifier:
            self._paste_image_from_clipboard()
            event.accept()
            return
        super().keyPressEvent(event)

    @property
    def mode(self) -> ImagePickerMode:
        """Return the picker mode."""
        return self._mode

    def mousePressEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Focus the drop area on click so Ctrl+V works."""
        drop = getattr(self, "_drop_area", None)
        if drop is not None:
            drop.setFocus(Qt.FocusReason.MouseFocusReason)
        super().mousePressEvent(event)

    def paste_image_from_clipboard(self) -> None:
        """Paste image from clipboard into the picker."""
        self._paste_image_from_clipboard()

    def refresh_filename_base(self) -> None:
        """Recompute filename base from linked template fields."""
        if self._filename_row is not None:
            self._filename_row.refresh_auto_base()

    def reset_filename_row(self) -> None:
        """Remove filename row so it can be reconfigured."""
        if self._filename_line_edit is None:
            return
        layout = self.layout()
        if isinstance(layout, QVBoxLayout):
            for index in range(layout.count()):
                item = layout.itemAt(index)
                widget = item.widget() if item is not None else None
                if isinstance(widget, ImageFilenameRow):
                    layout.removeWidget(widget)
                    widget.deleteLater()
                    break
        self._filename_line_edit = None
        self._filename_row = None

    def set_hint_text(self, text: str) -> None:
        """Update the compact/single drop hint label."""
        self._hint_text = text
        if getattr(self, "_drop_hint", None) is not None:
            self._drop_hint.setText(text)
        preview = getattr(self, "_preview_label", None)
        if preview is not None and not self.image_path:
            preview.setText(text)

    def set_image_path(self, path: str, *, soft_removable: bool = False) -> None:
        """Set a single image path (single mode), or clear when empty."""
        if self._mode == ImagePickerMode.MULTI:
            if path:
                self.set_image_paths([path], soft_removable=soft_removable)
            else:
                self.set_image_paths([])
            return
        self._single_marked_for_removal = False
        self._single_soft_removable = False
        self._retired_paths.clear()
        if not path:
            self._clear_single_image()
            return
        if Path(path).exists() or self._resolve_image_path(path) is not None:
            resolved = self._resolve_image_path(path)
            self._set_single_image(str(resolved) if resolved is not None else path)
            self._single_soft_removable = soft_removable and bool(self.image_path)
            self._refresh_single_removal_ui()

    def set_image_paths(self, paths: list[str], *, soft_removable: bool = False) -> None:
        """Replace selected images (multi) or set the first path (single)."""
        if self._mode == ImagePickerMode.SINGLE:
            if paths:
                self.set_image_path(paths[0], soft_removable=soft_removable)
            else:
                self.set_image_path("")
            return
        if self._mode == ImagePickerMode.COMPACT:
            return
        self._clear_all_multi()
        self._retired_paths.clear()
        for path in paths:
            resolved = self._resolve_image_path(path)
            if resolved is not None:
                self._add_multi_image_path(
                    str(resolved),
                    skip_copy_if_in_img_dir=True,
                    from_user_add=not soft_removable,
                )

    def set_on_paths_added(self, callback: Callable[[list[str]], None] | None) -> None:
        """Register callback invoked with original paths when user adds images."""
        self._on_paths_added = callback

    def set_quiet_idle(self, *, quiet: bool) -> None:
        """When `True`, use a soft hairline strip idle; focus/drag still use dashed accent.

        Compact AI attach rows default to this so Finance and Food stay aligned.

        """
        self._quiet_idle = quiet
        self._refresh_drop_style()

    def set_save_dir(self, save_dir: Path | None) -> None:
        """Update target directory for copied images."""
        self._save_dir = Path(save_dir) if save_dir else None

    def showEvent(self, event: QShowEvent) -> None:  # noqa: N802
        """Pick the Fluent or white drop style once the picker sits in its window."""
        self._refresh_drop_style()
        super().showEvent(event)
        if self._mode == ImagePickerMode.MULTI and self._thumbnail_items:
            # Viewport size is final only after the first show layout pass.
            QTimer.singleShot(0, self._relayout_multi_thumbnails)

    def _add_images_dialog(self) -> None:
        file_paths, _ = QFileDialog.getOpenFileNames(self, "Select Images", "", _IMAGE_FILTER)
        valid_paths = [file_path for file_path in file_paths if is_image_file_path(file_path)]
        self._notify_paths_added(valid_paths)
        if self._mode == ImagePickerMode.SINGLE:
            if valid_paths:
                if self._single_marked_for_removal and self.image_path:
                    self._retired_paths.add(self.image_path)
                self._single_marked_for_removal = False
                self._single_soft_removable = False
                self._set_single_image(valid_paths[0])
                self._refresh_single_removal_ui()
            return
        for file_path in valid_paths:
            self._add_multi_image_path(file_path)

    def _add_multi_image_path(
        self,
        file_path: str,
        *,
        skip_copy_if_in_img_dir: bool = False,
        from_user_add: bool = True,
    ) -> None:
        resolved = self._resolve_image_path(file_path)
        if resolved is None:
            return
        source = resolved.resolve()
        if file_path in self.image_paths or str(source) in self.image_paths:
            return

        path_to_store = str(source)
        if self._save_dir:
            try:
                img_dir = self._save_dir.resolve() / "img"
                img_dir.mkdir(parents=True, exist_ok=True)
                if (
                    (skip_copy_if_in_img_dir and (img_dir in source.parents or source.parent == img_dir))
                    or img_dir in source.parents
                    or source.parent == img_dir
                ):
                    path_to_store = str(source)
                else:
                    suffix = source.suffix.lower()
                    base = get_suggested_basename(self._filename_line_edit, source.stem)
                    dest = unique_path_numbered(img_dir, base, suffix)
                    shutil.copy2(source, dest)
                    path_to_store = str(dest)
            except (OSError, ValueError):
                return

        self.image_paths.append(path_to_store)
        soft_remove = not from_user_add
        thumb = ImageThumbnailItem(
            path_to_store,
            on_hard_remove=self._hard_remove_multi_image_path,
            soft_remove=soft_remove,
            on_soft_removal_changed=self._on_multi_soft_removal_changed,
            parent=self._thumbs_container,
        )
        self._thumbnail_items.append(thumb)
        self._thumbs_layout.insertWidget(self._thumbs_layout.count() - 1, thumb)
        self._update_multi_drop_state()
        self.image_changed.emit()

    def _add_user_single_image(self, file_path: str) -> None:
        source = str(Path(file_path).resolve())
        if self._on_paths_added is not None:
            self._on_paths_added([source])
        if self._single_marked_for_removal and self.image_path:
            self._retired_paths.add(self.image_path)
        self._single_marked_for_removal = False
        self._single_soft_removable = False
        self._set_single_image(file_path)
        self._refresh_single_removal_ui()

    def _browse_single_file(self) -> None:
        file_path, _ = QFileDialog.getOpenFileName(self, "Select Image", "", _IMAGE_FILTER)
        if file_path:
            self._add_user_single_image(file_path)

    def _build_button_row(self) -> QHBoxLayout | None:
        if not any(
            (
                self._show_select_button,
                self._show_add_button,
                self._show_screenshot_button,
                self._show_paste_button,
                self._show_clear_button,
            )
        ):
            return None
        button_layout = QHBoxLayout()
        if self._show_select_button:
            browse_button = make_lucide_push_button("Select File", "folder")
            browse_button.clicked.connect(self._browse_single_file)
            button_layout.addWidget(browse_button)
        if self._show_add_button:
            add_button = make_lucide_push_button("Add Images", "plus")
            add_button.clicked.connect(self._add_images_dialog)
            button_layout.addWidget(add_button)
        if self._show_screenshot_button:
            screenshot_button = make_lucide_push_button("Screenshot", _SCREENSHOT_BUTTON_ICON)
            screenshot_button.clicked.connect(self.capture_screenshot_region)
            button_layout.addWidget(screenshot_button)
        if self._show_paste_button:
            paste_button = make_lucide_push_button("Paste", "clipboard-paste")
            if self._mode == ImagePickerMode.SINGLE:
                paste_button.clicked.connect(self._paste_smart_from_clipboard)
            else:
                paste_button.clicked.connect(self._paste_image_from_clipboard)
            button_layout.addWidget(paste_button)
        if self._show_clear_button:
            clear_button = make_lucide_push_button("Clear", CLEAR_BUTTON_ICON)
            clear_button.clicked.connect(self._on_clear_or_restore_single)
            button_layout.addWidget(clear_button)
            self._clear_button = clear_button
        if self._mode == ImagePickerMode.MULTI:
            button_layout.addStretch()
        return button_layout

    def _clear_all_multi(self) -> None:
        for thumb in self._thumbnail_items:
            thumb.setParent(None)
            thumb.deleteLater()
        self._thumbnail_items.clear()
        self.image_paths.clear()
        self._marked_for_removal.clear()
        self._retired_paths.clear()
        self._update_multi_drop_state()
        self.image_changed.emit()

    def _clear_single_image(self) -> None:
        self.image_path = ""
        self._single_soft_removable = False
        self._single_marked_for_removal = False
        if hasattr(self, "_preview_label"):
            self._preview_label.setText(self._hint_text or _DEFAULT_SINGLE_HINT)
            self._preview_label.setPixmap(QPixmap())
            self._preview_label.setStyleSheet(_HINT_LABEL_STYLE)
            self._preview_label.setCursor(Qt.CursorShape.ArrowCursor)
            self._preview_label.setToolTip("")
            self._preview_label.setGraphicsEffect(None)  # ty: ignore[invalid-argument-type]
        self._refresh_single_removal_ui()
        self._refresh_drop_style()
        self.image_changed.emit()

    def _compact_paste_from_clipboard(self) -> None:
        temp_path = save_clipboard_image_to_temp_file(max_image_side=self._max_image_side)
        if temp_path and self._on_paths is not None:
            self._on_paths([temp_path])

    def _compute_multi_thumb_cell(self) -> tuple[int, int]:
        """Return per-thumbnail max width/height that fits the visible scroll viewport."""
        count = len(self._thumbnail_items)
        if count <= 0:
            return THUMB_SIZE_MIN, THUMB_SIZE_MIN
        scroll = getattr(self, "_thumbs_scroll", None)
        drop = getattr(self, "_drop_area", None)
        avail_w = 0
        avail_h = 0
        if scroll is not None:
            viewport = scroll.viewport()
            avail_w = max(0, viewport.width())
            avail_h = max(0, viewport.height())
        # Scroll may still be 0x0 right after setVisible; fall back to the drop frame.
        if (avail_w <= 0 or avail_h <= 0) and drop is not None:
            avail_w = max(avail_w, drop.width() - 48)
            avail_h = max(avail_h, drop.height() - 24)
        if avail_w <= 0 or avail_h <= 0:
            return THUMB_SIZE_MIN, THUMB_SIZE_MIN
        layout = getattr(self, "_thumbs_layout", None)
        spacing = layout.spacing() if layout is not None else 8
        margins = layout.contentsMargins() if layout is not None else None
        margin_w = (margins.left() + margins.right()) if margins is not None else 8
        margin_h = (margins.top() + margins.bottom()) if margins is not None else 8
        gaps = spacing * max(0, count - 1)
        # Never exceed the viewport — a THUMB_SIZE_MIN floor larger than avail_h clips.
        cell_w = max(1, (avail_w - gaps - margin_w) // count)
        cell_h = max(1, avail_h - margin_h)
        return cell_w, cell_h

    def _copy_to_save_dir_single(self, source: Path) -> Path:
        if self._save_dir is None:
            return source
        img_dir = self._save_dir / "img"
        img_dir.mkdir(parents=True, exist_ok=True)
        suffix = source.suffix.lower()
        base = get_suggested_basename(self._filename_line_edit, source.stem)
        dest = unique_path_in_folder(img_dir, base, suffix)
        shutil.copy2(source, dest)
        return dest

    def _downscale_file_if_needed(self, path: Path) -> None:
        if not self._max_image_side or not path.is_file():
            return
        if path.suffix.lower() == ".svg":
            return
        qimage = QImage(str(path))
        if qimage.isNull():
            return
        scaled = downscale_qimage(qimage, self._max_image_side)
        if scaled.width() == qimage.width() and scaled.height() == qimage.height():
            return
        scaled.save(str(path))

    def _hard_remove_multi_image_path(self, path: str) -> None:
        self._marked_for_removal.discard(path)
        if path in self.image_paths:
            self.image_paths.remove(path)
        for thumb in list(self._thumbnail_items):
            if thumb.image_path == path:
                self._thumbnail_items.remove(thumb)
                thumb.setParent(None)
                thumb.deleteLater()
                break
        self._update_multi_drop_state()
        self.image_changed.emit()

    def _ingest_qimage(self, qimage: QImage) -> None:
        """Accept a `QImage` from screenshot capture or clipboard into this picker."""
        if qimage.isNull():
            return
        if self._mode == ImagePickerMode.COMPACT:
            temp_path = save_qimage_to_temp_file(qimage, max_image_side=self._max_image_side)
            if temp_path and self._on_paths is not None:
                self._on_paths([temp_path])
            return
        qimage = downscale_qimage(qimage, self._max_image_side)
        if self._save_dir:
            img_dir = self._save_dir / "img"
            img_dir.mkdir(parents=True, exist_ok=True)
            if self._mode == ImagePickerMode.SINGLE:
                stamp = datetime.now(UTC).strftime("%Y-%m-%d_%H-%M-%S")
                base = get_suggested_basename(self._filename_line_edit, f"pasted_{stamp}")
            else:
                base = get_suggested_basename(self._filename_line_edit, "pasted")
            dest = unique_path_in_folder(img_dir, base, ".png")
            if qimage.save(str(dest)):
                if self._mode == ImagePickerMode.SINGLE:
                    self._add_user_single_image(str(dest))
                else:
                    self._add_multi_image_path(str(dest), skip_copy_if_in_img_dir=True)
            return
        temp_path = save_qimage_to_temp_file(qimage, max_image_side=self._max_image_side)
        if not temp_path:
            return
        if self._mode == ImagePickerMode.SINGLE:
            self._add_user_single_image(temp_path)
        else:
            self._add_multi_image_path(temp_path)

    def _make_in_zone_paste_button(self) -> QPushButton:
        """Emoji-only Paste control placed inside the drop area (right side)."""
        button = QPushButton()
        button.setIcon(create_lucide_icon("clipboard-paste", 18))
        button.setFixedSize(32, 32)
        button.setToolTip("Paste image from clipboard (Ctrl+V)")
        button.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        button.setStyleSheet(_zone_icon_button_qss(self))
        button.installEventFilter(self)
        if self._mode == ImagePickerMode.SINGLE:
            button.clicked.connect(self._paste_smart_from_clipboard)
        else:
            button.clicked.connect(self._paste_image_from_clipboard)
        self._zone_paste_button = button
        return button

    def _make_in_zone_screenshot_button(self) -> QPushButton:
        """Emoji-only screenshot control placed inside the drop area."""
        button = QPushButton()
        button.setIcon(create_lucide_icon(_SCREENSHOT_BUTTON_ICON, 18))
        button.setFixedSize(32, 32)
        button.setToolTip("Capture screen region")
        button.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        button.setStyleSheet(_zone_icon_button_qss(self))
        button.installEventFilter(self)
        button.clicked.connect(self.capture_screenshot_region)
        self._zone_screenshot_button = button
        return button

    def _notify_paths_added(self, paths: list[str]) -> None:
        if paths and self._on_paths_added is not None:
            self._on_paths_added(paths)

    def _on_clear_or_restore_single(self) -> None:
        """Clear new images, or soft-mark / undo for existing edit-mode images."""
        if self._single_soft_removable and self.image_path:
            self._single_marked_for_removal = not self._single_marked_for_removal
            self._refresh_single_removal_ui()
            self.image_changed.emit()
            return
        self._clear_single_image()

    def _on_drop_paths(self, paths: list[str]) -> None:
        valid_paths = [file_path for file_path in paths if self._accept_path(file_path)]
        if not valid_paths:
            return
        if self._mode == ImagePickerMode.COMPACT:
            if self._on_paths is not None:
                self._on_paths(valid_paths)
            return
        self._notify_paths_added(valid_paths)
        if self._mode == ImagePickerMode.SINGLE:
            if self._single_marked_for_removal and self.image_path:
                self._retired_paths.add(self.image_path)
            self._single_marked_for_removal = False
            self._single_soft_removable = False
            self._set_single_image(valid_paths[0])
            self._refresh_single_removal_ui()
            return
        for file_path in valid_paths:
            self._add_multi_image_path(file_path)

    def _on_external_file_drag(self, active: bool) -> None:  # noqa: FBT001
        self._external_file_drag = active
        self._refresh_drop_style()

    def _on_multi_soft_removal_changed(self, path: str, *, marked: bool) -> None:
        if marked:
            self._marked_for_removal.add(path)
        else:
            self._marked_for_removal.discard(path)
        self.image_changed.emit()

    def _paste_image_from_clipboard(self) -> None:
        if self._mode == ImagePickerMode.COMPACT:
            self._compact_paste_from_clipboard()
            return
        clipboard = QApplication.clipboard()
        self._ingest_qimage(clipboard.image())

    def _paste_smart_from_clipboard(self) -> None:
        clipboard = QApplication.clipboard()
        text = clipboard.text()
        if self._fallback_text_edit is not None and text:
            self._fallback_text_edit.insertPlainText(text)
            return
        self._paste_image_from_clipboard()

    def _path_relative_to_save_dir(self, path: str) -> str:
        if not path or not self._save_dir:
            return path
        try:
            resolved = Path(path).resolve()
            save_resolved = self._save_dir.resolve()
            if str(resolved).startswith(str(save_resolved)):
                return str(resolved.relative_to(save_resolved)).replace("\\", "/")
        except (ValueError, OSError):
            pass
        return path

    def _place_content_in_drop_area(self, content: QWidget) -> None:
        """Put main drop content and in-zone emoji buttons into `_drop_area`."""
        self._drop_content = content
        row = QHBoxLayout(self._drop_area)
        row.setContentsMargins(4, 4, 4, 4)
        row.setSpacing(0)
        row.addWidget(content, stretch=1)
        if self._mode == ImagePickerMode.COMPACT and self._show_screenshot_button:
            row.addWidget(self._make_in_zone_screenshot_button(), alignment=Qt.AlignmentFlag.AlignVCenter)
        row.addWidget(self._make_in_zone_paste_button(), alignment=Qt.AlignmentFlag.AlignVCenter)

    def _quiet_idle_drop_qss(self) -> str:
        if is_fluent_themed(self):
            return fluent_soft_drop_zone_qss(palette_for(self), "#image_picker_drop_area")
        muted = "#888"
        return f"""
#image_picker_drop_area {{
    border: 1px solid #dbdbdb;
    border-radius: {RADIUS_CONTROL}px;
    padding: 0px;
    background-color: #fafafa;
}}
#image_picker_drop_area QLabel {{
    border: none;
    background: transparent;
    color: {muted};
}}
""".strip()

    def _refresh_drop_style(self) -> None:
        if not hasattr(self, "_drop_area"):
            return
        selected = self._mode == ImagePickerMode.SINGLE and bool(self.image_path)
        active = not selected and (self._drop_has_focus or self._drop_dragging or self._external_file_drag)
        if self._quiet_idle and not selected and not active:
            sheet = self._quiet_idle_drop_qss()
        elif is_fluent_themed(self):
            sheet = fluent_drop_zone_qss(
                palette_for(self),
                "#image_picker_drop_area",
                selected=selected,
                focused=active,
            )
        elif selected:
            sheet = _DROP_SELECTED_STYLE
        elif active:
            sheet = _DROP_FOCUSED_STYLE
        else:
            sheet = _DROP_NORMAL_STYLE
        if self._drop_area.styleSheet() != sheet:
            self._drop_area.setStyleSheet(sheet)
        self._refresh_zone_buttons()

    def _refresh_single_removal_ui(self) -> None:
        if not hasattr(self, "_preview_label"):
            return
        if self._single_marked_for_removal and self.image_path:
            effect = QGraphicsOpacityEffect(self._preview_label)
            effect.setOpacity(0.35)
            self._preview_label.setGraphicsEffect(effect)
            self._preview_label.setToolTip("Marked for removal — click Restore or save to delete from the note")
            if self._clear_button is not None:
                self._clear_button.setText("Restore")
                self._clear_button.setIcon(create_lucide_icon("rotate-ccw", 18))
                self._clear_button.setToolTip("Undo removal")
        else:
            self._preview_label.setGraphicsEffect(None)  # ty: ignore[invalid-argument-type]
            if self.image_path:
                self._preview_label.setToolTip("Click to preview")
            if self._clear_button is not None:
                self._clear_button.setText("Clear")
                apply_lucide_button_icon(self._clear_button, CLEAR_BUTTON_ICON)
                self._clear_button.setToolTip("Clear image")

    def _refresh_zone_buttons(self) -> None:
        """Keep in-zone camera/paste hover fills on the active Fluent theme."""
        sheet = _zone_icon_button_qss(self)
        for attr in ("_zone_paste_button", "_zone_screenshot_button"):
            button = getattr(self, attr, None)
            if isinstance(button, QPushButton) and button.styleSheet() != sheet:
                button.setStyleSheet(sheet)

    def _relayout_multi_thumbnails(self) -> None:
        """Fit each thumbnail fully inside the visible viewport (no crop)."""
        if self._relayouting_thumbs:
            return
        if self._mode != ImagePickerMode.MULTI or not self._thumbnail_items:
            return
        if not hasattr(self, "_thumbs_scroll") or not hasattr(self, "_thumbs_layout"):
            return
        self._relayouting_thumbs = True
        try:
            cell_w, cell_h = self._compute_multi_thumb_cell()
            for thumb in self._thumbnail_items:
                thumb.set_display_bounds(cell_w, cell_h)
            margins = self._thumbs_layout.contentsMargins()
            spacing = self._thumbs_layout.spacing()
            count = len(self._thumbnail_items)
            thumbs_w = sum(thumb.width() for thumb in self._thumbnail_items)
            thumbs_h = max((thumb.height() for thumb in self._thumbnail_items), default=THUMB_SIZE_MIN)
            width = margins.left() + margins.right() + thumbs_w + spacing * max(0, count - 1)
            height = margins.top() + margins.bottom() + thumbs_h
            viewport = self._thumbs_scroll.viewport()
            # Wide enough for horizontal scroll when many thumbs; do not force the
            # container taller than content (that used to inflate min-height and clip).
            self._thumbs_container.setMinimumSize(
                max(width, viewport.width() if count == 1 else width),
                height,
            )
            self._thumbs_scroll.setMinimumHeight(THUMB_SIZE_MIN + 16)
        finally:
            self._relayouting_thumbs = False

    def _resolve_image_path(self, path: str) -> Path | None:
        if not path.strip():
            return None
        candidate = Path(path)
        if candidate.is_absolute() and candidate.exists():
            return candidate
        if candidate.exists():
            return candidate.resolve()
        if self._save_dir is not None:
            for base in (self._save_dir, self._save_dir.parent):
                joined = (base / path).resolve()
                if joined.exists():
                    return joined
        return None

    def _set_single_image(self, file_path: str) -> None:
        source = Path(file_path).resolve()
        if not source.exists():
            return
        if self._save_dir:
            try:
                img_dir = self._save_dir.resolve() / "img"
                if img_dir in source.parents or source.parent == img_dir:
                    self.image_path = str(source)
                else:
                    dest = self._copy_to_save_dir_single(source)
                    self.image_path = str(dest)
            except (OSError, ValueError):
                self.image_path = file_path
        else:
            self.image_path = file_path
        self._downscale_file_if_needed(Path(self.image_path))
        if hasattr(self, "_preview_label"):
            pixmap = load_image_pixmap(self.image_path)
            if pixmap is not None and not pixmap.isNull():
                scaled_pixmap = pixmap.scaled(
                    self._preview_label.size(),
                    Qt.AspectRatioMode.KeepAspectRatio,
                    Qt.TransformationMode.SmoothTransformation,
                )
                self._preview_label.setPixmap(scaled_pixmap)
                self._preview_label.setText("")
                self._preview_label.setCursor(Qt.CursorShape.PointingHandCursor)
                self._preview_label.setToolTip("Click to preview")
            else:
                self._preview_label.setPixmap(QPixmap())
                self._preview_label.setText(Path(self.image_path).name)
                self._preview_label.setCursor(Qt.CursorShape.ArrowCursor)
                self._preview_label.setToolTip("")
        self._refresh_single_removal_ui()
        self._refresh_drop_style()
        self.image_changed.emit()

    def _setup_compact_ui(self) -> None:
        """Compact trigger zone: dashed look with emoji Paste inside the drop area only."""
        layout = QVBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.setSpacing(0)

        self._drop_area = QFrame()
        self._drop_area.setObjectName("image_picker_drop_area")
        self._drop_area.setFrameShape(QFrame.Shape.NoFrame)
        self._drop_area.setAttribute(Qt.WidgetAttribute.WA_StyledBackground, on=True)
        self._drop_area.setMinimumHeight(48)
        self._drop_area.setFocusPolicy(Qt.FocusPolicy.StrongFocus)
        self._drop_area.installEventFilter(self)
        self._refresh_drop_style()

        self._drop_hint = QLabel(self._hint_text or _DEFAULT_COMPACT_HINT)
        self._drop_hint.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._drop_hint.setStyleSheet(_HINT_LABEL_STYLE)
        self._drop_hint.setWordWrap(True)
        self._drop_hint.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        self._drop_hint.installEventFilter(self)
        self._place_content_in_drop_area(self._drop_hint)

        install_url_drop_handlers(self._drop_area, self._on_drop_paths, filter_path=self._accept_path)
        for target in self._extra_drop_targets:
            install_url_drop_handlers(target, self._on_drop_paths, filter_path=self._accept_path)

        layout.addWidget(self._drop_area)

    def _setup_picker_ui(self) -> None:
        layout = QVBoxLayout(self)

        if self._show_label and self._label_text:
            layout.addWidget(QLabel(self._label_text))

        self._drop_area = QFrame()
        self._drop_area.setObjectName("image_picker_drop_area")
        self._drop_area.setFrameShape(QFrame.Shape.NoFrame)
        self._drop_area.setAttribute(Qt.WidgetAttribute.WA_StyledBackground, on=True)
        self._drop_area.setMinimumHeight(100 if self._mode == ImagePickerMode.SINGLE else 120)
        self._drop_area.setFocusPolicy(Qt.FocusPolicy.StrongFocus)
        self._drop_area.installEventFilter(self)
        self._refresh_drop_style()

        content = QWidget()
        content.setStyleSheet("background: transparent; border: none;")
        drop_layout = QVBoxLayout(content)
        drop_layout.setContentsMargins(4, 4, 0, 4)

        if self._mode == ImagePickerMode.SINGLE:
            self._preview_label = QLabel(self._hint_text or _DEFAULT_SINGLE_HINT)
            self._preview_label.setAlignment(Qt.AlignmentFlag.AlignCenter)
            self._preview_label.setStyleSheet(_HINT_LABEL_STYLE)
            self._preview_label.setMinimumHeight(100)
            self._preview_label.setFocusPolicy(Qt.FocusPolicy.NoFocus)
            self._preview_label.installEventFilter(self)
            drop_layout.addWidget(self._preview_label)
        else:
            self._thumbs_container = QWidget()
            self._thumbs_container.setStyleSheet("background: transparent;")
            self._thumbs_layout = QHBoxLayout(self._thumbs_container)
            self._thumbs_layout.setContentsMargins(4, 4, 4, 4)
            self._thumbs_layout.setSpacing(8)
            self._thumbs_layout.addStretch()

            self._drop_hint = QLabel(self._hint_text or _DEFAULT_MULTI_HINT)
            self._drop_hint.setAlignment(Qt.AlignmentFlag.AlignCenter)
            self._drop_hint.setStyleSheet(_HINT_LABEL_STYLE)
            self._drop_hint.setWordWrap(True)
            self._drop_hint.setFocusPolicy(Qt.FocusPolicy.NoFocus)
            self._drop_hint.installEventFilter(self)
            self._thumbs_scroll = QScrollArea()
            self._thumbs_scroll.setFrameShape(QFrame.Shape.NoFrame)
            self._thumbs_scroll.setStyleSheet("QScrollArea { border: none; background: transparent; }")
            self._thumbs_scroll.setWidgetResizable(True)
            self._thumbs_scroll.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAsNeeded)
            # AsNeeded: tall screenshots must remain reachable if fit is still short.
            self._thumbs_scroll.setVerticalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAsNeeded)
            self._thumbs_scroll.setFocusPolicy(Qt.FocusPolicy.NoFocus)
            self._thumbs_scroll.installEventFilter(self)
            self._thumbs_container.setFocusPolicy(Qt.FocusPolicy.NoFocus)
            self._thumbs_container.installEventFilter(self)
            self._thumbs_scroll.setWidget(self._thumbs_container)
            self._thumbs_scroll.setMinimumHeight(THUMB_SIZE_MIN + 16)
            self._thumbs_scroll.viewport().installEventFilter(self)
            drop_layout.addWidget(self._drop_hint, 1)
            drop_layout.addWidget(self._thumbs_scroll, 1)
            self._update_multi_drop_state()

        self._place_content_in_drop_area(content)
        install_url_drop_handlers(self._drop_area, self._on_drop_paths, filter_path=self._accept_path)
        layout.addWidget(self._drop_area)
        button_row = self._build_button_row()
        if button_row is not None:
            layout.addLayout(button_row)

    def _update_multi_drop_state(self) -> None:
        if not hasattr(self, "_drop_hint"):
            return
        has_images = bool(self._thumbnail_items)
        self._drop_hint.setVisible(not has_images)
        self._thumbs_scroll.setVisible(has_images)
        self._refresh_drop_style()
        if has_images:
            self._relayout_multi_thumbnails()
            # Second pass after Qt assigns the scroll viewport a real size.
            QTimer.singleShot(0, self._relayout_multi_thumbnails)
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None = None, *, mode: ImagePickerMode = ImagePickerMode.SINGLE, save_dir: Path | None = None, max_image_side: int | None = None, fallback_text_edit: QPlainTextEdit | None = None, on_paths: Callable[[list[str]], None] | None = None, on_double_click: Callable[[], None] | None = None, hint_text: str | None = None, extra_drop_targets: Sequence[QWidget] = (), accept_path: Callable[[str], bool] | None = None, show_label: bool = False, label_text: str = '', show_select_button: bool | None = None, show_add_button: bool | None = None, show_paste_button: bool | None = None, show_clear_button: bool | None = None, show_screenshot_button: bool | None = None) -> None
```

Initialize the image picker.

Args:

- [`mode`](#%EF%B8%8F-method-mode-property): `SINGLE`, `MULTI`, or `COMPACT`.
- `save_dir`: When set, images are copied into `save_dir/img/`.
- `max_image_side`: Optional downscale limit for stored / pasted images.
- `fallback_text_edit`: Paste text here when clipboard has text (single mode).
- `on_paths`: Compact-mode callback with dropped/pasted paths.
- `on_double_click`: Optional callback for double-click on the drop zone.
- `hint_text`: Override drop-area hint.
- `extra_drop_targets`: Additional widgets that accept drops (compact).
- `accept_path`: Optional path filter for drops; defaults to image extensions.
- `show_label` / `label_text`: Optional label above the drop area.
- Button flags: when `None`, defaults follow the mode.

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        parent: QWidget | None = None,
        *,
        mode: ImagePickerMode = ImagePickerMode.SINGLE,
        save_dir: Path | None = None,
        max_image_side: int | None = None,
        fallback_text_edit: QPlainTextEdit | None = None,
        on_paths: Callable[[list[str]], None] | None = None,
        on_double_click: Callable[[], None] | None = None,
        hint_text: str | None = None,
        extra_drop_targets: Sequence[QWidget] = (),
        accept_path: Callable[[str], bool] | None = None,
        show_label: bool = False,
        label_text: str = "",
        show_select_button: bool | None = None,
        show_add_button: bool | None = None,
        show_paste_button: bool | None = None,
        show_clear_button: bool | None = None,
        show_screenshot_button: bool | None = None,
    ) -> None:
        super().__init__(parent)
        self._mode = mode
        self._save_dir = Path(save_dir) if save_dir else None
        self._max_image_side = max_image_side
        self._fallback_text_edit = fallback_text_edit
        self._on_paths = on_paths
        self._on_double_click = on_double_click
        self._hint_text = hint_text
        self._extra_drop_targets = list(extra_drop_targets)
        self._accept_path = accept_path or is_image_file_path
        self._show_label = show_label
        self._label_text = label_text

        self._show_select_button = (
            show_select_button if show_select_button is not None else mode == ImagePickerMode.SINGLE
        )
        self._show_add_button = show_add_button if show_add_button is not None else mode == ImagePickerMode.MULTI
        # Bottom "Paste" with label: single/multi only. Compact keeps emoji Paste on the zone only.
        self._show_paste_button = (
            show_paste_button if show_paste_button is not None else mode != ImagePickerMode.COMPACT
        )
        self._show_clear_button = show_clear_button if show_clear_button is not None else mode == ImagePickerMode.SINGLE
        # Compact: in-zone emoji. Single/multi: labeled button in the bottom row.
        self._show_screenshot_button = True if show_screenshot_button is None else show_screenshot_button

        self.image_path = ""
        self.image_paths: list[str] = []
        self._filename_line_edit: QLineEdit | None = None
        self._filename_row: ImageFilenameRow | None = None
        self._on_paths_added: Callable[[list[str]], None] | None = None
        self._thumbnail_items: list[ImageThumbnailItem] = []
        self._relayouting_thumbs = False
        self._marked_for_removal: set[str] = set()
        self._retired_paths: set[str] = set()
        self._single_soft_removable = False
        self._single_marked_for_removal = False
        self._clear_button: QPushButton | None = None
        self._drop_has_focus = False
        self._drop_dragging = False
        self._external_file_drag = False
        # Compact AI rows use a soft Fluent strip (hairline + fill), not a dashed card.
        self._quiet_idle = mode == ImagePickerMode.COMPACT

        self.setObjectName("image_picker")
        if mode == ImagePickerMode.COMPACT:
            self._setup_compact_ui()
        else:
            self._setup_picker_ui()
        bind_theme(self, self._refresh_drop_style)
        watch_external_file_drag(self, self._on_external_file_drag)
```

</details>

### ⚙️ Method `capture_screenshot_region`

```python
def capture_screenshot_region(self) -> None
```

Capture a screen region via `capture_region` and feed it into the picker.

<details>
<summary>Code:</summary>

```python
def capture_screenshot_region(self) -> None:
        image = capture_region(show_preview=False, show_shutter_button=True, hide_app=True)
        if image is None or image.isNull():
            return
        # Consume the returned image directly instead of round-tripping through
        # the OS clipboard (another app or ClipboardSvc can briefly lock it).
        self._ingest_qimage(image)
```

</details>

### ⚙️ Method `configure_filename_row`

```python
def configure_filename_row(self, date_edit: QDateEdit | None, source_widget: QLineEdit | QComboBox | None = None, *, source_field_name: str | None = None, initial_base: str | None = None, lock_auto_sync: bool = False) -> None
```

Add filename row synced with date and optional linked template field.

<details>
<summary>Code:</summary>

```python
def configure_filename_row(
        self,
        date_edit: QDateEdit | None,
        source_widget: QLineEdit | QComboBox | None = None,
        *,
        source_field_name: str | None = None,
        initial_base: str | None = None,
        lock_auto_sync: bool = False,
    ) -> None:
        if self._mode == ImagePickerMode.COMPACT or not date_edit or not self._save_dir:
            return
        if self._filename_line_edit is not None:
            return

        row = ImageFilenameRow(
            multiple=self._mode == ImagePickerMode.MULTI,
            date_edit=date_edit,
            source_widget=source_widget,
            source_field_name=source_field_name,
            initial_base=initial_base,
            lock_auto_sync=lock_auto_sync,
        )
        self._filename_line_edit = row.line_edit
        self._filename_row = row
        layout = self.layout()
        if isinstance(layout, QVBoxLayout):
            # Insert before the button row (last item).
            layout.insertWidget(max(layout.count() - 1, 0), row)
```

</details>

### ⚙️ Method `eventFilter`

```python
def eventFilter(self, watched: QObject, event: QEvent) -> bool
```

Handle focus, click-to-focus, and Ctrl+V on the shared drop area.

<details>
<summary>Code:</summary>

```python
def eventFilter(self, watched: QObject, event: QEvent) -> bool:  # noqa: N802
        drop = getattr(self, "_drop_area", None)
        if drop is None:
            return super().eventFilter(watched, event)

        focus_proxy_widgets = (
            drop,
            getattr(self, "_drop_hint", None),
            getattr(self, "_preview_label", None),
            getattr(self, "_thumbs_scroll", None),
            getattr(self, "_thumbs_container", None),
            getattr(self, "_zone_paste_button", None),
            getattr(self, "_zone_screenshot_button", None),
            getattr(self, "_drop_content", None),
        )
        if event.type() == QEvent.Type.MouseButtonPress and watched in focus_proxy_widgets:
            drop.setFocus(Qt.FocusReason.MouseFocusReason)

        if (
            event.type() == QEvent.Type.MouseButtonRelease
            and isinstance(event, QMouseEvent)
            and event.button() == Qt.MouseButton.LeftButton
            and watched is getattr(self, "_preview_label", None)
            and bool(self.image_path)
            and Path(self.image_path).is_file()
        ):
            show_image_lightbox(self.image_path, parent=self.window())
            return True

        double_click_widgets = (
            drop,
            getattr(self, "_drop_hint", None),
            getattr(self, "_drop_content", None),
            getattr(self, "_preview_label", None),
        )
        if (
            self._on_double_click is not None
            and event.type() == QEvent.Type.MouseButtonDblClick
            and isinstance(event, QMouseEvent)
            and event.button() == Qt.MouseButton.LeftButton
            and watched in double_click_widgets
        ):
            self._on_double_click()
            return True

        if watched is drop:
            if event.type() == QEvent.Type.FocusIn:
                self._drop_has_focus = True
                self._refresh_drop_style()
            elif event.type() == QEvent.Type.FocusOut:
                self._drop_has_focus = False
                self._refresh_drop_style()
            elif event.type() == QEvent.Type.DragEnter:
                self._drop_dragging = True
                self._refresh_drop_style()
            elif event.type() in {QEvent.Type.DragLeave, QEvent.Type.Drop}:
                self._drop_dragging = False
                self._refresh_drop_style()
            elif event.type() == QEvent.Type.Resize and self._mode == ImagePickerMode.MULTI:
                self._relayout_multi_thumbnails()
            elif (
                event.type() == QEvent.Type.KeyPress
                and isinstance(event, QKeyEvent)
                and event.key() == Qt.Key.Key_V
                and event.modifiers() == Qt.KeyboardModifier.ControlModifier
            ):
                self._paste_image_from_clipboard()
                return True
        scroll = getattr(self, "_thumbs_scroll", None)
        if (
            self._mode == ImagePickerMode.MULTI
            and scroll is not None
            and watched is scroll.viewport()
            and event.type() == QEvent.Type.Resize
        ):
            self._relayout_multi_thumbnails()
        return super().eventFilter(watched, event)
```

</details>

### ⚙️ Method `get_image_bytes_and_mime`

```python
def get_image_bytes_and_mime(self) -> tuple[bytes, str] | None
```

Return bytes and MIME for the first selected image, or `None`.

<details>
<summary>Code:</summary>

```python
def get_image_bytes_and_mime(self) -> tuple[bytes, str] | None:
        images = self.get_images_bytes_and_mime()
        return images[0] if images else None
```

</details>

### ⚙️ Method `get_image_path`

```python
def get_image_path(self) -> str
```

Get the selected image path (relative to save_dir when configured).

<details>
<summary>Code:</summary>

```python
def get_image_path(self) -> str:
        if self._mode == ImagePickerMode.MULTI:
            paths = self.get_image_paths()
            return paths[0] if paths else ""
        if not self.image_path or self._single_marked_for_removal:
            return ""
        return self._path_relative_to_save_dir(self.image_path)
```

</details>

### ⚙️ Method `get_image_paths`

```python
def get_image_paths(self) -> list[str]
```

Return active image paths, relative to `save_dir` when configured.

<details>
<summary>Code:</summary>

```python
def get_image_paths(self) -> list[str]:
        if self._mode == ImagePickerMode.SINGLE:
            path = self.get_image_path()
            return [path] if path else []
        if self._mode == ImagePickerMode.COMPACT:
            return []
        return [
            self._path_relative_to_save_dir(path)
            for path in self.image_paths
            if path and path not in self._marked_for_removal
        ]
```

</details>

### ⚙️ Method `get_images_bytes_and_mime`

```python
def get_images_bytes_and_mime(self) -> list[tuple[bytes, str]]
```

Read all selected image files as `(bytes, mime)` pairs.

<details>
<summary>Code:</summary>

```python
def get_images_bytes_and_mime(self) -> list[tuple[bytes, str]]:
        if self._mode == ImagePickerMode.SINGLE:
            paths = [] if self._single_marked_for_removal or not self.image_path else [self.image_path]
        else:
            paths = [path for path in self.image_paths if path not in self._marked_for_removal]
        result: list[tuple[bytes, str]] = []
        for path_str in paths:
            if not path_str:
                continue
            path = Path(path_str)
            if not path.is_file():
                continue
            mime = _MIME_BY_SUFFIX.get(path.suffix.lower(), "image/png")
            try:
                data = path.read_bytes()
            except OSError:
                continue
            result.append((data, mime))
        return result
```

</details>

### ⚙️ Method `get_pending_removed_paths`

```python
def get_pending_removed_paths(self) -> list[str]
```

Return absolute paths marked for deletion on save.

<details>
<summary>Code:</summary>

```python
def get_pending_removed_paths(self) -> list[str]:
        pending: set[str] = set(self._retired_paths)
        if self._mode == ImagePickerMode.SINGLE:
            if self._single_marked_for_removal and self.image_path:
                pending.add(self.image_path)
            return sorted(pending)
        pending.update(path for path in self.image_paths if path in self._marked_for_removal)
        return sorted(pending)
```

</details>

### ⚙️ Method `has_image`

```python
def has_image(self) -> bool
```

Return `True` if at least one image is selected.

<details>
<summary>Code:</summary>

```python
def has_image(self) -> bool:
        if self._mode == ImagePickerMode.MULTI:
            return any(Path(path).is_file() for path in self.image_paths)
        return bool(self.image_path) and Path(self.image_path).is_file()
```

</details>

### ⚙️ Method `keyPressEvent`

```python
def keyPressEvent(self, event: QKeyEvent) -> None
```

Handle Ctrl+V to paste image from clipboard.

<details>
<summary>Code:</summary>

```python
def keyPressEvent(self, event: QKeyEvent) -> None:  # noqa: N802
        if event.key() == Qt.Key.Key_V and event.modifiers() == Qt.KeyboardModifier.ControlModifier:
            self._paste_image_from_clipboard()
            event.accept()
            return
        super().keyPressEvent(event)
```

</details>

### ⚙️ Method `mode (property)`

```python
def mode(self) -> ImagePickerMode
```

Return the picker mode.

<details>
<summary>Code:</summary>

```python
def mode(self) -> ImagePickerMode:
        return self._mode
```

</details>

### ⚙️ Method `mousePressEvent`

```python
def mousePressEvent(self, event: QMouseEvent) -> None
```

Focus the drop area on click so Ctrl+V works.

<details>
<summary>Code:</summary>

```python
def mousePressEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        drop = getattr(self, "_drop_area", None)
        if drop is not None:
            drop.setFocus(Qt.FocusReason.MouseFocusReason)
        super().mousePressEvent(event)
```

</details>

### ⚙️ Method `paste_image_from_clipboard`

```python
def paste_image_from_clipboard(self) -> None
```

Paste image from clipboard into the picker.

<details>
<summary>Code:</summary>

```python
def paste_image_from_clipboard(self) -> None:
        self._paste_image_from_clipboard()
```

</details>

### ⚙️ Method `refresh_filename_base`

```python
def refresh_filename_base(self) -> None
```

Recompute filename base from linked template fields.

<details>
<summary>Code:</summary>

```python
def refresh_filename_base(self) -> None:
        if self._filename_row is not None:
            self._filename_row.refresh_auto_base()
```

</details>

### ⚙️ Method `reset_filename_row`

```python
def reset_filename_row(self) -> None
```

Remove filename row so it can be reconfigured.

<details>
<summary>Code:</summary>

```python
def reset_filename_row(self) -> None:
        if self._filename_line_edit is None:
            return
        layout = self.layout()
        if isinstance(layout, QVBoxLayout):
            for index in range(layout.count()):
                item = layout.itemAt(index)
                widget = item.widget() if item is not None else None
                if isinstance(widget, ImageFilenameRow):
                    layout.removeWidget(widget)
                    widget.deleteLater()
                    break
        self._filename_line_edit = None
        self._filename_row = None
```

</details>

### ⚙️ Method `set_hint_text`

```python
def set_hint_text(self, text: str) -> None
```

Update the compact/single drop hint label.

<details>
<summary>Code:</summary>

```python
def set_hint_text(self, text: str) -> None:
        self._hint_text = text
        if getattr(self, "_drop_hint", None) is not None:
            self._drop_hint.setText(text)
        preview = getattr(self, "_preview_label", None)
        if preview is not None and not self.image_path:
            preview.setText(text)
```

</details>

### ⚙️ Method `set_image_path`

```python
def set_image_path(self, path: str, *, soft_removable: bool = False) -> None
```

Set a single image path (single mode), or clear when empty.

<details>
<summary>Code:</summary>

```python
def set_image_path(self, path: str, *, soft_removable: bool = False) -> None:
        if self._mode == ImagePickerMode.MULTI:
            if path:
                self.set_image_paths([path], soft_removable=soft_removable)
            else:
                self.set_image_paths([])
            return
        self._single_marked_for_removal = False
        self._single_soft_removable = False
        self._retired_paths.clear()
        if not path:
            self._clear_single_image()
            return
        if Path(path).exists() or self._resolve_image_path(path) is not None:
            resolved = self._resolve_image_path(path)
            self._set_single_image(str(resolved) if resolved is not None else path)
            self._single_soft_removable = soft_removable and bool(self.image_path)
            self._refresh_single_removal_ui()
```

</details>

### ⚙️ Method `set_image_paths`

```python
def set_image_paths(self, paths: list[str], *, soft_removable: bool = False) -> None
```

Replace selected images (multi) or set the first path (single).

<details>
<summary>Code:</summary>

```python
def set_image_paths(self, paths: list[str], *, soft_removable: bool = False) -> None:
        if self._mode == ImagePickerMode.SINGLE:
            if paths:
                self.set_image_path(paths[0], soft_removable=soft_removable)
            else:
                self.set_image_path("")
            return
        if self._mode == ImagePickerMode.COMPACT:
            return
        self._clear_all_multi()
        self._retired_paths.clear()
        for path in paths:
            resolved = self._resolve_image_path(path)
            if resolved is not None:
                self._add_multi_image_path(
                    str(resolved),
                    skip_copy_if_in_img_dir=True,
                    from_user_add=not soft_removable,
                )
```

</details>

### ⚙️ Method `set_on_paths_added`

```python
def set_on_paths_added(self, callback: Callable[[list[str]], None] | None) -> None
```

Register callback invoked with original paths when user adds images.

<details>
<summary>Code:</summary>

```python
def set_on_paths_added(self, callback: Callable[[list[str]], None] | None) -> None:
        self._on_paths_added = callback
```

</details>

### ⚙️ Method `set_quiet_idle`

```python
def set_quiet_idle(self, *, quiet: bool) -> None
```

When `True`, use a soft hairline strip idle; focus/drag still use dashed accent.

Compact AI attach rows default to this so Finance and Food stay aligned.

<details>
<summary>Code:</summary>

```python
def set_quiet_idle(self, *, quiet: bool) -> None:
        self._quiet_idle = quiet
        self._refresh_drop_style()
```

</details>

### ⚙️ Method `set_save_dir`

```python
def set_save_dir(self, save_dir: Path | None) -> None
```

Update target directory for copied images.

<details>
<summary>Code:</summary>

```python
def set_save_dir(self, save_dir: Path | None) -> None:
        self._save_dir = Path(save_dir) if save_dir else None
```

</details>

### ⚙️ Method `showEvent`

```python
def showEvent(self, event: QShowEvent) -> None
```

Pick the Fluent or white drop style once the picker sits in its window.

<details>
<summary>Code:</summary>

```python
def showEvent(self, event: QShowEvent) -> None:  # noqa: N802
        self._refresh_drop_style()
        super().showEvent(event)
        if self._mode == ImagePickerMode.MULTI and self._thumbnail_items:
            # Viewport size is final only after the first show layout pass.
            QTimer.singleShot(0, self._relayout_multi_thumbnails)
```

</details>

## 🔧 Function `downscale_qimage`

```python
def downscale_qimage(qimage: QImage, max_side: int | None) -> QImage
```

Return image scaled down so neither side exceeds max_side.

<details>
<summary>Code:</summary>

```python
def downscale_qimage(qimage: QImage, max_side: int | None) -> QImage:
    if qimage.isNull() or not max_side or max_side <= 0:
        return qimage
    if qimage.width() <= max_side and qimage.height() <= max_side:
        return qimage
    return qimage.scaled(
        max_side,
        max_side,
        Qt.AspectRatioMode.KeepAspectRatio,
        Qt.TransformationMode.SmoothTransformation,
    )
```

</details>

## 🔧 Function `is_image_file_path`

```python
def is_image_file_path(file_path: str) -> bool
```

Return `True` if path has a supported image extension.

<details>
<summary>Code:</summary>

```python
def is_image_file_path(file_path: str) -> bool:
    return Path(file_path).suffix.lower() in _IMAGE_EXTENSIONS
```

</details>

## 🔧 Function `save_clipboard_image_to_temp_file`

```python
def save_clipboard_image_to_temp_file(*, max_image_side: int | None = None) -> str | None
```

Save clipboard image to a temporary PNG file and return its path.

<details>
<summary>Code:</summary>

```python
def save_clipboard_image_to_temp_file(*, max_image_side: int | None = None) -> str | None:
    return save_qimage_to_temp_file(QApplication.clipboard().image(), max_image_side=max_image_side)
```

</details>

## 🔧 Function `save_qimage_to_temp_file`

```python
def save_qimage_to_temp_file(qimage: QImage, *, max_image_side: int | None = None) -> str | None
```

Save a `QImage` to a temporary PNG file and return its path.

<details>
<summary>Code:</summary>

```python
def save_qimage_to_temp_file(qimage: QImage, *, max_image_side: int | None = None) -> str | None:
    if qimage.isNull():
        return None
    qimage = downscale_qimage(qimage, max_image_side)
    with NamedTemporaryFile(suffix=".png", delete=False) as f:
        tmp = Path(f.name)
    if qimage.save(str(tmp)):
        return str(tmp)
    return None
```

</details>
