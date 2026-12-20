//! Create `data-for-hsk` and wire config paths.

use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::android::proc;

const DEFAULT_NOTES: &[&str] = &[
    "Notes",
    "Notes-Diaries",
    "Notes-External",
    "Notes-Health",
    "Notes-Habits",
    "Notes-Lists",
    "Notes-Places",
    "Notes-Temp",
];

const TRACKER_DBS: &[(&str, &str)] = &[
    ("finance.db", "apps/finance/recover.sql"),
    ("fitness.db", "apps/fitness/recover.sql"),
    ("habits.db", "apps/habits/recover.sql"),
    ("food.db", "apps/food/recover.sql"),
    ("snippets.db", "apps/snippets/recover.sql"),
];

pub struct SetupResult {
    pub data_root: PathBuf,
    pub databases_dir: PathBuf,
    pub notes_dir: PathBuf,
    pub created_databases: Vec<String>,
    pub git_repos_created: usize,
}

pub fn suggest_parent(root: &Path, config: &Value) -> PathBuf {
    if let Some(github) = config.get("path_github").and_then(Value::as_str) {
        if !is_placeholder(github) {
            return PathBuf::from(github);
        }
    }
    root.parent().unwrap_or(root).to_path_buf()
}

pub fn notes_folder_names(config: &Value) -> Vec<String> {
    if let Some(list) = config
        .get("data_for_hsk_notes_folders")
        .and_then(Value::as_array)
    {
        let names: Vec<String> = list
            .iter()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_string)
            .collect();
        if !names.is_empty() {
            return names;
        }
    }
    DEFAULT_NOTES
        .iter()
        .map(|name| (*name).to_string())
        .collect()
}

pub fn apply_data_for_hsk(
    root: &Path,
    data_root: &Path,
    notes: &[String],
) -> Result<SetupResult, String> {
    let data_root = data_root.to_path_buf();
    let databases_dir = data_root.join("databases");
    let notes_dir = data_root.join("Notes");
    std::fs::create_dir_all(&databases_dir).map_err(|err| err.to_string())?;
    std::fs::create_dir_all(&notes_dir).map_err(|err| err.to_string())?;
    let mut note_paths = Vec::new();
    for name in notes {
        let folder = notes_dir.join(name);
        std::fs::create_dir_all(&folder).map_err(|err| err.to_string())?;
        note_paths.push(folder);
    }
    let package = root.join("src").join("harrix_swiss_knife");
    let mut created = Vec::new();
    for (db_name, recover_rel) in TRACKER_DBS {
        let db_path = databases_dir.join(db_name);
        if db_path.is_file() {
            continue;
        }
        let recover = package.join(recover_rel);
        if !recover.is_file() {
            continue;
        }
        create_db_from_sql(&db_path, &recover)?;
        if *db_name == "fitness.db" {
            migrate_minutes(&db_path);
        }
        created.push((*db_name).to_string());
    }
    let mut git_count = 0usize;
    for db_name in TRACKER_DBS.iter().map(|(name, _)| *name) {
        let db_path = databases_dir.join(db_name);
        if db_path.is_file() && ensure_sqlite_git(&db_path) {
            git_count += 1;
            break;
        }
    }
    for folder in &note_paths {
        if ensure_folder_git(folder) {
            git_count += 1;
        }
    }
    persist_config(root, &data_root, notes)?;
    Ok(SetupResult {
        data_root,
        databases_dir,
        notes_dir,
        created_databases: created,
        git_repos_created: git_count,
    })
}

pub fn create_db_from_sql(db_path: &Path, recover: &Path) -> Result<(), String> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    let sql = std::fs::read_to_string(recover).map_err(|err| err.to_string())?;
    let conn = Connection::open(db_path).map_err(|err| err.to_string())?;
    conn.execute_batch(&sql).map_err(|err| err.to_string())?;
    Ok(())
}

pub fn ensure_missing_tracker_databases(root: &Path, config: &mut Value) -> Vec<String> {
    let recover = [
        ("sqlite_finance", "finance.db", "apps/finance/recover.sql"),
        ("sqlite_fitness", "fitness.db", "apps/fitness/recover.sql"),
        ("sqlite_habits", "habits.db", "apps/habits/recover.sql"),
        ("sqlite_food", "food.db", "apps/food/recover.sql"),
        (
            "sqlite_snippets",
            "snippets.db",
            "apps/snippets/recover.sql",
        ),
    ];
    let mut created = Vec::new();
    let package = root.join("src").join("harrix_swiss_knife");
    for (key, filename, recover_rel) in recover {
        let Some(path) = config.get(key).and_then(Value::as_str) else {
            continue;
        };
        if is_placeholder(path) {
            continue;
        }
        let db_path = PathBuf::from(path);
        if db_path.is_file() {
            continue;
        }
        let recover_sql = package.join(recover_rel);
        if !recover_sql.is_file() {
            continue;
        }
        if create_db_from_sql(&db_path, &recover_sql).is_ok() {
            if filename == "fitness.db" {
                migrate_minutes(&db_path);
            }
            created.push(filename.to_string());
        }
    }
    created
}

pub fn relocate_sqlite_paths(config: &mut Value, local: Option<&Value>) {
    let fallback = existing_db_dir(config);
    let keys = [
        ("sqlite_finance", "finance.db"),
        ("sqlite_fitness", "fitness.db"),
        ("sqlite_habits", "habits.db"),
        ("sqlite_food", "food.db"),
        ("sqlite_snippets", "snippets.db"),
    ];
    for (key, filename) in keys {
        let local_ok = local
            .and_then(|value| value.get(key))
            .and_then(Value::as_str)
            .is_some_and(|path| !is_placeholder(path));
        let is_new = local.is_some() && !local_ok;
        let current = config.get(key).and_then(Value::as_str).unwrap_or("");
        let path = if is_placeholder(current) {
            None
        } else {
            Some(PathBuf::from(current))
        };
        if path.as_ref().is_some_and(|item| item.is_file()) && !is_new {
            continue;
        }
        if let Some(dir) = fallback.as_ref() {
            if is_new || path.as_ref().is_none_or(|item| !item.is_file()) {
                if let Some(obj) = config.as_object_mut() {
                    obj.insert(
                        key.into(),
                        Value::String((dir.join(filename)).to_string_lossy().replace('\\', "/")),
                    );
                }
            }
        }
    }
}

fn persist_config(root: &Path, data_root: &Path, notes: &[String]) -> Result<(), String> {
    let path = root.join("config").join("config.json");
    let mut data = harrix_rslib::dev::config_load(&path, false, false).unwrap_or(json!({}));
    let updates = build_updates(data_root, notes);
    if let Some(obj) = data.as_object_mut() {
        if let Some(map) = updates.as_object() {
            for (key, value) in map {
                obj.insert(key.clone(), value.clone());
            }
        }
    }
    std::fs::create_dir_all(path.parent().unwrap_or(root)).map_err(|err| err.to_string())?;
    std::fs::write(&path, harrix_rslib::dev::dumps_pretty_json(&data))
        .map_err(|err| err.to_string())?;
    Ok(())
}

fn build_updates(data_root: &Path, notes: &[String]) -> Value {
    let databases_dir = data_root.join("databases");
    let notes_dir = data_root.join("Notes");
    let folder = |name: &str| notes_dir.join(name).to_string_lossy().replace('\\', "/");
    let posix = |path: &Path| path.to_string_lossy().replace('\\', "/");
    let mut updates = json!({
        "data_for_hsk_root": posix(data_root),
        "data_for_hsk_notes_folders": notes,
        "data_for_hsk_setup_done": true,
        "sqlite_finance": posix(&databases_dir.join("finance.db")),
        "sqlite_fitness": posix(&databases_dir.join("fitness.db")),
        "sqlite_habits": posix(&databases_dir.join("habits.db")),
        "sqlite_food": posix(&databases_dir.join("food.db")),
        "sqlite_snippets": posix(&databases_dir.join("snippets.db")),
        "paths_notes_beautify_md_only": [],
    });
    let obj = updates.as_object_mut().unwrap();
    let pairs = [
        (
            "Notes",
            vec!["path_notes", "path_last_note_folder", "path_articles"],
        ),
        (
            "Notes-Diaries",
            vec!["path_diary", "path_dream", "path_memories"],
        ),
        ("Notes-External", vec!["path_cases"]),
        ("Notes-Lists", vec!["path_quotes"]),
        ("Notes-Habits", vec!["path_habit_comments"]),
    ];
    for (folder_name, keys) in pairs {
        if notes.iter().any(|name| name == folder_name) {
            let value = folder(folder_name);
            for key in keys {
                obj.insert(key.into(), Value::String(value.clone()));
            }
        }
    }
    let all_notes: Vec<Value> = notes
        .iter()
        .map(|name| Value::String(folder(name)))
        .collect();
    obj.insert("paths_notes".into(), Value::Array(all_notes.clone()));
    let mut git_paths = all_notes;
    git_paths.push(Value::String(posix(&databases_dir)));
    obj.insert("paths_git".into(), Value::Array(git_paths));
    let summaries: Vec<Value> = ["Notes", "Notes-Diaries"]
        .into_iter()
        .filter(|name| notes.iter().any(|item| item == name))
        .map(|name| Value::String(folder(name)))
        .collect();
    obj.insert("paths_notes_for_summaries".into(), Value::Array(summaries));
    updates
}

fn existing_db_dir(config: &Value) -> Option<PathBuf> {
    if let Some(root) = config.get("data_for_hsk_root").and_then(Value::as_str) {
        if !is_placeholder(root) {
            let db = PathBuf::from(root).join("databases");
            if db.is_dir() {
                return Some(db);
            }
        }
    }
    for key in [
        "sqlite_finance",
        "sqlite_fitness",
        "sqlite_habits",
        "sqlite_food",
        "sqlite_snippets",
    ] {
        if let Some(value) = config.get(key).and_then(Value::as_str) {
            if is_placeholder(value) {
                continue;
            }
            let path = PathBuf::from(value);
            if path.is_file() {
                return path.parent().map(Path::to_path_buf);
            }
        }
    }
    None
}

fn ensure_folder_git(folder: &Path) -> bool {
    if folder.join(".git").exists() || which_git().is_none() {
        return false;
    }
    let gitkeep = folder.join(".gitkeep");
    if !gitkeep.is_file() {
        let _ = std::fs::write(&gitkeep, "");
    }
    if !proc::run("git", &["init"], Some(folder), None, None).ok {
        return false;
    }
    ensure_git_identity(folder);
    if !proc::run("git", &["add", "--", ".gitkeep"], Some(folder), None, None).ok {
        return false;
    }
    let day = today();
    let message = format!("➕ Add .gitkeep ({day})");
    proc::run("git", &["commit", "-m", &message], Some(folder), None, None).ok
}

fn ensure_sqlite_git(db_path: &Path) -> bool {
    let Some(folder) = db_path.parent() else {
        return false;
    };
    if folder.join(".git").exists() || which_git().is_none() {
        return false;
    }
    if !proc::run("git", &["init"], Some(folder), None, None).ok {
        return false;
    }
    ensure_git_identity(folder);
    let name = db_path.file_name().and_then(|n| n.to_str()).unwrap_or("db");
    if !proc::run("git", &["add", "--", name], Some(folder), None, None).ok {
        return false;
    }
    let message = format!("➕ Add {name} ({})", today());
    proc::run("git", &["commit", "-m", &message], Some(folder), None, None).ok
}

fn ensure_git_identity(folder: &Path) {
    let name = proc::run("git", &["config", "user.name"], Some(folder), None, None);
    if name.stdout.trim().is_empty() {
        let _ = proc::run(
            "git",
            &["config", "user.name", "Harrix Swiss Knife"],
            Some(folder),
            None,
            None,
        );
    }
    let email = proc::run("git", &["config", "user.email"], Some(folder), None, None);
    if email.stdout.trim().is_empty() {
        let _ = proc::run(
            "git",
            &["config", "user.email", "harrix-swiss-knife@local"],
            Some(folder),
            None,
            None,
        );
    }
}

fn which_git() -> Option<PathBuf> {
    super::shortcut::which("git")
}

pub fn today() -> String {
    // Local date is not critical; ISO UTC date is acceptable for init commits.
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = secs / 86400;
    // 1970-01-01 + days via a simple civil conversion.
    civil_from_days(days as i64)
}

fn civil_from_days(z: i64) -> String {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

fn is_placeholder(value: &str) -> bool {
    value.trim().is_empty() || value.to_ascii_uppercase().contains("<YOUR_")
}

pub fn migrate_minutes(db_path: &Path) {
    let Ok(conn) = Connection::open(db_path) else {
        return;
    };
    let mut stmt = match conn.prepare("SELECT _id, unit, calories_per_unit FROM exercises") {
        Ok(stmt) => stmt,
        Err(_) => return,
    };
    let rows: Vec<(i64, String, f64)> = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1).unwrap_or_default(),
                row.get::<_, f64>(2).unwrap_or(0.0),
            ))
        })
        .ok()
        .map(|iter| iter.flatten().collect())
        .unwrap_or_default();
    let mut ids = Vec::new();
    for (id, unit, calories) in rows {
        if !is_minute_unit(&unit) {
            continue;
        }
        let _ = conn.execute(
            "UPDATE exercises SET unit = ?, calories_per_unit = ? WHERE _id = ?",
            rusqlite::params!["sec.", calories / 60.0, id],
        );
        ids.push(id);
    }
    if ids.is_empty() {
        return;
    }
    for id in ids {
        if let Ok(mut stmt) = conn.prepare("SELECT _id, value FROM process WHERE _id_exercises = ?")
        {
            let rows: Vec<(i64, String)> = stmt
                .query_map([id], |row| {
                    Ok((row.get(0)?, row.get::<_, String>(1).unwrap_or_default()))
                })
                .ok()
                .map(|iter| iter.flatten().collect())
                .unwrap_or_default();
            for (process_id, value) in rows {
                if let Some(scaled) = scale_minutes(&value) {
                    let _ = conn.execute(
                        "UPDATE process SET value = ? WHERE _id = ?",
                        rusqlite::params![scaled, process_id],
                    );
                }
            }
        }
    }
}

fn is_minute_unit(unit: &str) -> bool {
    matches!(
        unit.trim().to_ascii_lowercase().trim_end_matches('.'),
        "min" | "minute" | "minutes" | "mins"
    )
}

fn scale_minutes(raw: &str) -> Option<String> {
    let amount: f64 = raw.trim().replace(',', ".").parse().ok()?;
    let scaled = amount * 60.0;
    if (scaled - scaled.round()).abs() < f64::EPSILON {
        Some((scaled as i64).to_string())
    } else {
        Some(scaled.to_string())
    }
}
