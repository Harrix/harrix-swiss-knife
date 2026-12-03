"""Ensure Food SQLite schema matches the columns used by the Food app."""

from __future__ import annotations

import logging
import sqlite3
from typing import TYPE_CHECKING

from harrix_swiss_knife.apps.common.db_indexes import ensure_sqlite_indexes

if TYPE_CHECKING:
    from pathlib import Path

logger = logging.getLogger(__name__)

_CURRENT_FOOD_ITEMS_SQL = """
CREATE TABLE food_items (
    _id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    name_en TEXT,
    is_drink INTEGER NOT NULL DEFAULT 0 CHECK (is_drink IN (0, 1)),
    calories_per_100g REAL,
    default_portion_weight REAL,
    default_portion_calories REAL,
    icon_lucide TEXT
)
"""

_CURRENT_FOOD_LOG_SQL = """
CREATE TABLE food_log (
    _id INTEGER PRIMARY KEY AUTOINCREMENT,
    date TEXT,
    weight REAL,
    calories_per_100g REAL,
    name TEXT,
    name_en TEXT,
    is_drink INTEGER NOT NULL DEFAULT 0 CHECK (is_drink IN (0, 1))
)
"""

_RECIPES_SQL = """
CREATE TABLE IF NOT EXISTS recipes (
    _id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    name_en TEXT,
    is_drink INTEGER NOT NULL DEFAULT 0 CHECK (is_drink IN (0, 1)),
    calories_per_100g REAL,
    total_weight REAL
)
"""

_RECIPE_INGREDIENTS_SQL = """
CREATE TABLE IF NOT EXISTS recipe_ingredients (
    _id INTEGER PRIMARY KEY AUTOINCREMENT,
    recipe_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    name_en TEXT,
    weight REAL,
    calories_per_100g REAL,
    portion_calories REAL,
    is_drink INTEGER NOT NULL DEFAULT 0 CHECK (is_drink IN (0, 1)),
    sort_order INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (recipe_id) REFERENCES recipes(_id) ON DELETE CASCADE
)
"""

_DAY_NUTRITION_ANALYSIS_SQL = """
CREATE TABLE IF NOT EXISTS food_day_nutrition_analysis (
    date TEXT PRIMARY KEY NOT NULL,
    protein_g REAL NOT NULL,
    fat_g REAL NOT NULL,
    carb_g REAL NOT NULL,
    kcal REAL NOT NULL,
    norm_protein_g REAL NOT NULL,
    norm_fat_g REAL NOT NULL,
    norm_carb_g REAL NOT NULL,
    norm_kcal REAL NOT NULL,
    fiber_g REAL,
    norm_fiber_g REAL,
    verdict TEXT NOT NULL DEFAULT '',
    notes TEXT NOT NULL DEFAULT '',
    verdict_en TEXT NOT NULL DEFAULT '',
    notes_en TEXT NOT NULL DEFAULT '',
    input_hash TEXT NOT NULL,
    analyzed_at TEXT NOT NULL,
    prompt_key TEXT NOT NULL DEFAULT 'food_day_macros'
)
"""

_RANGE_NUTRITION_ANALYSIS_SQL = """
CREATE TABLE IF NOT EXISTS food_range_nutrition_analysis (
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
)
"""


_INDEX_SQL: tuple[str, ...] = (
    "CREATE INDEX IF NOT EXISTS idx_food_log_date_id ON food_log(date DESC, _id DESC)",
    "CREATE INDEX IF NOT EXISTS idx_food_log_name_date ON food_log(name, date DESC)",
    "CREATE INDEX IF NOT EXISTS idx_recipe_ingredients_recipe ON recipe_ingredients(recipe_id)",
    (
        "CREATE INDEX IF NOT EXISTS idx_food_day_nutrition_analysis_analyzed "
        "ON food_day_nutrition_analysis(analyzed_at DESC)"
    ),
)


def ensure_food_indexes(db_path: Path) -> bool:
    """Create lookup indexes used by `food_log` ordering, name lookups, and aggregates.

    Args:

    - `db_path` (`Path`): Path to `food.db`.

    Returns:

    - `bool`: `True` when at least one index was created.

    """
    return ensure_sqlite_indexes(db_path, _INDEX_SQL, label="Food")


def ensure_food_schema(db_path: Path) -> bool:
    """Migrate a legacy Food database and ensure recipe tables exist.

    Legacy `recover.sql` used `id` / `datetime` / `calories` / `food_item_id`. The app
    expects `_id` / `date` / `calories_per_100g` on denormalized `food_log` rows.
    Older databases that still have `portion_calories` convert those values into
    `calories_per_100g` and drop the column. Drinks that were stored with
    `NULL` kcal/100g (legacy zero → NULL) are filled with `0`. Existing databases
    also gain `recipes` / `recipe_ingredients` when missing.

    Args:

    - `db_path` (`Path`): Path to `food.db`.

    Returns:

    - `bool`: `True` when a migration or table create ran, `False` when unchanged.

    """
    if not db_path.is_file():
        return False

    with sqlite3.connect(str(db_path)) as conn:
        if not _table_exists(conn, "food_log") or not _table_exists(conn, "food_items"):
            return False

        changed = False
        if not _is_current_schema(conn):
            logger.info("Migrating legacy Food schema in %s", db_path)
            conn.execute("PRAGMA foreign_keys = OFF")
            conn.execute("ALTER TABLE food_items RENAME TO food_items_legacy")
            conn.execute("ALTER TABLE food_log RENAME TO food_log_legacy")
            conn.executescript(f"{_CURRENT_FOOD_ITEMS_SQL}; {_CURRENT_FOOD_LOG_SQL};")

            item_cols = _column_names(conn, "food_items_legacy")
            id_col = "_id" if "_id" in item_cols else "id"
            icon_expr = "icon_lucide" if "icon_lucide" in item_cols else "NULL"
            conn.execute(
                f"""
                INSERT INTO food_items (
                    _id, name, name_en, is_drink, calories_per_100g,
                    default_portion_weight, default_portion_calories, icon_lucide
                )
                SELECT
                    {id_col},
                    name,
                    name_en,
                    COALESCE(is_drink, 0),
                    calories_per_100g,
                    default_portion_weight,
                    default_portion_calories,
                    {icon_expr}
                FROM food_items_legacy
                """
            )

            log_cols = _column_names(conn, "food_log_legacy")
            log_id = "_id" if "_id" in log_cols else "id"
            date_expr = _legacy_date_expression(log_cols)
            weight_expr = "weight" if "weight" in log_cols else "NULL"
            portion_expr = _legacy_portion_calories_expression(log_cols)
            per_100_expr = "calories_per_100g" if "calories_per_100g" in log_cols else "NULL"
            name_expr = "name" if "name" in log_cols else "NULL"
            name_en_expr = "name_en" if "name_en" in log_cols else "NULL"
            is_drink_expr = "COALESCE(is_drink, 0)" if "is_drink" in log_cols else "0"
            calories_expr = (
                f"CASE "
                f"WHEN ({portion_expr}) IS NOT NULL AND ({portion_expr}) > 0 "
                f"AND ({weight_expr}) IS NOT NULL AND ({weight_expr}) > 0 "
                f"THEN ROUND((({portion_expr}) * 100.0) / ({weight_expr}), 1) "
                f"ELSE ({per_100_expr}) END"
            )

            conn.execute(
                f"""
                INSERT INTO food_log (
                    _id, date, weight, calories_per_100g, name, name_en, is_drink
                )
                SELECT
                    {log_id},
                    {date_expr},
                    {weight_expr},
                    {calories_expr},
                    {name_expr},
                    {name_en_expr},
                    {is_drink_expr}
                FROM food_log_legacy
                """
            )

            conn.execute("DROP TABLE food_log_legacy")
            conn.execute("DROP TABLE food_items_legacy")
            conn.execute("PRAGMA foreign_keys = ON")
            changed = True
            logger.info("Food schema migration finished for %s", db_path)

        if _migrate_food_log_drop_portion_calories(conn):
            changed = True

        if _migrate_drink_null_calories_to_zero(conn):
            changed = True

        if _ensure_recipes_tables(conn):
            changed = True

        if _ensure_day_nutrition_analysis_table(conn):
            changed = True

        if _ensure_range_nutrition_analysis_table(conn):
            changed = True

        if _ensure_food_items_icon_lucide(conn):
            changed = True

        if changed:
            conn.commit()
        return changed


def _column_names(conn: sqlite3.Connection, table: str) -> set[str]:
    rows = conn.execute(f"PRAGMA table_info({table})").fetchall()
    return {str(row[1]) for row in rows}


def _ensure_day_nutrition_analysis_table(conn: sqlite3.Connection) -> bool:
    """Create or upgrade `food_day_nutrition_analysis`. Return whether changed."""
    required = {
        "date",
        "protein_g",
        "fat_g",
        "carb_g",
        "kcal",
        "norm_protein_g",
        "norm_fat_g",
        "norm_carb_g",
        "norm_kcal",
        "fiber_g",
        "norm_fiber_g",
        "verdict",
        "notes",
        "verdict_en",
        "notes_en",
        "input_hash",
        "analyzed_at",
        "prompt_key",
    }
    if not _table_exists(conn, "food_day_nutrition_analysis"):
        conn.executescript(_DAY_NUTRITION_ANALYSIS_SQL)
        logger.info("Created Food day nutrition analysis table")
        return True
    cols = _column_names(conn, "food_day_nutrition_analysis")
    if required.issubset(cols):
        return False
    # Additive columns keep existing analyses. Recreate only if a core column is missing.
    core = required - {"verdict_en", "notes_en", "fiber_g", "norm_fiber_g"}
    if not core.issubset(cols):
        conn.execute("DROP TABLE food_day_nutrition_analysis")
        conn.executescript(_DAY_NUTRITION_ANALYSIS_SQL)
        logger.info("Recreated Food day nutrition analysis table")
        return True
    changed = False
    if "verdict_en" not in cols:
        conn.execute("ALTER TABLE food_day_nutrition_analysis ADD COLUMN verdict_en TEXT NOT NULL DEFAULT ''")
        changed = True
    if "notes_en" not in cols:
        conn.execute("ALTER TABLE food_day_nutrition_analysis ADD COLUMN notes_en TEXT NOT NULL DEFAULT ''")
        changed = True
    if "fiber_g" not in cols:
        conn.execute("ALTER TABLE food_day_nutrition_analysis ADD COLUMN fiber_g REAL")
        changed = True
    if "norm_fiber_g" not in cols:
        conn.execute("ALTER TABLE food_day_nutrition_analysis ADD COLUMN norm_fiber_g REAL")
        changed = True
    if changed:
        logger.info("Upgraded Food day nutrition analysis columns")
    return changed


def _ensure_food_items_icon_lucide(conn: sqlite3.Connection) -> bool:
    """Add nullable `food_items.icon_lucide` when missing."""
    if not _table_exists(conn, "food_items"):
        return False
    cols = _column_names(conn, "food_items")
    if "icon_lucide" in cols:
        return False
    conn.execute("ALTER TABLE food_items ADD COLUMN icon_lucide TEXT")
    logger.info("Added food_items.icon_lucide column")
    return True


def _ensure_range_nutrition_analysis_table(conn: sqlite3.Connection) -> bool:
    """Create `food_range_nutrition_analysis` when missing."""
    if _table_exists(conn, "food_range_nutrition_analysis"):
        return False
    conn.executescript(_RANGE_NUTRITION_ANALYSIS_SQL)
    logger.info("Created Food range nutrition analysis table")
    return True


def _ensure_recipes_tables(conn: sqlite3.Connection) -> bool:
    """Create `recipes` and `recipe_ingredients` when missing. Return whether created."""
    had_recipes = _table_exists(conn, "recipes")
    had_ingredients = _table_exists(conn, "recipe_ingredients")
    if had_recipes and had_ingredients:
        return False
    conn.execute("PRAGMA foreign_keys = ON")
    conn.executescript(f"{_RECIPES_SQL}; {_RECIPE_INGREDIENTS_SQL};")
    logger.info("Created Food recipes tables")
    return True


def _is_current_schema(conn: sqlite3.Connection) -> bool:
    items = _column_names(conn, "food_items")
    log = _column_names(conn, "food_log")
    required_items = {"_id", "name", "is_drink", "calories_per_100g"}
    required_log = {"_id", "date", "calories_per_100g", "name", "is_drink"}
    return required_items.issubset(items) and required_log.issubset(log)


def _legacy_date_expression(columns: set[str]) -> str:
    if "date" in columns:
        return "date"
    if "datetime" in columns:
        return "CASE WHEN length(datetime) >= 10 THEN substr(datetime, 1, 10) ELSE datetime END"
    return "NULL"


def _legacy_portion_calories_expression(columns: set[str]) -> str:
    if "portion_calories" in columns:
        return "portion_calories"
    if "calories" in columns:
        return "calories"
    return "NULL"


def _migrate_drink_null_calories_to_zero(conn: sqlite3.Connection) -> bool:
    """Set `calories_per_100g = 0` for drinks that were stored as NULL.

    Older builds converted a spinbox value of `0` into `NULL`, so water and
    similar drinks showed an empty calories cell in `tableView_food_log`.

    """
    changed = False
    if _table_exists(conn, "food_log") and "calories_per_100g" in _column_names(conn, "food_log"):
        cursor = conn.execute(
            """
            UPDATE food_log
            SET calories_per_100g = 0
            WHERE is_drink = 1
              AND calories_per_100g IS NULL
            """
        )
        if cursor.rowcount > 0:
            changed = True
            logger.info("Filled NULL calories_per_100g with 0 for %s drink log row(s)", cursor.rowcount)

    if _table_exists(conn, "food_items") and "calories_per_100g" in _column_names(conn, "food_items"):
        cursor = conn.execute(
            """
            UPDATE food_items
            SET calories_per_100g = 0
            WHERE is_drink = 1
              AND calories_per_100g IS NULL
            """
        )
        if cursor.rowcount > 0:
            changed = True
            logger.info("Filled NULL calories_per_100g with 0 for %s drink catalog item(s)", cursor.rowcount)

    return changed


def _migrate_food_log_drop_portion_calories(conn: sqlite3.Connection) -> bool:
    """Convert `portion_calories` into `calories_per_100g` and drop the column."""
    cols = _column_names(conn, "food_log")
    if "portion_calories" not in cols:
        return False

    logger.info("Converting food_log.portion_calories to calories_per_100g")
    conn.execute(
        """
        UPDATE food_log
        SET calories_per_100g = ROUND((portion_calories * 100.0) / weight, 1)
        WHERE portion_calories IS NOT NULL
          AND portion_calories > 0
          AND weight IS NOT NULL
          AND weight > 0
        """
    )
    conn.execute("PRAGMA foreign_keys = OFF")
    conn.execute("ALTER TABLE food_log RENAME TO food_log_portion_mig")
    conn.executescript(_CURRENT_FOOD_LOG_SQL)
    conn.execute(
        """
        INSERT INTO food_log (
            _id, date, weight, calories_per_100g, name, name_en, is_drink
        )
        SELECT
            _id, date, weight, calories_per_100g, name, name_en, is_drink
        FROM food_log_portion_mig
        """
    )
    conn.execute("DROP TABLE food_log_portion_mig")
    conn.execute("PRAGMA foreign_keys = ON")
    logger.info("Dropped food_log.portion_calories")
    return True


def _table_exists(conn: sqlite3.Connection, table: str) -> bool:
    row = conn.execute(
        "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ? LIMIT 1",
        (table,),
    ).fetchone()
    return row is not None
