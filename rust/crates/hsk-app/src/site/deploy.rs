//! Commit a generated static site and push it — Python `actions/common/site_deploy.py`.

use std::path::Path;
use std::time::Duration;

use crate::python::proc::{self, CmdOut};

const DEPLOY_BRANCH: &str = "main";
const DEPLOY_COMMIT_MESSAGE: &str = "⬆️ Update generated site";
const DEPLOY_REMOTE_NAME: &str = "production";
const FALLBACK_GIT_EMAIL: &str = "harrix-swiss-knife@local";
const FALLBACK_GIT_NAME: &str = "Harrix Swiss Knife";
const GIT_PUSH_TIMEOUT: Duration = Duration::from_secs(600);
const GIT_TIMEOUT: Duration = Duration::from_secs(120);

/// Return `true` when the action should ask to publish the generated site.
pub fn should_offer_deploy(html_folder: &Path, deploy_remote: Option<&str>) -> bool {
    let remote = deploy_remote.unwrap_or("").trim();
    !remote.is_empty() || is_git_work_tree(html_folder)
}

/// Return `true` when `path` is a Git working tree.
pub fn is_git_work_tree(path: &Path) -> bool {
    if !path.is_dir() {
        return false;
    }
    let (ok, output) = git(
        path,
        &["rev-parse", "--is-inside-work-tree"],
        Duration::from_secs(30),
    );
    ok && output.split_whitespace().any(|part| part == "true")
}

/// Commit generated HTML and push it to the production remote.
pub fn deploy_generated_site(html_folder: &Path, remote_url: Option<&str>) -> (bool, String) {
    let folder = html_folder
        .canonicalize()
        .unwrap_or_else(|_| html_folder.to_path_buf());
    let mut lines = Vec::new();
    let remote = remote_url.unwrap_or("").trim().to_string();

    if !folder.is_dir() {
        return (
            false,
            format!("HTML output folder not found: {}", folder.display()),
        );
    }

    if !is_git_work_tree(&folder) {
        if remote.is_empty() {
            return (false, format!("Not a Git repository: {}", folder.display()));
        }
        if !log_git(
            &mut lines,
            &folder,
            &["init", "-b", DEPLOY_BRANCH],
            GIT_TIMEOUT,
        ) {
            if !log_git(&mut lines, &folder, &["init"], GIT_TIMEOUT) {
                return (false, join_log(&lines));
            }
            if !log_git(
                &mut lines,
                &folder,
                &["checkout", "-b", DEPLOY_BRANCH],
                GIT_TIMEOUT,
            ) {
                return (false, join_log(&lines));
            }
        }
    }

    if !remote.is_empty() {
        if !ensure_remote(&mut lines, &folder, DEPLOY_REMOTE_NAME, &remote) {
            return (false, join_log(&lines));
        }
    } else {
        let (ok, _current) = git(
            &folder,
            &["remote", "get-url", DEPLOY_REMOTE_NAME],
            GIT_TIMEOUT,
        );
        if !ok {
            lines.push(format!(
                "No deploy remote `{DEPLOY_REMOTE_NAME}` configured."
            ));
            return (false, join_log(&lines));
        }
    }

    if !log_git(&mut lines, &folder, &["add", "-A"], GIT_TIMEOUT) {
        return (false, join_log(&lines));
    }

    let (ok, porcelain) = git(&folder, &["status", "--porcelain"], GIT_TIMEOUT);
    if !ok {
        lines.push(porcelain);
        return (false, join_log(&lines));
    }
    if !porcelain.trim().is_empty() {
        ensure_git_identity(&folder);
        if !log_git(
            &mut lines,
            &folder,
            &[
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-m",
                DEPLOY_COMMIT_MESSAGE,
            ],
            GIT_TIMEOUT,
        ) {
            return (false, join_log(&lines));
        }
    } else {
        lines.push("No changes to commit.".into());
    }

    if !log_git(
        &mut lines,
        &folder,
        &["push", "-u", DEPLOY_REMOTE_NAME, DEPLOY_BRANCH],
        GIT_PUSH_TIMEOUT,
    ) {
        return (false, join_log(&lines));
    }
    lines.push(format!(
        "Pushed `{DEPLOY_BRANCH}` to `{DEPLOY_REMOTE_NAME}`."
    ));
    (true, join_log(&lines))
}

fn ensure_git_identity(folder: &Path) {
    let (ok, _output) = git(folder, &["config", "--get", "user.email"], GIT_TIMEOUT);
    if ok {
        return;
    }
    let _ = git(
        folder,
        &["config", "user.email", FALLBACK_GIT_EMAIL],
        GIT_TIMEOUT,
    );
    let _ = git(
        folder,
        &["config", "user.name", FALLBACK_GIT_NAME],
        GIT_TIMEOUT,
    );
}

fn ensure_remote(
    lines: &mut Vec<String>,
    folder: &Path,
    remote_name: &str,
    remote_url: &str,
) -> bool {
    let (ok, current) = git(folder, &["remote", "get-url", remote_name], GIT_TIMEOUT);
    if ok {
        let existing = current
            .trim()
            .lines()
            .last()
            .map(str::trim)
            .unwrap_or("")
            .to_string();
        if existing == remote_url {
            lines.push(format!(
                "Remote `{remote_name}` already points to {remote_url}"
            ));
            return true;
        }
        return log_git(
            lines,
            folder,
            &["remote", "set-url", remote_name, remote_url],
            GIT_TIMEOUT,
        );
    }
    log_git(
        lines,
        folder,
        &["remote", "add", remote_name, remote_url],
        GIT_TIMEOUT,
    )
}

fn git(folder: &Path, args: &[&str], timeout: Duration) -> (bool, String) {
    let mut argv = Vec::with_capacity(args.len() + 1);
    argv.push("git".to_string());
    argv.extend(args.iter().map(|item| (*item).to_string()));
    let out: CmdOut = proc::run_argv(
        "git",
        &argv[1..],
        Some(folder),
        &[
            ("GIT_TERMINAL_PROMPT", "0"),
            ("GIT_SSH_COMMAND", "ssh -o BatchMode=yes"),
        ],
        &[],
        timeout,
    );
    (out.ok, out.text.trim().to_string())
}

fn join_log(parts: &[String]) -> String {
    parts
        .iter()
        .map(|part| part.trim())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn log_git(lines: &mut Vec<String>, folder: &Path, args: &[&str], timeout: Duration) -> bool {
    let (ok, output) = git(folder, args, timeout);
    let mut label = String::from("git");
    for arg in args {
        label.push(' ');
        label.push_str(arg);
    }
    if output.is_empty() {
        lines.push(label);
    } else {
        lines.push(format!("{label}\n{output}"));
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn git_ok(cwd: &Path, args: &[&str]) {
        let status = Command::new("git")
            .args(args)
            .current_dir(cwd)
            .status()
            .expect("git");
        assert!(status.success(), "git {args:?}");
    }

    #[test]
    fn should_offer_deploy_with_remote_or_git() {
        if Command::new("git").arg("--version").status().is_err() {
            return;
        }
        let root =
            std::env::temp_dir().join(format!("hsk-site-deploy-offer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let empty = root.join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        assert!(!should_offer_deploy(&empty, None));
        assert!(should_offer_deploy(
            &empty,
            Some("root@127.0.0.1:/var/git/site.git")
        ));
        let repo = root.join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        git_ok(&repo, &["init", "-b", "main"]);
        assert!(should_offer_deploy(&repo, None));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn deploy_generated_site_commits_and_pushes_temp_remote() {
        if Command::new("git").arg("--version").status().is_err() {
            return;
        }
        let root = std::env::temp_dir().join(format!("hsk-site-deploy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let site = root.join("site");
        std::fs::create_dir_all(&site).unwrap();
        std::fs::write(site.join("index.html"), "<h1>Hello</h1>\n").unwrap();
        let bare = root.join("remote.git");
        git_ok(&root, &["init", "--bare", bare.to_str().unwrap()]);
        let (ok, log) = deploy_generated_site(&site, Some(bare.to_str().unwrap()));
        assert!(ok, "{log}");
        assert!(log.contains("Pushed"), "{log}");
        let clone = root.join("clone");
        git_ok(
            &root,
            &["clone", bare.to_str().unwrap(), clone.to_str().unwrap()],
        );
        assert_eq!(
            std::fs::read_to_string(clone.join("index.html"))
                .unwrap()
                .replace("\r\n", "\n"),
            "<h1>Hello</h1>\n"
        );
        let (ok, log) = deploy_generated_site(&site, Some(bare.to_str().unwrap()));
        assert!(ok, "{log}");
        assert!(log.contains("No changes to commit."), "{log}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
