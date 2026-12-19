//! GPUI Fluent / gpui-kit widget gallery — Python `OnFluentGallery` shell.

use std::path::PathBuf;
use std::process::Command;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::alert::Alert;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::progress::Progress;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::slider::{Slider, SliderState};
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::{h_flex, v_flex, Icon, IconName, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

const TITLEBAR_CONTROLS_W: f32 = 138.;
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
    switch_on: bool,
    slider: Entity<SliderState>,
    name_input: Entity<InputState>,
    search_input: Entity<InputState>,
    date_input: Entity<InputState>,
    editor_input: Entity<InputState>,
    sidebar_scroll: ScrollHandle,
    page_scroll: ScrollHandle,
    status: String,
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
        Self {
            caption_icon,
            project_root,
            dark,
            page: Page::Apps,
            nav_compact: false,
            check: true,
            toggle: false,
            switch_on: true,
            slider: cx.new(|_| SliderState::new().default_value(40.)),
            name_input: cx.new(|cx| InputState::new(window, cx).placeholder("Name / amount peer")),
            search_input: cx.new(|cx| InputState::new(window, cx).placeholder("Search…")),
            date_input: cx.new(|cx| InputState::new(window, cx).placeholder("yyyy-MM-dd")),
            editor_input: cx.new(|cx| InputState::new(window, cx).placeholder("Editor text…")),
            sidebar_scroll: ScrollHandle::new(),
            page_scroll: ScrollHandle::new(),
            status: "GPUI gallery · Classic… opens the Python Fluent showcase".into(),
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
                    .child(Self::section_title("Date / name fields", &p))
                    .child(Self::card(
                        &p,
                        h_flex()
                            .gap_2()
                            .child(
                                crate::field_chrome::wrap(
                                    &self.name_input,
                                    window,
                                    cx,
                                    Input::new(&self.name_input).w(px(220.)),
                                ),
                            )
                            .child(
                                crate::field_chrome::wrap(
                                    &self.date_input,
                                    window,
                                    cx,
                                    Input::new(&self.date_input).w(px(140.)),
                                ),
                            ),
                    ))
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
                body = body
                    .child(Self::section_title("Buttons", &p))
                    .child(Self::card(
                        &p,
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .child(Button::new("b-std").label("Standard"))
                            .child(
                                Button::new("b-acc")
                                    .primary()
                                    .label("Accent")
                                    .icon(IconName::Check),
                            )
                            .child(Button::new("b-ghost").ghost().label("Subtle"))
                            .child(
                                Button::new("b-icon")
                                    .icon(IconName::Settings)
                                    .tooltip("Settings"),
                            )
                            .child(
                                Button::new("b-toggle")
                                    .label(if self.toggle { "Toggle on" } else { "Toggle" })
                                    .toggled(self.toggle)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle = !this.toggle;
                                        cx.notify();
                                    })),
                            ),
                    ))
                    .child(Self::section_title("Toggles", &p))
                    .child(Self::card(
                        &p,
                        h_flex()
                            .gap_3()
                            .child(Switch::new("b-sw").checked(self.switch_on).on_click(
                                cx.listener(|this, checked: &bool, _, cx| {
                                    this.switch_on = *checked;
                                    cx.notify();
                                }),
                            ))
                            .child(
                                Checkbox::new("b-cb")
                                    .label("Check box")
                                    .checked(self.check)
                                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                        this.check = *checked;
                                        cx.notify();
                                    })),
                            ),
                    ))
                    .child(Self::section_title("Slider", &p))
                    .child(Self::card(
                        &p,
                        div().w(px(240.)).child(Slider::new(&self.slider)),
                    ));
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
