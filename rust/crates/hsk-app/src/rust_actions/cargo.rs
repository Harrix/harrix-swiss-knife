//! Cargo fmt / clippy / test / doc / new — Python `actions/rust` parity.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use serde_json::Value;

use crate::python::proc;

const CARGO_TIMEOUT: Duration = Duration::from_secs(900);
const RUST_TOOLCHAIN_HINT: &str =
    "Install the Rust toolchain (rustup) so `cargo`, `rustfmt`, and `clippy` are on PATH.";

pub fn cargo_available() -> bool {
    which_cargo().is_some()
}

pub fn is_rust_project(folder: &Path) -> bool {
    folder.join("Cargo.toml").is_file()
}

pub fn validate_cargo_package_name(name: &str) -> Option<String> {
    let stripped = name.trim();
    if stripped.is_empty() {
        return Some("Name must not be empty.".into());
    }
    if name.contains(' ') {
        return Some("Name must not contain spaces.".into());
    }
    let mut chars = stripped.chars();
    let Some(first) = chars.next() else {
        return Some("Name must not be empty.".into());
    };
    if !first.is_ascii_alphanumeric()
        || !chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
    {
        return Some(
            "Name must contain only English letters, digits, hyphens, and underscores.".into(),
        );
    }
    None
}

pub fn format_rust_project(folder: &Path) -> String {
    let mut lines = vec![
        format!("🔵 Starting cargo fmt in {}", folder.display()),
        "$ cargo fmt".into(),
    ];
    let out = run_cargo(folder, &["fmt"], CARGO_TIMEOUT);
    if !out.text.is_empty() {
        lines.push(out.text);
    }
    if !out.ok {
        lines.push(format!("❌ cargo fmt failed (exit code {}).", out.code));
        lines.push(format!("Hint: {RUST_TOOLCHAIN_HINT}"));
    } else {
        lines.push("✅ cargo fmt completed.".into());
    }
    lines.join("\n")
}

pub fn check_rust_project(folder: &Path) -> String {
    let mut lines = vec![format!("🔵 Starting Rust checks in {}", folder.display())];
    let steps: [(&str, &[&str]); 3] = [
        ("cargo fmt --check", &["fmt", "--check"]),
        ("cargo clippy --all-targets", &["clippy", "--all-targets"]),
        ("cargo test", &["test"]),
    ];
    let mut failed = Vec::new();
    for (label, args) in steps {
        lines.push(format!("$ {label}"));
        let out = run_cargo(folder, args, CARGO_TIMEOUT);
        if !out.text.is_empty() {
            lines.push(out.text);
        }
        if out.ok {
            lines.push(format!("✅ {label} completed."));
        } else {
            lines.push(format!("❌ {label} failed (exit code {}).", out.code));
            failed.push(label);
        }
    }
    if failed.is_empty() {
        lines.push("✅ Rust checks completed (fmt, clippy, test).".into());
    } else {
        lines.push(format!("❌ Rust checks failed: {}", failed.join(", ")));
        lines.push(format!("Hint: {RUST_TOOLCHAIN_HINT}"));
    }
    lines.join("\n")
}

pub fn check_rust_projects(root: &Path) -> String {
    let mut lines = vec!["🔵 Starting Rust checks for all projects".into()];
    if !cargo_available() {
        lines.push("❌ cargo not found on PATH.".into());
        return lines.join("\n");
    }
    let config = crate::config::load_app_config(root).unwrap_or(Value::Null);
    let Some(raw) = config.get("paths_rust_projects").and_then(Value::as_array) else {
        lines.push("❌ config \"paths_rust_projects\" must be a list.".into());
        return lines.join("\n");
    };
    let mut projects = Vec::new();
    for entry in raw {
        let Some(text) = entry.as_str() else {
            continue;
        };
        let path = PathBuf::from(text);
        if !path.is_dir() {
            lines.push(format!("⚠️ Skip (not a directory): {}", path.display()));
            continue;
        }
        if !is_rust_project(&path) {
            lines.push(format!("⚠️ Skip (no Cargo.toml): {}", path.display()));
            continue;
        }
        projects.push(path);
    }
    if projects.is_empty() {
        lines.push("❌ No valid Cargo projects in paths_rust_projects.".into());
        return lines.join("\n");
    }
    let mut failed = Vec::new();
    for project in &projects {
        lines.push(format!(
            "\n=== {} ({}) ===",
            project
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("project"),
            project.display()
        ));
        let report = check_rust_project(project);
        let ok = !report.contains("❌");
        lines.push(report);
        if !ok {
            failed.push(
                project
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("project")
                    .to_string(),
            );
        }
    }
    if failed.is_empty() {
        lines.push(format!(
            "\n✅ All projects passed all checks ({0}/{0}).",
            projects.len()
        ));
    } else {
        lines.push(format!(
            "\n❌ Checks failed in {} project(s):",
            failed.len()
        ));
        for name in failed {
            lines.push(format!("- {name}"));
        }
    }
    lines.join("\n")
}

pub fn build_rust_docs(folder: &Path) -> String {
    let mut lines = vec![
        format!("🔵 Starting cargo doc in {}", folder.display()),
        "$ cargo doc --no-deps".into(),
        "Crate docs are Markdown in rustdoc comments (`//!` / `///`).".into(),
    ];
    let out = run_cargo(folder, &["doc", "--no-deps"], CARGO_TIMEOUT);
    if !out.text.is_empty() {
        lines.push(out.text);
    }
    if !out.ok {
        lines.push(format!("❌ cargo doc failed (exit code {}).", out.code));
        lines.push(format!("Hint: {RUST_TOOLCHAIN_HINT}"));
        return lines.join("\n");
    }
    let indexes = docs_index_paths(folder);
    if indexes.is_empty() {
        lines.push(format!(
            "Documentation folder: {}",
            folder.join("target").join("doc").display()
        ));
    } else {
        lines.push("Documentation:".into());
        for path in indexes {
            lines.push(format!("- {}", path.display()));
        }
    }
    lines.push("✅ cargo doc completed.".into());
    lines.join("\n")
}

pub fn auto_name(folder: &Path, start_pattern: &str) -> String {
    let max_number = harrix_rslib::file::find_max_folder_number(folder, start_pattern);
    format!("{start_pattern}{:02}", max_number + 1)
}

pub fn create_cargo_project(root: &Path, folder: &Path, name: &str, library: bool) -> String {
    let package = name.trim().replace(' ', "-");
    if let Some(error) = validate_cargo_package_name(&package) {
        return format!("❌ {error}");
    }
    let dest = folder.join(&package);
    if dest.exists() {
        return format!("❌ Already exists: {}", dest.display());
    }
    if !cargo_available() {
        return format!("❌ cargo not found on PATH. {RUST_TOOLCHAIN_HINT}");
    }
    let mut args = vec!["new".to_string(), package.clone()];
    if library {
        args.push("--lib".into());
    }
    let mut lines = vec![format!("$ cargo {}", args.join(" "))];
    let out = run_cargo(
        folder,
        &args.iter().map(String::as_str).collect::<Vec<_>>(),
        Duration::from_secs(120),
    );
    if !out.text.is_empty() {
        lines.push(out.text);
    }
    if !out.ok || !dest.is_dir() {
        lines.push(format!("❌ cargo new failed (exit code {}).", out.code));
        return lines.join("\n");
    }
    seed_crate_docs(&dest, &package, library);
    write_project_readme(&dest, &package);
    let kind = if library { "library" } else { "binary" };
    lines.push(format!("✅ Created {kind} crate {}", dest.display()));
    let config = crate::config::load_app_config(root).unwrap_or(Value::Null);
    let editor = config.get("editor").and_then(Value::as_str).unwrap_or("");
    if let Some(opened) = open_in_editor(&dest, library, editor) {
        lines.push(opened);
    }
    lines.join("\n")
}

fn run_cargo(folder: &Path, args: &[&str], timeout: Duration) -> proc::CmdOut {
    let Some(cargo) = which_cargo() else {
        return proc::CmdOut {
            ok: false,
            code: -1,
            text: "❌ cargo not found on PATH.".into(),
        };
    };
    let argv: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();
    proc::run_argv(cargo, &argv, Some(folder), &[], &[], timeout)
}

fn which_cargo() -> Option<PathBuf> {
    let names = if cfg!(windows) {
        ["cargo.exe", "cargo"]
    } else {
        ["cargo", "cargo"]
    };
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        for name in names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn docs_index_paths(folder: &Path) -> Vec<PathBuf> {
    let doc_root = folder.join("target").join("doc");
    let Ok(entries) = std::fs::read_dir(&doc_root) else {
        return Vec::new();
    };
    let skip = ["src", "implementors", "settings"];
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if skip.contains(&name) {
            continue;
        }
        let index = path.join("index.html");
        if index.is_file() {
            found.push(index);
        }
    }
    found.sort();
    found
}

fn seed_crate_docs(project: &Path, name: &str, library: bool) {
    let root = project
        .join("src")
        .join(if library { "lib.rs" } else { "main.rs" });
    let Ok(original) = std::fs::read_to_string(&root) else {
        return;
    };
    if original.trim_start().starts_with("//!") {
        return;
    }
    let kind = if library { "Library" } else { "Binary" };
    let header = format!("//! {kind} crate `{name}`.\n\n");
    let _ = std::fs::write(root, format!("{header}{original}"));
}

fn write_project_readme(project: &Path, name: &str) {
    let text = format!(
        "# {name}\n\n\
         Crate documentation is Markdown in rustdoc comments (`//!` for the crate, \
         `///` for items). Build HTML with `cargo doc --no-deps`.\n\n\
         ## CLI\n\n\
         - `cargo fmt` — format the crate.\n\
         - `cargo clippy --all-targets` — lint the crate.\n\
         - `cargo test` — run tests.\n\
         - `cargo doc --no-deps` — build rustdoc HTML.\n"
    );
    let _ = std::fs::write(project.join("README.md"), text);
}

fn open_in_editor(project: &Path, library: bool, editor: &str) -> Option<String> {
    let command = editor.trim();
    if command.is_empty() {
        return None;
    }
    let source = project
        .join("src")
        .join(if library { "lib.rs" } else { "main.rs" });
    match Command::new(command)
        .args([
            "--new-window",
            &project.to_string_lossy(),
            &source.to_string_lossy(),
        ])
        .current_dir(project)
        .spawn()
    {
        Ok(_) => Some(format!("Opened {} in {command}.", project.display())),
        Err(err) => Some(format!("⚠️ Could not open editor `{command}`: {err}")),
    }
}
