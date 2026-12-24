//! Exercise thumbnails and animated AVIF previews from `fitness_img`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use gpui_kit::RenderImage;
use image::{Delay, Frame, RgbaImage};
use smallvec::SmallVec;

/// Raster cache keyed by exercise English name + preview flag.
pub type ThumbCache = HashMap<String, Arc<RenderImage>>;

static TEMP_SEQ: AtomicU64 = AtomicU64::new(1);
const DEFAULT_FRAME_MS: u32 = 100;

/// Folder next to `fitness.db`.
pub fn fitness_img_dir(db_path: &Path) -> PathBuf {
    db_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("fitness_img")
}

/// Decode a min icon or static preview into a GPUI image.
pub fn ensure_thumb(cache: &mut ThumbCache, img_dir: &Path, name: &str, preview: bool) {
    let key = thumb_key(name, preview);
    if cache.contains_key(&key) {
        return;
    }
    if let Some(image) = load_thumb(img_dir, name, preview) {
        cache.insert(key, image);
    }
}

/// Cache key for a still thumbnail.
pub fn thumb_key(name: &str, preview: bool) -> String {
    if preview {
        format!("static:{name}")
    } else {
        format!("min:{name}")
    }
}

/// Cache key for an animated (or first-frame) AVIF preview.
pub fn avif_key(name: &str, high: bool) -> String {
    if high {
        format!("avif-high:{name}")
    } else {
        format!("avif:{name}")
    }
}

/// Small UI AVIF, preferring `fitness_img/high` when `high` is set.
pub fn exercise_avif_path(img_dir: &Path, name: &str, high: bool) -> Option<PathBuf> {
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    if high {
        let high_path = img_dir.join("high").join(format!("{name}.avif"));
        if high_path.is_file() {
            return Some(high_path);
        }
    }
    let path = img_dir.join(format!("{name}.avif"));
    path.is_file().then_some(path)
}

const MEDIA_EXTENSIONS: [&str; 8] = [
    ".png", ".jpg", ".jpeg", ".webp", ".gif", ".mp4", ".avif", ".bmp",
];

/// Copy or convert exercise media into `{img_dir}/{name}.avif`.
pub fn save_exercise_media(
    source: &Path,
    exercise_name: &str,
    img_dir: &Path,
    project_root: &Path,
) -> Result<(), String> {
    let name = exercise_name.trim();
    if name.is_empty() {
        return Err("Exercise name is required to save media".into());
    }
    if !source.is_file() {
        return Err(format!("Media file not found: {}", source.display()));
    }
    let ext = source
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| format!(".{}", value.to_ascii_lowercase()))
        .unwrap_or_default();
    if !MEDIA_EXTENSIONS.contains(&ext.as_str()) {
        return Err(format!("Unsupported media type: {ext}"));
    }
    std::fs::create_dir_all(img_dir).map_err(|err| err.to_string())?;
    let dest = img_dir.join(format!("{name}.avif"));
    if ext == ".avif" {
        if source != dest {
            std::fs::copy(source, &dest).map_err(|err| err.to_string())?;
        }
        return Ok(());
    }
    let ffmpeg = project_root.join("ffmpeg.exe");
    if !ffmpeg.is_file() {
        return Err("ffmpeg.exe was not found next to the project".into());
    }
    let status = Command::new(&ffmpeg)
        .args([
            "-y",
            "-i",
            &source.to_string_lossy(),
            "-c:v",
            "libaom-av1",
            "-crf",
            "28",
            "-cpu-used",
            "4",
            "-pix_fmt",
            "yuv420p",
            &dest.to_string_lossy(),
        ])
        .status()
        .map_err(|err| err.to_string())?;
    if status.success() && dest.is_file() {
        Ok(())
    } else {
        Err(format!("Could not convert {} to AVIF", source.display()))
    }
}

/// `avifdec.exe` next to the project, matching the Python media tools.
pub fn avifdec_path(project_root: &Path) -> PathBuf {
    let local = project_root.join("avifdec.exe");
    if local.is_file() {
        local
    } else {
        PathBuf::from("avifdec.exe")
    }
}

/// First AVIF frame for an immediate still preview.
pub fn load_avif_still(path: &Path) -> Option<Arc<RenderImage>> {
    let frame = decode_rgba_frame(path, DEFAULT_FRAME_MS)?;
    Some(render_frames(vec![frame]))
}

/// Decode every AVIF frame through `avifdec --index all`.
pub fn decode_avif_animation(avifdec: &Path, path: &Path) -> Option<Arc<RenderImage>> {
    if !path.is_file() {
        return None;
    }
    match decode_avif_frames(avifdec, path) {
        Some(frames) if !frames.is_empty() => Some(render_frames(frames)),
        _ => load_avif_still(path),
    }
}

fn load_thumb(img_dir: &Path, name: &str, preview: bool) -> Option<Arc<RenderImage>> {
    let folders: &[&str] = if preview {
        &["static", "min"]
    } else {
        &["min", "static"]
    };
    for folder in folders {
        let path = img_dir.join(folder).join(format!("{name}.webp"));
        if path.is_file() {
            if let Some(image) = load_still_path(&path) {
                return Some(image);
            }
        }
    }
    None
}

fn load_still_path(path: &Path) -> Option<Arc<RenderImage>> {
    let frame = decode_rgba_frame(path, DEFAULT_FRAME_MS)?;
    Some(render_frames(vec![frame]))
}

fn decode_avif_frames(avifdec: &Path, path: &Path) -> Option<Vec<Frame>> {
    let dir = std::env::temp_dir().join(format!(
        "hsk-fit-avif-{}-{}",
        std::process::id(),
        TEMP_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).ok()?;
    let output = dir.join("frame.png");
    let mut cmd = Command::new(avifdec);
    cmd.arg("--index")
        .arg("all")
        .arg(path)
        .arg(&output)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    hide_console(&mut cmd);
    let result = cmd.output().ok();
    let frames = result.as_ref().and_then(|out| {
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let delays = parse_frame_delays(&text);
        load_exported_frames(&dir, &delays)
    });
    let _ = std::fs::remove_dir_all(&dir);
    frames
}

fn load_exported_frames(dir: &Path, delays: &[u32]) -> Option<Vec<Frame>> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
        })
        .collect();
    paths.sort();
    if paths.is_empty() {
        return None;
    }
    let mut frames = Vec::with_capacity(paths.len());
    for (index, path) in paths.iter().enumerate() {
        let delay = delays.get(index).copied().unwrap_or(DEFAULT_FRAME_MS);
        frames.push(decode_rgba_frame(path, delay)?);
    }
    Some(frames)
}

fn parse_frame_delays(text: &str) -> Vec<u32> {
    let mut delays = Vec::new();
    for line in text.lines() {
        if let Some(ms) = parse_duration_ms(line) {
            delays.push(ms);
        }
    }
    delays
}

fn parse_duration_ms(line: &str) -> Option<u32> {
    let marker = "[duration ";
    let start = line.find(marker)? + marker.len();
    let rest = &line[start..];
    let end = rest.find(' ')?;
    let seconds: f32 = rest[..end].parse().ok()?;
    Some(((seconds * 1000.0).round() as u32).max(1))
}

fn decode_rgba_frame(path: &Path, delay_ms: u32) -> Option<Frame> {
    let decoded = image::open(path).ok()?.to_rgba8();
    let (w, h) = decoded.dimensions();
    let mut rgba = decoded.into_raw();
    for px in rgba.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let buffer = RgbaImage::from_raw(w, h, rgba)?;
    Some(Frame::from_parts(
        buffer,
        0,
        0,
        Delay::from_numer_denom_ms(delay_ms.max(1), 1),
    ))
}

fn render_frames(frames: Vec<Frame>) -> Arc<RenderImage> {
    Arc::new(RenderImage::new(SmallVec::<[Frame; 1]>::from_vec(frames)))
}

#[cfg(windows)]
fn hide_console(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
fn hide_console(_cmd: &mut Command) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avif_path_prefers_high_when_asked() {
        let dir = std::env::temp_dir().join("hsk-fit-avif-path-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("high")).unwrap();
        std::fs::write(dir.join("Abs.avif"), b"small").unwrap();
        std::fs::write(dir.join("high").join("Abs.avif"), b"high").unwrap();
        assert_eq!(
            exercise_avif_path(&dir, "Abs", false).unwrap(),
            dir.join("Abs.avif")
        );
        assert_eq!(
            exercise_avif_path(&dir, "Abs", true).unwrap(),
            dir.join("high").join("Abs.avif")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn duration_line_parses_tenth_of_a_second() {
        let line = "   * Decoded frame [0] [pts 0.00 (0 timescales)] [duration 0.10 (1 timescales)] [330x285]";
        assert_eq!(parse_duration_ms(line), Some(100));
    }

    #[test]
    fn local_exercise_avif_decodes_animation_frames() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let decoder = avifdec_path(&root);
        let config = root.join("config").join("config.json");
        let Ok(text) = std::fs::read_to_string(&config) else {
            return;
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            return;
        };
        let Some(db) = value.get("sqlite_fitness").and_then(|v| v.as_str()) else {
            return;
        };
        let avif = fitness_img_dir(Path::new(db)).join("Abs.avif");
        if !decoder.is_file() || !avif.is_file() {
            return;
        }
        let image = decode_avif_animation(&decoder, &avif).expect("decode Abs.avif");
        assert!(
            image.frame_count() > 1,
            "exercise AVIF should keep every animation frame"
        );
    }
}
