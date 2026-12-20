//! Native Python tray actions — Python `actions/python` parity.

mod check;
mod format;
pub(crate) mod proc;
mod scaffold;

use std::path::{Path, PathBuf};

use gpui_kit::*;
use serde_json::Value;

use crate::dev::dialogs::{self, ChoiceItem, DialogResult};

/// Run one Python catalog action. Returns `false` when `action_id` is not a Python action.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return false;
    };
    let root = harrix_rslib::dev::get_project_root_from(globals.project_root());
    let dark = globals.dark();
    match action_id {
        "OnHarrixCheckPython" => {
            pick_project_folder(
                cx,
                root,
                dark,
                "paths_python_projects",
                move |cx, folder| {
                    show_bg(cx, dark, "Harrix PY check in …", move || {
                        check::harrix_check_python(&folder).0
                    });
                },
            );
            true
        }
        "OnCheckPythonProject" => {
            pick_project_folder(
                cx,
                root,
                dark,
                "paths_python_projects",
                move |cx, folder| {
                    show_bg(cx, dark, "Full PY check in …", move || {
                        check::check_python_project(&folder)
                    });
                },
            );
            true
        }
        "OnCheckPythonProjects" => {
            show_bg(cx, dark, "Full PY check all projects", move || {
                check::check_python_projects(&root)
            });
            true
        }
        "OnSortRuffFmtPythonCode" => {
            pick_project_folder(
                cx,
                root.clone(),
                dark,
                "paths_python_projects",
                move |cx, folder| {
                    let root = root.clone();
                    show_bg(
                        cx,
                        dark,
                        "Ruff sort, ruff format, sort PY in …",
                        move || format::format_and_sort(&root, &folder, false),
                    );
                },
            );
            true
        }
        "OnSortRuffFmtDocsPythonCode" => {
            pick_project_folder(
                cx,
                root.clone(),
                dark,
                "paths_python_projects",
                move |cx, folder| {
                    let root = root.clone();
                    show_bg(
                        cx,
                        dark,
                        "Ruff sort, ruff format, sort, make docs PY in …",
                        move || format::format_and_sort(&root, &folder, true),
                    );
                },
            );
            true
        }
        "OnNewUvLibrary" => {
            start_uv_create(cx, root, dark, UvKind::Library);
            true
        }
        "OnNewUvProject" => {
            start_uv_create(cx, root, dark, UvKind::Project);
            true
        }
        "OnNewUvNotebook" => {
            start_uv_create(cx, root, dark, UvKind::Notebook);
            true
        }
        "OnPublishPythonLibrary" => {
            start_publish(cx, root, dark);
            true
        }
        _ => false,
    }
}

#[derive(Clone, Copy)]
enum UvKind {
    Library,
    Project,
    Notebook,
}

fn start_uv_create(cx: &mut App, root: PathBuf, dark: bool, kind: UvKind) {
    pick_project_folder(
        cx,
        root.clone(),
        dark,
        "paths_python_project_creation",
        move |cx, folder| {
            let config = load_config(&root);
            let pattern_key = match kind {
                UvKind::Notebook => "start_pattern_jupyter_notebooks",
                _ => "start_pattern_py_projects",
            };
            let pattern = cfg_str(&config, pattern_key);
            let default_name = scaffold::auto_name(&folder, pattern);
            let (title, prompt) = match kind {
                UvKind::Library => (
                    "Library name",
                    "Enter the name of the library (English, without spaces):",
                ),
                UvKind::Project => (
                    "Project name",
                    "Enter the name of the project (English, without spaces):",
                ),
                UvKind::Notebook => (
                    "Notebook name",
                    "Enter the name of the notebook project (English, without spaces):",
                ),
            };
            prompt_validated_name(cx, dark, title, prompt, &default_name, move |cx, name| {
                let root = root.clone();
                let folder = folder.clone();
                let job_title = match kind {
                    UvKind::Library => "New uv library in …",
                    UvKind::Project => "New uv project in …",
                    UvKind::Notebook => "New uv notebook in …",
                };
                show_bg(cx, dark, job_title, move || match kind {
                    UvKind::Library => scaffold::create_library(&root, &folder, &name),
                    UvKind::Project => scaffold::create_project(&root, &folder, &name),
                    UvKind::Notebook => scaffold::create_notebook(&root, &folder, &name),
                });
            });
        },
    );
}

fn start_publish(cx: &mut App, root: PathBuf, dark: bool) {
    pick_project_folder(
        cx,
        root.clone(),
        dark,
        "paths_python_libraries",
        move |cx, folder| {
            let config = load_config(&root);
            let token = cfg_str(&config, "pypi_token").to_string();
            if !token.is_empty() {
                let library_name = folder
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("library")
                    .to_string();
                show_bg(
                    cx,
                    dark,
                    &format!("Build and publish {library_name}"),
                    move || scaffold::publish_library(&folder, &token),
                );
                return;
            }
            crate::text_result::prompt_text(
                cx,
                dark,
                "PyPI token",
                &format!("pypi-{}", "Aa".repeat(88)),
                move |cx, token| {
                    let token = token.trim().to_string();
                    if token.is_empty() {
                        return;
                    }
                    let library_name = folder
                        .file_name()
                        .and_then(|name| name.to_str())
                        .unwrap_or("library")
                        .to_string();
                    show_bg(
                        cx,
                        dark,
                        &format!("Build and publish {library_name}"),
                        move || scaffold::publish_library(&folder, &token),
                    );
                },
            );
        },
    );
}

fn prompt_validated_name(
    cx: &mut App,
    dark: bool,
    title: &str,
    prompt: &str,
    default_name: &str,
    then: impl FnOnce(&mut App, String) + 'static,
) {
    let title = title.to_string();
    let _ = prompt;
    crate::text_result::prompt_text(cx, dark, &title.clone(), default_name, move |cx, name| {
        let name = name.trim().to_string();
        if name.is_empty() {
            return;
        }
        if let Some(error) = harrix_rslib::py::validate_uv_project_name(&name) {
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
