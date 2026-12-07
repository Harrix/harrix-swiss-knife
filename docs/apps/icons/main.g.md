---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `main.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `KeyValueTableDialog`](#%EF%B8%8F-class-keyvaluetabledialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
- [🏛️ Class `MainWindow`](#%EF%B8%8F-class-mainwindow)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__-1)
  - [⚙️ Method `closeEvent`](#%EF%B8%8F-method-closeevent)
  - [⚙️ Method `keyboard_shortcut_help_entries`](#%EF%B8%8F-method-keyboard_shortcut_help_entries)
  - [⚙️ Method `nativeEvent`](#%EF%B8%8F-method-nativeevent)
- [🔧 Function `empty_grid_cta`](#-function-empty_grid_cta)
- [🔧 Function `main`](#-function-main)

</details>

## 🏛️ Class `KeyValueTableDialog`

```python
class KeyValueTableDialog(QDialog)
```

Dialog displaying key-value pairs in a table with a copy button for each row.

<details>
<summary>Code:</summary>

```python
class KeyValueTableDialog(QDialog):

    meta_filter_requested = Signal(str, str)

    def __init__(
        self,
        parent: QWidget | None,
        title: str,
        data: list[tuple[str, str]],
        *,
        previews: list[tuple[str, QPixmap]] | None = None,
        actions: list[tuple[str, object, bool]] | None = None,
        rich_values: dict[str, str] | None = None,
    ) -> None:
        """Initialize the dialog.

        `actions` is `(label, callback, enabled)` for extra buttons on the bottom row.
        `rich_values` maps property names to HTML shown instead of plain text (meta links).

        """
        super().__init__(parent)
        self.setWindowTitle(title)
        self.setModal(False)
        self.setAttribute(Qt.WidgetAttribute.WA_DeleteOnClose, on=True)
        self.resize(880 if previews else 600, 520 if previews else 400)
        self.action_buttons: list[QPushButton] = []
        self._rich_values = dict(rich_values or {})

        self.table = QTableWidget(len(data), 3)
        self.table.setHorizontalHeaderLabels(["Property", "Value", ""])
        self.table.horizontalHeader().setSectionResizeMode(0, QHeaderView.ResizeMode.ResizeToContents)
        self.table.horizontalHeader().setSectionResizeMode(1, QHeaderView.ResizeMode.Stretch)
        self.table.horizontalHeader().setSectionResizeMode(2, QHeaderView.ResizeMode.Fixed)
        self.table.setColumnWidth(2, 40)
        self.table.verticalHeader().setVisible(False)
        self.table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        self.table.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
        self.table.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
        self.table.setWordWrap(True)
        self.table.verticalHeader().setSectionResizeMode(QHeaderView.ResizeMode.ResizeToContents)

        for row, (key, value) in enumerate(data):
            key_item = QTableWidgetItem(key)
            self.table.setItem(row, 0, key_item)

            rich = self._rich_values.get(key)
            if rich:
                value_label = QLabel()
                value_label.setTextFormat(Qt.TextFormat.RichText)
                value_label.setText(rich)
                value_label.setWordWrap(True)
                value_label.setTextInteractionFlags(
                    Qt.TextInteractionFlag.TextBrowserInteraction | Qt.TextInteractionFlag.LinksAccessibleByMouse,
                )
                value_label.setOpenExternalLinks(False)
                value_label.linkActivated.connect(self._on_meta_link_activated)
                self.table.setCellWidget(row, 1, value_label)
            else:
                value_item = QTableWidgetItem(value)
                self.table.setItem(row, 1, value_item)

            copy_btn = make_lucide_push_button("", COPY_BUTTON_ICON)
            copy_btn.setToolTip("Copy value")
            copy_btn.setCursor(Qt.CursorShape.PointingHandCursor)
            copy_btn.clicked.connect(lambda _checked, v=value: self._copy_value(v))
            self.table.setCellWidget(row, 2, copy_btn)

        root = QVBoxLayout(self)
        if previews:
            content = QHBoxLayout()
            content.addWidget(_preview_list_widget(previews))
            content.addWidget(self.table, stretch=1)
            root.addLayout(content, stretch=1)
        else:
            root.addWidget(self.table, stretch=1)

        btn_row = QHBoxLayout()
        for label, callback, enabled in actions or []:
            btn = QPushButton(label)
            apply_leading_chrome_button_icon(btn)
            btn.setEnabled(enabled)
            if callable(callback):
                btn.clicked.connect(callback)
            btn_row.addWidget(btn)
            self.action_buttons.append(btn)
        btn_row.addStretch()
        close_btn = QDialogButtonBox(QDialogButtonBox.StandardButton.Close)
        apply_lucide_dialog_buttons(close_btn)
        close_btn.rejected.connect(self.reject)
        btn_row.addWidget(close_btn)
        root.addLayout(btn_row)

    def _copy_value(self, value: str) -> None:
        QApplication.clipboard().setText(value)

    def _on_meta_link_activated(self, href: str) -> None:
        parsed = parse_meta_link(href)
        if parsed is None:
            return
        kind, value = parsed
        self.meta_filter_requested.emit(kind, value)
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None, title: str, data: list[tuple[str, str]], *, previews: list[tuple[str, QPixmap]] | None = None, actions: list[tuple[str, object, bool]] | None = None, rich_values: dict[str, str] | None = None) -> None
```

Initialize the dialog.

`actions` is `(label, callback, enabled)` for extra buttons on the bottom row.
`rich_values` maps property names to HTML shown instead of plain text (meta links).

<details>
<summary>Code:</summary>

```python
def __init__(
        self,
        parent: QWidget | None,
        title: str,
        data: list[tuple[str, str]],
        *,
        previews: list[tuple[str, QPixmap]] | None = None,
        actions: list[tuple[str, object, bool]] | None = None,
        rich_values: dict[str, str] | None = None,
    ) -> None:
        super().__init__(parent)
        self.setWindowTitle(title)
        self.setModal(False)
        self.setAttribute(Qt.WidgetAttribute.WA_DeleteOnClose, on=True)
        self.resize(880 if previews else 600, 520 if previews else 400)
        self.action_buttons: list[QPushButton] = []
        self._rich_values = dict(rich_values or {})

        self.table = QTableWidget(len(data), 3)
        self.table.setHorizontalHeaderLabels(["Property", "Value", ""])
        self.table.horizontalHeader().setSectionResizeMode(0, QHeaderView.ResizeMode.ResizeToContents)
        self.table.horizontalHeader().setSectionResizeMode(1, QHeaderView.ResizeMode.Stretch)
        self.table.horizontalHeader().setSectionResizeMode(2, QHeaderView.ResizeMode.Fixed)
        self.table.setColumnWidth(2, 40)
        self.table.verticalHeader().setVisible(False)
        self.table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        self.table.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
        self.table.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
        self.table.setWordWrap(True)
        self.table.verticalHeader().setSectionResizeMode(QHeaderView.ResizeMode.ResizeToContents)

        for row, (key, value) in enumerate(data):
            key_item = QTableWidgetItem(key)
            self.table.setItem(row, 0, key_item)

            rich = self._rich_values.get(key)
            if rich:
                value_label = QLabel()
                value_label.setTextFormat(Qt.TextFormat.RichText)
                value_label.setText(rich)
                value_label.setWordWrap(True)
                value_label.setTextInteractionFlags(
                    Qt.TextInteractionFlag.TextBrowserInteraction | Qt.TextInteractionFlag.LinksAccessibleByMouse,
                )
                value_label.setOpenExternalLinks(False)
                value_label.linkActivated.connect(self._on_meta_link_activated)
                self.table.setCellWidget(row, 1, value_label)
            else:
                value_item = QTableWidgetItem(value)
                self.table.setItem(row, 1, value_item)

            copy_btn = make_lucide_push_button("", COPY_BUTTON_ICON)
            copy_btn.setToolTip("Copy value")
            copy_btn.setCursor(Qt.CursorShape.PointingHandCursor)
            copy_btn.clicked.connect(lambda _checked, v=value: self._copy_value(v))
            self.table.setCellWidget(row, 2, copy_btn)

        root = QVBoxLayout(self)
        if previews:
            content = QHBoxLayout()
            content.addWidget(_preview_list_widget(previews))
            content.addWidget(self.table, stretch=1)
            root.addLayout(content, stretch=1)
        else:
            root.addWidget(self.table, stretch=1)

        btn_row = QHBoxLayout()
        for label, callback, enabled in actions or []:
            btn = QPushButton(label)
            apply_leading_chrome_button_icon(btn)
            btn.setEnabled(enabled)
            if callable(callback):
                btn.clicked.connect(callback)
            btn_row.addWidget(btn)
            self.action_buttons.append(btn)
        btn_row.addStretch()
        close_btn = QDialogButtonBox(QDialogButtonBox.StandardButton.Close)
        apply_lucide_dialog_buttons(close_btn)
        close_btn.rejected.connect(self.reject)
        btn_row.addWidget(close_btn)
        root.addLayout(btn_row)
```

</details>

## 🏛️ Class `MainWindow`

```python
class MainWindow(QMainWindow, AppWindowMixin)
```

Browse Harrix Vector Icons with search, categories, cache, and drag-out.

<details>
<summary>Code:</summary>

```python
class MainWindow(QMainWindow, AppWindowMixin):

    about_app_name = "Vector Icons"
    about_description = "Browse and drag SVG/AI/PDF/EPS icon folders (Harrix-Vector-Icons or flat dumps)."
    settings_app_id = "icons"
    defer_initial_show = True

    def __init__(self, *, hide_on_close: bool = False) -> None:
        """Build the browser UI and load catalog from config path."""
        super().__init__()
        self.setWindowTitle("Vector Icons")
        apply_window_icon(self)
        self._init_hide_on_close(hide_on_close=hide_on_close)

        self._icon_size = load_icon_size()
        self._show_numbers = load_show_numbers()
        self._grid_sort_mode = load_grid_sort_mode()
        self._grid_sort_reverse = load_grid_sort_reverse()
        self._meta_filter: tuple[str, str] | None = None
        self._icon_details_dialog: KeyValueTableDialog | None = None
        self._clipboard_stage: TemporaryDirectory[str] | None = None
        self._paste_stage: TemporaryDirectory[str] | None = None
        self._catalog: IconCatalog | None = None
        self._repo_root: Path | None = None
        self._thumb_cache = ThumbnailCache(size=DEFAULT_THUMB_SIZE)
        self._pixmaps: dict[str, QPixmap] = {}
        self._placeholder = placeholder_pixmap(self._icon_size)
        self._thumb_thread = None
        self._thumb_worker = None
        self._current_category: str | None = None
        self._current_folder: str | None = None
        self._nav_source: Literal["folder", "category"] | None = None
        self._nav_syncing = False
        self._selected_family_id: str | None = None
        self._category_icons = load_category_icons()
        self._favorite_ids: list[str] = []
        self._default_category_family_ids: dict[str, str] = {}
        saved_view = load_variant_view_mode()
        self._variant_view_mode = saved_view if saved_view in VARIANT_VIEW_MODE_IDS else MODE_FEATURED
        self._variant_pixmaps: dict[str, QPixmap] = {}
        self._view_mode_examples: dict[str, tuple[IconFamily, Path]] = {}
        self._view_combo_signature: tuple[str, ...] = ()
        self._load_progress_toast: toast_progress_notification.ToastProgressNotification | None = None
        self._main_splitter: QSplitter | None = None
        self._left_splitter: QSplitter | None = None
        self._empty_state: QWidget | None = None
        self._empty_state_label: QLabel | None = None
        self._empty_state_primary_btn: QPushButton | None = None
        self._empty_state_secondary_btn: QPushButton | None = None
        self._empty_state_mode: str | None = None
        self._catalog_load_thread: QThread | None = None
        self._catalog_load_worker: CatalogLoadWorker | None = None
        self._catalog_load_generation = 0
        self._pending_open_remember = False
        self._pending_catalog_refresh = False
        self._pending_catalog_allow_empty = False
        self._pending_refresh_category: str | None = None
        self._pending_refresh_folder: str | None = None
        self._visible_families: list[IconFamily] = []
        self._trademark_progress_toast: toast_progress_notification.ToastProgressNotification | None = None
        self._trademark_thread: QThread | None = None
        self._trademark_worker: TrademarkUpdateWorker | None = None
        self._maintenance_progress_toast: toast_progress_notification.ToastProgressNotification | None = None
        self._maintenance_thread: QThread | None = None
        self._maintenance_worker: RepoMaintenanceWorker | None = None
        self._maintenance_kind: MaintenanceKind | None = None
        self._keywords_batch_runner: KeywordsBatchRunner | None = None
        self._bg_keywords_batch_runner: KeywordsBatchRunner | None = None
        self._bg_keywords_dirty_thumbs: set[str] = set()
        self._bg_keywords_scan_thread: QThread | None = None
        self._bg_keywords_scan_worker: StaleKeywordsScanWorker | None = None
        self._bg_keywords_scan_generation = 0
        self._bg_keywords_scan_followup = False
        self._bg_keywords_commit_thread: QThread | None = None
        self._bg_keywords_commit_worker: KeywordsCatalogCommitWorker | None = None
        self._bg_keywords_commit_done: Callable[[], None] | None = None
        self._bg_keywords_last_batch_updated = 0
        self._bg_keywords_last_batch_failed = 0
        self._bg_icon_keywords_timer = QTimer(self)
        self._bg_icon_keywords_timer.setSingleShot(True)
        self._bg_icon_keywords_timer.timeout.connect(self._on_background_icon_keywords_timer)
        self._is_closing = False
        self._thumb_refresh_done = 0
        self._thumb_refresh_total = 0
        self._thumb_dirty_families: set[str] = set()
        self._thumb_flush_timer = QTimer(self)
        self._thumb_flush_timer.setSingleShot(True)
        self._thumb_flush_timer.setInterval(THUMB_UPDATE_FLUSH_MS)
        self._thumb_flush_timer.timeout.connect(self._flush_thumb_updates)
        self._grid_entries: list[GridEntry] = []
        self._pending_grid_entries: list[GridEntry] = []
        self._loaded_rows: set[int] = set()
        self._viewport_pixmap_timer = QTimer(self)
        self._viewport_pixmap_timer.setSingleShot(True)
        self._viewport_pixmap_timer.setInterval(0)
        self._viewport_pixmap_timer.timeout.connect(self._refresh_viewport_pixmaps)
        self._visible_family_ids: set[str] = set()
        self._grid_total_entries = 0
        self._grid_total_families = 0
        self._grid_matched = 0
        self._grid_fallback = 0
        self._grid_fill_timer = QTimer(self)
        self._grid_fill_timer.setInterval(15)
        self._grid_fill_timer.timeout.connect(self._fill_next_grid_chunk)
        self._icon_size_save_timer = QTimer(self)
        self._icon_size_save_timer.setSingleShot(True)
        self._icon_size_save_timer.setInterval(300)
        self._icon_size_save_timer.timeout.connect(self._persist_icon_size)
        self._icon_size_pixmap_timer = QTimer(self)
        self._icon_size_pixmap_timer.setSingleShot(True)
        self._icon_size_pixmap_timer.setInterval(120)
        self._icon_size_pixmap_timer.timeout.connect(self._refresh_after_icon_size_change)
        self._search_filter_timer = QTimer(self)
        self._search_filter_timer.setSingleShot(True)
        self._search_filter_timer.setInterval(SEARCH_DEBOUNCE_MS)
        self._search_filter_timer.timeout.connect(self._apply_filters)

        self._build_ui()
        self._load_from_config()
        self._setup_window_size_and_position()
        QTimer.singleShot(0, self._finish_window_initialization)

    def closeEvent(self, event: QCloseEvent) -> None:  # noqa: N802
        """Stop background work and optionally hide instead of closing."""
        self._search_filter_timer.stop()
        self._icon_size_pixmap_timer.stop()
        self._persist_icon_size()
        self._persist_layout_settings()
        if self._hide_instead_of_close(event):
            return
        self._is_closing = True
        self._stop_background_icon_keywords_timer()
        self._stop_background_keywords_batch()
        self._stop_background_keywords_scan()
        self._stop_background_keywords_commit()
        self._stop_grid_fill()
        self._stop_catalog_load()
        self._stop_trademark_update()
        self._stop_maintenance()
        self._stop_keywords_batch()
        self._stop_thumb_refresh()
        self._clear_clipboard_stage()
        self._clear_paste_stage()
        super().closeEvent(event)

    def keyboard_shortcut_help_entries(self) -> list[ShortcutHelpEntry]:
        """Return Vector Icons shortcuts for Help → Keyboard shortcuts."""
        return merge_shortcut_help(
            collect_documented_shortcuts(self),
            [
                ShortcutHelpEntry("Ctrl+C", "Copy selected icon file(s) to the clipboard", "Grid"),
                ShortcutHelpEntry("Ctrl+V", "Paste SVG/AI/PDF/EPS files or SVG text into the open folder", "Grid"),
                ShortcutHelpEntry("Delete", "Delete selected icons", "Grid"),
                ShortcutHelpEntry("Ctrl+D", "Toggle favorites for selected icons", "Grid"),
                ShortcutHelpEntry("Ctrl+Shift+F", "Toggle favorites for selected icons", "Grid"),
                ShortcutHelpEntry("F1", "Show this keyboard shortcuts help", "Help"),
            ],
        )

    def nativeEvent(self, event_type, message) -> tuple[bool, int]:  # noqa: ANN001, N802
        """Drag, resize, and size the client area for the custom caption bar."""
        handled = try_handle_win11_caption_native_event(self, event_type, message)
        if handled is not None:
            return handled
        return cast("tuple[bool, int]", super().nativeEvent(event_type, message))

    def _activate_category(self, text: str) -> None:
        if self._nav_syncing:
            return
        category = None if text == ALL_CATEGORIES or not text else text
        if is_favorites_category(category):
            category = FAVORITES_CATEGORY
        changed = (
            category != self._current_category or self._current_folder is not None or self._nav_source != "category"
        )
        had_meta = self._meta_filter is not None
        self._clear_meta_filter(apply=False)
        self._nav_source = "category"
        self._current_category = category
        self._select_all_folders()
        if not changed and not had_meta:
            return
        self._apply_filters()
        self._start_thumb_refresh()

    def _activate_folder(self, prefix: str) -> None:
        if self._nav_syncing:
            return
        folder = prefix or None
        changed = folder != self._current_folder or self._current_category is not None or self._nav_source != "folder"
        had_meta = self._meta_filter is not None
        self._clear_meta_filter(apply=False)
        self._nav_source = "folder"
        self._current_folder = folder
        self._select_all_categories()
        if not changed and not had_meta:
            return
        self._apply_filters()
        self._start_thumb_refresh()

    def _add_variants_to_family(self, sources: list[Path], *, family: IconFamily) -> None:
        if self._repo_root is None:
            return
        collisions = 0
        img_dir = self._repo_root / family.folder / "img"
        for source in sources:
            dest = img_dir / variant_dest_name(source, family_id=family.id)
            if dest.is_file():
                collisions += 1
        policy = self._ask_collision_policy(collisions)
        if policy is None:
            return
        self.statusBar().showMessage(f"Adding {len(sources)} variant(s) to `{family.id}`…")
        QApplication.processEvents()
        try:
            report = add_variants_to_family(
                sources,
                repo_root=self._repo_root,
                family_id=family.id,
                note_folder=family.folder,
                collision_policy=policy,
                rebuild=False,
            )
        except (OSError, ValueError, RuntimeError) as exc:
            QMessageBox.critical(self, "Vector Icons", f"Failed to add variants:\n{exc}")
            return
        self._on_refresh_catalog()
        if self._catalog is not None:
            refreshed = next((item for item in self._catalog.icons if item.id == family.id), None)
            if refreshed is not None:
                self._on_family_selected(refreshed, persist=False)
        self._show_vector_report(report)

    def _after_favorites_changed(self) -> None:
        if self._favorite_ids:
            self._default_category_family_ids[FAVORITES_CATEGORY] = self._favorite_ids[0]
        else:
            self._default_category_family_ids.pop(FAVORITES_CATEGORY, None)
        self._sync_favorite_ids_to_lists()
        leave_favorites = is_favorites_category(self._current_category) and not self._favorite_ids
        preferred = "" if leave_favorites else self._current_category
        was_favorites = is_favorites_category(self._current_category)
        self._populate_categories(preferred_category=preferred)
        if was_favorites or is_favorites_category(self._current_category):
            self._apply_filters()

    def _after_optimize_svgs(self, paths: list[Path]) -> None:
        """Refresh hashes/thumbs for optimized files without rebuilding the whole catalog."""
        if self._catalog is None or self._repo_root is None:
            return
        affected = refresh_hashes_for_paths(self._catalog, paths)
        if not affected:
            return
        if self._catalog.kind == "note":
            try:
                write_catalog_json(self._catalog)
            except OSError as exc:
                logger.warning("Failed to write catalog.json after Optimize SVG: %s", exc)
        resolved = set()
        for path in paths:
            try:
                resolved.add(path.resolve())
            except OSError:
                continue
        featured_ids: set[str] = set()
        for family in affected:
            featured = family.featured_path(self._repo_root)
            if featured is None:
                continue
            try:
                if featured.resolve() not in resolved:
                    continue
            except OSError:
                continue
            featured_ids.add(family.id)
            self._pixmaps.pop(family.id, None)
            self._thumb_cache.forget(family.id)
        if featured_ids:
            self._start_thumb_refresh()
        selected_id = self._selected_family_id
        if selected_id is not None and any(family.id == selected_id for family in affected):
            selected = next((item for item in self._catalog.icons if item.id == selected_id), None)
            if selected is not None:
                self._on_family_selected(selected, persist=False)
        self._arm_background_icon_keywords_timer()

    def _apply_filters(self) -> None:
        self._search_filter_timer.stop()
        self._stop_grid_fill()
        if self._catalog is None or self._repo_root is None:
            self.icon_list.clear()
            self.variants_panel.clear_variants()
            self.count_label.setText("0 icons")
            self._grid_entries = []
            self._loaded_rows = set()
            self._sync_variant_view_combo()
            self._sync_empty_state()
            return
        selected_id = self._selected_family_id
        query = self.search_edit.text()
        if self._meta_filter is not None:
            kind, value = self._meta_filter
            families = filter_families_by_meta(self._catalog.icons, kind, value)
            if query.strip():
                families = [family for family in families if family.matches(query)]
        else:
            folder, category = exclusive_sidebar_filters(
                source=self._nav_source,
                folder=self._current_folder,
                category=self._current_category,
            )
            if is_favorites_category(category):
                category = None
            families = self._catalog.filter_icons(
                category=category,
                folder=folder,
                query=query,
            )
            if self._nav_source == "category" and is_favorites_category(self._current_category):
                by_id = {family.id: family for family in families}
                families = [by_id[family_id] for family_id in self._favorite_ids if family_id in by_id]
        families = sort_icon_families(families, self._grid_sort_mode, reverse=self._grid_sort_reverse)
        entries = build_grid_entries(families, repo_root=self._repo_root, mode=self._variant_view_mode)
        self._grid_entries = entries
        self._grid_total_entries = len(entries)
        self._grid_total_families = len(families)
        self._grid_matched = sum(1 for entry in entries if not entry.is_fallback)
        self._grid_fallback = self._grid_total_entries - self._grid_matched
        first_chunk = entries[:GRID_FIRST_CHUNK]
        self._pending_grid_entries = entries[GRID_FIRST_CHUNK:]
        self._loaded_rows = set()
        self.icon_list.set_view_options(
            show_numbers=self._show_numbers,
            sort_mode=self._grid_sort_mode,
            sort_reverse=self._grid_sort_reverse,
        )
        self.icon_list.set_grid_entries(
            first_chunk,
            pixmaps_by_path={},
            placeholder=self._placeholder,
        )
        self._visible_families = []
        self._visible_family_ids = set()
        self._collect_visible_families(first_chunk)
        self._update_grid_counters()
        self._sync_empty_state()
        self._selected_family_id = selected_id
        self._restore_or_clear_selection(
            [entry.family for entry in first_chunk],
            allow_defer=bool(self._pending_grid_entries),
        )
        self._refresh_viewport_pixmaps()
        if self._pending_grid_entries:
            self._grid_fill_timer.start()

    def _apply_icon_size(self, size: int) -> None:
        """Apply display size to grids without rebuilding the catalog filter."""
        self._icon_size = size
        self._placeholder = placeholder_pixmap(size)
        self.icon_list.set_display_icon_size(size)
        self.variants_panel.set_thumb_size(self._variant_thumb_size(size))
        self.size_value_label.setText(str(size))
        # Debounce pixmap reloads so dragging the slider stays smooth.
        self._icon_size_pixmap_timer.start()

    def _apply_loaded_catalog(self, catalog: IconCatalog) -> None:
        remember = self._pending_open_remember
        refresh = self._pending_catalog_refresh
        previous_category = self._pending_refresh_category
        previous_folder = self._pending_refresh_folder
        self._stop_thumb_refresh()
        self._stop_grid_fill()
        self._repo_root = catalog.repo_root
        self._catalog = catalog
        self.variants_panel.set_catalog_icons(catalog.icons)
        self._variant_pixmaps.clear()
        self._thumb_cache = ThumbnailCache(cache_dir=cache_dir_for_root(catalog.repo_root), size=DEFAULT_THUMB_SIZE)
        self._favorite_ids = load_favorites(catalog.repo_root)
        self._sync_favorite_ids_to_lists()
        self._sync_repo_root_to_lists()
        self._close_load_progress_toast()
        if len(catalog.icons) <= PRIME_PIXMAP_LIMIT:
            self._prime_pixmaps_from_cache()
        if refresh:
            if previous_folder:
                self._populate_folders(preferred_folder=previous_folder)
                self._populate_categories(preferred_category="")
            else:
                self._populate_folders(preferred_folder="")
                self._populate_categories(preferred_category=previous_category)
        else:
            self._selected_family_id = load_last_icon(catalog.repo_root)
            self._current_category = None
            self._current_folder = None
            if len(catalog.icons) > LARGE_CATALOG_LIMIT:
                folder = preferred_sidebar_folder(catalog, self._selected_family_id)
                self._current_folder = folder or None
            if remember:
                remember_recent_folder(catalog.repo_root)
            save_last_folder(catalog.repo_root)
            self.setWindowTitle(f"Vector Icons — {catalog.repo_root.name}")
            self._populate_folders()
            self._populate_categories()
            self._sync_folder_combo()
            self._rebuild_folder_menus()
            self._sync_add_vector_menu_title()
            self._restore_icon_size_for_folder(catalog.repo_root)
        self._sync_sidebar_source()
        self._sync_variant_view_combo()
        self._apply_filters()
        self._close_load_progress_toast()
        self._refresh_category_icons()
        self._start_thumb_refresh()
        if catalog.kind == "note":
            QTimer.singleShot(_BACKGROUND_ICON_KEYWORDS_START_DELAY_MS, self._run_background_icon_keywords)
        else:
            self._stop_background_icon_keywords_timer()
        if refresh:
            category_count = len(catalog.categories())
            self.statusBar().showMessage(
                f"Catalog refreshed: {len(catalog.icons)} icons, {category_count} categories",
            )
            return
        kind = "flat dump" if catalog.kind == "flat" else "note repo"
        self.statusBar().showMessage(f"Opened {kind}: {catalog.repo_root} ({len(catalog.icons)} icons)")

    def _arm_background_icon_keywords_timer(self) -> None:
        """Start or restart the debounce before another silent keywords pass."""
        if self._is_closing:
            return
        self._bg_icon_keywords_timer.start(_BACKGROUND_ICON_KEYWORDS_INTERVAL_MS)

    def _ask_collision_policy(self, collision_count: int) -> CollisionPolicy | None:
        """Ask how to handle filename collisions. Return `None` on cancel."""
        if collision_count <= 0:
            return "rename"
        box = QMessageBox(self)
        box.setWindowTitle("Vector name collisions")
        box.setIcon(QMessageBox.Icon.Question)
        box.setText(
            f"{collision_count} file(s) already exist with different content.\nHow should collisions be handled?"
        )
        rename_btn = box.addButton("Add as new variant", QMessageBox.ButtonRole.AcceptRole)
        replace_btn = box.addButton("Replace existing", QMessageBox.ButtonRole.DestructiveRole)
        skip_btn = box.addButton("Skip collisions", QMessageBox.ButtonRole.ActionRole)
        box.addButton(QMessageBox.StandardButton.Cancel)
        box.exec()
        clicked = box.clickedButton()
        if clicked is None or clicked == box.button(QMessageBox.StandardButton.Cancel):
            return None
        if clicked is replace_btn:
            return "replace"
        if clicked is skip_btn:
            return "skip"
        if clicked is rename_btn:
            return "rename"
        return None

    def _background_icon_keywords_limit(self) -> int:
        """Max stale families processed per silent background batch."""
        config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        raw = config.get("vector_icons_background_keywords_limit", _BACKGROUND_ICON_KEYWORDS_DEFAULT_LIMIT)
        try:
            return max(1, int(raw))
        except (TypeError, ValueError):
            return _BACKGROUND_ICON_KEYWORDS_DEFAULT_LIMIT

    def _build_ui(self) -> None:
        central = QWidget(self)
        self.setCentralWidget(central)
        root = QVBoxLayout(central)
        root.setContentsMargins(0, 0, 0, 0)

        toolbar_widget = QWidget()
        toolbar_widget.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        toolbar = QHBoxLayout(toolbar_widget)
        toolbar.setContentsMargins(SPACE_S, SPACE_XS, SPACE_S, SPACE_XS)
        toolbar.setSpacing(SPACE_S)
        toolbar.addWidget(QLabel("Folder"), alignment=Qt.AlignmentFlag.AlignVCenter)
        self.folder_combo = FolderLibraryCombo()
        self.folder_combo.setMinimumWidth(220)
        self.folder_combo.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        self.folder_combo.setToolTip(
            "Open icons library root. This is separate from the Folders filter in the left pane.",
        )
        self.folder_combo.currentIndexChanged.connect(self._on_folder_combo_changed)
        self.folder_combo.add_folder_requested.connect(self._on_add_folder)
        toolbar.addWidget(self.folder_combo, stretch=1)

        toolbar.addWidget(QLabel("Icon size"), alignment=Qt.AlignmentFlag.AlignVCenter)
        self.size_slider = QSlider(Qt.Orientation.Horizontal)
        self.size_slider.setRange(ICON_SIZE_MIN, ICON_SIZE_MAX)
        self.size_slider.setValue(self._icon_size)
        self.size_slider.setMaximumWidth(280)
        self.size_slider.setFixedHeight(22)
        self.size_slider.setSizePolicy(QSizePolicy.Policy.Fixed, QSizePolicy.Policy.Fixed)
        self.size_slider.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.size_slider.customContextMenuRequested.connect(self._on_size_slider_context_menu)
        self.size_slider.valueChanged.connect(self._on_icon_size_changed)
        toolbar.addWidget(self.size_slider, alignment=Qt.AlignmentFlag.AlignVCenter)
        self.size_value_label = IconSizeValueLabel(str(self._icon_size))
        self.size_value_label.setMinimumWidth(28)
        self.size_value_label.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.size_value_label.customContextMenuRequested.connect(self._on_size_value_label_context_menu)
        self.size_value_label.edit_requested.connect(self._on_size_value_edit_requested)
        toolbar.addWidget(self.size_value_label, alignment=Qt.AlignmentFlag.AlignVCenter)

        self._variant_view_label = QLabel("View")
        toolbar.addWidget(self._variant_view_label, alignment=Qt.AlignmentFlag.AlignVCenter)
        self.variant_view_combo = QComboBox()
        self.variant_view_combo.setMinimumWidth(260)
        self.variant_view_combo.setIconSize(QSize(VIEW_COMBO_ICON_SIZE, VIEW_COMBO_ICON_SIZE))
        # Items are filled once in `_sync_variant_view_combo` (avoids clear+rebuild blink).
        self.variant_view_combo.currentIndexChanged.connect(self._on_variant_view_changed)
        self._variant_view_label.setVisible(False)
        self.variant_view_combo.setVisible(False)
        toolbar.addWidget(self.variant_view_combo)

        self.search_edit = QLineEdit()
        self.search_edit.setPlaceholderText("Search icons (title, tags, id)…")
        self.search_edit.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        install_line_edit_search_chrome(self.search_edit, clear_tooltip="Clear search")
        self.search_edit.textChanged.connect(self._schedule_search_filter)
        self.search_edit.returnPressed.connect(self._apply_filters)
        # View combo is taller because of preview icons; match the rest of the row to it.
        toolbar_h = max(
            CONTROL_HEIGHT,
            self.variant_view_combo.sizeHint().height(),
            VIEW_COMBO_ICON_SIZE + 8,
        )
        toolbar.addWidget(self.search_edit, stretch=2)

        self.refresh_btn = make_lucide_push_button("Refresh catalog", "refresh-cw")
        self.refresh_btn.setText("")
        self.refresh_btn.setToolTip("Refresh catalog")
        self.refresh_btn.setAccessibleName("Refresh catalog")
        self.refresh_btn.setStyleSheet(button_idle_qss())
        self.refresh_btn.clicked.connect(self._on_refresh_catalog)
        toolbar.addWidget(self.refresh_btn)

        # Keep the slider at a compact height and vertically centered (stretching misaligns the groove).
        for widget in (
            self.folder_combo,
            self.variant_view_combo,
            self.search_edit,
            self.refresh_btn,
        ):
            widget.setFixedHeight(toolbar_h)
        self.refresh_btn.setFixedWidth(toolbar_h)
        root.addWidget(toolbar_widget, stretch=0)

        splitter = FluentSplitter(Qt.Orientation.Horizontal)
        self._main_splitter = splitter
        left_column = QWidget()
        left_column_layout = QVBoxLayout(left_column)
        left_column_layout.setContentsMargins(0, 0, 0, 0)
        left_column_layout.setSpacing(SPACE_XS)
        self._sidebar_filter_hint = QLabel("Folder and category filters are exclusive.")
        self._sidebar_filter_hint.setWordWrap(True)
        self._sidebar_filter_hint.setToolTip(
            "Choosing a folder clears the category filter, and choosing a category clears "
            "the folder filter. All means no filter from that source.",
        )
        left_column_layout.addWidget(self._sidebar_filter_hint)
        left_splitter = FluentSplitter(Qt.Orientation.Vertical)
        self._left_splitter = left_splitter
        left_splitter.setMinimumWidth(160)
        left_splitter.setMaximumWidth(260)

        self.folder_tree = QTreeWidget()
        apply_frameless_item_view(self.folder_tree)
        self.folder_tree.setHeaderHidden(True)
        self.folder_tree.setRootIsDecorated(True)
        self.folder_tree.setUniformRowHeights(True)
        self.folder_tree.setIconSize(QSize(FOLDER_TREE_ICON_SIZE, FOLDER_TREE_ICON_SIZE))
        self.folder_tree.setIndentation(12)
        self.folder_tree.setTextElideMode(Qt.TextElideMode.ElideRight)
        self.folder_tree.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.folder_tree.customContextMenuRequested.connect(self._on_folder_tree_context_menu)
        self.folder_tree.currentItemChanged.connect(self._on_folder_tree_changed)
        self.folder_tree.itemClicked.connect(self._on_folder_item_clicked)
        self.folder_tree.setToolTip("Filter icons by repository folder. Separate from the library Folder combo above.")
        left_splitter.addWidget(self._sidebar_panel("Folders", self.folder_tree))

        self.category_list = CategoryDropList()
        self.category_list.setIconSize(QSize(CATEGORY_LIST_ICON_SIZE, CATEGORY_LIST_ICON_SIZE))
        self.category_list.setTextElideMode(Qt.TextElideMode.ElideRight)
        self.category_list.setToolTip("Filter icons by category. Clears the folder filter when applied.")
        self.category_list.currentTextChanged.connect(self._on_category_changed)
        self.category_list.itemClicked.connect(self._on_category_item_clicked)
        self.category_list.families_dropped.connect(self._on_families_dropped_on_category)
        left_splitter.addWidget(self._sidebar_panel("Categories", self.category_list))

        left_splitter.setStretchFactor(0, 1)
        left_splitter.setStretchFactor(1, 1)
        left_column_layout.addWidget(left_splitter, stretch=1)
        bind_theme(left_column, self._refresh_sidebar_filter_hint)
        splitter.addWidget(left_column)

        center = QWidget()
        center_layout = QVBoxLayout(center)
        center_layout.setContentsMargins(0, 0, 0, 0)
        center_layout.setSpacing(8)
        self._meta_filter_bar = QWidget()
        self._meta_filter_bar.setObjectName("metaFilterBar")
        meta_filter_layout = QHBoxLayout(self._meta_filter_bar)
        meta_filter_layout.setContentsMargins(10, 4, 4, 4)
        meta_filter_layout.setSpacing(8)
        self._meta_filter_label = QLabel("")
        self._meta_filter_label.setWordWrap(True)
        meta_filter_layout.addWidget(self._meta_filter_label, stretch=1)
        self._meta_filter_clear_btn = make_lucide_push_button("Clear filter", "x")
        self._meta_filter_clear_btn.clicked.connect(self._on_clear_meta_filter)
        meta_filter_layout.addWidget(self._meta_filter_clear_btn)
        self._meta_filter_bar.hide()
        center_layout.addWidget(self._meta_filter_bar)
        self.count_label = QLabel("")
        self.count_label.setToolTip(
            "Tiles are the visible grid entries for the current View. "
            "Families are logical icons. Catalog total is everything in the open library.",
        )
        center_layout.addWidget(self.count_label)
        bind_theme(center, self._refresh_center_chrome)
        self.icon_list = DraggableIconList(
            icon_size=self._icon_size,
            dual_line_labels=True,
            fill_row_width=True,
        )
        bind_theme(self, self._refresh_icons_theme_chrome)
        self.icon_list.set_view_options(
            show_numbers=self._show_numbers,
            sort_mode=self._grid_sort_mode,
            sort_reverse=self._grid_sort_reverse,
        )
        self.icon_list.family_selected.connect(self._on_family_selected)
        self.icon_list.viewport_changed.connect(self._schedule_viewport_pixmaps)
        self._wire_icon_list_actions(self.icon_list, main_grid=True)
        install_url_drop_handlers(self.icon_list, self._on_icon_files_dropped, filter_path=_is_vector_drop_path)
        center_layout.addWidget(self.icon_list, stretch=1)

        self._empty_state = QWidget()
        empty_layout = QVBoxLayout(self._empty_state)
        empty_layout.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._empty_state_label = QLabel("")
        self._empty_state_label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._empty_state_label.setWordWrap(True)
        empty_layout.addWidget(self._empty_state_label)
        empty_buttons = QHBoxLayout()
        empty_buttons.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self._empty_state_primary_btn = QPushButton("Open folder…")
        self._empty_state_primary_btn.setMinimumHeight(CONTROL_HEIGHT)
        self._empty_state_primary_btn.setStyleSheet(button_idle_qss())
        self._empty_state_primary_btn.clicked.connect(self._on_empty_state_primary)
        empty_buttons.addWidget(self._empty_state_primary_btn)
        self._empty_state_secondary_btn = QPushButton("Clear")
        self._empty_state_secondary_btn.setMinimumHeight(CONTROL_HEIGHT)
        self._empty_state_secondary_btn.setStyleSheet(button_idle_qss())
        self._empty_state_secondary_btn.clicked.connect(self._on_empty_state_secondary)
        empty_buttons.addWidget(self._empty_state_secondary_btn)
        empty_layout.addLayout(empty_buttons)
        self._empty_state.hide()
        center_layout.addWidget(self._empty_state, stretch=1)
        splitter.addWidget(center)

        self.variants_panel = VariantsPanel(thumb_size=self._variant_thumb_size(self._icon_size))
        self.variants_panel.setMinimumWidth(220)
        self.variants_panel.meta_filter_requested.connect(self._on_meta_filter_requested)
        self._wire_icon_list_actions(self.variants_panel.list)
        install_url_drop_handlers(
            self.variants_panel.list,
            self._on_variant_files_dropped,
            filter_path=_is_vector_drop_path,
        )
        install_url_drop_handlers(
            self.variants_panel,
            self._on_variant_files_dropped,
            filter_path=_is_vector_drop_path,
        )
        splitter.addWidget(self.variants_panel)

        splitter.setStretchFactor(0, 0)
        splitter.setStretchFactor(1, 1)
        splitter.setStretchFactor(2, 0)
        left_splitter.setSizes(load_left_splitter_sizes())
        splitter.setSizes(load_splitter_sizes())
        root.addWidget(splitter, stretch=1)

        status = QStatusBar()
        self.setStatusBar(status)
        status.showMessage("Ready")
        self._thumb_status_label = QLabel("Thumbnails")
        self._thumb_status_label.hide()
        self._thumb_status_bar = QProgressBar()
        self._thumb_status_bar.setMaximumWidth(160)
        self._thumb_status_bar.setMaximumHeight(14)
        self._thumb_status_bar.setTextVisible(True)
        self._thumb_status_bar.setFormat("%v / %m")
        self._thumb_status_bar.hide()
        status.addPermanentWidget(self._thumb_status_label)
        status.addPermanentWidget(self._thumb_status_bar)

        file_menu = self.menuBar().addMenu("&File")
        self.menuFile = file_menu
        open_folder_action = file_menu.addAction("📂 Open folder…")
        open_folder_action.triggered.connect(self._on_open_folder)
        reveal_current_action = file_menu.addAction("📂 Reveal current folder in File Explorer")
        reveal_current_action.triggered.connect(self._on_reveal_current_folder)
        copy_current_path_action = file_menu.addAction("📋 Copy path to current folder")
        copy_current_path_action.triggered.connect(self._on_copy_current_folder_path)
        pin_action = file_menu.addAction("📌 Pin current folder")
        pin_action.triggered.connect(self._on_pin_current_folder)
        self._pinned_menu = file_menu.addMenu("📌 Pinned folders")
        self._recent_menu = file_menu.addMenu("🕒 Recent folders")
        file_menu.addSeparator()
        self._add_vector_action = file_menu.addAction("📥 Add Vector Image…")
        self._add_vector_action.triggered.connect(self._on_add_vector_images)
        self._add_variants_action = file_menu.addAction("📥 Add icon variants…")
        self._add_variants_action.triggered.connect(self._on_add_icon_variants)
        paste_action = file_menu.addAction("Paste vectors from clipboard")
        set_action_text_with_lucide_icon(paste_action, "Paste vectors from clipboard", "clipboard-paste")
        paste_action.setShortcut(QKeySequence.StandardKey.Paste)
        paste_action.triggered.connect(self._on_paste_vectors)
        refresh_action = file_menu.addAction("Refresh catalog")
        set_action_text_with_lucide_icon(refresh_action, "Refresh catalog", "refresh-cw")
        refresh_action.setShortcut(QKeySequence.StandardKey.Refresh)
        refresh_action.triggered.connect(self._on_refresh_catalog)
        file_menu.addSeparator()
        self._check_images_action = file_menu.addAction("🚧 Check images")
        self._check_images_action.triggered.connect(self._on_check_images)
        self._beautify_optimize_action = file_menu.addAction("💎 Beautify and optimize icons")
        self._beautify_optimize_action.triggered.connect(self._on_beautify_and_optimize)
        file_menu.addSeparator()
        open_cache_action = file_menu.addAction("📂 Open thumbs cache")
        open_cache_action.triggered.connect(self._on_open_thumbs_cache)
        cache_stats_action = file_menu.addAction("📊 Cache statistics")
        cache_stats_action.triggered.connect(self._on_cache_statistics)
        file_menu.addSeparator()
        self.actionExit = file_menu.addAction("E&xit")
        self.menuHelp = self.menuBar().addMenu("&Help")
        self.actionAbout = self.menuHelp.addAction("&About")
        apply_leading_chrome_icons(file_menu)
        apply_leading_chrome_icons(self.menuHelp)
        self._style_window_menu_bar()
        self._connect_exit_about_actions()
        self._apply_exit_about_menu_emojis()
        self._rebuild_folder_menus()
        self._sync_folder_combo()
        self._sync_add_vector_menu_title()
        self._install_window_shortcuts()
        self._apply_fluent_window_chrome()
        install_win11_caption(self)
        self._finish_fluent_window_chrome()

    @staticmethod
    def _cache_pixmap(cache: dict[str, QPixmap], key: str, pixmap: QPixmap) -> None:
        """Store a pixmap, dropping the oldest entries so caches stay bounded."""
        cache[key] = pixmap
        overflow = len(cache) - PIXMAP_CACHE_MAX
        if overflow <= 0:
            return
        for stale_key in list(cache)[:overflow]:
            cache.pop(stale_key, None)

    def _category_family_id(self, category: str) -> str | None:
        if self._catalog is None:
            return None
        assigned = self._category_icons.get(category)
        if assigned:
            for family in self._catalog.icons:
                if family.id != assigned:
                    continue
                if is_favorites_category(category) or category in family.categories:
                    return assigned
        return self._default_category_family_ids.get(category)

    def _category_pixmap_icon(self, category: str) -> QIcon:
        family_id = self._category_family_id(category)
        if family_id is None:
            return QIcon()
        pixmap = self._pixmaps.get(family_id)
        if pixmap is None or pixmap.isNull():
            return QIcon(self._placeholder)
        return QIcon(
            pixmap.scaled(
                CATEGORY_LIST_ICON_SIZE,
                CATEGORY_LIST_ICON_SIZE,
                Qt.AspectRatioMode.KeepAspectRatio,
                Qt.TransformationMode.SmoothTransformation,
            ),
        )

    def _clear_background_icon_keywords_status(self) -> None:
        message = self.statusBar().currentMessage()
        if message.startswith(_BACKGROUND_ICON_KEYWORDS_STATUS):
            self.statusBar().clearMessage()

    def _clear_clipboard_stage(self) -> None:
        """Drop the temporary directory used for renamed clipboard file copies."""
        stage = self._clipboard_stage
        self._clipboard_stage = None
        if stage is None:
            return
        try:
            stage.cleanup()
        except OSError:
            logger.debug("Could not clean clipboard stage directory", exc_info=True)

    def _clear_meta_filter(self, *, apply: bool = True) -> None:
        if self._meta_filter is None:
            self._sync_meta_filter_bar()
            return
        self._meta_filter = None
        self._sync_meta_filter_bar()
        if apply:
            self._apply_filters()
            self._start_thumb_refresh()

    def _clear_paste_stage(self) -> None:
        """Drop temp files created while pasting SVG text from the clipboard."""
        stage = self._paste_stage
        self._paste_stage = None
        if stage is None:
            return
        try:
            stage.cleanup()
        except OSError:
            logger.debug("Could not clean paste stage directory", exc_info=True)

    def _clipboard_vector_sources(self) -> list[Path]:
        """Return vector paths from clipboard file URLs or SVG text."""
        clipboard = QApplication.clipboard()
        if clipboard is None:
            return []
        mime = clipboard.mimeData()
        if mime is None:
            return []
        paths: list[str] = []
        if mime.hasUrls():
            paths.extend(url.toLocalFile() for url in mime.urls() if url.isLocalFile())
        if paths:
            return collect_vector_sources(paths)
        text = mime.text().strip() if mime.hasText() else ""
        if not text:
            return []
        lowered = text.lstrip().casefold()
        if not lowered.startswith(("<svg", "<?xml")):
            return []
        self._clear_paste_stage()
        self._paste_stage = TemporaryDirectory(prefix="hsk-icons-paste-")
        target = Path(self._paste_stage.name) / "pasted-icon.svg"
        try:
            target.write_text(text, encoding="utf-8")
        except OSError:
            self._clear_paste_stage()
            return []
        return [target]

    def _close_load_progress_toast(self) -> None:
        toast = self._load_progress_toast
        self._load_progress_toast = None
        if toast is not None:
            toast.mark_completed()
            toast.close()

    def _close_maintenance_progress_toast(self) -> None:
        toast = self._maintenance_progress_toast
        self._maintenance_progress_toast = None
        if toast is not None:
            toast.close()

    def _close_trademark_progress_toast(self) -> None:
        toast = self._trademark_progress_toast
        self._trademark_progress_toast = None
        if toast is not None:
            toast.close()

    def _collect_visible_families(self, entries: list[GridEntry]) -> None:
        """Track unique families of already rendered tiles for thumbnail refresh."""
        for entry in entries:
            if entry.family.id in self._visible_family_ids:
                continue
            self._visible_family_ids.add(entry.family.id)
            self._visible_families.append(entry.family)

    def _commit_background_icon_keywords(
        self,
        family: IconFamily,
        tags: list[str],
        done: Callable[[], None] | None = None,
    ) -> None:
        """Write AI tags on the UI thread; hash refresh + `catalog.json` on a worker."""

        def finish_item() -> None:
            if done is not None:
                done()

        if self._is_closing or self._repo_root is None or self._catalog is None:
            finish_item()
            return
        live = next((item for item in self._catalog.icons if item.id == family.id), None)
        if live is None:
            finish_item()
            return
        note_path = live.note_path(self._repo_root)
        if note_path is None:
            finish_item()
            return
        try:
            update_keywords_files(
                md_path=note_path,
                catalog_path=self._repo_root / "catalog.json",
                family_id=live.id,
                tags=tags,
            )
        except (OSError, ValueError, TypeError, json.JSONDecodeError):
            logger.exception("Silent keywords save failed for %s", live.id)
            finish_item()
            return

        live.tags = tags
        live.refresh_search_blob()
        hash_paths = self._family_paths_for_hash_refresh(live)
        self._start_background_keywords_commit(live, hash_paths, on_done=finish_item)

    def _copy_icon_files(self, entries: list[tuple[str, str]]) -> None:
        """Put existing icon files on the clipboard as file URLs.

        When the tile shows a display name other than `featured-image.*`, the file is
        staged under that name so paste uses e.g. `fiction_robot__marvin-s-head_01.svg`.

        """
        urls: list[QUrl] = []
        names: list[str] = []
        stage_dir: Path | None = None
        for raw_path, display_name in entries:
            path = Path(raw_path)
            if not path.is_file():
                continue
            preferred = Path(display_name.strip() or path.name).name
            clipboard_path = path.resolve()
            if preferred and preferred != path.name and path.name.casefold().startswith("featured-image."):
                if stage_dir is None:
                    self._clear_clipboard_stage()
                    self._clipboard_stage = TemporaryDirectory(prefix="hsk-icons-clip-")
                    stage_dir = Path(self._clipboard_stage.name)
                try:
                    clipboard_path = stage_clipboard_icon_file(path, preferred, stage_dir)
                except OSError as exc:
                    QMessageBox.warning(self, "Vector Icons", f"Failed to prepare `{preferred}`:\n{exc}")
                    return
            urls.append(QUrl.fromLocalFile(str(clipboard_path)))
            names.append(clipboard_path.name)
        if not urls:
            missing = Path(entries[0][0]) if entries else Path()
            QMessageBox.warning(self, "Vector Icons", f"File not found:\n{missing}")
            return
        mime = QMimeData()
        mime.setUrls(urls)
        clipboard = QApplication.clipboard()
        if clipboard is None:
            QMessageBox.warning(self, "Vector Icons", "Clipboard is not available.")
            return
        clipboard.setMimeData(mime)
        if stage_dir is None:
            self._clear_clipboard_stage()
        if len(names) == 1:
            self.statusBar().showMessage(f"Copied file `{names[0]}`")
            return
        self.statusBar().showMessage(f"Copied {len(names)} files")

    def _entry_pixmap(self, entry: GridEntry) -> QPixmap | None:
        """Return the thumbnail for one tile, from memory, disk cache, or a fresh render."""
        key = str(entry.svg_path)
        display_size = max(1, self.icon_list.iconSize().width() or self._icon_size)
        featured = entry.family.featured_path(self._repo_root) if self._repo_root is not None else None
        is_featured_tile = self._variant_view_mode == MODE_FEATURED or (
            featured is not None and entry.svg_path.resolve() == featured.resolve()
        )
        if is_featured_tile:
            cached = self._pixmaps.get(entry.family.id)
            if cached is None:
                cached = self._thumb_cache.load_pixmap(entry.family.id)
                if cached is not None:
                    self._cache_pixmap(self._pixmaps, entry.family.id, cached)
            # Prefer disk/cache thumbs when they are close enough to the display size.
            if cached is not None and not cached.isNull() and cached.width() >= int(display_size * 0.85):
                return cached
        # No disk thumbnail yet (or cache is too small): render at the on-screen size.
        session = self._variant_pixmaps.get(key)
        if session is not None and not session.isNull() and session.width() >= int(display_size * 0.85):
            return session
        image = render_icon_to_image(entry.svg_path, display_size)
        if image is None:
            return None
        pixmap = QPixmap.fromImage(image)
        self._cache_pixmap(self._variant_pixmaps, key, pixmap)
        return pixmap

    def _evict_offscreen_rows(self, first: int, last: int) -> None:
        if len(self._loaded_rows) <= LOADED_ROWS_MAX:
            return
        span = max(1, last - first + 1)
        low = first - 2 * span
        high = last + 2 * span
        stale = [row for row in self._loaded_rows if row < low or row > high]
        if not stale:
            return
        self.icon_list.reset_row_pixmaps(stale, placeholder=self._placeholder)
        self._loaded_rows.difference_update(stale)

    def _family_paths_for_hash_refresh(self, family: IconFamily) -> list[Path]:
        if self._repo_root is None:
            return []
        paths: list[Path] = []
        featured = family.featured_path(self._repo_root)
        if featured is not None:
            paths.append(featured)
        for variant in family.variants:
            path = variant.absolute_path(self._repo_root, family.folder)
            if path.is_file():
                paths.append(path)
        return paths

    def _fill_next_grid_chunk(self) -> None:
        """Append more tiles, but give the event loop a turn once the time budget is spent."""
        deadline = time.monotonic() + GRID_FILL_BUDGET_S
        while self._pending_grid_entries and time.monotonic() < deadline:
            chunk = self._pending_grid_entries[:GRID_CHUNK_SIZE]
            del self._pending_grid_entries[:GRID_CHUNK_SIZE]
            start_number = self.icon_list.count() + 1
            self.icon_list.append_grid_entries(
                chunk,
                pixmaps_by_path={},
                placeholder=self._placeholder,
                start_number=start_number,
            )
            self._collect_visible_families(chunk)
        self._update_grid_counters()
        if not self._pending_grid_entries:
            self._finish_grid_fill()

    def _finish_grid_fill(self) -> None:
        self._grid_fill_timer.stop()
        self._pending_grid_entries = []
        self._update_grid_counters()
        if self._selected_family_id is not None and self.icon_list.currentItem() is None:
            self._restore_or_clear_selection(self._visible_families)
        self._refresh_viewport_pixmaps()
        self._start_thumb_refresh()

    def _finish_window_initialization(self) -> None:
        """Show and place the window after construction (same path as other apps)."""
        if self._is_closing:
            return
        self._prepare_layout_before_first_show()
        if self._is_closing:
            return
        self._show_placed_window()
        self.raise_()
        self.activateWindow()

    def _flush_thumb_updates(self) -> None:
        """Apply thumbnails finished since the last flush with a single repaint."""
        families = self._thumb_dirty_families
        self._thumb_dirty_families = set()
        self._update_thumb_status_progress(self._thumb_refresh_done, self._thumb_refresh_total)
        if not families:
            return
        for family_id in families:
            self._pixmaps.pop(family_id, None)
        self._refresh_viewport_pixmaps(force_families=families)
        category_ids = set(self._category_icons.values()) | set(self._default_category_family_ids.values())
        if category_ids & families:
            self._refresh_category_icons()
        example_ids = {family.id for family, _path in self._view_mode_examples.values()}
        if example_ids & families:
            self._refresh_variant_view_icons()

    def _focus_search(self) -> None:
        """Move keyboard focus to the toolbar search field."""
        if hasattr(self, "search_edit"):
            self.search_edit.setFocus(Qt.FocusReason.ShortcutFocusReason)
            self.search_edit.selectAll()

    def _folder_combo_current_key(self) -> str:
        """Return the resolved path key for the open (or last) folder."""
        candidate = self._repo_root
        if candidate is None:
            candidate = load_last_folder()
        if candidate is None:
            return ""
        try:
            return str(candidate.resolve())
        except OSError:
            return str(candidate)

    def _folder_combo_entries(self) -> list[tuple[str, str, str]]:
        """Return `(label, path_str, resolve_key)` rows for the Folder combo.

        Pinned libraries first, then recent folders from Add folder / Open folder
        (newest first). The open library is always included even if it fell out of
        both lists.

        """
        seen: set[str] = set()
        entries: list[tuple[str, str, str]] = []

        def append_path(path: Path) -> None:
            if not path.is_dir():
                return
            try:
                key = str(path.resolve())
            except OSError:
                key = str(path)
            if key in seen:
                return
            seen.add(key)
            entries.append((self._folder_display_name(path), str(path), key))

        for path in load_pinned_folders():
            append_path(path)
        for path in load_recent_folders():
            append_path(path)
        current_key = self._folder_combo_current_key()
        if self._repo_root is not None and current_key not in seen:
            append_path(self._repo_root)
        elif self._repo_root is None and current_key and current_key not in seen:
            last = load_last_folder()
            if last is not None:
                append_path(last)
        return entries

    def _folder_combo_matches(self, desired: list[tuple[str, str, str]], selected: int) -> bool:
        """Return whether the combo already shows `desired` with `selected` index."""
        combo = self.folder_combo
        if combo.count() != len(desired):
            return False
        if selected >= 0 and combo.currentIndex() != selected:
            return False
        for index, (label, raw, _key) in enumerate(desired):
            if combo.itemText(index) != label:
                return False
            if str(combo.itemData(index) or "") != raw:
                return False
        return True

    @staticmethod
    def _folder_display_name(path: Path) -> str:
        r"""Short label for folder combo/menus; `src` shows parent\src."""
        try:
            resolved = path.resolve()
        except OSError:
            resolved = path
        name = resolved.name
        parent_name = resolved.parent.name
        if name.casefold() == "src" and parent_name:
            return str(Path(parent_name) / name)
        return name

    def _folder_label(self, path: Path) -> str:
        try:
            resolved = path.resolve()
        except OSError:
            resolved = path
        return f"{self._folder_display_name(resolved)} — {resolved}"

    @staticmethod
    def _format_byte_size(total_bytes: int) -> str:
        kib = 1024
        mib = kib * kib
        if total_bytes >= mib:
            return f"{total_bytes / mib:.2f} MB"
        if total_bytes >= kib:
            return f"{total_bytes / kib:.1f} KB"
        return f"{total_bytes} B"

    def _hide_thumb_status_progress(self) -> None:
        self._thumb_status_label.hide()
        self._thumb_status_bar.hide()
        self._thumb_status_bar.reset()

    def _icon_detail_previews(self, family: IconFamily, svg_path: str) -> list[tuple[str, QPixmap]]:
        """Build left-side thumbnails for the Icon details dialog."""
        previews: list[tuple[str, QPixmap]] = []
        for label, path in collect_icon_detail_preview_paths(family, self._repo_root, svg_path):
            pixmap = self._preview_pixmap_for_path(family, path)
            if pixmap is None or pixmap.isNull():
                pixmap = placeholder_pixmap(_DETAILS_PREVIEW_SIZE)
            previews.append((label, pixmap))
        return previews

    def _import_vector_sources(self, sources: list[Path]) -> None:
        """Import vector files into the open flat folder or note repository."""
        if self._repo_root is None:
            return
        if self._is_note_repo_open():
            self._import_vector_sources_as_notes(sources)
            return
        collisions = sum(1 for source in sources if (self._repo_root / source.name).is_file())
        policy = self._ask_collision_policy(collisions)
        if policy is None:
            return
        self.statusBar().showMessage(f"Copying {len(sources)} vector file(s)…")
        QApplication.processEvents()
        try:
            report = copy_vectors_to_flat_folder(
                sources,
                dest_dir=self._repo_root,
                collision_policy=policy,
            )
        except (OSError, ValueError, RuntimeError) as exc:
            QMessageBox.critical(self, "Vector Icons", f"Failed to copy files:\n{exc}")
            return
        self._on_refresh_catalog()
        self._show_vector_report(report)

    def _import_vector_sources_as_notes(self, sources: list[Path]) -> None:
        if self._repo_root is None:
            return
        defaults = scan_repo_meta_defaults(self._repo_root)
        config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        messages: list[str] = []
        created_any = False
        for source in sources:
            dialog = AddVectorImageDialog(self, source_path=source, defaults=defaults, app_config=config)
            if dialog.exec() != QDialog.DialogCode.Accepted:
                messages.append(f"Skipped `{source.name}` (cancelled)")
                continue
            meta = dialog.get_meta()
            if not meta.family_id:
                messages.append(f"Skipped `{source.name}` (empty filename)")
                continue
            existing = note_exists_for_family(self._repo_root, family_id=meta.family_id, category=meta.category)
            if existing is not None:
                answer = QMessageBox.question(
                    self,
                    "Vector Icons",
                    f"Note `{meta.family_id}` already exists.\nAdd `{source.name}` as a variant instead?",
                    QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
                    QMessageBox.StandardButton.Yes,
                )
                if answer != QMessageBox.StandardButton.Yes:
                    messages.append(f"Skipped `{source.name}` (note exists)")
                    continue
                family = IconFamily(
                    id=meta.family_id,
                    title=meta.title,
                    categories=[meta.category] if meta.category else [],
                    tags=meta.tags,
                    folder=str(existing.relative_to(self._repo_root)).replace("\\", "/"),
                    featured="",
                    featured_hash="",
                )
                self._add_variants_to_family([source], family=family)
                created_any = True
                continue
            try:
                report = create_note_from_meta(
                    source,
                    repo_root=self._repo_root,
                    meta=meta,
                    collision_policy="rename",
                    rebuild=False,
                )
            except (OSError, ValueError, RuntimeError) as exc:
                messages.append(f"Error for `{source.name}`: {exc}")
                continue
            created_any = True
            messages.extend(item.message for item in report.results)
        if created_any:
            self._on_refresh_catalog()
        if messages:
            preview = "\n".join(messages[:ADD_SVGS_RESULT_PREVIEW_LIMIT])
            if len(messages) > ADD_SVGS_RESULT_PREVIEW_LIMIT:
                preview += f"\n… and {len(messages) - ADD_SVGS_RESULT_PREVIEW_LIMIT} more"
            QMessageBox.information(self, "Vector Icons", preview)
            self.statusBar().showMessage(messages[0])

    def _install_window_shortcuts(self) -> None:
        """Bind window-level shortcuts that should work outside the grid focus."""
        install_documented_shortcut(
            self,
            QKeySequence.StandardKey.Find,
            self._focus_search,
            description="Focus the search field",
            category="Navigation",
        )
        install_documented_shortcut(
            self,
            QKeySequence.StandardKey.Refresh,
            self._on_refresh_catalog,
            description="Refresh the icon catalog",
            category="Catalog",
        )
        install_documented_shortcut(
            self,
            QKeySequence(Qt.Key.Key_Escape),
            self._on_escape_pressed,
            description="Clear search (when focused) or clear the meta filter",
            category="Navigation",
        )
        install_documented_shortcut(
            self,
            QKeySequence.StandardKey.Paste,
            self._on_paste_vectors,
            description="Paste SVG/AI/PDF/EPS files or SVG text into the open folder",
            category="Import",
        )

    def _is_note_repo_open(self) -> bool:
        if self._repo_root is None:
            return False
        if self._catalog is not None and self._catalog.kind == "flat":
            return False
        return is_note_icons_repo(self._repo_root)

    def _launch_illustrator(self, file_path: Path) -> None:
        """Open `file_path` in Adobe Illustrator from `path_vector_icons_source_app`."""
        config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        raw_app = str(config.get("path_vector_icons_source_app") or "").strip()
        if not raw_app or raw_app.startswith("<"):
            QMessageBox.warning(
                self,
                "Vector Icons",
                "Set `path_vector_icons_source_app` in config.json to the Adobe Illustrator executable.",
            )
            return
        app_path = Path(raw_app)
        if not app_path.is_file():
            QMessageBox.warning(self, "Vector Icons", f"Adobe Illustrator not found:\n{app_path}")
            return
        try:
            subprocess.Popen([str(app_path), str(file_path)], shell=False)
        except OSError as exc:
            QMessageBox.critical(self, "Vector Icons", f"Failed to open in Adobe Illustrator:\n{exc}")
            return
        self.statusBar().showMessage(f"Opened `{file_path.name}` in Adobe Illustrator")

    def _load_from_config(self) -> None:
        config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        candidates: list[Path] = []
        last_folder = load_last_folder()
        if last_folder is not None and last_folder.is_dir():
            candidates.append(last_folder)
        raw = str(config.get("path_vector_icons") or "").strip()
        if raw and not raw.startswith("<"):
            default_path = Path(raw)
            if default_path.is_dir():
                candidates.append(default_path)
        for pinned in load_pinned_folders():
            if pinned not in candidates:
                candidates.append(pinned)
        for recent in load_recent_folders():
            if recent not in candidates:
                candidates.append(recent)
        for path in candidates:
            if path.is_dir():
                self._open_folder(path, remember=False)
                return
        QMessageBox.warning(
            self,
            "Vector Icons",
            "Set `path_vector_icons` or `path_vector_icons_pinned` in config.json,\nor use File → Open folder…",
        )
        self.statusBar().showMessage("No icon folder configured")
        self._sync_folder_combo()
        self._rebuild_folder_menus()
        self._sync_empty_state()

    def _on_add_folder(self) -> None:
        """Pick a library folder, pin it, and open it (same list as Pinned folders)."""
        start = str(self._repo_root) if self._repo_root is not None else ""
        chosen = QFileDialog.getExistingDirectory(self, "Add icons folder", start)
        if not chosen:
            return
        path = Path(chosen)
        pin_folder(path)
        self._sync_folder_combo()
        self._rebuild_folder_menus()
        self._open_folder(path)
        self.statusBar().showMessage(f"Pinned `{path}`")

    def _on_add_icon_variants(self) -> None:
        """Pick vector files and add them as variants of an existing note."""
        if self._repo_root is None or self._catalog is None:
            QMessageBox.warning(self, "Vector Icons", "No icons folder is open.")
            return
        if self._catalog.kind != "note" or not is_note_icons_repo(self._repo_root):
            QMessageBox.warning(
                self, "Vector Icons", "Add icon variants works only with a note-folder icons repository."
            )
            return
        start = str(self._repo_root.parent if self._repo_root.parent.is_dir() else self._repo_root)
        chosen, _filter = QFileDialog.getOpenFileNames(
            self,
            "Select variant files",
            start,
            _VECTOR_FILE_FILTER,
        )
        if not chosen:
            return
        sources = collect_vector_sources(chosen)
        if not sources:
            QMessageBox.information(self, "Vector Icons", "No SVG/AI/PDF/EPS files selected.")
            return
        family = self.variants_panel.current_family
        if family is None and self._selected_family_id is not None:
            family = next((item for item in self._catalog.icons if item.id == self._selected_family_id), None)
        if family is None:
            dialog = ChooseIconFamilyDialog(self, catalog=self._catalog)
            if dialog.exec() != QDialog.DialogCode.Accepted:
                return
            family = dialog.selected_family()
        if family is None:
            return
        self._add_variants_to_family(sources, family=family)

    def _on_add_vector_images(self) -> None:
        """Add vector files via file picker into the open folder."""
        if self._repo_root is None:
            QMessageBox.warning(self, "Vector Icons", "No icons folder is open.")
            return
        start = str(self._repo_root.parent if self._repo_root.parent.is_dir() else self._repo_root)
        title = "Select vector image" if self._is_note_repo_open() else "Select vector images"
        chosen, _filter = QFileDialog.getOpenFileNames(self, title, start, _VECTOR_FILE_FILTER)
        if not chosen:
            return
        sources = collect_vector_sources(chosen)
        if not sources:
            QMessageBox.information(self, "Vector Icons", "No SVG/AI/PDF/EPS files selected.")
            return
        self._import_vector_sources(sources)

    def _on_background_icon_keywords_failed(self) -> None:
        """Stop the silent keywords loop without dialogs."""
        self._clear_background_icon_keywords_status()
        self._stop_background_keywords_batch()
        self._stop_background_icon_keywords_timer()
        logger.info("Background icon keywords update stopped")

    def _on_background_icon_keywords_timer(self) -> None:
        self._run_background_icon_keywords()

    def _on_background_keywords_batch_finished(self, updated: int, failed: int, *, cancelled: bool) -> None:
        """Clear status after a silent batch and schedule another pass when needed."""
        self._bg_keywords_batch_runner = None
        self._clear_background_icon_keywords_status()
        dirty = self._bg_keywords_dirty_thumbs
        self._bg_keywords_dirty_thumbs = set()
        if dirty and not self._is_closing:
            self._start_thumb_refresh()
        if self._is_closing or cancelled:
            self._stop_background_icon_keywords_timer()
            if cancelled:
                logger.info("Background icon keywords cancelled (updated=%s, failed=%s)", updated, failed)
            return
        if self._catalog is None or self._catalog.kind != "note":
            self._stop_background_icon_keywords_timer()
            return
        self._bg_keywords_last_batch_updated = updated
        self._bg_keywords_last_batch_failed = failed
        QTimer.singleShot(
            _BACKGROUND_ICON_KEYWORDS_FOLLOWUP_MS,
            lambda: self._run_background_icon_keywords(followup=True),
        )

    def _on_background_keywords_commit_failed(self, family_id: str, message: str) -> None:
        logger.warning("Background keywords catalog commit failed for %s: %s", family_id, message)
        done = self._bg_keywords_commit_done
        self._bg_keywords_commit_done = None
        if done is not None:
            done()

    def _on_background_keywords_commit_finished(self) -> None:
        self._bg_keywords_commit_thread = None
        self._bg_keywords_commit_worker = None

    def _on_background_keywords_commit_succeeded(self, family_id: str) -> None:
        if self._catalog is not None:
            live = next((item for item in self._catalog.icons if item.id == family_id), None)
            if live is not None and not self._is_closing:
                self._pixmaps.pop(live.id, None)
                self._thumb_cache.forget(live.id)
                self._bg_keywords_dirty_thumbs.add(live.id)
                if self._selected_family_id == live.id:
                    self._on_family_selected(live, persist=False)
        done = self._bg_keywords_commit_done
        self._bg_keywords_commit_done = None
        if done is not None:
            done()

    def _on_background_keywords_scan_cancelled(self, generation: int) -> None:
        if generation != self._bg_keywords_scan_generation:
            return
        self._bg_keywords_scan_followup = False

    def _on_background_keywords_scan_failed(self, message: str, generation: int) -> None:
        if generation != self._bg_keywords_scan_generation:
            return
        logger.warning("Background keywords stale scan failed: %s", message)
        if self._bg_keywords_scan_followup:
            self._stop_background_icon_keywords_timer()
            self._bg_keywords_scan_followup = False
            return
        self._on_background_icon_keywords_failed()

    def _on_background_keywords_scan_finished(self) -> None:
        self._bg_keywords_scan_thread = None
        self._bg_keywords_scan_worker = None

    def _on_background_keywords_scan_succeeded(self, stale: object, generation: int) -> None:
        if generation != self._bg_keywords_scan_generation or self._is_closing:
            return
        followup = self._bg_keywords_scan_followup
        self._bg_keywords_scan_followup = False
        families = stale if isinstance(stale, list) else []
        if followup:
            if families:
                QTimer.singleShot(0, self._run_background_icon_keywords)
                return
            self._stop_background_icon_keywords_timer()
            updated = self._bg_keywords_last_batch_updated
            failed = self._bg_keywords_last_batch_failed
            if updated or failed:
                self.statusBar().showMessage(
                    f"Background keywords done. Updated {updated}, failed {failed}.",
                    4000,
                )
            return
        if not families:
            self._clear_background_icon_keywords_status()
            self._stop_background_icon_keywords_timer()
            return
        self._start_background_keywords_batch(families)

    def _on_batch_favorites(self, payload: object) -> None:
        if self._repo_root is None or not isinstance(payload, tuple) or len(payload) != _KEYWORD_TARGET_PAIR_LEN:
            return
        targets, add = payload
        if not isinstance(targets, list):
            return
        should_add = bool(add)
        family_ids: list[str] = []
        for item in targets:
            if not isinstance(item, tuple) or len(item) != _KEYWORD_TARGET_PAIR_LEN:
                continue
            family = item[0]
            if isinstance(family, IconFamily):
                family_ids.append(family.id)
        if not family_ids:
            return
        if should_add:
            self._favorite_ids = add_favorites(self._repo_root, family_ids)
            self.statusBar().showMessage(f"Added {len(family_ids)} icon(s) to favorites")
        else:
            self._favorite_ids = remove_favorites(self._repo_root, family_ids)
            self.statusBar().showMessage(f"Removed {len(family_ids)} icon(s) from favorites")
        self._after_favorites_changed()

    def _on_batch_keywords_ai(self, targets: object) -> None:
        if not isinstance(targets, list) or self._repo_root is None:
            return
        if self._keywords_batch_runner is not None and self._keywords_batch_runner.is_running:
            QMessageBox.information(self, "Vector Icons", "Keyword AI batch is already running.")
            return

        jobs: list[tuple[IconFamily, Path]] = []
        for item in targets:
            if not isinstance(item, tuple) or len(item) != _KEYWORD_TARGET_PAIR_LEN:
                continue
            family, svg_path = item
            if not isinstance(family, IconFamily):
                continue
            icon_path = Path(svg_path) if isinstance(svg_path, str) and svg_path else None
            if icon_path is None or not icon_path.is_file():
                icon_path = family.featured_path(self._repo_root)
            if icon_path is None or not icon_path.is_file():
                continue
            if family.note_path(self._repo_root) is None:
                continue
            jobs.append((family, icon_path))

        if len(jobs) < _MIN_BATCH_KEYWORD_ICONS:
            QMessageBox.warning(self, "Vector Icons", "Need at least two icons with notes and preview files.")
            return

        answer = QMessageBox.question(
            self,
            "Vector Icons",
            f"Process keywords with AI for {len(jobs)} selected icons?",
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.Yes,
        )
        if answer != QMessageBox.StandardButton.Yes:
            return

        config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        self._keywords_batch_runner = KeywordsBatchRunner(
            self,
            app_config=config,
            jobs=jobs,
            on_item_success=self._on_batch_keywords_item,
            on_finished=self._on_batch_keywords_finished,
        )
        self._keywords_batch_runner.start()

    def _on_batch_keywords_finished(self, updated: int, failed: int, *, cancelled: bool) -> None:
        self._keywords_batch_runner = None
        self._apply_filters()
        if cancelled:
            message = f"Keyword AI cancelled. Updated {updated}, failed {failed}."
        else:
            message = f"Keyword AI finished. Updated {updated}, failed {failed}."
        self.statusBar().showMessage(message)
        toast = toast_notification.ToastNotification(message, duration=3000, parent=self)
        toast.present()

    def _on_batch_keywords_item(self, family: IconFamily, tags: list[str]) -> None:
        if self._repo_root is None:
            return
        note_path = family.note_path(self._repo_root)
        if note_path is None:
            return
        try:
            update_keywords_files(
                md_path=note_path,
                catalog_path=self._repo_root / "catalog.json",
                family_id=family.id,
                tags=tags,
            )
        except (OSError, ValueError, TypeError, json.JSONDecodeError) as exc:
            logger.exception("Failed to save batch keywords for %s", family.id)
            QMessageBox.critical(self, "Vector Icons", f"Failed to save keywords for `{family.id}`:\n{exc}")
            return
        family.tags = tags
        family.refresh_search_blob()

    def _on_beautify_and_optimize(self) -> None:
        self._start_maintenance("beautify_optimize", "Beautify and optimize icons…")

    def _on_cache_statistics(self) -> None:
        stats = self._thumb_cache.stats(self._catalog)
        total_bytes = int(stats["total_bytes"])
        size_text = self._format_byte_size(total_bytes)

        data = [
            ("Cache folder", str(stats["cache_dir"])),
            ("PNG files", str(stats["png_files"])),
            ("Total size", f"{size_text} ({total_bytes} bytes)"),
            ("Meta entries", str(stats["meta_entries"])),
            ("Thumb size", f"{stats['thumb_size']} px"),
            ("Format version", str(stats["format_version"])),
        ]
        if int(stats["catalog_icons"]) > 0:
            data.extend(
                [
                    ("Catalog icons", str(stats["catalog_icons"])),
                    ("Fresh", str(stats["fresh"])),
                    ("Stale", str(stats["stale"])),
                    ("Missing", str(stats["missing"])),
                ]
            )

        dialog = KeyValueTableDialog(self, "Cache statistics", data)
        dialog.exec()

    def _on_cancel_catalog_load(self) -> None:
        if self._catalog_load_worker is not None:
            self._catalog_load_worker.request_cancel()
        self._catalog_load_generation += 1
        self._load_progress_toast = None
        self.statusBar().showMessage("Opening cancelled")

    def _on_catalog_load_cancelled(self, generation: int) -> None:
        if generation != self._catalog_load_generation:
            return
        self._close_load_progress_toast()
        self.statusBar().showMessage("Opening cancelled")

    def _on_catalog_load_failed(self, message: str, generation: int) -> None:
        if generation != self._catalog_load_generation:
            return
        if self._pending_catalog_allow_empty and self._catalog is not None and self._catalog.kind == "flat":
            root = self._repo_root or Path()
            self._apply_loaded_catalog(
                IconCatalog(version=1, generated_at="", icons=[], repo_root=root, kind="flat"),
            )
            return
        self._close_load_progress_toast()
        title = "Failed to refresh catalog" if self._pending_catalog_refresh else "Failed to open folder"
        QMessageBox.critical(self, "Vector Icons", f"{title}:\n{message}")

    def _on_catalog_load_finished(self) -> None:
        sender = self.sender()
        if self._catalog_load_thread is not None and sender is not self._catalog_load_thread:
            return
        self._catalog_load_thread = None
        self._catalog_load_worker = None

    def _on_catalog_load_succeeded(self, catalog: object, generation: int) -> None:
        if generation != self._catalog_load_generation:
            return
        if not isinstance(catalog, IconCatalog):
            self._on_catalog_load_failed("Catalog loader returned an unexpected result", generation)
            return
        self._apply_loaded_catalog(catalog)

    def _on_category_changed(self, text: str) -> None:
        self._activate_category(text)

    def _on_category_item_clicked(self, item: QListWidgetItem) -> None:
        self._activate_category(item.text())

    def _on_check_images(self) -> None:
        self._start_maintenance("check", "Checking images…")

    def _on_clear_meta_filter(self) -> None:
        self._clear_meta_filter(apply=True)

    def _on_copy_contents(self, svg_path: str) -> None:
        path = Path(svg_path)
        if path.suffix.casefold() != ".svg":
            QMessageBox.warning(self, "Vector Icons", "Copy contents is available only for SVG files.")
            return
        if not path.is_file():
            QMessageBox.warning(self, "Vector Icons", f"File not found:\n{path}")
            return
        clipboard = QApplication.clipboard()
        if clipboard is None:
            QMessageBox.warning(self, "Vector Icons", "Clipboard is not available.")
            return
        try:
            clipboard.setText(read_svg_text(path))
        except (OSError, UnicodeDecodeError) as exc:
            QMessageBox.warning(self, "Vector Icons", f"Failed to read `{path.name}`:\n{exc}")
            return
        self.statusBar().showMessage(f"Copied contents of `{path.name}`")

    def _on_copy_current_folder_path(self) -> None:
        if self._repo_root is None:
            QMessageBox.warning(self, "Vector Icons", "No icons folder is open.")
            return
        self._on_copy_path(str(self._repo_root))

    def _on_copy_filename(self, filename: str) -> None:
        name = Path(filename).name
        clipboard = QApplication.clipboard()
        if clipboard is None:
            QMessageBox.warning(self, "Vector Icons", "Clipboard is not available.")
            return
        clipboard.setText(name)
        self.statusBar().showMessage(f"Copied filename `{name}`")

    def _on_copy_files(self, paths: object) -> None:
        if not isinstance(paths, list) or not paths:
            return
        entries: list[tuple[str, str]] = []
        for item in paths:
            if isinstance(item, tuple):
                try:
                    raw_path, raw_display = item
                except ValueError:
                    continue
                path, display = str(raw_path).strip(), str(raw_display).strip()
                if path:
                    entries.append((path, display or Path(path).name))
            else:
                path = str(item).strip()
                if path:
                    entries.append((path, Path(path).name))
        if entries:
            self._copy_icon_files(entries)

    def _on_copy_path(self, svg_path: str) -> None:
        path = str(Path(svg_path).resolve())
        clipboard = QApplication.clipboard()
        if clipboard is None:
            QMessageBox.warning(self, "Vector Icons", "Clipboard is not available.")
            return
        clipboard.setText(path)
        self.statusBar().showMessage(f"Copied path `{path}`")

    def _on_copy_svg(self, svg_path: str) -> None:
        path = Path(svg_path)
        self._copy_icon_files([(svg_path, path.name)])

    def _on_delete_icon(self, family: object) -> None:
        if not isinstance(family, IconFamily) or self._repo_root is None or self._catalog is None:
            return
        kind = self._catalog.kind
        if kind == "note":
            detail = f"This will permanently remove the note folder `{family.folder}` and all variants."
        else:
            detail = "This will permanently remove the icon file(s) from disk."
        reply = message_box.question(
            self,
            "Vector Icons",
            f"Delete icon `{family.title}` ({family.id})?\n\n{detail}",
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )
        if reply != QMessageBox.StandardButton.Yes:
            return
        self._stop_thumb_refresh()
        try:
            delete_icon_family(family, self._repo_root, kind=kind)
        except (OSError, ValueError) as exc:
            QMessageBox.critical(self, "Vector Icons", f"Failed to delete icon:\n{exc}")
            return
        self._pixmaps.pop(family.id, None)
        self._thumb_cache.forget(family.id)
        self._favorite_ids = remove_favorites(self._repo_root, [family.id])
        self._sync_favorite_ids_to_lists()
        if self._selected_family_id == family.id:
            self._selected_family_id = None
        self._on_refresh_catalog(allow_empty=True)
        self.statusBar().showMessage(f"Deleted `{family.id}`")

    def _on_delete_selected(self) -> None:
        """Delete all selected main-grid families after one confirmation."""
        if self._repo_root is None or self._catalog is None:
            return
        families: list[IconFamily] = []
        seen: set[str] = set()
        for item in self.icon_list.selectedItems():
            family = item.data(Qt.ItemDataRole.UserRole)
            if not isinstance(family, IconFamily) or family.id in seen:
                continue
            seen.add(family.id)
            families.append(family)
        if not families:
            current = self.icon_list.currentItem()
            if current is not None:
                family = current.data(Qt.ItemDataRole.UserRole)
                if isinstance(family, IconFamily):
                    families = [family]
        if not families:
            return
        if len(families) == 1:
            self._on_delete_icon(families[0])
            return
        kind = self._catalog.kind
        detail = (
            "This will permanently remove the selected note folders and variants."
            if kind == "note"
            else "This will permanently remove the selected icon file(s) from disk."
        )
        reply = message_box.question(
            self,
            "Vector Icons",
            f"Delete {len(families)} selected icons?\n\n{detail}",
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )
        if reply != QMessageBox.StandardButton.Yes:
            return
        self._stop_thumb_refresh()
        errors: list[str] = []
        for family in families:
            try:
                delete_icon_family(family, self._repo_root, kind=kind)
            except (OSError, ValueError) as exc:
                errors.append(f"{family.id}: {exc}")
        self._on_refresh_catalog(allow_empty=True)
        if errors:
            QMessageBox.warning(self, "Vector Icons", "Some icons could not be deleted:\n" + "\n".join(errors[:8]))
        else:
            self.statusBar().showMessage(f"Deleted {len(families)} icons")

    def _on_edit_keywords(self, family: object, svg_path: str) -> None:
        if not isinstance(family, IconFamily):
            return
        if self._repo_root is None:
            QMessageBox.warning(self, "Vector Icons", "Icons repository is not loaded.")
            return
        note_path = family.note_path(self._repo_root)
        if note_path is None:
            QMessageBox.warning(self, "Vector Icons", f"Markdown note not found for `{family.id}`.")
            return

        icon_path = Path(svg_path) if svg_path else None
        if icon_path is None or not icon_path.is_file():
            icon_path = family.featured_path(self._repo_root)
        preview_path = icon_path if icon_path is not None and icon_path.is_file() else note_path

        try:
            frontmatter = parse_note_frontmatter(note_path.read_text(encoding="utf-8"))
        except OSError as exc:
            QMessageBox.critical(self, "Vector Icons", f"Failed to read note:\n{exc}")
            return
        initial = note_meta_from_existing(
            family_id=family.id,
            title=family.title,
            categories=family.categories,
            tags=family.tags,
            featured_name=family.featured or "featured-image.svg",
            frontmatter=frontmatter,
        )
        defaults = scan_repo_meta_defaults(self._repo_root)
        config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        dialog = AddVectorImageDialog(
            self,
            source_path=preview_path,
            defaults=defaults,
            app_config=config,
            initial_meta=initial,
            window_title=f"Edit icon — {family.id}",
        )
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return

        meta = dialog.get_meta()
        if not meta.family_id:
            QMessageBox.warning(self, "Vector Icons", "Filename is empty.")
            return
        if meta.category.strip():
            meta = note_meta_with_category(meta, meta.category)
        try:
            report = update_icon_note(repo_root=self._repo_root, family=family, meta=meta)
        except (OSError, ValueError, TypeError, FileExistsError) as exc:
            QMessageBox.critical(self, "Vector Icons", f"Failed to save icon:\n{exc}")
            return

        self._pixmaps.pop(report.old_family_id, None)
        self._thumb_cache.forget(report.old_family_id)
        if report.old_family_id != report.new_family_id:
            self._favorite_ids = rename_favorite(self._repo_root, report.old_family_id, report.new_family_id)
            self._sync_favorite_ids_to_lists()
        self._selected_family_id = report.new_family_id
        if meta.category.strip():
            self._current_category = meta.category.strip()
            self._current_folder = None
            self._nav_source = "category"
        self._on_refresh_catalog()
        message = f"Updated `{report.new_family_id}`"
        self.statusBar().showMessage(message)
        toast = toast_notification.ToastNotification(message, duration=2000, parent=self)
        toast.present()

    def _on_empty_state_primary(self) -> None:
        mode = self._empty_state_mode
        if mode == "no_folder":
            self._on_open_folder()
        elif mode == "no_search":
            self.search_edit.clear()
            self._apply_filters()
        elif mode == "no_meta":
            self._clear_meta_filter(apply=True)

    def _on_empty_state_secondary(self) -> None:
        mode = self._empty_state_mode
        if mode in {"no_search", "no_meta"}:
            self.search_edit.clear()
            self._clear_meta_filter(apply=True)

    def _on_escape_pressed(self) -> None:
        """Clear meta filter, or clear search when the search field has focus."""
        if hasattr(self, "search_edit") and self.search_edit.hasFocus() and self.search_edit.text().strip():
            self.search_edit.clear()
            self._apply_filters()
            return
        if self._meta_filter is not None:
            self._clear_meta_filter(apply=True)

    def _on_families_dropped_on_category(self, category: str, family_ids: object) -> None:
        if not isinstance(family_ids, list):
            return
        ids = [str(item).strip() for item in family_ids if str(item).strip()]
        if not ids or category == ALL_CATEGORIES or is_favorites_category(category):
            return
        if self._repo_root is None or self._catalog is None or not self._is_note_repo_open():
            QMessageBox.warning(
                self,
                "Vector Icons",
                "Category moves work only in a Vector Icons note repository.",
            )
            return
        by_id = {family.id: family for family in self._catalog.icons}
        moved = 0
        skipped = 0
        errors: list[str] = []
        last_id: str | None = None
        for family_id in ids:
            family = by_id.get(family_id)
            if family is None:
                continue
            try:
                report = reassign_icon_category(
                    repo_root=self._repo_root,
                    family=family,
                    category=category,
                    rebuild=False,
                )
            except (OSError, ValueError, TypeError, FileExistsError) as exc:
                errors.append(f"{family_id}: {exc}")
                continue
            if report is None:
                skipped += 1
                continue
            self._pixmaps.pop(report.old_family_id, None)
            self._thumb_cache.forget(report.old_family_id)
            if report.old_family_id != report.new_family_id:
                self._favorite_ids = rename_favorite(
                    self._repo_root,
                    report.old_family_id,
                    report.new_family_id,
                )
            last_id = report.new_family_id
            moved += 1
        if moved:
            self._sync_favorite_ids_to_lists()
            if last_id is not None:
                self._selected_family_id = last_id
            self._current_category = category
            self._current_folder = None
            self._nav_source = "category"
            self._on_refresh_catalog()
            message = f"Moved {moved} icon(s) to `{category}`"
            self.statusBar().showMessage(message)
            toast = toast_notification.ToastNotification(message, duration=2500, parent=self)
            toast.present()
        elif skipped and not errors:
            self.statusBar().showMessage(f"Already in `{category}`")
        if errors:
            preview = "\n".join(errors[:ADD_SVGS_RESULT_PREVIEW_LIMIT])
            QMessageBox.warning(self, "Vector Icons", f"Failed to move some icons:\n{preview}")

    def _on_family_selected(self, family: object, *, persist: bool = True) -> None:
        if family is None:
            self._selected_family_id = None
            self.variants_panel.clear_variants()
            return
        if not isinstance(family, IconFamily) or self._repo_root is None:
            return
        chosen = family
        if self._catalog is not None:
            match = next((item for item in self._catalog.icons if item.id == family.id), None)
            if match is not None:
                chosen = match
        self._selected_family_id = chosen.id
        if persist:
            save_last_icon(self._repo_root, chosen.id)
        self.variants_panel.show_family(chosen, self._repo_root)
        self.statusBar().showMessage(f"{chosen.id}: {len(chosen.variants)} variants")

    def _on_favorite_selected(self) -> None:
        """Toggle favorites for all selected main-grid families."""
        if self._repo_root is None:
            return
        families: list[IconFamily] = []
        seen: set[str] = set()
        for item in self.icon_list.selectedItems():
            family = item.data(Qt.ItemDataRole.UserRole)
            if not isinstance(family, IconFamily) or family.id in seen:
                continue
            seen.add(family.id)
            families.append(family)
        if not families:
            return
        selected_ids = {family.id for family in families}
        all_favorites = selected_ids.issubset(set(self._favorite_ids))
        if all_favorites:
            self._favorite_ids = remove_favorites(self._repo_root, list(selected_ids))
            self.statusBar().showMessage(f"Removed {len(selected_ids)} icon(s) from favorites")
        else:
            self._favorite_ids = add_favorites(self._repo_root, list(selected_ids))
            self.statusBar().showMessage(f"Added {len(selected_ids)} icon(s) to favorites")
        self._after_favorites_changed()

    def _on_favorite_toggled(self, family: object) -> None:
        if not isinstance(family, IconFamily) or self._repo_root is None:
            return
        self._favorite_ids, added = toggle_favorite(self._repo_root, family.id)
        self._after_favorites_changed()
        verb = "Added" if added else "Removed"
        direction = "to" if added else "from"
        self.statusBar().showMessage(f"{verb} `{family.id}` {direction} favorites")

    def _on_folder_combo_changed(self, index: int) -> None:
        if index < 0:
            return
        raw = self.folder_combo.itemData(index)
        if not raw:
            return
        path = Path(str(raw))
        if self._repo_root is not None:
            try:
                if path.resolve() == self._repo_root.resolve():
                    return
            except OSError:
                if path == self._repo_root:
                    return
        self._open_folder(path)

    def _on_folder_item_clicked(self, item: QTreeWidgetItem, _column: int) -> None:
        self._activate_folder(str(item.data(0, Qt.ItemDataRole.UserRole) or ""))

    def _on_folder_tree_changed(self, current: QTreeWidgetItem | None, _previous: QTreeWidgetItem | None) -> None:
        path = ""
        if current is not None:
            path = str(current.data(0, Qt.ItemDataRole.UserRole) or "")
        self._activate_folder(path)

    def _on_folder_tree_context_menu(self, pos: QPoint) -> None:
        item = self.folder_tree.itemAt(pos)
        if item is None or self._repo_root is None:
            return
        prefix = str(item.data(0, Qt.ItemDataRole.UserRole) or "")
        disk_path = folder_disk_path(self._repo_root, prefix)
        menu = QMenu(self.folder_tree)
        copy_action = menu.addAction("📋 Copy path")
        reveal_action = add_reveal_in_explorer_action(menu)
        apply_leading_chrome_icons(menu)
        chosen = menu.exec_(self.folder_tree.mapToGlobal(pos))
        if chosen is copy_action:
            self._on_copy_path(str(disk_path))
        elif chosen is reveal_action:
            self._on_reveal_in_explorer(str(disk_path))

    def _on_icon_details(self, family: object, svg_path: str) -> None:
        if not isinstance(family, IconFamily):
            return
        note = family.note_path(self._repo_root) if self._repo_root is not None else None
        source = self._resolve_source_file(family, svg_path)
        variants = "\n".join(f"  - {variant.name} ({variant.file})" for variant in family.variants) or "  —"
        license_name, license_url = family_license_info(family, self._repo_root)
        catalog_icons = self._catalog.icons if self._catalog is not None else []
        date_plain = str(family.date or "—")
        categories_plain = ", ".join(family.categories) or "—"
        tags_plain = ", ".join(family.tags) or "—"

        data = [
            ("ID", str(family.id)),
            ("Title", str(family.title)),
            ("Date", date_plain),
            ("Categories", categories_plain),
            ("Tags", tags_plain),
            ("License", license_name or "—"),
            ("License URL", license_url or "—"),
            ("Folder", str(family.folder)),
            ("Note", str(note if note is not None else "—")),
            ("Source", str(source if source is not None else "—")),
            ("Featured", str(family.featured or "—")),
            ("Featured hash", str(family.featured_hash or "—")),
            ("Selected SVG", str(svg_path)),
            (f"Variants ({len(family.variants)})", variants),
        ]
        chrome = meta_chrome_for_palette(palette_for(self))
        rich_values = {
            "Date": build_meta_date_html(catalog_icons, family.date, chrome=chrome),
            "Categories": build_meta_list_html(
                catalog_icons,
                META_KIND_CATEGORY,
                family.categories,
                chrome=chrome,
            ),
            "Tags": build_meta_list_html(catalog_icons, META_KIND_TAG, family.tags, chrome=chrome),
        }

        selected = Path(svg_path) if svg_path else None
        can_reveal = selected is not None and selected.is_file()
        can_open_note = note is not None and note.is_file()
        dialog_holder: list[KeyValueTableDialog] = []

        def edit_icon() -> None:
            if dialog_holder:
                dialog_holder[0].close()
            self._on_edit_keywords(family, svg_path)

        if self._icon_details_dialog is not None and isValid(self._icon_details_dialog):
            self._icon_details_dialog.close()
        self._icon_details_dialog = None

        dialog = KeyValueTableDialog(
            self,
            "Icon details",
            data,
            previews=self._icon_detail_previews(family, svg_path),
            actions=[
                (
                    "📂 Reveal in File Explorer",
                    lambda: self._on_reveal_in_explorer(svg_path),
                    can_reveal,
                ),
                (
                    "📝 Open note in editor",
                    lambda: self._on_open_note_in_editor(family),
                    can_open_note,
                ),
                ("✏️ Edit icon…", edit_icon, can_open_note),
            ],
            rich_values=rich_values,
        )
        dialog_holder.append(dialog)
        self._icon_details_dialog = dialog

        def on_meta_filter(kind: str, value: str) -> None:
            dialog.close()
            self._on_meta_filter_requested(kind, value)

        def on_finished(_result: int) -> None:
            if self._icon_details_dialog is dialog:
                self._icon_details_dialog = None

        dialog.meta_filter_requested.connect(on_meta_filter)
        dialog.finished.connect(on_finished)
        dialog.show()
        dialog.raise_()
        dialog.activateWindow()

    def _on_icon_files_dropped(self, paths: list[str]) -> None:
        """Run Add Vector Image for files dropped onto the main icon grid."""
        if self._repo_root is None:
            QMessageBox.warning(self, "Vector Icons", "No icons folder is open.")
            return
        skip = (self._repo_root / "icons") if self._is_note_repo_open() else None
        sources = collect_vector_sources(paths, skip_under=skip)
        if not sources:
            QMessageBox.information(
                self,
                "Vector Icons",
                "Drop SVG/AI/PDF/EPS files or a folder with them to add them.",
            )
            return
        self._import_vector_sources(sources)

    def _on_icon_size_changed(self, value: int) -> None:
        self._apply_icon_size(value)
        self._icon_size_save_timer.start()

    def _on_icon_size_delta(self, delta: int) -> None:
        """Apply Ctrl+wheel size steps via the toolbar slider."""
        if delta == 0:
            return
        new_size = clamp_icon_size(self.size_slider.value() + delta)
        if new_size == self.size_slider.value():
            return
        self.size_slider.setValue(new_size)

    def _on_maintenance_failed(self, message: str) -> None:
        self._close_maintenance_progress_toast()
        QMessageBox.critical(self, "Vector Icons", f"Maintenance failed:\n{message}")

    def _on_maintenance_finished(self) -> None:
        self._close_maintenance_progress_toast()
        self._maintenance_thread = None
        self._maintenance_worker = None
        self._maintenance_kind = None

    def _on_maintenance_progress(self, done: int, total: int, message: str) -> None:
        if self._maintenance_progress_toast is not None:
            self._maintenance_progress_toast.set_progress(done, total)
        if message:
            self.statusBar().showMessage(message)

    def _on_maintenance_succeeded(self, text: str) -> None:
        kind = self._maintenance_kind
        title = "Check images" if kind == "check" else "Beautify and optimize icons"
        self._close_maintenance_progress_toast()
        toast = toast_notification.ToastNotification(f"{title} completed", duration=2500, parent=self)
        toast.present()
        self.statusBar().showMessage(f"{title} completed")
        if kind == "beautify_optimize":
            self._on_refresh_catalog()
        self._show_text_result(title, text)

    def _on_manage_pinned_folders(self) -> None:
        """Open the dialog to add or remove pinned icon folders."""
        from harrix_swiss_knife.apps.icons.pinned_folders_dialog import (  # noqa: PLC0415
            ManagePinnedFoldersDialog,
        )

        dialog = ManagePinnedFoldersDialog(self)
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        self._sync_folder_combo()
        self._rebuild_folder_menus()
        count = len(dialog.saved_paths())
        self.statusBar().showMessage(f"Pinned folders updated ({count})")

    def _on_meta_filter_requested(self, kind: str, value: str) -> None:
        cleaned_kind = str(kind or "").strip()
        cleaned_value = str(value or "").strip()
        if not cleaned_kind or not cleaned_value:
            return
        self._meta_filter = (cleaned_kind, cleaned_value)
        self._nav_source = None
        self._current_folder = None
        self._current_category = None
        self._select_all_folders()
        self._select_all_categories()
        self._sync_meta_filter_bar()
        self._apply_filters()
        self._start_thumb_refresh()
        self.statusBar().showMessage(meta_filter_label(cleaned_kind, cleaned_value))

    def _on_open_folder(self) -> None:
        start = str(self._repo_root) if self._repo_root is not None else ""
        chosen = QFileDialog.getExistingDirectory(self, "Open icons folder", start)
        if not chosen:
            return
        self._open_folder(Path(chosen))

    def _on_open_in_illustrator(self, svg_path: str) -> None:
        path = Path(svg_path)
        if not path.is_file():
            QMessageBox.warning(self, "Vector Icons", f"File not found:\n{path}")
            return
        self._launch_illustrator(path)

    def _on_open_license(self, url: object) -> None:
        text = str(url or "").strip()
        if not is_openable_license_url(text):
            QMessageBox.warning(self, "Vector Icons", "License URL is missing or is not an http(s) link.")
            return
        QDesktopServices.openUrl(QUrl(text))

    def _on_open_note_in_editor(self, family: object) -> None:
        if not isinstance(family, IconFamily):
            return
        if self._repo_root is None:
            QMessageBox.warning(self, "Vector Icons", "Icons repository is not loaded.")
            return
        note_path = family.note_path(self._repo_root)
        if note_path is None:
            QMessageBox.warning(self, "Vector Icons", f"Markdown note not found for `{family.id}`.")
            return
        config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        editor = str(config.get("editor-notes") or "").strip()
        if not editor or editor.startswith("<"):
            QMessageBox.warning(
                self,
                "Vector Icons",
                "Set `editor-notes` in config.json (for example `code-insiders`).",
            )
            return
        workspace = str(config.get("path_vector_icons") or self._repo_root).strip() or str(self._repo_root)
        try:
            open_in_editor(editor, workspace, note_path)
        except (OSError, ValueError) as exc:
            QMessageBox.critical(self, "Vector Icons", f"Failed to open note in editor:\n{exc}")
            return
        self.statusBar().showMessage(f"Opened `{note_path.name}` in {editor}")

    def _on_open_source(self, family: object, svg_path: str) -> None:
        source = self._resolve_source_file(family, svg_path)
        if source is None:
            self._warn_source_not_found(family, svg_path)
            return
        self._launch_illustrator(source)

    def _on_open_thumbs_cache(self) -> None:
        path = default_cache_dir()
        path.mkdir(parents=True, exist_ok=True)
        h.file.open_file_or_folder(path)
        self.statusBar().showMessage(f"Opened `{path}`")

    def _on_open_with_default_program(self, svg_path: str) -> None:
        path = Path(svg_path)
        if not path.is_file():
            QMessageBox.warning(self, "Vector Icons", f"File not found:\n{path}")
            return
        if not QDesktopServices.openUrl(QUrl.fromLocalFile(str(path.resolve()))):
            QMessageBox.warning(self, "Vector Icons", f"Could not open:\n{path}")
            return
        self.statusBar().showMessage(f"Opened `{path.name}`")

    def _on_optimize_svgs(self, paths: object) -> None:
        if not isinstance(paths, list) or not paths:
            QMessageBox.information(self, "Vector Icons", "No SVG files to optimize.")
            return
        file_paths = [Path(str(path)) for path in paths]
        svg_paths = [path for path in file_paths if path.suffix.casefold() == ".svg" and path.is_file()]
        if not svg_paths:
            QMessageBox.information(self, "Vector Icons", "No SVG files to optimize.")
            return
        self.statusBar().showMessage(f"Optimizing {len(svg_paths)} SVG file(s)…")
        QApplication.processEvents()
        try:
            report = optimize_svg_files_in_place(svg_paths)
        except (OSError, RuntimeError, ValueError) as exc:
            QMessageBox.critical(self, "Vector Icons", f"Failed to optimize SVG files:\n{exc}")
            return
        toast = toast_notification.ToastNotification("Optimize SVG completed", duration=2500, parent=self)
        toast.present()
        self.statusBar().showMessage("Optimize SVG completed")
        self._show_text_result("Optimize SVG", report)
        self._after_optimize_svgs(svg_paths)

    def _on_paste_vectors(self) -> None:
        """Import vector files (or SVG text) from the system clipboard."""
        if self._repo_root is None:
            QMessageBox.warning(self, "Vector Icons", "No icons folder is open.")
            return
        sources = self._clipboard_vector_sources()
        if not sources:
            QMessageBox.information(
                self,
                "Vector Icons",
                "Clipboard has no SVG/AI/PDF/EPS files (or SVG text) to paste.",
            )
            return
        self._import_vector_sources(sources)

    def _on_pin_current_folder(self) -> None:
        if self._repo_root is None:
            QMessageBox.warning(self, "Vector Icons", "No folder is open.")
            return
        pin_folder(self._repo_root)
        self._sync_folder_combo()
        self._rebuild_folder_menus()
        self.statusBar().showMessage(f"Pinned `{self._repo_root}`")

    def _on_preview_icon(self, svg_path: str, source: DraggableIconList) -> None:
        """Open the clicked icon in a lightbox using the source list order."""
        selected = Path(svg_path)
        paths = source.preview_paths()
        if selected not in paths:
            if not selected.is_file():
                return
            paths = [selected]
        dialog = IconLightboxDialog(paths, current_index=paths.index(selected), parent=self)
        dialog.exec()

    def _on_refresh_catalog(self, *_args: object, allow_empty: bool = False) -> None:
        if self._repo_root is None:
            self._load_from_config()
            return
        self._start_catalog_load(
            self._repo_root,
            remember=False,
            rebuild=self._catalog is None or self._catalog.kind != "flat",
            allow_empty=allow_empty,
            refresh=True,
        )

    def _on_refresh_variants(self) -> None:
        """Rescan the selected family's files and refresh the variants panel."""
        family = self.variants_panel.current_family
        if family is None or self._repo_root is None or self._catalog is None:
            QMessageBox.information(self, "Vector Icons", "Select an icon to refresh its variants.")
            return
        previous_featured_hash = family.featured_hash
        try:
            changed = reload_family_variants(family, self._repo_root, kind=self._catalog.kind)
        except (OSError, ValueError) as exc:
            QMessageBox.critical(self, "Vector Icons", f"Failed to refresh variants:\n{exc}")
            return
        if changed and self._catalog.kind == "note":
            try:
                write_catalog_json(self._catalog)
            except OSError as exc:
                logger.warning("Failed to write catalog.json after Refresh variants: %s", exc)
        self.variants_panel.show_family(family, self._repo_root)
        if family.featured_hash != previous_featured_hash:
            self._pixmaps.pop(family.id, None)
            self._thumb_cache.forget(family.id)
            self._start_thumb_refresh()
        count = len(family.variants)
        status = "updated" if changed else "unchanged"
        self.statusBar().showMessage(f"Variants {status} for `{family.id}` ({count})")
        self._arm_background_icon_keywords_timer()

    def _on_reset_icon_size(self) -> None:
        """Restore the default icon size through the toolbar slider."""
        if self.size_slider.value() == ICON_SIZE_DEFAULT:
            return
        self.size_slider.setValue(ICON_SIZE_DEFAULT)

    def _on_reveal_current_folder(self) -> None:
        if self._repo_root is None:
            QMessageBox.warning(self, "Vector Icons", "No icons folder is open.")
            return
        self._on_reveal_in_explorer(str(self._repo_root))

    def _on_reveal_in_explorer(self, svg_path: str) -> None:
        path = Path(svg_path)
        try:
            reveal_in_file_explorer(path)
        except (OSError, FileNotFoundError) as exc:
            QMessageBox.warning(self, "Vector Icons", str(exc))
            return
        label = str(path.resolve()) if path.is_dir() else path.name
        self.statusBar().showMessage(f"Revealed `{label}`")

    def _on_reveal_source(self, family: object, svg_path: str) -> None:
        source = self._resolve_source_file(family, svg_path)
        if source is None:
            self._warn_source_not_found(family, svg_path)
            return
        try:
            reveal_in_file_explorer(source)
        except (OSError, FileNotFoundError) as exc:
            QMessageBox.warning(self, "Vector Icons", str(exc))
            return
        self.statusBar().showMessage(f"Revealed source `{source.name}`")

    def _on_set_as_category_icon(self, family: object) -> None:
        if not isinstance(family, IconFamily):
            return
        category = self._target_category_for_icon(family)
        if category is None:
            QMessageBox.warning(self, "Vector Icons", "Icon has no category to assign.")
            return
        self._category_icons = set_category_icon(category, family.id)
        self._refresh_category_icons()
        self.statusBar().showMessage(f"Category `{category}` icon set to `{family.id}`")

    def _on_show_numbers_toggled(self, enabled: bool) -> None:  # noqa: FBT001
        self._show_numbers = bool(enabled)
        save_show_numbers(enabled=self._show_numbers)
        self.icon_list.set_view_options(
            show_numbers=self._show_numbers,
            sort_mode=self._grid_sort_mode,
            sort_reverse=self._grid_sort_reverse,
        )
        self._apply_filters()
        label = "shown" if self._show_numbers else "hidden"
        self.statusBar().showMessage(f"Icon numbers {label}")

    def _on_size_slider_context_menu(self, pos: QPoint) -> None:
        self._show_icon_size_reset_menu(self.size_slider.mapToGlobal(pos))

    def _on_size_value_edit_requested(self) -> None:
        """Let the user type an exact icon size after double-clicking the readout."""
        value, accepted = QInputDialog.getInt(
            self,
            "Icon size",
            f"Size ({ICON_SIZE_MIN}-{ICON_SIZE_MAX}):",
            self.size_slider.value(),
            ICON_SIZE_MIN,
            ICON_SIZE_MAX,
        )
        if accepted:
            self.size_slider.setValue(value)

    def _on_size_value_label_context_menu(self, pos: QPoint) -> None:
        self._show_icon_size_reset_menu(self.size_value_label.mapToGlobal(pos))

    def _on_sort_mode_requested(self, mode: object) -> None:
        cleaned = save_grid_sort_mode(str(mode or ""))
        if cleaned == self._grid_sort_mode:
            return
        self._grid_sort_mode = cleaned
        self.icon_list.set_view_options(
            show_numbers=self._show_numbers,
            sort_mode=self._grid_sort_mode,
            sort_reverse=self._grid_sort_reverse,
        )
        self._apply_filters()
        self.statusBar().showMessage(f"Sort: {cleaned}")

    def _on_sort_reverse_toggled(self, enabled: bool) -> None:  # noqa: FBT001
        self._grid_sort_reverse = bool(enabled)
        save_grid_sort_reverse(enabled=self._grid_sort_reverse)
        self.icon_list.set_view_options(
            show_numbers=self._show_numbers,
            sort_mode=self._grid_sort_mode,
            sort_reverse=self._grid_sort_reverse,
        )
        self._apply_filters()
        label = "on" if self._grid_sort_reverse else "off"
        self.statusBar().showMessage(f"Sort reverse {label}")

    def _on_thumb_finished(self, updated: int) -> None:
        if self.sender() is not self._thumb_worker:
            return
        self._thumb_flush_timer.stop()
        self._flush_thumb_updates()
        self._hide_thumb_status_progress()
        self._refresh_category_icons()
        self._refresh_variant_view_icons()
        if updated <= 0:
            return
        total = len(self._catalog.icons) if self._catalog else 0
        self.statusBar().showMessage(f"Thumbnails ready ({updated} updated, {total} total)", 4000)

    def _on_thumb_progress(self, family_id: str, thumb_path: str) -> None:
        if self.sender() is not self._thumb_worker:
            return
        self._thumb_refresh_done += 1
        if thumb_path:
            self._thumb_dirty_families.add(family_id)
        if not self._thumb_flush_timer.isActive():
            self._thumb_flush_timer.start()

    def _on_toggle_trademark(self, family: object) -> None:
        if not isinstance(family, IconFamily) or not self._repo_root:
            return
        if self._trademark_thread is not None and self._trademark_thread.isRunning():
            self.statusBar().showMessage("A trademark warning update is already running")
            return

        md_path = self._repo_root / family.folder / f"{family.id}.md"
        if not md_path.is_file():
            QMessageBox.warning(self, "Vector Icons", f"Markdown note not found:\n{md_path}")
            return

        enabled = not family.trademark
        self._trademark_progress_toast = toast_progress_notification.ToastProgressNotification(
            "Updating trademark warning…",
            total=1,
            parent=self,
        )
        self._trademark_progress_toast.start_countdown()
        self._trademark_progress_toast.set_progress(0, 1)

        thread = QThread(self)
        worker = TrademarkUpdateWorker(
            md_path=md_path,
            catalog_path=self._repo_root / "catalog.json",
            family_id=family.id,
            enabled=enabled,
        )
        worker.moveToThread(thread)
        thread.started.connect(worker.run)
        worker.succeeded.connect(self._on_trademark_update_succeeded)
        worker.failed.connect(self._on_trademark_update_failed)
        worker.finished.connect(thread.quit)
        worker.finished.connect(worker.deleteLater)
        thread.finished.connect(self._on_trademark_update_finished)
        thread.finished.connect(thread.deleteLater)
        self._trademark_thread = thread
        self._trademark_worker = worker
        self.statusBar().showMessage(f"Updating trademark warning for `{family.id}`…")
        thread.start()

    def _on_trademark_update_failed(self, message: str) -> None:
        QMessageBox.critical(self, "Vector Icons", f"Failed to update trademark warning:\n{message}")

    def _on_trademark_update_finished(self) -> None:
        self._close_trademark_progress_toast()
        self._trademark_thread = None
        self._trademark_worker = None

    def _on_trademark_update_succeeded(self, family_id: str, enabled: bool) -> None:  # noqa: FBT001
        if self._catalog is None:
            return
        family = next((item for item in self._catalog.icons if item.id == family_id), None)
        if family is None:
            return
        family.trademark = enabled
        self._apply_filters()
        action = "added to" if enabled else "removed from"
        message = f"Trademark warning {action} `{family_id}`"
        self.statusBar().showMessage(message)
        toast = toast_notification.ToastNotification(message, duration=2000, parent=self)
        toast.present()

    def _on_variant_files_dropped(self, paths: list[str]) -> None:
        """Add dropped files as variants of the family shown in the panel."""
        if self._repo_root is None or not self._is_note_repo_open():
            QMessageBox.warning(self, "Vector Icons", "Variants can be added only in a note-folder icons repository.")
            return
        family = self.variants_panel.current_family
        if family is None:
            QMessageBox.warning(self, "Vector Icons", "Select an icon first so variants have a target.")
            return
        sources = collect_vector_sources(paths, skip_under=self._repo_root / "icons")
        if not sources:
            QMessageBox.information(self, "Vector Icons", "Drop SVG/AI/PDF/EPS files to add variants.")
            return
        self._add_variants_to_family(sources, family=family)

    def _on_variant_view_changed(self, _index: int) -> None:
        mode = self.variant_view_combo.currentData()
        self._variant_view_mode = str(mode) if mode else MODE_FEATURED
        if self._variant_view_mode in VARIANT_VIEW_MODE_IDS:
            save_variant_view_mode(self._variant_view_mode)
        self._apply_filters()

    def _open_folder(self, path: Path, *, remember: bool = True) -> None:
        """Load a note-folder repo or flat icon dump and refresh the UI."""
        if self._repo_root is not None:
            self._persist_icon_size()
        self._start_catalog_load(path, remember=remember, rebuild=False, allow_empty=False, refresh=False)

    def _persist_icon_size(self) -> None:
        self._icon_size_save_timer.stop()
        save_icon_size(self.size_slider.value(), self._repo_root)

    def _persist_layout_settings(self) -> None:
        """Save splitter sizes and current View mode."""
        if self._main_splitter is not None:
            save_splitter_sizes(self._main_splitter.sizes())
        if self._left_splitter is not None:
            save_left_splitter_sizes(self._left_splitter.sizes())
        if hasattr(self, "variants_panel"):
            save_variants_splitter_sizes(self.variants_panel.splitter_sizes())
        if self._variant_view_mode in VARIANT_VIEW_MODE_IDS:
            save_variant_view_mode(self._variant_view_mode)

    def _populate_categories(self, *, preferred_category: str | None = None) -> None:
        previous = preferred_category if preferred_category is not None else self._current_category
        self.category_list.setUpdatesEnabled(False)
        self.category_list.blockSignals(True)  # noqa: FBT003
        self.category_list.clear()
        self._default_category_family_ids.clear()
        all_item = QListWidgetItem(QIcon(":/assets/logo.svg"), ALL_CATEGORIES)
        self.category_list.addItem(all_item)
        names: list[str] = []
        if self._catalog is not None:
            names = sidebar_category_names(self._catalog.categories(), has_favorites=bool(self._favorite_ids))
            if self._favorite_ids:
                self._default_category_family_ids[FAVORITES_CATEGORY] = self._favorite_ids[0]
            for name in names:
                if not is_favorites_category(name):
                    families = self._catalog.filter_icons(category=name)
                    if families:
                        self._default_category_family_ids[name] = families[0].id
                item = QListWidgetItem(name)
                item.setIcon(self._category_pixmap_icon(name))
                item.setToolTip(name)
                self.category_list.addItem(item)
        select_row = 0
        if previous and is_favorites_category(previous) and FAVORITES_CATEGORY in names:
            select_row = names.index(FAVORITES_CATEGORY) + 1
            self._current_category = FAVORITES_CATEGORY
        elif previous and previous in names:
            select_row = names.index(previous) + 1
            self._current_category = previous
        else:
            self._current_category = None
        self.category_list.setCurrentRow(select_row)
        self.category_list.blockSignals(False)  # noqa: FBT003
        self.category_list.setUpdatesEnabled(True)
        self.category_list.viewport().update()

    def _populate_folders(self, *, preferred_folder: str | None = None) -> None:
        previous = preferred_folder if preferred_folder is not None else self._current_folder
        self.folder_tree.setUpdatesEnabled(False)
        self.folder_tree.blockSignals(True)  # noqa: FBT003
        self.folder_tree.clear()
        all_item = QTreeWidgetItem([ALL_FOLDERS])
        all_item.setData(0, Qt.ItemDataRole.UserRole, "")
        all_item.setIcon(0, QIcon(":/assets/logo.svg"))
        self.folder_tree.addTopLevelItem(all_item)

        prefixes: list[str] = []
        if self._catalog is not None:
            prefixes = self._catalog.folder_prefixes()
        folder_icon = self.style().standardIcon(QStyle.StandardPixmap.SP_DirIcon)
        items: dict[str, QTreeWidgetItem] = {}
        for prefix in prefixes:
            name = prefix.rsplit("/", 1)[-1]
            parent_path = prefix.rsplit("/", 1)[0] if "/" in prefix else ""
            item = QTreeWidgetItem([name])
            item.setData(0, Qt.ItemDataRole.UserRole, prefix)
            item.setIcon(0, folder_icon)
            item.setToolTip(0, prefix)
            parent = items.get(parent_path)
            if parent is None:
                self.folder_tree.addTopLevelItem(item)
            else:
                parent.addChild(item)
            items[prefix] = item

        self.folder_tree.expandAll()
        selected = all_item
        if previous and previous in items:
            selected = items[previous]
            self._current_folder = previous
        else:
            self._current_folder = None
        self.folder_tree.setCurrentItem(selected)
        self.folder_tree.blockSignals(False)  # noqa: FBT003
        self.folder_tree.setUpdatesEnabled(True)
        self.folder_tree.viewport().update()

    def _preview_pixmap_for_path(self, family: IconFamily, path: Path) -> QPixmap | None:
        """Return a cached or freshly rendered thumbnail for `path`."""
        featured = family.featured_path(self._repo_root) if self._repo_root is not None else None
        try:
            resolved = path.resolve()
        except OSError:
            resolved = path
        if featured is not None:
            try:
                featured_resolved = featured.resolve()
            except OSError:
                featured_resolved = featured
            if resolved == featured_resolved:
                cached = self._pixmaps.get(family.id)
                if cached is None:
                    cached = self._thumb_cache.load_pixmap(family.id)
                if cached is not None and not cached.isNull():
                    return self._theme_display_pixmap(cached)
        session = self._variant_pixmaps.get(str(path)) or self._variant_pixmaps.get(str(resolved))
        if session is not None and not session.isNull():
            return self._theme_display_pixmap(session)
        image = render_icon_to_image(path, _DETAILS_PREVIEW_SIZE)
        if image is None:
            return None
        pixmap = QPixmap.fromImage(image)
        self._cache_pixmap(self._variant_pixmaps, str(path), pixmap)
        return self._theme_display_pixmap(pixmap)

    def _prime_pixmaps_from_cache(self) -> None:
        if self._catalog is None:
            return
        self._pixmaps.clear()
        for family in self._catalog.icons:
            pixmap = self._thumb_cache.load_pixmap(family.id)
            if pixmap is not None:
                self._pixmaps[family.id] = pixmap

    def _rebuild_folder_menus(self) -> None:
        if not hasattr(self, "_pinned_menu"):
            return
        self._pinned_menu.clear()
        pinned = load_pinned_folders()
        if not pinned:
            empty = self._pinned_menu.addAction("(none)")
            empty.setEnabled(False)
        else:
            for path in pinned:
                if not path.is_dir():
                    continue
                action = self._pinned_menu.addAction(self._folder_label(path))
                action.triggered.connect(lambda _checked=False, target=path: self._open_folder(target))
        self._pinned_menu.addSeparator()
        manage_action = self._pinned_menu.addAction("Manage pinned folders…")
        set_action_text_with_lucide_icon(manage_action, "Manage pinned folders…", "folder-cog")
        manage_action.triggered.connect(self._on_manage_pinned_folders)
        self._recent_menu.clear()
        recent = load_recent_folders()
        if not recent:
            empty_recent = self._recent_menu.addAction("(empty)")
            empty_recent.setEnabled(False)
        else:
            for path in recent:
                action = self._recent_menu.addAction(self._folder_label(path))
                action.triggered.connect(lambda _checked=False, target=path: self._open_folder(target))

    def _refresh_after_icon_size_change(self) -> None:
        """Reload visible thumbs after the icon-size slider settles."""
        self._variant_pixmaps.clear()
        self._loaded_rows.clear()
        count = self.icon_list.count()
        if count > 0:
            first, last = self.icon_list.visible_row_span(VIEWPORT_MARGIN_LINES)
            last = min(last, count - 1)
            if last >= first:
                self.icon_list.reset_row_pixmaps(
                    list(range(first, last + 1)),
                    placeholder=self._placeholder,
                )
        self._refresh_viewport_pixmaps()
        selected_id = self._selected_family_id
        if selected_id is not None and self._catalog is not None and self._repo_root is not None:
            family = next((item for item in self._catalog.icons if item.id == selected_id), None)
            if family is not None:
                self.variants_panel.show_family(family, self._repo_root)

    def _refresh_category_icons(self) -> None:
        for index in range(self.category_list.count()):
            item = self.category_list.item(index)
            if item is None:
                continue
            name = item.text()
            if name == ALL_CATEGORIES:
                item.setIcon(QIcon(":/assets/logo.svg"))
                continue
            item.setIcon(self._category_pixmap_icon(name))

    def _refresh_center_chrome(self) -> None:
        """Paint the meta filter bar and count label from the current Fluent palette."""
        palette = palette_for(self._meta_filter_bar)
        fill = mix(palette.window_bg, list_item_selected(palette))
        stroke = mix(palette.window_bg, palette.card_stroke)
        self._meta_filter_bar.setStyleSheet(
            "#metaFilterBar {"
            f" background-color: {css(fill)};"
            f" border: 1px solid {css(stroke)};"
            " border-radius: 4px;"
            "}"
            "#metaFilterBar QLabel {"
            f" color: {css(palette.accent_text)};"
            " font-weight: 500;"
            "}",
        )
        self.count_label.setStyleSheet(muted_caption_qss(bold=False))
        if self._empty_state_label is not None:
            self._empty_state_label.setStyleSheet(muted_caption_qss(bold=False))
        for btn in (self._empty_state_primary_btn, self._empty_state_secondary_btn):
            if btn is not None:
                btn.setStyleSheet(button_idle_qss())

    def _refresh_icons_theme_chrome(self) -> None:
        """Reload visible thumbs so dark-theme contrast plates follow theme flips."""
        if not hasattr(self, "icon_list"):
            return
        self._loaded_rows.clear()
        self._schedule_viewport_pixmaps()

    def _refresh_sidebar_filter_hint(self) -> None:
        """Keep the single exclusive-filter caption readable on theme change."""
        hint = getattr(self, "_sidebar_filter_hint", None)
        if hint is None:
            return
        hint.setStyleSheet(muted_caption_qss(bold=False, extra=f"padding: 0px {SPACE_S}px;"))

    def _refresh_variant_view_icons(self) -> None:
        """Update example icons already shown in the View combobox."""
        if not hasattr(self, "variant_view_combo"):
            return
        for index in range(self.variant_view_combo.count()):
            mode = self.variant_view_combo.itemData(index)
            if not isinstance(mode, str):
                continue
            self.variant_view_combo.setItemIcon(index, self._variant_view_mode_icon(mode))

    def _refresh_viewport_pixmaps(self, *, force_families: set[str] | None = None) -> None:
        """Load thumbnails for tiles near the viewport and drop the ones scrolled far away."""
        if not self._grid_entries:
            return
        first, last = self.icon_list.visible_row_span(VIEWPORT_MARGIN_LINES)
        last = min(last, self.icon_list.count() - 1, len(self._grid_entries) - 1)
        deadline = time.monotonic() + VIEWPORT_LOAD_BUDGET_S
        updates: dict[int, QPixmap] = {}
        unfinished = False
        for row in range(first, last + 1):
            entry = self._grid_entries[row]
            if row in self._loaded_rows and (force_families is None or entry.family.id not in force_families):
                continue
            if time.monotonic() >= deadline:
                unfinished = True
                break
            self._loaded_rows.add(row)
            pixmap = self._entry_pixmap(entry)
            if pixmap is not None and not pixmap.isNull():
                updates[row] = pixmap
        self.icon_list.update_row_pixmaps(updates)
        self._evict_offscreen_rows(first, last)
        if unfinished:
            self._viewport_pixmap_timer.start()

    def _resolve_source_file(self, family: object, svg_path: str) -> Path | None:
        if not isinstance(family, IconFamily) or self._repo_root is None:
            return None
        selected = Path(svg_path)
        if selected.is_file() and selected.suffix.casefold() in {".ai", ".pdf", ".eps"}:
            return selected
        featured = family.featured_path(self._repo_root)
        if featured is not None and featured.suffix.casefold() in {".ai", ".pdf", ".eps"}:
            return featured
        config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        ai_root = resolve_external_ai_root(config.get("path_vector_icons_ai"))
        note_dir = self._repo_root / family.folder if family.folder else self._repo_root
        return find_icon_source_file(
            family_id=family.id,
            note_dir=note_dir,
            svg_path=selected if selected.is_file() else None,
            external_ai_root=ai_root,
        )

    def _restore_icon_size_for_folder(self, folder: Path) -> None:
        """Apply the remembered icon size for this library root."""
        size = load_icon_size(folder)
        if size == self.size_slider.value():
            self._icon_size = size
            return
        self.size_slider.blockSignals(True)  # noqa: FBT003
        self.size_slider.setValue(size)
        self.size_slider.blockSignals(False)  # noqa: FBT003
        self._apply_icon_size(size)

    def _restore_or_clear_selection(self, families: list[IconFamily], *, allow_defer: bool = False) -> None:
        """Keep selection if the family is still visible; otherwise select the first tile.

        With `allow_defer` the selection is kept untouched when the family is not rendered yet,
        so a retry after the grid finishes filling can still find it.

        """
        target_id = self._selected_family_id
        if target_id is None and families:
            target_id = families[0].id
        if target_id is None:
            self.variants_panel.clear_variants()
            return
        for family in families:
            if family.id != target_id:
                continue
            self.icon_list.blockSignals(True)  # noqa: FBT003
            selected = self.icon_list.select_family(family.id)
            self.icon_list.blockSignals(False)  # noqa: FBT003
            if selected:
                self._on_family_selected(family, persist=False)
                return
            break
        if allow_defer:
            return
        self._selected_family_id = None
        self.variants_panel.clear_variants()

    def _run_background_icon_keywords(self, *, followup: bool = False) -> None:
        """Refresh AI keywords for note families whose catalog hashes are stale."""
        if self._is_closing or self._catalog is None or self._repo_root is None:
            return
        if self._catalog.kind != "note":
            return
        if self._bg_keywords_batch_runner is not None and self._bg_keywords_batch_runner.is_running:
            return
        if self._keywords_batch_runner is not None and self._keywords_batch_runner.is_running:
            return
        if self._bg_keywords_scan_worker is not None:
            return

        limit = 1 if followup else self._background_icon_keywords_limit()
        self._bg_keywords_scan_followup = followup
        self._start_background_keywords_scan(limit=limit)

    def _schedule_search_filter(self) -> None:
        """Restart debounce so the grid filters after typing pauses."""
        self._search_filter_timer.start()

    def _schedule_viewport_pixmaps(self) -> None:
        self._viewport_pixmap_timer.start()

    def _select_all_categories(self) -> None:
        if self.category_list.currentRow() == 0 and self._current_category is None:
            return
        self._nav_syncing = True
        try:
            self.category_list.setCurrentRow(0)
            self._current_category = None
        finally:
            self._nav_syncing = False

    def _select_all_folders(self) -> None:
        if not self._current_folder and self.folder_tree.currentItem() is self.folder_tree.topLevelItem(0):
            return
        self._nav_syncing = True
        try:
            all_item = self.folder_tree.topLevelItem(0)
            if all_item is not None:
                self.folder_tree.setCurrentItem(all_item)
            self._current_folder = None
        finally:
            self._nav_syncing = False

    def _show_icon_size_reset_menu(self, global_pos: QPoint) -> None:
        if self.size_slider.value() == ICON_SIZE_DEFAULT:
            return
        menu = QMenu(self)
        reset_action = menu.addAction(f"↩️ Reset icon size ({ICON_SIZE_DEFAULT})")
        apply_leading_chrome_icons(menu)
        if menu.exec_(global_pos) is reset_action:
            self._on_reset_icon_size()

    def _show_text_result(self, title: str, text: str) -> None:
        dialog = QDialog(self)
        dialog.setWindowTitle(title)
        dialog.resize(900, 640)
        layout = QVBoxLayout(dialog)
        editor = QPlainTextEdit()
        editor.setReadOnly(True)
        editor.setPlainText(text)
        layout.addWidget(editor)
        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Ok)
        buttons.accepted.connect(dialog.accept)
        layout.addWidget(buttons)
        dialog.exec()

    def _show_vector_report(self, report: object) -> None:
        summary_lines = getattr(report, "summary_lines", None)
        results = getattr(report, "results", [])
        summary = "\n".join(summary_lines) if summary_lines else "Done."
        detail_lines = [item.message for item in results[:ADD_SVGS_RESULT_PREVIEW_LIMIT]]
        if len(results) > ADD_SVGS_RESULT_PREVIEW_LIMIT:
            detail_lines.append(f"… and {len(results) - ADD_SVGS_RESULT_PREVIEW_LIMIT} more")
        detail = "\n".join(detail_lines)
        QMessageBox.information(self, "Vector Icons", f"{summary}\n\n{detail}" if detail else summary)
        self.statusBar().showMessage(summary_lines[0] if summary_lines else "Done")

    @staticmethod
    def _sidebar_panel(title: str, widget: QWidget, *, hint: str | None = None) -> QWidget:
        """Return a labeled sidebar pane for the left vertical splitter."""
        del hint  # Kept for call-site compatibility; exclusivity copy lives above the splitter.
        panel = QWidget()
        layout = QVBoxLayout(panel)
        layout.setContentsMargins(SPACE_S, SPACE_XS, SPACE_XS, SPACE_XS)
        layout.setSpacing(SPACE_XS)
        title_label = QLabel(title)
        title_font = title_label.font()
        title_font.setBold(True)
        title_label.setFont(title_font)
        layout.addWidget(title_label)

        def refresh_sidebar_chrome() -> None:
            palette = palette_for(panel)
            primary = css(mix(palette.window_bg, palette.text_primary))
            title_label.setStyleSheet(f"color: {primary}; font-weight: 600;")

        bind_theme(panel, refresh_sidebar_chrome)
        layout.addWidget(widget, stretch=1)
        return panel

    def _start_background_keywords_batch(self, stale: list[object]) -> None:
        if self._is_closing or self._catalog is None or self._repo_root is None:
            return
        jobs: list[tuple[IconFamily, Path]] = []
        for item in stale:
            if not isinstance(item, IconFamily):
                continue
            icon_path = item.featured_path(self._repo_root)
            if icon_path is None or item.note_path(self._repo_root) is None:
                continue
            jobs.append((item, icon_path))
        if not jobs:
            self._on_background_icon_keywords_failed()
            return

        config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        self.statusBar().showMessage(f"{_BACKGROUND_ICON_KEYWORDS_STATUS} (batch of {len(jobs)})")
        self._bg_keywords_dirty_thumbs.clear()
        self._bg_keywords_batch_runner = KeywordsBatchRunner(
            self,
            app_config=config,
            jobs=jobs,
            on_item_success=self._commit_background_icon_keywords,
            on_finished=self._on_background_keywords_batch_finished,
            silent=True,
            await_item_success=True,
        )
        self._bg_keywords_batch_runner.start()

    def _start_background_keywords_commit(
        self,
        family: IconFamily,
        hash_paths: list[Path],
        *,
        on_done: Callable[[], None],
    ) -> None:
        if self._catalog is None or self._is_closing:
            on_done()
            return
        self._stop_background_keywords_commit()
        self._bg_keywords_commit_done = on_done
        thread = QThread(self)
        worker = KeywordsCatalogCommitWorker(self._catalog, family.id, hash_paths)
        worker.moveToThread(thread)
        worker.succeeded.connect(self._on_background_keywords_commit_succeeded)
        worker.failed.connect(self._on_background_keywords_commit_failed)
        worker.finished.connect(thread.quit)
        worker.finished.connect(worker.deleteLater)
        thread.finished.connect(self._on_background_keywords_commit_finished)
        thread.finished.connect(thread.deleteLater)
        thread.started.connect(worker.run)
        self._bg_keywords_commit_thread = thread
        self._bg_keywords_commit_worker = worker
        thread.start()

    def _start_background_keywords_scan(self, *, limit: int) -> None:
        if self._catalog is None or self._is_closing:
            return
        self._stop_background_keywords_scan()
        self._bg_keywords_scan_generation += 1
        generation = self._bg_keywords_scan_generation
        thread = QThread(self)
        worker = StaleKeywordsScanWorker(self._catalog, limit=limit, generation=generation)
        worker.moveToThread(thread)
        worker.succeeded.connect(self._on_background_keywords_scan_succeeded)
        worker.failed.connect(self._on_background_keywords_scan_failed)
        worker.cancelled.connect(self._on_background_keywords_scan_cancelled)
        worker.finished.connect(thread.quit)
        worker.finished.connect(worker.deleteLater)
        thread.finished.connect(self._on_background_keywords_scan_finished)
        thread.finished.connect(thread.deleteLater)
        thread.started.connect(worker.run)
        self._bg_keywords_scan_thread = thread
        self._bg_keywords_scan_worker = worker
        thread.start()

    def _start_catalog_load(
        self,
        path: Path,
        *,
        remember: bool,
        rebuild: bool,
        allow_empty: bool,
        refresh: bool,
    ) -> None:
        self._stop_thumb_refresh()
        self._stop_grid_fill()
        self._catalog_load_generation += 1
        generation = self._catalog_load_generation
        self._pending_open_remember = remember
        self._pending_catalog_allow_empty = allow_empty
        self._pending_catalog_refresh = refresh
        self._pending_refresh_category = self._current_category if refresh else None
        self._pending_refresh_folder = self._current_folder if refresh else None
        message = "Refreshing catalog…" if refresh else "Opening folder…"
        self._update_load_toast(message)
        self.statusBar().showMessage(message)
        thread = QThread(self)
        worker = CatalogLoadWorker(path, rebuild=rebuild, generation=generation)
        worker.moveToThread(thread)
        thread.started.connect(worker.run)
        worker.succeeded.connect(self._on_catalog_load_succeeded, Qt.ConnectionType.QueuedConnection)
        worker.failed.connect(self._on_catalog_load_failed, Qt.ConnectionType.QueuedConnection)
        worker.cancelled.connect(self._on_catalog_load_cancelled, Qt.ConnectionType.QueuedConnection)
        worker.finished.connect(thread.quit)
        worker.finished.connect(worker.deleteLater)
        thread.finished.connect(self._on_catalog_load_finished)
        thread.finished.connect(thread.deleteLater)
        self._catalog_load_thread = thread
        self._catalog_load_worker = worker
        thread.start()

    def _start_maintenance(self, kind: MaintenanceKind, toast_message: str) -> None:
        if self._repo_root is None or not self._is_note_repo_open():
            QMessageBox.warning(
                self,
                "Vector Icons",
                "Check and beautify work only with a note-folder icons repository.",
            )
            return
        if self._maintenance_thread is not None and self._maintenance_thread.isRunning():
            QMessageBox.information(self, "Vector Icons", "A maintenance job is already running.")
            return
        self._maintenance_kind = kind
        self._maintenance_progress_toast = toast_progress_notification.ToastProgressNotification(
            toast_message,
            total=0,
            parent=self,
        )
        self._maintenance_progress_toast.start_countdown()
        thread = QThread(self)
        worker = RepoMaintenanceWorker(self._repo_root, kind)
        worker.moveToThread(thread)
        thread.started.connect(worker.run)
        worker.progress.connect(self._on_maintenance_progress)
        worker.succeeded.connect(self._on_maintenance_succeeded)
        worker.failed.connect(self._on_maintenance_failed)
        worker.finished.connect(thread.quit)
        worker.finished.connect(worker.deleteLater)
        thread.finished.connect(self._on_maintenance_finished)
        thread.finished.connect(thread.deleteLater)
        self._maintenance_thread = thread
        self._maintenance_worker = worker
        self.statusBar().showMessage(toast_message)
        thread.start()

    def _start_thumb_refresh(self) -> None:
        if self._catalog is None:
            return
        self._stop_thumb_refresh()
        self._thumb_refresh_done = 0
        families = self._visible_families or (
            list(self._catalog.icons) if len(self._catalog.icons) <= LARGE_CATALOG_LIMIT else []
        )
        if not families:
            return
        stale = self._thumb_cache.stale_families(families)
        self._thumb_refresh_total = len(stale)
        if not stale:
            return
        self._update_thumb_status_progress(0, self._thumb_refresh_total)
        self._thumb_thread, self._thumb_worker = start_thumbnail_refresh(
            self._catalog,
            self._thumb_cache,
            families=stale,
            on_progress=self._on_thumb_progress,
            on_finished=self._on_thumb_finished,
        )

    def _stop_background_icon_keywords_timer(self) -> None:
        self._bg_icon_keywords_timer.stop()

    def _stop_background_keywords_batch(self) -> None:
        runner = self._bg_keywords_batch_runner
        if runner is not None and runner.is_running:
            runner.cancel()
        self._bg_keywords_batch_runner = None
        self._bg_keywords_dirty_thumbs.clear()
        self._clear_background_icon_keywords_status()

    def _stop_background_keywords_commit(self) -> None:
        thread = self._bg_keywords_commit_thread
        self._bg_keywords_commit_worker = None
        self._bg_keywords_commit_done = None
        self._bg_keywords_commit_thread = None
        if thread is not None and thread.isRunning():
            thread.wait(3000)

    def _stop_background_keywords_scan(self) -> None:
        self._bg_keywords_scan_generation += 1
        if self._bg_keywords_scan_worker is not None:
            self._bg_keywords_scan_worker.request_cancel()
        thread = self._bg_keywords_scan_thread
        if thread is not None and thread.isRunning():
            thread.wait(3000)
        self._bg_keywords_scan_thread = None
        self._bg_keywords_scan_worker = None
        self._bg_keywords_scan_followup = False

    def _stop_catalog_load(self) -> None:
        self._catalog_load_generation += 1
        if self._catalog_load_worker is not None:
            self._catalog_load_worker.request_cancel()
        thread = self._catalog_load_thread
        if thread is not None and thread.isRunning():
            thread.wait(3000)
        self._catalog_load_thread = None
        self._catalog_load_worker = None
        self._close_load_progress_toast()

    def _stop_grid_fill(self) -> None:
        self._grid_fill_timer.stop()
        self._viewport_pixmap_timer.stop()
        self._pending_grid_entries = []

    def _stop_keywords_batch(self) -> None:
        runner = self._keywords_batch_runner
        if runner is not None and runner.is_running:
            runner.cancel()
        self._keywords_batch_runner = None

    def _stop_maintenance(self) -> None:
        thread = self._maintenance_thread
        if thread is not None and thread.isRunning():
            thread.quit()
            thread.wait(3000)
        self._maintenance_thread = None
        self._maintenance_worker = None
        self._maintenance_kind = None
        self._close_maintenance_progress_toast()

    def _stop_thumb_refresh(self) -> None:
        self._thumb_flush_timer.stop()
        self._thumb_dirty_families = set()
        if self._thumb_worker is not None:
            self._thumb_worker.cancel()
        if self._thumb_thread is not None and self._thumb_thread.isRunning():
            self._thumb_thread.quit()
            self._thumb_thread.wait(3000)
        self._thumb_thread = None
        self._thumb_worker = None
        self._hide_thumb_status_progress()

    def _stop_trademark_update(self) -> None:
        thread = self._trademark_thread
        if thread is not None and thread.isRunning():
            thread.quit()
            thread.wait(3000)
        self._trademark_thread = None
        self._trademark_worker = None
        self._close_trademark_progress_toast()

    def _sync_add_vector_menu_title(self) -> None:
        if not hasattr(self, "_add_vector_action"):
            return
        if self._is_note_repo_open():
            set_action_text_with_lucide_icon(self._add_vector_action, "📥 Add Vector Image…")
            self._add_variants_action.setEnabled(True)
            note_repo = True
        else:
            set_action_text_with_lucide_icon(self._add_vector_action, "📥 Add Vector Images…")
            self._add_variants_action.setEnabled(False)
            note_repo = False
        if hasattr(self, "_check_images_action"):
            self._check_images_action.setEnabled(note_repo)
            self._beautify_optimize_action.setEnabled(note_repo)

    def _sync_empty_state(self) -> None:
        """Show or hide the center empty-state CTA over the icon grid."""
        if self._empty_state is None or self._empty_state_label is None:
            return
        if not hasattr(self, "icon_list"):
            return
        mode, message, primary, secondary = empty_grid_cta(
            has_folder=self._repo_root is not None and self._catalog is not None,
            entry_count=self._grid_total_entries if self._catalog is not None else 0,
            search_query=self.search_edit.text() if hasattr(self, "search_edit") else "",
            has_meta_filter=self._meta_filter is not None,
        )
        self._empty_state_mode = mode
        if mode is None:
            self._empty_state.hide()
            self.icon_list.show()
            return
        self._empty_state_label.setText(message)
        if self._empty_state_primary_btn is not None:
            self._empty_state_primary_btn.setText(primary or "Open folder…")
            self._empty_state_primary_btn.setVisible(bool(primary))
        if self._empty_state_secondary_btn is not None:
            self._empty_state_secondary_btn.setText(secondary or "Clear")
            self._empty_state_secondary_btn.setVisible(bool(secondary))
        self.icon_list.hide()
        self._empty_state.show()

    def _sync_favorite_ids_to_lists(self) -> None:
        ids = set(self._favorite_ids)
        if hasattr(self, "icon_list"):
            self.icon_list.set_favorite_family_ids(ids)
        if hasattr(self, "variants_panel"):
            self.variants_panel.list.set_favorite_family_ids(ids)

    def _sync_folder_combo(self) -> None:
        """Refresh the Folder toolbar combo without clearing when nothing changed."""
        if not hasattr(self, "folder_combo"):
            return
        desired = self._folder_combo_entries()
        current_key = self._folder_combo_current_key()
        selected = -1
        for index, (_label, _raw, key) in enumerate(desired):
            if key == current_key:
                selected = index
                break
        if selected < 0 and desired:
            selected = 0

        if self._folder_combo_matches(desired, selected):
            return

        combo = self.folder_combo
        combo.setUpdatesEnabled(False)
        combo.blockSignals(True)  # noqa: FBT003
        try:
            combo.clear()
            for label, raw, _key in desired:
                combo.addItem(label, raw)
            if selected >= 0:
                combo.setCurrentIndex(selected)
        finally:
            combo.blockSignals(False)  # noqa: FBT003
            combo.setUpdatesEnabled(True)

    def _sync_meta_filter_bar(self) -> None:
        if not hasattr(self, "_meta_filter_bar"):
            return
        if self._meta_filter is None:
            self._meta_filter_bar.hide()
            self._meta_filter_label.clear()
            return
        kind, value = self._meta_filter
        self._meta_filter_label.setText(f"Filter: {meta_filter_label(kind, value)}")
        self._meta_filter_bar.show()

    def _sync_repo_root_to_lists(self) -> None:
        note_features = self._is_note_repo_open()
        if hasattr(self, "icon_list"):
            self.icon_list.set_repo_root(self._repo_root)
            self.icon_list.set_note_repo_features(enabled=note_features)
        if hasattr(self, "variants_panel"):
            self.variants_panel.list.set_repo_root(self._repo_root)
            self.variants_panel.list.set_note_repo_features(enabled=note_features)

    def _sync_sidebar_source(self) -> None:
        if self._meta_filter is not None:
            self._nav_source = None
            return
        if self._current_folder:
            self._nav_source = "folder"
        elif self._current_category:
            self._nav_source = "category"
        else:
            self._nav_source = None

    def _sync_variant_view_combo(self) -> None:
        """Show View modes for the open project, with one example icon per item."""
        if not hasattr(self, "variant_view_combo"):
            return
        families = list(self._catalog.icons) if self._catalog is not None else []
        available = available_variant_view_modes(families)
        examples = view_mode_examples(families, self._repo_root) if self._repo_root is not None and families else {}
        signature = available + tuple(
            f"{mode}:{path}" for mode, (_family, path) in sorted(examples.items(), key=lambda item: item[0])
        )
        if self._variant_view_mode not in available:
            self._variant_view_mode = MODE_FEATURED
        only_featured = available == (MODE_FEATURED,)
        self._variant_view_label.setVisible(not only_featured)
        self.variant_view_combo.setVisible(not only_featured)
        if only_featured:
            self._view_mode_examples = {}
            self._view_combo_signature = signature
            return
        if signature == self._view_combo_signature and self.variant_view_combo.count() == len(available):
            self._refresh_variant_view_icons()
            return
        self._view_mode_examples = examples
        self._view_combo_signature = signature
        labels = dict(VARIANT_VIEW_MODES)
        self.variant_view_combo.setUpdatesEnabled(False)
        self.variant_view_combo.blockSignals(True)  # noqa: FBT003
        try:
            self.variant_view_combo.clear()
            selected = 0
            for mode_id in available:
                self.variant_view_combo.addItem(
                    self._variant_view_mode_icon(mode_id),
                    labels.get(mode_id, mode_id),
                    mode_id,
                )
                if mode_id == self._variant_view_mode:
                    selected = self.variant_view_combo.count() - 1
            self.variant_view_combo.setCurrentIndex(selected)
        finally:
            self.variant_view_combo.blockSignals(False)  # noqa: FBT003
            self.variant_view_combo.setUpdatesEnabled(True)

    def _target_category_for_icon(self, family: IconFamily) -> str | None:
        if is_favorites_category(self._current_category):
            return FAVORITES_CATEGORY
        if self._current_category and self._current_category in family.categories:
            return self._current_category
        return family.categories[0] if family.categories else None

    def _theme_display_pixmap(self, pixmap: QPixmap) -> QPixmap:
        """Return `pixmap`, plating dark artwork when the window is in dark mode."""
        if pixmap.isNull() or not palette_for(self).dark:
            return pixmap
        return ensure_dark_theme_contrast_plate(pixmap)

    def _update_grid_counters(self) -> None:
        loaded = self.icon_list.count()
        total = self._grid_total_entries
        complete = loaded >= total
        shown = str(total) if complete else f"{loaded} of {total}"
        if self._grid_fallback:
            self.count_label.setText(f"{shown} tiles ({self._grid_matched} match, {self._grid_fallback} fallback)")
        elif total == self._grid_total_families:
            self.count_label.setText(f"{shown} icons")
        else:
            self.count_label.setText(f"{shown} tiles · {self._grid_total_families} families")
        catalog_total = len(self._catalog.icons) if self._catalog is not None else 0
        suffix = "" if complete else " — loading…"
        if total == self._grid_total_families:
            status = f"Showing {shown} icons / {catalog_total}{suffix}"
        else:
            status = f"Showing {shown} tiles ({self._grid_total_families} families) / {catalog_total}{suffix}"
        self.statusBar().showMessage(status)

    def _update_load_toast(
        self,
        message: str,
        *,
        done: int = 0,
        total: int = 0,
    ) -> toast_progress_notification.ToastProgressNotification:
        toast = self._load_progress_toast
        if toast is None:
            toast = toast_progress_notification.ToastProgressNotification(
                message,
                total=total,
                parent=self,
                cancellable=True,
            )
            self._load_progress_toast = toast
            toast.cancel_requested.connect(self._on_cancel_catalog_load)
            toast.start_countdown()
        else:
            toast.message = message
        toast.set_progress(done, total)
        toast.pump_events()
        return toast

    def _update_thumb_status_progress(self, done: int, total: int) -> None:
        self._thumb_status_bar.setRange(0, max(1, total))
        self._thumb_status_bar.setValue(min(max(done, 0), max(total, 1)))
        self._thumb_status_label.show()
        self._thumb_status_bar.show()

    @staticmethod
    def _variant_thumb_size(icon_size: int) -> int:
        return max(ICON_SIZE_MIN, min(icon_size, (icon_size * 3) // 4 or icon_size))

    def _variant_view_mode_icon(self, mode_id: str) -> QIcon:
        """Return the example thumbnail for one View combobox item."""
        example = self._view_mode_examples.get(mode_id)
        if example is None:
            return QIcon()
        family, path = example
        pixmap = self._preview_pixmap_for_path(family, path)
        if pixmap is None or pixmap.isNull():
            return QIcon(self._placeholder)
        return QIcon(
            pixmap.scaled(
                VIEW_COMBO_ICON_SIZE,
                VIEW_COMBO_ICON_SIZE,
                Qt.AspectRatioMode.KeepAspectRatio,
                Qt.TransformationMode.SmoothTransformation,
            ),
        )

    def _warn_source_not_found(self, family: object, svg_path: str) -> None:
        if not isinstance(family, IconFamily) or self._repo_root is None:
            QMessageBox.warning(self, "Vector Icons", "Source file not found.")
            return
        config: dict[str, Any] = h.dev.config_load(get_config_path_str())
        ai_root = resolve_external_ai_root(config.get("path_vector_icons_ai"))
        note_dir = self._repo_root / family.folder
        stems = ", ".join(candidate_source_stems(family.id, Path(svg_path)))
        dirs = "\n".join(f"  - {path}" for path in source_search_directories(note_dir, ai_root)) or "  —"
        hint = ""
        if ai_root is None:
            hint = (
                "\n\nSet `path_vector_icons_ai` in config.json (for example Harrix-Vector-Icons-ai or its src folder)."
            )
        QMessageBox.warning(
            self,
            "Vector Icons",
            f"Source file not found for `{family.id}`.\n\nTried stems: {stems}\nSearch folders:\n{dirs}{hint}",
        )

    def _wire_icon_list_actions(self, icon_list: DraggableIconList, *, main_grid: bool = False) -> None:
        icon_list.reveal_requested.connect(self._on_reveal_in_explorer)
        icon_list.details_requested.connect(self._on_icon_details)
        icon_list.copy_requested.connect(self._on_copy_svg)
        icon_list.copy_files_requested.connect(self._on_copy_files)
        icon_list.copy_contents_requested.connect(self._on_copy_contents)
        icon_list.copy_filename_requested.connect(self._on_copy_filename)
        icon_list.copy_path_requested.connect(self._on_copy_path)
        icon_list.copy_current_folder_path_requested.connect(self._on_copy_current_folder_path)
        icon_list.reveal_current_folder_requested.connect(self._on_reveal_current_folder)
        icon_list.open_note_requested.connect(self._on_open_note_in_editor)
        icon_list.edit_keywords_requested.connect(self._on_edit_keywords)
        icon_list.batch_keywords_ai_requested.connect(self._on_batch_keywords_ai)
        icon_list.batch_favorites_requested.connect(self._on_batch_favorites)
        icon_list.set_category_icon_requested.connect(self._on_set_as_category_icon)
        icon_list.favorite_toggled.connect(self._on_favorite_toggled)
        icon_list.license_requested.connect(self._on_open_license)
        icon_list.toggle_trademark_requested.connect(self._on_toggle_trademark)
        icon_list.reveal_source_requested.connect(self._on_reveal_source)
        icon_list.open_source_requested.connect(self._on_open_source)
        icon_list.open_default_requested.connect(self._on_open_with_default_program)
        icon_list.open_illustrator_requested.connect(self._on_open_in_illustrator)
        icon_list.delete_requested.connect(self._on_delete_icon)
        if main_grid:
            icon_list.delete_selected_requested.connect(self._on_delete_selected)
            icon_list.favorite_selected_requested.connect(self._on_favorite_selected)
        icon_list.paste_requested.connect(self._on_paste_vectors)
        icon_list.optimize_svgs_requested.connect(self._on_optimize_svgs)
        icon_list.refresh_variants_requested.connect(self._on_refresh_variants)
        icon_list.refresh_icons_requested.connect(self._on_refresh_catalog)
        icon_list.icon_size_delta_requested.connect(self._on_icon_size_delta)
        icon_list.reset_icon_size_requested.connect(self._on_reset_icon_size)
        icon_list.show_numbers_toggled.connect(self._on_show_numbers_toggled)
        icon_list.sort_mode_requested.connect(self._on_sort_mode_requested)
        icon_list.sort_reverse_toggled.connect(self._on_sort_reverse_toggled)
        icon_list.preview_requested.connect(
            lambda path, source=icon_list: self._on_preview_icon(path, source),
        )
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, *, hide_on_close: bool = False) -> None
```

Build the browser UI and load catalog from config path.

<details>
<summary>Code:</summary>

```python
def __init__(self, *, hide_on_close: bool = False) -> None:
        super().__init__()
        self.setWindowTitle("Vector Icons")
        apply_window_icon(self)
        self._init_hide_on_close(hide_on_close=hide_on_close)

        self._icon_size = load_icon_size()
        self._show_numbers = load_show_numbers()
        self._grid_sort_mode = load_grid_sort_mode()
        self._grid_sort_reverse = load_grid_sort_reverse()
        self._meta_filter: tuple[str, str] | None = None
        self._icon_details_dialog: KeyValueTableDialog | None = None
        self._clipboard_stage: TemporaryDirectory[str] | None = None
        self._paste_stage: TemporaryDirectory[str] | None = None
        self._catalog: IconCatalog | None = None
        self._repo_root: Path | None = None
        self._thumb_cache = ThumbnailCache(size=DEFAULT_THUMB_SIZE)
        self._pixmaps: dict[str, QPixmap] = {}
        self._placeholder = placeholder_pixmap(self._icon_size)
        self._thumb_thread = None
        self._thumb_worker = None
        self._current_category: str | None = None
        self._current_folder: str | None = None
        self._nav_source: Literal["folder", "category"] | None = None
        self._nav_syncing = False
        self._selected_family_id: str | None = None
        self._category_icons = load_category_icons()
        self._favorite_ids: list[str] = []
        self._default_category_family_ids: dict[str, str] = {}
        saved_view = load_variant_view_mode()
        self._variant_view_mode = saved_view if saved_view in VARIANT_VIEW_MODE_IDS else MODE_FEATURED
        self._variant_pixmaps: dict[str, QPixmap] = {}
        self._view_mode_examples: dict[str, tuple[IconFamily, Path]] = {}
        self._view_combo_signature: tuple[str, ...] = ()
        self._load_progress_toast: toast_progress_notification.ToastProgressNotification | None = None
        self._main_splitter: QSplitter | None = None
        self._left_splitter: QSplitter | None = None
        self._empty_state: QWidget | None = None
        self._empty_state_label: QLabel | None = None
        self._empty_state_primary_btn: QPushButton | None = None
        self._empty_state_secondary_btn: QPushButton | None = None
        self._empty_state_mode: str | None = None
        self._catalog_load_thread: QThread | None = None
        self._catalog_load_worker: CatalogLoadWorker | None = None
        self._catalog_load_generation = 0
        self._pending_open_remember = False
        self._pending_catalog_refresh = False
        self._pending_catalog_allow_empty = False
        self._pending_refresh_category: str | None = None
        self._pending_refresh_folder: str | None = None
        self._visible_families: list[IconFamily] = []
        self._trademark_progress_toast: toast_progress_notification.ToastProgressNotification | None = None
        self._trademark_thread: QThread | None = None
        self._trademark_worker: TrademarkUpdateWorker | None = None
        self._maintenance_progress_toast: toast_progress_notification.ToastProgressNotification | None = None
        self._maintenance_thread: QThread | None = None
        self._maintenance_worker: RepoMaintenanceWorker | None = None
        self._maintenance_kind: MaintenanceKind | None = None
        self._keywords_batch_runner: KeywordsBatchRunner | None = None
        self._bg_keywords_batch_runner: KeywordsBatchRunner | None = None
        self._bg_keywords_dirty_thumbs: set[str] = set()
        self._bg_keywords_scan_thread: QThread | None = None
        self._bg_keywords_scan_worker: StaleKeywordsScanWorker | None = None
        self._bg_keywords_scan_generation = 0
        self._bg_keywords_scan_followup = False
        self._bg_keywords_commit_thread: QThread | None = None
        self._bg_keywords_commit_worker: KeywordsCatalogCommitWorker | None = None
        self._bg_keywords_commit_done: Callable[[], None] | None = None
        self._bg_keywords_last_batch_updated = 0
        self._bg_keywords_last_batch_failed = 0
        self._bg_icon_keywords_timer = QTimer(self)
        self._bg_icon_keywords_timer.setSingleShot(True)
        self._bg_icon_keywords_timer.timeout.connect(self._on_background_icon_keywords_timer)
        self._is_closing = False
        self._thumb_refresh_done = 0
        self._thumb_refresh_total = 0
        self._thumb_dirty_families: set[str] = set()
        self._thumb_flush_timer = QTimer(self)
        self._thumb_flush_timer.setSingleShot(True)
        self._thumb_flush_timer.setInterval(THUMB_UPDATE_FLUSH_MS)
        self._thumb_flush_timer.timeout.connect(self._flush_thumb_updates)
        self._grid_entries: list[GridEntry] = []
        self._pending_grid_entries: list[GridEntry] = []
        self._loaded_rows: set[int] = set()
        self._viewport_pixmap_timer = QTimer(self)
        self._viewport_pixmap_timer.setSingleShot(True)
        self._viewport_pixmap_timer.setInterval(0)
        self._viewport_pixmap_timer.timeout.connect(self._refresh_viewport_pixmaps)
        self._visible_family_ids: set[str] = set()
        self._grid_total_entries = 0
        self._grid_total_families = 0
        self._grid_matched = 0
        self._grid_fallback = 0
        self._grid_fill_timer = QTimer(self)
        self._grid_fill_timer.setInterval(15)
        self._grid_fill_timer.timeout.connect(self._fill_next_grid_chunk)
        self._icon_size_save_timer = QTimer(self)
        self._icon_size_save_timer.setSingleShot(True)
        self._icon_size_save_timer.setInterval(300)
        self._icon_size_save_timer.timeout.connect(self._persist_icon_size)
        self._icon_size_pixmap_timer = QTimer(self)
        self._icon_size_pixmap_timer.setSingleShot(True)
        self._icon_size_pixmap_timer.setInterval(120)
        self._icon_size_pixmap_timer.timeout.connect(self._refresh_after_icon_size_change)
        self._search_filter_timer = QTimer(self)
        self._search_filter_timer.setSingleShot(True)
        self._search_filter_timer.setInterval(SEARCH_DEBOUNCE_MS)
        self._search_filter_timer.timeout.connect(self._apply_filters)

        self._build_ui()
        self._load_from_config()
        self._setup_window_size_and_position()
        QTimer.singleShot(0, self._finish_window_initialization)
```

</details>

### ⚙️ Method `closeEvent`

```python
def closeEvent(self, event: QCloseEvent) -> None
```

Stop background work and optionally hide instead of closing.

<details>
<summary>Code:</summary>

```python
def closeEvent(self, event: QCloseEvent) -> None:  # noqa: N802
        self._search_filter_timer.stop()
        self._icon_size_pixmap_timer.stop()
        self._persist_icon_size()
        self._persist_layout_settings()
        if self._hide_instead_of_close(event):
            return
        self._is_closing = True
        self._stop_background_icon_keywords_timer()
        self._stop_background_keywords_batch()
        self._stop_background_keywords_scan()
        self._stop_background_keywords_commit()
        self._stop_grid_fill()
        self._stop_catalog_load()
        self._stop_trademark_update()
        self._stop_maintenance()
        self._stop_keywords_batch()
        self._stop_thumb_refresh()
        self._clear_clipboard_stage()
        self._clear_paste_stage()
        super().closeEvent(event)
```

</details>

### ⚙️ Method `keyboard_shortcut_help_entries`

```python
def keyboard_shortcut_help_entries(self) -> list[ShortcutHelpEntry]
```

Return Vector Icons shortcuts for Help → Keyboard shortcuts.

<details>
<summary>Code:</summary>

```python
def keyboard_shortcut_help_entries(self) -> list[ShortcutHelpEntry]:
        return merge_shortcut_help(
            collect_documented_shortcuts(self),
            [
                ShortcutHelpEntry("Ctrl+C", "Copy selected icon file(s) to the clipboard", "Grid"),
                ShortcutHelpEntry("Ctrl+V", "Paste SVG/AI/PDF/EPS files or SVG text into the open folder", "Grid"),
                ShortcutHelpEntry("Delete", "Delete selected icons", "Grid"),
                ShortcutHelpEntry("Ctrl+D", "Toggle favorites for selected icons", "Grid"),
                ShortcutHelpEntry("Ctrl+Shift+F", "Toggle favorites for selected icons", "Grid"),
                ShortcutHelpEntry("F1", "Show this keyboard shortcuts help", "Help"),
            ],
        )
```

</details>

### ⚙️ Method `nativeEvent`

```python
def nativeEvent(self, event_type, message) -> tuple[bool, int]
```

Drag, resize, and size the client area for the custom caption bar.

<details>
<summary>Code:</summary>

```python
def nativeEvent(self, event_type, message) -> tuple[bool, int]:  # noqa: ANN001, N802
        handled = try_handle_win11_caption_native_event(self, event_type, message)
        if handled is not None:
            return handled
        return cast("tuple[bool, int]", super().nativeEvent(event_type, message))
```

</details>

## 🔧 Function `empty_grid_cta`

```python
def empty_grid_cta(*, has_folder: bool, entry_count: int, search_query: str, has_meta_filter: bool) -> tuple[str | None, str, str | None, str | None]
```

Return empty-state `(mode, message, primary_label, secondary_label)`.

`mode` is `None` when the grid should show tiles instead of the placeholder.

<details>
<summary>Code:</summary>

```python
def empty_grid_cta(
    *,
    has_folder: bool,
    entry_count: int,
    search_query: str,
    has_meta_filter: bool,
) -> tuple[str | None, str, str | None, str | None]:
    if not has_folder:
        return (
            "no_folder",
            "No icons folder is open.\nUse File → Open folder… or configure path_vector_icons.",
            "Open folder…",
            None,
        )
    if entry_count > 0:
        return (None, "", None, None)
    if search_query.strip() and has_meta_filter:
        return (
            "no_search",
            "No icons match the current search and meta filter.",
            "Clear search",
            "Clear all filters",
        )
    if search_query.strip():
        return (
            "no_search",
            "No icons match the current search.",
            "Clear search",
            None,
        )
    if has_meta_filter:
        return (
            "no_meta",
            "No icons match the current meta filter.",
            "Clear filter",
            None,
        )
    return (
        "no_icons",
        "No icons in this view.\nTry another folder or category, or add vector images.",
        None,
        None,
    )
```

</details>

## 🔧 Function `main`

```python
def main() -> None
```

Run the Vector Icons app standalone.

<details>
<summary>Code:</summary>

```python
def main() -> None:
    run_app_main(MainWindow, set_tab_index_zero=False)
```

</details>
