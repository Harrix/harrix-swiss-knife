"""Square cover helpers for Beat Saber album/song thumbnails."""

from __future__ import annotations

from typing import TYPE_CHECKING

from PySide6.QtCore import QPointF, QSize, Qt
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
    """Return a copy of `pixmap` with a top-right unread badge that overhangs the cover."""
    if pixmap.isNull():
        return pixmap
    width = pixmap.width()
    height = pixmap.height()
    edge = min(width, height)
    if edge <= 0:
        return pixmap
    # Keep the outer size stable for list icons; inset the cover so the badge
    # can sit on the corner and stick out into the transparent margin.
    # Pad must fit the full badge (fill + white ring) or QPainter clips it.
    ring = 2.0
    dot = float(diameter if diameter is not None else max(8, round(edge * 0.18)))
    pad = max(4, int((dot / 2) + ring + 1))
    cover_w = max(1, width - pad)
    cover_h = max(1, height - pad)
    cover = pixmap.scaled(
        cover_w,
        cover_h,
        Qt.AspectRatioMode.IgnoreAspectRatio,
        Qt.TransformationMode.SmoothTransformation,
    )
    out = QPixmap(width, height)
    out.fill(Qt.GlobalColor.transparent)
    painter = QPainter(out)
    painter.setRenderHint(QPainter.RenderHint.Antialiasing)
    painter.drawPixmap(0, pad, cover)
    center = QPointF(cover_w, pad)
    painter.setPen(Qt.PenStyle.NoPen)
    painter.setBrush(QColor("#ffffff"))
    painter.drawEllipse(center, (dot / 2) + ring, (dot / 2) + ring)
    painter.setBrush(QColor(color))
    painter.drawEllipse(center, dot / 2, dot / 2)
    painter.end()
    return out
