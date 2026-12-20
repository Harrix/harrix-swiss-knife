//! Cursor backup ZIP packing and shared backup-root resolution.

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::editors;

pub const PART_USER: &str = "Cursor User (settings, chats, workspaceStorage)";
pub const PART_DOT: &str = "Home .cursor (projects, rules, skills, agent transcripts)";
pub const PART_EXT: &str = "Home .cursor/extensions";
pub const PART_PROJECT: &str = "Project .cursor folders (rules from workspaces)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackupPart {
    User,
    DotCursor,
    Extensions,
    ProjectCursor,
}

impl BackupPart {
    pub fn token(self) -> &'static str {
        match self {
            Self::User => "cursor-user",
            Self::DotCursor => "dot-cursor",
            Self::Extensions => "dot-cursor-extensions",
            Self::ProjectCursor => "project-cursor",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::User => PART_USER,
            Self::DotCursor => PART_DOT,
            Self::Extensions => PART_EXT,
            Self::ProjectCursor => PART_PROJECT,
        }
    }
}

pub const DEFAULT_PARTS: [BackupPart; 3] = [
    BackupPart::User,
    BackupPart::DotCursor,
    BackupPart::ProjectCursor,
];

pub const ALL_PARTS: [BackupPart; 4] = [
    BackupPart::User,
    BackupPart::DotCursor,
    BackupPart::Extensions,
    BackupPart::ProjectCursor,
];

#[derive(Clone)]
pub struct PackRoots {
    pub user_dir: PathBuf,
    pub dot_dir: PathBuf,
    pub workspace_storage: PathBuf,
}

impl PackRoots {
    pub fn live() -> Self {
        let user = cursor_user_dir();
        Self {
            workspace_storage: user.join("workspaceStorage"),
            user_dir: user,
            dot_dir: cursor_dot_dir(),
        }
    }
}

pub struct BackupResult {
    pub zip_path: PathBuf,
    pub parts: Vec<BackupPart>,
    pub file_count: usize,
    pub byte_count: u64,
    pub skipped: Vec<String>,
    pub project_cursor_dirs: Vec<String>,
}

pub fn cursor_app_data_dir() -> PathBuf {
    editors::roaming_app_data().join("Cursor")
}

pub fn cursor_user_dir() -> PathBuf {
    cursor_app_data_dir().join("User")
}

pub fn cursor_dot_dir() -> PathBuf {
    editors::home_dir().join(".cursor")
}

pub fn resolve_backup_dir() -> PathBuf {
    let root = harrix_rslib::dev::get_project_root();
    let config_path = root.join("config").join("config.json");
    let temp_path = root.join("config").join("config-temp.json");
    if let Some(path) = path_backups_from_file(&temp_path) {
        return path;
    }
    if let Ok(config) = harrix_rslib::dev::config_load(&config_path, false, false) {
        if let Some(path) = path_backups_from_mapping(&config) {
            return path;
        }
    }
    default_local_backups_dir()
}

fn path_backups_from_file(path: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(path).ok()?;
    let data: Value = serde_json::from_str(&text).ok()?;
    path_backups_from_mapping(&data)
}

fn path_backups_from_mapping(data: &Value) -> Option<PathBuf> {
    let raw = data
        .get("path_backups")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if !raw.is_empty() {
        return Some(PathBuf::from(raw));
    }
    data.get("musicbee")
        .and_then(|block| block.get("backup_dir"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn default_local_backups_dir() -> PathBuf {
    if cfg!(windows) {
        let local = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| {
            editors::home_dir()
                .join("AppData")
                .join("Local")
                .to_string_lossy()
                .into_owned()
        });
        PathBuf::from(local)
            .join("HarrixSwissKnife")
            .join("Backups")
    } else {
        let xdg = std::env::var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| editors::home_dir().join(".local").join("share"));
        xdg.join("harrix-swiss-knife").join("Backups")
    }
}

pub fn cursor_backup_root() -> PathBuf {
    let path = resolve_backup_dir().join("Cursor");
    let _ = std::fs::create_dir_all(&path);
    path
}

pub fn default_output_zip() -> PathBuf {
    let stamp = editors::zip_stamp();
    cursor_backup_root().join(format!("cursor-backup-{stamp}.zip"))
}

pub fn parts_from_labels(labels: &[String]) -> Vec<BackupPart> {
    let mut parts = Vec::new();
    for label in labels {
        let matched = ALL_PARTS.into_iter().find(|part| {
            label == part.label() || label.starts_with(&format!("{} (", part.label()))
        });
        if let Some(part) = matched {
            if !parts.contains(&part) {
                parts.push(part);
            }
        }
    }
    parts
}

pub fn estimate_part_sizes(roots: &PackRoots) -> Vec<(BackupPart, u64)> {
    vec![
        (BackupPart::User, directory_size(&roots.user_dir)),
        (
            BackupPart::DotCursor,
            iter_dot_cursor_entries(&roots.dot_dir)
                .iter()
                .map(|path| directory_size(path))
                .sum(),
        ),
        (
            BackupPart::Extensions,
            directory_size(&roots.dot_dir.join("extensions")),
        ),
        (
            BackupPart::ProjectCursor,
            discover_project_cursor_dirs(&roots.workspace_storage)
                .iter()
                .map(|path| directory_size(path))
                .sum(),
        ),
    ]
}

pub fn iter_dot_cursor_entries(root: &Path) -> Vec<PathBuf> {
    let skip = ["extensions", "browser-logs", "ai-tracking"];
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut children: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    children.sort_by(|left, right| {
        left.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
            .cmp(
                &right
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase(),
            )
    });
    children
        .into_iter()
        .filter(|path| !skip.contains(&path.file_name().and_then(|n| n.to_str()).unwrap_or("")))
        .collect()
}

pub fn discover_project_cursor_dirs(storage: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(storage) else {
        return Vec::new();
    };
    let mut children: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    children.sort_by(|left, right| {
        left.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
            .cmp(
                &right
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase(),
            )
    });
    let mut found = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for entry in children {
        if !entry.is_dir() {
            continue;
        }
        let Some(project) = project_path_from_workspace_json(&entry.join("workspace.json")) else {
            continue;
        };
        let cursor_dir = project.join(".cursor");
        let resolved = cursor_dir
            .canonicalize()
            .unwrap_or_else(|_| cursor_dir.clone());
        if seen.contains(&resolved) || !cursor_dir.is_dir() {
            continue;
        }
        seen.insert(resolved);
        found.push(cursor_dir);
    }
    found
}

fn project_path_from_workspace_json(meta: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(meta).ok()?;
    let data: Value = serde_json::from_str(&text).ok()?;
    if let Some(folder) = data.get("folder").and_then(Value::as_str) {
        return path_from_file_uri(folder.trim());
    }
    if let Some(workspace) = data.get("workspace").and_then(Value::as_str) {
        return path_from_file_uri(workspace.trim())
            .and_then(|path| path.parent().map(Path::to_path_buf));
    }
    None
}

fn path_from_file_uri(uri: &str) -> Option<PathBuf> {
    if uri.starts_with("file:") {
        let without_scheme = uri.trim_start_matches("file:");
        let mut path_text = if without_scheme.starts_with("//") {
            let rest = without_scheme.trim_start_matches('/');
            if cfg!(windows) && rest.len() >= 2 && rest.as_bytes()[1] == b':' {
                rest.to_string()
            } else {
                format!("//{rest}")
            }
        } else {
            without_scheme.to_string()
        };
        path_text = percent_decode(&path_text);
        if cfg!(windows)
            && path_text.starts_with('/')
            && path_text.len() >= 3
            && path_text.as_bytes().get(2) == Some(&b':')
        {
            path_text = path_text[1..].to_string();
        }
        return if path_text.is_empty() {
            None
        } else {
            Some(PathBuf::from(
                path_text.replace('/', std::path::MAIN_SEPARATOR_STR),
            ))
        };
    }
    Some(PathBuf::from(uri))
}

fn percent_decode(text: &str) -> String {
    percent_encoding::percent_decode_str(text)
        .decode_utf8_lossy()
        .into_owned()
}

fn directory_size(path: &Path) -> u64 {
    if !path.exists() {
        return 0;
    }
    if path.is_file() {
        return path.metadata().map(|item| item.len()).unwrap_or(0);
    }
    let mut total = 0u64;
    if let Ok(walker) = walk_files(path) {
        for file in walker {
            total += file.metadata().map(|item| item.len()).unwrap_or(0);
        }
    }
    total
}

fn walk_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    fn rec(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
        let entries = std::fs::read_dir(dir).map_err(|err| err.to_string())?;
        for entry in entries {
            let entry = entry.map_err(|err| err.to_string())?;
            let path = entry.path();
            if path.is_dir() {
                rec(&path, files)?;
            } else if path.is_file() {
                files.push(path);
            }
        }
        Ok(())
    }
    rec(root, &mut files)?;
    Ok(files)
}

fn stored_suffix(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|item| item.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    name.ends_with(".vscdb")
        || name.ends_with(".db")
        || name.ends_with(".sqlite")
        || name.ends_with(".sqlite3")
        || name.ends_with("-wal")
        || name.ends_with("-shm")
}

pub fn pack_cursor_backup(
    output_zip: &Path,
    parts: &[BackupPart],
    roots: &PackRoots,
) -> Result<BackupResult, String> {
    if parts.is_empty() {
        return Err("No Cursor backup parts selected.".into());
    }
    if let Some(parent) = output_zip.parent() {
        std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    if output_zip.exists() {
        std::fs::remove_file(output_zip).map_err(|err| err.to_string())?;
    }
    let file = File::create(output_zip).map_err(|err| err.to_string())?;
    let mut zip = ZipWriter::new(file);
    let mut file_count = 0usize;
    let mut byte_count = 0u64;
    let mut skipped = Vec::new();
    let mut project_dirs = Vec::new();
    for part in parts {
        match part {
            BackupPart::User => pack_directory(
                &mut zip,
                &roots.user_dir,
                "Cursor/User",
                &mut file_count,
                &mut byte_count,
                &mut skipped,
            ),
            BackupPart::DotCursor => {
                for entry in iter_dot_cursor_entries(&roots.dot_dir) {
                    let name = entry
                        .file_name()
                        .and_then(|item| item.to_str())
                        .unwrap_or("item");
                    pack_directory(
                        &mut zip,
                        &entry,
                        &format!("dot-cursor/{name}"),
                        &mut file_count,
                        &mut byte_count,
                        &mut skipped,
                    );
                }
            }
            BackupPart::Extensions => pack_directory(
                &mut zip,
                &roots.dot_dir.join("extensions"),
                "dot-cursor/extensions",
                &mut file_count,
                &mut byte_count,
                &mut skipped,
            ),
            BackupPart::ProjectCursor => {
                for (index, cursor_dir) in discover_project_cursor_dirs(&roots.workspace_storage)
                    .into_iter()
                    .enumerate()
                {
                    let project_root = cursor_dir.parent().unwrap_or(&cursor_dir);
                    project_dirs.push(cursor_dir.to_string_lossy().into_owned());
                    let safe = safe_arc_name(project_root, index + 1);
                    pack_directory(
                        &mut zip,
                        &cursor_dir,
                        &format!("project-cursor/{safe}/.cursor"),
                        &mut file_count,
                        &mut byte_count,
                        &mut skipped,
                    );
                    let meta = json!({
                        "project_root": project_root,
                        "cursor_dir": cursor_dir,
                    });
                    let name = format!("project-cursor/{safe}/project.json");
                    let options = SimpleFileOptions::default()
                        .compression_method(CompressionMethod::Deflated);
                    zip.start_file(name, options)
                        .map_err(|err| err.to_string())?;
                    zip.write_all(
                        (serde_json::to_string_pretty(&meta).unwrap_or_default() + "\n").as_bytes(),
                    )
                    .map_err(|err| err.to_string())?;
                }
            }
        }
    }
    let manifest = json!({
        "created_at": editors::iso_now(),
        "parts": parts.iter().map(|part| part.token()).collect::<Vec<_>>(),
        "file_count": file_count,
        "byte_count": byte_count,
        "skipped": skipped,
        "project_cursor_dirs": project_dirs,
        "sources": {
            "user": roots.user_dir,
            "dot_cursor": roots.dot_dir,
        }
    });
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file("manifest.json", options)
        .map_err(|err| err.to_string())?;
    zip.write_all((serde_json::to_string_pretty(&manifest).unwrap_or_default() + "\n").as_bytes())
        .map_err(|err| err.to_string())?;
    zip.finish().map_err(|err| err.to_string())?;
    Ok(BackupResult {
        zip_path: output_zip.to_path_buf(),
        parts: parts.to_vec(),
        file_count,
        byte_count,
        skipped,
        project_cursor_dirs: project_dirs,
    })
}

fn pack_directory(
    zip: &mut ZipWriter<File>,
    source: &Path,
    arc_prefix: &str,
    file_count: &mut usize,
    byte_count: &mut u64,
    skipped: &mut Vec<String>,
) {
    if !source.exists() {
        return;
    }
    if source.is_file() {
        write_file(
            zip,
            source,
            &format!(
                "{arc_prefix}/{}",
                source
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("file")
            ),
            file_count,
            byte_count,
            skipped,
        );
        return;
    }
    let files = match walk_files(source) {
        Ok(files) => files,
        Err(err) => {
            skipped.push(format!("{} ({err})", source.display()));
            return;
        }
    };
    for file_path in files {
        let Ok(relative) = file_path.strip_prefix(source) else {
            skipped.push(file_path.to_string_lossy().into_owned());
            continue;
        };
        let arc = format!(
            "{arc_prefix}/{}",
            relative.to_string_lossy().replace('\\', "/")
        );
        write_file(zip, &file_path, &arc, file_count, byte_count, skipped);
    }
}

fn write_file(
    zip: &mut ZipWriter<File>,
    source: &Path,
    arcname: &str,
    file_count: &mut usize,
    byte_count: &mut u64,
    skipped: &mut Vec<String>,
) {
    let size = match source.metadata() {
        Ok(meta) => meta.len(),
        Err(err) => {
            skipped.push(format!("{} ({err})", source.display()));
            return;
        }
    };
    let method = if stored_suffix(source) {
        CompressionMethod::Stored
    } else {
        CompressionMethod::Deflated
    };
    let options = SimpleFileOptions::default().compression_method(method);
    if zip.start_file(arcname, options).is_err() {
        skipped.push(source.to_string_lossy().into_owned());
        return;
    }
    match std::fs::read(source) {
        Ok(bytes) => {
            if zip.write_all(&bytes).is_err() {
                skipped.push(source.to_string_lossy().into_owned());
                return;
            }
        }
        Err(err) => {
            skipped.push(format!("{} ({err})", source.display()));
            return;
        }
    }
    *file_count += 1;
    *byte_count += size;
}

fn safe_arc_name(project_root: &Path, index: usize) -> String {
    let stem: String = project_root
        .file_name()
        .and_then(|item| item.to_str())
        .unwrap_or("project")
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    let stem = stem.trim_matches('_');
    let stem = if stem.is_empty() { "project" } else { stem };
    format!("{index:02}_{}", &stem[..stem.len().min(48)])
}

pub fn format_backup_report(result: &BackupResult) -> String {
    let size_mb = result.byte_count as f64 / (1024.0 * 1024.0);
    let zip_mb = result
        .zip_path
        .metadata()
        .map(|item| item.len() as f64 / (1024.0 * 1024.0))
        .unwrap_or(0.0);
    let mut lines = vec![
        format!("ZIP: `{}` ({zip_mb:.1} MB)", result.zip_path.display()),
        format!(
            "Packed {} file(s), {size_mb:.1} MB source data.",
            result.file_count
        ),
        "Parts:".into(),
    ];
    lines.extend(
        result
            .parts
            .iter()
            .map(|part| format!("- {}", part.label())),
    );
    if !result.project_cursor_dirs.is_empty() {
        lines.push("Project `.cursor` folders:".into());
        lines.extend(
            result
                .project_cursor_dirs
                .iter()
                .map(|path| format!("- `{path}`")),
        );
    }
    if !result.skipped.is_empty() {
        lines.push(format!(
            "Skipped {} path(s) (locked or unreadable).",
            result.skipped.len()
        ));
        lines.extend(
            result
                .skipped
                .iter()
                .take(20)
                .map(|path| format!("- `{path}`")),
        );
        if result.skipped.len() > 20 {
            lines.push(format!("- … and {} more", result.skipped.len() - 20));
        }
        lines.push(
            "Some files were skipped; close Cursor and re-run for a consistent chat DB copy."
                .into(),
        );
    }
    lines.push(String::new());
    lines.push(
        "Restore: fully quit Cursor, then unpack over `%APPDATA%\\Cursor\\User`, `%USERPROFILE%\\.cursor`, and each project `.cursor` as needed.".into(),
    );
    lines.join("\n")
}

pub fn format_size(bytes: u64) -> String {
    harrix_rslib::file::format_byte_size(bytes as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_from_labels_maps_known_choices() {
        assert_eq!(
            parts_from_labels(&[PART_USER.into(), PART_EXT.into()]),
            vec![BackupPart::User, BackupPart::Extensions]
        );
    }

    #[test]
    fn pack_temp_cursor_backup_writes_manifest() {
        let root = std::env::temp_dir().join(format!("hsk-cursor-bak-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let user = root.join("User");
        std::fs::create_dir_all(user.join("globalStorage")).unwrap();
        std::fs::write(user.join("settings.json"), "{\"editor.fontSize\": 14}\n").unwrap();
        std::fs::write(
            user.join("globalStorage").join("state.vscdb"),
            b"sqlite-fake",
        )
        .unwrap();
        let dot = root.join(".cursor");
        std::fs::create_dir_all(dot.join("projects").join("demo")).unwrap();
        std::fs::write(dot.join("projects").join("demo").join("chat.jsonl"), "{}\n").unwrap();
        std::fs::create_dir_all(dot.join("extensions").join("ext")).unwrap();
        std::fs::write(
            dot.join("extensions").join("ext").join("package.json"),
            "{}\n",
        )
        .unwrap();
        let project = root.join("repo");
        std::fs::create_dir_all(project.join(".cursor")).unwrap();
        std::fs::write(project.join(".cursor").join("rules.mdc"), "rule\n").unwrap();
        let storage = user.join("workspaceStorage").join("ws1");
        std::fs::create_dir_all(&storage).unwrap();
        let uri = format!(
            "file:///{}",
            project
                .canonicalize()
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        );
        std::fs::write(
            storage.join("workspace.json"),
            json!({"folder": uri}).to_string(),
        )
        .unwrap();
        let roots = PackRoots {
            user_dir: user,
            dot_dir: dot,
            workspace_storage: root.join("User").join("workspaceStorage"),
        };
        let out = root.join("backup.zip");
        let result = pack_cursor_backup(
            &out,
            &[
                BackupPart::User,
                BackupPart::DotCursor,
                BackupPart::Extensions,
                BackupPart::ProjectCursor,
            ],
            &roots,
        )
        .unwrap();
        assert!(result.file_count >= 4);
        let file = File::open(&out).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        let names: Vec<String> = (0..archive.len())
            .map(|index| archive.by_index(index).unwrap().name().unwrap().to_string())
            .collect();
        assert!(names.iter().any(|name| name == "manifest.json"));
        assert!(names.iter().any(|name| name == "Cursor/User/settings.json"));
        assert!(names
            .iter()
            .any(|name| name == "Cursor/User/globalStorage/state.vscdb"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
