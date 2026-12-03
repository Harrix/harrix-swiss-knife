"""Tests for Food/Finance floating screenshot FAB overlap stacking."""

from __future__ import annotations

from unittest.mock import MagicMock, patch

import pytest
from PySide6.QtWidgets import QApplication, QPushButton

from harrix_swiss_knife.apps.finance.ai_screenshot_fab import FinanceAiScreenshotFab
from harrix_swiss_knife.apps.food.ai_screenshot_fab import FoodAiScreenshotFab


@pytest.fixture
def qapp() -> QApplication:
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    if not isinstance(app, QApplication):
        msg = "QApplication.instance() returned a non-QApplication object."
        raise TypeError(msg)
    return app


def test_ai_screenshot_fabs_label_and_stack_when_both_visible(qapp: QApplication) -> None:
    """When Food and Finance FABs are both shown, captions appear and Y differs."""
    assert qapp is not None
    finance = FinanceAiScreenshotFab(MagicMock())
    food = FoodAiScreenshotFab(MagicMock())
    try:
        with (
            patch(
                "harrix_swiss_knife.apps.finance.ai_screenshot_fab_settings.load_fab_enabled",
                return_value=True,
            ),
            patch(
                "harrix_swiss_knife.apps.food.ai_screenshot_fab_settings.load_fab_enabled",
                return_value=True,
            ),
        ):
            finance.show_for_finance()
            food.show_for_food()
        assert finance.isVisible()
        assert food.isVisible()
        finance_button = finance.findChild(QPushButton, "finance_ai_screenshot_fab_button")
        food_button = food.findChild(QPushButton, "food_ai_screenshot_fab_button")
        assert finance_button is not None
        assert food_button is not None
        assert finance_button.text() == "Finance"
        assert food_button.text() == "Food"
        assert finance.width() > 48
        assert food.width() > 48
        assert abs(finance.y() - food.y()) >= 48
        food.hide_for_food()
        assert finance_button.text() == ""
        assert finance.width() == 48
    finally:
        food.hide_for_food()
        finance.hide_for_finance()
        food.close()
        finance.close()
        food.deleteLater()
        finance.deleteLater()
