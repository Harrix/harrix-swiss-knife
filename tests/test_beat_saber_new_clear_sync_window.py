"""Tests for New-badge sync window (last N syncs per device)."""

from __future__ import annotations

import sqlite3
from pathlib import Path

import pytest
from PySide6.QtWidgets import QApplication

from harrix_swiss_knife.apps.beat_saber.database_manager import DatabaseManager
from harrix_swiss_knife.apps.common.apps_config import (
    BEAT_SABER_NEW_CLEAR_SYNC_WINDOW_KEY,
    DEFAULT_BEAT_SABER_NEW_CLEAR_SYNC_WINDOW,
    get_beat_saber_new_clear_sync_window,
)


@pytest.fixture
def qapp() -> QApplication:
    """Ensure a QApplication exists for Qt SQL driver access in tests."""
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    assert isinstance(app, QApplication)
    return app


def test_get_beat_saber_new_clear_sync_window_defaults_and_clamps() -> None:
    assert get_beat_saber_new_clear_sync_window({}) == DEFAULT_BEAT_SABER_NEW_CLEAR_SYNC_WINDOW
    assert get_beat_saber_new_clear_sync_window({BEAT_SABER_NEW_CLEAR_SYNC_WINDOW_KEY: 0}) == 1
    assert get_beat_saber_new_clear_sync_window({BEAT_SABER_NEW_CLEAR_SYNC_WINDOW_KEY: 99}) == 30
    assert get_beat_saber_new_clear_sync_window({BEAT_SABER_NEW_CLEAR_SYNC_WINDOW_KEY: "2"}) == 2
    assert get_beat_saber_new_clear_sync_window({BEAT_SABER_NEW_CLEAR_SYNC_WINDOW_KEY: "x"}) == 3


def test_recent_sync_window_is_separate_per_source(tmp_path: Path, qapp: QApplication) -> None:  # noqa: ARG001
    db_path = _create_db(tmp_path)
    with sqlite3.connect(db_path) as conn:
        conn.execute(
            """
            INSERT INTO songs (level_id, title, pack, is_official, cover_url)
            VALUES ('SongB', 'Song B', 'Pack', 1, '')
            """
        )
        conn.execute(
            """
            INSERT INTO sync_runs (_id, source, observed_at, backup_path, note) VALUES
                (1, 'pc', '2026-12-01T00:00:00+00:00', '', ''),
                (2, 'pc', '2026-12-02T00:00:00+00:00', '', ''),
                (3, 'quest', '2026-12-03T00:00:00+00:00', '', ''),
                (4, 'quest', '2026-12-04T00:00:00+00:00', '', '')
            """
        )
        conn.execute(
            """
            INSERT INTO clears_current (
                level_id, characteristic, difficulty, source,
                max_rank, rank_name, full_combo, high_score, play_count, observed_at, sync_run_id
            ) VALUES
                ('SongB', 'Standard', 0, 'pc', 6, 'SS', 1, 100000, 1, '2026-12-01T00:00:00+00:00', 1),
                ('SongB', 'Standard', 0, 'quest', 6, 'SS', 1, 100000, 1, '2026-12-03T00:00:00+00:00', 3)
            """
        )
        conn.commit()

    db = DatabaseManager(str(db_path))
    db.new_clear_sync_window = 1
    detail = db.song_detail("SongB")
    assert detail is not None
    assert len(detail.charts) >= 1
    chart = next(row for row in detail.charts if row.difficulty == 0)
    assert chart.pc is not None
    assert chart.pc.is_new is False
    assert chart.quest is not None
    assert chart.quest.is_new is False

    db.new_clear_sync_window = 2
    detail = db.song_detail("SongB")
    assert detail is not None
    chart = next(row for row in detail.charts if row.difficulty == 0)
    assert chart.pc is not None
    assert chart.pc.is_new is True
    assert chart.quest is not None
    assert chart.quest.is_new is True
    db.close()


def test_recent_sync_window_marks_new_across_last_n_pc_syncs(tmp_path: Path, qapp: QApplication) -> None:  # noqa: ARG001
    db_path = _create_db(tmp_path)
    with sqlite3.connect(db_path) as conn:
        conn.execute(
            """
            INSERT INTO songs (level_id, title, pack, is_official, cover_url)
            VALUES ('SongA', 'Song A', 'Pack', 1, '')
            """
        )
        for sync_id in (1, 2, 3, 4):
            conn.execute(
                """
                INSERT INTO sync_runs (_id, source, observed_at, backup_path, note)
                VALUES (?, 'pc', ?, '', '')
                """,
                (sync_id, f"2026-12-0{sync_id}T00:00:00+00:00"),
            )
        conn.execute(
            """
            INSERT INTO clears_current (
                level_id, characteristic, difficulty, source,
                max_rank, rank_name, full_combo, high_score, play_count, observed_at, sync_run_id
            ) VALUES
                ('SongA', 'Standard', 0, 'pc', 6, 'SS', 1, 100000, 1, '2026-12-01T00:00:00+00:00', 1),
                ('SongA', 'Standard', 1, 'pc', 6, 'SS', 1, 100000, 1, '2026-12-02T00:00:00+00:00', 2),
                ('SongA', 'Standard', 2, 'pc', 6, 'SS', 1, 100000, 1, '2026-12-03T00:00:00+00:00', 3),
                ('SongA', 'Standard', 3, 'pc', 6, 'SS', 1, 100000, 1, '2026-12-04T00:00:00+00:00', 4)
            """
        )
        conn.commit()

    db = DatabaseManager(str(db_path))
    db.new_clear_sync_window = 1
    recent = db.recent_sync_run_ids_by_source()
    assert recent["pc"] == frozenset({4})
    detail = db.song_detail("SongA")
    assert detail is not None
    charts = {row.difficulty: row for row in detail.charts}
    assert charts[0].pc is not None
    assert charts[0].pc.is_new is False
    assert charts[3].pc is not None
    assert charts[3].pc.is_new is True

    db.new_clear_sync_window = 3
    recent = db.recent_sync_run_ids_by_source()
    assert recent["pc"] == frozenset({2, 3, 4})
    detail = db.song_detail("SongA")
    assert detail is not None
    charts = {row.difficulty: row for row in detail.charts}
    assert charts[0].pc is not None
    assert charts[0].pc.is_new is False
    assert charts[1].pc is not None
    assert charts[1].pc.is_new is True
    assert charts[3].pc is not None
    assert charts[3].pc.is_new is True
    db.close()


def _create_db(tmp_path: Path) -> Path:
    recover = Path("src/harrix_swiss_knife/apps/beat_saber/recover.sql")
    db_path = tmp_path / "beat_saber.db"
    with sqlite3.connect(db_path) as conn:
        conn.executescript(recover.read_text(encoding="utf-8"))
        conn.commit()
    return db_path
