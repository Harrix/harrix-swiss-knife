"""Tests for Russian word-form parsing and bulk user-dictionary merges."""

from __future__ import annotations

from pathlib import Path
from unittest.mock import MagicMock, patch

import pytest
from PySide6.QtCore import QSize
from PySide6.QtGui import QIcon
from PySide6.QtWidgets import QApplication, QDialog, QLabel, QPlainTextEdit, QPushButton

from harrix_swiss_knife.actions.common.dialog_service import ActionDialogService
from harrix_swiss_knife.integrations.bothub.russian_word_forms import (
    build_russian_word_forms_prompt,
    normalize_russian_lemma_input,
    parse_russian_word_forms,
    parse_russian_word_forms_reply,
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


@pytest.fixture
def qapp() -> QApplication:
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    if not isinstance(app, QApplication):
        msg = "QApplication.instance() returned a non-QApplication object."
        raise TypeError(msg)
    return app


def test_add_user_words_merges_once(tmp_path: Path) -> None:
    path = tmp_path / "spellcheck_user_dict.txt"
    first = add_user_words([_LEMMA, _GEN, _LEMMA], path)
    assert first == {_LEMMA, _GEN}
    second = add_user_words([_DAT, _GEN], path)
    assert second == {_LEMMA, _GEN, _DAT}
    assert load_user_words(path) == second


def test_build_prompt_keeps_typed_case() -> None:
    """ALL-CAPS input reaches the model: it may be an abbreviation."""
    with patch(
        "harrix_swiss_knife.integrations.bothub.russian_word_forms.build_prompt",
        side_effect=lambda _config, _key, values, **_kwargs: values["WORD"],
    ):
        assert build_russian_word_forms_prompt(" EXE ", {}) == "EXE"


def test_normalize_russian_lemma_input_lowers_all_caps() -> None:
    assert normalize_russian_lemma_input(_PIROG_UPPER) == _PIROG
    assert normalize_russian_lemma_input(_ANTON_UPPER) == _ANTON_LOWER
    assert normalize_russian_lemma_input(_PIROG_TITLE) == _PIROG_TITLE
    assert normalize_russian_lemma_input(_ANTON) == _ANTON
    assert normalize_russian_lemma_input(f"  {_PIROG}  ") == _PIROG


def test_parse_keeps_abbreviation_case_from_ai() -> None:
    assert parse_russian_word_forms("API\nAPIs\n", lemma="api") == ["API", "APIs"]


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


def test_parse_reply_known_word_has_no_warning() -> None:
    reply = parse_russian_word_forms_reply("AI\n", lemma="ai")
    assert reply.forms == ["AI"]
    assert not reply.is_unknown
    assert reply.suggestion == []


def test_parse_reply_reads_correction() -> None:
    text = "```\ncomit\ncomits\n#UNKNOWN\n#SUGGESTION\ncommit\ncommits\n```"
    reply = parse_russian_word_forms_reply(text, lemma="comit")
    assert reply.forms == ["comit", "comits"]
    assert reply.is_unknown
    assert reply.suggestion == ["commit", "commits"]


def test_parse_reply_reads_inline_correction() -> None:
    reply = parse_russian_word_forms_reply("comit\n# Suggestion: commit\ncommits", lemma="comit")
    assert reply.is_unknown
    assert reply.suggestion == ["commit", "commits"]


def test_parse_reply_same_word_is_not_a_correction() -> None:
    reply = parse_russian_word_forms_reply("photoshop\n#UNKNOWN\n#SUGGESTION\nPhotoshop\n", lemma="photoshop")
    assert reply.forms == ["Photoshop"]
    assert not reply.is_unknown


def test_parse_reply_unknown_without_correction() -> None:
    reply = parse_russian_word_forms_reply("qzxv\n#UNKNOWN\n", lemma="qzxv")
    assert reply.forms == ["qzxv"]
    assert reply.is_unknown
    assert reply.suggestion == []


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


@pytest.mark.usefixtures("qapp")
def test_textarea_replacement_swaps_text_and_hides_warning() -> None:
    service = ActionDialogService(
        default_size=QSize(800, 600),
        compact_size=QSize(480, 360),
        add_line=MagicMock(),
        show_toast=MagicMock(),
        create_emoji_icon=MagicMock(return_value=QIcon()),
    )

    def accept_after_replacement(dialog: QDialog) -> int:
        warning = next(label for label in dialog.findChildren(QLabel) if label.text() == "No such word")
        button = next(item for item in dialog.findChildren(QPushButton) if item.text() == "Use commit")
        assert not warning.isHidden()
        button.click()
        assert warning.isHidden()
        assert button.isHidden()
        editor = dialog.findChild(QPlainTextEdit)
        assert editor is not None
        assert editor.document().isUndoAvailable()
        return QDialog.DialogCode.Accepted.value

    with patch.object(QDialog, "exec", accept_after_replacement):
        text = service.get_text_textarea(
            "Word forms",
            "Review",
            "comit",
            warning="No such word",
            replacement_label="Use commit",
            replacement_text="commit\ncommits",
        )
    assert text == "commit\ncommits"
