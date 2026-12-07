"""Unified drop-target chrome: soft idle, accent on drag, success when selected."""

from __future__ import annotations

from typing import TYPE_CHECKING

from harrix_swiss_knife.apps.common.ui_chrome import INPUT_BORDER, drop_zone_qss
from harrix_swiss_knife.fluent.style import drop_zone_qss as fluent_drop_zone_qss
from harrix_swiss_knife.fluent.style import soft_drop_zone_qss as fluent_soft_drop_zone_qss
from harrix_swiss_knife.fluent.theme import is_fluent_themed, palette_for
from harrix_swiss_knife.fluent.tokens import RADIUS_CONTROL

if TYPE_CHECKING:
    from PySide6.QtWidgets import QWidget


def drop_target_qss(
    widget: QWidget,
    *,
    selected: bool = False,
    focused: bool = False,
    padding: str = "20px",
    selector: str = "QLabel",
    radius: int | None = None,
) -> str:
    """Return shared drop-zone QSS used by ImagePicker-compact-like targets.

    Idle is a soft hairline strip. Drag/focus uses dashed accent. Selected uses
    the success solid border.

    """
    corner = RADIUS_CONTROL if radius is None else radius
    if selected:
        if is_fluent_themed(widget):
            return fluent_drop_zone_qss(
                palette_for(widget),
                selector,
                selected=True,
                padding=padding,
            )
        return drop_zone_qss(selector=selector, selected=True, padding=padding, radius=corner)

    if focused:
        if is_fluent_themed(widget):
            return fluent_drop_zone_qss(
                palette_for(widget),
                selector,
                focused=True,
                padding=padding,
            )
        return drop_zone_qss(selector=selector, focused=True, padding=padding, radius=corner)

    return soft_drop_target_qss(widget, padding=padding, selector=selector, radius=corner)


def soft_drop_target_qss(
    widget: QWidget,
    *,
    padding: str = "20px",
    selector: str = "QLabel",
    radius: int | None = None,
) -> str:
    """Return soft idle drop-strip QSS (hairline, not permanent dashed card)."""
    corner = RADIUS_CONTROL if radius is None else radius
    if is_fluent_themed(widget):
        return fluent_soft_drop_zone_qss(palette_for(widget), selector, padding=padding)
    muted = "#888"
    return f"""
{selector} {{
    border: 1px solid {INPUT_BORDER};
    border-radius: {corner}px;
    padding: {padding};
    background-color: #fafafa;
    color: {muted};
}}
""".strip()
