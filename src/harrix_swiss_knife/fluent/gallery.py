"""Gallery of Fluent widgets plus Apps chrome samples used in trackers.

Run with `python -m harrix_swiss_knife.fluent.gallery`.

The **Apps chrome** page mirrors soft-blue tokens, SoftCalendar, and button
helpers from `apps/common/ui_chrome` so the gallery matches tracker apps.
Other pages keep the Fluent widget catalog.

Showcase controls use the app-wide middle-click identity menu to copy object
or class name (same gesture as elsewhere in the app).

"""

from __future__ import annotations

import sys
from typing import TYPE_CHECKING

from PySide6.QtCore import QDate, QPointF, QRectF, QStringListModel, Qt, QTime, QTimer
from PySide6.QtGui import QPixmap
from PySide6.QtWidgets import (
    QApplication,
    QCheckBox,
    QDateEdit,
    QLabel,
    QLineEdit,
    QListWidget,
    QPushButton,
    QRadioButton,
    QTableWidgetItem,
    QTreeWidgetItem,
    QVBoxLayout,
    QWidget,
)

from harrix_swiss_knife.apps.common.date_edit_quick import (
    attach_date_edit_quick_controls,
    match_date_edit_form_height,
)
from harrix_swiss_knife.apps.common.ui_chrome import (
    SELECTION_BORDER,
    apply_soft_item_selection,
    button_cta_cyan_qss,
    button_danger_qss,
    button_idle_qss,
    button_primary_qss,
    button_secondary_qss,
    button_success_qss,
    list_view_panel_qss,
    muted_caption_qss,
    soft_field_qss,
)
from harrix_swiss_knife.apps.common.widgets.drop_zone_chrome import soft_drop_target_qss
from harrix_swiss_knife.fluent import widgets as fw
from harrix_swiss_knife.fluent.system import ScreenCaptureManager, exponential_blur
from harrix_swiss_knife.fluent.theme import FluentTheme, ThemeMode
from harrix_swiss_knife.fluent.tokens import SPACE_L, SPACE_M, SPACE_XL
from harrix_swiss_knife.qt_app_font import install_app_fonts
from harrix_swiss_knife.qt_date_calendar import SoftCalendarWidget
from harrix_swiss_knife.qt_flow_layout import FlowLayout
from harrix_swiss_knife.qt_lucide_icon import apply_lucide_button_icon
from harrix_swiss_knife.qt_widget_identity_menu import install_widget_identity_context_menus

if TYPE_CHECKING:
    from collections.abc import Callable

    from PySide6.QtGui import QImage

_GALLERY_SIZE = (1200, 820)
_SHOWCASE_COUNTS: dict[str, int] = {}
_PROP_SHOWCASE = "_hskShowcaseLabel"


def build_gallery() -> fw.FluentNavigationWindow:
    """Build the gallery window with one page per widget category."""
    _SHOWCASE_COUNTS.clear()
    theme_button = fw.FluentIconButton("sun" if FluentTheme.instance().is_dark() else "moon", tooltip="Toggle theme")
    theme_button.setObjectName("themeToggleButton")
    window = fw.FluentNavigationWindow("Fluent gallery", install_caption=False)
    _install_main_menu(window, theme_button)
    window.install_caption(trailing_widgets=[theme_button])
    theme_button.clicked.connect(lambda: _toggle_gallery_theme(theme_button))
    window.resize(*_GALLERY_SIZE)
    pages = (
        ("apps", "Apps chrome", "app-window", _apps_chrome_page()),
        ("basic", "Basic input", "mouse-pointer-click", _basic_page()),
        ("text", "Text and selection", "text-cursor-input", _text_page()),
        ("display", "Status and info", "info", _display_page()),
        ("cards", "Cards", "layout-grid", _cards_page()),
        ("navigation", "Navigation", "navigation", _navigation_page()),
        ("views", "Collections", "list", _views_page()),
        ("dialogs", "Dialogs and flyouts", "message-square", _dialogs_page(window)),
        ("pickers", "Date and time", "calendar", _pickers_page()),
        ("editors", "Editors", "code", _editors_page()),
        ("system", "System helpers", "monitor", _system_page()),
    )
    for key, text, icon, page in pages:
        window.add_page(key, text, page, icon=icon)
    _register_showcase(window.navigation, "fluentNavigationBar")
    _register_showcase(theme_button, "themeToggleButton")
    fab = fw.FluentFloatButton("plus", window, tooltip="Floating action")
    _register_showcase(fab, "fluentFloatButton")
    return window


def _app_button(text: str, stylesheet: str, *, icon: str | None = None) -> QPushButton:
    """Build a tracker-style `QPushButton` with optional Lucide icon."""
    button = QPushButton(text)
    button.setStyleSheet(stylesheet)
    if icon is not None:
        apply_lucide_button_icon(button, icon)
    return button


def _apps_chrome_page() -> QWidget:
    """Soft-blue tracker chrome: buttons, SoftCalendar, date field, lists, drop zone."""
    note = fw.BodyLabel(
        "Patterns from apps/common/ui_chrome and SoftCalendar — what finance / food / "
        "habits / fitness actually use (not Fluent-only catalog widgets)."
    )

    date_edit = QDateEdit()
    date_edit.setDisplayFormat("yyyy-MM-dd")
    date_edit.setDate(QDate.currentDate())
    attach_date_edit_quick_controls(date_edit)

    name_edit = QLineEdit()
    name_edit.setPlaceholderText("Name / amount peer")
    name_edit.setStyleSheet(soft_field_qss("QLineEdit"))
    match_date_edit_form_height(date_edit, name_edit)

    calendar = SoftCalendarWidget()

    soft_list = QListWidget()
    soft_list.addItems(["Income", "Expense", "Transfer", "Exchange"])
    soft_list.setCurrentRow(1)
    soft_list.setFixedHeight(140)
    soft_list.setStyleSheet(list_view_panel_qss(border_color=SELECTION_BORDER))
    apply_soft_item_selection(soft_list)

    drop = QLabel("Drop files here")
    drop.setObjectName("gallery_drop_demo")
    drop.setAlignment(Qt.AlignmentFlag.AlignCenter)
    drop.setMinimumHeight(88)
    drop.setStyleSheet(soft_drop_target_qss(drop, padding="20px", selector="#gallery_drop_demo"))

    caption = QLabel("Muted caption · list context")
    caption.setStyleSheet(muted_caption_qss())

    check = QCheckBox("Include archived")
    radio = QRadioButton("This month")
    radio.setChecked(True)

    return _page(
        "Apps chrome",
        [
            _section("Note", note, flow=False),
            _section(
                "Tracker buttons (ui_chrome)",
                _app_button("Add", button_cta_cyan_qss(), icon="plus"),
                _app_button("Primary", button_primary_qss()),
                _app_button("Secondary", button_secondary_qss()),
                _app_button("Idle / Cancel", button_idle_qss()),
                _app_button("Success", button_success_qss(), icon="check"),
                _app_button("Danger", button_danger_qss(), icon="trash-2"),
            ),
            _section(
                "Date field (SoftCalendar popup)",
                name_edit,
                date_edit,
            ),
            _section("SoftCalendar (inline)", calendar, flow=False),
            _section("Soft list selection", soft_list, flow=False),
            _section("Form chrome", check, radio, caption),
            _section("Drop zone", drop, flow=False),
        ],
    )


def _basic_page() -> QWidget:
    menu = fw.FluentMenu()
    menu.add_lucide_action("Copy", "copy")
    menu.add_lucide_action("Paste", "clipboard")
    return _page(
        "Basic input",
        [
            _section(
                "Buttons",
                fw.FluentPushButton("Standard"),
                fw.FluentPrimaryButton("Accent", icon="check"),
                fw.FluentTransparentButton("Subtle"),
                fw.FluentPillButton("Pill"),
                fw.FluentToggleButton("Toggle"),
                fw.FluentHyperlinkButton("Hyperlink", "https://github.com"),
                fw.FluentDropDownButton("Drop-down", menu=menu),
                fw.FluentSplitButton("Split", menu=menu),
                fw.FluentIconButton("settings", tooltip="Settings"),
                fw.FluentToolButton("Tool", icon="wrench"),
                fw.FluentCopyButton("copied text", label="Copy"),
                fw.FluentEmojiPicker(),
            ),
            _section("Toggles", fw.FluentToggleSwitch(), fw.FluentCheckBox("Check box"), fw.FluentRadioButton("Radio")),
            _section("Rating and slider", fw.FluentRatingControl(), fw.FluentSlider()),
        ],
    )


def _cards_page() -> QWidget:
    grid = fw.FluentCardGrid()
    for index in range(6):
        grid.add_card(
            fw.FluentCommandCard(f"Command {index + 1}", "Short description of what it does", icon="terminal")
        )
    reminder = fw.FluentReminderCard("Standup", "Today 10:00", text="Daily sync")
    return _page(
        "Cards",
        [
            _section("Command cards", grid, flow=False),
            _section("Setting cards", _setting_cards(), flow=False),
            _section(
                "Other cards",
                fw.FluentPopularCard("Popular", "Hover for details", icon="star", details="Details shown on hover"),
                fw.FluentImageCard("Image card", "Caption"),
                fw.FluentAcrylicUrlCard("Harrix", "https://github.com/Harrix", icon="globe"),
            ),
            _section(
                "Promotion",
                fw.FluentPromotionCard("Harrix Swiss Knife", "Fluent widgets", action_text="Open"),
                flow=False,
            ),
            _section("Reminder", reminder, flow=False),
            _section("Expander", _expander(), flow=False),
        ],
    )


def _dialogs_page(window: QWidget) -> QWidget:
    def button(text: str, action: Callable[[], object]) -> fw.FluentPushButton:
        widget = fw.FluentPushButton(text)
        widget.clicked.connect(action)
        return widget

    popconfirm_button = fw.FluentPushButton("Popconfirm")
    popconfirm_button.clicked.connect(lambda: fw.FluentPopconfirm("Delete this item?", popconfirm_button).popup())
    flyout_button = fw.FluentPushButton("Flyout")
    flyout_button.clicked.connect(lambda: fw.FluentFlyout(flyout_button, fw.BodyLabel("Flyout content")).popup())
    tip_button = fw.FluentPushButton("Teaching tip")
    tip_button.clicked.connect(
        lambda: fw.FluentTeachingTip(tip_button, "Tip", "Teaching tips point at a control.").show_tip()
    )
    drawer = fw.FluentDrawerArea(window, title="Drawer")
    drawer.content_layout.addWidget(fw.BodyLabel("Drawer content"))
    sheet = fw.FluentSheetPanel(window)
    sheet.content_layout.addWidget(fw.SubtitleLabel("Bottom sheet"))
    tooltip_button = fw.FluentPushButton("Fluent tooltip")
    tooltip_button.setToolTip("Fluent tooltip text")
    fw.install_fluent_tooltip(tooltip_button)
    return _page(
        "Dialogs and flyouts",
        [
            _section(
                "Dialogs",
                button(
                    "Content dialog",
                    lambda: fw.FluentContentDialog("Delete file?", "This cannot be undone.", window).open(),
                ),
                button("Message", lambda: fw.FluentMessageDialog.inform(window, "Info", "Saved")),
                button("Input", lambda: fw.FluentInputDialog.get_text(window, "Rename", "New name")),
                button("Color", lambda: fw.FluentColorDialog.get_color(None, window)),
                button("Wizard", lambda: _wizard(window).exec()),
                popconfirm_button,
                flyout_button,
                tip_button,
                tooltip_button,
            ),
            _section(
                "Notifications",
                fw.FluentMessageButton(
                    "Message bar", title="Saved", message="All changes saved", severity=fw.Severity.SUCCESS
                ),
                button(
                    "Floating message",
                    lambda: fw.FluentMessageBar.show_message(window, "Saved", "All changes saved"),
                ),
                button("Toast", lambda: fw.FluentToast("Toast", "Shown at the screen corner").show_toast()),
                button(
                    "Snackbar", lambda: fw.FluentSnackbar("Item archived", window, action_text="Undo").show_snackbar()
                ),
                button("Drawer", drawer.open_drawer),
                button("Sheet", sheet.open_sheet),
                button("Splash", _show_splash),
                button("Spotlight", lambda: _start_spotlight(window, tip_button)),
            ),
            _section(
                "Info bars",
                fw.FluentInfoBar("Info", "Informational message"),
                fw.FluentInfoBar("Success", "Done", severity=fw.Severity.SUCCESS),
                fw.FluentInfoBar("Warning", "Check settings", severity=fw.Severity.CAUTION),
                fw.FluentInfoBar("Error", "Something failed", severity=fw.Severity.CRITICAL),
                flow=False,
            ),
            _section("Notification center", _notification_center(), flow=False),
        ],
    )


def _display_page() -> QWidget:
    timeline = fw.FluentTimeline()
    timeline.add_entry(fw.TimelineEntry("09:00", "Started", "Project created"))
    timeline.add_entry(fw.TimelineEntry("12:30", "Reviewed", severity=fw.Severity.SUCCESS))
    ring = fw.FluentProgressRing(show_text=True)
    ring.set_value(64)
    busy_ring = fw.FluentProgressRing()
    busy_ring.set_busy(busy=True)
    bar = fw.FluentProgressBar()
    bar.set_value(40)
    bar.setFixedWidth(240)
    lcd = fw.FluentLCDNumber()
    lcd.display(2026)
    countdown = fw.FluentCountdown(seconds=3 * 3600 + 125)
    return _page(
        "Status and info",
        [
            _section(
                "Badges and tags",
                fw.FluentInfoBadge(value=5),
                fw.FluentInfoBadge(),
                fw.FluentInfoBadge(icon="check", severity=fw.Severity.SUCCESS),
                fw.FluentTag("Neutral"),
                fw.FluentTag("Closable", closable=True, severity=fw.Severity.ACCENT),
                fw.FluentTag("Checkable", checkable=True),
                fw.FluentPersonPicture(name="Anton Sergienko"),
                fw.FluentPersonPicture(),
            ),
            _section("Progress", bar, ring, busy_ring, fw.FluentSkeleton(shape=fw.SkeletonShape.CIRCLE)),
            _section(
                "Stats",
                fw.FluentStatCard("Visitors", "12 480", trend=fw.Trend.UP, trend_text="12%", icon="users"),
                fw.FluentStatCard("Errors", "3", trend=fw.Trend.DOWN, trend_text="2", description="Last 24 hours"),
                fw.FluentDashboardGauge(unit="%", title="CPU", caution=70, critical=90),
            ),
            _section("Steps", fw.FluentSteps(steps=["Account", "Profile", "Done"]), flow=False),
            _section("Timeline", timeline, flow=False),
            _section("Numbers and codes", lcd, countdown, fw.FluentQRCode("https://github.com/Harrix")),
            _section("Dividers", fw.FluentDivider(), fw.FluentDivider(text="Section"), flow=False),
            _section("Hyperlink label", fw.FluentHyperlinkLabel("Open GitHub", "https://github.com/Harrix")),
            _section("Watermark sample", _watermark_sample(), flow=False),
        ],
    )


def _editors_page() -> QWidget:
    code = fw.FluentCodeEditor()
    code.setPlainText('def hello(name: str) -> str:\n    """Greet."""\n    return f"Hello, {name}!"  # comment\n')
    code.setFixedHeight(160)
    markdown = fw.FluentMarkdownViewer(markdown="# Title\n\nSome **bold** text and `code`.\n\n- One\n- Two\n")
    markdown.setFixedHeight(160)
    chat = QWidget()
    chat_layout = QVBoxLayout(chat)
    chat_layout.addWidget(fw.FluentChatBubble("Hi! How are you?", sender="Anna", time="10:01"))
    chat_layout.addWidget(fw.FluentChatBubble("Great, thanks!", side=fw.BubbleSide.OUTGOING, time="10:02"))
    terminal = fw.FluentTerminalWidget()
    terminal.setFixedHeight(180)
    log_view = fw.FluentLogView()
    log_view.append_record(20, "12:00:00  INFO     Started")
    log_view.append_record(30, "12:00:05  WARNING  Slow response")
    log_view.setFixedHeight(140)
    return _page(
        "Editors",
        [
            _section("Code editor", code, flow=False),
            _section("Markdown", markdown, flow=False),
            _section("Chat", chat, flow=False),
            _section("Terminal", terminal, flow=False),
            _section("Log", log_view, flow=False),
        ],
    )


def _expander() -> QWidget:
    expander = fw.FluentExpander("Advanced", caption="More options", icon="sliders-horizontal")
    expander.trailing_layout.addWidget(fw.FluentToggleSwitch(on_text="", off_text=""))
    expander.content_layout.addWidget(fw.FluentToggleSwitch())
    return expander


def _install_main_menu(window: fw.FluentNavigationWindow, theme_button: fw.FluentIconButton) -> None:
    """Add File and View to the caption. Must run before `install_caption`."""
    bar = window.menuBar()
    bar.setNativeMenuBar(False)
    file_menu = bar.addMenu("&File")
    close_action = file_menu.addAction("Close")
    close_action.triggered.connect(window.close)
    view_menu = bar.addMenu("&View")
    theme_action = view_menu.addAction("Toggle theme")
    theme_action.triggered.connect(lambda: _toggle_gallery_theme(theme_button))


def _navigation_page() -> QWidget:
    tabs = fw.FluentTabWidget()
    tabs.add_tab(fw.BodyLabel("First page"), "First")
    tabs.add_tab(fw.BodyLabel("Second page"), "Second")
    tabs.setMinimumHeight(140)
    command_bar = fw.FluentCommandBar()
    for text, icon in (("New", "plus"), ("Edit", "pencil"), ("Share", "share-2"), ("Delete", "trash-2")):
        command_bar.add_command(text, icon)
    ribbon = fw.FluentRibbonBar()
    home = ribbon.add_tab("Home")
    ribbon.add_tab("Insert")
    group = ribbon.add_group(home, "Clipboard")
    group.add_button("Paste", "clipboard")
    group.add_button("Copy", "copy")
    toolbar = fw.FluentToolBar()
    toolbar.add_lucide_action("Bold", "bold")
    toolbar.add_lucide_action("Italic", "italic")
    menu_bar = fw.FluentMenuBar()
    file_menu = menu_bar.add_fluent_menu("File")
    file_menu.add_lucide_action("Open", "folder-open")
    nav = fw.FluentNavigationBar(collapsible=False)
    nav.add_header("Section")
    nav.add_item("home", "Home", icon="house")
    nav.add_item("docs", "Documents", icon="file-text")
    nav.setFixedSize(240, 140)
    return _page(
        "Navigation",
        [
            _section("Breadcrumb", fw.FluentBreadcrumb(items=["Home", "Documents", "Notes"]), flow=False),
            _section("Tabs", fw.FluentPivot(items=["All", "Unread", "Flagged"]), flow=False),
            _section("Pagination", fw.FluentPagination(pages=12), flow=False),
            _section("Navigation bar", nav, flow=False),
            _section("Tab widget", tabs, flow=False),
            _section("Command bar", command_bar, flow=False),
            _section("Menu bar and tool bar", menu_bar, toolbar, flow=False),
            _section("Ribbon", ribbon, flow=False),
            _section("Splitter", _splitter_sample(), flow=False),
            _section("Status bar", fw.FluentStatusBar(), flow=False),
        ],
    )


def _notification_center() -> QWidget:
    center = fw.FluentNotificationCenter()
    center.setFixedHeight(220)
    center.add(fw.Notification("Update ready", "Restart to finish installing", severity=fw.Severity.SUCCESS))
    center.add(fw.Notification("Sync paused", "Check your network connection", severity=fw.Severity.CAUTION))
    return center


def _page(title: str, sections: list[QWidget]) -> QWidget:
    page = QWidget()
    column = QVBoxLayout(page)
    column.setContentsMargins(SPACE_XL + SPACE_M, SPACE_L, SPACE_XL + SPACE_M, SPACE_XL)
    column.setSpacing(SPACE_XL)
    column.addWidget(fw.TitleLabel(title, page))
    for section in sections:
        column.addWidget(section)
    column.addStretch(1)
    return page


def _pickers_page() -> QWidget:
    """Lead with SoftCalendar / QDateEdit (apps), then Fluent-only rollers."""
    date_edit = QDateEdit()
    date_edit.setDisplayFormat("yyyy-MM-dd")
    date_edit.setDate(QDate.currentDate())
    attach_date_edit_quick_controls(date_edit)

    return _page(
        "Date and time",
        [
            _section(
                "Apps date field (SoftCalendar popup)",
                date_edit,
            ),
            _section("Apps SoftCalendar (inline)", SoftCalendarWidget(), flow=False),
            _section(
                "Fluent calendar picker (also SoftCalendar)",
                fw.FluentCalendarPicker(date=QDate.currentDate()),
                fw.FluentCalendar(),
            ),
            _section(
                "Fluent rollers (catalog only)",
                fw.FluentDatePicker(),
                fw.FluentTimePicker(time=QTime(9, 30)),
                fw.FluentRoller(items=[str(value) for value in range(1, 31)], looping=True),
                fw.FluentRollerPicker(columns=(["A", "B", "C"], ["1", "2", "3"]), placeholder="Pick pair"),
            ),
        ],
    )


def _register_showcase(widget: QWidget, label: str | None = None) -> QWidget:
    """Tag `widget` for the gallery; identity copy uses app-wide middle-click."""
    class_name = type(widget).__name__
    count = _SHOWCASE_COUNTS.get(class_name, 0) + 1
    _SHOWCASE_COUNTS[class_name] = count
    name = label or (class_name if count == 1 else f"{class_name}_{count}")
    if not widget.objectName():
        widget.setObjectName(name)
    widget.setProperty(_PROP_SHOWCASE, name)
    return widget


def _section(title: str, *widgets: QWidget, flow: bool = True) -> QWidget:
    box = QWidget()
    column = QVBoxLayout(box)
    column.setContentsMargins(0, 0, 0, 0)
    column.setSpacing(SPACE_M)
    column.addWidget(fw.StrongBodyLabel(title, box))
    holder = QWidget(box)
    layout = FlowLayout(holder, margin=0, h_spacing=SPACE_M, v_spacing=SPACE_M) if flow else QVBoxLayout(holder)
    if not flow:
        layout.setContentsMargins(0, 0, 0, 0)
    for widget in widgets:
        widget.setParent(holder)
        _register_showcase(widget)
        layout.addWidget(widget)
    column.addWidget(holder)
    return box


def _setting_cards() -> QWidget:
    group = fw.FluentGroupBox("System")
    for title, content, icon in (
        ("Display", "Monitors, brightness, night light, display profile", "monitor"),
        ("Sound", "Volume levels, output, input, sound devices", "volume-2"),
        ("Notifications", "Alerts from apps and system", "bell"),
    ):
        group.add_widget(fw.FluentSettingCard(title, content, icon=icon))
    group.add_widget(
        fw.FluentSettingHyperlinkCard(
            "Documentation",
            "https://github.com/Harrix/harrix-swiss-knife",
            "Open project docs on GitHub",
            icon="book-open",
        )
    )
    editor = fw.FluentSettingEditorCard("Theme", description="Choose light or dark", icon="palette")
    editor.trailing_layout.addWidget(fw.FluentToggleSwitch())
    group.add_widget(editor)
    return group


def _show_splash() -> None:
    splash = fw.FluentSplashScreen("Fluent gallery", subtitle="Loading sample…")
    splash.set_status("Almost ready")
    splash.show()
    QTimer.singleShot(1200, splash.close)


def _splitter_sample() -> QWidget:
    splitter = fw.FluentSplitter()
    left = fw.BodyLabel("Left pane")
    right = fw.BodyLabel("Right pane")
    left.setMinimumWidth(120)
    right.setMinimumWidth(120)
    splitter.addWidget(left)
    splitter.addWidget(right)
    splitter.setFixedHeight(80)
    return splitter


def _start_spotlight(window: QWidget, target: QWidget) -> None:
    tour = fw.FluentSpotlight(
        window, [fw.SpotlightStep(target, "Teaching tip button", "Spotlight highlights a control.")]
    )
    tour.start()


def _system_page() -> QWidget:
    """Showcase `ScreenCaptureManager` and `exponential_blur` (not Fluent controls)."""
    capture = ScreenCaptureManager()
    preview = QLabel("Capture a monitor to preview, then blur with the slider.")
    preview.setAlignment(Qt.AlignmentFlag.AlignCenter)
    preview.setMinimumHeight(280)
    preview.setStyleSheet("background: transparent; border: 1px solid palette(mid);")
    preview.setObjectName("systemCapturePreview")
    state: dict[str, QImage | None] = {"source": None}
    radius = fw.FluentSlider()
    radius.setObjectName("systemBlurRadius")
    radius.setRange(0, 40)
    radius.setValue(12)
    radius_label = fw.CaptionLabel("Blur radius: 12")
    screens = capture.screens()
    screen_items = [f"{info.index}: {info.name}" for info in screens] or ["0: (no screen)"]
    screen_combo = fw.FluentComboBox(items=screen_items)
    screen_combo.setObjectName("systemScreenCombo")

    def _show_preview() -> None:
        source = state["source"]
        if source is None or source.isNull():
            return
        blurred = exponential_blur(source, radius.value())
        pixmap = QPixmap.fromImage(blurred)
        preview.setPixmap(
            pixmap.scaled(
                preview.size(),
                Qt.AspectRatioMode.KeepAspectRatio,
                Qt.TransformationMode.SmoothTransformation,
            )
        )

    def _capture() -> None:
        index = max(0, screen_combo.currentIndex())
        pixmap = capture.capture_screen(index)
        if pixmap.isNull():
            preview.setText("Capture failed.")
            state["source"] = None
            return
        state["source"] = pixmap.toImage()
        _show_preview()

    def _on_radius(value: int) -> None:
        radius_label.setText(f"Blur radius: {value}")
        _show_preview()

    capture_button = fw.FluentPrimaryButton("Capture screen", icon="camera")
    capture_button.setObjectName("systemCaptureButton")
    capture_button.clicked.connect(_capture)
    radius.valueChanged.connect(_on_radius)
    note = fw.BodyLabel(
        "Helpers from fluent.system: ScreenCaptureManager (QScreen.grabWindow) and exponential_blur (IIR)."
    )
    return _page(
        "System helpers",
        [
            _section("Note", note, flow=False),
            _section("Capture", screen_combo, capture_button),
            _section("Blur", radius_label, radius, flow=False),
            _section("Preview", preview, flow=False),
        ],
    )


def _text_page() -> QWidget:
    tree = fw.FluentTreeSelect()
    tree.add_branch(["Documents", "Work", "Report.md"])
    tree.add_branch(["Documents", "Home", "List.md"])
    return _page(
        "Text and selection",
        [
            _section(
                "Text boxes",
                fw.FluentLineEdit(placeholder="Text"),
                fw.FluentSearchLineEdit(),
                fw.FluentPasswordBox(),
                fw.FluentSuggestBox(suggestions=["Apple", "Banana", "Cherry"]),
                fw.FluentAutoComplete(suggestions=["Python", "PySide6", "Qt"]),
            ),
            _section("Numbers", fw.FluentSpinBox(), fw.FluentDoubleSpinBox(), fw.FluentNumberBox()),
            _section(
                "Choices",
                fw.FluentComboBox(items=["One", "Two", "Three"]),
                fw.FluentEditableComboBox(items=["Red", "Green"]),
                fw.FluentMultiSelectComboBox(items=["A", "B", "C"]),
                tree,
                fw.FluentKeyBinder(binding="Ctrl+K"),
                fw.FluentSelectorBar(items=["Day", "Week", "Month"]),
            ),
            _section("Code input", fw.FluentCaptcha()),
            _section(
                "Multi-line",
                fw.FluentPlainTextEdit(placeholder="Plain text"),
                fw.FluentTextEdit(placeholder="Rich text"),
            ),
            _section("Transfer", fw.FluentTransfer(source=["One", "Two", "Three"]), flow=False),
        ],
    )


def _toggle_gallery_theme(theme_button: fw.FluentIconButton) -> None:
    """Flip light and dark for this window only, and update the caption icon."""
    mode = FluentTheme.instance().toggle(persist=False)
    theme_button.set_icon_name("sun" if mode == ThemeMode.DARK else "moon")


def _views_page() -> QWidget:
    list_widget = fw.FluentListWidget()
    list_widget.addItems([f"Item {index}" for index in range(1, 8)])
    list_widget.setCurrentRow(1)
    list_widget.setFixedHeight(180)
    table = fw.FluentTableWidget(4, 3)
    table.setHorizontalHeaderLabels(["Name", "Size", "Type"])
    for row in range(4):
        for column, value in enumerate((f"File {row}", f"{row * 10} KB", "md")):
            table.setItem(row, column, QTableWidgetItem(value))
    table.setFixedHeight(200)
    tree = fw.FluentTreeWidget()
    tree.setHeaderLabels(["Name"])
    parent = QTreeWidgetItem(tree, ["Folder"])
    QTreeWidgetItem(parent, ["File.txt"])
    tree.expandAll()
    tree.setFixedHeight(140)
    virtual = fw.FluentVirtualList(count=100_000, provider=lambda row: f"Row {row + 1}")
    virtual.setFixedHeight(160)
    scene = fw.FluentGraphicsScene()
    first = fw.FluentGraphicsItem("Start", QRectF(0, 0, 140, 56))
    second = fw.FluentGraphicsItem("Finish", QRectF(0, 0, 140, 56))
    second.setPos(QPointF(220, 90))
    scene.addItem(first)
    scene.addItem(second)
    scene.addItem(fw.FluentGraphicsLineItem(first, second))
    graphics = fw.FluentGraphicsView(scene)
    graphics.setFixedHeight(220)
    list_view = fw.FluentListView()
    list_view.setModel(QStringListModel([f"View item {index}" for index in range(1, 6)]))
    list_view.setFixedHeight(140)
    upload = fw.FluentUploadArea()
    upload.setFixedHeight(100)
    return _page(
        "Collections",
        [
            _section("List", list_widget, flow=False),
            _section("List view", list_view, flow=False),
            _section("Table", table, flow=False),
            _section("Tree", tree, flow=False),
            _section("Virtual list (100 000 rows)", virtual, flow=False),
            _section("Graphics", graphics, flow=False),
            _section("Carousel", fw.FluentPromotionView(), flow=False),
            _section("Upload area", upload, flow=False),
        ],
    )


def _watermark_sample() -> QWidget:
    host = QWidget()
    host.setMinimumHeight(100)
    host.setStyleSheet("background: transparent;")
    label = fw.BodyLabel("Content under a watermark", host)
    layout = QVBoxLayout(host)
    layout.addWidget(label)
    fw.FluentWatermark("CONFIDENTIAL", host)
    return host


def _wizard(window: QWidget) -> fw.FluentWizard:
    wizard = fw.FluentWizard("Setup", window, steps=["Welcome", "Options", "Finish"])
    for text in ("Welcome", "Choose options", "All set"):
        wizard.add_page(fw.BodyLabel(text))
    return wizard


def main() -> int:
    """Show the gallery."""
    existing = QApplication.instance()
    app = existing if isinstance(existing, QApplication) else QApplication(sys.argv)
    install_app_fonts(app)
    install_widget_identity_context_menus(app)
    FluentTheme.instance().load_from_config()
    window = build_gallery()
    window.show()
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
