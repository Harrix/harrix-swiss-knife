//! Per-run action logs in `temp/action_output`, same files Python `ActionBase` writes.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_FILES: usize = 80;

static ACTIVE: Mutex<Option<PathBuf>> = Mutex::new(None);
static LAST: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Directory Python and the log browser both read.
pub fn output_dir(project_root: &Path) -> PathBuf {
    if let Ok(override_dir) = std::env::var("HSK_ACTION_OUTPUT_DIR") {
        let trimmed = override_dir.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    let temp = project_root.join("temp");
    if fs::create_dir_all(&temp).is_ok() {
        return temp.join("action_output");
    }
    user_fallback_dir()
}

fn user_fallback_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return PathBuf::from(local)
                .join("HarrixSwissKnife")
                .join("action_output");
        }
    }
    std::env::temp_dir()
        .join("HarrixSwissKnife")
        .join("action_output")
}

/// Start a new log for `action_id`. The previous run is closed first.
pub fn begin(project_root: &Path, action_id: &str) {
    finish();
    let dir = output_dir(project_root);
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    prune(&dir);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|item| item.as_millis())
        .unwrap_or(0);
    let stem: String = action_id
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .take(80)
        .collect();
    let path = dir.join(format!("{stem}_{stamp}.txt"));
    if fs::write(&path, format!("{action_id}\n")).is_ok() {
        if let Ok(mut last) = LAST.lock() {
            *last = Some(path.clone());
        }
        if let Ok(mut active) = ACTIVE.lock() {
            *active = Some(path);
        }
    }
}

/// Append one line to the open action log, or to the last finished log.
pub fn append(line: &str) {
    let path = ACTIVE
        .lock()
        .ok()
        .and_then(|active| active.clone())
        .or_else(|| LAST.lock().ok().and_then(|last| last.clone()));
    let Some(path) = path else {
        return;
    };
    if let Ok(mut file) = OpenOptions::new().append(true).open(path) {
        let _ = writeln!(file, "{line}");
    }
}

/// Append a finished result and close the log.
pub fn finish_with(text: &str) {
    let trimmed = text.trim_end();
    if !trimmed.is_empty() {
        for line in trimmed.lines() {
            append(line);
        }
    }
    finish();
}

/// Close the current log without adding more text.
pub fn finish() {
    if let Ok(mut active) = ACTIVE.lock() {
        *active = None;
    }
}

/// Keep the newest log files, matching Python's startup prune.
pub fn prune(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("txt"))
        .filter_map(|path| {
            let modified = path.metadata().ok()?.modified().ok()?;
            Some((modified, path))
        })
        .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, path) in files.into_iter().skip(MAX_FILES) {
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::{fs, prune, SystemTime, MAX_FILES, UNIX_EPOCH};

    #[test]
    fn writes_and_prunes_action_logs() {
        let dir = std::env::temp_dir().join(format!(
            "hsk-action-log-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|item| item.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("OnDemo_1.txt");
        fs::write(&path, "hello\n").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "hello\n");
        for index in 0..3 {
            fs::write(dir.join(format!("old_{index}.txt")), "x").unwrap();
        }
        prune(&dir);
        let left = fs::read_dir(&dir).unwrap().count();
        assert!(left <= MAX_FILES);
        let _ = fs::remove_dir_all(&dir);
    }
}
