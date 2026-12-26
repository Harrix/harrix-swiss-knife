//! Data of the exercise and weight charts, ready to draw.

use std::collections::BTreeMap;

use super::plan::number;
use crate::finance::plot::{sparse_indexes, LabelPoints, Level, LinePlot, PlotLine, PlotPoint};
use crate::finance::MONTHS_FULL;
use crate::soft_calendar::{days_in_month, CivilDate};

/// Current period of the comparison charts.
const CURRENT: u32 = 0xDC_26_26;
const OTHERS: [u32; 11] = [
    0x3A_78_BC, 0x4C_AF_50, 0xC4_9A_2A, 0x8E_6B_B5, 0x03_83_87, 0xE6_7E_22, 0x7F_8C_8D, 0xD8_1B_9C,
    0x6D_4C_41, 0x2E_C4_B6, 0x5C_6B_C0,
];
pub const BLUE: u32 = 0x3A_78_BC;
pub const GREEN: u32 = 0x2E_9E_44;
pub const ORANGE: u32 = 0xF0_8C_00;
/// Dates on the weight level are at least this far apart.
const LEVEL_GAP_DAYS: f64 = 30.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Period {
    Days,
    Months,
    Years,
}

impl Period {
    pub const NAMES: [&'static str; 3] = ["Days", "Months", "Years"];

    pub fn from_index(index: usize) -> Self {
        [Self::Days, Self::Months, Self::Years][index.min(2)]
    }

    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }

    fn start(self, date: CivilDate) -> CivilDate {
        match self {
            Self::Days => date,
            Self::Months => CivilDate::new(date.year, date.month, 1),
            Self::Years => CivilDate::new(date.year, 1, 1),
        }
    }

    fn next(self, date: CivilDate) -> CivilDate {
        match self {
            Self::Days => date.add_days(1),
            Self::Months => date.add_months(1),
            Self::Years => date.add_months(12),
        }
    }

    fn text(self, date: CivilDate) -> String {
        let text = date.format();
        match self {
            Self::Days => text,
            Self::Months => text[..7].to_string(),
            Self::Years => text[..4].to_string(),
        }
    }
}

fn day(text: &str) -> Option<CivilDate> {
    CivilDate::parse(text.get(..10).unwrap_or(text))
}

fn x_of(date: CivilDate) -> f64 {
    f64::from(date.day_number())
}

/// Total or the best value of every period, with zeros for the periods without sets.
pub fn by_period(rows: &[(String, f64)], period: Period, best: bool) -> Vec<(CivilDate, f64)> {
    let mut groups: BTreeMap<i32, f64> = BTreeMap::new();
    for (date, value) in rows {
        let Some(date) = day(date) else { continue };
        let total = groups.entry(period.start(date).day_number()).or_insert(0.);
        *total = if best {
            total.max(*value)
        } else {
            *total + value
        };
    }
    let (Some(first), Some(last)) = (groups.keys().next(), groups.keys().next_back()) else {
        return Vec::new();
    };
    let last = *last;
    let mut date = CivilDate::from_day_number(*first);
    let mut points = Vec::new();
    while date.day_number() <= last {
        let value = groups.get(&date.day_number()).copied().unwrap_or(0.);
        points.push((date, value));
        date = period.next(date);
    }
    points
}

/// Texts of a chart with one line.
pub struct LineText<'a> {
    pub title: String,
    pub y_title: String,
    pub color: u32,
    /// After every number: " kg".
    pub unit: &'a str,
    pub decimals: usize,
    pub with_total: bool,
}

fn shown(value: f64, decimals: usize) -> String {
    if decimals == 0 {
        number((value * 10.).round() / 10.)
    } else {
        format!("{value:.decimals$}")
    }
}

/// Titles under the days: the points themselves when there are few, else round dates.
fn date_ticks(points: &[(CivilDate, f64)], period: Period) -> Vec<(f64, String)> {
    const MAX: usize = 12;
    let (Some((first, _)), Some((last, _))) = (points.first(), points.last()) else {
        return Vec::new();
    };
    if period != Period::Days || points.len() <= MAX {
        return sparse_indexes(points.len())
            .into_iter()
            .map(|index| (x_of(points[index].0), period.text(points[index].0)))
            .collect();
    }
    let days = last.day_number() - first.day_number();
    let months = [1, 2, 3, 6, 12, 24, 60, 120];
    let Some(step) = months
        .into_iter()
        .find(|step| days / (step * 30) < MAX as i32)
    else {
        return Vec::new();
    };
    if days <= 90 {
        let step = (days / MAX as i32 + 1).max(1);
        return (0..=days / step)
            .map(|index| first.add_days(index * step))
            .map(|date| (x_of(date), date.format()))
            .collect();
    }
    let start = first.year * 12 + first.month as i32 - 1;
    let end = last.year * 12 + last.month as i32 - 1;
    (start.div_euclid(step) * step..=end)
        .step_by(step as usize)
        .map(|month| CivilDate::new(month.div_euclid(12), month.rem_euclid(12) as u32 + 1, 1))
        .filter(|date| date.day_number() >= first.day_number())
        .map(|date| {
            let kind = if step < 12 {
                Period::Months
            } else {
                Period::Years
            };
            (x_of(date), kind.text(date))
        })
        .collect()
}

pub fn period_plot(points: &[(CivilDate, f64)], period: Period, text: LineText) -> LinePlot {
    let show = |value: f64| format!("{}{}", shown(value, text.decimals), text.unit);
    // As Python: periods without sets do not lower the average.
    let values = points.iter().map(|(_, value)| *value);
    let values: Vec<f64> = values.filter(|value| *value != 0.).collect();
    let total: f64 = values.iter().sum();
    let average = total / values.len().max(1) as f64;
    let mut caption = format!(
        "Min: {} | Max: {} | Avg: {}{}",
        show(values.iter().copied().fold(f64::MAX, f64::min)),
        show(values.iter().copied().fold(f64::MIN, f64::max)),
        format_args!("{average:.1}"),
        text.unit,
    );
    if text.with_total {
        caption.push_str(&format!(" | Total: {}", show(total)));
    }
    LinePlot {
        x_title: "Date".into(),
        divisor: 1.,
        x_ticks: date_ticks(points, period),
        zero_line: false,
        level: None,
        legend: false,
        lines: vec![PlotLine {
            label: text.title.clone(),
            color: text.color,
            width: 2.,
            dashed: false,
            negative: None,
            labels: LabelPoints::Extrema,
            points: points
                .iter()
                .map(|(date, value)| PlotPoint {
                    x: x_of(*date),
                    y: *value,
                    text: shown(*value, text.decimals),
                    tip: format!("{}: {}", period.text(*date), show(*value)),
                })
                .collect(),
        }],
        caption: vec![caption],
        title: text.title,
        y_title: text.y_title,
    }
}

/// One month of a comparison chart.
#[derive(Clone, Debug, PartialEq)]
pub struct MonthSpan {
    pub label: String,
    pub first: CivilDate,
    /// The month is not over, so its line ends today.
    pub current: bool,
}

impl MonthSpan {
    fn new(date: CivilDate, today: CivilDate) -> Self {
        Self {
            label: format!("{} {}", MONTHS_FULL[date.month as usize - 1], date.year),
            first: CivilDate::new(date.year, date.month, 1),
            current: (date.year, date.month) == (today.year, today.month),
        }
    }

    pub fn last(&self) -> CivilDate {
        let (year, month) = (self.first.year, self.first.month);
        CivilDate::new(year, month, days_in_month(year, month))
    }
}

pub fn last_months(today: CivilDate, count: i64) -> Vec<MonthSpan> {
    (0..count.max(1) as i32)
        .map(|back| MonthSpan::new(today.add_months(-back), today))
        .collect()
}

pub fn same_months(today: CivilDate, month: u32, years: i64) -> Vec<MonthSpan> {
    (0..years.max(1) as i32)
        .map(|back| MonthSpan::new(CivilDate::new(today.year - back, month, 1), today))
        .collect()
}

/// Running total by days of the month, up to its end or to today.
pub fn cumulative(rows: &[(String, f64)], span: &MonthSpan, today: CivilDate) -> Vec<(u32, f64)> {
    let mut total = 0.;
    let mut points: Vec<(u32, f64)> = Vec::new();
    for (date, value) in rows {
        let Some(date) = day(date) else { continue };
        total += value;
        match points.last_mut() {
            Some(last) if last.0 == date.day => last.1 = total,
            _ => points.push((date.day, total)),
        }
    }
    let end = if span.current {
        today.day
    } else {
        span.last().day
    };
    if points.last().is_some_and(|last| last.0 < end) {
        points.push((end, total));
    }
    points
}

/// Last value of every day.
pub fn daily(rows: &[(String, f64)]) -> Vec<(u32, f64)> {
    let mut points: Vec<(u32, f64)> = Vec::new();
    for (date, value) in rows {
        let Some(date) = day(date) else { continue };
        match points.last_mut() {
            Some(last) if last.0 == date.day => last.1 = *value,
            _ => points.push((date.day, *value)),
        }
    }
    points
}

/// Months as lines over the days of a month; `None` when there is nothing to show.
/// Months without data are left out, and the current one is red and on top.
pub fn compare_plot(
    title: String,
    y_title: String,
    unit: &str,
    months: &[(MonthSpan, Vec<(u32, f64)>)],
) -> Option<LinePlot> {
    let mut others = OTHERS.iter().cycle();
    let lines: Vec<PlotLine> = months
        .iter()
        .filter(|(_, points)| !points.is_empty())
        .enumerate()
        .map(|(index, (span, points))| {
            let last = points.len() - 1;
            let main = span.current || (index == 0 && !months.iter().any(|(span, _)| span.current));
            PlotLine {
                label: span.label.clone(),
                color: if main {
                    CURRENT
                } else {
                    *others.next().unwrap_or(&BLUE)
                },
                width: if main { 3. } else { 1.5 },
                dashed: !main,
                negative: None,
                labels: LabelPoints::Last,
                points: points
                    .iter()
                    .enumerate()
                    .map(|(index, (day, value))| PlotPoint {
                        x: f64::from(*day),
                        y: *value,
                        text: if index == last {
                            format!("{}: {}", span.label, number(*value))
                        } else {
                            String::new()
                        },
                        tip: format!("{}, day {day}: {}{unit}", span.label, number(*value)),
                    })
                    .collect(),
            }
        })
        .collect();
    let days = |pick: fn(f64, f64) -> f64, start: f64| {
        lines
            .iter()
            .flat_map(|line| &line.points)
            .map(|point| point.x)
            .fold(start, pick)
    };
    let (first, last) = (days(f64::min, 31.), days(f64::max, 1.));
    (!lines.is_empty()).then(|| LinePlot {
        title,
        x_title: "Day of Month".into(),
        y_title,
        divisor: 1.,
        x_ticks: (1..=31)
            .step_by(2)
            .filter(|day| (first..=last).contains(&f64::from(*day)))
            .map(|day| (f64::from(day), day.to_string()))
            .collect(),
        zero_line: false,
        level: None,
        legend: true,
        lines,
        caption: Vec::new(),
    })
}

/// Weight by date with the current weight as a level and the dates it was met on.
pub fn weight_plot(rows: &[(String, f64)], period: Period, current: Option<f64>) -> LinePlot {
    let mut points: Vec<(CivilDate, f64)> = Vec::new();
    let mut groups: BTreeMap<i32, (f64, usize)> = BTreeMap::new();
    for (date, value) in rows {
        let Some(date) = day(date) else { continue };
        if period == Period::Days {
            points.push((date, *value));
        } else {
            let group = groups
                .entry(period.start(date).day_number())
                .or_insert((0., 0));
            *group = (group.0 + value, group.1 + 1);
        }
    }
    points.extend(groups.iter().map(|(start, (sum, count))| {
        let average = (sum / *count as f64 * 100.).round() / 100.;
        (CivilDate::from_day_number(*start), average)
    }));
    let mut plot = period_plot(
        &points,
        period,
        LineText {
            title: "Weight Progress".into(),
            y_title: "Weight (kg)".into(),
            color: BLUE,
            unit: "\u{a0}kg",
            decimals: 0,
            with_total: false,
        },
    );
    if let ([first, ..], [.., last]) = (points.as_slice(), points.as_slice()) {
        let change = last.1 - first.1;
        plot.caption[0].push_str(&format!(" | Change: {change:+.1}\u{a0}kg"));
    }
    plot.level = current.map(|level| Level {
        y: level,
        color: CURRENT,
        marks: crossings(&points, level),
    });
    plot
}

fn crossings(points: &[(CivilDate, f64)], level: f64) -> Vec<(f64, String)> {
    let mut marks: Vec<(f64, String)> = Vec::new();
    for pair in points.windows(2) {
        let [(from, a), (to, b)] = pair else { continue };
        let (a, b) = (a - level, b - level);
        if a * b > 0. || (a == 0. && b == 0.) {
            continue;
        }
        let part = if a == b { 0. } else { a / (a - b) };
        let x = x_of(*from) + (x_of(*to) - x_of(*from)) * part;
        if marks.last().is_some_and(|last| x - last.0 < LEVEL_GAP_DAYS) {
            continue;
        }
        marks.push((x, CivilDate::from_day_number(x.round() as i32).format()));
    }
    marks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_ranges_have_round_dates() {
        let days = |from: CivilDate, count: i32, step: i32| -> Vec<(CivilDate, f64)> {
            (0..count).map(|i| (from.add_days(i * step), 1.)).collect()
        };
        let texts = |points: &[(CivilDate, f64)]| -> Vec<String> {
            let ticks = date_ticks(points, Period::Days);
            ticks.into_iter().map(|(_, text)| text).collect()
        };
        let years = texts(&days(CivilDate::new(2016, 4, 24), 130, 30));
        assert_eq!(years.first().unwrap(), "2017");
        assert!((5..=12).contains(&years.len()));
        let months = texts(&days(CivilDate::new(2026, 1, 10), 100, 3));
        assert_eq!(months[0], "2026-02");
        let short = texts(&days(CivilDate::new(2026, 1, 1), 30, 1));
        assert_eq!(short[0], "2026-01-01");
        assert!(short.len() <= 12);
    }

    fn rows(items: &[(&str, f64)]) -> Vec<(String, f64)> {
        items.iter().map(|(d, v)| (d.to_string(), *v)).collect()
    }

    #[test]
    fn months_without_sets_are_zero() {
        let data = rows(&[("2026-01-05", 5.), ("2026-01-20", 7.), ("2026-03-01", 4.)]);
        let values = |best| -> Vec<f64> {
            by_period(&data, Period::Months, best)
                .iter()
                .map(|(_, value)| *value)
                .collect()
        };
        assert_eq!(values(false), [12., 0., 4.]);
        assert_eq!(values(true), [7., 0., 4.]);
        assert_eq!(by_period(&data, Period::Days, false).len(), 56);
    }

    #[test]
    fn running_total_goes_to_the_end_of_the_month() {
        let today = CivilDate::new(2026, 3, 20);
        let months = last_months(today, 2);
        let data = rows(&[("2026-02-03", 5.), ("2026-02-03", 5.), ("2026-02-10", 1.)]);
        assert_eq!(
            cumulative(&data, &months[1], today),
            [(3, 10.), (10, 11.), (28, 11.)]
        );
        assert_eq!(
            cumulative(&data, &months[0], today).last(),
            Some(&(20, 11.))
        );
        assert_eq!(months[1].label, "February 2026");
    }

    #[test]
    fn current_month_is_red_and_empty_months_are_skipped() {
        let today = CivilDate::new(2026, 3, 20);
        let months = last_months(today, 3);
        let data: Vec<_> = months
            .into_iter()
            .zip([vec![(1, 5.)], vec![], vec![(4, 2.), (28, 2.)]])
            .collect();
        let plot = compare_plot("t".into(), "y".into(), " kg", &data).unwrap();
        assert_eq!(plot.lines.len(), 2);
        assert!(plot.lines[0].color == CURRENT && !plot.lines[0].dashed);
        assert_eq!(plot.lines[0].points[0].text, "March 2026: 5");
        assert!(plot.lines[1].dashed);
        assert!(compare_plot("t".into(), "y".into(), "", &data[1..2]).is_none());
    }

    #[test]
    fn weight_level_has_dates_far_apart() {
        let data = rows(&[
            ("2026-01-01", 80.),
            ("2026-01-11", 90.),
            ("2026-01-13", 80.),
            ("2026-06-01", 90.),
        ]);
        let plot = weight_plot(&data, Period::Days, Some(85.));
        assert_eq!(plot.level.unwrap().marks.len(), 2);
        assert!(plot.caption[0].ends_with("Change: +10.0\u{a0}kg"));
    }
}
