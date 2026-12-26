//! Install / update JDK 17 and Android SDK.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use super::gradle::{
    add_user_path_entry, broadcast_user_environment_change, default_android_sdk_root,
    default_portable_jdk_home, gradle_env, is_android_studio_installed, java_home_is_version_17,
    resolve_java17_home, set_user_environment_value, write_android_local_properties,
    write_android_sdk_licenses,
};
use super::proc;

const STUDIO_CHOICE: &str = "Android Studio (install or update via winget)";
const SDK_PACKAGES: &[&str] = &[
    "cmdline-tools;latest",
    "platform-tools",
    "platforms;android-35",
    "build-tools;35.0.0",
];
const TEMURIN_URL: &str = "https://github.com/adoptium/temurin17-binaries/releases/download/jdk-17.0.14%2B7/OpenJDK17U-jdk_x64_windows_hotspot_17.0.14_7.zip";
const CMDTOOLS_URL: &str =
    "https://dl.google.com/android/repository/commandlinetools-win-11076708_latest.zip";

pub fn studio_choice() -> &'static str {
    STUDIO_CHOICE
}

pub fn studio_hint() -> String {
    if is_android_studio_installed() {
        "Android Studio is already installed — checking the box runs winget upgrade.".into()
    } else {
        "Android Studio is optional — checking the box installs it via winget.".into()
    }
}

pub fn studio_default_checked() -> bool {
    is_android_studio_installed()
}

/// Run the full JDK / SDK / env / local.properties setup sequence.
pub fn run_setup(root: &Path, config: &Value, install_android_studio: bool) -> String {
    let android_dir = harrix_rslib::dev::get_project_root_from(root).join("android");
    if !android_dir.is_dir() {
        return format!("❌ android\\ folder not found at {}", android_dir.display());
    }
    let mut lines = Vec::new();
    match run_setup_inner(&android_dir, config, install_android_studio, &mut lines) {
        Ok(()) => {
            lines.push("✅ Android toolchain is ready.".into());
            lines.push("Restart the app (and terminals) so JAVA_HOME / ANDROID_HOME apply.".into());
        }
        Err(err) => lines.push(format!("❌ Android SDK setup failed: {err}")),
    }
    lines.join("\n")
}

fn run_setup_inner(
    android_dir: &Path,
    config: &Value,
    install_android_studio: bool,
    lines: &mut Vec<String>,
) -> Result<(), String> {
    let java_home = ensure_jdk17(config, lines)?;
    let sdk_root = default_android_sdk_root();
    ensure_cmdline_tools(&sdk_root, config, lines)?;
    install_sdk_packages(&sdk_root, &java_home, lines)?;
    if crate::job_cancel::cancelled() {
        return Err("cancelled by user.".into());
    }
    apply_user_environment(&java_home, &sdk_root, lines)?;
    lines.push("🔵 5/6 android/local.properties".into());
    let local_props =
        write_android_local_properties(android_dir, &sdk_root).map_err(|err| err.to_string())?;
    lines.push(format!("  Wrote {}", local_props.display()));
    if install_android_studio {
        ensure_android_studio(lines);
    }
    Ok(())
}

fn ensure_jdk17(config: &Value, lines: &mut Vec<String>) -> Result<String, String> {
    lines.push("🔵 1/6 JDK 17".into());
    if let Some(existing) = resolve_java17_home() {
        lines.push(format!("  JAVA_HOME: {existing}"));
        return Ok(existing);
    }
    let portable = default_portable_jdk_home();
    if !portable.join("bin").join("java.exe").is_file() {
        lines.push("  Downloading portable Temurin JDK 17...".into());
        let _ = std::fs::create_dir_all(portable.parent().unwrap_or(Path::new(".")));
        let zip_path = std::env::temp_dir().join("hsk-temurin17.zip");
        download(TEMURIN_URL, &zip_path, config)?;
        extract_zip(&zip_path, portable.parent().unwrap_or(Path::new(".")))?;
        let _ = std::fs::remove_file(&zip_path);
    }
    let mut java_home = portable.display().to_string();
    if !java_home_is_version_17(&java_home) {
        if let Some(found) = find_jdk17(portable.parent().unwrap_or(Path::new("."))) {
            java_home = found;
        }
    }
    if !java_home_is_version_17(&java_home) {
        return Err("JDK 17 not available after Temurin install.".into());
    }
    lines.push(format!("  JAVA_HOME: {java_home}"));
    Ok(java_home)
}

fn find_jdk17(parent: &Path) -> Option<String> {
    let entries = std::fs::read_dir(parent).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path.file_name()?.to_str()?;
        if name.starts_with("jdk-17") && path.join("bin").join("java.exe").is_file() {
            return Some(path.display().to_string());
        }
    }
    None
}

fn ensure_cmdline_tools(
    sdk_root: &Path,
    config: &Value,
    lines: &mut Vec<String>,
) -> Result<(), String> {
    lines.push("🔵 2/6 Android cmdline-tools".into());
    std::fs::create_dir_all(sdk_root).map_err(|err| err.to_string())?;
    let latest = sdk_root.join("cmdline-tools").join("latest");
    let sdkmanager = latest.join("bin").join("sdkmanager.bat");
    if sdkmanager.is_file() {
        lines.push(format!("  Already present: {}", sdkmanager.display()));
        return Ok(());
    }
    lines.push("  Downloading Android cmdline-tools...".into());
    let tmp = std::env::temp_dir().join(format!("hsk-cmdtools-{}", stamp()));
    std::fs::create_dir_all(&tmp).map_err(|err| err.to_string())?;
    let zip_path = tmp.join("commandlinetools-win.zip");
    download(CMDTOOLS_URL, &zip_path, config)?;
    let extract_dir = tmp.join("extract");
    std::fs::create_dir_all(&extract_dir).map_err(|err| err.to_string())?;
    extract_zip(&zip_path, &extract_dir)?;
    let source = if extract_dir.join("cmdline-tools").is_dir() {
        extract_dir.join("cmdline-tools")
    } else {
        find_sdkmanager(&extract_dir)
            .and_then(|path| path.parent()?.parent().map(Path::to_path_buf))
            .ok_or_else(|| "cmdline-tools zip did not contain sdkmanager.bat".to_string())?
    };
    copy_dir(&source, &latest)?;
    let _ = std::fs::remove_dir_all(&tmp);
    if !sdkmanager.is_file() {
        return Err(format!(
            "sdkmanager.bat missing at {}",
            sdkmanager.display()
        ));
    }
    lines.push(format!("  sdkmanager: {}", sdkmanager.display()));
    Ok(())
}

fn install_sdk_packages(
    sdk_root: &Path,
    java_home: &str,
    lines: &mut Vec<String>,
) -> Result<(), String> {
    lines.push(
        "🔵 3/6 SDK packages (update + ensure platform-tools, android-35, build-tools)".into(),
    );
    write_android_sdk_licenses(sdk_root).map_err(|err| err.to_string())?;
    let sdkmanager = sdk_root
        .join("cmdline-tools")
        .join("latest")
        .join("bin")
        .join("sdkmanager.bat");
    let mut env = gradle_env(java_home);
    env.retain(|(key, _)| key != "ANDROID_HOME" && key != "ANDROID_SDK_ROOT");
    env.push(("ANDROID_HOME".into(), sdk_root.display().to_string()));
    env.push(("ANDROID_SDK_ROOT".into(), sdk_root.display().to_string()));
    run_sdkmanager(
        &sdkmanager,
        sdk_root,
        &env,
        &["--update"],
        "sdkmanager --update",
        false,
        lines,
    )?;
    let mut args: Vec<&str> = SDK_PACKAGES.to_vec();
    run_sdkmanager(
        &sdkmanager,
        sdk_root,
        &env,
        &args,
        "sdkmanager packages",
        true,
        lines,
    )?;
    let _ = &mut args;
    lines.push("  SDK packages OK.".into());
    Ok(())
}

fn run_sdkmanager(
    sdkmanager: &Path,
    sdk_root: &Path,
    env: &[(String, String)],
    args: &[&str],
    label: &str,
    require_ok: bool,
    lines: &mut Vec<String>,
) -> Result<(), String> {
    lines.push(format!("  {label}..."));
    let sdk_arg = format!("--sdk_root={}", sdk_root.display());
    let mut argv = vec![sdk_arg.as_str()];
    argv.extend_from_slice(args);
    let out = proc::run(
        &sdkmanager.to_string_lossy(),
        &argv,
        Some(sdk_root),
        Some(env),
        Some(Duration::from_secs(1800)),
    );
    let text = out.text();
    if !text.is_empty() {
        lines.push(text);
    }
    if require_ok && !out.ok {
        return Err(format!("{label} failed with exit code {}", out.code));
    }
    if !out.ok {
        lines.push(format!("  {label} exited {} (continuing).", out.code));
    }
    Ok(())
}

fn apply_user_environment(
    java_home: &str,
    sdk_root: &Path,
    lines: &mut Vec<String>,
) -> Result<(), String> {
    lines.push("🔵 4/6 User environment variables".into());
    let sdk = sdk_root.display().to_string();
    set_user_environment_value("JAVA_HOME", java_home)?;
    set_user_environment_value("ANDROID_HOME", &sdk)?;
    set_user_environment_value("ANDROID_SDK_ROOT", &sdk)?;
    add_user_path_entry(&Path::new(java_home).join("bin").display().to_string());
    add_user_path_entry(&sdk_root.join("platform-tools").display().to_string());
    add_user_path_entry(&sdk_root.join("emulator").display().to_string());
    add_user_path_entry(
        &sdk_root
            .join("cmdline-tools")
            .join("latest")
            .join("bin")
            .display()
            .to_string(),
    );
    broadcast_user_environment_change();
    lines.push(format!("  JAVA_HOME={java_home}"));
    lines.push(format!("  ANDROID_HOME={sdk}"));
    Ok(())
}

fn ensure_android_studio(lines: &mut Vec<String>) {
    lines.push("🔵 6/6 Android Studio (optional)".into());
    let winget = which("winget");
    let Some(winget) = winget else {
        lines.push(
            "  winget not found; skip Android Studio. Install it later from Microsoft Store."
                .into(),
        );
        return;
    };
    let already = is_android_studio_installed();
    let verb = if already { "upgrade" } else { "install" };
    lines.push(format!("  Running winget {verb} Google.AndroidStudio..."));
    let out = proc::run(
        &winget,
        &[
            verb,
            "--id",
            "Google.AndroidStudio",
            "--accept-package-agreements",
            "--accept-source-agreements",
            "--disable-interactivity",
        ],
        None,
        None,
        Some(Duration::from_secs(1800)),
    );
    let text = out.text();
    if !text.is_empty() {
        lines.push(text.clone());
    }
    let lower = text.to_lowercase();
    if already
        && (lower.contains("no newer package versions are available")
            || lower.contains("no applicable upgrade found"))
    {
        lines.push("  Android Studio is already the latest version in winget.".into());
        return;
    }
    if !out.ok && !is_android_studio_installed() {
        lines.push(format!(
            "  Android Studio {verb} failed (winget exit {}).",
            out.code
        ));
        return;
    }
    lines.push(format!(
        "  Android Studio {verb} finished (or already satisfied)."
    ));
}

fn download(url: &str, dest: &Path, config: &Value) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err(format!("Invalid HTTPS URL: {url}"));
    }
    let mut request = ureq::get(url).header("User-Agent", "harrix-swiss-knife");
    if is_github_hosted(url) {
        if let Some(token) = github_token(config) {
            request = request.header("Authorization", &format!("Bearer {token}"));
        }
    }
    let mut response = request
        .config()
        .timeout_global(Some(Duration::from_secs(600)))
        .build()
        .call()
        .map_err(|err| err.to_string())?;
    let bytes = response
        .body_mut()
        .read_to_vec()
        .map_err(|err| err.to_string())?;
    if let Some(parent) = dest.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(dest, bytes).map_err(|err| err.to_string())
}

fn github_token(config: &Value) -> Option<String> {
    if let Ok(token) = std::env::var("GITHUB_TOKEN") {
        if let Some(normalized) = normalize_token(&token) {
            return Some(normalized);
        }
    }
    if let Some(token) = config
        .get("github_token")
        .and_then(Value::as_str)
        .and_then(normalize_token)
    {
        return Some(token);
    }
    let root = harrix_rslib::dev::get_project_root();
    let path = root.join("api-keys").join("github-token.txt");
    let text = std::fs::read_to_string(path).ok()?;
    text.lines().next().and_then(normalize_token)
}

fn normalize_token(raw: &str) -> Option<String> {
    let token = raw.trim();
    if token.is_empty() || token.starts_with("paste-your-") {
        None
    } else {
        Some(token.to_string())
    }
}

fn is_github_hosted(url: &str) -> bool {
    let host = url
        .trim_start_matches("https://")
        .split('/')
        .next()
        .unwrap_or("")
        .to_lowercase();
    host == "github.com"
        || host.ends_with(".github.com")
        || host == "githubusercontent.com"
        || host.ends_with(".githubusercontent.com")
}

fn extract_zip(zip_path: &Path, dest: &Path) -> Result<(), String> {
    let out = proc::run(
        "tar",
        &[
            "-xf",
            &zip_path.display().to_string(),
            "-C",
            &dest.display().to_string(),
        ],
        None,
        None,
        Some(Duration::from_secs(300)),
    );
    if out.ok {
        Ok(())
    } else {
        Err(out.text())
    }
}

fn copy_dir(source: &Path, dest: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dest).map_err(|err| err.to_string())?;
    for entry in std::fs::read_dir(source).map_err(|err| err.to_string())? {
        let entry = entry.map_err(|err| err.to_string())?;
        let from = entry.path();
        let to = dest.join(entry.file_name());
        if from.is_dir() {
            copy_dir(&from, &to)?;
        } else {
            std::fs::copy(&from, &to).map_err(|err| err.to_string())?;
        }
    }
    Ok(())
}

fn find_sdkmanager(dir: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_sdkmanager(&path) {
                return Some(found);
            }
        } else if path.file_name().and_then(|name| name.to_str()) == Some("sdkmanager.bat") {
            return Some(path);
        }
    }
    None
}

fn which(name: &str) -> Option<String> {
    let out = harrix_rslib::dev::run_command_text(
        &format!("where {name}"),
        true,
        None,
        None,
        Some(Duration::from_secs(10)),
    );
    out.lines().find_map(|line| {
        let path = PathBuf::from(line.trim().trim_matches('"'));
        path.is_file().then(|| path.display().to_string())
    })
}

fn stamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}
