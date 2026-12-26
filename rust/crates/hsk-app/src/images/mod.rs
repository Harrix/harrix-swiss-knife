//! Native Images tray actions — Python `actions/images` parity.

mod convert;
pub(crate) mod optimize;
mod record;

use std::path::{Path, PathBuf};

use gpui_kit::*;
use serde_json::Value;

use crate::files::{load_config, show_now, start_folder};
use crate::path_picker::{self, Filters, PathRequest};

use optimize::OptimizeOptions;

const AVIF_FILTERS: Filters = &[("AVIF files", "*.avif"), ("All files", "*.*")];
const MP4_FILTERS: Filters = &[("MP4 files", "*.mp4"), ("All files", "*.*")];
const SINGLE_FILTERS: Filters = &[
    (
        "Image Files",
        "*.jpg;*.jpeg;*.webp;*.png;*.svg;*.avif;*.mp4",
    ),
    ("All Files", "*.*"),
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
            log_or_show(cx, dark, "Open photos in image viewer", open_photos(&root));
            true
        }
        "OnAskScreenshotWithAI"
        | "OnRecognizeTextWithOcr"
        | "OnRecognizeTextWithAI"
        | "OnRecognizeTableWithAI" => {
            let action = action_id.to_string();
            let start = start_folder(&root, "path_articles");
            crate::image_picker::open(cx, dark, picker_title(action_id), start, {
                move |cx, paths| {
                    crate::image_actions::run_paths(cx, root, dark, &action, paths, None);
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
            let label = "Input max image size in pixels";
            crate::text_result::prompt_line(
                cx,
                dark,
                "Max size",
                label,
                "1024",
                move |cx, text| {
                    let Some(max_size) = text.trim().parse().ok().filter(|size: &i32| *size > 0)
                    else {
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
                },
            );
            true
        }
        "OnOptimizeDialogReplace" => {
            let start = start_folder(&root, "path_articles");
            path_picker::pick_folder(cx, "Select folder", start, move |cx, folder| {
                start_optimize(cx, dark, "Optimize images in … and replace", move || {
                    (optimize::optimize_and_replace(&folder, &root), folder)
                });
            });
            true
        }
        "OnOptimizeSingleImage" => {
            let request = PathRequest {
                title: "Select an Image File".into(),
                start: start_folder(&root, "path_articles"),
                filters: SINGLE_FILTERS,
                ..Default::default()
            };
            path_picker::ask_path(cx, request, move |cx, path| {
                let Some(file) = path else {
                    return;
                };
                start_optimize(cx, dark, "Optimize one image in …", move || {
                    let folder = file.parent().unwrap_or(&file).to_path_buf();
                    (optimize::optimize_single_image(&file, &root), folder)
                });
            });
            true
        }
        "OnConvertAvifToJpg" => {
            pick_and_convert(cx, root, dark, Conversion::AvifToJpg);
            true
        }
        "OnConvertAvifToPng" => {
            pick_and_convert(cx, root, dark, Conversion::AvifToPng);
            true
        }
        "OnConvertMp4ToGif" => {
            pick_and_convert(cx, root, dark, Conversion::Mp4ToGif);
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
            log_or_show(
                cx,
                dark,
                "Open folder images",
                open_temp_folder(&root, "images"),
            );
            true
        }
        "OnOpenOptimizedImages" => {
            log_or_show(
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
    start_optimize(cx, dark, title, move || {
        let folder = root.join("temp").join("optimized_images");
        let text = optimize::optimize_images_in_folder(
            &root.join("temp").join("images"),
            &folder,
            &root,
            options,
        );
        (text, folder)
    });
}

/// Run an optimize job in the background, then show its report and the result folder.
fn start_optimize(
    cx: &mut App,
    dark: bool,
    title: &str,
    job: impl FnOnce() -> (String, PathBuf) + Send + 'static,
) {
    let result_title = title.to_string();
    crate::bg_jobs::run_bg(cx, dark, title, job, move |cx, (text, folder)| {
        crate::text_result::show_result(cx, dark, &result_title, &text, Some(folder));
        crate::toast::show(cx, "Optimize completed", 2000, true);
    });
}

/// Write the outcome to the log. Only a problem opens a window.
fn log_or_show(cx: &mut App, dark: bool, title: &str, text: String) {
    if text.starts_with('❌') {
        return show_now(cx, dark, title, text);
    }
    crate::console::print_line(&text);
    crate::action_log::finish();
}

/// File conversion that writes the result beside the source.
#[derive(Clone, Copy)]
enum Conversion {
    AvifToJpg,
    AvifToPng,
    Mp4ToGif,
}

impl Conversion {
    /// Source and target format names.
    fn formats(self) -> (&'static str, &'static str) {
        match self {
            Self::AvifToJpg => ("AVIF", "JPG"),
            Self::AvifToPng => ("AVIF", "PNG"),
            Self::Mp4ToGif => ("MP4", "GIF"),
        }
    }

    fn convert(self, source: &Path, root: &Path) -> Result<PathBuf, String> {
        match self {
            Self::AvifToJpg => convert::convert_avif(source, true),
            Self::AvifToPng => convert::convert_avif(source, false),
            Self::Mp4ToGif => convert::convert_mp4_to_gif(source, root),
        }
    }
}

fn pick_and_convert(cx: &mut App, root: PathBuf, dark: bool, conversion: Conversion) {
    let (from, to) = conversion.formats();
    let title = format!("Convert {from} to {to}");
    let filters = match conversion {
        Conversion::Mp4ToGif => MP4_FILTERS,
        _ => AVIF_FILTERS,
    };
    let start = start_folder(&root, "path_articles");
    let picker_title = format!("Select {from}");
    crate::file_drop::open(cx, dark, &picker_title, start, filters, move |cx, paths| {
        let sources: Vec<PathBuf> = paths
            .into_iter()
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case(from))
            })
            .collect();
        if sources.is_empty() {
            return show_now(cx, dark, &title, format!("⚠️ No {from} files selected."));
        }
        let result_title = title.clone();
        let job = move || convert_files(&root, &sources, conversion);
        crate::bg_jobs::run_bg(cx, dark, &title, job, move |cx, (text, outputs)| {
            show_now(cx, dark, &result_title, text);
            let saved = match outputs.as_slice() {
                [] => return,
                [output] => {
                    let name = output.file_name().unwrap_or_default();
                    format!("Saved {}", name.to_string_lossy())
                }
                _ => format!("Saved {} {to} files", outputs.len()),
            };
            crate::toast::show(cx, &saved, 2000, true);
        });
    });
}

/// Convert every file. A broken one is reported and does not stop the others.
fn convert_files(
    root: &Path,
    sources: &[PathBuf],
    conversion: Conversion,
) -> (String, Vec<PathBuf>) {
    let (from, to) = conversion.formats();
    let mut lines = Vec::new();
    let mut outputs = Vec::new();
    for source in sources {
        if crate::job_cancel::cancelled() {
            break;
        }
        lines.push(format!(
            "🔵 Converting {from} to {to}: {}",
            source.display()
        ));
        match conversion.convert(source, root) {
            Ok(output) => {
                lines.push(format!("✅ Wrote {}", output.display()));
                outputs.push(output);
            }
            Err(err) => lines.push(format!("❌ {err}")),
        }
    }
    (lines.join("\n"), outputs)
}

fn optimize_clipboard(cx: &mut App, root: PathBuf, dark: bool, ask_name: bool) {
    let title = "Optimize image from clipboard";
    let Some((bytes, mime)) = crate::clipboard_image::read_image(cx) else {
        let message = "❌ No image found in the clipboard";
        crate::console::print_line(message);
        crate::action_log::finish();
        crate::toast::show(cx, message, 2500, false);
        return;
    };
    let start = move |cx: &mut App, name: String| {
        let job = move || {
            let png = optimize::clipboard_bytes_to_png(&bytes, &mime)?;
            optimize::optimize_clipboard_png(&png, &name, &root)
        };
        crate::bg_jobs::run_bg(cx, dark, title, job, move |cx, outcome| {
            let outcome = outcome.and_then(|(report, output)| {
                crate::clipboard_image::write_file(cx, &output).map(|()| report)
            });
            match outcome {
                Ok(report) => {
                    let message = "Image is optimized and copied to clipboard";
                    let report = format!("{report}\n{message}.");
                    crate::console::print_result(&report);
                    crate::action_log::finish_with(&report);
                    crate::toast::show(cx, message, 2500, true);
                }
                Err(err) => show_now(cx, dark, title, format!("❌ {err}")),
            }
        });
    };
    if !ask_name {
        return start(cx, "image.png".into());
    }
    let label = "Enter the name of the image (English, without spaces):";
    crate::text_result::prompt_line(cx, dark, "Image name", label, "image_01", |cx, name| {
        let name = name.trim().replace(' ', "-");
        if !name.is_empty() {
            start(cx, format!("{name}.png"));
        }
    });
}

fn open_photos(root: &Path) -> String {
    let config = load_config(root);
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
