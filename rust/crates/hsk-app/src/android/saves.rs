//! Export or import Beat Saber local saves.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::adb::{adb_pull, adb_push};
use super::backup::beat_saber_backup_root;
use super::proc;

const SAVE_FILE_NAMES: &[&str] = &[
    "PlayerData.dat",
    "LocalLeaderboards.dat",
    "LocalDailyLeaderboards.dat",
    "AvatarData.dat",
    "settings.cfg",
];
const REQUIRED: &str = "PlayerData.dat";
const RANK_NAMES: &[&str] = &["E", "D", "C", "B", "A", "S", "SS", "SSS"];
const DIFFICULTY_NAMES: &[&str] = &["Easy", "Normal", "Hard", "Expert", "Expert+"];

pub struct TransferResult {
    pub ok: bool,
    pub message: String,
    pub lines: Vec<String>,
}

pub fn pc_saves_dir() -> PathBuf {
    PathBuf::from(std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into()))
        .join("AppData")
        .join("LocalLow")
        .join("Hyperbolic Magnetism")
        .join("Beat Saber")
}

pub fn default_export_zip_path(root: &Path) -> PathBuf {
    beat_saber_backup_root(root).join(format!("beat-saber-{}.zip", local_stamp()))
}

pub fn quest_remote_files_dir() -> &'static str {
    "/sdcard/Android/data/com.beatgames.beatsaber/files"
}

pub fn export_pc_saves(zip_path: &Path) -> TransferResult {
    let folder = pc_saves_dir();
    if !folder.is_dir() {
        return fail(
            "export",
            "pc",
            format!("PC saves folder not found: `{}`", folder.display()),
        );
    }
    let collected = collect_local_files(&folder);
    if !collected.contains_key(REQUIRED) {
        return fail(
            "export",
            "pc",
            format!("`{REQUIRED}` not found in `{}`", folder.display()),
        );
    }
    write_zip(zip_path, &collected, "pc", "export", Vec::new())
}

pub fn export_quest_saves(adb: &Path, serial: &str, zip_path: &Path) -> TransferResult {
    let remote_dir = quest_remote_files_dir();
    let tmp = std::env::temp_dir().join(format!("hsk-beat-saber-{}", stamp()));
    let _ = std::fs::create_dir_all(&tmp);
    let mut collected = HashMap::new();
    let mut lines = Vec::new();
    for name in SAVE_FILE_NAMES {
        let remote = format!("{remote_dir}/{name}");
        let local = tmp.join(name);
        let out = adb_pull(adb, serial, &remote, &local);
        if out.ok && local.is_file() && local.metadata().map(|meta| meta.len() > 0).unwrap_or(false)
        {
            collected.insert((*name).to_string(), local);
            lines.push(format!("Pulled `{name}`"));
        } else {
            let detail = out.text();
            if detail.is_empty() {
                lines.push(format!("Skip `{name}` (not on device or inaccessible)"));
            } else {
                lines.push(format!("Skip `{name}`: {detail}"));
            }
        }
    }
    if !collected.contains_key(REQUIRED) {
        let _ = std::fs::remove_dir_all(&tmp);
        return TransferResult {
            ok: false,
            message: format!(
                "Could not pull `PlayerData.dat`. Confirm Beat Saber is installed, USB file access is allowed, and Android/data is readable over adb (path `{remote_dir}`)."
            ),
            lines,
        };
    }
    let result = write_zip(zip_path, &collected, "quest", "export", lines);
    let _ = std::fs::remove_dir_all(&tmp);
    result
}

pub fn import_pc_saves(zip_path: &Path) -> TransferResult {
    let (extracted, err) = extract_zip_saves(zip_path);
    let Some(extracted) = extracted else {
        return fail("import", "pc", err.unwrap_or_else(|| "Invalid ZIP.".into()));
    };
    if !extracted.contains_key(REQUIRED) {
        cleanup(&extracted);
        return fail("import", "pc", format!("ZIP is missing `{REQUIRED}`."));
    }
    let folder = pc_saves_dir();
    let _ = std::fs::create_dir_all(&folder);
    let mut written = Vec::new();
    let mut lines = Vec::new();
    for (name, src) in in_save_order(&extracted) {
        let dest = folder.join(name);
        if let Err(err) = std::fs::copy(src, &dest) {
            cleanup(&extracted);
            return TransferResult {
                ok: false,
                message: format!(
                    "Could not write `{}`: {err}. Quit Beat Saber and import again.",
                    dest.display()
                ),
                lines,
            };
        }
        written.push(name.to_string());
        lines.push(format!("Wrote `{}`", dest.display()));
    }
    cleanup(&extracted);
    TransferResult {
        ok: true,
        message: format!(
            "Imported {} file(s) into `{}`.",
            written.len(),
            folder.display()
        ),
        lines,
    }
}

pub fn import_quest_saves(adb: &Path, serial: &str, zip_path: &Path) -> TransferResult {
    let (extracted, err) = extract_zip_saves(zip_path);
    let Some(extracted) = extracted else {
        return fail(
            "import",
            "quest",
            err.unwrap_or_else(|| "Invalid ZIP.".into()),
        );
    };
    if !extracted.contains_key(REQUIRED) {
        cleanup(&extracted);
        return fail("import", "quest", format!("ZIP is missing `{REQUIRED}`."));
    }
    let remote_dir = quest_remote_files_dir();
    let mut written = Vec::new();
    let mut lines = Vec::new();
    for (name, src) in in_save_order(&extracted) {
        let remote = format!("{remote_dir}/{name}");
        let out = adb_push(adb, serial, src, &remote);
        if !out.ok {
            let detail = out.text();
            lines.push(format!(
                "❌ Failed to push `{name}`: {}",
                if detail.is_empty() {
                    out.code.to_string()
                } else {
                    detail
                }
            ));
            cleanup(&extracted);
            return TransferResult {
                ok: false,
                message: format!("adb push failed for `{name}`."),
                lines,
            };
        }
        written.push(name.to_string());
        lines.push(format!("Pushed `{name}` → `{remote}`"));
    }
    cleanup(&extracted);
    TransferResult {
        ok: true,
        message: format!(
            "Imported {} file(s) to Quest (`{remote_dir}`).",
            written.len()
        ),
        lines,
    }
}

/// Files in the order of `SAVE_FILE_NAMES`, so the report reads the same every time.
fn in_save_order(files: &HashMap<String, PathBuf>) -> impl Iterator<Item = (&'static str, &Path)> {
    SAVE_FILE_NAMES
        .iter()
        .filter_map(|name| Some((*name, files.get(*name)?.as_path())))
}

fn write_zip(
    zip_path: &Path,
    files: &HashMap<String, PathBuf>,
    source: &str,
    mode: &str,
    mut lines: Vec<String>,
) -> TransferResult {
    if let Some(parent) = zip_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let stage = std::env::temp_dir().join(format!("hsk-beat-saber-zip-{}", stamp()));
    let saves = stage.join("saves");
    if std::fs::create_dir_all(&saves).is_err() {
        return fail(mode, source, "Could not stage ZIP.".into());
    }
    let mut names: Vec<String> = files.keys().cloned().collect();
    names.sort();
    for name in &names {
        if let Some(path) = files.get(name) {
            if let Err(err) = std::fs::copy(path, saves.join(name)) {
                let _ = std::fs::remove_dir_all(&stage);
                return fail(mode, source, format!("Could not read `{name}`: {err}"));
            }
        }
    }
    let manifest = serde_json::json!({
        "app": "beat-saber",
        "source": source,
        "files": names,
    });
    let _ = std::fs::write(
        stage.join("manifest.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&manifest).unwrap_or_default()
        ),
    );
    let progress = files
        .get(REQUIRED)
        .map(|path| format_progress_report(path))
        .unwrap_or_default();
    if !progress.is_empty() && mode == "export" {
        let _ = std::fs::write(stage.join("progress-report.txt"), format!("{progress}\n"));
    }
    let mut members = vec!["saves", "manifest.json"];
    if stage.join("progress-report.txt").is_file() {
        members.push("progress-report.txt");
    }
    let zip_arg = zip_path.display().to_string();
    let mut args = vec!["-a", "-cf", zip_arg.as_str()];
    args.extend(members.iter().copied());
    let out = proc::run(
        "tar",
        &args,
        Some(&stage),
        None,
        Some(std::time::Duration::from_secs(120)),
    );
    let _ = std::fs::remove_dir_all(&stage);
    if !out.ok || !zip_path.is_file() {
        return fail(mode, source, format!("Could not write ZIP: {}", out.text()));
    }
    for name in &names {
        lines.push(format!("Packed `{name}`"));
    }
    if !progress.is_empty() {
        lines.push(String::new());
        lines.push(progress);
    }
    TransferResult {
        ok: true,
        message: format!(
            "Exported {} file(s) to `{}`.",
            names.len(),
            crate::icons_catalog::plain_path(&zip_path).display()
        ),
        lines,
    }
}

fn collect_local_files(folder: &Path) -> HashMap<String, PathBuf> {
    let mut collected = HashMap::new();
    for name in SAVE_FILE_NAMES {
        let path = folder.join(name);
        if path.is_file() && path.metadata().map(|meta| meta.len() > 0).unwrap_or(false) {
            collected.insert((*name).to_string(), path);
        }
    }
    collected
}

fn extract_zip_saves(zip_path: &Path) -> (Option<HashMap<String, PathBuf>>, Option<String>) {
    if !zip_path.is_file() {
        return (
            None,
            Some(format!("ZIP not found: `{}`", zip_path.display())),
        );
    }
    let tmp = std::env::temp_dir().join(format!("hsk-beat-saber-{}", stamp()));
    let _ = std::fs::create_dir_all(&tmp);
    let out = proc::run(
        "tar",
        &[
            "-xf",
            &zip_path.display().to_string(),
            "-C",
            &tmp.display().to_string(),
        ],
        None,
        None,
        Some(std::time::Duration::from_secs(120)),
    );
    if !out.ok {
        let _ = std::fs::remove_dir_all(&tmp);
        return (None, Some(format!("Could not read ZIP: {}", out.text())));
    }
    let mut extracted = HashMap::new();
    for name in SAVE_FILE_NAMES {
        if let Some(found) = find_named(&tmp, name) {
            if found.metadata().map(|meta| meta.len() > 0).unwrap_or(false) {
                extracted.insert((*name).to_string(), found);
            }
        }
    }
    if extracted.is_empty() {
        let _ = std::fs::remove_dir_all(&tmp);
        return (None, Some("ZIP contains no Beat Saber save files.".into()));
    }
    (Some(extracted), None)
}

fn find_named(dir: &Path, name: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_named(&path, name) {
                return Some(found);
            }
        } else if path.file_name().and_then(|item| item.to_str()) == Some(name) {
            return Some(path);
        }
    }
    None
}

fn cleanup(files: &HashMap<String, PathBuf>) {
    // Only our own temp folders: PC saves are read in place and must stay.
    for path in files.values() {
        let temp_root = path.ancestors().skip(1).find(|folder| {
            folder
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("hsk-beat-saber-"))
        });
        if let Some(temp_root) = temp_root {
            let _ = std::fs::remove_dir_all(temp_root);
        }
    }
}

fn format_progress_report(player_data_path: &Path) -> String {
    let (clears, error) = load_level_clears(player_data_path);
    if !error.is_empty() {
        return format!("Progress report unavailable: {error}");
    }
    if clears.is_empty() {
        return "Progress report: no played levels with a saved score in `PlayerData.dat`.".into();
    }
    let fc_count = clears.iter().filter(|clear| clear.full_combo).count();
    let mut lines = vec![
        "Beat Saber local progress".into(),
        format!(
            "Played difficulties: {} | Full combo (no misses): {fc_count}",
            clears.len()
        ),
        String::new(),
        format!(
            "{:<4} {:<3} {:<9} {:<12} {:>10}  Song",
            "Rank", "FC", "Diff", "Mode", "Score"
        ),
        "-".repeat(72),
    ];
    for clear in &clears {
        let fc = if clear.full_combo { "yes" } else { "—" };
        lines.push(format!(
            "{:<4} {:<3} {:<9} {:<12} {:>10}  {}",
            clear.rank_name,
            fc,
            difficulty_name(clear.difficulty),
            clear.characteristic,
            clear.high_score,
            clear.display_name
        ));
    }
    let mut by_rank: HashMap<String, usize> = HashMap::new();
    for clear in &clears {
        *by_rank.entry(clear.rank_name.clone()).or_default() += 1;
    }
    let summary = RANK_NAMES
        .iter()
        .rev()
        .filter_map(|name| by_rank.get(*name).map(|count| format!("{name} x{count}")))
        .collect::<Vec<_>>()
        .join(", ");
    lines.push(String::new());
    lines.push(format!("By rank: {summary}"));
    lines.join("\n")
}

/// One played chart from `PlayerData.dat`.
pub(crate) struct LevelClear {
    pub level_id: String,
    pub display_name: String,
    pub difficulty: i32,
    pub characteristic: String,
    pub max_rank: i32,
    pub rank_name: String,
    pub full_combo: bool,
    pub high_score: i32,
    pub play_count: i32,
}

pub(crate) fn load_level_clears(path: &Path) -> (Vec<LevelClear>, String) {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return (Vec::new(), "Could not read PlayerData.dat".into());
    };
    let Ok(data) = serde_json::from_str::<Value>(&raw) else {
        return (Vec::new(), "PlayerData.dat is not JSON".into());
    };
    let Some(players) = data.get("localPlayers").and_then(Value::as_array) else {
        return (Vec::new(), "`localPlayers` missing or empty".into());
    };
    let Some(player) = players.first() else {
        return (Vec::new(), "`localPlayers` missing or empty".into());
    };
    let Some(stats) = player.get("levelsStatsData").and_then(Value::as_array) else {
        return (Vec::new(), "`levelsStatsData` missing".into());
    };
    let mut clears = Vec::new();
    for entry in stats {
        if let Some(clear) = parse_stat(entry) {
            clears.push(clear);
        }
    }
    sort_clears(&mut clears);
    (clears, String::new())
}

/// Best rank first, and full combos first within a rank.
fn sort_clears(clears: &mut [LevelClear]) {
    clears.sort_by(|left, right| {
        right
            .rank_name_order()
            .cmp(&left.rank_name_order())
            .then(right.full_combo.cmp(&left.full_combo))
            .then(
                left.display_name
                    .to_lowercase()
                    .cmp(&right.display_name.to_lowercase()),
            )
            .then(right.difficulty.cmp(&left.difficulty))
            .then(
                left.characteristic
                    .to_lowercase()
                    .cmp(&right.characteristic.to_lowercase()),
            )
    });
}

impl LevelClear {
    fn rank_name_order(&self) -> i32 {
        RANK_NAMES
            .iter()
            .position(|name| *name == self.rank_name)
            .map(|index| index as i32)
            .unwrap_or(-1)
    }
}

fn parse_stat(entry: &Value) -> Option<LevelClear> {
    let play_count = entry.get("playCount").and_then(Value::as_i64).unwrap_or(0);
    let high_score = entry.get("highScore").and_then(Value::as_i64).unwrap_or(0) as i32;
    let full_combo = entry
        .get("fullCombo")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let valid_score = entry
        .get("validScore")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if play_count <= 0 && !valid_score && high_score <= 0 && !full_combo {
        return None;
    }
    if !valid_score && high_score <= 0 && !full_combo {
        return None;
    }
    let level_id = entry
        .get("levelId")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if level_id.is_empty() {
        return None;
    }
    let difficulty = entry.get("difficulty").and_then(Value::as_i64).unwrap_or(0) as i32;
    let characteristic = entry
        .get("beatmapCharacteristicName")
        .and_then(Value::as_str)
        .unwrap_or("Standard")
        .trim();
    let characteristic = if characteristic.is_empty() {
        "Standard".into()
    } else {
        characteristic.to_string()
    };
    let max_rank = entry.get("maxRank").and_then(Value::as_i64).unwrap_or(0) as i32;
    let rank_name = RANK_NAMES
        .get(usize::try_from(max_rank).unwrap_or(usize::MAX))
        .map(|name| (*name).to_string())
        .unwrap_or_else(|| format!("?{max_rank}"));
    Some(LevelClear {
        display_name: display_level_name(&level_id),
        level_id,
        difficulty,
        characteristic,
        max_rank,
        rank_name,
        full_combo,
        high_score,
        play_count: play_count as i32,
    })
}

fn difficulty_name(difficulty: i32) -> String {
    DIFFICULTY_NAMES
        .get(difficulty as usize)
        .map(|name| (*name).to_string())
        .unwrap_or_else(|| format!("Diff{difficulty}"))
}

fn display_level_name(level_id: &str) -> String {
    if let Some(digest) = level_id.strip_prefix("custom_level_") {
        if digest.len() > 8 {
            return format!("Custom ({}…)", &digest[..8]);
        }
        return format!("Custom ({digest})");
    }
    camel_split(level_id).replace('_', " ").trim().to_string()
}

fn camel_split(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    for (index, ch) in chars.iter().enumerate() {
        if index > 0 {
            let prev = chars[index - 1];
            let next = chars.get(index + 1).copied();
            let split = (prev.is_ascii_lowercase() || prev.is_ascii_digit())
                && ch.is_ascii_uppercase()
                || prev.is_ascii_uppercase()
                    && ch.is_ascii_uppercase()
                    && next.is_some_and(|item| item.is_ascii_lowercase());
            if split {
                out.push(' ');
            }
        }
        out.push(*ch);
    }
    out
}

fn fail(mode: &str, source: &str, message: String) -> TransferResult {
    let _ = (mode, source);
    TransferResult {
        ok: false,
        message,
        lines: Vec::new(),
    }
}

pub(crate) fn local_stamp() -> String {
    #[cfg(windows)]
    {
        let local = win_local_time();
        format!(
            "{:04}{:02}{:02}-{:02}{:02}{:02}",
            local.0, local.1, local.2, local.3, local.4, local.5
        )
    }
    #[cfg(not(windows))]
    {
        stamp().to_string()
    }
}

#[cfg(windows)]
fn win_local_time() -> (u16, u16, u16, u16, u16, u16) {
    #[repr(C)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    extern "system" {
        fn GetLocalTime(lp_system_time: *mut SystemTime);
    }
    let mut value = SystemTime {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe { GetLocalTime(&mut value) };
    (
        value.year,
        value.month,
        value.day,
        value.hour,
        value.minute,
        value.second,
    )
}

fn stamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}
