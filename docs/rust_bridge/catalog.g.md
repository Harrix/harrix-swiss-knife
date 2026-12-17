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
                "group_icon": group_icons.get(group, ""),
                "added_at": added.get(action_cls.__name__, ""),
            }
        )
    return {"items": items}
```

</details>
