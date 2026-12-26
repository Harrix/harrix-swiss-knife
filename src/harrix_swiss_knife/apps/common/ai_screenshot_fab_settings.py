"""Persist Add-with-AI floating screenshot button prefs for a tracker app."""

from __future__ import annotations

import harrix_pylib as h
from PySide6.QtCore import QPoint, QRect
from PySide6.QtGui import QGuiApplication

from harrix_swiss_knife.paths import ensure_temp_config, get_config_path_str

_POS_COORD_COUNT = 2
# Absolute desktop coords [left, top]; negative sentinel means "use default".
_POS_FALLBACK = (-1, -1)


class AiScreenshotFabSettings:
    """Config keys and load/save helpers for one tracker FAB."""

    def __init__(self, app_key: str) -> None:
        """Bind prefs to `{app_key}_ai_screenshot_fab_*` keys."""
        self.app_key = app_key
        self.enabled_key = f"{app_key}_ai_screenshot_fab_enabled"
        self.pos_key = f"{app_key}_ai_screenshot_fab_pos_v1"

    def clear_fab_position(self) -> None:
        """Forget the saved position so the default placement is used next."""
        ensure_temp_config()
        h.dev.config_update_value(self.pos_key, list(_POS_FALLBACK), get_config_path_str(), is_temp=True)

    def default_fab_top_left(self, *, size: int, available: QRect, edge_margin: int = 20) -> QPoint:
        """Return the default right-edge, vertically centered top-left point."""
        return default_fab_top_left(size=size, available=available, edge_margin=edge_margin)

    def ensure_fab_enabled_setting(self) -> bool:
        """Ensure the enabled flag exists in `config.json`; return it."""
        path = get_config_path_str()
        try:
            config = h.dev.config_load(path, resolve_snippets=False)
        except (FileNotFoundError, OSError, TypeError, ValueError):
            config = {}
        if not isinstance(config, dict):
            config = {}
        raw = config.get(self.enabled_key)
        if isinstance(raw, bool):
            return raw
        h.dev.config_update_value(self.enabled_key, True, path)  # noqa: FBT003
        return True

    def load_fab_enabled(self) -> bool:
        """Return whether the floating screenshot button should be shown."""
        try:
            config = h.dev.config_load(get_config_path_str(), resolve_snippets=False)
        except (FileNotFoundError, OSError, TypeError, ValueError):
            return True
        if not isinstance(config, dict):
            return True
        raw = config.get(self.enabled_key)
        return True if not isinstance(raw, bool) else raw

    def load_fab_position(self) -> tuple[int, int] | None:
        """Return saved absolute `[left, top]`, or `None` when unset / invalid."""
        try:
            config = h.dev.config_load(get_config_path_str(), is_temp=True)
        except (FileNotFoundError, OSError, ValueError):
            return None
        raw = config.get(self.pos_key)
        if not isinstance(raw, list) or len(raw) != _POS_COORD_COUNT:
            return None
        parsed: list[int] = []
        for item in raw:
            if isinstance(item, bool):
                return None
            if isinstance(item, int):
                parsed.append(item)
            elif isinstance(item, float):
                parsed.append(int(item))
            else:
                return None
        return parsed[0], parsed[1]

    def resolve_fab_top_left(self, *, size: int, available: QRect, edge_margin: int = 20) -> QPoint:
        """Return clamped saved position, or the default when unset / sentinel.

        Uses the screen that still contains the saved point; if that monitor is gone
        (for example 4K coords on a 1024-by-768 display), clamps into `available`.

        """
        return resolve_saved_fab_top_left(
            self.load_fab_position(),
            size=size,
            available=available,
            edge_margin=edge_margin,
        )

    def save_fab_enabled(self, *, enabled: bool) -> None:
        """Persist whether the floating screenshot button is shown."""
        h.dev.config_update_value(self.enabled_key, enabled, get_config_path_str())

    def save_fab_position(self, left: int, top: int) -> tuple[int, int]:
        """Persist absolute top-left desktop coordinates for the floating button."""
        cleaned = (int(left), int(top))
        ensure_temp_config()
        h.dev.config_update_value(self.pos_key, list(cleaned), get_config_path_str(), is_temp=True)
        return cleaned


def clamp_fab_top_left(
    left: int,
    top: int,
    *,
    size: int,
    available: QRect,
    width: int | None = None,
    height: int | None = None,
) -> QPoint:
    """Return a top-left point that keeps the FAB inside `available`."""
    fab_width = size if width is None else width
    fab_height = size if height is None else height
    max_left = max(available.left(), available.right() - fab_width + 1)
    max_top = max(available.top(), available.bottom() - fab_height + 1)
    return QPoint(
        min(max(left, available.left()), max_left),
        min(max(top, available.top()), max_top),
    )


def default_fab_top_left(*, size: int, available: QRect, edge_margin: int = 20) -> QPoint:
    """Return the default right-edge, vertically centered top-left point."""
    left = available.right() - size - edge_margin
    top = available.center().y() - size // 2
    return clamp_fab_top_left(left, top, size=size, available=available)


def resolve_saved_fab_top_left(
    saved: tuple[int, int] | None,
    *,
    size: int,
    available: QRect,
    edge_margin: int = 20,
) -> QPoint:
    """Return clamped `saved` position, or the default when unset / sentinel.

    Uses the screen that still contains the saved point; if that monitor is gone
    (for example 4K coords on a 1024-by-768 display), clamps into `available`.

    """
    if saved is None or saved == _POS_FALLBACK or saved[0] < 0 or saved[1] < 0:
        return default_fab_top_left(size=size, available=available, edge_margin=edge_margin)
    screen = QGuiApplication.screenAt(QPoint(saved[0], saved[1]))
    target = screen.availableGeometry() if screen is not None else available
    return clamp_fab_top_left(saved[0], saved[1], size=size, available=target)
