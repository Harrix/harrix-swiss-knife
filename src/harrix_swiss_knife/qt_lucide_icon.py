"""Qt helper for Lucide stroke SVG icons.

UI chrome loads icons by Lucide ID (`save`, `trash`, …) from `assets/lucide/`.
`currentColor` is replaced with a CodeStyle semantic color (or an explicit
`color=` override). Action tray emojis and user-content emojis stay in
`qt_emoji_icon`.

Browse names at https://lucide.dev/icons. Refresh SVGs with
`python src/harrix_swiss_knife/assets/sync_lucide_icons.py`.

"""

from __future__ import annotations

import logging
import re
from pathlib import Path
from typing import TYPE_CHECKING

from PySide6.QtCore import QByteArray, QRectF, QSize, Qt
from PySide6.QtGui import (
    QAction,
    QColor,
    QCursor,
    QGuiApplication,
    QIcon,
    QPainter,
    QPixmap,
)
from PySide6.QtSvg import QSvgRenderer
from PySide6.QtWidgets import (
    QAbstractButton,
    QBoxLayout,
    QDialogButtonBox,
    QLabel,
    QLayoutItem,
    QLineEdit,
    QMenu,
    QMenuBar,
    QProxyStyle,
    QPushButton,
    QStyle,
    QStyleOption,
    QToolButton,
    QWidget,
)

from harrix_swiss_knife.apps.common.ui_chrome import (
    BRAND_INK,
    BUTTON_ON_DARK_FG,
    button_danger_qss,
    button_idle_qss,
    button_lucide_color_from_stylesheet,
    button_primary_qss,
)
from harrix_swiss_knife.qt_emoji_icon import split_leading_emoji

if TYPE_CHECKING:
    from collections.abc import Callable

logger = logging.getLogger(__name__)

# Lucide strokes are 2px on a 24px grid. Drawing them at 24 keeps the stroke
# on whole pixels; 18px makes a 1.5px stroke that looks soft, and menus then scale it again.
DEFAULT_LUCIDE_BUTTON_ICON_SIZE = 16
DEFAULT_LUCIDE_MENU_ICON_SIZE = 16

OK_BUTTON_ICON = "circle-check"
APPLY_BUTTON_ICON = "circle-check"
CANCEL_BUTTON_ICON = "x"
SAVE_BUTTON_ICON = "save"
CLOSE_BUTTON_ICON = "x"
COPY_BUTTON_ICON = "clipboard-copy"
CLEAR_BUTTON_ICON = "broom"
DELETE_BUTTON_ICON = "trash"
AI_BUTTON_ICON = "sparkles"

# Harrix CodeStyle vector palette (style__vector-images.md).
LUCIDE_COLOR_BLUE = "#3a78bc"
LUCIDE_COLOR_CYAN = "#79b1d1"
LUCIDE_COLOR_TURQUOISE = "#038387"
LUCIDE_COLOR_GREEN = "#4caf50"
LUCIDE_COLOR_GREEN_2 = "#35965f"
LUCIDE_COLOR_RED = "#cc584c"
LUCIDE_COLOR_ORANGE = "#ffa000"
LUCIDE_COLOR_YELLOW = "#eec646"
LUCIDE_COLOR_DARK = "#122a3a"
# Unmapped Lucide stroke on dark chrome (menus, idle buttons, lists).
LUCIDE_COLOR_LIGHT = "#e8eaed"
LUCIDE_COLOR_ON_FILLED = BUTTON_ON_DARK_FG

AI_BUTTON_ICON_COLOR = LUCIDE_COLOR_BLUE
# Affirmative dialog actions use brand primary (same as FluentPrimaryButton).
ACCEPT_BUTTON_STYLE = button_primary_qss()
DELETE_BUTTON_STYLE = button_danger_qss()
# Idle / cancel / copy — white outlined chrome, same metrics as solid fills.
CANCEL_BUTTON_STYLE = button_idle_qss()

# LTR footer order: dismissive → secondary actions → affirmative / destructive.
_DIALOG_DISMISSIVE_ROLES = frozenset(
    {
        QDialogButtonBox.ButtonRole.RejectRole,
        QDialogButtonBox.ButtonRole.NoRole,
    },
)
_DIALOG_AFFIRMATIVE_ROLES = frozenset(
    {
        QDialogButtonBox.ButtonRole.AcceptRole,
        QDialogButtonBox.ButtonRole.YesRole,
        QDialogButtonBox.ButtonRole.ApplyRole,
        QDialogButtonBox.ButtonRole.DestructiveRole,
    },
)
_MIN_DIALOG_BUTTONS_TO_REORDER = 2

_LUCIDE_NAME_PROP = "_harrix_lucide_name"
_LINE_EDIT_CLEAR_PROP = "_hskLucideClearAction"
_LINE_EDIT_CLEAR_ICON_SIZE = 14

# Semantic Lucide ID → CodeStyle hex (unlisted IDs use dark/light default by theme).
LUCIDE_ICON_COLORS: dict[str, str] = {
    "archive-restore": LUCIDE_COLOR_GREEN,
    "check": LUCIDE_COLOR_GREEN,
    "circle-check": LUCIDE_COLOR_GREEN,
    "download": LUCIDE_COLOR_GREEN,
    "plus": LUCIDE_COLOR_GREEN,
    "save": LUCIDE_COLOR_GREEN,
    "square-check": LUCIDE_COLOR_GREEN,
    "arrow-up-from-line": LUCIDE_COLOR_GREEN,
    "upload": LUCIDE_COLOR_GREEN,
    "ban": LUCIDE_COLOR_RED,
    "circle-x": LUCIDE_COLOR_RED,
    "trash": LUCIDE_COLOR_RED,
    "x": LUCIDE_COLOR_RED,
    "info": LUCIDE_COLOR_BLUE,
    "link": LUCIDE_COLOR_BLUE,
    "search": LUCIDE_COLOR_BLUE,
    "settings": LUCIDE_COLOR_BLUE,
    "sparkles": LUCIDE_COLOR_BLUE,
    "clipboard-copy": LUCIDE_COLOR_CYAN,
    "clipboard-list": LUCIDE_COLOR_CYAN,
    "clipboard-paste": LUCIDE_COLOR_CYAN,
    "copy": LUCIDE_COLOR_CYAN,
    "refresh-cw": LUCIDE_COLOR_TURQUOISE,
    "rotate-ccw": LUCIDE_COLOR_TURQUOISE,
    "rotate-cw": LUCIDE_COLOR_TURQUOISE,
    "undo-2": LUCIDE_COLOR_TURQUOISE,
    "broom": LUCIDE_COLOR_TURQUOISE,
    "eraser": LUCIDE_COLOR_TURQUOISE,
    "edit": LUCIDE_COLOR_ORANGE,
    "pencil": LUCIDE_COLOR_ORANGE,
    "scissors": LUCIDE_COLOR_ORANGE,
    "square-pen": LUCIDE_COLOR_ORANGE,
    "alert-triangle": LUCIDE_COLOR_YELLOW,
    "star": LUCIDE_COLOR_YELLOW,
    "trophy": LUCIDE_COLOR_YELLOW,
    # Food drink markers — brand ink, not warm orange (soft-blue chrome).
    "coffee": BRAND_INK,
    "cup-soda": BRAND_INK,
    "cooking-pot": BRAND_INK,
    "salad": BRAND_INK,
}

_ICON_NAME_RE = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
_CACHE: dict[tuple[str, int, str, float], QIcon] = {}
_LUCIDE_NAME_LIST: tuple[str, ...] | None = None

# Leading emoji on chrome labels → Lucide id. Content/action emojis are not listed.
CHROME_EMOJI_TO_LUCIDE: dict[str, str] = {
    "✅": "circle-check",
    "✔️": "check",
    "✔": "check",
    "❌": "x",
    "✖️": "x",
    "✖": "x",
    "💾": "save",
    "📋": "clipboard-list",
    "🗑️": "trash",
    "🗑": "trash",
    "➕": "plus",  # noqa: RUF001
    "✏️": "pencil",
    "✏": "pencil",
    "🤖": "sparkles",
    "🔄": "refresh-cw",
    "📁": "folder",
    "📂": "folder-open",
    "📷": "camera",
    "📸": "camera",
    "▶️": "play",
    "▶": "play",
    "⏸️": "pause",
    "⏸": "pause",
    "⏹️": "square-stop",
    "⏹": "square-stop",
    "🔊": "volume-2",
    "🔇": "volume-x",
    "⏮️": "skip-back",
    "⏭️": "skip-forward",
    "✂️": "scissors",
    "✂": "scissors",
    "↩️": "undo-2",
    "🔍": "search",
    "🔎": "search",
    "⭐": "star",
    "🧮": "calculator",
    "☑️": "square-check",
    "⬜": "square",
    "📥": "download",
    "🚀": "rocket",
    "🎙️": "mic",
    "🎤": "mic",
    "📝": "notebook-pen",
    "📊": "chart-column",
    "🥩": "beef",
    "🧈": "droplet",
    "🍞": "wheat",
    "💬": "message-square",
    "📅": "calendar",
    "📆": "calendar",
    "🗄": "archive",
    "🗄️": "archive",
    "🏃": "person-standing",
    "⚙️": "settings",
    "⚙": "settings",
    "🧹": "broom",
    "📤": "upload",
    "✨": "sparkles",
    "📄": "file",
    "🏋️": "dumbbell",
    "🕒": "clock",
    "⏱️": "timer",
    "⏺️": "circle-dot",
    "↺": "rotate-ccw",
    "↻": "rotate-cw",
    "➖": "minus",  # noqa: RUF001
    "🏷️": "tag",
    "🏷": "tag",
    "🍽️": "utensils",
    "🍽": "utensils",
    "🥗": "salad",
    "🍳": "cooking-pot",
    "⚖️": "scale",
    "⚖": "scale",
    "ℹ️": "info",  # noqa: RUF001
    "ℹ": "info",  # noqa: RUF001
    "📌": "pin",
    "🚧": "construction",
    "💎": "gem",
    "🎨": "palette",
    "🖼️": "images",
    "🖼": "images",
    "✍️": "square-pen",
    "✍": "square-pen",
    "🔀": "git-merge",
    "💱": "arrow-left-right",
    "💸": "banknote-arrow-down",
    "💰": "wallet",
    "🏆": "trophy",
    "👟": "footprints",
    "🙈": "eye-off",
    "👀": "eye",
    "♻": "archive-restore",
    "♻️": "archive-restore",
    "🗂️": "folders",
    "🗂": "folders",
    "🔤": "a-large-small",
    "🔢": "list-ordered",
    "🌐": "languages",
    "🖥️": "monitor",
    "🖥": "monitor",
    "🚪": "log-out",
    "☰": "menu",
    "⋯": "ellipsis",
    "…": "ellipsis",
    "⋮": "ellipsis-vertical",
    "🔗": "link",
    "🪟": "app-window",
    "👁️": "eye",
    "👁": "eye",
    "📐": "ruler",
    "🖱️": "mouse-pointer-2",
    "🖱": "mouse-pointer-2",
    "➡️": "arrow-right",
    "💧": "pipette",
    "⬅️": "arrow-left",
    "←": "arrow-left",
    "→": "arrow-right",
    "↕️": "arrow-down-up",
    "↕": "arrow-down-up",
    "🎯": "target",
    "🥤": "coffee",
    "📜": "scroll-text",
    "⚠️": "alert-triangle",
    "⚠": "alert-triangle",
}


class _MenuIconStyle(QProxyStyle):
    """Keep the application style and report a fixed small-icon size."""

    def __init__(self, icon_size: int) -> None:
        super().__init__()
        self._icon_size = icon_size

    def pixelMetric(  # noqa: N802
        self,
        metric: QStyle.PixelMetric,
        option: QStyleOption | None = None,
        widget: QWidget | None = None,
    ) -> int:
        """Return `icon_size` for menu icons and delegate every other metric."""
        if metric == QStyle.PixelMetric.PM_SmallIconSize:
            return self._icon_size
        return super().pixelMetric(metric, option, widget)


def add_lucide_action(
    menu: QMenu,
    label: str,
    name: str,
    *,
    icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE,
) -> QAction:
    """Add a menu action with a Lucide `QIcon` and plain `label` text."""
    action = menu.addAction(label)
    apply_lucide_action_icon(action, name, icon_size=icon_size)
    apply_menu_icon_size(menu, icon_size)
    return action


def apply_button_stylesheet(
    button: QAbstractButton,
    stylesheet: str,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> None:
    """Set button QSS and recolor the Lucide icon to match button text.

    Accent fills force a monochrome Lucide stroke from the stylesheet text
    color; ordinary gray / white idle chrome keeps semantic colors.

    """
    button.setStyleSheet(stylesheet)
    sync_button_icon_to_fill(button, icon_size=icon_size)


def apply_leading_chrome_button_icon(
    button: QAbstractButton,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> bool:
    """Move a leading chrome emoji from `button` text onto a Lucide `QIcon`.

    Returns `True` when a mapped emoji prefix was converted.

    """
    emoji, rest = split_leading_emoji(button.text())
    if not emoji:
        return False
    name = lucide_name_for_chrome_emoji(emoji)
    if name is None:
        logger.warning("No Lucide mapping for chrome emoji %r", emoji)
        return False
    if name == "clipboard-list" and rest.casefold().startswith("copy"):
        name = COPY_BUTTON_ICON
    color = AI_BUTTON_ICON_COLOR if _is_ai_chrome_emoji(emoji) else None
    apply_lucide_button_icon(button, name, icon_size=icon_size, color=color)
    button.setText(rest)
    sync_button_icon_to_fill(button, icon_size=icon_size)
    return True


def apply_leading_chrome_buttons(
    root: QWidget,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> None:
    """Convert leading chrome emoji prefixes on push and tool buttons under `root`."""
    for button in root.findChildren(QAbstractButton):
        if isinstance(button, (QPushButton, QToolButton)):
            apply_leading_chrome_button_icon(button, icon_size=icon_size)


def apply_leading_chrome_icon(
    action: QAction,
    *,
    icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE,
) -> bool:
    """Move a leading chrome emoji from `action` text onto a Lucide `QIcon`.

    Returns `True` when a mapped emoji prefix was converted.

    """
    emoji, rest = split_leading_emoji(action.text())
    if not emoji:
        return False
    name = lucide_name_for_chrome_emoji(emoji)
    if name is None:
        logger.warning("No Lucide mapping for chrome emoji %r", emoji)
        return False
    if name == "clipboard-list" and rest.casefold().startswith("copy"):
        name = COPY_BUTTON_ICON
    color = AI_BUTTON_ICON_COLOR if _is_ai_chrome_emoji(emoji) else None
    apply_lucide_action_icon(action, name, icon_size=icon_size, color=color)
    action.setText(rest)
    return True


def apply_leading_chrome_icons(
    menu: QMenu | QMenuBar,
    *,
    icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE,
) -> None:
    """Convert leading chrome emoji prefixes on `menu` actions into Lucide icons."""
    if isinstance(menu, QMenu):
        apply_menu_icon_size(menu, icon_size)
    for action in menu.actions():
        if action.isSeparator():
            continue
        apply_leading_chrome_icon(action, icon_size=icon_size)
        submenu = action.menu()
        if isinstance(submenu, QMenu):
            apply_leading_chrome_icons(submenu, icon_size=icon_size)


def apply_lucide_action_icon(
    action: QAction,
    name: str,
    *,
    icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE,
    color: QColor | str | None = None,
) -> None:
    """Set a Lucide icon on `action` without changing its text."""
    if name:
        action.setIcon(create_lucide_icon(name, icon_size, color=color))


def apply_lucide_button_icon(
    button: QAbstractButton,
    name: str,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
    color: QColor | str | None = None,
) -> None:
    """Set a Lucide icon on an existing button.

    When `color` is omitted, accent fills force a Lucide stroke matching the
    button text color; ordinary gray buttons keep semantic colors.

    """
    resolved = color
    if resolved is None:
        resolved = button_lucide_color_from_stylesheet(button.styleSheet())
    button.setIcon(create_lucide_icon(name, icon_size, color=resolved))
    button.setIconSize(QSize(icon_size, icon_size))
    button.setProperty(_LUCIDE_NAME_PROP, name)


def apply_lucide_dialog_buttons(
    buttons: QDialogButtonBox,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> None:
    """Set Lucide icons, brand-accent accept chrome, and Cancel→OK order.

    Order (LTR): Cancel / No / Close → Action / Copy → OK / Yes / Save / Apply /
    Delete. Affirmative fills use brand primary; Delete-like actions stay danger
    red; Cancel / No / Close / Copy use idle chrome.

    """
    for standard_button, name in (
        (QDialogButtonBox.StandardButton.Ok, OK_BUTTON_ICON),
        (QDialogButtonBox.StandardButton.Apply, APPLY_BUTTON_ICON),
        (QDialogButtonBox.StandardButton.Cancel, CANCEL_BUTTON_ICON),
        (QDialogButtonBox.StandardButton.Save, SAVE_BUTTON_ICON),
        (QDialogButtonBox.StandardButton.Close, CLOSE_BUTTON_ICON),
        (QDialogButtonBox.StandardButton.Yes, OK_BUTTON_ICON),
        (QDialogButtonBox.StandardButton.No, CANCEL_BUTTON_ICON),
        (QDialogButtonBox.StandardButton.Discard, DELETE_BUTTON_ICON),
    ):
        button = buttons.button(standard_button)
        if button is not None:
            apply_lucide_button_icon(button, name, icon_size=icon_size)
    for button in buttons.buttons():
        role = buttons.buttonRole(button)
        _ensure_dialog_button_icon(button, role, icon_size=icon_size)
        if role in (
            QDialogButtonBox.ButtonRole.AcceptRole,
            QDialogButtonBox.ButtonRole.ApplyRole,
            QDialogButtonBox.ButtonRole.YesRole,
        ):
            if is_delete_like_button_label(button.text()):
                style_delete_button(button, icon_size=icon_size)
            else:
                style_accept_button(button, icon_size=icon_size)
        elif role == QDialogButtonBox.ButtonRole.DestructiveRole or is_delete_like_button_label(button.text()):
            style_delete_button(button, icon_size=icon_size)
        else:
            style_cancel_button(button, icon_size=icon_size)
    # Style changes can rebuild the platform layout — order last.
    order_dialog_button_box(buttons)


def apply_menu_icon_size(menu: QMenu, icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE) -> None:
    """Draw menu icons at `icon_size` instead of the smaller Windows metric."""
    if menu.property("_harrix_menu_icon_size") == icon_size:
        return
    style = _MenuIconStyle(icon_size)
    style.setParent(menu)
    menu.setStyle(style)
    menu.setProperty("_harrix_menu_icon_size", icon_size)


def clear_lucide_icon_caches() -> None:
    """Drop painted-icon and name-list caches after refreshing SVG assets."""
    global _LUCIDE_NAME_LIST  # noqa: PLW0603
    _CACHE.clear()
    _LUCIDE_NAME_LIST = None


def create_ai_lucide_icon(size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE) -> QIcon:
    """Create the shared AI chrome icon (`sparkles` in `#3a78bc`)."""
    return create_lucide_icon(AI_BUTTON_ICON, size, color=AI_BUTTON_ICON_COLOR)


def create_lucide_icon(
    name: str,
    size: int = 64,
    *,
    color: QColor | str | None = None,
    device_pixel_ratio: float | None = None,
) -> QIcon:
    """Create a square `QIcon` from a Lucide SVG ID.

    When `color` is omitted, uses the CodeStyle semantic color for `name`.
    Unknown names log a warning and return an empty icon.

    """
    ratio = device_pixel_ratio if device_pixel_ratio is not None else _lucide_device_pixel_ratio()
    if ratio <= 0:
        ratio = 1.0
    paint_color = QColor(color) if color is not None else QColor(lucide_color_for(name))
    cache_key = (name, size, paint_color.name(QColor.NameFormat.HexArgb), ratio)
    cached = _CACHE.get(cache_key)
    if cached is not None:
        return cached

    svg_bytes = _lucide_svg_bytes(name, paint_color)
    if svg_bytes is None:
        return QIcon()
    icon = _qicon_from_svg_bytes(svg_bytes, size, ratio, label=name)
    if icon.isNull():
        return icon
    _CACHE[cache_key] = icon
    return icon


def install_line_edit_clear_button(
    line_edit: QLineEdit,
    *,
    icon_size: int = _LINE_EDIT_CLEAR_ICON_SIZE,
    clear_tooltip: str = "Clear",
    on_clear: Callable[[], None] | None = None,
) -> QAction:
    """Install the shared Lucide clear (red `x`) for ordinary text fields.

    Replaces Qt's stock clear button. The action is trailing and visible only
    while the field has text. Calling this twice on the same field reuses the
    existing action. Prefer this (or `FluentLineEdit`) over
    `setClearButtonEnabled(True)`.

    Args:

    - `line_edit` (`QLineEdit`): Target field.
    - `icon_size` (`int`): Lucide paint size. Defaults to `14`.
    - `clear_tooltip` (`str`): Tooltip on the clear action. Defaults to `Clear`.
    - `on_clear` (`Callable[[], None] | None`): Optional clear handler instead of
      `line_edit.clear`.

    Returns:

    - `QAction`: The clear action (already wired).

    """
    existing = line_edit.property(_LINE_EDIT_CLEAR_PROP)
    if isinstance(existing, QAction):
        return existing

    line_edit.setClearButtonEnabled(False)
    clear_action = QAction(create_lucide_icon("x", icon_size), "", line_edit)
    clear_action.setToolTip(clear_tooltip)
    clear_action.triggered.connect(on_clear if on_clear is not None else line_edit.clear)
    # addAction always shows the side button; set visibility only after that.
    line_edit.addAction(clear_action, QLineEdit.ActionPosition.TrailingPosition)

    def _sync_clear_visibility(text: str = "") -> None:
        visible = bool(text)
        clear_action.setVisible(visible)
        # addAction always shows the side button; QAction visibility alone can miss
        # that QToolButton. Skip the line edit itself in associatedObjects().
        for obj in clear_action.associatedObjects():
            if isinstance(obj, QAbstractButton):
                obj.setVisible(visible)

    _sync_clear_visibility(line_edit.text())
    line_edit.textChanged.connect(_sync_clear_visibility)
    line_edit.setProperty(_LINE_EDIT_CLEAR_PROP, clear_action)
    return clear_action


def install_line_edit_search_chrome(
    line_edit: QLineEdit,
    *,
    leading_icon: str = "search",
    icon_size: int = _LINE_EDIT_CLEAR_ICON_SIZE,
    clear_tooltip: str = "Clear",
    on_clear: Callable[[], None] | None = None,
) -> QAction:
    """Put a leading Lucide glyph inside `line_edit` and the shared clear button.

    The leading action is decorative. The clear action comes from
    `install_line_edit_clear_button` (red `x`, only while non-empty).

    Args:

    - `line_edit` (`QLineEdit`): Target field.
    - `leading_icon` (`str`): Lucide ID for the leading glyph. Defaults to `search`.
    - `icon_size` (`int`): Lucide paint size for both glyphs. Defaults to `14`.
    - `clear_tooltip` (`str`): Tooltip on the clear action. Defaults to `Clear`.
    - `on_clear` (`Callable[[], None] | None`): Optional clear handler instead of
      `line_edit.clear`.

    Returns:

    - `QAction`: The clear action (already wired).

    """
    line_edit.setClearButtonEnabled(False)

    leading_action = QAction(line_edit)
    leading_action.setIcon(create_lucide_icon(leading_icon, icon_size))
    # Decorative leading glyph — do not steal clicks from the field.
    leading_action.setEnabled(False)
    line_edit.addAction(leading_action, QLineEdit.ActionPosition.LeadingPosition)

    return install_line_edit_clear_button(
        line_edit,
        icon_size=icon_size,
        clear_tooltip=clear_tooltip,
        on_clear=on_clear,
    )


def is_clear_like_button_label(label: str) -> bool:
    """Return whether `label` is a Clear action (filter/input/list clear)."""
    folded = label.casefold().strip()
    if folded == "clear":
        return True
    return folded.startswith("clear ")


def is_delete_like_button_label(label: str) -> bool:
    """Return whether `label` is a Delete / Remove / Discard action."""
    folded = label.casefold().strip()
    if folded in {"delete", "remove", "discard"}:
        return True
    if folded.startswith(("delete ", "remove ", "discard ")):
        return True
    return is_clear_like_button_label(label)


def list_lucide_icon_names() -> tuple[str, ...]:
    """Return sorted Lucide IDs available under `assets/lucide` (cached)."""
    global _LUCIDE_NAME_LIST  # noqa: PLW0603
    if _LUCIDE_NAME_LIST is not None:
        return _LUCIDE_NAME_LIST
    names = sorted(path.stem for path in _lucide_dir().glob("*.svg") if _ICON_NAME_RE.fullmatch(path.stem))
    _LUCIDE_NAME_LIST = tuple(names)
    return _LUCIDE_NAME_LIST


def lucide_color_for(name: str) -> str:
    """Return the CodeStyle hex color for Lucide ID `name`.

    Unlisted IDs use `LUCIDE_COLOR_DARK` on light chrome and `LUCIDE_COLOR_LIGHT`
    on Fluent dark chrome so menu and button icons stay visible. Dark turquoise
    accents lift to cyan on the same chrome.

    """
    mapped = LUCIDE_ICON_COLORS.get(name)
    dark = _fluent_is_dark()
    if mapped is None:
        return neutral_lucide_color()
    if dark and mapped == LUCIDE_COLOR_TURQUOISE:
        return LUCIDE_COLOR_CYAN
    return mapped


def lucide_name_for_chrome_emoji(emoji: str) -> str | None:
    """Return the Lucide ID for a chrome emoji, or `None` when unmapped."""
    if emoji in CHROME_EMOJI_TO_LUCIDE:
        return CHROME_EMOJI_TO_LUCIDE[emoji]
    stripped = emoji.replace("\ufe0f", "").replace("\u200d", "")
    return CHROME_EMOJI_TO_LUCIDE.get(stripped)


def lucide_svg_path(name: str) -> Path | None:
    """Return the SVG path for `name`, or `None` when the ID is invalid or missing."""
    if not _ICON_NAME_RE.fullmatch(name):
        return None
    path = _lucide_dir() / f"{name}.svg"
    if not path.is_file():
        return None
    return path


def make_ai_lucide_push_button(
    label: str,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
    parent: QWidget | None = None,
) -> QPushButton:
    """Create a push button with the shared AI `sparkles` icon."""
    return make_lucide_push_button(
        label,
        AI_BUTTON_ICON,
        icon_size=icon_size,
        color=AI_BUTTON_ICON_COLOR,
        parent=parent,
    )


def make_lucide_push_button(
    label: str,
    name: str,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
    color: QColor | str | None = None,
    parent: QWidget | None = None,
) -> QPushButton:
    """Create a push button with a Lucide icon.

    Labels that are Delete / Clear / Remove / Discard (or start with those words)
    get the shared red chrome and a white icon on that fill. Other labels get the
    shared secondary chrome (same padding / min-height as solid fills). Clear
    labels use the broom icon when a trash ID was passed by mistake.

    """
    button = QPushButton(label, parent)
    icon_name = CLEAR_BUTTON_ICON if is_clear_like_button_label(label) and name in {"trash", "trash-2"} else name
    apply_lucide_button_icon(button, icon_name, icon_size=icon_size, color=color)
    if is_delete_like_button_label(label) or icon_name in {"trash", "trash-2"}:
        style_delete_button(button, icon_size=icon_size)
    else:
        style_cancel_button(button, icon_size=icon_size)
        if color is not None:
            apply_lucide_button_icon(button, icon_name, icon_size=icon_size, color=color)
    return button


def make_search_icon_label(
    *,
    icon_size: int = 14,
    box_size: int = 16,
    parent: QWidget | None = None,
) -> QLabel:
    """Return a Lucide search glyph for placing beside a search field.

    Prefer `install_line_edit_search_chrome` for new search fields.

    """
    label = QLabel(parent)
    label.setPixmap(create_lucide_icon("search", icon_size).pixmap(icon_size, icon_size))
    label.setFixedSize(box_size, box_size)
    label.setAlignment(Qt.AlignmentFlag.AlignCenter)
    return label


def neutral_lucide_color() -> str:
    """Return a chrome-neutral Lucide stroke for light or Fluent dark theme."""
    return LUCIDE_COLOR_LIGHT if _fluent_is_dark() else LUCIDE_COLOR_DARK


def order_dialog_button_box(buttons: QDialogButtonBox) -> None:
    """Force LTR footer order: dismissive → secondary → affirmative.

    Platform `QDialogButtonBox` layouts (especially Windows) often put OK left of
    Cancel. Reorder the existing layout widgets without `removeButton`, which
    would drop standard-button identity (`button(Ok)` → `None`).

    """
    layout = buttons.layout()
    if not isinstance(layout, QBoxLayout):
        return
    entries: list[tuple[QDialogButtonBox.ButtonRole, QAbstractButton]] = [
        (buttons.buttonRole(button), button) for button in buttons.buttons()
    ]
    if len(entries) < _MIN_DIALOG_BUTTONS_TO_REORDER:
        return

    def sort_key(entry: tuple[QDialogButtonBox.ButtonRole, QAbstractButton]) -> tuple[int, str]:
        role, button = entry
        if role in _DIALOG_DISMISSIVE_ROLES:
            group = 0
        elif role in _DIALOG_AFFIRMATIVE_ROLES:
            group = 2
        else:
            group = 1
        return group, button.text().casefold()

    ordered_buttons = [button for _, button in sorted(entries, key=sort_key)]
    current_buttons = [
        item.widget()
        for item in (layout.itemAt(index) for index in range(layout.count()))
        if item is not None and isinstance(item.widget(), QAbstractButton)
    ]
    if current_buttons == ordered_buttons:
        return

    spacers: list[QLayoutItem] = []
    while layout.count():
        item = layout.takeAt(0)
        if item is None:
            continue
        if item.widget() is None and item.spacerItem() is not None:
            spacers.append(item)
    for button in ordered_buttons:
        layout.addWidget(button)
    for spacer in spacers:
        layout.addItem(spacer)


def set_action_text_with_lucide_icon(
    action: QAction,
    text: str,
    name: str | None = None,
    *,
    icon_size: int = DEFAULT_LUCIDE_MENU_ICON_SIZE,
) -> None:
    """Set action text and a Lucide icon.

    When `name` is omitted, a leading chrome emoji on `text` is mapped to Lucide
    and stripped from the visible label.

    """
    action.setText(text)
    if name:
        apply_lucide_action_icon(action, name, icon_size=icon_size)
        return
    apply_leading_chrome_icon(action, icon_size=icon_size)


def style_accept_button(
    button: QAbstractButton,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> None:
    """Paint an accept action (OK / Apply / Save) with brand accent chrome."""
    apply_button_stylesheet(button, ACCEPT_BUTTON_STYLE, icon_size=icon_size)


def style_cancel_button(
    button: QAbstractButton,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> None:
    """Paint cancel / close / copy / idle actions with shared secondary chrome."""
    button.setStyleSheet(CANCEL_BUTTON_STYLE)
    name = button.property(_LUCIDE_NAME_PROP)
    if isinstance(name, str) and name.strip():
        apply_lucide_button_icon(button, name, icon_size=icon_size)


def style_delete_button(
    button: QAbstractButton,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> None:
    """Paint a delete/clear/remove action with the shared red chrome."""
    apply_button_stylesheet(button, DELETE_BUTTON_STYLE, icon_size=icon_size)


def sync_button_icon_to_fill(
    button: QAbstractButton,
    *,
    icon_size: int = DEFAULT_LUCIDE_BUTTON_ICON_SIZE,
) -> None:
    """Recolor the Lucide icon to match the button text on accent fills."""
    name = button.property(_LUCIDE_NAME_PROP)
    if not isinstance(name, str) or not name.strip():
        return
    apply_lucide_button_icon(button, name, icon_size=icon_size)


def _ensure_dialog_button_icon(
    button: QAbstractButton,
    role: QDialogButtonBox.ButtonRole,
    *,
    icon_size: int,
) -> None:
    """Assign a default Lucide ID when the button has none yet."""
    existing = button.property(_LUCIDE_NAME_PROP)
    if isinstance(existing, str) and existing.strip():
        return
    label = button.text()
    if role in _DIALOG_AFFIRMATIVE_ROLES and is_delete_like_button_label(label):
        apply_lucide_button_icon(button, DELETE_BUTTON_ICON, icon_size=icon_size)
        return
    if role in (
        QDialogButtonBox.ButtonRole.AcceptRole,
        QDialogButtonBox.ButtonRole.YesRole,
        QDialogButtonBox.ButtonRole.ApplyRole,
    ):
        if "save" in label.casefold():
            apply_lucide_button_icon(button, SAVE_BUTTON_ICON, icon_size=icon_size)
        else:
            apply_lucide_button_icon(button, OK_BUTTON_ICON, icon_size=icon_size)
        return
    if role == QDialogButtonBox.ButtonRole.DestructiveRole:
        apply_lucide_button_icon(button, DELETE_BUTTON_ICON, icon_size=icon_size)
        return
    if role in _DIALOG_DISMISSIVE_ROLES:
        apply_lucide_button_icon(button, CANCEL_BUTTON_ICON, icon_size=icon_size)
        return
    folded = label.casefold()
    if "copy" in folded:
        apply_lucide_button_icon(button, COPY_BUTTON_ICON, icon_size=icon_size)
        return
    if folded.startswith("skip") or " skip " in f" {folded} ":
        apply_lucide_button_icon(button, "skip-forward", icon_size=icon_size)
        return
    if is_clear_like_button_label(label):
        apply_lucide_button_icon(button, CLEAR_BUTTON_ICON, icon_size=icon_size)


def _fluent_is_dark() -> bool:
    """Return whether the app Fluent theme is dark (`False` when theme is unavailable)."""
    try:
        from harrix_swiss_knife.fluent.theme import FluentTheme  # noqa: PLC0415

        return FluentTheme.instance().is_dark()
    except Exception:
        return False


def _is_ai_chrome_emoji(emoji: str) -> bool:
    """Return whether `emoji` is the robot chrome mark used for AI actions."""
    return emoji.replace("\ufe0f", "").replace("\u200d", "") == "🤖"


def _lucide_device_pixel_ratio() -> float:
    app = QGuiApplication.instance()
    if isinstance(app, QGuiApplication):
        screen = QGuiApplication.screenAt(QCursor.pos()) or app.primaryScreen()
        if screen is not None:
            ratio = screen.devicePixelRatio()
            if ratio > 0:
                return max(2.0, float(ratio))
    return 2.0


def _lucide_dir() -> Path:
    return Path(__file__).resolve().parent / "assets" / "lucide"


def _lucide_svg_bytes(name: str, color: QColor) -> bytes | None:
    path = lucide_svg_path(name)
    if path is None:
        logger.warning("Unknown Lucide icon `%s`", name)
        return None
    hex_color = color.name(QColor.NameFormat.HexRgb)
    text = path.read_text(encoding="utf-8").replace("currentColor", hex_color)
    return text.encode("utf-8")


def _qicon_from_svg_bytes(svg_bytes: bytes, size: int, ratio: float, *, label: str) -> QIcon:
    physical = max(1, round(size * ratio))
    renderer = QSvgRenderer(QByteArray(svg_bytes))
    if not renderer.isValid():
        logger.warning("SVG for `%s` is invalid", label)
        return QIcon()
    pixmap = QPixmap(physical, physical)
    pixmap.fill(Qt.GlobalColor.transparent)
    painter = QPainter(pixmap)
    painter.setRenderHint(QPainter.RenderHint.Antialiasing, on=True)
    renderer.render(painter, QRectF(0.0, 0.0, float(physical), float(physical)))
    painter.end()
    pixmap.setDevicePixelRatio(ratio)
    icon = QIcon()
    icon.addPixmap(pixmap)
    return icon
