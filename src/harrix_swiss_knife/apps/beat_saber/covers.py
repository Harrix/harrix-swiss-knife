"""Beat Saber album/song cover cache next to the tracker database."""

from __future__ import annotations

import json
import re
import shutil
import sqlite3
import urllib.error
import urllib.request
from dataclasses import dataclass
from pathlib import Path

_USER_AGENT = "HarrixSwissKnife/1.0 (Beat Saber tracker; +https://github.com/Harrix/harrix-swiss-knife)"
_DIFFICULTY_SUFFIXES = ("71", "91", "51", "31", "11")  # Expert…Easy Standard
_SAFE_RE = re.compile(r"[^\w.\-]+", re.UNICODE)


@dataclass(frozen=True, slots=True)
class CoverFetchResult:
    """Outcome of a background cover download pass."""

    attempted: int
    downloaded: int
    failed: int
    skipped: int


def covers_root(db_path: Path) -> Path:
    """Return `{db.parent}/beat_saber_img` beside the tracker database."""
    return Path(db_path).resolve().parent / "beat_saber_img"


def download_cover_file(url: str, dest: Path, *, timeout_s: float = 20.0) -> bool:
    """Download `url` into `dest` (JPEG bytes). Return `True` on success."""
    if not url.startswith(("http://", "https://")):
        return False
    dest.parent.mkdir(parents=True, exist_ok=True)
    tmp = dest.with_suffix(dest.suffix + ".part")
    try:
        request = urllib.request.Request(url, headers={"User-Agent": _USER_AGENT})  # noqa: S310
        with urllib.request.urlopen(request, timeout=timeout_s) as response:  # noqa: S310
            data = response.read()
        if not data:
            return False
        tmp.write_bytes(data)
        tmp.replace(dest)
    except (urllib.error.HTTPError, urllib.error.URLError, TimeoutError, OSError):
        if tmp.is_file():
            tmp.unlink(missing_ok=True)
        return False
    return True


def ensure_cover_dirs(db_path: Path) -> Path:
    """Create `beat_saber_img/songs` and `packs` folders; return the root."""
    root = covers_root(db_path)
    (root / "songs").mkdir(parents=True, exist_ok=True)
    (root / "packs").mkdir(parents=True, exist_ok=True)
    return root


def fetch_beatleader_cover_url(level_id: str, *, timeout_s: float = 12.0) -> str | None:
    """Look up a BeatLeader `coverImage` URL for an official `level_id`."""
    for suffix in _DIFFICULTY_SUFFIXES:
        url = f"https://api.beatleader.com/leaderboard/{level_id}{suffix}"
        try:
            request = urllib.request.Request(
                url,
                headers={"User-Agent": _USER_AGENT, "Accept": "application/json"},
            )
            with urllib.request.urlopen(request, timeout=timeout_s) as response:  # noqa: S310
                payload = json.loads(response.read().decode("utf-8", errors="replace"))
        except (urllib.error.HTTPError, urllib.error.URLError, TimeoutError, json.JSONDecodeError, OSError):
            continue
        song = payload.get("song") if isinstance(payload, dict) else None
        if not isinstance(song, dict):
            continue
        cover = song.get("coverImage") or song.get("fullCoverImage")
        if isinstance(cover, str) and cover.startswith("http"):
            return cover
    return None


def fetch_missing_song_covers(db_path: Path, *, limit: int | None = None) -> CoverFetchResult:
    """Download missing official song covers into `beat_saber_img/songs`."""
    ensure_cover_dirs(db_path)
    with sqlite3.connect(db_path) as conn:
        cols = {str(row[1]) for row in conn.execute("PRAGMA table_info(songs)")}
        if "cover_url" in cols:
            rows = conn.execute(
                "SELECT level_id, cover_url FROM songs WHERE is_official = 1 ORDER BY title COLLATE NOCASE"
            ).fetchall()
        else:
            rows = [
                (level_id, "")
                for (level_id,) in conn.execute(
                    "SELECT level_id FROM songs WHERE is_official = 1 ORDER BY title COLLATE NOCASE"
                ).fetchall()
            ]

    attempted = 0
    downloaded = 0
    failed = 0
    skipped = 0
    for level_id_raw, stored_url in rows:
        level_id = str(level_id_raw)
        dest = song_cover_path(db_path, level_id)
        if dest.is_file():
            skipped += 1
            continue
        if limit is not None and attempted >= limit:
            break
        attempted += 1
        cover_url = str(stored_url).strip() if stored_url else ""
        if not cover_url:
            cover_url = fetch_beatleader_cover_url(level_id) or ""
            if cover_url:
                store_cover_url(db_path, level_id, cover_url)
        if not cover_url:
            failed += 1
            continue
        if download_cover_file(cover_url, dest):
            downloaded += 1
        else:
            failed += 1
    _refresh_pack_covers(db_path)
    return CoverFetchResult(attempted=attempted, downloaded=downloaded, failed=failed, skipped=skipped)


def pack_cover_path(db_path: Path, pack: str) -> Path:
    """Return the on-disk path for a pack cover (may not exist yet)."""
    return covers_root(db_path) / "packs" / f"{safe_cover_stem(pack)}.jpg"


def resolve_cached_pack_cover(db_path: Path, pack: str, song_level_ids: list[str]) -> Path | None:
    """Return pack cover, else the first existing song cover in the pack."""
    pack_path = pack_cover_path(db_path, pack)
    if pack_path.is_file():
        return pack_path
    for level_id in song_level_ids:
        song_path = resolve_cached_song_cover(db_path, level_id)
        if song_path is not None:
            return song_path
    return None


def resolve_cached_song_cover(db_path: Path, level_id: str) -> Path | None:
    """Return an existing song cover path, or `None` when missing."""
    path = song_cover_path(db_path, level_id)
    return path if path.is_file() else None


def safe_cover_stem(value: str) -> str:
    """Sanitize `value` for use as a cover filename stem."""
    cleaned = _SAFE_RE.sub("_", value.strip()).strip("._")
    return (cleaned or "unknown")[:160]


def song_cover_path(db_path: Path, level_id: str) -> Path:
    """Return the on-disk path for a song cover (may not exist yet)."""
    return covers_root(db_path) / "songs" / f"{safe_cover_stem(level_id)}.jpg"


def store_cover_url(db_path: Path, level_id: str, cover_url: str) -> None:
    """Persist `cover_url` on the `songs` row when the column exists."""
    with sqlite3.connect(db_path) as conn:
        cols = {str(row[1]) for row in conn.execute("PRAGMA table_info(songs)")}
        if "cover_url" not in cols:
            return
        conn.execute(
            "UPDATE songs SET cover_url = ? WHERE level_id = ?",
            (cover_url, level_id),
        )
        conn.commit()


def _refresh_pack_covers(db_path: Path) -> None:
    """Copy the first available song cover into each pack cover slot."""
    ensure_cover_dirs(db_path)
    with sqlite3.connect(db_path) as conn:
        packs = conn.execute(
            """
            SELECT pack, level_id
            FROM songs
            WHERE is_official = 1 AND pack != ''
            ORDER BY pack COLLATE NOCASE, title COLLATE NOCASE
            """
        ).fetchall()
    by_pack: dict[str, list[str]] = {}
    for pack, level_id in packs:
        by_pack.setdefault(str(pack), []).append(str(level_id))
    for pack, level_ids in by_pack.items():
        dest = pack_cover_path(db_path, pack)
        if dest.is_file():
            continue
        for level_id in level_ids:
            src = resolve_cached_song_cover(db_path, level_id)
            if src is None:
                continue
            try:
                shutil.copy2(src, dest)
            except OSError:
                continue
            break
