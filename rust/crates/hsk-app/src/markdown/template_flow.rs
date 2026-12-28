//! Steps around the template form: AI screenshot, choosing an entry, saving, commit.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui_kit::*;

use super::template::{TemplateField, Values};
use super::template_form::{self, FormRequest};
use super::template_records::{self, Autofill};
use super::template_save::{Answer, Entry, Layout, Saved, TemplateSpec};
use super::{commit_offer, new_note, template_ai};
use crate::dialog_parts::{open_list, open_message, ChoiceItem};
use crate::files::{load_config, show_now};

/// Open the form of a new entry. `values` come from AI.
pub fn open_new(cx: &mut App, root: PathBuf, dark: bool, name: String, values: Option<Values>) {
    let mut spec = match TemplateSpec::load(&root, &name) {
        Ok(spec) => spec,
        Err(err) => return show_now(cx, dark, &name, err),
    };
    let autofill = template_records::prepare(&mut spec);
    let spec = Rc::new(spec);
    let browser = spec.allows_edit().then(|| {
        let reader = Rc::clone(&spec);
        let read: template_form::LoadEntry = Rc::new(move |entry| reader.entry_values(entry));
        (spec.entries(), read)
    });
    let request = FormRequest {
        title: name,
        values,
        browser,
        autofill,
        ..base_request(&spec)
    };
    template_form::open(cx, dark, request, move |cx, answer| {
        save(cx, dark, &spec, answer);
    });
}

fn base_request(spec: &Rc<TemplateSpec>) -> FormRequest {
    let checked = Rc::clone(spec);
    FormRequest {
        root: spec.root.clone(),
        fields: spec.fields.clone(),
        links: spec.links(),
        check: Some(Rc::new(move |answer| {
            checked.check(&answer.values, answer.entry.as_ref())
        })),
        autofill: Autofill::None,
        ..Default::default()
    }
}

/// Capture a screen region, let AI read it, and open the filled form.
pub fn open_from_screenshot(cx: &mut App, root: PathBuf, dark: bool, name: String) {
    let spec = match TemplateSpec::load(&root, &name) {
        Ok(spec) => spec,
        Err(err) => return show_now(cx, dark, &name, err),
    };
    let defaults: Values = spec
        .fields
        .iter()
        .map(|field| (field.name.clone(), field.default_text()))
        .collect();
    let fields: Vec<TemplateField> = template_ai::candidates(&spec.fields, &defaults);
    if fields.is_empty() {
        return open_message(cx, dark, "Fill with AI", template_ai::NO_FIELDS);
    }
    crate::screenshot::capture_image(cx, move |cx, png| {
        let Some(png) = png else {
            return;
        };
        let images = vec![(png, "image/png".to_string())];
        let (form_root, name) = (root.clone(), name.clone());
        let then = move |cx: &mut App, result: Option<Result<Values, String>>| match result {
            None => {}
            Some(Ok(values)) => open_new(cx, form_root, dark, name, Some(values)),
            Some(Err(err)) => open_message(cx, dark, "BotHub Error", &err),
        };
        let text = String::new();
        template_ai::request(cx, root.clone(), fields.clone(), text, images, then);
    });
}

/// Choose a template, then an entry, and edit it.
pub fn open_edit(cx: &mut App, root: PathBuf, dark: bool) {
    let config = load_config(&root);
    let names: Vec<String> = config
        .get("markdown_templates")
        .and_then(|templates| templates.as_object())
        .map(|templates| templates.keys().cloned().collect())
        .unwrap_or_default();
    if names.is_empty() {
        let text = "❌ No markdown templates configured in config.json";
        return show_now(cx, dark, "Edit from template", text.into());
    }
    let prompt = "Choose a template to edit:";
    let items = names.iter().map(|name| item(name.clone())).collect();
    open_list(
        cx,
        dark,
        "Select Template",
        prompt,
        items,
        0,
        move |cx, index| {
            if let Some(name) = index.and_then(|index| names.get(index)) {
                choose_entry(cx, &root, dark, name);
            }
        },
    );
}

fn item(label: String) -> ChoiceItem {
    ChoiceItem {
        label,
        description: String::new(),
    }
}

fn choose_entry(cx: &mut App, root: &Path, dark: bool, name: &str) {
    let title = format!("Edit {name}");
    let spec = match TemplateSpec::load(root, name) {
        Ok(spec) => Rc::new(spec),
        Err(err) => return show_now(cx, dark, &title, err),
    };
    let Some(target) = spec.target() else {
        return show_now(cx, dark, &title, spec.no_target());
    };
    let city_note = spec.layout() == Layout::CityNote;
    let entries = spec.entries();
    if entries.is_empty() {
        let text = if city_note {
            format!("❌ No notes found under {}", target.display())
        } else {
            let file = spec.target_file().unwrap_or(target);
            let problem = if file.is_file() {
                "No entries matching template heading level found in"
            } else {
                "Target file not found:"
            };
            format!("❌ {problem} {}", file.display())
        };
        return show_now(cx, dark, &title, text);
    }
    let items = entries
        .iter()
        .map(|entry| {
            item(if city_note {
                format!("{} / {}", entry.group, entry.label)
            } else {
                entry.label.clone()
            })
        })
        .collect();
    let prompt = "Choose an entry to edit:";
    open_list(
        cx,
        dark,
        "Select Entry",
        prompt,
        items,
        0,
        move |cx, index| {
            if let Some(entry) = index.and_then(|index| entries.into_iter().nth(index)) {
                edit_entry(cx, dark, title, spec, entry);
            }
        },
    );
}

fn edit_entry(cx: &mut App, dark: bool, title: String, spec: Rc<TemplateSpec>, entry: Entry) {
    let Some(values) = spec.entry_values(&entry) else {
        let text = "❌ Selected entry does not match the template structure.";
        return show_now(cx, dark, &title, format!("{text}\n\n{}", entry.label));
    };
    let request = FormRequest {
        title,
        values: Some(values),
        entry: Some(entry),
        ..base_request(&spec)
    };
    template_form::open(cx, dark, request, move |cx, answer| {
        save(cx, dark, &spec, answer);
    });
}

/// Save in the background: optimization of images takes time.
fn save(cx: &mut App, dark: bool, spec: &TemplateSpec, answer: Answer) {
    let spec = spec.clone();
    let title = spec.name.clone();
    crate::bg_jobs::begin();
    let (cancel, toast) = crate::toast::begin_countdown(cx, &format!("Saving {title}…"));
    cx.spawn(async move |cx| {
        let job = spec.clone();
        let result = cx
            .background_executor()
            .spawn(async move {
                crate::job_cancel::install(&cancel);
                let result = match &answer.entry {
                    Some(entry) => job.save_edit(entry, &answer),
                    None => job.save_new(&answer),
                };
                crate::job_cancel::clear();
                result
            })
            .await;
        cx.update(|cx| {
            crate::toast::close(cx, toast);
            // Even a cancelled saving is reported: the window has the entered text.
            match result {
                Ok(saved) => report(cx, dark, &spec, saved),
                Err(err) => show_now(cx, dark, &title, err),
            }
        });
        crate::bg_jobs::end();
    })
    .detach();
}

fn report(cx: &mut App, dark: bool, spec: &TemplateSpec, saved: Saved) {
    if let Some(note) = &saved.note {
        new_note::open_editor(cx, dark, &spec.root, "vscode_workspace_notes", note);
    }
    let pattern = spec.setting("commit_message_template");
    let message = commit_offer::message(&spec.name, pattern, &saved.values);
    let folder = saved.note.as_deref().and_then(Path::parent);
    crate::text_result::show_result(
        cx,
        dark,
        &spec.name,
        &saved.report,
        folder.map(Path::to_path_buf),
    );
    if let Some(message) = message.filter(|_| !saved.commit_paths.is_empty()) {
        commit_offer::open(cx, &spec.root, dark, message, saved.commit_paths);
    }
}
