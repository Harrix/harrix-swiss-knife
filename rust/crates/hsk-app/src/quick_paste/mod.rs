//! GPUI Quick paste — Python `apps/snippets` overlay.

pub(crate) mod db;

use std::path::PathBuf;
use std::time::Duration;

use crate::caption_chrome::hexa;
use crate::identity_menu::{div, h_flex, v_flex};
use db::{
    matches_search, parse_bulk, parse_hex_color, serialize_items, sort_items, SnippetItem,
    SnippetsDb, ZONES, ZONE_COLOR, ZONE_EMOJI, ZONE_PHRASE, ZONE_SYMBOL,
};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::{ContextMenuExt as _, DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

pub const WINDOW_TITLE: &str = "Quick paste";
const SEARCH_FIELD_H: f32 = 32.;
const ICON_TILE_PX: f32 = 34.;
const ICON_GLYPH_PX: f32 = 20.;
const PHRASE_ROW_H: f32 = 20.;
const SCRIPT_GLYPH_PX: f32 = 19.;
/// Python resize row: size grip plus the bottom inset under the columns.
const FOOTER_H: f32 = 28.;
const ICON_GAP_PX: f32 = 2.;
/// Python color rows are 26 px, chip plus the gap to the next row.
const COLOR_ROW_H: f32 = 26.;
/// Room under the phrase list for the horizontal scrollbar.
const PHRASE_BAR_GUTTER: f32 = 18.;

const SUPERSCRIPT: &[(&str, &str)] = &[
    ("⁰", "0"),
    ("¹", "1"),
    ("²", "2"),
    ("³", "3"),
    ("⁴", "4"),
    ("⁵", "5"),
    ("⁶", "6"),
    ("⁷", "7"),
    ("⁸", "8"),
    ("⁹", "9"),
    ("⁺", "+"),
    ("⁻", "-"),
    ("⁼", "="),
    ("⁽", "("),
    ("⁾", ")"),
    ("ᵃ", "a"),
    ("ᵇ", "b"),
    ("ᶜ", "c"),
    ("ᵈ", "d"),
    ("ᵉ", "e"),
    ("ᶠ", "f"),
    ("ᵍ", "g"),
    ("ʰ", "h"),
    ("ⁱ", "i"),
    ("ʲ", "j"),
    ("ᵏ", "k"),
    ("ˡ", "l"),
    ("ᵐ", "m"),
    ("ⁿ", "n"),
    ("ᵒ", "o"),
    ("ᵖ", "p"),
    ("ʳ", "r"),
    ("ˢ", "s"),
    ("ᵗ", "t"),
    ("ᵘ", "u"),
    ("ᵛ", "v"),
    ("ʷ", "w"),
    ("ˣ", "x"),
    ("ʸ", "y"),
    ("ᶻ", "z"),
    ("ᴬ", "A"),
    ("ᴮ", "B"),
    ("ᴰ", "D"),
    ("ᴱ", "E"),
    ("ᴳ", "G"),
    ("ᴴ", "H"),
    ("ᴵ", "I"),
    ("ᴶ", "J"),
    ("ᴷ", "K"),
    ("ᴸ", "L"),
    ("ᴹ", "M"),
    ("ᴺ", "N"),
    ("ᴼ", "O"),
    ("ᴾ", "P"),
    ("ᴿ", "R"),
    ("ᵀ", "T"),
    ("ᵁ", "U"),
    ("ⱽ", "V"),
    ("ᵂ", "W"),
];
const SUBSCRIPT: &[(&str, &str)] = &[
    ("₀", "0"),
    ("₁", "1"),
    ("₂", "2"),
    ("₃", "3"),
    ("₄", "4"),
    ("₅", "5"),
    ("₆", "6"),
    ("₇", "7"),
    ("₈", "8"),
    ("₉", "9"),
    ("₊", "+"),
    ("₋", "-"),
    ("₌", "="),
    ("₍", "("),
    ("₎", ")"),
    ("ₐ", "a"),
    ("ₑ", "e"),
    ("ₕ", "h"),
    ("ᵢ", "i"),
    ("ⱼ", "j"),
    ("ₖ", "k"),
    ("ₗ", "l"),
    ("ₘ", "m"),
    ("ₙ", "n"),
    ("ₒ", "o"),
    ("ₚ", "p"),
    ("ᵣ", "r"),
    ("ₛ", "s"),
    ("ₜ", "t"),
    ("ᵤ", "u"),
    ("ᵥ", "v"),
    ("ₓ", "x"),
];

struct Palette {
    window_bg: Hsla,
    titlebar_bg: Hsla,
    tile_bg: Hsla,
    border: Hsla,
    text: Hsla,
    text_secondary: Hsla,
    accent: Hsla,
    selection: Hsla,
    hover: Hsla,
}

impl Palette {
    fn from_dark(dark: bool) -> Self {
        if dark {
            Self {
                window_bg: hexa(0x20_20_20, 0.40),
                titlebar_bg: hexa(0x1C_1C_1C, 0.0),
                tile_bg: hexa(0x2A_2A_2A, 0.72),
                border: hexa(0xFF_FF_FF, 0.08),
                text: hexa(0xFF_FF_FF, 0.92),
                text_secondary: hexa(0xFF_FF_FF, 0.62),
                accent: hexa(0x3A_78_BC, 1.0),
                selection: hexa(0x2A_4A_6A, 0.85),
                hover: hexa(0x33_33_33, 0.7),
            }
        } else {
            Self {
                window_bg: crate::caption_chrome::light_window_bg(),
                titlebar_bg: hexa(0xF3_F3_F3, 0.0),
                tile_bg: hexa(0xFF_FF_FF, 0.92),
                border: hexa(0xE0_E0_E0, 1.0),
                text: hexa(0x1A_1A_1A, 0.94),
                text_secondary: hexa(0x5C_63_70, 1.0),
                accent: hexa(0x3A_78_BC, 1.0),
                selection: hexa(0xEA_F1_F8, 1.0),
                hover: hexa(0xF3_F7_FB, 1.0),
            }
        }
    }
}

pub struct QuickPasteView {
    caption_icon: PathBuf,
    project_root: PathBuf,
    dark: bool,
    db: SnippetsDb,
    page: usize,
    active_zone: &'static str,
    query: String,
    syncing_search: bool,
    search: Entity<InputState>,
    scripts: Entity<InputState>,
    phrases: Vec<SnippetItem>,
    emoji: Vec<SnippetItem>,
    symbols: Vec<SnippetItem>,
    colors: Vec<SnippetItem>,
    selected: Option<i64>,
    ai_emoji: Vec<String>,
    status: String,
    phrases_scroll: ScrollHandle,
    emoji_scroll: ScrollHandle,
    symbols_scroll: ScrollHandle,
    colors_scroll: ScrollHandle,
    scripts_scroll: ScrollHandle,
    _tab_intercept: Subscription,
}

impl QuickPasteView {
    fn new(
        caption_icon: PathBuf,
        project_root: PathBuf,
        dark: bool,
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
        window.on_window_should_close(cx, |_window, _cx| {
            let _ = hsk_win::hide_gpui_window(WINDOW_TITLE);
            false
        });
        crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        window.defer(cx, |window, _| {
            crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        });
        crate::fonts::apply_ui_font(cx);
        let config =
            crate::config::load_app_config(&project_root).unwrap_or(serde_json::Value::Null);
        let db_path = config
            .get("sqlite_snippets")
            .and_then(|value| value.as_str())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("snippets.db"));
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Phrases"));
        cx.subscribe(&search, |this, input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                if this.syncing_search {
                    return;
                }
                this.query = input.read(cx).value().to_string();
                this.selected = None;
                cx.notify();
            }
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.paste_active(cx);
            }
        })
        .detach();
        let scripts =
            cx.new(|cx| InputState::new(window, cx).placeholder("Click characters, then Add"));
        cx.subscribe(&scripts, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.paste_scripts(cx);
            }
        })
        .detach();
        search.update(cx, |input, cx| input.focus(window, cx));
        // Tab is a Root action, so it never reaches key listeners. Intercept it
        // while Snippets is open and cycle zones the way Python does.
        let view = cx.weak_entity();
        let handle = window.window_handle();
        let tab_intercept = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() != handle || event.keystroke.key.as_str() != "tab" {
                return;
            }
            let mods = &event.keystroke.modifiers;
            if mods.control || mods.alt || mods.platform {
                return;
            }
            let _ = view.update(cx, |this, cx| {
                if this.page != 0 {
                    return;
                }
                this.cycle_zone(!event.keystroke.modifiers.shift, window, cx);
                cx.stop_propagation();
            });
        });
        let mut view = Self {
            caption_icon,
            project_root: project_root.clone(),
            dark,
            db: SnippetsDb::open(db_path, &project_root),
            page: 0,
            active_zone: ZONE_PHRASE,
            query: String::new(),
            syncing_search: false,
            search,
            scripts,
            phrases: Vec::new(),
            emoji: Vec::new(),
            symbols: Vec::new(),
            colors: Vec::new(),
            selected: None,
            ai_emoji: Vec::new(),
            status: String::new(),
            phrases_scroll: ScrollHandle::new(),
            emoji_scroll: ScrollHandle::new(),
            symbols_scroll: ScrollHandle::new(),
            colors_scroll: ScrollHandle::new(),
            scripts_scroll: ScrollHandle::new(),
            _tab_intercept: tab_intercept,
        };
        view.reload();
        view
    }

    pub fn present(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reload();
        self.page = 0;
        self.active_zone = ZONE_PHRASE;
        self.query.clear();
        self.selected = None;
        self.ai_emoji.clear();
        self.status.clear();
        let origin = point(px(0.), px(0.));
        self.phrases_scroll.set_offset(origin);
        self.emoji_scroll.set_offset(origin);
        self.symbols_scroll.set_offset(origin);
        self.colors_scroll.set_offset(origin);
        self.scripts_scroll.set_offset(origin);
        self.search.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.set_placeholder("Phrases", window, cx);
            input.focus(window, cx);
        });
        self.scripts
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn reload(&mut self) {
        self.phrases = self.load_zone(ZONE_PHRASE);
        self.emoji = self.load_zone(ZONE_EMOJI);
        self.symbols = self.load_zone(ZONE_SYMBOL);
        self.colors = self.load_zone(ZONE_COLOR);
    }

    fn load_zone(&self, zone: &str) -> Vec<SnippetItem> {
        let (mode, descending) = self.db.zone_sort(zone);
        sort_items(self.db.list_items(zone), &mode, descending)
    }

    fn zone_items(&self, zone: &str) -> &[SnippetItem] {
        match zone {
            ZONE_EMOJI => &self.emoji,
            ZONE_SYMBOL => &self.symbols,
            ZONE_COLOR => &self.colors,
            _ => &self.phrases,
        }
    }

    fn filtered(&self, zone: &str) -> Vec<(SnippetItem, bool)> {
        let query = if zone == self.active_zone {
            self.query.as_str()
        } else {
            ""
        };
        let items = self.zone_items(zone);
        if query.trim().is_empty() {
            return items.iter().cloned().map(|item| (item, true)).collect();
        }
        let mut matched = Vec::new();
        let mut rest = Vec::new();
        for item in items {
            if matches_search(item, query) {
                matched.push((item.clone(), true));
            } else {
                rest.push((item.clone(), false));
            }
        }
        matched.extend(rest);
        matched
    }

    fn activate_zone(&mut self, zone: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        if self.active_zone != zone {
            self.query.clear();
            self.selected = None;
            self.search.update(cx, |input, cx| {
                input.set_value("", window, cx);
            });
        }
        self.active_zone = zone;
        self.search.update(cx, |input, cx| {
            input.set_placeholder(zone_title(zone), window, cx);
            input.focus(window, cx);
        });
        cx.notify();
    }

    fn cycle_zone(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let index = ZONES
            .iter()
            .position(|zone| *zone == self.active_zone)
            .unwrap_or(0);
        let next = if forward {
            (index + 1) % ZONES.len()
        } else {
            (index + ZONES.len() - 1) % ZONES.len()
        };
        self.activate_zone(ZONES[next], window, cx);
    }

    fn paste_active(&mut self, cx: &mut Context<Self>) {
        let rows = self.filtered(self.active_zone);
        let chosen = self
            .selected
            .and_then(|id| {
                rows.iter()
                    .find(|(item, _)| item.id == id)
                    .map(|(item, _)| item.clone())
            })
            .or_else(|| {
                rows.iter()
                    .find(|(_, matched)| *matched)
                    .map(|(item, _)| item.clone())
            });
        if let Some(item) = chosen {
            self.paste_value(item.value, Some(item.id), cx);
        }
    }

    fn paste_scripts(&mut self, cx: &mut Context<Self>) {
        let text = self.scripts.read(cx).value().to_string();
        if text.is_empty() {
            return;
        }
        self.paste_value(text, None, cx);
    }

    fn paste_value(&mut self, text: String, item_id: Option<i64>, cx: &mut Context<Self>) {
        if text.is_empty() {
            return;
        }
        let previous = clipboard_text(cx);
        let _ = hsk_win::hide_gpui_window(WINDOW_TITLE);
        if let Some(id) = item_id {
            self.db.mark_used(id);
        }
        cx.spawn(async move |_this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(120))
                .await;
            let _ = cx.update(|cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(text));
            });
            send_ctrl_v();
            cx.background_executor()
                .timer(Duration::from_millis(180))
                .await;
            let _ = cx.update(|cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(previous));
            });
        })
        .detach();
    }

    fn add_filter_phrase(&mut self, cx: &mut Context<Self>) {
        let text = self.query.trim().to_string();
        if text.is_empty() || self.db.has_value(ZONE_PHRASE, &text, None) {
            return;
        }
        self.db.add_item(ZONE_PHRASE, &text, "");
        self.reload();
        cx.notify();
    }

    fn prompt_add(&mut self, zone: &'static str, cx: &mut Context<Self>) {
        let view = cx.entity();
        let dark = self.dark;
        crate::text_result::prompt_text(cx, dark, add_title(zone), "", move |cx, text| {
            let parsed = parse_bulk(&text, zone);
            let Some((value, hint)) = parsed.into_iter().next() else {
                return;
            };
            let _ = view.update(cx, |this, cx| {
                this.db.add_item(zone, &value, &hint);
                this.reload();
                cx.notify();
            });
        });
    }

    fn prompt_add_many(&mut self, zone: &'static str, cx: &mut Context<Self>) {
        let view = cx.entity();
        let dark = self.dark;
        crate::text_result::prompt_text(
            cx,
            dark,
            &format!("Add many {}", zone_title(zone).to_lowercase()),
            "",
            move |cx, text| {
                let items = parse_bulk(&text, zone);
                let _ = view.update(cx, |this, cx| {
                    for (value, hint) in items {
                        this.db.add_item(zone, &value, &hint);
                    }
                    this.reload();
                    cx.notify();
                });
            },
        );
    }

    fn find_item(&self, id: i64) -> Option<SnippetItem> {
        ZONES.iter().find_map(|zone| {
            self.zone_items(zone)
                .iter()
                .find(|item| item.id == id)
                .cloned()
        })
    }

    fn edit_item(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(item) = self.find_item(id) else {
            return;
        };
        let view = cx.entity();
        let dark = self.dark;
        let initial = if item.hint.is_empty() {
            item.value.clone()
        } else {
            format!("{} | {}", item.value, item.hint)
        };
        let zone = item.zone.clone();
        crate::text_result::prompt_text(cx, dark, "Edit item", &initial, move |cx, text| {
            let parsed = parse_bulk(&text, &zone);
            let Some((value, hint)) = parsed.into_iter().next() else {
                return;
            };
            let _ = view.update(cx, |this, cx| {
                this.db.update_item(id, &zone, &value, &hint);
                this.reload();
                cx.notify();
            });
        });
    }

    fn edit_all(&mut self, zone: &'static str, cx: &mut Context<Self>) {
        let initial = serialize_items(self.zone_items(zone));
        let view = cx.entity();
        let dark = self.dark;
        crate::text_result::prompt_text(
            cx,
            dark,
            &format!("Edit {}", zone_title(zone).to_lowercase()),
            &initial,
            move |cx, text| {
                let items = parse_bulk(&text, zone);
                let _ = view.update(cx, |this, cx| {
                    this.db.replace_zone(zone, &items);
                    this.reload();
                    cx.notify();
                });
            },
        );
    }

    fn confirm_delete(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(item) = self.find_item(id) else {
            return;
        };
        let view = cx.entity();
        let dark = self.dark;
        crate::dialog_parts::open_question(
            cx,
            dark,
            "Confirm Delete",
            &format!("Delete '{}'?", item.value),
            crate::dialog_parts::YES_NO,
            move |cx, yes| {
                if !yes {
                    return;
                }
                let _ = view.update(cx, |this, cx| {
                    this.db.delete_item(id);
                    if this.selected == Some(id) {
                        this.selected = None;
                    }
                    this.reload();
                    cx.notify();
                });
            },
        );
    }

    fn sort_zone(&mut self, zone: &str, mode: &str, cx: &mut Context<Self>) {
        let (current_mode, current_descending) = self.db.zone_sort(zone);
        let next_desc = current_mode == mode && !current_descending;
        self.db.set_zone_sort(zone, mode, next_desc);
        self.reload();
        cx.notify();
    }

    fn pick_emoji(&mut self, cx: &mut Context<Self>) {
        let query = self.query.trim().to_string();
        if query.is_empty() {
            return;
        }
        let root = self.project_root.clone();
        self.status = "Picking emoji…".into();
        cx.notify();
        let (cancel, toast) = crate::toast::begin_http(cx, "Picking emoji…");
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    let result = {
                        let conn = crate::ai::connection(&root, false)?;
                        let prompt = crate::ai::build_prompt(
                            &root,
                            "snippets_emoji_suggest",
                            &[("QUERY", &query)],
                        )?;
                        crate::ai::chat(&conn, &prompt, &[], None, None)
                    };
                    crate::job_cancel::clear();
                    result
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if crate::toast::finish_http(cx, toast, &cancel) {
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                match result {
                    Ok(text) => {
                        this.ai_emoji = parse_emoji_response(&text);
                        this.status = if this.ai_emoji.is_empty() {
                            "AI returned no emoji".into()
                        } else {
                            String::new()
                        };
                    }
                    Err(err) => this.status = err.to_string(),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn render_titlebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let view = cx.entity();
        let (mode, descending) = self.shared_sort();
        let content_w = (f32::from(window.viewport_size().width)
            - crate::caption_chrome::TITLEBAR_CONTROLS_W)
            .max(200.);
        crate::caption_chrome::caption_title_bar()
            .h(px(crate::caption_chrome::CAPTION_ROW_PX))
            .bg(p.titlebar_bg)
            .border_color(gpui_kit::transparent_black())
            .child(
                h_flex()
                    .id("qp-caption")
                    .h_full()
                    .w(px(content_w))
                    .min_w_0()
                    .pr_1()
                    .gap_2()
                    .items_center()
                    .overflow_hidden()
                    .child(crate::caption_chrome::caption_icon_button(
                        self.caption_icon.clone(),
                        p.text,
                        WINDOW_TITLE,
                        window,
                    ))
                    .child(crate::caption_chrome::caption_title(
                        "Quick paste - Harrix Swiss Knife",
                        p.text,
                    ))
                    .child(self.caption_tab("Snippets", 0, cx))
                    .child(self.caption_tab("Scripts", 1, cx))
                    .child(div().flex_1())
                    .child(
                        div()
                            .flex_shrink_0()
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(
                                Button::new("qp-menu")
                                    .ghost()
                                    .icon(LucideIcon::Menu)
                                    .tooltip("Menu")
                                    .text_color(p.text)
                                    .dropdown_menu(move |menu, _, cx| {
                                        crate::app_menu::set_menu_dark(
                                            Theme::global(cx).is_dark(),
                                        );
                                        let menu = menu
                                            .item(menu_action(
                                                "Add phrase",
                                                view.clone(),
                                                |this, cx| {
                                                    this.prompt_add(ZONE_PHRASE, cx);
                                                },
                                            ))
                                            .item(menu_action(
                                                "Add emoji",
                                                view.clone(),
                                                |this, cx| {
                                                    this.prompt_add(ZONE_EMOJI, cx);
                                                },
                                            ))
                                            .item(menu_action(
                                                "Add symbol",
                                                view.clone(),
                                                |this, cx| {
                                                    this.prompt_add(ZONE_SYMBOL, cx);
                                                },
                                            ))
                                            .item(menu_action(
                                                "Add color",
                                                view.clone(),
                                                |this, cx| {
                                                    this.prompt_add(ZONE_COLOR, cx);
                                                },
                                            ))
                                            .separator()
                                            .item(sort_item(
                                                "Sort by last used",
                                                "used",
                                                mode.as_deref(),
                                                descending,
                                                view.clone(),
                                            ))
                                            .item(sort_item(
                                                "Sort by date added",
                                                "added",
                                                mode.as_deref(),
                                                descending,
                                                view.clone(),
                                            ))
                                            .item(sort_item(
                                                "Sort alphabetically",
                                                "alpha",
                                                mode.as_deref(),
                                                descending,
                                                view.clone(),
                                            ))
                                            .separator()
                                            .item(
                                                PopupMenuItem::new("Keyboard shortcuts")
                                                    .icon(crate::app_menu::menu_icon(
                                                        LucideIcon::Keyboard,
                                                    ))
                                                    .on_click({
                                                        let view = view.clone();
                                                        move |_, _, cx| {
                                                            let dark = view.read(cx).dark;
                                                            crate::text_result::show_text(
                                                                cx,
                                                                dark,
                                                                "Quick paste — Keyboard shortcuts",
                                                                "Esc — Hide Quick paste\nEnter — Paste the highlighted item\n↑ / ↓ — Move highlight\nTab / Shift+Tab — Cycle zones\nF1 — Show this help",
                                                            );
                                                        }
                                                    }),
                                            );
                                        menu
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(
                                Button::new("qp-theme")
                                    .ghost()
                                    .icon(if self.dark {
                                        LucideIcon::Sun
                                    } else {
                                        LucideIcon::Moon
                                    })
                                    .tooltip(if self.dark {
                                        "Switch to light theme"
                                    } else {
                                        "Switch to dark theme"
                                    })
                                    .text_color(p.text)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        crate::caption_chrome::toggle_cached_theme(
                                            &mut this.dark,
                                            cx,
                                        );
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
    }

    fn caption_tab(
        &self,
        label: &'static str,
        page: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.palette();
        let selected = self.page == page;
        div()
            .id(SharedString::from(format!("qp-caption-tab-{page}")))
            .h(px(crate::caption_chrome::CAPTION_COMPACT_PX))
            .px_2()
            .flex()
            .items_center()
            .text_sm()
            .text_color(if selected { p.text } else { p.text_secondary })
            .border_b_2()
            .border_color(if selected {
                p.accent
            } else {
                hexa(0x00_00_00, 0.0)
            })
            .cursor_pointer()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                // TitleBar starts a window move unless the press prevents the default.
                cx.stop_propagation();
                window.prevent_default();
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.page = page;
                if this.page == 1 {
                    this.scripts.update(cx, |input, cx| input.focus(window, cx));
                } else {
                    this.search.update(cx, |input, cx| input.focus(window, cx));
                }
                cx.notify();
            }))
            .child(label)
    }

    fn shared_sort(&self) -> (Option<String>, bool) {
        let first = self.db.zone_sort(ZONES[0]);
        if ZONES.iter().all(|zone| self.db.zone_sort(zone) == first) {
            (Some(first.0), first.1)
        } else {
            (None, false)
        }
    }

    fn render_snippets(&mut self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        v_flex()
            .size_full()
            .gap_2()
            .px_4()
            .pt_2()
            .pb_4()
            .child(div().w_full().h(px(SEARCH_FIELD_H)).flex_shrink_0().child(
                crate::field_chrome::wrap_fill_tip(
                    &self.search,
                    window,
                    cx,
                    Input::new(&self.search).prefix(crate::field_chrome::search_prefix(cx)),
                    None,
                    "Clear",
                ),
            ))
            .when(!self.status.is_empty(), |el| {
                el.child(
                    div()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child(self.status.clone()),
                )
            })
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .overflow_hidden()
                    .gap_2()
                    .child(self.render_phrase_panel(window, cx))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .min_h_0()
                            .gap_2()
                            .child(
                                v_flex()
                                    .flex_grow(4.)
                                    .flex_basis(px(0.))
                                    .min_h_0()
                                    .child(self.render_icon_zone(ZONE_EMOJI, window, cx)),
                            )
                            .child(
                                v_flex()
                                    .flex_grow(1.)
                                    .flex_basis(px(0.))
                                    .min_h_0()
                                    .child(self.render_icon_zone(ZONE_SYMBOL, window, cx)),
                            ),
                    )
                    .child(self.render_color_panel(window, cx)),
            )
    }

    fn render_phrase_panel(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let rows = self.filtered(ZONE_PHRASE);
        let show_add = self.active_zone == ZONE_PHRASE
            && !self.query.trim().is_empty()
            && !self.db.has_value(ZONE_PHRASE, &self.query, None);
        // GPUI clips a nowrap row to the pane unless the list has an explicit width.
        let list_w = phrase_list_width(&rows, window);
        let mut list = v_flex()
            .w(px(list_w))
            .min_w_full()
            .flex_shrink_0()
            .items_start();
        for (item, matched) in rows {
            let selected = self.selected == Some(item.id);
            let value = item.value.clone();
            let id = item.id;
            let (emoji, label) = split_leading_emoji(&item.value);
            list = list.child(
                h_flex()
                    .id(SharedString::from(format!("phrase-{}", item.id)))
                    .w_full()
                    .h(px(PHRASE_ROW_H))
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .px_2()
                    .py_0()
                    .rounded_md()
                    .font_family(crate::fonts::MONO_FONT_FAMILY)
                    .text_sm()
                    .whitespace_nowrap()
                    .text_color(if matched { p.text } else { p.text_secondary })
                    .bg(if selected {
                        p.selection
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .cursor_pointer()
                    .hover(|style| style.bg(p.hover))
                    .when(!matched, |el| el.opacity(0.45))
                    .when(!item.hint.is_empty(), |el| {
                        el.tooltip(crate::tooltip::hover(item.hint.clone()))
                    })
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, _, window, cx| {
                            this.selected = Some(id);
                            this.activate_zone(ZONE_PHRASE, window, cx);
                        }),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected = Some(id);
                        this.active_zone = ZONE_PHRASE;
                        this.paste_value(value.clone(), Some(id), cx);
                    }))
                    .context_menu({
                        let view = cx.entity();
                        move |menu, _, menu_cx| {
                            zone_context_menu(menu, view.clone(), ZONE_PHRASE, Some(id), menu_cx)
                        }
                    })
                    .when(!emoji.is_empty(), |el| {
                        el.child(
                            div()
                                .w(px(20.))
                                .h(px(20.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_shrink_0()
                                .font_family("Segoe UI Emoji")
                                .text_size(px(16.))
                                .child(emoji),
                        )
                    })
                    .child(div().flex_shrink_0().whitespace_nowrap().child(label)),
            );
        }
        zone_shell()
            .id("qp-zone-phrases")
            .context_menu({
                let view = cx.entity();
                move |menu, _, menu_cx| {
                    zone_context_menu(menu, view.clone(), ZONE_PHRASE, None, menu_cx)
                }
            })
            .child(
                div()
                    .id("zone-phrases")
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.activate_zone(ZONE_PHRASE, window, cx)
                    }))
                    .child("Phrases"),
            )
            .when(show_add, |el| {
                el.child(
                    Button::new("add-filter-phrase")
                        .icon(LucideIcon::Plus)
                        .label(self.query.trim().to_string())
                        .tooltip(format!("Add phrase: {}", self.query.trim()))
                        .on_click(cx.listener(|this, _, _, cx| this.add_filter_phrase(cx))),
                )
            })
            .child(
                div()
                    .h(px(snapped_phrase_scroll_h(window)))
                    .w_full()
                    .flex_shrink_0()
                    .overflow_hidden()
                    .child(phrase_scroll(&self.phrases_scroll, list)),
            )
    }

    fn render_icon_zone(
        &self,
        zone: &'static str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.palette();
        let rows = self.filtered(zone);
        let mut grid = h_flex()
            .id(SharedString::from(format!("grid-{zone}")))
            .flex_wrap()
            .items_start()
            .content_start()
            .gap(px(ICON_GAP_PX));
        for (item, matched) in rows {
            let selected = self.selected == Some(item.id);
            let value = item.value.clone();
            let id = item.id;
            grid = grid.child(
                div()
                    .id(SharedString::from(format!("{zone}-{}", item.id)))
                    .w(px(ICON_TILE_PX))
                    .h(px(ICON_TILE_PX))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .bg(if selected {
                        p.selection
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .font_family("Segoe UI Emoji")
                    .text_size(px(ICON_GLYPH_PX))
                    .text_color(p.text)
                    .cursor_pointer()
                    .hover(|style| style.bg(p.hover))
                    .when(!matched, |el| el.opacity(0.45))
                    .tooltip(crate::tooltip::hover(if zone == ZONE_SYMBOL {
                        let hint = item.hint.trim_matches(['[', ']']).to_string();
                        if hint.is_empty() {
                            item.value.clone()
                        } else {
                            hint
                        }
                    } else {
                        item.value.clone()
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, _, window, cx| {
                            this.selected = Some(id);
                            this.activate_zone(zone, window, cx);
                        }),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected = Some(id);
                        this.active_zone = zone;
                        this.paste_value(value.clone(), Some(id), cx);
                    }))
                    .context_menu({
                        let view = cx.entity();
                        move |menu, _, menu_cx| {
                            zone_context_menu(menu, view.clone(), zone, Some(id), menu_cx)
                        }
                    })
                    .child(item.value.clone()),
            );
        }
        let show_pick =
            zone == ZONE_EMOJI && !self.query.trim().is_empty() && self.ai_emoji.is_empty();
        let mut panel = zone_shell()
            .id(SharedString::from(format!("qp-zone-{zone}")))
            .context_menu({
                let view = cx.entity();
                move |menu, _, menu_cx| zone_context_menu(menu, view.clone(), zone, None, menu_cx)
            })
            .child(
                h_flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .id(SharedString::from(format!("zone-{zone}")))
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.activate_zone(zone, window, cx)
                            }))
                            .child(zone_title(zone)),
                    )
                    .when(show_pick, |el| {
                        el.child(
                            Button::new("pick-emoji")
                                .ghost()
                                .icon(LucideIcon::Sparkles)
                                .tooltip("Pick emoji by name")
                                .on_click(cx.listener(|this, _, _, cx| this.pick_emoji(cx))),
                        )
                    }),
            );
        if zone == ZONE_EMOJI && !self.ai_emoji.is_empty() {
            let mut chips = h_flex().flex_wrap().gap_1().items_center();
            for (index, emoji) in self.ai_emoji.iter().enumerate() {
                let emoji_add = emoji.clone();
                let emoji_paste = emoji.clone();
                let can_add = !self.db.has_value(ZONE_EMOJI, emoji, None);
                chips = chips.child(
                    h_flex()
                        .gap_1()
                        .items_center()
                        .child(
                            Button::new(SharedString::from(format!("ai-emoji-{index}")))
                                .label(emoji.clone())
                                .tooltip(emoji.clone())
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.paste_value(emoji_paste.clone(), None, cx);
                                })),
                        )
                        .when(can_add, |el| {
                            el.child(
                                Button::new(SharedString::from(format!("ai-add-{index}")))
                                    .ghost()
                                    .icon(LucideIcon::Plus)
                                    .tooltip("Add to emoji list")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.db.add_item(ZONE_EMOJI, &emoji_add, "");
                                        this.reload();
                                        cx.notify();
                                    })),
                            )
                        }),
                );
            }
            chips = chips.child(
                Button::new("ai-close")
                    .ghost()
                    .icon(LucideIcon::X)
                    .tooltip("Close suggestions")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.ai_emoji.clear();
                        cx.notify();
                    })),
            );
            panel = panel.child(chips);
        }
        let (scroll_id, scroll) = if zone == ZONE_SYMBOL {
            ("qp-symbols", &self.symbols_scroll)
        } else {
            ("qp-emoji", &self.emoji_scroll)
        };
        let scroll_pane = crate::scroll_pane::vertical(scroll_id, scroll, grid);
        if zone == ZONE_EMOJI {
            // Keep the emoji viewport on a whole tile row so the last icons are not sliced.
            panel.child(
                div()
                    .h(px(snapped_emoji_scroll_h(window)))
                    .w_full()
                    .flex_shrink_0()
                    .overflow_hidden()
                    .child(scroll_pane),
            )
        } else {
            panel.child(scroll_pane)
        }
    }

    fn render_color_panel(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let rows = self.filtered(ZONE_COLOR);
        let mut list = v_flex();
        for (item, matched) in rows {
            let selected = self.selected == Some(item.id);
            let value = item.value.clone();
            let id = item.id;
            let chip = parse_hex_color(&item.value).unwrap_or(0xFF_FF_FF);
            list = list.child(
                h_flex()
                    .id(SharedString::from(format!("color-{}", item.id)))
                    .w_full()
                    .h(px(COLOR_ROW_H))
                    .flex_shrink_0()
                    .gap_2()
                    .items_center()
                    .px_2()
                    .py_0()
                    .rounded_md()
                    .bg(if selected {
                        p.selection
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .cursor_pointer()
                    .hover(|style| style.bg(p.hover))
                    .when(!matched, |el| el.opacity(0.45))
                    .tooltip(crate::tooltip::hover(if item.hint.is_empty() {
                        item.value.clone()
                    } else {
                        item.hint.clone()
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, _, window, cx| {
                            this.selected = Some(id);
                            this.activate_zone(ZONE_COLOR, window, cx);
                        }),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected = Some(id);
                        this.active_zone = ZONE_COLOR;
                        this.paste_value(value.clone(), Some(id), cx);
                    }))
                    .context_menu({
                        let view = cx.entity();
                        move |menu, _, menu_cx| {
                            zone_context_menu(menu, view.clone(), ZONE_COLOR, Some(id), menu_cx)
                        }
                    })
                    .child(
                        div()
                            .px_2()
                            .py(px(2.))
                            .rounded(px(6.))
                            .border_1()
                            .border_color(hexa(chip.saturating_sub(0x20_20_20), 1.0))
                            .bg(hexa(chip, 1.0))
                            .font_family(crate::fonts::MONO_FONT_FAMILY)
                            .text_xs()
                            .text_color(if chip_is_light(chip) {
                                hexa(0x12_2A_3A, 1.0)
                            } else {
                                hexa(0xFF_FF_FF, 1.0)
                            })
                            .child(item.value.clone()),
                    )
                    .when(!item.hint.is_empty(), |el| {
                        el.child(
                            div()
                                .font_family(crate::fonts::MONO_FONT_FAMILY)
                                .text_xs()
                                .text_color(p.text)
                                .child(format!(": {}", item.hint)),
                        )
                    }),
            );
        }
        zone_shell()
            .id("qp-zone-colors")
            .context_menu({
                let view = cx.entity();
                move |menu, _, menu_cx| {
                    zone_context_menu(menu, view.clone(), ZONE_COLOR, None, menu_cx)
                }
            })
            .child(
                div()
                    .id("zone-colors")
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .cursor_pointer()
                    .on_click(
                        cx.listener(|this, _, window, cx| {
                            this.activate_zone(ZONE_COLOR, window, cx)
                        }),
                    )
                    .child("Colors"),
            )
            .child(
                div()
                    .h(px(snapped_color_scroll_h(window)))
                    .w_full()
                    .flex_shrink_0()
                    .overflow_hidden()
                    .child(crate::scroll_pane::vertical(
                        "qp-colors",
                        &self.colors_scroll,
                        list,
                    )),
            )
    }

    fn render_scripts(&mut self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .gap_2()
            .px_4()
            .pt_2()
            .pb_4()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().flex_1().child(crate::field_chrome::wrap_fill(
                        &self.scripts,
                        window,
                        cx,
                        Input::new(&self.scripts),
                    )))
                    .child(
                        div()
                            .id("scripts-add")
                            .h(px(32.))
                            .px_3()
                            .flex()
                            .items_center()
                            .rounded_md()
                            .bg(hexa(0x3A_78_BC, 1.0))
                            .text_sm()
                            .text_color(hexa(0xFF_FF_FF, 1.0))
                            .cursor_pointer()
                            .hover(|style| style.bg(crate::field_chrome::primary_button_hover()))
                            .on_click(cx.listener(|this, _, _, cx| this.paste_scripts(cx)))
                            .child("Add"),
                    ),
            )
            .child(crate::scroll_pane::vertical(
                "qp-scripts",
                &self.scripts_scroll,
                v_flex()
                    .gap_2()
                    .child(self.glyph_section("Superscript", SUPERSCRIPT, cx))
                    .child(self.glyph_section("Subscript", SUBSCRIPT, cx)),
            ))
    }

    fn glyph_section(
        &self,
        title: &'static str,
        glyphs: &'static [(&'static str, &'static str)],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.palette();
        let mut flow = h_flex().flex_wrap().gap_1();
        for (index, (glyph, base)) in glyphs.iter().enumerate() {
            let glyph = (*glyph).to_string();
            let insert = glyph.clone();
            let label = (*base).to_string();
            flow = flow.child(
                div()
                    .id(SharedString::from(format!("{title}-{index}-{base}")))
                    .min_w(px(28.))
                    .h(px(32.))
                    .px_2()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .cursor_pointer()
                    .hover(|style| style.bg(p.hover))
                    .tooltip(crate::tooltip::hover(format!("{title} {label}")))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let current = this.scripts.read(cx).value().to_string();
                        this.scripts.update(cx, |input, cx| {
                            input.set_value(format!("{current}{insert}"), window, cx);
                        });
                    }))
                    .child(
                        div()
                            .font_family("Segoe UI")
                            .text_size(px(SCRIPT_GLYPH_PX))
                            .text_color(p.text)
                            .child(glyph),
                    ),
            );
        }
        v_flex()
            .gap_1()
            .child(div().text_sm().text_color(p.text_secondary).child(title))
            .child(flow)
    }

    fn move_selection(&mut self, delta: i32, cx: &mut Context<Self>) {
        let rows: Vec<SnippetItem> = self
            .filtered(self.active_zone)
            .into_iter()
            .filter(|(_, matched)| *matched)
            .map(|(item, _)| item)
            .collect();
        if rows.is_empty() {
            return;
        }
        let current = self
            .selected
            .and_then(|id| rows.iter().position(|item| item.id == id))
            .unwrap_or(if delta > 0 { usize::MAX } else { 0 });
        let next = if current == usize::MAX {
            0
        } else {
            let raw = current as i32 + delta;
            raw.clamp(0, rows.len() as i32 - 1) as usize
        };
        self.selected = Some(rows[next].id);
        cx.notify();
    }

    fn show_selected_in_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected else {
            return;
        };
        let Some(item) = self.find_item(id) else {
            return;
        };
        // Python writes the highlighted value into the search field without refiltering.
        self.syncing_search = true;
        self.search.update(cx, |input, cx| {
            input.set_value(item.value, window, cx);
            input.select_all(window, cx);
        });
        self.syncing_search = false;
    }
}

impl Render for QuickPasteView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl QuickPasteView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        let p = self.palette();
        let page = if self.page == 1 {
            self.render_scripts(window, cx).into_any_element()
        } else {
            self.render_snippets(window, cx).into_any_element()
        };
        v_flex()
            .id("quick-paste-root")
            .size_full()
            .bg(crate::caption_chrome::window_fill(self.dark, p.window_bg))
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if this.page != 0 {
                    return;
                }
                let key = event.keystroke.key.as_str();
                match key {
                    "up" => {
                        this.move_selection(-1, cx);
                        this.show_selected_in_search(window, cx);
                        cx.stop_propagation();
                    }
                    "down" => {
                        this.move_selection(1, cx);
                        this.show_selected_in_search(window, cx);
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                let key = event.keystroke.key.as_str();
                match key {
                    "escape" => {
                        let _ = hsk_win::hide_gpui_window(WINDOW_TITLE);
                    }
                    "f1" => {
                        crate::text_result::show_text(
                            cx,
                            this.dark,
                            "Quick paste — Keyboard shortcuts",
                            "Esc — Hide Quick paste\nEnter — Paste the highlighted item\n↑ / ↓ — Move highlight\nTab / Shift+Tab — Cycle zones\nF1 — Show this help",
                        );
                    }
                    _ => {}
                }
            }))
            .child(self.render_titlebar(window, cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .child(page),
            )
            .child(div().h(px(FOOTER_H)).w_full().flex_shrink_0())
    }
}

pub fn open_quick_paste_window(
    dark: bool,
    icon_path: PathBuf,
    project_root: PathBuf,
    cx: &mut App,
) -> Task<anyhow::Result<(AnyWindowHandle, Entity<QuickPasteView>)>> {
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(WindowBounds::Windowed(Bounds::centered(
        None,
        size(px(1280.), px(760.)),
        cx,
    )));
    options.window_background = WindowBackgroundAppearance::MicaBackdrop;
    options.window_min_size = Some(size(px(1100.), px(640.)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        if icon_path.is_file() {
            let _ = hsk_win::apply_window_icons(Some(icon_path.as_path()));
        }
        let caption_icon = crate::caption_chrome::caption_icon_path(&icon_path);
        cx.new(|cx| QuickPasteView::new(caption_icon, project_root, dark, window, cx))
    });
    cx.spawn(async move |_| {
        let (handle, view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        Ok((handle, view))
    })
}

fn zone_shell() -> crate::identity_menu::IdentityDiv {
    v_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .min_h_0()
        .px(px(10.))
        .pt(px(8.))
        .pb_1()
        .gap_2()
}

fn zone_context_menu(
    menu: PopupMenu,
    view: Entity<QuickPasteView>,
    zone: &'static str,
    item_id: Option<i64>,
    cx: &mut App,
) -> PopupMenu {
    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
    let (mode, descending) = view.read(cx).db.zone_sort(zone);
    let has_item = item_id.is_some();
    menu.item(
        PopupMenuItem::new("Add item")
            .icon(crate::app_menu::menu_icon(LucideIcon::Plus))
            .on_click({
                let view = view.clone();
                move |_, _, cx| {
                    let _ = view.update(cx, |this, cx| this.prompt_add(zone, cx));
                }
            }),
    )
    .item(
        PopupMenuItem::new("Add many items")
            .icon(crate::app_menu::menu_icon(LucideIcon::Download))
            .on_click({
                let view = view.clone();
                move |_, _, cx| {
                    let _ = view.update(cx, |this, cx| this.prompt_add_many(zone, cx));
                }
            }),
    )
    .item(
        PopupMenuItem::new("Edit item")
            .icon(crate::app_menu::menu_icon(LucideIcon::Pencil))
            .disabled(!has_item)
            .on_click({
                let view = view.clone();
                move |_, _, cx| {
                    if let Some(id) = item_id {
                        let _ = view.update(cx, |this, cx| this.edit_item(id, cx));
                    }
                }
            }),
    )
    .item(
        PopupMenuItem::new("Edit entire list")
            .icon(crate::app_menu::menu_icon(LucideIcon::NotebookPen))
            .on_click({
                let view = view.clone();
                move |_, _, cx| {
                    let _ = view.update(cx, |this, cx| this.edit_all(zone, cx));
                }
            }),
    )
    .item(
        PopupMenuItem::new("Delete item")
            .icon(crate::app_menu::menu_icon(LucideIcon::Trash))
            .disabled(!has_item)
            .on_click({
                let view = view.clone();
                move |_, _, cx| {
                    if let Some(id) = item_id {
                        let _ = view.update(cx, |this, cx| this.confirm_delete(id, cx));
                    }
                }
            }),
    )
    .separator()
    .item(zone_sort_item(
        "Sort by last used",
        "used",
        &mode,
        descending,
        zone,
        view.clone(),
    ))
    .item(zone_sort_item(
        "Sort by date added",
        "added",
        &mode,
        descending,
        zone,
        view.clone(),
    ))
    .item(zone_sort_item(
        "Sort alphabetically",
        "alpha",
        &mode,
        descending,
        zone,
        view,
    ))
}

fn zone_sort_item(
    label: &'static str,
    mode: &'static str,
    current: &str,
    descending: bool,
    zone: &'static str,
    view: Entity<QuickPasteView>,
) -> PopupMenuItem {
    let checked = current == mode;
    let text = if checked && descending {
        format!("{label} (reversed)")
    } else {
        label.to_string()
    };
    let icon = match mode {
        "used" => LucideIcon::Clock,
        "added" => LucideIcon::Calendar,
        _ => LucideIcon::ArrowDownAZ,
    };
    PopupMenuItem::new(text)
        .icon(crate::app_menu::menu_icon(icon))
        .checked(checked)
        .on_click(move |_, _, cx| {
            let _ = view.update(cx, |this, cx| this.sort_zone(zone, mode, cx));
        })
}

fn menu_action(
    label: &'static str,
    view: Entity<QuickPasteView>,
    run: impl Fn(&mut QuickPasteView, &mut Context<QuickPasteView>) + 'static,
) -> PopupMenuItem {
    let icon = match label {
        "Add phrase" | "Add emoji" | "Add symbol" | "Add color" => LucideIcon::Plus,
        _ => LucideIcon::Menu,
    };
    PopupMenuItem::new(label)
        .icon(crate::app_menu::menu_icon(icon))
        .on_click(move |_, _, cx| {
            let _ = view.update(cx, |this, cx| run(this, cx));
        })
}

fn sort_item(
    label: &'static str,
    mode: &'static str,
    current: Option<&str>,
    descending: bool,
    view: Entity<QuickPasteView>,
) -> PopupMenuItem {
    let checked = current == Some(mode);
    let text = if checked && descending {
        format!("{label} (reversed)")
    } else {
        label.to_string()
    };
    let icon = match mode {
        "used" => LucideIcon::Clock,
        "added" => LucideIcon::Calendar,
        _ => LucideIcon::ArrowDownAZ,
    };
    PopupMenuItem::new(text)
        .icon(crate::app_menu::menu_icon(icon))
        .checked(checked)
        .on_click(move |_, _, cx| {
            let _ = view.update(cx, |this, cx| {
                let (current_mode, current_descending) = this.shared_sort();
                let next_desc = current_mode.as_deref() == Some(mode) && !current_descending;
                for zone in ZONES {
                    this.db.set_zone_sort(zone, mode, next_desc);
                }
                this.reload();
                cx.notify();
            });
        })
}

fn zone_title(zone: &str) -> &'static str {
    match zone {
        ZONE_EMOJI => "Emoji",
        ZONE_SYMBOL => "Symbols",
        ZONE_COLOR => "Colors",
        _ => "Phrases",
    }
}

fn add_title(zone: &str) -> &'static str {
    match zone {
        ZONE_EMOJI => "Add emoji",
        ZONE_SYMBOL => "Add symbol",
        ZONE_COLOR => "Add color",
        _ => "Add phrase",
    }
}

fn chip_is_light(hex: u32) -> bool {
    let r = (hex >> 16) & 0xFF;
    let g = (hex >> 8) & 0xFF;
    let b = hex & 0xFF;
    (r * 299 + g * 587 + b * 114) / 1000 >= 160
}

fn parse_emoji_response(text: &str) -> Vec<String> {
    let cleaned = text.replace("```", " ");
    let mut found = Vec::new();
    let chars: Vec<char> = cleaned.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if is_emoji_char(ch) {
            let start = index;
            index += 1;
            while index < chars.len() && (chars[index] == '\u{FE0F}' || chars[index] == '\u{200D}')
            {
                index += 1;
                if index < chars.len() && is_emoji_char(chars[index]) {
                    index += 1;
                }
            }
            let emoji: String = chars[start..index].iter().collect();
            if !found.iter().any(|item| item == &emoji) {
                found.push(emoji);
            }
            if found.len() >= 8 {
                break;
            }
        } else {
            index += 1;
        }
    }
    found
}

/// Phrase list scrolls on both axes. The horizontal bar sits in a bottom gutter
/// so it does not cover the last visible row.
fn phrase_scroll(scroll: &ScrollHandle, body: impl IntoElement) -> impl IntoElement {
    div()
        .relative()
        .flex_1()
        .h_full()
        .w_full()
        .min_h_0()
        .min_w_0()
        .overflow_hidden()
        .child(
            div()
                .id("qp-phrases")
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom(px(PHRASE_BAR_GUTTER))
                .flex()
                .items_start()
                .pr(px(12.))
                .overflow_scroll()
                .track_scroll(scroll)
                .child(body),
        )
        .child(crate::scroll_pane::bar_both("qp-phrases-bar", scroll))
}

/// Emoji scroll height snapped down to a whole tile row.
///
/// The 4:1 split otherwise leaves a sliced row of icons above Symbols.
fn columns_height(window: &Window) -> f32 {
    f32::from(window.viewport_size().height)
        - crate::caption_chrome::CAPTION_ROW_PX
        - FOOTER_H
        - 8.
        - SEARCH_FIELD_H
        - 8.
        - 16.
}

fn zone_scroll_height(panel: f32) -> f32 {
    // Title and panel insets leave a little more room than the nominal padding.
    (panel - 8. - 20. - 8. + 20.).max(PHRASE_ROW_H)
}

fn snap_rows(available: f32, pitch: f32) -> f32 {
    let rows = (available / pitch).floor().max(1.);
    rows * pitch
}

/// Emoji scroll height snapped down to a whole tile row.
///
/// The 4:1 split otherwise leaves a sliced row of icons above Symbols.
fn snapped_emoji_scroll_h(window: &Window) -> f32 {
    let emoji_panel = (columns_height(window) - 8.).max(0.) * 4. / 5.;
    let scroll = zone_scroll_height(emoji_panel).max(ICON_TILE_PX);
    let pitch = ICON_TILE_PX + ICON_GAP_PX;
    snap_rows(scroll, pitch) - ICON_GAP_PX
}

/// Phrase viewport ends on a whole row, above the horizontal scrollbar.
fn snapped_phrase_scroll_h(window: &Window) -> f32 {
    let scroll = zone_scroll_height(columns_height(window));
    snap_rows((scroll - PHRASE_BAR_GUTTER).max(PHRASE_ROW_H), PHRASE_ROW_H) + PHRASE_BAR_GUTTER
}

/// Color viewport ends on a whole 26 px row so the last chip is not sliced.
fn snapped_color_scroll_h(window: &Window) -> f32 {
    snap_rows(zone_scroll_height(columns_height(window)), COLOR_ROW_H)
}

fn phrase_list_width(rows: &[(SnippetItem, bool)], window: &Window) -> f32 {
    let font_size = window.rem_size() * 0.875;
    let run_font = font(crate::fonts::MONO_FONT_FAMILY);
    let mut max_w = 0.0_f32;
    for (item, _) in rows {
        let (emoji, label) = split_leading_emoji(&item.value);
        let run = TextRun {
            len: label.len(),
            font: run_font.clone(),
            color: black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line =
            window
                .text_system()
                .shape_line(SharedString::from(label), font_size, &[run], None);
        let mut width = 16. + f32::from(line.width);
        if !emoji.is_empty() {
            width += 24.;
        }
        max_w = max_w.max(width);
    }
    max_w + 8.
}

fn split_leading_emoji(text: &str) -> (String, String) {
    let raw = text.trim();
    if raw.is_empty() {
        return (String::new(), text.to_string());
    }
    let (first, rest) = raw.split_once(' ').unwrap_or((raw, ""));
    if is_emoji_token(first) {
        (first.to_string(), rest.to_string())
    } else {
        (String::new(), text.to_string())
    }
}

fn is_emoji_token(token: &str) -> bool {
    let mut has_symbol = false;
    for ch in token.chars() {
        if is_emoji_char(ch) {
            has_symbol = true;
            continue;
        }
        return false;
    }
    has_symbol
}

fn is_emoji_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{200D}'
            | '\u{20E3}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{2190}'..='\u{21FF}'
            | '\u{2300}'..='\u{23FF}'
            | '\u{25A0}'..='\u{25FF}'
            | '\u{2600}'..='\u{27BF}'
            | '\u{2B00}'..='\u{2BFF}'
            | '\u{1F000}'..='\u{1FAFF}'
    )
}

fn clipboard_text(cx: &App) -> String {
    let Some(item) = cx.read_from_clipboard() else {
        return String::new();
    };
    for entry in item.entries() {
        if let ClipboardEntry::String(text) = entry {
            return text.text().to_string();
        }
    }
    String::new()
}

fn send_ctrl_v() {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VIRTUAL_KEY,
            VK_CONTROL,
        };
        let key = |vk: VIRTUAL_KEY, up: bool| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: if up {
                        KEYEVENTF_KEYUP
                    } else {
                        Default::default()
                    },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        let inputs = [
            key(VK_CONTROL, false),
            key(VIRTUAL_KEY(0x56), false),
            key(VIRTUAL_KEY(0x56), true),
            key(VK_CONTROL, true),
        ];
        unsafe {
            let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
        }
    }
}
