//! Form of a Markdown template: one row for every field.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::Sender;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::input::Paste;
use gpui_kit::component::button::{Button, ButtonVariants as _, DropdownButton};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{
    Input, InputEvent, InputState, NumberInput, Textarea, TextareaState,
};
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::Theme;
use gpui_kit::component::{Disableable as _, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::combo_field::{ComboField, FieldEvent};
use super::date_field::DateField;
use super::quotes::Library;
use super::template::{self, TemplateField, Values, LINK_APPEND_TO_NOTE_NAME, LINK_NOTE_NAME};
use super::template_records::Autofill;
use super::template_save::{Answer, Entry, ImageItem, ImageSet};
use super::{geo, geo_dialog, template_ai};
use crate::dialog_parts::{
    finish, list_frame, main_text, muted_text, open_dialog_with, open_message, scroll_list,
    select_row, wait_result,
};
use crate::identity_menu::{div, h_flex, v_flex};
use crate::picture_list::{PictureEvent, PictureList, ZoneSize};
use crate::soft_calendar::CivilDate;

const WIDTH: f32 = 1024.;
const WIDTH_WITH_ENTRIES: f32 = 1280.;
const ENTRIES_WIDTH: f32 = 300.;
const LABEL_WIDTH: f32 = 170.;
const SIDE_BUTTON_WIDTH: f32 = 150.;
/// The window grows with the fields up to the screen, so this is only a cap.
const MAX_HEIGHT: f32 = 1400.;
const MAP_SERVICES: [&str; 3] = ["Google Maps", "Yandex Maps", "OpenStreetMap"];

pub type Check = Rc<dyn Fn(&Answer) -> Result<(), String>>;
pub type LoadEntry = Rc<dyn Fn(&Entry) -> Option<Values>>;

/// What the form shows and how it reacts.
#[derive(Default)]
pub struct FormRequest {
    pub title: String,
    pub root: PathBuf,
    pub fields: Vec<TemplateField>,
    /// Buttons above the fields as `(label, url)`.
    pub links: Vec<(String, String)>,
    /// Values instead of the defaults of the template.
    pub values: Option<Values>,
    /// The entry that is edited from the start.
    pub entry: Option<Entry>,
    /// Panel with entries that can be opened for editing.
    pub browser: Option<(Vec<Entry>, LoadEntry)>,
    pub autofill: Autofill,
    /// Books by author for the quotes form.
    pub library: Option<Library>,
    /// Problem of the values. The form stays open, so nothing typed is lost.
    pub check: Option<Check>,
}

enum Editor {
    Line(Entity<InputState>),
    Number(Entity<InputState>),
    Combo(Entity<ComboField>),
    Date(Entity<DateField>),
    Area(Entity<TextareaState>),
    Flag(bool),
    Images(ImagesEditor),
}

struct ImagesEditor {
    list: Entity<PictureList>,
    base: Entity<InputState>,
    /// The name is typed by hand or taken from the note, so other fields do not change it.
    own_base: bool,
}

/// Other coordinates found in new images.
struct Offer {
    index: usize,
    coordinates: String,
}

struct FormView {
    request: FormRequest,
    editors: Vec<Editor>,
    /// Fields changed by hand.
    touched: HashSet<usize>,
    /// Fields filled from an earlier record.
    autofilled: Vec<usize>,
    entry: Option<Entry>,
    filter: Option<Entity<InputState>>,
    offer: Option<Offer>,
    busy: bool,
    focus: FocusHandle,
    tx: Sender<Answer>,
}

/// Handle for callbacks that come without the window.
#[derive(Clone)]
struct FormHandle {
    view: WeakEntity<FormView>,
    window: AnyWindowHandle,
}

impl FormHandle {
    fn update(
        &self,
        cx: &mut App,
        change: impl FnOnce(&mut FormView, &mut Window, &mut Context<FormView>),
    ) {
        let view = self.view.clone();
        // The form may be closed already.
        let _ = self.window.update(cx, |_, window, cx| {
            let _ = view.update(cx, |view, cx| change(view, window, cx));
        });
    }
}

/// Show the form, then run `then` with the values. Nothing happens on cancel.
pub fn open(
    cx: &mut App,
    dark: bool,
    request: FormRequest,
    then: impl FnOnce(&mut App, Answer) + 'static,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let width = if request.browser.is_some() {
        WIDTH_WITH_ENTRIES
    } else {
        WIDTH
    };
    let title = request.title.clone();
    open_dialog_with(cx, dark, &title, width, 720., move |focus, window, cx| {
        FormView::new(request, focus, tx, window, cx)
    });
    wait_result(cx, rx, |cx, answer| {
        if let Some(answer) = answer {
            then(cx, answer);
        }
    });
}

impl FormView {
    fn new(
        mut request: FormRequest,
        focus: FocusHandle,
        tx: Sender<Answer>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let editors = request
            .fields
            .iter()
            .enumerate()
            .map(|(index, field)| build_editor(index, field, &request.root, window, cx))
            .collect();
        let filter = request.browser.as_ref().map(|_| {
            let filter = cx.new(|cx| InputState::new(window, cx).placeholder("Filter entries…"));
            cx.observe(&filter, |_, _, cx| cx.notify()).detach();
            filter
        });
        let values = request.values.take();
        let entry = request.entry.take();
        let mut form = Self {
            request,
            editors,
            touched: HashSet::new(),
            autofilled: Vec::new(),
            entry: None,
            filter,
            offer: None,
            busy: false,
            focus,
            tx,
        };
        form.load(&values.unwrap_or_default(), entry, window, cx);
        if let Some(first) = form.first_focus(cx) {
            first.focus(window, cx);
        }
        form
    }

    fn first_focus(&self, cx: &App) -> Option<FocusHandle> {
        self.editors.iter().find_map(|editor| match editor {
            Editor::Line(input) | Editor::Number(input) => Some(input.read(cx).focus_handle(cx)),
            Editor::Combo(field) => Some(field.read(cx).input_focus(cx)),
            Editor::Date(field) => Some(field.read(cx).input_focus(cx)),
            Editor::Area(input) => Some(input.read(cx).focus_handle(cx)),
            Editor::Flag(_) | Editor::Images(_) => None,
        })
    }

    fn handle(window: &Window, cx: &mut Context<Self>) -> FormHandle {
        FormHandle {
            view: cx.weak_entity(),
            window: window.window_handle(),
        }
    }

    /// Fill the form. Fields without a value get the default of the template.
    fn load(
        &mut self,
        values: &Values,
        entry: Option<Entry>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.entry = entry;
        self.touched.clear();
        self.autofilled.clear();
        self.offer = None;
        for index in 0..self.editors.len() {
            let field = &self.request.fields[index];
            let text = values.get(&field.name).cloned();
            let text = text.unwrap_or_else(|| field.default_text());
            self.set_text(index, &text, window, cx);
        }
        self.refresh_bases(window, cx);
        cx.notify();
    }

    fn index_of(&self, name: &str) -> Option<usize> {
        self.request
            .fields
            .iter()
            .position(|field| field.name == name)
    }

    fn text(&self, index: usize, cx: &App) -> String {
        match &self.editors[index] {
            Editor::Line(input) => input.read(cx).value().trim().to_string(),
            Editor::Number(input) => {
                clean_number(&self.request.fields[index].kind, &input.read(cx).value())
            }
            Editor::Combo(field) => field.read(cx).text(cx),
            Editor::Date(field) => field.read(cx).text(cx),
            Editor::Area(input) => input.read(cx).value().trim().to_string(),
            Editor::Flag(checked) => checked.to_string(),
            Editor::Images(editor) => {
                let list = editor.list.read(cx);
                let kept = list.pictures().iter().filter(|picture| !picture.removed);
                kept.map(|picture| match &picture.note_path {
                    Some(link) => link.clone(),
                    None => picture.path.to_string_lossy().into_owned(),
                })
                .collect::<Vec<_>>()
                .join(",")
            }
        }
    }

    fn text_of(&self, name: &str, cx: &App) -> String {
        self.index_of(name)
            .map(|index| self.text(index, cx))
            .unwrap_or_default()
    }

    fn set_text(&mut self, index: usize, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let folder = self
            .entry
            .as_ref()
            .and_then(|entry| entry.path.parent())
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let kind = self.request.fields[index].kind.clone();
        match &mut self.editors[index] {
            Editor::Line(input) => {
                let text = text.to_string();
                input.update(cx, |input, cx| input.set_value(text, window, cx));
            }
            Editor::Number(input) => {
                let text = clean_number(&kind, text);
                input.update(cx, |input, cx| input.set_value(text, window, cx));
            }
            Editor::Combo(field) => {
                field.update(cx, |field, cx| field.set_text(text, window, cx));
            }
            Editor::Date(field) => {
                field.update(cx, |field, cx| field.set_text(text, window, cx));
            }
            Editor::Area(input) => {
                let text = text.to_string();
                input.update(cx, |input, cx| input.set_value(text, window, cx));
            }
            Editor::Flag(checked) => {
                *checked = matches!(text.to_lowercase().as_str(), "true" | "1" | "yes");
            }
            Editor::Images(editor) => {
                let pictures: Vec<(PathBuf, String)> = template::split_paths(text)
                    .map(|link| (folder.join(link), link.to_string()))
                    .collect();
                let base = pictures
                    .first()
                    .and_then(|(path, _)| path.file_stem())
                    .map(|stem| template::numbered_base(&stem.to_string_lossy()).to_string());
                editor.own_base = base.is_some();
                if let Some(base) = base {
                    editor
                        .base
                        .update(cx, |input, cx| input.set_value(base, window, cx));
                }
                editor
                    .list
                    .update(cx, |list, cx| list.set_note_pictures(pictures, cx));
            }
        }
    }

    /// A field was changed by hand.
    fn changed(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.touched.insert(index);
        if self
            .offer
            .as_ref()
            .is_some_and(|offer| offer.index == index)
        {
            self.offer = None;
        }
        let name = self.request.fields[index].name.clone();
        if self.request.autofill.key_field() == Some(&name) && self.entry.is_none() {
            self.run_autofill(index, window, cx);
        }
        if name == "Author" {
            self.update_books(index, cx);
        }
        self.refresh_bases(window, cx);
        cx.notify();
    }

    /// Fill the form from the last record with the same title or author.
    fn run_autofill(&mut self, key: usize, window: &mut Window, cx: &mut Context<Self>) {
        for index in std::mem::take(&mut self.autofilled) {
            if !self.touched.contains(&index) {
                let text = self.request.fields[index].default_text();
                self.set_text(index, &text, window, cx);
            }
        }
        let today = CivilDate::today().format();
        let values = self.request.autofill.values(&self.text(key, cx), &today);
        for (name, value) in values {
            let Some(index) = self.index_of(name) else {
                continue;
            };
            if !self.touched.contains(&index) {
                self.set_text(index, &value, window, cx);
                self.autofilled.push(index);
            }
        }
    }

    fn update_books(&self, author: usize, cx: &mut Context<Self>) {
        let (Some(library), Some(index)) = (&self.request.library, self.index_of("Book Title"))
        else {
            return;
        };
        let books = library.get(&self.text(author, cx)).cloned();
        if let Editor::Combo(field) = &self.editors[index] {
            field.update(cx, |field, _| field.set_options(books.unwrap_or_default()));
        }
    }

    /// Base names of new images follow the date or the linked field.
    fn refresh_bases(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for (index, editor) in self.editors.iter().enumerate() {
            let Editor::Images(editor) = editor else {
                continue;
            };
            if editor.own_base {
                continue;
            }
            let linked = self.request.fields[index].link.as_deref();
            let base = linked
                .map(|name| template::slug(&self.text_of(name, cx)))
                .filter(|base| !base.is_empty())
                .or_else(|| Some(self.text_of("Date", cx)).filter(|date| !date.is_empty()))
                .unwrap_or_else(|| CivilDate::today().format());
            if editor.base.read(cx).value() != base.as_str() {
                editor
                    .base
                    .update(cx, |input, cx| input.set_value(base, window, cx));
            }
        }
    }

    /// New images may give the date and the coordinates.
    fn images_added(
        &mut self,
        index: usize,
        paths: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let dates: BTreeSet<String> = paths
            .iter()
            .filter_map(|path| template::date_from_file_name(&path.file_stem()?.to_string_lossy()))
            .collect();
        for target in 0..self.editors.len() {
            let field = &self.request.fields[target];
            if field.date_from.as_ref() != Some(&self.request.fields[index].name) {
                continue;
            }
            let date = if field.date_overwrite {
                dates.last()
            } else if self.text(target, cx).is_empty() && !self.touched.contains(&target) {
                dates.first()
            } else {
                None
            };
            if let Some(date) = date.cloned() {
                self.set_text(target, &date, window, cx);
            }
        }
        self.refresh_bases(window, cx);
        cx.notify();
        let coordinates = self
            .request
            .fields
            .iter()
            .position(|field| field.kind == "coordinates");
        if let Some(target) = coordinates {
            self.find_coordinates(target, paths, false, window, cx);
        }
    }

    /// Read GPS of images. Different coordinates are only offered, not replaced.
    fn find_coordinates(
        &mut self,
        index: usize,
        paths: Vec<PathBuf>,
        asked: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let handle = Self::handle(window, cx);
        cx.spawn(async move |_, cx| {
            let found = cx
                .background_executor()
                .spawn(async move { geo::coordinates_from_images(&paths) })
                .await;
            cx.update(|cx| {
                handle.update(cx, |form, window, cx| {
                    let Some(found) = found else {
                        if asked {
                            let text =
                                "Could not extract coordinates from the added images (no EXIF GPS).";
                            form.warn("Coordinates", text, cx);
                        }
                        return;
                    };
                    let text = geo::format_coordinates(found.0, found.1);
                    let current = form.text(index, cx);
                    let same = geo::parse_coordinates_text(&current)
                        .is_some_and(|old| !geo::coordinates_differ(old, found));
                    if current.is_empty() {
                        form.set_text(index, &text, window, cx);
                    } else if !same {
                        form.offer = Some(Offer {
                            index,
                            coordinates: text,
                        });
                    }
                    cx.notify();
                });
            });
        })
        .detach();
    }

    fn coordinates_from_images(&mut self, index: usize, window: &Window, cx: &mut Context<Self>) {
        let paths: Vec<PathBuf> = self
            .editors
            .iter()
            .filter_map(|editor| match editor {
                Editor::Images(editor) => Some(editor.list.read(cx).paths()),
                _ => None,
            })
            .flatten()
            .collect();
        if paths.is_empty() {
            self.warn("Coordinates", "No images are added yet.", cx);
        } else {
            self.find_coordinates(index, paths, true, window, cx);
        }
    }

    fn warn(&self, title: &str, text: &str, cx: &mut Context<Self>) {
        let dark = Theme::global(cx).is_dark();
        let (title, text) = (title.to_string(), text.to_string());
        cx.defer(move |cx| open_message(cx, dark, &title, &text));
    }

    fn open_map(&self, index: usize, service: usize, cx: &mut Context<Self>) {
        let Some((lat, lon)) = geo::parse_coordinates_text(&self.text(index, cx)) else {
            let text = "Enter valid coordinates (lat, lon) before opening a map.";
            self.warn("Coordinates", text, cx);
            return;
        };
        let url = match service {
            0 => geo::google_maps_url(lat, lon),
            1 => geo::yandex_maps_url(lat, lon),
            _ => geo::openstreetmap_url(lat, lon),
        };
        cx.open_url(&url);
    }

    fn extract_from_map(
        &self,
        index: usize,
        service: usize,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let handle = Self::handle(window, cx);
        let dark = Theme::global(cx).is_dark();
        cx.defer(move |cx| {
            geo_dialog::open(cx, dark, MAP_SERVICES[service], move |cx, text| {
                handle.update(cx, |form, window, cx| {
                    form.set_text(index, &text, window, cx);
                    form.changed(index, window, cx);
                });
            });
        });
    }

    fn open_link(&self, index: usize, cx: &mut Context<Self>) {
        let url = self.text(index, cx);
        if url.is_empty() {
            self.warn("URL", "Enter a URL before opening it.", cx);
        } else if url.contains("://") {
            cx.open_url(&url);
        } else {
            cx.open_url(&format!("https://{url}"));
        }
    }

    fn address_to_title(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let title_index = self
            .request
            .fields
            .iter()
            .position(|field| field.has_link(LINK_NOTE_NAME));
        let address = self.text(index, cx);
        let problem = if address.is_empty() {
            "Enter an address before adding it to the title."
        } else if title_index.is_none() {
            "No note name field is configured in this template."
        } else {
            ""
        };
        let (true, Some(title_index)) = (problem.is_empty(), title_index) else {
            return self.warn("Address", problem, cx);
        };
        let title = self.text(title_index, cx);
        if title.is_empty() {
            let text = "Enter a title before adding the address.";
            return self.warn("Address", text, cx);
        }
        let short = geo::shorten_address_for_title(&address, &self.text_of("City", cx));
        if short.is_empty() {
            let text = "Could not build a short address for the title.";
            return self.warn("Address", text, cx);
        }
        let title = geo::append_address_suffix_to_title(&title, &short);
        self.set_text(title_index, &title, window, cx);
        self.changed(title_index, window, cx);
    }

    fn fix_text(&mut self, index: usize, window: &Window, cx: &mut Context<Self>) {
        const TITLE: &str = "Fix text with AI";
        let text = self.text(index, cx);
        if text.is_empty() {
            return self.warn(TITLE, "Text is empty.", cx);
        }
        self.busy = true;
        cx.notify();
        let handle = Self::handle(window, cx);
        let root = self.request.root.clone();
        let sent = text.clone();
        let job = move || crate::text_actions::complete_text(&root, "text_fix_ru", &sent);
        cx.defer(move |cx| {
            template_ai::run(cx, "Fix text with AI…", job, move |cx, result| {
                handle.update(cx, |form, window, cx| {
                    form.busy = false;
                    cx.notify();
                    match result {
                        None => {}
                        Some(Err(err)) => form.warn("BotHub Error", &err, cx),
                        Some(Ok(fixed)) if fixed.trim().is_empty() => {
                            form.warn("BotHub Error", "Empty response from BotHub.", cx);
                        }
                        // The text was edited meanwhile, so it is not replaced.
                        Some(Ok(fixed)) if form.text(index, cx) != text => {
                            form.warn(TITLE, fixed.trim(), cx);
                        }
                        Some(Ok(fixed)) => {
                            form.set_text(index, fixed.trim(), window, cx);
                            form.changed(index, window, cx);
                        }
                    }
                });
            });
        });
    }

    fn speech_to_text(&mut self, index: usize, window: &Window, cx: &mut Context<Self>) {
        let handle = Self::handle(window, cx);
        let root = self.request.root.clone();
        let dark = Theme::global(cx).is_dark();
        cx.defer(move |cx| {
            crate::speech_dialog::prompt_audio(cx, root.clone(), dark, move |cx, audio| {
                handle.update(cx, |form, _, cx| {
                    form.busy = true;
                    cx.notify();
                });
                let job = move || crate::text_actions::transcribe_then_fix(&root, &audio, "");
                template_ai::run(cx, "Recognizing speech…", job, move |cx, result| {
                    handle.update(cx, |form, window, cx| {
                        form.busy = false;
                        cx.notify();
                        match result {
                            None => {}
                            Some(Err(err)) => form.warn("BotHub Error", &err, cx),
                            Some(Ok(speech)) => {
                                let old = form.text(index, cx);
                                let text = format!("{old}\n{}", speech.trim());
                                form.set_text(index, text.trim(), window, cx);
                                form.changed(index, window, cx);
                            }
                        }
                    });
                });
            });
        });
    }

    fn fill_with_ai(&mut self, window: &Window, cx: &mut Context<Self>) {
        let fields = template_ai::candidates(&self.request.fields, &self.values(cx));
        if fields.is_empty() {
            return self.warn("Fill with AI", template_ai::NO_FIELDS, cx);
        }
        let handle = Self::handle(window, cx);
        let root = self.request.root.clone();
        let dark = Theme::global(cx).is_dark();
        cx.defer(move |cx| {
            let start = crate::files::start_folder(&root, "path_photos");
            template_ai::ask_source(cx, dark, start, move |cx, source| {
                let images: Result<Vec<_>, _> = source
                    .images
                    .iter()
                    .map(|path| template_ai::read_image(path))
                    .collect();
                let images = match images {
                    Ok(images) => images,
                    Err(err) => return open_message(cx, dark, "Fill with AI", &err),
                };
                handle.update(cx, |form, _, cx| {
                    form.busy = true;
                    cx.notify();
                });
                template_ai::request(cx, root, fields, source.text, images, move |cx, result| {
                    handle.update(cx, |form, window, cx| {
                        form.busy = false;
                        cx.notify();
                        match result {
                            None => {}
                            Some(Err(err)) => form.warn("BotHub Error", &err, cx),
                            Some(Ok(values)) => form.apply_ai(&values, window, cx),
                        }
                    });
                });
            });
        });
    }

    /// Values typed during the request are kept.
    fn apply_ai(&mut self, values: &Values, window: &mut Window, cx: &mut Context<Self>) {
        for index in 0..self.editors.len() {
            let field = &self.request.fields[index];
            let Some(value) = values.get(&field.name).cloned() else {
                continue;
            };
            if template::is_ai_candidate(field, &self.text(index, cx)) {
                self.set_text(index, &value, window, cx);
                self.touched.insert(index);
            }
        }
        self.refresh_bases(window, cx);
    }

    fn values(&self, cx: &App) -> Values {
        (0..self.editors.len())
            .map(|index| {
                let name = self.request.fields[index].name.clone();
                (name, self.text(index, cx))
            })
            .collect()
    }

    fn answer(&self, cx: &App) -> Answer {
        let mut answer = Answer {
            values: self.values(cx),
            entry: self.entry.clone(),
            ..Default::default()
        };
        for (field, editor) in self.request.fields.iter().zip(&self.editors) {
            let Editor::Images(editor) = editor else {
                continue;
            };
            let mut set = ImageSet {
                base: editor.base.read(cx).value().trim().to_string(),
                ..Default::default()
            };
            for picture in editor.list.read(cx).pictures() {
                if picture.removed {
                    set.removed.push(picture.path.clone());
                } else {
                    set.items.push(ImageItem {
                        path: picture.path.clone(),
                        note_path: picture.note_path.clone(),
                    });
                }
            }
            answer.images.insert(field.name.clone(), set);
        }
        answer
    }

    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let answer = self.answer(cx);
        let wrong_date = self.request.fields.iter().find(|field| {
            let text = answer.values.get(&field.name).map_or("", String::as_str);
            field.kind == "date" && !text.is_empty() && CivilDate::parse(text).is_none()
        });
        let problem = match (wrong_date, &self.request.check) {
            (Some(field), _) => Some(format!(
                "❌ Field '{}' must be a date like {}.",
                field.name,
                CivilDate::today().format()
            )),
            (None, Some(check)) => check(&answer).err(),
            (None, None) => None,
        };
        match problem {
            Some(text) => {
                let title = self.request.title.clone();
                self.warn(&title, &text, cx);
            }
            None => finish(&self.tx, answer, window),
        }
    }

    fn select_entry(&mut self, entry: Option<Entry>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(chosen) = entry else {
            return self.load(&Values::new(), None, window, cx);
        };
        let Some((_, read)) = &self.request.browser else {
            return;
        };
        match read(&chosen) {
            Some(values) => self.load(&values, Some(chosen), window, cx),
            None => {
                let text = "❌ Selected entry does not match the template structure.";
                self.warn("Edit entry", text, cx);
            }
        }
    }

    /// A picture from the clipboard goes to the first image field.
    fn paste_picture(&self, cx: &mut Context<Self>) -> bool {
        let has_text = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .is_some_and(|text| !text.is_empty());
        let list = self.editors.iter().find_map(|editor| match editor {
            Editor::Images(editor) => Some(editor.list.clone()),
            _ => None,
        });
        !has_text && list.is_some_and(|list| list.update(cx, PictureList::paste))
    }
}

/// Create an input and connect it to the form.
fn build_editor(
    index: usize,
    field: &TemplateField,
    root: &Path,
    window: &mut Window,
    cx: &mut Context<FormView>,
) -> Editor {
    let hint = match field.kind.as_str() {
        "url" => "https://example.com".to_string(),
        "coordinates" => "55.7558, 37.6173".to_string(),
        _ => format!("Enter {}", field.name.to_lowercase()),
    };
    match field.kind.as_str() {
        "bool" => Editor::Flag(false),
        "date" => {
            let date = cx.new(|cx| DateField::new(window, cx));
            cx.subscribe_in(&date, window, move |form, _, event, window, cx| {
                form.on_field(index, event, window, cx);
            })
            .detach();
            Editor::Date(date)
        }
        "combobox" => {
            let options = field.options.clone();
            let combo = cx.new(|cx| ComboField::new(options, hint, window, cx));
            cx.subscribe_in(&combo, window, move |form, _, event, window, cx| {
                form.on_field(index, event, window, cx);
            })
            .detach();
            Editor::Combo(combo)
        }
        "multiline" => {
            let area = cx.new(|cx| {
                TextareaState::new(window, cx)
                    .auto_grow(5, 14)
                    .placeholder(hint)
            });
            cx.subscribe_in(&area, window, move |form, _, event, window, cx| {
                if matches!(event, InputEvent::Change) {
                    form.changed(index, window, cx);
                }
            })
            .detach();
            Editor::Area(area)
        }
        "image" | "images" => {
            let single = field.kind == "image";
            let start = crate::files::start_folder(root, "path_photos");
            let list = cx.new(|_| PictureList::new(start, single, ZoneSize::Content));
            cx.observe(&list, |_, _, cx| cx.notify()).detach();
            cx.subscribe_in(&list, window, move |form, _, event, window, cx| {
                if let PictureEvent::Added(paths) = event {
                    form.images_added(index, paths.clone(), window, cx);
                }
            })
            .detach();
            let base = cx.new(|cx| {
                InputState::new(window, cx).placeholder(
                    "Base name (e.g. date); images will be named base_01, base_02, ...",
                )
            });
            cx.subscribe_in(&base, window, move |form, input, event, window, cx| {
                match event {
                    InputEvent::Change => {
                        let own = !input.read(cx).value().trim().is_empty();
                        if let Editor::Images(editor) = &mut form.editors[index] {
                            editor.own_base = own;
                        }
                    }
                    // An empty name returns to the default one.
                    InputEvent::Blur => form.refresh_bases(window, cx),
                    InputEvent::PressEnter { .. } => form.accept(window, cx),
                    InputEvent::Focus => {}
                }
            })
            .detach();
            Editor::Images(ImagesEditor {
                list,
                base,
                own_base: false,
            })
        }
        kind => {
            let step = match kind {
                "int" => Some(1.),
                "float" => Some(0.5),
                _ => None,
            };
            let input = cx.new(|cx| {
                let input = InputState::new(window, cx).placeholder(hint);
                match step {
                    Some(step) => input.step(step).min(0.).max(number_limit(kind)),
                    None => input,
                }
            });
            cx.subscribe_in(
                &input,
                window,
                move |form, _, event, window, cx| match event {
                    InputEvent::Change => form.changed(index, window, cx),
                    InputEvent::PressEnter { .. } => form.accept(window, cx),
                    _ => {}
                },
            )
            .detach();
            if step.is_some() {
                Editor::Number(input)
            } else {
                Editor::Line(input)
            }
        }
    }
}

fn number_limit(kind: &str) -> f64 {
    if kind == "int" {
        1000.
    } else {
        100.
    }
}

/// Number for a note: a dot as the separator and no `.0`.
fn clean_number(kind: &str, text: &str) -> String {
    let number: f64 = text.trim().replace(',', ".").parse().unwrap_or(0.);
    let number = number.clamp(0., number_limit(kind));
    if kind == "int" {
        format!("{number:.0}")
    } else {
        format!("{}", (number * 10.).round() / 10.)
    }
}

impl FormView {
    fn on_field(
        &mut self,
        index: usize,
        event: &FieldEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            FieldEvent::Changed => self.changed(index, window, cx),
            FieldEvent::Enter => self.accept(window, cx),
        }
    }

    fn header_links(&self, dark: bool) -> Option<impl IntoElement> {
        let links = self.request.links.clone();
        if links.is_empty() {
            return None;
        }
        let color = if dark {
            rgb(0x8F_BB_E0)
        } else {
            rgb(0x3A_78_BC)
        };
        let mut row = h_flex().flex_wrap().gap_x_4().gap_y_1();
        for (index, (label, url)) in links.iter().cloned().enumerate() {
            row = row.child(
                div()
                    .id(("form-link", index))
                    .text_sm()
                    .text_color(color)
                    .underline()
                    .cursor_pointer()
                    .tooltip(crate::tooltip::hover(url.clone()))
                    .on_click(move |_, _, cx| cx.open_url(&url))
                    .child(label),
            );
        }
        if links.len() > 1 {
            row = row.child(
                Button::new("form-links-all")
                    .small()
                    .icon(LucideIcon::ExternalLink)
                    .label("Open all")
                    .on_click(move |_, _, cx| {
                        for (_, url) in &links {
                            cx.open_url(url);
                        }
                    }),
            );
        }
        Some(row)
    }

    fn row(
        &self,
        index: usize,
        dark: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let field = &self.request.fields[index];
        let editor = match &self.editors[index] {
            Editor::Line(input) => h_flex()
                .w_full()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(crate::field_chrome::wrap_fill_plain(
                            input,
                            window,
                            cx,
                            Input::new(input),
                        )),
                )
                .children(self.line_buttons(index, cx))
                .into_any_element(),
            Editor::Number(input) => div()
                .w(px(180.))
                .child(NumberInput::new(input).bg(crate::field_chrome::field_fill(cx)))
                .into_any_element(),
            Editor::Combo(field) => field.clone().into_any_element(),
            Editor::Date(field) => field.clone().into_any_element(),
            Editor::Area(input) => self.area(index, input, cx).into_any_element(),
            Editor::Flag(checked) => h_flex()
                .h(px(32.))
                .child(
                    Checkbox::new(("form-flag", index))
                        .checked(*checked)
                        .on_click(cx.listener(move |form, checked: &bool, window, cx| {
                            form.editors[index] = Editor::Flag(*checked);
                            form.changed(index, window, cx);
                        })),
                )
                .into_any_element(),
            Editor::Images(editor) => self
                .images(index, editor, dark, window, cx)
                .into_any_element(),
        };
        let offer = self.offer.as_ref().filter(|offer| offer.index == index);
        h_flex()
            .w_full()
            .flex_shrink_0()
            .items_start()
            .gap_3()
            .child(
                div()
                    .w(px(LABEL_WIDTH))
                    .flex_shrink_0()
                    .pt(px(6.))
                    .text_sm()
                    .text_color(main_text(dark))
                    .child(format!("{}:", field.name)),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_2()
                    .child(editor)
                    .children(offer.map(|offer| self.offer_row(offer, cx))),
            )
    }

    fn line_buttons(&self, index: usize, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let field = &self.request.fields[index];
        if field.kind == "url" {
            return vec![Button::new(("form-open", index))
                .icon(LucideIcon::ExternalLink)
                .label("Open")
                .on_click(cx.listener(move |form, _, _, cx| form.open_link(index, cx)))
                .into_any_element()];
        }
        if field.has_link(LINK_APPEND_TO_NOTE_NAME) {
            return vec![Button::new(("form-to-title", index))
                .icon(LucideIcon::TextCursorInput)
                .label("To title")
                .tooltip("Append a shortened street and house number to the title")
                .on_click(cx.listener(move |form, _, window, cx| {
                    form.address_to_title(index, window, cx);
                }))
                .into_any_element()];
        }
        if field.kind != "coordinates" {
            return Vec::new();
        }
        let entity = cx.weak_entity();
        let check = DropdownButton::new(("form-map", index))
            .button(
                Button::new(("form-map-main", index))
                    .icon(LucideIcon::Map)
                    .label("Check")
                    .tooltip("Open the point in Google Maps")
                    .on_click(cx.listener(move |form, _, _, cx| form.open_map(index, 0, cx))),
            )
            .dropdown_menu(move |mut menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                for (service, name) in MAP_SERVICES.into_iter().enumerate() {
                    let entity = entity.clone();
                    menu = menu.item(PopupMenuItem::new(name).on_click(move |_, _, cx| {
                        let _ = entity.update(cx, |form, cx| form.open_map(index, service, cx));
                    }));
                }
                menu
            });
        let entity = cx.weak_entity();
        let extract = DropdownButton::new(("form-extract", index))
            .button(
                Button::new(("form-extract-main", index))
                    .icon(LucideIcon::MapPin)
                    .label("Extract")
                    .tooltip("Extract coordinates from a map link or from images")
                    .on_click(cx.listener(move |form, _, window, cx| {
                        form.extract_from_map(index, 0, window, cx);
                    })),
            )
            .dropdown_menu(move |mut menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                for (service, name) in MAP_SERVICES.into_iter().enumerate() {
                    let entity = entity.clone();
                    menu = menu.item(PopupMenuItem::new(name).on_click(move |_, window, cx| {
                        let _ = entity.update(cx, |form, cx| {
                            form.extract_from_map(index, service, window, cx);
                        });
                    }));
                }
                let entity = entity.clone();
                menu.item(
                    PopupMenuItem::new("From images").on_click(move |_, window, cx| {
                        let _ = entity.update(cx, |form, cx| {
                            form.coordinates_from_images(index, window, cx);
                        });
                    }),
                )
            });
        vec![check.into_any_element(), extract.into_any_element()]
    }

    fn area(
        &self,
        index: usize,
        input: &Entity<TextareaState>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        h_flex()
            .w_full()
            .items_start()
            .gap_2()
            .child(
                div().flex_1().min_w_0().child(
                    Textarea::new(input)
                        .w_full()
                        .bg(crate::field_chrome::field_fill(cx)),
                ),
            )
            .child(
                v_flex()
                    .w(px(SIDE_BUTTON_WIDTH))
                    .flex_shrink_0()
                    .gap_2()
                    .child(
                        Button::new(("form-fix", index))
                            .w_full()
                            .icon(LucideIcon::Sparkles)
                            .label("Fix with AI")
                            .disabled(self.busy)
                            .on_click(cx.listener(move |form, _, window, cx| {
                                form.fix_text(index, window, cx);
                            })),
                    )
                    .child(
                        Button::new(("form-speech", index))
                            .w_full()
                            .icon(LucideIcon::Mic)
                            .label("Speech to text")
                            .disabled(self.busy)
                            .on_click(cx.listener(move |form, _, window, cx| {
                                form.speech_to_text(index, window, cx);
                            })),
                    ),
            )
    }

    fn images(
        &self,
        index: usize,
        editor: &ImagesEditor,
        dark: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let field = &self.request.fields[index];
        let (zone, buttons) = editor
            .list
            .update(cx, |list, cx| (list.zone(cx), list.buttons(cx)));
        let mut hint = String::from("Base name for images saved to img/. Files are named base_01, base_02, … Default is the date");
        if let Some(name) = &field.link {
            hint.push_str(&format!(
                "; when {name} is filled, it is replaced by a slug from that field"
            ));
        }
        hint.push('.');
        let label = if field.kind == "image" {
            "Filename:"
        } else {
            "Filename base:"
        };
        v_flex()
            .w_full()
            .gap_2()
            .child(zone)
            .child(h_flex().gap_2().children(buttons))
            .when(self.index_of("Date").is_some(), |el| {
                el.child(
                    h_flex()
                        .id(("form-base", index))
                        .w_full()
                        .gap_2()
                        .tooltip(crate::tooltip::hover(hint))
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_sm()
                                .text_color(muted_text(dark))
                                .child(label),
                        )
                        .child(div().flex_1().min_w_0().child(
                            crate::field_chrome::wrap_fill_plain(
                                &editor.base,
                                window,
                                cx,
                                Input::new(&editor.base),
                            ),
                        )),
                )
            })
    }

    fn offer_row(&self, offer: &Offer, cx: &mut Context<Self>) -> impl IntoElement {
        let index = offer.index;
        let coordinates = offer.coordinates.clone();
        h_flex()
            .w_full()
            .gap_2()
            .px_2()
            .py_1p5()
            .rounded_md()
            .border_1()
            .border_color(rgb(0xFF_B7_4D))
            .bg(rgb(0xFF_F8_E1))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_sm()
                    .text_color(rgb(0x1A_1A_1A))
                    .child(format!(
                        "Images have different coordinates: {coordinates}. Update the field?"
                    )),
            )
            .child(
                Button::new("offer-keep")
                    .small()
                    .icon(LucideIcon::X)
                    .label("Keep")
                    .on_click(cx.listener(|form, _, _, cx| {
                        form.offer = None;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("offer-update")
                    .small()
                    .primary()
                    .icon(LucideIcon::CircleCheck)
                    .label("Update")
                    .on_click(cx.listener(move |form, _, window, cx| {
                        form.set_text(index, &coordinates, window, cx);
                        form.changed(index, window, cx);
                    })),
            )
    }

    fn entries(&self, dark: bool, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let (entries, _) = self.request.browser.as_ref()?;
        let filter = self.filter.clone()?;
        let text = filter.read(cx).value().trim().to_lowercase();
        let mut list = scroll_list("form-entries").child(select_row(
            "form-entry-new".into(),
            "➕ Add new Entry",
            "",
            self.entry.is_none(),
            dark,
            cx.listener(|form, _: &ClickEvent, window, cx| form.select_entry(None, window, cx)),
        ));
        let mut group = "";
        for (index, entry) in entries.iter().enumerate() {
            let found = format!("{} {}", entry.group, entry.label).to_lowercase();
            if !found.contains(&text) {
                continue;
            }
            if group != entry.group {
                group = &entry.group;
                list = list.child(
                    div()
                        .flex_shrink_0()
                        .px_2()
                        .pt_2()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(muted_text(dark))
                        .child(entry.group.clone()),
                );
            }
            let chosen = entry.clone();
            list = list.child(select_row(
                format!("form-entry-{index}"),
                &entry.label,
                "",
                self.entry.as_ref() == Some(entry),
                dark,
                cx.listener(move |form, _: &ClickEvent, window, cx| {
                    form.select_entry(Some(chosen.clone()), window, cx);
                }),
            ));
        }
        Some(
            v_flex()
                .w(px(ENTRIES_WIDTH))
                .flex_shrink_0()
                .min_h_0()
                .gap_2()
                .child(
                    Input::new(&filter)
                        .prefix(crate::field_chrome::search_prefix(cx))
                        .bg(crate::field_chrome::field_fill(cx)),
                )
                .child(list_frame(list, dark, cx).flex_1()),
        )
    }

    fn buttons(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let tip = "Fill empty template fields from text and/or screenshots via BotHub. Does not fill Review or attach images to the note.";
        h_flex()
            .flex_shrink_0()
            .gap_2()
            .child(
                Button::new("form-ai")
                    .icon(LucideIcon::Sparkles)
                    .label("Fill with AI")
                    .tooltip(tip)
                    .disabled(self.busy)
                    .on_click(cx.listener(|form, _, window, cx| form.fill_with_ai(window, cx))),
            )
            .child(div().flex_1())
            .child(
                Button::new("form-cancel")
                    .icon(LucideIcon::X)
                    .label("Cancel")
                    .on_click(|_, window, _| window.remove_window()),
            )
            .child(
                Button::new("form-ok")
                    .primary()
                    .icon(LucideIcon::CircleCheck)
                    .label("OK")
                    .disabled(self.busy)
                    .on_click(cx.listener(|form, _, window, cx| form.accept(window, cx))),
            )
    }

    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let mut rows = v_flex()
            .id("form-rows")
            .flex_1()
            .min_h_0()
            .min_w_0()
            .gap_3()
            .pr_4();
        for index in 0..self.editors.len() {
            rows = rows.child(self.row(index, dark, window, cx));
        }
        let content = v_flex()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|form, event: &KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                match key.key.as_str() {
                    "escape" => window.remove_window(),
                    "enter" if form.focus.is_focused(window) => form.accept(window, cx),
                    "v" if key.modifiers.secondary(cx) && form.focus.is_focused(window) => {
                        form.paste_picture(cx);
                    }
                    _ => {}
                }
            }))
            .capture_action(cx.listener(|form, _: &Paste, _, cx| {
                if form.paste_picture(cx) {
                    cx.stop_propagation();
                }
            }))
            .child(crate::dialog_chrome::title_bar(
                format!("{} - Harrix Swiss Knife", self.request.title),
                window,
                cx,
            ))
            .child(
                v_flex()
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_3()
                    .children(self.header_links(dark))
                    .child(
                        h_flex()
                            .w_full()
                            .flex_1()
                            .min_h_0()
                            .items_stretch()
                            .gap_3()
                            .children(self.entries(dark, cx))
                            .child(rows.overflow_y_scrollbar()),
                    )
                    .child(self.buttons(cx)),
            );
        crate::dialog_chrome::fit_height(content, MAX_HEIGHT, window, cx)
    }
}

impl Render for FormView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

#[cfg(test)]
mod tests {
    use super::clean_number;
    use core::prelude::v1::test;

    #[test]
    fn numbers_are_written_in_one_way() {
        assert_eq!(clean_number("float", "8,5"), "8.5");
        assert_eq!(clean_number("float", "9.0"), "9");
        assert_eq!(clean_number("float", "250"), "100");
        assert_eq!(clean_number("int", ""), "0");
        assert_eq!(clean_number("int", "3"), "3");
    }
}
