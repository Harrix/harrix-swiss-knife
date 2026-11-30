"""Tests for Add Food table cell/header alignment."""

from __future__ import annotations

from PySide6.QtCore import Qt

from harrix_swiss_knife.apps.food.food_table_dialog import (
    FoodTableDialog,
    _aligned_item,
    _cell_alignment_for_column,
)


def test_aligned_item_sets_text_alignment() -> None:
    """Items store the same alignment the delegate applies to editors."""
    weight = _aligned_item("320", FoodTableDialog._COL_WEIGHT)
    name = _aligned_item("Salad", FoodTableDialog._COL_NAME)
    assert weight.textAlignment() & int(Qt.AlignmentFlag.AlignRight)
    assert name.textAlignment() & int(Qt.AlignmentFlag.AlignLeft)


def test_food_table_numeric_columns_align_right() -> None:
    """Weight and Calories match WordWrapHeader numeric titles (right)."""
    assert _cell_alignment_for_column(FoodTableDialog._COL_WEIGHT) & Qt.AlignmentFlag.AlignRight
    assert _cell_alignment_for_column(FoodTableDialog._COL_CALORIES) & Qt.AlignmentFlag.AlignRight
    assert _cell_alignment_for_column(FoodTableDialog._COL_NAME) & Qt.AlignmentFlag.AlignLeft
    assert _cell_alignment_for_column(FoodTableDialog._COL_MODE) & Qt.AlignmentFlag.AlignLeft
    assert _cell_alignment_for_column(FoodTableDialog._COL_DRINK) & Qt.AlignmentFlag.AlignLeft
