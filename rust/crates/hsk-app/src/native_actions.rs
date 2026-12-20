//! Native implementations of remaining catalog `On*` actions.

use std::path::{Path, PathBuf};
use std::process::Command;

use gpui_kit::*;
use serde_json::Value;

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
        "OnCheckPythonProject"
        | "OnHarrixCheckPython"
        | "OnSortRuffFmtPythonCode"
        | "OnSortRuffFmtDocsPythonCode"
        | "OnNewUvLibrary"
        | "OnNewUvProject"
        | "OnNewUvNotebook"
        | "OnPublishPythonLibrary" => {
            run_folder_action(cx, root, dark, action_id);
            true
        }
        "OnFixTextWithAI"
        | "OnRewriteTextWithAI"
        | "OnFixTextWithAIFromClipboard"
        | "OnAddRussianWordFormsWithAI"
        | "OnSpeechToTextWithAI" => {
            run_text_ai(cx, root, dark, action_id);
            true
        }
        "OnCheckPythonProjects" => {
            show_bg(cx, dark, "Full PY check", {
                let root = root.clone();
                move || check_python_projects(&root)
            });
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
        "OnPullSiteSubmodules" => {
            show_bg(cx, dark, "Pull site submodules", {
                let root = root.clone();
                move || pull_site(&root)
            });
            true
        }
        "OnGenerateStaticSite"
        | "OnSliceHtmlTemplate"
        | "OnAddSiteContentSubmodule"
        | "OnFixSiteArticleLinkTitles"
        | "OnCheckSiteBlocking" => {
            run_site_action(cx, root, dark, action_id);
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

fn show_bg(cx: &mut App, dark: bool, title: &str, job: impl FnOnce() -> String + Send + 'static) {
    let title = title.to_string();
    cx.spawn(async move |cx| {
        let text = cx.background_executor().spawn(async move { job() }).await;
        let _ = cx.update(|cx| crate::text_result::show_text(cx, dark, &title, &text));
    })
    .detach();
}

fn pick_folder_then(
    cx: &mut App,
    _root: PathBuf,
    _dark: bool,
    prompt: &str,
    then: impl FnOnce(&mut App, PathBuf) + 'static,
) {
    let rx = cx.prompt_for_paths(PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some(prompt.to_string().into()),
    });
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(paths))) = rx.await else {
            return;
        };
        let Some(path) = paths.into_iter().next() else {
            return;
        };
        let _ = cx.update(|cx| then(cx, path));
    })
    .detach();
}

fn cfg(root: &Path) -> Value {
    crate::config::load_app_config(root).unwrap_or(Value::Null)
}

fn cfg_str(root: &Path, key: &str) -> String {
    cfg(root)
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn cfg_list(root: &Path, key: &str) -> Vec<String> {
    cfg(root)
        .get(key)
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(ToOwned::to_owned))
                .collect()
        })
        .unwrap_or_default()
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

fn run_folder_action(cx: &mut App, root: PathBuf, dark: bool, action_id: &str) {
    let id = action_id.to_string();
    pick_folder_then(cx, root, dark, "Select folder", move |cx, folder| {
        let job_id = id.clone();
        show_bg(cx, dark, &id, move || folder_job(&job_id, &folder));
    });
}

fn folder_job(id: &str, folder: &Path) -> String {
    match id {
        "OnCheckPythonProject" => run_cmd(Some(folder), "hsk", &["py", "check"]),
        "OnHarrixCheckPython" => run_cmd(Some(folder), "hsk", &["py", "harrix-check"]),
        "OnSortRuffFmtPythonCode" => run_cmd(Some(folder), "hsk", &["py", "ruff-sort"]),
        "OnSortRuffFmtDocsPythonCode" => run_cmd(Some(folder), "hsk", &["py", "ruff-sort-docs"]),
        "OnNewUvLibrary" => {
            harrix_rslib::py::create_uv_new_library("new-library", folder, "cursor", "")
        }
        "OnNewUvProject" => {
            harrix_rslib::py::create_uv_new_project("new-project", folder, "cursor", "")
        }
        "OnNewUvNotebook" => {
            harrix_rslib::py::create_uv_new_notebook("new-notebook", folder, "cursor", "")
        }
        "OnPublishPythonLibrary" => run_cmd(Some(folder), "uv", &["publish"]),
        _ => format!("No folder job for {id}"),
    }
}

fn run_text_ai(cx: &mut App, root: PathBuf, dark: bool, action_id: &str) {
    let id = action_id.to_string();
    if id == "OnFixTextWithAIFromClipboard" {
        let text = clipboard_text(cx);
        spawn_text_ai(cx, root, dark, id, text);
        return;
    }
    if id == "OnSpeechToTextWithAI" {
        show_bg(cx, dark, "Speech to text", move || speech_to_text(&root));
        return;
    }
    let initial = clipboard_text(cx);
    let prompt_id = id.clone();
    crate::text_result::prompt_text(cx, dark, &prompt_id, &initial, move |cx, text| {
        spawn_text_ai(cx, root.clone(), dark, id.clone(), text);
    });
}

fn spawn_text_ai(cx: &mut App, root: PathBuf, dark: bool, id: String, text: String) {
    let job_id = id.clone();
    show_bg(cx, dark, &id, move || text_ai_job(&root, &job_id, &text));
}

fn text_ai_job(root: &Path, id: &str, text: &str) -> String {
    let prompt_key = match id {
        "OnRewriteTextWithAI" => "speech_answer",
        "OnAddRussianWordFormsWithAI" => "speech_answer",
        _ => "speech_answer",
    };
    let prompt = cfg(root)
        .get("ai")
        .and_then(|ai| ai.get("prompts"))
        .and_then(|p| p.get(prompt_key))
        .and_then(Value::as_str)
        .unwrap_or("Return only the corrected text.")
        .to_string();
    let full = format!("{prompt}\n\n{text}");
    match crate::ai::connection(root, false)
        .and_then(|conn| crate::ai::chat(&conn, &full, &[], None, None))
    {
        Ok(out) => out,
        Err(err) => format!("❌ {err:#}"),
    }
}

fn speech_to_text(root: &Path) -> String {
    match crate::speech::record_wav(root, 6) {
        Ok(bytes) => match crate::ai::transcribe(root, &bytes, "audio/wav") {
            Ok(text) => text,
            Err(err) => format!("❌ {err:#}"),
        },
        Err(err) => format!("❌ {err:#}"),
    }
}

fn check_python_projects(root: &Path) -> String {
    let mut lines = Vec::new();
    for path in cfg_list(root, "paths_python_projects") {
        lines.push(format!("=== {path} ==="));
        lines.push(run_cmd(Some(Path::new(&path)), "hsk", &["py", "check"]));
    }
    lines.join("\n")
}

fn npm_script(root: &Path, script: &str) -> String {
    let dir = root.join("vscode/harrix-notes-explorer-hsk");
    if !dir.join("package.json").is_file() {
        return format!("❌ extension not found: {}", dir.display());
    }
    run_cmd(Some(&dir), "npm", &["run", script])
}

fn pull_site(root: &Path) -> String {
    let repo = cfg_str(root, "path_site_repo");
    run_cmd(
        Some(Path::new(&repo)),
        "git",
        &["submodule", "foreach", "git", "pull", "origin", "main"],
    )
}

fn run_site_action(cx: &mut App, root: PathBuf, dark: bool, action_id: &str) {
    let id = action_id.to_string();
    show_bg(cx, dark, action_id, move || site_job(&root, &id));
}

fn site_job(root: &Path, id: &str) -> String {
    match id {
        "OnGenerateStaticSite" => {
            let sites = cfg(root).get("paths_sites").cloned().unwrap_or(Value::Null);
            let Some(first) = sites.as_array().and_then(|a| a.first()) else {
                return "❌ paths_sites is empty".into();
            };
            let input = first.get("input").and_then(Value::as_str).unwrap_or("");
            let output = first.get("output").and_then(Value::as_str).unwrap_or("");
            run_cmd(Some(root), "hsk", &["site", "generate", input, output])
        }
        "OnSliceHtmlTemplate" => run_cmd(Some(root), "hsk", &["site", "slice-html-template"]),
        "OnAddSiteContentSubmodule" => {
            run_cmd(Some(root), "hsk", &["site", "add-content-submodule"])
        }
        "OnFixSiteArticleLinkTitles" => {
            run_cmd(Some(root), "hsk", &["site", "fix-article-link-titles"])
        }
        "OnCheckSiteBlocking" => {
            "Paste a URL into config or run `hsk site check-blocking URL`.".into()
        }
        _ => format!("No site job for {id}"),
    }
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
