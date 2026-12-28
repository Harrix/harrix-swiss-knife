//! Durable store for an unsent Speech to text recording.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

const MIN_AUDIO_BYTES: u64 = 512;
const META_FILENAME: &str = "pending-speech.json";
const PENDING_STEM: &str = "pending-speech";
const SUPPORTED: [&str; 5] = [".wav", ".mp3", ".m4a", ".ogg", ".webm"];

/// An audio file waiting to be sent for recognition.
#[derive(Clone, Debug)]
pub struct PendingSpeech {
    pub path: PathBuf,
    pub mime_type: String,
}

impl PendingSpeech {
    pub fn size_bytes(&self) -> u64 {
        self.path.metadata().map(|meta| meta.len()).unwrap_or(0)
    }
}

/// Per-user pending speech folder.
pub fn default_pending_dir() -> PathBuf {
    if cfg!(windows) {
        let local = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| {
            dirs_home()
                .join("AppData")
                .join("Local")
                .to_string_lossy()
                .into_owned()
        });
        PathBuf::from(local)
            .join("HarrixSwissKnife")
            .join("speech_to_text")
    } else {
        let xdg = std::env::var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| dirs_home().join(".local").join("share"));
        xdg.join("harrix-swiss-knife").join("speech_to_text")
    }
}

/// Load the pending recording when file and metadata are valid.
pub fn load(root: &Path) -> Option<PendingSpeech> {
    let meta = read_meta(root);
    let Some(meta) = meta else {
        clear(root);
        return None;
    };
    let mut path = PathBuf::from(
        meta.get("path")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim(),
    );
    if !path.is_absolute() {
        path = root.join(path.file_name().unwrap_or_default());
    }
    let mut mime = meta
        .get("mime_type")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if mime.is_empty() {
        mime = mime_from_suffix(path.extension().and_then(|ext| ext.to_str()).unwrap_or(""))
            .unwrap_or("")
            .to_string();
    }
    let size = path.metadata().map(|item| item.len()).unwrap_or(0);
    if !path.is_file() || size < MIN_AUDIO_BYTES || mime.is_empty() {
        clear(root);
        return None;
    }
    Some(PendingSpeech {
        path,
        mime_type: mime,
    })
}

/// Copy `source` into the pending folder.
pub fn save(root: &Path, source: &Path) -> Result<PendingSpeech, String> {
    if !source.is_file() {
        return Err("Recording file missing".into());
    }
    let size = source.metadata().map(|item| item.len()).unwrap_or(0);
    if size < MIN_AUDIO_BYTES {
        return Err(format!("Recording is empty or too short ({size} bytes)"));
    }
    let suffix = source
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| format!(".{}", ext.to_ascii_lowercase()))
        .unwrap_or_default();
    let Some(mime) = mime_from_suffix(suffix.trim_start_matches('.')) else {
        return Err(format!(
            "Unsupported audio format: {}",
            if suffix.is_empty() { "(none)" } else { &suffix }
        ));
    };
    if !SUPPORTED.contains(&suffix.as_str()) {
        return Err(format!("Unsupported audio format: {suffix}"));
    }
    std::fs::create_dir_all(root).map_err(|err| err.to_string())?;
    let destination = root.join(format!("{PENDING_STEM}{suffix}"));
    let temporary = root.join(format!("{PENDING_STEM}{suffix}.tmp"));
    if source.canonicalize().ok() != destination.canonicalize().ok() {
        let _ = std::fs::remove_file(&temporary);
        std::fs::copy(source, &temporary).map_err(|err| err.to_string())?;
        if temporary.metadata().map(|item| item.len()).unwrap_or(0) < MIN_AUDIO_BYTES {
            let _ = std::fs::remove_file(&temporary);
            return Err("Could not preserve pending recording".into());
        }
        let _ = std::fs::remove_file(&destination);
        std::fs::rename(&temporary, &destination).map_err(|err| err.to_string())?;
    } else if !destination.is_file()
        || destination.metadata().map(|item| item.len()).unwrap_or(0) < MIN_AUDIO_BYTES
    {
        return Err("Could not preserve pending recording".into());
    }
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path == destination
                || path.file_name().and_then(|name| name.to_str()) == Some(META_FILENAME)
            {
                continue;
            }
            if path.is_file()
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with(PENDING_STEM))
            {
                let _ = std::fs::remove_file(path);
            }
        }
    }
    let meta = json!({
        "path": destination.to_string_lossy(),
        "mime_type": mime,
    });
    std::fs::write(
        root.join(META_FILENAME),
        serde_json::to_string_pretty(&meta).unwrap_or_default() + "\n",
    )
    .map_err(|err| err.to_string())?;
    Ok(PendingSpeech {
        path: destination,
        mime_type: mime.to_string(),
    })
}

/// Delete pending audio and metadata.
pub fn clear(root: &Path) {
    if !root.exists() {
        return;
    }
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.is_file() {
                let _ = std::fs::remove_file(path);
            }
        }
    }
    let _ = std::fs::remove_dir(root);
}

/// MIME type for a supported suffix, with or without the leading dot.
pub fn mime_from_suffix(suffix: &str) -> Option<&'static str> {
    match suffix.trim_start_matches('.').to_ascii_lowercase().as_str() {
        "wav" => Some("audio/wav"),
        "mp3" => Some("audio/mpeg"),
        "m4a" => Some("audio/m4a"),
        "ogg" => Some("audio/ogg"),
        "webm" => Some("audio/webm"),
        _ => None,
    }
}

/// Human-readable file size.
pub fn format_file_size(num_bytes: u64) -> String {
    if num_bytes < 1024 {
        format!("{num_bytes} B")
    } else if num_bytes < 1024 * 1024 {
        format!("{:.1} KB", num_bytes as f64 / 1024.0)
    } else {
        format!("{:.2} MB", num_bytes as f64 / (1024.0 * 1024.0))
    }
}

fn read_meta(root: &Path) -> Option<Value> {
    let meta_path = root.join(META_FILENAME);
    if !meta_path.is_file() {
        for suffix in SUPPORTED {
            let candidate = root.join(format!("{PENDING_STEM}{suffix}"));
            if candidate.is_file()
                && candidate.metadata().map(|item| item.len()).unwrap_or(0) >= MIN_AUDIO_BYTES
            {
                if let Some(mime) = mime_from_suffix(suffix) {
                    return Some(json!({"path": candidate, "mime_type": mime}));
                }
            }
        }
        return None;
    }
    let text = std::fs::read_to_string(meta_path).ok()?;
    serde_json::from_str(&text).ok()
}

fn dirs_home() -> PathBuf {
    std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_wav(path: &Path, size: usize) {
        let mut bytes = b"RIFF".to_vec();
        bytes.resize(size, b'x');
        std::fs::write(path, bytes).unwrap();
    }

    #[test]
    fn pending_store_save_load_clear() {
        let root = std::env::temp_dir().join(format!("hsk-speech-pending-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let source = root.join("clip.wav");
        write_wav(&source, MIN_AUDIO_BYTES as usize + 20);
        let store = root.join("pending");
        let saved = save(&store, &source).unwrap();
        assert!(saved.path.is_file());
        assert_eq!(saved.mime_type, "audio/wav");
        let loaded = load(&store).unwrap();
        assert_eq!(loaded.path, saved.path);
        clear(&store);
        assert!(load(&store).is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn pending_store_replaces_previous_extension() {
        let root = std::env::temp_dir().join(format!("hsk-speech-replace-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let wav = root.join("a.wav");
        write_wav(&wav, MIN_AUDIO_BYTES as usize + 8);
        let m4a = root.join("b.m4a");
        let mut bytes = b"ftyp".to_vec();
        bytes.resize(MIN_AUDIO_BYTES as usize + 4, b'y');
        std::fs::write(&m4a, bytes).unwrap();
        let store = root.join("pending");
        let first = save(&store, &wav).unwrap();
        let second = save(&store, &m4a).unwrap();
        assert_eq!(
            second.path.extension().and_then(|ext| ext.to_str()),
            Some("m4a")
        );
        assert!(!first.path.exists());
        let loaded = load(&store).unwrap();
        assert_eq!(loaded.path, second.path);
        assert_eq!(loaded.mime_type, "audio/m4a");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn pending_store_rejects_tiny_file() {
        let root = std::env::temp_dir().join(format!("hsk-speech-tiny-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let source = root.join("tiny.wav");
        std::fs::write(&source, b"tiny").unwrap();
        assert!(save(&root.join("pending"), &source)
            .unwrap_err()
            .contains("too short"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
