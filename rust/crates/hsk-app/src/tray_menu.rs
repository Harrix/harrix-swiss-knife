//! Custom tray menu that mirrors the Python Fluent `QMenu`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use hsk_win::MenuItem;
use image::{Frame, RgbaImage};
use smallvec::SmallVec;

use crate::catalog::Catalog;
use crate::identity_menu::div;
use crate::tray_menu_geom::{
    local_to, panel_rect, snap_logical, MenuLayout, MenuPlacement, MenuRect,
};

pub const WINDOW_TITLE: &str = "Tray menu";

// Tray rows keep the earlier 16px icons and roomier padding. Matching Fluent
// `menu_qss` 20px icons on 24px rows made the glyphs larger and the gaps tighter
// than the Python tray menu actually paints on Windows.
const ROW_H: f32 = 26.;
const SEP_H: f32 = 9.;
const PAD: f32 = 4.;
const ICON: f32 = 16.;
const ICON_RASTER: u32 = 32;
const MIN_W: f32 = 120.;
const CHEVRON_W: f32 = 16.;
const ROW_PL: f32 = 8.;
const ROW_GAP: f32 = 6.;
const RIGHT_PAD: f32 = 24.;
const CHEVRON_SLOT: f32 = 28.;
const FONT_PX: f32 = 13.;
const CLI_PX: f32 = 9.;
const OVERLAP: f32 = 6.;
const SUBMENU_DELAY_MS: u64 = 350;
const SUBMENU_CLOSE_MS: u64 = 180;
const TOOLTIP_DELAY_MS: u64 = 550;
const PANEL_RADIUS: f32 = 8.;
const PANEL_BORDER: f32 = 1.;
const TOOLTIP_GAP: f32 = 8.;
const ICON_CACHE_LIMIT: usize = 512;
const CLI_MARK: &str = "ꟲᴸᴵ";
const CLI_TOOLTIP_DEFAULT: &str = "Available via hsk (see --help)";
const NAME_PREVIEW_MAX: usize = 40;
const TRACKER_LAUNCHERS: &[&str] = &["OnFinance", "OnFitness", "OnFood", "OnHabits"];

type CachedIcon = Option<Arc<RenderImage>>;

static TRAY_MENU_GENERATION: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static MENU_ICON_CACHE: RefCell<HashMap<String, CachedIcon>> =
        RefCell::new(HashMap::new());
}

#[derive(Clone, Copy)]
struct Palette {
    bg: Hsla,
    stroke: Hsla,
    text: Hsla,
    hover: Hsla,
    divider: Hsla,
    muted: Hsla,
}

impl Palette {
    fn from_dark(dark: bool) -> Self {
        if dark {
            // Python Fluent dark `popup_bg` / `popup_stroke` / list hover overlay.
            Self {
                bg: rgb(0x282828).into(),
                stroke: rgb(0x3f3f46).into(),
                text: rgb(0xffffff).into(),
                hover: rgba_u32(0x12ffffff).into(),
                divider: rgba_u32(0x15ffffff).into(),
                muted: rgba_u32(0xc5ffffff).into(),
            }
        } else {
            Self {
                bg: rgb(0xf9f9f9).into(),
                stroke: rgb(0xe5e5e5).into(),
                text: rgba_u32(0xe4000000).into(),
                hover: rgba_u32(0x1c000000).into(),
                divider: rgba_u32(0x14000000).into(),
                muted: rgba_u32(0x9e000000).into(),
            }
        }
    }
}

fn rgba_u32(value: u32) -> Rgba {
    Rgba {
        r: ((value >> 16) & 0xff) as f32 / 255.,
        g: ((value >> 8) & 0xff) as f32 / 255.,
        b: (value & 0xff) as f32 / 255.,
        a: ((value >> 24) & 0xff) as f32 / 255.,
    }
}

#[derive(Clone)]
enum IdentityKind {
    Copy(String),
    RunPresentation(String),
    RunAllTrackers,
    RunAllTrackersPresentation,
    ShowUsageStats(String),
}

#[derive(Clone)]
struct IdentityEntry {
    label: String,
    kind: IdentityKind,
}

struct IdentityMenu {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    entries: Vec<IdentityEntry>,
}

struct Tooltip {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    text: String,
}

pub struct TrayMenuView {
    items: Vec<MenuItem>,
    exit: MenuItem,
    catalog: Catalog,
    dark: bool,
    window_title: String,
    window_handle: AnyWindowHandle,
    placement: MenuPlacement,
    layout: MenuLayout,
    host: MenuRect,
    region_layout: MenuLayout,
    region_ready: bool,
    pending_region: bool,
    last_window_bounds: Option<(i32, i32, i32, i32)>,
    suppress_hover_leave: bool,
    open_submenu: Option<usize>,
    pending_submenu: Option<usize>,
    submenu_hovered: bool,
    identity: Option<IdentityMenu>,
    tooltip: Option<Tooltip>,
    tooltip_owner: Option<String>,
    submenu_token: u64,
    tooltip_token: u64,
    focus: FocusHandle,
    seen_active: bool,
    _activation: Subscription,
}

impl TrayMenuView {
    fn new(
        items: Vec<MenuItem>,
        exit: MenuItem,
        catalog: Catalog,
        dark: bool,
        window_title: String,
        placement: MenuPlacement,
        layout: MenuLayout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let activation = cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.seen_active = true;
            } else if this.seen_active {
                window.remove_window();
                cx.notify();
            }
        });
        let host = Self::host_bounds(&items, &catalog, placement);
        Self {
            items,
            exit,
            catalog,
            dark,
            window_title,
            window_handle: window.window_handle(),
            placement,
            layout,
            host,
            region_layout: layout,
            region_ready: false,
            pending_region: false,
            last_window_bounds: None,
            suppress_hover_leave: false,
            open_submenu: None,
            pending_submenu: None,
            submenu_hovered: false,
            identity: None,
            tooltip: None,
            tooltip_owner: None,
            submenu_token: 0,
            tooltip_token: 0,
            focus: cx.focus_handle(),
            seen_active: false,
            _activation: activation,
        }
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn panel_size(items: &[MenuItem], extra_exit: bool) -> (f32, f32) {
        let mut height = (PAD + PANEL_BORDER) * 2.;
        let mut label: f32 = 48.;
        let mut chevron_label: f32 = 0.;
        let mut has_chevron = false;
        for item in items {
            if item.separator {
                height += SEP_H;
            } else {
                height += ROW_H;
                let item_label = label_width(item);
                label = label.max(item_label);
                if !item.children.is_empty() {
                    has_chevron = true;
                    chevron_label = chevron_label.max(item_label);
                }
            }
        }
        if extra_exit {
            height += SEP_H + ROW_H;
        }
        let text_left = PAD + PANEL_BORDER + ROW_PL + ICON + ROW_GAP;
        let mut width = text_left + label + RIGHT_PAD;
        if has_chevron {
            width = width.max(text_left + chevron_label + CHEVRON_SLOT);
        }
        (width.clamp(MIN_W, 520.).ceil(), height.ceil())
    }

    fn submenu_offset(items: &[MenuItem], index: usize) -> f32 {
        let mut y = PAD + PANEL_BORDER;
        for (ix, item) in items.iter().enumerate() {
            if ix == index {
                return y;
            }
            y += if item.separator { SEP_H } else { ROW_H };
        }
        y
    }

    fn calculate_layout(&self) -> MenuLayout {
        let area = self.placement.logical_area();
        let (main_w, main_h) = Self::panel_size(&self.items, true);
        let main = MenuRect::new(0., 0., main_w.min(area.width), main_h.min(area.height));
        let mut layout = MenuLayout::new(main);

        if let Some(index) = self.open_submenu {
            if let Some(rect) = Self::submenu_rect(&self.items, index, self.placement) {
                layout.include_submenu(rect);
            }
        }

        if let Some(menu) = &self.identity {
            layout.include_identity(MenuRect::new(menu.x, menu.y, menu.width, menu.height));
        }
        if let Some(tip) = &self.tooltip {
            layout.include_tooltip(MenuRect::new(tip.x, tip.y, tip.width, tip.height));
        }
        layout
    }

    fn submenu_rect(
        items: &[MenuItem],
        index: usize,
        placement: MenuPlacement,
    ) -> Option<MenuRect> {
        let item = items.get(index)?;
        if item.children.is_empty() {
            return None;
        }
        let area = placement.logical_area();
        let (main_w, main_h) = Self::panel_size(items, true);
        let main = MenuRect::new(0., 0., main_w.min(area.width), main_h.min(area.height));
        let (sub_w, sub_h) = Self::panel_size(&item.children, false);
        let sub_w = sub_w.min(area.width);
        let sub_h = sub_h.min(area.height);
        let right_x = main.right() - OVERLAP;
        let left_x = main.x - sub_w + OVERLAP;
        let space_right = area.right() - main.right();
        let space_left = main.x - area.x;
        let x = if right_x + sub_w <= area.right() {
            right_x
        } else if left_x >= area.x {
            left_x
        } else if space_right >= space_left {
            right_x
        } else {
            left_x
        };
        let scale = placement.scale;
        let x = snap_logical(x.clamp(area.x, (area.right() - sub_w).max(area.x)), scale);
        let y = snap_logical(
            Self::submenu_offset(items, index).clamp(area.y, (area.bottom() - sub_h).max(area.y)),
            scale,
        );
        Some(MenuRect::new(x, y, sub_w, sub_h))
    }

    fn tooltip_reserve(panel: MenuRect, area: MenuRect) -> MenuRect {
        let width = 420.;
        let left = (panel.x - TOOLTIP_GAP - width).max(area.x);
        let right = (panel.right() + TOOLTIP_GAP + width).min(area.right());
        MenuRect::new(
            left,
            panel.y.max(area.y),
            (right - left).max(panel.width),
            panel.height.min(area.height),
        )
    }

    fn identity_size(
        entries: usize,
        labels: impl IntoIterator<Item = usize>,
        area: MenuRect,
    ) -> (f32, f32) {
        let width = labels
            .into_iter()
            .map(|chars| chars as f32 * 7.6 + 52.)
            .fold(220., f32::max)
            .min(area.width);
        let height = ((PAD + PANEL_BORDER) * 2. + entries as f32 * ROW_H).min(area.height);
        (width, height)
    }

    fn max_identity_size(items: &[MenuItem], catalog: &Catalog, area: MenuRect) -> (f32, f32) {
        let mut max_w: f32 = 0.;
        let mut max_h: f32 = 0.;
        let mut consider = |item: &MenuItem| {
            if item.id.is_empty() || item.id == "OnExit" {
                return;
            }
            let Some(entry) = catalog.by_id(&item.id) else {
                return;
            };
            let title_len = item.title.chars().count() + if item.bold { 2 } else { 0 };
            let mut labels = vec!["Copy menu title: ".chars().count() + title_len];
            let mut rows = 1;
            if !entry.identity_name.is_empty() {
                labels.push(
                    "Copy action name: ".chars().count() + entry.identity_name.chars().count(),
                );
                rows += 1;
            }
            if !entry.identity_class.is_empty() {
                labels.push(
                    "Copy action class: ".chars().count() + entry.identity_class.chars().count(),
                );
                rows += 1;
            }
            if !entry.identity_path.is_empty() {
                labels.push(
                    "Copy action path: ".chars().count() + entry.identity_path.chars().count(),
                );
                rows += 1;
            }
            let (width, height) = Self::identity_size(rows, labels, area);
            max_w = max_w.max(width);
            max_h = max_h.max(height);

            // Right-click action menu (CLI / usage / tracker extras).
            let mut action_labels: Vec<usize> = Vec::new();
            let mut action_rows = 0usize;
            if TRACKER_LAUNCHERS.contains(&entry.identity_class.as_str()) {
                action_labels.push("Open in presentation mode".chars().count());
                action_labels.push("Open all trackers".chars().count());
                action_labels.push("Open all trackers in presentation mode".chars().count());
                action_rows += 3;
            }
            if entry.cli_available && !entry.cli_copy.is_empty() {
                action_labels
                    .push("Copy CLI command: ".chars().count() + entry.cli_copy.chars().count());
                action_rows += 1;
            }
            if !entry.identity_class.is_empty() {
                action_labels.push("Show in Action usage stats".chars().count());
                action_rows += 1;
            }
            if action_rows > 0 {
                let (width, height) = Self::identity_size(action_rows, action_labels, area);
                max_w = max_w.max(width);
                max_h = max_h.max(height);
            }
        };
        for item in items {
            consider(item);
            for child in &item.children {
                consider(child);
            }
        }
        (max_w, max_h)
    }

    fn host_bounds(items: &[MenuItem], catalog: &Catalog, placement: MenuPlacement) -> MenuRect {
        let area = placement.logical_area();
        let (main_w, main_h) = Self::panel_size(items, true);
        let main = MenuRect::new(0., 0., main_w.min(area.width), main_h.min(area.height));
        let mut host = main;
        for index in 0..items.len() {
            if let Some(rect) = Self::submenu_rect(items, index, placement) {
                host = host.union(rect);
                host = host.union(Self::tooltip_reserve(rect, area));
            }
        }
        host = host.union(Self::tooltip_reserve(main, area));
        let (identity_w, identity_h) = Self::max_identity_size(items, catalog, area);
        if identity_w > 0. && identity_h > 0. {
            host = host.union(MenuRect::new(
                main.x - identity_w,
                main.y,
                main.width + identity_w * 2.,
                main.height.max(identity_h),
            ));
        }
        let x = host.x.max(area.x);
        let y = host.y.max(area.y);
        MenuRect::new(
            x,
            y,
            (host.right().min(area.right()) - x).max(main.width),
            (host.bottom().min(area.bottom()) - y).max(main.height),
        )
    }

    fn flush_viewport(handle: AnyWindowHandle, cx: &mut App) {
        let _ = handle.update(cx, |_, window, cx| {
            window.bounds_changed(cx);
        });
    }

    fn region_rects(&self, layout: MenuLayout) -> Vec<(i32, i32, i32, i32, i32)> {
        let scale = self.placement.scale;
        let origin = self.host;
        let mut rects = Vec::with_capacity(4);
        let mut push_rect = |rect: MenuRect, radius: f32| {
            let (left, top, right, bottom) = panel_rect(rect, origin, scale);
            rects.push((left, top, right, bottom, (radius * scale).round() as i32));
        };
        push_rect(layout.main, PANEL_RADIUS);
        if let Some(rect) = layout.submenu {
            push_rect(rect, PANEL_RADIUS);
        }
        if let Some(rect) = layout.identity {
            push_rect(rect, PANEL_RADIUS);
        }
        if let Some(rect) = layout.tooltip {
            push_rect(rect, 4.);
        }
        rects
    }

    /// Apply the fixed HWND bounds and the rounded region for the current menu state.
    ///
    /// The returned flag is true when the native window size or position changed.
    /// The caller must then invoke `window.bounds_changed` in the same turn,
    /// after this view update releases the window.
    fn sync_layout(&mut self) -> (bool, bool) {
        let prev_bounds = self.layout.bounds;
        let next = self.calculate_layout();
        let bounds = self.placement.window_bounds(self.host);
        let window_resized = self.last_window_bounds != Some(bounds);
        self.layout = next;
        if prev_bounds != next.bounds {
            self.suppress_hover_leave = true;
        }

        let positioned = if !window_resized {
            true
        } else {
            let ok = hsk_win::position_gpui_popup(
                &self.window_title,
                bounds.0,
                bounds.1,
                bounds.2,
                bounds.3,
            );
            if ok {
                self.last_window_bounds = Some(bounds);
            }
            ok
        };
        if !positioned {
            return (false, window_resized);
        }

        let grew = Self::region_grew(self.region_layout, next);
        if !self.region_ready || !grew {
            let region_applied = self.apply_region(next);
            (region_applied, window_resized)
        } else {
            self.pending_region = true;
            (true, window_resized)
        }
    }

    fn region_grew(prev: MenuLayout, next: MenuLayout) -> bool {
        (next.submenu.is_some() && next.submenu != prev.submenu)
            || (next.identity.is_some() && next.identity != prev.identity)
            || (next.tooltip.is_some() && next.tooltip != prev.tooltip)
    }

    fn apply_region(&mut self, layout: MenuLayout) -> bool {
        let rects = self.region_rects(layout);
        let applied = hsk_win::set_gpui_popup_regions(&self.window_title, &rects);
        if applied {
            self.region_layout = layout;
            self.region_ready = true;
            self.pending_region = false;
        }
        applied
    }

    fn reveal_region_after_paint(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.pending_region {
            return;
        }
        cx.on_next_frame(window, |this, _, _| {
            if this.pending_region {
                let _ = this.apply_region(this.layout);
            }
        });
    }

    fn sync_layout_with_window(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let (ok, resized) = self.sync_layout();
        if resized {
            window.bounds_changed(cx);
        }
        ok
    }

    fn clear_hover_suppression(&mut self) {
        self.suppress_hover_leave = false;
    }

    fn refresh_dpi(&mut self) {
        let Some(scale) = hsk_win::gpui_popup_scale(&self.window_title) else {
            return;
        };
        if (scale - self.placement.scale).abs() < 0.01 {
            return;
        }
        let (main_w, main_h) = Self::panel_size(&self.items, true);
        self.placement = self.placement.with_scale(scale, main_w, main_h);
        self.host = Self::host_bounds(&self.items, &self.catalog, self.placement);
        self.last_window_bounds = None;
        self.layout = self.calculate_layout();
    }

    fn bump_submenu(&mut self) -> u64 {
        self.submenu_token = self.submenu_token.wrapping_add(1);
        self.submenu_token
    }

    fn bump_tooltip(&mut self) -> u64 {
        self.tooltip_token = self.tooltip_token.wrapping_add(1);
        self.tooltip_token
    }

    fn schedule_submenu_open(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.open_submenu == Some(index) {
            self.pending_submenu = None;
            let _ = self.bump_submenu();
            return;
        }
        self.pending_submenu = Some(index);
        let token = self.bump_submenu();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(SUBMENU_DELAY_MS))
                .await;
            let _ = cx.update(|cx| {
                let resized = this
                    .update(cx, |view, cx| {
                        if view.submenu_token != token || view.pending_submenu != Some(index) {
                            return None;
                        }
                        view.open_submenu = Some(index);
                        view.pending_submenu = None;
                        view.bump_tooltip();
                        view.tooltip = None;
                        view.tooltip_owner = None;
                        let (_, resized) = view.sync_layout();
                        cx.notify();
                        view.arm_hover_suppression(cx);
                        resized.then_some(view.window_handle)
                    })
                    .ok()
                    .flatten();
                if let Some(handle) = resized {
                    Self::flush_viewport(handle, cx);
                }
            });
        })
        .detach();
    }

    fn arm_hover_suppression(&mut self, cx: &mut Context<Self>) {
        if !self.suppress_hover_leave {
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(400))
                .await;
            let _ = this.update(cx, |view, cx| {
                view.clear_hover_suppression();
                if view.open_submenu.is_some()
                    && !view.submenu_hovered
                    && !view.cursor_keeps_submenu()
                {
                    view.schedule_submenu_close(cx);
                }
            });
        })
        .detach();
    }

    fn cursor_over_rect(&self, rect: MenuRect) -> bool {
        let Some((cursor_x, cursor_y)) = hsk_win::cursor_pos() else {
            return false;
        };
        let (window_x, window_y, _, _) = self.placement.window_bounds(self.host);
        let local = local_to(rect, self.host);
        let scale = self.placement.scale;
        let left = window_x + (local.x * scale).floor() as i32;
        let top = window_y + (local.y * scale).floor() as i32;
        let right = window_x + (local.right() * scale).ceil() as i32;
        let bottom = window_y + (local.bottom() * scale).ceil() as i32;
        cursor_x >= left && cursor_y >= top && cursor_x < right && cursor_y < bottom
    }

    fn cursor_keeps_submenu(&self) -> bool {
        if let Some(rect) = self.layout.submenu {
            if self.cursor_over_rect(rect) {
                return true;
            }
        }
        let Some(index) = self.open_submenu else {
            return false;
        };
        let (main_w, _) = Self::panel_size(&self.items, true);
        let row = MenuRect::new(0., Self::submenu_offset(&self.items, index), main_w, ROW_H);
        self.cursor_over_rect(row)
    }

    fn schedule_submenu_close(&mut self, cx: &mut Context<Self>) {
        if self.identity.is_some() || self.suppress_hover_leave || self.cursor_keeps_submenu() {
            return;
        }
        if self.open_submenu.is_none() && self.pending_submenu.is_none() {
            return;
        }
        let token = self.bump_submenu();
        self.pending_submenu = None;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(SUBMENU_CLOSE_MS))
                .await;
            let _ = cx.update(|cx| {
                let resized = this
                    .update(cx, |view, cx| {
                        if view.submenu_token != token
                            || view.submenu_hovered
                            || view.identity.is_some()
                            || view.cursor_keeps_submenu()
                        {
                            return None;
                        }
                        if view.open_submenu.take().is_some() {
                            view.bump_tooltip();
                            view.tooltip = None;
                            view.tooltip_owner = None;
                            let (_, resized) = view.sync_layout();
                            cx.notify();
                            view.arm_hover_suppression(cx);
                            resized.then_some(view.window_handle)
                        } else {
                            None
                        }
                    })
                    .ok()
                    .flatten();
                if let Some(handle) = resized {
                    Self::flush_viewport(handle, cx);
                }
            });
        })
        .detach();
    }

    fn hide_tooltip(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.bump_tooltip();
        self.tooltip_owner = None;
        if self.tooltip.take().is_some() {
            let _ = self.sync_layout_with_window(window, cx);
            self.arm_hover_suppression(cx);
        }
    }

    fn hide_tooltip_for(&mut self, owner: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.tooltip_owner.as_deref() != Some(owner) {
            return;
        }
        self.hide_tooltip(window, cx);
    }

    fn schedule_tooltip(
        &mut self,
        owner: String,
        text: String,
        panel_x: f32,
        row_y: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let token = self.bump_tooltip();
        self.tooltip_owner = Some(owner);
        if self.tooltip.take().is_some() {
            let _ = self.sync_layout_with_window(window, cx);
            self.arm_hover_suppression(cx);
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(TOOLTIP_DELAY_MS))
                .await;
            let _ = cx.update(|cx| {
                let resized = this
                    .update(cx, |view, cx| {
                        if view.tooltip_token != token || view.identity.is_some() {
                            return None;
                        }
                        let area = view.placement.logical_area();
                        let width = (text.chars().count() as f32 * 6.6 + 16.)
                            .clamp(80., 420.)
                            .min(area.width);
                        let height = 24.;
                        let panel = view
                            .layout
                            .submenu
                            .filter(|rect| (rect.x - panel_x).abs() < 0.5)
                            .unwrap_or(view.layout.main);
                        let left = panel.x - TOOLTIP_GAP - width;
                        let right = panel.right() + TOOLTIP_GAP;
                        let preferred_x = if left >= area.x { left } else { right };
                        let scale = view.placement.scale;
                        let x = snap_logical(
                            preferred_x.clamp(area.x, (area.right() - width).max(area.x)),
                            scale,
                        );
                        let y = snap_logical(
                            row_y.clamp(area.y, (area.bottom() - height).max(area.y)),
                            scale,
                        );
                        view.tooltip = Some(Tooltip {
                            x,
                            y,
                            width,
                            height,
                            text,
                        });
                        let (_, resized) = view.sync_layout();
                        cx.notify();
                        view.arm_hover_suppression(cx);
                        resized.then_some(view.window_handle)
                    })
                    .ok()
                    .flatten();
                if let Some(handle) = resized {
                    Self::flush_viewport(handle, cx);
                }
            });
        })
        .detach();
    }

    fn cli_tooltip_text(&self, id: &str) -> Option<String> {
        let item = self.catalog.by_id(id)?;
        if !item.cli_available {
            return None;
        }
        if item.cli_copy.is_empty() || item.cli_copy == "hsk" {
            Some(CLI_TOOLTIP_DEFAULT.to_string())
        } else {
            Some(item.cli_copy.clone())
        }
    }

    fn place_identity_menu(
        &mut self,
        entries: Vec<IdentityEntry>,
        x: f32,
        y: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if entries.is_empty() {
            return;
        }
        let area = self.placement.logical_area();
        let width = entries
            .iter()
            .map(|entry| entry.label.chars().count() as f32 * 7.6 + 52.)
            .fold(220., f32::max)
            .min(area.width);
        let height = ((PAD + PANEL_BORDER) * 2. + entries.len() as f32 * ROW_H).min(area.height);
        let preferred_x = if x + width <= area.right() {
            x
        } else {
            x - width
        };
        let scale = self.placement.scale;
        let x = snap_logical(
            preferred_x.clamp(area.x, (area.right() - width).max(area.x)),
            scale,
        );
        let y = snap_logical(y.clamp(area.y, (area.bottom() - height).max(area.y)), scale);
        self.bump_submenu();
        self.bump_tooltip();
        self.pending_submenu = None;
        self.tooltip = None;
        self.tooltip_owner = None;
        self.identity = Some(IdentityMenu {
            x,
            y,
            width,
            height,
            entries,
        });
        let _ = self.sync_layout_with_window(window, cx);
    }

    fn open_identity(
        &mut self,
        id: &str,
        title: &str,
        bold: bool,
        x: f32,
        y: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(item) = self.catalog.by_id(id) else {
            return;
        };
        let menu_title = if bold {
            format!("★ {title}")
        } else {
            title.to_string()
        };
        let mut entries = vec![IdentityEntry {
            label: format!(
                "Copy menu title: {}",
                preview(&menu_title, NAME_PREVIEW_MAX)
            ),
            kind: IdentityKind::Copy(menu_title),
        }];
        if !item.identity_name.is_empty() {
            entries.push(IdentityEntry {
                label: format!(
                    "Copy action name: {}",
                    preview(&item.identity_name, NAME_PREVIEW_MAX)
                ),
                kind: IdentityKind::Copy(item.identity_name.clone()),
            });
        }
        if !item.identity_class.is_empty() {
            entries.push(IdentityEntry {
                label: format!("Copy action class: {}", item.identity_class),
                kind: IdentityKind::Copy(item.identity_class.clone()),
            });
        }
        if !item.identity_path.is_empty() {
            entries.push(IdentityEntry {
                label: format!("Copy action path: {}", item.identity_path),
                kind: IdentityKind::Copy(item.identity_path.clone()),
            });
        }
        self.place_identity_menu(entries, x, y, window, cx);
    }

    /// Python tray right-click: CLI copy, usage stats, tracker presentation / open-all.
    fn open_action_menu(
        &mut self,
        id: &str,
        x: f32,
        y: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(item) = self.catalog.by_id(id) else {
            return;
        };
        let mut entries = Vec::new();
        let class = item.identity_class.as_str();
        let is_tracker = TRACKER_LAUNCHERS.contains(&class);
        if is_tracker {
            entries.push(IdentityEntry {
                label: "Open in presentation mode".into(),
                kind: IdentityKind::RunPresentation(item.id.clone()),
            });
            entries.push(IdentityEntry {
                label: "Open all trackers".into(),
                kind: IdentityKind::RunAllTrackers,
            });
            entries.push(IdentityEntry {
                label: "Open all trackers in presentation mode".into(),
                kind: IdentityKind::RunAllTrackersPresentation,
            });
        }
        if item.cli_available && !item.cli_copy.is_empty() {
            entries.push(IdentityEntry {
                label: format!(
                    "Copy CLI command: {}",
                    preview(&item.cli_copy, NAME_PREVIEW_MAX)
                ),
                kind: IdentityKind::Copy(item.cli_copy.clone()),
            });
        }
        if !item.identity_class.is_empty() {
            entries.push(IdentityEntry {
                label: "Show in Action usage stats".into(),
                kind: IdentityKind::ShowUsageStats(item.id.clone()),
            });
        }
        self.place_identity_menu(entries, x, y, window, cx);
    }

    fn activate_leaf(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        window.remove_window();
        if id == "OnExit" {
            crate::run_action_id(cx, "OnExit");
            return;
        }
        cx.spawn(async move |_, cx| {
            let _ = cx.update(|cx| crate::run_action_id(cx, &id));
        })
        .detach();
    }

    fn icon_el(&self, item: &MenuItem) -> AnyElement {
        if let Some(image) = cached_menu_icon(item) {
            return img(image)
                .w(px(ICON))
                .h(px(ICON))
                .object_fit(ObjectFit::Contain)
                .into_any_element();
        }
        let glyph = if item.icon_emoji.is_empty() {
            "•"
        } else {
            item.icon_emoji.as_str()
        };
        div()
            .w(px(ICON))
            .h(px(ICON))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(14.))
            .child(glyph.to_string())
            .into_any_element()
    }

    fn row(
        &self,
        id: SharedString,
        item: &MenuItem,
        submenu: bool,
        hovered: bool,
        palette: Palette,
        cx: &mut Context<Self>,
        on_hover: impl Fn(&mut Self, bool, &mut Window, &mut Context<Self>) + 'static,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        on_middle: impl Fn(&mut Self, Point<Pixels>, &mut Window, &mut Context<Self>) + 'static,
        on_right: impl Fn(&mut Self, Point<Pixels>, &mut Window, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let title = if item.bold {
            format!("★ {}", item.title)
        } else {
            item.title.clone()
        };
        let bold = item.bold;
        let cli = item.cli;
        div()
            .id(id)
            .h(px(ROW_H))
            .flex_shrink_0()
            .w_full()
            .pl(px(ROW_PL))
            .pr(px(8.))
            .rounded(px(4.))
            .flex()
            .items_center()
            .gap(px(ROW_GAP))
            .cursor_pointer()
            .when(hovered, |el| el.bg(palette.hover))
            .hover(|style| style.bg(palette.hover))
            .on_hover(cx.listener(move |this, hovered: &bool, window, cx| {
                on_hover(this, *hovered, window, cx);
            }))
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
            }))
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    on_middle(this, event.position, window, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    on_right(this, event.position, window, cx);
                }),
            )
            .child(
                div()
                    .w(px(ICON))
                    .h(px(ICON))
                    .flex_shrink_0()
                    .relative()
                    .child(
                        div()
                            .absolute()
                            .left(px(-2.))
                            .top(px(0.))
                            .w(px(ICON))
                            .h(px(ICON))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(self.icon_el(item)),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .overflow_hidden()
                    .child(
                        div()
                            .text_size(px(FONT_PX))
                            .whitespace_nowrap()
                            .when(bold, |el| el.font_weight(FontWeight::BOLD))
                            .child(title),
                    )
                    .when(cli, |el| {
                        el.child(
                            div()
                                .text_size(px(CLI_PX))
                                .text_color(palette.muted)
                                .mb(px(6.))
                                .child(CLI_MARK),
                        )
                    }),
            )
            .when(submenu, |el| {
                el.child(
                    div().w(px(CHEVRON_W)).flex().justify_end().child(
                        Icon::new(IconName::ChevronRight)
                            .with_size(px(12.))
                            .text_color(palette.muted),
                    ),
                )
            })
            .into_any_element()
    }

    fn separator(palette: Palette) -> AnyElement {
        div()
            .h(px(SEP_H))
            .flex_shrink_0()
            .w_full()
            .flex()
            .items_center()
            .px(px(8.))
            .child(div().h(px(1.)).w_full().bg(palette.divider))
            .into_any_element()
    }

    fn panel(
        &self,
        items: &[MenuItem],
        width: f32,
        max_h: f32,
        palette: Palette,
        prefix: &str,
        main: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let panel_rect = if main {
            self.layout.main
        } else {
            self.layout.submenu.unwrap_or(self.layout.main)
        };
        let mut next_row_y = panel_rect.y + PAD + PANEL_BORDER;
        let mut col = div()
            .id(SharedString::from(format!("{prefix}-scroll")))
            .w_full()
            .h_full()
            .overflow_y_scrollbar()
            .id(SharedString::from(format!("{prefix}-scroll")))
            .p(px(PAD))
            .flex()
            .flex_col();
        for (index, item) in items.iter().enumerate() {
            if item.separator {
                col = col.child(Self::separator(palette));
                next_row_y += SEP_H;
                continue;
            }
            let row_top = next_row_y;
            next_row_y += ROW_H;
            let tip_x = panel_rect.x;
            let hovered = if main {
                self.open_submenu == Some(index) || self.pending_submenu == Some(index)
            } else {
                false
            };
            let is_submenu = !item.children.is_empty();
            let leaf_id = item.id.clone();
            let hover_id = leaf_id.clone();
            let click_id = leaf_id.clone();
            let middle_id = leaf_id.clone();
            let right_id = leaf_id.clone();
            let leave_id = leaf_id.clone();
            let leaf_title = item.title.clone();
            let leaf_bold = item.bold;
            let leaf_cli = item.cli;
            let row_id = format!("{prefix}-{index}");
            let hover_owner = row_id.clone();
            let leave_owner = row_id.clone();
            col = col.child(self.row(
                SharedString::from(row_id),
                item,
                is_submenu,
                hovered,
                palette,
                cx,
                move |this, hovered, window, cx| {
                    if this.identity.is_some() {
                        return;
                    }
                    if hovered {
                        this.hide_tooltip(window, cx);
                        if main {
                            this.submenu_hovered = false;
                            if is_submenu {
                                this.schedule_submenu_open(index, cx);
                            } else {
                                this.schedule_submenu_close(cx);
                                if leaf_cli {
                                    if let Some(text) = this.cli_tooltip_text(&hover_id) {
                                        this.schedule_tooltip(
                                            hover_owner.clone(),
                                            text,
                                            tip_x,
                                            row_top,
                                            window,
                                            cx,
                                        );
                                    }
                                }
                            }
                        } else if leaf_cli {
                            if let Some(text) = this.cli_tooltip_text(&hover_id) {
                                this.schedule_tooltip(
                                    hover_owner.clone(),
                                    text,
                                    tip_x,
                                    row_top,
                                    window,
                                    cx,
                                );
                            }
                        }
                        cx.notify();
                    } else {
                        if this.suppress_hover_leave {
                            return;
                        }
                        if main && this.pending_submenu == Some(index) {
                            this.pending_submenu = None;
                            this.bump_submenu();
                        }
                        this.hide_tooltip_for(&leave_owner, window, cx);
                        let _ = leave_id;
                        cx.notify();
                    }
                },
                move |this, window, cx| {
                    this.identity = None;
                    if is_submenu {
                        this.bump_submenu();
                        this.bump_tooltip();
                        this.pending_submenu = None;
                        this.open_submenu = Some(index);
                        this.tooltip = None;
                        this.tooltip_owner = None;
                        let _ = this.sync_layout_with_window(window, cx);
                        cx.notify();
                        this.arm_hover_suppression(cx);
                    } else if !click_id.is_empty() {
                        this.activate_leaf(click_id.clone(), window, cx);
                    }
                },
                move |this, position, window, cx| {
                    if is_submenu || middle_id.is_empty() || middle_id == "OnExit" {
                        return;
                    }
                    let local_x: f32 = position.x.into();
                    let local_y: f32 = position.y.into();
                    let x = local_x + this.host.x;
                    let y = local_y + this.host.y;
                    this.open_identity(&middle_id, &leaf_title, leaf_bold, x, y, window, cx);
                    this.arm_hover_suppression(cx);
                    cx.notify();
                },
                move |this, position, window, cx| {
                    if is_submenu || right_id.is_empty() || right_id == "OnExit" {
                        return;
                    }
                    let local_x: f32 = position.x.into();
                    let local_y: f32 = position.y.into();
                    let x = local_x + this.host.x;
                    let y = local_y + this.host.y;
                    this.open_action_menu(&right_id, x, y, window, cx);
                    this.arm_hover_suppression(cx);
                    cx.notify();
                },
            ));
        }
        if main {
            col = col.child(Self::separator(palette));
            let exit = self.exit.clone();
            col = col.child(self.row(
                SharedString::from("tray-exit"),
                &exit,
                false,
                false,
                palette,
                cx,
                |this, hovered, _window, cx| {
                    if this.identity.is_some() {
                        return;
                    }
                    if hovered {
                        this.pending_submenu = None;
                        this.schedule_submenu_close(cx);
                    }
                },
                |this, window, cx| {
                    this.activate_leaf("OnExit".into(), window, cx);
                },
                |_, _, _, _| {},
                |_, _, _, _| {},
            ));
        }
        div()
            .id(SharedString::from(format!("{prefix}-panel")))
            .w(px(width))
            .h(px(max_h))
            .flex()
            .flex_col()
            .bg(palette.bg)
            .border_1()
            .border_color(palette.stroke)
            .rounded(px(PANEL_RADIUS))
            .overflow_hidden()
            .occlude()
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                if this.identity.is_some() {
                    return;
                }
                if main {
                    if !*hovered && !this.submenu_hovered && !this.suppress_hover_leave {
                        this.schedule_submenu_close(cx);
                    }
                    return;
                }
                this.submenu_hovered = *hovered;
                if *hovered {
                    this.pending_submenu = None;
                    let _ = this.bump_submenu();
                } else if !this.suppress_hover_leave {
                    this.schedule_submenu_close(cx);
                }
                cx.notify();
            }))
            .child(col)
            .into_any_element()
    }
}

impl Render for TrayMenuView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl TrayMenuView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.reveal_region_after_paint(window, cx);
        let palette = self.palette();
        let layout = self.layout;
        let host = self.host;
        let main = local_to(layout.main, host);
        let submenu = self.open_submenu.and_then(|index| {
            self.items.get(index)?;
            let rect = layout.submenu?;
            Some((index, local_to(rect, host)))
        });
        let identity = self.identity.as_ref().and_then(|menu| {
            let rect = layout.identity?;
            Some((local_to(rect, host), menu.entries.clone(), menu.height))
        });
        let tooltip = self.tooltip.as_ref().and_then(|tip| {
            let rect = layout.tooltip?;
            Some((local_to(rect, host), tip.text.clone()))
        });
        div()
            .id("tray-menu-root")
            .track_focus(&self.focus)
            .size_full()
            .relative()
            .bg(transparent_black())
            .font_family(crate::fonts::MENU_FONT_FAMILY)
            .text_color(palette.text)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key != "escape" {
                    return;
                }
                if this.identity.take().is_some() {
                    let _ = this.sync_layout_with_window(window, cx);
                    cx.notify();
                    this.arm_hover_suppression(cx);
                } else {
                    window.remove_window();
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    if this.identity.take().is_some() {
                        let _ = this.sync_layout_with_window(window, cx);
                        cx.notify();
                        this.arm_hover_suppression(cx);
                    }
                }),
            )
            .child(
                div()
                    .absolute()
                    .left(px(main.x))
                    .top(px(main.y))
                    .w(px(main.width))
                    .h(px(main.height))
                    .child(self.panel(
                        &self.items,
                        main.width,
                        main.height,
                        palette,
                        "main",
                        true,
                        cx,
                    )),
            )
            .when_some(submenu, |el, (index, rect)| {
                let Some(item) = self.items.get(index) else {
                    return el;
                };
                el.child(
                    div()
                        .absolute()
                        .left(px(rect.x))
                        .top(px(rect.y))
                        .w(px(rect.width))
                        .h(px(rect.height))
                        .child(self.panel(
                            &item.children,
                            rect.width,
                            rect.height,
                            palette,
                            &format!("sub-{index}"),
                            false,
                            cx,
                        )),
                )
            })
            .when_some(identity, |el, (rect, entries, height)| {
                el.child(identity_panel(
                    rect.x, rect.y, rect.width, height, entries, self.dark, palette, cx,
                ))
            })
            .when_some(tooltip, |el, (rect, text)| {
                el.child(
                    div()
                        .absolute()
                        .left(px(rect.x))
                        .top(px(rect.y))
                        .w(px(rect.width))
                        .h(px(rect.height))
                        .px(px(8.))
                        .flex()
                        .items_center()
                        .bg(palette.bg)
                        .border_1()
                        .border_color(palette.stroke)
                        .rounded(px(4.))
                        .overflow_hidden()
                        .text_size(px(12.))
                        .text_color(palette.text)
                        .whitespace_nowrap()
                        .child(text),
                )
            })
    }
}

fn identity_panel(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    entries: Vec<IdentityEntry>,
    dark: bool,
    palette: Palette,
    cx: &mut Context<TrayMenuView>,
) -> AnyElement {
    crate::app_menu::set_menu_dark(dark);
    let mut col = div()
        .id("identity-scroll")
        .w_full()
        .h_full()
        .overflow_y_scrollbar()
        .id("identity-scroll")
        .p(px(PAD))
        .flex()
        .flex_col();
    for (index, entry) in entries.into_iter().enumerate() {
        let kind = entry.kind;
        let row_icon = identity_lucide(&kind);
        col = col.child(
            div()
                .id(SharedString::from(format!("identity-{index}")))
                .h(px(ROW_H))
                .flex_shrink_0()
                .px(px(8.))
                .rounded(px(4.))
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .hover(|style| style.bg(palette.hover))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.identity = None;
                        match &kind {
                            IdentityKind::Copy(value) => {
                                crate::toast::copy_text(cx, value.clone());
                                let _ = this.sync_layout_with_window(window, cx);
                                cx.notify();
                                this.arm_hover_suppression(cx);
                            }
                            IdentityKind::RunPresentation(id) => {
                                let id = id.clone();
                                window.remove_window();
                                cx.spawn(async move |_, cx| {
                                    let _ = cx.update(|cx| {
                                        crate::request_presentation_launch(cx, &id);
                                        crate::run_action_id(cx, &id);
                                    });
                                })
                                .detach();
                            }
                            IdentityKind::RunAllTrackers => {
                                window.remove_window();
                                cx.spawn(async move |_, cx| {
                                    let _ = cx.update(|cx| {
                                        for id in TRACKER_LAUNCHERS {
                                            crate::run_action_id(cx, id);
                                        }
                                    });
                                })
                                .detach();
                            }
                            IdentityKind::RunAllTrackersPresentation => {
                                window.remove_window();
                                cx.spawn(async move |_, cx| {
                                    let _ = cx.update(|cx| {
                                        for id in TRACKER_LAUNCHERS {
                                            crate::request_presentation_launch(cx, id);
                                            crate::run_action_id(cx, id);
                                        }
                                    });
                                })
                                .detach();
                            }
                            IdentityKind::ShowUsageStats(id) => {
                                let id = id.clone();
                                window.remove_window();
                                cx.spawn(async move |_, cx| {
                                    let _ = cx.update(|cx| {
                                        crate::native_actions::show_usage_stats(cx, &id);
                                    });
                                })
                                .detach();
                            }
                        }
                    }),
                )
                .child(crate::app_menu::menu_icon(row_icon).with_size(px(ICON)))
                .child(
                    div()
                        .text_size(px(FONT_PX))
                        .whitespace_nowrap()
                        .child(entry.label),
                ),
        );
    }
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(width))
        .h(px(height))
        .bg(palette.bg)
        .border_1()
        .border_color(palette.stroke)
        .rounded(px(PANEL_RADIUS))
        .overflow_hidden()
        .occlude()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|_, _, _, cx| {
                cx.stop_propagation();
            }),
        )
        .child(col)
        .into_any_element()
}

fn label_width(item: &MenuItem) -> f32 {
    let mut text = item.title.clone();
    if item.bold {
        text = format!("★ {text}");
    }
    let chars = text.chars().count() as f32;
    // Short tray labels match the Python main menu at 6.1 px/char.
    // Longer submenu titles run wider, so add the extra only past that length.
    let mut width = chars * 6.1;
    if chars > 24. {
        width += (chars - 24.) * 1.05;
    }
    if item.cli {
        width += 18.;
    }
    width
}

fn preview(name: &str, max_len: usize) -> String {
    if name.chars().count() <= max_len {
        return name.to_string();
    }
    let trimmed: String = name.chars().take(max_len).collect();
    format!("{}…", trimmed.trim_end())
}

/// Resolve an icon only when its row is actually rendered.
///
/// The cache survives closing and reopening the tray menu.
fn cached_menu_icon(item: &MenuItem) -> CachedIcon {
    if item.icon_path.is_empty() && item.icon_emoji.is_empty() {
        return None;
    }
    let key = format!("{}\0{}", item.icon_path, item.icon_emoji);
    if let Some(cached) = MENU_ICON_CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
        return cached;
    }
    let image = if item.icon_path.is_empty() {
        None
    } else {
        raster_svg(&item.icon_path)
    }
    .or_else(|| {
        if item.icon_emoji.is_empty() {
            None
        } else {
            raster_emoji(&item.icon_emoji, ICON_RASTER)
        }
    });
    MENU_ICON_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= ICON_CACHE_LIMIT {
            if let Some(oldest) = cache.keys().next().cloned() {
                cache.remove(&oldest);
            }
        }
        cache.insert(key, image.clone());
    });
    image
}

fn identity_lucide(kind: &IdentityKind) -> gpui_kit::assets::IconName {
    use gpui_kit::assets::IconName as LucideIcon;
    match kind {
        IdentityKind::Copy(_) => LucideIcon::ClipboardCopy,
        IdentityKind::RunPresentation(_) => LucideIcon::Presentation,
        IdentityKind::RunAllTrackers => LucideIcon::LayoutGrid,
        IdentityKind::RunAllTrackersPresentation => LucideIcon::MonitorPlay,
        IdentityKind::ShowUsageStats(_) => LucideIcon::ChartColumn,
    }
}

fn raster_svg(path: &str) -> Option<Arc<RenderImage>> {
    let data = std::fs::read(path).ok()?;
    let (w, h, rgba) = hsk_win::svg_bytes_to_rgba_scaled(&data, ICON_RASTER, 1.0)?;
    rgba_to_render_image(w, h, rgba)
}

/// Color emoji as a GPUI image. Both sides use BGRA, so the channels stay as they are.
pub(crate) fn raster_emoji(emoji: &str, size: u32) -> Option<Arc<RenderImage>> {
    let bgra = hsk_win::emoji_to_bgra(emoji, size)?;
    let buffer = RgbaImage::from_raw(size, size, bgra)?;
    Some(Arc::new(RenderImage::new(SmallVec::from_const([
        Frame::new(buffer),
    ]))))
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

fn exit_item(project_root: &Path) -> MenuItem {
    let icon = project_root.join("src/harrix_swiss_knife/assets/actions/symbol__not.svg");
    MenuItem {
        id: "OnExit".into(),
        title: "Exit".into(),
        icon_path: if icon.is_file() {
            icon.to_string_lossy().into_owned()
        } else {
            String::new()
        },
        icon_emoji: "×".into(),
        ..MenuItem::default()
    }
}

fn session_title(generation: u64) -> String {
    format!("{WINDOW_TITLE} #{generation}")
}

fn close_tray_menu(cx: &mut App) {
    let handle = cx
        .try_global::<crate::AppGlobals>()
        .and_then(|globals| globals.tray_menu_window.lock().clone());
    if let Some(handle) = handle {
        let _ = handle.update(cx, |_, window, _| window.remove_window());
    }
    if let Some(globals) = cx.try_global::<crate::AppGlobals>() {
        *globals.tray_menu_window.lock() = None;
    }
}

/// Close the tray menu after another window takes the foreground.
///
/// `seen_foreground` becomes true once the popup itself is foreground. Until
/// then a short grace period covers the show/activate race; after that a menu
/// that never became foreground still closes, matching a click outside.
pub fn dismiss_if_inactive(
    cx: &mut App,
    seen_foreground: &mut bool,
    visible_since: &mut Option<std::time::Instant>,
) {
    if !hsk_win::tray_menu_visible() {
        *seen_foreground = false;
        *visible_since = None;
        return;
    }
    if visible_since.is_none() {
        *visible_since = Some(std::time::Instant::now());
    }
    if hsk_win::foreground_is_tray_menu() {
        *seen_foreground = true;
        return;
    }
    let timed_out = visible_since.is_some_and(|at| at.elapsed() >= Duration::from_millis(400));
    if *seen_foreground || timed_out {
        close_tray_menu(cx);
        *seen_foreground = false;
        *visible_since = None;
    }
}

/// Open the tray menu at the click position.
pub fn show(cx: &mut App, cursor_x: i32, cursor_y: i32) {
    let generation = TRAY_MENU_GENERATION.fetch_add(1, Ordering::Relaxed) + 1;
    close_tray_menu(cx);
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return;
    };
    let dark = globals.dark();
    let catalog = globals.catalog();
    let items = crate::native_catalog::tray_menu(&catalog);
    let exit = exit_item(&globals.project_root());
    let area = hsk_win::monitor_rect_at(cursor_x, cursor_y);
    let target_scale = hsk_win::scale_factor_at(cursor_x, cursor_y);
    let (main_w, main_h) = TrayMenuView::panel_size(&items, true);
    let placement = MenuPlacement::new(cursor_x, cursor_y, main_w, main_h, target_scale, area);
    let logical_area = placement.logical_area();
    let main = MenuRect::new(
        0.,
        0.,
        main_w.min(logical_area.width),
        main_h.min(logical_area.height),
    );
    let layout = MenuLayout::new(main);
    let host = TrayMenuView::host_bounds(&items, &catalog, placement);
    let (phys_x, phys_y, phys_w, phys_h) = placement.window_bounds(host);
    let bounds = Bounds::new(
        point(
            px(phys_x as f32 / placement.scale),
            px(phys_y as f32 / placement.scale),
        ),
        size(
            px(phys_w as f32 / placement.scale),
            px(phys_h as f32 / placement.scale),
        ),
    );
    let window_title = session_title(generation);
    let build_title = window_title.clone();
    let open = gpui_kit::open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(window_title.clone().into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            display_id: Some(DisplayId::new(hsk_win::monitor_id_at(cursor_x, cursor_y))),
            focus: false,
            show: false,
            kind: WindowKind::PopUp,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            ..Default::default()
        },
        cx,
        move |window, cx| {
            window.set_background_appearance(WindowBackgroundAppearance::Transparent);
            let view = cx.new(|cx| {
                TrayMenuView::new(
                    items,
                    exit,
                    catalog,
                    dark,
                    build_title,
                    placement,
                    layout,
                    window,
                    cx,
                )
            });
            let focus = view.read(cx).focus.clone();
            window.focus(&focus, cx);
            view
        },
    );
    cx.spawn(async move |cx| {
        let Ok((handle, view)) = open.await else {
            eprintln!("tray menu: failed to create the popup window");
            return;
        };
        let _ = cx.update(|cx| {
            if TRAY_MENU_GENERATION.load(Ordering::Relaxed) != generation {
                let _ = handle.update(cx, |_, window, _| window.remove_window());
                return;
            }
            if !hsk_win::prepare_gpui_popup(&window_title) {
                eprintln!("tray menu: failed to prepare the popup window");
                let _ = handle.update(cx, |_, window, _| window.remove_window());
                return;
            }
            let positioned = view.update(cx, |view, cx| {
                let (ok, _) = view.sync_layout();
                view.refresh_dpi();
                let (placed, _) = view.sync_layout();
                cx.notify();
                ok && placed
            });
            if !positioned {
                eprintln!("tray menu: failed to place the popup window");
                let _ = handle.update(cx, |_, window, _| window.remove_window());
                return;
            }
            let _ = handle.update(cx, |_, window, cx| {
                window.bounds_changed(cx);
            });
            let _ = hsk_win::show_gpui_window(&window_title);
            let _ = hsk_win::activate_gpui_window(&window_title);
            if let Some(globals) = cx.try_global::<crate::AppGlobals>() {
                *globals.tray_menu_window.lock() = Some(handle);
            }
            let resized = view.update(cx, |view, cx| {
                view.refresh_dpi();
                let (_, resized) = view.sync_layout();
                cx.notify();
                resized
            });
            if resized {
                TrayMenuView::flush_viewport(handle, cx);
            }
            let focus = view.read(cx).focus.clone();
            let _ = handle.update(cx, |_, window, cx| {
                window.focus(&focus, cx);
            });
        });
    })
    .detach();
}
