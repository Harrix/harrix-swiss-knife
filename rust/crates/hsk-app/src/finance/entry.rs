//! Transactions tab: the form of a new transaction and the category list.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::select::Select;
use gpui_kit::component::theme::Theme;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::db::{Category, TransactionRow};
use super::format::{format_amount_with_currency, parse_amount};
use super::icons::{category_color, lucide_icon};
use super::{category_icon_name, category_label, forms, hexa, suggest, tags};
use super::{spin_field, Spin};
use super::{DateTarget, FinanceView, Palette};
use crate::app_menu::view_item;
use crate::dialog_parts::open_message;
use crate::identity_menu::{div, h_flex, v_flex, IdentityDiv};
use crate::markdown::template_ai::StartImages;
use crate::soft_calendar::CivilDate;

const DEFAULT_AMOUNT: &str = "100.00";
/// Weight of a standard item in the category hints, as in Python.
const STANDARD_ITEM_WEIGHT: i64 = 25;
const MAX_TAG_HINTS: usize = 6;

fn row(label: impl IntoElement, p: &Palette) -> IdentityDiv {
    h_flex().w_full().gap_2().items_center().child(
        div()
            .w(px(90.))
            .flex_shrink_0()
            .text_sm()
            .text_color(p.text_secondary)
            .child(label),
    )
}

fn grow(field: impl IntoElement) -> IdentityDiv {
    div().flex_1().min_w_0().child(field)
}

/// Part of the tag field after the last comma.
fn tag_fragment(text: &str) -> &str {
    text.rsplit(',').next().unwrap_or("").trim()
}

/// Put `tag` instead of the part after the last comma.
fn complete_tag(text: &str, tag: &str) -> String {
    match text.rsplit_once(',') {
        Some((head, _)) => format!("{}, {tag}", head.trim_end()),
        None => tag.to_string(),
    }
}

impl FinanceView {
    /// Keys and changes of the form fields.
    pub(super) fn watch_entry_fields(&self, window: &mut Window, cx: &mut Context<Self>) {
        for input in [
            &self.description_input,
            &self.amount_input,
            &self.date_input,
            &self.tag_input,
        ] {
            cx.subscribe_in(input, window, |this, _, event, window, cx| match event {
                InputEvent::Change => this.refresh_entry_hints(cx),
                InputEvent::PressEnter { .. } => this.add_transaction(window, cx),
                _ => {}
            })
            .detach();
        }
    }

    fn set_text(
        input: &Entity<InputState>,
        text: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = text.into();
        input.update(cx, |state, cx| state.set_value(text, window, cx));
    }

    fn refresh_entry_hints(&mut self, cx: &mut Context<Self>) {
        let description = self.description_input.read(cx).value().to_string();
        // A chosen or copied description needs no more hints.
        let done = description == self.picked_description;
        self.description_hints = if done {
            Vec::new()
        } else {
            suggest::suggest_descriptions(&description, &self.description_pool)
        };
        self.category_hints = if done {
            Vec::new()
        } else {
            let names: Vec<String> = self.categories.iter().map(|row| row.name.clone()).collect();
            suggest::suggest_categories(&description, &self.category_history, &names)
        };
        let tag_text = self.tag_input.read(cx).value().to_string();
        let fragment = tag_fragment(&tag_text).to_lowercase();
        let used: Vec<String> = tag_text
            .split(',')
            .map(|tag| tag.trim().to_lowercase())
            .collect();
        self.tag_hints = if fragment.is_empty() {
            Vec::new()
        } else {
            self.tag_pool
                .iter()
                .filter(|tag| {
                    let tag = tag.to_lowercase();
                    tag.contains(&fragment) && !used.contains(&tag)
                })
                .take(MAX_TAG_HINTS)
                .cloned()
                .collect()
        };
        cx.notify();
    }

    /// Lists that feed the hints; standard items count as frequent purchases.
    pub(super) fn reload_hint_pools(&mut self) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        self.description_pool = db.recent_descriptions(400).unwrap_or_default();
        self.category_history = db.category_history(800).unwrap_or_default();
        self.tag_pool = db.tag_names().unwrap_or_default();
        for (_, name, _, category) in db.standard_items().unwrap_or_default() {
            if !self.description_pool.contains(&name) {
                self.description_pool.push(name.clone());
            }
            self.category_history
                .push((name, category, STANDARD_ITEM_WEIGHT));
        }
    }

    fn pick_description(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let last = db.last_by_description(text).ok().flatten();
        let standard = db
            .standard_items()
            .unwrap_or_default()
            .into_iter()
            .find(|(_, name, _, _)| name.trim() == text.trim())
            .map(|(_, _, _, category)| category);
        self.picked_description = text.to_string();
        Self::set_text(&self.description_input, text.to_string(), window, cx);
        let mut category = standard;
        if let Some((amount, code, name)) = last {
            Self::set_text(&self.amount_input, format!("{amount:.2}"), window, cx);
            Self::select_text(&self.currency_select, &code, window, cx);
            category = category.or(Some(name));
        }
        if category.is_some() && self.pinned_category.is_none() {
            self.selected_category = category;
        }
        self.refresh_entry_hints(cx);
    }

    /// Copy a transaction to the form. Tags and the date stay as they are.
    pub(super) fn copy_to_form(
        &mut self,
        row: &TransactionRow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.picked_description.clone_from(&row.description);
        Self::set_text(&self.description_input, row.description.clone(), window, cx);
        let amount = format!("{:.2}", row.amount_major());
        Self::set_text(&self.amount_input, amount, window, cx);
        Self::select_text(&self.currency_select, &row.currency_code, window, cx);
        self.selected_category = Some(row.category_name.clone());
        self.refresh_entry_hints(cx);
    }

    fn add_transaction(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let amount = parse_amount(&self.amount_input.read(cx).value()).unwrap_or(0.);
        let description = self.description_input.read(cx).value();
        let description = forms::capitalize_first(description.trim());
        let date = self.date_input.read(cx).value().trim().to_string();
        let tag = self.tag_input.read(cx).value().to_string();
        let code = Self::selected_text(&self.currency_select, cx);
        let category = self
            .categories
            .iter()
            .find(|row| Some(&row.name) == self.selected_category.as_ref());
        let currency = self.currencies.iter().find(|row| row.code == code);
        let error = if amount <= 0. {
            Some("Amount must be positive")
        } else if description.is_empty() {
            Some("Enter description")
        } else if category.is_none() {
            Some("Select a category in the category list")
        } else if currency.is_none() {
            Some("Select a currency")
        } else if CivilDate::parse(&date).is_none() {
            Some("The date must look like 2026-01-31.")
        } else {
            None
        };
        if let Some(error) = error {
            return open_message(cx, self.dark, "Error", error);
        }
        let (Some(db), Some(category), Some(currency)) = (self.db.as_ref(), category, currency)
        else {
            return;
        };
        let added = db.add_transaction(amount, &description, category.id, currency.id, &date, &tag);
        if let Err(err) = added {
            let text = format!("Failed to add transaction: {err:#}");
            return open_message(cx, self.dark, "Database Error", &text);
        }
        self.selected_category.clone_from(&self.pinned_category);
        self.picked_description.clear();
        Self::set_text(&self.amount_input, DEFAULT_AMOUNT, window, cx);
        Self::set_text(&self.description_input, "", window, cx);
        Self::set_text(&self.tag_input, "", window, cx);
        self.description_input
            .update(cx, |state, cx| state.focus(window, cx));
        self.tx_list_to_top();
        self.after_transactions_change(cx);
        self.arm_background_translate(cx);
    }

    pub(super) fn set_form_date(
        &mut self,
        day: &str,
        delta: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(date) = CivilDate::parse(day) {
            let text = date.add_days(delta).format();
            Self::set_text(&self.date_input, text, window, cx);
        }
    }

    fn pin_category(&mut self, name: &str, cx: &mut Context<Self>) {
        self.selected_category = Some(name.to_string());
        self.pinned_category = Some(name.to_string());
        cx.notify();
    }

    fn unpin_category(&mut self, cx: &mut Context<Self>) {
        self.pinned_category = None;
        cx.notify();
    }

    fn open_tag_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tag_pool.is_empty() {
            return open_message(cx, self.dark, "Tags", "No tags found");
        }
        let selected = self
            .tag_input
            .read(cx)
            .value()
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(ToOwned::to_owned)
            .collect();
        let view = cx.entity();
        let handle = window.window_handle();
        tags::pick_tags(
            cx,
            self.dark,
            self.tag_pool.clone(),
            selected,
            move |cx, text| {
                let _ = handle.update(cx, |_, window, cx| {
                    view.update(cx, |this, cx| {
                        Self::set_text(&this.tag_input, text, window, cx);
                    });
                });
            },
        );
    }

    fn calculate_amount(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.amount_input.read(cx).value().to_string();
        let view = cx.entity();
        let handle = window.window_handle();
        forms::ask_expression(cx, self.dark, current, move |cx, value| {
            let _ = handle.update(cx, |_, window, cx| {
                view.update(cx, |this, cx| {
                    Self::set_text(&this.amount_input, format!("{value:.2}"), window, cx);
                });
            });
        });
    }

    /// The capture hides this window, so it starts after the click is handled.
    fn receipt_screenshot(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.weak_entity();
        window.defer(cx, move |_, cx| {
            crate::screenshot::capture_image(cx, move |cx, png| {
                if let Some(png) = png {
                    let _ = view.update(cx, |this, cx| {
                        this.add_with_ai(StartImages::Png(png), cx);
                    });
                }
            });
        });
    }

    /// Choices under a field.
    fn hint_list(
        &self,
        id: &'static str,
        hints: &[String],
        p: &Palette,
        cx: &mut Context<Self>,
        pick: fn(&mut Self, &str, &mut Window, &mut Context<Self>),
    ) -> Option<impl IntoElement> {
        if hints.is_empty() {
            return None;
        }
        let rows: Vec<_> = hints
            .iter()
            .enumerate()
            .map(|(index, hint)| {
                let text = hint.clone();
                div()
                    .id((id, index))
                    .w_full()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .truncate()
                    .text_sm()
                    .text_color(p.text)
                    .hover(|style| style.bg(p.hover))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        pick(this, &text, window, cx);
                    }))
                    .child(hint.clone())
            })
            .collect();
        Some(
            v_flex()
                .w_full()
                .p_1()
                .rounded_md()
                .border_1()
                .border_color(p.border)
                .bg(p.tile_bg)
                .children(rows),
        )
    }

    fn category_caption(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let category = self.selected_category.as_ref();
        let category = category.and_then(|name| self.categories.iter().find(|c| c.name == *name));
        let pinned = category.is_some() && self.pinned_category == self.selected_category;
        let caption = match category {
            Some(category) if pinned => format!("Category: {} · fixed", category_label(category)),
            Some(category) => format!("Category: {}", category_label(category)),
            None => "Category: not selected".into(),
        };
        let tip = if pinned {
            "Category is fixed — it stays selected after Add. Click X to unpin.".to_string()
        } else {
            format!("{caption}\nRight-click to choose from a menu")
        };
        let view = cx.entity();
        let choices: Vec<_> = self
            .categories
            .iter()
            .map(|row| (row.name.clone(), category_icon_name(row)))
            .collect();
        h_flex()
            .w_full()
            .gap_1()
            .items_center()
            .child(
                div()
                    .id("fin-category-now")
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_secondary)
                    .tooltip(crate::tooltip::hover(tip))
                    .context_menu(move |menu, _, cx| {
                        crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                        let menu = menu.scrollable(true).max_h(px(480.));
                        choices.iter().fold(menu, |menu, (name, icon)| {
                            let (view, chosen) = (view.clone(), name.clone());
                            let item = PopupMenuItem::new(name.clone());
                            let item = match lucide_icon(icon) {
                                Some(icon) => item.icon(crate::app_menu::menu_icon(icon)),
                                None => item,
                            };
                            menu.item(item.on_click(move |_, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.selected_category = Some(chosen.clone());
                                    cx.notify();
                                });
                            }))
                        })
                    })
                    .child(caption),
            )
            .when(pinned, |el| {
                el.child(
                    Button::new("fin-unpin")
                        .ghost()
                        .xsmall()
                        .icon(LucideIcon::X)
                        .tooltip("Unpin category")
                        .on_click(cx.listener(|this, _, _, cx| this.unpin_category(cx))),
                )
            })
    }

    fn render_receipt_zone(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let accent = p.accent;
        h_flex()
            .id("fin-receipt")
            .w_full()
            .min_h(px(44.))
            .px_2()
            .gap_1()
            .items_center()
            .rounded_md()
            .border_1()
            .border_dashed()
            .border_color(p.border)
            .bg(p.tile_bg)
            .drag_over::<ExternalPaths>(move |style, _, _, _| style.border_color(accent))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.add_with_ai(StartImages::Files(paths.paths().to_vec()), cx);
            }))
            .child(
                div()
                    .id("fin-receipt-text")
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.add_with_ai(StartImages::None, cx);
                    }))
                    .child("Attach receipt · Ctrl+V"),
            )
            .child(
                Button::new("fin-receipt-shot")
                    .ghost()
                    .small()
                    .icon(LucideIcon::Camera)
                    .tooltip("Take a screenshot")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.receipt_screenshot(window, cx);
                    })),
            )
            .child(
                Button::new("fin-receipt-paste")
                    .ghost()
                    .small()
                    .icon(LucideIcon::ClipboardPaste)
                    .tooltip("Paste from the clipboard")
                    .on_click(cx.listener(|this, _, _, cx| this.paste_receipt(cx))),
            )
    }

    /// Python `DaySummaryCard`.
    fn summary_card(
        title: &'static str,
        icon: LucideIcon,
        value: f64,
        symbol: &str,
        p: &Palette,
    ) -> impl IntoElement {
        v_flex()
            .w_full()
            .flex_shrink_0()
            .min_h(px(96.))
            .p(px(12.))
            .gap(px(4.))
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .items_start()
            .child(
                h_flex()
                    .w_full()
                    .gap(px(8.))
                    .items_center()
                    .child(
                        Icon::new(icon)
                            .with_size(px(18.))
                            .text_color(p.text_secondary),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.text_secondary)
                            .child(title),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .truncate()
                    .text_size(px(32.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(format_amount_with_currency(value, symbol)),
            )
    }

    pub(super) fn render_entry_form(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let description = crate::field_chrome::wrap_tip(
            &self.description_input,
            window,
            cx,
            Input::new(&self.description_input).w_full().prefix(
                Icon::new(LucideIcon::NotepadText)
                    .with_size(px(14.))
                    .text_color(p.text_secondary),
            ),
            None,
            "Clear description",
        )
        .into_any_element();
        let tag_field = crate::field_chrome::wrap_tip(
            &self.tag_input,
            window,
            cx,
            Input::new(&self.tag_input).w_full(),
            None,
            "Clear",
        )
        .into_any_element();
        let date = self
            .date_field(
                "fin-date",
                DateTarget::Entry,
                &self.date_input,
                window,
                p,
                cx,
            )
            .into_any_element();
        let amount_label = h_flex().gap_1().items_center().child("Amount:").child(
            Button::new("fin-expression")
                .ghost()
                .xsmall()
                .icon(LucideIcon::Calculator)
                .tooltip("Calculate expression")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.calculate_amount(window, cx);
                })),
        );
        let fields = v_flex()
            .gap_2()
            .child(self.category_caption(p, cx))
            .child(row("Description:", p).child(grow(description)))
            .children(self.hint_list(
                "fin-desc-hint",
                &self.description_hints,
                p,
                cx,
                |this, text, window, cx| this.pick_description(text, window, cx),
            ))
            .child(
                row(amount_label, p)
                    .child(grow(spin_field(
                        "fin-amount",
                        &self.amount_input,
                        Spin::new(1., 2),
                        p,
                        cx,
                    )))
                    .child(div().w(px(80.)).flex_shrink_0().child(
                        Select::new(&self.currency_select).bg(crate::field_chrome::field_fill(cx)),
                    )),
            )
            .child(row("Date:", p).child(grow(date)))
            .child(
                row("Tags:", p).child(grow(tag_field)).child(
                    Button::new("fin-choose-tags")
                        .icon(LucideIcon::Tags)
                        .tooltip("Choose tags")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_tag_picker(window, cx);
                        })),
                ),
            )
            .children(self.hint_list(
                "fin-tag-hint",
                &self.tag_hints,
                p,
                cx,
                |this, tag, window, cx| {
                    let text = complete_tag(&this.tag_input.read(cx).value(), tag);
                    Self::set_text(&this.tag_input, text, window, cx);
                    this.refresh_entry_hints(cx);
                },
            ))
            .child(
                Button::new("fin-add")
                    .primary()
                    .icon(LucideIcon::Plus)
                    .label("Add transaction")
                    .on_click(cx.listener(|this, _, window, cx| this.add_transaction(window, cx))),
            );
        let symbol = self.default_symbol.as_str();
        let body = v_flex()
            .w_full()
            .gap_2()
            .child(Self::group("New transaction", p, fields))
            .child(
                Button::new("fin-ai")
                    .label("Add with AI")
                    .icon(LucideIcon::Sparkles)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.add_with_ai(StartImages::None, cx);
                    })),
            )
            .child(self.render_receipt_zone(p, cx))
            .child(Self::summary_card(
                "Today",
                LucideIcon::Wallet,
                self.today_expense,
                symbol,
                p,
            ))
            .child(Self::summary_card(
                "Yesterday",
                LucideIcon::CalendarDays,
                self.yesterday_expense,
                symbol,
                p,
            ));
        crate::scroll_pane::vertical("fin-entry", &self.entry_scroll, body)
    }

    pub(super) fn render_categories(
        &self,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let caption = |text: &'static str| {
            div()
                .px_2()
                .pt_1()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_secondary)
                .child(text)
        };
        let expense: Vec<_> = self
            .expense_categories
            .iter()
            .map(|category| self.category_row(category, p, cx))
            .collect();
        let income: Vec<_> = self
            .income_categories
            .iter()
            .map(|category| self.category_row(category, p, cx))
            .collect();
        v_flex()
            .size_full()
            .gap_2()
            .child(
                div()
                    .id("fin-categories-header")
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_secondary)
                    .tooltip(crate::tooltip::hover(
                        "Select the category for the new transaction",
                    ))
                    .child("Transaction category"),
            )
            .child(crate::scroll_pane::vertical(
                "fin-categories",
                &self.categories_scroll,
                v_flex()
                    .w_full()
                    .child(caption("EXPENSE"))
                    .children(expense)
                    .child(caption("INCOME"))
                    .children(income),
            ))
    }

    fn category_row(
        &self,
        category: &Category,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let name = category.name.clone();
        let pinned = self.pinned_category.as_ref() == Some(&name);
        let selected = pinned || self.selected_category.as_ref() == Some(&name);
        let suggested = self.category_hints.contains(&name) && !selected;
        let icon_name = category_icon_name(category);
        let icon_color = hexa(category_color(icon_name), 1.0);
        let mark = if pinned {
            Some(LucideIcon::Pin)
        } else {
            selected.then_some(LucideIcon::Check)
        };
        h_flex()
            .id(("fin-cat", category.id as usize))
            .w_full()
            .h(px(28.))
            .flex_shrink_0()
            .px_2()
            .gap_2()
            .items_center()
            .rounded_md()
            .border_1()
            .border_color(if selected {
                p.accent
            } else {
                transparent_black()
            })
            .cursor_pointer()
            .when(selected, |el| el.bg(p.selection))
            .when(!selected, |el| el.hover(|style| style.bg(p.hover)))
            .on_click(cx.listener({
                let name = name.clone();
                move |this, _, _, cx| {
                    this.selected_category = Some(name.clone());
                    cx.notify();
                }
            }))
            .context_menu({
                let view = cx.entity();
                move |menu, _, cx| Self::category_menu(menu, &view, &name, pinned, cx)
            })
            .when_some(lucide_icon(icon_name), |el, icon| {
                el.child(
                    Icon::new(icon)
                        .with_size(px(16.))
                        .flex_shrink_0()
                        .text_color(icon_color),
                )
            })
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .text_sm()
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_color(p.text)
                            .child(category.name.clone()),
                    )
                    .when(!category.name_local.trim().is_empty(), |el| {
                        el.child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_color(p.text_secondary)
                                .child(format!("({})", category.name_local.trim())),
                        )
                    }),
            )
            .when(suggested, |el| {
                el.child(
                    div()
                        .flex_shrink_0()
                        .px_2()
                        .rounded_md()
                        .bg(p.selection)
                        .text_xs()
                        .text_color(p.accent)
                        .child("Use"),
                )
            })
            .when_some(mark, |el, icon| {
                el.child(
                    Icon::new(icon)
                        .with_size(px(14.))
                        .flex_shrink_0()
                        .text_color(p.accent),
                )
            })
    }

    fn category_menu(
        menu: PopupMenu,
        view: &Entity<Self>,
        name: &str,
        pinned: bool,
        cx: &App,
    ) -> PopupMenu {
        crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
        let filter = name.to_string();
        let fix = name.to_string();
        let menu = menu
            .item(view_item(
                "Filter by category",
                LucideIcon::ListFilter,
                view.clone(),
                move |this, window, cx| this.filter_by_category(&filter, window, cx),
            ))
            .separator();
        if pinned {
            menu.item(view_item(
                "Unpin category",
                LucideIcon::PinOff,
                view.clone(),
                |this, _, cx| this.unpin_category(cx),
            ))
        } else {
            menu.item(view_item(
                "Fix category",
                LucideIcon::Pin,
                view.clone(),
                move |this, _, cx| this.pin_category(&fix, cx),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{complete_tag, tag_fragment};

    #[test]
    fn tag_hint_replaces_the_last_part() {
        assert_eq!(tag_fragment("trip, foo"), "foo");
        assert_eq!(tag_fragment("trip, "), "");
        assert_eq!(complete_tag("trip, fo", "food"), "trip, food");
        assert_eq!(complete_tag("fo", "food"), "food");
    }
}
