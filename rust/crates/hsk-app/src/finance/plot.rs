//! Line, bar, and calendar charts of the Finance tracker.

use std::cell::Cell;
use std::collections::HashMap;

use gpui_kit::base::ElementExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::format::{format_amount_with_currency, with_currency};
use super::{hexa, px_f32, FinanceView, Palette};
use crate::habits::chrome::{metric_chip, MONTHS_SHORT};
use crate::identity_menu::{div, h_flex, v_flex, IdentityDiv};
use crate::soft_calendar::{days_in_month, weekday_mon0, CivilDate};

/// Charts on one page: Expense and Income comparisons are two.
pub const MAX_PLOTS: usize = 2;
const GUTTER: f32 = 62.;
/// Least space between two labels under the plot.
const X_LABEL_GAP: f32 = 8.;
const X_LABELS_H: f32 = 22.;
const MAX_X_TICKS: usize = 12;
const CHIP_H: f32 = 14.;
/// Lines with at most this many points show a marker at each of them.
const MARKER_LIMIT: usize = 60;
/// How close the pointer must be to a point to show its value.
const HOVER_RADIUS: f32 = 40.;
const HEAT_GAP: f32 = 3.;
/// Largest height of one calendar.
const HEAT_ROWS_H: f32 = 190.;
const HEAT_MONTH_GAP: f32 = 10.;
const HEAT_GUTTER: f32 = 32.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelMode {
    Auto,
    All,
    Off,
}

#[derive(Clone)]
pub struct PlotPoint {
    pub x: f64,
    pub y: f64,
    /// Text of the value label.
    pub text: String,
    /// Text of the hover box.
    pub tip: String,
}

/// Points of a line that get a value label.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LabelPoints {
    Extrema,
    Last,
    /// Points with a text.
    Marked,
}

#[derive(Clone)]
pub struct PlotLine {
    pub label: String,
    pub color: u32,
    pub width: f32,
    pub dashed: bool,
    /// Color of the part below zero, when it differs.
    pub negative: Option<u32>,
    pub labels: LabelPoints,
    pub points: Vec<PlotPoint>,
}

#[derive(Clone)]
pub struct LinePlot {
    pub title: String,
    pub x_title: String,
    pub y_title: String,
    /// Values on the y axis are divided by this.
    pub divisor: f64,
    pub x_ticks: Vec<(f64, String)>,
    pub zero_line: bool,
    pub legend: bool,
    pub lines: Vec<PlotLine>,
    /// Horizontal line over the whole width.
    pub level: Option<Level>,
    /// `Min | Max | Avg` lines under the chart.
    pub caption: Vec<String>,
}

#[derive(Clone)]
pub struct BarSeries {
    pub label: String,
    pub color: u32,
    pub values: Vec<f64>,
}

/// Line over the bars with its own scale at the right.
#[derive(Clone)]
pub struct BarLine {
    pub label: String,
    pub color: u32,
    pub values: Vec<f64>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BarLabels {
    None,
    /// Rounded value above each bar.
    Values,
    /// Share inside each segment and the total above the stack.
    Shares,
}

#[derive(Clone)]
pub struct BarPlot {
    pub title: String,
    pub x_title: String,
    pub y_title: String,
    pub divisor: f64,
    pub names: Vec<String>,
    pub tips: Vec<String>,
    pub series: Vec<BarSeries>,
    pub stacked: bool,
    pub labels: BarLabels,
    pub symbol: String,
    pub line: Option<BarLine>,
    pub caption: Vec<String>,
}

/// Heatmap of expenses. Several years are stacked, the newest first.
#[derive(Clone)]
pub struct HeatPlot {
    pub ranges: Vec<(CivilDate, CivilDate)>,
    pub cents: HashMap<String, i64>,
    pub bins: Vec<(i64, i64)>,
    pub symbol: String,
    pub metrics: Vec<(&'static str, String)>,
    pub weekly: Option<BarPlot>,
}

/// Pick a unit for the y axis: `mln` from a million, `k` from ten thousand.
pub fn axis_scale(max_abs: f64, noun: &str, symbol: &str) -> (f64, String) {
    if max_abs >= 1_000_000. {
        (1_000_000., format!("{noun}, mln {symbol}"))
    } else if max_abs >= 10_000. {
        (1_000., format!("{noun}, k {symbol}"))
    } else {
        (1., format!("{noun} ({symbol})"))
    }
}

/// `1,234.5`: two decimals without the trailing zeros.
pub fn trimmed(value: f64) -> String {
    let text = super::format::format_comma_amount(value);
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

/// At most `MAX_X_TICKS` positions, evenly spread, with the last one.
pub fn sparse_indexes(count: usize) -> Vec<usize> {
    if count == 0 {
        return Vec::new();
    }
    let step = count.div_ceil(MAX_X_TICKS);
    let mut out: Vec<usize> = (0..count).step_by(step).collect();
    let last = count - 1;
    match out.last() {
        // The last label replaces a neighbor it would overlap.
        Some(previous) if *previous != last => {
            if last - previous < step.div_ceil(2).max(1) {
                out.pop();
            }
            out.push(last);
        }
        _ => {}
    }
    out
}

/// Round values that cover the range: at least two, normally five to seven.
pub fn nice_ticks(min: f64, max: f64) -> Vec<f64> {
    let (min, max) = if max > min {
        (min, max)
    } else {
        let half = (max.abs() * 0.1).max(1.);
        (min - half, max + half)
    };
    let raw = (max - min) / 5.;
    let power = 10f64.powf(raw.log10().floor());
    let step = [1., 2., 5., 10.]
        .into_iter()
        .map(|part| part * power)
        .find(|step| *step >= raw)
        .unwrap_or(raw);
    let first = (min / step).floor() as i64;
    let last = (max / step).ceil() as i64;
    (first..=last.max(first + 1))
        .map(|tick| tick as f64 * step)
        .collect()
}

/// Points worth a label, the most important first: extrema and the last one, and with
/// `All` also local extrema and the other points.
fn label_order(values: &[f64], mode: LabelMode) -> Vec<usize> {
    if values.is_empty() || mode == LabelMode::Off {
        return Vec::new();
    }
    let last = values.len() - 1;
    let by = |better: fn(f64, f64) -> bool| {
        (1..values.len()).fold(0, |best, index| {
            if better(values[index], values[best]) {
                index
            } else {
                best
            }
        })
    };
    let mut out = vec![by(|a, b| a > b), by(|a, b| a < b), last];
    let mut seen = std::collections::HashSet::new();
    if mode == LabelMode::Auto {
        out.retain(|index| seen.insert(*index));
        return out;
    }
    let mut local: Vec<(usize, f64)> = (1..last)
        .filter(|index| {
            let (before, value, after) = (values[index - 1], values[*index], values[index + 1]);
            (value > before && value >= after) || (value < before && value <= after)
        })
        .map(|index| {
            let around = (values[index - 1] + values[index + 1]) / 2.;
            (index, (values[index] - around).abs())
        })
        .collect();
    local.sort_by(|a, b| b.1.total_cmp(&a.1));
    out.extend(local.into_iter().map(|(index, _)| index));
    out.extend(0..values.len());
    out.retain(|index| seen.insert(*index));
    out
}

pub fn stroke(
    window: &mut Window,
    points: &[Point<Pixels>],
    width: f32,
    dashed: bool,
    color: Hsla,
) {
    let [first, rest @ ..] = points else {
        return;
    };
    if rest.is_empty() {
        return;
    }
    let mut builder = PathBuilder::stroke(px(width));
    if dashed {
        builder = builder.dash_array(&[px(6.), px(4.)]);
    }
    builder.move_to(*first);
    for next in rest {
        builder.line_to(*next);
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Value labels already painted on a chart; a new one must not cover them.
struct Labels {
    placed: Vec<[f32; 4]>,
    /// Left, top, right, bottom of the plot.
    area: [f32; 4],
}

impl Labels {
    fn free(&self, rect: [f32; 4]) -> bool {
        self.placed.iter().all(|other| {
            rect[2] <= other[0] || rect[0] >= other[2] || rect[3] <= other[1] || rect[1] >= other[3]
        })
    }

    /// Paint `text` next to a point, at the first of `offsets` that is free.
    #[allow(clippy::too_many_arguments)]
    fn paint(
        &mut self,
        window: &mut Window,
        cx: &mut App,
        text: &str,
        x: f32,
        y: f32,
        offsets: &[f32],
        color: Hsla,
        back: Option<Hsla>,
    ) {
        let run = TextRun {
            len: text.len(),
            font: window.text_style().font(),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line = window
            .text_system()
            .shape_line(text.to_string().into(), px(10.), &[run], None);
        let width = px_f32(line.width);
        let [left, top, right, bottom] = self.area;
        let start = (x - width / 2.).clamp(left, (right - width).max(left));
        for offset in offsets {
            let up = y + offset;
            let rect = [start - 2., up, start + width + 2., up + CHIP_H];
            if up < top || rect[3] > bottom || !self.free(rect) {
                continue;
            }
            if let Some(back) = back {
                let area = Bounds::from_corners(
                    point(px(rect[0]), px(rect[1])),
                    point(px(rect[2]), px(rect[3])),
                );
                window.paint_quad(fill(area, back));
            }
            let _ = line.paint(
                point(px(start), px(up)),
                px(CHIP_H),
                gpui_kit::TextAlign::Left,
                None,
                window,
                cx,
            );
            self.placed.push(rect);
            return;
        }
    }
}

fn small(text: impl Into<SharedString>, color: Hsla) -> IdentityDiv {
    div()
        .text_xs()
        .text_color(color)
        .whitespace_nowrap()
        .child(text.into())
}

fn card(p: &Palette) -> IdentityDiv {
    v_flex()
        .w_full()
        .flex_1()
        .min_h(px(180.))
        .p_3()
        .rounded_lg()
        .border_1()
        .border_color(p.border)
        .bg(p.tile_bg)
        .gap_1()
}

fn heading(title: &str, p: &Palette) -> IdentityDiv {
    div()
        .w_full()
        .flex_shrink_0()
        .text_sm()
        .text_center()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text)
        .child(title.to_string())
}

fn legend<'a>(
    y_title: &str,
    items: impl Iterator<Item = (&'a str, u32)>,
    p: &Palette,
) -> IdentityDiv {
    h_flex()
        .w_full()
        .flex_shrink_0()
        .flex_wrap()
        .gap_x_3()
        .gap_y_1()
        .child(small(y_title.to_string(), p.text_secondary))
        .children(items.map(|(label, color)| {
            h_flex()
                .gap_1()
                .items_center()
                .child(
                    div()
                        .w(px(14.))
                        .h(px(3.))
                        .rounded_full()
                        .bg(hexa(color, 1.)),
                )
                .child(small(label.to_string(), p.text))
        }))
}

/// Labels of a vertical axis; `at` gives the place of a value from the top, 0 to 1.
fn y_axis(
    ticks: &[f64],
    divisor: f64,
    at: impl Fn(f64) -> f32,
    right: bool,
    color: Hsla,
) -> IdentityDiv {
    div()
        .relative()
        .w(px(GUTTER))
        .flex_shrink_0()
        .h_full()
        .children(ticks.iter().map(|tick| {
            h_flex()
                .absolute()
                .top(relative(at(*tick)))
                .mt(px(-8.))
                .left(px(if right { 8. } else { 0. }))
                .right(px(if right { 0. } else { 8. }))
                .h(px(16.))
                .items_center()
                .when(!right, |el| el.justify_end())
                .child(small(trimmed(tick / divisor), color))
        }))
}

/// Labels to show: every one, or every second, third and so on, so that they do not touch.
/// Counted from the last label, which is always there.
fn labels_that_fit(spans: &[(f32, f32)]) -> Vec<usize> {
    let every = |step: usize| (0..spans.len()).rev().step_by(step).collect::<Vec<_>>();
    (1..spans.len())
        .map(every)
        .find(|shown| {
            shown
                .windows(2)
                .all(|pair| spans[pair[1]].1 + X_LABEL_GAP <= spans[pair[0]].0)
        })
        .unwrap_or_else(|| every(spans.len().max(1)))
}

fn x_axis(ticks: Vec<(f32, String)>, right_gutter: bool, color: Hsla) -> IdentityDiv {
    let labels = canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let font = window.text_style().font();
            let lines: Vec<_> = ticks
                .iter()
                .map(|(x, label)| {
                    let run = TextRun {
                        len: label.len(),
                        font: font.clone(),
                        color,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let line = window.text_system().shape_line(
                        label.clone().into(),
                        px(12.),
                        &[run],
                        None,
                    );
                    let middle = px_f32(bounds.origin.x + bounds.size.width * *x);
                    (middle - px_f32(line.width) / 2., line)
                })
                .collect();
            let spans: Vec<_> = lines
                .iter()
                .map(|(left, line)| (*left, left + px_f32(line.width)))
                .collect();
            for index in labels_that_fit(&spans) {
                let (left, line) = &lines[index];
                let _ = line.paint(
                    point(px(*left), bounds.origin.y),
                    px(X_LABELS_H),
                    gpui_kit::TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }
        },
    )
    .size_full();
    h_flex()
        .w_full()
        .flex_shrink_0()
        .h(px(X_LABELS_H))
        .child(div().w(px(GUTTER)).flex_shrink_0())
        .child(div().flex_1().h_full().child(labels))
        .when(right_gutter, |el| {
            el.child(div().w(px(GUTTER)).flex_shrink_0())
        })
}

fn captions(lines: &[String], x_title: &str, p: &Palette) -> IdentityDiv {
    v_flex()
        .w_full()
        .flex_shrink_0()
        .items_center()
        .when(!x_title.is_empty(), |el| {
            el.child(small(x_title.to_string(), p.text_secondary))
        })
        .children(
            lines
                .iter()
                .map(|line| small(line.clone(), p.text_secondary)),
        )
}

/// Horizontal line with captions where a line of the chart crosses it.
#[derive(Clone)]
pub struct Level {
    pub y: f64,
    pub color: u32,
    pub marks: Vec<(f64, String)>,
}

/// View that shows line charts.
pub trait PlotHost: Sized + 'static {
    /// Point under the pointer: plot, line, and point.
    fn plot_hover(&mut self) -> &mut Option<(usize, usize, usize)>;
    fn plot_bounds(&self) -> &PlotBounds;
}

impl PlotHost for FinanceView {
    fn plot_hover(&mut self) -> &mut Option<(usize, usize, usize)> {
        &mut self.plot_hover
    }

    fn plot_bounds(&self) -> &PlotBounds {
        &self.charts.bounds
    }
}

/// Free space at the left and right of the plot, as a part of its width.
const SIDE: f64 = 0.02;

/// Line chart; `slot` is its number on the page and keeps the hovered point apart.
pub fn line_plot<V: PlotHost>(
    hover: Option<(usize, usize, usize)>,
    slot: usize,
    plot: &LinePlot,
    mode: LabelMode,
    p: &Palette,
    cx: &mut Context<V>,
) -> AnyElement {
    let range = |pick: fn(&PlotPoint) -> f64| {
        plot.lines
            .iter()
            .flat_map(|line| &line.points)
            .map(pick)
            .fold((f64::MAX, f64::MIN), |(lo, hi), value| {
                (lo.min(value), hi.max(value))
            })
    };
    let (x_min, x_max) = range(|point| point.x);
    let (mut y_min, mut y_max) = range(|point| point.y);
    if plot.zero_line {
        y_min = y_min.min(0.);
        y_max = y_max.max(0.);
    }
    let ticks = nice_ticks(y_min, y_max);
    let (lo, hi) = (ticks[0], ticks[ticks.len() - 1]);
    let y_at = move |value: f64| (1. - (value - lo) / (hi - lo)) as f32;
    let x_at = move |value: f64| {
        let part = if x_max > x_min {
            (value - x_min) / (x_max - x_min)
        } else {
            0.5
        };
        (SIDE + part * (1. - SIDE * 2.)) as f32
    };
    let grid: Vec<f32> = ticks.iter().map(|tick| y_at(*tick)).collect();
    let zero = plot.zero_line.then(|| y_at(0.));
    let lines = plot.lines.clone();
    let level = plot.level.clone();
    let (grid_color, muted) = (p.border, p.text_secondary);
    let back = if p.dark() {
        hexa(0x2A_2A_2A, 0.85)
    } else {
        hexa(0xFF_FF_FF, 0.85)
    };
    let paint = canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let spot = |x: f32, y: f32| {
                point(
                    bounds.origin.x + bounds.size.width * x,
                    bounds.origin.y + bounds.size.height * y,
                )
            };
            for y in &grid {
                stroke(window, &[spot(0., *y), spot(1., *y)], 1., false, grid_color);
            }
            if let Some(y) = zero {
                stroke(window, &[spot(0., y), spot(1., y)], 1.5, false, muted);
            }
            let spots: Vec<Vec<Point<Pixels>>> = lines
                .iter()
                .map(|line| {
                    let points = line.points.iter();
                    points
                        .map(|item| spot(x_at(item.x), y_at(item.y)))
                        .collect()
                })
                .collect();
            if let Some(level) = &level {
                let y = y_at(level.y);
                let color = hexa(level.color, 0.75);
                stroke(window, &[spot(0., y), spot(1., y)], 1.5, false, color);
            }
            // The first line is the current period: it goes on top.
            for (line, points) in lines.iter().zip(&spots).rev() {
                let color = hexa(line.color, 1.);
                let Some(negative) = line.negative else {
                    stroke(window, points, line.width, line.dashed, color);
                    continue;
                };
                let below = hexa(negative, 1.);
                for (pair, values) in points.windows(2).zip(line.points.windows(2)) {
                    let (a, b) = (values[0].y, values[1].y);
                    let paint = |value: f64| if value < 0. { below } else { color };
                    if (a < 0.) == (b < 0.) {
                        stroke(window, pair, line.width, false, paint(a));
                        continue;
                    }
                    let part = (a / (a - b)) as f32;
                    let cross = point(
                        pair[0].x + (pair[1].x - pair[0].x) * part,
                        pair[0].y + (pair[1].y - pair[0].y) * part,
                    );
                    stroke(window, &[pair[0], cross], line.width, false, paint(a));
                    stroke(window, &[cross, pair[1]], line.width, false, paint(b));
                }
            }
            for (line, points) in lines.iter().zip(&spots) {
                if points.len() > MARKER_LIMIT {
                    continue;
                }
                for (place, item) in points.iter().zip(&line.points) {
                    let color = match line.negative {
                        Some(negative) if item.y < 0. => negative,
                        _ => line.color,
                    };
                    let size = px(3.);
                    let area = Bounds::from_corners(
                        point(place.x - size, place.y - size),
                        point(place.x + size, place.y + size),
                    );
                    window.paint_quad(fill(area, hexa(color, 1.)).corner_radii(size));
                }
            }
            let mut labels = Labels {
                placed: Vec::new(),
                area: [
                    px_f32(bounds.origin.x),
                    px_f32(bounds.origin.y) - 8.,
                    px_f32(bounds.right()),
                    px_f32(bounds.bottom()),
                ],
            };
            for (x, text) in level.iter().flat_map(|level| &level.marks) {
                let at = spot(x_at(*x), y_at(level.as_ref().map_or(0., |level| level.y)));
                let color = hexa(level.as_ref().map_or(0, |level| level.color), 1.);
                let offsets = [6., -CHIP_H - 6., 22., -CHIP_H - 22.];
                labels.paint(
                    window,
                    cx,
                    text,
                    px_f32(at.x),
                    px_f32(at.y),
                    &offsets,
                    color,
                    Some(back),
                );
            }
            for (line, points) in lines.iter().zip(&spots) {
                let values: Vec<f64> = line.points.iter().map(|item| item.y).collect();
                let limit = if mode == LabelMode::All { 400 } else { 60 };
                let order = match line.labels {
                    LabelPoints::Extrema => label_order(&values, mode),
                    LabelPoints::Marked => {
                        let marked = |index: &usize| !line.points[*index].text.is_empty();
                        (0..values.len()).filter(marked).collect()
                    }
                    LabelPoints::Last if mode == LabelMode::Off => Vec::new(),
                    LabelPoints::Last => values.len().checked_sub(1).into_iter().collect(),
                };
                let offsets: &[f32] = match line.labels {
                    LabelPoints::Extrema => &[-CHIP_H - 6., 6.],
                    LabelPoints::Marked => &[-CHIP_H - 6., 6., -44., 26.],
                    LabelPoints::Last => &[-20., 6., -34., 20., -48., 34., -62., 48.],
                };
                for index in order.into_iter().take(limit) {
                    labels.paint(
                        window,
                        cx,
                        &line.points[index].text,
                        px_f32(points[index].x),
                        px_f32(points[index].y),
                        offsets,
                        hexa(line.color, 1.),
                        Some(back),
                    );
                }
            }
        },
    )
    .absolute()
    .size_full();
    let hovered = hover
        .filter(|(plot, _, _)| *plot == slot)
        .and_then(|(_, line, point)| {
            let line = plot.lines.get(line)?;
            Some((line, line.points.get(point)?))
        });
    let points: Vec<Vec<(f32, f32)>> = plot
        .lines
        .iter()
        .map(|line| {
            let points = line.points.iter();
            points.map(|item| (x_at(item.x), y_at(item.y))).collect()
        })
        .collect();
    let entity = cx.entity();
    let tip = hovered.map(|(line, item)| {
        let (x, y) = (x_at(item.x), y_at(item.y));

        let marker = div()
            .absolute()
            .left(relative(x))
            .top(relative(y))
            .ml(px(-5.))
            .mt(px(-5.))
            .size(px(10.))
            .rounded_full()
            .border_2()
            .border_color(p.text)
            .bg(hexa(line.color, 1.));
        let text = div()
            .absolute()
            .map(|el| {
                if x > 0.6 {
                    el.right(relative(1. - x)).mr(px(12.))
                } else {
                    el.left(relative(x)).ml(px(12.))
                }
            })
            .map(|el| {
                if y > 0.7 {
                    el.bottom(relative(1. - y)).mb(px(6.))
                } else {
                    el.top(relative(y)).mt(px(6.))
                }
            })
            .px_2()
            .py_1()
            .rounded(px(4.))
            .border_1()
            .border_color(p.border)
            .bg(crate::caption_chrome::popup_fill(p.dark()))
            .shadow_md()
            .child(small(item.tip.clone(), p.text));
        div().absolute().size_full().child(marker).child(text)
    });
    card(p)
        .child(heading(&plot.title, p))
        .child(legend(
            &plot.y_title,
            plot.lines
                .iter()
                .filter(|_| plot.legend)
                .map(|line| (line.label.as_str(), line.color)),
            p,
        ))
        .child(
            h_flex()
                .w_full()
                .flex_1()
                .min_h_0()
                .items_stretch()
                .pt_3()
                .pb_1()
                .child(y_axis(&ticks, plot.divisor, y_at, false, muted))
                .child(
                    div()
                        .id(("fin-plot", slot))
                        .relative()
                        .flex_1()
                        .h_full()
                        .on_prepaint(move |bounds, _, cx| {
                            entity.update(cx, |this: &mut V, _| {
                                this.plot_bounds()[slot].set(Some(bounds));
                            });
                        })
                        .on_mouse_move(cx.listener(
                            move |this: &mut V, event: &MouseMoveEvent, _, cx| {
                                let Some(bounds) = this.plot_bounds()[slot].get() else {
                                    return;
                                };
                                let found = nearest_point(&points, bounds, event.position)
                                    .map(|(line, point)| (slot, line, point));
                                if *this.plot_hover() != found {
                                    *this.plot_hover() = found;
                                    cx.notify();
                                }
                            },
                        ))
                        .on_hover(cx.listener(|this: &mut V, inside: &bool, _, cx| {
                            if !inside && this.plot_hover().take().is_some() {
                                cx.notify();
                            }
                        }))
                        .child(paint)
                        .children(tip),
                ),
        )
        .child(x_axis(
            plot.x_ticks
                .iter()
                .map(|(x, label)| (x_at(*x), label.clone()))
                .collect(),
            false,
            muted,
        ))
        .child(captions(&plot.caption, &plot.x_title, p))
        .into_any_element()
}

/// Line and point under the pointer.
fn nearest_point(
    lines: &[Vec<(f32, f32)>],
    bounds: Bounds<Pixels>,
    at: Point<Pixels>,
) -> Option<(usize, usize)> {
    let (width, height) = (px_f32(bounds.size.width), px_f32(bounds.size.height));
    let x = px_f32(at.x - bounds.origin.x);
    let y = px_f32(at.y - bounds.origin.y);
    let mut best = None;
    let mut best_distance = HOVER_RADIUS * HOVER_RADIUS;
    for (line, points) in lines.iter().enumerate() {
        for (index, (part_x, part_y)) in points.iter().enumerate() {
            let (dx, dy) = (part_x * width - x, part_y * height - y);
            let distance = dx * dx + dy * dy;
            if distance < best_distance {
                best_distance = distance;
                best = Some((line, index));
            }
        }
    }
    best
}

pub(super) fn bar_plot(
    id: &'static str,
    plot: &BarPlot,
    mode: LabelMode,
    p: &Palette,
) -> AnyElement {
    let count = plot.names.len().max(1);
    let totals: Vec<f64> = (0..plot.names.len())
        .map(|slot| {
            let values = plot.series.iter().map(|row| row.values[slot]);
            if plot.stacked {
                values.sum()
            } else {
                values.fold(0., f64::max)
            }
        })
        .collect();
    let top = totals.iter().copied().fold(0., f64::max);
    let ticks = nice_ticks(0., if top > 0. { top } else { 1. });
    let hi = ticks[ticks.len() - 1];
    let y_at = move |value: f64| (1. - value / hi) as f32;
    let line_ticks = plot.line.as_ref().map(|line| {
        let top = line.values.iter().copied().fold(0., f64::max);
        nice_ticks(0., if top > 0. { top } else { 1. })
    });
    let line_hi = line_ticks.as_ref().map_or(1., |list| list[list.len() - 1]);
    let grid: Vec<f32> = ticks.iter().map(|tick| y_at(*tick)).collect();
    let (grid_color, ink) = (p.border, p.text);
    let model = plot.clone();
    let paint = canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let (left, up) = (px_f32(bounds.origin.x), px_f32(bounds.origin.y));
            let (width, height) = (px_f32(bounds.size.width), px_f32(bounds.size.height));
            let y_px = |value: f64| up + height * y_at(value);
            for y in &grid {
                let y = px(up + height * y);
                let ends = [point(px(left), y), point(px(left + width), y)];
                stroke(window, &ends, 1., false, grid_color);
            }
            let slot_w = width / count as f32;
            let groups = if model.stacked {
                1
            } else {
                model.series.len().max(1)
            };
            let bar_w = (slot_w * 0.76 / groups as f32).max(1.);
            let mut labels = Labels {
                placed: Vec::new(),
                area: [left, up - 16., left + width, up + height],
            };
            for slot in 0..model.names.len() {
                let start = left + slot_w * (slot as f32 + 0.12);
                let mut base = 0.;
                for (index, series) in model.series.iter().enumerate() {
                    let value = series.values[slot];
                    if value <= 0. {
                        continue;
                    }
                    let x = if model.stacked {
                        start
                    } else {
                        start + bar_w * index as f32
                    };
                    let (from, to) = (y_px(base), y_px(base + value));
                    let area =
                        Bounds::from_corners(point(px(x), px(to)), point(px(x + bar_w), px(from)));
                    window.paint_quad(fill(area, hexa(series.color, 1.)));
                    let middle = x + bar_w / 2.;
                    if mode != LabelMode::Off {
                        match model.labels {
                            BarLabels::None => {}
                            BarLabels::Values => labels.paint(
                                window,
                                cx,
                                &super::format::format_comma_whole(value),
                                middle,
                                to,
                                &[-CHIP_H - 1., -CHIP_H * 2. - 1.],
                                ink,
                                None,
                            ),
                            BarLabels::Shares => {
                                let percent = 100. * value / totals[slot];
                                let fits = from - to >= 12. && bar_w >= 30.;
                                if fits && (mode == LabelMode::All || percent >= 8.) {
                                    labels.paint(
                                        window,
                                        cx,
                                        &format!("{percent:.1}%"),
                                        middle,
                                        (from + to) / 2.,
                                        &[-CHIP_H / 2.],
                                        hexa(0x1A_1A_1A, 1.),
                                        None,
                                    );
                                }
                            }
                        }
                    }
                    if model.stacked {
                        base += value;
                    }
                }
                if model.labels == BarLabels::Shares && mode != LabelMode::Off && base > 0. {
                    let text =
                        with_currency(&super::format::format_comma_whole(base), &model.symbol);
                    labels.paint(
                        window,
                        cx,
                        &text,
                        start + bar_w / 2.,
                        y_px(base),
                        &[-CHIP_H - 1., -CHIP_H * 2. - 1.],
                        ink,
                        None,
                    );
                }
            }
            if let Some(line) = &model.line {
                let points: Vec<_> = line
                    .values
                    .iter()
                    .enumerate()
                    .map(|(slot, value)| {
                        point(
                            px(left + slot_w * (slot as f32 + 0.5)),
                            px(up + height * (1. - value / line_hi) as f32),
                        )
                    })
                    .collect();
                stroke(window, &points, 2., false, hexa(line.color, 1.));
            }
        },
    )
    .absolute()
    .size_full();
    let part = 1. / count as f32;
    let tips = plot.tips.iter().enumerate().map(|(slot, tip)| {
        div()
            .id((id, slot))
            .absolute()
            .top_0()
            .h_full()
            .left(relative(part * slot as f32))
            .w(relative(part))
            .tooltip(crate::tooltip::hover(tip.clone()))
    });
    let x_ticks = sparse_indexes(plot.names.len())
        .into_iter()
        .map(|slot| (part * (slot as f32 + 0.5), plot.names[slot].clone()))
        .collect();
    let line_label = plot
        .line
        .iter()
        .map(|line| (line.label.as_str(), line.color));
    let bars = plot
        .series
        .iter()
        .map(|row| (row.label.as_str(), row.color));
    card(p)
        .child(heading(&plot.title, p))
        .child(legend(&plot.y_title, bars.chain(line_label), p))
        .child(
            h_flex()
                .w_full()
                .flex_1()
                .min_h_0()
                .items_stretch()
                .pt(px(18.))
                .pb_1()
                .child(y_axis(&ticks, plot.divisor, y_at, false, p.text_secondary))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .h_full()
                        .child(paint)
                        .children(tips),
                )
                .children(line_ticks.map(|list| {
                    y_axis(
                        &list,
                        plot.divisor,
                        move |value| (1. - value / line_hi) as f32,
                        true,
                        p.text_secondary,
                    )
                })),
        )
        .child(x_axis(x_ticks, plot.line.is_some(), p.text_secondary))
        .child(captions(&plot.caption, &plot.x_title, p))
        .into_any_element()
}

/// Weekday with Sunday as 0.
fn weekday(date: CivilDate) -> u32 {
    (weekday_mon0(date) + 1) % 7
}

/// Month parts of a range: first and last shown day.
fn month_spans(start: CivilDate, end: CivilDate) -> Vec<(CivilDate, CivilDate)> {
    let mut out = Vec::new();
    let mut first = start;
    while first.day_number() <= end.day_number() {
        let mut last = CivilDate::new(
            first.year,
            first.month,
            days_in_month(first.year, first.month),
        );
        if last.day_number() > end.day_number() {
            last = end;
        }
        out.push((first, last));
        first = last.add_days(1);
    }
    out
}

fn week_columns(first: CivilDate, last: CivilDate) -> u32 {
    (weekday(first) + last.day - first.day + 1).div_ceil(7)
}

/// Level of the heatmap, from a pale accent to the full one.
fn heat_color(index: usize, bins: usize, p: &Palette) -> Hsla {
    let share = if bins <= 1 {
        1.
    } else {
        index as f32 / (bins - 1) as f32
    };
    p.accent.opacity(0.32 + 0.68 * share)
}

/// Text in place of a chart.
pub(crate) fn message(text: &str, p: &Palette) -> AnyElement {
    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .items_center()
        .justify_center()
        .rounded_lg()
        .border_1()
        .border_color(p.border)
        .bg(p.tile_bg)
        .text_color(p.text_secondary)
        .child(text.to_string())
        .into_any_element()
}

fn empty_cell(cell: IdentityDiv, dark: bool) -> IdentityDiv {
    let ink = if dark { 0xFF_FF_FF } else { 0 };
    cell.bg(hexa(ink, 0.03))
        .border_1()
        .border_color(hexa(ink, 0.13))
}

/// Heatmap page: metrics, the calendars, the legend, and the weekly chart.
pub(super) fn heat_page(
    plot: &HeatPlot,
    (width, height): (f32, f32),
    scroll: &ScrollHandle,
    p: &Palette,
) -> AnyElement {
    let dark = p.dark();
    let muted = p.text_secondary;
    let calendars = plot.ranges.iter().map(|(start, end)| {
        let spans = month_spans(*start, *end);
        let columns: u32 = spans
            .iter()
            .map(|(first, last)| week_columns(*first, *last))
            .sum();
        let months = spans.len() as f32;
        let gaps = (columns as f32 - months) * HEAT_GAP + (months - 1.) * HEAT_MONTH_GAP;
        let edge = ((width - HEAT_GUTTER - 4. - gaps) / columns.max(1) as f32)
            .floor()
            .clamp(8., 20.);
        let names = ["Sun", "", "Tue", "", "Thu", "", "Sat"].map(|name| {
            h_flex()
                .h(px(edge))
                .text_size(px(10.))
                .text_color(muted)
                .child(name)
        });
        let blocks = spans.into_iter().map(|(first, last)| {
            let lead = weekday(first);
            let weeks = (0..week_columns(first, last)).map(|week| {
                v_flex().gap(px(HEAT_GAP)).children((0..7).map(|row| {
                    let cell = div().size(px(edge)).flex_shrink_0().rounded(px(2.));
                    let day = (week * 7 + row)
                        .checked_sub(lead)
                        .map(|shift| first.add_days(shift as i32))
                        .filter(|day| day.day_number() <= last.day_number());
                    match day {
                        Some(day) => heat_day(cell, day, plot, p),
                        None => cell.into_any_element(),
                    }
                }))
            });
            v_flex()
                .gap(px(HEAT_GAP))
                .child(
                    div()
                        .h(px(14.))
                        .text_size(px(10.))
                        .whitespace_nowrap()
                        .text_color(muted)
                        .child(MONTHS_SHORT[first.month as usize - 1]),
                )
                .child(
                    h_flex()
                        .items_start()
                        .gap(px(HEAT_GAP))
                        .children(weeks.collect::<Vec<_>>()),
                )
        });
        v_flex()
            .gap_1()
            .when(plot.ranges.len() > 1, |el| {
                el.child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(start.year.to_string()),
                )
            })
            .child(
                h_flex()
                    .items_start()
                    .child(
                        v_flex()
                            .w(px(HEAT_GUTTER))
                            .flex_shrink_0()
                            .pt(px(14. + HEAT_GAP))
                            .gap(px(HEAT_GAP))
                            .children(names),
                    )
                    .child(
                        h_flex()
                            .items_start()
                            .gap(px(HEAT_MONTH_GAP))
                            .children(blocks.collect::<Vec<_>>()),
                    ),
            )
    });
    let swatch = || div().size(px(12.)).rounded(px(2.));
    let item = |swatch: IdentityDiv, label: String| {
        h_flex()
            .gap_1()
            .items_center()
            .child(swatch)
            .child(small(label, muted))
    };
    let money = |cents: i64| format_amount_with_currency(cents as f64 / 100., &plot.symbol);
    let bins = plot.bins.len();
    let body = v_flex()
        .w_full()
        .gap_3()
        .child(
            h_flex().gap_6().children(
                plot.metrics
                    .iter()
                    .map(|(label, value)| metric_chip(label, value, muted, p.text)),
            ),
        )
        .children(calendars.collect::<Vec<_>>())
        .child(
            h_flex()
                .flex_wrap()
                .gap_x_4()
                .gap_y_1()
                .pl(px(HEAT_GUTTER))
                .child(item(empty_cell(swatch(), dark), "No data".into()))
                .children(plot.bins.iter().enumerate().map(|(index, (low, high))| {
                    let label = if low == high {
                        money(*low)
                    } else {
                        format!("{} – {}", money(*low), money(*high))
                    };
                    item(swatch().bg(heat_color(index, bins, p)), label)
                })),
        );
    // One calendar leaves room: the weekly chart takes it.
    let used = HEAT_ROWS_H * plot.ranges.len() as f32 + 90.;
    let weekly_height = (height - used).max(260.);
    let weekly = plot.weekly.as_ref().map(|weekly| {
        div()
            .w_full()
            .h(px(weekly_height))
            .flex()
            .flex_shrink_0()
            .child(bar_plot("fin-weekly", weekly, LabelMode::Off, p))
    });
    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .p_3()
        .rounded_lg()
        .border_1()
        .border_color(p.border)
        .bg(p.tile_bg)
        .child(crate::scroll_pane::vertical(
            "fin-heatmap",
            scroll,
            v_flex()
                .w_full()
                .pr(px(12.))
                .gap_3()
                .child(body)
                .children(weekly),
        ))
        .into_any_element()
}

fn heat_day(cell: IdentityDiv, day: CivilDate, plot: &HeatPlot, p: &Palette) -> AnyElement {
    let key = day.format();
    let cents = plot.cents.get(&key).copied().unwrap_or(0);
    let bin = plot
        .bins
        .iter()
        .position(|(low, high)| (*low..=*high).contains(&cents));
    let (cell, tip) = match bin {
        Some(index) => (
            cell.bg(heat_color(index, plot.bins.len(), p)),
            format!(
                "{key}\n{}",
                format_amount_with_currency(cents as f64 / 100., &plot.symbol)
            ),
        ),
        None => (empty_cell(cell, p.dark()), format!("{key}\nNo expenses")),
    };
    cell.id(SharedString::from(format!("fin-heat-{key}")))
        .tooltip(crate::tooltip::hover(tip))
        .into_any_element()
}

/// Bounds of the charts on the page, for the hover.
pub type PlotBounds = [Cell<Option<Bounds<Pixels>>>; MAX_PLOTS];

#[cfg(test)]
mod tests {
    use super::*;
    // The glob above also brings the `test` macro of gpui.
    use core::prelude::v1::test;

    #[test]
    fn ticks_cover_the_values() {
        assert_eq!(nice_ticks(0., 100.), [0., 20., 40., 60., 80., 100.]);
        let ticks = nice_ticks(-3., 4.);
        assert!(ticks[0] <= -3. && ticks[ticks.len() - 1] >= 4.);
        assert_eq!(nice_ticks(5., 5.).len() >= 2, true);
        assert!(nice_ticks(0.012, 0.014).len() >= 2);
    }

    #[test]
    fn axis_labels_are_sparse_and_keep_the_last() {
        assert_eq!(sparse_indexes(3), [0, 1, 2]);
        let many = sparse_indexes(730);
        assert!(many.len() <= MAX_X_TICKS + 1);
        assert_eq!(many.last(), Some(&729));
        assert!(sparse_indexes(0).is_empty());
    }

    #[test]
    fn axis_labels_do_not_touch() {
        let spans = |step: f32| -> Vec<(f32, f32)> {
            (0..6)
                .map(|index| (index as f32 * step, index as f32 * step + 60.))
                .collect()
        };
        assert_eq!(labels_that_fit(&spans(70.)), [5, 4, 3, 2, 1, 0]);
        assert_eq!(labels_that_fit(&spans(40.)), [5, 3, 1]);
        assert_eq!(labels_that_fit(&spans(1.)), [5]);
        assert_eq!(labels_that_fit(&[(0., 60.)]), [0]);
        assert!(labels_that_fit(&[]).is_empty());
    }

    #[test]
    fn labels_start_with_the_extrema() {
        let values = [3., 1., 8., 4., 6., 5.];
        assert_eq!(label_order(&values, LabelMode::Auto), [2, 1, 5]);
        assert_eq!(label_order(&values, LabelMode::All), [2, 1, 5, 3, 4, 0]);
        assert!(label_order(&values, LabelMode::Off).is_empty());
    }

    #[test]
    fn axis_units_and_trimmed_values() {
        assert_eq!(
            axis_scale(2_500_000., "Balance", "₽"),
            (1_000_000., "Balance, mln ₽".into())
        );
        assert_eq!(axis_scale(999., "Net", "₽").1, "Net (₽)");
        assert_eq!(trimmed(1234.5), "1,234.5");
        assert_eq!(trimmed(-0.001), "0");
        assert_eq!(trimmed(1000.), "1,000");
    }

    #[test]
    fn year_splits_into_months() {
        let spans = month_spans(CivilDate::new(2025, 12, 28), CivilDate::new(2026, 2, 3));
        assert_eq!(spans.len(), 3);
        assert_eq!(spans[2].1, CivilDate::new(2026, 2, 3));
        // 28 December 2025 is a Sunday.
        assert_eq!(week_columns(spans[0].0, spans[0].1), 1);
    }
}
