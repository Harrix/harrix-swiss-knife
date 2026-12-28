//! Reports tab: report data and the table that shows it.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{ContextMenuExt as _, DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::db::FinanceDb;
use super::format::{format_amount, format_amount_with_currency};
use super::icons::{category_color, lucide_icon};
use super::series::{Ledger, YearStart, SERIES_COLORS};
use super::{category_icon_name, forms, hexa, px_f32, FinanceView, Page, Palette, MONTHS_FULL};
use crate::identity_menu::{div, h_flex, v_flex, IdentityDiv};
use crate::soft_calendar::{days_in_month, CivilDate};

const BLUE: u32 = 0x3A_78_BC;
const YELLOW: u32 = 0xC4_9A_2A;
const ORANGE: u32 = 0xD9_7B_29;
const TEAL: u32 = 0x03_83_87;
const GREEN: u32 = 0x4C_AF_50;
const GROUPED_ROW_H: f32 = 30.;
const TWO_LINE_ROW_H: f32 = 46.;
const PAD: f32 = 8.;
const MONEY_W: f32 = 132.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReportKind {
    Monthly,
    Yearly,
    Month,
    Year,
    Categories,
    Currencies,
    Accounts,
    IncomeExpenses,
    IncomeYears,
    Salary,
}

impl ReportKind {
    const ALL: [Self; 10] = [
        Self::Monthly,
        Self::Yearly,
        Self::Month,
        Self::Year,
        Self::Categories,
        Self::Currencies,
        Self::Accounts,
        Self::IncomeExpenses,
        Self::IncomeYears,
        Self::Salary,
    ];

    fn look(self) -> (&'static str, LucideIcon, u32) {
        match self {
            Self::Monthly => ("Monthly Summary", LucideIcon::Calendar, BLUE),
            Self::Yearly => ("Yearly Summary", LucideIcon::CalendarRange, BLUE),
            Self::Month => ("Month Summary", LucideIcon::ListTree, YELLOW),
            Self::Year => ("Year Summary", LucideIcon::FolderTree, ORANGE),
            Self::Categories => ("Category Analysis", LucideIcon::Folders, YELLOW),
            Self::Currencies => ("Currency Analysis", LucideIcon::ArrowLeftRight, TEAL),
            Self::Accounts => ("Account Balances", LucideIcon::Landmark, BLUE),
            Self::IncomeExpenses => ("Income vs Expenses", LucideIcon::Scale, TEAL),
            Self::IncomeYears => (
                "Monthly Income vs Previous Years",
                LucideIcon::ChartLine,
                GREEN,
            ),
            Self::Salary => ("Average Salary by Year", LucideIcon::Briefcase, ORANGE),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fill {
    Total,
    Section,
    Amount,
    Combined,
    Year,
    Series(usize),
    Positive,
    Negative,
}

impl Fill {
    fn color(self, dark: bool) -> Hsla {
        // Text stays readable, so the tints are light in both themes.
        let more = if dark { 0.06 } else { 0. };
        match self {
            Self::Total => hexa(0xF8_B3_43, 0.30 + more),
            Self::Section => hexa(BLUE, 0.16 + more),
            Self::Amount => hexa(0xF8_B3_43, 0.16 + more),
            Self::Combined => hexa(0x80_80_80, 0.16 + more),
            Self::Year => hexa(BLUE, 0.10 + more),
            Self::Series(index) => hexa(SERIES_COLORS[index % SERIES_COLORS.len()], 0.20 + more),
            Self::Positive => hexa(GREEN, 0.18 + more),
            Self::Negative => hexa(0xCC_58_4C, 0.18 + more),
        }
    }
}

struct Column {
    title: String,
    width: f32,
    right: bool,
    icon: Option<&'static str>,
}

impl Column {
    fn text(title: &str, width: f32) -> Self {
        Self {
            title: title.into(),
            width,
            right: false,
            icon: None,
        }
    }

    fn money(title: &str, width: f32) -> Self {
        Self {
            right: true,
            ..Self::text(title, width)
        }
    }
}

struct Cell {
    text: String,
    /// Second, quieter line.
    note: String,
    fill: Option<Fill>,
    bold: bool,
}

impl Cell {
    fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            note: String::new(),
            fill: None,
            bold: false,
        }
    }

    fn fill(mut self, fill: Fill) -> Self {
        self.fill = Some(fill);
        self
    }

    fn bold(mut self) -> Self {
        self.bold = true;
        self
    }
}

#[derive(Default)]
struct Row {
    cells: Vec<Cell>,
    /// Category that opens and closes the rows under it.
    group: Option<String>,
    /// Category this row belongs to; the row is hidden until it is open.
    parent: Option<String>,
    icon: Option<&'static str>,
}

impl Row {
    fn new(cells: Vec<Cell>) -> Self {
        Self {
            cells,
            ..Self::default()
        }
    }

    fn total(cells: Vec<Cell>) -> Self {
        Self::new(
            cells
                .into_iter()
                .map(|cell| cell.fill(Fill::Total).bold())
                .collect(),
        )
    }
}

#[derive(Default)]
struct Table {
    columns: Vec<Column>,
    rows: Vec<Row>,
    two_lines: bool,
}

pub(super) struct ReportState {
    kind: ReportKind,
    /// Year and month of Month Summary, and the year of Year Summary.
    month: (i32, u32),
    year: i32,
    year_start: YearStart,
    table: Table,
    open: HashSet<String>,
    scroll: ScrollHandle,
}

impl ReportState {
    pub fn new() -> Self {
        let today = CivilDate::today();
        let last_month = CivilDate::new(today.year, today.month, 1).add_days(-1);
        Self {
            kind: ReportKind::Monthly,
            month: (last_month.year, last_month.month),
            year: today.year - 1,
            year_start: YearStart::default(),
            table: Table::default(),
            open: HashSet::new(),
            scroll: ScrollHandle::new(),
        }
    }
}

/// `2024-11`, `2024-12`, `2025-01`… or years, from the first transaction to today.
fn period_keys(earliest: Option<&str>, today: CivilDate, monthly: bool) -> Vec<String> {
    let first = earliest.and_then(CivilDate::parse).unwrap_or(today);
    if !monthly {
        return (first.year..=today.year)
            .map(|year| year.to_string())
            .collect();
    }
    let index = |date: CivilDate| date.year * 12 + date.month as i32 - 1;
    (index(first)..=index(today))
        .map(|month| {
            format!(
                "{:04}-{:02}",
                month.div_euclid(12),
                month.rem_euclid(12) + 1
            )
        })
        .collect()
}

fn has_token(name: &str, token: &str) -> bool {
    name.split(|ch: char| !ch.is_alphanumeric())
        .any(|part| part.to_lowercase() == token)
}

/// Difference with its sign, and the amount it is measured against below.
fn delta_cell(delta: f64, baseline: f64, symbol: &str) -> Cell {
    let sign = if delta > 0. { "+" } else { "" };
    let money = |value: f64| format_amount_with_currency(value, symbol);
    let mut cell = Cell::new(format!("{sign}{}", money(delta)));
    cell.note = money(baseline);
    if delta > 0. {
        cell.fill(Fill::Positive)
    } else if delta < 0. {
        cell.fill(Fill::Negative)
    } else {
        cell
    }
}

struct Source<'a> {
    db: &'a FinanceDb,
    default_id: i64,
    code: &'a str,
    symbol: &'a str,
    today: CivilDate,
}

impl Source<'_> {
    fn money(&self, value: f64) -> Cell {
        Cell::new(format_amount_with_currency(value, self.symbol))
    }

    /// Expenses by category for every month or year.
    fn summary(&self, view: &FinanceView, monthly: bool) -> anyhow::Result<Table> {
        let totals = if monthly {
            self.db.monthly_expense_by_category(self.default_id)?
        } else {
            self.db.yearly_expense_by_category(self.default_id)?
        };
        let mut categories: Vec<_> = view.expense_categories.iter().collect();
        let place = |name: &str| {
            if has_token(name, "cafe") {
                0
            } else if has_token(name, "food") {
                1
            } else {
                2
            }
        };
        categories.sort_by(|a, b| {
            place(&a.name)
                .cmp(&place(&b.name))
                .then_with(|| a.name.cmp(&b.name))
        });
        let mut columns = vec![
            Column::text(if monthly { "Month" } else { "Year" }, 84.),
            Column::money("Total", 120.),
            Column::money("Cafe + Food", 120.),
        ];
        columns.extend(categories.iter().map(|category| Column {
            icon: Some(category_icon_name(category)),
            // Room for the icon and the whole name.
            ..Column::money(
                &category.name,
                (category.name.chars().count() as f32 * 7.5 + 40.).max(104.),
            )
        }));
        let mut by_period: HashMap<String, HashMap<String, f64>> = HashMap::new();
        for (period, name, value) in totals {
            by_period.entry(period).or_default().insert(name, value);
        }
        let earliest = self.db.earliest_transaction_date()?;
        let current = self.today.year.to_string();
        let plain = |value: f64| Cell::new(format_amount(value, true, 2));
        let rows = period_keys(earliest.as_deref(), self.today, monthly)
            .into_iter()
            .rev()
            .map(|period| {
                let values = by_period.get(&period);
                let value = |name: &str| {
                    values
                        .and_then(|values| values.get(name))
                        .copied()
                        .unwrap_or(0.)
                };
                let total: f64 = categories.iter().map(|item| value(&item.name)).sum();
                let both: f64 = categories
                    .iter()
                    .filter(|item| place(&item.name) < 2)
                    .map(|item| value(&item.name))
                    .sum();
                let mut first = Cell::new(period.clone());
                first.bold = period.starts_with(&current);
                let mut cells = vec![
                    first,
                    plain(total).fill(Fill::Amount).bold(),
                    plain(both).fill(Fill::Combined).bold(),
                ];
                cells.extend(
                    categories
                        .iter()
                        .enumerate()
                        .map(|(index, item)| plain(value(&item.name)).fill(Fill::Series(index))),
                );
                Row::new(cells)
            })
            .collect();
        Ok(Table {
            columns,
            rows,
            two_lines: false,
        })
    }

    /// Expenses of one period: categories with their transactions, the largest first.
    fn drilldown(&self, view: &FinanceView, from: &str, to: &str) -> anyhow::Result<Table> {
        let mut groups: Vec<(String, f64, Vec<(String, String, f64)>)> = Vec::new();
        for (name, date, description, value) in
            self.db.expense_transactions(self.default_id, from, to)?
        {
            let item = (date, description, value);
            match groups.iter_mut().find(|group| group.0 == name) {
                Some(group) => {
                    group.1 += value;
                    group.2.push(item);
                }
                None => groups.push((name, value, vec![item])),
            }
        }
        groups.sort_by(|a, b| b.1.total_cmp(&a.1));
        let total: f64 = groups.iter().map(|group| group.1).sum();
        let mut rows = vec![Row::total(vec![
            Cell::new("TOTAL"),
            self.money(total),
            Cell::new(""),
        ])];
        for (name, total, mut items) in groups {
            items.sort_by(|a, b| b.2.total_cmp(&a.2));
            let category = view
                .expense_categories
                .iter()
                .find(|category| category.name == name);
            rows.push(Row {
                icon: category.map(category_icon_name),
                group: Some(name.clone()),
                ..Row::new(vec![
                    Cell::new(name.clone()).bold(),
                    self.money(total).fill(Fill::Amount).bold(),
                    Cell::new(""),
                ])
            });
            rows.extend(items.into_iter().map(|(date, description, value)| {
                let text = if description.trim().is_empty() {
                    "(no description)".to_string()
                } else {
                    description
                };
                Row {
                    parent: Some(name.clone()),
                    ..Row::new(vec![Cell::new(text), self.money(value), Cell::new(date)])
                }
            }));
        }
        Ok(Table {
            columns: vec![
                Column::text("Category / Item", 420.),
                Column::money("Amount", 160.),
                Column::text("Date", 120.),
            ],
            rows,
            two_lines: false,
        })
    }

    fn categories(&self) -> anyhow::Result<Table> {
        let (from, to) = (self.today.add_days(-30).format(), self.today.format());
        let mut rows = Vec::new();
        for (kind, title, name) in [(0, "EXPENSES", "Expense"), (1, "INCOME", "Income")] {
            let totals = self
                .db
                .category_totals_by_type(self.default_id, &from, &to, kind)?;
            if totals.is_empty() {
                continue;
            }
            rows.push(Row::new(
                [title, "", ""]
                    .map(|text| Cell::new(text).fill(Fill::Section).bold())
                    .into(),
            ));
            rows.extend(totals.into_iter().map(|(category, value)| {
                Row::new(vec![
                    Cell::new(category),
                    self.money(value),
                    Cell::new(name),
                ])
            }));
        }
        Ok(Table {
            columns: vec![
                Column::text("Category", 320.),
                Column::money("Amount", 180.),
                Column::text("Type", 120.),
            ],
            rows,
            two_lines: false,
        })
    }

    fn currencies(&self) -> anyhow::Result<Table> {
        let rows = self
            .db
            .transaction_totals_by_currency()?
            .into_iter()
            .map(|(code, count, total)| {
                Row::new(vec![
                    Cell::new(code),
                    Cell::new(count.to_string()),
                    Cell::new(format_amount(total, true, 2)),
                ])
            })
            .collect();
        Ok(Table {
            columns: vec![
                Column::text("Currency", 160.),
                Column::money("Transaction Count", 180.),
                Column::money("Total Amount", 200.),
            ],
            rows,
            two_lines: false,
        })
    }

    fn accounts(&self) -> anyhow::Result<Table> {
        let mut accounts = self.db.accounts()?;
        accounts.sort_by(|a, b| a.name.cmp(&b.name));
        let money = |value: f64| Cell::new(format_amount_with_currency(value, self.code));
        let mut total = 0.;
        let mut rows = Vec::new();
        for account in accounts {
            let value = self.db.convert_amount(
                account.balance_major(),
                account.currency_id,
                self.default_id,
                None,
            )?;
            total += value;
            rows.push(Row::new(vec![Cell::new(account.name), money(value)]));
        }
        rows.push(Row::total(vec![Cell::new("TOTAL"), money(total)]));
        Ok(Table {
            columns: vec![
                Column::text("Account", 360.),
                Column::money("Balance", 200.),
            ],
            rows,
            two_lines: false,
        })
    }

    fn income_expenses(&self) -> anyhow::Result<Table> {
        let mut rows = Vec::new();
        for (label, days) in [
            ("Today", 0),
            ("Last 7 days", 7),
            ("Last 30 days", 30),
            ("Last 90 days", 90),
            ("Last 365 days", 365),
        ] {
            let (income, expense) = self.db.income_vs_expenses(
                self.default_id,
                Some(&self.today.add_days(-days).format()),
                Some(&self.today.format()),
            )?;
            let balance = income - expense;
            let mut last = self.money(balance);
            if balance != 0. {
                last = last.fill(if balance > 0. {
                    Fill::Positive
                } else {
                    Fill::Negative
                });
            }
            rows.push(Row::new(vec![
                Cell::new(label),
                self.money(income),
                self.money(expense),
                last,
            ]));
        }
        Ok(Table {
            columns: vec![
                Column::text("Period", 180.),
                Column::money("Income", 180.),
                Column::money("Expenses", 180.),
                Column::money("Balance", 180.),
            ],
            rows,
            two_lines: false,
        })
    }

    /// Income of each month against the same month of earlier years. Months that have
    /// not started yet compare the previous year, and stay out of the total.
    fn income_years(&self) -> anyhow::Result<Table> {
        let monthly = self.db.monthly_income_expense(self.default_id)?;
        let income: HashMap<String, f64> = monthly
            .into_iter()
            .filter(|(_, income, _)| *income != 0.)
            .map(|(period, income, _)| (period, income))
            .collect();
        let (current, previous) = (self.today.year, self.today.year - 1);
        let remainder = self.today.month < 12;
        let mut years: Vec<i32> = income
            .keys()
            .filter_map(|key| key.get(..4)?.parse().ok())
            .filter(|year| *year < current)
            .collect();
        years.sort_unstable();
        years.dedup();
        years.reverse();
        let mut columns = vec![
            Column::text("Month", 110.),
            Column::money(&current.to_string(), MONEY_W),
        ];
        if remainder {
            columns.push(Column::money(&previous.to_string(), MONEY_W));
        }
        columns.extend(
            years
                .iter()
                .map(|year| Column::money(&format!("vs {year}"), MONEY_W + 8.)),
        );
        let of = |year: i32, month: u32| {
            income
                .get(&format!("{year}-{month:02}"))
                .copied()
                .unwrap_or(0.)
        };
        let dash = || Cell::new("—");
        let mut total = 0.;
        let mut sums = vec![(0., 0.); years.len()];
        let mut rows = Vec::new();
        for month in 1..=12 {
            let elapsed = month <= self.today.month;
            let mut cells = vec![Cell::new(MONTHS_FULL[month as usize - 1]).bold()];
            cells.push(if elapsed {
                total += of(current, month);
                self.money(of(current, month)).fill(Fill::Amount)
            } else {
                dash()
            });
            if remainder {
                cells.push(if elapsed {
                    dash()
                } else {
                    self.money(of(previous, month)).fill(Fill::Year)
                });
            }
            let reference = of(if elapsed { current } else { previous }, month);
            for (year, sum) in years.iter().zip(&mut sums) {
                if !elapsed && *year == previous {
                    cells.push(dash());
                    continue;
                }
                let baseline = of(*year, month);
                if elapsed {
                    sum.0 += reference - baseline;
                    sum.1 += baseline;
                }
                cells.push(delta_cell(reference - baseline, baseline, self.symbol));
            }
            rows.push(Row::new(cells));
        }
        let mut cells = vec![Cell::new("TOTAL"), self.money(total)];
        if remainder {
            cells.push(dash());
        }
        cells.extend(
            sums.into_iter()
                .map(|(delta, baseline)| delta_cell(delta, baseline, self.symbol)),
        );
        rows.push(Row::total(cells));
        Ok(Table {
            columns,
            rows,
            two_lines: true,
        })
    }

    fn salary(&self, ledger: &Ledger, start: YearStart) -> Table {
        let money = |value: f64| Cell::new(format_amount_with_currency(value, self.code));
        let rows = ledger
            .average_salary(start, self.today)
            .into_iter()
            .map(|(label, average, annual)| {
                Row::new(vec![Cell::new(label), money(average), money(annual)])
            })
            .collect();
        Table {
            columns: vec![
                Column::text("Year", 180.),
                Column::money("Average Monthly Income", 210.),
                Column::money("Annual Income", 200.),
            ],
            rows,
            two_lines: false,
        }
    }
}

impl FinanceView {
    /// Build the report again. Off the Reports tab there is nothing to show yet.
    pub(super) fn reload_report(&mut self) {
        if self.page != Page::Reports {
            return;
        }
        let kind = self.reports.kind;
        let ledger = match kind {
            ReportKind::Salary => self.ledger(),
            _ => None,
        };
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let source = Source {
            db,
            default_id: self.default_id,
            code: &self.default_code,
            symbol: &self.default_symbol,
            today: CivilDate::today(),
        };
        let (year, month) = self.reports.month;
        let table = match kind {
            ReportKind::Monthly => source.summary(self, true),
            ReportKind::Yearly => source.summary(self, false),
            ReportKind::Month => {
                let last = days_in_month(year, month);
                let from = format!("{year:04}-{month:02}-01");
                source.drilldown(self, &from, &format!("{year:04}-{month:02}-{last:02}"))
            }
            ReportKind::Year => {
                let year = self.reports.year;
                source.drilldown(
                    self,
                    &format!("{year:04}-01-01"),
                    &format!("{year:04}-12-31"),
                )
            }
            ReportKind::Categories => source.categories(),
            ReportKind::Currencies => source.currencies(),
            ReportKind::Accounts => source.accounts(),
            ReportKind::IncomeExpenses => source.income_expenses(),
            ReportKind::IncomeYears => source.income_years(),
            ReportKind::Salary => Ok(ledger.map_or_else(Table::default, |ledger| {
                source.salary(&ledger, self.reports.year_start)
            })),
        };
        match table {
            Ok(table) => self.reports.table = table,
            Err(err) => {
                self.reports.table = Table::default();
                self.status = format!("Report failed: {err:#}");
            }
        }
    }

    fn show_report(&mut self, kind: ReportKind, cx: &mut Context<Self>) {
        self.reports.kind = kind;
        self.reports.scroll.set_offset(point(px(0.), px(0.)));
        self.reload_report();
        cx.notify();
    }

    fn choose_report(&mut self, kind: ReportKind, cx: &mut Context<Self>) {
        if kind != ReportKind::Salary {
            return self.show_report(kind, cx);
        }
        let view = cx.entity();
        forms::ask_year_start(cx, self.dark, self.reports.year_start, move |cx, start| {
            view.update(cx, |this, cx| {
                this.reports.year_start = start;
                this.show_report(kind, cx);
            });
        });
    }

    fn first_report_year(&self, today: CivilDate) -> i32 {
        self.db
            .as_ref()
            .and_then(|db| db.earliest_transaction_date().ok().flatten())
            .and_then(|date| CivilDate::parse(&date))
            .map_or(today.year, |date| date.year.min(today.year))
    }

    fn set_report_period(&mut self, year: i32, month: u32, cx: &mut Context<Self>) {
        if self.reports.kind == ReportKind::Month {
            self.reports.month = (year, month);
        } else {
            self.reports.year = year;
        }
        self.reload_report();
        cx.notify();
    }

    fn shift_report_period(&mut self, step: i32, cx: &mut Context<Self>) {
        let today = CivilDate::today();
        let first = self.first_report_year(today);
        if self.reports.kind == ReportKind::Month {
            let (year, month) = self.reports.month;
            let index = year * 12 + month as i32 - 1 + step;
            let index = index.clamp(first * 12, today.year * 12 + 11);
            self.reports.month = (index.div_euclid(12), index.rem_euclid(12) as u32 + 1);
        } else {
            self.reports.year = (self.reports.year + step).clamp(first, today.year);
        }
        self.reload_report();
        cx.notify();
    }

    fn render_period_bar(&self, p: &Palette, cx: &mut Context<Self>) -> Option<IdentityDiv> {
        let by_month = self.reports.kind == ReportKind::Month;
        let (year, month) = match self.reports.kind {
            ReportKind::Month => self.reports.month,
            ReportKind::Year => (self.reports.year, 1),
            _ => return None,
        };
        let today = CivilDate::today();
        let first = self.first_report_year(today);
        let months = (1..=12)
            .map(|item| (MONTHS_FULL[item as usize - 1].to_string(), year, item))
            .collect::<Vec<_>>();
        let years = (first..=today.year)
            .rev()
            .map(|item| (item.to_string(), item, month))
            .collect::<Vec<_>>();
        let view = cx.entity();
        let picker = |id: &'static str, width: f32, items: Vec<(String, i32, u32)>| {
            let view = view.clone();
            let label = items
                .iter()
                .find(|item| (item.1, item.2) == (year, month))
                .map_or_else(|| year.to_string(), |item| item.0.clone());
            Button::new(id)
                .outline()
                .w(px(width))
                .label(label)
                .dropdown_caret(true)
                .dropdown_menu(move |menu, _, cx| {
                    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                    items
                        .iter()
                        .fold(menu, |menu, (name, item_year, item_month)| {
                            let (view, item_year, item_month) =
                                (view.clone(), *item_year, *item_month);
                            menu.item(
                                PopupMenuItem::new(name.clone())
                                    .checked((item_year, item_month) == (year, month))
                                    .on_click(move |_, _, cx| {
                                        view.update(cx, |this, cx| {
                                            this.set_report_period(item_year, item_month, cx);
                                        });
                                    }),
                            )
                        })
                })
        };
        let caption = |text: &'static str| div().text_sm().text_color(p.text).child(text);
        let arrow = |id, icon, tip, step| {
            Button::new(id)
                .ghost()
                .icon(icon)
                .tooltip(tip)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.shift_report_period(step, cx);
                }))
        };
        Some(
            h_flex()
                .flex_shrink_0()
                .gap_2()
                .items_center()
                .child(arrow(
                    "fin-report-prev",
                    LucideIcon::ChevronLeft,
                    "Previous period",
                    -1,
                ))
                .when(by_month, |bar| {
                    bar.child(caption("Month:"))
                        .child(picker("fin-report-month", 130., months))
                })
                .child(caption("Year:"))
                .child(picker("fin-report-year", 90., years))
                .child(arrow(
                    "fin-report-next",
                    LucideIcon::ChevronRight,
                    "Next period",
                    1,
                )),
        )
    }

    fn render_report_side(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let items = ReportKind::ALL.map(|kind| {
            let (label, icon, color) = kind.look();
            let selected = self.reports.kind == kind;
            h_flex()
                .id(label)
                .w_full()
                .px_2()
                .py_1()
                .gap_2()
                .items_center()
                .rounded_md()
                .cursor_pointer()
                .border_1()
                .border_color(if selected {
                    p.accent
                } else {
                    transparent_black()
                })
                .when(selected, |el| el.bg(p.selection))
                .when(!selected, |el| el.hover(|style| style.bg(p.hover)))
                .on_click(cx.listener(move |this, _, _, cx| this.choose_report(kind, cx)))
                .child(
                    Icon::new(icon)
                        .with_size(px(16.))
                        .flex_shrink_0()
                        .text_color(hexa(color, 1.)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_sm()
                        .text_color(p.text)
                        .child(label),
                )
        });
        let total = |label: &str, value: f64, color| {
            div()
                .text_sm()
                .font_weight(FontWeight::BOLD)
                .text_color(color)
                .child(format!(
                    "{label}\n{}",
                    format_amount_with_currency(value, &self.default_symbol)
                ))
        };
        v_flex()
            .w(px(self.reports_w))
            .flex_shrink_0()
            .h_full()
            .gap_2()
            .child(Self::group(
                "Generate report",
                p,
                v_flex().gap_1().children(items),
            ))
            .child(Self::group(
                "Quick summary",
                p,
                v_flex()
                    .gap_2()
                    .child(total("Total Income:", self.total_income, p.success))
                    .child(total("Total Expenses:", self.total_expense, p.danger)),
            ))
    }

    pub(super) fn render_reports(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        h_flex()
            .id("fin-reports-panes")
            .size_full()
            .p_2()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.end_split(window, cx)),
            )
            .child(self.render_report_side(p, cx))
            .child(crate::splitter::handle(
                "fin-reports-h0",
                p.accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        5,
                        0,
                        this.reports_w,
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
                    .children(self.render_period_bar(p, cx))
                    .child(crate::scroll_pane::both(
                        "fin-report-scroll",
                        &self.reports.scroll,
                        self.render_report_table(window, p, cx),
                    )),
            )
    }

    /// Only the rows and columns on screen are built: a report can have thousands of
    /// cells, and laying all of them out makes every scroll step slow.
    fn render_report_table(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let table = &self.reports.table;
        let row_h = if table.two_lines {
            TWO_LINE_ROW_H
        } else {
            GROUPED_ROW_H
        };
        let shown: Vec<usize> = (0..table.rows.len())
            .filter(|index| {
                let parent = table.rows[*index].parent.as_ref();
                parent.is_none_or(|name| self.reports.open.contains(name))
            })
            .collect();
        let offset = self.reports.scroll.offset();
        let rows = crate::scroll_pane::visible_range(
            -px_f32(offset.y),
            px_f32(window.viewport_size().height),
            row_h,
            shown.len(),
            3,
        );
        let (columns, before) = visible_columns(
            &table.columns,
            -px_f32(offset.x),
            px_f32(window.viewport_size().width),
        );
        let width: f32 = table.columns.iter().map(|column| column.width).sum();
        let above = rows.start as f32 * row_h;
        let below = (shown.len() - rows.end) as f32 * row_h;
        let line = || {
            h_flex()
                .flex_shrink_0()
                .items_stretch()
                .child(div().w(px(before)).flex_shrink_0())
        };
        let header = line()
            .h(px(GROUPED_ROW_H))
            .border_b_1()
            .border_color(p.border)
            .children(table.columns[columns.clone()].iter().map(|column| {
                let icon = column.icon.and_then(|name| {
                    let icon = Icon::new(lucide_icon(name)?).with_size(px(14.));
                    Some(
                        icon.flex_shrink_0()
                            .text_color(hexa(category_color(name), 1.)),
                    )
                });
                h_flex()
                    .w(px(column.width))
                    .flex_shrink_0()
                    .px(px(PAD))
                    .gap_1()
                    .items_center()
                    .when(column.right, |el| el.justify_end())
                    .children(icon)
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_secondary)
                            .child(column.title.clone()),
                    )
            }));
        let body = shown[rows].iter().map(|index| {
            let row = &table.rows[*index];
            let cells = columns
                .clone()
                .filter_map(|column| Some((column, row.cells.get(column)?)))
                .map(|(column, cell)| {
                    self.render_report_cell(row, column, cell, &table.columns[column], p)
                });
            let element = line()
                .id(("fin-report-row", *index))
                .h(px(row_h))
                .border_b_1()
                .border_color(p.border)
                .children(cells);
            self.bind_report_row(element, row, cx)
        });
        v_flex()
            .w(px(width))
            .flex_shrink_0()
            .child(header)
            .child(div().h(px(above)).flex_shrink_0())
            .children(body)
            .child(div().h(px(below)).flex_shrink_0())
    }

    fn render_report_cell(
        &self,
        row: &Row,
        index: usize,
        cell: &Cell,
        column: &Column,
        p: &Palette,
    ) -> IdentityDiv {
        let first = index == 0;
        let arrow = row.group.as_ref().filter(|_| first).map(|name| {
            let open = self.reports.open.contains(name);
            Icon::new(if open {
                LucideIcon::ChevronDown
            } else {
                LucideIcon::ChevronRight
            })
            .with_size(px(14.))
            .flex_shrink_0()
            .text_color(p.text_secondary)
        });
        let icon = row.icon.filter(|_| first).and_then(|name| {
            let icon = Icon::new(lucide_icon(name)?).with_size(px(16.));
            Some(
                icon.flex_shrink_0()
                    .text_color(hexa(category_color(name), 1.)),
            )
        });
        h_flex()
            .w(px(column.width))
            .flex_shrink_0()
            .px(px(PAD))
            .gap_1()
            .items_center()
            .when(column.right, |el| el.justify_end())
            .when(first && row.parent.is_some(), |el| el.pl(px(44.)))
            .when_some(cell.fill, |el, fill| el.bg(fill.color(self.dark)))
            .children(arrow)
            .children(icon)
            .child(
                v_flex()
                    .min_w_0()
                    .when(column.right, |el| el.items_end())
                    .child(
                        div()
                            .w_full()
                            .truncate()
                            .text_sm()
                            .text_color(p.text)
                            .when(cell.bold, |el| el.font_weight(FontWeight::SEMIBOLD))
                            .child(cell.text.clone()),
                    )
                    .when(!cell.note.is_empty(), |el| {
                        el.child(
                            div()
                                .text_xs()
                                .whitespace_nowrap()
                                .text_color(p.text_secondary)
                                .child(cell.note.clone()),
                        )
                    }),
            )
    }

    /// A category opens on a click; a month of Monthly Summary has a menu.
    fn bind_report_row(
        &self,
        element: Stateful<IdentityDiv>,
        row: &Row,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let Some(name) = row.group.clone() {
            return element
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !this.reports.open.remove(&name) {
                        this.reports.open.insert(name.clone());
                    }
                    cx.notify();
                }))
                .into_any_element();
        }
        let month = (self.reports.kind == ReportKind::Monthly)
            .then(|| parse_month(&row.cells.first()?.text))
            .flatten();
        let Some(month) = month else {
            return element.into_any_element();
        };
        let view = cx.entity();
        element
            .context_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                menu.item(crate::app_menu::view_item(
                    "Month Summary",
                    LucideIcon::ListTree,
                    view.clone(),
                    move |this: &mut FinanceView, _, cx| {
                        this.reports.month = month;
                        this.show_report(ReportKind::Month, cx);
                    },
                ))
            })
            .into_any_element()
    }
}

fn parse_month(text: &str) -> Option<(i32, u32)> {
    let (year, month) = text.split_once('-')?;
    Some((year.parse().ok()?, month.parse().ok()?))
}

/// Columns on screen, and the width of those left of them.
fn visible_columns(columns: &[Column], offset: f32, viewport: f32) -> (Range<usize>, f32) {
    let mut start = 0;
    let mut before = 0.;
    while start + 1 < columns.len() && before + columns[start].width <= offset {
        before += columns[start].width;
        start += 1;
    }
    let mut end = start;
    let mut right = before;
    while end < columns.len() && right < offset + viewport {
        right += columns[end].width;
        end += 1;
    }
    (start..end, before)
}

#[cfg(test)]
mod tests {
    use super::*;
    // The glob above also brings the `test` macro of gpui.
    use core::prelude::v1::test;

    #[test]
    fn empty_periods_are_kept() {
        let today = CivilDate::new(2026, 2, 10);
        assert_eq!(
            period_keys(Some("2025-11-20"), today, true),
            ["2025-11", "2025-12", "2026-01", "2026-02"]
        );
        assert_eq!(
            period_keys(Some("2024-11-20"), today, false),
            ["2024", "2025", "2026"]
        );
        assert_eq!(period_keys(None, today, false), ["2026"]);
    }

    #[test]
    fn category_tokens_are_whole_words() {
        assert!(has_token("Cafe & bars", "cafe"));
        assert!(!has_token("Cafeteria", "cafe"));
    }

    #[test]
    fn only_columns_on_screen_are_built() {
        let columns: Vec<Column> = (0..10).map(|_| Column::text("", 100.)).collect();
        assert_eq!(visible_columns(&columns, 250., 200.), (2..5, 200.));
        assert_eq!(visible_columns(&columns, 0., 5000.), (0..10, 0.));
        assert_eq!(visible_columns(&[], 0., 100.), (0..0, 0.));
    }

    #[test]
    fn deltas_have_a_sign_and_a_baseline() {
        let cell = delta_cell(1500., 200., "$");
        assert_eq!(cell.text, "+1 500.₀₀\u{a0}$");
        assert_eq!(cell.note, "200.₀₀\u{a0}$");
        assert_eq!(cell.fill, Some(Fill::Positive));
        assert_eq!(delta_cell(-1., 0., "$").fill, Some(Fill::Negative));
    }
}
