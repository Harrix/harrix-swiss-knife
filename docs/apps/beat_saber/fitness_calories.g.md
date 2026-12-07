---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `fitness_calories.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `beat_saber_kcal_by_day`](#-function-beat_saber_kcal_by_day)
- [🔧 Function `resolve_fitness_db_path`](#-function-resolve_fitness_db_path)

</details>

## 🔧 Function `beat_saber_kcal_by_day`

```python
def beat_saber_kcal_by_day(fitness_db: Path | None, *, exercise_name: str = FITNESS_CALORIES_EXERCISE_NAME) -> dict[date, int]
```

Return `{day: kcal}` for the Oculus Move exercise, rounded to integers.

Opens Fitness read-only. Missing file, SQL errors, or no matching rows yield `{}`.

<details>
<summary>Code:</summary>

```python
def beat_saber_kcal_by_day(
    fitness_db: Path | None,
    *,
    exercise_name: str = FITNESS_CALORIES_EXERCISE_NAME,
) -> dict[date, int]:
    if fitness_db is None or not fitness_db.is_file():
        return {}
    needle = exercise_name.strip()
    if not needle:
        return {}
    try:
        connection = sqlite3.connect(str(fitness_db))
        try:
            connection.execute("PRAGMA query_only = ON")
            rows = connection.execute(
                """
                SELECT p.date,
                       SUM(p.value * e.calories_per_unit * COALESCE(t.calories_modifier, 1.0))
                FROM process p
                JOIN exercises e ON p._id_exercises = e._id
                LEFT JOIN types t ON p._id_types = t._id AND t._id_exercises = e._id
                WHERE LOWER(e.name) = LOWER(?)
                  AND e.calories_per_unit > 0
                  AND p.date IS NOT NULL
                GROUP BY p.date
                ORDER BY p.date ASC
                """,
                (needle,),
            ).fetchall()
        finally:
            connection.close()
    except sqlite3.Error:
        return {}

    result: dict[date, int] = {}
    for raw_day, raw_kcal in rows:
        if raw_day is None or raw_kcal is None:
            continue
        try:
            day = date.fromisoformat(str(raw_day)[:10])
            kcal = round(float(raw_kcal))
        except (TypeError, ValueError):
            continue
        if kcal > 0:
            result[day] = kcal
    return result
```

</details>

## 🔧 Function `resolve_fitness_db_path`

```python
def resolve_fitness_db_path(config: dict[str, Any]) -> Path | None
```

Return the Fitness SQLite path from config when the file exists.

<details>
<summary>Code:</summary>

```python
def resolve_fitness_db_path(config: dict[str, Any]) -> Path | None:
    raw = str(config.get("sqlite_fitness") or "").strip()
    if not raw:
        return None
    path = Path(raw)
    return path if path.is_file() else None
```

</details>
