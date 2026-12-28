---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `ai_screenshot_fab_settings.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `AiScreenshotFabSettings`](#%EF%B8%8F-class-aiscreenshotfabsettings)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `clear_fab_position`](#%EF%B8%8F-method-clear_fab_position)
  - [⚙️ Method `default_fab_top_left`](#%EF%B8%8F-method-default_fab_top_left)
  - [⚙️ Method `ensure_fab_enabled_setting`](#%EF%B8%8F-method-ensure_fab_enabled_setting)
  - [⚙️ Method `load_fab_enabled`](#%EF%B8%8F-method-load_fab_enabled)
  - [⚙️ Method `load_fab_position`](#%EF%B8%8F-method-load_fab_position)
  - [⚙️ Method `resolve_fab_top_left`](#%EF%B8%8F-method-resolve_fab_top_left)
  - [⚙️ Method `save_fab_enabled`](#%EF%B8%8F-method-save_fab_enabled)
  - [⚙️ Method `save_fab_position`](#%EF%B8%8F-method-save_fab_position)
- [🔧 Function `clamp_fab_top_left`](#-function-clamp_fab_top_left)
- [🔧 Function `default_fab_top_left`](#-function-default_fab_top_left)
- [🔧 Function `resolve_saved_fab_top_left`](#-function-resolve_saved_fab_top_left)

</details>

## 🏛️ Class `AiScreenshotFabSettings`

```python
class AiScreenshotFabSettings
```

Config keys and load/save helpers for one tracker FAB.

<details>
<summary>Code:</summary>

```python
class AiScreenshotFabSettings:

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
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, app_key: str) -> None
```

Bind prefs to `{app_key}_ai_screenshot_fab_*` keys.

<details>
<summary>Code:</summary>

```python
def __init__(self, app_key: str) -> None:
        self.app_key = app_key
        self.enabled_key = f"{app_key}_ai_screenshot_fab_enabled"
        self.pos_key = f"{app_key}_ai_screenshot_fab_pos_v1"
```

</details>

### ⚙️ Method `clear_fab_position`

```python
def clear_fab_position(self) -> None
```

Forget the saved position so the default placement is used next.

<details>
<summary>Code:</summary>

```python
def clear_fab_position(self) -> None:
        ensure_temp_config()
        h.dev.config_update_value(self.pos_key, list(_POS_FALLBACK), get_config_path_str(), is_temp=True)
```

</details>

### ⚙️ Method `default_fab_top_left`

```python
def default_fab_top_left(self, *, size: int, available: QRect, edge_margin: int = 20) -> QPoint
```

Return the default right-edge, vertically centered top-left point.

<details>
<summary>Code:</summary>

```python
def default_fab_top_left(self, *, size: int, available: QRect, edge_margin: int = 20) -> QPoint:
        return default_fab_top_left(size=size, available=available, edge_margin=edge_margin)
```

</details>

### ⚙️ Method `ensure_fab_enabled_setting`

```python
def ensure_fab_enabled_setting(self) -> bool
```

Ensure the enabled flag exists in `config.json`; return it.

<details>
<summary>Code:</summary>

```python
def ensure_fab_enabled_setting(self) -> bool:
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
```

</details>

### ⚙️ Method `load_fab_enabled`

```python
def load_fab_enabled(self) -> bool
```

Return whether the floating screenshot button should be shown.

<details>
<summary>Code:</summary>

```python
def load_fab_enabled(self) -> bool:
        try:
            config = h.dev.config_load(get_config_path_str(), resolve_snippets=False)
        except (FileNotFoundError, OSError, TypeError, ValueError):
            return True
        if not isinstance(config, dict):
            return True
        raw = config.get(self.enabled_key)
        return True if not isinstance(raw, bool) else raw
```

</details>

### ⚙️ Method `load_fab_position`

```python
def load_fab_position(self) -> tuple[int, int] | None
```

Return saved absolute `[left, top]`, or `None` when unset / invalid.

<details>
<summary>Code:</summary>

```python
def load_fab_position(self) -> tuple[int, int] | None:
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
```

</details>

### ⚙️ Method `resolve_fab_top_left`

```python
def resolve_fab_top_left(self, *, size: int, available: QRect, edge_margin: int = 20) -> QPoint
```

Return clamped saved position, or the default when unset / sentinel.

Uses the screen that still contains the saved point; if that monitor is gone
(for example 4K coords on a 1024-by-768 display), clamps into `available`.

<details>
<summary>Code:</summary>

```python
def resolve_fab_top_left(self, *, size: int, available: QRect, edge_margin: int = 20) -> QPoint:
        return resolve_saved_fab_top_left(
            self.load_fab_position(),
            size=size,
            available=available,
            edge_margin=edge_margin,
        )
```

</details>

### ⚙️ Method `save_fab_enabled`

```python
def save_fab_enabled(self, *, enabled: bool) -> None
```

Persist whether the floating screenshot button is shown.

<details>
<summary>Code:</summary>

```python
def save_fab_enabled(self, *, enabled: bool) -> None:
        h.dev.config_update_value(self.enabled_key, enabled, get_config_path_str())
```

</details>

### ⚙️ Method `save_fab_position`

```python
def save_fab_position(self, left: int, top: int) -> tuple[int, int]
```

Persist absolute top-left desktop coordinates for the floating button.

<details>
<summary>Code:</summary>

```python
def save_fab_position(self, left: int, top: int) -> tuple[int, int]:
        cleaned = (int(left), int(top))
        ensure_temp_config()
        h.dev.config_update_value(self.pos_key, list(cleaned), get_config_path_str(), is_temp=True)
        return cleaned
```

</details>

## 🔧 Function `clamp_fab_top_left`

```python
def clamp_fab_top_left(left: int, top: int, *, size: int, available: QRect, width: int | None = None, height: int | None = None) -> QPoint
```

Return a top-left point that keeps the FAB inside `available`.

<details>
<summary>Code:</summary>

```python
def clamp_fab_top_left(
    left: int,
    top: int,
    *,
    size: int,
    available: QRect,
    width: int | None = None,
    height: int | None = None,
) -> QPoint:
    fab_width = size if width is None else width
    fab_height = size if height is None else height
    max_left = max(available.left(), available.right() - fab_width + 1)
    max_top = max(available.top(), available.bottom() - fab_height + 1)
    return QPoint(
        min(max(left, available.left()), max_left),
        min(max(top, available.top()), max_top),
    )
```

</details>

## 🔧 Function `default_fab_top_left`

```python
def default_fab_top_left(*, size: int, available: QRect, edge_margin: int = 20) -> QPoint
```

Return the default right-edge, vertically centered top-left point.

<details>
<summary>Code:</summary>

```python
def default_fab_top_left(*, size: int, available: QRect, edge_margin: int = 20) -> QPoint:
    left = available.right() - size - edge_margin
    top = available.center().y() - size // 2
    return clamp_fab_top_left(left, top, size=size, available=available)
```

</details>

## 🔧 Function `resolve_saved_fab_top_left`

```python
def resolve_saved_fab_top_left(saved: tuple[int, int] | None, *, size: int, available: QRect, edge_margin: int = 20) -> QPoint
```

Return clamped `saved` position, or the default when unset / sentinel.

Uses the screen that still contains the saved point; if that monitor is gone
(for example 4K coords on a 1024-by-768 display), clamps into `available`.

<details>
<summary>Code:</summary>

```python
def resolve_saved_fab_top_left(
    saved: tuple[int, int] | None,
    *,
    size: int,
    available: QRect,
    edge_margin: int = 20,
) -> QPoint:
    if saved is None or saved == _POS_FALLBACK or saved[0] < 0 or saved[1] < 0:
        return default_fab_top_left(size=size, available=available, edge_margin=edge_margin)
    screen = QGuiApplication.screenAt(QPoint(saved[0], saved[1]))
    target = screen.availableGeometry() if screen is not None else available
    return clamp_fab_top_left(saved[0], saved[1], size=size, available=target)
```

</details>
