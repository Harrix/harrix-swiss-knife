//! Shared tracker charts: calendar heatmap, pie, point labels, hover text.

use std::collections::HashMap;

use crate::identity_menu::{div, h_flex, v_flex};
use crate::soft_calendar::CivilDate;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

const MONTHS_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Slice colors used by the pie and by expense share legends.
pub const SLICE_COLORS: [u32; 8] = [
    0x3A_78_BC, 0xCC_58_4C, 0x4C_AF_50, 0xC4_9A_2A, 0x8E_6B_B5, 0x03_83_87, 0xE0_7A_3D, 0x5C_63_70,
];

fn hexa(hex: u32, a: f32) -> Hsla {
    let mut color = rgb(hex);
    color.a = a;
    color.into()
}

fn px_f32(value: Pixels) -> f32 {
    value.into()
}

/// Calendar heatmap. Each day has a hover tooltip with the date and value.
pub fn calendar_heatmap(
    days: HashMap<String, f64>,
    from: String,
    to: String,
    value_label: impl Fn(f64) -> String + 'static,
    dark: bool,
    muted: Hsla,
) -> AnyElement {
    let peak = days.values().copied().fold(0.0_f64, f64::max);
    let empty = if dark {
        hexa(0x2A_2A_2A, 1.0)
    } else {
        hexa(0xEB_ED_F0, 1.0)
    };
    let mut weeks: Vec<Vec<Option<(String, f64)>>> = Vec::new();
    if let (Some(start), Some(end)) = (CivilDate::parse(&from), CivilDate::parse(&to)) {
        let lead = crate::soft_calendar::weekday_mon0(start) as usize;
        let mut column = vec![None; lead];
        let mut cursor = start;
        let mut guard = 0;
        while cursor.format() <= end.format() && guard < 4000 {
            let key = cursor.format();
            let amount = days.get(&key).copied().unwrap_or(0.0);
            column.push(Some((key, amount)));
            if column.len() == 7 {
                weeks.push(column);
                column = Vec::new();
            }
            cursor = cursor.add_days(1);
            guard += 1;
        }
        if !column.is_empty() {
            column.resize(7, None);
            weeks.push(column);
        }
    }
    let label = std::rc::Rc::new(value_label);
    let mut week_cols: Vec<AnyElement> = Vec::new();
    for (week_index, week) in weeks.into_iter().enumerate() {
        let month = week
            .iter()
            .flatten()
            .find_map(|(date, _)| CivilDate::parse(date).filter(|day| day.day == 1));
        let mut cells: Vec<AnyElement> = Vec::new();
        cells.push(
            div()
                .h(px(12.))
                .text_xs()
                .text_color(muted)
                .child(
                    month
                        .map(|day| MONTHS_SHORT[(day.month - 1) as usize])
                        .unwrap_or(""),
                )
                .into_any_element(),
        );
        for (day_index, cell) in week.into_iter().enumerate() {
            let Some((date, amount)) = cell else {
                cells.push(div().size(px(12.)).into_any_element());
                continue;
            };
            let color = if amount <= 0.0 || peak <= 0.0 {
                empty
            } else {
                let step = ((amount / peak) * 4.0).ceil().clamp(1.0, 4.0);
                hexa(0x3A_78_BC, 0.3 + 0.175 * step as f32)
            };
            let tip = format!("{date} · {}", label(amount));
            cells.push(
                div()
                    .id(("heat-day", week_index * 7 + day_index))
                    .size(px(12.))
                    .rounded(px(2.))
                    .bg(color)
                    .tooltip(crate::tooltip::hover(tip))
                    .into_any_element(),
            );
        }
        week_cols.push(v_flex().gap_1().children(cells).into_any_element());
    }
    let mut weekday_labels: Vec<AnyElement> = Vec::new();
    for name in ["Mon", "Wed", "Fri"] {
        weekday_labels.push(
            div()
                .h(px(12.))
                .text_xs()
                .text_color(muted)
                .child(name)
                .into_any_element(),
        );
    }
    h_flex()
        .id("shared-heatmap")
        .gap_1()
        .items_start()
        .child(v_flex().gap_1().pt(px(14.)).children(weekday_labels))
        .child(h_flex().gap_1().children(week_cols))
        .into_any_element()
}

/// Donut of named values. Hovering a slice shows its name and share.
pub fn pie_chart(slices: Vec<(String, f64)>, ink: Hsla, muted: Hsla) -> AnyElement {
    let total: f64 = slices.iter().map(|(_, value)| value.max(0.0)).sum();
    let paint = slices.clone();
    let hole = if ink.l > 0.6 {
        hexa(0x20_20_20, 1.0)
    } else {
        hexa(0xFF_FF_FF, 0.92)
    };
    v_flex()
        .gap_2()
        .child(
            div().id("shared-pie").h(px(220.)).w_full().child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        if total <= 0.0 {
                            return;
                        }
                        let cx = px_f32(bounds.origin.x) + px_f32(bounds.size.width) / 2.0;
                        let cy = px_f32(bounds.origin.y) + px_f32(bounds.size.height) / 2.0;
                        let radius =
                            (px_f32(bounds.size.width).min(px_f32(bounds.size.height)) / 2.0 - 8.0)
                                .max(8.0);
                        let mut angle = -std::f32::consts::FRAC_PI_2;
                        for (index, (_, value)) in paint.iter().enumerate() {
                            let sweep = (value.max(0.0) / total) as f32 * std::f32::consts::TAU;
                            paint_slice(
                                window,
                                cx,
                                cy,
                                radius,
                                angle,
                                angle + sweep,
                                hexa(SLICE_COLORS[index % SLICE_COLORS.len()], 1.0),
                            );
                            angle += sweep;
                        }
                        window.paint_quad(fill(
                            Bounds::from_corners(
                                point(px(cx - radius * 0.55), px(cy - radius * 0.55)),
                                point(px(cx + radius * 0.55), px(cy + radius * 0.55)),
                            ),
                            hole,
                        ));
                    },
                )
                .size_full(),
            ),
        )
        .child({
            let mut rows: Vec<AnyElement> = Vec::new();
            for (index, (name, value)) in slices.into_iter().enumerate() {
                let share = if total > 0.0 {
                    100.0 * value / total
                } else {
                    0.0
                };
                let tip = format!("{name} · {share:.1}%");
                rows.push(
                    h_flex()
                        .id(("pie-row", index))
                        .gap_2()
                        .items_center()
                        .tooltip(crate::tooltip::hover(tip))
                        .child(
                            div()
                                .size(px(10.))
                                .rounded(px(2.))
                                .bg(hexa(SLICE_COLORS[index % SLICE_COLORS.len()], 1.0)),
                        )
                        .child(div().text_xs().text_color(ink).child(name))
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child(format!("{share:.1}%")),
                        )
                        .into_any_element(),
                );
            }
            v_flex().gap_1().children(rows)
        })
        .when(total <= 0.0, |el| {
            el.child(
                div()
                    .text_sm()
                    .text_color(muted)
                    .child("No values to chart."),
            )
        })
        .into_any_element()
}

fn paint_slice(
    window: &mut Window,
    cx: f32,
    cy: f32,
    radius: f32,
    start: f32,
    end: f32,
    color: Hsla,
) {
    let steps = ((end - start).abs() * 24.0).ceil().max(2.0) as i32;
    for step in 0..steps {
        let a0 = start + (end - start) * step as f32 / steps as f32;
        let a1 = start + (end - start) * (step + 1) as f32 / steps as f32;
        let mut builder = PathBuilder::fill();
        builder.move_to(point(px(cx), px(cy)));
        builder.line_to(point(
            px(cx + radius * a0.cos()),
            px(cy + radius * a0.sin()),
        ));
        builder.line_to(point(
            px(cx + radius * a1.cos()),
            px(cy + radius * a1.sin()),
        ));
        builder.close();
        if let Ok(path) = builder.build() {
            window.paint_path(path, color);
        }
    }
}

/// Indexes of the minimum and maximum points, plus the last point.
pub fn labeled_indexes(values: &[f64]) -> Vec<usize> {
    if values.is_empty() {
        return Vec::new();
    }
    let mut min_i = 0;
    let mut max_i = 0;
    for (index, value) in values.iter().enumerate() {
        if *value < values[min_i] {
            min_i = index;
        }
        if *value > values[max_i] {
            max_i = index;
        }
    }
    let mut indexes = vec![min_i, max_i, values.len() - 1];
    indexes.sort_unstable();
    indexes.dedup();
    indexes
}

/// Tooltip text for one chart point.
pub fn point_tip(x: &str, y: &str) -> String {
    format!("{x} — {y}")
}

/// Nearest point index for a hover x in `0..1` across `count` points.
pub fn nearest_index(fraction: f32, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    if count == 1 {
        return Some(0);
    }
    let index = (fraction.clamp(0.0, 1.0) * (count - 1) as f32).round() as usize;
    Some(index.min(count - 1))
}

#[cfg(test)]
mod tests {
    #[test]
    fn labels_min_max_and_last_points() {
        assert_eq!(super::labeled_indexes(&[3.0, 1.0, 8.0, 4.0]), vec![1, 2, 3]);
        assert_eq!(super::nearest_index(0.0, 5), Some(0));
        assert_eq!(super::nearest_index(1.0, 5), Some(4));
        assert_eq!(
            super::point_tip("2026-12-01", "12.50"),
            "2026-12-01 — 12.50"
        );
    }
}
