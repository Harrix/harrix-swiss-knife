//! GPUI Vector Icons browser with a native catalog and rustyfiles-like chrome.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::caption_chrome::{hexa, px_f32};
use crate::identity_menu::{div, h_flex, v_flex, IdentityDiv};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::{ContextMenuExt as _, DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::Sizable as _;
use gpui_kit::component::TitleBar;
use gpui_kit::component::{Icon, IconName};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

fn library_menu_label(path: &str) -> String {
    PathBuf::from(path)
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| path.to_string())
}

use crate::icons_catalog::FAVORITES;
use crate::icons_model::{GridTile, IconFamily, IconsSnapshot};
use crate::icons_thumbs::IconThumbCache;

pub const WINDOW_TITLE: &str = "Vector Icons - Harrix Swiss Knife";
const TILE_GAP: f32 = 8.;
/// Extra vertical space under each icon tile for dual-line labels (Python `LABEL_EXTRA_HEIGHT`).
const TILE_ROW_EXTRA: f32 = 58.;
/// Space around the picture inside a tile (Python `ICON_CELL_PADDING`).
const TILE_PADDING: f32 = 24.;
/// A tile may shrink to this share to fit one more column (Python `ICON_GRID_MIN_SCALE`).
const TILE_MIN_SCALE: f32 = 0.82;
/// Opacity of an icon that has no variant for the current View.
const FALLBACK_OPACITY: f32 = 0.38;
/// Label under a preview in the right panel (Python `VARIANT_LABEL_EXTRA_HEIGHT`).
const VARIANT_LABEL_H: f32 = 28.;
/// Details take at most this share of the right panel until the splitter is dragged.
const VARIANT_HEADER_SHARE: f32 = 1. / 3.;
const VARIANT_HEADER_MIN: f32 = 48.;
const FOLDER_ICON_PX: f32 = 16.;
/// Yellow of the system folder icons in the Python tree.
const FOLDER_ICON_COLOR: u32 = 0xE0_A8_1E;
const CATEGORY_ICON_PX: f32 = 28.;
const VIEW_ICON_PX: f32 = 24.;
const ICON_SIZE_MIN: u32 = 64;
const ICON_SIZE_MAX: u32 = 256;
/// Caption, toolbar, and status bar together.
const CHROME_H: f32 = 40. + 44. + 30.;
const ICONS_SHORTCUTS: &[&str] = &[
    "Grid\t← → ↑ ↓\tMove among icons",
    "Grid\tEnter\tOpen the selected icon",
    "Window\tTab / Shift+Tab\tMove between search, filters, grid, and variants",
    "Grid\tCtrl+C\tCopy selected icon file(s) to the clipboard",
    "Grid\tCtrl+V\tPaste SVG/AI/PDF/EPS files or SVG text into the open folder",
    "Grid\tDelete\tDelete selected icons",
    "Grid\tCtrl+D\tToggle favorites for selected icons",
    "Grid\tCtrl+Shift+F\tToggle favorites for selected icons",
    "Catalog\tF5\tRefresh the icon catalog",
    "Help\tF1\tShow this keyboard shortcuts help",
];
/// Python `QAbstractItemView::item` border-radius for IconMode cards.
const TILE_RADIUS: f32 = 6.;
const GRID_VIRTUAL_OVERSCAN: usize = 2;
const LIGHTBOX_ZOOM_MIN: f32 = 0.25;
const LIGHTBOX_ZOOM_MAX: f32 = 8.0;
const LIGHTBOX_RASTER: u32 = 1024;

#[derive(Clone, Copy)]
struct LightboxDrag {
    start_x: f32,
    start_y: f32,
    origin_x: f32,
    origin_y: f32,
}

#[derive(Clone, Copy)]
struct Palette {
    window_bg: Hsla,
    titlebar_bg: Hsla,
    sidebar_bg: Hsla,
    tile_hover: Hsla,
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
                sidebar_bg: hexa(0x00_00_00, 0.0),
                tile_hover: hexa(0xFF_FF_FF, 0.10),
                border: hexa(0xFF_FF_FF, 0.08),
                text: hexa(0xFF_FF_FF, 0.94),
                text_secondary: hexa(0xFF_FF_FF, 0.70),
                accent: hexa(0x8F_BB_E0, 1.0),
                selection: hexa(0x3A_78_BC, 0.35),
                hover: hexa(0xFF_FF_FF, 0.08),
            }
        } else {
            Self {
                window_bg: crate::caption_chrome::light_window_bg(),
                titlebar_bg: hexa(0xEB_EB_EB, 0.0),
                sidebar_bg: hexa(0xFF_FF_FF, 0.0),
                tile_hover: hexa(0xF3_F7_FB, 1.0),
                border: hexa(0x00_00_00, 0.07),
                text: hexa(0x00_00_00, 0.90),
                text_secondary: hexa(0x00_00_00, 0.62),
                accent: hexa(0x3A_78_BC, 1.0),
                selection: hexa(0xEA_F1_F8, 1.0),
                hover: hexa(0x00_00_00, 0.04),
            }
        }
    }
}

fn apply_theme(dark: bool, cx: &mut App) {
    let mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(mode, None, cx);
    let mut theme = Theme::global(cx).clone();
    theme.background = gpui_kit::transparent_black();
    Theme::global_mut(cx).clone_from(&theme);
    crate::field_chrome::apply_to_theme(cx);
    crate::fonts::apply_ui_font(cx);
}

pub struct IconsView {
    caption_icon: PathBuf,
    search: Entity<InputState>,
    query: String,
    dark: bool,
    snap: IconsSnapshot,
    folder_filter: Option<String>,
    collapsed_folders: HashSet<String>,
    category_filter: Option<String>,
    meta_filter: Option<(String, String)>,
    selected: Option<String>,
    lightbox: Option<String>,
    lightbox_paths: Vec<String>,
    lightbox_zoom: f32,
    lightbox_pan_x: f32,
    lightbox_pan_y: f32,
    lightbox_light: bool,
    lightbox_drag: Option<LightboxDrag>,
    lightbox_focus: FocusHandle,
    grid_focus: FocusHandle,
    sidebar_focus: FocusHandle,
    variants_focus: FocusHandle,
    /// Tab zone: 0 search, 1 sidebar, 2 grid, 3 variants.
    tab_zone: usize,
    variant_ix: usize,
    status: String,
    grid_scroll: ScrollHandle,
    folder_scroll: ScrollHandle,
    category_scroll: ScrollHandle,
    variants_scroll: ScrollHandle,
    details_scroll: ScrollHandle,
    thumbs: IconThumbCache,
    size_slider: Entity<SliderState>,
    _size_sub: Subscription,
    _search_sub: Subscription,
    _f1_help: Subscription,
    _keys: Subscription,
    sidebar_w: f32,
    variants_w: f32,
    folders_h: f32,
    /// Height of the details block after a drag; `None` fits the content.
    details_h: Option<f32>,
    split_drag: Option<crate::splitter::Drag>,
}

impl IconsView {
    pub fn new(
        caption_icon: PathBuf,
        dark: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        window.on_window_should_close(cx, |_window, _cx| {
            // Hide this window only — do not affect Commands or other apps.
            hsk_win::hide_gpui_window(WINDOW_TITLE);
            false
        });
        crate::window_placement::place_opened_app_window(WINDOW_TITLE);
        crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        window.defer(cx, |window, _| {
            crate::window_placement::place_opened_app_window(WINDOW_TITLE);
            crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        });
        let search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search icons (title, tags, id)…"));
        let search_sub = cx.subscribe(&search, |this, input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.query = input.read(cx).value().to_string();
                this.filters_changed(cx);
            }
        });
        let size_slider = cx.new(|_| {
            SliderState::new()
                .min(ICON_SIZE_MIN as f32)
                .max(ICON_SIZE_MAX as f32)
                .step(1.)
        });
        let size_sub = cx.subscribe(
            &size_slider,
            |this, _, event: &SliderEvent, cx| match event {
                // Resize the grid while dragging; write the config once at the end.
                SliderEvent::Change(value) => {
                    this.snap.icon_size = value.end().round() as u32;
                    cx.notify();
                }
                SliderEvent::Release(value) => this.set_icon_size(value.end().round() as u32, cx),
            },
        );
        window.defer(cx, |_, _| {
            hsk_win::install_caption_system_menu(WINDOW_TITLE);
        });
        apply_theme(dark, cx);
        let lightbox_focus = cx.focus_handle();
        let grid_focus = cx.focus_handle();
        let sidebar_focus = cx.focus_handle();
        let variants_focus = cx.focus_handle();
        let _f1_help = crate::app_menu::bind_f1_shortcuts(
            cx,
            window,
            "Vector Icons",
            ICONS_SHORTCUTS.join("\n"),
            |this: &Self| this.dark,
        );
        let mut view = Self {
            caption_icon,
            search,
            query: String::new(),
            dark,
            snap: IconsSnapshot::default(),
            folder_filter: None,
            collapsed_folders: HashSet::new(),
            category_filter: None,
            meta_filter: None,
            selected: None,
            lightbox: None,
            lightbox_paths: Vec::new(),
            lightbox_zoom: 1.0,
            lightbox_pan_x: 0.,
            lightbox_pan_y: 0.,
            lightbox_light: true,
            lightbox_drag: None,
            lightbox_focus,
            grid_focus,
            sidebar_focus,
            variants_focus,
            tab_zone: 2,
            variant_ix: 0,
            status: String::new(),
            grid_scroll: ScrollHandle::new(),
            folder_scroll: ScrollHandle::new(),
            category_scroll: ScrollHandle::new(),
            variants_scroll: ScrollHandle::new(),
            details_scroll: ScrollHandle::new(),
            thumbs: IconThumbCache::new(),
            size_slider,
            _size_sub: size_sub,
            _search_sub: search_sub,
            _f1_help,
            _keys: {
                let handle = window.window_handle();
                cx.observe_keystrokes(move |this, event, window, cx| {
                    if window.window_handle() != handle {
                        return;
                    }
                    this.handle_grid_keystroke(&event.keystroke, window, cx);
                })
            },
            sidebar_w: 200.,
            variants_w: 320.,
            folders_h: 220.,
            details_h: None,
            split_drag: None,
        };
        if let Some(root) = cx
            .try_global::<crate::AppGlobals>()
            .map(crate::AppGlobals::project_root)
        {
            let main = crate::splitter::load_sizes(
                &root,
                "vector_icons_splitter_sizes",
                &[200., 900., 320.],
            );
            view.sidebar_w = main[0];
            view.variants_w = main[2];
            view.folders_h = crate::splitter::load_sizes(
                &root,
                "vector_icons_left_splitter_sizes",
                &[220., 280.],
            )[0];
            let variants = crate::splitter::load_sizes(
                &root,
                "vector_icons_variants_splitter_sizes",
                &[180., 420.],
            );
            if variants.first().copied().unwrap_or(0.) > 0. {
                view.details_h = Some(variants[0]);
            }
        }
        view.reload_bootstrap(cx);
        cx.on_next_frame(window, |this, window, cx| {
            this.focus_grid(window, cx);
        });
        view
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn drag_split(&mut self, event: &MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        let Some(drag) = self.split_drag else {
            return;
        };
        let viewport = px_f32(window.viewport_size().width);
        match drag.key {
            0 | 1 => {
                let Some(x) = crate::splitter::move_x(event) else {
                    self.end_split(window, cx);
                    return;
                };
                if drag.key == 0 {
                    let next = drag.start_size + (x - drag.start);
                    self.sidebar_w =
                        crate::splitter::clamp_size(next, 140., viewport - self.variants_w - 240.);
                } else {
                    let next = drag.start_size - (x - drag.start);
                    self.variants_w =
                        crate::splitter::clamp_size(next, 180., viewport - self.sidebar_w - 240.);
                }
            }
            2 => {
                let Some(y) = crate::splitter::move_y(event) else {
                    self.end_split(window, cx);
                    return;
                };
                let next = drag.start_size + (y - drag.start);
                let height = px_f32(window.viewport_size().height);
                self.folders_h = crate::splitter::clamp_size(next, 80., height - 200.);
            }
            3 => {
                let Some(y) = crate::splitter::move_y(event) else {
                    self.end_split(window, cx);
                    return;
                };
                let next = drag.start_size + (y - drag.start);
                let height = px_f32(window.viewport_size().height);
                self.details_h = Some(crate::splitter::clamp_size(
                    next,
                    VARIANT_HEADER_MIN,
                    height - 240.,
                ));
            }
            _ => {}
        }
        cx.notify();
    }

    fn end_split(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(drag) = self.split_drag.take() else {
            return;
        };
        if let Some(root) = self.project_root(cx) {
            let viewport = px_f32(window.viewport_size().width);
            match drag.key {
                0 | 1 => {
                    let grid = (viewport - self.sidebar_w - self.variants_w - 16.).max(200.);
                    crate::splitter::save_sizes(
                        &root,
                        "vector_icons_splitter_sizes",
                        &[self.sidebar_w, grid, self.variants_w],
                    );
                }
                2 => {
                    let height = px_f32(window.viewport_size().height);
                    crate::splitter::save_sizes(
                        &root,
                        "vector_icons_left_splitter_sizes",
                        &[self.folders_h, (height - self.folders_h - 80.).max(80.)],
                    );
                }
                3 => {
                    let height = px_f32(window.viewport_size().height);
                    let details = self.details_h.unwrap_or(VARIANT_HEADER_MIN);
                    crate::splitter::save_sizes(
                        &root,
                        "vector_icons_variants_splitter_sizes",
                        &[details, (height - details - 80.).max(80.)],
                    );
                }
                _ => {}
            }
        }
        cx.notify();
    }

    fn run_icons_job(&mut self, beautify: bool, cx: &mut Context<Self>) {
        let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
            return;
        };
        let root = globals.project_root();
        let dark = self.dark;
        self.status = if beautify {
            "Beautifying icons…".into()
        } else {
            "Checking icons…".into()
        };
        cx.notify();
        let (cancel, toast) = crate::toast::begin_progress(
            cx,
            if beautify {
                "Beautifying icons…"
            } else {
                "Checking icons…"
            },
            0,
        );
        cx.spawn(async move |_this, cx| {
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let outcome = {
                        let repo = crate::icons_jobs::icons_repo(&root)
                            .ok_or_else(|| "Icons repository is not configured".to_string())?;
                        if beautify {
                            crate::icons_jobs::beautify_and_optimize(&repo)
                                .map_err(|err| err.to_string())
                        } else {
                            crate::icons_jobs::check_images(&repo).map_err(|err| err.to_string())
                        }
                    };
                    crate::job_cancel::clear();
                    outcome
                })
                .await;
            let _ = cx.update(|cx| {
                crate::toast::close(cx, toast);
                if cancel.is_cancelled() {
                    crate::toast::show(cx, "Cancelled", 1800, true);
                    return;
                }
                match outcome {
                    Ok(text) => crate::app_menu::show_text_dialog(cx, dark, "Vector Icons", &text),
                    Err(err) => crate::app_menu::show_text_dialog(cx, dark, "Vector Icons", &err),
                }
            });
        })
        .detach();
    }

    fn project_root(&self, cx: &App) -> Option<PathBuf> {
        cx.try_global::<crate::AppGlobals>()
            .map(crate::AppGlobals::project_root)
    }

    fn reload_bootstrap(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.project_root(cx) else {
            self.status = "Project root is unavailable".into();
            cx.notify();
            return;
        };
        let snap = crate::icons_catalog::bootstrap(&root);
        self.status = snap.message.clone();
        self.snap = snap;
        self.ensure_selection(cx);
        cx.notify();
    }

    fn apply_snap(&mut self, snap: IconsSnapshot, cx: &mut Context<Self>) {
        if snap.root != self.snap.root {
            self.thumbs.clear();
            self.collapsed_folders.clear();
        }
        self.status = snap.message.clone();
        self.snap = snap;
        self.ensure_selection(cx);
        cx.notify();
    }

    /// Keep the current card when still visible; otherwise restore the last
    /// remembered family or select the first tile (Python `_restore_or_clear_selection`).
    fn ensure_selection(&mut self, cx: &mut Context<Self>) {
        let tiles = self.visible_tiles();
        if tiles.is_empty() {
            self.selected = None;
            return;
        }
        if let Some(id) = self.selected.as_ref() {
            if tiles.iter().any(|(_, family)| family.id == *id) {
                return;
            }
        }
        if let Some(root) = self.project_root(cx) {
            if let Some(id) = crate::icons_catalog::last_selection(&root) {
                if tiles.iter().any(|(_, family)| family.id == id) {
                    self.selected = Some(id);
                    return;
                }
            }
        }
        self.selected = Some(tiles[0].1.id.clone());
        if let Some(root) = self.project_root(cx) {
            if let Some(id) = self.selected.as_deref() {
                crate::icons_catalog::remember_selection(&root, id);
            }
        }
    }

    /// Cached raster for an SVG path, if it is ready. Starts loading otherwise.
    ///
    /// Sizes are rounded up to a step, so dragging the size slider reuses rasters.
    fn icon_raster(
        &self,
        path: &str,
        size_px: f32,
        cx: &mut Context<Self>,
    ) -> Option<Arc<RenderImage>> {
        let size = ((size_px / 32.).ceil() * 32.).clamp(64., 512.) as u32;
        self.thumbs
            .get_or_request(path, size, cx, |_, cx| cx.notify())
    }

    /// Picture for an SVG path, or a placeholder while a background job runs.
    fn icon_image(&self, path: &str, size_px: f32, cx: &mut Context<Self>) -> AnyElement {
        if let Some(raster) = self.icon_raster(path, size_px, cx) {
            return img(raster)
                .size(px(size_px))
                .object_fit(ObjectFit::Contain)
                .into_any_element();
        }
        div()
            .size(px(size_px))
            .rounded_md()
            .bg(if self.dark {
                hexa(0xFF_FF_FF, 0.06)
            } else {
                hexa(0x00_00_00, 0.06)
            })
            .into_any_element()
    }

    fn open_path(&mut self, path: &str, cx: &mut Context<Self>) {
        let Some(root) = self.project_root(cx) else {
            return;
        };
        match crate::icons_catalog::open_folder(&root, PathBuf::from(path).as_path()) {
            Ok(snap) => {
                self.folder_filter = None;
                self.category_filter = None;
                self.meta_filter = None;
                self.selected = None;
                // `apply_snap` restores the remembered card or selects the first tile.
                self.apply_snap(snap, cx);
            }
            Err(err) => {
                self.status = format!("Open failed: {err}");
                cx.notify();
            }
        }
    }

    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.project_root(cx) else {
            return;
        };
        match crate::icons_catalog::refresh(&root) {
            Ok(snap) => {
                self.thumbs.clear();
                self.apply_snap(snap, cx);
            }
            Err(err) => {
                self.status = format!("Refresh failed: {err}");
                cx.notify();
            }
        }
    }

    fn set_pref(&mut self, key: &str, value: serde_json::Value, cx: &mut Context<Self>) {
        let Some(root) = self.project_root(cx) else {
            return;
        };
        match crate::icons_catalog::set_pref(&root, key, value) {
            Ok(snap) => self.apply_snap(snap, cx),
            Err(err) => {
                self.status = format!("Prefs failed: {err}");
                cx.notify();
            }
        }
    }

    fn visible_tiles(&self) -> Vec<(GridTile, IconFamily)> {
        let q = self.query.trim().to_lowercase();
        let mut out = Vec::new();
        for tile in &self.snap.grid {
            let Some(family) = self.snap.family(&tile.family_id) else {
                continue;
            };
            if let Some((kind, value)) = &self.meta_filter {
                if !crate::icons_catalog::family_matches_meta(family, kind, value) {
                    continue;
                }
            } else {
                if let Some(folder) = &self.folder_filter {
                    if !crate::icons_catalog::folder_matches(&family.folder, folder) {
                        continue;
                    }
                }
                if let Some(cat) = &self.category_filter {
                    if cat == FAVORITES {
                        if !self.snap.is_favorite(&family.id) {
                            continue;
                        }
                    } else if !family.categories.iter().any(|c| c == cat) {
                        continue;
                    }
                }
            }
            if !q.is_empty() {
                let variants: Vec<&str> = family
                    .variants
                    .iter()
                    .map(|variant| variant.name.as_str())
                    .collect();
                let blob = format!(
                    "{} {} {} {} {} {}",
                    family.id,
                    family.title,
                    family.date,
                    family.categories.join(" "),
                    family.tags.join(" "),
                    variants.join(" ")
                )
                .to_lowercase();
                if !blob.contains(&q) {
                    continue;
                }
            }
            out.push((tile.clone(), family.clone()));
        }
        match self.snap.sort.as_str() {
            "alpha" => out.sort_by(|a, b| {
                a.1.title
                    .to_lowercase()
                    .cmp(&b.1.title.to_lowercase())
                    .then_with(|| a.1.id.cmp(&b.1.id))
            }),
            "date" => out.sort_by(|a, b| b.1.date.cmp(&a.1.date).then_with(|| a.1.id.cmp(&b.1.id))),
            _ => {}
        }
        if self.snap.sort_reverse {
            out.reverse();
        }
        out
    }

    fn selected_family(&self) -> Option<&IconFamily> {
        self.selected.as_deref().and_then(|id| self.snap.family(id))
    }

    fn apply_meta_filter(&mut self, kind: &str, value: &str, cx: &mut Context<Self>) {
        self.meta_filter = Some((kind.to_string(), value.to_string()));
        self.folder_filter = None;
        self.category_filter = None;
        self.filters_changed(cx);
    }

    /// Show one repository folder, or everything. Replaces the other filters.
    fn pick_folder_filter(&mut self, folder: Option<String>, cx: &mut Context<Self>) {
        self.folder_filter = folder;
        self.category_filter = None;
        self.meta_filter = None;
        self.filters_changed(cx);
    }

    /// Show one category, or everything. Replaces the other filters.
    fn pick_category_filter(&mut self, category: Option<String>, cx: &mut Context<Self>) {
        self.category_filter = category;
        self.folder_filter = None;
        self.meta_filter = None;
        self.filters_changed(cx);
    }

    fn filters_changed(&mut self, cx: &mut Context<Self>) {
        self.status.clear();
        self.ensure_selection(cx);
        cx.notify();
    }

    fn set_icon_size(&mut self, size: u32, cx: &mut Context<Self>) {
        let size = size.clamp(ICON_SIZE_MIN, ICON_SIZE_MAX);
        self.set_pref("icon_size", serde_json::json!(size), cx);
    }

    /// Type an exact icon size after a double-click on the number.
    fn prompt_icon_size(&mut self, cx: &mut Context<Self>) {
        let view = cx.entity();
        let label = format!("Size ({ICON_SIZE_MIN}-{ICON_SIZE_MAX})");
        crate::finance::catalog::prompt_fields(
            cx,
            self.dark,
            "Icon size",
            vec![(label.as_str(), self.snap.icon_size.to_string())],
            move |cx, values| {
                let size = values
                    .first()
                    .and_then(|value| value.trim().parse::<u32>().ok());
                view.update(cx, |this, cx| match size {
                    Some(size) => this.set_icon_size(size, cx),
                    None => {
                        this.status = "Icon size must be a whole number".into();
                        cx.notify();
                    }
                });
            },
        );
    }

    /// Show this icon next to the current category, or next to its own one.
    fn set_as_category_icon(&mut self, family_id: &str, cx: &mut Context<Self>) {
        let (Some(root), Some(family)) = (self.project_root(cx), self.snap.family(family_id))
        else {
            return;
        };
        let category = self
            .category_filter
            .clone()
            .filter(|name| name == FAVORITES || family.categories.contains(name))
            .or_else(|| family.categories.first().cloned());
        let Some(category) = category else {
            self.status = "Icon has no category to assign.".into();
            cx.notify();
            return;
        };
        match crate::icons_catalog::set_category_icon(&root, &category, family_id) {
            Ok(snap) => {
                self.apply_snap(snap, cx);
                self.status = format!("Category `{category}` icon set to `{family_id}`");
            }
            Err(err) => self.status = format!("Category icon failed: {err}"),
        }
        cx.notify();
    }

    fn open_details(&mut self, family_id: &str, cx: &mut Context<Self>) {
        let Some(family) = self.snap.family(family_id).cloned() else {
            return;
        };
        let Some(project_root) = self.project_root(cx) else {
            return;
        };
        self.selected = Some(family_id.to_string());
        let selected_svg = self
            .visible_tiles()
            .into_iter()
            .find(|(_, item)| item.id == family_id)
            .map(|(tile, _)| tile.path)
            .filter(|path| !path.is_empty())
            .unwrap_or_else(|| family.featured_path.clone());
        let view = cx.entity();
        crate::icons_details::open_icon_details(
            cx,
            self.dark,
            crate::icons_details::IconDetailsRequest {
                family,
                library_root: PathBuf::from(&self.snap.root),
                project_root,
                selected_svg,
                thumbs: self.thumbs.clone(),
            },
            move |cx| {
                let _ = view.update(cx, |this, cx| this.edit_selected_meta(cx));
            },
        );
        cx.notify();
    }

    fn optimize_selected_svg(&mut self, cx: &mut Context<Self>) {
        let Some(family) = self.selected_family().cloned() else {
            self.status = "Select an icon to optimize".into();
            cx.notify();
            return;
        };
        let root = Path::new(&self.snap.root);
        let mut paths = Vec::new();
        if !family.featured_path.is_empty() {
            paths.push(resolve_icon_path(root, &family.featured_path));
        }
        for variant in &family.variants {
            if !variant.path.is_empty() {
                paths.push(resolve_icon_path(root, &variant.path));
            }
        }
        let report = crate::icons_jobs::optimize_svg_files_in_place(&paths);
        self.status = report.lines().last().unwrap_or("Optimized SVG").to_string();
        cx.notify();
    }

    fn edit_selected_meta(&mut self, cx: &mut Context<Self>) {
        let Some(family) = self.selected_family().cloned() else {
            return;
        };
        let dark = self.dark;
        let view = cx.entity();
        let meta = self
            .project_root(cx)
            .and_then(|root| crate::icons_catalog::family_note_meta(&root, &family.id).ok())
            .unwrap_or_default();
        crate::finance::catalog::prompt_fields(
            cx,
            dark,
            &format!("Edit icon — {}", family.id),
            vec![
                ("Title", family.title.clone()),
                ("Date", family.date.clone()),
                (
                    "Category",
                    family.categories.first().cloned().unwrap_or_default(),
                ),
                ("Tags", family.tags.join(", ")),
                ("Author", meta.author.clone()),
                ("Author email", meta.author_email.clone()),
                ("License", meta.license.clone()),
                ("License URL", meta.license_url.clone()),
                ("Permalink", meta.permalink.clone()),
                ("Permalink source", meta.permalink_source.clone()),
                ("Lang", meta.lang.clone()),
            ],
            move |cx, values| {
                let tags = values
                    .get(3)
                    .map(|text| {
                        text.split(',')
                            .map(str::trim)
                            .filter(|item| !item.is_empty())
                            .map(ToOwned::to_owned)
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let extra = crate::icons_catalog::FamilyNoteMeta {
                    author: values.get(4).cloned().unwrap_or_default(),
                    author_email: values.get(5).cloned().unwrap_or_default(),
                    license: values.get(6).cloned().unwrap_or_default(),
                    license_url: values.get(7).cloned().unwrap_or_default(),
                    permalink: values.get(8).cloned().unwrap_or_default(),
                    permalink_source: values.get(9).cloned().unwrap_or_default(),
                    lang: values.get(10).cloned().unwrap_or_default(),
                };
                let _ = view.update(cx, |this, cx| {
                    let Some(root) = this.project_root(cx) else {
                        return;
                    };
                    match crate::icons_catalog::update_family_note_meta(
                        &root,
                        &family.id,
                        values.first().map(String::as_str).unwrap_or(""),
                        values.get(1).map(String::as_str).unwrap_or(""),
                        values.get(2).map(String::as_str).unwrap_or(""),
                        &tags,
                        Some(&extra),
                    ) {
                        Ok(snap) => {
                            this.apply_snap(snap, cx);
                            this.status = format!("Updated `{}`", family.id);
                        }
                        Err(err) => this.status = format!("Edit failed: {err:#}"),
                    }
                    cx.notify();
                });
            },
        );
    }

    fn fill_keywords_with_ai(&mut self, family_id: String, path: String, cx: &mut Context<Self>) {
        let dark = self.dark;
        let view = cx.entity();
        crate::dev::dialogs::open_yes_no(
            cx,
            dark,
            "Vector Icons",
            "Fill keywords with AI for this icon? This sends one image request.",
            move |cx, result| {
                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                    return;
                }
                let _ = view.update(cx, |this, cx| {
                    this.status = "Filling keywords with AI…".into();
                    cx.notify();
                });
                let view = view.clone();
                let family_id = family_id.clone();
                let path = path.clone();
                let (category, tags) = view
                    .read(cx)
                    .snap
                    .family(&family_id)
                    .map(|family| {
                        (
                            family.categories.first().cloned().unwrap_or_default(),
                            family.tags.join("\n"),
                        )
                    })
                    .unwrap_or_default();
                let job_family = family_id.clone();
                cx.spawn(async move |cx| {
                    let outcome = cx
                        .background_executor()
                        .spawn(async move {
                            request_icon_keywords(&path, &job_family, &category, &tags)
                        })
                        .await;
                    let _ = view.update(cx, |this, cx| {
                        match outcome {
                            Ok(tags) => {
                                let Some(root) = this.project_root(cx) else {
                                    return;
                                };
                                match crate::icons_catalog::update_family_tags(
                                    &root, &family_id, &tags,
                                ) {
                                    Ok(snap) => {
                                        this.apply_snap(snap, cx);
                                        this.status = format!("Updated {} keywords", tags.len());
                                    }
                                    Err(err) => this.status = format!("Keywords failed: {err:#}"),
                                }
                            }
                            Err(err) => this.status = format!("Keywords failed: {err:#}"),
                        }
                        cx.notify();
                    });
                })
                .detach();
            },
        );
    }

    fn paste_from_clipboard(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.project_root(cx) else {
            self.status = "No icons folder is open".into();
            cx.notify();
            return;
        };
        let sources = clipboard_vector_sources(cx);
        if sources.is_empty() {
            self.status = "Clipboard has no SVG/AI/PDF/EPS files (or SVG text) to paste".into();
            cx.notify();
            return;
        }
        match crate::icons_catalog::import_vectors(&root, &sources) {
            Ok((snap, count)) => {
                self.apply_snap(snap, cx);
                self.status = if count == 1 {
                    "Pasted 1 vector file".into()
                } else {
                    format!("Pasted {count} vector files")
                };
                cx.notify();
            }
            Err(err) => {
                self.status = format!("{err:#}");
                cx.notify();
            }
        }
    }

    fn copy_selected_file(&mut self, cx: &mut Context<Self>) {
        let Some(family) = self.selected_family() else {
            self.status = "Select an icon to copy".into();
            cx.notify();
            return;
        };
        let path = if !family.featured_path.is_empty() {
            family.featured_path.clone()
        } else {
            family
                .variants
                .iter()
                .map(|variant| variant.path.clone())
                .find(|path| !path.is_empty())
                .unwrap_or_default()
        };
        if path.is_empty() {
            self.status = "No file path for the selected icon".into();
            cx.notify();
            return;
        }
        match crate::clipboard_image::write_file(cx, Path::new(&path)) {
            Ok(()) => {
                crate::toast::copied(cx);
                self.status = format!(
                    "Copied `{}`",
                    Path::new(&path)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or(&path)
                )
            }
            Err(err) => self.status = format!("Copy failed: {err}"),
        }
        cx.notify();
    }

    fn toggle_selected_favorite(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected.clone() else {
            self.status = "Select an icon to favorite".into();
            cx.notify();
            return;
        };
        let Some(root) = self.project_root(cx) else {
            return;
        };
        match crate::icons_catalog::toggle_favorites(&root, &[id]) {
            Ok(snap) => self.apply_snap(snap, cx),
            Err(err) => {
                self.status = format!("Favorite failed: {err}");
                cx.notify();
            }
        }
    }

    fn confirm_delete_selected(&mut self, cx: &mut Context<Self>) {
        let Some(family) = self.selected_family().cloned() else {
            self.status = "Select an icon to delete".into();
            cx.notify();
            return;
        };
        let dark = self.dark;
        let root = Path::new(&self.snap.root);
        let is_note = root.join("catalog.json").is_file() && root.join("icons").is_dir();
        let detail = if is_note {
            format!(
                "This will permanently remove the note folder `{}` and all variants.",
                family.folder
            )
        } else {
            "This will permanently remove the icon file(s) from disk.".into()
        };
        let message = format!(
            "Delete icon `{}` ({})?\n\n{detail}",
            family.title, family.id
        );
        let id = family.id.clone();
        let view = cx.entity();
        crate::dev::dialogs::open_yes_no(cx, dark, "Vector Icons", &message, move |cx, result| {
            if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                return;
            }
            let _ = view.update(cx, |this, cx| this.delete_family(&id, cx));
        });
    }

    fn delete_family(&mut self, family_id: &str, cx: &mut Context<Self>) {
        let Some(root) = self.project_root(cx) else {
            return;
        };
        match crate::icons_catalog::delete_family(&root, family_id) {
            Ok(snap) => {
                if self.selected.as_deref() == Some(family_id) {
                    self.selected = None;
                }
                self.apply_snap(snap, cx);
                self.status = format!("Deleted `{family_id}`");
                cx.notify();
            }
            Err(err) => {
                self.status = format!("Delete failed: {err}");
                cx.notify();
            }
        }
    }

    /// Restore keyboard focus on the icon grid after a show.
    pub fn on_reshow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_grid(window, cx);
        cx.notify();
    }

    fn focus_grid(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.tab_zone = 2;
        self.grid_focus.focus(window, cx);
    }

    fn grid_metrics(&self, window: &Window) -> (usize, f32) {
        let pane_w = (px_f32(window.viewport_size().width)
            - self.sidebar_w
            - self.variants_w
            - crate::splitter::HANDLE_PX * 2.
            - 1.
            - 8.
            - 16.)
            .max(120.);
        let (cols, tile) = fit_tiles(pane_w, self.snap.icon_size as f32 + TILE_PADDING);
        let row_h = (tile - TILE_PADDING).max(32.) + TILE_ROW_EXTRA;
        (cols.max(1), row_h)
    }

    fn select_family_id(&mut self, id: String, cx: &mut Context<Self>) {
        self.selected = Some(id.clone());
        self.variant_ix = 0;
        if let Some(root) = self.project_root(cx) {
            crate::icons_catalog::remember_selection(&root, &id);
        }
        cx.notify();
    }

    fn move_grid_selection(&mut self, dx: i32, dy: i32, window: &Window, cx: &mut Context<Self>) {
        let tiles = self.visible_tiles();
        let ids: Vec<String> = tiles.iter().map(|(_, family)| family.id.clone()).collect();
        let current = self
            .selected
            .as_ref()
            .and_then(|id| ids.iter().position(|item| item == id));
        let (cols, row_h) = self.grid_metrics(window);
        let Some(next) = crate::keyboard_nav::grid_step(current, dx, dy, cols, ids.len()) else {
            return;
        };
        self.select_family_id(ids[next].clone(), cx);
        crate::keyboard_nav::reveal_row(&self.grid_scroll, next / cols, row_h);
    }

    fn open_selected_icon(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tiles = self.visible_tiles();
        let Some(selected) = self.selected.clone() else {
            return;
        };
        let Some((tile, family)) = tiles
            .iter()
            .find(|(_, family)| family.id == selected)
            .map(|(tile, family)| (tile.clone(), family.clone()))
        else {
            return;
        };
        let path = if self.tab_zone == 3 {
            family_preview_paths(&family)
                .get(self.variant_ix)
                .cloned()
                .unwrap_or(tile.path)
        } else {
            tile.path
        };
        let paths = tiles
            .into_iter()
            .map(|(tile, _)| tile.path)
            .filter(|item| !item.is_empty())
            .collect();
        self.open_lightbox(path, paths, window, cx);
    }

    fn cycle_tab(&mut self, reverse: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.tab_zone = crate::keyboard_nav::next_zone(self.tab_zone, 4, reverse);
        match self.tab_zone {
            0 => self.search.update(cx, |input, cx| input.focus(window, cx)),
            1 => self.sidebar_focus.focus(window, cx),
            3 => self.variants_focus.focus(window, cx),
            _ => self.grid_focus.focus(window, cx),
        }
        cx.notify();
    }

    fn handle_grid_keystroke(
        &mut self,
        keystroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.lightbox.is_some() {
            return;
        }
        let key = keystroke.key.as_str();
        let mods = &keystroke.modifiers;
        let search_focused = crate::keyboard_nav::input_focused(&self.search, window, cx);
        if key == "tab" && !mods.control && !mods.alt {
            self.cycle_tab(mods.shift, window, cx);
            cx.stop_propagation();
            return;
        }
        if key == "f" && mods.control && !mods.shift && !mods.alt {
            self.tab_zone = 0;
            self.search.update(cx, |input, cx| {
                input.focus(window, cx);
                input.select_all(window, cx);
            });
            cx.stop_propagation();
            return;
        }
        if key == "f5" && !mods.modified() {
            self.refresh(cx);
            cx.stop_propagation();
            return;
        }
        if search_focused {
            if matches!(
                key,
                "left" | "right" | "enter" | "home" | "end" | "delete" | "backspace"
            ) || (mods.control && matches!(key, "c" | "v" | "a" | "x"))
            {
                return;
            }
        }
        if !mods.modified() {
            match key {
                "left" if self.tab_zone == 3 => {
                    let count = self
                        .selected_family()
                        .map(|family| family_preview_paths(family).len())
                        .unwrap_or(0);
                    if let Some(next) =
                        crate::keyboard_nav::list_step(Some(self.variant_ix), -1, count)
                    {
                        self.variant_ix = next;
                        cx.notify();
                    }
                    cx.stop_propagation();
                    return;
                }
                "right" if self.tab_zone == 3 => {
                    let count = self
                        .selected_family()
                        .map(|family| family_preview_paths(family).len())
                        .unwrap_or(0);
                    if let Some(next) =
                        crate::keyboard_nav::list_step(Some(self.variant_ix), 1, count)
                    {
                        self.variant_ix = next;
                        cx.notify();
                    }
                    cx.stop_propagation();
                    return;
                }
                "left" => {
                    self.move_grid_selection(-1, 0, window, cx);
                    cx.stop_propagation();
                    return;
                }
                "right" => {
                    self.move_grid_selection(1, 0, window, cx);
                    cx.stop_propagation();
                    return;
                }
                "up" => {
                    self.move_grid_selection(0, -1, window, cx);
                    cx.stop_propagation();
                    return;
                }
                "down" => {
                    self.move_grid_selection(0, 1, window, cx);
                    cx.stop_propagation();
                    return;
                }
                "enter" => {
                    self.open_selected_icon(window, cx);
                    cx.stop_propagation();
                    return;
                }
                _ => {}
            }
        }
        if search_focused {
            return;
        }
        if key == "c" && mods.control && !mods.alt && !mods.shift {
            self.copy_selected_file(cx);
            cx.stop_propagation();
            return;
        }
        if key == "v" && mods.control && !mods.alt && !mods.shift {
            self.paste_from_clipboard(cx);
            cx.stop_propagation();
            return;
        }
        if key == "delete" || key == "backspace" {
            self.confirm_delete_selected(cx);
            cx.stop_propagation();
            return;
        }
        if key == "d" && mods.control && !mods.alt && !mods.shift {
            self.toggle_selected_favorite(cx);
            cx.stop_propagation();
            return;
        }
        if key == "f" && mods.control && mods.shift && !mods.alt {
            self.toggle_selected_favorite(cx);
            cx.stop_propagation();
            return;
        }
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        crate::caption_chrome::toggle_cached_theme(&mut self.dark, cx);
        cx.notify();
    }

    fn pick_folder(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Open icons folder".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.open_path(&path.display().to_string(), cx);
            });
        })
        .detach();
    }

    fn pin_current(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.project_root(cx) else {
            return;
        };
        match crate::icons_catalog::pin_current(&root) {
            Ok(snap) => self.apply_snap(snap, cx),
            Err(err) => {
                self.status = format!("Pin failed: {err}");
                cx.notify();
            }
        }
    }

    fn unpin_current(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.project_root(cx) else {
            return;
        };
        match crate::icons_catalog::unpin_current(&root) {
            Ok(snap) => self.apply_snap(snap, cx),
            Err(err) => {
                self.status = format!("Unpin failed: {err}");
                cx.notify();
            }
        }
    }

    fn manage_pinned(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.project_root(cx) else {
            return;
        };
        let icons = cx.entity();
        crate::icons_pinned::open_manage_pinned(cx, self.dark, root, icons);
    }

    fn pick_and_import_vectors(&mut self, cx: &mut Context<Self>) {
        if self.snap.root.is_empty() {
            self.status = "No icons folder is open".into();
            cx.notify();
            return;
        }
        let view = cx.entity();
        crate::dev::dialogs::pick_files(cx, "Select vector images", move |cx, paths| {
            if paths.is_empty() {
                return;
            }
            let _ = view.update(cx, |this, cx| this.import_sources(&paths, cx));
        });
    }

    fn pick_and_add_variants(&mut self, cx: &mut Context<Self>) {
        if self.snap.root.is_empty() {
            self.status = "No icons folder is open".into();
            cx.notify();
            return;
        }
        let Some(family_id) = self.selected.clone() else {
            self.status = "Select an icon to add variants".into();
            cx.notify();
            return;
        };
        let view = cx.entity();
        crate::dev::dialogs::pick_files(cx, "Select variant files", move |cx, paths| {
            if paths.is_empty() {
                return;
            }
            let _ = view.update(cx, |this, cx| this.add_variants(&family_id, &paths, cx));
        });
    }

    fn import_sources(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        let Some(root) = self.project_root(cx) else {
            return;
        };
        match crate::icons_catalog::import_vectors(&root, paths) {
            Ok((snap, count)) => {
                self.apply_snap(snap, cx);
                self.status = if count == 1 {
                    "Imported 1 vector file".into()
                } else {
                    format!("Imported {count} vector files")
                };
                cx.notify();
            }
            Err(err) => {
                self.status = format!("{err:#}");
                cx.notify();
            }
        }
    }

    fn add_variants(&mut self, family_id: &str, paths: &[PathBuf], cx: &mut Context<Self>) {
        let Some(root) = self.project_root(cx) else {
            return;
        };
        match crate::icons_catalog::add_icon_variants(&root, family_id, paths) {
            Ok((snap, count)) => {
                self.apply_snap(snap, cx);
                self.status = format!("Added {count} variant file(s) to `{family_id}`");
                cx.notify();
            }
            Err(err) => {
                self.status = format!("{err:#}");
                cx.notify();
            }
        }
    }

    fn reveal_current(&mut self, cx: &mut Context<Self>) {
        if self.snap.root.is_empty() {
            self.status = "No icons folder is open.".into();
            cx.notify();
            return;
        }
        if let Err(err) = crate::icons_catalog::reveal(Path::new(&self.snap.root)) {
            self.status = format!("Reveal failed: {err}");
            cx.notify();
        }
    }

    fn copy_current_path(&mut self, cx: &mut Context<Self>) {
        if self.snap.root.is_empty() {
            self.status = "No icons folder is open.".into();
            cx.notify();
            return;
        }
        crate::toast::copy_text(cx, self.snap.root.clone());
        self.status = format!("Copied `{}`", self.snap.root);
        cx.notify();
    }

    fn open_thumbs_cache(&mut self, cx: &mut Context<Self>) {
        let path = thumbs_cache_dir();
        if let Err(err) = std::fs::create_dir_all(&path) {
            self.status = format!("Cache folder failed: {err}");
            cx.notify();
            return;
        }
        if let Err(err) = crate::icons_catalog::reveal(&path) {
            self.status = format!("Open cache failed: {err}");
            cx.notify();
            return;
        }
        self.status = format!("Opened `{}`", path.display());
        cx.notify();
    }

    fn show_cache_stats(&self, cx: &mut Context<Self>) {
        crate::app_menu::show_text_dialog(cx, self.dark, "Cache statistics", &thumbs_cache_stats());
    }

    fn render_app_menus(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let dark = self.dark;
        let root = self.project_root(cx).unwrap_or_default();
        let pinned = self.snap.pinned.clone();
        let recent = self.snap.recent.clone();
        let root_pinned = self.snap.root_pinned;
        crate::app_menu::menu_bar_items(vec![
            crate::app_menu::menu_button("icons-menu-file", "File", {
                let view = view.clone();
                let root = root.clone();
                move |menu, window, cx| {
                    let mut menu = menu
                        .item(crate::app_menu::view_item(
                            "Open folder…",
                            LucideIcon::FolderOpen,
                            view.clone(),
                            |this, _, cx| this.pick_folder(cx),
                        ))
                        .item(crate::app_menu::view_item(
                            "Reveal current folder in File Explorer",
                            LucideIcon::FolderOpen,
                            view.clone(),
                            |this, _, cx| this.reveal_current(cx),
                        ))
                        .item(crate::app_menu::view_item(
                            "Copy path to current folder",
                            LucideIcon::Copy,
                            view.clone(),
                            |this, _, cx| this.copy_current_path(cx),
                        ))
                        .item(crate::app_menu::view_item(
                            if root_pinned {
                                "Unpin current folder"
                            } else {
                                "Pin current folder"
                            },
                            LucideIcon::Pin,
                            view.clone(),
                            move |this, _, cx| {
                                if root_pinned {
                                    this.unpin_current(cx);
                                } else {
                                    this.pin_current(cx);
                                }
                            },
                        ))
                        .separator()
                        .item(crate::app_menu::view_item(
                            "Add Vector Image…",
                            LucideIcon::FolderPlus,
                            view.clone(),
                            |this, _, cx| this.pick_and_import_vectors(cx),
                        ))
                        .item(crate::app_menu::view_item(
                            "Add icon variants…",
                            LucideIcon::Layers,
                            view.clone(),
                            |this, _, cx| this.pick_and_add_variants(cx),
                        ))
                        .item(crate::app_menu::view_item(
                            "Paste vectors from clipboard",
                            LucideIcon::Clipboard,
                            view.clone(),
                            |this, _, cx| this.paste_from_clipboard(cx),
                        ));
                    let pinned_paths = pinned.clone();
                    let pinned_view = view.clone();
                    menu = menu.submenu_with_icon(
                        Some(crate::app_menu::menu_icon(LucideIcon::Pin)),
                        "Pinned folders",
                        window,
                        cx,
                        move |mut submenu, _, _| {
                            if pinned_paths.is_empty() {
                                submenu = submenu.item(PopupMenuItem::new("(none)").disabled(true));
                            } else {
                                for path in &pinned_paths {
                                    let open = path.clone();
                                    let view = pinned_view.clone();
                                    submenu = submenu.item(
                                        PopupMenuItem::new(library_menu_label(path))
                                            .icon(crate::app_menu::menu_icon(LucideIcon::Folder))
                                            .on_click(move |_, _, cx| {
                                                let _ = view.update(cx, |this, cx| {
                                                    this.open_path(&open, cx);
                                                });
                                            }),
                                    );
                                }
                            }
                            let manage_view = pinned_view.clone();
                            submenu.separator().item(
                                PopupMenuItem::new("Manage pinned folders…")
                                    .icon(crate::app_menu::menu_icon(LucideIcon::FolderCog))
                                    .on_click(move |_, _, cx| {
                                        let _ = manage_view
                                            .update(cx, |this, cx| this.manage_pinned(cx));
                                    }),
                            )
                        },
                    );
                    let recent_paths = recent.clone();
                    let recent_view = view.clone();
                    menu = menu.submenu_with_icon(
                        Some(crate::app_menu::menu_icon(LucideIcon::Clock)),
                        "Recent folders",
                        window,
                        cx,
                        move |mut submenu, _, _| {
                            if recent_paths.is_empty() {
                                submenu.item(PopupMenuItem::new("(empty)").disabled(true))
                            } else {
                                for path in &recent_paths {
                                    let open = path.clone();
                                    let view = recent_view.clone();
                                    submenu = submenu.item(
                                        PopupMenuItem::new(library_menu_label(path))
                                            .icon(crate::app_menu::menu_icon(LucideIcon::Folder))
                                            .on_click(move |_, _, cx| {
                                                let _ = view.update(cx, |this, cx| {
                                                    this.open_path(&open, cx);
                                                });
                                            }),
                                    );
                                }
                                submenu
                            }
                        },
                    );
                    menu.separator()
                        .item(crate::app_menu::view_item(
                            "Refresh catalog",
                            LucideIcon::RefreshCw,
                            view.clone(),
                            |this, _, cx| this.refresh(cx),
                        ))
                        .separator()
                        .item(crate::app_menu::view_item(
                            "Check images",
                            LucideIcon::Construction,
                            view.clone(),
                            |this, _, cx| this.run_icons_job(false, cx),
                        ))
                        .item(crate::app_menu::view_item(
                            "Beautify and optimize icons",
                            LucideIcon::Gem,
                            view.clone(),
                            |this, _, cx| this.run_icons_job(true, cx),
                        ))
                        .separator()
                        .item(crate::app_menu::view_item(
                            "Open thumbs cache",
                            LucideIcon::FolderOpen,
                            view.clone(),
                            |this, _, cx| this.open_thumbs_cache(cx),
                        ))
                        .item(crate::app_menu::view_item(
                            "Cache statistics",
                            LucideIcon::ChartColumn,
                            view.clone(),
                            |this, _, cx| this.show_cache_stats(cx),
                        ))
                        .separator()
                        .item(crate::app_menu::app_item(
                            "Settings",
                            LucideIcon::Settings,
                            {
                                let root = root.clone();
                                move |_, cx| {
                                    crate::dev::settings::open_for_app(
                                        cx,
                                        root.clone(),
                                        dark,
                                        "icons",
                                        "Vector Icons settings",
                                    );
                                }
                            },
                        ))
                        .item(crate::app_menu::app_item(
                            "Exit",
                            LucideIcon::LogOut,
                            |_, _| {
                                hsk_win::hide_gpui_window(WINDOW_TITLE);
                            },
                        ))
                }
            }),
            crate::app_menu::menu_button("icons-menu-help", "Help", {
                let root = root.clone();
                move |menu, _, _| {
                    crate::app_menu::help_menu(
                        menu,
                        "Vector Icons",
                        "Browse and drag SVG/AI/PDF/EPS icon folders (Harrix-Vector-Icons or flat dumps).",
                        ICONS_SHORTCUTS.join("\n"),
                        root.clone(),
                        dark,
                    )
                }
            }),
        ])
    }

    fn render_titlebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let content_w = (px_f32(window.viewport_size().width)
            - crate::caption_chrome::TITLEBAR_CONTROLS_W)
            .max(200.);
        let dark = self.dark;
        let icon = self.caption_icon.clone();
        let title = if self.snap.root.is_empty() {
            WINDOW_TITLE.to_string()
        } else {
            format!(
                "Vector Icons — {} - Harrix Swiss Knife",
                library_menu_label(&self.snap.root)
            )
        };
        crate::caption_chrome::caption_title_bar()
            .h(px(crate::caption_chrome::CAPTION_ROW_PX))
            .bg(p.titlebar_bg)
            .border_color(gpui_kit::transparent_black())
            .child(
                h_flex()
                    .id("icons-caption")
                    .h_full()
                    .w(px(content_w))
                    .min_w_0()
                    .pr_1()
                    .gap_2()
                    .items_center()
                    .overflow_hidden()
                    .child(crate::caption_chrome::caption_icon_button(
                        icon,
                        p.text,
                        WINDOW_TITLE,
                        window,
                    ))
                    .child(crate::caption_chrome::caption_title(title, p.text))
                    .child(div().flex_1())
                    .child(self.render_app_menus(cx))
                    .child(crate::caption_chrome::caption_theme_toggle(
                        "icons-theme",
                        "icons-theme-btn",
                        dark,
                        p.text,
                        cx.listener(|this, _, _, cx| this.toggle_theme(cx)),
                    )),
            )
    }

    /// Folder, icon size, View, search, and refresh in one row, like Python.
    fn render_toolbar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let label = |text: &'static str| {
            div()
                .flex_shrink_0()
                .text_sm()
                .text_color(p.text)
                .child(text)
        };
        h_flex()
            .id("icons-toolbar")
            .flex_shrink_0()
            .w_full()
            .h(px(44.))
            .px_2()
            .gap_2()
            .items_center()
            .child(label("Folder"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(160.))
                    .child(self.render_folder_combo(cx)),
            )
            .child(label("Icon size"))
            .child(
                div()
                    .w(px(120.))
                    .flex_shrink_0()
                    .child(Slider::new(&self.size_slider).bg(p.accent)),
            )
            .child(
                div()
                    .id("icons-size-value")
                    .w(px(28.))
                    .flex_shrink_0()
                    .text_sm()
                    .text_color(p.text)
                    .cursor_pointer()
                    .tooltip(crate::tooltip::hover("Double-click to type an icon size"))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &MouseDownEvent, _, cx| {
                            if event.click_count >= 2 {
                                this.prompt_icon_size(cx);
                            }
                        }),
                    )
                    .child(self.snap.icon_size.to_string()),
            )
            .when(self.snap.view_modes.len() > 1, |row| {
                row.child(label("View")).child(
                    div()
                        .flex()
                        .flex_col()
                        .w(px(250.))
                        .flex_shrink_0()
                        .child(self.render_view_combo(cx)),
                )
            })
            .child(
                div()
                    .flex_grow(2.)
                    .flex_basis(px(0.))
                    .min_w(px(160.))
                    .child(crate::field_chrome::wrap_fill_tip(
                        &self.search,
                        window,
                        cx,
                        Input::new(&self.search).prefix(crate::field_chrome::search_prefix(cx)),
                        None,
                        "Clear search",
                    )),
            )
            .child(
                Button::new("icons-refresh")
                    .outline()
                    .icon(crate::app_menu::menu_icon(LucideIcon::RefreshCw))
                    .tooltip("Refresh catalog")
                    .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
            )
    }

    /// Open library: pinned folders first, then recent ones.
    fn render_folder_combo(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let root = self.snap.root.clone();
        let mut seen = HashSet::new();
        let folders: Vec<String> = self
            .snap
            .pinned
            .iter()
            .chain(&self.snap.recent)
            .chain(std::iter::once(&root))
            .filter(|path| !path.is_empty() && seen.insert((*path).clone()))
            .filter(|path| **path == root || Path::new(path).is_dir())
            .cloned()
            .collect();
        let view = cx.weak_entity();
        let tip =
            "Open icons library root. This is separate from the Folders filter in the left pane.";
        Button::new("icons-folder-combo")
            .outline()
            .w_full()
            .label(if root.is_empty() {
                "No folder open".to_string()
            } else {
                library_menu_label(&root)
            })
            .dropdown_caret(true)
            .tooltip(if root.is_empty() {
                tip.to_string()
            } else {
                format!("{root}\n{tip}")
            })
            .dropdown_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                let mut menu = menu.min_w(px(280.));
                for path in &folders {
                    let open = path.clone();
                    let view = view.clone();
                    menu = menu.item(
                        PopupMenuItem::new(library_menu_label(path))
                            // A row icon would take the place of the check mark.
                            .when(*path != root, |item| {
                                item.icon(crate::app_menu::menu_icon(LucideIcon::Folder))
                            })
                            .checked(*path == root)
                            .on_click(move |_, _, cx| {
                                let _ = view.update(cx, |this, cx| this.open_path(&open, cx));
                            }),
                    );
                }
                let add_view = view.clone();
                let manage_view = view.clone();
                menu.separator()
                    .item(
                        PopupMenuItem::new("Open folder…")
                            .icon(crate::app_menu::menu_icon(LucideIcon::FolderPlus))
                            .on_click(move |_, _, cx| {
                                let _ = add_view.update(cx, |this, cx| this.pick_folder(cx));
                            }),
                    )
                    .item(
                        PopupMenuItem::new("Manage pinned folders…")
                            .icon(crate::app_menu::menu_icon(LucideIcon::FolderCog))
                            .on_click(move |_, _, cx| {
                                let _ = manage_view.update(cx, |this, cx| this.manage_pinned(cx));
                            }),
                    )
            })
    }

    /// View modes of the open library, each with an example picture.
    fn render_view_combo(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let modes: Vec<(String, String, Option<Arc<RenderImage>>)> = self
            .snap
            .view_modes
            .iter()
            .map(|mode| {
                (
                    mode.id.clone(),
                    mode.label.clone(),
                    self.icon_raster(&mode.example, VIEW_ICON_PX, cx),
                )
            })
            .collect();
        let current = self.snap.view_mode.clone();
        let (label, raster) = modes
            .iter()
            .find(|(id, _, _)| *id == current)
            .or_else(|| modes.first())
            .map(|(_, label, raster)| (label.clone(), raster.clone()))
            .unwrap_or_default();
        let view = cx.weak_entity();
        Button::new("icons-view-combo")
            .outline()
            .w_full()
            .child(view_mode_row(label, raster))
            .dropdown_caret(true)
            .dropdown_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                let mut menu = menu.min_w(px(250.));
                for (id, label, raster) in &modes {
                    let view = view.clone();
                    let mode = id.clone();
                    let label = label.clone();
                    let raster = raster.clone();
                    menu = menu.item(
                        PopupMenuItem::element(move |_, _| {
                            view_mode_row(label.clone(), raster.clone())
                        })
                        .checked(*id == current)
                        .on_click(move |_, _, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.set_pref("view_mode", serde_json::json!(mode), cx);
                            });
                        }),
                    );
                }
                menu
            })
    }

    /// Titled sidebar pane with its own scroll.
    fn sidebar_pane(
        id: &'static str,
        title: &'static str,
        tip: &'static str,
        scroll: &ScrollHandle,
        list: impl IntoElement,
        p: &Palette,
    ) -> impl IntoElement {
        v_flex()
            .size_full()
            .min_h_0()
            .child(
                div()
                    .id(SharedString::from(format!("{id}-title")))
                    .flex_shrink_0()
                    .px_2()
                    .py_1()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .tooltip(crate::tooltip::hover(tip))
                    .child(title),
            )
            .child(crate::scroll_pane::vertical(id, scroll, list))
    }

    /// Shared look of a folder or category row.
    fn sidebar_row(id: String, selected: bool, p: &Palette) -> Stateful<IdentityDiv> {
        div()
            .id(SharedString::from(id))
            .flex()
            .w_full()
            .flex_none()
            .items_center()
            .rounded(px(4.))
            .border_1()
            .cursor_pointer()
            .text_sm()
            .text_color(p.text)
            .border_color(if selected {
                p.accent
            } else {
                gpui_kit::transparent_black()
            })
            .when(selected, |row| row.bg(p.selection))
            .when(!selected, |row| row.hover(|row| row.bg(p.hover)))
    }

    /// Repository folders as a tree with collapsible branches.
    fn render_folder_tree(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let logo = self.caption_icon.display().to_string();
        let mut list = v_flex().w_full().flex_none().px_1().child(
            Self::sidebar_row("folder-all".into(), self.folder_filter.is_none(), &p)
                .h(px(24.))
                .gap_1()
                .child(div().w(px(FOLDER_ICON_PX)).flex_shrink_0())
                .child(self.icon_image(&logo, FOLDER_ICON_PX, cx))
                .child("(All)")
                .on_click(cx.listener(|this, _, _, cx| this.pick_folder_filter(None, cx))),
        );
        for (index, prefix) in self.snap.folders.iter().enumerate() {
            let hidden = prefix
                .match_indices('/')
                .any(|(end, _)| self.collapsed_folders.contains(&prefix[..end]));
            if hidden {
                continue;
            }
            let depth = prefix.matches('/').count();
            let name = prefix.rsplit('/').next().unwrap_or(prefix).to_string();
            let has_children = self.snap.folders.get(index + 1).is_some_and(|next| {
                next != prefix && crate::icons_catalog::folder_matches(next, prefix)
            });
            let collapsed = self.collapsed_folders.contains(prefix);
            let toggle = prefix.clone();
            let pick = prefix.clone();
            let chevron = div()
                .id(SharedString::from(format!("folder-toggle-{prefix}")))
                .size(px(FOLDER_ICON_PX))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .when(has_children, |el| {
                    el.child(
                        Icon::new(if collapsed {
                            LucideIcon::ChevronRight
                        } else {
                            LucideIcon::ChevronDown
                        })
                        .with_size(px(12.))
                        .text_color(p.text_secondary),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        if !this.collapsed_folders.remove(&toggle) {
                            this.collapsed_folders.insert(toggle.clone());
                        }
                        cx.notify();
                    }))
                });
            list = list.child(
                Self::sidebar_row(
                    format!("folder-{prefix}"),
                    self.folder_filter.as_deref() == Some(prefix.as_str()),
                    &p,
                )
                .h(px(24.))
                .gap_1()
                .pl(px(depth as f32 * 12.))
                .tooltip(crate::tooltip::hover(prefix.clone()))
                .child(chevron)
                .child(
                    Icon::new(LucideIcon::Folder)
                        .with_size(px(FOLDER_ICON_PX))
                        .text_color(rgb(FOLDER_ICON_COLOR)),
                )
                .child(div().min_w_0().truncate().child(name))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.pick_folder_filter(Some(pick.clone()), cx);
                })),
            );
        }
        Self::sidebar_pane(
            "folders",
            "Folders",
            "Filter icons by repository folder. Separate from the library Folder combo above.",
            &self.folder_scroll,
            list,
            &p,
        )
    }

    /// Categories with a picture of one icon from each.
    fn render_categories(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let logo = self.caption_icon.display().to_string();
        let mut list = v_flex().w_full().flex_none().px_1().child(
            Self::sidebar_row("category-all".into(), self.category_filter.is_none(), &p)
                .h(px(36.))
                .px_1()
                .gap_2()
                .child(self.icon_image(&logo, CATEGORY_ICON_PX, cx))
                .child("(All)")
                .on_click(cx.listener(|this, _, _, cx| this.pick_category_filter(None, cx))),
        );
        let favorites = (!self.snap.favorites.is_empty()).then(|| FAVORITES.to_string());
        for name in favorites.iter().chain(&self.snap.categories) {
            let picture = match self.snap.category_icons.get(name) {
                Some(path) if !path.is_empty() => self.icon_image(path, CATEGORY_ICON_PX, cx),
                _ => div().size(px(CATEGORY_ICON_PX)).into_any_element(),
            };
            let pick = name.clone();
            list = list.child(
                Self::sidebar_row(
                    format!("category-{name}"),
                    self.category_filter.as_deref() == Some(name.as_str()),
                    &p,
                )
                .h(px(36.))
                .px_1()
                .gap_2()
                .tooltip(crate::tooltip::hover(name.clone()))
                .child(picture)
                .child(div().min_w_0().truncate().child(name.clone()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.pick_category_filter(Some(pick.clone()), cx);
                })),
            );
        }
        Self::sidebar_pane(
            "categories",
            "Categories",
            "Filter icons by category. Clears the folder filter when applied.",
            &self.category_scroll,
            list,
            &p,
        )
    }

    fn render_tile(
        &self,
        tile: &GridTile,
        family: &IconFamily,
        tile_w: f32,
        index: usize,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.selected.as_deref() == Some(family.id.as_str());
        let id = family.id.clone();
        let path = tile.path.clone();
        let title = family.title.clone();
        let subtitle = display_filename(family, &tile.path);
        let show_num = self.snap.show_numbers;
        let fav = self.snap.is_favorite(&family.id);
        let icon_size = (tile_w - TILE_PADDING).max(32.);
        let menu_path = path.clone();
        let menu_id = id.clone();
        let view = cx.weak_entity();
        let mut tip = format!("{}\n{}\n{}", family.title, family.id, tile.path);
        if family.trademark {
            tip.push_str("\n\nEditorial Use Only / Trademarked Character");
        }
        if tile.is_fallback {
            tip.push_str("\nFallback: family has no selected variant kind for this View");
        }
        // Keep the variant number at the end of a long name readable.
        let subtitle = elide_middle(&subtitle, ((tile_w - 12.) / 6.) as usize);
        let title_line = format!(
            "{}{}{}{}",
            if show_num {
                format!("{}. ", index + 1)
            } else {
                String::new()
            },
            if fav { "★ " } else { "" },
            title,
            if tile.is_fallback { " (no match)" } else { "" }
        );
        // Python IconMode: transparent idle chrome; soft-blue fill + accent border only when selected.
        v_flex()
            .id(SharedString::from(format!("tile-{index}-{id}")))
            .w(px(tile_w))
            .h(px(icon_size + TILE_ROW_EXTRA - TILE_GAP))
            .flex_none()
            .overflow_hidden()
            .p_1()
            .rounded(px(TILE_RADIUS))
            .border_1()
            .border_color(if selected {
                p.accent
            } else {
                gpui_kit::transparent_black()
            })
            .bg(if selected {
                p.selection
            } else {
                gpui_kit::transparent_black()
            })
            .hover(|el| if selected { el } else { el.bg(p.tile_hover) })
            .cursor_pointer()
            .tooltip(crate::tooltip::hover(tip))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.select_family_id(id.clone(), cx);
                this.tab_zone = 2;
                this.grid_focus.focus(window, cx);
            }))
            .on_mouse_down(MouseButton::Left, {
                let path = path.clone();
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    this.tab_zone = 2;
                    this.grid_focus.focus(window, cx);
                    if event.click_count >= 2 {
                        let paths = this
                            .visible_tiles()
                            .into_iter()
                            .map(|(tile, _)| tile.path)
                            .filter(|item| !item.is_empty())
                            .collect();
                        this.open_lightbox(path.clone(), paths, window, cx);
                    }
                })
            })
            .context_menu(move |menu, _window, menu_cx| {
                crate::app_menu::set_menu_dark(Theme::global(menu_cx).is_dark());
                let open_path = menu_path.clone();
                let fav_id = menu_id.clone();
                let delete_id = menu_id.clone();
                let reveal_path = menu_path.clone();
                let illustrator_path = menu_path.clone();
                let view = view.clone();
                menu.item(
                    PopupMenuItem::new("Open")
                        .icon(crate::app_menu::menu_icon(LucideIcon::FolderOpen))
                        .on_click({
                            let open_path = open_path.clone();
                            let view = view.clone();
                            move |_, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    match crate::icons_catalog::open_default(std::path::Path::new(
                                        &open_path,
                                    )) {
                                        Ok(()) => {
                                            this.status = format!("Opened `{open_path}`");
                                        }
                                        Err(err) => {
                                            this.status = format!("Open failed: {err}");
                                        }
                                    }
                                    cx.notify();
                                });
                            }
                        }),
                )
                .item(
                    PopupMenuItem::new("Reveal in Explorer")
                        .icon(crate::app_menu::menu_icon(LucideIcon::Folder))
                        .on_click({
                            let reveal_path = reveal_path.clone();
                            let view = view.clone();
                            move |_, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    match crate::icons_catalog::reveal(std::path::Path::new(
                                        &reveal_path,
                                    )) {
                                        Ok(()) => {
                                            this.status = format!("Revealed `{reveal_path}`");
                                        }
                                        Err(err) => {
                                            this.status = format!("Reveal failed: {err}");
                                        }
                                    }
                                    cx.notify();
                                });
                            }
                        }),
                )
                .item(
                    PopupMenuItem::new("Icon details…")
                        .icon(crate::app_menu::menu_icon(LucideIcon::Info))
                        .on_click({
                            let view = view.clone();
                            let menu_id = menu_id.clone();
                            move |_, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    this.selected = Some(menu_id.clone());
                                    this.open_details(&menu_id, cx);
                                });
                            }
                        }),
                )
                .item(
                    PopupMenuItem::new("Optimize SVG")
                        .icon(crate::app_menu::menu_icon(LucideIcon::Sparkles))
                        .on_click({
                            let view = view.clone();
                            let menu_id = menu_id.clone();
                            move |_, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    this.selected = Some(menu_id.clone());
                                    this.optimize_selected_svg(cx);
                                });
                            }
                        }),
                )
                .item(
                    PopupMenuItem::new("Edit icon…")
                        .icon(crate::app_menu::menu_icon(LucideIcon::Pencil))
                        .on_click({
                            let view = view.clone();
                            let menu_id = menu_id.clone();
                            move |_, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    this.selected = Some(menu_id.clone());
                                    this.edit_selected_meta(cx);
                                });
                            }
                        }),
                )
                .item(
                    PopupMenuItem::new("Fill keywords with AI…")
                        .icon(crate::app_menu::menu_icon(LucideIcon::Sparkles))
                        .on_click({
                            let view = view.clone();
                            let menu_id = menu_id.clone();
                            let menu_path = menu_path.clone();
                            move |_, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    this.selected = Some(menu_id.clone());
                                    this.fill_keywords_with_ai(
                                        menu_id.clone(),
                                        menu_path.clone(),
                                        cx,
                                    );
                                });
                            }
                        }),
                )
                .item(
                    PopupMenuItem::new("Copy contents")
                        .icon(crate::app_menu::menu_icon(LucideIcon::ClipboardCopy))
                        .on_click({
                            let copy_path = menu_path.clone();
                            let view = view.clone();
                            move |_, _, cx| {
                                let path = std::path::Path::new(&copy_path);
                                let _ = view.update(cx, |this, cx| {
                                    if path.extension().and_then(|ext| ext.to_str()) != Some("svg")
                                    {
                                        this.status =
                                            "Copy contents is available only for SVG files.".into();
                                    } else {
                                        match std::fs::read_to_string(path) {
                                            Ok(text) => {
                                                crate::toast::copy_text(cx, text);
                                                this.status = format!(
                                                    "Copied contents of `{}`",
                                                    path.display()
                                                );
                                            }
                                            Err(err) => {
                                                this.status =
                                                    format!("Copy contents failed: {err}");
                                            }
                                        }
                                    }
                                    cx.notify();
                                });
                            }
                        }),
                )
                .item(
                    PopupMenuItem::new("Copy path")
                        .icon(crate::app_menu::menu_icon(LucideIcon::Copy))
                        .on_click({
                            let copy_path = menu_path.clone();
                            move |_, _, cx| {
                                crate::toast::copy_text(cx, copy_path.clone());
                            }
                        }),
                )
                .item(
                    PopupMenuItem::new("Copy filename")
                        .icon(crate::app_menu::menu_icon(LucideIcon::File))
                        .on_click({
                            let copy_path = menu_path.clone();
                            move |_, _, cx| {
                                let name = std::path::Path::new(&copy_path)
                                    .file_name()
                                    .and_then(|value| value.to_str())
                                    .unwrap_or(&copy_path)
                                    .to_string();
                                crate::toast::copy_text(cx, name);
                            }
                        }),
                )
                .item(
                    PopupMenuItem::new("Toggle favorite")
                        .icon(crate::app_menu::menu_icon(LucideIcon::Star))
                        .on_click({
                            let fav_id = fav_id.clone();
                            let view = view.clone();
                            move |_, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    if let Some(root) = this.project_root(cx) {
                                        match crate::icons_catalog::toggle_favorites(
                                            &root,
                                            &[fav_id.clone()],
                                        ) {
                                            Ok(snap) => this.apply_snap(snap, cx),
                                            Err(err) => {
                                                this.status = format!("Favorite failed: {err}");
                                                cx.notify();
                                            }
                                        }
                                    }
                                });
                            }
                        }),
                )
                .item(
                    PopupMenuItem::new("Set as category icon")
                        .icon(crate::app_menu::menu_icon(LucideIcon::Image))
                        .on_click({
                            let view = view.clone();
                            let menu_id = menu_id.clone();
                            move |_, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    this.set_as_category_icon(&menu_id, cx);
                                });
                            }
                        }),
                )
                .item(
                    PopupMenuItem::new("Delete")
                        .icon(crate::app_menu::menu_icon(LucideIcon::Trash))
                        .on_click({
                            let delete_id = delete_id.clone();
                            let view = view.clone();
                            move |_, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    this.selected = Some(delete_id.clone());
                                    this.confirm_delete_selected(cx);
                                });
                            }
                        }),
                )
                .item(
                    PopupMenuItem::new("Open in Illustrator")
                        .icon(crate::app_menu::menu_icon(LucideIcon::PenTool))
                        .on_click({
                            let view = view.clone();
                            move |_, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
                                        this.status = "Project root is unavailable".into();
                                        cx.notify();
                                        return;
                                    };
                                    match crate::icons_catalog::open_illustrator(
                                        &globals.project_root(),
                                        std::path::Path::new(&illustrator_path),
                                    ) {
                                        Ok(()) => {
                                            this.status = format!(
                                                "Opened in Illustrator `{illustrator_path}`"
                                            );
                                        }
                                        Err(err) => {
                                            this.status = format!("Illustrator failed: {err}");
                                        }
                                    }
                                    cx.notify();
                                });
                            }
                        }),
                )
            })
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(icon_size))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .when(tile.is_fallback, |el| el.opacity(FALLBACK_OPACITY))
                            .child(self.icon_image(&path, icon_size, cx)),
                    )
                    .when(family.trademark, |el| {
                        el.child(
                            div().absolute().top_1().right_1().child(
                                Icon::new(LucideIcon::TriangleAlert)
                                    .with_size(px(16.))
                                    .text_color(rgb(0xE6_8A_00)),
                            ),
                        )
                    }),
            )
            .child(
                div()
                    .w_full()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .text_center()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(title_line),
            )
            .child(
                div()
                    .w_full()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .text_center()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(subtitle),
            )
    }

    fn render_grid(
        &self,
        tiles: &[(GridTile, IconFamily)],
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.palette();
        // Side panels, two splitters, the panel border, and the paddings below.
        let pane_w = (px_f32(window.viewport_size().width)
            - self.sidebar_w
            - self.variants_w
            - crate::splitter::HANDLE_PX * 2.
            - 1.
            - 8.
            - 16.)
            .max(120.);
        let (cols, tile) = fit_tiles(pane_w, self.snap.icon_size as f32 + TILE_PADDING);
        let row_h = (tile - TILE_PADDING).max(32.) + TILE_ROW_EXTRA;

        let mut body = div()
            .id("icons-grid-scroll")
            .track_focus(&self.grid_focus)
            .tab_index(2)
            .size_full()
            .flex()
            .flex_col()
            .pl(px(8.))
            .pr(px(16.))
            .overflow_y_scroll()
            .track_scroll(&self.grid_scroll)
            .on_scroll(cx.listener(|_, _, _, cx| cx.notify()));

        if tiles.is_empty() {
            let has_folder = !self.snap.root.is_empty();
            let has_search = !self.query.trim().is_empty();
            let has_meta = self.folder_filter.is_some()
                || self.category_filter.is_some()
                || self.meta_filter.is_some();
            let (message, primary, secondary) = if !has_folder {
                (
                    "No icons folder is open.\nUse File → Open folder… or configure path_vector_icons."
                        .to_string(),
                    Some("Open folder…"),
                    None,
                )
            } else if has_search && has_meta {
                (
                    "No icons match the current search and meta filter.".into(),
                    Some("Clear search"),
                    Some("Clear all filters"),
                )
            } else if has_search {
                (
                    "No icons match the current search.".into(),
                    Some("Clear search"),
                    None,
                )
            } else if has_meta {
                (
                    "No icons match the current meta filter.".into(),
                    Some("Clear filter"),
                    None,
                )
            } else {
                (
                    "No icons in this view.\nTry another folder or category, or add vector images."
                        .into(),
                    None,
                    None,
                )
            };
            body = body.child(
                v_flex()
                    .flex_none()
                    .p_8()
                    .gap_3()
                    .items_start()
                    .child(div().text_sm().text_color(p.text_secondary).child(message))
                    .child(
                        h_flex()
                            .gap_2()
                            .when_some(primary, |el, label| {
                                el.child(
                                    Button::new("icons-empty-primary")
                                        .primary()
                                        .icon(match label {
                                            "Open folder…" => LucideIcon::FolderOpen,
                                            "Clear search" => LucideIcon::SearchX,
                                            _ => LucideIcon::ListFilter,
                                        })
                                        .label(label)
                                        .on_click(cx.listener(
                                            move |this, _, window, cx| match label {
                                                "Open folder…" => this.pick_folder(cx),
                                                "Clear search" => {
                                                    this.query.clear();
                                                    this.search.update(cx, |input, cx| {
                                                        input.set_value("", window, cx);
                                                    });
                                                    cx.notify();
                                                }
                                                "Clear filter" => {
                                                    this.pick_folder_filter(None, cx);
                                                }
                                                _ => {}
                                            },
                                        )),
                                )
                            })
                            .when_some(secondary, |el, label| {
                                el.child(
                                    Button::new("icons-empty-secondary")
                                        .ghost()
                                        .icon(LucideIcon::ListFilter)
                                        .label(label)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.query.clear();
                                            this.search.update(cx, |input, cx| {
                                                input.set_value("", window, cx);
                                            });
                                            this.pick_folder_filter(None, cx);
                                        })),
                                )
                            }),
                    ),
            );
        } else {
            let total_rows = tiles.len().div_ceil(cols);
            let scroll_y = (-px_f32(self.grid_scroll.offset().y)).max(0.);
            let mut view_h = px_f32(self.grid_scroll.bounds().size.height);
            if view_h < 1. {
                view_h = (px_f32(window.viewport_size().height) - 140.).max(240.);
            }
            let first = ((scroll_y / row_h).floor() as usize).saturating_sub(GRID_VIRTUAL_OVERSCAN);
            let visible = ((view_h / row_h).ceil() as usize + GRID_VIRTUAL_OVERSCAN * 2 + 1).max(1);
            let last = (first + visible).min(total_rows);
            let top_pad = first as f32 * row_h;
            let bottom_pad = total_rows.saturating_sub(last) as f32 * row_h;

            if top_pad > 0. {
                body = body.child(div().w_full().h(px(top_pad)).flex_none());
            }
            for row_ix in first..last {
                let start = row_ix * cols;
                let end = (start + cols).min(tiles.len());
                let mut row = h_flex()
                    .gap(px(TILE_GAP))
                    .w_full()
                    .h(px(row_h))
                    .flex_none()
                    .items_start();
                for (col_ix, (tile_item, family)) in tiles[start..end].iter().enumerate() {
                    let index = start + col_ix;
                    row = row.child(self.render_tile(tile_item, family, tile, index, &p, cx));
                }
                body = body.child(row);
            }
            if bottom_pad > 0. {
                body = body.child(div().w_full().h(px(bottom_pad)).flex_none());
            }
        }

        // h_flex centers on the cross axis; without h_full the pane grows with
        // content and the inner overflow_y_scroll never gets a viewport bound.
        let filter_bar = self.meta_filter.clone().map(|(kind, value)| {
            h_flex()
                .w_full()
                .gap_2()
                .px_3()
                .py_1()
                .border_b_1()
                .border_color(p.border)
                .child(
                    div()
                        .flex_1()
                        .text_xs()
                        .text_color(p.text)
                        .child(format!("Filter: {}: {value}", meta_kind_label(&kind))),
                )
                .child(
                    Button::new("icons-clear-meta")
                        .ghost()
                        .icon(LucideIcon::X)
                        .label("Clear filter")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.pick_folder_filter(None, cx);
                        })),
                )
        });
        let view = cx.weak_entity();
        let sort = self.snap.sort.clone();
        let reverse = self.snap.sort_reverse;
        let show_numbers = self.snap.show_numbers;
        v_flex()
            .id("icons-grid-pane")
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .when_some(filter_bar, |el, bar| el.child(bar))
            .child(
                div()
                    .id("icons-count")
                    .flex_shrink_0()
                    .px_3()
                    .py_1()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .tooltip(crate::tooltip::hover(
                        "Tiles are the visible grid entries for the current View. Families are logical icons. Catalog total is everything in the open library.",
                    ))
                    .child(count_text(tiles)),
            )
            .drag_over::<ExternalPaths>(|style, _, _, _| style.bg(hexa(0x3A_78_BC, 0.12)))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                let sources = paths.paths().to_vec();
                this.import_sources(&sources, cx);
            }))
            .context_menu(move |menu, _, menu_cx| {
                crate::app_menu::set_menu_dark(Theme::global(menu_cx).is_dark());
                let view = view.clone();
                let numbers_label = if show_numbers {
                    "Hide numbers"
                } else {
                    "Show numbers"
                };
                menu.item(PopupMenuItem::new(numbers_label).on_click({
                    let view = view.clone();
                    move |_, _, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.set_pref("show_numbers", serde_json::json!(!show_numbers), cx);
                        });
                    }
                }))
                .item(
                    PopupMenuItem::new(if sort == "default" {
                        "✓ Current order"
                    } else {
                        "Current order"
                    })
                    .on_click({
                        let view = view.clone();
                        move |_, _, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.set_pref("sort", serde_json::json!("default"), cx);
                            });
                        }
                    }),
                )
                .item(
                    PopupMenuItem::new(if sort == "alpha" {
                        "✓ Alphabetical"
                    } else {
                        "Alphabetical"
                    })
                    .on_click({
                        let view = view.clone();
                        move |_, _, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.set_pref("sort", serde_json::json!("alpha"), cx);
                            });
                        }
                    }),
                )
                .item(
                    PopupMenuItem::new(if sort == "date" {
                        "✓ By date"
                    } else {
                        "By date"
                    })
                    .on_click({
                        let view = view.clone();
                        move |_, _, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.set_pref("sort", serde_json::json!("date"), cx);
                            });
                        }
                    }),
                )
                .item(
                    PopupMenuItem::new(if reverse {
                        "✓ Reverse order"
                    } else {
                        "Reverse order"
                    })
                    .on_click({
                        let view = view.clone();
                        move |_, _, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.set_pref("sort_reverse", serde_json::json!(!reverse), cx);
                            });
                        }
                    }),
                )
            })
            .child(
                div().relative().flex_1().min_h_0().child(body).child(
                    div().absolute().inset_0().child(crate::scroll_pane::styled(
                        Scrollbar::vertical(&self.grid_scroll),
                    )),
                ),
            )
    }

    /// Details of the selected icon on top, its variants below.
    fn render_variants(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let panel = v_flex()
            .id("icons-variants")
            .track_focus(&self.variants_focus)
            .tab_index(3)
            .w(px(self.variants_w))
            .flex_shrink_0()
            .h_full()
            .min_h_0()
            .border_l_1()
            .border_color(p.border)
            .bg(p.sidebar_bg);
        let Some(family) = self.selected_family().cloned() else {
            return panel.child(
                div()
                    .p_2()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child("Select an icon to see variants"),
            );
        };
        let panel_h = px_f32(window.viewport_size().height) - CHROME_H;
        let auto_h = (panel_h * VARIANT_HEADER_SHARE).max(VARIANT_HEADER_MIN);
        let details = div()
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .overflow_hidden()
            .map(|el| match self.details_h {
                Some(height) => el.h(px(height)),
                None => el.max_h(px(auto_h)),
            })
            .child(
                div()
                    .id("icons-details-scroll")
                    .w_full()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .overflow_y_scroll()
                    .track_scroll(&self.details_scroll)
                    .child(self.render_family_meta(&family, cx)),
            )
            .child(crate::scroll_pane::bar(
                "icons-details-bar",
                &self.details_scroll,
            ));

        let thumb = (self.snap.icon_size as f32 * 0.75)
            .max(ICON_SIZE_MIN as f32)
            .min((self.variants_w - 48.).max(32.));
        let mut files: Vec<(String, String)> = family
            .variants
            .iter()
            .map(|variant| (variant.name.clone(), variant.path.clone()))
            .collect();
        if files.is_empty() && !family.featured_path.is_empty() {
            files.push((family.title.clone(), family.featured_path.clone()));
        }
        let mut previews = h_flex()
            .w_full()
            .flex_none()
            .flex_wrap()
            .items_start()
            .p_1();
        for (index, (name, path)) in files.into_iter().enumerate() {
            let tip = path.clone();
            let picture = self.icon_image(&path, thumb, cx);
            previews = previews.child(
                v_flex()
                    .id(("icons-variant", index))
                    .w(px(thumb + TILE_PADDING))
                    .h(px(thumb + VARIANT_LABEL_H))
                    .flex_none()
                    .items_center()
                    .rounded(px(TILE_RADIUS))
                    .cursor_pointer()
                    .hover(|el| el.bg(p.tile_hover))
                    .tooltip(crate::tooltip::hover(tip))
                    .child(picture)
                    .child(
                        div()
                            .w_full()
                            .px_1()
                            .text_xs()
                            .text_center()
                            .text_color(p.text)
                            .truncate()
                            .child(name),
                    )
                    .when(self.tab_zone == 3 && self.variant_ix == index, |el| {
                        el.bg(p.selection).border_1().border_color(p.accent)
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.tab_zone = 3;
                        this.variant_ix = index;
                        this.variants_focus.focus(window, cx);
                        let paths = this
                            .selected_family()
                            .map(family_preview_paths)
                            .unwrap_or_default();
                        this.open_lightbox(path.clone(), paths, window, cx);
                    })),
            );
        }
        panel
            .child(details)
            .child(crate::splitter::vhandle(
                "icons-right-h0",
                p.accent,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    let height = px_f32(this.details_scroll.bounds().size.height);
                    crate::splitter::begin(
                        &mut this.split_drag,
                        3,
                        0,
                        this.details_h.unwrap_or(height),
                        crate::splitter::down_y(event),
                    );
                    cx.notify();
                }),
            ))
            .child(crate::scroll_pane::vertical(
                "icons-variants-scroll",
                &self.variants_scroll,
                previews,
            ))
    }

    /// Title, id, date, categories, and tags. Shared values filter the grid.
    fn render_family_meta(&self, family: &IconFamily, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let dates: Vec<String> = Some(family.date.trim().to_string())
            .filter(|date| !date.is_empty())
            .into_iter()
            .collect();
        let mut body = v_flex()
            .w_full()
            .flex_none()
            .gap_2()
            .pl_2()
            .pr(px(14.))
            .pt_1()
            .child(
                v_flex()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(family.title.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child(family.id.clone()),
                    ),
            );
        for (label, kind, values) in [
            ("Date", "date", &dates),
            ("Categories", "category", &family.categories),
            ("Tags", "tag", &family.tags),
        ] {
            let mut row = h_flex().w_full().flex_wrap().gap_x_2().gap_y(px(2.));
            if values.is_empty() {
                row = row.child(div().text_sm().text_color(p.text).child("—"));
            }
            for (index, value) in values.iter().enumerate() {
                let count = self.snap.meta_count(kind, value);
                row = row.child(meta_value(kind, index, value, count, p, cx));
            }
            body = body.child(
                v_flex()
                    .w_full()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_secondary)
                            .child(label),
                    )
                    .child(row),
            );
        }
        body
    }

    fn open_lightbox(
        &mut self,
        path: String,
        mut paths: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if path.is_empty() {
            return;
        }
        if paths.iter().all(|item| item != &path) {
            paths.insert(0, path.clone());
        }
        self.lightbox_paths = paths;
        self.lightbox = Some(path);
        self.lightbox_zoom = 1.0;
        self.lightbox_pan_x = 0.;
        self.lightbox_pan_y = 0.;
        self.lightbox_drag = None;
        cx.notify();
        // Focus after the overlay is in the tree, so arrows and Escape reach it.
        cx.on_next_frame(window, |this, window, cx| {
            if this.lightbox.is_some() {
                this.lightbox_focus.focus(window, cx);
            }
        });
    }

    fn step_lightbox(&mut self, delta: i32, cx: &mut Context<Self>) {
        let Some(current) = self.lightbox.clone() else {
            return;
        };
        let len = self.lightbox_paths.len();
        if len < 2 {
            return;
        }
        let index = self
            .lightbox_paths
            .iter()
            .position(|item| item == &current)
            .unwrap_or(0) as i32;
        let next = (index + delta).rem_euclid(len as i32) as usize;
        self.lightbox = Some(self.lightbox_paths[next].clone());
        self.lightbox_zoom = 1.0;
        self.lightbox_pan_x = 0.;
        self.lightbox_pan_y = 0.;
        self.lightbox_drag = None;
        cx.notify();
    }

    fn close_lightbox(&mut self, cx: &mut Context<Self>) {
        self.lightbox = None;
        self.lightbox_drag = None;
        cx.notify();
    }

    fn lightbox_icon_button(
        &self,
        id: &'static str,
        icon: IconName,
        tooltip: &'static str,
        on_press: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(id)
            .size(px(44.))
            .rounded(px(9.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .bg(hexa(0x28_28_28, 0.49))
            .hover(|style| style.bg(hexa(0x28_28_28, 0.75)))
            .tooltip(crate::tooltip::hover(tooltip))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, window, cx| {
                this.lightbox_focus.focus(window, cx);
                on_press(this, cx);
            }))
            .child(
                Icon::new(icon)
                    .with_size(px(22.))
                    .text_color(hexa(0xFF_FF_FF, 1.0)),
            )
    }

    fn lightbox_preview(&self, path: &str, display: f32, cx: &mut Context<Self>) -> AnyElement {
        let white_variant = PathBuf::from(path)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .is_some_and(|stem| stem.to_ascii_lowercase().contains("_white"));
        let shown = if white_variant {
            display * 0.8
        } else {
            display
        };
        let tile = if let Some(raster) =
            self.thumbs
                .get_or_request(path, LIGHTBOX_RASTER, cx, |_, cx| cx.notify())
        {
            img(raster)
                .size(px(shown))
                .object_fit(ObjectFit::Contain)
                .into_any_element()
        } else {
            div().size(px(shown)).into_any_element()
        };
        if white_variant {
            div()
                .size(px(display))
                .rounded(px((display * 0.12).max(4.)))
                .bg(hexa(0xB4_B4_B4, 1.0))
                .flex()
                .items_center()
                .justify_center()
                .child(tile)
                .into_any_element()
        } else {
            tile
        }
    }

    /// Full-window viewer. Python chrome (backdrop, arrows, index, close) with scroll zoom and drag pan.
    fn render_lightbox(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(path) = self.lightbox.clone() else {
            return div().into_any_element();
        };
        let viewport = window.viewport_size();
        let vw = viewport.width.as_f32();
        let vh = viewport.height.as_f32();
        let base = (vw.min(vh) - 160.).max(160.);
        let side =
            (base * self.lightbox_zoom).clamp(base * LIGHTBOX_ZOOM_MIN, base * LIGHTBOX_ZOOM_MAX);
        let name = PathBuf::from(&path)
            .file_name()
            .and_then(|stem| stem.to_str())
            .unwrap_or(path.as_str())
            .to_string();
        let total = self.lightbox_paths.len();
        let caption = self
            .lightbox_paths
            .iter()
            .position(|item| item == &path)
            .map(|index| format!("{name}  ·  {} / {total}", index + 1))
            .unwrap_or(name);
        let show_nav = total > 1;
        let backdrop = if self.lightbox_light {
            hexa(0xFF_FF_FF, 1.0)
        } else {
            hexa(0x00_00_00, 1.0)
        };
        let backdrop_icon = if self.lightbox_light {
            IconName::Moon
        } else {
            IconName::Sun
        };
        let image_cursor = if self.lightbox_drag.is_some() {
            CursorStyle::ClosedHand
        } else if self.lightbox_zoom > 1.01 {
            CursorStyle::OpenHand
        } else {
            CursorStyle::Arrow
        };
        let prev = show_nav.then(|| {
            self.lightbox_icon_button(
                "icons-lightbox-prev",
                IconName::ChevronLeft,
                "Previous (Left arrow)",
                |this, cx| this.step_lightbox(-1, cx),
                cx,
            )
            .into_any_element()
        });
        let next = show_nav.then(|| {
            self.lightbox_icon_button(
                "icons-lightbox-next",
                IconName::ChevronRight,
                "Next (Right arrow)",
                |this, cx| this.step_lightbox(1, cx),
                cx,
            )
            .into_any_element()
        });

        div()
            .id("icons-lightbox")
            .absolute()
            .inset_0()
            .size_full()
            .overflow_hidden()
            .bg(backdrop)
            .occlude()
            .track_focus(&self.lightbox_focus)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_lightbox(cx)),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                let Some(drag) = this.lightbox_drag else {
                    return;
                };
                let dx = event.position.x.as_f32() - drag.start_x;
                let dy = event.position.y.as_f32() - drag.start_y;
                if dx.abs() + dy.abs() < 3. {
                    return;
                }
                this.lightbox_pan_x = drag.origin_x + dx;
                this.lightbox_pan_y = drag.origin_y + dy;
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.lightbox_drag.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                if !event.modifiers.control {
                    return;
                }
                let dy = f32::from(event.delta.pixel_delta(px(24.)).y);
                if dy > 0.0 {
                    this.lightbox_zoom = (this.lightbox_zoom * 1.15).min(LIGHTBOX_ZOOM_MAX);
                } else if dy < 0.0 {
                    this.lightbox_zoom = (this.lightbox_zoom / 1.15).max(LIGHTBOX_ZOOM_MIN);
                }
                cx.stop_propagation();
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "escape" => {
                        this.close_lightbox(cx);
                        cx.stop_propagation();
                    }
                    "left" => {
                        this.step_lightbox(-1, cx);
                        cx.stop_propagation();
                    }
                    "right" => {
                        this.step_lightbox(1, cx);
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            }))
            .child(
                div()
                    .id("icons-lightbox-image")
                    .absolute()
                    .left(px((vw - side) / 2. + self.lightbox_pan_x))
                    .top(px((vh - side) / 2. + self.lightbox_pan_y))
                    .size(px(side))
                    .cursor(image_cursor)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &MouseDownEvent, window, cx| {
                            cx.stop_propagation();
                            this.lightbox_focus.focus(window, cx);
                            if event.click_count >= 2 {
                                this.close_lightbox(cx);
                                return;
                            }
                            this.lightbox_drag = Some(LightboxDrag {
                                start_x: event.position.x.as_f32(),
                                start_y: event.position.y.as_f32(),
                                origin_x: this.lightbox_pan_x,
                                origin_y: this.lightbox_pan_y,
                            });
                        }),
                    )
                    .child(self.lightbox_preview(&path, side, cx)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(56.))
                    .left(px(20.))
                    .child(self.lightbox_icon_button(
                        "icons-lightbox-backdrop",
                        backdrop_icon,
                        if self.lightbox_light {
                            "Switch to black backdrop"
                        } else {
                            "Switch to white backdrop"
                        },
                        |this, cx| {
                            this.lightbox_light = !this.lightbox_light;
                            cx.notify();
                        },
                        cx,
                    )),
            )
            .child(
                div()
                    .absolute()
                    .top(px(56.))
                    .right(px(20.))
                    .child(self.lightbox_icon_button(
                        "icons-lightbox-close",
                        IconName::Close,
                        "Close",
                        |this, cx| this.close_lightbox(cx),
                        cx,
                    )),
            )
            .children(prev.map(|button| {
                div()
                    .absolute()
                    .left(px(20.))
                    .top(px((vh - 44.) / 2.))
                    .child(button)
            }))
            .children(next.map(|button| {
                div()
                    .absolute()
                    .right(px(20.))
                    .top(px((vh - 44.) / 2.))
                    .child(button)
            }))
            .child(
                div()
                    .absolute()
                    .bottom(px(20.))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .px(px(12.))
                            .py(px(6.))
                            .rounded(px(7.))
                            .bg(hexa(0x14_14_14, 0.71))
                            .text_sm()
                            .text_color(hexa(0xFF_FF_FF, 1.0))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(caption),
                    ),
            )
            .into_any_element()
    }
}

fn family_preview_paths(family: &IconFamily) -> Vec<String> {
    let mut paths = Vec::new();
    if !family.featured_path.is_empty() {
        paths.push(family.featured_path.clone());
    }
    for variant in &family.variants {
        if !variant.path.is_empty() && !paths.iter().any(|item| item == &variant.path) {
            paths.push(variant.path.clone());
        }
    }
    paths
}

impl Render for IconsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl IconsView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        let p = self.palette();
        // The slider keeps its own value: follow size changes made elsewhere.
        let size = self.snap.icon_size as f32;
        if self.size_slider.read(cx).value().end() != size {
            self.size_slider
                .update(cx, |slider, cx| slider.set_value(size, window, cx));
        }
        let tiles = self.visible_tiles();
        let showing = format!(
            "Showing {} / {}",
            count_text(&tiles),
            self.snap.families.len()
        );
        let selection_status = self
            .selected_family()
            .map(|family| format!("{}: {} variants", family.id, family.variants.len()));
        let has_status = !self.status.is_empty() || selection_status.is_some();
        let status = if !self.status.is_empty() {
            self.status.clone()
        } else if let Some(selection) = selection_status {
            selection
        } else {
            showing.clone()
        };

        div()
            .id("icons-root")
            .relative()
            .size_full()
            .bg(crate::caption_chrome::window_fill(self.dark, p.window_bg))
            .text_color(p.text)
            .child(
                v_flex()
                    .size_full()
                    .child(self.render_titlebar(window, cx))
                    .child(self.render_toolbar(window, cx))
                    .child(
                        h_flex()
                            .id("icons-body")
                            .flex_1()
                            .min_h_0()
                            .overflow_hidden()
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
                                    .id("icons-sidebar")
                                    .track_focus(&self.sidebar_focus)
                                    .tab_index(1)
                                    .w(px(self.sidebar_w))
                                    .flex_shrink_0()
                                    .h_full()
                                    .border_color(p.border)
                                    .bg(p.sidebar_bg)
                                    .child(
                                        div()
                                            .id("icons-filter-hint")
                                            .flex_shrink_0()
                                            .px_2()
                                            .py_1()
                                            .text_xs()
                                            .text_color(p.text_secondary)
                                            .tooltip(crate::tooltip::hover(
                                                "Choosing a folder clears the category filter, and choosing a category clears the folder filter. (All) means no filter from that source.",
                                            ))
                                            .child("Folder and category filters are exclusive."),
                                    )
                                    .child(
                                        div()
                                            .h(px(self.folders_h))
                                            .flex_shrink_0()
                                            .min_h_0()
                                            .overflow_hidden()
                                            .child(self.render_folder_tree(cx)),
                                    )
                                    .child(crate::splitter::vhandle(
                                        "icons-left-h0",
                                        p.accent,
                                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                            crate::splitter::begin(
                                                &mut this.split_drag,
                                                2,
                                                0,
                                                this.folders_h,
                                                crate::splitter::down_y(event),
                                            );
                                            cx.notify();
                                        }),
                                    ))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_h_0()
                                            .overflow_hidden()
                                            .child(self.render_categories(cx)),
                                    ),
                            )
                            .child(crate::splitter::handle(
                                "icons-h0",
                                p.accent,
                                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                    crate::splitter::begin(
                                        &mut this.split_drag,
                                        0,
                                        0,
                                        this.sidebar_w,
                                        crate::splitter::down_x(event),
                                    );
                                    cx.notify();
                                }),
                            ))
                            .child(self.render_grid(&tiles, window, cx))
                            .child(crate::splitter::handle(
                                "icons-h1",
                                p.accent,
                                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                    crate::splitter::begin(
                                        &mut this.split_drag,
                                        1,
                                        0,
                                        this.variants_w,
                                        crate::splitter::down_x(event),
                                    );
                                    cx.notify();
                                }),
                            ))
                            .child(self.render_variants(window, cx)),
                    )
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .h(px(30.))
                            .px_3()
                            .items_center()
                            .border_t_1()
                            .border_color(p.border)
                            .bg(p.titlebar_bg)
                            .justify_between()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child(div().min_w_0().truncate().child(status))
                            .when(has_status, |bar| {
                                bar.child(div().flex_shrink_0().child(showing))
                            }),
                    ),
            )
            .child(self.render_lightbox(window, cx))
    }
}

pub fn open_icons_window(
    prefs_dark: bool,
    icon_path: PathBuf,
    cx: &mut App,
) -> Task<anyhow::Result<AnyWindowHandle>> {
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(crate::window_placement::app_window_bounds(cx));
    options.window_background = WindowBackgroundAppearance::MicaBackdrop;
    options.window_min_size = Some(size(px(900.), px(600.)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        if icon_path.is_file() {
            let _ = hsk_win::apply_window_icons(Some(icon_path.as_path()));
        }
        let caption_icon = crate::caption_chrome::caption_icon_path(&icon_path);
        cx.new(|cx| IconsView::new(caption_icon, prefs_dark, window, cx))
    });
    cx.spawn(async move |_| {
        let (handle, _view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        Ok(handle)
    })
}

/// Date, category, or tag. A value shared with other icons is a link with their count.
fn meta_value(
    kind: &'static str,
    index: usize,
    value: &str,
    count: usize,
    p: Palette,
    cx: &mut Context<IconsView>,
) -> AnyElement {
    let shown = value.to_string();
    if count <= 1 {
        return div()
            .text_size(px(13.))
            .text_color(p.text)
            .child(shown)
            .into_any_element();
    }
    let pick = value.to_string();
    h_flex()
        .id(SharedString::from(format!("meta-{kind}-{index}")))
        .gap_1()
        .text_size(px(13.))
        .text_color(p.accent)
        .cursor_pointer()
        .hover(|el| el.underline())
        .tooltip(crate::tooltip::hover("Filter by this value"))
        .child(shown)
        .child(
            div()
                .text_color(p.text_secondary)
                .child(format!("({count})")),
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.apply_meta_filter(kind, &pick, cx);
        }))
        .into_any_element()
}

fn meta_kind_label(kind: &str) -> &str {
    match kind {
        "category" => "Category",
        "tag" => "Tag",
        "date" => "Date",
        other => other,
    }
}

/// Example picture and name of one View mode.
fn view_mode_row(label: String, raster: Option<Arc<RenderImage>>) -> impl IntoElement {
    h_flex()
        .min_w_0()
        .gap_2()
        .items_center()
        .child(
            div()
                .size(px(VIEW_ICON_PX))
                .flex_shrink_0()
                .when_some(raster, |el, raster| {
                    el.child(
                        img(raster)
                            .size(px(VIEW_ICON_PX))
                            .object_fit(ObjectFit::Contain),
                    )
                }),
        )
        .child(div().min_w_0().truncate().text_sm().child(label))
}

/// Column count and tile width that fill the row (Python `resolve_uniform_item_width`).
fn fit_tiles(available: f32, base: f32) -> (usize, f32) {
    let width = |columns: f32| (available - (columns - 1.) * TILE_GAP) / columns;
    let mut columns = ((available + TILE_GAP) / (base + TILE_GAP)).floor().max(1.);
    if width(columns + 1.) / base >= TILE_MIN_SCALE {
        columns += 1.;
    }
    (columns as usize, width(columns).floor().max(1.))
}

/// Shorten the middle of `text` to at most `max` characters.
fn elide_middle(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max || max < 5 {
        return text.to_string();
    }
    let head = max / 2;
    let tail = max - head - 1;
    let start: String = chars[..head].iter().collect();
    let end: String = chars[chars.len() - tail..].iter().collect();
    format!("{start}…{end}")
}

/// Grid counter: icons, or tiles and families when the View shows variants.
fn count_text(tiles: &[(GridTile, IconFamily)]) -> String {
    let total = tiles.len();
    let fallback = tiles.iter().filter(|(tile, _)| tile.is_fallback).count();
    let families = tiles
        .iter()
        .map(|(tile, _)| tile.family_id.as_str())
        .collect::<HashSet<_>>()
        .len();
    if fallback > 0 {
        format!(
            "{total} tiles ({} match, {fallback} fallback)",
            total - fallback
        )
    } else if total == families {
        format!("{total} icons")
    } else {
        format!("{total} tiles · {families} families")
    }
}

fn request_icon_keywords(
    path: &str,
    family_id: &str,
    category: &str,
    tags: &str,
) -> anyhow::Result<Vec<String>> {
    let root = crate::worker::find_project_root()?;
    let (width, height, rgba) = hsk_win::svg_file_to_rgba(Path::new(path), 768)
        .ok_or_else(|| anyhow::anyhow!("Could not rasterize {path}"))?;
    let image = image::RgbaImage::from_raw(width, height, rgba)
        .ok_or_else(|| anyhow::anyhow!("Could not build preview for {family_id}"))?;
    let mut png = Vec::new();
    image::DynamicImage::ImageRgba8(image)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)?;
    let prepared = crate::ai::prepare_image(&png, 768)?;
    let conn = crate::ai::connection(&root, false)?;
    let prompt = crate::ai::build_prompt(
        &root,
        "vector_icons_keywords",
        &[("CATEGORY", category), ("TAGS", tags)],
    )?;
    let reply = crate::ai::chat(&conn, &prompt, &[prepared], None, None)?;
    let parsed = crate::icons_catalog::parse_keywords_text(&reply);
    if parsed.is_empty() {
        anyhow::bail!("AI returned no keywords");
    }
    Ok(parsed)
}

fn clipboard_vector_sources(cx: &App) -> Vec<PathBuf> {
    let Some(item) = cx.read_from_clipboard() else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    let mut svg_text: Option<String> = None;
    for entry in item.entries() {
        match entry {
            ClipboardEntry::ExternalPaths(external) => {
                paths.extend(external.paths().iter().cloned());
            }
            ClipboardEntry::String(text) => {
                let trimmed = text.text.trim();
                let lowered = trimmed.to_ascii_lowercase();
                if lowered.starts_with("<svg") || lowered.starts_with("<?xml") {
                    svg_text = Some(trimmed.to_string());
                }
            }
            ClipboardEntry::Image(image) if image.format == ImageFormat::Svg => {
                if let Ok(text) = std::str::from_utf8(&image.bytes) {
                    let trimmed = text.trim();
                    if !trimmed.is_empty() {
                        svg_text = Some(trimmed.to_string());
                    }
                }
            }
            _ => {}
        }
    }
    if !paths.is_empty() {
        return paths;
    }
    let Some(text) = svg_text else {
        return Vec::new();
    };
    let dir = std::env::temp_dir().join(format!(
        "hsk-icons-paste-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    ));
    if std::fs::create_dir_all(&dir).is_err() {
        return Vec::new();
    }
    let target = dir.join("pasted-icon.svg");
    if std::fs::write(&target, text).is_err() {
        return Vec::new();
    }
    vec![target]
}

fn thumbs_cache_dir() -> PathBuf {
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        PathBuf::from(local)
            .join("HarrixSwissKnife")
            .join("vector_icons_thumbs")
    } else {
        PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default())
            .join(".cache")
            .join("HarrixSwissKnife")
            .join("vector_icons_thumbs")
    }
}

/// Filename under the card title — Python `family_display_filename`.
fn display_filename(family: &IconFamily, svg_path: &str) -> String {
    let path = Path::new(svg_path);
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_string();
    if !name.is_empty() && !name.to_ascii_lowercase().starts_with("featured-image.") {
        return name;
    }
    if let Some(variant) = family.variants.first() {
        let file = if variant.file.is_empty() {
            &variant.path
        } else {
            &variant.file
        };
        if let Some(base) = Path::new(file).file_name().and_then(|value| value.to_str()) {
            return base.to_string();
        }
    }
    format!("{}.svg", family.id)
}

fn thumbs_cache_stats() -> String {
    let dir = thumbs_cache_dir();
    let mut png_files = 0usize;
    let mut total_bytes = 0u64;
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("png") || !path.is_file() {
                continue;
            }
            png_files += 1;
            if let Ok(meta) = path.metadata() {
                total_bytes += meta.len();
            }
        }
    }
    let meta_entries = std::fs::read_to_string(dir.join("meta.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|value| value.as_object().map(serde_json::Map::len))
        .unwrap_or(0);
    format!(
        "Cache folder: {}\nPNG files: {png_files}\nTotal size: {total_bytes} bytes\nMeta entries: {meta_entries}\nThumb size: 160 px\nFormat version: 6",
        dir.display()
    )
}

fn resolve_icon_path(root: &Path, path: &str) -> PathBuf {
    let candidate = PathBuf::from(path);
    if candidate.is_absolute() {
        candidate
    } else {
        root.join(candidate)
    }
}

#[cfg(test)]
mod tests {
    use super::{elide_middle, fit_tiles, TILE_GAP};

    #[test]
    fn tiles_fill_the_row() {
        for available in [300., 777., 1384., 2500.] {
            let (cols, width) = fit_tiles(available, 200.);
            let used = cols as f32 * width + (cols as f32 - 1.) * TILE_GAP;
            assert!(used <= available && available - used < cols as f32 + 1.);
        }
        // 1384 fits six full tiles; a seventh still keeps 82% of the size.
        assert_eq!(fit_tiles(1384., 200.).0, 7);
    }

    #[test]
    fn long_names_keep_both_ends() {
        assert_eq!(elide_middle("short.svg", 20), "short.svg");
        let name = elide_middle("building__house-with-window-in-attic_01.svg", 21);
        assert_eq!(name.chars().count(), 21);
        assert!(name.starts_with("building__") && name.ends_with("_01.svg"));
    }
}
