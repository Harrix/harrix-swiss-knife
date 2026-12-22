//! Fullscreen frozen-desktop overlay for region selection.

use std::sync::Arc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::Selectable as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::raster::{rgba_to_render_image, ShotImage};
use crate::identity_menu::{div, v_flex};

pub const OVERLAY_TITLE: &str = "Screenshot region";
pub const ARRANGE_TITLE: &str = "Screenshot arrange";

const SELECT: u32 = 0x0000_AEFF;

/// Result of one overlay pass.
#[derive(Clone, Debug)]
pub enum OverlayResult {
    Cancel,
    Captured(ShotImage),
    Region {
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        origin_x: i32,
        origin_y: i32,
    },
    Arrange,
    Retake {
        keep_windows: bool,
    },
}

/// Shared capture options remembered across overlay passes.
#[derive(Clone, Debug)]
pub struct OverlayOptions {
    pub clipboard_only: bool,
    pub ocr_translate: bool,
    pub keep_windows: bool,
    pub adjust: bool,
    pub guides: bool,
    pub pick_region: bool,
    pub return_image: bool,
}

pub struct OverlayView {
    canvas: ShotImage,
    origin_x: i32,
    origin_y: i32,
    image: Arc<RenderImage>,
    options: OverlayOptions,
    collapsed: bool,
    drag_start: Option<(i32, i32)>,
    selection: Option<(i32, i32, i32, i32)>,
    pub(crate) focus: FocusHandle,
    on_done: Arc<dyn Fn(OverlayResult, &mut App) + Send + Sync>,
}

impl OverlayView {
    pub fn new(
        canvas: ShotImage,
        origin_x: i32,
        origin_y: i32,
        options: OverlayOptions,
        on_done: Arc<dyn Fn(OverlayResult, &mut App) + Send + Sync>,
        cx: &mut Context<Self>,
    ) -> Self {
        let image = rgba_to_render_image(&canvas).expect("screenshot freeze");
        Self {
            canvas,
            origin_x,
            origin_y,
            image,
            options,
            collapsed: false,
            drag_start: None,
            selection: None,
            focus: cx.focus_handle(),
            on_done,
        }
    }

    fn scale_point(&self, position: Point<Pixels>, scale: f32) -> (i32, i32) {
        (
            (f32::from(position.x) * scale).round() as i32,
            (f32::from(position.y) * scale).round() as i32,
        )
    }

    fn finish(&mut self, result: OverlayResult, window: &mut Window, cx: &mut Context<Self>) {
        let done = Arc::clone(&self.on_done);
        window.remove_window();
        cx.spawn(async move |_, cx| {
            let _ = cx.update(|cx| done(result, cx));
        })
        .detach();
    }

    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((x, y, w, h)) = self.selection else {
            return;
        };
        if w < 2 || h < 2 {
            return;
        }
        if self.options.pick_region {
            self.finish(
                OverlayResult::Region {
                    x,
                    y,
                    w,
                    h,
                    origin_x: self.origin_x,
                    origin_y: self.origin_y,
                },
                window,
                cx,
            );
            return;
        }
        let Some(crop) = self.canvas.crop(x, y, w, h) else {
            return;
        };
        self.finish(OverlayResult::Captured(crop), window, cx);
    }

    fn shutter_button(
        &self,
        id: &'static str,
        icon: LucideIcon,
        label: &'static str,
        tooltip: &'static str,
        checked: bool,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        let collapsed = self.collapsed;
        Button::new(id)
            .w_full()
            .icon(icon)
            .when(!collapsed, |button| button.label(label))
            .when(checked, |button| button.primary())
            .selected(checked)
            .tooltip(tooltip)
            .on_click(cx.listener(move |this, _, window, cx| {
                on_click(this, window, cx);
                cx.notify();
            }))
    }
}

impl Render for OverlayView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl OverlayView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let scale = window.scale_factor();
        let image = self.image.clone();
        let selection = self.selection;
        let guides = self.options.guides;
        let origin = (self.origin_x, self.origin_y);
        let canvas_w = self.canvas.width;
        let canvas_h = self.canvas.height;
        div()
            .id("screenshot-overlay")
            .track_focus(&self.focus)
            .size_full()
            .relative()
            .bg(rgb(0x000000))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "escape" => this.finish(OverlayResult::Cancel, window, cx),
                    "enter" => this.confirm(window, cx),
                    _ => {}
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    let point = this.scale_point(event.position, scale);
                    this.drag_start = Some(point);
                    this.selection = Some((point.0, point.1, 1, 1));
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
                let Some(start) = this.drag_start else {
                    return;
                };
                if event.pressed_button != Some(MouseButton::Left) {
                    return;
                }
                let point = this.scale_point(event.position, scale);
                let x = start.0.min(point.0).clamp(0, canvas_w as i32);
                let y = start.1.min(point.1).clamp(0, canvas_h as i32);
                let r = start.0.max(point.0).clamp(0, canvas_w as i32);
                let b = start.1.max(point.1).clamp(0, canvas_h as i32);
                this.selection = Some((x, y, (r - x).max(1), (b - y).max(1)));
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.drag_start = None;
                    if !this.options.adjust {
                        this.confirm(window, cx);
                    }
                    cx.notify();
                }),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let _ = window.paint_image(
                            bounds,
                            bounds,
                            Corners::default(),
                            image.clone(),
                            0,
                            false,
                        );
                        let dim = dim_color();
                        if let Some((x, y, w, h)) = selection {
                            let sx = bounds.origin.x + px(x as f32 / scale);
                            let sy = bounds.origin.y + px(y as f32 / scale);
                            let sw = px(w as f32 / scale);
                            let sh = px(h as f32 / scale);
                            window.paint_quad(fill(
                                Bounds::new(
                                    bounds.origin,
                                    size(bounds.size.width, sy - bounds.origin.y),
                                ),
                                dim,
                            ));
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(bounds.origin.x, sy + sh),
                                    size(
                                        bounds.size.width,
                                        bounds.origin.y + bounds.size.height - (sy + sh),
                                    ),
                                ),
                                dim,
                            ));
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(bounds.origin.x, sy),
                                    size(sx - bounds.origin.x, sh),
                                ),
                                dim,
                            ));
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(sx + sw, sy),
                                    size(bounds.origin.x + bounds.size.width - (sx + sw), sh),
                                ),
                                dim,
                            ));
                            let border = rgb(SELECT);
                            window.paint_quad(outline(
                                Bounds::new(point(sx, sy), size(sw, sh)),
                                border,
                                BorderStyle::Solid,
                            ));
                            if guides {
                                let guide = guide_color();
                                for i in 1..3 {
                                    let gx = sx + sw * (i as f32 / 3.0);
                                    let gy = sy + sh * (i as f32 / 3.0);
                                    window.paint_quad(fill(
                                        Bounds::new(point(gx, sy), size(px(1.), sh)),
                                        guide,
                                    ));
                                    window.paint_quad(fill(
                                        Bounds::new(point(sx, gy), size(sw, px(1.))),
                                        guide,
                                    ));
                                }
                            }
                        } else {
                            window.paint_quad(fill(bounds, dim));
                        }
                        let _ = origin;
                    },
                )
                .absolute()
                .size_full(),
            )
            .child(self.render_shutter(cx))
    }
}

impl OverlayView {
    fn render_shutter(&self, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .absolute()
            .left(px(16.))
            .top(px(48.))
            .gap_1()
            .p_2()
            .w(px(if self.collapsed { 52. } else { 220. }))
            .rounded(px(16.))
            .bg(hsla(0., 0., 0.16, 0.86))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(self.shutter_button(
                "shot-collapse",
                if self.collapsed {
                    LucideIcon::PanelLeftOpen
                } else {
                    LucideIcon::PanelLeftClose
                },
                if self.collapsed { "Expand" } else { "Collapse" },
                if self.collapsed {
                    "Expand tools panel"
                } else {
                    "Collapse tools panel"
                },
                false,
                cx,
                |this, _, _| this.collapsed = !this.collapsed,
            ))
            .when(!self.collapsed, |panel| {
                panel
                    .child(self.shutter_button(
                        "shot-desktop",
                        LucideIcon::AppWindow,
                        "Desktop",
                        "Desktop — interact with other windows (OpenBoard-style)",
                        false,
                        cx,
                        |this, window, cx| this.finish(OverlayResult::Arrange, window, cx),
                    ))
                    .child(self.shutter_button(
                        "shot-adjust",
                        LucideIcon::Move,
                        "Adjust",
                        "Adjust region after select (Enter confirms)",
                        self.options.adjust,
                        cx,
                        |this, _, _| this.options.adjust = !this.options.adjust,
                    ))
                    .child(self.shutter_button(
                        "shot-guides",
                        LucideIcon::Ruler,
                        "Guides",
                        "Composition guides: thirds, diagonal, size, and angle",
                        self.options.guides,
                        cx,
                        |this, _, _| this.options.guides = !this.options.guides,
                    ))
                    .child(self.shutter_button(
                        "shot-keep",
                        LucideIcon::Eye,
                        "Show Harrix app",
                        "Keep Harrix Swiss Knife windows visible in the screenshot",
                        self.options.keep_windows,
                        cx,
                        |this, window, cx| {
                            let keep = !this.options.keep_windows;
                            this.finish(OverlayResult::Retake { keep_windows: keep }, window, cx);
                        },
                    ))
                    .child(self.shutter_button(
                        "shot-clip",
                        LucideIcon::ClipboardCopy,
                        "Clipboard only",
                        "Clipboard only (skip preview)",
                        self.options.clipboard_only,
                        cx,
                        |this, _, _| {
                            this.options.clipboard_only = !this.options.clipboard_only;
                            if this.options.clipboard_only {
                                this.options.ocr_translate = false;
                            }
                        },
                    ))
                    .child(self.shutter_button(
                        "shot-ocr",
                        LucideIcon::Languages,
                        "OCR + translate",
                        "OCR + translate (skip preview)",
                        self.options.ocr_translate,
                        cx,
                        |this, _, _| {
                            this.options.ocr_translate = !this.options.ocr_translate;
                            if this.options.ocr_translate {
                                this.options.clipboard_only = false;
                            }
                        },
                    ))
                    .child(self.shutter_button(
                        "shot-cancel",
                        LucideIcon::X,
                        "Cancel",
                        if self.options.pick_region {
                            "Cancel"
                        } else {
                            "Cancel screenshot"
                        },
                        false,
                        cx,
                        |this, window, cx| this.finish(OverlayResult::Cancel, window, cx),
                    ))
            })
    }
}

fn dim_color() -> Hsla {
    let mut color = rgb(0x000000);
    color.a = 0.47;
    color.into()
}

fn guide_color() -> Hsla {
    let mut color = rgb(SELECT);
    color.a = 0.7;
    color.into()
}

/// Small stay-on-top panel shown while the desktop can be rearranged.
pub struct ArrangeView {
    pub(crate) focus: FocusHandle,
    on_done: Arc<dyn Fn(bool, &mut App) + Send + Sync>,
}

impl ArrangeView {
    pub fn new(on_done: Arc<dyn Fn(bool, &mut App) + Send + Sync>, cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            on_done,
        }
    }
}

impl Render for ArrangeView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(_window, cx);
        crate::identity_menu::attach(_window, cx, content)
    }
}

impl ArrangeView {
    fn render_identity_content(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let done_ok = Arc::clone(&self.on_done);
        let done_cancel = Arc::clone(&self.on_done);
        v_flex()
            .id("screenshot-arrange")
            .track_focus(&self.focus)
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .p_2()
            .bg(hsla(0., 0., 0.16, 0.9))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    let done = Arc::clone(&this.on_done);
                    window.remove_window();
                    cx.spawn(async move |_, cx| {
                        let _ = cx.update(|cx| done(false, cx));
                    })
                    .detach();
                }
            }))
            .child(
                Button::new("arrange-camera")
                    .primary()
                    .icon(LucideIcon::Camera)
                    .label("Camera")
                    .on_click(move |_, window, cx| {
                        window.remove_window();
                        done_ok(true, cx);
                    }),
            )
            .child(
                Button::new("arrange-cancel")
                    .icon(LucideIcon::X)
                    .label("Cancel")
                    .on_click(move |_, window, cx| {
                        window.remove_window();
                        done_cancel(false, cx);
                    }),
            )
    }
}

pub fn overlay_options(origin: Bounds<Pixels>, title: &'static str) -> WindowOptions {
    let mut options = WindowOptions::default();
    options.window_bounds = Some(WindowBounds::Windowed(origin));
    options.titlebar = Some(TitlebarOptions {
        title: Some(title.into()),
        appears_transparent: true,
        traffic_light_position: None,
    });
    options.kind = WindowKind::PopUp;
    options.is_movable = false;
    options.is_resizable = false;
    options.is_minimizable = false;
    options.focus = true;
    options.window_background = WindowBackgroundAppearance::Opaque;
    options
}
