"""Refresh official song packs from the Wikipedia Beat Saber song list.

The Wikipedia page tracks OST / Extras / DLC / Shock Drops with song titles.
We keep existing `level_id` values from the bundled catalog (and any extra
IDs seen in saves) and reassign `pack` + cleaned `title` by fuzzy title match.

"""

from __future__ import annotations

import json
import re
import urllib.request
from html.parser import HTMLParser
from importlib import resources
from pathlib import Path
from typing import Any

from harrix_swiss_knife.beat_saber_saves.catalog import load_official_songs

_WIKI_URL = "https://en.wikipedia.org/wiki/List_of_songs_in_Beat_Saber"
_USER_AGENT = "HarrixSwissKnife/1.0 (Beat Saber catalog sync)"
_REF_MARK_RE = re.compile(r"\[[a-z0-9]+\]", re.IGNORECASE)
_RELEASE_SUFFIX_RE = re.compile(r"(?:\s*Release:\s*.+$|Release\d*.*$)", re.IGNORECASE)
_BY_RELEASE_RE = re.compile(r"By.+Release.+$", re.IGNORECASE)
_FT_SUFFIX_RE = re.compile(r"\s*\((?:ft\.?|feat\.?|with)[^)]*\)\s*", re.IGNORECASE)
_NON_ALNUM_RE = re.compile(r"[^a-z0-9]+")
_LIVE_SUFFIX_RE = re.compile(r"Live\d*$", re.IGNORECASE)
_MIN_CELLS_WITH_ALBUM = 2
_MIN_PREFIX_MATCH_LEN = 6
_THE_PREFIX_LEN = 3

# Wikipedia album label → in-app pack name (Albums grid / pack_order).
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
    "extras": "Extras",
    "camellia": "Camellia",
    "monstercat vol. 1": "Monstercat vol. 1",
    "imagine dragons": "Imagine Dragons",
    "panic! at the disco": "Panic! At The Disco",
    "monstercat x rocket league": "Rocket League x Monstercat",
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
        if map_wiki_album_to_pack(first) is not None:
            self._current_album = first
            if len(nonempty) < _MIN_CELLS_WITH_ALBUM:
                return
            song_cell = nonempty[1]
        else:
            song_cell = first
        if not song_cell or not self._current_album:
            return
        self.rows.append((self._current_album, song_cell))


def build_wiki_pack_index(rows: list[tuple[str, str]]) -> dict[str, tuple[str, str]]:
    """Return `{normalized_title: (pack, display_title)}` from Wikipedia rows."""
    index: dict[str, tuple[str, str]] = {}
    for album, song in rows:
        pack = map_wiki_album_to_pack(album)
        if pack is None:
            continue
        display = clean_display_title(_REF_MARK_RE.sub("", song).strip())
        key = normalize_song_key(display)
        if not key:
            continue
        index.setdefault(key, (pack, display))
        # Also index without leading "the"
        if key.startswith("the") and len(key) > _THE_PREFIX_LEN:
            index.setdefault(key[_THE_PREFIX_LEN:], (pack, display))
    for alias, target in _TITLE_ALIASES.items():
        alias_key = normalize_song_key(alias)
        target_key = normalize_song_key(target)
        if target_key in index:
            index[alias_key] = index[target_key]
    return index


def bundled_catalog_path() -> Path:
    """Return the writable path of the packaged `official_songs.json`."""
    package = resources.files("harrix_swiss_knife.beat_saber_saves")
    data_file = package.joinpath("data/official_songs.json")
    return Path(str(data_file))


def clean_display_title(title: str) -> str:
    """Strip release-date junk from saved titles."""
    cleaned = _BY_RELEASE_RE.sub("", title)
    cleaned = _RELEASE_SUFFIX_RE.sub("", cleaned).strip()
    cleaned = cleaned.removesuffix("Live").removesuffix("live").strip()
    return cleaned or title.strip()


def fetch_wikipedia_song_rows(url: str = _WIKI_URL) -> list[tuple[str, str]]:
    """Download and parse Wikipedia album/song rows."""
    if not url.startswith(("https://", "http://")):
        message = f"Unsupported catalog URL scheme: {url}"
        raise ValueError(message)
    request = urllib.request.Request(url, headers={"User-Agent": _USER_AGENT})  # noqa: S310
    with urllib.request.urlopen(request, timeout=45) as response:  # noqa: S310
        html = response.read().decode("utf-8", errors="replace")
    parser = _WikiSongTableParser()
    parser.feed(html)
    return parser.rows


def map_wiki_album_to_pack(album: str) -> str | None:
    """Map a Wikipedia album label to the tracker pack name."""
    key = album.casefold().strip()
    return _PACK_ALIASES.get(key)


def normalize_song_key(title: str) -> str:
    """Normalize a song title for fuzzy matching against Wikipedia."""
    text = _BY_RELEASE_RE.sub("", title)
    text = _RELEASE_SUFFIX_RE.sub("", text)
    text = _REF_MARK_RE.sub("", text)
    text = text.casefold().replace("&", "and").replace("$", "").replace("æ", "ae").replace("œ", "oe")
    text = text.replace("'", "").replace("'", "").replace("'", "")
    text = text.replace("!", "").replace("?", "").replace("/", "").replace("+", "")
    text = text.replace(".", "").replace(",", "").replace("-", "").replace(":", "")
    text = text.replace("(", "").replace(")", "").replace("[", "").replace("]", "")
    return _NON_ALNUM_RE.sub("", text)


def sync_and_write_official_songs(*, path: Path | None = None) -> dict[str, Any]:
    """Fetch Wikipedia, rebuild packs, and write `official_songs.json`."""
    songs, report = sync_official_songs()
    write_official_songs(songs, path=path)
    report["path"] = str(path or bundled_catalog_path())
    return report


def sync_official_songs(
    *,
    existing: list[dict[str, str]] | None = None,
    wiki_rows: list[tuple[str, str]] | None = None,
) -> tuple[list[dict[str, str]], dict[str, Any]]:
    """Reassign packs for catalog songs using Wikipedia.

    Returns `(songs, report)` where `report` has counts and unmatched IDs.

    """
    songs = [dict(item) for item in (existing if existing is not None else load_official_songs())]
    rows = wiki_rows if wiki_rows is not None else fetch_wikipedia_song_rows()
    index = build_wiki_pack_index(rows)

    matched = 0
    unmatched: list[str] = []
    changed = 0
    for song in songs:
        level_id = str(song.get("level_id") or "")
        title = clean_display_title(song.get("title") or level_id)
        song["title"] = title
        hit = _lookup_wiki_hit(index, title, level_id)
        if hit is None:
            unmatched.append(level_id or title)
            continue
        pack, wiki_title = hit
        matched += 1
        if song.get("pack") != pack:
            changed += 1
            song["pack"] = pack
        # Upgrade CamelCase / Release-date dumps to the cleaner Wikipedia title.
        if title == level_id or "release" in title.casefold() or "By" in level_id:
            song["title"] = wiki_title

    songs = _dedupe_catalog_songs(songs, index)
    songs.sort(key=lambda item: (item.get("pack", "").casefold(), item.get("title", "").casefold()))
    report = {
        "wiki_rows": len(rows),
        "wiki_indexed": len(index),
        "catalog_songs": len(songs),
        "matched": matched,
        "changed_packs": changed,
        "unmatched": unmatched,
        "packs": sorted({str(item.get("pack") or "") for item in songs if item.get("pack")}),
    }
    return songs, report


def write_official_songs(songs: list[dict[str, str]], path: Path | None = None) -> Path:
    """Write catalog JSON with stable formatting."""
    target = path or bundled_catalog_path()
    payload = [{"level_id": s["level_id"], "title": s["title"], "pack": s["pack"]} for s in songs]
    target.write_text(json.dumps(payload, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return target


def _catalog_row_score(song: dict[str, str]) -> tuple[int, int, int]:
    """Prefer short level_ids without Release/By junk."""
    level_id = str(song.get("level_id") or "")
    title = str(song.get("title") or "")
    clean = 0 if ("Release" in level_id or "By" in level_id or "release:" in title.casefold()) else 1
    return (clean, -len(level_id), -len(title))


def _cleanup_wiki_text(text: str) -> str:
    """Collapse whitespace and strip citation markers from a wiki cell."""
    cleaned = _REF_MARK_RE.sub("", text)
    return re.sub(r"\s+", " ", cleaned).strip()


def _dedupe_catalog_songs(
    songs: list[dict[str, str]],
    index: dict[str, tuple[str, str]],
) -> list[dict[str, str]]:
    """Keep one catalog row per Wikipedia song, preferring clean level_ids."""
    best: dict[str, dict[str, str]] = {}
    leftovers: list[dict[str, str]] = []
    for song in songs:
        hit = _lookup_wiki_hit(index, song.get("title", ""), song.get("level_id", ""))
        if hit is None:
            leftovers.append(song)
            continue
        pack, wiki_title = hit
        key = f"{pack}::{normalize_song_key(wiki_title)}"
        previous = best.get(key)
        if previous is None or _catalog_row_score(song) > _catalog_row_score(previous):
            best[key] = song
    return [*best.values(), *leftovers]


def _lookup_wiki_hit(index: dict[str, tuple[str, str]], *candidates: str) -> tuple[str, str] | None:
    """Return the first wiki pack hit for any candidate title/ID."""
    for raw in candidates:
        if not raw:
            continue
        cleaned = clean_display_title(raw)
        spaced = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", " ", raw)
        keys = [
            normalize_song_key(cleaned),
            normalize_song_key(_FT_SUFFIX_RE.sub("", cleaned)),
            normalize_song_key(spaced),
            normalize_song_key(_LIVE_SUFFIX_RE.sub("", cleaned)),
            normalize_song_key(_RELEASE_SUFFIX_RE.sub("", raw)),
        ]
        for key in keys:
            if not key:
                continue
            alias_raw = _TITLE_ALIASES.get(key, key)
            alias = normalize_song_key(alias_raw)
            hit = index.get(key) or index.get(alias)
            if hit is not None:
                return hit
            # Prefix match for long wiki titles (feat. / remix suffixes).
            for wiki_key, value in index.items():
                if len(key) >= _MIN_PREFIX_MATCH_LEN and (wiki_key.startswith(key) or key.startswith(wiki_key)):
                    return value
    return None


# Extra normalized-title aliases → Wikipedia normalized title.
_TITLE_ALIASES: dict[str, str] = {
    "100billsremix": "100billscamellias215stepremix",
    "popstarskdarelease21december2018": "popstars",
    "dollarseventyeight": "178",
    "curtainsallnightlong": "curtainsallnightlong",
    "curtains": "curtainsallnightlong",
    "finalboss": "finalbosschan",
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
    "primetimeofyourlifebrainwasherrollinalivelive2007": "theprimetimeofyourlifelive2007",
    "primetimelive": "theprimetimeofyourlifelive2007",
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
    "all eyez on me": "alleyezonmefeatbigsyke",
    "alleyezonme": "alleyezonmefeatbigsyke",
    "boywithluv": "boywithluvfeathalsey",
    "burningup": "burningupfire",
    "fire": "burningupfire",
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
    "lightemup": "mysongsknowwhatyoudidinthedarklightemup",
    "mysongsknow": "mysongsknowwhatyoudidinthedarklightemup",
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
}
