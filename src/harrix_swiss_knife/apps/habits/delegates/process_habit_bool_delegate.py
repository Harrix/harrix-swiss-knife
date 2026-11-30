"""Delegate for boolean habit cells in the process habits pivot table."""

from __future__ import annotations

from typing import Literal

from PySide6.QtCore import (
    QAbstractItemModel,
    QEvent,
    QLocale,
    QModelIndex,
    QObject,
    QPersistentModelIndex,
    QRect,
    QRectF,
    QSize,
    Qt,
)
from PySide6.QtGui import QFont, QMouseEvent, QPainter
from PySide6.QtWidgets import (
    QAbstractItemView,
    QApplication,
    QStyle,
    QStyledItemDelegate,
    QStyleOptionViewItem,
)

from harrix_swiss_knife.apps.habits.dashboard_widgets import paint_habit_day_circle

ProcessHabitBoolState = Literal["absent", "checked", "unchecked"]
_DualPick = Literal["checked", "unchecked"]

_TRUTHY_VALUES = frozenset({"1", "true", "yes"})
_FALSY_VALUES = frozenset({"0", "false", "no"})
_CIRCLE_SIZE = 20
_DUAL_CIRCLE_GAP = 6
_MIN_CELL_HEIGHT = 28


class ProcessHabitBoolDelegate(QStyledItemDelegate):
    """Paint dashboard-style circles; hover picker for empty cells, toggle otherwise."""

    def __init__(self, parent: QAbstractItemView | None = None) -> None:
        """Enable mouse tracking on the table view for hover picker UI."""
        super().__init__(parent)
        self._hover_index: QPersistentModelIndex | None = None
        if parent is not None:
            parent.setMouseTracking(True)
            parent.viewport().installEventFilter(self)

    def detach_from_view(self, table_view: QAbstractItemView) -> None:
        """Release viewport hooks before the table view or delegate is destroyed."""
        self._hover_index = None
        table_view.viewport().removeEventFilter(self)
        self.setParent(None)

    def displayText(self, _value: object, _locale: QLocale | QLocale.Language) -> str:  # noqa: N802
        """Hide stored 0/1 text; circle is drawn in paint()."""
        return ""

    def editorEvent(  # noqa: N802
        self,
        event: QEvent,
        model: QAbstractItemModel,
        option: QStyleOptionViewItem,
        index: QModelIndex | QPersistentModelIndex,
    ) -> bool:
        """Set value on click: dual-picker for absent cells, toggle otherwise."""
        if event.type() != QEvent.Type.MouseButtonRelease:
            return False
        mouse_event = event
        if not isinstance(mouse_event, QMouseEvent):
            return False
        if mouse_event.button() != Qt.MouseButton.LeftButton:
            return False

        state = cell_state_from_index(index)
        if state == "absent":
            if not _is_same_cell(index, self._hover_index):
                return False
            pick = _pick_dual_checkbox(option, index, mouse_event)
            if pick is None:
                return False
            new_value = "1" if pick == "checked" else "0"
            return model.setData(index, new_value, Qt.ItemDataRole.EditRole)

        new_value = next_value_for_toggle(state)
        return model.setData(index, new_value, Qt.ItemDataRole.EditRole)

    def eventFilter(self, watched: QObject, event: QEvent) -> bool:  # noqa: N802
        """Track hovered absent cell to show dual-circle picker."""
        view = self.parent()
        if not isinstance(view, QAbstractItemView) or watched is not view.viewport():
            return super().eventFilter(watched, event)

        if event.type() == QEvent.Type.MouseMove:
            mouse_event = event
            if isinstance(mouse_event, QMouseEvent):
                idx = view.indexAt(mouse_event.position().toPoint())
                new_hover: QPersistentModelIndex | None = None
                if idx.isValid() and view.itemDelegateForIndex(idx) is self and cell_state_from_index(idx) == "absent":
                    new_hover = QPersistentModelIndex(idx)
                if not _persistent_index_equals(self._hover_index, new_hover):
                    self._hover_index = new_hover
                    view.viewport().update()
        elif event.type() in {QEvent.Type.Leave, QEvent.Type.HoverLeave} and self._hover_index is not None:
            self._hover_index = None
            view.viewport().update()

        return super().eventFilter(watched, event)

    def paint(
        self,
        painter: QPainter,
        option: QStyleOptionViewItem,
        index: QModelIndex | QPersistentModelIndex,
    ) -> None:
        """Draw row background and dashboard-style day circles."""
        cell_rect = _cell_paint_rect(option, index)
        self.initStyleOption(option, index)
        style = option.widget.style() if option.widget is not None else QApplication.style()

        # Fill cell background (row color from model)
        style.drawPrimitive(QStyle.PrimitiveElement.PE_PanelItemViewItem, option, painter, option.widget)

        painter.save()
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        painter.setRenderHint(QPainter.RenderHint.TextAntialiasing)
        state = cell_state_from_index(index)
        if state == "absent":
            if _is_same_cell(index, self._hover_index):
                _paint_dual_circles(painter, cell_rect, option.font)
            else:
                _paint_day_circle(painter, _centered_circle_rect(cell_rect), None, font=option.font)
        elif state == "checked":
            _paint_day_circle(painter, _centered_circle_rect(cell_rect), 1, font=option.font)
        else:
            _paint_day_circle(painter, _centered_circle_rect(cell_rect), 0, font=option.font)
        painter.restore()

    def sizeHint(  # noqa: N802
        self,
        option: QStyleOptionViewItem,
        index: QModelIndex | QPersistentModelIndex,
    ) -> QSize:
        """Keep rows tall enough for dashboard-style circles."""
        hint = super().sizeHint(option, index)
        return QSize(max(hint.width(), 48), max(hint.height(), _MIN_CELL_HEIGHT))


def cell_state_from_index(index: QModelIndex | QPersistentModelIndex) -> ProcessHabitBoolState:
    """Return visual state for a boolean process-habit cell."""
    stored = index.data(Qt.ItemDataRole.UserRole)
    record_id = stored[0] if stored else None
    display = index.data(Qt.ItemDataRole.DisplayRole)
    return parse_process_habit_bool(display, record_id)


def next_value_for_toggle(current: ProcessHabitBoolState) -> str:
    """Return the model string value after a click on the cell."""
    if current == "absent":
        return "1"
    if current == "checked":
        return "0"
    return "1"


def parse_process_habit_bool(value: object, record_id: object) -> ProcessHabitBoolState:
    """Map model storage to absent / checked / unchecked.

    Args:

    - `value` (`object`): Display/edit value from the model.
    - `record_id` (`object`): First element of UserRole tuple, or `None` if no DB row.

    Returns:

    - `ProcessHabitBoolState`: Cell visual state.

    """
    text = str(value).strip().lower() if value is not None else ""
    if record_id is None:
        if not text:
            return "absent"
        if text in _TRUTHY_VALUES:
            return "checked"
        if text in _FALSY_VALUES:
            return "unchecked"
        return "absent"
    if text in _TRUTHY_VALUES:
        return "checked"
    return "unchecked"


def _cell_paint_rect(
    option: QStyleOptionViewItem,
    index: QModelIndex | QPersistentModelIndex,
) -> QRect:
    """Return the full cell rect for centering (prefer `visualRect` over option)."""
    view = option.widget
    if isinstance(view, QAbstractItemView):
        visual = view.visualRect(index)
        if visual.isValid() and visual.width() > 0 and visual.height() > 0:
            return visual
    return QRect(option.rect)


def _center_rect(outer: QRect, size: QSize) -> QRect:
    """Center a rectangle of given size inside outer."""
    x = outer.x() + (outer.width() - size.width()) // 2
    y = outer.y() + (outer.height() - size.height()) // 2
    return QRect(x, y, size.width(), size.height())


def _centered_circle_rect(outer: QRect) -> QRect:
    """Return a centered square for a single day circle."""
    return _center_rect(outer, _circle_indicator_size(outer))


def _circle_indicator_size(outer: QRect) -> QSize:
    """Return circle size that fits inside a table cell."""
    side = max(14, min(_CIRCLE_SIZE, outer.height() - 6, outer.width() - 6))
    return QSize(side, side)


def _dual_circle_rects(outer: QRect, indicator_size: QSize) -> tuple[QRect, QRect]:
    """Return (unchecked_rect, checked_rect) centered in outer."""
    total_w = indicator_size.width() * 2 + _DUAL_CIRCLE_GAP
    start_x = outer.x() + (outer.width() - total_w) // 2
    y = outer.y() + (outer.height() - indicator_size.height()) // 2
    unchecked = QRect(start_x, y, indicator_size.width(), indicator_size.height())
    checked = QRect(
        start_x + indicator_size.width() + _DUAL_CIRCLE_GAP,
        y,
        indicator_size.width(),
        indicator_size.height(),
    )
    return unchecked, checked


def _is_same_cell(
    left: QModelIndex | QPersistentModelIndex | None,
    right: QModelIndex | QPersistentModelIndex | None,
) -> bool:
    if left is None or right is None:
        return False
    if not left.isValid() or not right.isValid():
        return False
    return left.row() == right.row() and left.column() == right.column() and left.model() is right.model()


def _paint_day_circle(painter: QPainter, rect: QRect, value: int | None, *, font: QFont) -> None:
    """Draw one dashboard-style circle inside ``rect``."""
    paint_habit_day_circle(painter, QRectF(rect), value, font=font)


def _paint_dual_circles(painter: QPainter, cell_rect: QRect, font: QFont) -> None:
    indicator_size = _circle_indicator_size(cell_rect)
    unchecked_rect, checked_rect = _dual_circle_rects(cell_rect, indicator_size)
    _paint_day_circle(painter, unchecked_rect, 0, font=font)
    _paint_day_circle(painter, checked_rect, 1, font=font)


def _persistent_index_equals(
    left: QPersistentModelIndex | None,
    right: QPersistentModelIndex | None,
) -> bool:
    if left is None and right is None:
        return True
    if left is None or right is None:
        return False
    return left == right


def _pick_dual_checkbox(
    option: QStyleOptionViewItem,
    index: QModelIndex | QPersistentModelIndex,
    mouse_event: QMouseEvent,
) -> _DualPick | None:
    view = option.widget
    if view is None:
        return None
    pos = mouse_event.position().toPoint()
    cell_rect = view.visualRect(index)
    if not cell_rect.contains(pos):
        return None

    local = pos - cell_rect.topLeft()
    local_rect = QRect(0, 0, cell_rect.width(), cell_rect.height())
    indicator_size = _circle_indicator_size(local_rect)
    unchecked_rect, checked_rect = _dual_circle_rects(local_rect, indicator_size)

    if checked_rect.contains(local):
        return "checked"
    if unchecked_rect.contains(local):
        return "unchecked"
    return None
