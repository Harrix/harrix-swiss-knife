//! Session-scoped presentation databases with fake tracker rows.
//!
//! Matches Python `apps.common.presentation_mode`: recover.sql plus synthetic
//! history in a temp folder. Real databases stay untouched.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{anyhow, Context, Result};
use rusqlite::{params, Connection};

use crate::soft_calendar::CivilDate;

const HISTORY_DAYS: i32 = 21;
const FINANCE_HISTORY_DAYS: i32 = 60;
const FINANCE_QUIET_DAY_MOD: i32 = 11;
const FINANCE_QUIET_DAY_REMAINDER: i32 = 10;
const HABIT_SKIP_MOD: i32 = 3;
const HABIT_SKIP_REMAINDER: i32 = 2;

/// Tracker app that can open a presentation database.
#[derive(Clone, Copy)]
pub enum PresentationApp {
    Finance,
    Fitness,
    Food,
    Habits,
}

impl PresentationApp {
    fn id(self) -> &'static str {
        match self {
            Self::Finance => "finance",
            Self::Fitness => "fitness",
            Self::Food => "food",
            Self::Habits => "habits",
        }
    }
}

/// Create a temp SQLite DB from recover.sql and seed demo rows, including today.
pub fn create_presentation_database(app: PresentationApp, project_root: &Path) -> Result<PathBuf> {
    let recover = project_root
        .join("src/harrix_swiss_knife/apps")
        .join(app.id())
        .join("recover.sql");
    if !recover.is_file() {
        return Err(anyhow!(
            "recover.sql not found for {}: {}",
            app.id(),
            recover.display()
        ));
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let folder = std::env::temp_dir().join(format!("hsk_presentation_{}_{stamp}", app.id()));
    std::fs::create_dir_all(&folder)?;
    let db_path = folder.join(format!("{}.db", app.id()));
    let sql =
        std::fs::read_to_string(&recover).with_context(|| format!("read {}", recover.display()))?;
    {
        let conn =
            Connection::open(&db_path).with_context(|| format!("create {}", db_path.display()))?;
        conn.execute_batch(&sql)
            .with_context(|| format!("apply recover.sql for {}", app.id()))?;
    }
    match app {
        PresentationApp::Finance => seed_finance(&db_path)?,
        PresentationApp::Fitness => seed_fitness(&db_path)?,
        PresentationApp::Food => seed_food(&db_path)?,
        PresentationApp::Habits => seed_habits(&db_path)?,
    }
    Ok(db_path)
}

/// Fake TickTick SQLite next to a habits presentation database.
pub fn presentation_ticktick_db_path(habits_db_path: &Path) -> PathBuf {
    habits_db_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("TickTick.db")
}

fn date_iso(days_ago: i32) -> String {
    CivilDate::today().add_days(-days_ago).format()
}

fn seed_finance(db_path: &Path) -> Result<()> {
    let conn = Connection::open(db_path)?;
    let rub: Option<i64> = conn
        .query_row("SELECT _id FROM currencies WHERE code = 'RUB'", [], |row| {
            row.get(0)
        })
        .optional_id()?;
    let usd: Option<i64> = conn
        .query_row("SELECT _id FROM currencies WHERE code = 'USD'", [], |row| {
            row.get(0)
        })
        .optional_id()?;
    let mut categories = std::collections::HashMap::new();
    {
        let mut stmt = conn.prepare(
            "SELECT name, _id FROM categories
             WHERE name IN (
                'Food', 'Cafe', 'Transport', 'Salary', 'Entertainment',
                'Healthcare', 'Utilities', 'Gifts', 'Freelance'
             )",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
        for row in rows {
            let (name, id) = row?;
            categories.insert(name, id);
        }
    }
    let Some(rub_id) = rub else {
        return Err(anyhow!(
            "Finance recover.sql is missing expected currencies/categories"
        ));
    };
    for name in ["Food", "Cafe", "Transport", "Salary"] {
        if !categories.contains_key(name) {
            return Err(anyhow!(
                "Finance recover.sql is missing expected currencies/categories"
            ));
        }
    }
    let usd_id = usd.unwrap_or(rub_id);
    let mut expense_templates = vec![
        ("Food", "Grocery store", -45000, "demo"),
        ("Food", "Supermarket", -78000, "demo"),
        ("Food", "Bakery", -28000, "demo"),
        ("Cafe", "Coffee shop", -32000, "demo"),
        ("Cafe", "Lunch with colleagues", -56000, "demo"),
        ("Transport", "Metro ride", -18000, "commute"),
        ("Transport", "Taxi to office", -25000, "commute"),
        ("Transport", "Bus ticket", -15000, "commute"),
        ("Entertainment", "Cinema tickets", -90000, "fun"),
        ("Healthcare", "Pharmacy", -42000, "health"),
        ("Utilities", "Internet bill", -89000, "home"),
        ("Gifts", "Birthday gift", -150000, "gift"),
    ];
    expense_templates.retain(|(name, _, _, _)| categories.contains_key(*name));
    for days_ago in 0..FINANCE_HISTORY_DAYS {
        if days_ago % FINANCE_QUIET_DAY_MOD == FINANCE_QUIET_DAY_REMAINDER {
            continue;
        }
        let day_count = 1 + (days_ago % 3);
        for offset in 0..day_count {
            let (name, description, amount, tag) =
                expense_templates[(days_ago + offset) as usize % expense_templates.len()];
            insert_finance_transaction(
                &conn,
                i64::from(amount - (days_ago % 7) * 100),
                description,
                categories[name],
                rub_id,
                days_ago,
                tag,
            )?;
        }
        if matches!(days_ago, 0 | 30 | 59) {
            insert_finance_transaction(
                &conn,
                15_000_000,
                "Monthly salary",
                categories["Salary"],
                rub_id,
                days_ago,
                "income",
            )?;
        }
        if categories.contains_key("Freelance") && matches!(days_ago, 14 | 44) {
            insert_finance_transaction(
                &conn,
                2_500_000,
                "Freelance project",
                categories["Freelance"],
                rub_id,
                days_ago,
                "income",
            )?;
        }
    }
    for days_ago in [0, 15, 30, 45] {
        conn.execute(
            "INSERT INTO exchange_rates (_id_currency, rate, date) VALUES (?1, ?2, ?3)",
            params![
                usd_id,
                90.0 + f64::from(days_ago % 5) * 0.4,
                date_iso(days_ago)
            ],
        )?;
    }
    if usd_id != rub_id {
        for days_ago in [2, 32] {
            conn.execute(
                "INSERT INTO currency_exchanges
                    (_id_currency_from, _id_currency_to, amount_from, amount_to,
                     exchange_rate, fee, date, description)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    rub_id,
                    usd_id,
                    1_000_000,
                    10800,
                    92.5,
                    0,
                    date_iso(days_ago),
                    "Demo exchange"
                ],
            )?;
        }
    }
    conn.execute(
        "UPDATE accounts SET balance = 25000000 WHERE name = 'Bank Account'",
        [],
    )?;
    conn.execute(
        "UPDATE accounts SET balance = 150000 WHERE name = 'Cash'",
        [],
    )?;
    Ok(())
}

fn insert_finance_transaction(
    conn: &Connection,
    amount: i64,
    description: &str,
    category_id: i64,
    currency_id: i64,
    days_ago: i32,
    tag: &str,
) -> Result<()> {
    conn.execute(
        "INSERT INTO transactions
            (amount, description, description_en, _id_categories, _id_currencies, date, tag)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            amount,
            description,
            description,
            category_id,
            currency_id,
            date_iso(days_ago),
            tag
        ],
    )?;
    let tx_id = conn.last_insert_rowid();
    conn.execute(
        "INSERT OR IGNORE INTO tags (name) VALUES (?1)",
        params![tag],
    )?;
    let tag_id: i64 = conn.query_row(
        "SELECT _id FROM tags WHERE name = ?1",
        params![tag],
        |row| row.get(0),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO transaction_tags (_id_transactions, _id_tags) VALUES (?1, ?2)",
        params![tx_id, tag_id],
    )?;
    Ok(())
}

fn seed_fitness(db_path: &Path) -> Result<()> {
    let conn = Connection::open(db_path)?;
    let mut exercises = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT _id, is_type_required FROM exercises
             WHERE name IN ('Push-ups', 'Squats', 'Pull-ups') ORDER BY _id",
        )?;
        let rows = stmt.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))?;
        for row in rows {
            exercises.push(row?);
        }
    }
    if exercises.is_empty() {
        let mut stmt =
            conn.prepare("SELECT _id, is_type_required FROM exercises ORDER BY _id LIMIT 3")?;
        let rows = stmt.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))?;
        for row in rows {
            exercises.push(row?);
        }
    }
    if exercises.is_empty() {
        return Err(anyhow!("Fitness recover.sql has no exercises to seed"));
    }
    let mut days_ago = 0;
    while days_ago < HISTORY_DAYS {
        for (exercise_id, is_type_required) in &exercises {
            let mut type_id = 0;
            if *is_type_required == 1 {
                type_id = conn
                    .query_row(
                        "SELECT _id FROM types WHERE _id_exercises = ?1 ORDER BY _id LIMIT 1",
                        params![exercise_id],
                        |row| row.get(0),
                    )
                    .unwrap_or(0);
            }
            let value = if days_ago % 4 == 0 { "20" } else { "15" };
            conn.execute(
                "INSERT INTO process (_id_exercises, _id_types, value, date) VALUES (?1, ?2, ?3, ?4)",
                params![exercise_id, type_id, value, date_iso(days_ago)],
            )?;
        }
        days_ago += 2;
    }
    let mut days_ago = 0;
    while days_ago < HISTORY_DAYS {
        conn.execute(
            "INSERT INTO weight (value, date) VALUES (?1, ?2)",
            params![72.0 - f64::from(days_ago) * 0.05, date_iso(days_ago)],
        )?;
        days_ago += 3;
    }
    Ok(())
}

fn seed_food(db_path: &Path) -> Result<()> {
    let conn = Connection::open(db_path)?;
    let mut items = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT name, name_en, is_drink, calories_per_100g, default_portion_weight
             FROM food_items
             WHERE calories_per_100g IS NOT NULL
             ORDER BY _id
             LIMIT 8",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, Option<f64>>(3)?,
                row.get::<_, Option<f64>>(4)?,
            ))
        })?;
        for row in rows {
            items.push(row?);
        }
    }
    if items.is_empty() {
        return Err(anyhow!("Food recover.sql has no food_items to seed"));
    }
    for days_ago in 0..HISTORY_DAYS {
        for offset in 0..items.len().min(3) {
            let (name, name_en, is_drink, cal, portion) =
                &items[(days_ago as usize + offset) % items.len()];
            conn.execute(
                "INSERT INTO food_log
                    (date, weight, calories_per_100g, name, name_en, is_drink)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    date_iso(days_ago),
                    portion.unwrap_or(100.0),
                    cal.unwrap_or(100.0),
                    name,
                    name_en,
                    is_drink
                ],
            )?;
        }
    }
    Ok(())
}

fn seed_habits(db_path: &Path) -> Result<()> {
    let conn = Connection::open(db_path)?;
    let habits = [
        ("Morning stretch", 1, "🧘", "stretch-horizontal", 1),
        ("Read 20 pages", 1, "📖", "book-open", 2),
        ("Drink water", 0, "💧", "droplets", 3),
        ("Walk 5k steps", 1, "🚶", "footprints", 4),
    ];
    let mut habit_ids = Vec::new();
    for (name, is_bool, emoji, lucide, sort_order) in habits {
        conn.execute(
            "INSERT INTO habits (name, is_bool, is_archived, emoji, icon_lucide, sort_order)
             VALUES (?1, ?2, 0, ?3, ?4, ?5)",
            params![name, is_bool, emoji, lucide, sort_order],
        )?;
        habit_ids.push(conn.last_insert_rowid());
    }
    for days_ago in 0..HISTORY_DAYS {
        for (index, habit_id) in habit_ids.iter().enumerate() {
            if (days_ago + index as i32) % HABIT_SKIP_MOD == HABIT_SKIP_REMAINDER {
                continue;
            }
            let is_bool = habits[index].1;
            let value = if is_bool == 1 {
                1
            } else {
                2 + ((days_ago + index as i32) % 4)
            };
            conn.execute(
                "INSERT INTO process_habits (_id_habit, value, date) VALUES (?1, ?2, ?3)",
                params![habit_id, value, date_iso(days_ago)],
            )?;
        }
    }
    seed_ticktick_demo(&presentation_ticktick_db_path(db_path))?;
    Ok(())
}

fn seed_ticktick_demo(db_path: &Path) -> Result<()> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch(
        "
        CREATE TABLE ProjectModel (
            id TEXT PRIMARY KEY,
            name TEXT,
            kind TEXT,
            closed INTEGER,
            delete_status INTEGER DEFAULT 0,
            sortOrder INTEGER DEFAULT 0
        );
        CREATE TABLE TaskModel (
            id TEXT PRIMARY KEY,
            projectId TEXT,
            title TEXT,
            completedTime TEXT,
            status INTEGER,
            deleted INTEGER DEFAULT 0
        );
        CREATE TABLE HabitModel (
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
        ",
    )?;
    let completed_at = format!("{}T12:00:00.000+0000", date_iso(0));
    conn.execute(
        "INSERT INTO HabitModel
            (Id, Name, Type, ArchivedTime, CreatedTime, TotalCheckIns, SortOrder)
         VALUES ('demo1', 'Demo habit', 'Boolean', '', ?1, 3, 1)",
        params![format!("{} 10:00:00", date_iso(30))],
    )?;
    for days_ago in [0, 1, 3] {
        let stamp = date_iso(days_ago).replace('-', "");
        conn.execute(
            "INSERT INTO HabitCheckInModel (HabitId, CheckinStamp) VALUES ('demo1', ?1)",
            params![stamp],
        )?;
    }
    conn.execute(
        "INSERT INTO ProjectModel (id, name, kind, closed, delete_status, sortOrder)
         VALUES ('p1', 'Demo project', 'TASK', 0, 0, 1)",
        [],
    )?;
    conn.execute(
        "INSERT INTO TaskModel (id, projectId, title, completedTime, status, deleted)
         VALUES ('t1', 'p1', 'Demo completed task', ?1, 2, 0)",
        params![completed_at],
    )?;
    Ok(())
}

trait OptionalId {
    fn optional_id(self) -> Result<Option<i64>>;
}

impl OptionalId for rusqlite::Result<i64> {
    fn optional_id(self) -> Result<Option<i64>> {
        match self {
            Ok(id) => Ok(Some(id)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(err) => Err(err.into()),
        }
    }
}
