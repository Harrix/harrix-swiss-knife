---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `ai_screenshot_fab_settings.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [📎 Constant `ENABLED_KEY`](#-constant-enabled_key)
- [📎 Constant `POS_KEY`](#-constant-pos_key)
- [📎 Constant `clear_fab_position`](#-constant-clear_fab_position)
- [📎 Constant `ensure_fab_enabled_setting`](#-constant-ensure_fab_enabled_setting)
- [📎 Constant `load_fab_enabled`](#-constant-load_fab_enabled)
- [📎 Constant `load_fab_position`](#-constant-load_fab_position)
- [📎 Constant `save_fab_enabled`](#-constant-save_fab_enabled)
- [📎 Constant `save_fab_position`](#-constant-save_fab_position)
- [🔧 Function `resolve_fab_top_left`](#-function-resolve_fab_top_left)

</details>

## 📎 Constant `ENABLED_KEY`

```python
ENABLED_KEY = _SETTINGS.enabled_key
```

_No docstring provided._

## 📎 Constant `POS_KEY`

```python
POS_KEY = _SETTINGS.pos_key
```

_No docstring provided._

## 📎 Constant `clear_fab_position`

```python
clear_fab_position = _SETTINGS.clear_fab_position
```

_No docstring provided._

## 📎 Constant `ensure_fab_enabled_setting`

```python
ensure_fab_enabled_setting = _SETTINGS.ensure_fab_enabled_setting
```

_No docstring provided._

## 📎 Constant `load_fab_enabled`

```python
load_fab_enabled = _SETTINGS.load_fab_enabled
```

_No docstring provided._

## 📎 Constant `load_fab_position`

```python
load_fab_position = _SETTINGS.load_fab_position
```

_No docstring provided._

## 📎 Constant `save_fab_enabled`

```python
save_fab_enabled = _SETTINGS.save_fab_enabled
```

_No docstring provided._

## 📎 Constant `save_fab_position`

```python
save_fab_position = _SETTINGS.save_fab_position
```

_No docstring provided._

## 🔧 Function `resolve_fab_top_left`

```python
def resolve_fab_top_left(*, size: int, available: QRect, edge_margin: int = 20) -> QPoint
```

Return clamped saved position, or the default when unset / sentinel.

<details>
<summary>Code:</summary>

```python
def resolve_fab_top_left(*, size: int, available: QRect, edge_margin: int = 20) -> QPoint:
    return resolve_saved_fab_top_left(
        load_fab_position(),
        size=size,
        available=available,
        edge_margin=edge_margin,
    )
```

</details>
