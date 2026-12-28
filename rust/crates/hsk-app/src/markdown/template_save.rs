//! Where filled templates live: paths, images, inserting, and editing of entries.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use harrix_rslib::md;
use regex::Regex;
use serde_json::Value;

use super::template::{self, TemplateField, Values, LINK_NOTE_NAME, LINK_SUBFOLDERS};
use crate::soft_calendar::CivilDate;

static TOC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<details>.*?</details>").expect("toc"));
static ANY_YEAR_HEADING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^#+ \d{4}").expect("year heading"));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// `{target}/{city}/{note}/{note}.md`.
    CityNote,
    /// One file with `## year` sections.
    SingleFile,
    /// `{target}/{year}/{year}.md`.
    YearFile,
}

/// Template with its settings from `config.json`.
#[derive(Clone)]
pub struct TemplateSpec {
    pub root: PathBuf,
    pub name: String,
    pub text: String,
    pub fields: Vec<TemplateField>,
    config: Value,
}

/// Existing entry that can be loaded into the form.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub group: String,
    pub label: String,
    pub path: PathBuf,
    /// Place and text of the block. A city note is a whole file.
    block: Option<(usize, String)>,
}

/// Image of a form field.
#[derive(Clone, Debug)]
pub struct ImageItem {
    pub path: PathBuf,
    /// Link of an image that is in the note already.
    pub note_path: Option<String>,
}

/// Images of one field with the name for new files.
#[derive(Clone, Debug, Default)]
pub struct ImageSet {
    pub base: String,
    pub items: Vec<ImageItem>,
    pub removed: Vec<PathBuf>,
}

/// Everything entered in the form.
#[derive(Clone, Default)]
pub struct Answer {
    pub values: Values,
    pub images: HashMap<String, ImageSet>,
    pub entry: Option<Entry>,
}

/// Result of saving.
pub struct Saved {
    /// `None` when the template has no `path_target`.
    pub note: Option<PathBuf>,
    /// What a commit of the new entry contains.
    pub commit_paths: Vec<PathBuf>,
    pub report: String,
    pub values: Values,
}

impl TemplateSpec {
    pub fn load(root: &Path, name: &str) -> Result<Self, String> {
        let app = crate::files::load_config(root);
        let config = app
            .get("markdown_templates")
            .and_then(|templates| templates.get(name))
            .cloned()
            .ok_or("❌ No markdown templates configured in config.json")?;
        let file = config
            .get("template_file")
            .and_then(Value::as_str)
            .filter(|file| !file.trim().is_empty())
            .ok_or_else(|| format!("❌ Template file not specified for '{name}'"))?;
        let (text, _) = md::read_note(root.join(file))
            .map_err(|_| format!("❌ Template file not found: {file}"))?;
        let text = text.trim_start_matches('\u{feff}').trim().to_string();
        let fields = template::parse_template(&text);
        if fields.is_empty() {
            return Err(format!("❌ No fields found in template: {file}"));
        }
        let mut spec = Self {
            root: root.to_path_buf(),
            name: name.to_string(),
            text,
            fields,
            config,
        };
        spec.fill_subfolder_options();
        Ok(spec)
    }

    /// Text setting of the template.
    pub fn setting(&self, key: &str) -> Option<&str> {
        self.config
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
    }

    fn flag(&self, key: &str) -> Option<bool> {
        self.config.get(key).and_then(Value::as_bool)
    }

    pub fn allows_edit(&self) -> bool {
        self.flag("edit_existing").unwrap_or(false)
    }

    pub fn target(&self) -> Option<PathBuf> {
        self.setting("path_target").map(|path| {
            crate::icons_catalog::plain_path(Path::new(path.trim_end_matches(['/', '\\'])))
        })
    }

    pub fn layout(&self) -> Layout {
        if self.setting("path_layout") == Some("city_note") {
            Layout::CityNote
        } else if self.target().is_some_and(|path| has_md_extension(&path)) {
            Layout::SingleFile
        } else {
            Layout::YearFile
        }
    }

    /// Links for the header of the form as `(label, url)`.
    pub fn links(&self) -> Vec<(String, String)> {
        let items = self.config.get("dialog_links").and_then(Value::as_array);
        items
            .into_iter()
            .flatten()
            .filter_map(|item| {
                let text = |key: &str| item.get(key).and_then(Value::as_str).map(str::trim);
                let url = item.as_str().map(str::trim).or_else(|| text("url"))?;
                let label = text("label").filter(|label| !label.is_empty());
                (!url.is_empty()).then(|| (label.unwrap_or(url).to_string(), url.to_string()))
            })
            .collect()
    }

    fn fill_subfolder_options(&mut self) {
        let Some(target) = self.target() else {
            return;
        };
        let folders = subfolders(&target);
        for field in &mut self.fields {
            if field.has_link(LINK_SUBFOLDERS) && matches!(field.kind.as_str(), "line" | "combobox")
            {
                field.kind = "combobox".into();
                field.options.clone_from(&folders);
            }
        }
    }

    /// `Some(max side)` when new images must be optimized.
    fn image_settings(&self) -> Option<Option<i32>> {
        let images = || self.fields.iter().filter(|field| field.is_images());
        if images().any(|field| field.optimize) {
            return Some(images().filter_map(|field| field.max_size).max());
        }
        self.flag("image_optimize").unwrap_or(false).then(|| {
            let size = self.config.get("image_max_size").and_then(Value::as_i64);
            size.and_then(|size| i32::try_from(size).ok())
        })
    }

    /// Names of the fields with the city and the note name.
    fn city_fields(&self) -> (String, String) {
        let name = |link: &str, key: &str, fallback: &str| {
            let field = self.fields.iter().find(|field| field.has_link(link));
            field.map_or_else(
                || self.setting(key).unwrap_or(fallback).to_string(),
                |field| field.name.clone(),
            )
        };
        (
            name(LINK_SUBFOLDERS, "path_city_field", "City"),
            name(LINK_NOTE_NAME, "path_note_name_field", "Title"),
        )
    }

    fn city_note_path(&self, values: &Values) -> Result<PathBuf, String> {
        let target = self.target().ok_or_else(|| self.no_target())?;
        let (city_field, name_field) = self.city_fields();
        let value = |name: &str| values.get(name).map_or("", String::as_str);
        let city = safe_name(value(&city_field));
        let name = safe_name(value(&name_field));
        for (field, text) in [(&city_field, &city), (&name_field, &name)] {
            if text.is_empty() {
                return Err(format!(
                    "❌ Field '{field}' is required for city_note layout."
                ));
            }
        }
        let stem = super::new_note::file_stem(&name);
        Ok(md::named_note_md_path(target.join(city), &stem))
    }

    pub fn no_target(&self) -> String {
        format!("❌ path_target is not configured for '{}'", self.name)
    }

    /// File that gets new entries.
    pub fn target_file(&self) -> Option<PathBuf> {
        let target = self.target()?;
        Some(match self.layout() {
            Layout::SingleFile => md::resolve_md_path(&target),
            _ => md::note_md_path(&target, &this_year()),
        })
    }

    /// Find a problem while the form is still open, so nothing typed is lost.
    pub fn check(&self, values: &Values, entry: Option<&Entry>) -> Result<(), String> {
        if self.layout() != Layout::CityNote || self.target().is_none() {
            return Ok(());
        }
        let path = self.city_note_path(values)?;
        if entry.is_none() && path.exists() {
            return Err(format!(
                "❌ Entry already exists: {}. Use Edit existing entry.",
                path.display()
            ));
        }
        Ok(())
    }

    /// Entries for editing: all of them for a city template, else those of the target file.
    pub fn entries(&self) -> Vec<Entry> {
        let Some(target) = self.target() else {
            return Vec::new();
        };
        if self.layout() != Layout::CityNote {
            return self
                .target_file()
                .map(|file| self.file_entries(&file))
                .unwrap_or_default();
        }
        let mut entries = Vec::new();
        for city in subfolders(&target) {
            for note in md::iter_note_md_in_folder(target.join(&city), None) {
                let label = note.parent().and_then(Path::file_name).unwrap_or_default();
                entries.push(Entry {
                    group: city.clone(),
                    label: label.to_string_lossy().into_owned(),
                    path: note,
                    block: None,
                });
            }
        }
        entries
    }

    fn file_entries(&self, file: &Path) -> Vec<Entry> {
        let Ok((content, _)) = md::read_note(file) else {
            return Vec::new();
        };
        template::split_entries(&content, &self.text)
            .into_iter()
            .map(|block| Entry {
                group: file
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into(),
                label: block.title,
                path: file.to_path_buf(),
                block: Some((block.start, block.text)),
            })
            .collect()
    }

    /// Field values of an entry. `None` when it has another structure.
    pub fn entry_values(&self, entry: &Entry) -> Option<Values> {
        let text = match &entry.block {
            Some((_, text)) => text.clone(),
            None => split_front_matter(&md::read_note(&entry.path).ok()?.0).1,
        };
        template::parse_block(&self.text, &text)
    }

    /// Save the form as a new entry.
    pub fn save_new(&self, answer: &Answer) -> Result<Saved, String> {
        self.check(&answer.values, None)?;
        if self.target().is_none() {
            let text = template::fill_template(&self.text, &answer.values);
            return Ok(Saved {
                note: None,
                commit_paths: Vec::new(),
                report: format!("Generated markdown:\n{text}"),
                values: answer.values.clone(),
            });
        }
        let city_note = self.layout() == Layout::CityNote;
        let note = if city_note {
            self.city_note_path(&answer.values)?
        } else {
            self.target_file().ok_or_else(|| self.no_target())?
        };
        let folder = note.parent().unwrap_or(Path::new(".")).to_path_buf();
        let mut images = StoredImages::default();
        let values = images
            .store(self, answer, &folder)
            .map_err(|err| self.unsaved(&err, answer))?;
        let text = template::fill_template(&self.text, &values);
        let beginning = super::new_note::beginning_of_md(&self.root);
        let written = if city_note {
            self.write_city_note(&note, &beginning, &text)
        } else {
            let at_start = self.setting("insert_position") == Some("start");
            insert_into_file(&note, &beginning, &text, self.layout(), at_start)
        };
        if let Err(err) = written {
            images.undo();
            return Err(format!("❌ {err}\n\nGenerated markdown:\n{text}"));
        }
        let what = if city_note { "note" } else { "markdown" };
        let mut commit_paths = images.created.clone();
        commit_paths.push(if city_note { folder } else { note.clone() });
        Ok(Saved {
            report: images.report(
                &format!("✅ Added {what} to {}", note.display()),
                "Generated markdown:",
                &text,
            ),
            commit_paths,
            note: Some(note),
            values,
        })
    }

    /// Error with the entered text, so it can be copied from the window.
    fn unsaved(&self, err: &str, answer: &Answer) -> String {
        let text = template::fill_template(&self.text, &answer.values);
        format!("{err}\n\nGenerated markdown:\n{text}")
    }

    fn write_city_note(&self, note: &Path, beginning: &str, text: &str) -> std::io::Result<()> {
        let folder = note.parent().unwrap_or(Path::new("."));
        let city = folder.parent().unwrap_or(folder);
        let stem = note.file_stem().unwrap_or_default().to_string_lossy();
        let with_images = self.flag("note_with_images").unwrap_or(true);
        let content = with_beginning(beginning, text);
        md::add_note(city, &stem, &content, with_images);
        // `add_note` does not report errors.
        std::fs::metadata(note).map(|_| ())
    }

    /// Save changes of an existing entry.
    pub fn save_edit(&self, entry: &Entry, answer: &Answer) -> Result<Saved, String> {
        let before = self
            .entry_values(entry)
            .ok_or("❌ Selected entry does not match the template structure.")?;
        let new_path = self.moved_path(entry, &before, &answer.values)?;
        let (content, crlf) =
            md::read_note(&entry.path).map_err(|err| format!("❌ {}: {err}", entry.label))?;
        let block =
            match &entry.block {
                Some((start, text)) => Some(find_block(&content, *start, text).ok_or(
                    "❌ The note was changed after the form was opened. Nothing is saved.",
                )?),
                None => None,
            };

        let folder = entry.path.parent().unwrap_or(Path::new("."));
        let mut images = StoredImages::default();
        let values = images
            .store(self, answer, folder)
            .map_err(|err| self.unsaved(&err, answer))?;
        let text = template::fill_template(&self.text, &values);
        let updated = match &block {
            Some(range) => format!(
                "{}{}{}",
                &content[..range.start],
                text.trim(),
                &content[range.end..]
            ),
            None => format!("{}{}\n", split_front_matter(&content).0, text.trim()),
        };
        if let Err(err) = md::write_note(&entry.path, &updated, crlf) {
            images.undo();
            return Err(format!("❌ {err}\n\nUpdated markdown:\n{text}"));
        }
        let deleted = answer
            .images
            .values()
            .flat_map(|set| &set.removed)
            .filter(|path| std::fs::remove_file(path).is_ok())
            .count();
        if deleted > 0 {
            images
                .notes
                .push(format!("🗑️ Deleted {deleted} removed image(s)"));
        }
        let mut note = entry.path.clone();
        if let Some(new_path) = new_path {
            match move_note(&entry.path, &new_path) {
                Ok(()) => note = new_path,
                Err(err) => images
                    .notes
                    .push(format!("⚠️ The note folder was not renamed: {err}")),
            }
        }
        let title = match entry.block {
            Some(_) => format!("✅ Updated entry in {}", note.display()),
            None => format!("✅ Updated note at {}", note.display()),
        };
        Ok(Saved {
            report: images.report(&title, "Updated markdown:", &text),
            commit_paths: Vec::new(),
            note: Some(note),
            values,
        })
    }

    /// New path of a city note when its city or its name was changed.
    fn moved_path(
        &self,
        entry: &Entry,
        before: &Values,
        after: &Values,
    ) -> Result<Option<PathBuf>, String> {
        if entry.block.is_some() {
            return Ok(None);
        }
        let new_path = self.city_note_path(after)?;
        let unchanged = self.city_note_path(before).ok().as_ref() == Some(&new_path);
        // A note without its own folder shares it with others, so it stays in place.
        if unchanged || !md::is_note_in_named_folder(&entry.path) {
            return Ok(None);
        }
        let key = |path: &Path| path.to_string_lossy().to_lowercase().replace('\\', "/");
        if key(&new_path) != key(&entry.path) && new_path.parent().is_some_and(Path::exists) {
            return Err(format!("❌ Target already exists: {}", new_path.display()));
        }
        Ok(Some(new_path))
    }
}

/// Copies of the new images of one save.
#[derive(Default)]
struct StoredImages {
    created: Vec<PathBuf>,
    notes: Vec<String>,
}

impl StoredImages {
    /// Copy the new images into `folder/img` and return the values with links for the note.
    fn store(
        &mut self,
        spec: &TemplateSpec,
        answer: &Answer,
        folder: &Path,
    ) -> Result<Values, String> {
        let mut values = answer.values.clone();
        for field in spec.fields.iter().filter(|field| field.is_images()) {
            let Some(set) = answer.images.get(&field.name) else {
                continue;
            };
            let mut links = Vec::new();
            for item in &set.items {
                if crate::job_cancel::cancelled() {
                    self.undo();
                    return Err("❌ Saving was cancelled.".into());
                }
                match &item.note_path {
                    Some(link) => links.push(link.clone()),
                    None => {
                        let single = field.kind == "image";
                        let link = self.store_one(spec, &set.base, single, &item.path, folder);
                        links.push(link.inspect_err(|_| self.undo())?);
                    }
                }
            }
            values.insert(field.name.clone(), links.join(","));
        }
        Ok(values)
    }

    fn store_one(
        &mut self,
        spec: &TemplateSpec,
        base: &str,
        single: bool,
        source: &Path,
        folder: &Path,
    ) -> Result<String, String> {
        let images = folder.join("img");
        let problem = |err: std::io::Error| format!("❌ {}: {err}", source.display());
        let file = if source.parent() == Some(images.as_path()) {
            source.to_path_buf()
        } else {
            std::fs::create_dir_all(&images).map_err(problem)?;
            let stem = source.file_stem().unwrap_or_default().to_string_lossy();
            let base = Some(safe_name(base)).filter(|base| !base.is_empty());
            let extension = source.extension().unwrap_or_default().to_string_lossy();
            let file = free_name(
                &images,
                &base.unwrap_or_else(|| stem.into_owned()),
                &extension.to_lowercase(),
                single,
            );
            std::fs::copy(source, &file).map_err(problem)?;
            self.created.push(file.clone());
            file
        };
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        let link = format!("img/{name}");
        let Some(max_size) = spec.image_settings() else {
            return Ok(link);
        };
        match super::optimize::optimize_for_template(&spec.root, folder, &link, max_size) {
            Ok(optimized) => {
                self.created.push(folder.join(&optimized));
                Ok(optimized)
            }
            Err(err) => {
                self.notes
                    .push(format!("⚠️ Image optimization skipped: {err}"));
                Ok(link)
            }
        }
    }

    /// Delete the copies after a failure. The source files stay.
    fn undo(&mut self) {
        for path in self.created.drain(..) {
            let _ = std::fs::remove_file(&path);
            // Only folders that became empty are removed.
            if let Some(images) = path.parent() {
                let _ = std::fs::remove_dir(images);
            }
        }
    }

    fn report(&self, title: &str, label: &str, text: &str) -> String {
        let mut lines = vec![title.to_string()];
        lines.extend(self.notes.iter().cloned());
        lines.push(format!("\n{label}\n{text}"));
        lines.join("\n")
    }
}

/// Unused file name: `base_01`, `base_02` for a list, `base`, `base_1` for one image.
///
/// The extension does not matter: `a.png` and `a.jpg` would both become `a.avif`.
fn free_name(folder: &Path, base: &str, extension: &str, single: bool) -> PathBuf {
    let used: Vec<String> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| Some(entry.path().file_stem()?.to_string_lossy().to_lowercase()))
        .collect();
    let mut index = u32::from(!single);
    loop {
        let stem = match (single, index) {
            (true, 0) => base.to_string(),
            (true, _) => format!("{base}_{index}"),
            (false, _) => format!("{base}_{index:02}"),
        };
        if !used.contains(&stem.to_lowercase()) {
            return folder.join(format!("{stem}.{extension}"));
        }
        index += 1;
    }
}

fn insert_into_file(
    file: &Path,
    beginning: &str,
    entry: &str,
    layout: Layout,
    at_start: bool,
) -> std::io::Result<()> {
    let year = this_year();
    if file.is_file() {
        let (content, crlf) = md::read_note(file)?;
        return md::write_note(
            file,
            &insert_entry(&content, entry, &year, layout, at_start),
            crlf,
        );
    }
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let start = beginning.trim_end();
    let start = if start.is_empty() {
        String::new()
    } else {
        format!("{start}\n\n")
    };
    let text = if layout == Layout::SingleFile {
        format!("{start}## {year}\n\n{entry}\n")
    } else {
        insert_entry(
            &format!("{start}# {year}\n"),
            entry,
            &year,
            layout,
            at_start,
        )
    };
    md::write_note(file, &text, false)
}

/// Add an entry to the text of a note.
fn insert_entry(content: &str, entry: &str, year: &str, layout: Layout, at_start: bool) -> String {
    if !at_start {
        return format!("{}\n\n{entry}\n", content.trim_end());
    }
    let (yaml, body) = md::split_yaml_content(content);
    let toc_end = TOC.find(&body).map(|found| found.end());
    let mut heading = String::new();
    let position = if layout == Layout::SingleFile {
        let pattern = format!(r"(?m)^## {}[ \t]*$", regex::escape(year));
        let own_year = Regex::new(&pattern).ok().and_then(|re| re.find(&body));
        match own_year {
            Some(found) => found.end(),
            None => {
                heading = format!("## {year}\n\n");
                toc_end.unwrap_or(0)
            }
        }
    } else {
        match ANY_YEAR_HEADING.find(&body) {
            Some(found) => toc_end.unwrap_or(found.end()),
            None => 0,
        }
    };
    let before = body[..position].trim_end();
    let after = body[position..].trim_start();
    let new_entry = format!("{heading}{entry}");
    let parts = [yaml.trim_end(), before, &new_entry, after.trim_end()];
    let parts: Vec<&str> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    format!("{}\n", parts.join("\n\n"))
}

fn find_block(content: &str, start: usize, text: &str) -> Option<std::ops::Range<usize>> {
    let start = if content
        .get(start..)
        .is_some_and(|rest| rest.starts_with(text))
    {
        start
    } else {
        content.find(text)?
    };
    Some(start..start + text.len())
}

/// YAML with the blank lines after it, and the rest.
fn split_front_matter(content: &str) -> (String, String) {
    let whole = || (String::new(), content.to_string());
    let text = content.trim_start_matches('\u{feff}');
    if !text.starts_with("---") {
        return whole();
    }
    let mut end = 0;
    for (index, line) in text.split_inclusive('\n').enumerate() {
        end += line.len();
        if index > 0 && line.trim() == "---" {
            let body = text[end..].trim_start_matches('\n');
            return (text[..text.len() - body.len()].to_string(), body.into());
        }
    }
    whole()
}

fn with_beginning(beginning: &str, text: &str) -> String {
    match beginning.trim_end() {
        "" => format!("{}\n", text.trim()),
        start => format!("{start}\n\n{}\n", text.trim()),
    }
}

/// Rename the folder of a note and the note in it.
fn move_note(from: &Path, to: &Path) -> std::io::Result<()> {
    let (Some(old_folder), Some(new_folder)) = (from.parent(), to.parent()) else {
        return Err(std::io::Error::other("the note has no folder"));
    };
    if let Some(city) = new_folder.parent() {
        std::fs::create_dir_all(city)?;
    }
    std::fs::rename(old_folder, new_folder)?;
    let moved = new_folder.join(from.file_name().unwrap_or_default());
    std::fs::rename(moved, to)
}

fn subfolders(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| !name.starts_with('.'))
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    names
}

/// Text as a file or folder name.
fn safe_name(text: &str) -> String {
    let name: String = text
        .trim()
        .chars()
        .map(|ch| match ch {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            _ => ch,
        })
        .take(200)
        .collect();
    name.trim_matches([' ', '.']).to_string()
}

fn has_md_extension(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
}

fn this_year() -> String {
    CivilDate::today().year.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn insert(content: &str, layout: Layout) -> String {
        insert_entry(content, "### New", "2026", layout, true)
    }

    #[test]
    fn single_file_entry_goes_under_its_year() {
        assert_eq!(
            insert(
                "---\nlang: ru\n---\n\n# Events\n\n## 2026\n\n### Old\n",
                Layout::SingleFile
            ),
            "---\nlang: ru\n---\n\n# Events\n\n## 2026\n\n### New\n\n### Old\n"
        );
        let toc = "<details>\n<summary>TOC</summary>\n\n## Contents\n\n</details>";
        assert_eq!(
            insert(
                &format!("# Events\n\n{toc}\n\n## 2025\n\n### Old\n"),
                Layout::SingleFile
            ),
            format!("# Events\n\n{toc}\n\n## 2026\n\n### New\n\n## 2025\n\n### Old\n")
        );
    }

    #[test]
    fn year_file_entry_goes_to_the_top() {
        assert_eq!(
            insert("---\na: b\n---\n\n# 2026\n\n### Old\n", Layout::YearFile),
            "---\na: b\n---\n\n# 2026\n\n### New\n\n### Old\n"
        );
        assert_eq!(
            insert("---\na: b\n---\n\n# 2026\n", Layout::YearFile),
            "---\na: b\n---\n\n# 2026\n\n### New\n"
        );
        assert_eq!(
            insert_entry(
                "# 2026\n\n### Old\n",
                "### New",
                "2026",
                Layout::YearFile,
                false
            ),
            "# 2026\n\n### Old\n\n### New\n"
        );
    }

    fn city_spec(root: &Path) -> TemplateSpec {
        let text =
            "# {{Title:line@note_name}}\n\n{{Images:images}}\n\n- **City:** {{City:line@subfolders}}";
        TemplateSpec {
            root: root.to_path_buf(),
            name: "Cafe".into(),
            text: text.into(),
            fields: template::parse_template(text),
            config: serde_json::json!({
                "path_layout": "city_note",
                "path_target": root.join("Cafes").to_string_lossy(),
            }),
        }
    }

    fn answer(title: &str, city: &str, images: ImageSet) -> Answer {
        Answer {
            values: [("Title", title), ("City", city)]
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .into(),
            images: [("Images".to_string(), images)].into(),
            entry: None,
        }
    }

    #[test]
    fn city_note_is_created_edited_and_renamed() {
        let root = crate::images::optimize::temp_folder("hsk_md_template_test");
        std::fs::create_dir_all(&root).unwrap();
        let photo = root.join("photo.png");
        std::fs::write(&photo, "png").unwrap();
        let spec = city_spec(&root);
        let images = ImageSet {
            base: "surf".into(),
            items: vec![
                ImageItem {
                    path: photo.clone(),
                    note_path: None,
                };
                2
            ],
            removed: Vec::new(),
        };
        let saved = spec
            .save_new(&answer("Surf: bar", "Moscow", images))
            .unwrap();
        let note = saved.note.unwrap();
        assert_eq!(note, root.join("Cafes/Moscow/Surf_-bar/Surf_-bar.md"));
        assert_eq!(saved.values["Images"], "img/surf_01.png,img/surf_02.png");
        assert!(spec
            .check(
                &answer("Surf: bar", "Moscow", ImageSet::default()).values,
                None
            )
            .is_err());

        let entry = spec.entries().remove(0);
        let values = spec.entry_values(&entry).unwrap();
        assert_eq!(values["Title"], "Surf: bar");
        let folder = note.parent().unwrap();
        let edited = ImageSet {
            base: "surf".into(),
            items: vec![
                ImageItem {
                    path: folder.join("img/surf_02.png"),
                    note_path: Some("img/surf_02.png".into()),
                },
                ImageItem {
                    path: photo.clone(),
                    note_path: None,
                },
            ],
            removed: vec![folder.join("img/surf_01.png")],
        };
        let saved = spec
            .save_edit(&entry, &answer("Wave", "Tver", edited))
            .unwrap();
        let note = saved.note.unwrap();
        assert_eq!(note, root.join("Cafes/Tver/Wave/Wave.md"));
        let folder = note.parent().unwrap();
        assert!(!folder.join("img/surf_01.png").exists());
        assert!(folder.join("img/surf_03.png").exists());
        assert!(!folder.join("Surf_-bar.md").exists());
        let text = std::fs::read_to_string(&note).unwrap();
        assert!(text.contains("# Wave\n\n![Wave](img/surf_02.png)\n![Wave](img/surf_03.png)"));
        assert!(photo.exists());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn front_matter_is_kept_with_its_blank_lines() {
        assert_eq!(
            split_front_matter("---\na: b\n---\n\n# T\n"),
            ("---\na: b\n---\n\n".into(), "# T\n".into())
        );
        assert_eq!(split_front_matter("# T\n").1, "# T\n");
    }
}
