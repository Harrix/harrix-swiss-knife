//! Chrome ↔ Yandex bookmark sync.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use gpui_kit::*;
use md5::{Digest, Md5};
use serde_json::{json, Map, Value};

use crate::dev::dialogs::{self, DialogResult};

use super::{load_config, local_app_data, process_running, resolve_backup_dir, show_now};

const ROOT_KEYS: [&str; 3] = ["bookmark_bar", "other", "synced"];
const REPORT_LIMIT: usize = 40;
const BULK_SOURCES: usize = 2;
const BULK_URLS: usize = 5;

pub fn run_action(cx: &mut App, root: PathBuf, dark: bool) {
    cx.spawn(async move |cx| {
        let result = cx
            .background_executor()
            .spawn(async move { build_plan(&root) })
            .await;
        let _ = cx.update(|cx| after_plan(cx, dark, result));
    })
    .detach();
}

fn after_plan(cx: &mut App, dark: bool, result: Result<SyncPlan, String>) {
    let plan = match result {
        Ok(plan) => plan,
        Err(err) => {
            show_now(
                cx,
                dark,
                "Sync Chrome and Yandex bookmarks",
                format!("❌ {err}"),
            );
            return;
        }
    };
    let report = format_report(&plan, false);
    if !plan.has_writes() {
        let _ = persist_snapshot(&plan);
        show_now(cx, dark, "Sync Chrome and Yandex bookmarks", report);
        return;
    }
    crate::text_result::show_text(cx, dark, "Sync Chrome and Yandex bookmarks", &report);
    let plan_for_apply = plan.clone();
    dialogs::open_yes_no(
        cx,
        dark,
        "Sync Chrome and Yandex bookmarks",
        "Apply bookmark writes to both browsers? Cancel closes without writing.",
        move |cx, result| {
            if !matches!(result, DialogResult::Yes) {
                return;
            }
            wait_browsers_then_apply(cx, dark, plan_for_apply.clone());
        },
    );
}

fn wait_browsers_then_apply(cx: &mut App, dark: bool, plan: SyncPlan) {
    let running = running_browsers();
    if running.is_empty() {
        apply_and_show(cx, dark, plan);
        return;
    }
    let names = running.join(", ");
    dialogs::open_yes_no(
        cx,
        dark,
        "Close browsers",
        &format!(
            "Close {names}, then click OK to continue sync.\n\nCancel aborts without writing."
        ),
        move |cx, result| {
            if matches!(result, DialogResult::Yes) {
                wait_browsers_then_apply(cx, dark, plan);
            }
        },
    );
}

fn apply_and_show(cx: &mut App, dark: bool, mut plan: SyncPlan) {
    match apply_plan(&mut plan) {
        Ok(_) => crate::text_result::show_result(
            cx,
            dark,
            "Sync Chrome and Yandex bookmarks",
            &format_report(&plan, true),
            plan.backup_path.as_ref().and_then(|path| {
                path.parent()
                    .map(Path::to_path_buf)
                    .or_else(|| Some(path.clone()))
            }),
        ),
        Err(err) => show_now(
            cx,
            dark,
            "Sync Chrome and Yandex bookmarks",
            format!("❌ {err}"),
        ),
    }
}

#[derive(Clone)]
struct BookmarkEntry {
    url: String,
    name: String,
    root: String,
    folder_path: Vec<String>,
    date_modified: String,
}

#[derive(Clone, PartialEq, Eq)]
struct ChildRef {
    kind: String,
    value: String,
}

#[derive(Clone)]
struct FolderOrder {
    root: String,
    folder_path: Vec<String>,
    children: Vec<ChildRef>,
}

#[derive(Clone)]
struct SnapshotLocation {
    root: String,
    folder_path: Vec<String>,
    name: String,
}

#[derive(Clone, Default)]
struct SnapshotState {
    urls: HashSet<String>,
    chrome_locations: HashMap<String, SnapshotLocation>,
    yandex_locations: HashMap<String, SnapshotLocation>,
    chrome_orders: HashMap<(String, Vec<String>), Vec<ChildRef>>,
    yandex_orders: HashMap<(String, Vec<String>), Vec<ChildRef>>,
}

#[derive(Clone)]
struct SyncPlan {
    chrome_path: PathBuf,
    yandex_path: PathBuf,
    snapshot_file: PathBuf,
    first_run: bool,
    chrome_data: Value,
    yandex_data: Value,
    add_to_chrome: Vec<BookmarkEntry>,
    add_to_yandex: Vec<BookmarkEntry>,
    delete_from_chrome: Vec<String>,
    delete_from_yandex: Vec<String>,
    move_in_chrome: Vec<BookmarkEntry>,
    move_in_yandex: Vec<BookmarkEntry>,
    reorder_in_chrome: Vec<FolderOrder>,
    reorder_in_yandex: Vec<FolderOrder>,
    remove_empty_in_chrome: Vec<(String, Vec<String>)>,
    remove_empty_in_yandex: Vec<(String, Vec<String>)>,
    backup_path: Option<PathBuf>,
    browsers_running: Vec<String>,
}

impl SyncPlan {
    fn has_writes(&self) -> bool {
        !self.add_to_chrome.is_empty()
            || !self.add_to_yandex.is_empty()
            || !self.delete_from_chrome.is_empty()
            || !self.delete_from_yandex.is_empty()
            || !self.move_in_chrome.is_empty()
            || !self.move_in_yandex.is_empty()
            || !self.reorder_in_chrome.is_empty()
            || !self.reorder_in_yandex.is_empty()
            || !self.remove_empty_in_chrome.is_empty()
            || !self.remove_empty_in_yandex.is_empty()
    }
}

fn build_plan(root: &Path) -> Result<SyncPlan, String> {
    let chrome = chrome_path();
    let yandex = yandex_path();
    let snap = snapshot_path();
    if !chrome.is_file() {
        return Err(format!("Chrome Bookmarks not found: {}", chrome.display()));
    }
    if !yandex.is_file() {
        return Err(format!("Yandex Bookmarks not found: {}", yandex.display()));
    }
    let chrome_data = load_bookmarks(&chrome)?;
    let yandex_data = load_bookmarks(&yandex)?;
    let chrome_map = flatten_bookmarks(&chrome_data);
    let yandex_map = flatten_bookmarks(&yandex_data);
    let chrome_urls: HashSet<String> = chrome_map.keys().cloned().collect();
    let yandex_urls: HashSet<String> = yandex_map.keys().cloned().collect();
    let state = load_snapshot(&snap);
    let previous = state.urls.clone();
    let first_run = previous.is_empty();
    let mut add_to_chrome = Vec::new();
    let mut add_to_yandex = Vec::new();
    let mut delete_from_chrome = Vec::new();
    let mut delete_from_yandex = Vec::new();
    let mut deleted_either = HashSet::new();
    if first_run {
        let mut only_chrome: Vec<_> = chrome_urls.difference(&yandex_urls).cloned().collect();
        only_chrome.sort();
        add_to_yandex.extend(
            only_chrome
                .into_iter()
                .filter_map(|url| chrome_map.get(&url).cloned()),
        );
        let mut only_yandex: Vec<_> = yandex_urls.difference(&chrome_urls).cloned().collect();
        only_yandex.sort();
        add_to_chrome.extend(
            only_yandex
                .into_iter()
                .filter_map(|url| yandex_map.get(&url).cloned()),
        );
    } else {
        let chrome_deleted: HashSet<_> = previous.difference(&chrome_urls).cloned().collect();
        let yandex_deleted: HashSet<_> = previous.difference(&yandex_urls).cloned().collect();
        let chrome_added: HashSet<_> = chrome_urls.difference(&previous).cloned().collect();
        let yandex_added: HashSet<_> = yandex_urls.difference(&previous).cloned().collect();
        let mut del_y: Vec<_> = chrome_deleted
            .iter()
            .filter(|url| yandex_urls.contains(*url))
            .cloned()
            .collect();
        del_y.sort();
        delete_from_yandex = del_y;
        let mut del_c: Vec<_> = yandex_deleted
            .iter()
            .filter(|url| chrome_urls.contains(*url))
            .cloned()
            .collect();
        del_c.sort();
        delete_from_chrome = del_c;
        deleted_either = chrome_deleted.union(&yandex_deleted).cloned().collect();
        let mut chrome_added_sorted: Vec<_> = chrome_added.into_iter().collect();
        chrome_added_sorted.sort();
        for url in chrome_added_sorted {
            if deleted_either.contains(&url) {
                continue;
            }
            if !yandex_urls.contains(&url) {
                if let Some(entry) = chrome_map.get(&url) {
                    add_to_yandex.push(entry.clone());
                }
            }
        }
        let mut yandex_added_sorted: Vec<_> = yandex_added.into_iter().collect();
        yandex_added_sorted.sort();
        for url in yandex_added_sorted {
            if deleted_either.contains(&url) {
                continue;
            }
            if !chrome_urls.contains(&url) {
                if let Some(entry) = yandex_map.get(&url) {
                    add_to_chrome.push(entry.clone());
                }
            }
        }
    }
    let (move_in_chrome, move_in_yandex) =
        plan_moves(&chrome_map, &yandex_map, &state, &deleted_either);
    let (reorder_in_chrome, reorder_in_yandex) = plan_orders(&chrome_data, &yandex_data, &state);
    let mut chrome_copy = chrome_data.clone();
    let mut yandex_copy = yandex_data.clone();
    let (remove_empty_in_chrome, remove_empty_in_yandex) = commit_tree(
        &mut chrome_copy,
        &mut yandex_copy,
        &delete_from_chrome,
        &delete_from_yandex,
        &move_in_chrome,
        &move_in_yandex,
        &add_to_chrome,
        &add_to_yandex,
        &reorder_in_chrome,
        &reorder_in_yandex,
    );
    let _ = root;
    Ok(SyncPlan {
        chrome_path: chrome,
        yandex_path: yandex,
        snapshot_file: snap,
        first_run,
        chrome_data,
        yandex_data,
        add_to_chrome,
        add_to_yandex,
        delete_from_chrome,
        delete_from_yandex,
        move_in_chrome,
        move_in_yandex,
        reorder_in_chrome,
        reorder_in_yandex,
        remove_empty_in_chrome,
        remove_empty_in_yandex,
        backup_path: None,
        browsers_running: running_browsers(),
    })
}

fn apply_plan(plan: &mut SyncPlan) -> Result<Vec<PathBuf>, String> {
    let running = running_browsers();
    if !running.is_empty() {
        return Err(
            "Close Google Chrome and Yandex Browser before applying bookmark changes".into(),
        );
    }
    let backup = create_backup(plan)?;
    plan.backup_path = Some(backup.clone());
    commit_tree(
        &mut plan.chrome_data,
        &mut plan.yandex_data,
        &plan.delete_from_chrome,
        &plan.delete_from_yandex,
        &plan.move_in_chrome,
        &plan.move_in_yandex,
        &plan.add_to_chrome,
        &plan.add_to_yandex,
        &plan.reorder_in_chrome,
        &plan.reorder_in_yandex,
    );
    write_bookmarks(&plan.chrome_path, &plan.chrome_data)?;
    write_bookmarks(&plan.yandex_path, &plan.yandex_data)?;
    persist_snapshot(plan)?;
    Ok(vec![
        backup,
        plan.chrome_path.clone(),
        plan.yandex_path.clone(),
        plan.snapshot_file.clone(),
    ])
}

fn persist_snapshot(plan: &SyncPlan) -> Result<PathBuf, String> {
    save_snapshot(
        &flatten_bookmarks(&plan.chrome_data),
        &flatten_bookmarks(&plan.yandex_data),
        &plan.snapshot_file,
        &collect_orders(&plan.chrome_data),
        &collect_orders(&plan.yandex_data),
    )
}

fn format_report(plan: &SyncPlan, applied: bool) -> String {
    let add_chrome = plan.add_to_chrome.len();
    let add_yandex = plan.add_to_yandex.len();
    let del_chrome = plan.delete_from_chrome.len();
    let del_yandex = plan.delete_from_yandex.len();
    let move_chrome = plan.move_in_chrome.len();
    let move_yandex = plan.move_in_yandex.len();
    let order_chrome = plan.reorder_in_chrome.len();
    let order_yandex = plan.reorder_in_yandex.len();
    let empty_chrome = plan.remove_empty_in_chrome.len();
    let empty_yandex = plan.remove_empty_in_yandex.len();
    let total = add_chrome
        + add_yandex
        + del_chrome
        + del_yandex
        + move_chrome
        + move_yandex
        + order_chrome
        + order_yandex
        + empty_chrome
        + empty_yandex;
    if applied {
        let mut lines = vec![
            "Status: applied".into(),
            String::new(),
            "Summary:".into(),
            format!("  Copied to Chrome (from Yandex): {add_chrome}"),
            format!("  Copied to Yandex (from Chrome): {add_yandex}"),
            format!("  Deleted from Chrome: {del_chrome}"),
            format!("  Deleted from Yandex: {del_yandex}"),
            format!("  Moved in Chrome: {move_chrome}"),
            format!("  Moved in Yandex: {move_yandex}"),
            format!("  Reordered in Chrome: {order_chrome}"),
            format!("  Reordered in Yandex: {order_yandex}"),
            format!("  Removed empty folders in Chrome: {empty_chrome}"),
            format!("  Removed empty folders in Yandex: {empty_yandex}"),
            format!("  Total bookmark changes: {total}"),
            String::new(),
        ];
        if let Some(backup) = &plan.backup_path {
            lines.push(format!("Backup: {}", backup.display()));
        }
        lines.push(format!(
            "Snapshot updated: {}",
            plan.snapshot_file.display()
        ));
        return lines.join("\n");
    }
    let mut lines = vec![
        "Status: preview (not written yet)".into(),
        String::new(),
        "Summary:".into(),
        format!("  Will copy to Chrome (from Yandex): {add_chrome}"),
        format!("  Will copy to Yandex (from Chrome): {add_yandex}"),
        format!("  Will delete from Chrome: {del_chrome}"),
        format!("  Will delete from Yandex: {del_yandex}"),
        format!("  Will move in Chrome: {move_chrome}"),
        format!("  Will move in Yandex: {move_yandex}"),
        format!("  Will reorder in Chrome: {order_chrome}"),
        format!("  Will reorder in Yandex: {order_yandex}"),
        format!("  Will remove empty folders in Chrome: {empty_chrome}"),
        format!("  Will remove empty folders in Yandex: {empty_yandex}"),
        format!("  Total bookmark changes: {total}"),
        String::new(),
    ];
    if plan.first_run {
        lines.push("Mode: first sync — merge missing URLs, then align folders and order, and remove empty folders.".into());
    } else {
        lines.push(
            "Mode: sync additions, deletions, folder moves, child order, and empty folders.".into(),
        );
    }
    lines.push(String::new());
    if plan.browsers_running.is_empty() {
        lines.push("Browsers: appear closed.".into());
    } else {
        lines.push(format!(
            "Close before Apply: {}",
            plan.browsers_running.join(", ")
        ));
    }
    lines.push("Leave both browsers closed until you confirm the new folders loaded.".into());
    lines.push("Browser account sync can put bookmarks back after Apply.".into());
    lines.push(String::new());
    push_entries(&mut lines, "Copy to Chrome", &plan.add_to_chrome);
    push_entries(&mut lines, "Copy to Yandex", &plan.add_to_yandex);
    push_urls(&mut lines, "Delete from Chrome", &plan.delete_from_chrome);
    push_urls(&mut lines, "Delete from Yandex", &plan.delete_from_yandex);
    push_entries(&mut lines, "Move in Chrome", &plan.move_in_chrome);
    push_entries(&mut lines, "Move in Yandex", &plan.move_in_yandex);
    push_orders(&mut lines, "Reorder in Chrome", &plan.reorder_in_chrome);
    push_orders(&mut lines, "Reorder in Yandex", &plan.reorder_in_yandex);
    push_empty(
        &mut lines,
        "Remove empty folders in Chrome",
        &plan.remove_empty_in_chrome,
    );
    push_empty(
        &mut lines,
        "Remove empty folders in Yandex",
        &plan.remove_empty_in_yandex,
    );
    if !plan.has_writes() {
        lines.push("Nothing to apply — bookmarks already match.".into());
    } else {
        lines.push("Click Apply to write both Bookmarks files and update the snapshot.".into());
        lines.push("Cancel closes without writing.".into());
    }
    lines.join("\n")
}

fn push_entries(lines: &mut Vec<String>, title: &str, entries: &[BookmarkEntry]) {
    if entries.is_empty() {
        return;
    }
    lines.push(format!("{title} ({}):", entries.len()));
    for entry in entries.iter().take(REPORT_LIMIT) {
        let folder = if entry.folder_path.is_empty() {
            "(root)".into()
        } else {
            entry.folder_path.join("/")
        };
        let name = if entry.name.is_empty() {
            &entry.url
        } else {
            &entry.name
        };
        lines.push(format!("  [{}/{}] {name}", entry.root, folder));
        lines.push(format!("    {}", entry.url));
    }
    if entries.len() > REPORT_LIMIT {
        lines.push(format!("  … and {} more", entries.len() - REPORT_LIMIT));
    }
    lines.push(String::new());
}

fn push_urls(lines: &mut Vec<String>, title: &str, urls: &[String]) {
    if urls.is_empty() {
        return;
    }
    lines.push(format!("{title} ({}):", urls.len()));
    lines.extend(urls.iter().take(REPORT_LIMIT).map(|url| format!("  {url}")));
    if urls.len() > REPORT_LIMIT {
        lines.push(format!("  … and {} more", urls.len() - REPORT_LIMIT));
    }
    lines.push(String::new());
}

fn push_orders(lines: &mut Vec<String>, title: &str, orders: &[FolderOrder]) {
    if orders.is_empty() {
        return;
    }
    lines.push(format!("{title} ({}):", orders.len()));
    for order in orders.iter().take(REPORT_LIMIT) {
        let folder = if order.folder_path.is_empty() {
            "(root)".into()
        } else {
            order.folder_path.join("/")
        };
        lines.push(format!(
            "  [{}/{}] {} child(ren)",
            order.root,
            folder,
            order.children.len()
        ));
    }
    if orders.len() > REPORT_LIMIT {
        lines.push(format!("  … and {} more", orders.len() - REPORT_LIMIT));
    }
    lines.push(String::new());
}

fn push_empty(lines: &mut Vec<String>, title: &str, folders: &[(String, Vec<String>)]) {
    if folders.is_empty() {
        return;
    }
    lines.push(format!("{title} ({}):", folders.len()));
    for (root, path) in folders.iter().take(REPORT_LIMIT) {
        let folder = if path.is_empty() {
            "(root)".into()
        } else {
            path.join("/")
        };
        lines.push(format!("  [{root}/{folder}]"));
    }
    if folders.len() > REPORT_LIMIT {
        lines.push(format!("  … and {} more", folders.len() - REPORT_LIMIT));
    }
    lines.push(String::new());
}

fn commit_tree(
    chrome: &mut Value,
    yandex: &mut Value,
    delete_from_chrome: &[String],
    delete_from_yandex: &[String],
    move_in_chrome: &[BookmarkEntry],
    move_in_yandex: &[BookmarkEntry],
    add_to_chrome: &[BookmarkEntry],
    add_to_yandex: &[BookmarkEntry],
    reorder_in_chrome: &[FolderOrder],
    reorder_in_yandex: &[FolderOrder],
) -> (Vec<(String, Vec<String>)>, Vec<(String, Vec<String>)>) {
    remove_urls(chrome, delete_from_chrome);
    remove_urls(yandex, delete_from_yandex);
    relocate_entries(chrome, move_in_chrome);
    relocate_entries(yandex, move_in_yandex);
    add_entries(chrome, add_to_chrome);
    add_entries(yandex, add_to_yandex);
    let mut removed_chrome = prune_empty(chrome);
    let mut removed_yandex = prune_empty(yandex);
    for order in reorder_in_chrome {
        reorder_folder(chrome, &order.root, &order.folder_path, &order.children);
    }
    for order in reorder_in_yandex {
        reorder_folder(yandex, &order.root, &order.folder_path, &order.children);
    }
    removed_chrome.extend(prune_empty(chrome));
    removed_yandex.extend(prune_empty(yandex));
    (removed_chrome, removed_yandex)
}

fn plan_moves(
    chrome_map: &HashMap<String, BookmarkEntry>,
    yandex_map: &HashMap<String, BookmarkEntry>,
    state: &SnapshotState,
    deleted: &HashSet<String>,
) -> (Vec<BookmarkEntry>, Vec<BookmarkEntry>) {
    let mut pending = Vec::new();
    let mut yandex_only_sources: HashMap<(String, Vec<String>), HashSet<(String, Vec<String>)>> =
        HashMap::new();
    let mut chrome_only_sources: HashMap<(String, Vec<String>), HashSet<(String, Vec<String>)>> =
        HashMap::new();
    let mut yandex_only_count: HashMap<(String, Vec<String>), usize> = HashMap::new();
    let mut chrome_only_count: HashMap<(String, Vec<String>), usize> = HashMap::new();
    let mut urls: Vec<_> = chrome_map
        .keys()
        .filter(|url| yandex_map.contains_key(*url))
        .cloned()
        .collect();
    urls.sort();
    for url in urls {
        if deleted.contains(&url) {
            continue;
        }
        let chrome_entry = chrome_map[&url].clone();
        let yandex_entry = yandex_map[&url].clone();
        let chrome_loc = (chrome_entry.root.clone(), chrome_entry.folder_path.clone());
        let yandex_loc = (yandex_entry.root.clone(), yandex_entry.folder_path.clone());
        let snap_chrome = state.chrome_locations.get(&url);
        let snap_yandex = state.yandex_locations.get(&url);
        let chrome_loc_changed = snap_chrome
            .is_some_and(|loc| chrome_loc != (loc.root.clone(), loc.folder_path.clone()));
        let yandex_loc_changed = snap_yandex
            .is_some_and(|loc| yandex_loc != (loc.root.clone(), loc.folder_path.clone()));
        let chrome_name_changed =
            snap_chrome.is_some_and(|loc| !loc.name.is_empty() && chrome_entry.name != loc.name);
        let yandex_name_changed =
            snap_yandex.is_some_and(|loc| !loc.name.is_empty() && yandex_entry.name != loc.name);
        let chrome_changed = chrome_loc_changed || chrome_name_changed;
        let yandex_changed = yandex_loc_changed || yandex_name_changed;
        if chrome_loc == yandex_loc && chrome_entry.name == yandex_entry.name {
            continue;
        }
        pending.push((
            chrome_entry.clone(),
            yandex_entry.clone(),
            chrome_changed,
            yandex_changed,
        ));
        if yandex_loc_changed && !chrome_changed {
            if let Some(snap) = snap_chrome {
                yandex_only_sources
                    .entry(yandex_loc.clone())
                    .or_default()
                    .insert((snap.root.clone(), snap.folder_path.clone()));
                *yandex_only_count.entry(yandex_loc).or_default() += 1;
            }
        } else if chrome_loc_changed && !yandex_changed {
            if let Some(snap) = snap_yandex {
                chrome_only_sources
                    .entry(chrome_loc.clone())
                    .or_default()
                    .insert((snap.root.clone(), snap.folder_path.clone()));
                *chrome_only_count.entry(chrome_loc).or_default() += 1;
            }
        }
    }
    let yandex_bulk: HashSet<_> = yandex_only_sources
        .iter()
        .filter(|(dest, sources)| {
            sources.len() >= BULK_SOURCES
                && yandex_only_count.get(*dest).copied().unwrap_or(0) >= BULK_URLS
        })
        .map(|(dest, _)| dest.clone())
        .collect();
    let chrome_bulk: HashSet<_> = chrome_only_sources
        .iter()
        .filter(|(dest, sources)| {
            sources.len() >= BULK_SOURCES
                && chrome_only_count.get(*dest).copied().unwrap_or(0) >= BULK_URLS
        })
        .map(|(dest, _)| dest.clone())
        .collect();
    let mut move_chrome = Vec::new();
    let mut move_yandex = Vec::new();
    for (chrome_entry, yandex_entry, chrome_changed, yandex_changed) in pending {
        let chrome_loc = (chrome_entry.root.clone(), chrome_entry.folder_path.clone());
        let yandex_loc = (yandex_entry.root.clone(), yandex_entry.folder_path.clone());
        if chrome_changed && !yandex_changed {
            if chrome_bulk.contains(&chrome_loc) {
                move_chrome.push(yandex_entry);
            } else {
                move_yandex.push(chrome_entry);
            }
        } else if yandex_changed && !chrome_changed {
            if yandex_bulk.contains(&yandex_loc) {
                move_yandex.push(chrome_entry);
            } else {
                move_chrome.push(yandex_entry);
            }
        } else if chrome_changed && yandex_changed {
            if prefer_yandex(&chrome_entry, &yandex_entry) {
                move_chrome.push(yandex_entry);
            } else {
                move_yandex.push(chrome_entry);
            }
        } else if chrome_loc == yandex_loc && chrome_entry.name != yandex_entry.name {
            move_yandex.push(chrome_entry);
        } else if stale_winner(&chrome_entry, &yandex_entry) == "yandex" {
            move_chrome.push(yandex_entry);
        } else {
            move_yandex.push(chrome_entry);
        }
    }
    (move_chrome, move_yandex)
}

fn plan_orders(
    chrome_data: &Value,
    yandex_data: &Value,
    state: &SnapshotState,
) -> (Vec<FolderOrder>, Vec<FolderOrder>) {
    let chrome_orders = collect_orders(chrome_data);
    let yandex_orders = collect_orders(yandex_data);
    let mut keys: Vec<_> = chrome_orders
        .keys()
        .chain(yandex_orders.keys())
        .cloned()
        .collect();
    keys.sort();
    keys.dedup();
    let mut reorder_chrome = Vec::new();
    let mut reorder_yandex = Vec::new();
    for key in keys {
        let chrome_raw = chrome_orders.get(&key);
        let yandex_raw = yandex_orders.get(&key);
        if let (Some(chrome_raw), Some(yandex_raw)) = (chrome_raw, yandex_raw) {
            let chrome_order = without_empty(&chrome_orders, &key, chrome_raw);
            let yandex_order = without_empty(&yandex_orders, &key, yandex_raw);
            if chrome_order == yandex_order {
                continue;
            }
            let winner = order_winner(
                &key,
                &chrome_order,
                &yandex_order,
                &folder_modified(chrome_data, &key.0, &key.1),
                &folder_modified(yandex_data, &key.0, &key.1),
                state,
            );
            let desired = if winner == "chrome" {
                chrome_order
            } else {
                yandex_order
            };
            let order = FolderOrder {
                root: key.0.clone(),
                folder_path: key.1.clone(),
                children: desired,
            };
            if winner == "chrome" {
                reorder_yandex.push(order);
            } else {
                reorder_chrome.push(order);
            }
            continue;
        }
        let (source_orders, source_raw, to_yandex) = if let Some(raw) = chrome_raw {
            (&chrome_orders, raw, true)
        } else if let Some(raw) = yandex_raw {
            (&yandex_orders, raw, false)
        } else {
            continue;
        };
        let desired = without_empty(source_orders, &key, source_raw);
        if desired.is_empty() {
            continue;
        }
        let order = FolderOrder {
            root: key.0.clone(),
            folder_path: key.1.clone(),
            children: desired,
        };
        if to_yandex {
            reorder_yandex.push(order);
        } else {
            reorder_chrome.push(order);
        }
    }
    (reorder_chrome, reorder_yandex)
}

fn order_winner(
    key: &(String, Vec<String>),
    chrome_order: &[ChildRef],
    yandex_order: &[ChildRef],
    chrome_modified: &str,
    yandex_modified: &str,
    state: &SnapshotState,
) -> &'static str {
    let chrome_baseline = state
        .chrome_orders
        .get(key)
        .map(|snap| without_empty_snap(&state.chrome_orders, key, snap));
    let yandex_baseline = state
        .yandex_orders
        .get(key)
        .map(|snap| without_empty_snap(&state.yandex_orders, key, snap));
    let chrome_changed = chrome_baseline
        .as_ref()
        .is_some_and(|base| chrome_order != base.as_slice());
    let yandex_changed = yandex_baseline
        .as_ref()
        .is_some_and(|base| yandex_order != base.as_slice());
    if chrome_changed && !yandex_changed {
        return "chrome";
    }
    if yandex_changed && !chrome_changed {
        return "yandex";
    }
    if timestamp(yandex_modified) > timestamp(chrome_modified) {
        "yandex"
    } else {
        "chrome"
    }
}

fn without_empty(
    orders: &HashMap<(String, Vec<String>), Vec<ChildRef>>,
    key: &(String, Vec<String>),
    children: &[ChildRef],
) -> Vec<ChildRef> {
    children
        .iter()
        .filter(|child| {
            child.kind != "folder"
                || subtree_has_url(orders, &key.0, &{
                    let mut path = key.1.clone();
                    path.push(child.value.clone());
                    path
                })
        })
        .cloned()
        .collect()
}

fn without_empty_snap(
    orders: &HashMap<(String, Vec<String>), Vec<ChildRef>>,
    key: &(String, Vec<String>),
    children: &[ChildRef],
) -> Vec<ChildRef> {
    without_empty(orders, key, children)
}

fn subtree_has_url(
    orders: &HashMap<(String, Vec<String>), Vec<ChildRef>>,
    root: &str,
    path: &[String],
) -> bool {
    let Some(children) = orders.get(&(root.to_string(), path.to_vec())) else {
        return false;
    };
    children.iter().any(|child| {
        child.kind == "url" || {
            let mut next = path.to_vec();
            next.push(child.value.clone());
            child.kind == "folder" && subtree_has_url(orders, root, &next)
        }
    })
}

fn prefer_yandex(chrome: &BookmarkEntry, yandex: &BookmarkEntry) -> bool {
    timestamp(&yandex.date_modified) > timestamp(&chrome.date_modified)
}

fn stale_winner(chrome: &BookmarkEntry, yandex: &BookmarkEntry) -> &'static str {
    if chrome.root == yandex.root {
        if is_prefix(&yandex.folder_path, &chrome.folder_path) {
            return "chrome";
        }
        if is_prefix(&chrome.folder_path, &yandex.folder_path) {
            return "yandex";
        }
    }
    if prefer_yandex(chrome, yandex) {
        "yandex"
    } else {
        "chrome"
    }
}

fn is_prefix(shorter: &[String], longer: &[String]) -> bool {
    shorter.len() < longer.len() && longer.starts_with(shorter)
}

fn timestamp(value: &str) -> i64 {
    value.parse().unwrap_or(0)
}

fn load_bookmarks(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|err| err.to_string())?;
    let data: Value = serde_json::from_str(&text).map_err(|err| err.to_string())?;
    if data.get("roots").is_none() {
        return Err(format!("Invalid Bookmarks file: {}", path.display()));
    }
    Ok(data)
}

fn write_bookmarks(path: &Path, data: &Value) -> Result<(), String> {
    let mut payload = data.clone();
    if let Some(obj) = payload.as_object_mut() {
        obj.insert("checksum".into(), Value::String(String::new()));
    }
    let body = dump_indent3(&payload);
    let checksum = format!("{:x}", Md5::digest(body.as_bytes()));
    if let Some(obj) = payload.as_object_mut() {
        obj.insert("checksum".into(), Value::String(checksum));
    }
    let text = dump_indent3(&payload) + "\n";
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(|err| err.to_string())?;
    std::fs::rename(&tmp, path).map_err(|err| err.to_string())?;
    Ok(())
}

fn dump_indent3(value: &Value) -> String {
    let mut buf = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b"   ");
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, formatter);
    serde::Serialize::serialize(value, &mut ser).ok();
    String::from_utf8(buf).unwrap_or_default()
}

fn flatten_bookmarks(data: &Value) -> HashMap<String, BookmarkEntry> {
    let mut out = HashMap::new();
    let Some(roots) = data.get("roots").and_then(Value::as_object) else {
        return out;
    };
    for root in ROOT_KEYS {
        if let Some(node) = roots.get(root) {
            walk_bookmarks(node, root, &[], &mut out, &node_modified(node));
        }
    }
    out
}

fn walk_bookmarks(
    node: &Value,
    root: &str,
    folder_path: &[String],
    out: &mut HashMap<String, BookmarkEntry>,
    parent_modified: &str,
) {
    if node.get("type").and_then(Value::as_str) == Some("url") {
        if let Some(url) = node
            .get("url")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|url| !url.is_empty())
        {
            let key = url.to_string();
            if !out.contains_key(&key) {
                out.insert(
                    key,
                    BookmarkEntry {
                        url: url.to_string(),
                        name: node
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        root: root.to_string(),
                        folder_path: folder_path.to_vec(),
                        date_modified: newer_ts(&node_modified(node), parent_modified),
                    },
                );
            }
        }
        return;
    }
    let Some(children) = node.get("children").and_then(Value::as_array) else {
        return;
    };
    for child in children {
        if child.get("type").and_then(Value::as_str) == Some("folder") {
            let mut next = folder_path.to_vec();
            next.push(
                child
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            );
            walk_bookmarks(child, root, &next, out, &node_modified(child));
        } else {
            walk_bookmarks(child, root, folder_path, out, parent_modified);
        }
    }
}

fn collect_orders(data: &Value) -> HashMap<(String, Vec<String>), Vec<ChildRef>> {
    let mut out = HashMap::new();
    let Some(roots) = data.get("roots").and_then(Value::as_object) else {
        return out;
    };
    for root in ROOT_KEYS {
        if let Some(node) = roots.get(root) {
            collect_orders_node(node, root, &[], &mut out);
        }
    }
    out
}

fn collect_orders_node(
    node: &Value,
    root: &str,
    folder_path: &[String],
    out: &mut HashMap<(String, Vec<String>), Vec<ChildRef>>,
) {
    let Some(children) = node.get("children").and_then(Value::as_array) else {
        return;
    };
    let mut refs = Vec::new();
    for child in children {
        if let Some(item) = child_ref(child) {
            refs.push(item);
        }
    }
    out.insert((root.to_string(), folder_path.to_vec()), refs);
    for child in children {
        if child.get("type").and_then(Value::as_str) == Some("folder") {
            let mut next = folder_path.to_vec();
            next.push(
                child
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            );
            collect_orders_node(child, root, &next, out);
        }
    }
}

fn child_ref(node: &Value) -> Option<ChildRef> {
    match node.get("type").and_then(Value::as_str) {
        Some("url") => node
            .get("url")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|url| !url.is_empty())
            .map(|url| ChildRef {
                kind: "url".into(),
                value: url.to_string(),
            }),
        Some("folder") => Some(ChildRef {
            kind: "folder".into(),
            value: node
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
        }),
        _ => None,
    }
}

fn add_entries(data: &mut Value, entries: &[BookmarkEntry]) -> usize {
    if entries.is_empty() {
        return 0;
    }
    let mut existing = flatten_bookmarks(data);
    let mut next_id = max_id(data) + 1;
    let mut added = 0;
    for entry in entries {
        let key = entry.url.trim().to_string();
        if key.is_empty() || existing.contains_key(&key) {
            continue;
        }
        ensure_folder(data, &entry.root, &entry.folder_path, &mut next_id);
        if let Some(folder) = find_folder_mut(data, &entry.root, &entry.folder_path) {
            let children = folder.as_object_mut().and_then(|obj| {
                obj.entry("children")
                    .or_insert_with(|| Value::Array(Vec::new()))
                    .as_array_mut()
            });
            if let Some(children) = children {
                children.push(new_url_node(entry, next_id));
                next_id += 1;
                existing.insert(key, entry.clone());
                added += 1;
            }
        }
    }
    added
}

fn relocate_entries(data: &mut Value, entries: &[BookmarkEntry]) -> usize {
    if entries.is_empty() {
        return 0;
    }
    let mut existing = flatten_bookmarks(data);
    let mut next_id = max_id(data) + 1;
    let mut moved = 0;
    for entry in entries {
        let key = entry.url.trim().to_string();
        if key.is_empty() {
            continue;
        }
        let Some(current) = existing.get(&key) else {
            continue;
        };
        if current.root == entry.root && current.folder_path == entry.folder_path {
            if apply_title(data, &key, &entry.name) {
                moved += 1;
            }
            continue;
        }
        let Some(mut node) = extract_url(data, &key) else {
            continue;
        };
        if !entry.name.is_empty() {
            if let Some(obj) = node.as_object_mut() {
                obj.insert("name".into(), Value::String(entry.name.clone()));
            }
        }
        if let Some(obj) = node.as_object_mut() {
            obj.insert("date_modified".into(), Value::String(chromium_now()));
        }
        ensure_folder(data, &entry.root, &entry.folder_path, &mut next_id);
        if let Some(folder) = find_folder_mut(data, &entry.root, &entry.folder_path) {
            if let Some(children) = folder.as_object_mut().and_then(|obj| {
                obj.entry("children")
                    .or_insert_with(|| Value::Array(Vec::new()))
                    .as_array_mut()
            }) {
                children.push(node);
                existing.insert(key, entry.clone());
                moved += 1;
            }
        }
    }
    moved
}

fn apply_title(data: &mut Value, url_key: &str, name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let Some(node) = find_url_mut(data, url_key) else {
        return false;
    };
    if node.get("name").and_then(Value::as_str) == Some(name) {
        return false;
    }
    if let Some(obj) = node.as_object_mut() {
        obj.insert("name".into(), Value::String(name.to_string()));
        obj.insert("date_modified".into(), Value::String(chromium_now()));
        return true;
    }
    false
}

fn remove_urls(data: &mut Value, urls: &[String]) -> usize {
    let set: HashSet<String> = urls.iter().cloned().collect();
    if set.is_empty() {
        return 0;
    }
    let mut removed = 0;
    if let Some(roots) = data.get_mut("roots").and_then(Value::as_object_mut) {
        for root in ROOT_KEYS {
            if let Some(node) = roots.get_mut(root) {
                removed += remove_from_children(node, &set);
            }
        }
    }
    removed
}

fn remove_from_children(folder: &mut Value, urls: &HashSet<String>) -> usize {
    let Some(children) = folder.get_mut("children").and_then(Value::as_array_mut) else {
        return 0;
    };
    let mut kept = Vec::new();
    let mut removed = 0;
    for mut child in children.drain(..) {
        if child.get("type").and_then(Value::as_str) == Some("url") {
            if child
                .get("url")
                .and_then(Value::as_str)
                .is_some_and(|url| urls.contains(url.trim()))
            {
                removed += 1;
                continue;
            }
            kept.push(child);
            continue;
        }
        if child.get("type").and_then(Value::as_str) == Some("folder") {
            removed += remove_from_children(&mut child, urls);
        }
        kept.push(child);
    }
    *children = kept;
    removed
}

fn prune_empty(data: &mut Value) -> Vec<(String, Vec<String>)> {
    let mut removed = Vec::new();
    if let Some(roots) = data.get_mut("roots").and_then(Value::as_object_mut) {
        for root in ROOT_KEYS {
            if let Some(node) = roots.get_mut(root) {
                prune_node(node, root, &[], &mut removed);
            }
        }
    }
    removed
}

fn prune_node(
    folder: &mut Value,
    root: &str,
    path: &[String],
    removed: &mut Vec<(String, Vec<String>)>,
) {
    let Some(children) = folder.get_mut("children").and_then(Value::as_array_mut) else {
        return;
    };
    let mut kept = Vec::new();
    for mut child in children.drain(..) {
        if child.get("type").and_then(Value::as_str) != Some("folder") {
            kept.push(child);
            continue;
        }
        let mut child_path = path.to_vec();
        child_path.push(
            child
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
        );
        prune_node(&mut child, root, &child_path, removed);
        if contains_url(&child) {
            kept.push(child);
        } else {
            removed.push((root.to_string(), child_path));
        }
    }
    *children = kept;
}

fn contains_url(node: &Value) -> bool {
    let Some(children) = node.get("children").and_then(Value::as_array) else {
        return false;
    };
    children.iter().any(|child| {
        if child.get("type").and_then(Value::as_str) == Some("url") {
            child
                .get("url")
                .and_then(Value::as_str)
                .is_some_and(|url| !url.trim().is_empty())
        } else {
            child.get("type").and_then(Value::as_str) == Some("folder") && contains_url(child)
        }
    })
}

fn reorder_folder(
    data: &mut Value,
    root: &str,
    folder_path: &[String],
    desired: &[ChildRef],
) -> bool {
    let Some(folder) = find_folder_mut(data, root, folder_path) else {
        return false;
    };
    let Some(children) = folder.get_mut("children").and_then(Value::as_array_mut) else {
        return false;
    };
    let original = children.clone();
    let mut unused = children.clone();
    let mut next = Vec::new();
    for item in desired {
        if let Some(index) = unused
            .iter()
            .position(|child| child_ref(child).as_ref() == Some(item))
        {
            next.push(unused.remove(index));
        }
    }
    next.extend(unused.into_iter().filter(|child| {
        !(child.get("type").and_then(Value::as_str) == Some("folder") && !contains_url(child))
    }));
    if next == original {
        return false;
    }
    *children = next;
    if let Some(obj) = folder.as_object_mut() {
        obj.insert("date_modified".into(), Value::String(chromium_now()));
    }
    true
}

fn ensure_folder(data: &mut Value, root: &str, folder_path: &[String], next_id: &mut i64) {
    let root_key = if ROOT_KEYS.contains(&root) {
        root
    } else {
        "bookmark_bar"
    };
    {
        let roots = data.as_object_mut().map(|obj| {
            obj.entry("roots")
                .or_insert_with(|| Value::Object(Map::new()))
        });
        if let Some(Value::Object(roots)) = roots {
            if !roots.get(root_key).is_some_and(Value::is_object) {
                roots.insert(
                    root_key.to_string(),
                    json!({
                        "children": [],
                        "id": next_id.to_string(),
                        "name": root_key,
                        "type": "folder"
                    }),
                );
                *next_id += 1;
            }
        }
    }
    for index in 0..folder_path.len() {
        let prefix = &folder_path[..=index];
        if find_folder_mut(data, root_key, prefix).is_some() {
            continue;
        }
        let parent_path = &folder_path[..index];
        if let Some(parent) = find_folder_mut(data, root_key, parent_path) {
            if let Some(children) = parent.as_object_mut().and_then(|obj| {
                obj.entry("children")
                    .or_insert_with(|| Value::Array(Vec::new()))
                    .as_array_mut()
            }) {
                children.push(json!({
                    "children": [],
                    "date_added": chromium_now(),
                    "date_modified": chromium_now(),
                    "guid": uuid_v4(),
                    "id": next_id.to_string(),
                    "name": folder_path[index],
                    "type": "folder"
                }));
                *next_id += 1;
            }
        }
    }
}

fn find_folder_mut<'a>(
    data: &'a mut Value,
    root: &str,
    folder_path: &[String],
) -> Option<&'a mut Value> {
    let root_key = if ROOT_KEYS.contains(&root) {
        root
    } else {
        "bookmark_bar"
    };
    let mut current = data.get_mut("roots")?.get_mut(root_key)?;
    for part in folder_path {
        let children = current.get_mut("children")?.as_array_mut()?;
        let index = children.iter().position(|child| {
            child.get("type").and_then(Value::as_str) == Some("folder")
                && child.get("name").and_then(Value::as_str) == Some(part.as_str())
        })?;
        current = children.get_mut(index)?;
    }
    Some(current)
}

fn extract_url(data: &mut Value, url_key: &str) -> Option<Value> {
    let roots = data.get_mut("roots")?.as_object_mut()?;
    for root in ROOT_KEYS {
        if let Some(node) = roots.get_mut(root) {
            if let Some(found) = extract_from_children(node, url_key) {
                return Some(found);
            }
        }
    }
    None
}

fn extract_from_children(folder: &mut Value, url_key: &str) -> Option<Value> {
    let children = folder.get_mut("children")?.as_array_mut()?;
    let mut kept = Vec::new();
    let mut extracted = None;
    for mut child in children.drain(..) {
        if extracted.is_some() {
            kept.push(child);
            continue;
        }
        if child.get("type").and_then(Value::as_str) == Some("url")
            && child.get("url").and_then(Value::as_str).map(str::trim) == Some(url_key)
        {
            extracted = Some(child);
            continue;
        }
        if child.get("type").and_then(Value::as_str) == Some("folder") {
            if let Some(found) = extract_from_children(&mut child, url_key) {
                extracted = Some(found);
            }
        }
        kept.push(child);
    }
    *children = kept;
    extracted
}

fn find_url_mut<'a>(data: &'a mut Value, url_key: &str) -> Option<&'a mut Value> {
    for root in ROOT_KEYS {
        let has = data
            .get("roots")
            .and_then(|roots| roots.get(root))
            .is_some_and(|node| find_url_exists(node, url_key));
        if has {
            let node = data.get_mut("roots")?.get_mut(root)?;
            return find_url_in(node, url_key);
        }
    }
    None
}

fn find_url_exists(node: &Value, url_key: &str) -> bool {
    if node.get("type").and_then(Value::as_str) == Some("url") {
        return node.get("url").and_then(Value::as_str).map(str::trim) == Some(url_key);
    }
    node.get("children")
        .and_then(Value::as_array)
        .is_some_and(|children| children.iter().any(|child| find_url_exists(child, url_key)))
}

fn find_url_in<'a>(node: &'a mut Value, url_key: &str) -> Option<&'a mut Value> {
    if node.get("type").and_then(Value::as_str) == Some("url") {
        return (node.get("url").and_then(Value::as_str).map(str::trim) == Some(url_key))
            .then_some(node);
    }
    let children = node.get_mut("children")?.as_array_mut()?;
    for child in children {
        if let Some(found) = find_url_in(child, url_key) {
            return Some(found);
        }
    }
    None
}

fn max_id(data: &Value) -> i64 {
    fn visit(node: &Value, best: &mut i64) {
        match node {
            Value::Object(map) => {
                if let Some(Value::String(id)) = map.get("id") {
                    if let Ok(n) = id.parse::<i64>() {
                        *best = (*best).max(n);
                    }
                } else if let Some(Value::Number(id)) = map.get("id") {
                    if let Some(n) = id.as_i64() {
                        *best = (*best).max(n);
                    }
                }
                for value in map.values() {
                    visit(value, best);
                }
            }
            Value::Array(items) => {
                for item in items {
                    visit(item, best);
                }
            }
            _ => {}
        }
    }
    let mut best = 0;
    visit(data.get("roots").unwrap_or(&Value::Null), &mut best);
    best
}

fn new_url_node(entry: &BookmarkEntry, node_id: i64) -> Value {
    json!({
        "date_added": chromium_now(),
        "date_last_used": "0",
        "guid": uuid_v4(),
        "id": node_id.to_string(),
        "name": if entry.name.is_empty() { entry.url.clone() } else { entry.name.clone() },
        "type": "url",
        "url": entry.url
    })
}

fn folder_modified(data: &Value, root: &str, folder_path: &[String]) -> String {
    let root_key = if ROOT_KEYS.contains(&root) {
        root
    } else {
        "bookmark_bar"
    };
    let mut current = match data.get("roots").and_then(|roots| roots.get(root_key)) {
        Some(node) => node,
        None => return String::new(),
    };
    for part in folder_path {
        let Some(children) = current.get("children").and_then(Value::as_array) else {
            return String::new();
        };
        let Some(found) = children.iter().find(|child| {
            child.get("type").and_then(Value::as_str) == Some("folder")
                && child.get("name").and_then(Value::as_str) == Some(part.as_str())
        }) else {
            return String::new();
        };
        current = found;
    }
    node_modified(current)
}

fn node_modified(node: &Value) -> String {
    if let Some(Value::Number(n)) = node.get("date_modified") {
        return n.to_string();
    }
    if let Some(text) = node
        .get("date_modified")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        return text.to_string();
    }
    if let Some(Value::Number(n)) = node.get("date_added") {
        return n.to_string();
    }
    node.get("date_added")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("")
        .to_string()
}

fn newer_ts(first: &str, second: &str) -> String {
    if timestamp(first) >= timestamp(second) {
        if first.is_empty() {
            second.to_string()
        } else {
            first.to_string()
        }
    } else if second.is_empty() {
        first.to_string()
    } else {
        second.to_string()
    }
}

fn chromium_now() -> String {
    let micros = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_micros() as i64)
        .unwrap_or(0);
    (micros + 11_644_473_600_000_000).to_string()
}

fn uuid_v4() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or(0);
    format!(
        "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        (nanos & 0xffff_ffff) as u32,
        ((nanos >> 32) & 0xffff) as u16,
        ((nanos >> 48) & 0x0fff) as u16,
        0x8000 | ((nanos >> 16) & 0x3fff) as u16,
        nanos & 0xffff_ffff_ffff
    )
}

fn load_snapshot(path: &Path) -> SnapshotState {
    let Ok(text) = std::fs::read_to_string(path) else {
        return SnapshotState::default();
    };
    let Ok(raw) = serde_json::from_str::<Value>(&text) else {
        return SnapshotState::default();
    };
    if let Some(bookmarks) = raw.get("bookmarks").and_then(Value::as_object) {
        return snapshot_from_v2(bookmarks, raw.get("orders"));
    }
    let mut state = SnapshotState::default();
    if let Some(urls) = raw.get("urls").and_then(Value::as_array) {
        for item in urls {
            if let Some(url) = item.as_str().map(str::trim).filter(|url| !url.is_empty()) {
                state.urls.insert(url.to_string());
            }
        }
    }
    state
}

fn snapshot_from_v2(bookmarks: &Map<String, Value>, orders_raw: Option<&Value>) -> SnapshotState {
    let mut state = SnapshotState::default();
    for (raw_url, sides) in bookmarks {
        if raw_url.trim().is_empty() {
            continue;
        }
        let url = raw_url.trim().to_string();
        state.urls.insert(url.clone());
        if let Some(loc) = parse_location(sides.get("chrome")) {
            state.chrome_locations.insert(url.clone(), loc);
        }
        if let Some(loc) = parse_location(sides.get("yandex")) {
            state.yandex_locations.insert(url, loc);
        }
    }
    if let Some(orders) = orders_raw.and_then(Value::as_object) {
        state.chrome_orders = parse_orders(orders.get("chrome"));
        state.yandex_orders = parse_orders(orders.get("yandex"));
    }
    state
}

fn parse_location(raw: Option<&Value>) -> Option<SnapshotLocation> {
    let obj = raw?.as_object()?;
    let root = obj.get("root")?.as_str()?.trim();
    if root.is_empty() {
        return None;
    }
    let folder_path = obj
        .get("folder_path")?
        .as_array()?
        .iter()
        .map(|item| item.as_str().map(ToOwned::to_owned))
        .collect::<Option<Vec<_>>>()?;
    Some(SnapshotLocation {
        root: root.to_string(),
        folder_path,
        name: obj
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
    })
}

fn parse_orders(raw: Option<&Value>) -> HashMap<(String, Vec<String>), Vec<ChildRef>> {
    let mut out = HashMap::new();
    let Some(items) = raw.and_then(Value::as_array) else {
        return out;
    };
    for item in items {
        let Some(obj) = item.as_object() else {
            continue;
        };
        let Some(root) = obj
            .get("root")
            .and_then(Value::as_str)
            .filter(|root| !root.trim().is_empty())
        else {
            continue;
        };
        let Some(path) = obj.get("folder_path").and_then(Value::as_array) else {
            continue;
        };
        let folder_path: Option<Vec<String>> = path
            .iter()
            .map(|part| part.as_str().map(ToOwned::to_owned))
            .collect();
        let Some(folder_path) = folder_path else {
            continue;
        };
        let children = obj
            .get("children")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|child| {
                        let kind = child.get("kind")?.as_str()?;
                        let value = child.get("value")?.as_str()?;
                        matches!(kind, "url" | "folder").then_some(ChildRef {
                            kind: kind.to_string(),
                            value: value.to_string(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        out.insert((root.to_string(), folder_path), children);
    }
    out
}

fn save_snapshot(
    chrome_map: &HashMap<String, BookmarkEntry>,
    yandex_map: &HashMap<String, BookmarkEntry>,
    path: &Path,
    chrome_orders: &HashMap<(String, Vec<String>), Vec<ChildRef>>,
    yandex_orders: &HashMap<(String, Vec<String>), Vec<ChildRef>>,
) -> Result<PathBuf, String> {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut urls: Vec<_> = chrome_map
        .keys()
        .chain(yandex_map.keys())
        .cloned()
        .collect();
    urls.sort();
    urls.dedup();
    let mut bookmarks = Map::new();
    for url in urls {
        let mut sides = Map::new();
        if let Some(entry) = chrome_map.get(&url) {
            sides.insert("chrome".into(), location_payload(entry));
        }
        if let Some(entry) = yandex_map.get(&url) {
            sides.insert("yandex".into(), location_payload(entry));
        }
        bookmarks.insert(url, Value::Object(sides));
    }
    let payload = json!({
        "version": 3,
        "updated_at": chrono_like_now(),
        "bookmarks": bookmarks,
        "orders": {
            "chrome": orders_payload(chrome_orders),
            "yandex": orders_payload(yandex_orders),
        }
    });
    std::fs::write(path, dump_indent3(&payload) + "\n").map_err(|err| err.to_string())?;
    Ok(path.to_path_buf())
}

fn location_payload(entry: &BookmarkEntry) -> Value {
    json!({
        "root": entry.root,
        "folder_path": entry.folder_path,
        "name": entry.name
    })
}

fn orders_payload(orders: &HashMap<(String, Vec<String>), Vec<ChildRef>>) -> Value {
    let mut items: Vec<_> = orders.iter().collect();
    items.sort_by(|left, right| left.0.cmp(right.0));
    Value::Array(
        items
            .into_iter()
            .map(|((root, folder_path), children)| {
                json!({
                    "root": root,
                    "folder_path": folder_path,
                    "children": children.iter().map(|child| json!({"kind": child.kind, "value": child.value})).collect::<Vec<_>>()
                })
            })
            .collect(),
    )
}

fn chrono_like_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|v| v.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}

fn create_backup(plan: &SyncPlan) -> Result<PathBuf, String> {
    let root = resolve_backup_dir(
        &harrix_rslib::dev::get_project_root(),
        &load_config(&harrix_rslib::dev::get_project_root()),
    );
    let dest = root.join("browser_bookmarks").join(local_stamp());
    std::fs::create_dir_all(&dest).map_err(|err| err.to_string())?;
    copy_side(&plan.chrome_path, &dest.join("chrome"))?;
    copy_side(&plan.yandex_path, &dest.join("yandex"))?;
    Ok(dest)
}

fn copy_side(source: &Path, dest_dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dest_dir).map_err(|err| err.to_string())?;
    if source.is_file() {
        std::fs::copy(source, dest_dir.join("Bookmarks")).map_err(|err| err.to_string())?;
    }
    let sibling = source.parent().unwrap_or(source).join("Bookmarks.bak");
    if sibling.is_file() {
        std::fs::copy(&sibling, dest_dir.join("Bookmarks.bak")).map_err(|err| err.to_string())?;
    }
    Ok(())
}

fn local_stamp() -> String {
    let output = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Get-Date -Format 'yyyy-MM-dd_HH-mm-ss'",
        ])
        .output();
    match output {
        Ok(out) => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        Err(_) => "backup".into(),
    }
}

fn chrome_path() -> PathBuf {
    local_app_data()
        .join("Google")
        .join("Chrome")
        .join("User Data")
        .join("Default")
        .join("Bookmarks")
}

fn yandex_path() -> PathBuf {
    local_app_data()
        .join("Yandex")
        .join("YandexBrowser")
        .join("User Data")
        .join("Default")
        .join("Bookmarks")
}

fn snapshot_path() -> PathBuf {
    local_app_data()
        .join("HarrixSwissKnife")
        .join("browser_bookmarks_sync.json")
}

fn running_browsers() -> Vec<String> {
    let mut names = Vec::new();
    if process_running("chrome.exe") {
        names.push("Google Chrome".into());
    }
    if process_running("browser.exe") {
        names.push("Yandex Browser".into());
    }
    names
}

#[allow(dead_code)]
fn _keep() {
    let _ = BTreeMap::<String, String>::new();
}
