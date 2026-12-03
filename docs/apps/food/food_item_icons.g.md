---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `food_item_icons.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `FoodIconCategory`](#%EF%B8%8F-class-foodiconcategory)
- [🔧 Function `compact_food_icon_catalog_for_prompt`](#-function-compact_food_icon_catalog_for_prompt)
- [🔧 Function `create_food_catalog_icon`](#-function-create_food_catalog_icon)
- [🔧 Function `food_item_lucide_color`](#-function-food_item_lucide_color)
- [🔧 Function `normalize_food_item_lucide`](#-function-normalize_food_item_lucide)
- [🔧 Function `parse_food_icon_assignments`](#-function-parse_food_icon_assignments)

</details>

## 🏛️ Class `FoodIconCategory`

```python
class FoodIconCategory
```

One food icon family: label, stroke color, and allowed Lucide ids.

<details>
<summary>Code:</summary>

```python
class FoodIconCategory:

    key: str
    label: str
    color: str
    icons: tuple[str, ...]
```

</details>

## 🔧 Function `compact_food_icon_catalog_for_prompt`

```python
def compact_food_icon_catalog_for_prompt() -> str
```

Return a short multi-line catalog for AI prompts (category: ID, ID, …).

<details>
<summary>Code:</summary>

```python
def compact_food_icon_catalog_for_prompt() -> str:
    lines = [f"{category.key}: {', '.join(category.icons)}" for category in FOOD_ICON_CATEGORIES]
    return "\n".join(lines)
```

</details>

## 🔧 Function `create_food_catalog_icon`

```python
def create_food_catalog_icon(icon_lucide: str | None, *, is_drink: bool = False, size: int = FOOD_ITEM_ICON_SIZE) -> QIcon
```

Return a colored Lucide icon for a catalog row (fallback by drink flag).

<details>
<summary>Code:</summary>

```python
def create_food_catalog_icon(
    icon_lucide: str | None,
    *,
    is_drink: bool = False,
    size: int = FOOD_ITEM_ICON_SIZE,
) -> QIcon:
    name = normalize_food_item_lucide(icon_lucide, is_drink=is_drink)
    color = food_item_lucide_color(name)
    return create_lucide_icon(name, size, color=color)
```

</details>

## 🔧 Function `food_item_lucide_color`

```python
def food_item_lucide_color(icon_lucide: str) -> str
```

Return the category stroke for `icon_lucide`, or dark ink as fallback.

<details>
<summary>Code:</summary>

```python
def food_item_lucide_color(icon_lucide: str) -> str:
    key = (icon_lucide or "").strip().lower()
    return FOOD_ITEM_LUCIDE_COLORS.get(key, LUCIDE_COLOR_DARK)
```

</details>

## 🔧 Function `normalize_food_item_lucide`

```python
def normalize_food_item_lucide(icon_lucide: str | None, *, is_drink: bool = False) -> str
```

Return a valid Lucide ID, preferring stored value then drink/food defaults.

<details>
<summary>Code:</summary>

```python
def normalize_food_item_lucide(icon_lucide: str | None, *, is_drink: bool = False) -> str:
    raw = (icon_lucide or "").strip().lower()
    if raw and raw in FOOD_ITEM_LUCIDE_ALLOWED and lucide_svg_path(raw) is not None:
        return raw
    if is_drink:
        return DEFAULT_DRINK_LUCIDE
    return DEFAULT_FOOD_ITEM_LUCIDE
```

</details>

## 🔧 Function `parse_food_icon_assignments`

```python
def parse_food_icon_assignments(text: str) -> dict[str, str]
```

Parse TSV `Name\tlucide-id` lines into a name → Lucide map (allowed ids only).

<details>
<summary>Code:</summary>

````python
def parse_food_icon_assignments(text: str) -> dict[str, str]:
    assignments: dict[str, str] = {}
    for raw_line in text.strip().splitlines():
        line = raw_line.strip()
        if not line or line.startswith("```"):
            continue
        parts = line.split("\t")
        if len(parts) < _TSV_MIN_COLUMNS:
            continue
        name = parts[0].strip()
        icon = parts[1].strip().lower()
        if not name or icon not in FOOD_ITEM_LUCIDE_ALLOWED:
            continue
        if lucide_svg_path(icon) is None:
            continue
        assignments[name] = icon
    return assignments
````

</details>
