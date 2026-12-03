"""Tests for shared Qt objectName helpers."""

from __future__ import annotations

import pytest
from PySide6.QtWidgets import QApplication, QSpinBox

from harrix_swiss_knife.qt_object_names import (
    is_blank_or_internal_object_name,
    line_edit_object_name_for_spinbox,
    name_spinbox_line_edit,
    pascal_to_snake,
)
from harrix_swiss_knife.qt_widget_identity_menu import ensure_widget_object_name


@pytest.fixture
def qapp() -> QApplication:
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    if not isinstance(app, QApplication):
        msg = "QApplication.instance() returned a non-QApplication object."
        raise TypeError(msg)
    return app


def test_ensure_renames_qt_spinbox_lineedit(qapp: QApplication) -> None:  # noqa: ARG001
    spin = QSpinBox()
    spin.setObjectName("spinBox_food_weight")
    line = spin.lineEdit()
    assert line is not None
    line.setObjectName("qt_spinbox_lineedit")
    assert ensure_widget_object_name(line) == "lineEdit_food_weight"
    assert line.objectName() == "lineEdit_food_weight"


def test_line_edit_object_name_for_spinbox_strips_prefixes() -> None:
    assert line_edit_object_name_for_spinbox("spinBox_food_weight") == "lineEdit_food_weight"
    assert line_edit_object_name_for_spinbox("doubleSpinBox_food_calories") == "lineEdit_food_calories"
    assert line_edit_object_name_for_spinbox("dateEdit_log") == "lineEdit_log"


def test_name_spinbox_line_edit_replaces_qt_internal(qapp: QApplication) -> None:  # noqa: ARG001
    spin = QSpinBox()
    spin.setObjectName("spinBox_food_weight")
    line = spin.lineEdit()
    assert line is not None
    line.setObjectName("qt_spinbox_lineedit")
    name_spinbox_line_edit(spin)
    assert line.objectName() == "lineEdit_food_weight"


def test_pascal_to_snake() -> None:
    assert pascal_to_snake("QPushButton") == "q_push_button"
    assert pascal_to_snake("FluentText") == "fluent_text"
    assert pascal_to_snake("spinBox_food_weight") == "spin_box_food_weight"
    assert is_blank_or_internal_object_name("qt_spinbox_lineedit")
    assert not is_blank_or_internal_object_name("lineEdit_food_weight")
