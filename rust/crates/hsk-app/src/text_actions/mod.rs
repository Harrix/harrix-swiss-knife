//! Native Text tray actions — Python `actions/text` parity.

mod dicts;
pub(crate) mod pending;
mod word_forms;

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::theme::{Theme, ThemeMode};

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::dev::dialogs::{self, ChoiceItem, DialogResult};
use crate::identity_menu::{div, h_flex, v_flex};

/// Run one Text catalog action. Returns `false` when `action_id` is not a Text action.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return false;
    };
    let root = harrix_rslib::dev::get_project_root_from(globals.project_root());
    let dark = globals.dark();
    match action_id {
        "OnFixTextWithAI" => {
            start_fix(cx, root, dark, None, false);
            true
        }
        "OnRewriteTextWithAI" => {
            start_rewrite(cx, root, dark, None, false);
            true
        }
        "OnFixTextWithAIFromClipboard" => {
            start_clipboard_fix(cx, root, dark);
            true
        }
        "OnAddRussianWordFormsWithAI" => {
            start_word_forms(cx, root, dark);
            true
        }
        "OnSpeechToTextWithAI" => {
            start_speech(cx, root, dark);
            true
        }
        _ => false,
    }
}

fn start_fix(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    initial: Option<String>,
    noninteractive: bool,
) {
    if let Some(text) = initial {
        run_text_job(cx, root, dark, TextJob::Fix, text, noninteractive);
        return;
    }
    crate::text_result::prompt_text(cx, dark, "Fix text with AI", "", move |cx, text| {
        run_text_job(cx, root, dark, TextJob::Fix, text, false);
    });
}

fn start_rewrite(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    initial: Option<String>,
    noninteractive: bool,
) {
    if let Some(text) = initial {
        run_text_job(cx, root, dark, TextJob::Rewrite, text, noninteractive);
        return;
    }
    crate::text_result::prompt_text(cx, dark, "Rewrite text with AI", "", move |cx, text| {
        run_text_job(cx, root, dark, TextJob::Rewrite, text, false);
    });
}

fn start_clipboard_fix(cx: &mut App, root: PathBuf, dark: bool) {
    let input = clipboard_text(cx);
    if input.trim().is_empty() {
        show_now(
            cx,
            dark,
            "Fix text with AI from clipboard",
            "❌ Clipboard text is empty.",
        );
        return;
    }
    let (cancel, toast) = crate::toast::begin_http(cx, "Fix text with AI…");
    cx.spawn(async move |cx| {
        let root_job = root.clone();
        let job_cancel = cancel.clone();
        let result = cx
            .background_executor()
            .spawn(async move {
                crate::job_cancel::install(&job_cancel);
                let result = complete_text(&root_job, "text_fix_ru_clipboard", &input);
                crate::job_cancel::clear();
                result
            })
            .await;
        let _ = cx.update(|cx| {
            if crate::toast::finish_http(cx, toast, &cancel) {
                return;
            }
            match result {
                Ok(text) if !text.trim().is_empty() => {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                    show_now(
                        cx,
                        dark,
                        "Fix text with AI from clipboard",
                        "✅ Fixed text copied to clipboard.",
                    );
                }
                Ok(_) => show_now(
                    cx,
                    dark,
                    "Fix text with AI from clipboard",
                    "❌ BotHub error: empty response.",
                ),
                Err(err) => show_now(
                    cx,
                    dark,
                    "Fix text with AI from clipboard",
                    &format!("❌ {err}"),
                ),
            }
        });
    })
    .detach();
}

fn start_word_forms(cx: &mut App, root: PathBuf, dark: bool) {
    crate::text_result::prompt_line(
        cx,
        dark,
        "Word forms",
        "Enter a word (lemma). Russian and English are supported:",
        "",
        move |cx, entered| {
            // Keep the typed case: ALL CAPS may be an abbreviation.
            let word = entered.trim().to_string();
            if word.is_empty() {
                show_now(cx, dark, "Word forms", "❌ Word is empty.");
                return;
            }
            let (cancel, toast) = crate::toast::begin_http(cx, "Word forms…");
            cx.spawn(async move |cx| {
            let root_job = root.clone();
            let lemma = word.clone();
            let job_cancel = cancel.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let result = {
                        let prompt = crate::ai::build_prompt(
                            &root_job,
                            "russian_word_forms",
                            &[("WORD", lemma.as_str())],
                        )
                        .map_err(|err| err.to_string())?;
                        crate::ai::ask(&root_job, &prompt, &[], None).map_err(|err| format!("{err:#}"))
                    };
                    crate::job_cancel::clear();
                    result
                })
                .await;
            let _ = cx.update(|cx| {
            if crate::toast::finish_http(cx, toast, &cancel) {
                return;
            }
            match result {
                Ok(response) => {
                    let reply = word_forms::parse_word_forms_reply(&response, &word);
                    let forms = &reply.forms;
                    if forms.is_empty() {
                        show_now(
                            cx,
                            dark,
                            "Add word forms with AI…",
                            "❌ No word forms in the AI response.",
                        );
                        return;
                    }
                    let forms_text = forms.join("\n");
                    cx.write_to_clipboard(ClipboardItem::new_string(forms_text.clone()));
                    crate::text_result::prompt_review(
                        cx,
                        dark,
                        "Word forms",
                        "Review the forms (one per line), then click OK to add them to the HSK spellcheck dictionary and sync Notepad++ / VS Code-family cSpell dictionaries when those apps are installed.",
                        &forms_text,
                        unknown_word_notice(&word, &reply),
                        move |cx, edited| {
                            // Only what is left in the editor: the typed word may be a rejected typo.
                            let final_forms = word_forms::parse_russian_word_forms(&edited, "");
                            if final_forms.is_empty() {
                                show_now(cx, dark, "Word forms", "❌ No word forms to add.");
                                return;
                            }
                            let report = dicts::add_forms_and_sync(&root, &final_forms[0], &final_forms);
                            show_now(cx, dark, "Add word forms with AI…", &report);
                        },
                    );
                }
                Err(err) => show_now(
                    cx,
                    dark,
                    "Add word forms with AI…",
                    &format!("❌ {err}"),
                ),
            }
            });
        })
        .detach();
        },
    );
}

/// Note under the forms of a word the AI does not know.
fn unknown_word_notice(
    word: &str,
    reply: &word_forms::WordFormsReply,
) -> Option<crate::text_result::ReviewNotice> {
    if !reply.unknown {
        return None;
    }
    let text = format!("According to the AI, there is no such word: “{word}”.");
    Some(match reply.suggestion.first() {
        Some(correct) => crate::text_result::ReviewNotice {
            text: format!("{text} Did you mean “{correct}”?"),
            replacement: Some((format!("Use “{correct}”"), reply.suggestion.join("\n"))),
        },
        None => crate::text_result::ReviewNotice {
            text: format!("{text} It could not suggest a correction."),
            replacement: None,
        },
    })
}

fn start_speech(cx: &mut App, root: PathBuf, dark: bool) {
    let store = pending::default_pending_dir();
    if let Some(item) = pending::load(&store) {
        let message = format!(
            "An unsent speech recording was found.\n\n{} · {}\n\nRetry sending it, discard it, or record a new one.",
            item.path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("pending-speech"),
            pending::format_file_size(item.size_bytes())
        );
        ask_pending_choice(
            cx,
            dark,
            "Unsent recording",
            &message,
            true,
            move |cx, choice| match choice {
                PendingChoice::Close => {}
                PendingChoice::Discard => {
                    pending::clear(&store);
                }
                PendingChoice::Retry => {
                    process_speech(cx, root, dark, store, item.path, item.mime_type);
                }
                PendingChoice::RecordNew => {
                    pending::clear(&store);
                    collect_speech_audio(cx, root, dark, store);
                }
            },
        );
        return;
    }
    collect_speech_audio(cx, root, dark, store);
}

fn collect_speech_audio(cx: &mut App, root: PathBuf, dark: bool, store: PathBuf) {
    crate::speech_dialog::prompt_audio(cx, root.clone(), dark, move |cx, path| {
        save_and_process(cx, root, dark, store, &path);
    });
}

fn save_and_process(cx: &mut App, root: PathBuf, dark: bool, store: PathBuf, source: &Path) {
    match pending::save(&store, source) {
        Ok(saved) => process_speech(cx, root, dark, store, saved.path, saved.mime_type),
        Err(err) => show_now(
            cx,
            dark,
            "Speech to text",
            &format!("Could not preserve recording:\n{err}"),
        ),
    }
}

fn process_speech(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    store: PathBuf,
    audio_path: PathBuf,
    mime_type: String,
) {
    let (cancel, toast) = crate::toast::begin_http(cx, "Speech to text…");
    cx.spawn(async move |cx| {
        let root_job = root.clone();
        let path = audio_path.clone();
        let mime = mime_type.clone();
        let job_cancel = cancel.clone();
        let result = cx
            .background_executor()
            .spawn(async move {
                crate::job_cancel::install(&job_cancel);
                let result = transcribe_then_fix(&root_job, &path, &mime);
                crate::job_cancel::clear();
                result
            })
            .await;
        let _ = cx.update(|cx| {
            if crate::toast::finish_http(cx, toast, &cancel) {
                return;
            }
            match result {
                Ok(text) => {
                    pending::clear(&store);
                    show_speech_result(cx, root, dark, text);
                }
                Err(err) => handle_speech_failure(cx, root, dark, store, &err),
            }
        });
    })
    .detach();
}

fn transcribe_then_fix(root: &Path, audio_path: &Path, mime_type: &str) -> Result<String, String> {
    let bytes = std::fs::read(audio_path).map_err(|err| err.to_string())?;
    let mime = if mime_type.trim().is_empty() {
        let suffix = audio_path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("wav");
        pending::mime_from_suffix(suffix).unwrap_or("audio/wav")
    } else {
        mime_type
    };
    let transcribed =
        crate::ai::transcribe(root, &bytes, mime).map_err(|err| format!("{err:#}"))?;
    if transcribed.trim().is_empty() {
        return Err("Empty transcription from BotHub.".into());
    }
    match complete_text(root, "text_fix_ru", &transcribed) {
        Ok(fixed) if !fixed.trim().is_empty() => Ok(fixed),
        Ok(_) => Err("Empty response from BotHub.".into()),
        Err(err) if is_ai_unreachable(&err) => Ok(format!(
            "{}\n\n(AI text fix skipped: cloud unreachable.)",
            transcribed.trim()
        )),
        Err(err) => Err(err),
    }
}

fn handle_speech_failure(cx: &mut App, root: PathBuf, dark: bool, store: PathBuf, message: &str) {
    let Some(item) = pending::load(&store) else {
        show_now(cx, dark, "Speech to text", &format!("❌ {message}"));
        return;
    };
    let text = format!(
        "{message}\n\nUnsent recording kept:\n{} · {}",
        item.path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("pending-speech"),
        pending::format_file_size(item.size_bytes())
    );
    ask_pending_choice(
        cx,
        dark,
        "Speech to text",
        &text,
        false,
        move |cx, choice| match choice {
            PendingChoice::Retry => {
                process_speech(cx, root, dark, store, item.path, item.mime_type)
            }
            PendingChoice::Discard => pending::clear(&store),
            PendingChoice::Close | PendingChoice::RecordNew => {}
        },
    );
}

#[derive(Clone)]
enum TextJob {
    Fix,
    Rewrite,
}

fn run_text_job(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    job: TextJob,
    text: String,
    noninteractive: bool,
) {
    let input = text.clone();
    let (cancel, toast) = crate::toast::begin_http(cx, "Working with AI…");
    cx.spawn(async move |cx| {
        let root_job = root.clone();
        let job_kind = job.clone();
        let job_cancel = cancel.clone();
        let result = cx
            .background_executor()
            .spawn(async move {
                crate::job_cancel::install(&job_cancel);
                let key = match job_kind {
                    TextJob::Fix => "text_fix_ru",
                    TextJob::Rewrite => "text_rewrite_ru",
                };
                let result = complete_text(&root_job, key, &input);
                crate::job_cancel::clear();
                result
            })
            .await;
        let _ = cx.update(|cx| {
            if crate::toast::finish_http(cx, toast, &cancel) {
                return;
            }
            match result {
                Ok(out) if !out.trim().is_empty() => {
                    cx.write_to_clipboard(ClipboardItem::new_string(out.clone()));
                    let (title, rerun) = match job {
                        TextJob::Fix => {
                            if noninteractive {
                                ("Fixed text (copied to clipboard)", "Fix again")
                            } else {
                                ("Fixed text diff (Before/After)", "Fix again")
                            }
                        }
                        TextJob::Rewrite => {
                            if noninteractive {
                                ("Rewritten text (copied to clipboard)", "Rewrite again")
                            } else {
                                ("Rewritten text diff (Before/After)", "Rewrite again")
                            }
                        }
                    };
                    let before = if noninteractive {
                        None
                    } else {
                        Some(text.clone())
                    };
                    show_result(
                        cx,
                        dark,
                        title,
                        before,
                        out,
                        ResultButtons {
                            rerun_label: Some(rerun.into()),
                            rewrite: false,
                            ask_ai: false,
                            translate: false,
                        },
                        {
                            let root = root.clone();
                            let job = job.clone();
                            move |cx, action, current| match action {
                                ResultAction::Rerun => match job {
                                    TextJob::Fix => {
                                        start_fix(cx, root, dark, Some(current), noninteractive)
                                    }
                                    TextJob::Rewrite => {
                                        start_rewrite(cx, root, dark, Some(current), noninteractive)
                                    }
                                },
                                _ => {}
                            }
                        },
                    );
                }
                Ok(_) => show_now(cx, dark, "BotHub Error", "Empty response from BotHub."),
                Err(err) => show_now(cx, dark, "BotHub Error", &format!("❌ {err}")),
            }
        });
    })
    .detach();
}

fn show_speech_result(cx: &mut App, root: PathBuf, dark: bool, text: String) {
    cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
    let translate = text_needs_translation(&text, &crate::ai::local_language_code(&root));
    show_result(
        cx,
        dark,
        "Speech to text result",
        None,
        text,
        ResultButtons {
            rerun_label: Some("Record new".into()),
            rewrite: true,
            ask_ai: true,
            translate,
        },
        move |cx, action, current| match action {
            ResultAction::Rerun => start_speech(cx, root, dark),
            ResultAction::Rewrite => start_rewrite(cx, root, dark, Some(current), false),
            ResultAction::AskAi => ask_speech_question(cx, root, dark, current),
            ResultAction::Translate => translate_speech_text(cx, root, dark, current),
            _ => {}
        },
    );
}

fn ask_speech_question(cx: &mut App, root: PathBuf, dark: bool, question: String) {
    let (cancel, toast) = crate::toast::begin_http(cx, "Asking AI…");
    cx.spawn(async move |cx| {
        let root_job = root.clone();
        let job_cancel = cancel.clone();
        let result = cx
            .background_executor()
            .spawn(async move {
                crate::job_cancel::install(&job_cancel);
                let result = complete_text(&root_job, "speech_answer", &question);
                crate::job_cancel::clear();
                result
            })
            .await;
        let _ = cx.update(|cx| {
            if crate::toast::finish_http(cx, toast, &cancel) {
                return;
            }
            match result {
                Ok(answer) if !answer.trim().is_empty() => {
                    cx.write_to_clipboard(ClipboardItem::new_string(answer.clone()));
                    show_result(
                        cx,
                        dark,
                        "Ask AI answer",
                        None,
                        answer,
                        ResultButtons {
                            rerun_label: Some("Record new".into()),
                            rewrite: false,
                            ask_ai: false,
                            translate: false,
                        },
                        move |cx, action, _| {
                            if matches!(action, ResultAction::Rerun) {
                                start_speech(cx, root, dark);
                            }
                        },
                    );
                }
                Ok(_) => show_now(cx, dark, "BotHub Error", "Empty response from BotHub."),
                Err(err) => show_now(cx, dark, "BotHub Error", &format!("❌ {err}")),
            }
        });
    })
    .detach();
}

fn translate_speech_text(cx: &mut App, root: PathBuf, dark: bool, original: String) {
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
                let result = {
                    let code = crate::ai::local_language_code(&root_job);
                    let name = crate::ai::local_language_name(&code);
                    let prompt = crate::ai::build_prompt(
                        &root_job,
                        "text_translate_to_local",
                        &[
                            ("TEXT", text.as_str()),
                            ("LOCAL_LANGUAGE", name),
                            ("LOCAL_LANGUAGE_CODE", code.as_str()),
                        ],
                    )
                    .map_err(|err| err.to_string())?;
                    crate::ai::ask(&root_job, &prompt, &[], None).map_err(|err| format!("{err:#}"))
                };
                crate::job_cancel::clear();
                result
            })
            .await;
        let _ = cx.update(|cx| {
            if crate::toast::finish_http(cx, toast, &cancel) {
                return;
            }
            match result {
                Ok(translation) if !translation.trim().is_empty() => {
                    cx.write_to_clipboard(ClipboardItem::new_string(source.clone()));
                    show_result(
                        cx,
                        dark,
                        "Recognized text + translation",
                        Some(source),
                        translation,
                        ResultButtons {
                            rerun_label: None,
                            rewrite: false,
                            ask_ai: false,
                            translate: false,
                        },
                        |_, _, _| {},
                    );
                }
                Ok(_) => show_now(cx, dark, "Translate", "AI returned an empty translation"),
                Err(err) => show_now(cx, dark, "BotHub Error", &format!("❌ {err}")),
            }
        });
    })
    .detach();
}

fn complete_text(root: &Path, key: &str, text: &str) -> Result<String, String> {
    let prompt =
        crate::ai::build_prompt(root, key, &[("TEXT", text)]).map_err(|err| err.to_string())?;
    crate::ai::ask(root, &prompt, &[], None).map_err(|err| format!("{err:#}"))
}

fn is_ai_unreachable(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    [
        "cannot connect",
        "network error",
        "unreachable",
        "failed to connect",
        "name or service not known",
        "nodename nor servname",
        "temporary failure in name resolution",
        "timed out",
        "timeout",
        "etimedout",
        "10060",
    ]
    .iter()
    .any(|marker| lower.contains(marker))
}

pub(crate) fn text_needs_translation(text: &str, local_language_code: &str) -> bool {
    let stripped = text.trim();
    if stripped.is_empty() || stripped == "_No text recognized._" {
        return false;
    }
    let mut cyrillic = 0usize;
    let mut latin = 0usize;
    let mut cjk = 0usize;
    for ch in stripped.chars() {
        if !ch.is_alphabetic() {
            continue;
        }
        if ('\u{0400}'..='\u{04FF}').contains(&ch) || ('\u{0500}'..='\u{052F}').contains(&ch) {
            cyrillic += 1;
        } else if is_cjk(ch) {
            cjk += 1;
        } else {
            latin += 1;
        }
    }
    let total = cyrillic + latin + cjk;
    if total < 4 {
        return false;
    }
    let code = local_language_code.trim().to_ascii_lowercase();
    let local_share = if matches!(
        code.as_str(),
        "be" | "bg" | "kk" | "ky" | "mk" | "mn" | "ru" | "sr" | "tg" | "uk"
    ) {
        cyrillic as f32 / total as f32
    } else if matches!(code.as_str(), "ja" | "ko" | "zh") {
        cjk as f32 / total as f32
    } else {
        latin as f32 / total as f32
    };
    local_share < 0.45
}

fn is_cjk(ch: char) -> bool {
    matches!(
        ch,
        '\u{3040}'..='\u{30FF}'
            | '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}'
            | '\u{AC00}'..='\u{D7AF}'
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PendingChoice {
    Retry,
    Discard,
    RecordNew,
    Close,
}

fn ask_pending_choice(
    cx: &mut App,
    dark: bool,
    title: &str,
    text: &str,
    include_record_new: bool,
    then: impl FnOnce(&mut App, PendingChoice) + 'static,
) {
    let mut items = vec![
        ChoiceItem {
            label: "Retry sending".into(),
            description: String::new(),
        },
        ChoiceItem {
            label: "Discard".into(),
            description: String::new(),
        },
    ];
    if include_record_new {
        items.push(ChoiceItem {
            label: "Record new".into(),
            description: String::new(),
        });
    }
    items.push(ChoiceItem {
        label: "Close".into(),
        description: String::new(),
    });
    dialogs::open_choice(cx, dark, title, text, items, move |cx, result| {
        let choice = match result {
            DialogResult::Choice(0) => PendingChoice::Retry,
            DialogResult::Choice(1) => PendingChoice::Discard,
            DialogResult::Choice(2) if include_record_new => PendingChoice::RecordNew,
            _ => PendingChoice::Close,
        };
        then(cx, choice);
    });
}

#[derive(Clone)]
struct ResultButtons {
    rerun_label: Option<String>,
    rewrite: bool,
    ask_ai: bool,
    translate: bool,
}

#[derive(Clone, Copy)]
enum ResultAction {
    Close,
    Rerun,
    Rewrite,
    AskAi,
    Translate,
}

struct ResultView {
    title: String,
    before: Option<Entity<TextareaState>>,
    after: Entity<TextareaState>,
    buttons: ResultButtons,
    extra: String,
    tx: Sender<(ResultAction, String)>,
}

impl Render for ResultView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl ResultView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let copy = self.after.read(cx).value().to_string();
        let mut footer = h_flex().gap_2().child(
            Button::new("text-result-copy")
                .primary()
                .icon(LucideIcon::ClipboardCopy)
                .label("Copy")
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()));
                    this.extra = "Copied".into();
                    cx.notify();
                })),
        );
        if is_multiline(&self.after.read(cx).value()) {
            footer = footer.child(
                Button::new("text-result-single")
                    .icon(LucideIcon::RemoveFormatting)
                    .label("To single line")
                    .on_click(cx.listener(|this, _, window, cx| {
                        let collapsed = collapse_to_single_line(&this.after.read(cx).value());
                        this.after
                            .update(cx, |input, cx| input.set_value(collapsed, window, cx));
                        this.extra = "Converted to single line".into();
                        cx.notify();
                    })),
            );
        }
        if let Some(label) = self.buttons.rerun_label.clone() {
            let tx = self.tx.clone();
            footer = footer.child(
                Button::new("text-result-rerun")
                    .icon(LucideIcon::RefreshCw)
                    .label(label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let current = this.after.read(cx).value().to_string();
                        let _ = tx.send((ResultAction::Rerun, current));
                        window.remove_window();
                    })),
            );
        }
        if self.buttons.rewrite {
            let tx = self.tx.clone();
            footer = footer.child(
                Button::new("text-result-rewrite")
                    .icon(LucideIcon::Sparkles)
                    .label("Rewrite with AI…")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let current = this.after.read(cx).value().to_string();
                        let _ = tx.send((ResultAction::Rewrite, current));
                        window.remove_window();
                    })),
            );
        }
        if self.buttons.ask_ai {
            let tx = self.tx.clone();
            footer = footer.child(
                Button::new("text-result-ask")
                    .icon(LucideIcon::Sparkles)
                    .label("Ask AI")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let current = this.after.read(cx).value().to_string();
                        let _ = tx.send((ResultAction::AskAi, current));
                        window.remove_window();
                    })),
            );
        }
        if self.buttons.translate {
            let tx = self.tx.clone();
            footer = footer.child(
                Button::new("text-result-translate")
                    .icon(LucideIcon::Languages)
                    .label("Translate")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let current = this.after.read(cx).value().to_string();
                        let _ = tx.send((ResultAction::Translate, current));
                        window.remove_window();
                    })),
            );
        }
        let tx_ok = self.tx.clone();
        footer = footer.child(
            Button::new("text-result-ok")
                .icon(LucideIcon::CircleCheck)
                .label("OK")
                .on_click(cx.listener(move |this, _, window, cx| {
                    let current = this.after.read(cx).value().to_string();
                    let _ = tx_ok.send((ResultAction::Close, current));
                    window.remove_window();
                })),
        );
        let panes = if let Some(before) = &self.before {
            h_flex()
                .flex_1()
                .min_h_0()
                .gap_2()
                .child(
                    v_flex()
                        .flex_1()
                        .min_h_0()
                        .gap_1()
                        .child(div().text_sm().child("Before"))
                        .child(
                            Textarea::new(before)
                                .h_full()
                                .bg(crate::field_chrome::field_fill(cx)),
                        ),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_h_0()
                        .gap_1()
                        .child(div().text_sm().child("After"))
                        .child(
                            Textarea::new(&self.after)
                                .h_full()
                                .bg(crate::field_chrome::field_fill(cx)),
                        ),
                )
        } else {
            v_flex().flex_1().min_h_0().child(
                Textarea::new(&self.after)
                    .h_full()
                    .bg(crate::field_chrome::field_fill(cx)),
            )
        };
        v_flex()
            .size_full()
            .bg(crate::dialog_chrome::fill(cx))
            .child(crate::dialog_chrome::title_bar(
                format!("{} - Harrix Swiss Knife", self.title),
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
                    .child(footer),
            )
    }
}

fn show_result(
    cx: &mut App,
    dark: bool,
    title: &str,
    before: Option<String>,
    after: String,
    buttons: ResultButtons,
    then: impl FnOnce(&mut App, ResultAction, String) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let title_owned = title.to_string();
    let before_text = before.clone();
    let after_text = after.clone();
    let width = if before.is_some() { 1100. } else { 720. };
    let bounds = Bounds::centered(None, size(px(width), px(560.)), cx);
    let window_title = format!("{title_owned} - Harrix Swiss Knife");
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
            let before_entity = before_text.as_ref().map(|text| {
                cx.new(|cx| TextareaState::new(window, cx).default_value(text.clone()))
            });
            let after_entity =
                cx.new(|cx| TextareaState::new(window, cx).default_value(after_text.clone()));
            cx.new(|_| ResultView {
                title: title_owned,
                before: before_entity,
                after: after_entity,
                buttons,
                extra: "Copied to clipboard".into(),
                tx,
            })
        },
    );
    cx.spawn(async move |cx| {
        let received = cx
            .background_executor()
            .spawn(async move { rx.recv() })
            .await;
        let (action, current) = received.unwrap_or((ResultAction::Close, after));
        let _ = cx.update(|cx| then(cx, action, current));
    })
    .detach();
}

fn collapse_to_single_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_multiline(text: &str) -> bool {
    text.trim().lines().count() > 1
}

fn clipboard_text(cx: &App) -> String {
    let Some(item) = cx.read_from_clipboard() else {
        return String::new();
    };
    for entry in item.entries() {
        if let ClipboardEntry::String(text) = entry {
            return text.text().to_string();
        }
    }
    String::new()
}

fn show_now(cx: &mut App, dark: bool, title: &str, text: &str) {
    crate::text_result::show_text(cx, dark, title, text);
}
