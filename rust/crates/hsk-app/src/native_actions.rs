//! Native implementations of remaining catalog `On*` actions.

use gpui_kit::*;

/// Run a catalog action in Rust. Returns `false` when `main` already handled it
/// or the id is unknown.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    if cx.try_global::<crate::AppGlobals>().is_none() {
        return false;
    }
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
    if crate::vscode_actions::run(cx, action_id) {
        return true;
    }
    match action_id {
        "OnCommands" => {
            crate::show_or_open_window(cx);
            true
        }
        "OnHabits" => {
            crate::show_or_open_habits_window(cx);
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
        _ => false,
    }
}

/// Show usage stats for one action (Commands context menu).
pub fn show_usage_stats(cx: &mut App, class_name: &str) {
    // Python opens this through `OnShowActionUsageStats`, which increments usage.
    if let Some(globals) = cx.try_global::<crate::AppGlobals>() {
        crate::native_prefs::record_gui(&globals.project_root(), "OnShowActionUsageStats");
    }
    crate::dev::open_usage_stats(cx, Some(class_name));
}
