//! Native implementations of remaining catalog `On*` actions.

use std::path::{Path, PathBuf};
use std::process::Command;

use gpui_kit::*;

/// Run a catalog action in Rust. Returns `false` when `main` already handled it
/// or the id is unknown.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return false;
    };
    let root = globals.project_root();
    let dark = globals.dark();
    if crate::android::run(cx, action_id) {
        return true;
    }
    if crate::dev::run(cx, action_id) {
        return true;
    }
    if crate::files::run(cx, action_id) {
        return true;
    }
    if crate::icons_actions::run(cx, action_id) {
        return true;
    }
    if crate::images::run(cx, action_id) {
        return true;
    }
    if crate::markdown::run(cx, action_id) {
        return true;
    }
    if crate::python::run(cx, action_id) {
        return true;
    }
    if crate::rust_actions::run(cx, action_id) {
        return true;
    }
    if crate::site::run(cx, action_id) {
        return true;
    }
    if crate::text_actions::run(cx, action_id) {
        return true;
    }
    match action_id {
        "OnCommands" => {
            crate::show_or_open_window(cx);
            true
        }
        "OnHabits" => {
            crate::tracker_apps::open_habits(cx, root, dark);
            true
        }
        "OnBeatSaber" => {
            crate::show_or_open_beat_saber_window(cx);
            true
        }
        "OnSnippets" => {
            crate::toggle_quick_paste(cx);
            true
        }
        "OnGitCommit" => {
            crate::show_or_open_git_commit_window(cx);
            true
        }
        "OnRunMaintenanceChecklist" => {
            crate::show_or_open_maintenance_window(cx);
            true
        }
        "OnVscodeFormat" => {
            show_bg(cx, dark, "Format VS Code extension", {
                let root = root.clone();
                move || npm_script(&root, "format")
            });
            true
        }
        "OnVscodeCheck" => {
            show_bg(cx, dark, "Check VS Code extension", {
                let root = root.clone();
                move || npm_script(&root, "check")
            });
            true
        }
        "OnSyncHarrixNotesExplorer"
        | "OnInstallHarrixNotesExplorerExtension"
        | "OnSyncSaveCommands"
        | "OnBackupCursor" => {
            run_tool_action(cx, root, dark, action_id);
            true
        }
        _ => false,
    }
}

/// Show usage stats for one action (Commands context menu).
pub fn show_usage_stats(cx: &mut App, class_name: &str) {
    crate::dev::open_usage_stats(cx, Some(class_name));
}

fn show_bg(cx: &mut App, dark: bool, title: &str, job: impl FnOnce() -> String + Send + 'static) {
    let title = title.to_string();
    cx.spawn(async move |cx| {
        let text = cx.background_executor().spawn(async move { job() }).await;
        let _ = cx.update(|cx| crate::text_result::show_text(cx, dark, &title, &text));
    })
    .detach();
}

fn run_cmd(cwd: Option<&Path>, program: &str, args: &[&str]) -> String {
    let mut cmd = Command::new(program);
    cmd.args(args);
    if let Some(cwd) = cwd {
        cmd.current_dir(cwd);
    }
    match cmd.output() {
        Ok(out) => {
            let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
            let err = String::from_utf8_lossy(&out.stderr);
            if !err.trim().is_empty() {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(&err);
            }
            if text.trim().is_empty() {
                format!("{program} finished with {}", out.status)
            } else {
                text
            }
        }
        Err(err) => format!("❌ {program}: {err}"),
    }
}

fn npm_script(root: &Path, script: &str) -> String {
    let dir = root.join("vscode/harrix-notes-explorer-hsk");
    if !dir.join("package.json").is_file() {
        return format!("❌ extension not found: {}", dir.display());
    }
    run_cmd(Some(&dir), "npm", &["run", script])
}

fn run_tool_action(cx: &mut App, root: PathBuf, dark: bool, action_id: &str) {
    let id = action_id.to_string();
    show_bg(cx, dark, action_id, move || tool_job(&root, &id));
}

fn tool_job(root: &Path, id: &str) -> String {
    match id {
        "OnSyncHarrixNotesExplorer" => {
            run_cmd(Some(root), "hsk", &["vscode", "sync-notes-explorer"])
        }
        "OnInstallHarrixNotesExplorerExtension" => run_cmd(
            Some(root),
            "hsk",
            &["dev", "install-harrix-notes-explorer-hsk", "vscode"],
        ),
        "OnSyncSaveCommands" => run_cmd(Some(root), "hsk", &["vscode", "sync-save-commands"]),
        "OnBackupCursor" => run_cmd(Some(root), "hsk", &["vscode", "backup-cursor"]),
        _ => format!("No tool job for {id}"),
    }
}
