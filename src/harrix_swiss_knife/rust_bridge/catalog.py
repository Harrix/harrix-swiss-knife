"""Serialize tray menu actions for the Rust Commands window."""

from __future__ import annotations

from pathlib import Path
from typing import TYPE_CHECKING, Any

from harrix_swiss_knife.action_added_at import added_at_for, format_added_at_date, load_action_added_at
from harrix_swiss_knife.action_identity import action_identity_parts
from harrix_swiss_knife.action_title import strip_md_inline_code_markers
from harrix_swiss_knife.actions.common.quick_launcher_registry import iter_menu_actions_with_category
from harrix_swiss_knife.cli_menu import CLI_MENU_SUFFIX, build_cli_copy_command
from harrix_swiss_knife.keyboard_layout_search import normalize_command_title
from harrix_swiss_knife.menu_structure import get_menu_structure
from harrix_swiss_knife.qt_action_icon import action_svg_path

if TYPE_CHECKING:
    from harrix_swiss_knife.actions.common.base import ActionBase

_MENU_SUBMENU_TUPLE_LEN = 3
_BOLD_TITLE_PREFIX = "★ "


def build_action_index() -> dict[str, type[ActionBase]]:
    """Map `On*` class name → class from the tray menu structure."""
    return {
        action_cls.__name__: action_cls for action_cls, _group in iter_menu_actions_with_category(get_menu_structure())
    }


def build_catalog() -> dict[str, Any]:
    """Return `{ "items": [ ... ] }` for `list_catalog` IPC."""
    added = load_action_added_at()
    group_icons = _group_icons()
    items: list[dict[str, Any]] = []
    for action_cls, group in iter_menu_actions_with_category(get_menu_structure()):
        if action_cls.__name__ == "OnExit":
            # Rust tray owns Exit.
            continue
        raw_title = str(getattr(action_cls, "title", "") or action_cls.__name__)
        plain = strip_md_inline_code_markers(raw_title)
        bold_title = bool(getattr(action_cls, "bold_title", False))
        cli_available = bool(getattr(action_cls, "cli_available", False))
        display = plain
        if bold_title:
            display = f"{_BOLD_TITLE_PREFIX}{display}"
        if cli_available:
            display = f"{display}{CLI_MENU_SUFFIX}"
        description = ""
        resolve = getattr(action_cls, "resolve_description", None)
        if callable(resolve):
            description = str(resolve() or "")
        icon = str(getattr(action_cls, "icon", "") or "")
        icon_svg = str(getattr(action_cls, "icon_svg", "") or "")
        svg_path = ""
        if icon_svg:
            resolved = action_svg_path(icon_svg)
            if resolved is not None:
                svg_path = str(Path(resolved))
        # Prefer colored SVG for Win32 tray bitmaps; emoji is the fallback glyph.
        tray_icon_path, tray_icon_emoji = _tray_icon_pair(svg_path=svg_path, emoji=icon)
        identity = action_identity_parts(action_cls)
        cli_hint = str(getattr(action_cls, "cli_hint", "") or "")
        cli_copy = build_cli_copy_command(cli_hint) if cli_available else ""
        stamp = added.get(action_cls.__name__, "")
        added_date = format_added_at_date(added_at_for(action_cls.__name__)) if stamp else ""
        items.append(
            {
                "id": action_cls.__name__,
                "title": display,
                "title_plain": plain,
                "description": description,
                "icon": icon,
                "icon_svg": svg_path,
                "tray_icon_path": tray_icon_path,
                "tray_icon_emoji": tray_icon_emoji,
                "group": group,
                "group_icon": group_icons.get(group, {}).get("emoji", ""),
                "group_icon_path": group_icons.get(group, {}).get("path", ""),
                "added_at": stamp,
                "added_date": added_date,
                "missing_added_at": not bool(stamp),
                "cli_available": cli_available,
                "cli_copy": cli_copy,
                "bold_title": bold_title,
                "identity_name": identity.name,
                "identity_class": identity.class_name,
                "identity_path": identity.path,
                "search_haystack": normalize_command_title(display),
                "quick_launcher": bool(getattr(action_cls, "quick_launcher", False)),
            }
        )
    return {"items": items}


def _assets_dir() -> Path:
    return Path(__file__).resolve().parents[1] / "assets"


def _group_icons() -> dict[str, dict[str, str]]:
    """Map submenu title → `{path, emoji}` for tray bitmaps."""
    icons: dict[str, dict[str, str]] = {}
    for element in get_menu_structure():
        if isinstance(element, tuple) and len(element) == _MENU_SUBMENU_TUPLE_LEN:
            title, icon, _items = element
            spec = str(icon or "").strip()
            path = _resolve_asset_svg(spec)
            if path is not None:
                icons[str(title)] = {"path": str(path), "emoji": ""}
            else:
                icons[str(title)] = {"path": "", "emoji": spec}
    return icons


def _resolve_asset_svg(spec: str) -> Path | None:
    """Resolve `py.svg` / Lucide-style names under `assets/` or `assets/actions/`."""
    raw = (spec or "").strip()
    if not raw:
        return None
    from_actions = action_svg_path(raw)
    if from_actions is not None:
        return from_actions
    name = raw if raw.casefold().endswith(".svg") else f"{raw}.svg"
    if Path(name).name != name or ".." in name:
        return None
    candidate = _assets_dir() / name
    return candidate if candidate.is_file() else None


def _tray_icon_pair(*, svg_path: str, emoji: str) -> tuple[str, str]:
    """Return `(abs_svg_path, emoji)` for Win32 tray bitmaps."""
    if svg_path:
        return svg_path, ""
    return "", (emoji or "").strip()
