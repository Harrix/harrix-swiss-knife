"""When a Beat Saber chart counts as cleared for tracker progress coloring."""

from __future__ import annotations

from typing import Literal

from harrix_swiss_knife.beat_saber_saves.chart_order import is_ss_rank

# Easy / Normal / Hard must be SS + Full Combo; Expert / Expert+ need any clear.
CLEAR_GOAL_RELAXED_EXPERT = "relaxed_expert"
# Every chart must be SS + Full Combo.
CLEAR_GOAL_SS_FULL_COMBO = "ss_full_combo"
# Any saved clear counts for every difficulty.
CLEAR_GOAL_ANY_CLEAR = "any_clear"

CLEAR_GOAL_DEFAULT = CLEAR_GOAL_RELAXED_EXPERT

CLEAR_GOAL_CHOICES: tuple[tuple[str, str], ...] = (
    (
        CLEAR_GOAL_RELAXED_EXPERT,
        "Easy-Hard: SS Full Combo · Expert / Expert+: any clear",
    ),
    (
        CLEAR_GOAL_SS_FULL_COMBO,
        "All charts: SS Full Combo",
    ),
    (
        CLEAR_GOAL_ANY_CLEAR,
        "All charts: any clear",
    ),
)

ClearStatusKind = Literal["missing", "perfect", "done", "short"]

_CONFIG_KEY = "beat_saber_clear_goal"
_SCREENSHOT_CONFIG_KEY = "beat_saber_clear_goal_require_screenshot"
_EXPERT_DIFFICULTY = 3
_TRUE_TEXT = frozenset({"1", "true", "yes", "on"})


def clear_goal_from_config(config: dict | None) -> str:
    """Return a normalized clear goal from `config.json` (or the default)."""
    if not config:
        return CLEAR_GOAL_DEFAULT
    return normalize_clear_goal(config.get(_CONFIG_KEY))


def clear_goal_require_screenshot_from_config(config: dict | None) -> bool:
    """Return whether the clear goal also requires a leaderboard screenshot."""
    if not config:
        return False
    value = config.get(_SCREENSHOT_CONFIG_KEY)
    if isinstance(value, bool):
        return value
    if isinstance(value, str):
        return value.strip().casefold() in _TRUE_TEXT
    if isinstance(value, int):
        return value != 0
    return False


def clear_meets_goal(
    *,
    difficulty: int,
    rank_name: str,
    full_combo: bool,
    goal: str,
) -> bool:
    """Return `True` when a saved clear satisfies `goal` for `difficulty`."""
    normalized = normalize_clear_goal(goal)
    if normalized == CLEAR_GOAL_ANY_CLEAR:
        return True
    if _requires_ss_full_combo(difficulty, normalized):
        return is_ss_rank(rank_name) and full_combo
    return True


def clear_status_kind(
    *,
    difficulty: int,
    rank_name: str | None,
    full_combo: bool,
    goal: str,
    require_screenshot: bool = False,
    has_screenshot: bool = True,
) -> ClearStatusKind:
    """Classify a clear for UI coloring under `goal`."""
    if rank_name is None:
        return "missing"
    if not clear_meets_goal(
        difficulty=difficulty,
        rank_name=rank_name,
        full_combo=full_combo,
        goal=goal,
    ):
        return "short"
    if require_screenshot and not has_screenshot:
        return "short"
    if is_ss_rank(rank_name) and full_combo:
        return "perfect"
    return "done"


def config_key() -> str:
    """Return the `config.json` key for the clear goal setting."""
    return _CONFIG_KEY


def normalize_clear_goal(value: object) -> str:
    """Return a known clear-goal ID, falling back to the default."""
    text = str(value or "").strip().casefold().replace("-", "_")
    known = {choice for choice, _label in CLEAR_GOAL_CHOICES}
    if text in known:
        return text
    return CLEAR_GOAL_DEFAULT


def screenshot_config_key() -> str:
    """Return the `config.json` key for the screenshot requirement."""
    return _SCREENSHOT_CONFIG_KEY


def _requires_ss_full_combo(difficulty: int, goal: str) -> bool:
    if goal == CLEAR_GOAL_ANY_CLEAR:
        return False
    if goal == CLEAR_GOAL_RELAXED_EXPERT:
        return difficulty < _EXPERT_DIFFICULTY
    return True
