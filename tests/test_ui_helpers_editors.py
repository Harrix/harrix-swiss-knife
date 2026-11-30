"""Tests for closing inline item-view editors safely."""

from __future__ import annotations

import pytest
from PySide6.QtCore import Qt
from PySide6.QtGui import QStandardItem, QStandardItemModel
from PySide6.QtWidgets import QApplication, QLineEdit, QTableView, QWidget

from harrix_swiss_knife.apps.common.ui_helpers import (
    close_table_editor_if_open,
    end_open_item_view_editing,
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


def test_close_table_editor_if_open_commits_editing_cell(qapp: QApplication) -> None:  # noqa: ARG001
    host, view, model = _editing_table()
    assert view.state() == QTableView.State.EditingState

    editor = view.focusWidget()
    assert isinstance(editor, QLineEdit)
    editor.setText("after")
    close_table_editor_if_open(view)
    QApplication.processEvents()

    assert view.state() != QTableView.State.EditingState
    assert model.data(model.index(0, 0), Qt.ItemDataRole.EditRole) == "after"
    host.close()


def test_end_open_item_view_editing_closes_under_root(qapp: QApplication) -> None:  # noqa: ARG001
    host, view, _model = _editing_table()
    assert view.state() == QTableView.State.EditingState

    end_open_item_view_editing(host)
    QApplication.processEvents()
    assert view.state() != QTableView.State.EditingState
    host.close()


def _editing_table() -> tuple[QWidget, QTableView, QStandardItemModel]:
    host = QWidget()
    host.resize(320, 200)
    model = QStandardItemModel(1, 1)
    model.setItem(0, 0, QStandardItem("before"))
    view = QTableView(host)
    view.setModel(model)
    view.setGeometry(0, 0, 320, 200)
    host.show()
    view.setCurrentIndex(model.index(0, 0))
    view.edit(model.index(0, 0))
    QApplication.processEvents()
    return host, view, model
