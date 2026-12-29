---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `covers.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `CoverFetchProgress`](#%EF%B8%8F-class-coverfetchprogress)
- [🏛️ Class `CoverFetchResult`](#%EF%B8%8F-class-coverfetchresult)
- [🏛️ Class `MissingSongCover`](#%EF%B8%8F-class-missingsongcover)
- [🏛️ Class `PackCoverFetchResult`](#%EF%B8%8F-class-packcoverfetchresult)
- [🔧 Function `cached_pack_cover_count`](#-function-cached_pack_cover_count)
- [🔧 Function `cached_song_cover_count`](#-function-cached_song_cover_count)
- [🔧 Function `clean_song_title`](#-function-clean_song_title)
- [🔧 Function `clear_all_song_covers`](#-function-clear_all_song_covers)
- [🔧 Function `clear_cover_misses`](#-function-clear_cover_misses)
- [🔧 Function `clear_pack_cover`](#-function-clear_pack_cover)
- [🔧 Function `covers_root`](#-function-covers_root)
- [🔧 Function `download_cover_file`](#-function-download_cover_file)
- [🔧 Function `ensure_cover_dirs`](#-function-ensure_cover_dirs)
- [🔧 Function `fetch_beatleader_cover_url`](#-function-fetch_beatleader_cover_url)
- [🔧 Function `fetch_beatleader_title_cover_url`](#-function-fetch_beatleader_title_cover_url)
- [🔧 Function `fetch_beatsaver_cover_url`](#-function-fetch_beatsaver_cover_url)
- [🔧 Function `fetch_deezer_cover_url`](#-function-fetch_deezer_cover_url)
- [🔧 Function `fetch_itunes_cover_url`](#-function-fetch_itunes_cover_url)
- [🔧 Function `fetch_missing_pack_covers`](#-function-fetch_missing_pack_covers)
- [🔧 Function `fetch_missing_song_covers`](#-function-fetch_missing_song_covers)
- [🔧 Function `fetch_song_cover_url`](#-function-fetch_song_cover_url)
- [🔧 Function `fetch_spotify_pack_track_cover_url`](#-function-fetch_spotify_pack_track_cover_url)
- [🔧 Function `fetch_spotify_playlist_cover_url`](#-function-fetch_spotify_playlist_cover_url)
- [🔧 Function `has_dedicated_pack_cover`](#-function-has_dedicated_pack_cover)
- [🔧 Function `invalidate_song_cover`](#-function-invalidate_song_cover)
- [🔧 Function `list_songs_without_covers`](#-function-list_songs_without_covers)
- [🔧 Function `load_spotify_pack_playlist_ids`](#-function-load_spotify_pack_playlist_ids)
- [🔧 Function `load_spotify_song_cover_index`](#-function-load_spotify_song_cover_index)
- [🔧 Function `pack_cover_path`](#-function-pack_cover_path)
- [🔧 Function `resolve_cached_pack_cover`](#-function-resolve_cached_pack_cover)
- [🔧 Function `resolve_cached_song_cover`](#-function-resolve_cached_song_cover)
- [🔧 Function `safe_cover_stem`](#-function-safe_cover_stem)
- [🔧 Function `set_pack_cover_from_file`](#-function-set_pack_cover_from_file)
- [🔧 Function `song_cover_path`](#-function-song_cover_path)
- [🔧 Function `store_cover_url`](#-function-store_cover_url)

</details>

## 🏛️ Class `CoverFetchProgress`

```python
class CoverFetchProgress
```

Live progress snapshot for cover downloads.

<details>
<summary>Code:</summary>

```python
class CoverFetchProgress:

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
```

</details>

## 🏛️ Class `CoverFetchResult`

```python
class CoverFetchResult
```

Outcome of a cover download pass.

<details>
<summary>Code:</summary>

```python
class CoverFetchResult:

    attempted: int
    downloaded: int
    failed: int
    skipped: int
    unavailable: int
    cancelled: bool
    total_songs: int
    cached: int
    message: str
```

</details>

## 🏛️ Class `MissingSongCover`

```python
class MissingSongCover
```

Official song that still has no cached cover file.

<details>
<summary>Code:</summary>

```python
class MissingSongCover:

    level_id: str
    title: str
    pack: str
    status: str
```

</details>

## 🏛️ Class `PackCoverFetchResult`

```python
class PackCoverFetchResult
```

Outcome of an album/pack cover download pass.

<details>
<summary>Code:</summary>

```python
class PackCoverFetchResult:

    attempted: int
    downloaded: int
    failed: int
    skipped: int
    unmatched: int
    cancelled: bool
    total_packs: int
    cached: int
    message: str
```

</details>

## 🔧 Function `cached_pack_cover_count`

```python
def cached_pack_cover_count(db_path: Path) -> int
```

Return how many dedicated pack cover files exist under `beat_saber_img/packs`.

<details>
<summary>Code:</summary>

```python
def cached_pack_cover_count(db_path: Path) -> int:
    packs_dir = covers_root(db_path) / "packs"
    if not packs_dir.is_dir():
        return 0
    return sum(
        1
        for path in packs_dir.iterdir()
        if path.is_file() and path.suffix.lower() in {".jpg", ".jpeg", ".png", ".webp"}
    )
```

</details>

## 🔧 Function `cached_song_cover_count`

```python
def cached_song_cover_count(db_path: Path) -> int
```

Return how many official songs have a resolvable cached cover file.

<details>
<summary>Code:</summary>

```python
def cached_song_cover_count(db_path: Path) -> int:
    _maybe_normalize_song_cover_filenames(db_path)
    songs, _ = _load_cover_work(db_path)
    return sum(1 for song in songs if resolve_cached_song_cover(db_path, song.level_id) is not None)
```

</details>

## 🔧 Function `clean_song_title`

```python
def clean_song_title(title: str) -> str
```

Strip Beat Saber `Release: …` suffixes from an official catalog title.

<details>
<summary>Code:</summary>

```python
def clean_song_title(title: str) -> str:
    return _RELEASE_SUFFIX_RE.sub("", title).strip() or title.strip()
```

</details>

## 🔧 Function `clear_all_song_covers`

```python
def clear_all_song_covers(db_path: Path) -> int
```

Delete every cached song cover file and clear `cover_url` for official songs.

<details>
<summary>Code:</summary>

```python
def clear_all_song_covers(db_path: Path) -> int:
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
```

</details>

## 🔧 Function `clear_cover_misses`

```python
def clear_cover_misses(db_path: Path) -> int
```

Clear permanent cover-miss markers so the next fetch retries lookups.

<details>
<summary>Code:</summary>

```python
def clear_cover_misses(db_path: Path) -> int:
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
```

</details>

## 🔧 Function `clear_pack_cover`

```python
def clear_pack_cover(db_path: Path, pack: str) -> bool
```

Remove the dedicated pack cover file when present. Return `True` if deleted.

<details>
<summary>Code:</summary>

```python
def clear_pack_cover(db_path: Path, pack: str) -> bool:
    path = pack_cover_path(db_path, pack)
    if not path.is_file():
        return False
    path.unlink(missing_ok=True)
    return True
```

</details>

## 🔧 Function `covers_root`

```python
def covers_root(db_path: Path) -> Path
```

Return `{db.parent}/beat_saber_img` beside the tracker database.

<details>
<summary>Code:</summary>

```python
def covers_root(db_path: Path) -> Path:
    return Path(db_path).resolve().parent / "beat_saber_img"
```

</details>

## 🔧 Function `download_cover_file`

```python
def download_cover_file(url: str, dest: Path, *, timeout_s: float = _DOWNLOAD_TIMEOUT_S) -> bool
```

Download `url` into `dest` (image bytes). Return `True` on success.

<details>
<summary>Code:</summary>

```python
def download_cover_file(url: str, dest: Path, *, timeout_s: float = _DOWNLOAD_TIMEOUT_S) -> bool:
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
```

</details>

## 🔧 Function `ensure_cover_dirs`

```python
def ensure_cover_dirs(db_path: Path) -> Path
```

Create `beat_saber_img/songs` and `packs` folders; return the root.

<details>
<summary>Code:</summary>

```python
def ensure_cover_dirs(db_path: Path) -> Path:
    root = covers_root(db_path)
    (root / "songs").mkdir(parents=True, exist_ok=True)
    (root / "packs").mkdir(parents=True, exist_ok=True)
    return root
```

</details>

## 🔧 Function `fetch_beatleader_cover_url`

```python
def fetch_beatleader_cover_url(level_id: str, *, timeout_s: float = _API_TIMEOUT_S) -> _CoverUrlLookup
```

Look up a BeatLeader `coverImage` URL for an official `level_id`.

<details>
<summary>Code:</summary>

```python
def fetch_beatleader_cover_url(level_id: str, *, timeout_s: float = _API_TIMEOUT_S) -> _CoverUrlLookup:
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
```

</details>

## 🔧 Function `fetch_beatleader_title_cover_url`

```python
def fetch_beatleader_title_cover_url(title: str, pack: str, *, level_id: str = '', timeout_s: float = _API_TIMEOUT_S) -> _CoverUrlLookup
```

Fall back to a BeatLeader leaderboard cover matched by song title.

<details>
<summary>Code:</summary>

```python
def fetch_beatleader_title_cover_url(
    title: str,
    pack: str,
    *,
    level_id: str = "",
    timeout_s: float = _API_TIMEOUT_S,
) -> _CoverUrlLookup:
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
```

</details>

## 🔧 Function `fetch_beatsaver_cover_url`

```python
def fetch_beatsaver_cover_url(title: str, *, timeout_s: float = _FALLBACK_TIMEOUT_S) -> _CoverUrlLookup
```

Fall back to a BeatSaver map cover when title search finds a close match.

<details>
<summary>Code:</summary>

```python
def fetch_beatsaver_cover_url(title: str, *, timeout_s: float = _FALLBACK_TIMEOUT_S) -> _CoverUrlLookup:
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
```

</details>

## 🔧 Function `fetch_deezer_cover_url`

```python
def fetch_deezer_cover_url(title: str, pack: str, *, level_id: str = '', timeout_s: float = _FALLBACK_TIMEOUT_S) -> _CoverUrlLookup
```

Look up album art on Deezer using song title and pack/artist name.

<details>
<summary>Code:</summary>

```python
def fetch_deezer_cover_url(
    title: str,
    pack: str,
    *,
    level_id: str = "",
    timeout_s: float = _FALLBACK_TIMEOUT_S,
) -> _CoverUrlLookup:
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
```

</details>

## 🔧 Function `fetch_itunes_cover_url`

```python
def fetch_itunes_cover_url(title: str, pack: str, *, level_id: str = '', timeout_s: float = _MUSIC_TIMEOUT_S) -> _CoverUrlLookup
```

Look up album art on the iTunes Search API.

<details>
<summary>Code:</summary>

```python
def fetch_itunes_cover_url(
    title: str,
    pack: str,
    *,
    level_id: str = "",
    timeout_s: float = _MUSIC_TIMEOUT_S,
) -> _CoverUrlLookup:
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
```

</details>

## 🔧 Function `fetch_missing_pack_covers`

```python
def fetch_missing_pack_covers(db_path: Path, *, overwrite: bool = True, cancel_event: threading.Event | None = None, on_progress: Callable[[int, int, str], None] | None = None) -> PackCoverFetchResult
```

Download dedicated album covers from curated Spotify playlist oEmbed URLs.

Pack names map to public Beat Saber Spotify playlists shipped in
`spotify_pack_playlists.json`. Existing song-copied pack files are cleared once
so the Albums grid stops showing a random track cover as the album art.

`on_progress` receives `(done, total, detail)` after each pack is handled.

<details>
<summary>Code:</summary>

```python
def fetch_missing_pack_covers(
    db_path: Path,
    *,
    overwrite: bool = True,
    cancel_event: threading.Event | None = None,
    on_progress: Callable[[int, int, str], None] | None = None,
) -> PackCoverFetchResult:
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
```

</details>

## 🔧 Function `fetch_missing_song_covers`

```python
def fetch_missing_song_covers(db_path: Path, *, limit: int | None = None, retry_misses: bool = False, cancel_event: threading.Event | None = None, on_progress: Callable[[CoverFetchProgress], None] | None = None) -> CoverFetchResult
```

Download missing official song covers into `beat_saber_img/songs`.

Prefer one song per pack early so the Albums grid has a temporary fallback
while dedicated pack covers are still missing. Pack slots are never overwritten
with song art (use [`fetch_missing_pack_covers`](#-function-fetch_missing_pack_covers) / Set album cover).

<details>
<summary>Code:</summary>

```python
def fetch_missing_song_covers(
    db_path: Path,
    *,
    limit: int | None = None,
    retry_misses: bool = False,
    cancel_event: threading.Event | None = None,
    on_progress: Callable[[CoverFetchProgress], None] | None = None,
) -> CoverFetchResult:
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
```

</details>

## 🔧 Function `fetch_song_cover_url`

```python
def fetch_song_cover_url(level_id: str, title: str, pack: str) -> _CoverUrlLookup
```

Resolve a cover URL via Spotify pack tracks, BeatLeader, then iTunes/Deezer.

<details>
<summary>Code:</summary>

```python
def fetch_song_cover_url(level_id: str, title: str, pack: str) -> _CoverUrlLookup:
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
```

</details>

## 🔧 Function `fetch_spotify_pack_track_cover_url`

```python
def fetch_spotify_pack_track_cover_url(title: str, pack: str) -> _CoverUrlLookup
```

Match a curated Beat Saber Spotify playlist track cover by pack + title.

<details>
<summary>Code:</summary>

```python
def fetch_spotify_pack_track_cover_url(title: str, pack: str) -> _CoverUrlLookup:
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
```

</details>

## 🔧 Function `fetch_spotify_playlist_cover_url`

```python
def fetch_spotify_playlist_cover_url(playlist_id: str, *, timeout_s: float = _MUSIC_TIMEOUT_S) -> str | None
```

Return the public oEmbed thumbnail URL for a Spotify playlist ID.

<details>
<summary>Code:</summary>

```python
def fetch_spotify_playlist_cover_url(playlist_id: str, *, timeout_s: float = _MUSIC_TIMEOUT_S) -> str | None:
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
```

</details>

## 🔧 Function `has_dedicated_pack_cover`

```python
def has_dedicated_pack_cover(db_path: Path, pack: str) -> bool
```

Return `True` when a dedicated album cover file exists for `pack`.

<details>
<summary>Code:</summary>

```python
def has_dedicated_pack_cover(db_path: Path, pack: str) -> bool:
    return pack_cover_path(db_path, pack).is_file()
```

</details>

## 🔧 Function `invalidate_song_cover`

```python
def invalidate_song_cover(db_path: Path, level_id: str) -> None
```

Delete the cached cover file and clear the stored cover URL for `level_id`.

<details>
<summary>Code:</summary>

```python
def invalidate_song_cover(db_path: Path, level_id: str) -> None:
    path = song_cover_path(db_path, level_id)
    if path.is_file():
        path.unlink(missing_ok=True)
    store_cover_url(db_path, level_id, "")
```

</details>

## 🔧 Function `list_songs_without_covers`

```python
def list_songs_without_covers(db_path: Path) -> tuple[MissingSongCover, ...]
```

Return official songs that still lack a cached cover file.

<details>
<summary>Code:</summary>

```python
def list_songs_without_covers(db_path: Path) -> tuple[MissingSongCover, ...]:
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
```

</details>

## 🔧 Function `load_spotify_pack_playlist_ids`

```python
def load_spotify_pack_playlist_ids() -> dict[str, str]
```

Load pack name → Spotify playlist ID from packaged JSON.

<details>
<summary>Code:</summary>

```python
def load_spotify_pack_playlist_ids() -> dict[str, str]:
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
```

</details>

## 🔧 Function `load_spotify_song_cover_index`

```python
def load_spotify_song_cover_index() -> dict[str, dict[str, str]]
```

Load pack → `{normalized_title: cover_url}` from curated Spotify track JSON.

<details>
<summary>Code:</summary>

```python
def load_spotify_song_cover_index() -> dict[str, dict[str, str]]:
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
```

</details>

## 🔧 Function `pack_cover_path`

```python
def pack_cover_path(db_path: Path, pack: str) -> Path
```

Return the on-disk path for a dedicated pack cover (may not exist yet).

<details>
<summary>Code:</summary>

```python
def pack_cover_path(db_path: Path, pack: str) -> Path:
    return covers_root(db_path) / "packs" / f"{safe_cover_stem(pack)}.jpg"
```

</details>

## 🔧 Function `resolve_cached_pack_cover`

```python
def resolve_cached_pack_cover(db_path: Path, pack: str, song_level_ids: list[str]) -> Path | None
```

Return dedicated pack cover, else the first existing song cover in the pack.

<details>
<summary>Code:</summary>

```python
def resolve_cached_pack_cover(db_path: Path, pack: str, song_level_ids: list[str]) -> Path | None:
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
```

</details>

## 🔧 Function `resolve_cached_song_cover`

```python
def resolve_cached_song_cover(db_path: Path, level_id: str) -> Path | None
```

Return an existing song cover path, or `None` when missing.

<details>
<summary>Code:</summary>

```python
def resolve_cached_song_cover(db_path: Path, level_id: str) -> Path | None:
    path = song_cover_path(db_path, level_id)
    return path if path.is_file() else None
```

</details>

## 🔧 Function `safe_cover_stem`

```python
def safe_cover_stem(value: str) -> str
```

Sanitize `value` for use as a cover filename stem.

<details>
<summary>Code:</summary>

```python
def safe_cover_stem(value: str) -> str:
    cleaned = _SAFE_RE.sub("_", value.strip()).strip("._")
    return (cleaned or "unknown")[:160]
```

</details>

## 🔧 Function `set_pack_cover_from_file`

```python
def set_pack_cover_from_file(db_path: Path, pack: str, source: Path) -> bool
```

Copy/replace the dedicated pack cover from a local image file.

<details>
<summary>Code:</summary>

```python
def set_pack_cover_from_file(db_path: Path, pack: str, source: Path) -> bool:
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
```

</details>

## 🔧 Function `song_cover_path`

```python
def song_cover_path(db_path: Path, level_id: str) -> Path
```

Return the on-disk path for a song cover (may not exist yet).

<details>
<summary>Code:</summary>

```python
def song_cover_path(db_path: Path, level_id: str) -> Path:
    return covers_root(db_path) / "songs" / f"{safe_cover_stem(level_id)}.jpg"
```

</details>

## 🔧 Function `store_cover_url`

```python
def store_cover_url(db_path: Path, level_id: str, cover_url: str) -> None
```

Persist `cover_url` on the `songs` row when the column exists.

<details>
<summary>Code:</summary>

```python
def store_cover_url(db_path: Path, level_id: str, cover_url: str) -> None:
    with _STORE_LOCK, sqlite3.connect(db_path) as conn:
        cols = {str(row[1]) for row in conn.execute("PRAGMA table_info(songs)")}
        if "cover_url" not in cols:
            return
        conn.execute(
            "UPDATE songs SET cover_url = ? WHERE level_id = ?",
            (cover_url, level_id),
        )
        conn.commit()
```

</details>
