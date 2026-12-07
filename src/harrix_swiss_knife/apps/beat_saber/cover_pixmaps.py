"""Square cover helpers for Beat Saber album/song thumbnails."""

from __future__ import annotations

from typing import TYPE_CHECKING

from PySide6.QtCore import QPointF, QSize, Qt
from PySide6.QtGui import QColor, QPainter, QPixmap

from harrix_swiss_knife.apps.common.ui_chrome import BUTTON_SUCCESS_BG, SELECTION_BORDER
from harrix_swiss_knife.qt_lucide_icon import create_lucide_icon

if TYPE_CHECKING:
    from pathlib import Path

_NEW_CLEAR_TOOLTIP = "New clears from recent device syncs"
_BADGE_RING = 2.0
# Soft success wash (Fluent light `success_bg`) for New album/song chrome.
NEW_CLEAR_BG = "#dff6dd"
NEW_CLEAR_BADGE = BUTTON_SUCCESS_BG


def cover_icon_with_badge_slot(
    pixmap: QPixmap,
    *,
    show_badge: bool = False,
    color: str = NEW_CLEAR_BADGE,
    diameter: int | None = None,
) -> QPixmap:
    """Keep cover full size; add a top/right margin for an optional overhanging badge.

    Always expands by the same pad so badged and plain icons stay the same slot size.

    """
    if pixmap.isNull():
        return pixmap
    width = pixmap.width()
    height = pixmap.height()
    edge = min(width, height)
    if edge <= 0:
        return pixmap
    pad = notification_badge_pad(edge, diameter=diameter)
    out = QPixmap(width + pad, height + pad)
    out.fill(Qt.GlobalColor.transparent)
    painter = QPainter(out)
    painter.setRenderHint(QPainter.RenderHint.Antialiasing)
    # Cover stays full size; badge overhangs into the transparent margin.
    painter.drawPixmap(0, pad, pixmap)
    if show_badge:
        dot = _badge_diameter(edge, diameter)
        center = QPointF(width, pad)
        painter.setPen(Qt.PenStyle.NoPen)
        painter.setBrush(QColor("#ffffff"))
        painter.drawEllipse(center, (dot / 2) + _BADGE_RING, (dot / 2) + _BADGE_RING)
        painter.setBrush(QColor(color))
        painter.drawEllipse(center, dot / 2, dot / 2)
    painter.end()
    return out


def crop_to_square(pixmap: QPixmap, edge: int, *, smooth: bool = True) -> QPixmap:
    """Scale with cover-fit, then center-crop to an exact square."""
    if edge <= 0 or pixmap.isNull():
        return QPixmap()
    if pixmap.width() == edge and pixmap.height() == edge:
        return pixmap
    transform = Qt.TransformationMode.SmoothTransformation if smooth else Qt.TransformationMode.FastTransformation
    scaled = pixmap.scaled(
        edge,
        edge,
        Qt.AspectRatioMode.KeepAspectRatioByExpanding,
        transform,
    )
    x = max(0, (scaled.width() - edge) // 2)
    y = max(0, (scaled.height() - edge) // 2)
    return scaled.copy(x, y, edge, edge)


def new_clear_tooltip() -> str:
    """Return the shared tooltip for latest-sync notification dots."""
    return _NEW_CLEAR_TOOLTIP


def notification_badge_pad(edge: int, *, diameter: int | None = None) -> int:
    """Return transparent margin needed so a corner badge is not clipped."""
    if edge <= 0:
        return 0
    return max(4, int((_badge_diameter(edge, diameter) / 2) + _BADGE_RING + 1))


def square_cover_pixmap(
    path: Path | None,
    edge: int,
    *,
    fallback_icon: str = "disc-3",
    smooth: bool = True,
) -> QPixmap:
    """Load `path` and return an exact `edge`x`edge` pixmap (center-cropped)."""
    if path is not None and path.is_file():
        pixmap = QPixmap(str(path))
        if not pixmap.isNull():
            return crop_to_square(pixmap, edge, smooth=smooth)
    return create_lucide_icon(fallback_icon, edge, color=SELECTION_BORDER).pixmap(QSize(edge, edge))


def with_notification_dot(
    pixmap: QPixmap,
    *,
    color: str = NEW_CLEAR_BADGE,
    diameter: int | None = None,
) -> QPixmap:
    """Return a copy of `pixmap` with a top-right unread badge that overhangs the cover."""
    return cover_icon_with_badge_slot(pixmap, show_badge=True, color=color, diameter=diameter)


def _badge_diameter(edge: int, diameter: int | None) -> float:
    if diameter is not None:
        return float(diameter)
    return float(max(8, round(edge * 0.18)))
