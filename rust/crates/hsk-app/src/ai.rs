//! OpenAI-compatible chat / vision / speech client for the configured AI provider.

use std::path::Path;
use std::time::Duration;

use anyhow::{anyhow, bail, Context, Result};
use base64::Engine as _;
use image::imageops::FilterType;
use serde_json::{json, Value};

use crate::config::load_app_config;

/// One vision payload: raw bytes and MIME type.
pub type ImagePart = (Vec<u8>, String);

/// Chat or speech connection resolved from `config.json`.
#[derive(Clone, Debug)]
pub struct AiConnection {
    pub provider: String,
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub speech_model: String,
    pub proxy: Option<String>,
    pub max_image_side: u32,
}

/// Load chat connection settings. Speech uses `for_speech`.
pub fn connection(project_root: &Path, for_speech: bool) -> Result<AiConnection> {
    let config = load_app_config(project_root).context("config.json")?;
    let ai = config.get("ai").cloned().unwrap_or(Value::Null);
    let provider = if for_speech {
        ai.get("speech_provider")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .or_else(|| ai.get("provider").and_then(Value::as_str))
            .unwrap_or("bothub.ru")
            .to_string()
    } else {
        ai.get("provider")
            .and_then(Value::as_str)
            .unwrap_or("bothub.ru")
            .to_string()
    };
    let api_key = api_key(&ai, &provider);
    if api_key.is_empty() || api_key.starts_with("paste-your-") {
        bail!("AI API key is not configured for {provider}");
    }
    let settings = ai
        .get("providers")
        .and_then(|providers| providers.get(&provider));
    let (default_url, default_model, default_speech) = provider_defaults(&provider);
    let base_url = settings
        .and_then(|value| value.get("base_url"))
        .and_then(Value::as_str)
        .unwrap_or(default_url)
        .trim_end_matches('/')
        .to_string();
    let model = settings
        .and_then(|value| value.get("model"))
        .and_then(Value::as_str)
        .unwrap_or(default_model)
        .to_string();
    let speech_model = settings
        .and_then(|value| value.get("speech_model"))
        .and_then(Value::as_str)
        .unwrap_or(default_speech)
        .to_string();
    let proxy = ai
        .get("proxy")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    let max_image_side = ai
        .get("max_image_side")
        .and_then(Value::as_u64)
        .unwrap_or(1600) as u32;
    Ok(AiConnection {
        provider,
        api_key,
        base_url,
        model,
        speech_model,
        proxy,
        max_image_side,
    })
}

fn provider_defaults(provider: &str) -> (&'static str, &'static str, &'static str) {
    match provider {
        "bothub" => (
            "https://bothub.chat/api/v2/openai/v1",
            "gpt-5.4",
            "gemini-3.1-flash-lite-preview",
        ),
        "openai" => ("https://api.openai.com/v1", "gpt-4.1", "whisper-1"),
        "openrouter" => (
            "https://openrouter.ai/api/v1",
            "openai/gpt-4.1",
            "openai/whisper-large-v3",
        ),
        _ => (
            "https://openai.bothub.ru/v1",
            "gpt-5.4",
            "gemini-3.1-flash-lite-preview",
        ),
    }
}

fn api_key(ai: &Value, provider: &str) -> String {
    let keys = ai.get("api_keys");
    let aliases = match provider {
        "bothub.ru" => ["bothub.ru", "bothub_ru", "bothub-ru"],
        other => [other, other, other],
    };
    for alias in aliases {
        if let Some(value) = keys.and_then(|map| map.get(alias)).and_then(Value::as_str) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    String::new()
}

/// Prompt template from `ai.prompts`, with `{{NAME}}` substitutions.
pub fn build_prompt(project_root: &Path, key: &str, vars: &[(&str, &str)]) -> Result<String> {
    let config = load_app_config(project_root).context("config.json")?;
    let template = config
        .get("ai")
        .and_then(|ai| ai.get("prompts"))
        .and_then(|prompts| prompts.get(key))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| anyhow!("Prompt {key} is not configured in config.json"))?;
    let mut text = template.to_string();
    for (name, value) in vars {
        text = text.replace(&format!("{{{{{name}}}}}"), value);
    }
    Ok(text)
}

/// `apps.local_language`, default `ru`.
pub fn local_language_code(project_root: &Path) -> String {
    load_app_config(project_root)
        .and_then(|config| {
            config
                .get("apps")
                .and_then(|apps| apps.get("local_language"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .unwrap_or_else(|| "ru".into())
}

/// Display name used by macros prompts.
pub fn local_language_name(code: &str) -> &'static str {
    match code {
        "ru" => "Russian",
        "en" => "English",
        "de" => "German",
        _ => "Russian",
    }
}

/// Downscale an image so the longest side is at most `max_side`, then PNG.
pub fn prepare_image(bytes: &[u8], max_side: u32) -> Result<ImagePart> {
    let image = image::load_from_memory(bytes).context("decode image")?;
    let (width, height) = (image.width(), image.height());
    let longest = width.max(height);
    let prepared = if longest > max_side && max_side > 0 {
        let scale = max_side as f32 / longest as f32;
        image.resize(
            ((width as f32) * scale).round().max(1.0) as u32,
            ((height as f32) * scale).round().max(1.0) as u32,
            FilterType::Triangle,
        )
    } else {
        image
    };
    let mut png = Vec::new();
    prepared
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .context("encode png")?;
    Ok((png, "image/png".into()))
}

/// Send a chat completion and return assistant text.
pub fn chat(
    conn: &AiConnection,
    prompt: &str,
    images: &[ImagePart],
    audio: Option<&(Vec<u8>, String)>,
    model_override: Option<&str>,
) -> Result<String> {
    let model = model_override.unwrap_or(&conn.model);
    let content = if images.is_empty() && audio.is_none() {
        json!(prompt)
    } else {
        let mut parts = vec![json!({"type": "text", "text": prompt})];
        for (bytes, mime) in images {
            let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
            parts.push(json!({
                "type": "image_url",
                "image_url": {"url": format!("data:{mime};base64,{b64}"), "detail": "auto"}
            }));
        }
        if let Some((bytes, mime)) = audio {
            let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
            parts.push(json!({
                "type": "image_url",
                "image_url": {"url": format!("data:{mime};base64,{b64}"), "detail": "auto"}
            }));
        }
        json!(parts)
    };
    let body = json!({
        "model": model,
        "messages": [{"role": "user", "content": content}],
    });
    let url = format!("{}/chat/completions", conn.base_url);
    let mut config = ureq::post(&url)
        .header("Authorization", &format!("Bearer {}", conn.api_key))
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .config()
        .timeout_global(Some(Duration::from_secs(120)));
    if let Some(proxy) = conn.proxy.as_deref() {
        if let Ok(proxy) = ureq::Proxy::new(proxy) {
            config = config.proxy(Some(proxy));
        }
    }
    let mut request = config.build();
    if conn.provider == "openrouter" {
        request = request
            .header(
                "HTTP-Referer",
                "https://github.com/Harrix/harrix-swiss-knife",
            )
            .header("X-Title", "Harrix Swiss Knife");
    }
    let mut response = request
        .send_json(&body)
        .with_context(|| format!("AI request to {}", conn.provider))?;
    let status = response.status();
    let text = response
        .body_mut()
        .read_to_string()
        .context("read AI response")?;
    if !status.is_success() {
        bail!("AI HTTP {status}: {text}");
    }
    let value: Value = serde_json::from_str(&text).context("parse AI JSON")?;
    if let Some(error) = value.get("error") {
        bail!("AI error: {error}");
    }
    let content = value
        .pointer("/choices/0/message/content")
        .cloned()
        .unwrap_or(Value::Null);
    let answer = match content {
        Value::String(text) => text,
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    };
    let stripped = strip_fences(answer.trim());
    if stripped.is_empty() {
        bail!("Empty AI answer");
    }
    Ok(stripped)
}

/// Transcribe WAV/other audio with the speech model.
pub fn transcribe(project_root: &Path, audio: &[u8], mime: &str) -> Result<String> {
    if audio.len() < 512 {
        bail!("Recording is too short");
    }
    let conn = connection(project_root, true)?;
    let prompt = build_prompt(project_root, "speech_transcription", &[])?;
    chat(
        &conn,
        &prompt,
        &[],
        Some(&(audio.to_vec(), mime.to_string())),
        Some(&conn.speech_model),
    )
}

/// Convenience: load connection and run one chat request.
pub fn ask(
    project_root: &Path,
    prompt: &str,
    images: &[ImagePart],
    model_override: Option<&str>,
) -> Result<String> {
    let conn = connection(project_root, false)?;
    let prepared: Result<Vec<ImagePart>> = images
        .iter()
        .map(|(bytes, _)| prepare_image(bytes, conn.max_image_side))
        .collect();
    chat(&conn, prompt, &prepared?, None, model_override)
}

fn strip_fences(text: &str) -> String {
    let trimmed = text.trim();
    if let Some(rest) = trimmed.strip_prefix("```") {
        let rest = rest.split_once('\n').map(|(_, body)| body).unwrap_or(rest);
        if let Some(body) = rest.strip_suffix("```") {
            return body.trim().to_string();
        }
    }
    trimmed.to_string()
}

/// Skip blank lines and markdown fences, then split TSV rows.
pub fn tsv_rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("```"))
        .map(|line| {
            line.split('\t')
                .map(|cell| cell.trim().to_string())
                .collect()
        })
        .collect()
}
