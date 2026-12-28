//! VS Code-family editor discovery, paths, and process checks.

use std::path::{Path, PathBuf};
use std::time::Duration;

pub const LABEL_VSCODE: &str = "VS Code";
pub const LABEL_INSIDERS: &str = "VS Code Insiders";
pub const LABEL_CURSOR: &str = "Cursor";
pub const LABEL_VSCODIUM: &str = "VSCodium";
pub const LABEL_WINDSURF: &str = "Windsurf";
pub const LABEL_ANTIGRAVITY: &str = "Google Antigravity";
pub const NOT_INSTALLED: &str = " (not installed)";

pub const SUPPORTED: [&str; 6] = [
    LABEL_VSCODE,
    LABEL_INSIDERS,
    LABEL_CURSOR,
    LABEL_VSCODIUM,
    LABEL_WINDSURF,
    LABEL_ANTIGRAVITY,
];

pub fn choice_label(canonical: &str, installed: bool) -> String {
    if installed {
        canonical.to_string()
    } else {
        format!("{canonical}{NOT_INSTALLED}")
    }
}

pub fn home_dir() -> PathBuf {
    std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

pub fn roaming_app_data() -> PathBuf {
    if cfg!(windows) {
        if let Ok(roaming) = std::env::var("APPDATA") {
            if !roaming.is_empty() {
                return PathBuf::from(roaming);
            }
        }
        return home_dir().join("AppData").join("Roaming");
    }
    if cfg!(target_os = "macos") {
        return home_dir().join("Library").join("Application Support");
    }
    std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home_dir().join(".config"))
}

pub fn extensions_root(label: &str) -> Option<PathBuf> {
    let home = home_dir();
    Some(match label {
        LABEL_VSCODE => home.join(".vscode").join("extensions"),
        LABEL_INSIDERS => home.join(".vscode-insiders").join("extensions"),
        LABEL_CURSOR => home.join(".cursor").join("extensions"),
        LABEL_VSCODIUM => home.join(".vscode-oss").join("extensions"),
        LABEL_WINDSURF => home.join(".windsurf").join("extensions"),
        LABEL_ANTIGRAVITY => home.join(".antigravity").join("extensions"),
        _ => return None,
    })
}

pub fn user_data_dir_name(label: &str) -> Option<&'static str> {
    Some(match label {
        LABEL_VSCODE => "Code",
        LABEL_INSIDERS => "Code - Insiders",
        LABEL_CURSOR => "Cursor",
        LABEL_VSCODIUM => "VSCodium",
        LABEL_WINDSURF => "Windsurf",
        LABEL_ANTIGRAVITY => "Antigravity",
        _ => return None,
    })
}

pub fn state_vscdb_path(label: &str) -> Option<PathBuf> {
    let folder = user_data_dir_name(label)?;
    Some(
        roaming_app_data()
            .join(folder)
            .join("User")
            .join("globalStorage")
            .join("state.vscdb"),
    )
}

pub fn process_image(label: &str) -> Option<&'static str> {
    Some(match label {
        LABEL_VSCODE => "Code.exe",
        LABEL_INSIDERS => "Code - Insiders.exe",
        LABEL_CURSOR => "Cursor.exe",
        LABEL_VSCODIUM => "VSCodium.exe",
        LABEL_WINDSURF => "Windsurf.exe",
        LABEL_ANTIGRAVITY => "Antigravity.exe",
        _ => return None,
    })
}

pub fn discover_installed() -> Vec<&'static str> {
    let mut found = Vec::new();
    if vscode_stable_installed() {
        found.push(LABEL_VSCODE);
    }
    if vscode_insiders_installed() {
        found.push(LABEL_INSIDERS);
    }
    if cursor_installed() {
        found.push(LABEL_CURSOR);
    }
    if vscodium_installed() {
        found.push(LABEL_VSCODIUM);
    }
    if windsurf_installed() {
        found.push(LABEL_WINDSURF);
    }
    if antigravity_installed() {
        found.push(LABEL_ANTIGRAVITY);
    }
    found
}

pub fn discover_editors() -> Vec<&'static str> {
    let mut found = discover_installed();
    for label in SUPPORTED {
        if !found.contains(&label) && editor_has_user_data(label) {
            found.push(label);
        }
    }
    found
}

pub fn editor_has_user_data(label: &str) -> bool {
    if state_vscdb_path(label).is_some_and(|path| path.is_file()) {
        return true;
    }
    extensions_root(label).is_some_and(|path| path.is_dir())
}

pub fn save_commands_extension_installed(label: &str) -> bool {
    let Some(root) = extensions_root(label) else {
        return false;
    };
    let Ok(entries) = std::fs::read_dir(root) else {
        return false;
    };
    let prefix = "deepakgupta191199.save-commands-";
    entries.filter_map(Result::ok).any(|entry| {
        entry.path().is_dir()
            && entry
                .file_name()
                .to_string_lossy()
                .to_ascii_lowercase()
                .starts_with(prefix)
    })
}

pub fn hsk_extension_installed(label: &str) -> bool {
    let Some(root) = extensions_root(label) else {
        return false;
    };
    let pkg = root.join("harrix-notes-explorer-hsk").join("package.json");
    let Ok(text) = std::fs::read_to_string(pkg) else {
        return false;
    };
    let Ok(data) = serde_json::from_str::<serde_json::Value>(&text) else {
        return false;
    };
    data.get("name").and_then(|v| v.as_str()) == Some("harrix-notes-explorer-hsk")
        && data.get("publisher").and_then(|v| v.as_str()) == Some("local")
}

pub fn running_editor_names(labels: &[String]) -> Vec<String> {
    labels
        .iter()
        .filter(|label| process_image(label).is_some_and(is_process_running))
        .cloned()
        .collect()
}

pub fn is_process_running(image_name: &str) -> bool {
    if !cfg!(windows) {
        return false;
    }
    let out = crate::python::proc::run_argv(
        "tasklist",
        &[
            "/FI".into(),
            format!("IMAGENAME eq {image_name}"),
            "/NH".into(),
        ],
        None,
        &[],
        &[],
        Duration::from_secs(8),
    );
    out.text
        .to_ascii_lowercase()
        .contains(&image_name.to_ascii_lowercase())
}

pub fn cursor_running() -> bool {
    is_process_running("Cursor.exe")
}

fn which(name: &str) -> bool {
    let Ok(path) = std::env::var("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|dir| dir.join(name).is_file())
}

fn local_app_data() -> PathBuf {
    std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home_dir().join("AppData").join("Local"))
}

fn program_files() -> PathBuf {
    std::env::var("ProgramFiles")
        .or_else(|_| std::env::var("PROGRAMFILES"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(r"C:\Program Files"))
}

fn program_files_x86() -> PathBuf {
    std::env::var("ProgramFiles(x86)")
        .or_else(|_| std::env::var("PROGRAMFILES(X86)"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(r"C:\Program Files (x86)"))
}

fn any_file(paths: &[PathBuf]) -> bool {
    paths.iter().any(|path| path.is_file())
}

fn vscode_stable_installed() -> bool {
    which("code")
        || any_file(&[
            local_app_data()
                .join("Programs")
                .join("Microsoft VS Code")
                .join("Code.exe"),
            program_files().join("Microsoft VS Code").join("Code.exe"),
            program_files_x86()
                .join("Microsoft VS Code")
                .join("Code.exe"),
        ])
}

fn vscode_insiders_installed() -> bool {
    which("code-insiders")
        || any_file(&[
            local_app_data()
                .join("Programs")
                .join("Microsoft VS Code Insiders")
                .join("Code - Insiders.exe"),
            program_files()
                .join("Microsoft VS Code Insiders")
                .join("Code - Insiders.exe"),
            program_files_x86()
                .join("Microsoft VS Code Insiders")
                .join("Code - Insiders.exe"),
        ])
}

fn cursor_installed() -> bool {
    which("cursor")
        || any_file(&[
            local_app_data()
                .join("Programs")
                .join("cursor")
                .join("Cursor.exe"),
            program_files().join("Cursor").join("Cursor.exe"),
            program_files_x86().join("Cursor").join("Cursor.exe"),
        ])
}

fn vscodium_installed() -> bool {
    which("codium")
        || any_file(&[
            local_app_data()
                .join("Programs")
                .join("VSCodium")
                .join("VSCodium.exe"),
            program_files().join("VSCodium").join("VSCodium.exe"),
            program_files_x86().join("VSCodium").join("VSCodium.exe"),
        ])
}

fn windsurf_installed() -> bool {
    which("windsurf")
        || any_file(&[
            local_app_data()
                .join("Programs")
                .join("Windsurf")
                .join("Windsurf.exe"),
            local_app_data()
                .join("Programs")
                .join("windsurf")
                .join("Windsurf.exe"),
            program_files().join("Windsurf").join("Windsurf.exe"),
            program_files().join("windsurf").join("Windsurf.exe"),
            program_files_x86().join("Windsurf").join("Windsurf.exe"),
            program_files_x86().join("windsurf").join("Windsurf.exe"),
        ])
}

fn antigravity_installed() -> bool {
    which("antigravity")
        || any_file(&[
            local_app_data()
                .join("Programs")
                .join("Antigravity")
                .join("Antigravity.exe"),
            program_files().join("Antigravity").join("Antigravity.exe"),
            program_files_x86()
                .join("Antigravity")
                .join("Antigravity.exe"),
        ])
}

pub fn copy_tree(source: &Path, dest: &Path, ignore_tests: bool) -> Result<(), String> {
    copy_tree_inner(source, dest, ignore_tests)
}

pub fn zip_stamp() -> String {
    let (year, month, day, hour, minute, second) = local_parts();
    format!("{year:04}{month:02}{day:02}-{hour:02}{minute:02}{second:02}")
}

pub fn folder_stamp() -> String {
    let (year, month, day, hour, minute, second) = local_parts();
    format!("{year:04}-{month:02}-{day:02}_{hour:02}-{minute:02}-{second:02}")
}

pub fn iso_now() -> String {
    iso_text(local_parts())
}

/// Local ISO text of a file time, in seconds.
pub fn iso_from_time(time: std::time::SystemTime) -> String {
    iso_text(local_time(time))
}

/// Local date and time parts as ISO text with the UTC offset.
pub fn iso_text(parts: (u16, u16, u16, u16, u16, u16)) -> String {
    let (year, month, day, hour, minute, second) = parts;
    let offset = tz_offset_minutes();
    let sign = if offset >= 0 { '+' } else { '-' };
    let abs = offset.unsigned_abs();
    format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}{sign}{:02}:{:02}",
        abs / 60,
        abs % 60
    )
}

fn local_parts() -> (u16, u16, u16, u16, u16, u16) {
    #[cfg(windows)]
    {
        win_system_time(false)
    }
    #[cfg(not(windows))]
    {
        utc_parts()
    }
}

fn tz_offset_minutes() -> i32 {
    #[cfg(windows)]
    {
        let local = win_system_time(false);
        let utc = win_system_time(true);
        let local_min = civil_minutes(local);
        let utc_min = civil_minutes(utc);
        (local_min - utc_min) as i32
    }
    #[cfg(not(windows))]
    {
        0
    }
}

#[cfg(not(windows))]
fn utc_parts() -> (u16, u16, u16, u16, u16, u16) {
    time_parts(std::time::SystemTime::now(), 0)
}

/// Local date and time of `time`, with the present offset from UTC.
pub fn local_time(time: std::time::SystemTime) -> (u16, u16, u16, u16, u16, u16) {
    time_parts(time, i64::from(tz_offset_minutes()) * 60)
}

fn time_parts(time: std::time::SystemTime, offset: i64) -> (u16, u16, u16, u16, u16, u16) {
    let secs = time
        .duration_since(std::time::UNIX_EPOCH)
        .map(|item| item.as_secs() as i64)
        .unwrap_or(0)
        + offset;
    let (year, month, day) = civil_from_days(secs.div_euclid(86_400));
    let rem = secs.rem_euclid(86_400);
    (
        year,
        month,
        day,
        (rem / 3_600) as u16,
        ((rem % 3_600) / 60) as u16,
        (rem % 60) as u16,
    )
}

fn civil_minutes(parts: (u16, u16, u16, u16, u16, u16)) -> i64 {
    days_from_civil(parts.0, parts.1, parts.2) * 1_440
        + i64::from(parts.3) * 60
        + i64::from(parts.4)
}

pub(crate) fn days_from_civil(year: u16, month: u16, day: u16) -> i64 {
    let mut y = i64::from(year);
    let m = i64::from(month);
    let d = i64::from(day);
    y -= i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(days: i64) -> (u16, u16, u16) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + i64::from(m <= 2);
    (y as u16, m as u16, d as u16)
}

#[cfg(windows)]
fn win_system_time(utc: bool) -> (u16, u16, u16, u16, u16, u16) {
    #[repr(C)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    extern "system" {
        fn GetLocalTime(lp_system_time: *mut SystemTime);
        fn GetSystemTime(lp_system_time: *mut SystemTime);
    }
    let mut value = SystemTime {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe {
        if utc {
            GetSystemTime(&mut value);
        } else {
            GetLocalTime(&mut value);
        }
    }
    (
        value.year,
        value.month,
        value.day,
        value.hour,
        value.minute,
        value.second,
    )
}

fn copy_tree_inner(source: &Path, dest: &Path, ignore_tests: bool) -> Result<(), String> {
    std::fs::create_dir_all(dest).map_err(|err| err.to_string())?;
    let entries = std::fs::read_dir(source).map_err(|err| err.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|err| err.to_string())?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        // Files in `.git` are read-only, and the next install could not replace them.
        if name_str == ".git"
            || name_str == "node_modules"
            || name_str == ".biome"
            || name_str == "__pycache__"
            || name_str.ends_with(".pyc")
            || (ignore_tests && name_str.ends_with(".test.js"))
        {
            continue;
        }
        let from = entry.path();
        let to = dest.join(&name);
        if from.is_dir() {
            copy_tree_inner(&from, &to, ignore_tests)?;
        } else {
            std::fs::copy(&from, &to).map_err(|err| err.to_string())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_is_split_into_parts() {
        let time = std::time::UNIX_EPOCH + Duration::from_secs(951_782_400);
        assert_eq!(time_parts(time, 0), (2000, 2, 29, 0, 0, 0));
        assert_eq!(time_parts(time, -60), (2000, 2, 28, 23, 59, 0));
    }
}
