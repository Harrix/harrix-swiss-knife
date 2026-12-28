//! Native Vector Icons catalog — replaces the Python icons IPC session.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{json, Value};

use crate::icons_model::{meta_key, GridTile, IconFamily, IconVariant, IconsSnapshot, ViewMode};

const ICON_SIZE_DEFAULT: u32 = 160;
/// Sidebar category that lists favorite icons.
pub const FAVORITES: &str = "Favorites";
const VIEW_MODES: &[(&str, &str)] = &[
    ("featured", "Featured (default)"),
    ("color", "Color (all ordinary versions)"),
    ("white", "White"),
    ("black", "Black"),
    ("gray", "Gray"),
    ("line-8", "Line 8"),
    ("line-16", "Line 16"),
    ("line-32", "Line 32"),
    ("all", "All variants"),
];

/// Load the startup icons library and return a GPUI snapshot.
pub fn bootstrap(project_root: &Path) -> IconsSnapshot {
    match resolve_startup(project_root) {
        Some(path) => open_folder(project_root, &path)
            .unwrap_or_else(|err| empty_snapshot(project_root, &err.to_string())),
        None => empty_snapshot(project_root, "No icons folder configured. Use Open folder…"),
    }
}

/// Open `path` as a note or flat icons library.
pub fn open_folder(project_root: &Path, path: &Path) -> Result<IconsSnapshot> {
    let root = resolve_icons_root(path)?;
    drop_verbatim_folder_keys(project_root);
    remember_folder(project_root, &root);
    snapshot(project_root, &root)
}

/// Reload the currently remembered library.
pub fn refresh(project_root: &Path) -> Result<IconsSnapshot> {
    let root = last_folder(project_root).context("No icons folder open")?;
    snapshot(project_root, &root)
}

/// Persist one UI preference and return an updated snapshot.
pub fn set_pref(project_root: &Path, key: &str, value: Value) -> Result<IconsSnapshot> {
    let root = last_folder(project_root).context("No icons folder open")?;
    let config_path = crate::config::config_file_path(project_root);
    match key {
        "icon_size" => {
            let size = value
                .as_u64()
                .unwrap_or(ICON_SIZE_DEFAULT as u64)
                .clamp(64, 256);
            let mut sizes = temp_object(project_root, "vector_icons_icon_sizes");
            sizes.insert(folder_key(&root), json!(size));
            let _ = harrix_rslib::dev::config_update_value(
                "vector_icons_icon_sizes",
                Value::Object(sizes),
                &config_path,
                true,
            );
            let _ = harrix_rslib::dev::config_update_value(
                "vector_icons_icon_size",
                json!(size),
                &config_path,
                true,
            );
        }
        "view_mode" => {
            let mode = value.as_str().unwrap_or("featured");
            let _ = harrix_rslib::dev::config_update_value(
                "vector_icons_variant_view_mode",
                json!(mode),
                &config_path,
                true,
            );
        }
        "sort" => {
            let sort = value.as_str().unwrap_or("default");
            let _ = harrix_rslib::dev::config_update_value(
                "vector_icons_grid_sort",
                json!(sort),
                &config_path,
                true,
            );
        }
        "sort_reverse" => {
            let flag = value.as_bool().unwrap_or(false);
            let _ = harrix_rslib::dev::config_update_value(
                "vector_icons_grid_sort_reverse",
                json!(flag),
                &config_path,
                true,
            );
        }
        "show_numbers" => {
            let flag = value.as_bool().unwrap_or(false);
            let _ = harrix_rslib::dev::config_update_value(
                "vector_icons_show_numbers",
                json!(flag),
                &config_path,
                true,
            );
        }
        _ => {}
    }
    snapshot(project_root, &root)
}

/// Toggle favorites for family IDs in the current library.
pub fn toggle_favorites(project_root: &Path, ids: &[String]) -> Result<IconsSnapshot> {
    let root = last_folder(project_root).context("No icons folder open")?;
    let key = folder_key(&root);
    let mut map = temp_object(project_root, "vector_icons_favorites");
    let mut current: Vec<String> = map
        .get(&key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();
    for id in ids {
        if let Some(index) = current.iter().position(|item| item == id) {
            current.remove(index);
        } else {
            current.push(id.clone());
        }
    }
    map.insert(key, json!(current));
    let _ = harrix_rslib::dev::config_update_value(
        "vector_icons_favorites",
        Value::Object(map),
        &crate::config::config_file_path(project_root),
        true,
    );
    snapshot(project_root, &root)
}

/// Permanently delete one icon family from the open library (Python `delete_icon_family`).
pub fn delete_family(project_root: &Path, family_id: &str) -> Result<IconsSnapshot> {
    let root = last_folder(project_root).context("No icons folder open")?;
    let catalog = load_catalog(&root)?;
    let Some(family) = catalog.iter().find(|item| item.id == family_id) else {
        anyhow::bail!("Icon `{family_id}` was not found");
    };
    if is_note_repo(&root) {
        delete_note_family(&root, family)?;
        remove_family_from_catalog_json(&root, family_id)?;
    } else {
        delete_flat_family(&root, family)?;
    }
    remove_favorites(project_root, &[family_id.to_string()])?;
    snapshot(project_root, &root)
}

/// Import vector files into the open flat folder or note repository.
pub fn import_vectors(project_root: &Path, sources: &[PathBuf]) -> Result<(IconsSnapshot, usize)> {
    let root = last_folder(project_root).context("No icons folder open")?;
    let expanded = expand_vector_sources(sources);
    if expanded.is_empty() {
        anyhow::bail!("No SVG/AI/PDF/EPS files to import");
    }
    let copied = if is_note_repo(&root) {
        import_note_vectors(&root, &expanded)?
    } else {
        copy_flat_vectors(&root, &expanded)?
    };
    if copied == 0 {
        anyhow::bail!("No SVG/AI/PDF/EPS files to import");
    }
    Ok((snapshot(project_root, &root)?, copied))
}

/// Add vector files as variants of `family_id` in a note repository.
pub fn add_icon_variants(
    project_root: &Path,
    family_id: &str,
    sources: &[PathBuf],
) -> Result<(IconsSnapshot, usize)> {
    let root = last_folder(project_root).context("No icons folder open")?;
    if !is_note_repo(&root) {
        anyhow::bail!("Add icon variants works only with a note-folder icons repository");
    }
    let catalog = load_catalog(&root)?;
    let Some(family) = catalog.iter().find(|item| item.id == family_id) else {
        anyhow::bail!("Icon `{family_id}` was not found");
    };
    let expanded = expand_vector_sources(sources);
    if expanded.is_empty() {
        anyhow::bail!("No SVG/AI/PDF/EPS files to import");
    }
    let note_dir = join_repo(&root, &family.folder, "");
    let mut copied = 0usize;
    for source in &expanded {
        add_variant_file(&note_dir, family_id, source)?;
        copied += 1;
    }
    rebuild_note_catalog(&root)?;
    Ok((snapshot(project_root, &root)?, copied))
}

/// Current pinned folders from `config.json`.
pub fn pinned_list(project_root: &Path) -> Vec<PathBuf> {
    pinned_paths(project_root)
}

/// Replace the pinned folder list.
pub fn save_pinned_list(project_root: &Path, pinned: &[PathBuf]) {
    save_pinned(project_root, pinned);
}

/// Drop favorite markers for `ids` without toggling others.
pub fn remove_favorites(project_root: &Path, ids: &[String]) -> Result<()> {
    let Some(root) = last_folder(project_root) else {
        return Ok(());
    };
    let key = folder_key(&root);
    let mut map = temp_object(project_root, "vector_icons_favorites");
    let current: Vec<String> = map
        .get(&key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .filter(|id| !ids.iter().any(|drop| drop == id))
                .collect()
        })
        .unwrap_or_default();
    map.insert(key, json!(current));
    let _ = harrix_rslib::dev::config_update_value(
        "vector_icons_favorites",
        Value::Object(map),
        &crate::config::config_file_path(project_root),
        true,
    );
    Ok(())
}

fn is_note_repo(root: &Path) -> bool {
    root.join("catalog.json").is_file() && root.join("icons").is_dir()
}

fn delete_flat_family(root: &Path, family: &RawFamily) -> Result<()> {
    let mut paths = Vec::new();
    let featured = join_repo(root, &family.folder, &family.featured);
    if featured.is_file() {
        paths.push(featured);
    }
    for (file, _) in &family.variants {
        let path = join_repo(root, &family.folder, file);
        if path.is_file() {
            paths.push(path);
        }
    }
    let mut unique = Vec::new();
    let mut seen = BTreeSet::new();
    for path in paths {
        let resolved = path.canonicalize().unwrap_or(path);
        ensure_path_inside_root(&resolved, root)?;
        if seen.insert(resolved.display().to_string()) {
            unique.push(resolved);
        }
    }
    if unique.is_empty() {
        anyhow::bail!("No files to delete for `{}`", family.id);
    }
    for path in unique {
        std::fs::remove_file(&path)
            .with_context(|| format!("Failed to delete {}", path.display()))?;
    }
    Ok(())
}

fn delete_note_family(root: &Path, family: &RawFamily) -> Result<()> {
    let folder = family.folder.trim().replace('\\', "/");
    if folder.is_empty()
        || folder == "."
        || folder == "icons"
        || Path::new(&folder)
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        anyhow::bail!("Refusing to delete unsafe folder `{}`", family.folder);
    }
    let note_dir = (root.join(&folder))
        .canonicalize()
        .unwrap_or_else(|_| root.join(&folder));
    let icons_root = (root.join("icons"))
        .canonicalize()
        .unwrap_or_else(|_| root.join("icons"));
    if !note_dir.starts_with(&icons_root) || note_dir == icons_root {
        anyhow::bail!("Icon folder is outside icons/: {}", note_dir.display());
    }
    if !note_dir.is_dir() {
        anyhow::bail!("Icon folder not found: {}", note_dir.display());
    }
    if !is_icon_note_dir(&note_dir) {
        anyhow::bail!("Refusing to delete non-note folder `{}`", family.folder);
    }
    std::fs::remove_dir_all(&note_dir)
        .with_context(|| format!("Failed to delete {}", note_dir.display()))?;
    remove_empty_parents(note_dir.parent().unwrap_or(&icons_root), &icons_root);
    Ok(())
}

fn is_icon_note_dir(path: &Path) -> bool {
    if !path.is_dir() {
        return false;
    }
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if path.join(format!("{name}.md")).is_file() || path.join("img").is_dir() {
        return true;
    }
    std::fs::read_dir(path)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| {
            entry.path().is_file()
                && matches!(
                    entry
                        .path()
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .map(|ext| ext.to_ascii_lowercase())
                        .as_deref(),
                    Some("svg" | "ai" | "pdf" | "eps")
                )
        })
}

fn remove_empty_parents(start: &Path, stop: &Path) {
    let mut current = start.to_path_buf();
    let limit = stop.to_path_buf();
    while current != limit && current.starts_with(&limit) {
        let Ok(mut entries) = std::fs::read_dir(&current) else {
            return;
        };
        if entries.next().is_some() {
            return;
        }
        let parent = current.parent().map(Path::to_path_buf);
        if std::fs::remove_dir(&current).is_err() {
            return;
        }
        match parent {
            Some(parent) => current = parent,
            None => return,
        }
    }
}

fn ensure_path_inside_root(path: &Path, root: &Path) -> Result<()> {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    if !path.starts_with(&root) || path == root {
        anyhow::bail!("Refusing to delete path outside folder: {}", path.display());
    }
    Ok(())
}

fn remove_family_from_catalog_json(root: &Path, family_id: &str) -> Result<()> {
    let catalog_path = root.join("catalog.json");
    if !catalog_path.is_file() {
        return Ok(());
    }
    let text = std::fs::read_to_string(&catalog_path)?;
    let mut value: Value = serde_json::from_str(&text)?;
    let Some(icons) = value.get_mut("icons").and_then(Value::as_array_mut) else {
        return Ok(());
    };
    icons.retain(|item| item.get("id").and_then(Value::as_str) != Some(family_id));
    let pretty = serde_json::to_string_pretty(&value)?;
    std::fs::write(&catalog_path, format!("{pretty}\n"))?;
    Ok(())
}

/// Remember the last selected family.
pub fn remember_selection(project_root: &Path, family_id: &str) {
    let Some(root) = last_folder(project_root) else {
        return;
    };
    let mut map = temp_object(project_root, "vector_icons_last_icons");
    map.insert(folder_key(&root), json!(family_id));
    let _ = harrix_rslib::dev::config_update_value(
        "vector_icons_last_icons",
        Value::Object(map),
        &crate::config::config_file_path(project_root),
        true,
    );
}

/// Last selected family id for the open icons library, if any.
pub fn last_selection(project_root: &Path) -> Option<String> {
    let root = last_folder(project_root)?;
    let key = folder_key(&root);
    temp_object(project_root, "vector_icons_last_icons")
        .get(&key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_string)
}

/// Pin the current library in `config.json`.
pub fn pin_current(project_root: &Path) -> Result<IconsSnapshot> {
    let root = last_folder(project_root).context("No icons folder open")?;
    let mut pinned = pinned_paths(project_root);
    let key = folder_key(&root);
    if !pinned.iter().any(|path| folder_key(path) == key) {
        pinned.push(root.clone());
        save_pinned(project_root, &pinned);
    }
    snapshot(project_root, &root)
}

/// Unpin the current library.
pub fn unpin_current(project_root: &Path) -> Result<IconsSnapshot> {
    let root = last_folder(project_root).context("No icons folder open")?;
    let key = folder_key(&root);
    let pinned: Vec<PathBuf> = pinned_paths(project_root)
        .into_iter()
        .filter(|path| folder_key(path) != key)
        .collect();
    save_pinned(project_root, &pinned);
    snapshot(project_root, &root)
}

/// Open a file with the OS default application.
pub fn open_default(path: &Path) -> Result<()> {
    if !path.is_file() {
        anyhow::bail!("File not found: {}", path.display());
    }
    harrix_rslib::file::open_file_or_folder(path).map_err(|err| anyhow::anyhow!("{err}"))
}

/// Reveal a path in Explorer.
pub fn reveal(path: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        if path.is_file() {
            std::process::Command::new("explorer")
                .args(["/select,", &path.display().to_string()])
                .spawn()?;
        } else {
            std::process::Command::new("explorer").arg(path).spawn()?;
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        harrix_rslib::file::open_file_or_folder(path).map_err(|err| anyhow::anyhow!("{err}"))
    }
}

/// Open the vector source in the configured Illustrator app, falling back to the SVG.
pub fn open_illustrator(project_root: &Path, svg: &Path) -> Result<()> {
    let config = crate::config::load_app_config(project_root).unwrap_or(Value::Null);
    let app = config
        .get("path_vector_icons_source_app")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if app.is_empty() {
        anyhow::bail!("Set path_vector_icons_source_app in config.json");
    }
    let app_path = PathBuf::from(app);
    if !app_path.is_file() {
        anyhow::bail!("Illustrator not found: {}", app_path.display());
    }
    let source = find_source(svg).unwrap_or_else(|| svg.to_path_buf());
    std::process::Command::new(app_path).arg(source).spawn()?;
    Ok(())
}

fn snapshot(project_root: &Path, root: &Path) -> Result<IconsSnapshot> {
    let catalog = load_catalog(root)?;
    // The saved View is shared by all libraries; this one may lack such variants.
    let kinds = available_modes(&catalog);
    let mut view_mode = temp_string(project_root, "vector_icons_variant_view_mode", "featured");
    if !kinds.contains(&view_mode) {
        view_mode = "featured".into();
    }
    let favorites = favorites_for(project_root, root);
    let pinned = pinned_paths(project_root);
    let root_key = folder_key(root);
    let families: Vec<IconFamily> = catalog
        .iter()
        .map(|family| family_payload(family, root))
        .collect();
    let grid = build_grid(&catalog, root, &view_mode);
    let mut categories = BTreeSet::new();
    for family in &catalog {
        for category in &family.categories {
            categories.insert(category.clone());
        }
    }
    let mut categories: Vec<String> = categories.into_iter().collect();
    categories.sort_by_key(|name| name.to_lowercase());
    let folders = folder_prefixes(
        catalog.iter().map(|family| family.folder.as_str()),
        is_note_repo(root),
    );
    let category_icons = category_icons(project_root, &families, &categories, &favorites);
    let meta_counts = meta_counts(&families);
    Ok(IconsSnapshot {
        root: root_key.clone(),
        message: String::new(),
        icon_size: icon_size(project_root, root),
        view_mode,
        sort: temp_string(project_root, "vector_icons_grid_sort", "default"),
        sort_reverse: temp_bool(project_root, "vector_icons_grid_sort_reverse"),
        show_numbers: temp_bool(project_root, "vector_icons_show_numbers"),
        categories,
        folders,
        favorites,
        pinned: pinned.iter().map(|path| folder_key(path)).collect(),
        recent: recent_folders(project_root),
        root_pinned: pinned.iter().any(|path| folder_key(path) == root_key),
        view_modes: VIEW_MODES
            .iter()
            .filter(|(id, _)| kinds.iter().any(|mode| mode == id) || *id == "featured")
            .map(|(id, label)| ViewMode {
                id: (*id).into(),
                label: (*label).into(),
                example: view_example(&families, id),
            })
            .collect(),
        families,
        grid,
        category_icons,
        meta_counts,
    })
}

/// Sidebar folder prefixes in tree order, parents before children.
///
/// Note repositories omit the folder of each icon, like Python `folder_prefixes`.
fn folder_prefixes<'a>(folders: impl Iterator<Item = &'a str>, note_repo: bool) -> Vec<String> {
    let mut prefixes = BTreeSet::new();
    for folder in folders {
        let mut parts: Vec<&str> = folder
            .split(['/', '\\'])
            .filter(|part| !part.is_empty())
            .collect();
        if note_repo {
            parts.pop();
        }
        for index in 1..=parts.len() {
            prefixes.insert(parts[..index].join("/"));
        }
    }
    let mut prefixes: Vec<String> = prefixes.into_iter().collect();
    prefixes.sort_by_key(|prefix| {
        prefix
            .split('/')
            .map(str::to_lowercase)
            .collect::<Vec<String>>()
    });
    prefixes
}

/// True when `folder` is `prefix` or lies below it.
pub fn folder_matches(folder: &str, prefix: &str) -> bool {
    let folder = folder.replace('\\', "/");
    folder
        .strip_prefix(prefix)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Icon file per sidebar category: the assigned icon, else the first one in it.
fn category_icons(
    project_root: &Path,
    families: &[IconFamily],
    categories: &[String],
    favorites: &[String],
) -> HashMap<String, String> {
    let assigned = temp_object(project_root, "vector_icons_category_icons");
    let by_id = |id: &str| families.iter().find(|family| family.id == id);
    let mut icons = HashMap::new();
    for category in categories {
        let family = assigned
            .get(category)
            .and_then(Value::as_str)
            .and_then(by_id)
            .filter(|family| family.categories.contains(category))
            .or_else(|| {
                families
                    .iter()
                    .find(|family| family.categories.contains(category))
            });
        if let Some(family) = family {
            icons.insert(category.clone(), family.featured_path.clone());
        }
    }
    let favorite = assigned
        .get(FAVORITES)
        .and_then(Value::as_str)
        .and_then(by_id)
        .or_else(|| favorites.first().and_then(|id| by_id(id)));
    if let Some(family) = favorite {
        icons.insert(FAVORITES.into(), family.featured_path.clone());
    }
    icons
}

/// Use `family_id` as the sidebar icon of `category`.
pub fn set_category_icon(
    project_root: &Path,
    category: &str,
    family_id: &str,
) -> Result<IconsSnapshot> {
    let mut map = temp_object(project_root, "vector_icons_category_icons");
    map.insert(category.into(), json!(family_id));
    let _ = harrix_rslib::dev::config_update_value(
        "vector_icons_category_icons",
        Value::Object(map),
        &crate::config::config_file_path(project_root),
        true,
    );
    refresh(project_root)
}

/// Count families per date, category, and tag for the details panel.
fn meta_counts(families: &[IconFamily]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for family in families {
        let keys: HashSet<String> = family
            .categories
            .iter()
            .map(|value| meta_key("category", value))
            .chain(family.tags.iter().map(|value| meta_key("tag", value)))
            .chain(std::iter::once(meta_key("date", &family.date)))
            .collect();
        for key in keys {
            *counts.entry(key).or_insert(0) += 1;
        }
    }
    counts
}

/// First existing file for a View mode, falling back to the first featured icon.
fn view_example(families: &[IconFamily], mode: &str) -> String {
    let featured = || {
        families
            .iter()
            .map(|family| family.featured_path.clone())
            .find(|path| !path.is_empty())
            .unwrap_or_default()
    };
    if mode == "featured" {
        return featured();
    }
    families
        .iter()
        .flat_map(|family| &family.variants)
        .find(|variant| {
            (mode == "all" || classify(&variant.name) == mode) && Path::new(&variant.path).is_file()
        })
        .map(|variant| variant.path.clone())
        .unwrap_or_else(featured)
}

struct RawFamily {
    id: String,
    title: String,
    categories: Vec<String>,
    tags: Vec<String>,
    folder: String,
    featured: String,
    featured_hash: String,
    date: String,
    license: String,
    license_url: String,
    trademark: bool,
    variants: Vec<(String, String)>,
}

fn load_catalog(root: &Path) -> Result<Vec<RawFamily>> {
    let catalog_path = root.join("catalog.json");
    if catalog_path.is_file() && root.join("icons").is_dir() {
        let text = std::fs::read_to_string(&catalog_path)?;
        let value: Value = serde_json::from_str(&text)?;
        let mut families = Vec::new();
        if let Some(icons) = value.get("icons").and_then(Value::as_array) {
            for item in icons {
                families.push(family_from_json(item));
            }
        }
        return Ok(families);
    }
    scan_flat(root)
}

fn family_from_json(item: &Value) -> RawFamily {
    let variants = item
        .get("variants")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    Some((
                        row.get("file")?.as_str()?.to_string(),
                        row.get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    RawFamily {
        id: item.get("id").and_then(Value::as_str).unwrap_or("").into(),
        title: item
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or("")
            .into(),
        categories: string_list(item.get("categories")),
        tags: string_list(item.get("tags")),
        folder: item
            .get("folder")
            .and_then(Value::as_str)
            .unwrap_or("")
            .into(),
        featured: item
            .get("featured")
            .and_then(Value::as_str)
            .unwrap_or("")
            .into(),
        featured_hash: item
            .get("featured_hash")
            .and_then(Value::as_str)
            .unwrap_or("")
            .into(),
        date: item
            .get("date")
            .and_then(Value::as_str)
            .unwrap_or("")
            .into(),
        license: item
            .get("license")
            .and_then(Value::as_str)
            .unwrap_or("")
            .into(),
        license_url: item
            .get("license-url")
            .or_else(|| item.get("license_url"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .into(),
        trademark: item
            .get("trademark")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        variants,
    }
}

fn scan_flat(root: &Path) -> Result<Vec<RawFamily>> {
    let mut files = Vec::new();
    collect_flat(root, &mut files);
    if files.is_empty() {
        anyhow::bail!("No SVG/AI/PDF/EPS icons found in {}", root.display());
    }
    let mut groups: std::collections::BTreeMap<String, Vec<PathBuf>> =
        std::collections::BTreeMap::new();
    for path in files {
        let rel = path.strip_prefix(root).unwrap_or(&path);
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let family = if path.extension().and_then(|e| e.to_str()) == Some("svg") {
            family_id_from_stem(stem)
        } else {
            stem.to_string()
        };
        let parent = rel
            .parent()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let id = if parent.is_empty() || parent == "." {
            family
        } else {
            format!("{parent}/{family}")
        };
        groups.entry(id).or_default().push(path);
    }
    let mut families = Vec::new();
    for (id, members) in groups {
        let featured = members
            .iter()
            .find(|path| path.extension().and_then(|e| e.to_str()) == Some("svg"))
            .cloned()
            .unwrap_or_else(|| members[0].clone());
        let rel = featured.strip_prefix(root).unwrap_or(&featured);
        let folder = rel
            .parent()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .filter(|p| p != "." && !p.is_empty())
            .unwrap_or_default();
        let featured_name = featured
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let stem = id.rsplit('/').next().unwrap_or(&id);
        families.push(RawFamily {
            id: id.clone(),
            title: stem.replace('_', " ").replace('-', " "),
            categories: vec![if folder.is_empty() {
                stem.split("__").next().unwrap_or(stem).to_string()
            } else {
                folder.split('/').next().unwrap_or(&folder).to_string()
            }],
            tags: Vec::new(),
            folder: folder.clone(),
            featured: featured_name,
            featured_hash: String::new(),
            date: String::new(),
            license: String::new(),
            license_url: String::new(),
            trademark: false,
            variants: members
                .iter()
                .map(|path| {
                    let rel = path.strip_prefix(root).unwrap_or(path);
                    let file = if folder.is_empty() {
                        rel.file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("")
                            .to_string()
                    } else {
                        rel.strip_prefix(&folder)
                            .unwrap_or(rel)
                            .to_string_lossy()
                            .replace('\\', "/")
                    };
                    let name = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_string();
                    (file, name)
                })
                .collect(),
        });
    }
    Ok(families)
}

fn copy_flat_vectors(root: &Path, sources: &[PathBuf]) -> Result<usize> {
    let mut copied = 0usize;
    for source in sources {
        let Some(name) = source.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let stem = source
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("pasted-icon");
        let suffix = source
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| format!(".{}", e.to_ascii_lowercase()))
            .unwrap_or_else(|| ".svg".into());
        let preferred = root.join(name);
        let dest = if preferred.exists() {
            unique_flat_dest(root, stem, &suffix)
        } else {
            preferred
        };
        std::fs::copy(source, &dest).with_context(|| format!("Failed to copy {name}"))?;
        copied += 1;
    }
    Ok(copied)
}

fn import_note_vectors(root: &Path, sources: &[PathBuf]) -> Result<usize> {
    let mut catalog = load_catalog(root).unwrap_or_else(|_| Vec::new());
    let mut copied = 0usize;
    for source in sources {
        let stem = source
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("pasted-icon");
        let family_id = family_id_from_stem(stem);
        if let Some(family) = catalog.iter().find(|item| item.id == family_id) {
            let note_dir = join_repo(root, &family.folder, "");
            add_variant_file(&note_dir, &family_id, source)?;
        } else {
            let note_dir = create_note_from_source(root, &family_id, source)?;
            catalog.push(RawFamily {
                id: family_id.clone(),
                title: title_from_family_id(&family_id),
                categories: vec![category_from_family_id(&family_id)],
                tags: Vec::new(),
                folder: note_dir
                    .strip_prefix(root)
                    .map(|path| path.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_default(),
                featured: featured_name_for(source),
                featured_hash: String::new(),
                date: crate::soft_calendar::CivilDate::today().format(),
                license: String::new(),
                license_url: String::new(),
                variants: Vec::new(),
                trademark: false,
            });
        }
        copied += 1;
    }
    rebuild_note_catalog(root)?;
    Ok(copied)
}

fn create_note_from_source(root: &Path, family_id: &str, source: &Path) -> Result<PathBuf> {
    let category = category_from_family_id(family_id);
    let mut note_dir = root.join("icons");
    if !category.is_empty() && family_id.contains("__") {
        note_dir.push(&category);
    }
    note_dir.push(family_id);
    std::fs::create_dir_all(note_dir.join("img"))
        .with_context(|| format!("Failed to create {}", note_dir.display()))?;
    let featured = featured_name_for(source);
    let dest_img = note_dir.join("img").join(
        source
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("pasted-icon.svg"),
    );
    if !dest_img.exists() {
        std::fs::copy(source, &dest_img)?;
    }
    let featured_path = note_dir.join(&featured);
    if !featured_path.exists() {
        std::fs::copy(source, &featured_path)?;
    }
    let md_path = note_dir.join(format!("{family_id}.md"));
    if !md_path.is_file() {
        write_note_markdown(&md_path, family_id, &featured)?;
    }
    append_icon_to_note(
        &md_path,
        dest_img.file_name().and_then(|n| n.to_str()).unwrap_or(""),
    )?;
    Ok(note_dir)
}

fn add_variant_file(note_dir: &Path, family_id: &str, source: &Path) -> Result<PathBuf> {
    let img_dir = note_dir.join("img");
    std::fs::create_dir_all(&img_dir)?;
    let dest_name = variant_dest_name(source, family_id);
    let stem = Path::new(&dest_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(family_id);
    let suffix = source
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_ascii_lowercase()))
        .unwrap_or_else(|| ".svg".into());
    let preferred = img_dir.join(&dest_name);
    let dest = if preferred.exists() {
        unique_flat_dest(&img_dir, stem, &suffix)
    } else {
        preferred
    };
    std::fs::copy(source, &dest)?;
    ensure_featured(note_dir, source)?;
    let md_path = note_dir.join(format!("{family_id}.md"));
    if let Some(name) = dest.file_name().and_then(|n| n.to_str()) {
        append_icon_to_note(&md_path, name)?;
    }
    Ok(dest)
}

fn variant_dest_name(source: &Path, family_id: &str) -> String {
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(family_id);
    let suffix = source
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_ascii_lowercase()))
        .unwrap_or_else(|| ".svg".into());
    if stem == family_id || stem.starts_with(&format!("{family_id}_")) {
        format!("{stem}{suffix}")
    } else {
        format!("{family_id}_{stem}{suffix}")
    }
}

fn featured_name_for(source: &Path) -> String {
    let suffix = source
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_ascii_lowercase()))
        .unwrap_or_else(|| ".svg".into());
    format!("featured-image{suffix}")
}

fn ensure_featured(note_dir: &Path, source: &Path) -> Result<()> {
    for suffix in [".svg", ".ai", ".pdf", ".eps"] {
        if note_dir.join(format!("featured-image{suffix}")).is_file() {
            return Ok(());
        }
    }
    std::fs::copy(source, note_dir.join(featured_name_for(source)))?;
    Ok(())
}

fn write_note_markdown(md_path: &Path, family_id: &str, featured: &str) -> Result<()> {
    let category = category_from_family_id(family_id);
    let title = title_from_family_id(family_id);
    let date = crate::soft_calendar::CivilDate::today().format();
    let categories = if category.is_empty() || !family_id.contains("__") {
        String::new()
    } else {
        format!("  - {category}\n")
    };
    let text = format!(
        "---\ndate: {date}\ncategories:\n{categories}tags:\nauthor:\nauthor-email:\nlicense:\nlicense-url:\npermalink:\npermalink-source:\nlang: en\n---\n\n# {title}\n\n![Featured image]({featured})\n\n## Icons\n\n"
    );
    std::fs::write(md_path, text)?;
    Ok(())
}

fn append_icon_to_note(md_path: &Path, svg_name: &str) -> Result<()> {
    if svg_name.is_empty() || !md_path.is_file() {
        return Ok(());
    }
    let mut text = std::fs::read_to_string(md_path)?;
    if text.contains(&format!("img/{svg_name}")) {
        return Ok(());
    }
    let stem = Path::new(svg_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(svg_name);
    let bullet = format!("- ![{stem}](img/{svg_name})\n");
    if text.contains("## Icons") {
        if !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&bullet);
    } else {
        if !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str("\n## Icons\n\n");
        text.push_str(&bullet);
    }
    std::fs::write(md_path, text)?;
    Ok(())
}

fn category_from_family_id(family_id: &str) -> String {
    family_id
        .split_once("__")
        .map(|(prefix, _)| prefix.to_string())
        .unwrap_or_default()
}

fn title_from_family_id(family_id: &str) -> String {
    family_id.replace('_', " ").replace('-', " ")
}

fn rebuild_note_catalog(root: &Path) -> Result<()> {
    let icons_dir = root.join("icons");
    if !icons_dir.is_dir() {
        anyhow::bail!("icons/ not found in {}", root.display());
    }
    let mut icons_payload = Vec::new();
    for note_dir in iter_note_dirs(&icons_dir) {
        let family_id = note_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        if family_id.is_empty() {
            continue;
        }
        let md_path = note_dir.join(format!("{family_id}.md"));
        let text = std::fs::read_to_string(&md_path).unwrap_or_default();
        let meta = parse_frontmatter(&text);
        let categories = if meta.categories.is_empty() {
            vec![category_from_family_id(&family_id)]
                .into_iter()
                .filter(|item| !item.is_empty())
                .collect()
        } else {
            meta.categories
        };
        let title = note_title(&text, &family_id);
        let featured = find_featured(&note_dir)
            .and_then(|path| {
                path.file_name()
                    .and_then(|n| n.to_str())
                    .map(ToOwned::to_owned)
            })
            .unwrap_or_default();
        let mut variants = Vec::new();
        let img_dir = note_dir.join("img");
        if img_dir.is_dir() {
            let mut files: Vec<PathBuf> = std::fs::read_dir(&img_dir)
                .ok()
                .into_iter()
                .flatten()
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| is_vector_file(path))
                .collect();
            files.sort_by(|a, b| {
                a.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_ascii_lowercase()
                    .cmp(
                        &b.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_ascii_lowercase(),
                    )
            });
            for path in files {
                let name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                let file = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| format!("img/{n}"))
                    .unwrap_or_default();
                variants.push(json!({"file": file, "name": name, "hash": ""}));
            }
        }
        let folder = note_dir
            .strip_prefix(root)
            .map(|path| path.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        icons_payload.push(json!({
            "id": family_id,
            "title": title,
            "date": meta.date,
            "license": yaml_scalar(&text, "license"),
            "license-url": yaml_scalar(&text, "license-url"),
            "trademark": yaml_scalar(&text, "trademark").eq_ignore_ascii_case("true"),
            "categories": categories,
            "tags": meta.tags,
            "folder": folder,
            "featured": featured,
            "featured_hash": "",
            "variants": variants,
        }));
    }
    let payload = json!({
        "version": 1,
        "icons": icons_payload,
    });
    std::fs::write(
        root.join("catalog.json"),
        serde_json::to_string_pretty(&payload)? + "\n",
    )?;
    Ok(())
}

struct NoteMeta {
    categories: Vec<String>,
    tags: Vec<String>,
    date: String,
}

fn parse_frontmatter(text: &str) -> NoteMeta {
    let mut meta = NoteMeta {
        categories: Vec::new(),
        tags: Vec::new(),
        date: String::new(),
    };
    let Some(rest) = text.strip_prefix("---") else {
        return meta;
    };
    let Some(end) = rest.find("\n---") else {
        return meta;
    };
    let block = &rest[..end];
    let mut current: Option<&str> = None;
    for line in block.lines() {
        let trimmed = line.trim();
        if let Some(value) = trimmed.strip_prefix("date:") {
            meta.date = value.trim().to_string();
            current = None;
        } else if trimmed == "categories:" {
            current = Some("categories");
        } else if trimmed == "tags:" {
            current = Some("tags");
        } else if let Some(item) = trimmed.strip_prefix("- ") {
            match current {
                Some("categories") => meta.categories.push(item.trim().to_string()),
                Some("tags") => meta.tags.push(item.trim().to_string()),
                _ => {}
            }
        } else if trimmed.contains(':') {
            current = None;
        }
    }
    meta
}

fn note_title(text: &str, family_id: &str) -> String {
    for line in text.lines() {
        if let Some(title) = line.strip_prefix("# ") {
            let title = title.trim();
            if !title.is_empty() {
                return title.to_string();
            }
        }
    }
    title_from_family_id(family_id)
}

fn find_featured(note_dir: &Path) -> Option<PathBuf> {
    for suffix in [".svg", ".ai", ".pdf", ".eps"] {
        let path = note_dir.join(format!("featured-image{suffix}"));
        if path.is_file() {
            return Some(path);
        }
    }
    None
}

fn iter_note_dirs(icons_dir: &Path) -> Vec<PathBuf> {
    let mut result = Vec::new();
    let mut stack = vec![icons_dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if matches!(
                name.as_str(),
                ".git"
                    | ".hg"
                    | ".svn"
                    | "__pycache__"
                    | "node_modules"
                    | ".venv"
                    | "venv"
                    | "img"
                    | "files"
            ) {
                continue;
            }
            if is_icon_note_dir(&path) {
                result.push(path);
            } else {
                stack.push(path);
            }
        }
    }
    result.sort_by(|a, b| {
        a.to_string_lossy()
            .to_ascii_lowercase()
            .cmp(&b.to_string_lossy().to_ascii_lowercase())
    });
    result
}

fn expand_vector_sources(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut raw = Vec::new();
    for path in paths {
        if path.is_dir() {
            collect_flat(path, &mut raw);
        } else if is_vector_file(path) {
            raw.push(path.clone());
        }
    }
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for path in raw {
        let key = path
            .canonicalize()
            .unwrap_or_else(|_| path.clone())
            .to_string_lossy()
            .to_ascii_lowercase();
        if seen.insert(key) {
            out.push(path);
        }
    }
    out
}

fn is_vector_file(path: &Path) -> bool {
    path.is_file()
        && matches!(
            path.extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .as_deref(),
            Some("svg" | "ai" | "pdf" | "eps")
        )
}

fn unique_flat_dest(dest_dir: &Path, stem: &str, suffix: &str) -> PathBuf {
    let first = dest_dir.join(format!("{stem}_new{suffix}"));
    if !first.exists() {
        return first;
    }
    let mut index = 2usize;
    loop {
        let candidate = dest_dir.join(format!("{stem}_new{index}{suffix}"));
        if !candidate.exists() {
            return candidate;
        }
        index += 1;
    }
}

fn collect_flat(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if path.is_dir() {
            if matches!(
                name.as_str(),
                ".git" | ".hg" | ".svn" | "__pycache__" | "node_modules" | ".venv" | "venv"
            ) {
                continue;
            }
            collect_flat(&path, out);
            continue;
        }
        if matches!(
            path.extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .as_deref(),
            Some("svg" | "ai" | "pdf" | "eps")
        ) {
            out.push(path);
        }
    }
}

fn family_payload(family: &RawFamily, root: &Path) -> IconFamily {
    let featured = join_repo(root, &family.folder, &family.featured);
    IconFamily {
        id: family.id.clone(),
        title: if family.title.is_empty() {
            family.id.clone()
        } else {
            family.title.clone()
        },
        categories: family.categories.clone(),
        tags: family.tags.clone(),
        folder: family.folder.clone(),
        date: family.date.clone(),
        trademark: family.trademark,
        featured_path: if featured.is_file() {
            featured.display().to_string()
        } else {
            String::new()
        },
        license: family.license.clone(),
        license_url: family.license_url.clone(),
        featured: family.featured.clone(),
        featured_hash: family.featured_hash.clone(),
        variants: family
            .variants
            .iter()
            .map(|(file, name)| IconVariant {
                file: file.clone(),
                name: name.clone(),
                path: join_repo(root, &family.folder, file).display().to_string(),
            })
            .collect(),
    }
}

fn build_grid(families: &[RawFamily], root: &Path, mode: &str) -> Vec<GridTile> {
    let mut tiles = Vec::new();
    if mode == "featured" || mode.is_empty() {
        for family in families {
            if let Some(tile) = featured_tile(family, root) {
                tiles.push(tile);
            }
        }
        return tiles;
    }
    if mode == "all" {
        for family in families {
            if family.variants.is_empty() {
                if let Some(tile) = featured_tile(family, root) {
                    tiles.push(tile);
                }
            } else {
                tiles.extend(variant_tiles(family, root, |_| true));
            }
        }
        return tiles;
    }
    let mut matched = Vec::new();
    let mut fallback = Vec::new();
    for family in families {
        let hits = variant_tiles(family, root, |name| classify(name) == mode);
        if hits.is_empty() {
            if let Some(mut tile) = featured_tile(family, root) {
                tile.is_fallback = true;
                fallback.push(tile);
            }
        } else {
            matched.extend(hits);
        }
    }
    matched.extend(fallback);
    matched
}

fn featured_tile(family: &RawFamily, root: &Path) -> Option<GridTile> {
    let path = join_repo(root, &family.folder, &family.featured);
    path.is_file().then(|| GridTile {
        family_id: family.id.clone(),
        path: path.display().to_string(),
        is_fallback: false,
    })
}

fn variant_tiles(family: &RawFamily, root: &Path, keep: impl Fn(&str) -> bool) -> Vec<GridTile> {
    family
        .variants
        .iter()
        .filter(|(_, name)| keep(name))
        .filter_map(|(file, _)| {
            let path = join_repo(root, &family.folder, file);
            path.is_file().then(|| GridTile {
                family_id: family.id.clone(),
                path: path.display().to_string(),
                is_fallback: false,
            })
        })
        .collect()
}

fn available_modes(families: &[RawFamily]) -> Vec<String> {
    let mut kinds = BTreeSet::new();
    let mut has_variants = false;
    for family in families {
        if !family.variants.is_empty() {
            has_variants = true;
        }
        for (_, name) in &family.variants {
            kinds.insert(classify(name));
        }
    }
    let mut modes = vec!["featured".to_string()];
    for (id, _) in VIEW_MODES {
        if *id == "featured" {
            continue;
        }
        if *id == "all" {
            if has_variants {
                modes.push((*id).into());
            }
            continue;
        }
        if kinds.contains(*id) {
            modes.push((*id).into());
        }
    }
    modes
}

fn classify(stem: &str) -> String {
    let text = stem.to_ascii_lowercase();
    if let Some(rest) = text
        .split("_line-")
        .nth(1)
        .or_else(|| text.split("-line-").nth(1))
    {
        let digits: String = rest.chars().take_while(|ch| ch.is_ascii_digit()).collect();
        if !digits.is_empty() {
            return format!("line-{digits}");
        }
    }
    for color in ["white", "black", "gray", "grey"] {
        if text.split(['_', '-']).any(|part| part == color) {
            return if color == "grey" {
                "gray".into()
            } else {
                color.into()
            };
        }
    }
    "color".into()
}

fn family_id_from_stem(stem: &str) -> String {
    let mut text = stem.to_string();
    loop {
        let next = strip_variant(&text);
        if next == text {
            return text;
        }
        text = next;
    }
}

fn strip_variant(stem: &str) -> String {
    let lower = stem.to_ascii_lowercase();
    for suffix in [
        "_improbable",
        "_line-8",
        "_line-16",
        "_line-32",
        "-line-8",
        "-line-16",
        "-line-32",
        "_black",
        "_white",
        "_gray",
        "_grey",
    ] {
        if lower.ends_with(suffix) {
            return stem[..stem.len() - suffix.len()].to_string();
        }
    }
    if let Some((head, tail)) = stem.rsplit_once('_') {
        if tail.chars().all(|ch| ch.is_ascii_digit()) && !tail.is_empty() && tail.len() <= 2 {
            return head.to_string();
        }
    }
    stem.to_string()
}

fn join_repo(root: &Path, folder: &str, file: &str) -> PathBuf {
    let mut path = root.to_path_buf();
    for part in folder.split(['/', '\\']).filter(|part| !part.is_empty()) {
        path.push(part);
    }
    for part in file.split(['/', '\\']).filter(|part| !part.is_empty()) {
        path.push(part);
    }
    path
}

fn resolve_icons_root(path: &Path) -> Result<PathBuf> {
    let root = plain_path(&path.canonicalize().unwrap_or_else(|_| path.to_path_buf()));
    if !root.is_dir() {
        anyhow::bail!("Not a folder: {}", root.display());
    }
    if root.join("catalog.json").is_file() || root.join("icons").is_dir() {
        return Ok(root);
    }
    let mut files = Vec::new();
    collect_flat(&root, &mut files);
    if !files.is_empty() {
        return Ok(root);
    }
    let src = root.join("src");
    if src.is_dir() {
        let mut nested = Vec::new();
        collect_flat(&src, &mut nested);
        if !nested.is_empty() {
            return Ok(src);
        }
    }
    Ok(root)
}

fn resolve_startup(project_root: &Path) -> Option<PathBuf> {
    if let Some(last) = last_folder(project_root) {
        return Some(last);
    }
    let config = crate::config::load_app_config(project_root)?;
    if let Some(path) = config.get("path_vector_icons").and_then(Value::as_str) {
        let candidate = PathBuf::from(path);
        if candidate.is_dir() {
            return Some(candidate);
        }
    }
    pinned_paths(project_root)
        .into_iter()
        .find(|path| path.is_dir())
}

fn last_folder(project_root: &Path) -> Option<PathBuf> {
    let raw = temp_string(project_root, "vector_icons_last_folder", "");
    let path = plain_path(Path::new(&raw));
    path.is_dir().then_some(path)
}

fn remember_folder(project_root: &Path, root: &Path) {
    let config = crate::config::config_file_path(project_root);
    let key = folder_key(root);
    let _ = harrix_rslib::dev::config_update_value(
        "vector_icons_last_folder",
        json!(key),
        &config,
        true,
    );
    let mut recent = recent_folders(project_root);
    recent.retain(|item| item != &key);
    recent.insert(0, key);
    recent.truncate(12);
    let _ = harrix_rslib::dev::config_update_value(
        "vector_icons_recent_folders",
        json!(recent),
        &config,
        true,
    );
}

fn recent_folders(project_root: &Path) -> Vec<String> {
    let mut seen = HashSet::new();
    temp_config(project_root)
        .and_then(|config| config.get("vector_icons_recent_folders").cloned())
        .and_then(|value| value.as_array().cloned())
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(|item| slash_path(Path::new(item)))
                .filter(|item| seen.insert(item.clone()))
                .collect()
        })
        .unwrap_or_default()
}

fn favorites_for(project_root: &Path, root: &Path) -> Vec<String> {
    temp_object(project_root, "vector_icons_favorites")
        .get(&folder_key(root))
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn pinned_paths(project_root: &Path) -> Vec<PathBuf> {
    let Some(config) = crate::config::load_app_config(project_root) else {
        return Vec::new();
    };
    if let Some(list) = config
        .get("path_vector_icons_pinned")
        .and_then(Value::as_array)
    {
        return list
            .iter()
            .filter_map(Value::as_str)
            .map(PathBuf::from)
            .collect();
    }
    ["path_vector_icons", "path_vector_icons_ai"]
        .into_iter()
        .filter_map(|key| config.get(key).and_then(Value::as_str))
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
        .collect()
}

fn save_pinned(project_root: &Path, pinned: &[PathBuf]) {
    let values: Vec<String> = pinned.iter().map(|path| folder_key(path)).collect();
    let _ = harrix_rslib::dev::config_update_value(
        "path_vector_icons_pinned",
        json!(values),
        &crate::config::config_file_path(project_root),
        false,
    );
}

fn icon_size(project_root: &Path, root: &Path) -> u32 {
    let map = temp_object(project_root, "vector_icons_icon_sizes");
    if let Some(size) = map.get(&folder_key(root)).and_then(Value::as_u64) {
        return size.clamp(64, 256) as u32;
    }
    temp_config(project_root)
        .and_then(|config| config.get("vector_icons_icon_size").and_then(Value::as_u64))
        .unwrap_or(ICON_SIZE_DEFAULT as u64)
        .clamp(64, 256) as u32
}

fn find_source(svg: &Path) -> Option<PathBuf> {
    let dir = svg.parent()?;
    let stem = svg.file_stem()?.to_str()?;
    for folder in [dir.to_path_buf(), dir.join("files")] {
        for ext in ["ai", "eps", "pdf", "afdesign", "sketch"] {
            let candidate = folder.join(format!("{stem}.{ext}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

const SOURCE_EXTENSIONS: &[&str] = &[
    "ai", "eps", "pdf", "afdesign", "sketch", "cdr", "wmf", "emf",
];

/// Markdown note of a note-family icon, when the file exists.
pub fn family_note_path(library_root: &Path, family: &IconFamily) -> Option<PathBuf> {
    let path = join_repo(library_root, &family.folder, &format!("{}.md", family.id));
    path.is_file().then_some(path)
}

/// Vector master for Icon details, matching the Python source search order.
pub fn resolve_icon_source(
    project_root: &Path,
    library_root: &Path,
    family: &IconFamily,
    svg_path: &Path,
) -> Option<PathBuf> {
    if svg_path.is_file()
        && matches!(
            svg_path
                .extension()
                .and_then(|ext| ext.to_str())
                .map(str::to_ascii_lowercase)
                .as_deref(),
            Some("ai" | "pdf" | "eps")
        )
    {
        return Some(svg_path.to_path_buf());
    }
    let featured = PathBuf::from(&family.featured_path);
    if featured.is_file()
        && matches!(
            featured
                .extension()
                .and_then(|ext| ext.to_str())
                .map(str::to_ascii_lowercase)
                .as_deref(),
            Some("ai" | "pdf" | "eps")
        )
    {
        return Some(featured);
    }
    let note_dir = if family.folder.is_empty() {
        library_root.to_path_buf()
    } else {
        join_repo(library_root, &family.folder, "")
    };
    let external = crate::config::load_app_config(project_root).and_then(|config| {
        let raw = config.get("path_vector_icons_ai")?.as_str()?.trim();
        if raw.is_empty() || raw.starts_with('<') {
            return None;
        }
        let path = PathBuf::from(raw);
        path.is_dir().then_some(path)
    });
    let stems = source_stems(&family.id, svg_path);
    for directory in source_directories(&note_dir, external.as_deref()) {
        if let Some(found) = first_matching_source(&directory, &stems) {
            return Some(found);
        }
    }
    find_source(svg_path)
}

fn source_stems(family_id: &str, svg_path: &Path) -> Vec<String> {
    let mut stems = Vec::new();
    let mut add = |stem: &str| {
        let cleaned = stem.trim();
        if !cleaned.is_empty() && !stems.iter().any(|item| item == cleaned) {
            stems.push(cleaned.to_string());
        }
    };
    if let Some(stem) = svg_path.file_stem().and_then(|stem| stem.to_str()) {
        if !stem.eq_ignore_ascii_case("featured-image") {
            add(stem);
            add(&strip_variant_token(stem));
        }
    }
    add(family_id);
    stems
}

fn strip_variant_token(stem: &str) -> String {
    let lower = stem.to_ascii_lowercase();
    for token in ["_white", "_black", "_gray", "_grey", "_line-", "-line-"] {
        if let Some(at) = lower.rfind(token) {
            let rest = &lower[at + token.len()..];
            if rest.is_empty() || rest.chars().all(|ch| ch.is_ascii_digit() || ch == '_') {
                return stem[..at].to_string();
            }
        }
    }
    stem.to_string()
}

fn source_directories(note_dir: &Path, external: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let mut add = |path: PathBuf| {
        if path.is_dir() && !dirs.iter().any(|item| item == &path) {
            dirs.push(path);
        }
    };
    add(note_dir.join("files"));
    add(note_dir.to_path_buf());
    add(note_dir.join("img"));
    if let Some(root) = external {
        add(root.join("src"));
        add(root.to_path_buf());
    }
    dirs
}

fn first_matching_source(directory: &Path, stems: &[String]) -> Option<PathBuf> {
    for stem in stems {
        for ext in SOURCE_EXTENSIONS {
            let path = directory.join(format!("{stem}.{ext}"));
            if path.is_file() {
                return Some(path);
            }
        }
    }
    let entries = std::fs::read_dir(directory).ok()?;
    let files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_file())
        .collect();
    for stem in stems {
        for ext in SOURCE_EXTENSIONS {
            let want = format!("{stem}.{ext}").to_ascii_lowercase();
            if let Some(found) = files.iter().find(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.eq_ignore_ascii_case(&want))
            }) {
                return Some(found.clone());
            }
        }
    }
    None
}

fn empty_snapshot(project_root: &Path, message: &str) -> IconsSnapshot {
    IconsSnapshot {
        message: message.into(),
        icon_size: ICON_SIZE_DEFAULT,
        view_mode: "featured".into(),
        sort: "default".into(),
        pinned: pinned_paths(project_root)
            .iter()
            .map(|path| folder_key(path))
            .collect(),
        recent: recent_folders(project_root),
        view_modes: VIEW_MODES
            .iter()
            .map(|(id, label)| ViewMode {
                id: (*id).into(),
                label: (*label).into(),
                example: String::new(),
            })
            .collect(),
        ..IconsSnapshot::default()
    }
}

fn temp_config(project_root: &Path) -> Option<Value> {
    harrix_rslib::dev::config_load(crate::config::config_file_path(project_root), true, false).ok()
}

fn temp_object(project_root: &Path, key: &str) -> serde_json::Map<String, Value> {
    temp_config(project_root)
        .and_then(|config| config.get(key).cloned())
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default()
}

fn temp_string(project_root: &Path, key: &str, fallback: &str) -> String {
    temp_config(project_root)
        .and_then(|config| {
            config
                .get(key)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

fn temp_bool(project_root: &Path, key: &str) -> bool {
    temp_config(project_root)
        .and_then(|config| config.get(key).and_then(Value::as_bool))
        .unwrap_or(false)
}

/// True when a family matches a category, tag, or date filter.
pub fn family_matches_meta(family: &IconFamily, kind: &str, value: &str) -> bool {
    let needle = value.trim();
    if needle.is_empty() {
        return false;
    }
    match kind {
        "category" => family
            .categories
            .iter()
            .any(|item| item.eq_ignore_ascii_case(needle)),
        "tag" => family
            .tags
            .iter()
            .any(|item| item.eq_ignore_ascii_case(needle)),
        "date" => family.date.trim().eq_ignore_ascii_case(needle),
        _ => false,
    }
}

/// Parse keyword lines the same way Python `parse_keywords_text` does.
pub fn parse_keywords_text(text: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for raw in text.lines() {
        let mut line = raw.trim();
        if line.is_empty() || line.starts_with("```") {
            continue;
        }
        if let Some(rest) = line
            .strip_prefix("- ")
            .or_else(|| line.strip_prefix("* "))
            .or_else(|| line.strip_prefix("+ "))
        {
            line = rest.trim();
        } else if let Some((prefix, rest)) = line.split_once(' ') {
            let digits = prefix.trim_end_matches(['.', ')']);
            if !digits.is_empty() && digits.chars().all(|ch| ch.is_ascii_digit()) {
                line = rest.trim();
            }
        }
        line = line.trim_matches(['"', '\'']);
        if line.is_empty() {
            continue;
        }
        let key = line.to_lowercase();
        if seen.insert(key) {
            out.push(line.to_string());
        }
    }
    out
}

/// Extra YAML fields shown on the icon edit form.
#[derive(Clone, Debug, Default)]
pub struct FamilyNoteMeta {
    pub author: String,
    pub author_email: String,
    pub license: String,
    pub license_url: String,
    pub permalink: String,
    pub permalink_source: String,
    pub lang: String,
}

/// Read YAML metadata for one note-family icon.
pub fn family_note_meta(project_root: &Path, family_id: &str) -> Result<FamilyNoteMeta> {
    let root = last_folder(project_root).context("No icons folder open")?;
    let snap = snapshot(project_root, &root)?;
    let family = snap
        .family(family_id)
        .with_context(|| format!("Icon `{family_id}` was not found"))?;
    let md_path = root.join(&family.folder).join(format!("{family_id}.md"));
    let text = std::fs::read_to_string(&md_path)
        .with_context(|| format!("Failed to read {}", md_path.display()))?;
    Ok(FamilyNoteMeta {
        author: yaml_scalar(&text, "author"),
        author_email: yaml_scalar(&text, "author-email"),
        license: yaml_scalar(&text, "license"),
        license_url: yaml_scalar(&text, "license-url"),
        permalink: yaml_scalar(&text, "permalink"),
        permalink_source: yaml_scalar(&text, "permalink-source"),
        lang: yaml_scalar(&text, "lang"),
    })
}

/// Rewrite note title, date, category, and tags, then rebuild the catalog.
pub fn update_family_meta(
    project_root: &Path,
    family_id: &str,
    title: &str,
    date: &str,
    category: &str,
    tags: &[String],
) -> Result<IconsSnapshot> {
    update_family_note_meta(project_root, family_id, title, date, category, tags, None)
}

/// Rewrite note metadata, including author, license, and permalinks.
pub fn update_family_note_meta(
    project_root: &Path,
    family_id: &str,
    title: &str,
    date: &str,
    category: &str,
    tags: &[String],
    extra: Option<&FamilyNoteMeta>,
) -> Result<IconsSnapshot> {
    let root = last_folder(project_root).context("No icons folder open")?;
    if !is_note_repo(&root) {
        anyhow::bail!("Editing icon notes works only with a note-folder icons repository");
    }
    let snap = snapshot(project_root, &root)?;
    let family = snap
        .family(family_id)
        .cloned()
        .with_context(|| format!("Icon `{family_id}` was not found"))?;
    let note_dir = root.join(&family.folder);
    let md_path = note_dir.join(format!("{family_id}.md"));
    let text = std::fs::read_to_string(&md_path)
        .with_context(|| format!("Failed to read {}", md_path.display()))?;
    let category = category.trim();
    let dest = if category.is_empty() {
        note_dir.clone()
    } else {
        root.join("icons").join(category).join(family_id)
    };
    if dest != note_dir && dest.exists() {
        anyhow::bail!("Destination already exists: {}", dest.display());
    }
    let rewritten = rewrite_note_fields(&text, title.trim(), date.trim(), category, tags, extra);
    std::fs::write(&md_path, rewritten)
        .with_context(|| format!("Failed to write {}", md_path.display()))?;
    if dest != note_dir {
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::rename(&note_dir, &dest)
            .with_context(|| format!("Failed to move {}", note_dir.display()))?;
    }
    rebuild_note_catalog(&root)?;
    snapshot(project_root, &root)
}

/// Replace keyword tags on a note family and rebuild the catalog.
pub fn update_family_tags(
    project_root: &Path,
    family_id: &str,
    tags: &[String],
) -> Result<IconsSnapshot> {
    let root = last_folder(project_root).context("No icons folder open")?;
    let snap = snapshot(project_root, &root)?;
    let family = snap
        .family(family_id)
        .with_context(|| format!("Icon `{family_id}` was not found"))?;
    update_family_meta(
        project_root,
        family_id,
        &family.title,
        &family.date,
        family.categories.first().map(String::as_str).unwrap_or(""),
        tags,
    )
}

fn yaml_scalar(text: &str, key: &str) -> String {
    let prefix = format!("{key}:");
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == "---" {
            continue;
        }
        if trimmed.starts_with('#') {
            break;
        }
        if let Some(value) = trimmed.strip_prefix(&prefix) {
            return value.trim().trim_matches('"').to_string();
        }
    }
    String::new()
}

fn rewrite_note_fields(
    text: &str,
    title: &str,
    date: &str,
    category: &str,
    tags: &[String],
    extra: Option<&FamilyNoteMeta>,
) -> String {
    let mut lines: Vec<String> = text.lines().map(ToOwned::to_owned).collect();
    if let Some(index) = lines.iter().position(|line| line.starts_with("# ")) {
        if !title.is_empty() {
            lines[index] = format!("# {title}");
        }
    }
    let Some(start) = lines.iter().position(|line| line.trim() == "---") else {
        return lines.join("\n") + "\n";
    };
    let Some(end) = lines
        .iter()
        .enumerate()
        .skip(start + 1)
        .find(|(_, line)| line.trim() == "---")
        .map(|(index, _)| index)
    else {
        return lines.join("\n") + "\n";
    };
    let mut block = lines[start + 1..end].to_vec();
    replace_scalar(&mut block, "date", date);
    let categories = if category.is_empty() {
        Vec::new()
    } else {
        vec![category.to_string()]
    };
    replace_list(&mut block, "categories", &categories);
    replace_list(&mut block, "tags", tags);
    if let Some(extra) = extra {
        replace_scalar(&mut block, "author", extra.author.trim());
        replace_scalar(&mut block, "author-email", extra.author_email.trim());
        replace_scalar(&mut block, "license", extra.license.trim());
        replace_scalar(&mut block, "license-url", extra.license_url.trim());
        replace_scalar(&mut block, "permalink", extra.permalink.trim());
        replace_scalar(
            &mut block,
            "permalink-source",
            extra.permalink_source.trim(),
        );
        replace_scalar(&mut block, "lang", extra.lang.trim());
    }
    lines.splice(start + 1..end, block);
    let mut out = lines.join("\n");
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

fn replace_scalar(block: &mut Vec<String>, key: &str, value: &str) {
    let prefix = format!("{key}:");
    if let Some(index) = block
        .iter()
        .position(|line| line.trim_start().starts_with(&prefix))
    {
        block[index] = format!("{key}: {value}");
    } else {
        block.push(format!("{key}: {value}"));
    }
}

fn replace_list(block: &mut Vec<String>, key: &str, values: &[String]) {
    let header = format!("{key}:");
    let start = block.iter().position(|line| line.trim() == header);
    let mut kept = Vec::new();
    if let Some(start) = start {
        let mut index = start + 1;
        while index < block.len() && block[index].trim_start().starts_with("- ") {
            index += 1;
        }
        kept.extend(block.drain(start..index));
        let _ = kept;
        let mut inserted = vec![header];
        for value in values {
            inserted.push(format!("- {value}"));
        }
        block.splice(start..start, inserted);
    } else {
        block.push(header);
        for value in values {
            block.push(format!("- {value}"));
        }
    }
}

fn folder_key(path: &Path) -> String {
    slash_path(&path.canonicalize().unwrap_or_else(|_| path.to_path_buf()))
}

/// Windows path without the `\\?\` prefix that `canonicalize` adds.
///
/// Python stores plain paths in the same config, so a prefixed path would look
/// like another folder there.
pub(crate) fn plain_path(path: &Path) -> PathBuf {
    if !cfg!(windows) {
        return path.to_path_buf();
    }
    let text = path.to_string_lossy().replace('/', "\\");
    if let Some(share) = text.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{share}"));
    }
    PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text))
}

/// Config form of a folder path: no verbatim prefix, forward slashes.
fn slash_path(path: &Path) -> String {
    plain_path(path).to_string_lossy().replace('\\', "/")
}

/// Move per-folder settings saved under `//?/D:/…` to the plain folder key.
fn drop_verbatim_folder_keys(project_root: &Path) {
    for name in [
        "vector_icons_icon_sizes",
        "vector_icons_last_icons",
        "vector_icons_favorites",
    ] {
        let map = temp_object(project_root, name);
        if let Some(cleaned) = without_verbatim_keys(map) {
            let _ = harrix_rslib::dev::config_update_value(
                name,
                Value::Object(cleaned),
                &crate::config::config_file_path(project_root),
                true,
            );
        }
    }
}

/// Map with plain folder keys, or `None` when nothing has to change.
///
/// A prefixed entry wins: it was written by the last run of this app.
fn without_verbatim_keys(
    map: serde_json::Map<String, Value>,
) -> Option<serde_json::Map<String, Value>> {
    let (prefixed, mut plain): (serde_json::Map<_, _>, serde_json::Map<_, _>) = map
        .into_iter()
        .partition(|(key, _)| key.starts_with("//?/"));
    if prefixed.is_empty() {
        return None;
    }
    for (key, value) in prefixed {
        plain.insert(slash_path(Path::new(&key)), value);
    }
    Some(plain)
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::{
        family_matches_meta, folder_matches, folder_prefixes, meta_counts, parse_keywords_text,
        without_verbatim_keys,
    };
    use crate::icons_model::{meta_key, IconFamily};
    use serde_json::json;

    #[test]
    fn keywords_drop_fences_and_duplicates() {
        assert_eq!(
            parse_keywords_text("- robot\nRobot\n```\n1. garage"),
            vec!["robot".to_string(), "garage".to_string()]
        );
    }

    #[test]
    fn meta_filter_matches_tag_and_date() {
        let family = IconFamily {
            tags: vec!["Robot".into()],
            date: "2024-01-02".into(),
            categories: vec!["Objects".into()],
            ..IconFamily::default()
        };
        assert!(family_matches_meta(&family, "tag", "robot"));
        assert!(family_matches_meta(&family, "date", "2024-01-02"));
        assert!(family_matches_meta(&family, "category", "objects"));
        assert!(!family_matches_meta(&family, "tag", "car"));
    }

    #[test]
    fn folder_filter_stops_at_the_folder_name() {
        assert!(folder_matches(
            "icons/fiction/fiction__ufo",
            "icons/fiction"
        ));
        assert!(folder_matches("icons/fiction", "icons/fiction"));
        assert!(!folder_matches(
            "icons/fiction_robot/fiction_robot__marvin",
            "icons/fiction"
        ));
    }

    #[test]
    fn folder_tree_omits_icon_folders_in_note_repositories() {
        let folders = ["icons/flag/flag__russia", "icons/building/building__house"];
        assert_eq!(
            folder_prefixes(folders.into_iter(), true),
            ["icons", "icons/building", "icons/flag"]
        );
        assert_eq!(
            folder_prefixes(["b-x", "b/c", "b"].into_iter(), false),
            ["b", "b/c", "b-x"]
        );
    }

    #[test]
    fn meta_counts_ignore_case_and_repeats_in_one_icon() {
        let family = |tags: &[&str]| IconFamily {
            tags: tags.iter().map(|tag| (*tag).to_string()).collect(),
            ..IconFamily::default()
        };
        let counts = meta_counts(&[family(&["House", "house"]), family(&["house"])]);
        assert_eq!(counts.get(&meta_key("tag", "HOUSE")), Some(&2));
    }

    #[cfg(windows)]
    #[test]
    fn verbatim_folder_keys_move_to_plain_ones() {
        let map = json!({"D:/icons": 160, "//?/D:/icons": 176, "D:/other": 64});
        let cleaned = without_verbatim_keys(map.as_object().cloned().unwrap()).unwrap();
        assert_eq!(json!(cleaned), json!({"D:/icons": 176, "D:/other": 64}));
        assert!(without_verbatim_keys(cleaned).is_none());
    }
}
