"""Shared flat-panel / quiet chrome for tracker multi-column layouts.

Columns share the window surface and separate by a thin splitter hairline, not
by card fills, nested frames, or GroupBox underlines.

"""

from __future__ import annotations

from typing import TYPE_CHECKING, Any

from PySide6.QtCore import QSize, Qt
from PySide6.QtWidgets import QAbstractItemView, QFrame, QLabel, QListView, QTableView, QWidget

from harrix_swiss_knife.apps.common.ui_chrome import muted_caption_qss
from harrix_swiss_knife.fluent.app_chrome import style_fluent_item_view, style_fluent_table
from harrix_swiss_knife.fluent.theme import bind_theme, css, mix, palette_for
from harrix_swiss_knife.fluent.tokens import ICON_SIZE, SPACE_XS

if TYPE_CHECKING:
    from collections.abc import Iterable, Sequence

# Left field captions (Description:, Date:, …) — same column width as Currency exchange.
FIELD_LABEL_WIDTH = 90
TRACKER_TABLE_ROW_HEIGHT = 30
_TRACKER_TABLE_MIN_SECTION = 24


def apply_tracker_column_surfaces(
    host: QWidget,
    *,
    soft_panes: Sequence[tuple[QWidget, str]] = (),
    content_panes: Sequence[tuple[QWidget, str]] = (),
    quiet_boxes: Iterable[Any] = (),
) -> None:
    """Paint flat panes and quiet GroupBoxes once (caller may theme-bind).

    Prefer putting every working column in `content_panes` (transparent).
    `soft_panes` remains for rare cases that still need a card fill.

    """
    _apply_column_surfaces(host, soft_panes=soft_panes, content_panes=content_panes)
    for box in quiet_boxes:
        quiet_group_box(box)


def compact_tracker_list(view: QListView) -> None:
    """Apply compact Fluent list chrome used by tracker secondary panes."""
    view.setUniformItemSizes(True)
    view.setSpacing(0)
    view.setIconSize(QSize(ICON_SIZE, ICON_SIZE))
    view.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
    view.setVerticalScrollMode(QAbstractItemView.ScrollMode.ScrollPerPixel)
    view.setTextElideMode(Qt.TextElideMode.ElideRight)
    view.setSelectionRectVisible(False)
    view.setMouseTracking(True)
    view.setWordWrap(False)
    style_fluent_item_view(view)


def compact_tracker_table(
    table: QTableView,
    *,
    row_height: int = TRACKER_TABLE_ROW_HEIGHT,
    fit_icons: bool = False,
    fluent: bool = False,
) -> None:
    """Apply compact row metrics used by tracker tables.

    Args:

    - `table` (`QTableView`): Table to polish.
    - `row_height` (`int`): Default row height. Defaults to `TRACKER_TABLE_ROW_HEIGHT`.
    - `fit_icons` (`bool`): Grow rows when the icon size exceeds `row_height`.
    - `fluent` (`bool`): Re-apply Fluent table ink after the row metrics.

    """
    vertical = table.verticalHeader()
    effective_height = row_height
    min_section = _TRACKER_TABLE_MIN_SECTION
    if fit_icons:
        icon_h = table.iconSize().height()
        if icon_h > 0:
            effective_height = max(row_height, icon_h + 8)
        if icon_h > row_height:
            min_section = effective_height
    vertical.setMinimumSectionSize(min_section)
    vertical.setDefaultSectionSize(effective_height)
    table.setWordWrap(False)
    table.setTextElideMode(Qt.TextElideMode.ElideRight)
    if fluent:
        style_fluent_table(table)


def install_tracker_column_chrome(
    host: QWidget,
    *,
    soft_panes: Sequence[tuple[QWidget, str]] = (),
    content_panes: Sequence[tuple[QWidget, str]] = (),
    quiet_boxes: Iterable[Any] = (),
    splitters: Sequence[Any] = (),
    theme_flag: str = "_tracker_column_chrome_theme_bound",
) -> None:
    """Apply flat column panes and quiet GroupBoxes; rebind on theme change.

    Args:

    - `host` (`QWidget`): Window that owns the panes (theme bind target).
    - `soft_panes` (`Sequence[tuple[QWidget, str]]`): Optional card-fill panes.
      Prefer empty; use `content_panes` for flat columns.
    - `content_panes` (`Sequence[tuple[QWidget, str]]`): Flat transparent columns.
    - `quiet_boxes` (`Iterable[Any]`): `QGroupBox` widgets that should lose the
      Fluent title underline. Defaults to empty.
    - `splitters` (`Sequence[Any]`): Splitters that should show a light idle
      hairline while keeping the normal grip width.
    - `theme_flag` (`str`): Attribute name used to bind theme once per host.

    """

    def refresh() -> None:
        apply_tracker_column_surfaces(
            host,
            soft_panes=soft_panes,
            content_panes=content_panes,
            quiet_boxes=quiet_boxes,
        )
        show_splitter_hairlines(splitters)

    refresh()
    if not getattr(host, theme_flag, False):
        bind_theme(host, refresh)
        setattr(host, theme_flag, True)


def polish_left_field_labels(host: Any, pairs: Sequence[tuple[str, str]]) -> None:
    """Put muted fixed-width captions to the left of form fields.

    Args:

    - `host` (`Any`): Window owning the labels.
    - `pairs` (`Sequence[tuple[str, str]]`): `(attribute_name, caption)` rows.

    """
    for name, text in pairs:
        label = getattr(host, name, None)
        if not isinstance(label, QLabel):
            continue
        label.setText(text)
        label.setStyleSheet(muted_caption_qss())
        label.setMinimumWidth(FIELD_LABEL_WIDTH)
        label.setFixedWidth(FIELD_LABEL_WIDTH)
        label.setAlignment(Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter)


def quiet_group_box(group: Any, *, untitled: bool = False) -> None:
    """Remove the Fluent GroupBox bottom hairline from a titled section."""
    name = group.objectName() or "groupBox"
    margin_top = "0px" if untitled else "1.2em"
    padding_top = f"{SPACE_XS}px" if untitled else "2px"
    title_rule = (
        f"QGroupBox#{name}::title {{ height: 0px; width: 0px; padding: 0px; margin: 0px; }}" if untitled else ""
    )
    group.setStyleSheet(
        f"""
        QGroupBox#{name} {{
            background: transparent;
            border: none;
            margin-top: {margin_top};
            padding-top: {padding_top};
            padding-bottom: 4px;
            border-radius: 0px;
        }}
        {title_rule}
        """,
    )


def show_splitter_hairlines(splitters: Sequence[Any]) -> None:
    """Show a thin idle splitter line; grip width stays Fluent `SPACE_S`.

    Only sets the property when needed. Paint reads it on the next natural
    repaint — do not force handle updates from theme refresh paths.

    """
    for splitter in splitters:
        if splitter is None:
            continue
        if splitter.property("_hskQuietSplitter") is False:
            continue
        splitter.setProperty("_hskQuietSplitter", False)  # noqa: FBT003


def soft_panel_css(host: QWidget) -> str:
    """Return the soft card fill for rare panes that still need a raised column."""
    palette = palette_for(host)
    return css(mix(palette.window_bg, palette.card_bg))


def tracker_caption_qss() -> str:
    """Return muted tracker caption QSS with the shared top padding."""
    return muted_caption_qss(extra=" padding-top: 2px;")


def _apply_column_surfaces(
    host: QWidget,
    *,
    soft_panes: Sequence[tuple[QWidget, str]],
    content_panes: Sequence[tuple[QWidget, str]],
) -> None:
    panel = soft_panel_css(host)
    for widget, name in soft_panes:
        widget.setObjectName(name)
        if isinstance(widget, QFrame):
            widget.setFrameShape(QFrame.Shape.NoFrame)
        widget.setAutoFillBackground(False)
        kind = "QFrame" if isinstance(widget, QFrame) else "QWidget"
        widget.setStyleSheet(f"{kind}#{name} {{ background: {panel}; border: none; }}")
    for widget, name in content_panes:
        widget.setObjectName(name)
        if isinstance(widget, QFrame):
            widget.setFrameShape(QFrame.Shape.NoFrame)
        widget.setAutoFillBackground(False)
        kind = "QFrame" if isinstance(widget, QFrame) else "QWidget"
        widget.setStyleSheet(f"{kind}#{name} {{ background: transparent; border: none; }}")
