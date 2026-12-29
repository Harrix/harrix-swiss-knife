//! Screenshot editor window: tabs, tool rail, saving, and shortcuts.
//!
//! Port of Python `preview_dialog.py`. Drawing lives in `canvas.rs`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::color_picker::{ColorPicker, ColorPickerState};
use gpui_kit::component::dialog::DialogFooter;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::{Disableable as _, Icon, TitleBar, WindowExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::caption_chrome::hexa;

use super::annotate::{parse_hex, to_hex, Tool};
use super::canvas::{Canvas, CanvasEvent, Command};
use super::canvas_paint::to_hsla;
use super::dialogs::{self, ColorWindow};
use super::export::{self, Format, FORMATS};
use super::footer::{self, FOOTER_PX};
use super::raster::{encode_png, ShotImage};
use super::settings::{font_preview_text, palette_colors, EditorSettings};
use super::text_bar::{icon_toggle, TextBar};
use crate::caption_chrome as caption;
use crate::identity_menu::{div, h_flex, v_flex};

pub const WINDOW_TITLE: &str = "Screenshot";
const REDUCE_MAX_SIDE: u32 = 1024;
const RAIL_W: f32 = 40.;
const TAB_NAME_MAX: f32 = 180.;

const PREVIEW_SHORTCUTS: [&str; 27] = [
    "File\tCtrl+S\tSave the current tab image to the images folder",
    "File\tCtrl+P\tPrint the current screenshot",
    "Edit\tCtrl+Z\tUndo the last annotation change",
    "Edit\tCtrl+Y\tRedo the last undone annotation change",
    "Edit\tCtrl+X\tCut selected annotations",
    "Edit\tCtrl+C\tCopy selected annotations",
    "Edit\tCtrl+V\tPaste annotations",
    "Edit\tCtrl+D\tDuplicate selected annotations",
    "Edit\tDelete / Backspace\tDelete selected annotations",
    "Edit\tShift+Delete\tDelete all annotations",
    "Edit\tCtrl+Shift+F\tFlatten annotations into the image",
    "Edit\tHome\tBring to front",
    "Edit\tPgUp\tBring forward",
    "Edit\tPgDown\tSend backward",
    "Edit\tEnd\tSend to back",
    "Tools\tEsc\tCancel crop / eyedropper, or clear selection",
    "Tools\tEnter\tConfirm crop when a crop region is ready",
    "Tools\tShift+click\tSelect several annotations",
    "Tools\tShift (while drawing)\tConstrain shapes / angles",
    "Tools\tAlt (while drawing)\tTemporarily disable snap to edges",
    "View\tCtrl+Plus\tZoom in",
    "View\tCtrl+Minus\tZoom out",
    "View\tCtrl+wheel\tZoom the canvas",
    "View\tMiddle-drag / Ctrl+drag\tPan the canvas",
    "View\tDouble-click\tToggle the original size and fit to view",
    "View\tExpand canvas to view\tGrow the image to the visible area with white fill",
    "Help\tF1\tShow this keyboard shortcuts help",
];

const TOOLS: [(Tool, LucideIcon); 13] = [
    (Tool::Select, LucideIcon::MousePointer2),
    (Tool::Arrow, LucideIcon::ArrowRight),
    (Tool::Rectangle, LucideIcon::Square),
    (Tool::Ellipse, LucideIcon::Circle),
    (Tool::Step, LucideIcon::ListOrdered),
    (Tool::Line, LucideIcon::Minus),
    (Tool::Pen, LucideIcon::Pencil),
    (Tool::Highlight, LucideIcon::Highlighter),
    (Tool::Blur, LucideIcon::Droplets),
    (Tool::Pixelate, LucideIcon::Grid3x3),
    (Tool::Eraser, LucideIcon::Eraser),
    (Tool::Text, LucideIcon::Type),
    (Tool::Crop, LucideIcon::Crop),
];

/// Where a tab was saved: folder and suffix.
type SaveKey = (PathBuf, &'static str);

struct Tab {
    id: u64,
    canvas: Entity<Canvas>,
    saved_name: Option<String>,
    saved_as: Option<PathBuf>,
    saved_paths: HashMap<SaveKey, PathBuf>,
    /// Counts edits, so a slow save does not hide a later change.
    version: u64,
    saved_version: Option<u64>,
    _events: Subscription,
}

impl Tab {
    fn dirty(&self) -> bool {
        self.version != self.saved_version.unwrap_or(0)
    }

    fn mark_saved(&mut self, path: &Path, version: u64) {
        self.saved_name = Some(export::file_name(path));
        self.saved_version = Some(version);
    }
}

/// One file to write.
struct SaveJob {
    tab: u64,
    version: u64,
    image: ShotImage,
    /// Earlier file of this tab in the same folder and format.
    existing: Option<PathBuf>,
}

pub struct PreviewView {
    dark: bool,
    caption_icon: PathBuf,
    project_root: PathBuf,
    settings: EditorSettings,
    palette: Arc<Vec<(String, String)>>,
    tabs: Vec<Tab>,
    active: usize,
    next_id: u64,
    tool: Tool,
    /// Tool whose color the palette changes.
    color_tool: Tool,
    color: [u8; 4],
    /// Tool to return to after "Pick with eyedropper".
    pick_return: Option<Tool>,
    text_bar: Entity<TextBar>,
    color_picker: Entity<ColorPickerState>,
    color_window: Option<ColorWindow>,
    status: SharedString,
    focus: FocusHandle,
    window_handle: AnyWindowHandle,
    /// Skip the unsaved prompt once.
    allow_close: bool,
    _subscriptions: [Subscription; 2],
}

impl PreviewView {
    pub fn new(
        dark: bool,
        caption_icon: PathBuf,
        project_root: PathBuf,
        image: ShotImage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        crate::fonts::register_gdi_fonts();
        caption::apply_kit_theme(dark, cx);
        let settings = EditorSettings::load(&project_root);
        let color = settings.color(Tool::Arrow);
        let color_picker = cx.new(|cx| ColorPickerState::new(window, cx));
        let text_bar = cx.new(|cx| {
            TextBar::new(
                settings.text.clone(),
                settings.cyrillic_only,
                font_preview_text(&project_root),
                window,
                cx,
            )
        });
        let subscriptions = [
            crate::app_menu::bind_f1_shortcuts(
                cx,
                window,
                WINDOW_TITLE,
                PREVIEW_SHORTCUTS.join("\n"),
                |this: &Self| this.dark,
            ),
            cx.subscribe(&text_bar, |this, bar, _, cx| {
                let bar = bar.read(cx);
                this.settings.text = bar.style.clone();
                this.settings.cyrillic_only = bar.cyrillic_only;
                this.settings.save_text();
                let style = this.settings.text.clone();
                if let Some(canvas) = this.canvas() {
                    canvas.update(cx, |canvas, cx| canvas.set_text_style(style, cx));
                }
            }),
        ];
        let mut view = Self {
            dark,
            caption_icon,
            palette: Arc::new(palette_colors(&project_root)),
            project_root,
            settings,
            tabs: Vec::new(),
            active: 0,
            next_id: 0,
            tool: Tool::Select,
            color_tool: Tool::Arrow,
            color,
            pick_return: None,
            text_bar,
            color_picker,
            color_window: None,
            status: SharedString::default(),
            focus: cx.focus_handle(),
            window_handle: window.window_handle(),
            allow_close: false,
            _subscriptions: subscriptions,
        };
        view.push_image(image, window, cx);
        crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        window.defer(cx, |window, _| {
            crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        });
        view
    }

    /// Open `image` in a new tab.
    pub fn push_image(&mut self, image: ShotImage, window: &mut Window, cx: &mut Context<Self>) {
        let focus = self.focus.clone();
        let canvas = cx.new(|_| Canvas::new(image, focus));
        let events = cx.subscribe_in(&canvas, window, Self::on_canvas_event);
        self.next_id += 1;
        self.tabs.push(Tab {
            id: self.next_id,
            canvas,
            saved_name: None,
            saved_as: None,
            saved_paths: HashMap::new(),
            version: 0,
            saved_version: None,
            _events: events,
        });
        self.select_tab(self.tabs.len() - 1, window, cx);
    }

    /// Native title of the window right now.
    pub fn window_title(&self) -> String {
        match self.tab().and_then(|tab| tab.saved_name.as_ref()) {
            Some(name) => format!("{WINDOW_TITLE} — {name}"),
            None => WINDOW_TITLE.into(),
        }
    }

    fn tab(&self) -> Option<&Tab> {
        self.tabs.get(self.active)
    }

    fn canvas(&self) -> Option<Entity<Canvas>> {
        self.tab().map(|tab| tab.canvas.clone())
    }

    fn set_status(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.status = text.into();
        cx.notify();
    }

    // Tabs

    fn select_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(canvas) = self.canvas().filter(|_| index != self.active) {
            canvas.update(cx, |canvas, cx| canvas.commit_text(cx));
        }
        self.active = index;
        self.pick_return = None;
        let Some(canvas) = self.canvas() else {
            return;
        };
        if canvas.read(cx).tool() == Tool::Crop {
            self.tool = Tool::Crop;
        } else {
            if self.tool == Tool::Crop {
                self.tool = Tool::Select;
            }
            self.apply_tool(cx);
        }
        window.set_window_title(&self.window_title());
        cx.notify();
    }

    /// Close the current tab without asking, as OK does.
    pub fn close_current_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_tab(self.active, window, cx);
    }

    fn close_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index >= self.tabs.len() {
            return;
        }
        if self.tabs.len() == 1 {
            self.allow_close = true;
            window.remove_window();
            return;
        }
        self.tabs.remove(index);
        let next = if index < self.active {
            self.active - 1
        } else {
            self.active.min(self.tabs.len() - 1)
        };
        // The removed tab must not count as the one being left.
        self.active = next;
        self.select_tab(next, window, cx);
    }

    fn tab_label(&self, index: usize) -> SharedString {
        match self.tabs[index].saved_name.as_ref() {
            Some(name) => name.clone().into(),
            None => format!("Screenshot {}", index + 1).into(),
        }
    }

    /// One tab asks only after edits; several ask when any is not saved.
    fn needs_close_confirm(&self) -> bool {
        if self.tabs.len() == 1 {
            return self.tabs[0].dirty();
        }
        self.tabs
            .iter()
            .any(|tab| tab.dirty() || tab.saved_version.is_none())
    }

    fn prompt_close(&self, cx: &mut Context<Self>) {
        let message = if self.tabs.len() <= 1 {
            "This screenshot has unsaved changes. Close anyway?"
        } else {
            "There are unsaved screenshots. Close the window anyway?"
        };
        let entity = cx.entity();
        let handle = self.window_handle;
        crate::dev::dialogs::open_yes_no(
            cx,
            self.dark,
            "Close screenshot editor",
            message,
            move |cx, result| {
                if !matches!(result, crate::dev::dialogs::DialogResult::Yes) {
                    return;
                }
                entity.update(cx, |this, _| this.allow_close = true);
                let _ = handle.update(cx, |_, window, _| window.remove_window());
            },
        );
    }

    fn install_close_guard(entity: Entity<Self>, window: &Window, cx: &mut App) {
        window.on_window_should_close(cx, move |_, cx| {
            entity.update(cx, |this, cx| {
                if let Some(canvas) = this.canvas() {
                    // The label being typed counts as an edit.
                    let typed = canvas.update(cx, |canvas, cx| canvas.commit_text(cx));
                    if typed {
                        if let Some(tab) = this.tabs.get_mut(this.active) {
                            tab.version += 1;
                        }
                    }
                }
                if this.allow_close || !this.needs_close_confirm() {
                    return true;
                }
                this.prompt_close(cx);
                false
            })
        });
    }

    // Canvas events

    fn on_canvas_event(
        &mut self,
        canvas: &Entity<Canvas>,
        event: &CanvasEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            CanvasEvent::Changed(status) => {
                if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.canvas == *canvas) {
                    tab.version += 1;
                }
                self.set_status(status.clone(), cx);
            }
            CanvasEvent::Status(status) => self.set_status(status.clone(), cx),
            CanvasEvent::Hovered(color) => {
                let picking = self.pick_return.is_some();
                let status = match (color, picking) {
                    (Some(color), true) => {
                        format!("{} · click to set the color", color_text(*color))
                    }
                    (Some(color), false) => format!("{} · click to copy HEX", color_text(*color)),
                    (None, true) => PICK_HINT.into(),
                    (None, false) => {
                        "Eyedropper: move over the screenshot · click to copy HEX".into()
                    }
                };
                self.set_status(status, cx);
            }
            CanvasEvent::Picked(color) => self.color_picked(*color, window, cx),
            CanvasEvent::TextEditing(active) => {
                if *active {
                    let (style, color) = canvas.read(cx).text_style();
                    self.color_tool = Tool::Text;
                    self.color = color;
                    self.settings.text = style.clone();
                    self.text_bar
                        .update(cx, |bar, cx| bar.set_style(style, window, cx));
                } else if !self.text_bar.read(cx).is_typing(window, cx) {
                    window.focus(&self.focus, cx);
                }
                cx.notify();
            }
            CanvasEvent::CopyText => self.copy_text_from_image(cx),
            CanvasEvent::SnapToggled(on) => self.set_snap(*on, cx),
            CanvasEvent::CropClosed => {
                if self.tool == Tool::Crop {
                    self.tool = Tool::Select;
                }
                cx.notify();
            }
        }
    }

    // Tools and colors

    fn set_tool(&mut self, tool: Tool, window: &mut Window, cx: &mut Context<Self>) {
        self.pick_return = None;
        self.tool = tool;
        if tool.has_color() {
            self.color_tool = tool;
            self.color = self.settings.color(tool);
        }
        self.apply_tool(cx);
        window.focus(&self.focus, cx);
        let status = match tool {
            Tool::Text => "Text: click to type · Ctrl+Enter finish · Esc cancel",
            Tool::Crop => "Crop: adjust frame · Enter apply · Esc cancel",
            _ => tool.tip(),
        };
        self.set_status(status, cx);
    }

    fn apply_tool(&self, cx: &mut Context<Self>) {
        let Some(canvas) = self.canvas() else {
            return;
        };
        let (tool, color, snap) = (self.tool, self.color, self.settings.snap);
        let style = self.settings.text.clone();
        canvas.update(cx, |canvas, cx| {
            // Finish an open label with its own style first.
            canvas.set_tool(tool, cx);
            if !canvas.is_text_editing() {
                canvas.set_text_style(style, cx);
                canvas.set_color(color, cx);
            }
            canvas.set_snap(snap);
        });
    }

    fn set_color(&mut self, color: [u8; 4], cx: &mut Context<Self>) {
        self.color = color;
        self.settings.set_color(self.color_tool, color);
        if let Some(canvas) = self.canvas() {
            canvas.update(cx, |canvas, cx| canvas.set_color(color, cx));
        }
        self.set_status(format!("Color {}", to_hex(color)), cx);
    }

    fn pick_with_eyedropper(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let back = self.tool;
        self.set_tool(Tool::Eyedropper, window, cx);
        self.pick_return = Some(back);
        self.set_status(PICK_HINT, cx);
    }

    fn color_picked(&mut self, color: [u8; 4], window: &mut Window, cx: &mut Context<Self>) {
        let color = [color[0], color[1], color[2], 255];
        if let Some(back) = self.pick_return.take() {
            // Color tools reload their saved color, so store the new one first.
            self.set_color(color, cx);
            self.set_tool(back, window, cx);
            self.set_status(format!("Color {}", to_hex(color)), cx);
            return;
        }
        crate::toast::copy_text(cx, to_hex(color));
        self.set_status(format!("Copied {}", color_text(color)), cx);
        self.show_color_window(color, cx);
    }

    fn show_color_window(&mut self, color: [u8; 4], cx: &mut Context<Self>) {
        if let Some((handle, view)) = self.color_window.clone() {
            let shown = handle.update(cx, |_, window, cx| {
                view.update(cx, |view, cx| view.show(color, cx));
                crate::caption_chrome::raise_app_window(window, "Color");
            });
            if shown.is_ok() {
                return;
            }
        }
        let open = dialogs::open_color_info(cx, self.dark, color);
        cx.spawn(async move |this, cx| {
            if let Ok(opened) = open.await {
                let _ = this.update(cx, |this, _| this.color_window = Some(opened));
            }
        })
        .detach();
    }

    fn choose_color(&self, window: &mut Window, cx: &mut Context<Self>) {
        let picker = self.color_picker.clone();
        let color = to_hsla(self.color);
        picker.update(cx, |picker, cx| picker.set_value(color, window, cx));
        let view = cx.entity();
        window.open_dialog(cx, move |dialog, _, _| {
            let (picker, view) = (picker.clone(), view.clone());
            let chosen = picker.clone();
            dialog
                .title("Choose color")
                .child(ColorPicker::new(&picker))
                .footer(
                    DialogFooter::new()
                        .child(
                            Button::new("shot-color-cancel")
                                .icon(LucideIcon::X)
                                .label("Cancel")
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            Button::new("shot-color-ok")
                                .primary()
                                .icon(LucideIcon::CircleCheck)
                                .label("OK")
                                .on_click(move |_, window, cx| {
                                    if let Some(value) = chosen.read(cx).value() {
                                        let color = from_hsla(value);
                                        view.update(cx, |this, cx| this.set_color(color, cx));
                                    }
                                    window.close_dialog(cx);
                                }),
                        ),
                )
        });
    }

    fn set_snap(&mut self, on: bool, cx: &mut Context<Self>) {
        self.settings.set_snap(on);
        for tab in &self.tabs {
            tab.canvas.update(cx, |canvas, _| canvas.set_snap(on));
        }
        let status = if on {
            "Snap to edges on"
        } else {
            "Snap to edges off"
        };
        self.set_status(status, cx);
    }

    /// Run an editing command unless a label is being typed.
    fn command(&mut self, command: Command, cx: &mut Context<Self>) -> bool {
        self.canvas().is_some_and(|canvas| {
            canvas.update(cx, |canvas, cx| {
                !canvas.is_text_editing() && canvas.run(command, cx)
            })
        })
    }

    // Output

    /// Current screenshot with every mark, including an open label.
    fn image(&self, cx: &mut Context<Self>) -> Option<ShotImage> {
        let canvas = self.canvas()?;
        Some(canvas.update(cx, |canvas, cx| {
            canvas.commit_text(cx);
            canvas.render_image()
        }))
    }

    pub fn copy_to_clipboard(&mut self, cx: &mut Context<Self>) {
        let Some(image) = self.image(cx) else {
            return;
        };
        if !crate::clipboard_image::write_image(cx, &image) {
            return;
        }
        crate::toast::copied(cx);
        self.after_events("Copied to clipboard".into(), cx);
    }

    /// Set the status after events that this call has already queued.
    fn after_events(&self, status: SharedString, cx: &mut Context<Self>) {
        let view = cx.entity();
        cx.defer(move |cx| view.update(cx, |this, cx| this.set_status(status, cx)));
    }

    pub fn save_to_desktop(&mut self, format: Format, window: &mut Window, cx: &mut Context<Self>) {
        self.save_dated(export::desktop_folder(), format, false, window, cx);
    }

    pub fn save_all_to_desktop(
        &mut self,
        format: Format,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.save_dated(export::desktop_folder(), format, true, window, cx);
    }

    fn save_dated(
        &mut self,
        folder: Option<PathBuf>,
        format: Format,
        all: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(folder) = folder else {
            self.set_status("Desktop folder not found", cx);
            return;
        };
        // Commit the open label now, so its edit is counted before the save.
        let typed = self
            .canvas()
            .is_some_and(|canvas| canvas.update(cx, |canvas, cx| canvas.commit_text(cx)));
        if typed {
            let view = cx.entity();
            window.defer(cx, move |window, cx| {
                view.update(cx, |this, cx| {
                    this.save_dated(Some(folder), format, all, window, cx);
                });
            });
            return;
        }
        let key: SaveKey = (folder.clone(), format.suffix());
        let jobs: Vec<SaveJob> = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(index, _)| all || *index == self.active)
            .map(|(_, tab)| SaveJob {
                tab: tab.id,
                version: tab.version,
                image: tab.canvas.read(cx).render_image(),
                existing: tab.saved_paths.get(&key).cloned(),
            })
            .collect();
        self.set_status("Saving…", cx);
        let root = self.project_root.clone();
        let target = folder.clone();
        let write = cx.background_executor().spawn(async move {
            let mut saved = Vec::new();
            for job in jobs {
                let path = job
                    .existing
                    .unwrap_or_else(|| export::next_dated_path(&target, format.suffix()));
                if let Err(err) = export::write_image(&job.image, &path, format, &root) {
                    return (saved, Some(err));
                }
                saved.push((job.tab, job.version, path));
            }
            (saved, None)
        });
        cx.spawn_in(window, async move |this, cx| {
            let (saved, error) = write.await;
            let _ = this.update_in(cx, |this, window, cx| {
                let status = match (&error, saved.as_slice()) {
                    (Some(err), _) => err.clone(),
                    (None, [(_, _, path)]) if !all => format!("Saved: {}", path.display()),
                    (None, _) => format!("Saved {} images to {}", saved.len(), folder.display()),
                };
                for (id, version, path) in saved {
                    if let Some(tab) = this.tabs.iter_mut().find(|tab| tab.id == id) {
                        tab.mark_saved(&path, version);
                        tab.saved_paths.insert(key.clone(), path);
                    }
                }
                window.set_window_title(&this.window_title());
                this.set_status(status, cx);
            });
        })
        .detach();
    }

    pub fn save_as(&mut self, format: Format, window: &mut Window, cx: &mut Context<Self>) {
        let Some(image) = self.image(cx) else {
            return;
        };
        let Some(tab) = self.tab() else {
            return;
        };
        let id = tab.id;
        let (folder, name) = match &tab.saved_as {
            Some(path) => (
                path.parent().map(Path::to_path_buf),
                export::file_name(path),
            ),
            None => (
                self.settings.last_save_dir(),
                tab.saved_name.clone().unwrap_or("screenshot".into()),
            ),
        };
        let name = format.fix_suffix(PathBuf::from(name)).display().to_string();
        let owner = hsk_win::window_vis::gpui_hwnd_for_title(&self.window_title())
            .map(|hwnd| hwnd.0 as isize);
        let root = self.project_root.clone();
        let work = cx.background_executor().spawn(async move {
            let filters = FORMATS.map(Format::filter);
            let (path, chosen) =
                hsk_win::save_dialog::ask_save_path(&hsk_win::save_dialog::SaveRequest {
                    owner,
                    title: "Save screenshot",
                    folder: folder.as_deref(),
                    name: &name,
                    filters: &filters,
                    selected: FORMATS.iter().position(|item| *item == format).unwrap_or(0),
                })?;
            let format = FORMATS.get(chosen).copied().unwrap_or(format);
            let path = format.fix_suffix(path);
            let result = export::write_image(&image, &path, format, &root);
            Some(result.map(|()| path))
        });
        cx.spawn_in(window, async move |this, cx| {
            let Some(result) = work.await else {
                return;
            };
            let _ = this.update_in(cx, |this, window, cx| {
                let path = match result {
                    Ok(path) => path,
                    Err(err) => return this.set_status(err, cx),
                };
                if let Some(folder) = path.parent() {
                    this.settings.remember_save_dir(folder);
                }
                if let Some(tab) = this.tabs.iter_mut().find(|tab| tab.id == id) {
                    // The dialog is modal, so nothing changed since the image was taken.
                    let version = tab.version;
                    tab.mark_saved(&path, version);
                    tab.saved_as = Some(path.clone());
                }
                window.set_window_title(&this.window_title());
                this.set_status(format!("Saved: {}", path.display()), cx);
            });
        })
        .detach();
    }

    pub fn print(&mut self, cx: &mut Context<Self>) {
        let printed = self
            .image(cx)
            .and_then(|image| export::write_temp_png(&image))
            .is_some_and(|path| hsk_win::print_file(&path));
        let status = if printed {
            "Sent to printer"
        } else {
            "Print failed"
        };
        self.after_events(status.into(), cx);
    }

    /// Hand the screenshot to an AI or OCR action and close its tab.
    pub fn run_ai(
        &mut self,
        action: &'static str,
        note: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let path = self
            .image(cx)
            .and_then(|image| export::write_temp_png(&image));
        let Some(path) = path else {
            self.after_events("Could not prepare image for recognition".into(), cx);
            return;
        };
        let root = self.project_root.clone();
        crate::image_actions::run(cx, root, self.dark, action, path, note);
        self.close_current_tab(window, cx);
    }

    pub fn ask_with_note(&mut self, cx: &mut Context<Self>) {
        let view = cx.entity();
        let handle = self.window_handle;
        dialogs::open_note_dialog(cx, self.dark, move |note, cx| {
            let _ = handle.update(cx, |_, window, cx| {
                view.update(cx, |this, cx| {
                    this.run_ai("OnAskScreenshotWithAI", Some(note), window, cx);
                });
            });
        });
    }

    /// Recognize text with AI and copy it, keeping the editor open.
    fn copy_text_from_image(&mut self, cx: &mut Context<Self>) {
        let Some(png) = self.image(cx).and_then(|image| encode_png(&image)) else {
            return;
        };
        self.after_events("Recognizing text…".into(), cx);
        let root = self.project_root.clone();
        let (cancel, toast) = crate::toast::begin_http(cx, "Recognizing text…");
        let job_cancel = cancel.clone();
        let work = cx.background_executor().spawn(async move {
            crate::job_cancel::install(&job_cancel);
            let answer =
                crate::ai::build_prompt(&root, "image_ocr_to_markdown", &[]).and_then(|prompt| {
                    crate::ai::ask(&root, &prompt, &[(png, "image/png".into())], None)
                });
            crate::job_cancel::clear();
            answer
        });
        cx.spawn(async move |this, cx| {
            let answer = work.await;
            let _ = this.update(cx, |this, cx| {
                if crate::toast::finish_http(cx, toast, &cancel) {
                    return this.set_status("Cancelled", cx);
                }
                let text = match answer {
                    Ok(answer) => crate::image_actions::ocr_text_to_markdown(&answer),
                    Err(err) => return this.set_status(format!("AI error: {err:#}"), cx),
                };
                if text.trim().is_empty() {
                    return this.set_status("No text recognized", cx);
                }
                crate::toast::copy_text(cx, text);
                this.set_status("Text copied to clipboard", cx);
            });
        })
        .detach();
    }

    // Size

    fn reduce(&mut self, width: u32, height: u32, cx: &mut Context<Self>) {
        if let Some(canvas) = self.canvas() {
            canvas.update(cx, |canvas, cx| canvas.resize(width, height, cx));
        }
    }

    pub fn reduce_half(&mut self, cx: &mut Context<Self>) {
        if let Some(canvas) = self.canvas() {
            let (width, height) = canvas.read(cx).size();
            self.reduce((width / 2).max(1), (height / 2).max(1), cx);
        }
    }

    pub fn reduce_max_side(&mut self, cx: &mut Context<Self>) {
        let Some(canvas) = self.canvas() else {
            return;
        };
        let (width, height) = canvas.read(cx).size();
        let side = width.max(height);
        if side <= REDUCE_MAX_SIDE {
            self.set_status("Already within 1024 px", cx);
            return;
        }
        let scale = f64::from(REDUCE_MAX_SIDE) / f64::from(side);
        let scaled = |value: u32| ((f64::from(value) * scale).round() as u32).max(1);
        self.reduce(scaled(width), scaled(height), cx);
    }

    pub fn reduce_custom(&mut self, cx: &mut Context<Self>) {
        let Some(canvas) = self.canvas() else {
            return;
        };
        let source = canvas.read(cx).size();
        dialogs::open_size_dialog(cx, self.dark, source, move |width, height, cx| {
            canvas.update(cx, |canvas, cx| canvas.resize(width, height, cx));
        });
    }

    // Keyboard

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(canvas) = self.canvas() else {
            return;
        };
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        let (control, shift) = (modifiers.control, modifiers.shift);
        if control && !shift && key == "s" {
            let folder = export::images_folder(&self.project_root);
            self.save_dated(Some(folder), Format::Png, false, window, cx);
            return cx.stop_propagation();
        }
        if canvas.read(cx).is_text_editing() {
            if key == "escape" {
                canvas.update(cx, |canvas, cx| canvas.cancel_text(cx));
                cx.stop_propagation();
            }
            return;
        }
        if self.text_bar.read(cx).is_typing(window, cx) {
            if key == "escape" {
                window.focus(&self.focus, cx);
            }
            return;
        }
        let cropping = canvas.read(cx).tool() == Tool::Crop;
        let handled = match (key, control, shift) {
            ("escape", false, _) if cropping => {
                canvas.update(cx, |canvas, cx| canvas.cancel_crop(cx));
                true
            }
            ("enter", false, _) if cropping => {
                canvas.update(cx, |canvas, cx| canvas.confirm_crop(cx));
                true
            }
            ("escape", false, _) if self.tool == Tool::Eyedropper => {
                let back = self.pick_return.take();
                self.set_tool(back.unwrap_or(Tool::Select), window, cx);
                if back.is_some() {
                    self.set_status("Color pick cancelled", cx);
                }
                true
            }
            ("escape", false, _) => canvas.update(cx, |canvas, cx| canvas.clear_selection(cx)),
            ("p", true, false) => {
                self.print(cx);
                true
            }
            ("+" | "=", true, _) => self.command(Command::ZoomIn, cx),
            ("-" | "_", true, _) => self.command(Command::ZoomOut, cx),
            ("z", true, false) => self.command(Command::Undo, cx),
            ("y", true, false) | ("z", true, true) => self.command(Command::Redo, cx),
            _ if cropping => false,
            ("delete", false, true) => self.command(Command::DeleteAll, cx),
            ("delete" | "backspace", false, false) => self.command(Command::Delete, cx),
            ("x", true, false) => self.command(Command::Cut, cx),
            ("c", true, false) => self.command(Command::Copy, cx),
            ("v", true, false) => self.command(Command::Paste, cx),
            ("d", true, false) => self.command(Command::Duplicate, cx),
            ("f", true, true) => self.command(Command::Flatten, cx),
            ("home", false, false) => self.command(Command::BringToFront, cx),
            ("pageup", false, false) => self.command(Command::BringForward, cx),
            ("pagedown", false, false) => self.command(Command::SendBackward, cx),
            ("end", false, false) => self.command(Command::SendToBack, cx),
            _ => false,
        };
        if handled {
            cx.stop_propagation();
        }
    }

    // Rendering

    fn render_tabs(&self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let idle = p.text.opacity(0.62);
        let accent = caption::tab_accent(self.dark);
        let tabs = (0..self.tabs.len()).map(|index| {
            let selected = index == self.active;
            div()
                .id(("shot-tab", index))
                .h_full()
                .px_1()
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .gap_1()
                .text_sm()
                .whitespace_nowrap()
                .text_color(if selected { p.text } else { idle })
                .when(selected, |tab| tab.font_weight(FontWeight::SEMIBOLD))
                .child(
                    div()
                        .max_w(px(TAB_NAME_MAX))
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(self.tab_label(index)),
                )
                .child(
                    gpui_kit::div()
                        .id(("shot-tab-close", index))
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(18.))
                        .rounded(px(4.))
                        .hover(|style| style.bg(p.text.opacity(0.12)))
                        .tooltip(crate::tooltip::hover("Close tab"))
                        .child(Icon::new(LucideIcon::X).size(px(12.)).text_color(idle))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.close_tab(index, window, cx);
                        })),
                )
                .when(selected, |tab| {
                    tab.child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .h(px(3.))
                            .bg(accent),
                    )
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    if index != this.active {
                        this.select_tab(index, window, cx);
                    }
                }))
        });
        div()
            .id("shot-tabs")
            .h_full()
            .min_w(px(72.))
            .flex()
            .flex_shrink_1()
            .items_stretch()
            .gap_2()
            .pl_2()
            .overflow_x_scroll()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                // Keep the title bar from starting a window move.
                cx.stop_propagation();
                window.prevent_default();
            })
            .children(tabs)
    }

    fn render_titlebar(
        &self,
        p: Palette,
        cropping: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let title = self.window_title();
        let content_w =
            (f32::from(window.viewport_size().width) - caption::TITLEBAR_CONTROLS_W).max(200.);
        let several = self.tabs.len() > 1 && !cropping;
        let help = {
            let (root, dark) = (self.project_root.clone(), self.dark);
            move |menu: PopupMenu, _: &mut Window, _: &mut Context<PopupMenu>| {
                crate::app_menu::help_menu(
                    menu,
                    WINDOW_TITLE,
                    "Annotate and save screenshots.",
                    PREVIEW_SHORTCUTS.join("\n"),
                    root.clone(),
                    dark,
                )
            }
        };
        let label = if self.tabs.len() > 1 {
            WINDOW_TITLE.to_string()
        } else {
            title.clone()
        };
        caption::caption_title_bar()
            .h(px(caption::CAPTION_ROW_PX))
            .bg(p.titlebar_bg)
            .border_color(transparent_black())
            .child(
                h_flex()
                    .h_full()
                    .w(px(content_w))
                    .gap_2()
                    .items_center()
                    .child(caption::caption_icon_button(
                        self.caption_icon.clone(),
                        p.text,
                        title,
                        window,
                    ))
                    .child(caption::caption_title(label, p.text))
                    .when(several, |row| row.child(self.render_tabs(p, cx)))
                    .child(div().flex_1())
                    .child(crate::app_menu::menu_bar_items(vec![
                        crate::app_menu::menu_button("shot-menu-help", "Help", help),
                    ]))
                    .child(caption::caption_theme_toggle(
                        "shot-theme",
                        "shot-theme-btn",
                        self.dark,
                        p.text,
                        cx.listener(|this, _, _, cx| {
                            caption::toggle_cached_theme(&mut this.dark, cx);
                            caption::apply_kit_theme(this.dark, cx);
                            cx.notify();
                        }),
                    )),
            )
    }

    fn tool_button(
        &self,
        tool: Tool,
        icon: LucideIcon,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let id = SharedString::from(format!("shot-tool-{}", tool.key()));
        icon_toggle(id, icon, tool.tip(), self.tool == tool, true, cx).on_click(cx.listener(
            move |this, _, window, cx| {
                this.set_tool(tool, window, cx);
            },
        ))
    }

    fn render_rail(&self, cropping: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let on = self.settings.snap;
        let tip = if on {
            "Snap to edges (Alt: hold to disable)"
        } else {
            "Snap to edges — off (click to enable)"
        };
        let snap = icon_toggle("shot-snap", LucideIcon::Magnet, tip, on, true, cx)
            .on_click(cx.listener(|this, _, _, cx| this.set_snap(!this.settings.snap, cx)));
        let rail = v_flex()
            .id("shot-rail")
            .flex_none()
            .w(px(RAIL_W))
            .h_full()
            .py_1()
            .gap(px(2.))
            .items_center()
            .overflow_y_scroll();
        if cropping {
            return rail.child(snap);
        }
        let can_undo = self
            .canvas()
            .is_some_and(|canvas| canvas.read(cx).can_undo());
        let undo = icon_toggle(
            "shot-undo",
            LucideIcon::Undo2,
            "Undo (Ctrl+Z)",
            false,
            can_undo,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.command(Command::Undo, cx);
        }));
        TOOLS
            .into_iter()
            .fold(rail, |rail, (tool, icon)| {
                rail.child(self.tool_button(tool, icon, cx))
            })
            .child(undo)
            .child(snap)
            .child(self.color_button(cx))
            .child(self.tool_button(Tool::Eyedropper, LucideIcon::Pipette, cx))
    }

    fn color_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let palette = Arc::clone(&self.palette);
        Button::new("shot-color")
            .ghost()
            .size(px(32.))
            .p_0()
            .tooltip(format!("Color ({})", to_hex(self.color)))
            .child(swatch(self.color, 20.))
            .dropdown_menu(move |menu, _, cx| {
                crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                let mut menu = menu.scrollable(true).max_h(px(560.));
                for (hex, hint) in palette.iter() {
                    let Some(color) = parse_hex(hex) else {
                        continue;
                    };
                    let label = if hint.is_empty() {
                        hex.clone()
                    } else {
                        format!("{hex} — {hint}")
                    };
                    let view = view.clone();
                    let spoken = label.clone();
                    let row = PopupMenuItem::element(move |_, _| {
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(swatch(color, 18.))
                            .child(label.clone())
                    });
                    menu = menu.item(row.accessibility_label(spoken).on_click(move |_, _, cx| {
                        view.update(cx, |this, cx| this.set_color(color, cx));
                    }));
                }
                menu.separator()
                    .item(crate::app_menu::view_item(
                        "Pick with eyedropper",
                        LucideIcon::Pipette,
                        view.clone(),
                        |this: &mut Self, window, cx| this.pick_with_eyedropper(window, cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Choose color…",
                        LucideIcon::Palette,
                        view.clone(),
                        |this: &mut Self, window, cx| this.choose_color(window, cx),
                    ))
            })
    }

    /// Cancel and OK of the crop mode, in place of the footer.
    fn render_crop_bar(&self, canvas: &Entity<Canvas>, cx: &App) -> impl IntoElement {
        let (cancel, confirm) = (canvas.clone(), canvas.clone());
        h_flex()
            .w_full()
            .h(px(FOOTER_PX))
            .gap_2()
            .items_center()
            .justify_center()
            .child(
                Button::new("shot-crop-cancel")
                    .icon(LucideIcon::X)
                    .label("Cancel")
                    .tooltip("Cancel crop (Esc)")
                    .on_click(move |_, _, cx| {
                        cancel.update(cx, |canvas, cx| canvas.cancel_crop(cx));
                    }),
            )
            .child(
                Button::new("shot-crop-ok")
                    .primary()
                    .icon(LucideIcon::CircleCheck)
                    .label("OK")
                    .tooltip("Apply crop (Enter)")
                    .disabled(!canvas.read(cx).crop_pending())
                    .on_click(move |_, _, cx| {
                        confirm.update(cx, |canvas, cx| canvas.confirm_crop(cx));
                    }),
            )
    }
}

const PICK_HINT: &str = "Click a pixel to set the color · Esc to cancel";

impl Render for PreviewView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        caption::sync_cached_theme(&mut self.dark, cx);
        let p = palette(self.dark);
        let canvas = self.canvas();
        let state = canvas.as_ref().map(|canvas| canvas.read(cx));
        let cropping = state.is_some_and(|canvas| canvas.tool() == Tool::Crop);
        let typing = state.is_some_and(Canvas::is_text_editing);
        let text_bar = !cropping && (typing || self.tool == Tool::Text);
        let width = f32::from(window.viewport_size().width);
        let bottom = match canvas.as_ref().filter(|_| cropping) {
            Some(canvas) => self.render_crop_bar(canvas, cx).into_any_element(),
            None => footer::render(
                self.status.clone(),
                self.tabs.len() > 1,
                width,
                &cx.entity(),
                window,
            )
            .into_any_element(),
        };
        let content =
            v_flex()
                .id("screenshot-preview")
                .track_focus(&self.focus)
                .size_full()
                .overflow_hidden()
                .bg(caption::window_fill(self.dark, p.window_bg))
                .text_color(p.text)
                .on_key_down(cx.listener(Self::on_key))
                .on_modifiers_changed(cx.listener(|this, event: &ModifiersChangedEvent, _, cx| {
                    if let Some(canvas) = this.canvas() {
                        canvas.update(cx, |canvas, cx| {
                            canvas.modifiers_changed(event.modifiers, cx);
                        });
                    }
                }))
                .child(
                    div()
                        .flex_none()
                        .child(self.render_titlebar(p, cropping, window, cx)),
                )
                .when(text_bar, |content| {
                    content.child(
                        div()
                            .flex_none()
                            .w_full()
                            .px_2()
                            .py_1()
                            .child(self.text_bar.clone()),
                    )
                })
                .child(
                    h_flex()
                        .flex_1()
                        .w_full()
                        .min_h_0()
                        .items_stretch()
                        .overflow_hidden()
                        .child(self.render_rail(cropping, cx))
                        .child(div().flex_1().min_w_0().h_full().relative().children(
                            canvas.map(|canvas| div().absolute().inset_0().child(canvas)),
                        )),
                )
                .child(div().flex_none().w_full().child(bottom));
        crate::identity_menu::attach(window, cx, content)
    }
}

fn swatch(color: [u8; 4], side: f32) -> impl IntoElement {
    gpui_kit::div()
        .flex_none()
        .size(px(side))
        .rounded(px(3.))
        .border_1()
        .border_color(hexa(0x80_80_80, 0.8))
        .bg(to_hsla(color))
}

fn color_text(color: [u8; 4]) -> String {
    let [r, g, b, _] = color;
    format!("{} · rgb({r}, {g}, {b})", to_hex(color))
}

fn from_hsla(color: Hsla) -> [u8; 4] {
    let color = Rgba::from(color);
    let byte = |value: f32| (value * 255.).round() as u8;
    [byte(color.r), byte(color.g), byte(color.b), 255]
}

#[derive(Clone, Copy)]
struct Palette {
    window_bg: Hsla,
    titlebar_bg: Hsla,
    text: Hsla,
}

fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            window_bg: hexa(0x20_20_20, 0.96),
            titlebar_bg: hexa(0x1C_1C_1C, 0.),
            text: hexa(0xFF_FF_FF, 0.94),
        }
    } else {
        Palette {
            window_bg: hexa(0xF3_F3_F3, 1.),
            titlebar_bg: hexa(0xEB_EB_EB, 0.),
            text: hexa(0, 0.90),
        }
    }
}

/// Place the new window like the other app windows.
fn place_preview_window() {
    let (x, y, width, height) = hsk_win::work_area_at(0, 0);
    let area = hsk_win::WorkArea {
        x: x as f32,
        y: y as f32,
        width: width as f32,
        height: height as f32,
    };
    match hsk_win::compute_app_window_placement(area, hsk_win::STANDARD_WIDTH) {
        hsk_win::AppWindowPlacement::Maximize { .. } => {
            let _ = hsk_win::place_gpui_window(WINDOW_TITLE, x, y, width, height);
        }
        hsk_win::AppWindowPlacement::Windowed(rect) => {
            let _ = hsk_win::place_gpui_window(
                WINDOW_TITLE,
                rect.x.round() as i32,
                rect.y.round() as i32,
                rect.width.round() as i32,
                rect.height.round() as i32,
            );
        }
    }
}

pub fn open_preview_window(
    dark: bool,
    icon_path: PathBuf,
    project_root: PathBuf,
    image: ShotImage,
    cx: &mut App,
) -> Task<Result<(AnyWindowHandle, Entity<PreviewView>)>> {
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(crate::window_placement::app_window_bounds(cx));
    options.window_background = WindowBackgroundAppearance::Opaque;
    options.window_min_size = Some(size(px(480.), px(360.)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        if icon_path.is_file() {
            let _ = hsk_win::apply_window_icons(Some(icon_path.as_path()));
        }
        let caption_icon = caption::caption_icon_path(&icon_path);
        let view =
            cx.new(|cx| PreviewView::new(dark, caption_icon, project_root, image, window, cx));
        PreviewView::install_close_guard(view.clone(), window, cx);
        let focus = view.read(cx).focus.clone();
        window.focus(&focus, cx);
        view
    });
    cx.spawn(async move |_| {
        let (handle, view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        place_preview_window();
        Ok((handle, view))
    })
}

#[cfg(test)]
mod tests {
    // `gpui_kit::*` brings its own `test` macro.
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn color_text_lists_hex_and_rgb() {
        assert_eq!(color_text([222, 43, 38, 255]), "#de2b26 · rgb(222, 43, 38)");
    }

    #[test]
    fn hsla_round_trip_keeps_the_color() {
        let color = [0x3A, 0x78, 0xBC, 255];
        assert_eq!(from_hsla(to_hsla(color)), color);
    }

    #[test]
    fn shortcut_rows_have_three_columns() {
        for row in PREVIEW_SHORTCUTS {
            assert_eq!(row.split('\t').count(), 3, "{row}");
        }
    }
}
