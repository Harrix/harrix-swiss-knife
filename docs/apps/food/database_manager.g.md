---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `database_manager.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `DatabaseManager`](#%EF%B8%8F-class-databasemanager)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `add_food_item`](#%EF%B8%8F-method-add_food_item)
  - [⚙️ Method `add_food_log_record`](#%EF%B8%8F-method-add_food_log_record)
  - [⚙️ Method `count_food_log_rows_missing_name_en`](#%EF%B8%8F-method-count_food_log_rows_missing_name_en)
  - [⚙️ Method `delete_food_day_nutrition_analysis`](#%EF%B8%8F-method-delete_food_day_nutrition_analysis)
  - [⚙️ Method `delete_food_item`](#%EF%B8%8F-method-delete_food_item)
  - [⚙️ Method `delete_food_log_record`](#%EF%B8%8F-method-delete_food_log_record)
  - [⚙️ Method `delete_food_range_nutrition_analysis`](#%EF%B8%8F-method-delete_food_range_nutrition_analysis)
  - [⚙️ Method `delete_recipe`](#%EF%B8%8F-method-delete_recipe)
  - [⚙️ Method `get_all_food_items`](#%EF%B8%8F-method-get_all_food_items)
  - [⚙️ Method `get_all_food_log_records`](#%EF%B8%8F-method-get_all_food_log_records)
  - [⚙️ Method `get_all_recipes`](#%EF%B8%8F-method-get_all_recipes)
  - [⚙️ Method `get_calories_per_day`](#%EF%B8%8F-method-get_calories_per_day)
  - [⚙️ Method `get_calories_totals_between`](#%EF%B8%8F-method-get_calories_totals_between)
  - [⚙️ Method `get_dates_with_food_log_between`](#%EF%B8%8F-method-get_dates_with_food_log_between)
  - [⚙️ Method `get_drinks_weight_on_date`](#%EF%B8%8F-method-get_drinks_weight_on_date)
  - [⚙️ Method `get_drinks_weight_per_day`](#%EF%B8%8F-method-get_drinks_weight_per_day)
  - [⚙️ Method `get_drinks_weight_today`](#%EF%B8%8F-method-get_drinks_weight_today)
  - [⚙️ Method `get_earliest_food_log_date`](#%EF%B8%8F-method-get_earliest_food_log_date)
  - [⚙️ Method `get_filtered_food_log_records`](#%EF%B8%8F-method-get_filtered_food_log_records)
  - [⚙️ Method `get_food_calories_on_date`](#%EF%B8%8F-method-get_food_calories_on_date)
  - [⚙️ Method `get_food_calories_today`](#%EF%B8%8F-method-get_food_calories_today)
  - [⚙️ Method `get_food_day_input_hash`](#%EF%B8%8F-method-get_food_day_input_hash)
  - [⚙️ Method `get_food_day_log_lines`](#%EF%B8%8F-method-get_food_day_log_lines)
  - [⚙️ Method `get_food_day_log_lines_between`](#%EF%B8%8F-method-get_food_day_log_lines_between)
  - [⚙️ Method `get_food_day_nutrition_analyses_between`](#%EF%B8%8F-method-get_food_day_nutrition_analyses_between)
  - [⚙️ Method `get_food_day_nutrition_analysis`](#%EF%B8%8F-method-get_food_day_nutrition_analysis)
  - [⚙️ Method `get_food_item_by_name`](#%EF%B8%8F-method-get_food_item_by_name)
  - [⚙️ Method `get_food_item_names_for_autocomplete`](#%EF%B8%8F-method-get_food_item_names_for_autocomplete)
  - [⚙️ Method `get_food_item_names_missing_icon_lucide`](#%EF%B8%8F-method-get_food_item_names_missing_icon_lucide)
  - [⚙️ Method `get_food_log_amounts`](#%EF%B8%8F-method-get_food_log_amounts)
  - [⚙️ Method `get_food_log_item_by_name`](#%EF%B8%8F-method-get_food_log_item_by_name)
  - [⚙️ Method `get_food_log_records_by_ids`](#%EF%B8%8F-method-get_food_log_records_by_ids)
  - [⚙️ Method `get_food_range_nutrition_analysis`](#%EF%B8%8F-method-get_food_range_nutrition_analysis)
  - [⚙️ Method `get_food_weight_per_day`](#%EF%B8%8F-method-get_food_weight_per_day)
  - [⚙️ Method `get_problematic_food_records`](#%EF%B8%8F-method-get_problematic_food_records)
  - [⚙️ Method `get_recent_food_log_records`](#%EF%B8%8F-method-get_recent_food_log_records)
  - [⚙️ Method `get_recent_food_names_for_autocomplete`](#%EF%B8%8F-method-get_recent_food_names_for_autocomplete)
  - [⚙️ Method `get_recipe_by_id`](#%EF%B8%8F-method-get_recipe_by_id)
  - [⚙️ Method `get_recipe_by_name`](#%EF%B8%8F-method-get_recipe_by_name)
  - [⚙️ Method `get_recipe_ingredients`](#%EF%B8%8F-method-get_recipe_ingredients)
  - [⚙️ Method `get_recipe_names_for_autocomplete`](#%EF%B8%8F-method-get_recipe_names_for_autocomplete)
  - [⚙️ Method `get_unique_food_log_names_missing_name_en`](#%EF%B8%8F-method-get_unique_food_log_names_missing_name_en)
  - [⚙️ Method `lookup_existing_name_en_for_names`](#%EF%B8%8F-method-lookup_existing_name_en_for_names)
  - [⚙️ Method `save_recipe`](#%EF%B8%8F-method-save_recipe)
  - [⚙️ Method `update_food_item`](#%EF%B8%8F-method-update_food_item)
  - [⚙️ Method `update_food_item_icon_lucide_by_name`](#%EF%B8%8F-method-update_food_item_icon_lucide_by_name)
  - [⚙️ Method `update_food_log_calories`](#%EF%B8%8F-method-update_food_log_calories)
  - [⚙️ Method `update_food_log_name_en_by_name`](#%EF%B8%8F-method-update_food_log_name_en_by_name)
  - [⚙️ Method `update_food_log_record`](#%EF%B8%8F-method-update_food_log_record)
  - [⚙️ Method `update_food_log_records_date`](#%EF%B8%8F-method-update_food_log_records_date)
  - [⚙️ Method `update_food_log_weight`](#%EF%B8%8F-method-update_food_log_weight)
  - [⚙️ Method `update_food_log_weight_and_calories`](#%EF%B8%8F-method-update_food_log_weight_and_calories)
  - [⚙️ Method `upsert_food_day_nutrition_analysis`](#%EF%B8%8F-method-upsert_food_day_nutrition_analysis)
  - [⚙️ Method `upsert_food_range_nutrition_analysis`](#%EF%B8%8F-method-upsert_food_range_nutrition_analysis)
- [🏛️ Class `FoodAutocompleteEntry`](#%EF%B8%8F-class-foodautocompleteentry)
- [🏛️ Class `FoodItemByNameRow`](#%EF%B8%8F-class-fooditembynamerow)
- [🏛️ Class `FoodLogItemByNameRow`](#%EF%B8%8F-class-foodlogitembynamerow)
- [🏛️ Class `RecipeIngredientRow`](#%EF%B8%8F-class-recipeingredientrow)
- [🏛️ Class `RecipeRow`](#%EF%B8%8F-class-reciperow)
- [🔧 Function `merge_food_autocomplete_entries`](#-function-merge_food_autocomplete_entries)

</details>

## 🏛️ Class `DatabaseManager`

```python
class DatabaseManager(QtSqliteDatabaseManagerBase)
```

Manage the connection and operations for a food tracking database.

Attributes:

- `db` (`QSqlDatabase`): A live connection object opened on an SQLite
  database file.
- `connection_name` (`str`): Unique name for this database connection.

<details>
<summary>Code:</summary>

```python
class DatabaseManager(QtSqliteDatabaseManagerBase):

    def __init__(self, db_filename: str) -> None:
        """Open a connection to an SQLite database stored in `db_filename`.

        Args:

        - `db_filename` (`str`): The path to the target database file.

        Raises:

        - `ConnectionError`: If the underlying Qt driver fails to open the
          database.

        """
        super().__init__(prefix="food_db", db_filename=db_filename)

    def add_food_item(
        self,
        name: str,
        name_en: str | None = None,
        *,
        is_drink: bool = False,
        calories_per_100g: float | None = None,
        default_portion_weight: float | None = None,
        default_portion_calories: float | None = None,
        icon_lucide: str | None = None,
    ) -> bool:
        """Add a new food item.

        Args:

        - `name` (`str`): Food item name.
        - `name_en` (`str | None`): English name. Defaults to `None`.
        - `is_drink` (`bool`): Whether it's a drink. Defaults to `False`.
        - `calories_per_100g` (`float | None`): Calories per 100g. Defaults to `None`.
        - `default_portion_weight` (`float | None`): Default portion weight. Defaults to `None`.
        - `default_portion_calories` (`float | None`): Default portion calories. Defaults to `None`.
        - `icon_lucide` (`str | None`): Lucide icon ID. Defaults to `None`.

        Returns:

        - `bool`: `True` if successful, `False` otherwise.

        """
        query = """
            INSERT INTO food_items (
                name, name_en, is_drink, calories_per_100g,
                default_portion_weight, default_portion_calories, icon_lucide
            )
            VALUES (
                :name, :name_en, :is_drink, :calories_per_100g,
                :default_portion_weight, :default_portion_calories, :icon_lucide
            )
        """
        params = {
            "name": name,
            "name_en": name_en,
            "is_drink": 1 if is_drink else 0,
            "calories_per_100g": calories_per_100g,
            "default_portion_weight": default_portion_weight,
            "default_portion_calories": default_portion_calories,
            "icon_lucide": icon_lucide,
        }
        return self.execute_simple_query(query, params)

    def add_food_log_record(
        self,
        date: str,
        calories_per_100g: float | None = None,
        name: str | None = None,
        name_en: str | None = None,
        weight: float | None = None,
        *,
        is_drink: bool = False,
    ) -> bool:
        """Add a new food log record.

        Args:

        - `date` (`str`): Date in YYYY-MM-DD format.
        - `calories_per_100g` (`float | None`): Calories per 100g. Defaults to `None`.
        - `name` (`str | None`): Food name. Defaults to `None`.
        - `name_en` (`str | None`): English food name. Defaults to `None`.
        - `weight` (`float | None`): Weight in grams. Defaults to `None`.
        - `is_drink` (`bool`): Whether it's a drink. Defaults to `False`.

        Returns:

        - `bool`: `True` if successful, `False` otherwise.

        """
        query = """
            INSERT INTO food_log (date, weight, calories_per_100g, name, name_en, is_drink)
            VALUES (:date, :weight, :calories_per_100g, :name, :name_en, :is_drink)
        """
        params = {
            "date": date,
            "weight": weight,
            "calories_per_100g": calories_per_100g,
            "name": name,
            "name_en": name_en,
            "is_drink": 1 if is_drink else 0,
        }
        return self.execute_simple_query(query, params)

    def count_food_log_rows_missing_name_en(self) -> int:
        """Count food_log rows with a name but empty or NULL English name.

        Returns:

        - `int`: Number of rows still missing `name_en`.

        """
        rows = self.get_rows(
            """
            SELECT COUNT(*)
            FROM food_log
            WHERE name IS NOT NULL AND TRIM(name) != ''
              AND (name_en IS NULL OR TRIM(name_en) = '')
            """
        )
        if not rows or rows[0][0] is None:
            return 0
        return int(rows[0][0])

    def delete_food_day_nutrition_analysis(self, day: str) -> bool:
        """Delete the saved macros analysis for `day` if present."""
        return self.execute_simple_query(
            "DELETE FROM food_day_nutrition_analysis WHERE date = :day",
            {"day": day},
        )

    def delete_food_item(self, food_item_id: int) -> bool:
        """Delete a food item.

        Args:

        - `food_item_id` (`int`): Food item ID.

        Returns:

        - `bool`: `True` if successful, `False` otherwise.

        """
        query = "DELETE FROM food_items WHERE _id = :id"
        params = {"id": food_item_id}
        return self.execute_simple_query(query, params)

    def delete_food_log_record(self, record_id: int) -> bool:
        """Delete a food log record.

        Args:

        - `record_id` (`int`): Record ID.

        Returns:

        - `bool`: `True` if successful, `False` otherwise.

        """
        query = "DELETE FROM food_log WHERE _id = :id"
        params = {"id": record_id}
        return self.execute_simple_query(query, params)

    def delete_food_range_nutrition_analysis(self, date_from: str, date_to: str) -> bool:
        """Delete the saved multi-day macros summary for the range if present."""
        return self.execute_simple_query(
            """
            DELETE FROM food_range_nutrition_analysis
            WHERE date_from = :date_from AND date_to = :date_to
            """,
            {"date_from": date_from, "date_to": date_to},
        )

    def delete_recipe(self, recipe_id: int) -> bool:
        """Delete a recipe and its ingredients.

        Args:

        - `recipe_id` (`int`): Recipe primary key.

        Returns:

        - `bool`: `True` if successful, `False` otherwise.

        """
        try:
            with self.sql_transaction():
                if not self.execute_simple_query(
                    "DELETE FROM recipe_ingredients WHERE recipe_id = :id",
                    {"id": recipe_id},
                ):
                    _raise_runtime_error(f"Failed to delete ingredients for recipe id={recipe_id}")
                if not self.execute_simple_query("DELETE FROM recipes WHERE _id = :id", {"id": recipe_id}):
                    _raise_runtime_error(f"Failed to delete recipe id={recipe_id}")
        except Exception:
            return False
        else:
            return True

    def get_all_food_items(self) -> list[list[Any]]:
        r"""Get all food items.

        Returns:

        - `list[list[Any]]`: List of food items [\_id, name, name_en, is_drink, calories_per_100g,
          default_portion_weight, default_portion_calories, icon_lucide].

        """
        return self.get_rows("""
            SELECT
                _id, name, name_en, is_drink, calories_per_100g,
                default_portion_weight, default_portion_calories, icon_lucide
            FROM food_items
            ORDER BY name
        """)

    def get_all_food_log_records(self) -> list[list[Any]]:
        r"""Get all food log records.

        Returns:

        - `list[list[Any]]`: List of food log records [\_id, date, weight, calories_per_100g,
          name, name_en, is_drink].

        """
        return self.get_rows("""
            SELECT _id, date, weight, calories_per_100g, name, name_en, is_drink
            FROM food_log
            ORDER BY date DESC, _id DESC
        """)

    def get_all_recipes(self) -> list[RecipeRow]:
        """Return all recipes ordered by name.

        Returns:

        - `list[RecipeRow]`: Recipe catalog rows.

        """
        rows = self.get_rows(
            """
            SELECT _id, name, name_en, is_drink, calories_per_100g, total_weight
            FROM recipes
            ORDER BY name ASC
            """
        )
        return [_recipe_row_from_sql(row) for row in rows if row]

    def get_calories_per_day(self) -> list[list[Any]]:
        """Get calories consumed per day for all days.

        Returns:

        - `list[list[Any]]`: List of [date, total_calories] records.

        """
        query = f"""
            SELECT date, SUM({_ROW_CALORIES_SQL}) as total_calories
            FROM food_log
            GROUP BY date
            ORDER BY date DESC
        """
        return self.get_rows(query)

    def get_calories_totals_between(self, date_from: str, date_to: str) -> dict[str, float]:
        """Get true daily calorie totals for an inclusive date range.

        The food log table shows a per-day total next to the first row of each day.
        Summing only the loaded page would understate the day that straddles a page
        boundary, so the total comes from the database instead.

        Args:

        - `date_from` (`str`): Inclusive lower bound (YYYY-MM-DD).
        - `date_to` (`str`): Inclusive upper bound (YYYY-MM-DD).

        Returns:

        - `dict[str, float]`: Date to total calories for that whole day.

        """
        rows = self.get_rows(
            f"""
            SELECT date, SUM({_ROW_CALORIES_SQL}) as total_calories
            FROM food_log
            WHERE date BETWEEN :date_from AND :date_to
            GROUP BY date
            """,
            {"date_from": date_from, "date_to": date_to},
        )
        result: dict[str, float] = {}
        for row in rows:
            if not row or row[0] is None:
                continue
            try:
                result[str(row[0])] = float(row[1] or 0.0)
            except (TypeError, ValueError):
                continue
        return result

    def get_dates_with_food_log_between(self, date_from: str, date_to: str) -> list[str]:
        """Return distinct food_log dates in an inclusive range, ascending."""
        rows = self.get_rows(
            """
            SELECT DISTINCT date
            FROM food_log
            WHERE date IS NOT NULL AND date BETWEEN :date_from AND :date_to
            ORDER BY date ASC
            """,
            {"date_from": date_from, "date_to": date_to},
        )
        return [str(row[0]) for row in rows if row and row[0]]

    def get_drinks_weight_on_date(self, day: str) -> int:
        """Get total weight of drinks consumed on `day`.

        Args:

        - `day` (`str`): Date in YYYY-MM-DD format.

        Returns:

        - `int`: Total weight of drinks in grams.

        """
        query = "SELECT SUM(weight) FROM food_log WHERE date = :day AND is_drink = 1 AND weight IS NOT NULL"
        rows = self.get_rows(query, {"day": day})
        try:
            return int(rows[0][0]) if rows and rows[0][0] is not None and rows[0][0] != "" else 0
        except (ValueError, TypeError):
            return 0

    def get_drinks_weight_per_day(self) -> list[list[Any]]:
        """Get drinks weight consumed per day for all days.

        Returns:

        - `list[list[Any]]`: List of [date, total_weight] records.

        """
        query = """
            SELECT
                date,
                SUM(weight) as total_weight
            FROM food_log
            WHERE is_drink = 1 AND weight IS NOT NULL AND weight > 0
            GROUP BY date
            ORDER BY date DESC
        """
        return self.get_rows(query)

    def get_drinks_weight_today(self) -> int:
        """Get total weight of drinks consumed today.

        Returns:

        - `int`: Total weight of drinks in grams.

        """
        return self.get_drinks_weight_on_date(_local_iso_date())

    def get_earliest_food_log_date(self) -> str | None:
        """Get the earliest date from food_log table."""
        return self.get_earliest_date("food_log")

    def get_filtered_food_log_records(
        self,
        is_drink: int | None = None,
        date_from: str | None = None,
        date_to: str | None = None,
        name_filter: str | None = None,
        limit: int | None = None,
        offset: int = 0,
    ) -> list[list[Any]]:
        r"""Get food log records matching the table filter toolbar.

        Args:

        - `is_drink` (`int | None`): `0` for food, `1` for drink. Defaults to `None`.
        - `date_from` (`str | None`): Inclusive start date. Defaults to `None`.
        - `date_to` (`str | None`): Inclusive end date. Defaults to `None`.
        - `name_filter` (`str | None`): Substring match on `name` or `name_en`
          (Unicode case-insensitive). Defaults to `None`.
        - `limit` (`int | None`): Maximum number of records. Defaults to `None`.
        - `offset` (`int`): Number of records to skip. Defaults to `0`.

        Returns:

        - `list[list[Any]]`: Filtered rows [\_id, date, weight, calories_per_100g,
          name, name_en, is_drink].

        """
        conditions: list[str] = []
        params: dict[str, Any] = {}

        if is_drink is not None:
            conditions.append("is_drink = :is_drink")
            params["is_drink"] = is_drink

        if date_from and date_to:
            conditions.append("date BETWEEN :date_from AND :date_to")
            params["date_from"] = date_from
            params["date_to"] = date_to

        normalized_name_filter = _normalize_name_filter(name_filter)

        query_text = """
            SELECT _id, date, weight, calories_per_100g, name, name_en, is_drink
            FROM food_log
        """
        if conditions:
            query_text += " WHERE " + " AND ".join(conditions)
        query_text += " ORDER BY date DESC, _id DESC"

        sql_limit: int | None = limit
        sql_offset: int = offset
        if normalized_name_filter is not None:
            # SQLite LOWER() is ASCII-only; filter names in Python with casefold().
            sql_limit = None
            sql_offset = 0

        if sql_limit is not None:
            query_text += " LIMIT :limit OFFSET :offset"
            params["limit"] = sql_limit
            params["offset"] = sql_offset

        rows = self.get_rows(query_text, params)
        if normalized_name_filter is not None:
            rows = _filter_rows_by_name(rows, normalized_name_filter)
            if limit is not None:
                rows = rows[offset : offset + limit]
        return rows

    def get_food_calories_on_date(self, day: str) -> float:
        """Get total calories consumed on `day`.

        Args:

        - `day` (`str`): Date in YYYY-MM-DD format.

        Returns:

        - `float`: Total calories for that day.

        """
        query = f"""
            SELECT SUM({_ROW_CALORIES_SQL}) as total_calories
            FROM food_log
            WHERE date = :day
        """
        rows = self.get_rows(query, {"day": day})

        if not rows or not rows[0] or rows[0][0] is None:
            return 0.0

        try:
            value = rows[0][0]
            if value == "" or value is None:
                return 0.0
            return float(value)
        except (ValueError, TypeError):
            # If conversion fails, return 0.0
            return 0.0

    def get_food_calories_today(self) -> float:
        """Get total calories consumed today.

        Returns:

        - `float`: Total calories today.

        """
        return self.get_food_calories_on_date(_local_iso_date())

    def get_food_day_input_hash(self, day: str) -> str:
        """Return the current food_log content hash for `day`."""
        return food_day_input_hash(self.get_food_day_log_lines(day))

    def get_food_day_log_lines(self, day: str) -> list[FoodDayLogLine]:
        """Return denormalized food_log rows for hashing and AI day macros.

        Args:

        - `day` (`str`): Calendar date `YYYY-MM-DD`.

        Returns:

        - `list[FoodDayLogLine]`: Rows for that date, ordered by `_id`.

        """
        rows = self.get_rows(
            """
            SELECT name, name_en, weight, calories_per_100g, is_drink
            FROM food_log
            WHERE date = :day
            ORDER BY _id ASC
            """,
            {"day": day},
        )
        result: list[FoodDayLogLine] = []
        for row in rows:
            if not row:
                continue
            result.append(
                FoodDayLogLine(
                    name=str(row[0] or ""),
                    name_en=str(row[1] or ""),
                    weight=_optional_sql_float(row[2]),
                    calories_per_100g=_optional_sql_float(row[3]),
                    is_drink=bool(int(row[4] or 0)),
                )
            )
        return result

    def get_food_day_log_lines_between(
        self,
        date_from: str,
        date_to: str,
    ) -> dict[str, list[FoodDayLogLine]]:
        """Return food_log rows grouped by date for an inclusive range.

        Args:

        - `date_from` (`str`): First calendar date `YYYY-MM-DD`.
        - `date_to` (`str`): Last calendar date `YYYY-MM-DD`.

        Returns:

        - `dict[str, list[FoodDayLogLine]]`: Lines keyed by date. Days with no rows are absent.

        """
        rows = self.get_rows(
            """
            SELECT date, name, name_en, weight, calories_per_100g, is_drink
            FROM food_log
            WHERE date BETWEEN :date_from AND :date_to
            ORDER BY date ASC, _id ASC
            """,
            {"date_from": date_from, "date_to": date_to},
        )
        grouped: dict[str, list[FoodDayLogLine]] = {}
        for row in rows:
            if not row or not row[0]:
                continue
            day = str(row[0])[:10]
            grouped.setdefault(day, []).append(
                FoodDayLogLine(
                    name=str(row[1] or ""),
                    name_en=str(row[2] or ""),
                    weight=_optional_sql_float(row[3]),
                    calories_per_100g=_optional_sql_float(row[4]),
                    is_drink=bool(int(row[5] or 0)),
                ),
            )
        return grouped

    def get_food_day_nutrition_analyses_between(
        self,
        date_from: str,
        date_to: str,
    ) -> list[FoodDayMacrosAnalysis]:
        """Return saved macros analyses in an inclusive date range, ascending."""
        rows = self.get_rows(
            """
            SELECT date, protein_g, fat_g, carb_g, kcal,
                   norm_protein_g, norm_fat_g, norm_carb_g, norm_kcal,
                   verdict, notes, verdict_en, notes_en, input_hash, analyzed_at, prompt_key,
                   fiber_g, norm_fiber_g
            FROM food_day_nutrition_analysis
            WHERE date BETWEEN :date_from AND :date_to
            ORDER BY date ASC
            """,
            {"date_from": date_from, "date_to": date_to},
        )
        return [_day_macros_analysis_from_row(row) for row in rows if row]

    def get_food_day_nutrition_analysis(self, day: str) -> FoodDayMacrosAnalysis | None:
        """Return the saved macros analysis for `day`, or `None`."""
        rows = self.get_rows(
            """
            SELECT date, protein_g, fat_g, carb_g, kcal,
                   norm_protein_g, norm_fat_g, norm_carb_g, norm_kcal,
                   verdict, notes, verdict_en, notes_en, input_hash, analyzed_at, prompt_key,
                   fiber_g, norm_fiber_g
            FROM food_day_nutrition_analysis
            WHERE date = :day
            LIMIT 1
            """,
            {"day": day},
        )
        if not rows:
            return None
        return _day_macros_analysis_from_row(rows[0])

    def get_food_item_by_name(self, name: str) -> FoodItemByNameRow | None:
        """Get food item by name.

        Args:

        - `name` (`str`): Food item name.

        Returns:

        - `FoodItemByNameRow | None`: Food item data or `None` if not found.

        """
        query = (
            "SELECT _id, name, name_en, is_drink, calories_per_100g, "
            "default_portion_weight, default_portion_calories FROM food_items WHERE name = :name"
        )
        params = {"name": name}
        rows = self.get_rows(query, params)
        if not rows:
            return None
        row = rows[0]
        return FoodItemByNameRow(
            id=int(row[0]),
            name=str(row[1]),
            name_en=str(row[2]) if row[2] is not None else None,
            is_drink=bool(row[3]) if row[3] is not None else False,
            calories_per_100g=float(row[4]) if row[4] not in (None, "") else None,
            default_portion_weight=float(row[5]) if row[5] not in (None, "") else None,
            default_portion_calories=float(row[6]) if row[6] not in (None, "") else None,
        )

    def get_food_item_names_for_autocomplete(self) -> list[FoodAutocompleteEntry]:
        """Get all food item names (with English names) for autocomplete.

        Returns:

        - `list[FoodAutocompleteEntry]`: Catalog entries sorted alphabetically by name.

        """
        rows = self.get_rows("""
            SELECT name, name_en, is_drink, icon_lucide FROM food_items
            WHERE name IS NOT NULL AND name != ''
            ORDER BY name ASC
        """)
        return [
            FoodAutocompleteEntry(
                name=str(row[0]),
                name_en=_normalize_optional_name_en(row[1]),
                is_food_item=True,
                is_drink=_sql_bool_flag(row[2]),
                icon_lucide=_normalize_optional_name_en(row[3]),
            )
            for row in rows
            if row and row[0]
        ]

    def get_food_item_names_missing_icon_lucide(self, *, limit: int = 80) -> list[tuple[str, bool]]:
        """Return catalog names that still need an `icon_lucide` assignment.

        Returns:

        - `list[tuple[str, bool]]`: `(name, is_drink)` rows ordered by name.

        """
        capped = max(1, min(int(limit), 500))
        rows = self.get_rows(
            """
            SELECT name, is_drink
            FROM food_items
            WHERE name IS NOT NULL AND TRIM(name) != ''
              AND (icon_lucide IS NULL OR TRIM(icon_lucide) = '')
            ORDER BY name COLLATE NOCASE
            LIMIT :limit
            """,
            {"limit": capped},
        )
        result: list[tuple[str, bool]] = []
        for row in rows:
            if not row or row[0] is None:
                continue
            name = str(row[0]).strip()
            if not name:
                continue
            result.append((name, _sql_bool_flag(row[1])))
        return result

    def get_food_log_amounts(self, record_id: int) -> tuple[float | None, float | None] | None:
        """Return `(weight, calories_per_100g)` for a food log row."""
        rows = self.get_rows(
            "SELECT weight, calories_per_100g FROM food_log WHERE _id = :id",
            {"id": record_id},
        )
        if not rows:
            return None
        row = rows[0]
        return (
            _optional_sql_float(row[0]),
            _optional_sql_float(row[1]),
        )

    def get_food_log_item_by_name(self, name: str) -> FoodLogItemByNameRow | None:
        """Get food item data by name from food_log table (most recent record).

        Args:

        - `name` (`str`): Name of the food item to find.

        Returns:

        - `FoodLogItemByNameRow | None`: Food item data or `None` if not found.

        """
        query = """
            SELECT name, name_en, is_drink, calories_per_100g, weight
            FROM food_log
            WHERE name = :name
            ORDER BY date DESC, _id DESC
            LIMIT 1
        """
        params = {"name": name}
        rows = self.get_rows(query, params)
        if not rows:
            return None
        row = rows[0]
        return FoodLogItemByNameRow(
            name=str(row[0]) if row[0] is not None else None,
            name_en=str(row[1]) if row[1] is not None else None,
            is_drink=bool(row[2]) if row[2] is not None else False,
            calories_per_100g=float(row[3]) if row[3] not in (None, "") else None,
            weight=float(row[4]) if row[4] not in (None, "") else None,
        )

    def get_food_log_records_by_ids(self, record_ids: list[int]) -> list[list[Any]]:
        r"""Return food log rows for the given `_id` values.

        Args:

        - `record_ids` (`list[int]`): Food log primary keys.

        Returns:

        - `list[list[Any]]`: Rows as [\_id, date, weight, calories_per_100g,
          name, name_en, is_drink], ordered by date DESC, \_id DESC.

        """
        ids = [int(record_id) for record_id in record_ids if int(record_id) > 0]
        if not ids:
            return []
        placeholders = ", ".join(f":id{index}" for index in range(len(ids)))
        params = {f"id{index}": record_id for index, record_id in enumerate(ids)}
        return self.get_rows(
            f"""
            SELECT _id, date, weight, calories_per_100g, name, name_en, is_drink
            FROM food_log
            WHERE _id IN ({placeholders})
            ORDER BY date DESC, _id DESC
            """,
            params,
        )

    def get_food_range_nutrition_analysis(self, date_from: str, date_to: str) -> FoodRangeMacrosAnalysis | None:
        """Return the saved multi-day macros summary for the range, or `None`."""
        rows = self.get_rows(
            """
            SELECT date_from, date_to, verdict, notes, verdict_en, notes_en,
                   input_hash, analyzed_at, prompt_key
            FROM food_range_nutrition_analysis
            WHERE date_from = :date_from AND date_to = :date_to
            LIMIT 1
            """,
            {"date_from": date_from, "date_to": date_to},
        )
        if not rows:
            return None
        return _range_macros_analysis_from_row(rows[0])

    def get_food_weight_per_day(self) -> list[list[Any]]:
        """Get food weight consumed per day for all days (excluding drinks).

        Returns:

        - `list[list[Any]]`: List of [date, total_weight] records.

        """
        query = """
            SELECT
                date,
                SUM(weight) as total_weight
            FROM food_log
            WHERE is_drink = 0 AND weight IS NOT NULL AND weight > 0
            GROUP BY date
            ORDER BY date DESC
        """
        return self.get_rows(query)

    def get_problematic_food_records(self) -> list[list[Any]]:
        """Get problematic food records that need attention.

        Returns records with:

        - NULL or zero weight, OR
        - calories_per_100g is NULL or zero (and not a drink)

        Returns:

        - `list[list[Any]]`: List of problematic food log records.

        """
        query = """
            SELECT _id, date, weight, calories_per_100g, name, name_en, is_drink
            FROM food_log
            WHERE (
                (weight IS NULL OR weight = 0)
                OR (
                    (calories_per_100g IS NULL OR calories_per_100g = 0)
                    AND is_drink = 0
                )
            )
            ORDER BY date DESC, _id DESC
        """
        return self.get_rows(query)

    def get_recent_food_log_records(self, limit: int = 5000, offset: int = 0) -> list[list[Any]]:
        r"""Get recent food log records for table display.

        Args:

        - `limit` (`int`): Maximum number of records to return. Defaults to `5000`.
        - `offset` (`int`): Number of records to skip. Defaults to `0`.

        Returns:

        - `list[list[Any]]`: List of recent food log records [\_id, date, weight, calories_per_100g,
          name, name_en, is_drink].

        """
        return self.get_rows(
            """
            SELECT _id, date, weight, calories_per_100g, name, name_en, is_drink
            FROM food_log
            ORDER BY date DESC, _id DESC
            LIMIT :limit OFFSET :offset
            """,
            {"limit": limit, "offset": offset},
        )

    def get_recent_food_names_for_autocomplete(self, limit: int = 1000) -> list[FoodAutocompleteEntry]:
        """Get recent unique food names (with English names) for autocomplete.

        Args:

        - `limit` (`int`): Maximum number of recent records to analyze. Defaults to `1000`.

        Returns:

        - `list[FoodAutocompleteEntry]`: Unique names from recent log rows, sorted by name.

        """
        query = """
            SELECT name, name_en, is_drink
            FROM food_log
            WHERE name IS NOT NULL AND name != ''
            ORDER BY date DESC, _id DESC
            LIMIT :limit
        """
        rows = self.get_rows(query, {"limit": limit})
        by_name: dict[str, FoodAutocompleteEntry] = {}
        for row in rows:
            if not row or not row[0]:
                continue
            name = str(row[0])
            name_en = _normalize_optional_name_en(row[1])
            is_drink = _sql_bool_flag(row[2])
            existing = by_name.get(name)
            if existing is None:
                by_name[name] = FoodAutocompleteEntry(name=name, name_en=name_en, is_drink=is_drink)
            elif existing.name_en is None and name_en is not None:
                by_name[name] = FoodAutocompleteEntry(
                    name=name,
                    name_en=name_en,
                    is_drink=existing.is_drink,
                )
        return [by_name[name] for name in sorted(by_name, key=str.casefold)]

    def get_recipe_by_id(self, recipe_id: int) -> RecipeRow | None:
        """Return a recipe by primary key.

        Args:

        - `recipe_id` (`int`): Recipe `_id`.

        Returns:

        - `RecipeRow | None`: Recipe row or `None` when missing.

        """
        rows = self.get_rows(
            """
            SELECT _id, name, name_en, is_drink, calories_per_100g, total_weight
            FROM recipes WHERE _id = :id
            """,
            {"id": recipe_id},
        )
        if not rows:
            return None
        return _recipe_row_from_sql(rows[0])

    def get_recipe_by_name(self, name: str) -> RecipeRow | None:
        """Return a recipe by exact name.

        Args:

        - `name` (`str`): Recipe name.

        Returns:

        - `RecipeRow | None`: Recipe row or `None` when missing.

        """
        rows = self.get_rows(
            """
            SELECT _id, name, name_en, is_drink, calories_per_100g, total_weight
            FROM recipes WHERE name = :name
            """,
            {"name": name},
        )
        if not rows:
            return None
        return _recipe_row_from_sql(rows[0])

    def get_recipe_ingredients(self, recipe_id: int) -> list[RecipeIngredientRow]:
        """Return ingredients for `recipe_id` ordered by `sort_order`.

        Args:

        - `recipe_id` (`int`): Parent recipe `_id`.

        Returns:

        - `list[RecipeIngredientRow]`: Ingredient snapshots.

        """
        rows = self.get_rows(
            """
            SELECT _id, recipe_id, name, name_en, weight, calories_per_100g,
                   portion_calories, is_drink, sort_order
            FROM recipe_ingredients
            WHERE recipe_id = :recipe_id
            ORDER BY sort_order ASC, _id ASC
            """,
            {"recipe_id": recipe_id},
        )
        return [_recipe_ingredient_row_from_sql(row) for row in rows if row]

    def get_recipe_names_for_autocomplete(self) -> list[FoodAutocompleteEntry]:
        """Get recipe names for autocomplete (marked as recipes).

        Returns:

        - `list[FoodAutocompleteEntry]`: Recipe entries sorted by name.

        """
        rows = self.get_rows(
            """
            SELECT name, name_en, calories_per_100g, is_drink FROM recipes
            WHERE name IS NOT NULL AND name != ''
            ORDER BY name ASC
            """
        )
        result: list[FoodAutocompleteEntry] = []
        for row in rows:
            if not row or not row[0]:
                continue
            result.append(
                FoodAutocompleteEntry(
                    name=str(row[0]),
                    name_en=_normalize_optional_name_en(row[1]),
                    is_recipe=True,
                    is_drink=_sql_bool_flag(row[3]),
                    calories_per_100g=_optional_sql_float(row[2]),
                )
            )
        return result

    def get_unique_food_log_names_missing_name_en(self, *, limit: int = 1000) -> list[str]:
        """Return distinct Russian names from food_log rows missing English name.

        Args:

        - `limit` (`int`): Maximum number of unique names to return. Defaults to `1000`.

        Returns:

        - `list[str]`: Sorted unique Russian names.

        """
        query = """
            SELECT DISTINCT name
            FROM food_log
            WHERE name IS NOT NULL AND TRIM(name) != ''
              AND (name_en IS NULL OR TRIM(name_en) = '')
            ORDER BY name ASC
            LIMIT :limit
        """
        rows = self.get_rows(query, {"limit": limit})
        return [str(row[0]) for row in rows if row[0]]

    def lookup_existing_name_en_for_names(self, names: list[str]) -> dict[str, str]:
        """Find known English names for Russian names from food_items and food_log.

        `food_items` takes priority over `food_log` when both define a translation.

        Args:

        - `names` (`list[str]`): Russian names to look up.

        Returns:

        - `dict[str, str]`: Name to existing English translation.

        """
        if not names:
            return {}

        translations: dict[str, str] = {}
        placeholders, params = _sql_in_clause(names, "n")

        items_query = f"""
            SELECT name, name_en
            FROM food_items
            WHERE name IN ({placeholders})
              AND name_en IS NOT NULL AND TRIM(name_en) != ''
        """
        for row in self.get_rows(items_query, params):
            name = str(row[0])
            name_en = str(row[1]).strip()
            if name and name_en:
                translations[name] = name_en

        remaining = [name for name in names if name not in translations]
        if not remaining:
            return translations

        placeholders_log, params_log = _sql_in_clause(remaining, "l")
        log_query = f"""
            SELECT name, MIN(name_en)
            FROM food_log
            WHERE name IN ({placeholders_log})
              AND name_en IS NOT NULL AND TRIM(name_en) != ''
            GROUP BY name
        """
        for row in self.get_rows(log_query, params_log):
            name = str(row[0])
            name_en = str(row[1]).strip()
            if name and name_en:
                translations[name] = name_en

        return translations

    def save_recipe(
        self,
        name: str,
        ingredients: list[RecipeIngredientInput],
        *,
        recipe_id: int | None = None,
        name_en: str | None = None,
        is_drink: bool = False,
    ) -> int | None:
        """Create or update a recipe and replace its ingredients.

        Args:

        - `name` (`str`): Recipe name (unique).
        - `ingredients` (`list[RecipeIngredientInput]`): Full composition to store.
        - `recipe_id` (`int | None`): Existing recipe to update; `None` inserts new.
        - `name_en` (`str | None`): English name. Defaults to `None`.
        - `is_drink` (`bool`): Whether the dish is a drink. Defaults to `False`.

        Returns:

        - `int | None`: Recipe `_id` on success, or `None` on failure.

        """
        nutrition = calculate_recipe_nutrition(ingredients)
        try:
            with self.sql_transaction():
                if recipe_id is None:
                    if not self.execute_simple_query(
                        """
                        INSERT INTO recipes (
                            name, name_en, is_drink, calories_per_100g, total_weight
                        )
                        VALUES (
                            :name, :name_en, :is_drink, :calories_per_100g, :total_weight
                        )
                        """,
                        {
                            "name": name,
                            "name_en": name_en,
                            "is_drink": 1 if is_drink else 0,
                            "calories_per_100g": nutrition.calories_per_100g,
                            "total_weight": nutrition.total_weight if nutrition.total_weight > 0 else None,
                        },
                    ):
                        _raise_runtime_error(f"Failed to insert recipe {name!r}")
                    id_rows = self.get_rows("SELECT last_insert_rowid()")
                    if not id_rows or id_rows[0][0] is None:
                        _raise_runtime_error("Failed to read new recipe id")
                    recipe_id = int(id_rows[0][0])
                else:
                    if not self.execute_simple_query(
                        """
                        UPDATE recipes
                        SET name = :name, name_en = :name_en, is_drink = :is_drink,
                            calories_per_100g = :calories_per_100g, total_weight = :total_weight
                        WHERE _id = :id
                        """,
                        {
                            "id": recipe_id,
                            "name": name,
                            "name_en": name_en,
                            "is_drink": 1 if is_drink else 0,
                            "calories_per_100g": nutrition.calories_per_100g,
                            "total_weight": nutrition.total_weight if nutrition.total_weight > 0 else None,
                        },
                    ):
                        _raise_runtime_error(f"Failed to update recipe id={recipe_id}")
                    if not self.execute_simple_query(
                        "DELETE FROM recipe_ingredients WHERE recipe_id = :recipe_id",
                        {"recipe_id": recipe_id},
                    ):
                        _raise_runtime_error(f"Failed to clear ingredients for recipe id={recipe_id}")

                for sort_order, ingredient in enumerate(ingredients):
                    if not self.execute_simple_query(
                        """
                        INSERT INTO recipe_ingredients (
                            recipe_id, name, name_en, weight, calories_per_100g,
                            portion_calories, is_drink, sort_order
                        )
                        VALUES (
                            :recipe_id, :name, :name_en, :weight, :calories_per_100g,
                            :portion_calories, :is_drink, :sort_order
                        )
                        """,
                        {
                            "recipe_id": recipe_id,
                            "name": ingredient.name,
                            "name_en": ingredient.name_en,
                            "weight": ingredient.weight,
                            "calories_per_100g": ingredient.calories_per_100g,
                            "portion_calories": ingredient.portion_calories,
                            "is_drink": 1 if ingredient.is_drink else 0,
                            "sort_order": sort_order,
                        },
                    ):
                        _raise_runtime_error(f"Failed to insert ingredient {ingredient.name!r}")
        except Exception:
            return None
        else:
            return recipe_id

    def update_food_item(
        self,
        food_item_id: int,
        name: str,
        name_en: str | None = None,
        *,
        is_drink: bool = False,
        calories_per_100g: float | None = None,
        default_portion_weight: float | None = None,
        default_portion_calories: float | None = None,
        icon_lucide: str | None = None,
        update_icon_lucide: bool = False,
    ) -> bool:
        """Update a food item.

        Args:

        - `food_item_id` (`int`): Food item ID.
        - `name` (`str`): Food item name.
        - `name_en` (`str | None`): English name. Defaults to `None`.
        - `is_drink` (`bool`): Whether it's a drink. Defaults to `False`.
        - `calories_per_100g` (`float | None`): Calories per 100g. Defaults to `None`.
        - `default_portion_weight` (`float | None`): Default portion weight. Defaults to `None`.
        - `default_portion_calories` (`float | None`): Default portion calories. Defaults to `None`.
        - `icon_lucide` (`str | None`): Lucide icon ID when `update_icon_lucide` is set.
        - `update_icon_lucide` (`bool`): Whether to write `icon_lucide`. Defaults to `False`.

        Returns:

        - `bool`: `True` if successful, `False` otherwise.

        """
        if update_icon_lucide:
            query = """
                UPDATE food_items
                SET name = :name, name_en = :name_en, is_drink = :is_drink,
                    calories_per_100g = :calories_per_100g,
                    default_portion_weight = :default_portion_weight,
                    default_portion_calories = :default_portion_calories,
                    icon_lucide = :icon_lucide
                WHERE _id = :id
            """
            params = {
                "id": food_item_id,
                "name": name,
                "name_en": name_en,
                "is_drink": 1 if is_drink else 0,
                "calories_per_100g": calories_per_100g,
                "default_portion_weight": default_portion_weight,
                "default_portion_calories": default_portion_calories,
                "icon_lucide": icon_lucide,
            }
        else:
            query = """
                UPDATE food_items
                SET name = :name, name_en = :name_en, is_drink = :is_drink,
                    calories_per_100g = :calories_per_100g,
                    default_portion_weight = :default_portion_weight,
                    default_portion_calories = :default_portion_calories
                WHERE _id = :id
            """
            params = {
                "id": food_item_id,
                "name": name,
                "name_en": name_en,
                "is_drink": 1 if is_drink else 0,
                "calories_per_100g": calories_per_100g,
                "default_portion_weight": default_portion_weight,
                "default_portion_calories": default_portion_calories,
            }
        return self.execute_simple_query(query, params)

    def update_food_item_icon_lucide_by_name(self, name: str, icon_lucide: str) -> bool:
        """Set `icon_lucide` for a catalog item that still has an empty icon.

        Args:

        - `name` (`str`): Exact food item name.
        - `icon_lucide` (`str`): Lucide icon ID.

        Returns:

        - `bool`: `True` if successful, `False` otherwise.

        """
        return self.execute_simple_query(
            """
            UPDATE food_items
            SET icon_lucide = :icon_lucide
            WHERE name = :name
              AND (icon_lucide IS NULL OR TRIM(icon_lucide) = '')
            """,
            {"name": name, "icon_lucide": icon_lucide},
        )

    def update_food_log_calories(
        self,
        record_id: int,
        calories_per_100g: float | None,
    ) -> bool:
        """Update `calories_per_100g` on a food log row without changing weight.

        Args:

        - `record_id` (`int`): Food log primary key.
        - `calories_per_100g` (`float | None`): Calories per 100 g.

        Returns:

        - `bool`: `True` if successful, `False` otherwise.

        """
        return self.execute_simple_query(
            """
            UPDATE food_log
            SET calories_per_100g = :calories_per_100g
            WHERE _id = :id
            """,
            {
                "id": record_id,
                "calories_per_100g": calories_per_100g,
            },
        )

    def update_food_log_name_en_by_name(self, name: str, name_en: str) -> bool:
        """Set English name for all food_log rows with this name and empty name_en.

        Args:

        - `name` (`str`): Food name (must match stored value).
        - `name_en` (`str`): English translation.

        Returns:

        - `bool`: `True` if the update succeeded.

        """
        query = """
            UPDATE food_log
            SET name_en = :name_en
            WHERE name = :name
              AND (name_en IS NULL OR TRIM(name_en) = '')
        """
        return self.execute_simple_query(query, {"name": name, "name_en": name_en})

    def update_food_log_record(
        self,
        record_id: int,
        date: str,
        calories_per_100g: float | None = None,
        name: str | None = None,
        name_en: str | None = None,
        weight: float | None = None,
        *,
        is_drink: bool = False,
    ) -> bool:
        """Update a food log record.

        Args:

        - `record_id` (`int`): Record ID.
        - `date` (`str`): Date in YYYY-MM-DD format.
        - `calories_per_100g` (`float | None`): Calories per 100g. Defaults to `None`.
        - `name` (`str | None`): Food name. Defaults to `None`.
        - `name_en` (`str | None`): English food name. Defaults to `None`.
        - `weight` (`float | None`): Weight in grams. Defaults to `None`.
        - `is_drink` (`bool`): Whether it's a drink. Defaults to `False`.

        Returns:

        - `bool`: `True` if successful, `False` otherwise.

        """
        query = """
            UPDATE food_log
            SET date = :date, weight = :weight, calories_per_100g = :calories_per_100g,
                name = :name, name_en = :name_en, is_drink = :is_drink
            WHERE _id = :id
        """
        params = {
            "id": record_id,
            "date": date,
            "weight": weight,
            "calories_per_100g": calories_per_100g,
            "name": name,
            "name_en": name_en,
            "is_drink": 1 if is_drink else 0,
        }
        return self.execute_simple_query(query, params)

    def update_food_log_records_date(self, record_ids: list[int], date: str) -> bool:
        """Set the same calendar date on many food_log rows (only the `date` column).

        Args:

        - `record_ids` (`list[int]`): Food log primary keys to update.
        - `date` (`str`): New date in YYYY-MM-DD format.

        Returns:

        - `bool`: `True` if every update succeeded.

        """
        if not record_ids:
            return True
        try:
            with self.sql_transaction():
                for record_id in record_ids:
                    if not self.execute_simple_query(
                        "UPDATE food_log SET date = :date WHERE _id = :id",
                        {"date": date, "id": record_id},
                    ):
                        msg = f"Failed to update food_log date for id={record_id}"
                        _raise_runtime_error(msg)
        except Exception:
            return False
        else:
            return True

    def update_food_log_weight(
        self,
        record_id: int,
        weight: float | None,
    ) -> bool:
        """Update only weight for a food log record."""
        return self.execute_simple_query(
            """
            UPDATE food_log
            SET weight = :weight
            WHERE _id = :id
            """,
            {"id": record_id, "weight": weight},
        )

    def update_food_log_weight_and_calories(
        self,
        record_id: int,
        weight: float | None,
        calories_per_100g: float | None,
    ) -> bool:
        """Update only weight and calories_per_100g for a food log record.

        Args:

        - `record_id` (`int`): Record ID.
        - `weight` (`float | None`): Weight in grams.
        - `calories_per_100g` (`float | None`): Calories per 100g.

        Returns:

        - `bool`: `True` if successful, `False` otherwise.

        """
        query = """
            UPDATE food_log
            SET weight = :weight, calories_per_100g = :calories_per_100g
            WHERE _id = :id
        """
        params = {
            "id": record_id,
            "weight": weight,
            "calories_per_100g": calories_per_100g,
        }
        return self.execute_simple_query(query, params)

    def upsert_food_day_nutrition_analysis(self, analysis: FoodDayMacrosAnalysis) -> bool:
        """Insert or replace a day macros analysis row.

        Args:

        - `analysis` (`FoodDayMacrosAnalysis`): Values to persist.

        Returns:

        - `bool`: `True` when the write succeeded.

        """
        return self.execute_simple_query(
            """
            INSERT INTO food_day_nutrition_analysis (
                date, protein_g, fat_g, carb_g, kcal,
                norm_protein_g, norm_fat_g, norm_carb_g, norm_kcal,
                verdict, notes, verdict_en, notes_en, input_hash, analyzed_at, prompt_key,
                fiber_g, norm_fiber_g
            ) VALUES (
                :date, :protein_g, :fat_g, :carb_g, :kcal,
                :norm_protein_g, :norm_fat_g, :norm_carb_g, :norm_kcal,
                :verdict, :notes, :verdict_en, :notes_en, :input_hash, :analyzed_at, :prompt_key,
                :fiber_g, :norm_fiber_g
            )
            ON CONFLICT(date) DO UPDATE SET
                protein_g = excluded.protein_g,
                fat_g = excluded.fat_g,
                carb_g = excluded.carb_g,
                kcal = excluded.kcal,
                norm_protein_g = excluded.norm_protein_g,
                norm_fat_g = excluded.norm_fat_g,
                norm_carb_g = excluded.norm_carb_g,
                norm_kcal = excluded.norm_kcal,
                verdict = excluded.verdict,
                notes = excluded.notes,
                verdict_en = excluded.verdict_en,
                notes_en = excluded.notes_en,
                input_hash = excluded.input_hash,
                analyzed_at = excluded.analyzed_at,
                prompt_key = excluded.prompt_key,
                fiber_g = excluded.fiber_g,
                norm_fiber_g = excluded.norm_fiber_g
            """,
            {
                "date": analysis.date,
                "protein_g": analysis.protein_g,
                "fat_g": analysis.fat_g,
                "carb_g": analysis.carb_g,
                "kcal": analysis.kcal,
                "norm_protein_g": analysis.norm_protein_g,
                "norm_fat_g": analysis.norm_fat_g,
                "norm_carb_g": analysis.norm_carb_g,
                "norm_kcal": analysis.norm_kcal,
                "verdict": analysis.verdict,
                "notes": analysis.notes,
                "verdict_en": analysis.verdict_en,
                "notes_en": analysis.notes_en,
                "input_hash": analysis.input_hash,
                "analyzed_at": analysis.analyzed_at,
                "prompt_key": analysis.prompt_key or day_macros_prompt_key(),
                "fiber_g": analysis.fiber_g,
                "norm_fiber_g": analysis.norm_fiber_g,
            },
        )

    def upsert_food_range_nutrition_analysis(self, analysis: FoodRangeMacrosAnalysis) -> bool:
        """Insert or replace a multi-day macros summary row."""
        return self.execute_simple_query(
            """
            INSERT INTO food_range_nutrition_analysis (
                date_from, date_to, verdict, notes, verdict_en, notes_en,
                input_hash, analyzed_at, prompt_key
            ) VALUES (
                :date_from, :date_to, :verdict, :notes, :verdict_en, :notes_en,
                :input_hash, :analyzed_at, :prompt_key
            )
            ON CONFLICT(date_from, date_to) DO UPDATE SET
                verdict = excluded.verdict,
                notes = excluded.notes,
                verdict_en = excluded.verdict_en,
                notes_en = excluded.notes_en,
                input_hash = excluded.input_hash,
                analyzed_at = excluded.analyzed_at,
                prompt_key = excluded.prompt_key
            """,
            {
                "date_from": analysis.date_from,
                "date_to": analysis.date_to,
                "verdict": analysis.verdict,
                "notes": analysis.notes,
                "verdict_en": analysis.verdict_en,
                "notes_en": analysis.notes_en,
                "input_hash": analysis.input_hash,
                "analyzed_at": analysis.analyzed_at,
                "prompt_key": analysis.prompt_key or range_macros_prompt_key(),
            },
        )
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, db_filename: str) -> None
```

Open a connection to an SQLite database stored in `db_filename`.

Args:

- `db_filename` (`str`): The path to the target database file.

Raises:

- `ConnectionError`: If the underlying Qt driver fails to open the
  database.

<details>
<summary>Code:</summary>

```python
def __init__(self, db_filename: str) -> None:
        super().__init__(prefix="food_db", db_filename=db_filename)
```

</details>

### ⚙️ Method `add_food_item`

```python
def add_food_item(self, name: str, name_en: str | None = None, *, is_drink: bool = False, calories_per_100g: float | None = None, default_portion_weight: float | None = None, default_portion_calories: float | None = None, icon_lucide: str | None = None) -> bool
```

Add a new food item.

Args:

- `name` (`str`): Food item name.
- `name_en` (`str | None`): English name. Defaults to `None`.
- `is_drink` (`bool`): Whether it's a drink. Defaults to `False`.
- `calories_per_100g` (`float | None`): Calories per 100g. Defaults to `None`.
- `default_portion_weight` (`float | None`): Default portion weight. Defaults to `None`.
- `default_portion_calories` (`float | None`): Default portion calories. Defaults to `None`.
- `icon_lucide` (`str | None`): Lucide icon ID. Defaults to `None`.

Returns:

- `bool`: `True` if successful, `False` otherwise.

<details>
<summary>Code:</summary>

```python
def add_food_item(
        self,
        name: str,
        name_en: str | None = None,
        *,
        is_drink: bool = False,
        calories_per_100g: float | None = None,
        default_portion_weight: float | None = None,
        default_portion_calories: float | None = None,
        icon_lucide: str | None = None,
    ) -> bool:
        query = """
            INSERT INTO food_items (
                name, name_en, is_drink, calories_per_100g,
                default_portion_weight, default_portion_calories, icon_lucide
            )
            VALUES (
                :name, :name_en, :is_drink, :calories_per_100g,
                :default_portion_weight, :default_portion_calories, :icon_lucide
            )
        """
        params = {
            "name": name,
            "name_en": name_en,
            "is_drink": 1 if is_drink else 0,
            "calories_per_100g": calories_per_100g,
            "default_portion_weight": default_portion_weight,
            "default_portion_calories": default_portion_calories,
            "icon_lucide": icon_lucide,
        }
        return self.execute_simple_query(query, params)
```

</details>

### ⚙️ Method `add_food_log_record`

```python
def add_food_log_record(self, date: str, calories_per_100g: float | None = None, name: str | None = None, name_en: str | None = None, weight: float | None = None, *, is_drink: bool = False) -> bool
```

Add a new food log record.

Args:

- `date` (`str`): Date in YYYY-MM-DD format.
- `calories_per_100g` (`float | None`): Calories per 100g. Defaults to `None`.
- `name` (`str | None`): Food name. Defaults to `None`.
- `name_en` (`str | None`): English food name. Defaults to `None`.
- `weight` (`float | None`): Weight in grams. Defaults to `None`.
- `is_drink` (`bool`): Whether it's a drink. Defaults to `False`.

Returns:

- `bool`: `True` if successful, `False` otherwise.

<details>
<summary>Code:</summary>

```python
def add_food_log_record(
        self,
        date: str,
        calories_per_100g: float | None = None,
        name: str | None = None,
        name_en: str | None = None,
        weight: float | None = None,
        *,
        is_drink: bool = False,
    ) -> bool:
        query = """
            INSERT INTO food_log (date, weight, calories_per_100g, name, name_en, is_drink)
            VALUES (:date, :weight, :calories_per_100g, :name, :name_en, :is_drink)
        """
        params = {
            "date": date,
            "weight": weight,
            "calories_per_100g": calories_per_100g,
            "name": name,
            "name_en": name_en,
            "is_drink": 1 if is_drink else 0,
        }
        return self.execute_simple_query(query, params)
```

</details>

### ⚙️ Method `count_food_log_rows_missing_name_en`

```python
def count_food_log_rows_missing_name_en(self) -> int
```

Count food_log rows with a name but empty or NULL English name.

Returns:

- `int`: Number of rows still missing `name_en`.

<details>
<summary>Code:</summary>

```python
def count_food_log_rows_missing_name_en(self) -> int:
        rows = self.get_rows(
            """
            SELECT COUNT(*)
            FROM food_log
            WHERE name IS NOT NULL AND TRIM(name) != ''
              AND (name_en IS NULL OR TRIM(name_en) = '')
            """
        )
        if not rows or rows[0][0] is None:
            return 0
        return int(rows[0][0])
```

</details>

### ⚙️ Method `delete_food_day_nutrition_analysis`

```python
def delete_food_day_nutrition_analysis(self, day: str) -> bool
```

Delete the saved macros analysis for `day` if present.

<details>
<summary>Code:</summary>

```python
def delete_food_day_nutrition_analysis(self, day: str) -> bool:
        return self.execute_simple_query(
            "DELETE FROM food_day_nutrition_analysis WHERE date = :day",
            {"day": day},
        )
```

</details>

### ⚙️ Method `delete_food_item`

```python
def delete_food_item(self, food_item_id: int) -> bool
```

Delete a food item.

Args:

- `food_item_id` (`int`): Food item ID.

Returns:

- `bool`: `True` if successful, `False` otherwise.

<details>
<summary>Code:</summary>

```python
def delete_food_item(self, food_item_id: int) -> bool:
        query = "DELETE FROM food_items WHERE _id = :id"
        params = {"id": food_item_id}
        return self.execute_simple_query(query, params)
```

</details>

### ⚙️ Method `delete_food_log_record`

```python
def delete_food_log_record(self, record_id: int) -> bool
```

Delete a food log record.

Args:

- `record_id` (`int`): Record ID.

Returns:

- `bool`: `True` if successful, `False` otherwise.

<details>
<summary>Code:</summary>

```python
def delete_food_log_record(self, record_id: int) -> bool:
        query = "DELETE FROM food_log WHERE _id = :id"
        params = {"id": record_id}
        return self.execute_simple_query(query, params)
```

</details>

### ⚙️ Method `delete_food_range_nutrition_analysis`

```python
def delete_food_range_nutrition_analysis(self, date_from: str, date_to: str) -> bool
```

Delete the saved multi-day macros summary for the range if present.

<details>
<summary>Code:</summary>

```python
def delete_food_range_nutrition_analysis(self, date_from: str, date_to: str) -> bool:
        return self.execute_simple_query(
            """
            DELETE FROM food_range_nutrition_analysis
            WHERE date_from = :date_from AND date_to = :date_to
            """,
            {"date_from": date_from, "date_to": date_to},
        )
```

</details>

### ⚙️ Method `delete_recipe`

```python
def delete_recipe(self, recipe_id: int) -> bool
```

Delete a recipe and its ingredients.

Args:

- `recipe_id` (`int`): Recipe primary key.

Returns:

- `bool`: `True` if successful, `False` otherwise.

<details>
<summary>Code:</summary>

```python
def delete_recipe(self, recipe_id: int) -> bool:
        try:
            with self.sql_transaction():
                if not self.execute_simple_query(
                    "DELETE FROM recipe_ingredients WHERE recipe_id = :id",
                    {"id": recipe_id},
                ):
                    _raise_runtime_error(f"Failed to delete ingredients for recipe id={recipe_id}")
                if not self.execute_simple_query("DELETE FROM recipes WHERE _id = :id", {"id": recipe_id}):
                    _raise_runtime_error(f"Failed to delete recipe id={recipe_id}")
        except Exception:
            return False
        else:
            return True
```

</details>

### ⚙️ Method `get_all_food_items`

```python
def get_all_food_items(self) -> list[list[Any]]
```

Get all food items.

Returns:

- `list[list[Any]]`: List of food items [\_id, name, name_en, is_drink, calories_per_100g,
  default_portion_weight, default_portion_calories, icon_lucide].

<details>
<summary>Code:</summary>

```python
def get_all_food_items(self) -> list[list[Any]]:
        return self.get_rows("""
            SELECT
                _id, name, name_en, is_drink, calories_per_100g,
                default_portion_weight, default_portion_calories, icon_lucide
            FROM food_items
            ORDER BY name
        """)
```

</details>

### ⚙️ Method `get_all_food_log_records`

```python
def get_all_food_log_records(self) -> list[list[Any]]
```

Get all food log records.

Returns:

- `list[list[Any]]`: List of food log records [\_id, date, weight, calories_per_100g,
  name, name_en, is_drink].

<details>
<summary>Code:</summary>

```python
def get_all_food_log_records(self) -> list[list[Any]]:
        return self.get_rows("""
            SELECT _id, date, weight, calories_per_100g, name, name_en, is_drink
            FROM food_log
            ORDER BY date DESC, _id DESC
        """)
```

</details>

### ⚙️ Method `get_all_recipes`

```python
def get_all_recipes(self) -> list[RecipeRow]
```

Return all recipes ordered by name.

Returns:

- `list[RecipeRow]`: Recipe catalog rows.

<details>
<summary>Code:</summary>

```python
def get_all_recipes(self) -> list[RecipeRow]:
        rows = self.get_rows(
            """
            SELECT _id, name, name_en, is_drink, calories_per_100g, total_weight
            FROM recipes
            ORDER BY name ASC
            """
        )
        return [_recipe_row_from_sql(row) for row in rows if row]
```

</details>

### ⚙️ Method `get_calories_per_day`

```python
def get_calories_per_day(self) -> list[list[Any]]
```

Get calories consumed per day for all days.

Returns:

- `list[list[Any]]`: List of [date, total_calories] records.

<details>
<summary>Code:</summary>

```python
def get_calories_per_day(self) -> list[list[Any]]:
        query = f"""
            SELECT date, SUM({_ROW_CALORIES_SQL}) as total_calories
            FROM food_log
            GROUP BY date
            ORDER BY date DESC
        """
        return self.get_rows(query)
```

</details>

### ⚙️ Method `get_calories_totals_between`

```python
def get_calories_totals_between(self, date_from: str, date_to: str) -> dict[str, float]
```

Get true daily calorie totals for an inclusive date range.

The food log table shows a per-day total next to the first row of each day.
Summing only the loaded page would understate the day that straddles a page
boundary, so the total comes from the database instead.

Args:

- `date_from` (`str`): Inclusive lower bound (YYYY-MM-DD).
- `date_to` (`str`): Inclusive upper bound (YYYY-MM-DD).

Returns:

- `dict[str, float]`: Date to total calories for that whole day.

<details>
<summary>Code:</summary>

```python
def get_calories_totals_between(self, date_from: str, date_to: str) -> dict[str, float]:
        rows = self.get_rows(
            f"""
            SELECT date, SUM({_ROW_CALORIES_SQL}) as total_calories
            FROM food_log
            WHERE date BETWEEN :date_from AND :date_to
            GROUP BY date
            """,
            {"date_from": date_from, "date_to": date_to},
        )
        result: dict[str, float] = {}
        for row in rows:
            if not row or row[0] is None:
                continue
            try:
                result[str(row[0])] = float(row[1] or 0.0)
            except (TypeError, ValueError):
                continue
        return result
```

</details>

### ⚙️ Method `get_dates_with_food_log_between`

```python
def get_dates_with_food_log_between(self, date_from: str, date_to: str) -> list[str]
```

Return distinct food_log dates in an inclusive range, ascending.

<details>
<summary>Code:</summary>

```python
def get_dates_with_food_log_between(self, date_from: str, date_to: str) -> list[str]:
        rows = self.get_rows(
            """
            SELECT DISTINCT date
            FROM food_log
            WHERE date IS NOT NULL AND date BETWEEN :date_from AND :date_to
            ORDER BY date ASC
            """,
            {"date_from": date_from, "date_to": date_to},
        )
        return [str(row[0]) for row in rows if row and row[0]]
```

</details>

### ⚙️ Method `get_drinks_weight_on_date`

```python
def get_drinks_weight_on_date(self, day: str) -> int
```

Get total weight of drinks consumed on `day`.

Args:

- `day` (`str`): Date in YYYY-MM-DD format.

Returns:

- `int`: Total weight of drinks in grams.

<details>
<summary>Code:</summary>

```python
def get_drinks_weight_on_date(self, day: str) -> int:
        query = "SELECT SUM(weight) FROM food_log WHERE date = :day AND is_drink = 1 AND weight IS NOT NULL"
        rows = self.get_rows(query, {"day": day})
        try:
            return int(rows[0][0]) if rows and rows[0][0] is not None and rows[0][0] != "" else 0
        except (ValueError, TypeError):
            return 0
```

</details>

### ⚙️ Method `get_drinks_weight_per_day`

```python
def get_drinks_weight_per_day(self) -> list[list[Any]]
```

Get drinks weight consumed per day for all days.

Returns:

- `list[list[Any]]`: List of [date, total_weight] records.

<details>
<summary>Code:</summary>

```python
def get_drinks_weight_per_day(self) -> list[list[Any]]:
        query = """
            SELECT
                date,
                SUM(weight) as total_weight
            FROM food_log
            WHERE is_drink = 1 AND weight IS NOT NULL AND weight > 0
            GROUP BY date
            ORDER BY date DESC
        """
        return self.get_rows(query)
```

</details>

### ⚙️ Method `get_drinks_weight_today`

```python
def get_drinks_weight_today(self) -> int
```

Get total weight of drinks consumed today.

Returns:

- `int`: Total weight of drinks in grams.

<details>
<summary>Code:</summary>

```python
def get_drinks_weight_today(self) -> int:
        return self.get_drinks_weight_on_date(_local_iso_date())
```

</details>

### ⚙️ Method `get_earliest_food_log_date`

```python
def get_earliest_food_log_date(self) -> str | None
```

Get the earliest date from food_log table.

<details>
<summary>Code:</summary>

```python
def get_earliest_food_log_date(self) -> str | None:
        return self.get_earliest_date("food_log")
```

</details>

### ⚙️ Method `get_filtered_food_log_records`

```python
def get_filtered_food_log_records(self, is_drink: int | None = None, date_from: str | None = None, date_to: str | None = None, name_filter: str | None = None, limit: int | None = None, offset: int = 0) -> list[list[Any]]
```

Get food log records matching the table filter toolbar.

Args:

- `is_drink` (`int | None`): `0` for food, `1` for drink. Defaults to `None`.
- `date_from` (`str | None`): Inclusive start date. Defaults to `None`.
- `date_to` (`str | None`): Inclusive end date. Defaults to `None`.
- `name_filter` (`str | None`): Substring match on `name` or `name_en`
  (Unicode case-insensitive). Defaults to `None`.
- `limit` (`int | None`): Maximum number of records. Defaults to `None`.
- `offset` (`int`): Number of records to skip. Defaults to `0`.

Returns:

- `list[list[Any]]`: Filtered rows [\_id, date, weight, calories_per_100g,
  name, name_en, is_drink].

<details>
<summary>Code:</summary>

```python
def get_filtered_food_log_records(
        self,
        is_drink: int | None = None,
        date_from: str | None = None,
        date_to: str | None = None,
        name_filter: str | None = None,
        limit: int | None = None,
        offset: int = 0,
    ) -> list[list[Any]]:
        conditions: list[str] = []
        params: dict[str, Any] = {}

        if is_drink is not None:
            conditions.append("is_drink = :is_drink")
            params["is_drink"] = is_drink

        if date_from and date_to:
            conditions.append("date BETWEEN :date_from AND :date_to")
            params["date_from"] = date_from
            params["date_to"] = date_to

        normalized_name_filter = _normalize_name_filter(name_filter)

        query_text = """
            SELECT _id, date, weight, calories_per_100g, name, name_en, is_drink
            FROM food_log
        """
        if conditions:
            query_text += " WHERE " + " AND ".join(conditions)
        query_text += " ORDER BY date DESC, _id DESC"

        sql_limit: int | None = limit
        sql_offset: int = offset
        if normalized_name_filter is not None:
            # SQLite LOWER() is ASCII-only; filter names in Python with casefold().
            sql_limit = None
            sql_offset = 0

        if sql_limit is not None:
            query_text += " LIMIT :limit OFFSET :offset"
            params["limit"] = sql_limit
            params["offset"] = sql_offset

        rows = self.get_rows(query_text, params)
        if normalized_name_filter is not None:
            rows = _filter_rows_by_name(rows, normalized_name_filter)
            if limit is not None:
                rows = rows[offset : offset + limit]
        return rows
```

</details>

### ⚙️ Method `get_food_calories_on_date`

```python
def get_food_calories_on_date(self, day: str) -> float
```

Get total calories consumed on `day`.

Args:

- `day` (`str`): Date in YYYY-MM-DD format.

Returns:

- `float`: Total calories for that day.

<details>
<summary>Code:</summary>

```python
def get_food_calories_on_date(self, day: str) -> float:
        query = f"""
            SELECT SUM({_ROW_CALORIES_SQL}) as total_calories
            FROM food_log
            WHERE date = :day
        """
        rows = self.get_rows(query, {"day": day})

        if not rows or not rows[0] or rows[0][0] is None:
            return 0.0

        try:
            value = rows[0][0]
            if value == "" or value is None:
                return 0.0
            return float(value)
        except (ValueError, TypeError):
            # If conversion fails, return 0.0
            return 0.0
```

</details>

### ⚙️ Method `get_food_calories_today`

```python
def get_food_calories_today(self) -> float
```

Get total calories consumed today.

Returns:

- `float`: Total calories today.

<details>
<summary>Code:</summary>

```python
def get_food_calories_today(self) -> float:
        return self.get_food_calories_on_date(_local_iso_date())
```

</details>

### ⚙️ Method `get_food_day_input_hash`

```python
def get_food_day_input_hash(self, day: str) -> str
```

Return the current food_log content hash for `day`.

<details>
<summary>Code:</summary>

```python
def get_food_day_input_hash(self, day: str) -> str:
        return food_day_input_hash(self.get_food_day_log_lines(day))
```

</details>

### ⚙️ Method `get_food_day_log_lines`

```python
def get_food_day_log_lines(self, day: str) -> list[FoodDayLogLine]
```

Return denormalized food_log rows for hashing and AI day macros.

Args:

- `day` (`str`): Calendar date `YYYY-MM-DD`.

Returns:

- `list[FoodDayLogLine]`: Rows for that date, ordered by `_id`.

<details>
<summary>Code:</summary>

```python
def get_food_day_log_lines(self, day: str) -> list[FoodDayLogLine]:
        rows = self.get_rows(
            """
            SELECT name, name_en, weight, calories_per_100g, is_drink
            FROM food_log
            WHERE date = :day
            ORDER BY _id ASC
            """,
            {"day": day},
        )
        result: list[FoodDayLogLine] = []
        for row in rows:
            if not row:
                continue
            result.append(
                FoodDayLogLine(
                    name=str(row[0] or ""),
                    name_en=str(row[1] or ""),
                    weight=_optional_sql_float(row[2]),
                    calories_per_100g=_optional_sql_float(row[3]),
                    is_drink=bool(int(row[4] or 0)),
                )
            )
        return result
```

</details>

### ⚙️ Method `get_food_day_log_lines_between`

```python
def get_food_day_log_lines_between(self, date_from: str, date_to: str) -> dict[str, list[FoodDayLogLine]]
```

Return food_log rows grouped by date for an inclusive range.

Args:

- `date_from` (`str`): First calendar date `YYYY-MM-DD`.
- `date_to` (`str`): Last calendar date `YYYY-MM-DD`.

Returns:

- `dict[str, list[FoodDayLogLine]]`: Lines keyed by date. Days with no rows are absent.

<details>
<summary>Code:</summary>

```python
def get_food_day_log_lines_between(
        self,
        date_from: str,
        date_to: str,
    ) -> dict[str, list[FoodDayLogLine]]:
        rows = self.get_rows(
            """
            SELECT date, name, name_en, weight, calories_per_100g, is_drink
            FROM food_log
            WHERE date BETWEEN :date_from AND :date_to
            ORDER BY date ASC, _id ASC
            """,
            {"date_from": date_from, "date_to": date_to},
        )
        grouped: dict[str, list[FoodDayLogLine]] = {}
        for row in rows:
            if not row or not row[0]:
                continue
            day = str(row[0])[:10]
            grouped.setdefault(day, []).append(
                FoodDayLogLine(
                    name=str(row[1] or ""),
                    name_en=str(row[2] or ""),
                    weight=_optional_sql_float(row[3]),
                    calories_per_100g=_optional_sql_float(row[4]),
                    is_drink=bool(int(row[5] or 0)),
                ),
            )
        return grouped
```

</details>

### ⚙️ Method `get_food_day_nutrition_analyses_between`

```python
def get_food_day_nutrition_analyses_between(self, date_from: str, date_to: str) -> list[FoodDayMacrosAnalysis]
```

Return saved macros analyses in an inclusive date range, ascending.

<details>
<summary>Code:</summary>

```python
def get_food_day_nutrition_analyses_between(
        self,
        date_from: str,
        date_to: str,
    ) -> list[FoodDayMacrosAnalysis]:
        rows = self.get_rows(
            """
            SELECT date, protein_g, fat_g, carb_g, kcal,
                   norm_protein_g, norm_fat_g, norm_carb_g, norm_kcal,
                   verdict, notes, verdict_en, notes_en, input_hash, analyzed_at, prompt_key,
                   fiber_g, norm_fiber_g
            FROM food_day_nutrition_analysis
            WHERE date BETWEEN :date_from AND :date_to
            ORDER BY date ASC
            """,
            {"date_from": date_from, "date_to": date_to},
        )
        return [_day_macros_analysis_from_row(row) for row in rows if row]
```

</details>

### ⚙️ Method `get_food_day_nutrition_analysis`

```python
def get_food_day_nutrition_analysis(self, day: str) -> FoodDayMacrosAnalysis | None
```

Return the saved macros analysis for `day`, or `None`.

<details>
<summary>Code:</summary>

```python
def get_food_day_nutrition_analysis(self, day: str) -> FoodDayMacrosAnalysis | None:
        rows = self.get_rows(
            """
            SELECT date, protein_g, fat_g, carb_g, kcal,
                   norm_protein_g, norm_fat_g, norm_carb_g, norm_kcal,
                   verdict, notes, verdict_en, notes_en, input_hash, analyzed_at, prompt_key,
                   fiber_g, norm_fiber_g
            FROM food_day_nutrition_analysis
            WHERE date = :day
            LIMIT 1
            """,
            {"day": day},
        )
        if not rows:
            return None
        return _day_macros_analysis_from_row(rows[0])
```

</details>

### ⚙️ Method `get_food_item_by_name`

```python
def get_food_item_by_name(self, name: str) -> FoodItemByNameRow | None
```

Get food item by name.

Args:

- `name` (`str`): Food item name.

Returns:

- `FoodItemByNameRow | None`: Food item data or `None` if not found.

<details>
<summary>Code:</summary>

```python
def get_food_item_by_name(self, name: str) -> FoodItemByNameRow | None:
        query = (
            "SELECT _id, name, name_en, is_drink, calories_per_100g, "
            "default_portion_weight, default_portion_calories FROM food_items WHERE name = :name"
        )
        params = {"name": name}
        rows = self.get_rows(query, params)
        if not rows:
            return None
        row = rows[0]
        return FoodItemByNameRow(
            id=int(row[0]),
            name=str(row[1]),
            name_en=str(row[2]) if row[2] is not None else None,
            is_drink=bool(row[3]) if row[3] is not None else False,
            calories_per_100g=float(row[4]) if row[4] not in (None, "") else None,
            default_portion_weight=float(row[5]) if row[5] not in (None, "") else None,
            default_portion_calories=float(row[6]) if row[6] not in (None, "") else None,
        )
```

</details>

### ⚙️ Method `get_food_item_names_for_autocomplete`

```python
def get_food_item_names_for_autocomplete(self) -> list[FoodAutocompleteEntry]
```

Get all food item names (with English names) for autocomplete.

Returns:

- `list[FoodAutocompleteEntry]`: Catalog entries sorted alphabetically by name.

<details>
<summary>Code:</summary>

```python
def get_food_item_names_for_autocomplete(self) -> list[FoodAutocompleteEntry]:
        rows = self.get_rows("""
            SELECT name, name_en, is_drink, icon_lucide FROM food_items
            WHERE name IS NOT NULL AND name != ''
            ORDER BY name ASC
        """)
        return [
            FoodAutocompleteEntry(
                name=str(row[0]),
                name_en=_normalize_optional_name_en(row[1]),
                is_food_item=True,
                is_drink=_sql_bool_flag(row[2]),
                icon_lucide=_normalize_optional_name_en(row[3]),
            )
            for row in rows
            if row and row[0]
        ]
```

</details>

### ⚙️ Method `get_food_item_names_missing_icon_lucide`

```python
def get_food_item_names_missing_icon_lucide(self, *, limit: int = 80) -> list[tuple[str, bool]]
```

Return catalog names that still need an `icon_lucide` assignment.

Returns:

- `list[tuple[str, bool]]`: `(name, is_drink)` rows ordered by name.

<details>
<summary>Code:</summary>

```python
def get_food_item_names_missing_icon_lucide(self, *, limit: int = 80) -> list[tuple[str, bool]]:
        capped = max(1, min(int(limit), 500))
        rows = self.get_rows(
            """
            SELECT name, is_drink
            FROM food_items
            WHERE name IS NOT NULL AND TRIM(name) != ''
              AND (icon_lucide IS NULL OR TRIM(icon_lucide) = '')
            ORDER BY name COLLATE NOCASE
            LIMIT :limit
            """,
            {"limit": capped},
        )
        result: list[tuple[str, bool]] = []
        for row in rows:
            if not row or row[0] is None:
                continue
            name = str(row[0]).strip()
            if not name:
                continue
            result.append((name, _sql_bool_flag(row[1])))
        return result
```

</details>

### ⚙️ Method `get_food_log_amounts`

```python
def get_food_log_amounts(self, record_id: int) -> tuple[float | None, float | None] | None
```

Return `(weight, calories_per_100g)` for a food log row.

<details>
<summary>Code:</summary>

```python
def get_food_log_amounts(self, record_id: int) -> tuple[float | None, float | None] | None:
        rows = self.get_rows(
            "SELECT weight, calories_per_100g FROM food_log WHERE _id = :id",
            {"id": record_id},
        )
        if not rows:
            return None
        row = rows[0]
        return (
            _optional_sql_float(row[0]),
            _optional_sql_float(row[1]),
        )
```

</details>

### ⚙️ Method `get_food_log_item_by_name`

```python
def get_food_log_item_by_name(self, name: str) -> FoodLogItemByNameRow | None
```

Get food item data by name from food_log table (most recent record).

Args:

- `name` (`str`): Name of the food item to find.

Returns:

- `FoodLogItemByNameRow | None`: Food item data or `None` if not found.

<details>
<summary>Code:</summary>

```python
def get_food_log_item_by_name(self, name: str) -> FoodLogItemByNameRow | None:
        query = """
            SELECT name, name_en, is_drink, calories_per_100g, weight
            FROM food_log
            WHERE name = :name
            ORDER BY date DESC, _id DESC
            LIMIT 1
        """
        params = {"name": name}
        rows = self.get_rows(query, params)
        if not rows:
            return None
        row = rows[0]
        return FoodLogItemByNameRow(
            name=str(row[0]) if row[0] is not None else None,
            name_en=str(row[1]) if row[1] is not None else None,
            is_drink=bool(row[2]) if row[2] is not None else False,
            calories_per_100g=float(row[3]) if row[3] not in (None, "") else None,
            weight=float(row[4]) if row[4] not in (None, "") else None,
        )
```

</details>

### ⚙️ Method `get_food_log_records_by_ids`

```python
def get_food_log_records_by_ids(self, record_ids: list[int]) -> list[list[Any]]
```

Return food log rows for the given `_id` values.

Args:

- `record_ids` (`list[int]`): Food log primary keys.

Returns:

- `list[list[Any]]`: Rows as [\_id, date, weight, calories_per_100g,
  name, name_en, is_drink], ordered by date DESC, \_id DESC.

<details>
<summary>Code:</summary>

```python
def get_food_log_records_by_ids(self, record_ids: list[int]) -> list[list[Any]]:
        ids = [int(record_id) for record_id in record_ids if int(record_id) > 0]
        if not ids:
            return []
        placeholders = ", ".join(f":id{index}" for index in range(len(ids)))
        params = {f"id{index}": record_id for index, record_id in enumerate(ids)}
        return self.get_rows(
            f"""
            SELECT _id, date, weight, calories_per_100g, name, name_en, is_drink
            FROM food_log
            WHERE _id IN ({placeholders})
            ORDER BY date DESC, _id DESC
            """,
            params,
        )
```

</details>

### ⚙️ Method `get_food_range_nutrition_analysis`

```python
def get_food_range_nutrition_analysis(self, date_from: str, date_to: str) -> FoodRangeMacrosAnalysis | None
```

Return the saved multi-day macros summary for the range, or `None`.

<details>
<summary>Code:</summary>

```python
def get_food_range_nutrition_analysis(self, date_from: str, date_to: str) -> FoodRangeMacrosAnalysis | None:
        rows = self.get_rows(
            """
            SELECT date_from, date_to, verdict, notes, verdict_en, notes_en,
                   input_hash, analyzed_at, prompt_key
            FROM food_range_nutrition_analysis
            WHERE date_from = :date_from AND date_to = :date_to
            LIMIT 1
            """,
            {"date_from": date_from, "date_to": date_to},
        )
        if not rows:
            return None
        return _range_macros_analysis_from_row(rows[0])
```

</details>

### ⚙️ Method `get_food_weight_per_day`

```python
def get_food_weight_per_day(self) -> list[list[Any]]
```

Get food weight consumed per day for all days (excluding drinks).

Returns:

- `list[list[Any]]`: List of [date, total_weight] records.

<details>
<summary>Code:</summary>

```python
def get_food_weight_per_day(self) -> list[list[Any]]:
        query = """
            SELECT
                date,
                SUM(weight) as total_weight
            FROM food_log
            WHERE is_drink = 0 AND weight IS NOT NULL AND weight > 0
            GROUP BY date
            ORDER BY date DESC
        """
        return self.get_rows(query)
```

</details>

### ⚙️ Method `get_problematic_food_records`

```python
def get_problematic_food_records(self) -> list[list[Any]]
```

Get problematic food records that need attention.

Returns records with:

- NULL or zero weight, OR
- calories_per_100g is NULL or zero (and not a drink)

Returns:

- `list[list[Any]]`: List of problematic food log records.

<details>
<summary>Code:</summary>

```python
def get_problematic_food_records(self) -> list[list[Any]]:
        query = """
            SELECT _id, date, weight, calories_per_100g, name, name_en, is_drink
            FROM food_log
            WHERE (
                (weight IS NULL OR weight = 0)
                OR (
                    (calories_per_100g IS NULL OR calories_per_100g = 0)
                    AND is_drink = 0
                )
            )
            ORDER BY date DESC, _id DESC
        """
        return self.get_rows(query)
```

</details>

### ⚙️ Method `get_recent_food_log_records`

```python
def get_recent_food_log_records(self, limit: int = 5000, offset: int = 0) -> list[list[Any]]
```

Get recent food log records for table display.

Args:

- `limit` (`int`): Maximum number of records to return. Defaults to `5000`.
- `offset` (`int`): Number of records to skip. Defaults to `0`.

Returns:

- `list[list[Any]]`: List of recent food log records [\_id, date, weight, calories_per_100g,
  name, name_en, is_drink].

<details>
<summary>Code:</summary>

```python
def get_recent_food_log_records(self, limit: int = 5000, offset: int = 0) -> list[list[Any]]:
        return self.get_rows(
            """
            SELECT _id, date, weight, calories_per_100g, name, name_en, is_drink
            FROM food_log
            ORDER BY date DESC, _id DESC
            LIMIT :limit OFFSET :offset
            """,
            {"limit": limit, "offset": offset},
        )
```

</details>

### ⚙️ Method `get_recent_food_names_for_autocomplete`

```python
def get_recent_food_names_for_autocomplete(self, limit: int = 1000) -> list[FoodAutocompleteEntry]
```

Get recent unique food names (with English names) for autocomplete.

Args:

- `limit` (`int`): Maximum number of recent records to analyze. Defaults to `1000`.

Returns:

- `list[FoodAutocompleteEntry]`: Unique names from recent log rows, sorted by name.

<details>
<summary>Code:</summary>

```python
def get_recent_food_names_for_autocomplete(self, limit: int = 1000) -> list[FoodAutocompleteEntry]:
        query = """
            SELECT name, name_en, is_drink
            FROM food_log
            WHERE name IS NOT NULL AND name != ''
            ORDER BY date DESC, _id DESC
            LIMIT :limit
        """
        rows = self.get_rows(query, {"limit": limit})
        by_name: dict[str, FoodAutocompleteEntry] = {}
        for row in rows:
            if not row or not row[0]:
                continue
            name = str(row[0])
            name_en = _normalize_optional_name_en(row[1])
            is_drink = _sql_bool_flag(row[2])
            existing = by_name.get(name)
            if existing is None:
                by_name[name] = FoodAutocompleteEntry(name=name, name_en=name_en, is_drink=is_drink)
            elif existing.name_en is None and name_en is not None:
                by_name[name] = FoodAutocompleteEntry(
                    name=name,
                    name_en=name_en,
                    is_drink=existing.is_drink,
                )
        return [by_name[name] for name in sorted(by_name, key=str.casefold)]
```

</details>

### ⚙️ Method `get_recipe_by_id`

```python
def get_recipe_by_id(self, recipe_id: int) -> RecipeRow | None
```

Return a recipe by primary key.

Args:

- `recipe_id` (`int`): Recipe `_id`.

Returns:

- `RecipeRow | None`: Recipe row or `None` when missing.

<details>
<summary>Code:</summary>

```python
def get_recipe_by_id(self, recipe_id: int) -> RecipeRow | None:
        rows = self.get_rows(
            """
            SELECT _id, name, name_en, is_drink, calories_per_100g, total_weight
            FROM recipes WHERE _id = :id
            """,
            {"id": recipe_id},
        )
        if not rows:
            return None
        return _recipe_row_from_sql(rows[0])
```

</details>

### ⚙️ Method `get_recipe_by_name`

```python
def get_recipe_by_name(self, name: str) -> RecipeRow | None
```

Return a recipe by exact name.

Args:

- `name` (`str`): Recipe name.

Returns:

- `RecipeRow | None`: Recipe row or `None` when missing.

<details>
<summary>Code:</summary>

```python
def get_recipe_by_name(self, name: str) -> RecipeRow | None:
        rows = self.get_rows(
            """
            SELECT _id, name, name_en, is_drink, calories_per_100g, total_weight
            FROM recipes WHERE name = :name
            """,
            {"name": name},
        )
        if not rows:
            return None
        return _recipe_row_from_sql(rows[0])
```

</details>

### ⚙️ Method `get_recipe_ingredients`

```python
def get_recipe_ingredients(self, recipe_id: int) -> list[RecipeIngredientRow]
```

Return ingredients for `recipe_id` ordered by `sort_order`.

Args:

- `recipe_id` (`int`): Parent recipe `_id`.

Returns:

- `list[RecipeIngredientRow]`: Ingredient snapshots.

<details>
<summary>Code:</summary>

```python
def get_recipe_ingredients(self, recipe_id: int) -> list[RecipeIngredientRow]:
        rows = self.get_rows(
            """
            SELECT _id, recipe_id, name, name_en, weight, calories_per_100g,
                   portion_calories, is_drink, sort_order
            FROM recipe_ingredients
            WHERE recipe_id = :recipe_id
            ORDER BY sort_order ASC, _id ASC
            """,
            {"recipe_id": recipe_id},
        )
        return [_recipe_ingredient_row_from_sql(row) for row in rows if row]
```

</details>

### ⚙️ Method `get_recipe_names_for_autocomplete`

```python
def get_recipe_names_for_autocomplete(self) -> list[FoodAutocompleteEntry]
```

Get recipe names for autocomplete (marked as recipes).

Returns:

- `list[FoodAutocompleteEntry]`: Recipe entries sorted by name.

<details>
<summary>Code:</summary>

```python
def get_recipe_names_for_autocomplete(self) -> list[FoodAutocompleteEntry]:
        rows = self.get_rows(
            """
            SELECT name, name_en, calories_per_100g, is_drink FROM recipes
            WHERE name IS NOT NULL AND name != ''
            ORDER BY name ASC
            """
        )
        result: list[FoodAutocompleteEntry] = []
        for row in rows:
            if not row or not row[0]:
                continue
            result.append(
                FoodAutocompleteEntry(
                    name=str(row[0]),
                    name_en=_normalize_optional_name_en(row[1]),
                    is_recipe=True,
                    is_drink=_sql_bool_flag(row[3]),
                    calories_per_100g=_optional_sql_float(row[2]),
                )
            )
        return result
```

</details>

### ⚙️ Method `get_unique_food_log_names_missing_name_en`

```python
def get_unique_food_log_names_missing_name_en(self, *, limit: int = 1000) -> list[str]
```

Return distinct Russian names from food_log rows missing English name.

Args:

- `limit` (`int`): Maximum number of unique names to return. Defaults to `1000`.

Returns:

- `list[str]`: Sorted unique Russian names.

<details>
<summary>Code:</summary>

```python
def get_unique_food_log_names_missing_name_en(self, *, limit: int = 1000) -> list[str]:
        query = """
            SELECT DISTINCT name
            FROM food_log
            WHERE name IS NOT NULL AND TRIM(name) != ''
              AND (name_en IS NULL OR TRIM(name_en) = '')
            ORDER BY name ASC
            LIMIT :limit
        """
        rows = self.get_rows(query, {"limit": limit})
        return [str(row[0]) for row in rows if row[0]]
```

</details>

### ⚙️ Method `lookup_existing_name_en_for_names`

```python
def lookup_existing_name_en_for_names(self, names: list[str]) -> dict[str, str]
```

Find known English names for Russian names from food_items and food_log.

`food_items` takes priority over `food_log` when both define a translation.

Args:

- `names` (`list[str]`): Russian names to look up.

Returns:

- `dict[str, str]`: Name to existing English translation.

<details>
<summary>Code:</summary>

```python
def lookup_existing_name_en_for_names(self, names: list[str]) -> dict[str, str]:
        if not names:
            return {}

        translations: dict[str, str] = {}
        placeholders, params = _sql_in_clause(names, "n")

        items_query = f"""
            SELECT name, name_en
            FROM food_items
            WHERE name IN ({placeholders})
              AND name_en IS NOT NULL AND TRIM(name_en) != ''
        """
        for row in self.get_rows(items_query, params):
            name = str(row[0])
            name_en = str(row[1]).strip()
            if name and name_en:
                translations[name] = name_en

        remaining = [name for name in names if name not in translations]
        if not remaining:
            return translations

        placeholders_log, params_log = _sql_in_clause(remaining, "l")
        log_query = f"""
            SELECT name, MIN(name_en)
            FROM food_log
            WHERE name IN ({placeholders_log})
              AND name_en IS NOT NULL AND TRIM(name_en) != ''
            GROUP BY name
        """
        for row in self.get_rows(log_query, params_log):
            name = str(row[0])
            name_en = str(row[1]).strip()
            if name and name_en:
                translations[name] = name_en

        return translations
```

</details>

### ⚙️ Method `save_recipe`

```python
def save_recipe(self, name: str, ingredients: list[RecipeIngredientInput], *, recipe_id: int | None = None, name_en: str | None = None, is_drink: bool = False) -> int | None
```

Create or update a recipe and replace its ingredients.

Args:

- `name` (`str`): Recipe name (unique).
- `ingredients` (`list[RecipeIngredientInput]`): Full composition to store.
- `recipe_id` (`int | None`): Existing recipe to update; `None` inserts new.
- `name_en` (`str | None`): English name. Defaults to `None`.
- `is_drink` (`bool`): Whether the dish is a drink. Defaults to `False`.

Returns:

- `int | None`: Recipe `_id` on success, or `None` on failure.

<details>
<summary>Code:</summary>

```python
def save_recipe(
        self,
        name: str,
        ingredients: list[RecipeIngredientInput],
        *,
        recipe_id: int | None = None,
        name_en: str | None = None,
        is_drink: bool = False,
    ) -> int | None:
        nutrition = calculate_recipe_nutrition(ingredients)
        try:
            with self.sql_transaction():
                if recipe_id is None:
                    if not self.execute_simple_query(
                        """
                        INSERT INTO recipes (
                            name, name_en, is_drink, calories_per_100g, total_weight
                        )
                        VALUES (
                            :name, :name_en, :is_drink, :calories_per_100g, :total_weight
                        )
                        """,
                        {
                            "name": name,
                            "name_en": name_en,
                            "is_drink": 1 if is_drink else 0,
                            "calories_per_100g": nutrition.calories_per_100g,
                            "total_weight": nutrition.total_weight if nutrition.total_weight > 0 else None,
                        },
                    ):
                        _raise_runtime_error(f"Failed to insert recipe {name!r}")
                    id_rows = self.get_rows("SELECT last_insert_rowid()")
                    if not id_rows or id_rows[0][0] is None:
                        _raise_runtime_error("Failed to read new recipe id")
                    recipe_id = int(id_rows[0][0])
                else:
                    if not self.execute_simple_query(
                        """
                        UPDATE recipes
                        SET name = :name, name_en = :name_en, is_drink = :is_drink,
                            calories_per_100g = :calories_per_100g, total_weight = :total_weight
                        WHERE _id = :id
                        """,
                        {
                            "id": recipe_id,
                            "name": name,
                            "name_en": name_en,
                            "is_drink": 1 if is_drink else 0,
                            "calories_per_100g": nutrition.calories_per_100g,
                            "total_weight": nutrition.total_weight if nutrition.total_weight > 0 else None,
                        },
                    ):
                        _raise_runtime_error(f"Failed to update recipe id={recipe_id}")
                    if not self.execute_simple_query(
                        "DELETE FROM recipe_ingredients WHERE recipe_id = :recipe_id",
                        {"recipe_id": recipe_id},
                    ):
                        _raise_runtime_error(f"Failed to clear ingredients for recipe id={recipe_id}")

                for sort_order, ingredient in enumerate(ingredients):
                    if not self.execute_simple_query(
                        """
                        INSERT INTO recipe_ingredients (
                            recipe_id, name, name_en, weight, calories_per_100g,
                            portion_calories, is_drink, sort_order
                        )
                        VALUES (
                            :recipe_id, :name, :name_en, :weight, :calories_per_100g,
                            :portion_calories, :is_drink, :sort_order
                        )
                        """,
                        {
                            "recipe_id": recipe_id,
                            "name": ingredient.name,
                            "name_en": ingredient.name_en,
                            "weight": ingredient.weight,
                            "calories_per_100g": ingredient.calories_per_100g,
                            "portion_calories": ingredient.portion_calories,
                            "is_drink": 1 if ingredient.is_drink else 0,
                            "sort_order": sort_order,
                        },
                    ):
                        _raise_runtime_error(f"Failed to insert ingredient {ingredient.name!r}")
        except Exception:
            return None
        else:
            return recipe_id
```

</details>

### ⚙️ Method `update_food_item`

```python
def update_food_item(self, food_item_id: int, name: str, name_en: str | None = None, *, is_drink: bool = False, calories_per_100g: float | None = None, default_portion_weight: float | None = None, default_portion_calories: float | None = None, icon_lucide: str | None = None, update_icon_lucide: bool = False) -> bool
```

Update a food item.

Args:

- `food_item_id` (`int`): Food item ID.
- `name` (`str`): Food item name.
- `name_en` (`str | None`): English name. Defaults to `None`.
- `is_drink` (`bool`): Whether it's a drink. Defaults to `False`.
- `calories_per_100g` (`float | None`): Calories per 100g. Defaults to `None`.
- `default_portion_weight` (`float | None`): Default portion weight. Defaults to `None`.
- `default_portion_calories` (`float | None`): Default portion calories. Defaults to `None`.
- `icon_lucide` (`str | None`): Lucide icon ID when `update_icon_lucide` is set.
- `update_icon_lucide` (`bool`): Whether to write `icon_lucide`. Defaults to `False`.

Returns:

- `bool`: `True` if successful, `False` otherwise.

<details>
<summary>Code:</summary>

```python
def update_food_item(
        self,
        food_item_id: int,
        name: str,
        name_en: str | None = None,
        *,
        is_drink: bool = False,
        calories_per_100g: float | None = None,
        default_portion_weight: float | None = None,
        default_portion_calories: float | None = None,
        icon_lucide: str | None = None,
        update_icon_lucide: bool = False,
    ) -> bool:
        if update_icon_lucide:
            query = """
                UPDATE food_items
                SET name = :name, name_en = :name_en, is_drink = :is_drink,
                    calories_per_100g = :calories_per_100g,
                    default_portion_weight = :default_portion_weight,
                    default_portion_calories = :default_portion_calories,
                    icon_lucide = :icon_lucide
                WHERE _id = :id
            """
            params = {
                "id": food_item_id,
                "name": name,
                "name_en": name_en,
                "is_drink": 1 if is_drink else 0,
                "calories_per_100g": calories_per_100g,
                "default_portion_weight": default_portion_weight,
                "default_portion_calories": default_portion_calories,
                "icon_lucide": icon_lucide,
            }
        else:
            query = """
                UPDATE food_items
                SET name = :name, name_en = :name_en, is_drink = :is_drink,
                    calories_per_100g = :calories_per_100g,
                    default_portion_weight = :default_portion_weight,
                    default_portion_calories = :default_portion_calories
                WHERE _id = :id
            """
            params = {
                "id": food_item_id,
                "name": name,
                "name_en": name_en,
                "is_drink": 1 if is_drink else 0,
                "calories_per_100g": calories_per_100g,
                "default_portion_weight": default_portion_weight,
                "default_portion_calories": default_portion_calories,
            }
        return self.execute_simple_query(query, params)
```

</details>

### ⚙️ Method `update_food_item_icon_lucide_by_name`

```python
def update_food_item_icon_lucide_by_name(self, name: str, icon_lucide: str) -> bool
```

Set `icon_lucide` for a catalog item that still has an empty icon.

Args:

- `name` (`str`): Exact food item name.
- `icon_lucide` (`str`): Lucide icon ID.

Returns:

- `bool`: `True` if successful, `False` otherwise.

<details>
<summary>Code:</summary>

```python
def update_food_item_icon_lucide_by_name(self, name: str, icon_lucide: str) -> bool:
        return self.execute_simple_query(
            """
            UPDATE food_items
            SET icon_lucide = :icon_lucide
            WHERE name = :name
              AND (icon_lucide IS NULL OR TRIM(icon_lucide) = '')
            """,
            {"name": name, "icon_lucide": icon_lucide},
        )
```

</details>

### ⚙️ Method `update_food_log_calories`

```python
def update_food_log_calories(self, record_id: int, calories_per_100g: float | None) -> bool
```

Update `calories_per_100g` on a food log row without changing weight.

Args:

- `record_id` (`int`): Food log primary key.
- `calories_per_100g` (`float | None`): Calories per 100 g.

Returns:

- `bool`: `True` if successful, `False` otherwise.

<details>
<summary>Code:</summary>

```python
def update_food_log_calories(
        self,
        record_id: int,
        calories_per_100g: float | None,
    ) -> bool:
        return self.execute_simple_query(
            """
            UPDATE food_log
            SET calories_per_100g = :calories_per_100g
            WHERE _id = :id
            """,
            {
                "id": record_id,
                "calories_per_100g": calories_per_100g,
            },
        )
```

</details>

### ⚙️ Method `update_food_log_name_en_by_name`

```python
def update_food_log_name_en_by_name(self, name: str, name_en: str) -> bool
```

Set English name for all food_log rows with this name and empty name_en.

Args:

- `name` (`str`): Food name (must match stored value).
- `name_en` (`str`): English translation.

Returns:

- `bool`: `True` if the update succeeded.

<details>
<summary>Code:</summary>

```python
def update_food_log_name_en_by_name(self, name: str, name_en: str) -> bool:
        query = """
            UPDATE food_log
            SET name_en = :name_en
            WHERE name = :name
              AND (name_en IS NULL OR TRIM(name_en) = '')
        """
        return self.execute_simple_query(query, {"name": name, "name_en": name_en})
```

</details>

### ⚙️ Method `update_food_log_record`

```python
def update_food_log_record(self, record_id: int, date: str, calories_per_100g: float | None = None, name: str | None = None, name_en: str | None = None, weight: float | None = None, *, is_drink: bool = False) -> bool
```

Update a food log record.

Args:

- `record_id` (`int`): Record ID.
- `date` (`str`): Date in YYYY-MM-DD format.
- `calories_per_100g` (`float | None`): Calories per 100g. Defaults to `None`.
- `name` (`str | None`): Food name. Defaults to `None`.
- `name_en` (`str | None`): English food name. Defaults to `None`.
- `weight` (`float | None`): Weight in grams. Defaults to `None`.
- `is_drink` (`bool`): Whether it's a drink. Defaults to `False`.

Returns:

- `bool`: `True` if successful, `False` otherwise.

<details>
<summary>Code:</summary>

```python
def update_food_log_record(
        self,
        record_id: int,
        date: str,
        calories_per_100g: float | None = None,
        name: str | None = None,
        name_en: str | None = None,
        weight: float | None = None,
        *,
        is_drink: bool = False,
    ) -> bool:
        query = """
            UPDATE food_log
            SET date = :date, weight = :weight, calories_per_100g = :calories_per_100g,
                name = :name, name_en = :name_en, is_drink = :is_drink
            WHERE _id = :id
        """
        params = {
            "id": record_id,
            "date": date,
            "weight": weight,
            "calories_per_100g": calories_per_100g,
            "name": name,
            "name_en": name_en,
            "is_drink": 1 if is_drink else 0,
        }
        return self.execute_simple_query(query, params)
```

</details>

### ⚙️ Method `update_food_log_records_date`

```python
def update_food_log_records_date(self, record_ids: list[int], date: str) -> bool
```

Set the same calendar date on many food_log rows (only the `date` column).

Args:

- `record_ids` (`list[int]`): Food log primary keys to update.
- `date` (`str`): New date in YYYY-MM-DD format.

Returns:

- `bool`: `True` if every update succeeded.

<details>
<summary>Code:</summary>

```python
def update_food_log_records_date(self, record_ids: list[int], date: str) -> bool:
        if not record_ids:
            return True
        try:
            with self.sql_transaction():
                for record_id in record_ids:
                    if not self.execute_simple_query(
                        "UPDATE food_log SET date = :date WHERE _id = :id",
                        {"date": date, "id": record_id},
                    ):
                        msg = f"Failed to update food_log date for id={record_id}"
                        _raise_runtime_error(msg)
        except Exception:
            return False
        else:
            return True
```

</details>

### ⚙️ Method `update_food_log_weight`

```python
def update_food_log_weight(self, record_id: int, weight: float | None) -> bool
```

Update only weight for a food log record.

<details>
<summary>Code:</summary>

```python
def update_food_log_weight(
        self,
        record_id: int,
        weight: float | None,
    ) -> bool:
        return self.execute_simple_query(
            """
            UPDATE food_log
            SET weight = :weight
            WHERE _id = :id
            """,
            {"id": record_id, "weight": weight},
        )
```

</details>

### ⚙️ Method `update_food_log_weight_and_calories`

```python
def update_food_log_weight_and_calories(self, record_id: int, weight: float | None, calories_per_100g: float | None) -> bool
```

Update only weight and calories_per_100g for a food log record.

Args:

- `record_id` (`int`): Record ID.
- `weight` (`float | None`): Weight in grams.
- `calories_per_100g` (`float | None`): Calories per 100g.

Returns:

- `bool`: `True` if successful, `False` otherwise.

<details>
<summary>Code:</summary>

```python
def update_food_log_weight_and_calories(
        self,
        record_id: int,
        weight: float | None,
        calories_per_100g: float | None,
    ) -> bool:
        query = """
            UPDATE food_log
            SET weight = :weight, calories_per_100g = :calories_per_100g
            WHERE _id = :id
        """
        params = {
            "id": record_id,
            "weight": weight,
            "calories_per_100g": calories_per_100g,
        }
        return self.execute_simple_query(query, params)
```

</details>

### ⚙️ Method `upsert_food_day_nutrition_analysis`

```python
def upsert_food_day_nutrition_analysis(self, analysis: FoodDayMacrosAnalysis) -> bool
```

Insert or replace a day macros analysis row.

Args:

- `analysis` (`FoodDayMacrosAnalysis`): Values to persist.

Returns:

- `bool`: `True` when the write succeeded.

<details>
<summary>Code:</summary>

```python
def upsert_food_day_nutrition_analysis(self, analysis: FoodDayMacrosAnalysis) -> bool:
        return self.execute_simple_query(
            """
            INSERT INTO food_day_nutrition_analysis (
                date, protein_g, fat_g, carb_g, kcal,
                norm_protein_g, norm_fat_g, norm_carb_g, norm_kcal,
                verdict, notes, verdict_en, notes_en, input_hash, analyzed_at, prompt_key,
                fiber_g, norm_fiber_g
            ) VALUES (
                :date, :protein_g, :fat_g, :carb_g, :kcal,
                :norm_protein_g, :norm_fat_g, :norm_carb_g, :norm_kcal,
                :verdict, :notes, :verdict_en, :notes_en, :input_hash, :analyzed_at, :prompt_key,
                :fiber_g, :norm_fiber_g
            )
            ON CONFLICT(date) DO UPDATE SET
                protein_g = excluded.protein_g,
                fat_g = excluded.fat_g,
                carb_g = excluded.carb_g,
                kcal = excluded.kcal,
                norm_protein_g = excluded.norm_protein_g,
                norm_fat_g = excluded.norm_fat_g,
                norm_carb_g = excluded.norm_carb_g,
                norm_kcal = excluded.norm_kcal,
                verdict = excluded.verdict,
                notes = excluded.notes,
                verdict_en = excluded.verdict_en,
                notes_en = excluded.notes_en,
                input_hash = excluded.input_hash,
                analyzed_at = excluded.analyzed_at,
                prompt_key = excluded.prompt_key,
                fiber_g = excluded.fiber_g,
                norm_fiber_g = excluded.norm_fiber_g
            """,
            {
                "date": analysis.date,
                "protein_g": analysis.protein_g,
                "fat_g": analysis.fat_g,
                "carb_g": analysis.carb_g,
                "kcal": analysis.kcal,
                "norm_protein_g": analysis.norm_protein_g,
                "norm_fat_g": analysis.norm_fat_g,
                "norm_carb_g": analysis.norm_carb_g,
                "norm_kcal": analysis.norm_kcal,
                "verdict": analysis.verdict,
                "notes": analysis.notes,
                "verdict_en": analysis.verdict_en,
                "notes_en": analysis.notes_en,
                "input_hash": analysis.input_hash,
                "analyzed_at": analysis.analyzed_at,
                "prompt_key": analysis.prompt_key or day_macros_prompt_key(),
                "fiber_g": analysis.fiber_g,
                "norm_fiber_g": analysis.norm_fiber_g,
            },
        )
```

</details>

### ⚙️ Method `upsert_food_range_nutrition_analysis`

```python
def upsert_food_range_nutrition_analysis(self, analysis: FoodRangeMacrosAnalysis) -> bool
```

Insert or replace a multi-day macros summary row.

<details>
<summary>Code:</summary>

```python
def upsert_food_range_nutrition_analysis(self, analysis: FoodRangeMacrosAnalysis) -> bool:
        return self.execute_simple_query(
            """
            INSERT INTO food_range_nutrition_analysis (
                date_from, date_to, verdict, notes, verdict_en, notes_en,
                input_hash, analyzed_at, prompt_key
            ) VALUES (
                :date_from, :date_to, :verdict, :notes, :verdict_en, :notes_en,
                :input_hash, :analyzed_at, :prompt_key
            )
            ON CONFLICT(date_from, date_to) DO UPDATE SET
                verdict = excluded.verdict,
                notes = excluded.notes,
                verdict_en = excluded.verdict_en,
                notes_en = excluded.notes_en,
                input_hash = excluded.input_hash,
                analyzed_at = excluded.analyzed_at,
                prompt_key = excluded.prompt_key
            """,
            {
                "date_from": analysis.date_from,
                "date_to": analysis.date_to,
                "verdict": analysis.verdict,
                "notes": analysis.notes,
                "verdict_en": analysis.verdict_en,
                "notes_en": analysis.notes_en,
                "input_hash": analysis.input_hash,
                "analyzed_at": analysis.analyzed_at,
                "prompt_key": analysis.prompt_key or range_macros_prompt_key(),
            },
        )
```

</details>

## 🏛️ Class `FoodAutocompleteEntry`

```python
class FoodAutocompleteEntry
```

Name pair used by food name autocomplete.

<details>
<summary>Code:</summary>

```python
class FoodAutocompleteEntry:

    name: str
    name_en: str | None
    is_recipe: bool = False
    is_food_item: bool = False
    is_drink: bool = False
    calories_per_100g: float | None = None
    icon_lucide: str | None = None
```

</details>

## 🏛️ Class `FoodItemByNameRow`

```python
class FoodItemByNameRow
```

Row from `food_items` for lookups by exact name.

<details>
<summary>Code:</summary>

```python
class FoodItemByNameRow:

    id: int
    name: str
    name_en: str | None
    is_drink: bool
    calories_per_100g: float | None
    default_portion_weight: float | None
    default_portion_calories: float | None
```

</details>

## 🏛️ Class `FoodLogItemByNameRow`

```python
class FoodLogItemByNameRow
```

Row from `food_log` (most recent) for lookups by exact name.

<details>
<summary>Code:</summary>

```python
class FoodLogItemByNameRow:

    name: str | None
    name_en: str | None
    is_drink: bool
    calories_per_100g: float | None
    weight: float | None
```

</details>

## 🏛️ Class `RecipeIngredientRow`

```python
class RecipeIngredientRow
```

One stored ingredient of a recipe.

<details>
<summary>Code:</summary>

```python
class RecipeIngredientRow:

    id: int
    recipe_id: int
    name: str
    name_en: str | None
    weight: float | None
    calories_per_100g: float | None
    portion_calories: float | None
    is_drink: bool
    sort_order: int
```

</details>

## 🏛️ Class `RecipeRow`

```python
class RecipeRow
```

Row from `recipes` for list and lookup.

<details>
<summary>Code:</summary>

```python
class RecipeRow:

    id: int
    name: str
    name_en: str | None
    is_drink: bool
    calories_per_100g: float | None
    total_weight: float | None
```

</details>

## 🔧 Function `merge_food_autocomplete_entries`

```python
def merge_food_autocomplete_entries(primary: list[FoodAutocompleteEntry], secondary: list[FoodAutocompleteEntry], *extra: list[FoodAutocompleteEntry]) -> list[FoodAutocompleteEntry]
```

Merge autocomplete entries, keeping primary order and filling empty English names.

Names are matched case-insensitively so a catalog item and a log row with the
same spelling share one dropdown row. Catalog (`is_food_item`) spelling and
Lucide icon win over a log-only row. Later lists can still set `is_recipe` /
recipe calories. `is_food_item` and `is_drink` are combined with OR.

<details>
<summary>Code:</summary>

```python
def merge_food_autocomplete_entries(
    primary: list[FoodAutocompleteEntry],
    secondary: list[FoodAutocompleteEntry],
    *extra: list[FoodAutocompleteEntry],
) -> list[FoodAutocompleteEntry]:
    merged: dict[str, FoodAutocompleteEntry] = {}
    for group in (primary, secondary, *extra):
        for entry in group:
            key = entry.name.casefold()
            existing = merged.get(key)
            if existing is None:
                merged[key] = entry
                continue
            # Prefer the catalog name when a food-items row meets a log-only row.
            canonical_name = entry.name if entry.is_food_item and not existing.is_food_item else existing.name
            if entry.is_food_item and entry.name_en is not None:
                name_en = entry.name_en
            else:
                name_en = existing.name_en if existing.name_en is not None else entry.name_en
            is_recipe = existing.is_recipe or entry.is_recipe
            calories = entry.calories_per_100g if entry.is_recipe else existing.calories_per_100g
            if entry.is_recipe and entry.calories_per_100g is not None:
                calories = entry.calories_per_100g
            elif existing.calories_per_100g is not None and not entry.is_recipe:
                calories = existing.calories_per_100g
            icon_lucide = existing.icon_lucide or entry.icon_lucide
            if entry.is_food_item and entry.icon_lucide:
                icon_lucide = entry.icon_lucide
            merged[key] = FoodAutocompleteEntry(
                name=canonical_name,
                name_en=name_en,
                is_recipe=is_recipe,
                is_food_item=existing.is_food_item or entry.is_food_item,
                is_drink=existing.is_drink or entry.is_drink,
                calories_per_100g=calories,
                icon_lucide=icon_lucide,
            )
    return list(merged.values())
```

</details>
