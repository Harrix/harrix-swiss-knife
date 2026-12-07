"""Persist Vector Icons UI settings in config files."""

from __future__ import annotations

from pathlib import Path

import harrix_pylib as h

from harrix_swiss_knife.paths import get_config_path_str, get_temp_config_path

ICON_SIZE_KEY = "vector_icons_icon_size"
ICON_SIZES_KEY = "vector_icons_icon_sizes"
CATEGORY_ICONS_KEY = "vector_icons_category_icons"
FAVORITES_KEY = "vector_icons_favorites"
FAVORITES_CATEGORY = "Favorites"
LAST_ICONS_KEY = "vector_icons_last_icons"
LAST_FOLDER_KEY = "vector_icons_last_folder"
RECENT_FOLDERS_KEY = "vector_icons_recent_folders"
PINNED_FOLDERS_KEY = "path_vector_icons_pinned"
RECENT_FOLDERS_MAX_KEY = "vector_icons_recent_folders_max"
GRID_SORT_KEY = "vector_icons_grid_sort"
GRID_SORT_REVERSE_KEY = "vector_icons_grid_sort_reverse"
SHOW_NUMBERS_KEY = "vector_icons_show_numbers"
VARIANT_VIEW_MODE_KEY = "vector_icons_variant_view_mode"
SPLITTER_SIZES_KEY = "vector_icons_splitter_sizes"
LEFT_SPLITTER_SIZES_KEY = "vector_icons_left_splitter_sizes"
VARIANTS_SPLITTER_SIZES_KEY = "vector_icons_variants_splitter_sizes"
ICON_SIZE_MIN = 64
ICON_SIZE_MAX = 256
ICON_SIZE_DEFAULT = 160
ICON_SIZE_WHEEL_STEP = 8
RECENT_FOLDERS_MAX_DEFAULT = 12
RECENT_FOLDERS_MAX_LIMIT = 50
SPLITTER_SIZES_DEFAULT = (200, 900, 320)
LEFT_SPLITTER_SIZES_DEFAULT = (220, 280)
VARIANTS_SPLITTER_SIZES_DEFAULT = (180, 420)

GRID_SORT_DEFAULT = "default"
GRID_SORT_ALPHA = "alpha"
GRID_SORT_DATE = "date"
GRID_SORT_LEGACY_REVERSE = "reverse"
GRID_SORT_MODES: tuple[tuple[str, str], ...] = (
    (GRID_SORT_DEFAULT, "Current order"),
    (GRID_SORT_ALPHA, "Alphabetical"),
    (GRID_SORT_DATE, "By date"),
)
GRID_SORT_MODE_IDS = frozenset(mode_id for mode_id, _label in GRID_SORT_MODES)


def add_favorites(folder: Path, family_ids: list[str]) -> list[str]:
    """Append `family_ids` to favorites for `folder`, keeping existing order."""
    return save_favorites(folder, [*load_favorites(folder), *family_ids])


def clamp_icon_size(value: object) -> int:
    """Return icon size clamped to the supported slider range."""
    if isinstance(value, bool):
        return ICON_SIZE_DEFAULT
    if isinstance(value, int):
        size = value
    elif isinstance(value, float):
        size = int(value)
    elif isinstance(value, str):
        try:
            size = int(value.strip())
        except ValueError:
            return ICON_SIZE_DEFAULT
    else:
        return ICON_SIZE_DEFAULT
    return max(ICON_SIZE_MIN, min(ICON_SIZE_MAX, size))


def clamp_recent_folders_max(value: object) -> int:
    """Return recent-folders capacity clamped to a safe range."""
    if isinstance(value, bool):
        return RECENT_FOLDERS_MAX_DEFAULT
    if isinstance(value, int):
        size = value
    elif isinstance(value, float):
        size = int(value)
    elif isinstance(value, str):
        try:
            size = int(value.strip())
        except ValueError:
            return RECENT_FOLDERS_MAX_DEFAULT
    else:
        return RECENT_FOLDERS_MAX_DEFAULT
    return max(1, min(RECENT_FOLDERS_MAX_LIMIT, size))


def is_favorites_category(name: str | None) -> bool:
    """Return whether `name` is the sidebar Favorites category."""
    return bool(name) and name.casefold() == FAVORITES_CATEGORY.casefold()


def load_category_icons() -> dict[str, str]:
    """Load category → family-id map from `config-temp.json`."""
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return {}
    raw = config.get(CATEGORY_ICONS_KEY)
    if not isinstance(raw, dict):
        return {}
    result: dict[str, str] = {}
    for key, value in raw.items():
        category = str(key).strip()
        family_id = str(value).strip()
        if category and family_id:
            result[category] = family_id
    return result


def load_favorites(folder: Path) -> list[str]:
    """Return favorite family IDs for `folder`, oldest first."""
    return load_favorites_map().get(_folder_key(folder), [])


def load_favorites_map() -> dict[str, list[str]]:
    """Load folder → favorite family-id lists from `config-temp.json`."""
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return {}
    raw = config.get(FAVORITES_KEY)
    if not isinstance(raw, dict):
        return {}
    result: dict[str, list[str]] = {}
    for key, value in raw.items():
        folder = _normalize_folder_key(str(key))
        ids = _clean_family_ids(value)
        if folder and ids:
            result[folder] = ids
    return result


def load_grid_sort_mode() -> str:
    """Load main-grid sort mode from `config-temp.json`."""
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return GRID_SORT_DEFAULT
    raw = str(config.get(GRID_SORT_KEY, GRID_SORT_DEFAULT) or "").strip().casefold()
    if raw == GRID_SORT_LEGACY_REVERSE:
        return GRID_SORT_DEFAULT
    return raw if raw in GRID_SORT_MODE_IDS else GRID_SORT_DEFAULT


def load_grid_sort_reverse() -> bool:
    """Load whether the main-grid sort order is reversed."""
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return False
    if GRID_SORT_REVERSE_KEY in config:
        return bool(config.get(GRID_SORT_REVERSE_KEY))
    # Legacy: "reverse" used to be a sort mode of its own.
    raw = str(config.get(GRID_SORT_KEY, "") or "").strip().casefold()
    return raw == GRID_SORT_LEGACY_REVERSE


def load_icon_size(folder: Path | None = None) -> int:
    """Load icon display size from `config-temp.json`.

    When `folder` is set, prefer that library's stored size, then the global
    last-used size, then the default.

    """
    if folder is not None:
        per_folder = load_icon_sizes_map().get(_folder_key(folder))
        if per_folder is not None:
            return per_folder
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return ICON_SIZE_DEFAULT
    return clamp_icon_size(config.get(ICON_SIZE_KEY, ICON_SIZE_DEFAULT))


def load_icon_sizes_map() -> dict[str, int]:
    """Load folder → icon display size map from `config-temp.json`."""
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return {}
    raw = config.get(ICON_SIZES_KEY)
    if not isinstance(raw, dict):
        return {}
    result: dict[str, int] = {}
    for key, value in raw.items():
        folder = _normalize_folder_key(str(key))
        if not folder:
            continue
        result[folder] = clamp_icon_size(value)
    return result


def load_last_folder() -> Path | None:
    """Return the last opened icons folder, if stored and existing."""
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return None
    raw = str(config.get(LAST_FOLDER_KEY) or "").strip()
    if not raw or raw.startswith("<"):
        return None
    path = Path(raw)
    if not path.is_dir():
        return None
    return path


def load_last_icon(folder: Path) -> str | None:
    """Return the last selected family ID for `folder`, if stored."""
    family_id = load_last_icons().get(_folder_key(folder), "").strip()
    return family_id or None


def load_last_icons() -> dict[str, str]:
    """Load folder → last family-id map from `config-temp.json`."""
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return {}
    raw = config.get(LAST_ICONS_KEY)
    if not isinstance(raw, dict):
        return {}
    result: dict[str, str] = {}
    for key, value in raw.items():
        folder = _normalize_folder_key(str(key))
        family_id = str(value).strip()
        if folder and family_id:
            result[folder] = family_id
    return result


def load_left_splitter_sizes() -> list[int]:
    """Return left vertical splitter sizes (folders, categories)."""
    return _load_int_list(LEFT_SPLITTER_SIZES_KEY, list(LEFT_SPLITTER_SIZES_DEFAULT), expected_len=2)


def load_pinned_folders() -> list[Path]:
    """Load pinned folders from `config.json` (`path_vector_icons_pinned`).

    When the key is absent, fall back to `path_vector_icons` and
    `path_vector_icons_ai` when those paths exist. An explicit empty list in
    config stays empty (no fallback).

    """
    try:
        config = h.dev.config_load(get_config_path_str())
    except (FileNotFoundError, OSError, ValueError):
        return []
    if PINNED_FOLDERS_KEY in config:
        return _parse_path_list(config.get(PINNED_FOLDERS_KEY), existing_only=False)
    fallback: list[Path] = []
    for key in ("path_vector_icons", "path_vector_icons_ai"):
        raw = str(config.get(key) or "").strip()
        if not raw or raw.startswith("<"):
            continue
        path = Path(raw)
        if path.is_dir() and path not in fallback:
            fallback.append(path)
    return fallback


def load_recent_folders() -> list[Path]:
    """Load recent folders from `config-temp.json`, newest first."""
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return []
    paths = _parse_path_list(config.get(RECENT_FOLDERS_KEY))
    return paths[: load_recent_folders_max()]


def load_recent_folders_max() -> int:
    """Load max unique recent folders from `config.json`."""
    try:
        config = h.dev.config_load(get_config_path_str())
    except (FileNotFoundError, OSError, ValueError):
        return RECENT_FOLDERS_MAX_DEFAULT
    return clamp_recent_folders_max(config.get(RECENT_FOLDERS_MAX_KEY, RECENT_FOLDERS_MAX_DEFAULT))


def load_show_numbers() -> bool:
    """Load whether main-grid tiles show 1-based index numbers."""
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return False
    return bool(config.get(SHOW_NUMBERS_KEY, False))


def load_splitter_sizes() -> list[int]:
    """Return main horizontal splitter sizes (left, center, right)."""
    return _load_int_list(SPLITTER_SIZES_KEY, list(SPLITTER_SIZES_DEFAULT), expected_len=3)


def load_variant_view_mode() -> str:
    """Return persisted View combobox mode ID, or `featured`."""
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return "featured"
    raw = str(config.get(VARIANT_VIEW_MODE_KEY) or "").strip().casefold()
    return raw or "featured"


def load_variants_splitter_sizes() -> list[int]:
    """Return right-panel vertical splitter sizes (meta header, variants grid)."""
    return _load_int_list(VARIANTS_SPLITTER_SIZES_KEY, list(VARIANTS_SPLITTER_SIZES_DEFAULT), expected_len=2)


def pin_folder(path: Path) -> list[Path]:
    """Add `path` to pinned folders in `config.json` and return the new list."""
    resolved = path.expanduser().resolve()
    if not resolved.is_dir():
        return load_pinned_folders()
    try:
        config = h.dev.config_load(get_config_path_str())
    except (FileNotFoundError, OSError, ValueError):
        config = {}
    if PINNED_FOLDERS_KEY in config:
        existing = _parse_path_list(config.get(PINNED_FOLDERS_KEY), existing_only=False)
    else:
        # Materialize fallback defaults before appending.
        existing = load_pinned_folders()
    updated = [resolved, *[item for item in existing if item.resolve() != resolved]]
    return save_pinned_folders(updated)


def remember_recent_folder(path: Path) -> list[Path]:
    """Prepend `path` to recent folders and persist in `config-temp.json`."""
    resolved = path.expanduser().resolve()
    if not resolved.is_dir():
        return load_recent_folders()
    max_count = load_recent_folders_max()
    current = [item for item in load_recent_folders() if item.resolve() != resolved]
    updated = [resolved, *current][:max_count]
    _ensure_temp_config()
    h.dev.config_update_value(
        RECENT_FOLDERS_KEY,
        [_path_to_config_string(item) for item in updated],
        get_config_path_str(),
        is_temp=True,
    )
    return updated


def remove_favorites(folder: Path, family_ids: list[str]) -> list[str]:
    """Remove `family_ids` from favorites for `folder`."""
    drop = {item.strip() for item in family_ids if item.strip()}
    return save_favorites(folder, [item for item in load_favorites(folder) if item not in drop])


def rename_favorite(folder: Path, old_family_id: str, new_family_id: str) -> list[str]:
    """Replace `old_family_id` with `new_family_id` in favorites when present."""
    old_id = old_family_id.strip()
    new_id = new_family_id.strip()
    current = load_favorites(folder)
    if not old_id or old_id not in current:
        return current
    updated: list[str] = []
    seen: set[str] = set()
    for item in current:
        replacement = new_id if item == old_id else item
        if not replacement or replacement in seen:
            continue
        seen.add(replacement)
        updated.append(replacement)
    return save_favorites(folder, updated)


def save_category_icons(mapping: dict[str, str]) -> None:
    """Persist category → family-id map in `config-temp.json`."""
    cleaned: dict[str, str] = {}
    for key, value in mapping.items():
        category = str(key).strip()
        family_id = str(value).strip()
        if category and family_id:
            cleaned[category] = family_id
    _ensure_temp_config()
    h.dev.config_update_value(
        CATEGORY_ICONS_KEY,
        cleaned,
        get_config_path_str(),
        is_temp=True,
    )


def save_favorites(folder: Path, family_ids: list[str]) -> list[str]:
    """Persist favorite family IDs for `folder` in `config-temp.json`."""
    cleaned = _clean_family_ids(family_ids)
    mapping = load_favorites_map()
    key = _folder_key(folder)
    if cleaned:
        mapping[key] = cleaned
    else:
        mapping.pop(key, None)
    _ensure_temp_config()
    h.dev.config_update_value(
        FAVORITES_KEY,
        mapping,
        get_config_path_str(),
        is_temp=True,
    )
    return cleaned


def save_grid_sort_mode(mode: str) -> str:
    """Persist main-grid sort mode in `config-temp.json`."""
    cleaned = mode.strip().casefold()
    if cleaned not in GRID_SORT_MODE_IDS:
        cleaned = GRID_SORT_DEFAULT
    _ensure_temp_config()
    h.dev.config_update_value(
        GRID_SORT_KEY,
        cleaned,
        get_config_path_str(),
        is_temp=True,
    )
    return cleaned


def save_grid_sort_reverse(*, enabled: bool) -> None:
    """Persist whether the main-grid sort order is reversed."""
    _ensure_temp_config()
    h.dev.config_update_value(
        GRID_SORT_REVERSE_KEY,
        bool(enabled),
        get_config_path_str(),
        is_temp=True,
    )


def save_icon_size(size: int, folder: Path | None = None) -> int:
    """Persist icon display size in `config-temp.json`.

    Always updates the global last-used size. When `folder` is set, also stores
    the size for that icons library root.

    """
    cleaned = clamp_icon_size(size)
    _ensure_temp_config()
    h.dev.config_update_value(
        ICON_SIZE_KEY,
        cleaned,
        get_config_path_str(),
        is_temp=True,
    )
    if folder is None:
        return cleaned
    try:
        resolved = folder.expanduser().resolve()
    except OSError:
        return cleaned
    if not resolved.is_dir():
        return cleaned
    mapping = load_icon_sizes_map()
    mapping[_folder_key(resolved)] = cleaned
    h.dev.config_update_value(
        ICON_SIZES_KEY,
        mapping,
        get_config_path_str(),
        is_temp=True,
    )
    return cleaned


def save_last_folder(folder: Path) -> None:
    """Remember the last opened icons folder in `config-temp.json`."""
    resolved = folder.expanduser().resolve()
    if not resolved.is_dir():
        return
    _ensure_temp_config()
    h.dev.config_update_value(
        LAST_FOLDER_KEY,
        _path_to_config_string(resolved),
        get_config_path_str(),
        is_temp=True,
    )


def save_last_icon(folder: Path, family_id: str) -> None:
    """Remember `family_id` as the last selected icon in `folder`."""
    cleaned_id = family_id.strip()
    if not cleaned_id:
        return
    mapping = load_last_icons()
    mapping[_folder_key(folder)] = cleaned_id
    _ensure_temp_config()
    h.dev.config_update_value(
        LAST_ICONS_KEY,
        mapping,
        get_config_path_str(),
        is_temp=True,
    )


def save_left_splitter_sizes(sizes: list[int]) -> list[int]:
    """Persist left vertical splitter sizes in `config-temp.json`."""
    cleaned = _clean_positive_ints(sizes, expected_len=2, fallback=list(LEFT_SPLITTER_SIZES_DEFAULT))
    _ensure_temp_config()
    h.dev.config_update_value(
        LEFT_SPLITTER_SIZES_KEY,
        cleaned,
        get_config_path_str(),
        is_temp=True,
    )
    return cleaned


def save_pinned_folders(paths: list[Path]) -> list[Path]:
    """Replace pinned folders in `config.json` and return the saved list."""
    updated: list[Path] = []
    seen: set[str] = set()
    for path in paths:
        try:
            resolved = path.expanduser().resolve()
        except OSError:
            resolved = path.expanduser()
        key = _path_to_config_string(resolved)
        if key in seen:
            continue
        seen.add(key)
        updated.append(resolved)
    h.dev.config_update_value(
        PINNED_FOLDERS_KEY,
        [_path_to_config_string(item) for item in updated],
        get_config_path_str(),
    )
    return updated


def save_show_numbers(*, enabled: bool) -> None:
    """Persist main-grid number visibility in `config-temp.json`."""
    _ensure_temp_config()
    h.dev.config_update_value(
        SHOW_NUMBERS_KEY,
        enabled,
        get_config_path_str(),
        is_temp=True,
    )


def save_splitter_sizes(sizes: list[int]) -> list[int]:
    """Persist main horizontal splitter sizes in `config-temp.json`."""
    cleaned = _clean_positive_ints(sizes, expected_len=3, fallback=list(SPLITTER_SIZES_DEFAULT))
    _ensure_temp_config()
    h.dev.config_update_value(
        SPLITTER_SIZES_KEY,
        cleaned,
        get_config_path_str(),
        is_temp=True,
    )
    return cleaned


def save_variant_view_mode(mode: str) -> str:
    """Persist View combobox mode ID in `config-temp.json`."""
    cleaned = mode.strip().casefold() or "featured"
    _ensure_temp_config()
    h.dev.config_update_value(
        VARIANT_VIEW_MODE_KEY,
        cleaned,
        get_config_path_str(),
        is_temp=True,
    )
    return cleaned


def save_variants_splitter_sizes(sizes: list[int]) -> list[int]:
    """Persist right-panel vertical splitter sizes in `config-temp.json`."""
    cleaned = _clean_positive_ints(sizes, expected_len=2, fallback=list(VARIANTS_SPLITTER_SIZES_DEFAULT))
    _ensure_temp_config()
    h.dev.config_update_value(
        VARIANTS_SPLITTER_SIZES_KEY,
        cleaned,
        get_config_path_str(),
        is_temp=True,
    )
    return cleaned


def set_category_icon(category: str, family_id: str) -> dict[str, str]:
    """Assign `family_id` as the icon for `category` and persist the map."""
    mapping = load_category_icons()
    mapping[category.strip()] = family_id.strip()
    save_category_icons(mapping)
    return mapping


def sidebar_category_names(catalog_names: list[str], *, has_favorites: bool = False) -> list[str]:
    """Return sidebar categories with Favorites first when it has icons."""
    rest = [name for name in catalog_names if not is_favorites_category(name)]
    if has_favorites:
        return [FAVORITES_CATEGORY, *rest]
    return rest


def toggle_favorite(folder: Path, family_id: str) -> tuple[list[str], bool]:
    """Add or remove `family_id` in favorites for `folder`.

    Returns:

    - The updated favorite IDs
    - `True` when the icon was added, `False` when it was removed

    """
    cleaned = family_id.strip()
    current = load_favorites(folder)
    if cleaned in current:
        return save_favorites(folder, [item for item in current if item != cleaned]), False
    return save_favorites(folder, [*current, cleaned]), True


def unpin_folder(path: Path) -> list[Path]:
    """Remove `path` from pinned folders in `config.json` and return the new list."""
    target = _path_to_config_string(path)
    updated = [item for item in load_pinned_folders() if _path_to_config_string(item) != target]
    return save_pinned_folders(updated)


def _clean_family_ids(raw: object) -> list[str]:
    if isinstance(raw, str):
        values = [raw]
    elif isinstance(raw, list):
        values = raw
    else:
        return []
    result: list[str] = []
    seen: set[str] = set()
    for item in values:
        family_id = str(item).strip()
        if not family_id or family_id in seen:
            continue
        seen.add(family_id)
        result.append(family_id)
    return result


def _clean_positive_ints(values: list[int], *, expected_len: int, fallback: list[int]) -> list[int]:
    cleaned: list[int] = []
    for value in values:
        try:
            number = int(value)
        except (TypeError, ValueError):
            continue
        if number > 0:
            cleaned.append(number)
    if len(cleaned) != expected_len:
        return list(fallback)
    return cleaned


def _ensure_temp_config() -> None:
    temp_config_path = get_temp_config_path()
    temp_config_path.parent.mkdir(parents=True, exist_ok=True)
    if not temp_config_path.exists() or temp_config_path.stat().st_size == 0:
        temp_config_path.write_text("{}", encoding="utf-8")


def _folder_key(path: Path) -> str:
    return _path_to_config_string(path)


def _load_int_list(key: str, fallback: list[int], *, expected_len: int) -> list[int]:
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return list(fallback)
    raw = config.get(key)
    if not isinstance(raw, list):
        return list(fallback)
    return _clean_positive_ints(raw, expected_len=expected_len, fallback=fallback)


def _normalize_folder_key(raw: str) -> str:
    text = raw.strip()
    if not text or text.startswith("<"):
        return ""
    return _path_to_config_string(Path(text))


def _parse_path_list(raw: object, *, existing_only: bool = True) -> list[Path]:
    if not isinstance(raw, list):
        return []
    result: list[Path] = []
    seen: set[str] = set()
    for item in raw:
        text = str(item).strip()
        if not text or text.startswith("<"):
            continue
        path = Path(text)
        key = _path_to_config_string(path)
        if key in seen:
            continue
        seen.add(key)
        if existing_only and not path.is_dir():
            continue
        result.append(path)
    return result


def _path_to_config_string(path: Path) -> str:
    """Return normalized path string for config files (forward slashes)."""
    try:
        return path.expanduser().resolve().as_posix()
    except OSError:
        return path.as_posix()
