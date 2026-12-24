"""Shared config helpers for desktop apps."""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

import harrix_pylib as h

from harrix_swiss_knife.paths import get_config_path_str

DEFAULT_INITIAL_COUNT = 1000
DEFAULT_LOAD_MORE_COUNT = 500
DEFAULT_LOCAL_LANGUAGE = "ru"
DEFAULT_FITNESS_IMAGE_MAX_SIZE = 330
DEFAULT_FITNESS_IMAGE_HIGH_MAX_SIZE = 1920
DEFAULT_FITNESS_IMAGE_MIN_MAX_SIZE = 96
DEFAULT_FITNESS_IMAGE_STATIC_MAX_SIZE = 512
DEFAULT_FITNESS_WORKOUT_HISTORY_COUNT = 100
DEFAULT_FITNESS_LIGHTBOX_COUNTDOWN_SECONDS = 5
DEFAULT_FITNESS_WORKOUT_DURATION_MIN = 45
DEFAULT_HABITS_SPORT_LOOKBACK_DAYS = 31
DEFAULT_BEAT_SABER_NEW_CLEAR_SYNC_WINDOW = 3
BEAT_SABER_NEW_CLEAR_SYNC_WINDOW_KEY = "beat_saber_new_clear_sync_window"
BEAT_SABER_CLEAR_GOAL_REQUIRE_SCREENSHOT_KEY = "beat_saber_clear_goal_require_screenshot"
FITNESS_WORKOUT_DURATION_MIN_KEY = "fitness_workout_duration_min"
FITNESS_WORKOUT_GENDER_KEY = "fitness_workout_gender"
HABITS_SPORT_HABIT_NAME_KEY = "habits_sport_habit_name"
HABITS_SPORT_LOOKBACK_DAYS_KEY = "habits_sport_lookback_days"
_MAX_BEAT_SABER_NEW_CLEAR_SYNC_WINDOW = 30
_MIN_BEAT_SABER_NEW_CLEAR_SYNC_WINDOW = 1
_MAX_HABITS_SPORT_LOOKBACK_DAYS = 366
_MIN_HABITS_SPORT_LOOKBACK_DAYS = 1
_MIN_FITNESS_WORKOUT_DURATION_MIN = 10
_MAX_FITNESS_WORKOUT_DURATION_MIN = 240
_VALID_FITNESS_WORKOUT_GENDERS = frozenset({"male", "female"})

_LANGUAGE_DISPLAY_NAMES: dict[str, str] = {
    "ru": "Russian",
    "en": "English",
    "de": "German",
    "fr": "French",
    "es": "Spanish",
    "it": "Italian",
    "pt": "Portuguese",
    "pl": "Polish",
    "uk": "Ukrainian",
    "zh": "Chinese",
    "ja": "Japanese",
    "ko": "Korean",
}


def ensure_beat_saber_clear_goal_require_screenshot_setting(*, config_path: str | None = None) -> None:
    """Insert the clear-goal screenshot flag into `config.json` when missing."""
    path = config_path or get_config_path_str()
    data = h.dev.config_load(path, resolve_snippets=False)
    if BEAT_SABER_CLEAR_GOAL_REQUIRE_SCREENSHOT_KEY in data:
        return
    disabled = False
    h.dev.config_update_value(
        BEAT_SABER_CLEAR_GOAL_REQUIRE_SCREENSHOT_KEY,
        disabled,
        path,
    )


def ensure_beat_saber_new_clear_sync_window_setting(*, config_path: str | None = None) -> None:
    """Insert the New-badge sync window key into `config.json` when missing."""
    path = config_path or get_config_path_str()
    data = h.dev.config_load(path, resolve_snippets=False)
    if BEAT_SABER_NEW_CLEAR_SYNC_WINDOW_KEY in data:
        return
    h.dev.config_update_value(
        BEAT_SABER_NEW_CLEAR_SYNC_WINDOW_KEY,
        DEFAULT_BEAT_SABER_NEW_CLEAR_SYNC_WINDOW,
        path,
    )


def get_apps_fitness_image_high_max_size(config: dict[str, Any]) -> int:
    """Return max lightbox image size from `apps.fitness_image_high_max_size`.

    Always at least the small UI size. Default `1920`.

    """
    small = get_apps_fitness_image_max_size(config)
    apps = config.get("apps") or {}
    raw = apps.get("fitness_image_high_max_size", DEFAULT_FITNESS_IMAGE_HIGH_MAX_SIZE)
    try:
        return max(int(raw), small)
    except (TypeError, ValueError):
        return max(DEFAULT_FITNESS_IMAGE_HIGH_MAX_SIZE, small)


def get_apps_fitness_image_max_size(config: dict[str, Any]) -> int:
    """Return max exercise image width/height in pixels from `apps.fitness_image_max_size`.

    Larger media is scaled down so neither side exceeds this value (default `330`).
    Used for the small AVIF shown in lists, tables, and previews.

    """
    apps = config.get("apps") or {}
    raw = apps.get("fitness_image_max_size", DEFAULT_FITNESS_IMAGE_MAX_SIZE)
    try:
        return max(int(raw), 1)
    except (TypeError, ValueError):
        return DEFAULT_FITNESS_IMAGE_MAX_SIZE


def get_apps_fitness_image_min_max_size(config: dict[str, Any]) -> int:
    """Return max table-icon width/height from `apps.fitness_image_min_max_size`.

    Default `96`. Used for static WebP files under `fitness_img/min/`.

    """
    apps = config.get("apps") or {}
    raw = apps.get("fitness_image_min_max_size", DEFAULT_FITNESS_IMAGE_MIN_MAX_SIZE)
    try:
        return max(int(raw), 1)
    except (TypeError, ValueError):
        return DEFAULT_FITNESS_IMAGE_MIN_MAX_SIZE


def get_apps_fitness_image_static_max_size(config: dict[str, Any]) -> int:
    """Return max Select Exercise preview size from `apps.fitness_image_static_max_size`.

    Default `512`. Used for static WebP files under `fitness_img/static/`.

    """
    apps = config.get("apps") or {}
    raw = apps.get("fitness_image_static_max_size", DEFAULT_FITNESS_IMAGE_STATIC_MAX_SIZE)
    try:
        return max(int(raw), 1)
    except (TypeError, ValueError):
        return DEFAULT_FITNESS_IMAGE_STATIC_MAX_SIZE


def get_apps_fitness_lightbox_countdown_seconds(config: dict[str, Any]) -> int:
    """Return the ready-countdown before the exercise stopwatch starts.

    Reads `apps.fitness_lightbox_countdown_seconds`. Default `5`. Always at
    least `0` (skip the countdown and start the stopwatch immediately).

    """
    apps = config.get("apps") or {}
    raw = apps.get("fitness_lightbox_countdown_seconds", DEFAULT_FITNESS_LIGHTBOX_COUNTDOWN_SECONDS)
    try:
        return max(int(raw), 0)
    except (TypeError, ValueError):
        return DEFAULT_FITNESS_LIGHTBOX_COUNTDOWN_SECONDS


def get_apps_fitness_workout_duration_min(config: dict[str, Any]) -> int | None:
    """Return stored planned workout duration from `apps.fitness_workout_duration_min`.

    Returns minutes in `10..240`, or `None` when the user has not set a value yet.

    """
    apps = config.get("apps") or {}
    raw = apps.get(FITNESS_WORKOUT_DURATION_MIN_KEY)
    if raw is None:
        return None
    try:
        value = int(raw)
    except (TypeError, ValueError):
        return None
    if value < _MIN_FITNESS_WORKOUT_DURATION_MIN or value > _MAX_FITNESS_WORKOUT_DURATION_MIN:
        return None
    return value


def get_apps_fitness_workout_gender(config: dict[str, Any]) -> str | None:
    """Return stored workout gender from `apps.fitness_workout_gender`.

    Returns `male`, `female`, or `None` when the user has not chosen yet.

    """
    apps = config.get("apps") or {}
    raw = apps.get(FITNESS_WORKOUT_GENDER_KEY)
    gender = str(raw or "").strip().lower()
    if gender in _VALID_FITNESS_WORKOUT_GENDERS:
        return gender
    return None


def get_apps_fitness_workout_history_count(config: dict[str, Any]) -> int:
    """Return how many recent sets to send when generating a workout.

    Reads `apps.fitness_workout_history_count`. Default `100`. Always at least `1`.

    """
    apps = config.get("apps") or {}
    raw = apps.get("fitness_workout_history_count", DEFAULT_FITNESS_WORKOUT_HISTORY_COUNT)
    try:
        return max(int(raw), 1)
    except (TypeError, ValueError):
        return DEFAULT_FITNESS_WORKOUT_HISTORY_COUNT


def get_apps_list_limits(config: dict[str, Any]) -> tuple[int, int]:
    """Return `(initial_count, load_more_count)` from the shared `apps` config block.

    Used for table first-page size, scroll load-more size, and similar limits
    (autocomplete sample size, frequency window) that share the same defaults.

    """
    apps = config.get("apps") or {}
    return (
        int(apps.get("initial_count", DEFAULT_INITIAL_COUNT)),
        int(apps.get("load_more_count", DEFAULT_LOAD_MORE_COUNT)),
    )


def get_apps_local_language(config: dict[str, Any]) -> str:
    """Return local language code from `apps.local_language` (default `ru`)."""
    apps = config.get("apps") or {}
    raw = apps.get("local_language", DEFAULT_LOCAL_LANGUAGE)
    code = str(raw or DEFAULT_LOCAL_LANGUAGE).strip().lower()
    return code or DEFAULT_LOCAL_LANGUAGE


def get_apps_local_language_display_name(config: dict[str, Any]) -> str:
    """Return English display name for `apps.local_language` (e.g. `Russian`)."""
    code = get_apps_local_language(config)
    if code in _LANGUAGE_DISPLAY_NAMES:
        return _LANGUAGE_DISPLAY_NAMES[code]
    return code.upper()


def get_beat_saber_new_clear_sync_window(config: dict[str, Any]) -> int:
    """Return how many recent syncs per device count as New (default 3)."""
    raw = config.get(BEAT_SABER_NEW_CLEAR_SYNC_WINDOW_KEY, DEFAULT_BEAT_SABER_NEW_CLEAR_SYNC_WINDOW)
    try:
        value = int(raw)
    except (TypeError, ValueError):
        return DEFAULT_BEAT_SABER_NEW_CLEAR_SYNC_WINDOW
    return max(
        _MIN_BEAT_SABER_NEW_CLEAR_SYNC_WINDOW,
        min(_MAX_BEAT_SABER_NEW_CLEAR_SYNC_WINDOW, value),
    )


def get_habits_sport_habit_name(
    config: dict[str, Any] | None = None,
    *,
    config_path: str | None = None,
) -> str:
    """Return the sport habit name from `config.json`.

    When `config` includes the key (tests or an in-memory app config), that
    value wins — including an empty string. Otherwise the name is read from
    `config.json`, then from a leftover `config-temp.json` entry.

    """
    if config is not None and HABITS_SPORT_HABIT_NAME_KEY in config:
        return str(config.get(HABITS_SPORT_HABIT_NAME_KEY) or "").strip()
    path = config_path or get_config_path_str()
    name = _read_config_key(path, HABITS_SPORT_HABIT_NAME_KEY, is_temp=False)
    if name:
        return name
    return _read_config_key(path, HABITS_SPORT_HABIT_NAME_KEY, is_temp=True)


def get_habits_sport_lookback_days(config: dict[str, Any]) -> int:
    """Return how many recent days to sync from Fitness (default 31)."""
    raw = config.get(HABITS_SPORT_LOOKBACK_DAYS_KEY, DEFAULT_HABITS_SPORT_LOOKBACK_DAYS)
    try:
        value = int(raw)
    except (TypeError, ValueError):
        return DEFAULT_HABITS_SPORT_LOOKBACK_DAYS
    return max(_MIN_HABITS_SPORT_LOOKBACK_DAYS, min(_MAX_HABITS_SPORT_LOOKBACK_DAYS, value))


def set_apps_fitness_workout_duration_min(
    duration_min: int,
    *,
    config: dict[str, Any] | None = None,
    config_path: str | None = None,
) -> None:
    """Write planned workout duration into `config.json`.

    Args:

    - `duration_min` (`int`): Minutes in `10..240`.
    - `config` (`dict[str, Any] | None`): Optional in-memory config to keep in sync.
    - `config_path` (`str | None`): Config file path. Defaults to the project config.

    """
    try:
        value = int(duration_min)
    except (TypeError, ValueError) as exc:
        msg = "Workout duration must be an integer number of minutes"
        raise ValueError(msg) from exc
    if value < _MIN_FITNESS_WORKOUT_DURATION_MIN or value > _MAX_FITNESS_WORKOUT_DURATION_MIN:
        msg = (
            f"Workout duration must be between {_MIN_FITNESS_WORKOUT_DURATION_MIN} "
            f"and {_MAX_FITNESS_WORKOUT_DURATION_MIN} minutes"
        )
        raise ValueError(msg)

    path = Path(config_path or get_config_path_str())
    with path.open(encoding="utf-8") as handle:
        data = json.load(handle)
    if not isinstance(data, dict):
        msg = f"Config root must be a JSON object: {path}"
        raise TypeError(msg)
    apps = data.get("apps")
    if not isinstance(apps, dict):
        apps = {}
        data["apps"] = apps
    apps[FITNESS_WORKOUT_DURATION_MIN_KEY] = value
    path.write_text(h.dev.dumps_pretty_json(data), encoding="utf-8")
    if config is not None:
        live_apps = config.setdefault("apps", {})
        if isinstance(live_apps, dict):
            live_apps[FITNESS_WORKOUT_DURATION_MIN_KEY] = value


def set_apps_fitness_workout_gender(
    gender: str,
    *,
    config: dict[str, Any] | None = None,
    config_path: str | None = None,
) -> None:
    """Write workout gender (`male` or `female`) into `config.json`.

    Args:

    - `gender` (`str`): Athlete gender for AI workout generation.
    - `config` (`dict[str, Any] | None`): Optional in-memory config to keep in sync.
    - `config_path` (`str | None`): Config file path. Defaults to the project config.

    """
    normalized = str(gender or "").strip().lower()
    if normalized not in _VALID_FITNESS_WORKOUT_GENDERS:
        msg = f"Workout gender must be one of: {', '.join(sorted(_VALID_FITNESS_WORKOUT_GENDERS))}"
        raise ValueError(msg)

    path = Path(config_path or get_config_path_str())
    with path.open(encoding="utf-8") as handle:
        data = json.load(handle)
    if not isinstance(data, dict):
        msg = f"Config root must be a JSON object: {path}"
        raise TypeError(msg)
    apps = data.get("apps")
    if not isinstance(apps, dict):
        apps = {}
        data["apps"] = apps
    apps[FITNESS_WORKOUT_GENDER_KEY] = normalized
    path.write_text(h.dev.dumps_pretty_json(data), encoding="utf-8")
    if config is not None:
        live_apps = config.setdefault("apps", {})
        if isinstance(live_apps, dict):
            live_apps[FITNESS_WORKOUT_GENDER_KEY] = normalized


def set_habits_sport_habit_name(
    name: str,
    *,
    config: dict[str, Any] | None = None,
    config_path: str | None = None,
) -> None:
    """Write the sport habit name into `config.json`.

    Also removes a leftover copy from `config-temp.json` when present so the
    assignment survives temp-file resets.

    Args:

    - `name` (`str`): Habit name to treat as sport. Empty clears the assignment.
    - `config` (`dict[str, Any] | None`): Optional in-memory config to keep in sync.
    - `config_path` (`str | None`): Config file path. Defaults to the project config.

    """
    value = str(name or "").strip()
    path_str = config_path or get_config_path_str()
    h.dev.config_update_value(HABITS_SPORT_HABIT_NAME_KEY, value, path_str, is_temp=False)
    _strip_key_from_temp_config_file(path_str, HABITS_SPORT_HABIT_NAME_KEY)
    if config is not None:
        config[HABITS_SPORT_HABIT_NAME_KEY] = value


def _read_config_key(config_path: str, key: str, *, is_temp: bool) -> str:
    """Return a trimmed string value from main or temp config, or empty."""
    try:
        data = h.dev.config_load(config_path, is_temp=is_temp, resolve_snippets=False)
    except (FileNotFoundError, OSError, TypeError, ValueError, json.JSONDecodeError):
        return ""
    if not isinstance(data, dict):
        return ""
    return str(data.get(key) or "").strip()


def _resolve_config_file(config_path: str) -> Path:
    """Return the on-disk path `harrix_pylib` uses for `config_path`."""
    path = Path(config_path)
    if path.is_absolute():
        return path
    return Path(h.dev.get_project_root()) / path


def _sibling_temp_config_path(config_path: str) -> Path:
    """Return `config-temp.json` next to `config.json`."""
    path = _resolve_config_file(config_path)
    return path.with_name(f"{path.stem}-temp{path.suffix}")


def _strip_key_from_json_file(path: Path, key: str) -> None:
    """Remove `key` from a JSON object file when present."""
    if not path.is_file():
        return
    try:
        with path.open(encoding="utf-8") as handle:
            data = json.load(handle)
    except (OSError, TypeError, ValueError, json.JSONDecodeError):
        return
    if not isinstance(data, dict) or key not in data:
        return
    del data[key]
    path.write_text(h.dev.dumps_pretty_json(data), encoding="utf-8")


def _strip_key_from_temp_config_file(config_path: str, key: str) -> None:
    """Remove `key` from the sibling temp config when it is present."""
    _strip_key_from_json_file(_sibling_temp_config_path(config_path), key)
