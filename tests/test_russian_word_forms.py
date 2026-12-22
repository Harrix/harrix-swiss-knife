"""Tests for Russian word-form parsing and bulk user-dictionary merges."""

from __future__ import annotations

from pathlib import Path

from harrix_swiss_knife.integrations.bothub.russian_word_forms import (
    normalize_russian_lemma_input,
    parse_russian_word_forms,
)
from harrix_swiss_knife.spellcheck.user_dict import add_user_words, load_user_words

# Russian lemma "commit" and a few declined forms (Unicode escapes).
_LEMMA = "\u043a\u043e\u043c\u043c\u0438\u0442"
_GEN = "\u043a\u043e\u043c\u043c\u0438\u0442\u0430"
_DAT = "\u043a\u043e\u043c\u043c\u0438\u0442\u0443"
_PL = "\u043a\u043e\u043c\u043c\u0438\u0442\u044b"
_GEN_PL = "\u043a\u043e\u043c\u043c\u0438\u0442\u043e\u0432"
_PIROG = "\u043f\u0438\u0440\u043e\u0433"
_PIROG_TITLE = "\u041f\u0438\u0440\u043e\u0433"
_PIROG_UPPER = "\u041f\u0418\u0420\u041e\u0413"
_ANTON = "\u0410\u043d\u0442\u043e\u043d"
_ANTON_LOWER = "\u0430\u043d\u0442\u043e\u043d"
_ANTON_UPPER = "\u0410\u041d\u0422\u041e\u041d"
_ANTON_GEN = "\u0410\u043d\u0442\u043e\u043d\u0430"


def test_add_user_words_merges_once(tmp_path: Path) -> None:
    path = tmp_path / "spellcheck_user_dict.txt"
    first = add_user_words([_LEMMA, _GEN, _LEMMA], path)
    assert first == {_LEMMA, _GEN}
    second = add_user_words([_DAT, _GEN], path)
    assert second == {_LEMMA, _GEN, _DAT}
    assert load_user_words(path) == second


def test_normalize_russian_lemma_input_lowers_all_caps() -> None:
    assert normalize_russian_lemma_input(_PIROG_UPPER) == _PIROG
    assert normalize_russian_lemma_input(_ANTON_UPPER) == _ANTON_LOWER
    assert normalize_russian_lemma_input(_PIROG_TITLE) == _PIROG_TITLE
    assert normalize_russian_lemma_input(_ANTON) == _ANTON
    assert normalize_russian_lemma_input(f"  {_PIROG}  ") == _PIROG


def test_parse_keeps_proper_name_capitalization_from_ai() -> None:
    forms = parse_russian_word_forms(f"{_ANTON}\n{_ANTON_GEN}\n", lemma=_ANTON_LOWER)
    assert forms[0] == _ANTON
    assert _ANTON_LOWER not in forms
    assert _ANTON_GEN in forms


def test_parse_prefers_ai_casing_over_typed_lemma() -> None:
    """Common noun: AI lowercase wins over Title-case typed lemma."""
    pirog_gen = _PIROG + "\u0430"
    forms = parse_russian_word_forms(f"{_PIROG}\n{pirog_gen}\n", lemma=_PIROG_TITLE)
    assert forms[0] == _PIROG
    assert _PIROG_TITLE not in forms
    assert pirog_gen in forms


def test_parse_russian_word_forms_ignores_noise() -> None:
    text = f"Forms:\n{_LEMMA}!\n# note\n123\n"
    assert parse_russian_word_forms(text, lemma=_LEMMA) == [_LEMMA]


def test_parse_russian_word_forms_keeps_english_forms() -> None:
    """Latin forms from the model stay in the parsed list."""
    forms = parse_russian_word_forms("Photoshop\nPhotoshops\n", lemma="photoshop")
    assert forms == ["Photoshop", "Photoshops"]


def test_parse_russian_word_forms_skips_colon_headings() -> None:
    text = "Forms:\nPhotoshop\n"
    assert parse_russian_word_forms(text, lemma="Photoshop") == ["Photoshop"]


def test_parse_russian_word_forms_strips_bullets_and_keeps_lemma() -> None:
    text = f"""
    ```text
    - {_LEMMA}
    1. {_GEN}
    {_DAT}, {_PL}
    {_GEN_PL}
    ```
    """
    forms = parse_russian_word_forms(text, lemma=_LEMMA)
    assert forms[0] == _LEMMA
    assert forms == [_LEMMA, _GEN, _DAT, _PL, _GEN_PL]
