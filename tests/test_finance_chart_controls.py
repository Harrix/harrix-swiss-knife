"""Tests for Finance chart control wiring."""

from __future__ import annotations

import inspect

from harrix_swiss_knife.apps.finance.main import MainWindow


def test_balance_compare_last_years_uses_spinbox_years() -> None:
    source = inspect.getsource(MainWindow._update_finance_chart)
    assert "radioButton_type_of_chart_balance_compare_last_years.isChecked()" in source
    assert "_draw_balance_compare_last_years_chart" in source
    draw_source = inspect.getsource(MainWindow._draw_balance_compare_last_years_chart)
    assert "compute_balance_compare_last_years" in draw_source


def test_chart_categories_list_enabled_only_for_category_charts() -> None:
    """Balance / salary charts disable the category list; category charts keep it on."""
    uses = inspect.getsource(MainWindow._chart_type_uses_categories)
    assert "radioButton_type_of_chart_category.isChecked()" in uses
    assert "radioButton_type_of_chart_compare_last.isChecked()" in uses
    assert "radioButton_expense_and_income.isChecked()" in uses
    assert "radioButton_type_of_chart_expense_share.isChecked()" in uses
    assert "radioButton_type_of_chart_income_minus_expense" not in uses
    assert "radioButton_type_of_chart_balance" not in uses
    assert "radioButton_type_of_chart_average_salary" not in uses
    sync = inspect.getsource(MainWindow._sync_chart_categories_enabled)
    assert "list_chart_categories.setEnabled(enabled)" in sync
    update = inspect.getsource(MainWindow._update_finance_chart)
    assert "self._sync_chart_categories_enabled()" in update


def test_compare_controls_rebuild_finance_chart() -> None:
    """Month count and same-month combo must trigger a chart rebuild via the toolbar."""
    source = inspect.getsource(MainWindow._install_chart_toolbar)
    assert "toolbar.connect_changed(self._update_finance_chart)" in source
    assert "toolbar.bind_host(self)" in source


def test_expense_share_chart_wired() -> None:
    """Expense share uses stacked period matrix and expense-only categories."""
    update = inspect.getsource(MainWindow._update_finance_chart)
    assert "radioButton_type_of_chart_expense_share.isChecked()" in update
    assert "compute_period_expense_share_stacks" in update
    assert "_draw_expense_share_chart" in update
    draw = inspect.getsource(MainWindow._draw_expense_share_chart)
    assert "label_mode_from_combo" in draw
    assert "ax.bar" in draw


def test_finance_toolbar_mode_sync_covers_compare_and_salary() -> None:
    source = inspect.getsource(MainWindow._sync_finance_chart_toolbar_mode)
    assert 'toolbar.set_mode("compare_last")' in source
    assert 'toolbar.set_mode("compare_same")' in source
    assert 'toolbar.set_mode("compare_years")' in source
    assert 'toolbar.set_mode("labels_only", show_count=False)' in source


def test_income_minus_expense_chart_wired() -> None:
    """Income — Expense chart reuses period net flow + Balance-style line draw."""
    update = inspect.getsource(MainWindow._update_finance_chart)
    assert "radioButton_type_of_chart_income_minus_expense.isChecked()" in update
    assert "compute_period_net_flow_series" in update
    assert 'title="Income - Expense"' in update
    assert "color_markers_by_sign=True" in update
    draw = inspect.getsource(MainWindow._draw_balance_chart)
    assert "show_zero_line" in draw
    assert "color_markers_by_sign" in draw
    assert "chart_danger_color" in draw
    assert "_plot_signed_net_line_segments" in draw


def test_year_start_prompt_only_when_switching_chart_type() -> None:
    """Changing compare count must not re-open the year-start dialog."""
    source = inspect.getsource(MainWindow._update_finance_chart)
    assert "if sender in year_start_radios and not self._prompt_compare_last_years_start()" in source
    assert "radioButton_type_of_chart_balance_compare_last_years" in source
