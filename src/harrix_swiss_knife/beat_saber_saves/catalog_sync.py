"""Refresh the official Beat Saber song catalog.

Pack and title membership comes from the Beat Games level-mappers page.
Wikipedia is the fallback when that page cannot be read. `level_id` values
come from the bundled catalog and from songs already seen in the tracker
database, matched by title, alias, and case.

"""

from __future__ import annotations

import html
import json
import re
import shutil
import sqlite3
import subprocess
import urllib.request
from html.parser import HTMLParser
from importlib import resources
from pathlib import Path
from typing import Any

import requests

from harrix_swiss_knife.beat_saber_saves.catalog import load_official_songs
from harrix_swiss_knife.beat_saber_saves.pack_order import BEAT_SABER_PACK_ORDER, UNASSIGNED_SONGS_PACK

_OFFICIAL_URL = "https://beatsaber.com/documentation/level-mappers/index.html"
_WIKI_URL = "https://en.wikipedia.org/wiki/List_of_songs_in_Beat_Saber"
_USER_AGENT = "HarrixSwissKnife/1.0 (Beat Saber catalog sync)"
_REF_MARK_RE = re.compile(r"\[[a-z0-9]+\]", re.IGNORECASE)
_RELEASE_SUFFIX_RE = re.compile(r"(?:\s*Release:\s*.+$|Release\d*.*$)", re.IGNORECASE)
_BY_ARTIST_RE = re.compile(r"\s+by\s+.+$", re.IGNORECASE)
_BY_RELEASE_RE = re.compile(r"By.+Release.+$", re.IGNORECASE)
_FT_SUFFIX_RE = re.compile(r"\s*\((?:ft\.?|feat\.?|with)[^)]*\)\s*", re.IGNORECASE)
_NON_ALNUM_RE = re.compile(r"[^a-z0-9]+")
_LIVE_SUFFIX_RE = re.compile(r"(?:Live\d*|\s+live\d*)$")
_LIVE_WORD_RE = re.compile(r"\s+[Ll]ive$")
_TAG_RE = re.compile(r"<[^>]+>")
_MIN_CELLS_WITH_ALBUM = 2
_MIN_PREFIX_MATCH_LEN = 6
_THE_PREFIX_LEN = 3
_WEAK_PACKS = frozenset({"", "Official (from saves)", "Unassigned", UNASSIGNED_SONGS_PACK})

# Album label → in-app pack name (Albums grid / pack_order).
_PACK_ALIASES: dict[str, str] = {
    "original soundtrack vol. 1": "Original Soundtrack 1",
    "original soundtrack vol. 2": "Original Soundtrack 2",
    "original soundtrack vol. 3": "Original Soundtrack 3",
    "original soundtrack vol. 4": "Original Soundtrack 4",
    "original soundtrack vol. 5": "Original Soundtrack 5",
    "original soundtrack vol. 6": "Original Soundtrack 6",
    "original soundtrack vol. 7": "Original Soundtrack 7",
    "original soundtrack vol. 8": "Original Soundtrack 8",
    "original soundtrack vol. 9": "Original Soundtrack 9",
    "original soundtrack 1": "Original Soundtrack 1",
    "original soundtrack 2": "Original Soundtrack 2",
    "original soundtrack 3": "Original Soundtrack 3",
    "original soundtrack 4": "Original Soundtrack 4",
    "original soundtrack 5": "Original Soundtrack 5",
    "original soundtrack 6": "Original Soundtrack 6",
    "original soundtrack 7": "Original Soundtrack 7",
    "original soundtrack 8": "Original Soundtrack 8",
    "original soundtrack 9": "Original Soundtrack 9",
    "extras": "Extras",
    "camellia": "Camellia",
    "monstercat vol. 1": "Monstercat vol. 1",
    "imagine dragons": "Imagine Dragons",
    "panic! at the disco": "Panic! At The Disco",
    "monstercat x rocket league": "Rocket League x Monstercat",
    "rocket league x monstercat": "Rocket League x Monstercat",
    "green day": "Green Day",
    "timbaland": "Timbaland",
    "linkin park": "Linkin Park",
    "bts": "BTS",
    "interscope mixtape": "Interscope Mixtape",
    "skrillex": "Skrillex",
    "billie eilish": "Billie Eilish",
    "lady gaga": "Lady Gaga",
    "fall out boy": "Fall Out Boy",
    "electronic mixtape": "Electronic Mixtape",
    "lizzo": "Lizzo",
    "the weeknd": "The Weeknd",
    "rock mixtape": "Rock Mixtape",
    "rock mixtape 2": "Rock Mixtape 2",
    "rock mixtape 2: heavy hitters": "Rock Mixtape 2",
    "queen": "Queen",
    "linkin park x mike shinoda": "Linkin Park x Mike Shinoda",
    "the rolling stones": "The Rolling Stones",
    "daft punk": "Daft Punk",
    "hip hop mixtape": "Hip Hop Mixtape",
    "shock drops": "Shock Drops",
    "britney spears": "Britney Spears",
    "monstercat mixtape 2": "Monstercat Mixtape 2",
    "metallica": "Metallica",
    "coldplay": "Coldplay",
    "the prodigy": "The Prodigy",
    "hip hop mixtape 2": "Hip Hop Mixtape 2",
}


class _WikiSongTableParser(HTMLParser):
    """Extract (album, song) rows from the Wikipedia wikitable."""

    def __init__(self) -> None:
        super().__init__()
        self.rows: list[tuple[str, str]] = []
        self._in_table = False
        self._in_row = False
        self._in_cell = False
        self._cell_parts: list[str] = []
        self._row_cells: list[str] = []
        self._current_album = ""
        self._table_depth = 0

    def handle_data(self, data: str) -> None:
        if self._in_cell:
            self._cell_parts.append(data)

    def handle_endtag(self, tag: str) -> None:
        if not self._in_table:
            return
        if tag == "table":
            self._table_depth -= 1
            if self._table_depth <= 0:
                self._in_table = False
            return
        if tag == "td" and self._in_cell:
            text = _cleanup_wiki_text("".join(self._cell_parts))
            self._row_cells.append(text)
            self._in_cell = False
        elif tag == "tr" and self._in_row:
            self._in_row = False
            self._finish_row()

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        attrs_dict = {key: (value or "") for key, value in attrs}
        if tag == "table" and "wikitable" in attrs_dict.get("class", ""):
            self._in_table = True
            self._table_depth = 1
            return
        if not self._in_table:
            return
        if tag == "table":
            self._table_depth += 1
        elif tag == "tr" and self._table_depth == 1:
            self._in_row = True
            self._row_cells = []
        elif tag == "td" and self._in_row and self._table_depth == 1:
            self._in_cell = True
            self._cell_parts = []
        elif tag == "br" and self._in_cell:
            self._cell_parts.append(" ")

    def _finish_row(self) -> None:
        # Full rows start with a known album label. Rowspan continuations omit that
        # cell, so the first value is the song title.
        nonempty = [cell.strip() for cell in self._row_cells if cell.strip()]
        if not nonempty:
            return
        first = nonempty[0]
        if first.casefold() in {"album", "song"}:
            return
        if map_album_to_pack(first) is not None:
            self._current_album = first
            if len(nonempty) < _MIN_CELLS_WITH_ALBUM:
                return
            song_cell = nonempty[1]
        else:
            song_cell = first
        if not song_cell or not self._current_album:
            return
        self.rows.append((self._current_album, song_cell))


def build_song_index(songs: list[dict[str, str]]) -> dict[str, list[dict[str, str]]]:
    """Return normalized title keys mapped to catalog songs."""
    index: dict[str, list[dict[str, str]]] = {}
    for song in songs:
        for key in _song_keys(song.get("title", ""), song.get("level_id", "")):
            bucket = index.setdefault(key, [])
            if song not in bucket:
                bucket.append(song)
    for alias, target in _TITLE_ALIASES.items():
        alias_key = normalize_song_key(alias)
        target_key = normalize_song_key(target)
        left = index.get(alias_key, [])
        right = index.get(target_key, [])
        if left and not right:
            index[target_key] = list(left)
        elif right and not left:
            index[alias_key] = list(right)
        # Keep distinct official songs on their own keys. Alias lookup expands later.
    return index


def bundled_catalog_path() -> Path:
    """Return the writable path of the packaged `official_songs.json`."""
    package = resources.files("harrix_swiss_knife.beat_saber_saves")
    data_file = package.joinpath("data/official_songs.json")
    return Path(str(data_file))


def bundled_logo_path() -> Path:
    """Return the packaged Beat Saber logo used for Unassigned songs."""
    package = resources.files("harrix_swiss_knife.beat_saber_saves")
    data_file = package.joinpath("data/beat_saber_logo.jpg")
    return Path(str(data_file))


def clean_display_title(title: str) -> str:
    """Strip release-date junk from saved titles."""
    cleaned = _TAG_RE.sub("", title)
    cleaned = html.unescape(cleaned).replace("\xa0", " ")
    cleaned = cleaned.replace("•", " ").strip()
    cleaned = _BY_RELEASE_RE.sub("", cleaned)
    cleaned = _RELEASE_SUFFIX_RE.sub("", cleaned).strip()
    cleaned = _LIVE_WORD_RE.sub("", cleaned).strip()
    return cleaned or title.strip()


def fetch_official_song_rows(url: str = _OFFICIAL_URL) -> list[tuple[str, str]]:
    """Download and parse Beat Games pack/song rows."""
    return parse_official_song_rows(_download(url))


def fetch_wikipedia_song_rows(url: str = _WIKI_URL) -> list[tuple[str, str]]:
    """Download and parse Wikipedia album/song rows."""
    parser = _WikiSongTableParser()
    parser.feed(_download(url))
    return parser.rows


def map_album_to_pack(album: str) -> str | None:
    """Map an album label to the tracker pack name."""
    key = _RELEASE_SUFFIX_RE.sub("", album).casefold().strip()
    mapped = _PACK_ALIASES.get(key)
    if mapped is not None:
        return mapped
    for pack in BEAT_SABER_PACK_ORDER:
        if pack.casefold() == key:
            return pack
    return None


def map_wiki_album_to_pack(album: str) -> str | None:
    """Map a Wikipedia album label to the tracker pack name."""
    return map_album_to_pack(album)


def match_catalog_song(
    songs: list[dict[str, str]],
    *,
    level_id: str,
    title: str = "",
    pack: str = "",
) -> dict[str, str] | None:
    """Return the catalog song for a save or database row, if the match is unique."""
    if not songs:
        return None
    folded = level_id.casefold()
    id_hit = next((song for song in songs if song["level_id"] == level_id), None)
    if id_hit is None:
        case_hits = [song for song in songs if song["level_id"].casefold() == folded]
        if len(case_hits) == 1:
            id_hit = case_hits[0]
    title_hit = _match_song_by_title(songs, level_id=level_id, title=title, pack=pack)
    if id_hit is not None:
        pack_hint = pack if pack not in _WEAK_PACKS else ""
        if (
            title_hit is not None
            and title_hit["level_id"] != id_hit["level_id"]
            and pack_hint
            and id_hit["pack"] != pack_hint
            and title_hit["pack"] == pack_hint
        ):
            return title_hit
        if (
            title_hit is None
            or title_hit["level_id"] == id_hit["level_id"]
            or _title_fits_song(id_hit, title, level_id)
        ):
            return id_hit
        return title_hit
    return title_hit


def normalize_song_key(title: str) -> str:
    """Normalize a song title for matching against the official list."""
    text = clean_display_title(title)
    text = _BY_RELEASE_RE.sub("", text)
    text = _RELEASE_SUFFIX_RE.sub("", text)
    text = _REF_MARK_RE.sub("", text)
    text = text.casefold().replace("&", "and").replace("$", "").replace("æ", "ae").replace("œ", "oe")
    text = text.replace("'", "").replace("'", "").replace("'", "")
    text = text.replace("!", "").replace("?", "").replace("/", "").replace("+", "")
    text = text.replace(".", "").replace(",", "").replace("-", "").replace(":", "")
    text = text.replace("(", "").replace(")", "").replace("[", "").replace("]", "")
    return _NON_ALNUM_RE.sub("", text)


def parse_official_song_rows(page_html: str) -> list[tuple[str, str]]:
    """Return `(pack, song)` rows from the Beat Games level-mappers HTML."""
    rows: list[tuple[str, str]] = []
    chunks = re.split(r'<div class="music-pack">', page_html)[1:]
    for chunk in chunks:
        pack_match = re.search(r"<strong>(.*?)</strong>", chunk, re.IGNORECASE | re.DOTALL)
        if pack_match is None:
            continue
        pack = map_album_to_pack(_plain_html(pack_match.group(1)))
        if pack is None:
            continue
        for raw_song in re.findall(
            r'<div class="song">\s*<button class="toggle-btn">(.*?)</button>',
            chunk,
            re.IGNORECASE | re.DOTALL,
        ):
            title = clean_display_title(_plain_html(raw_song))
            if title:
                rows.append((pack, title))
    return rows


def sync_and_write_official_songs(
    *,
    path: Path | None = None,
    db_path: Path | str | None = None,
) -> dict[str, Any]:
    """Fetch the official song list, rebuild the catalog, and write JSON."""
    extra_songs, cleared_ids = _database_song_hints(db_path)
    songs, report = sync_official_songs(extra_songs=extra_songs, cleared_ids=cleared_ids)
    write_official_songs(songs, path=path)
    report["path"] = str(path or bundled_catalog_path())
    return report


def sync_official_songs(
    *,
    existing: list[dict[str, str]] | None = None,
    official_rows: list[tuple[str, str]] | None = None,
    wiki_rows: list[tuple[str, str]] | None = None,
    extra_songs: list[dict[str, str]] | None = None,
    cleared_ids: set[str] | None = None,
) -> tuple[list[dict[str, str]], dict[str, Any]]:
    """Rebuild the catalog from official pack rows and known level ids.

    Returns `(songs, report)` where `report` has counts and generated ids.

    """
    previous = [dict(item) for item in (existing if existing is not None else load_official_songs())]
    rows, source = _load_song_rows(official_rows=official_rows, wiki_rows=wiki_rows)
    official = _official_song_rows(rows)
    songs, generated = _rebuild_catalog(
        official,
        previous=previous,
        extra_songs=extra_songs or [],
        cleared_ids=cleared_ids or set(),
    )
    songs.sort(key=lambda item: (item.get("pack", "").casefold(), item.get("title", "").casefold()))
    report = {
        "source": source,
        "wiki_rows": len(rows),
        "wiki_indexed": len(official),
        "catalog_songs": len(songs),
        "matched": len(songs) - len(generated),
        "changed_packs": 0,
        "unmatched": generated,
        "packs": sorted({str(item.get("pack") or "") for item in songs if item.get("pack")}),
    }
    return songs, report


def write_official_songs(songs: list[dict[str, str]], path: Path | None = None) -> Path:
    """Write catalog JSON with stable formatting."""
    target = path or bundled_catalog_path()
    payload = [{"level_id": s["level_id"], "title": s["title"], "pack": s["pack"]} for s in songs]
    target.write_text(json.dumps(payload, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return target


def _candidate_score(
    song: dict[str, str], *, catalog_ids: set[str], cleared_ids: set[str]
) -> tuple[int, int, int, int, int]:
    """Prefer played catalog ids, then played save ids, then clean catalog ids."""
    level_id = song["level_id"]
    junk = 0 if ("Release" in level_id or "By" in level_id) else 1
    has_clears = 1 if level_id in cleared_ids else 0
    from_catalog = 1 if level_id in catalog_ids else 0
    catalog_clears = 1 if from_catalog and has_clears else 0
    return (junk, catalog_clears, has_clears, from_catalog, -len(level_id))


def _cleanup_wiki_text(text: str) -> str:
    """Collapse whitespace and strip citation markers from a wiki cell."""
    cleaned = _REF_MARK_RE.sub("", text)
    return re.sub(r"\s+", " ", cleaned).strip()


def _database_song_hints(db_path: Path | str | None) -> tuple[list[dict[str, str]], set[str]]:
    """Load official database songs and the level ids that already have clears."""
    if db_path is None:
        return [], set()
    path = Path(db_path)
    if not path.is_file():
        return [], set()
    with sqlite3.connect(path) as conn:
        rows = conn.execute("SELECT level_id, title, pack FROM songs WHERE is_official = 1").fetchall()
        cleared = {
            str(level_id) for (level_id,) in conn.execute("SELECT DISTINCT level_id FROM clears_current").fetchall()
        }
    songs = [
        {"level_id": str(level_id), "title": str(title), "pack": str(pack)}
        for level_id, title, pack in rows
        if str(level_id).strip()
    ]
    return songs, cleared


def _download(url: str) -> str:
    """Download a catalog page."""
    if not url.startswith(("https://", "http://")):
        message = f"Unsupported catalog URL scheme: {url}"
        raise ValueError(message)
    last_error: Exception | None = None
    for loader in (_download_requests, _download_urllib, _download_curl):
        try:
            text = loader(url)
        except Exception as exc:
            last_error = exc
            continue
        if text.strip():
            return text
    message = f"Could not download catalog page {url}: {last_error}"
    raise OSError(message)


def _download_curl(url: str) -> str:
    """Download a catalog page with the system curl binary."""
    curl = shutil.which("curl") or shutil.which("curl.exe")
    if curl is None:
        message = "curl is not available"
        raise OSError(message)
    completed = subprocess.run(
        [curl, "-fsSL", "--max-time", "45", "-A", _USER_AGENT, url],
        check=False,
        capture_output=True,
    )
    if completed.returncode != 0:
        detail = completed.stderr.decode("utf-8", errors="replace").strip() or f"curl exit {completed.returncode}"
        raise OSError(detail)
    return completed.stdout.decode("utf-8", errors="replace")


def _download_requests(url: str) -> str:
    """Download a catalog page with requests when it is installed."""
    response = requests.get(url, headers={"User-Agent": _USER_AGENT}, timeout=45)
    response.raise_for_status()
    return response.text


def _download_urllib(url: str) -> str:
    """Download a catalog page with urllib."""
    request = urllib.request.Request(url, headers={"User-Agent": _USER_AGENT})  # noqa: S310
    with urllib.request.urlopen(request, timeout=20) as response:  # noqa: S310
        return response.read().decode("utf-8", errors="replace")


def _guess_level_id(title: str, pack: str, used_folded: set[str]) -> str:
    """Build a stable level ID from a song title when no save ID is known."""
    words = re.findall(r"[A-Za-z0-9]+", title)
    base = "".join(word[:1].upper() + word[1:] for word in words) or "Song"
    if base.casefold() not in used_folded:
        return base
    pack_words = re.findall(r"[A-Za-z0-9]+", pack)
    prefixed = "".join(word[:1].upper() + word[1:] for word in pack_words) + base
    if prefixed.casefold() not in used_folded:
        return prefixed
    suffix = 2
    while f"{prefixed}{suffix}".casefold() in used_folded:
        suffix += 1
    return f"{prefixed}{suffix}"


def _load_song_rows(
    *,
    official_rows: list[tuple[str, str]] | None,
    wiki_rows: list[tuple[str, str]] | None,
) -> tuple[list[tuple[str, str]], str]:
    """Return song rows and the source name."""
    if official_rows is not None:
        return official_rows, "official"
    if wiki_rows is not None:
        return wiki_rows, "wikipedia"
    try:
        rows = fetch_official_song_rows()
    except (OSError, ValueError, TimeoutError):
        rows = []
    if rows:
        return rows, "official"
    return fetch_wikipedia_song_rows(), "wikipedia"


def _lookup_song_hits(
    index: dict[str, list[dict[str, str]]],
    *candidates: str,
    expand_aliases: bool = True,
) -> list[dict[str, str]]:
    """Return catalog songs matched by any candidate title or ID."""
    found: list[dict[str, str]] = []
    for raw in candidates:
        if not raw:
            continue
        for key in _song_keys(raw, raw):
            for song in index.get(key, []):
                if song not in found:
                    found.append(song)
            if not expand_aliases:
                continue
            alias_raw = _TITLE_ALIASES.get(key)
            alias_keys = [normalize_song_key(alias_raw)] if alias_raw else []
            alias_keys.extend(
                normalize_song_key(alias)
                for alias, target in _TITLE_ALIASES.items()
                if normalize_song_key(target) == key
            )
            for alias_key in alias_keys:
                for song in index.get(alias_key, []):
                    if song not in found:
                        found.append(song)
        if found:
            return found
        prefix_hits = _unique_prefix_hits(index, raw)
        if prefix_hits:
            return prefix_hits
    return found


def _match_ambiguous_save_id(
    official_songs: list[dict[str, str]],
    previous: list[dict[str, str]],
    candidate: dict[str, str],
) -> dict[str, str] | None:
    """Attach a save ID to one official song through an older catalog ID prefix."""
    folded = candidate["level_id"].casefold()
    previous_hits = [
        song
        for song in previous
        if folded.startswith(song["level_id"].casefold()) or song["level_id"].casefold().startswith(folded)
    ]
    if len(previous_hits) != 1:
        return None
    previous_hit = previous_hits[0]
    return match_catalog_song(
        official_songs,
        level_id=previous_hit["level_id"],
        title=previous_hit.get("title", ""),
        pack=previous_hit.get("pack", ""),
    )


def _match_song_by_title(
    songs: list[dict[str, str]],
    *,
    level_id: str,
    title: str,
    pack: str,
) -> dict[str, str] | None:
    """Match a catalog song by title, alias, pack, and ID prefix."""
    index = build_song_index(songs)
    pack_hint = pack if pack not in _WEAK_PACKS else ""
    folded = level_id.casefold()
    fallback: list[dict[str, str]] = []
    for expand_aliases in (False, True):
        hits = _lookup_song_hits(index, level_id, title, expand_aliases=expand_aliases)
        if hits:
            fallback = hits
        picked = _pick_song_hit(hits, pack_hint=pack_hint, folded=folded, require_pack=bool(pack_hint))
        if picked is not None:
            return picked
    return _pick_song_hit(fallback, pack_hint="", folded=folded, require_pack=False)


def _official_song_rows(rows: list[tuple[str, str]]) -> list[tuple[str, str]]:
    """Normalize album labels and drop duplicate pack/title rows."""
    official: list[tuple[str, str]] = []
    seen: set[tuple[str, str]] = set()
    for album, song in rows:
        pack = map_album_to_pack(album)
        if pack is None:
            continue
        title = clean_display_title(song)
        if pack == "Shock Drops":
            title = _BY_ARTIST_RE.sub("", title).strip() or title
        key = (pack, normalize_song_key(title) or title.casefold())
        if not pack or not title or key in seen:
            continue
        seen.add(key)
        official.append((pack, title))
    return official


def _pick_song_hit(
    hits: list[dict[str, str]],
    *,
    pack_hint: str,
    folded: str,
    require_pack: bool,
) -> dict[str, str] | None:
    """Return a unique song from lookup hits."""
    if not hits:
        return None
    chosen = hits
    if pack_hint:
        packed = [song for song in hits if song["pack"] == pack_hint]
        if len(packed) == 1:
            return packed[0]
        if packed:
            chosen = packed
        elif require_pack:
            return None
    if len(chosen) == 1:
        return chosen[0]
    if len(chosen) > 1 and folded:
        prefixed = [
            song
            for song in chosen
            if folded.startswith(song["level_id"].casefold()) or song["level_id"].casefold().startswith(folded)
        ]
        if len(prefixed) == 1:
            return prefixed[0]
    return None


def _plain_html(fragment: str) -> str:
    """Strip tags and unescape a small HTML fragment."""
    return html.unescape(_TAG_RE.sub("", fragment)).replace("\xa0", " ").strip()


def _rebuild_catalog(
    official: list[tuple[str, str]],
    *,
    previous: list[dict[str, str]],
    extra_songs: list[dict[str, str]],
    cleared_ids: set[str],
) -> tuple[list[dict[str, str]], list[str]]:
    """Attach known level ids to official songs and generate the rest."""
    catalog_ids = {song["level_id"] for song in previous}
    pool = [*previous, *extra_songs]
    assigned: list[dict[str, str]] = []
    used: set[str] = set()
    # Keep leftover save ids reserved so a new song cannot steal another song's id.
    used_folded = {song["level_id"].casefold() for song in pool if song.get("level_id")}
    generated: list[str] = []
    # Match against official titles, not old catalog ids, so a save id can
    # replace a guessed catalog id for the same song.
    title_index_songs = [
        {"level_id": f"official:{index}", "title": title, "pack": pack} for index, (pack, title) in enumerate(official)
    ]
    matches_by_song: dict[tuple[str, str], list[dict[str, str]]] = {(pack, title): [] for pack, title in official}
    owners: dict[str, tuple[str, str]] = {}
    for candidate in pool:
        hit = match_catalog_song(
            title_index_songs,
            level_id=candidate["level_id"],
            title=candidate.get("title", ""),
            pack=candidate.get("pack", ""),
        )
        if hit is None:
            hit = _match_ambiguous_save_id(title_index_songs, previous, candidate)
        if hit is None:
            continue
        song_key = (hit["pack"], hit["title"])
        matches_by_song[song_key].append(candidate)
        owners.setdefault(candidate["level_id"], song_key)
    chosen: dict[tuple[str, str], str] = {}
    for pack, title in official:
        song_key = (pack, title)
        matches = [
            item
            for item in matches_by_song[song_key]
            if item["level_id"] not in used and owners.get(item["level_id"], song_key) == song_key
        ]
        if not matches:
            continue
        best = max(matches, key=lambda item: _candidate_score(item, catalog_ids=catalog_ids, cleared_ids=cleared_ids))
        chosen[song_key] = best["level_id"]
        used.add(best["level_id"])
        used_folded.add(best["level_id"].casefold())
    for pack, title in official:
        level_id = chosen.get((pack, title))
        if level_id is None:
            level_id = _guess_level_id(title, pack, used_folded)
            generated.append(level_id)
            used.add(level_id)
            used_folded.add(level_id.casefold())
        assigned.append({"level_id": level_id, "title": title, "pack": pack})
    return assigned, generated


def _song_keys(title: str, level_id: str) -> list[str]:
    """Return normalized keys for a title and a level ID."""
    keys: list[str] = []
    for raw in (title, level_id):
        if not raw:
            continue
        cleaned = clean_display_title(raw)
        spaced = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", " ", raw)
        variants = [
            cleaned,
            _FT_SUFFIX_RE.sub("", cleaned),
            _BY_ARTIST_RE.sub("", cleaned),
            spaced,
            _LIVE_SUFFIX_RE.sub("", cleaned),
            _RELEASE_SUFFIX_RE.sub("", raw),
        ]
        for variant in variants:
            key = normalize_song_key(variant)
            if key and key not in keys:
                keys.append(key)
            if key.startswith("the") and len(key) > _THE_PREFIX_LEN:
                short = key[_THE_PREFIX_LEN:]
                if short not in keys:
                    keys.append(short)
    return keys


def _title_fits_song(song: dict[str, str], title: str, level_id: str) -> bool:
    """Return whether a save title or ID can belong to the catalog song."""
    if not title and not level_id:
        return True
    song_keys = set(_song_keys(song.get("title", ""), song.get("level_id", "")))
    for alias, target in _TITLE_ALIASES.items():
        alias_key = normalize_song_key(alias)
        target_key = normalize_song_key(target)
        if alias_key in song_keys or target_key in song_keys:
            song_keys.add(alias_key)
            song_keys.add(target_key)
    candidate_keys = set(_song_keys(title, level_id))
    return bool(song_keys & candidate_keys)


def _unique_prefix_hits(index: dict[str, list[dict[str, str]]], raw: str) -> list[dict[str, str]]:
    """Return prefix matches only when every hit is the same song."""
    key = normalize_song_key(clean_display_title(raw))
    if len(key) < _MIN_PREFIX_MATCH_LEN:
        return []
    hits: list[dict[str, str]] = []
    for wiki_key, songs in index.items():
        if wiki_key.startswith(key) or key.startswith(wiki_key):
            for song in songs:
                if song not in hits:
                    hits.append(song)
    if len(hits) == 1:
        return hits
    return []


# Title aliases. Keys and values are matched in both directions.
_TITLE_ALIASES: dict[str, str] = {
    "100billsremix": "100billscamellias215stepremix",
    "popstarskdarelease21december2018": "popstars",
    "dollarseventyeight": "178",
    "curtainsallnightlong": "curtains",
    "finalboss": "finalbosschan",
    "irresistable": "irresistible",
    "ludicrousplus": "ludicrous",
    "exitthisearthsatmosphere": "exitthisearthsatomosphere",
    "exittheearthsatmosphere": "exitthisearthsatomosphere",
    "exittheearthsatmosphererelease29january2020": "exitthisearthsatomosphere",
    "dafankdaftendirekt": "dafunkdaftendirekt",
    "dafankdaftendirektlive": "dafunkdaftendirekt",
    "dafunkdaftendirektlive": "dafunkdaftendirekt",
    "themaster2": "themasteriibladesofchaos",
    "themasteriibladesofchaos": "themasteriibladesofchaos",
    "ginnjuice": "ginandjuice",
    "dnalamar": "dna",
    "primetimeofyourlifebrainwasherrollinalivelive2007": "primetimelive",
    "primetime": "primetimelive",
    "theprimetimeofyourlifelive2007": "primetimelive",
    "aroundtheworldhbfslive": "aroundtheworldharderbetterfasterstrongerlive2007",
    "aroundtheworldharderbetterfasterstronger": "aroundtheworldharderbetterfasterstrongerlive2007",
    "harderbetterfasterstronger": "harderbetterfasterstronger",
    "iwasmadelovingyou": "iwasmadeforlovinyou",
    "spookyscaryskeletons": "spookyscaryskeletonsundeadtombstoneremix",
    "countryrounds": "countryroundssqeeporemix",
    "escape": "escapefetsummerhaze",
    "legend": "legendftbackchat",
    "turnmeon": "turnmeonfttinyc",
    "onehope": "onehopeftdavidbinney",
    "badly": "badlyftvivizena",
    "dragonsmashgoblin": "dragonsmashgoblinftnekrogoblikon",
    "6foot7foot": "6foot7footfeatcorygunz",
    "industrybaby": "industrybaby",
    "alleyezonme": "alleyezonmefeatbigsyke",
    "boywithluv": "boywithluvfeathalsey",
    "burningup": "fire",
    "burningupfire": "fire",
    "micdrop": "micdropsteveaokiremix",
    "dieforyou": "dieforyouremixfeatarianagrande",
    "starboy": "starboyfeatdaftpunk",
    "ifeelitcoming": "ifeelitcomingfeatdaftpunk",
    "getlucky": "getluckyfeatpharrellwilliamsandnilerodgers",
    "loseyourselftodance": "loseyourselftodancefeatpharrellwilliams",
    "bangarang": "bangarangfeatsirah",
    "rocknroll": "rocknrollwilltakeyoutothemountain",
    "firstoftheyear": "firstoftheyearequinox",
    "bitemyheadoff": "bitemyheadofffeatpaulmccartney",
    "livebythesword": "livebytheswordfeateltonjohn",
    "famous": "famousftjakedavis",
    "rainonme": "rainonmewitharianagrande",
    "justdance": "justdancefeatcolbyodonis",
    "telephone": "telephonefeatbeyonce",
    "2beloved": "2belovedamiready",
    "ghostsnstuff": "ghostsnstufffeatrobswire",
    "ghostnstuff": "ghostsnstufffeatrobswire",
    "staythenight": "staythenightfeathayleywiliams",
    "waitingallnight": "waitingallnightfeatellaeyre",
    "wewontbealone": "wewontbealonefeatlaurabrehm",
    "lightemup": "mysongsknow",
    "mysongsknowwhatyoudidinthedarklightemup": "mysongsknow",
    "thisaintascene": "thisaintasceneitsanarmsrace",
    "sayamen": "sayamensaturdaynight",
    "thewoo": "thewoofeat50centroddyricch",
    "godzilla": "godzillafeatjuicewrld",
    "kissmemore": "kissmemorefeatsza",
    "surroundsound": "surroundsoundfeat21savagebabytate",
    "ilikeit": "ilikeitwithbadbunnyjbalvin",
    "rollin": "rollinairraidvehicle",
    "thesweetescape": "thesweetescapeftakon",
    "luxaeterna": "luxaterna",
    "tempo": "tempofeatmissyelliott",
    "vivalasvengence": "vivalasvengeance",
    "meagainstthemusic": "meagainstthemusicfeatmadonna",
    "scarymonstersandnicesprites": "scarymonstersnicesprites",
}
