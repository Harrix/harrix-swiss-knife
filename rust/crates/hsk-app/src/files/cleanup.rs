//! Discover and clean reclaimable temporary locations.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::*;

use crate::dev::dialogs::{self, CheckItem, ChecksExtra, DialogResult};

use super::{local_app_data, show_bg, show_now};

const TITLE: &str = "Clean temporary files";
const HSK_KEEP: &str = "speech_to_text";
const TEMP_RESERVED: [&str; 3] = ["action_output", "images", "optimized_images"];

#[derive(Clone)]
struct CleanupTarget {
    id: String,
    title: String,
    path_display: String,
    size_bytes: i64,
    default_selected: bool,
}

impl CleanupTarget {
    fn choice_label(&self) -> String {
        format!(
            "[{}] {} — {}",
            harrix_rslib::file::format_byte_size(self.size_bytes),
            self.title,
            self.path_display
        )
    }
}

pub fn run_action(cx: &mut App, root: PathBuf, dark: bool) {
    crate::bg_jobs::begin();
    let found = Arc::new(AtomicI64::new(0));
    let (cancel, toast) = crate::toast::begin_countdown(cx, &scan_message(0));
    let shown = Arc::downgrade(&found);
    cx.spawn(async move |cx| {
        // The scan owns the counter, so the updates stop together with it.
        while let Some(total) = shown.upgrade().map(|found| found.load(Ordering::Relaxed)) {
            let _ = cx.update(|cx| crate::toast::set_message(cx, toast, &scan_message(total)));
            cx.background_executor()
                .timer(Duration::from_millis(200))
                .await;
        }
    })
    .detach();
    let root_scan = root.clone();
    cx.spawn(async move |cx| {
        let job_cancel = cancel.clone();
        let targets = cx
            .background_executor()
            .spawn(async move {
                crate::job_cancel::install(&job_cancel);
                let targets = discover_targets(&root_scan, &found);
                crate::job_cancel::clear();
                targets
            })
            .await;
        let _ = cx.update(|cx| {
            crate::toast::close(cx, toast);
            if cancel.is_cancelled() {
                crate::bg_jobs::show_cancelled(cx);
                return;
            }
            after_scan(cx, root, dark, targets);
        });
        crate::bg_jobs::end();
    })
    .detach();
}

fn scan_message(total: i64) -> String {
    format!(
        "Scanning cleanup targets…\nFound (all): {}",
        harrix_rslib::file::format_byte_size(total)
    )
}

fn after_scan(cx: &mut App, root: PathBuf, dark: bool, targets: Vec<CleanupTarget>) {
    if targets.is_empty() {
        let text = "Nothing to clean (no reclaimable locations found).";
        show_now(cx, dark, TITLE, text.into());
        return;
    }
    let items: Vec<CheckItem> = targets
        .iter()
        .map(|target| CheckItem {
            label: target.choice_label(),
            checked: target.default_selected,
            disabled: false,
        })
        .collect();
    let extra = ChecksExtra {
        sizes: targets.iter().map(|target| target.size_bytes).collect(),
        ..Default::default()
    };
    dialogs::open_checks_with(
        cx,
        dark,
        TITLE,
        "Choose locations to clean. Sizes are approximate; locked files may remain.",
        items,
        extra,
        move |cx, result| {
            let DialogResult::Checks(flags) = result else {
                return;
            };
            let selected: Vec<CleanupTarget> = targets
                .iter()
                .zip(flags.iter())
                .filter(|(_, checked)| **checked)
                .map(|(target, _)| target.clone())
                .collect();
            if !selected.is_empty() {
                confirm(cx, root, dark, scan_log(&targets), selected);
            }
        },
    );
}

fn confirm(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    scan_log: String,
    selected: Vec<CleanupTarget>,
) {
    let selected_bytes: i64 = selected.iter().map(|target| target.size_bytes).sum();
    let warning = if selected.iter().any(|target| target.id == "windows_old") {
        "\n\nWarning: Windows.old will be permanently deleted."
    } else {
        ""
    };
    let message = format!(
        "Delete {} location(s) and free about {}?{warning}",
        selected.len(),
        harrix_rslib::file::format_byte_size(selected_bytes)
    );
    let buttons = crate::dialog_parts::YES_NO;
    crate::dialog_parts::open_question(cx, dark, TITLE, &message, buttons, move |cx, yes| {
        if yes {
            show_bg(cx, dark, TITLE, move || {
                format!("{scan_log}\n{}", run_cleanup(&root, &selected))
            });
        }
    });
}

/// What the scan found, with a running total, for the final log.
fn scan_log(targets: &[CleanupTarget]) -> String {
    let mut lines = vec!["🔵 Scanning cleanup targets…".to_string()];
    let mut total = 0;
    for target in targets {
        total += target.size_bytes;
        lines.push(format!(
            "Found `{}`: {} (total {})",
            target.title,
            harrix_rslib::file::format_byte_size(target.size_bytes),
            harrix_rslib::file::format_byte_size(total)
        ));
    }
    lines.join("\n")
}

fn discover_targets(root: &Path, found_bytes: &AtomicI64) -> Vec<CleanupTarget> {
    let mut found = Vec::new();
    for spec in candidate_specs(root) {
        if crate::job_cancel::cancelled() {
            break;
        }
        let size = (spec.size_fn)();
        if size <= 0 {
            continue;
        }
        found_bytes.fetch_add(size, Ordering::Relaxed);
        found.push(CleanupTarget {
            id: spec.id.into(),
            title: spec.title.into(),
            path_display: spec.path_display,
            size_bytes: size,
            default_selected: spec.default_selected,
        });
    }
    found
}
struct CandidateSpec {
    id: &'static str,
    title: &'static str,
    path_display: String,
    default_selected: bool,
    size_fn: Box<dyn Fn() -> i64>,
}

fn candidate_specs(root: &Path) -> Vec<CandidateSpec> {
    let project_temp = root.join("temp");
    let user_temp = user_temp_path();
    let system_root =
        PathBuf::from(std::env::var("SYSTEMROOT").unwrap_or_else(|_| r"C:\Windows".into()));
    let windows_temp = system_root.join("Temp");
    let drive = std::env::var("SYSTEMDRIVE").unwrap_or_else(|_| "C:".into());
    let windows_old = PathBuf::from(format!("{drive}\\Windows.old"));
    let hsk_local = local_app_data().join("HarrixSwissKnife");
    let hsk_setup = PathBuf::from(r"C:\hsk-setup");
    let crash_dumps = local_app_data().join("CrashDumps");
    let explorer_dir = local_app_data()
        .join("Microsoft")
        .join("Windows")
        .join("Explorer");
    let do_cache = system_root
        .join("SoftwareDistribution")
        .join("DeliveryOptimization")
        .join("Cache");
    let wu_download = system_root.join("SoftwareDistribution").join("Download");
    let edge_cache = local_app_data()
        .join("Microsoft")
        .join("Edge")
        .join("User Data")
        .join("Default")
        .join("Cache");
    let chrome_cache = local_app_data()
        .join("Google")
        .join("Chrome")
        .join("User Data")
        .join("Default")
        .join("Cache");

    vec![
        spec(
            "project_temp",
            "Project temp (HSK)",
            project_temp.display().to_string(),
            true,
            {
                let path = project_temp.clone();
                move || folder_size(&path)
            },
        ),
        spec(
            "user_temp",
            "User Temp",
            user_temp.display().to_string(),
            true,
            {
                let path = user_temp.clone();
                move || folder_size(&path)
            },
        ),
        spec(
            "windows_temp",
            "Windows Temp",
            windows_temp.display().to_string(),
            false,
            {
                let path = windows_temp.clone();
                move || folder_size(&path)
            },
        ),
        spec(
            "recycle_bin",
            "Recycle Bin",
            "Recycle Bin".into(),
            true,
            recycle_bin_size,
        ),
        spec(
            "windows_old",
            "Windows.old",
            windows_old.display().to_string(),
            false,
            {
                let path = windows_old.clone();
                move || folder_size(&path)
            },
        ),
        spec(
            "hsk_localappdata",
            "HSK LocalAppData cache",
            hsk_local.display().to_string(),
            true,
            {
                let path = hsk_local.clone();
                move || hsk_local_reclaimable_size(&path)
            },
        ),
        spec(
            "hsk_setup",
            "HSK setup leftovers",
            hsk_setup.display().to_string(),
            true,
            {
                let path = hsk_setup.clone();
                move || folder_size(&path)
            },
        ),
        spec(
            "thumbnails",
            "Thumbnail cache",
            explorer_dir.join("thumbcache_*.db").display().to_string(),
            false,
            {
                let path = explorer_dir.clone();
                move || {
                    thumbnail_cache_files(&path)
                        .iter()
                        .map(|item| folder_size(item))
                        .sum()
                }
            },
        ),
        spec(
            "do_cache",
            "Delivery Optimization cache",
            do_cache.display().to_string(),
            false,
            {
                let path = do_cache.clone();
                move || folder_size(&path)
            },
        ),
        spec(
            "wu_download",
            "Windows Update download cache",
            wu_download.display().to_string(),
            false,
            {
                let path = wu_download.clone();
                move || folder_size(&path)
            },
        ),
        spec(
            "crash_dumps",
            "Crash dumps",
            crash_dumps.display().to_string(),
            true,
            {
                let path = crash_dumps.clone();
                move || folder_size(&path)
            },
        ),
        spec(
            "edge_cache",
            "Microsoft Edge cache",
            edge_cache.display().to_string(),
            false,
            {
                let path = edge_cache.clone();
                move || folder_size(&path)
            },
        ),
        spec(
            "chrome_cache",
            "Google Chrome cache",
            chrome_cache.display().to_string(),
            false,
            {
                let path = chrome_cache.clone();
                move || folder_size(&path)
            },
        ),
    ]
}

fn spec(
    id: &'static str,
    title: &'static str,
    path_display: String,
    default_selected: bool,
    size_fn: impl Fn() -> i64 + 'static,
) -> CandidateSpec {
    CandidateSpec {
        id,
        title,
        path_display,
        default_selected,
        size_fn: Box::new(size_fn),
    }
}

fn run_cleanup(root: &Path, targets: &[CleanupTarget]) -> String {
    let mut lines = Vec::new();
    let mut errors = Vec::new();
    let expected: i64 = targets.iter().map(|target| target.size_bytes).sum();
    for target in targets {
        if crate::job_cancel::cancelled() {
            break;
        }
        lines.push(format!(
            "Cleaning `{}` ({})…",
            target.title,
            harrix_rslib::file::format_byte_size(target.size_bytes)
        ));
        match clean_target(root, &target.id) {
            Ok(cleaner_lines) => {
                lines.extend(cleaner_lines);
                lines.push(format!("✅ Cleaned `{}`.", target.title));
            }
            Err(err) => {
                let message = format!("❌ Failed `{}`: {err}", target.title);
                lines.push(message.clone());
                errors.push(message);
            }
        }
    }
    lines.push(format!(
        "Expected reclaimable space: {} (actual free space may be less if some files were locked).",
        harrix_rslib::file::format_byte_size(expected)
    ));
    if !errors.is_empty() {
        lines.push(format!("Errors: {}", errors.len()));
    }
    lines.join("\n")
}

fn clean_target(root: &Path, id: &str) -> Result<Vec<String>, String> {
    let system_root =
        PathBuf::from(std::env::var("SYSTEMROOT").unwrap_or_else(|_| r"C:\Windows".into()));
    match id {
        "project_temp" => Ok(clear_temp_folder(&root.join("temp"))),
        "user_temp" => Ok(clear_directory_report(&user_temp_path())),
        "windows_temp" => Ok(clear_directory_report(&system_root.join("Temp"))),
        "recycle_bin" => empty_recycle_bin(),
        "windows_old" => {
            let drive = std::env::var("SYSTEMDRIVE").unwrap_or_else(|_| "C:".into());
            remove_tree_report(&PathBuf::from(format!("{drive}\\Windows.old")))
        }
        "hsk_localappdata" => Ok(clear_hsk_local(&local_app_data().join("HarrixSwissKnife"))),
        "hsk_setup" => remove_tree_report(Path::new(r"C:\hsk-setup")),
        "thumbnails" => Ok(delete_files_report(&thumbnail_cache_files(
            &local_app_data()
                .join("Microsoft")
                .join("Windows")
                .join("Explorer"),
        ))),
        "do_cache" => Ok(clear_directory_report(
            &system_root
                .join("SoftwareDistribution")
                .join("DeliveryOptimization")
                .join("Cache"),
        )),
        "wu_download" => Ok(clear_directory_report(
            &system_root.join("SoftwareDistribution").join("Download"),
        )),
        "crash_dumps" => Ok(clear_directory_report(&local_app_data().join("CrashDumps"))),
        "edge_cache" => Ok(clear_directory_report(
            &local_app_data()
                .join("Microsoft")
                .join("Edge")
                .join("User Data")
                .join("Default")
                .join("Cache"),
        )),
        "chrome_cache" => Ok(clear_directory_report(
            &local_app_data()
                .join("Google")
                .join("Chrome")
                .join("User Data")
                .join("Default")
                .join("Cache"),
        )),
        _ => Err(format!("Unknown cleanup target {id}")),
    }
}

/// Size of a file or of a whole folder. Links and junctions are not followed.
fn folder_size(path: &Path) -> i64 {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.is_file() {
        return meta.len() as i64;
    }
    let mut total = 0i64;
    let mut stack = vec![path.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            if crate::job_cancel::cancelled() {
                return total;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.is_dir() {
                stack.push(entry.path());
            } else if meta.is_file() {
                total += meta.len() as i64;
            }
        }
    }
    total
}
fn hsk_local_reclaimable_size(root: &Path) -> i64 {
    if !root.is_dir() {
        return 0;
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|entry| entry.file_name() != HSK_KEEP)
        .map(|entry| folder_size(&entry.path()))
        .sum()
}

fn clear_directory_contents(directory: &Path, keep: &[&str]) {
    if !directory.is_dir() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if keep.iter().any(|item| *item == name) {
            continue;
        }
        remove_what_is_free(&entry.path());
    }
}

/// Delete a file or a folder tree and leave what is locked.
///
/// `remove_dir_all` stops at the first locked file, so the rest would stay as well.
/// A link or a junction is deleted itself, not the files behind it.
fn remove_what_is_free(path: &Path) {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return;
    };
    if meta.is_dir() {
        for entry in std::fs::read_dir(path).into_iter().flatten().flatten() {
            if crate::job_cancel::cancelled() {
                return;
            }
            remove_what_is_free(&entry.path());
        }
        let _ = std::fs::remove_dir(path);
    } else if std::fs::remove_file(path).is_err() && meta.is_symlink() {
        let _ = std::fs::remove_dir(path);
    }
}

fn clear_directory_report(directory: &Path) -> Vec<String> {
    if !directory.is_dir() {
        return vec![format!("Folder `{}` does not exist.", directory.display())];
    }
    clear_directory_contents(directory, &[]);
    vec![format!("Cleared contents of `{}`.", directory.display())]
}

fn clear_hsk_local(root: &Path) -> Vec<String> {
    if !root.is_dir() {
        return vec![format!("Folder `{}` does not exist.", root.display())];
    }
    clear_directory_contents(root, &[HSK_KEEP]);
    vec![format!("Cleared `{}` (kept: {HSK_KEEP}).", root.display())]
}

fn clear_temp_folder(root: &Path) -> Vec<String> {
    let _ = std::fs::create_dir_all(root);
    let mut lines = Vec::new();
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            if TEMP_RESERVED.iter().any(|item| *item == name) {
                if path.is_dir() {
                    clear_directory_contents(&path, &[]);
                    lines.push(format!("Folder `{}` is clean.", path.display()));
                } else {
                    let _ = std::fs::remove_file(&path);
                    lines.push(format!(
                        "Removed `{}` (reserved name was not a directory).",
                        path.display()
                    ));
                }
                continue;
            }
            if path.is_dir() {
                remove_what_is_free(&path);
                lines.push(format!("Removed folder `{}`.", path.display()));
            } else {
                let _ = std::fs::remove_file(&path);
                lines.push(format!("Removed file `{}`.", path.display()));
            }
        }
    }
    for name in TEMP_RESERVED {
        let reserved = root.join(name);
        if !reserved.is_dir() {
            let _ = std::fs::create_dir_all(&reserved);
            lines.push(format!("Created folder `{}`.", reserved.display()));
        }
    }
    if lines.is_empty() {
        lines.push(format!("Folder `{}` is already clean.", root.display()));
    }
    lines
}

fn delete_files_report(paths: &[PathBuf]) -> Vec<String> {
    let mut lines = Vec::new();
    for path in paths {
        match std::fs::remove_file(path) {
            Ok(()) => lines.push(format!("Removed `{}`.", path.display())),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => lines.push(format!("❌ Could not remove `{}`: {err}", path.display())),
        }
    }
    if lines.is_empty() {
        lines.push("No thumbnail cache files found.".into());
    }
    lines
}

fn remove_tree_report(path: &Path) -> Result<Vec<String>, String> {
    if !path.exists() {
        return Ok(vec![format!("`{}` does not exist.", path.display())]);
    }
    if path.is_dir() {
        std::fs::remove_dir_all(path).map_err(|err| err.to_string())?;
        Ok(vec![format!("Removed folder `{}`.", path.display())])
    } else {
        std::fs::remove_file(path).map_err(|err| err.to_string())?;
        Ok(vec![format!("Removed file `{}`.", path.display())])
    }
}

fn thumbnail_cache_files(explorer_dir: &Path) -> Vec<PathBuf> {
    if !explorer_dir.is_dir() {
        return Vec::new();
    }
    let Ok(entries) = std::fs::read_dir(explorer_dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("thumbcache_") && name.ends_with(".db"))
        })
        .collect();
    files.sort();
    files
}

fn user_temp_path() -> PathBuf {
    if let Ok(temp) = std::env::var("TEMP") {
        if !temp.is_empty() {
            return PathBuf::from(temp);
        }
    }
    if let Ok(temp) = std::env::var("TMP") {
        if !temp.is_empty() {
            return PathBuf::from(temp);
        }
    }
    local_app_data().join("Temp")
}

fn recycle_bin_size() -> i64 {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::{SHQueryRecycleBinW, SHQUERYRBINFO};
        let mut info = SHQUERYRBINFO {
            cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
            i64Size: 0,
            i64NumItems: 0,
        };
        let result = unsafe { SHQueryRecycleBinW(windows::core::PCWSTR::null(), &mut info) };
        if result.is_ok() {
            return info.i64Size.max(0);
        }
        0
    }
    #[cfg(not(windows))]
    {
        0
    }
}

fn empty_recycle_bin() -> Result<Vec<String>, String> {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::Shell::SHEmptyRecycleBinW;
        const SHERB_NOCONFIRMATION: u32 = 0x0000_0001;
        const SHERB_NOPROGRESSUI: u32 = 0x0000_0002;
        const SHERB_NOSOUND: u32 = 0x0000_0004;
        let flags = SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND;
        match unsafe {
            SHEmptyRecycleBinW(Some(HWND::default()), windows::core::PCWSTR::null(), flags)
        } {
            Ok(()) => Ok(vec!["Emptied Recycle Bin.".into()]),
            Err(err) => {
                let code = err.code().0 as u32;
                if code == 0x8007_0002 {
                    Ok(vec!["Emptied Recycle Bin.".into()])
                } else {
                    Err(format!("SHEmptyRecycleBinW failed with code 0x{code:08X}"))
                }
            }
        }
    }
    #[cfg(not(windows))]
    {
        Ok(vec![
            "Recycle Bin cleanup is only supported on Windows.".into()
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::{clear_directory_contents, folder_size};

    #[test]
    fn locked_file_stays_and_the_rest_is_deleted() {
        use std::os::windows::fs::OpenOptionsExt as _;
        let root = std::env::temp_dir().join(format!("hsk-clean-{}", std::process::id()));
        let inner = root.join("a").join("b");
        std::fs::create_dir_all(&inner).unwrap();
        std::fs::create_dir_all(root.join("keep")).unwrap();
        for name in ["1.txt", "2.txt", "3.txt"] {
            std::fs::write(inner.join(name), "1234").unwrap();
        }
        assert_eq!(folder_size(&root), 12);
        let locked = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(inner.join("2.txt"))
            .unwrap();
        clear_directory_contents(&root, &["keep"]);
        assert!(inner.join("2.txt").exists());
        assert!(!inner.join("1.txt").exists());
        assert!(!inner.join("3.txt").exists());
        drop(locked);
        clear_directory_contents(&root, &["keep"]);
        assert!(!root.join("a").exists());
        assert!(root.join("keep").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn junction_target_is_left_alone() {
        let root = std::env::temp_dir().join(format!("hsk-junction-{}", std::process::id()));
        let outside = root.join("outside");
        let cleaned = root.join("cleaned");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::create_dir_all(&cleaned).unwrap();
        std::fs::write(outside.join("file.txt"), "1234").unwrap();
        let link = cleaned.join("link");
        let status = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(&outside)
            .output()
            .unwrap()
            .status;
        assert!(status.success());
        assert_eq!(folder_size(&cleaned), 0);
        clear_directory_contents(&cleaned, &[]);
        assert!(!link.exists());
        assert!(outside.join("file.txt").exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
