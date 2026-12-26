//! Charts tab: chart types, the toolbar, and the category list.

use std::collections::HashSet;
use std::rc::Rc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenu};
use gpui_kit::component::radio::Radio;
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectState};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::{Disableable as _, Icon, IndexPath, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::format::{format_amount_with_currency, with_currency};
use super::icons::{category_color, lucide_icon};
use super::plot::{
    axis_scale, bar_plot, heat_page, sparse_indexes, trimmed, BarLabels, BarLine, BarPlot,
    BarSeries, HeatPlot, LabelMode, LabelPoints, LinePlot, PlotBounds, PlotLine, PlotPoint,
};
use super::series::{period_ends, CompareLine, Ledger, Period, YearStart, SERIES_COLORS};
use super::{
    category_icon_name, forms, hexa, px_f32, DateTarget, FinanceView, Page, Palette, MONTHS_FULL,
};
use super::{spin_field, Spin};
use crate::identity_menu::{div, h_flex, v_flex};
use crate::soft_calendar::{weekday_mon0, CivilDate};

/// Height of the window parts around the heatmap page.
const HEAT_CHROME_H: f32 = 150.;
const EXPENSE_COLOR: u32 = 0xCC_58_4C;
const INCOME_COLOR: u32 = 0x4C_AF_50;
const MAIN_COLOR: u32 = 0x3A_78_BC;
const LAST_365: &str = "Last 365 days";
const ALL_YEARS: &str = "All years";
const LABEL_MODES: [(LabelMode, &str); 3] = [
    (LabelMode::Auto, "Auto"),
    (LabelMode::All, "All"),
    (LabelMode::Off, "Off"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartKind {
    Balance,
    BalanceYears,
    ExpenseIncome,
    IncomeMinusExpense,
    ExpenseShare,
    ExpenseIncomeYears,
    Category,
    CompareLast,
    CompareSame,
    CompareYears,
    AverageSalary,
    Heatmap,
}

impl ChartKind {
    pub const ALL: [Self; 12] = [
        Self::Balance,
        Self::BalanceYears,
        Self::ExpenseIncome,
        Self::IncomeMinusExpense,
        Self::ExpenseShare,
        Self::ExpenseIncomeYears,
        Self::Category,
        Self::CompareLast,
        Self::CompareSame,
        Self::CompareYears,
        Self::AverageSalary,
        Self::Heatmap,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Balance => "Balance",
            Self::BalanceYears => "Balance (compare last years)",
            Self::ExpenseIncome => "Expense and Income",
            Self::IncomeMinusExpense => "Income - Expense",
            Self::ExpenseIncomeYears => "Expense and Income (compare last years)",
            Self::ExpenseShare => "Expense share",
            Self::Category => "Category",
            Self::CompareLast => "Compare last months",
            Self::CompareSame => "Compare same months",
            Self::CompareYears => "Compare last years",
            Self::AverageSalary => "Average Salary by Year",
            Self::Heatmap => "Heatmap",
        }
    }

    fn uses_range(self) -> bool {
        matches!(
            self,
            Self::Balance
                | Self::ExpenseIncome
                | Self::IncomeMinusExpense
                | Self::ExpenseShare
                | Self::Category
        )
    }

    fn uses_year_start(self) -> bool {
        matches!(
            self,
            Self::BalanceYears
                | Self::ExpenseIncomeYears
                | Self::CompareYears
                | Self::AverageSalary
        )
    }

    fn uses_categories(self) -> bool {
        !matches!(
            self,
            Self::Balance
                | Self::BalanceYears
                | Self::IncomeMinusExpense
                | Self::AverageSalary
                | Self::Heatmap
        )
    }

    /// Label of the count field, when the chart compares several periods.
    fn count_label(self) -> Option<&'static str> {
        match self {
            Self::CompareLast => Some("Number of months:"),
            Self::CompareSame | Self::CompareYears => Some("Number of years:"),
            Self::BalanceYears | Self::ExpenseIncomeYears => Some("Number of years:"),
            _ => None,
        }
    }
}

pub(super) enum ChartView {
    Message(String),
    Lines(Vec<LinePlot>),
    Bars(BarPlot),
    Heat(HeatPlot),
}

pub(super) struct ChartState {
    pub kind: ChartKind,
    view: ChartView,
    labels: LabelMode,
    year_start: YearStart,
    show_average: bool,
    show_annual: bool,
    same_month: Entity<SelectState<SearchableVec<String>>>,
    heat_period: Entity<SelectState<SearchableVec<String>>>,
    heat_scroll: ScrollHandle,
    pub bounds: PlotBounds,
}

impl ChartState {
    pub fn new(window: &mut Window, cx: &mut Context<FinanceView>) -> Self {
        let month = CivilDate::today().month as usize - 1;
        let months = MONTHS_FULL.map(str::to_string).to_vec();
        let same_month = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(months),
                Some(IndexPath::new(month)),
                window,
                cx,
            )
        });
        let heat_period = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(heat_periods(&[])),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        for select in [&same_month, &heat_period] {
            FinanceView::on_select(select, window, cx, |this, _, cx| this.reload_chart(cx));
        }
        Self {
            kind: ChartKind::Balance,
            view: ChartView::Message(String::new()),
            labels: LabelMode::Auto,
            year_start: YearStart::default(),
            show_average: true,
            show_annual: true,
            same_month,
            heat_period,
            heat_scroll: ScrollHandle::new(),
            bounds: Default::default(),
        }
    }
}

fn heat_periods(years: &[i32]) -> Vec<String> {
    let mut out = vec![LAST_365.to_string(), ALL_YEARS.to_string()];
    out.extend(years.iter().map(i32::to_string));
    out
}

/// `2026-11-30` as the chosen period: a day, a month, or a year.
fn period_text(date: &str, period: Period) -> &str {
    let len = match period {
        Period::Days => 10,
        Period::Months => 7,
        Period::Years => 4,
    };
    date.get(..len).unwrap_or(date)
}

fn day_x(date: &str) -> f64 {
    CivilDate::parse(date).map_or(0., |date| f64::from(date.day_number()))
}

fn date_ticks(ends: &[String], period: Period) -> Vec<(f64, String)> {
    sparse_indexes(ends.len())
        .into_iter()
        .map(|index| {
            let end = &ends[index];
            (day_x(end), period_text(end, period).to_string())
        })
        .collect()
}

fn stats(name: &str, values: impl Iterator<Item = f64>, symbol: &str) -> Option<String> {
    let values: Vec<f64> = values.collect();
    if values.is_empty() {
        return None;
    }
    let money = |value: f64| with_currency(&trimmed(value), symbol);
    let min = values.iter().copied().fold(f64::MAX, f64::min);
    let max = values.iter().copied().fold(f64::MIN, f64::max);
    let average = values.iter().sum::<f64>() / values.len() as f64;
    let prefix = if name.is_empty() {
        String::new()
    } else {
        format!("{name} — ")
    };
    Some(format!(
        "{prefix}Min: {} | Max: {} | Avg: {}",
        money(min),
        money(max),
        money(average)
    ))
}

fn largest(lines: &[PlotLine]) -> f64 {
    lines
        .iter()
        .flat_map(|line| &line.points)
        .map(|point| point.y.abs())
        .fold(0., f64::max)
}

fn date_line(
    label: &str,
    color: u32,
    rows: &[(String, f64)],
    period: Period,
    symbol: &str,
) -> PlotLine {
    PlotLine {
        label: label.into(),
        color,
        width: 2.,
        dashed: false,
        negative: None,
        labels: LabelPoints::Extrema,
        points: rows
            .iter()
            .map(|(date, value)| {
                let money = with_currency(&trimmed(*value), symbol);
                let when = period_text(date, period);
                PlotPoint {
                    x: day_x(date),
                    y: *value,
                    text: format!("{when}: {money}"),
                    tip: format!("{label}\n{when}: {money}"),
                }
            })
            .collect(),
    }
}

/// Lines of a compare chart; `x_name` names a period number for the hover.
fn compare_lines(
    rows: Vec<CompareLine>,
    symbol: &str,
    cumulative: bool,
    x_name: impl Fn(i32) -> String,
) -> Vec<PlotLine> {
    rows.into_iter()
        .map(|row| PlotLine {
            color: row.color,
            width: if row.current { 3. } else { 2. },
            dashed: cumulative && !row.current,
            negative: None,
            labels: if cumulative {
                LabelPoints::Last
            } else {
                LabelPoints::Extrema
            },
            points: row
                .points
                .iter()
                .map(|(x, y)| {
                    let money = trimmed(*y);
                    let tip = format!(
                        "{}\n{}: {}",
                        row.label,
                        x_name(*x),
                        with_currency(&money, symbol)
                    );
                    PlotPoint {
                        x: f64::from(*x),
                        y: *y,
                        text: if cumulative {
                            format!("{}: {money}", row.label.trim_end_matches(" (Current)"))
                        } else {
                            with_currency(&money, symbol)
                        },
                        tip,
                    }
                })
                .collect(),
            label: row.label,
        })
        .collect()
}

fn number_ticks(lines: &[PlotLine], name: impl Fn(i32) -> String) -> Vec<(f64, String)> {
    let max = lines
        .iter()
        .flat_map(|line| &line.points)
        .map(|point| point.x)
        .fold(1., f64::max) as usize;
    sparse_indexes(max)
        .into_iter()
        .map(|index| ((index + 1) as f64, name(index as i32 + 1)))
        .collect()
}

/// Up to four ranges of unique values with about the same number of values in each.
fn intensity_ranges(values: impl Iterator<Item = i64>) -> Vec<(i64, i64)> {
    let mut unique: Vec<i64> = values.filter(|value| *value > 0).collect();
    unique.sort_unstable();
    unique.dedup();
    let (count, bins) = (unique.len(), unique.len().min(4));
    let edge = |index: usize| ((index * count) as f64 / bins as f64).round_ties_even() as usize;
    (0..bins)
        .filter_map(|index| {
            let (start, end) = (edge(index), edge(index + 1));
            (start < end).then(|| (unique[start], unique[end - 1]))
        })
        .collect()
}

fn heat_plot(ledger: &Ledger, selection: &str, symbol: &str, today: CivilDate) -> Option<HeatPlot> {
    let cents: std::collections::HashMap<String, i64> = ledger
        .daily_expenses()
        .into_iter()
        .map(|(day, value)| (day, (value * 100.).round() as i64))
        .filter(|(_, value)| *value > 0)
        .collect();
    if cents.is_empty() {
        return None;
    }
    let full_year = |year: i32| (CivilDate::new(year, 1, 1), CivilDate::new(year, 12, 31));
    let ranges: Vec<_> = match selection {
        ALL_YEARS => {
            let years: std::collections::BTreeSet<i32> = cents
                .keys()
                .filter_map(|day| day.get(..4)?.parse().ok())
                .filter(|year| *year <= today.year)
                .collect();
            years.into_iter().rev().map(full_year).collect()
        }
        _ => match selection.parse() {
            Ok(year) => vec![full_year(year)],
            Err(_) => vec![(today.add_days(-364), today)],
        },
    };
    let start = ranges.last()?.0;
    let end = ranges.first()?.1;
    let last = if end.day_number() > today.day_number() {
        today
    } else {
        end
    };
    let on = |day: i32| {
        cents
            .get(&CivilDate::from_day_number(day).format())
            .copied()
            .unwrap_or(0)
    };
    let days = start.day_number()..=last.day_number();
    let (mut total, mut active, mut run, mut best) = (0, 0, 0, 0);
    for day in days.clone() {
        let value = on(day);
        total += value;
        run = if value > 0 { run + 1 } else { 0 };
        active += i64::from(value > 0);
        best = best.max(run);
    }
    // A day without expenses yet does not break the streak.
    let skip = i32::from(on(last.day_number()) == 0);
    let current = (skip..)
        .take_while(|back| on(last.day_number() - back) > 0)
        .count();
    let money = |cents: i64| format_amount_with_currency(cents as f64 / 100., symbol);
    let metrics = vec![
        ("Total", money(total)),
        ("Active days", active.to_string()),
        ("Current streak", current.to_string()),
        ("Longest streak", best.to_string()),
    ];
    let bins = intensity_ranges(days.clone().map(on));
    let weekly = (selection != ALL_YEARS)
        .then(|| weekly_plot(*days.start(), *days.end(), on, symbol))
        .flatten();
    Some(HeatPlot {
        ranges,
        cents,
        bins,
        symbol: symbol.into(),
        metrics,
        weekly,
    })
}

/// Weekly expenses with the average of the last seven days that have any.
fn weekly_plot(start: i32, end: i32, on: impl Fn(i32) -> i64, symbol: &str) -> Option<BarPlot> {
    let (mut names, mut tips) = (Vec::new(), Vec::new());
    let (mut totals, mut averages) = (Vec::new(), Vec::new());
    let mut first = start;
    while first <= end {
        let weekday = (weekday_mon0(CivilDate::from_day_number(first)) as i32 + 1) % 7;
        let last = (first + 6 - weekday).min(end);
        let days: Vec<i64> = (first..=last).map(&on).filter(|value| *value > 0).collect();
        if !days.is_empty() {
            let recent: Vec<i64> = ((last - 6).max(start)..=last)
                .map(&on)
                .filter(|value| *value > 0)
                .collect();
            let total = days.iter().sum::<i64>() as f64 / 100.;
            let from = CivilDate::from_day_number(first).format();
            let to = CivilDate::from_day_number(last).format();
            tips.push(format!(
                "{from} - {to}\nTotal: {}\nDays with expenses: {}",
                format_amount_with_currency(total, symbol),
                days.len()
            ));
            names.push(from);
            totals.push(total);
            averages.push(recent.iter().sum::<i64>() as f64 / 100. / recent.len().max(1) as f64);
        }
        first = last + 1;
    }
    (!totals.is_empty()).then(|| BarPlot {
        title: "Expenses over time".into(),
        x_title: String::new(),
        y_title: String::new(),
        divisor: 1.,
        names,
        tips,
        series: vec![BarSeries {
            label: "Weekly total".into(),
            color: MAIN_COLOR,
            values: totals,
        }],
        stacked: false,
        labels: BarLabels::None,
        symbol: symbol.into(),
        line: Some(BarLine {
            label: "7-day average".into(),
            color: 0xF8_B3_43,
            values: averages,
        }),
        caption: Vec::new(),
    })
}

/// What a chart is built from.
struct Inputs<'a> {
    ledger: &'a Ledger,
    from: String,
    to: String,
    period: Period,
    count: usize,
    month: u32,
    expense: HashSet<String>,
    income: HashSet<String>,
    today: CivilDate,
    start: YearStart,
    symbol: &'a str,
}

impl Inputs<'_> {
    /// `Last N years comparison` or `Last N years from 01.09`.
    fn years_text(&self, word: &str) -> String {
        if self.start.is_calendar() {
            format!("Last {} years{word}", self.count)
        } else {
            format!(
                "Last {} years from {:02}.{:02}",
                self.count, self.start.day, self.start.month
            )
        }
    }

    fn range_plot(
        &self,
        title: &str,
        noun: &str,
        lines: Vec<PlotLine>,
        ends: &[String],
    ) -> LinePlot {
        let (divisor, y_title) = axis_scale(largest(&lines), noun, self.symbol);
        let many = lines.len() > 1;
        LinePlot {
            title: title.into(),
            x_title: "Period".into(),
            y_title,
            divisor,
            x_ticks: date_ticks(ends, self.period),
            zero_line: false,
            level: None,
            legend: many,
            caption: lines
                .iter()
                .filter_map(|line| {
                    let name = if many { line.label.as_str() } else { "" };
                    stats(name, line.points.iter().map(|point| point.y), self.symbol)
                })
                .collect(),
            lines,
        }
    }

    fn balance(&self) -> ChartView {
        let ends = period_ends(&self.from, &self.to, self.period);
        let rows = self.ledger.balance_series(&ends);
        let line = date_line("Balance", MAIN_COLOR, &rows, self.period, self.symbol);
        ChartView::Lines(vec![self.range_plot(
            "Balance",
            "Balance",
            vec![line],
            &ends,
        )])
    }

    fn net(&self) -> ChartView {
        let rows = self.ledger.net_flow(&self.from, &self.to, self.period);
        let ends: Vec<String> = rows.iter().map(|(end, _)| end.clone()).collect();
        let mut line = date_line(
            "Income - Expense",
            MAIN_COLOR,
            &rows,
            self.period,
            self.symbol,
        );
        line.negative = Some(EXPENSE_COLOR);
        let mut plot = self.range_plot("Income - Expense", "Net", vec![line], &ends);
        plot.zero_line = true;
        ChartView::Lines(vec![plot])
    }

    /// The selected categories of each type, expenses first.
    fn sides(&self) -> Vec<(&'static str, u32, &HashSet<String>, bool)> {
        [
            ("Expense", EXPENSE_COLOR, &self.expense, false),
            ("Income", INCOME_COLOR, &self.income, true),
        ]
        .into_iter()
        .filter(|(_, _, names, _)| !names.is_empty())
        .collect()
    }

    fn expense_income(&self) -> ChartView {
        let ends = period_ends(&self.from, &self.to, self.period);
        let lines = self
            .sides()
            .into_iter()
            .map(|(label, color, names, income)| {
                let rows = self
                    .ledger
                    .flow(&self.from, &self.to, self.period, names, Some(income));
                date_line(label, color, &rows, self.period, self.symbol)
            })
            .collect();
        let mut plot = self.range_plot("Expense and Income", "Amount", lines, &ends);
        plot.legend = true;
        ChartView::Lines(vec![plot])
    }

    fn categories(&self) -> ChartView {
        let ends = period_ends(&self.from, &self.to, self.period);
        let mut names: Vec<&String> = self.expense.iter().chain(&self.income).collect();
        names.sort();
        let lines: Vec<PlotLine> = names
            .into_iter()
            .enumerate()
            .map(|(index, name)| {
                let only = HashSet::from([name.clone()]);
                let rows = self
                    .ledger
                    .flow(&self.from, &self.to, self.period, &only, None);
                let color = SERIES_COLORS[index % SERIES_COLORS.len()];
                let mut line = date_line(name, color, &rows, self.period, self.symbol);
                line.labels = LabelPoints::Last;
                if let Some(last) = line.points.last_mut() {
                    let year = match self.period {
                        Period::Years => format!(" ({})", period_text(&self.to, Period::Years)),
                        _ => String::new(),
                    };
                    last.text = format!(
                        "{name}: {}{year}",
                        with_currency(&trimmed(last.y), self.symbol)
                    );
                }
                line
            })
            .filter(|line| line.points.iter().any(|point| point.y != 0.))
            .collect();
        if lines.is_empty() {
            return no_data();
        }
        let mut plot = self.range_plot("Category", "Amount", lines, &ends);
        if plot.lines.len() > 1 {
            plot.caption.clear();
        }
        ChartView::Lines(vec![plot])
    }

    /// Name of a period number of a comparison year.
    fn index_names(&self, period: Period) -> impl Fn(i32) -> String + Clone {
        let months = match period {
            Period::Months => Ledger::month_names_by_index(self.start, self.today),
            _ => Vec::new(),
        };
        move |x: i32| {
            months
                .get(x as usize - 1)
                .cloned()
                .unwrap_or_else(|| x.to_string())
        }
    }

    fn balance_years(&self) -> ChartView {
        let name = self.index_names(Period::Months);
        let rows = self
            .ledger
            .balance_by_years(self.count, self.start, self.today);
        let lines = compare_lines(rows, self.symbol, false, name.clone());
        ChartView::Lines(vec![LinePlot {
            title: format!("Balance ({})", self.years_text(" comparison")),
            x_title: "Month".into(),
            y_title: format!("Balance ({})", self.symbol),
            divisor: 1.,
            x_ticks: number_ticks(&lines, name),
            zero_line: false,
            level: None,
            legend: true,
            lines,
            caption: Vec::new(),
        }])
    }

    fn expense_income_years(&self) -> ChartView {
        let name = self.index_names(self.period);
        let mut plots = Vec::new();
        for (label, _, names, income) in self.sides() {
            let mut rows = self.ledger.flow_by_years(
                self.count,
                self.start,
                names,
                income,
                self.period,
                self.today,
            );
            for row in &mut rows {
                row.label = format!("{label} {}", row.label);
            }
            let lines = compare_lines(rows, self.symbol, false, name.clone());
            let x_title = match self.period {
                Period::Days => "Day",
                Period::Months => "Month",
                Period::Years => "Year",
            };
            plots.push(LinePlot {
                title: format!("{label} ({})", self.years_text(" comparison")),
                x_title: x_title.into(),
                y_title: format!("Amount ({})", self.symbol),
                divisor: 1.,
                x_ticks: number_ticks(&lines, name.clone()),
                zero_line: false,
                level: None,
                legend: true,
                lines,
                caption: Vec::new(),
            });
        }
        ChartView::Lines(plots)
    }

    fn compare(&self, kind: ChartKind) -> ChartView {
        let mut plots = Vec::new();
        for (label, _, names, income) in self.sides() {
            let (count, today) = (self.count, self.today);
            let (rows, what, x_title) = match kind {
                ChartKind::CompareLast => (
                    self.ledger.compare_last_months(count, names, income, today),
                    format!("Last {count} months comparison"),
                    "Day of Month",
                ),
                ChartKind::CompareSame => (
                    self.ledger
                        .compare_same_months(count, self.month, names, income, today),
                    format!("{} comparison", MONTHS_FULL[self.month as usize - 1]),
                    "Day of Month",
                ),
                _ => (
                    self.ledger
                        .compare_last_years(count, self.start, names, income, today),
                    self.years_text(" comparison"),
                    "Day of Year",
                ),
            };
            let lines = compare_lines(rows, self.symbol, true, |x| format!("Day {x}"));
            if lines.iter().all(|line| line.points.is_empty()) {
                continue;
            }
            plots.push(LinePlot {
                title: format!("{label} ({what})"),
                x_title: x_title.into(),
                y_title: format!("Cumulative Amount ({})", self.symbol),
                divisor: 1.,
                x_ticks: number_ticks(&lines, |x| x.to_string()),
                zero_line: false,
                level: None,
                legend: true,
                lines,
                caption: Vec::new(),
            });
        }
        if plots.is_empty() {
            return no_data();
        }
        ChartView::Lines(plots)
    }

    fn share(&self) -> ChartView {
        let (ends, rows) =
            self.ledger
                .expense_share(&self.from, &self.to, self.period, &self.expense);
        if rows.is_empty() {
            return no_data();
        }
        let totals: Vec<f64> = (0..ends.len())
            .map(|slot| rows.iter().map(|(_, values)| values[slot]).sum())
            .collect();
        let money = |value: f64| with_currency(&trimmed(value), self.symbol);
        let names: Vec<String> = ends
            .iter()
            .map(|end| period_text(end, self.period).to_string())
            .collect();
        let tips = names
            .iter()
            .enumerate()
            .map(|(slot, name)| {
                let mut tip = format!("{name}: {}", money(totals[slot]));
                for (category, values) in rows.iter().filter(|(_, values)| values[slot] > 0.) {
                    let percent = 100. * values[slot] / totals[slot];
                    tip.push_str(&format!(
                        "\n{category}: {} ({percent:.1}%)",
                        money(values[slot])
                    ));
                }
                tip
            })
            .collect();
        let max = totals.iter().copied().fold(0., f64::max);
        let (divisor, y_title) = axis_scale(max, "Expense", self.symbol);
        ChartView::Bars(BarPlot {
            title: "Expense share by category".into(),
            x_title: "Period".into(),
            y_title,
            divisor,
            names,
            tips,
            series: rows
                .into_iter()
                .zip(SERIES_COLORS.iter().cycle())
                .map(|((label, values), color)| BarSeries {
                    label,
                    color: *color,
                    values,
                })
                .collect(),
            stacked: true,
            labels: BarLabels::Shares,
            symbol: self.symbol.into(),
            line: None,
            caption: stats("", totals.into_iter(), self.symbol)
                .into_iter()
                .collect(),
        })
    }

    fn salary(&self, average: bool, annual: bool) -> ChartView {
        if !average && !annual {
            return ChartView::Message(
                "Enable Average Monthly Income and/or Annual Income below".into(),
            );
        }
        let rows = self.ledger.average_salary(self.start, self.today);
        if rows.is_empty() {
            return no_data();
        }
        let money = |value: f64| with_currency(&trimmed(value), self.symbol);
        let mut series = Vec::new();
        if average {
            series.push(BarSeries {
                label: "Average Monthly Income".into(),
                color: MAIN_COLOR,
                values: rows.iter().map(|row| row.1).collect(),
            });
        }
        if annual {
            series.push(BarSeries {
                label: "Annual Income".into(),
                color: INCOME_COLOR,
                values: rows.iter().map(|row| row.2).collect(),
            });
        }
        let max = series
            .iter()
            .flat_map(|row| &row.values)
            .copied()
            .fold(0., f64::max);
        let (divisor, y_title) = axis_scale(max, "Income", self.symbol);
        ChartView::Bars(BarPlot {
            title: if self.start.is_calendar() {
                "Average Salary by Year".into()
            } else {
                format!(
                    "Average Salary by Year (from {:02}.{:02})",
                    self.start.day, self.start.month
                )
            },
            x_title: "Year".into(),
            y_title,
            divisor,
            tips: rows
                .iter()
                .map(|(label, average, annual)| {
                    format!(
                        "{label}\nAverage Monthly Income: {}\nAnnual Income: {}",
                        money(*average),
                        money(*annual)
                    )
                })
                .collect(),
            names: rows.into_iter().map(|row| row.0).collect(),
            series,
            stacked: false,
            labels: BarLabels::Values,
            symbol: self.symbol.into(),
            line: None,
            caption: Vec::new(),
        })
    }
}

fn no_data() -> ChartView {
    ChartView::Message("No data for the selected period".into())
}

impl FinanceView {
    /// Transactions, exchanges, and rates for the charts; read again after a change.
    pub(super) fn ledger(&mut self) -> Option<Rc<Ledger>> {
        if self.ledger.is_none() {
            match self.db.as_ref()?.ledger(self.default_id) {
                Ok(ledger) => self.ledger = Some(Rc::new(ledger)),
                Err(err) => self.status = format!("Could not read the journal: {err:#}"),
            }
        }
        self.ledger.clone()
    }

    /// Years for the heatmap period list, the newest first.
    pub(super) fn reload_heat_periods(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let years = self
            .db
            .as_ref()
            .and_then(|db| db.expense_years().ok())
            .unwrap_or_default();
        let current = Self::selected_text(&self.charts.heat_period, cx);
        let items = heat_periods(&years);
        let index = items.iter().position(|item| *item == current).unwrap_or(0);
        self.charts.heat_period.update(cx, |state, cx| {
            state.set_items(SearchableVec::new(items), window, cx);
            state.set_selected_index(Some(IndexPath::new(index)), window, cx);
        });
    }

    /// Build the chart again. Off the Charts tab there is nothing to show yet.
    pub(super) fn reload_chart(&mut self, cx: &mut Context<Self>) {
        if self.page != Page::Charts {
            return;
        }
        let kind = self.charts.kind;
        let selected = |list: &[super::db::Category]| -> HashSet<String> {
            list.iter()
                .map(|category| category.name.clone())
                .filter(|name| self.chart_categories.contains(name))
                .collect()
        };
        let expense = selected(&self.expense_categories);
        let income = selected(&self.income_categories);
        self.plot_hover = None;
        cx.notify();
        if kind == ChartKind::ExpenseShare && expense.is_empty() {
            self.charts.view =
                ChartView::Message("Please select at least one expense category".into());
            return;
        }
        if kind.uses_categories() && expense.is_empty() && income.is_empty() {
            self.charts.view = ChartView::Message("Please select at least one category".into());
            return;
        }
        let Some(ledger) = self.ledger() else {
            self.charts.view = no_data();
            return;
        };
        let count = self.compare_input.read(cx).value().trim().parse::<usize>();
        let month = self.charts.same_month.read(cx).selected_index(cx);
        let inputs = Inputs {
            ledger: &ledger,
            from: self.chart_from.read(cx).value().trim().to_string(),
            to: self.chart_to.read(cx).value().trim().to_string(),
            period: Period::from_text(&Self::selected_text(&self.chart_period_select, cx)),
            count: count.unwrap_or(1).clamp(1, 100),
            month: month.map_or(1, |index| index.row as u32 + 1),
            expense,
            income,
            today: CivilDate::today(),
            start: self.charts.year_start,
            symbol: &self.default_symbol,
        };
        let bad_range = CivilDate::parse(&inputs.from)
            .zip(CivilDate::parse(&inputs.to))
            .is_none_or(|(from, to)| from.day_number() > to.day_number());
        self.charts.view = match kind {
            _ if kind.uses_range() && bad_range => no_data(),
            ChartKind::Balance => inputs.balance(),
            ChartKind::BalanceYears => inputs.balance_years(),
            ChartKind::ExpenseIncome => inputs.expense_income(),
            ChartKind::IncomeMinusExpense => inputs.net(),
            ChartKind::ExpenseIncomeYears => inputs.expense_income_years(),
            ChartKind::ExpenseShare => inputs.share(),
            ChartKind::Category => inputs.categories(),
            ChartKind::CompareLast | ChartKind::CompareSame | ChartKind::CompareYears => {
                inputs.compare(kind)
            }
            ChartKind::AverageSalary => {
                inputs.salary(self.charts.show_average, self.charts.show_annual)
            }
            ChartKind::Heatmap => {
                let period = Self::selected_text(&self.charts.heat_period, cx);
                match heat_plot(&ledger, &period, &self.default_symbol, inputs.today) {
                    Some(plot) => ChartView::Heat(plot),
                    None => ChartView::Message("No expenses to show.".into()),
                }
            }
        };
    }

    fn choose_chart(&mut self, kind: ChartKind, cx: &mut Context<Self>) {
        if !kind.uses_year_start() {
            self.charts.kind = kind;
            self.reload_chart(cx);
            return;
        }
        let view = cx.entity();
        forms::ask_year_start(cx, self.dark, self.charts.year_start, move |cx, start| {
            view.update(cx, |this, cx| {
                this.charts.year_start = start;
                this.charts.kind = kind;
                this.reload_chart(cx);
            });
        });
    }

    fn set_chart_range(&mut self, from: String, window: &mut Window, cx: &mut Context<Self>) {
        let today = CivilDate::today().format();
        for (input, value) in [(&self.chart_from, from), (&self.chart_to, today)] {
            input.update(cx, |state, cx| state.set_value(value, window, cx));
        }
        self.reload_chart(cx);
    }

    fn step_heat_period(&mut self, step: isize, window: &mut Window, cx: &mut Context<Self>) {
        let years = self
            .db
            .as_ref()
            .and_then(|db| db.expense_years().ok())
            .map_or(0, |years| years.len());
        let current = self
            .charts
            .heat_period
            .read(cx)
            .selected_index(cx)
            .map_or(0, |index| index.row);
        // The two first items are not years; from them the arrows go to the newest year.
        let next = if current < 2 {
            2
        } else {
            (current as isize + step).max(2) as usize
        };
        if next >= years + 2 {
            return;
        }
        self.charts.heat_period.update(cx, |state, cx| {
            state.set_selected_index(Some(IndexPath::new(next)), window, cx);
        });
        self.reload_chart(cx);
    }

    fn pick_chart_categories(
        &mut self,
        expense: Option<bool>,
        income: Option<bool>,
        cx: &mut Context<Self>,
    ) {
        for (list, wanted) in [
            (&self.expense_categories, expense),
            (&self.income_categories, income),
        ] {
            for category in list {
                match wanted {
                    Some(true) => {
                        self.chart_categories.insert(category.name.clone());
                    }
                    Some(false) => {
                        self.chart_categories.remove(&category.name);
                    }
                    None => {}
                }
            }
        }
        self.reload_chart(cx);
    }

    pub(super) fn render_charts(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        h_flex()
            .id("fin-charts-panes")
            .size_full()
            .p_2()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.end_split(window, cx)),
            )
            .child(self.render_chart_side(p, cx))
            .child(crate::splitter::handle(
                "fin-charts-h0",
                p.accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        4,
                        0,
                        this.charts_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap_2()
                    .child(self.render_chart_toolbar(window, p, cx))
                    .child(self.render_chart_body(window, p, cx))
                    .when(self.charts.kind == ChartKind::AverageSalary, |el| {
                        el.child(self.render_salary_switches(cx))
                    }),
            )
    }

    fn render_chart_body(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mode = self.charts.labels;
        match &self.charts.view {
            ChartView::Message(text) => super::plot::message(text, p),
            ChartView::Lines(plots) => v_flex()
                .flex_1()
                .min_h_0()
                .gap_2()
                .children(plots.iter().enumerate().map(|(slot, plot)| {
                    super::plot::line_plot(self.plot_hover, slot, plot, mode, p, cx)
                }))
                .into_any_element(),
            ChartView::Bars(plot) => bar_plot("fin-bars", plot, mode, p),
            ChartView::Heat(plot) => {
                let width = px_f32(window.viewport_size().width)
                    - self.charts_w
                    - 16.
                    - crate::splitter::HANDLE_PX
                    // Padding, border, and room for the scrollbar.
                    - 40.;
                let height = px_f32(window.viewport_size().height) - HEAT_CHROME_H;
                heat_page(plot, (width, height), &self.charts.heat_scroll, p)
            }
        }
    }

    fn render_salary_switches(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .gap_4()
            .justify_center()
            .child(
                Checkbox::new("fin-salary-average")
                    .label("Average Monthly Income")
                    .checked(self.charts.show_average)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.charts.show_average = *checked;
                        this.reload_chart(cx);
                    })),
            )
            .child(
                Checkbox::new("fin-salary-annual")
                    .label("Annual Income")
                    .checked(self.charts.show_annual)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.charts.show_annual = *checked;
                        this.reload_chart(cx);
                    })),
            )
    }

    fn render_chart_side(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let enabled = self.charts.kind.uses_categories();
        type Pick = (Option<bool>, Option<bool>);
        let buttons: [(&'static str, LucideIcon, &'static str, Pick); 4] = [
            (
                "fin-cat-all",
                LucideIcon::SquareCheck,
                "Select all",
                (Some(true), Some(true)),
            ),
            (
                "fin-cat-none",
                LucideIcon::Square,
                "Deselect all",
                (Some(false), Some(false)),
            ),
            (
                "fin-cat-exp",
                LucideIcon::BanknoteArrowDown,
                "Select only expense",
                (Some(true), Some(false)),
            ),
            (
                "fin-cat-inc",
                LucideIcon::BanknoteArrowUp,
                "Select only income",
                (Some(false), Some(true)),
            ),
        ];
        let view = cx.entity();
        let list = v_flex()
            .id("fin-chart-cat-list")
            .w_full()
            .gap_1()
            .children(self.categories.iter().map(|category| {
                let name = category.name.clone();
                let icon_name = category_icon_name(category);
                let suffix = if category.category_type == 1 {
                    " (Income)"
                } else {
                    ""
                };
                let label = h_flex()
                    .gap_1()
                    .items_center()
                    .when_some(lucide_icon(icon_name), |el, icon| {
                        let color = hexa(category_color(icon_name), 1.);
                        el.child(
                            Icon::new(icon)
                                .with_size(px(14.))
                                .flex_shrink_0()
                                .text_color(if enabled { color } else { p.text_secondary }),
                        )
                    })
                    .child(format!("{name}{suffix}"));
                Checkbox::new(format!("fin-chart-cat-{}", category.id))
                    .child(label)
                    .checked(self.chart_categories.contains(&name))
                    .disabled(!enabled)
                    .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                        if *checked {
                            this.chart_categories.insert(name.clone());
                        } else {
                            this.chart_categories.remove(&name);
                        }
                        this.reload_chart(cx);
                    }))
            }))
            .context_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                if enabled {
                    category_menu(menu, &view)
                } else {
                    menu
                }
            });
        v_flex()
            .w(px(self.charts_w))
            .flex_shrink_0()
            .h_full()
            .gap_2()
            .child(Self::group(
                "Chart",
                p,
                v_flex().gap_1().children(ChartKind::ALL.map(|kind| {
                    Radio::new(format!("fin-chart-{}", kind.label()))
                        .label(kind.label())
                        .checked(self.charts.kind == kind)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.choose_chart(kind, cx);
                        }))
                })),
            ))
            .child(
                div()
                    .text_sm()
                    .text_color(if enabled { p.text } else { p.text_secondary })
                    .child("Categories"),
            )
            .child(h_flex().gap_1().flex_wrap().children(buttons.map(
                |(id, icon, label, (expense, income))| {
                    Button::new(id)
                        .icon(icon)
                        .label(label)
                        .disabled(!enabled)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.pick_chart_categories(expense, income, cx);
                        }))
                },
            )))
            .child(crate::scroll_pane::vertical(
                "fin-chart-cats",
                &self.chart_categories_scroll,
                list,
            ))
    }

    fn render_chart_toolbar(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let kind = self.charts.kind;
        let fill = crate::field_chrome::field_fill(cx);
        let label = |text: &'static str| {
            div()
                .text_sm()
                .whitespace_nowrap()
                .text_color(p.text)
                .child(text)
        };
        let period = || {
            div()
                .w(px(110.))
                .child(Select::new(&self.chart_period_select).bg(fill))
        };
        let mut bar = h_flex().w_full().gap_2().items_center().flex_wrap();
        if kind.uses_range() {
            bar = bar
                .child(label("Period:"))
                .child(period())
                .child(label("From:"))
                .child(div().w(px(148.)).child(self.date_field(
                    "fin-chart-from",
                    DateTarget::ChartFrom,
                    &self.chart_from,
                    window,
                    p,
                    cx,
                )))
                .child(label("To:"))
                .child(div().w(px(148.)).child(self.date_field(
                    "fin-chart-to",
                    DateTarget::ChartTo,
                    &self.chart_to,
                    window,
                    p,
                    cx,
                )))
                .children(self.range_buttons(cx));
        }
        if kind == ChartKind::CompareSame {
            bar = bar.child(label("Month:")).child(
                div()
                    .w(px(140.))
                    .child(Select::new(&self.charts.same_month).bg(fill)),
            );
        }
        if let Some(text) = kind.count_label() {
            bar = bar
                .child(label(text))
                .child(div().w(px(110.)).child(spin_field(
                    "fin-compare-count",
                    &self.compare_input,
                    Spin::new(1., 0).min(1.),
                    p,
                    cx,
                )));
        }
        if kind == ChartKind::ExpenseIncomeYears {
            bar = bar.child(label("Period:")).child(period());
        }
        if kind == ChartKind::Heatmap {
            let arrow = |id, icon, tip, step| {
                Button::new(id)
                    .ghost()
                    .icon(icon)
                    .tooltip(tip)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.step_heat_period(step, window, cx);
                    }))
            };
            bar = bar
                .child(label("Period:"))
                .child(arrow(
                    "fin-heat-prev",
                    LucideIcon::ChevronLeft,
                    "Previous year",
                    1,
                ))
                .child(
                    div()
                        .w(px(150.))
                        .child(Select::new(&self.charts.heat_period).bg(fill)),
                )
                .child(arrow(
                    "fin-heat-next",
                    LucideIcon::ChevronRight,
                    "Next year",
                    -1,
                ));
        }
        if kind != ChartKind::Heatmap {
            bar = bar
                .child(label("Labels:"))
                .child(h_flex().gap_1().children(LABEL_MODES.map(|(mode, text)| {
                    Button::new(SharedString::from(format!("fin-labels-{text}")))
                        .label(text)
                        .when(self.charts.labels == mode, |button| button.primary())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.charts.labels = mode;
                            cx.notify();
                        }))
                })));
        }
        bar.child(
            Button::new("fin-chart-refresh")
                .icon(LucideIcon::RefreshCw)
                .tooltip("Refresh")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.ledger = None;
                    this.reload_chart(cx);
                })),
        )
    }

    fn range_buttons(&self, cx: &mut Context<Self>) -> [Button; 4] {
        type Start = fn(&FinanceView, CivilDate) -> String;
        let items: [(&'static str, LucideIcon, &'static str, Start); 4] = [
            (
                "fin-chart-week",
                LucideIcon::CalendarDays,
                "Last week",
                |_, today| today.add_days(-7).format(),
            ),
            (
                "fin-chart-month",
                LucideIcon::Calendar,
                "Last month",
                |_, today| today.add_months(-1).format(),
            ),
            (
                "fin-chart-year",
                LucideIcon::CalendarRange,
                "Last year",
                |_, today| today.add_months(-12).format(),
            ),
            (
                "fin-chart-all",
                LucideIcon::Infinity,
                "All time",
                |this, today| {
                    this.db
                        .as_ref()
                        .and_then(|db| db.earliest_transaction_date().ok().flatten())
                        .unwrap_or_else(|| today.format())
                },
            ),
        ];
        items.map(|(id, icon, label, start)| {
            Button::new(id)
                .icon(icon)
                .label(label)
                .on_click(cx.listener(move |this, _, window, cx| {
                    let from = start(this, CivilDate::today());
                    this.set_chart_range(from, window, cx);
                }))
        })
    }
}

fn category_menu(menu: PopupMenu, view: &Entity<FinanceView>) -> PopupMenu {
    let item = |label: &'static str, icon, expense, income| {
        crate::app_menu::view_item(
            label,
            icon,
            view.clone(),
            move |this: &mut FinanceView, _, cx| this.pick_chart_categories(expense, income, cx),
        )
    };
    let (yes, no) = (LucideIcon::SquareCheck, LucideIcon::Square);
    menu.item(item("Select all categories", yes, Some(true), Some(true)))
        .item(item(
            "Deselect all categories",
            no,
            Some(false),
            Some(false),
        ))
        .separator()
        .item(item(
            "Select all expense categories",
            LucideIcon::SquareCheck,
            Some(true),
            None,
        ))
        .item(item(
            "Deselect all expense categories",
            LucideIcon::Square,
            Some(false),
            None,
        ))
        .separator()
        .item(item(
            "Select all income categories",
            LucideIcon::SquareCheck,
            None,
            Some(true),
        ))
        .item(item(
            "Deselect all income categories",
            LucideIcon::Square,
            None,
            Some(false),
        ))
}

#[cfg(test)]
mod tests {
    use super::*;
    // The glob above also brings the `test` macro of gpui.
    use core::prelude::v1::test;

    #[test]
    fn period_names_are_cut_from_the_date() {
        assert_eq!(period_text("2026-11-30", Period::Months), "2026-11");
        assert_eq!(period_text("2026-11-30", Period::Years), "2026");
        assert_eq!(period_text("2026-11-30", Period::Days), "2026-11-30");
    }

    #[test]
    fn caption_has_the_range_and_the_average() {
        assert_eq!(
            stats("", [1., 2., 6.].into_iter(), "$").unwrap(),
            "Min: 1\u{a0}$ | Max: 6\u{a0}$ | Avg: 3\u{a0}$"
        );
        assert!(stats("", std::iter::empty(), "$").is_none());
    }

    #[test]
    fn weeks_end_on_saturday_and_empty_ones_are_left_out() {
        // 1 December 2026 is a Tuesday.
        let start = CivilDate::new(2026, 12, 1).day_number();
        let plot = weekly_plot(
            start,
            start + 20,
            |day| if day - start < 6 { 1000 } else { 0 },
            "$",
        )
        .unwrap();
        assert_eq!(plot.names, ["2026-12-01", "2026-12-06"]);
        assert_eq!(plot.series[0].values, [50., 10.]);
    }
}
