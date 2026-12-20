//! Native File operations tray actions — Python `actions/files` parity.

mod bookmarks;
mod cleanup;
mod combine;
mod git_msg;
mod musicbee;
mod ops;
mod pdf;

use std::path::{Path, PathBuf};

use gpui_kit::*;
use serde_json::Value;

use crate::dev::dialogs::{self, CheckItem, ChoiceItem, DialogResult};

/// Run one File operations catalog action. Returns `false` when `action_id` is not File.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return false;
    };
    let root = harrix_rslib::dev::get_project_root_from(globals.project_root());
    let dark = globals.dark();
    match action_id {
        "OnAllFilesToParentFolder" => {
            pick_folder(cx, dark, "Select folder", move |cx, folder| {
                show_bg(cx, dark, "Move and flatten files in …", move || {
                    harrix_rslib::file::all_to_parent_folder(&folder)
                });
            });
            true
        }
        "OnCloseAllAdobe" => {
            show_bg(cx, dark, "Close all Adobe apps", ops::close_adobe);
            true
        }
        "OnLockDisks" => {
            show_bg(cx, dark, "Lock disks (BitLocker)", {
                let root = root.clone();
                move || ops::lock_disks(&root)
            });
            true
        }
        "OnCheckFeaturedImage" => {
            pick_folder(cx, dark, "Select folder", move |cx, folder| {
                show_now(
                    cx,
                    dark,
                    "Check featured_image in …",
                    ops::check_featured(&folder),
                );
            });
            true
        }
        "OnCheckFeaturedImageInFolders" => {
            show_bg(cx, dark, "Check featured_image in all folders", {
                let root = root.clone();
                move || ops::check_featured_in_folders(&root)
            });
            true
        }
        "OnCheckMusicBeePlaylists" => {
            musicbee::run_action(cx, root, dark);
            true
        }
        "OnSyncChromeYandexBookmarks" => {
            bookmarks::run_action(cx, root, dark);
            true
        }
        "OnCleanTemporary" => {
            cleanup::run_action(cx, root, dark);
            true
        }
        "OnExtractZipArchives" => {
            pick_folder(
                cx,
                dark,
                "Select folder with ZIP archives",
                move |cx, folder| {
                    show_bg(cx, dark, "Extract ZIP archives in …", move || {
                        ops::extract_zips(&folder)
                    });
                },
            );
            true
        }
        "OnCombineForAI" => {
            combine::run_action(cx, root, dark);
            true
        }
        "OnFlipSlashes" => {
            ops::flip_slashes_action(cx, dark);
            true
        }
        "OnDiscardGitChanges" => {
            pick_listed_folder(
                cx,
                dark,
                cfg_list(&root, "paths_notes"),
                move |cx, folder| {
                    confirm_discard(cx, dark, folder);
                },
            );
            true
        }
        "OnListFilesSimple" => {
            pick_folder(cx, dark, "Select folder", move |cx, folder| {
                show_bg(cx, dark, "List files in …", move || {
                    ops::list_files(&folder, false)
                });
            });
            true
        }
        "OnListFilesSimpleIgnoreHiddenFolders" => {
            pick_folder(cx, dark, "Select folder", move |cx, folder| {
                show_bg(
                    cx,
                    dark,
                    "List files in … (ignore hidden folders)",
                    move || ops::list_files(&folder, true),
                );
            });
            true
        }
        "OnListFilesCurrentFolder" => {
            pick_folder(cx, dark, "Select folder", move |cx, folder| {
                show_now(
                    cx,
                    dark,
                    "List files in … (only current folder)",
                    ops::list_current_folder(&folder),
                );
            });
            true
        }
        "OnRemoveEmptyFolders" => {
            pick_folder(
                cx,
                dark,
                "Select folder to clean empty folders",
                move |cx, folder| {
                    show_bg(cx, dark, "Remove empty folders in …", move || {
                        harrix_rslib::file::remove_empty_folders(&folder, None, true)
                    });
                },
            );
            true
        }
        "OnRenameDateInFilenames" => {
            preview_then(
                cx,
                dark,
                "Rename date in filenames DD.MM.YYYY → YYYY.MM.DD in …",
                "Recursively renames files whose names contain a valid date in DD.MM.YYYY format.\n\
Files without such a date or already using YYYY.MM.DD are left unchanged.\n\
Skips rename when the target filename already exists.\n\n\
Example:\n\n\
  CamScanner 31.07.2025 21.23_485.jpg\n\
→ CamScanner 2025.07.31 21.23_485.jpg",
                move |cx| {
                    pick_folder(cx, dark, "Select folder", move |cx, folder| {
                        show_bg(
                            cx,
                            dark,
                            "Rename date in filenames DD.MM.YYYY → YYYY.MM.DD in …",
                            move || {
                                harrix_rslib::file::rename_files_date_dd_mm_yyyy_to_yyyy_mm_dd(
                                    &folder,
                                )
                            },
                        );
                    });
                },
            );
            true
        }
        "OnRenameFb2EpubPdfFiles" => {
            preview_then(
                cx,
                dark,
                "Rename FB2, Epub, PDF files in …",
                "Recursively renames FB2, Epub, and PDF files based on metadata (author, title, year).\n\
If metadata extraction fails, the filename may be transliterated from English to Russian.\n\
Files that cannot be improved are left unchanged.\n\n\
Pattern: Author - Title - Year.ext (year is optional)\n\n\
Example:\n\n\
  war_and_peace.fb2\n\
→ Tolstoy Leo - War and Peace - 1869.fb2",
                move |cx| {
                    pick_folder(
                        cx,
                        dark,
                        "Select folder with FB2, Epub, PDF files",
                        move |cx, folder| {
                            choose_book_ops(cx, dark, folder);
                        },
                    );
                },
            );
            true
        }
        "OnRenameFilesByMapping" => {
            preview_then(
                cx,
                dark,
                "Rename files by mapping in …",
                "Recursively renames files according to a mapping you provide.\n\
Only files whose names exactly match an old name are renamed.\n\n\
Format (one per line, TAB-separated):\n\
  old_filename.ext<TAB>new_filename.ext\n\n\
Example:\n\n\
  old_file.txt → new_file.txt\n\
  config.json → settings.json",
                move |cx| {
                    pick_folder(
                        cx,
                        dark,
                        "Select folder to rename files",
                        move |cx, folder| {
                            crate::text_result::prompt_text(
                                cx,
                                dark,
                                "File Rename Mapping",
                                "old_file.txt\tnew_file.txt\nconfig.json\tsettings.json",
                                move |cx, text| match ops::parse_mapping(&text) {
                                    Ok(mapping) => {
                                        show_bg(
                                            cx,
                                            dark,
                                            "Rename files by mapping in …",
                                            move || {
                                                harrix_rslib::file::rename_files_by_mapping(
                                                    &folder, &mapping,
                                                )
                                            },
                                        );
                                    }
                                    Err(err) => {
                                        show_now(cx, dark, "Rename files by mapping in …", err)
                                    }
                                },
                            );
                        },
                    );
                },
            );
            true
        }
        "OnShrinkPdfBottomMargin" => {
            pdf::run_action(cx, dark);
            true
        }
        "OnGitCommitMessage" => {
            git_msg::run_action(cx, root, dark);
            true
        }
        "OnNameGitCommitWithAI" => {
            git_msg::name_with_ai(cx, root, dark);
            true
        }
        "OnRenameLargestImagesToFeaturedImage" => {
            preview_then(
                cx,
                dark,
                "Rename largest images to featured_image in …",
                "In each subfolder, finds the largest image file and renames it to featured_image,\n\
preserving the original extension. The main selected folder itself is not processed.\n\
Existing featured_image files are not overwritten.\n\n\
Example:\n\n\
  photos/vacation/IMG_1234.jpg  (largest in folder)\n\
→ photos/vacation/featured_image.jpg",
                move |cx| {
                    pick_folder(cx, dark, "Select folder", move |cx, folder| {
                        show_now(
                            cx,
                            dark,
                            "Rename largest images to featured_image in …",
                            ops::rename_largest(&folder),
                        );
                    });
                },
            );
            true
        }
        "OnTreeViewFolder" => {
            pick_folder(cx, dark, "Select folder", move |cx, folder| {
                show_bg(cx, dark, "Tree view in …", move || {
                    harrix_rslib::file::tree_view_folder(&folder, false)
                });
            });
            true
        }
        "OnTreeViewFolderIgnoreHiddenFolders" => {
            pick_folder(cx, dark, "Select folder", move |cx, folder| {
                show_bg(
                    cx,
                    dark,
                    "Tree view in … (ignore hidden folders)",
                    move || harrix_rslib::file::tree_view_folder(&folder, true),
                );
            });
            true
        }
        _ => false,
    }
}

fn confirm_discard(cx: &mut App, dark: bool, folder: PathBuf) {
    let repos = ops::find_git_repos(&folder);
    if repos.is_empty() {
        show_now(
            cx,
            dark,
            "Discard uncommitted Git changes in …",
            format!("❌ No git repositories found in {}", folder.display()),
        );
        return;
    }
    let repo_list = repos
        .iter()
        .map(|repo| format!("  • {}", repo.display()))
        .collect::<Vec<_>>()
        .join("\n");
    let message = format!(
        "This will permanently discard uncommitted changes in {} repository(ies):\n\n{repo_list}\n\n\
Runs `git reset --hard HEAD` and `git clean -fd` in each.\n\nContinue?",
        repos.len()
    );
    dialogs::open_yes_no(
        cx,
        dark,
        "Discard uncommitted Git changes in …",
        &message,
        move |cx, result| {
            if matches!(result, DialogResult::Yes) {
                show_bg(
                    cx,
                    dark,
                    "Discard uncommitted Git changes in …",
                    move || ops::discard_git(&folder),
                );
            }
        },
    );
}

fn choose_book_ops(cx: &mut App, dark: bool, folder: PathBuf) {
    let items = vec![
        CheckItem {
            label: "📖 Rename FB2 files by metadata".into(),
            checked: true,
            disabled: false,
        },
        CheckItem {
            label: "📖 Rename Epub files by metadata".into(),
            checked: true,
            disabled: false,
        },
        CheckItem {
            label: "📖 Rename PDF files by metadata".into(),
            checked: true,
            disabled: false,
        },
    ];
    dialogs::open_checks(
        cx,
        dark,
        "Select Operations",
        "Choose which operations to perform:",
        items,
        Vec::new(),
        move |cx, result| {
            let DialogResult::Checks(flags) = result else {
                return;
            };
            let fb2 = flags.first().copied().unwrap_or(false);
            let epub = flags.get(1).copied().unwrap_or(false);
            let pdf = flags.get(2).copied().unwrap_or(false);
            if !fb2 && !epub && !pdf {
                return;
            }
            show_bg(cx, dark, "Rename FB2, Epub, PDF files in …", move || {
                ops::rename_books(&folder, fb2, epub, pdf)
            });
        },
    );
}

fn preview_then(
    cx: &mut App,
    dark: bool,
    title: &str,
    text: &str,
    then: impl FnOnce(&mut App) + 'static,
) {
    let title = title.to_string();
    let text = text.to_string();
    crate::text_result::prompt_text(cx, dark, &title, &text, move |cx, _| then(cx));
}

fn pick_listed_folder(
    cx: &mut App,
    dark: bool,
    folders: Vec<String>,
    then: impl FnOnce(&mut App, PathBuf) + 'static,
) {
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
                        then(cx, path);
                    }
                });
                return;
            }
            if let Some(folder) = folders.get(index - 1) {
                then(cx, PathBuf::from(folder));
            }
        },
    );
}

pub(crate) fn pick_folder(
    cx: &mut App,
    _dark: bool,
    prompt: &str,
    then: impl FnOnce(&mut App, PathBuf) + 'static,
) {
    dialogs::pick_folder(cx, prompt, move |cx, path| {
        if let Some(path) = path {
            then(cx, path);
        }
    });
}

pub(crate) fn show_now(cx: &mut App, dark: bool, title: &str, text: String) {
    crate::text_result::show_text(cx, dark, title, &text);
}

pub(crate) fn show_bg(
    cx: &mut App,
    dark: bool,
    title: &str,
    job: impl FnOnce() -> String + Send + 'static,
) {
    let title = title.to_string();
    cx.spawn(async move |cx| {
        let text = cx.background_executor().spawn(async move { job() }).await;
        let _ = cx.update(|cx| crate::text_result::show_text(cx, dark, &title, &text));
    })
    .detach();
}

pub(crate) fn load_config(root: &Path) -> Value {
    crate::config::load_app_config(root).unwrap_or(Value::Null)
}

pub(crate) fn cfg_list(root: &Path, key: &str) -> Vec<String> {
    load_config(root)
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn resolve_backup_dir(root: &Path, config: &Value) -> PathBuf {
    let config_path = root.join("config").join("config.json");
    let temp_sibling = config_path.with_file_name("config-temp.json");
    if let Some(path) = path_backups_from_file(&temp_sibling) {
        return path;
    }
    if let Some(path) = path_backups_from_mapping(config) {
        return path;
    }
    if let Ok(loaded) = harrix_rslib::dev::config_load(&config_path, false, false) {
        if let Some(path) = path_backups_from_mapping(&loaded) {
            return path;
        }
    }
    local_app_data().join("HarrixSwissKnife").join("Backups")
}

fn path_backups_from_file(path: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(path).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    path_backups_from_mapping(&value)
}

fn path_backups_from_mapping(data: &Value) -> Option<PathBuf> {
    let raw = data
        .get("path_backups")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Some(raw) = raw {
        return Some(PathBuf::from(raw));
    }
    let legacy = data
        .get("musicbee")
        .and_then(|block| block.get("backup_dir"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    Some(PathBuf::from(legacy))
}

pub(crate) fn local_app_data() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.is_empty() {
            return PathBuf::from(local);
        }
    }
    dirs_home().join("AppData").join("Local")
}

fn dirs_home() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub(crate) fn process_running(image_name: &str) -> bool {
    if !cfg!(windows) {
        return false;
    }
    let output = std::process::Command::new("tasklist")
        .args(["/FI", &format!("IMAGENAME eq {image_name}"), "/NH"])
        .output();
    match output {
        Ok(out) => String::from_utf8_lossy(&out.stdout)
            .to_ascii_lowercase()
            .contains(&image_name.to_ascii_lowercase()),
        Err(_) => false,
    }
}
