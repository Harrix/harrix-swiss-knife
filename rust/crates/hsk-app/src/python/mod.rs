//! Native Python tray actions — Python `actions/python` parity.

mod changed;
mod check;
mod format;
pub(crate) mod proc;
mod scaffold;

use std::path::{Path, PathBuf};

use gpui_kit::*;
use serde_json::Value;

use crate::files::{cfg_list, load_config, pick_listed_folder, pick_listed_folder_with};
use crate::files::{show_bg, start_folder};

const ONLY_CHANGED: &str = "Only changed files (Git)";

/// Run one Python catalog action. Returns `false` when `action_id` is not a Python action.
pub fn run(cx: &mut App, action_id: &str) -> bool {
    let Some(globals) = cx.try_global::<crate::AppGlobals>() else {
        return false;
    };
    let root = harrix_rslib::dev::get_project_root_from(globals.project_root());
    let dark = globals.dark();
    match action_id {
        "OnHarrixCheckPython" => {
            pick_project(cx, &root, dark, move |cx, folder, only_changed| {
                show_bg(cx, dark, "Harrix PY check in …", move || {
                    check::harrix_check_python(&folder, only_changed)
                });
            });
        }
        "OnCheckPythonProject" => {
            pick_project(cx, &root, dark, move |cx, folder, only_changed| {
                show_bg(cx, dark, "Full PY check in …", move || {
                    check::check_python_project(&folder, only_changed)
                });
            });
        }
        "OnCheckPythonProjects" => {
            show_bg(cx, dark, "Full PY check all projects", move || {
                check::check_python_projects(&root)
            });
        }
        "OnSortRuffFmtPythonCode" => start_format(cx, root, dark, false),
        "OnSortRuffFmtDocsPythonCode" => start_format(cx, root, dark, true),
        "OnNewUvLibrary" => start_uv_create(cx, root, dark, &LIBRARY),
        "OnNewUvProject" => start_uv_create(cx, root, dark, &PROJECT),
        "OnNewUvNotebook" => start_uv_create(cx, root, dark, &NOTEBOOK),
        "OnPublishPythonLibrary" => start_publish(cx, root, dark),
        _ => return false,
    }
    true
}

fn start_format(cx: &mut App, root: PathBuf, dark: bool, docs: bool) {
    let title = if docs {
        "Ruff sort, ruff format, sort, make docs PY in …"
    } else {
        "Ruff sort, ruff format, sort PY in …"
    };
    pick_project(cx, &root.clone(), dark, move |cx, folder, only_changed| {
        show_bg(cx, dark, title, move || {
            format::format_and_sort(&root, &folder, docs, only_changed)
        });
    });
}

/// What to create with uv and how to ask about it.
struct UvKind {
    action: &'static str,
    title: &'static str,
    label: &'static str,
    pattern_key: &'static str,
    create: fn(&Path, &Path, &str) -> String,
}

static LIBRARY: UvKind = UvKind {
    action: "New uv library in …",
    title: "Library name",
    label: "Enter the name of the library (English, without spaces):",
    pattern_key: "start_pattern_py_projects",
    create: scaffold::create_library,
};

static PROJECT: UvKind = UvKind {
    action: "New uv project in …",
    title: "Project name",
    label: "Enter the name of the project (English, without spaces):",
    pattern_key: "start_pattern_py_projects",
    create: scaffold::create_project,
};

static NOTEBOOK: UvKind = UvKind {
    action: "New uv notebook in …",
    title: "Notebook name",
    label: "Enter the name of the notebook project (English, without spaces):",
    pattern_key: "start_pattern_jupyter_notebooks",
    create: scaffold::create_notebook,
};

fn start_uv_create(cx: &mut App, root: PathBuf, dark: bool, kind: &'static UvKind) {
    let folders = cfg_list(&root, "paths_python_project_creation");
    let start = start_folder(&root, "path_github");
    pick_listed_folder(cx, dark, folders, start, move |cx, folder| {
        let pattern = cfg_text(&root, kind.pattern_key);
        let parent = folder.clone();
        crate::name_prompt::ask(
            cx,
            dark,
            kind.title,
            kind.label,
            move || scaffold::auto_name(&parent, &pattern),
            harrix_rslib::py::validate_uv_project_name,
            move |cx, name| {
                show_bg(cx, dark, kind.action, move || {
                    (kind.create)(&root, &folder, &name)
                });
            },
        );
    });
}

fn start_publish(cx: &mut App, root: PathBuf, dark: bool) {
    let folders = cfg_list(&root, "paths_python_libraries");
    let start = start_folder(&root, "path_github");
    pick_listed_folder(cx, dark, folders, start, move |cx, folder| {
        let token = cfg_text(&root, "pypi_token");
        if !token.is_empty() {
            publish(cx, dark, folder, token);
            return;
        }
        crate::text_result::prompt_sentence(
            cx,
            dark,
            "PyPI token",
            "Enter the token of the project in PyPI:",
            &format!("pypi-{}", "Aa".repeat(88)),
            move |cx, token| publish(cx, dark, folder, token.trim().to_string()),
        );
    });
}

fn publish(cx: &mut App, dark: bool, folder: PathBuf, token: String) {
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    show_bg(cx, dark, &format!("Build and publish {name}"), move || {
        scaffold::publish_library(&folder, &token)
    });
}

/// Choose a Python project and whether to look only at its changed files.
fn pick_project(
    cx: &mut App,
    root: &Path,
    dark: bool,
    then: impl FnOnce(&mut App, PathBuf, bool) + 'static,
) {
    let folders = cfg_list(root, "paths_python_projects");
    let start = start_folder(root, "path_github");
    pick_listed_folder_with(cx, dark, folders, start, Some(ONLY_CHANGED), then);
}

fn cfg_text(root: &Path, key: &str) -> String {
    load_config(root)
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}
