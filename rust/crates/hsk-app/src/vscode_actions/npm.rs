//! Biome format/check for the Notes Explorer extension.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::python::proc::{run_argv, CmdOut};

pub fn resolve_extension_dir(project_root: &Path) -> Option<PathBuf> {
    let dir = project_root
        .join("vscode")
        .join("harrix-notes-explorer-hsk");
    if dir.is_dir() && dir.join("package.json").is_file() {
        Some(dir)
    } else {
        None
    }
}

pub fn resolve_npm() -> Option<PathBuf> {
    let path = std::env::var("PATH").ok()?;
    for name in ["npm.cmd", "npm"] {
        for dir in std::env::split_paths(&path) {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

pub fn run_format(project_root: &Path) -> String {
    run_biome(project_root, "format", "Biome format")
}

pub fn run_check(project_root: &Path) -> String {
    run_biome(project_root, "check", "Biome check")
}

fn run_biome(project_root: &Path, script: &str, title: &str) -> String {
    let Some(extension_dir) = resolve_extension_dir(project_root) else {
        return "❌ vscode/harrix-notes-explorer-hsk or package.json not found.".into();
    };
    let Some(npm) = resolve_npm() else {
        return "❌ npm not found on PATH. Install Node.js, then retry.".into();
    };
    let mut lines = vec![format!(
        "🔵 Starting {title} in {}",
        extension_dir.display()
    )];
    match ensure_node_modules(&extension_dir, &npm) {
        Ok(Some(install)) => {
            let cmd = if extension_dir.join("package-lock.json").is_file() {
                "$ npm ci"
            } else {
                "$ npm install"
            };
            lines.push(cmd.into());
            if !install.text.trim().is_empty() {
                lines.push(install.text.clone());
            }
            if !install.ok {
                lines.push(format!(
                    "❌ npm install failed (exit code {}).",
                    install.code
                ));
                return lines.join("\n");
            }
        }
        Ok(None) => {}
        Err(err) => return err,
    }
    lines.push(format!("$ npm run {script}"));
    let process = run_npm(&npm, &extension_dir, &["run", script]);
    if !process.text.trim().is_empty() {
        lines.push(process.text.clone());
    }
    if process.ok {
        lines.push(format!("✅ {title} completed."));
    } else {
        lines.push(format!(
            "❌ npm run {script} failed (exit code {}).",
            process.code
        ));
    }
    lines.join("\n")
}

fn ensure_node_modules(extension_dir: &Path, npm: &Path) -> Result<Option<CmdOut>, String> {
    if extension_dir
        .join("node_modules")
        .join("@biomejs")
        .join("biome")
        .is_dir()
    {
        return Ok(None);
    }
    let arg = if extension_dir.join("package-lock.json").is_file() {
        "ci"
    } else {
        "install"
    };
    Ok(Some(run_npm(npm, extension_dir, &[arg])))
}

fn run_npm(npm: &Path, cwd: &Path, args: &[&str]) -> CmdOut {
    let args: Vec<String> = args.iter().map(|item| (*item).to_string()).collect();
    run_argv(npm, &args, Some(cwd), &[], &[], Duration::from_secs(600))
}
