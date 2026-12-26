//! Pictures over the whole owner window: dark backdrop, Close, Previous and Next.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::identity_menu::{div, h_flex};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Longest side of the texture. Larger screenshots only take more memory.
const RASTER_SIDE: u32 = 2560;
const MARGIN_X: f32 = 72.;
const MARGIN_TOP: f32 = 64.;
const MARGIN_BOTTOM: f32 = 72.;

/// Decoded picture with its size in pixels.
#[derive(Clone)]
pub struct Raster {
    pub image: Arc<RenderImage>,
    pub width: f32,
    pub height: f32,
}

impl Raster {
    /// Size that fits into the given place. A small picture keeps its own size.
    pub fn fit(&self, max_width: f32, max_height: f32) -> (f32, f32) {
        let scale = (max_width / self.width)
            .min(max_height / self.height)
            .min(1.);
        (self.width * scale, self.height * scale)
    }
}

/// Decode a picture and make it smaller when its longest side is above `side`.
pub fn load_raster(path: &Path, side: u32) -> Option<Raster> {
    let picture = crate::image_decode::decode(&std::fs::read(path).ok()?).ok()?;
    let picture = if picture.width().max(picture.height()) > side {
        picture.thumbnail(side, side)
    } else {
        picture
    }
    .to_rgba8();
    let (width, height) = picture.dimensions();
    Some(Raster {
        image: crate::screenshot::rgba_to_render_image(width, height, picture.as_raw())?,
        width: width as f32,
        height: height as f32,
    })
}

enum Picture {
    Loading,
    Failed,
    Ready(Raster),
}

/// The user closed the lightbox.
pub struct Closed;

pub struct Lightbox {
    paths: Vec<PathBuf>,
    index: usize,
    picture: Picture,
    focus: FocusHandle,
    previous_focus: Option<FocusHandle>,
}

impl EventEmitter<Closed> for Lightbox {}

/// Field of the owner view that holds its open lightbox.
pub type Slot<V> = fn(&mut V) -> &mut Option<Entity<Lightbox>>;

/// Show `paths` over the window of `owner`, starting at `index`.
pub fn open<V: 'static>(
    owner: &mut V,
    slot: Slot<V>,
    paths: Vec<PathBuf>,
    index: usize,
    window: &mut Window,
    cx: &mut Context<V>,
) {
    if paths.is_empty() {
        return;
    }
    let previous_focus = window.focused(cx);
    let lightbox = cx.new(|cx| {
        let mut view = Lightbox {
            index: index.min(paths.len() - 1),
            paths,
            picture: Picture::Loading,
            focus: cx.focus_handle(),
            previous_focus,
        };
        view.load(cx);
        view
    });
    lightbox.read(cx).focus.clone().focus(window, cx);
    cx.subscribe(&lightbox, move |owner, _, _: &Closed, cx| {
        *slot(owner) = None;
        cx.notify();
    })
    .detach();
    *slot(owner) = Some(lightbox);
    cx.notify();
}

impl Lightbox {
    fn load(&mut self, cx: &mut Context<Self>) {
        self.picture = Picture::Loading;
        let path = self.paths[self.index].clone();
        cx.spawn(async move |this, cx| {
            let source = path.clone();
            let raster = cx
                .background_executor()
                .spawn(async move { load_raster(&source, RASTER_SIDE) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.paths[this.index] == path {
                    this.picture = raster.map_or(Picture::Failed, Picture::Ready);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let count = self.paths.len() as isize;
        if count > 1 {
            self.index = (self.index as isize + delta).rem_euclid(count) as usize;
            self.load(cx);
            cx.notify();
        }
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(focus) = self.previous_focus.take() {
            focus.focus(window, cx);
        }
        cx.emit(Closed);
    }

    fn round_button(
        &self,
        id: &'static str,
        icon: LucideIcon,
        tip: &'static str,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .size(px(40.))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(hsla(0., 0., 1., 0.14))
            .hover(|style| style.bg(hsla(0., 0., 1., 0.28)))
            .cursor_pointer()
            .tooltip(crate::tooltip::hover(tip))
            .child(
                Icon::new(icon)
                    .with_size(px(20.))
                    .text_color(rgb(0xFF_FF_FF)),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                on_click(this, window, cx);
            }))
    }
}

impl Render for Lightbox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = window.viewport_size();
        let max_width = (f32::from(view.width) - MARGIN_X * 2.).max(100.);
        let max_height = (f32::from(view.height) - MARGIN_TOP - MARGIN_BOTTOM).max(100.);
        let path = &self.paths[self.index];
        let caption = format!(
            "{}  ({}/{})",
            super::ingest::file_name(path),
            self.index + 1,
            self.paths.len()
        );
        let picture = match &self.picture {
            Picture::Loading => div().child("Loading…").into_any_element(),
            Picture::Failed => div()
                .child(format!("Could not load image:\n{}", path.display()))
                .into_any_element(),
            Picture::Ready(raster) => {
                let (width, height) = raster.fit(max_width, max_height);
                img(raster.image.clone())
                    .w(px(width))
                    .h(px(height))
                    .into_any_element()
            }
        };
        let many = self.paths.len() > 1;
        div()
            .id("bs-lightbox")
            .absolute()
            .inset_0()
            .occlude()
            .track_focus(&self.focus)
            .bg(hsla(0., 0., 0.04, 0.94))
            .text_sm()
            .text_color(rgb(0xFF_FF_FF))
            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "escape" => this.close(window, cx),
                    "left" => this.step(-1, cx),
                    "right" => this.step(1, cx),
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .child(
                div()
                    .absolute()
                    .top(px(MARGIN_TOP))
                    .bottom(px(MARGIN_BOTTOM))
                    .left(px(MARGIN_X))
                    .right(px(MARGIN_X))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(picture),
            )
            .child(
                h_flex()
                    .absolute()
                    .bottom(px(24.))
                    .left_0()
                    .right_0()
                    .justify_center()
                    .child(caption),
            )
            .child(
                div()
                    .absolute()
                    .top(px(12.))
                    .right(px(16.))
                    .child(self.round_button(
                        "bs-lightbox-close",
                        LucideIcon::X,
                        "Close (Esc)",
                        cx,
                        |this, window, cx| this.close(window, cx),
                    )),
            )
            .when(many, |el| {
                el.child(div().absolute().top(relative(0.5)).left(px(16.)).child(
                    self.round_button(
                        "bs-lightbox-previous",
                        LucideIcon::ChevronLeft,
                        "Previous (Left arrow)",
                        cx,
                        |this, _, cx| this.step(-1, cx),
                    ),
                ))
                .child(
                    div()
                        .absolute()
                        .top(relative(0.5))
                        .right(px(16.))
                        .child(self.round_button(
                            "bs-lightbox-next",
                            LucideIcon::ChevronRight,
                            "Next (Right arrow)",
                            cx,
                            |this, _, cx| this.step(1, cx),
                        )),
                )
            })
    }
}
