//! Purchases from text and receipts, and English descriptions, both with AI.

use std::path::PathBuf;

use anyhow::{Context as _, Result};
use gpui_kit::*;

use super::forms::{self, Purchase};
use super::FinanceView;
use crate::ai::ImagePart;
use crate::dialog_parts::open_message;
use crate::markdown::template_ai::{
    ask_source_with, read_image, run, Source, SourceTexts, StartImages,
};
use crate::soft_calendar::CivilDate;

const TITLE: &str = "Add Purchases with AI";
const TEXTS: SourceTexts = SourceTexts {
    title: TITLE,
    description: "Paste purchase text (optional), add receipt photos (optional), or both. At least one is required to send to AI. Use Enter Text Manually to skip AI and type tab-separated purchases yourself.",
    placeholder: forms::PURCHASE_HINT,
    manual: Some("Enter Text Manually"),
};
const TRANSLATE_PROMPT: (&str, &str) = (
    "finance_transactions_translate_descriptions",
    "TRANSACTION_DESCRIPTIONS",
);
const TRANSLATE_TITLE: &str = "Translate with AI";
/// Descriptions in one AI request.
const TRANSLATE_LIMIT: i64 = 250;
const MAX_ERRORS: usize = 10;
const BACKGROUND_PAUSE: std::time::Duration = std::time::Duration::from_secs(60);

fn ask_ai(
    root: &std::path::Path,
    prompt: &str,
    name: &str,
    text: &str,
    images: &[ImagePart],
) -> Result<String, String> {
    crate::ai::build_prompt(root, prompt, &[(name, text)])
        .and_then(|prompt| crate::ai::ask(root, &prompt, images, None))
        .map_err(|err| format!("{err:#}"))
}

/// Pairs of a description and its English text.
pub(super) fn ask_translations(
    root: &std::path::Path,
    (prompt, variable): (&str, &str),
    names: &[String],
) -> Result<Vec<(String, String)>, String> {
    let answer = ask_ai(root, prompt, variable, &names.join("\n"), &[])?;
    // Only answers for the texts that were sent.
    let pairs: Vec<(String, String)> = crate::ai::tsv_rows(&answer)
        .into_iter()
        .filter(|row| row.len() == 2 && names.iter().any(|name| name.trim() == row[0].trim()))
        .map(|row| (row[0].trim().to_string(), row[1].trim().to_string()))
        .collect();
    if pairs.is_empty() {
        return Err("AI returned no translations.".into());
    }
    Ok(pairs)
}

impl FinanceView {
    pub(super) fn add_with_ai(&mut self, images: StartImages, cx: &mut Context<Self>) {
        let view = cx.entity();
        let start = self.project_root.join("temp");
        ask_source_with(cx, self.dark, start, TEXTS, images, move |cx, source| {
            view.update(cx, |this, cx| this.send_purchases(source, cx));
        });
    }

    /// Ctrl+V outside the fields: the picture of the clipboard is attached at once.
    pub(super) fn paste_receipt(&mut self, cx: &mut Context<Self>) {
        self.add_with_ai(StartImages::Clipboard, cx);
    }

    fn send_purchases(&mut self, source: Source, cx: &mut Context<Self>) {
        if source.manual {
            return self.review_purchases(source.text, cx);
        }
        let paths: Vec<PathBuf> = source.images;
        self.request_purchases(source.text, cx, move || {
            paths.iter().map(|path| read_image(path)).collect()
        });
    }

    /// A screenshot from the floating button goes to AI without the source window.
    pub(crate) fn add_with_ai_images(&mut self, cx: &mut Context<Self>, images: Vec<ImagePart>) {
        self.request_purchases(String::new(), cx, move || Ok(images));
    }

    fn request_purchases(
        &mut self,
        text: String,
        cx: &mut Context<Self>,
        images: impl FnOnce() -> Result<Vec<ImagePart>, String> + Send + 'static,
    ) {
        let root = self.project_root.clone();
        let view = cx.entity();
        let job = move || {
            ask_ai(
                &root,
                "finance_purchases_to_tsv",
                "RAW_DATA",
                &text,
                &images()?,
            )
        };
        run(cx, "Add with AI…", job, move |cx, answer| {
            view.update(cx, |this, cx| match answer {
                None => {}
                Some(Ok(text)) => {
                    let lines: Vec<String> = crate::ai::tsv_rows(&text)
                        .iter()
                        .map(|row| row.join("\t"))
                        .collect();
                    this.review_purchases(lines.join("\n"), cx);
                }
                Some(Err(err)) => open_message(cx, this.dark, TITLE, &err),
            });
        });
    }

    fn review_purchases(&mut self, text: String, cx: &mut Context<Self>) {
        let view = cx.entity();
        let date = self.date_input.read(cx).value().to_string();
        let date = match CivilDate::parse(&date) {
            Some(date) => date.format(),
            None => CivilDate::today().format(),
        };
        let symbol = self.default_symbol.clone();
        forms::review_purchases(cx, self.dark, text, date, symbol, move |cx, items, date| {
            view.update(cx, |this, cx| this.save_purchases(items, date, cx));
        });
    }

    fn save_purchases(&mut self, items: Vec<Purchase>, date: String, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let add = |item: &Purchase| -> Result<()> {
            let category = match db.category_id_by_name_and_type(&item.category, 0)? {
                Some(id) => id,
                None => db
                    .add_category(&item.category, 0)
                    .with_context(|| format!("category '{}'", item.category))?,
            };
            let name = forms::capitalize_first(&item.name);
            db.add_transaction(item.amount, &name, category, self.default_id, &date, "")
        };
        let errors: Vec<String> = items
            .iter()
            .filter_map(|item| add(item).err().map(|err| format!("{}: {err:#}", item.name)))
            .collect();
        let added = items.len() - errors.len();
        self.pending_date = Some(date);
        if self.pinned_category.is_none() {
            self.selected_category = None;
        }
        self.reload_catalogs();
        self.after_transactions_change(cx);
        if errors.is_empty() {
            let text = format!("Successfully added {added} purchases.");
            crate::toast::show(cx, &text, 3000, false);
            return;
        }
        let mut text = format!(
            "Added {added} purchases successfully.\n\nErrors:\n{}",
            errors[..errors.len().min(MAX_ERRORS)].join("\n")
        );
        if errors.len() > MAX_ERRORS {
            text.push_str(&format!("\n… and {} more", errors.len() - MAX_ERRORS));
        }
        open_message(cx, self.dark, "Results", &text);
    }

    /// English descriptions: known ones from the database, the rest from AI.
    pub(super) fn translate_descriptions(&mut self, cx: &mut Context<Self>) {
        let dark = self.dark;
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let found = db
            .in_transaction(|| db.fill_known_english())
            .and_then(|filled| Ok((filled, db.descriptions_missing_en(TRANSLATE_LIMIT)?)));
        let (filled, names) = match found {
            Ok(found) => found,
            Err(err) => return open_message(cx, dark, TRANSLATE_TITLE, &format!("{err:#}")),
        };
        if filled > 0 {
            self.reload_transactions(cx);
        }
        if names.is_empty() {
            let text = if filled > 0 {
                format!("Filled {filled} description(s) from existing translations.")
            } else {
                "All transactions already have English descriptions.".into()
            };
            return open_message(cx, dark, TRANSLATE_TITLE, &text);
        }
        let root = self.project_root.clone();
        let view = cx.entity();
        let sent = names.len();
        let job = move || ask_translations(&root, TRANSLATE_PROMPT, &names);

        run(cx, "Translating descriptions…", job, move |cx, answer| {
            let pairs = match answer {
                None => return,
                Some(Ok(pairs)) => pairs,
                Some(Err(err)) => return open_message(cx, dark, TRANSLATE_TITLE, &err),
            };
            let summary = format!(
                "Already filled from database before AI: {filled}.\nUnique descriptions sent to AI: {sent} (batch limit {TRANSLATE_LIMIT}). AI returned {} translation(s).",
                pairs.len()
            );
            forms::review_translations(cx, dark, summary, pairs, move |cx, pairs| {
                view.update(cx, |this, cx| this.save_translations(&pairs, cx));
            });
        });
    }

    /// Translate new descriptions a minute after the last added transaction, as Python.
    pub(super) fn arm_background_translate(&mut self, cx: &mut Context<Self>) {
        if self.presentation_mode || std::env::var_os("HSK_SKIP_BACKGROUND_AI").is_some() {
            return;
        }
        self.translate_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(BACKGROUND_PAUSE).await;
            let batch = this.update(cx, |this, cx| this.next_background_batch(cx));
            let Ok(Some((root, names))) = batch else {
                return;
            };
            // A failure stays silent: the next added transaction tries again.
            let job = move || ask_translations(&root, TRANSLATE_PROMPT, &names);
            let Ok(pairs) = cx.background_executor().spawn(async move { job() }).await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if let Some(db) = this.db.as_ref() {
                    let saved = db.in_transaction(|| {
                        pairs
                            .iter()
                            .try_for_each(|(text, english)| db.set_description_en(text, english))
                    });
                    if saved.is_ok() {
                        this.reload_transactions(cx);
                        this.arm_background_translate(cx);
                    }
                }
            });
        }));
    }

    fn next_background_batch(&mut self, cx: &mut Context<Self>) -> Option<(PathBuf, Vec<String>)> {
        let db = self.db.as_ref()?;
        let filled = db.in_transaction(|| db.fill_known_english()).ok()?;
        let names = db.descriptions_missing_en(TRANSLATE_LIMIT).ok()?;
        if filled > 0 {
            self.reload_transactions(cx);
        }
        (!names.is_empty()).then(|| (self.project_root.clone(), names))
    }

    fn save_translations(&mut self, pairs: &[(String, String)], cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let saved = db.in_transaction(|| {
            pairs
                .iter()
                .try_for_each(|(text, english)| db.set_description_en(text, english))
        });
        match saved {
            Ok(()) => {
                let text = format!("Saved {} translation(s).", pairs.len());
                crate::toast::show(cx, &text, 3000, false);
            }
            Err(err) => open_message(cx, self.dark, TRANSLATE_TITLE, &format!("{err:#}")),
        }
        self.reload_transactions(cx);
    }
}
