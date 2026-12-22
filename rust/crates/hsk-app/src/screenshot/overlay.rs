//! Fullscreen frozen-desktop overlay for region selection.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::*;

use super::raster::{rgba_to_render_image, ShotImage};
use crate::identity_menu::div;

#[path = "shutter.rs"]
mod shutter;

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
    pub(super) options: OverlayOptions,
    pub(super) collapsed: bool,
    drag_start: Option<(i32, i32)>,
    selection: Option<(i32, i32, i32, i32)>,
    pub(super) panel_x: f32,
    pub(super) panel_y: f32,
    pub(super) panel_moved: bool,
    pub(super) panel_drag: Option<(f32, f32)>,
    pub(super) panel_size: Rc<Cell<(f32, f32)>>,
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
        let collapsed = (canvas.width as f32) / (canvas.height.max(1) as f32) <= 2.0;
        Self {
            canvas,
            origin_x,
            origin_y,
            image,
            collapsed,
            options,
            drag_start: None,
            selection: None,
            panel_x: 12.,
            panel_y: 48.,
            panel_moved: false,
            panel_drag: None,
            panel_size: Rc::new(Cell::new((0., 0.))),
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

    pub(super) fn finish(
        &mut self,
        result: OverlayResult,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
                    if this.panel_drag.is_some() {
                        return;
                    }
                    let point = this.scale_point(event.position, scale);
                    this.drag_start = Some(point);
                    this.selection = Some((point.0, point.1, 1, 1));
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
                if let Some((dx, dy)) = this.panel_drag {
                    if event.pressed_button == Some(MouseButton::Left) {
                        this.panel_x = (f32::from(event.position.x) - dx).max(0.);
                        this.panel_y = (f32::from(event.position.y) - dy).max(0.);
                        cx.notify();
                    }
                    return;
                }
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
                    if this.panel_drag.take().is_some() {
                        cx.notify();
                        return;
                    }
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
                        let image_bounds = Bounds::new(
                            bounds.origin,
                            size(px(canvas_w as f32 / scale), px(canvas_h as f32 / scale)),
                        );
                        let _ = window.paint_image(
                            image_bounds,
                            image_bounds,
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
            .child(self.render_shutter(window, cx))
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
        div()
            .id("screenshot-arrange")
            .track_focus(&self.focus)
            .size_full()
            .bg(gpui_kit::transparent_black())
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
            .child(shutter::arrange_panel(
                cx,
                move |window, cx| {
                    window.remove_window();
                    done_ok(true, cx);
                },
                move |window, cx| {
                    window.remove_window();
                    done_cancel(false, cx);
                },
            ))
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
