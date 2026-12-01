"""Tests for Notepad++ DSpellCheck Hunspell `.usr` merges."""

from __future__ import annotations

from pathlib import Path

import pytest

from harrix_swiss_knife.spellcheck.notepad_pp_hunspell import (
    is_notepad_pp_installed,
    load_usr_words,
    merge_words_into_usr,
    resolve_russian_usr_path,
    save_usr_words,
    split_words_by_script,
    sync_hsk_user_dict_to_notepad_pp,
)

_ALPHA = "\u0430\u043b\u044c\u0444\u0430"
_BETA = "\u0431\u0435\u0442\u0430"
_COMMIT = "\u043a\u043e\u043c\u043c\u0438\u0442"
_COMMIT_GEN = "\u043a\u043e\u043c\u043c\u0438\u0442\u0430"


def test_is_notepad_pp_installed_checks_exe(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    exe = tmp_path / "notepad++.exe"
    exe.write_text("", encoding="utf-8")
    monkeypatch.setattr(
        "harrix_swiss_knife.spellcheck.notepad_pp_hunspell._notepad_pp_exe_candidates",
        lambda: [exe],
    )
    monkeypatch.setattr(
        "harrix_swiss_knife.spellcheck.notepad_pp_hunspell.default_hunspell_dir",
        lambda: tmp_path / "missing-hunspell",
    )
    assert is_notepad_pp_installed() is True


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


def test_split_words_by_script() -> None:
    cyrillic, latin = split_words_by_script([_COMMIT, "png", _COMMIT_GEN, "HSK"])
    assert cyrillic == [_COMMIT, _COMMIT_GEN]
    assert latin == ["png", "HSK"]


def test_sync_hsk_user_dict_to_notepad_pp(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    hunspell = tmp_path / "Hunspell"
    hunspell.mkdir()
    ru = hunspell / "ru_RU.usr"
    en = hunspell / "en_US.usr"
    save_usr_words(set(), ru)
    save_usr_words(set(), en)
    monkeypatch.setattr(
        "harrix_swiss_knife.spellcheck.notepad_pp_hunspell.load_user_words",
        lambda: {_COMMIT, "png"},
    )
    monkeypatch.setattr(
        "harrix_swiss_knife.spellcheck.notepad_pp_hunspell.is_notepad_pp_installed",
        lambda: True,
    )
    results = sync_hsk_user_dict_to_notepad_pp(
        {"path_notepad_pp_hunspell_usr": str(ru)},
        extra_words=[_COMMIT_GEN],
    )
    assert results["ru"][0] == 2
    assert results["en"][0] == 1
    assert load_usr_words(ru) == {_COMMIT, _COMMIT_GEN}
    assert load_usr_words(en) == {"png"}


def test_sync_hsk_user_dict_to_notepad_pp_requires_install(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(
        "harrix_swiss_knife.spellcheck.notepad_pp_hunspell.is_notepad_pp_installed",
        lambda: False,
    )
    with pytest.raises(FileNotFoundError, match="not installed"):
        sync_hsk_user_dict_to_notepad_pp()
