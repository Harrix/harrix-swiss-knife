//! Rust replacements for screenshot AI / OCR / translate actions.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::Value;

use crate::ai::{self, ImagePart};
use crate::ocr;
use crate::text_result;

/// Run a screenshot image action without the Python worker.
pub fn run(
    cx: &mut gpui_kit::App,
    project_root: PathBuf,
    dark: bool,
    action_id: &str,
    image_path: PathBuf,
    note: Option<String>,
    ask_note: bool,
) {
    run_paths(
        cx,
        project_root,
        dark,
        action_id,
        vec![image_path],
        note,
        ask_note,
    );
}

/// Run an Images AI / OCR action on one or more files.
pub fn run_paths(
    cx: &mut gpui_kit::App,
    project_root: PathBuf,
    dark: bool,
    action_id: &str,
    image_paths: Vec<PathBuf>,
    note: Option<String>,
    ask_note: bool,
) {
    if image_paths.is_empty() {
        return;
    }
    let action = action_id.to_string();
    let toast_label = if image_paths.len() > 1 {
        format!("Recognizing {} images…", image_paths.len())
    } else {
        "Working with AI…".into()
    };
    let (cancel, toast) = crate::toast::begin_http(cx, &toast_label);
    cx.spawn(async move |cx| {
        let root = project_root.clone();
        let paths = image_paths.clone();
        let action_for_job = action.clone();
        let note_for_job = note.clone();
        let job_cancel = cancel.clone();
        let outcome = cx
            .background_executor()
            .spawn(async move {
                crate::job_cancel::install(&job_cancel);
                let outcome = execute_many(
                    &root,
                    &action_for_job,
                    &paths,
                    note_for_job.as_deref(),
                    ask_note,
                );
                crate::job_cancel::clear();
                outcome
            })
            .await;
        let _ = cx.update(|cx| {
            if crate::toast::finish_http(cx, toast, &cancel) {
                return;
            }
            match outcome {
                Ok((title, text)) if action == "OnRecognizeTableWithAI" => {
                    let (folder, save_name) = markdown_save_target(&image_paths);
                    let save_name = save_name.trim_end_matches(".md").to_string() + ".xlsx";
                    if let Some(tables) = crate::table_result::parse_tables(&text) {
                        crate::table_result::show_tables(
                            cx, dark, &title, tables, folder, save_name,
                        );
                    } else {
                        text_result::show_result(cx, dark, &title, &table_as_tsv(&text), folder);
                    }
                }
                Ok((title, text)) if action == "OnScreenshotRegionTranslate" => {
                    let parts = parse_ocr_translate(&text, &ai::local_language_code(&project_root));
                    let (folder, save_name) = markdown_save_target(&image_paths);
                    text_result::show_ai_result(
                        cx,
                        project_root,
                        dark,
                        &title,
                        &parts.original,
                        parts.translation,
                        folder,
                        Some(save_name),
                    );
                }
                Ok((title, text))
                    if matches!(
                        action.as_str(),
                        "OnAskScreenshotWithAI"
                            | "OnRecognizeTextWithAI"
                            | "OnRecognizeTextWithOcr"
                    ) =>
                {
                    let (folder, save_name) = markdown_save_target(&image_paths);
                    text_result::show_ai_result(
                        cx,
                        project_root,
                        dark,
                        &title,
                        &text,
                        None,
                        folder,
                        Some(save_name),
                    );
                }
                Ok((title, text)) => text_result::show_text(cx, dark, &title, &text),
                Err(err) => text_result::show_text(cx, dark, "AI error", &format!("{err:#}")),
            }
        });
    })
    .detach();
}

fn execute_many(
    project_root: &Path,
    action_id: &str,
    image_paths: &[PathBuf],
    note: Option<&str>,
    ask_note: bool,
) -> Result<(String, String)> {
    let mut sections = Vec::new();
    for (index, path) in image_paths.iter().enumerate() {
        let (_title, text) = execute(project_root, action_id, path, note, ask_note)?;
        if image_paths.len() > 1 {
            sections.push(format!(
                "[{}/{}] {}\n{text}",
                index + 1,
                image_paths.len(),
                path.display()
            ));
        } else {
            sections.push(text);
        }
    }
    let title = match action_id {
        "OnAskScreenshotWithAI" => "Ask AI",
        "OnRecognizeTextWithAI" | "OnRecognizeTextWithOcr" => "Recognize text",
        "OnRecognizeTableWithAI" => "Recognize table",
        "OnScreenshotRegionTranslate" => "OCR + translate",
        other => other,
    };
    let joined = if matches!(
        action_id,
        "OnRecognizeTextWithAI" | "OnRecognizeTextWithOcr"
    ) {
        sections
            .iter()
            .map(|section| section.trim().to_string())
            .collect::<Vec<_>>()
            .join("\n\n---\n\n")
    } else {
        sections.join("\n\n")
    };
    Ok((title.into(), joined))
}

fn execute(
    project_root: &Path,
    action_id: &str,
    image_path: &Path,
    note: Option<&str>,
    ask_note: bool,
) -> Result<(String, String)> {
    let bytes =
        std::fs::read(image_path).with_context(|| format!("read {}", image_path.display()))?;
    let mime = mime_for(image_path);
    let image: ImagePart = (bytes, mime);
    match action_id {
        "OnAskScreenshotWithAI" => {
            let note = if ask_note {
                note.unwrap_or("").to_string()
            } else {
                note.unwrap_or("").to_string()
            };
            let note_text = if note.trim().is_empty() {
                "(none — answer based only on the screenshot)"
            } else {
                note.trim()
            };
            let prompt = ai::build_prompt(project_root, "image_ask", &[("NOTE", note_text)])?;
            let answer = ai::ask(project_root, &prompt, &[image], None)?;
            Ok(("Ask AI".into(), answer))
        }
        "OnRecognizeTextWithAI" => {
            let prompt = ai::build_prompt(project_root, "image_ocr_to_markdown", &[])?;
            let answer = ai::ask(project_root, &prompt, &[image], None)?;
            Ok(("Recognize text".into(), ocr_text_to_markdown(&answer)))
        }
        "OnRecognizeTableWithAI" => {
            let prompt = table_prompt(project_root)?;
            let model = ai_table_model(project_root);
            let answer = ai::ask(project_root, &prompt, &[image], model.as_deref())?;
            Ok(("Recognize table".into(), answer))
        }
        "OnRecognizeTextWithOcr" => {
            let text = ocr::recognize_file(image_path)?;
            Ok(("OCR".into(), ocr_text_to_markdown(&text)))
        }
        "OnScreenshotRegionTranslate" => {
            let code = ai::local_language_code(project_root);
            let name = ai::local_language_name(&code);
            let prompt = ai::build_prompt(
                project_root,
                "image_ocr_translate",
                &[("LOCAL_LANGUAGE", name), ("LOCAL_LANGUAGE_CODE", &code)],
            )?;
            let answer = ai::ask(project_root, &prompt, &[image], None)?;
            let parts = parse_ocr_translate(&answer, &code);
            let text = match &parts.translation {
                Some(translation) => format!("{}\n\n---\n\n{translation}", parts.original),
                None => parts.original,
            };
            Ok(("OCR + translate".into(), text))
        }
        other => anyhow::bail!("Unknown image action {other}"),
    }
}

fn markdown_save_target(paths: &[PathBuf]) -> (Option<PathBuf>, String) {
    let folder = paths.first().and_then(|path| path.parent()).map(|parent| {
        if parent.file_name().and_then(|name| name.to_str()) == Some("img") {
            parent.parent().unwrap_or(parent).to_path_buf()
        } else {
            parent.to_path_buf()
        }
    });
    let name = if paths.len() == 1 {
        let stem = paths[0]
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("ocr");
        format!("{stem}.md")
    } else {
        "ocr-scans.md".into()
    };
    (folder, name)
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

fn mime_for(path: &Path) -> String {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "tif" | "tiff" => "image/tiff",
        "avif" => "image/avif",
        _ => "image/png",
    }
    .into()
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

fn table_as_tsv(answer: &str) -> String {
    let parsed: Result<Value, _> = serde_json::from_str(answer);
    let Ok(value) = parsed else {
        return answer.to_string();
    };
    let tables = value
        .get("tables")
        .and_then(Value::as_array)
        .cloned()
        .or_else(|| value.as_array().cloned())
        .unwrap_or_default();
    if tables.is_empty() {
        return answer.to_string();
    }
    let mut out = String::new();
    for (index, table) in tables.iter().enumerate() {
        if index > 0 {
            out.push_str("\n\n");
        }
        let rows = table
            .get("rows")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for row in rows {
            let cells = row.as_array().cloned().unwrap_or_default();
            let line = cells
                .iter()
                .map(|cell| {
                    cell.as_str()
                        .map(ToOwned::to_owned)
                        .or_else(|| {
                            cell.get("text")
                                .and_then(Value::as_str)
                                .map(ToOwned::to_owned)
                        })
                        .unwrap_or_else(|| cell.to_string())
                })
                .collect::<Vec<_>>()
                .join("\t");
            out.push_str(&line);
            out.push('\n');
        }
    }
    out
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
            original: "_No text recognized._".into(),
            translation: None,
        };
    }
    if is_local || translation.is_empty() || translation == original {
        OcrTranslateParts {
            original,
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
