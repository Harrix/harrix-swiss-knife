//! Icon details window matching the Python key-value dialog.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::Disableable as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::icons_model::IconFamily;
use crate::icons_thumbs::IconThumbCache;
use crate::identity_menu::{div, h_flex, v_flex};

const PREVIEW_PX: u32 = 128;
const PREVIEW_W: f32 = 200.;

thread_local! {
    static OPEN: RefCell<Option<AnyWindowHandle>> = const { RefCell::new(None) };
}

/// Data needed to show one icon in the details window.
pub struct IconDetailsRequest {
    pub family: IconFamily,
    pub library_root: PathBuf,
    pub project_root: PathBuf,
    pub selected_svg: String,
    pub thumbs: IconThumbCache,
}

/// Open Icon details, replacing the previous details window.
pub fn open_icon_details(
    cx: &mut App,
    dark: bool,
    request: IconDetailsRequest,
    on_edit: impl Fn(&mut App) + 'static,
) {
    if let Some(handle) = OPEN.with_borrow(|open| *open) {
        let _ = handle.update(cx, |_, window, _| window.remove_window());
    }
    let bounds = Bounds::centered(None, size(px(880.), px(520.)), cx);
    let title = "Icon details".to_string();
    let window_title = title.clone();
    let _ = gpui_kit::open_window(
        crate::dialog_chrome::nonmodal_window_options(bounds, title),
        cx,
        move |window, cx| {
            crate::dialog_chrome::apply_taskbar_chrome(window, &window_title);
            Theme::change(
                if dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                Some(window),
                cx,
            );
            crate::fonts::apply_ui_font(cx);
            OPEN.with_borrow_mut(|open| *open = Some(window.window_handle()));
            cx.new(|cx| IconDetailsView::new(request, on_edit, window, cx))
        },
    );
}

struct DetailRow {
    label: String,
    value: String,
}

struct PreviewItem {
    label: String,
    path: String,
}

struct IconDetailsView {
    rows: Vec<DetailRow>,
    previews: Vec<PreviewItem>,
    selected_svg: String,
    note_path: Option<PathBuf>,
    thumbs: IconThumbCache,
    status: String,
    scroll: ScrollHandle,
    preview_scroll: ScrollHandle,
    on_edit: Box<dyn Fn(&mut App)>,
    _escape: Subscription,
}

impl IconDetailsView {
    fn new(
        request: IconDetailsRequest,
        on_edit: impl Fn(&mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let selected = PathBuf::from(&request.selected_svg);
        let note_path =
            crate::icons_catalog::family_note_path(&request.library_root, &request.family);
        let source = crate::icons_catalog::resolve_icon_source(
            &request.project_root,
            &request.library_root,
            &request.family,
            &selected,
        );
        let (license, license_url) = license_pair(&request);
        let variants = if request.family.variants.is_empty() {
            "  —".to_string()
        } else {
            request
                .family
                .variants
                .iter()
                .map(|variant| format!("  - {} ({})", variant.name, variant.file))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let rows = vec![
            row("ID", &request.family.id),
            row("Title", &request.family.title),
            row("Date", &request.family.date),
            row("Categories", &request.family.categories.join(", ")),
            row("Tags", &request.family.tags.join(", ")),
            row("License", &license),
            row("License URL", &license_url),
            row("Folder", &request.family.folder),
            row(
                "Note",
                &note_path
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_default(),
            ),
            row(
                "Source",
                &source
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_default(),
            ),
            row("Featured", &featured_name(&request.family)),
            row("Featured hash", &request.family.featured_hash),
            row("Selected SVG", &request.selected_svg),
            DetailRow {
                label: format!("Variants ({})", request.family.variants.len()),
                value: variants,
            },
        ];
        Self {
            rows,
            previews: preview_items(&request.family, &request.selected_svg),
            selected_svg: request.selected_svg,
            note_path,
            thumbs: request.thumbs,
            status: String::new(),
            scroll: ScrollHandle::new(),
            preview_scroll: ScrollHandle::new(),
            on_edit: Box::new(on_edit),
            _escape: crate::dialog_chrome::close_on_escape(window, cx),
        }
    }

    fn preview_image(&self, path: &str, cx: &mut Context<Self>) -> AnyElement {
        if let Some(raster) = self.thumbs.get_or_request(path, PREVIEW_PX, cx, |_, cx| {
            cx.notify();
        }) {
            return img(raster)
                .size(px(PREVIEW_PX as f32))
                .object_fit(ObjectFit::Contain)
                .into_any_element();
        }
        div()
            .size(px(PREVIEW_PX as f32))
            .rounded_md()
            .bg(gpui_kit::hsla(0., 0., 0.5, 0.08))
            .into_any_element()
    }
}

impl Render for IconDetailsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl IconDetailsView {
    fn render_content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = Theme::global(cx).is_dark();
        let text = if dark {
            rgb(0xF3_F3_F3)
        } else {
            rgb(0x12_2A_3A)
        };
        let muted = if dark {
            rgb(0xB0_B6_BE)
        } else {
            rgb(0x5C_63_70)
        };
        let border = if dark {
            rgb(0x3A_3F_46)
        } else {
            rgb(0xDB_DB_DB)
        };
        let selected = self.selected_svg.clone();
        let can_reveal = Path::new(&selected).is_file();
        let can_note = self.note_path.as_ref().is_some_and(|path| path.is_file());
        let note_path = self.note_path.clone();

        let mut preview_col = v_flex()
            .id("icon-details-previews")
            .w(px(PREVIEW_W))
            .flex_shrink_0()
            .h_full()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.preview_scroll)
            .gap_2()
            .p_2();
        for item in &self.previews {
            preview_col = preview_col.child(
                v_flex()
                    .w_full()
                    .items_center()
                    .gap_1()
                    .child(self.preview_image(&item.path, cx))
                    .child(
                        div()
                            .w_full()
                            .text_xs()
                            .text_center()
                            .text_color(muted)
                            .child(item.label.clone()),
                    ),
            );
        }

        let mut table = v_flex()
            .id("icon-details-rows")
            .flex_1()
            .min_w_0()
            .min_h_0()
            .h_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll);
        for (index, row) in self.rows.iter().enumerate() {
            let value = row.value.clone();
            table = table.child(
                h_flex()
                    .w_full()
                    .items_start()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .border_b_1()
                    .border_color(border)
                    .when(index % 2 == 1, |el| {
                        el.bg(if dark {
                            gpui_kit::hsla(0., 0., 1., 0.03)
                        } else {
                            gpui_kit::hsla(0., 0., 0., 0.02)
                        })
                    })
                    .child(
                        div()
                            .w(px(118.))
                            .flex_shrink_0()
                            .text_sm()
                            .text_color(muted)
                            .child(row.label.clone()),
                    )
                    .child(div().flex_1().min_w_0().text_sm().text_color(text).child(
                        if row.value.trim().is_empty() {
                            "—".to_string()
                        } else {
                            row.value.clone()
                        },
                    ))
                    .child(
                        Button::new(("icon-details-copy", index))
                            .icon(LucideIcon::Copy)
                            .on_click(move |_, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
                            }),
                    ),
            );
        }

        v_flex()
            .size_full()
            .bg(crate::dialog_chrome::fill(cx))
            .child(crate::dialog_chrome::title_bar("Icon details", window, cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(preview_col)
                    .child(table),
            )
            .when(!self.status.is_empty(), |el| {
                el.child(
                    div()
                        .px_3()
                        .pb_1()
                        .text_xs()
                        .text_color(muted)
                        .child(self.status.clone()),
                )
            })
            .child(
                h_flex()
                    .flex_shrink_0()
                    .gap_2()
                    .p_3()
                    .child(
                        Button::new("icon-details-reveal")
                            .icon(LucideIcon::FolderOpen)
                            .label("Reveal in File Explorer")
                            .when(!can_reveal, |btn| btn.disabled(true))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                match crate::icons_catalog::reveal(Path::new(&selected)) {
                                    Ok(()) => {
                                        this.status = format!("Revealed `{}`", selected);
                                    }
                                    Err(err) => this.status = format!("Reveal failed: {err}"),
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("icon-details-note")
                            .icon(LucideIcon::NotebookPen)
                            .label("Open note in editor")
                            .when(!can_note, |btn| btn.disabled(true))
                            .on_click(cx.listener({
                                let note_path = note_path.clone();
                                move |this, _, _, cx| {
                                    let Some(path) = note_path.clone() else {
                                        return;
                                    };
                                    match open_note(&path) {
                                        Ok(editor) => {
                                            this.status = format!(
                                                "Opened `{}` in {editor}",
                                                path.file_name()
                                                    .and_then(|name| name.to_str())
                                                    .unwrap_or("note")
                                            );
                                        }
                                        Err(err) => this.status = err,
                                    }
                                    cx.notify();
                                }
                            })),
                    )
                    .child(
                        Button::new("icon-details-edit")
                            .icon(LucideIcon::Pencil)
                            .label("Edit icon…")
                            .when(!can_note, |btn| btn.disabled(true))
                            .on_click(cx.listener(|this, _, window, cx| {
                                (this.on_edit)(cx);
                                window.remove_window();
                            })),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("icon-details-close")
                            .icon(LucideIcon::X)
                            .label("Close")
                            .on_click(|_, window, _| window.remove_window()),
                    ),
            )
    }
}

fn row(label: &str, value: &str) -> DetailRow {
    DetailRow {
        label: label.to_string(),
        value: value.to_string(),
    }
}

fn featured_name(family: &IconFamily) -> String {
    if !family.featured.trim().is_empty() {
        return family.featured.clone();
    }
    Path::new(&family.featured_path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_string()
}

fn license_pair(request: &IconDetailsRequest) -> (String, String) {
    let mut name = request.family.license.trim().to_string();
    let mut url = request.family.license_url.trim().to_string();
    if !name.is_empty() && !url.is_empty() {
        return (name, url);
    }
    if let Ok(meta) =
        crate::icons_catalog::family_note_meta(&request.project_root, &request.family.id)
    {
        if name.is_empty() {
            name = meta.license;
        }
        if url.is_empty() {
            url = meta.license_url;
        }
    }
    (name, url)
}

fn preview_items(family: &IconFamily, selected_svg: &str) -> Vec<PreviewItem> {
    let mut items = Vec::new();
    let mut seen = Vec::new();
    let mut add = |label: String, path: String| {
        if path.is_empty() || !Path::new(&path).is_file() {
            return;
        }
        if seen.iter().any(|item| item == &path) {
            return;
        }
        seen.push(path.clone());
        items.push(PreviewItem { label, path });
    };
    add("Featured".into(), family.featured_path.clone());
    for variant in &family.variants {
        add(variant.name.clone(), variant.path.clone());
    }
    if let Some(name) = Path::new(selected_svg)
        .file_name()
        .and_then(|name| name.to_str())
    {
        add(name.to_string(), selected_svg.to_string());
    }
    items
}

fn open_note(path: &Path) -> Result<String, String> {
    let root = crate::worker::find_project_root().map_err(|err| err.to_string())?;
    let config = crate::config::load_app_config(&root).unwrap_or(serde_json::Value::Null);
    let editor = config
        .get("editor-notes")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if editor.is_empty() || editor.starts_with('<') {
        return Err("Set `editor-notes` in config.json (for example `code-insiders`).".into());
    }
    let workspace = config
        .get("path_vector_icons")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    harrix_rslib::dev::open_in_editor(&editor, workspace, path.to_path_buf(), None)
        .map(|_| editor)
        .map_err(|err| format!("Failed to open note in editor: {err}"))
}
