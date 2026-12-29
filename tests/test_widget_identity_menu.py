"""Tests for Copy object name / Copy class name widget identity menus."""

from __future__ import annotations

from unittest.mock import patch

import pytest
from PySide6.QtCore import QEvent, QPoint, QPointF, Qt, QTimer
from PySide6.QtGui import QAction, QFont, QMouseEvent
from PySide6.QtTest import QTest
from PySide6.QtWidgets import (
    QApplication,
    QLabel,
    QLineEdit,
    QListWidget,
    QMainWindow,
    QMenu,
    QPushButton,
    QWidget,
)

import harrix_swiss_knife.qt_widget_identity_menu as identity_menu
from harrix_swiss_knife.cli_menu import CLI_MENU_SUFFIX
from harrix_swiss_knife.fluent.widgets.card_base import FluentInteractiveCard
from harrix_swiss_knife.fluent.widgets.menus import FluentMenu
from harrix_swiss_knife.qt_widget_identity_menu import (
    WidgetIdentityEventFilter,
    action_object_name_for_copy,
    action_text_for_copy,
    add_qaction_identity_actions,
    add_widget_identity_actions,
    ensure_action_object_name,
    ensure_widget_object_name,
    format_copy_class_name_menu_label,
    format_copy_object_name_menu_label,
    format_copy_text_menu_label,
    install_widget_identity_context_menus,
    resolve_identity_widget,
    resolve_menu_action,
    truncate_text_preview,
    widget_class_name_for_copy,
    widget_object_name_for_copy,
    widget_text_for_copy,
)


@pytest.fixture
def qapp() -> QApplication:
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    if not isinstance(app, QApplication):
        msg = "QApplication.instance() returned a non-QApplication object."
        raise TypeError(msg)
    return app


def test_add_qaction_identity_actions(qapp: QApplication) -> None:  # noqa: ARG001
    host = QWidget()
    action = QAction("&Import PC places…", host)
    action.setObjectName("action_import_pc_places")
    menu = FluentMenu("", host)
    add_qaction_identity_actions(menu, action)
    labels = [item.text() for item in menu.actions() if not item.isSeparator()]
    assert labels[0] == "📋 Copy object name (action_import_pc_places)"
    assert labels[1] == "📋 Copy class name (QAction)"
    assert labels[2] == "📋 Copy text: Import PC places…"
    host.close()


def test_add_widget_identity_actions_skips_duplicate_text(qapp: QApplication) -> None:  # noqa: ARG001
    host = QPushButton("Quick launcher")
    menu = FluentMenu("", host)
    add_widget_identity_actions(menu, host, skip_texts={"Quick launcher"})
    labels = [action.text() for action in menu.actions() if not action.isSeparator()]
    assert any("object name" in label for label in labels)
    assert any("class name" in label for label in labels)
    assert not any("Copy text:" in label for label in labels)
    host.close()


def test_ensure_action_object_name_from_text(qapp: QApplication) -> None:  # noqa: ARG001
    action = QAction("Refresh views", None)
    assert ensure_action_object_name(action) == "action_refresh_views"
    assert action.objectName() == "action_refresh_views"
    assert action_object_name_for_copy(action) == "action_refresh_views"
    assert action_text_for_copy(action) == "Refresh views"


def test_ensure_action_object_name_strips_cli_suffix(qapp: QApplication) -> None:  # noqa: ARG001
    action = QAction(f"Sync Saved Commands between editors…{CLI_MENU_SUFFIX}", None)
    assert ensure_action_object_name(action) == "action_sync_saved_commands_between_editors"
    assert action.objectName() == "action_sync_saved_commands_between_editors"
    assert action_text_for_copy(action) == "Sync Saved Commands between editors…"


def test_ensure_skips_when_name_already_set(qapp: QApplication) -> None:  # noqa: ARG001
    view = QListWidget()
    view.setObjectName("FluentListWidget")
    assert ensure_widget_object_name(view) == "FluentListWidget"
    assert view.objectName() == "FluentListWidget"


def test_filter_auto_names_on_polish(qapp: QApplication) -> None:
    install_widget_identity_context_menus(qapp)
    event_filter = qapp.property("_hskWidgetIdentityFilter")
    assert isinstance(event_filter, WidgetIdentityEventFilter)
    button = QPushButton("Print")
    assert button.objectName() == ""
    event_filter.eventFilter(button, QEvent(QEvent.Type.Polish))
    assert button.objectName() == "q_push_button_print"


def test_filter_handles_middle_click_on_label(qapp: QApplication) -> None:
    install_widget_identity_context_menus(qapp)
    event_filter = qapp.property("_hskWidgetIdentityFilter")
    assert isinstance(event_filter, WidgetIdentityEventFilter)
    label = QLabel("hi")
    label.setObjectName("label_exercise")
    with patch(
        "harrix_swiss_knife.qt_widget_identity_menu.show_widget_identity_context_menu",
    ) as show_menu:
        handled = event_filter.eventFilter(label, _middle_press(label))
    assert handled is True
    show_menu.assert_called_once()


def test_filter_handles_middle_click_on_line_edit(qapp: QApplication) -> None:
    install_widget_identity_context_menus(qapp)
    event_filter = qapp.property("_hskWidgetIdentityFilter")
    assert isinstance(event_filter, WidgetIdentityEventFilter)
    edit = QLineEdit()
    edit.setObjectName("lineEdit_tag")
    with patch(
        "harrix_swiss_knife.qt_widget_identity_menu.show_widget_identity_context_menu",
    ) as show_menu:
        handled = event_filter.eventFilter(edit, _middle_press(edit))
    assert handled is True
    show_menu.assert_called_once()


def test_filter_handles_middle_click_on_menu_action(qapp: QApplication) -> None:
    install_widget_identity_context_menus(qapp)
    event_filter = qapp.property("_hskWidgetIdentityFilter")
    assert isinstance(event_filter, WidgetIdentityEventFilter)
    menu = FluentMenu("Sync")
    action = QAction("Import PC places…", menu)
    action.setObjectName("action_import_pc_places")
    menu.addAction(action)
    menu.show()
    qapp.processEvents()
    rect = menu.actionGeometry(action)
    local = QPointF(rect.center())
    press = QMouseEvent(
        QEvent.Type.MouseButtonPress,
        local,
        menu.mapToGlobal(local.toPoint()),
        Qt.MouseButton.MiddleButton,
        Qt.MouseButton.MiddleButton,
        Qt.KeyboardModifier.NoModifier,
    )
    release = QMouseEvent(
        QEvent.Type.MouseButtonRelease,
        local,
        menu.mapToGlobal(local.toPoint()),
        Qt.MouseButton.MiddleButton,
        Qt.MouseButton.NoButton,
        Qt.KeyboardModifier.NoModifier,
    )
    with patch(
        "harrix_swiss_knife.qt_widget_identity_menu.show_qaction_identity_context_menu",
    ) as show_menu:
        pressed = event_filter.eventFilter(menu, press)
        show_menu.assert_not_called()
        handled = event_filter.eventFilter(menu, release)
    assert pressed is True
    assert handled is True
    show_menu.assert_called_once()
    assert show_menu.call_args.args[0] is action
    menu.close()


def test_filter_ignores_middle_click_on_empty_menu_chrome(qapp: QApplication) -> None:
    install_widget_identity_context_menus(qapp)
    event_filter = qapp.property("_hskWidgetIdentityFilter")
    assert isinstance(event_filter, WidgetIdentityEventFilter)
    menu = FluentMenu("Sync")
    menu.addAction("Import PC places…")
    menu.show()
    qapp.processEvents()
    with (
        patch(
            "harrix_swiss_knife.qt_widget_identity_menu.resolve_menu_action",
            return_value=None,
        ),
        patch(
            "harrix_swiss_knife.qt_widget_identity_menu.show_qaction_identity_context_menu",
        ) as show_menu,
    ):
        handled = event_filter.eventFilter(menu, _middle_press(menu))
    assert handled is False
    show_menu.assert_not_called()
    menu.close()


def test_filter_ignores_non_mouse_events(qapp: QApplication) -> None:
    event_filter = WidgetIdentityEventFilter(qapp)
    widget = QWidget()
    assert event_filter.eventFilter(widget, QEvent(QEvent.Type.Hide)) is False


def test_filter_ignores_right_click_context_menu(qapp: QApplication) -> None:
    install_widget_identity_context_menus(qapp)
    event_filter = qapp.property("_hskWidgetIdentityFilter")
    assert isinstance(event_filter, WidgetIdentityEventFilter)
    label = QLabel("hi")
    right = QMouseEvent(
        QEvent.Type.MouseButtonPress,
        QPointF(1, 1),
        label.mapToGlobal(QPoint(1, 1)),
        Qt.MouseButton.RightButton,
        Qt.MouseButton.RightButton,
        Qt.KeyboardModifier.NoModifier,
    )
    with patch(
        "harrix_swiss_knife.qt_widget_identity_menu.show_widget_identity_context_menu",
    ) as show_menu:
        handled = event_filter.eventFilter(label, right)
    assert handled is False
    show_menu.assert_not_called()


def test_filter_skips_fluent_interactive_card(qapp: QApplication) -> None:
    """Command cards own middle-click for the richer action copy menu."""
    install_widget_identity_context_menus(qapp)
    event_filter = qapp.property("_hskWidgetIdentityFilter")
    assert isinstance(event_filter, WidgetIdentityEventFilter)
    card = FluentInteractiveCard()
    with patch(
        "harrix_swiss_knife.qt_widget_identity_menu.show_widget_identity_context_menu",
    ) as show_menu:
        handled = event_filter.eventFilter(card, _middle_press(card))
    assert handled is False
    show_menu.assert_not_called()


def test_fluent_menu_ignores_bold_parent_font(qapp: QApplication) -> None:
    """Identity menus parented to caption labels must not inherit bold weight."""
    label = QLabel("Yesterday")
    bold = QFont(label.font())
    bold.setBold(True)
    label.setFont(bold)
    menu = FluentMenu("", label)
    assert menu.font().bold() is False
    assert menu.font().weight() == qapp.font().weight()


def test_format_copy_labels() -> None:
    assert format_copy_object_name_menu_label("foo") == "📋 Copy object name (foo)"
    assert format_copy_class_name_menu_label("Bar") == "📋 Copy class name (Bar)"
    assert format_copy_text_menu_label("Hello") == "📋 Copy text: Hello"
    long_text = "x" * 50
    assert format_copy_text_menu_label(long_text) == f"📋 Copy text: {'x' * 40}…"


def test_install_widget_identity_context_menus_is_idempotent(qapp: QApplication) -> None:
    install_widget_identity_context_menus(qapp)
    first = qapp.property("_hskWidgetIdentityFilter")
    install_widget_identity_context_menus(qapp)
    second = qapp.property("_hskWidgetIdentityFilter")
    assert isinstance(first, WidgetIdentityEventFilter)
    assert first is second


def test_middle_click_on_menu_bar_item_keeps_identity_menu(qapp: QApplication) -> None:
    """A menu-bar popup must not dismiss the identity menu on middle-button release."""
    install_widget_identity_context_menus(qapp)
    window = QMainWindow()
    menu = window.menuBar().addMenu("Sync")
    action = QAction("Import PC places…", menu)
    action.setObjectName("action_import_pc_places")
    menu.addAction(action)
    window.show()
    qapp.processEvents()
    bar = window.menuBar()
    QTest.mouseClick(
        bar,
        Qt.MouseButton.LeftButton,
        Qt.KeyboardModifier.NoModifier,
        bar.actionGeometry(menu.menuAction()).center(),
    )
    qapp.processEvents()
    seen = {"open": False}

    def _inspect_and_close() -> None:
        seen["open"] = any(
            isinstance(widget, QMenu)
            and widget.isVisible()
            and any("Copy object name" in item.text() for item in widget.actions())
            for widget in qapp.topLevelWidgets()
        )
        for widget in qapp.topLevelWidgets():
            if isinstance(widget, QMenu):
                widget.close()

    QTimer.singleShot(0, _inspect_and_close)
    QTest.mouseClick(
        menu,
        Qt.MouseButton.MiddleButton,
        Qt.KeyboardModifier.NoModifier,
        menu.actionGeometry(action).center(),
    )
    qapp.processEvents()
    window.close()
    assert seen["open"] is True


def test_resolve_identity_widget_prefers_named_view(qapp: QApplication) -> None:  # noqa: ARG001
    view = QListWidget()
    view.setObjectName("listView_exercises")
    viewport = view.viewport()
    assert viewport is not None
    assert resolve_identity_widget(viewport) is view
    assert resolve_identity_widget(view) is view


def test_resolve_menu_action_finds_item(qapp: QApplication) -> None:
    menu = FluentMenu("Sync")
    action = QAction("Import Quest places…", menu)
    action.setObjectName("action_import_quest_places")
    menu.addAction(action)
    menu.show()
    qapp.processEvents()
    center = menu.actionGeometry(action).center()
    assert resolve_menu_action(menu, center) is action
    menu.close()


def test_truncate_text_preview_flattens_whitespace() -> None:
    assert truncate_text_preview("one\n two\t three") == "one two three"
    assert truncate_text_preview("a" * 45, max_len=10) == "aaaaaaaaaa…"


def test_widget_object_name_auto_assigns_from_text(qapp: QApplication) -> None:  # noqa: ARG001
    widget = QPushButton("Select exercise")
    assert widget_object_name_for_copy(widget) == "q_push_button_select_exercise"
    assert widget.objectName() == "q_push_button_select_exercise"
    assert widget_class_name_for_copy(widget) == "QPushButton"


def test_widget_object_name_preserves_explicit_name(qapp: QApplication) -> None:  # noqa: ARG001
    widget = QPushButton("Select exercise")
    widget.setObjectName("pushButton_select_exercise")
    assert widget_object_name_for_copy(widget) == "pushButton_select_exercise"
    assert ensure_widget_object_name(widget) == "pushButton_select_exercise"


def test_widget_object_name_suffixes_duplicates(qapp: QApplication) -> None:  # noqa: ARG001
    first = QPushButton("OK")
    second = QPushButton("OK")
    assert widget_object_name_for_copy(first) == "q_push_button_ok"
    assert widget_object_name_for_copy(second) == "q_push_button_ok_2"


def test_widget_text_for_copy_reads_label_and_edit(qapp: QApplication) -> None:  # noqa: ARG001
    assert widget_text_for_copy(QLabel("Amount")) == "Amount"
    edit = QLineEdit("42.5")
    assert widget_text_for_copy(edit) == "42.5"
    assert widget_text_for_copy(QPushButton("Save")) == "Save"
    assert widget_text_for_copy(QWidget()) is None
    assert widget_text_for_copy(QLabel("   ")) is None


def _middle_press(widget: QWidget) -> QMouseEvent:
    local = QPointF(1, 1)
    return QMouseEvent(
        QEvent.Type.MouseButtonPress,
        local,
        widget.mapToGlobal(local.toPoint()),
        Qt.MouseButton.MiddleButton,
        Qt.MouseButton.MiddleButton,
        Qt.KeyboardModifier.NoModifier,
    )


@pytest.fixture(autouse=True)
def _reset_auto_object_name_counts() -> None:
    identity_menu._AUTO_NAME_COUNTS.clear()
