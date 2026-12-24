//! Native VS Code tray actions — Python `actions/vscode` parity.

pub(crate) mod backup;
pub(crate) mod editors;
mod notes;
mod npm;
mod save_commands;

use std::path::PathBuf;

use gpui_kit::*;
use serde_json::Value;

use crate::dev::dialogs::{self, CheckItem, DialogResult};

/// Run one VS Code catalog action. Returns `false` when `action_id` is not VS Code.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return false;
    };
    let root = harrix_rslib::dev::get_project_root_from(globals.project_root());
    let dark = globals.dark();
    match action_id {
        "OnVscodeFormat" => {
            show_bg(cx, dark, "Format VS Code extension", move || {
                npm::run_format(&root)
            });
            true
        }
        "OnVscodeCheck" => {
            show_bg(cx, dark, "Check VS Code extension", move || {
                npm::run_check(&root)
            });
            true
        }
        "OnSyncHarrixNotesExplorer" => {
            show_bg(
                cx,
                dark,
                "Sync Harrix Notes Explorer public repo",
                move || notes::sync_public_repo(&root).1,
            );
            true
        }
        "OnInstallHarrixNotesExplorerExtension" => {
            start_install(cx, root, dark);
            true
        }
        "OnSyncSaveCommands" => {
            start_save_commands(cx, dark);
            true
        }
        "OnBackupCursor" => {
            start_backup(cx, dark);
            true
        }
        _ => false,
    }
}

fn start_install(cx: &mut App, root: PathBuf, dark: bool) {
    if !cfg!(windows) {
        show_now(
            cx,
            dark,
            "Update/install Harrix Notes Explorer extension for VS Code…",
            "This action is only available on Windows.",
        );
        return;
    }
    if !notes::hsk_extension_dir(&root).is_dir() {
        show_now(
            cx,
            dark,
            "Update/install Harrix Notes Explorer extension for VS Code…",
            &format!(
                "❌ HSK extension folder not found: {}",
                notes::hsk_extension_dir(&root).display()
            ),
        );
        return;
    }
    cx.spawn(async move |cx| {
        let root_job = root.clone();
        let (ok, log) = cx
            .background_executor()
            .spawn(async move { notes::sync_public_repo(&root_job) })
            .await;
        let _ = cx.update(|cx| {
            if !ok {
                show_now(
                    cx,
                    dark,
                    "Update/install Harrix Notes Explorer extension for VS Code…",
                    &log,
                );
                return;
            }
            pick_install_editors(cx, root, dark, log);
        });
    })
    .detach();
}

fn pick_install_editors(cx: &mut App, root: PathBuf, dark: bool, sync_log: String) {
    let config = crate::config::load_app_config(&root).unwrap_or(Value::Null);
    let public_repo = notes::resolve_public_repo_path(&config);
    let installed: Vec<&str> = editors::discover_installed();
    let items: Vec<CheckItem> = editors::SUPPORTED
        .iter()
        .map(|label| CheckItem {
            label: editors::choice_label(label, installed.contains(label)),
            checked: installed.contains(label) && editors::hsk_extension_installed(label),
            disabled: !installed.contains(label),
        })
        .collect();
    if public_repo.is_some() {
        let first = items.clone();
        let second: Vec<CheckItem> = editors::SUPPORTED
            .iter()
            .map(|label| CheckItem {
                label: editors::choice_label(label, installed.contains(label)),
                checked: false,
                disabled: !installed.contains(label),
            })
            .collect();
        dialogs::open_dual(
            cx,
            dark,
            "Update/install Harrix Notes Explorer extension for VS Code…",
            "Harrix Notes Explorer (HSK)",
            "Install or update the HSK extension for which editors?",
            first,
            "Harrix Notes Explorer (public)",
            "Install or update the public harrix-notes-explorer extension?",
            second,
            move |cx, result| {
                let DialogResult::Dual { first, second } = result else {
                    return;
                };
                let selected_hsk = selected_labels(&first);
                let selected_public = selected_labels(&second);
                let public = public_repo.clone();
                let log = sync_log.clone();
                show_bg(
                    cx,
                    dark,
                    "Update/install Harrix Notes Explorer extension for VS Code…",
                    move || {
                        let install = notes::install_extensions(
                            &root,
                            &selected_hsk,
                            &selected_public,
                            public.as_deref(),
                        );
                        format!("{log}\n{install}")
                    },
                );
            },
        );
        return;
    }
    dialogs::open_checks(
        cx,
        dark,
        "Update/install Harrix Notes Explorer extension for VS Code…",
        "Install or update Harrix Notes Explorer (HSK) for which editors?",
        items,
        Vec::new(),
        move |cx, result| {
            let DialogResult::Checks(flags) = result else {
                return;
            };
            let selected = selected_labels(&flags);
            if selected.is_empty() {
                return;
            }
            let log = sync_log.clone();
            show_bg(
                cx,
                dark,
                "Update/install Harrix Notes Explorer extension for VS Code…",
                move || {
                    let install = notes::install_extensions(&root, &selected, &[], None);
                    format!("{log}\n{install}")
                },
            );
        },
    );
}

fn start_save_commands(cx: &mut App, dark: bool) {
    let discovered = editors::discover_editors();
    let items: Vec<CheckItem> = editors::SUPPORTED
        .iter()
        .map(|label| {
            let enabled = discovered.contains(label)
                || editors::state_vscdb_path(label).is_some_and(|path| path.is_file());
            CheckItem {
                label: editors::choice_label(label, enabled),
                checked: enabled && editors::save_commands_extension_installed(label),
                disabled: !enabled,
            }
        })
        .collect();
    let checked_count = items.iter().filter(|item| item.checked).count();
    let items = if checked_count >= 2 {
        items
    } else {
        items
            .into_iter()
            .map(|mut item| {
                if !item.disabled {
                    item.checked = true;
                }
                item
            })
            .collect()
    };
    dialogs::open_checks(
        cx,
        dark,
        "Sync Saved Commands between editors…",
        "Union global Saved Commands across which editors? Close those editors before Apply.",
        items,
        Vec::new(),
        move |cx, result| {
            let DialogResult::Checks(flags) = result else {
                return;
            };
            let labels = selected_labels(&flags);
            if labels.len() < 2 {
                show_now(
                    cx,
                    dark,
                    "Sync Saved Commands between editors…",
                    "❌ Select at least two editors.",
                );
                return;
            }
            match save_commands::live_build_plan(&labels) {
                Ok(plan) => {
                    let report = save_commands::format_sync_report(&plan, false);
                    if !plan.has_writes() {
                        show_now(cx, dark, "Sync Saved Commands between editors…", &report);
                        return;
                    }
                    show_now(cx, dark, "Sync Saved Commands preview", &report);
                    dialogs::open_yes_no(
                        cx,
                        dark,
                        "Apply Saved Commands sync?",
                        "Write the merged Saved Commands into each selected editor?",
                        move |cx, result| {
                            if !matches!(result, DialogResult::Yes) {
                                return;
                            }
                            wait_editors_closed(cx, dark, labels, plan);
                        },
                    );
                }
                Err(err) => show_now(
                    cx,
                    dark,
                    "Sync Saved Commands between editors…",
                    &format!("❌ {err}"),
                ),
            }
        },
    );
}

fn wait_editors_closed(
    cx: &mut App,
    dark: bool,
    labels: Vec<String>,
    mut plan: save_commands::SyncPlan,
) {
    let running = editors::running_editor_names(&labels);
    if running.is_empty() {
        match save_commands::apply_sync_plan(
            &mut plan,
            true,
            false,
            |labels| editors::running_editor_names(labels),
            None,
        ) {
            Ok(_) => {
                let report = save_commands::format_sync_report(&plan, true);
                crate::text_result::show_result(
                    cx,
                    dark,
                    "Sync Saved Commands between editors…",
                    &report,
                    plan.backup_path.clone(),
                );
            }
            Err(err) => show_now(
                cx,
                dark,
                "Sync Saved Commands between editors…",
                &format!("❌ {err}"),
            ),
        }
        return;
    }
    dialogs::open_yes_no(
        cx,
        dark,
        "Close editors",
        &format!(
            "Close {}, then click Yes to continue sync.\n\nNo aborts without writing.",
            running.join(", ")
        ),
        move |cx, result| {
            if matches!(result, DialogResult::Yes) {
                wait_editors_closed(cx, dark, labels, plan);
            }
        },
    );
}

fn start_backup(cx: &mut App, dark: bool) {
    let roots = backup::PackRoots::live();
    let sizes = backup::estimate_part_sizes(&roots);
    let missing_user = !roots.user_dir.is_dir();
    let missing_dot = !roots.dot_dir.is_dir();
    let items: Vec<CheckItem> = backup::ALL_PARTS
        .iter()
        .map(|part| {
            let disabled = match part {
                backup::BackupPart::User => missing_user,
                backup::BackupPart::DotCursor | backup::BackupPart::Extensions => missing_dot,
                backup::BackupPart::ProjectCursor => false,
            };
            let size = sizes
                .iter()
                .find(|(item, _)| item == part)
                .map(|(_, bytes)| *bytes)
                .unwrap_or(0);
            CheckItem {
                label: format!("{} ({})", part.label(), backup::format_size(size)),
                checked: backup::DEFAULT_PARTS.contains(part) && !disabled,
                disabled,
            }
        })
        .collect();
    dialogs::open_checks(
        cx,
        dark,
        "Backup Cursor AI…",
        &format!(
            "Choose what to include. Chat history is inside Cursor User (`{}`).",
            roots
                .user_dir
                .join("globalStorage")
                .join("state.vscdb")
                .display()
        ),
        items,
        Vec::new(),
        move |cx, result| {
            let DialogResult::Checks(flags) = result else {
                return;
            };
            let labels: Vec<String> = backup::ALL_PARTS
                .iter()
                .zip(flags.iter())
                .filter(|(_, checked)| **checked)
                .map(|(part, _)| part.label().to_string())
                .collect();
            let parts = backup::parts_from_labels(&labels);
            if parts.is_empty() {
                show_now(
                    cx,
                    dark,
                    "Backup Cursor AI…",
                    "❌ Select at least one part.",
                );
                return;
            }
            if editors::cursor_running() {
                dialogs::open_yes_no(
                    cx,
                    dark,
                    "Backup Cursor AI…",
                    "Cursor is running. Chat databases may be locked or inconsistent.\n\nContinue anyway?",
                    move |cx, result| {
                        if matches!(result, DialogResult::Yes) {
                            run_backup(cx, dark, parts);
                        }
                    },
                );
                return;
            }
            run_backup(cx, dark, parts);
        },
    );
}

fn run_backup(cx: &mut App, dark: bool, parts: Vec<backup::BackupPart>) {
    crate::bg_jobs::show_result_bg(cx, dark, "Backing up Cursor…", move || {
        let output = backup::default_output_zip();
        let folder = output.parent().map(PathBuf::from);
        match backup::pack_cursor_backup(&output, &parts, &backup::PackRoots::live()) {
            Ok(result) => (backup::format_backup_report(&result), folder),
            Err(err) => (format!("❌ {err}"), folder),
        }
    });
}

fn selected_labels(flags: &[bool]) -> Vec<String> {
    editors::SUPPORTED
        .iter()
        .zip(flags.iter())
        .filter(|(_, checked)| **checked)
        .map(|(label, _)| (*label).to_string())
        .collect()
}

fn show_now(cx: &mut App, dark: bool, title: &str, text: &str) {
    crate::text_result::show_text(cx, dark, title, text);
}

fn show_bg(cx: &mut App, dark: bool, title: &str, job: impl FnOnce() -> String + Send + 'static) {
    crate::bg_jobs::show_text_bg(cx, dark, title, job);
}
