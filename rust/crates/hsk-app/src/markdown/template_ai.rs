//! Filling of empty template fields by AI from a text and pictures.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::input::Paste;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Textarea;
use gpui_kit::component::input::TextareaState;
use gpui_kit::component::theme::Theme;
use gpui_kit::component::Disableable as _;
use gpui_kit::*;

use super::template::{self, TemplateField, Values};
use crate::ai::ImagePart;
use crate::dialog_parts::{finish, main_text, open_dialog_with, wait_result};
use crate::identity_menu::{div, h_flex, v_flex};
use crate::picture_list::{PictureList, ZoneSize};

pub const TITLE: &str = "Fill template with AI";
const DESCRIPTION: &str = "Paste raw text and/or add screenshots (Kinopoisk, IMDb, book cards, etc.). AI fills empty template fields. Images are not attached to the note.";
pub const NO_FIELDS: &str =
    "No empty fields to fill. Clear a field (or set Score to its default) and try again.";
const PROMPT_KEY: &str = "markdown_template_fields_from_source";

/// Fields that AI may fill now.
pub fn candidates(fields: &[TemplateField], values: &Values) -> Vec<TemplateField> {
    fields
        .iter()
        .filter(|field| {
            let value = values.get(&field.name).map_or("", String::as_str);
            template::is_ai_candidate(field, value)
        })
        .cloned()
        .collect()
}

/// Run an AI request under a toast with a cancel button. `None` means cancelled.
pub fn run<T: Send + 'static>(
    cx: &mut App,
    message: &str,
    job: impl FnOnce() -> Result<T, String> + Send + 'static,
    then: impl FnOnce(&mut App, Option<Result<T, String>>) + 'static,
) {
    let (cancel, toast) = crate::toast::begin_http(cx, message);
    cx.spawn(async move |cx| {
        let token = cancel.clone();
        let result = cx
            .background_executor()
            .spawn(async move {
                crate::job_cancel::install(&token);
                let result = job();
                crate::job_cancel::clear();
                result
            })
            .await;
        cx.update(|cx| {
            let cancelled = crate::toast::finish_http(cx, toast, &cancel);
            then(cx, (!cancelled).then_some(result));
        });
    })
    .detach();
}

/// Ask AI for the values of `fields`.
pub fn request(
    cx: &mut App,
    root: PathBuf,
    fields: Vec<TemplateField>,
    text: String,
    images: Vec<ImagePart>,
    then: impl FnOnce(&mut App, Option<Result<Values, String>>) + 'static,
) {
    let job = move || {
        let list: Vec<String> = fields
            .iter()
            .map(|field| format!("- {} ({})", field.name, field.kind))
            .collect();
        let vars = [("FIELDS", list.join("\n")), ("RAW_DATA", text)];
        let vars = [
            (vars[0].0, vars[0].1.as_str()),
            (vars[1].0, vars[1].1.as_str()),
        ];
        let answer = crate::ai::build_prompt(&root, PROMPT_KEY, &vars)
            .and_then(|prompt| crate::ai::ask(&root, &prompt, &images, None))
            .map_err(|err| format!("{err:#}"))?;
        let mut values = template::parse_ai_values(&answer)
            .map_err(|err| format!("Could not parse AI response:\n{err}"))?;
        values.retain(|name, value| {
            !value.trim().is_empty() && fields.iter().any(|field| field.name == *name)
        });
        if values.is_empty() {
            return Err("AI returned no field values.".into());
        }
        Ok(values)
    };
    run(cx, "Fill with AI…", job, then);
}

/// Text and pictures for a request.
pub struct Source {
    pub text: String,
    pub images: Vec<PathBuf>,
    /// The user wants to type the result instead of asking AI.
    pub manual: bool,
}

/// Texts of the window that collects a [`Source`].
#[derive(Clone, Copy)]
pub struct SourceTexts {
    pub title: &'static str,
    pub description: &'static str,
    pub placeholder: &'static str,
    /// Label of the button that skips AI.
    pub manual: Option<&'static str>,
}

/// Pictures that are in the window from the start.
pub enum StartImages {
    None,
    Clipboard,
    Files(Vec<PathBuf>),
    Png(Vec<u8>),
}

/// Bytes with a MIME type, as the AI module expects them.
pub fn read_image(path: &Path) -> Result<ImagePart, String> {
    let bytes = std::fs::read(path).map_err(|err| format!("{}: {err}", path.display()))?;
    Ok((bytes, "image/png".into()))
}

struct SourceView {
    texts: SourceTexts,
    text: Entity<TextareaState>,
    pictures: Entity<PictureList>,
    focus: FocusHandle,
    tx: Sender<Source>,
}

impl Render for SourceView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl SourceView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let source = self.source(cx);
        let empty = source.text.is_empty() && source.images.is_empty();
        let (zone, buttons) = self
            .pictures
            .update(cx, |list, cx| (list.zone(cx), list.buttons(cx)));
        v_flex()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(crate::text_result::close_on_escape)
            .capture_action(cx.listener(|this, _: &Paste, _, cx| {
                // A text goes into the field, a picture into the list.
                let has_text = cx
                    .read_from_clipboard()
                    .and_then(|item| item.text())
                    .is_some_and(|text| !text.is_empty());
                if !has_text && this.pictures.update(cx, PictureList::paste) {
                    cx.stop_propagation();
                }
            }))
            .bg(crate::dialog_chrome::fill(cx))
            .child(crate::dialog_chrome::title_bar(
                format!("{} - Harrix Swiss Knife", self.texts.title),
                window,
                cx,
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_3()
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_sm()
                            .text_color(main_text(dark))
                            .child(self.texts.description),
                    )
                    .child(
                        div().flex_shrink_0().w_full().h(px(140.)).child(
                            Textarea::new(&self.text)
                                .h_full()
                                .w_full()
                                .bg(crate::field_chrome::field_fill(cx)),
                        ),
                    )
                    .child(zone)
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .gap_2()
                            .children(buttons)
                            .child(div().flex_1())
                            .child(
                                Button::new("ai-source-cancel")
                                    .icon(LucideIcon::X)
                                    .label("Cancel")
                                    .on_click(|_, window, _| window.remove_window()),
                            )
                            .children(self.texts.manual.map(|label| {
                                Button::new("ai-source-manual")
                                    .icon(LucideIcon::Pencil)
                                    .label(label)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let mut source = this.source(cx);
                                        source.manual = true;
                                        finish(&this.tx, source, window);
                                    }))
                            }))
                            .child(
                                Button::new("ai-source-send")
                                    .primary()
                                    .icon(LucideIcon::Sparkles)
                                    .label("Send to AI")
                                    .disabled(empty)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let source = this.source(cx);
                                        finish(&this.tx, source, window);
                                    })),
                            ),
                    ),
            )
    }

    fn source(&self, cx: &App) -> Source {
        Source {
            text: self.text.read(cx).value().trim().to_string(),
            images: self.pictures.read(cx).paths(),
            manual: false,
        }
    }
}

/// Ask for a text and pictures. Nothing happens on cancel.
pub fn ask_source(
    cx: &mut App,
    dark: bool,
    start: PathBuf,
    then: impl FnOnce(&mut App, Source) + 'static,
) {
    let texts = SourceTexts {
        title: TITLE,
        description: DESCRIPTION,
        placeholder: "Optional notes, copied titles, URLs…",
        manual: None,
    };
    ask_source_with(cx, dark, start, texts, StartImages::None, then);
}

/// Same window with other texts and pictures that are already there.
pub fn ask_source_with(
    cx: &mut App,
    dark: bool,
    start: PathBuf,
    texts: SourceTexts,
    images: StartImages,
    then: impl FnOnce(&mut App, Source) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let build = move |focus, window: &mut Window, cx: &mut Context<SourceView>| {
        let text = cx.new(|cx| TextareaState::new(window, cx).placeholder(texts.placeholder));
        text.read(cx).focus_handle(cx).focus(window, cx);
        let pictures = cx.new(|cx| {
            let mut list = PictureList::new(start, false, ZoneSize::Fill);
            match images {
                StartImages::None => {}
                StartImages::Clipboard => {
                    list.paste(cx);
                }
                StartImages::Files(paths) => list.add(paths, cx),
                StartImages::Png(png) => list.add_png(&png, cx),
            }
            list
        });
        cx.observe(&pictures, |_, _, cx| cx.notify()).detach();
        cx.observe(&text, |_, _, cx| cx.notify()).detach();
        SourceView {
            texts,
            text,
            pictures,
            focus,
            tx,
        }
    };
    open_dialog_with(cx, dark, texts.title, 720., 620., build);
    wait_result(cx, rx, |cx, source| {
        if let Some(source) = source {
            then(cx, source);
        }
    });
}
