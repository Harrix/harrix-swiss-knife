---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `notepad_pp_hunspell.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `default_english_usr_path`](#-function-default_english_usr_path)
- [🔧 Function `default_hunspell_dir`](#-function-default_hunspell_dir)
- [🔧 Function `default_russian_usr_path`](#-function-default_russian_usr_path)
- [🔧 Function `is_notepad_pp_installed`](#-function-is_notepad_pp_installed)
- [🔧 Function `is_notepad_pp_running`](#-function-is_notepad_pp_running)
- [🔧 Function `load_usr_words`](#-function-load_usr_words)
- [🔧 Function `merge_words_into_usr`](#-function-merge_words_into_usr)
- [🔧 Function `resolve_english_usr_path`](#-function-resolve_english_usr_path)
- [🔧 Function `resolve_russian_usr_path`](#-function-resolve_russian_usr_path)
- [🔧 Function `save_usr_words`](#-function-save_usr_words)
- [🔧 Function `split_words_by_script`](#-function-split_words_by_script)
- [🔧 Function `sync_hsk_user_dict_to_notepad_pp`](#-function-sync_hsk_user_dict_to_notepad_pp)

</details>

## 🔧 Function `default_english_usr_path`

```python
def default_english_usr_path() -> Path
```

Return the usual DSpellCheck path for `en_US.usr` under `%APPDATA%`.

<details>
<summary>Code:</summary>

```python
def default_english_usr_path() -> Path:
    return default_hunspell_dir() / "en_US.usr"
```

</details>

## 🔧 Function `default_hunspell_dir`

```python
def default_hunspell_dir() -> Path
```

Return the usual DSpellCheck Hunspell folder under `%APPDATA%`.

<details>
<summary>Code:</summary>

```python
def default_hunspell_dir() -> Path:
    return default_russian_usr_path().parent
```

</details>

## 🔧 Function `default_russian_usr_path`

```python
def default_russian_usr_path() -> Path
```

Return the usual DSpellCheck path for `ru_RU.usr` under `%APPDATA%`.

<details>
<summary>Code:</summary>

```python
def default_russian_usr_path() -> Path:
    appdata = os.environ.get("APPDATA") or str(Path.home() / "AppData" / "Roaming")
    return Path(appdata) / "Notepad++" / "plugins" / "config" / "Hunspell" / "ru_RU.usr"
```

</details>

## 🔧 Function `is_notepad_pp_installed`

```python
def is_notepad_pp_installed() -> bool
```

Return whether Notepad++ looks installed (EXE or Hunspell config folder).

<details>
<summary>Code:</summary>

```python
def is_notepad_pp_installed() -> bool:
    for candidate in _notepad_pp_exe_candidates():
        if candidate.is_file():
            return True
    return default_hunspell_dir().is_dir()
```

</details>

## 🔧 Function `is_notepad_pp_running`

```python
def is_notepad_pp_running() -> bool
```

Return whether a Notepad++ process is running (Windows only).

<details>
<summary>Code:</summary>

```python
def is_notepad_pp_running() -> bool:
    if sys.platform != "win32":
        return False
    try:
        proc = subprocess.run(
            ["tasklist", "/FI", "IMAGENAME eq notepad++.exe", "/NH"],  # noqa: S607
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            check=False,
            creationflags=subprocess.CREATE_NO_WINDOW,
        )
    except OSError:
        return False
    return "notepad++.exe" in (proc.stdout or "").casefold()
```

</details>

## 🔧 Function `load_usr_words`

```python
def load_usr_words(path: Path) -> set[str]
```

Load words from a Hunspell `.usr` file (optional leading count line).

<details>
<summary>Code:</summary>

```python
def load_usr_words(path: Path) -> set[str]:
    if not path.is_file():
        return set()
    words: set[str] = set()
    lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
    start = 0
    if lines and lines[0].strip().isdigit():
        start = 1
    for line in lines[start:]:
        word = line.strip()
        if word and not word.startswith("#"):
            words.add(word)
    return words
```

</details>

## 🔧 Function `merge_words_into_usr`

```python
def merge_words_into_usr(words_to_add: list[str] | set[str] | tuple[str, ...], path: Path | None = None) -> tuple[int, int, Path]
```

Merge words into a `.usr` dictionary. Return `(added, already, path)`.

The first line is rewritten as the word count (DSpellCheck Hunspell format).
Creates the file when the Hunspell folder already exists.

<details>
<summary>Code:</summary>

```python
def merge_words_into_usr(
    words_to_add: list[str] | set[str] | tuple[str, ...],
    path: Path | None = None,
) -> tuple[int, int, Path]:
    target = path if path is not None else default_russian_usr_path()
    if not target.parent.is_dir():
        msg = f"Notepad++ Hunspell folder not found: {target.parent}"
        raise FileNotFoundError(msg)

    before = load_usr_words(target)
    words = set(before)
    added = 0
    for raw in words_to_add:
        cleaned = str(raw).strip()
        if not cleaned or cleaned in words:
            continue
        words.add(cleaned)
        added += 1
    candidates = {str(raw).strip() for raw in words_to_add if str(raw).strip()}
    already = len(candidates & before)
    if added:
        save_usr_words(words, target)
    return added, already, target
```

</details>

## 🔧 Function `resolve_english_usr_path`

```python
def resolve_english_usr_path(config: dict[str, object] | None = None) -> Path
```

Return configured English `.usr` path, or `en_US.usr` next to the Russian file.

<details>
<summary>Code:</summary>

```python
def resolve_english_usr_path(config: dict[str, object] | None = None) -> Path:
    if config:
        raw = config.get("path_notepad_pp_hunspell_en_usr")
        if isinstance(raw, str) and raw.strip():
            expanded = os.path.expandvars(raw.strip())
            return Path(expanded).expanduser()
    return resolve_russian_usr_path(config).with_name("en_US.usr")
```

</details>

## 🔧 Function `resolve_russian_usr_path`

```python
def resolve_russian_usr_path(config: dict[str, object] | None = None) -> Path
```

Return configured `path_notepad_pp_hunspell_usr` or the default `ru_RU.usr`.

<details>
<summary>Code:</summary>

```python
def resolve_russian_usr_path(config: dict[str, object] | None = None) -> Path:
    if config:
        raw = config.get("path_notepad_pp_hunspell_usr")
        if isinstance(raw, str) and raw.strip():
            expanded = os.path.expandvars(raw.strip())
            return Path(expanded).expanduser()
    return default_russian_usr_path()
```

</details>

## 🔧 Function `save_usr_words`

```python
def save_usr_words(words: set[str], path: Path) -> None
```

Write a Hunspell `.usr` file: count line, then sorted unique words.

<details>
<summary>Code:</summary>

```python
def save_usr_words(words: set[str], path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    ordered = sorted(words, key=lambda word: (word.casefold(), word))
    body = "\n".join(ordered)
    text = f"{len(ordered)}\n{body}\n" if ordered else "0\n"
    path.write_text(text, encoding="utf-8")
```

</details>

## 🔧 Function `split_words_by_script`

```python
def split_words_by_script(words: list[str] | set[str] | tuple[str, ...]) -> tuple[list[str], list[str]]
```

Split words into `(cyrillic_or_mixed, latin_only)` lists.

<details>
<summary>Code:</summary>

```python
def split_words_by_script(
    words: list[str] | set[str] | tuple[str, ...],
) -> tuple[list[str], list[str]]:
    cyrillic: list[str] = []
    latin: list[str] = []
    for raw in words:
        cleaned = str(raw).strip()
        if not cleaned:
            continue
        if _HAS_CYRILLIC.search(cleaned) is not None:
            cyrillic.append(cleaned)
        else:
            latin.append(cleaned)
    return cyrillic, latin
```

</details>

## 🔧 Function `sync_hsk_user_dict_to_notepad_pp`

```python
def sync_hsk_user_dict_to_notepad_pp(config: dict[str, object] | None = None, *, extra_words: list[str] | set[str] | tuple[str, ...] | None = None) -> dict[str, tuple[int, int, Path]]
```

Merge the HSK user dictionary (plus `extra_words`) into N++ `.usr` files.

Cyrillic words go to `ru_RU.usr`; Latin-only words go to `en_US.usr`.
Returns a map of locale key → `(added, already, path)`.
Raises `FileNotFoundError` when Notepad++ / Hunspell is not available.

<details>
<summary>Code:</summary>

```python
def sync_hsk_user_dict_to_notepad_pp(
    config: dict[str, object] | None = None,
    *,
    extra_words: list[str] | set[str] | tuple[str, ...] | None = None,
) -> dict[str, tuple[int, int, Path]]:
    if not is_notepad_pp_installed():
        msg = "Notepad++ is not installed"
        raise FileNotFoundError(msg)
    words: set[str] = set(load_user_words())
    if extra_words:
        words.update(str(word).strip() for word in extra_words if str(word).strip())
    cyrillic, latin = split_words_by_script(words)
    results: dict[str, tuple[int, int, Path]] = {}
    if cyrillic:
        results["ru"] = merge_words_into_usr(cyrillic, resolve_russian_usr_path(config))
    if latin:
        results["en"] = merge_words_into_usr(latin, resolve_english_usr_path(config))
    return results
```

</details>
