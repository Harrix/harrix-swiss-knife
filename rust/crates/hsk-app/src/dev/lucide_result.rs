//! Result window for Update Lucide icons: log on the left, changed SVG thumbnails on the right.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::TextareaState;
use gpui_kit::component::theme::{Theme, ThemeMode};
use image::{Frame, RgbaImage};
use smallvec::SmallVec;

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

const ICON_PX: f32 = 48.;
const ICON_RASTER_PX: u32 = 96;
const TILE_W: f32 = 104.;
const ICON_COLOR_LIGHT: &str = "#111111";
const ICON_COLOR_DARK: &str = "#e8eaed";

struct LucideResultView {
    title: String,
    body: Entity<TextareaState>,
    extra: String,
    caption: String,
    sections: Vec<(String, Vec<String>)>,
    icons: HashMap<String, Arc<RenderImage>>,
}

/// Show the Lucide update log and, when Git reports SVG changes, the Added/Updated grid.
pub fn show(
    cx: &mut App,
    dark: bool,
    title: &str,
    text: &str,
    dest: PathBuf,
    sections: Vec<(String, Vec<String>)>,
    caption: String,
) {
    crate::console::print_result(text);
    crate::action_log::finish_with(text);
    cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
    crate::toast::show(cx, "Copied to Clipboard", 1600, true);
    let title = title.to_string();
    let body_text = text.to_string();
    let icons = raster_section_icons(&dest, &sections, dark);
    let width = if sections.is_empty() { 720. } else { 1100. };
    let bounds = Bounds::centered(None, size(px(width), px(640.)), cx);
    let window_title = title.clone();
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::window_options(bounds, window_title.clone()),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, &window_title);
            Theme::change(
                if dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                None,
                cx,
            );
            crate::fonts::apply_ui_font(cx);
            let body = cx.new(|cx| TextareaState::new(window, cx).default_value(body_text.clone()));
            cx.new(|_| LucideResultView {
                title,
                body,
                extra: "Copied to clipboard".into(),
                caption,
                sections,
                icons,
            })
        },
    );
}

impl Render for LucideResultView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl LucideResultView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let copy = self.body.read(cx).value().to_string();
        let log = v_flex()
            .flex_1()
            .h_full()
            .min_h_0()
            .min_w_0()
            .child(crate::text_result::fill_textarea(&self.body, cx));
        let panes = if self.sections.is_empty() {
            log.into_any_element()
        } else {
            h_flex()
                .flex_1()
                .min_h_0()
                .items_stretch()
                .gap_3()
                .child(log)
                .child(self.thumbnail_panel(cx))
                .into_any_element()
        };
        v_flex()
            .size_full()
            .bg(crate::dialog_chrome::fill(cx))
            .child(crate::dialog_chrome::title_bar(
                self.title.clone(),
                window,
                cx,
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_2()
                    .child(panes)
                    .when(!self.extra.is_empty(), |el| {
                        el.child(div().text_sm().child(self.extra.clone()))
                    })
                    .child(
                        h_flex()
                            .gap_2()
                            .justify_end()
                            .child(
                                Button::new("lucide-result-copy")
                                    .icon(LucideIcon::ClipboardCopy)
                                    .label("Copy")
                                    .tooltip("Copy")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            copy.clone(),
                                        ));
                                        this.extra = "Copied".into();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("lucide-result-ok")
                                    .primary()
                                    .icon(LucideIcon::CircleCheck)
                                    .label("OK")
                                    .tooltip("OK")
                                    .on_click(|_, window, _| window.remove_window()),
                            ),
                    ),
            )
            .into_any_element()
    }

    fn thumbnail_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let muted = if self.caption.is_empty() {
            None
        } else {
            Some(self.caption.clone())
        };
        let mut sections = v_flex().flex_1().min_h_0().gap_2();
        for (index, (title, names)) in self.sections.iter().enumerate() {
            sections = sections.child(self.thumbnail_section(index, title, names, cx));
        }
        v_flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .gap_2()
            .when_some(muted, |el, caption| {
                el.child(div().text_sm().child(caption))
            })
            .child(sections)
            .into_any_element()
    }

    fn thumbnail_section(
        &self,
        index: usize,
        title: &str,
        names: &[String],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut grid = div()
            .id(("lucide-section-grid", index))
            .flex()
            .flex_wrap()
            .gap_2()
            .overflow_y_scroll()
            .flex_1()
            .min_h_0();
        for name in names {
            grid = grid.child(self.thumbnail_tile(name, cx));
        }
        v_flex()
            .flex_1()
            .min_h_0()
            .gap_1()
            .child(div().text_sm().child(title.to_string()))
            .child(grid)
            .into_any_element()
    }

    fn thumbnail_tile(&self, name: &str, cx: &mut Context<Self>) -> AnyElement {
        let icon_name = name.to_string();
        let preview = if let Some(raster) = self.icons.get(name) {
            img(raster.clone())
                .size(px(ICON_PX))
                .object_fit(ObjectFit::Contain)
                .into_any_element()
        } else {
            div().size(px(ICON_PX)).into_any_element()
        };
        v_flex()
            .id(SharedString::from(format!("lucide-thumb-{name}")))
            .w(px(TILE_W))
            .items_center()
            .gap_1()
            .cursor_pointer()
            .tooltip(crate::tooltip::hover(name.to_string()))
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(icon_name.clone()));
                this.extra = format!("Copied `{icon_name}`");
                cx.notify();
            }))
            .child(preview)
            .child(
                div()
                    .w_full()
                    .text_xs()
                    .text_center()
                    .child(name.to_string()),
            )
            .into_any_element()
    }
}

fn raster_section_icons(
    dest: &Path,
    sections: &[(String, Vec<String>)],
    dark: bool,
) -> HashMap<String, Arc<RenderImage>> {
    let mut icons = HashMap::new();
    for (_, names) in sections {
        for name in names {
            if icons.contains_key(name) {
                continue;
            }
            if let Some(image) = raster_svg_icon(&dest.join(format!("{name}.svg")), dark) {
                icons.insert(name.clone(), image);
            }
        }
    }
    icons
}

fn raster_svg_icon(path: &Path, dark: bool) -> Option<Arc<RenderImage>> {
    let data = std::fs::read(path).ok()?;
    let color = if dark {
        ICON_COLOR_DARK
    } else {
        ICON_COLOR_LIGHT
    };
    let (w, h, rgba) = hsk_win::svg_bytes_to_rgba_scaled_color(&data, ICON_RASTER_PX, 1.0, color)?;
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
