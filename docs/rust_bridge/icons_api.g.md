---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `icons_api.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `bootstrap`](#-function-bootstrap)
- [🔧 Function `delete_families`](#-function-delete_families)
- [🔧 Function `launch_python_window`](#-function-launch_python_window)
- [🔧 Function `manage_pinned_folders`](#-function-manage_pinned_folders)
- [🔧 Function `open_default`](#-function-open_default)
- [🔧 Function `open_folder`](#-function-open_folder)
- [🔧 Function `open_illustrator`](#-function-open_illustrator)
- [🔧 Function `pick_and_open_folder`](#-function-pick_and_open_folder)
- [🔧 Function `pin_current_folder`](#-function-pin_current_folder)
- [🔧 Function `refresh`](#-function-refresh)
- [🔧 Function `remember_selection`](#-function-remember_selection)
- [🔧 Function `reveal_path`](#-function-reveal_path)
- [🔧 Function `set_ui_prefs`](#-function-set_ui_prefs)
- [🔧 Function `snapshot`](#-function-snapshot)
- [🔧 Function `toggle_favorites`](#-function-toggle_favorites)
- [🔧 Function `unpin_current_folder`](#-function-unpin_current_folder)

</details>

## 🔧 Function `bootstrap`

```python
def bootstrap() -> dict[str, Any]
```

Open the configured / last icons folder and return a full snapshot.

<details>
<summary>Code:</summary>

```python
def bootstrap() -> dict[str, Any]:
    path = _resolve_startup_folder()
    if path is None:
        return _empty_snapshot(message="No icons folder configured. Use Open folder…")
    return open_folder(str(path))
```

</details>

## 🔧 Function `delete_families`

```python
def delete_families(family_ids: list[str]) -> dict[str, Any]
```

Delete icon families from disk and refresh the catalog.

<details>
<summary>Code:</summary>

```python
def delete_families(family_ids: list[str]) -> dict[str, Any]:
    from harrix_swiss_knife.apps.icons.catalog import delete_icon_family  # noqa: PLC0415

    catalog = _require_catalog()
    by_id = {icon.id: icon for icon in catalog.icons}
    for family_id in family_ids:
        family = by_id.get(family_id)
        if family is None:
            continue
        delete_icon_family(family, catalog.repo_root, kind=catalog.kind)
    return open_folder(str(catalog.repo_root))
```

</details>

## 🔧 Function `launch_python_window`

```python
def launch_python_window() -> dict[str, Any]
```

Open the classic Qt Vector Icons window (full feature surface).

<details>
<summary>Code:</summary>

```python
def launch_python_window() -> dict[str, Any]:
    from harrix_swiss_knife.actions.apps.icons import OnIcons  # noqa: PLC0415

    OnIcons()()
    return {"ok": True}
```

</details>

## 🔧 Function `manage_pinned_folders`

```python
def manage_pinned_folders() -> dict[str, Any]
```

Open the Manage pinned folders dialog and return an updated snapshot.

<details>
<summary>Code:</summary>

```python
def manage_pinned_folders() -> dict[str, Any]:
    from harrix_swiss_knife.apps.icons.pinned_folders_dialog import (  # noqa: PLC0415
        ManagePinnedFoldersDialog,
    )

    dialog = ManagePinnedFoldersDialog()
    dialog.exec()
    if _catalog is not None:
        return _snapshot(_catalog)
    return bootstrap()
```

</details>

## 🔧 Function `open_default`

```python
def open_default(path: str) -> dict[str, Any]
```

Open `path` with the OS default application.

<details>
<summary>Code:</summary>

```python
def open_default(path: str) -> dict[str, Any]:
    target = Path(path).expanduser().resolve()
    if not target.is_file():
        msg = f"File not found: {target}"
        raise FileNotFoundError(msg)
    if sys.platform == "win32":
        os.startfile(str(target))  # noqa: S606
    elif sys.platform == "darwin":
        subprocess.Popen(["open", str(target)])  # noqa: S607
    else:
        subprocess.Popen(["xdg-open", str(target)])  # noqa: S607
    return {"ok": True, "path": str(target)}
```

</details>

## 🔧 Function `open_folder`

```python
def open_folder(path: str) -> dict[str, Any]
```

Load `path` as a note or flat icons library.

<details>
<summary>Code:</summary>

```python
def open_folder(path: str) -> dict[str, Any]:
    global _catalog  # noqa: PLW0603
    root = Path(path).expanduser().resolve()
    if not root.is_dir():
        msg = f"Not a folder: {root}"
        raise FileNotFoundError(msg)
    catalog = open_icons_folder(root)
    _catalog = catalog
    save_last_folder(root)
    remember_recent_folder(root)
    return _snapshot(catalog)
```

</details>

## 🔧 Function `open_illustrator`

```python
def open_illustrator(path: str) -> dict[str, Any]
```

Open the source master for an icon in Adobe Illustrator when configured.

<details>
<summary>Code:</summary>

```python
def open_illustrator(path: str) -> dict[str, Any]:
    catalog = _require_catalog()
    config = h.load_config(get_config_path_str())
    app = str(config.get("path_vector_icons_source_app") or "").strip()
    if not app:
        msg = "Set path_vector_icons_source_app in config.json"
        raise RuntimeError(msg)
    app_path = Path(app).expanduser()
    if not app_path.is_file():
        msg = f"Illustrator not found: {app_path}"
        raise FileNotFoundError(msg)
    svg = Path(path).expanduser().resolve()
    family = next(
        (
            item
            for item in catalog.icons
            if (item.featured_path(catalog.repo_root) == svg)
            or any(variant.absolute_path(catalog.repo_root, item.folder) == svg for variant in item.variants)
        ),
        None,
    )
    note_dir = catalog.repo_root
    if family is not None:
        note = family.note_path(catalog.repo_root)
        if note is not None:
            note_dir = note.parent
        elif family.folder:
            note_dir = catalog.repo_root.joinpath(*family.folder.split("/"))
    from harrix_swiss_knife.apps.icons.source_resolve import (  # noqa: PLC0415
        resolve_external_ai_root,
    )

    source = find_icon_source_file(
        family_id=family.id if family is not None else svg.stem,
        note_dir=note_dir,
        svg_path=svg if svg.is_file() else None,
        external_ai_root=resolve_external_ai_root(config.get("path_vector_icons_ai")),
    )
    target = source if source is not None and source.is_file() else svg
    subprocess.Popen([str(app_path), str(target)])
    return {"ok": True, "path": str(target)}
```

</details>

## 🔧 Function `pick_and_open_folder`

```python
def pick_and_open_folder() -> dict[str, Any]
```

Show a folder picker and open the chosen icons library.

<details>
<summary>Code:</summary>

```python
def pick_and_open_folder() -> dict[str, Any]:
    from PySide6.QtWidgets import QFileDialog  # noqa: PLC0415

    start = ""
    if _catalog is not None:
        start = str(_catalog.repo_root)
    elif (last := load_last_folder()) is not None:
        start = str(last)
    chosen = QFileDialog.getExistingDirectory(None, "Open icons folder", start)
    if not chosen:
        if _catalog is not None:
            return _snapshot(_catalog)
        return bootstrap()
    return open_folder(chosen)
```

</details>

## 🔧 Function `pin_current_folder`

```python
def pin_current_folder() -> dict[str, Any]
```

Pin the currently open library and return an updated snapshot.

<details>
<summary>Code:</summary>

```python
def pin_current_folder() -> dict[str, Any]:
    catalog = _require_catalog()
    pin_folder(catalog.repo_root)
    return _snapshot(catalog)
```

</details>

## 🔧 Function `refresh`

```python
def refresh() -> dict[str, Any]
```

Reload the current library from disk.

<details>
<summary>Code:</summary>

```python
def refresh() -> dict[str, Any]:
    catalog = _require_catalog()
    return open_folder(str(catalog.repo_root))
```

</details>

## 🔧 Function `remember_selection`

```python
def remember_selection(family_ids: list[str]) -> dict[str, Any]
```

Persist last selected icon for the current library.

<details>
<summary>Code:</summary>

```python
def remember_selection(family_ids: list[str]) -> dict[str, Any]:
    catalog = _require_catalog()
    if family_ids:
        save_last_icon(catalog.repo_root, family_ids[0])
    return {"ok": True}
```

</details>

## 🔧 Function `reveal_path`

```python
def reveal_path(path: str) -> dict[str, Any]
```

Reveal `path` in the system file manager.

<details>
<summary>Code:</summary>

```python
def reveal_path(path: str) -> dict[str, Any]:
    target = Path(path).expanduser().resolve()
    if sys.platform == "win32":
        if target.is_file():
            subprocess.Popen(["explorer", "/select,", str(target)])  # noqa: S607
        else:
            subprocess.Popen(["explorer", str(target)])  # noqa: S607
    elif sys.platform == "darwin":
        subprocess.Popen(["open", "-R" if target.is_file() else str(target), str(target)])  # noqa: S607
    else:
        folder = target if target.is_dir() else target.parent
        subprocess.Popen(["xdg-open", str(folder)])  # noqa: S607
    return {"ok": True, "path": str(target)}
```

</details>

## 🔧 Function `set_ui_prefs`

```python
def set_ui_prefs(params: dict[str, Any]) -> dict[str, Any]
```

Persist Vector Icons UI prefs and return an updated snapshot.

<details>
<summary>Code:</summary>

```python
def set_ui_prefs(params: dict[str, Any]) -> dict[str, Any]:
    catalog = _require_catalog()
    root = catalog.repo_root
    if "icon_size" in params:
        save_icon_size(clamp_icon_size(params.get("icon_size")), root)
    if "view_mode" in params:
        mode = str(params.get("view_mode") or "featured")
        save_variant_view_mode(mode)
    if "sort" in params:
        save_grid_sort_mode(str(params.get("sort") or "default"))
    if "sort_reverse" in params:
        save_grid_sort_reverse(enabled=bool(params.get("sort_reverse")))
    if "show_numbers" in params:
        save_show_numbers(enabled=bool(params.get("show_numbers")))
    return _snapshot(catalog)
```

</details>

## 🔧 Function `snapshot`

```python
def snapshot() -> dict[str, Any]
```

Return the current catalog snapshot without reloading from disk.

<details>
<summary>Code:</summary>

```python
def snapshot() -> dict[str, Any]:
    if _catalog is None:
        return bootstrap()
    return _snapshot(_catalog)
```

</details>

## 🔧 Function `toggle_favorites`

```python
def toggle_favorites(family_ids: list[str]) -> dict[str, Any]
```

Toggle favorites for the given family IDs in the current folder.

<details>
<summary>Code:</summary>

```python
def toggle_favorites(family_ids: list[str]) -> dict[str, Any]:
    catalog = _require_catalog()
    current = set(load_favorites(catalog.repo_root))
    add_ids = [fid for fid in family_ids if fid not in current]
    remove_ids = [fid for fid in family_ids if fid in current]
    if add_ids:
        add_favorites(catalog.repo_root, add_ids)
    if remove_ids:
        remove_favorites(catalog.repo_root, remove_ids)
    return _snapshot(catalog)
```

</details>

## 🔧 Function `unpin_current_folder`

```python
def unpin_current_folder() -> dict[str, Any]
```

Unpin the currently open library and return an updated snapshot.

<details>
<summary>Code:</summary>

```python
def unpin_current_folder() -> dict[str, Any]:
    catalog = _require_catalog()
    unpin_folder(catalog.repo_root)
    return _snapshot(catalog)
```

</details>
