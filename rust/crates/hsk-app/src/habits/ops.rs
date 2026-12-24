//! Sport-habit sync, TickTick stats, and Habits backup.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde_json::{json, Value};

use super::db::{resolve_habits_db_path, HabitsDb};
use crate::soft_calendar::CivilDate;

const STEPS: &str = "steps";

pub fn resolve_backup_dir(project_root: &Path) -> PathBuf {
    let config_path = project_root.join("config").join("config.json");
    let temp_path = project_root.join("config").join("config-temp.json");
    if let Some(path) = path_backups_from_file(&temp_path) {
        return path;
    }
    if let Ok(config) = harrix_rslib::dev::config_load(&config_path, false, false) {
        if let Some(path) = path_backups_from_mapping(&config) {
            return path;
        }
    }
    default_local_backups_dir()
}

fn path_backups_from_file(path: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(path).ok()?;
    let data: Value = serde_json::from_str(&text).ok()?;
    path_backups_from_mapping(&data)
}

fn path_backups_from_mapping(data: &Value) -> Option<PathBuf> {
    let raw = data
        .get("path_backups")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if !raw.is_empty() {
        return Some(PathBuf::from(raw));
    }
    data.get("musicbee")
        .and_then(|block| block.get("backup_dir"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn default_local_backups_dir() -> PathBuf {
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
            .join("Backups")
    } else {
        let xdg = std::env::var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| dirs_home().join(".local").join("share"));
        xdg.join("harrix-swiss-knife").join("Backups")
    }
}

fn dirs_home() -> PathBuf {
    std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

/// Copy sport days from the Fitness database and return how many days changed.
///
/// Can wait for a locked file, so call it off the UI thread.
pub fn sync_sport_habit(db: &HabitsDb, project_root: &Path) -> usize {
    let Some(config) = load_config(project_root) else {
        return 0;
    };
    let sport_name = config
        .get("habits_sport_habit_name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if sport_name.is_empty() {
        return 0;
    }
    let Ok(habits) = db.habits(true) else {
        return 0;
    };
    let Some(habit) = habits
        .iter()
        .find(|item| item.name.trim().eq_ignore_ascii_case(&sport_name))
    else {
        return 0;
    };
    let fitness = config
        .get("sqlite_fitness")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .filter(|path| path.is_file());
    let Some(fitness) = fitness else {
        return 0;
    };
    let lookback = config
        .get("habits_sport_lookback_days")
        .and_then(Value::as_i64)
        .unwrap_or(31)
        .clamp(1, 366) as i32;
    let today = CivilDate::today();
    let start = today.add_days(1 - lookback);
    let date_from = start.format();
    let date_to = today.format();
    let Some(sport_dates) = fitness_sport_dates(&fitness, &date_from, &date_to) else {
        return 0;
    };
    let existing = db
        .values_between(habit.id, &date_from, &date_to)
        .unwrap_or_default();
    let mut changes: Vec<(String, i64)> = Vec::new();
    let mut cursor = start;
    while cursor.format() <= date_to {
        let day = cursor.format();
        let wanted = i64::from(sport_dates.contains(&day));
        if existing.get(&day).copied() != Some(wanted) {
            changes.push((day, wanted));
        }
        cursor = cursor.add_days(1);
    }
    // One transaction: a locked file costs a single wait, not one for every day.
    match db.set_checkins(habit.id, &changes) {
        Ok(()) => changes.len(),
        Err(err) => {
            eprintln!("Sport habit sync skipped: {err:#}");
            0
        }
    }
}

fn load_config(project_root: &Path) -> Option<Value> {
    if let Some(config) = crate::config::load_app_config(project_root) {
        return Some(config);
    }
    let path = project_root.join("config").join("config.json");
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn fitness_sport_dates(path: &Path, date_from: &str, date_to: &str) -> Option<HashSet<String>> {
    let conn = Connection::open(path).ok()?;
    let _ = conn.execute_batch("PRAGMA query_only = ON");
    let mut stmt = conn
        .prepare(
            "SELECT DISTINCT p.date
             FROM process p
             JOIN exercises e ON p._id_exercises = e._id
             WHERE p.date BETWEEN ?1 AND ?2
               AND p.date IS NOT NULL
               AND LOWER(e.name) != ?3",
        )
        .ok()?;
    let rows = stmt
        .query_map(rusqlite::params![date_from, date_to, STEPS], |row| {
            row.get::<_, String>(0)
        })
        .ok()?;
    Some(rows.filter_map(Result::ok).collect())
}

/// One completed TickTick task.
#[derive(Clone, Debug)]
pub struct TickTickTask {
    pub title: String,
    pub date: String,
    pub project: String,
}

#[derive(Clone, Debug, Default)]
pub struct TickTickStats {
    #[allow(dead_code)]
    pub total: usize,
    #[allow(dead_code)]
    pub today: usize,
    #[allow(dead_code)]
    pub last_30: usize,
    pub by_project: Vec<(String, usize)>,
    pub by_day: BTreeMap<String, usize>,
    pub tasks: Vec<TickTickTask>,
    pub error: String,
}

pub fn load_ticktick_stats() -> TickTickStats {
    load_ticktick_stats_at(&ticktick_db_path())
}

pub fn load_ticktick_stats_at(path: &Path) -> TickTickStats {
    if !path.is_file() {
        return TickTickStats {
            error: format!("TickTick database not found: {}", path.display()),
            ..TickTickStats::default()
        };
    }
    match query_ticktick(path) {
        Ok(stats) => stats,
        Err(err) => TickTickStats {
            error: err,
            ..TickTickStats::default()
        },
    }
}

pub fn ticktick_db_path() -> PathBuf {
    std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("Tick_Tick")
        .join("TickTick.db")
}

fn query_ticktick(path: &Path) -> Result<TickTickStats, String> {
    let conn = Connection::open(path).map_err(|err| err.to_string())?;
    let _ = conn.execute_batch("PRAGMA query_only = ON");
    let mut stmt = conn
        .prepare(
            "SELECT t.completedTime, COALESCE(p.name, ''), COALESCE(t.title, ''), COALESCE(t.deleted, 0)
             FROM TaskModel AS t
             LEFT JOIN ProjectModel AS p ON t.projectId = p.id
             WHERE t.completedTime IS NOT NULL
               AND TRIM(t.completedTime) != ''
               AND COALESCE(t.deleted, 0) = 0",
        )
        .map_err(|err| err.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .map_err(|err| err.to_string())?;
    let today = CivilDate::today().format();
    let month_ago = CivilDate::today().add_days(-29).format();
    let mut total = 0;
    let mut today_count = 0;
    let mut last_30 = 0;
    let mut by_project: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_day: BTreeMap<String, usize> = BTreeMap::new();
    let mut tasks = Vec::new();
    for row in rows {
        let (stamp, project, title) = row.map_err(|err| err.to_string())?;
        let day = stamp.get(..10).unwrap_or("").to_string();
        if day.len() != 10 {
            continue;
        }
        total += 1;
        *by_day.entry(day.clone()).or_default() += 1;
        if day == today {
            today_count += 1;
        }
        if day.as_str() >= month_ago.as_str() {
            last_30 += 1;
        }
        let key = if project.trim().is_empty() {
            "—".into()
        } else {
            project
        };
        *by_project.entry(key.clone()).or_default() += 1;
        tasks.push(TickTickTask {
            title: if title.trim().is_empty() {
                "(untitled)".into()
            } else {
                title
            },
            date: day,
            project: key,
        });
    }
    let mut projects: Vec<(String, usize)> = by_project.into_iter().collect();
    projects.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
    Ok(TickTickStats {
        total,
        today: today_count,
        last_30,
        by_project: projects,
        by_day,
        tasks,
        error: String::new(),
    })
}

pub fn write_habits_backup(project_root: &Path) -> Result<PathBuf, String> {
    let db_path = resolve_habits_db_path(project_root);
    let db = HabitsDb::open(&db_path).map_err(|err| err.to_string())?;
    let dest_parent = resolve_backup_dir(project_root).join("Habits");
    std::fs::create_dir_all(&dest_parent).map_err(|err| err.to_string())?;
    let stamp = crate::vscode_actions::editors::folder_stamp();
    let created = crate::vscode_actions::editors::iso_now();
    let folder = dest_parent.join(format!("habits-backup-{stamp}"));
    std::fs::create_dir_all(&folder).map_err(|err| err.to_string())?;
    let habits = db.habits(true).map_err(|err| err.to_string())?;
    let mut payload = Vec::new();
    for habit in &habits {
        let values = db.calendar_values(habit.id).unwrap_or_default();
        let mut dates: Vec<String> = values.keys().cloned().collect();
        dates.sort();
        payload.push(json!({
            "id": habit.id,
            "name": habit.name,
            "emoji": habit.emoji,
            "icon_lucide": habit.icon_lucide,
            "is_bool": habit.is_bool,
            "archived": habit.is_archived,
            "values": values,
            "dates": dates,
            "date_count": dates.len(),
        }));
    }
    let json_body = json!({
        "database": db_path.to_string_lossy(),
        "habit_count": payload.len(),
        "habits": payload,
    });
    std::fs::write(
        folder.join("hsk-habits.json"),
        serde_json::to_string_pretty(&json_body).unwrap_or_default() + "\n",
    )
    .map_err(|err| err.to_string())?;
    std::fs::copy(&db_path, folder.join("hsk-habits.db")).map_err(|err| err.to_string())?;
    let ticktick = ticktick_db_path();
    if ticktick.is_file() {
        let _ = std::fs::copy(&ticktick, folder.join("TickTick.db"));
    }
    std::fs::write(
        folder.join("manifest.json"),
        serde_json::to_string_pretty(&json!({
            "created": created,
            "hsk_database": db_path.to_string_lossy(),
        }))
        .unwrap_or_default()
            + "\n",
    )
    .map_err(|err| err.to_string())?;
    Ok(folder)
}

/// Copy the TickTick SQLite file into `path_backups/TickTick`.
pub fn write_ticktick_backup(project_root: &Path) -> Result<PathBuf, String> {
    let source = ticktick_db_path();
    if !source.is_file() {
        return Err(format!("TickTick database not found: {}", source.display()));
    }
    let dest_parent = resolve_backup_dir(project_root).join("TickTick");
    std::fs::create_dir_all(&dest_parent).map_err(|err| err.to_string())?;
    let stamp = crate::vscode_actions::editors::folder_stamp();
    let created = crate::vscode_actions::editors::iso_now();
    let folder = dest_parent.join(format!("ticktick-backup-{stamp}"));
    std::fs::create_dir_all(&folder).map_err(|err| err.to_string())?;
    std::fs::copy(&source, folder.join("TickTick.db")).map_err(|err| err.to_string())?;
    std::fs::write(
        folder.join("manifest.json"),
        serde_json::to_string_pretty(&json!({
            "created": created,
            "ticktick_database": source.to_string_lossy(),
        }))
        .unwrap_or_default()
            + "\n",
    )
    .map_err(|err| err.to_string())?;
    Ok(folder)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::habits::db::HabitsDb;

    #[test]
    fn sport_sync_writes_lookback_days() {
        let root = std::env::temp_dir().join(format!("hsk-sport-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let habits_path = root.join("habits.db");
        let fitness_path = root.join("fitness.db");
        let habits = HabitsDb::open(&habits_path).unwrap();
        let habit_id = habits.add_habit("Sport", true, "🏃").unwrap();
        let fitness = Connection::open(&fitness_path).unwrap();
        fitness
            .execute_batch(
                "CREATE TABLE exercises (_id INTEGER PRIMARY KEY, name TEXT);
                 CREATE TABLE process (_id INTEGER PRIMARY KEY, _id_exercises INTEGER, date TEXT);
                 INSERT INTO exercises (_id, name) VALUES (1, 'Push-ups'), (2, 'Steps');",
            )
            .unwrap();
        let today = CivilDate::today().format();
        fitness
            .execute(
                "INSERT INTO process (_id_exercises, date) VALUES (1, ?1)",
                rusqlite::params![today],
            )
            .unwrap();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config").join("config.json"),
            format!(
                "{{\"habits_sport_habit_name\":\"Sport\",\"sqlite_fitness\":\"{}\",\"habits_sport_lookback_days\":2}}",
                fitness_path.to_string_lossy().replace('\\', "/")
            ),
        )
        .unwrap();
        habits.use_on_ui_thread();
        let other = Connection::open(&habits_path).unwrap();
        other.execute_batch("BEGIN IMMEDIATE").unwrap();
        let started = std::time::Instant::now();
        assert_eq!(sync_sport_habit(&habits, &root), 0);
        assert!(started.elapsed() < std::time::Duration::from_secs(4));
        let err = habits.set_checkin(habit_id, &today, Some(1)).unwrap_err();
        assert!(crate::habits::db::is_busy(&err));
        other.execute_batch("ROLLBACK").unwrap();
        let changed = sync_sport_habit(&habits, &root);
        assert!(changed >= 1);
        assert_eq!(habits.value_on(habit_id, &today).unwrap(), Some(1));
        let _ = std::fs::remove_dir_all(&root);
    }
}
