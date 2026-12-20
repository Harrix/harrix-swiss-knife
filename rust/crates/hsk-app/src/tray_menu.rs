//! Tray menu hosted by gpui-component `PopupMenu` (Roboto, icons, submenus).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use gpui_kit::component::h_flex;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use hsk_win::MenuItem;
use image::{Frame, RgbaImage};
use parking_lot::Mutex;
use smallvec::SmallVec;

pub const WINDOW_TITLE: &str = "Tray menu";

const ICON: f32 = 20.;
const ICON_RASTER: u32 = 40;
const CLI_MARK: &str = "ꟲᴸᴵ";

static SAVED_BACKGROUND: Mutex<Option<Hsla>> = Mutex::new(None);

type IconMap = HashMap<String, Arc<RenderImage>>;

pub struct TrayMenuView {
    menu: Entity<PopupMenu>,
    items: Vec<MenuItem>,
    icons: Arc<IconMap>,
    cursor_x: i32,
    cursor_y: i32,
    area_x: i32,
    area_y: i32,
    area_w: i32,
    area_h: i32,
    menu_anchor: Point<Pixels>,
    placed: bool,
    seen_active: bool,
    _activation: Subscription,
    _dismiss: Subscription,
}

impl TrayMenuView {
    fn new(
        items: Vec<MenuItem>,
        exit: MenuItem,
        dark: bool,
        cursor_x: i32,
        cursor_y: i32,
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
        apply_menu_font(cx);
        make_window_transparent(cx);

        let mut icons = HashMap::new();
        raster_tree(&items, &mut icons);
        raster_item(&exit, &mut icons);
        let icons = Arc::new(icons);
        let menu_items = items.clone();

        let (area_x, area_y, area_w, area_h) = hsk_win::work_area_at(cursor_x, cursor_y);
        let scale = window.scale_factor().max(0.5);
        let max_h = px((area_h as f32 / scale - 16.).max(240.));
        let menu = PopupMenu::build(window, cx, {
            let icons = icons.clone();
            move |menu, window, cx| {
                let mut menu = fill_menu(menu, &items, &icons, max_h, window, cx);
                menu = menu.separator().item(leaf_item(&exit, &icons));
                menu.max_h(max_h)
            }
        });
        let dismiss = cx.subscribe(&menu, |_, _, _: &DismissEvent, cx| {
            cx.defer(|cx| close_tray_menu(cx));
        });
        let activation = cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.seen_active = true;
            } else if this.seen_active {
                window.remove_window();
                restore_window_theme(cx);
                cx.notify();
            }
        });
        Self {
            menu,
            items: menu_items,
            icons,
            cursor_x,
            cursor_y,
            area_x,
            area_y,
            area_w,
            area_h,
            menu_anchor: point(px(0.), px(0.)),
            placed: false,
            seen_active: false,
            _activation: activation,
            _dismiss: dismiss,
        }
    }

    fn place(&mut self, window: &mut Window) {
        let _ = hsk_win::place_gpui_window(
            WINDOW_TITLE,
            self.area_x,
            self.area_y,
            self.area_w.max(1),
            self.area_h.max(1),
        );
        let scale = window.scale_factor().max(0.5);
        let local_x = ((self.cursor_x - self.area_x) as f32 / scale)
            .clamp(8., (self.area_w as f32 / scale - 8.).max(8.));
        let local_y = ((self.cursor_y - self.area_y) as f32 / scale)
            .clamp(8., (self.area_h as f32 / scale - 8.).max(8.));
        self.menu_anchor = point(px(local_x), px(local_y));
        self.placed = true;
    }
}

impl Render for TrayMenuView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.placed {
            self.place(window);
        }
        let focus = self.menu.read(cx).focus_handle(cx);
        if !focus.is_focused(window) {
            focus.focus(window, cx);
        }
        div()
            .id("tray-menu-root")
            .size_full()
            .bg(transparent_black())
            .font_family(crate::fonts::MENU_FONT_FAMILY)
            .child(
                deferred(
                    anchored()
                        .position(self.menu_anchor)
                        .anchor(Anchor::BottomLeft)
                        .snap_to_window_with_margin(px(8.))
                        .child(
                            div()
                                .relative()
                                .child(self.menu.clone())
                                .children(self.submenu_icon_overlays(window)),
                        ),
                )
                .with_priority(gpui_kit::base::POPUP_PRIORITY),
            )
    }
}

impl TrayMenuView {
    fn submenu_icon_overlays(&self, window: &Window) -> Vec<AnyElement> {
        let rem = window.rem_size();
        let row_h = rems(1.625).to_pixels(rem);
        let gap = rems(0.125).to_pixels(rem);
        let pad = px(4.);
        let icon_left = pad + rems(0.5).to_pixels(rem);
        let mut y = pad;
        let mut overlays = Vec::new();
        for item in &self.items {
            if item.separator {
                y += gap + px(6.);
                continue;
            }
            if !item.children.is_empty() && !item.icon_path.is_empty() {
                if let Some(image) = self.icons.get(&item.icon_path) {
                    let top = y + (row_h - px(ICON)) / 2.;
                    overlays.push(
                        img(image.clone())
                            .absolute()
                            .left(icon_left)
                            .top(top)
                            .w(px(ICON))
                            .h(px(ICON))
                            .object_fit(ObjectFit::Contain)
                            .into_any_element(),
                    );
                }
            }
            y += row_h + gap;
        }
        overlays
    }
}

fn fill_menu(
    mut menu: PopupMenu,
    items: &[MenuItem],
    icons: &Arc<IconMap>,
    max_h: Pixels,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    for item in items {
        if item.separator {
            menu = menu.separator();
            continue;
        }
        if !item.children.is_empty() {
            let children = item.children.clone();
            let icons = icons.clone();
            let label = submenu_label(item);
            menu = menu.submenu(label, window, cx, move |sub, window, cx| {
                fill_menu(sub.max_h(max_h), &children, &icons, max_h, window, cx)
            });
            continue;
        }
        menu = menu.item(leaf_item(item, icons));
    }
    menu
}

fn leaf_item(item: &MenuItem, icons: &Arc<IconMap>) -> PopupMenuItem {
    let id = item.id.clone();
    let title = display_title(item);
    let bold = item.bold;
    let cli = item.cli;
    let icon_path = item.icon_path.clone();
    let icon_emoji = item.icon_emoji.clone();
    let image = icons.get(&item.icon_path).cloned();
    let label = display_title(item);
    PopupMenuItem::element(move |_, _| {
        h_flex()
            .items_center()
            .gap_2()
            .child(icon_element(&icon_path, &icon_emoji, image.clone()))
            .child(
                h_flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .whitespace_nowrap()
                            .when(bold, |el| el.font_weight(FontWeight::BOLD))
                            .child(title.clone()),
                    )
                    .when(cli, |el| {
                        el.child(div().text_size(px(9.)).mb(px(6.)).child(CLI_MARK))
                    }),
            )
    })
    .accessibility_label(label)
    .on_click(move |_, _, cx| {
        if id == "OnExit" {
            cx.quit();
            return;
        }
        if id.is_empty() {
            return;
        }
        let action = id.clone();
        cx.spawn(async move |cx| {
            let _ = cx.update(|cx| crate::run_action_id(cx, &action));
        })
        .detach();
    })
}

fn submenu_label(item: &MenuItem) -> String {
    if !item.icon_path.is_empty() {
        // Reserve the same slot the overlaid SVG icon occupies.
        format!("\u{2003}\u{2002}{}", item.title)
    } else if !item.icon_emoji.is_empty() {
        format!("{}  {}", item.icon_emoji, item.title)
    } else {
        item.title.clone()
    }
}

fn display_title(item: &MenuItem) -> String {
    if item.bold {
        format!("★ {}", item.title)
    } else {
        item.title.clone()
    }
}

fn icon_element(icon_path: &str, icon_emoji: &str, image: Option<Arc<RenderImage>>) -> AnyElement {
    if !icon_path.is_empty() {
        if let Some(image) = image {
            return img(image)
                .w(px(ICON))
                .h(px(ICON))
                .object_fit(ObjectFit::Contain)
                .into_any_element();
        }
    }
    let glyph = if icon_emoji.is_empty() {
        "•"
    } else {
        icon_emoji
    };
    div()
        .w(px(ICON))
        .h(px(ICON))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(14.))
        .child(glyph.to_string())
        .into_any_element()
}

fn raster_tree(items: &[MenuItem], icons: &mut IconMap) {
    for item in items {
        raster_item(item, icons);
        if !item.children.is_empty() {
            raster_tree(&item.children, icons);
        }
    }
}

fn raster_item(item: &MenuItem, icons: &mut IconMap) {
    if item.icon_path.is_empty() || icons.contains_key(&item.icon_path) {
        return;
    }
    if let Some(image) = raster_svg(&item.icon_path) {
        icons.insert(item.icon_path.clone(), image);
    }
}

fn raster_svg(path: &str) -> Option<Arc<RenderImage>> {
    let data = std::fs::read(path).ok()?;
    let (w, h, rgba) = hsk_win::svg_bytes_to_rgba_scaled(&data, ICON_RASTER, 1.0)?;
    rgba_to_render_image(w, h, rgba)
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

fn apply_menu_font(cx: &mut App) {
    Theme::update(cx, |theme| {
        theme.font_family = crate::fonts::MENU_FONT_FAMILY.into();
    });
}

fn make_window_transparent(cx: &mut App) {
    let mut saved = SAVED_BACKGROUND.lock();
    if saved.is_none() {
        *saved = Some(cx.theme().background);
    }
    Theme::update(cx, |theme| {
        theme.background = transparent_black();
    });
}

fn restore_window_theme(cx: &mut App) {
    if let Some(background) = SAVED_BACKGROUND.lock().take() {
        Theme::update(cx, |theme| {
            theme.background = background;
        });
    }
    crate::fonts::apply_ui_font(cx);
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
    restore_window_theme(cx);
}

/// Open the tray menu at the click position.
pub fn show(cx: &mut App, cursor_x: i32, cursor_y: i32) {
    close_tray_menu(cx);
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return;
    };
    let dark = globals.dark();
    let items = crate::native_catalog::tray_menu(&globals.catalog());
    let exit = exit_item(&globals.project_root());
    let (area_x, area_y, area_w, area_h) = hsk_win::work_area_at(cursor_x, cursor_y);
    let bounds = Bounds::new(
        point(px(area_x as f32), px(area_y as f32)),
        size(px(area_w as f32), px(area_h as f32)),
    );
    let open = gpui_kit::open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(WINDOW_TITLE.into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            focus: true,
            show: true,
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
            let view =
                cx.new(|cx| TrayMenuView::new(items, exit, dark, cursor_x, cursor_y, window, cx));
            let focus = view.read(cx).menu.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
            view
        },
    );
    cx.spawn(async move |cx| {
        if let Ok((handle, _)) = open.await {
            let _ = cx.update(|cx| {
                if let Some(globals) = cx.try_global::<crate::AppGlobals>() {
                    *globals.tray_menu_window.lock() = Some(handle);
                }
                let _ = hsk_win::activate_gpui_window(WINDOW_TITLE);
            });
        }
    })
    .detach();
}
