"""Lucide taxonomy and colors for Food catalog item icons.

Each `food_items.icon_lucide` value is a Lucide ID from the allowed set below.
Colors follow food categories (greens → green, fruit → red/orange, meat → red,
drinks → blue/cyan, …). AI prompts receive a compact catalog of category → ids
instead of the full Lucide library.

"""

from __future__ import annotations

from dataclasses import dataclass
from typing import TYPE_CHECKING

from harrix_swiss_knife.qt_lucide_icon import (
    LUCIDE_COLOR_BLUE,
    LUCIDE_COLOR_CYAN,
    LUCIDE_COLOR_DARK,
    LUCIDE_COLOR_GREEN,
    LUCIDE_COLOR_GREEN_2,
    LUCIDE_COLOR_ORANGE,
    LUCIDE_COLOR_RED,
    LUCIDE_COLOR_TURQUOISE,
    create_lucide_icon,
    lucide_svg_path,
)

if TYPE_CHECKING:
    from PySide6.QtGui import QIcon

# List / autocomplete glyph size (larger than the old 16px drink marker).
FOOD_ITEM_ICON_SIZE = 22

_CATEGORY_GOLD = "#c49a2a"
_CATEGORY_PURPLE = "#8e6bb5"
_TSV_MIN_COLUMNS = 2


@dataclass(frozen=True, slots=True)
class FoodIconCategory:
    """One food icon family: label, stroke color, and allowed Lucide ids."""

    key: str
    label: str
    color: str
    icons: tuple[str, ...]


def compact_food_icon_catalog_for_prompt() -> str:
    """Return a short multi-line catalog for AI prompts (category: ID, ID, …)."""
    lines = [f"{category.key}: {', '.join(category.icons)}" for category in FOOD_ICON_CATEGORIES]
    return "\n".join(lines)


def create_food_catalog_icon(
    icon_lucide: str | None,
    *,
    is_drink: bool = False,
    size: int = FOOD_ITEM_ICON_SIZE,
) -> QIcon:
    """Return a colored Lucide icon for a catalog row (fallback by drink flag)."""
    name = normalize_food_item_lucide(icon_lucide, is_drink=is_drink)
    color = food_item_lucide_color(name)
    return create_lucide_icon(name, size, color=color)


def food_item_lucide_color(icon_lucide: str) -> str:
    """Return the category stroke for `icon_lucide`, or dark ink as fallback."""
    key = (icon_lucide or "").strip().lower()
    return FOOD_ITEM_LUCIDE_COLORS.get(key, LUCIDE_COLOR_DARK)


def normalize_food_item_lucide(icon_lucide: str | None, *, is_drink: bool = False) -> str:
    """Return a valid Lucide ID, preferring stored value then drink/food defaults."""
    raw = (icon_lucide or "").strip().lower()
    if raw and raw in FOOD_ITEM_LUCIDE_ALLOWED and lucide_svg_path(raw) is not None:
        return raw
    if is_drink:
        return DEFAULT_DRINK_LUCIDE
    return DEFAULT_FOOD_ITEM_LUCIDE


def parse_food_icon_assignments(text: str) -> dict[str, str]:
    r"""Parse TSV `Name\tlucide-id` lines into a name → Lucide map (allowed ids only)."""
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


FOOD_ICON_CATEGORIES: tuple[FoodIconCategory, ...] = (
    FoodIconCategory(
        "drinks",
        "Drinks",
        LUCIDE_COLOR_CYAN,
        ("coffee", "cup-soda", "glass-water", "milk", "wine", "beer"),
    ),
    FoodIconCategory(
        "greens",
        "Greens / vegetables",
        LUCIDE_COLOR_GREEN,
        ("leaf", "salad", "carrot", "bean"),
    ),
    FoodIconCategory(
        "fruit",
        "Fruit",
        LUCIDE_COLOR_ORANGE,
        ("apple", "banana", "cherry", "citrus", "grape"),
    ),
    FoodIconCategory(
        "meat",
        "Meat / poultry",
        LUCIDE_COLOR_RED,
        ("beef", "drumstick"),
    ),
    FoodIconCategory(
        "fish",
        "Fish / seafood",
        LUCIDE_COLOR_BLUE,
        ("fish",),
    ),
    FoodIconCategory(
        "dairy",
        "Dairy / eggs",
        LUCIDE_COLOR_TURQUOISE,
        ("egg", "milk"),
    ),
    FoodIconCategory(
        "grains",
        "Grains / bakery",
        _CATEGORY_GOLD,
        ("wheat", "croissant", "sandwich", "cookie", "cake", "cupcake"),
    ),
    FoodIconCategory(
        "sweets",
        "Sweets / dessert",
        _CATEGORY_PURPLE,
        ("candy", "ice-cream-cone", "ice-cream-bowl", "popcorn"),
    ),
    FoodIconCategory(
        "prepared",
        "Prepared / other",
        LUCIDE_COLOR_GREEN_2,
        ("utensils", "soup", "pizza", "cooking-pot", "nut"),
    ),
)

FOOD_ITEM_LUCIDE_ALLOWED: frozenset[str] = frozenset(
    icon for category in FOOD_ICON_CATEGORIES for icon in category.icons
)

FOOD_ITEM_LUCIDE_COLORS: dict[str, str] = {
    icon: category.color for category in FOOD_ICON_CATEGORIES for icon in category.icons
}

DEFAULT_FOOD_ITEM_LUCIDE = "salad"
DEFAULT_DRINK_LUCIDE = "coffee"
