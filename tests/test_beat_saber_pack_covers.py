"""Tests for Beat Saber dedicated pack / Spotify album cover helpers."""

from __future__ import annotations

from harrix_swiss_knife.apps.beat_saber import covers
from harrix_swiss_knife.beat_saber_saves.catalog import load_official_songs


def test_spotify_pack_playlist_ids_cover_official_packs() -> None:
    mapping = covers.load_spotify_pack_playlist_ids()
    packs = {song["pack"] for song in load_official_songs() if song.get("pack")}
    missing = sorted(packs - set(mapping) - {"Rock Mixtape 2"})
    assert not missing, f"Missing Spotify playlist ids for packs: {missing}"
    assert all(playlist_id for playlist_id in mapping.values())
