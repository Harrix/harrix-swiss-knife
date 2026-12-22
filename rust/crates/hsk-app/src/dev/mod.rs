//! Native Dev tray actions — Python `actions/development` parity.

mod data;
pub(crate) mod dialogs;
mod http;
mod install;
mod lucide;
mod private;
pub(crate) mod settings;
mod shortcut;
mod update;

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq)]
enum UsageSort {
    Count,
    Action,
    Category,
    Gui,
    Cli,
    LastUsed,
}

use crate::android::proc;
use dialogs::{CheckItem, ChoiceItem, DialogResult};

/// Run one Dev catalog action. Returns `false` when `action_id` is not Dev.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return false;
    };
    let root = harrix_rslib::dev::get_project_root_from(globals.project_root());
    let dark = globals.dark();
    match action_id {
        "OnAddToAutostart" => {
            show_now(
                cx,
                dark,
                "Add to Windows autostart",
                shortcut_job(&root, true),
            );
            true
        }
        "OnCreateDesktopShortcut" => {
            show_now(
                cx,
                dark,
                "Create desktop shortcut",
                shortcut_job(&root, false),
            );
            true
        }
        "OnUninstall" => {
            start_uninstall(cx, root, dark);
            true
        }
        "OnDownloadOptimizeDependencies" => {
            show_bg(cx, dark, "Download ffmpeg, avifenc, avifdec", {
                let root = root.clone();
                move || download_media(&root)
            });
            true
        }
        "OnUpdateLucideIcons" => {
            show_bg(cx, dark, "Update Lucide icons", {
                let root = root.clone();
                move || lucide_job(&root)
            });
            true
        }
        "OnBuildInstallZips" => {
            start_build_install(cx, root, dark);
            true
        }
        "OnUpdateNode" => {
            start_update_node(cx, root, dark);
            true
        }
        "OnNpmManagePackages" => {
            show_bg(cx, dark, "Update/Install global NPM packages", {
                let root = root.clone();
                move || npm_job(&root)
            });
            true
        }
        "OnOpenConfigJson" => {
            show_now(cx, dark, "Open config.json", open_config(&root));
            true
        }
        "OnSettingsEditor" => {
            settings::open(cx, root, dark);
            true
        }
        "OnSetupDataForHsk" => {
            start_setup_data(cx, root, dark);
            true
        }
        "OnTransferPrivateData" => {
            start_private(cx, root, dark);
            true
        }
        "OnSyncQuickAccessToTotalCommander" => {
            start_total_cmd(cx, root, dark);
            true
        }
        "OnUpdateHarrixSwissKnife" => {
            start_update_hsk(cx, root, dark);
            true
        }
        "OnViewRecentActionLogs" => {
            open_logs(cx, &root, dark);
            true
        }
        "OnShowActionUsageStats" => {
            open_usage(cx, &root, dark, None);
            true
        }
        "OnClearTempFolder" => {
            show_now(cx, dark, "Clear temp folder", clear_temp(&root));
            true
        }
        "OnUpdateUv" => {
            show_bg(cx, dark, "Update uv", || update_uv_job());
            true
        }
        "OnUpgradeUvPackages" => {
            start_upgrade_uv(cx, root, dark);
            true
        }
        "OnInstallCli" => {
            show_bg(cx, dark, "Install CLI (hsk on PATH)", {
                let root = root.clone();
                move || install_cli(&root)
            });
            true
        }
        _ => false,
    }
}

pub fn open_usage_stats(cx: &mut App, select_class: Option<&str>) {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return;
    };
    open_usage(cx, &globals.project_root(), globals.dark(), select_class);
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

fn load_config(root: &Path) -> Value {
    crate::config::load_app_config(root).unwrap_or(Value::Null)
}

fn config_path(root: &Path) -> PathBuf {
    root.join("config").join("config.json")
}

fn shortcut_job(root: &Path, startup: bool) -> String {
    if !cfg!(windows) {
        return "This action is only available on Windows.".into();
    }
    let scripts = root.join(".venv").join("Scripts");
    let gui_exe = scripts.join("harrix-swiss-knife.exe");
    let pyw = scripts.join("pythonw.exe");
    let launch_py = root.join("launch_tray.py");
    let main_py = root.join("src").join("harrix_swiss_knife").join("main.py");
    let has_script = pyw.is_file() && (launch_py.is_file() || main_py.is_file());
    if !gui_exe.is_file() && !has_script {
        if !pyw.is_file() {
            return format!("❌ pythonw.exe not found: {}", pyw.display());
        }
        return format!(
            "❌ launch_tray.py / main.py not found under {}",
            root.display()
        );
    }
    let repair = shortcut::fix_pythonw_launcher(root);
    let mut lines = repair.details;
    match repair.status {
        "fixed" => lines.push(format!("✅ {}", repair.message)),
        "already_ok" => lines.push(format!("OK: {}", repair.message)),
        "skipped" => lines.push(format!("⚠️ {}", repair.message)),
        _ => {
            lines.push(format!("❌ {}", repair.message));
            return lines.join("\n");
        }
    }
    let created = if startup {
        shortcut::create_startup_shortcut(root)
    } else {
        shortcut::create_desktop_shortcut(root)
    };
    match created {
        Ok(path) => {
            if startup {
                lines.push(format!("✅ Autostart shortcut created: {}", path.display()));
            } else {
                lines.push(format!("✅ Desktop shortcut created: {}", path.display()));
            }
        }
        Err(err) => lines.push(format!("❌ {err}")),
    }
    lines.join("\n")
}

fn start_uninstall(cx: &mut App, root: PathBuf, dark: bool) {
    if !cfg!(windows) {
        show_now(
            cx,
            dark,
            "Uninstall",
            "Uninstall is only available on Windows.".into(),
        );
        return;
    }
    let launch = root.join("launch_uninstall.py");
    let pyw = root.join(".venv").join("Scripts").join("pythonw.exe");
    if !launch.is_file() {
        show_now(
            cx,
            dark,
            "Uninstall",
            format!("❌ launch_uninstall.py not found: {}", launch.display()),
        );
        return;
    }
    if !pyw.is_file() {
        show_now(
            cx,
            dark,
            "Uninstall",
            format!("❌ pythonw.exe not found: {}", pyw.display()),
        );
        return;
    }
    dialogs::open_yes_no(
        cx,
        dark,
        "Uninstall Harrix Swiss Knife",
        "Open the uninstall wizard?\n\nDatabases, api-keys, and fitness images will be kept.\nThis tray app will exit so files can be removed.",
        move |cx, result| {
            if !matches!(result, DialogResult::Yes) {
                show_now(cx, dark, "Uninstall", "Uninstall cancelled.".into());
                return;
            }
            let _ = proc::spawn_detached(&pyw.display().to_string(), &[&launch.display().to_string()]);
            cx.quit();
        },
    );
}

fn download_media(root: &Path) -> String {
    if !cfg!(windows) {
        return "This action is only available on Windows.".into();
    }
    let config = load_config(root);
    let tmp = std::env::temp_dir().join(format!("hsk-media-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let mut lines = Vec::new();
    let result = (|| -> Result<(), String> {
        lines.push("Fetching libavif latest release...".into());
        let release = http::fetch_release_latest("AOMediaCodec", "libavif", root, &config)?;
        let url = http::asset_url(&release, Some("windows-artifacts.zip"), &[])?;
        lines.push("Downloading windows-artifacts.zip...".into());
        let zip_path = tmp.join("libavif.zip");
        http::download_to_path(&url, &zip_path, root, &config)?;
        for exe in ["avifenc.exe", "avifdec.exe"] {
            if extract_named_exe(&zip_path, root, exe) {
                lines.push(format!("  Extracted {exe} -> {}", root.join(exe).display()));
            } else {
                lines.push(format!("  Warning: {exe} not found in archive"));
            }
        }
        lines.push("Fetching FFmpeg-Builds latest release...".into());
        let release = http::fetch_release_latest("BtbN", "FFmpeg-Builds", root, &config)?;
        let url = http::asset_url(&release, Some("ffmpeg-master-latest-win64-gpl.zip"), &[])
            .or_else(|_| http::asset_url(&release, None, &["win64", "gpl", ".zip"]))?;
        lines.push("Downloading FFmpeg zip...".into());
        let zip_path = tmp.join("ffmpeg.zip");
        http::download_to_path(&url, &zip_path, root, &config)?;
        if extract_named_exe(&zip_path, root, "ffmpeg.exe") {
            lines.push(format!(
                "  Extracted ffmpeg.exe -> {}",
                root.join("ffmpeg.exe").display()
            ));
        } else {
            lines.push("  Warning: ffmpeg.exe not found in archive".into());
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    if let Err(err) = result {
        let lower = err.to_ascii_lowercase();
        if lower.contains("401") {
            lines.push(format!("HTTP error: {err}"));
            lines.push(
                "GitHub rejected the configured token. Update `github_token` in config.json or `api-keys/github-token.txt` (or unset GITHUB_TOKEN)."
                    .into(),
            );
        } else if lower.contains("403") {
            lines.push(format!("HTTP error: {err}"));
            lines.push(
                "If rate limited, add api-keys/github-token.txt (or set GITHUB_TOKEN environment variable).".into(),
            );
        } else {
            lines.push(format!("Error: {err}"));
        }
    }
    lines.push("Done.".into());
    lines.join("\n")
}

fn extract_named_exe(zip_path: &Path, dest: &Path, exe_name: &str) -> bool {
    let Ok(file) = std::fs::File::open(zip_path) else {
        return false;
    };
    let Ok(mut archive) = zip::ZipArchive::new(file) else {
        return false;
    };
    for i in 0..archive.len() {
        let Ok(mut item) = archive.by_index(i) else {
            continue;
        };
        let name = item.name().unwrap_or_default().replace('\\', "/");
        if !name.trim_end_matches('/').ends_with(exe_name) {
            continue;
        }
        let mut data = Vec::new();
        if std::io::Read::read_to_end(&mut item, &mut data).is_err() {
            return false;
        }
        return std::fs::write(dest.join(exe_name), data).is_ok();
    }
    false
}

fn lucide_job(root: &Path) -> String {
    let config = load_config(root);
    match lucide::sync_lucide_icons(root, &config) {
        Ok(result) => {
            let old = if result.old_version.is_empty() {
                "(none)"
            } else {
                result.old_version.as_str()
            };
            let summary = if old == result.new_version {
                format!(
                    "Lucide icons already at {} ({} SVGs).",
                    result.new_version, result.svg_count
                )
            } else {
                format!(
                    "Lucide icons updated: {old} → {} ({} SVGs).",
                    result.new_version, result.svg_count
                )
            };
            let mut lines = result.log;
            lines.push(summary);
            lines.push(format!("Folder: {}", result.dest.display()));
            if lucide::lucide_git_changes(root, &result.dest) {
                let (ok, detail) = lucide::commit_lucide_updates(root, &result.dest);
                lines.push(if ok {
                    format!("✅ {detail}")
                } else {
                    format!("❌ {detail}")
                });
            } else {
                lines.push("No Git changes under the Lucide folder.".into());
            }
            lines.join("\n")
        }
        Err(err) => format!("❌ {err}"),
    }
}

fn start_build_install(cx: &mut App, root: PathBuf, dark: bool) {
    if !cfg!(windows) {
        show_now(
            cx,
            dark,
            "Build installer EXEs",
            "❌ This action is only available on Windows.".into(),
        );
        return;
    }
    let _ = std::fs::create_dir_all(root.join("install"));
    let defaults = install::default_tray_labels(&root);
    let quick = defaults
        != install::DEFAULT_STEPS
            .iter()
            .map(|item| (*item).to_string())
            .collect::<Vec<_>>();
    let mut prompt = "Select builder steps. Output is logged here like other actions.\nFull rebuild (uv cache) can take tens of minutes; quick rebuild re-packs EXEs in minutes.\nExisting files under install/dependencies are reused (presence only — not version-checked).".to_string();
    if quick {
        prompt.push_str("\nDefaults: quick rebuild (existing install/dependencies detected).");
    } else {
        prompt.push_str("\nDefaults: full rebuild (dependencies missing or empty).");
    }
    let items: Vec<CheckItem> = install::ALL_STEPS
        .iter()
        .map(|label| CheckItem {
            label: (*label).to_string(),
            checked: defaults.iter().any(|item| item == label),
            disabled: false,
        })
        .collect();
    let presets = vec![
        (
            "⚡ Quick rebuild".into(),
            install::QUICK_STEPS
                .iter()
                .map(|item| (*item).to_string())
                .collect(),
        ),
        (
            "🐢 Full rebuild (slow)".into(),
            install::DEFAULT_STEPS
                .iter()
                .map(|item| (*item).to_string())
                .collect(),
        ),
    ];
    dialogs::open_checks(
        cx,
        dark,
        "Build installer EXEs",
        &prompt,
        items,
        presets,
        move |cx, result| {
            let DialogResult::Checks(flags) = result else {
                show_now(cx, dark, "Build installer EXEs", "Cancelled.".into());
                return;
            };
            let labels: Vec<String> = install::ALL_STEPS
                .iter()
                .enumerate()
                .filter(|(index, _)| flags.get(*index).copied().unwrap_or(false))
                .map(|(_, label)| (*label).to_string())
                .collect();
            let steps = install::BuildSteps::from_labels(&labels);
            if !steps.any_work() && !steps.open_install {
                show_now(
                    cx,
                    dark,
                    "Build installer EXEs",
                    "❌ No steps selected.".into(),
                );
                return;
            }
            show_bg(cx, dark, "Build installer EXEs", {
                let root = root.clone();
                move || {
                    let config = load_config(&root);
                    install::run_pipeline(&root, &config, steps)
                }
            });
        },
    );
}

fn start_update_node(cx: &mut App, _root: PathBuf, dark: bool) {
    if !cfg!(windows) {
        show_now(
            cx,
            dark,
            "Update Node.js",
            "This action is only available on Windows (winget).".into(),
        );
        return;
    }
    if shortcut::which("winget").is_none() {
        show_now(
            cx,
            dark,
            "Update Node.js",
            "winget was not found on PATH. Install App Installer from Microsoft Store.".into(),
        );
        return;
    }
    if shortcut::which("node").is_none() {
        dialogs::open_yes_no(
            cx,
            dark,
            "Update Node.js",
            "Node.js was not found on this computer.\n\nInstall Node.js LTS via winget (`OpenJS.NodeJS.LTS`)?",
            move |cx, result| {
                if !matches!(result, DialogResult::Yes) {
                    show_now(cx, dark, "Update Node.js", "ℹ️ Cancelled. Node.js was not installed.".into());
                    return;
                }
                show_bg(cx, dark, "Update Node.js", || node_install_lts());
            },
        );
        return;
    }
    show_bg(cx, dark, "Update Node.js", || node_upgrade());
}

fn node_install_lts() -> String {
    let out = harrix_rslib::dev::run_command_text(
        "winget install -e --id OpenJS.NodeJS.LTS --source winget --accept-package-agreements --accept-source-agreements --silent --disable-interactivity",
        true,
        None,
        None,
        Some(Duration::from_secs(600)),
    );
    let version = node_version();
    let mut blocks = vec![
        format!("=== winget install (OpenJS.NodeJS.LTS) ===\n{out}"),
        "=== Summary ===\nInstalled Node.js LTS via winget (see log above).".into(),
    ];
    if version.is_empty() {
        blocks.push("=== Current node ===\n`node` is not on PATH yet. Open a new terminal or sign out/in, then run `node -v`.".into());
    } else {
        blocks.push(format!("=== Current node ===\n{version}"));
    }
    blocks.join("\n\n")
}

fn node_upgrade() -> String {
    let mut blocks = Vec::new();
    let version = node_version();
    if !version.is_empty() {
        blocks.push(format!("=== Current node ===\n{version}"));
    }
    let ids = ["OpenJS.NodeJS.LTS", "OpenJS.NodeJS"];
    let installed: Vec<&str> = ids.into_iter().filter(|id| winget_installed(id)).collect();
    if installed.is_empty() {
        blocks.push(explain_no_winget_node(&version));
        return blocks.join("\n\n");
    }
    blocks.push(format!(
        "=== Installed winget Node.js package(s) ===\n{}",
        installed
            .iter()
            .map(|id| format!("- {id}"))
            .collect::<Vec<_>>()
            .join("\n")
    ));
    let mut summaries = Vec::new();
    for id in installed {
        let cmd = format!(
            "winget upgrade -e --id {id} --source winget --accept-package-agreements --accept-source-agreements --silent --disable-interactivity"
        );
        let out = harrix_rslib::dev::run_command_text(
            &cmd,
            true,
            None,
            None,
            Some(Duration::from_secs(600)),
        );
        blocks.push(format!("=== winget upgrade ({id}) ===\n{out}"));
        let lower = out.to_ascii_lowercase();
        if lower.contains("no newer package versions are available")
            || lower.contains("no applicable upgrade found")
        {
            summaries.push(format!(
                "{id}: already the latest version available in winget."
            ));
        } else if lower.contains("no installed package found matching input criteria") {
            summaries.push(format!("{id}: not installed via winget under this id."));
        } else {
            summaries.push(format!("{id}: winget upgrade finished (see log above)."));
        }
    }
    blocks.push(format!("=== Summary ===\n{}", summaries.join("\n")));
    blocks.join("\n\n")
}

fn winget_installed(id: &str) -> bool {
    let cmd = format!("winget list -e --id {id} --source winget --disable-interactivity");
    let output =
        harrix_rslib::dev::run_command_text(&cmd, true, None, None, Some(Duration::from_secs(60)));
    if output
        .to_ascii_lowercase()
        .contains("no installed package found matching input criteria")
    {
        return false;
    }
    output
        .split_whitespace()
        .any(|part| part.eq_ignore_ascii_case(id))
}

fn node_version() -> String {
    if shortcut::which("node").is_none() {
        return String::new();
    }
    harrix_rslib::dev::run_command_argv(&["node", "-v"])
        .trim()
        .to_string()
}

fn explain_no_winget_node(version: &str) -> String {
    let mut lines = vec![
        "=== Summary ===".into(),
        "Node.js was not found as a winget package with id OpenJS.NodeJS.LTS or OpenJS.NodeJS.".into(),
        "Winget message \"No installed package found matching input criteria\" means winget does not manage that package id. It does NOT mean you already have the latest version.".into(),
    ];
    if version.is_empty() {
        lines.push("`node` was not found on PATH either.".into());
        lines.push("Install Node.js with winget, for example:".into());
        lines.push("  winget install -e --id OpenJS.NodeJS.LTS --source winget".into());
    } else {
        lines.push(format!(
            "A `node` binary is still available ({version}). It was likely installed outside winget (installer, nvm, fnm, Chocolatey, etc.)."
        ));
        lines.push("To let this action update Node.js, install it with winget.".into());
    }
    lines.join("\n")
}

fn npm_job(root: &Path) -> String {
    let npm = shortcut::which("npm.cmd").or_else(|| shortcut::which("npm"));
    let Some(npm) = npm else {
        return "❌ NPM was not found on PATH. Install Node.js or add NPM to PATH.\nNPM packages management failed".into();
    };
    let mut lines = vec!["Updating NPM...".into()];
    lines.push(run_npm(&npm, &["update", "npm", "-g"]));
    let config = load_config(root);
    let packages: Vec<String> = config
        .get("npm_packages")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if packages.is_empty() {
        lines.push("❌ config \"npm_packages\" is missing or empty.".into());
        lines.push("NPM packages management failed".into());
        return lines.join("\n");
    }
    lines.push("Installing/updating configured packages...".into());
    for package in packages {
        lines.push(run_npm(&npm, &["install", "-g", &package]));
    }
    lines.push("Running global update...".into());
    lines.push(run_npm(&npm, &["update", "-g"]));
    lines.push("NPM packages management completed".into());
    lines.join("\n")
}

fn run_npm(npm: &Path, args: &[&str]) -> String {
    if cfg!(windows) {
        let mut command = format!("\"{}\"", npm.display());
        for arg in args {
            command.push(' ');
            if arg.contains(' ') {
                command.push('"');
                command.push_str(arg);
                command.push('"');
            } else {
                command.push_str(arg);
            }
        }
        return harrix_rslib::dev::run_command_text(
            &command,
            true,
            None,
            None,
            Some(Duration::from_secs(600)),
        );
    }
    let mut argv = vec![npm.display().to_string()];
    argv.extend(args.iter().map(|item| (*item).to_string()));
    let refs: Vec<&str> = argv.iter().map(String::as_str).collect();
    harrix_rslib::dev::run_command(&refs, false, None, None, Some(Duration::from_secs(600)))
}

fn open_config(root: &Path) -> String {
    let path = config_path(root);
    let config = harrix_rslib::dev::config_load(&path, false, false).unwrap_or(Value::Null);
    let editor_raw = config
        .get("editor")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let mut chosen = editor_raw.clone();
    let mut resolved = resolve_editor(&editor_raw);
    if resolved.is_none() {
        for name in ["cursor", "code", "code-insiders"] {
            if let Some(found) = shortcut::which(name) {
                chosen = name.into();
                resolved = Some(found);
                break;
            }
        }
    }
    if resolved.is_none() && cfg!(windows) {
        if let Some(found) = shortcut::which("notepad").or_else(|| {
            let notepad =
                PathBuf::from(std::env::var("SYSTEMROOT").unwrap_or_else(|_| r"C:\Windows".into()))
                    .join("System32")
                    .join("notepad.exe");
            notepad.is_file().then_some(notepad)
        }) {
            chosen = "notepad".into();
            resolved = Some(found);
        }
    }
    let mut lines = Vec::new();
    if resolved.is_some() && chosen != editor_raw {
        let _ = harrix_rslib::dev::config_update_value(
            "editor",
            Value::String(chosen.clone()),
            &path,
            false,
        );
        lines.push(format!("Updated \"editor\" in config.json to: {chosen}"));
    }
    if let Some(editor) = resolved {
        let cmd = format!("\"{}\" \"{}\"", editor.display(), path.display());
        let out = harrix_rslib::dev::run_command_text(
            &cmd,
            true,
            None,
            None,
            Some(Duration::from_secs(30)),
        );
        if !out.trim().is_empty() {
            lines.push(out);
        }
        lines.push(format!("Opened: {}", path.display()));
        return lines.join("\n");
    }
    match harrix_rslib::file::open_file_or_folder(&path) {
        Ok(()) => format!("Opened with default app: {}", path.display()),
        Err(err) => format!("❌ Could not open config.json: {err}"),
    }
}

fn resolve_editor(editor: &str) -> Option<PathBuf> {
    let editor = editor.trim();
    if editor.is_empty() {
        return None;
    }
    if editor.contains('/')
        || editor.contains('\\')
        || (editor.len() >= 2 && editor.as_bytes()[1] == b':')
    {
        let path = PathBuf::from(editor);
        return path.is_file().then_some(path);
    }
    shortcut::which(editor)
}

fn start_setup_data(cx: &mut App, root: PathBuf, dark: bool) {
    let config = load_config(&root);
    let suggested = data::suggest_parent(&root, &config);
    dialogs::pick_folder(
        cx,
        &format!(
            "Select folder for data-for-hsk (suggested: {})",
            suggested.display()
        ),
        move |cx, parent| {
            let Some(parent) = parent else {
                show_now(cx, dark, "Set up data-for-hsk", "Cancelled.".into());
                return;
            };
            let data_root = parent.join("data-for-hsk");
            let notes = data::notes_folder_names(&config);
            let nonempty = data_root.is_dir()
                && data_root
                    .read_dir()
                    .map(|mut entries| entries.next().is_some())
                    .unwrap_or(false);
            if nonempty {
                dialogs::open_yes_no(
                cx,
                dark,
                "Folder exists",
                &format!(
                    "`{}` already exists and is not empty.\n\nMissing databases and folders will be added; existing files are kept.",
                    data_root.display()
                ),
                {
                    let root = root.clone();
                    move |cx, result| {
                        if !matches!(result, DialogResult::Yes) {
                            show_now(cx, dark, "Set up data-for-hsk", "Cancelled.".into());
                            return;
                        }
                        finish_setup(cx, dark, &root, &data_root, &notes);
                    }
                },
            );
                return;
            }
            finish_setup(cx, dark, &root, &data_root, &notes);
        },
    );
}

fn finish_setup(cx: &mut App, dark: bool, root: &Path, data_root: &Path, notes: &[String]) {
    match data::apply_data_for_hsk(root, data_root, notes) {
        Ok(result) => {
            let mut lines = vec![
                format!("✅ data-for-hsk ready at `{}`", result.data_root.display()),
                format!("Databases: `{}`", result.databases_dir.display()),
                format!("Notes: `{}`", result.notes_dir.display()),
            ];
            if !result.created_databases.is_empty() {
                lines.push(format!(
                    "Created databases: {}",
                    result.created_databases.join(", ")
                ));
            }
            if result.git_repos_created > 0 {
                lines.push(format!("Git repositories: {}", result.git_repos_created));
            }
            lines.push("Restart Harrix Swiss Knife or reopen apps so config changes apply.".into());
            show_now(cx, dark, "Set up data-for-hsk", lines.join("\n"));
        }
        Err(err) => show_now(
            cx,
            dark,
            "Set up data-for-hsk",
            format!("❌ Failed to create data-for-hsk: {err}"),
        ),
    }
}

fn start_private(cx: &mut App, root: PathBuf, dark: bool) {
    dialogs::open_choice(
        cx,
        dark,
        "Transfer private data",
        "Choose export (pack a ZIP) or import (install a ZIP).",
        vec![
            ChoiceItem {
                label: "Export".into(),
                description: "Pack selected data into a personal ZIP.".into(),
            },
            ChoiceItem {
                label: "Import".into(),
                description: "Install selected data from a personal ZIP.".into(),
            },
        ],
        move |cx, result| match result {
            DialogResult::Choice(0) => start_private_export(cx, root.clone(), dark),
            DialogResult::Choice(1) => start_private_import(cx, root.clone(), dark),
            _ => show_now(cx, dark, "Transfer private data", "Cancelled.".into()),
        },
    );
}

fn start_private_export(cx: &mut App, root: PathBuf, dark: bool) {
    let config = load_config(&root);
    let keys = private::list_secret_keys(&root);
    let defaults = private::default_selected_keys(&keys, &config);
    let parts = [
        "API keys",
        "config.json",
        "Spellcheck dictionary",
        "Action usage stats",
        "Exercise catalog and images",
        "Finance catalog",
        "Food catalog",
    ];
    let has = [
        !keys.is_empty(),
        root.join("config").join("config.json").is_file(),
        root.join("config")
            .join("spellcheck_user_dict.txt")
            .is_file(),
        root.join("config").join("action_usage.json").is_file(),
        true,
        true,
        true,
    ];
    let first: Vec<CheckItem> = parts
        .iter()
        .enumerate()
        .map(|(index, label)| CheckItem {
            label: (*label).to_string(),
            checked: has[index],
            disabled: !has[index],
        })
        .collect();
    let second: Vec<CheckItem> = keys
        .iter()
        .map(|name| CheckItem {
            label: name.clone(),
            checked: defaults.iter().any(|item| item == name),
            disabled: false,
        })
        .collect();
    dialogs::open_dual(
        cx,
        dark,
        "Transfer private data",
        "Data",
        "Choose which data to export.",
        first,
        "API keys",
        "Choose which API key files to include.",
        second,
        move |cx, result| {
            let Some(selection) = selection_from_dual(result, &keys) else {
                show_now(cx, dark, "Transfer private data", "Cancelled.".into());
                return;
            };
            let zip_path = private::default_zip(&root);
            show_bg(cx, dark, "Transfer private data", {
                let root = root.clone();
                move || match private::pack(&root, &config, &zip_path, &selection) {
                    Ok(text) => text,
                    Err(err) => format!("❌ {err}"),
                }
            });
        },
    );
}

fn start_private_import(cx: &mut App, root: PathBuf, dark: bool) {
    dialogs::pick_file(cx, "Import private data", move |cx, path| {
        let Some(zip_path) = path else {
            show_now(cx, dark, "Transfer private data", "Cancelled.".into());
            return;
        };
        let present = match private::inspect_zip(&zip_path) {
            Ok(value) => value,
            Err(err) => {
                show_now(cx, dark, "Transfer private data", format!("❌ {err}"));
                return;
            }
        };
        let config = load_config(&root);
        let keys = present.api_key_files.clone();
        let defaults = private::default_selected_keys(&keys, &config);
        let parts = [
            ("API keys", present.api_keys),
            ("config.json", present.config),
            ("Spellcheck dictionary", present.spellcheck),
            ("Action usage stats", present.action_usage),
            ("Exercise catalog and images", present.fitness),
            ("Finance catalog", present.finance),
            ("Food catalog", present.food),
        ];
        let first: Vec<CheckItem> = parts
            .iter()
            .map(|(label, present_flag)| CheckItem {
                label: (*label).to_string(),
                checked: *present_flag,
                disabled: !*present_flag,
            })
            .collect();
        let second: Vec<CheckItem> = keys
            .iter()
            .map(|name| CheckItem {
                label: name.clone(),
                checked: defaults.iter().any(|item| item == name) || defaults.is_empty(),
                disabled: false,
            })
            .collect();
        dialogs::open_dual(
            cx,
            dark,
            "Transfer private data",
            "Data",
            "Choose which data to import. Missing parts in this ZIP are disabled.",
            first,
            "API keys",
            "Choose which API key files to import from this ZIP.",
            second,
            move |cx, result| {
                let Some(selection) = selection_from_dual(result, &keys) else {
                    show_now(cx, dark, "Transfer private data", "Cancelled.".into());
                    return;
                };
                let config = config.clone();
                show_bg(cx, dark, "Transfer private data", {
                    let root = root.clone();
                    let zip_path = zip_path.clone();
                    move || match private::install(&root, &config, &zip_path, &selection) {
                        Ok(text) => text,
                        Err(err) => format!("❌ {err}"),
                    }
                });
            },
        );
    });
}

fn selection_from_dual(result: DialogResult, keys: &[String]) -> Option<private::Selection> {
    let DialogResult::Dual { first, second } = result else {
        return None;
    };
    let selected_keys: Vec<String> = keys
        .iter()
        .enumerate()
        .filter(|(index, _)| second.get(*index).copied().unwrap_or(false))
        .map(|(_, name)| name.clone())
        .collect();
    let want_keys = first.first().copied().unwrap_or(false) || !selected_keys.is_empty();
    let selection = private::Selection {
        api_keys: want_keys,
        config: first.get(1).copied().unwrap_or(false),
        spellcheck: first.get(2).copied().unwrap_or(false),
        action_usage: first.get(3).copied().unwrap_or(false),
        fitness: first.get(4).copied().unwrap_or(false),
        finance: first.get(5).copied().unwrap_or(false),
        food: first.get(6).copied().unwrap_or(false),
        api_key_files: selected_keys,
    };
    if !(selection.api_keys
        || selection.config
        || selection.spellcheck
        || selection.action_usage
        || selection.fitness
        || selection.finance
        || selection.food)
    {
        return None;
    }
    if first.first().copied().unwrap_or(false)
        && !keys.is_empty()
        && selection.api_key_files.is_empty()
    {
        return None;
    }
    Some(selection)
}

fn start_total_cmd(cx: &mut App, root: PathBuf, dark: bool) {
    dialogs::open_yes_no(
        cx,
        dark,
        "Sync Quick Access folders to Total Commander",
        "Close Total Commander before continuing.\n\nIf it stays open, it will overwrite wincmd.ini on exit and discard the changes.\n\nContinue?",
        move |cx, result| {
            if !matches!(result, DialogResult::Yes) {
                show_now(cx, dark, "Sync Quick Access folders to Total Commander", "❌ Cancelled by user.".into());
                return;
            }
            let config = load_config(&root);
            let ini = PathBuf::from(config.get("path_totalcmd_ini").and_then(Value::as_str).unwrap_or(""));
            if !ini.is_file() {
                show_now(
                    cx,
                    dark,
                    "Sync Quick Access folders to Total Commander",
                    format!("❌ wincmd.ini not found: {}", ini.display()),
                );
                return;
            }
            show_bg(cx, dark, "Sync Quick Access folders to Total Commander", move || sync_quick_access(&ini));
        },
    );
}

fn sync_quick_access(ini: &Path) -> String {
    let script = "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8\n$qa = New-Object -ComObject shell.application\n$ns = $qa.Namespace(\"shell:::{679f85cb-0220-4080-b29b-5540cc05aab6}\")\nforeach ($i in $ns.Items()) {\n  if ($i.IsFolder -and $i.ExtendedProperty(\"System.Home.IsPinned\")) {\n    Write-Output ($i.Name + \"`t\" + $i.Path)\n  }\n}\n";
    let output = harrix_rslib::dev::run_powershell_script(script).unwrap_or_default();
    let mut pinned = Vec::new();
    for line in output.lines() {
        if let Some((name, path)) = line.split_once('\t') {
            let name = name.trim();
            let path = path.trim();
            if !name.is_empty() && !path.is_empty() {
                pinned.push((name.to_string(), path.to_string()));
            }
        }
    }
    if pinned.is_empty() {
        return "❌ No pinned folders found in Quick Access.".into();
    }
    let mut lines_out = vec![format!(
        "Found {} pinned folder(s) in Quick Access.",
        pinned.len()
    )];
    let target = resolve_dirmenu(ini, &mut lines_out);
    lines_out.push(format!("Target [DirMenu] file: {}", target.display()));
    let raw = match std::fs::read(&target) {
        Ok(data) => data,
        Err(err) => return format!("❌ {err}"),
    };
    let (text, encoding) = decode_ini(&raw);
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.split(newline).map(str::to_string).collect();
    let (merged, added, skipped) = merge_dirmenu(&mut lines, &pinned);
    if added.is_empty() {
        lines_out.push(format!(
            "Nothing to add — all {skipped} pinned folder(s) already present."
        ));
        return lines_out.join("\n");
    }
    if let Err(err) = std::fs::write(&target, encode_ini(&merged.join(newline), encoding)) {
        return format!("❌ {err}");
    }
    lines_out.push(format!("Added {} folder(s) to [DirMenu]:", added.len()));
    for (name, path) in added {
        lines_out.push(format!("  ➕ {name} → {path}"));
    }
    if skipped > 0 {
        lines_out.push(format!("Skipped {skipped} folder(s) already present."));
    }
    lines_out.push(String::new());
    lines_out.push(
        "⚠️ Close Total Commander before running, otherwise it overwrites wincmd.ini on exit."
            .into(),
    );
    lines_out.join("\n")
}

fn decode_ini(raw: &[u8]) -> (String, &'static str) {
    if raw.starts_with(&[0xFF, 0xFE]) || raw.starts_with(&[0xFE, 0xFF]) {
        let (text, _, _) = encoding_rs::UTF_16LE.decode(raw);
        return (text.into_owned(), "utf-16");
    }
    if raw.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return (String::from_utf8_lossy(&raw[3..]).into_owned(), "utf-8-sig");
    }
    if let Ok(text) = std::str::from_utf8(raw) {
        return (text.to_string(), "utf-8");
    }
    let (text, _, _) = encoding_rs::WINDOWS_1251.decode(raw);
    (text.into_owned(), "windows-1251")
}

fn encode_ini(text: &str, encoding: &str) -> Vec<u8> {
    match encoding {
        "utf-16" => {
            let mut out = vec![0xFF, 0xFE];
            for unit in text.encode_utf16() {
                out.extend_from_slice(&unit.to_le_bytes());
            }
            out
        }
        "utf-8-sig" => {
            let mut out = vec![0xEF, 0xBB, 0xBF];
            out.extend_from_slice(text.as_bytes());
            out
        }
        "windows-1251" => encoding_rs::WINDOWS_1251.encode(text).0.into_owned(),
        _ => text.as_bytes().to_vec(),
    }
}

fn resolve_dirmenu(ini: &Path, lines_out: &mut Vec<String>) -> PathBuf {
    let raw = std::fs::read(ini).unwrap_or_default();
    let (text, _) = decode_ini(&raw);
    let lines: Vec<&str> = text.lines().collect();
    let Some((start, end)) = find_section(&lines, "DirMenu") else {
        return ini.to_path_buf();
    };
    for line in &lines[start + 1..end] {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("RedirectSection") {
            let value = rest.trim_start_matches([' ', '=']).trim();
            let expanded = value.replace(
                "%COMMANDER_PATH%",
                &ini.parent().unwrap_or(ini).display().to_string(),
            );
            let mut path = PathBuf::from(expanded);
            if !path.is_absolute() {
                path = ini.parent().unwrap_or(ini).join(path);
            }
            if path.is_file() {
                return path;
            }
            lines_out.push(format!(
                "⚠️ RedirectSection target not found: {}",
                path.display()
            ));
        }
    }
    ini.to_path_buf()
}

fn merge_dirmenu(
    lines: &mut Vec<String>,
    pinned: &[(String, String)],
) -> (Vec<String>, Vec<(String, String)>, usize) {
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let (start, end) = if let Some(found) = find_section(&refs, "DirMenu") {
        found
    } else {
        lines.push("[DirMenu]".into());
        (lines.len() - 1, lines.len())
    };
    let mut used = std::collections::HashSet::new();
    let mut existing = std::collections::HashSet::new();
    for line in &lines[start + 1..end] {
        if let Some((kind, index)) = parse_entry(line) {
            used.insert(index);
            if kind == "cmd" {
                if let Some((_, value)) = line.split_once('=') {
                    let value = value.trim();
                    if value.to_ascii_lowercase().starts_with("cd ") {
                        existing.insert(normalize_path(&value[3..]));
                    }
                }
            }
        }
    }
    let mut next = used.iter().max().copied().unwrap_or(0) + 1;
    if used.is_empty() {
        next = 1;
    }
    let mut added = Vec::new();
    let mut skipped = 0usize;
    let mut new_entries = Vec::new();
    for (name, path) in pinned {
        if existing.contains(&normalize_path(path)) {
            skipped += 1;
            continue;
        }
        new_entries.push(format!("menu{next}={name}"));
        new_entries.push(format!("cmd{next}=cd {path}"));
        existing.insert(normalize_path(path));
        added.push((name.clone(), path.clone()));
        next += 1;
    }
    let mut insert_at = end;
    while insert_at > start + 1 && lines[insert_at - 1].trim().is_empty() {
        insert_at -= 1;
    }
    let mut merged = lines[..insert_at].to_vec();
    merged.extend(new_entries);
    merged.extend_from_slice(&lines[insert_at..]);
    (merged, added, skipped)
}

fn find_section(lines: &[&str], name: &str) -> Option<(usize, usize)> {
    let mut start = None;
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let section = trimmed[1..trimmed.len() - 1].trim();
            if start.is_some() {
                return Some((start.unwrap(), index));
            }
            if section.eq_ignore_ascii_case(name) {
                start = Some(index);
            }
        }
    }
    start.map(|index| (index, lines.len()))
}

fn parse_entry(line: &str) -> Option<(String, usize)> {
    let trimmed = line.trim();
    for kind in ["menu", "cmd", "path"] {
        if let Some(rest) = trimmed.get(kind.len()..) {
            if trimmed.to_ascii_lowercase().starts_with(kind) {
                let digits: String = rest.chars().take_while(|ch| ch.is_ascii_digit()).collect();
                if !digits.is_empty() && rest[digits.len()..].trim_start().starts_with('=') {
                    return Some((kind.to_string(), digits.parse().unwrap_or(0)));
                }
            }
        }
    }
    None
}

fn normalize_path(path: &str) -> String {
    path.trim()
        .trim_matches('"')
        .trim_matches('\'')
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

fn start_update_hsk(cx: &mut App, root: PathBuf, dark: bool) {
    let config = load_config(&root);
    let paths = match update::collect_project_paths(&config) {
        Ok(paths) => paths,
        Err(err) => {
            show_now(cx, dark, "Update Harrix Swiss Knife from GitHub…", err);
            return;
        }
    };
    collect_update_steps(cx, root, dark, config, paths, Vec::new(), 0);
}

fn collect_update_steps(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    config: Value,
    paths: Vec<PathBuf>,
    steps: Vec<update::UpdateStep>,
    index: usize,
) {
    if index >= paths.len() {
        if steps.is_empty() {
            show_now(
                cx,
                dark,
                "Update Harrix Swiss Knife from GitHub…",
                "Nothing to update (no valid project paths).".into(),
            );
            return;
        }
        show_bg(cx, dark, "Update Harrix Swiss Knife from GitHub…", {
            let root = root.clone();
            move || update::run_updates(&root, &config, &steps).0
        });
        return;
    }
    let path = paths[index].clone();
    if !path.is_dir() {
        collect_update_steps(cx, root, dark, config, paths, steps, index + 1);
        return;
    }
    if path.join(".git").exists() && update::dirty_tree(&path) {
        dialogs::open_choice(
            cx,
            dark,
            "Git: uncommitted changes",
            &format!(
                "{}: the working tree has local changes. Choose an action:",
                path.file_name().and_then(|n| n.to_str()).unwrap_or("repo")
            ),
            vec![
                ChoiceItem {
                    label: update::DIRTY_COMMIT.into(),
                    description: String::new(),
                },
                ChoiceItem {
                    label: update::DIRTY_SKIP.into(),
                    description: String::new(),
                },
                ChoiceItem {
                    label: update::DIRTY_CANCEL.into(),
                    description: String::new(),
                },
            ],
            move |cx, result| match result {
                DialogResult::Choice(0) => {
                    crate::text_result::prompt_text(
                        cx,
                        dark,
                        "Commit message",
                        "🔧 Modify local changes before update",
                        {
                            let root = root.clone();
                            let config = config.clone();
                            let paths = paths.clone();
                            let steps = steps.clone();
                            move |cx, message| {
                                let mut steps = steps;
                                if message.trim().is_empty() {
                                    steps.push(update::UpdateStep {
                                        path: path.clone(),
                                        kind: update::UpdateKind::Skip {
                                            reason: "Skipped (no commit message)".into(),
                                        },
                                    });
                                } else {
                                    steps.push(update::UpdateStep {
                                        path: path.clone(),
                                        kind: update::UpdateKind::GitPull {
                                            commit_message: Some(message.trim().to_string()),
                                        },
                                    });
                                }
                                collect_update_steps(
                                    cx,
                                    root,
                                    dark,
                                    config,
                                    paths,
                                    steps,
                                    index + 1,
                                );
                            }
                        },
                    );
                }
                DialogResult::Choice(1) => {
                    let mut steps = steps;
                    steps.push(update::UpdateStep {
                        path: path.clone(),
                        kind: update::UpdateKind::Skip {
                            reason: "Skipped (dirty tree)".into(),
                        },
                    });
                    collect_update_steps(cx, root, dark, config, paths, steps, index + 1);
                }
                _ => show_now(
                    cx,
                    dark,
                    "Update Harrix Swiss Knife from GitHub…",
                    "❌ Update cancelled.".into(),
                ),
            },
        );
        return;
    }
    let mut steps = steps;
    if path.join(".git").exists() {
        steps.push(update::UpdateStep {
            path,
            kind: update::UpdateKind::GitPull {
                commit_message: None,
            },
        });
    } else {
        steps.push(update::UpdateStep {
            path,
            kind: update::UpdateKind::Zip,
        });
    }
    collect_update_steps(cx, root, dark, config, paths, steps, index + 1);
}

fn clear_temp(root: &Path) -> String {
    let temp = root.join("temp");
    let _ = std::fs::create_dir_all(&temp);
    let reserved = ["action_output", "images", "optimized_images"];
    let mut lines = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&temp) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if reserved.contains(&name) {
                if path.is_dir() {
                    let _ = harrix_rslib::file::clear_directory(&path);
                    lines.push(format!("Folder `{}` is clean.", path.display()));
                } else {
                    let _ = std::fs::remove_file(&path);
                    lines.push(format!(
                        "Removed `{}` (reserved name was not a directory).",
                        path.display()
                    ));
                }
                continue;
            }
            if path.is_dir() {
                let _ = std::fs::remove_dir_all(&path);
                lines.push(format!("Removed folder `{}`.", path.display()));
            } else {
                let _ = std::fs::remove_file(&path);
                lines.push(format!("Removed file `{}`.", path.display()));
            }
        }
    }
    for name in reserved {
        let reserved_path = temp.join(name);
        if !reserved_path.is_dir() {
            let _ = std::fs::create_dir_all(&reserved_path);
            lines.push(format!("Created folder `{}`.", reserved_path.display()));
        }
    }
    if lines.is_empty() {
        lines.push(format!("Folder `{}` is already clean.", temp.display()));
    }
    lines.join("\n")
}

fn update_uv_job() -> String {
    let Some(uv) = install::find_uv() else {
        return "=== uv self update ===\n❌ uv not found on PATH or in common install locations (checked %USERPROFILE%\\.local\\bin and WinGet links).".into();
    };
    let result = harrix_rslib::dev::run_command(
        &[&uv.display().to_string(), "self", "update"],
        false,
        None,
        None,
        Some(Duration::from_secs(180)),
    );
    let mut blocks = vec![format!(
        "=== uv self update ({}) ===\n{result}",
        uv.display()
    )];
    if !result.contains("Self-update is only available for uv binaries installed via the standalone installation scripts") {
        return blocks.join("\n");
    }
    if cfg!(windows) {
        if let Some(winget) = shortcut::which("winget") {
            let upgrade = format!(
                "\"{}\" upgrade -e --id astral-sh.uv --source winget --accept-package-agreements --accept-source-agreements --silent",
                winget.display()
            );
            let out = harrix_rslib::dev::run_command_text(
                &upgrade,
                true,
                None,
                None,
                Some(Duration::from_secs(300)),
            );
            blocks.push(format!("\n=== winget upgrade (astral-sh.uv) ===\n{out}"));
            if out.to_ascii_lowercase().contains("no installed package") {
                let install_cmd = format!(
                    "\"{}\" install -e --id astral-sh.uv --source winget --accept-package-agreements --accept-source-agreements --silent",
                    winget.display()
                );
                blocks.push(format!(
                    "\n=== winget install (astral-sh.uv) ===\n{}",
                    harrix_rslib::dev::run_command_text(
                        &install_cmd,
                        true,
                        None,
                        None,
                        Some(Duration::from_secs(300))
                    )
                ));
            }
        } else {
            blocks.push("\n=== winget ===\nwinget not found; skipped.".into());
        }
    }
    blocks.push(
        "\n=== If uv is still not updated ===\nInstall the standalone binary: https://docs.astral.sh/uv/getting-started/installation/"
            .into(),
    );
    blocks.join("\n")
}

fn start_upgrade_uv(cx: &mut App, root: PathBuf, dark: bool) {
    if !cfg!(windows) {
        show_now(
            cx,
            dark,
            "Upgrade packages (uv)",
            "Upgrade packages (uv) is only available on Windows.".into(),
        );
        return;
    }
    let Some(uv) = install::find_uv() else {
        show_now(
            cx,
            dark,
            "Upgrade packages (uv)",
            "❌ uv not found on PATH or in common install locations (checked %USERPROFILE%\\.local\\bin and WinGet links).".into(),
        );
        return;
    };
    let config = load_config(&root);
    let Some(list) = config
        .get("paths_python_projects")
        .and_then(Value::as_array)
    else {
        show_now(
            cx,
            dark,
            "Upgrade packages (uv)",
            "❌ config \"paths_python_projects\" must be a list.".into(),
        );
        return;
    };
    let mut projects = Vec::new();
    for name in ["harrix-swiss-knife", "harrix-pylib", "harrix-pyssg"] {
        if let Some(path) = list.iter().find_map(|item| {
            let path = PathBuf::from(item.as_str().unwrap_or(""));
            (path.file_name().and_then(|n| n.to_str()) == Some(name) && path.is_dir())
                .then_some(path)
        }) {
            projects.push(path);
        }
    }
    if projects.is_empty() {
        show_now(
            cx,
            dark,
            "Upgrade packages (uv)",
            "❌ None of [\"harrix-swiss-knife\", \"harrix-pylib\", \"harrix-pyssg\"] found as existing dirs in \"paths_python_projects\".".into(),
        );
        return;
    }
    let listing = projects
        .iter()
        .map(|path| format!("  • {}", path.display()))
        .collect::<Vec<_>>()
        .join("\n");
    dialogs::open_yes_no(
        cx,
        dark,
        "Upgrade packages (uv)",
        &format!(
            "The app will exit, then run:\n\n  uv self update\n  uv python upgrade\n  uv sync --upgrade\n  git commit (uv.lock / pyproject.toml) as Update packages\n\nin:\n{listing}\n\nWhen finished, Harrix Swiss Knife relaunches the Rust tray.\n\nContinue?"
        ),
        move |cx, result| {
            if !matches!(result, DialogResult::Yes) {
                show_now(cx, dark, "Upgrade packages (uv)", "Upgrade cancelled.".into());
                return;
            }
            match write_and_spawn_upgrade(&root, &uv, &projects) {
                Ok((cmd, log)) => {
                    let _ = cmd;
                    let _ = log;
                    cx.quit();
                }
                Err(err) => show_now(cx, dark, "Upgrade packages (uv)", format!("❌ {err}")),
            }
        },
    );
}

fn write_and_spawn_upgrade(
    root: &Path,
    uv: &Path,
    projects: &[PathBuf],
) -> Result<(PathBuf, PathBuf), String> {
    let temp = std::env::temp_dir();
    let cmd_path = temp.join(format!("hsk-uv-upgrade-{}.cmd", std::process::id()));
    let log_path = temp.join("hsk-uv-upgrade.log");
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    let mut lines = vec![
        "@echo off".into(),
        "setlocal EnableExtensions".into(),
        format!("set \"UV={}\"", uv.display()),
        format!("set \"LOG={}\"", log_path.display()),
        format!("set WAIT_PID={}", std::process::id()),
        "echo HSK uv package upgrade > \"%LOG%\"".into(),
        "echo Waiting for process %WAIT_PID% to exit...".into(),
        "set /a waited=0".into(),
        ":wait_loop".into(),
        "tasklist /FI \"PID eq %WAIT_PID%\" 2>nul | find \"%WAIT_PID%\" >nul".into(),
        "if errorlevel 1 goto wait_done".into(),
        "if %waited% geq 120 goto wait_done".into(),
        "timeout /t 1 /nobreak >nul".into(),
        "set /a waited+=1".into(),
        "goto wait_loop".into(),
        ":wait_done".into(),
        "echo === uv self update ===".into(),
        "\"%UV%\" self update".into(),
    ];
    for project in projects {
        let pin = std::fs::read_to_string(project.join(".python-version"))
            .ok()
            .and_then(|text| {
                text.lines()
                    .map(str::trim)
                    .find(|line| !line.is_empty() && !line.starts_with('#'))
                    .map(str::to_string)
            })
            .unwrap_or_default();
        let upgrade = if pin.is_empty() {
            "\"%UV%\" python upgrade".to_string()
        } else {
            format!("\"%UV%\" python upgrade {pin}")
        };
        lines.push(format!("cd /d \"{}\"", project.display()));
        lines.push(upgrade);
        lines.push("\"%UV%\" sync --upgrade".into());
        lines.push("git add -- uv.lock pyproject.toml".into());
        lines.push("git diff --cached --quiet >nul 2>&1".into());
        lines.push(
            "if errorlevel 1 git -c commit.gpgsign=false commit -m \"⬆️ Update packages\"".into(),
        );
    }
    lines.push(format!("start \"\" \"{}\"", exe.display()));
    lines.push("endlocal".into());
    std::fs::write(&cmd_path, lines.join("\r\n")).map_err(|err| err.to_string())?;
    let mut cmd =
        std::process::Command::new(std::env::var("COMSPEC").unwrap_or_else(|_| "cmd.exe".into()));
    cmd.args(["/c", &cmd_path.display().to_string()])
        .current_dir(&temp);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x00000010 | 0x00000200);
    }
    cmd.spawn().map_err(|err| err.to_string())?;
    let _ = root;
    Ok((cmd_path, log_path))
}

fn install_cli(root: &Path) -> String {
    let Some(uv) = install::find_uv() else {
        return "❌ uv not found on PATH or in common install locations. Install uv first: https://docs.astral.sh/uv/".into();
    };
    if !root.join("pyproject.toml").is_file() {
        return format!(
            "❌ pyproject.toml not found: {}",
            root.join("pyproject.toml").display()
        );
    }
    let list = proc::run(
        &uv.display().to_string(),
        &["tool", "list"],
        None,
        None,
        Some(Duration::from_secs(60)),
    );
    let reinstall = list.text().contains("harrix-swiss-knife");
    let mut args = vec!["tool".to_string(), "install".to_string()];
    if reinstall {
        args.push("--reinstall".into());
    }
    args.push("-e".into());
    args.push(root.display().to_string());
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut lines = vec![format!("$ {} {}", uv.display(), args.join(" "))];
    let result = proc::run(
        &uv.display().to_string(),
        &refs,
        Some(root),
        None,
        Some(Duration::from_secs(600)),
    );
    if !result.text().is_empty() {
        lines.push(result.text());
    }
    if let Some(hsk) = shortcut::which("hsk") {
        lines.push(format!("✅ `hsk` is on PATH: {}", hsk.display()));
    } else {
        lines.push(
            "⚠️ `hsk` was not found on PATH after install. Open a new terminal or ensure %USERPROFILE%\\.local\\bin is on PATH."
                .into(),
        );
    }
    lines.join("\n")
}

fn open_logs(cx: &mut App, root: &Path, dark: bool) {
    let dir = root.join("temp").join("action_output");
    let mut files: Vec<PathBuf> = dir
        .read_dir()
        .ok()
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| {
                    path.is_file()
                        && path.extension().and_then(|ext| ext.to_str()) == Some("txt")
                        && path.file_name().and_then(|n| n.to_str()) != Some("pending.txt")
                        && path.metadata().map(|meta| meta.len()).unwrap_or(0) > 0
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort_by_key(|path| {
        std::cmp::Reverse(path.metadata().and_then(|meta| meta.modified()).ok())
    });
    files.truncate(50);
    if files.is_empty() {
        show_now(
            cx,
            dark,
            "View recent action logs",
            "No action log files found in temp/action_output.".into(),
        );
        return;
    }
    let bounds = Bounds::centered(None, size(px(1100.), px(720.)), cx);
    let window_title = "View recent action logs - Harrix Swiss Knife";
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::window_options(bounds, window_title),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, window_title);
            Theme::change(
                if dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                None,
                cx,
            );
            crate::fonts::apply_ui_font(cx);
            cx.new(|_cx| LogsView { files, selected: 0 })
        },
    );
}

struct LogsView {
    files: Vec<PathBuf>,
    selected: usize,
}

impl Render for LogsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl LogsView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut list = v_flex()
            .id("logs-list")
            .w(px(360.))
            .h_full()
            .overflow_y_scroll()
            .gap_1()
            .p_2();
        for (index, path) in self.files.iter().enumerate() {
            let size = path.metadata().map(|meta| meta.len()).unwrap_or(0) as i64;
            let label = format!(
                "{} · {}",
                path.file_name().and_then(|n| n.to_str()).unwrap_or("log"),
                harrix_rslib::file::format_byte_size(size)
            );
            let selected = index == self.selected;
            list = list.child(
                div()
                    .id(SharedString::from(format!("log-{index}")))
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .text_sm()
                    .when(selected, |el| {
                        el.bg(rgb(0xEA_F1_F8))
                            .border_1()
                            .border_color(rgb(0x3A_78_BC))
                    })
                    .when(!selected, |el| el.hover(|style| style.bg(rgb(0xF3_F7_FB))))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected = index;
                        cx.notify();
                    }))
                    .child(label),
            );
        }
        let preview = self
            .files
            .get(self.selected)
            .and_then(|path| std::fs::read_to_string(path).ok())
            .unwrap_or_default();
        v_flex()
            .size_full()
            .child(crate::dialog_chrome::title_bar(
                "View recent action logs - Harrix Swiss Knife",
                window,
                cx,
            ))
            .child(
                h_flex().flex_1().min_h_0().child(list).child(
                    div()
                        .id("logs-preview")
                        .flex_1()
                        .h_full()
                        .overflow_y_scroll()
                        .p_3()
                        .text_sm()
                        .child(preview),
                ),
            )
    }
}

fn open_usage(cx: &mut App, root: &Path, dark: bool, select_class: Option<&str>) {
    let catalog = cx
        .try_global::<crate::AppGlobals>()
        .map(crate::AppGlobals::catalog)
        .unwrap_or_default();
    let usage = std::fs::read_to_string(root.join("config").join("action_usage.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .unwrap_or(Value::Null);
    let mut rows = Vec::new();
    let mut used = 0usize;
    let mut total = 0i64;
    for item in catalog.items {
        let class_name = if item.identity_class.is_empty() {
            item.id.clone()
        } else {
            item.identity_class.clone()
        };
        let entry = usage.get(&class_name);
        let count = entry
            .and_then(|value| value.get("count"))
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let gui = entry
            .and_then(|value| value.get("gui"))
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let cli = entry
            .and_then(|value| value.get("cli"))
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let last = entry
            .and_then(|value| value.get("last_used"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        total += count;
        if count > 0 {
            used += 1;
        }
        rows.push(UsageRow {
            id: item.id.clone(),
            class_name,
            title: item.plain_title().to_string(),
            category: item.display_group().to_string(),
            count,
            gui,
            cli,
            last,
        });
    }
    rows.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    let selected = select_class
        .and_then(|class_name| rows.iter().position(|row| row.class_name == class_name))
        .unwrap_or(0);
    let unused = rows.len().saturating_sub(used);
    let summary = format!(
        "Actions: {} · Unused: {unused} · Used: {used} · Total calls: {total}",
        rows.len()
    );
    let bounds = Bounds::centered(None, size(px(1100.), px(720.)), cx);
    let window_title = "Show action usage stats - Harrix Swiss Knife";
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::with_title(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitleBar::title_bar_options()),
                ..Default::default()
            },
            window_title,
        ),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, window_title);
            Theme::change(
                if dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                None,
                cx,
            );
            crate::fonts::apply_ui_font(cx);
            cx.new(|_cx| {
                let mut view = UsageView {
                    rows,
                    summary,
                    selected,
                    dark,
                    sort: UsageSort::Count,
                    sort_ascending: false,
                    list_scroll: ScrollHandle::new(),
                    scroll_pending: true,
                };
                view.apply_sort();
                view
            })
        },
    );
}

struct UsageRow {
    id: String,
    class_name: String,
    title: String,
    category: String,
    count: i64,
    gui: i64,
    cli: i64,
    last: String,
}

struct UsageView {
    rows: Vec<UsageRow>,
    summary: String,
    selected: usize,
    dark: bool,
    sort: UsageSort,
    sort_ascending: bool,
    list_scroll: ScrollHandle,
    scroll_pending: bool,
}

impl UsageView {
    fn apply_sort(&mut self) {
        let selected_id = self.rows.get(self.selected).map(|row| row.id.clone());
        let ascending = self.sort_ascending;
        self.rows.sort_by(|a, b| {
            let primary = match self.sort {
                UsageSort::Count => a.count.cmp(&b.count),
                UsageSort::Action => a.title.to_lowercase().cmp(&b.title.to_lowercase()),
                UsageSort::Category => a.category.to_lowercase().cmp(&b.category.to_lowercase()),
                UsageSort::Gui => a.gui.cmp(&b.gui),
                UsageSort::Cli => a.cli.cmp(&b.cli),
                UsageSort::LastUsed => a.last.cmp(&b.last),
            };
            let ordered = if ascending {
                primary
            } else {
                primary.reverse()
            };
            ordered.then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
        });
        if let Some(id) = selected_id {
            self.selected = self.rows.iter().position(|row| row.id == id).unwrap_or(0);
        }
    }

    fn set_sort(&mut self, column: UsageSort, cx: &mut Context<Self>) {
        if self.sort == column {
            self.sort_ascending = !self.sort_ascending;
        } else {
            self.sort = column;
            self.sort_ascending = !matches!(
                column,
                UsageSort::Count | UsageSort::Gui | UsageSort::Cli | UsageSort::LastUsed
            );
        }
        self.apply_sort();
        cx.notify();
    }

    fn run_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.rows.get(self.selected) else {
            return;
        };
        let id = row.id.clone();
        // Close first so the launched action is not nested under the stats window.
        window.remove_window();
        cx.spawn(async move |_, cx| {
            let _ = cx.update(|cx| crate::run_action_id(cx, &id));
        })
        .detach();
    }

    fn save_excel(&self, cx: &mut Context<Self>) {
        let headers = vec![
            "Count".into(),
            "Action".into(),
            "Category".into(),
            "GUI".into(),
            "CLI".into(),
            "Last used".into(),
        ];
        let rows: Vec<Vec<String>> = self
            .rows
            .iter()
            .map(|row| {
                vec![
                    row.count.to_string(),
                    row.title.clone(),
                    row.category.clone(),
                    row.gui.to_string(),
                    row.cli.to_string(),
                    row.last.clone(),
                ]
            })
            .collect();
        let start = cx
            .try_global::<crate::AppGlobals>()
            .map(|globals| globals.project_root().join("temp"))
            .unwrap_or_else(|| PathBuf::from("."));
        crate::table_export::save_with_dialog(
            cx,
            start,
            crate::table_export::suggested_name("action-usage", true),
            headers,
            rows,
            "Action usage".into(),
            |_cx, _result| {},
        );
    }

    fn copy_selected(&self, cx: &mut Context<Self>) {
        let Some(row) = self.rows.get(self.selected) else {
            return;
        };
        let last = if row.last.is_empty() {
            "—"
        } else {
            row.last.as_str()
        };
        let text = format!(
            "{}\t{}\t{}\t{}\t{}\t{last}",
            row.count, row.title, row.category, row.gui, row.cli
        );
        cx.write_to_clipboard(ClipboardItem::new_string(text));
    }

    fn header_button(
        &self,
        id: &'static str,
        label: &'static str,
        column: UsageSort,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.sort == column;
        let mark = if !active {
            ""
        } else if self.sort_ascending {
            " ↑"
        } else {
            " ↓"
        };
        Button::new(id)
            .ghost()
            .label(format!("{label}{mark}"))
            .on_click(cx.listener(move |this, _, _, cx| this.set_sort(column, cx)))
    }
}

impl Render for UsageView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl UsageView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if self.scroll_pending {
            let selected = self.selected;
            self.list_scroll.scroll_to_top_of_item(selected);
            self.scroll_pending = false;
        }
        let selection_bg = if self.dark {
            rgb(0x2A_3A_4C)
        } else {
            rgb(0xEA_F1_F8)
        };
        let selection_border = rgb(0x3A_78_BC);
        let hover_bg = if self.dark {
            rgb(0x2C_2C_2C)
        } else {
            rgb(0xF3_F7_FB)
        };
        let mut list = v_flex()
            .id("usage-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.list_scroll)
            .gap_1()
            .p_2();
        for (index, row) in self.rows.iter().enumerate() {
            let last = if row.last.is_empty() {
                "—"
            } else {
                row.last.as_str()
            };
            let label = format!(
                "{:>4}  {}  [{}]  (gui={} cli={}, last {last})",
                row.count, row.title, row.category, row.gui, row.cli
            );
            let selected = index == self.selected;
            list = list.child(
                div()
                    .id(SharedString::from(format!("usage-{}", row.id)))
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .text_sm()
                    .when(selected, |el| {
                        el.bg(selection_bg)
                            .border_1()
                            .border_color(selection_border)
                    })
                    .when(!selected, |el| el.hover(|style| style.bg(hover_bg)))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected = index;
                        cx.notify();
                    }))
                    .child(label),
            );
        }
        v_flex()
            .size_full()
            .child(crate::caption_chrome::caption_title_bar().child(
                crate::caption_chrome::caption_icon_title(
                    crate::caption_chrome::app_caption_icon_path(cx),
                    "Show action usage stats - Harrix Swiss Knife",
                    "Show action usage stats - Harrix Swiss Knife",
                    if self.dark {
                        rgb(0xF3_F3_F3).into()
                    } else {
                        rgb(0x12_2A_3A).into()
                    },
                    window,
                ),
            ))
            .child(div().px_3().py_2().text_sm().child(self.summary.clone()))
            .child(
                h_flex()
                    .px_3()
                    .pb_1()
                    .gap_1()
                    .child(self.header_button("usage-h-count", "Count", UsageSort::Count, cx))
                    .child(self.header_button("usage-h-action", "Action", UsageSort::Action, cx))
                    .child(self.header_button(
                        "usage-h-category",
                        "Category",
                        UsageSort::Category,
                        cx,
                    ))
                    .child(self.header_button("usage-h-gui", "GUI", UsageSort::Gui, cx))
                    .child(self.header_button("usage-h-cli", "CLI", UsageSort::Cli, cx))
                    .child(self.header_button(
                        "usage-h-last",
                        "Last used",
                        UsageSort::LastUsed,
                        cx,
                    )),
            )
            .child(list)
            .child(
                h_flex()
                    .p_3()
                    .gap_2()
                    .child(
                        Button::new("usage-close")
                            .icon(LucideIcon::X)
                            .label("Close")
                            .on_click(|_, window, _| window.remove_window()),
                    )
                    .child(
                        Button::new("usage-copy")
                            .icon(LucideIcon::ClipboardCopy)
                            .label("Copy")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.copy_selected(cx);
                            })),
                    )
                    .child(
                        Button::new("usage-excel")
                            .icon(LucideIcon::ChartColumn)
                            .label("Save as Excel…")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.save_excel(cx);
                            })),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("usage-run")
                            .icon(LucideIcon::Play)
                            .label("Run")
                            .primary()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.run_selected(window, cx);
                            })),
                    ),
            )
    }
}
