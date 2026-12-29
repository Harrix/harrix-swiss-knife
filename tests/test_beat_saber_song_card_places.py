"""Tests for leaderboard places on Beat Saber song cards."""

from __future__ import annotations

import sqlite3
from pathlib import Path

import pytest
from PySide6.QtWidgets import QApplication, QLabel, QTableWidget, QToolButton

from harrix_swiss_knife.apps.beat_saber.database_manager import (
    DatabaseManager,
    SourceClearState,
    append_place_suffix,
    format_card_source,
    format_place_mark,
)
from harrix_swiss_knife.apps.beat_saber.dialogs import SongDetailDialog


@pytest.fixture
def qapp() -> QApplication:
    """Ensure a QApplication exists for Qt SQL driver access in tests."""
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    assert isinstance(app, QApplication)
    return app


def test_format_card_source_appends_marked_place() -> None:
    clear = SourceClearState(rank_name="SS", full_combo=True, high_score=500_000, is_new=False)
    assert format_card_source(clear, 370) == "SS Full Combo · #370"
    assert format_card_source(clear, None) == "SS Full Combo"
    assert format_card_source(None, 12) == "#12"
    assert format_card_source(None, None) == "—"
    assert format_place_mark(370) == "#370"
    assert append_place_suffix("SS Full Combo · 500,000", 370) == "SS Full Combo · 500,000 · #370"


def test_list_pack_songs_include_latest_marked_place(tmp_path: Path, qapp: QApplication) -> None:  # noqa: ARG001
    db_path = _create_db(tmp_path)
    _seed_song(db_path)
    db = DatabaseManager(str(db_path))
    db.insert_leaderboard_place(
        level_id="BeatSaber",
        characteristic="Standard",
        difficulty=4,
        source="quest",
        place=12,
        score=520_000,
        observed_at="2026-12-01T10:00:00+03:00",
        screenshot_relpath="beat_saber_img/places/old.jpg",
        parse_mode="ai",
    )
    db.insert_leaderboard_place(
        level_id="BeatSaber",
        characteristic="Standard",
        difficulty=4,
        source="quest",
        place=18,
        score=480_000,
        observed_at="2026-12-05T10:00:00+03:00",
        screenshot_relpath="beat_saber_img/places/new.jpg",
        parse_mode="manual",
    )
    songs = db.list_pack_songs("OST 1")
    chart = next(row for row in songs[0].charts if row.characteristic == "Standard" and row.difficulty == 4)
    assert chart.quest_place == 18
    assert chart.pc_place is None
    assert chart.quest_screenshot is None
    assert "Quest SS Full Combo · #18" in songs[0].summary

    shot = tmp_path / "beat_saber_img" / "places" / "new.jpg"
    shot.parent.mkdir(parents=True)
    shot.write_bytes(b"jpeg")
    songs = db.list_pack_songs("OST 1")
    chart = next(row for row in songs[0].charts if row.characteristic == "Standard" and row.difficulty == 4)
    assert chart.quest_screenshot == shot.resolve()
    db.close()


def test_song_detail_include_latest_marked_place(tmp_path: Path, qapp: QApplication) -> None:  # noqa: ARG001
    db_path = _create_db(tmp_path)
    _seed_song(db_path)
    db = DatabaseManager(str(db_path))
    db.insert_leaderboard_place(
        level_id="BeatSaber",
        characteristic="Standard",
        difficulty=4,
        source="quest",
        place=18,
        score=480_000,
        observed_at="2026-12-05T10:00:00+03:00",
        screenshot_relpath="beat_saber_img/places/new.jpg",
        parse_mode="manual",
    )
    shot = tmp_path / "beat_saber_img" / "places" / "new.jpg"
    shot.parent.mkdir(parents=True)
    shot.write_bytes(b"jpeg")
    detail = db.song_detail("BeatSaber")
    assert detail is not None
    chart = next(row for row in detail.charts if row.characteristic == "Standard" and row.difficulty == 4)
    assert chart.quest_place == 18
    assert chart.pc_place is None
    assert chart.quest_screenshot == shot.resolve()

    dialog = SongDetailDialog(None, db_manager=db, level_id="BeatSaber")
    table = dialog.findChild(QTableWidget, "progressTable")
    assert table is not None
    row = _chart_row(table, "Expert+")
    widget = table.cellWidget(row, 2)
    assert widget is not None
    texts = [label.text() for label in widget.findChildren(QLabel)]
    assert any("500,000" in text for text in texts)
    assert any(text == "· #18" for text in texts)
    buttons = widget.findChildren(QToolButton)
    assert any(button.objectName() == "placeScreenshotButton" for button in buttons)
    dialog.close()
    db.close()


def _chart_row(table: QTableWidget, label: str) -> int:
    for row in range(table.rowCount()):
        item = table.item(row, 0)
        if item is not None and item.text() == label:
            return row
    msg = f"chart {label} was not found"
    raise AssertionError(msg)


def _create_db(tmp_path: Path) -> Path:
    recover = Path("src/harrix_swiss_knife/apps/beat_saber/recover.sql")
    db_path = tmp_path / "beat_saber.db"
    with sqlite3.connect(db_path) as conn:
        conn.executescript(recover.read_text(encoding="utf-8"))
        conn.commit()
    return db_path


def _seed_song(db_path: Path) -> None:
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
            ) VALUES (?, 'Standard', 4, 'quest', 6, 'SS', 1, 500000, 1, ?, 1)
            """,
            ("BeatSaber", "2026-12-05T10:00:00+03:00"),
        )
        conn.commit()
