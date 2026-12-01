"""Tests for VS Code-family cSpell dictionary sync."""

from __future__ import annotations

import json
from pathlib import Path
from typing import TYPE_CHECKING

from harrix_swiss_knife.spellcheck.vscode_cspell import (
    ensure_cspell_custom_dictionary_setting,
    load_cspell_words,
    merge_words_into_cspell,
    save_cspell_words,
    sync_hsk_user_dict_to_vscode_cspell,
)

if TYPE_CHECKING:
    import pytest

_ALPHA = "\u0430\u043b\u044c\u0444\u0430"
_BETA = "\u0431\u0435\u0442\u0430"


def test_ensure_cspell_setting_injects_into_jsonc(tmp_path: Path) -> None:
    settings = tmp_path / "settings.json"
    settings.write_text(
        '{\n  // theme\n  "workbench.colorTheme": "Dark+",\n}\n',
        encoding="utf-8",
    )
    status = ensure_cspell_custom_dictionary_setting(settings)
    assert status == "added"
    text = settings.read_text(encoding="utf-8")
    assert "custom-dictionary-user.txt" in text
    assert ensure_cspell_custom_dictionary_setting(settings) == "already"


def test_ensure_cspell_setting_merges_strict_json(tmp_path: Path) -> None:
    settings = tmp_path / "settings.json"
    settings.write_text('{"workbench.colorTheme": "Default Light Modern"}\n', encoding="utf-8")
    status = ensure_cspell_custom_dictionary_setting(settings)
    assert status == "added"
    data = json.loads(settings.read_text(encoding="utf-8"))
    assert "custom-dictionary-user" in data["cSpell.customDictionaries"]
    assert ensure_cspell_custom_dictionary_setting(settings) == "already"


def test_merge_words_into_cspell_skips_duplicates(tmp_path: Path) -> None:
    path = tmp_path / "custom-dictionary-user.txt"
    save_cspell_words({_ALPHA}, path)
    added, already, used = merge_words_into_cspell([_ALPHA, _BETA], path)
    assert used == path
    assert added == 1
    assert already == 1
    assert load_cspell_words(path) == {_ALPHA, _BETA}


def test_sync_hsk_user_dict_to_vscode_cspell(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    dict_path = tmp_path / ".cspell" / "custom-dictionary-user.txt"
    cursor_user = tmp_path / "Cursor" / "User"
    cursor_user.mkdir(parents=True)
    settings = cursor_user / "settings.json"
    settings.write_text("{}\n", encoding="utf-8")
    monkeypatch.setattr(
        "harrix_swiss_knife.spellcheck.vscode_cspell.load_user_words",
        lambda: {_ALPHA, "png"},
    )
    monkeypatch.setattr(
        "harrix_swiss_knife.spellcheck.vscode_cspell.roaming_app_data",
        lambda: tmp_path,
    )
    monkeypatch.setattr(
        "harrix_swiss_knife.spellcheck.vscode_cspell._USER_DATA_DIR_NAMES",
        {"Cursor": "Cursor"},
    )
    report = sync_hsk_user_dict_to_vscode_cspell(
        extra_words=[_BETA],
        dictionary_path=dict_path,
    )
    dict_result = report["dict"]
    assert isinstance(dict_result, tuple)
    added, _already, used = dict_result
    assert used == dict_path
    assert added == 3
    assert load_cspell_words(dict_path) == {_ALPHA, _BETA, "png"}
    assert report["editors"] == {"Cursor": "added"}
    assert "custom-dictionary-user.txt" in settings.read_text(encoding="utf-8")
