"""Tests for wrapping multi-image thumbnails in ImagePicker."""

from __future__ import annotations

from pathlib import Path

import pytest
from PySide6.QtGui import QImage
from PySide6.QtWidgets import QApplication

from harrix_swiss_knife.apps.common.widgets.image_picker import (
    _THUMB_SIZE_MAX,
    _THUMB_SIZE_PREFERRED,
    ImagePicker,
)
from harrix_swiss_knife.apps.common.widgets.image_picker_mode import ImagePickerMode
from harrix_swiss_knife.apps.common.widgets.image_thumbnail_item import THUMB_SIZE_MIN
from harrix_swiss_knife.qt_flow_layout import FlowLayout


@pytest.fixture
def qapp() -> QApplication:
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    if not isinstance(app, QApplication):
        msg = "QApplication.instance() returned a non-QApplication object."
        raise TypeError(msg)
    return app


def test_multi_picker_uses_flow_layout(qapp: QApplication, tmp_path: Path) -> None:
    assert qapp is not None
    picker = ImagePicker(mode=ImagePickerMode.MULTI)
    assert isinstance(picker._thumbs_layout, FlowLayout)
    paths = []
    for index in range(6):
        path = tmp_path / f"shot_{index}.png"
        _write_png(path)
        paths.append(str(path))
        picker._add_multi_image_path(str(path), from_user_add=True)
    picker.resize(840, 560)
    picker.show()
    qapp.processEvents()
    picker._relayout_multi_thumbnails()
    cell_w, cell_h = picker._compute_multi_thumb_cell()
    assert cell_w == cell_h
    assert THUMB_SIZE_MIN <= cell_w <= _THUMB_SIZE_MAX
    assert cell_w >= min(_THUMB_SIZE_PREFERRED, cell_w)
    assert len(picker._thumbnail_items) == 6
    # With preferred sizing, six landscape thumbs should not stay on a single row
    # when the dialog is ~840px wide.
    assert picker._thumbs_layout.heightForWidth(800) > cell_h + 8
    picker.close()


def _write_png(path: Path, *, width: int = 320, height: int = 180) -> None:
    image = QImage(width, height, QImage.Format.Format_RGB32)
    image.fill(0x336699)
    assert image.save(str(path))
