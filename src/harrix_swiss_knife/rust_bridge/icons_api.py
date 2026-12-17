"""Vector Icons session for the Rust GPUI shell (catalog + prefs over IPC)."""

from __future__ import annotations

import logging
import os
import subprocess
import sys
from pathlib import Path
from typing import Any

import harrix_pylib as h

from harrix_swiss_knife.apps.icons.catalog import IconCatalog, IconFamily, open_icons_folder
from harrix_swiss_knife.apps.icons.settings import (
    FAVORITES_CATEGORY,
    ICON_SIZE_DEFAULT,
    VARIANT_VIEW_MODE_KEY,
    add_favorites,
    clamp_icon_size,
    load_favorites,
    load_grid_sort_mode,
    load_grid_sort_reverse,
    load_icon_size,
    load_last_folder,
    load_pinned_folders,
    load_recent_folders,
    load_show_numbers,
    load_variant_view_mode,
    pin_folder,
    remember_recent_folder,
    remove_favorites,
    save_grid_sort_mode,
    save_grid_sort_reverse,
    save_icon_size,
    save_last_folder,
    save_last_icon,
    save_show_numbers,
    save_variant_view_mode,
    unpin_folder,
)
from harrix_swiss_knife.apps.icons.source_resolve import find_icon_source_file
from harrix_swiss_knife.apps.icons.variant_view import (
    VARIANT_VIEW_MODES,
    available_variant_view_modes,
    build_grid_entries,
)
from harrix_swiss_knife.paths import get_config_path_str

logger = logging.getLogger(__name__)

_catalog: IconCatalog | None = None


def bootstrap() -> dict[str, Any]:
    """Open the configured / last icons folder and return a full snapshot."""
    path = _resolve_startup_folder()
    if path is None:
        return _empty_snapshot(message="No icons folder configured. Use Open folder…")
    return open_folder(str(path))


def delete_families(family_ids: list[str]) -> dict[str, Any]:
    """Delete icon families from disk and refresh the catalog."""
    from harrix_swiss_knife.apps.icons.catalog import delete_icon_family  # noqa: PLC0415

    catalog = _require_catalog()
    by_id = {icon.id: icon for icon in catalog.icons}
    for family_id in family_ids:
        family = by_id.get(family_id)
        if family is None:
            continue
        delete_icon_family(family, catalog.repo_root, kind=catalog.kind)
    return open_folder(str(catalog.repo_root))


def launch_python_window() -> dict[str, Any]:
    """Open the classic Qt Vector Icons window (full feature surface)."""
    from harrix_swiss_knife.actions.apps.icons import OnIcons  # noqa: PLC0415

    OnIcons()()
    return {"ok": True}


def manage_pinned_folders() -> dict[str, Any]:
    """Open the Manage pinned folders dialog and return an updated snapshot."""
    from harrix_swiss_knife.apps.icons.pinned_folders_dialog import (  # noqa: PLC0415
        ManagePinnedFoldersDialog,
    )

    dialog = ManagePinnedFoldersDialog()
    dialog.exec()
    if _catalog is not None:
        return _snapshot(_catalog)
    return bootstrap()


def open_default(path: str) -> dict[str, Any]:
    """Open `path` with the OS default application."""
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


def open_folder(path: str) -> dict[str, Any]:
    """Load `path` as a note or flat icons library."""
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


def open_illustrator(path: str) -> dict[str, Any]:
    """Open the source master for an icon in Adobe Illustrator when configured."""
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


def pick_and_open_folder() -> dict[str, Any]:
    """Show a folder picker and open the chosen icons library."""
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


def pin_current_folder() -> dict[str, Any]:
    """Pin the currently open library and return an updated snapshot."""
    catalog = _require_catalog()
    pin_folder(catalog.repo_root)
    return _snapshot(catalog)


def refresh() -> dict[str, Any]:
    """Reload the current library from disk."""
    catalog = _require_catalog()
    return open_folder(str(catalog.repo_root))


def remember_selection(family_ids: list[str]) -> dict[str, Any]:
    """Persist last selected icon for the current library."""
    catalog = _require_catalog()
    if family_ids:
        save_last_icon(catalog.repo_root, family_ids[0])
    return {"ok": True}


def reveal_path(path: str) -> dict[str, Any]:
    """Reveal `path` in the system file manager."""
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


def set_ui_prefs(params: dict[str, Any]) -> dict[str, Any]:
    """Persist Vector Icons UI prefs and return an updated snapshot."""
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


def snapshot() -> dict[str, Any]:
    """Return the current catalog snapshot without reloading from disk."""
    if _catalog is None:
        return bootstrap()
    return _snapshot(_catalog)


def toggle_favorites(family_ids: list[str]) -> dict[str, Any]:
    """Toggle favorites for the given family IDs in the current folder."""
    catalog = _require_catalog()
    current = set(load_favorites(catalog.repo_root))
    add_ids = [fid for fid in family_ids if fid not in current]
    remove_ids = [fid for fid in family_ids if fid in current]
    if add_ids:
        add_favorites(catalog.repo_root, add_ids)
    if remove_ids:
        remove_favorites(catalog.repo_root, remove_ids)
    return _snapshot(catalog)


def unpin_current_folder() -> dict[str, Any]:
    """Unpin the currently open library and return an updated snapshot."""
    catalog = _require_catalog()
    unpin_folder(catalog.repo_root)
    return _snapshot(catalog)


def _empty_snapshot(*, message: str) -> dict[str, Any]:
    return {
        "root": "",
        "kind": "flat",
        "message": message,
        "icon_size": ICON_SIZE_DEFAULT,
        "view_mode": "featured",
        "sort": "default",
        "sort_reverse": False,
        "show_numbers": False,
        "categories": [],
        "folders": [],
        "favorites": [],
        "pinned": [str(p) for p in load_pinned_folders()],
        "recent": [str(p) for p in load_recent_folders()],
        "root_pinned": False,
        "view_modes": [{"id": mid, "label": label} for mid, label in VARIANT_VIEW_MODES],
        "families": [],
        "grid": [],
    }


def _family_payload(family: IconFamily, root: Path) -> dict[str, Any]:
    featured = family.featured_path(root)
    return {
        "id": family.id,
        "title": family.title,
        "categories": list(family.categories),
        "tags": list(family.tags),
        "folder": family.folder,
        "date": family.date,
        "license": family.license,
        "license_url": family.license_url,
        "trademark": family.trademark,
        "featured_path": str(featured) if featured is not None else "",
        "note_path": str(note) if (note := family.note_path(root)) is not None else "",
        "variants": [
            {
                "file": variant.file,
                "name": variant.name,
                "path": str(variant.absolute_path(root, family.folder)),
            }
            for variant in family.variants
        ],
    }


def _require_catalog() -> IconCatalog:
    if _catalog is None:
        snap = bootstrap()
        if _catalog is None:
            msg = str(snap.get("message") or "No icons folder open")
            raise RuntimeError(msg)
    return _catalog


def _resolve_startup_folder() -> Path | None:
    last = load_last_folder()
    if last is not None and last.is_dir():
        return last
    config = h.load_config(get_config_path_str())
    raw = str(config.get("path_vector_icons") or "").strip()
    if raw:
        path = Path(raw).expanduser()
        if path.is_dir():
            return path.resolve()
    for pinned in load_pinned_folders():
        if pinned.is_dir():
            return pinned.resolve()
    return None


def _snapshot(catalog: IconCatalog) -> dict[str, Any]:
    root = catalog.repo_root
    view_mode = load_variant_view_mode()
    if view_mode not in {mid for mid, _ in VARIANT_VIEW_MODES}:
        view_mode = "featured"
    favorites = load_favorites(root)
    families_payload = [_family_payload(icon, root) for icon in catalog.icons]
    grid_entries = build_grid_entries(catalog.icons, repo_root=root, mode=view_mode)
    modes = available_variant_view_modes(catalog.icons)
    pinned = load_pinned_folders()
    root_key = str(root)
    return {
        "root": root_key,
        "kind": catalog.kind,
        "message": "",
        "icon_size": load_icon_size(root),
        "view_mode": view_mode,
        "sort": load_grid_sort_mode(),
        "sort_reverse": load_grid_sort_reverse(),
        "show_numbers": load_show_numbers(),
        "categories": catalog.categories(),
        "folders": catalog.folder_prefixes(),
        "favorites": favorites,
        "favorites_label": FAVORITES_CATEGORY,
        "pinned": [str(p) for p in pinned],
        "recent": [str(p) for p in load_recent_folders()],
        "root_pinned": any(str(p.resolve()) == root_key for p in pinned),
        "view_modes": [
            {"id": mid, "label": label} for mid, label in VARIANT_VIEW_MODES if mid in modes or mid == "featured"
        ],
        "families": families_payload,
        "grid": [
            {
                "family_id": entry.family.id,
                "path": str(entry.svg_path),
                "is_fallback": entry.is_fallback,
            }
            for entry in grid_entries
            if entry.svg_path.is_file()
        ],
        "config_key_view_mode": VARIANT_VIEW_MODE_KEY,
    }
