"""Shared day-summary helpers for Finance / Fitness / Food / Git column 1.

Label HTML helpers remain for legacy call sites. Prefer `DaySummaryCard` via
`apply_*_day_summary_card` for Beat Saber-style infographic chrome.

"""

from __future__ import annotations

from typing import TYPE_CHECKING

from PySide6.QtCore import Qt
from PySide6.QtGui import QFont
from PySide6.QtWidgets import QApplication, QLabel, QSizePolicy, QWidget

from harrix_swiss_knife.apps.common.ui_chrome import (
    BUTTON_DANGER_BG,
    BUTTON_SUCCESS_BG,
    SELECTION_BORDER,
    muted_caption_qss,
)
from harrix_swiss_knife.fluent.theme import css, fluent_font, mix, palette_for
from harrix_swiss_knife.fluent.tokens import (
    SPACE_XS,
    TYPE_BODY,
    TYPE_BODY_LARGE,
    TYPE_SUBTITLE,
    TYPE_TITLE,
)

if TYPE_CHECKING:
    from harrix_swiss_knife.apps.common.day_summary_card import DaySummaryCard
    from harrix_swiss_knife.apps.food.day_macros import CalorieThresholds


# Caption / today primary / yesterday / drink-or-unit line (scales of body).
_CAPTION_SCALE = TYPE_BODY
_TODAY_VALUE_SCALE = TYPE_TITLE
_YESTERDAY_VALUE_SCALE = TYPE_SUBTITLE
_TODAY_SECONDARY_SCALE = TYPE_BODY_LARGE
_YESTERDAY_SECONDARY_SCALE = TYPE_BODY


def apply_commit_day_summary_card(
    card: DaySummaryCard,
    total: int,
    public: int,
    private: int,
    *,
    today: bool,
    local: int = 0,
    other: int = 0,
) -> None:
    """Fill a commit day-summary card with total and visibility breakdown."""
    caption = "Today" if today else "Yesterday"
    detail_parts: list[str] = []
    if total > 0:
        detail_parts.extend([f"{public} public", f"{private} private"])
        if local:
            detail_parts.append(f"{local} local")
        if other:
            detail_parts.append(f"{other} other")
    card.set_summary(
        caption,
        str(total),
        detail=" · ".join(detail_parts),
        icon="git-commit-horizontal",
    )


def apply_commit_day_summary_label(
    label: QLabel,
    total: int,
    public: int,
    private: int,
    *,
    today: bool,
    local: int = 0,
    other: int = 0,
) -> None:
    """Paint a large day total, then public and private counts on quieter lines."""
    label.setTextFormat(Qt.TextFormat.RichText)
    label.setWordWrap(True)
    label.setAlignment(Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignTop)
    label.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Preferred)
    apply_day_summary_value(label, today=today)
    label.setText(
        format_commit_day_summary_html(
            label,
            total,
            public,
            private,
            today=today,
            local=local,
            other=other,
        ),
    )


def apply_day_summary_caption(label: QLabel) -> None:
    """Style a period caption (Today / Yesterday) smaller than the value."""
    label.setFont(fluent_font(_summary_base_font(label), _CAPTION_SCALE))
    label.setStyleSheet(muted_caption_qss())
    label.setAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)
    label.setSizePolicy(QSizePolicy.Policy.Preferred, QSizePolicy.Policy.Preferred)


def apply_day_summary_value(label: QLabel, *, today: bool = True) -> None:
    """Style a numeric day-summary value; today is the primary emphasis."""
    scale = _TODAY_VALUE_SCALE if today else _YESTERDAY_VALUE_SCALE
    label.setFont(fluent_font(_summary_base_font(label), scale, weight=QFont.Weight.DemiBold))
    palette = palette_for(label)
    color = css(mix(palette.window_bg, palette.text_primary))
    label.setStyleSheet(f"color: {color}; border: none; background: transparent;")
    label.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Preferred)
    metrics = label.fontMetrics()
    label.setMinimumHeight(max(label.minimumHeight(), metrics.height() + SPACE_XS))


def apply_expense_day_summary_card(
    card: DaySummaryCard,
    amount_text: str,
    *,
    today: bool,
) -> None:
    """Fill an expense day-summary card."""
    card.set_summary(
        "Today" if today else "Yesterday",
        amount_text,
        icon="wallet" if today else "calendar-days",
    )


def apply_food_day_summary_card(
    card: DaySummaryCard,
    calories: float,
    drinks_weight: int,
    *,
    today: bool,
    thresholds: CalorieThresholds | None = None,
) -> None:
    """Fill a food day-summary card; optional kcal thresholds drive bar/accent."""
    drinks_liters = drinks_weight / 1000 if drinks_weight else 0.0
    progress: float | None = None
    accent = ""
    if thresholds is not None and thresholds.medium_high > 0:
        progress = min(100.0, max(0.0, (calories / thresholds.medium_high) * 100.0))
        accent = food_calorie_accent(calories, thresholds)
    card.set_summary(
        "Today" if today else "Yesterday",
        f"{calories:.1f} kcal",
        detail=f"{drinks_liters:.1f} L drinks",
        icon="flame" if today else "moon",
        progress=progress,
        accent=accent,
    )


def apply_food_day_summary_label(
    label: QLabel,
    calories: float,
    drinks_weight: int,
    *,
    today: bool,
) -> None:
    """Paint kcal (primary) and drink volume (secondary) with units bound to values."""
    label.setTextFormat(Qt.TextFormat.RichText)
    label.setWordWrap(True)
    label.setAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)
    label.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Preferred)
    # Font/min-height from the value role; HTML colors and sizes carry the hierarchy.
    apply_day_summary_value(label, today=today)
    label.setText(format_food_day_summary_html(label, calories, drinks_weight, today=today))


def apply_sets_day_summary_card(card: DaySummaryCard, count: int) -> None:
    """Fill the fitness sets-today card."""
    card.set_summary("Sets today", str(count), icon="dumbbell")


def food_calorie_accent(calories: float, thresholds: CalorieThresholds) -> str:
    """Return a solid accent for kcal vs configured bands (readable on white)."""
    if calories <= 0:
        return ""
    if calories <= thresholds.low:
        return BUTTON_SUCCESS_BG
    if calories <= thresholds.medium_high:
        return SELECTION_BORDER
    return BUTTON_DANGER_BG


def format_commit_day_summary_html(
    widget: QWidget,
    total: int,
    public: int,
    private: int,
    *,
    today: bool,
    local: int = 0,
    other: int = 0,
) -> str:
    """Return rich text: large total, then public and private counts.

    Local and other counts are extra lines when they are not zero, so the
    total still adds up. A zero day is only the total.

    """
    base = _summary_base_font(widget)
    value_font = fluent_font(
        base,
        _TODAY_VALUE_SCALE if today else _YESTERDAY_VALUE_SCALE,
        weight=QFont.Weight.DemiBold,
    )
    detail_font = fluent_font(
        base,
        _TODAY_SECONDARY_SCALE if today else _YESTERDAY_SECONDARY_SCALE,
        weight=QFont.Weight.DemiBold,
    )
    palette = palette_for(widget)
    primary = css(mix(palette.window_bg, palette.text_primary))
    secondary = css(mix(palette.window_bg, palette.text_secondary))
    lines = [_summary_html_line(str(total), value_font, primary, first=True)]
    if total <= 0:
        return "".join(lines)
    details = [f"{public}&nbsp;public", f"{private}&nbsp;private"]
    if local:
        details.append(f"{local}&nbsp;local")
    if other:
        details.append(f"{other}&nbsp;other")
    lines.extend(_summary_html_line(text, detail_font, secondary, first=False) for text in details)
    return "".join(lines)


def format_food_day_summary_html(
    widget: QWidget,
    calories: float,
    drinks_weight: int,
    *,
    today: bool,
) -> str:
    """Return rich text: large kcal line, then drinks; nbsp keeps units with numbers."""
    drinks_liters = drinks_weight / 1000 if drinks_weight else 0.0
    base = _summary_base_font(widget)
    kcal_font = fluent_font(
        base,
        _TODAY_VALUE_SCALE if today else _YESTERDAY_VALUE_SCALE,
        weight=QFont.Weight.DemiBold,
    )
    drink_font = fluent_font(
        base,
        _TODAY_SECONDARY_SCALE if today else _YESTERDAY_SECONDARY_SCALE,
        weight=QFont.Weight.DemiBold,
    )
    palette = palette_for(widget)
    primary = css(mix(palette.window_bg, palette.text_primary))
    # Secondary line stays readable (not disabled); slightly quieter than kcal.
    secondary = css(mix(palette.window_bg, palette.text_secondary))
    kcal_text = f"{calories:.1f}&nbsp;kcal"
    drink_text = f"{drinks_liters:.1f}&nbsp;L"
    return (
        f'<div style="color:{primary}; font-size:{_font_size_css(kcal_font)}; '
        f'font-weight:600;">{kcal_text}</div>'
        f'<div style="color:{secondary}; font-size:{_font_size_css(drink_font)}; '
        f'font-weight:600; margin-top:2px;">{drink_text}</div>'
    )


def _font_size_css(font: QFont) -> str:
    if font.pointSizeF() > 0:
        return f"{font.pointSizeF():.2f}pt"
    if font.pixelSize() > 0:
        return f"{font.pixelSize()}px"
    return "14pt"


def _summary_base_font(widget: QWidget) -> QFont:
    """Return the app body font so repeated polish does not compound scales."""
    app = QApplication.instance()
    if isinstance(app, QApplication):
        return QFont(app.font())
    return QFont(widget.font())


def _summary_html_line(text: str, font: QFont, color: str, *, first: bool) -> str:
    margin = "" if first else " margin-top:2px;"
    return (
        f'<div style="text-align:right; color:{color}; font-size:{_font_size_css(font)}; '
        f'font-weight:600;{margin}">{text}</div>'
    )
