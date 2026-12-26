//! Public Notes Explorer build and editor install.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use regex::Regex;
use serde_json::{json, Value};

use super::editors;

const HSK_TO_PUBLIC: [(&str, &str); 7] = [
    ("Harrix Notes Explorer (HSK)", "Harrix Notes Explorer"),
    ("Refresh Harrix Notes (HSK)", "Refresh Harrix Notes"),
    ("Harrix Notes (HSK)", "Harrix Notes"),
    ("Harrix Notes HSK", "Harrix Notes"),
    ("harrix-notes-explorer-hsk", "harrix-notes-explorer"),
    ("harrixNotesExplorerHsk", "harrixNotesExplorer"),
    ("gFileHsk", "gFile"),
];

const CLI_FILES: [&str; 3] = [
    "harrix-cli.js",
    "HARRIX_CLI.md",
    "package.harrix-cli.contributes.json",
];

const TEXT_SUFFIXES: [&str; 4] = [".js", ".json", ".md", ".css"];

pub fn hsk_extension_dir(project_root: &Path) -> PathBuf {
    project_root
        .join("vscode")
        .join("harrix-notes-explorer-hsk")
}

pub fn resolve_public_publisher(config: &Value) -> String {
    let publisher = config
        .get("harrix_notes_explorer_publisher")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if !publisher.is_empty() {
        return publisher.to_string();
    }
    let github = config
        .get("github_user")
        .and_then(Value::as_str)
        .unwrap_or("Harrix")
        .trim()
        .to_lowercase();
    if github.is_empty() {
        "harrix".into()
    } else {
        github
    }
}

pub fn resolve_public_repo_path(config: &Value) -> Option<PathBuf> {
    let dest = config
        .get("path_harrix_notes_explorer")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if dest.is_empty() {
        None
    } else {
        // Absolute form with `\\`, as the log and the editors show paths.
        Some(std::path::absolute(dest).unwrap_or_else(|_| PathBuf::from(dest)))
    }
}

pub fn sync_public_repo(project_root: &Path) -> (bool, String) {
    let mut lines = Vec::new();
    let hsk_dir = hsk_extension_dir(project_root);
    if !hsk_dir.is_dir() {
        return (
            false,
            format!("❌ HSK extension folder not found: {}", hsk_dir.display()),
        );
    }
    let config = crate::config::load_app_config(project_root).unwrap_or(Value::Null);
    let Some(public_repo) = resolve_public_repo_path(&config) else {
        return (
            true,
            "⚠️ path_harrix_notes_explorer is empty; skipped public repo sync. Set it in config/config.json to publish the public build.".into(),
        );
    };
    let publisher = resolve_public_publisher(&config);
    let ok = sync_into(&public_repo, &hsk_dir, project_root, &publisher, &mut lines);
    (ok, lines.join("\n"))
}

fn sync_into(
    dest: &Path,
    source: &Path,
    project_root: &Path,
    publisher: &str,
    lines: &mut Vec<String>,
) -> bool {
    let dest_resolved = dest.canonicalize().unwrap_or_else(|_| dest.to_path_buf());
    let root_resolved = project_root
        .canonicalize()
        .unwrap_or_else(|_| project_root.to_path_buf());
    if dest_resolved == root_resolved {
        lines.push(format!(
            "❌ Refusing to sync into harrix-swiss-knife project root: {}",
            dest.display()
        ));
        return false;
    }
    lines.push(format!("Public build source: {}", source.display()));
    lines.push(format!("Public repo: {}", dest.display()));
    lines.push(format!("Publisher: {publisher}"));
    match build_and_sync(source, dest, project_root, publisher) {
        Ok(synced) => {
            let ok = !synced.iter().any(|line| line.starts_with('❌'));
            lines.extend(synced);
            ok
        }
        Err(err) => {
            lines.push(format!("❌ Public build failed: {err}"));
            false
        }
    }
}

fn build_and_sync(
    source: &Path,
    dest: &Path,
    project_root: &Path,
    publisher: &str,
) -> Result<Vec<String>, String> {
    let build_dir = build_public_extension(source, publisher)?;
    let synced = sync_to_repo(&build_dir, dest, Some(project_root));
    let _ = std::fs::remove_dir_all(&build_dir);
    synced
}

pub fn build_public_extension(source_dir: &Path, publisher: &str) -> Result<PathBuf, String> {
    if !source_dir.is_dir() {
        return Err(format!(
            "Extension source not found: {}",
            source_dir.display()
        ));
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|item| item.as_millis())
        .unwrap_or(0);
    // Two builds in the same millisecond must not share and wipe one folder.
    static BUILDS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let serial = BUILDS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let build_dir = std::env::temp_dir().join(format!(
        "harrix-notes-explorer-public-{stamp}-{}-{serial}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&build_dir);
    let made = make_public(source_dir, &build_dir, publisher);
    if made.is_err() {
        let _ = std::fs::remove_dir_all(&build_dir);
    }
    made.map(|()| build_dir)
}

/// Copy the HSK extension into `build_dir` and turn the copy into the public one.
fn make_public(source_dir: &Path, build_dir: &Path, publisher: &str) -> Result<(), String> {
    editors::copy_tree(source_dir, build_dir, true)?;
    let mut manifest = json!({});
    let manifest_path = build_dir.join("package.harrix-cli.contributes.json");
    if manifest_path.is_file() {
        let text = std::fs::read_to_string(&manifest_path).map_err(|err| err.to_string())?;
        manifest = serde_json::from_str(&text).map_err(|err| err.to_string())?;
    }
    let mut files = Vec::new();
    collect_files(build_dir, &mut files);
    files.sort();
    for path in files {
        let name = path
            .file_name()
            .and_then(|item| item.to_str())
            .unwrap_or("")
            .to_string();
        if CLI_FILES.contains(&name.as_str()) {
            let _ = std::fs::remove_file(&path);
            continue;
        }
        let suffix = path
            .extension()
            .and_then(|item| item.to_str())
            .map(|item| format!(".{}", item.to_ascii_lowercase()))
            .unwrap_or_default();
        if !TEXT_SUFFIXES.contains(&suffix.as_str()) {
            continue;
        }
        let mut text = std::fs::read_to_string(&path).map_err(|err| err.to_string())?;
        if name == "package.json" {
            let mut data: Value = serde_json::from_str(&text).map_err(|err| err.to_string())?;
            data = strip_cli_from_package_json(data, &manifest);
            if let Some(object) = data.as_object_mut() {
                object.insert("publisher".into(), Value::String(publisher.to_string()));
                let description = object
                    .get("description")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                object.insert(
                    "description".into(),
                    Value::String(public_description(&description)),
                );
            }
            text = serde_json::to_string_pretty(&data).map_err(|err| err.to_string())? + "\n";
            text = apply_hsk_to_public_renames(&text, publisher);
        } else if name == "extension.js" {
            text = patch_extension_js(&text)?;
            text = apply_hsk_to_public_renames(&text, publisher);
        } else if name == "icons-browse-menu.js" {
            text = strip_cli_from_icons_browse_menu(&text, &manifest)?;
            text = apply_hsk_to_public_renames(&text, publisher);
        } else {
            text = apply_hsk_to_public_renames(&text, publisher);
        }
        std::fs::write(&path, text.replace("\r\n", "\n")).map_err(|err| err.to_string())?;
    }
    Ok(())
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn apply_hsk_to_public_renames(text: &str, publisher: &str) -> String {
    let mut out = text.to_string();
    for (old, new) in HSK_TO_PUBLIC {
        out = out.replace(old, new);
    }
    publisher_re()
        .replace_all(&out, format!(r#""publisher": "{publisher}""#))
        .into_owned()
}

fn publisher_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#""publisher"\s*:\s*"local""#).expect("publisher"))
}

fn public_description(description: &str) -> String {
    let mut desc = description.trim().to_string();
    desc = Regex::new(r"(?i)\s*—\s*notes panel.*")
        .unwrap()
        .replace(&desc, "")
        .into_owned();
    desc = Regex::new(r"(?i)\s*with hsk integration\s*")
        .unwrap()
        .replace(&desc, "")
        .into_owned();
    desc = desc.trim_matches(|ch| ch == ' ' || ch == '—').to_string();
    if desc.is_empty()
        || desc == "Harrix Notes Explorer"
        || desc.to_lowercase().contains("with hsk integration")
    {
        return "Harrix Notes Explorer — custom notes panel for markdown notes".into();
    }
    desc
}

fn strip_cli_from_package_json(mut data: Value, manifest: &Value) -> Value {
    if let Some(object) = data.as_object_mut() {
        // `shift_remove` keeps the key order of the published file.
        object.shift_remove("_harrixCli");
    }
    let command_ids: Vec<String> = manifest
        .get("commandIds")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let config_keys: Vec<String> = manifest
        .get("configurationPropertyKeys")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();
    if let Some(contributes) = data.get_mut("contributes").and_then(Value::as_object_mut) {
        if let Some(configuration) = contributes
            .get_mut("configuration")
            .and_then(Value::as_object_mut)
        {
            if let Some(props) = configuration
                .get_mut("properties")
                .and_then(Value::as_object_mut)
            {
                for key in &config_keys {
                    props.shift_remove(key);
                }
            }
        }
        if let Some(commands) = contributes
            .get_mut("commands")
            .and_then(Value::as_array_mut)
        {
            commands.retain(|item| !item_command_in_set(item, &command_ids));
        }
        if let Some(menus) = contributes.get_mut("menus").and_then(Value::as_object_mut) {
            for entries in menus.values_mut() {
                if let Some(list) = entries.as_array_mut() {
                    list.retain(|item| !item_command_in_set(item, &command_ids));
                }
            }
        }
    }
    data
}

fn item_command_in_set(item: &Value, command_ids: &[String]) -> bool {
    item.get("command")
        .and_then(Value::as_str)
        .is_some_and(|command| command_ids.iter().any(|id| id == command))
}

fn patch_extension_js(content: &str) -> Result<String, String> {
    let mut text = content.to_string();
    text = Regex::new(r"(?s)/\*\* hsk integration.*?\*/\s*")
        .unwrap()
        .replacen(&text, 1, "")
        .into_owned();
    text = Regex::new(r"const harrixCli = require\('\./harrix-cli'\);\s*\n")
        .unwrap()
        .replace_all(&text, "")
        .into_owned();
    text = Regex::new(
        r"\s*\|\|\s*harrixCli\.folderListedWithoutMarkdown\(\s*e\.name,\s*(?:this\.getTemplatesForFolder\(path\.join\(dir, e\.name\)\)\.length|templateCountFor\(path\.join\(dir, e\.name\)\))\s*\)",
    )
    .unwrap()
    .replace_all(&text, "")
    .into_owned();
    text = Regex::new(r"\s*\|\|\s*harrixCli\.isSpecialNotesFolderName\(e\.name\)")
        .unwrap()
        .replace_all(&text, "")
        .into_owned();
    text = Regex::new(
        r"templateCountFor:\s*\(folderPath\)\s*=>\s*this\.getTemplatesForFolder\(folderPath\)\.length,",
    )
    .unwrap()
    .replace_all(&text, "templateCountFor: () => 0,")
    .into_owned();
    text = Regex::new(r"(?s)item\.contextValue = harrixCli\.resolveNotesFolderContextValue\(\{[^}]+\}\);")
        .unwrap()
        .replace_all(
            &text,
            "item.contextValue = hasMergedNoteFs(folderPath, name) ? 'notesFolderWithMerged' : 'notesFolder';",
        )
        .into_owned();
    text = Regex::new(r"(?s)\s*harrixCli\.activateHarrixCliIntegration\(\{.*?\}\);\s*\n")
        .unwrap()
        .replacen(&text, 1, "\n")
        .into_owned();
    text = Regex::new(
        r"(?s)\s*/\*\* @type \{Map<string, Array<\{id: string, title: string\}>>\} CLI template targets.*?\*/\s*this\._templateTargets = new Map\(\);\s*",
    )
    .unwrap()
    .replace_all(&text, "")
    .into_owned();
    text = Regex::new(
        r"(?s)\s*/\*\* @param \{Map<string, Array<\{id: string, title: string\}>>\} map \*/\s*setTemplateTargets\(map\) \{.*?\}\s*",
    )
    .unwrap()
    .replacen(&text, 1, "")
    .into_owned();
    text = Regex::new(r"(?s)\s*getTemplatesForFolder\(folderPath\) \{.*?\}\s*")
        .unwrap()
        .replacen(&text, 1, "")
        .into_owned();
    text = Regex::new(r"\s*item\.templateItems = this\.getTemplatesForFolder\(folderPath\);\s*\n")
        .unwrap()
        .replace_all(&text, "\n")
        .into_owned();
    text = Regex::new(r"(item\.folderDepth = depth;)\s*(item\.contextValue)")
        .unwrap()
        .replace_all(&text, "$1\n    $2")
        .into_owned();
    if text.contains("harrixCli") {
        return Err("extension.js still references harrixCli after public build patch".into());
    }
    Ok(text)
}

fn cli_command_short_names(manifest: &Value) -> Vec<String> {
    manifest
        .get("commandIds")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .filter_map(|id| id.rsplit('.').next())
                .filter(|name| !name.is_empty())
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

pub fn strip_cli_from_icons_browse_menu(content: &str, manifest: &Value) -> Result<String, String> {
    let short_names = cli_command_short_names(manifest);
    let mut text = content.to_string();
    for short_name in &short_names {
        let escaped = regex::escape(short_name);
        text = Regex::new(&format!(
            r"(?m)^[ \t]*{escaped}:[ \t]*(?:\n[ \t]*)?'harrixNotesExplorerHsk\.{escaped}',[ \t]*\n"
        ))
        .unwrap()
        .replace_all(&text, "")
        .into_owned();
        text = Regex::new(&format!(
            r"(?m)^[ \t]*out\.push\(\s*item\(\s*CMD\.{escaped}\s*,[\s\S]*?\)\s*\);[ \t]*\n"
        ))
        .unwrap()
        .replace_all(&text, "")
        .into_owned();
    }
    text = Regex::new(r"\n[ \t]*if \(base\.includes\('[^']+'\)\) \{\s*\}")
        .unwrap()
        .replace_all(&text, "")
        .into_owned();
    text = Regex::new(
        r"(?s)const pushFolderCli = \(\) => \{\s*out\.push\(sep\(\)\);\s*if \(isGit\) \{\n      out\.push\(item\(CMD\.discardGitChangesInFolder, ([^)]+)\)\);\n    \}\n  \};",
    )
    .unwrap()
    .replace_all(
        &text,
        "const pushFolderCli = () => {\n    if (isGit) {\n      out.push(sep());\n      out.push(item(CMD.discardGitChangesInFolder, $1));\n    }\n  };",
    )
    .into_owned();
    text = Regex::new(r"const pushFolderCli = \(\) => \{\s*out\.push\(sep\(\)\);\s*\};")
        .unwrap()
        .replace_all(&text, "const pushFolderCli = () => {};")
        .into_owned();
    let leftover: Vec<_> = short_names
        .iter()
        .filter(|name| {
            let escaped = regex::escape(name);
            Regex::new(&format!(r"\bCMD\.{escaped}\b"))
                .unwrap()
                .is_match(&text)
                || Regex::new(&format!(r"harrixNotesExplorerHsk\.{escaped}\b"))
                    .unwrap()
                    .is_match(&text)
        })
        .cloned()
        .collect();
    if !leftover.is_empty() {
        return Err(format!(
            "icons-browse-menu.js still references CLI commands after public build patch: {}",
            leftover.join(", ")
        ));
    }
    Ok(text)
}

/// Replace everything in `repo_root` except `.git` with `build_dir`. Returns log lines.
fn sync_to_repo(
    build_dir: &Path,
    repo_root: &Path,
    project_root: Option<&Path>,
) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    if !build_dir.is_dir() {
        lines.push(format!(
            "❌ Build directory not found: {}",
            build_dir.display()
        ));
        return Ok(lines);
    }
    if let Some(root) = project_root {
        let dest = repo_root
            .canonicalize()
            .unwrap_or_else(|_| repo_root.to_path_buf());
        let project = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        if dest == project {
            lines.push(format!(
                "❌ Refusing to sync into harrix-swiss-knife project root: {}",
                repo_root.display()
            ));
            return Ok(lines);
        }
    }
    std::fs::create_dir_all(repo_root).map_err(|err| err.to_string())?;
    if !repo_root.join(".git").is_dir() {
        lines.push(format!(
            "⚠️ No .git directory under {} (continuing anyway).",
            repo_root.display()
        ));
    }
    let failed = |path: &Path, err: std::io::Error| format!("{}: {err}", path.display());
    let mut removed = 0;
    for path in folder_items(repo_root)? {
        if path.file_name().is_some_and(|name| name == ".git") {
            continue;
        }
        let result = if path.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
        result.map_err(|err| failed(&path, err))?;
        removed += 1;
    }
    let mut copied = Vec::new();
    for path in folder_items(build_dir)? {
        let name = path.file_name().unwrap_or_default();
        let dest = repo_root.join(name);
        if path.is_dir() {
            editors::copy_tree(&path, &dest, false)?;
        } else {
            std::fs::copy(&path, &dest).map_err(|err| failed(&dest, err))?;
        }
        copied.push(name.to_string_lossy().into_owned());
    }
    copied.sort();
    lines.push(format!(
        "Removed {removed} item(s) from {} (kept .git).",
        repo_root.display()
    ));
    lines.push(format!(
        "Copied {} item(s): {}.",
        copied.len(),
        copied.join(", ")
    ));
    lines.push(format!(
        "✅ Public extension synced to {}",
        repo_root.display()
    ));
    Ok(lines)
}

fn folder_items(folder: &Path) -> Result<Vec<PathBuf>, String> {
    std::fs::read_dir(folder)
        .and_then(|entries| entries.map(|entry| entry.map(|item| item.path())).collect())
        .map_err(|err| format!("{}: {err}", folder.display()))
}

pub fn install_extensions(
    project_root: &Path,
    selected_hsk: &[String],
    selected_public: &[String],
    public_repo: Option<&Path>,
) -> String {
    let mut lines = Vec::new();
    let hsk_dir = hsk_extension_dir(project_root);
    if !selected_hsk.is_empty() {
        install_hsk(&mut lines, selected_hsk, &hsk_dir);
    }
    if !selected_public.is_empty() {
        let Some(repo) = public_repo else {
            lines.push(
                "❌ Installing public extension requires path_harrix_notes_explorer in config."
                    .into(),
            );
            return lines.join("\n");
        };
        install_public(&mut lines, selected_public, repo);
    }
    if public_repo.is_some() {
        lines.push("Commit and push changes in the public repo when ready.".into());
    }
    lines.join("\n")
}

fn install_hsk(lines: &mut Vec<String>, labels: &[String], ext_dir: &Path) {
    let version = read_version(ext_dir).unwrap_or_else(|| "0.0.1".into());
    for label in labels {
        let Some(ext_root) = editors::extensions_root(label) else {
            continue;
        };
        let dest = ext_root.join("harrix-notes-explorer-hsk");
        if let Err(err) = replace_extension(&ext_root, &dest, ext_dir, false) {
            lines.push(format!(
                "❌ {label}: could not copy HSK to {}: {err}",
                dest.display()
            ));
            lines.push("   Close that editor if files are locked, then try again.".into());
            continue;
        }
        clear_obsolete(&ext_root, "local.harrix-notes-explorer-hsk", &version);
        match merge_extensions_json(
            &ext_root,
            &dest,
            &version,
            "local.harrix-notes-explorer-hsk",
            "fbb16925-9395-59b6-ad7f-f25518ab2be8",
            "local",
        ) {
            Ok(()) => lines.push(format!(
                "✅ {label}: HSK installed to {} (extensions.json updated)",
                dest.display()
            )),
            Err(err) => {
                lines.push(format!("✅ {label}: HSK installed to {}", dest.display()));
                lines.push(format!(
                    "⚠️ {label}: could not update extensions.json ({err}). Try Command Palette → Developer: Install Extension from Location, then reload the window."
                ));
            }
        }
    }
}

fn install_public(lines: &mut Vec<String>, labels: &[String], public_repo: &Path) {
    if !public_repo.is_dir() {
        lines.push(format!(
            "❌ Public extension repo not found: {}",
            public_repo.display()
        ));
        return;
    }
    let Some((publisher, name, version)) = read_public_meta(public_repo) else {
        lines.push(format!(
            "❌ Invalid or missing package.json in {}",
            public_repo.display()
        ));
        return;
    };
    if name != "harrix-notes-explorer" {
        lines.push(format!(
            "⚠️ Expected package name 'harrix-notes-explorer', got '{name}'; continuing."
        ));
    }
    let ext_id = format!("{publisher}.harrix-notes-explorer");
    for label in labels {
        let Some(ext_root) = editors::extensions_root(label) else {
            continue;
        };
        let dest = ext_root.join("harrix-notes-explorer");
        if let Err(err) = replace_extension(&ext_root, &dest, public_repo, false) {
            lines.push(format!(
                "❌ {label}: could not copy public extension to {}: {err}",
                dest.display()
            ));
            lines.push("   Close that editor if files are locked, then try again.".into());
            continue;
        }
        clear_obsolete(&ext_root, &ext_id, &version);
        let uuid = existing_uuid(&ext_root, &ext_id)
            .unwrap_or_else(|| "c8e4a1f2-6b3d-4e9a-8f1c-2d5e7a9b0c3d".into());
        match merge_extensions_json(&ext_root, &dest, &version, &ext_id, &uuid, &publisher) {
            Ok(()) => lines.push(format!(
                "✅ {label}: public extension installed to {} (extensions.json updated)",
                dest.display()
            )),
            Err(err) => {
                lines.push(format!(
                    "✅ {label}: public extension installed to {}",
                    dest.display()
                ));
                lines.push(format!(
                    "⚠️ {label}: could not update extensions.json ({err}). Try Command Palette → Developer: Install Extension from Location, then reload the window."
                ));
            }
        }
    }
}

fn replace_extension(
    ext_root: &Path,
    dest: &Path,
    source: &Path,
    ignore_tests: bool,
) -> Result<(), String> {
    std::fs::create_dir_all(ext_root).map_err(|err| err.to_string())?;
    if dest.exists() {
        std::fs::remove_dir_all(dest).map_err(|err| err.to_string())?;
    }
    editors::copy_tree(source, dest, ignore_tests)
}

fn read_version(ext_dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(ext_dir.join("package.json")).ok()?;
    let data: Value = serde_json::from_str(&text).ok()?;
    data.get("version")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
}

fn read_public_meta(public_repo: &Path) -> Option<(String, String, String)> {
    let text = std::fs::read_to_string(public_repo.join("package.json")).ok()?;
    let data: Value = serde_json::from_str(&text).ok()?;
    let publisher = data.get("publisher")?.as_str()?.trim().to_string();
    let name = data.get("name")?.as_str()?.trim().to_string();
    let mut version = data
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or("0.0.1")
        .trim()
        .to_string();
    if version.is_empty() {
        version = "0.0.1".into();
    }
    if publisher.is_empty() || name.is_empty() {
        return None;
    }
    Some((publisher, name, version))
}

fn existing_uuid(ext_root: &Path, ext_id: &str) -> Option<String> {
    let text = std::fs::read_to_string(ext_root.join("extensions.json")).ok()?;
    let data: Value = serde_json::from_str(&text).ok()?;
    for item in data.as_array()? {
        let ident = item.get("identifier")?;
        if ident.get("id").and_then(Value::as_str) == Some(ext_id) {
            if let Some(uuid) = ident.get("uuid").and_then(Value::as_str) {
                if !uuid.trim().is_empty() {
                    return Some(uuid.trim().to_string());
                }
            }
        }
    }
    None
}

fn clear_obsolete(ext_root: &Path, ext_id: &str, version: &str) {
    let path = ext_root.join(".obsolete");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return;
    };
    let Ok(mut loaded) = serde_json::from_str::<Value>(&text) else {
        return;
    };
    let Some(object) = loaded.as_object_mut() else {
        return;
    };
    let exact = format!("{ext_id}-{version}");
    let prefix = format!("{ext_id}-");
    let keys: Vec<String> = object
        .keys()
        .filter(|key| *key == &exact || key.starts_with(&prefix))
        .cloned()
        .collect();
    if keys.is_empty() {
        return;
    }
    for key in keys {
        object.shift_remove(&key);
    }
    let tmp = ext_root.join(format!(".obsolete.{}.tmp", std::process::id()));
    if std::fs::write(
        &tmp,
        serde_json::to_string(&loaded).unwrap_or_else(|_| "{}".into()),
    )
    .is_ok()
    {
        let _ = std::fs::rename(&tmp, &path);
    } else {
        let _ = std::fs::remove_file(tmp);
    }
}

fn merge_extensions_json(
    ext_root: &Path,
    dest: &Path,
    version: &str,
    ext_id: &str,
    uuid_val: &str,
    publisher_display_name: &str,
) -> Result<(), String> {
    let json_path = ext_root.join("extensions.json");
    let mut data = if json_path.is_file() {
        let text = std::fs::read_to_string(&json_path).map_err(|err| err.to_string())?;
        let loaded: Value =
            serde_json::from_str(&text).map_err(|err| format!("invalid JSON ({err})"))?;
        loaded
            .as_array()
            .cloned()
            .ok_or_else(|| "extensions.json root is not a JSON array".to_string())?
    } else {
        Vec::new()
    };
    data.retain(|item| {
        item.get("identifier")
            .and_then(|ident| ident.get("id"))
            .and_then(Value::as_str)
            != Some(ext_id)
    });
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|item| item.as_millis() as i64)
        .unwrap_or(0);
    data.push(json!({
        "identifier": {"id": ext_id, "uuid": uuid_val},
        "version": version,
        "location": {"$mid": 1, "path": vscode_uri_path(dest), "scheme": "file"},
        "relativeLocation": dest.file_name().and_then(|n| n.to_str()).unwrap_or(""),
        "metadata": {
            "installedTimestamp": ts,
            "pinned": false,
            "source": "path",
            "id": uuid_val,
            "publisherDisplayName": publisher_display_name,
            "targetPlatform": "undefined",
            "updated": false,
            "private": false,
            "isPreReleaseVersion": false,
            "hasPreReleaseVersion": false,
            "preRelease": false
        }
    }));
    let tmp = ext_root.join(format!(".extensions.json.{}.tmp", std::process::id()));
    std::fs::write(
        &tmp,
        serde_json::to_string(&data).map_err(|err| err.to_string())?,
    )
    .map_err(|err| err.to_string())?;
    std::fs::rename(&tmp, &json_path).map_err(|err| {
        let _ = std::fs::remove_file(&tmp);
        err.to_string()
    })
}

fn vscode_uri_path(folder: &Path) -> String {
    let resolved = folder
        .canonicalize()
        .unwrap_or_else(|_| folder.to_path_buf());
    let text = resolved.to_string_lossy();
    // `canonicalize` adds `\\?\` on Windows, and the editors do not find such a folder.
    let text = match text.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!("//{share}"),
        None => text.strip_prefix(r"\\?\").unwrap_or(&text).to_string(),
    }
    .replace('\\', "/");
    let bytes = text.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        format!("/{}{}", (bytes[0] as char).to_ascii_lowercase(), &text[1..])
    } else if text.starts_with('/') {
        text
    } else {
        format!("/{text}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_build_strips_cli_and_keeps_git_discard() {
        let root = harrix_rslib::dev::get_project_root();
        let source = hsk_extension_dir(&root);
        let build = build_public_extension(&source, "harrix").expect("build");
        let menu = std::fs::read_to_string(build.join("icons-browse-menu.js")).unwrap();
        let manifest: Value = serde_json::from_str(
            &std::fs::read_to_string(source.join("package.harrix-cli.contributes.json")).unwrap(),
        )
        .unwrap();
        for command_id in manifest["commandIds"].as_array().unwrap() {
            let short = command_id.as_str().unwrap().rsplit('.').next().unwrap();
            assert!(!menu.contains(&format!("CMD.{short}")));
            assert!(!menu.contains(&format!("{short}:")));
        }
        assert!(menu.contains("discardGitChangesInFolder"));
        assert!(menu.contains("createNote"));
        let package: Value =
            serde_json::from_str(&std::fs::read_to_string(build.join("package.json")).unwrap())
                .unwrap();
        assert_eq!(package["name"], "harrix-notes-explorer");
        assert_eq!(package["publisher"], "harrix");
        let original: Value =
            serde_json::from_str(&std::fs::read_to_string(source.join("package.json")).unwrap())
                .unwrap();
        let keys = |value: &Value| -> Vec<String> {
            let props = &value["contributes"]["configuration"]["properties"];
            let renamed = |key: &String| key.replace("Hsk.", ".");
            props.as_object().unwrap().keys().map(renamed).collect()
        };
        let kept = keys(&package);
        let mut expected = keys(&original);
        expected.retain(|key| kept.contains(key));
        assert_eq!(kept, expected);
        assert!(!build.join("harrix-cli.js").exists());
        let ext = std::fs::read_to_string(build.join("extension.js")).unwrap();
        assert!(!ext.contains("harrixCli"));
        let _ = std::fs::remove_dir_all(build);
    }

    #[test]
    fn sync_to_temp_repo_keeps_git() {
        let root = harrix_rslib::dev::get_project_root();
        let source = hsk_extension_dir(&root);
        let build = build_public_extension(&source, "harrix").unwrap();
        let dest = std::env::temp_dir().join(format!("hsk-notes-sync-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dest);
        std::fs::create_dir_all(dest.join(".git")).unwrap();
        std::fs::write(dest.join("old.txt"), "old").unwrap();
        let lines = sync_to_repo(&build, &dest, Some(&root)).unwrap();
        assert!(lines.iter().any(|line| line.contains("✅")));
        assert!(dest.join(".git").is_dir());
        assert!(!dest.join("old.txt").exists());
        assert!(dest.join("package.json").is_file());
        let _ = std::fs::remove_dir_all(&dest);
        let _ = std::fs::remove_dir_all(&build);
    }

    #[cfg(windows)]
    #[test]
    fn extension_location_is_an_editor_uri_path() {
        let folder = std::env::temp_dir().join(format!("hsk-ext-uri-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = vscode_uri_path(&folder);
        let bytes = path.as_bytes();
        assert_eq!(bytes[0], b'/');
        assert!(bytes[1].is_ascii_lowercase() && bytes[2] == b':', "{path}");
        assert!(!path.contains(['?', '\\']), "{path}");
        let _ = std::fs::remove_dir_all(&folder);
    }
}
