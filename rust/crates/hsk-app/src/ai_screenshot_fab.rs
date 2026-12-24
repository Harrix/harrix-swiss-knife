//! Always-on-top floating screenshot FABs for Finance and Food Add with AI.
//!
//! Matches Python `apps/common/ai_screenshot_fab.py`: a 48px camera control that
//! stays visible when the tracker is minimized, stacks with captions when both
//! apps are open, and can be dragged or hidden from the context menu.

use std::path::{Path, PathBuf};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use serde_json::{json, Value};

use crate::finance::FinanceView;
use crate::food::FoodView;
use crate::identity_menu::{div, v_flex};

const FAB_SIZE: f32 = 48.;
const EDGE_MARGIN: i32 = 20;
const DRAG_THRESHOLD: i32 = 5;
const STACK_GAP: i32 = 12;
const LABELED_H_PAD: i32 = 12;
const MENU_W: i32 = 220;
const MENU_ROW_H: i32 = 28;
const MENU_H: i32 = MENU_ROW_H * 2 + 8;

const FINANCE_TITLE: &str = "Finance AI screenshot";
const FOOD_TITLE: &str = "Food AI screenshot";

/// Which tracker owns a floating screenshot button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FabApp {
    /// Finance tracker FAB.
    Finance,
    /// Food tracker FAB.
    Food,
}

impl FabApp {
    fn caption(self) -> &'static str {
        match self {
            Self::Finance => "Finance",
            Self::Food => "Food",
        }
    }

    fn window_title(self) -> &'static str {
        match self {
            Self::Finance => FINANCE_TITLE,
            Self::Food => FOOD_TITLE,
        }
    }

    fn tracker_title(self) -> &'static str {
        match self {
            Self::Finance => crate::finance::WINDOW_TITLE,
            Self::Food => crate::food::WINDOW_TITLE,
        }
    }

    fn enabled_key(self) -> &'static str {
        match self {
            Self::Finance => "finance_ai_screenshot_fab_enabled",
            Self::Food => "food_ai_screenshot_fab_enabled",
        }
    }

    fn pos_key(self) -> &'static str {
        match self {
            Self::Finance => "finance_ai_screenshot_fab_pos_v1",
            Self::Food => "food_ai_screenshot_fab_pos_v1",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Finance => 0,
            Self::Food => 1,
        }
    }
}

struct FabSlot {
    handle: Option<AnyWindowHandle>,
    view: Option<Entity<FabView>>,
    wanted: bool,
    labeled: bool,
    opening: bool,
}

struct FabHub {
    root: PathBuf,
    finance: Option<Entity<FinanceView>>,
    food: Option<Entity<FoodView>>,
    finance_page_ok: bool,
    food_page_ok: bool,
    slots: [FabSlot; 2],
}

impl Global for FabHub {}

struct FabView {
    app: FabApp,
    labeled: bool,
    menu_open: bool,
    drag_active: bool,
    drag_moved: bool,
    press: Option<(i32, i32)>,
    origin: Option<(i32, i32)>,
}

/// Remember the Finance view so a FAB click can start Add with AI.
pub fn attach_finance(view: Entity<FinanceView>, cx: &mut App) {
    ensure_hub(cx);
    cx.global_mut::<FabHub>().finance = Some(view);
    sync(cx);
}

/// Remember the Food view so a FAB click can start Add with AI.
pub fn attach_food(view: Entity<FoodView>, cx: &mut App) {
    ensure_hub(cx);
    cx.global_mut::<FabHub>().food = Some(view);
    sync(cx);
}

/// Update Finance FAB visibility from the current tab.
pub fn set_finance_page(cx: &mut App, transactions: bool) {
    ensure_hub(cx);
    if cx.global::<FabHub>().finance_page_ok == transactions {
        sync_if_visibility_changed(cx);
        return;
    }
    cx.global_mut::<FabHub>().finance_page_ok = transactions;
    sync(cx);
}

/// Update Food FAB visibility from the current tab.
pub fn set_food_page(cx: &mut App, food_tab: bool) {
    ensure_hub(cx);
    if cx.global::<FabHub>().food_page_ok == food_tab {
        sync_if_visibility_changed(cx);
        return;
    }
    cx.global_mut::<FabHub>().food_page_ok = food_tab;
    sync(cx);
}

/// Hide a tracker FAB when that window is closed.
pub fn hide_app(cx: &mut App, app: FabApp) {
    ensure_hub(cx);
    set_wanted(cx, app, false);
    refresh_overlap(cx);
}

/// Re-evaluate both FABs after a tracker window is shown again.
pub fn sync(cx: &mut App) {
    ensure_hub(cx);
    for app in [FabApp::Finance, FabApp::Food] {
        set_wanted(cx, app, should_show(cx, app));
    }
    refresh_overlap(cx);
}

fn sync_if_visibility_changed(cx: &mut App) {
    let finance = should_show(cx, FabApp::Finance);
    let food = should_show(cx, FabApp::Food);
    let hub = cx.global::<FabHub>();
    if hub.slots[0].wanted != finance || hub.slots[1].wanted != food {
        sync(cx);
    }
}

fn ensure_hub(cx: &mut App) {
    if cx.try_global::<FabHub>().is_some() {
        return;
    }
    let root = cx
        .try_global::<crate::AppGlobals>()
        .map(|globals| globals.project_root())
        .unwrap_or_default();
    cx.set_global(FabHub {
        root,
        finance: None,
        food: None,
        finance_page_ok: true,
        food_page_ok: true,
        slots: [
            FabSlot {
                handle: None,
                view: None,
                wanted: false,
                labeled: false,
                opening: false,
            },
            FabSlot {
                handle: None,
                view: None,
                wanted: false,
                labeled: false,
                opening: false,
            },
        ],
    });
}

fn should_show(cx: &App, app: FabApp) -> bool {
    let Some(hub) = cx.try_global::<FabHub>() else {
        return false;
    };
    if !load_enabled(&hub.root, app) {
        return false;
    }
    if hsk_win::gpui_window_minimized(app.tracker_title()) {
        return hub.slots[app.index()].wanted;
    }
    if !hsk_win::gpui_window_visible(app.tracker_title()) {
        return false;
    }
    match app {
        FabApp::Finance => hub.finance_page_ok && hub.finance.is_some(),
        FabApp::Food => hub.food_page_ok && hub.food.is_some(),
    }
}

fn set_wanted(cx: &mut App, app: FabApp, wanted: bool) {
    let already = cx.global::<FabHub>().slots[app.index()].wanted;
    let opening = cx.global::<FabHub>().slots[app.index()].opening;
    if wanted {
        if opening {
            cx.global_mut::<FabHub>().slots[app.index()].wanted = true;
            return;
        }
        if cx.global::<FabHub>().slots[app.index()].handle.is_some() {
            cx.global_mut::<FabHub>().slots[app.index()].wanted = true;
            let _ = hsk_win::show_gpui_window(app.window_title());
            raise_fab(app, menu_open(cx, app));
            return;
        }
        show_fab(cx, app);
    } else if already || opening || cx.global::<FabHub>().slots[app.index()].handle.is_some() {
        hide_fab(cx, app);
    }
}

fn menu_open(cx: &App, app: FabApp) -> bool {
    cx.try_global::<FabHub>()
        .and_then(|hub| hub.slots[app.index()].view.as_ref())
        .is_some_and(|view| view.read(cx).menu_open)
}

fn show_fab(cx: &mut App, app: FabApp) {
    if cx.global::<FabHub>().slots[app.index()].opening {
        return;
    }
    if cx.global::<FabHub>().slots[app.index()].handle.is_some() {
        let _ = hsk_win::show_gpui_window(app.window_title());
        cx.global_mut::<FabHub>().slots[app.index()].wanted = true;
        place_single(cx, app, false);
        raise_fab(app, false);
        return;
    }
    {
        let slot = &mut cx.global_mut::<FabHub>().slots[app.index()];
        slot.opening = true;
        slot.wanted = true;
    }
    let width = fab_width(app, false);
    let (x, y) = default_or_saved_pos(cx, app, width);
    let scale = hsk_win::scale_factor_at(x, y).max(0.5);
    let bounds = Bounds::new(
        point(px(x as f32 / scale), px(y as f32 / scale)),
        size(px(FAB_SIZE / scale), px(FAB_SIZE / scale)),
    );
    let open = gpui_kit::open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(app.window_title().into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            display_id: Some(DisplayId::new(hsk_win::monitor_id_at(x, y))),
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
            crate::fonts::apply_ui_font(cx);
            window.set_background_appearance(WindowBackgroundAppearance::Transparent);
            cx.new(|_| FabView {
                app,
                labeled: false,
                menu_open: false,
                drag_active: false,
                drag_moved: false,
                press: None,
                origin: None,
            })
        },
    );
    cx.spawn(async move |cx| {
        if let Ok((handle, view)) = open.await {
            let _ = cx.update(|cx| {
                ensure_hub(cx);
                let still_wanted = should_show(cx, app);
                {
                    let slot = &mut cx.global_mut::<FabHub>().slots[app.index()];
                    slot.handle = Some(handle);
                    slot.view = Some(view);
                    slot.opening = false;
                    slot.wanted = still_wanted;
                }
                let _ = hsk_win::prepare_gpui_fab_window(app.window_title());
                if still_wanted {
                    place_single(cx, app, false);
                    raise_fab(app, false);
                    refresh_overlap(cx);
                } else {
                    hide_fab(cx, app);
                }
            });
        }
    })
    .detach();
}

fn hide_fab(cx: &mut App, app: FabApp) {
    let _ = hsk_win::hide_gpui_window(app.window_title());
    let slot = &mut cx.global_mut::<FabHub>().slots[app.index()];
    slot.wanted = false;
    slot.labeled = false;
    slot.opening = false;
    if let Some(view) = slot.view.clone() {
        view.update(cx, |fab, cx| {
            fab.labeled = false;
            fab.menu_open = false;
            cx.notify();
        });
    }
}

fn refresh_overlap(cx: &mut App) {
    if dragging(cx) {
        return;
    }
    let visible: Vec<FabApp> = [FabApp::Finance, FabApp::Food]
        .into_iter()
        .filter(|app| cx.global::<FabHub>().slots[app.index()].wanted)
        .collect();
    let labeled = visible.len() > 1;
    for (index, app) in visible.iter().copied().enumerate() {
        apply_overlap(cx, app, labeled, index, visible.len());
    }
}

fn dragging(cx: &App) -> bool {
    [FabApp::Finance, FabApp::Food].into_iter().any(|app| {
        cx.try_global::<FabHub>()
            .and_then(|hub| hub.slots[app.index()].view.as_ref())
            .is_some_and(|view| view.read(cx).drag_active)
    })
}

fn apply_overlap(cx: &mut App, app: FabApp, labeled: bool, stack_index: usize, stack_count: usize) {
    let Some(view) = cx.global::<FabHub>().slots[app.index()].view.clone() else {
        return;
    };
    let was_labeled = view.read(cx).labeled;
    view.update(cx, |fab, cx| {
        fab.labeled = labeled;
        cx.notify();
    });
    cx.global_mut::<FabHub>().slots[app.index()].labeled = labeled;
    let width = fab_width(app, labeled);
    if labeled && stack_count > 1 {
        place_in_stack(app, width, stack_index, stack_count);
    } else if was_labeled && !labeled {
        place_single(cx, app, false);
    } else {
        raise_fab(app, view.read(cx).menu_open);
    }
    clip_fab(app, labeled, view.read(cx).menu_open);
}

fn fab_width(app: FabApp, labeled: bool) -> i32 {
    if !labeled {
        return FAB_SIZE as i32;
    }
    let text = match app {
        FabApp::Finance => 52,
        FabApp::Food => 34,
    };
    (FAB_SIZE as i32 + text + LABELED_H_PAD * 2).max(FAB_SIZE as i32)
}

fn place_single(cx: &App, app: FabApp, use_default: bool) {
    let labeled = cx.global::<FabHub>().slots[app.index()].labeled;
    let width = fab_width(app, labeled);
    let (mut x, y) = if use_default {
        default_pos_for(app, width)
    } else {
        default_or_saved_pos(cx, app, FAB_SIZE as i32)
    };
    if labeled && width != FAB_SIZE as i32 {
        x -= width - FAB_SIZE as i32;
        let (ax, ay, aw, ah) = work_area_for_point(x, y);
        let (cx_x, cy) = clamp_pos(x, y, width, FAB_SIZE as i32, ax, ay, aw, ah);
        x = cx_x;
        let _ = cy;
    }
    let menu = menu_open(cx, app);
    let height = window_height(menu);
    let _ = hsk_win::place_gpui_topmost_window(
        app.window_title(),
        x,
        y,
        width.max(menu_width(menu)),
        height,
    );
    clip_fab(app, labeled, menu);
}

fn place_in_stack(app: FabApp, width: i32, stack_index: usize, stack_count: usize) {
    let (ax, ay, aw, ah) = work_area_for_app(app);
    let total = stack_count as i32 * FAB_SIZE as i32 + (stack_count as i32 - 1) * STACK_GAP;
    let left = ax + aw - width - EDGE_MARGIN;
    let top = ay + ah / 2 - total / 2 + stack_index as i32 * (FAB_SIZE as i32 + STACK_GAP);
    let (x, y) = clamp_pos(left, top, width, FAB_SIZE as i32, ax, ay, aw, ah);
    let _ = hsk_win::place_gpui_topmost_window(app.window_title(), x, y, width, FAB_SIZE as i32);
    clip_fab(app, true, false);
}

fn raise_fab(app: FabApp, menu: bool) {
    if let Some((x, y, w, h)) = hsk_win::gpui_window_rect(app.window_title()) {
        let height = if menu {
            window_height(true)
        } else {
            h.min(FAB_SIZE as i32).max(1)
        };
        let width = if menu { w.max(MENU_W) } else { w };
        let _ = hsk_win::place_gpui_topmost_window(app.window_title(), x, y, width, height);
    }
}

fn window_height(menu: bool) -> i32 {
    if menu {
        FAB_SIZE as i32 + MENU_H
    } else {
        FAB_SIZE as i32
    }
}

fn menu_width(menu: bool) -> i32 {
    if menu {
        MENU_W
    } else {
        FAB_SIZE as i32
    }
}

fn clip_fab(app: FabApp, labeled: bool, menu: bool) {
    let width = fab_width(app, labeled);
    let radius = (FAB_SIZE as i32) / 2;
    if menu {
        let menu_w = width.max(MENU_W);
        let _ = hsk_win::set_gpui_popup_regions(
            app.window_title(),
            &[
                (0, 0, width, FAB_SIZE as i32, radius),
                (0, FAB_SIZE as i32, menu_w, FAB_SIZE as i32 + MENU_H, 8),
            ],
        );
    } else {
        let _ = hsk_win::set_gpui_popup_regions(
            app.window_title(),
            &[(0, 0, width, FAB_SIZE as i32, radius)],
        );
    }
}

fn default_or_saved_pos(cx: &App, app: FabApp, width: i32) -> (i32, i32) {
    let Some(hub) = cx.try_global::<FabHub>() else {
        return default_pos_for(app, width);
    };
    if let Some((left, top)) = load_pos(&hub.root, app) {
        let (ax, ay, aw, ah) = work_area_for_point(left, top);
        return clamp_pos(left, top, width, FAB_SIZE as i32, ax, ay, aw, ah);
    }
    default_pos_for(app, width)
}

fn default_pos_for(app: FabApp, width: i32) -> (i32, i32) {
    let (ax, ay, aw, ah) = work_area_for_app(app);
    let left = ax + aw - width - EDGE_MARGIN;
    let top = ay + ah / 2 - (FAB_SIZE as i32) / 2;
    clamp_pos(left, top, width, FAB_SIZE as i32, ax, ay, aw, ah)
}

fn work_area_for_app(app: FabApp) -> (i32, i32, i32, i32) {
    if let Some((x, y, w, h)) = hsk_win::gpui_window_rect(app.window_title()) {
        return hsk_win::work_area_at(x + w / 2, y + h / 2);
    }
    let (cx, cy) = hsk_win::cursor_pos().unwrap_or((100, 100));
    hsk_win::work_area_at(cx, cy)
}

fn work_area_for_point(x: i32, y: i32) -> (i32, i32, i32, i32) {
    hsk_win::work_area_at(x, y)
}

fn clamp_pos(
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    ax: i32,
    ay: i32,
    aw: i32,
    ah: i32,
) -> (i32, i32) {
    let max_left = (ax + aw - width).max(ax);
    let max_top = (ay + ah - height).max(ay);
    (left.clamp(ax, max_left), top.clamp(ay, max_top))
}

fn load_enabled(root: &Path, app: FabApp) -> bool {
    let path = root.join("config").join("config.json");
    harrix_rslib::dev::config_load(&path, false, false)
        .ok()
        .and_then(|value| value.get(app.enabled_key()).and_then(Value::as_bool))
        .unwrap_or(true)
}

fn save_enabled(root: &Path, app: FabApp, enabled: bool) {
    let path = root.join("config").join("config.json");
    let _ = harrix_rslib::dev::config_update_value(app.enabled_key(), json!(enabled), &path, false);
}

fn load_pos(root: &Path, app: FabApp) -> Option<(i32, i32)> {
    let path = root.join("config").join("config.json");
    let value = harrix_rslib::dev::config_load(&path, true, false).ok()?;
    let raw = value.get(app.pos_key())?.as_array()?;
    if raw.len() != 2 {
        return None;
    }
    let left = json_coord(&raw[0])?;
    let top = json_coord(&raw[1])?;
    if left < 0 || top < 0 {
        return None;
    }
    Some((left, top))
}

fn json_coord(value: &Value) -> Option<i32> {
    if let Some(n) = value.as_i64() {
        return Some(n as i32);
    }
    value.as_f64().map(|n| n as i32)
}

fn save_pos(root: &Path, app: FabApp, left: i32, top: i32) {
    let path = root.join("config").join("config.json");
    let _ = harrix_rslib::dev::config_update_value(app.pos_key(), json!([left, top]), &path, true);
}

fn clear_pos(root: &Path, app: FabApp) {
    let path = root.join("config").join("config.json");
    let _ = harrix_rslib::dev::config_update_value(app.pos_key(), json!([-1, -1]), &path, true);
}

fn start_capture(cx: &mut App, app: FabApp) {
    let finance = cx
        .try_global::<FabHub>()
        .and_then(|hub| hub.finance.clone());
    let food = cx.try_global::<FabHub>().and_then(|hub| hub.food.clone());
    let hidden = conceal_for_capture();
    crate::screenshot::capture_image(cx, move |cx, png| {
        restore_after_capture(&hidden);
        sync(cx);
        let Some(bytes) = png else {
            return;
        };
        match app {
            FabApp::Finance => {
                if let Some(view) = finance.clone() {
                    view.update(cx, |this, cx| {
                        this.add_with_ai_images(cx, vec![(bytes, "image/png".into())]);
                    });
                }
            }
            FabApp::Food => {
                if let Some(view) = food.clone() {
                    view.update(cx, |this, cx| {
                        this.add_food_with_ai_images(cx, vec![(bytes, "image/png".into())]);
                    });
                }
            }
        }
    });
}

fn conceal_for_capture() -> Vec<&'static str> {
    let mut hidden = Vec::new();
    for title in [
        crate::finance::WINDOW_TITLE,
        crate::food::WINDOW_TITLE,
        FINANCE_TITLE,
        FOOD_TITLE,
    ] {
        if hsk_win::gpui_window_visible(title) && !hsk_win::gpui_window_minimized(title) {
            let _ = hsk_win::hide_gpui_window(title);
            hidden.push(title);
        }
    }
    hidden
}

fn restore_after_capture(hidden: &[&'static str]) {
    for title in hidden {
        let _ = hsk_win::show_gpui_window(title);
        // App windows must not stay TOPMOST after capture hide/show; only FABs do.
        if *title == crate::finance::WINDOW_TITLE || *title == crate::food::WINDOW_TITLE {
            let _ = hsk_win::clear_gpui_window_topmost(title);
        }
    }
}

impl Render for FabView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(_window, cx);
        crate::identity_menu::attach(_window, cx, content)
    }
}

impl FabView {
    fn render_identity_content(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let labeled = self.labeled;
        let width = fab_width(self.app, labeled);
        let height = window_height(self.menu_open);
        let caption = self.app.caption();
        let enabled = cx
            .try_global::<FabHub>()
            .map(|hub| load_enabled(&hub.root, self.app))
            .unwrap_or(true);
        let menu_w = width.max(MENU_W);
        v_flex()
            .w(px(if self.menu_open { menu_w } else { width } as f32))
            .h(px(height as f32))
            .on_mouse_move(cx.listener(|this, _event: &MouseMoveEvent, _, cx| {
                this.continue_drag(cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.finish_press(cx);
                }),
            )
            .child(
                div()
                    .id("fab-button")
                    .w(px(width as f32))
                    .h(px(FAB_SIZE))
                    .rounded(px(FAB_SIZE / 2.))
                    .bg(rgb(0xFF_FF_FF))
                    .border_1()
                    .border_color(rgb(0xDB_DB_DB))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .px(px(if labeled { LABELED_H_PAD as f32 } else { 0. }))
                    .cursor_pointer()
                    .hover(|el| el.bg(rgb(0xF3_F7_FB)))
                    .tooltip(crate::tooltip::hover(format!(
                        "Capture screen region for {} Add with AI · drag to move",
                        caption
                    )))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _event: &MouseDownEvent, _, cx| {
                            this.menu_open = false;
                            this.drag_active = true;
                            this.drag_moved = false;
                            this.press = hsk_win::cursor_pos();
                            this.origin = hsk_win::gpui_window_rect(this.app.window_title())
                                .map(|(x, y, _, _)| (x, y));
                            cx.notify();
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, _, _, cx| {
                            this.menu_open = !this.menu_open;
                            resize_for_menu(this.app, this.labeled, this.menu_open);
                            cx.notify();
                        }),
                    )
                    .child(
                        Icon::new(LucideIcon::Camera)
                            .with_size(px(24.))
                            .text_color(rgb(0x1A_1A_1A)),
                    )
                    .when(labeled, |el| {
                        el.child(div().text_sm().text_color(rgb(0x1A_1A_1A)).child(caption))
                    }),
            )
            .when(self.menu_open, |el| {
                el.child(
                    v_flex()
                        .id("fab-menu")
                        .w(px(menu_w as f32))
                        .bg(rgb(0xFF_FF_FF))
                        .border_1()
                        .border_color(rgb(0xDB_DB_DB))
                        .rounded_md()
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                            this.menu_open = false;
                            resize_for_menu(this.app, this.labeled, false);
                            cx.notify();
                        }))
                        .child(menu_row(
                            "fab-show",
                            if enabled {
                                "Hide floating screenshot button"
                            } else {
                                "Show floating screenshot button"
                            },
                            cx.listener(|this, _, _, cx| {
                                toggle_enabled(cx, this.app);
                                this.menu_open = false;
                                cx.notify();
                            }),
                        ))
                        .child(menu_row(
                            "fab-reset",
                            "Restore default position",
                            cx.listener(|this, _, _, cx| {
                                restore_default(cx, this.app);
                                this.menu_open = false;
                                cx.notify();
                            }),
                        )),
                )
            })
    }
}

impl FabView {
    fn continue_drag(&mut self, cx: &mut Context<Self>) {
        if !self.drag_active {
            return;
        }
        let Some((px0, py0)) = self.press else {
            return;
        };
        let Some((ox, oy)) = self.origin else {
            return;
        };
        let Some((x, y)) = hsk_win::cursor_pos() else {
            return;
        };
        if !self.drag_moved && (x - px0).abs() < DRAG_THRESHOLD && (y - py0).abs() < DRAG_THRESHOLD
        {
            return;
        }
        self.drag_moved = true;
        let width = fab_width(self.app, self.labeled);
        let _ = hsk_win::place_gpui_topmost_window(
            self.app.window_title(),
            ox + (x - px0),
            oy + (y - py0),
            width,
            FAB_SIZE as i32,
        );
        // A layered move can keep the previous desktop pixels until the next paint.
        let _ = hsk_win::redraw_gpui_window(self.app.window_title());
        cx.notify();
    }

    fn finish_press(&mut self, cx: &mut Context<Self>) {
        if !self.drag_active {
            return;
        }
        let moved = self.drag_moved;
        self.drag_active = false;
        self.drag_moved = false;
        if moved {
            finish_drag(cx, self.app, self.labeled);
        } else {
            let app = self.app;
            cx.spawn(async move |_, cx| {
                let _ = cx.update(|cx| start_capture(cx, app));
            })
            .detach();
        }
        cx.notify();
    }
}

fn menu_row(
    id: &'static str,
    label: &'static str,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(MENU_ROW_H as f32))
        .px_2()
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(|el| el.bg(rgb(0xF3_F7_FB)))
        .on_click(on_click)
        .child(div().text_sm().child(label))
}

fn resize_for_menu(app: FabApp, labeled: bool, menu: bool) {
    let width = fab_width(app, labeled).max(menu_width(menu));
    let (x, y) = hsk_win::gpui_window_rect(app.window_title())
        .map(|(x, y, _, _)| (x, y))
        .unwrap_or_else(|| default_pos_for(app, fab_width(app, labeled)));
    let _ =
        hsk_win::place_gpui_topmost_window(app.window_title(), x, y, width, window_height(menu));
    clip_fab(app, labeled, menu);
}

fn finish_drag(cx: &mut App, app: FabApp, labeled: bool) {
    let width = fab_width(app, labeled);
    let Some((x, y, _, _)) = hsk_win::gpui_window_rect(app.window_title()) else {
        return;
    };
    let (ax, ay, aw, ah) = work_area_for_point(x, y);
    let (left, top) = clamp_pos(x, y, width, FAB_SIZE as i32, ax, ay, aw, ah);
    let _ =
        hsk_win::place_gpui_topmost_window(app.window_title(), left, top, width, FAB_SIZE as i32);
    let _ = hsk_win::redraw_gpui_window(app.window_title());
    clip_fab(app, labeled, false);
    if let Some(hub) = cx.try_global::<FabHub>() {
        save_pos(&hub.root, app, left, top);
    }
}

fn toggle_enabled(cx: &mut App, app: FabApp) {
    let Some(root) = cx.try_global::<FabHub>().map(|hub| hub.root.clone()) else {
        return;
    };
    let enabled = !load_enabled(&root, app);
    save_enabled(&root, app, enabled);
    sync(cx);
}

fn restore_default(cx: &mut App, app: FabApp) {
    if let Some(root) = cx.try_global::<FabHub>().map(|hub| hub.root.clone()) {
        clear_pos(&root, app);
    }
    if cx.global::<FabHub>().slots[app.index()].labeled {
        refresh_overlap(cx);
    } else {
        place_single(cx, app, true);
    }
}
