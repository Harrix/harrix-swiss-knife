"""Tests for Notepad++ DSpellCheck Hunspell `.usr` merges."""

from __future__ import annotations

from pathlib import Path

from harrix_swiss_knife.spellcheck.notepad_pp_hunspell import (
    load_usr_words,
    merge_words_into_usr,
    resolve_russian_usr_path,
    save_usr_words,
)

_ALPHA = "\u0430\u043b\u044c\u0444\u0430"
_BETA = "\u0431\u0435\u0442\u0430"
_COMMIT = "\u043a\u043e\u043c\u043c\u0438\u0442"
_COMMIT_GEN = "\u043a\u043e\u043c\u043c\u0438\u0442\u0430"


def test_merge_words_into_usr_skips_duplicates(tmp_path: Path) -> None:
    hunspell = tmp_path / "Hunspell"
    hunspell.mkdir()
    path = hunspell / "ru_RU.usr"
    save_usr_words({_COMMIT}, path)
    added, already, used = merge_words_into_usr([_COMMIT, _COMMIT_GEN, _COMMIT], path)
    assert used == path
    assert added == 1
    assert already == 1
    assert load_usr_words(path) == {_COMMIT, _COMMIT_GEN}
    again_added, again_already, _ = merge_words_into_usr([_COMMIT, _COMMIT_GEN], path)
    assert again_added == 0
    assert again_already == 2


def test_resolve_russian_usr_path_uses_config_override(tmp_path: Path) -> None:
    custom = tmp_path / "custom.usr"
    resolved = resolve_russian_usr_path({"path_notepad_pp_hunspell_usr": str(custom)})
    assert resolved == custom


def test_save_and_load_usr_roundtrip(tmp_path: Path) -> None:
    path = tmp_path / "ru_RU.usr"
    save_usr_words({_BETA, _ALPHA}, path)
    text = path.read_text(encoding="utf-8")
    assert text.startswith("2\n")
    assert load_usr_words(path) == {_ALPHA, _BETA}
