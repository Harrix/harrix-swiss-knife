//! Git working-tree files for `--only-changed` Python checks and formatters.

use std::path::{Path, PathBuf};
use std::process::Command;

const FULL_TOOL_NAMES: &[&str] = &[
    "pyproject.toml",
    "uv.lock",
    "ruff.toml",
    ".ruff.toml",
    "ty.toml",
    "pytest.ini",
    "setup.cfg",
    "tox.ini",
];

/// Changed files under `folder`, or `None` when the folder is outside Git.
pub fn changed_files(folder: &Path, suffix: &str) -> Option<Vec<PathBuf>> {
    let root = git_root(folder)?;
    let mut out = Vec::new();
    for path in porcelain_files(&root) {
        if path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case(suffix.trim_start_matches('.')))
            && path.starts_with(folder)
        {
            out.push(path);
        }
    }
    out.sort_by(|a, b| {
        a.to_string_lossy()
            .to_lowercase()
            .cmp(&b.to_string_lossy().to_lowercase())
    });
    Some(out)
}

/// True when a dirty config file forces a full ty/ruff/Harrix pass.
pub fn force_full_tools(folder: &Path) -> bool {
    dirty_names(folder, FULL_TOOL_NAMES)
}

/// True when pytest config or conftest changed.
pub fn force_full_pytest(folder: &Path) -> bool {
    dirty_names(folder, FULL_TOOL_NAMES) || dirty_names(folder, &["conftest.py"])
}

/// Pytest files related to the changed Python files.
pub fn pytest_paths(folder: &Path, py_files: &[PathBuf]) -> Vec<PathBuf> {
    let tests = folder.join("tests");
    let mut selected = Vec::new();
    for path in py_files {
        let Ok(rel) = path.strip_prefix(folder) else {
            continue;
        };
        if rel.starts_with("tests") {
            selected.push(path.clone());
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        if stem == "__init__" {
            continue;
        }
        if stem.starts_with("test_") {
            selected.push(path.clone());
            continue;
        }
        if !tests.is_dir() {
            continue;
        }
        collect_named(&tests, &format!("test_{stem}.py"), &mut selected);
    }
    selected.sort();
    selected.dedup();
    selected
}

fn dirty_names(folder: &Path, names: &[&str]) -> bool {
    let Some(root) = git_root(folder) else {
        return false;
    };
    porcelain_files(&root).into_iter().any(|path| {
        path.starts_with(folder)
            && path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| names.iter().any(|wanted| name.eq_ignore_ascii_case(wanted)))
    })
}

fn git_root(path: &Path) -> Option<PathBuf> {
    let output = Command::new("git")
        .args([
            "-C",
            &path.to_string_lossy(),
            "rev-parse",
            "--show-toplevel",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let root = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if root.is_empty() {
        None
    } else {
        Some(PathBuf::from(root))
    }
}

fn porcelain_files(repo: &Path) -> Vec<PathBuf> {
    let output = Command::new("git")
        .args([
            "-C",
            &repo.to_string_lossy(),
            "-c",
            "core.quotepath=false",
            "status",
            "--porcelain",
            "--untracked-files=all",
            "--no-renames",
        ])
        .output();
    let Ok(output) = output else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut out = Vec::new();
    for line in text.lines() {
        if line.len() < 4 || line.as_bytes().get(2) != Some(&b' ') {
            continue;
        }
        let rel = line[3..].trim().trim_matches('"');
        let path = repo.join(rel);
        if path.is_file() && !out.contains(&path) {
            out.push(path);
        }
    }
    out
}

fn collect_named(folder: &Path, name: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_named(&path, name, out);
        } else if path.file_name().and_then(|item| item.to_str()) == Some(name) {
            out.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::changed_files;

    #[test]
    fn missing_git_folder_is_none() {
        let dir = std::env::temp_dir().join("hsk-only-changed-missing");
        let _ = std::fs::create_dir_all(&dir);
        assert!(changed_files(&dir, "py").is_none());
    }
}
