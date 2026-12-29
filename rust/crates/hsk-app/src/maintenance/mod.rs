//! GPUI Maintenance checklist — Python `actions/common/maintenance_checklist_dialog.py`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Icon, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use serde_json::Value;

use crate::caption_chrome::hexa;
use crate::identity_menu::{div, h_flex, v_flex};
use crate::soft_calendar::CivilDate;

pub const WINDOW_TITLE: &str = "Maintenance checklist";
const UPDATE_HSK: &str = "OnUpdateHarrixSwissKnife";
const CHECK_GIT: &str = "OnGitCommit";
const CHECK_PY: &str = "OnCheckPythonProjects";
const SHOW_UPDATE_HSK_KEY: &str = "maintenance_checklist_show_update_hsk";
const GIT_CLEAN_KEY: &str = "maintenance_checklist_git_repos_all_clean";
const PY_PASSED_KEY: &str = "maintenance_checklist_py_check_all_passed";

struct Step {
    class_name: &'static str,
    title: &'static str,
    group: &'static str,
    icon: LucideIcon,
    note: &'static str,
    include_in_run_all: bool,
}

const STEPS: &[Step] = &[
    Step {
        class_name: "OnUpdateUv",
        title: "Update uv",
        group: "Tools",
        icon: LucideIcon::Download,
        note: "Update the uv installer itself",
        include_in_run_all: true,
    },
    Step {
        class_name: "OnUpdateNode",
        title: "Update Node.js",
        group: "Tools",
        icon: LucideIcon::FileCode,
        note: "Install / refresh Node.js",
        include_in_run_all: true,
    },
    Step {
        class_name: "OnAndroidSetupSdk",
        title: "Install / Update JDK and Android SDK",
        group: "Tools",
        icon: LucideIcon::Smartphone,
        note: "Install / refresh JDK 17, Android SDK, optional Android Studio",
        include_in_run_all: false,
    },
    Step {
        class_name: "OnNpmManagePackages",
        title: "Update/Install global NPM packages",
        group: "Tools",
        icon: LucideIcon::Package,
        note: "Global npm packages from config",
        include_in_run_all: true,
    },
    Step {
        class_name: "OnUpdateLucideIcons",
        title: "Update Lucide icons",
        group: "Tools",
        icon: LucideIcon::Sparkles,
        note: "Refresh Lucide SVG assets",
        include_in_run_all: true,
    },
    Step {
        class_name: "OnUpgradeUvPackages",
        title: "Upgrade packages (uv)",
        group: "Tools",
        icon: LucideIcon::Boxes,
        note:
            "Exits the app, upgrades packages, relaunches (restores checklist when run from here)",
        include_in_run_all: false,
    },
    Step {
        class_name: UPDATE_HSK,
        title: "Update Harrix Swiss Knife from GitHub…",
        group: "Tools",
        icon: LucideIcon::RefreshCw,
        note: "Pull and update this app from GitHub",
        include_in_run_all: false,
    },
    Step {
        class_name: "OnBeautifyMdAndRegenerateGMd",
        title: "Beautify MD and regenerate .g.md in …",
        group: "Content",
        icon: LucideIcon::FileText,
        note: "`paths_notes` minus `paths_notes_beautify_md_only` (skips Python projects)",
        include_in_run_all: true,
    },
    Step {
        class_name: "OnBeautifyMd",
        title: "Beautify MD in …",
        group: "Content",
        icon: LucideIcon::FilePen,
        note: "Checkbox list from `paths_notes_beautify_md_only` (no `.g.md` regenerate)",
        include_in_run_all: true,
    },
    Step {
        class_name: "OnGenerateStaticSite",
        title: "Generate static site…",
        group: "Content",
        icon: LucideIcon::Globe,
        note: "Build the static site",
        include_in_run_all: true,
    },
    Step {
        class_name: CHECK_PY,
        title: "Full PY check all projects",
        group: "Checks",
        icon: LucideIcon::FlaskConical,
        note: "Full PY check for configured projects",
        include_in_run_all: true,
    },
    Step {
        class_name: CHECK_GIT,
        title: "Git commit",
        group: "Checks",
        icon: LucideIcon::GitBranch,
        note: "Uncommitted changes or unpushed public repos",
        include_in_run_all: true,
    },
    Step {
        class_name: "OnSyncChromeYandexBookmarks",
        title: "Sync Chrome and Yandex bookmarks",
        group: "Sync",
        icon: LucideIcon::Bookmark,
        note: "Merge Chrome and Yandex bookmark exports",
        include_in_run_all: true,
    },
    Step {
        class_name: "OnSyncSaveCommands",
        title: "Sync Saved Commands between editors…",
        group: "Sync",
        icon: LucideIcon::Command,
        note: "Union Saved Commands across editors",
        include_in_run_all: true,
    },
    Step {
        class_name: "OnBackupCursor",
        title: "Backup Cursor AI…",
        group: "Sync",
        icon: LucideIcon::HardDrive,
        note: "ZIP Cursor settings / chats / `.cursor`",
        include_in_run_all: true,
    },
    Step {
        class_name: "OnBeatSaberSaves",
        title: "Beat Saber saves…",
        group: "Sync",
        icon: LucideIcon::Gamepad2,
        note: "Export / import Beat Saber local saves (PC or Quest)",
        include_in_run_all: false,
    },
    Step {
        class_name: "OnBackupQuestScreenshots",
        title: "Backup Quest screenshots…",
        group: "Sync",
        icon: LucideIcon::Camera,
        note: "Copy Oculus Quest screenshots into path_backups/Oculus/Screenshots",
        include_in_run_all: false,
    },
    Step {
        class_name: "OnBeatSaber",
        title: "Beat Saber tracker",
        group: "Sync",
        icon: LucideIcon::Gamepad2,
        note: "Open tracker / sync PC·Quest progress",
        include_in_run_all: false,
    },
    Step {
        class_name: "OnHabits",
        title: "Habit tracker (TickTick sync)…",
        group: "Sync",
        icon: LucideIcon::CircleCheck,
        note: "Open Habits — use TickTick sync there",
        include_in_run_all: false,
    },
    Step {
        class_name: "OnTransferPrivateData",
        title: "Transfer private data",
        group: "Sync",
        icon: LucideIcon::FolderInput,
        note: "Export / import private ZIP",
        include_in_run_all: false,
    },
];

struct Palette {
    window_bg: Hsla,
    titlebar_bg: Hsla,
    tile_bg: Hsla,
    border: Hsla,
    text: Hsla,
    text_secondary: Hsla,
    success_bg: Hsla,
    danger_bg: Hsla,
    danger: Hsla,
    accent: Hsla,
    selection: Hsla,
}

impl Palette {
    fn from_dark(dark: bool) -> Self {
        if dark {
            Self {
                window_bg: hexa(0x20_20_20, 0.40),
                titlebar_bg: hexa(0x1C_1C_1C, 0.0),
                tile_bg: hexa(0x2A_2A_2A, 0.72),
                border: hexa(0xFF_FF_FF, 0.08),
                text: hexa(0xFF_FF_FF, 0.94),
                text_secondary: hexa(0xFF_FF_FF, 0.70),
                success_bg: hexa(0x1F_3D_24, 0.9),
                danger_bg: hexa(0x3D_1F_1F, 0.9),
                danger: hexa(0xF1_8B_8B, 1.0),
                accent: hexa(0x8F_BB_E0, 1.0),
                selection: hexa(0x3A_78_BC, 0.35),
            }
        } else {
            Self {
                window_bg: crate::caption_chrome::light_window_bg(),
                titlebar_bg: hexa(0xF3_F3_F3, 0.0),
                tile_bg: hexa(0xFF_FF_FF, 0.96),
                border: hexa(0xE5_E5_E5, 1.0),
                text: hexa(0x1A_1A_1A, 0.94),
                text_secondary: hexa(0x5C_63_70, 1.0),
                success_bg: hexa(0xE7_F6_EA, 1.0),
                danger_bg: hexa(0xFB_E8_E6, 1.0),
                danger: hexa(0xC4_2B_1C, 1.0),
                accent: hexa(0x3A_78_BC, 1.0),
                selection: hexa(0xEA_F1_F8, 1.0),
            }
        }
    }
}

pub struct MaintenanceView {
    caption_icon: PathBuf,
    project_root: PathBuf,
    dark: bool,
    show_update_hsk: bool,
    session_done: HashSet<&'static str>,
    busy: bool,
    progress: String,
    list_scroll: ScrollHandle,
    selected: usize,
    list_focus: FocusHandle,
    _keys: Subscription,
}

impl MaintenanceView {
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
            hsk_win::hide_gpui_window(WINDOW_TITLE);
            false
        });
        crate::window_placement::place_opened_app_window(WINDOW_TITLE);
        crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        window.defer(cx, |window, _| {
            crate::window_placement::place_opened_app_window(WINDOW_TITLE);
            crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        });
        crate::fonts::apply_ui_font(cx);
        let show_update_hsk = load_temp_bool(&project_root, SHOW_UPDATE_HSK_KEY).unwrap_or(false);
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(Duration::from_secs(30))
                .await;
            if this.update(cx, |_, cx| cx.notify()).is_err() {
                break;
            }
        })
        .detach();
        let list_focus = cx.focus_handle();
        cx.on_next_frame(window, |this, window, cx| {
            this.list_focus.focus(window, cx);
        });
        Self {
            caption_icon,
            project_root,
            dark,
            show_update_hsk,
            session_done: HashSet::new(),
            busy: false,
            progress: String::new(),
            list_scroll: ScrollHandle::new(),
            selected: 0,
            list_focus,
            _keys: {
                let handle = window.window_handle();
                cx.observe_keystrokes(move |this, event, window, cx| {
                    if window.window_handle() != handle {
                        return;
                    }
                    this.handle_nav_keystroke(&event.keystroke, cx);
                })
            },
        }
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        crate::caption_chrome::toggle_cached_theme(&mut self.dark, cx);
        cx.notify();
    }

    fn listed(&self, step: &Step) -> bool {
        step.class_name != UPDATE_HSK || self.show_update_hsk
    }

    fn visible_steps(&self) -> Vec<&'static Step> {
        STEPS.iter().filter(|step| self.listed(step)).collect()
    }

    fn handle_nav_keystroke(&mut self, keystroke: &Keystroke, cx: &mut Context<Self>) {
        let key = keystroke.key.as_str();
        if keystroke.modifiers.modified() {
            return;
        }
        let steps = self.visible_steps();
        match key {
            "up" | "down" => {
                let delta = if key == "up" { -1 } else { 1 };
                if let Some(next) =
                    crate::keyboard_nav::list_step(Some(self.selected), delta, steps.len())
                {
                    self.selected = next;
                    crate::keyboard_nav::reveal_row(&self.list_scroll, next, 88.);
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "enter" | "space" => {
                if let Some(step) = steps.get(self.selected) {
                    self.run_one(step.class_name, cx);
                }
                cx.stop_propagation();
            }
            _ => {}
        }
    }

    fn visible_count(&self) -> usize {
        STEPS.iter().filter(|step| self.listed(step)).count()
    }

    fn done_count(&self) -> usize {
        STEPS
            .iter()
            .filter(|step| self.listed(step) && self.session_done.contains(step.class_name))
            .count()
    }

    fn run_one(&mut self, class_name: &'static str, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(step) = STEPS.iter().find(|step| step.class_name == class_name) else {
            return;
        };
        if !self.listed(step) {
            return;
        }
        let title = step.title;
        let cancelled_before = crate::bg_jobs::cancelled_count();
        self.busy = true;
        self.progress = format!("Running: {title}");
        cx.notify();
        crate::run_action_id(cx, class_name);
        cx.spawn(async move |this, cx| {
            crate::bg_jobs::wait_idle(cx).await;
            let completed = crate::bg_jobs::cancelled_count() == cancelled_before;
            let _ = this.update(cx, |view, cx| {
                if completed {
                    view.session_done.insert(class_name);
                    view.progress = format!(
                        "Done this session: {}/{}",
                        view.done_count(),
                        view.visible_count()
                    );
                } else {
                    view.progress = format!("Cancelled: {title}");
                }
                view.busy = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn run_all(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let pending: Vec<&'static str> = STEPS
            .iter()
            .filter(|step| {
                self.listed(step)
                    && step.include_in_run_all
                    && !self.session_done.contains(step.class_name)
            })
            .map(|step| step.class_name)
            .collect();
        if pending.is_empty() {
            self.progress = "Nothing left to run in this session".into();
            cx.notify();
            return;
        }
        self.busy = true;
        let total = pending.len();
        cx.spawn(async move |this, cx| {
            let mut cancelled_title = None;
            for (index, class_name) in pending.into_iter().enumerate() {
                let title = STEPS
                    .iter()
                    .find(|step| step.class_name == class_name)
                    .map(|step| step.title)
                    .unwrap_or(class_name);
                let _ = this.update(cx, |view, cx| {
                    view.progress = format!("Running {}/{}: {title}", index + 1, total);
                    cx.notify();
                });
                let cancelled_before = crate::bg_jobs::cancelled_count();
                let _ = cx.update(|cx| crate::run_action_id(cx, class_name));
                crate::bg_jobs::wait_idle(cx).await;
                if crate::bg_jobs::cancelled_count() != cancelled_before {
                    cancelled_title = Some(title);
                    break;
                }
                let _ = this.update(cx, |view, cx| {
                    view.session_done.insert(class_name);
                    cx.notify();
                });
            }
            let _ = this.update(cx, |view, cx| {
                view.busy = false;
                view.progress = match cancelled_title {
                    Some(title) => format!("Cancelled: {title}"),
                    None => "Run all finished".into(),
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn render_titlebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let width: f32 = window.viewport_size().width.into();
        let content_w = (width - crate::caption_chrome::TITLEBAR_CONTROLS_W).max(200.);
        crate::caption_chrome::caption_title_bar()
            .h(px(crate::caption_chrome::CAPTION_ROW_PX))
            .bg(p.titlebar_bg)
            .border_color(gpui_kit::transparent_black())
            .child(
                h_flex()
                    .id("mc-caption")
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
                        "Maintenance checklist - Harrix Swiss Knife",
                        p.text,
                    ))
                    .child(div().flex_1())
                    .child(crate::caption_chrome::caption_theme_toggle(
                        "mc-theme",
                        "mc-theme-btn",
                        self.dark,
                        p.text,
                        cx.listener(|this, _, _, cx| this.toggle_theme(cx)),
                    )),
            )
    }

    fn render_card(&self, step: &'static Step, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let stamp = last_used(&self.project_root, step.class_name);
        let (description, success, danger) = row_status(&self.project_root, step, &stamp);
        let done = self.session_done.contains(step.class_name);
        let class_name = step.class_name;
        let selected = self
            .visible_steps()
            .get(self.selected)
            .is_some_and(|item| item.class_name == class_name);
        h_flex()
            .id(SharedString::from(format!("mc-card-{class_name}")))
            .w_full()
            .gap_3()
            .items_center()
            .px_4()
            .py_3()
            .rounded_md()
            .border_1()
            .border_color(if selected { p.accent } else { p.border })
            .bg(if selected {
                p.selection
            } else if danger {
                p.danger_bg
            } else if success {
                p.success_bg
            } else {
                p.tile_bg
            })
            .cursor_pointer()
            .on_click(cx.listener({
                let class_name = class_name;
                move |this, _, window, cx| {
                    if let Some(index) = this
                        .visible_steps()
                        .iter()
                        .position(|step| step.class_name == class_name)
                    {
                        this.selected = index;
                        this.list_focus.focus(window, cx);
                        cx.notify();
                    }
                }
            }))
            .child(
                Icon::new(step.icon)
                    .size(px(20.))
                    .text_color(p.text_secondary),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if danger { p.danger } else { p.text })
                            .child(step.title),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child(description),
                    ),
            )
            .when(done, |el| {
                el.child(
                    div()
                        .px_2()
                        .py_0p5()
                        .rounded_md()
                        .bg(p.success_bg)
                        .text_xs()
                        .text_color(hexa(0x0F_7B_3A, 1.0))
                        .child("Done"),
                )
            })
            .child(primary_button(
                format!("mc-run-{class_name}"),
                "Run",
                self.busy,
                cx.listener(move |this, _, _, cx| this.run_one(class_name, cx)),
            ))
    }
}

impl Render for MaintenanceView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl MaintenanceView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        let p = self.palette();
        let mut body = v_flex().gap_4().px_6().pt_3().pb_4();
        body = body.child(
            div()
                .text_sm()
                .text_color(p.text_secondary)
                .child(
                    "Run update, sync, and check actions. Last run comes from action usage; green cards ran today (Git / Full PY green or red only from today's last result); Done marks steps finished in this session.",
                ),
        );
        body = body.child(
            h_flex()
                .gap_3()
                .items_center()
                .child(primary_button(
                    "mc-run-all".into(),
                    "Run all remaining",
                    self.busy,
                    cx.listener(|this, _, _, cx| this.run_all(cx)),
                ))
                .child(
                    div()
                        .text_sm()
                        .text_color(p.text_secondary)
                        .child(self.progress.clone()),
                ),
        );
        let mut groups = v_flex().gap_4().pr_2();
        let mut current_group = "";
        let mut group = v_flex().gap_2();
        for step in STEPS {
            if !self.listed(step) {
                continue;
            }
            if step.group != current_group {
                if !current_group.is_empty() {
                    groups = groups.child(group);
                }
                current_group = step.group;
                group = v_flex().gap_2().child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(step.group),
                );
            }
            group = group.child(self.render_card(step, cx));
        }
        if !current_group.is_empty() {
            groups = groups.child(group);
        }
        let update_title = STEPS
            .iter()
            .find(|step| step.class_name == UPDATE_HSK)
            .map(|step| step.title)
            .unwrap_or("Update Harrix Swiss Knife from GitHub…");
        v_flex()
            .size_full()
            .track_focus(&self.list_focus)
            .bg(crate::caption_chrome::window_fill(self.dark, p.window_bg))
            .child(self.render_titlebar(window, cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .child(body)
                    .child(crate::scroll_pane::vertical(
                        "mc-scroll",
                        &self.list_scroll,
                        groups.px_6(),
                    ))
                    .child(
                        h_flex()
                            .w_full()
                            .px_6()
                            .py_3()
                            .gap_3()
                            .items_center()
                            .child(
                                Checkbox::new("mc-show-update-hsk")
                                    .label(format!("Show {update_title}"))
                                    .checked(self.show_update_hsk)
                                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                        this.show_update_hsk = *checked;
                                        save_temp_bool(
                                            &this.project_root,
                                            SHOW_UPDATE_HSK_KEY,
                                            *checked,
                                        );
                                        cx.notify();
                                    })),
                            )
                            .child(div().flex_1())
                            .child(
                                Button::new("mc-close")
                                    .icon(LucideIcon::X)
                                    .label("Close")
                                    .on_click(|_, window, _| window.remove_window()),
                            ),
                    ),
            )
    }
}

pub fn open_maintenance_window(
    dark: bool,
    icon_path: PathBuf,
    project_root: PathBuf,
    cx: &mut App,
) -> Task<anyhow::Result<AnyWindowHandle>> {
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(crate::window_placement::app_window_bounds(cx));
    options.window_background = WindowBackgroundAppearance::MicaBackdrop;
    options.window_min_size = Some(size(px(720.), px(560.)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        if icon_path.is_file() {
            let _ = hsk_win::apply_window_icons(Some(icon_path.as_path()));
        }
        let caption_icon = crate::caption_chrome::caption_icon_path(&icon_path);
        cx.new(|cx| MaintenanceView::new(caption_icon, project_root, dark, window, cx))
    });
    cx.spawn(async move |_| {
        let (handle, _view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        Ok(handle)
    })
}

fn primary_button(
    id: String,
    label: &'static str,
    disabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(SharedString::from(id))
        .h(px(32.))
        .px_3()
        .flex()
        .items_center()
        .rounded_md()
        .bg(if disabled {
            hexa(0x3A_78_BC, 0.45)
        } else {
            hexa(0x3A_78_BC, 1.0)
        })
        .text_sm()
        .text_color(hexa(0xFF_FF_FF, 1.0))
        .when(!disabled, |el| {
            el.cursor_pointer()
                .hover(|style| style.bg(crate::field_chrome::primary_button_hover()))
                .on_click(on_click)
        })
        .child(label)
}

fn row_status(root: &Path, step: &Step, stamp: &str) -> (String, bool, bool) {
    let last_label = format_last_used(stamp);
    let mut note = step.note.to_string();
    let today = is_last_used_today(stamp);
    if today && step.class_name == CHECK_GIT {
        match load_temp_bool(root, GIT_CLEAN_KEY) {
            Some(true) => note = "All configured repos are clean".into(),
            Some(false) => note = "Uncommitted changes or unpushed public repos".into(),
            None => {}
        }
    } else if today && step.class_name == CHECK_PY {
        match load_temp_bool(root, PY_PASSED_KEY) {
            Some(true) => note = "All configured projects passed".into(),
            Some(false) => note = "Full PY check failed for one or more projects".into(),
            None => {}
        }
    }
    let mut description = format!("Last run: {last_label}");
    if !note.is_empty() {
        description = format!("{description} · {note}");
    }
    if !step.include_in_run_all {
        description = format!("{description} · Not in Run all");
    }
    let (success, danger) = status_tints(root, step.class_name, stamp);
    (description, success, danger)
}

fn status_tints(root: &Path, class_name: &str, stamp: &str) -> (bool, bool) {
    if !is_last_used_today(stamp) {
        return (false, false);
    }
    if class_name == CHECK_GIT {
        let clean = load_temp_bool(root, GIT_CLEAN_KEY);
        return (clean == Some(true), clean == Some(false));
    }
    if class_name == CHECK_PY {
        let passed = load_temp_bool(root, PY_PASSED_KEY);
        return (passed == Some(true), passed == Some(false));
    }
    (true, false)
}

fn last_used(root: &Path, class_name: &str) -> String {
    let path = root.join("config").join("action_usage.json");
    let Ok(text) = std::fs::read_to_string(path) else {
        return String::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return String::new();
    };
    value
        .get(class_name)
        .and_then(|entry| entry.get("last_used"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn load_temp_bool(root: &Path, key: &str) -> Option<bool> {
    let path = crate::config::config_file_path(root);
    let loaded = harrix_rslib::dev::config_load(&path, true, false).ok()?;
    loaded.get(key).and_then(Value::as_bool)
}

fn save_temp_bool(root: &Path, key: &str, value: bool) {
    let path = crate::config::config_file_path(root);
    let _ = harrix_rslib::dev::config_update_value(key, serde_json::json!(value), &path, true);
}

fn format_last_used(iso_stamp: &str) -> String {
    let Some(local) = parse_local_stamp(iso_stamp) else {
        return if iso_stamp.trim().is_empty() {
            "Never".into()
        } else {
            iso_stamp.to_string()
        };
    };
    let now = local_now();
    let seconds = now.epoch_seconds() - local.epoch_seconds();
    if seconds < 0 {
        return local.format_minute();
    }
    if seconds < 60 {
        return "Just now".into();
    }
    if seconds < 3600 {
        return format!("{} min ago", seconds / 60);
    }
    if seconds < 86400 {
        return format!("{} h ago", seconds / 3600);
    }
    if seconds < 86400 * 7 {
        return format!("{} d ago", seconds / 86400);
    }
    local.format_minute()
}

fn is_last_used_today(iso_stamp: &str) -> bool {
    let Some(local) = parse_local_stamp(iso_stamp) else {
        return false;
    };
    let now = local_now();
    if local.epoch_seconds() > now.epoch_seconds() {
        return false;
    }
    local.year == now.year && local.month == now.month && local.day == now.day
}

#[derive(Clone, Copy)]
struct LocalStamp {
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
}

impl LocalStamp {
    fn epoch_seconds(self) -> i64 {
        days_from_civil(CivilDate::new(self.year, self.month, self.day)) as i64 * 86_400
            + i64::from(self.hour) * 3600
            + i64::from(self.minute) * 60
            + i64::from(self.second)
    }

    fn format_minute(self) -> String {
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute
        )
    }
}

fn parse_local_stamp(iso_stamp: &str) -> Option<LocalStamp> {
    let raw = iso_stamp.trim();
    if raw.len() < 16 {
        return None;
    }
    let date = CivilDate::parse(&raw[..10])?;
    let hour: i32 = raw.get(11..13)?.parse().ok()?;
    let minute: i32 = raw.get(14..16)?.parse().ok()?;
    let second: i32 = raw
        .get(17..19)
        .and_then(|text| text.parse().ok())
        .unwrap_or(0);
    let stamp_offset = parse_offset_minutes(raw).unwrap_or(0);
    let local_offset = local_offset_minutes();
    let mut minutes = days_from_civil(date) as i64 * 24 * 60 + i64::from(hour * 60 + minute);
    minutes += i64::from(local_offset - stamp_offset);
    let day = minutes.div_euclid(24 * 60);
    let minute_of_day = minutes.rem_euclid(24 * 60);
    let local_date = civil_from_days(day as i32);
    Some(LocalStamp {
        year: local_date.year,
        month: local_date.month,
        day: local_date.day,
        hour: (minute_of_day / 60) as u32,
        minute: (minute_of_day % 60) as u32,
        second: second.max(0) as u32,
    })
}

fn parse_offset_minutes(raw: &str) -> Option<i32> {
    if raw.ends_with('Z') {
        return Some(0);
    }
    let sign_at = raw.rfind(['+', '-']).filter(|index| *index >= 19)?;
    let sign = if raw.as_bytes()[sign_at] == b'-' {
        -1
    } else {
        1
    };
    let rest = &raw[sign_at + 1..];
    let hour: i32 = rest.get(0..2)?.parse().ok()?;
    let minute: i32 = rest.get(3..5).unwrap_or("00").parse().ok()?;
    Some(sign * (hour * 60 + minute))
}

fn local_now() -> LocalStamp {
    #[cfg(windows)]
    {
        let local = win_time(true);
        LocalStamp {
            year: i32::from(local.year),
            month: u32::from(local.month),
            day: u32::from(local.day),
            hour: u32::from(local.hour),
            minute: u32::from(local.minute),
            second: u32::from(local.second),
        }
    }
    #[cfg(not(windows))]
    {
        let today = CivilDate::today();
        LocalStamp {
            year: today.year,
            month: today.month,
            day: today.day,
            hour: 0,
            minute: 0,
            second: 0,
        }
    }
}

fn local_offset_minutes() -> i32 {
    #[cfg(windows)]
    {
        let local = win_time(true);
        let utc = win_time(false);
        let local_min = days_from_civil(CivilDate::new(
            i32::from(local.year),
            u32::from(local.month),
            u32::from(local.day),
        )) as i64
            * 24
            * 60
            + i64::from(local.hour) * 60
            + i64::from(local.minute);
        let utc_min = days_from_civil(CivilDate::new(
            i32::from(utc.year),
            u32::from(utc.month),
            u32::from(utc.day),
        )) as i64
            * 24
            * 60
            + i64::from(utc.hour) * 60
            + i64::from(utc.minute);
        (local_min - utc_min) as i32
    }
    #[cfg(not(windows))]
    {
        0
    }
}

#[cfg(windows)]
#[repr(C)]
struct WinSystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[cfg(windows)]
fn win_time(local: bool) -> WinSystemTime {
    extern "system" {
        fn GetLocalTime(time: *mut WinSystemTime);
        fn GetSystemTime(time: *mut WinSystemTime);
    }
    let mut time = WinSystemTime {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe {
        if local {
            GetLocalTime(&mut time);
        } else {
            GetSystemTime(&mut time);
        }
    }
    time
}

fn days_from_civil(date: CivilDate) -> i32 {
    let mut year = date.year;
    let month = date.month as i32;
    let day = date.day as i32;
    year -= i32::from(month <= 2);
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(days: i32) -> CivilDate {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    let year = y + i32::from(month <= 2);
    CivilDate::new(year, month as u32, day as u32)
}

#[cfg(test)]
mod tests {
    use super::{format_last_used, is_last_used_today, STEPS};

    #[test]
    fn checklist_keeps_python_step_order() {
        let names: Vec<_> = STEPS.iter().map(|step| step.class_name).collect();
        assert_eq!(
            names,
            [
                "OnUpdateUv",
                "OnUpdateNode",
                "OnAndroidSetupSdk",
                "OnNpmManagePackages",
                "OnUpdateLucideIcons",
                "OnUpgradeUvPackages",
                "OnUpdateHarrixSwissKnife",
                "OnBeautifyMdAndRegenerateGMd",
                "OnBeautifyMd",
                "OnGenerateStaticSite",
                "OnCheckPythonProjects",
                "OnGitCommit",
                "OnSyncChromeYandexBookmarks",
                "OnSyncSaveCommands",
                "OnBackupCursor",
                "OnBeatSaberSaves",
                "OnBackupQuestScreenshots",
                "OnBeatSaber",
                "OnHabits",
                "OnTransferPrivateData",
            ]
        );
        assert_eq!(
            STEPS.iter().filter(|step| step.include_in_run_all).count(),
            12
        );
    }

    #[test]
    fn last_used_labels_match_python_empty_and_absolute() {
        assert_eq!(format_last_used(""), "Never");
        assert_eq!(format_last_used("not-a-stamp"), "not-a-stamp");
        assert!(!is_last_used_today(""));
        assert!(!is_last_used_today("not-a-stamp"));
    }
}
