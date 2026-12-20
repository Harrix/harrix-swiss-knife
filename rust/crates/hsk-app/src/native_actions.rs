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
        "OnOpenImages" => {
            open_temp_folder(cx, &root, dark, "images", "Open folder images");
            true
        }
        "OnOpenOptimizedImages" => {
            open_temp_folder(
                cx,
                &root,
                dark,
                "optimized_images",
                "Open folder optimized_images",
            );
            true
        }
        "OnClearImages" => {
            show_bg(cx, dark, "Clear images", {
                let root = root.clone();
                move || clear_images(&root)
            });
            true
        }
        "OnOpenPhotosInViewer" => {
            show_now(cx, dark, "Open photos", open_photos(&root));
            true
        }
        "OnCheckImages" => {
            pick_folder_then(
                cx,
                root.clone(),
                dark,
                "Select Vector Icons repo",
                move |cx, folder| {
                    show_bg(cx, dark, "Check images", move || {
                        crate::icons_jobs::check_images(&folder).unwrap_or_else(|e| e.to_string())
                    });
                },
            );
            true
        }
        "OnBeautifyAndOptimizeIcons" => {
            pick_folder_then(
                cx,
                root.clone(),
                dark,
                "Select Vector Icons repo",
                move |cx, folder| {
                    show_bg(cx, dark, "Beautify icons", move || {
                        crate::icons_jobs::beautify_and_optimize(&folder)
                            .unwrap_or_else(|e| e.to_string())
                    });
                },
            );
            true
        }
        "OnMoveMdIntoNamedFolders"
        | "OnCheckMd"
        | "OnBeautifyMd"
        | "OnRegenerateGMd"
        | "OnBeautifyMdAndRegenerateGMd"
        | "OnSortSections"
        | "OnDownloadAndReplaceImages"
        | "OnGetSetVariablesFromYaml"
        | "OnGenerateShortNoteTocWithLinks"
        | "OnOptimizeImagesInMd"
        | "OnGetListMoviesBooks"
        | "OnFixMdWithQuotes"
        | "OnAppendYamlTag"
        | "OnCheckPythonProject"
        | "OnHarrixCheckPython"
        | "OnSortRuffFmtPythonCode"
        | "OnSortRuffFmtDocsPythonCode"
        | "OnNewUvLibrary"
        | "OnNewUvProject"
        | "OnNewUvNotebook"
        | "OnPublishPythonLibrary"
        | "OnOptimizeDialogReplace"
        | "OnOptimizeSelectedImages" => {
            run_folder_action(cx, root, dark, action_id);
            true
        }
        "OnOptimize" | "OnOptimizeQuality" | "OnOptimizeResize" => {
            run_optimize(cx, root, dark, action_id);
            true
        }
        "OnOptimizeSingleImage"
        | "OnConvertAvifToJpg"
        | "OnConvertAvifToPng"
        | "OnConvertMp4ToGif" => {
            run_file_action(cx, root, dark, action_id);
            true
        }
        "OnOptimizeClipboard" | "OnOptimizeClipboardDialog" => {
            optimize_clipboard(cx, root, dark, action_id == "OnOptimizeClipboardDialog");
            true
        }
        "OnIncreaseHeadingLevelContent" | "OnDecreaseHeadingLevelContent" => {
            heading_clipboard(cx, dark, action_id == "OnIncreaseHeadingLevelContent");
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
        "OnRecordRegion" => {
            record_region(cx, root, dark);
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

fn show_now(cx: &mut App, dark: bool, title: &str, text: String) {
    crate::text_result::show_text(cx, dark, title, &text);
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

fn pick_files_then(
    cx: &mut App,
    prompt: &str,
    then: impl FnOnce(&mut App, Vec<PathBuf>) + 'static,
) {
    let rx = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: true,
        prompt: Some(prompt.to_string().into()),
    });
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(paths))) = rx.await else {
            return;
        };
        let _ = cx.update(|cx| then(cx, paths));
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

fn open_path(path: &Path) -> String {
    match harrix_rslib::file::open_file_or_folder(path) {
        Ok(()) => format!("Opened {}", path.display()),
        Err(err) => format!("❌ {err}"),
    }
}

fn open_temp_folder(cx: &mut App, root: &Path, dark: bool, name: &str, title: &str) {
    let path = root.join("temp").join(name);
    let _ = std::fs::create_dir_all(&path);
    show_now(cx, dark, title, open_path(&path));
}

fn open_photos(root: &Path) -> String {
    let viewer = cfg_str(root, "path_image_viewer");
    let photos = cfg_str(root, "path_photos");
    if viewer.is_empty() || photos.is_empty() {
        return "❌ path_image_viewer or path_photos is not set.".into();
    }
    match Command::new(&viewer).arg(&photos).spawn() {
        Ok(_) => format!("Opened {photos} in {viewer}"),
        Err(err) => format!("❌ {err}"),
    }
}

fn clear_dir_contents(path: &Path) {
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let child = entry.path();
            if child.is_dir() {
                let _ = std::fs::remove_dir_all(&child);
            } else {
                let _ = std::fs::remove_file(&child);
            }
        }
    }
}

fn clear_images(root: &Path) -> String {
    let mut lines = Vec::new();
    for name in ["images", "optimized_images"] {
        let path = root.join("temp").join(name);
        let _ = std::fs::create_dir_all(&path);
        clear_dir_contents(&path);
        lines.push(format!("Folder `{}` is clean.", path.display()));
    }
    lines.join("\n")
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

fn heading_clipboard(cx: &mut App, dark: bool, increase: bool) {
    let initial = clipboard_text(cx);
    let title = if increase {
        "Increase heading level"
    } else {
        "Decrease heading level"
    };
    crate::text_result::prompt_text(cx, dark, title, &initial, move |cx, text| {
        let out = if increase {
            harrix_rslib::md::increase_heading_level_content(&text)
        } else {
            harrix_rslib::md::decrease_heading_level_content(&text)
        };
        crate::text_result::show_text(cx, dark, title, &out);
    });
}

fn run_folder_action(cx: &mut App, root: PathBuf, dark: bool, action_id: &str) {
    let id = action_id.to_string();
    pick_folder_then(
        cx,
        root.clone(),
        dark,
        "Select folder",
        move |cx, folder| {
            let root = root.clone();
            let id = id.clone();
            let job_id = id.clone();
            show_bg(cx, dark, &id, move || folder_job(&root, &job_id, &folder));
        },
    );
}

fn folder_job(root: &Path, id: &str, folder: &Path) -> String {
    match id {
        "OnMoveMdIntoNamedFolders" => move_md_named(folder),
        "OnCheckMd" => check_md(folder),
        "OnBeautifyMd" => beautify_md(folder, false),
        "OnRegenerateGMd" => regenerate_g(folder),
        "OnBeautifyMdAndRegenerateGMd" => beautify_md(folder, true),
        "OnSortSections" => apply_md(folder, |path| harrix_rslib::md::sort_sections(path, true)),
        "OnDownloadAndReplaceImages" => apply_md(folder, |path| {
            harrix_rslib::md::download_and_replace_images(path)
        }),
        "OnGetSetVariablesFromYaml" => {
            harrix_rslib::md::get_set_variables_from_yaml(folder).join("\n")
        }
        "OnGenerateShortNoteTocWithLinks" => apply_md(folder, |path| {
            harrix_rslib::md::generate_short_note_toc_with_links(path)
        }),
        "OnOptimizeImagesInMd" | "OnOptimizeSelectedImages" => {
            optimize_tree(root, folder, false, None)
        }
        "OnGetListMoviesBooks" => list_movies_books(folder),
        "OnFixMdWithQuotes" => apply_md(folder, |path| {
            harrix_rslib::md::generate_author_book(path)
                .unwrap_or_else(|| format!("skipped {}", path.display()))
        }),
        "OnAppendYamlTag" => apply_md(folder, |path| {
            harrix_rslib::md::append_yaml_tag(path, "tags", "note")
        }),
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
        "OnOptimizeDialogReplace" => optimize_tree(root, folder, false, None),
        _ => format!("No folder job for {id}"),
    }
}

fn walk_md(folder: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.starts_with('.') {
                continue;
            }
            walk_md(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("md")
            && !path.to_string_lossy().ends_with(".g.md")
        {
            out.push(path);
        }
    }
}

fn apply_md(folder: &Path, mut f: impl FnMut(&Path) -> String) -> String {
    let mut files = Vec::new();
    walk_md(folder, &mut files);
    files
        .into_iter()
        .map(|path| f(&path))
        .collect::<Vec<_>>()
        .join("\n")
}

fn check_md(folder: &Path) -> String {
    let checker = harrix_rslib::md_check::MdChecker::new(Some(folder));
    let results = checker.check_directory(folder, None, None, None);
    if results.is_empty() {
        return format!("Check MD passed for {}", folder.display());
    }
    let mut lines = Vec::new();
    for (path, errors) in results {
        lines.push(path);
        lines.extend(errors);
    }
    lines.join("\n")
}

fn beautify_md(folder: &Path, with_g: bool) -> String {
    let mut report = apply_md(folder, |path| {
        let captions = harrix_rslib::md::generate_image_captions(path);
        let toc = harrix_rslib::md::generate_toc_with_links(path);
        let yaml = harrix_rslib::md::format_yaml(path);
        let fmt = harrix_rslib::md::format_markdown(path, "lf", "preserve", 80, true);
        format!("{captions}\n{toc}\n{yaml}\n{fmt}")
    });
    if with_g {
        report.push('\n');
        report.push_str(&regenerate_g(folder));
    }
    report
}

fn regenerate_g(folder: &Path) -> String {
    let deleted = harrix_rslib::md::delete_g_md_files_recursively(folder);
    let combined = harrix_rslib::md::combine_markdown_files_recursively(folder, false);
    format!("{deleted}\n{combined}")
}

fn move_md_named(folder: &Path) -> String {
    let mut files = Vec::new();
    walk_md(folder, &mut files);
    let mut lines = Vec::new();
    for path in files {
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let Some(parent) = path.parent() else {
            continue;
        };
        if parent.file_name().and_then(|n| n.to_str()) == Some(stem) {
            continue;
        }
        let dest_dir = parent.join(stem);
        let dest = dest_dir.join(path.file_name().unwrap());
        let _ = std::fs::create_dir_all(&dest_dir);
        match std::fs::rename(&path, &dest) {
            Ok(()) => lines.push(format!("{} → {}", path.display(), dest.display())),
            Err(err) => lines.push(format!("❌ {}: {err}", path.display())),
        }
    }
    lines.join("\n")
}

fn list_movies_books(folder: &Path) -> String {
    let mut lines = Vec::new();
    apply_md(folder, |path| {
        if let Ok(text) = std::fs::read_to_string(path) {
            for line in text.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
                    lines.push(format!("{}: {trimmed}", path.display()));
                }
            }
        }
        String::new()
    });
    lines.join("\n")
}

fn run_optimize(cx: &mut App, root: PathBuf, dark: bool, action_id: &str) {
    if action_id == "OnOptimizeResize" {
        crate::text_result::prompt_text(cx, dark, "Max image side", "1920", move |cx, text| {
            let max = text.trim().parse::<i32>().ok();
            let root = root.clone();
            show_bg(cx, dark, "Optimize resize", move || {
                optimize_temp(&root, false, max)
            });
        });
        return;
    }
    let quality = action_id == "OnOptimizeQuality";
    show_bg(cx, dark, action_id, move || {
        optimize_temp(&root, quality, None)
    });
}

fn optimize_temp(root: &Path, quality: bool, max_size: Option<i32>) -> String {
    optimize_tree(root, &root.join("temp/images"), quality, max_size)
}

fn optimize_tree(root: &Path, folder: &Path, quality: bool, max_size: Option<i32>) -> String {
    let output = if folder.ends_with("images") {
        root.join("temp/optimized_images")
    } else {
        folder.to_path_buf()
    };
    let _ = std::fs::create_dir_all(&output);
    let mut lines = Vec::new();
    let mut files = Vec::new();
    collect_images(folder, &mut files);
    for file in files {
        match optimize_one(root, &file, &output, quality, max_size) {
            Ok(msg) => lines.push(msg),
            Err(err) => lines.push(format!("❌ {}: {err}", file.display())),
        }
    }
    if lines.is_empty() {
        "No supported image files found.".into()
    } else {
        lines.join("\n")
    }
}

fn collect_images(folder: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_images(&path, out);
        } else if is_image(&path) {
            out.push(path);
        }
    }
}

fn is_image(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "avif" | "mp4"
    )
}

fn optimize_one(
    root: &Path,
    source: &Path,
    output: &Path,
    quality: bool,
    max_size: Option<i32>,
) -> Result<String, String> {
    let ext = source
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "svg" {
        let dest = output.join(source.file_name().unwrap());
        return harrix_rslib::img::optimize_svg(source, Some(&dest)).map_err(|e| e.to_string());
    }
    if matches!(ext.as_str(), "gif" | "mp4" | "avif") {
        let dest_name = if matches!(ext.as_str(), "gif" | "mp4") {
            source
                .with_extension("avif")
                .file_name()
                .unwrap()
                .to_os_string()
        } else {
            source.file_name().unwrap().to_os_string()
        };
        return harrix_rslib::img::optimize_image_with_tools(
            source,
            output.join(dest_name),
            root,
            quality,
            max_size,
        )
        .map_err(|e| e.to_string());
    }
    let dest = output.join(source.with_extension("avif").file_name().unwrap());
    let ffmpeg = root.join("ffmpeg.exe");
    let crf = if quality { "18" } else { "28" };
    let mut args = vec![
        "-y".to_string(),
        "-i".to_string(),
        source.to_string_lossy().into_owned(),
    ];
    if let Some(max) = max_size {
        args.extend(["-vf".into(), format!("scale='min({max},iw)':-2")]);
    }
    args.extend([
        "-c:v".into(),
        "libaom-av1".into(),
        "-crf".into(),
        crf.into(),
        "-cpu-used".into(),
        "4".into(),
        dest.to_string_lossy().into_owned(),
    ]);
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let msg = run_cmd(None, &ffmpeg.to_string_lossy(), &arg_refs);
    if dest.is_file() {
        Ok(format!("{} → {}", source.display(), dest.display()))
    } else {
        Err(msg)
    }
}

fn run_file_action(cx: &mut App, root: PathBuf, dark: bool, action_id: &str) {
    let id = action_id.to_string();
    pick_files_then(cx, "Select files", move |cx, files| {
        let job_id = id.clone();
        show_bg(cx, dark, &id, move || file_job(&root, &job_id, &files));
    });
}

fn file_job(root: &Path, id: &str, files: &[PathBuf]) -> String {
    let mut lines = Vec::new();
    for file in files {
        let parent = file.parent().unwrap_or(Path::new("."));
        let msg = match id {
            "OnOptimizeSingleImage" => {
                optimize_one(root, file, parent, false, None).unwrap_or_else(|e| e)
            }
            "OnConvertAvifToJpg" => convert_with_ffmpeg(root, file, "jpg"),
            "OnConvertAvifToPng" => convert_with_ffmpeg(root, file, "png"),
            "OnConvertMp4ToGif" => convert_with_ffmpeg(root, file, "gif"),
            _ => format!("No file job for {id}"),
        };
        lines.push(msg);
    }
    lines.join("\n")
}

fn convert_with_ffmpeg(root: &Path, source: &Path, ext: &str) -> String {
    let dest = source.with_extension(ext);
    let ffmpeg = root.join("ffmpeg.exe");
    let msg = run_cmd(
        None,
        &ffmpeg.to_string_lossy(),
        &[
            "-y",
            "-i",
            &source.to_string_lossy(),
            &dest.to_string_lossy(),
        ],
    );
    if dest.is_file() {
        format!("{} → {}", source.display(), dest.display())
    } else {
        msg
    }
}

fn optimize_clipboard(cx: &mut App, root: PathBuf, dark: bool, ask_name: bool) {
    let Some((bytes, mime)) = crate::clipboard_image::read_image(cx) else {
        show_now(
            cx,
            dark,
            "Optimize clipboard",
            "❌ No image found in the clipboard".into(),
        );
        return;
    };
    let start = if ask_name { "clipboard" } else { "clipboard" };
    let run = move |name: String| {
        let root = root.clone();
        move || {
            let images = root.join("temp/images");
            let optimized = root.join("temp/optimized_images");
            let _ = std::fs::create_dir_all(&images);
            let ext = if mime.contains("jpeg") { "jpg" } else { "png" };
            let src = images.join(format!("{name}.{ext}"));
            let _ = std::fs::write(&src, &bytes);
            optimize_one(&root, &src, &optimized, false, None).unwrap_or_else(|e| e)
        }
    };
    if ask_name {
        crate::text_result::prompt_text(cx, dark, "Optimized file name", start, move |cx, name| {
            let job = run(name.trim().to_string());
            show_bg(cx, dark, "Optimize clipboard", job);
        });
    } else {
        let job = run(start.into());
        show_bg(cx, dark, "Optimize clipboard", job);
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

fn record_region(cx: &mut App, root: PathBuf, dark: bool) {
    show_bg(cx, dark, "Record region", move || {
        let videos = root.join("temp/videos");
        let _ = std::fs::create_dir_all(&videos);
        let stamp = crate::soft_calendar::CivilDate::today().format();
        let out = videos.join(format!("record-{stamp}.mp4"));
        let ffmpeg = root.join("ffmpeg.exe");
        run_cmd(
            None,
            &ffmpeg.to_string_lossy(),
            &[
                "-y",
                "-f",
                "gdigrab",
                "-framerate",
                "30",
                "-t",
                "15",
                "-i",
                "desktop",
                &out.to_string_lossy(),
            ],
        );
        if out.is_file() {
            format!("Recording saved: {}", out.display())
        } else {
            "❌ Recording failed".into()
        }
    });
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
