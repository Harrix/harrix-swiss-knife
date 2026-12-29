//! Read habit names and check-in dates from a local TickTick desktop database.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension};
use serde_json::Value;

use super::ops::ticktick_db_path;
use super::ticktick_plan::{TickTickHabit, TickTickPayload};

const TICKTICK_DONE_STATUS: i64 = 2;
const STAMP_LENGTH: usize = 8;

/// Convert a TickTick `YYYYMMDD` stamp to `YYYY-MM-DD`.
pub fn stamp_to_iso_date(stamp: Option<&Value>) -> Option<String> {
    let text = match stamp {
        Some(Value::String(text)) => text.trim().to_string(),
        Some(Value::Number(number)) => number.to_string(),
        Some(other) => other.to_string().trim_matches('"').trim().to_string(),
        None => return None,
    };
    stamp_text_to_iso(&text)
}

/// Convert a TickTick stamp string or integer text to ISO date.
pub fn stamp_text_to_iso(stamp: &str) -> Option<String> {
    let text = stamp.trim();
    if text.len() == STAMP_LENGTH && text.chars().all(|ch| ch.is_ascii_digit()) {
        Some(format!("{}-{}-{}", &text[0..4], &text[4..6], &text[6..8]))
    } else {
        None
    }
}

/// Return habit names and achieved dates from a TickTick SQLite file.
pub fn export_ticktick_habits(db_path: Option<&Path>) -> Result<TickTickPayload, String> {
    let source = db_path
        .map(Path::to_path_buf)
        .unwrap_or_else(ticktick_db_path);
    let source = source.canonicalize().unwrap_or(source);
    if !source.is_file() {
        return Err(format!("TickTick database not found: {}", source.display()));
    }
    let tmp_dir = std::env::temp_dir().join(format!(
        "hsk-ticktick-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|item| item.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&tmp_dir).map_err(|err| err.to_string())?;
    let snapshot = copy_ticktick_db_snapshot(&source, &tmp_dir)?;
    let result = load_snapshot(&snapshot, &source);
    let _ = std::fs::remove_dir_all(&tmp_dir);
    result
}

fn copy_ticktick_db_snapshot(source: &Path, tmp_dir: &Path) -> Result<PathBuf, String> {
    let snapshot = tmp_dir.join("TickTick.db");
    std::fs::copy(source, &snapshot).map_err(|err| err.to_string())?;
    for suffix in ["-wal", "-shm"] {
        let sidecar = PathBuf::from(format!("{}{suffix}", source.display()));
        if sidecar.is_file() {
            let dest = tmp_dir.join(format!("TickTick.db{suffix}"));
            std::fs::copy(&sidecar, dest).map_err(|err| err.to_string())?;
        }
    }
    Ok(snapshot)
}

fn load_snapshot(snapshot: &Path, source: &Path) -> Result<TickTickPayload, String> {
    let conn = Connection::open(snapshot).map_err(|err| err.to_string())?;
    let habits = load_habits(&conn)?;
    let dates_by_id = load_check_in_dates(&conn)?;
    let payload_habits = habits
        .into_iter()
        .map(|mut habit| {
            habit.dates = dates_by_id.get(&habit.id).cloned().unwrap_or_default();
            habit.date_count = habit.dates.len();
            habit
        })
        .collect::<Vec<_>>();
    Ok(TickTickPayload {
        database: source.to_string_lossy().into_owned(),
        source: String::new(),
        habit_count: payload_habits.len(),
        habits: payload_habits,
    })
}

fn load_habits(conn: &Connection) -> Result<Vec<TickTickHabit>, String> {
    require_table(conn, "HabitModel")?;
    let mut stmt = conn
        .prepare(
            "SELECT Id, Name, Type, ArchivedTime, CreatedTime, TotalCheckIns, SortOrder
             FROM HabitModel
             ORDER BY SortOrder ASC, Name COLLATE NOCASE ASC",
        )
        .map_err(|err| err.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            let archived_time = row
                .get::<_, Option<String>>(3)?
                .map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty());
            let created_time = row
                .get::<_, Option<String>>(4)?
                .map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty());
            Ok(TickTickHabit {
                id: row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                name: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                icon_res: None,
                habit_type: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                archived: archived_time.is_some(),
                archived_time,
                created_time,
                total_check_ins: row.get::<_, Option<i64>>(5)?.unwrap_or(0),
                dates: Vec::new(),
                date_count: 0,
            })
        })
        .map_err(|err| err.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|err| err.to_string())
}

fn load_check_in_dates(
    conn: &Connection,
) -> Result<std::collections::HashMap<String, Vec<String>>, String> {
    require_table(conn, "HabitCheckInModel")?;
    let has_status = table_columns(conn, "HabitCheckInModel")?.contains("Status");
    let sql = if has_status {
        "SELECT HabitId, CheckinStamp
         FROM HabitCheckInModel
         WHERE CheckinStamp IS NOT NULL
           AND TRIM(CAST(CheckinStamp AS TEXT)) != ''
           AND Status = ?1"
    } else {
        "SELECT HabitId, CheckinStamp
         FROM HabitCheckInModel
         WHERE CheckinStamp IS NOT NULL AND TRIM(CAST(CheckinStamp AS TEXT)) != ''"
    };
    let mut stmt = conn.prepare(sql).map_err(|err| err.to_string())?;
    let mut grouped: std::collections::HashMap<String, std::collections::BTreeSet<String>> =
        std::collections::HashMap::new();
    let mut rows = if has_status {
        stmt.query(rusqlite::params![TICKTICK_DONE_STATUS])
    } else {
        stmt.query([])
    }
    .map_err(|err| err.to_string())?;
    while let Some(row) = rows.next().map_err(|err| err.to_string())? {
        let habit_id = sqlite_text(row, 0);
        let stamp = sqlite_text(row, 1);
        let Some(iso) = stamp_text_to_iso(&stamp) else {
            continue;
        };
        grouped.entry(habit_id).or_default().insert(iso);
    }
    Ok(grouped
        .into_iter()
        .map(|(habit_id, dates)| (habit_id, dates.into_iter().collect()))
        .collect())
}

fn sqlite_text(row: &rusqlite::Row<'_>, index: usize) -> String {
    if let Ok(text) = row.get::<_, String>(index) {
        return text;
    }
    if let Ok(value) = row.get::<_, i64>(index) {
        return value.to_string();
    }
    String::new()
}

fn require_table(conn: &Connection, table_name: &str) -> Result<(), String> {
    let found = conn
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1",
            rusqlite::params![table_name],
            |row| row.get::<_, i64>(0),
        )
        .optional()
        .map_err(|err| err.to_string())?;
    if found.is_none() {
        return Err(format!("TickTick database has no {table_name} table."));
    }
    Ok(())
}

fn table_columns(
    conn: &Connection,
    table_name: &str,
) -> Result<std::collections::HashSet<String>, String> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({table_name})"))
        .map_err(|err| err.to_string())?;
    let rows = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|err| err.to_string())?;
    rows.collect::<rusqlite::Result<std::collections::HashSet<_>>>()
        .map_err(|err| err.to_string())
}

#[cfg(test)]
pub(crate) fn create_ticktick_db(path: &Path) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    let conn = Connection::open(path).unwrap();
    conn.execute_batch(
        "CREATE TABLE HabitModel (
            Id varchar,
            Name varchar,
            Type varchar,
            ArchivedTime datetime,
            CreatedTime datetime,
            TotalCheckIns INTEGER,
            SortOrder bigint
        );
        CREATE TABLE HabitCheckInModel (
            HabitId varchar,
            CheckinStamp varchar
        );
        INSERT INTO HabitModel VALUES
            ('h1', 'English', 'Boolean', '', '2024-08-21 18:00:00', 2, 1),
            ('h2', 'Birthdays', 'Boolean', '2026-05-31 09:58:45', '2024-08-21 18:00:00', 1, 2);
        INSERT INTO HabitCheckInModel VALUES
            ('h1', '20240822'),
            ('h1', '20240821'),
            ('h1', '20240821'),
            ('h2', '20250101');",
    )
    .unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "hsk-tt-local-{}-{}-{name}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|item| item.as_nanos())
                .unwrap_or(0)
        ))
    }

    #[test]
    fn stamp_to_iso() {
        assert_eq!(stamp_text_to_iso("20240821").as_deref(), Some("2024-08-21"));
        assert_eq!(stamp_text_to_iso("20250101").as_deref(), Some("2025-01-01"));
        assert_eq!(stamp_text_to_iso("bad"), None);
        assert_eq!(stamp_text_to_iso(""), None);
    }

    #[test]
    fn export_reads_habits_and_unique_dates() {
        let db_path = temp_path("TickTick.db");
        create_ticktick_db(&db_path);
        let payload = export_ticktick_habits(Some(&db_path)).unwrap();
        assert_eq!(payload.habit_count, 2);
        let english = &payload.habits[0];
        let birthdays = &payload.habits[1];
        assert_eq!(english.name, "English");
        assert!(!english.archived);
        assert_eq!(english.dates, vec!["2024-08-21", "2024-08-22"]);
        assert_eq!(english.date_count, 2);
        assert!(english.icon_res.is_none());
        assert_eq!(birthdays.name, "Birthdays");
        assert!(birthdays.archived);
        assert_eq!(
            birthdays.archived_time.as_deref(),
            Some("2026-05-31 09:58:45")
        );
        assert_eq!(birthdays.dates, vec!["2025-01-01"]);
        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn export_ignores_non_done_status() {
        let db_path = temp_path("status.db");
        let conn = Connection::open(&db_path).unwrap();
        conn.execute_batch(
            "CREATE TABLE HabitModel (
                Id varchar, Name varchar, Type varchar, ArchivedTime datetime,
                CreatedTime datetime, TotalCheckIns INTEGER, SortOrder bigint
            );
            CREATE TABLE HabitCheckInModel (
                HabitId varchar, CheckinStamp varchar, Status INTEGER
            );
            INSERT INTO HabitModel VALUES
                ('h1', 'English', 'Boolean', '', '2024-08-21 18:00:00', 1, 1);
            INSERT INTO HabitCheckInModel VALUES
                ('h1', '20240821', 2),
                ('h1', '20240822', 0);",
        )
        .unwrap();
        drop(conn);
        let payload = export_ticktick_habits(Some(&db_path)).unwrap();
        assert_eq!(payload.habits[0].dates, vec!["2024-08-21"]);
        let _ = std::fs::remove_file(db_path);
    }

    #[test]
    fn export_missing_file() {
        let err = export_ticktick_habits(Some(Path::new("missing-ticktick.db"))).unwrap_err();
        assert!(err.contains("TickTick database not found"));
    }
}
