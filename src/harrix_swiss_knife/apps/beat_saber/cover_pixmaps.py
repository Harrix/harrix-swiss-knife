"""Square cover helpers for Beat Saber album/song thumbnails."""

from __future__ import annotations

from typing import TYPE_CHECKING

from PySide6.QtCore import QSize, Qt
from PySide6.QtGui import QColor, QPainter, QPixmap

from harrix_swiss_knife.apps.common.ui_chrome import SELECTION_BORDER
from harrix_swiss_knife.qt_lucide_icon import create_lucide_icon

if TYPE_CHECKING:
    from pathlib import Path

_NEW_CLEAR_TOOLTIP = "New clears on latest sync"


def crop_to_square(pixmap: QPixmap, edge: int) -> QPixmap:
    """Scale with cover-fit, then center-crop to an exact square."""
    if edge <= 0 or pixmap.isNull():
        return QPixmap()
    if pixmap.width() == edge and pixmap.height() == edge:
        return pixmap
    scaled = pixmap.scaled(
        edge,
        edge,
        Qt.AspectRatioMode.KeepAspectRatioByExpanding,
        Qt.TransformationMode.SmoothTransformation,
    )
    x = max(0, (scaled.width() - edge) // 2)
    y = max(0, (scaled.height() - edge) // 2)
    return scaled.copy(x, y, edge, edge)


def new_clear_tooltip() -> str:
    """Return the shared tooltip for latest-sync notification dots."""
    return _NEW_CLEAR_TOOLTIP


def square_cover_pixmap(
    path: Path | None,
    edge: int,
    *,
    fallback_icon: str = "disc-3",
) -> QPixmap:
    """Load `path` and return an exact `edge`x`edge` pixmap (center-cropped)."""
    if path is not None and path.is_file():
        pixmap = QPixmap(str(path))
        if not pixmap.isNull():
            return crop_to_square(pixmap, edge)
    return create_lucide_icon(fallback_icon, edge, color=SELECTION_BORDER).pixmap(QSize(edge, edge))


def with_notification_dot(
    pixmap: QPixmap,
    *,
    color: str = SELECTION_BORDER,
    diameter: int | None = None,
) -> QPixmap:
    """Return a copy of `pixmap` with a top-right unread-style notification dot."""
    if pixmap.isNull():
        return pixmap
    edge = min(pixmap.width(), pixmap.height())
    if edge <= 0:
        return pixmap
    out = QPixmap(pixmap.size())
    out.fill(Qt.GlobalColor.transparent)
    painter = QPainter(out)
    painter.setRenderHint(QPainter.RenderHint.Antialiasing)
    painter.drawPixmap(0, 0, pixmap)
    dot = diameter if diameter is not None else max(6, round(edge * 0.16))
    margin = max(1, round(edge * 0.06))
    x = pixmap.width() - margin - dot
    y = margin
    painter.setPen(Qt.PenStyle.NoPen)
    painter.setBrush(QColor("#ffffff"))
    painter.drawEllipse(x - 1, y - 1, dot + 2, dot + 2)
    painter.setBrush(QColor(color))
    painter.drawEllipse(x, y, dot, dot)
    painter.end()
    return out
