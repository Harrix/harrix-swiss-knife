//! Rust replacements for screenshot AI / OCR / translate actions.

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context, Result};
use gpui_kit::App;
use serde_json::Value;

use crate::ai::{self, ImagePart};
use crate::image_table;
use crate::ocr;
use crate::text_result;

/// Longest answer preview in the log.
const PREVIEW_CHARS: usize = 120;

/// Run an AI or OCR action on one picture, for example a screenshot.
pub fn run(
    cx: &mut App,
    project_root: PathBuf,
    dark: bool,
    action_id: &str,
    image_path: PathBuf,
    note: Option<String>,
) {
    run_paths(cx, project_root, dark, action_id, vec![image_path], note);
}

/// Run an Images AI / OCR action on one or more files, one request per file.
pub fn run_paths(
    cx: &mut App,
    project_root: PathBuf,
    dark: bool,
    action_id: &str,
    image_paths: Vec<PathBuf>,
    note: Option<String>,
) {
    if image_paths.is_empty() {
        return;
    }
    let job = Job {
        root: project_root,
        dark,
        action: action_id.to_string(),
        paths: image_paths,
        started: Instant::now(),
    };
    crate::bg_jobs::begin();
    cx.spawn(async move |cx| {
        let mut answers = Vec::new();
        let total = job.paths.len();
        for (index, path) in job.paths.iter().enumerate() {
            let name = file_name(path);
            crate::console::print_line(&format!("🔵 [{}/{total}] {name}", index + 1));
            let toast_text = job.toast_text(index, &name);
            let (cancel, toast) = cx.update(|cx| {
                if job.is_local() {
                    crate::toast::begin_countdown(cx, &toast_text)
                } else {
                    crate::toast::begin_http(cx, &toast_text)
                }
            });
            let (root, action) = (job.root.clone(), job.action.clone());
            let (path, note) = (path.clone(), note.clone());
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let outcome = execute(&root, &action, &path, note.as_deref().unwrap_or(""));
                    crate::job_cancel::clear();
                    outcome
                })
                .await;
            let cancelled = cx.update(|cx| crate::toast::finish_http(cx, toast, &cancel));
            if cancelled {
                crate::bg_jobs::mark_cancelled();
                crate::bg_jobs::end();
                return;
            }
            match outcome {
                Ok(answer) => {
                    crate::console::print_line(&format!("📝 {}", preview(&answer)));
                    answers.push(answer);
                }
                Err(err) => {
                    let title = if job.is_local() {
                        "Recognize text"
                    } else {
                        "BotHub Error"
                    };
                    cx.update(|cx| text_result::show_text(cx, dark, title, &format!("{err:#}")));
                    crate::bg_jobs::end();
                    return;
                }
            }
        }
        cx.update(|cx| job.show(cx, answers));
        crate::bg_jobs::end();
    })
    .detach();
}

/// Pictures of one action run.
struct Job {
    root: PathBuf,
    dark: bool,
    action: String,
    paths: Vec<PathBuf>,
    started: Instant,
}

impl Job {
    fn is_local(&self) -> bool {
        self.action == "OnRecognizeTextWithOcr"
    }

    fn toast_text(&self, index: usize, name: &str) -> String {
        let kind = match self.action.as_str() {
            "OnScreenshotRegionTranslate" => return "OCR + translate…".into(),
            "OnAskScreenshotWithAI" => "Ask AI",
            "OnRecognizeTableWithAI" => "Table",
            _ => "OCR",
        };
        format!("{kind} [{}/{}]: {name}…", index + 1, self.paths.len())
    }

    /// Window title with the time that the action took.
    fn title(&self, name: &str) -> String {
        let seconds = self.started.elapsed().as_secs();
        format!("{name} — {:02}:{:02}", seconds / 60, seconds % 60)
    }

    fn show(self, cx: &mut App, answers: Vec<String>) {
        let count = answers.len();
        let done = match self.action.as_str() {
            "OnRecognizeTableWithAI" => {
                if !self.show_tables(cx, &answers) {
                    return;
                }
                format!("✅ Recognized table in {count} image(s)")
            }
            "OnScreenshotRegionTranslate" => {
                let code = ai::local_language_code(&self.root);
                let parts = parse_ocr_translate(&answers.concat(), &code);
                if parts.original.is_empty() && parts.translation.is_none() {
                    crate::console::print_line("No text recognized");
                    crate::action_log::finish();
                    crate::toast::show(cx, "No text recognized", 2000, false);
                    return;
                }
                let (title, done) = if parts.translation.is_some() {
                    (
                        "Recognized text + translation",
                        "✅ Recognized and translated",
                    )
                } else {
                    ("Recognized text", "✅ Recognized text")
                };
                let translation = parts.translation;
                text_result::show_ai_result(
                    cx,
                    self.root,
                    self.dark,
                    title,
                    &parts.original,
                    translation,
                    None,
                    None,
                    self.paths,
                );
                done.into()
            }
            "OnAskScreenshotWithAI" => {
                let title = self.title("Ask AI answer");
                self.show_markdown(cx, &title, &answers.join("\n\n"));
                format!("✅ Answer for {count} image(s)")
            }
            _ => {
                let title = self.title("Result");
                let sections: Vec<_> = answers
                    .iter()
                    .map(|answer| ocr_text_to_markdown(answer))
                    .collect();
                self.show_markdown(cx, &title, &sections.join("\n\n---\n\n"));
                format!("✅ Recognized text in {count} image(s)")
            }
        };
        crate::toast::show(cx, &done, 2000, true);
    }

    fn show_markdown(self, cx: &mut App, title: &str, text: &str) {
        let (folder, name) = markdown_save_target(&self.paths);
        let folder = Some(folder);
        text_result::show_ai_result(
            cx,
            self.root,
            self.dark,
            title,
            text,
            None,
            folder,
            Some(name),
            self.paths,
        );
    }

    /// Returns `false` when no picture has a table.
    fn show_tables(&self, cx: &mut App, answers: &[String]) -> bool {
        let mut tables = Vec::new();
        for answer in answers {
            let found = image_table::parse_tables(answer);
            if found.is_empty() {
                let line = format!("⚠️ No table in response: {}", preview(answer));
                crate::console::print_line(&line);
            }
            tables.extend(found);
        }
        if tables.is_empty() {
            text_result::show_text(
                cx,
                self.dark,
                "Recognize table (AI)",
                "❌ No table recognized",
            );
            return false;
        }
        crate::table_result::copy_tables(cx, &tables);
        crate::console::print_line("📋 Table copied to clipboard (paste into Excel)");
        crate::action_log::finish();
        let folder = parent(&self.paths[0]);
        let name = image_table::workbook_name(&self.paths, &tables);
        let title = self.title("Table");
        crate::table_result::show_tables(cx, self.dark, &title, tables, folder, name);
        true
    }
}

/// Send one picture and return the raw answer.
fn execute(root: &Path, action: &str, path: &Path, note: &str) -> Result<String> {
    if action == "OnRecognizeTextWithOcr" {
        return ocr::recognize_file(path);
    }
    let bytes = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let (prompt, model) = match action {
        "OnAskScreenshotWithAI" => {
            let note = match note.trim() {
                "" => "(none — answer based only on the screenshot)",
                note => note,
            };
            (
                ai::build_prompt(root, "image_ask", &[("NOTE", note)])?,
                None,
            )
        }
        "OnRecognizeTextWithAI" => (ai::build_prompt(root, "image_ocr_to_markdown", &[])?, None),
        "OnRecognizeTableWithAI" => (table_prompt(root)?, ai_table_model(root)),
        "OnScreenshotRegionTranslate" => {
            let code = ai::local_language_code(root);
            let vars = [
                ("LOCAL_LANGUAGE", ai::local_language_name(&code)),
                ("LOCAL_LANGUAGE_CODE", code.as_str()),
            ];
            (ai::build_prompt(root, "image_ocr_translate", &vars)?, None)
        }
        other => anyhow::bail!("Unknown image action {other}"),
    };
    if let Some(model) = &model {
        crate::console::print_line(&format!("🤖 Model: {model}"));
    }
    // `ask` converts every picture to PNG of the allowed size.
    let image: ImagePart = (bytes, String::new());
    ai::ask(root, &prompt, &[image], model.as_deref())
}

fn preview(answer: &str) -> String {
    let line = answer.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.is_empty() {
        return "(empty)".into();
    }
    if line.chars().count() <= PREVIEW_CHARS {
        return line;
    }
    line.chars().take(PREVIEW_CHARS - 3).collect::<String>() + "..."
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn parent(path: &Path) -> PathBuf {
    path.parent().unwrap_or(path).to_path_buf()
}

/// Folder and name for the note: beside the pictures, but not inside their `img` folder.
fn markdown_save_target(paths: &[PathBuf]) -> (PathBuf, String) {
    let first = parent(&paths[0]);
    let common = first
        .ancestors()
        .find(|folder| paths.iter().all(|path| path.starts_with(folder)))
        .unwrap_or(&first);
    let folder = match common.parent() {
        Some(above) if common.file_name().is_some_and(|name| name == "img") => above,
        _ => common,
    };
    let name = match paths {
        [path] => {
            let stem = path.file_stem().unwrap_or_default().to_string_lossy();
            format!("{}.md", date_in_name(&stem).unwrap_or(&stem))
        }
        _ => "ocr-scans.md".into(),
    };
    (folder.to_path_buf(), name)
}

/// `YYYY-MM-DD` inside a file name.
fn date_in_name(stem: &str) -> Option<&str> {
    let is_date = |text: &str| {
        text.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 4 | 7) {
                byte == b'-'
            } else {
                byte.is_ascii_digit()
            }
        })
    };
    (0..stem.len())
        .filter_map(|start| stem.get(start..start + 10))
        .find(|text| is_date(text))
}

pub(crate) fn ocr_text_to_markdown(text: &str) -> String {
    let paragraphs: Vec<&str> = text
        .split('\n')
        .map(str::trim)
        .filter(|paragraph| !paragraph.is_empty())
        .collect();
    if paragraphs.is_empty() {
        "_No text recognized._".into()
    } else {
        paragraphs.join("\n\n")
    }
}

fn table_prompt(project_root: &Path) -> Result<String> {
    ai::build_prompt(project_root, "image_table_to_excel", &[]).or_else(|_| {
        Ok("Extract every table from the image as JSON {\"tables\":[{\"rows\":[[...]]}]}.".into())
    })
}

fn ai_table_model(project_root: &Path) -> Option<String> {
    crate::config::load_app_config(project_root).and_then(|config| {
        config
            .get("ai")
            .and_then(|ai| ai.get("image_table_model"))
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
    })
}

pub(crate) struct OcrTranslateParts {
    pub original: String,
    pub translation: Option<String>,
}

pub(crate) fn parse_ocr_translate(answer: &str, local_code: &str) -> OcrTranslateParts {
    if let Some((original, translation)) = split_joined_translate(answer) {
        return OcrTranslateParts {
            original,
            translation: Some(translation),
        };
    }
    let json_text = extract_json(answer).unwrap_or_else(|| answer.to_string());
    let Ok(value) = serde_json::from_str::<Value>(&json_text) else {
        return OcrTranslateParts {
            original: answer.to_string(),
            translation: None,
        };
    };
    let original = value
        .get("original")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let translation = value
        .get("translation")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let language = value
        .get("language")
        .and_then(Value::as_str)
        .unwrap_or("und");
    let is_local = value
        .get("is_local")
        .and_then(Value::as_bool)
        .unwrap_or(translation.is_empty() || language == local_code || translation == original);
    if original.is_empty() && translation.is_empty() {
        return OcrTranslateParts {
            original: String::new(),
            translation: None,
        };
    }
    if is_local || translation.is_empty() || translation == original {
        OcrTranslateParts {
            original: if original.is_empty() {
                translation
            } else {
                original
            },
            translation: None,
        }
    } else {
        OcrTranslateParts {
            original,
            translation: Some(translation),
        }
    }
}

fn split_joined_translate(answer: &str) -> Option<(String, String)> {
    let (original, translation) = answer.split_once("\n\n---\n\n")?;
    let original = original.trim();
    let translation = translation.trim();
    if original.is_empty() || translation.is_empty() {
        None
    } else {
        Some((original.to_string(), translation.to_string()))
    }
}

fn extract_json(text: &str) -> Option<String> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    (end > start).then(|| text[start..=end].to_string())
}

#[cfg(test)]
mod tests {
    use super::{markdown_save_target, preview};
    use std::path::PathBuf;

    #[test]
    fn note_is_saved_beside_the_pictures() {
        let one = [PathBuf::from("d/2024/img/scan 2024-05-06.jpg")];
        assert_eq!(
            markdown_save_target(&one),
            (PathBuf::from("d/2024"), "2024-05-06.md".into())
        );
        let two = [PathBuf::from("d/a/1.png"), PathBuf::from("d/b/2.png")];
        assert_eq!(
            markdown_save_target(&two),
            (PathBuf::from("d"), "ocr-scans.md".into())
        );
        let plain = [PathBuf::from("d/страница 1.png")];
        assert_eq!(markdown_save_target(&plain).1, "страница 1.md");
    }

    #[test]
    fn long_answer_is_cut_in_the_log() {
        assert_eq!(preview(" a\nb "), "a b");
        assert_eq!(preview(&"я".repeat(200)).chars().count(), 120);
    }

    #[test]
    fn parse_ocr_translate_keeps_local_text_only() {
        let parts = super::parse_ocr_translate(
            r#"{"original":"Привет","translation":"","language":"ru","is_local":true}"#,
            "ru",
        );
        assert_eq!(parts.original, "Привет");
        assert!(parts.translation.is_none());
    }

    #[test]
    fn parse_ocr_translate_keeps_foreign_translation() {
        let parts = super::parse_ocr_translate(
            r#"{"original":"Hello","translation":"Привет","language":"en","is_local":false}"#,
            "ru",
        );
        assert_eq!(parts.original, "Hello");
        assert_eq!(parts.translation.as_deref(), Some("Привет"));
    }

    #[test]
    fn parse_ocr_translate_reads_joined_preview() {
        let parts = super::parse_ocr_translate("Hello\n\n---\n\nПривет", "ru");
        assert_eq!(parts.original, "Hello");
        assert_eq!(parts.translation.as_deref(), Some("Привет"));
    }
}
