//! Small windows of the screenshot editor: picked color, custom size, and AI note.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{InputEvent, InputState, NumberInput, Textarea, TextareaState};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::Disableable as _;
use gpui_kit::*;

use super::annotate::to_hex;
use super::canvas_paint::to_hsla;
use crate::identity_menu::{div, h_flex, v_flex};

const COLOR_TITLE: &str = "Color";
const SIZE_TITLE: &str = "Reduce size";
const NOTE_TITLE: &str = "Ask AI";

pub type ColorWindow = (AnyWindowHandle, Entity<ColorInfo>);

fn open<V: Render>(
    cx: &mut App,
    dark: bool,
    title: &'static str,
    extent: (f32, f32),
    modal: bool,
    resizable: bool,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
) -> Task<Result<(AnyWindowHandle, Entity<V>)>> {
    let bounds = Bounds::centered(None, size(px(extent.0), px(extent.1)), cx);
    let options = match (modal, resizable) {
        (true, true) => crate::dialog_chrome::resizable_window_options(bounds, title),
        (true, false) => crate::dialog_chrome::window_options(bounds, title),
        (false, true) => crate::dialog_chrome::resizable_nonmodal_window_options(bounds, title),
        (false, false) => crate::dialog_chrome::nonmodal_window_options(bounds, title),
    };
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        crate::dialog_chrome::apply_taskbar_chrome(window, cx, title);
        let mode = if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        Theme::change(mode, None, cx);
        crate::fonts::apply_ui_font(cx);
        cx.new(|cx| build(window, cx))
    });
    cx.spawn(async move |_| open.await.map_err(|err| anyhow::anyhow!("{err:#}")))
}

fn cancel_button(id: &'static str) -> Button {
    Button::new(id)
        .icon(LucideIcon::X)
        .label("Cancel")
        .on_click(|_, window, _| window.remove_window())
}

fn ok_button(id: &'static str) -> Button {
    Button::new(id)
        .primary()
        .icon(LucideIcon::CircleCheck)
        .label("OK")
}

/// Text forms of a color, in the order of the window.
fn color_formats(color: [u8; 4]) -> [(&'static str, String); 6] {
    let [r, g, b, _] = color;
    let (red, green, blue) = (
        f64::from(r) / 255.,
        f64::from(g) / 255.,
        f64::from(b) / 255.,
    );
    let max = red.max(green).max(blue);
    let min = red.min(green).min(blue);
    let delta = max - min;
    let hue = if delta == 0. {
        0.
    } else if max == red {
        60. * ((green - blue) / delta).rem_euclid(6.)
    } else if max == green {
        60. * ((blue - red) / delta + 2.)
    } else {
        60. * ((red - green) / delta + 4.)
    };
    let light = (max + min) / 2.;
    let ratio = |part: f64, whole: f64| if whole <= 0. { 0. } else { part / whole };
    let hsl_s = ratio(delta, 1. - (2. * light - 1.).abs());
    let hsv_s = ratio(delta, max);
    let percent = |value: f64| (value * 100.).round() as i32;
    let ink = |value: f64| percent(ratio(max - value, max));
    let hue = (hue.round() as i32) % 360;
    [
        ("HEX", to_hex(color)),
        ("RGB", format!("rgb({r}, {g}, {b})")),
        (
            "HSL",
            format!("hsl({hue}, {}%, {}%)", percent(hsl_s), percent(light)),
        ),
        (
            "HSV",
            format!("hsv({hue}, {}%, {}%)", percent(hsv_s), percent(max)),
        ),
        (
            "CMYK",
            format!(
                "cmyk({}%, {}%, {}%, {}%)",
                ink(red),
                ink(green),
                ink(blue),
                percent(1. - max)
            ),
        ),
        ("RGBA", format!("rgba({r}, {g}, {b}, 1)")),
    ]
}

/// Copyable formats of the last picked color.
pub struct ColorInfo {
    color: [u8; 4],
    status: SharedString,
}

pub fn open_color_info(
    cx: &mut App,
    dark: bool,
    color: [u8; 4],
) -> Task<Result<(AnyWindowHandle, Entity<ColorInfo>)>> {
    open(
        cx,
        dark,
        COLOR_TITLE,
        (380., 400.),
        false,
        false,
        move |_, _| ColorInfo {
            color,
            status: "HEX copied to clipboard".into(),
        },
    )
}

impl ColorInfo {
    pub fn show(&mut self, color: [u8; 4], cx: &mut Context<Self>) {
        self.color = color;
        self.status = "HEX copied to clipboard".into();
        cx.notify();
    }
}

impl Render for ColorInfo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::global(cx);
        let (border, muted) = (theme.border, theme.muted_foreground);
        let rows = color_formats(self.color).map(|(label, text)| {
            let copied = text.clone();
            h_flex()
                .w_full()
                .gap_2()
                .items_center()
                .child(div().w(px(48.)).text_sm().text_right().child(label))
                .child(
                    div()
                        .flex_1()
                        .h(px(32.))
                        .px_2()
                        .flex()
                        .items_center()
                        .border_1()
                        .border_color(border)
                        .rounded(px(4.))
                        .text_sm()
                        .font_family(crate::fonts::MONO_FONT_FAMILY)
                        .child(text),
                )
                .child(
                    Button::new(SharedString::from(format!("copy-{label}")))
                        .ghost()
                        .icon(LucideIcon::ClipboardCopy)
                        .tooltip(format!("Copy {label} to clipboard"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            crate::toast::copy_text(cx, copied.clone());
                            this.status = format!("Copied {copied}").into();
                            cx.notify();
                        })),
                )
        });
        let content = v_flex()
            .text_color(theme.foreground)
            .child(crate::dialog_chrome::title_bar(COLOR_TITLE, window, cx))
            .child(
                v_flex()
                    .p_4()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_3()
                            .items_start()
                            .child(
                                div()
                                    .size(px(56.))
                                    .rounded(px(4.))
                                    .border_1()
                                    .border_color(border)
                                    .bg(to_hsla(self.color)),
                            )
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .font_weight(FontWeight::BOLD)
                                            .child(to_hex(self.color)),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(muted)
                                            .child(self.status.clone()),
                                    ),
                            ),
                    )
                    .children(rows)
                    .child(
                        h_flex().w_full().justify_end().child(
                            Button::new("color-close")
                                .icon(LucideIcon::X)
                                .label("Close")
                                .on_click(|_, window, _| window.remove_window()),
                        ),
                    ),
            );
        let content = crate::dialog_chrome::fit_height(content, 720., window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

type SizeDone = Box<dyn FnOnce(u32, u32, &mut App)>;

struct SizeDialog {
    source: (u32, u32),
    width: Entity<InputState>,
    height: Entity<InputState>,
    keep_ratio: bool,
    done: Option<SizeDone>,
    _events: [Subscription; 2],
}

/// Ask for a smaller size. `done` runs only after OK.
pub fn open_size_dialog(
    cx: &mut App,
    dark: bool,
    source: (u32, u32),
    done: impl FnOnce(u32, u32, &mut App) + 'static,
) {
    let done: SizeDone = Box::new(done);
    let build = move |window: &mut Window, cx: &mut Context<SizeDialog>| {
        let mut field = |value: u32, max: u32| {
            cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(value.to_string())
                    .min(1.)
                    .max(f64::from(max))
                    .step(1.)
            })
        };
        let width = field(source.0, source.0);
        let height = field(source.1, source.1);
        let events = [
            cx.subscribe_in(&width, window, |this, _, event, window, cx| {
                this.edited(true, event, window, cx);
            }),
            cx.subscribe_in(&height, window, |this, _, event, window, cx| {
                this.edited(false, event, window, cx);
            }),
        ];
        SizeDialog {
            source,
            width,
            height,
            keep_ratio: true,
            done: Some(done),
            _events: events,
        }
    };
    open(cx, dark, SIZE_TITLE, (360., 230.), true, false, build).detach();
}

/// Other side of a size that keeps the proportions of `source`.
fn paired(value: u32, source: u32, other: u32) -> u32 {
    let scaled = f64::from(value) * f64::from(other) / f64::from(source.max(1));
    (scaled.round() as u32).clamp(1, other.max(1))
}

impl SizeDialog {
    fn edited(
        &mut self,
        is_width: bool,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {}
            InputEvent::PressEnter { .. } => return self.accept(window, cx),
            _ => return,
        }
        cx.notify();
        let (from, to, source, other) = if is_width {
            (&self.width, &self.height, self.source.0, self.source.1)
        } else {
            (&self.height, &self.width, self.source.1, self.source.0)
        };
        // Only the field being typed drives the other one.
        if !self.keep_ratio || to.read(cx).focus_handle(cx).is_focused(window) {
            return;
        }
        let Ok(value) = from.read(cx).value().trim().parse::<u32>() else {
            return;
        };
        let text = paired(value.min(source), source, other).to_string();
        if to.read(cx).value().as_ref() != text {
            to.update(cx, |input, cx| input.set_value(text, window, cx));
        }
    }

    fn chosen(&self, cx: &App) -> Option<(u32, u32)> {
        let read = |field: &Entity<InputState>| field.read(cx).value().trim().parse::<u32>().ok();
        let (width, height) = (read(&self.width)?, read(&self.height)?);
        let fits = (1..=self.source.0).contains(&width) && (1..=self.source.1).contains(&height);
        (fits && (width, height) != self.source).then_some((width, height))
    }

    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((width, height)) = self.chosen(cx) else {
            return;
        };
        window.remove_window();
        if let Some(done) = self.done.take() {
            cx.defer(move |cx| done(width, height, cx));
        }
    }
}

impl Render for SizeDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::global(cx);
        let foreground = theme.foreground;
        let field_fill = crate::field_chrome::field_fill(cx);
        let row = |label: &'static str, field: &Entity<InputState>| {
            h_flex()
                .gap_2()
                .items_center()
                .child(div().w(px(56.)).text_sm().child(label))
                .child(
                    div()
                        .w(px(160.))
                        .child(NumberInput::new(field).bg(field_fill)),
                )
                .child(div().text_sm().child("px"))
        };
        let content = v_flex()
            .text_color(foreground)
            .on_key_down(|event: &KeyDownEvent, window, _| {
                if event.keystroke.key == "escape" {
                    window.remove_window();
                }
            })
            .child(crate::dialog_chrome::title_bar(SIZE_TITLE, window, cx))
            .child(
                v_flex()
                    .p_4()
                    .gap_2()
                    .child(row("Width", &self.width))
                    .child(row("Height", &self.height))
                    .child(
                        Checkbox::new("size-ratio")
                            .label("Keep aspect ratio")
                            .checked(self.keep_ratio)
                            .on_click(cx.listener(|this, on: &bool, _, cx| {
                                this.keep_ratio = *on;
                                cx.notify();
                            })),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .gap_2()
                            .justify_end()
                            .child(cancel_button("size-cancel"))
                            .child(
                                ok_button("size-ok")
                                    .disabled(self.chosen(cx).is_none())
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.accept(window, cx);
                                    })),
                            ),
                    ),
            );
        let content = crate::dialog_chrome::fit_height(content, 720., window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

type NoteDone = Box<dyn FnOnce(String, &mut App)>;

struct NoteDialog {
    note: Entity<TextareaState>,
    done: Option<NoteDone>,
    _events: Subscription,
}

/// Ask for a note to send with the screenshot. Empty notes are ignored.
pub fn open_note_dialog(cx: &mut App, dark: bool, done: impl FnOnce(String, &mut App) + 'static) {
    let done: NoteDone = Box::new(done);
    let build = move |window: &mut Window, cx: &mut Context<NoteDialog>| {
        let note = cx.new(|cx| TextareaState::new(window, cx));
        note.update(cx, |note, cx| note.focus(window, cx));
        let events = cx.subscribe_in(&note, window, |this, _, event, window, cx| match event {
            InputEvent::Change => cx.notify(),
            InputEvent::PressEnter {
                secondary: true, ..
            } => this.accept(window, cx),
            _ => {}
        });
        NoteDialog {
            note,
            done: Some(done),
            _events: events,
        }
    };
    open(cx, dark, NOTE_TITLE, (460., 300.), true, true, build).detach();
}

impl NoteDialog {
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let note = self.note.read(cx).value().trim().to_string();
        if note.is_empty() {
            return;
        }
        window.remove_window();
        if let Some(done) = self.done.take() {
            cx.defer(move |cx| done(note, cx));
        }
    }
}

impl Render for NoteDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::global(cx);
        let empty = self.note.read(cx).value().trim().is_empty();
        let content = v_flex()
            .text_color(theme.foreground)
            .on_key_down(|event: &KeyDownEvent, window, _| {
                if event.keystroke.key == "escape" {
                    window.remove_window();
                }
            })
            .child(crate::dialog_chrome::title_bar(NOTE_TITLE, window, cx))
            .child(
                v_flex()
                    .p_4()
                    .gap_2()
                    .child(div().text_sm().child("Note for the AI:"))
                    .child(
                        Textarea::new(&self.note)
                            .h(px(150.))
                            .bg(crate::field_chrome::field_fill(cx)),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .gap_2()
                            .justify_end()
                            .child(cancel_button("note-cancel"))
                            .child(ok_button("note-ok").disabled(empty).on_click(cx.listener(
                                |this, _, window, cx| {
                                    this.accept(window, cx);
                                },
                            ))),
                    ),
            );
        let content = crate::dialog_chrome::fit_height(content, 720., window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

#[cfg(test)]
mod tests {
    // `gpui_kit::*` brings its own `test` macro.
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn color_formats_match_known_values() {
        let texts = color_formats([0xDE, 0x2B, 0x26, 255]).map(|(_, text)| text);
        assert_eq!(texts[0], "#de2b26");
        assert_eq!(texts[1], "rgb(222, 43, 38)");
        assert_eq!(texts[2], "hsl(2, 74%, 51%)");
        assert_eq!(texts[3], "hsv(2, 83%, 87%)");
        assert_eq!(texts[4], "cmyk(0%, 81%, 83%, 13%)");
        assert_eq!(texts[5], "rgba(222, 43, 38, 1)");
        let black = color_formats([0, 0, 0, 255]).map(|(_, text)| text);
        assert_eq!(black[4], "cmyk(0%, 0%, 0%, 100%)");
    }

    #[test]
    fn paired_side_keeps_the_ratio() {
        assert_eq!(paired(500, 1000, 600), 300);
        assert_eq!(paired(1, 4000, 10), 1);
    }
}
