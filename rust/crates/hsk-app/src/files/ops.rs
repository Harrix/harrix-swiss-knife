//! Folder and clipboard File operations that call `harrix-rslib`.

use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::{cfg_list, hidden_command, load_config};

pub fn close_adobe() -> String {
    if !cfg!(windows) {
        return "❌ Windows only.".into();
    }
    let script = "Get-CimInstance Win32_Process | Where-Object { ($_.ExecutablePath -and ($_.ExecutablePath -match '(?i)[/\\\\]Adobe[/\\\\]')) -or ($_.Name -match '(?i)^Adobe') -or ($_.Name -match '(?i)Creative Cloud') } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue; Write-Output ('Stopped PID ' + $_.ProcessId + ' (' + $_.Name + ')') }";
    match hidden_command("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ])
        .output()
    {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let mut lines = Vec::new();
            if stdout.is_empty() {
                lines.push("(no matching Adobe processes)".into());
            } else {
                lines.push(stdout);
            }
            if !stderr.is_empty() {
                lines.push(stderr);
            }
            lines.join("\n")
        }
        Err(err) => format!("❌ PowerShell not found: {err}"),
    }
}

pub fn lock_disks(root: &Path) -> String {
    let config = load_config(root);
    let drives = config
        .get("block_drives")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if drives.is_empty() {
        return "❌ config \"block_drives\" is missing or empty.".into();
    }
    let commands = drives
        .iter()
        .filter_map(Value::as_str)
        .map(|drive| format!("manage-bde -lock {drive}: -ForceDismount"))
        .collect::<Vec<_>>()
        .join("\n");
    match harrix_rslib::dev::run_powershell_script_as_admin(&commands) {
        Ok(text) => text,
        Err(err) => format!("❌ {err}"),
    }
}

pub fn check_featured(folder: &Path) -> String {
    featured_report(folder).unwrap_or_else(|err| format!("❌ {}: {err}", folder.display()))
}

/// Child folders of `folder` without a `featured-image.*` file. Files next to them are ignored.
fn featured_report(folder: &Path) -> std::io::Result<String> {
    let mut lines = Vec::new();
    for child in std::fs::read_dir(folder)? {
        let child = child?.path();
        if !child.is_dir() {
            continue;
        }
        let has_image = std::fs::read_dir(&child)?.flatten().any(|entry| {
            entry.path().is_file()
                && entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("featured-image")
        });
        if !has_image {
            lines.push(format!("❌ {} without featured-image", child.display()));
        }
    }
    if lines.is_empty() {
        lines.push(format!("✅ All correct in {}", folder.display()));
    }
    Ok(lines.join("\n"))
}

pub fn check_featured_in_folders(root: &Path) -> String {
    cfg_list(root, "paths_with_featured_image")
        .iter()
        .map(|path| check_featured(Path::new(path)))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn extract_zips(folder: &Path) -> String {
    format!(
        "🔵 Starting ZIP archive extraction for path: {}\n{}",
        folder.display(),
        harrix_rslib::file::apply_func(
            folder,
            ".zip",
            |path| Ok(harrix_rslib::file::extract_zip_archive(path).into()),
            None,
            None,
            false,
        )
    )
}

pub fn list_files(folder: &Path, ignore_hidden: bool) -> String {
    let result = harrix_rslib::file::list_files_simple(folder, ignore_hidden, false);
    if result.trim().is_empty() {
        format!("{}\n\n(no files found)", folder.display())
    } else {
        format!("{}\n\n{result}", folder.display())
    }
}

pub fn list_current_folder(folder: &Path) -> String {
    let items = match std::fs::read_dir(folder) {
        Ok(entries) => entries
            .flatten()
            .map(|entry| entry.path())
            .collect::<Vec<_>>(),
        Err(err) => return format!("{}\n\nFailed to read folder:\n{err}", folder.display()),
    };
    let mut items = items;
    items.sort_by(|left, right| {
        (!left.is_dir()).cmp(&(!right.is_dir())).then_with(|| {
            left.file_name()
                .map(|name| name.to_string_lossy().to_lowercase())
                .cmp(
                    &right
                        .file_name()
                        .map(|name| name.to_string_lossy().to_lowercase()),
                )
        })
    });
    let mut lines = Vec::new();
    for item in items {
        if item.is_dir() {
            lines.push(format!("{}/", file_name(&item)));
        } else if item.is_file() {
            lines.push(file_name(&item));
        }
    }
    let body = if lines.is_empty() {
        "(empty folder)".into()
    } else {
        lines.join("\n")
    };
    format!("{}\n\n{body}", folder.display())
}

pub fn rename_books(folder: &Path, fb2: bool, epub: bool, pdf: bool) -> String {
    let mut lines = Vec::new();
    if fb2 {
        lines.push(format!(
            "🔵 Starting FB2 file processing for path: {}",
            folder.display()
        ));
        lines.push(harrix_rslib::file::apply_func(
            folder,
            ".fb2",
            |path| Ok(harrix_rslib::file::rename_fb2_file(path).into()),
            None,
            None,
            false,
        ));
    }
    if epub {
        lines.push(format!(
            "🔵 Starting Epub file processing for path: {}",
            folder.display()
        ));
        lines.push(harrix_rslib::file::apply_func(
            folder,
            ".epub",
            |path| Ok(harrix_rslib::file::rename_epub_file(path).into()),
            None,
            None,
            false,
        ));
    }
    if pdf {
        lines.push(format!(
            "🔵 Starting PDF file processing for path: {}",
            folder.display()
        ));
        lines.push(harrix_rslib::file::apply_func(
            folder,
            ".pdf",
            |path| Ok(harrix_rslib::file::rename_pdf_file(path, false).into()),
            None,
            None,
            false,
        ));
    }
    lines.join("\n")
}

pub fn remove_empty_folders(folder: &Path) -> String {
    format!(
        "🔵 Starting empty folder cleanup for path: {}\n{}",
        folder.display(),
        harrix_rslib::file::remove_empty_folders(folder, None, true)
    )
}

pub fn rename_dates(folder: &Path) -> String {
    format!(
        "🔵 Starting date rename for path: {}\n{}",
        folder.display(),
        harrix_rslib::file::rename_files_date_dd_mm_yyyy_to_yyyy_mm_dd(folder)
    )
}

pub fn rename_by_mapping(folder: &Path, mapping: &HashMap<String, String>) -> String {
    let count = mapping.len();
    format!(
        "✅ Parsed {count} file mappings\n🔵 Starting file renaming for path: {}\n\
🔵 Renaming {count} file mappings\n{}",
        folder.display(),
        harrix_rslib::file::rename_files_by_mapping(folder, mapping)
    )
}

pub fn rename_largest(folder: &Path) -> String {
    match harrix_rslib::file::rename_largest_images_to_featured(folder) {
        Ok(text) => text,
        Err(err) => format!("❌ {err}"),
    }
}

pub fn parse_mapping(text: &str) -> Result<HashMap<String, String>, String> {
    let mut mapping = HashMap::new();
    for (index, line) in text.lines().enumerate() {
        let line_new = line.trim();
        if line_new.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line_new.split('\t').collect();
        if parts.len() != 2 {
            return Err(format!(
                "❌ Invalid format on line {}: '{line_new}'. Expected: old_filename<TAB>new_filename",
                index + 1
            ));
        }
        let old_name = parts[0].trim();
        let new_name = parts[1].trim();
        if old_name.is_empty() || new_name.is_empty() {
            return Err(format!(
                "❌ Empty filename on line {}: '{line_new}'",
                index + 1
            ));
        }
        mapping.insert(old_name.to_string(), new_name.to_string());
    }
    if mapping.is_empty() {
        return Err("❌ No valid mappings found in the text".into());
    }
    Ok(mapping)
}

/// `root` itself if it is a repository, else its immediate child repositories.
pub fn find_git_repos(root: &Path) -> Vec<PathBuf> {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let root = crate::icons_catalog::plain_path(&root);
    if !root.is_dir() {
        return Vec::new();
    }
    if is_git_repo(&root) {
        return vec![root];
    }
    let mut children: Vec<_> = match std::fs::read_dir(&root) {
        Ok(entries) => entries.flatten().map(|entry| entry.path()).collect(),
        Err(_) => return Vec::new(),
    };
    children.sort_by(|left, right| {
        file_name(left)
            .to_lowercase()
            .cmp(&file_name(right).to_lowercase())
    });
    children
        .into_iter()
        .filter(|child| child.is_dir() && !file_name(child).starts_with('.') && is_git_repo(child))
        .collect()
}

pub fn discard_git(folder: &Path, repos: &[PathBuf]) -> String {
    let mut lines = vec![format!(
        "🔵 Found {} git repository(ies) under {} (discard)",
        repos.len(),
        folder.display()
    )];
    for repo in repos {
        if crate::job_cancel::cancelled() {
            break;
        }
        discard_one_repo(repo, &mut lines);
    }
    lines.join("\n")
}

fn discard_one_repo(repo: &Path, lines: &mut Vec<String>) {
    let name = file_name(repo);
    let dirty = git_stdout(repo, &["status", "--porcelain"]);
    if dirty.trim().is_empty() {
        lines.push(format!("⚪ {name}: clean (no uncommitted changes)"));
        return;
    }
    lines.push(format!("🔵 {name}: discarding uncommitted changes…"));
    let reset = git_run(repo, &["reset", "--hard", "HEAD"]);
    if !reset.status.success() {
        lines.push(format!("❌ {name}: git reset failed: {}", git_err(&reset)));
        return;
    }
    let clean = git_run(repo, &["clean", "-fd"]);
    if !clean.status.success() {
        lines.push(format!("❌ {name}: git clean failed: {}", git_err(&clean)));
        return;
    }
    lines.push(format!("✅ {name}: discarded uncommitted changes"));
}

fn is_git_repo(path: &Path) -> bool {
    if !path.join(".git").exists() {
        return false;
    }
    git_stdout(path, &["rev-parse", "--is-inside-work-tree"]).trim() == "true"
}

fn git_stdout(cwd: &Path, args: &[&str]) -> String {
    let out = git_run(cwd, args);
    if out.status.success() {
        String::from_utf8_lossy(&out.stdout).into_owned()
    } else {
        String::new()
    }
}

fn git_run(cwd: &Path, args: &[&str]) -> std::process::Output {
    hidden_command("git")
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap_or_else(|_| std::process::Output {
            status: std::process::ExitStatus::default(),
            stdout: Vec::new(),
            stderr: b"git failed".to_vec(),
        })
}

fn git_err(out: &std::process::Output) -> String {
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if stderr.is_empty() {
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    } else {
        stderr
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::{check_featured, list_current_folder, parse_mapping};

    #[test]
    fn featured_check_ignores_files_next_to_folders() {
        let root = std::env::temp_dir().join(format!("hsk-featured-{}", std::process::id()));
        for name in ["good", "bad"] {
            std::fs::create_dir_all(root.join(name)).unwrap();
        }
        std::fs::write(root.join("note.txt"), "x").unwrap();
        std::fs::write(root.join("good").join("featured-image.jpg"), "x").unwrap();
        let text = check_featured(&root);
        let missing = check_featured(&root.join("nothing"));
        let _ = std::fs::remove_dir_all(&root);
        let bad = root.join("bad").display().to_string();
        assert_eq!(text, format!("❌ {bad} without featured-image"));
        assert!(missing.starts_with('❌'));
    }

    #[test]
    fn mapping_needs_a_tab_and_both_names() {
        let mapping = parse_mapping("a.txt\tb.txt\n\n c.txt\td.txt ").unwrap();
        assert_eq!(mapping.len(), 2);
        assert_eq!(mapping["c.txt"], "d.txt");
        assert!(parse_mapping("a.txt b.txt").unwrap_err().contains("line 1"));
        assert!(parse_mapping(" \n").unwrap_err().contains("No valid"));
    }

    #[test]
    fn folders_go_first_and_case_is_ignored() {
        let root = std::env::temp_dir().join(format!("hsk-list-{}", std::process::id()));
        std::fs::create_dir_all(root.join("zeta")).unwrap();
        for name in ["Яма.txt", "арка.txt", "b.txt", "A.txt"] {
            std::fs::write(root.join(name), "x").unwrap();
        }
        let text = list_current_folder(&root);
        let _ = std::fs::remove_dir_all(&root);
        let names: Vec<_> = text.lines().skip(2).collect();
        assert_eq!(names, ["zeta/", "A.txt", "b.txt", "арка.txt", "Яма.txt"]);
    }
}
