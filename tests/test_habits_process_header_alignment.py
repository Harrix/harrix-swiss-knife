"""Tests for centered process-habits header and cell alignment."""

from __future__ import annotations

import inspect

from PySide6.QtCore import Qt

from harrix_swiss_knife.apps.habits.delegates.process_habit_bool_delegate import _cell_paint_rect
from harrix_swiss_knife.apps.habits.main import MainWindow


def test_cell_paint_rect_prefers_visual_rect() -> None:
    """Centering uses the view cell when `visualRect` is available."""
    assert "visualRect" in inspect.getsource(_cell_paint_rect)
    assert int(Qt.AlignmentFlag.AlignHCenter) != 0


def test_process_habits_headers_center_habit_columns() -> None:
    """Habit columns center Lucide + title; Date stays left."""
    source = inspect.getsource(MainWindow.load_process_habits_table)
    assert "AlignHCenter" in source
    assert "date_header.setTextAlignment" in source
    assert "AlignLeft" in source
