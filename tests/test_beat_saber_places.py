"""Tests for Beat Saber leaderboard places from screenshots."""

from __future__ import annotations

import sqlite3
from pathlib import Path

import pytest
from PySide6.QtWidgets import QApplication

from harrix_swiss_knife.apps.beat_saber.database_manager import DatabaseManager
from harrix_swiss_knife.apps.beat_saber.dialogs import place_screenshot_review_title
from harrix_swiss_knife.apps.beat_saber.places import (
    ParsedLeaderboardPlace,
    archive_place_screenshot,
    format_place_archive_name,
    place_import_result_row,
    places_inbox_dir,
    quest_screenshot_gallery_caption,
)


@pytest.fixture
def qapp() -> QApplication:
    """Ensure a QApplication exists for Qt SQL driver access in tests."""
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    assert isinstance(app, QApplication)
    return app


def test_archive_place_screenshot_stores_avif(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    db_path = tmp_path / "beat_saber.db"
    db_path.write_text("", encoding="utf-8")
    inbox = places_inbox_dir(db_path)
    inbox.mkdir(parents=True)
    staged = inbox / "shot.jpg"
    staged.write_bytes(b"jpeg-bytes")

    def _fake_convert(source: Path, dest: Path) -> Path:
        assert source == staged
        dest.write_bytes(b"avif-bytes")
        return dest

    monkeypatch.setattr(
        "harrix_swiss_knife.apps.beat_saber.places.convert_place_screenshot_to_avif",
        _fake_convert,
    )
    archived = archive_place_screenshot(
        db_path,
        staged_path=staged,
        pack="OST 1",
        title="Beat Saber",
        source="quest",
        difficulty=4,
        observed_at="2026-12-05T00:41:12+03:00",
    )
    assert archived.suffix == ".avif"
    assert archived.is_file()
    assert archived.read_bytes() == b"avif-bytes"
    assert not staged.exists()
    assert archived.name == "OST_1__Beat_Saber__quest__ExPlus__2026-12-05_004112.avif"


def test_find_duplicate_leaderboard_place_ignores_observed_at(tmp_path: Path, qapp: QApplication) -> None:  # noqa: ARG001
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
    duplicate = db.find_duplicate_leaderboard_place(
        level_id="BeatSaber",
        characteristic="Standard",
        difficulty=4,
        place=12,
        score=520_000,
    )
    assert duplicate is not None
    assert duplicate.place == 12
    assert duplicate.score == 520_000
    assert (
        db.find_duplicate_leaderboard_place(
            level_id="BeatSaber",
            characteristic="Standard",
            difficulty=4,
            place=12,
            score=521_000,
        )
        is None
    )
    db.close()


def test_format_place_archive_name_uses_pack_song_source_diff_and_stamp() -> None:
    filename = format_place_archive_name(
        pack="OST 1",
        title="Beat Saber",
        source="quest",
        difficulty=4,
        observed_at="2026-12-05T00:41:12+03:00",
        suffix=".avif",
    )
    assert filename == "OST_1__Beat_Saber__quest__ExPlus__2026-12-05_004112.avif"


def test_latest_leaderboard_places_compute_best_place_and_stale_status(tmp_path: Path, qapp: QApplication) -> None:  # noqa: ARG001
    db_path = _create_db(tmp_path)
    _seed_song(db_path)
    db = DatabaseManager(str(db_path))
    place_old = db.insert_leaderboard_place(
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
    db.mark_place_screenshot_seen(
        remote_name="com.beatgames.beatsaber-20261201-100000.jpg",
        remote_size=0,
        imported_at="2026-12-01T10:05:00+03:00",
        place_id=place_old,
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

    rows = db.list_latest_leaderboard_places(source="quest", difficulty=4, search="", sort_by="best_place")
    assert len(rows) == 1
    row = rows[0]
    assert row.best_place == 12
    assert row.latest_place == 18
    assert row.latest_score == 480_000
    assert row.dat_score == 500_000
    assert row.status == "Stale (Dat higher)"
    db.close()


def test_place_import_result_row_from_parsed() -> None:
    parsed = ParsedLeaderboardPlace(
        level_id="BeatSaber",
        song_title="Beat Saber",
        pack="OST 1",
        characteristic="Standard",
        difficulty=4,
        source="pc",
        place=12,
        score=520_000,
        observed_at="2026-12-05T00:41:12+03:00",
        screenshot_path=Path("shot.jpg"),
        confident=True,
        parse_mode="ai",
    )
    row = place_import_result_row("Imported", parsed=parsed)
    assert row.status == "Imported"
    assert row.song == "Beat Saber"
    assert row.chart == "Expert+"
    assert row.place == "#12"
    assert row.score == "520,000"
    assert row.source == "PC"
    assert row.file_name == "shot.jpg"


def test_place_screenshot_review_title_shows_batch_position() -> None:
    assert place_screenshot_review_title(3, 12) == "Review leaderboard screenshot 3/12"
    assert place_screenshot_review_title(1, 1) == "Review leaderboard screenshot 1/1"
    assert place_screenshot_review_title(0, 4) == "Review leaderboard screenshot"


def test_quest_screenshot_gallery_caption_keeps_date_visible() -> None:
    assert quest_screenshot_gallery_caption("com.beatgames.beatsaber-20261207-220010.jpg") == "2026-12-07 22:00:10"
    assert quest_screenshot_gallery_caption("other-shot.png") == "other-shot"


def test_seen_place_screenshot_names_round_trip(tmp_path: Path, qapp: QApplication) -> None:  # noqa: ARG001
    db_path = _create_db(tmp_path)
    _seed_song(db_path)
    db = DatabaseManager(str(db_path))
    db.mark_place_screenshot_seen(
        remote_name="com.beatgames.beatsaber-20261205-004112.jpg",
        remote_size=0,
        imported_at="2026-12-05T00:50:00+03:00",
        place_id=None,
    )
    assert db.seen_place_screenshot_names() == {"com.beatgames.beatsaber-20261205-004112.jpg"}
    db.close()


def _create_db(tmp_path: Path) -> Path:
    recover = Path("src/harrix_swiss_knife/apps/beat_saber/recover.sql")
    db_path = tmp_path / "beat_saber.db"
    sql = recover.read_text(encoding="utf-8")
    with sqlite3.connect(db_path) as conn:
        conn.executescript(sql)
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
