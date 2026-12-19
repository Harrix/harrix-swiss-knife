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
    let action = action_id.to_string();
    cx.spawn(async move |cx| {
        let root = project_root.clone();
        let path = image_path.clone();
        let action_for_job = action.clone();
        let note_for_job = note.clone();
        let outcome = cx
            .background_executor()
            .spawn(async move { execute(&root, &action_for_job, &path, note_for_job.as_deref(), ask_note) })
            .await;
        let _ = cx.update(|cx| match outcome {
            Ok((title, text)) => text_result::show_text(cx, dark, &title, &text),
            Err(err) => text_result::show_text(cx, dark, "AI error", &format!("{err:#}")),
        });
    })
    .detach();
}

fn execute(
    project_root: &Path,
    action_id: &str,
    image_path: &Path,
    note: Option<&str>,
    ask_note: bool,
) -> Result<(String, String)> {
    let bytes = std::fs::read(image_path).with_context(|| format!("read {}", image_path.display()))?;
    let image: ImagePart = (bytes, "image/png".into());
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
            Ok(("Recognize text".into(), markdown_or_empty(&answer)))
        }
        "OnRecognizeTableWithAI" => {
            let prompt = table_prompt(project_root)?;
            let model = ai_table_model(project_root);
            let answer = ai::ask(project_root, &prompt, &[image], model.as_deref())?;
            Ok(("Recognize table".into(), table_as_tsv(&answer)))
        }
        "OnRecognizeTextWithOcr" => {
            let text = ocr::recognize_file(image_path)?;
            Ok(("OCR".into(), markdown_or_empty(&text)))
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
            Ok(("OCR + translate".into(), format_translate(&answer, &code)))
        }
        other => anyhow::bail!("Unknown image action {other}"),
    }
}

fn markdown_or_empty(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        "_No text recognized._".into()
    } else {
        trimmed.to_string()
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
                        .or_else(|| cell.get("text").and_then(Value::as_str).map(ToOwned::to_owned))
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

fn format_translate(answer: &str, local_code: &str) -> String {
    let json_text = extract_json(answer).unwrap_or_else(|| answer.to_string());
    let Ok(value) = serde_json::from_str::<Value>(&json_text) else {
        return answer.to_string();
    };
    let original = value
        .get("original")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let translation = value
        .get("translation")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let language = value
        .get("language")
        .and_then(Value::as_str)
        .unwrap_or("und");
    let is_local = value
        .get("is_local")
        .and_then(Value::as_bool)
        .unwrap_or(translation.is_empty() || language == local_code || translation == original);
    if original.is_empty() && translation.is_empty() {
        return "_No text recognized._".into();
    }
    if is_local || translation.is_empty() || translation == original {
        original.to_string()
    } else {
        format!("{original}\n\n---\n\n{translation}")
    }
}

fn extract_json(text: &str) -> Option<String> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    (end > start).then(|| text[start..=end].to_string())
}
