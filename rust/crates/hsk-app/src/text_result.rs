//! Small GPUI window that shows AI / OCR text and copies it to the clipboard.

use std::path::PathBuf;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::theme::{Theme, ThemeMode};

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Scroll offset below the end of any log.
const LOG_END: f64 = -1e9;
const RESULT_PAD: f32 = 12.;
const PICTURE_MIN: f32 = 220.;
const TEXT_MIN: f32 = 320.;
const PICTURE_SHARE: f32 = 0.42;

struct ResultView {
    title: String,
    body: Entity<TextareaState>,
    translation: Option<Entity<TextareaState>>,
    extra: String,
    markdown: bool,
    /// Log with a table aligned by spaces, or with a folder tree.
    mono: bool,
    folder: Option<std::path::PathBuf>,
    save_name: String,
    dark: bool,
    root: Option<std::path::PathBuf>,
    offer_translate: bool,
    pictures: Vec<PathBuf>,
    picture_index: usize,
    picture: Option<crate::beat_saber::lightbox::Raster>,
    picture_loading: bool,
    lightbox: Option<Entity<crate::beat_saber::lightbox::Lightbox>>,
    picture_share: f32,
    split_drag: Option<crate::splitter::Drag>,
}

impl Render for ResultView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl ResultView {
    fn load_picture(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.pictures.get(self.picture_index).cloned() else {
            self.picture = None;
            self.picture_loading = false;
            return;
        };
        self.picture_loading = true;
        cx.spawn(async move |this, cx| {
            let raster = cx
                .background_executor()
                .spawn(async move { crate::beat_saber::lightbox::load_raster(&path, 2560) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.picture = raster;
                this.picture_loading = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn drag_split(&mut self, event: &MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        let Some(drag) = self.split_drag else {
            return;
        };
        let Some(x) = crate::splitter::move_x(event) else {
            self.end_split(cx);
            return;
        };
        let available = result_split_width(window);
        let next = crate::splitter::clamp_size(
            drag.start_size + (x - drag.start),
            PICTURE_MIN,
            available - TEXT_MIN,
        );
        self.picture_share = (next / available.max(1.)).clamp(0.2, 0.75);
        cx.notify();
    }

    fn end_split(&mut self, cx: &mut Context<Self>) {
        if self.split_drag.take().is_some() {
            cx.notify();
        }
    }

    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let copy = self.body.read(cx).value().to_string();
        let translation = self
            .translation
            .as_ref()
            .map(|entity| entity.read(cx).value().to_string());
        let save_text = match &translation {
            Some(translated) => format!("{copy}\n\n---\n\n{translated}"),
            None => copy.clone(),
        };
        let folder = self.folder.clone();
        let show_markdown = self.markdown && translation.is_none();
        let rendered = show_markdown.then(|| markdown_view(&copy, self.dark));
        let multiline = copy.trim().lines().count() > 1
            || translation
                .as_ref()
                .is_some_and(|text| text.trim().lines().count() > 1);
        let panes = if let Some(translated) = &self.translation {
            h_flex()
                .flex_1()
                .min_h_0()
                .items_stretch()
                .gap_2()
                .child(result_pane("Original", &self.body, cx))
                .child(result_pane("Translation", translated, cx))
                .into_any_element()
        } else {
            v_flex()
                .flex_1()
                .min_h_0()
                .gap_2()
                .when_some(rendered, |el, view| {
                    el.child(
                        div()
                            .id("result-markdown")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(view),
                    )
                })
                .when(self.mono, |el| {
                    el.font_family(crate::fonts::MONO_FONT_FAMILY)
                })
                .child(fill_textarea(&self.body, cx))
                .into_any_element()
        };
        let body = if self.pictures.is_empty() {
            panes
        } else {
            self.render_picture_split(panes, window, cx)
        };
        v_flex()
            .relative()
            .size_full()
            .bg(crate::dialog_chrome::fill(cx))
            .on_key_down(close_on_escape)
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
                    .child(body)
                    .when(!self.extra.is_empty(), |el| {
                        el.child(div().flex_shrink_0().text_sm().child(self.extra.clone()))
                    })
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .gap_2()
                            .justify_end()
                            .when(multiline, |row| {
                                row.child(
                                    Button::new("result-single")
                                        .icon(LucideIcon::RemoveFormatting)
                                        .label("To single line")
                                        .tooltip("To single line")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            let collapsed = collapse_to_single_line(
                                                &this.body.read(cx).value(),
                                            );
                                            this.body.update(cx, |input, cx| {
                                                input.set_value(collapsed, window, cx);
                                            });
                                            if let Some(translated) = &this.translation {
                                                let collapsed = collapse_to_single_line(
                                                    &translated.read(cx).value(),
                                                );
                                                translated.update(cx, |input, cx| {
                                                    input.set_value(collapsed, window, cx);
                                                });
                                            }
                                            this.markdown = false;
                                            this.extra = "Converted to single line".into();
                                            cx.notify();
                                        })),
                                )
                            })
                            .when(self.offer_translate && self.translation.is_none(), |row| {
                                row.child(
                                    Button::new("result-translate")
                                        .icon(LucideIcon::Languages)
                                        .label("Translate")
                                        .tooltip("Translate")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            let Some(root) = this.root.clone() else {
                                                return;
                                            };
                                            let original = this.body.read(cx).value().to_string();
                                            let dark = this.dark;
                                            let pictures = this.pictures.clone();
                                            window.remove_window();
                                            translate_result(cx, root, dark, original, pictures);
                                        })),
                                )
                            })
                            .child(
                                Button::new("result-copy")
                                    .icon(LucideIcon::ClipboardCopy)
                                    .label("Copy")
                                    .tooltip("Copy")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        crate::toast::copy_text(cx, copy.clone());
                                        this.extra = "Copied".into();
                                        cx.notify();
                                    })),
                            )
                            .when_some(translation.clone(), |row, translated| {
                                row.child(
                                    Button::new("result-copy-translation")
                                        .icon(LucideIcon::ClipboardCopy)
                                        .label("Copy translation")
                                        .tooltip("Copy translation")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            crate::toast::copy_text(cx, translated.clone());
                                            this.extra = "Copied translation".into();
                                            cx.notify();
                                        })),
                                )
                            })
                            .child(
                                Button::new("result-save")
                                    .icon(LucideIcon::Save)
                                    .label("Save")
                                    .tooltip("Save Markdown")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        save_markdown(
                                            cx,
                                            save_text.clone(),
                                            this.folder.clone(),
                                            this.save_name.clone(),
                                        );
                                        this.extra = "Save…".into();
                                        cx.notify();
                                    })),
                            )
                            .when_some(folder, |el, folder| {
                                el.child(
                                    Button::new("result-folder")
                                        .icon(LucideIcon::FolderOpen)
                                        .label("Open folder")
                                        .tooltip("Open folder")
                                        .on_click(move |_, _, _| {
                                            let _ = std::process::Command::new("explorer")
                                                .arg(&folder)
                                                .spawn();
                                        }),
                                )
                            })
                            .child(
                                Button::new("result-ok")
                                    .primary()
                                    .icon(LucideIcon::CircleCheck)
                                    .label("OK")
                                    .tooltip("OK")
                                    .on_click(|_, window, _| window.remove_window()),
                            ),
                    ),
            )
            .children(self.lightbox.clone())
            .into_any_element()
    }

    fn render_picture_split(
        &mut self,
        panes: AnyElement,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let available = result_split_width(window);
        let picture_w = crate::splitter::clamp_size(
            self.picture_share * available,
            PICTURE_MIN,
            available - TEXT_MIN,
        );
        let picture_h = (f32::from(window.viewport_size().height)
            - crate::caption_chrome::CAPTION_ROW_PX
            - RESULT_PAD * 2.
            - 72.)
            .max(120.);
        let picture = match &self.picture {
            Some(picture) => {
                let (width, height) = fit_preview(picture, picture_w, picture_h);
                img(picture.image.clone())
                    .w(px(width))
                    .h(px(height))
                    .into_any_element()
            }
            None => div()
                .text_sm()
                .child(if self.picture_loading {
                    "Loading…"
                } else {
                    "Could not load image."
                })
                .into_any_element(),
        };
        let pictures = self.pictures.clone();
        let picture_index = self.picture_index;
        let can_preview = self.picture.is_some();
        let picture_start = picture_w;
        let many = self.pictures.len() > 1;
        h_flex()
            .id("result-panes")
            .flex_1()
            .min_h_0()
            .items_stretch()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.end_split(cx);
                }),
            )
            .child(
                v_flex()
                    .w(px(picture_w))
                    .flex_shrink_0()
                    .h_full()
                    .gap_1()
                    .when(many, |el| {
                        el.child(div().flex_shrink_0().text_sm().child(format!(
                            "{} / {}",
                            picture_index + 1,
                            pictures.len()
                        )))
                    })
                    .child(
                        div()
                            .id("result-picture")
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .overflow_hidden()
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(can_preview, |el| {
                                el.cursor_pointer()
                                    .tooltip(crate::tooltip::hover("Double-click to preview"))
                                    .on_click(cx.listener(
                                        move |this, event: &ClickEvent, window, cx| {
                                            if event.click_count() == 2 {
                                                crate::beat_saber::lightbox::open(
                                                    this,
                                                    |view| &mut view.lightbox,
                                                    pictures.clone(),
                                                    picture_index,
                                                    window,
                                                    cx,
                                                );
                                            }
                                        },
                                    ))
                            })
                            .child(picture),
                    ),
            )
            .child(crate::splitter::handle(
                "result-split",
                rgb(0x3A_78_BC).into(),
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        0,
                        0,
                        picture_start,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(
                v_flex()
                    .flex_1()
                    .min_w(px(TEXT_MIN))
                    .h_full()
                    .min_h_0()
                    .child(panes),
            )
            .into_any_element()
    }
}

fn result_split_width(window: &Window) -> f32 {
    (f32::from(window.viewport_size().width) - RESULT_PAD * 2. - crate::splitter::HANDLE_PX).max(1.)
}

/// Fit the source picture into the pane. A larger pane grows the picture with it.
fn fit_preview(
    picture: &crate::beat_saber::lightbox::Raster,
    max_width: f32,
    max_height: f32,
) -> (f32, f32) {
    if picture.width <= 0. || picture.height <= 0. || max_width <= 0. || max_height <= 0. {
        return (0., 0.);
    }
    let scale = (max_width / picture.width).min(max_height / picture.height);
    (picture.width * scale, picture.height * scale)
}

/// Stretch a result textarea to the remaining pane height.
pub(crate) fn fill_textarea(state: &Entity<TextareaState>, cx: &App) -> impl IntoElement {
    div().flex_1().min_h_0().w_full().min_w_0().child(
        Textarea::new(state)
            .h_full()
            .w_full()
            .bg(crate::field_chrome::field_fill(cx)),
    )
}

fn result_pane(label: &'static str, state: &Entity<TextareaState>, cx: &App) -> impl IntoElement {
    v_flex()
        .flex_1()
        .h_full()
        .min_h_0()
        .min_w_0()
        .gap_1()
        .child(div().flex_shrink_0().text_sm().child(label))
        .child(fill_textarea(state, cx))
}

fn collapse_to_single_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn translate_result(
    cx: &mut App,
    root: std::path::PathBuf,
    dark: bool,
    original: String,
    pictures: Vec<PathBuf>,
) {
    let source = original.trim().to_string();
    if source.is_empty() {
        return;
    }
    let (cancel, toast) = crate::toast::begin_http(cx, "Translating…");
    cx.spawn(async move |cx| {
        let root_job = root.clone();
        let text = source.clone();
        let job_cancel = cancel.clone();
        let result = cx
            .background_executor()
            .spawn(async move {
                crate::job_cancel::install(&job_cancel);
                let outcome = {
                    let code = crate::ai::local_language_code(&root_job);
                    let name = crate::ai::local_language_name(&code);
                    crate::ai::build_prompt(
                        &root_job,
                        "text_translate_to_local",
                        &[
                            ("TEXT", text.as_str()),
                            ("LOCAL_LANGUAGE", name),
                            ("LOCAL_LANGUAGE_CODE", code.as_str()),
                        ],
                    )
                    .and_then(|prompt| crate::ai::ask(&root_job, &prompt, &[], None))
                };
                crate::job_cancel::clear();
                outcome
            })
            .await;
        let _ = cx.update(|cx| {
            if crate::toast::finish_http(cx, toast, &cancel) {
                return;
            }
            match result {
                Ok(translated) if !translated.trim().is_empty() => {
                    show_ai_result(
                        cx,
                        root,
                        dark,
                        "Recognized text + translation",
                        &source,
                        Some(translated),
                        None,
                        None,
                        pictures,
                    );
                }
                Ok(_) => show_text(cx, dark, "Translate", "AI returned an empty translation"),
                Err(err) => show_text(cx, dark, "BotHub Error", &format!("{err:#}")),
            }
        });
    })
    .detach();
}

/// Whether `text` has a dash ruler, as under the header of a space-aligned table.
fn has_aligned_table(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.trim();
        line.len() >= 20 && line.bytes().all(|byte| byte == b'-')
    })
}

/// Whether `text` is a folder tree drawn with box characters.
fn has_tree(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.trim_start_matches(['│', ' ', '\u{a0}']);
        line.starts_with("├─") || line.starts_with("└─")
    })
}

fn looks_like_markdown(text: &str) -> bool {
    text.lines().any(|line| {
        let trimmed = line.trim_start();
        trimmed.starts_with('#')
            || trimmed.starts_with("- ")
            || trimmed.starts_with("* ")
            || trimmed.starts_with("```")
            || trimmed.contains("**")
    })
}

fn markdown_view(text: &str, dark: bool) -> AnyElement {
    let ink = if dark {
        rgb(0xF3_F3_F3)
    } else {
        rgb(0x1A_1A_1A)
    };
    let mut col = v_flex().gap_1().w_full().text_color(ink);
    let mut in_code = false;
    let mut code = String::new();
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            if in_code {
                col = col.child(
                    div()
                        .w_full()
                        .p_2()
                        .rounded_md()
                        .bg(if dark {
                            rgb(0x2A_2A_2A)
                        } else {
                            rgb(0xF5_F5_F5)
                        })
                        .text_sm()
                        .text_color(if dark {
                            rgb(0xF3_F3_F3)
                        } else {
                            rgb(0x1A_1A_1A)
                        })
                        .child(code.clone()),
                );
                code.clear();
                in_code = false;
            } else {
                in_code = true;
            }
            continue;
        }
        if in_code {
            if !code.is_empty() {
                code.push('\n');
            }
            code.push_str(line);
            continue;
        }
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("### ") {
            col = col.child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(plain_md(rest)),
            );
        } else if let Some(rest) = trimmed.strip_prefix("## ") {
            col = col.child(
                div()
                    .text_base()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(plain_md(rest)),
            );
        } else if let Some(rest) = trimmed.strip_prefix("# ") {
            col = col.child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::BOLD)
                    .child(plain_md(rest)),
            );
        } else if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            col = col.child(div().text_sm().child(format!("• {}", plain_md(rest))));
        } else if trimmed.is_empty() {
            col = col.child(div().h(px(6.)));
        } else {
            col = col.child(div().text_sm().child(plain_md(trimmed)));
        }
    }
    if in_code && !code.is_empty() {
        col = col.child(div().text_sm().child(code));
    }
    col.into_any_element()
}

fn plain_md(text: &str) -> String {
    text.replace("**", "").replace('`', "")
}

fn save_markdown(
    cx: &mut App,
    text: String,
    folder: Option<std::path::PathBuf>,
    save_name: String,
) {
    let start = folder.unwrap_or_else(std::env::temp_dir);
    let suggested = if save_name.trim().is_empty() {
        "result.md".to_string()
    } else {
        save_name
    };
    let rx = cx.prompt_for_new_path(&start, Some(&suggested));
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(mut path))) = rx.await else {
            return;
        };
        if path.extension().is_none() {
            path.set_extension("md");
        }
        let mut body = text;
        if !body.ends_with('\n') {
            body.push('\n');
        }
        let name = path
            .file_name()
            .and_then(|item| item.to_str())
            .unwrap_or("result.md")
            .to_string();
        let saved = std::fs::write(&path, body).is_ok();
        let _ = cx.update(|cx| {
            if saved {
                crate::toast::show(cx, &format!("Saved: {name}"), 1800, true);
            } else {
                crate::toast::show(cx, "Could not save Markdown", 2200, true);
            }
        });
    })
    .detach();
}

/// Buttons and fields of a text window. The defaults are a plain editor with Cancel and OK.
struct PromptOptions {
    label: String,
    read_only: bool,
    /// Text aligned by spaces needs a font with equal widths.
    mono: bool,
    cancel: bool,
    /// Caption of the Copy button, or no such button.
    copy: Option<&'static str>,
    /// Folder for the Open folder button.
    folder: Option<std::path::PathBuf>,
    /// Caption and icon of the main button. A report has only Close.
    accept: Option<(&'static str, LucideIcon)>,
}

impl Default for PromptOptions {
    fn default() -> Self {
        Self {
            label: String::new(),
            read_only: false,
            mono: false,
            cancel: true,
            copy: None,
            folder: None,
            accept: Some(("OK", LucideIcon::CircleCheck)),
        }
    }
}

/// The Tab key types a real tab, as wide as in Qt (about 80 px), so TAB-separated lines
/// can be typed and read.
const PROMPT_TAB: gpui_kit::component::input::TabSize = gpui_kit::component::input::TabSize {
    tab_size: 24,
    hard_tabs: true,
};

struct PromptView {
    title: String,
    body: Entity<TextareaState>,
    options: PromptOptions,
    tx: std::sync::mpsc::Sender<String>,
}

impl Render for PromptView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl PromptView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tx_ok = self.tx.clone();
        let options = &self.options;
        let dismiss = if options.accept.is_some() {
            "Cancel"
        } else {
            "Close"
        };
        let editor = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .min_w_0()
            .when(options.mono, |el| {
                el.font_family(crate::fonts::MONO_FONT_FAMILY)
            })
            .child(
                Textarea::new(&self.body)
                    .readonly(options.read_only)
                    .h_full()
                    .w_full()
                    .bg(crate::field_chrome::field_fill(cx)),
            );
        v_flex()
            .size_full()
            .bg(crate::dialog_chrome::fill(cx))
            .on_key_down(close_on_escape)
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
                    .when(!options.label.is_empty(), |el| {
                        el.child(div().flex_shrink_0().text_sm().child(options.label.clone()))
                    })
                    .child(editor)
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .gap_2()
                            .justify_end()
                            .when(options.cancel, |row| {
                                row.child(
                                    Button::new("prompt-cancel")
                                        .icon(LucideIcon::X)
                                        .label(dismiss)
                                        .on_click(|_, window, _| window.remove_window()),
                                )
                            })
                            .when_some(options.copy, |row, label| {
                                row.child(
                                    Button::new("prompt-copy")
                                        .icon(LucideIcon::ClipboardCopy)
                                        .label(label)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            let text = this.body.read(cx).value().to_string();
                                            copy_with_toast(cx, text);
                                        })),
                                )
                            })
                            .when_some(options.folder.clone(), |row, folder| {
                                row.child(
                                    Button::new("prompt-folder")
                                        .icon(LucideIcon::FolderOpen)
                                        .label("Open folder")
                                        .on_click(move |_, _, _| {
                                            let _ =
                                                harrix_rslib::file::open_file_or_folder(&folder);
                                        }),
                                )
                            })
                            .when_some(options.accept, |row, (label, icon)| {
                                row.child(
                                    Button::new("prompt-ok")
                                        .primary()
                                        .icon(icon)
                                        .label(label)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            let text = this.body.read(cx).value().to_string();
                                            let _ = tx_ok.send(text);
                                            window.remove_window();
                                        })),
                                )
                            }),
                    ),
            )
    }
}

/// Esc closes a text window, as in every Qt dialog.
pub(crate) fn close_on_escape(event: &KeyDownEvent, window: &mut Window, _: &mut App) {
    if event.keystroke.key == "escape" {
        window.remove_window();
    }
}

/// Copy `text` and say so.
pub(crate) fn copy_with_toast(cx: &mut App, text: String) {
    crate::toast::copy_text(cx, text);
}
struct LinePromptView {
    title: String,
    label: String,
    input: Entity<InputState>,
    tx: std::sync::mpsc::Sender<String>,
}

impl Render for LinePromptView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl LinePromptView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tx_ok = self.tx.clone();
        let content = v_flex()
            .on_key_down(close_on_escape)
            .child(crate::dialog_chrome::title_bar(
                self.title.clone(),
                window,
                cx,
            ))
            .child(
                v_flex()
                    .p_3()
                    .gap_2()
                    .child(div().text_sm().child(self.label.clone()))
                    .child(Input::new(&self.input).bg(crate::field_chrome::field_fill(cx)))
                    .child(
                        h_flex()
                            .gap_2()
                            .justify_end()
                            .child(
                                Button::new("line-prompt-cancel")
                                    .icon(LucideIcon::X)
                                    .label("Cancel")
                                    .on_click(|_, window, _| window.remove_window()),
                            )
                            .child(
                                Button::new("line-prompt-ok")
                                    .primary()
                                    .icon(LucideIcon::CircleCheck)
                                    .label("OK")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        let text = this.input.read(cx).value().to_string();
                                        let _ = tx_ok.send(text);
                                        window.remove_window();
                                    })),
                            ),
                    ),
            );
        crate::dialog_chrome::fit_height(content, 480., window, cx)
    }
}

fn apply_prompt_theme(dark: bool, cx: &mut App) {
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

fn wait_for_prompt(
    cx: &mut App,
    rx: std::sync::mpsc::Receiver<String>,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    cx.spawn(async move |cx| {
        let received = cx
            .background_executor()
            .spawn(async move { rx.recv() })
            .await;
        if let Ok(text) = received {
            let _ = cx.update(|cx| then(cx, text));
        }
    })
    .detach();
}

/// Ask for a single-line word, then run `then` with the submitted value.
pub fn prompt_line(
    cx: &mut App,
    dark: bool,
    title: &str,
    label: &str,
    initial: &str,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    open_line(cx, dark, title, label, initial, 420., then);
}

/// Same as [`prompt_line`], but wide enough for a sentence. Empty text counts as cancel.
pub fn prompt_sentence(
    cx: &mut App,
    dark: bool,
    title: &str,
    label: &str,
    initial: &str,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    open_line(cx, dark, title, label, initial, 720., |cx, text| {
        if !text.is_empty() {
            then(cx, text);
        }
    });
}

fn open_line(
    cx: &mut App,
    dark: bool,
    title: &str,
    label: &str,
    initial: &str,
    width: f32,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let title_owned = title.to_string();
    let label_owned = label.to_string();
    let initial = initial.to_string();
    let bounds = Bounds::centered(None, size(px(width), px(164.)), cx);
    let window_title = title_owned.clone();
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::window_options(bounds, window_title.clone()),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, cx, &window_title);
            apply_prompt_theme(dark, cx);
            let input = cx.new(|cx| InputState::new(window, cx).default_value(initial.clone()));
            let tx_enter = tx.clone();
            let window_handle = window.window_handle();
            cx.subscribe(&input, move |input, event, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let text = input.read(cx).value().to_string();
                    let _ = tx_enter.send(text);
                    let _ = window_handle.update(cx, |_, window, _| window.remove_window());
                }
            })
            .detach();
            input.read(cx).focus_handle(cx).focus(window, cx);
            input.update(cx, |input, cx| {
                let end = input.value().len();
                input.set_selected_range(end..end, cx);
            });
            cx.new(|_| LinePromptView {
                title: title_owned,
                label: label_owned,
                input,
                tx,
            })
        },
    );
    wait_for_prompt(cx, rx, then);
}

/// Ask for multiline text, then run `then` with the submitted value.
pub fn prompt_text(
    cx: &mut App,
    dark: bool,
    title: &str,
    initial: &str,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    open_prompt(cx, dark, title, initial, PromptOptions::default(), then);
}

/// Ask for multiline text with an explanation above it. Blank text counts as cancel.
pub fn prompt_labeled(
    cx: &mut App,
    dark: bool,
    title: &str,
    label: &str,
    initial: &str,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    let options = PromptOptions {
        label: label.to_string(),
        ..Default::default()
    };
    open_prompt(cx, dark, title, initial, options, |cx, text| {
        if !text.trim().is_empty() {
            then(cx, text);
        }
    });
}

/// Explain what an action does, then run `then` on OK.
pub fn show_instructions(
    cx: &mut App,
    dark: bool,
    title: &str,
    text: &str,
    then: impl FnOnce(&mut App) + 'static,
) {
    let options = PromptOptions {
        read_only: true,
        cancel: false,
        copy: Some("Copy to Clipboard"),
        ..Default::default()
    };
    open_prompt(cx, dark, title, text, options, |cx, _| then(cx));
}

/// Show what is about to be written, then run `then` on Apply.
pub fn show_apply_report(
    cx: &mut App,
    dark: bool,
    title: &str,
    text: &str,
    folder: Option<std::path::PathBuf>,
    then: impl FnOnce(&mut App) + 'static,
) {
    let options = PromptOptions {
        read_only: true,
        copy: Some("Copy to Clipboard"),
        folder,
        accept: Some(("Apply", LucideIcon::Save)),
        ..Default::default()
    };
    open_prompt(cx, dark, title, text, options, |cx, _| then(cx));
}

/// Show a long report with Close and Copy (Python `information_scrollable`).
pub fn show_report(cx: &mut App, dark: bool, title: &str, text: &str) {
    let options = PromptOptions {
        read_only: true,
        mono: has_aligned_table(text),
        copy: Some("Copy"),
        accept: None,
        ..Default::default()
    };
    let title = format!("{title} - Harrix Swiss Knife");
    open_prompt(cx, dark, &title, text, options, |_, _| {});
}

fn open_prompt(
    cx: &mut App,
    dark: bool,
    title: &str,
    initial: &str,
    options: PromptOptions,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let title = title.to_string();
    let initial = initial.to_string();
    let bounds = Bounds::centered(None, size(px(720.), px(520.)), cx);
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::resizable_window_options(bounds, title.clone()),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, cx, &title);
            apply_prompt_theme(dark, cx);
            let body = cx.new(|cx| {
                TextareaState::new(window, cx)
                    .tab_size(PROMPT_TAB)
                    .default_value(initial)
            });
            body.read(cx).focus_handle(cx).focus(window, cx);
            cx.new(|_| PromptView {
                title,
                body,
                options,
                tx,
            })
        },
    );
    wait_for_prompt(cx, rx, then);
}
/// Show `text` in a result window and copy it to the clipboard.
pub fn show_text(cx: &mut App, dark: bool, title: &str, text: &str) {
    show_result(cx, dark, title, text, None);
}

/// Show a result and offer Open folder for `folder`.
pub fn show_result(
    cx: &mut App,
    dark: bool,
    title: &str,
    text: &str,
    folder: Option<std::path::PathBuf>,
) {
    show_result_with(
        cx,
        None,
        dark,
        title,
        text,
        None,
        folder,
        false,
        "result.md".into(),
        Vec::new(),
    );
}

/// Show recognized or AI text, with Translate when the text is not the local language.
pub fn show_ai_result(
    cx: &mut App,
    root: std::path::PathBuf,
    dark: bool,
    title: &str,
    text: &str,
    translation: Option<String>,
    folder: Option<std::path::PathBuf>,
    save_name: Option<String>,
    pictures: Vec<PathBuf>,
) {
    let offer_translate = translation.is_none()
        && crate::text_actions::text_needs_translation(
            text,
            &crate::ai::local_language_code(&root),
        );
    show_result_with(
        cx,
        Some(root),
        dark,
        title,
        text,
        translation,
        folder,
        offer_translate,
        save_name.unwrap_or_else(|| "result.md".into()),
        pictures,
    );
}

fn show_result_with(
    cx: &mut App,
    root: Option<std::path::PathBuf>,
    dark: bool,
    title: &str,
    text: &str,
    translation: Option<String>,
    folder: Option<std::path::PathBuf>,
    offer_translate: bool,
    save_name: String,
    pictures: Vec<PathBuf>,
) {
    crate::console::print_result(text);
    crate::action_log::finish_with(text);
    crate::toast::copy_text(cx, text.to_string());
    let title = title.to_string();
    // A lone `\r` would draw the next text over the line. Qt shows it as a line break.
    let body_text = text.replace("\r\n", "\n").replace('\r', "\n");
    let translation_text = translation.filter(|item| !item.trim().is_empty());
    // Only AI text is Markdown. Logs may have `* What went wrong` lines and stay plain.
    let is_log = root.is_none();
    let markdown = !is_log && translation_text.is_none() && looks_like_markdown(text);
    let mono = is_log && (has_aligned_table(text) || has_tree(text));
    let width = if translation_text.is_some() || !pictures.is_empty() {
        1100.
    } else {
        720.
    };
    let bounds = Bounds::centered(
        None,
        size(
            px(width),
            px(if markdown || !pictures.is_empty() {
                640.
            } else {
                520.
            }),
        ),
        cx,
    );
    let window_title = title.clone();
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::resizable_window_options(bounds, window_title.clone()),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, cx, &window_title);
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
            body.read(cx).focus_handle(cx).focus(window, cx);
            if is_log {
                // The outcome is on the last lines. The offset is clamped after layout.
                body.update(cx, |input, cx| input.set_scroll_y_f64(LOG_END, cx));
            }
            let translation = translation_text.as_ref().map(|item| {
                cx.new(|cx| TextareaState::new(window, cx).default_value(item.clone()))
            });
            let view = cx.new(|_| ResultView {
                title,
                body,
                translation,
                extra: "Copied to clipboard".into(),
                markdown,
                mono,
                folder,
                save_name,
                dark,
                root,
                offer_translate,
                picture_loading: !pictures.is_empty(),
                pictures,
                picture_index: 0,
                picture: None,
                lightbox: None,
                picture_share: PICTURE_SHARE,
                split_drag: None,
            });
            view.update(cx, |this, cx| this.load_picture(cx));
            view
        },
    );
}

#[cfg(test)]
mod tests {
    use super::{has_aligned_table, has_tree};

    #[test]
    fn folder_tree_is_found() {
        assert!(has_tree("├─ a\n│  └─ b.txt"));
        assert!(!has_tree("a/b.txt\nc - d"));
    }

    #[test]
    fn dash_ruler_marks_aligned_table() {
        assert!(has_aligned_table(
            "Rank  Song\n-------------------------\nSS    Angel"
        ));
        assert!(!has_aligned_table("Title\n---\n| --- | --- |"));
    }
}
