//! GPUI Commands window: Python HSK structure + rustyfiles Win11 Mica chrome.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use crate::caption_chrome::{hexa, px_f32};
use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::Sizable as _;
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use image::{Frame, RgbaImage};
use smallvec::SmallVec;

struct IdentityPopup {
    menu: Entity<PopupMenu>,
    position: Point<Pixels>,
    _subscription: Subscription,
}

use crate::catalog::{Catalog, CatalogItem};
use crate::ipc::Prefs;

/// Start width of the list pane, and the limits while its splitter is dragged.
const SIDEBAR_W: f32 = 280.;
const SIDEBAR_MIN_W: f32 = 180.;
const CARDS_MIN_W: f32 = 400.;
/// Side padding of the cards pane (Python `SPACE_XL`).
const CARDS_PAD_X: f32 = 24.;
const CARD_BASE_W: f32 = 320.;
const CARD_H: f32 = 88.;
const CARD_GAP: f32 = 8.;
const CARD_MIN_SCALE: f32 = 0.82;
/// Python Fluent `CARD_ICON_SIZE` for command cards.
const CARD_ICON_PX: f32 = 40.;
const CARD_ICON_RASTER_PX: u32 = 80;
/// Compact list-row glyph (Python usage-stats / list ~18px).
const LIST_ICON_PX: f32 = 18.;
const LIST_ICON_RASTER_PX: u32 = 36;
const CAPTION_SEARCH_MIN_W: f32 = 160.;
pub const WINDOW_TITLE: &str = "Commands - Harrix Swiss Knife";

fn raise_commands_window(window: &mut Window) {
    crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
}

const CAUTION_BG_LIGHT: u32 = 0xFFF4_CE;
const CAUTION_BG_DARK: u32 = 0x4D3B_00;
const NAME_PREVIEW_MAX: usize = 40;
const TRACKER_LAUNCHERS: &[&str] = &["OnFinance", "OnFitness", "OnFood", "OnHabits"];
/// Keep a wide Recent cache; column count slices at render (Python `_recent_column_count`).
const RECENT_CACHE_LIMIT: usize = 32;
const ICON_COLOR_LIGHT: &str = "#111111";
const ICON_COLOR_DARK: &str = "#e8eaed";
const COMMANDS_SHORTCUTS: &[&str] = &[
    "Search\t↑ ↓\tMove among matching commands",
    "List\t↑ ↓\tMove among commands in the list",
    "Cards\t← → ↑ ↓\tMove among command cards",
    "Window\tTab / Shift+Tab\tMove between search, list, and cards",
    "Window\tEnter\tRun the selected command",
    "Search\tEnter\tRun the selected or first matching command",
    "Help\tF1\tShow this keyboard shortcuts help",
];

#[derive(Clone, Copy)]
struct Palette {
    window_bg: Hsla,
    titlebar_bg: Hsla,
    sidebar_bg: Hsla,
    tile_bg: Hsla,
    tile_hover: Hsla,
    tile_pressed: Hsla,
    border: Hsla,
    text: Hsla,
    text_secondary: Hsla,
    /// Card overline (section · Added …) — Fluent accent caption.
    accent_text: Hsla,
    hover: Hsla,
    selection: Hsla,
    caution_bg: Hsla,
}

impl Palette {
    fn light() -> Self {
        Self {
            window_bg: crate::caption_chrome::light_window_bg(),
            titlebar_bg: hexa(0xEB_EB_EB, 0.0),
            sidebar_bg: hexa(0xFF_FF_FF, 0.0),
            tile_bg: hexa(0xFF_FF_FF, 0.70),
            tile_hover: hexa(0xF9_F9_F9, 0.50),
            tile_pressed: hexa(0xF0_F0_F0, 0.70),
            border: hexa(0x00_00_00, 0.07),
            text: hexa(0x00_00_00, 0.90),
            text_secondary: hexa(0x00_00_00, 0.62),
            accent_text: hexa(0x3A_78_BC, 1.0),
            hover: hexa(0xF3_F7_FB, 1.0),
            selection: hexa(0xEA_F1_F8, 1.0),
            caution_bg: hexa(CAUTION_BG_LIGHT, 0.85),
        }
    }

    fn dark() -> Self {
        Self {
            window_bg: hexa(0x20_20_20, 0.40),
            titlebar_bg: hexa(0x1C_1C_1C, 0.0),
            sidebar_bg: hexa(0x00_00_00, 0.0),
            tile_bg: hexa(0xFF_FF_FF, 0.0512),
            tile_hover: hexa(0xFF_FF_FF, 0.0837),
            tile_pressed: hexa(0xFF_FF_FF, 0.12),
            border: hexa(0xFF_FF_FF, 0.08),
            text: hexa(0xFF_FF_FF, 0.94),
            text_secondary: hexa(0xFF_FF_FF, 0.70),
            accent_text: hexa(0x8F_BB_E0, 1.0),
            hover: hexa(0xFF_FF_FF, 0.08),
            selection: hexa(0x3A_78_BC, 0.35),
            caution_bg: hexa(CAUTION_BG_DARK, 0.90),
        }
    }

    fn from_dark(dark: bool) -> Self {
        if dark {
            Self::dark()
        } else {
            Self::light()
        }
    }
}

/// Python `FluentLayerPanel` fill: `#80ffffff` in light, `#4c3a3a3a` in dark.
fn content_layer(dark: bool) -> Hsla {
    if dark {
        hexa(0x3A_3A_3A, 76.0 / 255.0)
    } else {
        hexa(0xFF_FF_FF, 128.0 / 255.0)
    }
}

/// Python layer stroke: `#0f000000` in light, `#19000000` in dark.
fn content_layer_stroke(dark: bool) -> Hsla {
    if dark {
        hexa(0x00_00_00, 25.0 / 255.0)
    } else {
        hexa(0x00_00_00, 15.0 / 255.0)
    }
}

fn resolve_card_width(available: f32) -> f32 {
    if available <= 0. || CARD_BASE_W <= 0. {
        return CARD_BASE_W;
    }
    let spacing = CARD_GAP;
    let base = CARD_BASE_W;
    let mut columns = ((available + spacing) / (base + spacing)).floor().max(1.);
    let extra = columns + 1.;
    let width_for_extra = (available - (extra - 1.) * spacing) / extra;
    if width_for_extra / base >= CARD_MIN_SCALE {
        columns = extra;
    }
    ((available - (columns - 1.) * spacing) / columns).max(1.)
}

fn copy_text(cx: &mut App, text: impl Into<String>) {
    crate::toast::copy_text(cx, text);
}

/// Keep kit widgets (Input/Button/Checkbox) on the same light/dark mode as our Palette.
fn apply_commands_theme(dark: bool, cx: &mut App) {
    Theme::change(
        if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        None,
        cx,
    );
    // Root paints theme background under the window; keep it clear for Mica.
    Theme::update(cx, |t| t.background = transparent_black());
    crate::field_chrome::apply_to_theme(cx);
    crate::fonts::apply_ui_font(cx);
}

fn sync_app_prefs(prefs: Prefs, cx: &mut App) {
    if let Some(globals) = cx.try_global::<crate::AppGlobals>() {
        *globals.prefs.lock() = prefs;
    }
}

pub struct CommandsView {
    catalog: Catalog,
    search: Entity<InputState>,
    query: String,
    sidebar_w: f32,
    split_drag: Option<crate::splitter::Drag>,
    /// Last clicked/run command id (Fluent list selection chrome).
    selected_id: Option<String>,
    /// Card id while left mouse button is held (pressed fill).
    pressed_card_id: Option<String>,
    list_focus: FocusHandle,
    cards_focus: FocusHandle,
    /// Tab zone: 0 search, 1 list, 2 cards.
    tab_zone: usize,
    /// True after arrows moved the selection, so empty-search Enter can run it.
    nav_armed: bool,
    _f1_help: Subscription,
    _keys: Subscription,
    dark: bool,
    newest_first: bool,
    show_on_startup: bool,
    recent_ids: Vec<String>,
    /// App icon for the caption row (`app.ico` / `logo.svg`).
    caption_icon: PathBuf,
    /// Rasterized Lucide SVGs keyed by `CatalogItem.icon_svg` path (card size).
    card_icons: HashMap<String, Arc<RenderImage>>,
    /// Compact list-row rasters for the same SVG paths.
    list_icons: HashMap<String, Arc<RenderImage>>,
    /// Color emoji rasters keyed by the action emoji (card size).
    card_emojis: HashMap<String, Arc<RenderImage>>,
    /// Compact list-row color emoji rasters.
    list_emojis: HashMap<String, Arc<RenderImage>>,
    cards_scroll: ScrollHandle,
    sidebar_scroll: ScrollHandle,
    /// Middle-click identity menu, or right-click CLI / usage menu.
    identity_popup: Option<IdentityPopup>,
    _search_sub: Subscription,
}

impl CommandsView {
    pub fn new(
        catalog: Catalog,
        prefs: Prefs,
        recent_ids: Vec<String>,
        caption_icon: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        // Catalog rasterization below runs after the HWND is already visible.
        // Take the foreground now so a tray click can type immediately.
        crate::window_placement::place_opened_app_window(WINDOW_TITLE);
        raise_commands_window(window);
        window.on_window_should_close(cx, |_window, _cx| {
            // Win11 caption Close → hide this HWND only, keep tray + view state.
            hsk_win::hide_gpui_window(WINDOW_TITLE);
            false
        });

        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search commands…"));
        let search_sub = cx.subscribe(&search, |this, input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change | InputEvent::PressEnter { .. }) {
                this.query = input.read(cx).value().to_string();
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.run_enter_from_search(cx);
                } else {
                    this.sync_search_selection();
                    cx.notify();
                }
            }
        });
        search.update(cx, |s, cx| s.focus(window, cx));
        window.defer(cx, |window, _| {
            hsk_win::install_caption_system_menu(WINDOW_TITLE);
            crate::window_placement::place_opened_app_window(WINDOW_TITLE);
            raise_commands_window(window);
        });
        let dark = prefs.dark();
        apply_commands_theme(dark, cx);
        let card_icons = raster_catalog_icons(&catalog.items, CARD_ICON_RASTER_PX, dark);
        let list_icons = raster_catalog_icons(&catalog.items, LIST_ICON_RASTER_PX, dark);
        let card_emojis = raster_catalog_emojis(&catalog.items, CARD_ICON_RASTER_PX, true);
        let list_emojis = raster_catalog_emojis(&catalog.items, LIST_ICON_RASTER_PX, false);
        raise_commands_window(window);
        let list_focus = cx.focus_handle();
        let cards_focus = cx.focus_handle();
        let _f1_help = crate::app_menu::bind_f1_shortcuts(
            cx,
            window,
            "Commands",
            COMMANDS_SHORTCUTS.join("\n"),
            |this: &Self| this.dark,
        );
        Self {
            catalog,
            search,
            query: String::new(),
            sidebar_w: SIDEBAR_W,
            split_drag: None,
            selected_id: None,
            pressed_card_id: None,
            list_focus,
            cards_focus,
            tab_zone: 0,
            nav_armed: false,
            _f1_help,
            dark,
            newest_first: prefs.newest_first(),
            show_on_startup: prefs.show_on_startup,
            recent_ids,
            caption_icon,
            card_icons,
            list_icons,
            card_emojis,
            list_emojis,
            cards_scroll: ScrollHandle::new(),
            sidebar_scroll: ScrollHandle::new(),
            identity_popup: None,
            _search_sub: search_sub,
            _keys: {
                let handle = window.window_handle();
                cx.observe_keystrokes(move |this, event, window, cx| {
                    if window.window_handle() != handle {
                        return;
                    }
                    this.handle_window_keystroke(&event.keystroke, window, cx);
                })
            },
        }
    }

    fn open_identity_menu(
        &mut self,
        item: &CatalogItem,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let menu_item = item.clone();
        let menu = PopupMenu::build(window, cx, move |menu, window, menu_cx| {
            crate::app_menu::set_menu_dark(Theme::global(menu_cx).is_dark());
            Self::build_identity_menu(menu, &menu_item, window, menu_cx)
        });
        self.show_item_popup(menu, position, window, cx);
    }

    fn open_shortcut_menu(
        &mut self,
        item: &CatalogItem,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let stats_id = item.id.clone();
        let menu_item = item.clone();
        let menu = PopupMenu::build(window, cx, move |menu, window, menu_cx| {
            crate::app_menu::set_menu_dark(Theme::global(menu_cx).is_dark());
            Self::build_shortcut_menu(menu, &menu_item, window, menu_cx, stats_id)
        });
        self.show_item_popup(menu, position, window, cx);
    }

    fn show_item_popup(
        &mut self,
        menu: Entity<PopupMenu>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if menu.read(cx).is_empty() {
            return;
        }
        let subscription = cx.subscribe(&menu, |this, _, _: &DismissEvent, cx| {
            this.identity_popup = None;
            cx.notify();
        });
        menu.focus_handle(cx).focus(window, cx);
        self.identity_popup = Some(IdentityPopup {
            menu,
            position,
            _subscription: subscription,
        });
        cx.notify();
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn show_recent_strip(&self) -> bool {
        !self.newest_first && self.query.trim().is_empty() && !self.recent_ids.is_empty()
    }

    fn recent_items(&self, limit: usize) -> Vec<&CatalogItem> {
        self.recent_ids
            .iter()
            .filter_map(|id| self.catalog.by_id(id))
            .take(limit.max(1))
            .collect()
    }

    /// Reload Recent from the usage file after a command has been counted.
    pub fn refresh_recent(&mut self, cx: &mut Context<Self>) {
        if let Some(globals) = cx.try_global::<crate::AppGlobals>() {
            self.recent_ids =
                crate::native_prefs::recent_ids(&globals.project_root(), RECENT_CACHE_LIMIT);
        }
        cx.notify();
    }

    /// List pane width that leaves room for one column of cards.
    fn sidebar_width(&self, window: &Window) -> f32 {
        let viewport = px_f32(window.viewport_size().width);
        crate::splitter::clamp_size(self.sidebar_w, SIDEBAR_MIN_W, viewport - CARDS_MIN_W)
    }

    /// Card width and column count that fill the cards pane.
    fn card_metrics(&self, window: &Window) -> (f32, usize) {
        let pane_w = px_f32(window.viewport_size().width)
            - self.sidebar_width(window)
            - crate::splitter::HANDLE_PX
            - 2. * CARDS_PAD_X
            - 1.;
        let card_w = resolve_card_width(pane_w);
        let cols = ((pane_w + CARD_GAP) / (card_w + CARD_GAP) + 0.01).floor();
        (card_w, (cols as usize).max(1))
    }

    fn drag_split(&mut self, event: &MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        let Some(drag) = self.split_drag else {
            return;
        };
        match crate::splitter::move_x(event) {
            Some(x) => {
                self.sidebar_w = drag.start_size + (x - drag.start);
                self.sidebar_w = self.sidebar_width(window);
            }
            None => self.split_drag = None,
        }
        cx.notify();
    }

    fn visible_items(&self) -> Vec<&CatalogItem> {
        let mut items: Vec<&CatalogItem> = self.catalog.filtered(&self.query);
        if self.newest_first {
            items.sort_by(|a, b| {
                // Python: commands without a usable date come first, equal dates by class name.
                let stamp = |item: &CatalogItem| {
                    crate::native_prefs::stamp_seconds(&item.added_at).unwrap_or(i64::MAX)
                };
                stamp(b).cmp(&stamp(a)).then_with(|| a.id.cmp(&b.id))
            });
        }
        items
    }

    fn list_groups(&self) -> Vec<String> {
        if self.newest_first {
            return Vec::new();
        }
        let present: Vec<String> = {
            let mut g = Vec::new();
            for item in self.catalog.filtered(&self.query) {
                let name = item.display_group().to_string();
                if !g.iter().any(|x| x == &name) {
                    g.push(name);
                }
            }
            g
        };
        let mut ordered = self.catalog.groups_for_ui();
        ordered.retain(|g| present.iter().any(|p| p == g));
        for p in present {
            if !ordered.iter().any(|g| g == &p) {
                ordered.push(p);
            }
        }
        ordered
    }

    fn scroll_to_section(&mut self, title: &str, window: &Window, cx: &mut Context<Self>) {
        let searching = !self.query.trim().is_empty();
        if self.newest_first || searching {
            // Flat grid: scroll to the row that holds the section's first card.
            let (_, cols) = self.card_metrics(window);
            let items = self.visible_items();
            if let Some(pos) = items.iter().position(|item| item.display_group() == title) {
                self.cards_scroll.scroll_to_top_of_item(pos / cols);
            }
            cx.notify();
            return;
        }
        let mut ix = usize::from(self.show_recent_strip());
        for group in self.list_groups() {
            if group == title {
                self.cards_scroll.scroll_to_top_of_item(ix);
                cx.notify();
                return;
            }
            ix += 1;
        }
        cx.notify();
    }

    fn run_action(&mut self, id: &str, cx: &mut Context<Self>) {
        self.selected_id = Some(id.to_string());
        let id = id.to_string();
        cx.spawn(async move |this, cx| {
            let _ = cx.update(|cx| crate::run_action_id(cx, &id));
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }

    /// Python `showEvent`: refresh Recent and refocus the caption search.
    pub fn on_reshow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut theme_changed = false;
        if let Some(globals) = cx.try_global::<crate::AppGlobals>() {
            self.recent_ids =
                crate::native_prefs::recent_ids(&globals.project_root(), RECENT_CACHE_LIMIT);
            let prefs = globals.prefs.lock().clone();
            self.newest_first = prefs.newest_first();
            self.show_on_startup = prefs.show_on_startup;
            let dark = prefs.dark();
            theme_changed = dark != self.dark;
            self.dark = dark;
        }
        if theme_changed {
            self.refresh_theme_chrome(cx);
        }
        self.tab_zone = 0;
        self.nav_armed = false;
        self.search.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
        cx.notify();
    }

    fn sync_search_selection(&mut self) {
        let ids: Vec<String> = self
            .visible_items()
            .into_iter()
            .map(|item| item.id.clone())
            .collect();
        if ids.is_empty() {
            self.selected_id = None;
            self.nav_armed = false;
            return;
        }
        if self.query.trim().is_empty() {
            self.nav_armed = false;
        }
        if self
            .selected_id
            .as_ref()
            .is_some_and(|id| ids.iter().any(|item| item == id))
        {
            return;
        }
        if !self.query.trim().is_empty() {
            self.selected_id = Some(ids[0].clone());
        }
    }

    fn run_enter_from_search(&mut self, cx: &mut Context<Self>) {
        if self.query.trim().is_empty() {
            // Enter in the empty field must not start the first command of the catalog.
            if self.nav_armed {
                if let Some(id) = self.selected_visible_id() {
                    self.run_action(&id, cx);
                }
            }
            return;
        }
        if let Some(id) = self.selected_visible_id() {
            self.run_action(&id, cx);
            return;
        }
        if let Some(first) = self.visible_items().into_iter().next() {
            let id = first.id.clone();
            self.run_action(&id, cx);
        }
    }

    fn selected_visible_id(&self) -> Option<String> {
        let id = self.selected_id.as_deref()?;
        self.visible_items()
            .into_iter()
            .any(|item| item.id == id)
            .then(|| id.to_string())
            .or_else(|| {
                self.card_ids()
                    .into_iter()
                    .any(|item| item == id)
                    .then(|| id.to_string())
            })
    }

    fn list_ids(&self) -> Vec<String> {
        self.visible_items()
            .into_iter()
            .map(|item| item.id.clone())
            .collect()
    }

    fn card_ids(&self) -> Vec<String> {
        self.card_rows_flat()
    }

    fn card_rows(&self, window: &Window) -> Vec<Vec<String>> {
        let (_, cols) = self.card_metrics(window);
        let cols = cols.max(1);
        let mut rows = Vec::new();
        let mut push = |ids: Vec<String>| {
            for chunk in ids.chunks(cols) {
                rows.push(chunk.to_vec());
            }
        };
        let searching = !self.query.trim().is_empty();
        if self.newest_first || searching {
            push(self.list_ids());
            return rows;
        }
        if self.show_recent_strip() {
            let recent: Vec<String> = self
                .recent_items(cols)
                .into_iter()
                .map(|item| item.id.clone())
                .collect();
            if !recent.is_empty() {
                push(recent);
            }
        }
        for group in self.list_groups() {
            let items: Vec<String> = self
                .visible_items()
                .into_iter()
                .filter(|item| item.display_group() == group)
                .map(|item| item.id.clone())
                .collect();
            if !items.is_empty() {
                push(items);
            }
        }
        rows
    }

    fn card_rows_flat(&self) -> Vec<String> {
        let searching = !self.query.trim().is_empty();
        if self.newest_first || searching {
            return self.list_ids();
        }
        let mut ids = Vec::new();
        if self.show_recent_strip() {
            ids.extend(
                self.recent_items(RECENT_CACHE_LIMIT)
                    .into_iter()
                    .map(|item| item.id.clone()),
            );
        }
        for item in self.visible_items() {
            if !ids.iter().any(|id| id == &item.id) {
                ids.push(item.id.clone());
            }
        }
        ids
    }

    fn select_command(&mut self, id: String, window: &Window, cx: &mut Context<Self>) {
        self.selected_id = Some(id);
        self.nav_armed = true;
        self.reveal_selected(window);
        cx.notify();
    }

    fn reveal_selected(&self, window: &Window) {
        let Some(id) = self.selected_id.as_deref() else {
            return;
        };
        if let Some(index) = self.list_ids().iter().position(|item| item == id) {
            crate::keyboard_nav::reveal_row(&self.sidebar_scroll, index, 32.);
        }
        let rows = self.card_rows(window);
        if let Some(row) = rows
            .iter()
            .position(|items| items.iter().any(|item| item == id))
        {
            crate::keyboard_nav::reveal_row(&self.cards_scroll, row, CARD_H + CARD_GAP);
        }
    }

    fn move_list(&mut self, delta: i32, window: &Window, cx: &mut Context<Self>) {
        let ids = self.list_ids();
        let current = self
            .selected_id
            .as_ref()
            .and_then(|id| ids.iter().position(|item| item == id));
        let Some(next) = crate::keyboard_nav::list_step(current, delta, ids.len()) else {
            return;
        };
        self.select_command(ids[next].clone(), window, cx);
    }

    fn move_cards(&mut self, dx: i32, dy: i32, window: &Window, cx: &mut Context<Self>) {
        let rows = self.card_rows(window);
        let Some(id) = crate::keyboard_nav::ragged_step(&rows, self.selected_id.as_deref(), dx, dy)
        else {
            return;
        };
        self.select_command(id, window, cx);
    }

    fn run_selected_command(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.selected_visible_id() {
            self.run_action(&id, cx);
        }
    }

    fn cycle_tab(&mut self, reverse: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.tab_zone = crate::keyboard_nav::next_zone(self.tab_zone, 3, reverse);
        match self.tab_zone {
            1 => {
                if self.selected_id.is_none() {
                    if let Some(id) = self.list_ids().into_iter().next() {
                        self.selected_id = Some(id);
                    }
                }
                self.list_focus.focus(window, cx);
            }
            2 => {
                if self.selected_id.is_none() {
                    if let Some(id) = self.card_ids().into_iter().next() {
                        self.selected_id = Some(id);
                    }
                }
                self.cards_focus.focus(window, cx);
            }
            _ => self.search.update(cx, |input, cx| input.focus(window, cx)),
        }
        cx.notify();
    }

    fn handle_window_keystroke(
        &mut self,
        keystroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.identity_popup.is_some() {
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
        if search_focused && matches!(key, "left" | "right" | "home" | "end") {
            return;
        }
        if mods.modified() {
            return;
        }
        match key {
            "up" => {
                if self.tab_zone == 1 {
                    self.move_list(-1, window, cx);
                } else {
                    self.move_cards(0, -1, window, cx);
                }
                cx.stop_propagation();
            }
            "down" => {
                if self.tab_zone == 1 {
                    self.move_list(1, window, cx);
                } else {
                    self.move_cards(0, 1, window, cx);
                }
                cx.stop_propagation();
            }
            "left" if !search_focused => {
                self.move_cards(-1, 0, window, cx);
                cx.stop_propagation();
            }
            "right" if !search_focused => {
                self.move_cards(1, 0, window, cx);
                cx.stop_propagation();
            }
            "enter" | "space" if !search_focused => {
                self.run_selected_command(cx);
                cx.stop_propagation();
            }
            _ => {}
        }
    }

    fn refresh_theme_chrome(&mut self, cx: &mut Context<Self>) {
        self.card_icons = raster_catalog_icons(&self.catalog.items, CARD_ICON_RASTER_PX, self.dark);
        self.list_icons = raster_catalog_icons(&self.catalog.items, LIST_ICON_RASTER_PX, self.dark);
        self.card_emojis = raster_catalog_emojis(&self.catalog.items, CARD_ICON_RASTER_PX, true);
        self.list_emojis = raster_catalog_emojis(&self.catalog.items, LIST_ICON_RASTER_PX, false);
        apply_commands_theme(self.dark, cx);
    }

    fn persist_sort(&mut self, newest: bool, cx: &mut Context<Self>) {
        let mode = if newest { "newest" } else { "menu" };
        if let Some(globals) = cx.try_global::<crate::AppGlobals>() {
            let prefs = crate::native_prefs::set_sort_mode(&globals.project_root(), mode);
            self.newest_first = prefs.newest_first();
            sync_app_prefs(prefs, cx);
        }
        cx.notify();
    }

    fn persist_startup(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if let Some(globals) = cx.try_global::<crate::AppGlobals>() {
            let prefs = crate::native_prefs::set_show_on_startup(&globals.project_root(), enabled);
            self.show_on_startup = prefs.show_on_startup;
            sync_app_prefs(prefs, cx);
        }
        cx.notify();
    }

    fn render_titlebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let content_w = (px_f32(window.viewport_size().width)
            - crate::caption_chrome::TITLEBAR_CONTROLS_W)
            .max(200.);
        let newest = self.newest_first;
        let dark = self.dark;
        let icon = self.caption_icon.clone();
        // Python caption: icon · title · search(flex) · Newest · theme | min max close
        crate::caption_chrome::caption_title_bar()
            .h(px(crate::caption_chrome::CAPTION_ROW_PX))
            .bg(p.titlebar_bg)
            .border_color(gpui_kit::transparent_black())
            .child(
                h_flex()
                    .id("caption-row")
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
                    .child(crate::caption_chrome::caption_title(WINDOW_TITLE, p.text))
                    .child(
                        div()
                            .id("caption-search")
                            .flex_1()
                            .min_w(px(CAPTION_SEARCH_MIN_W))
                            .h(px(crate::caption_chrome::CAPTION_COMPACT_PX))
                            .min_h(px(crate::caption_chrome::CAPTION_COMPACT_PX))
                            .max_h(px(crate::caption_chrome::CAPTION_COMPACT_PX))
                            .overflow_hidden()
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                                cx.stop_propagation();
                                window.prevent_default();
                            })
                            .child(crate::field_chrome::wrap_fill_tip(
                                &self.search,
                                window,
                                cx,
                                Input::new(&self.search)
                                    .small()
                                    .prefix(crate::field_chrome::search_prefix(cx)),
                                None,
                                "Clear",
                            )),
                    )
                    .child(
                        div()
                            .id("caption-newest")
                            .flex_shrink_0()
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(
                                Checkbox::new("newest-first")
                                    .label("Newest first")
                                    .checked(newest)
                                    .text_color(p.text)
                                    .tooltip(
                                        "Sort commands by date added instead of menu structure",
                                    )
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                                        this.persist_sort(*checked, cx);
                                    })),
                            ),
                    )
                    .child(crate::caption_chrome::caption_theme_toggle(
                        "caption-theme",
                        "theme-toggle",
                        dark,
                        p.text,
                        cx.listener(|this, _, _, cx| {
                            crate::caption_chrome::toggle_cached_theme(&mut this.dark, cx);
                            this.refresh_theme_chrome(cx);
                            cx.notify();
                        }),
                    )),
            )
    }

    fn sidebar_list_width(&self, window: &Window) -> f32 {
        let font_size = window.rem_size() * 0.875;
        let run_font = font(crate::fonts::UI_FONT_FAMILY);
        let mut max_text = 0.0_f32;
        let mut consider = |text: &str, chrome: f32| {
            let run = TextRun {
                len: text.len(),
                font: run_font.clone(),
                color: black(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let line = window.text_system().shape_line(
                SharedString::from(text.to_string()),
                font_size,
                &[run],
                None,
            );
            max_text = max_text.max(chrome + f32::from(line.width));
        };
        // List padding, row indent, icon, gap, and a gutter for the vertical scrollbar.
        let row_chrome = 8. + 8. + 20. + 8. + 18. + 8. + 14.;
        for item in self.visible_items() {
            consider(&item.title, row_chrome);
        }
        for group in self.list_groups() {
            consider(
                &format!("{group} ({})", self.group_count(&group)),
                8. + 8. + 16.,
            );
        }
        max_text.max(SIDEBAR_W)
    }

    fn group_count(&self, group: &str) -> usize {
        self.catalog
            .filtered(&self.query)
            .into_iter()
            .filter(|item| item.display_group() == group)
            .count()
    }

    fn render_sidebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let groups = self.list_groups();
        let total = self.catalog.items.len();
        let visible = self.catalog.filtered(&self.query).len();
        let show_on_startup = self.show_on_startup;
        let count_label = if self.query.trim().is_empty() {
            format!("{total} commands")
        } else {
            format!("{visible} of {total} commands")
        };

        // Explicit width follows the longest visible command so the pane can scroll sideways.
        let list_w = self.sidebar_list_width(window);
        let mut list = v_flex()
            .id("sidebar-list")
            .w(px(list_w))
            .flex_none()
            .gap_0p5()
            .p_2();

        // Python Fluent list: real menu sections only (no All / Recent rows; Recent is cards-only).
        // Newest sort still inserts section headers as the group changes.
        if self.newest_first {
            let mut last_group: Option<String> = None;
            for (ix, item) in self.visible_items().into_iter().enumerate() {
                let group = item.display_group().to_string();
                if last_group.as_deref() != Some(group.as_str()) {
                    let count = self.group_count(&group);
                    list = list.child(self.section_header_row(ix, group.clone(), count, &p, cx));
                    last_group = Some(group);
                }
                list = list.child(self.command_list_row(item, &p, cx));
            }
        } else {
            for (ix, group) in groups.into_iter().enumerate() {
                let items: Vec<CatalogItem> = self
                    .catalog
                    .filtered(&self.query)
                    .into_iter()
                    .filter(|i| i.display_group() == group)
                    .cloned()
                    .collect();
                let count = items.len();
                list = list.child(self.section_header_row(ix, group.clone(), count, &p, cx));
                for item in items {
                    list = list.child(self.command_list_row(&item, &p, cx));
                }
            }
        }

        v_flex()
            .id("sidebar")
            .track_focus(&self.list_focus)
            .tab_index(1)
            .w(px(self.sidebar_width(window)))
            .flex_shrink_0()
            .h_full()
            .bg(p.sidebar_bg)
            .child(
                div()
                    .px_3()
                    .py_2()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text_secondary)
                    .child(count_label),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(
                        div()
                            .id("sidebar-scroll")
                            .size_full()
                            .flex()
                            .flex_row()
                            .items_start()
                            .overflow_scroll()
                            .track_scroll(&self.sidebar_scroll)
                            .child(list),
                    )
                    .child(div().absolute().inset_0().child(crate::scroll_pane::styled(
                        Scrollbar::new(&self.sidebar_scroll),
                    ))),
            )
            .child(
                div().px_3().py_2().child(
                    Checkbox::new("show-on-startup")
                        .label("Show at program startup")
                        .checked(show_on_startup)
                        .tooltip("Open this window when Harrix Swiss Knife starts")
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                            this.persist_startup(*checked, cx);
                        })),
                ),
            )
    }

    fn section_header_row(
        &self,
        ix: usize,
        label: String,
        count: usize,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let hover = p.hover;
        let text = p.text;
        let target = label.clone();
        h_flex()
            // Newest order repeats a section, so the title alone is not a unique id.
            .id(SharedString::from(format!("sec-{ix}-{label}")))
            .flex_shrink_0()
            .min_w_full()
            .px_2()
            .py_1p5()
            .gap_2()
            .items_center()
            .rounded_md()
            .cursor_pointer()
            .hover(|el| el.bg(hover))
            .tooltip(crate::tooltip::hover(format!("Scroll to {label}")))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.scroll_to_section(&target, window, cx);
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(text)
                    .child(format!("{label} ({count})")),
            )
    }

    fn action_icon(&self, item: &CatalogItem, card: bool) -> AnyElement {
        let (svg_cache, emoji_cache, size) = if card {
            (&self.card_icons, &self.card_emojis, CARD_ICON_PX)
        } else {
            (&self.list_icons, &self.list_emojis, LIST_ICON_PX)
        };
        if let Some(raster) = svg_cache.get(&item.icon_svg) {
            return img(raster.clone())
                .size(px(size))
                .object_fit(ObjectFit::Contain)
                .into_any_element();
        }
        let fallback = catalog_emoji(item, card);
        if let Some(raster) = emoji_cache.get(fallback) {
            return img(raster.clone())
                .size(px(size))
                .object_fit(ObjectFit::Contain)
                .into_any_element();
        }
        div()
            .size(px(size))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(if card { 28. } else { 14. }))
            .child(fallback.to_string())
            .into_any_element()
    }

    fn command_list_row(
        &self,
        item: &CatalogItem,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let id = item.id.clone();
        let hover = p.hover;
        let selection = p.selection;
        let accent = p.accent_text;
        let text = p.text;
        let selected = self.selected_id.as_deref() == Some(item.id.as_str());
        let caution = item.missing_added_at;
        let caution_bg = p.caution_bg;
        let menu_item = item.clone();
        let list_tip = command_item_tooltip(item);

        h_flex()
            .id(SharedString::from(format!("list-{}", item.id)))
            .flex_shrink_0()
            .min_w_full()
            .pl_5()
            .pr_2()
            .py_1()
            .gap_2()
            .items_center()
            .rounded_md()
            .cursor_pointer()
            .relative()
            .when(caution && !selected, |el| el.bg(caution_bg))
            .when(selected, |el| el.bg(selection))
            .when(!selected, |el| el.hover(|el| el.bg(hover)))
            .when(!list_tip.is_empty(), |el| {
                el.tooltip(crate::tooltip::hover(list_tip.clone()))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.tab_zone = 1;
                this.list_focus.focus(window, cx);
                this.run_action(&id, cx);
            }))
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener({
                    let menu_item = menu_item.clone();
                    move |this, event: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        this.open_identity_menu(&menu_item, event.position, window, cx);
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    this.open_shortcut_menu(&menu_item, event.position, window, cx);
                }),
            )
            .when(selected, |el| {
                el.child(
                    div()
                        .absolute()
                        .left(px(4.))
                        .top(px(4.))
                        .bottom(px(4.))
                        .w(px(3.))
                        .rounded_full()
                        .bg(accent),
                )
            })
            .child(
                div()
                    .w(px(LIST_ICON_PX))
                    .flex_shrink_0()
                    .child(self.action_icon(item, false)),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .text_sm()
                    .text_color(text)
                    .child(item.title.clone()),
            )
    }

    fn build_identity_menu(
        menu: PopupMenu,
        item: &CatalogItem,
        _window: &mut Window,
        _menu_cx: &mut Context<PopupMenu>,
    ) -> PopupMenu {
        use gpui_kit::assets::IconName as LucideIcon;
        let title = item.title.clone();
        let mut menu = menu.item(
            PopupMenuItem::new(format!(
                "Copy menu title: {}",
                preview_label(&title, NAME_PREVIEW_MAX)
            ))
            .icon(crate::app_menu::menu_icon(LucideIcon::ClipboardCopy))
            .on_click(move |_, _, cx| copy_text(cx, title.clone())),
        );
        if !item.identity_name.is_empty() {
            let name = item.identity_name.clone();
            menu = menu.item(
                PopupMenuItem::new(format!(
                    "Copy action name: {}",
                    preview_label(&name, NAME_PREVIEW_MAX)
                ))
                .icon(crate::app_menu::menu_icon(LucideIcon::ClipboardCopy))
                .on_click(move |_, _, cx| copy_text(cx, name.clone())),
            );
        }
        if !item.identity_class.is_empty() {
            let class = item.identity_class.clone();
            menu = menu.item(
                PopupMenuItem::new(format!(
                    "Copy action class: {}",
                    preview_label(&class, NAME_PREVIEW_MAX)
                ))
                .icon(crate::app_menu::menu_icon(LucideIcon::ClipboardCopy))
                .on_click(move |_, _, cx| copy_text(cx, class.clone())),
            );
        }
        if !item.identity_path.is_empty() {
            let path = item.identity_path.clone();
            menu = menu.item(
                PopupMenuItem::new(format!(
                    "Copy action path: {}",
                    preview_label(&path, NAME_PREVIEW_MAX)
                ))
                .icon(crate::app_menu::menu_icon(LucideIcon::ClipboardCopy))
                .on_click(move |_, _, cx| copy_text(cx, path.clone())),
            );
        }
        menu
    }

    fn build_shortcut_menu(
        menu: PopupMenu,
        item: &CatalogItem,
        _window: &mut Window,
        _menu_cx: &mut Context<PopupMenu>,
        stats_id: String,
    ) -> PopupMenu {
        use gpui_kit::assets::IconName as LucideIcon;
        let mut menu = menu;
        let mut has_items = false;
        let class = item.identity_class.as_str();
        let is_tracker = TRACKER_LAUNCHERS.contains(&class);
        if is_tracker {
            let launch_id = item.id.clone();
            menu = menu.item(
                PopupMenuItem::new("Open in presentation mode")
                    .icon(crate::app_menu::menu_icon(LucideIcon::Presentation))
                    .on_click(move |_, _, cx| {
                        crate::request_presentation_launch(cx, &launch_id);
                        crate::run_action_id(cx, &launch_id);
                    }),
            );
            menu = menu.separator();
            menu = menu.item(
                PopupMenuItem::new("Open all trackers")
                    .icon(crate::app_menu::menu_icon(LucideIcon::LayoutGrid))
                    .on_click(|_, _, cx| {
                        for id in TRACKER_LAUNCHERS {
                            crate::run_action_id(cx, id);
                        }
                    }),
            );
            menu = menu.item(
                PopupMenuItem::new("Open all trackers in presentation mode")
                    .icon(crate::app_menu::menu_icon(LucideIcon::MonitorPlay))
                    .on_click(|_, _, cx| {
                        for id in TRACKER_LAUNCHERS {
                            crate::request_presentation_launch(cx, id);
                            crate::run_action_id(cx, id);
                        }
                    }),
            );
            has_items = true;
        }
        if item.cli_available && !item.cli_copy.is_empty() {
            if has_items {
                menu = menu.separator();
            }
            let cmd = item.cli_copy.clone();
            menu = menu.item(
                PopupMenuItem::new(format!(
                    "Copy CLI command: {}",
                    preview_label(&cmd, NAME_PREVIEW_MAX)
                ))
                .icon(crate::app_menu::menu_icon(LucideIcon::SquareTerminal))
                .on_click(move |_, _, cx| copy_text(cx, cmd.clone())),
            );
            has_items = true;
        }
        if !item.identity_class.is_empty() {
            if has_items {
                menu = menu.separator();
            }
            let sid = stats_id;
            menu = menu.item(
                PopupMenuItem::new("Show in Action usage stats")
                    .icon(crate::app_menu::menu_icon(LucideIcon::ChartColumn))
                    .on_click(move |_, _, cx| {
                        crate::native_actions::show_usage_stats(cx, &sid);
                    }),
            );
        }
        menu
    }

    fn render_card(
        &self,
        item: &CatalogItem,
        card_w: f32,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let id = item.id.clone();
        // Match Python FluentCommandCard: overline above title (section · Added …).
        let show_meta = self.newest_first || !self.query.trim().is_empty();
        let mut overline_parts: Vec<String> = Vec::new();
        if show_meta {
            let section = item.display_group();
            if !section.is_empty() {
                overline_parts.push(section.to_string());
            }
        }
        if self.newest_first {
            if item.missing_added_at || item.added_date.is_empty() {
                overline_parts.push("No added date".into());
            } else {
                overline_parts.push(format!("Added {}", item.added_date));
            }
        }
        let overline = overline_parts.join(" · ");
        let description = item.description.trim().to_string();
        let desc_lines = if overline.is_empty() { 2 } else { 1 };

        let pressed = self.pressed_card_id.as_deref() == Some(item.id.as_str());
        let selected = self.selected_id.as_deref() == Some(item.id.as_str());
        let tile_bg = if pressed {
            p.tile_pressed
        } else if selected {
            p.selection
        } else if item.missing_added_at {
            p.caution_bg
        } else {
            p.tile_bg
        };
        let tile_hover = p.tile_hover;
        let border = if selected { p.accent_text } else { p.border };
        let text = p.text;
        let muted = p.text_secondary;
        let accent = p.accent_text;
        let menu_item = item.clone();
        let press_id = item.id.clone();
        let card_tip = [overline.as_str(), item.title.as_str(), description.as_str()]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("\n");

        h_flex()
            .id(SharedString::from(format!("card-{}", item.id)))
            .w(px(card_w))
            .h(px(CARD_H))
            .flex_shrink_0()
            .flex_grow_0()
            // Python FluentCommandCard: CARD_ICON_SIZE + SPACE_L (40 + 16).
            .gap_4()
            .px_4()
            .py_2()
            .items_center()
            .rounded_lg()
            .border_1()
            .border_color(border)
            .bg(tile_bg)
            .cursor_pointer()
            .hover(|el| el.bg(tile_hover))
            .when(!card_tip.is_empty(), |el| {
                el.tooltip(crate::tooltip::hover(card_tip.clone()))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.pressed_card_id = None;
                this.tab_zone = 2;
                this.cards_focus.focus(window, cx);
                this.run_action(&id, cx);
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener({
                    let press_id = press_id.clone();
                    move |this, _, window, cx| {
                        this.pressed_card_id = Some(press_id.clone());
                        this.selected_id = Some(press_id.clone());
                        this.tab_zone = 2;
                        this.cards_focus.focus(window, cx);
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.pressed_card_id = None;
                    cx.notify();
                }),
            )
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener({
                    let menu_item = menu_item.clone();
                    move |this, event: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        this.open_identity_menu(&menu_item, event.position, window, cx);
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    this.open_shortcut_menu(&menu_item, event.position, window, cx);
                }),
            )
            .child(
                div()
                    .w(px(CARD_ICON_PX))
                    .flex_shrink_0()
                    .child(self.action_icon(item, true)),
            )
            .child(
                v_flex()
                    .gap_0()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .when(!overline.is_empty(), |el| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(accent)
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .child(overline),
                        )
                    })
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text)
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .child(item.title.clone()),
                    )
                    .when(!description.is_empty(), |el| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .overflow_hidden()
                                .line_clamp(desc_lines)
                                .text_ellipsis()
                                .child(description),
                        )
                    }),
            )
    }

    fn render_section_grid(
        &self,
        section_id: &str,
        heading: Option<String>,
        items: &[CatalogItem],
        card_w: f32,
        cols: usize,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        // Explicit rows (not flex_wrap): wrap height is unreliable in GPUI scrollports.
        let cols = cols.max(1);
        let mut rows = v_flex()
            .id(SharedString::from(format!("grid-{section_id}")))
            .gap(px(CARD_GAP))
            .w_full()
            .flex_none();
        for chunk in items.chunks(cols) {
            let mut row = h_flex()
                .gap(px(CARD_GAP))
                .w_full()
                .flex_none()
                .items_start();
            for item in chunk {
                row = row.child(self.render_card(item, card_w, p, cx));
            }
            rows = rows.child(row);
        }
        v_flex()
            .id(SharedString::from(format!("sec-cards-{section_id}")))
            .flex_none()
            .gap_3()
            .w_full()
            .mb(px(24.))
            .when_some(heading, |el, heading| {
                el.child(
                    div()
                        .flex_none()
                        .text_xl()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(heading),
                )
            })
            .child(rows)
    }

    fn render_cards(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let (card_w, cols) = self.card_metrics(window);

        // Match gpui-component Scrollable: flex column scrollport + flex_none
        // children so content keeps its height and actually overflows.
        let mut body = div()
            .id("cards-scroll")
            .size_full()
            .flex()
            .flex_col()
            .px(px(CARDS_PAD_X))
            .pt_4()
            .overflow_y_scroll()
            .track_scroll(&self.cards_scroll);

        let empty = || {
            div()
                .flex_none()
                .p_8()
                .text_sm()
                .text_color(p.text_secondary)
                .child("No matching commands")
        };

        let searching = !self.query.trim().is_empty();
        if self.newest_first || searching {
            // Python: Newest and active search use one flat FluentCardGrid (no section title).
            // One scroll child per row so sidebar section clicks can scroll to a group.
            let items: Vec<CatalogItem> = self.visible_items().into_iter().cloned().collect();
            if items.is_empty() {
                body = body.child(empty());
            } else {
                let section_id = if self.newest_first {
                    "newest"
                } else {
                    "search"
                };
                for (row_ix, chunk) in items.chunks(cols).enumerate() {
                    let mut row = h_flex()
                        .id(SharedString::from(format!("flat-{section_id}-{row_ix}")))
                        .mb(px(CARD_GAP))
                        .gap(px(CARD_GAP))
                        .w_full()
                        .flex_none()
                        .items_start();
                    for item in chunk {
                        row = row.child(self.render_card(item, card_w, &p, cx));
                    }
                    body = body.child(row);
                }
            }
        } else {
            if self.show_recent_strip() {
                let recent: Vec<CatalogItem> =
                    self.recent_items(cols).into_iter().cloned().collect();
                if !recent.is_empty() {
                    body = body.child(self.render_section_grid(
                        "recent",
                        Some(format!("Recent ({})", recent.len())),
                        &recent,
                        card_w,
                        cols,
                        &p,
                        cx,
                    ));
                }
            }
            let groups = self.list_groups();
            if groups.is_empty() && !self.show_recent_strip() {
                body = body.child(empty());
            } else {
                for group in groups {
                    let items: Vec<CatalogItem> = self
                        .visible_items()
                        .into_iter()
                        .filter(|i| i.display_group() == group)
                        .cloned()
                        .collect();
                    if items.is_empty() {
                        continue;
                    }
                    body = body.child(self.render_section_grid(
                        &group,
                        Some(format!("{group} ({})", items.len())),
                        &items,
                        card_w,
                        cols,
                        &p,
                        cx,
                    ));
                }
            }
        }

        // overflow_hidden on the flex item: without it the pane refuses to shrink
        // below content height and the inner scrollport never gets a bound.
        // Python cards sit on FluentLayerPanel: translucent white over the wallpaper.
        div()
            .id("cards-pane")
            .track_focus(&self.cards_focus)
            .tab_index(2)
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .rounded_tl(px(8.))
            .border_t_1()
            .border_l_1()
            .border_color(content_layer_stroke(self.dark))
            .bg(content_layer(self.dark))
            .child(body)
            .child(div().absolute().inset_0().child(crate::scroll_pane::styled(
                Scrollbar::vertical(&self.cards_scroll),
            )))
    }
}

impl Render for CommandsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl CommandsView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let was_dark = self.dark;
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        if was_dark != self.dark {
            self.refresh_theme_chrome(cx);
        }
        let p = self.palette();
        let identity = self
            .identity_popup
            .as_ref()
            .map(|popup| (popup.menu.clone(), popup.position));

        v_flex()
            .id("commands-root")
            .size_full()
            .bg(crate::caption_chrome::window_fill(self.dark, p.window_bg))
            .text_color(p.text)
            .child(self.render_titlebar(window, cx))
            .child(
                h_flex()
                    .id("commands-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                        this.drag_split(event, window, cx);
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            if this.split_drag.take().is_some() {
                                cx.notify();
                            }
                        }),
                    )
                    .child(self.render_sidebar(window, cx))
                    .child(crate::splitter::handle(
                        "commands-split",
                        p.accent_text,
                        cx.listener(|this, event: &MouseDownEvent, window, cx| {
                            let start = this.sidebar_width(window);
                            let x = crate::splitter::down_x(event);
                            crate::splitter::begin(&mut this.split_drag, 0, 0, start, x);
                            cx.notify();
                        }),
                    ))
                    .child(self.render_cards(window, cx)),
            )
            .when_some(identity, |el, (menu, position)| {
                el.child(
                    deferred(
                        anchored()
                            .position(position)
                            .snap_to_window_with_margin(px(8.))
                            .child(menu),
                    )
                    .with_priority(gpui_kit::base::POPUP_PRIORITY),
                )
            })
    }
}

fn raster_catalog_icons(
    items: &[CatalogItem],
    raster_px: u32,
    dark: bool,
) -> HashMap<String, Arc<RenderImage>> {
    let mut icons = HashMap::new();
    for item in items {
        if item.icon_svg.is_empty() || icons.contains_key(&item.icon_svg) {
            continue;
        }
        if let Some(image) = raster_svg_icon(&item.icon_svg, raster_px, dark) {
            icons.insert(item.icon_svg.clone(), image);
        }
    }
    icons
}

/// Color emoji for cards and list rows. GPUI text paints Segoe UI Emoji monochrome.
fn raster_catalog_emojis(
    items: &[CatalogItem],
    raster_px: u32,
    card: bool,
) -> HashMap<String, Arc<RenderImage>> {
    let mut icons = HashMap::new();
    for item in items {
        if !item.icon_svg.is_empty() {
            continue;
        }
        let emoji = catalog_emoji(item, card);
        if icons.contains_key(emoji) {
            continue;
        }
        if let Some(image) = crate::tray_menu::raster_emoji(emoji, raster_px) {
            icons.insert(emoji.to_string(), image);
        }
    }
    icons
}

fn catalog_emoji(item: &CatalogItem, card: bool) -> &str {
    if item.icon.is_empty() {
        if card {
            "⚙️"
        } else {
            "•"
        }
    } else {
        item.icon.as_str()
    }
}

fn raster_svg_icon(path: &str, raster_px: u32, dark: bool) -> Option<Arc<RenderImage>> {
    let data = std::fs::read(path).ok()?;
    let color = if dark {
        ICON_COLOR_DARK
    } else {
        ICON_COLOR_LIGHT
    };
    let (w, h, rgba) = hsk_win::svg_bytes_to_rgba_scaled_color(&data, raster_px, 1.0, color)?;
    rgba_to_render_image(w, h, rgba)
}

fn preview_label(text: &str, max_len: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= max_len {
        trimmed.to_string()
    } else {
        let mut out: String = trimmed.chars().take(max_len).collect();
        out.push('…');
        out
    }
}

fn rgba_to_render_image(w: u32, h: u32, mut rgba: Vec<u8>) -> Option<Arc<RenderImage>> {
    for px in rgba.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let buffer = RgbaImage::from_raw(w, h, rgba)?;
    Some(Arc::new(RenderImage::new(SmallVec::from_const([
        Frame::new(buffer),
    ]))))
}

fn command_item_tooltip(item: &CatalogItem) -> String {
    let mut parts: Vec<String> = Vec::new();
    let description = item.description.trim();
    if !description.is_empty() {
        parts.push(description.to_string());
    }
    if item.cli_available {
        if item.cli_copy.is_empty() || item.cli_copy == "hsk" {
            parts.push("Available via hsk (see --help)".into());
        } else {
            parts.push(item.cli_copy.clone());
        }
    }
    if item.missing_added_at {
        parts.push("No added date".into());
    }
    parts.join("\n")
}

pub fn open_commands_window(
    catalog: Catalog,
    prefs: Prefs,
    recent_ids: Vec<String>,
    icon_path: PathBuf,
    cx: &mut App,
) -> Task<anyhow::Result<(AnyWindowHandle, Entity<CommandsView>)>> {
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(crate::window_placement::app_window_bounds(cx));
    options.window_background = WindowBackgroundAppearance::MicaBackdrop;
    options.window_min_size = Some(size(px(800.), px(520.)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }

    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        if icon_path.is_file() {
            let _ = hsk_win::apply_window_icons(Some(icon_path.as_path()));
        }
        let caption_icon = crate::caption_chrome::caption_icon_path(&icon_path);
        cx.new(|cx| CommandsView::new(catalog, prefs, recent_ids, caption_icon, window, cx))
    });
    cx.spawn(async move |_| {
        let (handle, view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        Ok((handle, view))
    })
}
