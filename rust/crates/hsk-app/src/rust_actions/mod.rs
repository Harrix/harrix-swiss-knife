//! Native Rust/Cargo tray actions — Python `actions/rust` parity.

mod cargo;

use std::path::{Path, PathBuf};

use gpui_kit::*;
use serde_json::Value;

use crate::dev::dialogs::{self, ChoiceItem, DialogResult};

/// Run one Rust catalog action. Returns `false` when `action_id` is not a Rust action.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return false;
    };
    let root = harrix_rslib::dev::get_project_root_from(globals.project_root());
    let dark = globals.dark();
    match action_id {
        "OnFormatRustCode" => {
            pick_project_folder(cx, root, dark, "paths_rust_projects", move |cx, folder| {
                show_bg(cx, dark, "Format Rust code in …", move || {
                    if !cargo::is_rust_project(&folder) {
                        return format!(
                            "❌ {} is not a Cargo project (no Cargo.toml)",
                            folder.display()
                        );
                    }
                    cargo::format_rust_project(&folder)
                });
            });
            true
        }
        "OnCheckRustProject" => {
            pick_project_folder(cx, root, dark, "paths_rust_projects", move |cx, folder| {
                show_bg(cx, dark, "Check Rust code in …", move || {
                    if !cargo::is_rust_project(&folder) {
                        return format!(
                            "❌ {} is not a Cargo project (no Cargo.toml)",
                            folder.display()
                        );
                    }
                    cargo::check_rust_project(&folder)
                });
            });
            true
        }
        "OnCheckRustProjects" => {
            show_bg(cx, dark, "Check all Rust projects", move || {
                cargo::check_rust_projects(&root)
            });
            true
        }
        "OnDocsRust" => {
            pick_project_folder(cx, root, dark, "paths_rust_projects", move |cx, folder| {
                show_bg(cx, dark, "Build Rust docs in …", move || {
                    if !cargo::is_rust_project(&folder) {
                        return format!(
                            "❌ {} is not a Cargo project (no Cargo.toml)",
                            folder.display()
                        );
                    }
                    cargo::build_rust_docs(&folder)
                });
            });
            true
        }
        "OnNewCargoLibrary" => {
            start_cargo_create(cx, root, dark, true);
            true
        }
        "OnNewCargoProject" => {
            start_cargo_create(cx, root, dark, false);
            true
        }
        _ => false,
    }
}

fn start_cargo_create(cx: &mut App, root: PathBuf, dark: bool, library: bool) {
    pick_project_folder(
        cx,
        root.clone(),
        dark,
        "paths_rust_project_creation",
        move |cx, folder| {
            let config = load_config(&root);
            let pattern = {
                let value = cfg_str(&config, "start_pattern_rust_projects");
                if value.is_empty() {
                    "rust-project-"
                } else {
                    value
                }
            };
            let default_name = cargo::auto_name(&folder, pattern);
            let (title, job_title) = if library {
                ("Library name", "New cargo library in …")
            } else {
                ("Project name", "New cargo project in …")
            };
            prompt_validated_name(cx, dark, title, &default_name, move |cx, name| {
                let root = root.clone();
                let folder = folder.clone();
                show_bg(cx, dark, job_title, move || {
                    cargo::create_cargo_project(&root, &folder, &name, library)
                });
            });
        },
    );
}

fn prompt_validated_name(
    cx: &mut App,
    dark: bool,
    title: &str,
    default_name: &str,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    let title = title.to_string();
    crate::text_result::prompt_text(cx, dark, &title.clone(), default_name, move |cx, name| {
        let name = name.trim().to_string();
        if name.is_empty() {
            return;
        }
        if let Some(error) = cargo::validate_cargo_package_name(&name) {
            show_now(cx, dark, &title, format!("❌ {error}"));
            return;
        }
        then(cx, name);
    });
}

fn pick_project_folder(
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
    let title = title.to_string();
    cx.spawn(async move |cx| {
        let text = cx.background_executor().spawn(async move { job() }).await;
        let _ = cx.update(|cx| crate::text_result::show_text(cx, dark, &title, &text));
    })
    .detach();
}
