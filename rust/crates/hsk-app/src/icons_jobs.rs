//! Native Vector Icons Check / Beautify jobs.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

/// Resolve the icons repository from config, preferring `path_vector_icons`.
pub fn icons_repo(project_root: &Path) -> Option<PathBuf> {
    let config = crate::config::load_app_config(project_root)?;
    for key in ["path_vector_icons", "path_github"] {
        if let Some(path) = config.get(key).and_then(|value| value.as_str()) {
            let candidate = PathBuf::from(path);
            if candidate.join("icons").is_dir() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Read-only structural check of an icons repository.
pub fn check_images(repo: &Path) -> Result<String> {
    let icons = repo.join("icons");
    if !icons.is_dir() {
        anyhow::bail!("{} has no icons/ folder", repo.display());
    }
    let mut issues = Vec::new();
    for entry in std::fs::read_dir(&icons).with_context(|| format!("read {}", icons.display()))? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            issues.push(format!("Loose file: {}", path.display()));
        }
    }
    walk_notes(&icons, &icons, &mut issues)?;
    if issues.is_empty() {
        Ok(format!("Check passed for {}", repo.display()))
    } else {
        Ok(format!(
            "Check found {} issue(s):\n{}",
            issues.len(),
            issues.join("\n")
        ))
    }
}

fn walk_notes(root: &Path, dir: &Path, issues: &mut Vec<String>) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name == "img" || name == "files" {
            continue;
        }
        let md = path.join(format!("{name}.md"));
        if md.is_file() {
            if let Some((category, _)) = name.split_once("__") {
                let expected = root.join(category).join(&name);
                if path != expected && path.parent() != Some(root) {
                    issues.push(format!("Note folder mismatch: {}", path.display()));
                }
            }
            check_note_files(&path, &name, issues)?;
        } else {
            walk_notes(root, &path, issues)?;
        }
    }
    Ok(())
}

fn check_note_files(note: &Path, family: &str, issues: &mut Vec<String>) -> Result<()> {
    for entry in std::fs::read_dir(note)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            let folder = entry.file_name().to_string_lossy().to_string();
            if folder != "img" && folder != "files" {
                issues.push(format!("Unexpected folder {}", path.display()));
            }
            continue;
        }
        let file = entry.file_name().to_string_lossy().to_string();
        let allowed_featured = matches!(
            file.as_str(),
            "featured-image.svg" | "featured-image.ai" | "featured-image.pdf" | "featured-image.eps"
        );
        let allowed_md = file == format!("{family}.md");
        let allowed_family = file == family || file.starts_with(&format!("{family}_")) || file.starts_with(&format!("{family}."));
        if !(allowed_featured || allowed_md || allowed_family) {
            issues.push(format!("Unexpected file {}", path.display()));
        }
    }
    Ok(())
}

/// Rename markdown spaces to hyphens, drop generated `*.g.md`, optimize SVG files.
pub fn beautify_and_optimize(repo: &Path) -> Result<String> {
    let icons = repo.join("icons");
    if !icons.is_dir() {
        anyhow::bail!("{} has no icons/ folder", repo.display());
    }
    let mut renamed = 0usize;
    let mut deleted = 0usize;
    let mut optimized = 0usize;
    let mut saved = 0u64;
    walk_beautify(&icons, &mut renamed, &mut deleted, &mut optimized, &mut saved)?;
    Ok(format!(
        "Beautify {}: renamed {renamed}, deleted {deleted} generated files, optimized {optimized} SVG (saved {saved} bytes)",
        repo.display()
    ))
}

fn walk_beautify(
    dir: &Path,
    renamed: &mut usize,
    deleted: &mut usize,
    optimized: &mut usize,
    saved: &mut u64,
) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            walk_beautify(&path, renamed, deleted, optimized, saved)?;
            continue;
        }
        if name.ends_with(".g.md") && !name.ends_with(".include.g.md") {
            std::fs::remove_file(&path)?;
            *deleted += 1;
            continue;
        }
        if name.ends_with(".md") && name.contains(' ') {
            let target = path.with_file_name(name.replace(' ', "-"));
            if !target.exists() {
                std::fs::rename(&path, &target)?;
                *renamed += 1;
            }
            continue;
        }
        if path.extension().and_then(|ext| ext.to_str()) == Some("svg") {
            let before = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
            if harrix_rslib::img::optimize_svg(&path, None).is_ok() {
                let after = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(before);
                *optimized += 1;
                *saved += before.saturating_sub(after);
            }
        }
    }
    Ok(())
}
