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
from dataclasses import dataclass, field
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
class CoverFetchProgress:
    """Live progress snapshot for cover downloads."""

    total_songs: int
    cached: int
    work_done: int
    work_total: int
    downloaded: int
    failed: int
    skipped: int
    unavailable: int
    current_level_id: str
    detail: str
    cancelled: bool


@dataclass(frozen=True, slots=True)
class CoverFetchResult:
    """Outcome of a cover download pass."""

    attempted: int
    downloaded: int
    failed: int
    skipped: int
    unavailable: int
    cancelled: bool
    total_songs: int
    cached: int
    message: str


@dataclass(frozen=True, slots=True)
class _CoverUrlLookup:
    url: str | None
    permanent_miss: bool
    error: str = ""


@dataclass
class _FetchState:
    counters: dict[str, int] = field(
        default_factory=lambda: {
            "attempted": 0,
            "downloaded": 0,
            "failed": 0,
            "skipped": 0,
            "unavailable": 0,
        }
    )
    current_level_id: str = ""
    detail: str = ""
    cancelled: bool = False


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


def fetch_beatleader_cover_url(level_id: str, *, timeout_s: float = _API_TIMEOUT_S) -> _CoverUrlLookup:
    """Look up a BeatLeader `coverImage` URL for an official `level_id`."""
    saw_not_found = 0
    last_error = ""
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
                saw_not_found += 1
                last_error = f"HTTP {exc.code}"
                continue
            last_error = f"HTTP {exc.code}"
            return _CoverUrlLookup(url=None, permanent_miss=False, error=last_error)
        except (urllib.error.URLError, TimeoutError, json.JSONDecodeError, OSError) as exc:
            last_error = type(exc).__name__
            return _CoverUrlLookup(url=None, permanent_miss=False, error=last_error)
        song = payload.get("song") if isinstance(payload, dict) else None
        if not isinstance(song, dict):
            continue
        cover = song.get("coverImage") or song.get("fullCoverImage")
        if isinstance(cover, str) and cover.startswith("http"):
            return _CoverUrlLookup(url=cover, permanent_miss=False)
    if saw_not_found >= len(_DIFFICULTY_SUFFIXES):
        return _CoverUrlLookup(url=None, permanent_miss=True, error=last_error or "not found")
    return _CoverUrlLookup(url=None, permanent_miss=False, error=last_error or "no cover")


def fetch_missing_song_covers(
    db_path: Path,
    *,
    limit: int | None = None,
    retry_misses: bool = False,
    cancel_event: threading.Event | None = None,
    on_progress: Callable[[CoverFetchProgress], None] | None = None,
) -> CoverFetchResult:
    """Download missing official song covers into `beat_saber_img/songs`.

    Pack covers are filled first (one song per pack) so the Albums grid fills
    quickly, then remaining song covers download in parallel.

    """
    ensure_cover_dirs(db_path)
    rows, packs = _load_cover_work(db_path)
    by_level = dict(rows)
    total_songs = len(rows)
    state = _FetchState()
    progress_lock = threading.Lock()

    def _snapshot(*, cancelled: bool = False) -> CoverFetchProgress:
        with progress_lock:
            return CoverFetchProgress(
                total_songs=total_songs,
                cached=cached_song_cover_count(db_path),
                work_done=state.counters["downloaded"]
                + state.counters["failed"]
                + state.counters["unavailable"]
                + state.counters["skipped"],
                work_total=max(work_total, 1),
                downloaded=state.counters["downloaded"],
                failed=state.counters["failed"],
                skipped=state.counters["skipped"],
                unavailable=state.counters["unavailable"],
                current_level_id=state.current_level_id,
                detail=state.detail,
                cancelled=cancelled or state.cancelled,
            )

    def _notify() -> None:
        if on_progress is not None:
            on_progress(_snapshot())

    def _cancelled() -> bool:
        return cancel_event is not None and cancel_event.is_set()

    def _fetch_one(level_id: str) -> None:
        if _cancelled():
            with progress_lock:
                state.cancelled = True
            return
        dest = song_cover_path(db_path, level_id)
        with progress_lock:
            state.current_level_id = level_id
            state.detail = f"Looking up {level_id}…"
        _notify()
        if dest.is_file():
            with progress_lock:
                state.counters["skipped"] += 1
                state.detail = f"Already cached: {level_id}"
            _notify()
            return
        stored = by_level.get(level_id, "")
        if stored == _COVER_MISS and not retry_misses:
            with progress_lock:
                state.counters["unavailable"] += 1
                state.detail = f"Unavailable on BeatLeader: {level_id}"
            _notify()
            return
        with progress_lock:
            if limit is not None and state.counters["attempted"] >= limit:
                return
            state.counters["attempted"] += 1
        cover_url = stored.strip() if stored and stored != _COVER_MISS else ""
        if not cover_url:
            lookup = fetch_beatleader_cover_url(level_id)
            if lookup.url:
                cover_url = lookup.url
                store_cover_url(db_path, level_id, cover_url)
            elif lookup.permanent_miss:
                store_cover_url(db_path, level_id, _COVER_MISS)
                with progress_lock:
                    state.counters["unavailable"] += 1
                    state.detail = f"No BeatLeader cover for {level_id}"
                _notify()
                return
            else:
                with progress_lock:
                    state.counters["failed"] += 1
                    state.detail = f"Lookup failed for {level_id}: {lookup.error or 'error'}"
                _notify()
                return
        with progress_lock:
            state.detail = f"Downloading {level_id}…"
        _notify()
        if download_cover_file(cover_url, dest):
            _ensure_pack_cover_for_song(db_path, level_id, packs)
            with progress_lock:
                state.counters["downloaded"] += 1
                state.detail = f"Saved {level_id}"
            _notify()
            return
        with progress_lock:
            state.counters["failed"] += 1
            state.detail = f"Download failed for {level_id}"
        _notify()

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
    # Work queue: songs that still need a file (optionally retry permanent misses).
    work_ids = [
        level_id
        for level_id in ordered
        if not song_cover_path(db_path, level_id).is_file()
        and (retry_misses or by_level.get(level_id, "") != _COVER_MISS)
    ]
    work_total = len(work_ids)
    _notify()

    with ThreadPoolExecutor(max_workers=_FETCH_WORKERS) as pool:
        futures = [pool.submit(_fetch_one, level_id) for level_id in work_ids]
        for future in as_completed(futures):
            if _cancelled():
                with progress_lock:
                    state.cancelled = True
                for pending in futures:
                    pending.cancel()
                break
            with progress_lock:
                if limit is not None and state.counters["attempted"] >= limit:
                    break
            future.result()

    _refresh_pack_covers(db_path)
    cancelled = _cancelled() or state.cancelled
    cached = cached_song_cover_count(db_path)
    message = (
        f"Song covers: {cached}/{total_songs}"
        f" (downloaded {state.counters['downloaded']},"
        f" failed {state.counters['failed']},"
        f" unavailable {state.counters['unavailable']})"
    )
    if cancelled:
        message = f"Cover download cancelled. {message}"
    final = CoverFetchResult(
        attempted=state.counters["attempted"],
        downloaded=state.counters["downloaded"],
        failed=state.counters["failed"],
        skipped=state.counters["skipped"],
        unavailable=state.counters["unavailable"],
        cancelled=cancelled,
        total_songs=total_songs,
        cached=cached,
        message=message,
    )
    if on_progress is not None:
        done_units = (
            state.counters["downloaded"]
            + state.counters["failed"]
            + state.counters["unavailable"]
            + state.counters["skipped"]
        )
        on_progress(
            CoverFetchProgress(
                total_songs=total_songs,
                cached=cached,
                work_done=work_total if not cancelled else done_units,
                work_total=max(work_total, 1),
                downloaded=state.counters["downloaded"],
                failed=state.counters["failed"],
                skipped=state.counters["skipped"],
                unavailable=state.counters["unavailable"],
                current_level_id="",
                detail=message,
                cancelled=cancelled,
            )
        )
    return final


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
