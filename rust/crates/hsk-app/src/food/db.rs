//! SQLite access for the Food tracker — same `food.db` as the Python app.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension};

const ROW_CALORIES: &str = "
    CASE
        WHEN calories_per_100g IS NOT NULL AND calories_per_100g > 0
             AND weight IS NOT NULL AND weight > 0
        THEN (calories_per_100g * weight) / 100
        ELSE 0
    END
";

const DAY: &str = "substr(date, 1, 10)";

const ITEM_COLS: &str =
    "_id, name, name_en, is_drink, calories_per_100g, default_portion_weight, default_portion_calories, icon_lucide";

/// Catalog row shown in the Food items list.
#[derive(Clone, Debug)]
pub struct FoodItem {
    pub id: i64,
    pub name: String,
    pub name_en: Option<String>,
    pub is_drink: bool,
    pub calories_per_100g: Option<f64>,
    pub default_portion_weight: Option<f64>,
    pub default_portion_calories: Option<f64>,
    pub icon_lucide: Option<String>,
}

/// One recipe ingredient row.
#[derive(Clone, Debug)]
pub struct RecipeIngredient {
    pub name: String,
    pub name_en: Option<String>,
    pub weight: f64,
    pub calories_per_100g: Option<f64>,
    pub is_drink: bool,
}

/// One food log row.
#[derive(Clone, Debug)]
pub struct FoodLogRow {
    pub id: i64,
    pub date: String,
    pub weight: Option<f64>,
    pub calories_per_100g: Option<f64>,
    pub name: String,
    pub name_en: Option<String>,
    pub is_drink: bool,
}

impl FoodLogRow {
    pub fn kcal(&self) -> f64 {
        match (self.calories_per_100g, self.weight) {
            (Some(kcal), Some(weight)) if kcal > 0.0 && weight > 0.0 => kcal * weight / 100.0,
            _ => 0.0,
        }
    }

    pub fn day(&self) -> &str {
        self.date.get(..10).unwrap_or(self.date.as_str())
    }
}

/// Daily calorie total for the charts table.
#[derive(Clone, Debug)]
pub struct DayCalories {
    pub date: String,
    pub calories: f64,
}

/// One `(date, value)` point for charts.
#[derive(Clone, Debug)]
pub struct DayValue {
    pub date: String,
    pub value: f64,
}

/// Saved AI macros analysis for one day.
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct DayMacros {
    pub date: String,
    pub protein_g: f64,
    pub fat_g: f64,
    pub carb_g: f64,
    pub kcal: f64,
    pub norm_protein_g: f64,
    pub norm_fat_g: f64,
    pub norm_carb_g: f64,
    pub norm_kcal: f64,
    pub fiber_g: Option<f64>,
    pub norm_fiber_g: Option<f64>,
    pub verdict: String,
    pub notes: String,
    pub verdict_en: String,
    pub notes_en: String,
    pub input_hash: String,
}

/// Saved AI macros summary for a date range.
#[derive(Clone, Debug)]
pub struct RangeMacros {
    #[allow(dead_code)]
    pub date_from: String,
    #[allow(dead_code)]
    pub date_to: String,
    pub verdict: String,
    pub notes: String,
    pub verdict_en: String,
    pub notes_en: String,
    pub input_hash: String,
}

/// Configured kcal bands from `food_calorie_thresholds`.
#[derive(Clone, Copy, Debug)]
pub struct CalorieThresholds {
    pub low: f64,
    pub medium_low: f64,
    pub medium_high: f64,
}

impl Default for CalorieThresholds {
    fn default() -> Self {
        Self {
            low: 1800.0,
            medium_low: 2100.0,
            medium_high: 2500.0,
        }
    }
}

/// Open food database.
pub struct FoodDb {
    conn: Connection,
    pub path: PathBuf,
}

/// Resolve `sqlite_food` from `config/config.json`, with a project fallback.
pub fn resolve_food_db_path(project_root: &Path) -> PathBuf {
    if let Some(value) = crate::config::load_app_config(project_root) {
        if let Some(path) = value.get("sqlite_food").and_then(|v| v.as_str()) {
            let configured = PathBuf::from(path);
            if configured.is_file() {
                return configured;
            }
        }
    }
    project_root.join("databases").join("food.db")
}

/// Load calorie bands from `config/config.json`.
pub fn resolve_calorie_thresholds(project_root: &Path) -> CalorieThresholds {
    let Some(value) = crate::config::load_app_config(project_root) else {
        return CalorieThresholds::default();
    };
    let raw = value.get("food_calorie_thresholds");
    let read = |key: &str, fallback: f64| {
        raw.and_then(|obj| obj.get(key))
            .and_then(|v| v.as_f64())
            .filter(|n| *n > 0.0)
            .unwrap_or(fallback)
    };
    let defaults = CalorieThresholds::default();
    CalorieThresholds {
        low: read("low", defaults.low),
        medium_low: read("medium_low", defaults.medium_low),
        medium_high: read("medium_high", defaults.medium_high),
    }
}

fn map_item(row: &rusqlite::Row<'_>) -> rusqlite::Result<FoodItem> {
    Ok(FoodItem {
        id: row.get(0)?,
        name: row.get(1)?,
        name_en: row.get(2)?,
        is_drink: row.get::<_, i64>(3)? != 0,
        calories_per_100g: row.get(4)?,
        default_portion_weight: row.get(5)?,
        default_portion_calories: row.get(6)?,
        icon_lucide: row.get(7)?,
    })
}

fn map_day_macros(row: &rusqlite::Row<'_>) -> rusqlite::Result<DayMacros> {
    Ok(DayMacros {
        date: row.get::<_, Option<String>>(0)?.unwrap_or_default(),
        protein_g: row.get::<_, Option<f64>>(1)?.unwrap_or(0.0),
        fat_g: row.get::<_, Option<f64>>(2)?.unwrap_or(0.0),
        carb_g: row.get::<_, Option<f64>>(3)?.unwrap_or(0.0),
        kcal: row.get::<_, Option<f64>>(4)?.unwrap_or(0.0),
        norm_protein_g: row.get::<_, Option<f64>>(5)?.unwrap_or(0.0),
        norm_fat_g: row.get::<_, Option<f64>>(6)?.unwrap_or(0.0),
        norm_carb_g: row.get::<_, Option<f64>>(7)?.unwrap_or(0.0),
        norm_kcal: row.get::<_, Option<f64>>(8)?.unwrap_or(0.0),
        fiber_g: row.get(9)?,
        norm_fiber_g: row.get(10)?,
        verdict: row.get::<_, Option<String>>(11)?.unwrap_or_default(),
        notes: row.get::<_, Option<String>>(12)?.unwrap_or_default(),
        verdict_en: row.get::<_, Option<String>>(13)?.unwrap_or_default(),
        notes_en: row.get::<_, Option<String>>(14)?.unwrap_or_default(),
        input_hash: row.get::<_, Option<String>>(15)?.unwrap_or_default(),
    })
}

fn map_log(row: &rusqlite::Row<'_>) -> rusqlite::Result<FoodLogRow> {
    Ok(FoodLogRow {
        id: row.get(0)?,
        date: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
        weight: row.get(2)?,
        calories_per_100g: row.get(3)?,
        name: row.get::<_, Option<String>>(4)?.unwrap_or_default(),
        name_en: row.get(5)?,
        is_drink: row.get::<_, i64>(6)? != 0,
    })
}

impl FoodDb {
    /// Open `path`, creating the schema from `recover.sql` when the file is missing.
    pub fn open(path: PathBuf, project_root: &Path) -> Result<Self> {
        if !path.is_file() {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let recover = project_root.join("src/harrix_swiss_knife/apps/food/recover.sql");
            let conn = Connection::open(&path)
                .with_context(|| format!("create food db {}", path.display()))?;
            if recover.is_file() {
                let sql = std::fs::read_to_string(&recover)?;
                conn.execute_batch(&sql)?;
            }
            let db = Self { conn, path };
            db.ensure_macros_schema()?;
            return Ok(db);
        }
        let conn =
            Connection::open(&path).with_context(|| format!("open food db {}", path.display()))?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let db = Self { conn, path };
        db.ensure_macros_schema()?;
        Ok(db)
    }

    fn table_columns(&self, table: &str) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(&format!("PRAGMA table_info({table})"))?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    fn ensure_macros_schema(&self) -> Result<()> {
        let cols = self.table_columns("food_day_nutrition_analysis")?;
        if !cols.is_empty() {
            if !cols.iter().any(|col| col == "fiber_g") {
                self.conn.execute(
                    "ALTER TABLE food_day_nutrition_analysis ADD COLUMN fiber_g REAL",
                    [],
                )?;
            }
            if !cols.iter().any(|col| col == "norm_fiber_g") {
                self.conn.execute(
                    "ALTER TABLE food_day_nutrition_analysis ADD COLUMN norm_fiber_g REAL",
                    [],
                )?;
            }
            if !cols.iter().any(|col| col == "verdict_en") {
                self.conn.execute(
                    "ALTER TABLE food_day_nutrition_analysis ADD COLUMN verdict_en TEXT NOT NULL DEFAULT ''",
                    [],
                )?;
            }
            if !cols.iter().any(|col| col == "notes_en") {
                self.conn.execute(
                    "ALTER TABLE food_day_nutrition_analysis ADD COLUMN notes_en TEXT NOT NULL DEFAULT ''",
                    [],
                )?;
            }
        }
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS food_range_nutrition_analysis (
                date_from TEXT NOT NULL,
                date_to TEXT NOT NULL,
                verdict TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT '',
                verdict_en TEXT NOT NULL DEFAULT '',
                notes_en TEXT NOT NULL DEFAULT '',
                input_hash TEXT NOT NULL,
                analyzed_at TEXT NOT NULL,
                prompt_key TEXT NOT NULL DEFAULT 'food_range_macros',
                PRIMARY KEY (date_from, date_to)
            )",
        )?;
        Ok(())
    }

    pub fn food_items(&self) -> Result<Vec<FoodItem>> {
        let sql = format!("SELECT {ITEM_COLS} FROM food_items ORDER BY name");
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([], map_item)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn food_item_by_name(&self, name: &str) -> Result<Option<FoodItem>> {
        let sql = format!("SELECT {ITEM_COLS} FROM food_items WHERE name = ?1");
        self.conn
            .query_row(&sql, params![name], map_item)
            .optional()
            .map_err(Into::into)
    }

    /// Log rows matching the toolbar filter, newest first.
    ///
    /// `limit` of `None` returns every matching row. Name search stays in the
    /// caller because SQLite `LOWER()` is ASCII-only.
    pub fn filtered_log(
        &self,
        is_drink: Option<bool>,
        date_from: Option<&str>,
        date_to: Option<&str>,
        limit: Option<i64>,
    ) -> Result<Vec<FoodLogRow>> {
        let sql = format!(
            "SELECT _id, date, weight, calories_per_100g, name, name_en, is_drink
             FROM food_log
             WHERE (?1 IS NULL OR IFNULL(is_drink, 0) = ?1)
               AND (?2 IS NULL OR {DAY} >= ?2)
               AND (?3 IS NULL OR {DAY} <= ?3)
             ORDER BY {DAY} DESC, _id DESC
             LIMIT ?4"
        );
        let drink = is_drink.map(|value| if value { 1_i64 } else { 0 });
        let cap = limit.unwrap_or(-1);
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![drink, date_from, date_to, cap], map_log)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn recent_log(&self, limit: Option<i64>) -> Result<Vec<FoodLogRow>> {
        let sql = if limit.is_some() {
            format!(
                "SELECT _id, date, weight, calories_per_100g, name, name_en, is_drink
                 FROM food_log ORDER BY {DAY} DESC, _id DESC LIMIT ?1"
            )
        } else {
            format!(
                "SELECT _id, date, weight, calories_per_100g, name, name_en, is_drink
                 FROM food_log ORDER BY {DAY} DESC, _id DESC"
            )
        };
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = if let Some(limit) = limit {
            stmt.query_map(params![limit], map_log)?
                .collect::<rusqlite::Result<Vec<_>>>()?
        } else {
            stmt.query_map([], map_log)?
                .collect::<rusqlite::Result<Vec<_>>>()?
        };
        Ok(rows)
    }

    pub fn add_log(
        &self,
        date: &str,
        name: &str,
        name_en: Option<&str>,
        weight: f64,
        calories_per_100g: f64,
        is_drink: bool,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO food_log (date, weight, calories_per_100g, name, name_en, is_drink)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                date,
                weight,
                calories_per_100g,
                name,
                name_en,
                i64::from(is_drink)
            ],
        )?;
        Ok(())
    }

    pub fn delete_log(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM food_log WHERE _id = ?1", params![id])?;
        Ok(())
    }

    pub fn add_item(
        &self,
        name: &str,
        is_drink: bool,
        calories_per_100g: Option<f64>,
        default_portion_weight: Option<f64>,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO food_items (name, is_drink, calories_per_100g, default_portion_weight)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                name,
                i64::from(is_drink),
                calories_per_100g,
                default_portion_weight
            ],
        )?;
        Ok(())
    }

    pub fn calories_on(&self, day: &str) -> Result<f64> {
        let sql = format!("SELECT SUM({ROW_CALORIES}) FROM food_log WHERE {DAY} = ?1");
        let value: Option<f64> = self.conn.query_row(&sql, params![day], |row| row.get(0))?;
        Ok(value.unwrap_or(0.0))
    }

    pub fn drinks_on(&self, day: &str) -> Result<i64> {
        let sql = format!(
            "SELECT SUM(weight) FROM food_log
             WHERE {DAY} = ?1 AND is_drink = 1 AND weight IS NOT NULL"
        );
        let value: Option<f64> = self.conn.query_row(&sql, params![day], |row| row.get(0))?;
        Ok(value.unwrap_or(0.0).round() as i64)
    }

    pub fn calories_between(&self, from: &str, to: &str) -> Result<Vec<DayCalories>> {
        let sql = format!(
            "SELECT {DAY}, SUM({ROW_CALORIES}) FROM food_log
             WHERE {DAY} BETWEEN ?1 AND ?2
             GROUP BY {DAY} ORDER BY {DAY} DESC"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![from, to], |row| {
            Ok(DayCalories {
                date: row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                calories: row.get::<_, Option<f64>>(1)?.unwrap_or(0.0),
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn food_weight_between(&self, from: &str, to: &str) -> Result<Vec<DayValue>> {
        self.weight_between(from, to, false)
    }

    pub fn drinks_weight_between(&self, from: &str, to: &str) -> Result<Vec<DayValue>> {
        self.weight_between(from, to, true)
    }

    fn weight_between(&self, from: &str, to: &str, drinks: bool) -> Result<Vec<DayValue>> {
        let drink_flag = i64::from(drinks);
        let sql = format!(
            "SELECT {DAY}, SUM(weight) FROM food_log
             WHERE {DAY} BETWEEN ?1 AND ?2
               AND is_drink = ?3 AND weight IS NOT NULL AND weight > 0
             GROUP BY {DAY} ORDER BY {DAY} ASC"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![from, to, drink_flag], |row| {
            Ok(DayValue {
                date: row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                value: row.get::<_, Option<f64>>(1)?.unwrap_or(0.0),
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn macros_between(&self, from: &str, to: &str) -> Result<Vec<DayMacros>> {
        let mut stmt = self.conn.prepare(
            "SELECT date, protein_g, fat_g, carb_g, kcal,
                    norm_protein_g, norm_fat_g, norm_carb_g, norm_kcal,
                    fiber_g, norm_fiber_g, verdict, notes, verdict_en, notes_en, input_hash
             FROM food_day_nutrition_analysis
             WHERE date BETWEEN ?1 AND ?2
             ORDER BY date ASC",
        )?;
        let rows = stmt.query_map(params![from, to], map_day_macros)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Saved macros analysis for one day.
    pub fn day_macros(&self, date: &str) -> Result<Option<DayMacros>> {
        Ok(self
            .conn
            .query_row(
                "SELECT date, protein_g, fat_g, carb_g, kcal,
                        norm_protein_g, norm_fat_g, norm_carb_g, norm_kcal,
                        fiber_g, norm_fiber_g, verdict, notes, verdict_en, notes_en, input_hash
                 FROM food_day_nutrition_analysis WHERE date = ?1",
                params![date],
                map_day_macros,
            )
            .optional()?)
    }

    pub fn earliest_date(&self) -> Result<Option<String>> {
        let sql = format!("SELECT MIN({DAY}) FROM food_log");
        let value: Option<String> = self.conn.query_row(&sql, [], |row| row.get(0))?;
        Ok(value.filter(|text| !text.is_empty()))
    }

    pub fn recipes(&self) -> Result<Vec<(i64, String, Option<f64>)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT _id, name, calories_per_100g FROM recipes ORDER BY name")?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn update_log(
        &self,
        id: i64,
        date: &str,
        name: &str,
        weight: f64,
        calories_per_100g: f64,
        is_drink: bool,
    ) -> Result<()> {
        // A changed name makes the stored English text stale; the same words keep it.
        let stored: Option<String> = self
            .conn
            .query_row(
                "SELECT name FROM food_log WHERE _id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()?;
        let name_changed = stored
            .as_deref()
            .is_some_and(|old| old.trim().to_lowercase() != name.trim().to_lowercase());
        let clear_en = if name_changed { ", name_en = NULL" } else { "" };
        self.conn.execute(
            &format!(
                "UPDATE food_log
                 SET date = ?1, name = ?2, weight = ?3, calories_per_100g = ?4, is_drink = ?5{clear_en}
                 WHERE _id = ?6"
            ),
            params![date, name, weight, calories_per_100g, i64::from(is_drink), id],
        )?;
        Ok(())
    }

    pub fn update_item(
        &self,
        id: i64,
        name: &str,
        name_en: Option<&str>,
        is_drink: bool,
        calories_per_100g: Option<f64>,
        default_portion_weight: Option<f64>,
        default_portion_calories: Option<f64>,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE food_items
             SET name = ?1, name_en = ?2, is_drink = ?3, calories_per_100g = ?4,
                 default_portion_weight = ?5, default_portion_calories = ?6
             WHERE _id = ?7",
            params![
                name,
                name_en,
                i64::from(is_drink),
                calories_per_100g,
                default_portion_weight,
                default_portion_calories,
                id
            ],
        )?;
        Ok(())
    }

    pub fn problematic_log(&self) -> Result<Vec<FoodLogRow>> {
        let sql = "SELECT _id, date, IFNULL(weight, 0), IFNULL(calories_per_100g, 0),
                          IFNULL(name, ''), name_en, IFNULL(is_drink, 0)
                   FROM food_log
                   WHERE weight IS NULL OR weight = 0
                      OR (IFNULL(is_drink, 0) = 0 AND (calories_per_100g IS NULL OR calories_per_100g = 0))
                   ORDER BY date DESC, _id DESC";
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map([], map_log)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    #[allow(dead_code)]
    pub fn log_for_day(&self, day: &str) -> Result<Vec<FoodLogRow>> {
        let sql = format!(
            "SELECT _id, date, IFNULL(weight, 0), IFNULL(calories_per_100g, 0),
                    IFNULL(name, ''), name_en, IFNULL(is_drink, 0)
             FROM food_log WHERE {DAY} = ?1 ORDER BY _id"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![day], map_log)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn names_missing_en(&self, limit: i64) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT name FROM food_log
             WHERE name IS NOT NULL AND TRIM(name) != ''
               AND (name_en IS NULL OR TRIM(name_en) = '')
             GROUP BY name
             ORDER BY MAX(_id) DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| row.get(0))?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn set_name_en(&self, name: &str, english: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE food_log SET name_en = ?1
             WHERE name = ?2 AND (name_en IS NULL OR TRIM(name_en) = '')",
            params![english, name],
        )?;
        Ok(())
    }

    pub fn save_day_macros(
        &self,
        date: &str,
        parsed: &super::day_macros::DayMacrosResult,
        input_hash: &str,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO food_day_nutrition_analysis
             (date, protein_g, fat_g, carb_g, kcal, norm_protein_g, norm_fat_g, norm_carb_g, norm_kcal,
              fiber_g, norm_fiber_g, verdict, notes, verdict_en, notes_en, input_hash, analyzed_at, prompt_key)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, datetime('now'), 'food_day_macros')
             ON CONFLICT(date) DO UPDATE SET
               protein_g = excluded.protein_g, fat_g = excluded.fat_g, carb_g = excluded.carb_g,
               kcal = excluded.kcal, norm_protein_g = excluded.norm_protein_g,
               norm_fat_g = excluded.norm_fat_g, norm_carb_g = excluded.norm_carb_g,
               norm_kcal = excluded.norm_kcal, fiber_g = excluded.fiber_g, norm_fiber_g = excluded.norm_fiber_g,
               verdict = excluded.verdict, notes = excluded.notes, verdict_en = excluded.verdict_en,
               notes_en = excluded.notes_en, input_hash = excluded.input_hash,
               analyzed_at = excluded.analyzed_at, prompt_key = excluded.prompt_key",
            params![
                date,
                parsed.protein_g,
                parsed.fat_g,
                parsed.carb_g,
                parsed.kcal,
                parsed.norm_protein_g,
                parsed.norm_fat_g,
                parsed.norm_carb_g,
                parsed.norm_kcal,
                parsed.fiber_g,
                parsed.norm_fiber_g,
                parsed.verdict,
                parsed.notes,
                parsed.verdict_en,
                parsed.notes_en,
                input_hash
            ],
        )?;
        Ok(())
    }

    /// Log lines for hashing and the AI day menu, matching Python `get_food_day_log_lines`.
    pub fn day_log_lines(&self, day: &str) -> Result<Vec<super::day_macros::DayLogLine>> {
        let mut stmt = self.conn.prepare(
            "SELECT IFNULL(name, ''), IFNULL(name_en, ''), weight, calories_per_100g, IFNULL(is_drink, 0)
             FROM food_log WHERE date = ?1 ORDER BY _id ASC",
        )?;
        let rows = stmt.query_map(params![day], |row| {
            Ok(super::day_macros::DayLogLine {
                name: row.get(0)?,
                name_en: row.get(1)?,
                weight: row.get(2)?,
                calories_per_100g: row.get(3)?,
                is_drink: row.get::<_, i64>(4)? != 0,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Distinct food-log dates in an inclusive range, ascending.
    pub fn dates_with_log_between(&self, from: &str, to: &str) -> Result<Vec<String>> {
        let sql = format!(
            "SELECT DISTINCT {DAY} FROM food_log
             WHERE {DAY} BETWEEN ?1 AND ?2
             ORDER BY {DAY} ASC"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![from, to], |row| row.get::<_, Option<String>>(0))?;
        Ok(rows
            .filter_map(|row| row.ok().flatten())
            .filter(|day| !day.is_empty())
            .collect())
    }

    pub fn range_macros(&self, from: &str, to: &str) -> Result<Option<RangeMacros>> {
        Ok(self
            .conn
            .query_row(
                "SELECT date_from, date_to, verdict, notes, verdict_en, notes_en, input_hash
                 FROM food_range_nutrition_analysis
                 WHERE date_from = ?1 AND date_to = ?2",
                params![from, to],
                |row| {
                    Ok(RangeMacros {
                        date_from: row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                        date_to: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                        verdict: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                        notes: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
                        verdict_en: row.get::<_, Option<String>>(4)?.unwrap_or_default(),
                        notes_en: row.get::<_, Option<String>>(5)?.unwrap_or_default(),
                        input_hash: row.get::<_, Option<String>>(6)?.unwrap_or_default(),
                    })
                },
            )
            .optional()?)
    }

    pub fn save_range_macros(
        &self,
        from: &str,
        to: &str,
        parsed: &super::day_macros::RangeMacrosResult,
        input_hash: &str,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO food_range_nutrition_analysis
             (date_from, date_to, verdict, notes, verdict_en, notes_en, input_hash, analyzed_at, prompt_key)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, datetime('now'), 'food_range_macros')
             ON CONFLICT(date_from, date_to) DO UPDATE SET
               verdict = excluded.verdict, notes = excluded.notes, verdict_en = excluded.verdict_en,
               notes_en = excluded.notes_en, input_hash = excluded.input_hash,
               analyzed_at = excluded.analyzed_at, prompt_key = excluded.prompt_key",
            params![
                from,
                to,
                parsed.verdict,
                parsed.notes,
                parsed.verdict_en,
                parsed.notes_en,
                input_hash
            ],
        )?;
        Ok(())
    }

    pub fn set_log_weight(&self, id: i64, weight: f64) -> Result<()> {
        self.conn.execute(
            "UPDATE food_log SET weight = ?1 WHERE _id = ?2",
            params![weight, id],
        )?;
        Ok(())
    }

    pub fn set_log_date(&self, id: i64, date: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE food_log SET date = ?1 WHERE _id = ?2",
            params![date, id],
        )?;
        Ok(())
    }

    pub fn set_log_calories(&self, id: i64, calories_per_100g: f64) -> Result<()> {
        self.conn.execute(
            "UPDATE food_log SET calories_per_100g = ?1 WHERE _id = ?2",
            params![calories_per_100g, id],
        )?;
        Ok(())
    }

    pub fn delete_item(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM food_items WHERE _id = ?1", params![id])?;
        Ok(())
    }

    pub fn recipe_ingredients(&self, recipe_id: i64) -> Result<Vec<RecipeIngredient>> {
        let mut stmt = self.conn.prepare(
            "SELECT name, name_en, IFNULL(weight, 0), calories_per_100g, IFNULL(is_drink, 0)
             FROM recipe_ingredients WHERE recipe_id = ?1 ORDER BY sort_order, _id",
        )?;
        let rows = stmt.query_map(params![recipe_id], |row| {
            Ok(RecipeIngredient {
                name: row.get(0)?,
                name_en: row.get(1)?,
                weight: row.get(2)?,
                calories_per_100g: row.get(3)?,
                is_drink: row.get::<_, i64>(4)? != 0,
            })
        })?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    /// Replace a recipe's ingredients and refresh its weight and kcal/100 g.
    pub fn replace_recipe_ingredients(
        &self,
        recipe_id: i64,
        ingredients: &[RecipeIngredient],
    ) -> Result<()> {
        let total_weight: f64 = ingredients.iter().map(|row| row.weight).sum();
        let kcal: f64 = ingredients
            .iter()
            .map(|row| row.weight * row.calories_per_100g.unwrap_or(0.0) / 100.0)
            .sum();
        let per_100 = if total_weight > 0.0 {
            Some(kcal * 100.0 / total_weight)
        } else {
            None
        };
        self.conn.execute(
            "DELETE FROM recipe_ingredients WHERE recipe_id = ?1",
            params![recipe_id],
        )?;
        for (index, ingredient) in ingredients.iter().enumerate() {
            self.conn.execute(
                "INSERT INTO recipe_ingredients
                 (recipe_id, name, name_en, weight, calories_per_100g, is_drink, sort_order)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    recipe_id,
                    ingredient.name,
                    ingredient.name_en,
                    ingredient.weight,
                    ingredient.calories_per_100g.unwrap_or(0.0),
                    i64::from(ingredient.is_drink),
                    index as i64
                ],
            )?;
        }
        self.conn.execute(
            "UPDATE recipes SET calories_per_100g = ?1, total_weight = ?2 WHERE _id = ?3",
            params![per_100, total_weight, recipe_id],
        )?;
        Ok(())
    }

    pub fn save_recipe(
        &self,
        name: &str,
        is_drink: bool,
        ingredients: &[(String, Option<String>, f64, f64, bool)],
    ) -> Result<i64> {
        let total_weight: f64 = ingredients.iter().map(|row| row.2).sum();
        let kcal: f64 = ingredients.iter().map(|row| row.2 * row.3 / 100.0).sum();
        let per_100 = if total_weight > 0.0 {
            Some(kcal * 100.0 / total_weight)
        } else {
            None
        };
        self.conn.execute(
            "INSERT INTO recipes (name, name_en, is_drink, calories_per_100g, total_weight)
             VALUES (?1, NULL, ?2, ?3, ?4)",
            params![name.trim(), i64::from(is_drink), per_100, total_weight],
        )?;
        let recipe_id = self.conn.last_insert_rowid();
        for (index, (ing_name, name_en, weight, calories, drink)) in ingredients.iter().enumerate()
        {
            self.conn.execute(
                "INSERT INTO recipe_ingredients
                 (recipe_id, name, name_en, weight, calories_per_100g, is_drink, sort_order)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    recipe_id,
                    ing_name,
                    name_en,
                    weight,
                    calories,
                    i64::from(*drink),
                    index as i64
                ],
            )?;
        }
        Ok(recipe_id)
    }

    pub fn rename_recipe(&self, id: i64, name: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE recipes SET name = ?1 WHERE _id = ?2",
            params![name.trim(), id],
        )?;
        Ok(())
    }

    pub fn delete_recipe(&self, id: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM recipe_ingredients WHERE recipe_id = ?1",
            params![id],
        )?;
        self.conn
            .execute("DELETE FROM recipes WHERE _id = ?1", params![id])?;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn day_macros_text(&self, date: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row(
                "SELECT printf('P %.0f / %.0f  F %.0f / %.0f  C %.0f / %.0f  kcal %.0f / %.0f\n%s\n%s',
                        IFNULL(protein_g,0), IFNULL(norm_protein_g,0),
                        IFNULL(fat_g,0), IFNULL(norm_fat_g,0),
                        IFNULL(carb_g,0), IFNULL(norm_carb_g,0),
                        IFNULL(kcal,0), IFNULL(norm_kcal,0),
                        IFNULL(verdict,''), IFNULL(notes,''))
                 FROM food_day_nutrition_analysis WHERE date = ?1",
                params![date],
                |row| row.get(0),
            )
            .optional()?)
    }
}
