//! Native File operations tray actions — Python `actions/files` parity.

mod bookmarks;
mod cleanup;
mod combine;
mod flip;
mod git_msg;
mod musicbee;
mod ops;
mod pdf;

use std::path::{Path, PathBuf};
use std::process::Command;

use gpui_kit::*;
use serde_json::Value;

use crate::dev::dialogs::{self, CheckItem, DialogResult};
use crate::dialog_parts;
use crate::path_picker;

/// Run one File operations catalog action. Returns `false` when `action_id` is not File.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return false;
    };
    let root = crate::icons_catalog::plain_path(&harrix_rslib::dev::get_project_root_from(
        globals.project_root(),
    ));
    let dark = globals.dark();
    match action_id {
        "OnAllFilesToParentFolder" => {
            folder_job(cx, dark, &root, "Move and flatten files in …", |folder| {
                harrix_rslib::file::all_to_parent_folder(folder)
            });
        }
        "OnCloseAllAdobe" => show_bg(cx, dark, "Close all Adobe apps", ops::close_adobe),
        "OnLockDisks" => {
            show_bg(cx, dark, "Lock disks (BitLocker)", move || {
                ops::lock_disks(&root)
            });
        }
        "OnCheckFeaturedImage" => {
            folder_job(
                cx,
                dark,
                &root,
                "Check featured_image in …",
                ops::check_featured,
            );
        }
        "OnCheckFeaturedImageInFolders" => {
            show_bg(cx, dark, "Check featured_image in all folders", move || {
                ops::check_featured_in_folders(&root)
            });
        }
        "OnCheckMusicBeePlaylists" => musicbee::run_action(cx, root, dark),
        "OnSyncChromeYandexBookmarks" => bookmarks::run_action(cx, root, dark),
        "OnCleanTemporary" => cleanup::run_action(cx, root, dark),
        "OnExtractZipArchives" => {
            let start = start_folder(&root, "path_3d");
            let prompt = "Select folder with ZIP archives";
            path_picker::pick_folder(cx, prompt, start, move |cx, folder| {
                show_bg(cx, dark, "Extract ZIP archives in …", move || {
                    ops::extract_zips(&folder)
                });
            });
        }
        "OnCombineForAI" => combine::run_action(cx, root, dark),
        "OnFlipSlashes" => flip::run_action(cx, dark),
        "OnDiscardGitChanges" => {
            let folders = cfg_list(&root, "paths_notes");
            let start = start_folder(&root, "path_notes");
            pick_listed_folder(cx, dark, folders, start, move |cx, folder| {
                find_repos_to_discard(cx, dark, folder);
            });
        }
        "OnListFilesSimple" => {
            folder_job(cx, dark, &root, "List files in …", |folder| {
                ops::list_files(folder, false)
            });
        }
        "OnListFilesSimpleIgnoreHiddenFolders" => {
            let title = "List files in … (ignore hidden folders)";
            folder_job(cx, dark, &root, title, |folder| {
                ops::list_files(folder, true)
            });
        }
        "OnListFilesCurrentFolder" => {
            let title = "List files in … (only current folder)";
            folder_job(cx, dark, &root, title, ops::list_current_folder);
        }
        "OnRemoveEmptyFolders" => {
            let start = start_folder(&root, "path_3d");
            let prompt = "Select folder to clean empty folders";
            path_picker::pick_folder(cx, prompt, start, move |cx, folder| {
                show_bg(cx, dark, "Remove empty folders in …", move || {
                    ops::remove_empty_folders(&folder)
                });
            });
        }
        "OnRenameDateInFilenames" => {
            const TITLE: &str = "Rename date in filenames DD.MM.YYYY → YYYY.MM.DD in …";
            crate::text_result::show_instructions(
                cx,
                dark,
                TITLE,
                "Recursively renames files whose names contain a valid date in DD.MM.YYYY format.\n\
Files without such a date or already using YYYY.MM.DD are left unchanged.\n\
Skips rename when the target filename already exists.\n\n\
Example:\n\n\
  CamScanner 31.07.2025 21.23_485.jpg\n\
→ CamScanner 2025.07.31 21.23_485.jpg",
                move |cx| folder_job(cx, dark, &root, TITLE, ops::rename_dates),
            );
        }
        "OnRenameFb2EpubPdfFiles" => {
            crate::text_result::show_instructions(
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
                    let start = start_folder(&root, "path_books");
                    let prompt = "Select folder with FB2, Epub, PDF files";
                    path_picker::pick_folder(cx, prompt, start, move |cx, folder| {
                        choose_book_ops(cx, dark, folder);
                    });
                },
            );
        }
        "OnRenameFilesByMapping" => {
            crate::text_result::show_instructions(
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
                    let start = start_folder(&root, "path_3d");
                    let prompt = "Select folder to rename files";
                    path_picker::pick_folder(cx, prompt, start, move |cx, folder| {
                        ask_mapping(cx, dark, folder);
                    });
                },
            );
        }
        "OnShrinkPdfBottomMargin" => pdf::run_action(cx, &root, dark),
        "OnGitCommitMessage" => git_msg::run_action(cx, root, dark),
        "OnNameGitCommitWithAI" => git_msg::name_with_ai(cx, root, dark),
        "OnRenameLargestImagesToFeaturedImage" => {
            const TITLE: &str = "Rename largest images to featured_image in …";
            crate::text_result::show_instructions(
                cx,
                dark,
                TITLE,
                "In each subfolder, finds the largest image file and renames it to featured_image,\n\
preserving the original extension. The main selected folder itself is not processed.\n\
Existing featured_image files are not overwritten.\n\n\
Example:\n\n\
  photos/vacation/IMG_1234.jpg  (largest in folder)\n\
→ photos/vacation/featured_image.jpg",
                move |cx| folder_job(cx, dark, &root, TITLE, ops::rename_largest),
            );
        }
        "OnTreeViewFolder" => {
            folder_job(cx, dark, &root, "Tree view in …", |folder| {
                harrix_rslib::file::tree_view_folder(folder, false)
            });
        }
        "OnTreeViewFolderIgnoreHiddenFolders" => {
            let title = "Tree view in … (ignore hidden folders)";
            folder_job(cx, dark, &root, title, |folder| {
                harrix_rslib::file::tree_view_folder(folder, true)
            });
        }
        _ => return false,
    }
    true
}

/// Ask for a folder that opens in `path_3d`, run `job` on it, and show its text.
fn folder_job(
    cx: &mut App,
    dark: bool,
    root: &Path,
    title: &'static str,
    job: impl FnOnce(&Path) -> String + Send + 'static,
) {
    let start = start_folder(root, "path_3d");
    path_picker::pick_folder(cx, "Select folder", start, move |cx, folder| {
        show_bg(cx, dark, title, move || job(&folder));
    });
}

fn find_repos_to_discard(cx: &mut App, dark: bool, folder: PathBuf) {
    const TITLE: &str = "Discard uncommitted Git changes in …";
    let search = {
        let folder = folder.clone();
        move || ops::find_git_repos(&folder)
    };
    crate::bg_jobs::run_bg(cx, dark, TITLE, search, move |cx, repos| {
        if repos.is_empty() {
            let text = format!("❌ No git repositories found in {}", folder.display());
            show_now(cx, dark, TITLE, text);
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
        let buttons = dialog_parts::YES_NO;
        dialog_parts::open_question(cx, dark, TITLE, &message, buttons, move |cx, yes| {
            if yes {
                // Only the repositories named in the question are touched.
                show_bg(cx, dark, TITLE, move || ops::discard_git(&folder, &repos));
            }
        });
    });
}

fn choose_book_ops(cx: &mut App, dark: bool, folder: PathBuf) {
    let items = ["FB2", "Epub", "PDF"]
        .map(|kind| CheckItem {
            label: format!("📖 Rename {kind} files by metadata"),
            checked: true,
            disabled: false,
        })
        .to_vec();
    dialogs::open_checks(
        cx,
        dark,
        "Select Operations",
        "Choose which operations to perform:",
        items,
        move |cx, result| {
            let DialogResult::Checks(flags) = result else {
                return;
            };
            let [fb2, epub, pdf] = [0, 1, 2].map(|index| flags.get(index) == Some(&true));
            if !fb2 && !epub && !pdf {
                return;
            }
            show_bg(cx, dark, "Rename FB2, Epub, PDF files in …", move || {
                ops::rename_books(&folder, fb2, epub, pdf)
            });
        },
    );
}

fn ask_mapping(cx: &mut App, dark: bool, folder: PathBuf) {
    crate::text_result::prompt_labeled(
        cx,
        dark,
        "File Rename Mapping",
        "Enter file rename mapping (one per line):\nold_filename.ext<TAB>new_filename.ext",
        "old_file.txt\tnew_file.txt\nconfig.json\tsettings.json",
        move |cx, text| {
            let title = "Rename files by mapping in …";
            match ops::parse_mapping(&text) {
                Ok(mapping) => show_bg(cx, dark, title, move || {
                    ops::rename_by_mapping(&folder, &mapping)
                }),
                Err(err) => show_now(cx, dark, title, err),
            }
        },
    );
}

/// Choose a folder from the config list, or any other one that starts in `start`.
pub(crate) fn pick_listed_folder(
    cx: &mut App,
    dark: bool,
    folders: Vec<String>,
    start: PathBuf,
    then: impl FnOnce(&mut App, PathBuf) + 'static,
) {
    pick_listed_folder_with(cx, dark, folders, start, None, |cx, folder, _| {
        then(cx, folder);
    });
}

/// Same with a checkbox under the folders. `then` also gets its state.
pub(crate) fn pick_listed_folder_with(
    cx: &mut App,
    dark: bool,
    folders: Vec<String>,
    start: PathBuf,
    check: Option<&'static str>,
    then: impl FnOnce(&mut App, PathBuf, bool) + 'static,
) {
    dialog_parts::open_list_with(
        cx,
        dark,
        dialog_parts::SELECT_FOLDER,
        "Folders",
        dialog_parts::folder_choices(&folders),
        0,
        check,
        move |cx, answer| match answer {
            None => {}
            Some((0, checked)) => {
                path_picker::pick_folder(cx, "Select folder", start, move |cx, folder| {
                    then(cx, folder, checked);
                });
            }
            Some((index, checked)) => {
                if let Some(folder) = folders.get(index - 1) {
                    then(
                        cx,
                        crate::icons_catalog::plain_path(Path::new(folder)),
                        checked,
                    );
                }
            }
        },
    );
}

/// Folder from `config.json` where a picker opens.
pub(crate) fn start_folder(root: &Path, key: &str) -> PathBuf {
    load_config(root)
        .get(key)
        .and_then(Value::as_str)
        .map(|path| crate::icons_catalog::plain_path(Path::new(path)))
        .unwrap_or_default()
}

/// Console program without a console window.
pub(crate) fn hidden_command(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        command.creation_flags(0x0800_0000);
    }
    command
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
    crate::bg_jobs::show_text_bg(cx, dark, title, job);
}

/// Text for comparing names without case, like Python `str.casefold`.
pub(crate) fn casefold(text: &str) -> String {
    text.to_lowercase().replace('ß', "ss")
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
    let output = hidden_command("tasklist")
        .args(["/FI", &format!("IMAGENAME eq {image_name}"), "/NH"])
        .output();
    match output {
        Ok(out) => String::from_utf8_lossy(&out.stdout)
            .to_ascii_lowercase()
            .contains(&image_name.to_ascii_lowercase()),
        Err(_) => false,
    }
}
