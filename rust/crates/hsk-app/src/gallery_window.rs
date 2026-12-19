//! GPUI Fluent / gpui-kit widget gallery — Python `OnFluentGallery` shell.

use std::path::PathBuf;
use std::process::Command;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::Selectable as _;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::alert::Alert;
use gpui_kit::component::button::{Button, ButtonVariants as _, DropdownButton};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::radio::Radio;
use gpui_kit::component::rating::Rating;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::slider::{Slider, SliderState};
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, IconName, TitleBar, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::soft_calendar::{
    CivilDate, POPUP_WIDTH, SoftCalPanel, SoftCalendarModel, WEEKDAYS, month_labels,
};

const TITLEBAR_CONTROLS_W: f32 = 138.;
const GALLERY_EMOJIS: &[&str] = &[
    "😀", "😃", "😄", "😁", "😅", "😂", "🤣", "😊", "😇", "🙂", "😉", "😍", "😘", "😜", "🤔", "😎",
    "🤝", "👍", "👎", "👏", "🙏", "💪", "✅", "❌", "⭐", "🔥", "💡", "📌", "📎", "📝", "📦", "🚀",
    "🎉", "☕", "🍕", "🌈", "☀️",
];
/// Expanded nav width — Python `FluentNavigationWindow`.
const SIDEBAR_W: f32 = 240.;
/// Compact nav width — Python `_NAV_COMPACT_WIDTH`.
const SIDEBAR_COMPACT_W: f32 = 48.;
const NAV_ITEM_H: f32 = 36.;
const NAV_ICON: f32 = 16.;
const NAV_INDICATOR_W: f32 = 3.;
const NAV_INDICATOR_H: f32 = 16.;
pub const WINDOW_TITLE: &str = "Fluent widget gallery - Harrix Swiss Knife";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Apps,
    Basic,
    Text,
    Display,
    Cards,
    Navigation,
    Collections,
    Dialogs,
    Pickers,
    Editors,
    System,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CalTarget {
    Popup,
    Inline,
}

impl Page {
    fn all() -> &'static [Page] {
        &[
            Page::Apps,
            Page::Basic,
            Page::Text,
            Page::Display,
            Page::Cards,
            Page::Navigation,
            Page::Collections,
            Page::Dialogs,
            Page::Pickers,
            Page::Editors,
            Page::System,
        ]
    }

    fn title(self) -> &'static str {
        match self {
            Page::Apps => "Apps chrome",
            Page::Basic => "Basic input",
            Page::Text => "Text and selection",
            Page::Display => "Status and info",
            Page::Cards => "Cards",
            Page::Navigation => "Navigation",
            Page::Collections => "Collections",
            Page::Dialogs => "Dialogs and flyouts",
            Page::Pickers => "Date and time",
            Page::Editors => "Editors",
            Page::System => "System helpers",
        }
    }

    /// Lucide IDs from Python `build_gallery`.
    fn icon(self) -> LucideIcon {
        match self {
            Page::Apps => LucideIcon::AppWindow,
            Page::Basic => LucideIcon::MousePointerClick,
            Page::Text => LucideIcon::TextCursorInput,
            Page::Display => LucideIcon::Info,
            Page::Cards => LucideIcon::LayoutGrid,
            Page::Navigation => LucideIcon::Navigation,
            Page::Collections => LucideIcon::List,
            Page::Dialogs => LucideIcon::MessageSquare,
            Page::Pickers => LucideIcon::Calendar,
            Page::Editors => LucideIcon::Code,
            Page::System => LucideIcon::Monitor,
        }
    }
}

#[derive(Clone, Copy)]
struct Palette {
    window_bg: Hsla,
    titlebar_bg: Hsla,
    sidebar_bg: Hsla,
    content_bg: Hsla,
    tile_bg: Hsla,
    border: Hsla,
    text: Hsla,
    text_secondary: Hsla,
    accent: Hsla,
    hover: Hsla,
    selection: Hsla,
}

impl Palette {
    fn from_dark(dark: bool) -> Self {
        if dark {
            Self {
                window_bg: hexa(0x20_20_20, 0.40),
                titlebar_bg: hexa(0x1C_1C_1C, 0.0),
                sidebar_bg: hexa(0x00_00_00, 0.0),
                content_bg: hexa(0x14_14_14, 0.45),
                tile_bg: hexa(0xFF_FF_FF, 0.06),
                border: hexa(0xFF_FF_FF, 0.08),
                text: hexa(0xFF_FF_FF, 0.94),
                text_secondary: hexa(0xFF_FF_FF, 0.70),
                accent: hexa(0x8F_BB_E0, 1.0),
                hover: hexa(0xFF_FF_FF, 0.08),
                selection: hexa(0x3A_78_BC, 0.35),
            }
        } else {
            Self {
                window_bg: hexa(0xF3_F3_F3, 0.30),
                titlebar_bg: hexa(0xEB_EB_EB, 0.0),
                sidebar_bg: hexa(0xFF_FF_FF, 0.0),
                content_bg: hexa(0xFF_FF_FF, 0.50),
                tile_bg: hexa(0xFF_FF_FF, 0.85),
                border: hexa(0x00_00_00, 0.07),
                text: hexa(0x00_00_00, 0.90),
                text_secondary: hexa(0x00_00_00, 0.62),
                accent: hexa(0x3A_78_BC, 1.0),
                hover: hexa(0xF3_F7_FB, 1.0),
                selection: hexa(0xEA_F1_F8, 1.0),
            }
        }
    }
}

fn hexa(hex: u32, a: f32) -> Hsla {
    let mut c = rgb(hex);
    c.a = a;
    c.into()
}

fn px_f32(v: Pixels) -> f32 {
    f32::from(v)
}

fn apply_theme(dark: bool, cx: &mut App) {
    Theme::change(
        if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        None,
        cx,
    );
    let mut theme = Theme::global(cx).clone();
    theme.background = gpui_kit::transparent_black();
    Theme::global_mut(cx).clone_from(&theme);
    crate::field_chrome::apply_to_theme(cx);
    crate::fonts::apply_ui_font(cx);
}

pub struct GalleryView {
    caption_icon: PathBuf,
    project_root: PathBuf,
    dark: bool,
    page: Page,
    nav_compact: bool,
    check: bool,
    toggle: bool,
    pill: bool,
    switch_on: bool,
    basic_on: bool,
    basic_check: bool,
    radio: bool,
    rating: usize,
    emoji: SharedString,
    emoji_open: bool,
    slider: Entity<SliderState>,
    name_input: Entity<InputState>,
    search_input: Entity<InputState>,
    date_input: Entity<InputState>,
    apps_date_input: Entity<InputState>,
    editor_input: Entity<InputState>,
    sidebar_scroll: ScrollHandle,
    page_scroll: ScrollHandle,
    status: String,
    date_field_date: CivilDate,
    date_popup_open: bool,
    date_popup_cal: SoftCalendarModel,
    inline_cal: SoftCalendarModel,
    date_field_bounds: Bounds<Pixels>,
    _apps_date_sub: Subscription,
}

impl GalleryView {
    fn new(
        caption_icon: PathBuf,
        project_root: PathBuf,
        dark: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        window.on_window_should_close(cx, |_window, _cx| {
            hsk_win::hide_gpui_window(WINDOW_TITLE);
            false
        });
        apply_theme(dark, cx);
        let today = CivilDate::today();
        let apps_date_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("yyyy-MM-dd")
                .default_value(today.format())
        });
        let apps_date_sub =
            cx.subscribe(&apps_date_input, |this, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    if let Some(date) = CivilDate::parse(&input.read(cx).value()) {
                        this.date_field_date = date;
                        this.date_popup_cal.select(date);
                        cx.notify();
                    }
                }
            });
        Self {
            caption_icon,
            project_root,
            dark,
            page: Page::Apps,
            nav_compact: false,
            check: true,
            toggle: false,
            pill: false,
            switch_on: true,
            basic_on: false,
            basic_check: false,
            radio: false,
            rating: 0,
            emoji: "Emoji".into(),
            emoji_open: false,
            slider: cx.new(|_| SliderState::new().default_value(0.)),
            name_input: cx.new(|cx| InputState::new(window, cx).placeholder("Name / amount peer")),
            search_input: cx.new(|cx| InputState::new(window, cx).placeholder("Search…")),
            date_input: cx.new(|cx| InputState::new(window, cx).placeholder("yyyy-MM-dd")),
            apps_date_input,
            editor_input: cx.new(|cx| InputState::new(window, cx).placeholder("Editor text…")),
            sidebar_scroll: ScrollHandle::new(),
            page_scroll: ScrollHandle::new(),
            status: "GPUI gallery · Classic… opens the Python Fluent showcase".into(),
            date_field_date: today,
            date_popup_open: false,
            date_popup_cal: SoftCalendarModel::from_date(today),
            inline_cal: SoftCalendarModel::today(),
            date_field_bounds: Bounds::default(),
            _apps_date_sub: apps_date_sub,
        }
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        self.dark = !self.dark;
        apply_theme(self.dark, cx);
        cx.notify();
    }

    fn toggle_nav(&mut self, cx: &mut Context<Self>) {
        self.nav_compact = !self.nav_compact;
        cx.notify();
    }

    fn launch_classic(&mut self, cx: &mut Context<Self>) {
        match crate::worker::find_python(&self.project_root) {
            Ok(python) => {
                let mut cmd = Command::new(python);
                cmd.arg("-m")
                    .arg("harrix_swiss_knife.fluent.gallery")
                    .current_dir(&self.project_root);
                let src = self.project_root.join("src");
                if src.is_dir() {
                    let existing = std::env::var_os("PYTHONPATH").unwrap_or_default();
                    let mut parts = vec![src.as_os_str().to_os_string()];
                    if !existing.is_empty() {
                        parts.push(existing);
                    }
                    if let Ok(joined) = std::env::join_paths(parts) {
                        cmd.env("PYTHONPATH", joined);
                    }
                }
                match cmd.spawn() {
                    Ok(_) => self.status = "Opened Classic Python Fluent gallery".into(),
                    Err(err) => self.status = format!("Classic launch failed: {err}"),
                }
            }
            Err(err) => self.status = format!("Python not found: {err}"),
        }
        cx.notify();
    }

    fn render_titlebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let content_w = (px_f32(window.viewport_size().width) - TITLEBAR_CONTROLS_W).max(200.);
        let dark = self.dark;
        TitleBar::new()
            .bg(p.titlebar_bg)
            .border_color(gpui_kit::transparent_black())
            .child(
                h_flex()
                    .id("gallery-caption")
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
                    ))
                    .child(crate::caption_chrome::caption_title(
                        "Fluent widget gallery",
                        p.text,
                    ))
                    .child(div().flex_1())
                    .child(
                        div()
                            .flex_shrink_0()
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(
                                Button::new("gallery-classic")
                                    .ghost()
                                    .label("Classic…")
                                    .tooltip("Open the full Python Fluent gallery")
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.launch_classic(cx)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(
                                Button::new("gallery-theme")
                                    .ghost()
                                    .icon(if dark { IconName::Sun } else { IconName::Moon })
                                    .tooltip(if dark {
                                        "Switch to light theme"
                                    } else {
                                        "Switch to dark theme"
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| this.toggle_theme(cx))),
                            ),
                    ),
            )
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let compact = self.nav_compact;
        let sidebar_w = if compact {
            SIDEBAR_COMPACT_W
        } else {
            SIDEBAR_W
        };
        let mut list = v_flex()
            .id("gallery-nav-list")
            .w_full()
            .flex_none()
            .gap_1()
            .px_1()
            .pb_2();
        for page in Page::all() {
            let selected = *page == self.page;
            let page = *page;
            let title = page.title();
            list = list.child(
                h_flex()
                    .id(SharedString::from(title))
                    .relative()
                    .w_full()
                    .h(px(NAV_ITEM_H))
                    .px_2()
                    .gap_2()
                    .items_center()
                    .when(compact, |el| el.justify_center().px_0())
                    .rounded_md()
                    .cursor_pointer()
                    .bg(if selected {
                        p.selection
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .hover(|el| el.bg(p.hover))
                    .when(selected, |el| {
                        el.child(
                            div()
                                .absolute()
                                .left(px(1.))
                                .top(px((NAV_ITEM_H - NAV_INDICATOR_H) / 2.))
                                .w(px(NAV_INDICATOR_W))
                                .h(px(NAV_INDICATOR_H))
                                .rounded_full()
                                .bg(p.accent),
                        )
                    })
                    .child(
                        Icon::new(page.icon())
                            .with_size(px(NAV_ICON))
                            .text_color(p.text)
                            .flex_shrink_0(),
                    )
                    .when(!compact, |el| {
                        el.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .text_sm()
                                .text_color(p.text)
                                .child(title),
                        )
                    })
                    .when(compact, |el| {
                        el.tooltip(move |window, cx| Tooltip::new(title).build(window, cx))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = page;
                        this.date_popup_open = false;
                        this.page_scroll.set_offset(point(px(0.), px(0.)));
                        cx.notify();
                    })),
            );
        }
        v_flex()
            .id("gallery-sidebar")
            .w(px(sidebar_w))
            .flex_shrink_0()
            .h_full()
            .overflow_hidden()
            .border_r_1()
            .border_color(p.border)
            .bg(p.sidebar_bg)
            .child(
                div().flex_shrink_0().px_1().pt_1().child(
                    Button::new("gallery-nav-toggle")
                        .ghost()
                        .icon(IconName::Menu)
                        .tooltip("Toggle navigation")
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_nav(cx))),
                ),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(
                        div()
                            .id("gallery-nav-scroll")
                            .size_full()
                            .flex()
                            .flex_col()
                            .overflow_y_scroll()
                            .track_scroll(&self.sidebar_scroll)
                            .child(list),
                    )
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .child(Scrollbar::vertical(&self.sidebar_scroll)),
                    ),
            )
    }

    fn section_title(title: &'static str, p: &Palette) -> impl IntoElement {
        div()
            .text_sm()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.text)
            .child(title)
    }

    fn card(p: &Palette, child: impl IntoElement) -> impl IntoElement {
        div()
            .w_full()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .child(child)
    }

    fn basic_copy_paste_menu(
        menu: PopupMenu,
        _: &mut Window,
        _: &mut Context<PopupMenu>,
    ) -> PopupMenu {
        menu.item(PopupMenuItem::new("Copy").icon(LucideIcon::Copy))
            .item(PopupMenuItem::new("Paste").icon(LucideIcon::Clipboard))
    }

    fn render_basic_emoji_grid(view: Entity<Self>, hover: Hsla) -> AnyElement {
        let mut cells = Vec::with_capacity(GALLERY_EMOJIS.len());
        for (index, glyph) in GALLERY_EMOJIS.iter().enumerate() {
            let view = view.clone();
            let glyph = *glyph;
            cells.push(
                div()
                    .id(("b-emoji-cell", index))
                    .w(px(36.))
                    .h(px(36.))
                    .rounded(px(4.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|el| el.bg(hover))
                    .on_click(move |_, _, cx| {
                        view.update(cx, |this, cx| {
                            this.emoji = glyph.into();
                            this.emoji_open = false;
                            cx.notify();
                        });
                    })
                    .child(glyph)
                    .into_any_element(),
            );
        }
        h_flex()
            .w(px(288.))
            .flex_wrap()
            .gap_1()
            .children(cells)
            .into_any_element()
    }

    fn render_basic_buttons(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let hover = p.hover;
        let buttons = [
            Button::new("b-std").label("Standard").into_any_element(),
            Button::new("b-acc")
                .primary()
                .label("Accent")
                .icon(IconName::Check)
                .into_any_element(),
            Button::new("b-ghost")
                .ghost()
                .label("Subtle")
                .into_any_element(),
            Button::new("b-pill")
                .label("Pill")
                .rounded(px(16.))
                .when(self.pill, |button| button.primary())
                .selected(self.pill)
                .toggled(self.pill)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.pill = !this.pill;
                    cx.notify();
                }))
                .into_any_element(),
            Button::new("b-toggle")
                .label("Toggle")
                .when(self.toggle, |button| button.primary())
                .selected(self.toggle)
                .toggled(self.toggle)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle = !this.toggle;
                    cx.notify();
                }))
                .into_any_element(),
            Button::new("b-link")
                .link()
                .label("Hyperlink")
                .on_click(|_, _, cx| cx.open_url("https://github.com"))
                .into_any_element(),
            Button::new("b-dd")
                .label("Drop-down")
                .dropdown_caret(true)
                .dropdown_menu(Self::basic_copy_paste_menu)
                .into_any_element(),
            DropdownButton::new("b-split")
                .button(
                    Button::new("b-split-main")
                        .label("Split")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.status = "Split action".into();
                            cx.notify();
                        })),
                )
                .dropdown_menu(Self::basic_copy_paste_menu)
                .into_any_element(),
            Button::new("b-icon")
                .ghost()
                .icon(LucideIcon::Settings)
                .tooltip("Settings")
                .into_any_element(),
            Button::new("b-tool")
                .ghost()
                .label("Tool")
                .icon(LucideIcon::Wrench)
                .into_any_element(),
            Clipboard::new("b-copy")
                .label("Copy")
                .value("copied text")
                .with_size(gpui_kit::component::Size::Medium)
                .into_any_element(),
            Popover::new("b-emoji")
                .open(self.emoji_open)
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.emoji_open = *open;
                    cx.notify();
                }))
                .trigger(Button::new("b-emoji-btn").label(self.emoji.clone()))
                .content(move |_, _, _| Self::render_basic_emoji_grid(view.clone(), hover))
                .into_any_element(),
        ];
        h_flex()
            .gap_3()
            .flex_wrap()
            .children(buttons)
            .into_any_element()
    }

    fn render_basic_toggles(&self, cx: &mut Context<Self>) -> AnyElement {
        h_flex()
            .gap_3()
            .items_center()
            .children([
                Switch::new("b-sw")
                    .checked(self.basic_on)
                    .label(if self.basic_on { "On" } else { "Off" })
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.basic_on = *checked;
                        cx.notify();
                    }))
                    .into_any_element(),
                Checkbox::new("b-cb")
                    .label("Check box")
                    .checked(self.basic_check)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.basic_check = *checked;
                        cx.notify();
                    }))
                    .into_any_element(),
                Radio::new("b-radio")
                    .label("Radio")
                    .checked(self.radio)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.radio = true;
                        cx.notify();
                    }))
                    .into_any_element(),
            ])
            .into_any_element()
    }

    fn render_basic_rating_slider(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        h_flex()
            .gap_4()
            .items_center()
            .children([
                Rating::new("b-rating")
                    .value(self.rating)
                    .color(p.accent)
                    .on_click(cx.listener(|this, value: &usize, _, cx| {
                        // gpui-kit decrements when a filled star is clicked; Python
                        // `FluentRatingControl` clears when the current star is clicked.
                        this.rating = if *value < this.rating {
                            let star = *value + 1;
                            if star == this.rating { 0 } else { star }
                        } else {
                            *value
                        };
                        cx.notify();
                    }))
                    .into_any_element(),
                div()
                    .w(px(160.))
                    .child(Slider::new(&self.slider))
                    .into_any_element(),
            ])
            .into_any_element()
    }

    fn render_basic_page(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        v_flex()
            .w_full()
            .gap_4()
            .children([
                Self::section_title("Buttons", p).into_any_element(),
                self.render_basic_buttons(p, cx),
                Self::section_title("Toggles", p).into_any_element(),
                self.render_basic_toggles(cx),
                Self::section_title("Rating and slider", p).into_any_element(),
                self.render_basic_rating_slider(p, cx),
            ])
            .into_any_element()
    }

    fn render_page(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let title = self.page.title();
        let mut body = v_flex()
            .id("gallery-page-body")
            .w_full()
            .flex_none()
            .gap_4()
            .p_4()
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(title),
            );

        match self.page {
            Page::Apps => {
                body = body
                    .child(Self::section_title("Note", &p))
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child(
                                "Soft-blue tracker chrome (ui_chrome) as used by finance / food / habits / fitness.",
                            ),
                    )
                    .child(Self::section_title("Tracker buttons", &p))
                    .child(Self::card(
                        &p,
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .child(Button::new("g-add").primary().label("Add").icon(IconName::Plus))
                            .child(Button::new("g-primary").primary().label("Primary"))
                            .child(Button::new("g-secondary").secondary().label("Secondary"))
                            .child(Button::new("g-idle").label("Idle / Cancel"))
                            .child(Button::new("g-ok").success().label("Success"))
                            .child(Button::new("g-del").danger().label("Danger")),
                    ))
                    .child(Self::section_title("Date field (SoftCalendar popup)", &p))
                    .child(Self::card(
                        &p,
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                crate::field_chrome::wrap(
                                    &self.name_input,
                                    window,
                                    cx,
                                    Input::new(&self.name_input).w(px(220.)),
                                ),
                            )
                            .child(self.render_date_field(&p, window, cx)),
                    ))
                    .child(Self::section_title("SoftCalendar (inline)", &p))
                    .child(self.render_soft_calendar(CalTarget::Inline, &p, cx))
                    .child(Self::section_title("Form chrome", &p))
                    .child(Self::card(
                        &p,
                        h_flex()
                            .gap_3()
                            .items_center()
                            .child(
                                Checkbox::new("g-check")
                                    .label("Include archived")
                                    .checked(self.check)
                                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                        this.check = *checked;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Switch::new("g-switch")
                                    .label("This month")
                                    .checked(self.switch_on)
                                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                        this.switch_on = *checked;
                                        cx.notify();
                                    })),
                            ),
                    ))
                    .child(Self::section_title("Drop zone", &p))
                    .child(
                        div()
                            .w_full()
                            .h(px(88.))
                            .rounded_lg()
                            .border_1()
                            .border_color(p.accent)
                            .items_center()
                            .justify_center()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child("Drop files here"),
                    );
            }
            Page::Basic => {
                body = body.child(self.render_basic_page(&p, cx));
            }
            Page::Text => {
                body = body
                    .child(Self::section_title("Text boxes", &p))
                    .child(Self::card(
                        &p,
                        v_flex()
                            .gap_2()
                            .child(crate::field_chrome::wrap_fill(
                                &self.name_input,
                                window,
                                cx,
                                Input::new(&self.name_input),
                            ))
                            .child(crate::field_chrome::wrap_fill(
                                &self.search_input,
                                window,
                                cx,
                                Input::new(&self.search_input),
                            )),
                    ));
            }
            Page::Display => {
                body = body
                    .child(Self::section_title("Tags", &p))
                    .child(Self::card(
                        &p,
                        h_flex()
                            .gap_2()
                            .child(Tag::new().child("Neutral"))
                            .child(Tag::success().child("Success"))
                            .child(Tag::warning().child("Warning"))
                            .child(Tag::danger().child("Error")),
                    ))
                    .child(Self::section_title("Progress", &p))
                    .child(Self::card(
                        &p,
                        v_flex()
                            .gap_3()
                            .child(div().w(px(240.)).child(Progress::new("g-bar").value(40.)))
                            .child(Spinner::new())
                            .child(Skeleton::new().h(px(16.)).w(px(180.))),
                    ))
                    .child(Self::section_title("Info bars", &p))
                    .child(Alert::info("g-info", "Informational message"))
                    .child(Alert::success("g-okbar", "Done"))
                    .child(Alert::warning("g-warn", "Check settings"))
                    .child(Alert::error("g-err", "Something failed"));
            }
            Page::Cards => {
                body = body.child(Self::section_title("Command cards", &p));
                for i in 1..=4 {
                    body = body.child(Self::card(
                        &p,
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(format!("Command {i}")),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .child("Short description of what it does"),
                            ),
                    ));
                }
            }
            Page::Navigation => {
                body = body
                    .child(Self::section_title("Breadcrumb", &p))
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child("Home  /  Documents  /  Notes"),
                    )
                    .child(Self::section_title("Tabs", &p))
                    .child(Self::card(
                        &p,
                        h_flex()
                            .gap_2()
                            .child(Button::new("tab-all").primary().label("All"))
                            .child(Button::new("tab-unread").ghost().label("Unread"))
                            .child(Button::new("tab-flagged").ghost().label("Flagged")),
                    ));
            }
            Page::Collections => {
                body = body.child(Self::section_title("List", &p));
                for name in ["Income", "Expense", "Transfer", "Exchange"] {
                    let selected = name == "Expense";
                    body = body.child(
                        div()
                            .w_full()
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(if selected { p.selection } else { p.tile_bg })
                            .border_1()
                            .border_color(p.border)
                            .text_sm()
                            .child(name),
                    );
                }
            }
            Page::Dialogs => {
                body = body
                    .child(Self::section_title("Dialogs", &p))
                    .child(Self::card(
                        &p,
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .child(Button::new("d-msg").label("Message"))
                            .child(Button::new("d-in").label("Input"))
                            .child(Button::new("d-ok").primary().label("Confirm")),
                    ))
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child(
                                "Python Fluent dialogs stay available via Classic…. This page shows the GPUI button chrome.",
                            ),
                    );
            }
            Page::Pickers => {
                body = body
                    .child(Self::section_title("Date field", &p))
                    .child(Self::card(
                        &p,
                        crate::field_chrome::wrap(
                            &self.date_input,
                            window,
                            cx,
                            Input::new(&self.date_input).w(px(160.)),
                        ),
                    ));
            }
            Page::Editors => {
                body = body
                    .child(Self::section_title("Plain text", &p))
                    .child(Self::card(
                        &p,
                        crate::field_chrome::wrap_fill(
                            &self.editor_input,
                            window,
                            cx,
                            Input::new(&self.editor_input).h(px(120.)),
                        ),
                    ));
            }
            Page::System => {
                body = body
                    .child(Self::section_title("Note", &p))
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child(
                                "Screen capture / blur live in the Python gallery. Use Classic… for that page.",
                            ),
                    )
                    .child(
                        Button::new("sys-classic")
                            .primary()
                            .label("Open Classic Python gallery")
                            .on_click(cx.listener(|this, _, _, cx| this.launch_classic(cx))),
                    );
            }
        }

        div()
            .id("gallery-page")
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .child(
                div()
                    .id("gallery-page-scroll")
                    .size_full()
                    .flex()
                    .flex_col()
                    .overflow_y_scroll()
                    .track_scroll(&self.page_scroll)
                    .bg(p.content_bg)
                    .child(body),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .child(Scrollbar::vertical(&self.page_scroll)),
            )
            .into_any_element()
    }

    fn cal_model(&self, target: CalTarget) -> SoftCalendarModel {
        match target {
            CalTarget::Popup => self.date_popup_cal,
            CalTarget::Inline => self.inline_cal,
        }
    }

    fn cal_model_mut(&mut self, target: CalTarget) -> &mut SoftCalendarModel {
        match target {
            CalTarget::Popup => &mut self.date_popup_cal,
            CalTarget::Inline => &mut self.inline_cal,
        }
    }

    fn toggle_date_popup(&mut self, cx: &mut Context<Self>) {
        if self.date_popup_open {
            self.date_popup_open = false;
        } else {
            if let Some(date) = CivilDate::parse(&self.apps_date_input.read(cx).value()) {
                self.date_field_date = date;
            }
            self.date_popup_cal = SoftCalendarModel::from_date(self.date_field_date);
            self.date_popup_open = true;
        }
        cx.notify();
    }

    fn apply_popup_date(&mut self, date: CivilDate, window: &mut Window, cx: &mut Context<Self>) {
        self.date_field_date = date;
        self.date_popup_cal.select(date);
        self.apps_date_input.update(cx, |state, cx| {
            state.set_value(date.format(), window, cx);
        });
        self.date_popup_open = false;
        cx.notify();
    }

    fn render_date_field(
        &self,
        p: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entity = cx.entity();
        let calendar_icon = div()
            .id("apps-date-cal-icon")
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, _, cx| this.toggle_date_popup(cx)))
            .child(
                Icon::new(LucideIcon::Calendar)
                    .with_size(px(14.))
                    .text_color(p.accent),
            );
        let chevron = div()
            .id("apps-date-chevron")
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, _, cx| this.toggle_date_popup(cx)))
            .child(
                Icon::new(LucideIcon::ChevronDown)
                    .with_size(px(12.))
                    .text_color(p.text_secondary),
            );
        div()
            .id("apps-date-field")
            .relative()
            .flex_shrink_0()
            .on_prepaint(move |bounds, _, cx| {
                entity.update(cx, |this, _| this.date_field_bounds = bounds);
            })
            .child(crate::field_chrome::wrap(
                &self.apps_date_input,
                window,
                cx,
                Input::new(&self.apps_date_input)
                    .w(px(176.))
                    .prefix(calendar_icon)
                    .suffix(chevron),
            ))
    }

    fn render_date_popup(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let position = point(
            self.date_field_bounds.origin.x,
            self.date_field_bounds.bottom() + px(4.),
        );
        deferred(
            anchored()
                .position(position)
                .snap_to_window_with_margin(px(8.))
                .child(
                    div()
                        .id("apps-date-popup")
                        .occlude()
                        .on_mouse_down_out(cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                            if !this.date_field_bounds.contains(&ev.position) {
                                this.date_popup_open = false;
                                cx.notify();
                            }
                        }))
                        .child(self.render_soft_calendar(CalTarget::Popup, p, cx)),
                ),
        )
        .with_priority(gpui_kit::base::POPUP_PRIORITY)
    }

    fn render_soft_calendar(
        &self,
        target: CalTarget,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let model = self.cal_model(target);
        let today = CivilDate::today();
        let surface = if self.dark {
            hexa(0x2A_2A_2A, 1.0)
        } else {
            hexa(0xFF_FF_FF, 1.0)
        };
        let outside = if self.dark {
            hexa(0x7A_7A_7A, 1.0)
        } else {
            hexa(0xBF_BF_BF, 1.0)
        };
        let panel_border = if self.dark {
            hexa(0xFF_FF_FF, 0.12)
        } else {
            hexa(0xE8_E8_E8, 1.0)
        };
        let hairline = if self.dark {
            hexa(0xFF_FF_FF, 0.08)
        } else {
            hexa(0xF0_F0_F0, 1.0)
        };
        let weekday = p.text_secondary;
        let selected_fill = surface;
        let kind = match target {
            CalTarget::Popup => "popup",
            CalTarget::Inline => "inline",
        };

        let mut header = h_flex()
            .w_full()
            .h(px(44.))
            .px_2()
            .gap_0p5()
            .items_center()
            .child(Self::cal_nav_button(
                format!("{kind}-prev-year"),
                LucideIcon::ChevronsLeft,
                p,
                cx.listener(move |this, _, _, cx| {
                    this.cal_model_mut(target).prev_jump();
                    cx.notify();
                }),
            ));
        if model.panel == SoftCalPanel::Day {
            header = header.child(Self::cal_nav_button(
                format!("{kind}-prev-month"),
                LucideIcon::ChevronLeft,
                p,
                cx.listener(move |this, _, _, cx| {
                    this.cal_model_mut(target).shift_months(-1);
                    cx.notify();
                }),
            ));
        }
        header = header.child(
            h_flex()
                .flex_1()
                .min_w_0()
                .justify_center()
                .items_center()
                .gap_0()
                .when(model.panel == SoftCalPanel::Day, |el| {
                    el.child(Self::cal_title_chip(
                        format!("{kind}-title-month"),
                        model.title_month(),
                        p,
                        cx.listener(move |this, _, _, cx| {
                            this.cal_model_mut(target).open_month_pick();
                            cx.notify();
                        }),
                    ))
                })
                .child(Self::cal_title_chip(
                    format!("{kind}-title-year"),
                    model.title_year(),
                    p,
                    cx.listener(move |this, _, _, cx| {
                        this.cal_model_mut(target).open_year_pick();
                        cx.notify();
                    }),
                )),
        );
        if model.panel == SoftCalPanel::Day {
            header = header.child(Self::cal_nav_button(
                format!("{kind}-next-month"),
                LucideIcon::ChevronRight,
                p,
                cx.listener(move |this, _, _, cx| {
                    this.cal_model_mut(target).shift_months(1);
                    cx.notify();
                }),
            ));
        }
        header = header.child(Self::cal_nav_button(
            format!("{kind}-next-year"),
            LucideIcon::ChevronsRight,
            p,
            cx.listener(move |this, _, _, cx| {
                this.cal_model_mut(target).next_jump();
                cx.notify();
            }),
        ));

        let body = match model.panel {
            SoftCalPanel::Day => {
                let weeks = model.weeks();
                let mut grid =
                    v_flex()
                        .w_full()
                        .child(h_flex().w_full().h(px(28.)).items_center().children(
                            WEEKDAYS.iter().map(|label| {
                                div()
                                    .flex_1()
                                    .text_xs()
                                    .text_color(weekday)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(*label)
                            }),
                        ));
                for (week_i, week) in weeks.iter().enumerate() {
                    let mut row = h_flex().w_full().h(px(36.));
                    for (day_i, date) in week.iter().copied().enumerate() {
                        let in_month =
                            date.month == model.view_month && date.year == model.view_year;
                        let selected = date == model.selected;
                        let is_today = date == today;
                        let text_color = if selected {
                            p.text
                        } else if is_today {
                            p.accent
                        } else if in_month {
                            p.text
                        } else {
                            outside
                        };
                        row = row.child(
                            div()
                                .id((kind, week_i * 7 + day_i))
                                .flex_1()
                                .h_full()
                                .p(px(3.))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    if target == CalTarget::Popup {
                                        this.apply_popup_date(date, window, cx);
                                    } else {
                                        this.cal_model_mut(target).select(date);
                                        cx.notify();
                                    }
                                }))
                                .child(
                                    div()
                                        .size_full()
                                        .rounded(px(4.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_sm()
                                        .text_color(text_color)
                                        .when(selected, |el| {
                                            el.border_1().border_color(p.accent).bg(selected_fill)
                                        })
                                        .when(!selected && is_today, |el| el.bg(p.selection))
                                        .when(!selected && !is_today, |el| {
                                            el.hover(|el| el.bg(p.hover))
                                        })
                                        .child(date.day.to_string()),
                                ),
                        );
                    }
                    grid = grid.child(row);
                }
                grid.into_any_element()
            }
            SoftCalPanel::Month => {
                let mut grid = v_flex().w_full().px_2().py_3().gap_3();
                for row_i in 0..4 {
                    let mut row = h_flex().w_full().gap_2();
                    for col_i in 0..3 {
                        let month = (row_i * 3 + col_i + 1) as u32;
                        let label = month_labels()[(month - 1) as usize];
                        let selected =
                            month == model.view_month && model.month_pick_year == model.view_year;
                        let is_current =
                            month == today.month && model.month_pick_year == today.year;
                        row = row.child(
                            div()
                                .id((kind, 100 + month as usize))
                                .flex_1()
                                .h(px(40.))
                                .rounded(px(4.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .text_sm()
                                .text_color(if selected {
                                    p.text
                                } else if is_current {
                                    p.accent
                                } else {
                                    p.text
                                })
                                .when(selected, |el| {
                                    el.border_1().border_color(p.accent).bg(selected_fill)
                                })
                                .when(!selected && is_current, |el| el.bg(p.selection))
                                .when(!selected && !is_current, |el| el.hover(|el| el.bg(p.hover)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.cal_model_mut(target).pick_month(month);
                                    cx.notify();
                                }))
                                .child(label),
                        );
                    }
                    grid = grid.child(row);
                }
                grid.into_any_element()
            }
            SoftCalPanel::Year => {
                let years = model.year_panel_years();
                let mut grid = v_flex().w_full().px_2().py_3().gap_3();
                for row_i in 0..4 {
                    let mut row = h_flex().w_full().gap_2();
                    for col_i in 0..3 {
                        let year = years[row_i * 3 + col_i];
                        let muted = year < model.decade_start || year >= model.decade_start + 10;
                        let selected = year == model.view_year;
                        let is_current = year == today.year;
                        row = row.child(
                            div()
                                .id((kind, 200 + (year - model.decade_start + 1) as usize))
                                .flex_1()
                                .h(px(40.))
                                .rounded(px(4.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .text_sm()
                                .text_color(if selected {
                                    p.text
                                } else if is_current {
                                    p.accent
                                } else if muted {
                                    outside
                                } else {
                                    p.text
                                })
                                .when(selected, |el| {
                                    el.border_1().border_color(p.accent).bg(selected_fill)
                                })
                                .when(!selected && is_current, |el| el.bg(p.selection))
                                .when(!selected && !is_current, |el| el.hover(|el| el.bg(p.hover)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.cal_model_mut(target).pick_year(year);
                                    cx.notify();
                                }))
                                .child(year.to_string()),
                        );
                    }
                    grid = grid.child(row);
                }
                grid.into_any_element()
            }
        };

        v_flex()
            .id(format!("soft-calendar-{kind}"))
            .w(px(POPUP_WIDTH))
            .flex_shrink_0()
            .rounded(px(8.))
            .border_1()
            .border_color(panel_border)
            .bg(surface)
            .overflow_hidden()
            .child(header)
            .child(div().w_full().h(px(1.)).bg(hairline))
            .child(body)
            .child(div().w_full().h(px(1.)).bg(hairline))
            .child(
                h_flex()
                    .w_full()
                    .h(px(36.))
                    .px_1()
                    .items_center()
                    .child(Self::cal_footer_button(
                        format!("{kind}-yesterday"),
                        "Yesterday",
                        p,
                        cx.listener(move |this, _, window, cx| {
                            let date = CivilDate::today().add_days(-1);
                            if target == CalTarget::Popup {
                                this.apply_popup_date(date, window, cx);
                            } else {
                                this.cal_model_mut(target).select_yesterday();
                                cx.notify();
                            }
                        }),
                    ))
                    .child(Self::cal_footer_button(
                        format!("{kind}-today"),
                        "Today",
                        p,
                        cx.listener(move |this, _, window, cx| {
                            let date = CivilDate::today();
                            if target == CalTarget::Popup {
                                this.apply_popup_date(date, window, cx);
                            } else {
                                this.cal_model_mut(target).select_today();
                                cx.notify();
                            }
                        }),
                    ))
                    .child(Self::cal_footer_button(
                        format!("{kind}-plus"),
                        "+1 day",
                        p,
                        cx.listener(move |this, _, window, cx| {
                            let date = this.cal_model(target).selected.add_days(1);
                            if target == CalTarget::Popup {
                                this.apply_popup_date(date, window, cx);
                            } else {
                                this.cal_model_mut(target).shift_selected(1);
                                cx.notify();
                            }
                        }),
                    ))
                    .child(Self::cal_footer_button(
                        format!("{kind}-minus"),
                        "-1 day",
                        p,
                        cx.listener(move |this, _, window, cx| {
                            let date = this.cal_model(target).selected.add_days(-1);
                            if target == CalTarget::Popup {
                                this.apply_popup_date(date, window, cx);
                            } else {
                                this.cal_model_mut(target).shift_selected(-1);
                                cx.notify();
                            }
                        }),
                    )),
            )
    }

    fn cal_nav_button(
        id: impl Into<ElementId>,
        icon: LucideIcon,
        p: &Palette,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .w(px(28.))
            .h(px(28.))
            .rounded(px(4.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|el| el.bg(p.hover))
            .on_click(on_click)
            .child(
                Icon::new(icon)
                    .with_size(px(16.))
                    .text_color(p.text_secondary),
            )
    }

    fn cal_title_chip(
        id: impl Into<ElementId>,
        label: String,
        p: &Palette,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .px_1p5()
            .py_0p5()
            .rounded(px(4.))
            .cursor_pointer()
            .font_weight(FontWeight::BOLD)
            .text_sm()
            .text_color(p.text)
            .hover(|el| el.bg(p.hover))
            .on_click(on_click)
            .child(label)
    }

    fn cal_footer_button(
        id: impl Into<ElementId>,
        label: &'static str,
        p: &Palette,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .flex_1()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(p.accent)
            .hover(|el| el.bg(p.hover).text_color(p.text))
            .on_click(on_click)
            .child(label)
    }
}

impl Render for GalleryView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let status = self.status.clone();
        v_flex()
            .id("gallery-root")
            .size_full()
            .bg(p.window_bg)
            .text_color(p.text)
            .child(self.render_titlebar(window, cx))
            .child(
                h_flex()
                    .id("gallery-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(self.render_sidebar(cx))
                    .child(self.render_page(window, cx)),
            )
            .child(
                h_flex()
                    .flex_shrink_0()
                    .px_4()
                    .py_2()
                    .border_t_1()
                    .border_color(p.border)
                    .bg(p.titlebar_bg)
                    .child(div().text_xs().text_color(p.text_secondary).child(status)),
            )
            .when(self.date_popup_open && self.page == Page::Apps, |el| {
                el.child(self.render_date_popup(&p, cx))
            })
    }
}

pub fn open_gallery_window(
    dark: bool,
    icon_path: PathBuf,
    project_root: PathBuf,
    cx: &mut App,
) -> Task<anyhow::Result<AnyWindowHandle>> {
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(crate::window_placement::app_window_bounds(cx));
    options.window_background = WindowBackgroundAppearance::MicaBackdrop;
    options.window_min_size = Some(size(px(900.), px(600.)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        if icon_path.is_file() {
            let _ = hsk_win::apply_window_icons(Some(icon_path.as_path()));
        }
        let caption_icon = crate::caption_chrome::caption_icon_path(&icon_path);
        cx.new(|cx| GalleryView::new(caption_icon, project_root, dark, window, cx))
    });
    cx.spawn(async move |_| {
        let (handle, _view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        Ok(handle)
    })
}
