"""Wavy red underlines for `QLineEdit` (no document/highlighter)."""

from __future__ import annotations

import contextlib

from PySide6.QtCore import QObject, QRect, Qt, QTimer
from PySide6.QtGui import (
    QColor,
    QFontMetrics,
    QGuiApplication,
    QPainter,
    QPainterPath,
    QPaintEvent,
    QPen,
    QTextLayout,
    QTextLine,
)
from PySide6.QtWidgets import QLineEdit, QStyle, QStyleOptionFrame, QWidget

from harrix_swiss_knife.spellcheck.engine import SpellEngine, get_spell_engine
from harrix_swiss_knife.spellcheck.tokenize import iter_word_spans

_WAVE_COLOR = QColor(220, 50, 47)
_DEBOUNCE_MS = 300


class LineEditSpellController(QObject):
    """Debounced misspelling ranges and post-paint wave underlines for a line edit."""

    def __init__(self, line_edit: QLineEdit, engine: SpellEngine | None = None) -> None:
        """Attach to `line_edit`; owns a debounce timer for `textChanged`."""
        super().__init__(line_edit)
        self._line_edit = line_edit
        self._engine = engine if engine is not None else get_spell_engine()
        self._misspellings: list[tuple[int, int]] = []
        self._origin_x: float | None = None
        self._original_paint = line_edit.paintEvent
        self._timer = QTimer(self)
        self._timer.setSingleShot(True)
        self._timer.setInterval(_DEBOUNCE_MS)
        self._timer.timeout.connect(self._recompute)
        line_edit.textChanged.connect(self._schedule)
        line_edit.cursorPositionChanged.connect(self._on_cursor_position_changed)
        line_edit.paintEvent = self._paint_event
        self._recompute()

    def detach(self) -> None:
        """Restore the original `paintEvent` and stop listening."""
        self._timer.stop()
        with contextlib.suppress(TypeError, RuntimeError):
            self._line_edit.textChanged.disconnect(self._schedule)
        with contextlib.suppress(TypeError, RuntimeError):
            self._line_edit.cursorPositionChanged.disconnect(self._on_cursor_position_changed)
        self._line_edit.paintEvent = self._original_paint
        self._misspellings.clear()
        self._origin_x = None
        self._line_edit.update()

    def misspellings(self) -> list[tuple[int, int]]:
        """Return current `[start, end)` misspelled spans."""
        return list(self._misspellings)

    def refresh(self) -> None:
        """Recompute misspellings immediately (e.g. after Add to dictionary)."""
        self._timer.stop()
        self._recompute()

    def _draw_underlines(self, painter: QPainter) -> None:
        line_edit = self._line_edit
        text = line_edit.text()
        if not text or not self._misspellings:
            return
        option = QStyleOptionFrame()
        line_edit.initStyleOption(option)
        contents = line_edit.style().subElementRect(QStyle.SubElement.SE_LineEditContents, option, line_edit)
        margins = line_edit.textMargins()
        clip_left, clip_right = _line_edit_text_clip_x(line_edit, contents, margins.left(), margins.right())
        fm = line_edit.fontMetrics()
        underline_y = _line_edit_underline_y(line_edit, contents, margins.top(), margins.bottom(), fm)
        # Keep the layout alive while reading cursorToX (QTextLine borrows from it).
        layout = QTextLayout(text, line_edit.font())
        layout.beginLayout()
        created = layout.createLine()
        layout_line = created if isinstance(created, QTextLine) else QTextLine()
        if layout_line.isValid():
            layout_line.setLineWidth(10_000_000)
        layout.endLayout()
        if not layout_line.isValid():
            return
        origin = self._origin_x
        if origin is None:
            origin = _text_origin_x(line_edit, layout_line, clip_left)
        painter.setClipRect(QRect(clip_left, contents.top(), max(0, clip_right - clip_left), contents.height()))
        painter.setPen(QPen(_WAVE_COLOR, 1))
        for start, end in self._misspellings:
            x1 = origin + _cursor_to_x(layout_line, start)
            x2 = origin + _cursor_to_x(layout_line, end)
            if x2 < x1:
                x1, x2 = x2, x1
            if x2 <= clip_left or x1 >= clip_right:
                continue
            x1 = max(x1, float(clip_left))
            x2 = min(x2, float(clip_right))
            _draw_wave(painter, x1, x2, float(underline_y))

    def _on_cursor_position_changed(self, _old: int = 0, _new: int = 0) -> None:
        """Refresh cached text origin when horizontal scroll may have changed."""
        # Mouse-drag selection mutates the caret on every move; probing caret 0
        # would reset the active drag (RTL select never grows).
        if QGuiApplication.mouseButtons() & Qt.MouseButton.LeftButton:
            return
        self._refresh_origin_cache()
        if self._misspellings:
            self._line_edit.update()

    def _paint_event(self, event: QPaintEvent) -> None:
        self._original_paint(event)
        if not self._misspellings:
            return
        painter = QPainter(self._line_edit)
        if not painter.isActive():
            return
        try:
            self._draw_underlines(painter)
        finally:
            painter.end()

    def _recompute(self) -> None:
        text = self._line_edit.text()
        engine = self._engine
        spans = [(start, end) for start, end, word in iter_word_spans(text) if not engine.lookup(word)]
        self._misspellings = spans
        self._refresh_origin_cache()
        self._line_edit.update()

    def _refresh_origin_cache(self) -> None:
        """Probe caret at index 0 outside paint so Ctrl+A selection stays intact."""
        line_edit = self._line_edit
        text = line_edit.text()
        if not text:
            self._origin_x = None
            return
        if QGuiApplication.mouseButtons() & Qt.MouseButton.LeftButton:
            return

        option = QStyleOptionFrame()
        line_edit.initStyleOption(option)
        contents = line_edit.style().subElementRect(QStyle.SubElement.SE_LineEditContents, option, line_edit)
        margins = line_edit.textMargins()
        clip_left, _clip_right = _line_edit_text_clip_x(line_edit, contents, margins.left(), margins.right())

        old = line_edit.cursorPosition()
        had_selection = line_edit.hasSelectedText()
        selection_start = line_edit.selectionStart() if had_selection else 0
        selection_length = len(line_edit.selectedText()) if had_selection else 0
        # Positive setSelection always leaves the caret at the right end; preserve
        # RTL / Shift+Left selections where the caret sits at selectionStart.
        cursor_at_selection_start = had_selection and old == selection_start
        updates = line_edit.updatesEnabled()
        line_edit.blockSignals(True)  # noqa: FBT003
        line_edit.setUpdatesEnabled(False)
        try:
            if had_selection:
                line_edit.deselect()
            line_edit.setCursorPosition(0)
            probed = float(line_edit.cursorRect().x())
        finally:
            if had_selection:
                if cursor_at_selection_start:
                    line_edit.setSelection(selection_start + selection_length, -selection_length)
                else:
                    line_edit.setSelection(selection_start, selection_length)
            else:
                line_edit.setCursorPosition(old)
            line_edit.setUpdatesEnabled(updates)
            line_edit.blockSignals(False)  # noqa: FBT003

        clip = float(clip_left)
        if probed >= clip - 1.0:
            self._origin_x = probed
            return

        # Caret 0 is scrolled out — fall back to live caret minus layout X.
        layout = QTextLayout(text, line_edit.font())
        layout.beginLayout()
        created = layout.createLine()
        layout_line = created if isinstance(created, QTextLine) else QTextLine()
        if layout_line.isValid():
            layout_line.setLineWidth(10_000_000)
        layout.endLayout()
        if not layout_line.isValid():
            self._origin_x = clip
            return
        self._origin_x = _text_origin_x(line_edit, layout_line, clip_left)

    def _schedule(self, _text: str = "") -> None:
        self._timer.start()


def _cursor_to_x(layout_line: QTextLine, index: int) -> float:
    """Return the layout X for a caret index (PySide stubs type `cursorToX` loosely)."""
    result = layout_line.cursorToX(index)
    if isinstance(result, tuple) and result:
        return float(result[0])
    return float(result)  # ty: ignore[invalid-argument-type]


def _draw_wave(painter: QPainter, x1: float, x2: float, y: float) -> None:
    if x2 - x1 < 1:
        return
    path = QPainterPath()
    path.moveTo(x1, y)
    x = x1
    up = True
    step = 2.0
    amp = 1.2
    while x < x2:
        next_x = min(x + step, x2)
        path.lineTo(next_x, y - amp if up else y + amp)
        x = next_x
        up = not up
    painter.drawPath(path)


def _line_edit_text_clip_x(
    line_edit: QLineEdit,
    contents: QRect,
    margin_left: int,
    margin_right: int,
) -> tuple[int, int]:
    """Return the visible text span, inside leading and trailing action buttons.

    `clip_right` is exclusive. Side icons sit in the contents rect but are not part of the text.

    """
    left = contents.left() + margin_left
    right = contents.left() + contents.width() - margin_right
    mid = line_edit.width() / 2
    for action in line_edit.actions():
        if not action.isVisible():
            continue
        for obj in action.associatedObjects():
            if not isinstance(obj, QWidget) or obj is line_edit or not obj.isVisible():
                continue
            geo = obj.geometry()
            if geo.width() <= 0:
                continue
            if geo.center().x() <= mid:
                left = max(left, geo.right() + 1)
            else:
                right = min(right, geo.left())
    return left, right


def _line_edit_underline_y(
    line_edit: QLineEdit,
    contents: QRect,
    margin_top: int,
    margin_bottom: int,
    fm: QFontMetrics,
) -> int:
    """Y for the wave: under the baseline, matching QLineEdit vertical centering."""
    # Prefer the live caret rect — Qt already vertically centers text there.
    cursor_rect = line_edit.cursorRect()
    underline_from_baseline = max(1, fm.underlinePos())
    if cursor_rect.height() > 0:
        return min(cursor_rect.top() + fm.ascent() + underline_from_baseline, contents.bottom() - 1)

    available = contents.height() - margin_top - margin_bottom
    v_offset = max(0, (available - fm.height()) // 2)
    baseline = contents.top() + margin_top + v_offset + fm.ascent()
    return min(baseline + underline_from_baseline, contents.bottom() - 1)


def _text_origin_x(line_edit: QLineEdit, layout_line: QTextLine, clip_left: int) -> float:
    """Return widget X of text index 0 when caret-0 cannot be probed.

    Used for the scrolled fallback after `_refresh_origin_cache` sees caret 0
    clamped left of the text clip. Prefer `clip_left` unless the live caret
    implies a clear horizontal scroll; end-of-string `cursorRect` can sit about
    one glyph too far left, so a mild left bias is ignored.

    """
    clip = float(clip_left)
    text = line_edit.text()
    cursor = min(max(line_edit.cursorPosition(), 0), len(text))
    if line_edit.hasSelectedText():
        selection_start = line_edit.selectionStart()
        selection_end = selection_start + len(line_edit.selectedText())
        cursor = selection_end if cursor >= selection_start else selection_start
        cursor = min(max(cursor, 0), len(text))

    cursor_rect = line_edit.cursorRect()
    if cursor_rect.height() <= 0:
        return clip

    implied = float(cursor_rect.x()) - _cursor_to_x(layout_line, cursor)
    first_glyph = _cursor_to_x(layout_line, min(1, len(text))) if text else 0.0
    char_w = max(4.0, float(line_edit.fontMetrics().averageCharWidth()), first_glyph)
    if implied < clip - char_w * 1.5:
        return implied
    return clip
