//! Font and style toolbar of text labels, and the icon toggle it shares with the tool rail.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::searchable_list::{SearchableListItem, SearchableVec};
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::{Icon, IndexPath, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use hsk_win::text_tile::{self, TextAlignment};

use super::annotate::TextStyle;
use super::settings::{MAX_FONT_SIZE, MIN_FONT_SIZE};
use crate::identity_menu::{div, h_flex};

const SIZES: [u32; 17] = [
    8, 9, 10, 11, 12, 14, 16, 18, 20, 22, 24, 26, 28, 32, 36, 48, 72,
];
const FIRST_FONTS: [&str; 2] = ["JetBrains Mono", "Arial"];

/// Font row: the family name with a sample in that font.
#[derive(Clone)]
struct FontItem {
    family: SharedString,
    sample: SharedString,
}

impl SearchableListItem for FontItem {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.family.clone()
    }

    fn render(&self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = Theme::global(cx).muted_foreground;
        h_flex()
            .w_full()
            .gap_3()
            .justify_between()
            .overflow_hidden()
            .whitespace_nowrap()
            .child(div().flex_none().child(self.family.clone()))
            .child(
                div()
                    .font_family(self.family.clone())
                    .text_color(muted)
                    .child(self.sample.clone()),
            )
    }

    fn value(&self) -> &Self::Value {
        &self.family
    }
}

/// The user changed the style or the font filter.
pub struct TextStyleChanged;

pub struct TextBar {
    pub style: TextStyle,
    pub cyrillic_only: bool,
    sample: SharedString,
    fonts: Entity<SelectState<SearchableVec<FontItem>>>,
    size: Entity<InputState>,
    _events: Vec<Subscription>,
}

impl EventEmitter<TextStyleChanged> for TextBar {}

impl TextBar {
    pub fn new(
        style: TextStyle,
        cyrillic_only: bool,
        sample: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let sample = SharedString::from(sample);
        let items = font_items(cyrillic_only, &sample);
        let selected = items
            .iter()
            .position(|item| item.family.as_ref() == style.family)
            .map(IndexPath::new);
        let fonts = cx.new(|cx| {
            SelectState::new(SearchableVec::new(items), selected, window, cx).searchable(true)
        });
        let text = size_text(style.size);
        let size = cx.new(|cx| InputState::new(window, cx).default_value(text));
        let events = vec![
            cx.subscribe(&fonts, |this, _, event, cx| {
                if let SelectEvent::Confirm(Some(family)) = event {
                    this.style.family = family.to_string();
                    this.changed(cx);
                }
            }),
            cx.subscribe_in(
                &size,
                window,
                |this, input, event, window, cx| match event {
                    InputEvent::Change => {
                        let text = input.read(cx).value();
                        if let Some(size) =
                            parse_size(&text).filter(|size| *size != this.style.size)
                        {
                            this.style.size = size;
                            this.changed(cx);
                        }
                    }
                    InputEvent::PressEnter { .. } | InputEvent::Blur => this.show_size(window, cx),
                    InputEvent::Focus => {}
                },
            ),
        ];
        Self {
            style,
            cyrillic_only,
            sample,
            fonts,
            size,
            _events: events,
        }
    }

    fn changed(&self, cx: &mut Context<Self>) {
        cx.emit(TextStyleChanged);
        cx.notify();
    }

    /// Show `style` without reporting a change.
    pub fn set_style(&mut self, style: TextStyle, window: &mut Window, cx: &mut Context<Self>) {
        self.style = style;
        let family = SharedString::from(self.style.family.clone());
        self.fonts.update(cx, |fonts, cx| {
            fonts.set_selected_value(&family, window, cx);
        });
        self.show_size(window, cx);
        cx.notify();
    }

    fn show_size(&self, window: &mut Window, cx: &mut Context<Self>) {
        let text = size_text(self.style.size);
        self.size.update(cx, |input, cx| {
            if input.value().as_ref() != text {
                input.set_value(text, window, cx);
            }
        });
    }

    /// Whether the keyboard writes into the size field.
    pub fn is_typing(&self, window: &Window, cx: &App) -> bool {
        self.size.read(cx).focus_handle(cx).is_focused(window)
            || self
                .fonts
                .read(cx)
                .focus_handle(cx)
                .contains_focused(window, cx)
    }

    fn set_cyrillic(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.cyrillic_only = on;
        let items = font_items(on, &self.sample);
        let family = SharedString::from(self.style.family.clone());
        self.fonts.update(cx, |fonts, cx| {
            fonts.set_items(SearchableVec::new(items), window, cx);
            fonts.set_selected_value(&family, window, cx);
        });
        self.changed(cx);
    }

    fn toggle(
        &self,
        id: &'static str,
        icon: LucideIcon,
        tip: &'static str,
        checked: bool,
        change: impl Fn(&mut TextStyle) + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        icon_toggle(id, icon, tip, checked, true, cx).on_click(cx.listener(
            move |this, _, _, cx| {
                change(&mut this.style);
                this.changed(cx);
            },
        ))
    }
}

impl Render for TextBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.style.clone();
        let view = cx.entity();
        let size_menu = Button::new("text-size-list")
            .ghost()
            .small()
            .icon(LucideIcon::ChevronDown)
            .tooltip("Font size")
            .dropdown_menu(move |menu, _, _| {
                let mut menu = menu.scrollable(true).max_h(px(360.));
                for size in SIZES {
                    let view = view.clone();
                    menu = menu.item(PopupMenuItem::new(size.to_string()).on_click(
                        move |_, window, cx| {
                            view.update(cx, |this, cx| {
                                this.style.size = size as f32;
                                this.show_size(window, cx);
                                this.changed(cx);
                            });
                        },
                    ));
                }
                menu
            });
        let align = |value: TextAlignment| move |style: &mut TextStyle| style.align = value;
        h_flex()
            .gap_1()
            .items_center()
            .flex_wrap()
            .justify_center()
            .child(
                div().w(px(180.)).child(
                    Select::new(&self.fonts)
                        .menu_width(px(380.))
                        .placeholder(style.family.clone()),
                ),
            )
            .child(
                Checkbox::new("text-cyrillic")
                    .label("Cyrillic")
                    .tooltip("Show only fonts that support Cyrillic")
                    .checked(self.cyrillic_only)
                    .on_click(cx.listener(|this, on: &bool, window, cx| {
                        this.set_cyrillic(*on, window, cx);
                    })),
            )
            .child(div().w(px(56.)).child(crate::field_chrome::wrap_fill_plain(
                &self.size,
                window,
                cx,
                Input::new(&self.size),
            )))
            .child(size_menu)
            .child(self.toggle(
                "text-bold",
                LucideIcon::Bold,
                "Bold",
                style.bold,
                |style| style.bold = !style.bold,
                cx,
            ))
            .child(self.toggle(
                "text-italic",
                LucideIcon::Italic,
                "Italic",
                style.italic,
                |style| style.italic = !style.italic,
                cx,
            ))
            .child(self.toggle(
                "text-underline",
                LucideIcon::Underline,
                "Underline",
                style.underline,
                |style| style.underline = !style.underline,
                cx,
            ))
            .child(self.toggle(
                "text-strikeout",
                LucideIcon::Strikethrough,
                "Strikethrough",
                style.strikeout,
                |style| style.strikeout = !style.strikeout,
                cx,
            ))
            .child(self.toggle(
                "text-left",
                LucideIcon::TextAlignStart,
                "Align left",
                style.align == TextAlignment::Left,
                align(TextAlignment::Left),
                cx,
            ))
            .child(self.toggle(
                "text-center",
                LucideIcon::TextAlignCenter,
                "Align center",
                style.align == TextAlignment::Center,
                align(TextAlignment::Center),
                cx,
            ))
            .child(self.toggle(
                "text-right",
                LucideIcon::TextAlignEnd,
                "Align right",
                style.align == TextAlignment::Right,
                align(TextAlignment::Right),
                cx,
            ))
            .child(
                Checkbox::new("text-background")
                    .label("Background fill")
                    .checked(style.background)
                    .on_click(cx.listener(|this, on: &bool, _, cx| {
                        this.style.background = *on;
                        this.changed(cx);
                    })),
            )
    }
}

fn font_items(cyrillic_only: bool, sample: &SharedString) -> Vec<FontItem> {
    let mut families = text_tile::font_families(cyrillic_only);
    families.sort_by_key(|family| {
        let first = FIRST_FONTS.iter().position(|name| name == family);
        first.unwrap_or(FIRST_FONTS.len())
    });
    families
        .into_iter()
        .map(|family| FontItem {
            family: family.into(),
            sample: sample.clone(),
        })
        .collect()
}

fn size_text(size: f32) -> String {
    if size.fract() == 0. {
        format!("{size:.0}")
    } else {
        format!("{size:.1}")
    }
}

fn parse_size(text: &str) -> Option<f32> {
    let size: f32 = text.trim().replace(',', ".").parse().ok()?;
    (MIN_FONT_SIZE..=MAX_FONT_SIZE)
        .contains(&size)
        .then_some(size)
}

/// 32 px icon button with the soft selected fill of the app chrome.
pub fn icon_toggle(
    id: impl Into<ElementId>,
    icon: LucideIcon,
    tip: impl Into<SharedString>,
    checked: bool,
    enabled: bool,
    cx: &App,
) -> Stateful<Div> {
    let dark = Theme::global(cx).is_dark();
    let ink: Hsla = if dark {
        rgb(0xE8_EA_ED)
    } else {
        rgb(0x12_2A_3A)
    }
    .into();
    let accent: Hsla = rgb(0x3A_78_BC).into();
    let (selected, hover): (Hsla, Hsla) = if dark {
        (accent.opacity(0.35), white().opacity(0.08))
    } else {
        (rgb(0xEA_F1_F8).into(), rgb(0xE3_EC_F5).into())
    };
    gpui_kit::div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(32.))
        .rounded(px(4.))
        .border_1()
        .border_color(if checked { accent } else { transparent_black() })
        .when(checked, |button| button.bg(selected))
        .when(!checked && enabled, |button| {
            button.hover(move |style| style.bg(hover))
        })
        .when(!enabled, |button| button.opacity(0.4))
        .tooltip(crate::tooltip::hover(tip))
        .child(Icon::new(icon).size(px(20.)).text_color(ink))
}

#[cfg(test)]
mod tests {
    // `gpui_kit::*` brings its own `test` macro.
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn sizes_are_limited_and_printed_short() {
        assert_eq!(parse_size("26"), Some(26.));
        assert_eq!(parse_size("10,5"), Some(10.5));
        assert_eq!(parse_size("2"), None);
        assert_eq!(size_text(26.), "26");
        assert_eq!(size_text(10.5), "10.5");
    }
}
