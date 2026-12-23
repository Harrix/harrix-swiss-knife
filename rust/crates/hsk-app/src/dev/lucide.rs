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

pub fn lucide_git_changes(root: &Path, dest: &Path) -> bool {
    let Ok(rel) = dest.strip_prefix(root) else {
        return false;
    };
    let rel = rel.to_string_lossy().replace('\\', "/");
    let status = proc::run(
        "git",
        &["status", "--porcelain", "-u", "--", &rel],
        Some(root),
        None,
        None,
    );
    status.ok && !status.stdout.trim().is_empty()
}

fn read_version(dest: &Path) -> String {
    std::fs::read_to_string(dest.join("VERSION.txt"))
        .unwrap_or_default()
        .trim()
        .to_string()
}
