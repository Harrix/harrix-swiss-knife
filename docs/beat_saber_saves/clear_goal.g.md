---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `clear_goal.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `clear_goal_from_config`](#-function-clear_goal_from_config)
- [🔧 Function `clear_goal_require_screenshot_from_config`](#-function-clear_goal_require_screenshot_from_config)
- [🔧 Function `clear_meets_goal`](#-function-clear_meets_goal)
- [🔧 Function `clear_status_kind`](#-function-clear_status_kind)
- [🔧 Function `config_key`](#-function-config_key)
- [🔧 Function `normalize_clear_goal`](#-function-normalize_clear_goal)
- [🔧 Function `screenshot_config_key`](#-function-screenshot_config_key)

</details>

## 🔧 Function `clear_goal_from_config`

```python
def clear_goal_from_config(config: dict | None) -> str
```

Return a normalized clear goal from `config.json` (or the default).

<details>
<summary>Code:</summary>

```python
def clear_goal_from_config(config: dict | None) -> str:
    if not config:
        return CLEAR_GOAL_DEFAULT
    return normalize_clear_goal(config.get(_CONFIG_KEY))
```

</details>

## 🔧 Function `clear_goal_require_screenshot_from_config`

```python
def clear_goal_require_screenshot_from_config(config: dict | None) -> bool
```

Return whether the clear goal also requires a leaderboard screenshot.

<details>
<summary>Code:</summary>

```python
def clear_goal_require_screenshot_from_config(config: dict | None) -> bool:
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
```

</details>

## 🔧 Function `clear_meets_goal`

```python
def clear_meets_goal(*, difficulty: int, rank_name: str, full_combo: bool, goal: str) -> bool
```

Return `True` when a saved clear satisfies `goal` for `difficulty`.

<details>
<summary>Code:</summary>

```python
def clear_meets_goal(
    *,
    difficulty: int,
    rank_name: str,
    full_combo: bool,
    goal: str,
) -> bool:
    normalized = normalize_clear_goal(goal)
    if normalized == CLEAR_GOAL_ANY_CLEAR:
        return True
    if _requires_ss_full_combo(difficulty, normalized):
        return is_ss_rank(rank_name) and full_combo
    return True
```

</details>

## 🔧 Function `clear_status_kind`

```python
def clear_status_kind(*, difficulty: int, rank_name: str | None, full_combo: bool, goal: str, require_screenshot: bool = False, has_screenshot: bool = True) -> ClearStatusKind
```

Classify a clear for UI coloring under `goal`.

<details>
<summary>Code:</summary>

```python
def clear_status_kind(
    *,
    difficulty: int,
    rank_name: str | None,
    full_combo: bool,
    goal: str,
    require_screenshot: bool = False,
    has_screenshot: bool = True,
) -> ClearStatusKind:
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
```

</details>

## 🔧 Function `config_key`

```python
def config_key() -> str
```

Return the `config.json` key for the clear goal setting.

<details>
<summary>Code:</summary>

```python
def config_key() -> str:
    return _CONFIG_KEY
```

</details>

## 🔧 Function `normalize_clear_goal`

```python
def normalize_clear_goal(value: object) -> str
```

Return a known clear-goal ID, falling back to the default.

<details>
<summary>Code:</summary>

```python
def normalize_clear_goal(value: object) -> str:
    text = str(value or "").strip().casefold().replace("-", "_")
    known = {choice for choice, _label in CLEAR_GOAL_CHOICES}
    if text in known:
        return text
    return CLEAR_GOAL_DEFAULT
```

</details>

## 🔧 Function `screenshot_config_key`

```python
def screenshot_config_key() -> str
```

Return the `config.json` key for the screenshot requirement.

<details>
<summary>Code:</summary>

```python
def screenshot_config_key() -> str:
    return _SCREENSHOT_CONFIG_KEY
```

</details>
