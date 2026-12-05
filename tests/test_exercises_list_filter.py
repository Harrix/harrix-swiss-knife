"""Tests for the Sets-tab exercise list filter proxy."""

from __future__ import annotations

from types import SimpleNamespace
from typing import cast
from unittest.mock import Mock

import pytest
from PySide6.QtCore import Qt
from PySide6.QtGui import QIcon, QPixmap, QStandardItem, QStandardItemModel
from PySide6.QtWidgets import QApplication, QListView

from harrix_swiss_knife.apps.common.delegates.name_local_list_delegate import NAME_LOCAL_ROLE
from harrix_swiss_knife.apps.fitness.exercises_list_filter import ExercisesListFilterProxy
from harrix_swiss_knife.apps.fitness.main import MainWindow


@pytest.fixture
def qapp() -> QApplication:
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    if not isinstance(app, QApplication):
        msg = "QApplication.instance() returned a non-QApplication object."
        raise TypeError(msg)
    return app


def test_exercises_list_filter_finds_rare_stepper(qapp: QApplication) -> None:  # noqa: ARG001
    """Proxy keeps Stepper visible when filtering; setRowHidden is not used."""
    source = QStandardItemModel()
    for name, local in (
        ("Push-ups", "Отжимания"),  # ignore: HP001
        ("Squats", "Приседания"),  # ignore: HP001
        ("Stepper", "Степпер"),  # ignore: HP001
    ):
        item = QStandardItem(name)
        item.setData(name, Qt.ItemDataRole.UserRole)
        item.setData(local, NAME_LOCAL_ROLE)
        source.appendRow(item)

    proxy = ExercisesListFilterProxy()
    proxy.setSourceModel(source)
    assert proxy.rowCount() == 3

    proxy.set_query("stepper")
    assert proxy.rowCount() == 1
    assert proxy.index(0, 0).data(Qt.ItemDataRole.UserRole) == "Stepper"

    proxy.set_query("степ")  # ignore: HP001
    assert proxy.rowCount() == 1
    assert proxy.index(0, 0).data(Qt.ItemDataRole.UserRole) == "Stepper"

    proxy.set_query("")
    assert proxy.rowCount() == 3


def test_exercises_list_sync_keeps_matches_after_duplicate_names(qapp: QApplication) -> None:  # noqa: ARG001
    """Keep later catalog rows searchable even when two exercises share a name."""
    source = QStandardItemModel()
    view = QListView()
    proxy = ExercisesListFilterProxy(view)
    proxy.setSourceModel(source)
    view.setModel(proxy)
    pixmap = QPixmap(16, 16)
    pixmap.fill(Qt.GlobalColor.blue)
    icon = QIcon(pixmap)
    host = cast(
        "MainWindow",
        SimpleNamespace(
            exercises_list_model=source,
            exercises_list_proxy=proxy,
            listView_exercises=view,
            db_manager=None,
            _cached_dumbbell_exercise_names=set,
            _exercise_goal_info_map=dict,
            _exercise_icon_or_defer=Mock(return_value=icon),
        ),
    )
    duplicate = "Side Steps with Arm Raises"
    MainWindow._append_exercises_to_list_view(
        host, ["Push-ups", duplicate, duplicate, "Stepper", "Squats"], defer_icons=True
    )
    MainWindow._filter_exercises_list(host, "Stepper")
    assert view.model().rowCount() == 1
    index = view.model().index(0, 0)
    assert index.data(Qt.ItemDataRole.UserRole) == "Stepper"
    stepper_item = source.itemFromIndex(proxy.mapToSource(index))
    assert stepper_item is not None
    icon_key = stepper_item.icon().cacheKey()

    MainWindow._append_exercises_to_list_view(host, ["Squats", "Stepper", duplicate, duplicate], defer_icons=True)
    assert view.model().rowCount() == 1
    assert source.itemFromIndex(proxy.mapToSource(proxy.index(0, 0))) is stepper_item
    assert stepper_item.icon().cacheKey() == icon_key

    MainWindow._filter_exercises_list(host, "")
    assert [proxy.index(row, 0).data(Qt.ItemDataRole.UserRole) for row in range(proxy.rowCount())] == [
        "Squats",
        "Stepper",
        duplicate,
    ]
