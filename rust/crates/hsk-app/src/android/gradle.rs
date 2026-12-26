//! Android Gradle / JDK / SDK helpers matching Python `android_gradle.py`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::proc::{self, CmdOut};

pub const ANDROID_SDK_SETUP_HINT: &str =
    "Run Android → Install JDK and Android SDK, or `hsk android setup`.";
pub const GRADLE_DAEMON_CONNECT_HINT: &str = "Gradle daemon could not connect (often VPN/WireGuard or IPv6 on Windows). Retry the build, or run `gradlew --stop` then rebuild. HSK forces IPv4 for Gradle; disconnect VPN if it still fails.";
const GRADLE_PREFER_IPV4: &str = "-Djava.net.preferIPv4Stack=true";
const PORTABLE_TEMURIN_DIR_NAME: &str = "jdk-17.0.14+7";
const SDK_LICENSE_HASH: &str = "24333f8a63b6825ea9c5514f83c2829b004d1fee";
const SDK_PREVIEW_LICENSE_HASH: &str = "84831b9409646a918e30573bab4c9c91346d8abd";

/// Return whether `path` looks like an Android Gradle project.
pub fn is_android_project(path: &Path) -> bool {
    path.is_dir() && path.join("gradlew.bat").is_file()
}

/// Resolve Android SDK root from env, registry, or `%LOCALAPPDATA%\Android\Sdk`.
pub fn resolve_android_home() -> Option<String> {
    for value in [
        std::env::var("ANDROID_HOME").ok(),
        std::env::var("ANDROID_SDK_ROOT").ok(),
        windows_env_value("ANDROID_HOME"),
        windows_env_value("ANDROID_SDK_ROOT"),
    ]
    .into_iter()
    .flatten()
    {
        if Path::new(&value).is_dir() {
            return Some(value);
        }
    }
    let default_sdk = default_android_sdk_root();
    default_sdk
        .is_dir()
        .then(|| default_sdk.display().to_string())
}

/// Resolve a JDK home from process/user/machine env or known install paths.
pub fn resolve_java_home() -> Option<String> {
    java_home_candidates()
        .into_iter()
        .find_map(|candidate| valid_java_home(&candidate))
}

/// Resolve a JDK 17 home from env or known install paths.
pub fn resolve_java17_home() -> Option<String> {
    java_home_candidates().into_iter().find_map(|candidate| {
        let home = valid_java_home(&candidate)?;
        java_home_is_version_17(&home).then_some(home)
    })
}

pub fn default_android_sdk_root() -> PathBuf {
    local_app_data().join("Android").join("Sdk")
}

pub fn default_portable_jdk_home() -> PathBuf {
    local_app_data()
        .join("Java")
        .join(PORTABLE_TEMURIN_DIR_NAME)
}

pub fn android_studio_install_path() -> PathBuf {
    let program_files =
        std::env::var("PROGRAMFILES").unwrap_or_else(|_| r"C:\Program Files".into());
    PathBuf::from(program_files)
        .join("Android")
        .join("Android Studio")
        .join("bin")
        .join("studio64.exe")
}

pub fn is_android_studio_installed() -> bool {
    android_studio_install_path().is_file()
}

pub fn java_home_is_version_17(java_home: &str) -> bool {
    let java_exe = Path::new(java_home).join("bin").join("java.exe");
    if !java_exe.is_file() {
        return false;
    }
    let out = proc::run(
        &java_exe.to_string_lossy(),
        &["-version"],
        None,
        None,
        Some(Duration::from_secs(15)),
    );
    is_java_version_17_output(&format!("{}\n{}", out.stdout, out.stderr))
}

pub fn is_java_version_17_output(text: &str) -> bool {
    text.contains("version \"17.") || text.contains("version \"17\"")
}

pub fn valid_java_home(path: &str) -> Option<String> {
    let root = PathBuf::from(path.trim().trim_matches('"'));
    root.join("bin")
        .join("java.exe")
        .is_file()
        .then(|| root.display().to_string())
}

/// Run one Gradle task via `gradlew.bat`.
pub fn run_gradle(android_dir: &Path, java_home: &str, task: &str) -> CmdOut {
    let gradlew = android_dir.join("gradlew.bat");
    let env = gradle_env(java_home);
    proc::run(
        &gradlew.to_string_lossy(),
        &[task],
        Some(android_dir),
        Some(&env),
        Some(Duration::from_secs(1800)),
    )
}

pub fn gradle_env(java_home: &str) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> = std::env::vars().collect();
    set_env(&mut env, "JAVA_HOME", java_home);
    let java_bin = Path::new(java_home).join("bin").display().to_string();
    let path = get_env(&env, "PATH");
    let mut parts = vec![java_bin];
    parts.extend(
        path.split(';')
            .filter(|part| !part.is_empty())
            .map(ToOwned::to_owned),
    );
    set_env(&mut env, "PATH", &parts.join(";"));
    if let Some(android_home) = resolve_android_home() {
        set_env(&mut env, "ANDROID_HOME", &android_home);
        set_env(&mut env, "ANDROID_SDK_ROOT", &android_home);
    }
    let tool_opts = append_jvm_opt(&get_env(&env, "JAVA_TOOL_OPTIONS"), GRADLE_PREFER_IPV4);
    let gradle_opts = append_jvm_opt(&get_env(&env, "GRADLE_OPTS"), GRADLE_PREFER_IPV4);
    set_env(&mut env, "JAVA_TOOL_OPTIONS", &tool_opts);
    set_env(&mut env, "GRADLE_OPTS", &gradle_opts);
    env
}

pub fn find_built_apks(android_dir: &Path, variant: &str) -> Vec<PathBuf> {
    let out_dir = android_dir
        .join("app")
        .join("build")
        .join("outputs")
        .join("apk")
        .join(variant);
    if !out_dir.is_dir() {
        return Vec::new();
    }
    let mut apks = Vec::new();
    collect_apks(&out_dir, &mut apks);
    apks.sort_by_key(|path| {
        std::cmp::Reverse(path.metadata().and_then(|meta| meta.modified()).ok())
    });
    apks
}

pub fn find_built_apk(
    android_dir: &Path,
    variant: &str,
    preferred_abi: Option<&str>,
) -> Option<PathBuf> {
    let apks = find_built_apks(android_dir, variant);
    if apks.is_empty() {
        return None;
    }
    if let Some(abi) = preferred_abi {
        let needle = abi.to_lowercase();
        if let Some(found) = apks.iter().find(|apk| apk_haystack(apk).contains(&needle)) {
            return Some(found.clone());
        }
    }
    if let Some(found) = apks
        .iter()
        .find(|apk| apk_haystack(apk).contains("universal"))
    {
        return Some(found.clone());
    }
    apks.into_iter().next()
}

pub fn write_android_local_properties(
    android_dir: &Path,
    sdk_root: &Path,
) -> std::io::Result<PathBuf> {
    // Gradle cannot read the `\\?\` form that `canonicalize` returns.
    let resolved = sdk_root
        .canonicalize()
        .unwrap_or_else(|_| sdk_root.to_path_buf());
    let sdk_dir = crate::icons_catalog::plain_path(&resolved)
        .display()
        .to_string()
        .replace('\\', "\\\\");
    let path = crate::icons_catalog::plain_path(android_dir).join("local.properties");
    std::fs::write(&path, format!("sdk.dir={sdk_dir}\n"))?;
    Ok(path)
}

pub fn write_android_sdk_licenses(sdk_root: &Path) -> std::io::Result<()> {
    let licenses = sdk_root.join("licenses");
    std::fs::create_dir_all(&licenses)?;
    std::fs::write(licenses.join("android-sdk-license"), SDK_LICENSE_HASH)?;
    std::fs::write(
        licenses.join("android-sdk-preview-license"),
        SDK_PREVIEW_LICENSE_HASH,
    )?;
    Ok(())
}

pub fn set_user_environment_value(name: &str, value: &str) -> Result<(), String> {
    let out = proc::run(
        "reg",
        &[
            "add",
            r"HKCU\Environment",
            "/v",
            name,
            "/t",
            "REG_EXPAND_SZ",
            "/d",
            value,
            "/f",
        ],
        None,
        None,
        Some(Duration::from_secs(15)),
    );
    if !out.ok {
        return Err(out.text());
    }
    std::env::set_var(name, value);
    Ok(())
}

pub fn add_user_path_entry(entry: &str) {
    let current = windows_user_env_value("Path").unwrap_or_default();
    let updated = path_with_user_entry(&current, entry);
    if updated != current {
        let _ = set_user_environment_value("Path", &updated);
    }
    let process_path = std::env::var("PATH").unwrap_or_default();
    std::env::set_var("PATH", path_with_user_entry(&process_path, entry));
}

pub fn path_with_user_entry(user_path: &str, entry: &str) -> String {
    let parts: Vec<&str> = user_path
        .split(';')
        .filter(|part| !part.is_empty())
        .collect();
    let entry_key = entry.trim_end_matches('\\').to_lowercase();
    if parts
        .iter()
        .any(|part| part.trim_end_matches('\\').to_lowercase() == entry_key)
    {
        return user_path.to_string();
    }
    if user_path.trim().is_empty() {
        return entry.to_string();
    }
    format!("{};{}", user_path.trim_end_matches(';'), entry)
}

pub fn broadcast_user_environment_change() {
    let _ = proc::run(
        "powershell",
        &[
            "-NoProfile",
            "-Command",
            "Add-Type -Namespace Win32 -Name Native -MemberDefinition '[DllImport(\"user32.dll\", CharSet=CharSet.Unicode)] public static extern IntPtr SendMessageTimeout(IntPtr hWnd, uint Msg, UIntPtr wParam, string lParam, uint fuFlags, uint uTimeout, out UIntPtr lpdwResult);'; $r=[UIntPtr]::Zero; [Win32.Native]::SendMessageTimeout([IntPtr]0xffff, 0x1A, [UIntPtr]::Zero, 'Environment', 2, 5000, [ref]$r) | Out-Null",
        ],
        None,
        None,
        Some(Duration::from_secs(10)),
    );
}

pub fn windows_env_value(name: &str) -> Option<String> {
    windows_user_env_value(name).or_else(|| {
        query_reg(
            r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
            name,
        )
    })
}

pub fn windows_user_env_value(name: &str) -> Option<String> {
    query_reg(r"HKCU\Environment", name)
}

fn query_reg(key: &str, name: &str) -> Option<String> {
    let out = proc::run(
        "reg",
        &["query", key, "/v", name],
        None,
        None,
        Some(Duration::from_secs(10)),
    );
    if !out.ok {
        return None;
    }
    for line in out.stdout.lines() {
        let trimmed = line.trim();
        if !trimmed.to_lowercase().starts_with(&name.to_lowercase()) {
            continue;
        }
        for marker in ["REG_EXPAND_SZ", "REG_SZ"] {
            if let Some((_, value)) = trimmed.split_once(marker) {
                let text = value.trim();
                if !text.is_empty() {
                    return Some(text.to_string());
                }
            }
        }
    }
    None
}

fn java_home_candidates() -> Vec<String> {
    let mut candidates = Vec::new();
    if let Ok(value) = std::env::var("JAVA_HOME") {
        if !value.is_empty() {
            candidates.push(value);
        }
    }
    if let Some(value) = windows_env_value("JAVA_HOME") {
        candidates.push(value);
    }
    let local_java = local_app_data().join("Java");
    if local_java.is_dir() {
        let mut found: Vec<_> = std::fs::read_dir(&local_java)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("jdk-17"))
            })
            .collect();
        found.sort();
        found.reverse();
        candidates.extend(found.into_iter().map(|path| path.display().to_string()));
    }
    let microsoft = PathBuf::from(r"C:\Program Files\Microsoft");
    if microsoft.is_dir() {
        let mut found: Vec<_> = std::fs::read_dir(&microsoft)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("jdk-17"))
            })
            .collect();
        found.sort();
        found.reverse();
        candidates.extend(found.into_iter().map(|path| path.display().to_string()));
    }
    candidates.push(r"C:\Program Files\Android\Android Studio\jbr".into());
    candidates
}

fn collect_apks(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_apks(&path, out);
        } else if path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("apk"))
            && !path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("")
                .to_lowercase()
                .contains("unsigned")
        {
            out.push(path);
        }
    }
}

fn apk_haystack(apk: &Path) -> String {
    format!(
        "{}/{}",
        apk.parent()
            .and_then(|parent| parent.file_name())
            .and_then(|name| name.to_str())
            .unwrap_or(""),
        apk.file_name().and_then(|name| name.to_str()).unwrap_or("")
    )
    .to_lowercase()
}

fn append_jvm_opt(existing: &str, option: &str) -> String {
    let current = existing.trim();
    if current.split_whitespace().any(|part| part == option) {
        return current.to_string();
    }
    if current.is_empty() {
        option.to_string()
    } else {
        format!("{current} {option}")
    }
}

fn set_env(env: &mut Vec<(String, String)>, key: &str, value: &str) {
    if let Some((_, slot)) = env
        .iter_mut()
        .find(|(name, _)| name.eq_ignore_ascii_case(key))
    {
        *slot = value.to_string();
    } else {
        env.push((key.to_string(), value.to_string()));
    }
}

fn get_env(env: &[(String, String)], key: &str) -> String {
    env.iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(key))
        .map(|(_, value)| value.clone())
        .unwrap_or_default()
}

fn local_app_data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}
