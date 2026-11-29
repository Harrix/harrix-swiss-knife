---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `chart_order.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `characteristic_sort_key`](#-function-characteristic_sort_key)
- [🔧 Function `chart_label`](#-function-chart_label)
- [🔧 Function `chart_sort_key`](#-function-chart_sort_key)
- [🔧 Function `difficulty_display_name`](#-function-difficulty_display_name)
- [🔧 Function `is_ss_rank`](#-function-is_ss_rank)

</details>

## 🔧 Function `characteristic_sort_key`

```python
def characteristic_sort_key(characteristic: str) -> tuple[int, str]
```

Return a sort key for BeatSaver characteristic order.

<details>
<summary>Code:</summary>

```python
def characteristic_sort_key(characteristic: str) -> tuple[int, str]:
    try:
        return (CHARACTERISTIC_ORDER.index(characteristic), "")
    except ValueError:
        return (len(CHARACTERISTIC_ORDER), characteristic.casefold())
```

</details>

## 🔧 Function `chart_label`

```python
def chart_label(characteristic: str, difficulty: int) -> str
```

Return a compact label such as `E`, `Ex`, `1S Ex`, or `NA H`.

<details>
<summary>Code:</summary>

```python
def chart_label(characteristic: str, difficulty: int) -> str:
    diff = DIFFICULTY_SHORT[difficulty] if 0 <= difficulty < len(DIFFICULTY_SHORT) else str(difficulty)
    mode = CHARACTERISTIC_SHORT.get(characteristic)
    if mode is None:
        mode = characteristic
    if not mode:
        return diff
    return f"{mode} {diff}"
```

</details>

## 🔧 Function `chart_sort_key`

```python
def chart_sort_key(characteristic: str, difficulty: int) -> tuple[int, str, int]
```

Return a sort key for mode then difficulty (Easy → Expert+).

<details>
<summary>Code:</summary>

```python
def chart_sort_key(characteristic: str, difficulty: int) -> tuple[int, str, int]:
    mode_index, mode_fallback = characteristic_sort_key(characteristic)
    return (mode_index, mode_fallback, difficulty)
```

</details>

## 🔧 Function `difficulty_display_name`

```python
def difficulty_display_name(difficulty: int) -> str
```

Return the full difficulty name, or a fallback.

<details>
<summary>Code:</summary>

```python
def difficulty_display_name(difficulty: int) -> str:
    if 0 <= difficulty < len(DIFFICULTY_NAMES):
        return DIFFICULTY_NAMES[difficulty]
    return f"Diff{difficulty}"
```

</details>

## 🔧 Function `is_ss_rank`

```python
def is_ss_rank(rank_name: str) -> bool
```

Return `True` for SS or SSS ranks.

<details>
<summary>Code:</summary>

```python
def is_ss_rank(rank_name: str) -> bool:
    return rank_name in {"SS", "SSS"}
```

</details>
