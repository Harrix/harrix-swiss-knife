---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `lightbox_backdrop_settings.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `load_lightbox_backdrop_color`](#-function-load_lightbox_backdrop_color)
- [🔧 Function `normalize_lightbox_backdrop_color`](#-function-normalize_lightbox_backdrop_color)
- [🔧 Function `save_lightbox_backdrop_color`](#-function-save_lightbox_backdrop_color)

</details>

## 🔧 Function `load_lightbox_backdrop_color`

```python
def load_lightbox_backdrop_color() -> str
```

Return persisted lightbox backdrop color (`white` or `black`).

<details>
<summary>Code:</summary>

```python
def load_lightbox_backdrop_color() -> str:
    try:
        config = h.dev.config_load(get_config_path_str(), is_temp=True)
    except (FileNotFoundError, OSError, ValueError):
        return LIGHTBOX_BACKDROP_COLOR_DEFAULT
    return normalize_lightbox_backdrop_color(config.get(LIGHTBOX_BACKDROP_COLOR_KEY))
```

</details>

## 🔧 Function `normalize_lightbox_backdrop_color`

```python
def normalize_lightbox_backdrop_color(value: object) -> str
```

Return `black` or `white` for a stored backdrop color value.

<details>
<summary>Code:</summary>

```python
def normalize_lightbox_backdrop_color(value: object) -> str:
    if isinstance(value, str) and value.strip().casefold() == "black":
        return "black"
    return LIGHTBOX_BACKDROP_COLOR_DEFAULT
```

</details>

## 🔧 Function `save_lightbox_backdrop_color`

```python
def save_lightbox_backdrop_color(color: str) -> str
```

Persist lightbox backdrop color and return the normalized value.

<details>
<summary>Code:</summary>

```python
def save_lightbox_backdrop_color(color: str) -> str:
    cleaned = normalize_lightbox_backdrop_color(color)
    _ensure_temp_config()
    h.dev.config_update_value(LIGHTBOX_BACKDROP_COLOR_KEY, cleaned, get_config_path_str(), is_temp=True)
    return cleaned
```

</details>
