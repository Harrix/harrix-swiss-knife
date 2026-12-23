//! Git dirty-repo operations matching Python `git_dirty_ops` / suggestions / diff text.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use rusqlite::Connection;
use serde_json::Value;

use crate::soft_calendar::CivilDate;

const SCAN_WORKERS: usize = 8;
const GIT_PATH_CHUNK: usize = 40;
const HISTORY_LIMIT: usize = 100;

static VISIBILITY: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
static UNPUSHED: OnceLock<Mutex<HashMap<String, i32>>> = OnceLock::new();
static DAY_CACHE: OnceLock<Mutex<HashMap<String, RepoDayCache>>> = OnceLock::new();

#[derive(Clone, Debug)]
pub struct ChangedFile {
    pub path: String,
    pub status: String,
}

#[derive(Clone, Debug, Default)]
pub struct DayCounts {
    pub total: i32,
    pub public: i32,
    pub private: i32,
    pub local: i32,
    pub other: i32,
}

#[derive(Clone, Debug, Default)]
pub struct CommitDaySummary {
    pub today: DayCounts,
    pub yesterday: DayCounts,
}

#[derive(Clone, Debug)]
pub struct RepoStatus {
    pub path: PathBuf,
    pub files: Vec<ChangedFile>,
    pub unpushed: i32,
    pub access_kind: String,
    pub remote_url: String,
    pub github_slug: String,
}

impl RepoStatus {
    pub fn name(&self) -> String {
        self.path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.path.display().to_string())
    }

    pub fn needs_attention(&self) -> bool {
        !self.files.is_empty() || self.unpushed > 0
    }

    pub fn is_local(&self) -> bool {
        self.access_kind == "local"
    }

    pub fn list_label(&self) -> String {
        let mut parts = Vec::new();
        if !self.files.is_empty() {
            parts.push(self.files.len().to_string());
        }
        if self.unpushed > 0 {
            parts.push(format!("↑{}", self.unpushed));
        }
        if parts.is_empty() {
            self.name()
        } else {
            format!("{}  ({})", self.name(), parts.join(", "))
        }
    }

    pub fn tooltip(&self) -> String {
        let path = self.path.display().to_string();
        let detail = match self.access_kind.as_str() {
            "local" => "Local repository, no remote".to_string(),
            "public" => format!("Public GitHub repository {}", self.github_slug),
            "private" => format!("Private GitHub repository {}", self.github_slug),
            _ if !self.github_slug.is_empty() => format!("GitHub repository {}", self.github_slug),
            _ => format!("Remote: {}", self.remote_url),
        };
        format!("{path}\n{detail}")
    }
}

#[derive(Clone, Debug)]
pub struct FoundRepo {
    pub path: PathBuf,
    pub status: Option<RepoStatus>,
}

#[derive(Clone, Debug)]
pub struct HistoryEntry {
    pub subject: String,
    pub paths: HashSet<String>,
}

#[derive(Clone, Debug)]
struct RepoDayCache {
    bucket: String,
    counts: HashMap<CivilDateKey, i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CivilDateKey {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl From<CivilDate> for CivilDateKey {
    fn from(date: CivilDate) -> Self {
        Self {
            year: date.year,
            month: date.month,
            day: date.day,
        }
    }
}

impl CivilDateKey {
    pub fn to_civil(self) -> CivilDate {
        CivilDate::new(self.year, self.month, self.day)
    }

    fn format(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

pub fn configured_roots(project_root: &Path) -> Vec<PathBuf> {
    let Some(config) = crate::config::load_app_config(project_root) else {
        return Vec::new();
    };
    let Some(raw) = config.get("paths_git_roots").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut roots = Vec::new();
    let mut seen = HashSet::new();
    for item in raw {
        let text = item.as_str().unwrap_or("").trim();
        if text.is_empty() {
            continue;
        }
        let path = PathBuf::from(text);
        let resolved = path.canonicalize().unwrap_or(path);
        let key = resolved.to_string_lossy().to_lowercase();
        if seen.insert(key) {
            roots.push(resolved);
        }
    }
    roots
}

pub fn snippets_db(project_root: &Path) -> Option<PathBuf> {
    crate::config::load_app_config(project_root).and_then(|config| {
        config
            .get("sqlite_snippets")
            .and_then(Value::as_str)
            .map(PathBuf::from)
    })
}

pub fn unique_repos(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut repos = Vec::new();
    let mut seen = HashSet::new();
    for root in roots {
        if !root.is_dir() {
            continue;
        }
        for repo in find_git_repos(root) {
            let resolved = repo.canonicalize().unwrap_or(repo);
            let key = resolved.to_string_lossy().to_lowercase();
            if seen.insert(key) {
                repos.push(resolved);
            }
        }
    }
    repos.sort_by(|a, b| {
        a.to_string_lossy()
            .to_lowercase()
            .cmp(&b.to_string_lossy().to_lowercase())
    });
    repos
}

pub fn scan_all(project_root: &Path) -> Vec<RepoStatus> {
    let roots = configured_roots(project_root);
    let repos = unique_repos(&roots);
    let statuses = map_parallel(&repos, |repo| build_status(repo, true, false, project_root));
    order_statuses(statuses, None)
}

pub fn refresh_known(
    project_root: &Path,
    repos: &[PathBuf],
    prefer: Option<&Path>,
) -> Vec<RepoStatus> {
    let statuses = map_parallel(repos, |repo| build_status(repo, false, true, project_root));
    order_statuses(statuses, prefer)
}

pub fn check_one(project_root: &Path, repo: &Path) -> RepoStatus {
    invalidate_unpushed(Some(repo));
    build_status(repo, true, true, project_root)
}

pub fn order_statuses(mut statuses: Vec<RepoStatus>, prefer: Option<&Path>) -> Vec<RepoStatus> {
    let prefer_key = prefer.map(path_key);
    let mut attention = Vec::new();
    let mut clean = Vec::new();
    for status in statuses.drain(..) {
        if status.needs_attention() {
            attention.push(status);
        } else {
            clean.push(status);
        }
    }
    if let Some(key) = prefer_key {
        if let Some(index) = attention.iter().position(|row| path_key(&row.path) == key) {
            let row = attention.remove(index);
            attention.insert(0, row);
        }
    }
    clean.sort_by(|a, b| a.name().to_lowercase().cmp(&b.name().to_lowercase()));
    attention.extend(clean);
    attention
}

pub fn status_line(statuses: &[RepoStatus]) -> String {
    let count = statuses.len();
    if count == 0 {
        return "No repositories found under paths_git_roots.".into();
    }
    let dirty = statuses.iter().filter(|row| !row.files.is_empty()).count();
    let push = statuses.iter().filter(|row| row.unpushed > 0).count();
    let attention = statuses.iter().filter(|row| row.needs_attention()).count();
    if attention == 0 {
        let noun = if count == 1 {
            "repository"
        } else {
            "repositories"
        };
        return format!("No commit or push needed · {count} {noun} listed.");
    }
    let mut parts = Vec::new();
    if dirty > 0 {
        parts.push(format!("{dirty} with uncommitted changes"));
    }
    if push > 0 {
        parts.push(format!("{push} with unpushed commits"));
    }
    format!("{} · {count} listed.", parts.join(", "))
}

pub fn day_summary(project_root: &Path) -> CommitDaySummary {
    let repos = unique_repos(&configured_roots(project_root));
    let today = CivilDate::today();
    let yesterday = today.add_days(-1);
    let mut today_counts = DayCounts::default();
    let mut yesterday_counts = DayCounts::default();
    let rows = map_parallel(&repos, |repo| {
        let (today_n, yesterday_n) = commits_on_recent_days(repo, yesterday, today);
        if today_n == 0 && yesterday_n == 0 {
            None
        } else {
            Some((today_n, yesterday_n, visibility_bucket(repo, project_root)))
        }
    });
    for row in rows.into_iter().flatten() {
        add_bucket(&mut today_counts, &row.2, row.0);
        add_bucket(&mut yesterday_counts, &row.2, row.1);
    }
    today_counts.total =
        today_counts.public + today_counts.private + today_counts.local + today_counts.other;
    yesterday_counts.total = yesterday_counts.public
        + yesterday_counts.private
        + yesterday_counts.local
        + yesterday_counts.other;
    CommitDaySummary {
        today: today_counts,
        yesterday: yesterday_counts,
    }
}

pub fn commit_selected(repo: &Path, paths: &[String], subject: &str) -> Result<String, String> {
    let cleaned: Vec<String> = paths
        .iter()
        .map(|path| path.replace('\\', "/").trim().to_string())
        .filter(|path| !path.is_empty())
        .collect();
    let subject = subject.split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.is_empty() {
        return Err("No files selected".into());
    }
    if subject.is_empty() {
        return Err("Empty commit message".into());
    }
    for chunk in cleaned.chunks(GIT_PATH_CHUNK) {
        let mut args = vec!["add".to_string(), "--".to_string()];
        args.extend(chunk.iter().cloned());
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = git_run(repo, &refs);
        if !out.ok {
            return Err(first_error(&out, "git add failed"));
        }
    }
    let out = git_run(repo, &["commit", "-m", &subject]);
    if !out.ok {
        return Err(first_error(&out, "git commit failed"));
    }
    invalidate_unpushed(Some(repo));
    Ok(subject)
}

pub fn push_branch(repo: &Path) -> Result<String, String> {
    if origin_url(repo).is_empty() {
        return Err("No remote".into());
    }
    let upstream = git_run(
        repo,
        &[
            "rev-parse",
            "--abbrev-ref",
            "--symbolic-full-name",
            "@{upstream}",
        ],
    );
    let out = if upstream.ok && !upstream.stdout.trim().is_empty() {
        git_run(repo, &["push"])
    } else {
        git_run(repo, &["push", "-u", "origin", "HEAD"])
    };
    if !out.ok {
        return Err(last_line(&out).unwrap_or_else(|| "git push failed".into()));
    }
    invalidate_unpushed(Some(repo));
    Ok(last_line(&out).unwrap_or_else(|| "Pushed".into()))
}

pub fn discard_paths(repo: &Path, paths: &[String]) -> Result<String, String> {
    let cleaned: Vec<String> = paths
        .iter()
        .map(|path| path.replace('\\', "/").trim().to_string())
        .filter(|path| !path.is_empty())
        .collect();
    if cleaned.is_empty() {
        return Err("No files selected".into());
    }
    let status_map: HashMap<String, String> = list_changed(repo)
        .into_iter()
        .map(|file| (file.path, file.status))
        .collect();
    let mut tracked = Vec::new();
    let mut untracked = Vec::new();
    for path in cleaned {
        let status = status_map.get(&path).cloned().unwrap_or_default();
        if is_untracked(&status) {
            untracked.push(path);
        } else {
            tracked.push(path);
        }
    }
    let mut discarded = 0usize;
    for chunk in tracked.chunks(GIT_PATH_CHUNK) {
        let mut args = vec![
            "restore".into(),
            "--source=HEAD".into(),
            "--staged".into(),
            "--worktree".into(),
            "--".into(),
        ];
        args.extend(chunk.iter().cloned());
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        if git_run(repo, &refs).ok {
            discarded += chunk.len();
            continue;
        }
        for path in chunk {
            let restore = git_run(
                repo,
                &[
                    "restore",
                    "--source=HEAD",
                    "--staged",
                    "--worktree",
                    "--",
                    path,
                ],
            );
            if restore.ok {
                discarded += 1;
                continue;
            }
            let reset = git_run(repo, &["reset", "--", path]);
            if !reset.ok {
                return Err(first_error(&reset, &format!("git reset failed: {path}")));
            }
            let clean = git_run(repo, &["clean", "-fd", "--", path]);
            if !clean.ok {
                return Err(first_error(&clean, &format!("git clean failed: {path}")));
            }
            discarded += 1;
        }
    }
    for chunk in untracked.chunks(GIT_PATH_CHUNK) {
        let mut args = vec!["clean".into(), "-fd".into(), "--".into()];
        args.extend(chunk.iter().cloned());
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let clean = git_run(repo, &refs);
        if !clean.ok {
            return Err(first_error(&clean, "git clean failed"));
        }
        discarded += chunk.len();
    }
    invalidate_unpushed(Some(repo));
    let noun = if discarded == 1 { "path" } else { "paths" };
    Ok(format!("Discarded {discarded} {noun}"))
}

pub fn diff_text(repo: &Path, relative: &str, status: &str) -> String {
    let path = relative.replace('\\', "/");
    let index = status.chars().next().unwrap_or(' ');
    let work = status.chars().nth(1).unwrap_or(' ');
    if index == '?' || work == '?' {
        return untracked_preview(repo, &path);
    }
    let mut chunks = Vec::new();
    let staged = git_run(repo, &["diff", "--cached", "--", &path]);
    if staged.ok && !staged.stdout.trim().is_empty() {
        chunks.push(staged.stdout.trim_end().to_string());
    }
    let unstaged = git_run(repo, &["diff", "--", &path]);
    if unstaged.ok && !unstaged.stdout.trim().is_empty() {
        chunks.push(unstaged.stdout.trim_end().to_string());
    }
    if !chunks.is_empty() {
        return format!("{}\n", chunks.join("\n\n"));
    }
    let show = git_run(repo, &["diff", "HEAD", "--", &path]);
    if show.ok && !show.stdout.trim().is_empty() {
        return show.stdout;
    }
    format!("(No textual diff for `{path}`.)\n")
}

pub fn diff_line_kind(line: &str) -> &'static str {
    const META: &[&str] = &[
        "diff ",
        "index ",
        "+++",
        "---",
        "Binary ",
        "new file",
        "deleted file",
        "rename ",
    ];
    if META.iter().any(|prefix| line.starts_with(prefix)) {
        "meta"
    } else if line.starts_with('+') {
        "add"
    } else if line.starts_with('-') {
        "delete"
    } else if line.starts_with("@@") {
        "hunk"
    } else {
        "context"
    }
}

pub fn load_history(repo: &Path) -> Vec<HistoryEntry> {
    let limit = format!("-n{HISTORY_LIMIT}");
    let out = git_run(
        repo,
        &["log", &limit, "--name-only", "--pretty=format:%x1e%s"],
    );
    if !out.ok || out.stdout.is_empty() {
        return Vec::new();
    }
    parse_history(&out.stdout)
}

pub fn load_quick_paste(db: Option<&Path>) -> Vec<String> {
    let Some(path) = db else {
        return Vec::new();
    };
    if !path.is_file() {
        return Vec::new();
    }
    let Ok(conn) = Connection::open(path) else {
        return Vec::new();
    };
    let Ok(mut stmt) =
        conn.prepare("SELECT value FROM items WHERE zone = 'phrase' ORDER BY sort_index, _id")
    else {
        return Vec::new();
    };
    let rows = stmt.query_map([], |row| row.get::<_, String>(0));
    match rows {
        Ok(iter) => iter
            .filter_map(Result::ok)
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .collect(),
        Err(_) => Vec::new(),
    }
}

pub fn rank_suggestions(
    selected: &HashSet<String>,
    history: &[HistoryEntry],
    quick_paste: &[String],
) -> Vec<String> {
    let selected: HashSet<String> = selected
        .iter()
        .map(|path| path.replace('\\', "/"))
        .filter(|path| !path.trim().is_empty())
        .collect();
    let names = filenames_for_match(&selected);
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    {
        let mut add = |subject: &str| {
            let text = canonical_subject(subject.trim());
            if text.is_empty() || !seen.insert(text.clone()) {
                return;
            }
            result.push(text);
        };
        if !selected.is_empty() {
            for entry in history {
                if entry.paths == selected {
                    add(&entry.subject);
                }
            }
            for entry in history {
                if entry.paths.is_empty() || entry.paths == selected {
                    continue;
                }
                if selected.is_subset(&entry.paths) || entry.paths.is_subset(&selected) {
                    add(&entry.subject);
                }
            }
            for entry in history {
                if !filenames_for_match(&entry.paths).is_disjoint(&names) {
                    add(&entry.subject);
                }
            }
            for entry in history {
                if mentions(&entry.subject, &names) {
                    add(&entry.subject);
                }
            }
            for phrase in quick_paste {
                if mentions(phrase, &names) {
                    add(phrase);
                }
            }
        }
    }
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut first: HashMap<String, usize> = HashMap::new();
    for (index, entry) in history.iter().enumerate() {
        let subject = entry.subject.trim();
        if subject.is_empty() {
            continue;
        }
        *counts.entry(subject.to_string()).or_insert(0) += 1;
        first.entry(subject.to_string()).or_insert(index);
    }
    let mut frequent: Vec<String> = first
        .keys()
        .filter(|subject| !seen.contains(&canonical_subject(subject)))
        .cloned()
        .collect();
    frequent.sort_by(|a, b| counts[b].cmp(&counts[a]).then(first[a].cmp(&first[b])));
    for subject in frequent {
        let text = canonical_subject(subject.trim());
        if !text.is_empty() && seen.insert(text.clone()) {
            result.push(text);
        }
    }
    for phrase in quick_paste {
        let text = canonical_subject(phrase.trim());
        if !text.is_empty() && seen.insert(text.clone()) {
            result.push(text);
        }
    }
    result
}

pub fn filter_suggestions(subjects: &[String], query: &str) -> Vec<(String, bool)> {
    let needle = query.trim();
    if needle.is_empty() {
        return subjects
            .iter()
            .map(|subject| (subject.clone(), true))
            .collect();
    }
    let fold = needle.to_lowercase();
    let swapped = harrix_rslib::text::swap_keyboard_layout(needle).to_lowercase();
    let mut matched = Vec::new();
    let mut dimmed = Vec::new();
    for subject in subjects {
        let hay = subject.to_lowercase();
        if hay.contains(&fold) || hay.contains(&swapped) {
            matched.push((subject.clone(), true));
        } else {
            dimmed.push((subject.clone(), false));
        }
    }
    matched.extend(dimmed);
    matched
}

pub fn open_github_desktop(repo: &Path) -> Result<String, String> {
    if !repo.is_dir() {
        return Err(format!("Folder not found: {}", repo.display()));
    }
    let path_arg = repo.to_string_lossy().to_string();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let bat = PathBuf::from(&local)
            .join("GitHubDesktop")
            .join("bin")
            .join("github.bat");
        let exe = PathBuf::from(&local)
            .join("GitHubDesktop")
            .join("GitHubDesktop.exe");
        if bat.is_file() {
            spawn_detached(&["cmd", "/c", &bat.to_string_lossy(), &path_arg], repo);
            return Ok(bat.display().to_string());
        }
        if exe.is_file() {
            spawn_detached(&[&exe.to_string_lossy(), &path_arg], repo);
            return Ok(exe.display().to_string());
        }
    }
    if let Ok(github) = which("github") {
        spawn_detached(&[&github, &path_arg], repo);
        return Ok(github);
    }
    Err("GitHub Desktop not found (install it or add `github` to PATH)".into())
}

pub fn add_git_root(project_root: &Path, folder: &Path) -> (bool, String, Vec<FoundRepo>) {
    let resolved = folder
        .canonicalize()
        .unwrap_or_else(|_| folder.to_path_buf());
    if !resolved.is_dir() {
        return (
            false,
            format!("Folder not found: {}", resolved.display()),
            Vec::new(),
        );
    }
    let config_path = project_root.join("config").join("config.json");
    let mut items: Vec<String> = configured_roots(project_root)
        .into_iter()
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .collect();
    let posix = resolved.to_string_lossy().replace('\\', "/");
    let already = items
        .iter()
        .any(|item| path_key(Path::new(item)) == path_key(&resolved));
    if !already {
        items.push(posix.clone());
        let _ = harrix_rslib::dev::config_update_value(
            "paths_git_roots",
            serde_json::json!(items),
            &config_path,
            false,
        );
    }
    let found = find_git_repos(&resolved)
        .into_iter()
        .map(|path| {
            let status = build_status(&path, true, false, project_root);
            let attention = status.needs_attention().then_some(status);
            FoundRepo {
                path,
                status: attention,
            }
        })
        .collect();
    let message = if already {
        "Already in `paths_git_roots`".into()
    } else {
        posix
    };
    (!already, message, found)
}

pub fn splitter_sizes(project_root: &Path) -> [f32; 3] {
    let path = project_root.join("config").join("config.json");
    let loaded = harrix_rslib::dev::config_load(&path, true, false).unwrap_or(Value::Null);
    let raw = loaded
        .get("git_dirty_repos_commit_splitter_sizes_v3")
        .and_then(Value::as_array);
    let mut sizes = [240., 500., 800.];
    if let Some(values) = raw {
        for (index, value) in values.iter().take(3).enumerate() {
            if let Some(number) = value.as_f64() {
                if number > 80.0 {
                    sizes[index] = number as f32;
                }
            }
        }
    }
    sizes
}

pub fn save_all_clean(project_root: &Path, all_clean: bool) {
    let path = project_root.join("config").join("config.json");
    let temp = project_root.join("config").join("config-temp.json");
    if !temp.is_file() {
        let _ = std::fs::write(&temp, "{}\n");
    }
    let _ = harrix_rslib::dev::config_update_value(
        "maintenance_checklist_git_repos_all_clean",
        Value::Bool(all_clean),
        &path,
        true,
    );
}

pub fn ensure_day_cache(project_root: &Path, force: bool) {
    let repos = unique_repos(&configured_roots(project_root));
    let _ = map_parallel(&repos, |repo| {
        load_day_cache(repo, force, project_root);
    });
}

pub fn commits_by_day(
    project_root: &Path,
    scope: &str,
    start: CivilDateKey,
    end: CivilDateKey,
) -> HashMap<CivilDateKey, i32> {
    ensure_day_cache(project_root, false);
    let mut counts = HashMap::new();
    let cache = DAY_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let guard = cache.lock().unwrap();
    for root_repo in unique_repos(&configured_roots(project_root)) {
        let key = path_key(&root_repo);
        let Some(entry) = guard.get(&key) else {
            continue;
        };
        if !scope_includes(scope, &entry.bucket) {
            continue;
        }
        for (day, value) in &entry.counts {
            if *day < start || *day > end {
                continue;
            }
            *counts.entry(*day).or_insert(0) += *value;
        }
    }
    counts
}

pub fn commit_years(project_root: &Path, scope: &str) -> Vec<i32> {
    ensure_day_cache(project_root, false);
    let mut years = HashSet::new();
    let cache = DAY_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let guard = cache.lock().unwrap();
    for repo in unique_repos(&configured_roots(project_root)) {
        let Some(entry) = guard.get(&path_key(&repo)) else {
            continue;
        };
        if !scope_includes(scope, &entry.bucket) {
            continue;
        }
        years.extend(entry.counts.keys().map(|day| day.year));
    }
    let mut years: Vec<i32> = years.into_iter().collect();
    years.sort_by(|a, b| b.cmp(a));
    years
}

pub fn file_glyph(status: &str) -> (&'static str, &'static str) {
    let code = porcelain_code(status);
    match code {
        '?' => ("plus", "Untracked"),
        'A' => ("plus", "Added"),
        'D' => ("minus", "Deleted"),
        _ => ("mod", "Modified"),
    }
}

fn build_status(
    repo: &Path,
    resolve_visibility: bool,
    fresh_unpushed: bool,
    project_root: &Path,
) -> RepoStatus {
    let repo = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let files = list_changed(&repo);
    let mut access = read_access(&repo);
    let unpushed = if access.kind == "local" {
        0
    } else {
        unpushed_count(&repo, fresh_unpushed)
    };
    if access.kind == "remote" && !access.slug.is_empty() && resolve_visibility {
        if let Some((owner, name)) = access.slug.split_once('/') {
            let visibility = github_visibility(owner, name, project_root);
            access = access_from_remote(&access.remote, Some(&visibility));
        }
    }
    RepoStatus {
        path: repo,
        files,
        unpushed,
        access_kind: access.kind,
        remote_url: access.remote,
        github_slug: access.slug,
    }
}

struct Access {
    kind: String,
    remote: String,
    slug: String,
}

fn read_access(repo: &Path) -> Access {
    let remote = origin_url(repo);
    let slug = parse_slug(&remote).unwrap_or_default();
    let visibility = if slug.is_empty() {
        None
    } else {
        VISIBILITY
            .get_or_init(|| Mutex::new(HashMap::new()))
            .lock()
            .unwrap()
            .get(&slug.to_lowercase())
            .cloned()
    };
    access_from_remote(&remote, visibility.as_deref())
}

fn access_from_remote(remote: &str, visibility: Option<&str>) -> Access {
    let text = remote.trim().to_string();
    if text.is_empty() {
        return Access {
            kind: "local".into(),
            remote: String::new(),
            slug: String::new(),
        };
    }
    let slug = parse_slug(&text).unwrap_or_default();
    let kind = match visibility {
        Some("public") => "public",
        Some("private") => "private",
        _ => "remote",
    };
    Access {
        kind: kind.into(),
        remote: text,
        slug,
    }
}

fn list_changed(repo: &Path) -> Vec<ChangedFile> {
    let out = git_run(
        repo,
        &["-c", "core.quotepath=false", "status", "--porcelain"],
    );
    if !out.ok || out.stdout.trim().is_empty() {
        return Vec::new();
    }
    parse_porcelain(&out.stdout)
}

fn parse_porcelain(porcelain: &str) -> Vec<ChangedFile> {
    let mut files = Vec::new();
    for raw in porcelain.lines() {
        if raw.len() < 4 {
            continue;
        }
        let status = raw[..2].to_string();
        let rest = &raw[3..];
        let path = if let Some((_, renamed)) = rest.split_once(" -> ") {
            renamed.trim()
        } else {
            rest.trim()
        };
        let path = decode_git_path(path);
        if !path.is_empty() {
            files.push(ChangedFile { path, status });
        }
    }
    files
}

fn decode_git_path(path: &str) -> String {
    let mut text = path.trim().to_string();
    if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
        text = text[1..text.len() - 1].to_string();
    }
    if text.contains('\\') {
        text = unescape_c_quoted(&text);
    }
    text.replace('\\', "/")
}

fn unescape_c_quoted(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut raw = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'\\' || index + 1 >= bytes.len() {
            raw.push(bytes[index]);
            index += 1;
            continue;
        }
        let next = bytes[index + 1];
        if (b'0'..=b'7').contains(&next) {
            let mut value = 0u8;
            let mut consumed = 0;
            while consumed < 3 && index + 1 + consumed < bytes.len() {
                let digit = bytes[index + 1 + consumed];
                if !(b'0'..=b'7').contains(&digit) {
                    break;
                }
                value = value * 8 + (digit - b'0');
                consumed += 1;
            }
            raw.push(value);
            index += 1 + consumed;
            continue;
        }
        raw.push(match next {
            b'n' => b'\n',
            b't' => b'\t',
            b'r' => b'\r',
            other => other,
        });
        index += 2;
    }
    String::from_utf8_lossy(&raw).into_owned()
}

fn unpushed_count(repo: &Path, fresh: bool) -> i32 {
    let key = path_key(repo);
    if !fresh {
        if let Some(count) = UNPUSHED
            .get_or_init(|| Mutex::new(HashMap::new()))
            .lock()
            .unwrap()
            .get(&key)
            .copied()
        {
            return count;
        }
    }
    let remotes = git_run(repo, &["remote"]);
    let count = if !remotes.ok || remotes.stdout.trim().is_empty() {
        0
    } else {
        let listed = git_run(repo, &["rev-list", "--count", "HEAD", "--not", "--remotes"]);
        listed.stdout.trim().parse::<i32>().unwrap_or(0).max(0)
    };
    UNPUSHED
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap()
        .insert(key, count);
    count
}

fn invalidate_unpushed(repo: Option<&Path>) {
    let mut guard = UNPUSHED
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap();
    if let Some(repo) = repo {
        guard.remove(&path_key(repo));
    } else {
        guard.clear();
    }
}

fn origin_url(repo: &Path) -> String {
    let origin = git_run(repo, &["remote", "get-url", "origin"]);
    if origin.ok && !origin.stdout.trim().is_empty() {
        return origin.stdout.trim().to_string();
    }
    let names = git_run(repo, &["remote"]);
    if !names.ok {
        return String::new();
    }
    for name in names.stdout.lines() {
        let remote = name.trim();
        if remote.is_empty() {
            continue;
        }
        let url = git_run(repo, &["remote", "get-url", remote]);
        if url.ok && !url.stdout.trim().is_empty() {
            return url.stdout.trim().to_string();
        }
    }
    String::new()
}

fn parse_slug(remote: &str) -> Option<String> {
    let text = remote.trim();
    let rest = text
        .strip_prefix("https://github.com/")
        .or_else(|| text.strip_prefix("https://www.github.com/"))
        .or_else(|| text.strip_prefix("git@github.com:"))
        .or_else(|| text.strip_prefix("ssh://git@github.com/"))?;
    let rest = rest.trim_end_matches('/').trim_end_matches(".git");
    let (owner, repo) = rest.split_once('/')?;
    if owner.is_empty() || repo.is_empty() || repo.contains('/') {
        return None;
    }
    Some(format!("{owner}/{repo}"))
}

fn github_visibility(owner: &str, repo: &str, project_root: &Path) -> String {
    let key = format!("{owner}/{repo}").to_lowercase();
    if let Some(cached) = VISIBILITY
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap()
        .get(&key)
        .cloned()
    {
        return cached;
    }
    let token = github_token(project_root);
    let mut visibility = fetch_visibility(owner, repo, token.as_deref());
    if matches!(visibility.as_str(), "unauthorized") {
        visibility = fetch_visibility(owner, repo, None);
    }
    if visibility == "unauthorized" {
        visibility = "unknown".into();
    }
    VISIBILITY
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap()
        .insert(key, visibility.clone());
    visibility
}

fn fetch_visibility(owner: &str, repo: &str, token: Option<&str>) -> String {
    let url = format!("https://api.github.com/repos/{owner}/{repo}");
    let mut request = ureq::get(&url)
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", "harrix-swiss-knife")
        .config()
        .timeout_global(Some(Duration::from_secs(8)))
        .build();
    if let Some(token) = token {
        request = request.header("Authorization", &format!("Bearer {token}"));
    }
    match request.call() {
        Ok(mut response) => {
            let status = response.status().as_u16();
            let body = response.body_mut().read_to_string().unwrap_or_default();
            visibility_from_payload(status, &body)
        }
        Err(ureq::Error::StatusCode(404)) => "private".into(),
        Err(ureq::Error::StatusCode(401 | 403)) => "unauthorized".into(),
        Err(_) => "unknown".into(),
    }
}

fn visibility_from_payload(status: u16, body: &str) -> String {
    if status == 404 {
        return "private".into();
    }
    if status != 200 {
        return "unknown".into();
    }
    let Ok(value) = serde_json::from_str::<Value>(body) else {
        return "unknown".into();
    };
    let visibility = value
        .get("visibility")
        .and_then(Value::as_str)
        .unwrap_or("");
    let private = value.get("private").and_then(Value::as_bool);
    if visibility == "public" || private == Some(false) {
        "public".into()
    } else if matches!(visibility, "private" | "internal") || private == Some(true) {
        "private".into()
    } else {
        "unknown".into()
    }
}

fn github_token(project_root: &Path) -> Option<String> {
    if let Ok(token) = std::env::var("GITHUB_TOKEN") {
        let token = normalize_token(&token);
        if !token.is_empty() {
            return Some(token);
        }
    }
    if let Some(config) = crate::config::load_app_config(project_root) {
        if let Some(token) = config.get("github_token").and_then(Value::as_str) {
            let token = normalize_token(token);
            if !token.is_empty() {
                return Some(token);
            }
        }
    }
    let path = project_root.join("api-keys").join("github-token.txt");
    let text = std::fs::read_to_string(path).ok()?;
    let token = normalize_token(text.lines().next().unwrap_or(""));
    if token.is_empty() {
        None
    } else {
        Some(token)
    }
}

fn normalize_token(raw: &str) -> String {
    let token = raw.trim();
    if token.is_empty() || token.starts_with("paste-your-") || token.starts_with("snippet:") {
        String::new()
    } else {
        token.to_string()
    }
}

fn visibility_bucket(repo: &Path, project_root: &Path) -> String {
    let mut access = read_access(repo);
    if access.kind == "remote" && !access.slug.is_empty() {
        if let Some((owner, name)) = access.slug.split_once('/') {
            let visibility = github_visibility(owner, name, project_root);
            access = access_from_remote(&access.remote, Some(&visibility));
        }
    }
    if matches!(access.kind.as_str(), "public" | "private" | "local") {
        access.kind
    } else {
        "other".into()
    }
}

fn commits_on_recent_days(repo: &Path, yesterday: CivilDate, today: CivilDate) -> (i32, i32) {
    let since = format!("{}T00:00:00", yesterday.format());
    let until = format!("{}T00:00:00", today.add_days(1).format());
    let out = git_run(
        repo,
        &[
            "log",
            "--branches",
            &format!("--since={since}"),
            &format!("--until={until}"),
            "--pretty=format:%cI",
        ],
    );
    if !out.ok {
        return (0, 0);
    }
    let mut today_count = 0;
    let mut yesterday_count = 0;
    for line in out.stdout.lines() {
        let Some(day) = local_date_from_iso(line) else {
            continue;
        };
        if day == CivilDateKey::from(today) {
            today_count += 1;
        } else if day == CivilDateKey::from(yesterday) {
            yesterday_count += 1;
        }
    }
    (today_count, yesterday_count)
}

fn load_day_cache(repo: &Path, force: bool, project_root: &Path) -> RepoDayCache {
    let key = path_key(repo);
    if !force {
        if let Some(cached) = DAY_CACHE
            .get_or_init(|| Mutex::new(HashMap::new()))
            .lock()
            .unwrap()
            .get(&key)
            .cloned()
        {
            return cached;
        }
    }
    let bucket = visibility_bucket(repo, project_root);
    let mut counts = HashMap::new();
    let out = git_run(repo, &["log", "--branches", "--pretty=format:%cI"]);
    if out.ok {
        for line in out.stdout.lines() {
            if let Some(day) = local_date_from_iso(line) {
                *counts.entry(day).or_insert(0) += 1;
            }
        }
    }
    let entry = RepoDayCache { bucket, counts };
    DAY_CACHE
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap()
        .insert(key, entry.clone());
    entry
}

fn local_date_from_iso(text: &str) -> Option<CivilDateKey> {
    let raw = text.trim();
    if raw.len() < 10 {
        return None;
    }
    let date = CivilDate::parse(&raw[..10])?;
    // `%cI` is already the committer local offset; Python converts to the machine zone.
    // When the stamp has an offset, shift by the difference from the current local offset.
    let offset = parse_offset_minutes(raw);
    let Some(stamp_offset) = offset else {
        return Some(CivilDateKey::from(date));
    };
    let local = local_offset_minutes();
    let stamp_minutes = civil_minutes(date, &raw[11..])?;
    let local_minutes = stamp_minutes + i64::from(local - stamp_offset);
    let day_delta = (local_minutes.div_euclid(24 * 60) - i64::from(days_from_civil(date))) as i32;
    Some(CivilDateKey::from(date.add_days(day_delta)))
}

fn civil_minutes(date: CivilDate, time: &str) -> Option<i64> {
    let hour: i64 = time.get(0..2)?.parse().ok()?;
    let minute: i64 = time.get(3..5)?.parse().ok()?;
    Some(days_from_civil(date) as i64 * 24 * 60 + hour * 60 + minute)
}

fn parse_offset_minutes(raw: &str) -> Option<i32> {
    if raw.ends_with('Z') {
        return Some(0);
    }
    let sign_at = raw.rfind(['+', '-']).filter(|index| *index >= 19)?;
    let sign = if raw.as_bytes()[sign_at] == b'-' {
        -1
    } else {
        1
    };
    let rest = &raw[sign_at + 1..];
    let hour: i32 = rest.get(0..2)?.parse().ok()?;
    let minute: i32 = rest.get(3..5).unwrap_or("00").parse().ok()?;
    Some(sign * (hour * 60 + minute))
}

fn local_offset_minutes() -> i32 {
    #[cfg(windows)]
    {
        #[repr(C)]
        struct SystemTime {
            year: u16,
            month: u16,
            day_of_week: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            milliseconds: u16,
        }
        extern "system" {
            fn GetLocalTime(time: *mut SystemTime);
            fn GetSystemTime(time: *mut SystemTime);
        }
        let mut local = SystemTime {
            year: 0,
            month: 0,
            day_of_week: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            milliseconds: 0,
        };
        let mut utc = SystemTime {
            year: 0,
            month: 0,
            day_of_week: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            milliseconds: 0,
        };
        unsafe {
            GetLocalTime(&mut local);
            GetSystemTime(&mut utc);
        }
        let local_min = days_from_civil(CivilDate::new(
            local.year as i32,
            local.month as u32,
            local.day as u32,
        )) as i64
            * 24
            * 60
            + local.hour as i64 * 60
            + local.minute as i64;
        let utc_min = days_from_civil(CivilDate::new(
            utc.year as i32,
            utc.month as u32,
            utc.day as u32,
        )) as i64
            * 24
            * 60
            + utc.hour as i64 * 60
            + utc.minute as i64;
        return (local_min - utc_min) as i32;
    }
    #[cfg(not(windows))]
    {
        0
    }
}

fn days_from_civil(date: CivilDate) -> i32 {
    let mut year = date.year;
    let month = date.month as i32;
    if month <= 2 {
        year -= 1;
    }
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = (year - era * 400) as u32;
    let mp = if month > 2 { month - 3 } else { month + 9 } as u32;
    let doy = (153 * mp + 2) / 5 + date.day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe as i32 - 719468
}

fn find_git_repos(root: &Path) -> Vec<PathBuf> {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    if !root.is_dir() {
        return Vec::new();
    }
    if is_git_repo(&root) {
        return vec![root];
    }
    let Ok(entries) = std::fs::read_dir(&root) else {
        return Vec::new();
    };
    let mut children: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| !name.starts_with('.'))
        })
        .collect();
    children.sort_by(|a, b| {
        a.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
            .cmp(
                &b.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase(),
            )
    });
    children
        .into_iter()
        .filter(|path| is_git_repo(path))
        .collect()
}

fn is_git_repo(path: &Path) -> bool {
    if !path.join(".git").exists() {
        return false;
    }
    let out = git_run(path, &["rev-parse", "--is-inside-work-tree"]);
    out.ok && out.stdout.trim() == "true"
}

fn untracked_preview(repo: &Path, relative: &str) -> String {
    let file_path = repo.join(relative);
    if !file_path.is_file() {
        return format!("(Untracked path `{relative}` is not a regular file.)\n");
    }
    let Ok(bytes) = std::fs::read(&file_path) else {
        return format!("(Could not read `{relative}`)\n");
    };
    let shown = &bytes[..bytes.len().min(200_000)];
    match std::str::from_utf8(shown) {
        Ok(text) => {
            let mut body = format!("+++ untracked: {relative}\n{text}");
            if !body.ends_with('\n') {
                body.push('\n');
            }
            body
        }
        Err(_) => format!(
            "(Binary or non-UTF-8 untracked file `{relative}`, {} bytes shown max.)\n",
            shown.len()
        ),
    }
}

fn parse_history(stdout: &str) -> Vec<HistoryEntry> {
    let text = stdout.replace("\r\n", "\n");
    let mut entries = Vec::new();
    for raw in text.split('\u{1e}') {
        let cleaned = raw.trim_matches('\n');
        if cleaned.trim().is_empty() {
            continue;
        }
        let mut lines = cleaned.lines();
        let Some(subject) = lines.next().map(str::trim).filter(|line| !line.is_empty()) else {
            continue;
        };
        let paths = lines
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with(' '))
            .map(|line| line.replace('\\', "/"))
            .collect();
        entries.push(HistoryEntry {
            subject: subject.to_string(),
            paths,
        });
    }
    entries
}

fn canonical_subject(subject: &str) -> String {
    subject.replace("Promts.md", "Prompts.md")
}

fn filenames_for_match(paths: &HashSet<String>) -> HashSet<String> {
    let mut names = HashSet::new();
    for path in paths {
        let name = path
            .replace('\\', "/")
            .rsplit('/')
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        if name.is_empty() {
            continue;
        }
        let alias = match name.to_lowercase().as_str() {
            "promts.md" => Some("Prompts.md"),
            "prompts.md" => Some("Promts.md"),
            _ => None,
        };
        names.insert(name);
        if let Some(alias) = alias {
            names.insert(alias.to_string());
        }
    }
    names
}

fn mentions(subject: &str, names: &HashSet<String>) -> bool {
    let text = canonical_subject(subject).to_lowercase();
    names.iter().any(|name| text.contains(&name.to_lowercase()))
}

fn porcelain_code(status: &str) -> char {
    let mut chars = status.chars();
    let index = chars.next().unwrap_or(' ');
    let work = chars.next().unwrap_or(' ');
    if work != ' ' && work != '?' {
        work
    } else if index != ' ' {
        index
    } else {
        work
    }
}

fn is_untracked(status: &str) -> bool {
    let text: String = status
        .chars()
        .chain(std::iter::repeat(' '))
        .take(2)
        .collect();
    text == "??" || text.trim() == "?"
}

fn scope_includes(scope: &str, bucket: &str) -> bool {
    match scope {
        "local" => bucket == "local",
        "public" => bucket == "public",
        "private" => bucket == "private",
        "cloud" => bucket == "public" || bucket == "private",
        _ => true,
    }
}

fn add_bucket(counts: &mut DayCounts, bucket: &str, value: i32) {
    match bucket {
        "public" => counts.public += value,
        "private" => counts.private += value,
        "local" => counts.local += value,
        _ => counts.other += value,
    }
}

fn path_key(path: &Path) -> String {
    path.canonicalize()
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .to_lowercase()
}

fn map_parallel<T, R, F>(items: &[T], work: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync,
{
    if items.is_empty() {
        return Vec::new();
    }
    let workers = SCAN_WORKERS.min(items.len());
    let chunk = items.len().div_ceil(workers);
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for slice in items.chunks(chunk) {
            let work = &work;
            handles.push(scope.spawn(move || slice.iter().map(work).collect::<Vec<_>>()));
        }
        handles
            .into_iter()
            .flat_map(|handle| handle.join().unwrap_or_default())
            .collect()
    })
}

struct GitOut {
    ok: bool,
    stdout: String,
    stderr: String,
}

fn git_run(cwd: &Path, args: &[&str]) -> GitOut {
    let mut command = Command::new("git");
    command.args(args).current_dir(cwd).stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    match command.output() {
        Ok(output) => GitOut {
            ok: output.status.success(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        },
        Err(err) => GitOut {
            ok: false,
            stdout: String::new(),
            stderr: err.to_string(),
        },
    }
}

fn first_error(out: &GitOut, fallback: &str) -> String {
    let text = if out.stderr.trim().is_empty() {
        out.stdout.trim()
    } else {
        out.stderr.trim()
    };
    if text.is_empty() {
        fallback.to_string()
    } else {
        text.to_string()
    }
}

fn last_line(out: &GitOut) -> Option<String> {
    let text = if out.stderr.trim().is_empty() {
        &out.stdout
    } else {
        &out.stderr
    };
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .next_back()
        .map(str::to_string)
}

fn spawn_detached(args: &[&str], cwd: &Path) {
    if args.is_empty() {
        return;
    }
    let mut command = Command::new(args[0]);
    command
        .args(&args[1..])
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0000_0008 | 0x0000_0200);
    }
    let _ = command.spawn();
}

fn which(name: &str) -> Result<String, ()> {
    let path = std::env::var_os("PATH").ok_or(())?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Ok(candidate.to_string_lossy().into_owned());
        }
        let exe = dir.join(format!("{name}.exe"));
        if exe.is_file() {
            return Ok(exe.to_string_lossy().into_owned());
        }
    }
    Err(())
}

pub fn weekday_mon0(date: CivilDate) -> u32 {
    (days_from_civil(date) + 3).rem_euclid(7) as u32
}

pub fn date_key_cmp(left: CivilDate, right: CivilDate) -> std::cmp::Ordering {
    CivilDateKey::from(left).cmp(&CivilDateKey::from(right))
}

#[allow(dead_code)]
fn _keep_format(day: CivilDateKey) -> String {
    day.format()
}
