"""Serialize tray menu actions for the Rust Commands window."""

from __future__ import annotations

from pathlib import Path
from typing import TYPE_CHECKING, Any

from harrix_swiss_knife.action_added_at import load_action_added_at
from harrix_swiss_knife.action_title import strip_md_inline_code_markers
from harrix_swiss_knife.actions.common.quick_launcher_registry import iter_menu_actions_with_category
from harrix_swiss_knife.menu_structure import get_menu_structure
from harrix_swiss_knife.qt_action_icon import action_svg_path

if TYPE_CHECKING:
    from harrix_swiss_knife.actions.common.base import ActionBase


def build_action_index() -> dict[str, type[ActionBase]]:
    """Map `On*` class name → class from the tray menu structure."""
    return {
        action_cls.__name__: action_cls for action_cls, _group in iter_menu_actions_with_category(get_menu_structure())
    }


def build_catalog() -> dict[str, Any]:
    """Return `{ "items": [ ... ] }` for `list_catalog` IPC."""
    added = load_action_added_at()
    items: list[dict[str, Any]] = []
    for action_cls, group in iter_menu_actions_with_category(get_menu_structure()):
        if action_cls.__name__ == "OnExit":
            # Rust tray owns Quit.
            continue
        title = strip_md_inline_code_markers(str(getattr(action_cls, "title", "") or action_cls.__name__))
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
        items.append(
            {
                "id": action_cls.__name__,
                "title": title,
                "description": description,
                "icon": icon,
                "icon_svg": svg_path,
                "group": group,
                "added_at": added.get(action_cls.__name__, ""),
            }
        )
    return {"items": items}
