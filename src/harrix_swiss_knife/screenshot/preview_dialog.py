"""Non-modal screenshot preview window with tabs and annotation tools."""

from __future__ import annotations

from pathlib import Path
from tempfile import NamedTemporaryFile, TemporaryDirectory
from typing import TYPE_CHECKING, Literal, cast

import harrix_pylib as h
from PySide6.QtCore import QSize, QStandardPaths, Qt, QTimer
from PySide6.QtGui import QCloseEvent, QColor, QIcon, QImage, QKeyEvent, QKeySequence, QPainter, QPixmap, QShortcut
from PySide6.QtPrintSupport import QPrintDialog, QPrinter
from PySide6.QtWidgets import (
    QAbstractSpinBox,
    QApplication,
    QButtonGroup,
    QColorDialog,
    QComboBox,
    QDialog,
    QFileDialog,
    QFormLayout,
    QHBoxLayout,
    QInputDialog,
    QLineEdit,
    QMainWindow,
    QMessageBox,
    QPlainTextEdit,
    QSizePolicy,
    QTabBar,
    QTabWidget,
    QTextEdit,
    QVBoxLayout,
    QWidget,
)
from shiboken6 import isValid

from harrix_swiss_knife.actions.common.raster_optimize import process_png_to_avif
from harrix_swiss_knife.actions.common.text_result_dialog import (
    ASK_AI_BUTTON_ICON,
    ASK_AI_BUTTON_LABEL,
    CANCEL_BUTTON_LABEL,
    COPY_BUTTON_LABEL,
    OK_BUTTON_LABEL,
)
from harrix_swiss_knife.apps.common import message_box
from harrix_swiss_knife.apps.common.keyboard_shortcuts import (
    ShortcutHelpEntry,
    add_keyboard_shortcuts_help_action,
    collect_documented_shortcuts,
    install_documented_shortcut,
    merge_shortcut_help,
    show_keyboard_shortcuts_help,
)
from harrix_swiss_knife.apps.common.qt_main_window import apply_app_window_size_and_position
from harrix_swiss_knife.fluent.app_chrome import (
    CAPTION_TABS_PROPERTY,
    install_fluent_app_window,
    install_fluent_dialog_chrome,
    prepare_fluent_app_window,
)
from harrix_swiss_knife.fluent.style import (
    css,
    list_item_hover,
    list_item_selected,
    subtle_button_qss,
)
from harrix_swiss_knife.fluent.theme import palette_for
from harrix_swiss_knife.fluent.tokens import CONTROL_HEIGHT, ICON_SIZE_LARGE, SPACE_S, SPACE_XS
from harrix_swiss_knife.fluent.widgets.buttons import (
    FluentCheckBox,
    FluentIconButton,
    FluentPrimaryButton,
    FluentPushButton,
    FluentSplitButton,
    FluentToolButton,
)
from harrix_swiss_knife.fluent.widgets.enums import TextRole
from harrix_swiss_knife.fluent.widgets.inputs import FluentSpinBox
from harrix_swiss_knife.fluent.widgets.menus import FluentMenu, FluentMenuBar
from harrix_swiss_knife.fluent.widgets.text_base import FluentText
from harrix_swiss_knife.installer.icon_assets import apply_window_icon
from harrix_swiss_knife.paths import get_config_path_str, get_temp_config_path
from harrix_swiss_knife.qt_lucide_icon import (
    AI_BUTTON_ICON,
    AI_BUTTON_ICON_COLOR,
    CANCEL_BUTTON_ICON,
    COPY_BUTTON_ICON,
    DEFAULT_LUCIDE_MENU_ICON_SIZE,
    OK_BUTTON_ICON,
    SAVE_BUTTON_ICON,
    create_lucide_icon,
)
from harrix_swiss_knife.screenshot.annotation_colors import load_annotation_colors
from harrix_swiss_knife.screenshot.annotations import AnnotationDocument, AnnotationTool
from harrix_swiss_knife.screenshot.color_info import EyedropperColorDialog
from harrix_swiss_knife.screenshot.dated_image_path import images_folder, next_dated_image_path
from harrix_swiss_knife.screenshot.preview_canvas import ScreenshotPreviewCanvas
from harrix_swiss_knife.screenshot.text_style import (
    ScreenshotTextSettings,
    annotation_style_to_settings,
    load_screenshot_text_settings,
    save_screenshot_text_settings,
    settings_to_annotation_style,
)
from harrix_swiss_knife.screenshot.text_toolbar import ScreenshotTextToolbar
from harrix_swiss_knife.screenshot.tool_colors import COLOR_TOOLS, load_tool_colors, save_tool_colors
from harrix_swiss_knife.win11_caption import (
    CAPTION_BUTTON_HEIGHT,
    install_win11_caption,
    refresh_win11_caption,
    try_handle_win11_caption_native_event,
)

if TYPE_CHECKING:
    from collections.abc import Callable

    from PySide6.QtGui import QResizeEvent

_SAVE_BUTTON_ICON = SAVE_BUTTON_ICON
_SAVE_BUTTON_LABEL = "Save as…"
_SAVE_DESKTOP_BUTTON_ICON = "monitor"
_SAVE_DESKTOP_BUTTON_LABEL = "Save to desktop"
_SAVE_ALL_DESKTOP_BUTTON_ICON = "images"
_SAVE_ALL_DESKTOP_BUTTON_LABEL = "Save all to desktop"
_LAST_SAVE_DIR_KEY = "screenshot_last_save_dir"
_SNAP_ENABLED_KEY = "screenshot_annotation_snap"
_ScreenshotFormat = Literal["png", "jpeg", "avif_hq", "avif_optimized"]
_SAVE_FORMATS: tuple[tuple[_ScreenshotFormat, str, str], ...] = (
    ("png", "PNG", "PNG Image (*.png)"),
    ("jpeg", "JPEG", "JPEG Image (*.jpg *.jpeg)"),
    ("avif_hq", "AVIF high quality", "AVIF high quality (*.avif)"),
    ("avif_optimized", "AVIF optimized", "AVIF optimized (*.avif)"),
)
_SAVE_FILE_FILTERS = ";;".join(item[2] for item in _SAVE_FORMATS)
_FORMAT_ICON = "file-image"
_JPEG_QUALITY = 95
_JPEG_SUFFIXES = frozenset({".jpg", ".jpeg"})
_ASK_BUTTON_LABEL = ASK_AI_BUTTON_LABEL
_ASK_BUTTON_ICON = ASK_AI_BUTTON_ICON
_ASK_WITH_NOTE_LABEL = "Ask with note…"
_RECOGNIZE_BUTTON_LABEL = "Recognize"
_RECOGNIZE_BUTTON_ICON = "scan-text"
_REDUCE_BUTTON_LABEL = "Reduce size"
_REDUCE_BUTTON_ICON = "shrink"
_REDUCE_MAX_SIDE = 1024
_PRINT_BUTTON_LABEL = "Print"
_PRINT_BUTTON_ICON = "printer"
_MARKDOWN_AI_ICON = AI_BUTTON_ICON
_MARKDOWN_OCR_ICON = "scan-text"
_TABLE_AI_ICON = "table"
_TRANSLATE_ICON = "languages"
_STATUS_HINT = "Hover a tool for tips · F1 — keyboard shortcuts"
_VK_S = 0x53
_KEY_CYRILLIC_YERU = 0x042B  # Cyrillic yeru (same physical key as Latin S)  # ignore: HP001
_MIN_WINDOW_WIDTH = 480
_MIN_WINDOW_HEIGHT = 360
_DEFAULT_TITLE = "Screenshot"
_DEFAULT_ANNOTATION_COLOR = QColor("#de2b26")

_TOOL_BUTTONS: tuple[tuple[AnnotationTool, str, str], ...] = (
    (AnnotationTool.NONE, "mouse-pointer-2", "Select / view (Shift+click: several)"),
    (AnnotationTool.ARROW, "arrow-right", "Arrow (Shift: 0° / 45°)"),
    (AnnotationTool.RECTANGLE, "square", "Rectangle (Shift: square)"),
    (AnnotationTool.ELLIPSE, "circle", "Ellipse (Shift: circle)"),
    (AnnotationTool.STEP, "list-ordered", "Step — numbered circles"),
    (AnnotationTool.LINE, "minus", "Line (Shift: 0° / 45°)"),
    (AnnotationTool.PEN, "pencil", "Pen"),
    (AnnotationTool.HIGHLIGHT, "highlighter", "Highlight (Shift: square)"),
    (AnnotationTool.BLUR, "droplets", "Blur (Shift: square)"),
    (AnnotationTool.PIXELATE, "grid-3x3", "Pixelate (Shift: square)"),
    (AnnotationTool.SMART_ERASER, "eraser", "Smart eraser (Shift: square)"),
    (AnnotationTool.TEXT, "type", "Text"),
    (AnnotationTool.EYEDROPPER, "pipette", "Eyedropper — click a pixel to copy HEX and open color formats"),
    (AnnotationTool.CROP, "crop", "Crop"),
)

_preview_holder: dict[str, ScreenshotPreviewWindow | None] = {"window": None}


class ScreenshotPreviewWindow(QMainWindow):
    """Normal (non-modal) window that hosts one or more screenshot tabs."""

    def __init__(self, parent: QWidget | None = None) -> None:
        """Build an empty preview window; call `add_image` before showing."""
        super().__init__(parent)
        self.setWindowTitle(_DEFAULT_TITLE)
        apply_window_icon(self)
        self.setMinimumSize(_MIN_WINDOW_WIDTH, _MIN_WINDOW_HEIGHT)
        self.setAttribute(Qt.WidgetAttribute.WA_DeleteOnClose, on=True)
        self._discard_confirm_suppressed = False
        self._text_settings = load_screenshot_text_settings()
        self._tool_colors = load_tool_colors(self._text_settings.color)
        self._color_tool = AnnotationTool.TEXT
        text_color = self._tool_colors[AnnotationTool.TEXT.value]
        self._text_settings.color = text_color
        color = QColor(text_color)
        self._annotation_color = color if color.isValid() else QColor(_DEFAULT_ANNOTATION_COLOR)
        self._tool_buttons: dict[AnnotationTool, FluentIconButton] = {}
        self._color_dialog: EyedropperColorDialog | None = None
        self._color_pick_eyedropper = False
        self._color_pick_return_tool = AnnotationTool.NONE

        central = QWidget(self)
        self.setCentralWidget(central)
        root = QVBoxLayout(central)
        root.setContentsMargins(SPACE_S, SPACE_XS, SPACE_S, SPACE_XS)
        root.setSpacing(SPACE_XS)

        self._tabs = QTabWidget(central)
        self._tabs.setTabsClosable(True)
        self._tabs.setDocumentMode(True)
        self._tabs.setStyleSheet("QTabWidget::pane { border: none; background: transparent; }")
        self._tabs.tabCloseRequested.connect(self._close_tab_at)
        self._tabs.currentChanged.connect(self._on_tab_changed)
        # Keep the widget's own bar hidden. QTabWidget still owns/layout that bar;
        # putting it in the caption lets resize overwrite geometry over the title.
        inner_bar = self._tabs.tabBar()
        inner_bar.hide()
        inner_bar.setFixedHeight(0)
        self._tab_bar = QTabBar()
        self._tab_bar.setObjectName("screenshotCaptionTabs")
        self._tab_bar.setDrawBase(False)
        self._tab_bar.setAutoFillBackground(False)
        self._tab_bar.setExpanding(False)
        self._tab_bar.setTabsClosable(True)
        self._tab_bar.setFixedHeight(CAPTION_BUTTON_HEIGHT)
        self._tab_bar.setSizePolicy(QSizePolicy.Policy.Preferred, QSizePolicy.Policy.Fixed)
        self._tab_bar.setAttribute(Qt.WidgetAttribute.WA_StyledBackground, on=True)
        self._tab_bar.setProperty(CAPTION_TABS_PROPERTY, True)  # noqa: FBT003
        self._tab_bar.hide()
        self._tab_bar.currentChanged.connect(self._on_caption_tab_changed)
        self._tab_bar.tabCloseRequested.connect(self._close_tab_at)
        self._caption_tabs_stretch = QWidget()
        self._caption_tabs_stretch.setObjectName("captionTabsStretch")
        self._caption_tabs_stretch.setFixedHeight(CAPTION_BUTTON_HEIGHT)
        self._caption_tabs_stretch.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)

        body = QHBoxLayout()
        body.setSpacing(SPACE_S)

        tools_host = QWidget(central)
        tools_host.setSizePolicy(QSizePolicy.Policy.Fixed, QSizePolicy.Policy.Expanding)
        tools_layout = QVBoxLayout(tools_host)
        tools_layout.setContentsMargins(0, 0, 0, 0)
        tools_layout.setSpacing(SPACE_XS)
        tools_layout.setAlignment(Qt.AlignmentFlag.AlignTop | Qt.AlignmentFlag.AlignHCenter)
        self._tool_group = QButtonGroup(self)
        self._tool_group.setExclusive(True)
        eyedropper_button: FluentIconButton | None = None
        for tool, icon_name, tip in _TOOL_BUTTONS:
            button = _annotation_tool_button(icon_name, tip, tools_host)
            button.setCheckable(True)
            if tool == AnnotationTool.NONE:
                button.setChecked(True)
            self._tool_group.addButton(button)
            self._tool_buttons[tool] = button
            button.clicked.connect(lambda _checked=False, t=tool: self._set_tool(t))
            if tool == AnnotationTool.EYEDROPPER:
                eyedropper_button = button
                continue
            tools_layout.addWidget(button)

        self._undo_button = _annotation_tool_button("undo-2", "Undo", tools_host)
        self._undo_button.clicked.connect(self._undo)
        tools_layout.addWidget(self._undo_button)

        self._snap_enabled = _load_snap_enabled()
        self._snap_button = _annotation_tool_button(
            "magnet",
            "Snap to edges (Alt: hold to disable)",
            tools_host,
        )
        self._snap_button.setCheckable(True)
        self._snap_button.setChecked(self._snap_enabled)
        self._snap_button.toggled.connect(self._on_snap_toggled)
        tools_layout.addWidget(self._snap_button)
        self._sync_snap_button_tooltip()

        self._color_menu = FluentMenu("", tools_host)
        self._color_button = FluentToolButton("", tools_host, menu=self._color_menu)
        self._color_button.setToolTip("Tool color")
        self._color_button.setFixedSize(CONTROL_HEIGHT, CONTROL_HEIGHT)
        self._rebuild_color_menu()
        self._update_color_button()
        tools_layout.addWidget(self._color_button)
        if eyedropper_button is not None:
            tools_layout.addWidget(eyedropper_button)
        tools_layout.addStretch(1)

        self._tools_host = tools_host
        body.addWidget(tools_host, 0)

        content = QVBoxLayout()
        content.setSpacing(SPACE_XS)

        text_bar_host = QWidget(central)
        text_bar_row = QHBoxLayout(text_bar_host)
        text_bar_row.setContentsMargins(0, 0, 0, 0)
        text_bar_row.addStretch(1)
        self._text_toolbar = ScreenshotTextToolbar(text_bar_host)
        self._text_toolbar.set_settings(self._text_settings)
        self._text_toolbar.settings_changed.connect(self._on_text_settings_changed)
        text_bar_row.addWidget(self._text_toolbar, 0, Qt.AlignmentFlag.AlignHCenter)
        text_bar_row.addStretch(1)
        self._text_bar_host = text_bar_host
        text_bar_host.hide()
        content.addWidget(text_bar_host)
        content.addWidget(self._tabs, stretch=1)

        footer = QVBoxLayout()
        footer.setSpacing(SPACE_XS)
        footer.setContentsMargins(0, 0, 0, 0)

        footer_row = QHBoxLayout()
        footer_row.setSpacing(SPACE_S)
        footer_row.setContentsMargins(0, 0, 0, 0)
        # Idle hint is hidden; only mode/result messages show beside the buttons.
        self._status_label = FluentText("", central, role=TextRole.SECONDARY, word_wrap=False)
        self._status_label.setObjectName("screenshotFooterStatus")
        self._status_label.setSizePolicy(QSizePolicy.Policy.Preferred, QSizePolicy.Policy.Preferred)
        self._status_label.setMaximumWidth(360)
        self._status_label.setAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)
        self._status_label.hide()
        footer_row.addWidget(self._status_label, 0, Qt.AlignmentFlag.AlignVCenter)

        buttons_host = _ScreenshotFooterActionsHost(central, self._relayout_footer_actions)
        buttons_host.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        self._buttons_host = buttons_host
        self._buttons = QHBoxLayout(buttons_host)
        self._buttons.setContentsMargins(0, 0, 0, 0)
        self._buttons.setSpacing(SPACE_XS)
        self._buttons.addStretch(1)
        self._action_buttons: list[FluentPushButton | FluentPrimaryButton | FluentSplitButton] = []
        self._footer_unavailable: set[QWidget] = set()
        self._more_menu = FluentMenu("", self)
        self._more = FluentToolButton("", buttons_host, icon="ellipsis", menu=self._more_menu)
        self._more.setToolTip("More")
        self._more.setFixedSize(CONTROL_HEIGHT, CONTROL_HEIGHT)
        self._more.hide()
        self._add_footer_button(
            FluentPushButton(COPY_BUTTON_LABEL, icon=COPY_BUTTON_ICON),
            self._copy_to_clipboard,
        )
        self._add_save_menu_button(
            _SAVE_DESKTOP_BUTTON_LABEL,
            _SAVE_DESKTOP_BUTTON_ICON,
            "Save as YYYY-MM-DD_NN in Desktop/Screenshots. Choose PNG, JPEG, or AVIF.",
            self._save_to_desktop,
        )
        self._save_all_desktop_button = self._add_save_menu_button(
            _SAVE_ALL_DESKTOP_BUTTON_LABEL,
            _SAVE_ALL_DESKTOP_BUTTON_ICON,
            "Save every tab as YYYY-MM-DD_NN in Desktop/Screenshots. Choose PNG, JPEG, or AVIF.",
            self._save_all_to_desktop,
        )
        self._footer_unavailable.add(self._save_all_desktop_button)
        self._save_all_desktop_button.hide()
        self._add_save_menu_button(
            _SAVE_BUTTON_LABEL,
            _SAVE_BUTTON_ICON,
            "Choose a format, then pick where to save the screenshot.",
            self._save_as,
        )
        self._add_ask_menu_button()
        self._add_recognize_menu_button()
        self._add_reduce_size_menu_button()
        self._add_footer_button(
            FluentPushButton(_PRINT_BUTTON_LABEL, icon=_PRINT_BUTTON_ICON),
            self._print_screenshot,
        )
        self._add_footer_button(
            FluentPrimaryButton(OK_BUTTON_LABEL, icon=OK_BUTTON_ICON),
            self._close_current_tab,
        )
        ok_index = self._buttons.indexOf(self._action_buttons[-1])
        self._buttons.insertWidget(ok_index, self._more)
        footer_row.addWidget(buttons_host, stretch=1)
        footer.addLayout(footer_row)

        self._crop_bar = QWidget(central)
        crop_row = QHBoxLayout(self._crop_bar)
        crop_row.setContentsMargins(0, 0, 0, 0)
        crop_row.addStretch(1)
        self._crop_cancel_button = FluentPushButton(CANCEL_BUTTON_LABEL, icon=CANCEL_BUTTON_ICON)
        self._crop_cancel_button.setToolTip("Cancel crop (Esc)")
        self._crop_cancel_button.clicked.connect(self._cancel_crop)
        crop_row.addWidget(self._crop_cancel_button)
        self._crop_ok_button = FluentPrimaryButton(OK_BUTTON_LABEL, icon=OK_BUTTON_ICON)
        self._crop_ok_button.setToolTip("Apply crop (Enter)")
        self._crop_ok_button.setEnabled(False)
        self._crop_ok_button.clicked.connect(self._confirm_crop)
        crop_row.addWidget(self._crop_ok_button)
        crop_row.addStretch(1)
        self._crop_bar.hide()
        footer.addWidget(self._crop_bar)
        content.addLayout(footer)
        body.addLayout(content, stretch=1)
        root.addLayout(body, stretch=1)

        install_documented_shortcut(
            self,
            QKeySequence.StandardKey.Save,
            self._save_to_images,
            description="Save the current tab image to the images folder",
            category="File",
        )
        install_documented_shortcut(
            self,
            QKeySequence.StandardKey.Print,
            self._print_screenshot,
            description="Print the current screenshot",
            category="File",
        )
        install_documented_shortcut(
            self,
            QKeySequence.StandardKey.Undo,
            self._undo,
            description="Undo the last annotation change",
            category="Edit",
        )
        install_documented_shortcut(
            self,
            QKeySequence.StandardKey.Redo,
            self._redo,
            description="Redo the last undone annotation change",
            category="Edit",
        )
        install_documented_shortcut(
            self,
            QKeySequence.StandardKey.Cut,
            self._cut_annotations,
            description="Cut selected annotations",
            category="Edit",
        )
        install_documented_shortcut(
            self,
            QKeySequence.StandardKey.Copy,
            self._copy_annotations,
            description="Copy selected annotations",
            category="Edit",
        )
        install_documented_shortcut(
            self,
            QKeySequence.StandardKey.Paste,
            self._paste_annotations,
            description="Paste annotations",
            category="Edit",
        )
        for sequence, slot, description in (
            ("Ctrl+D", self._duplicate_annotations, "Duplicate selected annotations"),
            ("Shift+Delete", self._delete_all_annotations, "Delete all annotations on the current tab"),
            ("Ctrl+Shift+F", self._flatten_annotations, "Flatten annotations into the image"),
            ("Home", self._bring_to_front, "Bring selected annotations to front"),
            ("PgUp", self._bring_forward, "Bring selected annotations forward"),
            ("PgDown", self._send_backward, "Send selected annotations backward"),
            ("End", self._send_to_back, "Send selected annotations to back"),
        ):
            install_documented_shortcut(
                self,
                sequence,
                slot,
                description=description,
                category="Edit",
            )
        self._install_zoom_shortcuts()
        install_documented_shortcut(
            self,
            QKeySequence.StandardKey.HelpContents,
            self._show_keyboard_shortcuts,
            description="Show keyboard shortcuts help",
            category="Help",
        )
        self._build_help_menu()
        prepare_fluent_app_window(self)
        install_win11_caption(self, trailing_widgets=[self._tab_bar, self._caption_tabs_stretch])
        install_fluent_app_window(self)
        self._tab_bar.setDrawBase(False)
        self._tab_bar.setAutoFillBackground(False)
        self._refresh_annotation_tool_icons()
        apply_app_window_size_and_position(self)
        QTimer.singleShot(0, self._refit_tools_host)

    def add_image(self, image: QImage) -> None:
        """Append a new tab for `image` and select it."""
        tab = _ScreenshotTab(image, self._tabs)
        tab.canvas.document_changed.connect(lambda t=tab: self._on_document_changed(t))
        tab.canvas.crop_mode_changed.connect(self._on_crop_mode_changed)
        tab.canvas.crop_pending_changed.connect(self._on_crop_pending_changed)
        tab.canvas.color_hovered.connect(self._on_color_hovered)
        tab.canvas.color_picked.connect(self._on_color_picked)
        tab.canvas.text_editing_changed.connect(self._on_text_editing_changed)
        tab.canvas.copy_text_from_image_requested.connect(self._copy_text_from_image)
        tab.canvas.set_snap_enabled(self._snap_enabled)
        tab.canvas.snap_enabled_changed.connect(self._on_canvas_snap_enabled_changed)
        tab.canvas.set_style(style=settings_to_annotation_style(self._text_settings))
        tab.canvas.set_style(color=self._annotation_color)
        index = self._tabs.addTab(tab, self._tab_label(None, self._tabs.count() + 1))
        self._tabs.setCurrentIndex(index)
        self._apply_tool_to_current()
        self._update_window_title()
        self._update_multi_tab_chrome()

    def closeEvent(self, event: QCloseEvent) -> None:  # noqa: N802
        """Ask before discarding unsaved work, then clear the process-wide preview reference."""
        if not getattr(self, "_discard_confirm_suppressed", False) and self._needs_close_confirm():
            tabs = self._iter_tabs()
            if len(tabs) == 1:
                text = "This screenshot has unsaved changes. Close anyway?"
            else:
                text = "There are unsaved screenshots. Close the window anyway?"
            reply = message_box.question(
                self,
                "Close screenshot editor",
                text,
                QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
                QMessageBox.StandardButton.No,
            )
            if reply != QMessageBox.StandardButton.Yes:
                event.ignore()
                return
        if _preview_holder["window"] is self:
            _preview_holder["window"] = None
        super().closeEvent(event)

    def keyPressEvent(self, event: QKeyEvent) -> None:  # noqa: N802
        """Save on Ctrl+S; Delete selected; Enter/Esc for crop."""  # ignore: HP001
        if _focus_accepts_text_input():
            super().keyPressEvent(event)
            return
        tab = self._current_tab()
        if tab is not None and tab.canvas.crop_mode:
            if event.key() in {int(Qt.Key.Key_Return), int(Qt.Key.Key_Enter)} and tab.canvas.crop_pending:
                self._confirm_crop()
                event.accept()
                return
            if event.key() == int(Qt.Key.Key_Escape):
                self._cancel_crop()
                event.accept()
                return
        if tab is not None and tab.canvas.tool == AnnotationTool.EYEDROPPER and event.key() == int(Qt.Key.Key_Escape):
            if self._color_pick_eyedropper:
                self._cancel_eyedropper_color_pick()
            else:
                self._set_tool(AnnotationTool.NONE)
            event.accept()
            return
        if (
            tab is not None
            and event.key() in {int(Qt.Key.Key_Delete), int(Qt.Key.Key_Backspace)}
            and not (event.modifiers() & Qt.KeyboardModifier.ShiftModifier)
            and tab.canvas.delete_selected()
        ):
            self._set_status("Annotation deleted · Ctrl+Z undo")
            event.accept()
            return
        if tab is not None and event.key() == int(Qt.Key.Key_Escape) and tab.canvas.clear_selection():
            event.accept()
            return
        if _is_ctrl_s(event):
            self._save_to_images()
            event.accept()
            return
        super().keyPressEvent(event)

    def nativeEvent(self, event_type, message) -> tuple[bool, int]:  # noqa: ANN001, N802
        """Drag, resize, and size the client area for the custom caption bar."""
        handled = try_handle_win11_caption_native_event(self, event_type, message)
        if handled is not None:
            return handled
        return cast("tuple[bool, int]", super().nativeEvent(event_type, message))

    def resizeEvent(self, event: QResizeEvent) -> None:  # noqa: N802
        """Keep the left tool rail one control wide after window resize."""
        super().resizeEvent(event)
        self._refit_tools_host()

    def status_message(self) -> str:
        """Return the current footer status text, or empty when idle."""
        if self._status_label.isHidden():
            return ""
        return self._status_label.text()

    def _add_ask_menu_button(self) -> None:
        """Add a footer split button that sends the screenshot to AI for an answer."""
        menu = FluentMenu("", self)
        ask_action = menu.addAction(_ASK_BUTTON_LABEL)
        ask_action.setIcon(
            create_lucide_icon(_ASK_BUTTON_ICON, DEFAULT_LUCIDE_MENU_ICON_SIZE, color=AI_BUTTON_ICON_COLOR)
        )
        ask_action.triggered.connect(lambda _checked=False: self._run_ask_ai())
        note_action = menu.addAction(_ASK_WITH_NOTE_LABEL)
        note_action.setIcon(
            create_lucide_icon("message-square-plus", DEFAULT_LUCIDE_MENU_ICON_SIZE, color=AI_BUTTON_ICON_COLOR)
        )
        note_action.triggered.connect(lambda _checked=False: self._run_ask_ai_with_note())
        button = FluentSplitButton(_ASK_BUTTON_LABEL, self, icon=_ASK_BUTTON_ICON, menu=menu)
        button.setToolTip("Send the screenshot to AI for an answer. Main: send now. Arrow: add a note first.")
        button.clicked.connect(self._run_ask_ai)
        button.setSizePolicy(QSizePolicy.Policy.Maximum, QSizePolicy.Policy.Fixed)
        self._buttons.addWidget(button)
        self._action_buttons.append(button)

    def _add_footer_button(
        self,
        button: FluentPushButton | FluentPrimaryButton,
        slot: Callable[[], None],
    ) -> None:
        button.setSizePolicy(QSizePolicy.Policy.Maximum, QSizePolicy.Policy.Fixed)
        button.clicked.connect(slot)
        self._buttons.addWidget(button)
        self._action_buttons.append(button)

    def _add_footer_overflow_entry(
        self,
        button: FluentPushButton | FluentPrimaryButton | FluentSplitButton,
    ) -> None:
        """Mirror a hidden footer button (and its split menu) into the More menu."""
        icon_name = getattr(button, "_icon_name", "") or ""
        source_menu = button.menu() if isinstance(button, FluentSplitButton) else None
        if source_menu is None or not source_menu.actions():
            self._more_menu.add_lucide_action(button.text(), icon_name, button.click)
            return
        submenu = self._more_menu.add_sub_menu(button.text(), icon_name)
        submenu.add_lucide_action(button.text(), icon_name, button.click)
        submenu.addSeparator()
        for action in source_menu.actions():
            lucide_name = action.property("hskLucideIcon")
            if isinstance(lucide_name, str) and lucide_name:
                submenu.add_lucide_action(action.text(), lucide_name, action.trigger)
                continue
            proxy = submenu.addAction(action.text())
            if not action.icon().isNull():
                proxy.setIcon(action.icon())
            proxy.triggered.connect(action.trigger)

    def _add_recognize_menu_button(self) -> None:
        """Add a footer split button for text and table recognition."""
        menu = FluentMenu("", self)
        items: tuple[tuple[str, str, str | None, Callable[[], None]], ...] = (
            ("Recognize text (AI)", _MARKDOWN_AI_ICON, AI_BUTTON_ICON_COLOR, self._run_markdown_with_ai),
            ("Recognize table (AI)", _TABLE_AI_ICON, AI_BUTTON_ICON_COLOR, self._run_table_with_ai),
            ("Recognize text (OCR)", _MARKDOWN_OCR_ICON, None, self._run_markdown_with_ocr),
            ("OCR + translate", _TRANSLATE_ICON, None, self._run_ocr_translate),
        )
        for title, icon_name, color, slot in items:
            if color is None:
                menu.add_lucide_action(title, icon_name, slot)
                continue
            action = menu.addAction(title)
            action.setIcon(create_lucide_icon(icon_name, DEFAULT_LUCIDE_MENU_ICON_SIZE, color=color))
            action.triggered.connect(lambda _checked=False, chosen=slot: chosen())
        button = FluentSplitButton(_RECOGNIZE_BUTTON_LABEL, self, icon=_RECOGNIZE_BUTTON_ICON, menu=menu)
        button.setToolTip("Recognize text or a table. Main: AI text. Arrow: AI, OCR, or translate.")
        button.clicked.connect(self._run_markdown_with_ai)
        button.setSizePolicy(QSizePolicy.Policy.Maximum, QSizePolicy.Policy.Fixed)
        self._buttons.addWidget(button)
        self._action_buttons.append(button)

    def _add_reduce_size_menu_button(self) -> None:
        """Add a footer split button for screenshot size reduction."""
        menu = FluentMenu("", self)
        items: tuple[tuple[str, str, Callable[[], None]], ...] = (
            ("Half size", "shrink", self._resize_half),
            ("Max 1024 px", "scaling", self._resize_max_side),
            ("Custom size…", "proportions", self._resize_custom),
        )
        for title, icon_name, slot in items:
            menu.add_lucide_action(title, icon_name, slot)
        button = FluentSplitButton(_REDUCE_BUTTON_LABEL, self, icon=_REDUCE_BUTTON_ICON, menu=menu)
        button.setToolTip("Reduce the screenshot pixel size. Main: half. Arrow: 1024 px or custom.")
        button.clicked.connect(self._resize_half)
        button.setSizePolicy(QSizePolicy.Policy.Maximum, QSizePolicy.Policy.Fixed)
        self._buttons.addWidget(button)
        self._action_buttons.append(button)

    def _add_save_menu_button(
        self,
        label: str,
        icon_name: str,
        tooltip: str,
        slot: Callable[[_ScreenshotFormat], None],
    ) -> FluentSplitButton:
        """Add a footer split button for screenshot format save actions."""
        menu = FluentMenu("", self)
        for fmt, title, _file_filter in _SAVE_FORMATS:
            menu.add_lucide_action(title, _FORMAT_ICON, lambda chosen=fmt: slot(chosen))
        button = FluentSplitButton(label, self, icon=icon_name, menu=menu)
        button.setToolTip(tooltip)
        default_format = _SAVE_FORMATS[0][0]
        button.clicked.connect(lambda: slot(default_format))
        button.setSizePolicy(QSizePolicy.Policy.Maximum, QSizePolicy.Policy.Fixed)
        self._buttons.addWidget(button)
        self._action_buttons.append(button)
        return button

    def _apply_pixel_resize(self, width: int, height: int) -> None:
        tab = self._current_tab()
        if tab is None:
            return
        tab.canvas.commit_text_edit()
        if not tab.document.apply_resize(width, height):
            self._set_status("Size unchanged")
            return
        tab.dirty = True
        tab.canvas.set_document(tab.document)
        tab.canvas.reset_to_original_size()
        image = tab.document.base_image
        self._set_status(f"Reduced to {image.width()} x {image.height()}")

    def _apply_tool_to_current(self) -> None:
        tab = self._current_tab()
        if tab is None:
            return
        checked = self._tool_group.checkedButton()
        tool = AnnotationTool.NONE
        for candidate, button in self._tool_buttons.items():
            if button is checked:
                tool = candidate
                break
        tab.canvas.set_style(style=settings_to_annotation_style(self._text_settings))
        tab.canvas.set_style(color=self._annotation_color)
        tab.canvas.set_tool(tool)

    def _begin_eyedropper_color_pick(self) -> None:
        """Next click sets the tool color and does not open the formats window."""
        return_tool = AnnotationTool.NONE
        checked = self._tool_group.checkedButton()
        for candidate, button in self._tool_buttons.items():
            if button is checked:
                return_tool = candidate
                break
        self._color_pick_return_tool = return_tool
        self._set_tool(AnnotationTool.EYEDROPPER)
        self._color_pick_eyedropper = True
        self._set_status("Click a pixel to set the color · Esc to cancel")

    def _bring_forward(self) -> None:
        tab = self._current_tab()
        if tab is None or tab.canvas.is_text_editing or not tab.canvas.bring_forward():
            return
        self._set_status("Brought forward")

    def _bring_to_front(self) -> None:
        tab = self._current_tab()
        if tab is None or tab.canvas.is_text_editing or not tab.canvas.bring_to_front():
            return
        self._set_status("Brought to front")

    def _build_help_menu(self) -> None:
        menu_bar = FluentMenuBar(self)
        self.setMenuBar(menu_bar)
        help_menu = FluentMenu("&Help", self)
        menu_bar.addMenu(help_menu)
        add_keyboard_shortcuts_help_action(help_menu, self, slot=self._show_keyboard_shortcuts)

    def _cancel_crop(self) -> None:
        tab = self._current_tab()
        if tab is None:
            return
        tab.canvas.cancel_crop()
        select = self._tool_buttons.get(AnnotationTool.NONE)
        if select is not None:
            select.setChecked(True)
        self._set_status("Crop cancelled")

    def _cancel_eyedropper_color_pick(self) -> None:
        return_tool = self._color_pick_return_tool
        self._set_tool(return_tool)
        self._set_status("Color pick cancelled")

    def _close_current_tab(self) -> None:
        index = self._tabs.currentIndex()
        if index >= 0:
            self._close_tab_at(index)

    def _close_tab_at(self, index: int) -> None:
        widget = self._tabs.widget(index)
        self._tabs.removeTab(index)
        if widget is not None:
            widget.deleteLater()
        if self._tabs.count() == 0:
            self.close()
            return
        self._update_multi_tab_chrome()
        self._relabel_untitled_tabs()
        self._update_window_title()

    def _confirm_crop(self) -> None:
        tab = self._current_tab()
        if tab is None:
            return
        ok = tab.canvas.confirm_crop()
        select = self._tool_buttons.get(AnnotationTool.NONE)
        if select is not None:
            select.setChecked(True)
        self._set_status("Crop applied" if ok else "Crop cancelled")

    def _copy_annotations(self) -> None:
        tab = self._current_tab()
        if tab is None or tab.canvas.is_text_editing or not tab.canvas.copy_selected():
            return
        self._set_status("Copied · Ctrl+V paste")

    def _copy_text_from_image(self) -> None:
        """Recognize text with AI, copy Markdown to the clipboard, keep the editor open."""
        path = self._save_temp_png()
        if path is None:
            self._set_status("Could not prepare image for recognition")
            return
        self._set_status("Recognizing text…")

        def on_done(markdown: str) -> None:
            if not isValid(self):
                return
            self._set_status("Text copied to clipboard" if markdown.strip() else "No text recognized")

        def run() -> None:
            from harrix_swiss_knife.actions.images.recognize_text_with_ai import (  # noqa: PLC0415
                OnRecognizeTextWithAI,
            )

            OnRecognizeTextWithAI()(
                image_paths=[path],
                clipboard_only=True,
                on_clipboard_done=on_done,
            )

        QTimer.singleShot(0, run)

    def _copy_to_clipboard(self) -> None:
        tab = self._current_tab()
        if tab is None:
            return
        clipboard = QApplication.clipboard()
        if clipboard is not None:
            clipboard.setImage(tab.image)
            self._set_status("Copied to clipboard")

    def _current_tab(self) -> _ScreenshotTab | None:
        widget = self._tabs.currentWidget()
        return widget if isinstance(widget, _ScreenshotTab) else None

    def _cut_annotations(self) -> None:
        tab = self._current_tab()
        if tab is None or tab.canvas.is_text_editing or not tab.canvas.cut_selected():
            return
        self._set_status("Cut · Ctrl+V paste")

    def _delete_all_annotations(self) -> None:
        tab = self._current_tab()
        if tab is None or tab.canvas.is_text_editing or not tab.canvas.delete_all():
            return
        self._set_status("All annotations deleted · Ctrl+Z undo")

    def _desktop_folder(self) -> Path | None:
        desktop = QStandardPaths.writableLocation(QStandardPaths.StandardLocation.DesktopLocation)
        if not desktop:
            self._set_status("Desktop folder not found")
            return None
        return Path(desktop) / "Screenshots"

    def _duplicate_annotations(self) -> None:
        tab = self._current_tab()
        if tab is None or tab.canvas.is_text_editing or not tab.canvas.duplicate_selected():
            return
        self._set_status("Duplicated")

    def _finish_eyedropper_color_pick(self, color: QColor) -> None:
        return_tool = self._color_pick_return_tool
        self._set_annotation_color(color)
        self._set_tool(return_tool)
        self._set_status(f"Color {color.name()}")

    def _flatten_annotations(self) -> None:
        tab = self._current_tab()
        if tab is None or tab.canvas.is_text_editing or not tab.canvas.flatten_annotations():
            return
        self._set_status("Flattened · Ctrl+Z undo")

    def _install_zoom_shortcuts(self) -> None:
        """Zoom with Ctrl++ and Ctrl+-, including Shift on the main plus key."""
        self._zoom_shortcuts: list[QShortcut] = []
        for sequence in _zoom_in_sequences():
            shortcut = install_documented_shortcut(
                self,
                sequence,
                self._zoom_in,
                description="Zoom in",
                category="View",
            )
            self._zoom_shortcuts.append(shortcut)
        for sequence in _zoom_out_sequences():
            shortcut = install_documented_shortcut(
                self,
                sequence,
                self._zoom_out,
                description="Zoom out",
                category="View",
            )
            self._zoom_shortcuts.append(shortcut)

    def _iter_tabs(self) -> list[_ScreenshotTab]:
        tabs: list[_ScreenshotTab] = []
        for index in range(self._tabs.count()):
            widget = self._tabs.widget(index)
            if isinstance(widget, _ScreenshotTab):
                tabs.append(widget)
        return tabs

    def _needs_close_confirm(self) -> bool:
        """Whether closing should ask about unsaved work."""
        return preview_needs_close_confirm(self._iter_tabs())

    def _on_canvas_snap_enabled_changed(self, enabled: bool) -> None:  # noqa: FBT001
        """Keep the toolbar magnet button and other tabs in sync with a canvas toggle."""
        self._set_snap_enabled(enabled=enabled, persist=True, status=True)

    def _on_caption_tab_changed(self, index: int) -> None:
        if index < 0 or self._tabs.currentIndex() == index:
            return
        self._tabs.setCurrentIndex(index)

    def _on_color_hovered(self, color: object) -> None:
        tab = self._current_tab()
        if tab is None or tab.canvas.tool != AnnotationTool.EYEDROPPER:
            return
        if self._color_pick_eyedropper:
            if not isinstance(color, QColor) or not color.isValid():
                self._set_status("Click a pixel to set the color · Esc to cancel")
                return
            self._set_status(f"{_format_pixel_color(color)} · click to set the color")
            return
        if not isinstance(color, QColor) or not color.isValid():
            self._set_status("Eyedropper: move over the screenshot · click to copy HEX")
            return
        self._set_status(f"{_format_pixel_color(color)} · click to copy HEX")

    def _on_color_picked(self, color: QColor) -> None:
        if not color.isValid():
            return
        if self._color_pick_eyedropper:
            self._finish_eyedropper_color_pick(color)
            return
        clipboard = QApplication.clipboard()
        if clipboard is not None:
            clipboard.setText(color.name())
        self._set_status(f"Copied {_format_pixel_color(color)}")
        self._show_picked_color(color)

    def _on_crop_mode_changed(self, active: bool) -> None:  # noqa: FBT001
        self._set_crop_chrome_visible(active=active)
        if active:
            tab = self._current_tab()
            pending = tab is not None and tab.canvas.crop_pending
            self._crop_ok_button.setEnabled(pending)
            if pending:
                self._set_status("Crop: adjust frame · Enter apply · Esc cancel")
            else:
                self._set_status("Crop: drag a region · Enter OK · Esc Cancel")
        else:
            self._set_status(_STATUS_HINT)
            self._refit_tools_host()

    def _on_crop_pending_changed(self, pending: bool) -> None:  # noqa: FBT001
        self._crop_ok_button.setEnabled(pending)
        if pending:
            self._set_status("Crop: adjust frame · Enter apply · Esc cancel")

    def _on_document_changed(self, tab: _ScreenshotTab | None = None) -> None:
        current = tab if tab is not None else self._current_tab()
        if current is None:
            return
        current.dirty = True
        count = len(current.document.annotations)
        self._set_status(f"Annotations: {count} · Delete removes · Ctrl+Z undo")

    def _on_snap_toggled(self, checked: bool) -> None:  # noqa: FBT001
        self._set_snap_enabled(enabled=checked, persist=True, status=True)

    def _on_tab_changed(self, _index: int) -> None:
        tab = self._current_tab()
        if tab is not None and tab.canvas.crop_mode:
            crop_button = self._tool_buttons.get(AnnotationTool.CROP)
            if crop_button is not None:
                crop_button.setChecked(True)
            self._set_crop_chrome_visible(active=True)
            self._crop_ok_button.setEnabled(tab.canvas.crop_pending)
        else:
            self._set_crop_chrome_visible(active=False)
            self._apply_tool_to_current()
            self._refit_tools_host()
        self._update_window_title()

    def _on_text_editing_changed(self, active: bool) -> None:  # noqa: FBT001
        tab = self._current_tab()
        if active:
            if tab is not None:
                settings = annotation_style_to_settings(
                    tab.canvas.annotation_style,
                    cyrillic_fonts_only=self._text_settings.cyrillic_fonts_only,
                )
                self._text_settings = settings
                self._text_toolbar.set_settings(settings)
                color = QColor(settings.color)
                if color.isValid():
                    self._annotation_color = color
                    self._update_color_button()
            self._text_bar_host.setVisible(True)
            return
        text_button = self._tool_buttons.get(AnnotationTool.TEXT)
        text_tool_active = text_button is not None and text_button.isChecked()
        self._text_bar_host.setVisible(text_tool_active and not self._crop_bar.isVisible())

    def _on_text_settings_changed(self, settings: object) -> None:
        if not isinstance(settings, ScreenshotTextSettings):
            return
        self._text_settings = settings
        color = QColor(settings.color)
        if color.isValid():
            self._annotation_color = color
            self._tool_colors[AnnotationTool.TEXT.value] = color.name()
            save_tool_colors(self._tool_colors)
            self._update_color_button()
        save_screenshot_text_settings(settings)
        tab = self._current_tab()
        if tab is not None:
            tab.canvas.set_style(style=settings_to_annotation_style(settings))

    def _paste_annotations(self) -> None:
        tab = self._current_tab()
        if tab is None or tab.canvas.is_text_editing or not tab.canvas.paste_clipboard():
            return
        self._set_status("Pasted")

    def _pick_color_from_dialog(self) -> None:
        """Set the tool color from the standard color dialog."""
        color = QColorDialog.getColor(self._annotation_color, self, "Choose color")
        if not color.isValid():
            return
        self._set_annotation_color(color)
        self._set_status(f"Color {color.name()}")

    def _print_screenshot(self) -> None:
        tab = self._current_tab()
        if tab is None:
            return
        image = tab.image
        if image.isNull():
            self._set_status("Nothing to print")
            return
        printer = QPrinter(QPrinter.PrinterMode.HighResolution)
        dialog = QPrintDialog(printer, self)
        dialog.setWindowTitle("Print screenshot")
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        if not print_screenshot_image(image, printer):
            self._set_status("Print failed")
            return
        self._set_status("Sent to printer")

    def _rebuild_color_menu(self) -> None:
        self._color_menu.clear()
        for hex_value, hint in load_annotation_colors():
            color = QColor(hex_value)
            if not color.isValid():
                continue
            label = f"{hex_value} — {hint}" if hint else hex_value
            action = self._color_menu.addAction(_color_swatch_icon(color, ICON_SIZE_LARGE), label)
            action.triggered.connect(lambda _checked=False, c=color: self._set_annotation_color(c))
        self._color_menu.addSeparator()
        self._color_menu.add_lucide_action("Pick with eyedropper", "pipette", self._begin_eyedropper_color_pick)
        self._color_menu.add_lucide_action("Choose color…", "palette", self._pick_color_from_dialog)

    def _redo(self) -> None:
        tab = self._current_tab()
        if tab is None or tab.canvas.is_text_editing or not tab.canvas.redo():
            self._set_status("Nothing to redo")
            return
        self._set_status("Redone")

    def _refit_tools_host(self) -> None:
        """Keep the left annotation rail one Fluent control wide."""
        self._tools_host.setFixedWidth(CONTROL_HEIGHT)
        self._tools_host.updateGeometry()

    def _refresh_annotation_tool_icons(self) -> None:
        """Restore large tool icons after Fluent chrome normalizes icon sizes."""
        for button in self._tool_buttons.values():
            if isinstance(button, _AnnotationToolButton):
                button.refresh_theme()
        if isinstance(self._undo_button, _AnnotationToolButton):
            self._undo_button.refresh_theme()

    def _relabel_untitled_tabs(self) -> None:
        for index in range(self._tabs.count()):
            tab = self._tabs.widget(index)
            if not isinstance(tab, _ScreenshotTab) or tab.saved_name:
                continue
            self._set_tab_text(index, self._tab_label(None, index + 1))

    def _relayout_footer_actions(self) -> None:
        """Keep one footer row; move actions that do not fit into the More menu."""
        if not isValid(self) or not hasattr(self, "_action_buttons") or not self._action_buttons:
            return
        if self._buttons_host.width() <= 0:
            return
        ok_button = self._action_buttons[-1]
        candidates = [button for button in self._action_buttons[:-1] if button not in self._footer_unavailable]
        widths = [max(button.sizeHint().width(), CONTROL_HEIGHT) for button in candidates]
        more_width = CONTROL_HEIGHT
        ok_width = max(ok_button.sizeHint().width(), CONTROL_HEIGHT)
        spacing = SPACE_XS
        host_width = self._buttons_host.width()
        show_count = len(candidates)
        while show_count >= 0:
            overflow = show_count < len(candidates)
            item_count = show_count + int(overflow) + 1
            used = sum(widths[:show_count]) + (more_width if overflow else 0) + ok_width
            used += max(0, item_count - 1) * spacing
            if used <= host_width or show_count == 0:
                break
            show_count -= 1
        self._more_menu.clear()
        for index, button in enumerate(candidates):
            if index < show_count:
                button.show()
                continue
            button.hide()
            self._add_footer_overflow_entry(button)
        for button in self._footer_unavailable:
            button.hide()
        ok_button.show()
        self._more.setVisible(bool(self._more_menu.actions()))

    def _resize_custom(self) -> None:
        tab = self._current_tab()
        if tab is None:
            return
        image = tab.document.base_image
        dialog = _ReduceSizeDialog(image.width(), image.height(), self)
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        width, height = dialog.size_pixels()
        self._apply_pixel_resize(width, height)

    def _resize_half(self) -> None:
        tab = self._current_tab()
        if tab is None:
            return
        image = tab.document.base_image
        target = _half_pixel_size(image.width(), image.height())
        if target is None:
            self._set_status("Size unchanged")
            return
        self._apply_pixel_resize(*target)

    def _resize_max_side(self) -> None:
        tab = self._current_tab()
        if tab is None:
            return
        image = tab.document.base_image
        target = _max_side_pixel_size(image.width(), image.height(), _REDUCE_MAX_SIDE)
        if target is None:
            self._set_status("Already within 1024 px")
            return
        self._apply_pixel_resize(*target)

    def _run_ask_ai(self, note: str = "") -> None:
        path = self._save_temp_png()
        if path is None:
            return
        self._close_current_tab()

        def run() -> None:
            from harrix_swiss_knife.actions.images.ask_screenshot_with_ai import (  # noqa: PLC0415
                OnAskScreenshotWithAI,
            )

            OnAskScreenshotWithAI()(image_paths=[path], note=note)

        QTimer.singleShot(0, run)

    def _run_ask_ai_with_note(self) -> None:
        note, accepted = QInputDialog.getMultiLineText(self, "Ask AI", "Note for the AI:")
        if not accepted:
            return
        text = note.strip()
        if not text:
            return
        self._run_ask_ai(note=text)

    def _run_markdown_with_ai(self) -> None:
        path = self._save_temp_png()
        if path is None:
            return
        self._close_current_tab()

        def run() -> None:
            from harrix_swiss_knife.actions.images.recognize_text_with_ai import (  # noqa: PLC0415
                OnRecognizeTextWithAI,
            )

            OnRecognizeTextWithAI()(image_paths=[path])

        QTimer.singleShot(0, run)

    def _run_markdown_with_ocr(self) -> None:
        path = self._save_temp_png()
        if path is None:
            return
        self._close_current_tab()

        def run() -> None:
            from harrix_swiss_knife.actions.images.recognize_text_with_ocr import (  # noqa: PLC0415
                OnRecognizeTextWithOcr,
            )

            OnRecognizeTextWithOcr()(image_paths=[path])

        QTimer.singleShot(0, run)

    def _run_ocr_translate(self) -> None:
        tab = self._current_tab()
        if tab is None:
            return
        image = tab.image.copy()
        self._close_current_tab()

        def run() -> None:
            from harrix_swiss_knife.actions.images.screenshot_region_translate import (  # noqa: PLC0415
                OnScreenshotRegionTranslate,
            )

            OnScreenshotRegionTranslate()(image=image)

        QTimer.singleShot(0, run)

    def _run_table_with_ai(self) -> None:
        path = self._save_temp_png()
        if path is None:
            return
        self._close_current_tab()

        def run() -> None:
            from harrix_swiss_knife.actions.images.recognize_table_with_ai import (  # noqa: PLC0415
                OnRecognizeTableWithAI,
            )

            OnRecognizeTableWithAI()(image_paths=[path])

        QTimer.singleShot(0, run)

    def _save_all_to_desktop(self, fmt: _ScreenshotFormat = "png") -> None:
        desktop = self._desktop_folder()
        if desktop is None:
            return
        saved_paths: list[Path] = []
        for index in range(self._tabs.count()):
            widget = self._tabs.widget(index)
            if not isinstance(widget, _ScreenshotTab):
                continue
            path = self._save_tab_dated(widget, desktop, tab_index=index, fmt=fmt)
            if path is None:
                return
            saved_paths.append(path)
        if not saved_paths:
            self._set_status("No screenshots to save")
            return
        self._set_status(f"Saved {len(saved_paths)} images to {desktop}")
        self._update_window_title()

    def _save_as(self, fmt: _ScreenshotFormat = "png") -> None:
        tab = self._current_tab()
        if tab is None:
            return
        suggested = _suggested_save_path(tab, fmt)
        initial_filter = _filter_for_format(fmt)
        path_str, selected_filter = QFileDialog.getSaveFileName(
            self,
            "Save screenshot",
            suggested,
            _SAVE_FILE_FILTERS,
            initial_filter,
        )
        if not path_str:
            return
        fmt = _format_from_selected_filter(selected_filter, fmt)
        path = Path(path_str)
        suffix = _format_suffix(fmt)
        if path.suffix.lower() not in _accepted_suffixes(fmt):
            path = path.with_suffix(suffix)
        try:
            _write_screenshot_file(tab.image, path, fmt)
        except (OSError, RuntimeError, ValueError) as exc:
            self._set_status(str(exc))
            return
        tab.saved_as_path = path.resolve()
        tab.saved_name = path.name
        tab.dirty = False
        _remember_last_save_dir(path.parent)
        index = self._tabs.currentIndex()
        self._set_tab_text(index, path.name)
        self._set_status(f"Saved: {path}")
        self._update_window_title()

    def _save_dated(self, folder: Path, fmt: _ScreenshotFormat = "png") -> None:
        tab = self._current_tab()
        if tab is None:
            return
        path = self._save_tab_dated(tab, folder, tab_index=self._tabs.currentIndex(), fmt=fmt)
        if path is None:
            return
        self._set_status(f"Saved: {path}")
        self._update_window_title()

    def _save_tab_dated(
        self,
        tab: _ScreenshotTab,
        folder: Path,
        *,
        tab_index: int,
        fmt: _ScreenshotFormat = "png",
    ) -> Path | None:
        folder = folder.resolve()
        suffix = _format_suffix(fmt)
        folder_key = f"{folder}|{suffix}"
        existing = tab.saved_paths.get(folder_key)
        if existing is not None and existing.parent.resolve() == folder and existing.suffix.lower() == suffix:
            path = existing
        else:
            path = next_dated_image_path(folder, extension=suffix)
        try:
            _write_screenshot_file(tab.image, path, fmt)
        except (OSError, RuntimeError, ValueError) as exc:
            self._set_status(str(exc))
            return None
        resolved = path.resolve()
        tab.saved_paths[folder_key] = resolved
        tab.saved_name = resolved.name
        tab.dirty = False
        if 0 <= tab_index < self._tabs.count():
            self._set_tab_text(tab_index, resolved.name)
        return resolved

    def _save_temp_png(self) -> str | None:
        tab = self._current_tab()
        if tab is None:
            return None
        with NamedTemporaryFile(suffix=".png", delete=False) as handle:
            temp_path = Path(handle.name)
        if tab.image.save(str(temp_path)):
            return str(temp_path)
        return None

    def _save_to_desktop(self, fmt: _ScreenshotFormat = "png") -> None:
        desktop = self._desktop_folder()
        if desktop is None:
            return
        self._save_dated(desktop, fmt)

    def _save_to_images(self) -> None:
        self._save_dated(images_folder(h.dev.get_project_root()))

    def _send_backward(self) -> None:
        tab = self._current_tab()
        if tab is None or tab.canvas.is_text_editing or not tab.canvas.send_backward():
            return
        self._set_status("Sent backward")

    def _send_to_back(self) -> None:
        tab = self._current_tab()
        if tab is None or tab.canvas.is_text_editing or not tab.canvas.send_to_back():
            return
        self._set_status("Sent to back")

    def _set_annotation_color(self, color: QColor) -> None:
        if not color.isValid():
            return
        self._annotation_color = QColor(color)
        self._tool_colors[self._color_tool.value] = self._annotation_color.name()
        save_tool_colors(self._tool_colors)
        if self._color_tool == AnnotationTool.TEXT:
            self._text_settings.color = self._annotation_color.name()
            self._text_toolbar.set_settings(self._text_settings)
            save_screenshot_text_settings(self._text_settings)
        self._update_color_button()
        tab = self._current_tab()
        if tab is not None:
            tab.canvas.set_style(color=self._annotation_color)

    def _set_crop_chrome_visible(self, *, active: bool) -> None:
        """Show OK/Cancel while cropping; keep snap in the tools rail, hide the rest."""
        for button in self._tool_buttons.values():
            button.setVisible(not active)
        self._undo_button.setVisible(not active)
        self._color_button.setVisible(not active)
        self._snap_button.setVisible(True)
        self._tools_host.setVisible(True)
        self._buttons_host.setVisible(not active)
        self._crop_bar.setVisible(active)
        if active:
            self._text_bar_host.hide()
        multi = self._tabs.count() > 1
        self._tab_bar.setVisible(not active and multi)
        self._set_footer_button_available(self._save_all_desktop_button, available=not active and multi)
        refresh_win11_caption(self)

    def _set_footer_button_available(self, button: QWidget, *, available: bool) -> None:
        """Include or exclude a footer action from the overflow layout."""
        if available:
            self._footer_unavailable.discard(button)
        else:
            self._footer_unavailable.add(button)
            button.hide()
        self._relayout_footer_actions()

    def _set_snap_enabled(self, *, enabled: bool, persist: bool, status: bool) -> None:
        """Apply magnetic snap setting to the toolbar, all tabs, and optional persistence."""
        on = bool(enabled)
        self._snap_enabled = on
        self._snap_button.blockSignals(True)  # noqa: FBT003
        self._snap_button.setChecked(on)
        self._snap_button.blockSignals(False)  # noqa: FBT003
        self._sync_snap_button_tooltip()
        for tab in self._iter_tabs():
            tab.canvas.blockSignals(True)  # noqa: FBT003
            tab.canvas.set_snap_enabled(on)
            tab.canvas.blockSignals(False)  # noqa: FBT003
        if persist:
            _save_snap_enabled(enabled=on)
        if status:
            self._set_status("Snap to edges on" if on else "Snap to edges off")

    def _set_status(self, text: str) -> None:
        """Show a compact mode/result hint left of the footer buttons.

        The idle F1 tip is omitted so the footer stays a single button row until
        there is something useful to report.

        """
        idle = not text.strip() or text == _STATUS_HINT
        if idle:
            self._status_label.clear()
            self._status_label.hide()
            return
        self._status_label.setText(text)
        self._status_label.show()

    def _set_tab_text(self, index: int, text: str) -> None:
        self._tabs.setTabText(index, text)
        if 0 <= index < self._tab_bar.count() and self._tab_bar.tabText(index) != text:
            self._tab_bar.setTabText(index, text)

    def _set_tool(self, tool: AnnotationTool) -> None:
        self._color_pick_eyedropper = False
        button = self._tool_buttons.get(tool)
        if button is not None:
            button.setChecked(True)
        if tool in COLOR_TOOLS:
            self._color_tool = tool
            saved = QColor(self._tool_colors.get(tool.value, ""))
            if saved.isValid():
                self._annotation_color = saved
                if tool == AnnotationTool.TEXT:
                    self._text_settings.color = saved.name()
                    self._text_toolbar.set_settings(self._text_settings)
                self._update_color_button()
        self._apply_tool_to_current()
        self._text_bar_host.setVisible(tool == AnnotationTool.TEXT)
        tip = next((item[2] for item in _TOOL_BUTTONS if item[0] == tool), tool.value)
        if tool == AnnotationTool.TEXT:
            self._set_status("Text: click to type · Ctrl+Enter finish · Esc cancel")
        elif tool != AnnotationTool.CROP:
            self._set_status(tip)

    def _show_keyboard_shortcuts(self) -> None:
        show_keyboard_shortcuts_help(
            self,
            "Screenshot — Keyboard shortcuts",
            merge_shortcut_help(
                collect_documented_shortcuts(self),
                [
                    ShortcutHelpEntry("Delete / Backspace", "Delete selected annotations", "Edit"),
                    ShortcutHelpEntry("Esc", "Cancel crop / eyedropper, or clear selection", "Tools"),
                    ShortcutHelpEntry("Enter", "Confirm crop when a crop region is ready", "Tools"),
                    ShortcutHelpEntry("Shift+click", "Select several annotations", "Tools"),
                    ShortcutHelpEntry("Shift (while drawing)", "Constrain shapes / angles", "Tools"),
                    ShortcutHelpEntry("Alt (while drawing)", "Temporarily disable snap to edges", "Tools"),
                    ShortcutHelpEntry("Ctrl+wheel", "Zoom the canvas", "View"),
                    ShortcutHelpEntry("Middle-drag", "Pan the canvas", "View"),
                    ShortcutHelpEntry("Ctrl+drag", "Pan the canvas", "View"),
                    ShortcutHelpEntry(
                        "Expand canvas to view",
                        "Grow the image to the visible area with white fill",
                        "View",
                    ),
                    ShortcutHelpEntry("F1", "Show this keyboard shortcuts help", "Help"),
                ],
            ),
        )

    def _show_picked_color(self, color: QColor) -> None:
        dialog = self._color_dialog
        if dialog is None or not isValid(dialog):
            dialog = EyedropperColorDialog(self)
            self._color_dialog = dialog
        dialog.show_color(color)

    def _sync_caption_tab_bar(self) -> None:
        """Mirror QTabWidget labels/selection onto the caption-hosted tab bar."""
        bar = self._tab_bar
        bar.blockSignals(True)  # noqa: FBT003
        try:
            while bar.count() > self._tabs.count():
                bar.removeTab(bar.count() - 1)
            for index in range(self._tabs.count()):
                text = self._tabs.tabText(index)
                if index < bar.count():
                    if bar.tabText(index) != text:
                        bar.setTabText(index, text)
                else:
                    bar.addTab(text)
            current = self._tabs.currentIndex()
            if current >= 0 and bar.currentIndex() != current:
                bar.setCurrentIndex(current)
        finally:
            bar.blockSignals(False)  # noqa: FBT003

    def _sync_snap_button_tooltip(self) -> None:
        if self._snap_enabled:
            self._snap_button.setToolTip("Snap to edges (Alt: hold to disable)")
        else:
            self._snap_button.setToolTip("Snap to edges — off (click to enable)")

    def _tab_label(self, saved_name: str | None, number: int) -> str:
        return saved_name or f"Screenshot {number}"

    def _undo(self) -> None:
        tab = self._current_tab()
        if tab is None or tab.canvas.is_text_editing or not tab.canvas.undo():
            self._set_status("Nothing to undo")
            return
        self._set_status("Undone")

    def _update_color_button(self) -> None:
        self._color_button.setIcon(_color_swatch_icon(self._annotation_color, ICON_SIZE_LARGE))
        self._color_button.setIconSize(QSize(ICON_SIZE_LARGE, ICON_SIZE_LARGE))
        self._color_button.setToolTip(f"Color ({self._annotation_color.name()})")

    def _update_multi_tab_chrome(self) -> None:
        self._sync_caption_tab_bar()
        multi = self._tabs.count() > 1
        self._tab_bar.setVisible(multi)
        self._set_footer_button_available(self._save_all_desktop_button, available=multi)
        refresh_win11_caption(self)

    def _update_window_title(self) -> None:
        tab = self._current_tab()
        if tab is not None and tab.saved_name:
            self.setWindowTitle(f"{_DEFAULT_TITLE} — {tab.saved_name}")
            return
        self.setWindowTitle(_DEFAULT_TITLE)

    def _zoom_in(self) -> None:
        tab = self._current_tab()
        if tab is not None:
            tab.canvas.zoom_in()

    def _zoom_out(self) -> None:
        tab = self._current_tab()
        if tab is not None:
            tab.canvas.zoom_out()


class _AnnotationToolButton(FluentIconButton):
    """Fluent icon button with large glyphs and clear checked chrome for tools."""

    def refresh_theme(self) -> None:
        """Re-apply subtle chrome with a stronger checked fill."""
        palette = palette_for(self)
        selected = css(list_item_selected(palette))
        hover = css(list_item_hover(palette))
        self.setStyleSheet(
            subtle_button_qss(palette, "QToolButton")
            + "QToolButton { padding: 0px; }"
            + f"QToolButton:checked {{ background-color: {selected}; border: 1px solid {css(palette.accent)}; }}"
            + f"QToolButton:checked:hover {{ background-color: {hover}; border-color: {css(palette.accent)}; }}",
        )
        self.setIcon(create_lucide_icon(self._icon_name, ICON_SIZE_LARGE, color=palette.text_primary))
        self.setIconSize(QSize(ICON_SIZE_LARGE, ICON_SIZE_LARGE))


class _ReduceSizeDialog(QDialog):
    """Ask for a smaller width and height, keeping the aspect ratio unless unlocked."""

    def __init__(self, width: int, height: int, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        self.setWindowTitle("Reduce size")
        self._source_w = max(1, width)
        self._source_h = max(1, height)
        self._ratio = self._source_h / self._source_w
        self._syncing = False

        self._width = FluentSpinBox(self)
        self._width.setRange(1, self._source_w)
        self._width.setValue(self._source_w)
        self._width.setSuffix(" px")
        self._height = FluentSpinBox(self)
        self._height.setRange(1, self._source_h)
        self._height.setValue(self._source_h)
        self._height.setSuffix(" px")
        self._lock = FluentCheckBox("Keep aspect ratio", self)
        self._lock.setChecked(True)

        form = QFormLayout()
        form.addRow("Width", self._width)
        form.addRow("Height", self._height)
        form.addRow(self._lock)

        self._ok = FluentPrimaryButton(OK_BUTTON_LABEL, icon=OK_BUTTON_ICON)
        self._ok.setEnabled(False)
        cancel = FluentPushButton(CANCEL_BUTTON_LABEL, icon=CANCEL_BUTTON_ICON)
        buttons = QHBoxLayout()
        buttons.addStretch(1)
        buttons.addWidget(cancel)
        buttons.addWidget(self._ok)

        layout = QVBoxLayout(self)
        layout.addLayout(form)
        layout.addLayout(buttons)

        self._width.valueChanged.connect(self._on_width_changed)
        self._height.valueChanged.connect(self._on_height_changed)
        self._ok.clicked.connect(self.accept)
        cancel.clicked.connect(self.reject)
        install_fluent_dialog_chrome(self)

    def size_pixels(self) -> tuple[int, int]:
        """Chosen width and height in pixels."""
        return self._width.value(), self._height.value()

    def _on_height_changed(self, height: int) -> None:
        if self._lock.isChecked() and self._ratio > 0:
            self._set_paired(self._width, max(1, round(height / self._ratio)))
        self._update_ok()

    def _on_width_changed(self, width: int) -> None:
        if self._lock.isChecked():
            self._set_paired(self._height, max(1, round(width * self._ratio)))
        self._update_ok()

    def _set_paired(self, box: FluentSpinBox, value: int) -> None:
        if self._syncing:
            return
        self._syncing = True
        box.setValue(min(box.maximum(), max(box.minimum(), value)))
        self._syncing = False

    def _update_ok(self) -> None:
        width, height = self.size_pixels()
        self._ok.setEnabled(width < self._source_w or height < self._source_h)


class _ScreenshotFooterActionsHost(QWidget):
    """Right-aligned footer actions host that reflows overflow into a More menu."""

    def __init__(self, parent: QWidget | None, on_resize: Callable[[], None]) -> None:
        super().__init__(parent)
        self._on_resize = on_resize

    def resizeEvent(self, event: QResizeEvent) -> None:  # noqa: N802
        super().resizeEvent(event)
        self._on_resize()


class _ScreenshotTab(QWidget):
    """One preview tab: canvas plus annotation document."""

    def __init__(self, image: QImage, parent: QWidget | None = None) -> None:
        super().__init__(parent)
        self.document = AnnotationDocument(image)
        self.saved_name: str | None = None
        self.saved_as_path: Path | None = None
        self.saved_paths: dict[str, Path] = {}
        self.dirty = False
        self.canvas = ScreenshotPreviewCanvas(image, self)
        self.canvas.set_document(self.document)
        layout = QVBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.addWidget(self.canvas)

    @property
    def image(self) -> QImage:
        """Current image with annotations baked in (for save / copy / OCR)."""
        return self.document.render(include_draft=False)

    @property
    def is_saved(self) -> bool:
        """Whether this tab has been written to a user save destination."""
        return bool(self.saved_paths or self.saved_as_path)

    @property
    def is_unsaved(self) -> bool:
        """Whether the current image still needs saving (never saved or dirty)."""
        return self.dirty or not self.is_saved


def preview_needs_close_confirm(tabs: list[_ScreenshotTab]) -> bool:
    """Return whether closing the preview should ask about unsaved work.

    - One plain unsaved screenshot: no prompt.
    - One screenshot with edits (dirty): prompt.
    - Several tabs with any unsaved image: prompt.

    """
    if not tabs:
        return False
    if len(tabs) == 1:
        return tabs[0].dirty
    return any(tab.is_unsaved for tab in tabs)


def print_screenshot_image(image: QImage, printer: QPrinter) -> bool:
    """Draw `image` scaled to fit and centered on the printer page.

    Returns `False` when `image` is empty or painting fails.

    """
    if image.isNull():
        return False
    page = printer.pageRect(QPrinter.Unit.DevicePixel)
    page_width = max(1, int(page.width()))
    page_height = max(1, int(page.height()))
    scaled = QPixmap.fromImage(image).scaled(
        page_width,
        page_height,
        Qt.AspectRatioMode.KeepAspectRatio,
        Qt.TransformationMode.SmoothTransformation,
    )
    painter = QPainter(printer)
    if not painter.isActive():
        return False
    try:
        x = int(page.x() + (page_width - scaled.width()) / 2)
        y = int(page.y() + (page_height - scaled.height()) / 2)
        painter.drawPixmap(x, y, scaled)
    finally:
        painter.end()
    return True


def show_screenshot_preview(image: QImage) -> ScreenshotPreviewWindow:
    """Show `image` in the shared preview window, adding a tab if it is already open."""
    window = _preview_holder["window"]
    if window is None or not isValid(window):
        window = ScreenshotPreviewWindow()
        _preview_holder["window"] = window
    window.add_image(image)
    window.show()
    window.raise_()
    window.activateWindow()
    return window


def _accepted_suffixes(fmt: _ScreenshotFormat) -> frozenset[str]:
    if fmt == "jpeg":
        return _JPEG_SUFFIXES
    return frozenset({_format_suffix(fmt)})


def _annotation_tool_button(icon: str, tooltip: str, parent: QWidget) -> FluentIconButton:
    return _AnnotationToolButton(icon, parent, tooltip=tooltip)


def _color_swatch_icon(color: QColor, size: int) -> QIcon:
    pixmap = QPixmap(size, size)
    pixmap.fill(Qt.GlobalColor.transparent)
    painter = QPainter(pixmap)
    painter.setRenderHint(QPainter.RenderHint.Antialiasing, on=True)
    painter.setPen(QColor(102, 102, 102))
    painter.setBrush(color)
    margin = 1
    painter.drawRoundedRect(margin, margin, size - margin * 2 - 1, size - margin * 2 - 1, 3, 3)
    painter.end()
    return QIcon(pixmap)


def _filter_for_format(fmt: _ScreenshotFormat) -> str:
    """Return the QFileDialog filter string for `fmt`."""
    return next(item[2] for item in _SAVE_FORMATS if item[0] == fmt)


def _focus_accepts_text_input() -> bool:
    """Return whether the focused widget should receive typing (font search, etc.)."""
    focus = QApplication.focusWidget()
    if focus is None or not isValid(focus):
        return False
    if isinstance(focus, (QLineEdit, QPlainTextEdit, QTextEdit, QAbstractSpinBox)):
        return True
    parent = focus.parentWidget()
    return isinstance(parent, QComboBox) and parent.isEditable()


def _format_from_selected_filter(selected: str, fallback: _ScreenshotFormat) -> _ScreenshotFormat:
    """Map a Save dialog filter back to a screenshot format.

    Empty `selected` keeps `fallback` (menu choice). AVIF high quality and
    AVIF optimized share `*.avif`, so the filter label decides the encoder.

    """
    selected = selected.strip()
    if not selected:
        return fallback
    for fmt, _title, file_filter in _SAVE_FORMATS:
        if selected == file_filter:
            return fmt
    for fmt, _title, file_filter in _SAVE_FORMATS:
        if file_filter in selected or selected in file_filter:
            return fmt
    return fallback


def _format_pixel_color(color: QColor) -> str:
    return f"{color.name()} · rgb({color.red()}, {color.green()}, {color.blue()})"


def _format_suffix(fmt: _ScreenshotFormat) -> str:
    if fmt == "jpeg":
        return ".jpg"
    if fmt in {"avif_hq", "avif_optimized"}:
        return ".avif"
    return ".png"


def _half_pixel_size(width: int, height: int) -> tuple[int, int] | None:
    """Return half the pixel size, or `None` when it cannot get smaller."""
    if width < 1 or height < 1:
        return None
    target = (max(1, width // 2), max(1, height // 2))
    if target == (width, height):
        return None
    return target


def _is_ctrl_s(event: QKeyEvent) -> bool:
    if event.modifiers() & Qt.KeyboardModifier.AltModifier:
        return False
    if not (event.modifiers() & Qt.KeyboardModifier.ControlModifier):
        return False
    if event.nativeVirtualKey() == _VK_S:
        return True
    return event.key() in {int(Qt.Key.Key_S), _KEY_CYRILLIC_YERU}


def _jpeg_image(image: QImage) -> QImage:
    if not image.hasAlphaChannel():
        return image
    flat = QImage(image.size(), QImage.Format.Format_RGB32)
    flat.fill(Qt.GlobalColor.white)
    painter = QPainter(flat)
    painter.drawImage(0, 0, image)
    painter.end()
    return flat


def _load_last_save_dir() -> Path | None:
    """Return the last Save as folder from `config-temp.json` when it still exists."""
    try:
        loaded = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, TypeError, ValueError):
        return None
    if not isinstance(loaded, dict):
        return None
    raw = str(loaded.get(_LAST_SAVE_DIR_KEY) or "").strip()
    if not raw or raw.startswith("<"):
        return None
    path = Path(raw)
    if not path.is_dir():
        return None
    return path


def _load_snap_enabled() -> bool:
    """Return whether annotation edge snap is enabled (default on)."""
    try:
        loaded = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, TypeError, ValueError):
        return True
    if not isinstance(loaded, dict):
        return True
    raw = loaded.get(_SNAP_ENABLED_KEY)
    if isinstance(raw, bool):
        return raw
    if isinstance(raw, str):
        return raw.strip().lower() not in {"0", "false", "no", "off"}
    return True


def _max_side_pixel_size(width: int, height: int, max_side: int) -> tuple[int, int] | None:
    """Return a size whose longest side is `max_side`, keeping the aspect ratio."""
    longest = max(width, height)
    if width < 1 or height < 1 or max_side < 1 or longest <= max_side:
        return None
    if width >= height:
        target_w = max_side
        target_h = max(1, round(height * max_side / width))
    else:
        target_h = max_side
        target_w = max(1, round(width * max_side / height))
    if (target_w, target_h) == (width, height):
        return None
    return target_w, target_h


def _remember_last_save_dir(folder: Path) -> None:
    """Store the Save as folder in `config-temp.json`."""
    try:
        resolved = folder.expanduser().resolve()
    except OSError:
        return
    if not resolved.is_dir():
        return
    temp_path = get_temp_config_path()
    try:
        temp_path.parent.mkdir(parents=True, exist_ok=True)
        if not temp_path.exists() or temp_path.stat().st_size == 0:
            temp_path.write_text("{}\n", encoding="utf-8")
        h.dev.config_update_value(
            _LAST_SAVE_DIR_KEY,
            resolved.as_posix(),
            get_config_path_str(),
            is_temp=True,
        )
    except (FileNotFoundError, OSError, TypeError, ValueError):
        return


def _save_snap_enabled(*, enabled: bool) -> None:
    """Persist annotation edge snap into `config-temp.json`."""
    try:
        h.dev.config_update_value(_SNAP_ENABLED_KEY, enabled, get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, TypeError, ValueError):
        return


def _suggested_save_path(tab: _ScreenshotTab, fmt: _ScreenshotFormat) -> str:
    """Return the Save as start path, using this tab's file or the last folder."""
    suffix = _format_suffix(fmt)
    if tab.saved_as_path is not None:
        return str(tab.saved_as_path.with_suffix(suffix))
    filename = Path(tab.saved_name).with_suffix(suffix).name if tab.saved_name else f"screenshot{suffix}"
    last_dir = _load_last_save_dir()
    if last_dir is None:
        return filename
    return str(last_dir / filename)


def _unique_key_sequences(sequences: list[QKeySequence]) -> tuple[QKeySequence, ...]:
    """Drop blank and repeated shortcut texts, keeping the first of each."""
    seen: set[str] = set()
    result: list[QKeySequence] = []
    for sequence in sequences:
        text = sequence.toString()
        if not text or text in seen:
            continue
        seen.add(text)
        result.append(sequence)
    return tuple(result)


def _write_screenshot_file(image: QImage, path: Path, fmt: _ScreenshotFormat) -> None:
    """Write `image` to `path` as PNG, JPEG, or AVIF.

    AVIF high quality uses the same encoder as Optimize images (high quality).
    AVIF optimized uses the same encoder as Optimize images.

    Args:

    - `image` (`QImage`): Screenshot with annotations baked in.
    - `path` (`Path`): Destination file. Parent folders are created.
    - `fmt` (`str`): `png`, `jpeg`, `avif_hq`, or `avif_optimized`.

    Raises:

    - `RuntimeError`: When the file cannot be written.
    - `OSError`: When AVIF encoding cannot start.

    """
    path.parent.mkdir(parents=True, exist_ok=True)
    if fmt == "png":
        if not image.save(str(path), "PNG"):  # ty: ignore[no-matching-overload]
            msg = f"Could not save {path.name}"
            raise RuntimeError(msg)
        return
    if fmt == "jpeg":
        if not _jpeg_image(image).save(str(path), "JPEG", _JPEG_QUALITY):  # ty: ignore[no-matching-overload]
            msg = f"Could not save {path.name}"
            raise RuntimeError(msg)
        return
    with TemporaryDirectory(prefix="screenshot_avif_") as temp_dir:
        temp_png = Path(temp_dir) / f"{path.stem}.png"
        if not image.save(str(temp_png), "PNG"):  # ty: ignore[no-matching-overload]
            msg = "Could not prepare the screenshot for AVIF"
            raise RuntimeError(msg)
        process_png_to_avif(
            temp_png,
            path.parent,
            h.dev.get_project_root(),
            quality=fmt == "avif_hq",
        )
    if not path.is_file():
        msg = f"Could not save {path.name}"
        raise RuntimeError(msg)


def _zoom_in_sequences() -> tuple[QKeySequence, ...]:
    """Ctrl++, Ctrl+=, and Ctrl with Shift on the plus key."""
    ctrl = Qt.KeyboardModifier.ControlModifier
    shift = Qt.KeyboardModifier.ShiftModifier
    return _unique_key_sequences(
        [
            *QKeySequence.keyBindings(QKeySequence.StandardKey.ZoomIn),
            QKeySequence(ctrl | Qt.Key.Key_Equal),
            QKeySequence(ctrl | shift | Qt.Key.Key_Equal),
            QKeySequence(ctrl | shift | Qt.Key.Key_Plus),
        ],
    )


def _zoom_out_sequences() -> tuple[QKeySequence, ...]:
    """Ctrl+- for the minus key and the numpad minus."""
    return _unique_key_sequences([*QKeySequence.keyBindings(QKeySequence.StandardKey.ZoomOut)])


# Backward-compatible name used by older tests and imports.
ScreenshotPreviewDialog = ScreenshotPreviewWindow
