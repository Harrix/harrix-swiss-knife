"""Tests for adaptive image thumbnails in the drop zone."""

from __future__ import annotations

from pathlib import Path
from unittest.mock import MagicMock

import pytest
from PySide6.QtGui import QImage, QPixmap
from PySide6.QtWidgets import QApplication, QToolButton

from harrix_swiss_knife.apps.common.widgets.image_thumbnail_item import THUMB_SIZE_MIN, ImageThumbnailItem


@pytest.fixture
def qapp() -> QApplication:
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    if not isinstance(app, QApplication):
        msg = "QApplication.instance() returned a non-QApplication object."
        raise TypeError(msg)
    return app


def test_thumbnail_display_side_grows_but_not_below_min(qapp: QApplication, tmp_path: Path) -> None:
    """Thumbnails enlarge to fill space and never shrink below `THUMB_SIZE_MIN`."""
    assert qapp is not None
    path = tmp_path / "shot.png"
    image = QImage(120, 80, QImage.Format.Format_RGB32)
    image.fill(0xAABBCC)
    assert image.save(str(path))
    thumb = ImageThumbnailItem(str(path), on_hard_remove=MagicMock())
    assert thumb.display_side() == THUMB_SIZE_MIN
    assert thumb.width() == THUMB_SIZE_MIN

    thumb.set_display_side(180)
    assert thumb.display_side() == 180
    assert thumb.width() == 180
    pixmap = thumb._thumb_label.pixmap()
    assert pixmap is not None
    assert not pixmap.isNull()
    # Landscape: width fills the bound; height stays proportional (not a square crop).
    assert pixmap.width() == 180 - 4
    assert pixmap.height() < pixmap.width()

    thumb.set_display_side(40)
    assert thumb.display_side() == THUMB_SIZE_MIN
    assert thumb.width() == THUMB_SIZE_MIN
    thumb.close()
    thumb.deleteLater()


def test_thumbnail_fits_entirely_inside_short_wide_cell(qapp: QApplication, tmp_path: Path) -> None:
    """Portrait receipt must not overflow a short wide viewport (no side/vertical crop)."""
    assert qapp is not None
    path = tmp_path / "receipt.png"
    image = QImage(470, 750, QImage.Format.Format_RGB32)
    image.fill(0xFFEEDD)
    assert image.save(str(path))
    thumb = ImageThumbnailItem(str(path), on_hard_remove=MagicMock())
    thumb.set_display_bounds(500, 200)
    pixmap = thumb._thumb_label.pixmap()
    assert pixmap is not None
    assert not pixmap.isNull()
    assert pixmap.width() <= 500 - 4
    assert pixmap.height() <= 200 - 4
    assert thumb.width() <= 500
    assert thumb.height() <= 200
    # Height-limited fit for this aspect ratio.
    assert pixmap.height() == 200 - 4
    thumb.close()
    thumb.deleteLater()


def test_thumbnail_remove_control_is_compact_tool_button(qapp: QApplication, tmp_path: Path) -> None:
    """Remove control stays a small tool button, not a 32px Fluent push button."""
    assert qapp is not None
    path = tmp_path / "shot.png"
    QPixmap(64, 64).save(str(path))
    thumb = ImageThumbnailItem(str(path), on_hard_remove=MagicMock())
    assert isinstance(thumb._remove_button, QToolButton)
    assert thumb._remove_button.width() <= 20
    assert thumb._remove_button.height() <= 20
    thumb.close()
    thumb.deleteLater()


def test_thumbnail_tall_image_is_not_cropped(qapp: QApplication, tmp_path: Path) -> None:
    """Tall screenshots must stay fully visible inside a short drop-zone cell."""
    assert qapp is not None
    path = tmp_path / "tall.png"
    image = QImage(80, 400, QImage.Format.Format_RGB32)
    image.fill(0x112233)
    assert image.save(str(path))
    thumb = ImageThumbnailItem(str(path), on_hard_remove=MagicMock())
    # Cell wider than tall — old square tiles cropped top/bottom of portrait shots.
    thumb.set_display_bounds(220, 120)
    pixmap = thumb._thumb_label.pixmap()
    assert pixmap is not None
    assert not pixmap.isNull()
    assert pixmap.height() == 120 - 4
    assert pixmap.width() < pixmap.height()
    assert thumb.height() == pixmap.height() + 4
    assert thumb.width() == pixmap.width() + 4
    thumb.close()
    thumb.deleteLater()
