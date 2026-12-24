//! GPUI Beat Saber tracker — Python `apps/beat_saber` parity.

mod db;
mod ingest;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::identity_menu::{div, h_flex, v_flex};
use db::{
    clear_goal_from_config, clear_goal_require_screenshot_from_config, clear_status_kind,
    ensure_clear_goal_require_screenshot_setting, goal_label, list_songs_without_covers,
    new_clear_window, resolve_db_path, resolve_pack_cover, resolve_place_screenshot,
    resolve_song_cover, song_cover_stats, source_summary, BeatSaberDb, ChartProgress,
    ClearGoalReport, PackSong, PackSummary, ScoreRow, SourceStat, SummaryStats,
};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::radio::Radio;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Icon, Sizable as _, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use image::{Frame, ImageReader, RgbaImage};
use ingest::{
    adb_devices, archive_place_screenshot, backup_database, backup_root, clear_pack_cover,
    download_missing_covers, export_pc_saves, export_quest_saves, has_dedicated_pack_cover,
    import_pc_saves, ingest_backup_folder, ingest_player_data, pc_saves_dir, resolve_adb,
    seed_official_catalog, set_pack_cover_from_file, sync_quest,
};
use smallvec::SmallVec;

pub const WINDOW_TITLE: &str = "Beat Saber tracker";
const ALBUM_ICON: f32 = 128.;
/// Longest side of a cover decoded for the score tables. Source files are 640 px.
const COVER_THUMB_PX: u32 = 256;
const SONG_COVER: f32 = 72.;
const PACK_COVER: f32 = 96.;
const ALBUM_GRID_GAP: f32 = 8.;
const NEW_CLEAR_BG: u32 = 0xDF_F6_DD;
const NEW_CLEAR_BG_DARK: u32 = 0x39_3D_1B;
const NEW_CLEAR_BADGE: u32 = 0x4C_AF_50;
const NEW_SCORE_BG: u32 = 0xFF_F4_CE;
const NEW_SCORE_BG_DARK: u32 = 0x3D_32_1A;
const BRAND_INK: u32 = 0x2A_56_87;
const RANK_DANGER: u32 = 0xCC_58_4C;
const RANK_CAUTION: u32 = 0xC4_7D_1A;
const CARD_RADIUS: f32 = 8.;

struct Palette {
    window_bg: Hsla,
    titlebar_bg: Hsla,
    tile_bg: Hsla,
    border: Hsla,
    text: Hsla,
    text_secondary: Hsla,
    accent: Hsla,
    selection: Hsla,
    hover: Hsla,
}

impl Palette {
    fn from_dark(dark: bool) -> Self {
        if dark {
            Self {
                window_bg: hexa(0x20_20_20, 0.40),
                titlebar_bg: hexa(0x1C_1C_1C, 0.0),
                tile_bg: hexa(0x2A_2A_2A, 0.72),
                border: hexa(0xFF_FF_FF, 0.08),
                text: hexa(0xFF_FF_FF, 0.92),
                text_secondary: hexa(0xFF_FF_FF, 0.62),
                accent: hexa(0x3A_78_BC, 1.0),
                selection: hexa(0x2A_4A_6A, 0.85),
                hover: hexa(0x33_33_33, 0.7),
            }
        } else {
            Self {
                window_bg: crate::caption_chrome::light_window_bg(),
                titlebar_bg: hexa(0xF3_F3_F3, 0.0),
                tile_bg: hexa(0xFF_FF_FF, 0.92),
                border: hexa(0xE0_E0_E0, 1.0),
                text: hexa(0x1A_1A_1A, 0.94),
                text_secondary: hexa(0x5C_63_70, 1.0),
                accent: hexa(0x3A_78_BC, 1.0),
                selection: hexa(0xEA_F1_F8, 1.0),
                hover: hexa(0xF3_F7_FB, 1.0),
            }
        }
    }
}

fn new_clear_bg(dark: bool) -> u32 {
    if dark {
        NEW_CLEAR_BG_DARK
    } else {
        NEW_CLEAR_BG
    }
}

fn dialog_fill(dark: bool) -> Hsla {
    if dark {
        rgb(0x20_20_20).into()
    } else {
        rgb(0xFF_FF_FF).into()
    }
}

fn hexa(hex: u32, a: f32) -> Hsla {
    let mut color = rgb(hex);
    color.a = a;
    color.into()
}

fn px_f32(value: Pixels) -> f32 {
    value.into()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Albums,
    Scores,
    Charts,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ScoreMode {
    History,
    Missing,
    Compare,
    Places,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ChartKind {
    ClearGoal,
    Heatmap,
    Calories,
}

struct SongDetailState {
    level_id: String,
    title: String,
    pack: String,
    charts: Vec<ChartProgress>,
    history: Vec<String>,
    places: Vec<String>,
}

pub struct BeatSaberView {
    caption_icon: PathBuf,
    project_root: PathBuf,
    dark: bool,
    db: BeatSaberDb,
    clear_goal: String,
    require_screenshot: bool,
    page: Page,
    score_mode: ScoreMode,
    chart_kind: ChartKind,
    source: String,
    difficulty: Option<i32>,
    require_fc: bool,
    place_sort: String,
    search: Entity<InputState>,
    summary: SummaryStats,
    packs: Vec<PackSummary>,
    selected_pack: Option<String>,
    pack_songs: Vec<PackSong>,
    score_headers: Vec<String>,
    score_rows: Vec<ScoreRow>,
    selected_score: Option<usize>,
    report: Option<ClearGoalReport>,
    activity: BTreeMap<String, i64>,
    heatmap_year: i32,
    status: String,
    cover_cached: usize,
    cover_total: usize,
    missing_covers: Option<Vec<(String, String)>>,
    song_detail: Option<SongDetailState>,
    covers: HashMap<String, Arc<RenderImage>>,
    /// Score covers that are being decoded in the background.
    covers_pending: HashSet<String>,
    busy: bool,
    album_detail_w: f32,
    album_detail_dragged: bool,
    scores_preview_w: f32,
    chart_filter_w: f32,
    split_drag: Option<crate::splitter::Drag>,
    albums_scroll: ScrollHandle,
    album_detail_scroll: ScrollHandle,
    scores_scroll: ScrollHandle,
    charts_scroll: ScrollHandle,
    covers_scroll: ScrollHandle,
    _f1_help: Subscription,
}

impl BeatSaberView {
    fn new(
        caption_icon: PathBuf,
        project_root: PathBuf,
        dark: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Theme::change(
            if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            Some(window),
            cx,
        );
        window.on_window_should_close(cx, |_window, _cx| {
            hsk_win::hide_gpui_window(WINDOW_TITLE);
            false
        });
        crate::fonts::apply_ui_font(cx);
        ensure_clear_goal_require_screenshot_setting(&project_root);
        let config = crate::config::load_app_config(&project_root).unwrap_or(VALUE_NULL);
        let db_path = resolve_db_path(&config);
        let db = BeatSaberDb::open(db_path, new_clear_window(&config));
        let _ = seed_official_catalog(&project_root, &db.path);
        let seed_message = if db.needs_first_run_seed() {
            let folder = backup_root(&config);
            let imported = ingest_backup_folder(&project_root, &db.path, &folder);
            format!("Seeded from backups. {}", imported.message)
        } else {
            String::new()
        };
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search song or pack…"));
        cx.subscribe(&search, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) && this.page == Page::Scores {
                this.reload_scores(cx);
                cx.notify();
            }
        })
        .detach();
        let mut view = Self {
            caption_icon,
            project_root,
            dark,
            db,
            clear_goal: clear_goal_from_config(&config),
            require_screenshot: clear_goal_require_screenshot_from_config(&config),
            page: Page::Albums,
            score_mode: ScoreMode::History,
            chart_kind: ChartKind::ClearGoal,
            source: "best".into(),
            difficulty: None,
            require_fc: false,
            place_sort: "best_place".into(),
            search,
            summary: SummaryStats {
                official_songs: 0,
                clears_pc: 0,
                clears_quest: 0,
                fc_pc: 0,
                fc_quest: 0,
                missing_standard: 0,
                sync_runs: 0,
            },
            packs: Vec::new(),
            selected_pack: None,
            pack_songs: Vec::new(),
            score_headers: Vec::new(),
            score_rows: Vec::new(),
            selected_score: None,
            report: None,
            activity: BTreeMap::new(),
            heatmap_year: 2026,
            status: String::new(),
            cover_cached: 0,
            cover_total: 0,
            missing_covers: None,
            song_detail: None,
            covers: HashMap::new(),
            covers_pending: HashSet::new(),
            busy: false,
            album_detail_w: 420.,
            album_detail_dragged: false,
            scores_preview_w: 360.,
            chart_filter_w: 200.,
            split_drag: None,
            albums_scroll: ScrollHandle::new(),
            album_detail_scroll: ScrollHandle::new(),
            scores_scroll: ScrollHandle::new(),
            charts_scroll: ScrollHandle::new(),
            covers_scroll: ScrollHandle::new(),
            _f1_help: crate::app_menu::bind_f1_shortcuts(
                cx,
                window,
                "Beat Saber tracker",
                crate::app_menu::tracker_shortcuts(&[]),
                |this: &Self| this.dark,
            ),
        };
        view.reload_all();
        if !seed_message.is_empty() {
            view.status = seed_message;
        }
        view.start_cover_fetch(cx);
        view
    }

    fn start_cover_fetch(&mut self, cx: &mut Context<Self>) {
        let skip = std::env::var("HSK_SKIP_COVER_FETCH").is_ok_and(|value| {
            matches!(value.trim().to_lowercase().as_str(), "1" | "true" | "yes")
        });
        if skip || self.cover_total == 0 || self.cover_cached >= self.cover_total {
            return;
        }
        self.run_job("Downloading song covers…", cx, move |_, db_path| {
            let db = BeatSaberDb::open(db_path, 7);
            download_missing_covers(&db).message
        });
    }

    fn open_song_detail(&mut self, level_id: &str, cx: &mut Context<Self>) {
        let Some((title, pack, charts)) = self.db.song_detail(level_id) else {
            self.status = "Song not found.".into();
            cx.notify();
            return;
        };
        let history = self.db.song_clear_history(level_id);
        let places = self.db.song_place_history(level_id);
        if let Some(path) = resolve_song_cover(&self.db.path, level_id) {
            self.load_cover(&path);
        }
        self.song_detail = Some(SongDetailState {
            level_id: level_id.to_string(),
            title,
            pack,
            charts,
            history,
            places,
        });
        cx.notify();
    }

    fn set_album_cover(&mut self, pack: String, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(format!("Set album cover — {pack}").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if set_pack_cover_from_file(&this.db.path, &pack, &path) {
                    this.status = format!("Saved album cover for {pack}");
                    this.covers.clear();
                    this.reload_albums();
                } else {
                    this.status = format!("Could not save cover for {pack}");
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        crate::caption_chrome::toggle_cached_theme(&mut self.dark, cx);
        cx.notify();
    }

    fn drag_split(&mut self, event: &MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        let Some(drag) = self.split_drag else {
            return;
        };
        let Some(x) = crate::splitter::move_x(event) else {
            self.end_split(window, cx);
            return;
        };
        let viewport = px_f32(window.viewport_size().width);
        // Right-hand panes grow when the handle moves left.
        let next = drag.start_size - (x - drag.start);
        match drag.key {
            0 => self.album_detail_w = crate::splitter::clamp_size(next, 240., viewport - 360.),
            1 => self.scores_preview_w = crate::splitter::clamp_size(next, 220., viewport - 360.),
            2 => {
                let left = drag.start_size + (x - drag.start);
                self.chart_filter_w = crate::splitter::clamp_size(left, 160., viewport - 360.);
            }
            _ => {}
        }
        cx.notify();
    }

    fn end_split(&mut self, _window: &Window, cx: &mut Context<Self>) {
        if self.split_drag.take().is_some() {
            cx.notify();
        }
    }

    fn reload_albums(&mut self) {
        self.packs = self.db.list_packs();
        if self.selected_pack.is_none() {
            self.selected_pack = self.packs.first().map(|pack| pack.pack.clone());
        }
        if let Some(pack) = self.selected_pack.clone() {
            self.pack_songs = self.db.list_pack_songs(&pack);
            self.ensure_pack_covers(&pack);
        }
    }

    fn reload_goal_settings(&mut self) {
        if let Some(config) = crate::config::load_app_config(&self.project_root) {
            self.clear_goal = clear_goal_from_config(&config);
            self.require_screenshot = clear_goal_require_screenshot_from_config(&config);
        }
    }

    fn reload_all(&mut self) {
        self.reload_goal_settings();
        self.summary = self
            .db
            .summary_stats(&self.clear_goal, self.require_screenshot);
        let (cached, total) = song_cover_stats(&self.db);
        self.cover_cached = cached;
        self.cover_total = total;
        match self.page {
            Page::Albums => self.reload_albums(),
            Page::Scores => self.reload_scores_text(""),
            Page::Charts => self.reload_charts(),
        }
    }

    fn open_missing_covers(&mut self, cx: &mut Context<Self>) {
        if self.cover_total == 0 {
            return;
        }
        if self.cover_cached >= self.cover_total {
            self.status = "Song covers: every official song already has a cached cover.".into();
            self.missing_covers = None;
            cx.notify();
            return;
        }
        let missing = list_songs_without_covers(&self.db);
        self.missing_covers = Some(missing);
        cx.notify();
    }

    fn reload_scores(&mut self, cx: &App) {
        let search = self.search.read(cx).value().to_string();
        self.reload_scores_text(&search);
    }

    fn reload_scores_text(&mut self, search: &str) {
        self.reload_goal_settings();
        let mode = match self.score_mode {
            ScoreMode::History => "history",
            ScoreMode::Missing => "missing",
            ScoreMode::Compare => "compare",
            ScoreMode::Places => "places",
        };
        let (headers, mut rows) = if self.score_mode == ScoreMode::Places {
            self.db
                .score_places(&self.source, self.difficulty, search, &self.place_sort)
        } else {
            self.db.score_rows(
                mode,
                &self.source,
                self.difficulty,
                self.require_fc,
                search,
                &self.clear_goal,
                self.require_screenshot,
            )
        };
        if rows.len() > 800 {
            rows.truncate(800);
        }
        self.score_headers = headers;
        self.score_rows = rows;
        if self
            .selected_score
            .is_some_and(|index| index >= self.score_rows.len())
        {
            self.selected_score = None;
        }
    }

    fn reload_charts(&mut self) {
        self.reload_goal_settings();
        self.report = Some(
            self.db
                .clear_goal_report(&self.clear_goal, self.require_screenshot),
        );
        self.activity = if self.chart_kind == ChartKind::Calories {
            let config = crate::config::load_app_config(&self.project_root).unwrap_or(VALUE_NULL);
            let path = config
                .get("sqlite_fitness")
                .and_then(|value| value.as_str())
                .map(PathBuf::from);
            path.filter(|path| path.is_file())
                .map(|path| BeatSaberDb::kcal_by_day(&path))
                .unwrap_or_default()
        } else {
            self.db.clear_activity_by_day()
        };
        if let Some(year) = self
            .activity
            .keys()
            .filter_map(|day| day.get(..4)?.parse().ok())
            .max()
        {
            if self.heatmap_year < 2000 {
                self.heatmap_year = year;
            }
        }
    }

    fn ensure_pack_covers(&mut self, pack: &str) {
        if let Some(summary) = self.packs.iter().find(|row| row.pack == pack) {
            if let Some(path) = resolve_pack_cover(&self.db.path, pack, &summary.song_level_ids) {
                self.load_cover(&path);
            }
        }
        let song_ids: Vec<String> = self
            .pack_songs
            .iter()
            .map(|song| song.level_id.clone())
            .collect();
        for level_id in song_ids {
            if let Some(path) = resolve_song_cover(&self.db.path, &level_id) {
                self.load_cover(&path);
            }
        }
    }

    fn load_cover(&mut self, path: &Path) {
        let key = path.display().to_string();
        if self.covers.contains_key(&key) {
            return;
        }
        if let Some(image) = raster_file(path, None) {
            self.covers.insert(key, image);
        }
    }

    /// Decode a score cover off the UI thread, so scrolling does not wait for it.
    fn request_cover(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let key = path.display().to_string();
        if self.covers.contains_key(&key) || !self.covers_pending.insert(key.clone()) {
            return;
        }
        cx.spawn(async move |this, cx| {
            let image = cx
                .background_executor()
                .spawn(async move { raster_file(&path, Some(COVER_THUMB_PX)) })
                .await;
            let _ = this.update(cx, |this, cx| {
                // A file that cannot be decoded stays pending: retrying it on every
                // frame would never succeed.
                if let Some(image) = image {
                    this.covers_pending.remove(&key);
                    this.covers.insert(key, image);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn cover_el(&self, path: Option<PathBuf>, size: f32) -> AnyElement {
        self.cover_image(path, size)
    }

    fn cover_image(&self, path: Option<PathBuf>, size: f32) -> AnyElement {
        if let Some(path) = path {
            if let Some(image) = self.covers.get(&path.display().to_string()) {
                return img(image.clone())
                    .size(px(size))
                    .rounded(px(4.))
                    .object_fit(ObjectFit::Cover)
                    .into_any_element();
            }
        }
        div()
            .size(px(size))
            .rounded(px(4.))
            .bg(self.palette().hover)
            .flex()
            .items_center()
            .justify_center()
            .child(
                Icon::new(LucideIcon::Library)
                    .with_size(px((size * 0.42).max(16.)))
                    .text_color(self.palette().accent),
            )
            .into_any_element()
    }

    fn cover_slot(&self, path: Option<PathBuf>, edge: f32, show_badge: bool) -> impl IntoElement {
        let pad = notification_badge_pad(edge);
        let slot = edge + pad;
        let badge = badge_diameter(edge);
        let key = path
            .as_ref()
            .and_then(|item| item.to_str())
            .unwrap_or("cover")
            .to_string();
        div()
            .id(SharedString::from(format!("bs-cover-{key}-{edge}")))
            .relative()
            .w(px(slot))
            .h(px(slot))
            .flex_shrink_0()
            .when(show_badge, |el| {
                el.tooltip(crate::tooltip::hover("New clears from recent device syncs"))
            })
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(pad))
                    .child(self.cover_image(path, edge)),
            )
            .when(show_badge, |el| {
                el.child(
                    div()
                        .absolute()
                        .left(px(edge - badge / 2.))
                        .top(px(pad - badge / 2.))
                        .w(px(badge + 4.))
                        .h(px(badge + 4.))
                        .rounded_full()
                        .bg(rgb(0xFF_FF_FF))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .w(px(badge))
                                .h(px(badge))
                                .rounded_full()
                                .bg(rgb(NEW_CLEAR_BADGE)),
                        ),
                )
            })
    }

    fn run_job(
        &mut self,
        label: &str,
        cx: &mut Context<Self>,
        job: impl FnOnce(PathBuf, PathBuf) -> String + Send + 'static,
    ) {
        if self.busy {
            self.status = "Another operation is already running.".into();
            cx.notify();
            return;
        }
        self.busy = true;
        self.status = label.into();
        cx.notify();
        let root = self.project_root.clone();
        let db_path = self.db.path.clone();
        let cover_job = label.contains("cover");
        let (cancel, toast) = if cover_job {
            crate::toast::begin_progress(cx, label, 0)
        } else {
            crate::toast::begin_countdown(cx, label)
        };
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let message = cx
                .background_spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let message = job(root, db_path);
                    crate::job_cancel::clear();
                    message
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                crate::toast::close(cx, toast);
                this.busy = false;
                if cancel.is_cancelled() || message == "Command cancelled" {
                    this.status = "Cancelled".into();
                    crate::toast::show(cx, "Cancelled", 1800, true);
                    cx.notify();
                    return;
                }
                this.status = message;
                this.reload_all();
                cx.notify();
            });
        })
        .detach();
    }

    fn render_titlebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let content_w = (px_f32(window.viewport_size().width)
            - crate::caption_chrome::TITLEBAR_CONTROLS_W)
            .max(200.);
        crate::caption_chrome::caption_title_bar()
            .h(px(crate::caption_chrome::CAPTION_ROW_PX))
            .bg(p.titlebar_bg)
            .border_color(gpui_kit::transparent_black())
            .child(
                h_flex()
                    .id("bs-caption")
                    .h_full()
                    .w(px(content_w))
                    .min_w_0()
                    .pr_1()
                    .gap_2()
                    .items_center()
                    .overflow_hidden()
                    .child(crate::caption_chrome::caption_icon_button(
                        self.caption_icon.clone(),
                        p.text,
                        WINDOW_TITLE,
                        window,
                    ))
                    .child(crate::caption_chrome::caption_title(
                        "Beat Saber tracker - Harrix Swiss Knife",
                        p.text,
                    ))
                    .child(crate::caption_chrome::caption_tabs(
                        "bs-tabs",
                        ["Albums", "Scores", "Charts"],
                        match self.page {
                            Page::Albums => 0,
                            Page::Scores => 1,
                            Page::Charts => 2,
                        },
                        p.text_secondary,
                        p.text,
                        p.accent,
                        cx.listener(|this, index: &usize, _, cx| {
                            this.page = match *index {
                                1 => Page::Scores,
                                2 => Page::Charts,
                                _ => Page::Albums,
                            };
                            this.reload_goal_settings();
                            this.summary = this
                                .db
                                .summary_stats(&this.clear_goal, this.require_screenshot);
                            match this.page {
                                Page::Albums => this.reload_albums(),
                                Page::Scores => this.reload_scores(cx),
                                Page::Charts => this.reload_charts(),
                            }
                            cx.notify();
                        }),
                    ))
                    .child(div().flex_1())
                    .child(self.render_app_menus(cx))
                    .child(crate::caption_chrome::caption_theme_toggle(
                        "bs-theme",
                        "bs-theme-btn",
                        self.dark,
                        p.text,
                        cx.listener(|this, _, _, cx| this.toggle_theme(cx)),
                    )),
            )
    }

    fn render_app_menus(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let dark = self.dark;
        let root = self.project_root.clone();
        let db_path = Some(self.db.path.clone());
        crate::app_menu::menu_bar_items(vec![
            crate::app_menu::menu_button("bs-menu-file", "File", {
                let root = root.clone();
                move |menu, _, _| {
                    crate::app_menu::file_menu(
                        menu,
                        Vec::new(),
                        db_path.clone(),
                        "beat_saber",
                        "Beat Saber tracker settings",
                        root.clone(),
                        dark,
                        |_cx| {
                            hsk_win::hide_gpui_window(WINDOW_TITLE);
                        },
                    )
                }
            }),
            crate::app_menu::menu_button("bs-menu-sync", "Sync", {
                let view = view.clone();
                move |menu, _, _| {
                    menu.item(crate::app_menu::view_item_neutral(
                        "Sync from PC",
                        LucideIcon::Monitor,
                        view.clone(),
                        |this, _, cx| {
                            let root = this.project_root.clone();
                            this.run_job(
                                "Syncing Beat Saber clears from PC…",
                                cx,
                                move |_, db_path| {
                                    let player = pc_saves_dir().join("PlayerData.dat");
                                    if !player.is_file() {
                                        return format!(
                                            "PlayerData.dat not found:\n{}",
                                            player.display()
                                        );
                                    }
                                    ingest_player_data(
                                        &root,
                                        &db_path,
                                        &player,
                                        "pc",
                                        "sync from PC",
                                        None,
                                        None,
                                    )
                                    .message
                                },
                            );
                        },
                    ))
                    .item(crate::app_menu::view_item_neutral(
                        "Sync from Quest",
                        LucideIcon::RectangleGoggles,
                        view.clone(),
                        |this, _, cx| this.sync_from_quest(cx),
                    ))
                    .item(crate::app_menu::view_item_neutral(
                        "Import PC places…",
                        LucideIcon::ImageUp,
                        view.clone(),
                        |this, _, cx| this.import_pc_places(cx),
                    ))
                    .item(crate::app_menu::view_item_neutral(
                        "Import Quest places…",
                        LucideIcon::Camera,
                        view.clone(),
                        |this, _, cx| this.import_quest_places(cx),
                    ))
                    .item(crate::app_menu::view_item_neutral(
                        "Import backups…",
                        LucideIcon::FolderInput,
                        view.clone(),
                        |this, _, cx| {
                            let root = this.project_root.clone();
                            this.run_job(
                                "Importing Beat Saber backups…",
                                cx,
                                move |_, db_path| {
                                    let config =
                                        crate::config::load_app_config(&root).unwrap_or(VALUE_NULL);
                                    ingest_backup_folder(&root, &db_path, &backup_root(&config))
                                        .message
                                },
                            );
                        },
                    ))
                    .item(crate::app_menu::view_item_neutral(
                        "Refresh catalog",
                        LucideIcon::Library,
                        view.clone(),
                        |this, _, cx| {
                            let root = this.project_root.clone();
                            this.run_job("Refreshing catalog…", cx, move |_, db_path| {
                                seed_official_catalog(&root, &db_path).message
                            });
                        },
                    ))
                    .item(crate::app_menu::view_item_neutral(
                        "Download song covers…",
                        LucideIcon::ImageDown,
                        view.clone(),
                        |this, _, cx| {
                            this.run_job("Downloading song covers…", cx, |_, db_path| {
                                let db = BeatSaberDb::open(db_path, 3);
                                download_missing_covers(&db).message
                            });
                        },
                    ))
                    .item(crate::app_menu::view_item_neutral(
                        "Refresh views",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, _, cx| {
                            this.reload_all();
                            this.status = "Views refreshed.".into();
                            cx.notify();
                        },
                    ))
                }
            }),
            crate::app_menu::menu_button("bs-menu-saves", "Saves", {
                let view = view.clone();
                move |menu, _, _| {
                    menu.item(crate::app_menu::view_item_neutral(
                        "Export from PC…",
                        LucideIcon::HardDriveUpload,
                        view.clone(),
                        |this, _, cx| {
                            let root = this.project_root.clone();
                            this.run_job("Exporting PC saves…", cx, move |_, db_path| {
                                let config =
                                    crate::config::load_app_config(&root).unwrap_or(VALUE_NULL);
                                export_pc_saves(&root, &db_path, &config).message
                            });
                        },
                    ))
                    .item(crate::app_menu::view_item_neutral(
                        "Export from Quest…",
                        LucideIcon::Upload,
                        view.clone(),
                        |this, _, cx| this.export_quest(cx),
                    ))
                    .item(crate::app_menu::view_item_neutral(
                        "Import to PC…",
                        LucideIcon::HardDriveDownload,
                        view.clone(),
                        |this, _, cx| this.import_save_zip(cx, false),
                    ))
                    .item(crate::app_menu::view_item_neutral(
                        "Import to Quest…",
                        LucideIcon::Download,
                        view.clone(),
                        |this, _, cx| this.import_save_zip(cx, true),
                    ))
                    .item(crate::app_menu::view_item_neutral(
                        "Backup DB",
                        LucideIcon::DatabaseBackup,
                        view.clone(),
                        |this, _, cx| {
                            let root = this.project_root.clone();
                            this.run_job(
                                "Backing up Beat Saber database…",
                                cx,
                                move |_, db_path| {
                                    let config =
                                        crate::config::load_app_config(&root).unwrap_or(VALUE_NULL);
                                    backup_database(&db_path, &config).message
                                },
                            );
                        },
                    ))
                }
            }),
            crate::app_menu::menu_button("bs-menu-help", "Help", {
                let root = root.clone();
                move |menu, _, _| {
                    crate::app_menu::help_menu(
                        menu,
                        "Beat Saber tracker",
                        "Compare PC/Quest ranks, find missing difficulties, and backup local saves.",
                        crate::app_menu::tracker_shortcuts(&[]),
                        root.clone(),
                        dark,
                    )
                }
            }),
        ])
    }

    fn sync_from_quest(&mut self, cx: &mut Context<Self>) {
        let Some(adb) = resolve_adb() else {
            self.status = "adb not found.".into();
            cx.notify();
            return;
        };
        let devices = adb_devices(&adb);
        let Some(serial) = devices.first().cloned() else {
            self.status = "No authorized Quest device.".into();
            cx.notify();
            return;
        };
        let root = self.project_root.clone();
        self.run_job(
            "Syncing Beat Saber clears from Quest…",
            cx,
            move |_, db_path| sync_quest(&root, &db_path, &adb, &serial).message,
        );
    }

    fn export_quest(&mut self, cx: &mut Context<Self>) {
        let Some(adb) = resolve_adb() else {
            self.status = "adb not found.".into();
            cx.notify();
            return;
        };
        let devices = adb_devices(&adb);
        let Some(serial) = devices.first().cloned() else {
            self.status = "No authorized Quest device.".into();
            cx.notify();
            return;
        };
        let root = self.project_root.clone();
        self.run_job("Exporting Quest saves…", cx, move |_, _db| {
            let config = crate::config::load_app_config(&root).unwrap_or(VALUE_NULL);
            export_quest_saves(&adb, &serial, &config).message
        });
    }

    fn import_save_zip(&mut self, cx: &mut Context<Self>, quest: bool) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Select Beat Saber backup ZIP".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.run_job("Importing saves…", cx, move |_, _db| {
                    if quest {
                        let Some(adb) = resolve_adb() else {
                            return "adb not found.".into();
                        };
                        let devices = adb_devices(&adb);
                        let Some(serial) = devices.first() else {
                            return "No authorized Quest device.".into();
                        };
                        push_quest_zip(&adb, serial, &path)
                    } else {
                        import_pc_saves(&path).message
                    }
                });
            });
        })
        .detach();
    }

    fn import_pc_places(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Select Beat Saber leaderboard screenshots".into()),
        });
        let root = self.project_root.clone();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                let db_path = this.db.path.clone();
                this.run_job("Importing PC places…", cx, move |_, _| {
                    import_place_files(&root, &db_path, &paths, "pc")
                });
            });
        })
        .detach();
    }

    fn import_quest_places(&mut self, cx: &mut Context<Self>) {
        let Some(adb) = resolve_adb() else {
            self.status = "adb not found.".into();
            cx.notify();
            return;
        };
        let devices = adb_devices(&adb);
        let Some(serial) = devices.first().cloned() else {
            self.status = "No authorized Quest device.".into();
            cx.notify();
            return;
        };
        let seen = self.db.seen_place_names();
        let root = self.project_root.clone();
        let db_path = self.db.path.clone();
        self.run_job("Importing Beat Saber Quest places…", cx, move |_, _| {
            let listing = harrix_rslib::dev::run_command(
                &[
                    adb.to_str().unwrap_or("adb"),
                    "-s",
                    &serial,
                    "shell",
                    "ls",
                    "/sdcard/Oculus/Screenshots",
                ],
                false,
                None,
                None,
                None,
            );
            let inbox = db::covers_root(&db_path).join("places").join("_inbox");
            let _ = std::fs::create_dir_all(&inbox);
            let mut paths = Vec::new();
            for name in listing.lines() {
                let name = name.trim();
                if !name.starts_with("com.beatgames.beatsaber-") || seen.contains(name) {
                    continue;
                }
                let remote = format!("/sdcard/Oculus/Screenshots/{name}");
                let local = inbox.join(name);
                let _ = harrix_rslib::dev::run_command(
                    &[
                        adb.to_str().unwrap_or("adb"),
                        "-s",
                        &serial,
                        "pull",
                        &remote,
                        local.to_str().unwrap_or(name),
                    ],
                    false,
                    None,
                    None,
                    None,
                );
                if local.is_file() {
                    paths.push(local);
                }
            }
            if paths.is_empty() {
                return "No new Beat Saber screenshots found on Quest.".into();
            }
            import_place_files(&root, &db_path, &paths, "quest")
        });
    }

    fn render_header(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let summary = format!(
            "Official songs: {} | PC clears: {} (Full Combo {}) | Quest clears: {} (Full Combo {}) | Missing Standard (best): {} | Sync runs: {}",
            self.summary.official_songs,
            self.summary.clears_pc,
            self.summary.fc_pc,
            self.summary.clears_quest,
            self.summary.fc_quest,
            self.summary.missing_standard,
            self.summary.sync_runs
        );
        v_flex()
            .w_full()
            .gap_2()
            .px_3()
            .pt_2()
            .child(div().text_sm().text_color(p.text).child(summary))
            .when(self.page == Page::Scores, |el| {
                el.child(self.render_score_filters(window, cx)).child(
                    div()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child(mode_caption(self.score_mode)),
                )
            })
    }

    fn render_status_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let clickable = self.cover_total > 0 && self.cover_cached < self.cover_total;
        let covers_label = if self.cover_total > 0 {
            format!("Song covers: {}/{}", self.cover_cached, self.cover_total)
        } else {
            String::new()
        };
        h_flex()
            .w_full()
            .px_3()
            .py_1()
            .gap_3()
            .items_center()
            .border_t_1()
            .border_color(p.border)
            .bg(p.titlebar_bg)
            .when(!covers_label.is_empty(), |el| {
                el.child(
                    div()
                        .id("bs-cover-status")
                        .text_xs()
                        .text_color(if clickable {
                            p.accent
                        } else {
                            p.text_secondary
                        })
                        .when(clickable, |row| {
                            row.cursor_pointer()
                                .tooltip(crate::tooltip::hover(
                                    "Click to show songs without covers",
                                ))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.open_missing_covers(cx);
                                }))
                        })
                        .child(covers_label),
                )
            })
            .when(!self.status.is_empty(), |el| {
                el.child(
                    div()
                        .flex_1()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child(self.status.clone()),
                )
            })
    }

    fn render_missing_covers_overlay(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let Some(missing) = self.missing_covers.as_ref() else {
            return div().into_any_element();
        };
        let count = missing.len();
        let rows: Vec<AnyElement> = missing
            .iter()
            .take(200)
            .enumerate()
            .map(|(index, (title, pack))| {
                h_flex()
                    .id(("bs-miss-cover", index))
                    .w_full()
                    .px_2()
                    .py_1()
                    .gap_2()
                    .border_b_1()
                    .border_color(p.border)
                    .child(
                        div()
                            .flex_1()
                            .text_sm()
                            .text_color(p.text)
                            .child(title.clone()),
                    )
                    .child(
                        div()
                            .w(px(180.))
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child(pack.clone()),
                    )
                    .into_any_element()
            })
            .collect();
        div()
            .id("bs-miss-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(hsla(0., 0., 0., 0.35))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.missing_covers = None;
                cx.notify();
            }))
            .child(
                v_flex()
                    .id("bs-miss-dialog")
                    .w(px(720.))
                    .h(px(480.))
                    .bg(dialog_fill(self.dark))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(p.border)
                    .cursor_default()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        h_flex()
                            .w_full()
                            .px_3()
                            .py_2()
                            .items_center()
                            .justify_between()
                            .border_b_1()
                            .border_color(p.border)
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text)
                                    .child("Songs without covers"),
                            )
                            .child(
                                Button::new("bs-miss-close")
                                    .ghost()
                                    .icon(LucideIcon::X)
                                    .label("Close")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.missing_covers = None;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_2()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child(format!("{count} song(s) without a cached cover.")),
                    )
                    .child(crate::scroll_pane::vertical(
                        "bs-miss-covers",
                        &self.covers_scroll,
                        v_flex().w_full().children(rows),
                    ))
                    .child(
                        h_flex()
                            .w_full()
                            .px_3()
                            .py_2()
                            .gap_2()
                            .justify_end()
                            .border_t_1()
                            .border_color(p.border)
                            .child(
                                Button::new("bs-miss-close-foot")
                                    .ghost()
                                    .icon(LucideIcon::X)
                                    .label("Close")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.missing_covers = None;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("bs-miss-download")
                                    .primary()
                                    .icon(LucideIcon::ImageDown)
                                    .label("Download missing…")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.missing_covers = None;
                                        this.run_job(
                                            "Downloading song covers…",
                                            cx,
                                            |_, db_path| {
                                                let db = BeatSaberDb::open(db_path, 3);
                                                download_missing_covers(&db).message
                                            },
                                        );
                                    })),
                            ),
                    ),
            )
            .into_any_element()
    }

    fn render_score_filters(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(div().text_sm().text_color(p.text_secondary).child("Source"))
                    .children(source_chips(self, cx))
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child("Difficulty"),
                    )
                    .children(diff_chips(self, cx))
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
                    .when(self.score_mode != ScoreMode::Places, |el| {
                        el.child(
                            Checkbox::new("strict-ss")
                                .label("Strict SS Full Combo")
                                .tooltip("Missing mode override: require SS Full Combo for every difficulty, ignoring the Clear goal from Settings.")
                                .checked(self.require_fc)
                                .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                    this.require_fc = *checked;
                                    this.reload_scores(cx);
                                    cx.notify();
                                })),
                        )
                    })
                    .when(self.score_mode == ScoreMode::Places, |el| {
                        el.children(place_sort_chips(self, cx))
                    }),
            )
            .child(
                div()
                    .id("score-modes-tip")
                    .tooltip(crate::tooltip::hover(match self.score_mode {
                        ScoreMode::History => {
                            "Recent clear events from sync and import history."
                        }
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
                    .child(TabBar::new("score-modes")
                    .underline()
                    .selected_index(match self.score_mode {
                        ScoreMode::History => 0,
                        ScoreMode::Missing => 1,
                        ScoreMode::Compare => 2,
                        ScoreMode::Places => 3,
                    })
                    .children([
                        Tab::new().label("History"),
                        Tab::new().label("Missing"),
                        Tab::new().label("Compare"),
                        Tab::new().label("Places"),
                    ])
                    .on_click(cx.listener(|this, index: &usize, _, cx| {
                        this.score_mode = match *index {
                            1 => ScoreMode::Missing,
                            2 => ScoreMode::Compare,
                            3 => ScoreMode::Places,
                            _ => ScoreMode::History,
                        };
                        this.reload_scores(cx);
                        cx.notify();
                    })),
                    ),
            )
    }

    fn album_detail_width(&self, window: &Window) -> f32 {
        if self.album_detail_dragged {
            return self.album_detail_w;
        }
        // Python albums splitter stretch is 3:2, so the detail pane keeps about 2/5 of the row.
        let viewport = px_f32(window.viewport_size().width);
        crate::splitter::clamp_size(viewport * 2.0 / 5.0, 240., viewport - 360.)
    }

    fn render_albums(&mut self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let packs = self.packs.clone();
        let card_w = ALBUM_ICON + notification_badge_pad(ALBUM_ICON) + 24.;
        let mut grid = h_flex().flex_wrap().gap(px(ALBUM_GRID_GAP)).p_2();
        for pack in packs {
            let selected = self.selected_pack.as_deref() == Some(pack.pack.as_str());
            let cover = resolve_pack_cover(&self.db.path, &pack.pack, &pack.song_level_ids);
            if let Some(path) = cover.clone() {
                self.load_cover(&path);
            }
            let name = pack.pack.clone();
            grid = grid.child(
                v_flex()
                    .id(SharedString::from(format!("pack-{}", pack.pack)))
                    .w(px(card_w))
                    .pt(px(10.))
                    .px(px(4.))
                    .pb(px(2.))
                    .gap_1()
                    .items_center()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(if selected {
                        p.accent
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .bg(if selected {
                        p.selection
                    } else if pack.is_new {
                        rgb(new_clear_bg(self.dark)).into()
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .cursor_pointer()
                    .hover(|style| style.bg(p.hover).border_color(p.accent))
                    .on_click(cx.listener({
                        let name = name.clone();
                        move |this, _, _, cx| {
                            this.selected_pack = Some(name.clone());
                            this.pack_songs = this.db.list_pack_songs(&name);
                            this.ensure_pack_covers(&name);
                            cx.notify();
                        }
                    }))
                    .context_menu({
                        let view = cx.entity();
                        let pack = name.clone();
                        move |menu, _, cx| {
                            crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                            let dedicated = has_dedicated_pack_cover(&view.read(cx).db.path, &pack);
                            menu.item(crate::app_menu::view_item(
                                "Set album cover…",
                                LucideIcon::Image,
                                view.clone(),
                                {
                                    let pack = pack.clone();
                                    move |this, _, cx| this.set_album_cover(pack.clone(), cx)
                                },
                            ))
                            .item(crate::app_menu::view_item(
                                if dedicated {
                                    "Clear album cover"
                                } else {
                                    "Clear album cover"
                                },
                                LucideIcon::Eraser,
                                view.clone(),
                                {
                                    let pack = pack.clone();
                                    move |this, _, cx| {
                                        if clear_pack_cover(&this.db.path, &pack) {
                                            this.status = format!("Cleared album cover for {pack}");
                                            this.covers.clear();
                                            this.reload_albums();
                                        } else {
                                            this.status =
                                                format!("No dedicated album cover for {pack}");
                                        }
                                        cx.notify();
                                    }
                                },
                            ))
                        }
                    })
                    .child(self.cover_slot(cover, ALBUM_ICON, pack.is_new))
                    .child(
                        div()
                            .w_full()
                            .text_xs()
                            .text_center()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(pack.pack.clone()),
                    )
                    .child(
                        div()
                            .w_full()
                            .text_xs()
                            .text_center()
                            .text_color(p.text_secondary)
                            .child(format!(
                                "{} songs · {}/{} charts",
                                pack.song_count, pack.clears_count, pack.total_charts
                            )),
                    ),
            );
        }
        let detail_w = self.album_detail_width(window);
        let accent = p.accent;
        h_flex()
            .id("bs-albums-panes")
            .size_full()
            .items_start()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.end_split(window, cx);
                }),
            )
            .child(crate::scroll_pane::vertical(
                "albums-grid",
                &self.albums_scroll,
                grid,
            ))
            .child(crate::splitter::handle(
                "bs-albums-h0",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    let start = this.album_detail_width(window);
                    this.album_detail_w = start;
                    this.album_detail_dragged = true;
                    crate::splitter::begin(
                        &mut this.split_drag,
                        0,
                        0,
                        start,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                div()
                    .w(px(detail_w))
                    .flex_shrink_0()
                    .min_h_0()
                    .h_full()
                    .border_l_1()
                    .border_color(p.border)
                    .p_3()
                    .child(crate::scroll_pane::vertical(
                        "album-detail",
                        &self.album_detail_scroll,
                        self.render_album_detail(cx),
                    )),
            )
    }

    fn render_album_detail(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let Some(pack) = self.selected_pack.clone() else {
            return div()
                .text_sm()
                .text_color(p.text_secondary)
                .child("Select an album to see songs and clears.")
                .into_any_element();
        };
        let new_count = self.pack_songs.iter().filter(|song| song.is_new).count();
        let subtitle = if new_count > 0 {
            format!("{} songs · {new_count} new", self.pack_songs.len())
        } else {
            format!("{} songs", self.pack_songs.len())
        };
        let cover = self
            .packs
            .iter()
            .find(|row| row.pack == pack)
            .and_then(|row| resolve_pack_cover(&self.db.path, &pack, &row.song_level_ids));
        let mut body = v_flex().gap_3().child(
            h_flex()
                .gap_3()
                .items_center()
                .child(self.cover_slot(cover, PACK_COVER, new_count > 0))
                .child(
                    v_flex()
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text)
                                .child(pack),
                        )
                        .child(div().text_sm().text_color(p.text_secondary).child(subtitle)),
                ),
        );
        for song in &self.pack_songs {
            body = body.child(self.render_song_card(song, cx));
        }
        body.into_any_element()
    }

    fn render_song_card(&self, song: &PackSong, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let level_id = song.level_id.clone();
        let cover = resolve_song_cover(&self.db.path, &song.level_id);
        let card_bg = if song.is_new {
            rgb(new_clear_bg(self.dark)).into()
        } else if self.dark {
            hexa(0xFF_FF_FF, 0.05)
        } else {
            hexa(0xFF_FF_FF, 0.70)
        };
        let card_stroke = if song.is_new {
            hexa(0x0F_7B_0F, 0.55)
        } else if self.dark {
            hexa(0xFF_FF_FF, 0.10)
        } else {
            hexa(0x00_00_00, 0.06)
        };
        h_flex()
            .id(SharedString::from(format!("bs-song-{}", song.level_id)))
            .gap_3()
            .px_4()
            .py_3()
            .items_start()
            .rounded(px(CARD_RADIUS))
            .border_1()
            .border_color(card_stroke)
            .bg(card_bg)
            .tooltip(crate::tooltip::hover(song_card_tooltip(song)))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_song_detail(&level_id, cx);
            }))
            .child(self.cover_slot(cover, SONG_COVER, song.is_new))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(song.title.clone()),
                    )
                    .child(self.render_chart_grid(&song.charts)),
            )
            .child(
                div().flex_shrink_0().pt(px(28.)).child(
                    Icon::new(LucideIcon::ChevronRight)
                        .with_size(px(16.))
                        .text_color(p.text_secondary),
                ),
            )
    }

    fn render_chart_grid(&self, charts: &[ChartProgress]) -> impl IntoElement {
        let p = self.palette();
        let mut grid = v_flex().gap(px(2.));
        grid = grid.child(
            h_flex()
                .gap_3()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_secondary)
                .child(div().w(px(120.)).child(""))
                .child(div().w(px(110.)).child("PC"))
                .child(div().flex_1().child("Quest")),
        );
        if charts.is_empty() {
            return grid
                .child(
                    div()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child("No charts yet"),
                )
                .into_any_element();
        }
        for chart in charts {
            grid = grid.child(
                h_flex()
                    .gap_3()
                    .text_xs()
                    .child(
                        div()
                            .w(px(120.))
                            .text_color(p.text_secondary)
                            .child(chart.label.clone()),
                    )
                    .child(self.render_source_cell(chart.pc.as_ref(), chart.difficulty))
                    .child(self.render_source_cell(chart.quest.as_ref(), chart.difficulty)),
            );
        }
        grid.into_any_element()
    }

    fn render_source_cell(
        &self,
        state: Option<&db::SourceClear>,
        difficulty: i32,
    ) -> impl IntoElement {
        let p = self.palette();
        let kind = clear_status_kind(
            state.map(|row| row.rank_name.as_str()),
            state.is_some_and(|row| row.full_combo),
            difficulty,
            &self.clear_goal,
            self.require_screenshot,
            state.is_some_and(|row| row.has_screenshot),
        );
        let color = song_card_rank_color(kind, state.map(|row| row.rank_name.as_str()), &p);
        let mut cell = h_flex().w(px(110.)).gap_1().items_center().child(
            div()
                .text_color(color)
                .when(state.is_some(), |el| el.font_weight(FontWeight::SEMIBOLD))
                .child(source_rank_label(state)),
        );
        if state.is_some_and(|row| row.is_new) {
            cell = cell.child(
                div()
                    .w(px(8.))
                    .h(px(8.))
                    .rounded_full()
                    .bg(rgb(NEW_CLEAR_BADGE))
                    .border_1()
                    .border_color(rgb(0xFF_FF_FF)),
            );
        }
        cell
    }

    fn render_scores(&mut self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let cover_size = if matches!(
            self.score_mode,
            ScoreMode::Compare | ScoreMode::Missing | ScoreMode::Places
        ) {
            80.
        } else {
            28.
        };
        let song_col = if self.score_mode == ScoreMode::History {
            1
        } else {
            0
        };
        let row_h = cover_size + 8.;
        let shown = crate::scroll_pane::row_range(
            &self.scores_scroll,
            window,
            row_h,
            self.score_rows.len(),
        );
        for index in shown {
            let cover = resolve_song_cover(&self.db.path, &self.score_rows[index].level_id);
            if let Some(path) = cover {
                self.request_cover(path, cx);
            }
        }
        let mut table = v_flex().gap_0();
        let mut header = h_flex().gap_2().px_2().py_1().bg(p.hover);
        header = header.child(div().w(px(cover_size + 8.)));
        for title in &self.score_headers {
            header = header.child(
                div()
                    .flex_1()
                    .min_w(px(64.))
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_secondary)
                    .child(title.clone()),
            );
        }
        table = table.child(header);
        table = table.child(crate::scroll_pane::rows(
            &self.scores_scroll,
            window,
            row_h,
            self.score_rows.len(),
            |index| {
                let row = &self.score_rows[index];
                let selected = self.selected_score == Some(index);
                let cover = resolve_song_cover(&self.db.path, &row.level_id);
                let mut line = h_flex()
                    .id(SharedString::from(format!("score-{index}")))
                    .gap_2()
                    .px_2()
                    .h_full()
                    .overflow_hidden()
                    .items_center()
                    .bg(if selected {
                        p.selection
                    } else if row.is_new {
                        if self.dark {
                            rgb(NEW_SCORE_BG_DARK).into()
                        } else {
                            hexa(NEW_SCORE_BG, 0.8)
                        }
                    } else {
                        p.tile_bg
                    })
                    .cursor_pointer()
                    .on_click(cx.listener({
                        let level_id = row.level_id.clone();
                        move |this, event: &ClickEvent, _, cx| {
                            this.selected_score = Some(index);
                            if event.click_count() >= 2 {
                                this.open_song_detail(&level_id, cx);
                            } else {
                                cx.notify();
                            }
                        }
                    }))
                    .context_menu({
                        let view = cx.entity();
                        let level_id = row.level_id.clone();
                        let screenshot = row.screenshot_relpath.clone();
                        let places = self.score_mode == ScoreMode::Places;
                        move |menu, _, cx| {
                            crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                            let mut menu = menu.item(crate::app_menu::view_item(
                                "Open song…",
                                LucideIcon::Music,
                                view.clone(),
                                {
                                    let level_id = level_id.clone();
                                    move |this, _, cx| {
                                        this.selected_score = Some(index);
                                        this.open_song_detail(&level_id, cx);
                                    }
                                },
                            ));
                            if places {
                                let path =
                                    resolve_place_screenshot(&view.read(cx).db.path, &screenshot);
                                menu = menu.item(crate::app_menu::view_item(
                                    "View screenshot…",
                                    LucideIcon::Image,
                                    view.clone(),
                                    move |this, _, cx| {
                                        if let Some(path) = path.clone() {
                                            this.status = path.display().to_string();
                                            let _ = std::process::Command::new("explorer")
                                                .arg(&path)
                                                .spawn();
                                        } else {
                                            this.status = "No screenshot for this place.".into();
                                        }
                                        cx.notify();
                                    },
                                ));
                            }
                            menu
                        }
                    })
                    .child(self.cover_el(cover, cover_size));
                for (col, cell) in row.cells.iter().enumerate() {
                    let pale = row.is_pale;
                    line = line.child(
                        div()
                            .flex_1()
                            .min_w(px(64.))
                            .text_xs()
                            // A low row has room for one line only.
                            .when(cover_size < 40., |el| el.truncate())
                            .text_color(if pale { p.text_secondary } else { p.text })
                            .when(col == song_col, |el| el.font_weight(FontWeight::MEDIUM))
                            .child(cell.clone()),
                    );
                }
                line
            },
        ));
        let preview = if self.score_mode == ScoreMode::Places {
            self.selected_score
                .and_then(|index| self.score_rows.get(index))
                .and_then(|row| resolve_place_screenshot(&self.db.path, &row.screenshot_relpath))
        } else {
            None
        };
        if let Some(path) = preview.clone() {
            self.load_cover(&path);
        }
        let preview_w = self.scores_preview_w;
        let accent = self.palette().accent;
        h_flex()
            .id("bs-scores-panes")
            .size_full()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.end_split(window, cx);
                }),
            )
            .child(
                div()
                    .id("scores-pane")
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .h_full()
                    .when(self.score_mode == ScoreMode::Places, |el| {
                        el.tooltip(crate::tooltip::hover(
                            "Double-click a row to open the saved screenshot.",
                        ))
                    })
                    .child(crate::scroll_pane::vertical(
                        "scores-table",
                        &self.scores_scroll,
                        table,
                    )),
            )
            .when(self.score_mode == ScoreMode::Places, |el| {
                el.child(crate::splitter::handle(
                    "bs-scores-h0",
                    accent,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        crate::splitter::begin(
                            &mut this.split_drag,
                            1,
                            0,
                            this.scores_preview_w,
                            crate::splitter::down_x(event),
                        );
                        cx.notify();
                    }),
                ))
                .child(
                    v_flex()
                        .w(px(preview_w))
                        .flex_shrink_0()
                        .h_full()
                        .p_3()
                        .gap_2()
                        .border_l_1()
                        .border_color(p.border)
                        .child(
                            div()
                                .text_sm()
                                .text_color(p.text_secondary)
                                .child("Screenshot"),
                        )
                        .child(self.cover_el(preview, 320.)),
                )
            })
    }

    fn render_charts(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let filter_w = self.chart_filter_w;
        let accent = p.accent;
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
                cx.listener(|this, _, window, cx| {
                    this.end_split(window, cx);
                }),
            )
            .child(
                v_flex()
                    .w(px(filter_w))
                    .flex_shrink_0()
                    .h_full()
                    .gap_2()
                    .p_2()
                    .rounded_md()
                    .border_1()
                    .border_color(p.border)
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Chart"),
                    )
                    .child(chart_radio(
                        "clear_goal",
                        "Clear goal",
                        self.chart_kind == ChartKind::ClearGoal,
                        cx,
                    ))
                    .child(chart_radio(
                        "heatmap",
                        "Heatmap",
                        self.chart_kind == ChartKind::Heatmap,
                        cx,
                    ))
                    .child(chart_radio(
                        "calories",
                        "Calories",
                        self.chart_kind == ChartKind::Calories,
                        cx,
                    )),
            )
            .child(crate::splitter::handle(
                "bs-charts-h0",
                accent,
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
                match self.chart_kind {
                    ChartKind::ClearGoal => self.render_clear_goal(cx).into_any_element(),
                    ChartKind::Heatmap | ChartKind::Calories => {
                        self.render_heatmap(cx).into_any_element()
                    }
                },
            ))
    }

    fn render_clear_goal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let report = self.report.clone().unwrap_or(ClearGoalReport {
            songs: [SourceStat::default(); 3],
            standard_charts: [SourceStat::default(); 3],
            full_combo: [SourceStat::default(); 3],
            ss_full_combo: [SourceStat::default(); 3],
            by_difficulty: Vec::new(),
            by_characteristic: Vec::new(),
        });
        v_flex()
            .gap_3()
            .child(
                h_flex()
                    .items_center()
                    .child(div().flex_1().text_sm().text_color(p.text_secondary).child(
                        if self.require_screenshot {
                            format!(
                                "Clear goal: {} · screenshot required",
                                goal_label(&self.clear_goal)
                            )
                        } else {
                            format!("Clear goal: {}", goal_label(&self.clear_goal))
                        },
                    ))
                    .child(
                        Button::new("charts-refresh")
                            .icon(LucideIcon::RefreshCw)
                            .label("Refresh")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.reload_charts();
                                cx.notify();
                            })),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(kpi("Songs cleared", report.songs[2], &p))
                    .child(kpi("Standard charts", report.standard_charts[2], &p))
                    .child(kpi("Full Combo", report.full_combo[2], &p))
                    .child(kpi("SS Full Combo", report.ss_full_combo[2], &p)),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(platform_card(
                        "PC",
                        report.songs[0],
                        report.standard_charts[0],
                        &p,
                    ))
                    .child(platform_card(
                        "Quest",
                        report.songs[1],
                        report.standard_charts[1],
                        &p,
                    ))
                    .child(platform_card(
                        "PC + Quest",
                        report.songs[2],
                        report.standard_charts[2],
                        &p,
                    )),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child("PC + Quest counts both platforms: full Quest alone is 50%."),
            )
            .child(section_rows(
                "By difficulty (Standard)",
                &report.by_difficulty,
                &p,
            ))
            .child(section_rows(
                "By mode",
                &report
                    .by_characteristic
                    .iter()
                    .filter(|(name, _)| name != "Standard")
                    .cloned()
                    .collect::<Vec<_>>(),
                &p,
            ))
    }

    fn render_heatmap(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let caption = if self.chart_kind == ChartKind::Calories {
            "Oculus Move calories by day (from Fitness)"
        } else {
            "New chart clears by day (first time each chart was cleared)"
        };
        let year = self.heatmap_year;
        let prefix = year.to_string();
        let days_with = self
            .activity
            .iter()
            .filter(|(day, count)| day.starts_with(&prefix) && **count > 0)
            .count();
        let total: i64 = self
            .activity
            .iter()
            .filter(|(day, _)| day.starts_with(&prefix))
            .map(|(_, count)| *count)
            .sum();
        let max = self
            .activity
            .iter()
            .filter(|(day, _)| day.starts_with(&prefix))
            .map(|(_, count)| *count)
            .max()
            .unwrap_or(0);
        let streak = longest_streak(&self.activity, year);
        let days_label = if self.chart_kind == ChartKind::Calories {
            "Days with calories"
        } else {
            "Days with new clears"
        };
        let total_label = if self.chart_kind == ChartKind::Calories {
            "kcal in view"
        } else {
            "New clears in view"
        };
        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child(caption),
                    )
                    .child(
                        Button::new("charts-refresh-heat")
                            .icon(LucideIcon::RefreshCw)
                            .label("Refresh")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.reload_charts();
                                cx.notify();
                            })),
                    ),
            )
            .child(
                h_flex()
                    .gap_3()
                    .items_end()
                    .child(metric(days_label, days_with.to_string(), &p))
                    .child(metric(total_label, total.to_string(), &p))
                    .child(metric("Best day", max.to_string(), &p))
                    .child(metric("Longest streak", streak.to_string(), &p))
                    .child(div().flex_1())
                    .child(
                        Button::new("year-prev")
                            .icon(LucideIcon::ChevronLeft)
                            .tooltip("Previous year")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.heatmap_year -= 1;
                                cx.notify();
                            })),
                    )
                    .child(div().text_sm().child(year.to_string()))
                    .child(
                        Button::new("year-next")
                            .icon(LucideIcon::ChevronRight)
                            .tooltip("Next year")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.heatmap_year += 1;
                                cx.notify();
                            })),
                    ),
            )
            .child(div().text_xs().text_color(p.text_secondary).child(format!(
                "{} · {year}  ·  hover a day for count",
                if self.chart_kind == ChartKind::Calories {
                    "Oculus Move kcal"
                } else {
                    "New clears"
                }
            )))
            .child(self.heatmap_grid(year, max.max(1)))
    }

    fn heatmap_grid(&self, year: i32, max: i64) -> impl IntoElement {
        let p = self.palette();
        let mut weeks = h_flex().gap_1().items_start();
        weeks = weeks.child(
            v_flex()
                .gap_1()
                .pt(px(16.))
                .child(
                    div()
                        .h(px(11.))
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child("Sun"),
                )
                .child(div().h(px(11.)))
                .child(
                    div()
                        .h(px(11.))
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child("Tue"),
                )
                .child(div().h(px(11.)))
                .child(
                    div()
                        .h(px(11.))
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child("Thu"),
                )
                .child(div().h(px(11.)))
                .child(
                    div()
                        .h(px(11.))
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child("Sat"),
                ),
        );
        let mut month = 0u32;
        let mut day = 1u32;
        let mut started = false;
        let lead = weekday_sun0(year, 1, 1);
        for _week in 0..54 {
            if started && month > 12 {
                break;
            }
            let mut col = v_flex().gap_1();
            let mut label = String::new();
            for dow in 0..7 {
                if !started {
                    if dow < lead {
                        col = col.child(div().w(px(11.)).h(px(11.)));
                        continue;
                    }
                    started = true;
                    month = 1;
                    day = 1;
                }
                if month > 12 {
                    col = col.child(div().w(px(11.)).h(px(11.)));
                    continue;
                }
                if day == 1 {
                    label = month_name(month).to_string();
                }
                let key = format!("{year:04}-{month:02}-{day:02}");
                let count = self.activity.get(&key).copied().unwrap_or(0);
                let fill = heat_fill(count, max, p.accent);
                col = col.child(div().w(px(11.)).h(px(11.)).rounded_sm().bg(fill));
                day += 1;
                if day > days_in_month(year, month) {
                    month += 1;
                    day = 1;
                }
            }
            weeks = weeks.child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .h(px(14.))
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child(label),
                    )
                    .child(col),
            );
            if month > 12 {
                break;
            }
        }
        weeks
    }
}

impl Render for BeatSaberView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl BeatSaberView {
    fn render_song_detail_overlay(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let Some(detail) = self.song_detail.as_ref() else {
            return div().into_any_element();
        };
        let cover = resolve_song_cover(&self.db.path, &detail.level_id);
        let pc = detail
            .charts
            .iter()
            .filter(|chart| chart.pc.is_some())
            .count();
        let quest = detail
            .charts
            .iter()
            .filter(|chart| chart.quest.is_some())
            .count();
        let chart_rows: Vec<AnyElement> = detail
            .charts
            .iter()
            .map(|chart| {
                h_flex()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .border_b_1()
                    .border_color(p.border)
                    .child(
                        div()
                            .w(px(140.))
                            .text_xs()
                            .text_color(p.text)
                            .child(chart.label.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_xs()
                            .text_color(p.text)
                            .child(source_summary(chart.pc.as_ref())),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_xs()
                            .text_color(p.text)
                            .child(source_summary(chart.quest.as_ref())),
                    )
                    .into_any_element()
            })
            .collect();
        let history_rows: Vec<AnyElement> = if detail.history.is_empty() {
            vec![div()
                .text_xs()
                .text_color(p.text_secondary)
                .child("No score history yet.")
                .into_any_element()]
        } else {
            detail
                .history
                .iter()
                .map(|line| {
                    div()
                        .text_xs()
                        .text_color(p.text)
                        .child(line.clone())
                        .into_any_element()
                })
                .collect()
        };
        div()
            .id("bs-song-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(hsla(0., 0., 0., 0.35))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.song_detail = None;
                cx.notify();
            }))
            .child(
                v_flex()
                    .id("bs-song-dialog")
                    .w(px(760.))
                    .h(px(520.))
                    .bg(dialog_fill(self.dark))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(p.border)
                    .cursor_default()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        h_flex()
                            .gap_3()
                            .p_3()
                            .child(self.cover_slot(cover, 96., false))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_lg()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.text)
                                            .child(detail.title.clone()),
                                    )
                                    .child(div().text_sm().text_color(p.text_secondary).child(
                                        if detail.pack.trim().is_empty() {
                                            "No pack".to_string()
                                        } else {
                                            detail.pack.clone()
                                        },
                                    ))
                                    .child(div().text_xs().text_color(p.text_secondary).child(
                                        format!(
                                            "{} charts · PC {pc} · Quest {quest}",
                                            detail.charts.len()
                                        ),
                                    )),
                            )
                            .child(
                                Button::new("bs-song-close")
                                    .ghost()
                                    .icon(LucideIcon::X)
                                    .label("Close")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.song_detail = None;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        h_flex()
                            .px_3()
                            .gap_2()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_secondary)
                            .child(div().w(px(140.)).child("Chart"))
                            .child(div().flex_1().child("PC"))
                            .child(div().flex_1().child("Quest")),
                    )
                    .child(crate::scroll_pane::vertical(
                        "bs-song-charts",
                        &self.covers_scroll,
                        v_flex().children(chart_rows),
                    ))
                    .child(
                        div()
                            .px_3()
                            .pt_2()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child("Score history"),
                    )
                    .child(
                        v_flex()
                            .px_3()
                            .gap_1()
                            .max_h(px(90.))
                            .overflow_hidden()
                            .children(history_rows),
                    )
                    .child(
                        div()
                            .px_3()
                            .pt_2()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child("Place history"),
                    )
                    .child(
                        v_flex()
                            .px_3()
                            .pb_3()
                            .gap_1()
                            .max_h(px(70.))
                            .overflow_hidden()
                            .children(if detail.places.is_empty() {
                                vec![div()
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .child("No place history yet.")
                                    .into_any_element()]
                            } else {
                                detail
                                    .places
                                    .iter()
                                    .map(|line| {
                                        div()
                                            .text_xs()
                                            .text_color(p.text)
                                            .child(line.clone())
                                            .into_any_element()
                                    })
                                    .collect()
                            }),
                    ),
            )
            .into_any_element()
    }

    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        let p = self.palette();
        let page = match self.page {
            Page::Albums => self.render_albums(window, cx).into_any_element(),
            Page::Scores => self.render_scores(window, cx).into_any_element(),
            Page::Charts => self.render_charts(cx).into_any_element(),
        };
        let show_missing = self.missing_covers.is_some();
        div()
            .relative()
            .size_full()
            .child(
                v_flex()
                    .size_full()
                    .bg(crate::caption_chrome::window_fill(self.dark, p.window_bg))
                    .child(self.render_titlebar(window, cx))
                    .when(self.page != Page::Charts, |el| {
                        el.child(self.render_header(window, cx))
                    })
                    .child(div().flex_1().min_h_0().child(page))
                    .child(self.render_status_bar(cx)),
            )
            .when(show_missing, |el| {
                el.child(self.render_missing_covers_overlay(cx))
            })
            .when(self.song_detail.is_some(), |el| {
                el.child(self.render_song_detail_overlay(cx))
            })
    }
}

pub fn open_beat_saber_window(
    dark: bool,
    icon_path: PathBuf,
    project_root: PathBuf,
    cx: &mut App,
) -> Task<anyhow::Result<AnyWindowHandle>> {
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(crate::window_placement::app_window_bounds(cx));
    options.window_background = WindowBackgroundAppearance::MicaBackdrop;
    options.window_min_size = Some(size(px(1100.), px(700.)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        if icon_path.is_file() {
            let _ = hsk_win::apply_window_icons(Some(icon_path.as_path()));
        }
        let caption_icon = crate::caption_chrome::caption_icon_path(&icon_path);
        cx.new(|cx| BeatSaberView::new(caption_icon, project_root, dark, window, cx))
    });
    cx.spawn(async move |_| {
        let (handle, _view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        Ok(handle)
    })
}

const VALUE_NULL: serde_json::Value = serde_json::Value::Null;

fn mode_caption(mode: ScoreMode) -> &'static str {
    match mode {
        ScoreMode::History => "History: recent clear events from sync and import.",
        ScoreMode::Missing => {
            "Missing: charts below the Clear goal from Settings; goal-met rows stay pale."
        }
        ScoreMode::Compare => "Compare: PC vs Quest; charts with no clear on either stay pale.",
        ScoreMode::Places => "Places: leaderboard screenshots imported from Quest or PC.",
    }
}

fn source_chips(view: &BeatSaberView, cx: &mut Context<BeatSaberView>) -> Vec<AnyElement> {
    [
        ("best", "Best (PC or Quest)"),
        ("pc", "PC"),
        ("quest", "Quest"),
    ]
    .into_iter()
    .map(|(key, label)| {
        let selected = view.source == key;
        let icon = match key {
            "pc" => LucideIcon::Monitor,
            "quest" => LucideIcon::Headset,
            _ => LucideIcon::Trophy,
        };
        Button::new(SharedString::from(format!("src-{key}")))
            .icon(icon)
            .label(label)
            .when(selected, |btn| btn.primary())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.source = key.into();
                this.reload_scores(cx);
                cx.notify();
            }))
            .into_any_element()
    })
    .collect()
}

fn diff_chips(view: &BeatSaberView, cx: &mut Context<BeatSaberView>) -> Vec<AnyElement> {
    let items: [(Option<i32>, &str); 6] = [
        (None, "All"),
        (Some(0), "Easy"),
        (Some(1), "Normal"),
        (Some(2), "Hard"),
        (Some(3), "Expert"),
        (Some(4), "Expert+"),
    ];
    items
        .into_iter()
        .map(|(diff, label)| {
            let selected = view.difficulty == diff;
            Button::new(SharedString::from(format!("diff-{label}")))
                .icon(if diff.is_none() {
                    LucideIcon::Layers
                } else {
                    LucideIcon::Gauge
                })
                .label(label)
                .when(selected, |btn| btn.primary())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.difficulty = diff;
                    this.reload_scores(cx);
                    cx.notify();
                }))
                .into_any_element()
        })
        .collect()
}

fn place_sort_chips(view: &BeatSaberView, cx: &mut Context<BeatSaberView>) -> Vec<AnyElement> {
    [
        ("best_place", "Best place"),
        ("newest", "Newest screenshot"),
        ("stale_first", "Stale first"),
    ]
    .into_iter()
    .map(|(key, label)| {
        let selected = view.place_sort == key;
        let icon = match key {
            "newest" => LucideIcon::Clock,
            "stale_first" => LucideIcon::Hourglass,
            _ => LucideIcon::Award,
        };
        Button::new(SharedString::from(format!("sort-{key}")))
            .icon(icon)
            .label(label)
            .when(selected, |btn| btn.primary())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.place_sort = key.into();
                this.reload_scores(cx);
                cx.notify();
            }))
            .into_any_element()
    })
    .collect()
}

fn chart_radio(
    id: &'static str,
    label: &'static str,
    checked: bool,
    cx: &mut Context<BeatSaberView>,
) -> impl IntoElement {
    Radio::new(id)
        .label(label)
        .checked(checked)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.chart_kind = match id {
                "heatmap" => ChartKind::Heatmap,
                "calories" => ChartKind::Calories,
                _ => ChartKind::ClearGoal,
            };
            this.reload_charts();
            cx.notify();
        }))
}

fn kpi(title: &str, stat: SourceStat, p: &Palette) -> impl IntoElement {
    v_flex()
        .flex_1()
        .p_2()
        .rounded_md()
        .border_1()
        .border_color(p.border)
        .bg(p.tile_bg)
        .child(
            div()
                .text_xs()
                .text_color(p.text_secondary)
                .child(title.to_string()),
        )
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(percent_color(stat.percent(), p))
                .child(format!("{:.0}%", stat.percent())),
        )
        .child(
            div()
                .text_xs()
                .text_color(p.text_secondary)
                .child(format!("{} / {}", stat.done, stat.total)),
        )
}

fn platform_card(
    title: &str,
    songs: SourceStat,
    charts: SourceStat,
    p: &Palette,
) -> impl IntoElement {
    let color = percent_color(songs.percent(), p);
    v_flex()
        .flex_1()
        .p_2()
        .gap_1()
        .rounded_md()
        .border_1()
        .border_color(p.border)
        .bg(p.tile_bg)
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text)
                .child(title.to_string()),
        )
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color)
                .child(format!("{:.0}%", songs.percent())),
        )
        .child(
            div()
                .text_xs()
                .text_color(p.text_secondary)
                .child(format!("Songs {}/{}", songs.done, songs.total)),
        )
        .child(
            div()
                .text_xs()
                .text_color(p.text_secondary)
                .child(format!("Charts {}/{}", charts.done, charts.total)),
        )
        .child(progress_bar(songs.percent(), color))
}

fn section_rows(title: &str, rows: &[(String, [SourceStat; 3])], p: &Palette) -> impl IntoElement {
    let mut body = v_flex()
        .gap_1()
        .p_2()
        .rounded_md()
        .border_1()
        .border_color(p.border)
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title.to_string()),
        );
    for (name, stats) in rows {
        let mut row = h_flex().gap_2().items_center();
        row = row.child(
            div()
                .w(px(120.))
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text)
                .child(name.clone()),
        );
        for (index, label) in ["PC", "Quest", "PC + Quest"].into_iter().enumerate() {
            let stat = stats[index];
            let color = percent_color(stat.percent(), p);
            row = row.child(
                v_flex()
                    .flex_1()
                    .gap_1()
                    .child(div().text_xs().text_color(p.text_secondary).child(label))
                    .child(progress_bar(stat.percent(), color))
                    .child(div().text_xs().text_color(color).child(format!(
                        "{:.0}%  ·  {}/{}",
                        stat.percent(),
                        stat.done,
                        stat.total
                    ))),
            );
        }
        body = body.child(row);
    }
    body
}

fn percent_color(percent: f64, p: &Palette) -> Hsla {
    if percent >= 80.0 {
        hexa(0x4C_AF_50, 1.0)
    } else if percent >= 50.0 {
        p.accent
    } else if percent > 0.0 {
        hexa(0xCC_58_4C, 1.0)
    } else {
        p.text_secondary
    }
}

fn progress_bar(percent: f64, color: Hsla) -> impl IntoElement {
    let width = (percent.clamp(0.0, 100.0) / 100.0) as f32;
    div()
        .w_full()
        .h(px(8.))
        .rounded_full()
        .bg(hexa(0xF0_F0_F0, 1.0))
        .child(div().h_full().w(relative(width)).rounded_full().bg(color))
}

fn heat_fill(count: i64, max: i64, accent: Hsla) -> Hsla {
    if count <= 0 {
        hexa(0xEB_EB_EB, 1.0)
    } else if count * 3 < max {
        hexa(0xC5_D8_EE, 1.0)
    } else if count * 3 < max * 2 {
        hexa(0x7A_A6_D4, 1.0)
    } else {
        accent
    }
}

fn weekday_sun0(year: i32, month: u32, day: u32) -> u32 {
    let offsets = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut y = year;
    if month < 3 {
        y -= 1;
    }
    let month_index = month as usize - 1;
    ((y + y / 4 - y / 100 + y / 400 + offsets[month_index] + day as i32).rem_euclid(7)) as u32
}

fn longest_streak(activity: &BTreeMap<String, i64>, year: i32) -> i64 {
    let mut streak = 0;
    let mut best = 0;
    for month in 1..=12 {
        for day in 1..=days_in_month(year, month) {
            let key = format!("{year:04}-{month:02}-{day:02}");
            if activity.get(&key).copied().unwrap_or(0) > 0 {
                streak += 1;
                best = best.max(streak);
            } else {
                streak = 0;
            }
        }
    }
    best
}

fn metric(label: &str, value: String, p: &Palette) -> impl IntoElement {
    v_flex()
        .child(
            div()
                .text_xs()
                .text_color(p.text_secondary)
                .child(label.to_string()),
        )
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .child(value),
        )
}

fn song_card_tooltip(song: &PackSong) -> String {
    let mut lines = vec![song.title.clone()];
    if song.charts.is_empty() {
        lines.push("No charts yet".into());
    } else {
        for chart in &song.charts {
            let pc = db::source_summary(chart.pc.as_ref());
            let quest = db::source_summary(chart.quest.as_ref());
            if pc == "—" && quest == "—" {
                lines.push(format!("{}: —", chart.label));
            } else {
                lines.push(format!("{}: PC {pc} · Quest {quest}", chart.label));
            }
        }
    }
    lines.join("\n")
}

fn raster_file(path: &Path, max_edge: Option<u32>) -> Option<Arc<RenderImage>> {
    // Pack covers are often WEBP/PNG bytes stored with a .jpg suffix.
    let image = ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?;
    let image = match max_edge {
        Some(edge) if image.width().max(image.height()) > edge => image.thumbnail(edge, edge),
        _ => image,
    }
    .to_rgba8();
    let (w, h) = image.dimensions();
    let mut rgba = image.into_raw();
    for px in rgba.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let buffer = RgbaImage::from_raw(w, h, rgba)?;
    Some(Arc::new(RenderImage::new(SmallVec::from_vec(vec![
        Frame::new(buffer),
    ]))))
}

fn badge_diameter(edge: f32) -> f32 {
    (edge * 0.18).round().max(8.)
}

fn notification_badge_pad(edge: f32) -> f32 {
    ((badge_diameter(edge) / 2.) + 2. + 1.).max(4.)
}

fn source_rank_label(state: Option<&db::SourceClear>) -> String {
    let Some(state) = state else {
        return "—".into();
    };
    if state.full_combo {
        format!("{} Full Combo", state.rank_name)
    } else {
        state.rank_name.clone()
    }
}

fn song_card_rank_color(kind: &str, rank_name: Option<&str>, p: &Palette) -> Hsla {
    match kind {
        "perfect" => rgb(NEW_CLEAR_BADGE).into(),
        "done" => rgb(BRAND_INK).into(),
        "short" => {
            if rank_name.is_some_and(|rank| matches!(rank, "SS" | "SSS")) {
                rgb(RANK_CAUTION).into()
            } else {
                rgb(RANK_DANGER).into()
            }
        }
        "missing" => p.text_secondary,
        _ => p.text,
    }
}

fn month_name(month: u32) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        _ => "Dec",
    }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn push_quest_zip(adb: &Path, serial: &str, zip_path: &Path) -> String {
    let tmp = std::env::temp_dir().join(format!("hsk-bs-quest-import-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let _ = std::process::Command::new("tar")
        .args([
            "-xf",
            &zip_path.display().to_string(),
            "-C",
            &tmp.display().to_string(),
        ])
        .status();
    let mut pushed = 0;
    for name in [
        "PlayerData.dat",
        "LocalLeaderboards.dat",
        "LocalDailyLeaderboards.dat",
        "AvatarData.dat",
        "settings.cfg",
    ] {
        let Some(local) = find_file(&tmp, name) else {
            continue;
        };
        let remote = format!("/sdcard/Android/data/com.beatgames.beatsaber/files/{name}");
        let _ = harrix_rslib::dev::run_command(
            &[
                adb.to_str().unwrap_or("adb"),
                "-s",
                serial,
                "push",
                local.to_str().unwrap_or(name),
                &remote,
            ],
            false,
            None,
            None,
            None,
        );
        pushed += 1;
    }
    let _ = std::fs::remove_dir_all(&tmp);
    format!("Imported {pushed} file(s) to Quest.")
}

fn find_file(root: &Path, name: &str) -> Option<PathBuf> {
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.file_name().and_then(|n| n.to_str()) == Some(name) {
                return Some(path);
            }
        }
    }
    None
}

fn import_place_files(
    project_root: &Path,
    db_path: &Path,
    paths: &[PathBuf],
    source: &str,
) -> String {
    let db = BeatSaberDb::open(db_path.to_path_buf(), 3);
    let catalog = db.official_catalog();
    let catalog_text = catalog
        .iter()
        .take(220)
        .map(|(id, title, pack)| format!("{id} | {title} | {pack}"))
        .collect::<Vec<_>>()
        .join("\n");
    let prompt = crate::ai::build_prompt(
        project_root,
        "beat_saber_leaderboard_place",
        &[("CATALOG", catalog_text.as_str())],
    )
    .unwrap_or_else(|_| format!("Return JSON with level_id, song_title, characteristic, difficulty, place, score, confident.\n{catalog_text}"));
    let Ok(conn) = crate::ai::connection(project_root, false) else {
        return "AI connection is not configured.".into();
    };
    let mut lines = Vec::new();
    for path in paths {
        let Ok(bytes) = std::fs::read(path) else {
            lines.push(format!("{}: unreadable", path.display()));
            continue;
        };
        let Ok(image) = crate::ai::prepare_image(&bytes, conn.max_image_side) else {
            lines.push(format!("{}: decode failed", path.display()));
            continue;
        };
        let Ok(answer) = crate::ai::chat(&conn, &prompt, &[image], None, None) else {
            lines.push(format!("{}: AI failed", path.display()));
            continue;
        };
        let Some(parsed) = parse_place_json(&answer, &catalog) else {
            lines.push(format!("{}: not confident", path.display()));
            continue;
        };
        let observed = observed_from_name(path);
        let archived = match archive_place_screenshot(
            project_root,
            db_path,
            path,
            &parsed.2,
            &parsed.1,
            source,
            parsed.4,
            &observed,
        ) {
            Ok(dest) => dest,
            Err(err) => {
                lines.push(format!("{}: {err}", path.display()));
                continue;
            }
        };
        let rel = archived
            .strip_prefix(db_path.parent().unwrap_or(db_path))
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| archived.display().to_string());
        let place_id = db
            .insert_place(
                &parsed.0, &parsed.3, parsed.4, source, parsed.5, parsed.6, &observed, &rel,
            )
            .ok();
        if source == "quest" {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                db.mark_place_seen(name, 0, &observed, place_id);
            }
        }
        lines.push(format!("{}: {} #{}", parsed.1, source, parsed.5));
    }
    if lines.is_empty() {
        "No screenshots imported.".into()
    } else {
        lines.join("\n")
    }
}

fn parse_place_json(
    answer: &str,
    catalog: &[(String, String, String)],
) -> Option<(String, String, String, String, i32, i32, i32)> {
    let start = answer.find('{')?;
    let end = answer.rfind('}')?;
    let value: serde_json::Value = serde_json::from_str(&answer[start..=end]).ok()?;
    let level_id = value
        .get("level_id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let title = value
        .get("song_title")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let song = catalog
        .iter()
        .find(|row| row.0 == level_id)
        .or_else(|| catalog.iter().find(|row| row.1.eq_ignore_ascii_case(title)))?;
    let characteristic = normalize_characteristic(
        value
            .get("characteristic")
            .and_then(|v| v.as_str())
            .unwrap_or(""),
    );
    let difficulty = normalize_difficulty(value.get("difficulty"))?;
    let place = digits(value.get("place"));
    let score = digits(value.get("score"));
    if place <= 0 {
        return None;
    }
    Some((
        song.0.clone(),
        song.1.clone(),
        song.2.clone(),
        characteristic,
        difficulty,
        place,
        score,
    ))
}

fn normalize_characteristic(raw: &str) -> String {
    match raw.trim().to_lowercase().replace(' ', "").as_str() {
        "onesaber" => "OneSaber".into(),
        "noarrows" => "NoArrows".into(),
        "90degree" => "90Degree".into(),
        "360degree" => "360Degree".into(),
        _ => "Standard".into(),
    }
}

fn normalize_difficulty(value: Option<&serde_json::Value>) -> Option<i32> {
    let text = match value {
        Some(serde_json::Value::Number(n)) => return n.as_i64().map(|n| n as i32),
        Some(serde_json::Value::String(text)) => text.to_lowercase(),
        _ => return None,
    };
    match text.replace(' ', "").as_str() {
        "easy" | "0" => Some(0),
        "normal" | "1" => Some(1),
        "hard" | "2" => Some(2),
        "expert" | "3" => Some(3),
        "expert+" | "expertplus" | "ex+" | "4" => Some(4),
        _ => None,
    }
}

fn digits(value: Option<&serde_json::Value>) -> i32 {
    let text = match value {
        Some(serde_json::Value::Number(n)) => return n.as_i64().unwrap_or(0) as i32,
        Some(serde_json::Value::String(text)) => text.clone(),
        _ => return 0,
    };
    text.chars()
        .filter(|ch| ch.is_ascii_digit())
        .collect::<String>()
        .parse()
        .unwrap_or(0)
}

fn observed_from_name(path: &Path) -> String {
    path.file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_string()
}
