//! Copy Oculus Quest screenshots into `{path_backups}/Oculus/Screenshots`.

use std::path::Path;

use super::adb::{adb_pull, run_adb};

const QUEST_SCREENSHOTS_DIR: &str = "/sdcard/Oculus/Screenshots";
const IMAGE_SUFFIXES: &[&str] = &[".jpg", ".jpeg", ".png", ".webp", ".bmp"];

pub struct QuestBackupResult {
    pub ok: bool,
    pub lines: Vec<String>,
}

pub fn backup_quest_screenshots(adb: &Path, serial: &str, dest: &Path) -> QuestBackupResult {
    let _ = std::fs::create_dir_all(dest);
    let names = match list_quest_screenshot_names(adb, serial) {
        Ok(names) => names,
        Err(err) => {
            return QuestBackupResult {
                ok: false,
                lines: vec![format!("❌ {err}")],
            };
        }
    };
    if names.is_empty() {
        return QuestBackupResult {
            ok: true,
            lines: vec![format!("ℹ️ `{QUEST_SCREENSHOTS_DIR}` is empty.")],
        };
    }
    let mut copied = 0;
    let mut skipped = 0;
    let mut failed = 0;
    let mut lines = vec![format!("Found {} screenshot(s) on Quest.", names.len())];
    for name in names {
        if crate::job_cancel::cancelled() {
            lines.push("Cancelled.".into());
            return QuestBackupResult { ok: false, lines };
        }
        let local_path = dest.join(&name);
        if local_path.is_file() {
            skipped += 1;
            continue;
        }
        let remote = format!("{QUEST_SCREENSHOTS_DIR}/{name}");
        let out = adb_pull(adb, serial, &remote, &local_path);
        if !out.ok || !local_path.is_file() {
            failed += 1;
            let detail = out.text();
            lines.push(format!(
                "❌ `{name}`: {}",
                if detail.is_empty() {
                    format!("exit {}", out.code)
                } else {
                    detail
                }
            ));
            let _ = std::fs::remove_file(&local_path);
            continue;
        }
        copied += 1;
    }
    let ok = failed == 0;
    let message = format!(
        "Copied {copied}, skipped {skipped}, failed {failed} → `{}`",
        dest.display()
    );
    if ok {
        lines.push(format!("✅ {message}"));
    } else {
        lines.push(format!("⚠️ {message}"));
    }
    QuestBackupResult { ok, lines }
}

fn list_quest_screenshot_names(adb: &Path, serial: &str) -> Result<Vec<String>, String> {
    let out = run_adb(
        adb,
        &["-s", serial, "shell", "ls", "-1", QUEST_SCREENSHOTS_DIR],
    );
    if !out.ok {
        let detail = out.text();
        return Err(if detail.is_empty() {
            format!("adb ls failed with exit code {}", out.code)
        } else {
            detail
        });
    }
    let mut names: Vec<String> = out
        .stdout
        .lines()
        .map(str::trim)
        .filter(|name| is_quest_screenshot_name(name))
        .map(ToOwned::to_owned)
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    Ok(names)
}

fn is_quest_screenshot_name(name: &str) -> bool {
    let stem = name.trim();
    if stem.is_empty() || stem == "." || stem == ".." {
        return false;
    }
    let lower = stem.to_lowercase();
    IMAGE_SUFFIXES.iter().any(|suffix| lower.ends_with(suffix))
}
