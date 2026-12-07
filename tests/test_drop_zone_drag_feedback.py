"""Tests for app-wide drop-zone highlight while files are dragged."""

from __future__ import annotations

from pathlib import Path

import pytest
from PySide6.QtCore import QMimeData, QPoint, Qt, QUrl
from PySide6.QtGui import QDragEnterEvent
from PySide6.QtWidgets import QApplication, QWidget

from harrix_swiss_knife.apps.common.widgets import drop_zone_drag_feedback as feedback
from harrix_swiss_knife.apps.common.widgets.drop_zone_drag_feedback import (
    external_file_drag_active,
    mime_has_local_files,
    watch_external_file_drag,
)
from harrix_swiss_knife.apps.common.widgets.image_picker import ImagePicker
from harrix_swiss_knife.apps.common.widgets.image_picker_mode import ImagePickerMode


@pytest.fixture
def qapp() -> QApplication:
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    if not isinstance(app, QApplication):
        msg = "QApplication.instance() returned a non-QApplication object."
        raise TypeError(msg)
    return app


def test_image_picker_highlights_on_external_file_drag(qapp: QApplication) -> None:  # noqa: ARG001
    picker = ImagePicker(mode=ImagePickerMode.COMPACT, hint_text="Drop images or food-log JSON here")
    idle_sheet = picker._drop_area.styleSheet()

    picker._on_external_file_drag(True)  # noqa: FBT003
    assert picker._external_file_drag
    assert picker._drop_area.styleSheet() != idle_sheet

    picker._on_external_file_drag(False)  # noqa: FBT003
    assert not picker._external_file_drag


def test_mime_has_local_files(tmp_path: Path, qapp: QApplication) -> None:  # noqa: ARG001
    path = tmp_path / "a.png"
    path.write_bytes(b"x")
    assert mime_has_local_files(_drag_enter(_mime_for_path(path)))
    empty = QMimeData()
    empty.setText("hello")
    assert not mime_has_local_files(_drag_enter(empty))


def test_watch_external_file_drag_toggles_callback(qapp: QApplication) -> None:  # noqa: ARG001
    host = QWidget()
    states: list[bool] = []
    watch_external_file_drag(host, states.append)

    feedback._monitor().bump_active()
    assert external_file_drag_active()
    assert states == [True]

    feedback._monitor().clear_active()
    assert not external_file_drag_active()
    assert states == [True, False]


def _drag_enter(mime: QMimeData) -> QDragEnterEvent:
    return QDragEnterEvent(
        QPoint(12, 12),
        Qt.DropAction.CopyAction,
        mime,
        Qt.MouseButton.LeftButton,
        Qt.KeyboardModifier.NoModifier,
    )


def _mime_for_path(path: Path) -> QMimeData:
    mime = QMimeData()
    mime.setUrls([QUrl.fromLocalFile(str(path.resolve()))])
    return mime
