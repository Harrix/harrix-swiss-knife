//! Native Icons tray actions — Python `actions/apps` Check / Beautify parity.

use std::path::{Path, PathBuf};

use gpui_kit::*;

use crate::files;

/// Run one Icons catalog action. Returns `false` when `action_id` is not Icons.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return false;
    };
    let root = harrix_rslib::dev::get_project_root_from(globals.project_root());
    let dark = globals.dark();
    match action_id {
        "OnCheckImages" => {
            pick_note_repo(cx, root, dark, "Check images", |repo| {
                crate::icons_jobs::check_images(repo).unwrap_or_else(|err| format!("❌ {err}"))
            });
            true
        }
        "OnBeautifyAndOptimizeIcons" => {
            pick_note_repo(cx, root, dark, "Beautify and optimize icons", |repo| {
                crate::icons_jobs::beautify_and_optimize(repo)
                    .unwrap_or_else(|err| format!("❌ {err}"))
            });
            true
        }
        _ => false,
    }
}

fn pick_note_repo(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    title: &'static str,
    job: fn(&Path) -> String,
) {
    let folders = crate::icons_jobs::vector_icons_repo_choices(&root);
    let mut start = files::start_folder(&root, "path_github");
    if start.as_os_str().is_empty() {
        start = folders.first().map(PathBuf::from).unwrap_or_default();
    }
    files::pick_listed_folder(cx, dark, folders, start, move |cx, chosen| {
        match crate::icons_jobs::resolve_note_repo(&chosen) {
            Ok(repo) => files::show_bg(cx, dark, title, move || job(&repo)),
            Err(err) => files::show_now(cx, dark, title, err),
        }
    });
}
