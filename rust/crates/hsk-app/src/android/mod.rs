//! Native Android tray actions — Python `actions/android` parity.

mod adb;
mod backup;
mod devices;
pub(crate) mod dialogs;
mod gradle;
pub(crate) mod proc;
mod quest;
mod saves;
mod setup;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui_kit::*;
use serde_json::Value;

use adb::{
    adb_shell_getprop, emulator_avd_name, list_adb_device_states, list_avd_names, resolve_adb,
    resolve_emulator, run_adb,
};
use devices::{format_adb_device_label, read_adb_device_display_name};
use dialogs::{BuildChoice, DialogResult};
use gradle::{
    find_built_apk, find_built_apks, is_android_project, resolve_android_home, resolve_java_home,
    run_gradle, ANDROID_SDK_SETUP_HINT, GRADLE_DAEMON_CONNECT_HINT,
};

const FORMAT_TITLE: &str = "Format Android code in …";
const CHECK_TITLE: &str = "Check Android code in …";
const BUILD_TITLE: &str = "Build Android APK in …";
const SETUP_TITLE: &str = "Install / Update JDK and Android SDK";
const SAVES_TITLE: &str = "Beat Saber saves…";
const QUEST_TITLE: &str = "Backup Quest screenshots…";

/// Run one Android catalog action. Returns `false` when `action_id` is not Android.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return false;
    };
    let root = globals.project_root();
    let dark = globals.dark();
    match action_id {
        "OnAndroidFormat" => {
            start_gradle_action(cx, root, dark, FORMAT_TITLE, "spotlessApply");
            true
        }
        "OnAndroidCheck" => {
            start_gradle_action(cx, root, dark, CHECK_TITLE, "qualityCheck");
            true
        }
        "OnAndroidBuild" => {
            start_build(cx, root, dark);
            true
        }
        "OnAndroidSetupSdk" => {
            start_setup(cx, root, dark);
            true
        }
        "OnBeatSaberSaves" => {
            start_saves(cx, root, dark);
            true
        }
        "OnBackupQuestScreenshots" => {
            start_quest(cx, root, dark);
            true
        }
        _ => false,
    }
}

pub(crate) fn collect_install_targets(root: &Path) -> Vec<(String, String)> {
    let config = crate::config::load_app_config(root).unwrap_or(Value::Null);
    collect_targets(&config)
        .into_iter()
        .map(|target| (target.label, target.id))
        .collect()
}

#[derive(Clone)]
struct InstallTarget {
    kind: &'static str,
    key: String,
    label: String,
    serial: Option<String>,
    id: String,
}

fn start_gradle_action(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    title: &'static str,
    task: &'static str,
) {
    if !cfg!(windows) {
        show(
            cx,
            dark,
            title,
            "❌ This action is only available on Windows.",
        );
        return;
    }
    let folders = cfg_list(&root, "paths_android_projects");
    let default_path = cfg_str(&root, "path_github");
    dialogs::open_choice(
        cx,
        dark,
        "📁 Select folder …",
        "Folders",
        dialogs::folder_choices(&folders),
        0,
        move |cx, result| {
            let DialogResult::Choice(index) = result else {
                return;
            };
            let items = dialogs::folder_choices(&folders);
            let Some(item) = items.get(index) else {
                return;
            };
            if dialogs::is_select_folder(&item.label) {
                pick_folder(cx, default_path.clone(), move |cx, folder| {
                    run_gradle_folder(cx, dark, title, task, folder);
                });
                return;
            }
            run_gradle_folder(
                cx,
                dark,
                title,
                task,
                PathBuf::from(dialogs::strip_folder_prefix(&item.label)),
            );
        },
    );
}

fn run_gradle_folder(
    cx: &mut App,
    dark: bool,
    title: &'static str,
    task: &'static str,
    android_dir: PathBuf,
) {
    if let Some(error) = preflight(&android_dir) {
        show(cx, dark, title, &error);
        return;
    }
    let java_home = resolve_java_home().expect("preflight checked JAVA_HOME");
    show_bg(cx, dark, title, move || {
        run_quality_or_format(&android_dir, &java_home, task)
    });
}

fn run_quality_or_format(android_dir: &Path, java_home: &str, task: &str) -> String {
    let mut lines = vec![
        format!("🔵 Starting {task} in {}", android_dir.display()),
        format!("$ JAVA_HOME={java_home}"),
        format!("$ \"{}\" {task}", android_dir.join("gradlew.bat").display()),
    ];
    let out = run_gradle(android_dir, java_home, task);
    let text = out.text();
    if !text.is_empty() {
        lines.push(text.clone());
    }
    if !out.ok {
        lines.push(format!("❌ {task} failed (exit code {}).", out.code));
        if text.contains("Could not connect to the Gradle daemon") {
            lines.push(format!("Hint: {GRADLE_DAEMON_CONNECT_HINT}"));
        } else {
            lines.push(format!("Hint: {ANDROID_SDK_SETUP_HINT}"));
        }
    } else if task == "qualityCheck" {
        lines.push("✅ qualityCheck completed (spotlessCheck, detekt, lintDebug).".into());
    } else {
        lines.push("✅ spotlessApply completed.".into());
    }
    lines.join("\n")
}

fn start_setup(cx: &mut App, root: PathBuf, dark: bool) {
    if !cfg!(windows) {
        show(
            cx,
            dark,
            SETUP_TITLE,
            "❌ This action is only available on Windows.",
        );
        return;
    }
    let android_dir = harrix_rslib::dev::get_project_root_from(&root).join("android");
    if !android_dir.is_dir() {
        show(
            cx,
            dark,
            SETUP_TITLE,
            &format!("❌ android\\ folder not found at {}", android_dir.display()),
        );
        return;
    }
    let prompt = format!(
        "JDK 17 and the Android SDK are always installed or refreshed (sdkmanager --update + required packages).\n\n{}",
        setup::studio_hint()
    );
    dialogs::open_checkbox(
        cx,
        dark,
        SETUP_TITLE,
        &prompt,
        setup::studio_choice(),
        setup::studio_default_checked(),
        move |cx, result| {
            let DialogResult::Checkbox(want_studio) = result else {
                return;
            };
            let root = root.clone();
            show_bg(cx, dark, SETUP_TITLE, move || {
                let config = crate::config::load_app_config(&root).unwrap_or(Value::Null);
                setup::run_setup(&root, &config, want_studio)
            });
        },
    );
}

fn start_build(cx: &mut App, root: PathBuf, dark: bool) {
    if !cfg!(windows) {
        show(
            cx,
            dark,
            BUILD_TITLE,
            "❌ This action is only available on Windows.",
        );
        return;
    }
    let root_bg = root.clone();
    cx.spawn(async move |cx| {
        let (folders, devices, release) = cx
            .background_executor()
            .spawn(async move {
                let folders = {
                    let mut items = vec!["📁 Select folder …".to_string()];
                    items.extend(
                        cfg_list(&root_bg, "paths_android_projects")
                            .into_iter()
                            .map(|folder| format!("📁 {folder}")),
                    );
                    items
                };
                let devices = collect_install_targets(&root_bg);
                let release = cfg_str(&root_bg, "android_build_variant")
                    .eq_ignore_ascii_case("release")
                    || cfg_str(&root_bg, "android_build_variant").is_empty();
                (folders, devices, release)
            })
            .await;
        let _ = cx.update(|cx| {
            dialogs::open_build(
                cx,
                dark,
                root.clone(),
                folders,
                devices,
                release,
                move |cx, result| {
                    let DialogResult::Build(choice) = result else {
                        return;
                    };
                    finish_build_choice(cx, root.clone(), dark, choice);
                },
            );
        });
    })
    .detach();
}

fn finish_build_choice(cx: &mut App, root: PathBuf, dark: bool, choice: BuildChoice) {
    persist_variant(&root, choice.release);
    let folders = {
        let mut items = vec!["📁 Select folder …".to_string()];
        items.extend(
            cfg_list(&root, "paths_android_projects")
                .into_iter()
                .map(|folder| format!("📁 {folder}")),
        );
        items
    };
    let devices = collect_install_targets(&root);
    let target = devices
        .get(choice.device_index)
        .map(|item| item.1.clone())
        .unwrap_or_else(|| "apk_folder:outputs".into());
    if choice.build_all {
        let projects = configured_projects(&root);
        if projects.is_empty() {
            show(
                cx,
                dark,
                BUILD_TITLE,
                "❌ No valid Android projects in paths_android_projects.",
            );
            return;
        }
        run_build_projects(cx, dark, root, projects, choice.release, target);
        return;
    }
    let label = folders
        .get(choice.folder_index)
        .cloned()
        .unwrap_or_default();
    if dialogs::is_select_folder(&label) {
        let default_path = cfg_str(&root, "path_github");
        pick_folder(cx, default_path, move |cx, folder| {
            run_build_projects(cx, dark, root, vec![folder], choice.release, target);
        });
        return;
    }
    let folder = PathBuf::from(dialogs::strip_folder_prefix(&label));
    run_build_projects(cx, dark, root, vec![folder], choice.release, target);
}

fn run_build_projects(
    cx: &mut App,
    dark: bool,
    root: PathBuf,
    projects: Vec<PathBuf>,
    release: bool,
    target_id: String,
) {
    if resolve_android_home().is_none()
        && !projects
            .iter()
            .any(|project| project.join("local.properties").is_file())
    {
        show(
            cx,
            dark,
            BUILD_TITLE,
            &format!(
                "❌ Android SDK not configured. {ANDROID_SDK_SETUP_HINT} Or set ANDROID_HOME and create local.properties in the project."
            ),
        );
        return;
    }
    let Some(java_home) = resolve_java_home() else {
        show(
            cx,
            dark,
            BUILD_TITLE,
            &format!("❌ JAVA_HOME is not set and no JDK 17 was found. {ANDROID_SDK_SETUP_HINT} Then restart the app."),
        );
        return;
    };
    let variant = if release { "release" } else { "debug" };
    show_bg(cx, dark, BUILD_TITLE, move || {
        let config = crate::config::load_app_config(&root).unwrap_or(Value::Null);
        let mut lines = vec![format!(
            "🔵 Build variant: {variant} ({}) — tray dialog",
            if release {
                "assembleRelease"
            } else {
                "assembleDebug"
            }
        )];
        let outcome = run_projects_build(
            &config, &projects, variant, &java_home, &target_id, &mut lines,
        );
        if outcome.open_folder {
            if let Some(folder) = outcome.folder {
                match harrix_rslib::file::open_file_or_folder(&folder) {
                    Ok(()) => lines.push(format!("📂 Opened APK folder: {}", folder.display())),
                    Err(err) => lines.push(format!("⚠️ Could not open APK folder: {err}")),
                }
            }
        }
        lines.join("\n")
    });
}

struct BuildOutcome {
    open_folder: bool,
    folder: Option<PathBuf>,
}

fn run_projects_build(
    config: &Value,
    projects: &[PathBuf],
    variant: &str,
    java_home: &str,
    target_id: &str,
    lines: &mut Vec<String>,
) -> BuildOutcome {
    let total = projects.len();
    if total > 1 {
        lines.push(format!(
            "🔵 Building {total} Android project(s) sequentially…"
        ));
    }
    let mut failed = Vec::new();
    let mut last_folder = None;
    let mut open_folder = false;
    let targets = collect_targets(config);
    let target = targets.iter().find(|item| item.id == target_id).cloned();
    for (index, project) in projects.iter().enumerate() {
        if total > 1 {
            lines.push(format!(
                "\n=== [{}/{}] {} ({}) ===",
                index + 1,
                total,
                project
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or(""),
                project.display()
            ));
        }
        match run_one_build(project, variant, java_home, target.as_ref(), lines) {
            Ok((folder, export)) => {
                last_folder = Some(folder);
                open_folder |= export;
            }
            Err(()) => failed.push(
                project
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("project")
                    .to_string(),
            ),
        }
    }
    if total > 1 {
        if failed.is_empty() {
            lines.push(format!(
                "\n✅ All Android projects built ({total}/{total})."
            ));
        } else {
            lines.push(format!(
                "\n❌ Build failed in {} project(s): {}",
                failed.len(),
                failed.join(", ")
            ));
        }
    }
    BuildOutcome {
        open_folder,
        folder: last_folder,
    }
}

fn run_one_build(
    android_dir: &Path,
    variant: &str,
    java_home: &str,
    target: Option<&InstallTarget>,
    lines: &mut Vec<String>,
) -> Result<(PathBuf, bool), ()> {
    if !is_android_project(android_dir) {
        lines.push(format!(
            "❌ {} is not an Android project (no gradlew.bat)",
            android_dir.display()
        ));
        return Err(());
    }
    let task = if variant == "release" {
        "assembleRelease"
    } else {
        "assembleDebug"
    };
    lines.push(format!("🔵 Starting {task} in {}", android_dir.display()));
    lines.push(format!("$ JAVA_HOME={java_home}"));
    lines.push(format!(
        "$ \"{}\" {task}",
        android_dir.join("gradlew.bat").display()
    ));
    let out = run_gradle(android_dir, java_home, task);
    let text = out.text();
    if !text.is_empty() {
        lines.push(text.clone());
    }
    if !out.ok {
        lines.push(format!("❌ {task} failed (exit code {}).", out.code));
        if text.contains("Could not connect to the Gradle daemon") {
            lines.push(format!("Hint: {GRADLE_DAEMON_CONNECT_HINT}"));
        } else if text.contains("JAVA_HOME") {
            lines.push(format!(
                "Hint: set JAVA_HOME or {ANDROID_SDK_SETUP_HINT} Then restart the app."
            ));
        } else {
            lines.push(format!("Hint: {ANDROID_SDK_SETUP_HINT}"));
        }
        return Err(());
    }
    let apks = find_built_apks(android_dir, variant);
    if apks.is_empty() {
        let expected = android_dir
            .join("app")
            .join("build")
            .join("outputs")
            .join("apk")
            .join(variant);
        lines.push(format!(
            "❌ {task} finished but no APK found in {}",
            expected.display()
        ));
        return Err(());
    }
    for apk in &apks {
        lines.push(format!("✅ APK: {}", apk.display()));
    }
    let variant_root = android_dir
        .join("app")
        .join("build")
        .join("outputs")
        .join("apk")
        .join(variant);
    let folder = if variant_root.is_dir() {
        variant_root
    } else {
        apks[0].parent().unwrap_or(android_dir).to_path_buf()
    };
    if target.is_some_and(|item| item.kind == "apk_folder") {
        lines.push(format!(
            "🔵 APKs only — skipped device install. Outputs: {}",
            folder.display()
        ));
        return Ok((folder, true));
    }
    install_apk(&apks[0], android_dir, variant, target, lines);
    Ok((folder, false))
}

fn install_apk(
    apk_path: &Path,
    android_dir: &Path,
    variant: &str,
    target: Option<&InstallTarget>,
    lines: &mut Vec<String>,
) {
    if target.is_some_and(|item| item.kind == "apk_folder") {
        lines.push("🔵 APKs only — skipped device install.".into());
        return;
    }
    let Some(adb) = resolve_adb() else {
        lines.push(
            "🔵 adb not found - APK not installed (install platform-tools / Android SDK setup)."
                .into(),
        );
        return;
    };
    let Some(serial) = ensure_install_serial(&adb, target, lines) else {
        return;
    };
    let prefs = device_abi_preferences(&adb, &serial);
    let preferred = prefs.first().map(String::as_str);
    let mut install_apk = apk_path.to_path_buf();
    if let Some(matched) = find_built_apk(android_dir, variant, preferred) {
        install_apk = matched;
        if let Some(abi) = preferred {
            lines.push(format!(
                "🔵 Device ABI preference: {} → {}",
                prefs.join(", "),
                install_apk
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("")
            ));
            let _ = abi;
        }
    }
    let install_arg = install_apk.display().to_string();
    lines.push(format!(
        "$ {} -s {serial} install -r {install_arg}",
        adb.display()
    ));
    let out = run_adb(&adb, &["-s", &serial, "install", "-r", &install_arg]);
    let text = out.text();
    if !text.is_empty() {
        lines.push(text);
    }
    if !out.ok {
        lines.push(format!("❌ adb install failed (exit code {}).", out.code));
        lines.push(
            "Hint: enable USB debugging and Install via USB on the phone (see DEVELOPMENT.md → Android → phone setup)."
                .into(),
        );
        return;
    }
    lines.push(format!("✅ Installed on {serial}"));
}

fn ensure_install_serial(
    adb: &Path,
    target: Option<&InstallTarget>,
    lines: &mut Vec<String>,
) -> Option<String> {
    let Some(target) = target else {
        return wait_for_adb_device(adb, lines).into_iter().next();
    };
    if target.kind == "apk_folder" {
        return None;
    }
    if target.kind == "adb" {
        let serial = target.serial.clone().unwrap_or_else(|| target.key.clone());
        let (authorized, unauthorized, output) = list_adb_device_states(adb);
        if !output.is_empty() {
            lines.push(output);
        }
        if authorized.iter().any(|item| item == &serial) {
            return Some(serial);
        }
        if unauthorized.iter().any(|item| item == &serial) {
            return wait_for_specific_adb_device(adb, &serial, lines);
        }
        lines.push(format!("❌ Selected adb device not connected: {serial}"));
        return None;
    }
    if let Some(serial) = find_running_avd_serial(adb, &target.key) {
        return Some(serial);
    }
    if !start_avd(&target.key, lines) {
        return None;
    }
    wait_for_avd_boot(adb, &target.key, lines)
}

fn wait_for_adb_device(adb: &Path, lines: &mut Vec<String>) -> Vec<String> {
    let (authorized, unauthorized, output) = list_adb_device_states(adb);
    if !output.is_empty() {
        lines.push(output);
    }
    if !authorized.is_empty() {
        return authorized;
    }
    if unauthorized.is_empty() {
        lines.push("🔵 No adb device - APK not installed.".into());
        return Vec::new();
    }
    let serials = unauthorized.join(", ");
    lines.push(format!(
        "🔵 adb device unauthorized ({serials}). Confirm the USB debugging fingerprint on the phone (waiting up to 120s)…"
    ));
    let deadline = std::time::Instant::now() + Duration::from_secs(120);
    while std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_secs(2));
        let (authorized, unauthorized, _) = list_adb_device_states(adb);
        if !authorized.is_empty() {
            lines.push(format!(
                "✅ USB debugging authorized: {}",
                authorized.join(", ")
            ));
            return authorized;
        }
        if unauthorized.is_empty() {
            lines.push("🔵 adb device disconnected while waiting - APK not installed.".into());
            return Vec::new();
        }
    }
    lines.push(
        "❌ Timed out waiting for USB debugging authorization (120s). APK not installed.".into(),
    );
    Vec::new()
}

fn wait_for_specific_adb_device(
    adb: &Path,
    serial: &str,
    lines: &mut Vec<String>,
) -> Option<String> {
    lines.push(format!(
        "🔵 adb device unauthorized ({serial}). Confirm the USB debugging fingerprint on the phone (waiting up to 120s)…"
    ));
    let deadline = std::time::Instant::now() + Duration::from_secs(120);
    while std::time::Instant::now() < deadline {
        let (authorized, unauthorized, _) = list_adb_device_states(adb);
        if authorized.iter().any(|item| item == serial) {
            lines.push(format!("✅ USB debugging authorized: {serial}"));
            return Some(serial.to_string());
        }
        if !unauthorized.iter().any(|item| item == serial) {
            lines.push(format!(
                "🔵 adb device disconnected while waiting ({serial}) - APK not installed."
            ));
            return None;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    lines.push(
        "❌ Timed out waiting for USB debugging authorization (120s). APK not installed.".into(),
    );
    None
}

fn find_running_avd_serial(adb: &Path, avd_name: &str) -> Option<String> {
    let (authorized, _, _) = list_adb_device_states(adb);
    authorized
        .into_iter()
        .find(|serial| emulator_avd_name(adb, serial).as_deref() == Some(avd_name))
}

fn start_avd(avd_name: &str, lines: &mut Vec<String>) -> bool {
    let Some(emulator) = resolve_emulator() else {
        lines.push(
            "❌ emulator not found - cannot start AVD (install Android emulator / Android Studio)."
                .into(),
        );
        return false;
    };
    lines.push(format!("🔵 Starting AVD: {avd_name}"));
    lines.push(format!("$ {} -avd {avd_name}", emulator.display()));
    match proc::spawn_detached(&emulator.to_string_lossy(), &["-avd", avd_name]) {
        Ok(()) => true,
        Err(err) => {
            lines.push(format!("❌ Failed to start emulator: {err}"));
            false
        }
    }
}

fn wait_for_avd_boot(adb: &Path, avd_name: &str, lines: &mut Vec<String>) -> Option<String> {
    lines.push(format!(
        "🔵 Waiting for AVD `{avd_name}` to boot (up to 180s)…"
    ));
    let deadline = std::time::Instant::now() + Duration::from_secs(180);
    while std::time::Instant::now() < deadline {
        if let Some(serial) = find_running_avd_serial(adb, avd_name) {
            if adb_shell_getprop(adb, &serial, "sys.boot_completed").as_deref() == Some("1") {
                lines.push(format!("✅ AVD `{avd_name}` ready as {serial}"));
                return Some(serial);
            }
        }
        std::thread::sleep(Duration::from_secs(3));
    }
    lines.push(format!(
        "❌ Timed out waiting for AVD `{avd_name}` (180s). APK not installed."
    ));
    None
}

fn device_abi_preferences(adb: &Path, serial: &str) -> Vec<String> {
    let known = ["arm64-v8a", "armeabi-v7a", "x86_64", "x86"];
    let mut found = Vec::new();
    if let Some(primary) = adb_shell_getprop(adb, serial, "ro.product.cpu.abi") {
        found.push(primary);
    }
    if let Some(list) = adb_shell_getprop(adb, serial, "ro.product.cpu.abilist") {
        for part in list.split(',') {
            let abi = part.trim();
            if !abi.is_empty() && !found.iter().any(|item| item == abi) {
                found.push(abi.to_string());
            }
        }
    }
    let preferred: Vec<String> = found
        .iter()
        .filter(|abi| known.contains(&abi.as_str()))
        .cloned()
        .collect();
    if preferred.is_empty() {
        found
    } else {
        preferred
    }
}

fn collect_targets(config: &Value) -> Vec<InstallTarget> {
    let mut targets = vec![InstallTarget {
        kind: "apk_folder",
        key: "outputs".into(),
        label: "APKs only — no install (open folder)".into(),
        serial: None,
        id: "apk_folder:outputs".into(),
    }];
    let extra = extra_model_names(config);
    let mut seen_avds = Vec::new();
    if let Some(adb) = resolve_adb() {
        let (authorized, unauthorized, _) = list_adb_device_states(&adb);
        for serial in authorized {
            let avd_name = emulator_avd_name(&adb, &serial);
            let (display, model) = read_adb_device_display_name(&adb, &serial, extra.as_ref());
            if let Some(name) = &avd_name {
                seen_avds.push(name.clone());
            }
            let status = if avd_name.is_some() {
                "running"
            } else {
                "connected"
            };
            let label = format_adb_device_label(
                &serial,
                status,
                display.as_deref(),
                model.as_deref(),
                avd_name.as_deref(),
            );
            targets.push(InstallTarget {
                kind: "adb",
                key: serial.clone(),
                label,
                serial: Some(serial.clone()),
                id: format!("adb:{serial}"),
            });
        }
        for serial in unauthorized {
            targets.push(InstallTarget {
                kind: "adb",
                key: serial.clone(),
                label: format!("{serial} — unauthorized (allow USB debugging on phone)"),
                serial: Some(serial.clone()),
                id: format!("adb:{serial}"),
            });
        }
    }
    if let Some(emulator) = resolve_emulator() {
        for avd_name in list_avd_names(&emulator) {
            if seen_avds.iter().any(|name| name == &avd_name) {
                continue;
            }
            targets.push(InstallTarget {
                kind: "avd",
                key: avd_name.clone(),
                label: format!("{avd_name} — AVD (start on install)"),
                serial: None,
                id: format!("avd:{avd_name}"),
            });
        }
    }
    targets
}

fn extra_model_names(config: &Value) -> Option<HashMap<String, String>> {
    let raw = config.get("android_device_model_names")?.as_object()?;
    let mut out = HashMap::new();
    for (key, value) in raw {
        let text = value.as_str().unwrap_or("").trim();
        if !text.is_empty() {
            out.insert(key.clone(), text.to_string());
        }
    }
    (!out.is_empty()).then_some(out)
}

fn configured_projects(root: &Path) -> Vec<PathBuf> {
    cfg_list(root, "paths_android_projects")
        .into_iter()
        .map(|entry| {
            let path = PathBuf::from(&entry);
            path.canonicalize().unwrap_or(path)
        })
        .filter(|path| path.is_dir() && is_android_project(path))
        .collect()
}

fn start_saves(cx: &mut App, root: PathBuf, dark: bool) {
    if !cfg!(windows) {
        show(
            cx,
            dark,
            SAVES_TITLE,
            "❌ This action is only available on Windows.",
        );
        return;
    }
    dialogs::open_choice(
        cx,
        dark,
        SAVES_TITLE,
        "Export packs a ZIP; import restores from a ZIP.",
        vec![
            dialogs::ChoiceItem {
                label: "Export".into(),
                description: "Copy local saves into `{path_backups}/BeatSaber/`.".into(),
            },
            dialogs::ChoiceItem {
                label: "Import".into(),
                description: "Overwrite local saves from a ZIP backup.".into(),
            },
        ],
        0,
        move |cx, result| {
            let DialogResult::Choice(index) = result else {
                show(cx, dark, SAVES_TITLE, "Cancelled.");
                return;
            };
            let mode = if index == 0 { "export" } else { "import" };
            choose_saves_source(cx, root.clone(), dark, mode);
        },
    );
}

fn choose_saves_source(cx: &mut App, root: PathBuf, dark: bool, mode: &'static str) {
    let pc_dir = saves::pc_saves_dir();
    dialogs::open_choice(
        cx,
        dark,
        SAVES_TITLE,
        "Where are the Beat Saber saves?",
        vec![
            dialogs::ChoiceItem {
                label: "PC".into(),
                description: format!("Windows LocalLow folder (`{}`).", pc_dir.display()),
            },
            dialogs::ChoiceItem {
                label: "Quest (Meta headset)".into(),
                description: "Meta Quest via USB + adb (PlayerData.dat and related).".into(),
            },
        ],
        0,
        move |cx, result| {
            let DialogResult::Choice(index) = result else {
                show(cx, dark, SAVES_TITLE, "Cancelled.");
                return;
            };
            let source = if index == 0 { "pc" } else { "quest" };
            if source == "quest" {
                match resolve_quest_device(cx, dark, SAVES_TITLE, root.clone(), mode, source) {
                    QuestPick::Ready(adb, serial) => {
                        continue_saves(cx, root, dark, mode, source, Some(adb), Some(serial))
                    }
                    QuestPick::Pending | QuestPick::Failed => {}
                }
                return;
            }
            continue_saves(cx, root, dark, mode, source, None, None);
        },
    );
}

enum QuestPick {
    Ready(PathBuf, String),
    Pending,
    Failed,
}

fn resolve_quest_device(
    cx: &mut App,
    dark: bool,
    title: &'static str,
    root: PathBuf,
    mode: &'static str,
    source: &'static str,
) -> QuestPick {
    let Some(adb) = resolve_adb() else {
        show(
            cx,
            dark,
            title,
            &format!("❌ adb not found. {ANDROID_SDK_SETUP_HINT}"),
        );
        return QuestPick::Failed;
    };
    let (authorized, unauthorized, output) = list_adb_device_states(&adb);
    if !output.is_empty() {
        show(cx, dark, title, &output);
    }
    if !unauthorized.is_empty() && authorized.is_empty() {
        show(
            cx,
            dark,
            title,
            "❌ Headset connected but unauthorized — allow USB debugging on the Quest.",
        );
        return QuestPick::Failed;
    }
    if authorized.is_empty() {
        show(
            cx,
            dark,
            title,
            "❌ No authorized adb devices. Connect the Quest with USB debugging enabled.",
        );
        return QuestPick::Failed;
    }
    if authorized.len() == 1 {
        return QuestPick::Ready(adb, authorized[0].clone());
    }
    let labels: Vec<dialogs::ChoiceItem> = authorized
        .iter()
        .map(|serial| dialogs::ChoiceItem {
            label: device_label(&adb, serial),
            description: String::new(),
        })
        .collect();
    dialogs::open_choice(
        cx,
        dark,
        title,
        "Select Meta Quest / adb device:",
        labels,
        0,
        move |cx, result| {
            let DialogResult::Choice(index) = result else {
                show(cx, dark, title, "Cancelled.");
                return;
            };
            let Some(serial) = authorized.get(index).cloned() else {
                return;
            };
            if title == SAVES_TITLE {
                continue_saves(cx, root, dark, mode, source, Some(adb), Some(serial));
            } else {
                run_quest_backup(cx, root, dark, adb, serial);
            }
        },
    );
    QuestPick::Pending
}

fn continue_saves(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    mode: &'static str,
    source: &'static str,
    adb: Option<PathBuf>,
    serial: Option<String>,
) {
    if mode == "export" {
        let zip = saves::default_export_zip_path(&root);
        run_saves_job(cx, dark, mode, source, zip, adb, serial);
        return;
    }
    let start = saves::default_export_zip_path(&root)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| root.clone());
    let rx = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: Some("Select Beat Saber backup ZIP".into()),
    });
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(paths))) = rx.await else {
            let _ = cx.update(|cx| show(cx, dark, SAVES_TITLE, "Cancelled."));
            return;
        };
        let Some(zip) = paths.into_iter().next() else {
            return;
        };
        let _ = start;
        let _ = cx.update(|cx| {
            let target = if source == "pc" {
                format!("PC folder `{}`", saves::pc_saves_dir().display())
            } else {
                "Quest Beat Saber files".into()
            };
            let message = format!(
                "Overwrite existing Beat Saber saves on {target} with `{}`?\n\nQuit Beat Saber first so files are not locked.",
                zip.file_name().and_then(|name| name.to_str()).unwrap_or("backup.zip")
            );
            dialogs::open_yes_no(cx, dark, SAVES_TITLE, &message, move |cx, result| {
                if !matches!(result, DialogResult::Yes) {
                    show(cx, dark, SAVES_TITLE, "Cancelled.");
                    return;
                }
                run_saves_job(cx, dark, mode, source, zip, adb, serial);
            });
        });
    })
    .detach();
}

fn run_saves_job(
    cx: &mut App,
    dark: bool,
    mode: &'static str,
    source: &'static str,
    zip: PathBuf,
    adb: Option<PathBuf>,
    serial: Option<String>,
) {
    show_bg(cx, dark, SAVES_TITLE, move || {
        let result = if source == "pc" {
            if mode == "export" {
                saves::export_pc_saves(&zip)
            } else {
                saves::import_pc_saves(&zip)
            }
        } else {
            let (Some(adb), Some(serial)) = (adb, serial) else {
                return "❌ No adb device selected.".into();
            };
            if mode == "export" {
                saves::export_quest_saves(&adb, &serial, &zip)
            } else {
                saves::import_quest_saves(&adb, &serial, &zip)
            }
        };
        let mut lines = result.lines;
        if result.ok {
            lines.push(format!("✅ {}", result.message));
        } else {
            lines.push(format!("❌ {}", result.message));
        }
        lines.join("\n")
    });
}

fn start_quest(cx: &mut App, root: PathBuf, dark: bool) {
    match resolve_quest_device(cx, dark, QUEST_TITLE, root.clone(), "", "") {
        QuestPick::Ready(adb, serial) => run_quest_backup(cx, root, dark, adb, serial),
        QuestPick::Pending | QuestPick::Failed => {}
    }
}

fn run_quest_backup(cx: &mut App, root: PathBuf, dark: bool, adb: PathBuf, serial: String) {
    let dest = backup::oculus_screenshots_backup_root(&root);
    let label = device_label(&adb, &serial);
    show_bg(cx, dark, QUEST_TITLE, move || {
        let mut lines = vec![
            format!("Device: `{label}`"),
            format!("Destination: `{}`", dest.display()),
        ];
        let result = quest::backup_quest_screenshots(&adb, &serial, &dest);
        lines.extend(result.lines);
        lines.join("\n")
    });
}

fn device_label(adb: &Path, serial: &str) -> String {
    match adb_shell_getprop(adb, serial, "ro.product.model") {
        Some(model) => format!("{model} ({serial})"),
        None => serial.to_string(),
    }
}

fn preflight(android_dir: &Path) -> Option<String> {
    if !is_android_project(android_dir) {
        return Some(format!(
            "❌ {} is not an Android project (no gradlew.bat)",
            android_dir.display()
        ));
    }
    if !android_dir.join("local.properties").is_file() && resolve_android_home().is_none() {
        return Some(format!(
            "❌ Android SDK not configured. {ANDROID_SDK_SETUP_HINT} Or set ANDROID_HOME and create local.properties in the project."
        ));
    }
    if resolve_java_home().is_none() {
        return Some(format!(
            "❌ JAVA_HOME is not set and no JDK 17 was found. {ANDROID_SDK_SETUP_HINT} Then restart the app."
        ));
    }
    None
}

fn persist_variant(root: &Path, release: bool) {
    let key = if release { "release" } else { "debug" };
    let path = root.join("config").join("config.json");
    let _ = harrix_rslib::dev::config_update_value(
        "android_build_variant",
        serde_json::json!(key),
        path,
        false,
    );
}

fn pick_folder(
    cx: &mut App,
    _default_path: String,
    then: impl FnOnce(&mut App, PathBuf) + 'static,
) {
    let rx = cx.prompt_for_paths(PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some("📁 Select folder …".into()),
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

fn show(cx: &mut App, dark: bool, title: &str, text: &str) {
    crate::text_result::show_text(cx, dark, title, text);
}

fn show_bg(cx: &mut App, dark: bool, title: &str, job: impl FnOnce() -> String + Send + 'static) {
    let title = title.to_string();
    cx.spawn(async move |cx| {
        let text = cx.background_executor().spawn(async move { job() }).await;
        let _ = cx.update(|cx| crate::text_result::show_text(cx, dark, &title, &text));
    })
    .detach();
}

fn cfg_str(root: &Path, key: &str) -> String {
    crate::config::load_app_config(root)
        .and_then(|config| {
            config
                .get(key)
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .unwrap_or_default()
}

fn cfg_list(root: &Path, key: &str) -> Vec<String> {
    crate::config::load_app_config(root)
        .and_then(|config| {
            config.get(key).and_then(Value::as_array).map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(ToOwned::to_owned))
                    .collect()
            })
        })
        .unwrap_or_default()
}
