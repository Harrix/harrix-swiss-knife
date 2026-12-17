//! GPUI Commands window: sidebar + search + card grid (HSK layout, rustyfiles-style blocks).

use std::sync::{Arc, Mutex};

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{h_flex, v_flex};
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
fn panel() -> Rgba {
    rgb(0xfafbfc)
}
fn muted() -> Rgba {
    rgb(0x5c6370)
}
fn hairline() -> Rgba {
    rgb(0xf0f0f0)
}
fn separator() -> Rgba {
    rgb(0xe0e0e0)
}
fn text_color() -> Rgba {
    rgb(0x1a1a1a)
}
fn hover_bg() -> Rgba {
    rgb(0xf3f7fb)
}

const SIDEBAR_W: f32 = 260.;
const CARD_W: f32 = 320.;

pub struct CommandsView {
    catalog: Catalog,
    search: Entity<InputState>,
    query: String,
    /// `None` = all groups; `Some(name)` filters the card pane.
    selected_group: Option<String>,
    worker: Arc<Mutex<WorkerClient>>,
    status: String,
    _search_sub: Subscription,
}

impl CommandsView {
    pub fn new(
        catalog: Catalog,
        worker: Arc<Mutex<WorkerClient>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search commands…"));
        let search_sub = cx.subscribe(&search, |this, input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change | InputEvent::PressEnter { .. }) {
                this.query = input.read(cx).value().to_string();
                if matches!(event, InputEvent::PressEnter { .. }) {
                    if let Some(first) = this.visible_items().into_iter().next() {
                        let id = first.id.clone();
                        let title = first.title.clone();
                        this.run_action(&id, &title, cx);
                    }
                } else {
                    cx.notify();
                }
            }
        });
        search.update(cx, |s, cx| s.focus(window, cx));
        Self {
            catalog,
            search,
            query: String::new(),
            selected_group: None,
            worker,
            status: String::new(),
            _search_sub: search_sub,
        }
    }

    fn visible_items(&self) -> Vec<&CatalogItem> {
        self.catalog
            .filtered(&self.query)
            .into_iter()
            .filter(|item| match &self.selected_group {
                Some(g) => item.display_group() == g,
                None => true,
            })
            .collect()
    }

    fn visible_groups(&self) -> Vec<String> {
        let mut groups = Vec::new();
        for item in self.catalog.filtered(&self.query) {
            let g = item.display_group().to_string();
            if !groups.iter().any(|x| x == &g) {
                groups.push(g);
            }
        }
        groups
    }

    fn run_action(&mut self, id: &str, title: &str, cx: &mut Context<Self>) {
        match self.worker.lock() {
            Ok(mut client) => match client.run_action(id) {
                Ok(()) => self.status = format!("Ran {title}"),
                Err(err) => self.status = format!("Error: {err}"),
            },
            Err(_) => self.status = "Worker lock poisoned".into(),
        }
        cx.notify();
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let groups = self.visible_groups();
        let selected = self.selected_group.clone();
        let total = self.catalog.filtered(&self.query).len();

        let mut list = v_flex().id("sidebar-list").gap_1().p_2().flex_1().overflow_y_scroll();

        list = list.child(self.sidebar_row(
            "All".into(),
            total,
            selected.is_none(),
            None,
            cx,
        ));

        for group in groups {
            let count = self
                .catalog
                .filtered(&self.query)
                .into_iter()
                .filter(|i| i.display_group() == group)
                .count();
            let is_sel = selected.as_deref() == Some(group.as_str());
            list = list.child(self.sidebar_row(group.clone(), count, is_sel, Some(group), cx));
        }

        v_flex()
            .id("sidebar")
            .w(px(SIDEBAR_W))
            .h_full()
            .bg(panel())
            .border_r_1()
            .border_color(hairline())
            .child(
                div()
                    .px_3()
                    .py_2()
                    .text_xs()
                    .text_color(muted())
                    .child("Categories"),
            )
            .child(list)
    }

    fn sidebar_row(
        &self,
        label: String,
        count: usize,
        selected: bool,
        group: Option<String>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        h_flex()
            .id(SharedString::from(format!("side-{label}")))
            .px_3()
            .py_2()
            .gap_2()
            .items_center()
            .rounded_md()
            .cursor_pointer()
            .when(selected, |el| el.bg(selection_bg()).border_1().border_color(brand()))
            .when(!selected, |el| el.hover(|el| el.bg(hover_bg())))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selected_group = group.clone();
                cx.notify();
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_sm()
                    .text_color(text_color())
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .child(label),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(muted())
                    .child(format!("({count})")),
            )
    }

    fn render_card(&self, item: &CatalogItem, cx: &mut Context<Self>) -> impl IntoElement {
        let id = item.id.clone();
        let title = item.title.clone();
        let icon = if item.icon.is_empty() {
            "⚙️".to_string()
        } else {
            item.icon.clone()
        };
        let description = item.description.clone();

        h_flex()
            .id(SharedString::from(format!("card-{}", item.id)))
            .w(px(CARD_W))
            .gap_3()
            .p_3()
            .items_start()
            .rounded_lg()
            .border_1()
            .border_color(separator())
            .bg(surface())
            .cursor_pointer()
            .hover(|el| el.bg(selection_bg()).border_color(brand()))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.run_action(&id, &title, cx);
            }))
            .child(
                div()
                    .text_2xl()
                    .w(px(40.))
                    .flex_shrink_0()
                    .child(icon),
            )
            .child(
                v_flex()
                    .gap_1()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text_color())
                            .child(item.title.clone()),
                    )
                    .when(!description.is_empty(), |el| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(muted())
                                .child(description),
                        )
                    }),
            )
    }

    fn render_cards(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let groups = self.visible_groups();
        let mut body = v_flex()
            .id("cards-scroll")
            .flex_1()
            .gap_4()
            .p_4()
            .overflow_y_scroll();

        if groups.is_empty() {
            body = body.child(
                div()
                    .p_8()
                    .text_sm()
                    .text_color(muted())
                    .child("No matching commands"),
            );
            return body;
        }

        for group in groups {
            let items: Vec<CatalogItem> = self
                .visible_items()
                .into_iter()
                .filter(|i| i.display_group() == group)
                .cloned()
                .collect();
            if items.is_empty() {
                continue;
            }

            let mut grid = h_flex()
                .id(SharedString::from(format!("grid-{group}")))
                .gap_3()
                .flex_wrap()
                .w_full();
            for item in &items {
                grid = grid.child(self.render_card(item, cx));
            }

            body = body.child(
                v_flex()
                    .id(SharedString::from(format!("sec-{group}")))
                    .gap_2()
                    .child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(brand())
                                    .child(group.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted())
                                    .child(format!("({})", items.len())),
                            ),
                    )
                    .child(grid),
            );
        }
        body
    }
}

impl Render for CommandsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status = if self.status.is_empty() {
            "Click a card to run · Right-click the tray for the full menu".to_string()
        } else {
            self.status.clone()
        };

        v_flex()
            .id("commands-root")
            .size_full()
            .bg(surface())
            .text_color(text_color())
            .child(
                h_flex()
                    .id("commands-header")
                    .px_4()
                    .py_3()
                    .gap_3()
                    .items_center()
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
                            .flex_1()
                            .max_w(px(420.))
                            .child(Input::new(&self.search).cleanable(true)),
                    ),
            )
            .child(
                h_flex()
                    .id("commands-body")
                    .flex_1()
                    .min_h_0()
                    .child(self.render_sidebar(cx))
                    .child(self.render_cards(cx)),
            )
            .child(
                h_flex()
                    .px_4()
                    .py_2()
                    .border_t_1()
                    .border_color(hairline())
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted())
                            .child(status),
                    ),
            )
    }
}

pub fn open_commands_window(
    catalog: Catalog,
    worker: Arc<Mutex<WorkerClient>>,
    cx: &mut App,
) -> Task<anyhow::Result<WindowHandle<CommandsView>>> {
    let bounds = Bounds::centered(None, size(px(1080.), px(720.)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Commands — Harrix Swiss Knife".into()),
                ..Default::default()
            }),
            window_min_size: Some(size(px(720.), px(480.))),
            ..Default::default()
        },
        move |window, cx| {
            cx.new(|cx| CommandsView::new(catalog, worker, window, cx))
        },
    )
}
