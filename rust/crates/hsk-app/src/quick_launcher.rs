//! GPUI Quick launcher — Python `OnQuickLauncher` overlay with Fluent icon tiles.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use image::{Frame, RgbaImage};
use smallvec::SmallVec;

use crate::caption_chrome::{hexa, px_f32};
use crate::catalog::CatalogItem;
use crate::identity_menu::{div, h_flex, v_flex};

const TITLEBAR_H: f32 = 32.;
const FOOTER_H: f32 = 32.;
const SECTION_H: f32 = 22.;
const GRID_GAP: f32 = 8.;
const CONTENT_PAD_X: f32 = 32.;
const CONTENT_PAD_Y: f32 = 24.;
pub const WINDOW_TITLE: &str = "Quick launcher";
const TILE_W: f32 = 140.;
const TILE_H: f32 = 124.;
const TILE_MIN_SCALE: f32 = 0.82;
const ICON_PX: f32 = 48.;
const ICON_RASTER_PX: u32 = 96;
const SCROLL_GUTTER: f32 = 12.;
const DEFAULT_W: f32 = 1024.;
const MIN_W: f32 = 900.;
const MIN_H: f32 = 560.;

#[derive(Clone)]
pub struct MarkdownChoice {
    pub icon: String,
    pub title: String,
    pub ai_screenshot: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct Palette {
    window_bg: Hsla,
    titlebar_bg: Hsla,
    tile_bg: Hsla,
    tile_hover: Hsla,
    border: Hsla,
    text: Hsla,
    text_secondary: Hsla,
    accent: Hsla,
    selection: Hsla,
}

impl Palette {
    pub(crate) fn from_dark(dark: bool) -> Self {
        if dark {
            Self {
                window_bg: hexa(0x20_20_20, 0.92),
                titlebar_bg: hexa(0x1C_1C_1C, 0.0),
                tile_bg: hexa(0x2A_2A_2A, 0.92),
                tile_hover: hexa(0x33_33_33, 0.95),
                border: hexa(0xFF_FF_FF, 0.08),
                text: hexa(0xFF_FF_FF, 0.94),
                text_secondary: hexa(0xFF_FF_FF, 0.70),
                accent: hexa(0x8F_BB_E0, 1.0),
                selection: hexa(0x3A_78_BC, 0.28),
            }
        } else {
            Self {
                window_bg: hexa(0xF3_F3_F3, 0.96),
                titlebar_bg: hexa(0xEB_EB_EB, 0.0),
                tile_bg: hexa(0xFF_FF_FF, 0.92),
                tile_hover: hexa(0xF3_F7_FB, 1.0),
                border: hexa(0x00_00_00, 0.07),
                text: hexa(0x1A_1A_1A, 0.94),
                text_secondary: hexa(0x5C_63_70, 1.0),
                accent: hexa(0x3A_78_BC, 1.0),
                selection: hexa(0xEA_F1_F8, 1.0),
            }
        }
    }
}

/// Quick-launcher actions, sorted like Python and without `OnNewMarkdown` when the panel is on.
pub fn launcher_actions(items: Vec<CatalogItem>, split_markdown: bool) -> Vec<CatalogItem> {
    let mut actions: Vec<_> = items
        .into_iter()
        .filter(|item| item.quick_launcher)
        .filter(|item| !(split_markdown && item.id == "OnNewMarkdown"))
        .collect();
    actions.sort_by(|a, b| a.plain_title().cmp(b.plain_title()));
    actions
}

/// Load Markdown panel choices from `config.json`, matching `OnNewMarkdown`.
pub fn load_markdown_choices(project_root: &Path) -> (bool, Vec<MarkdownChoice>) {
    let Some(value) = crate::config::load_app_config(project_root) else {
        return (true, default_markdown_commands());
    };
    let split = value
        .get("quick_launcher_markdown_in_panel")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let mut choices = Vec::new();
    if let Some(templates) = value.get("markdown_templates").and_then(|v| v.as_object()) {
        for name in templates.keys() {
            let icon = name.chars().next().unwrap_or('📝').to_string();
            choices.push(MarkdownChoice {
                icon,
                title: name.clone(),
                ai_screenshot: true,
            });
        }
    }
    choices.extend(default_markdown_commands());
    choices.sort_by(|a, b| markdown_sort_key(&a.title).cmp(&markdown_sort_key(&b.title)));
    (split, choices)
}

fn default_markdown_commands() -> Vec<MarkdownChoice> {
    [
        ("✏️", "Edit from template"),
        ("✍️", "New article"),
        ("📖", "New diary note"),
        ("🪶", "New memory"),
        ("💤", "New dream note"),
        ("📋", "New cases note"),
        ("📓", "New note"),
        ("📓", "New note with images"),
        ("🎞️", "New Marp presentation"),
        ("📒", "New Jupyter notebook"),
        ("❞", "New quotes"),
    ]
    .into_iter()
    .map(|(icon, title)| MarkdownChoice {
        icon: icon.into(),
        title: title.into(),
        ai_screenshot: false,
    })
    .collect()
}

fn markdown_sort_key(title: &str) -> String {
    let stripped = title.trim_start();
    for (index, ch) in stripped.char_indices() {
        if ch.is_alphanumeric() {
            return stripped[index..].trim_start().to_lowercase();
        }
    }
    stripped.to_lowercase()
}

pub fn quick_launcher_hotkey(project_root: &Path) -> Option<String> {
    crate::action_hotkeys::load_hotkeys_for_action(project_root, "OnQuickLauncher")
        .into_iter()
        .next()
}

struct LauncherView {
    caption_icon: PathBuf,
    dark: bool,
    actions: Vec<CatalogItem>,
    markdown: Vec<MarkdownChoice>,
    svg_icons: HashMap<String, Arc<RenderImage>>,
    emoji_icons: HashMap<String, Arc<RenderImage>>,
    split_markdown: bool,
    selected: usize,
    hint: String,
    help_open: bool,
    focus: FocusHandle,
    grid_scroll: ScrollHandle,
}

impl LauncherView {
    fn new(
        caption_icon: PathBuf,
        dark: bool,
        actions: Vec<CatalogItem>,
        markdown: Vec<MarkdownChoice>,
        split_markdown: bool,
        hint: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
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
        window.on_window_should_close(cx, |_window, _cx| {
            hsk_win::hide_gpui_window(WINDOW_TITLE);
            false
        });
        crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        window.defer(cx, |window, _| {
            crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        });
        let svg_icons = raster_action_icons(&actions);
        let emoji_icons = raster_emoji_icons(&actions, &markdown);
        Self {
            caption_icon,
            dark,
            actions,
            markdown,
            svg_icons,
            emoji_icons,
            split_markdown,
            selected: 0,
            hint,
            help_open: false,
            focus: cx.focus_handle(),
            grid_scroll: ScrollHandle::new(),
        }
    }

    fn action_icon(&self, item: &CatalogItem) -> AnyElement {
        if let Some(raster) = self.svg_icons.get(&item.icon_svg) {
            return img(raster.clone())
                .size(px(ICON_PX))
                .object_fit(ObjectFit::Contain)
                .into_any_element();
        }
        self.emoji_icon(if item.icon.is_empty() {
            "⚙️"
        } else {
            item.icon.as_str()
        })
    }

    fn emoji_icon(&self, icon: &str) -> AnyElement {
        emoji_icon(&self.emoji_icons, icon)
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn card_count(&self) -> usize {
        self.actions.len()
            + if self.split_markdown {
                self.markdown.len()
            } else {
                0
            }
    }

    fn columns(&self, window: &Window) -> usize {
        grid_metrics(px_f32(window.viewport_size().width)).0
    }

    fn move_selection(&mut self, dx: i32, dy: i32, window: &Window, cx: &mut Context<Self>) {
        let count = self.card_count();
        if count == 0 {
            return;
        }
        let cols = self.columns(window) as i32;
        let mut index = self.selected as i32;
        index += dx + dy * cols;
        self.selected = index.clamp(0, count as i32 - 1) as usize;
        cx.notify();
    }

    fn run_selected(&mut self, cx: &mut Context<Self>) {
        if self.selected < self.actions.len() {
            let id = self.actions[self.selected].id.clone();
            self.run_action(&id, cx);
            return;
        }
        let md_index = self.selected.saturating_sub(self.actions.len());
        if let Some(choice) = self.markdown.get(md_index) {
            let title = choice.title.clone();
            self.run_markdown(&title, false, cx);
        }
    }

    fn run_action(&mut self, id: &str, cx: &mut Context<Self>) {
        hsk_win::hide_gpui_window(WINDOW_TITLE);
        let id = id.to_string();
        cx.spawn(async move |_this, cx| {
            let _ = cx.update(|cx| crate::run_action_id(cx, &id));
        })
        .detach();
    }

    fn run_markdown(&mut self, title: &str, ai_screenshot: bool, cx: &mut Context<Self>) {
        hsk_win::hide_gpui_window(WINDOW_TITLE);
        let Some(root) = cx
            .try_global::<crate::AppGlobals>()
            .map(crate::AppGlobals::project_root)
        else {
            return;
        };
        crate::markdown::new_note::run(cx, root, self.dark, title.to_string(), ai_screenshot);
    }

    fn render_titlebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let content_w = (px_f32(window.viewport_size().width)
            - crate::caption_chrome::TITLEBAR_CONTROLS_W)
            .max(200.);
        crate::caption_chrome::caption_title_bar()
            .h(px(crate::caption_chrome::CAPTION_ROW_PX))
            .bg(p.titlebar_bg)
            .border_color(gpui_kit::transparent_black())
            .child(
                h_flex()
                    .id("launcher-caption")
                    .h_full()
                    .w(px(content_w))
                    .min_w_0()
                    .pr_1()
                    .gap_2()
                    .items_center()
                    .child(crate::caption_chrome::caption_icon_button(
                        self.caption_icon.clone(),
                        p.text,
                        WINDOW_TITLE,
                        window,
                    ))
                    .child(crate::caption_chrome::caption_title(
                        "Quick launcher",
                        p.text,
                    ))
                    .child(div().flex_1())
                    .child(
                        div()
                            .flex_shrink_0()
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(
                                Button::new("launcher-help")
                                    .ghost()
                                    .icon(LucideIcon::Menu)
                                    .tooltip("Menu")
                                    .text_color(p.text)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.help_open = !this.help_open;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(crate::caption_chrome::caption_theme_toggle(
                        "launcher-theme",
                        "launcher-theme-btn",
                        self.dark,
                        p.text,
                        cx.listener(|this, _, _, cx| {
                            crate::caption_chrome::toggle_cached_theme(&mut this.dark, cx);
                            cx.notify();
                        }),
                    )),
            )
    }
}

/// Card of the launcher and of the New Markdown window.
pub(crate) fn tile(
    id: impl Into<ElementId>,
    icon: AnyElement,
    title: String,
    selected: bool,
    p: &Palette,
    tile_w: f32,
) -> Stateful<crate::identity_menu::IdentityDiv> {
    v_flex()
        .id(id)
        .w(px(tile_w))
        .h(px(TILE_H))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .gap_2()
        .px_2()
        .rounded_lg()
        .border_1()
        .border_color(if selected { p.accent } else { p.border })
        .bg(if selected { p.selection } else { p.tile_bg })
        .cursor_pointer()
        .hover(|el| el.bg(p.tile_hover))
        .tooltip(crate::tooltip::hover(title.clone()))
        .child(icon)
        .child(
            div()
                .w_full()
                .text_xs()
                .text_center()
                .text_color(p.text)
                .child(title),
        )
}

impl Render for LauncherView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl LauncherView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        let p = self.palette();
        let tile_w = grid_metrics(px_f32(window.viewport_size().width)).1;
        let mut actions = h_flex().w_full().gap_2().flex_wrap();
        for (index, item) in self.actions.iter().enumerate() {
            let selected = self.selected == index;
            let id = item.id.clone();
            let icon = self.action_icon(item);
            let title = item.plain_title().to_string();
            let menu_title = title.clone();
            let menu_id = id.clone();
            actions = actions.child(
                tile(
                    SharedString::from(format!("ql-action-{id}")),
                    icon,
                    title,
                    selected,
                    &p,
                    tile_w,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.selected = index;
                    this.run_action(&id, cx);
                }))
                .context_menu(move |menu, _, menu_cx| {
                    crate::app_menu::set_menu_dark(Theme::global(menu_cx).is_dark());
                    let title = menu_title.clone();
                    let action_id = menu_id.clone();
                    menu.item(
                        PopupMenuItem::new(format!("Copy title: {title}")).on_click({
                            let title = title.clone();
                            move |_, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(title.clone()));
                            }
                        }),
                    )
                    .item(
                        PopupMenuItem::new(format!("Copy action id: {action_id}")).on_click({
                            let action_id = action_id.clone();
                            move |_, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(action_id.clone()));
                            }
                        }),
                    )
                }),
            );
        }

        let mut markdown = h_flex().w_full().gap_2().flex_wrap();
        if self.split_markdown {
            for (index, choice) in self.markdown.iter().enumerate() {
                let selected = self.selected == self.actions.len() + index;
                let title = choice.title.clone();
                let ai_title = choice.title.clone();
                let show_ai = choice.ai_screenshot;
                markdown = markdown.child(
                    div()
                        .relative()
                        .child(
                            tile(
                                SharedString::from(format!("ql-md-{index}")),
                                self.emoji_icon(&choice.icon),
                                choice.title.clone(),
                                selected,
                                &p,
                                tile_w,
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.selected = this.actions.len() + index;
                                this.run_markdown(&title, false, cx);
                            }))
                            .context_menu({
                                let title = choice.title.clone();
                                move |menu, _, menu_cx| {
                                    crate::app_menu::set_menu_dark(
                                        Theme::global(menu_cx).is_dark(),
                                    );
                                    let title = title.clone();
                                    menu.item(
                                        PopupMenuItem::new(format!("Copy title: {title}"))
                                            .on_click(move |_, _, cx| {
                                                cx.write_to_clipboard(ClipboardItem::new_string(
                                                    title.clone(),
                                                ));
                                            }),
                                    )
                                }
                            }),
                        )
                        .when(show_ai, |el| {
                            el.child(ai_screenshot_button(
                                ("ql-ai", index),
                                cx.listener(move |this, _, _, cx| {
                                    this.run_markdown(&ai_title, true, cx);
                                }),
                            ))
                        }),
                );
            }
        }

        v_flex()
            .id("launcher-root")
            .track_focus(&self.focus)
            .size_full()
            .overflow_hidden()
            .bg(crate::caption_chrome::window_fill(self.dark, p.window_bg))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                match key {
                    "escape" => {
                        hsk_win::hide_gpui_window(WINDOW_TITLE);
                    }
                    "enter" | "space" => this.run_selected(cx),
                    "left" => this.move_selection(-1, 0, window, cx),
                    "right" => this.move_selection(1, 0, window, cx),
                    "up" => this.move_selection(0, -1, window, cx),
                    "down" => this.move_selection(0, 1, window, cx),
                    "tab" => {
                        let dx = if event.keystroke.modifiers.shift {
                            -1
                        } else {
                            1
                        };
                        this.move_selection(dx, 0, window, cx);
                    }
                    "f1" => {
                        this.help_open = true;
                        cx.notify();
                    }
                    _ => {}
                }
            }))
            .child(self.render_titlebar(window, cx))
            .child(crate::scroll_pane::vertical(
                "launcher-scroll",
                &self.grid_scroll,
                div().px_4().py_3().child(
                    v_flex()
                        .w_full()
                        .gap_3()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text)
                                .child("Actions"),
                        )
                        .child(actions)
                        .when(self.split_markdown, |el| {
                            el.child(div().w_full().h(px(1.)).bg(p.border))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.text)
                                        .child("New Markdown"),
                                )
                                .child(markdown)
                        }),
                ),
            ))
            .child(
                div()
                    .w_full()
                    .px_4()
                    .py_2()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(self.hint.clone()),
            )
            .when(self.help_open, |el| {
                el.child(
                    div()
                        .id("launcher-help-overlay")
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(hexa(0x00_00_00, 0.28))
                        .child(
                            v_flex()
                                .w(px(420.))
                                .gap_2()
                                .p_4()
                                .rounded_lg()
                                .border_1()
                                .border_color(p.border)
                                .bg(crate::caption_chrome::popup_fill(self.dark))
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.text)
                                        .child("Quick launcher — Keyboard shortcuts"),
                                )
                                .child(help_line("Esc", "Hide Quick launcher", &p))
                                .child(help_line(
                                    "Enter / Space",
                                    "Run the focused action card",
                                    &p,
                                ))
                                .child(help_line("Tab", "Move focus between cards", &p))
                                .child(help_line("Arrow keys", "Move focus between cards", &p))
                                .child(help_line("F1", "Show this keyboard shortcuts help", &p))
                                .child(
                                    Button::new("launcher-help-close")
                                        .label("Close")
                                        .icon(LucideIcon::X)
                                        .tooltip("Close")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.help_open = false;
                                            cx.notify();
                                        })),
                                ),
                        ),
                )
            })
    }
}

/// Rendered emojis by their text.
pub(crate) type EmojiIcons = HashMap<String, Arc<RenderImage>>;

pub(crate) fn emoji_icon(icons: &EmojiIcons, icon: &str) -> AnyElement {
    if let Some(raster) = icons.get(icon) {
        return img(raster.clone())
            .size(px(ICON_PX))
            .object_fit(ObjectFit::Contain)
            .into_any_element();
    }
    emoji_fallback(icon)
}

/// Camera button in the corner of a template card.
pub(crate) fn ai_screenshot_button(
    id: impl Into<ElementId>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .absolute()
        .top(px(6.))
        .right(px(6.))
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            Button::new(id)
                .ghost()
                .icon(LucideIcon::Camera)
                .tooltip("Fill with AI from screenshot: capture region, send to BotHub, then open the filled form")
                .on_click(on_click),
        )
}

fn emoji_fallback(icon: &str) -> AnyElement {
    div()
        .size(px(ICON_PX))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(36.))
        .child(icon.to_string())
        .into_any_element()
}

pub(crate) fn raster_emoji_icons(
    actions: &[CatalogItem],
    markdown: &[MarkdownChoice],
) -> EmojiIcons {
    let mut icons = HashMap::new();
    let mut remember = |emoji: &str| {
        if emoji.is_empty() || icons.contains_key(emoji) {
            return;
        }
        if let Some(image) = crate::tray_menu::raster_emoji(emoji, ICON_RASTER_PX) {
            icons.insert(emoji.to_string(), image);
        }
    };
    for item in actions {
        if item.icon_svg.is_empty() {
            remember(if item.icon.is_empty() {
                "⚙️"
            } else {
                item.icon.as_str()
            });
        }
    }
    for choice in markdown {
        remember(&choice.icon);
    }
    icons
}

fn raster_action_icons(actions: &[CatalogItem]) -> HashMap<String, Arc<RenderImage>> {
    let mut icons = HashMap::new();
    for item in actions {
        if item.icon_svg.is_empty() || icons.contains_key(&item.icon_svg) {
            continue;
        }
        if let Some(image) = raster_svg_icon(&item.icon_svg) {
            icons.insert(item.icon_svg.clone(), image);
        }
    }
    icons
}

fn raster_svg_icon(path: &str) -> Option<Arc<RenderImage>> {
    let data = std::fs::read(path).ok()?;
    let (w, h, rgba) = hsk_win::svg_bytes_to_rgba_scaled(&data, ICON_RASTER_PX, 1.0)?;
    rgba_to_render_image(w, h, rgba)
}

fn rgba_to_render_image(w: u32, h: u32, mut rgba: Vec<u8>) -> Option<Arc<RenderImage>> {
    for px in rgba.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let buffer = RgbaImage::from_raw(w, h, rgba)?;
    Some(Arc::new(RenderImage::new(SmallVec::from_const([
        Frame::new(buffer),
    ]))))
}

/// Column count and tile width that fill the pane, matching Python
/// `resolve_uniform_item_width` (base 140, gap 8, min scale 0.82).
fn grid_metrics(window_width: f32) -> (usize, f32) {
    fit_columns(window_width - CONTENT_PAD_X - SCROLL_GUTTER)
}

/// Same for a pane whose inner width is known.
pub(crate) fn fit_columns(available: f32) -> (usize, f32) {
    let available = available.max(1.0);
    let mut columns = (((available + GRID_GAP) / (TILE_W + GRID_GAP)).floor() as usize).max(1);
    let extra = columns + 1;
    let width_for_extra = (available - (extra as f32 - 1.0) * GRID_GAP) / extra as f32;
    if width_for_extra / TILE_W >= TILE_MIN_SCALE {
        columns = extra;
    }
    let tile_w = ((available - (columns as f32 - 1.0) * GRID_GAP) / columns as f32).max(1.0);
    (columns, tile_w)
}

fn grid_rows(count: usize, cols: usize) -> usize {
    if count == 0 {
        0
    } else {
        count.div_ceil(cols)
    }
}

fn fitted_window_height(action_rows: usize, markdown_rows: usize, split: bool) -> f32 {
    let mut height = TITLEBAR_H + CONTENT_PAD_Y + FOOTER_H + SECTION_H + 12.;
    height += action_rows as f32 * TILE_H + action_rows.saturating_sub(1) as f32 * GRID_GAP;
    if split {
        height += 12. + 1. + 12. + SECTION_H + 12.;
        height += markdown_rows as f32 * TILE_H + markdown_rows.saturating_sub(1) as f32 * GRID_GAP;
    }
    height.max(MIN_H)
}

fn help_line(keys: &'static str, text: &'static str, p: &Palette) -> impl IntoElement {
    h_flex()
        .w_full()
        .gap_3()
        .child(
            div()
                .w(px(110.))
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.accent)
                .child(keys),
        )
        .child(div().text_sm().text_color(p.text).child(text))
}

pub fn open_quick_launcher(
    dark: bool,
    icon_path: PathBuf,
    project_root: PathBuf,
    actions: Vec<CatalogItem>,
    cx: &mut App,
) -> Task<anyhow::Result<AnyWindowHandle>> {
    let (split, markdown) = load_markdown_choices(&project_root);
    let mut hint = "Click a card to run · Drag to move · Esc or X to close".to_string();
    if let Some(hotkey) = quick_launcher_hotkey(&project_root) {
        hint.push_str(&format!(" · {hotkey} to toggle"));
    }
    let cols = grid_metrics(DEFAULT_W).0;
    let action_rows = grid_rows(actions.len(), cols);
    let markdown_rows = if split {
        grid_rows(markdown.len(), cols)
    } else {
        0
    };
    let fitted_h = fitted_window_height(action_rows, markdown_rows, split);
    let want_h = fitted_h;
    let restored = match cx.primary_display() {
        Some(display) => {
            let area = display.visible_bounds();
            let max_h = px_f32(area.size.height).max(MIN_H);
            let height = want_h.min(max_h);
            let want = size(px(DEFAULT_W), px(height));
            let origin = point(
                area.origin.x + (area.size.width - want.width) / 2.,
                area.origin.y + (area.size.height - want.height) / 2.,
            );
            Bounds::new(origin, want)
        }
        None => Bounds::centered(None, size(px(DEFAULT_W), px(want_h)), cx),
    };
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(WindowBounds::Windowed(restored));
    options.window_background = WindowBackgroundAppearance::MicaBackdrop;
    options.window_min_size = Some(size(px(MIN_W), px(MIN_H)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        if icon_path.is_file() {
            let _ = hsk_win::apply_window_icons(Some(icon_path.as_path()));
        }
        let caption_icon = crate::caption_chrome::caption_icon_path(&icon_path);
        let view = cx.new(|cx| {
            LauncherView::new(
                caption_icon,
                dark,
                actions,
                markdown,
                split,
                hint,
                window,
                cx,
            )
        });
        let focus = view.read(cx).focus.clone();
        window.focus(&focus, cx);
        view
    });
    cx.spawn(async move |_| {
        let (handle, _view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        let _ = hsk_win::set_gpui_window_topmost(WINDOW_TITLE);
        Ok(handle)
    })
}

#[cfg(test)]
mod tests {
    use super::{launcher_actions, markdown_sort_key};
    use crate::catalog::CatalogItem;

    fn item(id: &str, title: &str, quick_launcher: bool) -> CatalogItem {
        CatalogItem {
            id: id.into(),
            title: title.into(),
            title_plain: title.into(),
            title_markdown: String::new(),
            description: String::new(),
            icon: "⭐".into(),
            icon_svg: String::new(),
            tray_icon_path: String::new(),
            tray_icon_emoji: String::new(),
            group: String::new(),
            group_icon: String::new(),
            group_icon_path: String::new(),
            added_at: String::new(),
            added_date: String::new(),
            missing_added_at: false,
            cli_available: false,
            cli_copy: String::new(),
            bold_title: false,
            identity_name: String::new(),
            identity_class: String::new(),
            identity_path: String::new(),
            search_haystack: String::new(),
            quick_launcher,
        }
    }

    #[test]
    fn markdown_panel_hides_new_markdown_action() {
        let items = vec![
            item("OnFlipSlashes", "Flip slashes", true),
            item("OnNewMarkdown", "New Markdown…", true),
            item("OnAbout", "About", false),
        ];
        let hidden = launcher_actions(items.clone(), true);
        assert_eq!(hidden.len(), 1);
        assert_eq!(hidden[0].id, "OnFlipSlashes");
        let shown = launcher_actions(items, false);
        assert_eq!(shown.len(), 2);
        assert_eq!(shown[0].id, "OnFlipSlashes");
        assert_eq!(shown[1].id, "OnNewMarkdown");
    }

    #[test]
    fn markdown_sort_ignores_leading_emoji() {
        assert_eq!(markdown_sort_key("📖 Book"), "book");
        assert!(markdown_sort_key("📖 Book") < markdown_sort_key("☕ Coffee"));
    }
}
