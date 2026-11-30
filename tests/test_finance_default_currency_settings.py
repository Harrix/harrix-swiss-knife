"""Tests for Finance default currency in Settings."""

from __future__ import annotations

import inspect

from harrix_swiss_knife.apps.finance.default_currency_settings import FinanceDefaultCurrencySettings
from harrix_swiss_knife.apps.finance.main import MainWindow


def test_default_currency_change_refreshes_summaries_and_table() -> None:
    """Changing default currency must reload summaries and the transactions table."""
    source = inspect.getsource(MainWindow._mark_default_currency_changed)
    assert "update_summary_labels" in source
    assert "_load_transactions_table" in source
    assert "_update_accounts_balance_display" in source
    summary = inspect.getsource(MainWindow.update_summary_labels)
    assert "get_income_vs_expenses_in_currency" in summary


def test_finance_default_currency_settings_renders_on_general() -> None:
    """Extras only mount on the General category page; Save sets `changed` for post-exec refresh."""
    source = inspect.getsource(FinanceDefaultCurrencySettings.render)
    assert 'if cat_name != "General":' in source
    save_source = inspect.getsource(FinanceDefaultCurrencySettings._on_save)
    assert "set_default_currency" in save_source
    assert "self.changed = True" in save_source
    assert "_on_changed" not in save_source


def test_finance_settings_attach_default_currency() -> None:
    """Finance settings should attach the DB-backed default currency card."""
    source = inspect.getsource(MainWindow.on_settings)
    assert "attach_finance_default_currency_settings" in source
    assert "currency_extras.changed" in source
    assert "_mark_default_currency_changed" in source
