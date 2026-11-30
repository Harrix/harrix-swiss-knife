"""Tests for Finance default currency in Settings."""

from __future__ import annotations

import inspect

from harrix_swiss_knife.apps.finance.default_currency_settings import FinanceDefaultCurrencySettings
from harrix_swiss_knife.apps.finance.main import MainWindow


def test_finance_default_currency_settings_renders_on_general() -> None:
    """Extras only mount on the General category page."""
    source = inspect.getsource(FinanceDefaultCurrencySettings.render)
    assert 'if cat_name != "General":' in source
    assert "set_default_currency" in inspect.getsource(FinanceDefaultCurrencySettings._on_save)


def test_finance_settings_attach_default_currency() -> None:
    """Finance settings should attach the DB-backed default currency card."""
    source = inspect.getsource(MainWindow.on_settings)
    assert "attach_finance_default_currency_settings" in source
    assert "on_changed=self._mark_default_currency_changed" in source
