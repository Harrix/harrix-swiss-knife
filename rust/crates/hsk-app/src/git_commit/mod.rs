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
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Disableable as _, Icon, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::caption_chrome::{hexa, px_f32};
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

pub struct GitCommitView {
    caption_icon: PathBuf,
    project_root: PathBuf,
    dark: bool,
    page: Page,
    statuses: Vec<RepoStatus>,
    selected: Option<PathBuf>,
    focused_file: Option<usize>,
    /// Highlighted changed files. Context-menu copy and discard use this, not the commit checkboxes.
    selected_files: HashSet<String>,
    file_anchor: Option<usize>,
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
    charts_scroll: ScrollHandle,
    year_scrolls: Vec<ScrollHandle>,
    _keys: Subscription,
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
        crate::window_placement::place_opened_app_window(WINDOW_TITLE);
        crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        window.defer(cx, |window, _| {
            crate::window_placement::place_opened_app_window(WINDOW_TITLE);
            crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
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
            selected_files: HashSet::new(),
            file_anchor: None,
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
            diff_list: ListState::new(0, ListAlignment::Top, px(480.)),
            heatmap_scroll: ScrollHandle::new(),
            charts_scroll: ScrollHandle::new(),
            year_scrolls: Vec::new(),
            _keys: {
                let handle = window.window_handle();
                cx.observe_keystrokes(move |this, event, window, cx| {
                    if window.window_handle() != handle {
                        return;
                    }
                    this.handle_nav_keystroke(&event.keystroke, window, cx);
                })
            },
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
        let previous_files = self.file_paths();
        let focused_path = self
            .focused_file
            .and_then(|index| previous_files.get(index).cloned());
        let anchor_path = self
            .file_anchor
            .and_then(|index| previous_files.get(index).cloned());
        let previous_selected = self.selected.clone();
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
            if previous_selected.as_ref() == Some(&path) {
                self.restore_changed_files(
                    &previous_files,
                    focused_path.as_deref(),
                    anchor_path.as_deref(),
                    cx,
                );
            } else {
                self.select_repo(path, cx);
            }
        } else {
            self.selected = None;
            self.checked.clear();
            self.selected_files.clear();
            self.file_anchor = None;
            self.focused_file = None;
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
        self.selected_files = files
            .first()
            .map(|file| HashSet::from([file.path.clone()]))
            .unwrap_or_default();
        self.file_anchor = self.focused_file;
        self.rebuild_suggestions(cx);
        self.load_diff(cx);
    }

    fn file_paths(&self) -> Vec<String> {
        self.current()
            .map(|row| row.files.iter().map(|file| file.path.clone()).collect())
            .unwrap_or_default()
    }

    fn selected_file_paths(&self) -> Vec<String> {
        self.file_paths()
            .into_iter()
            .filter(|path| self.selected_files.contains(path))
            .collect()
    }

    fn select_changed_file(&mut self, index: usize, modifiers: Modifiers, cx: &mut Context<Self>) {
        let paths = self.file_paths();
        if index >= paths.len() {
            return;
        }
        select_file_paths(
            &paths,
            index,
            modifiers,
            &mut self.selected_files,
            &mut self.file_anchor,
        );
        self.focused_file = Some(index);
        self.load_diff(cx);
    }

    fn restore_changed_files(
        &mut self,
        previous_files: &[String],
        focused_path: Option<&str>,
        anchor_path: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let paths = self.file_paths();
        let known: HashSet<String> = paths.iter().cloned().collect();
        let previous: HashSet<&str> = previous_files.iter().map(String::as_str).collect();
        self.checked.retain(|path| known.contains(path));
        for path in &paths {
            if !previous.contains(path.as_str()) {
                self.checked.insert(path.clone());
            }
        }
        self.selected_files.retain(|path| known.contains(path));
        self.focused_file =
            focused_path.and_then(|path| paths.iter().position(|item| item == path));
        if self.focused_file.is_none() {
            self.focused_file = self
                .selected_file_paths()
                .first()
                .and_then(|path| paths.iter().position(|item| item == path));
        }
        if self.focused_file.is_none() && !paths.is_empty() {
            self.focused_file = Some(0);
            if self.selected_files.is_empty() {
                self.selected_files = HashSet::from([paths[0].clone()]);
            }
        }
        self.file_anchor = anchor_path.and_then(|path| paths.iter().position(|item| item == path));
        if self.file_anchor.is_none() {
            self.file_anchor = self.focused_file;
        }
        if self
            .confirm_discard
            .as_ref()
            .is_some_and(|pending| pending.iter().any(|path| !known.contains(path)))
        {
            self.confirm_discard = None;
        }
        self.rebuild_suggestions(cx);
        self.load_diff(cx);
    }

    fn ensure_file_selected(&mut self, path: &str, cx: &mut Context<Self>) {
        let paths = self.file_paths();
        let Some(index) = paths.iter().position(|item| item == path) else {
            return;
        };
        if !self.selected_files.contains(path) {
            self.selected_files = HashSet::from([path.to_string()]);
            self.file_anchor = Some(index);
        }
        self.focused_file = Some(index);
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
        self.diff_list.reset(self.diff_lines.len());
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
        self.confirm_discard_paths(self.checked_paths(), cx);
    }

    fn confirm_discard_paths(&mut self, paths: Vec<String>, cx: &mut Context<Self>) {
        if paths.is_empty() {
            return;
        }
        if self.confirm_discard.as_ref() != Some(&paths) {
            let noun = if paths.len() == 1 { "file" } else { "files" };
            self.confirm_discard = Some(paths.clone());
            self.status = format!(
                "Discard changes in {} {noun}? Choose Discard changes again to confirm.",
                paths.len()
            );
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
                "Discard all uncommitted changes in {}? Choose Discard changes again to confirm.",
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
                this.sync_year_scrolls();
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
            format!("{} {noun} across all years", fmt_int(total))
        } else {
            format!("{} {noun} in the selected period", fmt_int(total))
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
                    .child(crate::scroll_pane::bar("git-repos-bar", &self.repos_scroll)),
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
                    .text_ellipsis()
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
            let highlighted = if self.selected_files.is_empty() {
                self.focused_file == Some(index)
            } else {
                self.selected_files.contains(&file.path)
            };
            let path = file.path.clone();
            let copy_path = file.path.clone();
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
                    .when(highlighted, |el| el.bg(p.selection))
                    .hover(|el| el.bg(p.hover))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener({
                            let path = path.clone();
                            move |this, _, _, cx| {
                                this.ensure_file_selected(&path, cx);
                                cx.notify();
                            }
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener({
                            move |this, event: &MouseDownEvent, _, cx| {
                                this.select_changed_file(index, event.modifiers, cx);
                                cx.notify();
                            }
                        }),
                    )
                    .context_menu({
                        let view = cx.entity();
                        let path = path.clone();
                        move |menu, _, cx| {
                            crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                            let path_for_focus = path.clone();
                            let paths = view.update(cx, |this, cx| {
                                this.ensure_file_selected(&path_for_focus, cx);
                                cx.notify();
                                this.selected_file_paths()
                            });
                            let copy_paths = paths.clone();
                            let name_paths = paths.clone();
                            let discard_paths = paths;
                            menu.item(crate::app_menu::view_item(
                                "Copy relative path",
                                LucideIcon::ClipboardCopy,
                                view.clone(),
                                move |_, _, cx| {
                                    if copy_paths.is_empty() {
                                        return;
                                    }
                                    crate::toast::copy_text(cx, copy_paths.join("\n"));
                                },
                            ))
                            .item(crate::app_menu::view_item(
                                "Copy file name",
                                LucideIcon::File,
                                view.clone(),
                                move |_, _, cx| {
                                    if name_paths.is_empty() {
                                        return;
                                    }
                                    let names = name_paths
                                        .iter()
                                        .map(|path| {
                                            std::path::Path::new(path)
                                                .file_name()
                                                .and_then(|value| value.to_str())
                                                .unwrap_or(path)
                                                .to_string()
                                        })
                                        .collect::<Vec<_>>()
                                        .join("\n");
                                    crate::toast::copy_text(cx, names);
                                },
                            ))
                            .item(crate::app_menu::view_item(
                                "Discard changes",
                                LucideIcon::Undo2,
                                view.clone(),
                                move |this, _, cx| {
                                    this.confirm_discard_paths(discard_paths.clone(), cx);
                                },
                            ))
                        }
                    })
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
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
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
                            .child(path.clone()),
                    )
                    .child(
                        Button::new(SharedString::from(format!("file-copy-{index}")))
                            .ghost()
                            .icon(LucideIcon::ClipboardCopy)
                            .tooltip("Copy relative path")
                            .on_click(cx.listener(move |_, _, _, cx| {
                                crate::toast::copy_text(cx, copy_path.clone());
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
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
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
                    .child(crate::scroll_pane::bar("git-files-bar", &self.files_scroll)),
            )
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
                    .child(crate::scroll_pane::bar(
                        "git-suggestions-bar",
                        &self.suggestions_scroll,
                    )),
            )
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .flex_wrap()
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
            let entity = cx.entity();
            let lines = list(self.diff_list.clone(), move |ix, _, cx| {
                entity.read(cx).render_diff_line(ix)
            })
            .size_full();
            div()
                .id("git-diff")
                .relative()
                .size_full()
                .overflow_hidden()
                .child(lines)
                .child(div().absolute().inset_0().child(crate::scroll_pane::styled(
                    Scrollbar::vertical(&self.diff_list),
                )))
                .into_any_element()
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

        let (start, end) = self
            .period_bounds()
            .unwrap_or_else(|| self.all_year_bounds());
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
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .overflow_hidden()
                            .child(
                                div()
                                    .id("git-charts-body")
                                    .size_full()
                                    .when(matches!(self.chart_period, Period::All), |body| {
                                        body.overflow_y_scroll().track_scroll(&self.charts_scroll)
                                    })
                                    .child(
                                        v_flex()
                                            .w_full()
                                            .gap_2()
                                            .when(
                                                !matches!(self.chart_period, Period::All),
                                                |col| col.size_full(),
                                            )
                                            .when(matches!(self.chart_period, Period::All), |col| {
                                                col.children(
                                                    self.chart_years.iter().enumerate().map(
                                                        |(index, year)| {
                                                            let scroll = self
                                                                .year_scrolls
                                                                .get(index)
                                                                .unwrap_or(&self.heatmap_scroll);
                                                            v_flex()
                                                                .w_full()
                                                                .gap_1()
                                                                .child(
                                                                    div()
                                                                        .text_sm()
                                                                        .font_weight(
                                                                            FontWeight::SEMIBOLD,
                                                                        )
                                                                        .text_color(p.text)
                                                                        .child(year.to_string()),
                                                                )
                                                                .child(self.render_heatmap(
                                                                    CivilDate::new(*year, 1, 1),
                                                                    CivilDate::new(*year, 12, 31),
                                                                    start,
                                                                    end,
                                                                    scroll,
                                                                    false,
                                                                    &p,
                                                                ))
                                                        },
                                                    ),
                                                )
                                            })
                                            .when(
                                                !matches!(self.chart_period, Period::All),
                                                |col| {
                                                    col.child(self.render_heatmap(
                                                        start,
                                                        end,
                                                        start,
                                                        end,
                                                        &self.heatmap_scroll,
                                                        true,
                                                        &p,
                                                    ))
                                                    .child(div().flex_1().min_h(px(220.)).child(
                                                        self.render_timeline(start, end, &p),
                                                    ))
                                                },
                                            ),
                                    ),
                            )
                            .when(matches!(self.chart_period, Period::All), |pane| {
                                pane.child(crate::scroll_pane::bar(
                                    "git-charts-bar",
                                    &self.charts_scroll,
                                ))
                            }),
                    )
                    .when(matches!(self.chart_period, Period::All), |col| {
                        col.child(self.render_legend(start, end, &p))
                    })
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child(self.chart_status.clone()),
                    ),
            )
    }

    fn all_year_bounds(&self) -> (CivilDate, CivilDate) {
        let today = CivilDate::today();
        let oldest = self.chart_years.iter().copied().min().unwrap_or(today.year);
        let newest = self.chart_years.iter().copied().max().unwrap_or(today.year);
        (CivilDate::new(oldest, 1, 1), CivilDate::new(newest, 12, 31))
    }

    fn sync_year_scrolls(&mut self) {
        self.year_scrolls
            .resize_with(self.chart_years.len(), ScrollHandle::new);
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

    fn render_heatmap(
        &self,
        start: CivilDate,
        end: CivilDate,
        scale_start: CivilDate,
        scale_end: CivilDate,
        scroll: &ScrollHandle,
        show_legend: bool,
        p: &Palette,
    ) -> impl IntoElement {
        const CELL: f32 = 18.;
        const GAP: f32 = 3.;
        let today = CivilDate::today();
        let ranges = quantile_ranges(positive_counts(&self.chart_counts, scale_start, scale_end));
        let mut blocks = h_flex().gap_3().items_start();
        let mut month_cursor = CivilDate::new(start.year, start.month, 1);
        let mut guard = 0;
        while ops::date_key_cmp(month_cursor, end) != std::cmp::Ordering::Greater && guard < 240 {
            let month_last = CivilDate::new(
                month_cursor.year,
                month_cursor.month,
                crate::soft_calendar::days_in_month(month_cursor.year, month_cursor.month),
            );
            let block_start = if ops::date_key_cmp(month_cursor, start) == std::cmp::Ordering::Less
            {
                start
            } else {
                month_cursor
            };
            let block_end = if ops::date_key_cmp(month_last, end) == std::cmp::Ordering::Greater {
                end
            } else {
                month_last
            };
            let lead = weekday_sun0(block_start);
            let mut cursor = block_start.add_days(-(lead as i32));
            let mut weeks = h_flex().gap(px(GAP));
            while ops::date_key_cmp(cursor, block_end) != std::cmp::Ordering::Greater {
                let mut col = v_flex().gap(px(GAP)).flex_shrink_0();
                for _ in 0..7 {
                    let in_range = cursor.month == month_cursor.month
                        && cursor.year == month_cursor.year
                        && ops::date_key_cmp(cursor, start) != std::cmp::Ordering::Less
                        && ops::date_key_cmp(cursor, end) != std::cmp::Ordering::Greater;
                    let count = self
                        .chart_counts
                        .get(&CivilDateKey::from(cursor))
                        .copied()
                        .unwrap_or(0);
                    let future = ops::date_key_cmp(cursor, today) == std::cmp::Ordering::Greater;
                    let bin = if in_range && !future && count > 0 {
                        bin_index(count, &ranges)
                    } else {
                        None
                    };
                    let fill = match bin {
                        Some(index) => accent_bin(index, ranges.len()),
                        None if in_range => hexa(0xEB_ED_F0, 1.0),
                        None => hexa(0x00_00_00, 0.0),
                    };
                    let ink =
                        if bin.is_some_and(|index| index + 1 == ranges.len() && ranges.len() > 1) {
                            hexa(0xFF_FF_FF, 0.95)
                        } else {
                            hexa(0x1A_1A_1A, 0.82)
                        };
                    let tip = if in_range {
                        let noun = if count == 1 { "commit" } else { "commits" };
                        if count > 0 {
                            format!(
                                "{:04}-{:02}-{:02}\n{count} {noun}",
                                cursor.year, cursor.month, cursor.day
                            )
                        } else {
                            format!(
                                "{:04}-{:02}-{:02}\nNo commits",
                                cursor.year, cursor.month, cursor.day
                            )
                        }
                    } else {
                        String::new()
                    };
                    col = col.child(
                        div()
                            .id(SharedString::from(format!(
                                "git-day-{}-{}-{}",
                                cursor.year, cursor.month, cursor.day
                            )))
                            .size(px(CELL))
                            .flex_shrink_0()
                            .rounded_sm()
                            .bg(fill)
                            .when(in_range && bin.is_none(), |cell| {
                                cell.border_1().border_color(hexa(0xD0_D4_DA, 1.0))
                            })
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .text_color(ink)
                            .when(bin.is_some(), |cell| cell.child(count.to_string()))
                            .when(!tip.is_empty(), |cell| {
                                cell.tooltip({
                                    let tip = tip.clone();
                                    move |window, cx| Tooltip::new(tip.clone()).build(window, cx)
                                })
                            }),
                    );
                    cursor = cursor.add_days(1);
                }
                weeks = weeks.child(col);
            }
            blocks = blocks.child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child(month_abbr(month_cursor.month)),
                    )
                    .child(weeks),
            );
            month_cursor = month_cursor.add_months(1);
            guard += 1;
        }
        let mut days = v_flex().gap(px(GAP)).pt(px(18.));
        for label in ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"] {
            days = days.child(
                div()
                    .h(px(CELL))
                    .w(px(28.))
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(label),
            );
        }
        let legend = self.render_legend(scale_start, scale_end, p);
        let heat_id = SharedString::from(format!(
            "git-heatmap-{}-{}-{}",
            start.year, start.month, start.day
        ));
        div()
            .relative()
            .w_full()
            .flex_shrink_0()
            .rounded_md()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .child(
                div()
                    .relative()
                    .w_full()
                    .overflow_hidden()
                    .child(
                        div()
                            .id(heat_id.clone())
                            .w_full()
                            .overflow_x_scroll()
                            .track_scroll(scroll)
                            .p_2()
                            .child(h_flex().gap_2().child(days).child(blocks)),
                    )
                    .child(crate::scroll_pane::bar_both(
                        format!("{heat_id}-bar"),
                        scroll,
                    )),
            )
            .when(show_legend, |card| {
                card.child(div().px_2().pb_2().child(legend))
            })
    }

    fn render_legend(&self, start: CivilDate, end: CivilDate, p: &Palette) -> impl IntoElement {
        let ranges = quantile_ranges(positive_counts(&self.chart_counts, start, end));
        let mut legend = h_flex().gap_3().flex_wrap();
        legend = legend.child(legend_swatch("No data", hexa(0xEB_ED_F0, 1.0), p));
        for (index, (lo, hi)) in ranges.iter().enumerate() {
            let label = if lo == hi {
                lo.to_string()
            } else {
                format!("{lo}-{hi}")
            };
            legend = legend.child(legend_swatch(&label, accent_bin(index, ranges.len()), p));
        }
        legend
    }

    fn render_timeline(&self, start: CivilDate, end: CivilDate, p: &Palette) -> impl IntoElement {
        let today = CivilDate::today();
        let last = if ops::date_key_cmp(end, today) == std::cmp::Ordering::Greater {
            today
        } else {
            end
        };
        let mut bars = Vec::new();
        let mut averages = Vec::new();
        let mut labels = Vec::new();
        let mut tips = Vec::new();
        let mut cursor = start;
        while ops::date_key_cmp(cursor, last) != std::cmp::Ordering::Greater {
            let week_end = cursor.add_days(6 - weekday_sun0(cursor) as i32);
            let span_end = if ops::date_key_cmp(week_end, last) == std::cmp::Ordering::Greater {
                last
            } else {
                week_end
            };
            let mut total = 0;
            let mut recorded = 0;
            let mut day = cursor;
            while ops::date_key_cmp(day, span_end) != std::cmp::Ordering::Greater {
                if let Some(value) = self.chart_counts.get(&CivilDateKey::from(day)).copied() {
                    total += value;
                    recorded += 1;
                }
                day = day.add_days(1);
            }
            if recorded > 0 {
                let window_start = span_end.add_days(-6);
                let mut window_sum = 0;
                let mut window_days = 0;
                let mut window_day = window_start;
                while ops::date_key_cmp(window_day, span_end) != std::cmp::Ordering::Greater {
                    if ops::date_key_cmp(window_day, start) != std::cmp::Ordering::Less
                        && ops::date_key_cmp(window_day, last) != std::cmp::Ordering::Greater
                    {
                        if let Some(value) = self
                            .chart_counts
                            .get(&CivilDateKey::from(window_day))
                            .copied()
                        {
                            window_sum += value;
                            window_days += 1;
                        }
                    }
                    window_day = window_day.add_days(1);
                }
                let average = if window_days > 0 {
                    window_sum as f32 / window_days as f32
                } else {
                    0.
                };
                bars.push(total);
                averages.push(average);
                labels.push(cursor);
                tips.push(format!(
                    "{:04}-{:02}-{:02} - {:04}-{:02}-{:02}\nTotal: {total}\nRecorded days: {recorded}",
                    cursor.year,
                    cursor.month,
                    cursor.day,
                    span_end.year,
                    span_end.month,
                    span_end.day
                ));
            }
            cursor = span_end.add_days(1);
        }
        let bar_max = bars.iter().copied().max().unwrap_or(1).max(1) as f32;
        let line_max = averages.iter().copied().fold(0., f32::max).max(1.);
        let mut axis = h_flex().flex_1().min_w_0().w_full().gap_1();
        let label_step = (bars.len() / 8).max(1);
        for (index, day) in labels.iter().enumerate() {
            let caption = if index % label_step == 0 || index + 1 == labels.len() {
                format!("{} {}", month_abbr(day.month), day.day)
            } else {
                String::new()
            };
            axis = axis.child(
                div()
                    .flex_1()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(caption),
            );
        }
        let paint_bars = bars.clone();
        let paint_line = averages.clone();
        let accent = p.accent;
        let line_color = hexa(0x3A_78_BC, 1.0);
        let paint = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let left = px_f32(bounds.origin.x);
                let top = px_f32(bounds.origin.y);
                let width = px_f32(bounds.size.width);
                let height = px_f32(bounds.size.height);
                let count = paint_bars.len().max(1) as f32;
                let slot = width / count;
                for (index, total) in paint_bars.iter().enumerate() {
                    let bar_h = height * (*total as f32 / bar_max);
                    let x = left + slot * index as f32 + slot * 0.12;
                    let bar_w = (slot * 0.76).max(1.);
                    let area = Bounds::from_corners(
                        point(px(x), px(top + height - bar_h)),
                        point(px(x + bar_w), px(top + height)),
                    );
                    window.paint_quad(fill(area, accent));
                }
                let points: Vec<_> = paint_line
                    .iter()
                    .enumerate()
                    .map(|(index, value)| {
                        point(
                            px(left + slot * (index as f32 + 0.5)),
                            px(top + height * (1. - *value / line_max)),
                        )
                    })
                    .collect();
                stroke_line(window, &points, line_color);
            },
        )
        .absolute()
        .size_full();
        let tips = tips.clone();
        let slots = bars.len().max(1) as f32;
        let hover = (0..bars.len()).map(|index| {
            let tip = tips[index].clone();
            div()
                .id(SharedString::from(format!("git-bar-{index}")))
                .absolute()
                .top_0()
                .h_full()
                .left(relative(index as f32 / slots))
                .w(relative(1. / slots))
                .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        });
        v_flex()
            .w_full()
            .h_full()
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
                h_flex()
                    .gap_3()
                    .child(legend_swatch("Weekly total", p.accent, p))
                    .child(legend_swatch("7-day average", hexa(0x3A_78_BC, 1.0), p)),
            )
            .child(
                div()
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .p_2()
                    .rounded_md()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .child(
                        v_flex()
                            .w_full()
                            .h_full()
                            .gap_1()
                            .child(
                                h_flex()
                                    .w_full()
                                    .flex_1()
                                    .min_h_0()
                                    .gap_2()
                                    .items_stretch()
                                    .child(
                                        v_flex()
                                            .h_full()
                                            .justify_between()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(p.text_secondary)
                                                    .child(format!("{bar_max:.0}")),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(p.text_secondary)
                                                    .child("0"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .relative()
                                            .flex_1()
                                            .min_w_0()
                                            .h_full()
                                            .child(paint)
                                            .children(hover),
                                    )
                                    .child(
                                        v_flex()
                                            .h_full()
                                            .justify_between()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(p.text_secondary)
                                                    .child(format!("{line_max:.1}")),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(p.text_secondary)
                                                    .child("0"),
                                            ),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap_2()
                                    .child(div().w(px(28.)))
                                    .child(axis)
                                    .child(div().w(px(28.))),
                            ),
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
    fn handle_nav_keystroke(
        &mut self,
        keystroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page != Page::Commit {
            return;
        }
        let key = keystroke.key.as_str();
        let mods = &keystroke.modifiers;
        let subject_focused = crate::keyboard_nav::input_focused(&self.subject, window, cx);
        if key == "tab" && !mods.control && !mods.alt {
            if subject_focused {
                window.blur(cx);
            } else {
                self.subject.update(cx, |input, cx| input.focus(window, cx));
            }
            cx.stop_propagation();
            return;
        }
        if subject_focused {
            return;
        }
        if mods.shift && !mods.control && !mods.alt && matches!(key, "up" | "down") {
            if self.focused_file.is_some()
                && self.current().is_some_and(|row| !row.files.is_empty())
            {
                let delta = if key == "up" { -1 } else { 1 };
                let len = self.current().map(|row| row.files.len()).unwrap_or(0);
                if let Some(next) = crate::keyboard_nav::list_step(self.focused_file, delta, len) {
                    let modifiers = Modifiers {
                        shift: true,
                        ..Modifiers::default()
                    };
                    self.select_changed_file(next, modifiers, cx);
                    crate::keyboard_nav::reveal_row(&self.files_scroll, next, 32.);
                    cx.notify();
                }
            }
            cx.stop_propagation();
            return;
        }
        if mods.modified() {
            return;
        }
        match key {
            "up" | "down" => {
                let delta = if key == "up" { -1 } else { 1 };
                if self.focused_file.is_some()
                    && self.current().is_some_and(|row| !row.files.is_empty())
                {
                    let len = self.current().map(|row| row.files.len()).unwrap_or(0);
                    if let Some(next) =
                        crate::keyboard_nav::list_step(self.focused_file, delta, len)
                    {
                        self.select_changed_file(next, Modifiers::default(), cx);
                        crate::keyboard_nav::reveal_row(&self.files_scroll, next, 32.);
                        cx.notify();
                    }
                } else {
                    let paths: Vec<PathBuf> =
                        self.statuses.iter().map(|row| row.path.clone()).collect();
                    let current = self
                        .selected
                        .as_ref()
                        .and_then(|path| paths.iter().position(|item| item == path));
                    if let Some(next) = crate::keyboard_nav::list_step(current, delta, paths.len())
                    {
                        self.select_repo(paths[next].clone(), cx);
                        crate::keyboard_nav::reveal_row(&self.repos_scroll, next, 36.);
                    }
                }
                cx.stop_propagation();
            }
            "left" => {
                self.focused_file = None;
                self.selected_files.clear();
                self.file_anchor = None;
                cx.notify();
                cx.stop_propagation();
            }
            "right" => {
                if self.focused_file.is_none() {
                    let len = self.current().map(|row| row.files.len()).unwrap_or(0);
                    if len > 0 {
                        self.select_changed_file(0, Modifiers::default(), cx);
                        cx.notify();
                    }
                }
                cx.stop_propagation();
            }
            "enter" | "space" => {
                if let (Some(index), Some(row)) = (self.focused_file, self.current()) {
                    if let Some(file) = row.files.get(index) {
                        let path = file.path.clone();
                        if !self.checked.insert(path.clone()) {
                            self.checked.remove(&path);
                        }
                        self.rebuild_suggestions(cx);
                        cx.notify();
                    }
                } else if let Some(path) = self.selected.clone() {
                    self.select_repo(path, cx);
                }
                cx.stop_propagation();
            }
            _ => {}
        }
    }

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
                .child(fmt_int(counts.total)),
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
                .child(fmt_int(value)),
        )
}

fn fmt_int(value: i32) -> String {
    let negative = value < 0;
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    if negative {
        format!("-{out}")
    } else {
        out
    }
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

fn weekday_sun0(date: CivilDate) -> u32 {
    (weekday_mon0(date) + 1) % 7
}

fn positive_counts(
    counts: &HashMap<CivilDateKey, i32>,
    start: CivilDate,
    end: CivilDate,
) -> Vec<i32> {
    counts
        .iter()
        .filter(|(day, value)| {
            let date = day.to_civil();
            **value > 0
                && ops::date_key_cmp(date, start) != std::cmp::Ordering::Less
                && ops::date_key_cmp(date, end) != std::cmp::Ordering::Greater
        })
        .map(|(_, value)| *value)
        .collect()
}

fn quantile_ranges(values: Vec<i32>) -> Vec<(i32, i32)> {
    let mut positive: Vec<i32> = values.into_iter().filter(|value| *value > 0).collect();
    positive.sort_unstable();
    positive.dedup();
    if positive.is_empty() {
        return Vec::new();
    }
    let bins = 4.min(positive.len());
    if positive.len() <= bins {
        return positive.into_iter().map(|value| (value, value)).collect();
    }
    let count = positive.len();
    let mut ranges: Vec<(i32, i32)> = Vec::new();
    for index in 0..bins {
        let start_index = ((index * count) as f32 / bins as f32).round() as usize;
        let end_index = (((index + 1) * count) as f32 / bins as f32).round() as usize;
        let end_index = end_index.saturating_sub(1);
        if end_index < start_index || start_index >= count {
            continue;
        }
        let lo = positive[start_index];
        let hi = positive[end_index.min(count - 1)];
        if let Some(last) = ranges.last_mut() {
            if lo <= last.1 {
                last.1 = last.1.max(hi);
                continue;
            }
        }
        ranges.push((lo, hi));
    }
    ranges
}

fn bin_index(value: i32, ranges: &[(i32, i32)]) -> Option<usize> {
    ranges
        .iter()
        .position(|(lo, hi)| *lo <= value && value <= *hi)
}

fn accent_bin(index: usize, steps: usize) -> Hsla {
    let steps = steps.max(1);
    let t = if steps == 1 {
        1.0
    } else {
        0.32 + 0.68 * index as f32 / (steps - 1) as f32
    };
    let mix = |from: u32, to: u32| -> u32 {
        let channel = |shift: u32| {
            let a = ((from >> shift) & 0xFF) as f32;
            let b = ((to >> shift) & 0xFF) as f32;
            (a + (b - a) * t).round() as u32
        };
        (channel(16) << 16) | (channel(8) << 8) | channel(0)
    };
    hexa(mix(0xFF_FF_FF, 0x3A_78_BC), 1.0)
}

fn legend_swatch(label: &str, fill: Hsla, p: &Palette) -> impl IntoElement {
    h_flex()
        .gap_1()
        .items_center()
        .child(div().size(px(12.)).rounded_sm().bg(fill))
        .child(
            div()
                .text_xs()
                .text_color(p.text_secondary)
                .child(label.to_string()),
        )
}

fn stroke_line(window: &mut Window, points: &[Point<Pixels>], color: Hsla) {
    let [first, rest @ ..] = points else {
        return;
    };
    if rest.is_empty() {
        return;
    }
    let mut builder = PathBuilder::stroke(px(2.));
    builder.move_to(*first);
    for next in rest {
        builder.line_to(*next);
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Update the highlighted changed-file set. Checkboxes stay independent, as in the Python list.
fn select_file_paths(
    paths: &[String],
    index: usize,
    modifiers: Modifiers,
    selected: &mut HashSet<String>,
    anchor: &mut Option<usize>,
) {
    if index >= paths.len() {
        return;
    }
    if modifiers.shift {
        let start = anchor.filter(|item| *item < paths.len()).unwrap_or(index);
        *selected = paths[start.min(index)..=start.max(index)]
            .iter()
            .cloned()
            .collect();
        return;
    }
    *anchor = Some(index);
    let path = paths[index].clone();
    if modifiers.control {
        if !selected.insert(path.clone()) {
            selected.remove(&path);
        }
        return;
    }
    *selected = HashSet::from([path]);
}

#[cfg(test)]
mod tests {
    use super::{fmt_int, quantile_ranges, select_file_paths};
    use gpui_kit::Modifiers;
    use std::collections::HashSet;

    #[test]
    fn quantile_ranges_keep_an_outlier_in_the_upper_bin() {
        let ranges = quantile_ranges(vec![1, 1, 2, 3, 4, 5, 8, 145]);
        assert!(!ranges.is_empty());
        assert_eq!(ranges[0].0, 1);
        assert_eq!(ranges[ranges.len() - 1].1, 145);
        assert!(ranges[0].1 < 50);
    }

    #[test]
    fn quantile_ranges_collapse_equal_values_and_ignore_zero() {
        assert!(quantile_ranges(vec![0, 0, 0]).is_empty());
        assert_eq!(quantile_ranges(vec![4, 4, 0]), vec![(4, 4)]);
    }

    #[test]
    fn fmt_int_uses_space_thousands() {
        assert_eq!(fmt_int(953), "953");
        assert_eq!(fmt_int(5953), "5 953");
        assert_eq!(fmt_int(20943), "20 943");
    }

    #[test]
    fn shift_and_control_select_several_changed_files() {
        let paths = vec!["a.md".into(), "b.md".into(), "c.md".into(), "d.md".into()];
        let mut selected = HashSet::new();
        let mut anchor = None;
        select_file_paths(&paths, 1, Modifiers::default(), &mut selected, &mut anchor);
        assert_eq!(selected, HashSet::from(["b.md".into()]));

        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        select_file_paths(&paths, 3, shift, &mut selected, &mut anchor);
        assert_eq!(
            selected,
            HashSet::from(["b.md".into(), "c.md".into(), "d.md".into()])
        );

        let control = Modifiers {
            control: true,
            ..Modifiers::default()
        };
        select_file_paths(&paths, 0, control, &mut selected, &mut anchor);
        assert!(selected.contains("a.md"));
        select_file_paths(&paths, 2, control, &mut selected, &mut anchor);
        assert!(!selected.contains("c.md"));
    }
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
