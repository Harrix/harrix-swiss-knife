//! Build online/offline installer EXEs under `install/`.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::android::proc;

use super::http;

pub const STEP_WIPE: &str = "Wipe install/dependencies first";
pub const STEP_BINARIES: &str = "Media binaries (ffmpeg, avifenc, avifdec)";
pub const STEP_INSTALLERS: &str = "Installers (Git, uv, VS Code)";
pub const STEP_REPOS: &str = "Repo snapshots (git archive of siblings)";
pub const STEP_UV_CACHE: &str = "uv cache (isolated; safe while tray is running)";
pub const STEP_BUILD_EXES: &str = "Build installer EXEs (online + offline)";
pub const STEP_OPEN: &str = "Open install/ when finished";
pub const STEP_CLEAN_LOGS: &str = "Clean *.log under install/";

pub const ALL_STEPS: &[&str] = &[
    STEP_WIPE,
    STEP_BINARIES,
    STEP_INSTALLERS,
    STEP_REPOS,
    STEP_UV_CACHE,
    STEP_BUILD_EXES,
    STEP_OPEN,
    STEP_CLEAN_LOGS,
];
pub const DEFAULT_STEPS: &[&str] = &[
    STEP_WIPE,
    STEP_BINARIES,
    STEP_INSTALLERS,
    STEP_REPOS,
    STEP_UV_CACHE,
    STEP_BUILD_EXES,
    STEP_OPEN,
];
pub const QUICK_STEPS: &[&str] = &[STEP_REPOS, STEP_BUILD_EXES, STEP_OPEN];

const LIBAVIF_ZIP: &str = "windows-artifacts.zip";
const FFMPEG_ZIP: &str = "ffmpeg-master-latest-win64-gpl.zip";
const GIT_EXE: &str = "Git-latest-64-bit.exe";
const UV_ZIP: &str = "uv-x86_64-pc-windows-msvc.zip";
const VSCODE_EXE: &str = "VSCodeSetup-x64-latest.exe";
const STUB_SPEC: &str = "9";
const ONLINE_EXE: &str = "harrix-swiss-knife-online.exe";
const OFFLINE_EXE: &str = "harrix-swiss-knife-offline-for-personal-use.exe";

#[derive(Clone, Copy, Default)]
pub struct BuildSteps {
    pub wipe: bool,
    pub binaries: bool,
    pub installers: bool,
    pub repos: bool,
    pub uv_cache: bool,
    pub build_exes: bool,
    pub open_install: bool,
    pub clean_logs: bool,
}

impl BuildSteps {
    pub fn from_labels(labels: &[String]) -> Self {
        Self {
            wipe: labels.iter().any(|item| item == STEP_WIPE),
            binaries: labels.iter().any(|item| item == STEP_BINARIES),
            installers: labels.iter().any(|item| item == STEP_INSTALLERS),
            repos: labels.iter().any(|item| item == STEP_REPOS),
            uv_cache: labels.iter().any(|item| item == STEP_UV_CACHE),
            build_exes: labels.iter().any(|item| item == STEP_BUILD_EXES),
            open_install: labels.iter().any(|item| item == STEP_OPEN),
            clean_logs: labels.iter().any(|item| item == STEP_CLEAN_LOGS),
        }
    }

    pub fn any_work(&self) -> bool {
        self.wipe
            || self.binaries
            || self.installers
            || self.repos
            || self.uv_cache
            || self.build_exes
            || self.clean_logs
    }
}

pub fn default_tray_labels(root: &Path) -> Vec<String> {
    let deps = root.join("install").join("dependencies");
    if !deps.is_dir() {
        return DEFAULT_STEPS
            .iter()
            .map(|item| (*item).to_string())
            .collect();
    }
    let has_binaries = ["ffmpeg.exe", "avifenc.exe", "avifdec.exe"]
        .iter()
        .any(|name| nonempty(&deps.join(name)));
    let has_installers = [GIT_EXE, UV_ZIP, VSCODE_EXE]
        .iter()
        .any(|name| nonempty(&deps.join(name)));
    let uv_cache = deps.join("uv-cache");
    let has_uv = uv_cache.is_dir()
        && uv_cache
            .read_dir()
            .map(|mut i| i.next().is_some())
            .unwrap_or(false);
    if !(has_binaries || has_installers || has_uv) {
        return DEFAULT_STEPS
            .iter()
            .map(|item| (*item).to_string())
            .collect();
    }
    let mut selected = Vec::new();
    if !has_binaries {
        selected.push(STEP_BINARIES.to_string());
    }
    if !has_installers {
        selected.push(STEP_INSTALLERS.to_string());
    }
    selected.push(STEP_REPOS.to_string());
    if !has_uv {
        selected.push(STEP_UV_CACHE.to_string());
    }
    selected.push(STEP_BUILD_EXES.to_string());
    selected.push(STEP_OPEN.to_string());
    selected
}

pub fn run_pipeline(root: &Path, config: &Value, steps: BuildSteps) -> String {
    let mut lines = Vec::new();
    if !steps.any_work() && !steps.open_install {
        return "❌ No steps selected.".into();
    }
    let result = (|| -> Result<(), String> {
        if steps.wipe {
            wipe_dependencies(root, &mut lines)?;
        }
        if steps.binaries {
            populate_binaries(root, config, steps.wipe, &mut lines)?;
        }
        if steps.installers {
            populate_installers(root, config, steps.wipe, &mut lines)?;
        }
        if steps.repos {
            snapshot_repos(root, &mut lines)?;
        }
        if steps.uv_cache {
            populate_uv_cache(root, &mut lines)?;
        }
        if steps.build_exes {
            build_install_exes(root, &mut lines)?;
        }
        if steps.clean_logs {
            clean_logs(root, &mut lines);
        }
        if steps.open_install {
            let path = root.join("install");
            let _ = std::fs::create_dir_all(&path);
            let _ = harrix_rslib::file::open_file_or_folder(&path);
            lines.push(format!("Opened `{}`", path.display()));
        }
        Ok(())
    })();
    if let Err(err) = result {
        lines.push(format!("❌ {err}"));
        return lines.join("\n");
    }
    lines.push("✅ Install EXE pipeline finished.".into());
    lines.join("\n")
}

fn wipe_dependencies(root: &Path, lines: &mut Vec<String>) -> Result<(), String> {
    let deps = root.join("install").join("dependencies");
    if !deps.exists() {
        lines.push(format!(
            "`{}` not present (nothing to wipe).",
            deps.display()
        ));
        return Ok(());
    }
    lines.push(format!("Removing `{}`…", deps.display()));
    std::fs::remove_dir_all(&deps).map_err(|err| err.to_string())?;
    if deps.exists() {
        return Err(format!(
            "Failed to remove `{}`. Close programs using those files and retry.",
            deps.display()
        ));
    }
    lines.push("✅ Dependencies folder removed.".into());
    Ok(())
}

fn populate_binaries(
    root: &Path,
    config: &Value,
    force: bool,
    lines: &mut Vec<String>,
) -> Result<(), String> {
    let deps = root.join("install").join("dependencies");
    std::fs::create_dir_all(&deps).map_err(|err| err.to_string())?;
    lines.push("==> Copy binaries from repo root (if present)".into());
    for name in ["ffmpeg.exe", "avifenc.exe", "avifdec.exe"] {
        let src = root.join(name);
        let dest = deps.join(name);
        if src.is_file() {
            if force || !nonempty(&dest) {
                std::fs::copy(&src, &dest).map_err(|err| err.to_string())?;
                lines.push(format!("  Copied {name}"));
            } else {
                lines.push(format!("  Keep existing {name}"));
            }
        } else {
            lines.push(format!("  Not found: {name} (will rely on zip fallback)"));
        }
    }
    lines.push("==> Download fallback zip archives".into());
    match http::fetch_release_latest("AOMediaCodec", "libavif", root, config)
        .and_then(|release| http::asset_url(&release, Some(LIBAVIF_ZIP), &[]))
    {
        Ok(url) => {
            let dest = deps.join(LIBAVIF_ZIP);
            match http::download_if_needed(&url, &dest, root, config, force) {
                Ok(true) => lines.push(format!("  Downloaded {LIBAVIF_ZIP}")),
                Ok(false) => lines.push(format!("  Keep existing {LIBAVIF_ZIP}")),
                Err(err) => lines.push(format!("  Skip libavif zip: {err}")),
            }
        }
        Err(err) => lines.push(format!("  Skip libavif zip: {err}")),
    }
    match http::fetch_release_latest("BtbN", "FFmpeg-Builds", root, config).and_then(|release| {
        http::asset_url(&release, Some(FFMPEG_ZIP), &[])
            .or_else(|_| http::asset_url(&release, None, &["win64", "gpl", ".zip"]))
    }) {
        Ok(url) => {
            let dest = deps.join(FFMPEG_ZIP);
            match http::download_if_needed(&url, &dest, root, config, force) {
                Ok(true) => lines.push("  Downloaded FFmpeg zip".into()),
                Ok(false) => lines.push(format!("  Keep existing {FFMPEG_ZIP}")),
                Err(err) => lines.push(format!("  Skip FFmpeg zip: {err}")),
            }
        }
        Err(err) => lines.push(format!("  Skip FFmpeg zip: {err}")),
    }
    extract_media_exes(&deps, force, lines);
    Ok(())
}

fn extract_media_exes(deps: &Path, force: bool, lines: &mut Vec<String>) {
    let w_zip = deps.join(LIBAVIF_ZIP);
    if w_zip.is_file() {
        if nonempty(&deps.join("avifenc.exe")) && nonempty(&deps.join("avifdec.exe")) {
            let _ = std::fs::remove_file(&w_zip);
            lines.push(format!("  Removed redundant {LIBAVIF_ZIP}"));
        } else {
            lines.push("==> Extract avifenc.exe / avifdec.exe".into());
            let ok_enc = extract_exe(&w_zip, deps, "avifenc.exe", force);
            let ok_dec = extract_exe(&w_zip, deps, "avifdec.exe", force);
            if ok_enc && ok_dec {
                let _ = std::fs::remove_file(&w_zip);
                lines.push(format!("  Removed {LIBAVIF_ZIP} after extract."));
            }
        }
    }
    let ff_zip = deps.join(FFMPEG_ZIP);
    if ff_zip.is_file() {
        if nonempty(&deps.join("ffmpeg.exe")) {
            let _ = std::fs::remove_file(&ff_zip);
            lines.push(format!("  Removed redundant {FFMPEG_ZIP}"));
        } else {
            lines.push("==> Extract ffmpeg.exe".into());
            if extract_exe(&ff_zip, deps, "ffmpeg.exe", force) {
                let _ = std::fs::remove_file(&ff_zip);
                lines.push(format!("  Removed {FFMPEG_ZIP} after extract."));
            }
        }
    }
}

fn populate_installers(
    root: &Path,
    config: &Value,
    force: bool,
    lines: &mut Vec<String>,
) -> Result<(), String> {
    let deps = root.join("install").join("dependencies");
    std::fs::create_dir_all(&deps).map_err(|err| err.to_string())?;
    lines.push("==> Download Git for Windows installer".into());
    match http::fetch_release_latest("git-for-windows", "git", root, config)
        .and_then(|release| http::asset_url(&release, None, &["64-bit.exe"]))
    {
        Ok(url) => match http::download_if_needed(&url, &deps.join(GIT_EXE), root, config, force) {
            Ok(true) => lines.push(format!("  OK: {GIT_EXE}")),
            Ok(false) => lines.push(format!("  Keep existing {GIT_EXE}")),
            Err(err) => lines.push(format!("  Skip Git: {err}")),
        },
        Err(err) => lines.push(format!("  Skip Git: {err}")),
    }
    lines.push("==> Download uv windows zip".into());
    let uv_url = format!("https://github.com/astral-sh/uv/releases/latest/download/{UV_ZIP}");
    match http::download_if_needed(&uv_url, &deps.join(UV_ZIP), root, config, force) {
        Ok(true) => lines.push(format!("  OK: {UV_ZIP}")),
        Ok(false) => lines.push(format!("  Keep existing {UV_ZIP}")),
        Err(_) => match http::fetch_release_latest("astral-sh", "uv", root, config)
            .and_then(|release| http::asset_url(&release, Some(UV_ZIP), &[]))
        {
            Ok(url) => {
                match http::download_if_needed(&url, &deps.join(UV_ZIP), root, config, force) {
                    Ok(true) => lines.push(format!("  OK: {UV_ZIP} (API)")),
                    Ok(false) => lines.push(format!("  Keep existing {UV_ZIP}")),
                    Err(err) => lines.push(format!("  Skip uv: {err}")),
                }
            }
            Err(err) => lines.push(format!("  Skip uv: {err}")),
        },
    }
    lines.push("==> Download VS Code user installer".into());
    let vscode = "https://update.code.visualstudio.com/latest/win32-x64-user/stable";
    match http::download_if_needed(vscode, &deps.join(VSCODE_EXE), root, config, force) {
        Ok(true) => lines.push(format!("  OK: {VSCODE_EXE}")),
        Ok(false) => lines.push(format!("  Keep existing {VSCODE_EXE}")),
        Err(err) => lines.push(format!("  Skip VS Code: {err}")),
    }
    populate_vscode_ext(root, config, force, lines);
    Ok(())
}

fn populate_vscode_ext(root: &Path, config: &Value, force: bool, lines: &mut Vec<String>) {
    let deps = root.join("install").join("dependencies");
    let folder = deps.join("vscode-extensions");
    let _ = std::fs::create_dir_all(&folder);
    lines.push("==> Download VS Code Python extension (ms-python.python) and dependencies".into());
    let main = folder.join("ms-python.python.vsix");
    let url = marketplace_url("ms-python.python");
    match http::download_if_needed(&url, &main, root, config, force) {
        Ok(downloaded) => {
            let _ = http::unwrap_gzip_if_needed(&main);
            if downloaded {
                lines.push(format!(
                    "  OK: {}",
                    main.file_name().and_then(|n| n.to_str()).unwrap_or("vsix")
                ));
            } else {
                lines.push("  Keep existing ms-python.python.vsix".into());
            }
        }
        Err(err) => {
            lines.push(format!("  Skip ms-python.python: {err}"));
            return;
        }
    }
    let mut dep_ids = read_vsix_deps(&main);
    if dep_ids.is_empty() {
        dep_ids = vec![
            "ms-python.vscode-pylance".into(),
            "ms-python.debugpy".into(),
            "ms-python.vscode-python-envs".into(),
        ];
        lines.push("  Could not parse extensionDependencies; using fallback list".into());
    } else {
        lines.push(format!(
            "  Dependencies from package.json: {}",
            dep_ids.join(", ")
        ));
    }
    for ext_id in dep_ids {
        if ext_id.eq_ignore_ascii_case("ms-python.python") {
            continue;
        }
        let dest = folder.join(format!("{ext_id}.vsix"));
        match http::download_if_needed(&marketplace_url(&ext_id), &dest, root, config, force) {
            Ok(true) => {
                let _ = http::unwrap_gzip_if_needed(&dest);
                lines.push(format!(
                    "  OK: {}",
                    dest.file_name().and_then(|n| n.to_str()).unwrap_or("vsix")
                ));
            }
            Ok(false) => lines.push(format!(
                "  Keep existing {}",
                dest.file_name().and_then(|n| n.to_str()).unwrap_or("vsix")
            )),
            Err(err) => lines.push(format!("  Skip {ext_id}: {err}")),
        }
    }
}

fn marketplace_url(id: &str) -> String {
    let (publisher, name) = id.split_once('.').unwrap_or(("", id));
    format!(
        "https://marketplace.visualstudio.com/_apis/public/gallery/publishers/{publisher}/vsextensions/{name}/latest/vspackage"
    )
}

fn read_vsix_deps(path: &Path) -> Vec<String> {
    let Ok(file) = std::fs::File::open(path) else {
        return Vec::new();
    };
    let Ok(mut archive) = zip::ZipArchive::new(file) else {
        return Vec::new();
    };
    let mut names: Vec<String> = (0..archive.len())
        .filter_map(|i| {
            archive
                .by_index(i)
                .ok()
                .and_then(|item| item.name().ok().map(|name| name.replace('\\', "/")))
        })
        .filter(|name| name.ends_with("package.json"))
        .collect();
    names.sort_by_key(|name| (!name.starts_with("extension/"), name.len()));
    let Some(name) = names.first() else {
        return Vec::new();
    };
    let Ok(mut file) = archive.by_name(name) else {
        return Vec::new();
    };
    let mut text = String::new();
    if std::io::Read::read_to_string(&mut file, &mut text).is_err() {
        return Vec::new();
    }
    let Ok(data) = serde_json::from_str::<Value>(&text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for key in ["extensionDependencies", "extensionPack"] {
        if let Some(list) = data.get(key).and_then(Value::as_array) {
            for item in list {
                if let Some(id) = item.as_str() {
                    if !out.iter().any(|existing| existing == id) {
                        out.push(id.to_string());
                    }
                }
            }
        }
    }
    out
}

fn snapshot_repos(root: &Path, lines: &mut Vec<String>) -> Result<(), String> {
    if super::shortcut::which("git").is_none() {
        return Err("git is not on PATH".into());
    }
    let deps = root.join("install").join("dependencies");
    std::fs::create_dir_all(&deps).map_err(|err| err.to_string())?;
    let stage = deps.join(format!("repos.stage.{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&stage);
    std::fs::create_dir_all(&stage).map_err(|err| err.to_string())?;
    lines.push("==> Snapshot sibling repos (git archive HEAD)".into());
    let mut all_ok = true;
    let parent = root.parent().unwrap_or(root);
    let repos = [
        ("harrix-pylib", parent.join("harrix-pylib")),
        ("harrix-pyssg", parent.join("harrix-pyssg")),
        ("harrix-swiss-knife", root.to_path_buf()),
    ];
    for (name, path) in repos {
        if !path.join(".git").exists() {
            lines.push(format!(
                "  Skip {name}: not a git repo at {}",
                path.display()
            ));
            all_ok = false;
            continue;
        }
        let out = stage.join(format!("{name}.zip"));
        lines.push(format!("  git archive {name} -> {}", out.display()));
        let result = proc::run(
            "git",
            &[
                "archive",
                "--format=zip",
                &format!("--output={}", out.display()),
                "HEAD",
            ],
            Some(&path),
            None,
            Some(Duration::from_secs(120)),
        );
        if !result.text().trim().is_empty() {
            lines.push(result.text());
        }
        if !result.ok || !nonempty(&out) {
            lines.push(format!(
                "  {name}: git archive failed (code {})",
                result.code
            ));
            all_ok = false;
        } else {
            lines.push(format!("  OK: {name}"));
        }
    }
    if all_ok {
        lines.push("  Swap repos snapshot (stage -> final)".into());
        let final_dir = deps.join("repos");
        let _ = std::fs::remove_dir_all(&final_dir);
        std::fs::rename(&stage, &final_dir).or_else(|_| {
            copy_dir(&stage, &final_dir)?;
            let _ = std::fs::remove_dir_all(&stage);
            Ok::<(), String>(())
        })?;
        Ok(())
    } else {
        let _ = std::fs::remove_dir_all(&stage);
        Err("Repo snapshot incomplete; kept previous repos/ if any".into())
    }
}

fn populate_uv_cache(root: &Path, lines: &mut Vec<String>) -> Result<(), String> {
    let uv = find_uv().ok_or_else(|| "uv is not on PATH".to_string())?;
    let deps = root.join("install").join("dependencies");
    std::fs::create_dir_all(&deps).map_err(|err| err.to_string())?;
    let py_version = python_version(root);
    let py_cache = deps.join("uv-python-cache");
    std::fs::create_dir_all(&py_cache).map_err(|err| err.to_string())?;
    let tmp = std::env::temp_dir().join(format!("hsk-uv-warm-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(tmp.join("python-install")).map_err(|err| err.to_string())?;
    lines.push("==> Populate uv python cache (managed CPython, isolated install dir)".into());
    let env = uv_env(
        None,
        Some(&py_cache),
        Some(&tmp.join("python-install")),
        None,
    );
    let install = proc::run(
        &uv.display().to_string(),
        &["python", "install", &py_version],
        Some(root),
        Some(&env),
        Some(Duration::from_secs(600)),
    );
    if !install.text().is_empty() {
        lines.push(install.text());
    }
    if !install.ok {
        lines.push(format!(
            "  uv python install exited with code {} (continue; package cache still runs)",
            install.code
        ));
    } else {
        lines.push(format!(
            "  OK: managed Python {py_version} cached in uv-python-cache"
        ));
    }
    lines.push("==> Populate uv cache (sibling repos, isolated venvs)".into());
    let stage = deps.join(format!("uv-cache.stage.{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&stage);
    std::fs::create_dir_all(&stage).map_err(|err| err.to_string())?;
    let mut all_ok = true;
    let parent = root.parent().unwrap_or(root);
    let repos = [
        ("harrix-pylib", parent.join("harrix-pylib")),
        ("harrix-pyssg", parent.join("harrix-pyssg")),
        ("harrix-swiss-knife", root.to_path_buf()),
    ];
    for (name, path) in repos {
        if !path.join("pyproject.toml").is_file() {
            lines.push(format!(
                "  Skip {name}: pyproject.toml not found at {}",
                path.display()
            ));
            all_ok = false;
            continue;
        }
        let venv = tmp.join("venvs").join(name);
        let env = uv_env(
            Some(&stage),
            Some(&py_cache),
            Some(&tmp.join("python-install")),
            Some(&venv),
        );
        lines.push(format!("  uv sync in {name} ({})", path.display()));
        let result = proc::run(
            &uv.display().to_string(),
            &["sync", "--python", &py_version],
            Some(&path),
            Some(&env),
            Some(Duration::from_secs(1800)),
        );
        if !result.text().is_empty() {
            lines.push(result.text());
        }
        if !result.ok {
            lines.push(format!(
                "  {name}: uv sync exited with code {}",
                result.code
            ));
            all_ok = false;
        } else {
            lines.push(format!("  OK: {name}"));
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
    if all_ok {
        lines.push("  Swap uv cache (stage -> final)".into());
        let final_dir = deps.join("uv-cache");
        let _ = std::fs::remove_dir_all(&final_dir);
        std::fs::rename(&stage, &final_dir).or_else(|_| {
            copy_dir(&stage, &final_dir)?;
            let _ = std::fs::remove_dir_all(&stage);
            Ok::<(), String>(())
        })?;
        Ok(())
    } else {
        let _ = std::fs::remove_dir_all(&stage);
        Err("uv cache incomplete; kept previous uv-cache/ if any".into())
    }
}

fn build_install_exes(root: &Path, lines: &mut Vec<String>) -> Result<(), String> {
    let deps = root.join("install").join("dependencies");
    if !deps.is_dir() {
        return Err(format!("Not found: {}", deps.display()));
    }
    let mut omit = Vec::new();
    if nonempty(&deps.join("avifenc.exe"))
        && nonempty(&deps.join("avifdec.exe"))
        && deps.join(LIBAVIF_ZIP).is_file()
    {
        omit.push(LIBAVIF_ZIP);
    }
    if nonempty(&deps.join("ffmpeg.exe")) && deps.join(FFMPEG_ZIP).is_file() {
        omit.push(FFMPEG_ZIP);
    }
    if !omit.is_empty() {
        lines.push(format!(
            "  Omitting redundant media zips: {}",
            omit.join(", ")
        ));
    }
    cleanup_staging(&deps, lines);
    let install = root.join("install");
    let online_zip = install.join(".payload-online.zip");
    let offline_zip = install.join(".payload-offline.zip");
    let meta = build_meta(root);
    lines.push("==> Build payload zips (direct from dependencies/, compresslevel=1)".into());
    zip_dependencies(
        &deps,
        &online_zip,
        &["repos", "uv-cache", "uv-python-cache"],
        &omit,
        &meta,
    )?;
    lines.push(format!(
        "  Online payload: {} ({} MB)",
        online_zip
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("zip"),
        online_zip
            .metadata()
            .map(|m| m.len() / (1024 * 1024))
            .unwrap_or(0)
    ));
    zip_dependencies(&deps, &offline_zip, &[], &omit, &meta)?;
    lines.push(format!(
        "  Offline payload: {} ({} MB)",
        offline_zip
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("zip"),
        offline_zip
            .metadata()
            .map(|m| m.len() / (1024 * 1024))
            .unwrap_or(0)
    ));
    let stub = ensure_stub(root, lines)?;
    let online_exe = install.join(ONLINE_EXE);
    let offline_exe = install.join(OFFLINE_EXE);
    lines.push(format!(
        "==> Pack installer EXEs\n  {}\n  {}",
        online_exe.display(),
        offline_exe.display()
    ));
    append_overlay(&stub, &online_zip, &online_exe)?;
    lines.push(format!(
        "✅ Created: {} ({} MB)",
        online_exe.display(),
        online_exe
            .metadata()
            .map(|m| m.len() / (1024 * 1024))
            .unwrap_or(0)
    ));
    append_overlay(&stub, &offline_zip, &offline_exe)?;
    lines.push(format!(
        "✅ Created: {} ({} MB)",
        offline_exe.display(),
        offline_exe
            .metadata()
            .map(|m| m.len() / (1024 * 1024))
            .unwrap_or(0)
    ));
    let _ = std::fs::remove_file(online_zip);
    let _ = std::fs::remove_file(offline_zip);
    Ok(())
}

fn ensure_stub(root: &Path, lines: &mut Vec<String>) -> Result<PathBuf, String> {
    let work = root.join("install").join(".installer-stub");
    let out = work
        .join("dist")
        .join("harrix-swiss-knife-installer-stub.exe");
    let version_file = work.join("stub-version.txt");
    let stale = std::fs::read_to_string(&version_file)
        .unwrap_or_default()
        .trim()
        != STUB_SPEC;
    if out.is_file() && !stale {
        lines.push(format!("  Reusing installer stub: {}", out.display()));
        return Ok(out);
    }
    let python = root.join(".venv").join("Scripts").join("python.exe");
    let python = if python.is_file() {
        python
    } else {
        PathBuf::from("python")
    };
    let check = proc::run(
        &python.display().to_string(),
        &["-c", "import PyInstaller"],
        Some(root),
        None,
        Some(Duration::from_secs(30)),
    );
    if !check.ok {
        return Err("PyInstaller is required. Install with: uv sync --group dev".into());
    }
    std::fs::create_dir_all(work.join("dist")).map_err(|err| err.to_string())?;
    std::fs::create_dir_all(work.join("build")).map_err(|err| err.to_string())?;
    let entry = work.join("stub_main.py");
    std::fs::write(
        &entry,
        "from harrix_swiss_knife.installer.wizard import main\n\nif __name__ == '__main__':\n    main()\n",
    )
    .map_err(|err| err.to_string())?;
    let mut args = vec![
        "-m".into(),
        "PyInstaller".into(),
        "--noconfirm".into(),
        "--clean".into(),
        "--onefile".into(),
        "--windowed".into(),
        "--uac-admin".into(),
        "--name".into(),
        "harrix-swiss-knife-installer-stub".into(),
        "--distpath".into(),
        work.join("dist").display().to_string(),
        "--workpath".into(),
        work.join("build").display().to_string(),
        "--specpath".into(),
        work.display().to_string(),
        "--paths".into(),
        root.join("src").display().to_string(),
    ];
    let icon = root.join("src/harrix_swiss_knife/assets/app.ico");
    if icon.is_file() {
        args.push("--icon".into());
        args.push(icon.display().to_string());
        args.push("--add-data".into());
        args.push(format!("{};harrix_swiss_knife/assets", icon.display()));
    }
    let logo = root.join("src/harrix_swiss_knife/assets/logo.svg");
    if logo.is_file() {
        args.push("--add-data".into());
        args.push(format!("{};harrix_swiss_knife/assets", logo.display()));
    }
    args.extend([
        "--collect-all".into(),
        "PySide6".into(),
        "--collect-data".into(),
        "certifi".into(),
        "--collect-submodules".into(),
        "harrix_swiss_knife.installer".into(),
        "--hidden-import".into(),
        "harrix_swiss_knife.desktop_shortcut".into(),
        "--hidden-import".into(),
        "harrix_swiss_knife.integrations.http_download".into(),
        "--hidden-import".into(),
        "harrix_swiss_knife.integrations.http_transport".into(),
        "--hidden-import".into(),
        "clr".into(),
        "--hidden-import".into(),
        "pythonnet".into(),
        "--exclude-module".into(),
        "harrix_pylib".into(),
        "--exclude-module".into(),
        "harrix_pyssg".into(),
        "--exclude-module".into(),
        "harrix_swiss_knife.actions".into(),
        "--exclude-module".into(),
        "harrix_swiss_knife.apps".into(),
        "--exclude-module".into(),
        "harrix_swiss_knife.integrations.ai".into(),
        "--exclude-module".into(),
        "harrix_swiss_knife.integrations.bothub_client".into(),
        entry.display().to_string(),
    ]);
    lines.push("==> Freeze installer stub (PyInstaller one-file)".into());
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let env = vec![("PYTHONPATH".into(), root.join("src").display().to_string())];
    let proc = proc::run(
        &python.display().to_string(),
        &arg_refs,
        Some(root),
        Some(&env),
        Some(Duration::from_secs(1800)),
    );
    if !proc.text().is_empty() {
        let text = proc.text();
        lines.push(
            text.chars()
                .rev()
                .take(4000)
                .collect::<String>()
                .chars()
                .rev()
                .collect(),
        );
    }
    if !proc.ok || !out.is_file() {
        return Err(format!(
            "PyInstaller failed (exit {}); stub missing at {}",
            proc.code,
            out.display()
        ));
    }
    std::fs::write(version_file, STUB_SPEC).map_err(|err| err.to_string())?;
    lines.push(format!("✅ Stub ready: {}", out.display()));
    Ok(out)
}

fn zip_dependencies(
    deps: &Path,
    zip_path: &Path,
    exclude_dirs: &[&str],
    omit_files: &[&str],
    meta: &str,
) -> Result<(), String> {
    let _ = std::fs::remove_file(zip_path);
    let file = std::fs::File::create(zip_path).map_err(|err| err.to_string())?;
    let mut zip = ZipWriter::new(file);
    let deflated = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(1));
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("build_meta.json", deflated)
        .map_err(|err| err.to_string())?;
    zip.write_all(meta.as_bytes())
        .map_err(|err| err.to_string())?;
    let mut children: Vec<PathBuf> = deps
        .read_dir()
        .map_err(|err| err.to_string())?
        .flatten()
        .map(|entry| entry.path())
        .collect();
    children.sort_by_key(|path| {
        path.file_name()
            .map(|n| n.to_string_lossy().to_ascii_lowercase())
    });
    for child in children {
        let name = child.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if child.is_dir() {
            if exclude_dirs.contains(&name)
                || name.starts_with("repos.stage.")
                || name.starts_with("uv-cache.stage.")
            {
                continue;
            }
            let store = name == "uv-cache" || name == "uv-python-cache";
            let options = if store { stored } else { deflated };
            for path in walk_files(&child) {
                let rel = path
                    .strip_prefix(deps)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                zip.start_file(format!("dependencies/{rel}"), options)
                    .map_err(|err| err.to_string())?;
                let data = std::fs::read(&path).map_err(|err| err.to_string())?;
                zip.write_all(&data).map_err(|err| err.to_string())?;
            }
            continue;
        }
        if child.extension().and_then(|ext| ext.to_str()) == Some("log")
            || omit_files.contains(&name)
        {
            continue;
        }
        zip.start_file(format!("dependencies/{name}"), deflated)
            .map_err(|err| err.to_string())?;
        let data = std::fs::read(&child).map_err(|err| err.to_string())?;
        zip.write_all(&data).map_err(|err| err.to_string())?;
    }
    zip.finish().map_err(|err| err.to_string())?;
    Ok(())
}

fn append_overlay(stub: &Path, zip_path: &Path, out: &Path) -> Result<(), String> {
    let zip_bytes = std::fs::read(zip_path).map_err(|err| err.to_string())?;
    let stub_bytes = std::fs::read(stub).map_err(|err| err.to_string())?;
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    let mut file = std::fs::File::create(out).map_err(|err| err.to_string())?;
    file.write_all(&stub_bytes).map_err(|err| err.to_string())?;
    file.write_all(&zip_bytes).map_err(|err| err.to_string())?;
    file.write_all(&(zip_bytes.len() as u64).to_le_bytes())
        .map_err(|err| err.to_string())?;
    file.write_all(b"HSK1").map_err(|err| err.to_string())?;
    Ok(())
}

fn extract_exe(zip_path: &Path, dest: &Path, exe_name: &str, overwrite: bool) -> bool {
    let target = dest.join(exe_name);
    if nonempty(&target) && !overwrite {
        return true;
    }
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
        return std::fs::write(&target, data).is_ok();
    }
    false
}

fn clean_logs(root: &Path, lines: &mut Vec<String>) {
    let mut removed = 0usize;
    for dir in [
        root.join("install"),
        root.join("install").join("dependencies"),
    ] {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() && path.extension().and_then(|ext| ext.to_str()) == Some("log") {
                    if std::fs::remove_file(&path).is_ok() {
                        removed += 1;
                        lines.push(format!("  Removed: {}", path.display()));
                    }
                }
            }
        }
    }
    lines.push(format!("✅ Removed {removed} log file(s)."));
}

fn cleanup_staging(deps: &Path, lines: &mut Vec<String>) {
    if let Ok(entries) = std::fs::read_dir(deps) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if path.is_dir()
                && (name.starts_with("repos.stage.") || name.starts_with("uv-cache.stage."))
            {
                lines.push(format!(
                    "  Removing stale dependencies staging folder: {name}"
                ));
                let _ = std::fs::remove_dir_all(path);
            }
        }
    }
}

fn build_meta(root: &Path) -> String {
    let version = read_pyproject_version(root);
    let git = proc::run(
        "git",
        &["rev-parse", "--short", "HEAD"],
        Some(root),
        None,
        None,
    )
    .stdout
    .trim()
    .to_string();
    let built = super::data::today();
    serde_json::json!({
        "version": version,
        "built_at": built,
        "git": git,
    })
    .to_string()
}

fn read_pyproject_version(root: &Path) -> String {
    let text = std::fs::read_to_string(root.join("pyproject.toml")).unwrap_or_default();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("version") {
            if let Some(value) = rest.split('=').nth(1) {
                return value.trim().trim_matches('"').to_string();
            }
        }
    }
    "unknown".into()
}

fn python_version(root: &Path) -> String {
    std::fs::read_to_string(root.join(".python-version"))
        .ok()
        .and_then(|text| text.lines().next().map(|line| line.trim().to_string()))
        .filter(|line| !line.is_empty())
        .unwrap_or_else(|| "3.13".into())
}

fn uv_env(
    cache: Option<&Path>,
    python_cache: Option<&Path>,
    python_install: Option<&Path>,
    project_env: Option<&Path>,
) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> = std::env::vars().collect();
    env.retain(|(key, _)| key != "VIRTUAL_ENV" && key != "PYTHONHOME" && key != "UV_PYTHON");
    if let Some(path) = cache {
        env.push(("UV_CACHE_DIR".into(), path.display().to_string()));
    }
    if let Some(path) = python_cache {
        env.push(("UV_PYTHON_CACHE_DIR".into(), path.display().to_string()));
    }
    if let Some(path) = python_install {
        env.push(("UV_PYTHON_INSTALL_DIR".into(), path.display().to_string()));
    }
    if let Some(path) = project_env {
        env.push(("UV_PROJECT_ENVIRONMENT".into(), path.display().to_string()));
    }
    env
}

pub fn find_uv() -> Option<PathBuf> {
    if let Some(path) = super::shortcut::which("uv") {
        return Some(path);
    }
    let home = dirs_home();
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let candidates = [
        home.join(".local").join("bin").join("uv.exe"),
        PathBuf::from(&local)
            .join("Programs")
            .join("uv")
            .join("uv.exe"),
        PathBuf::from(&local)
            .join("Microsoft")
            .join("WinGet")
            .join("Links")
            .join("uv.exe"),
        PathBuf::from(&local)
            .join("Microsoft")
            .join("WindowsApps")
            .join("uv.exe"),
        PathBuf::from(std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into()))
            .join("uv")
            .join("uv.exe"),
    ];
    candidates.into_iter().find(|path| path.is_file())
}

fn dirs_home() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn nonempty(path: &Path) -> bool {
    path.is_file() && path.metadata().map(|meta| meta.len()).unwrap_or(0) > 0
}

fn walk_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.is_file() {
                out.push(path);
            }
        }
    }
    walk(root, &mut out);
    out.sort();
    out
}

fn copy_dir(src: &Path, dest: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dest).map_err(|err| err.to_string())?;
    for path in walk_files(src) {
        let rel = path.strip_prefix(src).unwrap_or(&path);
        let target = dest.join(rel);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        std::fs::copy(&path, &target).map_err(|err| err.to_string())?;
    }
    Ok(())
}
