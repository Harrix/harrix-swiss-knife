//! SQLite access for the Habit tracker — same `habits.db` as the Python app.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};

use crate::soft_calendar::CivilDate;

const EMOJI_PRESETS: &[&str] = &[
    "✅", "🏃", "📚", "💧", "🧘", "🥗", "😴", "🧠", "💪", "🎯", "📝", "🎹",
];

/// One habit catalog row.
#[derive(Clone, Debug)]
pub struct Habit {
    pub id: i64,
    pub name: String,
    pub is_bool: bool,
    pub is_archived: bool,
    pub emoji: String,
    pub icon_lucide: String,
    #[allow(dead_code)]
    pub sort_order: i64,
}

/// All-time totals for one habit.
#[derive(Clone, Copy, Debug, Default)]
pub struct HabitStats {
    pub total_checkins: usize,
    pub streak: usize,
}

/// One process-habit record.
#[derive(Clone, Debug)]
pub struct ProcessRow {
    pub id: i64,
    #[allow(dead_code)]
    pub habit_id: i64,
    #[allow(dead_code)]
    pub habit_name: String,
    pub value: i64,
    pub date: String,
}

/// How long a query on the UI thread waits for another program to release the file.
const UI_BUSY_TIMEOUT: Duration = Duration::from_millis(500);

/// Whether `err` means that another program is holding the database file.
pub fn is_busy(err: &anyhow::Error) -> bool {
    err.chain().any(|cause| {
        cause
            .downcast_ref::<rusqlite::Error>()
            .and_then(rusqlite::Error::sqlite_error_code)
            .is_some_and(|code| {
                matches!(
                    code,
                    rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked
                )
            })
    })
}

/// Open Habits database.
pub struct HabitsDb {
    conn: Connection,
    #[allow(dead_code)]
    pub path: PathBuf,
}

/// Resolve `sqlite_habits` from `config/config.json`, with a project fallback.
pub fn resolve_habits_db_path(project_root: &Path) -> PathBuf {
    if let Some(value) = crate::config::load_app_config(project_root) {
        if let Some(path) = value.get("sqlite_habits").and_then(|v| v.as_str()) {
            let configured = PathBuf::from(path);
            if configured.is_file() {
                return configured;
            }
        }
    }
    project_root.join("databases").join("habits.db")
}

impl HabitsDb {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        let conn = Connection::open(path).with_context(|| format!("open {}", path.display()))?;
        let db = Self {
            conn,
            path: path.to_path_buf(),
        };
        db.ensure_schema()?;
        Ok(db)
    }

    /// Keep waits short once the connection is used from the UI thread.
    pub fn use_on_ui_thread(&self) {
        let _ = self.conn.busy_timeout(UI_BUSY_TIMEOUT);
    }

    fn ensure_schema(&self) -> Result<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS habits (
                _id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                is_bool INTEGER,
                is_archived INTEGER NOT NULL DEFAULT 0,
                emoji TEXT NOT NULL DEFAULT '',
                icon_lucide TEXT NOT NULL DEFAULT '',
                sort_order INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS process_habits (
                _id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
                _id_habit INTEGER NOT NULL,
                value INTEGER NOT NULL,
                date TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_process_habits_habit_date ON process_habits(_id_habit, date);
            CREATE INDEX IF NOT EXISTS idx_process_habits_date ON process_habits(date);",
        )?;
        let mut cols = HashSet::new();
        let mut stmt = self.conn.prepare("PRAGMA table_info(habits)")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
        for row in rows {
            cols.insert(row?);
        }
        if !cols.contains("is_archived") {
            self.conn.execute(
                "ALTER TABLE habits ADD COLUMN is_archived INTEGER NOT NULL DEFAULT 0",
                [],
            )?;
        }
        if !cols.contains("emoji") {
            self.conn.execute(
                "ALTER TABLE habits ADD COLUMN emoji TEXT NOT NULL DEFAULT ''",
                [],
            )?;
        }
        if !cols.contains("icon_lucide") {
            self.conn.execute(
                "ALTER TABLE habits ADD COLUMN icon_lucide TEXT NOT NULL DEFAULT ''",
                [],
            )?;
        }
        if !cols.contains("sort_order") {
            self.conn.execute(
                "ALTER TABLE habits ADD COLUMN sort_order INTEGER NOT NULL DEFAULT 0",
                [],
            )?;
            self.conn
                .execute("UPDATE habits SET sort_order = _id", [])?;
        }
        Ok(())
    }

    pub fn habits(&self, include_archived: bool) -> Result<Vec<Habit>> {
        let sql = if include_archived {
            "SELECT _id, name, is_bool, is_archived, emoji, icon_lucide, sort_order
             FROM habits ORDER BY sort_order ASC, _id ASC"
        } else {
            "SELECT _id, name, is_bool, is_archived, emoji, icon_lucide, sort_order
             FROM habits WHERE COALESCE(is_archived, 0) = 0
             ORDER BY sort_order ASC, _id ASC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map([], map_habit)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into)
    }

    #[cfg(test)]
    pub fn habit(&self, id: i64) -> Result<Option<Habit>> {
        self.conn
            .query_row(
                "SELECT _id, name, is_bool, is_archived, emoji, icon_lucide, sort_order
                 FROM habits WHERE _id = ?1",
                params![id],
                map_habit,
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn add_habit(&self, name: &str, is_bool: bool, emoji: &str) -> Result<i64> {
        let name = capitalize_habit_name(name);
        let next: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM habits",
            [],
            |row| row.get(0),
        )?;
        self.conn.execute(
            "INSERT INTO habits (name, is_bool, is_archived, emoji, icon_lucide, sort_order)
             VALUES (?1, ?2, 0, ?3, '', ?4)",
            params![name, i64::from(is_bool), emoji.trim(), next],
        )?;
        let id = self.conn.last_insert_rowid();
        if emoji.trim().is_empty() {
            self.conn.execute(
                "UPDATE habits SET emoji = ?1 WHERE _id = ?2",
                params![default_habit_emoji(id), id],
            )?;
        }
        Ok(id)
    }

    pub fn update_habit(
        &self,
        id: i64,
        name: &str,
        is_bool: bool,
        is_archived: bool,
        emoji: &str,
        icon_lucide: &str,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE habits SET name = ?1, is_bool = ?2, is_archived = ?3, emoji = ?4, icon_lucide = ?5 WHERE _id = ?6",
            params![
                capitalize_habit_name(name),
                i64::from(is_bool),
                i64::from(is_archived),
                emoji.trim(),
                icon_lucide.trim(),
                id
            ],
        )?;
        Ok(())
    }

    /// Save dashboard order as `sort_order` 0, 1, … for the given habit IDs.
    pub fn reorder_habits(&self, habit_ids: &[i64]) -> Result<()> {
        for (index, habit_id) in habit_ids.iter().enumerate() {
            self.conn.execute(
                "UPDATE habits SET sort_order = ?1 WHERE _id = ?2",
                params![index as i64, habit_id],
            )?;
        }
        Ok(())
    }

    pub fn set_archived(&self, id: i64, archived: bool) -> Result<()> {
        self.conn.execute(
            "UPDATE habits SET is_archived = ?1 WHERE _id = ?2",
            params![i64::from(archived), id],
        )?;
        Ok(())
    }

    pub fn delete_habit(&self, id: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM process_habits WHERE _id_habit = ?1",
            params![id],
        )?;
        self.conn
            .execute("DELETE FROM habits WHERE _id = ?1", params![id])?;
        Ok(())
    }

    pub fn value_on(&self, habit_id: i64, date: &str) -> Result<Option<i64>> {
        self.conn
            .query_row(
                "SELECT value FROM process_habits
                 WHERE _id_habit = ?1 AND date = ?2
                 ORDER BY _id DESC LIMIT 1",
                params![habit_id, date],
                |row| row.get(0),
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn values_between(
        &self,
        habit_id: i64,
        date_from: &str,
        date_to: &str,
    ) -> Result<HashMap<String, i64>> {
        let mut stmt = self.conn.prepare(
            "SELECT date, value FROM process_habits
             WHERE _id_habit = ?1 AND date BETWEEN ?2 AND ?3
             ORDER BY date ASC, _id ASC",
        )?;
        let rows = stmt.query_map(params![habit_id, date_from, date_to], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
        let mut out = HashMap::new();
        for row in rows {
            let (date, value) = row?;
            out.insert(date, value);
        }
        Ok(out)
    }

    pub fn values_between_map(
        &self,
        habit_ids: &[i64],
        date_from: &str,
        date_to: &str,
    ) -> Result<HashMap<i64, HashMap<String, i64>>> {
        let mut out: HashMap<i64, HashMap<String, i64>> = HashMap::new();
        for id in habit_ids {
            out.insert(*id, self.values_between(*id, date_from, date_to)?);
        }
        Ok(out)
    }

    pub fn set_checkin(&self, habit_id: i64, date: &str, value: Option<i64>) -> Result<()> {
        let mut stmt = self.conn.prepare(
            "SELECT _id FROM process_habits
             WHERE _id_habit = ?1 AND date = ?2
             ORDER BY _id DESC",
        )?;
        let ids: Vec<i64> = stmt
            .query_map(params![habit_id, date], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        match value {
            None => {
                for id in ids {
                    self.conn
                        .execute("DELETE FROM process_habits WHERE _id = ?1", params![id])?;
                }
            }
            Some(value) => {
                if ids.is_empty() {
                    self.conn.execute(
                        "INSERT INTO process_habits (_id_habit, value, date) VALUES (?1, ?2, ?3)",
                        params![habit_id, value, date],
                    )?;
                } else {
                    for extra in ids.iter().skip(1) {
                        self.conn
                            .execute("DELETE FROM process_habits WHERE _id = ?1", params![extra])?;
                    }
                    self.conn.execute(
                        "UPDATE process_habits SET value = ?1, date = ?2, _id_habit = ?3 WHERE _id = ?4",
                        params![value, date, habit_id, ids[0]],
                    )?;
                }
            }
        }
        Ok(())
    }

    /// Save several days at once: either all of them are written or none.
    pub fn set_checkins(&self, habit_id: i64, days: &[(String, i64)]) -> Result<()> {
        if days.is_empty() {
            return Ok(());
        }
        let tx = Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)?;
        for (day, value) in days {
            self.set_checkin(habit_id, day, Some(*value))?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Set many habit/date values in one SQLite transaction.
    ///
    /// The latest value for each `(habit_id, date)` wins.
    pub fn upsert_habit_checkins(&self, records: &[(i64, String, i64)]) -> Result<usize> {
        let mut merged = HashMap::new();
        for (habit_id, date, value) in records {
            merged.insert((*habit_id, date.clone()), *value);
        }
        if merged.is_empty() {
            return Ok(0);
        }
        let tx = Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)?;
        for ((habit_id, date), value) in &merged {
            self.set_checkin(*habit_id, date, Some(*value))?;
        }
        tx.commit()?;
        Ok(merged.len())
    }

    /// Latest habit id with this stored name, after `capitalize_habit_name`.
    pub fn latest_habit_id_by_name(&self, name: &str) -> Result<Option<i64>> {
        self.conn
            .query_row(
                "SELECT _id FROM habits WHERE name = ?1 ORDER BY _id DESC LIMIT 1",
                params![capitalize_habit_name(name)],
                |row| row.get(0),
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn toggle_checkin(&self, habit_id: i64, date: &str) -> Result<()> {
        match self.value_on(habit_id, date)? {
            None => self.set_checkin(habit_id, date, Some(1)),
            Some(value) if value > 0 => self.set_checkin(habit_id, date, None),
            Some(_) => self.set_checkin(habit_id, date, Some(1)),
        }
    }

    pub fn stats_map(&self) -> Result<HashMap<i64, HabitStats>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT _id_habit, date FROM process_habits
             WHERE value > 0 AND date IS NOT NULL",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut dates: HashMap<i64, HashSet<String>> = HashMap::new();
        for row in rows {
            let (id, date) = row?;
            dates.entry(id).or_default().insert(date);
        }
        let today = CivilDate::today();
        Ok(dates
            .into_iter()
            .map(|(id, done)| {
                (
                    id,
                    HabitStats {
                        total_checkins: done.len(),
                        streak: streak_from_dates(&done, today),
                    },
                )
            })
            .collect())
    }

    pub fn habit_years(&self, habit_id: i64) -> Result<Vec<i32>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT CAST(substr(date, 1, 4) AS INTEGER)
             FROM process_habits
             WHERE _id_habit = ?1 AND date IS NOT NULL
             ORDER BY 1 DESC",
        )?;
        let rows = stmt.query_map(params![habit_id], |row| row.get::<_, i32>(0))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into)
    }

    /// Distinct process-habit years, newest first.
    pub fn habits_years(&self) -> Result<Vec<i32>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT CAST(substr(date, 1, 4) AS INTEGER)
             FROM process_habits
             WHERE date IS NOT NULL
             ORDER BY 1 DESC",
        )?;
        let rows = stmt.query_map([], |row| row.get::<_, i32>(0))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into)
    }

    pub fn process_rows(&self, limit: i64) -> Result<Vec<ProcessRow>> {
        let sql = if limit > 0 {
            "SELECT ph._id, ph._id_habit, COALESCE(h.name, ''), ph.value, ph.date
             FROM process_habits ph
             LEFT JOIN habits h ON h._id = ph._id_habit
             ORDER BY ph.date DESC, ph._id DESC
             LIMIT ?1"
        } else {
            "SELECT ph._id, ph._id_habit, COALESCE(h.name, ''), ph.value, ph.date
             FROM process_habits ph
             LEFT JOIN habits h ON h._id = ph._id_habit
             ORDER BY ph.date DESC, ph._id DESC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        if limit <= 0 {
            let rows = stmt.query_map([], |row| {
                Ok(ProcessRow {
                    id: row.get(0)?,
                    habit_id: row.get(1)?,
                    habit_name: row.get(2)?,
                    value: row.get(3)?,
                    date: row.get(4)?,
                })
            })?;
            return rows
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(Into::into);
        }
        let rows = stmt.query_map(params![limit], |row| {
            Ok(ProcessRow {
                id: row.get(0)?,
                habit_id: row.get(1)?,
                habit_name: row.get(2)?,
                value: row.get(3)?,
                date: row.get(4)?,
            })
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into)
    }

    pub fn delete_process(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM process_habits WHERE _id = ?1", params![id])?;
        Ok(())
    }

    pub fn calendar_values(&self, habit_id: i64) -> Result<HashMap<String, i64>> {
        self.values_between(habit_id, "0000-01-01", "9999-12-31")
    }
}

fn map_habit(row: &rusqlite::Row<'_>) -> rusqlite::Result<Habit> {
    let is_bool: Option<i64> = row.get(2)?;
    Ok(Habit {
        id: row.get(0)?,
        name: row.get(1)?,
        is_bool: is_bool.unwrap_or(1) != 0,
        is_archived: row.get::<_, i64>(3).unwrap_or(0) != 0,
        emoji: row.get::<_, String>(4).unwrap_or_default(),
        icon_lucide: row.get::<_, String>(5).unwrap_or_default(),
        sort_order: row.get::<_, i64>(6).unwrap_or(0),
    })
}

pub fn capitalize_habit_name(name: &str) -> String {
    let cleaned = name.trim();
    let mut chars = cleaned.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

pub fn default_habit_emoji(habit_id: i64) -> String {
    EMOJI_PRESETS[(habit_id.unsigned_abs() as usize) % EMOJI_PRESETS.len()].to_string()
}

pub fn streak_from_dates(done: &HashSet<String>, today: CivilDate) -> usize {
    if done.is_empty() {
        return 0;
    }
    let mut cursor = if done.contains(&today.format()) {
        today
    } else {
        today.add_days(-1)
    };
    if !done.contains(&cursor.format()) {
        return 0;
    }
    let mut streak = 0;
    while done.contains(&cursor.format()) {
        streak += 1;
        cursor = cursor.add_days(-1);
    }
    streak
}

pub fn month_bounds(year: i32, month: u32) -> (String, String) {
    let start = CivilDate::new(year, month, 1);
    let end = CivilDate::new(
        year,
        month,
        crate::soft_calendar::days_in_month(year, month),
    );
    (start.format(), end.format())
}

pub fn last_seven_days(today: CivilDate) -> Vec<CivilDate> {
    (0..7).map(|offset| today.add_days(offset - 6)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db() -> (PathBuf, HabitsDb) {
        let path = std::env::temp_dir().join(format!(
            "hsk-habits-{}-{}.db",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|item| item.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_file(&path);
        let db = HabitsDb::open(&path).unwrap();
        (path, db)
    }

    #[test]
    fn add_toggle_and_streak() {
        let (path, db) = temp_db();
        let id = db.add_habit("run", true, "").unwrap();
        let habit = db.habit(id).unwrap().unwrap();
        assert_eq!(habit.name, "Run");
        assert!(!habit.emoji.is_empty());
        let today = CivilDate::today().format();
        db.toggle_checkin(id, &today).unwrap();
        assert_eq!(db.value_on(id, &today).unwrap(), Some(1));
        let stats = db.stats_map().unwrap();
        assert_eq!(stats[&id].total_checkins, 1);
        assert_eq!(stats[&id].streak, 1);
        db.toggle_checkin(id, &today).unwrap();
        assert_eq!(db.value_on(id, &today).unwrap(), None);
        db.set_checkin(id, &today, Some(0)).unwrap();
        assert_eq!(db.value_on(id, &today).unwrap(), Some(0));
        db.update_habit(id, "run", true, false, "✅", "footprints")
            .unwrap();
        assert_eq!(db.habit(id).unwrap().unwrap().icon_lucide, "footprints");
        let second = db.add_habit("water", true, "💧").unwrap();
        db.reorder_habits(&[second, id]).unwrap();
        let ordered = db.habits(false).unwrap();
        assert_eq!(ordered[0].id, second);
        assert_eq!(ordered[1].id, id);
        let _ = std::fs::remove_file(path);
    }
}
