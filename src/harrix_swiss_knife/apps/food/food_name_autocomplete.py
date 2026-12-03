"""Autocomplete proxy model and helpers for food name input."""

from __future__ import annotations

import contextlib
from typing import TYPE_CHECKING

from PySide6.QtCore import (
    QAbstractItemModel,
    QEvent,
    QModelIndex,
    QObject,
    QPersistentModelIndex,
    QPoint,
    QSize,
    QSortFilterProxyModel,
    Qt,
    QTimer,
)
from PySide6.QtGui import QCursor, QIcon, QPainter, QPixmap, QStandardItem
from PySide6.QtWidgets import QAbstractItemView, QCompleter, QLabel, QStyleOptionViewItem, QWidget
from shiboken6 import isValid

from harrix_swiss_knife.apps.food.services.food_display import (
    create_drink_icon,
    create_food_item_icon,
    create_recipe_icon,
    format_food_name_with_calories,
)
from harrix_swiss_knife.keyboard_layout_search import autocomplete_match_tier

if TYPE_CHECKING:
    from harrix_swiss_knife.apps.food.database_manager import FoodAutocompleteEntry

FOOD_AUTOCOMPLETE_ICON_SIZE = 20
FOOD_AUTOCOMPLETE_ICON_GAP = 2
FOOD_AUTOCOMPLETE_ICON_MAX_COUNT = 2
# Marks catalog rows so they sort above same-tier log-only names in the popup.
FOOD_AUTOCOMPLETE_IS_FOOD_ITEM_ROLE = int(Qt.ItemDataRole.UserRole) + 1


class CompleterPopupTooltipHelper(QObject):
    """Show full text near the cursor when a completer popup item is elided."""

    _TEXT_MARGIN_PX = 16
    _SHOW_DELAY_MS = 400
    _CURSOR_OFFSET = QPoint(12, 18)

    def __init__(self, completer: QCompleter) -> None:
        """Attach tooltip handling to the completer popup list.

        Parent is the completer (not the popup): parenting to the popup made this
        helper die with the list view, so late `eventFilter` / `destroyed` calls
        hit a half-cleared Python object (`_popup` missing, empty slot name).

        """
        # Attributes first — filters/signals can run before the rest of __init__.
        super().__init__(completer)
        self._popup: QAbstractItemView | None = None
        self._viewport: QWidget | None = None
        self._hover_index = QPersistentModelIndex()
        self._tooltip: QLabel | None = None
        self._show_timer: QTimer | None = None

        popup = completer.popup()
        if popup is None:
            return

        self._popup = popup
        self._viewport = popup.viewport()
        self._show_timer = QTimer(self)
        self._show_timer.setSingleShot(True)
        self._show_timer.setInterval(self._SHOW_DELAY_MS)
        self._show_timer.timeout.connect(self._show_tooltip_if_still_hovering)

        self._tooltip = QLabel()
        self._tooltip.setWindowFlags(Qt.WindowType.ToolTip | Qt.WindowType.FramelessWindowHint)
        self._tooltip.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents, on=True)
        self._tooltip.setWordWrap(True)
        self._tooltip.setMaximumWidth(480)
        self._tooltip.setStyleSheet(
            "QLabel { background-color: #ffffe1; color: #000000; border: 1px solid #767676; padding: 4px 6px; }",
        )
        self._tooltip.hide()

        popup.setMouseTracking(True)
        popup.entered.connect(self._on_item_entered)
        popup.installEventFilter(self)
        if self._viewport is not None:
            self._viewport.installEventFilter(self)
        # Explicit QObject* overload; ignore args so teardown stays callable.
        popup.destroyed.connect(self._on_popup_destroyed)

    def eventFilter(self, watched: QObject, event: QEvent) -> bool:  # noqa: N802
        """Hide tooltip when popup closes or mouse leaves the hovered item."""
        if not self._is_popup_alive():
            return False

        if event.type() == QEvent.Type.Hide:
            self._hide_tooltip()
            return False

        viewport = getattr(self, "_viewport", None)
        if viewport is not None and watched is viewport and event.type() == QEvent.Type.MouseMove:
            self._on_viewport_mouse_move(event.position().toPoint())

        return False

    def _detach_from_popup(self) -> None:
        self._hide_tooltip()
        popup = getattr(self, "_popup", None)
        viewport = getattr(self, "_viewport", None)
        if popup is not None and isValid(popup):
            popup.removeEventFilter(self)
            with contextlib.suppress(RuntimeError, TypeError):
                popup.entered.disconnect(self._on_item_entered)
            with contextlib.suppress(RuntimeError, TypeError):
                popup.destroyed.disconnect(self._on_popup_destroyed)
        if viewport is not None and isValid(viewport):
            viewport.removeEventFilter(self)
        self._popup = None
        self._viewport = None

    def _hide_tooltip(self) -> None:
        show_timer = getattr(self, "_show_timer", None)
        tooltip = getattr(self, "_tooltip", None)
        if show_timer is not None and isValid(show_timer):
            show_timer.stop()
        if tooltip is not None and isValid(tooltip):
            tooltip.hide()
        self._hover_index = QPersistentModelIndex()

    def _is_popup_alive(self) -> bool:
        popup = getattr(self, "_popup", None)
        return popup is not None and isValid(popup)

    def _is_text_elided(self, index: QModelIndex | QPersistentModelIndex) -> tuple[bool, str]:
        if not self._is_popup_alive() or not index.isValid():
            return False, ""

        text = index.data(Qt.ItemDataRole.DisplayRole)
        if not text:
            return False, ""

        text_str = str(text)
        # `visualRect` expects `QModelIndex`; `sibling` yields one from either index type.
        model_index = index.sibling(index.row(), index.column())
        rect = self._popup.visualRect(model_index)
        if rect.width() <= 0:
            return False, text_str

        option = QStyleOptionViewItem()
        option.rect = rect
        option.fontMetrics = self._popup.fontMetrics()
        available_width = max(1, rect.width() - self._TEXT_MARGIN_PX)
        elided = option.fontMetrics.elidedText(text_str, Qt.TextElideMode.ElideRight, available_width)
        return elided != text_str, text_str

    def _on_item_entered(self, index: QModelIndex) -> None:
        self._hide_tooltip()
        if not self._is_popup_alive() or not index.isValid():
            return

        is_elided, _ = self._is_text_elided(index)
        if not is_elided:
            return

        self._hover_index = QPersistentModelIndex(index)
        if self._show_timer is not None:
            self._show_timer.start()

    def _on_popup_destroyed(self, *_args: object) -> None:
        """Clear popup refs when the list view is deleted (helper stays on completer)."""
        self._popup = None
        self._viewport = None
        self._hide_tooltip()

    def _on_viewport_mouse_move(self, pos: QPoint) -> None:
        if not self._is_popup_alive() or not self._hover_index.isValid():
            return

        index = self._popup.indexAt(pos)
        if (
            self._tooltip is not None
            and self._tooltip.isVisible()
            and index.isValid()
            and index.row() == self._hover_index.row()
        ):
            self._tooltip.move(QCursor.pos() + self._CURSOR_OFFSET)
            return

        if not index.isValid() or index.row() != self._hover_index.row():
            self._hide_tooltip()

    def _show_tooltip_if_still_hovering(self) -> None:
        if not self._is_popup_alive() or self._tooltip is None or not self._hover_index.isValid():
            return

        if self._viewport is None:
            return

        index_at_cursor = self._popup.indexAt(self._viewport.mapFromGlobal(QCursor.pos()))
        if not index_at_cursor.isValid() or index_at_cursor.row() != self._hover_index.row():
            self._hide_tooltip()
            return

        is_elided, text_str = self._is_text_elided(self._hover_index)
        if not is_elided:
            self._hide_tooltip()
            return

        self._tooltip.setText(text_str)
        self._tooltip.adjustSize()
        self._tooltip.move(QCursor.pos() + self._CURSOR_OFFSET)
        self._tooltip.show()


class FoodNameAutocompleteProxyModel(QSortFilterProxyModel):
    """Proxy model for food name autocomplete with exact/starts-with/contains ordering.

    Matches against both display name (`DisplayRole`) and English name (`UserRole`).

    """

    def __init__(self, parent: QWidget | None = None) -> None:
        """Initialize the proxy model."""
        super().__init__(parent)
        self.filter_text = ""
        self.setFilterCaseSensitivity(Qt.CaseSensitivity.CaseInsensitive)
        self.setSortCaseSensitivity(Qt.CaseSensitivity.CaseInsensitive)

    def filterAcceptsRow(self, source_row: int, source_parent: QModelIndex | QPersistentModelIndex) -> bool:  # noqa: N802
        """Determine if a row should be accepted by the filter."""
        if not self.filter_text:
            return True

        source_model = self.sourceModel()
        if source_model is None:
            return False

        index = source_model.index(source_row, 0, source_parent)
        return _row_match_tier(source_model, index, self.filter_text) is not None

    def lessThan(  # noqa: N802
        self,
        source_left: QModelIndex | QPersistentModelIndex,
        source_right: QModelIndex | QPersistentModelIndex,
    ) -> bool:
        """Sort by match tier, then alphabetically (case-insensitive) within tier."""
        source_model = self.sourceModel()
        if source_model is None:
            return False

        if not self.filter_text:
            return _autocomplete_name_less_than(source_model, source_left, source_right)

        left_tier = _row_match_tier(source_model, source_left, self.filter_text)
        right_tier = _row_match_tier(source_model, source_right, self.filter_text)
        left_rank = 2 if left_tier is None else left_tier
        right_rank = 2 if right_tier is None else right_tier

        if left_rank != right_rank:
            return left_rank < right_rank

        return _autocomplete_name_less_than(source_model, source_left, source_right)

    def set_filter_text(self, text: str) -> None:
        """Set the filter text and trigger re-filtering and sorting."""
        self.filter_text = text
        self.invalidateFilter()
        self.sort(0)


def food_autocomplete_popup_icon_size() -> QSize:
    """Icon slot wide enough for a catalog marker plus a drink marker."""
    width = FOOD_AUTOCOMPLETE_ICON_SIZE * FOOD_AUTOCOMPLETE_ICON_MAX_COUNT + FOOD_AUTOCOMPLETE_ICON_GAP * (
        FOOD_AUTOCOMPLETE_ICON_MAX_COUNT - 1
    )
    return QSize(width, FOOD_AUTOCOMPLETE_ICON_SIZE)


def food_autocomplete_row_icon(entry: FoodAutocompleteEntry) -> QIcon:
    """Build leading Lucide markers: recipe or colored catalog icon; drink for log-only."""
    icons: list[QIcon] = []
    if entry.is_recipe:
        icons.append(create_recipe_icon(FOOD_AUTOCOMPLETE_ICON_SIZE))
    elif entry.is_food_item:
        icons.append(
            create_food_item_icon(
                FOOD_AUTOCOMPLETE_ICON_SIZE,
                entry.icon_lucide,
                is_drink=entry.is_drink,
            )
        )
    elif entry.is_drink:
        icons.append(create_drink_icon(FOOD_AUTOCOMPLETE_ICON_SIZE))
    return _compose_icon_row(icons, FOOD_AUTOCOMPLETE_ICON_SIZE, FOOD_AUTOCOMPLETE_ICON_GAP)


def make_food_autocomplete_item(entry: FoodAutocompleteEntry) -> QStandardItem:
    """Build a completer row; catalog and drink markers are icons, not text prefixes."""
    display = format_food_name_with_calories(
        entry.name,
        entry.calories_per_100g,
        None,
    )
    item = QStandardItem(display if entry.is_recipe else entry.name)
    item.setData(entry.name, Qt.ItemDataRole.EditRole)
    item.setData(entry.name_en or "", Qt.ItemDataRole.UserRole)
    item.setData(entry.is_food_item, FOOD_AUTOCOMPLETE_IS_FOOD_ITEM_ROLE)
    icon = food_autocomplete_row_icon(entry)
    if not icon.isNull():
        item.setIcon(icon)
    return item


def setup_completer_item_tooltips(completer: QCompleter) -> CompleterPopupTooltipHelper:
    """Enable tooltips for elided items in a QCompleter popup list."""
    popup = completer.popup()
    if popup is not None:
        popup.setIconSize(food_autocomplete_popup_icon_size())
    helper = CompleterPopupTooltipHelper(completer)
    completer._tooltip_helper = helper  # keep reference alive  # noqa: SLF001
    return helper


def _autocomplete_name_less_than(
    source_model: QAbstractItemModel,
    source_left: QModelIndex | QPersistentModelIndex,
    source_right: QModelIndex | QPersistentModelIndex,
) -> bool:
    """Sort catalog food items above log-only rows, then alphabetically."""
    left_is_item = bool(source_model.data(source_left, FOOD_AUTOCOMPLETE_IS_FOOD_ITEM_ROLE))
    right_is_item = bool(source_model.data(source_right, FOOD_AUTOCOMPLETE_IS_FOOD_ITEM_ROLE))
    if left_is_item != right_is_item:
        return left_is_item

    left_data = source_model.data(source_left, Qt.ItemDataRole.DisplayRole)
    right_data = source_model.data(source_right, Qt.ItemDataRole.DisplayRole)
    if left_data is None or right_data is None:
        return False

    left_lower = str(left_data).casefold()
    right_lower = str(right_data).casefold()
    if left_lower != right_lower:
        return left_lower < right_lower
    return source_left.row() < source_right.row()


def _compose_icon_row(icons: list[QIcon], size: int, gap: int) -> QIcon:
    cleaned = [icon for icon in icons if not icon.isNull()]
    if not cleaned:
        return QIcon()
    if len(cleaned) == 1:
        return cleaned[0]
    width = size * len(cleaned) + gap * (len(cleaned) - 1)
    pixmap = QPixmap(width, size)
    pixmap.fill(Qt.GlobalColor.transparent)
    painter = QPainter(pixmap)
    painter.setRenderHint(QPainter.RenderHint.Antialiasing, on=True)
    x = 0
    for icon in cleaned:
        icon.paint(painter, x, 0, size, size)
        x += size + gap
    painter.end()
    result = QIcon()
    result.addPixmap(pixmap)
    return result


def _row_match_tier(
    source_model: QAbstractItemModel,
    index: QModelIndex | QPersistentModelIndex,
    filter_text: str,
) -> int | None:
    """Return best autocomplete match tier for bare name or English name."""
    # Prefer EditRole (bare name) so recipe/drink emoji prefixes do not break matching.
    name = source_model.data(index, Qt.ItemDataRole.EditRole)
    if name is None or str(name).strip() == "":
        name = source_model.data(index, Qt.ItemDataRole.DisplayRole)
    name_en = source_model.data(index, Qt.ItemDataRole.UserRole)

    best = autocomplete_match_tier(str(name), filter_text) if name is not None else None
    if name_en:
        en_tier = autocomplete_match_tier(str(name_en), filter_text)
        if en_tier is not None and (best is None or en_tier < best):
            best = en_tier
    return best
