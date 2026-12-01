---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `vscode_cspell.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `default_cspell_user_dict_path`](#-function-default_cspell_user_dict_path)
- [🔧 Function `editor_user_settings_path`](#-function-editor_user_settings_path)
- [🔧 Function `ensure_cspell_custom_dictionary_setting`](#-function-ensure_cspell_custom_dictionary_setting)
- [🔧 Function `installed_vscode_family_editors`](#-function-installed_vscode_family_editors)
- [🔧 Function `load_cspell_words`](#-function-load_cspell_words)
- [🔧 Function `merge_words_into_cspell`](#-function-merge_words_into_cspell)
- [🔧 Function `roaming_app_data`](#-function-roaming_app_data)
- [🔧 Function `save_cspell_words`](#-function-save_cspell_words)
- [🔧 Function `sync_hsk_user_dict_to_vscode_cspell`](#-function-sync_hsk_user_dict_to_vscode_cspell)

</details>

## 🔧 Function `default_cspell_user_dict_path`

```python
def default_cspell_user_dict_path() -> Path
```

Return `~/.cspell/custom-dictionary-user.txt` (shared by VS Code-family apps).

<details>
<summary>Code:</summary>

```python
def default_cspell_user_dict_path() -> Path:
    return Path.home() / ".cspell" / "custom-dictionary-user.txt"
```

</details>

## 🔧 Function `editor_user_settings_path`

```python
def editor_user_settings_path(label: str) -> Path | None
```

Return `%APPDATA%/<editor>/User/settings.json` for a known editor label.

<details>
<summary>Code:</summary>

```python
def editor_user_settings_path(label: str) -> Path | None:
    folder = _USER_DATA_DIR_NAMES.get(label)
    if folder is None:
        return None
    return roaming_app_data() / folder / "User" / "settings.json"
```

</details>

## 🔧 Function `ensure_cspell_custom_dictionary_setting`

```python
def ensure_cspell_custom_dictionary_setting(settings_path: Path) -> str
```

Ensure `settings.json` points at the shared cSpell user dictionary.

Returns a short status: `already`, `added`, `created`, or `skipped:<reason>`.

<details>
<summary>Code:</summary>

```python
def ensure_cspell_custom_dictionary_setting(settings_path: Path) -> str:
    if settings_path.is_file():
        text = settings_path.read_text(encoding="utf-8", errors="replace")
        if _SETTINGS_MARKER in text:
            return "already"
        if _looks_like_jsonc(text):
            return _inject_cspell_block_into_jsonc(settings_path, text)
        return _merge_cspell_into_json(settings_path, text)
    settings_path.parent.mkdir(parents=True, exist_ok=True)
    payload = {
        "cSpell.customDictionaries": {
            _CUSTOM_DICT_NAME: {
                "addWords": True,
                "name": _CUSTOM_DICT_NAME,
                "path": _CUSTOM_DICT_RELATIVE,
                "scope": "user",
            }
        },
        "cSpell.enabled": True,
        "cSpell.language": "en,ru",
    }
    settings_path.write_text(json.dumps(payload, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return "created"
```

</details>

## 🔧 Function `installed_vscode_family_editors`

```python
def installed_vscode_family_editors() -> list[str]
```

Return labels for editors that already have a User data folder.

<details>
<summary>Code:</summary>

```python
def installed_vscode_family_editors() -> list[str]:
    found: list[str] = []
    for label, folder in _USER_DATA_DIR_NAMES.items():
        user_dir = roaming_app_data() / folder / "User"
        if user_dir.is_dir():
            found.append(label)
    return found
```

</details>

## 🔧 Function `load_cspell_words`

```python
def load_cspell_words(path: Path | None = None) -> set[str]
```

Load words from a cSpell custom dictionary text file.

<details>
<summary>Code:</summary>

```python
def load_cspell_words(path: Path | None = None) -> set[str]:
    target = path if path is not None else default_cspell_user_dict_path()
    if not target.is_file():
        return set()
    words: set[str] = set()
    for line in target.read_text(encoding="utf-8", errors="replace").splitlines():
        word = line.strip()
        if word and not word.startswith("#"):
            words.add(word)
    return words
```

</details>

## 🔧 Function `merge_words_into_cspell`

```python
def merge_words_into_cspell(words_to_add: list[str] | set[str] | tuple[str, ...], path: Path | None = None) -> tuple[int, int, Path]
```

Merge words into the shared cSpell dictionary. Return `(added, already, path)`.

<details>
<summary>Code:</summary>

```python
def merge_words_into_cspell(
    words_to_add: list[str] | set[str] | tuple[str, ...],
    path: Path | None = None,
) -> tuple[int, int, Path]:
    target = path if path is not None else default_cspell_user_dict_path()
    before = load_cspell_words(target)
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
    if added or not target.is_file():
        save_cspell_words(words, target)
    return added, already, target
```

</details>

## 🔧 Function `roaming_app_data`

```python
def roaming_app_data() -> Path
```

Return the OS roaming/config directory for VS Code-family user data.

<details>
<summary>Code:</summary>

```python
def roaming_app_data() -> Path:
    if sys.platform == "win32":
        roaming = os.environ.get("APPDATA")
        if roaming:
            return Path(roaming)
        return Path.home() / "AppData" / "Roaming"
    if sys.platform == "darwin":
        return Path.home() / "Library" / "Application Support"
    xdg = os.environ.get("XDG_CONFIG_HOME")
    return Path(xdg) if xdg else Path.home() / ".config"
```

</details>

## 🔧 Function `save_cspell_words`

```python
def save_cspell_words(words: set[str], path: Path | None = None) -> None
```

Write a cSpell custom dictionary (UTF-8, one word per line, sorted).

<details>
<summary>Code:</summary>

```python
def save_cspell_words(words: set[str], path: Path | None = None) -> None:
    target = path if path is not None else default_cspell_user_dict_path()
    target.parent.mkdir(parents=True, exist_ok=True)
    ordered = sorted(words, key=lambda word: (word.casefold(), word))
    target.write_text("\n".join(ordered) + ("\n" if ordered else ""), encoding="utf-8")
```

</details>

## 🔧 Function `sync_hsk_user_dict_to_vscode_cspell`

```python
def sync_hsk_user_dict_to_vscode_cspell(*, extra_words: list[str] | set[str] | tuple[str, ...] | None = None, dictionary_path: Path | None = None) -> dict[str, object]
```

Merge the HSK dictionary into the shared cSpell file and wire editor settings.

Returns a report dict with keys `dict` → `(added, already, path)` and
`editors` → `{label: status}`.

<details>
<summary>Code:</summary>

```python
def sync_hsk_user_dict_to_vscode_cspell(
    *,
    extra_words: list[str] | set[str] | tuple[str, ...] | None = None,
    dictionary_path: Path | None = None,
) -> dict[str, object]:
    words: set[str] = set(load_user_words())
    if extra_words:
        words.update(str(word).strip() for word in extra_words if str(word).strip())
    dict_result = merge_words_into_cspell(words, dictionary_path)
    editor_status: dict[str, str] = {}
    for label in installed_vscode_family_editors():
        settings = editor_user_settings_path(label)
        if settings is None:
            continue
        try:
            editor_status[label] = ensure_cspell_custom_dictionary_setting(settings)
        except OSError as exc:
            editor_status[label] = f"error:{exc}"
    return {"dict": dict_result, "editors": editor_status}
```

</details>
