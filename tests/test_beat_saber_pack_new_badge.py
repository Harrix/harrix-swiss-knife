"""Tests for album New badges including non-Standard charts."""

from __future__ import annotations

import sqlite3
from pathlib import Path

import pytest
from PySide6.QtWidgets import QApplication

from harrix_swiss_knife.apps.beat_saber.database_manager import DatabaseManager


@pytest.fixture
def qapp() -> QApplication:
    """Ensure a QApplication exists for Qt SQL driver access in tests."""
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    assert isinstance(app, QApplication)
    return app


def test_list_packs_new_badge_includes_non_standard_charts(tmp_path: Path, qapp: QApplication) -> None:  # noqa: ARG001
    db_path = _create_db(tmp_path)
    with sqlite3.connect(db_path) as conn:
        conn.execute(
            """
            INSERT INTO songs (level_id, title, pack, is_official, cover_url)
            VALUES ('INeedYou', 'I Need You', 'Original Soundtrack 2', 1, '')
            """
        )
        conn.execute(
            """
            INSERT INTO sync_runs (_id, source, observed_at, backup_path, note)
            VALUES (1, 'pc', '2026-12-01T00:00:00+00:00', '', '')
            """
        )
        conn.execute(
            """
            INSERT INTO sync_runs (_id, source, observed_at, backup_path, note)
            VALUES (2, 'pc', '2026-12-07T00:00:00+00:00', '', '')
            """
        )
        conn.execute(
            """
            INSERT INTO clears_current (
                level_id, characteristic, difficulty, source,
                max_rank, rank_name, full_combo, high_score, play_count, observed_at, sync_run_id
            ) VALUES
                ('INeedYou', 'Standard', 0, 'pc', 6, 'SS', 1, 100000, 1, '2026-12-01T00:00:00+00:00', 1),
                ('INeedYou', '90Degree', 0, 'pc', 6, 'SS', 1, 100000, 1, '2026-12-07T00:00:00+00:00', 2),
                ('INeedYou', '360Degree', 0, 'pc', 6, 'SS', 1, 100000, 1, '2026-12-07T00:00:00+00:00', 2)
            """
        )
        conn.commit()

    db = DatabaseManager(str(db_path))
    packs = {pack.pack: pack for pack in db.list_packs()}
    songs = db.list_pack_songs("Original Soundtrack 2")
    assert packs["Original Soundtrack 2"].is_new is True
    assert any(song.is_new for song in songs)
    db.close()


def _create_db(tmp_path: Path) -> Path:
    recover = Path("src/harrix_swiss_knife/apps/beat_saber/recover.sql")
    db_path = tmp_path / "beat_saber.db"
    with sqlite3.connect(db_path) as conn:
        conn.executescript(recover.read_text(encoding="utf-8"))
        conn.commit()
    return db_path
