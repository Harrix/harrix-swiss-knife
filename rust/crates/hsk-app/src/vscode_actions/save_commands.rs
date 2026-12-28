//! Union-sync of global Save Commands across VS Code-family editors.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

use super::editors;

const STATE_KEY: &str = "deepakgupta191199.save-commands";
pub const MIN_SYNC: usize = 2;
const REPORT_LIMIT: usize = 40;

#[derive(Clone)]
pub struct EditorSnapshot {
    pub label: String,
    pub state_db: PathBuf,
    pub commands: Vec<Value>,
    pub folders: Vec<Value>,
    pub extension_installed: bool,
}

#[derive(Clone)]
pub struct EditorWriteDelta {
    pub label: String,
    pub added_names: Vec<String>,
    pub id_realigned: usize,
    pub unchanged: bool,
}

#[derive(Clone)]
pub struct MergeResult {
    pub commands: Vec<Value>,
    pub folders: Vec<Value>,
    pub collapsed_commands: Vec<(String, String)>,
    pub collapsed_folders: Vec<(String, String)>,
    pub command_id_conflicts: Vec<String>,
    pub folder_id_conflicts: Vec<String>,
}

#[derive(Clone)]
pub struct SyncPlan {
    pub editors: Vec<EditorSnapshot>,
    pub merged: MergeResult,
    pub deltas: Vec<EditorWriteDelta>,
    pub running: Vec<String>,
    pub backup_path: Option<PathBuf>,
}

impl SyncPlan {
    pub fn has_writes(&self) -> bool {
        self.deltas.iter().any(|delta| !delta.unchanged)
    }
}

pub fn command_fingerprint(item: &Value) -> (String, String) {
    (
        as_text(item.get("name")).trim().to_string(),
        as_text(item.get("command")).trim().to_string(),
    )
}

pub fn merge_editor_states(states: &[(Vec<Value>, Vec<Value>)]) -> MergeResult {
    let mut folders_by_id: Vec<(String, Value)> = Vec::new();
    let mut folder_conflicts = Vec::new();
    for (_, folders) in states {
        for folder in folders {
            let fid = as_text(folder.get("id")).trim().to_string();
            if fid.is_empty() {
                continue;
            }
            if let Some((_, existing)) = folders_by_id.iter().find(|(id, _)| id == &fid) {
                if !core_equal(existing, folder, &["name", "parentFolderId", "joinWith"]) {
                    folder_conflicts.push(fid.clone());
                }
                continue;
            }
            folders_by_id.push((fid, folder.clone()));
        }
    }
    let (folder_remap, collapsed_folders) =
        collapse_by_fingerprint(&mut folders_by_id, folder_fingerprint);
    for (_, folder) in &mut folders_by_id {
        let parent = as_text(folder.get("parentFolderId")).trim().to_string();
        if let Some(mapped) = folder_remap.get(&parent) {
            folder["parentFolderId"] = Value::String(mapped.clone());
        }
    }

    let mut commands_by_id: Vec<(String, Value)> = Vec::new();
    let mut command_conflicts = Vec::new();
    for (commands, _) in states {
        for command in commands {
            let cid = as_text(command.get("id")).trim().to_string();
            if cid.is_empty() {
                continue;
            }
            if let Some((_, existing)) = commands_by_id.iter().find(|(id, _)| id == &cid) {
                if !core_equal(
                    existing,
                    command,
                    &["name", "command", "placeholderTypeId", "parentFolderId"],
                ) {
                    command_conflicts.push(cid.clone());
                }
                continue;
            }
            commands_by_id.push((cid, command.clone()));
        }
    }
    let (_cmd_remap, collapsed_commands) =
        collapse_by_fingerprint(&mut commands_by_id, command_fingerprint);
    for (_, command) in &mut commands_by_id {
        let parent = as_text(command.get("parentFolderId")).trim().to_string();
        if let Some(mapped) = folder_remap.get(&parent) {
            command["parentFolderId"] = Value::String(mapped.clone());
        }
    }

    MergeResult {
        commands: sorted_with_order(commands_by_id.into_iter().map(|(_, item)| item).collect()),
        folders: sorted_with_order(folders_by_id.into_iter().map(|(_, item)| item).collect()),
        collapsed_commands,
        collapsed_folders,
        command_id_conflicts: unique_keep_order(command_conflicts),
        folder_id_conflicts: unique_keep_order(folder_conflicts),
    }
}

fn folder_fingerprint(item: &Value) -> (String, String) {
    (
        as_text(item.get("name")).trim().to_string(),
        as_text(item.get("parentFolderId")).trim().to_string(),
    )
}

fn collapse_by_fingerprint(
    items: &mut Vec<(String, Value)>,
    fingerprint: fn(&Value) -> (String, String),
) -> (HashMap<String, String>, Vec<(String, String)>) {
    let mut seen: HashMap<(String, String), String> = HashMap::new();
    let mut remap = HashMap::new();
    let mut collapsed = Vec::new();
    let mut kept = Vec::new();
    for (item_id, item) in items.drain(..) {
        let key = fingerprint(&item);
        if let Some(canonical) = seen.get(&key).cloned() {
            if item_id == canonical {
                kept.push((item_id, item));
                continue;
            }
            remap.insert(item_id.clone(), canonical.clone());
            collapsed.push((item_id, canonical));
        } else {
            seen.insert(key, item_id.clone());
            kept.push((item_id, item));
        }
    }
    *items = kept;
    (remap, collapsed)
}

fn core_equal(left: &Value, right: &Value, keys: &[&str]) -> bool {
    keys.iter().all(|key| left.get(*key) == right.get(*key))
}

fn sort_key(item: &Value) -> (i64, String, String) {
    let order = item
        .get("sortOrder")
        .and_then(|value| {
            value
                .as_i64()
                .or_else(|| value.as_f64().map(|number| number as i64))
                .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()))
        })
        .unwrap_or(0);
    (
        order,
        crate::files::casefold(&as_text(item.get("name"))),
        as_text(item.get("id")),
    )
}

fn sorted_with_order(mut items: Vec<Value>) -> Vec<Value> {
    items.sort_by_key(sort_key);
    for (index, item) in items.iter_mut().enumerate() {
        item["sortOrder"] = json!(index);
    }
    items
}

fn unique_keep_order(values: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for value in values {
        if seen.insert(value.clone()) {
            out.push(value);
        }
    }
    out
}

fn as_text(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string().trim_matches('"').to_string(),
    }
}

pub fn dump_state_payload(commands: &[Value], folders: &[Value]) -> String {
    serde_json::to_string(&json!({
        "command_folders": folders,
        "commands": commands,
    }))
    .unwrap_or_else(|_| "{}".into())
}

pub fn connect_state_db(path: &Path) -> Result<Connection, String> {
    if !path.is_file() {
        return Err(format!(
            "VS Code state database not found: {}",
            path.display()
        ));
    }
    let conn = Connection::open(path).map_err(|err| {
        format!(
            "Cannot open VS Code state database {}: {err}",
            path.display()
        )
    })?;
    conn.busy_timeout(std::time::Duration::from_secs(30))
        .map_err(|err| err.to_string())?;
    Ok(conn)
}

pub fn read_save_commands_state(path: &Path) -> Result<(Vec<Value>, Vec<Value>), String> {
    let conn = connect_state_db(path)?;
    ensure_item_table(&conn)?;
    let raw: Option<String> = conn
        .query_row(
            "SELECT value FROM ItemTable WHERE key = ?",
            params![STATE_KEY],
            |row| {
                let value: rusqlite::types::Value = row.get(0)?;
                Ok(match value {
                    rusqlite::types::Value::Text(text) => text,
                    rusqlite::types::Value::Blob(bytes) => {
                        String::from_utf8_lossy(&bytes).into_owned()
                    }
                    _ => String::new(),
                })
            },
        )
        .optional()
        .map_err(|err| format!("Cannot read Save Commands from {}: {err}", path.display()))?;
    let Some(text) = raw.filter(|text| !text.trim().is_empty()) else {
        return Ok(normalize_state(None));
    };
    // A broken value must stop the sync. An empty list would be written over it.
    let parsed: Value = serde_json::from_str(&text)
        .map_err(|err| format!("Save Commands value for {STATE_KEY} is not valid JSON: {err}"))?;
    Ok(normalize_state(Some(&parsed)))
}

fn normalize_state(raw: Option<&Value>) -> (Vec<Value>, Vec<Value>) {
    let Some(Value::Object(map)) = raw else {
        return (Vec::new(), Vec::new());
    };
    let commands = map
        .get("commands")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter(|item| item.is_object())
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let folders = map
        .get("command_folders")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter(|item| item.is_object())
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    (commands, folders)
}

pub fn write_save_commands_state(
    path: &Path,
    commands: &[Value],
    folders: &[Value],
) -> Result<(), String> {
    let payload = dump_state_payload(commands, folders);
    let conn = connect_state_db(path)?;
    ensure_item_table(&conn)?;
    conn.execute(
        "INSERT OR REPLACE INTO ItemTable (key, value) VALUES (?, ?)",
        params![STATE_KEY, payload],
    )
    .map_err(|err| format!("Cannot write Save Commands to {}: {err}", path.display()))?;
    let _ = conn.execute_batch("PRAGMA wal_checkpoint(PASSIVE)");
    Ok(())
}

fn ensure_item_table(conn: &Connection) -> Result<(), String> {
    let exists: Option<i64> = conn
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'ItemTable'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(|err| err.to_string())?;
    if exists.is_none() {
        return Err("ItemTable is missing; not a VS Code globalStorage database".into());
    }
    Ok(())
}

/// Copy a database with the SQLite backup API, so changes in its WAL file are included.
pub fn copy_state_db(source: &Path, dest: &Path) -> Result<(), String> {
    let from = connect_state_db(source)?;
    let copy = || -> rusqlite::Result<()> {
        let mut to = Connection::open(dest)?;
        let backup = rusqlite::backup::Backup::new(&from, &mut to)?;
        backup.run_to_completion(i32::MAX, std::time::Duration::ZERO, None)
    };
    copy().map_err(|err| {
        format!(
            "Cannot backup VS Code state database {}: {err}",
            source.display()
        )
    })
}

pub fn build_sync_plan(
    labels: &[String],
    resolve_db: impl Fn(&str) -> Option<PathBuf>,
    extension_installed: impl Fn(&str) -> bool,
    running_names: impl Fn(&[String]) -> Vec<String>,
) -> Result<SyncPlan, String> {
    if labels.len() < MIN_SYNC {
        return Err("Select at least two editors".into());
    }
    let mut snapshots = Vec::new();
    for label in labels {
        let Some(db_path) = resolve_db(label) else {
            return Err(format!("Unknown editor: {label}"));
        };
        if !db_path.is_file() {
            return Err(format!(
                "{label}: state.vscdb not found ({})",
                db_path.display()
            ));
        }
        let (commands, folders) = read_save_commands_state(&db_path)?;
        snapshots.push(EditorSnapshot {
            label: label.clone(),
            state_db: db_path,
            commands,
            folders,
            extension_installed: extension_installed(label),
        });
    }
    let states: Vec<_> = snapshots
        .iter()
        .map(|snap| (snap.commands.clone(), snap.folders.clone()))
        .collect();
    let merged = merge_editor_states(&states);
    let merged_payload = dump_state_payload(&merged.commands, &merged.folders);
    let deltas = snapshots
        .iter()
        .map(|snap| delta_for(snap, &merged, &merged_payload))
        .collect();
    Ok(SyncPlan {
        editors: snapshots,
        merged,
        deltas,
        running: running_names(labels),
        backup_path: None,
    })
}

fn delta_for(
    snap: &EditorSnapshot,
    merged: &MergeResult,
    merged_payload: &str,
) -> EditorWriteDelta {
    let current_payload = dump_state_payload(&snap.commands, &snap.folders);
    if current_payload == merged_payload {
        return EditorWriteDelta {
            label: snap.label.clone(),
            added_names: Vec::new(),
            id_realigned: 0,
            unchanged: true,
        };
    }
    let current_fps: HashSet<_> = snap.commands.iter().map(command_fingerprint).collect();
    let added_names = merged
        .commands
        .iter()
        .filter(|item| !current_fps.contains(&command_fingerprint(item)))
        .map(|item| {
            let name = command_fingerprint(item).0;
            if name.is_empty() {
                "(unnamed)".into()
            } else {
                name
            }
        })
        .collect();
    let current_by_fp: HashMap<_, _> = snap
        .commands
        .iter()
        .map(|item| (command_fingerprint(item), as_text(item.get("id"))))
        .collect();
    let mut realigned = 0usize;
    for item in &merged.commands {
        let fp = command_fingerprint(item);
        if let Some(current_id) = current_by_fp.get(&fp) {
            if current_id != &as_text(item.get("id")) {
                realigned += 1;
            }
        }
    }
    EditorWriteDelta {
        label: snap.label.clone(),
        added_names,
        id_realigned: realigned,
        unchanged: false,
    }
}

/// Copy every database into a new folder in `backup_root`, then write the merged commands.
pub fn apply_sync_plan(
    plan: &mut SyncPlan,
    backup_root: Option<&Path>,
    running_names: impl Fn(&[String]) -> Vec<String>,
) -> Result<(), String> {
    let labels: Vec<String> = plan.editors.iter().map(|item| item.label.clone()).collect();
    let running = running_names(&labels);
    if !running.is_empty() {
        return Err(format!(
            "Close {} before writing Saved Commands (the editors overwrite state.vscdb on exit)",
            running.join(", ")
        ));
    }
    if let Some(root) = backup_root {
        let folder = root.join(editors::folder_stamp());
        std::fs::create_dir_all(&folder).map_err(|err| err.to_string())?;
        for editor in &plan.editors {
            copy_state_db(
                &editor.state_db,
                &folder.join(backup_filename(&editor.label)),
            )?;
        }
        plan.backup_path = Some(folder);
    }
    for (editor, delta) in plan.editors.iter().zip(plan.deltas.iter()) {
        if delta.unchanged {
            continue;
        }
        write_save_commands_state(
            &editor.state_db,
            &plan.merged.commands,
            &plan.merged.folders,
        )?;
    }
    Ok(())
}

fn backup_filename(label: &str) -> String {
    let safe: String = label
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    format!("{safe}.state.vscdb")
}

pub fn format_sync_report(plan: &SyncPlan, applied: bool) -> String {
    let status = if applied {
        "applied"
    } else {
        "preview (not written yet)"
    };
    let mut lines = vec![
        format!("Status: {status}"),
        String::new(),
        "Summary:".into(),
        format!("  Editors: {}", plan.editors.len()),
        format!("  Merged commands: {}", plan.merged.commands.len()),
        format!("  Merged folders: {}", plan.merged.folders.len()),
        format!(
            "  Collapsed duplicate commands (same name and body, different ids): {}",
            plan.merged.collapsed_commands.len()
        ),
        format!(
            "  Collapsed duplicate folders: {}",
            plan.merged.collapsed_folders.len()
        ),
        String::new(),
    ];
    for snap in &plan.editors {
        let ext = if snap.extension_installed {
            "Save Commands installed"
        } else {
            "Save Commands folder not found"
        };
        lines.push(format!(
            "  {}: {} commands, {} folders ({ext})",
            snap.label,
            snap.commands.len(),
            snap.folders.len()
        ));
    }
    lines.push(String::new());
    lines.push("Workspace-scoped Saved Commands are not synced.".into());
    lines.push(String::new());
    if !plan.merged.command_id_conflicts.is_empty() {
        lines.push(format!(
            "Same id, different command body (kept the first editor's copy): {}",
            plan.merged
                .command_id_conflicts
                .iter()
                .take(REPORT_LIMIT)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        ));
        lines.push(String::new());
    }
    if !plan.merged.folder_id_conflicts.is_empty() {
        lines.push(format!(
            "Same id, different folder body (kept the first editor's copy): {}",
            plan.merged
                .folder_id_conflicts
                .iter()
                .take(REPORT_LIMIT)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        ));
        lines.push(String::new());
    }
    if plan.running.is_empty() {
        lines.push("Editors: appear closed.".into());
    } else {
        lines.push(format!("Close before Apply: {}", plan.running.join(", ")));
    }
    lines.push(String::new());
    for delta in &plan.deltas {
        if delta.unchanged {
            lines.push(format!("{}: already matches the merged set.", delta.label));
            lines.push(String::new());
            continue;
        }
        let verb = if applied { "Added" } else { "Will add" };
        if !delta.added_names.is_empty() {
            lines.push(format!(
                "{verb} to {} ({}):",
                delta.label,
                delta.added_names.len()
            ));
            lines.extend(format_name_lines(&delta.added_names));
            lines.push(String::new());
        }
        if delta.id_realigned > 0 {
            lines.push(format!(
                "{}: {} command(s) keep the same name but will use the id from the merged set.",
                delta.label, delta.id_realigned
            ));
            lines.push(String::new());
        }
        if delta.added_names.is_empty() && delta.id_realigned == 0 {
            lines.push(format!(
                "{}: command list will be rewritten (order or folders).",
                delta.label
            ));
            lines.push(String::new());
        }
    }
    if applied {
        if let Some(path) = &plan.backup_path {
            lines.push(format!("Backup: {}", path.display()));
            lines.push(String::new());
        }
        lines.push(
            "Reload Window in each editor (or restart) to see updated Saved Commands.".into(),
        );
    } else if !plan.has_writes() {
        lines.push("Nothing to apply — Saved Commands already match.".into());
    }
    lines.join("\n").trim_end().to_string() + "\n"
}

fn format_name_lines(names: &[String]) -> Vec<String> {
    let mut lines: Vec<String> = names
        .iter()
        .take(REPORT_LIMIT)
        .map(|name| format!("  - {name}"))
        .collect();
    if names.len() > REPORT_LIMIT {
        lines.push(format!("  … {} more", names.len() - REPORT_LIMIT));
    }
    lines
}

/// Apply `plan` to the real profiles, with a backup in `{path_backups}/save_commands`.
pub fn live_apply_plan(plan: &mut SyncPlan, project_root: &Path) -> Result<(), String> {
    let root = super::backup::backup_folder(project_root, "save_commands");
    apply_sync_plan(plan, Some(&root), editors::running_editor_names)
}

pub fn live_build_plan(labels: &[String]) -> Result<SyncPlan, String> {
    build_sync_plan(
        labels,
        editors::state_vscdb_path,
        editors::save_commands_extension_installed,
        editors::running_editor_names,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn cmd(id: &str, name: &str, command: &str, sort_order: i64, parent: Option<&str>) -> Value {
        json!({
            "id": id,
            "name": name,
            "command": command,
            "placeholderTypeId": "doubleCurlyBraces",
            "sortOrder": sort_order,
            "parentFolderId": parent,
        })
    }

    fn folder(id: &str, name: &str) -> Value {
        json!({
            "id": id,
            "name": name,
            "parentFolderId": null,
            "sortOrder": 0,
            "joinWith": null,
        })
    }

    fn init_db(path: &Path, commands: &[Value], folders: &[Value]) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        let conn = Connection::open(path).unwrap();
        conn.execute(
            "CREATE TABLE ItemTable (key TEXT UNIQUE ON CONFLICT REPLACE, value BLOB)",
            [],
        )
        .unwrap();
        drop(conn);
        write_save_commands_state(path, commands, folders).unwrap();
    }

    #[test]
    fn merge_unions_and_collapses() {
        let left = (vec![cmd("a", "One", "echo 1", 0, None)], vec![]);
        let right = (vec![cmd("b", "Two", "echo 2", 0, None)], vec![]);
        let merged = merge_editor_states(&[left, right]);
        let names: Vec<_> = merged
            .commands
            .iter()
            .map(|item| item["name"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(names, vec!["One", "Two"]);
        let collapsed = merge_editor_states(&[
            (vec![cmd("id-cursor", "same", "echo", 0, None)], vec![]),
            (vec![cmd("id-insiders", "same", "echo", 0, None)], vec![]),
        ]);
        assert_eq!(collapsed.commands.len(), 1);
        assert_eq!(collapsed.commands[0]["id"], "id-cursor");
        assert_eq!(
            collapsed.collapsed_commands,
            vec![("id-insiders".into(), "id-cursor".into())]
        );
    }

    #[test]
    fn merge_remaps_folder_ids() {
        let left = (
            vec![cmd("c1", "Run", "echo", 0, Some("folder-a"))],
            vec![folder("folder-a", "Build")],
        );
        let right = (
            vec![cmd("c2", "Test", "pytest", 0, Some("folder-b"))],
            vec![folder("folder-b", "Build")],
        );
        let merged = merge_editor_states(&[left, right]);
        assert_eq!(merged.folders.len(), 1);
        assert_eq!(merged.folders[0]["id"], "folder-a");
        let parents: HashMap<_, _> = merged
            .commands
            .iter()
            .map(|item| {
                (
                    item["name"].as_str().unwrap().to_string(),
                    item["parentFolderId"].as_str().unwrap().to_string(),
                )
            })
            .collect();
        assert_eq!(parents.get("Run").map(String::as_str), Some("folder-a"));
        assert_eq!(parents.get("Test").map(String::as_str), Some("folder-a"));
    }

    #[test]
    fn build_and_apply_temp_plan() {
        let root = std::env::temp_dir().join(format!("hsk-save-cmd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let cursor_db = root.join("cursor").join("state.vscdb");
        let insiders_db = root.join("insiders").join("state.vscdb");
        init_db(
            &cursor_db,
            &[
                cmd("c-start", "Start", "hsk", 0, None),
                cmd("c-md", "beautify", "hsk md beautify-md", 1, None),
            ],
            &[],
        );
        init_db(
            &insiders_db,
            &[
                cmd("i-md", "beautify", "hsk md beautify-md", 0, None),
                cmd("i-clear", "clear", "clear", 1, None),
            ],
            &[],
        );
        let labels = vec!["Cursor".into(), "VS Code Insiders".into()];
        let mut plan = build_sync_plan(
            &labels,
            |label| {
                if label == "Cursor" {
                    Some(cursor_db.clone())
                } else {
                    Some(insiders_db.clone())
                }
            },
            |_| true,
            |_| Vec::new(),
        )
        .unwrap();
        assert!(plan.has_writes());
        let busy = apply_sync_plan(&mut plan, None, |labels| labels.to_vec());
        assert!(busy.unwrap_err().starts_with("Close Cursor, "));
        apply_sync_plan(&mut plan, Some(&root.join("backup")), |_| Vec::new()).unwrap();
        let copy = plan.backup_path.clone().unwrap().join("Cursor.state.vscdb");
        let old = read_save_commands_state(&copy).unwrap();
        assert_eq!(old.0[0]["name"], "Start");
        assert_eq!(old.0.len(), 2);
        let cursor_state = read_save_commands_state(&cursor_db).unwrap();
        let insiders_state = read_save_commands_state(&insiders_db).unwrap();
        assert_eq!(
            dump_state_payload(&cursor_state.0, &cursor_state.1),
            dump_state_payload(&insiders_state.0, &insiders_state.1)
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn broken_value_stops_the_sync() {
        let root = std::env::temp_dir().join(format!("hsk-save-bad-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let db = root.join("state.vscdb");
        init_db(&db, &[], &[]);
        let conn = Connection::open(&db).unwrap();
        conn.execute("UPDATE ItemTable SET value = '{\"commands\": ['", [])
            .unwrap();
        drop(conn);
        let error = read_save_commands_state(&db).unwrap_err();
        assert!(error.contains("is not valid JSON"), "{error}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
