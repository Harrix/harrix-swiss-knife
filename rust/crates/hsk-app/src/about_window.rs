//! GPUI About window — Python `OnAboutDialog` / `FluentAboutDialog` parity.

use std::path::{Path, PathBuf};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::link::Link;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::IconName;

use crate::identity_menu::{div, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

pub const WINDOW_TITLE: &str = "About - Harrix Swiss Knife";
const LOGO_PX: f32 = 96.;
const TITLE_PX: f32 = 31.;
const GITHUB_URL: &str = "https://github.com/harrix/harrix-swiss-knife";
const APP_NAME: &str = "Harrix Swiss Knife";
const AUTHOR: &str = "Anton Sergienko (Harrix)";
const LICENSE: &str = "MIT License";
const DESCRIPTION: &str = "A multifunctional tool for developers.\nIncludes a rich set of utilities for working with files, images,\nPython code, and more.";

#[derive(Clone, Copy)]
struct Palette {
    window_bg: Hsla,
    titlebar_bg: Hsla,
    border: Hsla,
    text: Hsla,
    text_secondary: Hsla,
    accent: Hsla,
}

impl Palette {
    fn from_dark(dark: bool) -> Self {
        if dark {
            Self {
                window_bg: hexa(0x20_20_20, 0.40),
                titlebar_bg: hexa(0x1C_1C_1C, 0.0),
                border: hexa(0xFF_FF_FF, 0.08),
                text: hexa(0xFF_FF_FF, 0.94),
                text_secondary: hexa(0xFF_FF_FF, 0.70),
                accent: hexa(0x8F_BB_E0, 1.0),
            }
        } else {
            Self {
                window_bg: hexa(0xF3_F3_F3, 0.30),
                titlebar_bg: hexa(0xEB_EB_EB, 0.0),
                border: hexa(0x00_00_00, 0.07),
                text: hexa(0x00_00_00, 0.90),
                text_secondary: hexa(0x00_00_00, 0.62),
                accent: hexa(0x3A_78_BC, 1.0),
            }
        }
    }
}

fn hexa(hex: u32, a: f32) -> Hsla {
    let mut c = rgb(hex);
    c.a = a;
    c.into()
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
    // Root paints theme background under the window; keep it clear for Mica.
    Theme::update(cx, |theme| {
        theme.background = gpui_kit::transparent_black();
    });
    crate::field_chrome::apply_to_theme(cx);
    crate::fonts::apply_ui_font(cx);
}

/// Read `[project] version` from `pyproject.toml`, matching Python `OnAboutDialog`.
pub fn version_from_pyproject(project_root: &Path) -> String {
    let Ok(text) = std::fs::read_to_string(project_root.join("pyproject.toml")) else {
        return "Unknown".into();
    };
    let mut in_project = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_project = t == "[project]";
            continue;
        }
        if in_project {
            if let Some(rest) = t.strip_prefix("version") {
                if let Some((_, value)) = rest.split_once('=') {
                    let v = value.trim().trim_matches('"').trim_matches('\'');
                    if !v.is_empty() {
                        return v.to_string();
                    }
                }
            }
        }
    }
    "Unknown".into()
}

fn clipboard_text(version: &str) -> String {
    format!(
        "{APP_NAME}\n\nVersion: {version}\n\n{}\n\nAuthor: {AUTHOR}\nLicense: {LICENSE}\nGitHub: {GITHUB_URL}\n",
        DESCRIPTION.trim()
    )
}

pub struct AboutView {
    caption_icon: PathBuf,
    logo: PathBuf,
    dark: bool,
    version: String,
    copy_status: String,
}

impl AboutView {
    fn new(
        caption_icon: PathBuf,
        logo: PathBuf,
        dark: bool,
        version: String,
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
            logo,
            dark,
            version,
            copy_status: String::new(),
        }
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn copy_about(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(clipboard_text(&self.version)));
        self.copy_status = "Copied to clipboard".into();
        cx.notify();
    }

    fn render_titlebar(&self, window: &Window) -> impl IntoElement {
        let p = self.palette();
        crate::caption_chrome::caption_title_bar()
            .window_controls(false)
            .h(px(crate::caption_chrome::CAPTION_ROW_PX))
            .bg(p.titlebar_bg)
            .border_color(gpui_kit::transparent_black())
            .child(
                h_flex()
                    .id("about-caption")
                    .h_full()
                    .w_full()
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
                    .child(crate::caption_chrome::caption_title("About", p.text))
                    .child(div().flex_1())
                    .child(crate::dialog_chrome::close_button()),
            )
    }
}

impl Render for AboutView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl AboutView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.palette();
        let logo = self.logo.clone();
        let version = self.version.clone();
        let copy_status = self.copy_status.clone();

        v_flex()
            .id("about-root")
            .size_full()
            .bg(p.window_bg)
            .text_color(p.text)
            .child(self.render_titlebar(window))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .items_center()
                    .px_6()
                    .pt_5()
                    .pb_3()
                    .gap_2()
                    .child(
                        div()
                            .size(px(LOGO_PX + 8.))
                            .items_center()
                            .justify_center()
                            .when(logo.is_file(), |el| {
                                el.child(img(logo).size(px(LOGO_PX)).object_fit(ObjectFit::Contain))
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(TITLE_PX))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(APP_NAME),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child(format!("Version {version}")),
                    )
                    .child(
                        div()
                            .w_full()
                            .mt_2()
                            .text_sm()
                            .text_color(p.text)
                            .child(DESCRIPTION.replace('\n', " ")),
                    )
                    .child(meta_row("Author", AUTHOR, &p))
                    .child(meta_row("License", LICENSE, &p))
                    .child(
                        v_flex()
                            .w_full()
                            .gap_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text)
                                    .child("GitHub"),
                            )
                            .child(
                                Link::new("about-github")
                                    .href(GITHUB_URL)
                                    .child(div().text_sm().text_color(p.accent).child(GITHUB_URL)),
                            ),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .mt_2()
                            .pt_3()
                            .border_t_1()
                            .border_color(p.border)
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .child(copy_status),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(
                                        Button::new("about-copy")
                                            .label("Copy")
                                            .icon(IconName::Copy)
                                            .tooltip("Copy")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.copy_about(cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("about-ok")
                                            .primary()
                                            .label("OK")
                                            .icon(IconName::CircleCheck)
                                            .on_click(|_, _, _| {
                                                hsk_win::hide_gpui_window(WINDOW_TITLE);
                                            }),
                                    ),
                            ),
                    ),
            )
    }
}

fn meta_row(label: &'static str, value: &'static str, p: &Palette) -> impl IntoElement {
    v_flex()
        .w_full()
        .gap_1()
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text)
                .child(label),
        )
        .child(div().text_sm().text_color(p.text_secondary).child(value))
}

pub fn open_about_window(
    dark: bool,
    icon_path: PathBuf,
    project_root: PathBuf,
    cx: &mut App,
) -> Task<anyhow::Result<AnyWindowHandle>> {
    let want = size(px(460.), px(560.));
    let restored = match cx.primary_display() {
        Some(d) => {
            let area = d.visible_bounds();
            let origin = point(
                area.origin.x + (area.size.width - want.width) / 2.,
                area.origin.y + (area.size.height - want.height) / 2.,
            );
            Bounds::new(origin, want)
        }
        None => Bounds::centered(None, want, cx),
    };
    let mut options = crate::dialog_chrome::window_options(restored);
    options.window_background = WindowBackgroundAppearance::MicaBackdrop;
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }
    let version = version_from_pyproject(&project_root);
    let logo = project_root.join("src/harrix_swiss_knife/assets/logo.svg");
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        if icon_path.is_file() {
            let _ = hsk_win::apply_window_icons(Some(icon_path.as_path()));
        }
        let caption_icon = crate::caption_chrome::caption_icon_path(&icon_path);
        let logo = if logo.is_file() {
            logo
        } else {
            caption_icon.clone()
        };
        cx.new(|cx| AboutView::new(caption_icon, logo, dark, version, window, cx))
    });
    cx.spawn(async move |_| {
        let (handle, _view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        Ok(handle)
    })
}
