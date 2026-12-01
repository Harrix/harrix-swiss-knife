"""Tests for the shared Change date SoftCalendar dialog."""

from __future__ import annotations

import inspect

from harrix_swiss_knife.apps.common.change_date_dialog import prompt_change_date
from harrix_swiss_knife.apps.finance.main import MainWindow as FinanceMainWindow
from harrix_swiss_knife.apps.fitness.main import MainWindow as FitnessMainWindow
from harrix_swiss_knife.apps.food.main import MainWindow as FoodMainWindow


def test_prompt_change_date_embeds_soft_calendar() -> None:
    """Dialog matches Finance: SoftCalendar + no popup calendar on the field."""
    source = inspect.getsource(prompt_change_date)
    assert "SoftCalendarWidget" in source
    assert "setCalendarPopup(False)" in source
    assert "Yesterday" not in source  # presets live on SoftCalendarWidget


def test_trackers_use_shared_change_date_dialog() -> None:
    """Food and Fitness Change date use the same helper as Finance."""
    for window, method_name in (
        (FinanceMainWindow, "_set_date_for_selected_transactions"),
        (FoodMainWindow, "_set_date_for_selected_food_log_records"),
        (FitnessMainWindow, "_set_date_for_selected_process_records"),
    ):
        source = inspect.getsource(getattr(window, method_name))
        assert "prompt_change_date" in source
        assert "attach_date_edit_quick_controls" not in source
