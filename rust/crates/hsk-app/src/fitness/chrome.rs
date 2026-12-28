//! Caption, menus, calendar, and the presentation mode.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::*;
use crate::identity_menu::{div, h_flex, v_flex};

const WEEKDAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

impl FitnessView {
    pub(super) fn render_titlebar(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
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
                    .id("fit-caption")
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
                        if self.presentation_mode {
                            "Fitness tracker - Harrix Swiss Knife — Presentation mode"
                        } else {
                            "Fitness tracker - Harrix Swiss Knife"
                        },
                        p.text,
                    ))
                    .child(crate::caption_chrome::caption_tabs(
                        "fit-tabs",
                        [
                            "Sets",
                            "Workouts",
                            "Charts",
                            "Exercises",
                            "Weight",
                            "Statistics",
                        ],
                        self.page.index(),
                        p.text_secondary,
                        p.text,
                        p.accent,
                        cx.listener(|this, index: &usize, window, cx| {
                            this.set_page(Page::from_index(*index), window, cx);
                        }),
                    ))
                    .child(div().flex_1())
                    // Match Python caption: File / Commands / Help only (Refresh is in Commands).
                    .child(self.render_app_menus(cx))
                    .child(crate::caption_chrome::caption_theme_toggle(
                        "fit-theme",
                        "fit-theme-btn",
                        self.dark,
                        p.text,
                        cx.listener(|this, _, _, cx| this.toggle_theme(cx)),
                    )),
            )
    }

    pub(super) fn render_calendar(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let model = self.cal;
        let today = CivilDate::today();
        let weeks = model.weeks();
        let mut grid = v_flex().w(px(294.)).p_2().gap_1().child(
            h_flex()
                .w_full()
                .items_center()
                .child(
                    Button::new("fit-cal-prev")
                        .ghost()
                        .icon(LucideIcon::ChevronLeft)
                        .tooltip("Previous month")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.cal.shift_months(-1);
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .flex_1()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(format!("{} {}", model.title_month(), model.title_year())),
                )
                .child(
                    Button::new("fit-cal-next")
                        .ghost()
                        .icon(LucideIcon::ChevronRight)
                        .tooltip("Next month")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.cal.shift_months(1);
                            cx.notify();
                        })),
                ),
        );
        grid = grid.child(h_flex().w_full().children(WEEKDAYS.iter().map(|label| {
            div()
                .flex_1()
                .text_xs()
                .text_color(p.text_secondary)
                .flex()
                .justify_center()
                .child(*label)
        })));
        for (week_i, week) in weeks.iter().enumerate() {
            let mut row = h_flex().w_full().h(px(32.));
            for (day_i, date) in week.iter().copied().enumerate() {
                let selected = date == model.selected;
                let in_month = date.month == model.view_month;
                row = row.child(
                    div()
                        .id(("fit-cal", week_i * 7 + day_i))
                        .flex_1()
                        .h_full()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.apply_calendar_date(date, window, cx);
                        }))
                        .child(
                            div()
                                .size_full()
                                .rounded(px(4.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_sm()
                                .text_color(if in_month { p.text } else { p.text_secondary })
                                .when(selected, |el| {
                                    el.border_1().border_color(p.accent).bg(p.selection)
                                })
                                .when(!selected && date == today, |el| el.text_color(p.accent))
                                .child(date.day.to_string()),
                        ),
                );
            }
            grid = grid.child(row);
        }
        div()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(crate::caption_chrome::popup_fill(self.dark))
            .shadow_lg()
            .child(grid)
    }

    pub(super) fn date_field(
        &self,
        id: &'static str,
        target: DateTarget,
        state: &Entity<InputState>,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entity = cx.entity();
        let button = |suffix: &str, icon: LucideIcon, size: f32, color: Hsla| {
            div()
                .id(format!("{id}-{suffix}"))
                .cursor_pointer()
                .tooltip(crate::tooltip::hover("Open calendar"))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_date_popup(target, cx)))
                .child(Icon::new(icon).with_size(px(size)).text_color(color))
        };
        let calendar = button("cal", LucideIcon::Calendar, 14., p.accent);
        let chevron = button("chevron", LucideIcon::ChevronDown, 12., p.text_secondary);
        div()
            .id(id)
            .relative()
            .w_full()
            .on_prepaint(move |bounds, _, cx| {
                entity.update(cx, |this, _| {
                    this.date_bounds.insert(target, bounds);
                });
            })
            .child(crate::field_chrome::wrap_fill_plain(
                state,
                window,
                cx,
                Input::new(state).w_full().prefix(calendar).suffix(chevron),
            ))
    }

    pub(super) fn render_date_popup(
        &self,
        bounds: Bounds<Pixels>,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let position = point(bounds.origin.x, bounds.bottom() + px(4.));
        let calendar = self.render_calendar(p, cx).into_any_element();
        deferred(
            anchored()
                .position(position)
                .snap_to_window_with_margin(px(8.))
                .child(
                    div()
                        .id("fit-date-popup")
                        .occlude()
                        .on_mouse_down_out(cx.listener(
                            move |this, event: &MouseDownEvent, _, cx| {
                                if !bounds.contains(&event.position) {
                                    this.date_popup = None;
                                    cx.notify();
                                }
                            },
                        ))
                        .child(calendar),
                ),
        )
        .with_priority(gpui_kit::base::POPUP_PRIORITY)
    }

    pub(super) fn render_app_menus(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let dark = self.dark;
        let root = self.project_root.clone();
        let db_path = self.caption_db_path();
        let show_all = self.history.show_all;
        let initial = resolve_initial_count(&self.project_root);
        let presentation = self.presentation_mode;
        crate::app_menu::menu_bar(
            crate::app_menu::menu_button("fit-menu-file", "File", {
                let root = root.clone();
                let view = view.clone();
                move |menu, _, _| {
                    crate::app_menu::file_menu(
                        menu,
                        vec![crate::app_menu::view_item(
                            "Open exercise images folder",
                            LucideIcon::FolderOpen,
                            view.clone(),
                            |this, _, cx| this.open_images_folder(cx),
                        )],
                        db_path.clone(),
                        "fitness",
                        "Fitness tracker settings",
                        root.clone(),
                        dark,
                        |cx| {
                            let _ = cx;
                            hsk_win::hide_gpui_window(WINDOW_TITLE);
                        },
                    )
                }
            }),
            crate::app_menu::menu_button("fit-menu-commands", "Commands", {
                let view = view.clone();
                move |menu, _, _| {
                    let show_label = if show_all {
                        format!("Show Last {initial} Set Records")
                    } else {
                        "Show All Set Records".to_string()
                    };
                    menu.item(crate::app_menu::view_item(
                        show_label,
                        LucideIcon::ClipboardList,
                        view.clone(),
                        |this, _, cx| this.toggle_show_all_records(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Refresh Set Table",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, window, cx| this.reload_all(window, cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Export Set Table",
                        LucideIcon::Upload,
                        view.clone(),
                        |this, _, cx| this.export_sets_table(false, cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Add Exercise",
                        LucideIcon::Plus,
                        view.clone(),
                        |this, _, cx| this.add_exercise(None, cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Refresh Exercises Table",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, window, cx| this.reload_all(window, cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Add Exercise Type",
                        LucideIcon::Plus,
                        view.clone(),
                        |this, _, cx| this.add_type(cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Refresh Types Table",
                        LucideIcon::RefreshCw,
                        view.clone(),
                        |this, window, cx| this.reload_all(window, cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Open image in lightbox",
                        LucideIcon::Image,
                        view.clone(),
                        |this, window, cx| this.open_lightbox_from_menu(window, cx),
                    ))
                    .separator()
                    .item(crate::app_menu::view_item(
                        "Sync dumbbell weight types",
                        LucideIcon::Dumbbell,
                        view.clone(),
                        |this, window, cx| this.sync_dumbbells(window, cx),
                    ))
                    .item(crate::app_menu::view_item(
                        "Edit dumbbell weights",
                        LucideIcon::Dumbbell,
                        view.clone(),
                        |this, window, cx| this.edit_dumbbell_weights(window, cx),
                    ))
                    .separator()
                    .item(
                        PopupMenuItem::new("Presentation mode")
                            .icon(crate::app_menu::menu_icon(LucideIcon::Presentation))
                            .checked(presentation)
                            .on_click({
                                let view = view.clone();
                                move |_, window, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.set_presentation_mode(
                                            !this.presentation_mode,
                                            window,
                                            cx,
                                        );
                                    });
                                }
                            }),
                    )
                }
            }),
            crate::app_menu::menu_button("fit-menu-help", "Help", {
                let root = root.clone();
                move |menu, _, _| {
                    crate::app_menu::help_menu(
                        menu,
                        "Fitness tracker",
                        "Track workouts, exercises, weight, and progress.",
                        crate::app_menu::tracker_shortcuts(&[
                            (
                                "Workouts",
                                "Delete",
                                "Remove selected items in the workout sets table",
                            ),
                            (
                                "Lightbox",
                                "Space",
                                "Start or pause the timer in the exercise lightbox",
                            ),
                        ]),
                        root.clone(),
                        dark,
                    )
                }
            }),
        )
    }

    pub(super) fn caption_db_path(&self) -> Option<PathBuf> {
        self.db
            .as_ref()
            .map(|db| db.path.clone())
            .or_else(|| Some(resolve_fitness_db_path(&self.project_root)))
    }

    pub(super) fn reopen_database(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match FitnessDb::open(path, &self.project_root) {
            Ok(db) => {
                self.status = format!("Opened {}", db.path.display());
                self.db = Some(db);
                self.reload_all(window, cx);
            }
            Err(err) => {
                self.db = None;
                self.status = format!("Database: {err:#}");
                cx.notify();
            }
        }
    }

    pub(super) fn set_presentation_mode(
        &mut self,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if enabled == self.presentation_mode {
            return;
        }
        if enabled {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Presentation mode",
                "Presentation mode uses fake sample data in a temporary database.\nChanges will not be saved to your real database.",
            );
            match crate::presentation_mode::create_presentation_database(
                crate::presentation_mode::PresentationApp::Fitness,
                &self.project_root,
            ) {
                Ok(path) => {
                    self.presentation_mode = true;
                    self.reopen_database(path, window, cx);
                }
                Err(err) => {
                    self.status = format!("Presentation mode: {err:#}");
                    cx.notify();
                }
            }
            return;
        }
        self.presentation_mode = false;
        self.reopen_database(resolve_fitness_db_path(&self.project_root), window, cx);
    }

    pub(super) fn toggle_show_all_records(&mut self, cx: &mut Context<Self>) {
        self.history.show_all = !self.history.show_all;
        self.history.limit = resolve_initial_count(&self.project_root);
        self.reload_process(cx);
        cx.notify();
    }

    fn open_lightbox_from_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = if self.page == Page::Exercises {
            self.catalog_exercise().map(|row| row.name.clone())
        } else {
            self.selected_exercise.clone()
        };
        match name {
            Some(name) => self.open_lightbox(&name, window, cx),
            None => self.message("Error", "Select an exercise first", cx),
        }
    }

    pub(super) fn open_images_folder(&mut self, cx: &mut Context<Self>) {
        let _ = std::fs::create_dir_all(&self.img_dir);
        let _ = std::process::Command::new("explorer")
            .arg(&self.img_dir)
            .spawn();
        self.status = format!("Opened {}", self.img_dir.display());
        cx.notify();
    }
}
