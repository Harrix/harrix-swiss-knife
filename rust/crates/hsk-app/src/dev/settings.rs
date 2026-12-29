//! Native Settings-style editor for `config.json`.
//!
//! Layout matches Python `SettingsEditorDialog`: search, category nav, Win11
//! setting cards, and the same app-window placement as the other trackers.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Disableable as _, Icon, IndexPath, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use serde_json::Value;

const CLEAR_GOAL_CHOICES: [(&str, &str); 3] = [
    (
        "relaxed_expert",
        "Easy-Hard: SS Full Combo · Expert / Expert+: any clear",
    ),
    ("ss_full_combo", "All charts: SS Full Combo"),
    ("any_clear", "All charts: any clear"),
];

struct FieldEditors {
    line: Option<Entity<InputState>>,
    area: Option<Entity<TextareaState>>,
    snippet: Option<Entity<TextareaState>>,
    choice: Option<Entity<SelectState<SearchableVec<String>>>>,
}

struct SettingsView {
    root: PathBuf,
    path: PathBuf,
    data: Value,
    saved: Value,
    key_order: Vec<String>,
    categories: Vec<String>,
    selected: usize,
    status: String,
    app_id: Option<String>,
    window_title: String,
    dark: bool,
    search: Entity<InputState>,
    editors: HashMap<String, FieldEditors>,
    expanded: HashSet<String>,
    nav_scroll: ScrollHandle,
    fields_scroll: ScrollHandle,
    _search_sub: Subscription,
    _editor_subs: Vec<Subscription>,
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl SettingsView {
    fn new(
        root: PathBuf,
        path: PathBuf,
        data: Value,
        categories: Vec<String>,
        app_id: Option<String>,
        window_title: String,
        dark: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let saved = data.clone();
        let key_order = data
            .as_object()
            .map(|obj| obj.keys().cloned().collect())
            .unwrap_or_default();
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Find a setting"));
        let search_sub = cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        Self {
            root,
            path,
            data,
            saved,
            key_order,
            categories,
            selected: 0,
            status: String::new(),
            app_id,
            window_title,
            dark,
            search,
            editors: HashMap::new(),
            expanded: HashSet::new(),
            nav_scroll: ScrollHandle::new(),
            fields_scroll: ScrollHandle::new(),
            _search_sub: search_sub,
            _editor_subs: Vec::new(),
        }
    }

    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        self.ensure_editors(window, cx);
        let text: Hsla = if self.dark {
            rgb(0xF3_F3_F3).into()
        } else {
            rgb(0x12_2A_3A).into()
        };
        let muted: Hsla = if self.dark {
            rgb(0xA0_A0_A0).into()
        } else {
            rgb(0x5C_63_70).into()
        };
        let query = self.search.read(cx).value().trim().to_lowercase();
        let category = self
            .categories
            .get(self.selected)
            .cloned()
            .unwrap_or_else(|| "General".into());
        let page_title = if query.is_empty() {
            category.clone()
        } else {
            "Search results".into()
        };
        let page_caption = if query.is_empty() {
            category_description(&category).to_string()
        } else {
            "Settings whose names match the query.".into()
        };
        let dirty = self.any_dirty(cx);
        let status = if dirty {
            "Unsaved changes".to_string()
        } else {
            self.status.clone()
        };
        let content_w = (f32::from(window.viewport_size().width)
            - crate::caption_chrome::TITLEBAR_CONTROLS_W)
            .max(200.);
        v_flex()
            .size_full()
            .bg(crate::dialog_chrome::fill(cx))
            .child(
                crate::caption_chrome::caption_title_bar()
                    .h(px(crate::caption_chrome::CAPTION_ROW_PX))
                    .child(
                        h_flex()
                            .h_full()
                            .w(px(content_w))
                            .items_center()
                            .child(div().flex_1().min_w_0().child(
                                crate::caption_chrome::caption_icon_title(
                                    crate::caption_chrome::app_caption_icon_path(cx),
                                    self.window_title.clone(),
                                    self.window_title.clone(),
                                    text,
                                    window,
                                ),
                            ))
                            .child(crate::caption_chrome::caption_theme_toggle(
                                "settings-theme",
                                "settings-theme-btn",
                                self.dark,
                                text,
                                cx.listener(|this, _, _, cx| {
                                    crate::caption_chrome::toggle_cached_theme(&mut this.dark, cx);
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_3()
                    .child(
                        h_flex()
                            .w_full()
                            .gap_2()
                            .items_center()
                            .child(
                                div().flex_1().min_w_0().child(
                                    Input::new(&self.search)
                                        .bg(crate::field_chrome::field_fill(cx))
                                        .prefix(crate::field_chrome::search_prefix(cx)),
                                ),
                            )
                            .child(
                                Button::new("settings-open-json")
                                    .icon(LucideIcon::Braces)
                                    .label("Open Settings (JSON)")
                                    .tooltip("Open config.json in the configured editor")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open_config_json(cx);
                                    })),
                            ),
                    )
                    .child(
                        h_flex()
                            .flex_1()
                            .min_h_0()
                            .gap_3()
                            .child(div().w(px(240.)).h_full().flex_shrink_0().child(
                                crate::scroll_pane::vertical(
                                    "settings-nav",
                                    &self.nav_scroll,
                                    self.render_nav(text, muted, cx),
                                ),
                            ))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .h_full()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_xl()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(text)
                                            .child(page_title),
                                    )
                                    .child(div().text_sm().text_color(muted).child(page_caption))
                                    .child(crate::scroll_pane::vertical(
                                        "settings-fields",
                                        &self.fields_scroll,
                                        self.render_fields(&query, text, muted, cx),
                                    )),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(div().text_sm().text_color(muted).flex_1().child(status))
                            .child(
                                Button::new("settings-cancel")
                                    .icon(LucideIcon::X)
                                    .label("Close")
                                    .tooltip("Close")
                                    .on_click(|_, window, _| window.remove_window()),
                            )
                            .child(
                                Button::new("settings-save")
                                    .primary()
                                    .icon(LucideIcon::Save)
                                    .label("Save all")
                                    .tooltip("Save this setting to config.json")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.save_all(cx);
                                    })),
                            ),
                    ),
            )
    }

    fn render_nav(&self, text: Hsla, muted: Hsla, cx: &mut Context<Self>) -> impl IntoElement {
        let mut nav = v_flex().gap_1().p_1();
        for (index, name) in self.categories.iter().enumerate() {
            let selected = index == self.selected;
            let icon = category_icon(name);
            nav = nav.child(
                h_flex()
                    .id(SharedString::from(format!("settings-cat-{index}")))
                    .w_full()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .items_center()
                    .text_sm()
                    .text_color(text)
                    .when(selected, |el| {
                        el.bg(if self.dark {
                            rgb(0x2A_3F_55)
                        } else {
                            rgb(0xEA_F1_F8)
                        })
                    })
                    .when(!selected, |el| {
                        el.hover(|style| {
                            style.bg(if self.dark {
                                rgb(0x2A_2A_2A)
                            } else {
                                rgb(0xF3_F7_FB)
                            })
                        })
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.selected = index;
                        this.search.update(cx, |search, cx| {
                            search.set_value("", window, cx);
                        });
                        cx.notify();
                    }))
                    .child(Icon::new(icon).text_color(if selected { text } else { muted }))
                    .child(name.clone()),
            );
        }
        nav
    }

    fn render_fields(
        &self,
        query: &str,
        text: Hsla,
        muted: Hsla,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut body = v_flex().gap_3().pb_4();
        if query.is_empty() {
            let category = self
                .categories
                .get(self.selected)
                .cloned()
                .unwrap_or_else(|| "General".into());
            let fields = category_fields(&self.data, &category, self.app_id.as_deref());
            body = body.child(self.render_groups(&category, &fields, text, muted, cx));
        } else {
            for category in &self.categories {
                let fields: Vec<_> = category_fields(&self.data, category, self.app_id.as_deref())
                    .into_iter()
                    .filter(|(key, _)| key.to_lowercase().contains(query))
                    .collect();
                if fields.is_empty() {
                    continue;
                }
                body = body
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text)
                            .child(category.clone()),
                    )
                    .child(self.render_groups(category, &fields, text, muted, cx));
            }
        }
        body.into_any_element()
    }

    fn render_groups(
        &self,
        category: &str,
        fields: &[(String, Value)],
        text: Hsla,
        muted: Hsla,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut simple = Vec::new();
        let mut advanced = Vec::new();
        for (key, value) in fields {
            if is_advanced_setting(key, value) {
                advanced.push((key.clone(), value.clone()));
            } else {
                simple.push((key.clone(), value.clone()));
            }
        }
        let mut groups = v_flex().gap_3();
        if !simple.is_empty() {
            groups = groups.child(self.render_group("Options", category, &simple, text, muted, cx));
        }
        if !advanced.is_empty() {
            groups =
                groups.child(self.render_group("Advanced", category, &advanced, text, muted, cx));
        }
        groups.into_any_element()
    }

    fn render_group(
        &self,
        title: &str,
        category: &str,
        fields: &[(String, Value)],
        text: Hsla,
        muted: Hsla,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut group = v_flex().gap_1().child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(text)
                .child(title.to_string()),
        );
        for (key, value) in fields {
            group = group.child(self.render_card(category, key, value, text, muted, cx));
        }
        group.into_any_element()
    }

    fn render_card(
        &self,
        category: &str,
        key: &str,
        value: &Value,
        text: Hsla,
        muted: Hsla,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let widget_key = field_id(category, key);
        let advanced = is_advanced_setting(key, value);
        let expanded = self.expanded.contains(&widget_key);
        let dirty = self.field_dirty(category, key, cx);
        let folder = matches!(value, Value::String(path) if is_folder_path_setting(key, path));
        let snippet = matches!(value, Value::String(path) if is_snippet_setting(path));
        let card_bg = if self.dark {
            rgb(0x2A_2A_2A)
        } else {
            rgb(0xFF_FF_FF)
        };
        let border = if self.dark {
            rgb(0x3A_3A_3A)
        } else {
            rgb(0xDB_DB_DB)
        };
        let mut card = v_flex()
            .w_full()
            .rounded_md()
            .border_1()
            .border_color(border)
            .bg(card_bg)
            .px_4()
            .py_3()
            .gap_2();
        let header = h_flex()
            .id(SharedString::from(format!("settings-card-{widget_key}")))
            .w_full()
            .gap_3()
            .items_center()
            .when(advanced, |el| {
                let toggle_key = widget_key.clone();
                el.cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.expanded.insert(toggle_key.clone()) {
                            this.expanded.remove(&toggle_key);
                        }
                        cx.notify();
                    }))
            })
            .child(Icon::new(setting_icon(key, value)).text_color(muted))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_0()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text)
                            .child(setting_title(key)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child(setting_description(key, value)),
                    ),
            )
            .child(self.render_trailing(category, key, value, dirty, cx))
            .when(advanced, |el| {
                el.child(
                    Icon::new(if expanded {
                        LucideIcon::ChevronUp
                    } else {
                        LucideIcon::ChevronDown
                    })
                    .text_color(muted),
                )
            });
        card = card.child(header);
        if folder {
            if let Some(line) = self
                .editors
                .get(&widget_key)
                .and_then(|item| item.line.clone())
            {
                let path_text = line.read(cx).value().to_string();
                let can_open = folder_path_from_text(&path_text).is_some();
                card = card.child(
                    h_flex()
                        .w_full()
                        .gap_2()
                        .pl(px(28.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(Input::new(&line).bg(crate::field_chrome::field_fill(cx))),
                        )
                        .child(
                            Button::new(SharedString::from(format!(
                                "settings-open-folder-{widget_key}"
                            )))
                            .icon(LucideIcon::FolderOpen)
                            .tooltip("Open folder")
                            .disabled(!can_open)
                            .on_click({
                                let path_text = path_text.clone();
                                move |_, _, _| {
                                    if let Some(folder) = folder_path_from_text(&path_text) {
                                        let _ = harrix_rslib::file::open_file_or_folder(&folder);
                                    }
                                }
                            }),
                        ),
                );
            }
        }
        if advanced && expanded {
            card = card.child(self.render_advanced_body(category, key, value, snippet, cx));
        }
        card.into_any_element()
    }

    fn render_trailing(
        &self,
        category: &str,
        key: &str,
        value: &Value,
        dirty: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let widget_key = field_id(category, key);
        let mut row = h_flex().gap_2().items_center().flex_shrink_0();
        if matches!(value, Value::Bool(_)) {
            let checked = self
                .data
                .pointer(&json_pointer(category, key))
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let cat = category.to_string();
            let field = key.to_string();
            row = row.child(
                Switch::new(SharedString::from(format!("settings-toggle-{widget_key}")))
                    .checked(checked)
                    .on_click(cx.listener(move |this, on: &bool, _, cx| {
                        set_value(&mut this.data, &cat, &field, Value::Bool(*on));
                        cx.notify();
                    })),
            );
        } else if key == "beat_saber_clear_goal" {
            if let Some(choice) = self
                .editors
                .get(&widget_key)
                .and_then(|item| item.choice.clone())
            {
                row = row.child(
                    div()
                        .w(px(280.))
                        .child(Select::new(&choice).bg(crate::field_chrome::field_fill(cx))),
                );
            }
        } else if !is_advanced_setting(key, value)
            && !matches!(value, Value::String(path) if is_folder_path_setting(key, path))
        {
            if let Some(line) = self
                .editors
                .get(&widget_key)
                .and_then(|item| item.line.clone())
            {
                row = row.child(
                    div()
                        .w(px(220.))
                        .child(Input::new(&line).bg(crate::field_chrome::field_fill(cx))),
                );
            }
        }
        if matches!(value, Value::String(path) if is_snippet_setting(path)) {
            let path_text = self
                .editors
                .get(&widget_key)
                .and_then(|item| item.line.as_ref())
                .map(|line| line.read(cx).value().to_string())
                .unwrap_or_else(|| value.as_str().unwrap_or("").to_string());
            let can_open =
                snippet_path_from_text(&path_text, &self.root).is_some_and(|path| path.is_file());
            let root = self.root.clone();
            row = row.child(
                Button::new(SharedString::from(format!(
                    "settings-open-snippet-{widget_key}"
                )))
                .icon(LucideIcon::NotebookPen)
                .tooltip("Open snippet in editor")
                .disabled(!can_open)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_snippet(&path_text, &root, cx);
                })),
            );
        }
        let cat = category.to_string();
        let field = key.to_string();
        row = row.child(
            Button::new(SharedString::from(format!("settings-save-{widget_key}")))
                .primary()
                .icon(LucideIcon::Save)
                .label("Save")
                .tooltip("Save this setting to config.json")
                .disabled(!dirty)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.save_field(&cat, &field, cx);
                })),
        );
        row.into_any_element()
    }

    fn render_advanced_body(
        &self,
        category: &str,
        key: &str,
        value: &Value,
        snippet: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let widget_key = field_id(category, key);
        let mut body = v_flex().w_full().gap_2().pl(px(28.));
        if snippet {
            if let Some(line) = self
                .editors
                .get(&widget_key)
                .and_then(|item| item.line.clone())
            {
                body = body.child(Input::new(&line).bg(crate::field_chrome::field_fill(cx)));
            }
            if let Some(area) = self
                .editors
                .get(&widget_key)
                .and_then(|item| item.snippet.clone())
            {
                body = body.child(Textarea::new(&area).bg(crate::field_chrome::field_fill(cx)));
            }
        } else if let Some(area) = self
            .editors
            .get(&widget_key)
            .and_then(|item| item.area.clone())
        {
            body = body.child(Textarea::new(&area).bg(crate::field_chrome::field_fill(cx)));
        } else {
            body = body.child(div().text_sm().child(display_value(value)));
        }
        body.into_any_element()
    }

    fn ensure_editors(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let query = self.search.read(cx).value().trim().to_lowercase();
        let categories = if query.is_empty() {
            self.categories
                .get(self.selected)
                .cloned()
                .into_iter()
                .collect::<Vec<_>>()
        } else {
            self.categories.clone()
        };
        for category in categories {
            let fields = category_fields(&self.data, &category, self.app_id.as_deref());
            for (key, value) in fields {
                if !query.is_empty() && !key.to_lowercase().contains(&query) {
                    continue;
                }
                self.ensure_field(&category, &key, &value, window, cx);
            }
        }
    }

    fn ensure_field(
        &mut self,
        category: &str,
        key: &str,
        value: &Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let widget_key = field_id(category, key);
        if self.editors.contains_key(&widget_key) {
            return;
        }
        let mut editors = FieldEditors {
            line: None,
            area: None,
            snippet: None,
            choice: None,
        };
        if key == "beat_saber_clear_goal" {
            let current = value.as_str().unwrap_or("relaxed_expert");
            let labels: Vec<String> = CLEAR_GOAL_CHOICES
                .iter()
                .map(|(_, label)| (*label).to_string())
                .collect();
            let index = CLEAR_GOAL_CHOICES
                .iter()
                .position(|(id, _)| *id == current)
                .unwrap_or(0);
            let choice = cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(labels),
                    Some(IndexPath::new(index)),
                    window,
                    cx,
                )
            });
            self._editor_subs.push(cx.subscribe(
                &choice,
                |_, _, _: &SelectEvent<SearchableVec<String>>, cx| cx.notify(),
            ));
            editors.choice = Some(choice);
        } else if is_advanced_setting(key, value) {
            if let Value::String(path) = value {
                if is_snippet_setting(path) {
                    let path = path.clone();
                    let line = cx.new(|cx| InputState::new(window, cx).default_value(path.clone()));
                    self.watch_input(&line, cx);
                    editors.line = Some(line);
                    let content = snippet_path_from_text(&path, &self.root)
                        .filter(|file| file.is_file())
                        .and_then(|file| std::fs::read_to_string(file).ok())
                        .unwrap_or_default();
                    let snippet =
                        cx.new(|cx| TextareaState::new(window, cx).default_value(content));
                    self.watch_area(&snippet, cx);
                    editors.snippet = Some(snippet);
                }
            }
            if editors.line.is_none() {
                let json = serde_json::to_string_pretty(value).unwrap_or_default();
                let area = cx.new(|cx| TextareaState::new(window, cx).default_value(json));
                self.watch_area(&area, cx);
                editors.area = Some(area);
            }
        } else if !matches!(value, Value::Bool(_)) {
            let shown = display_value(value);
            let line = cx.new(|cx| InputState::new(window, cx).default_value(shown));
            self.watch_input(&line, cx);
            editors.line = Some(line);
        }
        self.editors.insert(widget_key, editors);
    }

    fn watch_input(&mut self, input: &Entity<InputState>, cx: &mut Context<Self>) {
        self._editor_subs
            .push(cx.subscribe(input, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }));
    }

    fn watch_area(&mut self, area: &Entity<TextareaState>, cx: &mut Context<Self>) {
        self._editor_subs
            .push(cx.subscribe(area, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }));
    }

    fn field_dirty(&self, category: &str, key: &str, cx: &App) -> bool {
        current_value(&self.data, &self.editors, &self.root, category, key, cx)
            != lookup_saved(&self.saved, category, key)
            || snippet_dirty(&self.editors, &self.root, category, key, cx)
    }

    fn any_dirty(&self, cx: &App) -> bool {
        for category in &self.categories {
            for (key, _) in category_fields(&self.data, category, self.app_id.as_deref()) {
                if self.field_dirty(category, &key, cx) {
                    return true;
                }
            }
        }
        false
    }

    fn apply_editors(&mut self, cx: &App) {
        let categories = self.categories.clone();
        for category in categories {
            for (key, _) in category_fields(&self.data, &category, self.app_id.as_deref()) {
                let value =
                    current_value(&self.data, &self.editors, &self.root, &category, &key, cx);
                set_value(&mut self.data, &category, &key, value);
            }
        }
    }

    fn save_field(&mut self, _category: &str, _key: &str, cx: &mut Context<Self>) {
        self.save_all(cx);
    }

    fn save_all(&mut self, cx: &mut Context<Self>) {
        self.apply_editors(cx);
        let assembled = assemble_config(&self.data, &self.key_order);
        match std::fs::write(&self.path, harrix_rslib::dev::dumps_pretty_json(&assembled)) {
            Ok(()) => {
                if !self.persist_snippets(cx) {
                    return;
                }
                self.data = assembled.clone();
                self.saved = assembled;
                self.key_order = self
                    .data
                    .as_object()
                    .map(|obj| obj.keys().cloned().collect())
                    .unwrap_or_default();
                self.status = "Saved to config.json".into();
            }
            Err(err) => self.status = format!("Save failed: {err}"),
        }
        cx.notify();
    }

    fn persist_snippets(&mut self, cx: &App) -> bool {
        for (widget_key, editors) in &self.editors {
            let Some(line) = editors.line.as_ref() else {
                continue;
            };
            let Some(area) = editors.snippet.as_ref() else {
                continue;
            };
            let path_text = line.read(cx).value().to_string();
            let Some(path) = snippet_path_from_text(&path_text, &self.root) else {
                continue;
            };
            if let Some(parent) = path.parent() {
                if let Err(err) = std::fs::create_dir_all(parent) {
                    self.status = format!("Save failed: {err}");
                    return false;
                }
            }
            if let Err(err) = std::fs::write(&path, area.read(cx).value().to_string()) {
                self.status = format!("Failed to save snippet {widget_key}: {err}");
                return false;
            }
        }
        true
    }

    fn open_config_json(&mut self, cx: &mut Context<Self>) {
        self.apply_editors(cx);
        let editor = self
            .data
            .get("editor")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if editor.is_empty() {
            match harrix_rslib::file::open_file_or_folder(&self.path) {
                Ok(()) => self.status = "Opened config.json in editor".into(),
                Err(err) => self.status = format!("Open failed: {err}"),
            }
        } else {
            match harrix_rslib::dev::open_in_editor(&editor, &self.root, self.path.clone(), None) {
                Ok(_) => self.status = "Opened config.json in editor".into(),
                Err(err) => self.status = format!("Open failed: {err}"),
            }
        }
        cx.notify();
    }

    fn open_snippet(&mut self, path_text: &str, root: &Path, cx: &mut Context<Self>) {
        let Some(path) = snippet_path_from_text(path_text, root) else {
            self.status = "Snippet file does not exist.".into();
            cx.notify();
            return;
        };
        let editor = self
            .data
            .get("editor")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let result = if editor.is_empty() {
            harrix_rslib::file::open_file_or_folder(&path).map_err(|err| err.to_string())
        } else {
            harrix_rslib::dev::open_in_editor(&editor, root, path, None)
                .map(|_| ())
                .map_err(|err| err.to_string())
        };
        self.status = match result {
            Ok(()) => "Opened snippet in editor".into(),
            Err(err) => format!("Open failed: {err}"),
        };
        cx.notify();
    }
}

pub fn open(cx: &mut App, root: PathBuf, dark: bool) {
    open_for_app(cx, root, dark, "", "Settings - Harrix Swiss Knife");
}

/// Open Settings filtered to one tracker app, matching Python `SettingsEditorDialog`.
pub fn open_for_app(cx: &mut App, root: PathBuf, dark: bool, app_id: &str, window_title: &str) {
    let path = crate::config::config_file_path(&root);
    let data = harrix_rslib::dev::config_load(&path, false, false)
        .unwrap_or(Value::Object(Default::default()));
    let app_id = if app_id.is_empty() {
        None
    } else {
        Some(app_id.to_string())
    };
    let categories = categorize(&data, app_id.as_deref());
    let window_title = window_title.to_string();
    let shell_title = window_title.clone();
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(crate::window_placement::app_window_bounds(cx));
    options.window_min_size = Some(size(px(900.), px(520.)));
    options.is_resizable = true;
    let root_owned = root;
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::make_modal(crate::dialog_chrome::with_title(
            options,
            shell_title.clone(),
        )),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, cx, &shell_title);
            crate::window_placement::place_opened_app_window(&shell_title);
            let placed_title = shell_title.clone();
            window.defer(cx, move |_, _| {
                crate::window_placement::place_opened_app_window(&placed_title);
            });
            Theme::change(
                if dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                None,
                cx,
            );
            crate::fonts::apply_ui_font(cx);
            cx.new(|cx| {
                SettingsView::new(
                    root_owned,
                    path,
                    data,
                    categories,
                    app_id,
                    window_title,
                    dark,
                    window,
                    cx,
                )
            })
        },
    );
}

fn field_id(category: &str, key: &str) -> String {
    format!("{category}::{key}")
}

fn json_pointer(category: &str, key: &str) -> String {
    if category == "General" {
        format!("/{key}")
    } else {
        format!("/{category}/{key}")
    }
}

fn lookup_saved(data: &Value, category: &str, key: &str) -> Value {
    if category == "General" {
        data.get(key).cloned().unwrap_or(Value::Null)
    } else {
        data.get(category)
            .and_then(|item| item.get(key))
            .cloned()
            .unwrap_or(Value::Null)
    }
}

fn set_value(data: &mut Value, category: &str, key: &str, value: Value) {
    if category == "General" {
        if let Some(obj) = data.as_object_mut() {
            obj.insert(key.to_string(), value);
        }
    } else if let Some(obj) = data.get_mut(category).and_then(Value::as_object_mut) {
        obj.insert(key.to_string(), value);
    }
}

fn current_value(
    data: &Value,
    editors: &HashMap<String, FieldEditors>,
    _root: &Path,
    category: &str,
    key: &str,
    cx: &App,
) -> Value {
    let old = lookup_saved(data, category, key);
    if matches!(old, Value::Bool(_)) {
        return old;
    }
    let Some(editors) = editors.get(&field_id(category, key)) else {
        return old;
    };
    if let Some(choice) = editors.choice.as_ref() {
        if let Some(label) = choice.read(cx).selected_value() {
            if let Some((id, _)) = CLEAR_GOAL_CHOICES.iter().find(|(_, item)| item == label) {
                return Value::String((*id).to_string());
            }
        }
        return old;
    }
    if let Some(line) = editors.line.as_ref() {
        return parse_scalar(&old, &line.read(cx).value());
    }
    if let Some(area) = editors.area.as_ref() {
        return serde_json::from_str(&area.read(cx).value()).unwrap_or(old);
    }
    old
}

fn snippet_dirty(
    editors: &HashMap<String, FieldEditors>,
    root: &Path,
    category: &str,
    key: &str,
    cx: &App,
) -> bool {
    let Some(editors) = editors.get(&field_id(category, key)) else {
        return false;
    };
    let Some(area) = editors.snippet.as_ref() else {
        return false;
    };
    let path_text = editors
        .line
        .as_ref()
        .map(|line| line.read(cx).value().to_string())
        .unwrap_or_default();
    let current = area.read(cx).value().to_string();
    let saved = snippet_path_from_text(&path_text, root)
        .filter(|path| path.is_file())
        .and_then(|path| std::fs::read_to_string(path).ok())
        .unwrap_or_default();
    current != saved
}

fn parse_scalar(old: &Value, text: &str) -> Value {
    match old {
        Value::Number(number) if number.is_i64() || number.is_u64() => text
            .trim()
            .parse::<i64>()
            .map(Value::from)
            .unwrap_or_else(|_| Value::String(text.to_string())),
        Value::Number(_) => text
            .trim()
            .parse::<f64>()
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(Value::Number)
            .unwrap_or_else(|| Value::String(text.to_string())),
        _ => Value::String(text.to_string()),
    }
}

fn assemble_config(data: &Value, key_order: &[String]) -> Value {
    let Some(obj) = data.as_object() else {
        return data.clone();
    };
    let mut result = serde_json::Map::new();
    for key in key_order {
        if let Some(value) = obj.get(key) {
            result.insert(key.clone(), value.clone());
        }
    }
    for (key, value) in obj {
        result.entry(key.clone()).or_insert_with(|| value.clone());
    }
    Value::Object(result)
}

fn categorize(data: &Value, app_id: Option<&str>) -> Vec<String> {
    let mut names = vec!["General".to_string()];
    if let Some(obj) = data.as_object() {
        for (key, value) in obj {
            if value.as_object().is_some_and(|map| !map.is_empty()) {
                names.push(key.clone());
            }
        }
    }
    names
        .into_iter()
        .filter(|name| !category_fields(data, name, app_id).is_empty())
        .collect()
}

fn category_fields(data: &Value, category: &str, app_id: Option<&str>) -> Vec<(String, Value)> {
    let rows = if category == "General" {
        data.as_object()
            .map(|obj| {
                obj.iter()
                    .filter(|(_, value)| !value.as_object().is_some_and(|map| !map.is_empty()))
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    } else {
        data.get(category)
            .and_then(Value::as_object)
            .map(|obj| {
                obj.iter()
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
    let Some(app_id) = app_id else {
        return rows;
    };
    rows.into_iter()
        .filter(|(key, _)| {
            if category == "General" {
                key_belongs_to_app(key, app_id)
            } else if key_belongs_to_app(category, app_id) {
                true
            } else {
                nested_setting_belongs_to_app(category, key, app_id)
            }
        })
        .collect()
}

fn key_belongs_to_app(key: &str, app_id: &str) -> bool {
    let key_norm = key.to_lowercase().replace('-', "_");
    let app_norm = app_id.to_lowercase().replace('-', "_");
    if key_norm == app_norm
        || key_norm == format!("sqlite_{app_norm}")
        || key_norm.starts_with(&format!("{app_norm}_"))
    {
        return true;
    }
    match app_norm.as_str() {
        "habits" => key_norm.starts_with("habit_") || key_norm.starts_with("path_habit_"),
        "icons" => {
            key_norm.starts_with("path_vector_icons") || key_norm.starts_with("vector_icons_")
        }
        _ => false,
    }
}

fn nested_setting_belongs_to_app(category: &str, key: &str, app_id: &str) -> bool {
    if category == "apps" && matches!(key, "initial_count" | "load_more_count" | "local_language") {
        return matches!(app_id, "finance" | "fitness" | "food" | "habits");
    }
    key_belongs_to_app(key, app_id)
}

fn display_value(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn category_icon(name: &str) -> LucideIcon {
    match name {
        "General" => LucideIcon::Settings,
        "ai" => LucideIcon::Sparkles,
        "apps" => LucideIcon::LayoutGrid,
        "food_calorie_thresholds" => LucideIcon::Flame,
        "food_person_profile" => LucideIcon::User,
        "markdown_templates" => LucideIcon::FileText,
        "musicbee" => LucideIcon::Music,
        "personal_data" => LucideIcon::Folder,
        "prompts" => LucideIcon::MessageSquare,
        _ => LucideIcon::SlidersHorizontal,
    }
}

fn category_description(name: &str) -> &'static str {
    match name {
        "General" => "App-wide settings and defaults.",
        "ai" => "Language models and AI request options.",
        "apps" => "Per-app defaults shared by desktop trackers.",
        "food_calorie_thresholds" => "Calorie targets used by Food tracker.",
        "food_person_profile" => "Body profile used by Food tracker.",
        "markdown_templates" => "Templates for new Markdown notes.",
        "musicbee" => "MusicBee playlist and library paths.",
        "personal_data" => "Paths to personal folders and files.",
        "prompts" => "Prompt snippets sent to AI actions.",
        _ => "Edit values for this category. Save a card or use Save all.",
    }
}

fn setting_title(key: &str) -> String {
    match key {
        "beat_saber_clear_goal" => "Clear goal".into(),
        "beat_saber_clear_goal_require_screenshot" => "Require screenshot".into(),
        "beat_saber_new_clear_sync_window" => "New badge sync window".into(),
        _ => key.to_string(),
    }
}

fn setting_description(key: &str, value: &Value) -> String {
    match key {
        "beat_saber_clear_goal" => {
            return "When a chart counts as done for album cards, song detail colors, and Missing mode. Relaxed Expert is the default: Easy-Hard need SS Full Combo; Expert and Expert+ need any clear.".into();
        }
        "beat_saber_clear_goal_require_screenshot" => {
            return "When on, a chart counts as done for the clear goal only if that device also has a leaderboard screenshot file. Percentages, Missing mode, and album colors use the same rule.".into();
        }
        "beat_saber_new_clear_sync_window" => {
            return "How many recent Sync/Export saves per device (PC and Quest separately) still count as New. Default 3: clears from the last three PC syncs and the last three Quest syncs show the New badge.".into();
        }
        "finance_ai_screenshot_fab_enabled" => {
            return "Floating Add with AI screenshot button".into();
        }
        "path_notepad_pp_hunspell_usr" => {
            return "Notepad++ DSpellCheck Hunspell user dictionary (.usr)".into();
        }
        _ => {}
    }
    if matches!(value, Value::Bool(_)) {
        return "On or off".into();
    }
    if is_hotkey_bindings_setting(key, value) {
        return "Action shortcuts".into();
    }
    if matches!(value, Value::String(text) if is_hotkey_setting(key, text)) {
        return "Keyboard shortcut".into();
    }
    if matches!(value, Value::String(text) if is_snippet_setting(text)) {
        return "Snippet file path and content".into();
    }
    if matches!(value, Value::String(text) if is_folder_path_setting(key, text)) {
        return "Folder path".into();
    }
    match value {
        Value::Bool(_) => "bool".into(),
        Value::Number(number) if number.is_i64() || number.is_u64() => "int".into(),
        Value::Number(_) => "float".into(),
        Value::String(_) => "str".into(),
        _ => "JSON value".into(),
    }
}

fn setting_icon(key: &str, value: &Value) -> LucideIcon {
    match key {
        "beat_saber_clear_goal" => return LucideIcon::Trophy,
        "beat_saber_clear_goal_require_screenshot" | "finance_ai_screenshot_fab_enabled" => {
            return LucideIcon::Camera;
        }
        "beat_saber_new_clear_sync_window" => return LucideIcon::Clock,
        "path_notepad_pp_hunspell_usr" => return LucideIcon::NotebookPen,
        _ => {}
    }
    if matches!(value, Value::Bool(_)) {
        return LucideIcon::ToggleLeft;
    }
    if is_hotkey_bindings_setting(key, value)
        || matches!(value, Value::String(text) if is_hotkey_setting(key, text))
    {
        return LucideIcon::Keyboard;
    }
    if matches!(value, Value::String(text) if is_snippet_setting(text)) {
        return LucideIcon::FileCode;
    }
    if matches!(value, Value::String(text) if is_folder_path_setting(key, text)) {
        return LucideIcon::Folder;
    }
    if matches!(value, Value::Number(_)) {
        return LucideIcon::Hash;
    }
    if matches!(value, Value::String(_)) {
        return LucideIcon::Type;
    }
    LucideIcon::Braces
}

fn is_advanced_setting(key: &str, value: &Value) -> bool {
    if is_hotkey_bindings_setting(key, value) {
        return true;
    }
    if matches!(value, Value::String(text) if is_snippet_setting(text)) {
        return true;
    }
    !matches!(value, Value::Bool(_) | Value::Number(_) | Value::String(_))
}

fn is_snippet_setting(value: &str) -> bool {
    snippet_path_from_text(value, Path::new(".")).is_some()
}

fn snippet_path_from_text(text: &str, project_root: &Path) -> Option<PathBuf> {
    let stripped = text.trim();
    let relative = stripped.strip_prefix("snippet:")?.trim();
    if relative.is_empty() {
        return None;
    }
    Some(project_root.join(relative))
}

fn folder_path_from_text(text: &str) -> Option<PathBuf> {
    let stripped = text.trim();
    if stripped.is_empty() || stripped.starts_with("snippet:") {
        return None;
    }
    let path = PathBuf::from(stripped);
    path.is_dir().then_some(path)
}

fn is_folder_path_setting(key: &str, value: &str) -> bool {
    if folder_path_from_text(value).is_some() {
        return true;
    }
    is_folder_path_key(key, value)
}

fn is_folder_path_key(key: &str, value: &str) -> bool {
    let key_norm = key.to_lowercase().replace('-', "_");
    if key_norm == "path_totalcmd_ini"
        || key_norm.starts_with("sqlite_")
        || key_norm.starts_with("vscode_workspace")
    {
        return false;
    }
    let suffix = Path::new(value)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| format!(".{ext}").to_lowercase())
        .unwrap_or_default();
    if matches!(
        suffix.as_str(),
        ".code-workspace"
            | ".db"
            | ".ini"
            | ".json"
            | ".md"
            | ".sqlite"
            | ".txt"
            | ".yaml"
            | ".yml"
    ) {
        return false;
    }
    key_norm.starts_with("path_")
        || key_norm.ends_with("_root")
        || key_norm.ends_with("_folder")
        || key_norm.ends_with("_dir")
        || key_norm.contains("folder")
}

fn is_hotkey_bindings_setting(key: &str, value: &Value) -> bool {
    let Value::Array(items) = value else {
        return false;
    };
    let key_norm = key.to_lowercase().replace('-', "_");
    if key_norm == "hotkeys" {
        return items.is_empty() || items.iter().all(Value::is_object);
    }
    !items.is_empty() && items.iter().all(is_hotkey_binding_item)
}

fn is_hotkey_binding_item(item: &Value) -> bool {
    let Some(obj) = item.as_object() else {
        return false;
    };
    if obj
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .is_empty()
    {
        return false;
    }
    obj.get("hotkeys").is_some() || obj.get("hotkey").is_some()
}

fn is_hotkey_setting(key: &str, value: &str) -> bool {
    let key_norm = key.to_lowercase().replace('-', "_");
    key_norm == "hotkey" || key_norm.ends_with("_hotkey") || is_hotkey_string(value)
}

fn is_hotkey_string(value: &str) -> bool {
    let parts: Vec<_> = value
        .trim()
        .split('+')
        .map(|part| part.trim().to_lowercase())
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() < 2 {
        return false;
    }
    let key = parts.last().cloned().unwrap_or_default();
    let modifiers = &parts[..parts.len() - 1];
    const MODS: [&str; 8] = [
        "alt", "cmd", "command", "control", "ctrl", "meta", "shift", "win",
    ];
    if modifiers.is_empty() || !modifiers.iter().all(|part| MODS.contains(&part.as_str())) {
        return false;
    }
    if MODS.contains(&key.as_str()) {
        return false;
    }
    matches!(
        key.as_str(),
        "backspace"
            | "delete"
            | "down"
            | "end"
            | "enter"
            | "esc"
            | "escape"
            | "home"
            | "ins"
            | "insert"
            | "left"
            | "minus"
            | "pagedown"
            | "pageup"
            | "plus"
            | "return"
            | "right"
            | "space"
            | "tab"
            | "up"
    ) || (key.len() == 1 && key.chars().all(|ch| ch.is_ascii_alphanumeric()))
        || (key.starts_with('f') && key[1..].chars().all(|ch| ch.is_ascii_digit()) && key.len() > 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::prelude::v1::test;
    use serde_json::json;

    #[test]
    fn general_keeps_scalars_and_nests_objects() {
        let data = json!({
            "editor": "cursor",
            "apps": {"local_language": "ru"},
            "path_3d": "D:/Downloads"
        });
        let names = categorize(&data, None);
        assert_eq!(names, vec!["General".to_string(), "apps".to_string()]);
        let general = category_fields(&data, "General", None);
        assert!(general.iter().any(|(key, _)| key == "editor"));
        assert!(general.iter().any(|(key, _)| key == "path_3d"));
        assert!(!general.iter().any(|(key, _)| key == "apps"));
    }

    #[test]
    fn folder_and_snippet_settings_are_detected() {
        assert!(is_snippet_setting("snippet:config/beginning-of-md.md"));
        assert!(!is_snippet_setting("cursor"));
        assert!(is_folder_path_setting("path_3d", ""));
        assert!(!is_folder_path_setting("editor", "cursor"));
        assert!(is_advanced_setting(
            "beginning_of_md",
            &json!("snippet:config/beginning-of-md.md")
        ));
        assert!(is_advanced_setting("block_drives", &json!(["E", "F"])));
        assert!(!is_advanced_setting("editor", &json!("cursor")));
    }

    #[test]
    fn assemble_config_keeps_original_key_order() {
        let data = json!({
            "editor": "code",
            "android_build_variant": "debug",
            "apps": {"local_language": "ru"}
        });
        let assembled = assemble_config(
            &data,
            &[
                "android_build_variant".into(),
                "apps".into(),
                "editor".into(),
            ],
        );
        let keys: Vec<_> = assembled.as_object().unwrap().keys().cloned().collect();
        assert_eq!(
            keys,
            vec![
                "android_build_variant".to_string(),
                "apps".to_string(),
                "editor".to_string()
            ]
        );
    }
}
