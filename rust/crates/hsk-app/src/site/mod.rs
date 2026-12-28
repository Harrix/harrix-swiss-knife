//! Native Site tray actions — Python `actions/site` parity.

mod blocking;
mod deploy;
mod links;
mod pyssg;

use std::path::{Path, PathBuf};

use gpui_kit::*;
use serde_json::Value;

use crate::dev::dialogs::{self, ChoiceItem, DialogResult};

/// Run one Site catalog action. Returns `false` when `action_id` is not a Site action.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return false;
    };
    let root = harrix_rslib::dev::get_project_root_from(globals.project_root());
    let dark = globals.dark();
    match action_id {
        "OnGenerateStaticSite" => {
            start_generate(cx, root, dark);
            true
        }
        "OnSliceHtmlTemplate" => {
            start_slice(cx, root, dark);
            true
        }
        "OnAddSiteContentSubmodule" => {
            start_add_submodule(cx, root, dark);
            true
        }
        "OnPullSiteSubmodules" => {
            start_pull(cx, root, dark);
            true
        }
        "OnFixSiteArticleLinkTitles" => {
            start_fix_links(cx, root, dark);
            true
        }
        "OnCheckSiteBlocking" => {
            start_blocking(cx, root, dark);
            true
        }
        _ => false,
    }
}

fn start_generate(cx: &mut App, root: PathBuf, dark: bool) {
    let config = load_config(&root);
    let sites = configured_sites(&config);
    let mut items = Vec::new();
    for site in &sites {
        items.push(ChoiceItem {
            label: format!("🌐 {} → {}", site.input, site.output),
            description: String::new(),
        });
    }
    items.push(ChoiceItem {
        label: "📁 Select folders manually...".into(),
        description: String::new(),
    });
    dialogs::open_choice(
        cx,
        dark,
        "Select site configuration",
        "Choose a site from the list or select folders manually:",
        items,
        move |cx, result| {
            let DialogResult::Choice(index) = result else {
                return;
            };
            if index < sites.len() {
                let site = sites[index].clone();
                let config = load_config(&root);
                let theme = resolve_theme_dir(site.theme.as_deref(), &config);
                let icons = resolve_icons_dir(site.icons.as_deref(), &config);
                continue_generate(
                    cx,
                    root.clone(),
                    dark,
                    PathBuf::from(site.input),
                    PathBuf::from(site.output),
                    theme,
                    icons,
                    site.deploy_remote,
                );
                return;
            }
            dialogs::pick_folder(cx, "Select folder with Markdown files", move |cx, md| {
                let Some(md) = md else {
                    return;
                };
                let root = root.clone();
                dialogs::pick_folder(
                    cx,
                    "Select output folder for HTML files",
                    move |cx, html| {
                        let Some(html) = html else {
                            return;
                        };
                        let config = load_config(&root);
                        let theme = resolve_theme_dir(None, &config);
                        let icons = resolve_icons_dir(None, &config);
                        continue_generate(cx, root, dark, md, html, theme, icons, None);
                    },
                );
            });
        },
    );
}

fn continue_generate(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    md_folder: PathBuf,
    html_folder: PathBuf,
    theme_dir: Option<PathBuf>,
    icons_dir: Option<PathBuf>,
    deploy_remote: Option<String>,
) {
    if theme_dir.is_none() {
        dialogs::open_yes_no(
            cx,
            dark,
            "No HTML theme",
            "Theme folder is not set or missing.\n\nWithout a sliced theme, pages will be body HTML fragments (no header/footer/CSS).\n\nSlice a template with `hsk site slice-html-template`, set `paths_sites[].theme` or `path_html_theme` in config.json, then retry.\n\nContinue with fragments only?",
            move |cx, result| {
                if !matches!(result, DialogResult::Yes) {
                    return;
                }
                run_generate(cx, root, dark, md_folder, html_folder, None, icons_dir, deploy_remote);
            },
        );
        return;
    }
    run_generate(
        cx,
        root,
        dark,
        md_folder,
        html_folder,
        theme_dir,
        icons_dir,
        deploy_remote,
    );
}

fn run_generate(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    md_folder: PathBuf,
    html_folder: PathBuf,
    theme_dir: Option<PathBuf>,
    icons_dir: Option<PathBuf>,
    deploy_remote: Option<String>,
) {
    let html_for_deploy = html_folder.clone();
    let (cancel, toast) = crate::toast::begin_countdown(cx, "Generating static site…");
    cx.spawn(async move |cx| {
        let root_job = root.clone();
        let job_cancel = cancel.clone();
        let (ok, text) = cx
            .background_executor()
            .spawn(async move {
                crate::job_cancel::install(&job_cancel);
                let config = load_config(&root_job);
                let opts = pyssg::GenerateOpts {
                    md_folder,
                    html_folder,
                    theme_dir,
                    icons_dir,
                    site_name: cfg_or(&config, "site_name", "harrix.dev"),
                    default_language: cfg_or(&config, "site_default_language", "ru"),
                    site_title: cfg_or(&config, "site_title", "Harrix"),
                    per_page: cfg_i64(&config, "site_per_page", 20),
                    icons_per_page: cfg_i64(&config, "site_icons_per_page", 96),
                    icons_language: cfg_or(&config, "site_icons_language", "en"),
                };
                let result = pyssg::generate_site(&root_job, &opts);
                crate::job_cancel::clear();
                result
            })
            .await;
        let _ = cx.update(|cx| {
            crate::toast::close(cx, toast);
            if cancel.is_cancelled() {
                crate::toast::show(cx, "Cancelled", 1800, true);
                return;
            }
            if ok && deploy::should_offer_deploy(&html_for_deploy, deploy_remote.as_deref()) {
                let generated = text.clone();
                dialogs::open_yes_no(
                    cx,
                    dark,
                    "Deploy site",
                    "Deploy to harrix.dev?",
                    move |cx, result| {
                        if matches!(result, DialogResult::Yes) {
                            let html = html_for_deploy.clone();
                            let remote = deploy_remote.clone();
                            show_bg(cx, dark, "Deploying site…", move || {
                                let mut log = generated;
                                log.push_str("\n\n🚀 Deploying generated site\n");
                                let (deploy_ok, output) =
                                    deploy::deploy_generated_site(&html, remote.as_deref());
                                log.push_str(&output);
                                if deploy_ok {
                                    log.push_str("\n✅ Deploy completed");
                                } else {
                                    log.push_str("\n❌ Deploy failed");
                                }
                                log
                            });
                        } else {
                            show_now(cx, dark, "Generate static site…", generated);
                        }
                    },
                );
            } else {
                show_now(cx, dark, "Generate static site…", text);
            }
        });
    })
    .detach();
}

fn start_slice(cx: &mut App, root: PathBuf, dark: bool) {
    dialogs::pick_folder(
        cx,
        "Select built HTML template folder (dist)",
        move |cx, dist| {
            let Some(dist) = dist else {
                return;
            };
            let config = load_config(&root);
            let default_theme = {
                let configured = cfg_str(&config, "path_html_theme");
                if configured.is_empty() {
                    dist.parent()
                        .map(|parent| parent.join("theme").to_string_lossy().into_owned())
                        .unwrap_or_else(|| "theme".into())
                } else {
                    configured.to_string()
                }
            };
            crate::text_result::prompt_text(
                cx,
                dark,
                "Theme output folder",
                &default_theme,
                move |cx, theme_text| {
                    let theme_text = theme_text.trim();
                    if theme_text.is_empty() {
                        return;
                    }
                    let theme = PathBuf::from(theme_text);
                    let dist = dist.clone();
                    show_bg(cx, dark, "Slice HTML template…", move || {
                        let (ok, text) =
                            pyssg::slice_template(&root, &dist, &theme, "article.html");
                        if ok {
                            text
                        } else if text.trim().is_empty() {
                            "❌ Theme slice failed".into()
                        } else {
                            text
                        }
                    });
                },
            );
        },
    );
}

fn start_add_submodule(cx: &mut App, root: PathBuf, dark: bool) {
    let config = load_config(&root);
    let Some(site_repo) = links::site_repo_from_config(&config) else {
        show_now(
            cx,
            dark,
            "Add site content submodule…",
            "❌ Site repository not found. Set `path_site_repo` in config.json.".into(),
        );
        return;
    };
    let content_root = links::content_root_from_config(&config);
    let choices = content_repo_choices(content_root.as_deref());
    let mut items = vec![ChoiceItem {
        label: "📁 Select folder …".into(),
        description: String::new(),
    }];
    items.extend(choices.iter().map(|folder| ChoiceItem {
        label: format!("📁 {folder}"),
        description: String::new(),
    }));
    if choices.is_empty() {
        pick_content_folder(cx, root, dark, site_repo);
        return;
    }
    dialogs::open_choice(
        cx,
        dark,
        "Folders",
        "📁 Select folder …",
        items,
        move |cx, result| {
            let DialogResult::Choice(index) = result else {
                return;
            };
            if index == 0 {
                pick_content_folder(cx, root.clone(), dark, site_repo.clone());
                return;
            }
            if let Some(folder) = choices.get(index - 1) {
                confirm_add_submodule(
                    cx,
                    dark,
                    site_repo.clone(),
                    PathBuf::from(folder),
                    root.clone(),
                );
            }
        },
    );
}

fn pick_content_folder(cx: &mut App, root: PathBuf, dark: bool, site_repo: PathBuf) {
    dialogs::pick_folder(cx, "Select folder", move |cx, path| {
        if let Some(path) = path {
            confirm_add_submodule(cx, dark, site_repo, path, root);
        }
    });
}

fn confirm_add_submodule(
    cx: &mut App,
    dark: bool,
    site_repo: PathBuf,
    content_folder: PathBuf,
    root: PathBuf,
) {
    let config = load_config(&root);
    let settings = links::site_link_settings_from_config(&config);
    let name = content_folder
        .file_name()
        .and_then(|item| item.to_str())
        .unwrap_or("")
        .to_string();
    let Some(parsed) = links::parse_content_repo_name(&name, &settings) else {
        show_now(
            cx,
            dark,
            "Add site content submodule…",
            format!(
                "❌ Cannot parse content repo name `{name}` (expected `{}-{{section}}[-{{year}}][-{{lang}}]`).",
                settings.site_name
            ),
        );
        return;
    };
    if !content_folder.is_dir() {
        show_now(
            cx,
            dark,
            "Add site content submodule…",
            format!("❌ Not a folder: {}", content_folder.display()),
        );
        return;
    }
    let repo_url = links::github_https_url_for_repo(&name, &settings);
    let relpath = parsed.submodule_relpath(&settings);
    let preview = format!(
        "📂 Site repo: {}\n📁 Content folder: {}\n🔗 URL: {repo_url}\n📌 Path: {relpath}\n▶️ Command: git submodule add {repo_url} {relpath}",
        site_repo.display(),
        content_folder.display()
    );
    dialogs::open_yes_no(
        cx,
        dark,
        "Add site content submodule…",
        &format!(
            "Run in `{}`?\n\ngit submodule add {repo_url} {relpath}",
            site_repo.display()
        ),
        move |cx, result| {
            if !matches!(result, DialogResult::Yes) {
                show_now(
                    cx,
                    dark,
                    "Add site content submodule…",
                    format!("{preview}\nℹ️ Cancelled."),
                );
                return;
            }
            show_bg(cx, dark, "Add site content submodule…", move || {
                let output = harrix_rslib::dev::run_command(
                    &["git", "submodule", "add", &repo_url, &relpath],
                    false,
                    Some(&site_repo),
                    None,
                    None,
                );
                let done = if output.trim().is_empty() {
                    "✅ Done (no output).".into()
                } else {
                    output
                };
                format!("{preview}\n{done}")
            });
        },
    );
}

fn start_pull(cx: &mut App, root: PathBuf, dark: bool) {
    let config = load_config(&root);
    let Some(site_repo) = links::site_repo_from_config(&config) else {
        show_now(
            cx,
            dark,
            "Pull site submodules",
            "❌ Site repository not found. Set `path_site_repo` in config.json.".into(),
        );
        return;
    };
    show_bg(cx, dark, "Pull site submodules", move || {
        let output = harrix_rslib::dev::run_command(
            &[
                "git",
                "submodule",
                "foreach",
                "git",
                "pull",
                "origin",
                "main",
            ],
            false,
            Some(&site_repo),
            None,
            None,
        );
        let done = if output.trim().is_empty() {
            "✅ Done (no output).".into()
        } else {
            output
        };
        format!(
            "📂 Site repo: {}\n▶️ Command: git submodule foreach git pull origin main\n{done}",
            site_repo.display()
        )
    });
}

fn start_fix_links(cx: &mut App, root: PathBuf, dark: bool) {
    pick_from_list(cx, root.clone(), dark, "paths_notes", move |cx, folder| {
        show_bg(cx, dark, "Fix site article link titles in …", move || {
            let config = load_config(&root);
            links::fix_article_link_titles(&folder, &config)
        });
    });
}

fn start_blocking(cx: &mut App, root: PathBuf, dark: bool) {
    crate::text_result::prompt_text(
        cx,
        dark,
        "Check why a site is blocked",
        blocking::default_url(),
        move |cx, text| {
            let url = text.lines().next().unwrap_or("").trim().to_string();
            show_bg(cx, dark, "Checking site…", move || {
                blocking::check_url(&root, &url)
            });
        },
    );
}

#[derive(Clone)]
struct SiteConfig {
    input: String,
    output: String,
    theme: Option<String>,
    icons: Option<String>,
    deploy_remote: Option<String>,
}

fn configured_sites(config: &Value) -> Vec<SiteConfig> {
    config
        .get("paths_sites")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|site| {
                    let input = site.get("input")?.as_str()?.to_string();
                    let output = site.get("output")?.as_str()?.to_string();
                    Some(SiteConfig {
                        input,
                        output,
                        theme: site
                            .get("theme")
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned),
                        icons: site
                            .get("icons")
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned),
                        deploy_remote: site
                            .get("deploy_remote")
                            .and_then(Value::as_str)
                            .map(str::trim)
                            .filter(|value| !value.is_empty())
                            .map(ToOwned::to_owned),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn resolve_theme_dir(theme_value: Option<&str>, config: &Value) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(theme) = theme_value.filter(|value| !value.trim().is_empty()) {
        candidates.push(PathBuf::from(theme));
    }
    let default_theme = cfg_str(config, "path_html_theme");
    if !default_theme.is_empty() {
        candidates.push(PathBuf::from(default_theme));
    }
    for candidate in candidates {
        let theme_dir = candidate.canonicalize().unwrap_or(candidate);
        if theme_dir.join("parts").join("main.html").is_file() {
            return Some(theme_dir);
        }
    }
    None
}

fn resolve_icons_dir(icons_value: Option<&str>, config: &Value) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(icons) = icons_value.filter(|value| !value.trim().is_empty()) {
        candidates.push(PathBuf::from(icons));
    }
    let default_icons = cfg_str(config, "path_vector_icons");
    if !default_icons.is_empty() {
        candidates.push(PathBuf::from(default_icons));
    }
    for candidate in candidates {
        let icons_dir = candidate.canonicalize().unwrap_or(candidate);
        if icons_dir.join("catalog.json").is_file() || icons_dir.join("icons").is_dir() {
            return Some(icons_dir);
        }
        if icons_dir.file_name().and_then(|name| name.to_str()) == Some("icons")
            && icons_dir.is_dir()
        {
            return Some(icons_dir);
        }
    }
    None
}

fn content_repo_choices(content_root: Option<&Path>) -> Vec<String> {
    let Some(root) = content_root.filter(|path| path.is_dir()) else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut folders: Vec<String> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_dir()
                && !path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("")
                    .starts_with('.')
        })
        .map(|path| path.to_string_lossy().into_owned())
        .collect();
    folders.sort();
    folders
}

fn pick_from_list(
    cx: &mut App,
    root: PathBuf,
    dark: bool,
    config_key: &str,
    then: impl FnOnce(&mut App, PathBuf) + 'static,
) {
    let folders = cfg_list(&root, config_key);
    if folders.is_empty() {
        dialogs::pick_folder(cx, "Select folder", move |cx, path| {
            if let Some(path) = path {
                then(cx, path);
            }
        });
        return;
    }
    let mut items = vec![ChoiceItem {
        label: "📁 Select folder …".into(),
        description: String::new(),
    }];
    items.extend(folders.iter().map(|folder| ChoiceItem {
        label: format!("📁 {folder}"),
        description: String::new(),
    }));
    dialogs::open_choice(
        cx,
        dark,
        "Folders",
        "📁 Select folder …",
        items,
        move |cx, result| {
            let DialogResult::Choice(index) = result else {
                return;
            };
            if index == 0 {
                dialogs::pick_folder(cx, "Select folder", move |cx, path| {
                    if let Some(path) = path {
                        then(cx, path);
                    }
                });
                return;
            }
            if let Some(folder) = folders.get(index - 1) {
                then(cx, PathBuf::from(folder));
            }
        },
    );
}

fn load_config(root: &Path) -> Value {
    crate::config::load_app_config(root).unwrap_or(Value::Null)
}

fn cfg_str<'a>(config: &'a Value, key: &str) -> &'a str {
    config.get(key).and_then(Value::as_str).unwrap_or("")
}

fn cfg_or(config: &Value, key: &str, default: &str) -> String {
    let value = cfg_str(config, key);
    if value.is_empty() {
        default.to_string()
    } else {
        value.to_string()
    }
}

fn cfg_i64(config: &Value, key: &str, default: i64) -> i64 {
    config.get(key).and_then(Value::as_i64).unwrap_or(default)
}

fn cfg_list(root: &Path, key: &str) -> Vec<String> {
    load_config(root)
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn show_now(cx: &mut App, dark: bool, title: &str, text: String) {
    crate::text_result::show_text(cx, dark, title, &text);
}

fn show_bg(cx: &mut App, dark: bool, title: &str, job: impl FnOnce() -> String + Send + 'static) {
    crate::bg_jobs::show_text_bg(cx, dark, title, job);
}
