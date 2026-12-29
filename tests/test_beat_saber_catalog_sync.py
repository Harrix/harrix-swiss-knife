"""Tests for Beat Saber official catalog rebuild and duplicate merge."""

from __future__ import annotations

import sqlite3
from pathlib import Path

from harrix_swiss_knife.apps.beat_saber.covers import resolve_cached_pack_cover
from harrix_swiss_knife.beat_saber_saves.catalog_sync import (
    match_catalog_song,
    parse_official_song_rows,
    sync_official_songs,
)
from harrix_swiss_knife.beat_saber_saves.ingest import seed_official_catalog
from harrix_swiss_knife.beat_saber_saves.pack_order import UNASSIGNED_SONGS_PACK, is_hidden_pack, pack_sort_key

_OFFICIAL_HTML = """
<div class="music-pack">
  <button class="toggle-btn"><strong>Original Soundtrack 9</strong>
    <span class="release-badge">Release: 12 November 2026</span></button>
  <div class="songs">
    <div class="song"><button class="toggle-btn">&bull;&nbsp;&nbsp;Flameblade</button></div>
    <div class="song"><button class="toggle-btn">&bull;&nbsp;&nbsp;Memory Marker</button></div>
  </div>
</div>
<div class="music-pack">
  <button class="toggle-btn"><strong>Extras</strong></button>
  <div class="songs">
    <div class="song"><button class="toggle-btn">&bull;&nbsp;&nbsp;Angel Voices
      <span class="song-release">Release: 20 July 2018</span></button></div>
  </div>
</div>
<div class="music-pack">
  <button class="toggle-btn"><strong>BTS</strong></button>
  <div class="songs">
    <div class="song"><button class="toggle-btn">&bull;&nbsp;&nbsp;Fire</button></div>
  </div>
</div>
<div class="music-pack">
  <button class="toggle-btn"><strong>Hip Hop Mixtape 2</strong></button>
  <div class="songs">
    <div class="song"><button class="toggle-btn">&bull;&nbsp;&nbsp;INDUSTRY BABY</button></div>
  </div>
</div>
"""


def test_case_insensitive_catalog_match() -> None:
    songs = [{"level_id": "IndustryBaby", "title": "INDUSTRY BABY", "pack": "Hip Hop Mixtape 2"}]
    matched = match_catalog_song(songs, level_id="INDUSTRYBABY", title="Industry Baby")
    assert matched is not None
    assert matched["level_id"] == "IndustryBaby"


def test_final_boss_ids_stay_with_their_packs() -> None:
    html = """
    <div class="music-pack">
      <button class="toggle-btn"><strong>Original Soundtrack 5</strong></button>
      <div class="song"><button class="toggle-btn">Final Boss Chan</button></div>
    </div>
    <div class="music-pack">
      <button class="toggle-btn"><strong>Monstercat Mixtape 2</strong></button>
      <div class="song"><button class="toggle-btn">Final Boss</button></div>
    </div>
    """
    songs, _report = sync_official_songs(
        existing=[{"level_id": "FinalBoss", "title": "Final Boss", "pack": "Original Soundtrack 5"}],
        official_rows=parse_official_song_rows(html),
        extra_songs=[
            {"level_id": "FinalBoss", "title": "Final Boss", "pack": "Original Soundtrack 5"},
            {"level_id": "FinalBossChan", "title": "Final Boss Chan", "pack": "Original Soundtrack 5"},
        ],
        cleared_ids={"FinalBossChan"},
    )
    by_pack = {song["pack"]: song for song in songs}
    assert by_pack["Original Soundtrack 5"]["level_id"] == "FinalBossChan"
    assert by_pack["Monstercat Mixtape 2"]["level_id"] != "FinalBoss"
    matched = match_catalog_song(
        songs,
        level_id="FinalBoss",
        title="Final Boss",
        pack="Original Soundtrack 5",
    )
    assert matched is not None
    assert matched["pack"] == "Original Soundtrack 5"


def test_official_page_lists_memory_marker_in_ost9() -> None:
    rows = parse_official_song_rows(_OFFICIAL_HTML)
    assert ("Original Soundtrack 9", "Memory Marker") in rows
    assert ("Extras", "Angel Voices") in rows
    songs, _report = sync_official_songs(
        existing=[{"level_id": "Flameblade", "title": "Flameblade", "pack": "Original Soundtrack 9"}],
        official_rows=rows,
        extra_songs=[{"level_id": "MemoryMarker", "title": "Memory Marker", "pack": "Unassigned"}],
        cleared_ids={"MemoryMarker"},
    )
    ost9 = [song for song in songs if song["pack"] == "Original Soundtrack 9"]
    assert [song["title"] for song in ost9] == ["Flameblade", "Memory Marker"]
    assert any(song["level_id"] == "MemoryMarker" for song in ost9)


def test_prime_time_save_id_matches_live_title() -> None:
    songs = [{"level_id": "PrimeTimeLive", "title": "Prime Time (Live)", "pack": "Daft Punk"}]
    matched = match_catalog_song(
        songs,
        level_id="PrimeTimeOfYourLifeBrainwasherRollinAliveLive2007",
        title="Prime Time Of Your Life Brainwasher Rollin Alive Live2007",
        pack="Unassigned",
    )
    assert matched is not None
    assert matched["level_id"] == "PrimeTimeLive"


def test_save_ids_replace_guessed_catalog_ids() -> None:
    rows = parse_official_song_rows(_OFFICIAL_HTML)
    songs, _report = sync_official_songs(
        existing=[
            {"level_id": "Fire", "title": "Burning Up (Fire)", "pack": "BTS"},
            {"level_id": "INDUSTRYBABY", "title": "INDUSTRY BABY", "pack": "Hip Hop Mixtape 2"},
            {"level_id": "AngelVoices", "title": "Angel Voices", "pack": "Extras"},
        ],
        official_rows=rows,
        extra_songs=[
            {"level_id": "BurningUp", "title": "Burning Up", "pack": "Unassigned"},
            {"level_id": "IndustryBaby", "title": "Industry Baby", "pack": "Official (from saves)"},
            {
                "level_id": "AngelVoicesRelease20July2018",
                "title": "Angel Voices Release: 20 July 2018",
                "pack": "Original Soundtrack 9",
            },
        ],
        cleared_ids={"BurningUp", "IndustryBaby"},
    )
    by_title = {song["title"]: song for song in songs}
    assert by_title["Fire"]["level_id"] == "BurningUp"
    assert by_title["INDUSTRY BABY"]["level_id"] == "IndustryBaby"
    assert by_title["Angel Voices"]["level_id"] == "AngelVoices"
    assert by_title["Angel Voices"]["pack"] == "Extras"


def test_seed_merges_duplicate_save_ids(tmp_path: Path, monkeypatch) -> None:
    db_path = _create_db(tmp_path)
    catalog = [
        {"level_id": "BurningUp", "title": "Fire", "pack": "BTS"},
        {"level_id": "AngelVoices", "title": "Angel Voices", "pack": "Extras"},
        {"level_id": "MemoryMarker", "title": "Memory Marker", "pack": "Original Soundtrack 9"},
    ]
    monkeypatch.setattr("harrix_swiss_knife.beat_saber_saves.ingest.load_official_songs", lambda: catalog)
    with sqlite3.connect(db_path) as conn:
        conn.execute(
            "INSERT INTO songs (level_id, title, pack, is_official) VALUES ('Fire', 'Burning Up (Fire)', 'BTS', 1)"
        )
        conn.execute(
            "INSERT INTO songs (level_id, title, pack, is_official) VALUES ('BurningUp', 'Burning Up', 'Unassigned', 1)"
        )
        conn.execute(
            "INSERT INTO songs (level_id, title, pack, is_official) VALUES "
            "('AngelVoicesRelease20July2018', 'Angel Voices Release: 20 July 2018', 'Original Soundtrack 9', 1)"
        )
        conn.execute(
            """
            INSERT INTO clears_current (
                level_id, characteristic, difficulty, source, max_rank, rank_name,
                full_combo, high_score, play_count, observed_at
            ) VALUES ('BurningUp', 'Standard', 2, 'pc', 6, 'S', 1, 200, 3, '2026-01-01T00:00:00+03:00')
            """
        )
        conn.commit()

    result = seed_official_catalog(db_path)
    assert result.ok
    with sqlite3.connect(db_path) as conn:
        ids = {row[0] for row in conn.execute("SELECT level_id FROM songs WHERE is_official = 1")}
        burning = conn.execute(
            "SELECT high_score FROM clears_current WHERE level_id = 'BurningUp' AND difficulty = 2"
        ).fetchone()
        packs = {row[0] for row in conn.execute("SELECT pack FROM songs WHERE is_official = 1")}
    assert ids == {"BurningUp", "AngelVoices", "MemoryMarker"}
    assert burning == (200,)
    assert "Original Soundtrack 9" in packs
    assert UNASSIGNED_SONGS_PACK not in packs


def test_unassigned_album_uses_logo_and_sorts_last(tmp_path: Path) -> None:
    assert not is_hidden_pack(UNASSIGNED_SONGS_PACK)
    assert pack_sort_key(UNASSIGNED_SONGS_PACK) > pack_sort_key("Rock Mixtape 2")
    cover = resolve_cached_pack_cover(tmp_path / "beat_saber.db", UNASSIGNED_SONGS_PACK, ["MissingSong"])
    assert cover is not None
    assert cover.name == "beat_saber_logo.jpg"


def test_wrong_saved_title_does_not_steal_another_song() -> None:
    songs = [
        {"level_id": "GinNJuice", "title": "Gin n Juice", "pack": "Hip Hop Mixtape"},
        {"level_id": "Juice", "title": "Juice", "pack": "Lizzo"},
    ]
    matched = match_catalog_song(songs, level_id="GinAndJuice", title="Juice", pack="Lizzo")
    assert matched is not None
    assert matched["level_id"] == "GinNJuice"


def _create_db(tmp_path: Path) -> Path:
    recover = Path("src/harrix_swiss_knife/apps/beat_saber/recover.sql")
    db_path = tmp_path / "beat_saber.db"
    with sqlite3.connect(db_path) as conn:
        conn.executescript(recover.read_text(encoding="utf-8"))
        conn.commit()
    return db_path
