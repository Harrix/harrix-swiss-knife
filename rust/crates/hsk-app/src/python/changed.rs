//! Git working-tree files for the "Only changed files" mode, as `--only-changed` in Python.

use std::path::{Path, PathBuf};

use crate::files::hidden_command;
use crate::markdown::beautify::resolve;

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

/// Changed, added and untracked files under `folder`, or `None` outside Git.
pub fn changed_files(folder: &Path) -> Option<Vec<PathBuf>> {
    let folder = resolve(folder);
    let root = git(&folder, &["rev-parse", "--show-toplevel"])?;
    let root = resolve(Path::new(root.trim()));
    let status = git(
        &root,
        &[
            "status",
            "--porcelain",
            "-z",
            "--untracked-files=all",
            "--no-renames",
        ],
    )
    .unwrap_or_default();
    let mut files: Vec<PathBuf> = porcelain_paths(&status)
        .map(|path| root.join(path.replace('/', std::path::MAIN_SEPARATOR_STR)))
        .filter(|path| path.starts_with(&folder) && path.is_file())
        .collect();
    files.sort_by_cached_key(|path| path.to_string_lossy().to_lowercase());
    Some(files)
}

/// Files of `files` with the extension `ext`, without a dot.
pub fn with_ext(files: &[PathBuf], ext: &str) -> Vec<PathBuf> {
    files
        .iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|found| found.eq_ignore_ascii_case(ext))
        })
        .cloned()
        .collect()
}

/// Whether a changed config file forces ty, ruff and Harrix PY on the whole project.
pub fn force_full_tools(files: &[PathBuf]) -> bool {
    has_name(files, FULL_TOOL_NAMES)
}

/// Whether a changed config file or `conftest.py` forces the whole test suite.
pub fn force_full_pytest(files: &[PathBuf]) -> bool {
    force_full_tools(files) || has_name(files, &["conftest.py"])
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
        collect_named(&tests, &format!("test_{stem}.py"), &mut selected);
    }
    selected.sort_by_cached_key(|path| path.to_string_lossy().to_lowercase());
    selected.dedup();
    selected
}

/// Path relative to `folder` with `/`, as Python prints it.
pub fn relative(folder: &Path, path: &Path) -> String {
    path.strip_prefix(folder)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn has_name(files: &[PathBuf], names: &[&str]) -> bool {
    files.iter().any(|path| {
        path.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| names.iter().any(|wanted| name.eq_ignore_ascii_case(wanted)))
    })
}

/// Output of `git -C folder args`, or `None` when the command fails.
fn git(folder: &Path, args: &[&str]) -> Option<String> {
    let output = hidden_command("git")
        .arg("-C")
        .arg(folder)
        .args(args)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Paths of `git status --porcelain -z`: `XY path` records that end with NUL.
fn porcelain_paths(status: &str) -> impl Iterator<Item = &str> {
    status
        .split('\0')
        .filter(|record| record.as_bytes().get(2) == Some(&b' '))
        .filter_map(|record| record.get(3..))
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
    use super::{changed_files, force_full_pytest, force_full_tools, porcelain_paths, with_ext};
    use std::path::PathBuf;

    #[test]
    fn missing_git_folder_is_none() {
        let dir = std::env::temp_dir().join("hsk-only-changed-missing");
        let _ = std::fs::create_dir_all(&dir);
        assert!(changed_files(&dir).is_none());
        let _ = std::fs::remove_dir(&dir);
    }

    #[test]
    fn records_keep_spaces_and_cyrillic() {
        let status = " M src/a b.py\0?? tests/тест.py\0";
        let paths: Vec<&str> = porcelain_paths(status).collect();
        assert_eq!(paths, ["src/a b.py", "tests/тест.py"]);
    }

    #[test]
    fn config_files_widen_the_check() {
        let files = [PathBuf::from("p/tests/conftest.py")];
        assert!(!force_full_tools(&files));
        assert!(force_full_pytest(&files));
        assert_eq!(with_ext(&files, "PY").len(), 1);
        assert!(force_full_tools(&[PathBuf::from("p/PyProject.toml")]));
    }
}
