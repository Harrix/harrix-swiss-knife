//! Fluent screenshot preview window with annotation tools.

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _, DropdownButton};
use gpui_kit::component::color_picker::{ColorPicker, ColorPickerState};
use gpui_kit::component::dialog::DialogFooter;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::{Selectable as _, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::annotate::{flatten, parse_hex, to_hex, Annotation, Tool};
use super::raster::{encode_jpeg, encode_png, resize_image, rgba_to_render_image, ShotImage};
use crate::identity_menu::{div, h_flex, v_flex};

pub const WINDOW_TITLE: &str = "Screenshot";

const PREVIEW_SHORTCUTS: [&str; 5] = [
    "Edit\tCtrl+Z\tUndo the last annotation or resize",
    "Edit\tCtrl+C\tCopy the current screenshot to the clipboard",
    "File\tCtrl+S\tSave a dated PNG on the Desktop",
    "Tools\tEsc\tCancel the draft tool / leave text entry",
    "Help\tF1\tShow this keyboard shortcuts help",
];

const TOOLS: [(Tool, LucideIcon); 14] = [
    (Tool::Select, LucideIcon::MousePointer2),
    (Tool::Arrow, LucideIcon::ArrowRight),
    (Tool::Rectangle, LucideIcon::Square),
    (Tool::Ellipse, LucideIcon::Circle),
    (Tool::Step, LucideIcon::ListOrdered),
    (Tool::Line, LucideIcon::Minus),
    (Tool::Pen, LucideIcon::Pencil),
    (Tool::Highlight, LucideIcon::Highlighter),
    (Tool::Blur, LucideIcon::Droplets),
    (Tool::Pixelate, LucideIcon::Grid3x3),
    (Tool::Eraser, LucideIcon::Eraser),
    (Tool::Text, LucideIcon::Type),
    (Tool::Eyedropper, LucideIcon::Pipette),
    (Tool::Crop, LucideIcon::Crop),
];

const PREVIEW_FOOTER_PX: f32 = 52.;

const PALETTE: [&str; 8] = [
    "#de2b26", "#f7630c", "#ffb900", "#107c10", "#0078d4", "#5c2d91", "#ffffff", "#111111",
];

struct TabShot {
    title: SharedString,
    base: ShotImage,
    original: ShotImage,
    annotations: Vec<Annotation>,
    undo: Vec<(ShotImage, Vec<Annotation>)>,
    preview: Option<Arc<RenderImage>>,
    /// Edits since last save (Python `dirty`).
    dirty: bool,
    /// True after a successful save (Python `is_saved`).
    saved: bool,
}

pub struct PreviewView {
    dark: bool,
    caption_icon: PathBuf,
    project_root: PathBuf,
    tabs: Vec<TabShot>,
    active: usize,
    tool: Tool,
    color: [u8; 4],
    color_picker: Entity<ColorPickerState>,
    snap: bool,
    step: u32,
    drag: Option<(i32, i32)>,
    draft: Option<Annotation>,
    text_draft: String,
    text_at: Option<(i32, i32)>,
    status: SharedString,
    canvas_bounds: Rc<Cell<Bounds<Pixels>>>,
    focus: FocusHandle,
    window_handle: AnyWindowHandle,
    /// Skip the unsaved prompt once (AI close / confirmed Yes).
    allow_close: bool,
    _f1_help: Subscription,
}

impl PreviewView {
    pub fn new(
        dark: bool,
        caption_icon: PathBuf,
        project_root: PathBuf,
        image: ShotImage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        apply_theme(dark, cx);
        let color = parse_hex("#de2b26").unwrap_or([222, 43, 38, 255]);
        let color_picker = cx.new(|cx| {
            let mut picker = ColorPickerState::new(window, cx);
            picker.set_value(color_hsla(color), window, cx);
            picker
        });
        let window_handle = window.window_handle();
        let _f1_help = crate::app_menu::bind_f1_shortcuts(
            cx,
            window,
            "Screenshot",
            PREVIEW_SHORTCUTS.join("\n"),
            |this: &Self| this.dark,
        );
        let mut view = Self {
            dark,
            caption_icon,
            project_root,
            tabs: Vec::new(),
            active: 0,
            tool: Tool::Select,
            color,
            color_picker,
            snap: true,
            step: 1,
            drag: None,
            draft: None,
            text_draft: String::new(),
            text_at: None,
            status: SharedString::default(),
            canvas_bounds: Rc::new(Cell::new(Bounds::default())),
            focus: cx.focus_handle(),
            window_handle,
            allow_close: false,
            _f1_help,
        };
        view.push_image(image);
        view
    }

    pub fn push_image(&mut self, image: ShotImage) {
        let mut tab = TabShot {
            title: format!("Shot {}", self.tabs.len() + 1).into(),
            original: image.clone(),
            base: image,
            annotations: Vec::new(),
            undo: Vec::new(),
            preview: None,
            dirty: false,
            saved: false,
        };
        refresh_preview(&mut tab);
        self.tabs.push(tab);
        self.active = self.tabs.len() - 1;
        self.step = 1;
    }

    fn needs_close_confirm(&self) -> bool {
        // Python `preview_needs_close_confirm`: one tab → only if dirty; several → any unsaved.
        if self.tabs.len() <= 1 {
            return self.tabs.first().is_some_and(|tab| tab.dirty);
        }
        self.tabs.iter().any(|tab| tab.dirty || !tab.saved)
    }

    fn close_confirm_message(&self) -> String {
        if self.tabs.len() <= 1 {
            "This screenshot has unsaved changes. Close anyway?".into()
        } else {
            "There are unsaved screenshots. Close the window anyway?".into()
        }
    }

    fn prompt_close(&mut self, cx: &mut Context<Self>) {
        let dark = self.dark;
        let message = self.close_confirm_message();
        let entity = cx.entity();
        let handle = self.window_handle;
        crate::dev::dialogs::open_yes_no(
            cx,
            dark,
            "Close screenshot editor",
            &message,
            move |cx, result| {
                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                    return;
                }
                let _ = entity.update(cx, |this, _| {
                    this.allow_close = true;
                });
                let _ = handle.update(cx, |_, window, _| {
                    window.remove_window();
                });
            },
        );
    }

    fn mark_saved(&mut self) {
        if let Some(tab) = self.tab_mut() {
            tab.dirty = false;
            tab.saved = true;
        }
    }

    fn install_close_guard(entity: Entity<Self>, window: &Window, cx: &mut App) {
        window.on_window_should_close(cx, move |_window, cx| {
            entity.update(cx, |this, cx| {
                if this.allow_close || !this.needs_close_confirm() {
                    true
                } else {
                    this.prompt_close(cx);
                    false
                }
            })
        });
    }

    fn tab(&self) -> Option<&TabShot> {
        self.tabs.get(self.active)
    }

    fn tab_mut(&mut self) -> Option<&mut TabShot> {
        self.tabs.get_mut(self.active)
    }

    fn commit_draft(&mut self) {
        let Some(draft) = self.draft.take() else {
            return;
        };
        if let Some(tab) = self.tab_mut() {
            tab.undo.push((tab.base.clone(), tab.annotations.clone()));
            tab.annotations.push(draft);
            tab.dirty = true;
            refresh_preview(tab);
        }
    }

    fn apply_crop(&mut self) {
        let Some(Annotation::Rect { x0, y0, x1, y1, .. }) = self.draft.take() else {
            return;
        };
        let Some(flat) = self.flat() else {
            return;
        };
        let x = x0.min(x1);
        let y = y0.min(y1);
        let Some(cropped) = flat.crop(x, y, (x0 - x1).abs(), (y0 - y1).abs()) else {
            return;
        };
        if let Some(tab) = self.tab_mut() {
            tab.undo.push((tab.base.clone(), tab.annotations.clone()));
            tab.base = cropped.clone();
            tab.original = cropped;
            tab.annotations.clear();
            tab.dirty = true;
            refresh_preview(tab);
        }
    }

    fn undo(&mut self) {
        if let Some(tab) = self.tab_mut() {
            if let Some((base, annotations)) = tab.undo.pop() {
                tab.base = base;
                tab.annotations = annotations;
                refresh_preview(tab);
            }
        }
    }

    fn flat(&self) -> Option<ShotImage> {
        let tab = self.tab()?;
        Some(flatten(&tab.base, &tab.original, &tab.annotations))
    }

    fn map_point(&self, position: Point<Pixels>) -> Option<(i32, i32)> {
        let tab = self.tab()?;
        let bounds = self.canvas_bounds.get();
        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
            return None;
        }
        let dest = preview_draw_rect(bounds, tab.base.width, tab.base.height);
        let scale = f32::from(dest.size.width) / tab.base.width.max(1) as f32;
        if scale <= 0. {
            return None;
        }
        let x = ((f32::from(position.x) - f32::from(dest.origin.x)) / scale).round() as i32;
        let y = ((f32::from(position.y) - f32::from(dest.origin.y)) / scale).round() as i32;
        if x < 0 || y < 0 || x >= tab.base.width as i32 || y >= tab.base.height as i32 {
            return None;
        }
        Some((x, y))
    }

    fn copy_clipboard(&mut self, cx: &mut Context<Self>) {
        let Some(image) = self.flat() else {
            return;
        };
        let Some(png) = encode_png(&image) else {
            self.status = "Could not encode screenshot".into();
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_image(&Image::from_bytes(
            ImageFormat::Png,
            png,
        )));
        self.status = "Screenshot copied to clipboard".into();
    }

    fn save_desktop(&mut self, jpeg: bool) {
        self.save_desktop_format(if jpeg { "jpg" } else { "png" }, false);
    }

    fn save_desktop_format(&mut self, ext: &str, avif_quality: bool) {
        let Some(image) = self.flat() else {
            return;
        };
        let desktop = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_else(|| self.project_root.clone())
            .join("Desktop")
            .join("Screenshots");
        let _ = std::fs::create_dir_all(&desktop);
        let path = next_dated_path(&desktop, ext);
        match write_shot(&image, &path, &self.project_root, avif_quality) {
            Ok(()) => {
                self.mark_saved();
                self.status = format!("Saved {}", path.display()).into();
            }
            Err(err) => self.status = format!("Save failed: {err}").into(),
        }
    }

    fn save_as(&mut self, cx: &mut Context<Self>) {
        let Some(image) = self.flat() else {
            return;
        };
        let dir = self.project_root.join("temp").join("images");
        let root = self.project_root.clone();
        let rx = cx.prompt_for_new_path(&dir, Some("screenshot.png"));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                match write_shot(&image, &path, &root, false) {
                    Ok(()) => {
                        this.mark_saved();
                        this.status = format!("Saved {}", path.display()).into();
                    }
                    Err(err) => this.status = format!("Save failed: {err}").into(),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for PreviewView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl PreviewView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let was_dark = self.dark;
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        if was_dark != self.dark {
            apply_theme(self.dark, cx);
        }
        let p = palette(self.dark);
        let paint_shot = self.tab().and_then(|tab| {
            tab.preview
                .clone()
                .map(|image| (image, tab.base.width, tab.base.height))
        });
        let bounds_cell = Rc::clone(&self.canvas_bounds);
        let canvas_h = (f32::from(window.viewport_size().height)
            - crate::caption_chrome::CAPTION_ROW_PX
            - PREVIEW_FOOTER_PX)
            .max(80.);
        v_flex()
            .id("screenshot-preview")
            .track_focus(&self.focus)
            .size_full()
            .overflow_hidden()
            .bg(crate::caption_chrome::window_fill(self.dark, p.window_bg))
            .text_color(p.text)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if this.tool == Tool::Text && this.text_at.is_some() {
                    if event.keystroke.key == "escape" {
                        this.text_at = None;
                        this.text_draft.clear();
                    } else if event.keystroke.key == "enter" {
                        if let Some((x, y)) = this.text_at.take() {
                            let text = std::mem::take(&mut this.text_draft);
                            if !text.is_empty() {
                                this.draft = Some(Annotation::Text {
                                    x,
                                    y,
                                    text,
                                    color: this.color,
                                });
                                this.commit_draft();
                            }
                        }
                    } else if event.keystroke.key == "backspace" {
                        this.text_draft.pop();
                    } else if let Some(ch) = event.keystroke.key_char.clone() {
                        this.text_draft.push_str(&ch);
                    }
                    cx.notify();
                    return;
                }
                match event.keystroke.key.as_str() {
                    "escape" => {
                        this.draft = None;
                        this.tool = Tool::Select;
                    }
                    "z" if event.keystroke.modifiers.control => this.undo(),
                    "c" if event.keystroke.modifiers.control => this.copy_clipboard(cx),
                    "s" if event.keystroke.modifiers.control => this.save_desktop(false),
                    _ => {}
                }
                let _ = window;
                cx.notify();
            }))
            .child(div().flex_none().child(self.render_titlebar(window, cx)))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(self.render_tools(cx))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .overflow_hidden()
                            .child(
                                div()
                                    .id("shot-canvas")
                                    .w_full()
                                    .h(px(canvas_h))
                                    .flex_none()
                                    .overflow_hidden()
                                    .bg(rgb(0x2b2b2b))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                            let Some(point) = this.map_point(event.position) else {
                                                return;
                                            };
                                            this.on_press(point, event.modifiers.shift, cx);
                                        }),
                                    )
                                    .on_mouse_move(cx.listener(
                                        |this, event: &MouseMoveEvent, _, cx| {
                                            if event.pressed_button != Some(MouseButton::Left) {
                                                return;
                                            }
                                            let Some(point) = this.map_point(event.position) else {
                                                return;
                                            };
                                            this.on_drag(point, event.modifiers.shift, cx);
                                        },
                                    ))
                                    .on_mouse_up(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            if this.tool == Tool::Crop {
                                                this.apply_crop();
                                            } else {
                                                this.commit_draft();
                                            }
                                            this.drag = None;
                                            cx.notify();
                                        }),
                                    )
                                    .relative()
                                    .child(
                                        canvas(
                                            move |bounds, _, _| bounds_cell.set(bounds),
                                            move |bounds, _, window, _| {
                                                let Some((image, img_w, img_h)) =
                                                    paint_shot.clone()
                                                else {
                                                    return;
                                                };
                                                let dest = preview_draw_rect(bounds, img_w, img_h);
                                                let _ = window.paint_image(
                                                    bounds,
                                                    dest,
                                                    Corners::default(),
                                                    image,
                                                    0,
                                                    false,
                                                );
                                            },
                                        )
                                        .size_full(),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .h(px(PREVIEW_FOOTER_PX))
                                    .child(self.render_footer(cx)),
                            ),
                    ),
            )
    }
}

impl PreviewView {
    fn render_titlebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette(self.dark);
        let content_w = (f32::from(window.viewport_size().width)
            - crate::caption_chrome::TITLEBAR_CONTROLS_W)
            .max(200.);
        crate::caption_chrome::caption_title_bar()
            .h(px(crate::caption_chrome::CAPTION_ROW_PX))
            .bg(p.titlebar_bg)
            .border_color(transparent_black())
            .child(
                h_flex()
                    .h_full()
                    .w(px(content_w))
                    .gap_2()
                    .items_center()
                    .child(crate::caption_chrome::caption_icon_button(
                        self.caption_icon.clone(),
                        p.text,
                        WINDOW_TITLE,
                        window,
                    ))
                    .child(crate::caption_chrome::caption_title(WINDOW_TITLE, p.text))
                    .child(crate::caption_chrome::caption_tabs(
                        "shot-tabs",
                        self.tabs.iter().map(|tab| tab.title.clone()),
                        self.active,
                        p.text.opacity(0.62),
                        p.text,
                        crate::caption_chrome::tab_accent(self.dark),
                        cx.listener(|this, ix: &usize, _, cx| {
                            this.active = *ix;
                            cx.notify();
                        }),
                    ))
                    .child(div().flex_1())
                    .child(crate::app_menu::menu_bar_items(vec![
                        crate::app_menu::menu_button("shot-menu-help", "Help", {
                            let root = self.project_root.clone();
                            let dark = self.dark;
                            move |menu, _, _| {
                                crate::app_menu::help_menu(
                                    menu,
                                    "Screenshot",
                                    "Annotate and save screenshots.",
                                    PREVIEW_SHORTCUTS.join("\n"),
                                    root.clone(),
                                    dark,
                                )
                            }
                        }),
                    ]))
                    .child(crate::caption_chrome::caption_theme_toggle(
                        "shot-theme",
                        "shot-theme-btn",
                        self.dark,
                        p.text,
                        cx.listener(|this, _, _, cx| {
                            crate::caption_chrome::toggle_cached_theme(&mut this.dark, cx);
                            apply_theme(this.dark, cx);
                            cx.notify();
                        }),
                    )),
            )
    }

    fn render_tools(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut col = v_flex().w(px(48.)).gap_1().p_1().items_center();
        for (tool, icon) in TOOLS {
            if tool == Tool::Eyedropper {
                continue;
            }
            col = col.child(self.tool_button(tool, icon, cx));
        }
        col.child(
            Button::new("tool-undo")
                .ghost()
                .icon(LucideIcon::Undo2)
                .tooltip("Undo")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.undo();
                    cx.notify();
                })),
        )
        .child(
            Button::new("tool-snap")
                .ghost()
                .icon(LucideIcon::Magnet)
                .tooltip(if self.snap {
                    "Snap to edges (Alt: hold to disable)"
                } else {
                    "Snap to edges — off (click to enable)"
                })
                .selected(self.snap)
                .when(self.snap, |button| button.primary())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.snap = !this.snap;
                    cx.notify();
                })),
        )
        .child(self.color_button(cx))
        .child(self.tool_button(Tool::Eyedropper, LucideIcon::Pipette, cx))
    }

    fn tool_button(&self, tool: Tool, icon: LucideIcon, cx: &mut Context<Self>) -> Button {
        Button::new(SharedString::from(format!("tool-{}", tool.tip())))
            .ghost()
            .icon(icon)
            .tooltip(tool.tip())
            .selected(self.tool == tool)
            .when(self.tool == tool, |button| button.primary())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.tool = tool;
                this.status = tool.tip().into();
                cx.notify();
            }))
    }

    fn color_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let current = to_hex(self.color);
        Button::new("tool-color")
            .ghost()
            .icon(LucideIcon::Palette)
            .tooltip(format!("Color ({current})"))
            .dropdown_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                let mut menu = menu;
                for hex in PALETTE {
                    let view = view.clone();
                    let hex = hex.to_string();
                    menu = menu.item(PopupMenuItem::new(hex.clone()).on_click({
                        let view = view.clone();
                        let hex = hex.clone();
                        move |_, window, cx| {
                            let _ = view.update(cx, |this, cx| {
                                if let Some(color) = parse_hex(&hex) {
                                    this.set_color(color, window, cx);
                                }
                                cx.notify();
                            });
                        }
                    }));
                }
                let view = view.clone();
                menu.item(
                    PopupMenuItem::new("Choose color…")
                        .icon(crate::app_menu::menu_icon(LucideIcon::Palette))
                        .on_click(move |_, window, cx| {
                            let picker = view.read(cx).color_picker.clone();
                            let view = view.clone();
                            window.open_dialog(cx, move |dialog, _, _| {
                                let picker = picker.clone();
                                let view = view.clone();
                                dialog
                                    .title("Color")
                                    .child(ColorPicker::new(&picker))
                                    .footer(
                                        DialogFooter::new()
                                            .child(
                                                Button::new("shot-color-cancel")
                                                    .icon(LucideIcon::X)
                                                    .label("Cancel")
                                                    .on_click(|_, window, cx| {
                                                        window.close_dialog(cx)
                                                    }),
                                            )
                                            .child(
                                                Button::new("shot-color-ok")
                                                    .primary()
                                                    .icon(LucideIcon::Check)
                                                    .label("OK")
                                                    .on_click(move |_, window, cx| {
                                                        if let Some(hsla) = picker.read(cx).value()
                                                        {
                                                            let rgba = Rgba::from(hsla);
                                                            let color = [
                                                                (rgba.r * 255.0).round() as u8,
                                                                (rgba.g * 255.0).round() as u8,
                                                                (rgba.b * 255.0).round() as u8,
                                                                255,
                                                            ];
                                                            let _ = view.update(cx, |this, cx| {
                                                                this.color = color;
                                                                this.status = to_hex(color).into();
                                                                cx.notify();
                                                            });
                                                        }
                                                        window.close_dialog(cx);
                                                    }),
                                            ),
                                    )
                            });
                        }),
                )
            })
    }

    fn set_color(&mut self, color: [u8; 4], window: &mut Window, cx: &mut Context<Self>) {
        self.color = color;
        self.status = to_hex(color).into();
        self.color_picker.update(cx, |picker, cx| {
            picker.set_value(color_hsla(color), window, cx);
        });
    }

    fn render_footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        h_flex()
            .w_full()
            .gap_2()
            .p_2()
            .items_center()
            .flex_wrap()
            .child(div().flex_1().text_sm().child(if self.text_at.is_some() {
                format!("Text: {}", self.text_draft)
            } else {
                self.status.to_string()
            }))
            .child(
                Button::new("shot-copy")
                    .icon(LucideIcon::ClipboardCopy)
                    .label("Copy to Clipboard")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.copy_clipboard(cx);
                        cx.notify();
                    })),
            )
            .child(save_split(
                "shot-save-desktop",
                LucideIcon::Monitor,
                "Save to desktop",
                view.clone(),
                false,
            ))
            .child(save_split(
                "shot-save-as",
                LucideIcon::Save,
                "Save as…",
                view.clone(),
                true,
            ))
            .child(
                DropdownButton::new("shot-ask")
                    .button(
                        Button::new("shot-ask-main")
                            .icon(LucideIcon::MessageCircleQuestionMark)
                            .label("Ask AI")
                            .tooltip("Send the screenshot to AI for an answer. Main: send now. Arrow: add a note first.")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.run_ai(window, cx, "OnAskScreenshotWithAI", false);
                            })),
                    )
                    .dropdown_menu({
                        let view = view.clone();
                        move |menu, _, cx| {
                            crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                            let view = view.clone();
                            menu.item(
                                PopupMenuItem::new("Ask with note…")
                                    .icon(crate::app_menu::menu_icon(LucideIcon::MessageSquarePlus))
                                    .on_click(move |_, window, cx| {
                                        let _ = view.update(cx, |this, cx| {
                                            this.run_ai(window, cx, "OnAskScreenshotWithAI", true);
                                        });
                                    }),
                            )
                        }
                    }),
            )
            .child(
                DropdownButton::new("shot-recognize")
                    .button(
                        Button::new("shot-recognize-main")
                            .icon(LucideIcon::ScanText)
                            .label("Recognize")
                            .tooltip("Recognize text or a table. Main: AI text. Arrow: AI, OCR, or translate.")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.run_ai(window, cx, "OnRecognizeTextWithAI", false);
                            })),
                    )
                    .dropdown_menu({
                        let view = view.clone();
                        move |menu, _, cx| {
                            crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                            recognize_menu(menu, view.clone())
                        }
                    }),
            )
            .child(
                DropdownButton::new("shot-reduce")
                    .button(
                        Button::new("shot-reduce-main")
                            .icon(LucideIcon::Shrink)
                            .label("Reduce size")
                            .tooltip("Reduce the screenshot pixel size. Main: half. Arrow: 1024 px or custom.")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.reduce_half();
                                cx.notify();
                            })),
                    )
                    .dropdown_menu({
                        let view = view.clone();
                        move |menu, _, cx| {
                            crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                            let half = view.clone();
                            let max = view.clone();
                            menu.item(
                                PopupMenuItem::new("Half size")
                                    .icon(crate::app_menu::menu_icon(LucideIcon::Shrink))
                                    .on_click(move |_, _, cx| {
                                        let _ = half.update(cx, |this, cx| {
                                            this.reduce_half();
                                            cx.notify();
                                        });
                                    }),
                            )
                            .item(
                                PopupMenuItem::new("Max 1024 px")
                                    .icon(crate::app_menu::menu_icon(LucideIcon::Scaling))
                                    .on_click(move |_, _, cx| {
                                        let _ = max.update(cx, |this, cx| {
                                            this.reduce_max_side();
                                            cx.notify();
                                        });
                                    }),
                            )
                        }
                    }),
            )
            .child(
                Button::new("shot-print")
                    .icon(LucideIcon::Printer)
                    .label("Print")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.print_image();
                        cx.notify();
                    })),
            )
            .child(
                Button::new("shot-ok")
                    .primary()
                    .icon(LucideIcon::Check)
                    .label("OK")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.close_tab(window, cx);
                    })),
            )
    }

    fn close_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tabs.len() <= 1 {
            if self.allow_close || !self.needs_close_confirm() {
                self.allow_close = true;
                window.remove_window();
            } else {
                self.prompt_close(cx);
            }
            return;
        }
        self.tabs.remove(self.active);
        self.active = self.active.min(self.tabs.len() - 1);
        cx.notify();
    }

    fn reduce_half(&mut self) {
        let Some(tab) = self.tab() else {
            return;
        };
        let width = (tab.base.width / 2).max(1);
        let height = (tab.base.height / 2).max(1);
        self.apply_resize(width, height);
    }

    fn reduce_max_side(&mut self) {
        let Some(tab) = self.tab() else {
            return;
        };
        let side = tab.base.width.max(tab.base.height);
        if side <= 1024 {
            self.status = "Already within 1024 px".into();
            return;
        }
        let scale = 1024.0 / side as f32;
        let width = ((tab.base.width as f32) * scale).round().max(1.0) as u32;
        let height = ((tab.base.height as f32) * scale).round().max(1.0) as u32;
        self.apply_resize(width, height);
    }

    fn apply_resize(&mut self, width: u32, height: u32) {
        let Some(flat) = self.flat() else {
            return;
        };
        let Some(resized) = resize_image(&flat, width, height) else {
            return;
        };
        if let Some(tab) = self.tab_mut() {
            tab.undo.push((tab.base.clone(), tab.annotations.clone()));
            tab.base = resized.clone();
            tab.original = resized;
            tab.annotations.clear();
            tab.dirty = true;
            refresh_preview(tab);
            self.status = format!("{width}×{height}").into();
        }
    }

    fn print_image(&mut self) {
        let Some(image) = self.flat() else {
            return;
        };
        let dir = self.project_root.join("temp").join("images");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("screenshot-print.png");
        let Some(bytes) = encode_png(&image) else {
            self.status = "Print failed".into();
            return;
        };
        if std::fs::write(&path, bytes).is_ok() && hsk_win::print_file(&path) {
            self.status = "Sent to printer".into();
        } else {
            self.status = "Print failed".into();
        }
    }

    fn run_ai(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        action_id: &str,
        ask_note: bool,
    ) {
        let Some(image) = self.flat() else {
            return;
        };
        let dir = self.project_root.join("temp").join("images");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("screenshot-ai.png");
        let Some(bytes) = encode_png(&image) else {
            self.status = "Could not save screenshot".into();
            return;
        };
        if std::fs::write(&path, bytes).is_err() {
            self.status = "Could not save screenshot".into();
            return;
        }
        crate::image_actions::run(
            cx,
            self.project_root.clone(),
            self.dark,
            action_id,
            path,
            None,
            ask_note,
        );
        // Python suppresses the unsaved prompt when an AI action consumes the shot.
        self.allow_close = true;
        self.close_tab(window, cx);
    }

    fn on_press(&mut self, point: (i32, i32), shift: bool, cx: &mut Context<Self>) {
        let _ = shift;
        match self.tool {
            Tool::Eyedropper => {
                if let Some(flat) = self.flat() {
                    if let Some(px) = flat.pixel(point.0, point.1) {
                        self.color = px;
                        self.status = to_hex(px).into();
                        cx.write_to_clipboard(ClipboardItem::new_string(to_hex(px)));
                    }
                }
            }
            Tool::Text => {
                self.text_at = Some(point);
                self.text_draft.clear();
                self.status = "Text: type, Enter finish, Esc cancel".into();
            }
            Tool::Step => {
                self.draft = Some(Annotation::Step {
                    x: point.0,
                    y: point.1,
                    n: self.step,
                    color: self.color,
                });
                self.step += 1;
                self.commit_draft();
            }
            Tool::Pen => {
                self.drag = Some(point);
                self.draft = Some(Annotation::Pen {
                    points: vec![point],
                    color: self.color,
                });
            }
            Tool::Select => {}
            _ => {
                self.drag = Some(point);
            }
        }
        cx.notify();
    }

    fn on_drag(&mut self, point: (i32, i32), shift: bool, cx: &mut Context<Self>) {
        let Some(start) = self.drag else {
            return;
        };
        let point = if self.snap || shift {
            snap_point(self.tool, start, point, shift || self.snap)
        } else {
            point
        };
        let color = self.color;
        self.draft = match self.tool {
            Tool::Arrow => Some(Annotation::Arrow {
                x0: start.0,
                y0: start.1,
                x1: point.0,
                y1: point.1,
                color,
            }),
            Tool::Rectangle | Tool::Crop => Some(Annotation::Rect {
                x0: start.0,
                y0: start.1,
                x1: point.0,
                y1: point.1,
                color,
            }),
            Tool::Ellipse => Some(Annotation::Ellipse {
                x0: start.0,
                y0: start.1,
                x1: point.0,
                y1: point.1,
                color,
            }),
            Tool::Line => Some(Annotation::Line {
                x0: start.0,
                y0: start.1,
                x1: point.0,
                y1: point.1,
                color,
            }),
            Tool::Highlight => Some(Annotation::Highlight {
                x0: start.0,
                y0: start.1,
                x1: point.0,
                y1: point.1,
            }),
            Tool::Blur => Some(Annotation::Blur {
                x0: start.0,
                y0: start.1,
                x1: point.0,
                y1: point.1,
            }),
            Tool::Pixelate => Some(Annotation::Pixelate {
                x0: start.0,
                y0: start.1,
                x1: point.0,
                y1: point.1,
            }),
            Tool::Eraser => Some(Annotation::Erase {
                x0: start.0,
                y0: start.1,
                x1: point.0,
                y1: point.1,
            }),
            Tool::Pen => {
                if let Some(Annotation::Pen { points, .. }) = self.draft.as_mut() {
                    points.push(point);
                }
                self.draft.clone()
            }
            _ => None,
        };
        if self.tool == Tool::Crop {
            self.status = "Crop: release to apply".into();
        }
        let draft = self.draft.clone();
        if let Some(tab) = self.tab_mut() {
            let mut annotations = tab.annotations.clone();
            if let Some(draft) = draft {
                annotations.push(draft);
            }
            let flat = flatten(&tab.base, &tab.original, &annotations);
            tab.preview = rgba_to_render_image(&flat);
        }
        cx.notify();
    }
}

fn save_split(
    id: &'static str,
    icon: LucideIcon,
    label: &'static str,
    view: Entity<PreviewView>,
    save_as: bool,
) -> DropdownButton {
    DropdownButton::new(id)
        .button(
            Button::new(SharedString::from(format!("{id}-main")))
                .icon(icon)
                .label(label)
                .tooltip(if save_as {
                    "Choose a format, then pick where to save the screenshot."
                } else {
                    "Save as YYYY-MM-DD_NN in Desktop/Screenshots. Choose PNG, JPEG, or AVIF."
                })
                .on_click({
                    let view = view.clone();
                    move |_, _, cx| {
                        let _ = view.update(cx, |this, cx| {
                            if save_as {
                                this.save_as(cx);
                            } else {
                                this.save_desktop(false);
                            }
                            cx.notify();
                        });
                    }
                }),
        )
        .dropdown_menu(move |menu, _, cx| {
            crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
            let png = view.clone();
            let jpeg = view.clone();
            menu.item(
                PopupMenuItem::new("PNG")
                    .icon(crate::app_menu::menu_icon(LucideIcon::FileImage))
                    .on_click(move |_, _, cx| {
                        let _ = png.update(cx, |this, cx| {
                            if save_as {
                                this.save_as(cx);
                            } else {
                                this.save_desktop(false);
                            }
                            cx.notify();
                        });
                    }),
            )
            .item(
                PopupMenuItem::new("JPEG")
                    .icon(crate::app_menu::menu_icon(LucideIcon::FileImage))
                    .on_click(move |_, _, cx| {
                        let _ = jpeg.update(cx, |this, cx| {
                            if save_as {
                                this.save_as(cx);
                            } else {
                                this.save_desktop(true);
                            }
                            cx.notify();
                        });
                    }),
            )
            .item({
                let avif = view.clone();
                PopupMenuItem::new("AVIF high quality")
                    .icon(crate::app_menu::menu_icon(LucideIcon::FileImage))
                    .on_click(move |_, _, cx| {
                        let _ = avif.update(cx, |this, cx| {
                            if save_as {
                                this.save_as(cx);
                            } else {
                                this.save_desktop_format("avif", true);
                            }
                            cx.notify();
                        });
                    })
            })
            .item({
                let avif = view.clone();
                PopupMenuItem::new("AVIF optimized")
                    .icon(crate::app_menu::menu_icon(LucideIcon::FileImage))
                    .on_click(move |_, _, cx| {
                        let _ = avif.update(cx, |this, cx| {
                            if save_as {
                                this.save_as(cx);
                            } else {
                                this.save_desktop_format("avif", false);
                            }
                            cx.notify();
                        });
                    })
            })
        })
}

fn recognize_menu(
    menu: gpui_kit::component::menu::PopupMenu,
    view: Entity<PreviewView>,
) -> gpui_kit::component::menu::PopupMenu {
    let items = [
        (
            "Recognize text (AI)",
            "OnRecognizeTextWithAI",
            LucideIcon::Sparkles,
        ),
        (
            "Recognize table (AI)",
            "OnRecognizeTableWithAI",
            LucideIcon::Table,
        ),
        (
            "Recognize text (OCR)",
            "OnRecognizeTextWithOcr",
            LucideIcon::ScanText,
        ),
        (
            "OCR + translate",
            "OnScreenshotRegionTranslate",
            LucideIcon::Languages,
        ),
    ];
    let mut menu = menu;
    for (label, action, icon) in items {
        let view = view.clone();
        menu = menu.item(
            PopupMenuItem::new(label)
                .icon(crate::app_menu::menu_icon(icon))
                .on_click(move |_, window, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.run_ai(window, cx, action, false);
                    });
                }),
        );
    }
    menu
}

fn color_hsla(color: [u8; 4]) -> Hsla {
    let mut value = rgb(((color[0] as u32) << 16) | ((color[1] as u32) << 8) | color[2] as u32);
    value.a = 1.0;
    value.into()
}

fn snap_point(tool: Tool, start: (i32, i32), point: (i32, i32), square: bool) -> (i32, i32) {
    match tool {
        Tool::Rectangle
        | Tool::Ellipse
        | Tool::Highlight
        | Tool::Blur
        | Tool::Pixelate
        | Tool::Eraser
        | Tool::Crop
            if square =>
        {
            let dx = point.0 - start.0;
            let dy = point.1 - start.1;
            let side = dx.abs().max(dy.abs());
            (start.0 + side * dx.signum(), start.1 + side * dy.signum())
        }
        Tool::Arrow | Tool::Line if square => {
            let dx = point.0 - start.0;
            let dy = point.1 - start.1;
            if dx.abs() > dy.abs() * 2 {
                (point.0, start.1)
            } else if dy.abs() > dx.abs() * 2 {
                (start.0, point.1)
            } else {
                let side = dx.abs().max(dy.abs());
                (start.0 + side * dx.signum(), start.1 + side * dy.signum())
            }
        }
        _ => point,
    }
}

fn refresh_preview(tab: &mut TabShot) {
    let flat = flatten(&tab.base, &tab.original, &tab.annotations);
    tab.preview = rgba_to_render_image(&flat);
}

fn write_shot(
    image: &ShotImage,
    path: &std::path::Path,
    project_root: &std::path::Path,
    avif_quality: bool,
) -> Result<(), String> {
    let ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("png")
        .to_ascii_lowercase();
    if ext == "avif" {
        let png = encode_png(image).ok_or_else(|| "PNG encode failed".to_string())?;
        let temp = project_root
            .join("temp")
            .join("images")
            .join("screenshot-avif.png");
        let _ = std::fs::create_dir_all(temp.parent().unwrap_or(project_root));
        std::fs::write(&temp, png).map_err(|err| err.to_string())?;
        let ffmpeg = project_root.join("ffmpeg.exe");
        let crf = if avif_quality { "18" } else { "28" };
        let status = std::process::Command::new(&ffmpeg)
            .args([
                "-y",
                "-i",
                &temp.display().to_string(),
                "-c:v",
                "libaom-av1",
                "-crf",
                crf,
                "-cpu-used",
                "4",
                &path.display().to_string(),
            ])
            .status()
            .map_err(|err| format!("{}: {err}", ffmpeg.display()))?;
        if !status.success() || !path.is_file() {
            return Err("AVIF encode failed".into());
        }
        return Ok(());
    }
    let bytes = if ext == "jpg" || ext == "jpeg" {
        encode_jpeg(image)
    } else {
        encode_png(image)
    }
    .ok_or_else(|| "encode failed".to_string())?;
    std::fs::write(path, bytes).map_err(|err| err.to_string())
}

fn next_dated_path(folder: &std::path::Path, ext: &str) -> PathBuf {
    let day = chrono_today();
    for index in 1..1000 {
        let path = folder.join(format!("{day}_{index:02}.{ext}"));
        if !path.exists() {
            return path;
        }
    }
    folder.join(format!("{day}_999.{ext}"))
}

fn chrono_today() -> String {
    // Local date without an extra crate: Windows `time` via std is UTC; good enough for the stem.
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = now / 86400;
    // Civil date from Unix day count (Howard Hinnant).
    let z = days as i64 + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let y = y + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

#[derive(Clone, Copy)]
struct Palette {
    window_bg: Hsla,
    titlebar_bg: Hsla,
    text: Hsla,
}

fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            window_bg: hexa(0x202020, 0.96),
            titlebar_bg: hexa(0x1c1c1c, 1.0),
            text: hexa(0xffffff, 0.94),
        }
    } else {
        Palette {
            window_bg: hexa(0xf3f3f3, 1.0),
            titlebar_bg: hexa(0xebebeb, 1.0),
            text: hexa(0x000000, 0.90),
        }
    }
}

/// Place a screenshot at native pixels when it fits, otherwise scale it down.
fn place_preview_window() {
    let (x, y, width, height) = hsk_win::work_area_at(0, 0);
    let area = hsk_win::WorkArea {
        x: x as f32,
        y: y as f32,
        width: width as f32,
        height: height as f32,
    };
    match hsk_win::compute_app_window_placement(area, hsk_win::STANDARD_WIDTH) {
        hsk_win::AppWindowPlacement::Maximize { .. } => {
            let _ = hsk_win::place_gpui_window(WINDOW_TITLE, x, y, width, height);
        }
        hsk_win::AppWindowPlacement::Windowed(rect) => {
            let _ = hsk_win::place_gpui_window(
                WINDOW_TITLE,
                rect.x.round() as i32,
                rect.y.round() as i32,
                rect.width.round() as i32,
                rect.height.round() as i32,
            );
        }
    }
}

fn preview_draw_rect(bounds: Bounds<Pixels>, img_w: u32, img_h: u32) -> Bounds<Pixels> {
    // One image pixel maps to one logical pixel; never upscale past native size.
    let native_w = img_w.max(1) as f32;
    let native_h = img_h.max(1) as f32;
    let bounds_w = f32::from(bounds.size.width).max(1.);
    let bounds_h = f32::from(bounds.size.height).max(1.);
    let fit = (bounds_w / native_w).min(bounds_h / native_h).min(1.0);
    let draw_w = native_w * fit;
    let draw_h = native_h * fit;
    let x = f32::from(bounds.origin.x) + (bounds_w - draw_w) * 0.5;
    let y = f32::from(bounds.origin.y) + (bounds_h - draw_h) * 0.5;
    Bounds::new(point(px(x), px(y)), size(px(draw_w), px(draw_h)))
}

fn hexa(hex: u32, a: f32) -> Hsla {
    let mut color = rgb(hex);
    color.a = a;
    color.into()
}

fn apply_theme(dark: bool, cx: &mut App) {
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
}

pub fn open_preview_window(
    dark: bool,
    icon_path: PathBuf,
    project_root: PathBuf,
    image: ShotImage,
    cx: &mut App,
) -> Task<anyhow::Result<(AnyWindowHandle, Entity<PreviewView>)>> {
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(crate::window_placement::app_window_bounds(cx));
    options.window_background = WindowBackgroundAppearance::Opaque;
    options.window_min_size = Some(size(px(860.), px(560.)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        if icon_path.is_file() {
            let _ = hsk_win::apply_window_icons(Some(icon_path.as_path()));
        }
        let caption_icon = crate::caption_chrome::caption_icon_path(&icon_path);
        let view =
            cx.new(|cx| PreviewView::new(dark, caption_icon, project_root, image, window, cx));
        PreviewView::install_close_guard(view.clone(), window, cx);
        let focus = view.read(cx).focus.clone();
        window.focus(&focus, cx);
        view
    });
    cx.spawn(async move |_| {
        let (handle, view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        place_preview_window();
        Ok((handle, view))
    })
}
