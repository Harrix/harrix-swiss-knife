//! Folder and clipboard File operations that call `harrix-rslib`.

use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

use gpui_kit::*;
use serde_json::Value;

use super::{cfg_list, load_config, show_now};

pub fn close_adobe() -> String {
    if !cfg!(windows) {
        return "❌ Windows only.".into();
    }
    let script = "Get-CimInstance Win32_Process | Where-Object { ($_.ExecutablePath -and ($_.ExecutablePath -match '(?i)[/\\\\]Adobe[/\\\\]')) -or ($_.Name -match '(?i)^Adobe') -or ($_.Name -match '(?i)Creative Cloud') } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue; Write-Output ('Stopped PID ' + $_.ProcessId + ' (' + $_.Name + ')') }";
    match Command::new("powershell")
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
    match harrix_rslib::file::check_featured_image(folder) {
        Ok((_, text)) => text,
        Err(err) => format!("❌ {err}"),
    }
}

pub fn check_featured_in_folders(root: &Path) -> String {
    let mut lines = Vec::new();
    for path in cfg_list(root, "paths_with_featured_image") {
        match harrix_rslib::file::check_featured_image(&path) {
            Ok((_, text)) => lines.push(text),
            Err(err) => lines.push(format!("❌ {path}: {err}")),
        }
    }
    lines.join("\n")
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
                .map(|name| name.to_string_lossy().to_ascii_lowercase())
                .cmp(
                    &right
                        .file_name()
                        .map(|name| name.to_string_lossy().to_ascii_lowercase()),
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

pub fn find_git_repos(root: &Path) -> Vec<std::path::PathBuf> {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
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
            .to_ascii_lowercase()
            .cmp(&file_name(right).to_ascii_lowercase())
    });
    children
        .into_iter()
        .filter(|child| child.is_dir() && !file_name(child).starts_with('.') && is_git_repo(child))
        .collect()
}

pub fn discard_git(folder: &Path) -> String {
    let repos = find_git_repos(folder);
    if repos.is_empty() {
        return format!("❌ No git repositories found in {}", folder.display());
    }
    let mut lines = vec![format!(
        "🔵 Found {} git repository(ies) under {} (discard)",
        repos.len(),
        folder.display()
    )];
    for repo in repos {
        discard_one_repo(&repo, &mut lines);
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
    Command::new("git")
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

pub fn flip_slashes_action(cx: &mut App, dark: bool) {
    let initial = clipboard_text(cx);
    crate::text_result::prompt_text(cx, dark, "Flip slashes", &initial, move |cx, text| {
        let converted = flip_slashes(&text);
        show_now(cx, dark, "Flip slashes", converted);
    });
}

pub fn flip_slashes(text: &str) -> String {
    let mut protected = Vec::new();
    let mut converted = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars.get(i) == Some(&'\\')
            && chars.get(i + 1) == Some(&'\\')
            && chars.get(i + 2) == Some(&':')
        {
            protected.push("\\\\:".to_string());
            converted.push_str(&format!("\u{e000}{}\u{e000}", protected.len() - 1));
            i += 3;
            continue;
        }
        if let Some(scheme) = protocol_at(&chars, i) {
            protected.push(scheme.clone());
            converted.push_str(&format!("\u{e000}{}\u{e000}", protected.len() - 1));
            i += scheme.chars().count();
            continue;
        }
        converted.push(chars[i]);
        i += 1;
    }
    converted = converted.replace("\\\\", "\u{e001}");
    converted = converted
        .replace('/', "\u{e002}")
        .replace('\\', "/")
        .replace('\u{e002}', "\\");
    converted = converted.replace('\u{e001}', "\\");
    for (index, original) in protected.iter().enumerate() {
        converted = converted.replace(&format!("\u{e000}{index}\u{e000}"), original);
    }
    converted
}

fn protocol_at(chars: &[char], start: usize) -> Option<String> {
    if !chars.get(start)?.is_ascii_alphabetic() {
        return None;
    }
    let mut i = start + 1;
    while i < chars.len()
        && (chars[i].is_ascii_alphanumeric() || matches!(chars[i], '+' | '.' | '-'))
    {
        i += 1;
    }
    if chars.get(i) != Some(&':') {
        return None;
    }
    if chars.get(i + 1) == Some(&'/') && chars.get(i + 2) == Some(&'/') {
        return Some(chars[start..i + 3].iter().collect());
    }
    if chars.get(i + 1) == Some(&'\\') && chars.get(i + 2) == Some(&'\\') {
        return Some(chars[start..i + 3].iter().collect());
    }
    None
}

fn clipboard_text(cx: &App) -> String {
    let Some(item) = cx.read_from_clipboard() else {
        return String::new();
    };
    for entry in item.entries() {
        if let gpui_kit::ClipboardEntry::String(text) = entry {
            return text.text().to_string();
        }
    }
    String::new()
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}
