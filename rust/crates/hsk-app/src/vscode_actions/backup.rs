//! Cursor backup ZIP packing and shared backup-root resolution.

use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::editors;

/// Text of a cancelled job, see `bg_jobs::show_result_bg`.
const CANCELLED: &str = "Command cancelled";
/// Files from this size get a Zip64 entry. It is below 4 GB, because a database may grow
/// while it is read.
const ZIP64_FROM: u64 = 2 * 1024 * 1024 * 1024;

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

pub fn default_output_zip(project_root: &Path) -> PathBuf {
    let stamp = editors::zip_stamp();
    backup_folder(project_root, "Cursor").join(format!("cursor-backup-{stamp}.zip"))
}

/// Folder `{path_backups}/{name}`, absolute and with `\\` as the report shows it.
pub fn backup_folder(project_root: &Path, name: &str) -> PathBuf {
    let config = crate::files::load_config(project_root);
    let folder = crate::files::resolve_backup_dir(project_root, &config).join(name);
    std::path::absolute(&folder).unwrap_or(folder)
}

/// Parts for the check boxes, which are listed as in `ALL_PARTS`.
pub fn parts_from_flags(flags: &[bool]) -> Vec<BackupPart> {
    ALL_PARTS
        .into_iter()
        .zip(flags)
        .filter(|(_, checked)| **checked)
        .map(|(part, _)| part)
        .collect()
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
    let mut seen = HashSet::new();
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
    if let Some(folder) = filled(&data, "folder") {
        return path_from_file_uri(folder);
    }
    if let Some(workspace) = filled(&data, "workspace") {
        return path_from_file_uri(workspace).and_then(|path| path.parent().map(Path::to_path_buf));
    }
    None
}

fn filled<'a>(data: &'a Value, key: &str) -> Option<&'a str> {
    data.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

/// Path of a `file:` URI. The editors write a drive as `file:///d%3A/GitHub`.
fn path_from_file_uri(uri: &str) -> Option<PathBuf> {
    let Some(rest) = uri.strip_prefix("file:") else {
        return Some(PathBuf::from(uri));
    };
    let rest = rest.split(['?', '#']).next().unwrap_or("");
    let (host, path) = match rest.strip_prefix("//") {
        Some(rest) => rest.split_at(rest.find('/').unwrap_or(rest.len())),
        None => ("", rest),
    };
    let mut text = percent_decode(path);
    if cfg!(windows) {
        if text.starts_with('/') && text.as_bytes().get(2) == Some(&b':') {
            text.remove(0);
        } else if !host.is_empty() {
            text = format!("//{host}{text}");
        }
        text = text.replace('/', "\\");
    }
    (!text.is_empty()).then(|| PathBuf::from(text))
}

fn percent_decode(text: &str) -> String {
    percent_encoding::percent_decode_str(text)
        .decode_utf8_lossy()
        .into_owned()
}

fn directory_size(path: &Path) -> u64 {
    walk_files(path)
        .iter()
        .map(|file| file.metadata().map(|item| item.len()).unwrap_or(0))
        .sum()
}

/// All files below `root`, or `root` itself when it is a file. An unreadable folder is
/// left out, and the rest is still listed.
fn walk_files(root: &Path) -> Vec<PathBuf> {
    fn rec(dir: &Path, linked: &mut HashSet<PathBuf>, files: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            let link = entry.file_type().is_ok_and(|kind| kind.is_symlink());
            if path.is_dir() {
                // Skills may be folder links. One target is packed once, so a loop ends.
                let fresh = !link
                    || path
                        .canonicalize()
                        .is_ok_and(|target| linked.insert(target));
                if fresh {
                    rec(&path, linked, files);
                }
            } else if path.is_file() {
                files.push(path);
            }
        }
    }
    if root.is_file() {
        return vec![root.to_path_buf()];
    }
    let mut files = Vec::new();
    let mut linked: HashSet<PathBuf> = root.canonicalize().into_iter().collect();
    rec(root, &mut linked, &mut files);
    files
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

/// Pack `parts` into `output_zip`. An unfinished ZIP is deleted.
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
    let file = File::create(output_zip).map_err(|err| err.to_string())?;
    let mut pack = Pack {
        zip: ZipWriter::new(file),
        file_count: 0,
        byte_count: 0,
        skipped: Vec::new(),
        project_dirs: Vec::new(),
    };
    let written = pack.write_all(parts, roots);
    let Pack {
        zip,
        file_count,
        byte_count,
        skipped,
        project_dirs,
    } = pack;
    let closed = zip.finish().map(drop).map_err(|err| err.to_string());
    if let Err(err) = written.and(closed) {
        let _ = std::fs::remove_file(output_zip);
        return Err(err);
    }
    Ok(BackupResult {
        zip_path: output_zip.to_path_buf(),
        parts: parts.to_vec(),
        file_count,
        byte_count,
        skipped,
        project_cursor_dirs: project_dirs,
    })
}

struct Pack {
    zip: ZipWriter<File>,
    file_count: usize,
    byte_count: u64,
    skipped: Vec<String>,
    project_dirs: Vec<String>,
}

impl Pack {
    fn write_all(&mut self, parts: &[BackupPart], roots: &PackRoots) -> Result<(), String> {
        for part in parts {
            self.part(*part, roots)?;
        }
        let manifest = json!({
            "created_at": editors::iso_now(),
            "parts": parts.iter().map(|part| part.token()).collect::<Vec<_>>(),
            "file_count": self.file_count,
            "byte_count": self.byte_count,
            "skipped": self.skipped,
            "project_cursor_dirs": self.project_dirs,
            "sources": {
                "user": roots.user_dir,
                "dot_cursor": roots.dot_dir,
            }
        });
        self.json("manifest.json", &manifest)
    }

    fn part(&mut self, part: BackupPart, roots: &PackRoots) -> Result<(), String> {
        match part {
            BackupPart::User => self.directory(&roots.user_dir, "Cursor/User"),
            BackupPart::DotCursor => {
                for entry in iter_dot_cursor_entries(&roots.dot_dir) {
                    let name = format!("dot-cursor/{}", file_name(&entry));
                    if entry.is_file() {
                        self.file(&entry, &name)?;
                    } else {
                        self.directory(&entry, &name)?;
                    }
                }
                Ok(())
            }
            BackupPart::Extensions => {
                self.directory(&roots.dot_dir.join("extensions"), "dot-cursor/extensions")
            }
            BackupPart::ProjectCursor => {
                let dirs = discover_project_cursor_dirs(&roots.workspace_storage);
                for (index, cursor_dir) in dirs.iter().enumerate() {
                    let project_root = cursor_dir.parent().unwrap_or(cursor_dir);
                    self.project_dirs
                        .push(cursor_dir.to_string_lossy().into_owned());
                    let safe = safe_arc_name(project_root, index + 1);
                    self.directory(cursor_dir, &format!("project-cursor/{safe}/.cursor"))?;
                    let meta = json!({
                        "project_root": project_root,
                        "cursor_dir": cursor_dir,
                    });
                    self.json(&format!("project-cursor/{safe}/project.json"), &meta)?;
                }
                Ok(())
            }
        }
    }

    fn json(&mut self, name: &str, value: &Value) -> Result<(), String> {
        let text = serde_json::to_string_pretty(value).map_err(|err| err.to_string())? + "\n";
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        self.zip
            .start_file(name, options)
            .map_err(|err| err.to_string())?;
        self.zip
            .write_all(text.as_bytes())
            .map_err(|err| err.to_string())
    }

    fn directory(&mut self, source: &Path, prefix: &str) -> Result<(), String> {
        for path in walk_files(source) {
            let relative = path
                .strip_prefix(source)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            self.file(&path, &format!("{prefix}/{relative}"))?;
        }
        Ok(())
    }

    /// Copy one file in blocks, because a chat database has many gigabytes. An unreadable
    /// file is skipped. Only a cancel or an error of the ZIP itself stops the backup.
    fn file(&mut self, source: &Path, name: &str) -> Result<(), String> {
        let opened = File::open(source).and_then(|file| Ok((file.metadata()?, file)));
        let (meta, mut file) = match opened {
            Ok(pair) => pair,
            Err(err) => {
                self.skipped.push(format!("{} ({err})", source.display()));
                return cancel_check();
            }
        };
        let mut options = SimpleFileOptions::default()
            .large_file(meta.len() >= ZIP64_FROM)
            .last_modified_time(zip_time(&meta));
        options = if stored_suffix(source) {
            options.compression_method(CompressionMethod::Stored)
        } else {
            // The fastest level, as in Python: the profile has many thousands of files.
            options
                .compression_method(CompressionMethod::Deflated)
                .compression_level(Some(1))
        };
        self.zip
            .start_file(name, options)
            .map_err(|err| err.to_string())?;
        let mut block = vec![0u8; 1024 * 1024];
        loop {
            cancel_check()?;
            match file.read(&mut block) {
                Ok(0) => break,
                Ok(size) => self
                    .zip
                    .write_all(&block[..size])
                    .map_err(|err| format!("Cannot write {name} to ZIP: {err}"))?,
                Err(err) => {
                    // A half of a database is worse than no file.
                    self.zip.abort_file().map_err(|err| err.to_string())?;
                    self.skipped.push(format!("{} ({err})", source.display()));
                    return Ok(());
                }
            }
        }
        self.file_count += 1;
        self.byte_count += meta.len();
        Ok(())
    }
}

fn cancel_check() -> Result<(), String> {
    if crate::job_cancel::cancelled() {
        return Err(CANCELLED.into());
    }
    Ok(())
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Local modification time of a file for its ZIP entry.
fn zip_time(meta: &std::fs::Metadata) -> zip::DateTime {
    meta.modified()
        .ok()
        .map(editors::local_time)
        .and_then(|(year, month, day, hour, minute, second)| {
            let part = |value: u16| value as u8;
            zip::DateTime::from_date_and_time(
                year,
                part(month),
                part(day),
                part(hour),
                part(minute),
                part(second),
            )
            .ok()
        })
        .unwrap_or_default()
}

fn safe_arc_name(project_root: &Path, index: usize) -> String {
    let stem: String = file_name(project_root)
        .chars()
        .map(|ch| {
            if ch.is_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    let stem: String = stem.trim_matches('_').chars().take(48).collect();
    let stem = if stem.is_empty() { "project" } else { &stem };
    format!("{index:02}_{stem}")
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_select_parts_in_order() {
        assert_eq!(
            parts_from_flags(&[true, false, true, false]),
            vec![BackupPart::User, BackupPart::Extensions]
        );
    }

    #[cfg(windows)]
    #[test]
    fn editor_uri_becomes_windows_path() {
        let path = |uri| path_from_file_uri(uri).unwrap();
        assert_eq!(
            path("file:///d%3A/GitHub/My%20App"),
            Path::new(r"d:\GitHub\My App")
        );
        assert_eq!(path("file:///D:/GitHub"), Path::new(r"D:\GitHub"));
        assert_eq!(path("file://nas/share/a"), Path::new(r"\\nas\share\a"));
    }

    #[test]
    fn archive_name_keeps_letters() {
        assert_eq!(
            safe_arc_name(Path::new("D:/Мой проект"), 3),
            "03_Мой_проект"
        );
        assert_eq!(safe_arc_name(Path::new("D:/..."), 1), "01_project");
        let long = "я".repeat(60);
        assert_eq!(safe_arc_name(Path::new(&long), 1).chars().count(), 51);
    }

    #[test]
    fn cancelled_backup_leaves_no_zip() {
        let root = std::env::temp_dir().join(format!("hsk-cursor-cancel-{}", std::process::id()));
        std::fs::create_dir_all(root.join("User")).unwrap();
        std::fs::write(root.join("User").join("settings.json"), "{}").unwrap();
        let roots = PackRoots {
            user_dir: root.join("User"),
            dot_dir: root.join(".cursor"),
            workspace_storage: root.join("none"),
        };
        let out = root.join("backup.zip");
        let token = crate::job_cancel::Token::new();
        token.cancel();
        crate::job_cancel::install(&token);
        let result = pack_cursor_backup(&out, &[BackupPart::User], &roots);
        crate::job_cancel::clear();
        assert_eq!(result.err().as_deref(), Some(CANCELLED));
        assert!(!out.exists());
        let _ = std::fs::remove_dir_all(&root);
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
        std::fs::write(dot.join("mcp.json"), "{}\n").unwrap();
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
                .to_string_lossy()
                .replace('\\', "/")
                .replacen(':', "%3A", 1)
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
        assert_eq!(result.file_count, 7);
        assert_eq!(result.project_cursor_dirs.len(), 1);
        let file = File::open(&out).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        let names: Vec<String> = (0..archive.len())
            .map(|index| archive.by_index(index).unwrap().name().unwrap().to_string())
            .collect();
        assert!(names.iter().any(|name| name == "manifest.json"));
        assert!(names.iter().any(|name| name == "Cursor/User/settings.json"));
        assert!(names.iter().any(|name| name == "dot-cursor/mcp.json"));
        assert!(names
            .iter()
            .any(|name| name == "Cursor/User/globalStorage/state.vscdb"));
        assert!(names
            .iter()
            .any(|name| name == "project-cursor/01_repo/.cursor/rules.mdc"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
