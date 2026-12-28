//! Site article dual-link helpers — Python `actions/common/site_article_links.py`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;
use serde_json::Value;

const MIN_REPO_TAIL_PARTS: usize = 2;

/// Parsed content article coordinates.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentArticleRef {
    pub section: String,
    pub year: Option<String>,
    pub lang: String,
    pub slug: String,
}

impl ContentArticleRef {
    /// GitHub blob URL for `{slug}/{slug}.md`.
    pub fn github_blob_url(&self, settings: &SiteLinkSettings) -> String {
        let repo = self.repo_name(settings);
        format!(
            "https://github.com/{}/{repo}/blob/main/{}/{}.md",
            settings.github_user, self.slug, self.slug
        )
    }

    /// Content repository folder/name for this article.
    pub fn repo_name(&self, settings: &SiteLinkSettings) -> String {
        let mut name = format!("{}-{}", settings.site_name, self.section);
        if let Some(year) = &self.year {
            name.push('-');
            name.push_str(year);
        }
        if !self.lang.is_empty() && self.lang != settings.default_language {
            name.push('-');
            name.push_str(&self.lang);
        }
        name
    }

    /// Published site URL for this article.
    pub fn site_url(&self, settings: &SiteLinkSettings) -> String {
        let lang = if self.lang.is_empty() {
            settings.default_language.as_str()
        } else {
            self.lang.as_str()
        };
        let mut segments = vec![lang, self.section.as_str()];
        if let Some(year) = &self.year {
            segments.push(year);
        }
        segments.push(&self.slug);
        format!("https://{}/{}/", settings.site_name, segments.join("/"))
    }

    /// Site-repo relative path for this content repository (no slug).
    pub fn submodule_relpath(&self, settings: &SiteLinkSettings) -> String {
        let lang = if self.lang.is_empty() {
            settings.default_language.as_str()
        } else {
            self.lang.as_str()
        };
        let mut segments = vec!["content", lang, self.section.as_str()];
        if let Some(year) = &self.year {
            segments.push(year);
        }
        segments.join("/")
    }
}

/// One dual link occurrence inside a Markdown file.
#[derive(Clone, Debug)]
pub struct DualLinkMatch {
    pub start: usize,
    pub end: usize,
    pub title: String,
    pub github_url: String,
    pub site_url: String,
    pub repo: String,
    pub slug: String,
}

/// Result of ensuring `permalink` / `permalink-source` in article YAML.
#[derive(Clone, Debug)]
pub struct PermalinkYamlFix {
    pub text: String,
    pub changes: Vec<String>,
}

/// One convertible site-relative or site-absolute Markdown link.
#[derive(Clone, Debug)]
pub struct RelativeSiteLinkMatch {
    pub start: usize,
    pub end: usize,
    pub target: String,
    pub article: ContentArticleRef,
}

/// Defaults used when building or parsing site article links.
#[derive(Clone, Debug)]
pub struct SiteLinkSettings {
    pub default_language: String,
    pub site_name: String,
    pub github_user: String,
}

impl Default for SiteLinkSettings {
    fn default() -> Self {
        Self {
            default_language: "ru".into(),
            site_name: "harrix.dev".into(),
            github_user: "Harrix".into(),
        }
    }
}

/// Index `(repo_name, slug) -> H1 title` under a content root folder.
pub fn build_article_title_index(content_root: &Path) -> HashMap<(String, String), String> {
    let mut index = HashMap::new();
    let Ok(entries) = std::fs::read_dir(content_root) else {
        return index;
    };
    let mut repos: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && !file_name(path).starts_with('.'))
        .collect();
    repos.sort();
    for repo_dir in repos {
        let Ok(articles) = std::fs::read_dir(&repo_dir) else {
            continue;
        };
        let mut article_dirs: Vec<PathBuf> = articles
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.is_dir() && !file_name(path).starts_with('.'))
            .collect();
        article_dirs.sort();
        for article_dir in article_dirs {
            let slug = file_name(&article_dir);
            let md_path = article_dir.join(format!("{slug}.md"));
            if !md_path.is_file() {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&md_path) else {
                continue;
            };
            let title = extract_first_h1(&text);
            if !title.is_empty() {
                index.insert((file_name(&repo_dir), slug), title);
            }
        }
    }
    index
}

/// Resolve content repos root from `paths_sites[0].input`.
pub fn content_root_from_config(config: &Value) -> Option<PathBuf> {
    let first = config.get("paths_sites")?.as_array()?.first()?;
    let raw = first.get("input")?.as_str()?.trim();
    if raw.is_empty() {
        return None;
    }
    let path = PathBuf::from(raw);
    let resolved = path.canonicalize().unwrap_or(path);
    resolved.is_dir().then_some(resolved)
}

/// Check/fix/add `permalink-source` and `permalink` top-level YAML keys.
pub fn ensure_article_permalink_yaml(
    markdown: &str,
    article: &ContentArticleRef,
    settings: &SiteLinkSettings,
) -> PermalinkYamlFix {
    let expected = [
        ("permalink-source", article.github_blob_url(settings)),
        ("permalink", article.site_url(settings)),
    ];
    let had_bom = markdown.starts_with('\u{feff}');
    let body = markdown.strip_prefix('\u{feff}').unwrap_or(markdown);
    let Some(fm) = frontmatter_re().find(body) else {
        let yaml_block = format!(
            "---\npermalink-source: {}\npermalink: {}\n---\n\n",
            expected[0].1, expected[1].1
        );
        let mut new_text = yaml_block + body.trim_start_matches('\n');
        if had_bom {
            new_text.insert(0, '\u{feff}');
        }
        return PermalinkYamlFix {
            text: new_text,
            changes: vec!["permalink-source added".into(), "permalink added".into()],
        };
    };
    let fm_full = fm.as_str();
    let newline = if fm_full.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let inner = fm_full
        .trim()
        .strip_prefix("---")
        .unwrap_or(fm_full)
        .strip_suffix("---")
        .unwrap_or(fm_full)
        .trim_matches(|ch| ch == '\r' || ch == '\n');
    let mut lines: Vec<String> = inner
        .split('\n')
        .map(|line| line.trim_end_matches('\r').to_string())
        .collect();
    let mut key_line_indexes = HashMap::new();
    for (index, line) in lines.iter().enumerate() {
        if let Some(caps) = yaml_key_re().captures(line) {
            key_line_indexes.insert(caps[1].to_string(), index);
        }
    }
    let mut changes = Vec::new();
    for (key, value) in expected {
        let new_line = format!("{key}: {value}");
        if let Some(&index) = key_line_indexes.get(key) {
            let current = yaml_scalar_value(&lines[index]);
            if normalize_url_for_compare(&current) == normalize_url_for_compare(&value) {
                continue;
            }
            lines[index] = new_line;
            changes.push(format!("{key} fixed"));
        } else {
            lines.push(new_line);
            changes.push(format!("{key} added"));
        }
    }
    if changes.is_empty() {
        return PermalinkYamlFix {
            text: markdown.to_string(),
            changes,
        };
    }
    let new_inner = lines.join(newline);
    let new_fm = format!("---{newline}{new_inner}{newline}---{newline}");
    let mut new_text = new_fm + &body[fm.end()..];
    if had_bom {
        new_text.insert(0, '\u{feff}');
    }
    PermalinkYamlFix {
        text: new_text,
        changes,
    }
}

/// Build the expected site URL from a content repo name and slug.
pub fn expected_site_url_from_repo(
    repo: &str,
    slug: &str,
    settings: &SiteLinkSettings,
) -> Option<String> {
    let parsed = parse_content_repo_name(repo, settings)?;
    Some(
        ContentArticleRef {
            section: parsed.section,
            year: parsed.year,
            lang: parsed.lang,
            slug: slug.to_string(),
        }
        .site_url(settings),
    )
}

/// Return the first ATX H1 after optional YAML frontmatter.
pub fn extract_first_h1(markdown: &str) -> String {
    let body = markdown.strip_prefix('\u{feff}').unwrap_or(markdown);
    let body = frontmatter_re()
        .find(body)
        .map(|found| &body[found.end()..])
        .unwrap_or(body);
    let mut in_fence = false;
    for raw_line in body.split('\n') {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if line.starts_with("<!--") && line.contains("-->") {
            continue;
        }
        if let Some(caps) = h1_re().captures(line) {
            if !line.starts_with("##") {
                return caps[1].trim().to_string();
            }
        }
    }
    String::new()
}

/// Return all dual-link matches in `text`.
pub fn find_dual_links(text: &str) -> Vec<DualLinkMatch> {
    dual_link_re()
        .captures_iter(text)
        .filter_map(|caps| {
            let full = caps.get(0)?;
            let slug = caps.name("slug")?.as_str();
            let slug2 = caps.name("slug2")?.as_str();
            if slug != slug2 {
                return None;
            }
            Some(DualLinkMatch {
                start: full.start(),
                end: full.end(),
                title: caps.name("title")?.as_str().to_string(),
                github_url: caps.name("github")?.as_str().to_string(),
                site_url: caps.name("site")?.as_str().to_string(),
                repo: caps.name("repo")?.as_str().to_string(),
                slug: slug.to_string(),
            })
        })
        .collect()
}

/// Return site-relative / site-absolute article links that are not already dual links.
pub fn find_relative_site_links(
    text: &str,
    settings: &SiteLinkSettings,
) -> Vec<RelativeSiteLinkMatch> {
    let dual_spans: Vec<(usize, usize)> = find_dual_links(text)
        .into_iter()
        .map(|item| (item.start, item.end))
        .collect();
    let mut results = Vec::new();
    for caps in md_link_re().captures_iter(text) {
        let Some(full) = caps.get(0) else {
            continue;
        };
        let start = full.start();
        let end = full.end();
        if start > 0 && text.as_bytes().get(start - 1) == Some(&b'!') {
            continue;
        }
        if dual_spans
            .iter()
            .any(|(span_start, span_end)| *span_start <= start && start < *span_end)
        {
            continue;
        }
        let target = caps
            .name("target")
            .map(|item| item.as_str().trim())
            .unwrap_or("");
        let lower = target.to_ascii_lowercase();
        if lower.starts_with("https://github.com/") || lower.starts_with("http://github.com/") {
            continue;
        }
        if looks_like_asset_target(target) {
            continue;
        }
        let Some(article) = parse_site_url_or_path(target, settings) else {
            continue;
        };
        results.push(RelativeSiteLinkMatch {
            start,
            end,
            target: target.to_string(),
            article,
        });
    }
    results
}

/// Build `[title](github) | [↗️](site)` for an article ref.
pub fn format_dual_link(
    title: &str,
    article: &ContentArticleRef,
    settings: &SiteLinkSettings,
) -> String {
    format!(
        "[{title}]({}) | [↗️]({})",
        article.github_blob_url(settings),
        article.site_url(settings)
    )
}

/// Return `https://github.com/{user}/{repo}` for a content repository name.
pub fn github_https_url_for_repo(repo_name: &str, settings: &SiteLinkSettings) -> String {
    format!("https://github.com/{}/{repo_name}", settings.github_user)
}

/// Return `true` when an English article links to a Russian one.
pub fn is_forbidden_cross_language_link(source_lang: &str, target_lang: &str) -> bool {
    source_lang == "en" && target_lang == "ru"
}

/// Return `true` when link text is one non-empty token with no whitespace.
pub fn is_single_word_link_text(text: &str) -> bool {
    let stripped = text.trim();
    !stripped.is_empty() && !stripped.chars().any(char::is_whitespace)
}

/// Normalize URL for equality checks (strip trailing slash).
pub fn normalize_url_for_compare(url: &str) -> String {
    url.trim().trim_end_matches('/').to_string()
}

/// Parse `{site}-{section}[-{year}][-{lang}]` into article coordinates (slug empty).
pub fn parse_content_repo_name(
    repo_name: &str,
    settings: &SiteLinkSettings,
) -> Option<ContentArticleRef> {
    let prefix = format!("{}-", settings.site_name);
    let rest = repo_name.strip_prefix(&prefix)?;
    let mut tokens: Vec<&str> = rest.split('-').filter(|token| !token.is_empty()).collect();
    if tokens.is_empty() {
        return None;
    }
    let mut lang = settings.default_language.clone();
    let mut year = None;
    if tokens.len() >= MIN_REPO_TAIL_PARTS && lang_re().is_match(tokens[tokens.len() - 1]) {
        lang = tokens.pop()?.to_ascii_lowercase();
    }
    if tokens.len() >= MIN_REPO_TAIL_PARTS && year_re().is_match(tokens[tokens.len() - 1]) {
        year = Some(tokens.pop()?.to_string());
    }
    let section = tokens.join("-");
    if section.is_empty() {
        return None;
    }
    Some(ContentArticleRef {
        section,
        year,
        lang,
        slug: String::new(),
    })
}

/// Parse `/games/dashes/`, `/ru/articles/2017/slug/`, or full site URLs into a ref.
pub fn parse_site_url_or_path(raw: &str, settings: &SiteLinkSettings) -> Option<ContentArticleRef> {
    let mut path_text = raw.trim().to_string();
    if path_text.is_empty() {
        return None;
    }
    let site_https = format!("https://{}/", settings.site_name);
    let site_http = format!("http://{}/", settings.site_name);
    let lower = path_text.to_ascii_lowercase();
    if lower.starts_with(&site_https.to_ascii_lowercase()) {
        path_text = path_text[site_https.len()..].to_string();
    } else if lower.starts_with(&site_http.to_ascii_lowercase()) {
        path_text = path_text[site_http.len()..].to_string();
    } else if path_text.starts_with('/') {
        path_text = path_text.trim_start_matches('/').to_string();
    } else {
        return None;
    }
    path_text = path_text
        .split('?')
        .next()
        .unwrap_or("")
        .split('#')
        .next()
        .unwrap_or("")
        .trim_matches('/')
        .to_string();
    let mut parts: Vec<&str> = path_text
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() < MIN_REPO_TAIL_PARTS {
        return None;
    }
    let mut lang = settings.default_language.clone();
    if lang_re().is_match(parts[0]) {
        lang = parts.remove(0).to_ascii_lowercase();
    }
    if parts.len() < MIN_REPO_TAIL_PARTS {
        return None;
    }
    let slug = parts.pop()?.to_string();
    let mut year = None;
    if parts.len() >= MIN_REPO_TAIL_PARTS && year_re().is_match(parts[parts.len() - 1]) {
        year = Some(parts.pop()?.to_string());
    }
    let section = parts.join("-");
    if section.is_empty() || slug.is_empty() || asset_ext_re().is_match(&slug) {
        return None;
    }
    Some(ContentArticleRef {
        section,
        year,
        lang,
        slug,
    })
}

/// Return `original` with the dual-link title at `item` replaced by `new_title`.
pub fn replace_dual_link_title(original: &str, item: &DualLinkMatch, new_title: &str) -> String {
    let replacement = format!(
        "[{new_title}]({}) | [↗️]({})",
        item.github_url, item.site_url
    );
    replace_span(original, item.start, item.end, &replacement)
}

/// Return `original` with `[start:end]` replaced by `replacement`.
pub fn replace_span(original: &str, start: usize, end: usize, replacement: &str) -> String {
    let mut out = String::with_capacity(original.len() + replacement.len());
    out.push_str(&original[..start]);
    out.push_str(replacement);
    out.push_str(&original[end..]);
    out
}

/// Return article ref when `md_path` is `{repo}/{slug}/{slug}.md` under a content repo name.
pub fn resolve_content_article_ref(
    md_path: &Path,
    settings: &SiteLinkSettings,
) -> Option<ContentArticleRef> {
    let path = md_path
        .canonicalize()
        .unwrap_or_else(|_| md_path.to_path_buf());
    if path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
        != Some("md")
    {
        return None;
    }
    let slug = path.file_stem()?.to_str()?.to_string();
    if path.parent()?.file_name()?.to_str()? != slug {
        return None;
    }
    let repo_name = path.parent()?.parent()?.file_name()?.to_str()?.to_string();
    let parsed = parse_content_repo_name(&repo_name, settings)?;
    Some(ContentArticleRef {
        section: parsed.section,
        year: parsed.year,
        lang: parsed.lang,
        slug,
    })
}

/// Build `SiteLinkSettings` from optional config keys (with defaults).
pub fn site_link_settings_from_config(config: &Value) -> SiteLinkSettings {
    let defaults = SiteLinkSettings::default();
    SiteLinkSettings {
        site_name: nonempty_str(config, "site_name").unwrap_or(defaults.site_name),
        github_user: nonempty_str(config, "github_user").unwrap_or(defaults.github_user),
        default_language: nonempty_str(config, "site_default_language")
            .unwrap_or(defaults.default_language),
    }
}

/// Resolve main site Git repository path from `path_site_repo`.
pub fn site_repo_from_config(config: &Value) -> Option<PathBuf> {
    let raw = config.get("path_site_repo")?.as_str()?.trim();
    if raw.is_empty() {
        return None;
    }
    let path = PathBuf::from(raw);
    let resolved = path.canonicalize().unwrap_or(path);
    resolved.is_dir().then_some(resolved)
}

/// Scan Markdown files, convert relative site links, fix dual-link titles and YAML.
pub fn fix_article_link_titles(folder: &Path, config: &Value) -> String {
    let mut lines = Vec::new();
    let Some(content_root) = content_root_from_config(config) else {
        return "❌ Content repos folder not found. Set `paths_sites[0].input` in config.json."
            .into();
    };
    let settings = site_link_settings_from_config(config);
    lines.push(format!("📂 Content repos: {}", content_root.display()));
    let title_index = build_article_title_index(&content_root);
    lines.push(format!("📚 Indexed articles: {}", title_index.len()));

    let mut md_files = Vec::new();
    collect_md_files(folder, &mut md_files);
    md_files.sort();

    let mut fixed_count = 0usize;
    let mut converted_count = 0usize;
    let mut permalink_yaml_count = 0usize;
    let mut missing_count = 0usize;
    let mut mismatch_count = 0usize;
    let mut cross_lang_count = 0usize;
    let mut checked_dual = 0usize;
    let mut checked_relative = 0usize;
    let mut checked_permalink_yaml = 0usize;

    for md_path in harrix_rslib::progress::iter_with_progress(md_files, false, None, None) {
        let original = match std::fs::read_to_string(&md_path) {
            Ok(text) => text,
            Err(exc) => {
                lines.push(format!("❌ {}: cannot read ({exc})", md_path.display()));
                continue;
            }
        };
        let mut updated = original.clone();
        let article_ref = resolve_content_article_ref(&md_path, &settings);
        let source_lang = article_ref.as_ref().map(|item| item.lang.clone());
        if let Some(article) = &article_ref {
            checked_permalink_yaml += 1;
            let yaml_fix = ensure_article_permalink_yaml(&updated, article, &settings);
            if !yaml_fix.changes.is_empty() {
                updated = yaml_fix.text;
                permalink_yaml_count += 1;
                lines.push(format!(
                    "📎 {}: YAML permalinks ({})",
                    md_path.display(),
                    yaml_fix.changes.join(", ")
                ));
            }
        }

        let relative_matches = find_relative_site_links(&updated, &settings);
        for item in relative_matches.into_iter().rev() {
            checked_relative += 1;
            let loc = location(&md_path, &updated, item.start);
            let repo = item.article.repo_name(&settings);
            if source_lang
                .as_deref()
                .is_some_and(|lang| is_forbidden_cross_language_link(lang, &item.article.lang))
            {
                cross_lang_count += 1;
                lines.push(format!(
                    "⚠️ {loc}: English article must not link to Russian article `{repo}/{}`\n  site: {}",
                    item.article.slug, item.target
                ));
                continue;
            }
            let key = (repo.clone(), item.article.slug.clone());
            let Some(title) = title_index.get(&key) else {
                missing_count += 1;
                lines.push(format!(
                    "❌ {loc}: article not found for relative link `{}` → `{repo}/{}/{}.md`",
                    item.target, item.article.slug, item.article.slug
                ));
                continue;
            };
            let dual = format_dual_link(title, &item.article, &settings);
            updated = replace_span(&updated, item.start, item.end, &dual);
            converted_count += 1;
            lines.push(format!(
                "🔗 {loc}: `{}` → dual link (`{title}`)",
                item.target
            ));
        }

        let dual_matches = find_dual_links(&updated);
        for item in dual_matches.into_iter().rev() {
            checked_dual += 1;
            let loc = location(&md_path, &updated, item.start);
            let key = (item.repo.clone(), item.slug.clone());
            let target_parsed = parse_content_repo_name(&item.repo, &settings);
            if let (Some(lang), Some(parsed)) = (source_lang.as_deref(), target_parsed.as_ref()) {
                if is_forbidden_cross_language_link(lang, &parsed.lang) {
                    cross_lang_count += 1;
                    lines.push(format!(
                        "⚠️ {loc}: English article must not link to Russian article `{}/{}`\n  site: {}",
                        item.repo, item.slug, item.site_url
                    ));
                }
            }
            if let Some(expected) = expected_site_url_from_repo(&item.repo, &item.slug, &settings) {
                if normalize_url_for_compare(&item.site_url) != normalize_url_for_compare(&expected)
                {
                    mismatch_count += 1;
                    lines.push(format!(
                        "⚠️ {loc}: site URL mismatch for `{}/{}`\n  found:    {}\n  expected: {expected}",
                        item.repo, item.slug, item.site_url
                    ));
                }
            }
            let Some(title) = title_index.get(&key) else {
                missing_count += 1;
                lines.push(format!(
                    "❌ {loc}: article not found in content repos: `{}/{}/{}.md`",
                    item.repo, item.slug, item.slug
                ));
                continue;
            };
            if item.title == *title || is_single_word_link_text(&item.title) {
                continue;
            }
            updated = replace_dual_link_title(&updated, &item, title);
            fixed_count += 1;
            lines.push(format!("✏️ {loc}: `{}` → `{title}`", item.title));
        }

        if updated != original {
            if let Err(exc) = std::fs::write(&md_path, updated) {
                lines.push(format!("❌ {}: cannot write ({exc})", md_path.display()));
            }
        }
    }

    lines.push(String::new());
    lines.push(format!(
        "🔎 Relative site links checked: {checked_relative}"
    ));
    lines.push(format!("🔗 Converted to dual links: {converted_count}"));
    lines.push(format!("🔎 Dual links checked: {checked_dual}"));
    lines.push(format!("✏️ Titles fixed: {fixed_count}"));
    lines.push(format!(
        "🔎 Content article YAML checked: {checked_permalink_yaml}"
    ));
    lines.push(format!(
        "📎 Permalinks YAML fixed/added: {permalink_yaml_count}"
    ));
    lines.push(format!("❌ Missing articles: {missing_count}"));
    lines.push(format!("⚠️ Site URL mismatches: {mismatch_count}"));
    lines.push(format!("⚠️ EN→RU cross-language links: {cross_lang_count}"));
    if missing_count == 0
        && mismatch_count == 0
        && cross_lang_count == 0
        && fixed_count == 0
        && converted_count == 0
        && permalink_yaml_count == 0
    {
        lines.push(format!(
            "✅ No link changes needed in {}.",
            folder.display()
        ));
    }
    lines.join("\n")
}

fn collect_md_files(folder: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            collect_md_files(&path, out);
        } else if path.is_file() {
            let name = file_name(&path);
            if name.ends_with(".md") && !name.ends_with(".g.md") {
                out.push(path);
            }
        }
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_string()
}

fn line_col_at(text: &str, offset: usize) -> (usize, usize) {
    let clamped = offset.min(text.len());
    let prefix = &text[..clamped];
    let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let col = match prefix.rfind('\n') {
        Some(index) => clamped - index,
        None => clamped + 1,
    };
    (line, col)
}

fn location(path: &Path, text: &str, offset: usize) -> String {
    let (line, col) = line_col_at(text, offset);
    format!("{}:{line}:{col}", path.display())
}

fn looks_like_asset_target(target: &str) -> bool {
    let path_only = target
        .split('?')
        .next()
        .unwrap_or(target)
        .split('#')
        .next()
        .unwrap_or(target);
    asset_ext_re().is_match(path_only)
}

fn yaml_scalar_value(line: &str) -> String {
    let Some(caps) = yaml_key_re().captures(line) else {
        return String::new();
    };
    let value = caps[2].trim();
    if value.len() >= 2 {
        let bytes = value.as_bytes();
        if (bytes[0] == b'"' && bytes[value.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[value.len() - 1] == b'\'')
        {
            return value[1..value.len() - 1].to_string();
        }
    }
    value.to_string()
}

fn nonempty_str(config: &Value, key: &str) -> Option<String> {
    config
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn dual_link_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"\[(?P<title>[^\]]*)\]\((?P<github>https://github\.com/(?P<user>[^/]+)/(?P<repo>[^/]+)/blob/[^/]+/(?P<slug>[^/]+)/(?P<slug2>[^/]+)\.md)\)\s*\|\s*\[↗️\]\((?P<site>https?://[^)\s]+)\)",
        )
        .expect("dual link regex")
    })
}

fn md_link_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\[(?P<title>[^\]]*)\]\((?P<target>[^)\s]+)\)").expect("md link regex")
    })
}

fn asset_ext_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\.(?:png|jpe?g|gif|svg|webp|avif|ico|md|pdf|zip|mp[34]|webm|mov|css|js)$")
            .expect("asset regex")
    })
}

fn lang_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)^(en|ru)$").expect("lang regex"))
}

fn year_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\d{4}$").expect("year regex"))
}

fn h1_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^#\s+(.+)$").expect("h1 regex"))
}

fn frontmatter_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?s)\A---\r?\n.*?\r?\n---\r?\n?").expect("frontmatter regex"))
}

fn yaml_key_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^([A-Za-z0-9_-]+):\s*(.*)$").expect("yaml key regex"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forbidden_cross_language_link_only_en_to_ru() {
        assert!(is_forbidden_cross_language_link("en", "ru"));
        assert!(!is_forbidden_cross_language_link("ru", "en"));
        assert!(!is_forbidden_cross_language_link("en", "en"));
        assert!(!is_forbidden_cross_language_link("ru", "ru"));
    }

    #[test]
    fn parse_content_repo_name_detects_default_russian_and_english() {
        let settings = SiteLinkSettings::default();
        let ru = parse_content_repo_name("harrix.dev-articles-2021", &settings).unwrap();
        let en = parse_content_repo_name("harrix.dev-articles-2025-en", &settings).unwrap();
        assert_eq!(ru.lang, "ru");
        assert_eq!(en.lang, "en");
        assert!(is_forbidden_cross_language_link(&en.lang, &ru.lang));
    }

    #[test]
    fn parse_content_repo_name_submodule_relpath() {
        let settings = SiteLinkSettings::default();
        let en = parse_content_repo_name("harrix.dev-articles-2021-en", &settings).unwrap();
        let ru = parse_content_repo_name("harrix.dev-articles-2021", &settings).unwrap();
        let games = parse_content_repo_name("harrix.dev-games-en", &settings).unwrap();
        assert_eq!(en.submodule_relpath(&settings), "content/en/articles/2021");
        assert_eq!(ru.submodule_relpath(&settings), "content/ru/articles/2021");
        assert_eq!(games.submodule_relpath(&settings), "content/en/games");
        assert_eq!(
            github_https_url_for_repo("harrix.dev-articles-2021-en", &settings),
            "https://github.com/Harrix/harrix.dev-articles-2021-en"
        );
    }

    #[test]
    fn parse_site_url_or_path_detects_russian_section() {
        let settings = SiteLinkSettings::default();
        let article = parse_site_url_or_path("/ru/articles/2021/install-git/", &settings).unwrap();
        assert_eq!(article.lang, "ru");
        assert!(is_forbidden_cross_language_link("en", &article.lang));
    }

    #[test]
    fn fix_article_link_titles_on_temp_fixture() {
        let root = std::env::temp_dir().join(format!("hsk-site-links-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let content = root.join("content");
        let notes = root.join("notes");
        let article = content.join("harrix.dev-games").join("dashes");
        std::fs::create_dir_all(&article).unwrap();
        std::fs::create_dir_all(&notes).unwrap();
        std::fs::write(article.join("dashes.md"), "# Play Dashes\n").unwrap();
        std::fs::write(notes.join("note.md"), "See [here](/games/dashes/).\n").unwrap();
        let config = serde_json::json!({
            "paths_sites": [{"input": content.to_string_lossy()}],
            "site_name": "harrix.dev",
            "site_default_language": "ru",
            "github_user": "Harrix"
        });
        let report = fix_article_link_titles(&notes, &config);
        let updated = std::fs::read_to_string(notes.join("note.md")).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert!(report.contains("Converted to dual links: 1"), "{report}");
        assert!(updated.contains("Play Dashes"), "{updated}");
        assert!(updated.contains("↗️"), "{updated}");
    }
}
