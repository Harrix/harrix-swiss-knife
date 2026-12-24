//! Native Images tray actions — Python `actions/images` parity.

mod convert;
pub(crate) mod optimize;
mod record;

use std::path::{Path, PathBuf};

use gpui_kit::*;
use serde_json::Value;

use crate::dev::dialogs;

use optimize::OptimizeOptions;

const IMAGE_SUFFIXES: [&str; 9] = [
    ".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp", ".tif", ".tiff", ".avif",
];

/// Run one Images catalog action. Returns `false` when `action_id` is not Images.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return false;
    };
    let root = harrix_rslib::dev::get_project_root_from(globals.project_root());
    let dark = globals.dark();
    match action_id {
        "OnOpenPhotosInViewer" => {
            show_now(cx, dark, "Open photos in image viewer", open_photos(&root));
            true
        }
        "OnAskScreenshotWithAI"
        | "OnRecognizeTextWithOcr"
        | "OnRecognizeTextWithAI"
        | "OnRecognizeTableWithAI" => {
            pick_images(cx, picker_title(action_id), {
                let action = action_id.to_string();
                move |cx, paths| {
                    crate::image_actions::run_paths(cx, root, dark, &action, paths, None, false);
                }
            });
            true
        }
        "OnOptimize" => {
            start_temp_optimize(
                cx,
                root,
                dark,
                "Optimize images",
                OptimizeOptions::default(),
            );
            true
        }
        "OnOptimizeQuality" => {
            start_temp_optimize(
                cx,
                root,
                dark,
                "Optimize images (high quality)",
                OptimizeOptions {
                    quality: true,
                    ..OptimizeOptions::default()
                },
            );
            true
        }
        "OnOptimizeResize" => {
            crate::text_result::prompt_text(cx, dark, "Max size", "1024", move |cx, text| {
                let Ok(max_size) = text.trim().parse::<i32>() else {
                    show_now(
                        cx,
                        dark,
                        "Resize and optimize images",
                        format!("❌ Invalid max size: {text}"),
                    );
                    return;
                };
                start_temp_optimize(
                    cx,
                    root,
                    dark,
                    "Resize and optimize images",
                    OptimizeOptions {
                        max_size: Some(max_size),
                        ..OptimizeOptions::default()
                    },
                );
            });
            true
        }
        "OnOptimizeDialogReplace" => {
            dialogs::pick_folder(cx, "Select folder", move |cx, path| {
                let Some(folder) = path else {
                    return;
                };
                let root = root.clone();
                crate::bg_jobs::show_result_bg(
                    cx,
                    dark,
                    "Optimize images in … and replace",
                    move || {
                        let text = optimize::optimize_and_replace(&folder, &root);
                        (text, Some(folder))
                    },
                );
            });
            true
        }
        "OnOptimizeSingleImage" => {
            dialogs::pick_file(cx, "Select an Image File", move |cx, path| {
                let Some(file) = path else {
                    return;
                };
                let root = root.clone();
                crate::bg_jobs::show_result_bg(cx, dark, "Optimize one image in …", move || {
                    let folder = file.parent().map(Path::to_path_buf);
                    let text = optimize::optimize_single_image(&file, &root);
                    (text, folder)
                });
            });
            true
        }
        "OnConvertAvifToJpg" | "OnConvertAvifToPng" => {
            let jpeg = action_id == "OnConvertAvifToJpg";
            let title = if jpeg {
                "Convert AVIF to JPG"
            } else {
                "Convert AVIF to PNG"
            };
            dialogs::pick_files(cx, "Select AVIF", move |cx, paths| {
                if paths.is_empty() {
                    return;
                }
                let avifs: Vec<PathBuf> = paths
                    .into_iter()
                    .filter(|path| suffix(path) == ".avif")
                    .collect();
                if avifs.is_empty() {
                    show_now(cx, dark, title, "⚠️ No AVIF files selected.".into());
                    return;
                }
                show_bg(cx, dark, title, move || convert_avifs(&avifs, jpeg));
            });
            true
        }
        "OnConvertMp4ToGif" => {
            dialogs::pick_files(cx, "Select MP4", move |cx, paths| {
                if paths.is_empty() {
                    return;
                }
                let videos: Vec<PathBuf> = paths
                    .into_iter()
                    .filter(|path| suffix(path) == ".mp4")
                    .collect();
                if videos.is_empty() {
                    show_now(
                        cx,
                        dark,
                        "Convert MP4 to GIF",
                        "⚠️ No MP4 files selected.".into(),
                    );
                    return;
                }
                let root = root.clone();
                show_bg(cx, dark, "Convert MP4 to GIF", move || {
                    convert_mp4s(&root, &videos)
                });
            });
            true
        }
        "OnClearImages" => {
            show_now(
                cx,
                dark,
                "Clear folders images and optimized_images",
                clear_images(&root),
            );
            true
        }
        "OnOpenImages" => {
            show_now(
                cx,
                dark,
                "Open folder images",
                open_temp_folder(&root, "images"),
            );
            true
        }
        "OnOpenOptimizedImages" => {
            show_now(
                cx,
                dark,
                "Open folder optimized_images",
                open_temp_folder(&root, "optimized_images"),
            );
            true
        }
        "OnOptimizeClipboard" | "OnOptimizeClipboardDialog" => {
            optimize_clipboard(cx, root, dark, action_id == "OnOptimizeClipboardDialog");
            true
        }
        "OnScreenshotRegion" => {
            crate::screenshot::start_capture(
                cx,
                crate::screenshot::CaptureRequest {
                    preview: true,
                    ocr_translate: false,
                },
            );
            true
        }
        "OnScreenshotRegionClipboard" => {
            crate::screenshot::start_capture(
                cx,
                crate::screenshot::CaptureRequest {
                    preview: false,
                    ocr_translate: false,
                },
            );
            true
        }
        "OnScreenshotRegionTranslate" => {
            crate::screenshot::start_capture(
                cx,
                crate::screenshot::CaptureRequest {
                    preview: false,
                    ocr_translate: true,
                },
            );
            true
        }
        "OnRecordRegion" => {
            record::start(cx, root, dark);
            true
        }
        _ => false,
    }
}

fn picker_title(action_id: &str) -> &'static str {
    match action_id {
        "OnAskScreenshotWithAI" => "Select screenshot images",
        "OnRecognizeTableWithAI" => "Select table images",
        _ => "Select scan images",
    }
}

fn start_temp_optimize(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    title: &str,
    options: OptimizeOptions,
) {
    crate::bg_jobs::show_result_bg(cx, dark, title, move || {
        let folder = root.join("temp").join("optimized_images");
        let text = optimize::optimize_images_in_folder(
            &root.join("temp").join("images"),
            &folder,
            &root,
            options,
        );
        (text, Some(folder))
    });
}

fn pick_images(cx: &mut App, prompt: &str, then: impl FnOnce(&mut App, Vec<PathBuf>) + 'static) {
    dialogs::pick_files(cx, prompt, move |cx, paths| {
        let images: Vec<PathBuf> = paths
            .into_iter()
            .filter(|path| IMAGE_SUFFIXES.contains(&suffix(path).as_str()))
            .collect();
        if images.is_empty() {
            return;
        }
        then(cx, images);
    });
}

fn convert_avifs(sources: &[PathBuf], jpeg: bool) -> String {
    let mut lines = Vec::new();
    for source in sources {
        lines.push(format!(
            "🔵 Converting AVIF to {}: {}",
            if jpeg { "JPG" } else { "PNG" },
            source.display()
        ));
        match convert::convert_avif(source, jpeg) {
            Ok(output) => lines.push(format!("✅ Wrote {}", output.display())),
            Err(err) => lines.push(format!("❌ {err}")),
        }
    }
    lines.join("\n")
}

fn convert_mp4s(root: &Path, sources: &[PathBuf]) -> String {
    let mut lines = Vec::new();
    for source in sources {
        lines.push(format!("🔵 Converting MP4 to GIF: {}", source.display()));
        match convert::convert_mp4_to_gif(source, root) {
            Ok(output) => lines.push(format!("✅ Wrote {}", output.display())),
            Err(err) => lines.push(format!("❌ {err}")),
        }
    }
    lines.join("\n")
}

fn optimize_clipboard(cx: &mut App, root: PathBuf, dark: bool, ask_name: bool) {
    let Some((bytes, mime)) = crate::clipboard_image::read_image(cx) else {
        show_now(
            cx,
            dark,
            "Optimize image from clipboard",
            "❌ No image found in the clipboard".into(),
        );
        return;
    };
    let png = match optimize::clipboard_bytes_to_png(&bytes, &mime) {
        Ok(png) => png,
        Err(err) => {
            show_now(
                cx,
                dark,
                "Optimize image from clipboard",
                format!("❌ {err}"),
            );
            return;
        }
    };
    let start = move |cx: &mut App, filename: String| {
        let root = root.clone();
        let png = png.clone();
        cx.spawn(async move |cx| {
            let job_root = root.clone();
            let job_name = filename.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move { optimize::optimize_clipboard_png(&png, &job_name, &job_root) })
                .await;
            let _ = cx.update(|cx| match outcome {
                Ok((report, output)) => {
                    crate::text_result::show_text(
                        cx,
                        dark,
                        "Optimize image from clipboard",
                        &report,
                    );
                    // Result window copies the report text; put the optimized file back.
                    let _ = crate::clipboard_image::write_file(cx, &output);
                }
                Err(err) => {
                    crate::text_result::show_text(
                        cx,
                        dark,
                        "Optimize image from clipboard",
                        &format!("❌ {err}"),
                    );
                }
            });
        })
        .detach();
    };
    if ask_name {
        crate::text_result::prompt_text(cx, dark, "Image name", "image_01", move |cx, name| {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                return;
            }
            start(cx, format!("{}.png", trimmed.replace(' ', "-")));
        });
    } else {
        start(cx, "image.png".into());
    }
}

fn open_photos(root: &Path) -> String {
    let config = crate::config::load_app_config(root).unwrap_or(Value::Null);
    let viewer = config
        .get("path_image_viewer")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if viewer.is_empty() {
        return "❌ path_image_viewer is not set in config.json. Set it to the full path of your image viewer executable.".into();
    }
    let viewer_path = PathBuf::from(&viewer);
    if !viewer_path.exists() {
        return format!(
            "❌ Image viewer not found: {viewer}. Install XnViewMP (or another viewer) and set path_image_viewer in config.json."
        );
    }
    let photos = config
        .get("path_photos")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if photos.is_empty() {
        return "❌ path_photos is not set in config.json.".into();
    }
    let folder = PathBuf::from(&photos);
    if !folder.exists() {
        return format!("❌ Folder does not exist: {}", folder.display());
    }
    match std::process::Command::new(&viewer_path)
        .arg(&folder)
        .spawn()
    {
        Ok(_) => format!("Folder \"{}\" opened in image viewer.", folder.display()),
        Err(err) => format!("❌ {err}"),
    }
}

fn open_temp_folder(root: &Path, name: &str) -> String {
    let path = root.join("temp").join(name);
    let created = !path.exists();
    if created {
        if let Err(err) = std::fs::create_dir_all(&path) {
            return format!("❌ {err}");
        }
    }
    match harrix_rslib::file::open_file_or_folder(&path) {
        Ok(()) if created => format!("Folder `{}` is created and opened.", path.display()),
        Ok(()) => format!("Folder `{}` is opened.", path.display()),
        Err(err) => format!("❌ {err}"),
    }
}

fn clear_images(root: &Path) -> String {
    let mut lines = Vec::new();
    for name in ["images", "optimized_images"] {
        let path = root.join("temp").join(name);
        let line = if path.is_dir() {
            clear_dir_contents(&path);
            format!("Folder `{}` is clean.", path.display())
        } else if !path.exists() {
            let _ = std::fs::create_dir_all(&path);
            format!("Created empty folder `{}`.", path.display())
        } else {
            format!("❌ `{}` exists but is not a directory.", path.display())
        };
        lines.push(line);
    }
    lines.join("\n")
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

fn show_now(cx: &mut App, dark: bool, title: &str, text: String) {
    crate::text_result::show_text(cx, dark, title, &text);
}

fn show_bg(cx: &mut App, dark: bool, title: &str, job: impl FnOnce() -> String + Send + 'static) {
    crate::bg_jobs::show_text_bg(cx, dark, title, job);
}

fn suffix(path: &Path) -> String {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| format!(".{}", ext.to_ascii_lowercase()))
        .unwrap_or_default()
}
