"""Load annotation color palette (Quick paste colors when available)."""

from __future__ import annotations

from pathlib import Path

import harrix_pylib as h
from PySide6.QtWidgets import QApplication

from harrix_swiss_knife.apps.snippets.constants import ZONE_COLOR
from harrix_swiss_knife.apps.snippets.seed import SEED_COLORS, ensure_seed_colors
from harrix_swiss_knife.paths import get_config_path_str

_HEX_DIGITS = frozenset("0123456789abcdefABCDEF")
_HEX_LENGTHS = frozenset({3, 6, 8})


def load_annotation_colors() -> list[tuple[str, str]]:
    """Return `(hex, hint)` colors from Quick paste DB, else the seed list."""
    if QApplication.instance() is None:
        return list(SEED_COLORS)
    try:
        config = h.dev.config_load(get_config_path_str())
    except (OSError, TypeError, ValueError):
        return list(SEED_COLORS)
    raw = str(config.get("sqlite_snippets") or "").strip()
    if not raw:
        return list(SEED_COLORS)
    db_path = Path(raw)
    if not db_path.is_file():
        return list(SEED_COLORS)
    try:
        from harrix_swiss_knife.apps.snippets.database_manager import DatabaseManager  # noqa: PLC0415

        manager = DatabaseManager(str(db_path))
        ensure_seed_colors(manager)
        items = manager.list_items(ZONE_COLOR)
        manager.close()
    except (OSError, RuntimeError, ValueError):
        return list(SEED_COLORS)
    colors: list[tuple[str, str]] = []
    for item in items:
        hex_value = _normalized_annotation_hex(item.value)
        if hex_value is None:
            continue
        colors.append((hex_value, (item.hint or "").strip()))
    return colors or list(SEED_COLORS)


def _normalized_annotation_hex(value: str) -> str | None:
    """Return `#rrggbb` / `#rgb` / `#aarrggbb`, or `None` when `value` is not hex."""
    text = value.strip()
    body = text.removeprefix("#")
    if len(body) not in _HEX_LENGTHS or any(char not in _HEX_DIGITS for char in body):
        return None
    return f"#{body.casefold()}"
