//! GPUI Beat Saber tracker — Python `apps/beat_saber` parity.

mod actions;
mod catalog_sync;
mod charts;
mod covers;
mod db;
mod dialogs;
mod ingest;
pub(crate) mod lightbox;
mod matching;
mod parts;
mod places;
mod scores;
mod song_dialog;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use crate::caption_chrome::{hexa, px_f32};
use crate::identity_menu::{div, h_flex, v_flex};
use crate::job_cancel::Token;
use actions::Device;
use charts::ChartKind;
use covers::{clear_pack_cover, has_dedicated_pack_cover};
use db::{
    clear_goal_from_config, clear_goal_require_screenshot_from_config, clear_status_kind,
    ensure_clear_goal_require_screenshot_setting, new_clear_window, prepare_database,
    resolve_db_path, resolve_pack_cover_with_root, resolve_song_cover, song_cover_stats,
    BeatSaberDb, ChartProgress, ClearGoalReport, PackSong, PackSummary, SummaryStats,
};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Icon, Sizable as _, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use lightbox::{load_raster, Lightbox};
use scores::{combo, Combo, Preview, ScoreMode, ScoreTable};

pub const WINDOW_TITLE: &str = "Beat Saber tracker";
const ALBUM_ICON: f32 = 128.;
/// Longest side of a decoded cover. Source files are 640 px.
const COVER_THUMB_PX: u32 = 256;
const SONG_COVER: f32 = 72.;
const PACK_COVER: f32 = 96.;
const ALBUM_GRID_GAP: f32 = 8.;
const NEW_CLEAR_BG: u32 = 0xDF_F6_DD;
const NEW_CLEAR_BG_DARK: u32 = 0x39_3D_1B;
const NEW_CLEAR_BADGE: u32 = 0x4C_AF_50;
const BRAND_INK: u32 = 0x2A_56_87;
/// Brand ink is not readable on a dark card.
const BRAND_INK_DARK: u32 = 0x7F_B2_E5;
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
    /// Accent for text.
    accent_text: Hsla,
    ink: Hsla,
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
                accent_text: hexa(BRAND_INK_DARK, 1.0),
                ink: hexa(BRAND_INK_DARK, 1.0),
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
                accent_text: hexa(0x3A_78_BC, 1.0),
                ink: hexa(BRAND_INK, 1.0),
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Albums,
    Scores,
    Charts,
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
    combo_source: Combo,
    combo_difficulty: Combo,
    combo_sort: Combo,
    require_fc: bool,
    search: Entity<InputState>,
    search_task: Option<Task<()>>,
    summary: SummaryStats,
    packs: Vec<PackSummary>,
    selected_pack: Option<String>,
    pack_songs: Vec<PackSong>,
    table: ScoreTable,
    preview: Option<Preview>,
    lightbox: Option<Entity<Lightbox>>,
    report: Option<ClearGoalReport>,
    activity: BTreeMap<String, i64>,
    /// Why the heatmap has no data, when the reason is not an empty table.
    chart_problem: Option<&'static str>,
    heatmap_year: Option<i32>,
    status: String,
    cover_cached: usize,
    cover_total: usize,
    covers: HashMap<PathBuf, Arc<RenderImage>>,
    /// Covers that are being decoded in the background.
    covers_pending: HashSet<PathBuf>,
    /// Quiet download of missing covers.
    cover_fetch: Option<Token>,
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
    _f1_help: Subscription,
    _keys: Subscription,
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
        crate::window_placement::place_opened_app_window(WINDOW_TITLE);
        crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        window.defer(cx, |window, _| {
            crate::window_placement::place_opened_app_window(WINDOW_TITLE);
            crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        });
        crate::fonts::apply_ui_font(cx);
        ensure_clear_goal_require_screenshot_setting(&project_root);
        let config = crate::config::load_app_config(&project_root).unwrap_or_default();
        let db_path = resolve_db_path(&config);
        let problem = prepare_database(&project_root, &db_path).err();
        let db = BeatSaberDb::open(db_path, new_clear_window(&config));
        let first_run = db.needs_first_run_seed();
        if !first_run {
            // New packs of the bundled catalog appear without a manual refresh.
            let _ = ingest::seed_official_catalog(&project_root, &db.path);
        }
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search song or pack…"));
        cx.subscribe(&search, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.search_later(cx);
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
            combo_source: combo(&["Best (PC or Quest)", "PC", "Quest"], window, cx),
            combo_difficulty: combo(
                &["All", "Easy", "Normal", "Hard", "Expert", "Expert+"],
                window,
                cx,
            ),
            combo_sort: combo(
                &["Best place", "Newest screenshot", "Stale first"],
                window,
                cx,
            ),
            require_fc: false,
            search,
            search_task: None,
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
            table: ScoreTable::default(),
            preview: None,
            lightbox: None,
            report: None,
            activity: BTreeMap::new(),
            chart_problem: None,
            heatmap_year: None,
            status: "Ready".into(),
            cover_cached: 0,
            cover_total: 0,
            covers: HashMap::new(),
            covers_pending: HashSet::new(),
            cover_fetch: None,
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
            _f1_help: crate::app_menu::bind_f1_shortcuts(
                cx,
                window,
                "Beat Saber tracker",
                crate::app_menu::tracker_shortcuts(&[
                    ("Albums", "← → ↑ ↓", "Move among album packs"),
                    ("Albums", "Enter", "Keep the current album selected"),
                ]),
                |this: &Self| this.dark,
            ),
            _keys: {
                let handle = window.window_handle();
                cx.observe_keystrokes(move |this, event, window, cx| {
                    if window.window_handle() != handle {
                        return;
                    }
                    this.handle_nav_keystroke(&event.keystroke, window, cx);
                })
            },
        };
        view.reload_all(cx);
        // Dialogs and jobs need the finished view.
        cx.spawn(async move |this, cx| {
            let _ = this.update(cx, |this, cx| {
                if let Some(err) = problem {
                    let text = format!(
                        "Could not open the database:\n{}\n\n{err}",
                        this.db.path.display()
                    );
                    crate::dialog_parts::open_message(cx, this.dark, WINDOW_TITLE, &text);
                } else if first_run {
                    this.seed_from_backups(cx);
                } else {
                    this.start_cover_fetch(cx);
                }
            });
        })
        .detach();
        view
    }

    fn open_song(&mut self, level_id: &str, cx: &mut Context<Self>) {
        song_dialog::open(
            cx,
            self.dark,
            self.db.clone(),
            level_id,
            self.clear_goal.clone(),
            self.require_screenshot,
        );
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
            self.end_split(cx);
            return;
        };
        let viewport = px_f32(window.viewport_size().width);
        // Right-hand panes grow when the handle moves left.
        let next = drag.start_size - (x - drag.start);
        match drag.key {
            0 => self.album_detail_w = crate::splitter::clamp_size(next, 240., viewport - 360.),
            1 => self.scores_preview_w = crate::splitter::clamp_size(next, 280., viewport - 360.),
            2 => {
                let left = drag.start_size + (x - drag.start);
                self.chart_filter_w = crate::splitter::clamp_size(left, 160., viewport - 360.);
            }
            _ => {}
        }
        cx.notify();
    }

    fn end_split(&mut self, cx: &mut Context<Self>) {
        if self.split_drag.take().is_some() {
            cx.notify();
        }
    }

    fn reload_albums(&mut self) {
        self.packs = self.db.list_packs();
        let known = |name: &String| self.packs.iter().any(|pack| pack.pack == *name);
        if !self.selected_pack.as_ref().is_some_and(known) {
            let first_new = self.packs.iter().find(|pack| pack.is_new);
            self.selected_pack = first_new
                .or(self.packs.first())
                .map(|pack| pack.pack.clone());
        }
        self.pack_songs = self
            .selected_pack
            .as_ref()
            .map(|pack| self.db.list_pack_songs(pack))
            .unwrap_or_default();
    }

    /// Settings can change while the window is open.
    fn reload_config(&mut self) {
        if let Some(config) = crate::config::load_app_config(&self.project_root) {
            self.clear_goal = clear_goal_from_config(&config);
            self.require_screenshot = clear_goal_require_screenshot_from_config(&config);
            self.db = BeatSaberDb::open(self.db.path.clone(), new_clear_window(&config));
        }
    }

    fn reload_all(&mut self, cx: &mut Context<Self>) {
        self.reload_page(cx);
        (self.cover_cached, self.cover_total) = song_cover_stats(&self.db);
        if self.cover_fetch.is_none() && self.cover_total > 0 {
            self.status = format!("Song covers: {}/{}", self.cover_cached, self.cover_total);
        }
    }

    fn reload_page(&mut self, cx: &mut Context<Self>) {
        self.reload_config();
        self.summary = self
            .db
            .summary_stats(&self.clear_goal, self.require_screenshot);
        match self.page {
            Page::Albums => self.reload_albums(),
            Page::Scores => self.reload_scores(cx),
            Page::Charts => self.reload_charts(cx),
        }
        cx.notify();
    }

    /// Read cover files again after a download.
    fn forget_covers(&mut self) {
        self.covers.clear();
        self.covers_pending.clear();
    }

    /// Decode a cover off the UI thread, so scrolling does not wait for it.
    fn request_cover(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.covers.contains_key(&path) || !self.covers_pending.insert(path.clone()) {
            return;
        }
        cx.spawn(async move |this, cx| {
            let file = path.clone();
            let raster = cx
                .background_executor()
                .spawn(async move { load_raster(&file, COVER_THUMB_PX) })
                .await;
            let _ = this.update(cx, |this, cx| {
                // A file that cannot be decoded stays pending: retrying it on every
                // frame would never succeed.
                if let Some(raster) = raster {
                    this.covers_pending.remove(&path);
                    this.covers.insert(path, raster.image);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn cover_image(&self, path: Option<&PathBuf>, size: f32) -> AnyElement {
        match path.and_then(|path| self.covers.get(path)) {
            Some(image) => img(image.clone())
                .size(px(size))
                .rounded(px(4.))
                .object_fit(ObjectFit::Cover)
                .into_any_element(),
            None => cover_stub(size, &self.palette()),
        }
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
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(pad))
                    .child(self.cover_image(path.as_ref(), edge)),
            )
            .when(show_badge, |el| {
                el.child(
                    div()
                        .id(SharedString::from(format!("bs-new-badge-{key}-{edge}")))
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
                        .tooltip(crate::tooltip::hover("New clears from recent device syncs"))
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
                            this.reload_page(cx);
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
        type Run = fn(&mut BeatSaberView, &mut Context<BeatSaberView>);
        let view = cx.entity();
        let dark = self.dark;
        let root = self.project_root.clone();
        let db_path = Some(self.db.path.clone());
        let menu_of =
            |id: &'static str, label: &'static str, items: Vec<(&'static str, LucideIcon, Run)>| {
                let view = view.clone();
                crate::app_menu::menu_button(id, label, move |menu, _, _| {
                    items.iter().fold(menu, |menu, (label, icon, run)| {
                        let run = *run;
                        menu.item(crate::app_menu::view_item_neutral(
                            *label,
                            *icon,
                            view.clone(),
                            move |this, _, cx| run(this, cx),
                        ))
                    })
                })
            };
        let sync: Vec<(&'static str, LucideIcon, Run)> = vec![
            ("Sync from PC", LucideIcon::Monitor, Self::sync_from_pc),
            (
                "Sync from Quest",
                LucideIcon::RectangleGoggles,
                Self::sync_from_quest,
            ),
            (
                "Import PC places…",
                LucideIcon::ImageUp,
                Self::import_pc_places,
            ),
            (
                "Import Quest places…",
                LucideIcon::Camera,
                Self::import_quest_places,
            ),
            (
                "Backup Quest screenshots…",
                LucideIcon::Images,
                Self::backup_quest_screenshots,
            ),
            (
                "Import backups…",
                LucideIcon::FolderInput,
                Self::import_backups,
            ),
            (
                "Refresh catalog",
                LucideIcon::Library,
                Self::refresh_catalog,
            ),
            (
                "Download song covers…",
                LucideIcon::ImageDown,
                Self::download_song_covers,
            ),
            (
                "Download album covers from Spotify…",
                LucideIcon::Disc3,
                Self::download_album_covers,
            ),
            ("Refresh views", LucideIcon::RefreshCw, Self::reload_all),
        ];
        let saves: Vec<(&'static str, LucideIcon, Run)> = vec![
            (
                "Export from PC…",
                LucideIcon::HardDriveUpload,
                |this, cx| {
                    this.export_saves(Device::Pc, cx);
                },
            ),
            ("Export from Quest…", LucideIcon::Upload, |this, cx| {
                this.export_saves(Device::Quest, cx);
            }),
            (
                "Import to PC…",
                LucideIcon::HardDriveDownload,
                |this, cx| {
                    this.import_saves(Device::Pc, cx);
                },
            ),
            ("Import to Quest…", LucideIcon::Download, |this, cx| {
                this.import_saves(Device::Quest, cx);
            }),
            ("Backup DB", LucideIcon::DatabaseBackup, Self::backup_db),
        ];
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
            menu_of("bs-menu-sync", "Sync", sync),
            menu_of("bs-menu-saves", "Saves", saves),
            crate::app_menu::menu_button("bs-menu-help", "Help", move |menu, _, _| {
                crate::app_menu::help_menu(
                    menu,
                    "Beat Saber tracker",
                    "Compare PC/Quest ranks, find missing difficulties, and backup local saves.",
                    crate::app_menu::tracker_shortcuts(&[
                        ("Albums", "← → ↑ ↓", "Move among album packs"),
                        ("Albums", "Enter", "Keep the current album selected"),
                    ]),
                    root.clone(),
                    dark,
                )
            }),
        ])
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
                el.child(self.render_score_filters(window, cx))
            })
    }

    fn render_status_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let incomplete = self.cover_cached < self.cover_total;
        h_flex()
            .w_full()
            .px_3()
            .py_1()
            .border_t_1()
            .border_color(p.border)
            .bg(p.titlebar_bg)
            .child(
                div()
                    .id("bs-status")
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .when(incomplete, |el| {
                        el.cursor_pointer()
                            .tooltip(crate::tooltip::hover("Click to show songs without covers"))
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.cover_total > 0 {
                            this.show_missing_covers(cx);
                        }
                    }))
                    .child(self.status.clone()),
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
            let cover = resolve_pack_cover_with_root(
                &self.db.path,
                &pack.pack,
                &pack.song_level_ids,
                Some(&self.project_root),
            );
            if let Some(path) = cover.clone() {
                self.request_cover(path, cx);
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
                            this.album_detail_scroll.set_offset(point(px(0.), px(0.)));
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
                            .item(
                                crate::app_menu::view_item(
                                    "Clear album cover",
                                    LucideIcon::Eraser,
                                    view.clone(),
                                    {
                                        let pack = pack.clone();
                                        move |this, _, cx| {
                                            if clear_pack_cover(&this.db.path, &pack) {
                                                this.status =
                                                    format!("Cleared album cover for {pack}");
                                                this.forget_covers();
                                            }
                                            cx.notify();
                                        }
                                    },
                                )
                                .disabled(!dedicated),
                            )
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
        let song_covers: Vec<PathBuf> = self
            .pack_songs
            .iter()
            .filter_map(|song| resolve_song_cover(&self.db.path, &song.level_id))
            .collect();
        for path in song_covers {
            self.request_cover(path, cx);
        }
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
                cx.listener(|this, _, _, cx| {
                    this.end_split(cx);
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
                    .child(self.render_album_detail(cx)),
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
            .and_then(|row| {
                resolve_pack_cover_with_root(
                    &self.db.path,
                    &pack,
                    &row.song_level_ids,
                    Some(&self.project_root),
                )
            });
        let songs: Vec<AnyElement> = self
            .pack_songs
            .iter()
            .map(|song| self.render_song_card(song, cx).into_any_element())
            .collect();
        let header = h_flex()
            .flex_shrink_0()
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
            );
        v_flex()
            .size_full()
            .gap_3()
            .child(header)
            .child(crate::scroll_pane::vertical(
                "album-detail",
                &self.album_detail_scroll,
                v_flex().w_full().gap_2().children(songs),
            ))
            .into_any_element()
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
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_song(&level_id, cx);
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
                    .child(self.render_chart_grid(&song.level_id, &song.charts, cx)),
            )
            .child(
                div().flex_shrink_0().self_center().child(
                    Icon::new(LucideIcon::ChevronRight)
                        .with_size(px(16.))
                        .text_color(p.text_secondary),
                ),
            )
    }

    fn render_chart_grid(
        &self,
        level_id: &str,
        charts: &[ChartProgress],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.palette();
        let mut grid = v_flex().gap(px(2.));
        grid = grid.child(
            h_flex()
                .gap_3()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_secondary)
                .child(div().w(px(120.)).child(""))
                .child(div().flex_1().child("PC"))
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
                    .line_height(px(16.))
                    .child(
                        div()
                            .w(px(120.))
                            .text_color(p.text_secondary)
                            .child(chart.label.clone()),
                    )
                    .child(self.render_source_cell(
                        level_id,
                        &chart.characteristic,
                        chart.pc.as_ref(),
                        chart.difficulty,
                        "pc",
                        chart.pc_place,
                        chart.pc_screenshot.clone(),
                        cx,
                    ))
                    .child(self.render_source_cell(
                        level_id,
                        &chart.characteristic,
                        chart.quest.as_ref(),
                        chart.difficulty,
                        "quest",
                        chart.quest_place,
                        chart.quest_screenshot.clone(),
                        cx,
                    )),
            );
        }
        grid.into_any_element()
    }

    fn render_source_cell(
        &self,
        level_id: &str,
        characteristic: &str,
        state: Option<&db::SourceClear>,
        difficulty: i32,
        source: &'static str,
        place: Option<i32>,
        screenshot: Option<PathBuf>,
        cx: &mut Context<Self>,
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
        let mut cell = h_flex().flex_1().gap_1().items_center();
        let place_mark = db::format_place_mark(place);
        if state.is_some() || place_mark.is_none() {
            cell = cell.child(
                div()
                    .text_color(color)
                    .when(state.is_some(), |el| el.font_weight(FontWeight::SEMIBOLD))
                    .child(db::format_card_source(state, None)),
            );
        }
        if let Some(mark) = place_mark {
            let place_text = if state.is_some() {
                format!("· {mark}")
            } else {
                mark
            };
            cell = cell.child(div().text_color(p.text_secondary).child(place_text));
        }
        let shot = screenshot.filter(|path| path.is_file());
        let screenshot_visible = shot.is_some();
        if let Some(path) = shot {
            cell = cell.child(
                div()
                    .id(SharedString::from(format!(
                        "bs-place-shot-{level_id}-{characteristic}-{difficulty}-{source}"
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
        } else if db::needs_screenshot_mark(
            self.require_screenshot,
            state.is_some(),
            screenshot_visible,
        ) {
            cell = cell.child(missing_screenshot_mark(format!(
                "bs-need-shot-{level_id}-{characteristic}-{difficulty}-{source}"
            )));
        }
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
}

impl Render for BeatSaberView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl BeatSaberView {
    fn album_cols(&self, window: &Window) -> usize {
        let pane = (px_f32(window.viewport_size().width) - self.album_detail_width(window) - 24.)
            .max(ALBUM_ICON);
        let card_w = ALBUM_ICON + 24.;
        (((pane + ALBUM_GRID_GAP) / (card_w + ALBUM_GRID_GAP)).floor() as usize).max(1)
    }

    fn select_pack_at(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(pack) = self.packs.get(index) else {
            return;
        };
        let name = pack.pack.clone();
        self.selected_pack = Some(name.clone());
        self.pack_songs = self.db.list_pack_songs(&name);
        self.album_detail_scroll.set_offset(point(px(0.), px(0.)));
        cx.notify();
    }

    fn handle_nav_keystroke(
        &mut self,
        keystroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page != Page::Albums || self.lightbox.is_some() {
            return;
        }
        let key = keystroke.key.as_str();
        let mods = &keystroke.modifiers;
        if mods.modified() {
            return;
        }
        let search_focused = crate::keyboard_nav::input_focused(&self.search, window, cx);
        if search_focused && matches!(key, "left" | "right" | "enter") {
            return;
        }
        let names: Vec<String> = self.packs.iter().map(|pack| pack.pack.clone()).collect();
        let current = self
            .selected_pack
            .as_ref()
            .and_then(|name| names.iter().position(|item| item == name));
        let cols = self.album_cols(window);
        let next = match key {
            "left" if !search_focused => {
                crate::keyboard_nav::grid_step(current, -1, 0, cols, names.len())
            }
            "right" if !search_focused => {
                crate::keyboard_nav::grid_step(current, 1, 0, cols, names.len())
            }
            "up" => crate::keyboard_nav::grid_step(current, 0, -1, cols, names.len()),
            "down" => crate::keyboard_nav::grid_step(current, 0, 1, cols, names.len()),
            "enter" if !search_focused => current.or(Some(0)),
            _ => None,
        };
        if let Some(index) = next.filter(|index| *index < names.len()) {
            self.select_pack_at(index, cx);
            crate::keyboard_nav::reveal_row(&self.albums_scroll, index / cols, ALBUM_ICON + 48.);
            cx.stop_propagation();
        }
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
            Page::Charts => self.render_charts(window, cx).into_any_element(),
        };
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
            .children(self.lightbox.clone())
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

/// Placeholder of a missing cover.
fn cover_stub(edge: f32, p: &Palette) -> AnyElement {
    div()
        .size(px(edge))
        .rounded(px(4.))
        .bg(p.hover)
        .flex()
        .items_center()
        .justify_center()
        .child(
            Icon::new(LucideIcon::Library)
                .with_size(px((edge * 0.42).max(16.)))
                .text_color(p.accent_text),
        )
        .into_any_element()
}

fn badge_diameter(edge: f32) -> f32 {
    (edge * 0.11).round().max(8.)
}

fn notification_badge_pad(edge: f32) -> f32 {
    ((badge_diameter(edge) / 2.) + 2. + 1.).max(4.)
}

/// Camera mark for a clear that still needs a leaderboard screenshot.
pub(super) fn missing_screenshot_mark(id: String) -> impl IntoElement {
    div()
        .id(SharedString::from(id))
        .w(px(16.))
        .h(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .tooltip(crate::tooltip::hover("Take a leaderboard screenshot"))
        .child(
            Icon::new(LucideIcon::Camera)
                .with_size(px(12.))
                .text_color(rgb(RANK_CAUTION)),
        )
}

fn song_card_rank_color(kind: &str, rank_name: Option<&str>, p: &Palette) -> Hsla {
    match kind {
        "perfect" => rgb(NEW_CLEAR_BADGE).into(),
        "done" => p.ink,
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
