"""Tests for the Beat Saber clear-goal screenshot requirement."""

from __future__ import annotations

import sqlite3
from pathlib import Path

import pytest
from PySide6.QtWidgets import QApplication

from harrix_swiss_knife.apps.beat_saber.database_manager import DatabaseManager
from harrix_swiss_knife.beat_saber_saves.clear_goal import (
    clear_goal_require_screenshot_from_config,
    clear_status_kind,
)


@pytest.fixture
def qapp() -> QApplication:
    """Ensure a QApplication exists for Qt SQL driver access in tests."""
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    assert isinstance(app, QApplication)
    return app


def test_clear_goal_report_counts_screenshot_presence(tmp_path: Path, qapp: QApplication) -> None:  # noqa: ARG001
    db_path = _create_db(tmp_path)
    _seed_clear(db_path)
    shot = tmp_path / "beat_saber_img" / "places" / "quest.avif"
    shot.parent.mkdir(parents=True)
    shot.write_bytes(b"avif")
    with sqlite3.connect(db_path) as conn:
        conn.execute(
            """
            INSERT INTO leaderboard_places (
                level_id, characteristic, difficulty, source, place, score, observed_at, screenshot_relpath
            ) VALUES ('BeatSaber', 'Standard', 4, 'quest', 3, 500000, '2026-12-05T10:00:00+03:00', ?)
            """,
            ("beat_saber_img/places/quest.avif",),
        )
        conn.commit()

    db = DatabaseManager(str(db_path))
    plain = db.clear_goal_report(clear_goal="any_clear")
    required = db.clear_goal_report(clear_goal="any_clear", require_screenshot=True)
    assert plain.standard_charts["quest"].done == 1
    assert required.standard_charts["quest"].done == 1

    shot.unlink()
    missing = db.clear_goal_report(clear_goal="any_clear", require_screenshot=True)
    assert missing.standard_charts["quest"].done == 0
    rows = db.list_missing(
        source="quest",
        difficulty=4,
        require_fc=False,
        search="",
        clear_goal="any_clear",
        require_screenshot=True,
    )
    assert rows
    assert rows[0][3] == "goal not met (no screenshot)"
    summary = db.summary_stats(clear_goal="any_clear", require_screenshot=True)
    assert summary.missing_standard == 5
    db.close()


def test_clear_goal_require_screenshot_from_config() -> None:
    assert clear_goal_require_screenshot_from_config(None) is False
    assert clear_goal_require_screenshot_from_config({}) is False
    assert clear_goal_require_screenshot_from_config({"beat_saber_clear_goal_require_screenshot": True}) is True
    assert clear_goal_require_screenshot_from_config({"beat_saber_clear_goal_require_screenshot": "on"}) is True


def test_clear_status_kind_requires_screenshot_when_enabled() -> None:
    assert (
        clear_status_kind(
            difficulty=4,
            rank_name="SS",
            full_combo=True,
            goal="any_clear",
            require_screenshot=True,
            has_screenshot=False,
        )
        == "short"
    )
    assert (
        clear_status_kind(
            difficulty=4,
            rank_name="SS",
            full_combo=True,
            goal="any_clear",
            require_screenshot=True,
            has_screenshot=True,
        )
        == "perfect"
    )


def _create_db(tmp_path: Path) -> Path:
    recover = Path("src/harrix_swiss_knife/apps/beat_saber/recover.sql")
    db_path = tmp_path / "beat_saber.db"
    with sqlite3.connect(db_path) as conn:
        conn.executescript(recover.read_text(encoding="utf-8"))
        conn.commit()
    return db_path


def _seed_clear(db_path: Path) -> None:
    with sqlite3.connect(db_path) as conn:
        conn.execute(
            """
            INSERT INTO songs (level_id, title, pack, is_official, cover_url)
            VALUES ('BeatSaber', 'Beat Saber', 'OST 1', 1, '')
            """
        )
        conn.execute(
            """
            INSERT INTO clears_current (
                level_id, characteristic, difficulty, source,
                max_rank, rank_name, full_combo, high_score, play_count, observed_at, sync_run_id
            ) VALUES ('BeatSaber', 'Standard', 4, 'quest', 6, 'SS', 1, 500000, 1, ?, 1)
            """,
            ("2026-12-05T10:00:00+03:00",),
        )
        conn.commit()
