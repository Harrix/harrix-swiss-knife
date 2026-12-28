//! Screenshot files: formats, dated names, and encoding.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::raster::{encode_jpeg, encode_png, ShotImage};

/// File format offered by the save menus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpeg,
    AvifHigh,
    AvifOptimized,
}

pub const FORMATS: [Format; 4] = [
    Format::Png,
    Format::Jpeg,
    Format::AvifHigh,
    Format::AvifOptimized,
];

impl Format {
    pub fn title(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpeg => "JPEG",
            Self::AvifHigh => "AVIF high quality",
            Self::AvifOptimized => "AVIF optimized",
        }
    }

    /// Label and pattern for the save dialog.
    pub fn filter(self) -> (&'static str, &'static str) {
        match self {
            Self::Png => ("PNG Image (*.png)", "*.png"),
            Self::Jpeg => ("JPEG Image (*.jpg *.jpeg)", "*.jpg;*.jpeg"),
            Self::AvifHigh => ("AVIF high quality (*.avif)", "*.avif"),
            Self::AvifOptimized => ("AVIF optimized (*.avif)", "*.avif"),
        }
    }

    pub fn suffix(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::AvifHigh | Self::AvifOptimized => "avif",
        }
    }

    /// `path` with a suffix that fits this format.
    pub fn fix_suffix(self, path: PathBuf) -> PathBuf {
        let current = path
            .extension()
            .map(|ext| ext.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if current == self.suffix() || (self == Self::Jpeg && current == "jpeg") {
            path
        } else {
            path.with_extension(self.suffix())
        }
    }
}

/// Encode `image` and write it to `path`, creating the folder.
pub fn write_image(
    image: &ShotImage,
    path: &Path,
    format: Format,
    project_root: &Path,
) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|err| err.to_string())?;
    }
    let failed = || format!("Could not save {}", file_name(path));
    let bytes = match format {
        Format::Png => encode_png(image),
        Format::Jpeg => encode_jpeg(image),
        Format::AvifHigh | Format::AvifOptimized => {
            return write_avif(image, path, format, project_root);
        }
    }
    .ok_or_else(failed)?;
    std::fs::write(path, bytes).map_err(|err| err.to_string())
}

fn write_avif(
    image: &ShotImage,
    path: &Path,
    format: Format,
    project_root: &Path,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt as _;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let source = write_temp_png(image).ok_or("Could not prepare the screenshot for AVIF")?;
    let ffmpeg = project_root.join("ffmpeg.exe");
    let crf = if format == Format::AvifHigh {
        "18"
    } else {
        "28"
    };
    let status = std::process::Command::new(&ffmpeg)
        .args(["-y", "-i"])
        .arg(&source)
        .args(["-c:v", "libaom-av1", "-crf", crf, "-cpu-used", "4"])
        .arg(path)
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    let _ = std::fs::remove_file(&source);
    match status {
        Err(err) => Err(format!("{}: {err}", ffmpeg.display())),
        Ok(status) if status.success() && path.is_file() => Ok(()),
        Ok(_) => Err(format!("Could not save {}", file_name(path))),
    }
}

/// Write a PNG with a unique name to the system temp folder.
pub fn write_temp_png(image: &ShotImage) -> Option<PathBuf> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("hsk-screenshot-{stamp}.png"));
    std::fs::write(&path, encode_png(image)?).ok()?;
    Some(path)
}

pub fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// `temp/images`, the folder of the "Open images" action.
pub fn images_folder(project_root: &Path) -> PathBuf {
    project_root.join("temp").join("images")
}

/// `Screenshots` on the desktop.
pub fn desktop_folder() -> Option<PathBuf> {
    Some(hsk_win::save_dialog::desktop_dir()?.join("Screenshots"))
}

/// Next free `YYYY-MM-DD_NN` path. Every suffix reserves its number.
pub fn next_dated_path(folder: &Path, suffix: &str) -> PathBuf {
    dated_path(folder, suffix, &today())
}

fn dated_path(folder: &Path, suffix: &str, day: &str) -> PathBuf {
    let _ = std::fs::create_dir_all(folder);
    let used: Vec<u32> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let stem = path.file_stem()?.to_str()?;
            stem.strip_prefix(day)?.strip_prefix('_')?.parse().ok()
        })
        .collect();
    let index = (1..).find(|index| !used.contains(index)).unwrap_or(1);
    folder.join(format!("{day}_{index:02}.{suffix}"))
}

/// Local calendar day.
fn today() -> String {
    let now = hsk_win::save_dialog::local_date();
    format!("{:04}-{:02}-{:02}", now.0, now.1, now.2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dated_numbers_are_reserved_across_formats() {
        let folder = std::env::temp_dir().join(format!("hsk-dated-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let first = dated_path(&folder, "png", "2026-08-29");
        assert_eq!(file_name(&first), "2026-08-29_01.png");
        std::fs::write(folder.join("2026-08-29_01.avif"), b"x").unwrap();
        let second = dated_path(&folder, "png", "2026-08-29");
        assert_eq!(file_name(&second), "2026-08-29_02.png");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn suffix_follows_the_format() {
        let path = |name: &str| PathBuf::from(name);
        assert_eq!(Format::Jpeg.fix_suffix(path("a.jpeg")), path("a.jpeg"));
        assert_eq!(Format::AvifHigh.fix_suffix(path("a.png")), path("a.avif"));
    }
}
