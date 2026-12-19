---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `catalog.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `build_action_index`](#-function-build_action_index)
- [🔧 Function `build_catalog`](#-function-build_catalog)

</details>

## 🔧 Function `build_action_index`

```python
def build_action_index() -> dict[str, type[ActionBase]]
```

Map `On*` class name → class from the tray menu structure.

<details>
<summary>Code:</summary>

```python
def build_action_index() -> dict[str, type[ActionBase]]:
    return {
        action_cls.__name__: action_cls for action_cls, _group in iter_menu_actions_with_category(get_menu_structure())
    }
```

</details>

## 🔧 Function `build_catalog`

```python
def build_catalog() -> dict[str, Any]
```

Return `{ "items": [ ... ] }` for `list_catalog` IPC.

<details>
<summary>Code:</summary>

```python
def build_catalog() -> dict[str, Any]:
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
```

</details>
