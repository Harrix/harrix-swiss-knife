---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `dialog.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `SnippetsDialog`](#%EF%B8%8F-class-snippetsdialog)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `allow_destroy`](#%EF%B8%8F-method-allow_destroy)
  - [⚙️ Method `closeEvent`](#%EF%B8%8F-method-closeevent)
  - [⚙️ Method `dispose_instance (classmethod)`](#%EF%B8%8F-method-dispose_instance-classmethod)
  - [⚙️ Method `eventFilter`](#%EF%B8%8F-method-eventfilter)
  - [⚙️ Method `focusNextPrevChild`](#%EF%B8%8F-method-focusnextprevchild)
  - [⚙️ Method `hide`](#%EF%B8%8F-method-hide)
  - [⚙️ Method `keyPressEvent`](#%EF%B8%8F-method-keypressevent)
  - [⚙️ Method `mouseMoveEvent`](#%EF%B8%8F-method-mousemoveevent)
  - [⚙️ Method `mousePressEvent`](#%EF%B8%8F-method-mousepressevent)
  - [⚙️ Method `mouseReleaseEvent`](#%EF%B8%8F-method-mousereleaseevent)
  - [⚙️ Method `nativeEvent`](#%EF%B8%8F-method-nativeevent)
  - [⚙️ Method `present`](#%EF%B8%8F-method-present)
  - [⚙️ Method `reload_all`](#%EF%B8%8F-method-reload_all)
  - [⚙️ Method `toggle (classmethod)`](#%EF%B8%8F-method-toggle-classmethod)

</details>

## 🏛️ Class `SnippetsDialog`

```python
class SnippetsDialog(QDialog)
```

Resizable always-on-top window for quick text paste.

<details>
<summary>Code:</summary>

```python
class SnippetsDialog(QDialog):

    _instance: ClassVar[SnippetsDialog | None] = None

    def __init__(self, parent: QWidget | None = None) -> None:
        """Build the overlay and open the snippets database."""
        super().__init__(parent)
        self._default_parent = parent
        self.setModal(False)
        self.setWindowModality(Qt.WindowModality.NonModal)
        self.setWindowTitle("Quick paste")
        apply_window_icon(self)
        self.setWindowFlags(_overlay_window_flags())
        self.setMinimumSize(_OVERLAY_MIN_SIZE)
        self.resize(_OVERLAY_DEFAULT_SIZE)
        self._dragging = False
        self._drag_position = QPoint()
        self._saved_clipboard = None
        self.db_manager: database_manager.DatabaseManager | None = None
        self._app_config: dict[str, Any] = {}
        self._bothub_state = BothubRequestState()
        self._ai_request_in_progress = False
        self._win11_caption = False
        self._close_button: QPushButton | None = None
        self._allow_destroy = False

        self.setObjectName("snippetsDialog")
        self.setAttribute(Qt.WidgetAttribute.WA_StyledBackground, on=True)
        self.setAttribute(Qt.WidgetAttribute.WA_AlwaysShowToolTips, on=True)
        self.setProperty(OVERLAY_CAPTION_PROPERTY, True)  # noqa: FBT003

        self._active_zone: ZoneName = ZONE_PHRASE
        self._zone_input_text = dict.fromkeys(ZONES, "")
        self._syncing_input = False
        self._input = QLineEdit(self)

        self._layout = QVBoxLayout(self)
        self._layout.setContentsMargins(0, 0, 0, 0)
        self._layout.setSpacing(0)

        menu_button = self._build_menu_button()
        install_fluent_app_window(self)
        bind_theme(self, self._refresh_overlay_theme)
        self._build_shared_input()
        self._build_body()
        self.tabWidget = self._page_tabs
        self._win11_caption = install_win11_caption(self, trailing_widgets=[menu_button])
        if not self._win11_caption:
            self._build_fallback_header(menu_button)
        self._layout.addWidget(self._page_tabs, stretch=1)
        self._build_resize_row()
        self._refresh_overlay_theme()
        self.setMouseTracking(True)
        self._init_database()
        self.reload_all()
        install_documented_shortcut(
            self,
            QKeySequence.StandardKey.HelpContents,
            self._show_keyboard_shortcuts,
            description="Show keyboard shortcuts help",
            category="Help",
        )

    def allow_destroy(self) -> None:
        """Allow the next close to destroy this overlay instead of hiding it."""
        self._allow_destroy = True

    def closeEvent(self, event: QCloseEvent) -> None:  # noqa: N802
        """Hide the overlay instead of destroying it, unless disposing the singleton."""
        if self._allow_destroy:
            event.accept()
            super().closeEvent(event)
            return
        event.ignore()
        self.hide()

    @classmethod
    def dispose_instance(cls) -> None:
        """Destroy the singleton through Qt before application shutdown."""
        dialog = cls._instance
        cls._instance = None
        if dialog is None or not isValid(dialog):
            return
        dialog.allow_destroy()
        dialog.hide()
        dialog.close()
        dialog.deleteLater()

    def eventFilter(self, watched: QObject, event: QEvent) -> bool:  # noqa: N802
        """Start window drag from the title, and navigate from the shared input."""
        if watched is self._input:
            if event.type() == QEvent.Type.KeyPress and isinstance(event, QKeyEvent):
                if event.key() in {Qt.Key.Key_Down, Qt.Key.Key_Up}:
                    if self._active_panel().move_visible(1 if event.key() == Qt.Key.Key_Down else -1):
                        self._show_current_value_in_input()
                    return True
                if event.key() in {Qt.Key.Key_Return, Qt.Key.Key_Enter}:
                    self._active_panel().activate_current_or_first()
                    return True
            return super().eventFilter(watched, event)
        if self._win11_caption:
            return super().eventFilter(watched, event)
        return self._handle_title_drag(watched, event)

    def focusNextPrevChild(self, next: bool) -> bool:  # noqa: A002, FBT001, N802
        """Cycle Tab between phrases, emoji, symbols, and colors in the shared input."""
        if self._page_tabs.currentIndex() == self._scripts_tab_index:
            return super().focusNextPrevChild(next)
        index = ZONES.index(self._active_zone)
        index = (index + (1 if next else -1)) % len(ZONES)
        self._activate_zone(ZONES[index])
        return True

    def hide(self) -> None:
        """Hide the overlay and detach from any modal parent."""
        super().hide()
        self._detach_modal_parent()

    def keyPressEvent(self, event: QKeyEvent) -> None:  # noqa: N802
        """Hide the overlay on Escape."""
        if event.key() == Qt.Key.Key_Escape:
            self.hide()
            event.accept()
            return
        super().keyPressEvent(event)

    def mouseMoveEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Move the overlay while dragging from the background."""
        if event.buttons() & Qt.MouseButton.LeftButton and self._dragging:
            self._move_drag(event.globalPosition().toPoint())
            event.accept()
            return
        super().mouseMoveEvent(event)

    def mousePressEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Start dragging from empty chrome."""
        if event.button() == Qt.MouseButton.LeftButton:
            self._start_drag(event.globalPosition().toPoint())
            event.accept()
            return
        super().mousePressEvent(event)

    def mouseReleaseEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        """Stop dragging the overlay."""
        if event.button() == Qt.MouseButton.LeftButton and self._dragging:
            self._end_drag()
            event.accept()
            return
        super().mouseReleaseEvent(event)

    def nativeEvent(self, event_type, message) -> tuple[bool, int]:  # noqa: ANN001, N802
        """Allow caption drag and edge resize for this frameless window on Windows."""
        caption = try_handle_win11_caption_native_event(self, event_type, message)
        if caption is not None:
            return caption
        handled = try_handle_frameless_resize_native_event(self, event_type, message)
        if handled is not None:
            return handled
        return cast("tuple[bool, int]", super().nativeEvent(event_type, message))

    def present(self) -> None:
        """Show the overlay and focus the shared input on phrases."""
        self.reload_all()
        self._scripts.clear()
        self._page_tabs.setCurrentIndex(0)
        self._zone_input_text = dict.fromkeys(ZONES, "")
        for panel in self._panels.values():
            panel.reset_keyboard_session()
            panel.clear_filter()
        self._emoji.clear_ai_candidates()
        self._retarget_to_active_modal_parent()
        self._center_on_screen()
        self.show()
        self.raise_()
        self.activateWindow()
        self._activate_zone(ZONE_PHRASE, select_item=False)
        self._update_ai_pick_button()

    def reload_all(self) -> None:
        """Reload every zone from the database."""
        if self.db_manager is None:
            return
        for zone, panel in self._panels.items():
            self._reload_zone(zone, panel)

    @classmethod
    def toggle(cls, parent: QWidget | None = None) -> None:
        """Show or hide the singleton overlay."""
        if cls._instance is not None and isValid(cls._instance):
            if cls._instance.isVisible():
                cls._instance.hide()
                return
            cls._instance.present()
            return
        dialog = cls(parent)
        cls._instance = dialog
        dialog.present()

    def _activate_zone(self, zone: ZoneName, *, select_item: bool = True) -> None:
        """Switch the shared input to `zone` and show that zone's current value."""
        previous = self._active_zone
        if previous != zone:
            self._zone_input_text[previous] = ""
            self._panels[previous].clear_filter()
        self._active_zone = zone
        self._input.setPlaceholderText(_ZONE_TITLES[zone])
        panel = self._panels[zone]
        if select_item:
            panel.prepare_keyboard_focus()
        stored = self._zone_input_text[zone]
        if stored:
            self._set_input_text(stored)
            self._input.setCursorPosition(len(stored))
        elif select_item:
            self._show_current_value_in_input()
        else:
            self._set_input_text("")
        self._input.setFocus()

    def _active_panel(self) -> ZonePanel:
        """Return the zone panel that the shared input currently filters."""
        return self._panels[self._active_zone]

    def _add_ai_emoji(self, emoji: str) -> None:
        if self.db_manager is None or not emoji.strip():
            return
        if self.db_manager.has_item_value(ZONE_EMOJI, emoji):
            self._refresh_ai_candidates()
            return
        self.db_manager.add_item(ZONE_EMOJI, emoji, "")
        self._reload_zone(ZONE_EMOJI, self._emoji)
        self._refresh_ai_candidates()

    def _add_filter_phrase(self, value: str) -> None:
        """Insert the shared-input phrase when it is missing from the phrases zone."""
        text = value.strip()
        if not text or self.db_manager is None:
            return
        if self.db_manager.has_item_value(ZONE_PHRASE, text):
            self._warn_duplicate(ZONE_PHRASE, text)
            return
        self.db_manager.add_item(ZONE_PHRASE, text, "")
        self._reload_zone(ZONE_PHRASE, self._phrases)

    def _add_item(self, zone: str) -> None:
        dialog = ItemEditDialog(self, title=f"Add {_ZONE_TITLES[zone].lower()}", zone=zone)
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        value, hint = dialog.values()
        if not value or self.db_manager is None:
            return
        if self.db_manager.has_item_value(zone, value):
            self._warn_duplicate(zone, value)
            return
        self.db_manager.add_item(zone, value, hint)
        self._reload_zone(zone, self._panels[zone])

    def _add_many(self, zone: str) -> None:
        dialog = TextInputDialog(
            self,
            title=f"Add many {_ZONE_TITLES[zone].lower()}",
            description="One item per line. Symbols and colors use `value | hint`.",
            placeholder="Item",
            min_height=320,
        )
        apply_mono_font(dialog.text_edit)
        if dialog.exec() != QDialog.DialogCode.Accepted or self.db_manager is None:
            return
        items = parse_bulk_lines(dialog.get_text() or "", zone)
        if not items:
            return
        existing = [item.value for item in self.db_manager.list_items(zone)]
        new_items, duplicates = filter_new_snippet_items(zone, items, existing)
        if duplicates:
            self._warn_duplicates(zone, duplicates)
        if not new_items:
            return
        self.db_manager.add_items(zone, new_items)
        self._reload_zone(zone, self._panels[zone])

    def _build_body(self) -> None:
        self._phrases = ZonePanel(self, zone=ZONE_PHRASE, title=_ZONE_TITLES[ZONE_PHRASE])
        self._emoji = ZonePanel(self, zone=ZONE_EMOJI, title=_ZONE_TITLES[ZONE_EMOJI])
        self._symbols = ZonePanel(self, zone=ZONE_SYMBOL, title=_ZONE_TITLES[ZONE_SYMBOL])
        self._colors = ZonePanel(self, zone=ZONE_COLOR, title=_ZONE_TITLES[ZONE_COLOR])
        self._panels = {
            ZONE_PHRASE: self._phrases,
            ZONE_EMOJI: self._emoji,
            ZONE_SYMBOL: self._symbols,
            ZONE_COLOR: self._colors,
        }
        for panel in self._panels.values():
            panel.item_activated.connect(self._paste_item)
            panel.add_requested.connect(lambda zone_panel=panel: self._add_item(zone_panel.zone))
            panel.add_many_requested.connect(lambda zone_panel=panel: self._add_many(zone_panel.zone))
            panel.edit_requested.connect(self._edit_item)
            panel.edit_all_requested.connect(lambda zone_panel=panel: self._edit_all(zone_panel.zone))
            panel.delete_requested.connect(self._delete_item)
            panel.sort_requested.connect(lambda mode, zone_panel=panel: self._sort_zone(zone_panel.zone, mode))
        self._phrases.add_filter_requested.connect(self._add_filter_phrase)
        self._emoji.ai_pick_requested.connect(self._suggest_emoji_with_ai)
        self._emoji.ai_add_requested.connect(self._add_ai_emoji)
        self._emoji.ai_paste_requested.connect(self._paste_ai_emoji)
        self._emoji.ai_dismiss_requested.connect(self._update_ai_pick_button)

        right_split = FluentSplitter(Qt.Orientation.Vertical, self)
        right_split.addWidget(self._emoji)
        right_split.addWidget(self._symbols)
        right_split.setStretchFactor(0, _EMOJI_SPLIT_RATIO)
        right_split.setStretchFactor(1, _SYMBOL_SPLIT_RATIO)
        right_split.setSizes(
            [_EMOJI_SPLIT_RATIO * _EMOJI_SYMBOL_SPLIT_UNIT, _SYMBOL_SPLIT_RATIO * _EMOJI_SYMBOL_SPLIT_UNIT],
        )

        columns = FluentSplitter(Qt.Orientation.Horizontal, self)
        columns.addWidget(self._phrases)
        columns.addWidget(right_split)
        columns.addWidget(self._colors)
        columns.setStretchFactor(0, 2)
        columns.setStretchFactor(1, 2)
        columns.setStretchFactor(2, 2)

        snippets_page = QWidget(self)
        snippets_layout = QVBoxLayout(snippets_page)
        snippets_layout.setContentsMargins(SPACE_L, SPACE_M, SPACE_L, SPACE_L)
        snippets_layout.setSpacing(SPACE_M)
        snippets_layout.addWidget(self._input)
        snippets_layout.addWidget(columns, stretch=1)

        self._scripts = ScriptsPanel(self)
        self._scripts.add_requested.connect(self._paste_scripts)
        scripts_page = QWidget(self)
        scripts_page.setObjectName("scriptsPage")
        scripts_page.setAutoFillBackground(False)
        scripts_layout = QVBoxLayout(scripts_page)
        scripts_layout.setContentsMargins(SPACE_L, SPACE_M, SPACE_L, SPACE_L)
        scripts_layout.setSpacing(SPACE_M)
        scripts_layout.addWidget(self._scripts)

        self._page_tabs = QTabWidget(self)
        self._page_tabs.setObjectName("tabWidget")
        self._page_tabs.setDocumentMode(True)
        self._page_tabs.addTab(snippets_page, "Snippets")
        self._page_tabs.addTab(scripts_page, "Scripts")
        self._page_tabs.currentChanged.connect(self._on_page_changed)
        self._scripts_tab_index = 1

    def _build_fallback_header(self, menu_button: FluentToolButton) -> None:
        """Build a simple title row when Win11 caption is unavailable."""
        title = QLabel("Quick paste")
        title_font = QFont(title.font())
        grow_qfont(title_font)
        title_font.setBold(True)
        title.setFont(title_font)
        title.setCursor(Qt.CursorShape.OpenHandCursor)
        title.installEventFilter(self)

        close_button = QPushButton("")
        close_button.setFixedSize(28, 28)
        close_button.setFlat(True)
        close_button.setFocusPolicy(Qt.FocusPolicy.ClickFocus)
        close_button.setToolTip("Close")
        close_button.setCursor(Qt.CursorShape.PointingHandCursor)
        apply_lucide_button_icon(close_button, CLOSE_BUTTON_ICON, icon_size=18)
        close_button.clicked.connect(self.hide)
        self._close_button = close_button

        header_spacer = QWidget(self)
        header_spacer.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Preferred)
        header_spacer.setCursor(Qt.CursorShape.OpenHandCursor)
        header_spacer.installEventFilter(self)

        header_host = QWidget(self)
        header = QHBoxLayout(header_host)
        header.setContentsMargins(SPACE_L, SPACE_M, SPACE_L, 0)
        header.setSpacing(SPACE_M)
        header.addWidget(menu_button)
        header.addWidget(title)
        header.addWidget(header_spacer, stretch=1)
        header.addWidget(close_button)
        self._layout.insertWidget(0, header_host)

    def _build_menu_button(self) -> FluentToolButton:
        header_menu = FluentMenu("", self)
        header_menu.aboutToShow.connect(self._fill_header_menu)
        menu_button = FluentToolButton("", self, icon="menu", menu=header_menu)
        menu_button.setObjectName("snippetsMenuButton")
        menu_button.setFixedSize(CAPTION_BUTTON_HEIGHT, CAPTION_BUTTON_HEIGHT)
        menu_button.setFocusPolicy(Qt.FocusPolicy.ClickFocus)
        menu_button.setToolTip("Menu")
        menu_button.setAccessibleName("Menu")
        self._menu_button = menu_button
        self._header_menu = header_menu
        return menu_button

    def _build_resize_row(self) -> None:
        footer = QWidget(self)
        resize_row = QHBoxLayout(footer)
        resize_row.setContentsMargins(SPACE_L, 0, SPACE_L, SPACE_M)
        resize_row.setSpacing(0)
        resize_row.addStretch()
        resize_row.addWidget(QSizeGrip(footer), alignment=Qt.AlignmentFlag.AlignRight)
        self._layout.addWidget(footer)

    def _build_shared_input(self) -> None:
        self._input.setPlaceholderText(_ZONE_TITLES[ZONE_PHRASE])
        install_line_edit_search_chrome(self._input, clear_tooltip="Clear")
        self._input.textChanged.connect(self._on_input_text_changed)
        self._input.installEventFilter(self)
        style_overlay_line_edit(self._input)

    def _center_on_screen(self) -> None:
        center_widget_on_available_screen(self)

    def _delete_item(self, snippet: SnippetItem) -> None:
        reply = message_box.question(
            self,
            "Confirm Delete",
            f"Delete '{snippet.value}'?",
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )
        if reply != QMessageBox.StandardButton.Yes or self.db_manager is None:
            return
        self.db_manager.delete_item(snippet.item_id)
        self._reload_zone(snippet.zone, self._panels[snippet.zone])

    def _detach_modal_parent(self) -> None:
        """Restore the default parent so the singleton outlives closed modals."""
        if self.parentWidget() is self._default_parent:
            return
        self.setParent(self._default_parent, _overlay_window_flags())
        self.setModal(False)
        self.setWindowModality(Qt.WindowModality.NonModal)

    def _edit_all(self, zone: str) -> None:
        if self.db_manager is None:
            return
        items = self.db_manager.list_items(zone)
        dialog = TextInputDialog(
            self,
            title=f"Edit {_ZONE_TITLES[zone].lower()}",
            description="One item per line. Symbols and colors use `value | hint`.",
            initial_text=serialize_items(items, zone),
            min_height=400,
        )
        apply_mono_font(dialog.text_edit)
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        parsed = parse_bulk_lines(dialog.get_text() or "", zone)
        unique_items, duplicates = filter_new_snippet_items(zone, parsed, [])
        if duplicates:
            self._warn_duplicates(zone, duplicates)
        self.db_manager.replace_zone_items(zone, unique_items)
        self._reload_zone(zone, self._panels[zone])

    def _edit_item(self, snippet: SnippetItem) -> None:
        dialog = ItemEditDialog(
            self,
            title=f"Edit {_ZONE_TITLES[snippet.zone].lower()}",
            zone=snippet.zone,
            initial_value=snippet.value,
            initial_hint=snippet.hint,
        )
        if dialog.exec() != QDialog.DialogCode.Accepted or self.db_manager is None:
            return
        value, hint = dialog.values()
        if not value:
            return
        if self.db_manager.has_item_value(snippet.zone, value, exclude_id=snippet.item_id):
            self._warn_duplicate(snippet.zone, value)
            return
        self.db_manager.update_item(snippet.item_id, value, hint)
        self._reload_zone(snippet.zone, self._panels[snippet.zone])

    def _end_drag(self) -> None:
        self._dragging = False

    def _fill_header_menu(self) -> None:
        menu = self._header_menu
        menu.clear()
        for zone, title in _ZONE_ADD_TITLES.items():
            action = add_lucide_action(menu, title, "plus")
            action.triggered.connect(lambda _checked=False, chosen=zone: self._add_item(chosen))
        menu.addSeparator()
        mode, descending = self._shared_zone_sort()
        add_sort_menu_actions(menu, mode=mode, descending=descending, on_sort=self._sort_all_zones)
        menu.addSeparator()
        add_keyboard_shortcuts_help_action(menu, self, slot=self._show_keyboard_shortcuts)

    def _handle_title_drag(self, watched: QObject, event: QEvent) -> bool:
        if (
            event.type() == QEvent.Type.MouseButtonPress
            and isinstance(event, QMouseEvent)
            and event.button() == Qt.MouseButton.LeftButton
        ):
            self._start_drag(event.globalPosition().toPoint())
            return True
        if (
            event.type() == QEvent.Type.MouseMove
            and isinstance(event, QMouseEvent)
            and event.buttons() & Qt.MouseButton.LeftButton
            and self._dragging
        ):
            self._move_drag(event.globalPosition().toPoint())
            return True
        if (
            event.type() == QEvent.Type.MouseButtonRelease
            and isinstance(event, QMouseEvent)
            and event.button() == Qt.MouseButton.LeftButton
            and self._dragging
        ):
            self._end_drag()
            return True
        return super().eventFilter(watched, event)

    def _init_database(self) -> None:
        self._app_config = h.dev.config_load(get_config_path_str())
        raw = str(self._app_config.get("sqlite_snippets") or "").strip()
        configured = Path(raw) if raw else Path("snippets.db")
        self.db_manager = init_tracker_database(
            self,
            configured,
            "snippets",
            Path(__file__).parent / "recover.sql",
            database_manager.DatabaseManager,
            has_required_tables=lambda dm: dm.table_exists("items"),
            missing_table_label="items table",
        )
        if self.db_manager is not None:
            ensure_seed_emojis(self.db_manager)
            ensure_seed_colors(self.db_manager)

    def _mark_used(self, item_id: int) -> None:
        if self.db_manager is not None:
            self.db_manager.mark_used(item_id)

    def _move_drag(self, global_pos: QPoint) -> None:
        self.move(global_pos - self._drag_position)

    def _on_ai_emoji_finished(self) -> None:
        self._ai_request_in_progress = False
        self._update_ai_pick_button()

    def _on_input_text_changed(self, text: str) -> None:
        if self._syncing_input:
            return
        self._zone_input_text[self._active_zone] = text
        self._active_panel().set_filter_query(text)
        self._refresh_input_match()
        self._update_ai_pick_button()

    def _on_page_changed(self, index: int) -> None:
        """Focus the composer on Scripts, or the snippet field on Snippets."""
        if index == self._scripts_tab_index:
            self._scripts.focus_composer()
            return
        self._input.setFocus()

    def _paste_ai_emoji(self, emoji: str) -> None:
        if not emoji.strip():
            return
        if self.db_manager is not None:
            for item in self.db_manager.list_items(ZONE_EMOJI):
                if item_values_equal(ZONE_EMOJI, item.value, emoji):
                    self._paste_item(item)
                    return
        self._saved_clipboard = clone_clipboard_mime()
        self.hide()
        paste_text_then_restore_clipboard(emoji, self._saved_clipboard)

    def _paste_item(self, snippet: SnippetItem) -> None:
        self._saved_clipboard = clone_clipboard_mime()
        self.hide()
        paste_text_then_restore_clipboard(
            snippet.value,
            self._saved_clipboard,
            on_finished=lambda: self._mark_used(snippet.item_id),
        )

    def _paste_scripts(self, text: str) -> None:
        """Paste the composed script string into the previous field."""
        if not text:
            return
        self._saved_clipboard = clone_clipboard_mime()
        self.hide()
        paste_text_then_restore_clipboard(text, self._saved_clipboard)
        self._scripts.clear()

    def _refresh_ai_candidates(self) -> None:
        existing = [item.value for item in self.db_manager.list_items(ZONE_EMOJI)] if self.db_manager else []
        self._emoji.refresh_ai_candidates(existing)

    def _refresh_input_match(self) -> None:
        text = self._input.text()
        for zone, panel in self._panels.items():
            panel.set_input_match(text if zone == self._active_zone else "")

    def _refresh_overlay_caption(self) -> None:
        """Re-apply caption fill after dialog stylesheet polish."""
        if not isValid(self):
            return
        refresh_win11_caption(self)

    def _refresh_overlay_theme(self) -> None:
        """Apply Fluent overlay border, tabs, splitter, and input chrome."""
        palette = palette_for(self)
        border = css(mix(palette.window_bg, palette.popup_stroke))
        window = css(palette.window_bg)
        self.setStyleSheet(
            f"#snippetsDialog {{ background-color: {window}; border: 1px solid {border}; }}"
            f"#captionBar, #captionButtonRow {{ background-color: {window}; }}"
            f"#scriptsPage {{ background-color: {window}; }}",
        )
        pages = getattr(self, "_page_tabs", None)
        if pages is not None and not pages.property(CAPTION_TABS_PROPERTY):
            pages.setStyleSheet(
                "QTabWidget::pane { border: none; background: transparent; }"
                + fluent_tab_bar_qss(palette, pad_v=SPACE_XS),
            )
        if getattr(self, "_input", None) is not None:
            self._input.setStyleSheet(line_edit_qss(palette))
        for splitter in self.findChildren(QSplitter):
            polish_fluent_splitter(splitter)
        refresh_win11_caption(self)
        QTimer.singleShot(0, self._refresh_overlay_caption)

    def _reload_zone(self, zone: str, panel: ZonePanel) -> None:
        if self.db_manager is None:
            return
        zone_sort = self.db_manager.get_zone_sort(zone)
        items = sort_items(self.db_manager.list_items(zone), zone_sort.mode, descending=zone_sort.descending)
        panel.set_items(items)
        panel.set_sort_state(zone_sort)

    def _retarget_to_active_modal_parent(self) -> None:
        """Parent overlay to active modal dialog so it stays interactive.

        Application-modal dialogs (for example Git commit message) block input
        to sibling Windows. Parenting Quick paste under the modal keeps it in
        the modal's window hierarchy so clicks and typing work while the modal
        stays open underneath.

        """
        modal_parent = QApplication.activeModalWidget()
        if modal_parent is self:
            modal_parent = None
        target_parent = modal_parent if modal_parent is not None else self._default_parent

        flags = _overlay_window_flags()
        if self.parentWidget() is not target_parent:
            # setParent recreates the HWND; skip when already attached correctly.
            self.setParent(target_parent, flags)
        elif self.windowFlags() != flags:
            self.setWindowFlags(flags)
        self.setModal(False)
        self.setWindowModality(Qt.WindowModality.NonModal)

    def _set_input_text(self, text: str) -> None:
        self._syncing_input = True
        self._input.setText(text)
        self._syncing_input = False
        self._refresh_input_match()
        self._update_ai_pick_button()

    def _shared_zone_sort(self) -> tuple[str | None, bool]:
        if self.db_manager is None:
            return None, False
        sorts = [self.db_manager.get_zone_sort(zone) for zone in ZONES]
        first = sorts[0]
        if all(item.mode == first.mode and item.descending == first.descending for item in sorts):
            return first.mode, first.descending
        return None, False

    def _show_ai_emoji_candidates(self, emojis: list[str]) -> None:
        existing = [item.value for item in self.db_manager.list_items(ZONE_EMOJI)] if self.db_manager else []
        self._emoji.set_ai_candidates(emojis, existing_values=existing)

    def _show_current_value_in_input(self) -> None:
        snippet = self._active_panel().current_snippet()
        if snippet is None:
            return
        self._set_input_text(snippet.value)
        self._input.selectAll()

    def _show_keyboard_shortcuts(self) -> None:
        show_keyboard_shortcuts_help(
            self,
            "Quick paste — Keyboard shortcuts",
            [
                ShortcutHelpEntry("Esc", "Hide Quick paste", "Window"),
                ShortcutHelpEntry("Enter", "Paste the highlighted item from the active zone", "List"),
                ShortcutHelpEntry("↑ / ↓", "Move highlight in the active zone (from the search field)", "List"),
                ShortcutHelpEntry("Tab / Shift+Tab", "Cycle Phrases → Emoji → Symbols → Colors", "Zones"),
                ShortcutHelpEntry("F1", "Show this keyboard shortcuts help", "Help"),
            ],
        )

    def _sort_all_zones(self, mode: str) -> None:
        if self.db_manager is None:
            return
        current_mode, current_descending = self._shared_zone_sort()
        descending = not current_descending if current_mode == mode else False
        sort_mode: SortMode = mode if mode in {SORT_USED, SORT_ADDED, SORT_ALPHA} else SORT_ALPHA
        for zone, panel in self._panels.items():
            self.db_manager.set_zone_sort(zone, sort_mode, descending=descending)
            self._reload_zone(zone, panel)

    def _sort_zone(self, zone: str, mode: str) -> None:
        if self.db_manager is None:
            return
        current = self.db_manager.get_zone_sort(zone)
        descending = not current.descending if current.mode == mode else False
        sort_mode: SortMode = mode if mode in {SORT_USED, SORT_ADDED, SORT_ALPHA} else SORT_ALPHA
        self.db_manager.set_zone_sort(zone, sort_mode, descending=descending)
        self._reload_zone(zone, self._panels[zone])

    def _start_drag(self, global_pos: QPoint) -> None:
        self._dragging = True
        self._drag_position = global_pos - self.frameGeometry().topLeft()

    def _suggest_emoji_with_ai(self) -> None:
        query = self._input.text().strip()
        if not query or self._ai_request_in_progress:
            return
        if self._active_zone != ZONE_EMOJI:
            self._activate_zone(ZONE_EMOJI, select_item=False)
            self._set_input_text(query)
            self._zone_input_text[ZONE_EMOJI] = query
            self._emoji.set_filter_query(query)
        self._ai_request_in_progress = True
        self._update_ai_pick_button()
        request_snippets_emoji_suggestions(
            self,
            app_config=self._app_config,
            bothub_state=self._bothub_state,
            query=query,
            on_emojis=self._show_ai_emoji_candidates,
            on_finished=self._on_ai_emoji_finished,
        )

    def _update_ai_pick_button(self) -> None:
        has_text = bool(self._input.text().strip())
        self._emoji.set_ai_pick_visible(visible=has_text)
        self._emoji.set_ai_pick_enabled(enabled=has_text and not self._ai_request_in_progress)

    def _warn_duplicate(self, zone: str, value: str) -> None:
        kind = _ZONE_KIND.get(zone, "item")
        message_box.warning(self, "Already exists", f"This {kind} already exists: {value}")

    def _warn_duplicates(self, zone: str, values: list[str]) -> None:
        kind = _ZONE_KIND.get(zone, "item")
        preview = ", ".join(values[:_DUPLICATE_PREVIEW_LIMIT])
        if len(values) > _DUPLICATE_PREVIEW_LIMIT:
            preview += ", …"
        plural = "s" if len(values) != 1 else ""
        message_box.warning(self, "Already exists", f"Skipped duplicate {kind}{plural}: {preview}")
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, parent: QWidget | None = None) -> None
```

Build the overlay and open the snippets database.

<details>
<summary>Code:</summary>

```python
def __init__(self, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        self._default_parent = parent
        self.setModal(False)
        self.setWindowModality(Qt.WindowModality.NonModal)
        self.setWindowTitle("Quick paste")
        apply_window_icon(self)
        self.setWindowFlags(_overlay_window_flags())
        self.setMinimumSize(_OVERLAY_MIN_SIZE)
        self.resize(_OVERLAY_DEFAULT_SIZE)
        self._dragging = False
        self._drag_position = QPoint()
        self._saved_clipboard = None
        self.db_manager: database_manager.DatabaseManager | None = None
        self._app_config: dict[str, Any] = {}
        self._bothub_state = BothubRequestState()
        self._ai_request_in_progress = False
        self._win11_caption = False
        self._close_button: QPushButton | None = None
        self._allow_destroy = False

        self.setObjectName("snippetsDialog")
        self.setAttribute(Qt.WidgetAttribute.WA_StyledBackground, on=True)
        self.setAttribute(Qt.WidgetAttribute.WA_AlwaysShowToolTips, on=True)
        self.setProperty(OVERLAY_CAPTION_PROPERTY, True)  # noqa: FBT003

        self._active_zone: ZoneName = ZONE_PHRASE
        self._zone_input_text = dict.fromkeys(ZONES, "")
        self._syncing_input = False
        self._input = QLineEdit(self)

        self._layout = QVBoxLayout(self)
        self._layout.setContentsMargins(0, 0, 0, 0)
        self._layout.setSpacing(0)

        menu_button = self._build_menu_button()
        install_fluent_app_window(self)
        bind_theme(self, self._refresh_overlay_theme)
        self._build_shared_input()
        self._build_body()
        self.tabWidget = self._page_tabs
        self._win11_caption = install_win11_caption(self, trailing_widgets=[menu_button])
        if not self._win11_caption:
            self._build_fallback_header(menu_button)
        self._layout.addWidget(self._page_tabs, stretch=1)
        self._build_resize_row()
        self._refresh_overlay_theme()
        self.setMouseTracking(True)
        self._init_database()
        self.reload_all()
        install_documented_shortcut(
            self,
            QKeySequence.StandardKey.HelpContents,
            self._show_keyboard_shortcuts,
            description="Show keyboard shortcuts help",
            category="Help",
        )
```

</details>

### ⚙️ Method `allow_destroy`

```python
def allow_destroy(self) -> None
```

Allow the next close to destroy this overlay instead of hiding it.

<details>
<summary>Code:</summary>

```python
def allow_destroy(self) -> None:
        self._allow_destroy = True
```

</details>

### ⚙️ Method `closeEvent`

```python
def closeEvent(self, event: QCloseEvent) -> None
```

Hide the overlay instead of destroying it, unless disposing the singleton.

<details>
<summary>Code:</summary>

```python
def closeEvent(self, event: QCloseEvent) -> None:  # noqa: N802
        if self._allow_destroy:
            event.accept()
            super().closeEvent(event)
            return
        event.ignore()
        self.hide()
```

</details>

### ⚙️ Method `dispose_instance (classmethod)`

```python
def dispose_instance(cls) -> None
```

Destroy the singleton through Qt before application shutdown.

<details>
<summary>Code:</summary>

```python
def dispose_instance(cls) -> None:
        dialog = cls._instance
        cls._instance = None
        if dialog is None or not isValid(dialog):
            return
        dialog.allow_destroy()
        dialog.hide()
        dialog.close()
        dialog.deleteLater()
```

</details>

### ⚙️ Method `eventFilter`

```python
def eventFilter(self, watched: QObject, event: QEvent) -> bool
```

Start window drag from the title, and navigate from the shared input.

<details>
<summary>Code:</summary>

```python
def eventFilter(self, watched: QObject, event: QEvent) -> bool:  # noqa: N802
        if watched is self._input:
            if event.type() == QEvent.Type.KeyPress and isinstance(event, QKeyEvent):
                if event.key() in {Qt.Key.Key_Down, Qt.Key.Key_Up}:
                    if self._active_panel().move_visible(1 if event.key() == Qt.Key.Key_Down else -1):
                        self._show_current_value_in_input()
                    return True
                if event.key() in {Qt.Key.Key_Return, Qt.Key.Key_Enter}:
                    self._active_panel().activate_current_or_first()
                    return True
            return super().eventFilter(watched, event)
        if self._win11_caption:
            return super().eventFilter(watched, event)
        return self._handle_title_drag(watched, event)
```

</details>

### ⚙️ Method `focusNextPrevChild`

```python
def focusNextPrevChild(self, next: bool) -> bool
```

Cycle Tab between phrases, emoji, symbols, and colors in the shared input.

<details>
<summary>Code:</summary>

```python
def focusNextPrevChild(self, next: bool) -> bool:  # noqa: A002, FBT001, N802
        if self._page_tabs.currentIndex() == self._scripts_tab_index:
            return super().focusNextPrevChild(next)
        index = ZONES.index(self._active_zone)
        index = (index + (1 if next else -1)) % len(ZONES)
        self._activate_zone(ZONES[index])
        return True
```

</details>

### ⚙️ Method `hide`

```python
def hide(self) -> None
```

Hide the overlay and detach from any modal parent.

<details>
<summary>Code:</summary>

```python
def hide(self) -> None:
        super().hide()
        self._detach_modal_parent()
```

</details>

### ⚙️ Method `keyPressEvent`

```python
def keyPressEvent(self, event: QKeyEvent) -> None
```

Hide the overlay on Escape.

<details>
<summary>Code:</summary>

```python
def keyPressEvent(self, event: QKeyEvent) -> None:  # noqa: N802
        if event.key() == Qt.Key.Key_Escape:
            self.hide()
            event.accept()
            return
        super().keyPressEvent(event)
```

</details>

### ⚙️ Method `mouseMoveEvent`

```python
def mouseMoveEvent(self, event: QMouseEvent) -> None
```

Move the overlay while dragging from the background.

<details>
<summary>Code:</summary>

```python
def mouseMoveEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        if event.buttons() & Qt.MouseButton.LeftButton and self._dragging:
            self._move_drag(event.globalPosition().toPoint())
            event.accept()
            return
        super().mouseMoveEvent(event)
```

</details>

### ⚙️ Method `mousePressEvent`

```python
def mousePressEvent(self, event: QMouseEvent) -> None
```

Start dragging from empty chrome.

<details>
<summary>Code:</summary>

```python
def mousePressEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        if event.button() == Qt.MouseButton.LeftButton:
            self._start_drag(event.globalPosition().toPoint())
            event.accept()
            return
        super().mousePressEvent(event)
```

</details>

### ⚙️ Method `mouseReleaseEvent`

```python
def mouseReleaseEvent(self, event: QMouseEvent) -> None
```

Stop dragging the overlay.

<details>
<summary>Code:</summary>

```python
def mouseReleaseEvent(self, event: QMouseEvent) -> None:  # noqa: N802
        if event.button() == Qt.MouseButton.LeftButton and self._dragging:
            self._end_drag()
            event.accept()
            return
        super().mouseReleaseEvent(event)
```

</details>

### ⚙️ Method `nativeEvent`

```python
def nativeEvent(self, event_type, message) -> tuple[bool, int]
```

Allow caption drag and edge resize for this frameless window on Windows.

<details>
<summary>Code:</summary>

```python
def nativeEvent(self, event_type, message) -> tuple[bool, int]:  # noqa: ANN001, N802
        caption = try_handle_win11_caption_native_event(self, event_type, message)
        if caption is not None:
            return caption
        handled = try_handle_frameless_resize_native_event(self, event_type, message)
        if handled is not None:
            return handled
        return cast("tuple[bool, int]", super().nativeEvent(event_type, message))
```

</details>

### ⚙️ Method `present`

```python
def present(self) -> None
```

Show the overlay and focus the shared input on phrases.

<details>
<summary>Code:</summary>

```python
def present(self) -> None:
        self.reload_all()
        self._scripts.clear()
        self._page_tabs.setCurrentIndex(0)
        self._zone_input_text = dict.fromkeys(ZONES, "")
        for panel in self._panels.values():
            panel.reset_keyboard_session()
            panel.clear_filter()
        self._emoji.clear_ai_candidates()
        self._retarget_to_active_modal_parent()
        self._center_on_screen()
        self.show()
        self.raise_()
        self.activateWindow()
        self._activate_zone(ZONE_PHRASE, select_item=False)
        self._update_ai_pick_button()
```

</details>

### ⚙️ Method `reload_all`

```python
def reload_all(self) -> None
```

Reload every zone from the database.

<details>
<summary>Code:</summary>

```python
def reload_all(self) -> None:
        if self.db_manager is None:
            return
        for zone, panel in self._panels.items():
            self._reload_zone(zone, panel)
```

</details>

### ⚙️ Method `toggle (classmethod)`

```python
def toggle(cls, parent: QWidget | None = None) -> None
```

Show or hide the singleton overlay.

<details>
<summary>Code:</summary>

```python
def toggle(cls, parent: QWidget | None = None) -> None:
        if cls._instance is not None and isValid(cls._instance):
            if cls._instance.isVisible():
                cls._instance.hide()
                return
            cls._instance.present()
            return
        dialog = cls(parent)
        cls._instance = dialog
        dialog.present()
```

</details>
