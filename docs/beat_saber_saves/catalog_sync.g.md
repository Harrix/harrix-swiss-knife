---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `catalog_sync.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `build_wiki_pack_index`](#-function-build_wiki_pack_index)
- [🔧 Function `bundled_catalog_path`](#-function-bundled_catalog_path)
- [🔧 Function `clean_display_title`](#-function-clean_display_title)
- [🔧 Function `fetch_wikipedia_song_rows`](#-function-fetch_wikipedia_song_rows)
- [🔧 Function `map_wiki_album_to_pack`](#-function-map_wiki_album_to_pack)
- [🔧 Function `normalize_song_key`](#-function-normalize_song_key)
- [🔧 Function `sync_and_write_official_songs`](#-function-sync_and_write_official_songs)
- [🔧 Function `sync_official_songs`](#-function-sync_official_songs)
- [🔧 Function `write_official_songs`](#-function-write_official_songs)

</details>

## 🔧 Function `build_wiki_pack_index`

```python
def build_wiki_pack_index(rows: list[tuple[str, str]]) -> dict[str, tuple[str, str]]
```

Return `{normalized_title: (pack, display_title)}` from Wikipedia rows.

<details>
<summary>Code:</summary>

```python
def build_wiki_pack_index(rows: list[tuple[str, str]]) -> dict[str, tuple[str, str]]:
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

## 🔧 Function `clean_display_title`

```python
def clean_display_title(title: str) -> str
```

Strip release-date junk from saved titles.

<details>
<summary>Code:</summary>

```python
def clean_display_title(title: str) -> str:
    cleaned = _BY_RELEASE_RE.sub("", title)
    cleaned = _RELEASE_SUFFIX_RE.sub("", cleaned).strip()
    cleaned = cleaned.removesuffix("Live").removesuffix("live").strip()
    return cleaned or title.strip()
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
    if not url.startswith(("https://", "http://")):
        message = f"Unsupported catalog URL scheme: {url}"
        raise ValueError(message)
    request = urllib.request.Request(url, headers={"User-Agent": _USER_AGENT})  # noqa: S310
    with urllib.request.urlopen(request, timeout=45) as response:  # noqa: S310
        html = response.read().decode("utf-8", errors="replace")
    parser = _WikiSongTableParser()
    parser.feed(html)
    return parser.rows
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
    key = album.casefold().strip()
    return _PACK_ALIASES.get(key)
```

</details>

## 🔧 Function `normalize_song_key`

```python
def normalize_song_key(title: str) -> str
```

Normalize a song title for fuzzy matching against Wikipedia.

<details>
<summary>Code:</summary>

```python
def normalize_song_key(title: str) -> str:
    text = _BY_RELEASE_RE.sub("", title)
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

## 🔧 Function `sync_and_write_official_songs`

```python
def sync_and_write_official_songs(*, path: Path | None = None) -> dict[str, Any]
```

Fetch Wikipedia, rebuild packs, and write `official_songs.json`.

<details>
<summary>Code:</summary>

```python
def sync_and_write_official_songs(*, path: Path | None = None) -> dict[str, Any]:
    songs, report = sync_official_songs()
    write_official_songs(songs, path=path)
    report["path"] = str(path or bundled_catalog_path())
    return report
```

</details>

## 🔧 Function `sync_official_songs`

```python
def sync_official_songs(*, existing: list[dict[str, str]] | None = None, wiki_rows: list[tuple[str, str]] | None = None) -> tuple[list[dict[str, str]], dict[str, Any]]
```

Reassign packs for catalog songs using Wikipedia.

Returns `(songs, report)` where `report` has counts and unmatched IDs.

<details>
<summary>Code:</summary>

```python
def sync_official_songs(
    *,
    existing: list[dict[str, str]] | None = None,
    wiki_rows: list[tuple[str, str]] | None = None,
) -> tuple[list[dict[str, str]], dict[str, Any]]:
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
