//! Git commit subject helpers and AI commit naming.

use std::path::{Path, PathBuf};
use std::process::Output;
use std::time::{SystemTime, UNIX_EPOCH};

use gpui_kit::*;
use serde_json::Value;

use crate::dialog_parts::{self, ChoiceCard};

use super::{
    cfg_list, hidden_command, load_config, pick_listed_folder, show_bg, show_now, start_folder,
};

const TITLE: &str = "Git commit message…";
const SUBJECT_LABEL: &str = "New commit message (subject line):";

const EMOJI_MAPPING: &[(&str, &str)] = &[
    ("Add", "➕"),
    ("Create", "➕"),
    ("Build", "🚀"),
    ("Delete", "🗑️"),
    ("Remove", "🗑️"),
    ("Docs", "📚"),
    ("Experiment", "🧪"),
    ("Fix", "🐞"),
    ("Initial commit", "🎉"),
    ("Modify", "🔧"),
    ("Move", "🚚"),
    ("Refactor", "♻️"),
    ("Rename", "✒️"),
    ("Replace", "🔄"),
    ("Style", "✨"),
    ("Test", "⚗️"),
    ("Update", "⬆️"),
    ("Revert", "🔙"),
    ("Publish", "🚀"),
    ("Merge", "🔀"),
];

pub fn run_action(cx: &mut App, root: PathBuf, dark: bool) {
    let cards = vec![
        ChoiceCard {
            emoji: "➕",
            label: "Add emoji (last commit)",
            description: "Prepend emoji by keyword if missing",
        },
        ChoiceCard {
            emoji: "✒️",
            label: "Rename last commit",
            description: "Set a new message for HEAD",
        },
        ChoiceCard {
            emoji: "🔑",
            label: "Rename by hash",
            description: "Reword a specific commit via interactive rebase",
        },
    ];
    let title = "Git commit message";
    dialog_parts::open_cards(
        cx,
        dark,
        title,
        "Choose an action:",
        cards,
        move |cx, index| {
            let Some(mode) = index else {
                return;
            };
            let folders = cfg_list(&root, "paths_git");
            let start = start_folder(&root, "path_github");
            pick_listed_folder(cx, dark, folders, start, move |cx, folder| match mode {
                0 => show_bg(cx, dark, TITLE, move || add_emoji_last(&folder)),
                1 => ask_last_subject(cx, dark, folder),
                _ => ask_commit(cx, root, dark, folder),
            });
        },
    );
}

fn ask_last_subject(cx: &mut App, dark: bool, folder: PathBuf) {
    let current = last_subject(&folder);
    if current.is_empty() {
        let text = format!("{}\n{NO_COMMITS}", processing(&folder));
        show_now(cx, dark, TITLE, text);
        return;
    }
    let title = "Rename last commit";
    let initial = current.clone();
    crate::text_result::prompt_sentence(
        cx,
        dark,
        title,
        SUBJECT_LABEL,
        &initial,
        move |cx, text| {
            show_bg(cx, dark, TITLE, move || {
                rename_last(&folder, &current, &text)
            });
        },
    );
}

fn ask_commit(cx: &mut App, root: PathBuf, dark: bool, folder: PathBuf) {
    let label = "Enter commit hash to reword:";
    crate::text_result::prompt_sentence(cx, dark, "Commit hash", label, "", move |cx, hash| {
        let commit = match find_commit(&folder, &hash) {
            Ok(commit) => commit,
            Err(text) => {
                show_now(cx, dark, TITLE, format!("{}\n{text}", processing(&folder)));
                return;
            }
        };
        let subject = commit.subject.clone();
        crate::text_result::prompt_sentence(
            cx,
            dark,
            "New message",
            SUBJECT_LABEL,
            &subject,
            move |cx, text| {
                show_bg(cx, dark, TITLE, move || {
                    rename_by_hash(&root, &folder, &commit, &text)
                });
            },
        );
    });
}

/// Commit that can be reworded by a rebase.
struct Commit {
    hash: String,
    subject: String,
}

fn find_commit(folder: &Path, hash: &str) -> Result<Commit, String> {
    let spec = format!("{hash}^{{commit}}");
    // `--end-of-options` keeps a value like `--help` from being read as an option.
    let found = git(
        folder,
        &["rev-parse", "--verify", "--end-of-options", &spec],
    );
    if !found.ok {
        return Err(format!("❌ Invalid commit: {hash}"));
    }
    let hash = found.stdout.trim().to_string();
    if !git(folder, &["merge-base", "--is-ancestor", &hash, "HEAD"]).ok {
        return Err("❌ That commit is not an ancestor of HEAD on this branch".into());
    }
    if !git(folder, &["rev-parse", "--verify", &format!("{hash}^")]).ok {
        return Err(
            "❌ Cannot reword root commit with this flow (no parent). Use another Git workflow."
                .into(),
        );
    }
    let subject = git(folder, &["log", "-1", &hash, "--pretty=format:%s"]);
    let subject = subject.stdout.trim().to_string();
    if subject.is_empty() {
        return Err("❌ Could not read commit message".into());
    }
    Ok(Commit { hash, subject })
}

const NO_COMMITS: &str = "❌ No git commits found or not a git repository";

fn processing(folder: &Path) -> String {
    format!("🔵 Processing git repository: {}", folder.display())
}

fn last_subject(folder: &Path) -> String {
    let log = git(folder, &["log", "-1", "--pretty=format:%s"]);
    log.stdout.trim().to_string()
}
fn add_emoji_last(folder: &Path) -> String {
    let mut lines = vec![processing(folder)];
    let last = last_subject(folder);
    if last.is_empty() {
        lines.push(NO_COMMITS.into());
        return lines.join("\n");
    }
    lines.push(format!("📝 Last commit message: {last}"));
    if subject_has_emoji(&last) {
        lines.push("✅ Emoji already present in commit message".into());
        return lines.join("\n");
    }
    let new_message = apply_emoji(&last, &mut lines);
    if new_message == last {
        lines.push("ℹ️ No matching keyword found, no changes needed".into());
        return lines.join("\n");
    }
    amend_and_push(folder, &new_message, &mut lines);
    lines.join("\n")
}

fn rename_last(folder: &Path, current: &str, raw: &str) -> String {
    let mut lines = vec![
        processing(folder),
        format!("📝 Current last commit message: {current}"),
    ];
    let subject = subject_with_emoji(raw, &mut lines);
    amend_and_push(folder, &subject, &mut lines);
    lines.join("\n")
}

fn rename_by_hash(root: &Path, folder: &Path, commit: &Commit, raw: &str) -> String {
    let mut lines = vec![
        processing(folder),
        format!(
            "📝 Current message for {}: {}",
            &commit.hash[..commit.hash.len().min(7)],
            commit.subject
        ),
    ];
    let subject = subject_with_emoji(raw, &mut lines);
    if run_rebase_reword(root, folder, &commit.hash, &subject, &mut lines) {
        push_current_branch(folder, &mut lines);
    }
    lines.join("\n")
}

fn subject_with_emoji(raw: &str, lines: &mut Vec<String>) -> String {
    let subject = apply_emoji(raw, lines);
    if subject != raw {
        lines.push(format!("📝 Message after emoji rule: {subject}"));
    }
    subject
}

/// Prepend the emoji of the first word unless the subject already has one.
fn apply_emoji(subject: &str, lines: &mut Vec<String>) -> String {
    if subject_has_emoji(subject) {
        return subject.to_string();
    }
    for (keyword, emoji) in EMOJI_MAPPING {
        if subject.starts_with(keyword) {
            lines.push(format!(
                "🎯 Found keyword '{keyword}', adding emoji {emoji}"
            ));
            return format!("{emoji} {subject}");
        }
    }
    subject.to_string()
}
fn subject_has_emoji(subject: &str) -> bool {
    let stripped = subject.trim_start();
    let mut emojis: Vec<&str> = EMOJI_MAPPING.iter().map(|(_, emoji)| *emoji).collect();
    emojis.sort_by_key(|emoji| std::cmp::Reverse(emoji.len()));
    emojis.dedup();
    emojis.iter().any(|emoji| stripped.starts_with(emoji))
}

fn amend_and_push(folder: &Path, new_message: &str, lines: &mut Vec<String>) {
    lines.push(format!(
        "🔄 Amending commit with new message: {new_message}"
    ));
    let amend = git(folder, &["commit", "--amend", "-m", new_message]);
    if !amend.ok {
        lines.push(format!("❌ git commit --amend failed: {}", amend.text()));
        return;
    }
    lines.push("✅ Commit amended successfully".into());
    lines.push(format!("📊 Git output: {}", amend.text()));
    push_current_branch(folder, lines);
}

fn push_current_branch(folder: &Path, lines: &mut Vec<String>) {
    let branch = git(folder, &["rev-parse", "--abbrev-ref", "HEAD"]);
    let branch = branch.stdout.trim();
    if branch == "HEAD" {
        lines.push("❌ Detached HEAD: cannot push (no current branch name)".into());
        return;
    }
    let push = git(folder, &["push", "origin", branch, "--force"]);
    lines.push(if push.ok {
        format!("✅ Push finished: {}", push.text())
    } else {
        format!("❌ Push failed: {}", push.text())
    });
}

fn run_rebase_reword(
    root: &Path,
    folder: &Path,
    full_hash: &str,
    new_subject: &str,
    lines: &mut Vec<String>,
) -> bool {
    let temp = root.join("temp");
    let _ = std::fs::create_dir_all(&temp);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or(0);
    let seq_script = temp.join(format!("hsk_git_seq_{stamp}.ps1"));
    let msg_script = temp.join(format!("hsk_git_msg_{stamp}.ps1"));
    // Windows PowerShell adds a BOM with `-Encoding utf8`, and the BOM would become
    // a part of the commit subject.
    let seq_src = r#"$todo = $args[0]
$changed = $false
$out = foreach ($line in [IO.File]::ReadAllLines($todo)) {
  $parts = $line -split '\s+', 3
  if ($parts.Count -ge 2 -and $parts[0] -eq 'pick') {
    $resolved = git -C $env:HARRIX_GIT_REPO rev-parse $parts[1]
    if ($resolved -eq $env:HARRIX_TARGET_FULL) {
      $line = $line -replace '^pick ', 'reword '
      $changed = $true
    }
  }
  $line
}
if (-not $changed) { [Console]::Error.WriteLine('harrix: could not find pick line for target commit'); exit 1 }
$text = ($out -join "`n") + "`n"
[IO.File]::WriteAllText($todo, $text, (New-Object Text.UTF8Encoding $false))
"#;
    let msg_src = r#"$text = $env:HARRIX_NEW_SUBJECT + "`n"
[IO.File]::WriteAllText($args[0], $text, (New-Object Text.UTF8Encoding $false))
"#;
    if std::fs::write(&seq_script, seq_src).is_err()
        || std::fs::write(&msg_script, msg_src).is_err()
    {
        lines.push("❌ Could not write rebase editor scripts".into());
        return false;
    }
    let editor = |script: &Path| {
        format!(
            "powershell -NoProfile -ExecutionPolicy Bypass -File \"{}\"",
            script.display().to_string().replace('\\', "/")
        )
    };
    let output = hidden_command("git")
        .args(["rebase", "-i", &format!("{full_hash}^")])
        .current_dir(folder)
        .env("HARRIX_GIT_REPO", folder)
        .env("HARRIX_TARGET_FULL", full_hash)
        .env("HARRIX_NEW_SUBJECT", new_subject)
        .env("GIT_SEQUENCE_EDITOR", editor(&seq_script))
        .env("GIT_EDITOR", editor(&msg_script))
        .output();
    let _ = std::fs::remove_file(&seq_script);
    let _ = std::fs::remove_file(&msg_script);
    let code = output.as_ref().ok().and_then(|output| output.status.code());
    let result = GitResult::new(output);
    let text = result.text();
    if !text.is_empty() {
        lines.push(text);
    }
    if !result.ok {
        lines.push(format!(
            "❌ git rebase failed (exit {}). Run `git rebase --abort` in the repo if needed.",
            code.unwrap_or(-1)
        ));
        return false;
    }
    lines.push("✅ Rebase finished; commit message updated".into());
    true
}

struct GitResult {
    ok: bool,
    stdout: String,
    stderr: String,
}

impl GitResult {
    fn new(output: std::io::Result<Output>) -> Self {
        match output {
            Ok(output) => Self {
                ok: output.status.success(),
                stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            },
            Err(err) => Self {
                ok: false,
                stdout: String::new(),
                stderr: err.to_string(),
            },
        }
    }

    /// Both streams, as the Python action prints them.
    fn text(&self) -> String {
        [&self.stdout, &self.stderr]
            .into_iter()
            .map(|text| without_progress(text))
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Keep what a console shows in the end: Git rewrites `Rebasing (1/2)` in place with `\r`.
fn without_progress(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(|line| {
            line.rsplit('\r')
                .find(|part| !part.trim().is_empty())
                .unwrap_or("")
        })
        .collect();
    lines.join("\n").trim().to_string()
}

/// Git gets separate arguments, so quotes and `%` in a subject need no escaping.
fn git(folder: &Path, args: &[&str]) -> GitResult {
    GitResult::new(
        hidden_command("git")
            .args(args)
            .current_dir(folder)
            .output(),
    )
}
pub fn name_with_ai(cx: &mut App, root: PathBuf, dark: bool) {
    let label = "Describe what this commit does. Any language is fine.";
    crate::text_result::prompt_labeled(
        cx,
        dark,
        "Name Git commit",
        label,
        "",
        move |cx, description| {
            crate::bg_jobs::run_bg(
                cx,
                dark,
                "Requesting AI…",
                move || name_commit_job(&root, &description),
                move |cx, answer| match answer {
                    Ok(subject) => crate::text_result::show_text(
                        cx,
                        dark,
                        "Commit title (copied to clipboard)",
                        &subject,
                    ),
                    Err(err) => {
                        crate::text_result::show_text(cx, dark, "AI Error", &format!("❌ {err}"));
                    }
                },
            );
        },
    );
}

fn name_commit_job(root: &Path, description: &str) -> Result<String, String> {
    let config = load_config(root);
    let prompt = build_prompt(&config, description)?;
    let answer = crate::ai::connection(root, false)
        .and_then(|conn| crate::ai::chat(&conn, &prompt, &[], None, None))
        .map_err(|err| format!("{err:#}"))?;
    let subject = normalize_commit_subject(&answer);
    if subject.is_empty() {
        return Err("Empty commit title from AI.".into());
    }
    Ok(subject)
}

fn build_prompt(config: &Value, description: &str) -> Result<String, String> {
    let template = config
        .get("ai")
        .and_then(|ai| ai.get("prompts"))
        .and_then(|prompts| prompts.get("git_commit_subject"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "Prompt git_commit_subject is not configured in config.json.".to_string())?;
    Ok(template.replace("{{TEXT}}", description))
}

fn normalize_commit_subject(text: &str) -> String {
    let mut cleaned = text.trim().to_string();
    if cleaned.starts_with("```") {
        cleaned = cleaned
            .lines()
            .filter(|line| !line.trim().starts_with("```"))
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_string();
    }
    let mut subject = cleaned
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
        .to_string();
    let chars: Vec<char> = subject.chars().collect();
    if chars.len() >= 2
        && chars[0] == chars[chars.len() - 1]
        && (chars[0] == '"' || chars[0] == '\'')
    {
        subject = chars[1..chars.len() - 1]
            .iter()
            .collect::<String>()
            .trim()
            .to_string();
    }
    if subject.ends_with('.') && !subject.ends_with("..") {
        subject = subject.trim_end_matches('.').trim_end().to_string();
    }
    subject
}

#[cfg(test)]
mod tests {
    use super::{find_commit, git, last_subject, rename_by_hash, rename_last};
    use std::path::Path;

    #[test]
    fn rewritten_progress_lines_are_dropped() {
        let text = "Rebasing (1/2)\rRebasing (2/2)\r   \rSuccessfully rebased\r\nDone\n";
        assert_eq!(super::without_progress(text), "Successfully rebased\nDone");
    }

    fn commit(repo: &Path, subject: &str) {
        std::fs::write(repo.join("a.txt"), subject).unwrap();
        assert!(git(repo, &["add", "a.txt"]).ok);
        assert!(git(repo, &["commit", "-m", subject]).ok);
    }

    #[test]
    fn commits_are_renamed_without_bom_and_pushed() {
        let root = std::env::temp_dir().join(format!("hsk git msg {}", std::process::id()));
        let repo = root.join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        assert!(git(&root, &["init", "--bare", "origin.git"]).ok);
        assert!(git(&repo, &["init", "-b", "main"]).ok);
        for (key, value) in [
            ("user.name", "Test"),
            ("user.email", "test@example.com"),
            ("commit.gpgsign", "false"),
        ] {
            assert!(git(&repo, &["config", key, value]).ok);
        }
        assert!(git(&repo, &["remote", "add", "origin", "../origin.git"]).ok);
        commit(&repo, "First");
        commit(&repo, "Second");
        commit(&repo, "Third");

        let log = rename_last(&repo, "Third", "Fix \"quotes\" and 100% при вводе");
        assert_eq!(
            last_subject(&repo),
            "🐞 Fix \"quotes\" and 100% при вводе",
            "{log}"
        );
        assert!(log.contains("✅ Push finished"), "{log}");

        let second = find_commit(&repo, "HEAD~1").unwrap();
        assert_eq!(second.subject, "Second");
        let log = rename_by_hash(&root, &repo, &second, "Add второй");
        let subjects = git(&repo, &["log", "--pretty=format:%s"]).stdout;
        let expected = "🐞 Fix \"quotes\" and 100% при вводе\n➕ Add второй\nFirst";
        assert_eq!(subjects, expected, "{log}");
        let pushed = git(
            &root.join("origin.git"),
            &["log", "main", "--pretty=format:%s"],
        );
        assert_eq!(pushed.stdout, expected);

        assert!(find_commit(&repo, "HEAD~2").is_err_and(|text| text.contains("root commit")));
        assert!(find_commit(&repo, "--help").is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
