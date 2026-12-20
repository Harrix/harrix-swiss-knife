//! Custom tray menu that mirrors the Python Fluent `QMenu` (Roboto, icons, hover).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use hsk_win::MenuItem;
use image::{Frame, RgbaImage};
use smallvec::SmallVec;

pub const WINDOW_TITLE: &str = "Tray menu";

const ROW_H: f32 = 32.;
const SEP_H: f32 = 9.;
const PAD: f32 = 4.;
const ICON: f32 = 20.;
const ICON_RASTER: u32 = 40;
const MIN_W: f32 = 220.;
const CHEVRON_W: f32 = 18.;
const FONT_PX: f32 = 13.;
const CLI_PX: f32 = 9.;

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
            Self {
                bg: rgb(0x282828).into(),
                stroke: rgba_u32(0x19ffffff).into(),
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

pub struct TrayMenuView {
    items: Vec<MenuItem>,
    exit: MenuItem,
    dark: bool,
    cursor_x: i32,
    cursor_y: i32,
    open_submenu: Option<usize>,
    icons: HashMap<String, Arc<RenderImage>>,
    focus: FocusHandle,
    placed: bool,
    seen_active: bool,
    _activation: Subscription,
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
        let mut icons = HashMap::new();
        raster_tree(&items, &mut icons);
        raster_item(&exit, &mut icons);
        let activation = cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.seen_active = true;
            } else if this.seen_active {
                window.remove_window();
                cx.notify();
            }
        });
        Self {
            items,
            exit,
            dark,
            cursor_x,
            cursor_y,
            open_submenu: None,
            icons,
            focus: cx.focus_handle(),
            placed: false,
            seen_active: false,
            _activation: activation,
        }
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn panel_size(items: &[MenuItem], extra_exit: bool) -> (f32, f32) {
        let mut height = PAD * 2.;
        let mut chars = 8usize;
        for item in items {
            if item.separator {
                height += SEP_H;
            } else {
                height += ROW_H;
                chars = chars.max(label_chars(item));
            }
        }
        if extra_exit {
            height += SEP_H + ROW_H;
            chars = chars.max(4);
        }
        let width = (chars as f32 * 8.0 + 104.).clamp(MIN_W, 520.);
        (width, height)
    }

    fn submenu_offset(items: &[MenuItem], index: usize) -> f32 {
        let mut y = PAD;
        for (ix, item) in items.iter().enumerate() {
            if ix == index {
                return y;
            }
            y += if item.separator { SEP_H } else { ROW_H };
        }
        y
    }

    fn layout(&self) -> (f32, f32, f32, f32) {
        let (main_w, main_h) = Self::panel_size(&self.items, true);
        let mut width = main_w;
        let mut height = main_h;
        let mut sub_top = 0.;
        if let Some(index) = self.open_submenu {
            if let Some(item) = self.items.get(index) {
                let (sub_w, sub_h) = Self::panel_size(&item.children, false);
                width += sub_w + 2.;
                sub_top = Self::submenu_offset(&self.items, index);
                height = height.max(sub_top + sub_h);
            }
        }
        (width, height, main_w, sub_top)
    }

    fn place(&mut self, window: &mut Window) {
        let scale = window.scale_factor().max(0.5);
        let (logical_w, logical_h, main_w, _) = self.layout();
        let (area_x, area_y, area_w, area_h) = hsk_win::work_area_at(self.cursor_x, self.cursor_y);
        let phys_w = (logical_w * scale).round() as i32;
        let phys_h = (logical_h.min((area_h as f32) / scale - 8.) * scale).round() as i32;
        let main_phys = (main_w * scale).round() as i32;
        let mut x = self.cursor_x;
        let mut y = self.cursor_y - phys_h;
        if x + phys_w > area_x + area_w {
            // Prefer keeping the main panel on-screen; submenu flips by shifting left.
            x = (self.cursor_x - main_phys).max(area_x);
            if x + phys_w > area_x + area_w {
                x = area_x + area_w - phys_w;
            }
        }
        if x < area_x {
            x = area_x;
        }
        if y < area_y {
            y = self.cursor_y.min(area_y + area_h - phys_h);
        }
        if y + phys_h > area_y + area_h {
            y = area_y + area_h - phys_h;
        }
        let _ = hsk_win::place_gpui_window(WINDOW_TITLE, x, y, phys_w.max(1), phys_h.max(1));
        self.placed = true;
    }

    fn activate_leaf(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        window.remove_window();
        if id == "OnExit" {
            cx.quit();
            return;
        }
        cx.spawn(async move |_, cx| {
            let _ = cx.update(|cx| crate::run_action_id(cx, &id));
        })
        .detach();
    }

    fn icon_el(&self, item: &MenuItem) -> AnyElement {
        if !item.icon_path.is_empty() {
            if let Some(image) = self.icons.get(&item.icon_path) {
                return img(image.clone())
                    .w(px(ICON))
                    .h(px(ICON))
                    .object_fit(ObjectFit::Contain)
                    .into_any_element();
            }
        }
        let glyph = if item.icon_emoji.is_empty() {
            "•"
        } else {
            item.icon_emoji.as_str()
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

    fn row(
        &self,
        id: SharedString,
        item: &MenuItem,
        submenu: bool,
        hovered: bool,
        palette: Palette,
        cx: &mut Context<Self>,
        on_hover: impl Fn(&mut Self, bool, &mut Context<Self>) + 'static,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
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
            .w_full()
            .px(px(6.))
            .rounded(px(4.))
            .flex()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .when(hovered, |el| el.bg(palette.hover))
            .hover(|style| style.bg(palette.hover))
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                on_hover(this, *hovered, cx);
            }))
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
            }))
            .child(self.icon_el(item))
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
                                .child("CLI"),
                        )
                    }),
            )
            .when(submenu, |el| {
                el.child(
                    div()
                        .w(px(CHEVRON_W))
                        .flex()
                        .justify_end()
                        .text_color(palette.muted)
                        .child(
                            Icon::new(IconName::ChevronRight)
                                .with_size(px(14.))
                                .text_color(palette.text),
                        ),
                )
            })
            .into_any_element()
    }

    fn separator(palette: Palette) -> AnyElement {
        div()
            .h(px(SEP_H))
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
        let mut col = div()
            .id(SharedString::from(format!("{prefix}-scroll")))
            .w_full()
            .max_h(px(max_h))
            .overflow_y_scroll()
            .p(px(PAD))
            .flex()
            .flex_col();
        for (index, item) in items.iter().enumerate() {
            if item.separator {
                col = col.child(Self::separator(palette));
                continue;
            }
            let hovered = main && self.open_submenu == Some(index);
            let is_submenu = !item.children.is_empty();
            let leaf_id = item.id.clone();
            col = col.child(self.row(
                SharedString::from(format!("{prefix}-{index}")),
                item,
                is_submenu,
                hovered,
                palette,
                cx,
                move |this, hovered, cx| {
                    if !main {
                        return;
                    }
                    if hovered {
                        let next = if is_submenu { Some(index) } else { None };
                        if this.open_submenu != next {
                            this.open_submenu = next;
                            this.placed = false;
                            cx.notify();
                        }
                    }
                },
                move |this, window, cx| {
                    if is_submenu {
                        this.open_submenu = Some(index);
                        this.placed = false;
                        cx.notify();
                    } else if !leaf_id.is_empty() {
                        this.activate_leaf(leaf_id.clone(), window, cx);
                    }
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
                |this, hovered, cx| {
                    if hovered && this.open_submenu.is_some() {
                        this.open_submenu = None;
                        this.placed = false;
                        cx.notify();
                    }
                },
                |this, window, cx| {
                    this.activate_leaf("OnExit".into(), window, cx);
                },
            ));
        }
        div()
            .w(px(width))
            .bg(palette.bg)
            .border_1()
            .border_color(palette.stroke)
            .rounded(px(8.))
            .overflow_hidden()
            .shadow_lg()
            .child(col)
            .into_any_element()
    }
}

impl Render for TrayMenuView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.placed {
            self.place(window);
        }
        let palette = self.palette();
        let (width, height, main_w, sub_top) = self.layout();
        let max_h = height;
        let submenu = self.open_submenu.and_then(|index| {
            self.items.get(index).map(|item| {
                let (sub_w, _) = Self::panel_size(&item.children, false);
                (item.children.clone(), sub_w)
            })
        });
        div()
            .id("tray-menu-root")
            .track_focus(&self.focus)
            .size_full()
            .font_family(crate::fonts::MENU_FONT_FAMILY)
            .text_color(palette.text)
            .on_key_down(cx.listener(|_, event: &KeyDownEvent, window, _| {
                if event.keystroke.key == "escape" {
                    window.remove_window();
                }
            }))
            .child(
                div()
                    .w(px(width))
                    .h(px(height))
                    .relative()
                    .child(self.panel(&self.items, main_w, max_h, palette, "main", true, cx))
                    .when_some(submenu, |el, (children, sub_w)| {
                        el.child(
                            div()
                                .absolute()
                                .left(px(main_w + 2.))
                                .top(px(sub_top))
                                .child(
                                    self.panel(&children, sub_w, max_h, palette, "sub", false, cx),
                                ),
                        )
                    }),
            )
    }
}

fn label_chars(item: &MenuItem) -> usize {
    let mut n = item.title.chars().count();
    if item.bold {
        n += 2;
    }
    if item.cli {
        n += 4;
    }
    if !item.children.is_empty() {
        n += 2;
    }
    n
}

fn raster_tree(items: &[MenuItem], icons: &mut HashMap<String, Arc<RenderImage>>) {
    for item in items {
        raster_item(item, icons);
        if !item.children.is_empty() {
            raster_tree(&item.children, icons);
        }
    }
}

fn raster_item(item: &MenuItem, icons: &mut HashMap<String, Arc<RenderImage>>) {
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

/// Open the custom tray menu at the click position.
pub fn show(cx: &mut App, cursor_x: i32, cursor_y: i32) {
    let previous = cx
        .try_global::<crate::AppGlobals>()
        .and_then(|globals| globals.tray_menu_window.lock().clone());
    if let Some(handle) = previous {
        let _ = handle.update(cx, |_, window, _| {
            window.remove_window();
        });
    }
    if let Some(globals) = cx.try_global::<crate::AppGlobals>() {
        *globals.tray_menu_window.lock() = None;
    }
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return;
    };
    let dark = globals.dark();
    let items = crate::native_catalog::tray_menu(&globals.catalog());
    let exit = exit_item(&globals.project_root());
    let (main_w, main_h) = TrayMenuView::panel_size(&items, true);
    let bounds = Bounds::new(
        point(px(cursor_x as f32), px((cursor_y as f32 - main_h).max(0.))),
        size(px(main_w), px(main_h)),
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
            let focus = view.read(cx).focus.clone();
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
