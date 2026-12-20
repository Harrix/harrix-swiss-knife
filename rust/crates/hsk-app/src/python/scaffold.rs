//! New uv library/project/notebook and PyPI publish — Python `actions/python` parity.

use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::proc;

const PUBLISH_TIMEOUT: Duration = Duration::from_secs(600);

pub fn auto_name(folder: &Path, start_pattern: &str) -> String {
    let max_number = harrix_rslib::file::find_max_folder_number(folder, start_pattern);
    format!("{start_pattern}{:02}", max_number + 1)
}

pub fn create_library(root: &Path, folder: &Path, name: &str) -> String {
    let config = crate::config::load_app_config(root).unwrap_or(Value::Null);
    harrix_rslib::py::create_uv_new_library(
        &name.replace(' ', "-"),
        folder,
        cfg_str(&config, "editor"),
        cfg_str(&config, "cli_commands"),
    )
}

pub fn create_project(root: &Path, folder: &Path, name: &str) -> String {
    let config = crate::config::load_app_config(root).unwrap_or(Value::Null);
    harrix_rslib::py::create_uv_new_project(
        &name.replace(' ', "-"),
        folder,
        cfg_str(&config, "editor"),
        cfg_str(&config, "cli_commands"),
    )
}

pub fn create_notebook(root: &Path, folder: &Path, name: &str) -> String {
    let config = crate::config::load_app_config(root).unwrap_or(Value::Null);
    harrix_rslib::py::create_uv_new_notebook(
        &name.replace(' ', "-"),
        folder,
        cfg_str(&config, "editor"),
        cfg_str(&config, "cli_commands"),
    )
}

pub fn publish_library(library_path: &Path, token: &str) -> String {
    let mut lines = Vec::new();
    let version_out = run_tool(library_path, "uv", &["version", "--bump", "minor"], &[]);
    lines.push(version_out.text.clone());
    let new_version = version_out
        .text
        .split(" => ")
        .nth(1)
        .and_then(|rest| rest.lines().next())
        .unwrap_or("")
        .trim()
        .to_string();
    if new_version.is_empty() {
        lines.push("❌ Could not read bumped version.".into());
        return lines.join("\n");
    }
    lines.push(format!("New version: {new_version}"));
    lines.push(run_tool(library_path, "uv", &["sync", "--upgrade", "--active"], &[]).text);
    let dist_dir = library_path.join("dist");
    if dist_dir.is_dir() {
        let _ = std::fs::remove_dir_all(&dist_dir);
    }
    lines.push(run_tool(library_path, "uv", &["build"], &[]).text);
    let publish = run_tool(
        library_path,
        "uv",
        &["publish"],
        &[("UV_PUBLISH_TOKEN", token)],
    );
    if !publish.ok {
        lines.push(format!("❌ Command failed ({}): uv publish", publish.code));
    }
    lines.push(publish.text);
    lines.push(
        run_tool(
            library_path,
            "git",
            &["add", "pyproject.toml", "uv.lock"],
            &[],
        )
        .text,
    );
    let commit_msg = format!("🚀 Build version {new_version}");
    lines.push(run_tool(library_path, "git", &["commit", "-m", &commit_msg], &[]).text);
    lines.join("\n")
}

fn run_tool(cwd: &Path, program: &str, args: &[&str], env: &[(&str, &str)]) -> proc::CmdOut {
    let args: Vec<String> = args.iter().map(|item| (*item).to_string()).collect();
    let result = proc::run_argv(program, &args, Some(cwd), env, &[], PUBLISH_TIMEOUT);
    if !result.ok && !result.text.starts_with('❌') {
        proc::CmdOut {
            ok: false,
            code: result.code,
            text: format!(
                "❌ Command failed ({}): {program} {}\n{}",
                result.code,
                args.join(" "),
                result.text
            ),
        }
    } else {
        result
    }
}

fn cfg_str<'a>(config: &'a Value, key: &str) -> &'a str {
    config.get(key).and_then(Value::as_str).unwrap_or("")
}
