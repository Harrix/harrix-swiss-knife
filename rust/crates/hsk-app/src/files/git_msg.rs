//! Git commit subject helpers and AI commit naming.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use gpui_kit::*;
use serde_json::Value;

use crate::dev::dialogs::{self, ChoiceItem, DialogResult};

use super::{cfg_list, load_config, show_bg, show_now};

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
    let items = vec![
        ChoiceItem {
            label: "➕ Add emoji (last commit)".into(),
            description: "Prepend emoji by keyword if missing".into(),
        },
        ChoiceItem {
            label: "✒️ Rename last commit".into(),
            description: "Set a new message for HEAD".into(),
        },
        ChoiceItem {
            label: "🔑 Rename by hash".into(),
            description: "Reword a specific commit via interactive rebase".into(),
        },
    ];
    dialogs::open_choice(
        cx,
        dark,
        "Git commit message",
        "Choose an action:",
        items,
        move |cx, result| {
            let DialogResult::Choice(index) = result else {
                return;
            };
            pick_repo(cx, root.clone(), dark, index);
        },
    );
}

fn pick_repo(cx: &mut App, root: PathBuf, dark: bool, mode: usize) {
    let mut items = vec![ChoiceItem {
        label: "📁 Select folder …".into(),
        description: String::new(),
    }];
    let folders = cfg_list(&root, "paths_git");
    items.extend(folders.iter().map(|folder| ChoiceItem {
        label: format!("📁 {folder}"),
        description: String::new(),
    }));
    dialogs::open_choice(
        cx,
        dark,
        "📁 Select folder …",
        "Folders",
        items,
        move |cx, result| {
            let DialogResult::Choice(index) = result else {
                return;
            };
            if index == 0 {
                dialogs::pick_folder(cx, "Select folder", move |cx, path| {
                    if let Some(path) = path {
                        start_mode(cx, root.clone(), dark, mode, path);
                    }
                });
                return;
            }
            if let Some(folder) = folders.get(index - 1) {
                start_mode(cx, root.clone(), dark, mode, PathBuf::from(folder));
            }
        },
    );
}

fn start_mode(cx: &mut App, root: PathBuf, dark: bool, mode: usize, folder: PathBuf) {
    match mode {
        0 => show_bg(cx, dark, "Git commit message…", move || {
            add_emoji_last(&folder)
        }),
        1 => {
            let current = git_text(&folder, "git log -1 --pretty=format:%s");
            if current.trim().is_empty() {
                show_now(
                    cx,
                    dark,
                    "Git commit message…",
                    format!(
                        "🔵 Processing git repository: {}\n❌ No git commits found or not a git repository",
                        folder.display()
                    ),
                );
                return;
            }
            crate::text_result::prompt_text(
                cx,
                dark,
                "Rename last commit",
                current.trim(),
                move |cx, text| {
                    show_bg(cx, dark, "Git commit message…", move || {
                        rename_last(&folder, &text)
                    });
                },
            );
        }
        _ => {
            crate::text_result::prompt_text(cx, dark, "Commit hash", "", move |cx, hash| {
                start_rename_by_hash(cx, root, dark, folder, hash)
            });
        }
    }
}

fn start_rename_by_hash(cx: &mut App, _root: PathBuf, dark: bool, folder: PathBuf, hash: String) {
    let hash = hash.trim().to_string();
    if hash.is_empty() {
        return;
    }
    let verify = git_ok(
        &folder,
        &["rev-parse", "--verify", &format!("{hash}^{{commit}}")],
    );
    if !verify {
        show_now(
            cx,
            dark,
            "Git commit message…",
            format!("❌ Invalid commit: {hash}"),
        );
        return;
    }
    let full_hash = git_stdout(&folder, &["rev-parse", &hash])
        .trim()
        .to_string();
    if full_hash.is_empty() {
        show_now(
            cx,
            dark,
            "Git commit message…",
            "❌ Could not resolve commit hash".into(),
        );
        return;
    }
    if !git_ok(
        &folder,
        &["merge-base", "--is-ancestor", &full_hash, "HEAD"],
    ) {
        show_now(
            cx,
            dark,
            "Git commit message…",
            "❌ That commit is not an ancestor of HEAD on this branch".into(),
        );
        return;
    }
    if !git_ok(
        &folder,
        &["rev-parse", "--verify", &format!("{full_hash}^")],
    ) {
        show_now(
            cx,
            dark,
            "Git commit message…",
            "❌ Cannot reword root commit with this flow (no parent). Use another Git workflow."
                .into(),
        );
        return;
    }
    let old_subject = git_stdout(&folder, &["log", "-1", &full_hash, "--pretty=format:%s"])
        .trim()
        .to_string();
    if old_subject.is_empty() {
        show_now(
            cx,
            dark,
            "Git commit message…",
            "❌ Could not read commit message".into(),
        );
        return;
    }
    let subject_for_prompt = old_subject.clone();
    crate::text_result::prompt_text(
        cx,
        dark,
        "New message",
        &subject_for_prompt,
        move |cx, raw| {
            show_bg(cx, dark, "Git commit message…", move || {
                rename_by_hash(&folder, &full_hash, &raw, &old_subject)
            });
        },
    );
}

fn add_emoji_last(folder: &Path) -> String {
    let mut lines = vec![format!(
        "🔵 Processing git repository: {}",
        folder.display()
    )];
    let last = git_text(folder, "git log -1 --pretty=format:%s");
    if last.trim().is_empty() {
        lines.push("❌ No git commits found or not a git repository".into());
        return lines.join("\n");
    }
    let last = last.trim().to_string();
    lines.push(format!("📝 Last commit message: {last}"));
    if subject_has_emoji(&last) {
        lines.push("✅ Emoji already present in commit message".into());
        return lines.join("\n");
    }
    let mut new_message = None;
    for (keyword, emoji) in EMOJI_MAPPING {
        if last.starts_with(keyword) {
            new_message = Some(format!("{emoji} {last}"));
            lines.push(format!(
                "🎯 Found keyword '{keyword}', adding emoji {emoji}"
            ));
            break;
        }
    }
    let Some(new_message) = new_message else {
        lines.push("ℹ️ No matching keyword found, no changes needed".into());
        return lines.join("\n");
    };
    amend_and_push(folder, &new_message, &mut lines);
    lines.join("\n")
}

fn rename_last(folder: &Path, raw: &str) -> String {
    let mut lines = vec![format!(
        "🔵 Processing git repository: {}",
        folder.display()
    )];
    let current = git_text(folder, "git log -1 --pretty=format:%s");
    lines.push(format!(
        "📝 Current last commit message: {}",
        current.trim()
    ));
    let (final_subject, note) = apply_emoji(raw);
    if let Some(note) = note {
        lines.push(note);
    }
    amend_and_push(folder, &final_subject, &mut lines);
    lines.join("\n")
}

fn rename_by_hash(folder: &Path, full_hash: &str, raw: &str, old_subject: &str) -> String {
    let mut lines = vec![
        format!("🔵 Processing git repository: {}", folder.display()),
        format!(
            "📝 Current message for {}: {old_subject}",
            &full_hash[..full_hash.len().min(7)]
        ),
    ];
    let (final_subject, note) = apply_emoji(raw);
    if let Some(note) = note {
        lines.push(note);
    }
    if run_rebase_reword(folder, full_hash, &final_subject, &mut lines) {
        push_current_branch(folder, &mut lines);
    }
    lines.join("\n")
}

fn apply_emoji(subject: &str) -> (String, Option<String>) {
    if subject_has_emoji(subject) {
        return (subject.to_string(), None);
    }
    for (keyword, emoji) in EMOJI_MAPPING {
        if subject.starts_with(keyword) {
            let next = format!("{emoji} {subject}");
            return (
                next.clone(),
                Some(format!("📝 Message after emoji rule: {next}")),
            );
        }
    }
    (subject.to_string(), None)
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
    let escaped = new_message.replace('"', "\\\"");
    let out = git_text(folder, &format!("git commit --amend -m \"{escaped}\""));
    lines.push("✅ Commit amended successfully".into());
    lines.push(format!("📊 Git output: {out}"));
    push_current_branch(folder, lines);
}

fn push_current_branch(folder: &Path, lines: &mut Vec<String>) {
    let branch = git_text(folder, "git rev-parse --abbrev-ref HEAD");
    let branch = branch.trim();
    if branch == "HEAD" {
        lines.push("❌ Detached HEAD: cannot push (no current branch name)".into());
        return;
    }
    let escaped = branch.replace('"', "\\\"");
    let out = git_text(folder, &format!("git push origin \"{escaped}\" --force"));
    lines.push(format!("✅ Push finished: {out}"));
}

fn run_rebase_reword(
    folder: &Path,
    full_hash: &str,
    new_subject: &str,
    lines: &mut Vec<String>,
) -> bool {
    let temp = folder_temp();
    let _ = std::fs::create_dir_all(&temp);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or(0);
    let seq_script = temp.join(format!("hsk_git_seq_{stamp}.ps1"));
    let msg_script = temp.join(format!("hsk_git_msg_{stamp}.ps1"));
    let seq_src = r#"
$repo = $env:HARRIX_GIT_REPO
$target = $env:HARRIX_TARGET_FULL
$todo = $args[0]
$lines = Get-Content -LiteralPath $todo
$out = @()
$changed = $false
foreach ($line in $lines) {
  $parts = $line -split '\s+', 3
  if ($parts.Count -ge 2 -and $parts[0] -eq 'pick') {
    $resolved = git -C $repo rev-parse $parts[1]
    if ($resolved -eq $target) {
      $line = $line -replace '^pick ', 'reword '
      $changed = $true
    }
  }
  $out += $line
}
if (-not $changed) { Write-Error 'harrix: could not find pick line for target commit'; exit 1 }
Set-Content -LiteralPath $todo -Value $out -Encoding utf8
"#;
    let msg_src = r#"
Set-Content -LiteralPath $args[0] -Value $env:HARRIX_NEW_SUBJECT -Encoding utf8
"#;
    if std::fs::write(&seq_script, seq_src).is_err()
        || std::fs::write(&msg_script, msg_src).is_err()
    {
        lines.push("❌ Could not write rebase editor scripts".into());
        return false;
    }
    let seq_editor = format!(
        "powershell -NoProfile -ExecutionPolicy Bypass -File \"{}\"",
        seq_script.display()
    );
    let msg_editor = format!(
        "powershell -NoProfile -ExecutionPolicy Bypass -File \"{}\"",
        msg_script.display()
    );
    let parent = format!("{full_hash}^");
    let output = Command::new("git")
        .args(["rebase", "-i", &parent])
        .current_dir(folder)
        .env("HARRIX_GIT_REPO", folder)
        .env("HARRIX_TARGET_FULL", full_hash)
        .env("HARRIX_NEW_SUBJECT", new_subject)
        .env("GIT_SEQUENCE_EDITOR", seq_editor)
        .env("GIT_EDITOR", msg_editor)
        .output();
    let _ = std::fs::remove_file(&seq_script);
    let _ = std::fs::remove_file(&msg_script);
    let Ok(output) = output else {
        lines.push("❌ git rebase failed".into());
        return false;
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stdout.trim().is_empty() {
        lines.push(stdout.trim_end().to_string());
    }
    if !stderr.trim().is_empty() {
        lines.push(stderr.trim_end().to_string());
    }
    if !output.status.success() {
        lines.push(format!(
            "❌ git rebase failed (exit {}). Run `git rebase --abort` in the repo if needed.",
            output.status.code().unwrap_or(-1)
        ));
        return false;
    }
    lines.push("✅ Rebase finished; commit message updated".into());
    true
}

fn git_text(cwd: &Path, command: &str) -> String {
    harrix_rslib::dev::run_command_text(command, true, Some(cwd), None, None)
}

fn git_stdout(cwd: &Path, args: &[&str]) -> String {
    Command::new("git")
        .args(args)
        .current_dir(cwd)
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
        .unwrap_or_default()
}

fn git_ok(cwd: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .args(args)
        .current_dir(cwd)
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

fn folder_temp() -> PathBuf {
    harrix_rslib::dev::get_project_root().join("temp")
}

pub fn name_with_ai(cx: &mut App, root: PathBuf, dark: bool) {
    crate::text_result::prompt_text(cx, dark, "Name Git commit", "", move |cx, description| {
        if description.trim().is_empty() {
            return;
        }
        show_bg(cx, dark, "Commit title (copied to clipboard)", move || {
            name_commit_job(&root, &description)
        });
    });
}

fn name_commit_job(root: &Path, description: &str) -> String {
    let config = load_config(root);
    let prompt = match build_prompt(&config, description) {
        Ok(prompt) => prompt,
        Err(err) => return format!("❌ {err}"),
    };
    match crate::ai::connection(root, false)
        .and_then(|conn| crate::ai::chat(&conn, &prompt, &[], None, None))
    {
        Ok(text) => {
            let subject = normalize_commit_subject(&text);
            if subject.is_empty() {
                "❌ Empty commit title from AI.".into()
            } else {
                subject
            }
        }
        Err(err) => format!("❌ {err:#}"),
    }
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
