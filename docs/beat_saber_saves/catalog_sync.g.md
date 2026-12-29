---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `catalog_sync.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `build_song_index`](#-function-build_song_index)
- [🔧 Function `bundled_catalog_path`](#-function-bundled_catalog_path)
- [🔧 Function `bundled_logo_path`](#-function-bundled_logo_path)
- [🔧 Function `clean_display_title`](#-function-clean_display_title)
- [🔧 Function `fetch_official_song_rows`](#-function-fetch_official_song_rows)
- [🔧 Function `fetch_wikipedia_song_rows`](#-function-fetch_wikipedia_song_rows)
- [🔧 Function `map_album_to_pack`](#-function-map_album_to_pack)
- [🔧 Function `map_wiki_album_to_pack`](#-function-map_wiki_album_to_pack)
- [🔧 Function `match_catalog_song`](#-function-match_catalog_song)
- [🔧 Function `normalize_song_key`](#-function-normalize_song_key)
- [🔧 Function `parse_official_song_rows`](#-function-parse_official_song_rows)
- [🔧 Function `sync_and_write_official_songs`](#-function-sync_and_write_official_songs)
- [🔧 Function `sync_official_songs`](#-function-sync_official_songs)
- [🔧 Function `write_official_songs`](#-function-write_official_songs)

</details>

## 🔧 Function `build_song_index`

```python
def build_song_index(songs: list[dict[str, str]]) -> dict[str, list[dict[str, str]]]
```

Return normalized title keys mapped to catalog songs.

<details>
<summary>Code:</summary>

```python
def build_song_index(songs: list[dict[str, str]]) -> dict[str, list[dict[str, str]]]:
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
```

</details>

## 🔧 Function `bundled_catalog_path`

```python
def bundled_catalog_path() -> Path
```

Return the writable path of the packaged `official_songs.json`.

<details>
<summary>Code:</summary>

```python
def bundled_catalog_path() -> Path:
    package = resources.files("harrix_swiss_knife.beat_saber_saves")
    data_file = package.joinpath("data/official_songs.json")
    return Path(str(data_file))
```

</details>

## 🔧 Function `bundled_logo_path`

```python
def bundled_logo_path() -> Path
```

Return the packaged Beat Saber logo used for Unassigned songs.

<details>
<summary>Code:</summary>

```python
def bundled_logo_path() -> Path:
    package = resources.files("harrix_swiss_knife.beat_saber_saves")
    data_file = package.joinpath("data/beat_saber_logo.jpg")
    return Path(str(data_file))
```

</details>

## 🔧 Function `clean_display_title`

```python
def clean_display_title(title: str) -> str
```

Strip release-date junk from saved titles.

<details>
<summary>Code:</summary>

```python
def clean_display_title(title: str) -> str:
    cleaned = _TAG_RE.sub("", title)
    cleaned = html.unescape(cleaned).replace("\xa0", " ")
    cleaned = cleaned.replace("•", " ").strip()
    cleaned = _BY_RELEASE_RE.sub("", cleaned)
    cleaned = _RELEASE_SUFFIX_RE.sub("", cleaned).strip()
    cleaned = _LIVE_WORD_RE.sub("", cleaned).strip()
    return cleaned or title.strip()
```

</details>

## 🔧 Function `fetch_official_song_rows`

```python
def fetch_official_song_rows(url: str = _OFFICIAL_URL) -> list[tuple[str, str]]
```

Download and parse Beat Games pack/song rows.

<details>
<summary>Code:</summary>

```python
def fetch_official_song_rows(url: str = _OFFICIAL_URL) -> list[tuple[str, str]]:
    return parse_official_song_rows(_download(url))
```

</details>

## 🔧 Function `fetch_wikipedia_song_rows`

```python
def fetch_wikipedia_song_rows(url: str = _WIKI_URL) -> list[tuple[str, str]]
```

Download and parse Wikipedia album/song rows.

<details>
<summary>Code:</summary>

```python
def fetch_wikipedia_song_rows(url: str = _WIKI_URL) -> list[tuple[str, str]]:
    parser = _WikiSongTableParser()
    parser.feed(_download(url))
    return parser.rows
```

</details>

## 🔧 Function `map_album_to_pack`

```python
def map_album_to_pack(album: str) -> str | None
```

Map an album label to the tracker pack name.

<details>
<summary>Code:</summary>

```python
def map_album_to_pack(album: str) -> str | None:
    key = _RELEASE_SUFFIX_RE.sub("", album).casefold().strip()
    mapped = _PACK_ALIASES.get(key)
    if mapped is not None:
        return mapped
    for pack in BEAT_SABER_PACK_ORDER:
        if pack.casefold() == key:
            return pack
    return None
```

</details>

## 🔧 Function `map_wiki_album_to_pack`

```python
def map_wiki_album_to_pack(album: str) -> str | None
```

Map a Wikipedia album label to the tracker pack name.

<details>
<summary>Code:</summary>

```python
def map_wiki_album_to_pack(album: str) -> str | None:
    return map_album_to_pack(album)
```

</details>

## 🔧 Function `match_catalog_song`

```python
def match_catalog_song(songs: list[dict[str, str]], *, level_id: str, title: str = '', pack: str = '') -> dict[str, str] | None
```

Return the catalog song for a save or database row, if the match is unique.

<details>
<summary>Code:</summary>

```python
def match_catalog_song(
    songs: list[dict[str, str]],
    *,
    level_id: str,
    title: str = "",
    pack: str = "",
) -> dict[str, str] | None:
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
```

</details>

## 🔧 Function `normalize_song_key`

```python
def normalize_song_key(title: str) -> str
```

Normalize a song title for matching against the official list.

<details>
<summary>Code:</summary>

```python
def normalize_song_key(title: str) -> str:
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
```

</details>

## 🔧 Function `parse_official_song_rows`

```python
def parse_official_song_rows(page_html: str) -> list[tuple[str, str]]
```

Return `(pack, song)` rows from the Beat Games level-mappers HTML.

<details>
<summary>Code:</summary>

```python
def parse_official_song_rows(page_html: str) -> list[tuple[str, str]]:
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
```

</details>

## 🔧 Function `sync_and_write_official_songs`

```python
def sync_and_write_official_songs(*, path: Path | None = None, db_path: Path | str | None = None) -> dict[str, Any]
```

Fetch the official song list, rebuild the catalog, and write JSON.

<details>
<summary>Code:</summary>

```python
def sync_and_write_official_songs(
    *,
    path: Path | None = None,
    db_path: Path | str | None = None,
) -> dict[str, Any]:
    extra_songs, cleared_ids = _database_song_hints(db_path)
    songs, report = sync_official_songs(extra_songs=extra_songs, cleared_ids=cleared_ids)
    write_official_songs(songs, path=path)
    report["path"] = str(path or bundled_catalog_path())
    return report
```

</details>

## 🔧 Function `sync_official_songs`

```python
def sync_official_songs(*, existing: list[dict[str, str]] | None = None, official_rows: list[tuple[str, str]] | None = None, wiki_rows: list[tuple[str, str]] | None = None, extra_songs: list[dict[str, str]] | None = None, cleared_ids: set[str] | None = None) -> tuple[list[dict[str, str]], dict[str, Any]]
```

Rebuild the catalog from official pack rows and known level ids.

Returns `(songs, report)` where `report` has counts and generated ids.

<details>
<summary>Code:</summary>

```python
def sync_official_songs(
    *,
    existing: list[dict[str, str]] | None = None,
    official_rows: list[tuple[str, str]] | None = None,
    wiki_rows: list[tuple[str, str]] | None = None,
    extra_songs: list[dict[str, str]] | None = None,
    cleared_ids: set[str] | None = None,
) -> tuple[list[dict[str, str]], dict[str, Any]]:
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
```

</details>

## 🔧 Function `write_official_songs`

```python
def write_official_songs(songs: list[dict[str, str]], path: Path | None = None) -> Path
```

Write catalog JSON with stable formatting.

<details>
<summary>Code:</summary>

```python
def write_official_songs(songs: list[dict[str, str]], path: Path | None = None) -> Path:
    target = path or bundled_catalog_path()
    payload = [{"level_id": s["level_id"], "title": s["title"], "pack": s["pack"]} for s in songs]
    target.write_text(json.dumps(payload, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return target
```

</details>
