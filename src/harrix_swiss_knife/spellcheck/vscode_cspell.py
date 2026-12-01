"""Merge HSK spellcheck words into Code Spell Checker custom dictionaries."""

from __future__ import annotations

import json
import os
import re
import sys
from pathlib import Path

from harrix_swiss_knife.spellcheck.user_dict import load_user_words

# Keep labels aligned with `save_commands_sync.editors` / Notes Explorer install.
_USER_DATA_DIR_NAMES: dict[str, str] = {
    "VS Code": "Code",
    "VS Code Insiders": "Code - Insiders",
    "Cursor": "Cursor",
    "VSCodium": "VSCodium",
    "Windsurf": "Windsurf",
    "Google Antigravity": "Antigravity",
}

_CUSTOM_DICT_NAME = "custom-dictionary-user"
_CUSTOM_DICT_RELATIVE = "~/.cspell/custom-dictionary-user.txt"
_SETTINGS_MARKER = "custom-dictionary-user.txt"

_CSPELL_SETTINGS_SNIPPET = """  "cSpell.customDictionaries": {
    "custom-dictionary-user": {
      "addWords": true,
      "name": "custom-dictionary-user",
      "path": "~/.cspell/custom-dictionary-user.txt",
      "scope": "user"
    }
  },
  "cSpell.enabled": true,
  "cSpell.language": "en,ru"
"""


def default_cspell_user_dict_path() -> Path:
    """Return `~/.cspell/custom-dictionary-user.txt` (shared by VS Code-family apps)."""
    return Path.home() / ".cspell" / "custom-dictionary-user.txt"


def editor_user_settings_path(label: str) -> Path | None:
    """Return `%APPDATA%/<editor>/User/settings.json` for a known editor label."""
    folder = _USER_DATA_DIR_NAMES.get(label)
    if folder is None:
        return None
    return roaming_app_data() / folder / "User" / "settings.json"


def ensure_cspell_custom_dictionary_setting(settings_path: Path) -> str:
    """Ensure `settings.json` points at the shared cSpell user dictionary.

    Returns a short status: `already`, `added`, `created`, or `skipped:<reason>`.

    """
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


def installed_vscode_family_editors() -> list[str]:
    """Return labels for editors that already have a User data folder."""
    found: list[str] = []
    for label, folder in _USER_DATA_DIR_NAMES.items():
        user_dir = roaming_app_data() / folder / "User"
        if user_dir.is_dir():
            found.append(label)
    return found


def load_cspell_words(path: Path | None = None) -> set[str]:
    """Load words from a cSpell custom dictionary text file."""
    target = path if path is not None else default_cspell_user_dict_path()
    if not target.is_file():
        return set()
    words: set[str] = set()
    for line in target.read_text(encoding="utf-8", errors="replace").splitlines():
        word = line.strip()
        if word and not word.startswith("#"):
            words.add(word)
    return words


def merge_words_into_cspell(
    words_to_add: list[str] | set[str] | tuple[str, ...],
    path: Path | None = None,
) -> tuple[int, int, Path]:
    """Merge words into the shared cSpell dictionary. Return `(added, already, path)`."""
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


def roaming_app_data() -> Path:
    """Return the OS roaming/config directory for VS Code-family user data."""
    if sys.platform == "win32":
        roaming = os.environ.get("APPDATA")
        if roaming:
            return Path(roaming)
        return Path.home() / "AppData" / "Roaming"
    if sys.platform == "darwin":
        return Path.home() / "Library" / "Application Support"
    xdg = os.environ.get("XDG_CONFIG_HOME")
    return Path(xdg) if xdg else Path.home() / ".config"


def save_cspell_words(words: set[str], path: Path | None = None) -> None:
    """Write a cSpell custom dictionary (UTF-8, one word per line, sorted)."""
    target = path if path is not None else default_cspell_user_dict_path()
    target.parent.mkdir(parents=True, exist_ok=True)
    ordered = sorted(words, key=lambda word: (word.casefold(), word))
    target.write_text("\n".join(ordered) + ("\n" if ordered else ""), encoding="utf-8")


def sync_hsk_user_dict_to_vscode_cspell(
    *,
    extra_words: list[str] | set[str] | tuple[str, ...] | None = None,
    dictionary_path: Path | None = None,
) -> dict[str, object]:
    """Merge the HSK dictionary into the shared cSpell file and wire editor settings.

    Returns a report dict with keys `dict` → `(added, already, path)` and
    `editors` → `{label: status}`.

    """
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


def _inject_cspell_block_into_jsonc(settings_path: Path, text: str) -> str:
    """Insert a cSpell custom-dictionary block before the final closing brace."""
    stripped = text.rstrip()
    if not stripped.endswith("}"):
        return "skipped:unexpected-jsonc"
    # Keep a trailing comma on the previous property when needed.
    body = stripped[:-1].rstrip()
    if body and not body.endswith(",") and not body.endswith("{"):
        body += ","
    snippet = _CSPELL_SETTINGS_SNIPPET.rstrip()
    new_text = f"{body}\n{snippet}\n}}\n"
    settings_path.write_text(new_text, encoding="utf-8")
    return "added"


def _looks_like_jsonc(text: str) -> bool:
    """Return whether the settings text likely uses JSONC (comments / trailing commas)."""
    if re.search(r"(?m)^\s*//", text) is not None or "/*" in text:
        return True
    # Trailing comma before } or ] is common in VS Code settings.
    return re.search(r",\s*[}\]]", text) is not None


def _merge_cspell_into_json(settings_path: Path, text: str) -> str:
    """Merge cSpell keys into a strict JSON settings file."""
    try:
        data = json.loads(text) if text.strip() else {}
    except json.JSONDecodeError:
        return "skipped:invalid-json"
    if not isinstance(data, dict):
        return "skipped:settings-not-object"
    dictionaries = data.get("cSpell.customDictionaries")
    if not isinstance(dictionaries, dict):
        dictionaries = {}
        data["cSpell.customDictionaries"] = dictionaries
    dictionaries[_CUSTOM_DICT_NAME] = {
        "addWords": True,
        "name": _CUSTOM_DICT_NAME,
        "path": _CUSTOM_DICT_RELATIVE,
        "scope": "user",
    }
    data.setdefault("cSpell.enabled", True)
    data.setdefault("cSpell.language", "en,ru")
    settings_path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return "added"
