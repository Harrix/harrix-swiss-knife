"""Tests for Beat Saber calorie heatmap data from Fitness."""

from __future__ import annotations

import sqlite3
from datetime import date
from pathlib import Path

from harrix_swiss_knife.apps.beat_saber.fitness_calories import (
    beat_saber_kcal_by_day,
    resolve_fitness_db_path,
)


def test_beat_saber_kcal_by_day_aggregates_and_is_case_insensitive(tmp_path: Path) -> None:
    db_path = tmp_path / "fitness.db"
    _create_fitness_db(db_path)

    by_day = beat_saber_kcal_by_day(db_path)
    assert by_day == {
        date(2026, 1, 10): 350,  # 200*1 + 100*1.5
        date(2026, 1, 11): 80,
    }


def test_beat_saber_kcal_by_day_missing_path_returns_empty() -> None:
    assert beat_saber_kcal_by_day(None) == {}
    assert beat_saber_kcal_by_day(Path("missing-fitness.db")) == {}


def test_resolve_fitness_db_path_requires_existing_file(tmp_path: Path) -> None:
    missing = tmp_path / "missing.db"
    assert resolve_fitness_db_path({"sqlite_fitness": str(missing)}) is None
    existing = tmp_path / "fitness.db"
    existing.write_bytes(b"")
    assert resolve_fitness_db_path({"sqlite_fitness": str(existing)}) == existing
    assert resolve_fitness_db_path({}) is None


def _create_fitness_db(path: Path) -> None:
    connection = sqlite3.connect(str(path))
    try:
        connection.executescript(
            """
            CREATE TABLE exercises (
                _id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                unit TEXT,
                is_type_required INTEGER NOT NULL DEFAULT 0,
                calories_per_unit REAL DEFAULT 0,
                name_local TEXT,
                is_favorite INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE types (
                _id INTEGER PRIMARY KEY AUTOINCREMENT,
                _id_exercises INTEGER NOT NULL,
                type TEXT NOT NULL,
                calories_modifier REAL DEFAULT 1.0,
                name_local TEXT
            );
            CREATE TABLE process (
                _id INTEGER PRIMARY KEY AUTOINCREMENT,
                _id_exercises INTEGER NOT NULL,
                _id_types INTEGER NOT NULL,
                value TEXT NOT NULL,
                date TEXT NOT NULL
            );
            """
        )
        connection.execute(
            "INSERT INTO exercises (_id, name, unit, calories_per_unit) VALUES (1, 'oculus move', 'kcal', 1.0)"
        )
        connection.execute(
            "INSERT INTO exercises (_id, name, unit, calories_per_unit) VALUES (2, 'Steps', 'steps', 0.04)"
        )
        connection.execute(
            "INSERT INTO types (_id, _id_exercises, type, calories_modifier) VALUES (1, 1, 'Session', 1.0)"
        )
        connection.execute("INSERT INTO types (_id, _id_exercises, type, calories_modifier) VALUES (2, 1, 'Hard', 1.5)")
        connection.execute(
            "INSERT INTO process (_id_exercises, _id_types, value, date) VALUES (1, 1, '200', '2026-01-10')"
        )
        connection.execute(
            "INSERT INTO process (_id_exercises, _id_types, value, date) VALUES (1, 2, '100', '2026-01-10')"
        )
        connection.execute(
            "INSERT INTO process (_id_exercises, _id_types, value, date) VALUES (1, 1, '80', '2026-01-11')"
        )
        connection.execute(
            "INSERT INTO process (_id_exercises, _id_types, value, date) VALUES (2, 1, '5000', '2026-01-10')"
        )
        connection.commit()
    finally:
        connection.close()
