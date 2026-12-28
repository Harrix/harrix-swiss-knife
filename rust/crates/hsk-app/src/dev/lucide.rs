//! Download and optimize Lucide SVG icons.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use crate::android::proc;

use super::http;

const NPM_LATEST: &str = "https://registry.npmjs.org/lucide-static/latest";
const LICENSE_URL: &str = "https://raw.githubusercontent.com/lucide-icons/lucide/main/LICENSE";
const COMMIT_MESSAGE: &str = "⬆️ Update Lucide";

pub struct LucideSync {
    pub dest: PathBuf,
    pub old_version: String,
    pub new_version: String,
    pub svg_count: usize,
    pub log: Vec<String>,
}

pub fn lucide_dir(root: &Path) -> PathBuf {
    root.join("src")
        .join("harrix_swiss_knife")
        .join("assets")
        .join("lucide")
}

pub fn sync_lucide_icons(root: &Path, config: &Value) -> Result<LucideSync, String> {
    let dest = lucide_dir(root);
    std::fs::create_dir_all(&dest).map_err(|err| err.to_string())?;
    let old_version = read_version(&dest);
    let mut log = Vec::new();
    push_log(
        &mut log,
        format!("Fetching lucide-static metadata from {NPM_LATEST}"),
    );
    let meta = http::fetch_json(NPM_LATEST, root, config)?;
    let version = meta
        .get("version")
        .and_then(Value::as_str)
        .ok_or_else(|| "lucide-static metadata is missing version".to_string())?
        .to_string();
    let tarball = meta
        .get("dist")
        .and_then(|dist| dist.get("tarball"))
        .and_then(Value::as_str)
        .ok_or_else(|| "lucide-static metadata is missing tarball".to_string())?
        .to_string();
    push_log(
        &mut log,
        format!("Downloading lucide-static {version}: {tarball}"),
    );
    let tmp = std::env::temp_dir().join(format!("lucide-static-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(|err| err.to_string())?;
    let archive = tmp.join("lucide-static.tgz");
    http::download_to_path(&tarball, &archive, root, config)?;
    let extract = tmp.join("extract");
    std::fs::create_dir_all(&extract).map_err(|err| err.to_string())?;
    let tar = proc::run(
        "tar",
        &[
            "-xzf",
            &archive.display().to_string(),
            "-C",
            &extract.display().to_string(),
        ],
        None,
        None,
        Some(Duration::from_secs(120)),
    );
    if !tar.ok {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(format!(
            "Failed to extract lucide-static tarball: {}",
            tar.text()
        ));
    }
    let icons_src = extract.join("package").join("icons");
    if !icons_src.is_dir() {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(format!(
            "lucide-static tarball has no icons/ folder ({})",
            extract.display()
        ));
    }
    let mut svgs: Vec<PathBuf> = std::fs::read_dir(&icons_src)
        .map_err(|err| err.to_string())?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("svg"))
        .collect();
    svgs.sort();
    if svgs.is_empty() {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(format!("No SVG icons in {}", icons_src.display()));
    }
    let stage = tmp.join("stage");
    std::fs::create_dir_all(&stage).map_err(|err| err.to_string())?;
    for svg in &svgs {
        let name = svg.file_name().unwrap_or_default();
        std::fs::copy(svg, stage.join(name)).map_err(|err| err.to_string())?;
    }
    push_log(&mut log, format!("Optimizing {} SVGs…", svgs.len()));
    let mut staged: Vec<PathBuf> = std::fs::read_dir(&stage)
        .map_err(|err| err.to_string())?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("svg"))
        .collect();
    staged.sort();
    for (index, svg) in staged.iter().enumerate() {
        if index == 0 || (index + 1) % 250 == 0 || index + 1 == staged.len() {
            push_log(
                &mut log,
                format!("Optimizing SVGs… {}/{}", index + 1, staged.len()),
            );
        }
        harrix_rslib::img::optimize_svg(svg, None).map_err(|err| err.to_string())?;
    }
    let license_path = stage.join("LICENSE.txt");
    if http::download_to_path(LICENSE_URL, &license_path, root, config).is_err() {
        let package_license = extract.join("package").join("LICENSE");
        if package_license.is_file() {
            let _ = std::fs::copy(&package_license, &license_path);
        }
    }
    std::fs::write(stage.join("VERSION.txt"), format!("{version}\n"))
        .map_err(|err| err.to_string())?;
    let local_count = std::fs::read_dir(&dest)
        .ok()
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| {
                    entry.path().extension().and_then(|ext| ext.to_str()) == Some("svg")
                })
                .count()
        })
        .unwrap_or(0);
    push_log(
        &mut log,
        format!(
            "Replacing {local_count} local SVGs with {} from npm…",
            svgs.len()
        ),
    );
    if let Ok(entries) = std::fs::read_dir(&dest) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("svg") {
                let _ = std::fs::remove_file(path);
            }
        }
    }
    for svg in staged {
        let name = svg.file_name().unwrap_or_default();
        std::fs::copy(&svg, dest.join(name)).map_err(|err| err.to_string())?;
    }
    for name in ["LICENSE.txt", "VERSION.txt"] {
        let staged_file = stage.join(name);
        if staged_file.is_file() {
            std::fs::copy(&staged_file, dest.join(name)).map_err(|err| err.to_string())?;
        }
    }
    let svg_count = svgs.len();
    push_log(
        &mut log,
        format!(
            "Wrote and optimized {svg_count} SVGs to {} (lucide-static {version})",
            dest.display()
        ),
    );
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(LucideSync {
        dest,
        old_version,
        new_version: version,
        svg_count,
        log,
    })
}

fn push_log(log: &mut Vec<String>, line: String) {
    crate::console::print_line(&line);
    log.push(line);
}

pub fn commit_lucide_updates(root: &Path, dest: &Path) -> (bool, String) {
    let rel = match dest.strip_prefix(root) {
        Ok(path) => path.to_string_lossy().replace('\\', "/"),
        Err(_) => {
            return (
                false,
                format!(
                    "Lucide folder is outside the repository: {}",
                    dest.display()
                ),
            )
        }
    };
    let add = proc::run("git", &["add", "--", &rel], Some(root), None, None);
    if !add.ok {
        return (false, add.text());
    }
    let dirty = proc::run(
        "git",
        &["diff", "--cached", "--quiet"],
        Some(root),
        None,
        None,
    );
    if dirty.ok {
        return (true, "No Lucide changes to commit".into());
    }
    let commit = proc::run(
        "git",
        &["-c", "commit.gpgsign=false", "commit", "-m", COMMIT_MESSAGE],
        Some(root),
        None,
        None,
    );
    if !commit.ok {
        return (false, commit.text());
    }
    (true, format!("Committed `{COMMIT_MESSAGE}`"))
}

const MAX_THUMBNAILS: usize = 800;

/// Added and modified Lucide SVG names from `git status --porcelain`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LucideGitChanges {
    pub added: Vec<String>,
    pub modified: Vec<String>,
    pub had_non_svg: bool,
}

impl LucideGitChanges {
    pub fn has_changes(&self) -> bool {
        !self.added.is_empty() || !self.modified.is_empty() || self.had_non_svg
    }

    pub fn svg_names(&self) -> Vec<String> {
        let mut seen = std::collections::HashSet::new();
        let mut names = Vec::new();
        for name in self.added.iter().chain(self.modified.iter()) {
            if seen.insert(name.clone()) {
                names.push(name.clone());
            }
        }
        names
    }
}

/// Thumbnail sections and caption for the result dialog, matching Python.
pub fn thumbnail_sections(changes: &LucideGitChanges) -> (Vec<(String, Vec<String>)>, String) {
    let names = changes.svg_names();
    if names.is_empty() {
        return (Vec::new(), String::new());
    }
    let truncated: Vec<String> = names.into_iter().take(MAX_THUMBNAILS).collect();
    let truncated_set: std::collections::HashSet<&str> =
        truncated.iter().map(String::as_str).collect();
    let mut sections = Vec::new();
    if !changes.added.is_empty() {
        let added: Vec<String> = changes
            .added
            .iter()
            .filter(|name| truncated_set.contains(name.as_str()))
            .cloned()
            .collect();
        if !added.is_empty() {
            sections.push((format!("Added ({})", changes.added.len()), added));
        }
    }
    if !changes.modified.is_empty() {
        let modified: Vec<String> = changes
            .modified
            .iter()
            .filter(|name| truncated_set.contains(name.as_str()))
            .cloned()
            .collect();
        if !modified.is_empty() {
            sections.push((format!("Updated ({})", changes.modified.len()), modified));
        }
    }
    if sections.is_empty() {
        return (Vec::new(), String::new());
    }
    let mut caption = "SVG icons added or updated according to Git.".to_string();
    let total = changes.svg_names().len();
    if total > MAX_THUMBNAILS {
        caption.push_str(&format!(" Showing first {MAX_THUMBNAILS} of {total}."));
    }
    (sections, caption)
}

pub fn lucide_git_changes(root: &Path, dest: &Path) -> LucideGitChanges {
    let Ok(rel) = dest.strip_prefix(root) else {
        return LucideGitChanges::default();
    };
    let rel = rel.to_string_lossy().replace('\\', "/");
    let status = proc::run(
        "git",
        &[
            "-c",
            "core.quotepath=false",
            "status",
            "--porcelain",
            "-u",
            "--",
            &rel,
        ],
        Some(root),
        None,
        None,
    );
    if !status.ok || status.stdout.trim().is_empty() {
        return LucideGitChanges::default();
    }
    parse_lucide_git_changes(&status.stdout)
}

fn parse_lucide_git_changes(porcelain: &str) -> LucideGitChanges {
    let mut added = Vec::new();
    let mut modified = Vec::new();
    let mut had_non_svg = false;
    for raw in porcelain.lines() {
        if raw.len() < 4 {
            continue;
        }
        let status = &raw[..2];
        let rest = raw[3..].trim();
        let path = rest
            .rsplit_once(" -> ")
            .map(|(_, renamed)| renamed.trim())
            .unwrap_or(rest)
            .replace('\\', "/");
        let name = Path::new(&path)
            .file_name()
            .and_then(|item| item.to_str())
            .unwrap_or("");
        if !name.ends_with(".svg") {
            had_non_svg = true;
            continue;
        }
        let stem = name.trim_end_matches(".svg").to_string();
        match change_kind(status) {
            ChangeKind::Added => added.push(stem),
            ChangeKind::Modified => modified.push(stem),
            ChangeKind::Deleted => had_non_svg = true,
            ChangeKind::Other => {}
        }
    }
    added.sort();
    added.dedup();
    modified.sort();
    modified.dedup();
    LucideGitChanges {
        added,
        modified,
        had_non_svg,
    }
}

enum ChangeKind {
    Added,
    Modified,
    Deleted,
    Other,
}

fn change_kind(status: &str) -> ChangeKind {
    if status == "??" || status.contains('A') {
        return ChangeKind::Added;
    }
    if status.contains('D')
        && !status.contains('A')
        && !status.contains('M')
        && !status.contains('R')
    {
        return ChangeKind::Deleted;
    }
    if status.contains('M')
        || status.contains('R')
        || status.contains('C')
        || status.contains('T')
        || status.contains('U')
    {
        return ChangeKind::Modified;
    }
    ChangeKind::Other
}

fn read_version(dest: &Path) -> String {
    std::fs::read_to_string(dest.join("VERSION.txt"))
        .unwrap_or_default()
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::{parse_lucide_git_changes, thumbnail_sections};

    #[test]
    fn porcelain_splits_added_and_modified_svgs() {
        let porcelain = "?? src/harrix_swiss_knife/assets/lucide/new-icon.svg\n M src/harrix_swiss_knife/assets/lucide/old-icon.svg\n M src/harrix_swiss_knife/assets/lucide/VERSION.txt\n";
        let changes = parse_lucide_git_changes(porcelain);
        assert_eq!(changes.added, vec!["new-icon"]);
        assert_eq!(changes.modified, vec!["old-icon"]);
        assert!(changes.had_non_svg);
        assert!(changes.has_changes());
        let (sections, caption) = thumbnail_sections(&changes);
        assert_eq!(sections[0].0, "Added (1)");
        assert_eq!(sections[0].1, vec!["new-icon"]);
        assert_eq!(sections[1].0, "Updated (1)");
        assert_eq!(sections[1].1, vec!["old-icon"]);
        assert_eq!(caption, "SVG icons added or updated according to Git.");
    }
}
