//! GPUI Commands window: search + grouped action list.

use std::sync::{Arc, Mutex};

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::catalog::{Catalog, CatalogItem};
use crate::ipc::WorkerClient;

fn selection_bg() -> Rgba {
    rgb(0xeaf1f8)
}
fn brand() -> Rgba {
    rgb(0x3a78bc)
}
fn surface() -> Rgba {
    rgb(0xffffff)
}
fn muted() -> Rgba {
    rgb(0x5c6370)
}
fn hairline() -> Rgba {
    rgb(0xf0f0f0)
}
fn text_color() -> Rgba {
    rgb(0x1a1a1a)
}

pub struct CommandsView {
    catalog: Catalog,
    query: String,
    selected: usize,
    worker: Arc<Mutex<WorkerClient>>,
    status: String,
}

impl CommandsView {
    pub fn new(catalog: Catalog, worker: Arc<Mutex<WorkerClient>>) -> Self {
        Self {
            catalog,
            query: String::new(),
            selected: 0,
            worker,
            status: String::new(),
        }
    }

    fn visible_items(&self) -> Vec<&CatalogItem> {
        self.catalog.filtered(&self.query)
    }

    fn run_selected(&mut self, cx: &mut Context<Self>) {
        let items = self.visible_items();
        let Some(item) = items.get(self.selected) else {
            self.status = "No action selected".into();
            cx.notify();
            return;
        };
        let id = item.id.clone();
        let title = item.title.clone();
        match self.worker.lock() {
            Ok(mut client) => match client.run_action(&id) {
                Ok(()) => self.status = format!("Ran {title}"),
                Err(err) => self.status = format!("Error: {err}"),
            },
            Err(_) => self.status = "Worker lock poisoned".into(),
        }
        cx.notify();
    }

    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let len = self.visible_items().len();
        if len == 0 {
            self.selected = 0;
            cx.notify();
            return;
        }
        let cur = self.selected as isize;
        self.selected = (cur + delta).rem_euclid(len as isize) as usize;
        cx.notify();
    }
}

impl Render for CommandsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let item_count = self.visible_items().len();
        if self.selected >= item_count && item_count > 0 {
            self.selected = item_count - 1;
        }
        let selected = self.selected;
        let items: Vec<CatalogItem> = self.visible_items().into_iter().cloned().collect();

        let mut list = div()
            .id("commands-list")
            .flex()
            .flex_col()
            .gap_1()
            .flex_1()
            .overflow_y_scroll()
            .p_2();

        let mut last_group = String::from("\0");
        for (index, item) in items.iter().enumerate() {
            let group = if item.group.is_empty() {
                "Commands"
            } else {
                item.group.as_str()
            };
            if group != last_group {
                list = list.child(
                    div()
                        .pt_2()
                        .pb_1()
                        .px_2()
                        .text_xs()
                        .text_color(muted())
                        .child(group.to_string()),
                );
                last_group = group.to_string();
            }

            let is_selected = index == selected;
            let id = item.id.clone();
            let title = item.title.clone();
            let worker = Arc::clone(&self.worker);
            list = list.child(
                div()
                    .id(SharedString::from(format!("cmd-{index}")))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .cursor_pointer()
                    .when(is_selected, |el| {
                        el.bg(selection_bg()).border_1().border_color(brand())
                    })
                    .when(!is_selected, |el| el.hover(|el| el.bg(rgb(0xf3f7fb))))
                    .on_click(cx.listener(move |this, _event, _window, cx| {
                        this.selected = index;
                        match worker.lock() {
                            Ok(mut client) => {
                                if let Err(err) = client.run_action(&id) {
                                    this.status = format!("Error: {err}");
                                } else {
                                    this.status = format!("Ran {title}");
                                }
                            }
                            Err(_) => this.status = "Worker lock poisoned".into(),
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(text_color())
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(format!(
                                        "{} {}",
                                        if item.icon.is_empty() {
                                            "•"
                                        } else {
                                            item.icon.as_str()
                                        },
                                        item.title
                                    )),
                            )
                            .when(!item.description.is_empty(), |el| {
                                el.child(
                                    div()
                                        .text_xs()
                                        .text_color(muted())
                                        .child(item.description.clone()),
                                )
                            }),
                    ),
            );
        }

        if items.is_empty() {
            list = list.child(
                div()
                    .p_4()
                    .text_sm()
                    .text_color(muted())
                    .child("No matching commands"),
            );
        }

        let query_label = if self.query.is_empty() {
            "Type to search…".to_string()
        } else {
            format!("🔍 {}", self.query)
        };
        let status_label = if self.status.is_empty() {
            "Enter to run · Esc clears search · Tray keeps the app alive".to_string()
        } else {
            self.status.clone()
        };

        div()
            .id("commands-root")
            .size_full()
            .flex()
            .flex_col()
            .bg(surface())
            .text_color(text_color())
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                let key = event.keystroke.key.as_str();
                if key == "backspace" {
                    this.query.pop();
                    this.selected = 0;
                    cx.notify();
                    return;
                }
                if key == "escape" {
                    this.query.clear();
                    this.selected = 0;
                    cx.notify();
                    return;
                }
                if key == "enter" {
                    this.run_selected(cx);
                    return;
                }
                if key == "up" {
                    this.move_selection(-1, cx);
                    return;
                }
                if key == "down" {
                    this.move_selection(1, cx);
                    return;
                }
                if let Some(ch) = event.keystroke.key_char.as_deref() {
                    if !ch.is_empty()
                        && !event.keystroke.modifiers.control
                        && !event.keystroke.modifiers.alt
                    {
                        this.query.push_str(ch);
                        this.selected = 0;
                        cx.notify();
                    }
                }
            }))
            .child(
                div()
                    .px_4()
                    .py_3()
                    .border_b_1()
                    .border_color(hairline())
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Commands"),
                    )
                    .child(
                        div()
                            .mt_2()
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .border_1()
                            .border_color(rgb(0xdbdbdb))
                            .bg(rgb(0xfafafa))
                            .child(if self.query.is_empty() {
                                div().text_color(muted()).child(query_label)
                            } else {
                                div().child(query_label)
                            }),
                    ),
            )
            .child(list)
            .child(
                div()
                    .px_4()
                    .py_2()
                    .border_t_1()
                    .border_color(hairline())
                    .text_xs()
                    .text_color(muted())
                    .child(status_label),
            )
    }
}

pub fn open_commands_window(
    catalog: Catalog,
    worker: Arc<Mutex<WorkerClient>>,
    cx: &mut App,
) -> Task<anyhow::Result<WindowHandle<CommandsView>>> {
    let bounds = Bounds::centered(None, size(px(720.), px(560.)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Harrix Swiss Knife — Commands".into()),
                ..Default::default()
            }),
            window_min_size: Some(size(px(480.), px(360.))),
            ..Default::default()
        },
        move |_, cx| cx.new(|_| CommandsView::new(catalog, worker)),
    )
}
