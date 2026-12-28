//! Shared `adb` helpers matching Python `actions/common/adb.py`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::gradle::resolve_android_home;
use super::proc::{self, CmdOut};

const ADB_TIMEOUT: Duration = Duration::from_secs(120);

/// Resolve `adb.exe` from Android SDK or PATH (`h.dev.run_command` → rslib).
pub fn resolve_adb() -> Option<PathBuf> {
    if let Some(home) = resolve_android_home() {
        let candidate = PathBuf::from(home).join("platform-tools").join("adb.exe");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    let which = harrix_rslib::dev::run_command_text(
        "where adb",
        true,
        None,
        None,
        Some(Duration::from_secs(10)),
    );
    which.lines().find_map(|line| {
        let path = PathBuf::from(line.trim().trim_matches('"'));
        path.is_file().then_some(path)
    })
}

/// Resolve `emulator.exe` from Android SDK or PATH.
pub fn resolve_emulator() -> Option<PathBuf> {
    if let Some(home) = resolve_android_home() {
        let candidate = PathBuf::from(home).join("emulator").join("emulator.exe");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    let which = harrix_rslib::dev::run_command_text(
        "where emulator",
        true,
        None,
        None,
        Some(Duration::from_secs(10)),
    );
    which.lines().find_map(|line| {
        let path = PathBuf::from(line.trim().trim_matches('"'));
        path.is_file().then_some(path)
    })
}

/// Return `(authorized, unauthorized, combined_output)` from `adb devices`.
pub fn list_adb_device_states(adb: &Path) -> (Vec<String>, Vec<String>, String) {
    let out = run_adb(adb, &["devices"]);
    let combined = out.text();
    if !out.ok {
        return (Vec::new(), Vec::new(), combined);
    }
    let mut authorized = Vec::new();
    let mut unauthorized = Vec::new();
    for raw in out.stdout.lines() {
        let stripped = raw.trim();
        if stripped.is_empty() || stripped.starts_with("List of devices") {
            continue;
        }
        let mut parts = stripped.split_whitespace();
        let Some(serial) = parts.next() else { continue };
        let Some(state) = parts.next() else { continue };
        if state == "device" {
            authorized.push(serial.to_string());
        } else if state == "unauthorized" {
            unauthorized.push(serial.to_string());
        }
    }
    (authorized, unauthorized, String::new())
}

pub fn adb_shell_getprop(adb: &Path, serial: &str, prop: &str) -> Option<String> {
    let out = run_adb(adb, &["-s", serial, "shell", "getprop", prop]);
    if !out.ok {
        return None;
    }
    let value = out.stdout.trim();
    (!value.is_empty()).then(|| value.to_string())
}

pub fn adb_pull(adb: &Path, serial: &str, remote: &str, local: &Path) -> CmdOut {
    if let Some(parent) = local.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    run_adb(
        adb,
        &["-s", serial, "pull", remote, &local.display().to_string()],
    )
}

pub fn adb_push(adb: &Path, serial: &str, local: &Path, remote: &str) -> CmdOut {
    run_adb(
        adb,
        &["-s", serial, "push", &local.display().to_string(), remote],
    )
}

pub fn run_adb(adb: &Path, args: &[&str]) -> CmdOut {
    proc::run(&adb.to_string_lossy(), args, None, None, Some(ADB_TIMEOUT))
}

pub fn list_avd_names(emulator: &Path) -> Vec<String> {
    let out = proc::run(
        &emulator.to_string_lossy(),
        &["-list-avds"],
        None,
        None,
        Some(Duration::from_secs(30)),
    );
    if !out.ok {
        return Vec::new();
    }
    out.stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

pub fn emulator_avd_name(adb: &Path, serial: &str) -> Option<String> {
    if !serial.starts_with("emulator-") {
        return None;
    }
    let out = run_adb(adb, &["-s", serial, "emu", "avd", "name"]);
    if !out.ok {
        return None;
    }
    out.stdout.lines().find_map(|line| {
        let stripped = line.trim();
        (!stripped.is_empty() && stripped != "OK").then(|| stripped.to_string())
    })
}
