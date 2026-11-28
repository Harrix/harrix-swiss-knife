"""Beat Saber album/song cover cache next to the tracker database."""

from __future__ import annotations

import json
import re
import shutil
import sqlite3
import threading
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor, as_completed
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

_USER_AGENT = "HarrixSwissKnife/1.0 (Beat Saber tracker; +https://github.com/Harrix/harrix-swiss-knife)"
# Expert Standard first; Normal Standard as one fast fallback.
_DIFFICULTY_SUFFIXES = ("71", "31")
_SAFE_RE = re.compile(r"[^\w.\-]+", re.UNICODE)
_COVER_MISS = "-"
_API_TIMEOUT_S = 6.0
_DOWNLOAD_TIMEOUT_S = 12.0
_FETCH_WORKERS = 8
_STORE_LOCK = threading.Lock()
_PACK_LOCK = threading.Lock()


@dataclass(frozen=True, slots=True)
class CoverFetchResult:
    """Outcome of a background cover download pass."""

    attempted: int
    downloaded: int
    failed: int
    skipped: int


def cached_song_cover_count(db_path: Path) -> int:
    """Return how many song cover files exist under `beat_saber_img/songs`."""
    songs_dir = covers_root(db_path) / "songs"
    if not songs_dir.is_dir():
        return 0
    return sum(1 for path in songs_dir.iterdir() if path.is_file() and not path.name.endswith(".part"))


def covers_root(db_path: Path) -> Path:
    """Return `{db.parent}/beat_saber_img` beside the tracker database."""
    return Path(db_path).resolve().parent / "beat_saber_img"


def download_cover_file(url: str, dest: Path, *, timeout_s: float = _DOWNLOAD_TIMEOUT_S) -> bool:
    """Download `url` into `dest` (image bytes). Return `True` on success."""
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


def fetch_beatleader_cover_url(level_id: str, *, timeout_s: float = _API_TIMEOUT_S) -> str | None:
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
        except urllib.error.HTTPError as exc:
            if exc.code in {404, 400}:
                continue
            continue
        except (urllib.error.URLError, TimeoutError, json.JSONDecodeError, OSError):
            continue
        song = payload.get("song") if isinstance(payload, dict) else None
        if not isinstance(song, dict):
            continue
        cover = song.get("coverImage") or song.get("fullCoverImage")
        if isinstance(cover, str) and cover.startswith("http"):
            return cover
    return None


def fetch_missing_song_covers(
    db_path: Path,
    *,
    limit: int | None = None,
    on_progress: Callable[[], None] | None = None,
) -> CoverFetchResult:
    """Download missing official song covers into `beat_saber_img/songs`.

    Pack covers are filled first (one song per pack) so the Albums grid fills
    quickly, then remaining song covers download in parallel.

    """
    ensure_cover_dirs(db_path)
    rows, packs = _load_cover_work(db_path)
    by_level = dict(rows)
    progress_lock = threading.Lock()
    counters = {"attempted": 0, "downloaded": 0, "failed": 0, "skipped": 0}

    def _bump(key: str) -> None:
        with progress_lock:
            counters[key] += 1

    def _notify() -> None:
        if on_progress is not None:
            on_progress()

    def _fetch_one(level_id: str) -> bool:
        dest = song_cover_path(db_path, level_id)
        if dest.is_file():
            _bump("skipped")
            return True
        if limit is not None:
            with progress_lock:
                if counters["attempted"] >= limit:
                    return False
                counters["attempted"] += 1
        else:
            _bump("attempted")
        stored = by_level.get(level_id, "")
        cover_url = stored.strip() if stored and stored != _COVER_MISS else ""
        if stored == _COVER_MISS:
            _bump("skipped")
            return False
        if not cover_url:
            cover_url = fetch_beatleader_cover_url(level_id) or ""
            store_cover_url(db_path, level_id, cover_url or _COVER_MISS)
        if not cover_url:
            _bump("failed")
            return False
        if download_cover_file(cover_url, dest):
            _bump("downloaded")
            _ensure_pack_cover_for_song(db_path, level_id, packs)
            _notify()
            return True
        _bump("failed")
        return False

    # Pass 1: one missing song per pack without a pack cover (Albums fill first).
    priority: list[str] = []
    seen: set[str] = set()
    for pack, level_ids in packs.items():
        if pack_cover_path(db_path, pack).is_file():
            continue
        if any(resolve_cached_song_cover(db_path, level_id) is not None for level_id in level_ids):
            _ensure_pack_cover_from_songs(db_path, pack, level_ids)
            continue
        for level_id in level_ids:
            if level_id in by_level and level_id not in seen:
                priority.append(level_id)
                seen.add(level_id)
                break

    remaining = [level_id for level_id, _stored in rows if level_id not in seen]
    ordered = [*priority, *remaining]

    with ThreadPoolExecutor(max_workers=_FETCH_WORKERS) as pool:
        futures = [pool.submit(_fetch_one, level_id) for level_id in ordered]
        for future in as_completed(futures):
            with progress_lock:
                if limit is not None and counters["attempted"] >= limit:
                    break
            future.result()

    _refresh_pack_covers(db_path)
    _notify()
    return CoverFetchResult(
        attempted=counters["attempted"],
        downloaded=counters["downloaded"],
        failed=counters["failed"],
        skipped=counters["skipped"],
    )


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
    with _STORE_LOCK, sqlite3.connect(db_path) as conn:
        cols = {str(row[1]) for row in conn.execute("PRAGMA table_info(songs)")}
        if "cover_url" not in cols:
            return
        conn.execute(
            "UPDATE songs SET cover_url = ? WHERE level_id = ?",
            (cover_url, level_id),
        )
        conn.commit()


def _ensure_pack_cover_for_song(db_path: Path, level_id: str, packs: dict[str, list[str]]) -> None:
    for pack, level_ids in packs.items():
        if level_id in level_ids:
            _ensure_pack_cover_from_songs(db_path, pack, level_ids)
            return


def _ensure_pack_cover_from_songs(db_path: Path, pack: str, level_ids: list[str]) -> None:
    dest = pack_cover_path(db_path, pack)
    with _PACK_LOCK:
        if dest.is_file():
            return
        for level_id in level_ids:
            src = resolve_cached_song_cover(db_path, level_id)
            if src is None:
                continue
            try:
                shutil.copy2(src, dest)
            except OSError:
                continue
            return


def _load_cover_work(db_path: Path) -> tuple[list[tuple[str, str]], dict[str, list[str]]]:
    with sqlite3.connect(db_path) as conn:
        cols = {str(row[1]) for row in conn.execute("PRAGMA table_info(songs)")}
        if "cover_url" in cols:
            song_rows = conn.execute(
                "SELECT level_id, cover_url, pack FROM songs WHERE is_official = 1 ORDER BY title COLLATE NOCASE"
            ).fetchall()
        else:
            song_rows = [
                (level_id, "", pack)
                for level_id, pack in conn.execute(
                    "SELECT level_id, pack FROM songs WHERE is_official = 1 ORDER BY title COLLATE NOCASE"
                ).fetchall()
            ]
    rows = [(str(level_id), str(cover_url or "")) for level_id, cover_url, _pack in song_rows]
    packs: dict[str, list[str]] = {}
    for level_id, _cover_url, pack in song_rows:
        pack_name = str(pack)
        if pack_name:
            packs.setdefault(pack_name, []).append(str(level_id))
    return rows, packs


def _refresh_pack_covers(db_path: Path) -> None:
    """Copy the first available song cover into each pack cover slot."""
    ensure_cover_dirs(db_path)
    _rows, packs = _load_cover_work(db_path)
    for pack, level_ids in packs.items():
        _ensure_pack_cover_from_songs(db_path, pack, level_ids)
