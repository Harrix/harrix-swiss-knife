//! Native Commands catalog built from Python action sources (no worker IPC).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::catalog::{Catalog, CatalogItem};

const CLI_SUFFIX: &str = " ꟲᴸᴵ";

pub(crate) struct MenuGroup {
    pub(crate) title: &'static str,
    icon: &'static str,
    pub(crate) ids: &'static [&'static str],
}

pub(crate) const GROUPS: &[MenuGroup] = &[
    MenuGroup {
        title: "Dev",
        icon: "🛠️",
        ids: &[
            "OnAboutDialog",
            "OnAddToAutostart",
            "OnCreateDesktopShortcut",
            "OnUninstall",
            "OnDownloadOptimizeDependencies",
            "OnUpdateLucideIcons",
            "OnBuildInstallZips",
            "OnUpdateNode",
            "OnNpmManagePackages",
            "OnOpenConfigJson",
            "OnSettingsEditor",
            "OnSetupDataForHsk",
            "OnTransferPrivateData",
            "OnSyncQuickAccessToTotalCommander",
            "OnUpdateHarrixSwissKnife",
            "OnViewRecentActionLogs",
            "OnShowActionUsageStats",
            "OnClearTempFolder",
            "OnUpdateUv",
            "OnUpgradeUvPackages",
            "OnInstallCli",
            "OnFluentGallery",
        ],
    },
    MenuGroup {
        title: "Android",
        icon: "📱",
        ids: &[
            "OnAndroidSetupSdk",
            "OnAndroidFormat",
            "OnAndroidCheck",
            "OnAndroidBuild",
            "OnBeatSaberSaves",
            "OnBackupQuestScreenshots",
        ],
    },
    MenuGroup {
        title: "VS Code",
        icon: "💻",
        ids: &[
            "OnVscodeFormat",
            "OnVscodeCheck",
            "OnSyncHarrixNotesExplorer",
            "OnInstallHarrixNotesExplorerExtension",
            "OnSyncSaveCommands",
            "OnBackupCursor",
        ],
    },
    MenuGroup {
        title: "Images",
        icon: "🖼️",
        ids: &[
            "OnOpenPhotosInViewer",
            "OnAskScreenshotWithAI",
            "OnRecognizeTextWithOcr",
            "OnRecognizeTextWithAI",
            "OnRecognizeTableWithAI",
            "-",
            "OnOptimize",
            "OnOptimizeDialogReplace",
            "OnOptimizeQuality",
            "OnOptimizeResize",
            "OnOptimizeSingleImage",
            "-",
            "OnConvertAvifToJpg",
            "OnConvertAvifToPng",
            "OnConvertMp4ToGif",
            "-",
            "OnClearImages",
            "OnOpenImages",
            "OnOpenOptimizedImages",
            "-",
            "OnOptimizeClipboard",
            "OnOptimizeClipboardDialog",
            "-",
            "OnScreenshotRegion",
            "OnScreenshotRegionClipboard",
            "OnScreenshotRegionTranslate",
            "OnRecordRegion",
        ],
    },
    MenuGroup {
        title: "File operations",
        icon: "🪟",
        ids: &[
            "OnAllFilesToParentFolder",
            "OnCloseAllAdobe",
            "OnLockDisks",
            "OnCheckFeaturedImage",
            "OnCheckFeaturedImageInFolders",
            "OnCheckMusicBeePlaylists",
            "OnSyncChromeYandexBookmarks",
            "OnCleanTemporary",
            "OnExtractZipArchives",
            "OnCombineForAI",
            "OnFlipSlashes",
            "OnDiscardGitChanges",
            "OnListFilesSimple",
            "OnListFilesSimpleIgnoreHiddenFolders",
            "OnListFilesCurrentFolder",
            "OnRemoveEmptyFolders",
            "OnRenameDateInFilenames",
            "OnRenameFb2EpubPdfFiles",
            "OnRenameFilesByMapping",
            "OnShrinkPdfBottomMargin",
            "OnGitCommitMessage",
            "OnNameGitCommitWithAI",
            "OnRenameLargestImagesToFeaturedImage",
            "OnTreeViewFolder",
            "OnTreeViewFolderIgnoreHiddenFolders",
        ],
    },
    MenuGroup {
        title: "Markdown",
        icon: "📓",
        ids: &[
            "OnNewMarkdown",
            "-",
            "OnDecreaseHeadingLevelContent",
            "OnGetListMoviesBooks",
            "OnIncreaseHeadingLevelContent",
            "-",
            "OnAppendYamlTag",
            "OnBeautifyMd",
            "OnRegenerateGMd",
            "OnBeautifyMdAndRegenerateGMd",
            "OnCheckMd",
            "OnMoveMdIntoNamedFolders",
            "OnDownloadAndReplaceImages",
            "OnFixMdWithQuotes",
            "OnGenerateShortNoteTocWithLinks",
            "OnGetSetVariablesFromYaml",
            "OnOptimizeImagesInMd",
            "OnOptimizeSelectedImages",
            "OnSortSections",
        ],
    },
    MenuGroup {
        title: "Site",
        icon: "🌐",
        ids: &[
            "OnAddSiteContentSubmodule",
            "OnCheckSiteBlocking",
            "OnFixSiteArticleLinkTitles",
            "OnGenerateStaticSite",
            "OnPullSiteSubmodules",
            "OnSliceHtmlTemplate",
        ],
    },
    MenuGroup {
        title: "Text",
        icon: "✍️",
        ids: &[
            "OnFixTextWithAI",
            "OnRewriteTextWithAI",
            "OnSpeechToTextWithAI",
            "OnFixTextWithAIFromClipboard",
            "OnAddRussianWordFormsWithAI",
        ],
    },
    MenuGroup {
        title: "Python",
        icon: "py.svg",
        ids: &[
            "OnHarrixCheckPython",
            "OnCheckPythonProject",
            "OnCheckPythonProjects",
            "OnNewUvLibrary",
            "OnNewUvProject",
            "OnNewUvNotebook",
            "OnPublishPythonLibrary",
            "OnSortRuffFmtDocsPythonCode",
            "OnSortRuffFmtPythonCode",
        ],
    },
    MenuGroup {
        title: "Rust",
        icon: "🦀",
        ids: &[
            "OnFormatRustCode",
            "OnCheckRustProject",
            "OnCheckRustProjects",
            "OnDocsRust",
            "OnNewCargoLibrary",
            "OnNewCargoProject",
        ],
    },
    MenuGroup {
        title: "Icons",
        icon: "🎨",
        ids: &["OnCheckImages", "OnBeautifyAndOptimizeIcons"],
    },
];

pub(crate) const ROOT: &[&str] = &[
    "OnBeatSaber",
    "OnCommands",
    "OnFinance",
    "OnFitness",
    "OnFood",
    "OnGitCommit",
    "OnHabits",
    "OnIcons",
    "OnRunMaintenanceChecklist",
    "OnQuickLauncher",
    "OnSnippets",
];

#[derive(Clone, Default)]
struct ParsedAction {
    title: String,
    description: String,
    identity_name: String,
    icon: String,
    icon_svg: String,
    bold_title: bool,
    cli_available: bool,
    cli_hint: String,
    quick_launcher: bool,
    explicit_description: String,
    source: PathBuf,
    /// Attributes assigned in the class body itself.
    own: Vec<&'static str>,
    bases: Vec<String>,
}

/// Tray menu matching Python `MainMenuBase`: alphabetical submenus, separators
/// inside groups, then root actions sorted by title.
pub fn tray_menu(catalog: &Catalog) -> Vec<hsk_win::MenuItem> {
    let mut menus = Vec::new();
    for group in GROUPS {
        let sample = group.ids.iter().find_map(|id| catalog.by_id(id)).cloned();
        let (icon_path, icon_emoji) = sample
            .as_ref()
            .map(|item| (item.group_icon_path.clone(), item.group_icon.clone()))
            .unwrap_or_else(|| (String::new(), group.icon.to_string()));
        menus.push(hsk_win::MenuItem {
            id: String::new(),
            title: group.title.to_string(),
            icon_path,
            icon_emoji,
            children: group_children(catalog, group.ids),
            bold: false,
            cli: false,
            separator: false,
        });
    }
    menus.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));

    let mut roots: Vec<&CatalogItem> = ROOT.iter().filter_map(|id| catalog.by_id(id)).collect();
    roots.sort_by(|a, b| {
        a.plain_title()
            .to_lowercase()
            .cmp(&b.plain_title().to_lowercase())
    });
    if !menus.is_empty() && !roots.is_empty() {
        menus.push(hsk_win::MenuItem {
            separator: true,
            ..hsk_win::MenuItem::default()
        });
    }
    menus.extend(roots.into_iter().map(CatalogItem::to_leaf_menu_item));
    menus
}

fn group_children(catalog: &Catalog, ids: &[&str]) -> Vec<hsk_win::MenuItem> {
    let mut out = Vec::new();
    let mut chunk: Vec<&CatalogItem> = Vec::new();
    let flush = |chunk: &mut Vec<&CatalogItem>, out: &mut Vec<hsk_win::MenuItem>| {
        chunk.sort_by(|a, b| {
            a.plain_title()
                .to_lowercase()
                .cmp(&b.plain_title().to_lowercase())
        });
        out.extend(chunk.drain(..).map(CatalogItem::to_leaf_menu_item));
    };
    for id in ids {
        if *id == "-" {
            flush(&mut chunk, &mut out);
            if out.last().is_some_and(|item| !item.separator) {
                out.push(hsk_win::MenuItem {
                    separator: true,
                    ..hsk_win::MenuItem::default()
                });
            }
            continue;
        }
        if let Some(item) = catalog.by_id(id) {
            chunk.push(item);
        }
    }
    flush(&mut chunk, &mut out);
    while out.last().is_some_and(|item| item.separator) {
        out.pop();
    }
    out
}

/// Build the same catalog the Python worker used to send over IPC.
///
/// Order matches the Python Commands window: Main first, then sections by
/// title, and commands sorted by title inside each separator-separated group.
pub fn load(project_root: &Path) -> Catalog {
    let sources = index_action_sources(project_root);
    let added = load_added_at(project_root);
    let mut items = Vec::new();
    push_sorted_ids(&mut items, project_root, ROOT, "", "", "", &sources, &added);
    // Exit closes the Main section; the tray menu adds its own Exit row.
    push_sorted_ids(
        &mut items,
        project_root,
        &["OnExit"],
        "",
        "",
        "",
        &sources,
        &added,
    );
    let mut groups: Vec<&MenuGroup> = GROUPS.iter().collect();
    groups.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    for group in groups {
        let (group_icon, group_icon_path) = resolve_group_icon(project_root, group.icon);
        push_sorted_ids(
            &mut items,
            project_root,
            group.ids,
            group.title,
            &group_icon,
            &group_icon_path,
            &sources,
            &added,
        );
    }
    Catalog { items }
}

/// Python `add_items`: sort each separator-separated chunk by the action title.
fn push_sorted_ids(
    items: &mut Vec<CatalogItem>,
    project_root: &Path,
    ids: &[&str],
    group: &str,
    group_icon: &str,
    group_icon_path: &str,
    sources: &HashMap<String, ParsedAction>,
    added: &HashMap<String, String>,
) {
    let mut chunk: Vec<&str> = Vec::new();
    let flush = |chunk: &mut Vec<&str>, items: &mut Vec<CatalogItem>| {
        chunk.sort_by(|a, b| title_sort_key(a, sources).cmp(&title_sort_key(b, sources)));
        for id in chunk.drain(..) {
            items.push(build_item(
                project_root,
                id,
                group,
                group_icon,
                group_icon_path,
                sources.get(id),
                added.get(id),
            ));
        }
    };
    for id in ids {
        if *id == "-" {
            flush(&mut chunk, items);
            continue;
        }
        chunk.push(*id);
    }
    flush(&mut chunk, items);
}

fn title_sort_key(id: &str, sources: &HashMap<String, ParsedAction>) -> String {
    sources
        .get(id)
        .map(|parsed| parsed.title.clone())
        .unwrap_or_else(|| id.to_string())
}

fn build_item(
    project_root: &Path,
    id: &str,
    group: &str,
    group_icon: &str,
    group_icon_path: &str,
    parsed: Option<&ParsedAction>,
    added: Option<&String>,
) -> CatalogItem {
    let parsed = parsed.cloned().unwrap_or_else(|| ParsedAction {
        title: id.to_string(),
        source: PathBuf::new(),
        ..ParsedAction::default()
    });
    let plain = parsed.title.replace('`', "");
    let mut display = plain.clone();
    if parsed.bold_title {
        display = format!("★ {display}");
    }
    if parsed.cli_available {
        display.push_str(CLI_SUFFIX);
    }
    let description = if !parsed.explicit_description.is_empty() {
        parsed.explicit_description.clone()
    } else {
        parsed.description.clone()
    };
    let svg_path = resolve_action_svg(project_root, &parsed.icon_svg);
    let (tray_icon_path, tray_icon_emoji) = if !svg_path.is_empty() {
        (svg_path.clone(), String::new())
    } else {
        (String::new(), parsed.icon.clone())
    };
    let stamp = added.cloned().unwrap_or_default();
    let added_date = stamp.get(..10).unwrap_or("").to_string();
    let rel = relative_source(project_root, &parsed.source);
    CatalogItem {
        id: id.to_string(),
        title: display.clone(),
        title_plain: plain,
        title_markdown: parsed.title,
        description,
        icon: parsed.icon,
        icon_svg: svg_path,
        tray_icon_path,
        tray_icon_emoji,
        group: group.to_string(),
        group_icon: group_icon.to_string(),
        group_icon_path: group_icon_path.to_string(),
        added_at: stamp.clone(),
        added_date,
        missing_added_at: stamp.is_empty(),
        cli_available: parsed.cli_available,
        cli_copy: if parsed.cli_available {
            if parsed.cli_hint.trim().is_empty() {
                "hsk".into()
            } else {
                format!("hsk {}", parsed.cli_hint.trim())
            }
        } else {
            String::new()
        },
        bold_title: parsed.bold_title,
        identity_name: parsed.identity_name,
        identity_class: id.to_string(),
        identity_path: rel,
        search_haystack: display
            .replace('`', "")
            .trim_start_matches("★ ")
            .trim_end_matches(CLI_SUFFIX)
            .trim()
            .to_lowercase(),
        quick_launcher: parsed.quick_launcher,
    }
}

fn index_action_sources(project_root: &Path) -> HashMap<String, ParsedAction> {
    let mut map = HashMap::new();
    let root = project_root.join("src/harrix_swiss_knife/actions");
    walk_py(&root, &mut map);
    inherit_attributes(&map)
}

/// Fill the attributes a class does not assign from its base classes, as Python does.
fn inherit_attributes(classes: &HashMap<String, ParsedAction>) -> HashMap<String, ParsedAction> {
    classes
        .iter()
        .map(|(name, parsed)| {
            let mut parsed = parsed.clone();
            let mut queue: Vec<String> = parsed.bases.iter().rev().cloned().collect();
            let mut seen = vec![name.clone()];
            while let Some(base_name) = queue.pop() {
                let Some(base) = classes.get(&base_name) else {
                    continue;
                };
                if seen.contains(&base_name) {
                    continue;
                }
                for key in &base.own {
                    if parsed.own.contains(key) {
                        continue;
                    }
                    match *key {
                        "icon" => parsed.icon = base.icon.clone(),
                        "icon_svg" => parsed.icon_svg = base.icon_svg.clone(),
                        "cli_hint" => parsed.cli_hint = base.cli_hint.clone(),
                        "bold_title" => parsed.bold_title = base.bold_title,
                        "cli_available" => parsed.cli_available = base.cli_available,
                        "quick_launcher" => parsed.quick_launcher = base.quick_launcher,
                        _ => continue,
                    }
                    parsed.own.push(key);
                }
                queue.extend(base.bases.iter().rev().cloned());
                seen.push(base_name);
            }
            (name.clone(), parsed)
        })
        .collect()
}

fn walk_py(dir: &Path, map: &mut HashMap<String, ParsedAction>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk_py(&path, map);
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("py") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for (name, parsed) in parse_actions(&text, &path) {
            map.insert(name, parsed);
        }
    }
}

fn parse_actions(text: &str, path: &Path) -> Vec<(String, ParsedAction)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some(name) = class_name(line) {
            let (parsed, next) = parse_class(&lines, i, path);
            out.push((name, parsed));
            i = next;
            continue;
        }
        i += 1;
    }
    out
}

fn class_name(line: &str) -> Option<String> {
    // Base classes such as `ConvertAvifActionBase` give their attributes to the actions.
    let rest = line.trim_start().strip_prefix("class ")?;
    let name: String = rest
        .chars()
        .take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
        .collect();
    if name.starts_with("On") || (line.starts_with("class ") && !name.is_empty()) {
        Some(name)
    } else {
        None
    }
}

/// Names between the parentheses of a class statement, which may span several lines.
fn base_names(lines: &[&str]) -> Vec<String> {
    let mut head = String::new();
    for line in lines {
        head.push_str(line);
        if line.trim_end().ends_with(':') {
            break;
        }
    }
    let Some((_, rest)) = head.split_once('(') else {
        return Vec::new();
    };
    rest.split(')')
        .next()
        .unwrap_or("")
        .split(',')
        .map(|name| name.trim().rsplit('.').next().unwrap_or("").to_string())
        .filter(|name| !name.is_empty() && !name.contains('='))
        .collect()
}

fn parse_class(lines: &[&str], start: usize, path: &Path) -> (ParsedAction, usize) {
    let mut parsed = ParsedAction {
        source: path.to_path_buf(),
        title: String::new(),
        bases: base_names(&lines[start..]),
        ..ParsedAction::default()
    };
    let mut i = start + 1;
    let mut doc = String::new();
    let mut in_doc = false;
    let mut class_body = true;
    while i < lines.len() {
        let line = lines[i];
        if class_name(line).is_some() {
            break;
        }
        let trimmed = line.trim();
        if doc.is_empty() && !in_doc {
            if let Some(quote) = doc_quote(trimmed) {
                let rest = strip_string_prefix(trimmed).trim_start_matches(quote);
                if rest.contains(quote) {
                    doc = rest.split(quote).next().unwrap_or("").trim().to_string();
                } else {
                    in_doc = true;
                    if !rest.trim().is_empty() {
                        doc = rest.trim().to_string();
                    }
                }
                i += 1;
                continue;
            }
        }
        if in_doc {
            if trimmed.contains("\"\"\"") || trimmed.contains("'''") {
                in_doc = false;
            } else if doc.is_empty() && !trimmed.is_empty() {
                doc = trimmed.to_string();
            }
            i += 1;
            continue;
        }
        let indent = line.len().saturating_sub(line.trim_start().len());
        if !trimmed.is_empty() && indent == 0 {
            break;
        }
        if class_body && indent == 4 && is_class_body_end(trimmed) {
            class_body = false;
        }
        if class_body && indent == 4 {
            if let Some(value) = attr_str(trimmed, "title") {
                parsed.title = value;
            } else if let Some(value) = attr_str(trimmed, "icon") {
                parsed.icon = value;
                parsed.own.push("icon");
            } else if let Some(value) = attr_str(trimmed, "icon_svg") {
                parsed.icon_svg = value;
                parsed.own.push("icon_svg");
            } else if let Some(value) = attr_str(trimmed, "cli_hint") {
                parsed.cli_hint = value;
                parsed.own.push("cli_hint");
            } else if let Some(value) = attr_str(trimmed, "description") {
                parsed.explicit_description = value;
            } else if let Some(value) = attr_bool(trimmed, "bold_title") {
                parsed.bold_title = value;
                parsed.own.push("bold_title");
            } else if let Some(value) = attr_bool(trimmed, "cli_available") {
                parsed.cli_available = value;
                parsed.own.push("cli_available");
            } else if let Some(value) = attr_bool(trimmed, "quick_launcher") {
                parsed.quick_launcher = value;
                parsed.own.push("quick_launcher");
            }
        }
        i += 1;
    }
    parsed.description = doc.clone();
    parsed.identity_name = doc.trim_end_matches('.').to_string();
    if parsed.title.is_empty() {
        parsed.title = parsed.identity_name.clone();
    }
    if parsed.identity_name.is_empty() {
        parsed.identity_name = parsed.title.replace('`', "");
    }
    (parsed, i)
}

fn strip_string_prefix(trimmed: &str) -> &str {
    let mut rest = trimmed;
    while let Some(ch) = rest.chars().next() {
        if matches!(ch, 'r' | 'R' | 'u' | 'U' | 'f' | 'F' | 'b' | 'B') {
            rest = &rest[ch.len_utf8()..];
        } else {
            break;
        }
    }
    rest
}

fn doc_quote(trimmed: &str) -> Option<&'static str> {
    let rest = strip_string_prefix(trimmed);
    if rest.starts_with("\"\"\"") {
        Some("\"\"\"")
    } else if rest.starts_with("'''") {
        Some("'''")
    } else {
        None
    }
}

fn is_class_body_end(trimmed: &str) -> bool {
    trimmed.starts_with("def ")
        || trimmed.starts_with("async def ")
        || trimmed.starts_with('@')
        || trimmed.starts_with("class ")
}

fn assignment_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let direct = format!("{key} = ");
    if let Some(rest) = line.strip_prefix(&direct) {
        return Some(rest.trim());
    }
    let annotated = format!("{key}:");
    let rest = line.strip_prefix(&annotated)?.trim_start();
    let eq = rest.find('=')?;
    Some(rest[eq + 1..].trim())
}

fn attr_str(line: &str, key: &str) -> Option<String> {
    let rest = assignment_value(line, key)?;
    if rest.starts_with('"') {
        Some(unquote(rest, '"'))
    } else if rest.starts_with('\'') {
        Some(unquote(rest, '\''))
    } else if rest.starts_with("r\"") || rest.starts_with("r'") {
        Some(unquote(&rest[1..], rest.as_bytes()[1] as char))
    } else {
        None
    }
}

fn unquote(text: &str, quote: char) -> String {
    let inner = text.trim().trim_start_matches(quote);
    inner
        .split(quote)
        .next()
        .unwrap_or("")
        .replace("\\\"", "\"")
        .replace("\\'", "'")
}

fn attr_bool(line: &str, key: &str) -> Option<bool> {
    let rest = assignment_value(line, key)?;
    if rest.starts_with("True") {
        Some(true)
    } else if rest.starts_with("False") {
        Some(false)
    } else {
        None
    }
}

fn resolve_action_svg(project_root: &Path, name: &str) -> String {
    let raw = name.trim();
    if raw.is_empty() || raw.contains("..") || raw.contains('/') || raw.contains('\\') {
        return String::new();
    }
    let filename = if raw.to_ascii_lowercase().ends_with(".svg") {
        raw.to_string()
    } else {
        format!("{raw}.svg")
    };
    let path = project_root
        .join("src/harrix_swiss_knife/assets/actions")
        .join(filename);
    if path.is_file() {
        path.to_string_lossy().into_owned()
    } else {
        String::new()
    }
}

fn resolve_group_icon(project_root: &Path, spec: &str) -> (String, String) {
    let svg = resolve_action_svg(project_root, spec);
    if !svg.is_empty() {
        return (String::new(), svg);
    }
    let name = if spec.to_ascii_lowercase().ends_with(".svg") {
        spec.to_string()
    } else {
        format!("{spec}.svg")
    };
    let path = project_root
        .join("src/harrix_swiss_knife/assets")
        .join(&name);
    if path.is_file() {
        (String::new(), path.to_string_lossy().into_owned())
    } else {
        (spec.to_string(), String::new())
    }
}

fn load_added_at(project_root: &Path) -> HashMap<String, String> {
    let path = project_root.join("config/action_added_at.json");
    let Ok(text) = std::fs::read_to_string(path) else {
        return HashMap::new();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

fn relative_source(project_root: &Path, source: &Path) -> String {
    source
        .strip_prefix(project_root)
        .unwrap_or(source)
        .to_string_lossy()
        .replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .canonicalize()
            .expect("project root")
    }

    #[test]
    fn catalog_sorts_commands_like_python_commands_window() {
        let catalog = load(&project_root());
        let main: Vec<&str> = catalog
            .items
            .iter()
            .filter(|item| item.is_main())
            .map(|item| item.plain_title())
            .collect();
        assert_eq!(main.last().copied(), Some("Exit"));
        let main = &main[..main.len() - 1];
        let mut main_sorted = main.to_vec();
        main_sorted.sort_by_key(|title| title.to_string());
        assert_eq!(main, main_sorted);
        assert_eq!(main.first().copied(), Some("Beat Saber tracker"));

        let android: Vec<&str> = catalog
            .items
            .iter()
            .filter(|item| item.display_group() == "Android")
            .map(|item| item.plain_title())
            .collect();
        assert_eq!(android.first().copied(), Some("Backup Quest screenshots…"));
        let mut android_sorted = android.clone();
        android_sorted.sort_by_key(|title| title.to_string());
        assert_eq!(android, android_sorted);

        let images: Vec<&str> = catalog
            .items
            .iter()
            .filter(|item| item.display_group() == "Images")
            .map(|item| item.id.as_str())
            .collect();
        let recognize = images
            .iter()
            .position(|id| *id == "OnRecognizeTableWithAI")
            .expect("recognize table");
        let optimize = images
            .iter()
            .position(|id| *id == "OnOptimize")
            .expect("optimize");
        assert!(recognize < optimize);
    }

    #[test]
    fn tray_menu_matches_python_dev_and_root_order() {
        let catalog = load(&project_root());
        let menu = tray_menu(&catalog);
        let titles: Vec<&str> = menu.iter().map(|item| item.title.as_str()).collect();
        let dev_at = titles
            .iter()
            .position(|title| *title == "Dev")
            .expect("Dev");
        assert!(titles[..dev_at]
            .windows(2)
            .all(|pair| pair[0].to_lowercase() <= pair[1].to_lowercase()));
        let dev = &menu[dev_at];
        let child_titles: Vec<&str> = dev
            .children
            .iter()
            .map(|item| item.title.as_str())
            .collect();
        assert!(child_titles.contains(&"Add to Windows autostart"));
        assert!(child_titles.contains(&"Create desktop shortcut"));
        assert!(child_titles.contains(&"Install CLI (hsk on PATH)"));
        assert!(child_titles.contains(&"Update uv"));
        assert!(child_titles.contains(&"Update Harrix Swiss Knife from GitHub…"));
        assert!(!child_titles.iter().any(|title| title.starts_with("icon =")));
        assert!(!child_titles.iter().any(|title| *title == "Result"));
        let update = dev
            .children
            .iter()
            .find(|item| item.id == "OnUpdateHarrixSwissKnife")
            .expect("update action");
        assert!(update.bold);
        let update_at = child_titles
            .iter()
            .position(|title| *title == "Update Harrix Swiss Knife from GitHub…")
            .unwrap();
        let uv_at = child_titles
            .iter()
            .position(|title| *title == "Update uv")
            .unwrap();
        assert!(update_at < uv_at);

        let roots: Vec<&str> = menu
            .iter()
            .filter(|item| item.children.is_empty() && !item.separator)
            .map(|item| item.title.as_str())
            .collect();
        let mut sorted = roots.clone();
        sorted.sort_by_key(|title| title.to_lowercase());
        assert_eq!(roots, sorted);
        assert!(roots.contains(&"Maintenance checklist"));
        assert!(roots.contains(&"Vector Icons"));
        let maintenance = roots
            .iter()
            .position(|title| *title == "Maintenance checklist")
            .unwrap();
        let vector = roots
            .iter()
            .position(|title| *title == "Vector Icons")
            .unwrap();
        assert!(maintenance < vector);
        let vscode = menu
            .iter()
            .position(|item| item.title == "VS Code")
            .expect("VS Code");
        assert!(menu.get(vscode + 1).is_some_and(|item| item.separator));
    }

    #[test]
    fn actions_inherit_attributes_of_base_classes() {
        let catalog = load(&project_root());
        let item = |id: &str| {
            let found = catalog.items.iter().find(|item| item.id == id);
            found.expect("action").clone()
        };
        assert!(item("OnOptimizeResize").bold_title);
        assert!(!item("OnConvertAvifToJpg").icon.is_empty());
        assert!(!item("OnConvertAvifToJpg").bold_title);
        assert_eq!(
            item("OnOpenConfigJson").title_markdown,
            "Open `config.json`"
        );
        assert_eq!(item("OnOpenConfigJson").plain_title(), "Open config.json");
    }

    #[test]
    fn tray_menu_keeps_images_separators() {
        let catalog = load(&project_root());
        let menu = tray_menu(&catalog);
        let images = menu
            .iter()
            .find(|item| item.title == "Images")
            .expect("Images");
        assert!(images.children.iter().any(|item| item.separator));
    }
}
