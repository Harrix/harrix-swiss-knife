//! Read-only table and history chart for the dialogs of the tracker.

use std::rc::Rc;

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::db::group_digits;
use super::Palette;

pub const ROW_HEIGHT: f32 = 28.;
const GUTTER: f32 = 76.;
const X_LABELS: f32 = 22.;
/// Free space at the left and right of the plot, as a part of its width.
const SIDE: f64 = 0.05;

#[derive(Clone, Copy)]
pub enum Width {
    Fixed(f32),
    /// Takes the free space, but not less than this.
    Grow(f32),
}

pub struct Column {
    pub title: &'static str,
    pub width: Width,
}

pub const fn fixed(title: &'static str, width: f32) -> Column {
    Column {
        title,
        width: Width::Fixed(width),
    }
}

pub const fn grow(title: &'static str, width: f32) -> Column {
    Column {
        title,
        width: Width::Grow(width),
    }
}

#[derive(Clone)]
pub struct Cell {
    pub text: String,
    pub color: Hsla,
    pub bold: bool,
}

impl Cell {
    pub fn new(text: impl Into<String>, color: Hsla) -> Self {
        Self {
            text: text.into(),
            color,
            bold: false,
        }
    }

    #[allow(dead_code)]
    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }
}

pub type OnRow = Rc<dyn Fn(usize, &ClickEvent, &mut Window, &mut App)>;

fn sized<E: Styled>(element: E, width: Width) -> E {
    match width {
        Width::Fixed(width) => element.w(px(width)).flex_shrink_0(),
        Width::Grow(width) => element.flex_1().min_w(px(width)),
    }
}

/// Table with a fixed header and a scrolling body.
#[allow(clippy::too_many_arguments)]
pub fn table(
    id: &'static str,
    columns: &[Column],
    rows: &[Vec<Cell>],
    selected: Option<usize>,
    on_row: Option<OnRow>,
    scroll: &ScrollHandle,
    p: &Palette,
    window: &Window,
) -> impl IntoElement {
    let header = h_flex()
        .w_full()
        .h(px(ROW_HEIGHT))
        .flex_shrink_0()
        .pr(px(12.))
        .border_b_1()
        .border_color(p.border)
        .children(columns.iter().map(|column| {
            sized(div(), column.width)
                .px_2()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_secondary)
                .truncate()
                .child(column.title)
        }));
    let body =
        crate::scroll_pane::rows(scroll, window, ROW_HEIGHT, rows.len(), |index| {
            let is_selected = selected == Some(index);
            h_flex()
                .id((id, index))
                .w_full()
                .h_full()
                .items_center()
                .when(is_selected, |el| el.bg(p.selection))
                .when(!is_selected && index % 2 == 1, |el| {
                    el.bg(p.hover.opacity(0.7))
                })
                .when_some(on_row.clone(), |el, on_row| {
                    el.cursor_pointer().on_click(move |event, window, cx| {
                        on_row(index, event, window, cx);
                    })
                })
                .children(rows[index].iter().zip(columns).enumerate().map(
                    |(column, (cell, spec))| {
                        sized(div(), spec.width)
                            .id(SharedString::from(format!("{id}-{index}-{column}")))
                            .px_2()
                            .text_xs()
                            .truncate()
                            .text_color(cell.color)
                            .when(cell.bold, |el| el.font_weight(FontWeight::SEMIBOLD))
                            // Long names are cut, so the tooltip shows them in full.
                            .when(cell.text.chars().count() > 14, |el| {
                                el.tooltip(crate::tooltip::hover(cell.text.clone()))
                            })
                            .child(cell.text.clone())
                    },
                ))
        });
    v_flex()
        .w_full()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .rounded(px(6.))
        .border_1()
        .border_color(p.border)
        .bg(p.tile_bg)
        .child(header)
        .child(crate::scroll_pane::vertical(id, scroll, body))
}

/// Points of one device: time in days, value, tooltip.
pub struct Series {
    pub label: &'static str,
    pub color: Hsla,
    pub points: Vec<(f64, f64, String)>,
}

/// Lines with points over time. `inverted` puts the smallest value on top.
pub fn history_chart(
    id: &'static str,
    series: Vec<Series>,
    title: &'static str,
    inverted: bool,
    p: &Palette,
) -> AnyElement {
    let series: Vec<Series> = series
        .into_iter()
        .filter(|row| !row.points.is_empty())
        .collect();
    let all = || series.iter().flat_map(|row| row.points.iter());
    let bounds = |pick: fn(&(f64, f64, String)) -> f64| {
        all()
            .map(pick)
            .fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)))
    };
    let (x_min, x_max) = bounds(|point| point.0);
    let (y_min, y_max) = bounds(|point| point.1);
    let ticks = nice_ticks(y_min, y_max);
    let (lo, hi) = (ticks[0], ticks[ticks.len() - 1]);
    let y_at = move |value: f64| {
        let part = (value - lo) / (hi - lo);
        (if inverted { part } else { 1. - part }) as f32
    };
    let x_at = move |time: f64| {
        let part = if x_max > x_min {
            (time - x_min) / (x_max - x_min)
        } else {
            0.5
        };
        (SIDE + part * (1. - SIDE * 2.)) as f32
    };
    let lines: Vec<(Hsla, Vec<(f32, f32)>)> = series
        .iter()
        .map(|row| {
            let points = row.points.iter();
            (
                row.color,
                points.map(|point| (x_at(point.0), y_at(point.1))).collect(),
            )
        })
        .collect();
    let grid_rows: Vec<f32> = ticks.iter().map(|tick| y_at(*tick)).collect();
    let grid = p.border;
    let paint = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let spot = |x: f32, y: f32| {
                point(
                    bounds.origin.x + bounds.size.width * x,
                    bounds.origin.y + bounds.size.height * y,
                )
            };
            for y in &grid_rows {
                stroke(window, &[spot(0., *y), spot(1., *y)], 1., grid);
            }
            for (color, points) in &lines {
                let points: Vec<_> = points.iter().map(|(x, y)| spot(*x, *y)).collect();
                stroke(window, &points, 2., *color);
            }
        },
    )
    .absolute()
    .size_full();
    let markers = series.iter().enumerate().flat_map(|(line, row)| {
        row.points.iter().enumerate().map(move |(index, point)| {
            div()
                .id(SharedString::from(format!("{id}-{line}-{index}")))
                .absolute()
                .left(relative(x_at(point.0)))
                .top(relative(y_at(point.1)))
                .ml(px(-4.))
                .mt(px(-4.))
                .size(px(8.))
                .rounded_full()
                .bg(row.color)
                .tooltip(crate::tooltip::hover(point.2.clone()))
        })
    });
    let small = |text: String| {
        div()
            .text_xs()
            .text_color(p.text_secondary)
            .whitespace_nowrap()
            .child(text)
    };
    v_flex()
        .size_full()
        .gap_1()
        .child(
            h_flex()
                .flex_shrink_0()
                .gap_3()
                .child(small(title.to_string()))
                .child(div().flex_1())
                .when(series.len() > 1, |el| {
                    el.children(series.iter().map(|row| {
                        h_flex()
                            .gap_1()
                            .child(div().size(px(8.)).rounded_full().bg(row.color))
                            .child(small(row.label.to_string()))
                    }))
                }),
        )
        .child(
            h_flex()
                .flex_1()
                .min_h_0()
                .items_stretch()
                .py_2()
                .child(
                    div()
                        .relative()
                        .w(px(GUTTER))
                        .flex_shrink_0()
                        .h_full()
                        .children(ticks.iter().map(|tick| {
                            h_flex()
                                .absolute()
                                .top(relative(y_at(*tick)))
                                .mt(px(-8.))
                                .left_0()
                                .right(px(8.))
                                .h(px(16.))
                                .items_center()
                                .justify_end()
                                .child(small(group_digits(tick.round() as i64)))
                        })),
                )
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .h_full()
                        .child(paint)
                        .children(markers),
                ),
        )
        .child(
            h_flex()
                .flex_shrink_0()
                .h(px(X_LABELS))
                .child(div().w(px(GUTTER)).flex_shrink_0())
                .child(div().relative().flex_1().h_full().children(
                    date_ticks(x_min, x_max).into_iter().map(|(time, label)| {
                        h_flex()
                            .absolute()
                            .left(relative(x_at(time)))
                            .ml(px(-40.))
                            .w(px(80.))
                            .justify_center()
                            .child(small(label))
                    }),
                )),
        )
        .into_any_element()
}

fn stroke(window: &mut Window, points: &[Point<Pixels>], width: f32, color: Hsla) {
    let [first, rest @ ..] = points else {
        return;
    };
    let mut builder = PathBuilder::stroke(px(width));
    builder.move_to(*first);
    for next in rest {
        builder.line_to(*next);
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Round values that cover the range: at least two, normally four to six.
fn nice_ticks(min: f64, max: f64) -> Vec<f64> {
    let span = if max > min {
        max - min
    } else {
        (max.abs() * 0.1).max(1.)
    };
    let (min, max) = if max > min {
        (min, max)
    } else {
        (min - span, max + span)
    };
    let raw = (max - min) / 4.;
    let power = 10f64.powf(raw.log10().floor());
    let step = [1., 2., 5., 10.]
        .into_iter()
        .map(|part| part * power)
        .find(|step| *step >= raw)
        .unwrap_or(raw)
        // Scores and places are whole numbers.
        .max(1.);
    let first = (min / step).floor() as i64;
    let last = (max / step).ceil() as i64;
    (first..=last.max(first + 1))
        .map(|tick| tick as f64 * step)
        .collect()
}

/// Up to four dates under the plot, without repeats.
fn date_ticks(min: f64, max: f64) -> Vec<(f64, String)> {
    let mut ticks: Vec<(f64, String)> = Vec::new();
    for part in 0..=3 {
        let time = min + (max - min) * f64::from(part) / 3.;
        let label = date_label(time);
        if ticks.last().is_none_or(|(_, last)| *last != label) {
            ticks.push((time, label));
        }
    }
    ticks
}

/// ISO date and time as days. The UTC offset is the same for all rows, so it is left out.
pub fn iso_days(text: &str) -> Option<f64> {
    let part = |from: usize, to: usize| text.get(from..to)?.parse::<i64>().ok();
    let (year, month, day) = (part(0, 4)?, part(5, 7)?, part(8, 10)?);
    let clock = [part(11, 13), part(14, 16), part(17, 19)].map(|value| value.unwrap_or(0));
    let seconds = clock[0] * 3600 + clock[1] * 60 + clock[2];
    Some(days_from_civil(year, month, day) as f64 + seconds as f64 / 86_400.)
}

fn date_label(time: f64) -> String {
    let (year, month, day) = civil_from_days(time.floor() as i64);
    format!("{day:02}.{month:02}.{year:04}")
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year - 719_468
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::{date_label, date_ticks, iso_days, nice_ticks};

    #[test]
    fn dates_survive_the_way_to_days_and_back() {
        for text in ["2024-02-29T23:59:59+05:00", "2026-12-31T00:00:00+05:00"] {
            let label = date_label(iso_days(text).unwrap());
            assert_eq!(
                label,
                format!("{}.{}.{}", &text[8..10], &text[5..7], &text[..4])
            );
        }
        assert_eq!(iso_days("1970-01-02T12:00:00"), Some(1.5));
        assert_eq!(iso_days("soon"), None);
    }

    #[test]
    fn ticks_cover_the_values() {
        assert_eq!(nice_ticks(0., 100.), [0., 50., 100.]);
        let ticks = nice_ticks(512_345., 512_345.);
        assert!(ticks[0] < 512_345. && *ticks.last().unwrap() > 512_345.);
        assert_eq!(nice_ticks(3., 4.), [3., 4.]);
        assert_eq!(date_ticks(10.2, 10.4).len(), 1);
    }
}
