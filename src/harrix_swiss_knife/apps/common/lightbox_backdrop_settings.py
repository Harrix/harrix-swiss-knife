"""Persist shared lightbox backdrop color in `config-temp.json`."""

from __future__ import annotations

import harrix_pylib as h

from harrix_swiss_knife.paths import ensure_temp_config as _ensure_temp_config
from harrix_swiss_knife.paths import get_config_path_str

LIGHTBOX_BACKDROP_COLOR_KEY = "lightbox_backdrop_color"
LIGHTBOX_BACKDROP_COLOR_DEFAULT = "white"


def load_lightbox_backdrop_color() -> str:
    """Return persisted lightbox backdrop color (`white` or `black`)."""
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return LIGHTBOX_BACKDROP_COLOR_DEFAULT
    return normalize_lightbox_backdrop_color(config.get(LIGHTBOX_BACKDROP_COLOR_KEY))


def normalize_lightbox_backdrop_color(value: object) -> str:
    """Return `black` or `white` for a stored backdrop color value."""
    if isinstance(value, str) and value.strip().casefold() == "black":
        return "black"
    return LIGHTBOX_BACKDROP_COLOR_DEFAULT


def save_lightbox_backdrop_color(color: str) -> str:
    """Persist lightbox backdrop color and return the normalized value."""
    cleaned = normalize_lightbox_backdrop_color(color)
    _ensure_temp_config()
    h.dev.config_update_value(LIGHTBOX_BACKDROP_COLOR_KEY, cleaned, get_config_path_str(), is_temp=True)
    return cleaned
