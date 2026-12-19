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

/// Catalog row shown in the Food items list.
#[derive(Clone, Debug)]
pub struct FoodItem {
    pub id: i64,
    pub name: String,
    pub name_en: Option<String>,
    pub is_drink: bool,
    pub calories_per_100g: Option<f64>,
    pub default_portion_weight: Option<f64>,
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
}

/// Daily calorie total for the statistics table.
#[derive(Clone, Debug)]
pub struct DayCalories {
    pub date: String,
    pub calories: f64,
}

/// Open food database.
pub struct FoodDb {
    conn: Connection,
    pub path: PathBuf,
}

/// Resolve `sqlite_food` from `config/config.json`, with a project fallback.
pub fn resolve_food_db_path(project_root: &Path) -> PathBuf {
    let config_path = project_root.join("config").join("config.json");
    if let Ok(text) = std::fs::read_to_string(&config_path) {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(path) = value.get("sqlite_food").and_then(|v| v.as_str()) {
                let configured = PathBuf::from(path);
                if configured.is_file() {
                    return configured;
                }
            }
        }
    }
    project_root.join("databases").join("food.db")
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
            return Ok(Self { conn, path });
        }
        let conn =
            Connection::open(&path).with_context(|| format!("open food db {}", path.display()))?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        Ok(Self { conn, path })
    }

    pub fn food_items(&self) -> Result<Vec<FoodItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT _id, name, name_en, is_drink, calories_per_100g, default_portion_weight
             FROM food_items ORDER BY name",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(FoodItem {
                id: row.get(0)?,
                name: row.get(1)?,
                name_en: row.get(2)?,
                is_drink: row.get::<_, i64>(3)? != 0,
                calories_per_100g: row.get(4)?,
                default_portion_weight: row.get(5)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn food_item_by_name(&self, name: &str) -> Result<Option<FoodItem>> {
        self.conn
            .query_row(
                "SELECT _id, name, name_en, is_drink, calories_per_100g, default_portion_weight
                 FROM food_items WHERE name = ?1",
                params![name],
                |row| {
                    Ok(FoodItem {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        name_en: row.get(2)?,
                        is_drink: row.get::<_, i64>(3)? != 0,
                        calories_per_100g: row.get(4)?,
                        default_portion_weight: row.get(5)?,
                    })
                },
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn recent_log(&self, limit: Option<i64>) -> Result<Vec<FoodLogRow>> {
        let sql = if limit.is_some() {
            "SELECT _id, date, weight, calories_per_100g, name, name_en, is_drink
             FROM food_log ORDER BY date DESC, _id DESC LIMIT ?1"
        } else {
            "SELECT _id, date, weight, calories_per_100g, name, name_en, is_drink
             FROM food_log ORDER BY date DESC, _id DESC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let map = |row: &rusqlite::Row<'_>| {
            Ok(FoodLogRow {
                id: row.get(0)?,
                date: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                weight: row.get(2)?,
                calories_per_100g: row.get(3)?,
                name: row.get::<_, Option<String>>(4)?.unwrap_or_default(),
                name_en: row.get(5)?,
                is_drink: row.get::<_, i64>(6)? != 0,
            })
        };
        let rows = if let Some(limit) = limit {
            stmt.query_map(params![limit], map)?
                .collect::<rusqlite::Result<Vec<_>>>()?
        } else {
            stmt.query_map([], map)?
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
        let sql = format!("SELECT SUM({ROW_CALORIES}) FROM food_log WHERE date = ?1");
        let value: Option<f64> = self.conn.query_row(&sql, params![day], |row| row.get(0))?;
        Ok(value.unwrap_or(0.0))
    }

    pub fn drinks_on(&self, day: &str) -> Result<i64> {
        let value: Option<f64> = self.conn.query_row(
            "SELECT SUM(weight) FROM food_log
             WHERE date = ?1 AND is_drink = 1 AND weight IS NOT NULL",
            params![day],
            |row| row.get(0),
        )?;
        Ok(value.unwrap_or(0.0).round() as i64)
    }

    pub fn calories_between(&self, from: &str, to: &str) -> Result<Vec<DayCalories>> {
        let sql = format!(
            "SELECT date, SUM({ROW_CALORIES}) FROM food_log
             WHERE date BETWEEN ?1 AND ?2
             GROUP BY date ORDER BY date DESC"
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

    pub fn earliest_date(&self) -> Result<Option<String>> {
        let value: Option<String> =
            self.conn
                .query_row("SELECT MIN(date) FROM food_log", [], |row| row.get(0))?;
        Ok(value.filter(|text| !text.is_empty()))
    }

    pub fn recipes(&self) -> Result<Vec<(i64, String, Option<f64>)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT _id, name, calories_per_100g FROM recipes ORDER BY name")?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
}
