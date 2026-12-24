"""Shared Windows Settings-style editor for `config.json`.

The development Settings action opens this dialog with every key. Each desktop
app opens the same dialog filtered to keys that belong to that app.

"""

from __future__ import annotations

import contextlib
import copy
import json
from pathlib import Path
from typing import TYPE_CHECKING, Any, Protocol

import harrix_pylib as h
from PySide6.QtCore import Qt, Signal
from PySide6.QtWidgets import (
    QComboBox,
    QDialog,
    QHBoxLayout,
    QLabel,
    QLineEdit,
    QMessageBox,
    QPushButton,
    QScrollArea,
    QSizePolicy,
    QTextEdit,
    QVBoxLayout,
    QWidget,
)

from harrix_swiss_knife.action_hotkeys import load_action_hotkeys
from harrix_swiss_knife.actions.common.dialog_geometry import text_content_height
from harrix_swiss_knife.actions.common.open_in_editor import open_in_editor
from harrix_swiss_knife.actions.common.text_result_dialog import OPEN_FOLDER_BUTTON_ICON
from harrix_swiss_knife.app_restart import restart_current_application
from harrix_swiss_knife.beat_saber_saves.clear_goal import CLEAR_GOAL_CHOICES
from harrix_swiss_knife.config_model import restart_required_config_keys
from harrix_swiss_knife.fluent.app_chrome import install_fluent_app_window
from harrix_swiss_knife.fluent.tokens import SPACE_L, SPACE_M, SPACE_S, SPACE_XS
from harrix_swiss_knife.fluent.widgets import (
    CaptionLabel,
    FluentExpander,
    FluentGroupBox,
    FluentNavigationBar,
    FluentSettingEditorCard,
    FluentToggleSwitch,
    TitleLabel,
)
from harrix_swiss_knife.global_hotkey import hotkey_string_from_event
from harrix_swiss_knife.paths import get_config_path_str, get_project_root
from harrix_swiss_knife.qt_lucide_icon import (
    CANCEL_BUTTON_ICON,
    DELETE_BUTTON_ICON,
    SAVE_BUTTON_ICON,
    install_line_edit_search_chrome,
    make_lucide_push_button,
    style_accept_button,
    style_cancel_button,
)

_CATEGORY_ICONS: dict[str, str] = {
    "General": "settings",
    "ai": "sparkles",
    "apps": "layout-grid",
    "food_calorie_thresholds": "flame",
    "food_person_profile": "user",
    "markdown_templates": "file-text",
    "musicbee": "music",
    "personal_data": "folder",
    "prompts": "message-square",
}
_CATEGORY_DESCRIPTIONS: dict[str, str] = {
    "General": "App-wide settings and defaults.",
    "ai": "Language models and AI request options.",
    "apps": "Per-app defaults shared by desktop trackers.",
    "food_calorie_thresholds": "Calorie targets used by Food tracker.",
    "food_person_profile": "Body profile used by Food tracker.",
    "markdown_templates": "Templates for new Markdown notes.",
    "musicbee": "MusicBee playlist and library paths.",
    "personal_data": "Paths to personal folders and files.",
    "prompts": "Prompt snippets sent to AI actions.",
}
_DEFAULT_CATEGORY_DESCRIPTION = "Edit values for this category. Save a card or use Save all."
_COMPACT_EDITOR_MIN_WIDTH = 180


class HotkeyBindingsWidget(QWidget):
    """Editor for `config.json` `hotkeys`: action name plus a capturable shortcut."""

    changed = Signal()

    def __init__(self, bindings: list[Any], parent: QWidget | None = None) -> None:
        """Create rows from existing action-hotkey bindings."""
        super().__init__(parent)
        self.setObjectName(HOTKEY_BINDINGS_OBJECT_NAME)
        self._rows: list[tuple[QWidget, QLineEdit, HotkeyEdit]] = []

        layout = QVBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)

        hint = QLabel("Click a shortcut field and press a new key combination.")
        hint.setWordWrap(True)
        layout.addWidget(hint)

        header = QHBoxLayout()
        header.addWidget(QLabel("<b>Action</b>"), 1)
        header.addWidget(QLabel("<b>Shortcut</b>"), 1)
        header.addSpacing(36)
        layout.addLayout(header)

        self._rows_layout = QVBoxLayout()
        self._rows_layout.setContentsMargins(0, 0, 0, 0)
        layout.addLayout(self._rows_layout)

        for binding in load_action_hotkeys({"hotkeys": bindings}):
            self._add_row(binding.action, binding.hotkey)
        if not self._rows:
            self._add_row("", "")

        add_button = make_lucide_push_button("Add", "plus")
        add_button.setObjectName(ADD_HOTKEY_BUTTON_OBJECT_NAME)
        add_button.setToolTip("Add hotkey")
        add_button.setAutoDefault(False)
        add_button.setDefault(False)
        add_button.clicked.connect(lambda: self._add_row("", ""))
        layout.addWidget(add_button, alignment=Qt.AlignmentFlag.AlignLeft)

    def bindings_value(self) -> list[dict[str, Any]]:
        """Return bindings grouped by action, skipping empty rows."""
        grouped: dict[str, list[str]] = {}
        order: list[str] = []
        for _row, action_edit, hotkey_edit in self._rows:
            action = action_edit.text().strip()
            hotkey = hotkey_edit.text().strip()
            if not action or not hotkey:
                continue
            if action not in grouped:
                grouped[action] = []
                order.append(action)
            grouped[action].append(hotkey)
        return [{"action": action, "hotkeys": grouped[action]} for action in order]

    def _add_row(self, action: str, hotkey: str) -> None:
        row = QWidget(self)
        row_layout = QHBoxLayout(row)
        row_layout.setContentsMargins(0, 0, 0, 0)

        action_edit = QLineEdit(action)
        action_edit.setObjectName(HOTKEY_ACTION_OBJECT_NAME)
        action_edit.setPlaceholderText("OnActionName")
        action_edit.returnPressed.connect(self.changed.emit)
        action_edit.textChanged.connect(self.changed.emit)
        row_layout.addWidget(action_edit, 1)

        hotkey_edit = HotkeyEdit(hotkey)
        hotkey_edit.textChanged.connect(self.changed.emit)
        row_layout.addWidget(hotkey_edit, 1)

        remove_button = make_lucide_push_button("", DELETE_BUTTON_ICON)
        remove_button.setObjectName(REMOVE_HOTKEY_BUTTON_OBJECT_NAME)
        remove_button.setToolTip("Remove hotkey")
        remove_button.setAutoDefault(False)
        remove_button.setDefault(False)
        remove_button.setFixedWidth(36)
        remove_button.clicked.connect(lambda _checked=False, current=row: self._remove_row(current))
        row_layout.addWidget(remove_button)

        self._rows_layout.addWidget(row)
        self._rows.append((row, action_edit, hotkey_edit))
        self.changed.emit()

    def _remove_row(self, row: QWidget) -> None:
        for index, (current, _action_edit, _hotkey_edit) in enumerate(self._rows):
            if current is row:
                self._rows.pop(index)
                self._rows_layout.removeWidget(row)
                row.deleteLater()
                self.changed.emit()
                return


class HotkeyEdit(QLineEdit):
    """Read-only field that records a key combination when focused."""

    def __init__(self, text: str = "", parent: QWidget | None = None) -> None:
        """Create a hotkey capture field with the current combination `text`."""
        super().__init__(text, parent)
        self.setObjectName(HOTKEY_EDIT_OBJECT_NAME)
        self.setReadOnly(True)
        self.setPlaceholderText("Press a key combination")
        self.setToolTip("Click and press a new key combination. Backspace clears.")
        self.setFocusPolicy(Qt.FocusPolicy.StrongFocus)

    def focusInEvent(self, event: QFocusEvent) -> None:  # noqa: N802
        """Select the current combination so a new press replaces it."""
        super().focusInEvent(event)
        self.selectAll()

    def keyPressEvent(self, event: QKeyEvent) -> None:  # noqa: N802
        """Replace the value with the pressed combination, or clear it."""
        if event.isAutoRepeat():
            event.accept()
            return

        modifiers = event.modifiers()
        key = event.key()
        has_non_shift = bool(modifiers & ~Qt.KeyboardModifier.ShiftModifier)
        if key in {Qt.Key.Key_Backtab, Qt.Key.Key_Tab} and not has_non_shift:
            super().keyPressEvent(event)
            return

        if key == Qt.Key.Key_Escape and not modifiers:
            event.accept()
            return

        if key in {Qt.Key.Key_Backspace, Qt.Key.Key_Delete} and not modifiers:
            self.clear()
            event.accept()
            return

        if key in _MODIFIER_KEYS:
            event.accept()
            return

        text = hotkey_string_from_event(int(key), modifiers)
        if text:
            self.setText(text)
        event.accept()


class SettingsEditorDialog(QDialog):
    """A Windows Settings-style editor for `config.json`."""

    _FALLBACK_MULTILINE_WIDTH = 700
    _MIN_MULTILINE_WIDTH = 50
    status_label: QLabel

    def __init__(
        self,
        parent: QWidget | None = None,
        *,
        app_id: str | None = None,
        window_title: str | None = None,
    ) -> None:
        """Initialize the settings editor.

        Args:

        - `parent` (`QWidget | None`): Parent widget. Defaults to `None`.
        - `app_id` (`str | None`): When set, show only keys for this app
          (`fitness`, `food`, `finance`, `habits`, `icons`). Defaults to all keys.
        - `window_title` (`str | None`): Dialog title. Defaults to `Settings`.

        """
        super().__init__(parent)
        self._app_id = app_id
        self.setWindowTitle(window_title or "Settings")

        self.config_path = get_config_path_str()
        try:
            self.config_data = load_raw_config(self.config_path)
        except Exception:
            self.config_data = {}

        self._full_config = copy.deepcopy(self.config_data)
        self._key_order = list(self.config_data)
        self.categories: dict[str, dict[str, Any]] = self._categorize_config(self.config_data)
        if app_id:
            self.categories = filter_config_categories(self.categories, app_id)
        self.input_widgets: dict[str, QWidget] = {}
        self._snippet_editors: dict[str, QTextEdit] = {}
        self._snippet_drafts: dict[str, str] = {}
        self._snippet_dirty: set[str] = set()
        self._snippet_reloading: set[str] = set()
        self._field_save_buttons: dict[str, QPushButton] = {}
        self._dirty: set[str] = set()
        self._saved_snapshot = copy.deepcopy(self.config_data)
        self._page_title: TitleLabel | None = None
        self._page_caption: CaptionLabel | None = None
        self._settings_extras: SettingsExtras | None = None

        self._setup_ui()
        install_fluent_app_window(self)

    def reject(self) -> None:
        """Close after confirming when there are unsaved edits."""
        self._save_current_category()
        if self._dirty and not self._confirm_discard():
            return
        super().reject()

    def resizeEvent(self, event: QResizeEvent) -> None:  # noqa: N802
        """Refit multiline fields when the dialog width changes."""
        super().resizeEvent(event)
        self._fit_multiline_widgets()

    def set_settings_extras(self, extras: SettingsExtras | None) -> None:
        """Attach optional app-specific cards and refresh the current category page."""
        self._settings_extras = extras
        current = getattr(getattr(self, "list_categories", None), "current", None)
        if not isinstance(current, str) or not current:
            current = next(iter(self.categories), "")
        if not current:
            return
        self._save_current_category()
        self._clear_settings_layout()
        self.input_widgets.clear()
        self._snippet_editors.clear()
        self._field_save_buttons.clear()
        self._render_category(current)

    def showEvent(self, event: QShowEvent) -> None:  # noqa: N802
        """Refit multiline fields when the dialog is shown."""
        super().showEvent(event)
        self._fit_multiline_widgets()

    def _add_snippet_setting(
        self,
        setting_layout: QVBoxLayout,
        widget_key: str,
        path_edit: QLineEdit,
        *,
        trailing_layout: QHBoxLayout | None = None,
        parent: QWidget | None = None,
    ) -> None:
        content = QTextEdit(parent or self.settings_container)
        content.setObjectName(SNIPPET_CONTENT_OBJECT_NAME)
        content.setAcceptRichText(False)
        content.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        content.setVerticalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        content.setPlaceholderText("Snippet file content")
        content.textChanged.connect(self._on_multiline_text_changed)
        content.textChanged.connect(lambda key=widget_key: self._on_snippet_text_changed(key))
        self._snippet_editors[widget_key] = content

        open_button = make_lucide_push_button("", OPEN_SNIPPET_BUTTON_ICON)
        open_button.setObjectName(OPEN_SNIPPET_BUTTON_OBJECT_NAME)
        open_button.setToolTip("Open snippet in editor")
        open_button.setAutoDefault(False)
        open_button.setDefault(False)
        open_button.setFixedWidth(36)
        open_button.clicked.connect(lambda _checked=False, line=path_edit: self._open_snippet_in_editor(line.text()))
        save_button = self._make_field_save_button(widget_key, tooltip="Save this setting and snippet file")
        if trailing_layout is not None:
            trailing_layout.addWidget(open_button)
            trailing_layout.addWidget(save_button)
            setting_layout.addWidget(path_edit)
        else:
            row = QHBoxLayout()
            row.setContentsMargins(0, 0, 0, 0)
            row.addWidget(path_edit, 1)
            row.addWidget(open_button)
            row.addWidget(save_button)
            setting_layout.addLayout(row)
        setting_layout.addWidget(content)
        path_edit.textChanged.connect(
            lambda _text="", key=widget_key, line=path_edit, editor=content, button=open_button: (
                self._on_snippet_path_changed(key, line, editor, button)
            ),
        )
        self._refresh_snippet_editor(widget_key, path_edit, content, open_button)

    def _categorize_config(self, data: dict[str, Any]) -> dict[str, dict[str, Any]]:
        categories: dict[str, dict[str, Any]] = {"General": {}}
        for key, value in data.items():
            if isinstance(value, dict) and value:
                categories[key] = value
            else:
                categories["General"][key] = value
        return categories

    def _clear_layout(self, layout: Any) -> None:
        while layout.count():
            item = layout.takeAt(0)
            if item.widget():
                item.widget().deleteLater()
            elif item.layout():
                self._clear_layout(item.layout())

    def _clear_settings_layout(self) -> None:
        while self.settings_layout.count():
            item = self.settings_layout.takeAt(0)
            if item.widget():
                item.widget().deleteLater()
            elif item.layout():
                self._clear_layout(item.layout())

    def _confirm_discard(self) -> bool:
        answer = QMessageBox.question(
            self,
            "Unsaved changes",
            "Discard unsaved changes?",
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.No,
        )
        return answer == QMessageBox.StandardButton.Yes

    def _connect_dirty(self, widget_key: str, widget: QWidget) -> None:
        if isinstance(widget, FluentToggleSwitch):
            widget.toggled.connect(lambda _checked=False, key=widget_key: self._mark_dirty(key))
        elif isinstance(widget, HotkeyBindingsWidget):
            widget.changed.connect(lambda key=widget_key: self._mark_dirty(key))
        elif isinstance(widget, QComboBox):
            widget.currentIndexChanged.connect(lambda _index=0, key=widget_key: self._mark_dirty(key))
        elif isinstance(widget, QLineEdit):
            widget.textChanged.connect(lambda _text="", key=widget_key: self._mark_dirty(key))
            if not isinstance(widget, HotkeyEdit):
                widget.returnPressed.connect(lambda key=widget_key: self._on_field_save(key))
        elif isinstance(widget, QTextEdit):
            widget.textChanged.connect(lambda key=widget_key: self._mark_dirty(key))

    def _fit_multiline_widget(self, widget: QTextEdit) -> None:
        width = widget.width()
        if width < self._MIN_MULTILINE_WIDTH:
            width = max(self.scroll_area.viewport().width(), self._FALLBACK_MULTILINE_WIDTH)
        height = text_content_height(widget, width=width)
        extra = widget.fontMetrics().lineSpacing()
        widget.setFixedHeight(height + extra)

    def _fit_multiline_widgets(self) -> None:
        for widget in (*self.input_widgets.values(), *self._snippet_editors.values()):
            if isinstance(widget, QTextEdit):
                self._fit_multiline_widget(widget)

    def _load_snippet_text(self, path: Path) -> str:
        try:
            return path.read_text(encoding="utf-8")
        except OSError:
            return ""

    def _make_field_save_button(self, widget_key: str, *, tooltip: str | None = None) -> QPushButton:
        button = make_lucide_push_button("Save", SAVE_BUTTON_ICON)
        style_accept_button(button)
        button.setObjectName(FIELD_SAVE_BUTTON_OBJECT_NAME)
        button.setToolTip(tooltip or "Save this setting to config.json")
        button.setAutoDefault(False)
        button.setDefault(False)
        button.setEnabled(False)
        button.clicked.connect(lambda _checked=False, key=widget_key: self._on_field_save(key))
        self._field_save_buttons[widget_key] = button
        return button

    def _mark_dirty(self, widget_key: str) -> None:
        self._dirty.add(widget_key)
        self._refresh_save_ui()

    def _on_category_changed(self, cat_name: str) -> None:
        if self.search_input.text():
            self.search_input.clear()  # Triggers _on_search and re-renders the category
            return

        self._save_current_category()
        self._clear_settings_layout()
        self.input_widgets.clear()
        self._snippet_editors.clear()
        self._field_save_buttons.clear()
        self._render_category(cat_name)

    def _on_field_save(self, widget_key: str) -> None:  # noqa: ARG002
        self._on_save()

    def _on_multiline_text_changed(self) -> None:
        sender = self.sender()
        if isinstance(sender, QTextEdit):
            self._fit_multiline_widget(sender)

    def _on_save(self) -> None:
        if not self._persist_config():
            return
        self._dirty.clear()
        self._snippet_dirty.clear()
        self._refresh_save_ui()

    def _on_search(self, text: str) -> None:
        search_term = text.lower()
        self._save_current_category()
        self._clear_settings_layout()
        self.input_widgets.clear()
        self._snippet_editors.clear()
        self._field_save_buttons.clear()

        if not search_term:
            current = self.list_categories.current()
            if current:
                self._render_category(current)
            return

        self._set_page_header("Search results", "Settings whose names match the query.")
        for cat_name, settings in self.categories.items():
            matching_settings = {k: v for k, v in settings.items() if search_term in k.lower()}
            if matching_settings:
                self.settings_layout.addWidget(TitleLabel(cat_name))
                self._render_settings(cat_name, matching_settings)

    def _on_snippet_path_changed(
        self,
        widget_key: str,
        path_edit: QLineEdit,
        editor: QTextEdit,
        open_button: QPushButton,
    ) -> None:
        self._snippet_drafts.pop(widget_key, None)
        self._snippet_dirty.discard(widget_key)
        self._refresh_snippet_editor(widget_key, path_edit, editor, open_button)

    def _on_snippet_text_changed(self, widget_key: str) -> None:
        if widget_key in self._snippet_reloading:
            return
        self._snippet_dirty.add(widget_key)
        self._mark_dirty(widget_key)

    def _open_config_json(self) -> None:
        """Open `config.json` in the configured text editor (VS Code JSON mode)."""
        self._save_current_category()
        if self._dirty:
            box = QMessageBox(self)
            box.setIcon(QMessageBox.Icon.Question)
            box.setWindowTitle("Open Settings (JSON)")
            box.setText("You have unsaved changes in the visual editor.")
            box.setInformativeText("Save them before opening config.json?")
            save_btn = box.addButton("Save and open", QMessageBox.ButtonRole.AcceptRole)
            open_btn = box.addButton("Open without saving", QMessageBox.ButtonRole.ActionRole)
            cancel_btn = box.addButton(QMessageBox.StandardButton.Cancel)
            box.exec()
            clicked = box.clickedButton()
            if clicked is None or clicked is cancel_btn:
                return
            if clicked is save_btn and not self._persist_config():
                return
            _ = open_btn
        lines = open_config_json_in_editor(
            config_path=self.config_path,
            preferred_editor=str(self.config_data.get("editor") or "").strip() or None,
        )
        if any(line.startswith("❌") for line in lines):
            QMessageBox.warning(self, "Open Settings (JSON)", "\n".join(lines))
            return
        if hasattr(self, "status_label"):
            self.status_label.setText("Opened config.json in editor")

    def _open_folder_path(self, path_text: str) -> None:
        folder = folder_path_from_text(path_text)
        if folder is None:
            QMessageBox.warning(self, "Open folder", "Folder does not exist.")
            return
        h.file.open_file_or_folder(folder)

    def _open_snippet_in_editor(self, path_text: str) -> None:
        path = snippet_path_from_text(path_text)
        if path is None or not path.is_file():
            QMessageBox.warning(self, "Open snippet", "Snippet file does not exist.")
            return
        editor = str(self.config_data.get("editor") or "").strip()
        if not editor:
            h.file.open_file_or_folder(path)
            return
        try:
            open_in_editor(editor, get_project_root(), path)
        except (OSError, ValueError) as exc:
            QMessageBox.critical(self, "Open snippet", f"Failed to open snippet in editor:\n{exc}")

    def _persist_config(self) -> bool:
        self._save_current_category()
        assembled = assemble_config(self.categories, self._key_order)
        new_config = merge_filtered_config(self._full_config, assembled) if self._app_id else assembled
        restart_keys = restart_required_config_keys(self._saved_snapshot, new_config)
        try:
            Path(self.config_path).write_text(h.dev.dumps_pretty_json(new_config), encoding="utf-8")
        except OSError as e:
            QMessageBox.critical(self, "Error", f"Failed to save config: {e}")
            return False
        if not self._persist_snippet_files():
            return False
        self.config_data = copy.deepcopy(new_config)
        self._full_config = copy.deepcopy(new_config)
        self._saved_snapshot = copy.deepcopy(new_config)
        self._key_order = list(new_config)
        if hasattr(self, "status_label"):
            self.status_label.setText("Saved to config.json")
        if restart_keys:
            self._show_restart_required(restart_keys)
        return True

    def _persist_snippet_files(self) -> bool:
        for widget_key in list(self._snippet_dirty):
            path_text = self._snippet_path_text(widget_key)
            path = snippet_path_from_text(path_text)
            if path is None:
                continue
            editor = self._snippet_editors.get(widget_key)
            text = editor.toPlainText() if editor is not None else self._snippet_drafts.get(widget_key)
            if text is None:
                continue
            try:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
            except OSError as e:
                QMessageBox.critical(self, "Error", f"Failed to save snippet: {e}")
                return False
            self._snippet_drafts.pop(widget_key, None)
            self._snippet_dirty.discard(widget_key)
        return True

    def _refresh_save_ui(self) -> None:
        for key, button in self._field_save_buttons.items():
            button.setEnabled(key in self._dirty)
        if not hasattr(self, "status_label"):
            return
        if self._dirty:
            self.status_label.setText("Unsaved changes")
        elif self.status_label.text() != "Saved to config.json":
            self.status_label.setText("")

    def _refresh_snippet_editor(
        self,
        widget_key: str,
        path_edit: QLineEdit,
        editor: QTextEdit,
        open_button: QPushButton,
    ) -> None:
        path = snippet_path_from_text(path_edit.text())
        open_button.setEnabled(path is not None and path.is_file())
        if path is None:
            editor.hide()
            return
        if editor.parentWidget() is not None:
            editor.show()
        if widget_key in self._snippet_drafts:
            text = self._snippet_drafts[widget_key]
        elif path.is_file():
            text = self._load_snippet_text(path)
        else:
            text = ""
        self._snippet_reloading.add(widget_key)
        try:
            editor.setPlainText(text)
        finally:
            self._snippet_reloading.discard(widget_key)
        self._fit_multiline_widget(editor)

    def _render_advanced_setting(self, group: FluentGroupBox, cat_name: str, key: str, value: object) -> None:
        widget_key = f"{cat_name}::{key}"
        expander = FluentExpander(
            key,
            self.settings_container,
            caption=_setting_description(key, value),
            icon=_setting_icon(key, value),
        )
        group.add_widget(expander)
        if is_hotkey_bindings_setting(key, value):
            widget = HotkeyBindingsWidget(value if isinstance(value, list) else [])
            expander.content_layout.addWidget(widget)
            expander.trailing_layout.addWidget(self._make_field_save_button(widget_key))
        elif isinstance(value, str) and is_snippet_setting(value):
            widget = QLineEdit(value)
            self._add_snippet_setting(
                expander.content_layout,
                widget_key,
                widget,
                trailing_layout=expander.trailing_layout,
                parent=expander.content,
            )
        else:
            widget = QTextEdit()
            widget.setAcceptRichText(False)
            widget.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
            widget.setVerticalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
            widget.setPlainText(json.dumps(value, indent=2, ensure_ascii=False))
            widget.textChanged.connect(self._on_multiline_text_changed)
            expander.content_layout.addWidget(widget)
            expander.trailing_layout.addWidget(self._make_field_save_button(widget_key))
        self.input_widgets[widget_key] = widget
        self._connect_dirty(widget_key, widget)

    def _render_category(self, cat_name: str) -> None:
        self._set_page_header(cat_name, _category_description(cat_name))
        self._render_settings(cat_name, self.categories[cat_name])

    def _render_settings(self, cat_name: str, settings: dict[str, Any]) -> None:
        simple: dict[str, Any] = {}
        advanced: dict[str, Any] = {}
        for key, value in settings.items():
            if _is_advanced_setting(key, value):
                advanced[key] = value
            else:
                simple[key] = value
        if simple:
            group = FluentGroupBox("Options", self.settings_container)
            self.settings_layout.addWidget(group)
            for key, value in simple.items():
                self._render_simple_setting(group, cat_name, key, value)
        if advanced:
            group = FluentGroupBox("Advanced", self.settings_container)
            self.settings_layout.addWidget(group)
            for key, value in advanced.items():
                self._render_advanced_setting(group, cat_name, key, value)
        extras = self._settings_extras
        if extras is not None:
            extras.render(cat_name, self.settings_layout, host=self)
        self._fit_multiline_widgets()

    def _render_simple_setting(self, group: FluentGroupBox, cat_name: str, key: str, value: object) -> None:
        widget_key = f"{cat_name}::{key}"
        card = FluentSettingEditorCard(
            _setting_title(key),
            self.settings_container,
            description=_setting_description(key, value),
            icon=_setting_icon(key, value),
        )
        group.add_widget(card)
        choices = _SETTING_CHOICES.get(key)
        if isinstance(value, bool):
            toggle = FluentToggleSwitch(on_text="", off_text="")
            toggle.setChecked(value)
            widget: QWidget = toggle
            card.trailing_layout.addWidget(toggle, 0, Qt.AlignmentFlag.AlignVCenter)
            card.trailing_layout.addWidget(self._make_field_save_button(widget_key))
        elif choices and isinstance(value, str):
            combo = QComboBox()
            combo.setMinimumWidth(_COMPACT_EDITOR_MIN_WIDTH)
            for choice_id, label in choices:
                combo.addItem(label, choice_id)
            index = combo.findData(value)
            if index < 0:
                index = combo.findData(str(value).strip().casefold().replace("-", "_"))
            if index >= 0:
                combo.setCurrentIndex(index)
            widget = combo
            card.trailing_layout.addWidget(combo, 1, Qt.AlignmentFlag.AlignVCenter)
            card.trailing_layout.addWidget(self._make_field_save_button(widget_key))
        elif is_hotkey_setting(key, value):
            widget = HotkeyEdit(str(value))
            widget.setMinimumWidth(_COMPACT_EDITOR_MIN_WIDTH)
            card.trailing_layout.addWidget(widget)
            card.trailing_layout.addWidget(self._make_field_save_button(widget_key))
        elif isinstance(value, str) and is_folder_path_setting(key, value):
            widget = QLineEdit(value)
            row = QHBoxLayout()
            row.setContentsMargins(0, 0, 0, 0)
            row.addWidget(widget, 1)
            open_button = make_lucide_push_button("", OPEN_FOLDER_BUTTON_ICON)
            open_button.setObjectName(OPEN_FOLDER_BUTTON_OBJECT_NAME)
            open_button.setToolTip("Open folder")
            open_button.setAutoDefault(False)
            open_button.setDefault(False)
            open_button.setFixedWidth(36)
            open_button.clicked.connect(lambda _checked=False, line=widget: self._open_folder_path(line.text()))
            widget.textChanged.connect(
                lambda text, button=open_button: button.setEnabled(folder_path_from_text(text) is not None),
            )
            open_button.setEnabled(folder_path_from_text(widget.text()) is not None)
            row.addWidget(open_button)
            row.addWidget(self._make_field_save_button(widget_key))
            card.body_layout.addLayout(row)
        else:
            widget = QLineEdit(str(value))
            widget.setMinimumWidth(_COMPACT_EDITOR_MIN_WIDTH)
            card.trailing_layout.addWidget(widget)
            card.trailing_layout.addWidget(self._make_field_save_button(widget_key))
        self.input_widgets[widget_key] = widget
        self._connect_dirty(widget_key, widget)

    def _save_current_category(self) -> None:
        for widget_key, widget in self.input_widgets.items():
            cat_name, key = widget_key.split("::", 1)

            if isinstance(widget, FluentToggleSwitch):
                self.categories[cat_name][key] = widget.isChecked()
            elif isinstance(widget, HotkeyBindingsWidget):
                self.categories[cat_name][key] = widget.bindings_value()
            elif isinstance(widget, QComboBox):
                data = widget.currentData()
                self.categories[cat_name][key] = str(data) if data is not None else widget.currentText()
            elif isinstance(widget, QLineEdit):
                old_val = self.categories[cat_name][key]
                text = widget.text()
                if isinstance(old_val, int):
                    try:
                        self.categories[cat_name][key] = int(text)
                    except ValueError:
                        self.categories[cat_name][key] = text
                elif isinstance(old_val, float):
                    try:
                        self.categories[cat_name][key] = float(text)
                    except ValueError:
                        self.categories[cat_name][key] = text
                else:
                    self.categories[cat_name][key] = text
            elif isinstance(widget, QTextEdit):
                with contextlib.suppress(json.JSONDecodeError):
                    self.categories[cat_name][key] = json.loads(widget.toPlainText())
        self._save_snippet_drafts()

    def _save_snippet_drafts(self) -> None:
        for widget_key, editor in self._snippet_editors.items():
            if widget_key in self._snippet_dirty:
                self._snippet_drafts[widget_key] = editor.toPlainText()

    def _set_page_header(self, title: str, caption: str) -> None:
        if self._page_title is not None:
            self._page_title.setText(title)
        if self._page_caption is not None:
            self._page_caption.setText(caption)

    def _setup_ui(self) -> None:
        layout = QVBoxLayout(self)
        layout.setContentsMargins(SPACE_M, SPACE_M, SPACE_M, SPACE_M)
        layout.setSpacing(SPACE_M)

        search_row = QHBoxLayout()
        search_row.setSpacing(SPACE_S)
        self.search_input = QLineEdit()
        self.search_input.setPlaceholderText("Find a setting")
        install_line_edit_search_chrome(self.search_input, clear_tooltip="Clear search")
        self.search_input.textChanged.connect(self._on_search)
        search_row.addWidget(self.search_input, 1)
        open_json = make_lucide_push_button("Open Settings (JSON)", OPEN_JSON_BUTTON_ICON)
        open_json.setObjectName(OPEN_JSON_BUTTON_OBJECT_NAME)
        open_json.setToolTip("Open config.json in the configured editor")
        open_json.setAutoDefault(False)
        open_json.setDefault(False)
        open_json.clicked.connect(self._open_config_json)
        search_row.addWidget(open_json)
        layout.addLayout(search_row)

        body = QHBoxLayout()
        body.setSpacing(SPACE_M)
        layout.addLayout(body, 1)

        self.list_categories = FluentNavigationBar(self, collapsible=False)
        self.list_categories.setFixedWidth(240)
        self.list_categories.setObjectName("settingsNav")
        for cat in self.categories:
            self.list_categories.add_item(cat, cat, icon=_CATEGORY_ICONS.get(cat, "sliders-horizontal"))
        self.list_categories.current_changed.connect(self._on_category_changed)
        body.addWidget(self.list_categories)

        page = QWidget(self)
        page_layout = QVBoxLayout(page)
        page_layout.setContentsMargins(0, 0, 0, 0)
        page_layout.setSpacing(SPACE_S)
        self._page_title = TitleLabel("")
        self._page_caption = CaptionLabel("")
        self._page_caption.setWordWrap(True)
        page_layout.addWidget(self._page_title)
        page_layout.addWidget(self._page_caption)

        self.scroll_area = QScrollArea()
        self.scroll_area.setWidgetResizable(True)
        self.scroll_area.setFrameShape(QScrollArea.Shape.NoFrame)
        self.settings_container = QWidget()
        self.settings_layout = QVBoxLayout(self.settings_container)
        self.settings_layout.setContentsMargins(0, SPACE_S, SPACE_S, SPACE_L)
        self.settings_layout.setSpacing(SPACE_XS)
        self.settings_layout.setAlignment(Qt.AlignmentFlag.AlignTop)
        self.scroll_area.setWidget(self.settings_container)
        page_layout.addWidget(self.scroll_area, 1)
        body.addWidget(page, 1)

        btn_layout = QHBoxLayout()
        btn_layout.setSpacing(SPACE_S)
        self.status_label = QLabel("")
        self.status_label.setObjectName(STATUS_LABEL_OBJECT_NAME)
        btn_layout.addWidget(self.status_label, 1)
        btn_close = make_lucide_push_button("Close", CANCEL_BUTTON_ICON)
        btn_close.setObjectName(CLOSE_BUTTON_OBJECT_NAME)
        btn_close.setAutoDefault(False)
        btn_close.setDefault(False)
        btn_close.clicked.connect(self.reject)
        style_cancel_button(btn_close)
        btn_save = make_lucide_push_button("Save all", SAVE_BUTTON_ICON)
        style_accept_button(btn_save)
        btn_save.setObjectName(SAVE_ALL_BUTTON_OBJECT_NAME)
        btn_save.setAutoDefault(False)
        btn_save.setDefault(False)
        btn_save.clicked.connect(self._on_save)
        btn_layout.addWidget(btn_close)
        btn_layout.addWidget(btn_save)
        layout.addLayout(btn_layout)

        first = next(iter(self.categories), "")
        if first:
            self.list_categories.set_current(first)
            self._render_category(first)

    def _show_restart_required(self, keys: list[str]) -> None:
        """Tell the user that saved keys apply only after an application restart.

        Args:

        - `keys` (`list[str]`): Config keys that changed and require a restart.

        """
        listed = "\n".join(f"• {key}" for key in keys)
        box = QMessageBox(self)
        box.setIcon(QMessageBox.Icon.Information)
        box.setWindowTitle("Restart required")
        if len(keys) == 1:
            box.setText(f'To apply "{keys[0]}", restart the application.')
        else:
            box.setText("To apply these settings, restart the application.")
            box.setInformativeText(listed)
        restart_button = box.addButton("Restart now", QMessageBox.ButtonRole.AcceptRole)
        box.addButton("Later", QMessageBox.ButtonRole.RejectRole)
        box.exec()
        if box.clickedButton() is restart_button and not restart_current_application():
            QMessageBox.warning(
                self,
                "Restart failed",
                "Could not start a new process. Restart the app manually.",
            )

    def _snippet_path_text(self, widget_key: str) -> str:
        widget = self.input_widgets.get(widget_key)
        if isinstance(widget, QLineEdit):
            return widget.text()
        cat_name, key = widget_key.split("::", 1)
        value = self.categories.get(cat_name, {}).get(key)
        return str(value) if isinstance(value, str) else ""


class SettingsExtras(Protocol):
    """Optional app-specific cards rendered into a settings category page."""

    def render(self, cat_name: str, layout: QVBoxLayout, *, host: QWidget) -> None:
        """Add widgets for `cat_name` into `layout` (owned by `host`)."""


def assemble_config(categories: dict[str, dict[str, Any]], key_order: list[str]) -> dict[str, Any]:
    """Rebuild a top-level config object, keeping `key_order` and snippet strings."""
    general = categories.get("General", {})
    result: dict[str, Any] = {}
    seen: set[str] = set()
    for key in key_order:
        if key in general:
            result[key] = general[key]
            seen.add(key)
        elif key in categories and key != "General":
            result[key] = categories[key]
            seen.add(key)
    for key, value in general.items():
        if key not in seen:
            result[key] = value
            seen.add(key)
    result.update({key: value for key, value in categories.items() if key != "General" and key not in seen})
    return result


def config_key_belongs_to_app(key: str, app_id: str) -> bool:
    """Return whether a top-level or nested setting key belongs to `app_id`."""
    key_norm = key.lower().replace("-", "_")
    app_norm = app_id.lower().replace("-", "_")
    if key_norm in {app_norm, f"sqlite_{app_norm}"} or key_norm.startswith(f"{app_norm}_"):
        return True
    return any(key_norm.startswith(prefix) for prefix in _APP_EXTRA_KEY_PREFIXES.get(app_norm, ()))


def filter_config_categories(categories: dict[str, dict[str, Any]], app_id: str) -> dict[str, dict[str, Any]]:
    """Keep only settings that belong to `app_id`, preserving category order."""
    result: dict[str, dict[str, Any]] = {}
    for cat_name, settings in categories.items():
        if cat_name == "General":
            filtered = {key: value for key, value in settings.items() if config_key_belongs_to_app(key, app_id)}
        elif config_key_belongs_to_app(cat_name, app_id):
            filtered = settings
        else:
            filtered = {
                key: value for key, value in settings.items() if nested_setting_belongs_to_app(cat_name, key, app_id)
            }
        if filtered:
            result[cat_name] = filtered
    return result


def folder_path_from_text(text: str) -> Path | None:
    """Return an existing directory for `text`, or `None` if it is not a folder."""
    stripped = text.strip()
    if not stripped or stripped.startswith("snippet:"):
        return None
    path = Path(stripped).expanduser()
    try:
        if path.is_dir():
            return path
    except OSError:
        return None
    return None


def is_folder_path_setting(key: str, value: object) -> bool:
    """Return whether a setting is a folder path (by value or by key name)."""
    if not isinstance(value, str):
        return False
    if folder_path_from_text(value) is not None:
        return True
    return _is_folder_path_key(key, value)


def is_hotkey_bindings_setting(key: str, value: object) -> bool:
    """Return whether a setting is a list of action-hotkey bindings."""
    if not isinstance(value, list):
        return False
    key_norm = key.lower().replace("-", "_")
    if key_norm == "hotkeys":
        return not value or all(isinstance(item, dict) for item in value)
    return bool(value) and all(_is_hotkey_binding_item(item) for item in value)


def is_hotkey_setting(key: str, value: object) -> bool:
    """Return whether a setting is a keyboard shortcut string."""
    if not isinstance(value, str):
        return False
    if _is_hotkey_key_name(key):
        return True
    return is_hotkey_string(value)


def is_hotkey_string(value: object) -> bool:
    """Return whether `value` looks like a portable key combination (`Ctrl+Shift+F1`)."""
    if not isinstance(value, str):
        return False
    parts = [part.strip().lower() for part in value.strip().split("+") if part.strip()]
    if len(parts) < _MIN_HOTKEY_PARTS:
        return False
    key = parts[-1]
    modifiers = parts[:-1]
    if not modifiers or not all(part in _HOTKEY_MODIFIERS for part in modifiers):
        return False
    if key in _HOTKEY_MODIFIERS:
        return False
    if key in _HOTKEY_SPECIAL_KEYS:
        return True
    if len(key) == 1 and key.isalnum():
        return True
    return key.startswith("f") and key[1:].isdigit()


def is_snippet_setting(value: object) -> bool:
    """Return whether a setting value is a `snippet:` file reference."""
    return isinstance(value, str) and snippet_path_from_text(value) is not None


def load_raw_config(path: str | Path) -> dict[str, Any]:
    """Load `config.json` without expanding `snippet:` values."""
    loaded = h.dev.config_load(path, resolve_snippets=False)
    if not isinstance(loaded, dict):
        msg = f"Config root must be a JSON object: {path}"
        raise TypeError(msg)
    return loaded


def merge_filtered_config(full_config: dict[str, Any], assembled: dict[str, Any]) -> dict[str, Any]:
    """Write filtered editor values back into `full_config` without dropping other keys."""
    result = copy.deepcopy(full_config)
    for key, value in assembled.items():
        existing = result.get(key)
        if isinstance(value, dict) and isinstance(existing, dict):
            merged = dict(existing)
            merged.update(value)
            result[key] = merged
        else:
            result[key] = value
    return result


def nested_setting_belongs_to_app(category: str, key: str, app_id: str) -> bool:
    """Return whether a key inside a nested config object belongs to `app_id`."""
    if category == "apps" and key in SHARED_APPS_SETTING_KEYS:
        return app_id in TRACKER_APP_IDS
    return config_key_belongs_to_app(key, app_id)


def open_config_json_in_editor(
    *,
    config_path: str | Path | None = None,
    preferred_editor: str | None = None,
) -> list[str]:
    """Open `config.json` in the configured editor.

    Loaded lazily so this module can finish importing before the development
    action package imports `SettingsEditorDialog`.

    Args:

    - `config_path` (`str | Path | None`): Config file to open. Defaults to the app config.
    - `preferred_editor` (`str | None`): Editor command to try first.

    Returns:

    - `list[str]`: Status lines from the open attempt.

    """
    from harrix_swiss_knife.actions.development.open_config_json import (  # noqa: PLC0415
        open_config_json_in_editor as open_in_development,
    )

    return open_in_development(config_path=config_path, preferred_editor=preferred_editor)


def snippet_path_from_text(text: str, *, project_root: Path | None = None) -> Path | None:
    """Return the project-relative snippet path, or `None` if `text` is not a snippet."""
    stripped = text.strip()
    if not stripped.startswith(_SNIPPET_PREFIX):
        return None
    relative = stripped.removeprefix(_SNIPPET_PREFIX).strip()
    if not relative:
        return None
    root = project_root if project_root is not None else get_project_root()
    return root / relative


def _category_description(cat_name: str) -> str:
    """Return the page caption for a settings category."""
    return _CATEGORY_DESCRIPTIONS.get(cat_name, _DEFAULT_CATEGORY_DESCRIPTION)


def _is_advanced_setting(key: str, value: object) -> bool:
    """Return whether a setting belongs in an expander instead of a compact card."""
    if is_hotkey_bindings_setting(key, value):
        return True
    if isinstance(value, str) and is_snippet_setting(value):
        return True
    return not isinstance(value, bool | int | float | str)


def _is_folder_path_key(key: str, value: str) -> bool:
    key_norm = key.lower().replace("-", "_")
    if key_norm in _FILE_PATH_KEYS or key_norm.startswith(_FILE_PATH_KEY_PREFIXES):
        return False
    if Path(value).suffix.lower() in _FILE_PATH_SUFFIXES:
        return False
    return key_norm.startswith("path_") or key_norm.endswith(("_root", "_folder", "_dir")) or "folder" in key_norm


def _is_hotkey_binding_item(item: object) -> bool:
    if not isinstance(item, dict):
        return False
    if not str(item.get("action") or "").strip():
        return False
    return item.get("hotkeys") is not None or item.get("hotkey") is not None


def _is_hotkey_key_name(key: str) -> bool:
    key_norm = key.lower().replace("-", "_")
    return key_norm == "hotkey" or key_norm.endswith("_hotkey")


def _setting_description(key: str, value: object) -> str:
    """Return a short secondary caption for a setting card."""
    known = _SETTING_DESCRIPTIONS.get(key)
    if known is not None:
        return known
    if isinstance(value, bool):
        return "On or off"
    if is_hotkey_bindings_setting(key, value):
        return "Action shortcuts"
    if is_hotkey_setting(key, value):
        return "Keyboard shortcut"
    if isinstance(value, str) and is_snippet_setting(value):
        return "Snippet file path and content"
    if isinstance(value, str) and is_folder_path_setting(key, value):
        return "Folder path"
    if isinstance(value, bool | int | float | str):
        return type(value).__name__
    return "JSON value"


def _setting_icon(key: str, value: object) -> str:
    """Return a Lucide icon ID for a setting card."""
    known = _SETTING_ICONS.get(key)
    if known is not None:
        return known
    if isinstance(value, bool):
        return "toggle-left"
    if is_hotkey_bindings_setting(key, value) or is_hotkey_setting(key, value):
        return "keyboard"
    if isinstance(value, str) and is_snippet_setting(value):
        return "file-code"
    if isinstance(value, str) and is_folder_path_setting(key, value):
        return "folder"
    if isinstance(value, (int, float)):
        return "hash"
    if isinstance(value, str):
        return "text"
    return "braces"


def _setting_title(key: str) -> str:
    """Return a human-readable card title for `key`."""
    return _SETTING_TITLES.get(key, key)


_SETTING_DESCRIPTIONS: dict[str, str] = {
    "beat_saber_clear_goal": (
        "When a chart counts as done for album cards, song detail colors, and Missing mode. "
        "Relaxed Expert is the default: Easy-Hard need SS Full Combo; Expert and Expert+ need any clear."
    ),
    "beat_saber_clear_goal_require_screenshot": (
        "When on, a chart counts as done for the clear goal only if that device also has a "
        "leaderboard screenshot file. Percentages, Missing mode, and album colors use the same rule."
    ),
    "beat_saber_new_clear_sync_window": (
        "How many recent Sync/Export saves per device (PC and Quest separately) still count as New. "
        "Default 3: clears from the last three PC syncs and the last three Quest syncs show the New badge."
    ),
    "finance_ai_screenshot_fab_enabled": "Floating Add with AI screenshot button",
    "path_notepad_pp_hunspell_usr": "Notepad++ DSpellCheck Hunspell user dictionary (.usr)",
}
_SETTING_ICONS: dict[str, str] = {
    "beat_saber_clear_goal": "trophy",
    "beat_saber_clear_goal_require_screenshot": "camera",
    "beat_saber_new_clear_sync_window": "history",
    "finance_ai_screenshot_fab_enabled": "camera",
    "path_notepad_pp_hunspell_usr": "notebook-pen",
}
_SETTING_TITLES: dict[str, str] = {
    "beat_saber_clear_goal": "Clear goal",
    "beat_saber_clear_goal_require_screenshot": "Require screenshot",
    "beat_saber_new_clear_sync_window": "New badge sync window",
}
_SETTING_CHOICES: dict[str, tuple[tuple[str, str], ...]] = {
    "beat_saber_clear_goal": CLEAR_GOAL_CHOICES,
}


if TYPE_CHECKING:
    from PySide6.QtGui import QFocusEvent, QKeyEvent, QResizeEvent, QShowEvent


OPEN_FOLDER_BUTTON_OBJECT_NAME = "settingsOpenFolderButton"
OPEN_JSON_BUTTON_OBJECT_NAME = "settingsOpenJsonButton"
OPEN_SNIPPET_BUTTON_OBJECT_NAME = "settingsOpenSnippetButton"
SNIPPET_CONTENT_OBJECT_NAME = "settingsSnippetContent"
FIELD_SAVE_BUTTON_OBJECT_NAME = "settingsFieldSaveButton"
OPEN_JSON_BUTTON_ICON = "braces"
OPEN_SNIPPET_BUTTON_ICON = "notebook-pen"
_SNIPPET_PREFIX = "snippet:"
STATUS_LABEL_OBJECT_NAME = "settingsSaveStatus"
CLOSE_BUTTON_OBJECT_NAME = "settingsCloseButton"
SAVE_ALL_BUTTON_OBJECT_NAME = "settingsSaveAllButton"
HOTKEY_EDIT_OBJECT_NAME = "settingsHotkeyEdit"
HOTKEY_ACTION_OBJECT_NAME = "settingsHotkeyAction"
HOTKEY_BINDINGS_OBJECT_NAME = "settingsHotkeyBindings"
ADD_HOTKEY_BUTTON_OBJECT_NAME = "settingsAddHotkeyButton"
REMOVE_HOTKEY_BUTTON_OBJECT_NAME = "settingsRemoveHotkeyButton"

_MIN_HOTKEY_PARTS = 2
_HOTKEY_MODIFIERS = frozenset({"alt", "cmd", "command", "control", "ctrl", "meta", "shift", "win"})
_HOTKEY_SPECIAL_KEYS = frozenset(
    {
        "backspace",
        "delete",
        "down",
        "end",
        "enter",
        "esc",
        "escape",
        "home",
        "ins",
        "insert",
        "left",
        "minus",
        "pagedown",
        "pageup",
        "plus",
        "return",
        "right",
        "space",
        "tab",
        "up",
    }
)
_MODIFIER_KEYS = frozenset(
    {
        Qt.Key.Key_Alt,
        Qt.Key.Key_Control,
        Qt.Key.Key_Meta,
        Qt.Key.Key_Shift,
        Qt.Key.Key_unknown,
    }
)

_FILE_PATH_KEYS = frozenset({"path_totalcmd_ini"})
_FILE_PATH_KEY_PREFIXES = ("sqlite_", "vscode_workspace")
_FILE_PATH_SUFFIXES = frozenset(
    {
        ".code-workspace",
        ".db",
        ".ini",
        ".json",
        ".md",
        ".sqlite",
        ".txt",
        ".yaml",
        ".yml",
    }
)
SHARED_APPS_SETTING_KEYS = frozenset({"initial_count", "load_more_count", "local_language"})
TRACKER_APP_IDS = frozenset({"finance", "fitness", "food", "habits"})
_APP_EXTRA_KEY_PREFIXES: dict[str, tuple[str, ...]] = {
    "habits": ("habit_", "path_habit_"),
    "icons": ("path_vector_icons", "vector_icons_"),
}
