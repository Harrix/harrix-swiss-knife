---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `food_display.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `create_drink_icon`](#-function-create_drink_icon)
- [🔧 Function `create_food_item_icon`](#-function-create_food_item_icon)
- [🔧 Function `create_recipe_icon`](#-function-create_recipe_icon)
- [🔧 Function `extract_food_name_from_display`](#-function-extract_food_name_from_display)
- [🔧 Function `format_food_name_with_calories`](#-function-format_food_name_with_calories)
- [🔧 Function `install_drink_checkbox_icon`](#-function-install_drink_checkbox_icon)
- [🔧 Function `partition_food_item_indexes_by_filter`](#-function-partition_food_item_indexes_by_filter)

</details>

## 🔧 Function `create_drink_icon`

```python
def create_drink_icon(size: int = DRINK_ICON_SIZE) -> QIcon
```

Return the colored Lucide coffee icon used for drinks.

<details>
<summary>Code:</summary>

```python
def create_drink_icon(size: int = DRINK_ICON_SIZE) -> QIcon:
    return create_lucide_icon(DRINK_LUCIDE_ICON, size, color=food_item_lucide_color(DRINK_LUCIDE_ICON))
```

</details>

## 🔧 Function `create_food_item_icon`

```python
def create_food_item_icon(size: int = DRINK_ICON_SIZE, icon_lucide: str | None = None, *, is_drink: bool = False) -> QIcon
```

Return a colored Lucide catalog icon (optional per-item ID).

<details>
<summary>Code:</summary>

```python
def create_food_item_icon(
    size: int = DRINK_ICON_SIZE,
    icon_lucide: str | None = None,
    *,
    is_drink: bool = False,
) -> QIcon:
    return create_food_catalog_icon(icon_lucide, is_drink=is_drink, size=size)
```

</details>

## 🔧 Function `create_recipe_icon`

```python
def create_recipe_icon(size: int = DRINK_ICON_SIZE) -> QIcon
```

Return the Lucide cooking-pot icon used for recipes.

<details>
<summary>Code:</summary>

```python
def create_recipe_icon(size: int = DRINK_ICON_SIZE) -> QIcon:
    return create_lucide_icon(RECIPE_LUCIDE_ICON, size, color=food_item_lucide_color("cooking-pot"))
```

</details>

## 🔧 Function `extract_food_name_from_display`

```python
def extract_food_name_from_display(display_text: str) -> str
```

Strip drink/recipe/catalog emoji prefixes and trailing calories suffix such as `(120 kcal/portion)`.

<details>
<summary>Code:</summary>

```python
def extract_food_name_from_display(display_text: str) -> str:
    if not display_text:
        return ""

    text = display_text.strip()
    if text.startswith(RECIPE_EMOJI):
        text = text[len(RECIPE_EMOJI) :].lstrip()
    if text.startswith(FOOD_ITEM_EMOJI):
        text = text[len(FOOD_ITEM_EMOJI) :].lstrip()
    if text.startswith(DRINK_EMOJI):
        text = text[len(DRINK_EMOJI) :].lstrip()

    pattern = r"\s+\(\d+\.?\d*\s+kcal/(?:portion|100g)\)$"
    return re.sub(pattern, "", text).strip()
```

</details>

## 🔧 Function `format_food_name_with_calories`

```python
def format_food_name_with_calories(food_name: str, calories_per_100g: float | None, default_portion_calories: float | None, *, is_drink: bool = False, is_recipe: bool = False) -> str
```

Append `(… kcal/portion)` or `(… kcal/100g)` when values exist.

Recipes still get a `RECIPE_EMOJI` text prefix in some list labels. Autocomplete
and drink checkboxes use Lucide icons ([`create_recipe_icon`](#-function-create_recipe_icon), [`create_drink_icon`](#-function-create_drink_icon));
`is_drink` is kept for callers.

<details>
<summary>Code:</summary>

```python
def format_food_name_with_calories(
    food_name: str,
    calories_per_100g: float | None,
    default_portion_calories: float | None,
    *,
    is_drink: bool = False,  # noqa: ARG001
    is_recipe: bool = False,
) -> str:
    if not food_name:
        return food_name

    cal_100g = _safe_float(calories_per_100g)
    portion_cal = _safe_float(default_portion_calories)

    calories_info = ""

    if portion_cal is not None:
        calories_info = f"({portion_cal:.0f} kcal/portion)"
    elif cal_100g is not None:
        calories_info = f"({cal_100g:.0f} kcal/100g)"

    result = f"{food_name} {calories_info}" if calories_info else food_name
    if is_recipe:
        result = f"{RECIPE_EMOJI} {result}"
    return result
```

</details>

## 🔧 Function `install_drink_checkbox_icon`

```python
def install_drink_checkbox_icon(checkbox: QCheckBox, *, size: int = DRINK_ICON_SIZE) -> None
```

Show the drink Lucide glyph on a drink checkbox.

<details>
<summary>Code:</summary>

```python
def install_drink_checkbox_icon(checkbox: QCheckBox, *, size: int = DRINK_ICON_SIZE) -> None:
    checkbox.setIcon(create_drink_icon(size))
    checkbox.setIconSize(QSize(size, size))
```

</details>

## 🔧 Function `partition_food_item_indexes_by_filter`

```python
def partition_food_item_indexes_by_filter(texts: Sequence[str], query: str) -> tuple[list[int], list[int]]
```

Split list indexes into autocomplete matches first, then the rest.

Empty `query` treats every row as a match. Both groups are sorted
alphabetically by food name (emoji and calorie suffixes ignored).

Args:

- `texts` (`Sequence[str]`): Display texts for each list row.
- `query` (`str`): Filter from the food name field.

Returns:

- `tuple[list[int], list[int]]`: Matching indexes, then non-matching indexes.

<details>
<summary>Code:</summary>

```python
def partition_food_item_indexes_by_filter(texts: Sequence[str], query: str) -> tuple[list[int], list[int]]:
    needle = query.strip()
    matched: list[int] = []
    unmatched: list[int] = []
    for index, text in enumerate(texts):
        if not needle or text_matches_autocomplete(text, needle):
            matched.append(index)
        else:
            unmatched.append(index)

    def sort_key(index: int) -> str:
        return extract_food_name_from_display(texts[index]).casefold()

    matched.sort(key=sort_key)
    unmatched.sort(key=sort_key)
    return matched, unmatched
```

</details>
