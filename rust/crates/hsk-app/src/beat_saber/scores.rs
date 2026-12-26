//! Scores tab: filters, table with merged songs, and preview of place screenshots.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::Input;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::select::{SearchableVec, Select, SelectState};
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::{Icon, IndexPath, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::db::{resolve_place_screenshot, resolve_song_cover, ScoreRow};
use super::lightbox::{self, load_raster, Raster};
use super::{hexa, notification_badge_pad, px_f32, BeatSaberView, Palette};

const ROW_H: f32 = 43.;
const COVER: f32 = 28.;
/// Cover of a song that has several rows (Compare and Missing).
const GROUP_COVER: f32 = 80.;
const COLUMN_MIN: f32 = 48.;
/// The vertical scroll keeps this place for its bar.
const SCROLLBAR: f32 = 12.;
const PREVIEW_MIN: f32 = 280.;
const PREVIEW_PAD: f32 = 12.;

pub type Combo = Entity<SelectState<SearchableVec<String>>>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScoreMode {
    History,
    Missing,
    Compare,
    Places,
}

impl ScoreMode {
    const ALL: [Self; 4] = [Self::History, Self::Missing, Self::Compare, Self::Places];

    fn key(self) -> &'static str {
        match self {
            Self::History => "history",
            Self::Missing => "missing",
            Self::Compare => "compare",
            Self::Places => "places",
        }
    }

    fn caption(self) -> &'static str {
        match self {
            Self::History => "History: recent clear events from sync and import.",
            Self::Missing => {
                "Missing: charts below the Clear goal from Settings; goal-met rows stay pale."
            }
            Self::Compare => "Compare: PC vs Quest; charts with no clear on either stay pale.",
            Self::Places => "Places: leaderboard screenshots imported from Quest or PC.",
        }
    }

    fn song_column(self) -> usize {
        usize::from(self == Self::History)
    }

    /// One cover for all the rows of a song.
    fn is_grouped(self) -> bool {
        matches!(self, Self::Compare | Self::Missing)
    }
}

/// Place of a shown row among the rows of the same song.
#[derive(Clone, Copy)]
struct Line {
    band: bool,
    offset: usize,
    span: usize,
}

struct ColumnDrag {
    column: usize,
    start_x: f32,
    widths: Vec<f32>,
}

/// Rows of the table in the shown order.
#[derive(Default)]
pub struct ScoreTable {
    headers: Vec<String>,
    source_rows: Vec<ScoreRow>,
    rows: Vec<ScoreRow>,
    lines: Vec<Line>,
    new_levels: HashSet<String>,
    /// Column and descending order, one per mode.
    sort: [Option<(usize, bool)>; 4],
    /// Shares of the table width, one set per mode.
    widths: [Vec<f32>; 4],
    drag: Option<ColumnDrag>,
    selected: Option<usize>,
}

impl ScoreTable {
    fn fill(&mut self, mode: ScoreMode, headers: Vec<String>, rows: Vec<ScoreRow>) {
        let widths = &mut self.widths[mode as usize];
        if widths.len() != headers.len() {
            *widths = default_widths(&headers);
        }
        self.new_levels = rows
            .iter()
            .filter(|row| row.is_new)
            .map(|row| row.level_id.clone())
            .collect();
        self.headers = headers;
        self.source_rows = rows;
        self.arrange(mode);
    }

    fn arrange(&mut self, mode: ScoreMode) {
        self.rows.clone_from(&self.source_rows);
        if let Some((column, descending)) = self.sort[mode as usize] {
            let cell = |row: &ScoreRow| sort_key(row.cells.get(column).map_or("", String::as_str));
            self.rows.sort_by_cached_key(cell);
            if descending {
                self.rows.reverse();
            }
        }
        self.lines = lines_of(&self.rows);
    }

    fn click_header(&mut self, mode: ScoreMode, column: usize) {
        let sort = &mut self.sort[mode as usize];
        *sort = match *sort {
            Some((current, false)) if current == column => Some((column, true)),
            Some((current, true)) if current == column => None,
            _ => Some((column, false)),
        };
        self.selected = None;
        self.arrange(mode);
    }

    fn selected_row(&self) -> Option<&ScoreRow> {
        self.rows.get(self.selected?)
    }
}

/// Song titles need more place than ranks and numbers.
fn default_widths(headers: &[String]) -> Vec<f32> {
    let weights: Vec<f32> = headers
        .iter()
        .map(|title| match title.as_str() {
            "Song" => 2.2,
            "Pack" => 1.4,
            _ => 1.,
        })
        .collect();
    let sum: f32 = weights.iter().sum();
    weights.iter().map(|weight| weight / sum).collect()
}

fn lines_of(rows: &[ScoreRow]) -> Vec<Line> {
    let mut lines = Vec::with_capacity(rows.len());
    let mut band = false;
    for group in rows.chunk_by(|a, b| a.level_id == b.level_id) {
        band = !band;
        lines.extend((0..group.len()).map(|offset| Line {
            band,
            offset,
            span: group.len(),
        }));
    }
    lines
}

/// Numbers and dates sort by value and stand before texts.
#[derive(PartialEq)]
enum SortKey {
    Number(f64),
    Text(String),
}

impl Eq for SortKey {}

impl PartialOrd for SortKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SortKey {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Number(a), Self::Number(b)) => a.total_cmp(b),
            (Self::Number(_), Self::Text(_)) => Ordering::Less,
            (Self::Text(_), Self::Number(_)) => Ordering::Greater,
            (Self::Text(a), Self::Text(b)) => a.cmp(b),
        }
    }
}

fn sort_key(text: &str) -> SortKey {
    let text = text.trim();
    let bytes = text.as_bytes();
    if bytes.len() >= 10 && bytes[2] == b'.' && bytes[5] == b'.' && text.is_ascii() {
        let digits: String = [&text[6..10], &text[3..5], &text[..2], &text[10..]]
            .concat()
            .chars()
            .filter(char::is_ascii_digit)
            .collect();
        // Without the time the number is shorter, so it gets the missing digits.
        if let Ok(number) = format!("{digits:0<12}").parse() {
            return SortKey::Number(number);
        }
    }
    let number: String = text.chars().filter(|ch| !"#,".contains(*ch)).collect();
    match number.parse::<f64>() {
        Ok(number) if number.is_finite() => SortKey::Number(number),
        _ => SortKey::Text(text.to_lowercase()),
    }
}

/// Screenshot of the selected place.
pub struct Preview {
    path: PathBuf,
    /// `None` while it is loading, `Some(None)` when the file cannot be decoded.
    picture: Option<Option<Raster>>,
}

pub fn combo(items: &[&str], window: &mut Window, cx: &mut Context<BeatSaberView>) -> Combo {
    let items: Vec<String> = items.iter().map(|item| (*item).to_string()).collect();
    let state = cx.new(|cx| {
        SelectState::new(
            SearchableVec::new(items),
            Some(IndexPath::new(0)),
            window,
            cx,
        )
    });
    let mut shown = 0;
    cx.observe(&state, move |this, state, cx| {
        let row = chosen(&state, cx);
        if row != shown {
            shown = row;
            this.reload_scores(cx);
        }
    })
    .detach();
    state
}

fn chosen(state: &Combo, cx: &App) -> usize {
    state
        .read(cx)
        .selected_index(cx)
        .map_or(0, |index| index.row)
}

impl BeatSaberView {
    pub(super) fn reload_scores(&mut self, cx: &mut Context<Self>) {
        self.reload_config();
        let mode = self.score_mode;
        let search = self.search.read(cx).value().to_string();
        let source = ["best", "pc", "quest"][chosen(&self.combo_source, cx).min(2)];
        let difficulty = match chosen(&self.combo_difficulty, cx) {
            0 => None,
            index => Some(index as i32 - 1),
        };
        let (headers, rows) = if mode == ScoreMode::Places {
            let sort = ["best_place", "newest", "stale_first"][chosen(&self.combo_sort, cx).min(2)];
            self.db.score_places(source, difficulty, &search, sort)
        } else {
            self.db.score_rows(
                mode.key(),
                source,
                difficulty,
                self.require_fc,
                &search,
                &self.clear_goal,
                self.require_screenshot,
            )
        };
        self.table.fill(mode, headers, rows);
        let first = mode == ScoreMode::Places && !self.table.rows.is_empty();
        self.select_score(first.then_some(0), cx);
    }

    /// Wait until the user stops typing.
    pub(super) fn search_later(&mut self, cx: &mut Context<Self>) {
        self.search_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(300))
                .await;
            let _ = this.update(cx, |this, cx| this.reload_scores(cx));
        }));
    }

    fn select_score(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        self.table.selected = index;
        cx.notify();
        let path = self
            .table
            .selected_row()
            .filter(|_| self.score_mode == ScoreMode::Places)
            .and_then(|row| resolve_place_screenshot(&self.db.path, &row.screenshot_relpath));
        let Some(path) = path else {
            self.preview = None;
            return;
        };
        if self
            .preview
            .as_ref()
            .is_some_and(|preview| preview.path == path)
        {
            return;
        }
        self.preview = Some(Preview {
            path: path.clone(),
            picture: None,
        });
        cx.spawn(async move |this, cx| {
            let file = path.clone();
            let picture = cx
                .background_executor()
                .spawn(async move { load_raster(&file, 1600) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Some(preview) = this.preview.as_mut().filter(|item| item.path == path) {
                    preview.picture = Some(picture);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn open_screenshot(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        lightbox::open(self, |this| &mut this.lightbox, vec![path], 0, window, cx);
    }

    pub(super) fn render_score_filters(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.palette();
        let places = self.score_mode == ScoreMode::Places;
        let fill = crate::field_chrome::field_fill(cx);
        let label = |text: &'static str| div().text_sm().text_color(p.text_secondary).child(text);
        let combo = |state: &Combo, width: f32| {
            div()
                .w(px(width))
                .flex_shrink_0()
                .child(Select::new(state).bg(fill).w_full())
        };
        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(label("Source"))
                    .child(combo(&self.combo_source, 180.))
                    .child(label("Difficulty"))
                    .child(combo(&self.combo_difficulty, 120.))
                    .child(
                        div()
                            .id("bs-scores-search")
                            .w(px(220.))
                            .child(crate::field_chrome::wrap_tip(
                                &self.search,
                                window,
                                cx,
                                Input::new(&self.search)
                                    .prefix(crate::field_chrome::search_prefix(cx)),
                                Some("Filter Scores by song title or pack name"),
                                "Clear",
                            )),
                    )
                    .when(!places, |el| {
                        el.child(
                            Checkbox::new("strict-ss")
                                .label("Strict SS Full Combo")
                                .tooltip("Missing mode override: require SS Full Combo for every difficulty, ignoring the Clear goal from Settings.")
                                .checked(self.require_fc)
                                .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                    this.require_fc = *checked;
                                    this.reload_scores(cx);
                                })),
                        )
                    })
                    .when(places, |el| {
                        el.child(label("Sort")).child(combo(&self.combo_sort, 190.))
                    }),
            )
            .child(
                div()
                    .id("score-modes-tip")
                    .tooltip(crate::tooltip::hover(match self.score_mode {
                        ScoreMode::History => "Recent clear events from sync and import history.",
                        ScoreMode::Missing => {
                            "Highlight charts you still need; already cleared rows stay visible but pale."
                        }
                        ScoreMode::Compare => {
                            "Compare PC and Quest ranks; charts with no clear on either stay pale."
                        }
                        ScoreMode::Places => {
                            "Leaderboard places imported from screenshots, with freshness against local dat scores."
                        }
                    }))
                    .child(
                        TabBar::new("score-modes")
                            .underline()
                            .selected_index(self.score_mode as usize)
                            .children(
                                ["History", "Missing", "Compare", "Places"]
                                    .map(|title| Tab::new().label(title)),
                            )
                            .on_click(cx.listener(|this, index: &usize, _, cx| {
                                this.score_mode = ScoreMode::ALL[(*index).min(3)];
                                this.scores_scroll.set_offset(point(px(0.), px(0.)));
                                this.reload_scores(cx);
                            })),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(self.score_mode.caption()),
            )
    }

    fn preview_width(&self, window: &Window) -> f32 {
        let viewport = px_f32(window.viewport_size().width);
        crate::splitter::clamp_size(self.scores_preview_w, PREVIEW_MIN, viewport - 360.)
    }

    /// Width of all the columns.
    fn table_width(&self, window: &Window) -> f32 {
        let pane = px_f32(window.viewport_size().width) - SCROLLBAR;
        if self.score_mode == ScoreMode::Places {
            pane - self.preview_width(window) - crate::splitter::HANDLE_PX
        } else {
            pane
        }
    }

    fn drag_column(&mut self, event: &MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        let table_width = self.table_width(window).max(1.);
        let Some(drag) = &self.table.drag else {
            return;
        };
        let Some(x) = crate::splitter::move_x(event) else {
            self.table.drag = None;
            return;
        };
        let (left, right) = (drag.widths[drag.column], drag.widths[drag.column + 1]);
        let min = (COLUMN_MIN / table_width).min(left).min(right);
        let next = (left + (x - drag.start_x) / table_width)
            .min(left + right - min)
            .max(min);
        let mut widths = drag.widths.clone();
        widths[drag.column] = next;
        widths[drag.column + 1] = left + right - next;
        self.table.widths[self.score_mode as usize] = widths;
        cx.notify();
    }

    fn render_table_header(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let mode = self.score_mode;
        let widths = &self.table.widths[mode as usize];
        let sort = self.table.sort[mode as usize];
        let last = widths.len().saturating_sub(1);
        let mut header = h_flex()
            .w_full()
            .flex_shrink_0()
            .h(px(34.))
            .pr(px(SCROLLBAR))
            .border_b_1()
            .border_color(p.border)
            .bg(p.hover);
        for (column, title) in self.table.headers.iter().enumerate() {
            let arrow = sort
                .filter(|(current, _)| *current == column)
                .map(|(_, descending)| {
                    Icon::new(if descending {
                        LucideIcon::ChevronDown
                    } else {
                        LucideIcon::ChevronUp
                    })
                    .with_size(px(14.))
                    .text_color(p.accent_text)
                });
            header = header.child(
                h_flex()
                    .id(("bs-score-head", column))
                    .relative()
                    .w(relative(widths[column]))
                    .h_full()
                    .px_2()
                    .gap_1()
                    .items_center()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.table.click_header(mode, column);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_secondary)
                            .child(title.clone()),
                    )
                    .children(arrow)
                    .when(column < last, |el| {
                        el.child(
                            div()
                                .id(("bs-score-edge", column))
                                .absolute()
                                .right_0()
                                .top_0()
                                .h_full()
                                .w(px(7.))
                                .border_r_1()
                                .border_color(p.border)
                                .cursor(CursorStyle::ResizeLeftRight)
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                        cx.stop_propagation();
                                        let widths = this.table.widths[mode as usize].clone();
                                        this.table.drag = Some(ColumnDrag {
                                            column,
                                            start_x: crate::splitter::down_x(event),
                                            widths,
                                        });
                                    }),
                                ),
                        )
                    }),
            );
        }
        header
    }

    /// Cover and title. In grouped modes every row shows its slice of the whole group.
    fn render_song_cell(&self, index: usize, color: Hsla) -> AnyElement {
        let (row, line) = (&self.table.rows[index], self.table.lines[index]);
        let grouped = self.score_mode.is_grouped();
        if !grouped && line.offset > 0 {
            return div().into_any_element();
        }
        let height = if grouped {
            line.span as f32 * ROW_H
        } else {
            ROW_H
        };
        let edge = if grouped {
            (height - 8.).clamp(24., GROUP_COVER)
        } else {
            COVER
        };
        let cover = resolve_song_cover(&self.db.path, &row.level_id);
        let is_new = self.table.new_levels.contains(&row.level_id);
        h_flex()
            .absolute()
            .left(px(4.))
            .right(px(4.))
            .top(px(-(line.offset as f32) * ROW_H))
            .h(px(height))
            .items_center()
            .gap_2()
            .child(
                // The badge needs place at the top, so the picture itself is centered by a margin.
                div()
                    .flex_shrink_0()
                    .mt(px(-notification_badge_pad(edge)))
                    .child(self.cover_slot(cover, edge, is_new)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(color)
                    .when(height < ROW_H * 1.5, |el| el.truncate())
                    .child(row.cells[self.score_mode.song_column()].clone()),
            )
            .into_any_element()
    }

    fn render_score_row(
        &self,
        index: usize,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (row, line) = (&self.table.rows[index], self.table.lines[index]);
        let mode = self.score_mode;
        let color = if row.is_pale {
            p.text_secondary
        } else {
            p.text
        };
        let fill = if self.table.selected == Some(index) {
            p.selection
        } else {
            match (row.is_pale, line.band, self.dark) {
                (true, _, false) => hexa(0xEA_F1_F8, 0.43),
                (true, _, true) => hexa(0xFF_FF_FF, 0.02),
                (false, true, false) => hexa(0xF7_FA_FC, 1.),
                (false, false, false) => hexa(0xEE_F3_F8, 1.),
                (false, true, true) => hexa(0xFF_FF_FF, 0.05),
                (false, false, true) => hexa(0xFF_FF_FF, 0.09),
            }
        };
        let widths = &self.table.widths[mode as usize];
        let mut element = h_flex()
            .id(("bs-score", index))
            .w_full()
            .h_full()
            .overflow_hidden()
            .bg(fill)
            .cursor_pointer()
            .on_click(cx.listener({
                let level_id = row.level_id.clone();
                move |this, event: &ClickEvent, _, cx| {
                    this.select_score(Some(index), cx);
                    if event.click_count() == 2 {
                        this.open_song(&level_id, cx);
                    }
                }
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, _, cx| this.select_score(Some(index), cx)),
            )
            .context_menu({
                let view = cx.entity();
                let level_id = row.level_id.clone();
                let relpath = row.screenshot_relpath.clone();
                move |menu, _, cx| {
                    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                    let song = level_id.clone();
                    let menu = menu.item(crate::app_menu::view_item(
                        "Open song…",
                        LucideIcon::Music,
                        view.clone(),
                        move |this, _, cx| this.open_song(&song, cx),
                    ));
                    if mode != ScoreMode::Places {
                        return menu;
                    }
                    let file = resolve_place_screenshot(&view.read(cx).db.path, &relpath);
                    let missing = file.is_none();
                    let item = crate::app_menu::view_item(
                        "View screenshot…",
                        LucideIcon::Image,
                        view.clone(),
                        move |this, window, cx| {
                            if let Some(file) = file.clone() {
                                this.open_screenshot(file, window, cx);
                            }
                        },
                    );
                    menu.item(item.disabled(missing))
                }
            });
        for (column, cell) in row.cells.iter().enumerate() {
            let slot = div()
                .relative()
                .w(relative(widths.get(column).copied().unwrap_or(0.)))
                .h_full()
                .overflow_hidden()
                .flex()
                .items_center();
            element = element.child(if column == mode.song_column() {
                slot.child(self.render_song_cell(index, color))
            } else {
                slot.px_2().child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_xs()
                        .text_color(color)
                        .child(cell.clone()),
                )
            });
        }
        element.when(self.table.selected == Some(index), |el| {
            // The soft fill alone looks almost like a band.
            el.relative().child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .h_full()
                    .w(px(3.))
                    .bg(p.accent),
            )
        })
    }

    pub(super) fn render_scores(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.palette();
        let count = self.table.rows.len();
        for index in crate::scroll_pane::row_range(&self.scores_scroll, window, ROW_H, count) {
            let level_id = &self.table.rows[index].level_id;
            if let Some(path) = resolve_song_cover(&self.db.path, level_id) {
                self.request_cover(path, cx);
            }
        }
        let header = self.render_table_header(&p, cx).into_any_element();
        let rows = crate::scroll_pane::rows(&self.scores_scroll, window, ROW_H, count, |index| {
            self.render_score_row(index, &p, cx)
        })
        .into_any_element();
        let places = self.score_mode == ScoreMode::Places;
        let preview_w = self.preview_width(window);
        h_flex()
            .id("bs-scores-panes")
            .size_full()
            .items_start()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
                this.drag_column(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.table.drag = None;
                    this.end_split(cx);
                }),
            )
            .child(v_flex().flex_1().min_w_0().h_full().child(header).child(
                crate::scroll_pane::vertical("scores-table", &self.scores_scroll, rows),
            ))
            .when(places, |el| {
                el.child(crate::splitter::handle(
                    "bs-scores-h0",
                    p.accent,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        crate::splitter::begin(
                            &mut this.split_drag,
                            1,
                            0,
                            preview_w,
                            crate::splitter::down_x(event),
                        );
                        cx.notify();
                    }),
                ))
                .child(self.render_preview(preview_w, window, cx))
            })
    }

    fn render_preview(
        &self,
        width: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.palette();
        let row = self.table.selected_row();
        let picture = self.preview.as_ref().and_then(|item| item.picture.as_ref());
        let hint = match (&self.preview, row, picture) {
            (Some(preview), _, Some(None)) => format!(
                "Could not load screenshot:\n{}",
                super::ingest::file_name(&preview.path)
            ),
            (Some(_), _, None) => "Loading…".into(),
            (None, Some(_), _) => "Screenshot file was not found on disk.".into(),
            _ => "Select a place row to preview its screenshot.".to_string(),
        };
        let caption = row.map(|row| {
            let cell = |index: usize| row.cells.get(index).map_or("", String::as_str);
            [cell(0), cell(2), cell(4), &cell(3).to_uppercase()]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" · ")
        });
        let place = match picture {
            Some(Some(raster)) => {
                let max_height = px_f32(window.viewport_size().height) - 300.;
                let (w, h) = raster.fit(width - 2. * PREVIEW_PAD - 24., max_height.max(100.));
                let path = self.preview.as_ref().map(|item| item.path.clone());
                div()
                    .id("bs-preview-picture")
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        if event.click_count() == 2 {
                            if let Some(path) = path.clone() {
                                this.open_screenshot(path, window, cx);
                            }
                        }
                    }))
                    .child(img(raster.image.clone()).w(px(w)).h(px(h)))
                    .into_any_element()
            }
            _ => div()
                .text_sm()
                .text_center()
                .text_color(p.text_secondary)
                .child(hint)
                .into_any_element(),
        };
        let loaded = matches!(picture, Some(Some(_)));
        div()
            .w(px(width))
            .flex_shrink_0()
            .h_full()
            .p(px(PREVIEW_PAD))
            .child(
                v_flex()
                    .size_full()
                    .p_3()
                    .gap_2()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .children(caption.map(|text| div().text_sm().text_color(p.text).child(text)))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_h_0()
                            .overflow_hidden()
                            .items_center()
                            .justify_center()
                            .child(place),
                    )
                    .when(loaded, |el| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(p.text_secondary)
                                .child("Double-click to open fullscreen."),
                        )
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::{sort_key, ScoreMode, ScoreRow, ScoreTable};

    fn row(level: &str, score: &str) -> ScoreRow {
        ScoreRow {
            level_id: level.into(),
            cells: vec![level.into(), score.into()],
            is_pale: false,
            is_new: false,
            screenshot_relpath: String::new(),
        }
    }

    #[test]
    fn values_sort_before_texts() {
        let sorted = |cells: &[&str]| {
            let mut cells: Vec<String> = cells.iter().map(|cell| (*cell).to_string()).collect();
            cells.sort_by_cached_key(|cell| sort_key(cell));
            cells
        };
        assert_eq!(
            sorted(&["—", "1,200", "#9", "#10"]),
            ["#9", "#10", "1,200", "—"]
        );
        assert_eq!(
            sorted(&["01.02.2026 10:00", "31.12.2025 23:59", "01.02.2026"]),
            ["31.12.2025 23:59", "01.02.2026", "01.02.2026 10:00"]
        );
    }

    #[test]
    fn header_clicks_go_through_three_orders() {
        let mut table = ScoreTable::default();
        let rows = vec![row("b", "20"), row("b", "3"), row("a", "100")];
        table.fill(
            ScoreMode::Compare,
            vec!["Song".into(), "Score".into()],
            rows,
        );
        let scores = |table: &ScoreTable| -> Vec<String> {
            table.rows.iter().map(|row| row.cells[1].clone()).collect()
        };
        assert_eq!(table.lines[1].offset, 1);
        assert_eq!(table.lines[0].span, 2);
        assert_ne!(table.lines[0].band, table.lines[2].band);
        table.click_header(ScoreMode::Compare, 1);
        assert_eq!(scores(&table), ["3", "20", "100"]);
        table.click_header(ScoreMode::Compare, 1);
        assert_eq!(scores(&table), ["100", "20", "3"]);
        table.click_header(ScoreMode::Compare, 1);
        assert_eq!(scores(&table), ["20", "3", "100"]);
    }
}
