//! HSK / Notepad++ / cSpell user dictionary merges.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

/// Load unique non-empty words from a dictionary file.
pub fn load_user_words(path: &Path) -> BTreeSet<String> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return BTreeSet::new();
    };
    text.lines()
        .map(str::trim)
        .filter(|word| !word.is_empty() && !word.starts_with('#'))
        .map(ToOwned::to_owned)
        .collect()
}

/// Add words and return the updated set.
pub fn add_user_words(words_to_add: &[String], path: &Path) -> BTreeSet<String> {
    let mut words = load_user_words(path);
    let mut changed = false;
    for word in words_to_add {
        let cleaned = word.trim();
        if cleaned.is_empty() || words.contains(cleaned) {
            continue;
        }
        words.insert(cleaned.to_string());
        changed = true;
    }
    if changed {
        save_user_words(&words, path);
    }
    words
}

fn save_user_words(words: &BTreeSet<String>, path: &Path) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut ordered: Vec<_> = words.iter().cloned().collect();
    ordered.sort_by(|left, right| {
        left.to_lowercase()
            .cmp(&right.to_lowercase())
            .then(left.cmp(right))
    });
    let body = ordered.join("\n");
    let text = if body.is_empty() {
        String::new()
    } else {
        format!("{body}\n")
    };
    let _ = std::fs::write(path, text);
}

/// Default HSK dictionary path.
pub fn hsk_dict_path(project_root: &Path) -> PathBuf {
    project_root.join("config").join("spellcheck_user_dict.txt")
}

/// Merge new forms into HSK, Notepad++, and cSpell dictionaries.
pub fn add_forms_and_sync(project_root: &Path, lemma: &str, forms: &[String]) -> String {
    let dict_path = hsk_dict_path(project_root);
    let before = load_user_words(&dict_path);
    add_user_words(forms, &dict_path);
    let added: Vec<_> = forms
        .iter()
        .filter(|form| !before.contains(*form))
        .cloned()
        .collect();
    let already = forms.len().saturating_sub(added.len());
    let mut lines = vec![format!(
        "📖 `{lemma}`: added {} form(s) to the HSK dictionary ({already} already present).",
        added.len()
    )];
    let config = crate::config::load_app_config(project_root).unwrap_or(Value::Null);
    let npp_status = sync_notepad_pp(project_root, &config, forms, &mut lines);
    let vscode_status = sync_cspell(project_root, forms, &mut lines);
    lines.push(format!(
        "✅ HSK +{} ({already} present). {npp_status}. {vscode_status}.",
        added.len()
    ));
    lines.join("\n")
}

fn sync_notepad_pp(
    project_root: &Path,
    config: &Value,
    forms: &[String],
    lines: &mut Vec<String>,
) -> String {
    if !notepad_installed() {
        lines.push("⚠️ Notepad++ not installed — Hunspell sync skipped.".into());
        return "Notepad++ not installed".into();
    }
    let mut words = load_user_words(&hsk_dict_path(project_root));
    words.extend(forms.iter().cloned());
    let (cyrillic, latin) = split_words_by_script(&words.into_iter().collect::<Vec<_>>());
    let mut parts = Vec::new();
    let mut total_added = 0usize;
    if !cyrillic.is_empty() {
        match merge_usr(&cyrillic, &russian_usr_path(config)) {
            Ok((added, already, path)) => {
                total_added += added;
                let name = file_name(&path, "ru_RU.usr");
                lines.push(format!(
                    "📝 Notepad++ `{name}` (ru): added {added} word(s) ({already} already present)."
                ));
                parts.push(format!("{name} +{added}"));
            }
            Err(err) => {
                lines.push(format!("⚠️ Notepad++ dictionary skipped: {err}"));
                return "Notepad++ Hunspell folder missing".into();
            }
        }
    }
    if !latin.is_empty() {
        match merge_usr(&latin, &english_usr_path(config)) {
            Ok((added, already, path)) => {
                total_added += added;
                let name = file_name(&path, "en_US.usr");
                lines.push(format!(
                    "📝 Notepad++ `{name}` (en): added {added} word(s) ({already} already present)."
                ));
                parts.push(format!("{name} +{added}"));
            }
            Err(err) => {
                lines.push(format!("⚠️ Could not update Notepad++ dictionary: {err}"));
                return format!("Notepad++ update failed: {err}");
            }
        }
    }
    if parts.is_empty() {
        return "Notepad++: nothing to sync".into();
    }
    if notepad_running() {
        lines.push(
            "Notepad++ is open — reload dictionaries: Plugins → DSpellCheck → Additional Actions → Reload Hunspell Dictionaries (or restart Notepad++). Otherwise an in-memory copy may ignore or overwrite the file.".into(),
        );
        return format!("Notepad++ {} (reload DSpellCheck)", parts.join(", "));
    }
    if total_added == 0 {
        return "Notepad++ already in sync".into();
    }
    format!("Notepad++ {}", parts.join(", "))
}

fn sync_cspell(project_root: &Path, forms: &[String], lines: &mut Vec<String>) -> String {
    let mut words = load_user_words(&hsk_dict_path(project_root));
    words.extend(forms.iter().cloned());
    let dict_path = dirs_home()
        .join(".cspell")
        .join("custom-dictionary-user.txt");
    let (added, already, path) = merge_plain(&words.into_iter().collect::<Vec<_>>(), &dict_path);
    lines.push(format!(
        "🧩 cSpell `{}`: added {added} word(s) ({already} already present).",
        file_name(&path, "custom-dictionary-user.txt")
    ));
    let editors = installed_editors();
    if editors.is_empty() {
        lines.push("⚠️ No VS Code-family User folders found — cSpell settings not wired.".into());
        return format!("cSpell +{added} (no editors)");
    }
    let mut wired = 0usize;
    for (label, settings) in editors {
        let status = ensure_cspell_setting(&settings);
        if matches!(status.as_str(), "already" | "added" | "created") {
            wired += 1;
        }
        lines.push(format!("🧩 {label} settings: {status}."));
    }
    if added == 0 && wired > 0 {
        format!("cSpell already in sync ({wired} editor(s))")
    } else {
        format!("cSpell +{added} ({wired} editor(s))")
    }
}

fn merge_plain(words_to_add: &[String], path: &Path) -> (usize, usize, PathBuf) {
    let before = load_user_words(path);
    let mut words = before.clone();
    let mut added = 0usize;
    for raw in words_to_add {
        let cleaned = raw.trim();
        if cleaned.is_empty() || words.contains(cleaned) {
            continue;
        }
        words.insert(cleaned.to_string());
        added += 1;
    }
    let already = words_to_add
        .iter()
        .map(|item| item.trim())
        .filter(|item| !item.is_empty() && before.contains(*item))
        .count();
    if added > 0 || !path.is_file() {
        save_user_words(&words, path);
    }
    (added, already, path.to_path_buf())
}

fn merge_usr(words_to_add: &[String], path: &Path) -> Result<(usize, usize, PathBuf), String> {
    if !path.parent().is_some_and(Path::is_dir) {
        return Err(format!(
            "Notepad++ Hunspell folder not found: {}",
            path.parent()
                .map(|item| item.display().to_string())
                .unwrap_or_default()
        ));
    }
    let before = load_usr_words(path);
    let mut words = before.clone();
    let mut added = 0usize;
    for raw in words_to_add {
        let cleaned = raw.trim();
        if cleaned.is_empty() || words.contains(cleaned) {
            continue;
        }
        words.insert(cleaned.to_string());
        added += 1;
    }
    let already = words_to_add
        .iter()
        .map(|item| item.trim())
        .filter(|item| !item.is_empty() && before.contains(*item))
        .count();
    if added > 0 {
        save_usr_words(&words, path);
    }
    Ok((added, already, path.to_path_buf()))
}

fn load_usr_words(path: &Path) -> BTreeSet<String> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return BTreeSet::new();
    };
    let mut lines = text.lines();
    let first = lines.next().unwrap_or("");
    let rest: Vec<&str> =
        if first.trim().chars().all(|ch| ch.is_ascii_digit()) && !first.trim().is_empty() {
            lines.collect()
        } else {
            std::iter::once(first).chain(lines).collect()
        };
    rest.into_iter()
        .map(str::trim)
        .filter(|word| !word.is_empty() && !word.starts_with('#'))
        .map(ToOwned::to_owned)
        .collect()
}

fn save_usr_words(words: &BTreeSet<String>, path: &Path) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut ordered: Vec<_> = words.iter().cloned().collect();
    ordered.sort_by(|left, right| {
        left.to_lowercase()
            .cmp(&right.to_lowercase())
            .then(left.cmp(right))
    });
    let text = if ordered.is_empty() {
        "0\n".into()
    } else {
        format!("{}\n{}\n", ordered.len(), ordered.join("\n"))
    };
    let _ = std::fs::write(path, text);
}

fn split_words_by_script(words: &[String]) -> (Vec<String>, Vec<String>) {
    let mut cyrillic = Vec::new();
    let mut latin = Vec::new();
    for raw in words {
        let cleaned = raw.trim();
        if cleaned.is_empty() {
            continue;
        }
        if cleaned.chars().any(|ch| {
            ('\u{0400}'..='\u{04FF}').contains(&ch) || ('\u{0500}'..='\u{052F}').contains(&ch)
        }) {
            cyrillic.push(cleaned.to_string());
        } else {
            latin.push(cleaned.to_string());
        }
    }
    (cyrillic, latin)
}

fn russian_usr_path(config: &Value) -> PathBuf {
    if let Some(raw) = config
        .get("path_notepad_pp_hunspell_usr")
        .and_then(Value::as_str)
    {
        if !raw.trim().is_empty() {
            return PathBuf::from(raw.trim());
        }
    }
    roaming_app_data()
        .join("Notepad++")
        .join("plugins")
        .join("config")
        .join("Hunspell")
        .join("ru_RU.usr")
}

fn english_usr_path(config: &Value) -> PathBuf {
    if let Some(raw) = config
        .get("path_notepad_pp_hunspell_en_usr")
        .and_then(Value::as_str)
    {
        if !raw.trim().is_empty() {
            return PathBuf::from(raw.trim());
        }
    }
    russian_usr_path(config).with_file_name("en_US.usr")
}

fn notepad_installed() -> bool {
    for candidate in notepad_exe_candidates() {
        if candidate.is_file() {
            return true;
        }
    }
    roaming_app_data()
        .join("Notepad++")
        .join("plugins")
        .join("config")
        .join("Hunspell")
        .is_dir()
}

fn notepad_exe_candidates() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for (env_name, fallback) in [
        ("ProgramFiles", r"C:\Program Files"),
        ("ProgramFiles(x86)", r"C:\Program Files (x86)"),
    ] {
        let root = std::env::var(env_name).unwrap_or_else(|_| fallback.into());
        paths.push(PathBuf::from(root).join("Notepad++").join("notepad++.exe"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        paths.push(
            PathBuf::from(local)
                .join("Programs")
                .join("Notepad++")
                .join("notepad++.exe"),
        );
    }
    paths
}

fn notepad_running() -> bool {
    if !cfg!(windows) {
        return false;
    }
    let out = crate::python::proc::run_argv(
        "tasklist",
        &[
            "/FI".into(),
            "IMAGENAME eq notepad++.exe".into(),
            "/NH".into(),
        ],
        None,
        &[],
        &[],
        Duration::from_secs(8),
    );
    out.text.to_ascii_lowercase().contains("notepad++.exe")
}

fn roaming_app_data() -> PathBuf {
    std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| dirs_home().join("AppData").join("Roaming"))
}

fn dirs_home() -> PathBuf {
    std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

fn installed_editors() -> Vec<(String, PathBuf)> {
    let names = [
        ("VS Code", "Code"),
        ("VS Code Insiders", "Code - Insiders"),
        ("Cursor", "Cursor"),
        ("VSCodium", "VSCodium"),
        ("Windsurf", "Windsurf"),
        ("Google Antigravity", "Antigravity"),
    ];
    names
        .into_iter()
        .filter_map(|(label, folder)| {
            let user = roaming_app_data().join(folder).join("User");
            user.is_dir()
                .then(|| (label.to_string(), user.join("settings.json")))
        })
        .collect()
}

fn ensure_cspell_setting(settings_path: &Path) -> String {
    const MARKER: &str = "custom-dictionary-user.txt";
    if settings_path.is_file() {
        let text = std::fs::read_to_string(settings_path).unwrap_or_default();
        if text.contains(MARKER) {
            return "already".into();
        }
        if looks_like_jsonc(&text) {
            return inject_jsonc(settings_path, &text);
        }
        return merge_json(settings_path, &text);
    }
    if let Some(parent) = settings_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let payload = serde_json::json!({
        "cSpell.customDictionaries": {
            "custom-dictionary-user": {
                "addWords": true,
                "name": "custom-dictionary-user",
                "path": "~/.cspell/custom-dictionary-user.txt",
                "scope": "user"
            }
        },
        "cSpell.enabled": true,
        "cSpell.language": "en,ru"
    });
    let _ = std::fs::write(
        settings_path,
        serde_json::to_string_pretty(&payload).unwrap_or_default() + "\n",
    );
    "created".into()
}

fn looks_like_jsonc(text: &str) -> bool {
    text.lines().any(|line| line.trim_start().starts_with("//"))
        || text.contains("/*")
        || text.contains(",}")
        || text.contains(",]")
}

fn inject_jsonc(settings_path: &Path, text: &str) -> String {
    let stripped = text.trim_end();
    if !stripped.ends_with('}') {
        return "skipped:unexpected-jsonc".into();
    }
    let mut body = stripped[..stripped.len() - 1].trim_end().to_string();
    if !body.is_empty() && !body.ends_with(',') && !body.ends_with('{') {
        body.push(',');
    }
    let snippet = r#"  "cSpell.customDictionaries": {
    "custom-dictionary-user": {
      "addWords": true,
      "name": "custom-dictionary-user",
      "path": "~/.cspell/custom-dictionary-user.txt",
      "scope": "user"
    }
  },
  "cSpell.enabled": true,
  "cSpell.language": "en,ru""#;
    let _ = std::fs::write(settings_path, format!("{body}\n{snippet}\n}}\n"));
    "added".into()
}

fn merge_json(settings_path: &Path, text: &str) -> String {
    let mut data: Value = if text.trim().is_empty() {
        Value::Object(Default::default())
    } else {
        match serde_json::from_str(text) {
            Ok(value) => value,
            Err(_) => return "skipped:invalid-json".into(),
        }
    };
    let Some(object) = data.as_object_mut() else {
        return "skipped:settings-not-object".into();
    };
    let dictionaries = object
        .entry("cSpell.customDictionaries")
        .or_insert_with(|| Value::Object(Default::default()));
    if let Some(map) = dictionaries.as_object_mut() {
        map.insert(
            "custom-dictionary-user".into(),
            serde_json::json!({
                "addWords": true,
                "name": "custom-dictionary-user",
                "path": "~/.cspell/custom-dictionary-user.txt",
                "scope": "user"
            }),
        );
    }
    object.entry("cSpell.enabled").or_insert(Value::Bool(true));
    object
        .entry("cSpell.language")
        .or_insert(Value::String("en,ru".into()));
    let _ = std::fs::write(
        settings_path,
        serde_json::to_string_pretty(&data).unwrap_or_default() + "\n",
    );
    "added".into()
}

fn file_name(path: &Path, fallback: &str) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(fallback)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_user_words_merges_once() {
        let dir = std::env::temp_dir().join(format!("hsk-text-dict-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("spellcheck_user_dict.txt");
        let first = add_user_words(&["коммит".into(), "коммита".into(), "коммит".into()], &path);
        assert_eq!(first.len(), 2);
        let second = add_user_words(&["коммиту".into(), "коммита".into()], &path);
        assert_eq!(second.len(), 3);
        assert_eq!(load_user_words(&path), second);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
