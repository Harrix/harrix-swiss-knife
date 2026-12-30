//! Song window: cover, clears of every chart, score and place history.

use std::path::PathBuf;
use std::rc::Rc;

use crate::dialog_parts::open_dialog_with;
use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::theme::Theme;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gpui_kit::component::{Icon, Sizable as _};

use super::db::{
    clear_status_kind, format_observed_at, format_place_mark, group_digits,
    resolve_place_screenshot, resolve_song_cover, source_summary, BeatSaberDb, ChartProgress,
    ClearSnapshot, PlaceSnapshot, SourceClear,
};
use super::dialogs::{close_button, frame};
use super::lightbox::{self, load_raster, Lightbox, Raster};
use super::parts::{
    fixed, grow, history_chart, iso_days, table, Cell, Column, OnRow, Series, ROW_HEIGHT,
};
use super::{song_card_rank_color, Palette, RANK_DANGER};
use gpui_kit::assets::IconName as LucideIcon;

const WIDTH: f32 = 1480.;
const HEIGHT: f32 = 820.;
const COVER: f32 = 160.;
const LEFT_MIN: f32 = 680.;
const RIGHT_MIN: f32 = 420.;

struct SongView {
    db: BeatSaberDb,
    level_id: String,
    title: String,
    pack: String,
    charts: Vec<ChartProgress>,
    clears: Vec<ClearSnapshot>,
    places: Vec<PlaceSnapshot>,
    goal: String,
    require_screenshot: bool,
    chart: usize,
    place_tab: bool,
    cover: Option<Raster>,
    left_width: f32,
    split_drag: Option<crate::splitter::Drag>,
    lightbox: Option<Entity<Lightbox>>,
    charts_scroll: ScrollHandle,
    history_scroll: ScrollHandle,
    focus: FocusHandle,
}

pub fn open(
    cx: &mut App,
    dark: bool,
    db: BeatSaberDb,
    level_id: &str,
    goal: String,
    require_screenshot: bool,
) {
    let Some((title, pack, charts)) = db.song_detail(level_id) else {
        crate::dialog_parts::open_message(cx, dark, "Song", "Song not found.");
        return;
    };
    let level_id = level_id.to_string();
    // Leave some space around the window on small screens.
    let screen = cx
        .primary_display()
        .map_or(size(px(WIDTH), px(HEIGHT)), |display| display.bounds().size);
    let width = WIDTH.min(f32::from(screen.width) - 40.);
    let height = HEIGHT.min(f32::from(screen.height) - 100.);
    let window_title = title.clone();
    open_dialog_with(
        cx,
        dark,
        &window_title,
        width,
        height,
        move |focus, _, cx| {
            let cover = resolve_song_cover(&db.path, &level_id);
            cx.spawn(async move |this, cx| {
                let cover = cx
                    .background_executor()
                    .spawn(async move { load_raster(&cover?, COVER as u32 * 2) })
                    .await;
                let _ = this.update(cx, |this: &mut SongView, cx| {
                    this.cover = cover;
                    cx.notify();
                });
            })
            .detach();
            SongView {
                clears: db.song_clear_history(&level_id),
                places: db.song_place_history(&level_id),
                db,
                level_id,
                title,
                pack,
                charts,
                goal,
                require_screenshot,
                chart: 0,
                place_tab: false,
                cover: None,
                left_width: LEFT_MIN.max(width * 0.58),
                split_drag: None,
                lightbox: None,
                charts_scroll: ScrollHandle::new(),
                history_scroll: ScrollHandle::new(),
                focus,
            }
        },
    );
}

/// `PC` and `QUEST`, as in the tables of the main window.
fn source_text(source: &str) -> String {
    if matches!(source, "pc" | "quest") {
        source.to_uppercase()
    } else {
        source.to_string()
    }
}

fn positive(value: i64, text: String) -> String {
    if value > 0 {
        text
    } else {
        "—".into()
    }
}

/// Latest place of each device.
fn place_summary(rows: &[&PlaceSnapshot]) -> String {
    if rows.is_empty() {
        return "No leaderboard screenshots for this chart yet.".into();
    }
    let latest = ["pc", "quest"].into_iter().filter_map(|source| {
        let row = rows
            .iter()
            .filter(|row| row.source == source)
            .max_by(|a, b| a.observed_at.cmp(&b.observed_at))?;
        Some(format!(
            "{}: #{} · {} · {}",
            source.to_uppercase(),
            row.place,
            positive(row.score, group_digits(row.score)),
            format_observed_at(&row.observed_at)
        ))
    });
    format!("Latest places: {}", latest.collect::<Vec<_>>().join(" | "))
}

impl SongView {
    fn chart_rows<'a, T>(&self, rows: &'a [T], key: fn(&T) -> (&str, i32)) -> Vec<&'a T> {
        let Some(chart) = self.charts.get(self.chart) else {
            return Vec::new();
        };
        let wanted = (chart.characteristic.as_str(), chart.difficulty);
        rows.iter().filter(|row| key(row) == wanted).collect()
    }

    fn series(
        points: impl Iterator<Item = (String, String, i64, String)>,
        p: &Palette,
    ) -> Vec<Series> {
        let mut pc = Vec::new();
        let mut quest = Vec::new();
        for (source, observed_at, value, text) in points {
            let (Some(time), true) = (iso_days(&observed_at), value > 0) else {
                continue;
            };
            let tip = format!(
                "{} · {}\n{text}",
                source_text(&source),
                format_observed_at(&observed_at)
            );
            match source.as_str() {
                "pc" => pc.push((time, value as f64, tip)),
                "quest" => quest.push((time, value as f64, tip)),
                _ => {}
            }
        }
        for points in [&mut pc, &mut quest] {
            points.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        vec![
            Series {
                label: "PC",
                color: p.accent,
                points: pc,
            },
            Series {
                label: "Quest",
                color: rgb(RANK_DANGER).into(),
                points: quest,
            },
        ]
    }

    fn open_place(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let rows = self.chart_rows(&self.places, |row| (&row.characteristic, row.difficulty));
        let files: Vec<(usize, PathBuf)> = rows
            .iter()
            .enumerate()
            .filter_map(|(row, place)| {
                let path = resolve_place_screenshot(&self.db.path, &place.screenshot_relpath)?;
                Some((row, path))
            })
            .collect();
        if files.is_empty() {
            let dark = Theme::global(cx).is_dark();
            crate::dialog_parts::open_message(
                cx,
                dark,
                "View screenshot",
                "Screenshot file was not found on disk.",
            );
            return;
        }
        let start = files.iter().position(|(row, _)| *row == index).unwrap_or(0);
        let paths = files.into_iter().map(|(_, path)| path).collect();
        lightbox::open(self, |view| &mut view.lightbox, paths, start, window, cx);
    }

    fn render_header(&self, p: &Palette) -> impl IntoElement {
        let with = |pick: fn(&ChartProgress) -> Option<&SourceClear>| {
            let clears: Vec<_> = self.charts.iter().filter_map(pick).collect();
            (clears.len(), clears.iter().any(|clear| clear.is_new))
        };
        let (pc, new_pc) = with(|chart| chart.pc.as_ref());
        let (quest, new_quest) = with(|chart| chart.quest.as_ref());
        let muted = |text: String| div().text_sm().text_color(p.text_secondary).child(text);
        let badge = |text: &'static str, color: Hsla| {
            div()
                .px_2()
                .rounded(px(4.))
                .bg(color)
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(0xFF_FF_FF))
                .child(text)
        };
        h_flex()
            .w_full()
            .flex_shrink_0()
            .items_start()
            .gap_4()
            .child(match &self.cover {
                Some(cover) => img(cover.image.clone())
                    .size(px(COVER))
                    .flex_shrink_0()
                    .rounded(px(6.))
                    .object_fit(ObjectFit::Cover)
                    .into_any_element(),
                None => super::cover_stub(COVER, p),
            })
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(
                        div()
                            .id("bs-song-title")
                            .text_xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .tooltip(crate::tooltip::hover(self.level_id.clone()))
                            .child(self.title.clone()),
                    )
                    .child(muted(if self.pack.trim().is_empty() {
                        "No pack".into()
                    } else {
                        self.pack.clone()
                    }))
                    .child(muted(format!(
                        "{} charts · PC {pc} · Quest {quest}",
                        self.charts.len()
                    )))
                    .when(new_pc || new_quest, |el| {
                        el.child(
                            h_flex()
                                .gap(px(6.))
                                .when(new_pc, |el| el.child(badge("New on PC", p.accent)))
                                .when(new_quest, |el| {
                                    el.child(badge("New on Quest", rgb(RANK_DANGER).into()))
                                }),
                        )
                    })
                    .child(muted(
                        "Green = SS Full Combo · Blue = goal met · Amber/Red = below clear goal · — = not cleared"
                            .into(),
                    )),
            )
    }

    fn render_charts(&self, p: &Palette, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let header = h_flex()
            .w_full()
            .h(px(ROW_HEIGHT))
            .flex_shrink_0()
            .pr(px(12.))
            .border_b_1()
            .border_color(p.border)
            .child(
                div()
                    .w(px(200.))
                    .flex_shrink_0()
                    .px_2()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_secondary)
                    .child("Chart"),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(200.))
                    .px_2()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_secondary)
                    .child("PC"),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(200.))
                    .px_2()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_secondary)
                    .child("Quest"),
            );
        let selected = self.chart;
        let charts = self.charts.clone();
        let goal = self.goal.clone();
        let require_screenshot = self.require_screenshot;
        let level_id = self.level_id.clone();
        let body = crate::scroll_pane::rows(
            &self.charts_scroll,
            window,
            ROW_HEIGHT,
            charts.len(),
            |index| {
                let chart = &charts[index];
                let is_selected = selected == index;
                h_flex()
                    .id(("bs-song-charts", index))
                    .w_full()
                    .h_full()
                    .items_center()
                    .cursor_pointer()
                    .when(is_selected, |el| el.bg(p.selection))
                    .when(!is_selected && index % 2 == 1, |el| {
                        el.bg(p.hover.opacity(0.7))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.chart = index;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .w(px(200.))
                            .flex_shrink_0()
                            .px_2()
                            .text_xs()
                            .text_color(p.text)
                            .truncate()
                            .child(chart.label.clone()),
                    )
                    .child(self.render_source_cell(
                        &level_id,
                        chart,
                        chart.pc.as_ref(),
                        "pc",
                        chart.pc_place,
                        chart.pc_screenshot.clone(),
                        &goal,
                        require_screenshot,
                        p,
                        cx,
                    ))
                    .child(self.render_source_cell(
                        &level_id,
                        chart,
                        chart.quest.as_ref(),
                        "quest",
                        chart.quest_place,
                        chart.quest_screenshot.clone(),
                        &goal,
                        require_screenshot,
                        p,
                        cx,
                    ))
            },
        );
        v_flex()
            .w(px(self.left_width))
            .h_full()
            .flex_shrink_0()
            .child(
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
                    .child(crate::scroll_pane::vertical(
                        "bs-song-charts",
                        &self.charts_scroll,
                        body,
                    )),
            )
    }

    #[allow(clippy::too_many_arguments)]
    fn render_source_cell(
        &self,
        level_id: &str,
        chart: &ChartProgress,
        state: Option<&SourceClear>,
        source: &'static str,
        place: Option<i32>,
        screenshot: Option<PathBuf>,
        goal: &str,
        require_screenshot: bool,
        p: &Palette,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let rank = state.map(|row| row.rank_name.as_str());
        let kind = clear_status_kind(
            rank,
            state.is_some_and(|row| row.full_combo),
            chart.difficulty,
            goal,
            require_screenshot,
            state.is_some_and(|row| row.has_screenshot),
        );
        let mut text = source_summary(state);
        if state.is_some_and(|row| row.is_new) {
            text.push_str("  ●");
        }
        let place_mark = format_place_mark(place);
        let color = song_card_rank_color(kind, rank, p);
        let mut cell = h_flex()
            .flex_1()
            .min_w(px(200.))
            .px_2()
            .gap_1()
            .items_center();
        if text != "—" || place_mark.is_none() {
            cell = cell.child(
                div()
                    .text_xs()
                    .text_color(color)
                    .when(state.is_some(), |el| el.font_weight(FontWeight::SEMIBOLD))
                    .child(text),
            );
        }
        if let Some(mark) = place_mark {
            let place_text = if state.is_some() {
                format!("· {mark}")
            } else {
                mark
            };
            cell = cell.child(
                div()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(place_text),
            );
        }
        let shot = screenshot.filter(|path| path.is_file());
        let screenshot_visible = shot.is_some();
        if let Some(path) = shot {
            cell = cell.child(
                div()
                    .id(SharedString::from(format!(
                        "bs-song-place-shot-{level_id}-{}-{}-{source}",
                        chart.characteristic, chart.difficulty
                    )))
                    .w(px(16.))
                    .h(px(16.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(3.))
                    .cursor_pointer()
                    .hover(|el| el.bg(p.hover))
                    .tooltip(crate::tooltip::hover("View place screenshot"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        lightbox::open(
                            this,
                            |view| &mut view.lightbox,
                            vec![path.clone()],
                            0,
                            window,
                            cx,
                        );
                    }))
                    .child(
                        Icon::new(LucideIcon::Image)
                            .with_size(px(12.))
                            .text_color(p.text_secondary),
                    ),
            );
        } else if super::db::needs_screenshot_mark(
            require_screenshot,
            state.is_some(),
            screenshot_visible,
        ) {
            cell = cell.child(super::missing_screenshot_mark(format!(
                "bs-song-need-shot-{level_id}-{}-{}-{source}",
                chart.characteristic, chart.difficulty
            )));
        }
        cell
    }

    fn render_scores(&self, p: &Palette, window: &Window) -> (AnyElement, AnyElement) {
        const COLUMNS: [Column; 6] = [
            grow("Observed", 130.),
            fixed("Source", 72.),
            fixed("Rank", 60.),
            fixed("Full Combo", 92.),
            fixed("Score", 90.),
            fixed("Plays", 60.),
        ];
        let rows = self.chart_rows(&self.clears, |row| (&row.characteristic, row.difficulty));
        let series = Self::series(
            rows.iter().map(|row| {
                let text = format!("Score {}", group_digits(row.high_score));
                (
                    row.source.clone(),
                    row.observed_at.clone(),
                    row.high_score,
                    text,
                )
            }),
            p,
        );
        let chart = if series.iter().all(|row| row.points.is_empty()) {
            empty_text("No score snapshots for this chart yet.", p)
        } else {
            history_chart("bs-score-chart", series, "Score", false, p)
        };
        let cells: Vec<Vec<Cell>> = rows
            .iter()
            .map(|row| {
                value_cells(
                    [
                        format_observed_at(&row.observed_at),
                        source_text(&row.source),
                        row.rank_name.clone(),
                        if row.full_combo {
                            "Full Combo".into()
                        } else {
                            "—".into()
                        },
                        positive(row.high_score, group_digits(row.high_score)),
                        row.play_count.to_string(),
                    ],
                    [0, 1, 5],
                    p,
                )
            })
            .collect();
        let list = if cells.is_empty() {
            empty_text("No score history yet — sync after a clear improves.", p)
        } else {
            table(
                "bs-score-history",
                &COLUMNS,
                &cells,
                None,
                None,
                &self.history_scroll,
                p,
                window,
            )
            .into_any_element()
        };
        (chart, list)
    }

    fn render_places(
        &self,
        rows: &[&PlaceSnapshot],
        p: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> (AnyElement, AnyElement) {
        const COLUMNS: [Column; 5] = [
            grow("Observed", 130.),
            fixed("Source", 72.),
            fixed("Place", 90.),
            fixed("Score", 90.),
            fixed("Parse", 72.),
        ];
        let mut distinct: Vec<i64> = rows
            .iter()
            .map(|row| row.place)
            .filter(|place| *place > 0)
            .collect();
        distinct.sort_unstable();
        distinct.dedup();
        let chart = if distinct.len() < 2 {
            empty_text(
                "Place chart appears here once screenshots show at least two different places.",
                p,
            )
        } else {
            let points = rows.iter().map(|row| {
                let text = format!("Place #{}", row.place);
                (row.source.clone(), row.observed_at.clone(), row.place, text)
            });
            history_chart("bs-place-chart", Self::series(points, p), "Place", true, p)
        };
        let cells: Vec<Vec<Cell>> = rows
            .iter()
            .map(|row| {
                value_cells(
                    [
                        format_observed_at(&row.observed_at),
                        source_text(&row.source),
                        positive(row.place, format!("#{}", row.place)),
                        positive(row.score, group_digits(row.score)),
                        row.parse_mode.clone(),
                    ],
                    [0, 1, 4],
                    p,
                )
            })
            .collect();
        let view = cx.weak_entity();
        let on_row: OnRow = Rc::new(move |index, event, window, cx| {
            if event.click_count() == 2 {
                let _ = view.update(cx, |this, cx| this.open_place(index, window, cx));
            }
        });
        let list = v_flex()
            .id("bs-place-history-tip")
            .size_full()
            .tooltip(crate::tooltip::hover(
                "Double-click a row to open the saved screenshot.",
            ))
            .child(table(
                "bs-place-history",
                &COLUMNS,
                &cells,
                None,
                Some(on_row),
                &self.history_scroll,
                p,
                window,
            ));
        (chart, list.into_any_element())
    }

    fn render_history(
        &self,
        p: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let label = self.charts.get(self.chart).map(|chart| &chart.label);
        let places = self.chart_rows(&self.places, |row| (&row.characteristic, row.difficulty));
        let place_tab = self.place_tab && !places.is_empty();
        let (chart, list) = if place_tab {
            self.render_places(&places, p, window, cx)
        } else {
            self.render_scores(p, window)
        };
        let muted = |text: String| {
            div()
                .flex_shrink_0()
                .text_xs()
                .text_color(p.text_secondary)
                .child(text)
        };
        v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap_2()
            .child(
                div()
                    .flex_shrink_0()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(match label {
                        Some(label) => format!("History · {label}"),
                        None => "History".into(),
                    }),
            )
            .child(muted(
                "Click a chart cell. Lines show PC / Quest score snapshots from sync.".into(),
            ))
            .child(muted(place_summary(&places)))
            .child(
                TabBar::new("bs-song-tabs")
                    .underline()
                    .flex_shrink_0()
                    .selected_index(usize::from(place_tab))
                    .child(Tab::new().label("Score history"))
                    .when(!places.is_empty(), |el| {
                        el.child(Tab::new().label("Place history"))
                    })
                    .on_click(cx.listener(|this, index: &usize, _, cx| {
                        this.place_tab = *index == 1;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .h(relative(0.42))
                    .flex_shrink_0()
                    .w_full()
                    .child(chart),
            )
            .child(v_flex().flex_1().min_h_0().w_full().child(list))
    }
}

fn empty_text(text: &'static str, p: &Palette) -> AnyElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .text_center()
        .text_sm()
        .text_color(p.text_secondary)
        .child(text)
        .into_any_element()
}

fn value_cells<const N: usize>(
    texts: [String; N],
    muted_columns: [usize; 3],
    p: &Palette,
) -> Vec<Cell> {
    texts
        .into_iter()
        .enumerate()
        .map(|(column, text)| {
            let muted = text == "—" || muted_columns.contains(&column);
            Cell::new(text, if muted { p.text_secondary } else { p.text })
        })
        .collect()
}

impl Render for SongView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::from_dark(Theme::global(cx).is_dark());
        let body = v_flex()
            .flex_1()
            .min_h_0()
            .p_3()
            .gap_3()
            .child(self.render_header(&p))
            .child(
                h_flex()
                    .id("bs-song-panes")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .items_stretch()
                    .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                        let Some(drag) = this.split_drag else {
                            return;
                        };
                        match crate::splitter::move_x(event) {
                            Some(x) => {
                                let most = f32::from(window.viewport_size().width) - RIGHT_MIN;
                                this.left_width = crate::splitter::clamp_size(
                                    drag.start_size + x - drag.start,
                                    LEFT_MIN,
                                    most,
                                );
                            }
                            None => this.split_drag = None,
                        }
                        cx.notify();
                    }))
                    .child(self.render_charts(&p, window, cx))
                    .child(crate::splitter::handle(
                        "bs-song-split",
                        p.accent,
                        cx.listener(|this, event: &MouseDownEvent, _, _| {
                            crate::splitter::begin(
                                &mut this.split_drag,
                                0,
                                0,
                                this.left_width,
                                crate::splitter::down_x(event),
                            );
                        }),
                    ))
                    .child(self.render_history(&p, window, cx)),
            )
            .child(
                h_flex()
                    .flex_shrink_0()
                    .justify_end()
                    .child(close_button("bs-song-close")),
            );
        let content =
            frame(&self.title, &self.focus, body, window, cx).children(self.lightbox.clone());
        crate::identity_menu::attach(window, cx, content)
    }
}

#[cfg(test)]
mod tests {
    use super::{place_summary, PlaceSnapshot};

    #[test]
    fn summary_takes_the_latest_place_of_each_device() {
        let row = |source: &str, place: i64, observed_at: &str| PlaceSnapshot {
            characteristic: "Standard".into(),
            difficulty: 3,
            source: source.into(),
            place,
            score: 0,
            observed_at: observed_at.into(),
            screenshot_relpath: String::new(),
            parse_mode: "ai".into(),
        };
        let rows = [
            row("quest", 1500, "2026-01-02T00:00:00+05:00"),
            row("quest", 900, "2026-03-02T00:00:00+05:00"),
        ];
        let text = place_summary(&rows.iter().collect::<Vec<_>>());
        assert!(
            text.starts_with("Latest places: QUEST: #900 · — · "),
            "{text}"
        );
        assert!(place_summary(&[]).starts_with("No leaderboard screenshots"));
    }
}
