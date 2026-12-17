//! GPUI Commands window: Python HSK structure + rustyfiles-style Win11 Mica chrome.

use std::sync::{Arc, Mutex};

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::catalog::{Catalog, CatalogItem};
use crate::ipc::WorkerClient;

/// Soft brand selection (HSK ui_chrome).
fn selection_bg() -> Hsla {
    hsla(210. / 360., 0.40, 0.93, 0.88)
}
fn brand() -> Hsla {
    hsla(210. / 360., 0.52, 0.48, 1.)
}
fn text_primary() -> Hsla {
    hsla(0., 0., 0.12, 1.)
}
fn text_muted() -> Hsla {
    hsla(220. / 360., 0.08, 0.38, 1.)
}
fn hairline() -> Hsla {
    hsla(210. / 360., 0.08, 0.72, 0.55)
}
/// Light veil over Win11 Mica so wallpaper tint shows (rustyfiles-style washes).
fn window_wash() -> Hsla {
    hsla(210. / 360., 0.10, 0.96, 0.18)
}
/// Distinct greyer left pane over Mica (must read clearly greyer than the cards pane).
fn sidebar_bg() -> Hsla {
    hsla(210. / 360., 0.04, 0.62, 0.72)
}
fn chrome_bg() -> Hsla {
    hsla(210. / 360., 0.05, 0.78, 0.45)
}
fn card_bg() -> Hsla {
    hsla(0., 0., 1., 0.78)
}
fn card_border() -> Hsla {
    hsla(210. / 360., 0.08, 0.70, 0.65)
}
fn hover_bg() -> Hsla {
    hsla(210. / 360., 0.20, 0.92, 0.55)
}

const SIDEBAR_W: f32 = 280.;
const CARD_W: f32 = 320.;
const CARD_H: f32 = 88.;
const CARD_GAP: f32 = 12.;

pub struct CommandsView {
    catalog: Catalog,
    search: Entity<InputState>,
    query: String,
    /// Highlighted section in the list / cards (`None` = show all sections).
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
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);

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

    fn list_groups(&self) -> Vec<String> {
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
        let groups = self.list_groups();
        let selected = self.selected_group.clone();
        let total = self.catalog.filtered(&self.query).len();

        let mut list = v_flex()
            .id("sidebar-list")
            .gap_0p5()
            .p_2()
            .flex_1()
            .overflow_y_scroll();

        // "All" header — clears section filter.
        list = list.child(self.section_header_row(
            "All".into(),
            total,
            selected.is_none(),
            None,
            cx,
        ));

        for group in groups {
            let items: Vec<CatalogItem> = self
                .catalog
                .filtered(&self.query)
                .into_iter()
                .filter(|i| i.display_group() == group)
                .cloned()
                .collect();
            let count = items.len();
            let is_sel = selected.as_deref() == Some(group.as_str());
            list = list.child(self.section_header_row(
                group.clone(),
                count,
                is_sel,
                Some(group.clone()),
                cx,
            ));
            // Always expanded: indented commands under the section (Python list pane).
            for item in items {
                list = list.child(self.command_list_row(&item, cx));
            }
        }

        v_flex()
            .id("sidebar")
            .w(px(SIDEBAR_W))
            .h_full()
            .bg(sidebar_bg())
            .border_r_1()
            .border_color(hairline())
            .child(
                div()
                    .px_3()
                    .py_2()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(text_muted())
                    .child(format!("{total} commands")),
            )
            .child(list)
    }

    fn section_header_row(
        &self,
        label: String,
        count: usize,
        selected: bool,
        group: Option<String>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        h_flex()
            .id(SharedString::from(format!("sec-{label}")))
            .px_2()
            .py_1p5()
            .gap_2()
            .items_center()
            .rounded_md()
            .cursor_pointer()
            .when(selected, |el| {
                el.bg(selection_bg()).border_l_2().border_color(brand())
            })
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
                    .font_weight(FontWeight::BOLD)
                    .text_color(text_primary())
                    .child(format!("{label} ({count})")),
            )
    }

    fn command_list_row(&self, item: &CatalogItem, cx: &mut Context<Self>) -> impl IntoElement {
        let id = item.id.clone();
        let title = item.title.clone();
        let icon = if item.icon.is_empty() {
            "•".to_string()
        } else {
            item.icon.clone()
        };

        h_flex()
            .id(SharedString::from(format!("list-{}", item.id)))
            .pl_5()
            .pr_2()
            .py_1()
            .gap_2()
            .items_center()
            .rounded_md()
            .cursor_pointer()
            .hover(|el| el.bg(hover_bg()))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.run_action(&id, &title, cx);
            }))
            .child(
                div()
                    .w(px(18.))
                    .flex_shrink_0()
                    .text_sm()
                    .child(icon),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_sm()
                    .text_color(text_primary())
                    .child(item.title.clone()),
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
        let description = truncate_desc(&item.description, 96);

        h_flex()
            .id(SharedString::from(format!("card-{}", item.id)))
            .w(px(CARD_W))
            .h(px(CARD_H))
            .flex_shrink_0()
            .flex_grow_0()
            .gap_3()
            .px_3()
            .py_2()
            .items_center()
            .rounded_lg()
            .border_1()
            .border_color(card_border())
            .bg(card_bg())
            .shadow_sm()
            .cursor_pointer()
            .hover(|el| el.bg(selection_bg()).border_color(brand()))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.run_action(&id, &title, cx);
            }))
            .child(
                div()
                    .text_2xl()
                    .w(px(36.))
                    .flex_shrink_0()
                    .child(icon),
            )
            .child(
                v_flex()
                    .gap_0p5()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(text_primary())
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .child(item.title.clone()),
                    )
                    .when(!description.is_empty(), |el| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(text_muted())
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .child(description),
                        )
                    }),
            )
    }

    fn render_cards(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let groups = {
            let mut g = Vec::new();
            for item in &self.visible_items() {
                let name = item.display_group().to_string();
                if !g.iter().any(|x| x == &name) {
                    g.push(name);
                }
            }
            g
        };

        let mut body = v_flex()
            .id("cards-scroll")
            .flex_1()
            .min_h_0()
            .gap_5()
            .p_4()
            .overflow_y_scroll()
            .bg(window_wash());

        if groups.is_empty() {
            return body.child(
                div()
                    .p_8()
                    .text_sm()
                    .text_color(text_muted())
                    .child("No matching commands"),
            );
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
                .gap(px(CARD_GAP))
                .flex_wrap()
                .items_start()
                .content_start()
                .w_full();
            for item in &items {
                grid = grid.child(self.render_card(item, cx));
            }

            body = body.child(
                v_flex()
                    .id(SharedString::from(format!("sec-cards-{group}")))
                    .gap_2()
                    .w_full()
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
                                    .text_color(text_muted())
                                    .child(format!("({})", items.len())),
                            ),
                    )
                    .child(grid),
            );
        }
        body
    }
}

fn truncate_desc(text: &str, max_chars: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    let mut out: String = trimmed.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

impl Render for CommandsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status = if self.status.is_empty() {
            "Click a command or card to run · Right-click the tray for the full menu".to_string()
        } else {
            self.status.clone()
        };

        // No opaque root fill — Win11 Mica must show through between chrome/cards.
        v_flex()
            .id("commands-root")
            .size_full()
            .text_color(text_primary())
            .child(
                h_flex()
                    .id("commands-header")
                    .px_4()
                    .py_3()
                    .gap_3()
                    .items_center()
                    .border_b_1()
                    .border_color(hairline())
                    .bg(chrome_bg())
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Commands"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .max_w(px(480.))
                            .child(Input::new(&self.search).cleanable(true)),
                    ),
            )
            .child(
                h_flex()
                    .id("commands-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(self.render_sidebar(cx))
                    .child(self.render_cards(cx)),
            )
            .child(
                h_flex()
                    .flex_shrink_0()
                    .px_4()
                    .py_2()
                    .border_t_1()
                    .border_color(hairline())
                    .bg(chrome_bg())
                    .child(
                        div()
                            .text_xs()
                            .text_color(text_muted())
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
    let bounds = Bounds::centered(None, size(px(1120.), px(740.)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Commands — Harrix Swiss Knife".into()),
                appears_transparent: true,
                ..Default::default()
            }),
            window_background: WindowBackgroundAppearance::MicaBackdrop,
            window_min_size: Some(size(px(800.), px(520.))),
            ..Default::default()
        },
        move |window, cx| {
            // Apply Mica before the first frame paints opaque defaults.
            window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
            cx.new(|cx| CommandsView::new(catalog, worker, window, cx))
        },
    )
}
