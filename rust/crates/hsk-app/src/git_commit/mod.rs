//! GPUI Git commit window — Python `apps/git_commit` parity.

mod ops;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::Duration;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::radio::Radio;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Disableable as _, Icon, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::identity_menu::{div, h_flex, v_flex};
use crate::soft_calendar::CivilDate;
use ops::{
    add_git_root, check_one, commit_selected, commit_years, commits_by_day, day_summary,
    diff_line_kind, diff_text, discard_paths, ensure_day_cache, file_glyph, filter_suggestions,
    load_history, load_quick_paste, open_github_desktop, push_branch, rank_suggestions,
    refresh_known, save_all_clean, scan_all, snippets_db, splitter_sizes, status_line,
    weekday_mon0, CivilDateKey, CommitDaySummary, DayCounts, RepoStatus,
};

pub const WINDOW_TITLE: &str = "Git commit";

/// Height of a one-line diff row, used until the row is measured.
const DIFF_LINE_HINT_PX: f32 = 19.;

const SCOPES: &[(&str, &str)] = &[
    ("all", "All repositories"),
    ("private", "Private only"),
    ("public", "Public only"),
    ("cloud", "Cloud (public & private)"),
    ("local", "Local only"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Commit,
    Charts,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Period {
    Last365,
    Year(i32),
    All,
}

struct Palette {
    window_bg: Hsla,
    titlebar_bg: Hsla,
    tile_bg: Hsla,
    border: Hsla,
    text: Hsla,
    text_secondary: Hsla,
    accent: Hsla,
    selection: Hsla,
    hover: Hsla,
    success: Hsla,
    success_bg: Hsla,
    critical: Hsla,
    critical_bg: Hsla,
    caution: Hsla,
    caution_bg: Hsla,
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
                accent: hexa(0x8F_BB_E0, 1.0),
                selection: hexa(0x3A_78_BC, 0.28),
                hover: hexa(0xFF_FF_FF, 0.06),
                success: hexa(0x6C_CB_6C, 1.0),
                success_bg: hexa(0x1F_3D_24, 0.9),
                critical: hexa(0xF1_8B_8B, 1.0),
                critical_bg: hexa(0x3D_1F_1F, 0.9),
                caution: hexa(0xE0_B0_5A, 1.0),
                caution_bg: hexa(0x3D_32_1A, 0.9),
            }
        } else {
            Self {
                window_bg: crate::caption_chrome::light_window_bg(),
                titlebar_bg: hexa(0xEB_EB_EB, 0.0),
                tile_bg: hexa(0xFF_FF_FF, 0.78),
                border: hexa(0x00_00_00, 0.07),
                text: hexa(0x1A_1A_1A, 0.94),
                text_secondary: hexa(0x5C_63_70, 1.0),
                accent: hexa(0x3A_78_BC, 1.0),
                selection: hexa(0xEA_F1_F8, 1.0),
                hover: hexa(0xF3_F7_FB, 1.0),
                success: hexa(0x0F_7B_0F, 1.0),
                success_bg: hexa(0xDF_F6_DD, 1.0),
                critical: hexa(0xC4_2B_1C, 1.0),
                critical_bg: hexa(0xFD_E7_E9, 1.0),
                caution: hexa(0x9D_5D_00, 1.0),
                caution_bg: hexa(0xFF_F4_CE, 1.0),
            }
        }
    }
}

fn hexa(hex: u32, a: f32) -> Hsla {
    let mut color = rgb(hex);
    color.a = a;
    color.into()
}

fn px_f32(value: Pixels) -> f32 {
    value.into()
}

pub struct GitCommitView {
    caption_icon: PathBuf,
    project_root: PathBuf,
    dark: bool,
    page: Page,
    statuses: Vec<RepoStatus>,
    selected: Option<PathBuf>,
    focused_file: Option<usize>,
    checked: HashSet<String>,
    subject: Entity<InputState>,
    suggestion_subjects: Vec<String>,
    suggestions: Vec<(String, bool)>,
    history: HashMap<String, Vec<ops::HistoryEntry>>,
    quick_paste: Vec<String>,
    diff_lines: Vec<String>,
    summary: CommitDaySummary,
    status: String,
    busy: bool,
    panes: [f32; 3],
    confirm_discard: Option<Vec<String>>,
    confirm_discard_repo: bool,
    chart_scope: String,
    chart_period: Period,
    chart_years: Vec<i32>,
    chart_counts: HashMap<CivilDateKey, i32>,
    chart_ready: bool,
    chart_status: String,
    split_drag: Option<crate::splitter::Drag>,
    repos_scroll: ScrollHandle,
    files_scroll: ScrollHandle,
    suggestions_scroll: ScrollHandle,
    diff_list: ListState,
    heatmap_scroll: ScrollHandle,
}

impl GitCommitView {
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
        crate::fonts::apply_ui_font(cx);
        window.on_window_should_close(cx, |_window, _cx| {
            hsk_win::hide_gpui_window(WINDOW_TITLE);
            false
        });
        let subject = cx.new(|cx| InputState::new(window, cx).placeholder("Commit message"));
        cx.subscribe(&subject, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.apply_suggestion_filter(cx);
                cx.notify();
            }
        })
        .detach();
        let panes = splitter_sizes(&project_root);
        let mut view = Self {
            caption_icon,
            project_root,
            dark,
            page: Page::Commit,
            statuses: Vec::new(),
            selected: None,
            focused_file: None,
            checked: HashSet::new(),
            subject,
            suggestion_subjects: Vec::new(),
            suggestions: Vec::new(),
            history: HashMap::new(),
            quick_paste: Vec::new(),
            diff_lines: Vec::new(),
            summary: CommitDaySummary::default(),
            status: "Checking all repositories…".into(),
            busy: true,
            panes,
            confirm_discard: None,
            confirm_discard_repo: false,
            chart_scope: "all".into(),
            chart_period: Period::Last365,
            chart_years: Vec::new(),
            chart_counts: HashMap::new(),
            chart_ready: false,
            chart_status: String::new(),
            split_drag: None,
            repos_scroll: ScrollHandle::new(),
            files_scroll: ScrollHandle::new(),
            suggestions_scroll: ScrollHandle::new(),
            diff_list: crate::table_list::new_state(),
            heatmap_scroll: ScrollHandle::new(),
        };
        view.start_scan(cx);
        view.start_refresh_timer(cx);
        let db = snippets_db(&view.project_root);
        cx.spawn(async move |this, cx| {
            let phrases = cx
                .background_executor()
                .spawn(async move { load_quick_paste(db.as_deref()) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.quick_paste = phrases;
                this.rebuild_suggestions(cx);
                cx.notify();
            });
        })
        .detach();
        view
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        crate::caption_chrome::toggle_cached_theme(&mut self.dark, cx);
        cx.notify();
    }

    fn drag_split(&mut self, event: &MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        let Some(drag) = self.split_drag else {
            return;
        };
        let Some(x) = crate::splitter::move_x(event) else {
            self.end_split(window, cx);
            return;
        };
        let viewport = px_f32(window.viewport_size().width);
        let next = drag.start_size + (x - drag.start);
        match drag.handle {
            0 => {
                let max = viewport - 32. - self.panes[1] - crate::splitter::HANDLE_PX * 2. - 280.;
                self.panes[0] = crate::splitter::clamp_size(next, 160., max);
            }
            1 => {
                let max = viewport - 32. - self.panes[0] - crate::splitter::HANDLE_PX * 2. - 280.;
                self.panes[1] = crate::splitter::clamp_size(next, 200., max);
            }
            _ => {}
        }
        cx.notify();
    }

    fn end_split(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.split_drag.take().is_none() {
            return;
        }
        let viewport = px_f32(window.viewport_size().width);
        self.panes[2] = (viewport - 32. - self.panes[0] - self.panes[1] - 16.).max(280.);
        crate::splitter::save_sizes(
            &self.project_root,
            "git_dirty_repos_commit_splitter_sizes_v3",
            &self.panes,
        );
        cx.notify();
    }

    fn start_scan(&mut self, cx: &mut Context<Self>) {
        self.busy = true;
        self.status = "Checking all repositories…".into();
        let root = self.project_root.clone();
        let cancel = crate::job_cancel::Token::new();
        let toast = crate::toast::countdown(cx, "Checking all repositories…", cancel.clone());
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let statuses = cx
                .background_executor()
                .spawn({
                    let root = root.clone();
                    async move {
                        crate::job_cancel::install(&job_cancel);
                        let statuses = scan_all(&root);
                        crate::job_cancel::clear();
                        statuses
                    }
                })
                .await;
            if cancel.is_cancelled() {
                let _ = this.update(cx, |this, cx| {
                    crate::toast::close(cx, toast);
                    crate::toast::show(cx, "Cancelled", 1800, true);
                    this.busy = false;
                    this.status = "Scan cancelled".into();
                    cx.notify();
                });
                return;
            }
            let summary = cx
                .background_executor()
                .spawn(async move { day_summary(&root) })
                .await;
            let _ = this.update(cx, |this, cx| {
                crate::toast::close(cx, toast);
                print_scan_report(&this.project_root, &statuses);
                this.apply_statuses(statuses, true, cx);
                this.summary = summary;
                this.busy = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn start_refresh_timer(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(Duration::from_secs(30))
                .await;
            let proceed = this
                .update(cx, |this, _cx| !this.busy && !this.statuses.is_empty())
                .unwrap_or(false);
            if !proceed {
                continue;
            }
            let _ = this.update(cx, |this, cx| this.refresh_known(cx));
        })
        .detach();
    }

    fn refresh_known(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let root = self.project_root.clone();
        let repos: Vec<PathBuf> = self.statuses.iter().map(|row| row.path.clone()).collect();
        let prefer = self.selected.clone();
        cx.spawn(async move |this, cx| {
            let statuses = cx
                .background_executor()
                .spawn(async move { refresh_known(&root, &repos, prefer.as_deref()) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.apply_statuses(statuses, false, cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn apply_statuses(
        &mut self,
        statuses: Vec<RepoStatus>,
        announce: bool,
        cx: &mut Context<Self>,
    ) {
        let had_attention = self.statuses.iter().any(RepoStatus::needs_attention);
        self.statuses = statuses;
        save_all_clean(
            &self.project_root,
            !self.statuses.iter().any(RepoStatus::needs_attention),
        );
        self.status = status_line(&self.statuses);
        if announce && had_attention && !self.statuses.iter().any(RepoStatus::needs_attention) {
            self.status = "Nothing left to commit or push".into();
        }
        let keep = self.selected.as_ref().and_then(|path| {
            self.statuses
                .iter()
                .find(|row| row.path == *path)
                .map(|row| row.path.clone())
        });
        let next = keep.or_else(|| {
            self.statuses
                .iter()
                .find(|row| row.needs_attention())
                .or_else(|| self.statuses.first())
                .map(|row| row.path.clone())
        });
        if let Some(path) = next {
            self.select_repo(path, cx);
        } else {
            self.selected = None;
            self.checked.clear();
            self.set_diff("");
            self.suggestions.clear();
        }
    }

    fn current(&self) -> Option<&RepoStatus> {
        let path = self.selected.as_ref()?;
        self.statuses.iter().find(|row| &row.path == path)
    }

    fn select_repo(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.selected = Some(path.clone());
        self.confirm_discard = None;
        self.confirm_discard_repo = false;
        let files = self
            .current()
            .map(|row| row.files.clone())
            .unwrap_or_default();
        self.checked = files.iter().map(|file| file.path.clone()).collect();
        self.focused_file = if files.is_empty() { None } else { Some(0) };
        self.rebuild_suggestions(cx);
        self.load_diff(cx);
    }

    fn rebuild_suggestions(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.selected.clone() else {
            self.suggestion_subjects.clear();
            self.suggestions.clear();
            return;
        };
        let key = repo.to_string_lossy().to_string();
        if !self.history.contains_key(&key) {
            self.history.insert(key.clone(), load_history(&repo));
        }
        let history = self.history.get(&key).cloned().unwrap_or_default();
        self.suggestion_subjects = rank_suggestions(&self.checked, &history, &self.quick_paste);
        self.apply_suggestion_filter(cx);
    }

    fn apply_suggestion_filter(&mut self, cx: &mut Context<Self>) {
        let query = self.subject.read(cx).value().to_string();
        self.suggestions = filter_suggestions(&self.suggestion_subjects, &query);
    }

    fn set_diff(&mut self, text: &str) {
        self.diff_lines = if text.trim().is_empty() {
            Vec::new()
        } else {
            text.lines().map(str::to_string).collect()
        };
        self.diff_list
            .reset_with_uniform_height(self.diff_lines.len(), px(DIFF_LINE_HINT_PX));
    }

    fn load_diff(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.selected.clone() else {
            self.set_diff("");
            return;
        };
        let Some(status) = self.current() else {
            self.set_diff("");
            return;
        };
        if status.files.is_empty() {
            self.set_diff("");
            return;
        }
        let Some(index) = self.focused_file else {
            self.set_diff("");
            return;
        };
        let Some(file) = status.files.get(index).cloned() else {
            self.set_diff("");
            return;
        };
        cx.spawn(async move |this, cx| {
            let text = cx
                .background_executor()
                .spawn(async move { diff_text(&repo, &file.path, &file.status) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.set_diff(&text);
                cx.notify();
            });
        })
        .detach();
    }

    fn checked_paths(&self) -> Vec<String> {
        let Some(status) = self.current() else {
            return Vec::new();
        };
        status
            .files
            .iter()
            .filter(|file| self.checked.contains(&file.path))
            .map(|file| file.path.clone())
            .collect()
    }

    fn can_commit(&self, cx: &App) -> bool {
        !self.busy
            && self.current().is_some()
            && !self.checked_paths().is_empty()
            && !self.subject.read(cx).value().trim().is_empty()
    }

    fn run_commit(&mut self, push_after: bool, cx: &mut Context<Self>) {
        if !self.can_commit(cx) {
            return;
        }
        let Some(repo) = self.selected.clone() else {
            return;
        };
        let paths = self.checked_paths();
        let subject = self.subject.read(cx).value().to_string();
        let root = self.project_root.clone();
        self.busy = true;
        self.status = if push_after {
            format!(
                "Committing and pushing {}…",
                repo.file_name().unwrap_or_default().to_string_lossy()
            )
        } else {
            format!(
                "Committing {}…",
                repo.file_name().unwrap_or_default().to_string_lossy()
            )
        };
        let (cancel, toast) = crate::toast::begin_countdown(cx, &self.status);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn({
                    let repo = repo.clone();
                    async move {
                        crate::job_cancel::install(&job_cancel);
                        let result = (|| {
                            let committed = commit_selected(&repo, &paths, &subject)?;
                            if push_after {
                                match push_branch(&repo) {
                                    Ok(detail) => Ok(format!("{committed} · {detail}")),
                                    Err(err) => Err(format!("Committed, push failed: {err}")),
                                }
                            } else {
                                Ok(committed)
                            }
                        })();
                        crate::job_cancel::clear();
                        result
                    }
                })
                .await;
            let status = cx
                .background_executor()
                .spawn({
                    let repo = repo.clone();
                    let root = root.clone();
                    async move { check_one(&root, &repo) }
                })
                .await;
            let summary = cx
                .background_executor()
                .spawn(async move { day_summary(&root) })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                crate::toast::close(cx, toast);
                if cancel.is_cancelled() {
                    crate::toast::show(cx, "Cancelled", 1800, true);
                    this.busy = false;
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                this.busy = false;
                this.summary = summary;
                this.history.remove(&repo.to_string_lossy().to_string());
                match outcome {
                    Ok(detail) => {
                        this.status = detail;
                        this.subject
                            .update(cx, |input, cx| input.set_value("", window, cx));
                    }
                    Err(err) => this.status = err,
                }
                let mut next = this.statuses.clone();
                if let Some(slot) = next.iter_mut().find(|row| row.path == status.path) {
                    *slot = status;
                }
                this.apply_statuses(ops::order_statuses(next, Some(&repo)), true, cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn run_push(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.selected.clone() else {
            return;
        };
        let root = self.project_root.clone();
        self.busy = true;
        self.status = format!(
            "Pushing {}…",
            repo.file_name().unwrap_or_default().to_string_lossy()
        );
        let (cancel, toast) = crate::toast::begin_countdown(cx, &self.status);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn({
                    let repo = repo.clone();
                    async move {
                        crate::job_cancel::install(&job_cancel);
                        let outcome = push_branch(&repo);
                        crate::job_cancel::clear();
                        outcome
                    }
                })
                .await;
            let status = cx
                .background_executor()
                .spawn({
                    let repo = repo.clone();
                    async move { check_one(&root, &repo) }
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                crate::toast::close(cx, toast);
                if cancel.is_cancelled() {
                    crate::toast::show(cx, "Cancelled", 1800, true);
                    this.busy = false;
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                this.busy = false;
                this.status = match outcome {
                    Ok(detail) => detail,
                    Err(err) => err,
                };
                let mut next = this.statuses.clone();
                if let Some(slot) = next.iter_mut().find(|row| row.path == status.path) {
                    *slot = status;
                }
                this.apply_statuses(ops::order_statuses(next, Some(&repo)), true, cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn run_push_all(&mut self, cx: &mut Context<Self>) {
        let repos: Vec<PathBuf> = self
            .statuses
            .iter()
            .filter(|row| row.unpushed > 0 && !row.is_local())
            .map(|row| row.path.clone())
            .collect();
        if repos.is_empty() {
            self.status = "No repositories with unpushed commits".into();
            cx.notify();
            return;
        }
        let root = self.project_root.clone();
        self.busy = true;
        self.status = format!("Pushing {} repositories…", repos.len());
        let (cancel, toast) = crate::toast::begin_countdown(cx, &self.status);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let report = cx
                .background_executor()
                .spawn({
                    let root = root.clone();
                    async move {
                        crate::job_cancel::install(&job_cancel);
                        let mut lines = Vec::new();
                        for repo in &repos {
                            if crate::job_cancel::cancelled() {
                                break;
                            }
                            match push_branch(repo) {
                                Ok(detail) => lines.push(format!("{}: {detail}", repo.display())),
                                Err(err) => lines.push(format!("{}: {err}", repo.display())),
                            }
                        }
                        let statuses = scan_all(&root);
                        crate::job_cancel::clear();
                        (lines.join("\n"), statuses)
                    }
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                crate::toast::close(cx, toast);
                if cancel.is_cancelled() {
                    crate::toast::show(cx, "Cancelled", 1800, true);
                    this.busy = false;
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                this.busy = false;
                this.status = report.0;
                this.apply_statuses(report.1, true, cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn check_current(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.selected.clone() else {
            self.status = "Select a repository".into();
            cx.notify();
            return;
        };
        let root = self.project_root.clone();
        self.status = format!(
            "Checking {}…",
            repo.file_name().unwrap_or_default().to_string_lossy()
        );
        let (cancel, toast) = crate::toast::begin_countdown(cx, &self.status);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let status = cx
                .background_executor()
                .spawn({
                    let repo = repo.clone();
                    async move {
                        crate::job_cancel::install(&job_cancel);
                        let status = check_one(&root, &repo);
                        crate::job_cancel::clear();
                        status
                    }
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                crate::toast::close(cx, toast);
                if cancel.is_cancelled() {
                    crate::toast::show(cx, "Cancelled", 1800, true);
                    cx.notify();
                    return;
                }
                let mut next = this.statuses.clone();
                if let Some(slot) = next.iter_mut().find(|row| row.path == status.path) {
                    *slot = status.clone();
                } else {
                    next.push(status.clone());
                }
                this.apply_statuses(ops::order_statuses(next, Some(&repo)), false, cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn add_repositories(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Add repository or folder".into()),
        });
        let root = self.project_root.clone();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(folder) = paths.into_iter().next() else {
                return;
            };
            let result = cx
                .background_executor()
                .spawn({
                    let root = root.clone();
                    async move { add_git_root(&root, &folder) }
                })
                .await;
            let statuses = cx
                .background_executor()
                .spawn(async move { scan_all(&root) })
                .await;
            let _ = this.update(cx, |this, cx| {
                let attention = result.2.iter().filter(|repo| repo.status.is_some()).count();
                this.status = format!(
                    "{} · Found {} repository(ies), {attention} need a commit or push",
                    result.1,
                    result.2.iter().filter(|repo| repo.path.is_dir()).count()
                );
                this.apply_statuses(statuses, false, cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn discard_checked(&mut self, cx: &mut Context<Self>) {
        let paths = self.checked_paths();
        if paths.is_empty() {
            return;
        }
        if self.confirm_discard.as_ref() != Some(&paths) {
            self.confirm_discard = Some(paths);
            self.status = "Discard the checked files? Click Discard again to confirm.".into();
            cx.notify();
            return;
        }
        let Some(repo) = self.selected.clone() else {
            return;
        };
        let root = self.project_root.clone();
        self.confirm_discard = None;
        self.busy = true;
        let noun = if paths.len() == 1 { "file" } else { "files" };
        let (cancel, toast) =
            crate::toast::begin_countdown(cx, &format!("Discarding {} {noun}…", paths.len()));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let outcome = cx
                .background_executor()
                .spawn({
                    let repo = repo.clone();
                    async move {
                        crate::job_cancel::install(&job_cancel);
                        let outcome = discard_paths(&repo, &paths);
                        crate::job_cancel::clear();
                        outcome
                    }
                })
                .await;
            let status = cx
                .background_executor()
                .spawn({
                    let repo = repo.clone();
                    async move { check_one(&root, &repo) }
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                crate::toast::close(cx, toast);
                if cancel.is_cancelled() {
                    crate::toast::show(cx, "Cancelled", 1800, true);
                    this.busy = false;
                    this.status = "Cancelled".into();
                    cx.notify();
                    return;
                }
                this.busy = false;
                this.status = match outcome {
                    Ok(detail) => detail,
                    Err(err) => err,
                };
                let mut next = this.statuses.clone();
                if let Some(slot) = next.iter_mut().find(|row| row.path == status.path) {
                    *slot = status;
                }
                this.apply_statuses(ops::order_statuses(next, Some(&repo)), false, cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn discard_selected_repo(&mut self, cx: &mut Context<Self>) {
        let Some(status) = self.current().cloned() else {
            return;
        };
        let paths: Vec<String> = status.files.iter().map(|file| file.path.clone()).collect();
        if paths.is_empty() {
            self.status = "No uncommitted changes in the selected repository".into();
            cx.notify();
            return;
        }
        if !self.confirm_discard_repo {
            self.confirm_discard_repo = true;
            self.status =
                format!(
                "Discard all uncommitted changes in {}? Click Discard repository again to confirm.",
                status.path.file_name().and_then(|name| name.to_str()).unwrap_or("repository")
            );
            cx.notify();
            return;
        }
        self.checked = paths.iter().cloned().collect();
        self.confirm_discard = Some(paths);
        self.confirm_discard_repo = false;
        self.discard_checked(cx);
    }

    fn load_charts(&mut self, force: bool, cx: &mut Context<Self>) {
        if self.chart_ready && !force {
            self.present_charts();
            return;
        }
        self.chart_status = "Loading commits…".into();
        let root = self.project_root.clone();
        let scope = self.chart_scope.clone();
        let (cancel, toast) = crate::toast::begin_countdown(cx, "Loading commits…");
        cx.spawn(async move |this, cx| {
            let job_cancel = cancel.clone();
            let payload = cx
                .background_executor()
                .spawn(async move {
                    crate::job_cancel::install(&job_cancel);
                    ensure_day_cache(&root, force);
                    let years = commit_years(&root, &scope);
                    let start = CivilDateKey {
                        year: 1970,
                        month: 1,
                        day: 1,
                    };
                    let end = CivilDateKey::from(CivilDate::today());
                    let counts = commits_by_day(&root, &scope, start, end);
                    crate::job_cancel::clear();
                    (years, counts)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                crate::toast::close(cx, toast);
                if cancel.is_cancelled() {
                    this.chart_status = "Chart load cancelled".into();
                    crate::toast::show(cx, "Cancelled", 1800, true);
                    cx.notify();
                    return;
                }
                this.chart_years = payload.0;
                this.chart_counts = payload.1;
                this.chart_ready = true;
                this.present_charts();
                cx.notify();
            });
        })
        .detach();
    }

    fn period_bounds(&self) -> Option<(CivilDate, CivilDate)> {
        let today = CivilDate::today();
        match self.chart_period {
            Period::All => None,
            Period::Last365 => Some((today.add_days(-364), today)),
            Period::Year(year) => Some((CivilDate::new(year, 1, 1), CivilDate::new(year, 12, 31))),
        }
    }

    fn present_charts(&mut self) {
        let total: i32 = match self.period_bounds() {
            None => self.chart_counts.values().sum(),
            Some((start, end)) => self
                .chart_counts
                .iter()
                .filter(|(day, _)| {
                    let date = day.to_civil();
                    ops::date_key_cmp(date, start) != std::cmp::Ordering::Less
                        && ops::date_key_cmp(date, end) != std::cmp::Ordering::Greater
                })
                .map(|(_, value)| *value)
                .sum(),
        };
        let noun = if total == 1 { "commit" } else { "commits" };
        self.chart_status = if matches!(self.chart_period, Period::All) {
            format!("{total} {noun} across all years")
        } else {
            format!("{total} {noun} in the selected period")
        };
    }

    fn render_titlebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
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
                    .id("git-caption")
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
                        "Git commit - Harrix Swiss Knife",
                        p.text,
                    ))
                    .child(crate::caption_chrome::caption_tabs(
                        "git-tabs",
                        ["Commit", "Charts"],
                        if self.page == Page::Commit { 0 } else { 1 },
                        p.text_secondary,
                        p.text,
                        p.accent,
                        cx.listener(|this, index: &usize, _, cx| {
                            this.page = if *index == 0 {
                                Page::Commit
                            } else {
                                Page::Charts
                            };
                            if this.page == Page::Charts {
                                this.load_charts(false, cx);
                            }
                            cx.notify();
                        }),
                    ))
                    .child(div().flex_1())
                    .child(crate::caption_chrome::caption_theme_toggle(
                        "git-theme",
                        "git-theme-btn",
                        self.dark,
                        p.text,
                        cx.listener(|this, _, _, cx| this.toggle_theme(cx)),
                    )),
            )
    }

    fn render_commit_page(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let push_visible = self
            .statuses
            .iter()
            .any(|row| row.unpushed > 0 && !row.is_local());
        let is_local = self.current().is_some_and(RepoStatus::is_local);
        let can_commit = self.can_commit(cx);
        let can_push = !self.busy
            && self
                .current()
                .is_some_and(|row| !row.is_local() && row.unpushed > 0);
        let files_empty = self.current().is_none_or(|row| row.files.is_empty());
        let unpushed_note = self
            .current()
            .filter(|row| row.files.is_empty() && row.unpushed > 0);
        let push_all_tip = {
            let pushable: Vec<_> = self
                .statuses
                .iter()
                .filter(|row| row.unpushed > 0 && !row.is_local())
                .collect();
            if pushable.is_empty() {
                "Push every listed repository that has commits not on the remote".to_string()
            } else {
                let repo_noun = if pushable.len() == 1 {
                    "repository"
                } else {
                    "repositories"
                };
                let commit_total: i32 = pushable.iter().map(|row| row.unpushed).sum();
                let commit_noun = if commit_total == 1 {
                    "commit"
                } else {
                    "commits"
                };
                format!(
                    "Push {} {repo_noun} ({commit_total} {commit_noun} not on the remote)",
                    pushable.len()
                )
            }
        };
        v_flex()
            .size_full()
            .px_4()
            .pt_1()
            .pb_3()
            .gap_2()
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child(self.status.clone()),
                    )
                    .child(
                        Button::new("git-add")
                            .icon(LucideIcon::FolderPlus)
                            .label("Add repositories")
                            .tooltip("Add a repository or a folder to config.json")
                            .disabled(self.busy)
                            .on_click(cx.listener(|this, _, _, cx| this.add_repositories(cx))),
                    )
                    .child(
                        Button::new("git-check")
                            .icon(LucideIcon::RefreshCw)
                            .label("Check")
                            .tooltip("Re-check the selected repository")
                            .disabled(self.busy)
                            .on_click(cx.listener(|this, _, _, cx| this.check_current(cx))),
                    )
                    .child(
                        Button::new("git-check-all")
                            .icon(LucideIcon::RefreshCw)
                            .label("Check all repositories")
                            .tooltip("Scan every repository under paths_git_roots")
                            .disabled(self.busy)
                            .on_click(cx.listener(|this, _, _, cx| this.start_scan(cx))),
                    )
                    .when(push_visible, |row| {
                        row.child(
                            Button::new("git-push-all")
                                .icon(LucideIcon::ArrowUpFromLine)
                                .label("Push all repositories")
                                .tooltip(push_all_tip.clone())
                                .disabled(self.busy)
                                .on_click(cx.listener(|this, _, _, cx| this.run_push_all(cx))),
                        )
                    }),
            )
            .child(
                h_flex()
                    .id("git-commit-panes")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                        this.drag_split(event, window, cx);
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            this.end_split(window, cx);
                        }),
                    )
                    .child(self.render_repos(&p, cx))
                    .child(crate::splitter::handle(
                        "git-h0",
                        p.accent,
                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                            crate::splitter::begin(
                                &mut this.split_drag,
                                0,
                                0,
                                this.panes[0],
                                crate::splitter::down_x(event),
                            );
                            cx.notify();
                        }),
                    ))
                    .child(self.render_middle(
                        window,
                        &p,
                        cx,
                        is_local,
                        can_commit,
                        can_push,
                        files_empty,
                    ))
                    .child(crate::splitter::handle(
                        "git-h1",
                        p.accent,
                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                            crate::splitter::begin(
                                &mut this.split_drag,
                                0,
                                1,
                                this.panes[1],
                                crate::splitter::down_x(event),
                            );
                            cx.notify();
                        }),
                    ))
                    .child(self.render_diff(&p, cx, unpushed_note, can_push)),
            )
    }

    fn render_repos(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let attention: Vec<_> = self
            .statuses
            .iter()
            .filter(|row| row.needs_attention())
            .cloned()
            .collect();
        let other: Vec<_> = self
            .statuses
            .iter()
            .filter(|row| !row.needs_attention())
            .cloned()
            .collect();
        let mut list = v_flex().w_full().gap_0();
        if !attention.is_empty() {
            list = list.child(section_header(
                format!("Needs commit or push ({})", attention.len()),
                p,
            ));
            for row in attention {
                list = list.child(self.repo_row(row, p, cx));
            }
        }
        if !other.is_empty() {
            list = list.child(section_header(format!("Other ({})", other.len()), p));
            for row in other {
                list = list.child(self.repo_row(row, p, cx));
            }
        }
        v_flex()
            .w(px(self.panes[0]))
            .h_full()
            .min_h_0()
            .gap_2()
            .child(
                div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child("Repositories"),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .rounded_md()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .child(
                        div()
                            .id("git-repos")
                            .size_full()
                            .flex()
                            .flex_col()
                            .pr(px(12.))
                            .overflow_y_scroll()
                            .track_scroll(&self.repos_scroll)
                            .child(list),
                    )
                    .child(crate::scroll_pane::bar(&self.repos_scroll)),
            )
            .child(self.render_summary(p))
    }

    fn repo_row(&self, row: RepoStatus, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected.as_ref() == Some(&row.path);
        let path = row.path.clone();
        let icon = match row.access_kind.as_str() {
            "private" => LucideIcon::FolderLock,
            "public" => LucideIcon::Cloud,
            "remote" => LucideIcon::FolderSymlink,
            _ => LucideIcon::FolderGit,
        };
        let color = if row.needs_attention() {
            p.text
        } else {
            p.text_secondary
        };
        let tip = row.tooltip();
        h_flex()
            .id(SharedString::from(format!("repo-{}", row.path.display())))
            .w_full()
            .px_2()
            .py_1()
            .gap_2()
            .items_center()
            .cursor_pointer()
            .when(selected, |el| el.bg(p.selection))
            .hover(|el| el.bg(p.hover))
            .tooltip({
                let tip = tip.clone();
                move |window, cx| Tooltip::new(tip.clone()).build(window, cx)
            })
            .on_click(cx.listener({
                let path = path.clone();
                move |this, _, _, cx| {
                    this.select_repo(path.clone(), cx);
                    cx.notify();
                }
            }))
            .context_menu({
                let view = cx.entity();
                let path = path.clone();
                move |menu, _, cx| {
                    crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                    let _ = view.update(cx, |this, cx| {
                        this.select_repo(path.clone(), cx);
                        cx.notify();
                    });
                    menu.item(crate::app_menu::view_item(
                        "Discard changes",
                        LucideIcon::Undo2,
                        view.clone(),
                        |this, _, cx| this.discard_selected_repo(cx),
                    ))
                }
            })
            .child(Icon::new(icon).text_color(if row.access_kind == "private" {
                p.caution
            } else if row.access_kind == "local" {
                p.text_secondary
            } else {
                p.accent
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_sm()
                    .text_color(color)
                    .child(row.list_label()),
            )
    }

    fn render_summary(&self, p: &Palette) -> impl IntoElement {
        v_flex()
            .id("git-commit-summary")
            .w_full()
            .gap_2()
            .p_2()
            .rounded_md()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .tooltip(crate::tooltip::hover(
                "Commits created today and yesterday on local branches. Public and private are GitHub repositories.",
            ))
            .child(day_card("Today", &self.summary.today, true, p))
            .child(day_card("Yesterday", &self.summary.yesterday, false, p))
    }

    fn render_middle(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
        is_local: bool,
        can_commit: bool,
        can_push: bool,
        files_empty: bool,
    ) -> impl IntoElement {
        let commit_push_tip = if can_commit {
            if is_local {
                "Local repositories are not pushed"
            } else {
                "Commit selected files, then push all unpushed commits"
            }
        } else if self.busy {
            "Busy"
        } else if self.current().is_none() {
            "Select a repository"
        } else if self.checked_paths().is_empty() {
            "Select files to commit"
        } else if self.subject.read(cx).value().trim().is_empty() {
            "Enter a commit message"
        } else {
            "Cannot commit"
        };
        let push_tip = match self.current() {
            None => "Select a repository".to_string(),
            Some(row) if row.is_local() => "Local repositories are not pushed".into(),
            Some(row) if row.unpushed <= 0 => "Nothing to push".into(),
            Some(row) => {
                let noun = if row.unpushed == 1 {
                    "commit"
                } else {
                    "commits"
                };
                format!("Push {} {noun}", row.unpushed)
            }
        };
        let files = self
            .current()
            .map(|row| row.files.clone())
            .unwrap_or_default();
        let mut file_list = v_flex().w_full();
        for (index, file) in files.iter().enumerate() {
            let checked = self.checked.contains(&file.path);
            let focused = self.focused_file == Some(index);
            let path = file.path.clone();
            let copy_path = file.path.clone();
            let copy_name = file.path.clone();
            let (glyph, caption) = file_glyph(&file.status);
            let glyph_icon = match glyph {
                "plus" => LucideIcon::SquarePlus,
                "minus" => LucideIcon::SquareMinus,
                _ => LucideIcon::Square,
            };
            let glyph_color = match glyph {
                "plus" => p.success,
                "minus" => p.critical,
                _ => p.caution,
            };
            file_list = file_list.child(
                h_flex()
                    .id(SharedString::from(format!("file-{index}")))
                    .w_full()
                    .px_2()
                    .py_1()
                    .gap_2()
                    .items_center()
                    .when(focused, |el| el.bg(p.selection))
                    .hover(|el| el.bg(p.hover))
                    .child(
                        Checkbox::new(SharedString::from(format!("file-check-{index}")))
                            .checked(checked)
                            .on_click(cx.listener({
                                let path = path.clone();
                                move |this, checked: &bool, _, cx| {
                                    if *checked {
                                        this.checked.insert(path.clone());
                                    } else {
                                        this.checked.remove(&path);
                                    }
                                    this.rebuild_suggestions(cx);
                                    cx.notify();
                                }
                            })),
                    )
                    .child(Icon::new(glyph_icon).text_color(glyph_color))
                    .child(
                        div()
                            .id(SharedString::from(format!("file-path-{index}")))
                            .flex_1()
                            .min_w_0()
                            .text_sm()
                            .text_color(p.text)
                            .cursor_pointer()
                            .tooltip({
                                let caption = caption.to_string();
                                let path = path.clone();
                                move |window, cx| {
                                    Tooltip::new(format!("{caption}: {path}")).build(window, cx)
                                }
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.focused_file = Some(index);
                                this.load_diff(cx);
                                cx.notify();
                            }))
                            .child(path.clone()),
                    )
                    .child(
                        Button::new(SharedString::from(format!("file-copy-{index}")))
                            .ghost()
                            .icon(LucideIcon::ClipboardCopy)
                            .tooltip("Copy relative path")
                            .on_click(cx.listener(move |_, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(copy_path.clone()));
                            })),
                    )
                    .child(
                        Button::new(SharedString::from(format!("file-copy-name-{index}")))
                            .ghost()
                            .icon(LucideIcon::File)
                            .tooltip("Copy file name")
                            .on_click(cx.listener(move |_, _, _, cx| {
                                let name = std::path::Path::new(&copy_name)
                                    .file_name()
                                    .and_then(|value| value.to_str())
                                    .unwrap_or(&copy_name);
                                cx.write_to_clipboard(ClipboardItem::new_string(name.to_string()));
                            })),
                    ),
            );
        }

        let mut suggestions = v_flex().w_full();
        for (index, (subject, matched)) in self.suggestions.iter().enumerate() {
            let text = subject.clone();
            suggestions = suggestions.child(
                div()
                    .id(SharedString::from(format!("sug-{index}")))
                    .w_full()
                    .px_2()
                    .py_1()
                    .text_sm()
                    .text_color(if *matched { p.text } else { p.text_secondary })
                    .cursor_pointer()
                    .hover(|el| el.bg(p.hover))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.subject.update(cx, |input, cx| {
                            input.set_value(text.clone(), window, cx);
                        });
                        cx.notify();
                    }))
                    .child(subject.clone()),
            );
        }

        let suggestion_empty = if files_empty {
            "No suggestions — working tree is clean."
        } else if !self.subject.read(cx).value().trim().is_empty() && self.suggestions.is_empty() {
            "No suggestions match the commit title."
        } else {
            "No suggestions for the selected files."
        };

        v_flex()
            .w(px(self.panes[1]))
            .h_full()
            .min_h_0()
            .gap_2()
            .child(
                div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child("Changed files"),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .rounded_md()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .child(
                        div()
                            .id("git-files")
                            .size_full()
                            .flex()
                            .flex_col()
                            .pr(px(12.))
                            .overflow_y_scroll()
                            .track_scroll(&self.files_scroll)
                            .when(files_empty, |el| {
                                el.child(
                                    div()
                                        .p_3()
                                        .text_sm()
                                        .text_color(p.text_secondary)
                                        .child("No changed files.\nWorking tree is clean."),
                                )
                            })
                            .when(!files_empty, |el| el.child(file_list)),
                    )
                    .child(crate::scroll_pane::bar(&self.files_scroll)),
            )
            .when(!files_empty, |col| {
                col.child(
                    Button::new("git-discard")
                        .icon(LucideIcon::Undo2)
                        .label(if self.confirm_discard.is_some() {
                            "Confirm discard"
                        } else {
                            "Discard changes"
                        })
                        .disabled(self.busy)
                        .on_click(cx.listener(|this, _, _, cx| this.discard_checked(cx))),
                )
                .child(
                    Button::new("git-discard-repo")
                        .icon(LucideIcon::Undo2)
                        .label(if self.confirm_discard_repo {
                            "Confirm discard repository"
                        } else {
                            "Discard repository"
                        })
                        .disabled(self.busy)
                        .on_click(cx.listener(|this, _, _, cx| this.discard_selected_repo(cx))),
                )
            })
            .child(
                div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child("Commit title"),
            )
            .child(crate::field_chrome::wrap(
                &self.subject,
                window,
                cx,
                Input::new(&self.subject),
            ))
            .child(
                div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child("Suggestions"),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .rounded_md()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .child(
                        div()
                            .id("git-suggestions")
                            .size_full()
                            .flex()
                            .flex_col()
                            .pr(px(12.))
                            .overflow_y_scroll()
                            .track_scroll(&self.suggestions_scroll)
                            .when(self.suggestions.is_empty(), |el| {
                                el.child(
                                    div()
                                        .p_3()
                                        .text_sm()
                                        .text_color(p.text_secondary)
                                        .child(suggestion_empty),
                                )
                            })
                            .when(!self.suggestions.is_empty(), |el| el.child(suggestions)),
                    )
                    .child(crate::scroll_pane::bar(&self.suggestions_scroll)),
            )
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .when(!is_local, |row| {
                        row.child(
                            Button::new("git-commit-push")
                                .primary()
                                .icon(LucideIcon::ArrowUpFromLine)
                                .label("Commit & push")
                                .tooltip(commit_push_tip)
                                .disabled(!can_commit)
                                .on_click(cx.listener(|this, _, _, cx| this.run_commit(true, cx))),
                        )
                    })
                    .child({
                        let mut button = Button::new("git-commit")
                            .icon(LucideIcon::GitCommitHorizontal)
                            .label("Commit")
                            .disabled(!can_commit)
                            .on_click(cx.listener(|this, _, _, cx| this.run_commit(false, cx)));
                        if is_local {
                            button = button.primary();
                        }
                        button
                    })
                    .when(!is_local, |row| {
                        row.child({
                            let mut button = Button::new("git-push")
                                .icon(LucideIcon::ArrowUpFromLine)
                                .label("Push")
                                .tooltip(push_tip.clone())
                                .disabled(!can_push)
                                .on_click(cx.listener(|this, _, _, cx| this.run_push(cx)));
                            if can_push && files_empty {
                                button = button.primary();
                            }
                            button
                        })
                    })
                    .child(
                        Button::new("git-desktop")
                            .icon(LucideIcon::Github)
                            .label("Open in GitHub Desktop")
                            .disabled(self.selected.is_none())
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(repo) = this.selected.clone() {
                                    this.status = match open_github_desktop(&repo) {
                                        Ok(_) => format!("Opened {}", repo.display()),
                                        Err(err) => err,
                                    };
                                    cx.notify();
                                }
                            })),
                    ),
            )
    }

    fn render_diff_line(&self, index: usize) -> AnyElement {
        let p = self.palette();
        let Some(line) = self.diff_lines.get(index) else {
            return div().into_any_element();
        };
        let (fg, bg) = match diff_line_kind(line) {
            "add" => (p.success, Some(p.success_bg)),
            "delete" => (p.critical, Some(p.critical_bg)),
            "hunk" => (p.caution, Some(p.caution_bg)),
            "meta" => (p.text_secondary, None),
            _ => (p.text, None),
        };
        div()
            .id(SharedString::from(format!("diff-{index}")))
            .w_full()
            .pl_2()
            .pr(px(20.))
            .font_family("JetBrains Mono")
            .text_xs()
            .text_color(fg)
            .when_some(bg, |row, bg| row.bg(bg))
            .child(line.clone())
            .into_any_element()
    }

    fn render_diff(
        &self,
        p: &Palette,
        cx: &mut Context<Self>,
        unpushed: Option<&RepoStatus>,
        can_push: bool,
    ) -> impl IntoElement {
        let note = || v_flex().w_full().p_3().font_family("JetBrains Mono");
        let body = if let Some(status) = unpushed {
            let noun = if status.unpushed == 1 {
                "commit"
            } else {
                "commits"
            };
            note()
                .gap_2()
                .child(
                    div().text_sm().text_color(p.text).child(format!(
                        "{} {noun} on this repository are not on the remote. The working tree is clean.",
                        status.unpushed
                    )),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(p.text_secondary)
                        .child("Nothing to commit in this repository."),
                )
                .child(
                    Button::new("git-push-these")
                        .primary()
                        .icon(LucideIcon::ArrowUpFromLine)
                        .label(format!("Push {} {noun}", status.unpushed))
                        .tooltip(format!("Push {} {noun}", status.unpushed))
                        .disabled(!can_push)
                        .on_click(cx.listener(|this, _, _, cx| this.run_push(cx))),
                )
                .into_any_element()
        } else if self.diff_lines.is_empty() {
            note()
                .child(
                    div()
                        .text_sm()
                        .text_color(p.text_secondary)
                        .child("No diff to show.\nSelect a changed file to view its diff."),
                )
                .into_any_element()
        } else {
            // Long lines wrap, so the rows have different heights.
            let entity = cx.entity();
            let lines = list(self.diff_list.clone(), move |ix, _, cx| {
                entity.read(cx).render_diff_line(ix)
            })
            .size_full();
            crate::table_list::frame("git-diff", &self.diff_list, lines).into_any_element()
        };
        v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .min_h_0()
            .gap_2()
            .child(div().text_sm().text_color(p.text_secondary).child("Diff"))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .rounded_md()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .child(body),
            )
    }

    fn render_charts(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let mut radios = v_flex().w_full().gap_1();
        for (key, label) in SCOPES {
            let checked = self.chart_scope == *key;
            let scope = (*key).to_string();
            radios = radios.child(
                Radio::new(SharedString::from(format!("scope-{key}")))
                    .label(*label)
                    .checked(checked)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.chart_scope = scope.clone();
                        this.chart_ready = false;
                        this.load_charts(false, cx);
                        cx.notify();
                    })),
            );
        }
        let period_label = self.period_label();
        let can_prev = self.period_index() > 0;
        let can_next = self.period_index() + 1 < self.period_steps().len();

        let (start, end) = self.period_bounds().unwrap_or_else(|| {
            let today = CivilDate::today();
            let first = self
                .chart_counts
                .keys()
                .map(|day| day.to_civil())
                .min_by(|a, b| ops::date_key_cmp(*a, *b))
                .unwrap_or(today);
            (first, today)
        });
        let stats = period_stats(&self.chart_counts, start, end);
        let title = SCOPES
            .iter()
            .find(|(key, _)| *key == self.chart_scope)
            .map(|(_, label)| *label)
            .unwrap_or("Commits");

        h_flex()
            .flex_1()
            .size_full()
            .items_start()
            .gap_3()
            .p_3()
            .child(
                v_flex()
                    .w(px(220.))
                    .flex_shrink_0()
                    .h_full()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child("Repositories"),
                    )
                    .child(radios),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .min_h_0()
                    .gap_2()
                    .child(
                        h_flex()
                            .w_full()
                            .gap_2()
                            .items_center()
                            .child(div().text_sm().text_color(p.text_secondary).child("Period"))
                            .child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(p.border)
                                    .bg(p.tile_bg)
                                    .text_sm()
                                    .text_color(p.text)
                                    .child(period_label),
                            )
                            .child(
                                Button::new("git-period-prev")
                                    .icon(LucideIcon::ChevronLeft)
                                    .tooltip("Previous period")
                                    .disabled(!can_prev)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.step_period(-1);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("git-period-next")
                                    .icon(LucideIcon::ChevronRight)
                                    .tooltip("Next period")
                                    .disabled(!can_next)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.step_period(1);
                                        cx.notify();
                                    })),
                            )
                            .child(div().flex_1())
                            .child(
                                Button::new("git-chart-refresh")
                                    .icon(LucideIcon::RefreshCw)
                                    .label("Refresh")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.chart_ready = false;
                                        this.load_charts(true, cx);
                                    })),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_4()
                            .child(metric("Total", stats.0, &p))
                            .child(metric("Active days", stats.1, &p))
                            .child(metric("Current streak", stats.2, &p))
                            .child(metric("Longest streak", stats.3, &p)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(title),
                    )
                    .child(self.render_heatmap(start, end, &p))
                    .when(!matches!(self.chart_period, Period::All), |col| {
                        col.child(self.render_timeline(start, end, &p))
                    })
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child(self.chart_status.clone()),
                    ),
            )
    }

    fn period_steps(&self) -> Vec<Period> {
        let mut steps = vec![Period::Last365];
        steps.extend(self.chart_years.iter().copied().map(Period::Year));
        steps.push(Period::All);
        steps
    }

    fn period_index(&self) -> usize {
        self.period_steps()
            .iter()
            .position(|period| *period == self.chart_period)
            .unwrap_or(0)
    }

    fn period_label(&self) -> String {
        match self.chart_period {
            Period::Last365 => "Last 365 days".into(),
            Period::Year(year) => year.to_string(),
            Period::All => "All".into(),
        }
    }

    fn step_period(&mut self, delta: i32) {
        let steps = self.period_steps();
        let next = self.period_index() as i32 + delta;
        if next < 0 || next as usize >= steps.len() {
            return;
        }
        self.chart_period = steps[next as usize];
        self.present_charts();
    }

    fn render_heatmap(&self, start: CivilDate, end: CivilDate, p: &Palette) -> impl IntoElement {
        let lead = (weekday_mon0(start) + 1) % 7;
        let mut cursor = start.add_days(-(lead as i32));
        let mut months = h_flex().gap_1().pl(px(34.));
        let mut weeks = h_flex().gap_1();
        let mut month_groups: Vec<(u32, usize)> = Vec::new();
        while ops::date_key_cmp(cursor, end) != std::cmp::Ordering::Greater {
            let mut week_month = 0_u32;
            let mut col = v_flex().gap_1().flex_shrink_0();
            for _ in 0..7 {
                let in_range = ops::date_key_cmp(cursor, start) != std::cmp::Ordering::Less
                    && ops::date_key_cmp(cursor, end) != std::cmp::Ordering::Greater;
                if in_range && week_month == 0 {
                    week_month = cursor.month;
                }
                let count = self
                    .chart_counts
                    .get(&CivilDateKey::from(cursor))
                    .copied()
                    .unwrap_or(0);
                let fill = if !in_range {
                    hexa(0x00_00_00, 0.0)
                } else if count <= 0 {
                    hexa(0xEB_EB_EB, 1.0)
                } else if count <= 2 {
                    hexa(0xC5_D8_EE, 1.0)
                } else if count <= 5 {
                    hexa(0x7A_A6_D4, 1.0)
                } else {
                    p.accent
                };
                let ink = if count >= 6 {
                    hexa(0xFF_FF_FF, 0.95)
                } else {
                    hexa(0x1A_1A_1A, 0.82)
                };
                col = col.child(
                    div()
                        .size(px(16.))
                        .flex_shrink_0()
                        .rounded_sm()
                        .bg(fill)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .text_color(ink)
                        .when(in_range, |cell| cell.child(cursor.day.to_string())),
                );
                cursor = cursor.add_days(1);
            }
            if week_month != 0 {
                match month_groups.last_mut() {
                    Some((month, count)) if *month == week_month => *count += 1,
                    _ => month_groups.push((week_month, 1)),
                }
            }
            weeks = weeks.child(col);
        }
        for (month, count) in month_groups {
            let width = (count as f32) * 16. + (count.saturating_sub(1) as f32) * 4.;
            months = months.child(
                div()
                    .w(px(width))
                    .flex_shrink_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(month_abbr(month)),
            );
        }
        let mut days = v_flex().gap_1().pt(px(16.));
        for label in ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"] {
            days = days.child(
                div()
                    .h(px(16.))
                    .w(px(30.))
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(label),
            );
        }
        div()
            .relative()
            .w_full()
            .overflow_hidden()
            .rounded_md()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .child(
                div()
                    .id("git-heatmap")
                    .w_full()
                    .pb(px(12.))
                    .overflow_x_scroll()
                    .track_scroll(&self.heatmap_scroll)
                    .p_2()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(months)
                            .child(h_flex().gap_2().child(days).child(weeks)),
                    ),
            )
            .child(crate::scroll_pane::bar_both(&self.heatmap_scroll))
    }

    fn render_timeline(&self, start: CivilDate, end: CivilDate, p: &Palette) -> impl IntoElement {
        let today = CivilDate::today();
        let last = if ops::date_key_cmp(end, today) == std::cmp::Ordering::Greater {
            today
        } else {
            end
        };
        let mut bars = Vec::new();
        let mut cursor = start;
        while ops::date_key_cmp(cursor, last) != std::cmp::Ordering::Greater {
            let week_end = cursor.add_days(6);
            let span_end = if ops::date_key_cmp(week_end, last) == std::cmp::Ordering::Greater {
                last
            } else {
                week_end
            };
            let mut total = 0;
            let mut day = cursor;
            while ops::date_key_cmp(day, span_end) != std::cmp::Ordering::Greater {
                total += self
                    .chart_counts
                    .get(&CivilDateKey::from(day))
                    .copied()
                    .unwrap_or(0);
                day = day.add_days(1);
            }
            bars.push(total);
            cursor = span_end.add_days(1);
        }
        let max = bars.iter().copied().max().unwrap_or(1).max(1) as f32;
        let mut row = h_flex()
            .flex_1()
            .min_w_0()
            .w_full()
            .h(px(220.))
            .gap_1()
            .items_end();
        for (index, total) in bars.iter().enumerate() {
            let height = 4. + 200. * (*total as f32 / max);
            row = row.child(
                div()
                    .id(SharedString::from(format!("bar-{index}")))
                    .flex_1()
                    .h(px(height))
                    .rounded_sm()
                    .bg(if *total > 0 { p.accent } else { p.border }),
            );
        }
        v_flex()
            .w_full()
            .gap_1()
            .child(
                div()
                    .w_full()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child("Commits over time"),
            )
            .child(
                div()
                    .w_full()
                    .p_2()
                    .rounded_md()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .child(
                        h_flex()
                            .w_full()
                            .gap_2()
                            .items_end()
                            .child(
                                v_flex()
                                    .h(px(220.))
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(p.text_secondary)
                                            .child(format!("{:.0}", max)),
                                    )
                                    .child(div().text_xs().text_color(p.text_secondary).child("0")),
                            )
                            .child(row),
                    ),
            )
    }
}

impl Render for GitCommitView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl GitCommitView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        let p = self.palette();
        let page = match self.page {
            Page::Commit => self.render_commit_page(window, cx).into_any_element(),
            Page::Charts => self.render_charts(cx).into_any_element(),
        };
        v_flex()
            .size_full()
            .bg(crate::caption_chrome::window_fill(self.dark, p.window_bg))
            .child(self.render_titlebar(window, cx))
            .child(div().flex_1().min_h_0().flex().flex_col().child(page))
    }
}

fn section_header(text: String, p: &Palette) -> impl IntoElement {
    div()
        .w_full()
        .px_2()
        .py_1()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_secondary)
        .child(text)
}

fn day_card(caption: &str, counts: &DayCounts, today: bool, p: &Palette) -> impl IntoElement {
    let mut detail = Vec::new();
    if counts.total > 0 {
        detail.push(format!("{} public", counts.public));
        detail.push(format!("{} private", counts.private));
        if counts.local > 0 {
            detail.push(format!("{} local", counts.local));
        }
        if counts.other > 0 {
            detail.push(format!("{} other", counts.other));
        }
    }
    v_flex()
        .gap_1()
        .child(
            h_flex()
                .gap_1()
                .items_center()
                .child(Icon::new(LucideIcon::GitCommitHorizontal).text_color(p.text_secondary))
                .child(
                    div()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child(caption.to_string()),
                ),
        )
        .child(
            div()
                .text_color(p.text)
                .font_weight(FontWeight::SEMIBOLD)
                .when(today, |el| el.text_2xl())
                .when(!today, |el| el.text_xl())
                .child(counts.total.to_string()),
        )
        .child(
            div()
                .text_xs()
                .text_color(p.text_secondary)
                .child(detail.join(" · ")),
        )
}

fn metric(label: &str, value: i32, p: &Palette) -> impl IntoElement {
    v_flex()
        .gap_1()
        .child(
            div()
                .text_xs()
                .text_color(p.text_secondary)
                .child(label.to_string()),
        )
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text)
                .child(value.to_string()),
        )
}

fn month_abbr(month: u32) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        _ => "Dec",
    }
}

fn period_stats(
    counts: &HashMap<CivilDateKey, i32>,
    start: CivilDate,
    end: CivilDate,
) -> (i32, i32, i32, i32) {
    let today = CivilDate::today();
    let last = if ops::date_key_cmp(end, today) == std::cmp::Ordering::Greater {
        today
    } else {
        end
    };
    let mut total = 0;
    let mut active = 0;
    let mut day = start;
    let mut active_days = HashSet::new();
    while ops::date_key_cmp(day, last) != std::cmp::Ordering::Greater {
        let value = counts.get(&CivilDateKey::from(day)).copied().unwrap_or(0);
        if value > 0 {
            total += value;
            active += 1;
            active_days.insert(CivilDateKey::from(day));
        }
        day = day.add_days(1);
    }
    let mut streak = 0;
    let mut cursor = if active_days.contains(&CivilDateKey::from(last)) {
        last
    } else {
        last.add_days(-1)
    };
    if active_days.contains(&CivilDateKey::from(cursor)) {
        while active_days.contains(&CivilDateKey::from(cursor)) {
            streak += 1;
            cursor = cursor.add_days(-1);
        }
    }
    let mut longest = 0;
    let mut run = 0;
    let mut day = start;
    while ops::date_key_cmp(day, last) != std::cmp::Ordering::Greater {
        if active_days.contains(&CivilDateKey::from(day)) {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
        day = day.add_days(1);
    }
    (total, active, streak, longest)
}

pub fn open_git_commit_window(
    dark: bool,
    icon_path: PathBuf,
    project_root: PathBuf,
    cx: &mut App,
) -> Task<anyhow::Result<AnyWindowHandle>> {
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(crate::window_placement::app_window_bounds(cx));
    options.window_background = WindowBackgroundAppearance::MicaBackdrop;
    options.window_min_size = Some(size(px(960.), px(640.)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        if icon_path.is_file() {
            let _ = hsk_win::apply_window_icons(Some(icon_path.as_path()));
        }
        let caption_icon = crate::caption_chrome::caption_icon_path(&icon_path);
        cx.new(|cx| GitCommitView::new(caption_icon, project_root, dark, window, cx))
    });
    cx.spawn(async move |_| {
        let (handle, _view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        Ok(handle)
    })
}

fn print_scan_report(project_root: &std::path::Path, statuses: &[RepoStatus]) {
    let roots = ops::configured_roots(project_root);
    if roots.is_empty() {
        crate::console::print_note("❌ `paths_git_roots` is missing or empty in config.json.");
        return;
    }
    crate::console::print_note(&format!(
        "🔵 Scanned {} root(s) from `paths_git_roots`",
        roots.len()
    ));
    for root in &roots {
        if root.is_dir() {
            crate::console::print_note(&format!("  • {}", root.display()));
        } else {
            crate::console::print_note(&format!("⚪ Skip missing root: {}", root.display()));
        }
    }
    let dirty: Vec<&RepoStatus> = statuses
        .iter()
        .filter(|repo| repo.needs_attention())
        .collect();
    if dirty.is_empty() {
        crate::console::print_note("✅ No repositories need a commit or push");
        return;
    }
    let commit_count = dirty.iter().filter(|repo| !repo.files.is_empty()).count();
    let push_count = dirty.iter().filter(|repo| repo.unpushed > 0).count();
    if commit_count > 0 && push_count == 0 {
        crate::console::print_note(&format!(
            "🔶 {} repository(ies) need a commit:",
            dirty.len()
        ));
    } else if push_count > 0 && commit_count == 0 {
        crate::console::print_note(&format!(
            "🔶 {} public repository(ies) need a push:",
            dirty.len()
        ));
    } else {
        crate::console::print_note(&format!(
            "🔶 {} repository(ies) need a commit or push:",
            dirty.len()
        ));
    }
    for repo in dirty {
        let mut parts = Vec::new();
        if !repo.files.is_empty() {
            parts.push(format!("{} change(s)", repo.files.len()));
        }
        if repo.unpushed > 0 {
            parts.push(format!("{} unpushed", repo.unpushed));
        }
        crate::console::print_note(&format!(
            "  • {} ({})",
            repo.path.display(),
            parts.join(", ")
        ));
    }
}
