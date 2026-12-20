//! Native Icons tray actions — Python `actions/apps` Check / Beautify parity.

use std::path::PathBuf;

use gpui_kit::*;

use crate::dev::dialogs::{self, ChoiceItem, DialogResult};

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
    job: fn(&std::path::Path) -> String,
) {
    let folders = crate::icons_jobs::vector_icons_repo_choices(&root);
    let mut items = vec![ChoiceItem {
        label: "📁 Select folder …".into(),
        description: String::new(),
    }];
    items.extend(folders.iter().map(|folder| ChoiceItem {
        label: format!("📁 {folder}"),
        description: String::new(),
    }));
    dialogs::open_choice(
        cx,
        dark,
        "📁 Select folder …",
        "Folders",
        items,
        move |cx, result| {
            let DialogResult::Choice(index) = result else {
                return;
            };
            if index == 0 {
                dialogs::pick_folder(cx, "Select folder", move |cx, path| {
                    if let Some(path) = path {
                        start_job(cx, dark, title, path, job);
                    }
                });
                return;
            }
            if let Some(folder) = folders.get(index - 1) {
                start_job(cx, dark, title, PathBuf::from(folder), job);
            }
        },
    );
}

fn start_job(
    cx: &mut App,
    dark: bool,
    title: &'static str,
    chosen: PathBuf,
    job: fn(&std::path::Path) -> String,
) {
    match crate::icons_jobs::resolve_note_repo(&chosen) {
        Ok(repo) => {
            let title = title.to_string();
            cx.spawn(async move |cx| {
                let text = cx
                    .background_executor()
                    .spawn(async move { job(&repo) })
                    .await;
                let _ = cx.update(|cx| crate::text_result::show_text(cx, dark, &title, &text));
            })
            .detach();
        }
        Err(err) => crate::text_result::show_text(cx, dark, title, &err),
    }
}
