"""Shared Qt dialog widgets for action dialogs."""

from __future__ import annotations

import contextlib
from html import escape

from PySide6.QtCore import QModelIndex, QPersistentModelIndex, QSize, Qt
from PySide6.QtGui import QPainter, QPalette, QShowEvent, QTextDocument
from PySide6.QtWidgets import (
    QCheckBox,
    QDialog,
    QDialogButtonBox,
    QFileDialog,
    QHBoxLayout,
    QLabel,
    QLineEdit,
    QListWidget,
    QSizePolicy,
    QStyle,
    QStyledItemDelegate,
    QStyleOptionViewItem,
    QVBoxLayout,
    QWidget,
)

from harrix_swiss_knife import qt_modality
from harrix_swiss_knife.actions.common.dialog_geometry import (
    apply_adaptive_dialog_size,
    fit_widget_height,
    list_content_height,
)
from harrix_swiss_knife.apps.common.ui_chrome import (
    MUTED_TEXT,
    drop_zone_qss,
    muted_caption_qss,
    selection_chrome_colors,
)
from harrix_swiss_knife.apps.common.widgets.drop_zone_drag_feedback import watch_external_file_drag
from harrix_swiss_knife.apps.common.widgets.path_drop_helpers import install_url_drop_handlers
from harrix_swiss_knife.fluent.theme import bind_theme, enable_fluent_theme
from harrix_swiss_knife.qt_app_font import APP_FONT_FAMILY
from harrix_swiss_knife.qt_lucide_icon import CLEAR_BUTTON_ICON, apply_lucide_dialog_buttons, make_lucide_push_button

_FILES_LIST_MAX_HEIGHT = 100
_DROP_AREA_MIN_HEIGHT = 150
_DRAG_DROP_THEME_FLAG = "_drag_drop_file_dialog_theme_bound"


class ChoiceWithDescriptionDelegate(QStyledItemDelegate):
    """Custom delegate for displaying choices with descriptions in different font sizes."""

    MIN_LINES_FOR_DESCRIPTION = 2

    def paint(
        self,
        painter: QPainter,
        option: QStyleOptionViewItem,
        index: QModelIndex | QPersistentModelIndex,
    ) -> None:
        """Render choice title + description with rich text."""
        painter.save()

        text = index.data(Qt.ItemDataRole.DisplayRole)
        if not text:
            painter.restore()
            return

        lines = text.split("\n")
        if len(lines) < self.MIN_LINES_FOR_DESCRIPTION:
            super().paint(painter, option, index)
            painter.restore()
            return

        choice = lines[0]
        description = "\n".join(lines[1:]).strip()

        is_selected = option.state & QStyle.StateFlag.State_Selected
        is_hovered = option.state & QStyle.StateFlag.State_MouseOver

        if is_selected:
            painter.fillRect(option.rect, option.palette.highlight())
            text_color = option.palette.highlightedText().color()
        elif is_hovered:
            painter.fillRect(option.rect, option.palette.alternateBase())
            text_color = option.palette.text().color()
        else:
            text_color = option.palette.text().color()

        # Escape HTML and preserve line breaks
        escaped_choice = escape(choice)
        escaped_description = escape(description).replace("\n", "<br>")

        html_content = (
            f"<div style=\"font-family: '{APP_FONT_FAMILY}', sans-serif; color: {text_color.name()};\">"
            f'<div style="font-size: 12pt; font-weight: bold; margin-bottom: 2px;">'
            f"{escaped_choice}"
            f"</div>"
            f'<div style="font-size: 9pt; font-style: italic; color: {text_color.name()}; '
            f'opacity: 0.7; margin-left: 10px; white-space: pre-wrap;">'
            f"{escaped_description}"
            f"</div>"
            f"</div>"
        )

        doc = QTextDocument()
        doc.setHtml(html_content)
        doc.setTextWidth(option.rect.width())

        painter.translate(option.rect.topLeft())
        doc.drawContents(painter)

        painter.restore()

    def sizeHint(  # noqa: N802
        self,
        option: QStyleOptionViewItem,
        index: QModelIndex | QPersistentModelIndex,
    ) -> QSize:
        """Return size hint for rich-text item."""
        text = index.data(Qt.ItemDataRole.DisplayRole)
        if not text:
            return super().sizeHint(option, index)

        lines = text.split("\n")
        if len(lines) < self.MIN_LINES_FOR_DESCRIPTION:
            return super().sizeHint(option, index)

        choice = lines[0]
        description = "\n".join(lines[1:]).strip()

        escaped_choice = escape(choice)
        escaped_description = escape(description).replace("\n", "<br>")

        desc_color = _delegate_description_color(option)
        html_content = f"""
        <div style="font-family: '{APP_FONT_FAMILY}', sans-serif;">
            <div style="font-size: 12pt; font-weight: bold; margin-bottom: 2px;">
                {escaped_choice}
            </div>
            <div style="font-size: 9pt; font-style: italic; color: {desc_color};
                margin-left: 10px; white-space: pre-wrap;">
                {escaped_description}
            </div>
        </div>
        """

        doc = QTextDocument()
        doc.setHtml(html_content)
        doc.setTextWidth(option.rect.width())

        doc_size = doc.size()
        return QSize(int(doc_size.width()), int(doc_size.height()) + 5)


class DragDropFileDialog(QDialog):
    """Custom dialog with drag-and-drop support for file selection."""

    def __init__(
        self,
        title: str,
        default_path: str,
        filter_: str,
        target_size: QSize,
        parent: QWidget | None = None,
        *,
        with_resize_option: bool = False,
    ) -> None:
        """Create file-selection dialog with optional resize controls."""
        super().__init__(parent)
        enable_fluent_theme(self)
        self.setWindowTitle(title)
        qt_modality.set_owner_window_modal(self)
        self.setAcceptDrops(True)

        self.default_path = default_path
        self.filter_ = filter_
        self.selected_files: list[str] = []
        self.with_resize_option = with_resize_option
        self._max_size = target_size
        self._target_size = target_size
        self._layout: QVBoxLayout
        self._drop_area_row = 1
        self._external_file_drag = False

        self.setup_ui()
        self._refit_geometry()
        watch_external_file_drag(self, self._on_external_file_drag)

    def add_files(self, file_paths: list[str]) -> None:
        """Add files to selection list (deduplicated)."""
        for file_path in file_paths:
            if file_path not in self.selected_files:
                self.selected_files.append(file_path)
                self.files_list.addItem(file_path)
        self._update_files_list_visibility()
        self._refit_geometry()

    def clear_files(self) -> None:
        """Clear selected files list."""
        self.selected_files.clear()
        self.files_list.clear()
        self._update_files_list_visibility()
        self._refit_geometry()

    def get_max_size(self) -> str | None:
        """Return max size string, or `None` if resize disabled/empty."""
        if not self.get_resize_enabled() or not hasattr(self, "max_size_edit"):
            return None
        text = self.max_size_edit.text().strip()
        return text or None

    def get_resize_enabled(self) -> bool:
        """Return `True` when resize checkbox enabled and checked."""
        if not self.with_resize_option or not hasattr(self, "resize_checkbox"):
            return False
        return self.resize_checkbox.isChecked()

    def get_selected_files(self) -> list[str]:
        """Return selected file paths."""
        return self.selected_files

    def select_files(self) -> None:
        """Open native file dialog and add selected files."""
        filenames, _ = QFileDialog.getOpenFileNames(self, "Select Files", self.default_path, self.filter_)
        if filenames:
            self.add_files(filenames)

    def setup_ui(self) -> None:
        """Build widget layout for drag-drop file selection."""
        layout = QVBoxLayout(self)
        self._layout = layout

        title_label = QLabel("Select files for processing")
        title_label.setStyleSheet("font-size: 14px; font-weight: bold; margin: 10px;")
        title_label.setSizePolicy(QSizePolicy.Policy.Preferred, QSizePolicy.Policy.Fixed)
        layout.addWidget(title_label)

        self.drop_area = QLabel("Drag files here or click 'Select Files' button")
        self._apply_drop_area_qss()
        if not getattr(self, _DRAG_DROP_THEME_FLAG, False):
            bind_theme(self, self._apply_drop_area_qss)
            setattr(self, _DRAG_DROP_THEME_FLAG, True)
        self.drop_area.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.drop_area.setMinimumHeight(_DROP_AREA_MIN_HEIGHT)
        self.drop_area.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        layout.addWidget(self.drop_area)
        self._drop_area_row = layout.indexOf(self.drop_area)
        install_url_drop_handlers(self, self.add_files)
        install_url_drop_handlers(self.drop_area, self.add_files)

        self.files_list = QListWidget()
        self.files_list.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        self.files_list.setVisible(False)
        layout.addWidget(self.files_list)

        if self.with_resize_option:
            resize_layout = QHBoxLayout()
            self.resize_checkbox = QCheckBox("Resize images (max size, px)")
            self.resize_checkbox.setChecked(False)
            resize_layout.addWidget(self.resize_checkbox)
            self.max_size_edit = QLineEdit()
            self.max_size_edit.setPlaceholderText("1024")
            self.max_size_edit.setText("1024")
            self.max_size_edit.setEnabled(False)

            def toggle_max_size_edit(checked: bool) -> None:  # noqa: FBT001
                self.max_size_edit.setEnabled(checked)

            self.resize_checkbox.toggled.connect(toggle_max_size_edit)
            resize_layout.addWidget(self.max_size_edit)
            resize_layout.addStretch()
            layout.addLayout(resize_layout)

        buttons_layout = QHBoxLayout()

        self.select_files_btn = make_lucide_push_button("Select Files", "folder")
        self.select_files_btn.clicked.connect(self.select_files)
        buttons_layout.addWidget(self.select_files_btn)

        self.clear_btn = make_lucide_push_button("Clear", CLEAR_BUTTON_ICON)
        self.clear_btn.clicked.connect(self.clear_files)
        buttons_layout.addWidget(self.clear_btn)

        buttons_layout.addStretch()

        self.button_box = QDialogButtonBox(QDialogButtonBox.StandardButton.Ok | QDialogButtonBox.StandardButton.Cancel)
        apply_lucide_dialog_buttons(self.button_box)
        self.button_box.accepted.connect(self.accept)
        self.button_box.rejected.connect(self.reject)
        buttons_layout.addWidget(self.button_box)

        layout.addLayout(buttons_layout)

    def showEvent(self, event: QShowEvent) -> None:  # noqa: D102, N802
        super().showEvent(event)
        self.setMinimumWidth(self._target_size.width())
        self.resize(self._target_size)

    def _apply_drop_area_qss(self) -> None:
        _fill, hover, border, _text = selection_chrome_colors()
        empty = drop_zone_qss(padding="40px", radius=10, focused=self._external_file_drag)
        label_props = muted_caption_qss(bold=False, extra="text-align: center; font-size: 12px;")
        self.drop_area.setStyleSheet(
            f"""
            {empty}
            QLabel {{
                {label_props}
            }}
            QLabel:hover {{
                border-color: {border};
                background-color: {hover};
            }}
            """.strip()
        )

    def _on_external_file_drag(self, active: bool) -> None:  # noqa: FBT001
        self._external_file_drag = active
        self._apply_drop_area_qss()

    def _refit_geometry(self) -> None:
        """Recompute adaptive dialog size from current content."""
        if self.files_list.isVisible() and self.files_list.count() > 0:
            fit_widget_height(
                self.files_list,
                list_content_height(self.files_list),
                minimum=24,
                maximum=_FILES_LIST_MAX_HEIGHT,
            )
        self._target_size = apply_adaptive_dialog_size(
            self,
            self._layout,
            target=self._max_size,
            stretch_row=self._drop_area_row,
        )

    def _update_files_list_visibility(self) -> None:
        """Show file list only when it has selected files."""
        self.files_list.setVisible(bool(self.selected_files))


class StandardActionDialog(QDialog):
    """QDialog that reapplies target size when shown (Windows may ignore initial `resize()`)."""

    def __init__(self, target_size: QSize, parent: QWidget | None = None) -> None:  # noqa: D107
        super().__init__(parent)
        enable_fluent_theme(self)
        self._target_size = target_size

    def set_target_size(self, size: QSize) -> None:
        """Store size reapplied in `showEvent` (adaptive height after layout)."""
        self._target_size = size

    def showEvent(self, event: QShowEvent) -> None:  # noqa: D102, N802
        super().showEvent(event)
        self.setMinimumWidth(self._target_size.width())
        self.resize(self._target_size)


def _delegate_description_color(option: QStyleOptionViewItem) -> str:
    with contextlib.suppress(Exception):
        from harrix_swiss_knife.fluent.theme import FluentTheme, css, mix  # noqa: PLC0415

        palette = FluentTheme.instance().palette()
        if palette.dark:
            return css(mix(palette.window_bg, palette.text_secondary))
    color = option.palette.color(QPalette.ColorRole.PlaceholderText)
    if color.alpha() > 0:
        return color.name()
    return MUTED_TEXT
