//! Update Harrix Swiss Knife and sibling repos.

use std::path::{Path, PathBuf};

use serde_json::Value;
use zip::ZipArchive;

use crate::android::proc;

use super::data;
use super::http;

pub const PROJECT_NAMES: [&str; 3] = ["harrix-swiss-knife", "harrix-pylib", "harrix-pyssg"];
pub const DIRTY_COMMIT: &str = "Commit all changes and pull";
pub const DIRTY_SKIP: &str = "Skip this repository";
pub const DIRTY_CANCEL: &str = "Cancel entire update";

#[derive(Clone)]
pub enum UpdateKind {
    GitPull { commit_message: Option<String> },
    Zip,
    Skip { reason: String },
}

#[derive(Clone)]
pub struct UpdateStep {
    pub path: PathBuf,
    pub kind: UpdateKind,
}

pub fn collect_project_paths(config: &Value) -> Result<Vec<PathBuf>, String> {
    let Some(list) = config
        .get("paths_python_projects")
        .and_then(Value::as_array)
    else {
        return Err("❌ config \"paths_python_projects\" must be a list.".into());
    };
    let mut by_name = std::collections::HashMap::new();
    for entry in list {
        let path = PathBuf::from(entry.as_str().unwrap_or(""));
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if PROJECT_NAMES.contains(&name) && !by_name.contains_key(name) {
            by_name.insert(name.to_string(), path.canonicalize().unwrap_or(path));
        }
    }
    let ordered: Vec<PathBuf> = PROJECT_NAMES
        .iter()
        .filter_map(|name| by_name.get(*name).cloned())
        .collect();
    if ordered.is_empty() {
        return Err(format!(
            "❌ None of {:?} found in \"paths_python_projects\". Add them in config.json.",
            PROJECT_NAMES
        ));
    }
    Ok(ordered)
}

pub fn dirty_tree(path: &Path) -> bool {
    let status = proc::run("git", &["status", "--porcelain"], Some(path), None, None);
    status.ok && !status.stdout.trim().is_empty()
}

pub fn run_updates(root: &Path, config: &Value, steps: &[UpdateStep]) -> (String, bool) {
    let owner = config
        .get("github_user")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Harrix")
        .to_string();
    let tmp = std::env::temp_dir().join(format!("hsk-update-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let _ = std::fs::create_dir_all(&tmp);
    let mut lines = Vec::new();
    let mut extracted = std::collections::HashMap::new();
    for step in steps {
        if !matches!(step.kind, UpdateKind::Zip) {
            continue;
        }
        if let Some(src) = download_zip(
            &step.path,
            &owner,
            root,
            config,
            &tmp.join(file_name(&step.path)),
            &mut lines,
        ) {
            extracted.insert(step.path.clone(), src);
        }
    }
    let mut updated = Vec::new();
    let mut merge_tasks = Vec::new();
    for step in steps {
        match &step.kind {
            UpdateKind::Skip { reason } => {
                lines.push(format!("⏭️ {}: {reason}", file_name(&step.path)));
            }
            UpdateKind::GitPull { commit_message } => {
                if let Some(task) = git_pull(&step.path, commit_message.as_deref(), &mut lines) {
                    merge_tasks.push(task);
                }
                if lines.iter().any(|line| {
                    line.contains(&format!("✅ {}: pull completed.", file_name(&step.path)))
                }) {
                    updated.push(file_name(&step.path));
                }
            }
            UpdateKind::Zip => {
                let Some(src) = extracted.get(&step.path) else {
                    continue;
                };
                if let Some(task) = apply_zip(
                    &step.path,
                    src,
                    &tmp.join(format!("apply-{}", file_name(&step.path))),
                    &mut lines,
                ) {
                    merge_tasks.push(task);
                }
                if lines.iter().any(|line| {
                    line.contains(&format!("✅ {}: updated from ZIP.", file_name(&step.path)))
                        || line.contains("✅ harrix-swiss-knife: tree updated from ZIP.")
                }) {
                    updated.push(file_name(&step.path));
                }
            }
        }
    }
    for task in merge_tasks {
        merge_config(root, &task, &mut lines);
    }
    let _ = std::fs::remove_dir_all(&tmp);
    let offer = !updated.is_empty();
    if offer {
        lines.push(format!(
            "Updated: {}. Restart now so the new code is loaded?",
            updated.join(", ")
        ));
    }
    (lines.join("\n"), offer)
}

struct MergeTask {
    config_path: PathBuf,
    local: Option<Value>,
    incoming: Option<Value>,
    error: Option<String>,
    local_read_error: String,
}

fn git_pull(
    repo: &Path,
    commit_message: Option<&str>,
    lines: &mut Vec<String>,
) -> Option<MergeTask> {
    let name = file_name(repo);
    let swiss = name == "harrix-swiss-knife";
    let cfg = repo.join("config").join("config.json");
    let (local, local_err) = if swiss { load_json(&cfg) } else { (None, None) };
    if let Some(err) = local_err.clone() {
        lines.push(format!(
            "⚠️ {name}: could not read local config.json: {err}"
        ));
    }
    if let Some(message) = commit_message {
        lines.push(format!("🔵 {name}: committing local changes…"));
        let add = proc::run("git", &["add", "-A"], Some(repo), None, None);
        if !add.ok {
            lines.push(format!("❌ git add failed: {}", add.text()));
            return None;
        }
        let commit = proc::run("git", &["commit", "-m", message], Some(repo), None, None);
        if !commit.ok {
            lines.push(format!("❌ git commit failed: {}", commit.text()));
            return None;
        }
        lines.push(format!("✅ {name}: committed."));
    }
    lines.push(format!("🔵 {name}: git pull --ff-only…"));
    let pull = proc::run("git", &["pull", "--ff-only"], Some(repo), None, None);
    if !pull.text().trim().is_empty() {
        lines.push(pull.text());
    }
    if !pull.ok {
        lines.push(format!("❌ {name}: git pull failed (exit {}).", pull.code));
        return None;
    }
    lines.push(format!("✅ {name}: pull completed."));
    if !swiss {
        return None;
    }
    let (incoming, inc_err) = load_json(&cfg);
    if let Some(err) = inc_err.clone() {
        lines.push(format!(
            "❌ {name}: config.json after pull is invalid: {err}"
        ));
    }
    Some(MergeTask {
        config_path: cfg,
        local,
        incoming,
        error: inc_err,
        local_read_error: local_err.unwrap_or_default(),
    })
}

fn download_zip(
    dest: &Path,
    owner: &str,
    root: &Path,
    config: &Value,
    work: &Path,
    lines: &mut Vec<String>,
) -> Option<PathBuf> {
    let repo = file_name(dest);
    let branch = resolve_branch(owner, &repo, root, config, lines);
    let url = format!("https://github.com/{owner}/{repo}/archive/refs/heads/{branch}.zip");
    lines.push(format!("⬇️ {repo}: downloading {url} …"));
    let _ = std::fs::create_dir_all(work);
    let zip_path = work.join(format!("{repo}.zip"));
    if let Err(err) = http::download_to_path(&url, &zip_path, root, config) {
        lines.push(format!("❌ {repo}: ZIP download/extract failed: {err}"));
        return None;
    }
    let extract = work.join("extracted");
    let _ = std::fs::create_dir_all(&extract);
    if extract_zip(&zip_path, &extract).is_err() {
        lines.push(format!("❌ {repo}: ZIP download/extract failed"));
        return None;
    }
    let members: Vec<PathBuf> = extract
        .read_dir()
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.file_name().is_some())
        .collect();
    if members.len() != 1 || !members[0].is_dir() {
        lines.push(format!("❌ {repo}: unexpected ZIP layout."));
        return None;
    }
    Some(members[0].clone())
}

fn apply_zip(dest: &Path, src: &Path, tmp: &Path, lines: &mut Vec<String>) -> Option<MergeTask> {
    let name = file_name(dest);
    if name != "harrix-swiss-knife" {
        lines.push(format!("🔵 {name}: replacing directory contents…"));
        if let Err(err) = replace_tree(dest, src, &[".venv"]) {
            lines.push(format!("❌ {name}: ZIP update failed: {err}"));
            return None;
        }
        if dest.join(".venv").exists() {
            lines.push(format!("✅ {name}: kept .venv."));
        }
        lines.push(format!("✅ {name}: updated from ZIP."));
        return None;
    }
    let cfg = dest.join("config").join("config.json");
    let (local, local_err) = load_json(&cfg);
    if let Some(err) = local_err.clone() {
        lines.push(format!(
            "⚠️ harrix-swiss-knife: could not read local config.json: {err}"
        ));
    }
    let bak = tmp.join("config_bak");
    let _ = std::fs::create_dir_all(tmp);
    if dest.join("config").is_dir() {
        let _ = copy_tree(&dest.join("config"), &bak);
    }
    lines.push("🔵 harrix-swiss-knife: replacing directory contents (ZIP)…".into());
    if let Err(err) = replace_tree(dest, src, &[".venv", "data", "temp", "logs", "api-keys"]) {
        lines.push(format!("❌ harrix-swiss-knife: ZIP update failed: {err}"));
        return None;
    }
    let kept: Vec<&str> = [".venv", "data", "temp", "logs", "api-keys"]
        .into_iter()
        .filter(|name| dest.join(name).exists())
        .collect();
    if !kept.is_empty() {
        lines.push(format!("✅ Preserved: {}.", kept.join(", ")));
    }
    if bak.is_dir() {
        let _ = std::fs::create_dir_all(dest.join("config"));
        restore_config_except_json(&bak, &dest.join("config"));
        lines.push("✅ Restored config/* from backup (except config.json).".into());
    }
    let (incoming, inc_err) = load_json(&cfg);
    if let Some(err) = inc_err.clone() {
        lines.push(format!(
            "❌ harrix-swiss-knife: config.json invalid after ZIP: {err}"
        ));
    }
    lines.push("✅ harrix-swiss-knife: tree updated from ZIP.".into());
    Some(MergeTask {
        config_path: cfg,
        local,
        incoming,
        error: inc_err,
        local_read_error: local_err.unwrap_or_default(),
    })
}

fn merge_config(root: &Path, task: &MergeTask, lines: &mut Vec<String>) {
    if task.error.is_some() {
        return;
    }
    if !task.local_read_error.is_empty() {
        lines.push(format!(
            "⚠️ {}: skipping config merge ({}).",
            task.config_path.display(),
            task.local_read_error
        ));
        return;
    }
    let Some(incoming) = task.incoming.clone() else {
        return;
    };
    if task.local.is_none() {
        let _ = std::fs::write(
            &task.config_path,
            harrix_rslib::dev::dumps_pretty_json(&incoming),
        );
        lines.push("✅ Wrote config.json (no previous local JSON).".into());
        return;
    }
    let Some(local) = task.local.clone() else {
        return;
    };
    let mut merged = deep_merge(&incoming, &local);
    data::relocate_sqlite_paths(&mut merged, Some(&local));
    let created = data::ensure_missing_tracker_databases(root, &mut merged);
    let _ = std::fs::write(
        &task.config_path,
        harrix_rslib::dev::dumps_pretty_json(&merged),
    );
    lines.push(format!(
        "✅ Merged {} (kept local values, added new keys).",
        task.config_path.display()
    ));
    if !created.is_empty() {
        lines.push(format!(
            "✅ Created missing database(s): {}.",
            created.join(", ")
        ));
    }
}

fn deep_merge(incoming: &Value, local: &Value) -> Value {
    match (incoming, local) {
        (Value::Object(inc), Value::Object(loc)) => {
            let mut merged = serde_json::Map::new();
            for (key, inc_val) in inc {
                if let Some(loc_val) = loc.get(key) {
                    if key == "hotkeys" {
                        merged.insert(key.clone(), merge_hotkeys(loc_val, inc_val));
                    } else {
                        merged.insert(key.clone(), deep_merge(inc_val, loc_val));
                    }
                } else {
                    merged.insert(key.clone(), inc_val.clone());
                }
            }
            for (key, loc_val) in loc {
                if !merged.contains_key(key) {
                    merged.insert(key.clone(), loc_val.clone());
                }
            }
            Value::Object(merged)
        }
        _ => local.clone(),
    }
}

fn merge_hotkeys(local: &Value, incoming: &Value) -> Value {
    let Some(local_list) = local.as_array() else {
        return incoming.clone();
    };
    let Some(incoming_list) = incoming.as_array() else {
        return local.clone();
    };
    let mut result = local_list.clone();
    let mut seen = std::collections::HashSet::new();
    for item in local_list {
        if let Some(action) = item.get("action").and_then(Value::as_str) {
            seen.insert(action.to_string());
        }
    }
    for item in incoming_list {
        if let Some(action) = item.get("action").and_then(Value::as_str) {
            if !seen.contains(action) {
                result.push(item.clone());
                seen.insert(action.to_string());
            }
        }
    }
    Value::Array(result)
}

fn resolve_branch(
    owner: &str,
    repo: &str,
    root: &Path,
    config: &Value,
    lines: &mut Vec<String>,
) -> String {
    let url = format!("https://api.github.com/repos/{owner}/{repo}");
    match http::fetch_json(&url, root, config) {
        Ok(data) => data
            .get("default_branch")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("main")
            .to_string(),
        Err(err) => {
            lines.push(format!(
                "⚠️ {repo}: could not resolve default branch ({err}); falling back to `main`."
            ));
            "main".into()
        }
    }
}

fn replace_tree(dest: &Path, src: &Path, keep: &[&str]) -> Result<(), String> {
    if dest.is_dir() {
        for entry in dest.read_dir().map_err(|err| err.to_string())?.flatten() {
            let path = entry.path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if keep.contains(&name) {
                continue;
            }
            if path.is_dir() {
                let _ = std::fs::remove_dir_all(&path);
            } else {
                let _ = std::fs::remove_file(&path);
            }
        }
    } else {
        std::fs::create_dir_all(dest).map_err(|err| err.to_string())?;
    }
    copy_tree(src, dest)
}

fn copy_tree(src: &Path, dest: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dest).map_err(|err| err.to_string())?;
    for entry in src.read_dir().map_err(|err| err.to_string())?.flatten() {
        let path = entry.path();
        let target = dest.join(entry.file_name());
        if path.is_dir() {
            copy_tree(&path, &target)?;
        } else {
            std::fs::copy(&path, &target).map_err(|err| err.to_string())?;
        }
    }
    Ok(())
}

fn restore_config_except_json(backup: &Path, dest: &Path) {
    fn walk(dir: &Path, backup: &Path, dest: &Path) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let rel = path.strip_prefix(backup).unwrap_or(&path);
            if rel == Path::new("config.json") {
                continue;
            }
            let out = dest.join(rel);
            if path.is_dir() {
                let _ = std::fs::create_dir_all(&out);
                walk(&path, backup, dest);
            } else if path.is_file() {
                if let Some(parent) = out.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::copy(&path, out);
            }
        }
    }
    walk(backup, backup, dest);
}

fn load_json(path: &Path) -> (Option<Value>, Option<String>) {
    if !path.is_file() {
        return (None, None);
    }
    match std::fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(Value::Object(map)) => (Some(Value::Object(map)), None),
            Ok(_) => (None, Some("Root JSON value must be an object".into())),
            Err(err) => (None, Some(err.to_string())),
        },
        Err(err) => (None, Some(err.to_string())),
    }
}

fn extract_zip(zip_path: &Path, dest: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip_path).map_err(|err| err.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|err| err.to_string())?;
    for i in 0..archive.len() {
        let mut item = archive.by_index(i).map_err(|err| err.to_string())?;
        let name = item
            .name()
            .map_err(|err| err.to_string())?
            .replace('\\', "/");
        if name.contains("..") {
            continue;
        }
        let out = dest.join(&name);
        if item.is_dir() || name.ends_with('/') {
            std::fs::create_dir_all(&out).map_err(|err| err.to_string())?;
            continue;
        }
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        let mut data = Vec::new();
        std::io::Read::read_to_end(&mut item, &mut data).map_err(|err| err.to_string())?;
        std::fs::write(out, data).map_err(|err| err.to_string())?;
    }
    Ok(())
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("repo")
        .to_string()
}
