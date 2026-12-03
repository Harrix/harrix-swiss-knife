"""Tests for Food catalog Lucide icon taxonomy helpers."""

from __future__ import annotations

from harrix_swiss_knife.apps.food.food_item_icons import (
    compact_food_icon_catalog_for_prompt,
    normalize_food_item_lucide,
    parse_food_icon_assignments,
)


def test_compact_catalog_lists_categories() -> None:
    text = compact_food_icon_catalog_for_prompt()
    assert "drinks:" in text
    assert "greens:" in text
    assert "coffee" in text
    assert "leaf" in text


def test_normalize_falls_back_for_drinks_and_food() -> None:
    assert normalize_food_item_lucide(None, is_drink=True) == "coffee"
    assert normalize_food_item_lucide("", is_drink=False) == "salad"
    assert normalize_food_item_lucide("apple") == "apple"
    assert normalize_food_item_lucide("not-a-real-icon") == "salad"


def test_parse_food_icon_assignments_filters_allowed_ids() -> None:
    raw = """
Apple\tapple
Water\tglass-water
Bad\tnot-real
SkipMe
```
Cherry\tcherry
```
"""
    assert parse_food_icon_assignments(raw) == {
        "Apple": "apple",
        "Water": "glass-water",
        "Cherry": "cherry",
    }
