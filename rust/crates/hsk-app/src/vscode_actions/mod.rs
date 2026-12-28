//! Native VS Code tray actions — Python `actions/vscode` parity.

pub(crate) mod backup;
pub(crate) mod editors;
mod notes;
mod npm;
mod save_commands;

use std::path::PathBuf;

use gpui_kit::*;
use serde_json::Value;

use crate::dev::dialogs::{self, CheckItem, ChecksExtra, DialogResult};

const INSTALL_TITLE: &str = "Update/install Harrix Notes Explorer extension for VS Code…";
const SAVE_COMMANDS_TITLE: &str = "Sync Saved Commands between editors…";
const BACKUP_TITLE: &str = "Backup Cursor AI…";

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
            start_save_commands(cx, root, dark);
            true
        }
        "OnBackupCursor" => {
            start_backup(cx, root, dark);
            true
        }
        _ => false,
    }
}

fn start_install(cx: &mut App, root: PathBuf, dark: bool) {
    if !cfg!(windows) {
        let text = "This action is only available on Windows.";
        show_now(cx, dark, INSTALL_TITLE, text);
        return;
    }
    let job_root = root.clone();
    let job = move || notes::sync_public_repo(&job_root);
    crate::bg_jobs::run_bg(cx, dark, INSTALL_TITLE, job, move |cx, (ok, log)| {
        if ok {
            pick_install_editors(cx, root, dark, log);
        } else {
            show_now(cx, dark, INSTALL_TITLE, &log);
        }
    });
}

fn pick_install_editors(cx: &mut App, root: PathBuf, dark: bool, sync_log: String) {
    let config = crate::config::load_app_config(&root).unwrap_or(Value::Null);
    let public_repo = notes::resolve_public_repo_path(&config);
    let installed: Vec<&str> = editors::discover_installed();
    let items = editor_items(&installed, editors::hsk_extension_installed);
    if public_repo.is_none() {
        dialogs::open_checks(
            cx,
            dark,
            INSTALL_TITLE,
            "Install or update Harrix Notes Explorer (HSK) for which editors? Grayed items are not detected on this system. Unchecked editors are skipped.",
            items,
            move |cx, result| {
                let selected = match result {
                    DialogResult::Checks(flags) => selected_labels(&flags),
                    _ => Vec::new(),
                };
                install(cx, root, dark, sync_log, selected, Vec::new(), None);
            },
        );
        return;
    }
    dialogs::open_dual(
        cx,
        dark,
        INSTALL_TITLE,
        "Harrix Notes Explorer (HSK)",
        "Install or update the HSK extension for which editors? Grayed items are not detected on this system. Unchecked editors are skipped.",
        items,
        "Harrix Notes Explorer (public)",
        "Install or update the public harrix-notes-explorer extension for which editors? Same list as above; all unchecked by default. Grayed items are not detected.",
        editor_items(&installed, |_| false),
        move |cx, result| {
            let (hsk, public) = match result {
                DialogResult::Dual { first, second } => {
                    (selected_labels(&first), selected_labels(&second))
                }
                _ => Default::default(),
            };
            install(cx, root, dark, sync_log, hsk, public, public_repo);
        },
    );
}

/// Install into the selected editors. Without a choice show only what the sync has done.
fn install(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    sync_log: String,
    hsk: Vec<String>,
    public: Vec<String>,
    public_repo: Option<PathBuf>,
) {
    if hsk.is_empty() && public.is_empty() {
        crate::bg_jobs::mark_cancelled();
        show_now(cx, dark, INSTALL_TITLE, &sync_log);
        return;
    }
    show_bg(cx, dark, INSTALL_TITLE, move || {
        let log = notes::install_extensions(&root, &hsk, &public, public_repo.as_deref());
        format!("{sync_log}\n{log}")
    });
}

fn start_save_commands(cx: &mut App, root: PathBuf, dark: bool) {
    let discovered = editors::discover_editors();
    let mut items = editor_items(&discovered, editors::save_commands_extension_installed);
    if items.iter().filter(|item| item.checked).count() < save_commands::MIN_SYNC {
        for item in &mut items {
            item.checked = !item.disabled;
        }
    }
    dialogs::open_checks(
        cx,
        dark,
        SAVE_COMMANDS_TITLE,
        "Union global Saved Commands (Save Commands extension) across which editors? Workspace-scoped commands are not copied. Close those editors before Apply. Grayed items are not detected on this system.",
        items,
        move |cx, result| {
            let labels = match result {
                DialogResult::Checks(flags) => selected_labels(&flags),
                _ => Vec::new(),
            };
            match labels.len() {
                0 => crate::bg_jobs::mark_cancelled(),
                1 => {
                    let text = "❌ Select at least two editors.";
                    show_now(cx, dark, SAVE_COMMANDS_TITLE, text);
                }
                _ => preview_save_commands(cx, root, dark, labels),
            }
        },
    );
}

fn preview_save_commands(cx: &mut App, root: PathBuf, dark: bool, labels: Vec<String>) {
    let job = move || save_commands::live_build_plan(&labels);
    crate::bg_jobs::run_bg(cx, dark, SAVE_COMMANDS_TITLE, job, move |cx, plan| {
        let plan = match plan {
            Ok(plan) => plan,
            Err(err) => {
                show_now(cx, dark, SAVE_COMMANDS_TITLE, &format!("❌ {err}"));
                return;
            }
        };
        let report = save_commands::format_sync_report(&plan, false);
        if !plan.has_writes() {
            show_now(cx, dark, SAVE_COMMANDS_TITLE, &report);
            return;
        }
        crate::text_result::show_apply_report(
            cx,
            dark,
            SAVE_COMMANDS_TITLE,
            &report,
            None,
            move |cx| apply_when_closed(cx, root, dark, plan),
        );
    });
}

/// Editors write their `state.vscdb` on exit, so ask until all of them are closed.
fn apply_when_closed(cx: &mut App, root: PathBuf, dark: bool, mut plan: save_commands::SyncPlan) {
    let labels: Vec<String> = plan.editors.iter().map(|item| item.label.clone()).collect();
    let running = editors::running_editor_names(&labels);
    if running.is_empty() {
        crate::bg_jobs::show_result_bg(cx, dark, SAVE_COMMANDS_TITLE, move || {
            match save_commands::live_apply_plan(&mut plan, &root) {
                Ok(()) => (
                    save_commands::format_sync_report(&plan, true),
                    plan.backup_path,
                ),
                Err(err) => (format!("❌ {err}"), plan.backup_path),
            }
        });
        return;
    }
    let message = format!(
        "Close {}, then click OK to continue sync.\n\nCancel aborts without writing.",
        running.join(", ")
    );
    let buttons = crate::dialog_parts::OK_CANCEL;
    crate::dialog_parts::open_question(
        cx,
        dark,
        "Close editors",
        &message,
        buttons,
        move |cx, ok| {
            if ok {
                apply_when_closed(cx, root, dark, plan);
            } else {
                crate::bg_jobs::show_cancelled(cx);
            }
        },
    );
}

fn start_backup(cx: &mut App, root: PathBuf, dark: bool) {
    // A profile has many thousands of files, so the sizes are counted under a toast.
    let job = || backup::estimate_part_sizes(&backup::PackRoots::live());
    crate::bg_jobs::run_bg(cx, dark, BACKUP_TITLE, job, move |cx, sizes| {
        pick_backup_parts(cx, root, dark, &sizes);
    });
}

fn pick_backup_parts(cx: &mut App, root: PathBuf, dark: bool, sizes: &[(backup::BackupPart, u64)]) {
    let roots = backup::PackRoots::live();
    let items: Vec<CheckItem> = backup::ALL_PARTS
        .iter()
        .map(|part| {
            let disabled = match part {
                backup::BackupPart::User => !roots.user_dir.is_dir(),
                backup::BackupPart::DotCursor | backup::BackupPart::Extensions => {
                    !roots.dot_dir.is_dir()
                }
                backup::BackupPart::ProjectCursor => false,
            };
            CheckItem {
                label: part.label().to_string(),
                checked: backup::DEFAULT_PARTS.contains(part) && !disabled,
                disabled,
            }
        })
        .collect();
    let prompt = format!(
        "Choose what to include. Chat history is inside Cursor User (`{}`).",
        roots
            .user_dir
            .join("globalStorage")
            .join("state.vscdb")
            .display()
    );
    let extra = ChecksExtra {
        sizes: sizes.iter().map(|(_, bytes)| *bytes as i64).collect(),
        ..Default::default()
    };
    dialogs::open_checks_with(
        cx,
        dark,
        BACKUP_TITLE,
        &prompt,
        items,
        extra,
        move |cx, result| {
            let parts = match result {
                DialogResult::Checks(flags) => backup::parts_from_flags(&flags),
                _ => Vec::new(),
            };
            if parts.is_empty() {
                backup_cancelled(cx, dark);
                return;
            }
            if !editors::cursor_running() {
                run_backup(cx, root, dark, parts);
                return;
            }
            dialogs::open_yes_no(
                cx,
                dark,
                BACKUP_TITLE,
                "Cursor is running. Chat databases may be locked or inconsistent.\n\nContinue anyway?",
                move |cx, result| {
                    if matches!(result, DialogResult::Yes) {
                        run_backup(cx, root, dark, parts);
                    } else {
                        backup_cancelled(cx, dark);
                    }
                },
            );
        },
    );
}

fn backup_cancelled(cx: &mut App, dark: bool) {
    crate::bg_jobs::mark_cancelled();
    show_now(cx, dark, BACKUP_TITLE, "Cancelled.");
}

fn run_backup(cx: &mut App, root: PathBuf, dark: bool, parts: Vec<backup::BackupPart>) {
    let job = move || {
        let output = backup::default_output_zip(&root);
        let folder = output.parent().map(PathBuf::from);
        let text = match backup::pack_cursor_backup(&output, &parts, &backup::PackRoots::live()) {
            Ok(result) => backup::format_backup_report(&result),
            Err(err) => format!("❌ {err}"),
        };
        (text, folder)
    };
    let toast = "Backing up Cursor…";
    crate::bg_jobs::run_bg(cx, dark, toast, job, move |cx, (text, folder)| {
        crate::text_result::show_result(cx, dark, BACKUP_TITLE, &text, folder);
    });
}

/// Rows for all supported editors. Absent ones are gray.
fn editor_items(present: &[&str], checked: impl Fn(&str) -> bool) -> Vec<CheckItem> {
    editors::SUPPORTED
        .iter()
        .map(|label| {
            let found = present.contains(label);
            CheckItem {
                label: editors::choice_label(label, found),
                checked: found && checked(label),
                disabled: !found,
            }
        })
        .collect()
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
