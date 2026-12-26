//! Offer to commit a new Markdown entry.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::LazyLock;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::Disableable as _;
use gpui_kit::*;
use regex::Regex;

use super::template::Values;
use crate::dialog_parts::{
    dialog_shell, finish, main_text, open_dialog_with, wait_result, DialogKey,
};
use crate::files::{cfg_list, hidden_command};
use crate::identity_menu::{div, h_flex, v_flex};
use crate::soft_calendar::CivilDate;

const TITLE: &str = "Git commit";

/// Commit subject of a template, or `None` when the template has no pattern.
pub fn message(name: &str, pattern: Option<&str>, values: &Values) -> Option<String> {
    let pattern = pattern.or(match name {
        "📺 Movie: series" => Some(r#"🎬 Add series "{TitleEnglish}" (season {Season})"#),
        "🎬 Movie" => Some(r#"🎬 Add movie "{TitleEnglish}""#),
        "📖 Book" => Some(r#"➕ Add book "{TitleEnglish}" {AuthorEnglish}"#),
        "☕ Coffee" => Some(r#"☕ Add coffee note "{Title}" in {City}"#),
        "✈️ Travel" => Some(r#"➕ Add travel "{Title}""#),
        "🎭 Events" => Some(r#"➕ Add event "{Title}""#),
        _ => None,
    })?;
    Some(fill_pattern(pattern, values)).filter(|text| !text.is_empty())
}

fn fill_pattern(pattern: &str, values: &Values) -> String {
    static FIELD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{([^}]+)\}").expect("field"));
    let first = |names: &[&str]| {
        names
            .iter()
            .filter_map(|name| values.get(*name))
            .map(|value| value.trim().to_string())
            .find(|value| !value.is_empty())
            .unwrap_or_default()
    };
    let text = FIELD.replace_all(pattern, |caps: &regex::Captures| match caps[1].trim() {
        "TitleEnglish" => first(&["Original or English title", "Title in English", "Title"]),
        "AuthorEnglish" => first(&["Author's name in English", "Author"]),
        "Date" => Some(first(&["Date"]))
            .filter(|date| !date.is_empty())
            .unwrap_or_else(|| CivilDate::today().format()),
        name => first(&[name]),
    });
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Git repository with `target`: the longest of `configured`, else the nearest one.
fn find_repo(target: &Path, configured: &[String]) -> Option<PathBuf> {
    let mut repos: Vec<PathBuf> = configured
        .iter()
        .map(|path| crate::icons_catalog::plain_path(Path::new(path)))
        .filter(|repo| relative(repo, target).is_some())
        .collect();
    repos.sort_by_key(|repo| std::cmp::Reverse(repo.as_os_str().len()));
    let folder = if target.is_dir() {
        target
    } else {
        target.parent()?
    };
    repos
        .into_iter()
        .chain(folder.ancestors().map(Path::to_path_buf))
        .find(|repo| {
            let args = ["rev-parse", "--is-inside-work-tree"];
            repo.is_dir() && git(repo, &args).is_ok_and(|text| text.trim() == "true")
        })
}

/// Path inside the repository. Windows ignores the case and the kind of slashes.
fn relative(repo: &Path, path: &Path) -> Option<String> {
    let text = |path: &Path| path.to_string_lossy().replace('\\', "/");
    let repo = text(repo).trim_end_matches('/').to_string();
    let path = text(path);
    let (head, tail) = (path.get(..repo.len())?, path.get(repo.len()..)?);
    if head.to_lowercase() != repo.to_lowercase() {
        return None;
    }
    Some(tail.strip_prefix('/')?.to_string())
}

fn git(repo: &Path, args: &[&str]) -> Result<String, String> {
    let output = hidden_command("git")
        .args(args)
        .current_dir(repo)
        .output()
        .map_err(|err| format!("git: {err}"))?;
    let text = [output.stdout, output.stderr]
        .map(|bytes| String::from_utf8_lossy(&bytes).trim().to_string())
        .join("\n");
    if output.status.success() {
        Ok(text.trim().to_string())
    } else {
        Err(text.trim().to_string())
    }
}

/// Commit only `paths`. Other staged files stay staged.
fn commit(repo: &Path, message: &str, paths: &[PathBuf]) -> Result<String, String> {
    let root = git(repo, &["rev-parse", "--show-toplevel"])?;
    let root = Path::new(root.trim());
    let paths: Vec<String> = paths
        .iter()
        .filter(|path| path.exists())
        .filter_map(|path| relative(root, path))
        .collect();
    if paths.is_empty() {
        return Err("No files inside the git repository to commit.".into());
    }
    let with_paths = |head: &[&'static str], text: Option<&str>| {
        let mut args: Vec<String> = head.iter().map(ToString::to_string).collect();
        args.extend(text.map(ToOwned::to_owned));
        args.push("--".into());
        args.extend(paths.iter().cloned());
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        git(root, &args)
    };
    with_paths(&["add"], None)?;
    with_paths(&["commit", "-m"], Some(message))
}

#[derive(Clone, Copy, PartialEq)]
enum Choice {
    Create,
    Copy,
}

struct OfferView {
    repo: Option<PathBuf>,
    message: Entity<InputState>,
    focus: FocusHandle,
    tx: Sender<Choice>,
}

impl Render for OfferView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl OfferView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let has_repo = self.repo.is_some();
        let place = match &self.repo {
            Some(repo) => format!("Repository:\n{}", repo.display()),
            None => "⚠️ Git repository not found for the changed files.".into(),
        };
        let on_key = cx.listener(|this, key: &DialogKey, window, _| match key {
            DialogKey::Accept if this.repo.is_some() => finish(&this.tx, Choice::Create, window),
            DialogKey::Cancel => window.remove_window(),
            _ => {}
        });
        let body = v_flex()
            .w_full()
            .p_3()
            .gap_3()
            .text_sm()
            .text_color(main_text(dark))
            .child("Create a git commit with the suggested commit message?")
            .child(place)
            .child(
                v_flex()
                    .gap_1()
                    .child(div().child("Commit message:"))
                    .child(
                        Input::new(&self.message)
                            .readonly(true)
                            .bg(crate::field_chrome::field_fill(cx)),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("commit-close")
                            .icon(LucideIcon::X)
                            .label("Close")
                            .on_click(|_, window, _| window.remove_window()),
                    )
                    .child(
                        Button::new("commit-copy")
                            .icon(LucideIcon::ClipboardCopy)
                            .label("Copy commit message")
                            .on_click(cx.listener(|this, _, window, _| {
                                finish(&this.tx, Choice::Copy, window);
                            })),
                    )
                    .child(
                        Button::new("commit-create")
                            .primary()
                            .icon(LucideIcon::CircleCheck)
                            .label("Create commit")
                            .disabled(!has_repo)
                            .on_click(cx.listener(|this, _, window, _| {
                                finish(&this.tx, Choice::Create, window);
                            })),
                    ),
            );
        dialog_shell(TITLE, body, 480., &self.focus, on_key, window, cx)
    }
}

/// Show the window with the suggested commit of `paths`.
pub fn open(cx: &mut App, root: &Path, dark: bool, message: String, paths: Vec<PathBuf>) {
    let Some(target) = paths.iter().find(|path| path.exists()).cloned() else {
        return;
    };
    let configured = cfg_list(root, "paths_git");
    cx.spawn(async move |cx| {
        let repo = cx
            .background_executor()
            .spawn(async move { find_repo(&target, &configured) })
            .await;
        cx.update(|cx| ask(cx, dark, repo, message, paths));
    })
    .detach();
}

fn ask(cx: &mut App, dark: bool, repo: Option<PathBuf>, message: String, paths: Vec<PathBuf>) {
    let (tx, rx) = std::sync::mpsc::channel();
    open_dialog_with(cx, dark, TITLE, 640., 260., {
        let (repo, message) = (repo.clone(), message.clone());
        move |focus, window, cx| OfferView {
            repo,
            message: cx.new(|cx| InputState::new(window, cx).default_value(message)),
            focus,
            tx,
        }
    });
    wait_result(cx, rx, move |cx, choice| match (choice, repo) {
        (Some(Choice::Copy), _) => {
            cx.write_to_clipboard(ClipboardItem::new_string(message));
            crate::toast::show(cx, "Commit message copied to Clipboard", 1600, true);
        }
        (Some(Choice::Create), Some(repo)) => {
            cx.spawn(async move |cx| {
                let result = cx
                    .background_executor()
                    .spawn(async move { commit(&repo, &message, &paths) })
                    .await;
                cx.update(|cx| match result {
                    Ok(_) => {
                        crate::toast::show(cx, "✅ Git commit created", 2500, true);
                    }
                    Err(err) => {
                        let text = format!("❌ Git commit failed: {err}");
                        crate::files::show_now(cx, dark, TITLE, text);
                    }
                });
            })
            .detach();
        }
        _ => {}
    });
}

#[cfg(test)]
mod tests {
    use super::{commit, find_repo, git, message, relative};
    use core::prelude::v1::test;
    use std::path::Path;

    #[test]
    fn message_takes_english_names() {
        let values = [
            ("Title", "Дюна"),
            ("Title in English", "Dune"),
            ("Author", "Герберт"),
        ]
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .into();
        assert_eq!(
            message("📖 Book", None, &values).unwrap(),
            "➕ Add book \"Dune\" Герберт"
        );
        assert_eq!(
            message("Other", Some("Add {Title} {Nothing} now"), &values).unwrap(),
            "Add Дюна now"
        );
        assert!(message("Other", None, &values).is_none());
    }

    #[test]
    fn path_is_relative_to_its_repository() {
        let repo = Path::new("D:/Notes");
        assert_eq!(
            relative(repo, Path::new("d:\\notes\\A\\b.md")).as_deref(),
            Some("A/b.md")
        );
        assert!(relative(repo, Path::new("D:/Notes-Lists/a.md")).is_none());
    }

    #[test]
    fn commit_takes_only_its_files() {
        let repo = crate::images::optimize::temp_folder("hsk_commit_test");
        let folder = repo.join("Заметки");
        std::fs::create_dir_all(&folder).unwrap();
        git(&repo, &["init"]).unwrap();
        git(&repo, &["config", "user.name", "Test"]).unwrap();
        git(&repo, &["config", "user.email", "test@example.com"]).unwrap();
        std::fs::write(folder.join("a.md"), "a").unwrap();
        std::fs::write(repo.join("other.md"), "b").unwrap();
        git(&repo, &["add", "other.md"]).unwrap();
        let configured = [repo.to_string_lossy().into_owned()];
        let note = folder.join("a.md");
        assert_eq!(find_repo(&note, &configured), Some(repo.clone()));
        commit(&repo, "➕ Add a", &[note]).unwrap();
        let shown = git(&repo, &["show", "--name-only", "--format=%s", "-z"]).unwrap();
        assert!(shown.contains("➕ Add a") && shown.contains("Заметки/a.md"));
        assert!(!shown.contains("other.md"));
        std::fs::remove_dir_all(&repo).unwrap();
    }
}
