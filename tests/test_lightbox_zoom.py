"""Tests for Ctrl+wheel zoom in raster lightboxes."""

from __future__ import annotations

import pytest
from PySide6.QtCore import QPoint, QPointF, Qt
from PySide6.QtGui import QPixmap, QWheelEvent
from PySide6.QtWidgets import QApplication

from harrix_swiss_knife.apps.common.widgets.lightbox_zoom import ZoomImageView


@pytest.fixture
def qapp() -> QApplication:
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    if not isinstance(app, QApplication):
        msg = "QApplication.instance() returned a non-QApplication object."
        raise TypeError(msg)
    return app


def test_zoom_image_view_requires_ctrl(qapp: QApplication) -> None:
    view = ZoomImageView()
    view.resize(400, 300)
    pixmap = QPixmap(80, 60)
    pixmap.fill(Qt.GlobalColor.white)
    view.set_pixmap(pixmap)
    view.show()
    qapp.processEvents()

    _wheel(view, delta=120, control=False)
    assert view.zoom == 1.0

    _wheel(view, delta=120, control=True)
    assert view.zoom > 1.0

    zoomed = view.zoom
    _wheel(view, delta=-120, control=True)
    assert view.zoom < zoomed
    view.close()


def _wheel(view: ZoomImageView, *, delta: int, control: bool) -> QWheelEvent:
    modifiers = Qt.KeyboardModifier.ControlModifier if control else Qt.KeyboardModifier.NoModifier
    event = QWheelEvent(
        QPointF(40, 40),
        QPointF(40, 40),
        QPoint(0, 0),
        QPoint(0, delta),
        Qt.MouseButton.NoButton,
        modifiers,
        Qt.ScrollPhase.NoScrollPhase,
        False,  # noqa: FBT003
    )
    QApplication.sendEvent(view, event)
    return event
