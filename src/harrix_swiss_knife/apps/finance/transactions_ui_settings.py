"""Persist Finance Transactions-tab layout preferences in `config-temp.json`."""

from __future__ import annotations

from typing import TYPE_CHECKING

import harrix_pylib as h

from harrix_swiss_knife.apps.common.tracker_splitter_settings import clean_positive_ints
from harrix_swiss_knife.paths import ensure_temp_config as _ensure_temp_config
from harrix_swiss_knife.paths import get_config_path_str

if TYPE_CHECKING:
    from collections.abc import Sequence

# v2 defaults: narrower form (~320), steadier categories (~290), table gets the rest.
SPLITTER_SIZES_KEY = "finance_transactions_splitter_sizes_v2"
COLUMN_VISIBILITY_KEY = "finance_transactions_column_visibility"
SPLITTER_SIZES_DEFAULT = (320, 290, 958)
# Logical column indices in `tableView_transactions` (Description=0 … Total=7).
OPTIONAL_COLUMN_ENGLISH = 1
TRANSACTION_COL_DESCRIPTION = 0
TRANSACTION_COL_ENGLISH = 1
TRANSACTION_COL_AMOUNT = 2
TRANSACTION_COL_CATEGORY = 3
TRANSACTION_COL_CURRENCY = 4
TRANSACTION_COL_DATE = 5
TRANSACTION_COL_TAG = 6
TRANSACTION_COL_TOTAL_PER_DAY = 7
EXPECTED_SPLITTER_LEN = 3

# Ordinary columns the user may toggle. Total per day stays hidden (lives in day
# headers). Date stays hidden while day/month grouping is on; filtered views show it.
# Description stays visible: day headers paint through that column when spanned.
TOGGLEABLE_COLUMNS: tuple[tuple[str, int, str], ...] = (
    ("record_id", -1, "Show record ID"),
    ("english", TRANSACTION_COL_ENGLISH, "Show English"),
    ("amount", TRANSACTION_COL_AMOUNT, "Show Amount"),
    ("category", TRANSACTION_COL_CATEGORY, "Show Category"),
    ("currency", TRANSACTION_COL_CURRENCY, "Show Currency"),
    ("tag", TRANSACTION_COL_TAG, "Show Tag"),
)
# Hidden whenever day/month grouping is active. Filtered (flat) mode shows Date.
GROUPED_HIDDEN_COLUMNS: tuple[int, ...] = (TRANSACTION_COL_DATE, TRANSACTION_COL_TOTAL_PER_DAY)
# Always hidden — day totals are only shown in group banners.
ALWAYS_HIDDEN_COLUMNS: tuple[int, ...] = (TRANSACTION_COL_TOTAL_PER_DAY,)
DEFAULT_COLUMN_VISIBILITY: dict[str, bool] = {key: True for key, _index, _label in TOGGLEABLE_COLUMNS}


def load_column_visibility() -> dict[str, bool]:
    """Return persisted column/header visibility flags merged with defaults."""
    flags = dict(DEFAULT_COLUMN_VISIBILITY)
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return flags
    raw = config.get(COLUMN_VISIBILITY_KEY)
    if not isinstance(raw, dict):
        return flags
    for key, value in raw.items():
        if isinstance(key, str) and isinstance(value, bool) and key in flags:
            flags[key] = value
    return flags


def load_splitter_sizes() -> list[int]:
    """Return Transactions-tab splitter sizes (form, categories, table)."""
    return _load_int_list(SPLITTER_SIZES_KEY, list(SPLITTER_SIZES_DEFAULT), expected_len=EXPECTED_SPLITTER_LEN)


def save_column_visibility(flags: dict[str, bool]) -> dict[str, bool]:
    """Persist column/header visibility flags."""
    cleaned = {key: bool(value) for key, value in flags.items() if isinstance(key, str)}
    # Keep unknown keys (forward-compatible) but always store known defaults too.
    merged = dict(DEFAULT_COLUMN_VISIBILITY)
    merged.update(cleaned)
    _ensure_temp_config()
    h.dev.config_update_value(
        COLUMN_VISIBILITY_KEY,
        merged,
        get_config_path_str(),
        is_temp=True,
    )
    return merged


def save_splitter_sizes(sizes: Sequence[int]) -> list[int]:
    """Persist Transactions-tab splitter sizes."""
    cleaned = clean_positive_ints(sizes, expected_len=EXPECTED_SPLITTER_LEN, fallback=list(SPLITTER_SIZES_DEFAULT))
    _ensure_temp_config()
    h.dev.config_update_value(
        SPLITTER_SIZES_KEY,
        cleaned,
        get_config_path_str(),
        is_temp=True,
    )
    return cleaned


def _load_int_list(key: str, fallback: list[int], *, expected_len: int) -> list[int]:
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return list(fallback)
    raw = config.get(key)
    if not isinstance(raw, list):
        return list(fallback)
    return clean_positive_ints(raw, expected_len=expected_len, fallback=fallback)
