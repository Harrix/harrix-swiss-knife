"""Persist Finance Add-with-AI floating screenshot button prefs."""

from __future__ import annotations

from typing import TYPE_CHECKING

from harrix_swiss_knife.apps.common.ai_screenshot_fab_settings import (
    AiScreenshotFabSettings,
    clamp_fab_top_left,
    default_fab_top_left,
    resolve_saved_fab_top_left,
)

if TYPE_CHECKING:
    from PySide6.QtCore import QPoint, QRect

_SETTINGS = AiScreenshotFabSettings("finance")
ENABLED_KEY = _SETTINGS.enabled_key
POS_KEY = _SETTINGS.pos_key

clear_fab_position = _SETTINGS.clear_fab_position
ensure_fab_enabled_setting = _SETTINGS.ensure_fab_enabled_setting
load_fab_enabled = _SETTINGS.load_fab_enabled
load_fab_position = _SETTINGS.load_fab_position
save_fab_enabled = _SETTINGS.save_fab_enabled
save_fab_position = _SETTINGS.save_fab_position


def resolve_fab_top_left(*, size: int, available: QRect, edge_margin: int = 20) -> QPoint:
    """Return clamped saved position, or the default when unset / sentinel."""
    return resolve_saved_fab_top_left(
        load_fab_position(),
        size=size,
        available=available,
        edge_margin=edge_margin,
    )


__all__ = [
    "ENABLED_KEY",
    "POS_KEY",
    "clamp_fab_top_left",
    "clear_fab_position",
    "default_fab_top_left",
    "ensure_fab_enabled_setting",
    "load_fab_enabled",
    "load_fab_position",
    "resolve_fab_top_left",
    "save_fab_enabled",
    "save_fab_position",
]
