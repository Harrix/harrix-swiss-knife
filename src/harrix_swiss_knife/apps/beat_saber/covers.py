"""Beat Saber album/song cover cache next to the tracker database."""

from __future__ import annotations

import json
import re
import shutil
import sqlite3
import threading
import time
import unicodedata
import urllib.error
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor, as_completed
from dataclasses import dataclass, field
from difflib import SequenceMatcher
from http import HTTPStatus
from importlib import resources
from pathlib import Path
from typing import TYPE_CHECKING

from harrix_swiss_knife.beat_saber_saves.catalog_sync import bundled_logo_path
from harrix_swiss_knife.beat_saber_saves.pack_order import UNASSIGNED_SONGS_PACK

if TYPE_CHECKING:
    from collections.abc import Callable

_USER_AGENT = "HarrixSwissKnife/1.0 (Beat Saber tracker; +https://github.com/Harrix/harrix-swiss-knife)"
# BeatLeader leaderboard id = `{levelId}{diff}{mode}` (Expert/Normal/Hard/Ex+/Easy x Standard).
_DIFFICULTY_SUFFIXES = ("71", "31", "51", "91", "11")
_SAFE_RE = re.compile(r"[^\w.\-]+", re.UNICODE)
_RELEASE_SUFFIX_RE = re.compile(r"\s*Release:\s*.*$", re.IGNORECASE)
_NON_ALNUM_RE = re.compile(r"[^a-z0-9]+")
_COVER_MISS = "-"
_COVER_SOURCE_MARKER = ".cover_source_v2"
# Pack slots used to be filled by copying the first song cover; clear those once.
_PACK_COVER_MARKER = ".pack_cover_source_v1"
_API_TIMEOUT_S = 6.0
_MUSIC_TIMEOUT_S = 8.0
_FALLBACK_TIMEOUT_S = 4.0
_DOWNLOAD_TIMEOUT_S = 12.0
_FETCH_WORKERS = 8
_MUSIC_API_WORKERS = 3
_STORE_LOCK = threading.Lock()
_MUSIC_API_SEM = threading.Semaphore(_MUSIC_API_WORKERS)
_NON_ARTIST_PACK_FRAGMENTS = (
    "original soundtrack",
    "from saves",
    "monstercat",
    "mixtape",
    "ost",
    "shock drops",
    "extras",
)
# Shock Drop singles use the anthology pack name, not the recording artist.
_LEVEL_ARTIST_OVERRIDES: dict[str, str] = {
    "Abracadabra": "Lady Gaga",
    "APT": "ROSÉ",
    "BirdsOfAFeather": "Billie Eilish",
    "Espresso": "Sabrina Carpenter",
    "Gabriela": "KATSEYE",
    "Ghostbusters": "Ray Parker Jr.",
    "Houdini": "Eminem",
    "MePortoBonito": "Bad Bunny",
    "NotLikeUs": "Kendrick Lamar",
    "SpookyScarySkeletons": "Andrew Gold",
    "StressedOut": "twenty one pilots",
    "Zombie": "The Cranberries",
}
# Manual Spotify CDN covers when pack/title matching cannot resolve a track.
_LEVEL_COVER_URL_OVERRIDES: dict[str, str] = {
    "100BillsCamelliaS215StepRemixRelease5May2022": (
        "https://image-cdn-fa.spotifycdn.com/image/ab67616d0000b273b344c91a073358142c2c0df7"
    ),
    "BurningUp": "https://image-cdn-fa.spotifycdn.com/image/ab67616d0000b273ad7586bf7c4cccada24a36ce",
    "DnaLamar": "https://image-cdn-ak.spotifycdn.com/image/ab67616d0000b2738b52c6b9bc4e43d873869699",
    "GhostsNStuff": "https://image-cdn-fa.spotifycdn.com/image/ab67616d0000b273d49d976721f4dc6b3c6225ad",
    "MySongsKnow": "https://image-cdn-ak.spotifycdn.com/image/ab67616d0000b273483a98632e23f6d2623ab75c",
    "PrimeTimeLive": "https://image-cdn-fa.spotifycdn.com/image/ab67616d0000b273673288fb985e5c194536ae27",
    "PrimeTimeOfYourLifeBrainwasherRollinAliveLive2007": (
        "https://image-cdn-fa.spotifycdn.com/image/ab67616d0000b273673288fb985e5c194536ae27"
    ),
    "ScaryMonstersAndNiceSprites": (
        "https://image-cdn-fa.spotifycdn.com/image/ab67616d0000b2730d9a6a2a68b4010c5b21a38c"
    ),
}
_COVER_ARTIST_OVERRIDE_MARKER = ".cover_artist_override_v1"
_COVER_SPOTIFY_TRACKS_MARKER = ".cover_spotify_tracks_v1"
_COVER_FILENAME_CASE_MARKER = ".cover_filename_case_v1"
_SPOTIFY_TITLE_FUZZY_MIN_RATIO = 0.84
# Mutable one-slot cache avoids `global` when loading curated Spotify track covers.
_SPOTIFY_SONG_COVERS_CACHE: list[dict[str, dict[str, str]] | None] = [None]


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
class MissingSongCover:
    """Official song that still has no cached cover file."""

    level_id: str
    title: str
    pack: str
    status: str


@dataclass(frozen=True, slots=True)
class PackCoverFetchResult:
    """Outcome of an album/pack cover download pass."""

    attempted: int
    downloaded: int
    failed: int
    skipped: int
    unmatched: int
    cancelled: bool
    total_packs: int
    cached: int
    message: str


@dataclass(frozen=True, slots=True)
class _CoverUrlLookup:
    url: str | None
    permanent_miss: bool
    error: str = ""
    source: str = ""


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


@dataclass(frozen=True, slots=True)
class _SongCoverMeta:
    level_id: str
    cover_url: str
    title: str
    pack: str


def cached_pack_cover_count(db_path: Path) -> int:
    """Return how many dedicated pack cover files exist under `beat_saber_img/packs`."""
    packs_dir = covers_root(db_path) / "packs"
    if not packs_dir.is_dir():
        return 0
    return sum(
        1
        for path in packs_dir.iterdir()
        if path.is_file() and path.suffix.lower() in {".jpg", ".jpeg", ".png", ".webp"}
    )


def cached_song_cover_count(db_path: Path) -> int:
    """Return how many official songs have a resolvable cached cover file."""
    _maybe_normalize_song_cover_filenames(db_path)
    songs, _ = _load_cover_work(db_path)
    return sum(1 for song in songs if resolve_cached_song_cover(db_path, song.level_id) is not None)


def clean_song_title(title: str) -> str:
    """Strip Beat Saber `Release: …` suffixes from an official catalog title."""
    return _RELEASE_SUFFIX_RE.sub("", title).strip() or title.strip()


def clear_all_song_covers(db_path: Path) -> int:
    """Delete every cached song cover file and clear `cover_url` for official songs."""
    ensure_cover_dirs(db_path)
    songs_dir = covers_root(db_path) / "songs"
    removed = 0
    if songs_dir.is_dir():
        for path in songs_dir.iterdir():
            if path.is_file() and not path.name.startswith("."):
                path.unlink(missing_ok=True)
                removed += 1
    with _STORE_LOCK, sqlite3.connect(db_path) as conn:
        cols = {str(row[1]) for row in conn.execute("PRAGMA table_info(songs)")}
        if "cover_url" in cols:
            conn.execute("UPDATE songs SET cover_url = '' WHERE is_official = 1")
            conn.commit()
    return removed


def clear_cover_misses(db_path: Path) -> int:
    """Clear permanent cover-miss markers so the next fetch retries lookups."""
    with _STORE_LOCK, sqlite3.connect(db_path) as conn:
        cols = {str(row[1]) for row in conn.execute("PRAGMA table_info(songs)")}
        if "cover_url" not in cols:
            return 0
        cursor = conn.execute(
            "UPDATE songs SET cover_url = '' WHERE is_official = 1 AND cover_url = ?",
            (_COVER_MISS,),
        )
        conn.commit()
        return int(cursor.rowcount)


def clear_pack_cover(db_path: Path, pack: str) -> bool:
    """Remove the dedicated pack cover file when present. Return `True` if deleted."""
    path = pack_cover_path(db_path, pack)
    if not path.is_file():
        return False
    path.unlink(missing_ok=True)
    return True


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
            return _CoverUrlLookup(url=None, permanent_miss=False, error=last_error, source="beatleader")
        except (urllib.error.URLError, TimeoutError, json.JSONDecodeError, OSError) as exc:
            last_error = type(exc).__name__
            return _CoverUrlLookup(url=None, permanent_miss=False, error=last_error, source="beatleader")
        song = payload.get("song") if isinstance(payload, dict) else None
        if not isinstance(song, dict):
            continue
        cover = song.get("coverImage") or song.get("fullCoverImage")
        if isinstance(cover, str) and cover.startswith("http"):
            return _CoverUrlLookup(url=cover, permanent_miss=False, source="beatleader")
    if saw_not_found >= len(_DIFFICULTY_SUFFIXES):
        return _CoverUrlLookup(url=None, permanent_miss=False, error=last_error or "not found", source="beatleader")
    return _CoverUrlLookup(url=None, permanent_miss=False, error=last_error or "no cover", source="beatleader")


def fetch_beatleader_title_cover_url(
    title: str,
    pack: str,
    *,
    level_id: str = "",
    timeout_s: float = _API_TIMEOUT_S,
) -> _CoverUrlLookup:
    """Fall back to a BeatLeader leaderboard cover matched by song title."""
    cleaned = clean_song_title(title)
    if not cleaned:
        return _CoverUrlLookup(url=None, permanent_miss=False, error="empty title", source="beatleader-search")
    artists = _artist_candidates(pack, level_id=level_id)
    if not artists:
        # Anthology packs (Shock Drops / OST) match custom maps too easily by title alone.
        return _CoverUrlLookup(url=None, permanent_miss=True, error="ambiguous pack", source="beatleader-search")
    query = urllib.parse.quote(cleaned)
    url = f"https://api.beatleader.com/leaderboards?search={query}&type=all&count=20"
    try:
        request = urllib.request.Request(
            url,
            headers={"User-Agent": _USER_AGENT, "Accept": "application/json"},
        )
        with urllib.request.urlopen(request, timeout=timeout_s) as response:  # noqa: S310
            payload = json.loads(response.read().decode("utf-8", errors="replace"))
    except urllib.error.HTTPError as exc:
        return _CoverUrlLookup(
            url=None,
            permanent_miss=exc.code == HTTPStatus.NOT_FOUND,
            error=f"HTTP {exc.code}",
            source="beatleader-search",
        )
    except (urllib.error.URLError, TimeoutError, json.JSONDecodeError, OSError) as exc:
        return _CoverUrlLookup(
            url=None,
            permanent_miss=False,
            error=type(exc).__name__,
            source="beatleader-search",
        )
    rows = payload.get("data") if isinstance(payload, dict) else None
    if not isinstance(rows, list) or not rows:
        return _CoverUrlLookup(url=None, permanent_miss=True, error="no results", source="beatleader-search")
    want = _norm_text(cleaned)
    artist_tokens = [_norm_text(artist) for artist in artists]
    for row in rows:
        if not isinstance(row, dict):
            continue
        song = row.get("song")
        if not isinstance(song, dict):
            continue
        name = _norm_text(str(song.get("name") or ""))
        if want and want not in name and name not in want:
            continue
        author = _norm_text(str(song.get("author") or ""))
        if author and not any(
            token
            and (
                token in author or author in token or any(part in author for part in re.findall(r"[a-z0-9]{3,}", token))
            )
            for token in artist_tokens
        ):
            continue
        cover = song.get("coverImage") or song.get("fullCoverImage")
        if isinstance(cover, str) and cover.startswith("http"):
            return _CoverUrlLookup(url=cover, permanent_miss=False, source="beatleader-search")
    return _CoverUrlLookup(url=None, permanent_miss=True, error="no match", source="beatleader-search")


def fetch_beatsaver_cover_url(title: str, *, timeout_s: float = _FALLBACK_TIMEOUT_S) -> _CoverUrlLookup:
    """Fall back to a BeatSaver map cover when title search finds a close match."""
    cleaned = clean_song_title(title)
    if not cleaned:
        return _CoverUrlLookup(url=None, permanent_miss=False, error="empty title", source="beatsaver")
    query = urllib.parse.quote(f"{cleaned} Beat Saber")
    url = f"https://api.beatsaver.com/search/text/0?q={query}&sortOrder=Relevance"
    try:
        with _MUSIC_API_SEM:
            time.sleep(0.05)
            request = urllib.request.Request(
                url,
                headers={"User-Agent": _USER_AGENT, "Accept": "application/json"},
            )
            with urllib.request.urlopen(request, timeout=timeout_s) as response:  # noqa: S310
                payload = json.loads(response.read().decode("utf-8", errors="replace"))
    except urllib.error.HTTPError as exc:
        return _CoverUrlLookup(
            url=None,
            permanent_miss=exc.code == HTTPStatus.NOT_FOUND,
            error=f"HTTP {exc.code}",
            source="beatsaver",
        )
    except (urllib.error.URLError, TimeoutError, json.JSONDecodeError, OSError) as exc:
        return _CoverUrlLookup(url=None, permanent_miss=False, error=type(exc).__name__, source="beatsaver")
    want = _norm_text(cleaned)
    docs = payload.get("docs") if isinstance(payload, dict) else None
    if not isinstance(docs, list):
        return _CoverUrlLookup(url=None, permanent_miss=True, error="no results", source="beatsaver")
    for doc in docs[:8]:
        if not isinstance(doc, dict):
            continue
        name = _norm_text(str(doc.get("name") or ""))
        if want and want not in name and name not in want:
            continue
        versions = doc.get("versions")
        if not isinstance(versions, list) or not versions:
            continue
        version = versions[0]
        if not isinstance(version, dict):
            continue
        cover = version.get("coverURL")
        if isinstance(cover, str) and cover.startswith("http"):
            return _CoverUrlLookup(url=cover, permanent_miss=False, source="beatsaver")
    return _CoverUrlLookup(url=None, permanent_miss=True, error="no match", source="beatsaver")


def fetch_deezer_cover_url(
    title: str,
    pack: str,
    *,
    level_id: str = "",
    timeout_s: float = _FALLBACK_TIMEOUT_S,
) -> _CoverUrlLookup:
    """Look up album art on Deezer using song title and pack/artist name."""
    cleaned = clean_song_title(title)
    if not cleaned:
        return _CoverUrlLookup(url=None, permanent_miss=False, error="empty title", source="deezer")
    artists = _artist_candidates(pack, level_id=level_id)
    queries: list[str] = []
    if artists:
        for artist in artists[:2]:
            queries.append(f'artist:"{artist}" track:"{cleaned}"')
            queries.append(f"{artist} {cleaned}")
    else:
        queries.append(f"Beat Saber {cleaned}")
        queries.append(cleaned)
    want = _norm_text(cleaned)
    last_error = "no results"
    saw_empty = False
    for query in queries:
        lookup = _deezer_search(query, want=want, artists=artists, timeout_s=timeout_s)
        if lookup.url:
            return lookup
        if lookup.permanent_miss:
            saw_empty = True
            last_error = lookup.error or last_error
        elif lookup.error:
            return lookup
    return _CoverUrlLookup(
        url=None,
        permanent_miss=saw_empty,
        error=last_error,
        source="deezer",
    )


def fetch_itunes_cover_url(
    title: str,
    pack: str,
    *,
    level_id: str = "",
    timeout_s: float = _MUSIC_TIMEOUT_S,
) -> _CoverUrlLookup:
    """Look up album art on the iTunes Search API."""
    cleaned = clean_song_title(title)
    if not cleaned:
        return _CoverUrlLookup(url=None, permanent_miss=False, error="empty title", source="itunes")
    artists = _artist_candidates(pack, level_id=level_id)
    queries: list[str] = []
    if artists:
        queries.extend(f"{artist} {cleaned}" for artist in artists[:2])
    else:
        # Prefer bare title for anthology packs — "Beat Saber …" rarely helps.
        queries.extend((cleaned, f"Beat Saber {cleaned}"))
    want = _norm_text(cleaned)
    last_error = "no results"
    saw_empty = False
    for query in queries:
        lookup = _itunes_search(query, want=want, artists=artists, timeout_s=timeout_s)
        if lookup.url:
            return lookup
        if lookup.permanent_miss:
            saw_empty = True
            last_error = lookup.error or last_error
        elif lookup.error:
            return lookup
    return _CoverUrlLookup(
        url=None,
        permanent_miss=saw_empty,
        error=last_error,
        source="itunes",
    )


def fetch_missing_pack_covers(
    db_path: Path,
    *,
    overwrite: bool = True,
    cancel_event: threading.Event | None = None,
    on_progress: Callable[[int, int, str], None] | None = None,
) -> PackCoverFetchResult:
    """Download dedicated album covers from curated Spotify playlist oEmbed URLs.

    Pack names map to public Beat Saber Spotify playlists shipped in
    `spotify_pack_playlists.json`. Existing song-copied pack files are cleared once
    so the Albums grid stops showing a random track cover as the album art.

    `on_progress` receives `(done, total, detail)` after each pack is handled.

    """
    ensure_cover_dirs(db_path)
    _maybe_reset_song_copied_pack_covers(db_path)
    playlist_ids = load_spotify_pack_playlist_ids()
    _songs, packs = _load_cover_work(db_path)
    pack_names = sorted(packs.keys(), key=str.casefold)
    total_packs = len(pack_names)
    downloaded = 0
    failed = 0
    skipped = 0
    unmatched = 0
    attempted = 0
    cancelled = False
    done = 0

    def _report(detail: str) -> None:
        if on_progress is not None:
            on_progress(done, max(total_packs, 1), detail)

    for pack in pack_names:
        if cancel_event is not None and cancel_event.is_set():
            cancelled = True
            break
        dest = pack_cover_path(db_path, pack)
        if dest.is_file() and not overwrite:
            skipped += 1
            done += 1
            _report(f"Keep existing: {pack}")
            continue
        if pack == UNASSIGNED_SONGS_PACK:
            skipped += 1
            done += 1
            _report(f"Keep Beat Saber logo: {pack}")
            continue
        playlist_id = playlist_ids.get(pack)
        if not playlist_id:
            unmatched += 1
            done += 1
            _report(f"No Spotify mapping: {pack}")
            continue
        attempted += 1
        _report(f"Looking up {pack}…")
        cover_url = fetch_spotify_playlist_cover_url(playlist_id)
        if not cover_url:
            failed += 1
            done += 1
            _report(f"oEmbed failed: {pack}")
            continue
        _report(f"Downloading {pack}…")
        if download_cover_file(cover_url, dest):
            downloaded += 1
            done += 1
            _report(f"Saved {pack}")
        else:
            failed += 1
            done += 1
            _report(f"Download failed: {pack}")

    cached = cached_pack_cover_count(db_path)
    message = (
        f"Album covers: {cached}/{total_packs}"
        f" (downloaded {downloaded}, failed {failed}, skipped {skipped}, unmatched {unmatched})"
    )
    if cancelled:
        message = f"Album cover download cancelled. {message}"
    return PackCoverFetchResult(
        attempted=attempted,
        downloaded=downloaded,
        failed=failed,
        skipped=skipped,
        unmatched=unmatched,
        cancelled=cancelled,
        total_packs=total_packs,
        cached=cached,
        message=message,
    )


def fetch_missing_song_covers(
    db_path: Path,
    *,
    limit: int | None = None,
    retry_misses: bool = False,
    cancel_event: threading.Event | None = None,
    on_progress: Callable[[CoverFetchProgress], None] | None = None,
) -> CoverFetchResult:
    """Download missing official song covers into `beat_saber_img/songs`.

    Prefer one song per pack early so the Albums grid has a temporary fallback
    while dedicated pack covers are still missing. Pack slots are never overwritten
    with song art (use `fetch_missing_pack_covers` / Set album cover).

    """
    ensure_cover_dirs(db_path)
    _maybe_reset_stale_cover_misses(db_path)
    _maybe_reset_song_copied_pack_covers(db_path)
    _maybe_refresh_artist_override_covers(db_path)
    _maybe_reset_song_covers_for_spotify_tracks(db_path)
    _maybe_normalize_song_cover_filenames(db_path)
    if retry_misses:
        clear_cover_misses(db_path)
    songs, packs = _load_cover_work(db_path)
    by_level = {song.level_id: song for song in songs}
    total_songs = len(songs)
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
        meta = by_level.get(level_id)
        if meta is None:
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
        stored = meta.cover_url
        if stored == _COVER_MISS and not retry_misses:
            with progress_lock:
                state.counters["unavailable"] += 1
                state.detail = f"Unavailable: {level_id}"
            _notify()
            return
        with progress_lock:
            if limit is not None and state.counters["attempted"] >= limit:
                return
            state.counters["attempted"] += 1
        cover_url = stored.strip() if stored and stored != _COVER_MISS else ""
        looked_up = False
        if not cover_url:
            lookup = fetch_song_cover_url(level_id, meta.title, meta.pack)
            looked_up = True
            if lookup.url:
                cover_url = lookup.url
                store_cover_url(db_path, level_id, cover_url)
            elif lookup.permanent_miss:
                store_cover_url(db_path, level_id, _COVER_MISS)
                with progress_lock:
                    state.counters["unavailable"] += 1
                    state.detail = f"No cover for {level_id}"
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
            with progress_lock:
                state.counters["downloaded"] += 1
                state.detail = f"Saved {level_id}"
            _notify()
            return
        # Stale BeatSaver/iTunes URLs often 404 — clear and resolve once more.
        if not looked_up:
            store_cover_url(db_path, level_id, "")
            lookup = fetch_song_cover_url(level_id, meta.title, meta.pack)
            if lookup.url and lookup.url != cover_url and download_cover_file(lookup.url, dest):
                store_cover_url(db_path, level_id, lookup.url)
                with progress_lock:
                    state.counters["downloaded"] += 1
                    state.detail = f"Saved {level_id}"
                _notify()
                return
            if lookup.url:
                store_cover_url(db_path, level_id, lookup.url)
            elif lookup.permanent_miss:
                store_cover_url(db_path, level_id, _COVER_MISS)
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
            continue
        for level_id in level_ids:
            if level_id in by_level and level_id not in seen:
                priority.append(level_id)
                seen.add(level_id)
                break

    remaining = [song.level_id for song in songs if song.level_id not in seen]
    ordered = [*priority, *remaining]
    # Work queue: songs that still need a file (optionally retry permanent misses).
    work_ids = [
        level_id
        for level_id in ordered
        if not song_cover_path(db_path, level_id).is_file()
        and (retry_misses or by_level[level_id].cover_url != _COVER_MISS)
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


def fetch_song_cover_url(level_id: str, title: str, pack: str) -> _CoverUrlLookup:
    """Resolve a cover URL via Spotify pack tracks, BeatLeader, then iTunes/Deezer."""
    override = _LEVEL_COVER_URL_OVERRIDES.get(level_id.strip())
    if override:
        return _CoverUrlLookup(url=override, permanent_miss=False, source="manual")
    lookups: list[_CoverUrlLookup] = []
    spotify = fetch_spotify_pack_track_cover_url(title, pack)
    lookups.append(spotify)
    if spotify.url:
        return spotify
    beatleader = fetch_beatleader_cover_url(level_id)
    lookups.append(beatleader)
    if beatleader.url:
        return beatleader
    itunes = fetch_itunes_cover_url(title, pack, level_id=level_id)
    lookups.append(itunes)
    if itunes.url:
        return itunes
    deezer = fetch_deezer_cover_url(title, pack, level_id=level_id)
    lookups.append(deezer)
    if deezer.url:
        return deezer
    # Do not fall back to BeatSaver / loose BeatLeader title search — wrong official covers.
    if any(not item.permanent_miss for item in lookups if not item.url):
        err = next((item.error for item in reversed(lookups) if item.error), "lookup failed")
        source = next((item.source for item in reversed(lookups) if item.error), "all")
        return _CoverUrlLookup(url=None, permanent_miss=False, error=err, source=source)
    return _CoverUrlLookup(
        url=None,
        permanent_miss=True,
        error=next((item.error for item in reversed(lookups) if item.error), "not found"),
        source="all",
    )


def fetch_spotify_pack_track_cover_url(title: str, pack: str) -> _CoverUrlLookup:
    """Match a curated Beat Saber Spotify playlist track cover by pack + title."""
    cleaned = clean_song_title(title)
    if not cleaned or not pack.strip():
        return _CoverUrlLookup(url=None, permanent_miss=False, error="empty", source="spotify-track")
    index = load_spotify_song_cover_index()
    pack_map = index.get(pack.strip())
    if not pack_map:
        return _CoverUrlLookup(url=None, permanent_miss=True, error="no pack index", source="spotify-track")
    want = _norm_text(cleaned)
    direct = pack_map.get(want)
    if direct:
        return _CoverUrlLookup(url=direct, permanent_miss=False, source="spotify-track")
    best_key = ""
    best_url = ""
    for key, url in pack_map.items():
        if want and (want in key or key in want) and len(key) > len(best_key):
            best_key = key
            best_url = url
    if best_url:
        return _CoverUrlLookup(url=best_url, permanent_miss=False, source="spotify-track")
    # Spotify playlist titles sometimes typo official names (e.g. Camellia Atomosphere).
    fuzzy_url = ""
    fuzzy_score = 0.0
    for key, url in pack_map.items():
        if not want or not key:
            continue
        score = SequenceMatcher(None, want, key).ratio()
        if score > fuzzy_score:
            fuzzy_score = score
            fuzzy_url = url
    if fuzzy_url and fuzzy_score >= _SPOTIFY_TITLE_FUZZY_MIN_RATIO:
        return _CoverUrlLookup(url=fuzzy_url, permanent_miss=False, source="spotify-track")
    return _CoverUrlLookup(url=None, permanent_miss=True, error="no match", source="spotify-track")


def fetch_spotify_playlist_cover_url(playlist_id: str, *, timeout_s: float = _MUSIC_TIMEOUT_S) -> str | None:
    """Return the public oEmbed thumbnail URL for a Spotify playlist ID."""
    cleaned = playlist_id.strip()
    if not cleaned:
        return None
    target = f"https://open.spotify.com/playlist/{cleaned}"
    url = "https://open.spotify.com/oembed?url=" + urllib.parse.quote(target)
    try:
        request = urllib.request.Request(
            url,
            headers={"User-Agent": _USER_AGENT, "Accept": "application/json"},
        )
        with urllib.request.urlopen(request, timeout=timeout_s) as response:  # noqa: S310
            payload = json.loads(response.read().decode("utf-8", errors="replace"))
    except (urllib.error.HTTPError, urllib.error.URLError, TimeoutError, json.JSONDecodeError, OSError):
        return None
    if not isinstance(payload, dict):
        return None
    thumb = payload.get("thumbnail_url")
    return thumb if isinstance(thumb, str) and thumb.startswith("http") else None


def has_dedicated_pack_cover(db_path: Path, pack: str) -> bool:
    """Return `True` when a dedicated album cover file exists for `pack`."""
    return pack_cover_path(db_path, pack).is_file()


def invalidate_song_cover(db_path: Path, level_id: str) -> None:
    """Delete the cached cover file and clear the stored cover URL for `level_id`."""
    path = song_cover_path(db_path, level_id)
    if path.is_file():
        path.unlink(missing_ok=True)
    store_cover_url(db_path, level_id, "")


def list_songs_without_covers(db_path: Path) -> tuple[MissingSongCover, ...]:
    """Return official songs that still lack a cached cover file."""
    songs, _ = _load_cover_work(db_path)
    missing: list[MissingSongCover] = []
    for song in songs:
        if song_cover_path(db_path, song.level_id).is_file():
            continue
        if song.cover_url == _COVER_MISS:
            status = "Unavailable"
        elif song.cover_url.strip():
            status = "Download failed"
        else:
            status = "Lookup failed"
        missing.append(
            MissingSongCover(
                level_id=song.level_id,
                title=clean_song_title(song.title),
                pack=song.pack,
                status=status,
            )
        )
    return tuple(missing)


def load_spotify_pack_playlist_ids() -> dict[str, str]:
    """Load pack name → Spotify playlist ID from packaged JSON."""
    package = resources.files("harrix_swiss_knife.beat_saber_saves")
    data_file = package.joinpath("data/spotify_pack_playlists.json")
    payload = json.loads(data_file.read_text(encoding="utf-8"))
    packs = payload.get("packs") if isinstance(payload, dict) else None
    if not isinstance(packs, dict):
        return {}
    return {
        str(pack): str(playlist_id)
        for pack, playlist_id in packs.items()
        if isinstance(pack, str) and isinstance(playlist_id, str) and pack and playlist_id
    }


def load_spotify_song_cover_index() -> dict[str, dict[str, str]]:
    """Load pack → `{normalized_title: cover_url}` from curated Spotify track JSON."""
    cached = _SPOTIFY_SONG_COVERS_CACHE[0]
    if cached is not None:
        return cached
    index: dict[str, dict[str, str]] = {}
    try:
        package = resources.files("harrix_swiss_knife.beat_saber_saves")
        data_file = package.joinpath("data/spotify_song_covers.json")
        payload = json.loads(data_file.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError, FileNotFoundError, TypeError, AttributeError):
        _SPOTIFY_SONG_COVERS_CACHE[0] = index
        return index
    packs = payload.get("packs") if isinstance(payload, dict) else None
    if not isinstance(packs, dict):
        _SPOTIFY_SONG_COVERS_CACHE[0] = index
        return index
    for pack, rows in packs.items():
        if not isinstance(pack, str) or not isinstance(rows, list):
            continue
        title_map: dict[str, str] = {}
        for row in rows:
            if not isinstance(row, dict):
                continue
            title = str(row.get("title") or "").strip()
            cover = _normalize_spotify_cover_url(str(row.get("cover_url") or "").strip())
            if not title or not cover.startswith("http"):
                continue
            title_map[_norm_text(title)] = cover
        if title_map:
            index[pack] = title_map
    _SPOTIFY_SONG_COVERS_CACHE[0] = index
    return index


def pack_cover_path(db_path: Path, pack: str) -> Path:
    """Return the on-disk path for a dedicated pack cover (may not exist yet)."""
    return covers_root(db_path) / "packs" / f"{safe_cover_stem(pack)}.jpg"


def resolve_cached_pack_cover(db_path: Path, pack: str, song_level_ids: list[str]) -> Path | None:
    """Return dedicated pack cover, else the first existing song cover in the pack."""
    pack_path = pack_cover_path(db_path, pack)
    if pack_path.is_file():
        return pack_path
    if pack.strip() == UNASSIGNED_SONGS_PACK:
        logo = bundled_logo_path()
        return logo if logo.is_file() else None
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


def set_pack_cover_from_file(db_path: Path, pack: str, source: Path) -> bool:
    """Copy/replace the dedicated pack cover from a local image file."""
    if not source.is_file():
        return False
    ensure_cover_dirs(db_path)
    dest = pack_cover_path(db_path, pack)
    tmp = dest.with_suffix(dest.suffix + ".part")
    try:
        shutil.copyfile(source, tmp)
        tmp.replace(dest)
    except OSError:
        if tmp.is_file():
            tmp.unlink(missing_ok=True)
        return False
    return True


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


def _artist_candidates(pack: str, *, level_id: str = "") -> list[str]:
    override = _LEVEL_ARTIST_OVERRIDES.get(level_id.strip())
    if override:
        return [override]
    pack_name = pack.strip()
    if not pack_name or _is_non_artist_pack(pack_name):
        return []
    parts = [part.strip() for part in re.split(r"\s+x\s+|\s*/\s*|\s+&\s+", pack_name, flags=re.IGNORECASE)]
    artists = [part for part in parts if part]
    if pack_name not in artists:
        artists.insert(0, pack_name)
    # Prefer specific artists before the full pack string duplicates.
    deduped: list[str] = []
    for artist in artists:
        if artist not in deduped:
            deduped.append(artist)
    return deduped


def _deezer_search(
    query: str,
    *,
    want: str,
    artists: list[str],
    timeout_s: float,
) -> _CoverUrlLookup:
    url = "https://api.deezer.com/search?q=" + urllib.parse.quote(query) + "&limit=8"
    try:
        with _MUSIC_API_SEM:
            time.sleep(0.05)
            request = urllib.request.Request(
                url,
                headers={"User-Agent": _USER_AGENT, "Accept": "application/json"},
            )
            with urllib.request.urlopen(request, timeout=timeout_s) as response:  # noqa: S310
                payload = json.loads(response.read().decode("utf-8", errors="replace"))
    except urllib.error.HTTPError as exc:
        return _CoverUrlLookup(
            url=None,
            permanent_miss=exc.code == HTTPStatus.NOT_FOUND,
            error=f"HTTP {exc.code}",
            source="deezer",
        )
    except (urllib.error.URLError, TimeoutError, json.JSONDecodeError, OSError) as exc:
        return _CoverUrlLookup(url=None, permanent_miss=False, error=type(exc).__name__, source="deezer")
    rows = payload.get("data") if isinstance(payload, dict) else None
    if not isinstance(rows, list) or not rows:
        return _CoverUrlLookup(url=None, permanent_miss=True, error="no results", source="deezer")
    artist_tokens = [_norm_text(artist) for artist in artists]
    for row in rows:
        if not isinstance(row, dict):
            continue
        title = _norm_text(str(row.get("title") or ""))
        if want and want not in title and title not in want:
            continue
        artist_obj = row.get("artist")
        artist_name = ""
        if isinstance(artist_obj, dict):
            artist_name = _norm_text(str(artist_obj.get("name") or ""))
        if artist_tokens and not any(
            token
            and (
                token in artist_name
                or artist_name in token
                or any(part in artist_name for part in re.findall(r"[a-z0-9]{3,}", token))
            )
            for token in artist_tokens
        ):
            continue
        album = row.get("album")
        if not isinstance(album, dict):
            continue
        cover = album.get("cover_xl") or album.get("cover_big") or album.get("cover_medium")
        if isinstance(cover, str) and cover.startswith("http"):
            return _CoverUrlLookup(url=cover, permanent_miss=False, source="deezer")
    return _CoverUrlLookup(url=None, permanent_miss=True, error="no match", source="deezer")


def _is_non_artist_pack(pack: str) -> bool:
    lowered = pack.casefold()
    return any(fragment in lowered for fragment in _NON_ARTIST_PACK_FRAGMENTS)


def _itunes_search(
    query: str,
    *,
    want: str,
    artists: list[str],
    timeout_s: float,
) -> _CoverUrlLookup:
    url = "https://itunes.apple.com/search?term=" + urllib.parse.quote(query) + "&entity=song&limit=8"
    try:
        with _MUSIC_API_SEM:
            time.sleep(0.05)
            request = urllib.request.Request(
                url,
                headers={"User-Agent": _USER_AGENT, "Accept": "application/json"},
            )
            with urllib.request.urlopen(request, timeout=timeout_s) as response:  # noqa: S310
                payload = json.loads(response.read().decode("utf-8", errors="replace"))
    except urllib.error.HTTPError as exc:
        return _CoverUrlLookup(
            url=None,
            permanent_miss=exc.code == HTTPStatus.NOT_FOUND,
            error=f"HTTP {exc.code}",
            source="itunes",
        )
    except (urllib.error.URLError, TimeoutError, json.JSONDecodeError, OSError) as exc:
        return _CoverUrlLookup(url=None, permanent_miss=False, error=type(exc).__name__, source="itunes")
    rows = payload.get("results") if isinstance(payload, dict) else None
    if not isinstance(rows, list) or not rows:
        return _CoverUrlLookup(url=None, permanent_miss=True, error="no results", source="itunes")
    artist_tokens = [_norm_text(artist) for artist in artists]
    for row in rows:
        if not isinstance(row, dict):
            continue
        title = _norm_text(str(row.get("trackName") or ""))
        if want and want not in title and title not in want:
            continue
        artist_name = _norm_text(str(row.get("artistName") or ""))
        if artist_tokens and not any(
            token
            and (
                token in artist_name
                or artist_name in token
                or any(part in artist_name for part in re.findall(r"[a-z0-9]{3,}", token))
            )
            for token in artist_tokens
        ):
            continue
        cover = str(row.get("artworkUrl100") or "")
        if cover.startswith("http"):
            cover = cover.replace("100x100bb", "600x600bb")
            return _CoverUrlLookup(url=cover, permanent_miss=False, source="itunes")
    return _CoverUrlLookup(url=None, permanent_miss=True, error="no match", source="itunes")


def _load_cover_work(db_path: Path) -> tuple[list[_SongCoverMeta], dict[str, list[str]]]:
    with sqlite3.connect(db_path) as conn:
        cols = {str(row[1]) for row in conn.execute("PRAGMA table_info(songs)")}
        has_cover = "cover_url" in cols
        has_title = "title" in cols
        if has_cover and has_title:
            song_rows = conn.execute(
                "SELECT level_id, cover_url, title, pack FROM songs WHERE is_official = 1 ORDER BY title COLLATE NOCASE"
            ).fetchall()
        elif has_cover:
            song_rows = [
                (level_id, cover_url, str(level_id), pack)
                for level_id, cover_url, pack in conn.execute(
                    "SELECT level_id, cover_url, pack FROM songs WHERE is_official = 1 ORDER BY title COLLATE NOCASE"
                ).fetchall()
            ]
        elif has_title:
            song_rows = conn.execute(
                "SELECT level_id, '', title, pack FROM songs WHERE is_official = 1 ORDER BY title COLLATE NOCASE"
            ).fetchall()
        else:
            song_rows = [
                (level_id, "", str(level_id), pack)
                for level_id, pack in conn.execute("SELECT level_id, pack FROM songs WHERE is_official = 1").fetchall()
            ]
    songs = [
        _SongCoverMeta(
            level_id=str(level_id),
            cover_url=str(cover_url or ""),
            title=str(title or level_id),
            pack=str(pack or ""),
        )
        for level_id, cover_url, title, pack in song_rows
    ]
    packs: dict[str, list[str]] = {}
    for song in songs:
        if song.pack:
            packs.setdefault(song.pack, []).append(song.level_id)
    return songs, packs


def _maybe_normalize_song_cover_filenames(db_path: Path) -> None:
    """Rename song covers so stems match `safe_cover_stem(level_id)` (fixes Windows case)."""
    root = ensure_cover_dirs(db_path)
    marker = root / _COVER_FILENAME_CASE_MARKER
    if marker.is_file():
        return
    songs_dir = root / "songs"
    if not songs_dir.is_dir():
        return
    songs, _ = _load_cover_work(db_path)
    by_fold = {
        path.stem.casefold(): path
        for path in songs_dir.iterdir()
        if path.is_file() and not path.name.startswith(".") and not path.name.endswith(".part")
    }
    for song in songs:
        want = song_cover_path(db_path, song.level_id)
        found = by_fold.get(want.stem.casefold())
        if found is None or found.name == want.name:
            continue
        try:
            if want.exists() and found.resolve() == want.resolve():
                tmp = want.with_name(want.name + ".renaming")
                found.rename(tmp)
                tmp.rename(want)
            elif not want.exists():
                found.rename(want)
            else:
                continue
        except OSError:
            continue
        by_fold[want.stem.casefold()] = want
    try:
        marker.write_text("1\n", encoding="utf-8")
    except OSError:
        return


def _maybe_refresh_artist_override_covers(db_path: Path) -> None:
    """One-time invalidate covers that were fetched with anthology pack as artist."""
    root = ensure_cover_dirs(db_path)
    marker = root / _COVER_ARTIST_OVERRIDE_MARKER
    if marker.is_file():
        return
    for level_id in _LEVEL_ARTIST_OVERRIDES:
        invalidate_song_cover(db_path, level_id)
    try:
        marker.write_text("1\n", encoding="utf-8")
    except OSError:
        return


def _maybe_reset_song_copied_pack_covers(db_path: Path) -> None:
    """One-time clear of pack slots that were filled by copying song covers."""
    root = ensure_cover_dirs(db_path)
    marker = root / _PACK_COVER_MARKER
    if marker.is_file():
        return
    packs_dir = root / "packs"
    if packs_dir.is_dir():
        for path in packs_dir.iterdir():
            if path.is_file() and not path.name.startswith("."):
                path.unlink(missing_ok=True)
    try:
        marker.write_text("1\n", encoding="utf-8")
    except OSError:
        return


def _maybe_reset_song_covers_for_spotify_tracks(db_path: Path) -> None:
    """One-time wipe of song covers so Spotify playlist track art can replace them."""
    root = ensure_cover_dirs(db_path)
    marker = root / _COVER_SPOTIFY_TRACKS_MARKER
    if marker.is_file():
        return
    if not load_spotify_song_cover_index():
        return
    clear_all_song_covers(db_path)
    try:
        marker.write_text("1\n", encoding="utf-8")
    except OSError:
        return


def _maybe_reset_stale_cover_misses(db_path: Path) -> None:
    """One-time clear of BeatLeader-only miss markers after cover-source upgrade."""
    root = ensure_cover_dirs(db_path)
    marker = root / _COVER_SOURCE_MARKER
    if marker.is_file():
        return
    clear_cover_misses(db_path)
    try:
        marker.write_text("2\n", encoding="utf-8")
    except OSError:
        return


def _norm_text(value: str) -> str:
    # Treat "&" like "and" so "Blood Sweat & Tears" matches "Blood, Sweat and Tears".
    normalized = value.replace("&", " and ")
    decomposed = unicodedata.normalize("NFKD", normalized)
    stripped = "".join(char for char in decomposed if not unicodedata.combining(char))
    return _NON_ALNUM_RE.sub("", stripped.casefold())


def _normalize_spotify_cover_url(url: str) -> str:
    """Prefer `image-cdn-*.spotifycdn.com` — `i.scdn.co` often blocks plain downloads."""
    cleaned = url.strip()
    if not cleaned:
        return cleaned
    for size in ("00004851", "00001e02"):
        cleaned = cleaned.replace(f"ab67616d{size}", "ab67616d0000b273")
    return cleaned.replace("https://i.scdn.co/image/", "https://image-cdn-ak.spotifycdn.com/image/")
