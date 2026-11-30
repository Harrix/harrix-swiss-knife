"""Tests for finance transaction helper planning functions."""

from __future__ import annotations

from datetime import date
from typing import Any, cast

from harrix_swiss_knife.apps.common.chart_theme import CHART_COMPARE_CURRENT_COLOR
from harrix_swiss_knife.apps.finance.transaction_helpers import (
    compute_balance_compare_last_years,
    compute_balance_series,
    compute_period_expense_share_stacks,
    compute_period_net_flow_series,
    iter_period_buckets,
    iter_period_end_dates,
    plan_revision_expense_consolidation_for_positive_diff,
)


class _FakeDbManager:
    def convert_from_minor_units(self, amount_minor: int, _currency_id: int) -> float:
        return amount_minor / 100

    def get_currency_by_code(self, code: str) -> tuple[int, str, str]:
        return (1, code, code)

    def get_default_currency_id(self) -> int:
        return 1

    def get_exchange_rate(self, _from_id: int, _to_id: int, _date: str | None = None) -> float:
        return 1.0


def test_compute_balance_compare_last_years_aligns_months() -> None:
    db = _FakeDbManager()
    transactions = [
        [1, 100_00, "income", "Salary", "RUB", "2023-01-10", "", 1, "", "₽"],
        [2, 20_00, "expense", "Food", "RUB", "2023-06-15", "", 0, "", "₽"],
        [3, 50_00, "income", "Salary", "RUB", "2024-03-01", "", 1, "", "₽"],
    ]
    yearly_data, labels, colors = compute_balance_compare_last_years(
        transactions,
        [],
        cast("Any", db),
        2,
        today=date(2024, 4, 15),
    )
    assert len(yearly_data) == 2
    assert len(labels) == 2
    assert colors[0] == CHART_COMPARE_CURRENT_COLOR
    assert "(Current)" in labels[0]
    # Current year through April: Jan..Apr → 4 points
    assert [point[0] for point in yearly_data[0]] == [1, 2, 3, 4]
    assert yearly_data[0][-1][1] == 130.0  # 100 - 20 + 50
    # Previous full year: 12 months, ending balance 80
    assert len(yearly_data[1]) == 12
    assert yearly_data[1][-1][1] == 80.0
    assert yearly_data[1][5][1] == 80.0  # June 2023 after expense


def test_compute_balance_series_single_currency() -> None:
    db = _FakeDbManager()
    transactions = [
        [1, 100_00, "income", "Salary", "RUB", "2024-01-01", "", 1, "", "₽"],
        [2, 40_00, "expense", "Food", "RUB", "2024-01-15", "", 0, "", "₽"],
    ]
    series = compute_balance_series(transactions, [], cast("Any", db), ["2024-01-31"])
    assert series == [("2024-01-31", 60.0)]


def test_compute_period_expense_share_stacks_folds_other() -> None:
    db = _FakeDbManager()
    transactions = [
        [1, 50_00, "expense", "Food", "RUB", "2024-01-10", "", 0, "", "₽"],
        [2, 30_00, "expense", "Cafe", "RUB", "2024-01-12", "", 0, "", "₽"],
        [3, 10_00, "expense", "Books", "RUB", "2024-01-20", "", 0, "", "₽"],
        [4, 5_00, "expense", "Pets", "RUB", "2024-01-22", "", 0, "", "₽"],
        [5, 100_00, "income", "Salary", "RUB", "2024-01-01", "", 1, "", "₽"],
    ]
    period_ends, names, matrix = compute_period_expense_share_stacks(
        transactions,
        cast("Any", db),
        "2024-01-01",
        "2024-01-31",
        "Months",
        expense_names={"Food", "Cafe", "Books", "Pets"},
        max_categories=3,
    )
    assert period_ends == ["2024-01-31"]
    assert names == ["Food", "Cafe", "Other"]
    assert matrix == [[50.0], [30.0], [15.0]]


def test_compute_period_net_flow_series_income_minus_expense() -> None:
    db = _FakeDbManager()
    transactions = [
        [1, 100_00, "income", "Salary", "RUB", "2024-01-01", "", 1, "", "₽"],
        [2, 40_00, "expense", "Food", "RUB", "2024-01-15", "", 0, "", "₽"],
        [3, 10_00, "expense", "Food", "RUB", "2024-02-05", "", 0, "", "₽"],
        [4, 25_00, "income", "Salary", "RUB", "2024-02-20", "", 1, "", "₽"],
    ]
    series = compute_period_net_flow_series(
        transactions,
        cast("Any", db),
        "2024-01-01",
        "2024-02-29",
        "Months",
        expense_names={"Food"},
        income_names={"Salary"},
    )
    assert series == [
        ("2024-01-31", 60.0),
        ("2024-02-29", 15.0),
    ]


def test_iter_period_buckets_months() -> None:
    assert iter_period_buckets("2024-01-15", "2024-02-10", "Months") == [
        ("2024-01-15", "2024-01-31"),
        ("2024-02-01", "2024-02-10"),
    ]


def test_iter_period_end_dates_months_caps_last_bucket() -> None:
    assert iter_period_end_dates("2024-01-15", "2024-03-10", "Months") == [
        "2024-01-31",
        "2024-02-29",
        "2024-03-10",
    ]


def test_plan_consolidation_exact_match_no_remainder() -> None:
    rows = [_revision_row(1, 60_00), _revision_row(2, 40_00)]
    plan = plan_revision_expense_consolidation_for_positive_diff(rows, 100_00)
    assert plan == ([1, 2], 0)


def test_plan_consolidation_insufficient_sum() -> None:
    rows = [_revision_row(1, 30_00), _revision_row(2, 20_00)]
    assert plan_revision_expense_consolidation_for_positive_diff(rows, 100_00) is None


def test_plan_consolidation_non_positive_diff() -> None:
    rows = [_revision_row(1, 50_00)]
    assert plan_revision_expense_consolidation_for_positive_diff(rows, 0) is None
    assert plan_revision_expense_consolidation_for_positive_diff(rows, -10) is None


def test_plan_consolidation_user_example() -> None:
    rows = [_revision_row(1, 50_00), _revision_row(2, 80_00), _revision_row(3, 60_00)]
    plan = plan_revision_expense_consolidation_for_positive_diff(rows, 100_00)
    assert plan == ([1, 2], 30_00)


def _revision_row(transaction_id: int, amount_minor: int) -> list:
    return [transaction_id, amount_minor, "", "Revision Expense", "RUB", "2026-01-01", "revision", 0, "", "₽"]
