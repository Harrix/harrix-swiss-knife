"""Tests for global spellcheck tokenize, engine, user dict, and exclusions."""

from __future__ import annotations

from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from PySide6.QtWidgets import (
    QApplication,
    QDoubleSpinBox,
    QLineEdit,
    QPlainTextEdit,
    QTableWidget,
    QTextBrowser,
    QVBoxLayout,
    QWidget,
)

from harrix_swiss_knife.qt_lucide_icon import install_line_edit_search_chrome
from harrix_swiss_knife.spellcheck.context_menu import replace_word_span
from harrix_swiss_knife.spellcheck.engine import (
    SpellEngine,
    bundled_dictionaries_dir,
    reset_spell_engine_for_tests,
)
from harrix_swiss_knife.spellcheck.install import should_attach_spellcheck, widget_is_inside_item_view
from harrix_swiss_knife.spellcheck.line_edit import LineEditSpellController
from harrix_swiss_knife.spellcheck.tokenize import iter_word_spans, word_at_index
from harrix_swiss_knife.spellcheck.user_dict import add_user_word, load_user_words, save_user_words

if TYPE_CHECKING:
    from PySide6.QtGui import QColor


class _MarkAllMisspelled(SpellEngine):
    def lookup(self, word: str) -> bool:
        return not word


@pytest.fixture
def dicts_dir() -> Path:
    return bundled_dictionaries_dir()


@pytest.fixture
def qapp() -> QApplication:
    app = QApplication.instance()
    if app is None:
        app = QApplication([])
    if not isinstance(app, QApplication):
        msg = "QApplication.instance() returned a non-QApplication object."
        raise TypeError(msg)
    return app


def test_attach_allowed_for_normal_line_edit(qapp: QApplication) -> None:  # noqa: ARG001
    host = QWidget()
    layout = QVBoxLayout(host)
    line = QLineEdit()
    layout.addWidget(line)
    assert should_attach_spellcheck(line)


@pytest.mark.slow
def test_engine_lookup_en_ru_and_user(dicts_dir: Path, tmp_path: Path) -> None:
    reset_spell_engine_for_tests()
    user_path = tmp_path / "user.txt"
    engine = SpellEngine(dictionaries_dir=dicts_dir, user_dict_path=user_path)
    assert engine.ensure_loaded()
    assert engine.lookup("hello")
    assert engine.lookup("привет")  # ignore: HP001
    assert not engine.lookup("zzzznotawordzzz")
    assert engine.add_to_user_dictionary("zzzznotawordzzz")
    assert engine.lookup("zzzznotawordzzz")


@pytest.mark.slow
def test_engine_suggest_russian_typo(dicts_dir: Path, tmp_path: Path) -> None:
    engine = SpellEngine(dictionaries_dir=dicts_dir, user_dict_path=tmp_path / "user.txt")
    assert engine.ensure_loaded()
    suggestions = engine.suggest("преехал", limit=5)  # ignore: HP001
    assert "приехал" in suggestions  # ignore: HP001


def test_exclude_readonly_and_password(qapp: QApplication) -> None:  # noqa: ARG001
    readonly = QPlainTextEdit()
    readonly.setReadOnly(True)
    assert not should_attach_spellcheck(readonly)

    password = QLineEdit()
    password.setEchoMode(QLineEdit.EchoMode.Password)
    assert not should_attach_spellcheck(password)

    browser = QTextBrowser()
    assert not should_attach_spellcheck(browser)


def test_exclude_spinbox_line_edit(qapp: QApplication) -> None:  # noqa: ARG001
    spin = QDoubleSpinBox()
    line = spin.lineEdit()
    assert line is not None
    assert not should_attach_spellcheck(line)


def test_exclude_table_editor(qapp: QApplication) -> None:  # noqa: ARG001
    table = QTableWidget(1, 1)
    editor = QLineEdit(table)
    table.setCellWidget(0, 0, editor)
    assert widget_is_inside_item_view(editor)
    assert not should_attach_spellcheck(editor)


def test_line_edit_rtl_selection_survives_origin_probe(qapp: QApplication) -> None:
    """Right-to-left selection must keep the caret at the left end after probe."""
    assert qapp is not None
    host = QWidget()
    layout = QVBoxLayout(host)
    line = QLineEdit()
    layout.addWidget(line)
    install_line_edit_search_chrome(line, clear_tooltip="Clear filter")
    line.setText("Stepper")
    line.resize(320, 36)
    host.show()
    qapp.processEvents()
    controller = LineEditSpellController(line, engine=_MarkAllMisspelled())
    qapp.processEvents()
    # Same geometry as a mouse drag from index 7 toward 3.
    line.setSelection(7, -4)
    assert line.selectedText() == "pper"
    assert line.selectionStart() == 3
    assert line.cursorPosition() == 3
    controller._refresh_origin_cache()
    qapp.processEvents()
    assert line.selectedText() == "pper"
    assert line.selectionStart() == 3
    assert line.cursorPosition() == 3
    host.close()


def test_line_edit_select_all_survives_spellcheck_repaint(qapp: QApplication) -> None:
    """Ctrl+A / selectAll must keep the selection after underline paint."""
    assert qapp is not None
    host = QWidget()
    layout = QVBoxLayout(host)
    line = QLineEdit()
    layout.addWidget(line)
    install_line_edit_search_chrome(line, leading_icon="utensils")
    line.setText("Бякаяя еда")  # ignore: HP001
    line.resize(320, 36)
    host.show()
    qapp.processEvents()
    LineEditSpellController(line, engine=_MarkAllMisspelled())
    qapp.processEvents()
    line.selectAll()
    qapp.processEvents()
    line.update()
    qapp.processEvents()
    assert line.hasSelectedText()
    assert line.selectedText() == line.text()
    host.close()


def test_line_edit_underline_aligns_second_misspelled_word(qapp: QApplication) -> None:
    """Wave under a later misspelling must not drift left into the previous space."""
    assert qapp is not None

    class _OnlySecondMisspelled(SpellEngine):
        def lookup(self, word: str) -> bool:
            return word != "бзя"  # ignore: HP001

    host = QWidget()
    layout = QVBoxLayout(host)
    line = QLineEdit()
    layout.addWidget(line)
    install_line_edit_search_chrome(line, leading_icon="notepad-text")
    text = "Мичурина бзя"  # ignore: HP001
    line.setText(text)
    line.resize(360, 36)
    host.show()
    qapp.processEvents()
    LineEditSpellController(line, engine=_OnlySecondMisspelled())
    qapp.processEvents()
    start = text.index("бзя")  # ignore: HP001
    end = start + len("бзя")  # ignore: HP001
    line.setCursorPosition(start)
    qapp.processEvents()
    word_left = line.cursorRect().x()
    line.setCursorPosition(end)
    qapp.processEvents()
    word_right = line.cursorRect().x()
    line.setCursorPosition(len(text))
    qapp.processEvents()
    wave_left = _wave_min_x(line)
    wave_right = _wave_max_x(line)
    # Allow a few px for zigzag AA / layout vs caret differences across DPI.
    assert wave_left >= word_left - 1
    assert wave_left <= word_left + 3
    assert wave_right >= word_right - 3
    assert wave_right <= word_right + 3
    host.close()


def test_line_edit_underline_aligns_with_cursor_at_end(qapp: QApplication) -> None:
    """End caret `cursorRect` can sit ~1ch left; wave must still start at glyph 0."""
    assert qapp is not None
    host = QWidget()
    layout = QVBoxLayout(host)
    line = QLineEdit()
    layout.addWidget(line)
    install_line_edit_search_chrome(line, leading_icon="utensils")
    line.setText("Прим в прв")  # ignore: HP001
    line.resize(420, 36)
    host.show()
    qapp.processEvents()
    LineEditSpellController(line, engine=_MarkAllMisspelled())
    qapp.processEvents()
    line.setCursorPosition(0)
    qapp.processEvents()
    text_left = line.cursorRect().x()
    line.setCursorPosition(len(line.text()))
    qapp.processEvents()
    wave_left = _wave_min_x(line)
    assert wave_left >= text_left - 1
    assert wave_left <= text_left + 3
    host.close()


def test_line_edit_underline_starts_at_word_when_icon_present(qapp: QApplication) -> None:
    assert qapp is not None
    line = QLineEdit()
    install_line_edit_search_chrome(line, leading_icon="notepad-text")
    line.setText("Бякаяя")  # ignore: HP001
    line.resize(280, 36)
    line.show()
    qapp.processEvents()
    LineEditSpellController(line, engine=_MarkAllMisspelled())
    qapp.processEvents()
    line.setCursorPosition(0)
    text_left = line.cursorRect().x()
    line.setCursorPosition(len(line.text()))
    wave_left = _wave_min_x(line)
    assert wave_left >= text_left - 1
    assert wave_left <= text_left + 3
    line.close()


def test_line_edit_underline_starts_at_word_without_icon(qapp: QApplication) -> None:
    assert qapp is not None
    line = QLineEdit("Бякаяя")  # ignore: HP001
    line.resize(280, 36)
    line.show()
    qapp.processEvents()
    LineEditSpellController(line, engine=_MarkAllMisspelled())
    qapp.processEvents()
    line.setCursorPosition(0)
    text_left = line.cursorRect().x()
    line.setCursorPosition(len(line.text()))
    wave_left = _wave_min_x(line)
    assert wave_left >= text_left - 1
    assert wave_left <= text_left + 3
    line.close()


def test_replace_word_span_line_edit(qapp: QApplication) -> None:  # noqa: ARG001
    line = QLineEdit("foo bar baz")
    replace_word_span(line, 4, 7, "qux")
    assert line.text() == "foo qux baz"
    assert line.cursorPosition() == 7


def test_tokenize_internal_hyphen_and_apostrophe() -> None:
    text = "well-known don't"
    words = [word for _s, _e, word in iter_word_spans(text)]
    assert words == ["well-known", "don't"]


def test_tokenize_mixed_ru_en() -> None:
    text = "Hello мир and test"  # ignore: HP001
    spans = iter_word_spans(text)
    words = [word for _s, _e, word in spans]
    assert "Hello" in words
    assert "мир" in words  # ignore: HP001
    assert "and" in words
    assert "test" in words


def test_tokenize_skips_url_and_digits() -> None:
    text = "see https://example.com/path and 42 bottles"
    words = [word for _s, _e, word in iter_word_spans(text)]
    assert "https" not in words
    assert "example" not in words
    assert "42" not in words
    assert "see" in words
    assert "bottles" in words


def test_user_dict_roundtrip(tmp_path: Path) -> None:
    path = tmp_path / "spellcheck_user_dict.txt"
    save_user_words({"Harrix", "spylls"}, path)
    assert load_user_words(path) == {"Harrix", "spylls"}
    add_user_word("NotepadPlusPlus", path)
    assert "NotepadPlusPlus" in load_user_words(path)


def test_word_at_index_prefers_left_boundary() -> None:
    text = "hello world"
    assert word_at_index(text, 5) == (0, 5, "hello")
    assert word_at_index(text, 0) == (0, 5, "hello")
    assert word_at_index(text, 6) == (6, 11, "world")


def _is_wave_pixel(color: QColor) -> bool:
    return color.red() > 180 and color.green() < 90 and color.blue() < 90


def _wave_max_x(line: QLineEdit) -> float:
    return max(_wave_xs(line))


def _wave_min_x(line: QLineEdit) -> float:
    return min(_wave_xs(line))


def _wave_xs(line: QLineEdit) -> list[float]:
    image = line.grab().toImage()
    ratio = image.devicePixelRatio() or 1.0
    xs = [
        x / ratio for y in range(image.height()) for x in range(image.width()) if _is_wave_pixel(image.pixelColor(x, y))
    ]
    assert xs, "spellcheck wave was not painted"
    return xs
