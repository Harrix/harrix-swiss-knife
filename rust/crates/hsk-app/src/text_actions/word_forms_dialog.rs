//! Word-forms dialog: lemmas on top, generated forms in the same window.

use std::path::PathBuf;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::TextareaState;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Disableable as _, Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::word_forms::{self, WordFormsReply};
use crate::identity_menu::{div, h_flex, v_flex};

const INPUT_LABEL: &str = "Enter words, one per line. Russian and English are supported:";
const REVIEW_LABEL: &str = "Review the forms (one per line), then click Add to put them in the HSK spellcheck dictionary and sync Notepad++ / VS Code-family cSpell dictionaries when those apps are installed.";
const WINDOW_TITLE: &str = "Word forms";

struct GeneratedWord {
    lemma: String,
    reply: WordFormsReply,
}

struct WordFormsView {
    root: PathBuf,
    words: Entity<TextareaState>,
    results: Entity<TextareaState>,
    show_results: bool,
    generated: Vec<GeneratedWord>,
    status: String,
    report: String,
    busy: bool,
    added: bool,
}

impl Render for WordFormsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl WordFormsView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let has_results = self.show_results;
        let mut footer = h_flex().gap_2().justify_end().child(
            Button::new("word-forms-close")
                .icon(LucideIcon::X)
                .label(if self.added { "Close" } else { "Cancel" })
                .on_click(|_, window, _| window.remove_window()),
        );
        if has_results {
            footer = footer.child(
                Button::new("word-forms-copy")
                    .icon(LucideIcon::ClipboardCopy)
                    .label("Copy")
                    .disabled(self.busy)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let text = this.results.read(cx).value().to_string();
                        crate::text_result::copy_with_toast(cx, text);
                    })),
            );
        }
        let mut generate = Button::new("word-forms-generate")
            .icon(LucideIcon::Sparkles)
            .label(if has_results {
                "Generate again"
            } else {
                "Generate forms"
            })
            .disabled(self.busy)
            .on_click(cx.listener(|this, _, window, cx| {
                this.generate(window, cx);
            }));
        if !has_results {
            generate = generate.primary();
        }
        footer = footer.child(generate);
        if has_results && !self.added {
            footer = footer.child(
                Button::new("word-forms-add")
                    .primary()
                    .icon(LucideIcon::CircleCheck)
                    .label("Add")
                    .disabled(self.busy)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.add_forms(cx);
                    })),
            );
        }
        if self.added {
            footer = footer.child(
                Button::new("word-forms-add-new")
                    .primary()
                    .icon(LucideIcon::Plus)
                    .label("Add new")
                    .disabled(self.busy)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.start_new(window, cx);
                    })),
            );
        }

        let notices = self.notices();
        let content = v_flex()
            .on_key_down(crate::text_result::close_on_escape)
            .child(crate::dialog_chrome::title_bar(WINDOW_TITLE, window, cx))
            .child(
                v_flex()
                    .id("word-forms-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_3()
                    .gap_2()
                    .child(div().flex_shrink_0().text_sm().child(INPUT_LABEL))
                    .child(
                        v_flex()
                            .h(px(120.))
                            .w_full()
                            .flex_shrink_0()
                            .child(crate::text_result::fill_textarea(&self.words, cx)),
                    )
                    .when(has_results, |el| {
                        el.child(div().flex_shrink_0().text_sm().child(REVIEW_LABEL))
                            .child(
                                v_flex()
                                    .h(px(220.))
                                    .w_full()
                                    .flex_shrink_0()
                                    .child(crate::text_result::fill_textarea(&self.results, cx)),
                            )
                    })
                    .children(notices.into_iter().map(|notice| {
                        let word_index = notice.word_index;
                        let mut row = h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                Icon::new(LucideIcon::TriangleAlert)
                                    .with_size(px(16.))
                                    .text_color(rgb(0xE6_8A_00)),
                            )
                            .child(div().flex_1().min_w_0().text_sm().child(notice.text));
                        if let Some((label, replacement)) = notice.replacement {
                            row = row.child(
                                Button::new(("word-forms-use", word_index))
                                    .icon(LucideIcon::SpellCheck)
                                    .label(label)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.apply_suggestion(word_index, &replacement, window, cx);
                                    })),
                            );
                        }
                        row
                    }))
                    .when(!self.status.is_empty(), |el| {
                        el.child(div().flex_shrink_0().text_sm().child(self.status.clone()))
                    })
                    .when(!self.report.is_empty(), |el| {
                        el.child(div().flex_shrink_0().text_sm().child(self.report.clone()))
                    }),
            )
            .child(footer.flex_shrink_0().px_3().pb_3());
        crate::dialog_chrome::fit_height(content, 900., window, cx)
    }

    fn generate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let lemmas = word_forms::split_lemmas(&self.words.read(cx).value());
        if lemmas.is_empty() {
            self.status = "❌ Word list is empty.".into();
            cx.notify();
            return;
        }
        self.busy = true;
        self.added = false;
        self.report.clear();
        self.status = format!("Word forms 1/{}…", lemmas.len());
        cx.notify();

        let root = self.root.clone();
        let (cancel, toast) = crate::toast::begin_http(cx, "Word forms…");
        cx.spawn_in(window, async move |this, cx| {
            let mut generated = Vec::new();
            let mut errors = Vec::new();
            let total = lemmas.len();
            for (index, lemma) in lemmas.iter().enumerate() {
                let _ = this.update_in(cx, |view, _, cx| {
                    view.status = format!("Word forms {}/{total}…", index + 1);
                    cx.notify();
                });
                let root_job = root.clone();
                let word = lemma.clone();
                let job_cancel = cancel.clone();
                let result = cx
                    .background_executor()
                    .spawn(async move {
                        crate::job_cancel::install(&job_cancel);
                        let result = ask_word_forms(&root_job, &word);
                        crate::job_cancel::clear();
                        result
                    })
                    .await;
                match result {
                    Ok(response) => {
                        let reply = word_forms::parse_word_forms_reply(&response, lemma);
                        if reply.forms.is_empty() {
                            errors.push(format!("❌ {lemma}: no word forms in the AI response."));
                        } else {
                            generated.push(GeneratedWord {
                                lemma: lemma.clone(),
                                reply,
                            });
                        }
                    }
                    Err(err) => errors.push(format!("❌ {lemma}: {err}")),
                }
            }
            let _ = this.update_in(cx, |view, window, cx| {
                view.busy = false;
                if crate::toast::finish_http(cx, toast, &cancel) {
                    view.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                view.apply_generated(generated, errors, window, cx);
            });
        })
        .detach();
    }

    fn apply_generated(
        &mut self,
        generated: Vec<GeneratedWord>,
        errors: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if generated.is_empty() {
            self.status = if errors.is_empty() {
                "❌ No word forms in the AI response.".into()
            } else {
                errors.join("\n")
            };
            cx.notify();
            return;
        }
        self.generated = generated;
        let forms_text = combined_forms(&self.generated);
        crate::toast::copy_text(cx, forms_text.clone());
        self.results.update(cx, |input, cx| {
            input.set_value(forms_text, window, cx);
        });
        self.show_results = true;
        self.results.read(cx).focus_handle(cx).focus(window, cx);
        self.status = if errors.is_empty() {
            "Copied to clipboard".into()
        } else {
            errors.join("\n")
        };
        cx.notify();
    }

    fn apply_suggestion(
        &mut self,
        word_index: usize,
        replacement: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(word) = self.generated.get_mut(word_index) else {
            return;
        };
        word.reply.forms = word_forms::parse_russian_word_forms(replacement, "");
        word.reply.unknown = false;
        word.reply.suggestion.clear();
        let forms_text = combined_forms(&self.generated);
        self.results.update(cx, |input, cx| {
            input.set_value(forms_text, window, cx);
        });
        cx.notify();
    }

    fn add_forms(&mut self, cx: &mut Context<Self>) {
        let edited = self.results.read(cx).value().to_string();
        let final_forms = word_forms::parse_russian_word_forms(&edited, "");
        if final_forms.is_empty() {
            self.status = "❌ No word forms to add.".into();
            cx.notify();
            return;
        }
        self.report = super::dicts::add_forms_and_sync(&self.root, &final_forms[0], &final_forms);
        self.added = true;
        self.status.clear();
        cx.notify();
    }

    fn start_new(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.words.update(cx, |input, cx| {
            input.set_value("", window, cx);
        });
        self.results.update(cx, |input, cx| {
            input.set_value("", window, cx);
        });
        self.show_results = false;
        self.generated.clear();
        self.status.clear();
        self.report.clear();
        self.added = false;
        self.words.read(cx).focus_handle(cx).focus(window, cx);
        cx.notify();
    }

    fn notices(&self) -> Vec<Notice> {
        self.generated
            .iter()
            .enumerate()
            .filter(|(_, word)| word.reply.unknown)
            .map(|(word_index, word)| {
                let text = format!(
                    "According to the AI, there is no such word: “{}”.",
                    word.lemma
                );
                match word.reply.suggestion.first() {
                    Some(correct) => Notice {
                        word_index,
                        text: format!("{text} Did you mean “{correct}”?"),
                        replacement: Some((
                            format!("Use “{correct}”"),
                            word.reply.suggestion.join("\n"),
                        )),
                    },
                    None => Notice {
                        word_index,
                        text: format!("{text} It could not suggest a correction."),
                        replacement: None,
                    },
                }
            })
            .collect()
    }
}

struct Notice {
    word_index: usize,
    text: String,
    replacement: Option<(String, String)>,
}

fn combined_forms(words: &[GeneratedWord]) -> String {
    let mut forms = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for word in words {
        for form in &word.reply.forms {
            if seen.insert(form.to_lowercase()) {
                forms.push(form.clone());
            }
        }
    }
    forms.join("\n")
}

fn ask_word_forms(root: &std::path::Path, lemma: &str) -> Result<String, String> {
    let prompt = crate::ai::build_prompt(root, "russian_word_forms", &[("WORD", lemma)])
        .map_err(|err| err.to_string())?;
    crate::ai::ask(root, &prompt, &[], None).map_err(|err| format!("{err:#}"))
}

/// Open the word-forms window. Results stay in this window under the lemma list.
pub fn open(cx: &mut App, root: PathBuf, dark: bool) {
    let bounds = Bounds::centered(None, size(px(640.), px(280.)), cx);
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::resizable_window_options(bounds, WINDOW_TITLE),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, WINDOW_TITLE);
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
            crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
            window.defer(cx, |window, _| {
                crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
            });
            let words = cx.new(|cx| TextareaState::new(window, cx));
            let results = cx.new(|cx| TextareaState::new(window, cx));
            words.read(cx).focus_handle(cx).focus(window, cx);
            cx.new(|_| WordFormsView {
                root,
                words,
                results,
                show_results: false,
                generated: Vec::new(),
                status: String::new(),
                report: String::new(),
                busy: false,
                added: false,
            })
        },
    );
}
