"""Beat Saber-style day summary cards for tracker side columns.

Matches the Clear-goal KPI / platform cards: Fluent card surface, Lucide caption
icon, large value, optional detail line, optional progress bar.

"""

from __future__ import annotations

from typing import TYPE_CHECKING

from PySide6.QtCore import Qt
from PySide6.QtWidgets import (
    QGridLayout,
    QHBoxLayout,
    QLabel,
    QProgressBar,
    QSizePolicy,
    QVBoxLayout,
    QWidget,
)

from harrix_swiss_knife.apps.common.tracker_layout_chrome import quiet_group_box
from harrix_swiss_knife.apps.common.ui_chrome import HAIRLINE
from harrix_swiss_knife.fluent.theme import bind_theme, css, mix, palette_for
from harrix_swiss_knife.fluent.tokens import SPACE_M, SPACE_S, SPACE_XS
from harrix_swiss_knife.fluent.widgets.card_base import FluentCard
from harrix_swiss_knife.fluent.widgets.enums import TextStyle
from harrix_swiss_knife.fluent.widgets.text import CaptionLabel
from harrix_swiss_knife.fluent.widgets.text_base import FluentText
from harrix_swiss_knife.qt_lucide_icon import create_lucide_icon

if TYPE_CHECKING:
    from PySide6.QtWidgets import QGroupBox, QLayout


class DaySummaryCard(FluentCard):
    """One day/metric summary: icon + caption, large value, optional detail and bar."""

    def __init__(self, parent: QWidget | None = None) -> None:
        """Create an empty summary card."""
        super().__init__(parent)
        self._accent = ""
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        self.setMinimumHeight(96)
        root = QVBoxLayout(self)
        root.setContentsMargins(SPACE_M, SPACE_M, SPACE_M, SPACE_M)
        root.setSpacing(SPACE_XS)

        header = QHBoxLayout()
        header.setSpacing(SPACE_S)
        self._icon = QLabel(self)
        self._icon.setFixedSize(18, 18)
        self._icon.hide()
        self._caption = CaptionLabel("", self)
        header.addWidget(self._icon, 0, Qt.AlignmentFlag.AlignVCenter)
        header.addWidget(self._caption, stretch=1)
        root.addLayout(header)

        self._value = FluentText("", self, style=TextStyle.TITLE_LARGE)
        root.addWidget(self._value)
        self._detail = CaptionLabel("", self)
        self._detail.hide()
        root.addWidget(self._detail)
        self._bar = QProgressBar(self)
        self._bar.setRange(0, 100)
        self._bar.setTextVisible(False)
        self._bar.setFixedHeight(8)
        self._bar.hide()
        root.addWidget(self._bar)
        self.apply_object_names("day_summary_card")
        bind_theme(self, self._refresh_chrome)

    def apply_object_names(self, prefix: str) -> None:
        """Assign lowercase object names for the card and its child controls."""
        base = prefix.strip() or "day_summary_card"
        self.setObjectName(base)
        self._icon.setObjectName(f"{base}_icon")
        self._caption.setObjectName(f"{base}_caption")
        self._value.setObjectName(f"{base}_value")
        self._detail.setObjectName(f"{base}_detail")
        self._bar.setObjectName(f"{base}_bar")

    def set_summary(
        self,
        caption: str,
        value: str,
        *,
        detail: str = "",
        icon: str = "",
        progress: float | None = None,
        accent: str = "",
    ) -> None:
        """Fill the card. `progress` is 0-100 when a bar should show."""
        self._caption.setText(caption)
        self._value.setText(value)
        self._detail.setText(detail)
        self._detail.setVisible(bool(detail))
        self._accent = accent.strip()
        if icon:
            palette = palette_for(self)
            qicon = create_lucide_icon(icon, 18, color=mix(palette.window_bg, palette.text_secondary))
            self._icon.setPixmap(qicon.pixmap(18, 18))
            self._icon.show()
        else:
            self._icon.hide()
        if progress is None:
            self._bar.hide()
        else:
            clamped = max(0, min(100, round(progress)))
            self._bar.setValue(clamped)
            self._bar.show()
        self._refresh_chrome()

    def _refresh_chrome(self) -> None:
        palette = palette_for(self)
        color = self._accent or css(mix(palette.window_bg, palette.text_primary))
        self._value.setStyleSheet(f"color: {color}; background: transparent;")
        fill = self._accent or css(mix(palette.window_bg, palette.accent))
        self._bar.setStyleSheet(
            f"""
            QProgressBar {{
                border: none;
                background: {HAIRLINE};
                border-radius: 4px;
            }}
            QProgressBar::chunk {{
                background: {fill};
                border-radius: 4px;
            }}
            """
        )


def clear_layout(layout: QLayout | None) -> None:
    """Delete all widgets and nested layouts from `layout`."""
    if layout is None:
        return
    while layout.count():
        item = layout.takeAt(0)
        if item is None:
            continue
        widget = item.widget()
        if widget is not None:
            widget.deleteLater()
            continue
        child = item.layout()
        if child is not None:
            clear_layout(child)


def mount_day_summary_card(
    group: QGroupBox,
    *,
    object_name: str = "day_summary_card",
) -> DaySummaryCard:
    """Replace a quiet titled group box with one day-summary card."""
    group.setTitle("")
    quiet_group_box(group, untitled=True)
    layout = _content_vbox(group)
    layout.setSpacing(0)
    card = DaySummaryCard(group)
    card.apply_object_names(object_name)
    layout.addWidget(card)
    return card


def mount_day_summary_stack(
    group: QGroupBox,
    *,
    count: int = 2,
    object_names: tuple[str, ...] | None = None,
) -> list[DaySummaryCard]:
    """Replace a quiet group box with a vertical stack of day-summary cards."""
    group.setTitle("")
    quiet_group_box(group, untitled=True)
    layout = _content_vbox(group)
    cards: list[DaySummaryCard] = []
    total = max(1, count)
    for index in range(total):
        card = DaySummaryCard(group)
        if object_names is not None and index < len(object_names):
            card.apply_object_names(object_names[index])
        else:
            card.apply_object_names(f"day_summary_card_{index + 1}")
        layout.addWidget(card)
        cards.append(card)
    return cards


def _content_vbox(group: QGroupBox) -> QVBoxLayout:
    """Return a vertical layout filling `group`, clearing any previous children."""
    existing = group.layout()
    stash = group.window() if group.window() is not None else group
    if isinstance(existing, QVBoxLayout):
        _evacuate_layout(existing, stash)
        existing.setContentsMargins(0, 0, 0, 0)
        existing.setSpacing(SPACE_S)
        return existing
    if existing is not None:
        _evacuate_layout(existing, stash)
        existing.setContentsMargins(0, 0, 0, 0)
        existing.setSpacing(0)
        container = QWidget(group)
        vbox = QVBoxLayout(container)
        vbox.setContentsMargins(0, 0, 0, 0)
        vbox.setSpacing(SPACE_S)
        if isinstance(existing, QGridLayout):
            existing.addWidget(container, 0, 0)
        else:
            existing.addWidget(container)
        return vbox
    vbox = QVBoxLayout(group)
    vbox.setContentsMargins(0, 0, 0, 0)
    vbox.setSpacing(SPACE_S)
    return vbox


def _evacuate_layout(layout: QLayout, stash: QWidget) -> None:
    """Hide and reparent layout children so host attributes stay valid."""
    while layout.count():
        item = layout.takeAt(0)
        if item is None:
            continue
        widget = item.widget()
        if widget is not None:
            widget.hide()
            widget.setParent(stash)
            continue
        child = item.layout()
        if child is not None:
            _evacuate_layout(child, stash)
