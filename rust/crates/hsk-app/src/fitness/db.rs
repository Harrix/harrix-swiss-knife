//! SQLite access for the Fitness tracker — same `fitness.db` as the Python app.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension};

const DAY: &str = "substr(date, 1, 10)";
const DUMBBELL_TEMPLATE: &str = "Dumbbell bicep curls standing";

/// Catalog exercise.
#[derive(Clone, Debug)]
pub struct Exercise {
    pub id: i64,
    pub name: String,
    pub unit: String,
    pub is_type_required: bool,
    pub calories_per_unit: f64,
    pub name_local: String,
    pub is_favorite: bool,
}

/// Exercise type row.
#[derive(Clone, Debug)]
pub struct ExerciseType {
    pub id: i64,
    pub exercise_id: i64,
    pub exercise_name: String,
    pub name: String,
    pub calories_modifier: f64,
    pub name_local: String,
}

/// One process / set row.
#[derive(Clone, Debug)]
pub struct ProcessRow {
    pub id: i64,
    #[allow(dead_code)]
    pub exercise_id: i64,
    #[allow(dead_code)]
    pub type_id: i64,
    pub exercise_name: String,
    pub type_name: String,
    pub value: String,
    pub unit: String,
    pub date: String,
}

impl ProcessRow {
    pub fn day(&self) -> &str {
        self.date.get(..10).unwrap_or(self.date.as_str())
    }

    pub fn quantity_label(&self) -> String {
        let unit = if self.unit.trim().is_empty() {
            "times"
        } else {
            self.unit.as_str()
        };
        format!("{} {unit}", self.value)
    }
}

/// Body-weight record.
#[derive(Clone, Debug)]
pub struct WeightRow {
    pub id: i64,
    pub value: f64,
    pub date: String,
}

/// Saved workout.
#[derive(Clone, Debug)]
pub struct WorkoutRow {
    pub id: i64,
    pub name: String,
    pub gender: String,
    pub duration_min: i64,
    pub created_date: String,
    #[allow(dead_code)]
    pub notes: String,
}

/// One exercise inside a workout.
#[derive(Clone, Debug)]
pub struct WorkoutItem {
    pub id: i64,
    pub exercise_name: String,
    pub type_name: String,
    pub target_value: String,
    pub unit: String,
    pub is_done: bool,
    /// Sets row logged when the item was marked done.
    pub process_id: Option<i64>,
    pub calories_per_unit: f64,
    pub calories_modifier: f64,
}

impl WorkoutItem {
    pub fn kcal(&self) -> f64 {
        let value = self.target_value.parse::<f64>().unwrap_or(0.0);
        value * self.calories_per_unit * self.calories_modifier
    }
}

/// Statistics record row.
#[derive(Clone, Debug)]
pub struct StatRecord {
    pub exercise_name: String,
    pub type_name: String,
    pub value: f64,
    pub unit: String,
    pub date: String,
}

/// Last execution row.
#[derive(Clone, Debug)]
pub struct LastExercise {
    pub name: String,
    pub date: String,
    pub days_ago: i64,
}

/// Opened Fitness database.
pub struct FitnessDb {
    conn: Connection,
    pub path: PathBuf,
}

/// Resolve `sqlite_fitness` from `config/config.json`.
pub fn resolve_fitness_db_path(project_root: &Path) -> PathBuf {
    if let Some(value) = crate::config::load_app_config(project_root) {
        if let Some(path) = value.get("sqlite_fitness").and_then(|v| v.as_str()) {
            let configured = PathBuf::from(path);
            if configured.is_file() {
                return configured;
            }
        }
    }
    project_root.join("databases").join("fitness.db")
}

/// First page size from `apps.initial_count`.
pub fn resolve_initial_count(project_root: &Path) -> i64 {
    crate::config::load_app_config(project_root)
        .as_ref()
        .map(crate::config::initial_count)
        .unwrap_or(1000)
}

fn unit_or_times(unit: Option<String>) -> String {
    unit.filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| "times".into())
}

impl FitnessDb {
    /// Open `path`, creating the schema from `recover.sql` when the file is missing.
    pub fn open(path: PathBuf, project_root: &Path) -> Result<Self> {
        if !path.is_file() {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let recover = project_root.join("src/harrix_swiss_knife/apps/fitness/recover.sql");
            let conn = Connection::open(&path)
                .with_context(|| format!("create fitness db {}", path.display()))?;
            if recover.is_file() {
                let sql = std::fs::read_to_string(&recover)?;
                conn.execute_batch(&sql)?;
            }
            return Ok(Self { conn, path });
        }
        let conn = Connection::open(&path)
            .with_context(|| format!("open fitness db {}", path.display()))?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        Ok(Self { conn, path })
    }

    pub fn exercises(&self) -> Result<Vec<Exercise>> {
        let mut stmt = self.conn.prepare(
            "SELECT _id, name, IFNULL(unit, ''), is_type_required, IFNULL(calories_per_unit, 0),
                    IFNULL(name_local, ''), IFNULL(is_favorite, 0)
             FROM exercises ORDER BY is_favorite DESC, name ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Exercise {
                id: row.get(0)?,
                name: row.get(1)?,
                unit: unit_or_times(row.get(2)?),
                is_type_required: row.get::<_, i64>(3)? != 0,
                calories_per_unit: row.get(4)?,
                name_local: row.get(5)?,
                is_favorite: row.get::<_, i64>(6)? != 0,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn types_for(&self, exercise_id: i64) -> Result<Vec<ExerciseType>> {
        let mut stmt = self.conn.prepare(
            "SELECT t._id, t._id_exercises, e.name, t.type, IFNULL(t.calories_modifier, 1),
                    IFNULL(t.name_local, '')
             FROM types t JOIN exercises e ON e._id = t._id_exercises
             WHERE t._id_exercises = ?1 ORDER BY t.type",
        )?;
        let rows = stmt.query_map(params![exercise_id], map_type)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn all_types(&self) -> Result<Vec<ExerciseType>> {
        let mut stmt = self.conn.prepare(
            "SELECT t._id, t._id_exercises, e.name, t.type, IFNULL(t.calories_modifier, 1),
                    IFNULL(t.name_local, '')
             FROM types t JOIN exercises e ON e._id = t._id_exercises
             ORDER BY e.name, t.type",
        )?;
        let rows = stmt.query_map([], map_type)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn process_page(
        &self,
        exercise: Option<&str>,
        type_name: Option<&str>,
        search: &str,
        date_from: Option<&str>,
        date_to: Option<&str>,
        limit: i64,
    ) -> Result<Vec<ProcessRow>> {
        let exercise = exercise
            .filter(|s| !s.is_empty() && *s != "All exercises")
            .unwrap_or("");
        let type_name = type_name
            .filter(|s| !s.is_empty() && *s != "All types")
            .unwrap_or("");
        let needle = search.trim();
        let like = if needle.is_empty() {
            String::new()
        } else {
            format!("%{needle}%")
        };
        let date_from = date_from.unwrap_or("");
        let date_to = date_to.unwrap_or("");
        let mut stmt = self.conn.prepare(&format!(
            "SELECT p._id, p._id_exercises, p._id_types, e.name, IFNULL(t.type, ''),
                    p.value, IFNULL(e.unit, ''), p.date
             FROM process p
             JOIN exercises e ON p._id_exercises = e._id
             LEFT JOIN types t ON p._id_types = t._id AND t._id_exercises = e._id
             WHERE (?1 = '' OR e.name = ?1)
               AND (?2 = '' OR IFNULL(t.type, '') = ?2)
               AND (?3 = '' OR e.name LIKE ?3 OR IFNULL(e.name_local, '') LIKE ?3
                    OR IFNULL(t.type, '') LIKE ?3)
               AND (?4 = '' OR substr(p.date, 1, 10) >= ?4)
               AND (?5 = '' OR substr(p.date, 1, 10) <= ?5)
             ORDER BY {DAY} DESC, p._id DESC
             LIMIT ?6"
        ))?;
        let rows = stmt.query_map(
            params![exercise, type_name, like, date_from, date_to, limit],
            map_process,
        )?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn add_process(
        &self,
        exercise_id: i64,
        type_id: i64,
        value: &str,
        date: &str,
    ) -> Result<()> {
        self.add_process_id(exercise_id, type_id, value, date)?;
        Ok(())
    }

    pub fn add_process_id(
        &self,
        exercise_id: i64,
        type_id: i64,
        value: &str,
        date: &str,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO process (_id_exercises, _id_types, value, date) VALUES (?1, ?2, ?3, ?4)",
            params![exercise_id, type_id, value, date],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn delete_process(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM process WHERE _id = ?1", params![id])?;
        Ok(())
    }

    pub fn update_process(
        &self,
        id: i64,
        exercise_id: i64,
        type_id: i64,
        value: &str,
        date: &str,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE process SET _id_exercises = ?1, _id_types = ?2, value = ?3, date = ?4
             WHERE _id = ?5",
            params![exercise_id, type_id, value, date, id],
        )?;
        Ok(())
    }

    pub fn update_process_date(&self, id: i64, date: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE process SET date = ?1 WHERE _id = ?2",
            params![date, id],
        )?;
        Ok(())
    }

    /// All-time and yearly maxima for one exercise type. Missing history is 0.
    pub fn max_values(
        &self,
        exercise_id: i64,
        type_id: i64,
        year_from: &str,
    ) -> Result<(f64, f64)> {
        let all_time: f64 = self.conn.query_row(
            "SELECT IFNULL(MAX(CAST(value AS REAL)), 0) FROM process
             WHERE _id_exercises = ?1 AND _id_types = ?2",
            params![exercise_id, type_id],
            |row| row.get(0),
        )?;
        let yearly: f64 = self.conn.query_row(
            "SELECT IFNULL(MAX(CAST(value AS REAL)), 0) FROM process
             WHERE _id_exercises = ?1 AND _id_types = ?2 AND substr(date, 1, 10) >= ?3",
            params![exercise_id, type_id, year_from],
            |row| row.get(0),
        )?;
        Ok((all_time, yearly))
    }

    pub fn sets_today(&self, today: &str) -> Result<i64> {
        let count: i64 = self.conn.query_row(
            &format!("SELECT COUNT(*) FROM process WHERE {DAY} = ?1"),
            params![today],
            |row| row.get(0),
        )?;
        Ok(count)
    }

    pub fn last_record(&self, exercise_id: i64) -> Result<Option<(String, String, String)>> {
        self.conn
            .query_row(
                "SELECT IFNULL(t.type, ''), p.value, p.date
                 FROM process p
                 LEFT JOIN types t ON p._id_types = t._id AND t._id_exercises = p._id_exercises
                 WHERE p._id_exercises = ?1
                 ORDER BY p._id DESC LIMIT 1",
                params![exercise_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn total_today(&self, exercise_id: i64, today: &str) -> Result<f64> {
        let total: Option<f64> = self.conn.query_row(
            &format!(
                "SELECT SUM(CAST(value AS REAL)) FROM process
                 WHERE _id_exercises = ?1 AND {DAY} = ?2"
            ),
            params![exercise_id, today],
            |row| row.get(0),
        )?;
        Ok(total.unwrap_or(0.0))
    }

    pub fn last_dates(&self) -> Result<HashMap<String, String>> {
        let mut stmt = self.conn.prepare(
            "SELECT e.name, MAX(p.date) FROM exercises e
             LEFT JOIN process p ON e._id = p._id_exercises
             WHERE p.date IS NOT NULL
             GROUP BY e._id, e.name",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut map = HashMap::new();
        for row in rows {
            let (name, date) = row?;
            map.insert(name, date);
        }
        Ok(map)
    }

    pub fn exercises_by_frequency(&self, limit: i64) -> Result<Vec<String>> {
        let all = self.exercises()?;
        let mut stmt = self
            .conn
            .prepare("SELECT _id_exercises FROM process ORDER BY _id DESC LIMIT ?1")?;
        let ids = stmt
            .query_map(params![limit], |row| row.get::<_, i64>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut counts: HashMap<i64, usize> = HashMap::new();
        for id in ids {
            *counts.entry(id).or_insert(0) += 1;
        }
        let mut ranked: Vec<(i64, usize)> = counts.into_iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let by_id: HashMap<i64, &Exercise> = all.iter().map(|e| (e.id, e)).collect();
        let mut names = Vec::new();
        let mut seen = HashSet::new();
        for (id, _) in ranked {
            if let Some(ex) = by_id.get(&id) {
                if seen.insert(ex.name.clone()) {
                    names.push(ex.name.clone());
                }
            }
        }
        for ex in &all {
            if seen.insert(ex.name.clone()) {
                names.push(ex.name.clone());
            }
        }
        let favorites: HashSet<String> = all
            .iter()
            .filter(|e| e.is_favorite)
            .map(|e| e.name.clone())
            .collect();
        names.sort_by_key(|name| !favorites.contains(name));
        if names.len() > 1 && names.first().map(String::as_str) == Some("Steps") {
            let steps = names.remove(0);
            names.insert(1, steps);
        }
        Ok(names)
    }

    pub fn exercises_by_last_execution(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT e.name, MAX(p._id) AS last_id
             FROM exercises e
             LEFT JOIN process p ON e._id = p._id_exercises
             GROUP BY e._id, e.name
             ORDER BY (last_id IS NULL), last_id DESC, e.name ASC",
        )?;
        let names = stmt
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let favorites: HashSet<String> = self
            .exercises()?
            .into_iter()
            .filter(|e| e.is_favorite)
            .map(|e| e.name)
            .collect();
        let mut names = names;
        names.sort_by_key(|name| !favorites.contains(name));
        Ok(names)
    }

    pub fn dumbbell_names(&self) -> Result<HashSet<String>> {
        let template_types: HashSet<String> = self
            .all_types()?
            .into_iter()
            .filter(|t| t.exercise_name == DUMBBELL_TEMPLATE)
            .map(|t| t.name)
            .collect();
        let mut by_ex: HashMap<String, Vec<String>> = HashMap::new();
        for ty in self.all_types()? {
            by_ex.entry(ty.exercise_name).or_default().push(ty.name);
        }
        let mut names = HashSet::new();
        for ex in self.exercises()? {
            if ex.name == DUMBBELL_TEMPLATE {
                names.insert(ex.name);
                continue;
            }
            let types = by_ex.get(&ex.name).cloned().unwrap_or_default();
            if !template_types.is_empty() && types.iter().any(|name| template_types.contains(name))
            {
                names.insert(ex.name);
            }
        }
        Ok(names)
    }

    pub fn monthly_totals(
        &self,
        date_from: &str,
        date_to: &str,
    ) -> Result<Vec<(String, String, f64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT e.name, substr(p.date, 1, 7), SUM(CAST(p.value AS REAL))
             FROM process p JOIN exercises e ON p._id_exercises = e._id
             WHERE p.date BETWEEN ?1 AND ?2
             GROUP BY e.name, substr(p.date, 1, 7)",
        )?;
        let rows = stmt.query_map(params![date_from, date_to], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get::<_, f64>(2).unwrap_or(0.0),
            ))
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn totals_on(&self, date: &str) -> Result<HashMap<String, f64>> {
        let mut stmt = self.conn.prepare(
            "SELECT e.name, SUM(CAST(p.value AS REAL))
             FROM process p JOIN exercises e ON p._id_exercises = e._id
             WHERE substr(p.date, 1, 10) = ?1
             GROUP BY e.name",
        )?;
        let rows = stmt.query_map(params![date], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, f64>(1).unwrap_or(0.0),
            ))
        })?;
        let mut map = HashMap::new();
        for row in rows {
            let (name, total) = row?;
            map.insert(name, total);
        }
        Ok(map)
    }

    pub fn chart_exercise(
        &self,
        exercise: &str,
        type_name: Option<&str>,
        date_from: &str,
        date_to: &str,
    ) -> Result<Vec<(String, f64)>> {
        let mut sql = String::from(
            "SELECT p.date, CAST(p.value AS REAL)
             FROM process p
             JOIN exercises e ON p._id_exercises = e._id
             LEFT JOIN types t ON p._id_types = t._id AND t._id_exercises = e._id
             WHERE e.name = ?1 AND p.date BETWEEN ?2 AND ?3",
        );
        if type_name
            .filter(|s| !s.is_empty() && *s != "All types")
            .is_some()
        {
            sql.push_str(" AND IFNULL(t.type, '') = ?4");
        }
        sql.push_str(" ORDER BY p.date ASC, p._id ASC");
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = if let Some(ty) = type_name.filter(|s| !s.is_empty() && *s != "All types") {
            stmt.query_map(params![exercise, date_from, date_to, ty], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, f64>(1).unwrap_or(0.0),
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?
        } else {
            stmt.query_map(params![exercise, date_from, date_to], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, f64>(1).unwrap_or(0.0),
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?
        };
        Ok(rows)
    }

    pub fn chart_sets(&self, date_from: &str, date_to: &str) -> Result<Vec<(String, f64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT date, COUNT(*) FROM process
             WHERE date BETWEEN ?1 AND ?2 AND date IS NOT NULL
             GROUP BY date ORDER BY date ASC",
        )?;
        let rows = stmt.query_map(params![date_from, date_to], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? as f64))
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn chart_kcal(&self, date_from: &str, date_to: &str) -> Result<Vec<(String, f64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT p.date, SUM(CAST(p.value AS REAL) * IFNULL(e.calories_per_unit, 0)
                    * IFNULL(t.calories_modifier, 1))
             FROM process p
             JOIN exercises e ON p._id_exercises = e._id
             LEFT JOIN types t ON p._id_types = t._id AND t._id_exercises = e._id
             WHERE p.date BETWEEN ?1 AND ?2 AND p.date IS NOT NULL
               AND IFNULL(e.calories_per_unit, 0) > 0
             GROUP BY p.date ORDER BY p.date ASC",
        )?;
        let rows = stmt.query_map(params![date_from, date_to], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, f64>(1).unwrap_or(0.0),
            ))
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn earliest_process_date(&self) -> Result<Option<String>> {
        self.conn
            .query_row("SELECT MIN(substr(date, 1, 10)) FROM process", [], |row| {
                row.get(0)
            })
            .optional()
            .map(|v| v.flatten())
            .map_err(Into::into)
    }

    pub fn weights(&self) -> Result<Vec<WeightRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT _id, value, IFNULL(date, '') FROM weight ORDER BY date DESC, _id DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(WeightRow {
                id: row.get(0)?,
                value: row.get(1)?,
                date: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn add_weight(&self, value: f64, date: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO weight (value, date) VALUES (?1, ?2)",
            params![value, date],
        )?;
        Ok(())
    }

    pub fn delete_weight(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM weight WHERE _id = ?1", params![id])?;
        Ok(())
    }

    pub fn update_weight(&self, id: i64, value: f64, date: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE weight SET value = ?1, date = ?2 WHERE _id = ?3",
            params![value, date, id],
        )?;
        Ok(())
    }

    pub fn weight_chart(&self, date_from: &str, date_to: &str) -> Result<Vec<(String, f64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT date, value FROM weight
             WHERE date BETWEEN ?1 AND ?2 AND date IS NOT NULL
             ORDER BY date ASC",
        )?;
        let rows = stmt.query_map(params![date_from, date_to], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, f64>(1)?))
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn earliest_weight_date(&self) -> Result<Option<String>> {
        self.conn
            .query_row(
                "SELECT MIN(date) FROM weight WHERE date IS NOT NULL",
                [],
                |row| row.get(0),
            )
            .optional()
            .map(|v| v.flatten())
            .map_err(Into::into)
    }

    pub fn workouts(&self) -> Result<Vec<WorkoutRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT _id, name, gender, duration_min, created_date, IFNULL(notes, '')
             FROM workouts ORDER BY created_date DESC, _id DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(WorkoutRow {
                id: row.get(0)?,
                name: row.get(1)?,
                gender: row.get(2)?,
                duration_min: row.get(3)?,
                created_date: row.get(4)?,
                notes: row.get(5)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn workout_items(&self, workout_id: i64) -> Result<Vec<WorkoutItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT wi._id, wi.exercise_name, IFNULL(wi.type_name, ''), wi.target_value,
                    IFNULL(e.unit, ''), wi.is_done, IFNULL(e.calories_per_unit, 0),
                    IFNULL(t.calories_modifier, 1), wi.process_id
             FROM workout_items wi
             LEFT JOIN exercises e ON e._id = wi._id_exercises
             LEFT JOIN types t ON t._id = wi._id_types AND t._id_exercises = wi._id_exercises
             WHERE wi.workout_id = ?1
             ORDER BY wi.sort_order ASC, wi._id ASC",
        )?;
        let rows = stmt.query_map(params![workout_id], |row| {
            Ok(WorkoutItem {
                id: row.get(0)?,
                exercise_name: row.get(1)?,
                type_name: row.get(2)?,
                target_value: row.get(3)?,
                unit: unit_or_times(row.get(4)?),
                is_done: row.get::<_, i64>(5)? != 0,
                calories_per_unit: row.get(6)?,
                calories_modifier: row.get(7)?,
                process_id: row.get(8)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn save_empty_workout(
        &self,
        name: &str,
        gender: &str,
        duration_min: i64,
        date: &str,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO workouts (name, gender, duration_min, created_date, notes)
             VALUES (?1, ?2, ?3, ?4, '')",
            params![name, gender, duration_min, date],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Remove one exercise row from a saved workout.
    pub fn delete_workout_item(&self, item_id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM workout_items WHERE _id = ?1", params![item_id])?;
        Ok(())
    }

    pub fn delete_workout(&self, id: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM workout_items WHERE workout_id = ?1",
            params![id],
        )?;
        self.conn
            .execute("DELETE FROM workouts WHERE _id = ?1", params![id])?;
        Ok(())
    }

    pub fn top_records(
        &self,
        exercise: Option<&str>,
        limit: i64,
        date_from: Option<&str>,
    ) -> Result<Vec<StatRecord>> {
        let exercise = exercise
            .filter(|s| !s.is_empty() && *s != "All exercises")
            .unwrap_or("");
        let date_from = date_from.unwrap_or("");
        let mut stmt = self.conn.prepare(
            "SELECT exercise_name, type_name, value, unit, date FROM (
                SELECT e.name AS exercise_name, IFNULL(t.type, '') AS type_name,
                       CAST(p.value AS REAL) AS value, IFNULL(e.unit, '') AS unit, p.date AS date,
                       ROW_NUMBER() OVER (
                           PARTITION BY e.name, IFNULL(t.type, '')
                           ORDER BY CAST(p.value AS REAL) DESC, p.date DESC, p._id DESC
                       ) AS rn
                FROM process p
                JOIN exercises e ON p._id_exercises = e._id
                LEFT JOIN types t ON p._id_types = t._id AND t._id_exercises = e._id
                WHERE (?1 = '' OR e.name = ?1)
                  AND (?2 = '' OR p.date >= ?2)
            ) ranked
            WHERE rn <= ?3
            ORDER BY exercise_name, type_name, value DESC",
        )?;
        let rows = stmt.query_map(params![exercise, date_from, limit], map_stat)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn steps_by_date(&self, exercise_id: i64) -> Result<Vec<(String, i64, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT substr(date, 1, 10), COUNT(*), GROUP_CONCAT(value, ', ')
             FROM process
             WHERE _id_exercises = ?1 AND date IS NOT NULL
             GROUP BY substr(date, 1, 10)
             ORDER BY date ASC",
        )?;
        let rows = stmt.query_map(params![exercise_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2).unwrap_or_default(),
            ))
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn last_exercises(&self, today: &str) -> Result<Vec<LastExercise>> {
        let dates = self.last_dates()?;
        let mut rows: Vec<LastExercise> = dates
            .into_iter()
            .map(|(name, date)| {
                let days_ago = days_between(&date, today).unwrap_or(0);
                LastExercise {
                    name,
                    date,
                    days_ago,
                }
            })
            .collect();
        rows.sort_by(|a, b| a.days_ago.cmp(&b.days_ago).then(a.name.cmp(&b.name)));
        Ok(rows)
    }

    pub fn add_exercise(
        &self,
        name: &str,
        unit: &str,
        type_required: bool,
        kcal: f64,
    ) -> Result<()> {
        self.add_exercise_full(name, "", unit, type_required, kcal, false)
    }

    pub fn add_exercise_full(
        &self,
        name: &str,
        name_local: &str,
        unit: &str,
        type_required: bool,
        kcal: f64,
        favorite: bool,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO exercises (name, unit, is_type_required, calories_per_unit, name_local, is_favorite)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                name,
                unit,
                i64::from(type_required),
                kcal,
                name_local,
                i64::from(favorite)
            ],
        )?;
        Ok(())
    }

    pub fn update_exercise(
        &self,
        id: i64,
        name: &str,
        name_local: &str,
        unit: &str,
        type_required: bool,
        kcal: f64,
        favorite: bool,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE exercises
             SET name = ?1, name_local = ?2, unit = ?3, is_type_required = ?4,
                 calories_per_unit = ?5, is_favorite = ?6
             WHERE _id = ?7",
            params![
                name,
                name_local,
                unit,
                i64::from(type_required),
                kcal,
                i64::from(favorite),
                id
            ],
        )?;
        Ok(())
    }

    pub fn update_type(
        &self,
        id: i64,
        name: &str,
        calories_modifier: f64,
        name_local: &str,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE types SET type = ?1, calories_modifier = ?2, name_local = ?3 WHERE _id = ?4",
            params![name, calories_modifier, name_local, id],
        )?;
        Ok(())
    }

    /// Delete an exercise together with its sets and types.
    pub fn delete_exercise(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM process WHERE _id_exercises = ?1", params![id])?;
        self.conn
            .execute("DELETE FROM types WHERE _id_exercises = ?1", params![id])?;
        self.conn
            .execute("DELETE FROM exercises WHERE _id = ?1", params![id])?;
        Ok(())
    }

    /// Delete one exercise type and the sets that used it.
    pub fn delete_type(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM process WHERE _id_types = ?1", params![id])?;
        self.conn
            .execute("DELETE FROM types WHERE _id = ?1", params![id])?;
        Ok(())
    }

    pub fn add_type(&self, exercise_id: i64, name: &str) -> Result<()> {
        self.add_type_spec(exercise_id, name, 1.0, "")
    }

    pub fn add_type_spec(
        &self,
        exercise_id: i64,
        name: &str,
        calories_modifier: f64,
        name_local: &str,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO types (_id_exercises, type, calories_modifier, name_local)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                exercise_id,
                name,
                calories_modifier,
                if name_local.trim().is_empty() {
                    None
                } else {
                    Some(name_local)
                }
            ],
        )?;
        Ok(())
    }

    pub fn exercise_id_by_name(&self, name: &str) -> Result<Option<i64>> {
        Ok(self
            .conn
            .query_row(
                "SELECT _id FROM exercises WHERE name = ?1",
                params![name],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn set_exercise_type_required(&self, id: i64, required: bool) -> Result<()> {
        self.conn.execute(
            "UPDATE exercises SET is_type_required = ?1 WHERE _id = ?2",
            params![i64::from(required), id],
        )?;
        Ok(())
    }

    pub fn add_dumbbell_types_for(&self, exercise_id: i64) -> Result<usize> {
        let Some(template_id) = self.template_exercise_id()? else {
            return Ok(0);
        };
        if template_id == exercise_id {
            return Ok(0);
        }
        self.set_exercise_type_required(exercise_id, true)?;
        let template = self.types_for(template_id)?;
        let existing = self.types_for(exercise_id)?;
        let existing_names: Vec<String> = existing
            .iter()
            .map(|item| item.name.trim().to_lowercase())
            .collect();
        let mut added = 0usize;
        for spec in &template {
            if existing_names
                .iter()
                .any(|name| name == &spec.name.trim().to_lowercase())
            {
                continue;
            }
            self.add_type_spec(
                exercise_id,
                &spec.name,
                spec.calories_modifier,
                &spec.name_local,
            )?;
            added += 1;
        }
        Ok(added)
    }

    pub fn template_exercise_id(&self) -> Result<Option<i64>> {
        Ok(self
            .conn
            .query_row(
                "SELECT _id FROM exercises WHERE name = ?1",
                params![DUMBBELL_TEMPLATE],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn used_type_names(&self) -> Result<HashSet<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT t.type
             FROM process p
             JOIN types t ON t._id = p._id_types
             WHERE IFNULL(t.type, '') != ''",
        )?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn count_process_for_type_name(&self, type_name: &str) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*)
             FROM process p
             JOIN types t ON t._id = p._id_types
             WHERE LOWER(TRIM(t.type)) = LOWER(TRIM(?1))",
            params![type_name],
            |row| row.get(0),
        )?)
    }

    pub fn rename_types_by_name(&self, old_name: &str, new_name: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE types SET type = ?1 WHERE LOWER(TRIM(type)) = LOWER(TRIM(?2))",
            params![new_name, old_name],
        )?;
        Ok(())
    }

    pub fn delete_types_by_name(&self, type_name: &str) -> Result<()> {
        self.conn.execute(
            "DELETE FROM types WHERE LOWER(TRIM(type)) = LOWER(TRIM(?1))",
            params![type_name],
        )?;
        Ok(())
    }

    pub fn set_favorite(&self, name: &str, favorite: bool) -> Result<()> {
        self.conn.execute(
            "UPDATE exercises SET is_favorite = ?1 WHERE name = ?2",
            params![i64::from(favorite), name],
        )?;
        Ok(())
    }

    pub fn exercise_by_name(&self, name: &str) -> Result<Option<Exercise>> {
        Ok(self.exercises()?.into_iter().find(|item| {
            item.name.eq_ignore_ascii_case(name) || item.name_local.eq_ignore_ascii_case(name)
        }))
    }

    pub fn type_id(&self, exercise_id: i64, type_name: &str) -> Result<i64> {
        if type_name.trim().is_empty() {
            return Ok(-1);
        }
        Ok(self
            .conn
            .query_row(
                "SELECT _id FROM types WHERE _id_exercises = ?1 AND (type = ?2 OR IFNULL(name_local, '') = ?2)",
                params![exercise_id, type_name],
                |row| row.get(0),
            )
            .optional()?
            .unwrap_or(-1))
    }

    pub fn recent_sets(&self, limit: i64) -> Result<Vec<ProcessRow>> {
        self.process_page(None, None, "", None, None, limit)
    }

    pub fn add_workout_item(
        &self,
        workout_id: i64,
        exercise: &Exercise,
        type_id: i64,
        type_name: &str,
        value: &str,
        sort_order: i64,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO workout_items
             (workout_id, _id_exercises, _id_types, exercise_name, type_name, target_value, sort_order, is_done, process_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, NULL)",
            params![
                workout_id,
                exercise.id,
                type_id,
                exercise.name,
                type_name,
                value,
                sort_order
            ],
        )?;
        Ok(())
    }

    pub fn mark_workout_item(
        &self,
        item_id: i64,
        process_id: Option<i64>,
        done: bool,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE workout_items SET is_done = ?1, process_id = ?2 WHERE _id = ?3",
            params![i64::from(done), process_id, item_id],
        )?;
        Ok(())
    }

    pub fn last_process_for(&self, exercise_id: i64) -> Result<Option<(i64, String)>> {
        Ok(self
            .conn
            .query_row(
                "SELECT _id_types, value FROM process WHERE _id_exercises = ?1 ORDER BY date DESC, _id DESC LIMIT 1",
                params![exercise_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?)
    }

    pub fn save_workout(
        &self,
        name: &str,
        gender: &str,
        duration_min: i64,
        date: &str,
    ) -> Result<i64> {
        self.save_empty_workout(name, gender, duration_min, date)
    }

    pub fn sync_dumbbell_types(&self) -> Result<usize> {
        let Some(template_id) = self.template_exercise_id()? else {
            return Ok(0);
        };
        let template = self.types_for(template_id)?;
        if template.is_empty() {
            return Ok(0);
        }
        let template_names: Vec<String> = template
            .iter()
            .map(|item| item.name.trim().to_lowercase())
            .collect();
        let mut added = 0usize;
        for exercise in self.exercises()? {
            if exercise.name.eq_ignore_ascii_case(DUMBBELL_TEMPLATE) {
                continue;
            }
            let existing = self.types_for(exercise.id)?;
            let existing_names: Vec<String> = existing
                .iter()
                .map(|item| item.name.trim().to_lowercase())
                .collect();
            if !existing_names
                .iter()
                .any(|name| template_names.iter().any(|weight| weight == name))
            {
                continue;
            }
            for spec in &template {
                if existing_names
                    .iter()
                    .any(|name| name == &spec.name.trim().to_lowercase())
                {
                    continue;
                }
                self.add_type_spec(
                    exercise.id,
                    &spec.name,
                    spec.calories_modifier,
                    &spec.name_local,
                )?;
                added += 1;
            }
        }
        Ok(added)
    }
}

fn map_type(row: &rusqlite::Row<'_>) -> rusqlite::Result<ExerciseType> {
    Ok(ExerciseType {
        id: row.get(0)?,
        exercise_id: row.get(1)?,
        exercise_name: row.get(2)?,
        name: row.get(3)?,
        calories_modifier: row.get(4)?,
        name_local: row.get(5)?,
    })
}

fn map_process(row: &rusqlite::Row<'_>) -> rusqlite::Result<ProcessRow> {
    Ok(ProcessRow {
        id: row.get(0)?,
        exercise_id: row.get(1)?,
        type_id: row.get(2)?,
        exercise_name: row.get(3)?,
        type_name: row.get(4)?,
        value: row.get::<_, String>(5).unwrap_or_default(),
        unit: unit_or_times(row.get(6)?),
        date: row.get::<_, String>(7).unwrap_or_default(),
    })
}

fn map_stat(row: &rusqlite::Row<'_>) -> rusqlite::Result<StatRecord> {
    Ok(StatRecord {
        exercise_name: row.get(0)?,
        type_name: row.get(1)?,
        value: row.get(2)?,
        unit: unit_or_times(row.get(3)?),
        date: row.get(4)?,
    })
}

fn days_between(from: &str, to: &str) -> Option<i64> {
    let parse = |text: &str| -> Option<(i32, u32, u32)> {
        let day = text.get(..10)?;
        let mut parts = day.split('-');
        Some((
            parts.next()?.parse().ok()?,
            parts.next()?.parse().ok()?,
            parts.next()?.parse().ok()?,
        ))
    };
    let a = parse(from)?;
    let b = parse(to)?;
    Some(civil_days(b.0, b.1, b.2) - civil_days(a.0, a.1, a.2))
}

fn civil_days(year: i32, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = (y - era * 400) as u32;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    i64::from(era) * 146097 + i64::from(doe) - 719468
}
