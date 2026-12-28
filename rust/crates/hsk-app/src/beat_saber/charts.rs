//! Charts tab: clear goal dashboard and year heatmaps.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::habits::chrome::{metric_chip, MONTHS_SHORT};
use crate::identity_menu::{div, h_flex, v_flex, IdentityDiv};
use crate::soft_calendar::{days_in_month, weekday_mon0, CivilDate};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::radio::Radio;
use gpui_kit::component::{Disableable as _, Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::db::{goal_label, BeatSaberDb, SourceStat};
use super::{hexa, px_f32, BeatSaberView, Palette};

const GUTTER: f32 = 32.;
const GAP: f32 = 3.;
const MONTH_GAP: f32 = 10.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChartKind {
    ClearGoal,
    Heatmap,
    Calories,
}

/// Texts that differ between the two heatmaps.
struct HeatmapTexts {
    caption: &'static str,
    title: &'static str,
    tooltip: &'static str,
    days: &'static str,
    total: &'static str,
    empty: &'static str,
}

const CLEARS: HeatmapTexts = HeatmapTexts {
    caption: "New chart clears by day (first time each chart was cleared)",
    title: "New clears",
    tooltip: "New clears",
    days: "Days with new clears",
    total: "New clears in view",
    empty: "No new clears to show.",
};

const CALORIES: HeatmapTexts = HeatmapTexts {
    caption: "Oculus Move calories by day (from Fitness)",
    title: "Oculus Move kcal",
    tooltip: "kcal",
    days: "Days with calories",
    total: "kcal in view",
    empty: "No Oculus Move calorie logs in Fitness. Add the exercise and log sessions there.",
};

const NO_FITNESS: &str = "Fitness database not found. Set sqlite_fitness in config.json.";

fn day_year(day: &str) -> Option<i32> {
    day.get(..4)?.parse().ok()
}

/// Up to four ranges of unique positive values with about the same number of values in each.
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

fn longest_streak(activity: &BTreeMap<String, i64>, year: i32) -> i64 {
    let (mut streak, mut best) = (0, 0);
    for month in 1..=12 {
        for day in 1..=days_in_month(year, month) {
            let key = format!("{year:04}-{month:02}-{day:02}");
            if activity.get(&key).is_some_and(|count| *count > 0) {
                streak += 1;
                best = best.max(streak);
            } else {
                streak = 0;
            }
        }
    }
    best
}

/// Weekday with Sunday as 0.
fn weekday(year: i32, month: u32, day: u32) -> u32 {
    (weekday_mon0(CivilDate::new(year, month, day)) + 1) % 7
}

/// Column of every day of a month block, and the number of columns.
fn month_columns(year: i32, month: u32) -> u32 {
    (weekday(year, month, 1) + days_in_month(year, month)).div_ceil(7)
}

fn shade(accent: Hsla, index: usize, bins: usize, dark: bool) -> Hsla {
    if bins <= 1 {
        return accent;
    }
    let share = 0.32 + 0.68 * index as f32 / (bins - 1) as f32;
    let surface: Rgba = rgb(if dark { 0x2A_2A_2A } else { 0xFF_FF_FF });
    let top: Rgba = accent.into();
    let mix = |a: f32, b: f32| a + (b - a) * share;
    Rgba {
        r: mix(surface.r, top.r),
        g: mix(surface.g, top.g),
        b: mix(surface.b, top.b),
        a: 1.,
    }
    .into()
}

impl BeatSaberView {
    pub(super) fn reload_charts(&mut self, cx: &mut Context<Self>) {
        self.reload_config();
        cx.notify();
        self.chart_problem = None;
        match self.chart_kind {
            ChartKind::ClearGoal => {
                self.report = Some(
                    self.db
                        .clear_goal_report(&self.clear_goal, self.require_screenshot),
                );
                return;
            }
            ChartKind::Heatmap => self.activity = self.db.clear_activity_by_day(),
            ChartKind::Calories => {
                let config = crate::config::load_app_config(&self.project_root).unwrap_or_default();
                let path = config
                    .get("sqlite_fitness")
                    .and_then(|value| value.as_str())
                    .map(PathBuf::from)
                    .filter(|path| path.is_file());
                self.activity = match path {
                    Some(path) => BeatSaberDb::kcal_by_day(&path),
                    None => {
                        self.chart_problem = Some(NO_FITNESS);
                        BTreeMap::new()
                    }
                };
            }
        }
        let years = self.activity_years();
        if !self.heatmap_year.is_some_and(|year| years.contains(&year)) {
            self.heatmap_year = years.last().copied();
        }
    }

    /// Years with data, without future ones.
    fn activity_years(&self) -> Vec<i32> {
        let today = CivilDate::today().year;
        let mut years: Vec<i32> = self
            .activity
            .keys()
            .filter_map(|day| day_year(day))
            .filter(|year| *year <= today)
            .collect();
        years.dedup();
        years
    }

    fn move_year(&mut self, step: i32, cx: &mut Context<Self>) {
        let today = CivilDate::today().year;
        let first = self.activity_years().first().copied().unwrap_or(today);
        let year = self.heatmap_year.unwrap_or(today) + step;
        self.heatmap_year = Some(year.clamp(first, today));
        cx.notify();
    }

    pub(super) fn render_charts(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.palette();
        let viewport = px_f32(window.viewport_size().width);
        // The handle, both paddings, and the place for the scrollbar.
        let body_w = viewport - self.chart_filter_w - crate::splitter::HANDLE_PX - 24. - 12. - 12.;
        let radio = |kind: ChartKind, label: &'static str, cx: &mut Context<Self>| {
            Radio::new(label)
                .label(label)
                .checked(self.chart_kind == kind)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.chart_kind = kind;
                    this.reload_charts(cx);
                }))
        };
        let body = if self.chart_kind == ChartKind::ClearGoal {
            self.render_clear_goal(&p, cx).into_any_element()
        } else {
            self.render_heatmap(&p, body_w, cx).into_any_element()
        };
        h_flex()
            .id("bs-charts-panes")
            .size_full()
            .items_start()
            .p_3()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.end_split(cx)),
            )
            .child(
                v_flex()
                    .w(px(self.chart_filter_w))
                    .flex_shrink_0()
                    .h_full()
                    .gap_2()
                    .p_3()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child("Chart"),
                    )
                    .child(radio(ChartKind::ClearGoal, "Clear goal", cx))
                    .child(radio(ChartKind::Heatmap, "Heatmap", cx))
                    .child(radio(ChartKind::Calories, "Calories", cx)),
            )
            .child(crate::splitter::handle(
                "bs-charts-h0",
                p.accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        2,
                        0,
                        this.chart_filter_w,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(crate::scroll_pane::vertical(
                "charts-body",
                &self.charts_scroll,
                div().w_full().pl_3().child(body),
            ))
    }

    fn render_chart_top(
        &self,
        caption: String,
        year: Option<i32>,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let years = self.activity_years();
        let today = CivilDate::today().year;
        h_flex()
            .w_full()
            .gap_2()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child(caption),
            )
            .children(year.map(|year| {
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        Button::new("year-prev")
                            .icon(LucideIcon::ChevronLeft)
                            .tooltip("Previous year")
                            .disabled(years.first().is_none_or(|first| year <= *first))
                            .on_click(cx.listener(|this, _, _, cx| this.move_year(-1, cx))),
                    )
                    .child(div().text_sm().text_color(p.text).child(year.to_string()))
                    .child(
                        Button::new("year-next")
                            .icon(LucideIcon::ChevronRight)
                            .tooltip("Next year")
                            .disabled(year >= today)
                            .on_click(cx.listener(|this, _, _, cx| this.move_year(1, cx))),
                    )
            }))
            .child(
                Button::new("charts-refresh")
                    .icon(LucideIcon::RefreshCw)
                    .label("Refresh")
                    .on_click(cx.listener(|this, _, _, cx| this.reload_charts(cx))),
            )
    }

    fn render_clear_goal(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let mut caption = format!("Clear goal: {}", goal_label(&self.clear_goal));
        if self.require_screenshot {
            caption.push_str(" · screenshot required");
        }
        let body = v_flex()
            .w_full()
            .gap_3()
            .child(self.render_chart_top(caption, None, p, cx));
        let Some(report) = &self.report else {
            return body;
        };
        let modes: Vec<_> = report
            .by_characteristic
            .iter()
            .filter(|(name, _)| name != "Standard")
            .cloned()
            .collect();
        body.child(
            h_flex()
                .w_full()
                .gap_2()
                .child(kpi("Songs cleared", LucideIcon::Music, report.songs[2], p))
                .child(kpi(
                    "Standard charts",
                    LucideIcon::LayoutGrid,
                    report.standard_charts[2],
                    p,
                ))
                .child(kpi(
                    "Full Combo",
                    LucideIcon::CircleCheck,
                    report.full_combo[2],
                    p,
                ))
                .child(kpi(
                    "SS Full Combo",
                    LucideIcon::Trophy,
                    report.ss_full_combo[2],
                    p,
                )),
        )
        .child(
            h_flex().w_full().gap_2().children(
                [
                    ("PC", LucideIcon::Monitor),
                    ("Quest", LucideIcon::RectangleGoggles),
                    ("PC + Quest", LucideIcon::Layers),
                ]
                .into_iter()
                .enumerate()
                .map(|(index, (title, icon))| {
                    platform_card(
                        title,
                        icon,
                        report.songs[index],
                        report.standard_charts[index],
                        p,
                    )
                }),
            ),
        )
        .child(
            div()
                .text_xs()
                .text_color(p.text_secondary)
                .child("PC + Quest counts both platforms: full Quest alone is 50%."),
        )
        .child(section(
            "By difficulty (Standard)",
            LucideIcon::ChartColumn,
            &report.by_difficulty,
            p,
        ))
        .when(!modes.is_empty(), |el| {
            el.child(section("By mode", LucideIcon::Swords, &modes, p))
        })
    }

    fn render_heatmap(&self, p: &Palette, width: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let texts = if self.chart_kind == ChartKind::Calories {
            &CALORIES
        } else {
            &CLEARS
        };
        let year = self.heatmap_year;
        let body = v_flex().w_full().gap_3().child(self.render_chart_top(
            texts.caption.into(),
            year,
            p,
            cx,
        ));
        let muted = |text: String| div().text_sm().text_color(p.text_secondary).child(text);
        let Some(year) = year.filter(|_| !self.activity.is_empty()) else {
            return body.child(muted(self.chart_problem.unwrap_or(texts.empty).into()));
        };
        let values = || {
            let days = self.activity.iter();
            days.filter(|(day, _)| day_year(day) == Some(year))
                .map(|(_, count)| *count)
        };
        let metrics = [
            (
                texts.days,
                values().filter(|count| *count > 0).count() as i64,
            ),
            (texts.total, values().sum()),
            ("Best day", values().max().unwrap_or(0)),
            ("Longest streak", longest_streak(&self.activity, year)),
        ];
        let ranges = intensity_ranges(values());
        body.child(h_flex().gap_6().children(metrics.map(|(label, value)| {
            metric_chip(label, &value.to_string(), p.text_secondary, p.text)
        })))
        .child(muted(format!(
            "{} · {year}  ·  hover a day for count",
            texts.title
        )))
        .child(self.render_year(year, width, &ranges, texts, p))
        .child(self.render_legend(&ranges, p))
    }

    /// Look of a day without data.
    fn empty_cell(&self, cell: IdentityDiv) -> IdentityDiv {
        let ink = if self.dark { 0xFF_FF_FF } else { 0 };
        cell.bg(hexa(ink, 0.03))
            .border_1()
            .border_color(hexa(ink, 0.13))
    }

    fn render_legend(&self, ranges: &[(i64, i64)], p: &Palette) -> impl IntoElement {
        let item = |swatch: IdentityDiv, label: String| {
            h_flex()
                .gap_1()
                .items_center()
                .child(swatch)
                .child(div().text_xs().text_color(p.text_secondary).child(label))
        };
        let swatch = || div().size(px(12.)).rounded(px(2.));
        h_flex()
            .pl(px(GUTTER))
            .gap_4()
            .child(item(self.empty_cell(swatch()), "No data".into()))
            .children(ranges.iter().enumerate().map(|(index, (low, high))| {
                let label = if low == high {
                    low.to_string()
                } else {
                    format!("{low}-{high}")
                };
                let color = shade(p.accent, index, ranges.len(), self.dark);
                item(swatch().bg(color), label)
            }))
    }

    /// Twelve month blocks. A column is a week that starts on Sunday.
    fn render_year(
        &self,
        year: i32,
        width: f32,
        ranges: &[(i64, i64)],
        texts: &HeatmapTexts,
        p: &Palette,
    ) -> impl IntoElement {
        let columns: u32 = (1..=12).map(|month| month_columns(year, month)).sum();
        // Gaps inside the months, then between them.
        let gaps = (columns - 12) as f32 * GAP + 11. * MONTH_GAP;
        let edge = ((width - GUTTER - 4. - gaps) / columns as f32)
            .floor()
            .clamp(10., 22.);
        let labels = ["Sun", "", "Tue", "", "Thu", "", "Sat"].map(|name| {
            div()
                .h(px(edge))
                .flex()
                .items_center()
                .text_size(px(10.))
                .text_color(p.text_secondary)
                .child(name)
        });
        let months = (1..=12u32).map(|month| {
            let lead = weekday(year, month, 1);
            let days = days_in_month(year, month);
            let weeks = (0..month_columns(year, month)).map(move |week| {
                v_flex().gap(px(GAP)).children((0..7u32).map(move |row| {
                    let day = (week * 7 + row + 1)
                        .checked_sub(lead)
                        .filter(|day| *day <= days);
                    let day = day.filter(|day| *day >= 1);
                    self.render_day(year, month, day, edge, ranges, texts, p)
                }))
            });
            v_flex()
                .gap(px(GAP))
                .child(
                    div()
                        .h(px(14.))
                        .text_size(px(10.))
                        .text_color(p.text_secondary)
                        .child(MONTHS_SHORT[month as usize - 1]),
                )
                .child(h_flex().items_start().gap(px(GAP)).children(weeks))
        });
        h_flex()
            .items_start()
            .child(
                v_flex()
                    .w(px(GUTTER))
                    .flex_shrink_0()
                    .pt(px(14. + GAP))
                    .gap(px(GAP))
                    .children(labels),
            )
            .child(h_flex().items_start().gap(px(MONTH_GAP)).children(months))
    }

    #[allow(clippy::too_many_arguments)]
    fn render_day(
        &self,
        year: i32,
        month: u32,
        day: Option<u32>,
        edge: f32,
        ranges: &[(i64, i64)],
        texts: &HeatmapTexts,
        p: &Palette,
    ) -> AnyElement {
        let cell = div().size(px(edge)).flex_shrink_0().rounded(px(2.));
        let Some(day) = day else {
            return cell.into_any_element();
        };
        let key = format!("{year:04}-{month:02}-{day:02}");
        let count = self.activity.get(&key).copied().unwrap_or(0);
        let range = ranges
            .iter()
            .position(|(low, high)| (*low..=*high).contains(&count));
        let cell = match range {
            Some(index) => cell.bg(shade(p.accent, index, ranges.len(), self.dark)),
            None => self.empty_cell(cell),
        };
        let tip = format!("{key}\n{}: {count}", texts.tooltip);
        cell.id(SharedString::from(key))
            .tooltip(crate::tooltip::hover(tip))
            .into_any_element()
    }
}

fn fraction(stat: SourceStat) -> String {
    if stat.total <= 0 {
        stat.done.to_string()
    } else {
        format!("{} / {}", stat.done, stat.total)
    }
}

fn percent_color(percent: f64, p: &Palette) -> Hsla {
    if percent >= 80. {
        hexa(0x4C_AF_50, 1.)
    } else if percent >= 50. {
        p.accent_text
    } else if percent > 0. {
        hexa(0xCC_58_4C, 1.)
    } else {
        p.text_secondary
    }
}

fn progress_bar(percent: f64, color: Hsla, p: &Palette) -> impl IntoElement {
    let share = (percent.clamp(0., 100.) / 100.) as f32;
    div()
        .w_full()
        .h(px(8.))
        .rounded_full()
        .overflow_hidden()
        .bg(p.border.opacity(0.6))
        .child(div().h_full().w(relative(share)).rounded_full().bg(color))
}

fn card(p: &Palette) -> IdentityDiv {
    v_flex()
        .min_w_0()
        .px_3()
        .py_2()
        .gap_1()
        .rounded(px(6.))
        .border_1()
        .border_color(p.border)
        .bg(p.tile_bg)
}

fn card_title(title: &'static str, icon: LucideIcon, color: Hsla, p: &Palette) -> IdentityDiv {
    h_flex()
        .gap_2()
        .items_center()
        .child(Icon::new(icon).with_size(px(18.)).text_color(color))
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text)
                .child(title),
        )
}

fn big_percent(stat: SourceStat, color: Hsla) -> impl IntoElement {
    div()
        .text_2xl()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(color)
        .child(format!("{:.0}%", stat.percent()))
}

fn kpi(title: &'static str, icon: LucideIcon, stat: SourceStat, p: &Palette) -> impl IntoElement {
    card(p)
        .flex_1()
        .child(card_title(title, icon, p.accent, p))
        .child(big_percent(stat, p.text))
        .child(
            div()
                .text_xs()
                .text_color(p.text_secondary)
                .child(fraction(stat)),
        )
}

fn platform_card(
    title: &'static str,
    icon: LucideIcon,
    songs: SourceStat,
    charts: SourceStat,
    p: &Palette,
) -> impl IntoElement {
    let line = |text: String| div().text_xs().text_color(p.text_secondary).child(text);
    let color = percent_color(songs.percent(), p);
    card(p)
        .flex_1()
        .child(card_title(title, icon, p.text_secondary, p))
        .child(big_percent(songs, color))
        .child(line(format!("Songs {}", fraction(songs))))
        .child(line(format!("Charts {}", fraction(charts))))
        .child(progress_bar(songs.percent(), color, p))
}

fn section(
    title: &'static str,
    icon: LucideIcon,
    rows: &[(String, [SourceStat; 3])],
    p: &Palette,
) -> impl IntoElement {
    card(p)
        .w_full()
        .child(card_title(title, icon, p.ink, p))
        .children(rows.iter().map(|(name, stats)| {
            h_flex()
                .w_full()
                .py_1()
                .gap_4()
                .items_center()
                .child(
                    div()
                        .w(px(120.))
                        .flex_shrink_0()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(name.clone()),
                )
                .children(["PC", "Quest", "PC + Quest"].into_iter().zip(stats).map(
                    |(label, stat)| {
                        let color = percent_color(stat.percent(), p);
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(div().text_xs().text_color(p.text_secondary).child(label))
                            .child(progress_bar(stat.percent(), color, p))
                            .child(div().text_xs().text_color(color).child(format!(
                                "{:.0}%  ·  {}",
                                stat.percent(),
                                fraction(*stat)
                            )))
                    },
                ))
        }))
}

#[cfg(test)]
mod tests {
    use super::{intensity_ranges, longest_streak, month_columns, weekday};

    #[test]
    fn ranges_split_unique_values() {
        let ranges = |values: &[i64]| intensity_ranges(values.iter().copied());
        assert_eq!(ranges(&[]), []);
        assert_eq!(ranges(&[0, 5, 5]), [(5, 5)]);
        assert_eq!(
            ranges(&[1, 2, 3, 4, 5, 6]),
            [(1, 2), (3, 3), (4, 4), (5, 6)]
        );
    }

    #[test]
    fn months_start_on_sunday_weeks() {
        // 1 February 2026 is a Sunday, and the month has exactly four weeks.
        assert_eq!(weekday(2026, 2, 1), 0);
        assert_eq!(month_columns(2026, 2), 4);
        assert_eq!(month_columns(2026, 8), 6);
    }

    #[test]
    fn streak_stays_in_the_year() {
        let days = ["2025-12-31", "2026-01-01", "2026-01-02", "2026-01-04"];
        let activity = days.map(|day| (day.to_string(), 1)).into_iter().collect();
        assert_eq!(longest_streak(&activity, 2026), 2);
    }
}
