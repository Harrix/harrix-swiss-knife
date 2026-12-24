//! MusicBee playlist remap, Stream rules, preview, and apply.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use gpui_kit::*;
use serde_json::Value;

use crate::dev::dialogs::{self, DialogResult};

use super::{load_config, process_running, resolve_backup_dir, show_now};

const MAX_SHIFT: u32 = 35;
const SONG_SEPARATOR: [u8; 4] = [0xff, 0xff, 0xff, 0xff];
const REPORT_LIMIT: usize = 40;
const DEFAULT_EXTS: &[&str] = &[".mp3", ".flac", ".m4a", ".ogg", ".opus", ".wav", ".wma"];

pub fn run_action(cx: &mut App, root: PathBuf, dark: bool) {
    let config = load_config(&root);
    let settings = match load_settings(&root, &config) {
        Ok(settings) => settings,
        Err(err) => {
            show_now(cx, dark, "Check MusicBee playlists", format!("❌ {err}"));
            return;
        }
    };
    cx.spawn(async move |cx| {
        let result = cx
            .background_executor()
            .spawn(async move { run_check(&settings) })
            .await;
        let _ = cx.update(|cx| after_check(cx, dark, result));
    })
    .detach();
}

fn after_check(cx: &mut App, dark: bool, result: Result<CheckPlan, String>) {
    let plan = match result {
        Ok(plan) => plan,
        Err(err) => {
            show_now(cx, dark, "Check MusicBee playlists", format!("❌ {err}"));
            return;
        }
    };
    let report = format_report(&plan, false, None);
    if !plan.has_writes() {
        show_now(cx, dark, "Check MusicBee playlists", report);
        return;
    }
    crate::text_result::show_text(cx, dark, "MusicBee playlists", &report);
    dialogs::open_yes_no(
        cx,
        dark,
        "MusicBee playlists",
        "Apply library and static playlist writes? Cancel closes without writing.",
        move |cx, result| {
            if !matches!(result, DialogResult::Yes) {
                return;
            }
            if process_running("MusicBee.exe") {
                show_now(
                    cx,
                    dark,
                    "Check MusicBee playlists",
                    "Close MusicBee, then run Check MusicBee playlists again.".into(),
                );
                return;
            }
            match apply_plan(&plan) {
                Ok(written) => {
                    crate::text_result::show_result(
                        cx,
                        dark,
                        "Check MusicBee playlists",
                        &format_report(&plan, true, Some(&written)),
                        plan.backup_path
                            .parent()
                            .map(Path::to_path_buf)
                            .or_else(|| Some(plan.backup_path.clone())),
                    );
                }
                Err(err) => show_now(cx, dark, "Check MusicBee playlists", format!("❌ {err}")),
            }
        },
    );
}

struct Settings {
    library_dir: PathBuf,
    music_root: PathBuf,
    stream_root: PathBuf,
    backup_dir: PathBuf,
    audio_extensions: HashSet<String>,
    rules: Vec<Value>,
}

impl Settings {
    fn library_file(&self) -> PathBuf {
        self.library_dir.join("MusicBeeLibrary.mbl")
    }
    fn playlists_dir(&self) -> PathBuf {
        self.library_dir.join("Playlists")
    }
}

fn load_settings(root: &Path, config: &Value) -> Result<Settings, String> {
    let block = config
        .get("musicbee")
        .ok_or_else(|| "config.json is missing the musicbee object".to_string())?;
    let obj = block
        .as_object()
        .ok_or_else(|| "config.json musicbee must be an object".to_string())?;
    let library_dir = required_path(obj, "library_dir")?;
    let music_root = required_path(obj, "music_root")?;
    let stream_root = required_path(obj, "stream_root")?;
    let backup_dir = resolve_backup_dir(root, config);
    let _ = std::fs::create_dir_all(&backup_dir);
    let raw_ext = obj
        .get("audio_extensions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_else(|| {
            DEFAULT_EXTS
                .iter()
                .map(|item| Value::String((*item).into()))
                .collect()
        });
    let audio_extensions = raw_ext
        .iter()
        .filter_map(Value::as_str)
        .map(|item| item.to_ascii_lowercase())
        .filter(|item| !item.trim().is_empty())
        .collect();
    let rules = obj
        .get("rules")
        .and_then(Value::as_array)
        .filter(|items| !items.is_empty())
        .cloned()
        .unwrap_or_else(default_rules);
    Ok(Settings {
        library_dir,
        music_root,
        stream_root,
        backup_dir,
        audio_extensions,
        rules,
    })
}

fn required_path(obj: &serde_json::Map<String, Value>, key: &str) -> Result<PathBuf, String> {
    let raw = obj.get(key).and_then(Value::as_str).unwrap_or("").trim();
    if raw.is_empty() {
        Err(format!("musicbee.{key} is missing"))
    } else {
        Ok(PathBuf::from(raw))
    }
}

fn default_rules() -> Vec<Value> {
    serde_json::from_str(
        r#"[
      {"type":"restrict_folder","playlists":"Stream - *","folder":"{stream_root}"},
      {"type":"ensure_subset","source":"Stream - Epic (real)","target":"Stream - Epic"},
      {"type":"ensure_subset","source":"Stream - OST (real)","target":"Stream - OST"},
      {"type":"ensure_subset","source":"Stream - Power metal","target":"Stream - Heavy"},
      {"type":"union","target":"Stream - Mad (both)","sources":["Stream - Mad","Stream - Mad (electro)"]},
      {"type":"rebuild_remainder","playlist":"Stream - Temp","from_folder":"{stream_root}","exclude_playlists":"Stream - *"}
    ]"#,
    )
    .unwrap_or_default()
}

#[derive(Clone)]
struct PathMatch {
    original: String,
    status: String,
    resolved: Option<String>,
    candidates: Vec<String>,
}

struct PlaylistChange {
    name: String,
    path: PathBuf,
    original_tracks: Vec<String>,
    new_tracks: Vec<String>,
}

impl PlaylistChange {
    fn changed(&self) -> bool {
        let left: Vec<String> = self
            .original_tracks
            .iter()
            .map(|item| normalize_key(item))
            .collect();
        let right: Vec<String> = self
            .new_tracks
            .iter()
            .map(|item| normalize_key(item))
            .collect();
        left != right
    }
}

struct CheckPlan {
    backup_path: PathBuf,
    remaps: Vec<PathMatch>,
    missing: Vec<String>,
    ambiguous: Vec<PathMatch>,
    playlists: Vec<PlaylistChange>,
    warnings: Vec<String>,
    library: Option<MblLibrary>,
    library_changed: bool,
    parsed_playlists: HashMap<String, MbpPlaylist>,
    unreadable: Vec<String>,
}

impl CheckPlan {
    fn has_writes(&self) -> bool {
        self.library_changed || self.playlists.iter().any(PlaylistChange::changed)
    }
}

fn run_check(settings: &Settings) -> Result<CheckPlan, String> {
    let backup_path = create_backup(&settings.library_dir, &settings.backup_dir)?;
    let index = index_audio(&settings.music_root, &settings.audio_extensions);
    let (playlists, unreadable) = load_playlists(&settings.playlists_dir());
    let library = load_library(&settings.library_file());
    let matches = collect_matches(library.as_ref(), &playlists, &index);
    let remaps: Vec<PathMatch> = matches
        .iter()
        .filter(|item| item.status == "remap" && item.resolved.is_some())
        .cloned()
        .collect();
    let remap_map: HashMap<String, String> = remaps
        .iter()
        .filter_map(|item| {
            item.resolved
                .clone()
                .map(|resolved| (normalize_key(&item.original), resolved))
        })
        .collect();
    let mut library = library;
    let library_changed = apply_library_remaps(library.as_mut(), &remap_map);
    let mut working: HashMap<String, Vec<String>> = playlists
        .iter()
        .map(|(name, playlist)| (name.clone(), remap_tracks(&playlist.tracks, &remap_map)))
        .collect();
    let warnings = apply_rules(&mut working, &settings.rules, settings, &index);
    let changes = playlists
        .keys()
        .map(|name| PlaylistChange {
            name: name.clone(),
            path: playlists[name].path.clone(),
            original_tracks: playlists[name].tracks.clone(),
            new_tracks: working.get(name).cloned().unwrap_or_default(),
        })
        .collect();
    let mut missing: Vec<String> = matches
        .iter()
        .filter(|item| item.status == "missing")
        .map(|item| item.original.clone())
        .collect();
    missing.sort();
    missing.dedup();
    Ok(CheckPlan {
        backup_path,
        remaps,
        missing,
        ambiguous: matches
            .into_iter()
            .filter(|item| item.status == "ambiguous")
            .collect(),
        playlists: changes,
        warnings,
        library,
        library_changed,
        parsed_playlists: playlists,
        unreadable,
    })
}

fn apply_plan(plan: &CheckPlan) -> Result<Vec<PathBuf>, String> {
    if process_running("MusicBee.exe") {
        return Err("Close MusicBee before applying playlist or library changes".into());
    }
    let mut written = Vec::new();
    if let Some(library) = &plan.library {
        if plan.library_changed {
            std::fs::write(&library.path, write_mbl(library)).map_err(|err| err.to_string())?;
            written.push(library.path.clone());
            let pfidx = library.path.with_extension("pfidx");
            if pfidx.is_file() {
                std::fs::remove_file(&pfidx).map_err(|err| err.to_string())?;
                written.push(pfidx);
            }
        }
    }
    for change in &plan.playlists {
        if !change.changed() {
            continue;
        }
        let parsed = plan
            .parsed_playlists
            .get(&change.name)
            .ok_or_else(|| format!("Missing playlist {}", change.name))?;
        std::fs::write(&change.path, write_mbp(parsed, Some(&change.new_tracks)))
            .map_err(|err| err.to_string())?;
        written.push(change.path.clone());
    }
    Ok(written)
}

fn format_report(plan: &CheckPlan, applied: bool, written: Option<&[PathBuf]>) -> String {
    let remapped = plan.remaps.len();
    let missing = plan.missing.len();
    let ambiguous = plan.ambiguous.len();
    let changed: Vec<&PlaylistChange> = plan
        .playlists
        .iter()
        .filter(|item| item.changed())
        .collect();
    let playlists_n = changed.len();
    if applied {
        let mut lines = vec![
            "Status: applied".into(),
            String::new(),
            "Summary:".into(),
            format!("  Paths remapped in library/playlists: {remapped}"),
            format!("  Static playlists rewritten: {playlists_n}"),
            format!(
                "  Library file updated: {}",
                if plan.library_changed { "yes" } else { "no" }
            ),
            format!("  Missing left unchanged: {missing}"),
            format!("  Ambiguous left unchanged: {ambiguous}"),
            String::new(),
            format!("Backup: {}", plan.backup_path.display()),
        ];
        if let Some(written) = written {
            lines.push("Written:".into());
            lines.extend(written.iter().map(|path| format!("  {}", path.display())));
        }
        return lines.join("\n");
    }
    let mut lines = vec![
        "Status: preview (not written yet)".into(),
        String::new(),
        "Summary:".into(),
        format!("  Paths to remap: {remapped}"),
        format!("  Static playlists to rewrite: {playlists_n}"),
        format!(
            "  Library remaps: {}",
            if plan.library_changed { "yes" } else { "no" }
        ),
        format!("  Missing (not remapped): {missing}"),
        format!("  Ambiguous (not remapped): {ambiguous}"),
        String::new(),
        format!("Backup already created: {}", plan.backup_path.display()),
        String::new(),
    ];
    if process_running("MusicBee.exe") {
        lines.push("MusicBee is running. Close it before clicking Apply.".into());
        lines.push(String::new());
    }
    if remapped > 0 {
        lines.push(format!("Remaps ({remapped}):"));
        for item in plan.remaps.iter().take(REPORT_LIMIT) {
            lines.push(format!("  {}", item.original));
            lines.push(format!(
                "    → {}",
                item.resolved.clone().unwrap_or_default()
            ));
        }
        if remapped > REPORT_LIMIT {
            lines.push(format!("  … and {} more", remapped - REPORT_LIMIT));
        }
        lines.push(String::new());
    }
    if missing > 0 {
        lines.push(format!("Missing, left as-is ({missing}):"));
        lines.extend(
            plan.missing
                .iter()
                .take(REPORT_LIMIT)
                .map(|path| format!("  {path}")),
        );
        if missing > REPORT_LIMIT {
            lines.push(format!("  … and {} more", missing - REPORT_LIMIT));
        }
        lines.push(String::new());
    }
    if ambiguous > 0 {
        lines.push(format!("Ambiguous, left as-is ({ambiguous}):"));
        for item in plan.ambiguous.iter().take(REPORT_LIMIT) {
            lines.push(format!("  {}", item.original));
            lines.extend(
                item.candidates
                    .iter()
                    .take(5)
                    .map(|path| format!("    ? {path}")),
            );
        }
        if ambiguous > REPORT_LIMIT {
            lines.push(format!("  … and {} more", ambiguous - REPORT_LIMIT));
        }
        lines.push(String::new());
    }
    if !plan.unreadable.is_empty() {
        lines.push("Unreadable static playlists:".into());
        lines.extend(plan.unreadable.iter().map(|name| format!("  {name}")));
        lines.push(String::new());
    }
    if playlists_n > 0 {
        lines.push(format!("Playlists to rewrite ({playlists_n}):"));
        lines.extend(changed.iter().map(|item| {
            format!(
                "  {}: {} → {} tracks",
                item.name,
                item.original_tracks.len(),
                item.new_tracks.len()
            )
        }));
        lines.push(String::new());
    }
    if plan.library_changed {
        lines.push("Library: path remaps will be written (play counts kept).".into());
        lines.push(String::new());
    }
    if !plan.warnings.is_empty() {
        lines.push("Rule notes:".into());
        lines.extend(plan.warnings.iter().map(|warning| format!("  {warning}")));
        lines.push(String::new());
    }
    if !plan.has_writes() {
        lines.push("Nothing to apply.".into());
    } else {
        lines.push("Click Apply to write the library and static playlists.".into());
        lines.push("Cancel closes without writing.".into());
        lines.push("Smart playlists (.xautopf) and music files are not changed.".into());
    }
    lines.join("\n")
}

fn apply_library_remaps(
    library: Option<&mut MblLibrary>,
    remap_map: &HashMap<String, String>,
) -> bool {
    let Some(library) = library else {
        return false;
    };
    if remap_map.is_empty() {
        return false;
    }
    let mut changed = false;
    for track in &mut library.tracks {
        if let Some(mapped) = remap_map.get(&normalize_key(&track.path)) {
            if mapped != &track.path {
                track.path = mapped.clone();
                changed = true;
            }
        }
    }
    changed
}

fn collect_matches(
    library: Option<&MblLibrary>,
    playlists: &HashMap<String, MbpPlaylist>,
    index: &FileIndex,
) -> Vec<PathMatch> {
    let mut seen = HashSet::new();
    let mut results = Vec::new();
    if let Some(library) = library {
        for track in &library.tracks {
            let key = normalize_key(&track.path);
            if !seen.insert(key) {
                continue;
            }
            results.push(match_missing(&track.path, index, track.file_size()));
        }
    }
    for playlist in playlists.values() {
        for path in &playlist.tracks {
            let key = normalize_key(path);
            if !seen.insert(key) {
                continue;
            }
            results.push(match_missing(path, index, None));
        }
    }
    results
}

fn load_library(path: &Path) -> Option<MblLibrary> {
    if !path.is_file() {
        return None;
    }
    parse_mbl(path).ok()
}

fn load_playlists(dir: &Path) -> (HashMap<String, MbpPlaylist>, Vec<String>) {
    let mut loaded = HashMap::new();
    let mut unreadable = Vec::new();
    if !dir.is_dir() {
        return (loaded, unreadable);
    }
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("mbp"))
                .collect()
        })
        .unwrap_or_default();
    paths.sort();
    for path in paths {
        match parse_mbp(&path) {
            Ok(playlist) => {
                let name = path
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
                    .unwrap_or_default();
                loaded.insert(name, playlist);
            }
            Err(_) => unreadable.push(
                path.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            ),
        }
    }
    (loaded, unreadable)
}

fn remap_tracks(tracks: &[String], remap_map: &HashMap<String, String>) -> Vec<String> {
    tracks
        .iter()
        .map(|path| {
            remap_map
                .get(&normalize_key(path))
                .cloned()
                .unwrap_or_else(|| path.clone())
        })
        .collect()
}

fn create_backup(library_dir: &Path, backup_root: &Path) -> Result<PathBuf, String> {
    let stamp = local_stamp();
    let destination = backup_root.join("MusicBee").join(stamp);
    std::fs::create_dir_all(&destination).map_err(|err| err.to_string())?;
    let playlists_dir = library_dir.join("Playlists");
    if playlists_dir.is_dir() {
        copy_dir(&playlists_dir, &destination.join("Playlists"))?;
    }
    for name in [
        "MusicBeeLibrary.mbl",
        "MusicBeeLibrary.bak",
        "MusicBeeLibrary.pfidx",
    ] {
        let source = library_dir.join(name);
        if source.is_file() {
            std::fs::copy(&source, destination.join(name)).map_err(|err| err.to_string())?;
        }
    }
    export_m3u8(&playlists_dir, &destination.join("exported"))?;
    Ok(destination)
}

fn export_m3u8(playlists_dir: &Path, export_dir: &Path) -> Result<(), String> {
    if !playlists_dir.is_dir() {
        return Ok(());
    }
    std::fs::create_dir_all(export_dir).map_err(|err| err.to_string())?;
    let mut paths: Vec<PathBuf> = std::fs::read_dir(playlists_dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("mbp"))
                .collect()
        })
        .unwrap_or_default();
    paths.sort();
    for path in paths {
        let Ok(playlist) = parse_mbp(&path) else {
            continue;
        };
        let mut text = String::from("#EXTM3U\n");
        for track in &playlist.tracks {
            text.push_str(track);
            text.push('\n');
        }
        let stem = path
            .file_stem()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        std::fs::write(export_dir.join(format!("{stem}.m3u8")), text)
            .map_err(|err| err.to_string())?;
    }
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|err| err.to_string())?;
    for entry in std::fs::read_dir(from).map_err(|err| err.to_string())? {
        let entry = entry.map_err(|err| err.to_string())?;
        let dest = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &dest)?;
        } else {
            std::fs::copy(entry.path(), dest).map_err(|err| err.to_string())?;
        }
    }
    Ok(())
}

fn local_stamp() -> String {
    let output = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Get-Date -Format 'yyyy-MM-dd_HH-mm-ss'",
        ])
        .output();
    match output {
        Ok(out) => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        Err(_) => "backup".into(),
    }
}

struct IndexedFile {
    path: PathBuf,
    size: i64,
}

struct FileIndex {
    files: Vec<IndexedFile>,
    by_basename: HashMap<String, Vec<usize>>,
    by_key: HashMap<String, usize>,
}

fn index_audio(root: &Path, extensions: &HashSet<String>) -> FileIndex {
    let mut index = FileIndex {
        files: Vec::new(),
        by_basename: HashMap::new(),
        by_key: HashMap::new(),
    };
    if !root.is_dir() {
        return index;
    }
    let suffixes: HashSet<String> = extensions
        .iter()
        .map(|item| {
            if item.starts_with('.') {
                item.to_ascii_lowercase()
            } else {
                format!(".{}", item.to_ascii_lowercase())
            }
        })
        .collect();
    let mut stack = vec![root.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if !path.is_file() {
                continue;
            }
            let suffix = path
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| format!(".{}", ext.to_ascii_lowercase()))
                .unwrap_or_default();
            if !suffixes.contains(&suffix) {
                continue;
            }
            let size = path.metadata().map(|meta| meta.len() as i64).unwrap_or(0);
            let idx = index.files.len();
            let basename = path
                .file_name()
                .map(|name| name.to_string_lossy().to_ascii_lowercase())
                .unwrap_or_default();
            index.by_basename.entry(basename).or_default().push(idx);
            index
                .by_key
                .insert(normalize_key(&path.to_string_lossy()), idx);
            index.files.push(IndexedFile { path, size });
        }
    }
    index
}

impl FileIndex {
    fn existing_path(&self, path: &str) -> Option<PathBuf> {
        if let Some(idx) = self.by_key.get(&normalize_key(path)) {
            return Some(self.files[*idx].path.clone());
        }
        let candidate = PathBuf::from(path);
        candidate.is_file().then_some(candidate)
    }
}

fn match_missing(original: &str, index: &FileIndex, file_size: Option<i64>) -> PathMatch {
    if let Some(existing) = index.existing_path(original) {
        let resolved = existing.to_string_lossy().into_owned();
        if normalize_key(&resolved) == normalize_key(original) {
            return PathMatch {
                original: original.into(),
                status: "ok".into(),
                resolved: Some(resolved),
                candidates: Vec::new(),
            };
        }
        return PathMatch {
            original: original.into(),
            status: "remap".into(),
            resolved: Some(resolved),
            candidates: Vec::new(),
        };
    }
    let basename = Path::new(original)
        .file_name()
        .map(|name| name.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let mut hits: Vec<&IndexedFile> = index
        .by_basename
        .get(&basename)
        .into_iter()
        .flatten()
        .map(|idx| &index.files[*idx])
        .collect();
    if let Some(size) = file_size {
        if hits.len() != 1 {
            let sized: Vec<&IndexedFile> = hits
                .iter()
                .copied()
                .filter(|item| item.size == size)
                .collect();
            if !sized.is_empty() {
                hits = sized;
            }
        }
    }
    if hits.len() == 1 {
        PathMatch {
            original: original.into(),
            status: "remap".into(),
            resolved: Some(hits[0].path.to_string_lossy().into_owned()),
            candidates: Vec::new(),
        }
    } else if hits.len() > 1 {
        PathMatch {
            original: original.into(),
            status: "ambiguous".into(),
            resolved: None,
            candidates: hits
                .iter()
                .map(|item| item.path.to_string_lossy().into_owned())
                .collect(),
        }
    } else {
        PathMatch {
            original: original.into(),
            status: "missing".into(),
            resolved: None,
            candidates: Vec::new(),
        }
    }
}

fn apply_rules(
    playlists: &mut HashMap<String, Vec<String>>,
    rules: &[Value],
    settings: &Settings,
    index: &FileIndex,
) -> Vec<String> {
    let mut warnings = Vec::new();
    for raw in rules {
        let Some(rule) = raw.as_object() else {
            warnings.push("Skipped a non-object rule".into());
            continue;
        };
        let expanded = expand_rule(rule, settings);
        let kind = expanded
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        match kind {
            "restrict_folder" => warnings.extend(restrict_folder(playlists, &expanded)),
            "ensure_subset" => warnings.extend(ensure_subset(playlists, &expanded)),
            "union" => warnings.extend(union_rule(playlists, &expanded)),
            "rebuild_remainder" => warnings.extend(rebuild_remainder(playlists, &expanded, index)),
            other => warnings.push(format!(
                "Unknown rule type: {}",
                if other.is_empty() { "(empty)" } else { other }
            )),
        }
    }
    warnings
}

fn expand_rule(
    rule: &serde_json::Map<String, Value>,
    settings: &Settings,
) -> serde_json::Map<String, Value> {
    let mut expanded = serde_json::Map::new();
    for (key, value) in rule {
        expanded.insert(key.clone(), expand_value(value, settings));
    }
    expanded
}

fn expand_value(value: &Value, settings: &Settings) -> Value {
    match value {
        Value::String(text) => Value::String(
            text.replace("{music_root}", &settings.music_root.to_string_lossy())
                .replace("{stream_root}", &settings.stream_root.to_string_lossy()),
        ),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| expand_value(item, settings))
                .collect(),
        ),
        other => other.clone(),
    }
}

fn restrict_folder(
    playlists: &mut HashMap<String, Vec<String>>,
    rule: &serde_json::Map<String, Value>,
) -> Vec<String> {
    let pattern = rule.get("playlists").and_then(Value::as_str).unwrap_or("");
    let folder = rule.get("folder").and_then(Value::as_str).unwrap_or("");
    if pattern.is_empty() || folder.is_empty() {
        return vec!["restrict_folder skipped (playlists or folder is empty)".into()];
    }
    let names = matching_names(playlists, pattern);
    if names.is_empty() {
        return vec![format!("restrict_folder matched no playlists: {pattern}")];
    }
    for name in names {
        if let Some(tracks) = playlists.get_mut(&name) {
            tracks.retain(|path| path_is_under(path, folder));
        }
    }
    Vec::new()
}

fn ensure_subset(
    playlists: &mut HashMap<String, Vec<String>>,
    rule: &serde_json::Map<String, Value>,
) -> Vec<String> {
    let source = rule.get("source").and_then(Value::as_str).unwrap_or("");
    let target = rule.get("target").and_then(Value::as_str).unwrap_or("");
    if !playlists.contains_key(source) || !playlists.contains_key(target) {
        return vec![format!(
            "ensure_subset skipped (missing playlist): {source} → {target}"
        )];
    }
    let present: HashSet<String> = playlists[target]
        .iter()
        .map(|path| normalize_key(path))
        .collect();
    let extra: Vec<String> = playlists[source]
        .iter()
        .filter(|path| !present.contains(&normalize_key(path)))
        .cloned()
        .collect();
    if !extra.is_empty() {
        let mut merged = playlists[target].clone();
        merged.extend(extra);
        playlists.insert(target.to_string(), dedupe(merged));
    }
    Vec::new()
}

fn union_rule(
    playlists: &mut HashMap<String, Vec<String>>,
    rule: &serde_json::Map<String, Value>,
) -> Vec<String> {
    let target = rule.get("target").and_then(Value::as_str).unwrap_or("");
    let sources: Vec<String> = rule
        .get("sources")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();
    if !playlists.contains_key(target) {
        return vec![format!("union skipped (missing target): {target}")];
    }
    let missing: Vec<String> = sources
        .iter()
        .filter(|name| !playlists.contains_key(*name))
        .cloned()
        .collect();
    if !missing.is_empty() {
        return vec![format!(
            "union skipped (missing sources): {}",
            missing.join(", ")
        )];
    }
    let mut merged = Vec::new();
    for name in sources {
        merged.extend(playlists[&name].clone());
    }
    playlists.insert(target.to_string(), dedupe(merged));
    Vec::new()
}

fn rebuild_remainder(
    playlists: &mut HashMap<String, Vec<String>>,
    rule: &serde_json::Map<String, Value>,
    index: &FileIndex,
) -> Vec<String> {
    let name = rule.get("playlist").and_then(Value::as_str).unwrap_or("");
    let folder = rule
        .get("from_folder")
        .and_then(Value::as_str)
        .unwrap_or("");
    let exclude = rule
        .get("exclude_playlists")
        .and_then(Value::as_str)
        .unwrap_or("");
    if !playlists.contains_key(name) {
        return vec![format!(
            "rebuild_remainder skipped (missing playlist): {name}"
        )];
    }
    if folder.is_empty() {
        return vec!["rebuild_remainder skipped (from_folder is empty)".into()];
    }
    let mut excluded = HashSet::new();
    for other in matching_names(playlists, exclude) {
        if other == name {
            continue;
        }
        excluded.extend(playlists[&other].iter().map(|path| normalize_key(path)));
    }
    let mut files: Vec<&IndexedFile> = index.files.iter().collect();
    files.sort_by_key(|item| normalize_key(&item.path.to_string_lossy()));
    let remainder = files
        .into_iter()
        .filter(|item| path_is_under(&item.path.to_string_lossy(), folder))
        .filter(|item| !excluded.contains(&normalize_key(&item.path.to_string_lossy())))
        .map(|item| item.path.to_string_lossy().into_owned())
        .collect();
    playlists.insert(name.to_string(), remainder);
    Vec::new()
}

fn matching_names(playlists: &HashMap<String, Vec<String>>, pattern: &str) -> Vec<String> {
    playlists
        .keys()
        .filter(|name| fnmatch_simple(name, pattern))
        .cloned()
        .collect()
}

fn fnmatch_simple(text: &str, pattern: &str) -> bool {
    fnmatch_bytes(text.as_bytes(), pattern.as_bytes())
}

fn fnmatch_bytes(text: &[u8], pattern: &[u8]) -> bool {
    if pattern.is_empty() {
        return text.is_empty();
    }
    match pattern[0] {
        b'*' => {
            fnmatch_bytes(text, &pattern[1..])
                || (!text.is_empty() && fnmatch_bytes(&text[1..], pattern))
        }
        b'?' => !text.is_empty() && fnmatch_bytes(&text[1..], &pattern[1..]),
        ch => !text.is_empty() && text[0] == ch && fnmatch_bytes(&text[1..], &pattern[1..]),
    }
}

fn dedupe(paths: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for path in paths {
        if seen.insert(normalize_key(&path)) {
            result.push(path);
        }
    }
    result
}

fn path_is_under(path: &str, folder: &str) -> bool {
    let candidate = PathBuf::from(path);
    let root = PathBuf::from(folder);
    if candidate.exists() && root.exists() {
        if let (Ok(left), Ok(right)) = (candidate.canonicalize(), root.canonicalize()) {
            return left.starts_with(&right);
        }
    }
    let key = normalize_key(path);
    let root_key = normalize_key(folder);
    key == root_key || key.starts_with(&format!("{root_key}\\"))
}

fn normalize_key(path: &str) -> String {
    let mut text = path.replace('/', "\\").trim().to_string();
    while text.ends_with('\\') && !text.ends_with(":\\") {
        text.pop();
    }
    text.to_ascii_lowercase()
}

fn decode_text(raw: &[u8]) -> String {
    match std::str::from_utf8(raw) {
        Ok(text) => text.to_string(),
        Err(_) => encoding_rs::WINDOWS_1251.decode(raw).0.into_owned(),
    }
}

fn encode_varint(mut value: usize) -> Vec<u8> {
    if value == 0 {
        return vec![0];
    }
    let mut encoded = Vec::new();
    while value > 0 {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value > 0 {
            byte |= 0x80;
        }
        encoded.push(byte);
    }
    encoded
}

fn read_varint(data: &[u8], offset: usize) -> Option<(usize, usize)> {
    let mut value = 0usize;
    let mut shift = 0u32;
    let mut position = offset;
    while position < data.len() {
        let byte = data[position];
        position += 1;
        value |= ((byte & 0x7f) as usize) << shift;
        if byte & 0x80 == 0 {
            return Some((value, position));
        }
        shift += 7;
        if shift > MAX_SHIFT {
            return None;
        }
    }
    None
}

struct MbpPlaylist {
    path: PathBuf,
    header: Vec<u8>,
    tracks: Vec<String>,
    trailer: Vec<u8>,
}

fn parse_mbp(path: &Path) -> Result<MbpPlaylist, String> {
    let raw = std::fs::read(path).map_err(|err| err.to_string())?;
    let (count_offset, entries_offset, count) = find_song_list(&raw)
        .or_else(|| empty_song_list(&raw))
        .ok_or_else(|| format!("Could not parse MusicBee playlist: {}", path.display()))?;
    let (tracks, end) = read_mbp_tracks(&raw, entries_offset, count)?;
    Ok(MbpPlaylist {
        path: path.to_path_buf(),
        header: raw[..count_offset].to_vec(),
        tracks,
        trailer: raw[end..].to_vec(),
    })
}

fn write_mbp(playlist: &MbpPlaylist, tracks: Option<&[String]>) -> Vec<u8> {
    serialize_mbp(
        &playlist.header,
        tracks.unwrap_or(&playlist.tracks),
        &playlist.trailer,
    )
}

fn serialize_mbp(header: &[u8], tracks: &[String], trailer: &[u8]) -> Vec<u8> {
    let mut body = header.to_vec();
    body.extend_from_slice(&(tracks.len() as u32).to_le_bytes());
    for track in tracks {
        let encoded = track.as_bytes();
        body.extend(encode_varint(encoded.len()));
        body.extend_from_slice(encoded);
        body.extend_from_slice(&SONG_SEPARATOR);
    }
    body.extend_from_slice(trailer);
    body
}

fn find_song_list(content: &[u8]) -> Option<(usize, usize, usize)> {
    let mut offset = 0;
    let limit = content.len().saturating_sub(4);
    while offset <= limit {
        let count = u32::from_le_bytes(content[offset..offset + 4].try_into().ok()?) as usize;
        if count > 0 && count < 50_000 {
            let entries = offset + 4;
            if valid_list(content, entries, count) {
                return Some((offset, entries, count));
            }
        }
        offset += 1;
    }
    None
}

fn empty_song_list(content: &[u8]) -> Option<(usize, usize, usize)> {
    if content.len() < 4 {
        return None;
    }
    for offset in [32usize, content.len() - 4] {
        if offset + 4 <= content.len()
            && u32::from_le_bytes(content[offset..offset + 4].try_into().ok()?) == 0
        {
            return Some((offset, offset + 4, 0));
        }
    }
    None
}

fn valid_list(content: &[u8], mut offset: usize, count: usize) -> bool {
    for _ in 0..count {
        let Some((length, next)) = read_varint(content, offset) else {
            return false;
        };
        if length == 0 || length >= 4096 || next + length + 4 > content.len() {
            return false;
        }
        offset = next + length;
        if content[offset..offset + 4] != SONG_SEPARATOR {
            return false;
        }
        offset += 4;
    }
    true
}

fn read_mbp_tracks(
    content: &[u8],
    mut offset: usize,
    count: usize,
) -> Result<(Vec<String>, usize), String> {
    let mut tracks = Vec::new();
    for _ in 0..count {
        let (length, next) = read_varint(content, offset).ok_or("Invalid playlist path length")?;
        offset = next;
        if offset + length + 4 > content.len() {
            return Err("Invalid playlist path length".into());
        }
        tracks.push(decode_text(&content[offset..offset + length]));
        offset += length;
        if content[offset..offset + 4] != SONG_SEPARATOR {
            return Err("Invalid playlist entry separator".into());
        }
        offset += 4;
    }
    Ok((tracks, offset))
}

#[derive(Clone)]
struct MblTrack {
    pre_path_data: Vec<u8>,
    path: String,
    post_path_data: Vec<u8>,
}

impl MblTrack {
    fn file_size(&self) -> Option<i64> {
        if self.post_path_data.len() < 4 {
            return None;
        }
        Some(u32::from_le_bytes(self.post_path_data[0..4].try_into().ok()?) as i64)
    }
}

#[derive(Clone)]
struct MblLibrary {
    path: PathBuf,
    header: Vec<u8>,
    tracks: Vec<MblTrack>,
    trailing_data: Vec<u8>,
}

fn parse_mbl(path: &Path) -> Result<MblLibrary, String> {
    let raw = std::fs::read(path).map_err(|err| err.to_string())?;
    if raw.len() < 4 {
        return Err(format!("MusicBee library is too small: {}", path.display()));
    }
    let header = raw[..4].to_vec();
    let count = (u32::from_le_bytes(header[..4].try_into().unwrap()) >> 8) as usize;
    let mut position = 4;
    let mut tracks = Vec::new();
    for _ in 0..count {
        if position + 15 > raw.len() {
            return Err("Unexpected end of MusicBee library while reading a track".into());
        }
        let pre = raw[position..position + 15].to_vec();
        position += 15;
        let (path_text, next) = read_pascal(&raw, position)?;
        position = next;
        let post_start = position;
        position = skip_to_next_track(&raw, position)?;
        tracks.push(MblTrack {
            pre_path_data: pre,
            path: path_text,
            post_path_data: raw[post_start..position].to_vec(),
        });
    }
    Ok(MblLibrary {
        path: path.to_path_buf(),
        header,
        tracks,
        trailing_data: raw[position..].to_vec(),
    })
}

fn write_mbl(library: &MblLibrary) -> Vec<u8> {
    let flag = library.header.first().copied().unwrap_or(0);
    let mut body = (((library.tracks.len() as u32) << 8) | u32::from(flag))
        .to_le_bytes()
        .to_vec();
    for track in &library.tracks {
        body.extend_from_slice(&track.pre_path_data);
        let encoded = track.path.as_bytes();
        body.extend(encode_varint(encoded.len()));
        body.extend_from_slice(encoded);
        body.extend_from_slice(&track.post_path_data);
    }
    body.extend_from_slice(&library.trailing_data);
    body
}

fn read_pascal(data: &[u8], offset: usize) -> Result<(String, usize), String> {
    let (length, position) =
        read_varint(data, offset).ok_or("Invalid MusicBee library path length")?;
    if position + length > data.len() {
        return Err("Unexpected end of MusicBee library path".into());
    }
    Ok((
        decode_text(&data[position..position + length]),
        position + length,
    ))
}

fn skip_to_next_track(data: &[u8], offset: usize) -> Result<usize, String> {
    let mut position = offset + 32;
    if position > data.len() {
        return Err("Unexpected end of MusicBee library metadata".into());
    }
    let mut art = data.get(position).copied();
    position += 1;
    while art.is_some_and(|byte| byte < 0xfe) {
        let (_, next) = read_pascal(data, position)?;
        position = next + 1;
        let (_, next) = read_pascal(data, position)?;
        position = next;
        art = data.get(position).copied();
        position += 1;
    }
    position += 1;
    if position > data.len() {
        return Err("Unexpected end of MusicBee library artwork block".into());
    }
    let mut tag = data.get(position).copied();
    position += 1;
    while tag.is_some_and(|byte| byte != 0) {
        if tag == Some(255) {
            if position + 2 > data.len() {
                break;
            }
            let count =
                u16::from_le_bytes(data[position..position + 2].try_into().unwrap()) as usize;
            position += 2 + count * 13;
            break;
        }
        let (_, next) = read_pascal(data, position)?;
        position = next;
        tag = data.get(position).copied();
        position += 1;
    }
    Ok(position)
}
