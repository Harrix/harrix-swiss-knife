---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `config_model.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `AiProviderSettings`](#%EF%B8%8F-class-aiprovidersettings)
- [🏛️ Class `AiSettings`](#%EF%B8%8F-class-aisettings)
- [🏛️ Class `AnthropicSettings`](#%EF%B8%8F-class-anthropicsettings)
- [🏛️ Class `AppConfig`](#%EF%B8%8F-class-appconfig)
- [🏛️ Class `BothubSettings`](#%EF%B8%8F-class-bothubsettings)
- [🏛️ Class `FoodCalorieThresholds`](#%EF%B8%8F-class-foodcaloriethresholds)
- [🏛️ Class `FoodPersonAgeHeight`](#%EF%B8%8F-class-foodpersonageheight)
- [🏛️ Class `FoodPersonProfile`](#%EF%B8%8F-class-foodpersonprofile)
- [🏛️ Class `GeminiSettings`](#%EF%B8%8F-class-geminisettings)
- [🏛️ Class `HotkeyEntry`](#%EF%B8%8F-class-hotkeyentry)
- [🏛️ Class `MusicBeeConfig`](#%EF%B8%8F-class-musicbeeconfig)
- [🏛️ Class `OpenAISettings`](#%EF%B8%8F-class-openaisettings)
- [🏛️ Class `OpenRouterSettings`](#%EF%B8%8F-class-openroutersettings)
- [🏛️ Class `PersonalDataSettings`](#%EF%B8%8F-class-personaldatasettings)
- [🔧 Function `clamp_ui_font_scale`](#-function-clamp_ui_font_scale)
- [🔧 Function `clamp_ui_font_size_pt`](#-function-clamp_ui_font_size_pt)
- [🔧 Function `get_main_window_sort_mode`](#-function-get_main_window_sort_mode)
- [🔧 Function `get_show_main_window_on_startup`](#-function-get_show_main_window_on_startup)
- [🔧 Function `get_ui_font_scale`](#-function-get_ui_font_scale)
- [🔧 Function `get_ui_font_size_pt`](#-function-get_ui_font_size_pt)
- [🔧 Function `get_ui_theme`](#-function-get_ui_theme)
- [🔧 Function `load_app_config`](#-function-load_app_config)
- [🔧 Function `restart_required_config_keys`](#-function-restart_required_config_keys)
- [🔧 Function `set_main_window_sort_mode`](#-function-set_main_window_sort_mode)
- [🔧 Function `set_show_main_window_on_startup`](#-function-set_show_main_window_on_startup)
- [🔧 Function `set_ui_theme`](#-function-set_ui_theme)
- [🔧 Function `validate_app_config`](#-function-validate_app_config)

</details>

## 🏛️ Class `AiProviderSettings`

```python
class AiProviderSettings(TypedDict, total=False)
```

AI provider connection settings.

<details>
<summary>Code:</summary>

```python
class AiProviderSettings(TypedDict, total=False):

    base_url: str
    model: str
    speech_model: str
    max_image_side: int
    max_tokens: int
    proxy: str
```

</details>

## 🏛️ Class `AiSettings`

```python
class AiSettings(TypedDict, total=False)
```

Preferred AI provider, providers, API keys, prompts, and shared transport.

`provider` is the stable Settings value. BotHub.chat / BotHub.ru failover
stores the live site in `config-temp.json`, not here.

<details>
<summary>Code:</summary>

```python
class AiSettings(TypedDict, total=False):

    api_keys: dict[str, str]
    provider: str
    providers: dict[str, AiProviderSettings]
    prompts: dict[str, str]
    speech_provider: str
    transfer_private_data_default_api_keys: list[str]
    max_image_side: int
    image_table_model: NotRequired[str]
    proxy: str
```

</details>

## 🏛️ Class `AnthropicSettings`

```python
class AnthropicSettings(TypedDict, total=False)
```

Anthropic Messages API settings.

<details>
<summary>Code:</summary>

```python
class AnthropicSettings(TypedDict, total=False):

    base_url: str
    model: str
    max_tokens: int
```

</details>

## 🏛️ Class `AppConfig`

```python
class AppConfig(TypedDict, total=False)
```

Known top-level keys of the application config.

Extra keys are allowed at runtime; this model documents the stable surface.

<details>
<summary>Code:</summary>

```python
class AppConfig(TypedDict, total=False):

    editor: str
    editor_notes: NotRequired[str]
    hotkeys: list[HotkeyEntry]
    path_github: str
    path_notes: str
    path_diary: str
    path_dream: str
    path_cases: str
    path_memories: str
    path_quotes: str
    path_habit_comments: NotRequired[str]
    path_articles: str
    path_totalcmd_ini: str
    path_harrix_notes_explorer: str
    paths_python_projects: list[str]
    paths_python_libraries: list[str]
    paths_rust_projects: NotRequired[list[str]]
    paths_rust_project_creation: NotRequired[list[str]]
    paths_notes: list[str]
    paths_notes_beautify_md_only: NotRequired[list[str]]
    paths_git: list[str]
    paths_git_roots: NotRequired[list[str]]
    vscode_workspace_notes: str
    vscode_workspace_articles: str
    ai: AiSettings
    github_token: str
    pypi_token: str
    sqlite_finance: str
    sqlite_fitness: str
    sqlite_food: str
    sqlite_habits: str
    sqlite_snippets: str
    habits_sport_lookback_days: NotRequired[int]
    food_calorie_thresholds: FoodCalorieThresholds
    food_calorie_thresholds_configured: NotRequired[bool]
    food_person_profile: NotRequired[FoodPersonProfile]
    block_drives: list[str]
    markdown_templates: dict[str, Any]
    personal_data: PersonalDataSettings
    show_main_window_on_startup: bool
    ui_font_size_pt: NotRequired[float]
    ui_font_scale: NotRequired[float]
    ui_theme: NotRequired[str]
    data_for_hsk_root: NotRequired[str]
    data_for_hsk_notes_folders: NotRequired[list[str]]
    data_for_hsk_setup_done: NotRequired[bool]
    android_build_variant: str
    path_photos: str
    path_backups: NotRequired[str]
    musicbee: NotRequired[MusicBeeConfig]
    path_vector_icons: NotRequired[str]
    path_vector_icons_ai: NotRequired[str]
    path_vector_icons_source_app: NotRequired[str]
    path_vector_icons_pinned: NotRequired[list[str]]
    vector_icons_recent_folders_max: NotRequired[int]
```

</details>

## 🏛️ Class `BothubSettings`

```python
class BothubSettings(TypedDict, total=False)
```

BotHub API settings.

<details>
<summary>Code:</summary>

```python
class BothubSettings(TypedDict, total=False):

    base_url: str
    model: str
    speech_model: str
    max_image_side: int
    proxy: str
```

</details>

## 🏛️ Class `FoodCalorieThresholds`

```python
class FoodCalorieThresholds(TypedDict, total=False)
```

Calorie threshold bands for the food tracker UI.

<details>
<summary>Code:</summary>

```python
class FoodCalorieThresholds(TypedDict, total=False):

    low: int
    medium_low: int
    medium_high: int
```

</details>

## 🏛️ Class `FoodPersonAgeHeight`

```python
class FoodPersonAgeHeight(TypedDict, total=False)
```

Age / height snapshot in `config-temp.json` (`food_person_age_height`).

<details>
<summary>Code:</summary>

```python
class FoodPersonAgeHeight(TypedDict, total=False):

    age: int
    height_cm: float
    age_recorded_on: str
```

</details>

## 🏛️ Class `FoodPersonProfile`

```python
class FoodPersonProfile(TypedDict, total=False)
```

Body metrics used to estimate `food_calorie_thresholds`.

<details>
<summary>Code:</summary>

```python
class FoodPersonProfile(TypedDict, total=False):

    sex: str
    age: int
    height_cm: float
    weight_kg: float
    activity: str
    want_to_lose_weight: bool
```

</details>

## 🏛️ Class `GeminiSettings`

```python
class GeminiSettings(TypedDict, total=False)
```

Google Gemini generateContent settings.

<details>
<summary>Code:</summary>

```python
class GeminiSettings(TypedDict, total=False):

    base_url: str
    model: str
    speech_model: str
```

</details>

## 🏛️ Class `HotkeyEntry`

```python
class HotkeyEntry(TypedDict)
```

One hotkey binding entry from config.

<details>
<summary>Code:</summary>

```python
class HotkeyEntry(TypedDict):

    action: str
    hotkeys: NotRequired[list[str]]
    hotkey: NotRequired[str]
```

</details>

## 🏛️ Class `MusicBeeConfig`

```python
class MusicBeeConfig(TypedDict, total=False)
```

MusicBee playlist check paths and Stream rules.

<details>
<summary>Code:</summary>

```python
class MusicBeeConfig(TypedDict, total=False):

    library_dir: str
    music_root: str
    stream_root: str
    backup_dir: str
    audio_extensions: list[str]
    stream_playlist_prefix: str
    rules: list[dict[str, Any]]
```

</details>

## 🏛️ Class `OpenAISettings`

```python
class OpenAISettings(TypedDict, total=False)
```

OpenAI chat completions and Whisper settings.

<details>
<summary>Code:</summary>

```python
class OpenAISettings(TypedDict, total=False):

    base_url: str
    model: str
    speech_model: str
```

</details>

## 🏛️ Class `OpenRouterSettings`

```python
class OpenRouterSettings(TypedDict, total=False)
```

Open Router OpenAI-compatible chat and speech settings.

<details>
<summary>Code:</summary>

```python
class OpenRouterSettings(TypedDict, total=False):

    base_url: str
    model: str
    speech_model: str
```

</details>

## 🏛️ Class `PersonalDataSettings`

```python
class PersonalDataSettings(TypedDict, total=False)
```

Author/contact fields for note frontmatter (@hsk-sync:new-note).

<details>
<summary>Code:</summary>

```python
class PersonalDataSettings(TypedDict, total=False):

    enabled: bool
    author: str
    author_email: str
```

</details>

## 🔧 Function `clamp_ui_font_scale`

```python
def clamp_ui_font_scale(value: float) -> float
```

Clamp `ui_font_scale` to the supported range.

<details>
<summary>Code:</summary>

```python
def clamp_ui_font_scale(value: float) -> float:
    return min(UI_FONT_SCALE_MAX, max(UI_FONT_SCALE_MIN, value))
```

</details>

## 🔧 Function `clamp_ui_font_size_pt`

```python
def clamp_ui_font_size_pt(value: float) -> float
```

Clamp `ui_font_size_pt` to the supported range.

<details>
<summary>Code:</summary>

```python
def clamp_ui_font_size_pt(value: float) -> float:
    return min(UI_FONT_SIZE_PT_MAX, max(UI_FONT_SIZE_PT_MIN, value))
```

</details>

## 🔧 Function `get_main_window_sort_mode`

```python
def get_main_window_sort_mode(temp_config: dict[str, Any] | None = None) -> str
```

Return commands-window sort mode (`menu` or `newest`) from `config-temp.json`.

<details>
<summary>Code:</summary>

```python
def get_main_window_sort_mode(temp_config: dict[str, Any] | None = None) -> str:
    data = temp_config
    if data is None:
        try:
            loaded = h.dev.config_load(get_config_path_str(), is_temp=True)
            data = loaded if isinstance(loaded, dict) else {}
        except (FileNotFoundError, OSError, TypeError, ValueError):
            data = {}
    value = data.get(MAIN_WINDOW_SORT_MODE_KEY)
    if isinstance(value, str) and value in MAIN_WINDOW_SORT_MODES:
        return value
    if temp_config is None:
        migrated = _migrate_main_window_sort_mode_from_config()
        if migrated is not None:
            return migrated
    return MAIN_WINDOW_SORT_MODE_DEFAULT
```

</details>

## 🔧 Function `get_show_main_window_on_startup`

```python
def get_show_main_window_on_startup(config: dict[str, Any] | None = None) -> bool
```

Return whether the commands window should open when the app starts.

<details>
<summary>Code:</summary>

```python
def get_show_main_window_on_startup(config: dict[str, Any] | None = None) -> bool:
    data = config
    if data is None:
        try:
            data = load_app_config()
        except (OSError, TypeError, ValueError):
            return SHOW_MAIN_WINDOW_ON_STARTUP_DEFAULT
    value = data.get(SHOW_MAIN_WINDOW_ON_STARTUP_KEY, SHOW_MAIN_WINDOW_ON_STARTUP_DEFAULT)
    return value if isinstance(value, bool) else SHOW_MAIN_WINDOW_ON_STARTUP_DEFAULT
```

</details>

## 🔧 Function `get_ui_font_scale`

```python
def get_ui_font_scale(config: dict[str, Any] | None = None) -> float
```

Return the global UI font multiplier from `config.json` (`1.0` by default).

<details>
<summary>Code:</summary>

```python
def get_ui_font_scale(config: dict[str, Any] | None = None) -> float:
    data = config
    if data is None:
        try:
            data = load_app_config()
        except (OSError, TypeError, ValueError):
            return UI_FONT_SCALE_DEFAULT
    raw = data.get(UI_FONT_SCALE_KEY, UI_FONT_SCALE_DEFAULT)
    try:
        value = float(raw)
    except (TypeError, ValueError):
        return UI_FONT_SCALE_DEFAULT
    if value < UI_FONT_SCALE_MIN or value > UI_FONT_SCALE_MAX:
        return UI_FONT_SCALE_DEFAULT
    return value
```

</details>

## 🔧 Function `get_ui_font_size_pt`

```python
def get_ui_font_size_pt(config: dict[str, Any] | None = None) -> float | None
```

Return configured base UI font size in points, or `None` when unset/invalid.

<details>
<summary>Code:</summary>

```python
def get_ui_font_size_pt(config: dict[str, Any] | None = None) -> float | None:
    data = config
    if data is None:
        try:
            data = load_app_config()
        except (OSError, TypeError, ValueError):
            return None
    raw = data.get(UI_FONT_SIZE_PT_KEY)
    if raw is None:
        return None
    try:
        value = float(raw)
    except (TypeError, ValueError):
        return None
    if value < UI_FONT_SIZE_PT_MIN or value > UI_FONT_SIZE_PT_MAX:
        return None
    return value
```

</details>

## 🔧 Function `get_ui_theme`

```python
def get_ui_theme(config: dict[str, Any] | None = None) -> str
```

Return the Fluent UI theme (`light` or `dark`) from `config.json`.

<details>
<summary>Code:</summary>

```python
def get_ui_theme(config: dict[str, Any] | None = None) -> str:
    data = config
    if data is None:
        try:
            data = load_app_config()
        except (OSError, TypeError, ValueError):
            return UI_THEME_DEFAULT
    value = data.get(UI_THEME_KEY, UI_THEME_DEFAULT)
    if isinstance(value, str) and value.strip().casefold() in UI_THEMES:
        return value.strip().casefold()
    return UI_THEME_DEFAULT
```

</details>

## 🔧 Function `load_app_config`

```python
def load_app_config(config_path: str | None = None) -> dict[str, Any]
```

Load config JSON and return a plain dict after soft validation.

<details>
<summary>Code:</summary>

```python
def load_app_config(config_path: str | None = None) -> dict[str, Any]:
    path = config_path or get_config_path_str()
    loaded = h.dev.config_load(path)
    if not isinstance(loaded, dict):
        msg = f"Config root must be a JSON object: {path}"
        raise TypeError(msg)
    validate_app_config(loaded)
    return loaded
```

</details>

## 🔧 Function `restart_required_config_keys`

```python
def restart_required_config_keys(before: dict[str, Any], after: dict[str, Any]) -> list[str]
```

Return restart-required keys whose values changed from `before` to `after`.

Args:

- `before` (`dict[str, Any]`): Config snapshot before save.
- `after` (`dict[str, Any]`): Config that will be written.

Returns:

- `list[str]`: Changed keys that apply only after an application restart.

<details>
<summary>Code:</summary>

```python
def restart_required_config_keys(before: dict[str, Any], after: dict[str, Any]) -> list[str]:
    return [key for key in sorted(RESTART_REQUIRED_CONFIG_KEYS) if before.get(key) != after.get(key)]
```

</details>

## 🔧 Function `set_main_window_sort_mode`

```python
def set_main_window_sort_mode(*, mode: str) -> None
```

Write `main_window_sort_mode` to `config-temp.json`.

<details>
<summary>Code:</summary>

```python
def set_main_window_sort_mode(*, mode: str) -> None:
    if mode not in MAIN_WINDOW_SORT_MODES:
        msg = f"Invalid main_window_sort_mode: {mode!r}"
        raise ValueError(msg)
    _ensure_temp_config()
    h.dev.config_update_value(
        MAIN_WINDOW_SORT_MODE_KEY,
        mode,
        get_config_path_str(),
        is_temp=True,
    )
    _remove_main_window_sort_mode_from_config()
```

</details>

## 🔧 Function `set_show_main_window_on_startup`

```python
def set_show_main_window_on_startup(*, enabled: bool, config_path: str | None = None) -> None
```

Write `show_main_window_on_startup` to `config.json`.

<details>
<summary>Code:</summary>

```python
def set_show_main_window_on_startup(*, enabled: bool, config_path: str | None = None) -> None:
    path = Path(config_path or get_config_path_str())
    with path.open(encoding="utf-8") as handle:
        data = json.load(handle)
    if not isinstance(data, dict):
        msg = f"Config root must be a JSON object: {path}"
        raise TypeError(msg)
    data[SHOW_MAIN_WINDOW_ON_STARTUP_KEY] = bool(enabled)
    path.write_text(h.dev.dumps_pretty_json(data), encoding="utf-8")
```

</details>

## 🔧 Function `set_ui_theme`

```python
def set_ui_theme(*, theme: str, config_path: str | None = None) -> None
```

Write `ui_theme` (`light` or `dark`) to `config.json`.

<details>
<summary>Code:</summary>

```python
def set_ui_theme(*, theme: str, config_path: str | None = None) -> None:
    if theme not in UI_THEMES:
        msg = f"Invalid ui_theme: {theme!r}"
        raise ValueError(msg)
    path = Path(config_path or get_config_path_str())
    with path.open(encoding="utf-8") as handle:
        data = json.load(handle)
    if not isinstance(data, dict):
        msg = f"Config root must be a JSON object: {path}"
        raise TypeError(msg)
    data[UI_THEME_KEY] = theme
    path.write_text(h.dev.dumps_pretty_json(data), encoding="utf-8")
```

</details>

## 🔧 Function `validate_app_config`

```python
def validate_app_config(config: dict[str, Any]) -> list[str]
```

Validate config shape; return human-readable warnings (never raises for soft issues).

Raises:

- `TypeError`: When required container types are wrong (e.g. `hotkeys` is not a list).

<details>
<summary>Code:</summary>

```python
def validate_app_config(config: dict[str, Any]) -> list[str]:
    warnings: list[str] = []

    hotkeys = config.get("hotkeys")
    if hotkeys is not None:
        if not isinstance(hotkeys, list):
            msg = "Config key 'hotkeys' must be a list."
            raise TypeError(msg)
        for index, item in enumerate(hotkeys):
            if not isinstance(item, dict):
                msg = f"Config hotkeys[{index}] must be an object."
                raise TypeError(msg)
            action = str(item.get("action") or "").strip()
            if not action:
                msg = f"Config hotkeys[{index}] is missing non-empty 'action'."
                raise TypeError(msg)

    for key in (
        "paths_python_projects",
        "paths_python_libraries",
        "paths_rust_projects",
        "paths_rust_project_creation",
        "paths_notes",
        "paths_notes_beautify_md_only",
        "paths_git",
        "paths_git_roots",
        "block_drives",
        "transfer_private_data_default_api_keys",
    ):
        value = config.get(key)
        if value is not None and not isinstance(value, list):
            msg = f"Config key '{key}' must be a list."
            raise TypeError(msg)

    templates = config.get("markdown_templates")
    if templates is not None and not isinstance(templates, dict):
        msg = "Config key 'markdown_templates' must be an object."
        raise TypeError(msg)

    personal_data = config.get("personal_data")
    if personal_data is not None and not isinstance(personal_data, dict):
        msg = "Config key 'personal_data' must be an object."
        raise TypeError(msg)

    ai = config.get("ai")
    if ai is not None:
        if not isinstance(ai, dict):
            msg = "Config key 'ai' must be an object."
            raise TypeError(msg)
        for key in ("api_keys", "providers", "prompts"):
            value = ai.get(key)
            if value is not None and not isinstance(value, dict):
                msg = f"Config key 'ai.{key}' must be an object."
                raise TypeError(msg)
        ai_default_keys = ai.get("transfer_private_data_default_api_keys")
        if ai_default_keys is not None and not isinstance(ai_default_keys, list):
            msg = "Config key 'ai.transfer_private_data_default_api_keys' must be a list."
            raise TypeError(msg)

    for key in _RECOMMENDED_KEYS:
        value = config.get(key)
        if value is None or (isinstance(value, str) and not value.strip()):
            warnings.append(f"Missing recommended config key: {key}")
        elif isinstance(value, str) and value.startswith("<YOUR_"):
            warnings.append(f"Config key '{key}' still has a placeholder value.")

    return warnings
```

</details>
