"""BeatSaver / in-game characteristic and difficulty ordering helpers."""

from __future__ import annotations

from harrix_swiss_knife.beat_saber_saves.report import DIFFICULTY_NAMES

# BeatSaver map page / in-game mode list order.
CHARACTERISTIC_ORDER: tuple[str, ...] = (
    "Standard",
    "OneSaber",
    "NoArrows",
    "90Degree",
    "360Degree",
    "Lightshow",
    "Lawless",
    "Legacy",
)

CHARACTERISTIC_DISPLAY: dict[str, str] = {
    "Standard": "",
    "OneSaber": "One Saber",
    "NoArrows": "No Arrows",
    "90Degree": "90 Degree",
    "360Degree": "360 Degree",
    "Lightshow": "Lightshow",
    "Lawless": "Lawless",
    "Legacy": "Legacy",
}


def characteristic_display_name(characteristic: str) -> str:
    """Return a human-readable mode name (empty for Standard)."""
    if characteristic in CHARACTERISTIC_DISPLAY:
        return CHARACTERISTIC_DISPLAY[characteristic]
    return characteristic


def characteristic_sort_key(characteristic: str) -> tuple[int, str]:
    """Return a sort key for BeatSaver characteristic order."""
    try:
        return (CHARACTERISTIC_ORDER.index(characteristic), "")
    except ValueError:
        return (len(CHARACTERISTIC_ORDER), characteristic.casefold())


def chart_label(characteristic: str, difficulty: int) -> str:
    """Return a full label such as `Easy`, `Expert+`, or `One Saber Expert`."""
    diff = difficulty_display_name(difficulty)
    mode = characteristic_display_name(characteristic)
    if not mode:
        return diff
    return f"{mode} {diff}"


def chart_sort_key(characteristic: str, difficulty: int) -> tuple[int, str, int]:
    """Return a sort key for mode then difficulty (Easy → Expert+)."""
    mode_index, mode_fallback = characteristic_sort_key(characteristic)
    return (mode_index, mode_fallback, difficulty)


def difficulty_display_name(difficulty: int) -> str:
    """Return the full difficulty name, or a fallback."""
    if 0 <= difficulty < len(DIFFICULTY_NAMES):
        return DIFFICULTY_NAMES[difficulty]
    return f"Diff{difficulty}"


def is_ss_rank(rank_name: str) -> bool:
    """Return `True` for SS or SSS ranks."""
    return rank_name in {"SS", "SSS"}
