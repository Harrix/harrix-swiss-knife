//! Finance chart and balance maths, ported from Python `transaction_helpers.py`.
//!
//! Everything here is pure: rows and rates are loaded once into [`Ledger`].

use std::collections::{BTreeMap, HashMap, HashSet};

use super::format::minor_to_major;
use super::MONTHS_FULL;
use crate::soft_calendar::{days_in_month, CivilDate};

/// Line color of the current period on compare charts.
pub const COMPARE_CURRENT_COLOR: u32 = 0xDE_2B_26;
/// Colors of the earlier periods, and of categories.
pub const SERIES_COLORS: [u32; 12] = [
    0x69_9F_DB, 0x78_CF_7B, 0xE6_7C_71, 0xAA_89_D7, 0xF8_B3_43, 0x64_C6_BA, 0x9A_96_A1, 0xFB_8A_6D,
    0x7F_8C_DA, 0xFF_63_97, 0xB3_98_8E, 0xA3_D3_70,
];
/// Largest categories kept on the expense share chart; the rest fold into `Other`.
const SHARE_MAX_CATEGORIES: usize = 12;
const SHARE_OTHER: &str = "Other";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Period {
    Days,
    Months,
    Years,
}

impl Period {
    pub fn from_text(text: &str) -> Self {
        match text {
            "Days" => Self::Days,
            "Years" => Self::Years,
            _ => Self::Months,
        }
    }
}

/// Transaction with its amount in minor units and in the default currency.
#[derive(Clone, Debug)]
pub struct LedgerTx {
    pub id: i64,
    pub date: String,
    pub minor: i64,
    pub currency_id: i64,
    pub category: String,
    pub income: bool,
    pub amount: f64,
}

/// Currency exchange in minor units.
#[derive(Clone, Debug)]
pub struct LedgerExchange {
    pub date: String,
    pub from_id: i64,
    pub to_id: i64,
    pub from_minor: i64,
    pub to_minor: i64,
    pub fee_minor: i64,
}

/// Exchange rates to USD per currency, oldest first.
#[derive(Clone, Debug, Default)]
pub struct RateBook {
    pub usd_id: Option<i64>,
    pub rates: HashMap<i64, Vec<(String, f64)>>,
}

impl RateBook {
    /// Last stored rate on or before `date`; the newest one without a date.
    fn to_usd(&self, currency_id: i64, date: Option<&str>) -> f64 {
        let Some(rates) = self.rates.get(&currency_id) else {
            return 1.0;
        };
        let end = match date {
            Some(day) => rates.partition_point(|(stored, _)| stored.as_str() <= day),
            None => rates.len(),
        };
        end.checked_sub(1).map_or(1.0, |index| rates[index].1)
    }

    pub fn rate(&self, from: i64, to: i64, date: Option<&str>) -> f64 {
        if from == to || self.rates.is_empty() {
            return 1.0;
        }
        let Some(usd) = self.usd_id else {
            return 1.0;
        };
        if to == usd {
            return self.to_usd(from, date);
        }
        let target = self.to_usd(to, date);
        if target == 0.0 {
            return 1.0;
        }
        if from == usd {
            1.0 / target
        } else {
            self.to_usd(from, date) / target
        }
    }

    /// Convert with the rate of `date`, or with the newest one when that day has none.
    pub fn convert(&self, amount: f64, from: i64, to: i64, date: Option<&str>) -> f64 {
        if from == to {
            return amount;
        }
        let mut rate = self.rate(from, to, date);
        if rate == 1.0 && date.is_some() {
            rate = self.rate(from, to, None);
        }
        if rate == 0.0 {
            amount
        } else {
            amount * rate
        }
    }
}

/// Everything the charts and the balance check read, loaded once.
#[derive(Clone, Debug, Default)]
pub struct Ledger {
    pub txs: Vec<LedgerTx>,
    pub exchanges: Vec<LedgerExchange>,
    pub book: RateBook,
    pub default_id: i64,
    pub subdivisions: HashMap<i64, i64>,
}

/// One line of a compare chart: x is a day or period number.
#[derive(Clone, Debug, PartialEq)]
pub struct CompareLine {
    pub label: String,
    pub color: u32,
    pub current: bool,
    pub points: Vec<(i32, f64)>,
}

/// Start of a comparison year: month and day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct YearStart {
    pub month: u32,
    pub day: u32,
}

impl Default for YearStart {
    fn default() -> Self {
        Self { month: 1, day: 1 }
    }
}

impl YearStart {
    pub fn is_calendar(self) -> bool {
        self.month == 1 && self.day == 1
    }

    /// First day of the comparison year that contains `date`.
    fn containing(self, date: CivilDate) -> CivilDate {
        let this_year = clamped(date.year, self.month, self.day);
        if date.format() < this_year.format() {
            clamped(date.year - 1, self.month, self.day)
        } else {
            this_year
        }
    }

    fn shifted(self, start: CivilDate, years: i32) -> CivilDate {
        clamped(start.year + years, self.month, self.day)
    }

    fn end(self, start: CivilDate) -> CivilDate {
        self.shifted(start, 1).add_days(-1)
    }

    fn label(self, start: CivilDate, current: bool) -> String {
        let mut label = if self.is_calendar() {
            start.year.to_string()
        } else {
            format!("{}/{:02}", start.year, self.end(start).year.rem_euclid(100))
        };
        if current {
            label.push_str(" (Current)");
        }
        label
    }
}

fn clamped(year: i32, month: u32, day: u32) -> CivilDate {
    CivilDate::new(year, month, day.min(days_in_month(year, month)))
}

fn compare_color(index: usize) -> u32 {
    if index == 0 {
        COMPARE_CURRENT_COLOR
    } else {
        SERIES_COLORS[(index - 1) % SERIES_COLORS.len()]
    }
}

fn days_between(from: CivilDate, to: CivilDate) -> i32 {
    to.day_number() - from.day_number()
}

/// Last day of every period in the range; the last one stops at `to`.
pub fn period_ends(from: &str, to: &str, period: Period) -> Vec<String> {
    let (Some(start), Some(end)) = (CivilDate::parse(from), CivilDate::parse(to)) else {
        return Vec::new();
    };
    let last = end.day_number();
    let mut out = Vec::new();
    let mut cursor = start;
    while cursor.day_number() <= last {
        let period_end = match period {
            Period::Days => cursor,
            Period::Months => clamped(cursor.year, cursor.month, 31),
            Period::Years => CivilDate::new(cursor.year, 12, 31),
        };
        if period_end.day_number() >= last {
            out.push(end.format());
            break;
        }
        out.push(period_end.format());
        cursor = period_end.add_days(1);
    }
    out
}

/// Index of the period that contains `date`, given the period ends.
fn bucket_index(ends: &[String], from: &str, date: &str) -> Option<usize> {
    if date < from {
        return None;
    }
    let index = ends.partition_point(|end| end.as_str() < date);
    (index < ends.len()).then_some(index)
}

/// Loss of an exchange in the source currency: negative when it cost extra.
pub fn exchange_loss_in_source(amount_from: f64, amount_to: f64, rate: f64, fee: f64) -> f64 {
    if rate == 0.0 {
        0.0
    } else {
        amount_to / rate - (amount_from + fee)
    }
}

/// Months in a period, counting partial first and last months as fractions.
fn fractional_months(start: CivilDate, end: CivilDate) -> f64 {
    if days_between(start, end) < 0 {
        return 1.0;
    }
    let start_len = f64::from(days_in_month(start.year, start.month));
    let end_len = f64::from(days_in_month(end.year, end.month));
    if (start.year, start.month) == (end.year, end.month) {
        return f64::from(end.day - start.day + 1) / start_len;
    }
    let full = (end.year - start.year) * 12 + end.month as i32 - start.month as i32 - 1;
    f64::from(days_in_month(start.year, start.month) - start.day + 1) / start_len
        + f64::from(full)
        + f64::from(end.day) / end_len
}

/// Per-currency difference between the journal and the accounts.
#[derive(Clone, Debug, PartialEq)]
pub struct CurrencyCheck {
    pub currency_id: i64,
    pub journal_minor: i64,
    pub accounts_minor: i64,
}

impl CurrencyCheck {
    pub fn diff_minor(&self) -> i64 {
        self.accounts_minor - self.journal_minor
    }
}

impl Ledger {
    fn matching<'a>(
        &'a self,
        names: &'a HashSet<String>,
        income: Option<bool>,
    ) -> impl Iterator<Item = &'a LedgerTx> + 'a {
        self.txs.iter().filter(move |tx| {
            income.is_none_or(|wanted| tx.income == wanted) && names.contains(&tx.category)
        })
    }

    /// Balance at each of `ends`, every currency converted with the rate of that day.
    pub fn balance_series(&self, ends: &[String]) -> Vec<(String, f64)> {
        let mut events: Vec<(&str, [(i64, i64); 2])> = self
            .txs
            .iter()
            .map(|tx| {
                let signed = if tx.income { tx.minor } else { -tx.minor };
                (tx.date.as_str(), [(tx.currency_id, signed), (0, 0)])
            })
            .chain(self.exchanges.iter().map(|row| {
                (
                    row.date.as_str(),
                    [
                        (row.from_id, -(row.from_minor + row.fee_minor)),
                        (row.to_id, row.to_minor),
                    ],
                )
            }))
            .collect();
        events.sort_by(|a, b| a.0.cmp(b.0));
        let mut sorted: Vec<&String> = ends.iter().collect();
        sorted.sort();
        let mut journal: BTreeMap<i64, i64> = BTreeMap::new();
        let mut events = events.into_iter().peekable();
        let mut out = Vec::with_capacity(sorted.len());
        for end in sorted {
            while let Some((_, changes)) = events.next_if(|event| event.0 <= end.as_str()) {
                for (currency_id, minor) in changes {
                    if minor != 0 {
                        *journal.entry(currency_id).or_insert(0) += minor;
                    }
                }
            }
            let total = journal
                .iter()
                .map(|(id, minor)| {
                    let major = minor_to_major(*minor, self.subdivision(*id));
                    self.book.convert(major, *id, self.default_id, Some(end))
                })
                .sum();
            out.push((end.clone(), total));
        }
        out
    }

    fn subdivision(&self, currency_id: i64) -> i64 {
        self.subdivisions.get(&currency_id).copied().unwrap_or(100)
    }

    /// Month-end balances of the last `count` years.
    pub fn balance_by_years(
        &self,
        count: usize,
        start: YearStart,
        today: CivilDate,
    ) -> Vec<CompareLine> {
        let current = start.containing(today);
        let years: Vec<(String, Vec<String>)> = (0..count)
            .map(|index| {
                let first = start.shifted(current, -(index as i32));
                let last = if index == 0 { today } else { start.end(first) };
                (
                    start.label(first, index == 0),
                    period_ends(&first.format(), &last.format(), Period::Months),
                )
            })
            .collect();
        let all: Vec<String> = years.iter().flat_map(|(_, ends)| ends.clone()).collect();
        let balance: HashMap<String, f64> = self.balance_series(&all).into_iter().collect();
        years
            .into_iter()
            .enumerate()
            .map(|(index, (label, ends))| CompareLine {
                label,
                color: compare_color(index),
                current: index == 0,
                points: (1..)
                    .zip(&ends)
                    .map(|(x, end)| (x, balance.get(end).copied().unwrap_or(0.0)))
                    .collect(),
            })
            .collect()
    }

    /// Running total by day number from `first`, extended flat to `max_day`.
    fn cumulative(
        &self,
        first: CivilDate,
        last: CivilDate,
        max_day: i32,
        names: &HashSet<String>,
        income: bool,
    ) -> Vec<(i32, f64)> {
        let (from, to) = (first.format(), last.format());
        let mut rows: Vec<&LedgerTx> = self
            .matching(names, Some(income))
            .filter(|tx| tx.date >= from && tx.date <= to)
            .collect();
        rows.sort_by(|a, b| a.date.cmp(&b.date).then(a.id.cmp(&b.id)));
        let mut total = 0.0;
        let mut out: Vec<(i32, f64)> = Vec::new();
        for tx in rows {
            let Some(date) = CivilDate::parse(&tx.date) else {
                continue;
            };
            total += tx.amount;
            out.push((days_between(first, date) + 1, total));
        }
        if out.last().is_some_and(|(day, _)| *day < max_day) {
            out.push((max_day, total));
        }
        out
    }

    pub fn compare_last_months(
        &self,
        count: usize,
        names: &HashSet<String>,
        income: bool,
        today: CivilDate,
    ) -> Vec<CompareLine> {
        let this_month = CivilDate::new(today.year, today.month, 1);
        (0..count)
            .map(|index| {
                let first = this_month.add_months(-(index as i32));
                let last = if index == 0 {
                    today
                } else {
                    clamped(first.year, first.month, 31)
                };
                CompareLine {
                    label: month_label(first, index == 0),
                    color: compare_color(index),
                    current: index == 0,
                    points: self.cumulative(first, last, last.day as i32, names, income),
                }
            })
            .collect()
    }

    /// The same month of the last `count` years; years without data are left out.
    pub fn compare_same_months(
        &self,
        count: usize,
        month: u32,
        names: &HashSet<String>,
        income: bool,
        today: CivilDate,
    ) -> Vec<CompareLine> {
        let mut out: Vec<CompareLine> = Vec::new();
        for offset in 0..count {
            let first = CivilDate::new(today.year - offset as i32, month, 1);
            let current = offset == 0;
            if current && today.month < month {
                continue;
            }
            let last = if current && today.month == month {
                today
            } else {
                clamped(first.year, month, 31)
            };
            let points = self.cumulative(first, last, last.day as i32, names, income);
            if points.is_empty() {
                continue;
            }
            let color = if current {
                COMPARE_CURRENT_COLOR
            } else {
                // Python counts from the first drawn line, so without the current
                // year the palette starts from its last color.
                let len = SERIES_COLORS.len();
                SERIES_COLORS[(out.len() + len - 1) % len]
            };
            out.push(CompareLine {
                label: month_label(first, current),
                color,
                current,
                points,
            });
        }
        out
    }

    pub fn compare_last_years(
        &self,
        count: usize,
        start: YearStart,
        names: &HashSet<String>,
        income: bool,
        today: CivilDate,
    ) -> Vec<CompareLine> {
        let current = start.containing(today);
        (0..count)
            .map(|index| {
                let first = start.shifted(current, -(index as i32));
                let last = if index == 0 { today } else { start.end(first) };
                CompareLine {
                    label: start.label(first, index == 0),
                    color: compare_color(index),
                    current: index == 0,
                    points: self.cumulative(
                        first,
                        last,
                        days_between(first, last) + 1,
                        names,
                        income,
                    ),
                }
            })
            .collect()
    }

    /// Totals per period of the last `count` years; x is the period number.
    pub fn flow_by_years(
        &self,
        count: usize,
        start: YearStart,
        names: &HashSet<String>,
        income: bool,
        period: Period,
        today: CivilDate,
    ) -> Vec<CompareLine> {
        let current = start.containing(today);
        (0..count)
            .map(|index| {
                let first = start.shifted(current, -(index as i32));
                let last = if index == 0 { today } else { start.end(first) };
                let totals =
                    self.flow(&first.format(), &last.format(), period, names, Some(income));
                CompareLine {
                    label: start.label(first, index == 0),
                    color: compare_color(index),
                    current: index == 0,
                    points: (1..)
                        .zip(totals)
                        .map(|(x, (_, value))| (x, value))
                        .collect(),
                }
            })
            .collect()
    }

    /// Month name of each period number of a comparison year that ends today.
    pub fn month_names_by_index(start: YearStart, today: CivilDate) -> Vec<String> {
        let first = start.containing(today);
        period_ends(&first.format(), &start.end(first).format(), Period::Months)
            .iter()
            .filter_map(|end| CivilDate::parse(end))
            .map(|date| MONTHS_FULL[date.month as usize - 1].to_string())
            .collect()
    }

    /// Total per period, zero for periods without transactions.
    pub fn flow(
        &self,
        from: &str,
        to: &str,
        period: Period,
        names: &HashSet<String>,
        income: Option<bool>,
    ) -> Vec<(String, f64)> {
        let ends = period_ends(from, to, period);
        let mut totals = vec![0.0; ends.len()];
        for tx in self.matching(names, income) {
            if let Some(index) = bucket_index(&ends, from, &tx.date) {
                totals[index] += tx.amount;
            }
        }
        ends.into_iter().zip(totals).collect()
    }

    /// Income minus expense per period, over all categories.
    pub fn net_flow(&self, from: &str, to: &str, period: Period) -> Vec<(String, f64)> {
        let ends = period_ends(from, to, period);
        let mut totals = vec![0.0; ends.len()];
        for tx in &self.txs {
            if let Some(index) = bucket_index(&ends, from, &tx.date) {
                totals[index] += if tx.income { tx.amount } else { -tx.amount };
            }
        }
        ends.into_iter().zip(totals).collect()
    }

    /// Period ends and, per category, one amount per period. The largest category goes first.
    pub fn expense_share(
        &self,
        from: &str,
        to: &str,
        period: Period,
        names: &HashSet<String>,
    ) -> (Vec<String>, Vec<(String, Vec<f64>)>) {
        let ends = period_ends(from, to, period);
        let mut by_name: HashMap<&str, Vec<f64>> = HashMap::new();
        for tx in self.matching(names, Some(false)) {
            if let Some(index) = bucket_index(&ends, from, &tx.date) {
                by_name
                    .entry(&tx.category)
                    .or_insert_with(|| vec![0.0; ends.len()])[index] += tx.amount;
            }
        }
        let mut ranked: Vec<(String, f64, Vec<f64>)> = by_name
            .into_iter()
            .map(|(name, values)| (name.to_string(), values.iter().sum(), values))
            .filter(|(_, total, _)| *total > 0.0)
            .collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        if ranked.is_empty() {
            return (Vec::new(), Vec::new());
        }
        if ranked.len() > SHARE_MAX_CATEGORIES {
            let rest = ranked.split_off(SHARE_MAX_CATEGORIES - 1);
            let mut other = vec![0.0; ends.len()];
            for (_, _, values) in &rest {
                for (total, value) in other.iter_mut().zip(values) {
                    *total += value;
                }
            }
            ranked.push((SHARE_OTHER.into(), 0.0, other));
        }
        (
            ends,
            ranked
                .into_iter()
                .map(|(name, _, values)| (name, values))
                .collect(),
        )
    }

    /// `(label, average per month, income of the year)` from the first year with data.
    pub fn average_salary(&self, start: YearStart, today: CivilDate) -> Vec<(String, f64, f64)> {
        let Some(earliest) = self
            .txs
            .iter()
            .map(|tx| tx.date.as_str())
            .min()
            .and_then(CivilDate::parse)
        else {
            return Vec::new();
        };
        let first_start = start.containing(earliest);
        let current = start.containing(today);
        (0..=current.year - first_start.year)
            .map(|offset| {
                let year_start = start.shifted(first_start, offset);
                let from = if offset == 0 { earliest } else { year_start };
                let year_end = start.end(year_start);
                let to = if days_between(today, year_end) > 0 {
                    today
                } else {
                    year_end
                };
                let (from_text, to_text) = (from.format(), to.format());
                let income: f64 = self
                    .txs
                    .iter()
                    .filter(|tx| tx.income && tx.date >= from_text && tx.date <= to_text)
                    .map(|tx| tx.amount)
                    .sum();
                (
                    start.label(year_start, year_start == current),
                    income / fractional_months(from, to),
                    income,
                )
            })
            .collect()
    }

    /// Expenses per day.
    pub fn daily_expenses(&self) -> HashMap<String, f64> {
        let mut out = HashMap::new();
        for tx in self.txs.iter().filter(|tx| !tx.income) {
            *out.entry(tx.date.clone()).or_insert(0.0) += tx.amount;
        }
        out
    }

    /// Loss of an exchange in the default currency, by the rate of `date` or of today.
    pub fn exchange_loss(&self, row: &LedgerExchange, date: Option<&str>, today: &str) -> f64 {
        let mut rate = self
            .book
            .rate(row.from_id, row.to_id, Some(date.unwrap_or(today)));
        if rate == 1.0 && date.is_none() {
            rate = self.book.rate(row.from_id, row.to_id, None);
        }
        let from_sub = self.subdivision(row.from_id);
        let loss = exchange_loss_in_source(
            minor_to_major(row.from_minor, from_sub),
            minor_to_major(row.to_minor, self.subdivision(row.to_id)),
            rate,
            minor_to_major(row.fee_minor, from_sub),
        );
        self.convert_plain(loss, row.from_id, today)
    }

    /// Convert to the default currency with the rate of that day only.
    fn convert_plain(&self, amount: f64, from: i64, date: &str) -> f64 {
        if from == self.default_id {
            return amount;
        }
        let rate = self.book.rate(from, self.default_id, Some(date));
        if rate == 0.0 {
            amount
        } else {
            amount * rate
        }
    }

    /// What the exchanges add to the accounting total: historical and latest rates.
    pub fn exchange_totals(&self, today: &str) -> (f64, f64) {
        let mut historical = 0.0;
        let mut latest = 0.0;
        for row in &self.exchanges {
            let fee = minor_to_major(row.fee_minor, self.subdivision(row.from_id));
            historical += self.exchange_loss(row, Some(&row.date), today)
                - self.convert_plain(fee, row.from_id, &row.date);
            latest += self.exchange_loss(row, None, today)
                - self
                    .book
                    .convert(fee, row.from_id, self.default_id, Some(today));
        }
        (historical, latest)
    }

    /// Journal and account totals per currency, in minor units of that currency.
    pub fn reconcile(&self, accounts: &[(i64, i64)]) -> Vec<CurrencyCheck> {
        let mut journal: BTreeMap<i64, (i64, i64)> = BTreeMap::new();
        for tx in &self.txs {
            journal.entry(tx.currency_id).or_default().0 +=
                if tx.income { tx.minor } else { -tx.minor };
        }
        for row in &self.exchanges {
            journal.entry(row.from_id).or_default().0 -= row.from_minor + row.fee_minor;
            journal.entry(row.to_id).or_default().0 += row.to_minor;
        }
        for (currency_id, minor) in accounts {
            journal.entry(*currency_id).or_default().1 += minor;
        }
        journal
            .into_iter()
            .map(
                |(currency_id, (journal_minor, accounts_minor))| CurrencyCheck {
                    currency_id,
                    journal_minor,
                    accounts_minor,
                },
            )
            .collect()
    }
}

/// Newest revision expenses that cover a positive difference, and what is left over.
pub fn plan_net_revisions(rows: &[(i64, i64)], diff_minor: i64) -> Option<(Vec<i64>, i64)> {
    if diff_minor <= 0 {
        return None;
    }
    let mut ids = Vec::new();
    let mut total = 0;
    for (id, minor) in rows {
        ids.push(*id);
        total += minor;
        if total >= diff_minor {
            return Some((ids, total - diff_minor));
        }
    }
    None
}

fn month_label(first: CivilDate, current: bool) -> String {
    format!(
        "{} {}{}",
        MONTHS_FULL[first.month as usize - 1],
        first.year,
        if current { " (Current)" } else { "" }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tx(id: i64, date: &str, minor: i64, category: &str, income: bool) -> LedgerTx {
        LedgerTx {
            id,
            date: date.into(),
            minor,
            currency_id: 1,
            category: category.into(),
            income,
            amount: minor as f64 / 100.0,
        }
    }

    fn names(list: &[&str]) -> HashSet<String> {
        list.iter().map(|name| (*name).to_string()).collect()
    }

    fn book() -> RateBook {
        RateBook {
            usd_id: Some(2),
            rates: HashMap::from([(
                1,
                vec![("2026-01-01".into(), 0.01), ("2026-02-01".into(), 0.02)],
            )]),
        }
    }

    #[test]
    fn rates_go_through_usd() {
        let book = book();
        assert_eq!(book.rate(1, 2, Some("2026-01-15")), 0.01);
        assert_eq!(book.rate(2, 1, Some("2026-02-15")), 50.0);
        // Before the first rate: 1.0, and conversion falls back to the newest rate.
        assert_eq!(book.rate(1, 2, Some("2025-01-01")), 1.0);
        assert_eq!(book.convert(100.0, 1, 2, Some("2025-01-01")), 2.0);
    }

    #[test]
    fn period_ends_keep_partial_and_empty_periods() {
        assert_eq!(
            period_ends("2026-01-15", "2026-03-10", Period::Months),
            ["2026-01-31", "2026-02-28", "2026-03-10"]
        );
        assert_eq!(
            period_ends("2024-05-01", "2025-12-31", Period::Years),
            ["2024-12-31", "2025-12-31"]
        );
        assert!(period_ends("2026-02-01", "2026-01-01", Period::Days).is_empty());
    }

    #[test]
    fn balance_uses_exchanges_and_rate_of_the_day() {
        let ledger = Ledger {
            txs: vec![tx(1, "2026-01-05", 100_000, "Salary", true)],
            exchanges: vec![LedgerExchange {
                date: "2026-01-20".into(),
                from_id: 1,
                to_id: 2,
                from_minor: 50_000,
                to_minor: 500,
                fee_minor: 0,
            }],
            book: book(),
            default_id: 1,
            subdivisions: HashMap::new(),
        };
        let ends = ["2026-01-10".to_string(), "2026-02-10".to_string()];
        let series = ledger.balance_series(&ends);
        assert_eq!(series[0].1, 1000.0);
        // 500 left plus 5 USD at 50 per USD.
        assert_eq!(series[1].1, 750.0);
    }

    #[test]
    fn compare_months_extend_to_the_last_day() {
        let ledger = Ledger {
            txs: vec![
                tx(1, "2026-02-03", 100, "Food", false),
                tx(2, "2026-02-03", 200, "Food", false),
                tx(3, "2026-03-02", 500, "Food", false),
            ],
            ..Ledger::default()
        };
        let lines =
            ledger.compare_last_months(2, &names(&["Food"]), false, CivilDate::new(2026, 3, 10));
        assert_eq!(lines[0].label, "March 2026 (Current)");
        assert_eq!(lines[0].points, [(2, 5.0), (10, 5.0)]);
        assert_eq!(lines[1].points, [(3, 1.0), (3, 3.0), (28, 3.0)]);
    }

    #[test]
    fn school_year_labels_and_average_salary() {
        let start = YearStart { month: 9, day: 1 };
        let ledger = Ledger {
            txs: vec![
                tx(1, "2025-08-16", 160_000, "Salary", true),
                tx(2, "2025-09-10", 200_000, "Salary", true),
            ],
            ..Ledger::default()
        };
        let rows = ledger.average_salary(start, CivilDate::new(2025, 10, 31));
        assert_eq!(rows[0].0, "2024/25");
        assert!((rows[0].1 - 1600.0 / (16.0 / 31.0)).abs() < 1e-9);
        assert_eq!(rows[1], ("2025/26 (Current)".into(), 1000.0, 2000.0));
    }

    #[test]
    fn expense_share_folds_the_tail() {
        let ledger = Ledger {
            txs: (0..14)
                .map(|index| {
                    tx(
                        index,
                        "2026-01-05",
                        100 * (20 - index),
                        &format!("C{index:02}"),
                        false,
                    )
                })
                .collect(),
            ..Ledger::default()
        };
        let all: HashSet<String> = (0..14).map(|index| format!("C{index:02}")).collect();
        let (ends, stacks) = ledger.expense_share("2026-01-01", "2026-01-31", Period::Months, &all);
        assert_eq!(ends.len(), 1);
        assert_eq!(stacks.len(), 12);
        assert_eq!(stacks[0], ("C00".into(), vec![20.0]));
        assert_eq!(stacks[11], ("Other".into(), vec![9.0 + 8.0 + 7.0]));
    }

    #[test]
    fn net_revisions_stop_when_the_difference_is_covered() {
        assert_eq!(
            plan_net_revisions(&[(9, 100), (8, 50), (7, 10)], 120),
            Some((vec![9, 8], 30))
        );
        assert_eq!(plan_net_revisions(&[(9, 100)], 120), None);
        assert_eq!(plan_net_revisions(&[(9, 100)], -1), None);
    }

    #[test]
    fn reconcile_counts_fee_in_the_source_currency() {
        let ledger = Ledger {
            txs: vec![tx(1, "2026-01-05", 1000, "Salary", true)],
            exchanges: vec![LedgerExchange {
                date: "2026-01-06".into(),
                from_id: 1,
                to_id: 2,
                from_minor: 300,
                to_minor: 3,
                fee_minor: 10,
            }],
            ..Ledger::default()
        };
        let checks = ledger.reconcile(&[(1, 700), (2, 3)]);
        assert_eq!(checks[0].journal_minor, 690);
        assert_eq!(checks[0].diff_minor(), 10);
        assert_eq!(checks[1].diff_minor(), 0);
    }
}
