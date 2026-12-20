//! Pack and install personal private-data ZIPs.

use std::collections::{BTreeSet, HashMap};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension};
use serde_json::{json, Value};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use super::data;

const ZIP_NAME: &str = "private-data-harrix-swiss-knife.zip";

#[derive(Clone, Default)]
pub struct Selection {
    pub api_keys: bool,
    pub fitness: bool,
    pub finance: bool,
    pub food: bool,
    pub config: bool,
    pub spellcheck: bool,
    pub action_usage: bool,
    pub api_key_files: Vec<String>,
}

pub fn default_zip(root: &Path) -> PathBuf {
    root.join("install").join(ZIP_NAME)
}

pub fn list_secret_keys(root: &Path) -> Vec<String> {
    let dir = root.join("api-keys");
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?.to_string();
            if path.is_file()
                && name.to_ascii_lowercase().ends_with(".txt")
                && !name.ends_with(".example.txt")
            {
                Some(name)
            } else {
                None
            }
        })
        .collect();
    names.sort();
    names
}

pub fn default_selected_keys(names: &[String], config: &Value) -> Vec<String> {
    let raw = config
        .get("ai")
        .and_then(|ai| ai.get("transfer_private_data_default_api_keys"))
        .or_else(|| config.get("transfer_private_data_default_api_keys"));
    let tokens: Vec<String> = raw
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    names
        .iter()
        .filter(|name| tokens.iter().any(|token| key_matches(name, token)))
        .cloned()
        .collect()
}

fn key_matches(filename: &str, token: &str) -> bool {
    let name = filename.trim();
    let raw = token.trim();
    if name.is_empty() || raw.is_empty() {
        return false;
    }
    if name.eq_ignore_ascii_case(raw) {
        return true;
    }
    let stem = name.strip_suffix(".txt").unwrap_or(name);
    let norm_stem = stem.replace('_', "-").to_ascii_lowercase();
    let mut norm_token = raw.to_ascii_lowercase();
    if let Some(stripped) = norm_token.strip_suffix(".txt") {
        norm_token = stripped.to_string();
    }
    let norm_token = norm_token.replace('_', "-");
    if norm_stem == norm_token || norm_stem == format!("{norm_token}-api-key") {
        return true;
    }
    let hyphen = norm_token.replace('.', "-");
    hyphen != norm_token && (norm_stem == hyphen || norm_stem == format!("{hyphen}-api-key"))
}

pub fn inspect_zip(path: &Path) -> Result<Selection, String> {
    let file = std::fs::File::open(path).map_err(|err| err.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|err| err.to_string())?;
    let mut names = Vec::new();
    for i in 0..archive.len() {
        let item = archive.by_index(i).map_err(|err| err.to_string())?;
        names.push(
            item.name()
                .map_err(|err| err.to_string())?
                .replace('\\', "/"),
        );
    }
    Ok(Selection {
        api_keys: names.iter().any(|name| {
            name.starts_with("api-keys/")
                && name.to_ascii_lowercase().ends_with(".txt")
                && name.matches('/').count() == 1
        }),
        fitness: names.iter().any(|name| name == "fitness_catalog.json")
            || names
                .iter()
                .any(|name| name.starts_with("fitness_img/") && !name.ends_with('/')),
        finance: names.iter().any(|name| name == "finance_catalog.json"),
        food: names.iter().any(|name| name == "food_catalog.json"),
        config: names.iter().any(|name| name == "config.json"),
        spellcheck: names.iter().any(|name| name == "spellcheck_user_dict.txt"),
        action_usage: names.iter().any(|name| name == "action_usage.json"),
        api_key_files: names
            .iter()
            .filter_map(|name| name.strip_prefix("api-keys/"))
            .filter(|name| !name.contains('/') && name.to_ascii_lowercase().ends_with(".txt"))
            .map(str::to_string)
            .collect(),
    })
}

pub fn pack(
    root: &Path,
    config: &Value,
    zip_path: &Path,
    selection: &Selection,
) -> Result<String, String> {
    let stage = std::env::temp_dir().join(format!("hsk-private-data-pack-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&stage);
    std::fs::create_dir_all(&stage).map_err(|err| err.to_string())?;
    let mut lines = Vec::new();
    if selection.api_keys {
        let dest = stage.join("api-keys");
        std::fs::create_dir_all(&dest).map_err(|err| err.to_string())?;
        let available = list_secret_keys(root);
        let wanted: Vec<String> = if selection.api_key_files.is_empty() {
            available
        } else {
            selection.api_key_files.clone()
        };
        if wanted.is_empty() {
            return Err("No secret *.txt files found in api-keys.".into());
        }
        for name in &wanted {
            std::fs::copy(root.join("api-keys").join(name), dest.join(name))
                .map_err(|err| err.to_string())?;
        }
        lines.push(format!(
            "Exported {} API key file(s): {}",
            wanted.len(),
            wanted.join(", ")
        ));
    }
    if selection.config {
        let src = root.join("config").join("config.json");
        if !src.is_file() {
            return Err(format!("config.json not found: {}", src.display()));
        }
        std::fs::copy(src, stage.join("config.json")).map_err(|err| err.to_string())?;
        lines.push("Exported `config/config.json`.".into());
    }
    if selection.spellcheck {
        let src = root.join("config").join("spellcheck_user_dict.txt");
        if !src.is_file() {
            return Err(format!(
                "Spellcheck dictionary not found: {}",
                src.display()
            ));
        }
        std::fs::copy(&src, stage.join("spellcheck_user_dict.txt"))
            .map_err(|err| err.to_string())?;
        lines.push(format!(
            "Exported spellcheck dictionary ({} word(s)).",
            load_words(&src).len()
        ));
    }
    if selection.action_usage {
        let src = root.join("config").join("action_usage.json");
        if !src.is_file() {
            return Err(format!("Action usage stats not found: {}", src.display()));
        }
        std::fs::copy(&src, stage.join("action_usage.json")).map_err(|err| err.to_string())?;
        let count = load_usage(&src).len();
        lines.push(format!("Exported action usage stats ({count} action(s))."));
    }
    if selection.fitness {
        let db = configured_db(config, "sqlite_fitness")?;
        let img = db.parent().unwrap_or(root).join("fitness_img");
        let catalog = export_fitness(&db)?;
        let exercises = catalog
            .get("exercises")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let types = exercises
            .iter()
            .map(|item| {
                item.get("types")
                    .and_then(Value::as_array)
                    .map(|list| list.len())
                    .unwrap_or(0)
            })
            .sum::<usize>();
        let names: Vec<String> = exercises
            .iter()
            .filter_map(|item| item.get("name").and_then(Value::as_str).map(str::to_string))
            .collect();
        let mut copied = 0usize;
        if img.is_dir() {
            copy_tree(&img, &stage.join("fitness_img"))?;
            copied = walk_files(&stage.join("fitness_img")).len();
        }
        write_json(&stage.join("fitness_catalog.json"), &catalog)?;
        lines.push(format!("Exported {copied} fitness image file(s)."));
        lines.push(format!(
            "Exported catalog: {} exercise(s), {types} type(s).",
            exercises.len()
        ));
        let missing: Vec<String> = names
            .iter()
            .filter(|name| !img.join(format!("{name}.avif")).is_file())
            .cloned()
            .collect();
        if !missing.is_empty() {
            lines.push(format!(
                "No AVIF for {} exercise(s): {}",
                missing.len(),
                missing.join(", ")
            ));
        }
    }
    if selection.finance {
        let db = configured_db(config, "sqlite_finance")?;
        let catalog = export_finance(&db)?;
        write_json(&stage.join("finance_catalog.json"), &catalog)?;
        lines.push(format!(
            "Exported finance catalog: {} currency(ies), {} categor(ies), {} standard item(s).",
            arr_len(&catalog, "currencies"),
            arr_len(&catalog, "categories"),
            arr_len(&catalog, "standard_items")
        ));
    }
    if selection.food {
        let db = configured_db(config, "sqlite_food")?;
        let catalog = export_food(&db)?;
        write_json(&stage.join("food_catalog.json"), &catalog)?;
        lines.push(format!(
            "Exported food catalog: {} food item(s), {} recipe(s).",
            arr_len(&catalog, "food_items"),
            arr_len(&catalog, "recipes")
        ));
    }
    let manifest = json!({
        "parts": {
            "api_keys": selection.api_keys,
            "fitness": selection.fitness,
            "finance": selection.finance,
            "food": selection.food,
            "config": selection.config,
            "spellcheck_dict": selection.spellcheck,
            "action_usage": selection.action_usage,
        }
    });
    write_json(&stage.join("manifest.json"), &manifest)?;
    if let Some(parent) = zip_path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    zip_dir(&stage, zip_path)?;
    let _ = std::fs::remove_dir_all(&stage);
    let size = zip_path.metadata().map(|meta| meta.len()).unwrap_or(0) as f64 / (1024.0 * 1024.0);
    lines.push(format!("ZIP: `{}` ({size:.1} MB)", zip_path.display()));
    lines.push("History (workouts, transactions, food log) is not included.".into());
    Ok(lines.join("\n"))
}

pub fn install(
    root: &Path,
    config: &Value,
    zip_path: &Path,
    selection: &Selection,
) -> Result<String, String> {
    let present = inspect_zip(zip_path)?;
    let stage =
        std::env::temp_dir().join(format!("hsk-private-data-install-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&stage);
    std::fs::create_dir_all(&stage).map_err(|err| err.to_string())?;
    extract_zip(zip_path, &stage)?;
    let mut lines = Vec::new();
    if selection.api_keys && present.api_keys {
        let dest = root.join("api-keys");
        std::fs::create_dir_all(&dest).map_err(|err| err.to_string())?;
        let mut count = 0usize;
        if let Ok(entries) = std::fs::read_dir(stage.join("api-keys")) {
            for entry in entries.flatten() {
                let path = entry.path();
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if !path.is_file() || !name.to_ascii_lowercase().ends_with(".txt") {
                    continue;
                }
                if !selection.api_key_files.is_empty()
                    && !selection.api_key_files.iter().any(|item| item == name)
                {
                    continue;
                }
                std::fs::copy(&path, dest.join(name)).map_err(|err| err.to_string())?;
                count += 1;
            }
        }
        lines.push(format!("Imported {count} API key file(s)."));
    }
    if selection.config && present.config {
        let dest = root.join("config").join("config.json");
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        std::fs::copy(stage.join("config.json"), &dest).map_err(|err| err.to_string())?;
        lines.push("Imported `config/config.json` (restart the app to reload settings).".into());
    }
    if selection.spellcheck && present.spellcheck {
        let dest = root.join("config").join("spellcheck_user_dict.txt");
        let mut words = load_words(&stage.join("spellcheck_user_dict.txt"));
        words.extend(load_words(&dest));
        save_words(&dest, &words)?;
        lines.push(format!(
            "Imported spellcheck dictionary ({} word(s) after merge).",
            words.len()
        ));
    }
    if selection.action_usage && present.action_usage {
        let dest = root.join("config").join("action_usage.json");
        let merged = merge_usage(
            &load_usage(&dest),
            &load_usage(&stage.join("action_usage.json")),
        );
        write_json(&dest, &Value::Object(merged.clone().into_iter().collect()))?;
        lines.push(format!(
            "Imported action usage stats ({} action(s) after merge).",
            merged.len()
        ));
    }
    if selection.fitness && present.fitness {
        let db = configured_db(config, "sqlite_fitness")?;
        let img = db.parent().unwrap_or(root).join("fitness_img");
        if !db.is_file() {
            let recover = root.join("src/harrix_swiss_knife/apps/fitness/recover.sql");
            data::create_db_from_sql(&db, &recover)?;
            data::migrate_minutes(&db);
            lines.push(format!(
                "Created fitness database from recover.sql: `{}`",
                db.display()
            ));
        }
        std::fs::create_dir_all(&img).map_err(|err| err.to_string())?;
        let mut img_count = 0usize;
        if stage.join("fitness_img").is_dir() {
            for path in walk_files(&stage.join("fitness_img")) {
                let rel = path
                    .strip_prefix(stage.join("fitness_img"))
                    .unwrap_or(&path);
                let target = img.join(rel);
                if let Some(parent) = target.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::copy(&path, &target).map_err(|err| err.to_string())?;
                img_count += 1;
            }
        }
        lines.push(format!(
            "Imported {img_count} fitness image file(s) -> `{}`",
            img.display()
        ));
        if stage.join("fitness_catalog.json").is_file() {
            let catalog = read_json(&stage.join("fitness_catalog.json"))?;
            let stats = upsert_fitness(&db, &catalog)?;
            lines.push(format!(
                "Catalog upsert: {} exercise(s) inserted, {} updated; {} type(s) inserted, {} updated.",
                stats.0, stats.1, stats.2, stats.3
            ));
        }
        lines.push(format!("Fitness DB: `{}`", db.display()));
        lines.push("Workout history (process/weight) was not modified.".into());
    }
    if selection.finance && present.finance {
        let db = configured_db(config, "sqlite_finance")?;
        if !db.is_file() {
            let recover = root.join("src/harrix_swiss_knife/apps/finance/recover.sql");
            data::create_db_from_sql(&db, &recover)?;
            lines.push(format!(
                "Created finance database from recover.sql: `{}`",
                db.display()
            ));
        }
        let catalog = read_json(&stage.join("finance_catalog.json"))?;
        let stats = upsert_finance(&db, &catalog)?;
        lines.push(format!(
            "Finance catalog upsert: {} currency(ies) inserted, {} updated; {} categor(ies) inserted, {} updated; {} standard item(s) inserted, {} updated.",
            stats.0, stats.1, stats.2, stats.3, stats.4, stats.5
        ));
        lines.push(format!("Finance DB: `{}`", db.display()));
    }
    if selection.food && present.food {
        let db = configured_db(config, "sqlite_food")?;
        if !db.is_file() {
            let recover = root.join("src/harrix_swiss_knife/apps/food/recover.sql");
            data::create_db_from_sql(&db, &recover)?;
            lines.push(format!(
                "Created food database from recover.sql: `{}`",
                db.display()
            ));
        }
        let catalog = read_json(&stage.join("food_catalog.json"))?;
        let stats = upsert_food(&db, &catalog)?;
        lines.push(format!(
            "Food catalog upsert: {} food item(s) inserted, {} updated; {} recipe(s) inserted, {} updated.",
            stats.0, stats.1, stats.2, stats.3
        ));
        lines.push(format!("Food DB: `{}`", db.display()));
    }
    let _ = std::fs::remove_dir_all(&stage);
    Ok(lines.join("\n"))
}

fn configured_db(config: &Value, key: &str) -> Result<PathBuf, String> {
    let value = config.get(key).and_then(Value::as_str).unwrap_or("");
    if value.trim().is_empty() || value.to_ascii_uppercase().contains("<YOUR_") {
        return Err(format!(
            "config.json must set a real {key} path (not a <YOUR_...> placeholder)."
        ));
    }
    Ok(PathBuf::from(value))
}

fn export_fitness(db: &Path) -> Result<Value, String> {
    let conn = Connection::open(db).map_err(|err| err.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT _id, name, unit, is_type_required, calories_per_unit, IFNULL(name_local, '') FROM exercises ORDER BY name COLLATE NOCASE",
        )
        .map_err(|err| err.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2).unwrap_or_default(),
                row.get::<_, i64>(3).unwrap_or(0),
                row.get::<_, f64>(4).unwrap_or(0.0),
                row.get::<_, String>(5).unwrap_or_default(),
            ))
        })
        .map_err(|err| err.to_string())?;
    let mut exercises = Vec::new();
    for row in rows.flatten() {
        let mut types = Vec::new();
        if let Ok(mut tstmt) = conn.prepare(
            "SELECT type, calories_modifier, IFNULL(name_local, '') FROM types WHERE _id_exercises = ? ORDER BY type COLLATE NOCASE",
        ) {
            if let Ok(trows) = tstmt.query_map([row.0], |item| {
                Ok(json!({
                    "type": item.get::<_, String>(0)?,
                    "calories_modifier": item.get::<_, f64>(1).unwrap_or(1.0),
                    "name_local": item.get::<_, String>(2).unwrap_or_default(),
                }))
            }) {
                types.extend(trows.flatten());
            }
        }
        exercises.push(json!({
            "name": row.1,
            "unit": row.2,
            "is_type_required": row.3 != 0,
            "calories_per_unit": row.4,
            "name_local": row.5,
            "types": types,
        }));
    }
    Ok(json!({ "version": 1, "exercises": exercises }))
}

fn upsert_fitness(db: &Path, catalog: &Value) -> Result<(i64, i64, i64, i64), String> {
    let conn = Connection::open(db).map_err(|err| err.to_string())?;
    let mut inserted = 0;
    let mut updated = 0;
    let mut types_inserted = 0;
    let mut types_updated = 0;
    for exercise in catalog
        .get("exercises")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let name = exercise
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        if name.is_empty() {
            continue;
        }
        let existing: Option<i64> = conn
            .query_row("SELECT _id FROM exercises WHERE name = ?", [name], |row| {
                row.get(0)
            })
            .optional()
            .map_err(|err| err.to_string())?;
        let unit = exercise.get("unit").and_then(Value::as_str).unwrap_or("");
        let required = if exercise
            .get("is_type_required")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            1
        } else {
            0
        };
        let calories = exercise
            .get("calories_per_unit")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let local = exercise
            .get("name_local")
            .and_then(Value::as_str)
            .unwrap_or("");
        let exercise_id = if let Some(id) = existing {
            conn.execute(
                "UPDATE exercises SET unit = ?, is_type_required = ?, calories_per_unit = ?, name_local = ? WHERE _id = ?",
                rusqlite::params![unit, required, calories, if local.is_empty() { None } else { Some(local) }, id],
            )
            .map_err(|err| err.to_string())?;
            updated += 1;
            id
        } else {
            conn.execute(
                "INSERT INTO exercises (name, unit, is_type_required, calories_per_unit, name_local) VALUES (?, ?, ?, ?, ?)",
                rusqlite::params![name, unit, required, calories, if local.is_empty() { None } else { Some(local) }],
            )
            .map_err(|err| err.to_string())?;
            inserted += 1;
            conn.last_insert_rowid()
        };
        for item in exercise
            .get("types")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            let type_name = item
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            if type_name.is_empty() {
                continue;
            }
            let modifier = item
                .get("calories_modifier")
                .and_then(Value::as_f64)
                .unwrap_or(1.0);
            let tlocal = item.get("name_local").and_then(Value::as_str).unwrap_or("");
            let found: Option<i64> = conn
                .query_row(
                    "SELECT _id FROM types WHERE _id_exercises = ? AND type = ?",
                    rusqlite::params![exercise_id, type_name],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|err| err.to_string())?;
            if let Some(id) = found {
                conn.execute(
                    "UPDATE types SET calories_modifier = ?, name_local = ? WHERE _id = ?",
                    rusqlite::params![
                        modifier,
                        if tlocal.is_empty() {
                            None
                        } else {
                            Some(tlocal)
                        },
                        id
                    ],
                )
                .map_err(|err| err.to_string())?;
                types_updated += 1;
            } else {
                conn.execute(
                    "INSERT INTO types (_id_exercises, type, calories_modifier, name_local) VALUES (?, ?, ?, ?)",
                    rusqlite::params![exercise_id, type_name, modifier, if tlocal.is_empty() { None } else { Some(tlocal) }],
                )
                .map_err(|err| err.to_string())?;
                types_inserted += 1;
            }
        }
    }
    Ok((inserted, updated, types_inserted, types_updated))
}

fn export_finance(db: &Path) -> Result<Value, String> {
    let conn = Connection::open(db).map_err(|err| err.to_string())?;
    let _ = conn.execute("ALTER TABLE categories ADD COLUMN icon_lucide TEXT", []);
    let currencies = query_json(
        &conn,
        "SELECT code, name, symbol, subdivision, ticker FROM currencies ORDER BY code COLLATE NOCASE",
        |row| {
            Ok(json!({
                "code": row.get::<_, String>(0)?,
                "name": row.get::<_, String>(1)?,
                "symbol": row.get::<_, String>(2)?,
                "subdivision": row.get::<_, i64>(3)?,
                "ticker": row.get::<_, Option<String>>(4)?,
            }))
        },
    )?;
    let categories = query_json(
        &conn,
        "SELECT name, type, IFNULL(icon, ''), IFNULL(name_local, ''), IFNULL(icon_lucide, '') FROM categories ORDER BY type, name COLLATE NOCASE",
        |row| {
            Ok(json!({
                "name": row.get::<_, String>(0)?,
                "type": row.get::<_, i64>(1)?,
                "icon": row.get::<_, String>(2)?,
                "name_local": row.get::<_, String>(3)?,
                "icon_lucide": row.get::<_, String>(4)?,
            }))
        },
    )?;
    let items = query_json(
        &conn,
        "SELECT standard_items.name, IFNULL(standard_items.name_en, ''), categories.name, categories.type FROM standard_items JOIN categories ON categories._id = standard_items._id_categories ORDER BY standard_items.name COLLATE NOCASE",
        |row| {
            Ok(json!({
                "name": row.get::<_, String>(0)?,
                "name_en": row.get::<_, String>(1)?,
                "category_name": row.get::<_, String>(2)?,
                "category_type": row.get::<_, i64>(3)?,
            }))
        },
    )?;
    Ok(json!({
        "version": 1,
        "currencies": currencies,
        "categories": categories,
        "standard_items": items,
    }))
}

fn upsert_finance(db: &Path, catalog: &Value) -> Result<(i64, i64, i64, i64, i64, i64), String> {
    let conn = Connection::open(db).map_err(|err| err.to_string())?;
    let _ = conn.execute("ALTER TABLE categories ADD COLUMN icon_lucide TEXT", []);
    let mut c_ins = 0;
    let mut c_upd = 0;
    let mut g_ins = 0;
    let mut g_upd = 0;
    let mut s_ins = 0;
    let mut s_upd = 0;
    for currency in catalog
        .get("currencies")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let code = currency.get("code").and_then(Value::as_str).unwrap_or("");
        let name = currency.get("name").and_then(Value::as_str).unwrap_or("");
        let symbol = currency.get("symbol").and_then(Value::as_str).unwrap_or("");
        let subdivision = currency
            .get("subdivision")
            .and_then(Value::as_i64)
            .unwrap_or(100);
        let ticker = currency.get("ticker").and_then(Value::as_str);
        let existing: Option<i64> = conn
            .query_row("SELECT _id FROM currencies WHERE code = ?", [code], |row| {
                row.get(0)
            })
            .optional()
            .map_err(|err| err.to_string())?;
        if let Some(id) = existing {
            conn.execute(
                "UPDATE currencies SET name = ?, symbol = ?, subdivision = ?, ticker = ? WHERE _id = ?",
                rusqlite::params![name, symbol, subdivision, ticker, id],
            )
            .map_err(|err| err.to_string())?;
            c_upd += 1;
        } else {
            conn.execute(
                "INSERT INTO currencies (code, name, symbol, subdivision, ticker) VALUES (?, ?, ?, ?, ?)",
                rusqlite::params![code, name, symbol, subdivision, ticker],
            )
            .map_err(|err| err.to_string())?;
            c_ins += 1;
        }
    }
    for category in catalog
        .get("categories")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let name = category.get("name").and_then(Value::as_str).unwrap_or("");
        let kind = category.get("type").and_then(Value::as_i64).unwrap_or(0);
        let icon = category.get("icon").and_then(Value::as_str).unwrap_or("");
        let local = category
            .get("name_local")
            .and_then(Value::as_str)
            .unwrap_or("");
        let lucide = category
            .get("icon_lucide")
            .and_then(Value::as_str)
            .unwrap_or("");
        let existing: Option<i64> = conn
            .query_row(
                "SELECT _id FROM categories WHERE name = ? AND type = ?",
                rusqlite::params![name, kind],
                |row| row.get(0),
            )
            .optional()
            .map_err(|err| err.to_string())?;
        if let Some(id) = existing {
            conn.execute(
                "UPDATE categories SET icon = ?, name_local = ?, icon_lucide = ? WHERE _id = ?",
                rusqlite::params![empty_none(icon), empty_none(local), empty_none(lucide), id],
            )
            .map_err(|err| err.to_string())?;
            g_upd += 1;
        } else {
            conn.execute(
                "INSERT INTO categories (name, type, icon, name_local, icon_lucide) VALUES (?, ?, ?, ?, ?)",
                rusqlite::params![name, kind, empty_none(icon), empty_none(local), empty_none(lucide)],
            )
            .map_err(|err| err.to_string())?;
            g_ins += 1;
        }
    }
    for item in catalog
        .get("standard_items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let name = item.get("name").and_then(Value::as_str).unwrap_or("");
        let name_en = item.get("name_en").and_then(Value::as_str).unwrap_or("");
        let cat_name = item
            .get("category_name")
            .and_then(Value::as_str)
            .unwrap_or("");
        let cat_type = item
            .get("category_type")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let cat_id: i64 = conn
            .query_row(
                "SELECT _id FROM categories WHERE name = ? AND type = ?",
                rusqlite::params![cat_name, cat_type],
                |row| row.get(0),
            )
            .map_err(|err| err.to_string())?;
        let existing: Option<i64> = conn
            .query_row(
                "SELECT _id FROM standard_items WHERE name = ?",
                [name],
                |row| row.get(0),
            )
            .optional()
            .map_err(|err| err.to_string())?;
        if let Some(id) = existing {
            conn.execute(
                "UPDATE standard_items SET name_en = ?, _id_categories = ? WHERE _id = ?",
                rusqlite::params![empty_none(name_en), cat_id, id],
            )
            .map_err(|err| err.to_string())?;
            s_upd += 1;
        } else {
            conn.execute(
                "INSERT INTO standard_items (name, name_en, _id_categories) VALUES (?, ?, ?)",
                rusqlite::params![name, empty_none(name_en), cat_id],
            )
            .map_err(|err| err.to_string())?;
            s_ins += 1;
        }
    }
    Ok((c_ins, c_upd, g_ins, g_upd, s_ins, s_upd))
}

fn export_food(db: &Path) -> Result<Value, String> {
    let conn = Connection::open(db).map_err(|err| err.to_string())?;
    let has_icon = column_exists(&conn, "food_items", "icon_lucide");
    let sql = if has_icon {
        "SELECT name, name_en, is_drink, calories_per_100g, default_portion_weight, default_portion_calories, icon_lucide FROM food_items ORDER BY name COLLATE NOCASE"
    } else {
        "SELECT name, name_en, is_drink, calories_per_100g, default_portion_weight, default_portion_calories FROM food_items ORDER BY name COLLATE NOCASE"
    };
    let items = query_json(&conn, sql, |row| {
        let mut item = json!({
            "name": row.get::<_, String>(0)?,
            "name_en": row.get::<_, Option<String>>(1)?,
            "is_drink": row.get::<_, i64>(2).unwrap_or(0) != 0,
            "calories_per_100g": row.get::<_, Option<f64>>(3)?,
            "default_portion_weight": row.get::<_, Option<f64>>(4)?,
            "default_portion_calories": row.get::<_, Option<f64>>(5)?,
        });
        if has_icon {
            item["icon_lucide"] = json!(row.get::<_, Option<String>>(6)?);
        }
        Ok(item)
    })?;
    let mut recipes = Vec::new();
    if table_exists(&conn, "recipes") {
        let has_ing = table_exists(&conn, "recipe_ingredients");
        let recipe_rows = query_json(
            &conn,
            "SELECT _id, name, name_en, is_drink, calories_per_100g, total_weight FROM recipes ORDER BY name COLLATE NOCASE",
            |row| {
                Ok(json!({
                    "id": row.get::<_, i64>(0)?,
                    "name": row.get::<_, String>(1)?,
                    "name_en": row.get::<_, Option<String>>(2)?,
                    "is_drink": row.get::<_, i64>(3).unwrap_or(0) != 0,
                    "calories_per_100g": row.get::<_, Option<f64>>(4)?,
                    "total_weight": row.get::<_, Option<f64>>(5)?,
                }))
            },
        )?;
        for recipe in recipe_rows {
            let mut ingredients = Vec::new();
            if has_ing {
                let id = recipe.get("id").and_then(Value::as_i64).unwrap_or(0);
                let mut stmt = conn
                    .prepare(
                        "SELECT name, name_en, weight, calories_per_100g, portion_calories, is_drink, sort_order FROM recipe_ingredients WHERE recipe_id = ? ORDER BY sort_order, _id",
                    )
                    .map_err(|err| err.to_string())?;
                let rows = stmt
                    .query_map([id], |row| {
                        Ok(json!({
                            "name": row.get::<_, String>(0)?,
                            "name_en": row.get::<_, Option<String>>(1)?,
                            "weight": row.get::<_, Option<f64>>(2)?,
                            "calories_per_100g": row.get::<_, Option<f64>>(3)?,
                            "portion_calories": row.get::<_, Option<f64>>(4)?,
                            "is_drink": row.get::<_, i64>(5).unwrap_or(0) != 0,
                            "sort_order": row.get::<_, i64>(6).unwrap_or(0),
                        }))
                    })
                    .map_err(|err| err.to_string())?;
                ingredients.extend(rows.flatten());
            }
            recipes.push(json!({
                "name": recipe.get("name"),
                "name_en": recipe.get("name_en"),
                "is_drink": recipe.get("is_drink"),
                "calories_per_100g": recipe.get("calories_per_100g"),
                "total_weight": recipe.get("total_weight"),
                "ingredients": ingredients,
            }));
        }
    }
    Ok(json!({ "version": 1, "food_items": items, "recipes": recipes }))
}

fn upsert_food(db: &Path, catalog: &Value) -> Result<(i64, i64, i64, i64), String> {
    let conn = Connection::open(db).map_err(|err| err.to_string())?;
    let has_icon = column_exists(&conn, "food_items", "icon_lucide");
    let mut inserted = 0;
    let mut updated = 0;
    for item in catalog
        .get("food_items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let name = item
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        if name.is_empty() {
            continue;
        }
        let name_en = item.get("name_en").and_then(Value::as_str);
        let drink = if item
            .get("is_drink")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            1
        } else {
            0
        };
        let cal = item.get("calories_per_100g").and_then(Value::as_f64);
        let weight = item.get("default_portion_weight").and_then(Value::as_f64);
        let portion = item.get("default_portion_calories").and_then(Value::as_f64);
        let icon = item.get("icon_lucide").and_then(Value::as_str);
        let existing: Option<i64> = conn
            .query_row("SELECT _id FROM food_items WHERE name = ?", [name], |row| {
                row.get(0)
            })
            .optional()
            .map_err(|err| err.to_string())?;
        if let Some(id) = existing {
            if has_icon {
                conn.execute(
                    "UPDATE food_items SET name_en = ?, is_drink = ?, calories_per_100g = ?, default_portion_weight = ?, default_portion_calories = ?, icon_lucide = COALESCE(?, icon_lucide) WHERE _id = ?",
                    rusqlite::params![name_en, drink, cal, weight, portion, icon, id],
                )
                .map_err(|err| err.to_string())?;
            } else {
                conn.execute(
                    "UPDATE food_items SET name_en = ?, is_drink = ?, calories_per_100g = ?, default_portion_weight = ?, default_portion_calories = ? WHERE _id = ?",
                    rusqlite::params![name_en, drink, cal, weight, portion, id],
                )
                .map_err(|err| err.to_string())?;
            }
            updated += 1;
        } else if has_icon {
            conn.execute(
                "INSERT INTO food_items (name, name_en, is_drink, calories_per_100g, default_portion_weight, default_portion_calories, icon_lucide) VALUES (?, ?, ?, ?, ?, ?, ?)",
                rusqlite::params![name, name_en, drink, cal, weight, portion, icon],
            )
            .map_err(|err| err.to_string())?;
            inserted += 1;
        } else {
            conn.execute(
                "INSERT INTO food_items (name, name_en, is_drink, calories_per_100g, default_portion_weight, default_portion_calories) VALUES (?, ?, ?, ?, ?, ?)",
                rusqlite::params![name, name_en, drink, cal, weight, portion],
            )
            .map_err(|err| err.to_string())?;
            inserted += 1;
        }
    }
    let _ = conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS recipes (
            _id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            name_en TEXT,
            is_drink INTEGER NOT NULL DEFAULT 0,
            calories_per_100g REAL,
            total_weight REAL
        );
        CREATE TABLE IF NOT EXISTS recipe_ingredients (
            _id INTEGER PRIMARY KEY AUTOINCREMENT,
            recipe_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            name_en TEXT,
            weight REAL,
            calories_per_100g REAL,
            portion_calories REAL,
            is_drink INTEGER NOT NULL DEFAULT 0,
            sort_order INTEGER NOT NULL DEFAULT 0
        );",
    );
    let mut rec_ins = 0;
    let mut rec_upd = 0;
    for recipe in catalog
        .get("recipes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let name = recipe
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        if name.is_empty() {
            continue;
        }
        let name_en = recipe.get("name_en").and_then(Value::as_str);
        let drink = if recipe
            .get("is_drink")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            1
        } else {
            0
        };
        let cal = recipe.get("calories_per_100g").and_then(Value::as_f64);
        let weight = recipe.get("total_weight").and_then(Value::as_f64);
        let existing: Option<i64> = conn
            .query_row("SELECT _id FROM recipes WHERE name = ?", [name], |row| {
                row.get(0)
            })
            .optional()
            .map_err(|err| err.to_string())?;
        let recipe_id = if let Some(id) = existing {
            conn.execute(
                "UPDATE recipes SET name_en = ?, is_drink = ?, calories_per_100g = ?, total_weight = ? WHERE _id = ?",
                rusqlite::params![name_en, drink, cal, weight, id],
            )
            .map_err(|err| err.to_string())?;
            conn.execute("DELETE FROM recipe_ingredients WHERE recipe_id = ?", [id])
                .map_err(|err| err.to_string())?;
            rec_upd += 1;
            id
        } else {
            conn.execute(
                "INSERT INTO recipes (name, name_en, is_drink, calories_per_100g, total_weight) VALUES (?, ?, ?, ?, ?)",
                rusqlite::params![name, name_en, drink, cal, weight],
            )
            .map_err(|err| err.to_string())?;
            rec_ins += 1;
            conn.last_insert_rowid()
        };
        for ingredient in recipe
            .get("ingredients")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            conn.execute(
                "INSERT INTO recipe_ingredients (recipe_id, name, name_en, weight, calories_per_100g, portion_calories, is_drink, sort_order) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                rusqlite::params![
                    recipe_id,
                    ingredient.get("name").and_then(Value::as_str).unwrap_or(""),
                    ingredient.get("name_en").and_then(Value::as_str),
                    ingredient.get("weight").and_then(Value::as_f64),
                    ingredient.get("calories_per_100g").and_then(Value::as_f64),
                    ingredient.get("portion_calories").and_then(Value::as_f64),
                    if ingredient.get("is_drink").and_then(Value::as_bool).unwrap_or(false) { 1 } else { 0 },
                    ingredient.get("sort_order").and_then(Value::as_i64).unwrap_or(0),
                ],
            )
            .map_err(|err| err.to_string())?;
        }
    }
    Ok((inserted, updated, rec_ins, rec_upd))
}

fn query_json<F>(conn: &Connection, sql: &str, mut map: F) -> Result<Vec<Value>, String>
where
    F: FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<Value>,
{
    let mut stmt = conn.prepare(sql).map_err(|err| err.to_string())?;
    let rows = stmt
        .query_map([], |row| map(row))
        .map_err(|err| err.to_string())?;
    Ok(rows.flatten().collect())
}

fn table_exists(conn: &Connection, name: &str) -> bool {
    conn.query_row(
        "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?",
        [name],
        |_| Ok(()),
    )
    .optional()
    .ok()
    .flatten()
    .is_some()
}

fn column_exists(conn: &Connection, table: &str, column: &str) -> bool {
    let Ok(mut stmt) = conn.prepare(&format!("PRAGMA table_info({table})")) else {
        return false;
    };
    stmt.query_map([], |row| row.get::<_, String>(1))
        .ok()
        .map(|rows| rows.flatten().any(|name| name == column))
        .unwrap_or(false)
}

fn empty_none(value: &str) -> Option<&str> {
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

fn arr_len(value: &Value, key: &str) -> usize {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0)
}

fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    std::fs::write(
        path,
        format!(
            "{}\n",
            serde_json::to_string_pretty(value).map_err(|err| err.to_string())?
        ),
    )
    .map_err(|err| err.to_string())
}

fn read_json(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|err| err.to_string())?;
    serde_json::from_str(&text).map_err(|err| err.to_string())
}

fn load_words(path: &Path) -> BTreeSet<String> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return BTreeSet::new();
    };
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect()
}

fn save_words(path: &Path, words: &BTreeSet<String>) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    let mut list: Vec<&String> = words.iter().collect();
    list.sort_by(|a, b| {
        a.to_lowercase()
            .cmp(&b.to_lowercase())
            .then_with(|| a.cmp(b))
    });
    let body = list
        .iter()
        .map(|item| item.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(
        path,
        if body.is_empty() {
            String::new()
        } else {
            format!("{body}\n")
        },
    )
    .map_err(|err| err.to_string())
}

fn load_usage(path: &Path) -> HashMap<String, Value> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return HashMap::new();
    };
    serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|value| value.as_object().cloned())
        .map(|map| map.into_iter().collect())
        .unwrap_or_default()
}

fn merge_usage(
    local: &HashMap<String, Value>,
    incoming: &HashMap<String, Value>,
) -> HashMap<String, Value> {
    let mut merged = local.clone();
    for (name, other) in incoming {
        let Some(current) = merged.get(name).cloned() else {
            merged.insert(name.clone(), other.clone());
            continue;
        };
        merged.insert(
            name.clone(),
            json!({
                "count": max_i64(&current, other, "count"),
                "gui": max_i64(&current, other, "gui"),
                "cli": max_i64(&current, other, "cli"),
                "last_used": newer_stamp(current.get("last_used"), other.get("last_used")),
                "last_used_gui": newer_stamp(current.get("last_used_gui"), other.get("last_used_gui")),
            }),
        );
    }
    merged
}

fn max_i64(a: &Value, b: &Value, key: &str) -> i64 {
    a.get(key)
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .max(b.get(key).and_then(Value::as_i64).unwrap_or(0))
}

fn newer_stamp(a: Option<&Value>, b: Option<&Value>) -> String {
    let left = a.and_then(Value::as_str).unwrap_or("");
    let right = b.and_then(Value::as_str).unwrap_or("");
    if right > left {
        right.to_string()
    } else {
        left.to_string()
    }
}

fn copy_tree(src: &Path, dest: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dest).map_err(|err| err.to_string())?;
    for path in walk_files(src) {
        let rel = path.strip_prefix(src).unwrap_or(&path);
        let target = dest.join(rel);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        std::fs::copy(&path, &target).map_err(|err| err.to_string())?;
    }
    Ok(())
}

fn walk_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.is_file() {
                out.push(path);
            }
        }
    }
    walk(root, &mut out);
    out.sort();
    out
}

fn zip_dir(src: &Path, dest: &Path) -> Result<(), String> {
    let file = std::fs::File::create(dest).map_err(|err| err.to_string())?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for path in walk_files(src) {
        let name = path
            .strip_prefix(src)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        zip.start_file(name, options)
            .map_err(|err| err.to_string())?;
        let data = std::fs::read(&path).map_err(|err| err.to_string())?;
        zip.write_all(&data).map_err(|err| err.to_string())?;
    }
    zip.finish().map_err(|err| err.to_string())?;
    Ok(())
}

fn extract_zip(zip_path: &Path, dest: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip_path).map_err(|err| err.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|err| err.to_string())?;
    for i in 0..archive.len() {
        let mut item = archive.by_index(i).map_err(|err| err.to_string())?;
        let name = item
            .name()
            .map_err(|err| err.to_string())?
            .replace('\\', "/");
        if name.contains("..") {
            continue;
        }
        let out = dest.join(&name);
        if item.is_dir() || name.ends_with('/') {
            std::fs::create_dir_all(&out).map_err(|err| err.to_string())?;
            continue;
        }
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        let mut data = Vec::new();
        item.read_to_end(&mut data).map_err(|err| err.to_string())?;
        std::fs::write(out, data).map_err(|err| err.to_string())?;
    }
    Ok(())
}
