---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `notepad_pp_hunspell.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `default_russian_usr_path`](#-function-default_russian_usr_path)
- [🔧 Function `is_notepad_pp_running`](#-function-is_notepad_pp_running)
- [🔧 Function `load_usr_words`](#-function-load_usr_words)
- [🔧 Function `merge_words_into_usr`](#-function-merge_words_into_usr)
- [🔧 Function `resolve_russian_usr_path`](#-function-resolve_russian_usr_path)
- [🔧 Function `save_usr_words`](#-function-save_usr_words)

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
