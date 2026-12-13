"""Fluent three-pane window for committing and pushing Git repositories."""

from __future__ import annotations

import contextlib
from dataclasses import replace
from pathlib import Path
from typing import TYPE_CHECKING, Any, cast

from PySide6.QtCore import QEvent, QObject, QPoint, QRect, QSize, Qt, QThread, QTimer, Signal
from PySide6.QtGui import QColor, QCursor, QHelpEvent, QIcon, QKeyEvent, QMouseEvent, QPainter
from PySide6.QtWidgets import (
    QAbstractItemView,
    QApplication,
    QDialog,
    QFileDialog,
    QGroupBox,
    QHBoxLayout,
    QLabel,
    QListWidgetItem,
    QSizePolicy,
    QStackedWidget,
    QStyle,
    QStyledItemDelegate,
    QStyleOptionViewItem,
    QTabWidget,
    QToolTip,
    QVBoxLayout,
    QWidget,
)
from shiboken6 import isValid

from harrix_swiss_knife.actions.common.git_commit_suggestions import (
    CommitHistoryEntry,
    load_commit_history,
    load_quick_paste_phrases,
    order_suggestions_for_filter,
    rank_commit_subjects,
)
from harrix_swiss_knife.actions.common.git_diff_text import git_diff_text_for_path
from harrix_swiss_knife.actions.common.git_dirty_ops import (
    ChangedFile,
    CommitDaySummary,
    DayCommitCounts,
    DirtyRepoStatus,
    FoundGitRepo,
    GitRootAdd,
    RepoAccess,
    add_git_root,
    build_repo_status,
    commit_selected_paths,
    configured_git_roots,
    count_recent_commits,
    discard_changed_paths_in_subprocess,
    discover_git_repos,
    github_repo_visibility,
    invalidate_unpushed_cache,
    is_cloud_access,
    list_changed_files,
    open_github_desktop_nonblocking,
    order_repo_statuses,
    push_current_branch,
    refresh_repo_statuses,
    replace_repo_statuses,
    repo_access_from_remote,
    scan_all_repo_statuses,
    statuses_needing_push,
    unpushed_commit_count,
)
from harrix_swiss_knife.actions.common.maintenance_checklist_steps import save_git_repos_all_clean
from harrix_swiss_knife.apps.common.day_summary_card import mount_day_summary_stack
from harrix_swiss_knife.apps.common.day_summary_chrome import apply_commit_day_summary_card
from harrix_swiss_knife.apps.common.qt_main_window import apply_app_window_size_and_position
from harrix_swiss_knife.apps.common.tracker_layout_chrome import quiet_group_box, show_splitter_hairlines
from harrix_swiss_knife.apps.common.tracker_splitter_settings import load_splitter_sizes, save_splitter_sizes
from harrix_swiss_knife.apps.git_commit.charts import GitCommitChartsPage
from harrix_swiss_knife.apps.git_commit.diff_view import GitDiffEdit
from harrix_swiss_knife.fluent.app_chrome import install_fluent_app_window, prepare_fluent_app_window
from harrix_swiss_knife.fluent.paint import paint_surface
from harrix_swiss_knife.fluent.style import accent_button_qss, push_button_qss, themed_icon
from harrix_swiss_knife.fluent.theme import bind_theme, palette_for
from harrix_swiss_knife.fluent.tokens import (
    ICON_SIZE,
    RADIUS_CONTROL,
    SPACE_M,
    SPACE_S,
    SPACE_XL,
    SPACE_XS,
    FluentPalette,
)
from harrix_swiss_knife.fluent.widgets import (
    FluentLineEdit,
    FluentListWidget,
    FluentMessageDialog,
    FluentPrimaryButton,
    FluentPushButton,
    FluentSplitter,
    FluentText,
    TextRole,
    polish_fluent_splitter,
)
from harrix_swiss_knife.fluent.widgets.menus import FluentMenu
from harrix_swiss_knife.installer.icon_assets import apply_window_icon
from harrix_swiss_knife.qt_lucide_checkbox import CHECKBOX_INDICATOR_PX, indicator_colors, paint_lucide_checkbox
from harrix_swiss_knife.qt_lucide_icon import COPY_BUTTON_ICON, add_lucide_action, create_lucide_icon
from harrix_swiss_knife.toast_countdown_notification import ToastCountdownNotification
from harrix_swiss_knife.toast_notification import ToastNotification
from harrix_swiss_knife.win11_caption import (
    OVERLAY_CAPTION_PROPERTY,
    install_win11_caption,
    try_handle_win11_caption_native_event,
)

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

    from PySide6.QtCore import QAbstractItemModel, QModelIndex, QPersistentModelIndex

_SPLITTER_KEY = "git_dirty_repos_commit_splitter_sizes_v3"
_SPLITTER_DEFAULT = (240, 500, 800)
_REFRESH_MS = 30_000
_SPLITTER_SAVE_DELAY_MS = 400
_DISCARD_PREVIEW_LIMIT = 12
_COPY_FLASH_MS = 900
_COPY_PATH_TOOLTIP = "Copy relative path"
_COPY_DONE_ICON = "clipboard-check"
# Compact rows without the ultra-tight pad that made the list hard to scan.
_REPO_LIST_ROW_PAD = 5
_REPO_ROLE = Qt.ItemDataRole.UserRole
_REPO_KIND_ROLE = Qt.ItemDataRole.UserRole + 1
_REPO_SLUG_ROLE = Qt.ItemDataRole.UserRole + 2
_REPO_REMOTE_ROLE = Qt.ItemDataRole.UserRole + 3
_ACCESS_ICONS = {
    "local": "folder-git",
    "remote": "folder-symlink",
    "public": "cloud",
    "private": "folder-lock",
}
_REPO_SECTION_ATTENTION = "Needs commit or push"
_REPO_SECTION_OTHER = "Other"
_FILE_PATH_ROLE = Qt.ItemDataRole.UserRole
_FILE_STATUS_ROLE = Qt.ItemDataRole.UserRole + 1
_SUGGESTION_MATCH_ROLE = Qt.ItemDataRole.UserRole

_active_window: DirtyReposCommitWindow | None = None


class DirtyReposCommitWindow(QDialog):
    """Repos | files+commit | diff — commit dirty repos and push public ones."""

    def __init__(
        self,
        repos: Sequence[Path],
        parent: QWidget | None = None,
        *,
        initial_statuses: Sequence[DirtyRepoStatus] | None = None,
        quick_paste_db: str | Path | None = None,
        on_line: Callable[[str], None] | None = None,
    ) -> None:
        """Build the window with an initial dirty-repo path list.

        Pass `initial_statuses` from the action scan to skip a second full
        Git pass on the UI thread before the first paint.

        """
        super().__init__(parent)
        self.setObjectName("dirty_repos_commit_window")
        self.setWindowTitle("Git commit")
        self.setModal(False)
        self.setWindowModality(Qt.WindowModality.NonModal)
        self.setAttribute(Qt.WidgetAttribute.WA_DeleteOnClose, True)  # noqa: FBT003
        self.setAttribute(Qt.WidgetAttribute.WA_StyledBackground, on=True)
        self.setProperty(OVERLAY_CAPTION_PROPERTY, True)  # noqa: FBT003
        self.setMinimumSize(960, 640)
        apply_window_icon(self)
        prepare_fluent_app_window(self)

        self._on_line = on_line
        self._quick_paste_db = quick_paste_db
        self._quick_paste: list[str] = []
        self._statuses: list[DirtyRepoStatus] = []
        self._history_by_repo: dict[Path, list[CommitHistoryEntry]] = {}
        self._suggestion_subjects: list[str] = []
        self._suggestion_filter = ""
        self._applying_suggestion = False
        self._busy = False
        self._closing = False
        self._workers: list[_FnWorker] = []
        self._win11_caption = False
        self._suppress_file_signals = False
        self._visibility_generation = 0
        self._commit_summary = CommitDaySummary(today=DayCommitCounts(), yesterday=DayCommitCounts())
        self._commit_summary_running = False
        self._commit_summary_pending = False
        self._push_emphasized = False
        self._commit_emphasized = False
        self._busy_toast: ToastCountdownNotification | None = None

        root = QVBoxLayout(self)
        root.setContentsMargins(0, 0, 0, 0)
        root.setSpacing(0)

        self.tabWidget = QTabWidget(self)
        self.tabWidget.setObjectName("tabWidget")
        self.tabWidget.setDocumentMode(True)

        body = QWidget(self.tabWidget)
        body.setObjectName("dirty_repos_commit_body")
        body_layout = QVBoxLayout(body)
        # Tight top/gap so the toolbar row sits close to the tab bar and splitter.
        body_layout.setContentsMargins(SPACE_XL, SPACE_XS, SPACE_XL, SPACE_XL)
        body_layout.setSpacing(SPACE_S)

        header = QHBoxLayout()
        header.setContentsMargins(0, 0, 0, 0)
        header.setSpacing(SPACE_S)
        self._status_label = FluentText("", body, role=TextRole.SECONDARY)
        self._status_label.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Preferred)
        header.addWidget(self._status_label, 1, Qt.AlignmentFlag.AlignVCenter)
        self._add_button = FluentPushButton("Add repositories", body, icon="folder-plus")
        self._add_button.setObjectName("dirty_repos_commit_body_add_repositories")
        self._add_button.setToolTip("Add a repository or a folder to config.json")
        self._add_button.clicked.connect(self._on_add_repositories)
        header.addWidget(self._add_button)
        self._check_button = FluentPushButton("Check", body, icon="refresh-cw")
        self._check_button.setObjectName("dirty_repos_commit_body_check")
        self._check_button.setToolTip("Re-check the selected repository")
        self._check_button.clicked.connect(self._check_current_repo)
        header.addWidget(self._check_button)
        self._rescan_button = FluentPushButton("Check all repositories", body, icon="refresh-cw")
        self._rescan_button.setObjectName("dirty_repos_commit_body_check_all_repositories")
        self._rescan_button.setToolTip("Scan every repository under paths_git_roots")
        self._rescan_button.clicked.connect(self._rescan_all_repos)
        header.addWidget(self._rescan_button)
        self._push_all_button = FluentPushButton("Push all repositories", body, icon="arrow-up-from-line")
        self._push_all_button.setObjectName("dirty_repos_commit_body_push_all_repositories")
        self._push_all_button.setToolTip("Push every listed repository that has commits not on the remote")
        self._push_all_button.clicked.connect(self._on_push_all_repositories)
        self._push_all_button.setVisible(False)
        header.addWidget(self._push_all_button)
        body_layout.addLayout(header)

        self._splitter = FluentSplitter(Qt.Orientation.Horizontal, body)
        polish_fluent_splitter(self._splitter)

        left = QWidget(self._splitter)
        left_layout = QVBoxLayout(left)
        left_layout.setContentsMargins(0, 0, SPACE_S, 0)
        left_layout.setSpacing(SPACE_S)
        left_layout.addWidget(FluentText("Repositories", left, role=TextRole.SECONDARY))
        self._repo_list = FluentListWidget(left, compact=True)
        self._repo_list.setSelectionMode(QAbstractItemView.SelectionMode.ExtendedSelection)
        self._repo_list.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self._repo_list.setSpacing(0)
        self._repo_list.setUniformItemSizes(True)
        self._repo_list.setItemDelegate(_DenseRepoListDelegate(self._repo_list))
        self._repo_list.currentItemChanged.connect(self._on_repo_changed)
        self._repo_list.customContextMenuRequested.connect(self._on_repo_context_menu)
        left_layout.addWidget(self._repo_list, 1)
        left_layout.addWidget(self._build_commit_summary(left))
        self._splitter.addWidget(left)

        middle = QWidget(self._splitter)
        middle_layout = QVBoxLayout(middle)
        middle_layout.setContentsMargins(SPACE_S, 0, SPACE_S, 0)
        middle_layout.setSpacing(SPACE_S)
        middle_layout.addWidget(FluentText("Changed files", middle, role=TextRole.SECONDARY))
        self._file_list = _CheckableFileList(middle)
        self._file_list.setSelectionMode(QAbstractItemView.SelectionMode.ExtendedSelection)
        self._file_list.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self._file_list.itemChanged.connect(self._on_file_item_changed)
        self._file_list.currentItemChanged.connect(self._on_file_focus_changed)
        self._file_list.copy_path_clicked.connect(self._on_copy_file_path_clicked)
        self._file_list.customContextMenuRequested.connect(self._on_file_context_menu)
        self._files_stack, self._files_empty = _empty_stack(
            self._file_list,
            "No changed files.\nWorking tree is clean.",
            middle,
        )
        middle_layout.addWidget(self._files_stack, 1)

        middle_layout.addWidget(FluentText("Commit title", middle, role=TextRole.SECONDARY))
        self._subject = FluentLineEdit(middle, placeholder="Commit message")
        self._subject.textChanged.connect(self._on_subject_edited)
        self._subject.installEventFilter(self)
        middle_layout.addWidget(self._subject)

        middle_layout.addWidget(FluentText("Suggestions", middle, role=TextRole.SECONDARY))
        self._suggestions = FluentListWidget(middle, compact=True)
        self._suggestions.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
        self._suggestions.setItemDelegate(_SuggestionFilterDelegate(self._suggestions))
        self._suggestions.itemClicked.connect(self._on_suggestion_clicked)
        self._suggestions_stack, self._suggestions_empty = _empty_stack(
            self._suggestions,
            "No suggestions — working tree is clean.",
            middle,
        )
        middle_layout.addWidget(self._suggestions_stack, 1)

        buttons = QHBoxLayout()
        buttons.setSpacing(SPACE_S)
        # Qt treats a single "&" as a mnemonic; "&&" shows a literal ampersand.
        self._commit_push_button = FluentPrimaryButton("Commit && push", middle, icon="arrow-up-from-line")
        self._commit_push_button.setDefault(True)
        self._commit_push_button.clicked.connect(self._on_commit_and_push)
        self._commit_button = FluentPushButton("Commit", middle)
        self._commit_button.clicked.connect(self._on_commit)
        bind_theme(self._commit_button, self._style_commit_button)
        self._push_button = FluentPushButton("Push", middle, icon="arrow-up-from-line")
        self._push_button.clicked.connect(self._on_push)
        bind_theme(self._push_button, self._style_push_button)
        self._desktop_button = FluentPushButton("Open in GitHub Desktop", middle)
        self._desktop_button.clicked.connect(self._on_open_desktop)
        buttons.addWidget(self._commit_push_button)
        buttons.addWidget(self._commit_button)
        buttons.addWidget(self._push_button)
        buttons.addWidget(self._desktop_button)
        buttons.addStretch(1)
        middle_layout.addLayout(buttons)
        self._splitter.addWidget(middle)

        right = QWidget(self._splitter)
        right_layout = QVBoxLayout(right)
        right_layout.setContentsMargins(SPACE_S, 0, 0, 0)
        right_layout.setSpacing(SPACE_S)
        right_layout.addWidget(FluentText("Diff", right, role=TextRole.SECONDARY))
        self._right_stack = QStackedWidget(right)
        self._diff = GitDiffEdit(self._right_stack)
        self._diff.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        self._diff_empty = _empty_hint(
            self._right_stack,
            "No diff to show.\nSelect a changed file to view its diff.",
        )
        self._unpushed_note = QWidget(self._right_stack)
        note_layout = QVBoxLayout(self._unpushed_note)
        note_layout.setContentsMargins(SPACE_M, SPACE_M, SPACE_M, SPACE_M)
        note_layout.setSpacing(SPACE_M)
        self._unpushed_label = FluentText("", self._unpushed_note, word_wrap=True)
        self._unpushed_hint = FluentText(
            "Nothing to commit in this repository.",
            self._unpushed_note,
            role=TextRole.SECONDARY,
            word_wrap=True,
        )
        # Accent primary: this note only appears when the tree is clean and push remains.
        self._unpushed_push = FluentPrimaryButton("Push these commits", self._unpushed_note, icon="arrow-up-from-line")
        self._unpushed_push.clicked.connect(self._on_push)
        note_layout.addWidget(self._unpushed_label)
        note_layout.addWidget(self._unpushed_hint)
        note_row = QHBoxLayout()
        note_row.setSpacing(SPACE_S)
        note_row.addWidget(self._unpushed_push)
        note_row.addStretch(1)
        note_layout.addLayout(note_row)
        note_layout.addStretch(1)
        self._right_stack.addWidget(self._diff)
        self._right_stack.addWidget(self._diff_empty)
        self._right_stack.addWidget(self._unpushed_note)
        self._right_stack.setCurrentWidget(self._diff_empty)
        right_layout.addWidget(self._right_stack, 1)
        self._splitter.addWidget(right)

        self._splitter.setStretchFactor(0, 0)
        self._splitter.setStretchFactor(1, 0)
        self._splitter.setStretchFactor(2, 1)
        self._splitter.setCollapsible(0, False)  # noqa: FBT003
        self._splitter.setCollapsible(1, False)  # noqa: FBT003
        self._splitter.setCollapsible(2, False)  # noqa: FBT003
        show_splitter_hairlines((self._splitter,))
        sizes = load_splitter_sizes(_SPLITTER_KEY, _SPLITTER_DEFAULT)
        self._splitter.setSizes(sizes)
        self._splitter.splitterMoved.connect(self._schedule_splitter_save)
        body_layout.addWidget(self._splitter, 1)

        self._charts_page = GitCommitChartsPage(self.tabWidget)
        self.tabWidget.addTab(body, "Commit")
        self.tabWidget.addTab(self._charts_page, "Charts")
        root.addWidget(self.tabWidget, 1)
        install_fluent_app_window(self)
        self._win11_caption = install_win11_caption(self)

        self._splitter_save_timer = QTimer(self)
        self._splitter_save_timer.setSingleShot(True)
        self._splitter_save_timer.setInterval(_SPLITTER_SAVE_DELAY_MS)
        self._splitter_save_timer.timeout.connect(self._save_splitter_sizes)

        self._refresh_timer = QTimer(self)
        self._refresh_timer.setInterval(_REFRESH_MS)
        self._refresh_timer.timeout.connect(self._refresh_known_dirty)

        if initial_statuses is not None:
            self._set_statuses(list(initial_statuses))
        else:
            initial = [Path(path).resolve() for path in repos]
            self._set_statuses(refresh_repo_statuses(initial))
        self._load_quick_paste_async()
        # Defer the today/yesterday strip so the window can paint first.
        QTimer.singleShot(0, self._refresh_commit_summary)
        self._refresh_timer.start()
        apply_app_window_size_and_position(self)
        self._update_commit_enabled()

    def closeEvent(self, event: Any) -> None:  # noqa: N802
        """Stop timers, join workers, and clear the singleton when closing."""
        self.stop_background_workers()
        self._save_splitter_sizes()
        global _active_window  # noqa: PLW0603
        if _active_window is self:
            _active_window = None
        super().closeEvent(event)

    def eventFilter(self, watched: QObject, event: QEvent) -> bool:  # noqa: N802
        """Arrow keys in the commit title walk matching suggestions, like Quick paste."""
        if watched is self._subject and event.type() == QEvent.Type.KeyPress and isinstance(event, QKeyEvent):
            if event.key() == Qt.Key.Key_Down:
                self._move_suggestion(1)
                return True
            if event.key() == Qt.Key.Key_Up:
                self._move_suggestion(-1)
                return True
        return super().eventFilter(watched, event)

    def nativeEvent(self, event_type: Any, message: Any) -> tuple[bool, int]:  # noqa: N802
        """Keep caption drag and edge resize on Windows."""
        handled = try_handle_win11_caption_native_event(self, event_type, message)
        if handled is not None:
            return handled
        return cast("tuple[bool, int]", super().nativeEvent(event_type, message))

    def replace_repos(
        self,
        repos: Sequence[Path],
        *,
        initial_statuses: Sequence[DirtyRepoStatus] | None = None,
        on_line: Callable[[str], None] | None = None,
    ) -> None:
        """Replace the dirty-repo list (used when the action rescans while open)."""
        if on_line is not None:
            self._on_line = on_line
        if initial_statuses is not None:
            self._set_statuses(list(initial_statuses))
            return
        initial = [Path(path).resolve() for path in repos]
        self._set_statuses(refresh_repo_statuses(initial))

    def stop_background_workers(self) -> None:
        """Join Git/commit and Charts QThreads before this window is destroyed."""
        self._closing = True
        self._refresh_timer.stop()
        self._splitter_save_timer.stop()
        self._close_busy_toast()
        self._charts_page.stop_background_work()
        for worker in list(self._workers):
            # Drop queued finished_ok/failed before wait so close cannot touch
            # already-deleted Fluent widgets from a late main-thread slot.
            for signal in (worker.finished_ok, worker.failed, worker.finished):
                with contextlib.suppress(RuntimeError, TypeError):
                    signal.disconnect()
            if worker.isRunning() and not worker.wait(3000):
                worker.terminate()
                worker.wait(1000)
            worker.deleteLater()
        self._workers.clear()

    def _accept_suggestion(self, text: str) -> None:
        self._applying_suggestion = True
        try:
            self._subject.setText(text)
            self._subject.selectAll()
        finally:
            self._applying_suggestion = False
        self._update_commit_enabled()

    def _add_repo_section_header(self, title: str, *, count: int) -> None:
        """Add a non-selectable group heading to the repositories list."""
        item = QListWidgetItem(f"{title} ({count})")
        font = item.font()
        font.setBold(True)
        point = font.pointSizeF()
        if point > 0:
            font.setPointSizeF(max(8.0, point - 1.0))
        item.setFont(font)
        item.setFlags(item.flags() & ~Qt.ItemFlag.ItemIsSelectable)
        item.setData(_REPO_ROLE, title)
        item.setForeground(palette_for(self).text_secondary)
        self._repo_list.addItem(item)

    def _apply_repo_access(self, item: QListWidgetItem, access: RepoAccess) -> None:
        path = item.data(_REPO_ROLE)
        if not isinstance(path, Path):
            return
        item.setData(_REPO_KIND_ROLE, access.kind)
        item.setData(_REPO_SLUG_ROLE, access.github_slug)
        item.setData(_REPO_REMOTE_ROLE, access.remote_url)
        item.setIcon(self._repo_icon(access.kind))
        item.setToolTip(access.summary(path))

    def _apply_suggestion_filter(self) -> None:
        ordered = order_suggestions_for_filter(self._suggestion_subjects, self._suggestion_filter)
        self._suggestions.clear()
        for subject, matched in ordered:
            item = QListWidgetItem(subject)
            item.setData(_SUGGESTION_MATCH_ROLE, matched)
            self._suggestions.addItem(item)
        self._sync_suggestions_empty()

    def _apply_updated_statuses(
        self,
        updated: Sequence[DirtyRepoStatus],
        *,
        prefer: Path | None = None,
        announce_all_clean: bool = False,
    ) -> None:
        """Merge freshly scanned repositories into the list and rebuild the UI."""
        if not updated:
            return
        had_attention = any(status.needs_attention for status in self._statuses)
        statuses = replace_repo_statuses(self._statuses, updated, prefer_first=prefer)
        self._set_statuses(statuses)
        attention_left = any(status.needs_attention for status in statuses)
        save_git_repos_all_clean(all_clean=not attention_left)
        if announce_all_clean and had_attention and not attention_left:
            self._toast("Nothing left to commit or push")
            self._emit_line("✅ Nothing left to commit or push")

    def _apply_visibility_statuses(self, found: dict[Path, tuple[str, int]]) -> None:
        """Store cloud unpushed counts discovered while resolving visibility."""
        updated: list[DirtyRepoStatus] = []
        changed = False
        for status in self._statuses:
            payload = found.get(status.path)
            if payload is None:
                updated.append(status)
                continue
            visibility, ahead = payload
            if visibility in {"public", "private"} and (status.unpushed != ahead or status.access_kind != visibility):
                updated.append(replace(status, unpushed=ahead, access_kind=visibility))
                changed = True
            else:
                updated.append(status)
        ordered = order_repo_statuses(updated, prefer_first=self._current_repo())
        if not changed and [row.path for row in ordered] == [row.path for row in self._statuses]:
            by_path = {status.path: status for status in ordered}
            for row in range(self._repo_list.count()):
                item = self._repo_list.item(row)
                if item is None:
                    continue
                path = item.data(_REPO_ROLE)
                if not isinstance(path, Path):
                    continue
                status = by_path.get(path)
                if status is None:
                    continue
                item.setText(status.list_label())
                self._style_repo_item(item, status)
            self._statuses = ordered
            current = self._current_status()
            if current is not None and current.unpushed and not self._file_list.count():
                self._show_unpushed_note(current)
            self._set_status_text()
            self._update_commit_enabled()
            return
        self._set_statuses(ordered)

    def _begin_busy_toast(self, message: str) -> None:
        """Show a countdown toast for a long Git operation without stealing focus."""
        self._close_busy_toast()
        toast = ToastCountdownNotification(message, parent=self)
        toast.start_countdown(activate=False)
        self._busy_toast = toast
        app = QApplication.instance()
        if app is not None:
            app.processEvents()

    def _build_commit_summary(self, parent: QWidget) -> QGroupBox:
        """Build the Today / Yesterday commit totals for the repository column."""
        group = QGroupBox(parent)
        group.setObjectName("groupBox_commits")
        group.setTitle("")
        group.setToolTip(
            "Commits created today and yesterday on local branches. Public and private are GitHub repositories.",
        )
        self.groupBox_commits = group
        today_card, yesterday_card = mount_day_summary_stack(
            group,
            count=2,
            object_names=("card_commit_today", "card_commit_yesterday"),
        )
        self.commit_today_card = today_card
        self.commit_yesterday_card = yesterday_card
        bind_theme(group, self._polish_commit_summary)
        return group

    def _check_current_repo(self) -> None:
        """Re-check only the repository selected in the list."""
        if self._busy:
            return
        repo = self._current_repo()
        if repo is None:
            self._toast("Select a repository")
            return
        label = repo.name or str(repo)
        self._status_label.setText(f"Checking {label}…")
        self._emit_line(f"🔵 Checking {repo}")

        def work() -> DirtyRepoStatus:
            invalidate_unpushed_cache(repo)
            return build_repo_status(repo, resolve_visibility=True, fresh_unpushed=True)

        def done(status: DirtyRepoStatus) -> None:
            self._history_by_repo.pop(repo, None)
            self._apply_updated_statuses([status], prefer=repo)
            if status.needs_attention:
                self._toast(f"{label}: {status.list_label()}")
                self._emit_line(f"✅ {label}: {status.list_label()}")
            else:
                self._toast(f"{label} is clean")
                self._emit_line(f"✅ {label}: clean (no commit or push needed)")
            self._set_status_text()

        def failed(_message: str) -> None:
            self._set_status_text()

        self._run_worker(
            work,
            done,
            busy=True,
            busy_message=f"Checking {label}…",
            on_fail=failed,
        )

    def _checked_paths(self) -> list[str]:
        paths: list[str] = []
        for index in range(self._file_list.count()):
            item = self._file_list.item(index)
            if item is None:
                continue
            if item.checkState() == Qt.CheckState.Checked:
                path = item.data(_FILE_PATH_ROLE)
                if isinstance(path, str) and path:
                    paths.append(path)
        return paths

    def _clear_suggestions(self) -> None:
        self._suggestion_subjects = []
        self._suggestions.clear()
        self._sync_suggestions_empty()

    def _close_busy_toast(self) -> None:
        toast = self._busy_toast
        self._busy_toast = None
        if toast is None:
            return
        toast.close()
        toast.deleteLater()

    def _commit_push_tooltip(self, status: DirtyRepoStatus | None, *, can_commit: bool) -> str:
        """Explain why Commit & push is enabled or inactive."""
        if not can_commit:
            if self._busy:
                return "Busy"
            if self._current_repo() is None:
                return "Select a repository"
            if not self._checked_paths():
                return "Select files to commit"
            if not self._subject.text().strip():
                return "Enter a commit message"
            return "Cannot commit"
        if status is None:
            return "Commit selected files, then push all unpushed commits"
        if status.access_kind == "local":
            return "Local repositories are not pushed"
        return "Commit selected files, then push all unpushed commits"

    def _copy_file_texts(self, paths: list[str], *, basename: bool) -> None:
        """Put relative paths or basenames on the clipboard."""
        if not paths:
            return
        texts = [Path(path).name if basename else path for path in paths]
        clipboard = QApplication.clipboard()
        if clipboard is None:
            return
        clipboard.setText("\n".join(texts))
        if basename:
            self._toast("Copied file name" if len(paths) == 1 else "Copied file names")
        else:
            self._toast("Copied relative path" if len(paths) == 1 else "Copied relative paths")

    def _current_repo(self) -> Path | None:
        if not self._ui_alive():
            return None
        item = self._repo_list.currentItem()
        if item is None:
            return None
        path = item.data(_REPO_ROLE)
        return path if isinstance(path, Path) else None

    def _current_status(self) -> DirtyRepoStatus | None:
        repo = self._current_repo()
        if repo is None:
            return None
        try:
            resolved = repo.resolve()
        except OSError:
            resolved = repo
        for status in self._statuses:
            if status.path == repo:
                return status
            try:
                if status.path.resolve() == resolved:
                    return status
            except OSError:
                continue
        return None

    def _emit_line(self, line: str) -> None:
        if self._on_line is not None:
            self._on_line(line)

    def _focused_file(self) -> tuple[str, str] | None:
        item = self._file_list.currentItem()
        if item is None:
            return None
        path = item.data(_FILE_PATH_ROLE)
        status = item.data(_FILE_STATUS_ROLE)
        if not isinstance(path, str) or not path:
            return None
        return path, str(status or " M")

    def _load_diff_async(self) -> None:
        repo = self._current_repo()
        focused = self._focused_file()
        if repo is None or focused is None:
            self._show_diff_text("")
            return
        path, status = focused

        def work() -> str:
            return git_diff_text_for_path(repo, path, status=status)

        self._right_stack.setCurrentWidget(self._diff)
        self._run_worker(work, self._show_diff_text, busy=False)

    def _load_quick_paste_async(self) -> None:
        db = self._quick_paste_db

        def work() -> list[str]:
            return load_quick_paste_phrases(db)

        def done(phrases: list[str]) -> None:
            self._quick_paste = phrases
            self._rebuild_suggestions()

        self._run_worker(work, done, busy=False)

    def _load_repo_details_async(self, repo: Path) -> None:
        generation = self._visibility_generation

        def work() -> tuple[DirtyRepoStatus, list[CommitHistoryEntry]]:
            status = build_repo_status(repo, resolve_visibility=False, fresh_unpushed=True)
            history = self._history_by_repo.get(repo)
            if history is None:
                history = load_commit_history(repo)
            return status, history

        def done(payload: tuple[DirtyRepoStatus, list[CommitHistoryEntry]]) -> None:
            if generation != self._visibility_generation:
                return
            status, history = payload
            self._history_by_repo[repo] = history
            self._patch_repo_status(status)
            if self._current_repo() != repo:
                return
            self._show_status_details(status)

        self._run_worker(work, done, busy=False)

    def _matching_suggestion_rows(self) -> list[int]:
        rows: list[int] = []
        for row in range(self._suggestions.count()):
            item = self._suggestions.item(row)
            if item is None or item.data(_SUGGESTION_MATCH_ROLE) is False:
                continue
            rows.append(row)
        return rows

    def _merge_found_repos(self, repos: list[FoundGitRepo]) -> None:
        """Merge discovered repos into the list (attention first, then clean A — Z)."""
        scanned = {repo.path.resolve() for repo in repos}
        kept = [status for status in self._statuses if status.path.resolve() not in scanned]
        for repo in repos:
            if repo.status is not None:
                kept.append(repo.status)
            else:
                kept.append(DirtyRepoStatus(path=repo.path.resolve(), files=()))
        ordered = order_repo_statuses(kept)
        self._set_statuses(ordered)
        save_git_repos_all_clean(all_clean=not any(status.needs_attention for status in ordered))

    def _move_suggestion(self, delta: int) -> bool:
        rows = self._matching_suggestion_rows()
        if not rows:
            return False
        current = self._suggestions.currentRow()
        if current not in rows:
            row = rows[0] if delta > 0 else rows[-1]
        else:
            index = rows.index(current) + delta
            row = rows[max(0, min(index, len(rows) - 1))]
        item = self._suggestions.item(row)
        if item is None:
            return False
        self._suggestions.setCurrentItem(item)
        self._suggestions.scrollToItem(item)
        self._accept_suggestion(item.text())
        return True

    def _on_add_repositories(self) -> None:
        """Add a repository or folder to `config.json` and show what was found."""
        if self._busy:
            return
        roots = configured_git_roots()
        start = str(roots[-1]) if roots else str(Path.home())
        chosen = QFileDialog.getExistingDirectory(self, "Add repository or folder", start)
        if not chosen:
            return
        folder = Path(chosen)
        self._status_label.setText("Looking for repositories…")

        def work() -> tuple[GitRootAdd, list[FoundGitRepo]]:
            result = add_git_root(folder)
            if not folder.is_dir():
                return result, []
            return result, discover_git_repos(folder)

        def done(payload: tuple[GitRootAdd, list[FoundGitRepo]]) -> None:
            result, repos = payload
            self._set_status_text()
            if not folder.is_dir():
                self._toast(result.message)
                self._emit_line(f"❌ {result.message}")
                return
            attention = [repo for repo in repos if repo.status is not None]
            if result.added:
                self._emit_line(f"Added `{result.message}` to `paths_git_roots`")
                self._toast("Added to config.json")
            else:
                self._emit_line(f"⚪ {result.path} is already in `paths_git_roots`")
            self._emit_line(f"🔵 Found {len(repos)} repository(ies), {len(attention)} need a commit or push")
            self._merge_found_repos(repos)
            self._refresh_commit_summary()
            _FoundReposDialog(result, repos, self).exec()

        def failed(_message: str) -> None:
            self._set_status_text()

        self._run_worker(work, done, busy=True, on_fail=failed)

    def _on_commit(self) -> None:
        repo = self._current_repo()
        if repo is None or self._busy:
            return
        paths = self._checked_paths()
        subject = self._subject.text().strip()
        if not paths or not subject:
            return
        self._visibility_generation += 1

        def work() -> tuple[bool, str, DirtyRepoStatus | None]:
            ok, detail = commit_selected_paths(repo, paths, subject)
            if not ok:
                return False, detail, None
            return True, detail, build_repo_status(repo, resolve_visibility=False, fresh_unpushed=True)

        def done(result: tuple[bool, str, DirtyRepoStatus | None]) -> None:
            ok, detail, status = result
            if ok:
                self._toast(f"Committed {repo.name}")
                self._emit_line(f"✅ {repo.name}: committed — {detail}")
                self._subject.clear()
                self._history_by_repo.pop(repo, None)
                if status is not None:
                    self._apply_updated_statuses([status], prefer=repo, announce_all_clean=True)
                self._refresh_commit_summary()
            else:
                self._toast(detail)
                self._emit_line(f"❌ {repo.name}: {detail}")

        self._run_worker(work, done, busy_message=f"Committing {repo.name}…")

    def _on_commit_and_push(self) -> None:
        """Commit selected paths, then push all unpushed commits on cloud repos."""
        repo = self._current_repo()
        status = self._current_status()
        if repo is None or self._busy:
            return
        if status is not None and status.access_kind == "local":
            return
        paths = self._checked_paths()
        subject = self._subject.text().strip()
        if not paths or not subject:
            return
        self._visibility_generation += 1

        def work() -> tuple[bool, str, bool | None, DirtyRepoStatus | None]:
            ok, detail = commit_selected_paths(repo, paths, subject)
            if not ok:
                return False, detail, None, None
            push_ok, push_detail = push_current_branch(repo)
            status = build_repo_status(repo, resolve_visibility=False, fresh_unpushed=True)
            return True, push_detail, push_ok, status

        def done(result: tuple[bool, str, bool | None, DirtyRepoStatus | None]) -> None:
            ok, detail, pushed, status = result
            if not ok:
                self._toast(detail)
                self._emit_line(f"❌ {repo.name}: {detail}")
                return
            self._subject.clear()
            if pushed:
                self._toast(f"Committed and pushed {repo.name}")
                self._emit_line(f"✅ {repo.name}: committed and pushed — {detail}")
            else:
                self._toast(f"Committed {repo.name}; push failed")
                self._emit_line(f"✅ {repo.name}: committed")
                self._emit_line(f"❌ {repo.name}: push failed — {detail}")
            self._history_by_repo.pop(repo, None)
            if status is not None:
                self._apply_updated_statuses([status], prefer=repo, announce_all_clean=True)
            self._refresh_commit_summary()

        self._run_worker(work, done, busy_message=f"Committing and pushing {repo.name}…")

    def _on_copy_file_path_clicked(self, path: str) -> None:
        """Copy one relative path from the row copy icon."""
        self._copy_file_texts([path], basename=False)

    def _on_discard_selected_files(self, paths: list[str]) -> None:
        """Confirm and discard working-tree changes for the selected paths."""
        repo = self._current_repo()
        if repo is None or self._busy or not paths:
            return
        preview = "\n".join(f"  • {path}" for path in paths[:_DISCARD_PREVIEW_LIMIT])
        extra = "" if len(paths) <= _DISCARD_PREVIEW_LIMIT else f"\n  … and {len(paths) - _DISCARD_PREVIEW_LIMIT} more"
        noun = "file" if len(paths) == 1 else "files"
        if not FluentMessageDialog.ask(
            self,
            "Discard changes",
            f"Discard changes in {len(paths)} {noun}?\n\n{preview}{extra}",
            yes="Discard",
            no="Cancel",
        ):
            return

        # Drop in-flight visibility work that races with Git on the same trees.
        self._visibility_generation += 1
        self._refresh_timer.stop()
        self.tabWidget.setCurrentIndex(0)

        def work() -> tuple[bool, str, DirtyRepoStatus | None]:
            ok, detail = discard_changed_paths_in_subprocess(repo, paths)
            if not ok:
                return False, detail, None
            return True, detail, build_repo_status(repo, resolve_visibility=False, fresh_unpushed=True)

        def done(result: tuple[bool, str, DirtyRepoStatus | None]) -> None:
            if not self._refresh_timer.isActive():
                self._refresh_timer.start()
            self.tabWidget.setCurrentIndex(0)
            ok, detail, status = result
            if ok:
                self._toast(f"Discarded {len(paths)} {noun}")
                self._emit_line(f"↩️ {repo.name}: discarded — {detail}")
                self._history_by_repo.pop(repo, None)
                if status is not None:
                    self._apply_updated_statuses([status], prefer=repo, announce_all_clean=True)
            else:
                self._toast(detail)
                self._emit_line(f"❌ {repo.name}: {detail}")

        def failed(_message: str) -> None:
            if not self._refresh_timer.isActive():
                self._refresh_timer.start()
            self.tabWidget.setCurrentIndex(0)

        self._run_worker(
            work,
            done,
            busy=True,
            busy_message=f"Discarding {len(paths)} {noun}…",
            on_fail=failed,
        )

    def _on_discard_selected_repos(self, repos: list[Path]) -> None:
        """Confirm and discard all uncommitted changes in the selected repositories."""
        if self._busy or not repos:
            return
        dirty_repos = [repo for repo in repos if self._repo_changed_paths(repo)]
        if not dirty_repos:
            self._toast("No uncommitted changes in the selection")
            return
        preview = "\n".join(f"  • {repo.name}" for repo in dirty_repos[:_DISCARD_PREVIEW_LIMIT])
        extra = (
            ""
            if len(dirty_repos) <= _DISCARD_PREVIEW_LIMIT
            else f"\n  … and {len(dirty_repos) - _DISCARD_PREVIEW_LIMIT} more"
        )
        noun = "repository" if len(dirty_repos) == 1 else "repositories"
        if not FluentMessageDialog.ask(
            self,
            "Discard changes",
            f"Discard all uncommitted changes in {len(dirty_repos)} {noun}?\n\n{preview}{extra}",
            yes="Discard",
            no="Cancel",
        ):
            return

        self._visibility_generation += 1
        self._refresh_timer.stop()
        self.tabWidget.setCurrentIndex(0)

        def work() -> list[tuple[Path, bool, str, DirtyRepoStatus | None]]:
            results: list[tuple[Path, bool, str, DirtyRepoStatus | None]] = []
            for repo in dirty_repos:
                paths = [changed.path for changed in list_changed_files(repo)]
                if not paths:
                    results.append(
                        (
                            repo,
                            True,
                            "No uncommitted changes",
                            build_repo_status(repo, resolve_visibility=False, fresh_unpushed=True),
                        ),
                    )
                    continue
                ok, detail = discard_changed_paths_in_subprocess(repo, paths)
                status = build_repo_status(repo, resolve_visibility=False, fresh_unpushed=True) if ok else None
                results.append((repo, ok, detail, status))
            return results

        def done(results: list[tuple[Path, bool, str, DirtyRepoStatus | None]]) -> None:
            if not self._refresh_timer.isActive():
                self._refresh_timer.start()
            self.tabWidget.setCurrentIndex(0)
            ok_count = 0
            updated: list[DirtyRepoStatus] = []
            for repo, ok, detail, status in results:
                if ok:
                    ok_count += 1
                    self._emit_line(f"↩️ {repo.name}: discarded — {detail}")
                    self._history_by_repo.pop(repo, None)
                    if status is not None:
                        updated.append(status)
                else:
                    self._emit_line(f"❌ {repo.name}: {detail}")
            failed_count = len(results) - ok_count
            if failed_count == 0:
                self._toast(f"Discarded changes in {ok_count} {noun}")
            elif ok_count == 0:
                self._toast(f"Discard failed for {failed_count} {noun}")
            else:
                self._toast(f"Discarded {ok_count}; failed {failed_count}")
            prefer = dirty_repos[0] if dirty_repos else None
            self._apply_updated_statuses(updated, prefer=prefer, announce_all_clean=True)

        def failed(_message: str) -> None:
            if not self._refresh_timer.isActive():
                self._refresh_timer.start()
            self.tabWidget.setCurrentIndex(0)

        self._run_worker(
            work,
            done,
            busy=True,
            busy_message=f"Discarding changes in {len(dirty_repos)} {noun}…",
            on_fail=failed,
        )

    def _on_file_context_menu(self, pos: QPoint) -> None:
        """Copy paths or discard changes for the list selection."""
        item = self._file_list.itemAt(pos)
        if item is not None and not item.isSelected():
            self._file_list.clearSelection()
            item.setSelected(True)
            self._file_list.setCurrentItem(item)
        paths = self._selected_file_paths()
        if not paths:
            return
        menu = FluentMenu("", self)
        add_lucide_action(menu, "Copy relative path", COPY_BUTTON_ICON).triggered.connect(
            lambda: self._copy_file_texts(paths, basename=False),
        )
        add_lucide_action(menu, "Copy file name", "file").triggered.connect(
            lambda: self._copy_file_texts(paths, basename=True),
        )
        menu.addSeparator()
        add_lucide_action(menu, "Discard changes", "undo-2").triggered.connect(
            lambda: self._on_discard_selected_files(paths),
        )
        menu.exec(self._file_list.viewport().mapToGlobal(pos))

    def _on_file_focus_changed(
        self,
        _current: QListWidgetItem | None,
        _previous: QListWidgetItem | None,
    ) -> None:
        if self._suppress_file_signals:
            return
        self._load_diff_async()

    def _on_file_item_changed(self, _item: QListWidgetItem) -> None:
        if self._suppress_file_signals:
            return
        self._rebuild_suggestions()
        self._update_commit_enabled()

    def _on_open_desktop(self) -> None:
        repo = self._current_repo()
        if repo is None:
            return
        ok, detail = open_github_desktop_nonblocking(repo)
        if ok:
            self._toast(f"Opened {repo.name}")
            self._emit_line(f"📂 {repo.name}: opened in GitHub Desktop")
        else:
            self._toast(detail)
            self._emit_line(f"❌ {repo.name}: {detail}")

    def _on_push(self) -> None:
        status = self._current_status()
        if status is None or self._busy or status.access_kind == "local" or status.unpushed <= 0:
            return
        repo = status.path
        self._visibility_generation += 1

        def work() -> tuple[bool, str, DirtyRepoStatus | None]:
            ok, detail = push_current_branch(repo)
            if not ok:
                return False, detail, None
            return True, detail, build_repo_status(repo, resolve_visibility=False, fresh_unpushed=True)

        def done(result: tuple[bool, str, DirtyRepoStatus | None]) -> None:
            ok, detail, fresh = result
            if ok:
                self._toast(f"Pushed {repo.name}")
                self._emit_line(f"✅ {repo.name}: pushed — {detail}")
                if fresh is not None:
                    self._apply_updated_statuses([fresh], prefer=repo, announce_all_clean=True)
            else:
                self._toast(detail)
                self._emit_line(f"❌ {repo.name}: {detail}")

        self._run_worker(work, done, busy_message=f"Pushing {repo.name}…")

    def _on_push_all_repositories(self) -> None:
        """Push every listed cloud repository that still has unpushed commits."""
        if self._busy:
            return
        pushable = statuses_needing_push(self._statuses)
        if not pushable:
            self._toast("No repositories with unpushed commits")
            return
        repos = [status.path for status in pushable]
        noun = "repository" if len(repos) == 1 else "repositories"
        self._visibility_generation += 1

        def work() -> list[tuple[Path, bool, str, DirtyRepoStatus | None]]:
            results: list[tuple[Path, bool, str, DirtyRepoStatus | None]] = []
            for repo in repos:
                ok, detail = push_current_branch(repo)
                status = build_repo_status(repo, resolve_visibility=False, fresh_unpushed=True) if ok else None
                results.append((repo, ok, detail, status))
            return results

        def done(results: list[tuple[Path, bool, str, DirtyRepoStatus | None]]) -> None:
            ok_count = 0
            updated: list[DirtyRepoStatus] = []
            for repo, ok, detail, status in results:
                if ok:
                    ok_count += 1
                    self._emit_line(f"✅ {repo.name}: pushed — {detail}")
                    if status is not None:
                        updated.append(status)
                else:
                    self._emit_line(f"❌ {repo.name}: {detail}")
            failed_count = len(results) - ok_count
            if failed_count == 0:
                self._toast(f"Pushed {ok_count} {noun}")
            elif ok_count == 0:
                self._toast(f"Push failed for {failed_count} {noun}")
            else:
                self._toast(f"Pushed {ok_count}; failed {failed_count}")
            prefer = repos[0] if repos else None
            self._apply_updated_statuses(updated, prefer=prefer, announce_all_clean=True)
            self._refresh_commit_summary()

        self._run_worker(
            work,
            done,
            busy_message=f"Pushing {len(repos)} {noun}…",
        )

    def _on_repo_changed(
        self,
        current: QListWidgetItem | None,
        _previous: QListWidgetItem | None,
    ) -> None:
        if current is None:
            self._populate_files([])
            self._clear_suggestions()
            self._show_diff_text("")
            self._update_commit_enabled()
            return
        path = current.data(_REPO_ROLE)
        if isinstance(path, Path):
            status = self._current_status()
            if status is not None:
                self._show_status_details(status)
            self._load_repo_details_async(path)

    def _on_repo_context_menu(self, pos: QPoint) -> None:
        """Discard uncommitted changes for one or more selected repositories."""
        item = self._repo_list.itemAt(pos)
        if item is not None and not item.isSelected():
            self._repo_list.clearSelection()
            item.setSelected(True)
            self._repo_list.setCurrentItem(item)
        repos = self._selected_repos()
        if not repos:
            return
        menu = FluentMenu("", self)
        add_lucide_action(menu, "Discard changes", "undo-2").triggered.connect(
            lambda: self._on_discard_selected_repos(repos),
        )
        menu.exec(self._repo_list.viewport().mapToGlobal(pos))

    def _on_subject_edited(self, text: str) -> None:
        self._update_commit_enabled()
        if self._applying_suggestion or text == self._suggestion_filter:
            return
        self._suggestion_filter = text
        self._apply_suggestion_filter()

    def _on_suggestion_clicked(self, item: QListWidgetItem) -> None:
        self._accept_suggestion(item.text())

    def _paint_commit_summary(self) -> None:
        """Fill the Today and Yesterday cards from the latest counts."""
        summary = self._commit_summary
        apply_commit_day_summary_card(
            self.commit_today_card,
            summary.today.total,
            summary.today.public,
            summary.today.private,
            today=True,
            local=summary.today.local,
            other=summary.today.other,
        )
        apply_commit_day_summary_card(
            self.commit_yesterday_card,
            summary.yesterday.total,
            summary.yesterday.public,
            summary.yesterday.private,
            today=False,
            local=summary.yesterday.local,
            other=summary.yesterday.other,
        )

    def _patch_repo_status(self, status: DirtyRepoStatus) -> None:
        """Update one repository; rebuild the list only when its section changes."""
        old = next((row for row in self._statuses if row.path == status.path), None)
        if old is None:
            self._apply_updated_statuses([status], prefer=status.path)
            return
        if old == status:
            return
        if old.needs_attention != status.needs_attention:
            self._apply_updated_statuses([status], prefer=self._current_repo())
            return
        self._statuses = [status if row.path == status.path else row for row in self._statuses]
        if not self._ui_alive():
            return
        for row in range(self._repo_list.count()):
            item = self._repo_list.item(row)
            if item is None:
                continue
            path = item.data(_REPO_ROLE)
            if path != status.path:
                continue
            item.setText(status.list_label())
            self._style_repo_item(item, status)
            break
        self._set_status_text()
        self._update_commit_enabled()

    def _polish_commit_summary(self) -> None:
        """Restyle the commit summary when the theme changes."""
        quiet_group_box(self.groupBox_commits, untitled=True)
        self._paint_commit_summary()

    def _populate_files(self, files: list[ChangedFile] | tuple[ChangedFile, ...]) -> None:
        self._suppress_file_signals = True
        self._file_list.clear()
        for changed in files:
            item = QListWidgetItem(changed.path)
            caption = _file_status_glyph(changed.status)[2]
            item.setToolTip(f"{caption}: {changed.path}")
            item.setFlags(
                Qt.ItemFlag.ItemIsEnabled | Qt.ItemFlag.ItemIsSelectable | Qt.ItemFlag.ItemIsUserCheckable,
            )
            item.setCheckState(Qt.CheckState.Checked)
            item.setData(_FILE_PATH_ROLE, changed.path)
            item.setData(_FILE_STATUS_ROLE, changed.status)
            self._file_list.addItem(item)
        self._suppress_file_signals = False
        if self._file_list.count():
            self._files_stack.setCurrentWidget(self._file_list)
            self._file_list.setCurrentRow(0)
        else:
            self._files_stack.setCurrentWidget(self._files_empty)
        self._update_commit_enabled()

    def _populate_repos(self) -> None:
        current = self._current_repo()
        select_path = preferred_repo_after_refresh(self._statuses, current)
        self._repo_list.blockSignals(True)  # noqa: FBT003
        self._repo_list.clear()
        attention = [status for status in self._statuses if status.needs_attention]
        other = [status for status in self._statuses if not status.needs_attention]
        select_row = -1

        def add_status_row(status: DirtyRepoStatus) -> None:
            nonlocal select_row
            item = QListWidgetItem(status.list_label())
            item.setData(_REPO_ROLE, status.path)
            # Use status fields — never call Git on the UI thread here.
            self._apply_repo_access(item, status.as_access())
            self._style_repo_item(item, status)
            self._repo_list.addItem(item)
            if select_path is not None and status.path == select_path:
                select_row = self._repo_list.count() - 1

        if attention:
            self._add_repo_section_header(_REPO_SECTION_ATTENTION, count=len(attention))
            for status in attention:
                add_status_row(status)
        if other:
            self._add_repo_section_header(_REPO_SECTION_OTHER, count=len(other))
            for status in other:
                add_status_row(status)

        self._repo_list.blockSignals(False)  # noqa: FBT003
        if self._repo_list.count():
            if select_row < 0:
                select_row = next(
                    (
                        row
                        for row in range(self._repo_list.count())
                        if ((item := self._repo_list.item(row)) is not None and isinstance(item.data(_REPO_ROLE), Path))
                    ),
                    0,
                )
            row = min(select_row, self._repo_list.count() - 1)
            self._repo_list.setCurrentRow(row)
            item = self._repo_list.item(row)
            if item is not None:
                # Jumping from a cleaned repo into the next attention row should
                # bring the Needs-commit section back into view.
                scroll = (
                    QAbstractItemView.ScrollHint.PositionAtTop
                    if select_path is not None and select_path != current
                    else QAbstractItemView.ScrollHint.EnsureVisible
                )
                self._repo_list.scrollToItem(item, scroll)
        else:
            self._populate_files([])
            self._clear_suggestions()
            self._show_diff_text("")
            self._update_commit_enabled()
        self._resolve_repo_visibility()

    def _push_tooltip(self, status: DirtyRepoStatus | None) -> str:
        """Explain why Push is enabled or inactive for the selected repository."""
        if status is None:
            return "Select a repository"
        if status.access_kind == "local":
            return "Local repositories are not pushed"
        if status.unpushed <= 0:
            return "Nothing to push"
        noun = "commit" if status.unpushed == 1 else "commits"
        return f"Push {status.unpushed} {noun}"

    def _rebuild_suggestions(self) -> None:
        repo = self._current_repo()
        history = self._history_by_repo.get(repo, []) if repo is not None else []
        self._suggestion_subjects = rank_commit_subjects(
            set(self._checked_paths()),
            history,
            self._quick_paste,
        )
        self._apply_suggestion_filter()

    def _refresh_commit_summary(self) -> None:
        """Recount today's and yesterday's commits across configured repositories."""
        if self._commit_summary_running:
            self._commit_summary_pending = True
            return
        self._commit_summary_running = True

        def work() -> CommitDaySummary:
            return count_recent_commits(configured_git_roots())

        def done(summary: CommitDaySummary) -> None:
            self._commit_summary_running = False
            self._commit_summary = summary
            self._paint_commit_summary()
            if self._commit_summary_pending:
                self._commit_summary_pending = False
                self._refresh_commit_summary()

        def failed(_message: str) -> None:
            self._commit_summary_running = False
            if self._commit_summary_pending:
                self._commit_summary_pending = False
                self._refresh_commit_summary()

        self._run_worker(work, done, busy=False, on_fail=failed)

    def _refresh_known_dirty(self, prefer: Path | None = None) -> None:
        if self._busy:
            return
        known = [status.path for status in self._statuses]
        prefer_path = prefer or self._current_repo()
        had_attention = any(status.needs_attention for status in self._statuses)

        def work() -> list[DirtyRepoStatus]:
            return refresh_repo_statuses(known, prefer_first=prefer_path)

        def done(statuses: list[DirtyRepoStatus]) -> None:
            self._set_statuses(statuses)
            attention_left = any(status.needs_attention for status in statuses)
            save_git_repos_all_clean(all_clean=not attention_left)
            if had_attention and not attention_left:
                self._toast("Nothing left to commit or push")
                self._emit_line("✅ Nothing left to commit or push")

        self._run_worker(work, done, busy=False)

    def _repo_changed_paths(self, repo: Path) -> list[str]:
        """Return cached changed paths for `repo`, or an empty list when unknown."""
        try:
            resolved = repo.resolve()
        except OSError:
            resolved = repo
        for status in self._statuses:
            if status.path == repo:
                return [changed.path for changed in status.files]
            try:
                if status.path.resolve() == resolved:
                    return [changed.path for changed in status.files]
            except OSError:
                continue
        return []

    def _repo_icon(self, kind: str) -> QIcon:
        palette = palette_for(self)
        if kind == "local":
            color = palette.text_secondary
        elif kind == "private":
            color = palette.caution
        else:
            color = palette.accent
        return create_lucide_icon(_ACCESS_ICONS.get(kind, "folder-git"), ICON_SIZE, color=color)

    def _rescan_all_repos(self) -> None:
        if self._busy:
            return
        self._status_label.setText("Checking all repositories…")
        self._emit_line("🔵 Checking all repositories from `paths_git_roots`")

        def work() -> tuple[list[Path], list[DirtyRepoStatus]]:
            roots = configured_git_roots()
            return roots, scan_all_repo_statuses(roots)

        def done(payload: tuple[list[Path], list[DirtyRepoStatus]]) -> None:
            roots, statuses = payload
            if not roots:
                self._toast("`paths_git_roots` is empty")
                self._emit_line("❌ `paths_git_roots` is missing or empty in config.json.")
                self._set_status_text()
                return
            self._set_statuses(statuses)
            attention = [status for status in statuses if status.needs_attention]
            save_git_repos_all_clean(all_clean=not attention)
            self._emit_line(f"🔵 Scanned {len(roots)} root(s) from `paths_git_roots`")
            for root in roots:
                self._emit_line(f"  • {root}")
            if attention:
                self._toast(f"{len(attention)} repo(s) need a commit or push")
                self._emit_line(f"🔶 {len(attention)} repository(ies) need a commit or push")
            else:
                self._toast("All Git repos are committed and pushed")
                self._emit_line("✅ No repositories need a commit or push")
            self._refresh_commit_summary()

        def failed(_message: str) -> None:
            self._set_status_text()

        self._run_worker(
            work,
            done,
            busy=True,
            busy_message="Checking all repositories…",
            on_fail=failed,
        )

    def _resolve_repo_visibility(self) -> None:
        if self._busy:
            return
        pending: list[tuple[Path, str, str]] = []
        for row in range(self._repo_list.count()):
            item = self._repo_list.item(row)
            if item is None or item.data(_REPO_KIND_ROLE) != "remote":
                continue
            slug = item.data(_REPO_SLUG_ROLE)
            path = item.data(_REPO_ROLE)
            if not isinstance(slug, str) or "/" not in slug or not isinstance(path, Path):
                continue
            owner, _, name = slug.partition("/")
            if owner and name:
                pending.append((path, owner, name))
        self._visibility_generation += 1
        generation = self._visibility_generation
        if not pending:
            return

        def work() -> dict[Path, tuple[str, int]]:
            from harrix_swiss_knife.actions.common.github_https import (  # noqa: PLC0415
                github_api_headers,
            )
            from harrix_swiss_knife.config_model import load_app_config  # noqa: PLC0415

            # Load config once — re-resolving snippets per repo races with discard.
            headers = github_api_headers(config=load_app_config())
            found: dict[Path, tuple[str, int]] = {}
            for path, owner, name in pending:
                visibility = github_repo_visibility(owner, name, headers=headers)
                ahead = unpushed_commit_count(path) if visibility in {"public", "private"} else 0
                found[path] = (visibility, ahead)
            return found

        def done(found: object) -> None:
            if generation != self._visibility_generation:
                return
            if not isinstance(found, dict):
                return
            for row in range(self._repo_list.count()):
                item = self._repo_list.item(row)
                if item is None:
                    continue
                path = item.data(_REPO_ROLE)
                if not isinstance(path, Path):
                    continue
                visibility, _ahead = found.get(path, ("", 0))
                if visibility not in {"public", "private"}:
                    continue
                remote = item.data(_REPO_REMOTE_ROLE)
                self._apply_repo_access(
                    item,
                    repo_access_from_remote(str(remote or ""), visibility=visibility),
                )
            self._apply_visibility_statuses(found)

        self._run_worker(work, done, busy=False)

    def _run_worker(
        self,
        fn: Callable[[], Any],
        on_done: Callable[[Any], None],
        *,
        busy: bool = True,
        busy_message: str | None = None,
        on_fail: Callable[[str], None] | None = None,
    ) -> None:
        # No QObject parent: parenting a running QThread to the window makes Qt
        # destroy it on quit before closeEvent can wait, which aborts the process.
        worker = _FnWorker(fn)
        self._workers.append(worker)

        def finished(result: Any) -> None:
            if not self._ui_alive():
                return
            if busy_message is not None:
                self._close_busy_toast()
            if busy:
                self._busy = False
                self._update_commit_enabled()
            on_done(result)

        def failed(message: str) -> None:
            if not self._ui_alive():
                return
            if busy_message is not None:
                self._close_busy_toast()
            if busy:
                self._busy = False
                self._update_commit_enabled()
            self._toast(message)
            self._emit_line(f"❌ {message}")
            if on_fail is not None:
                on_fail(message)

        def cleanup() -> None:
            # Only after QThread.finished — never deleteLater from inside run().
            if worker in self._workers:
                self._workers.remove(worker)
            worker.deleteLater()

        worker.finished_ok.connect(finished)
        worker.failed.connect(failed)
        worker.finished.connect(cleanup)
        if busy:
            self._busy = True
            self._update_commit_enabled()
        if busy_message is not None:
            self._begin_busy_toast(busy_message)
        worker.start()

    def _save_splitter_sizes(self) -> None:
        save_splitter_sizes(_SPLITTER_KEY, self._splitter.sizes(), _SPLITTER_DEFAULT)

    def _schedule_splitter_save(self, *_args: object) -> None:
        self._splitter_save_timer.start()

    def _selected_file_paths(self) -> list[str]:
        """Return selected changed-file paths in list order (not checkbox state)."""
        paths: list[str] = []
        for index in range(self._file_list.count()):
            item = self._file_list.item(index)
            if item is None or not item.isSelected():
                continue
            path = item.data(_FILE_PATH_ROLE)
            if isinstance(path, str) and path:
                paths.append(path)
        return paths

    def _selected_repos(self) -> list[Path]:
        """Return selected repository paths in list order."""
        repos: list[Path] = []
        for index in range(self._repo_list.count()):
            item = self._repo_list.item(index)
            if item is None or not item.isSelected():
                continue
            path = item.data(_REPO_ROLE)
            if isinstance(path, Path):
                repos.append(path)
        return repos

    def _set_status_text(self) -> None:
        count = len(self._statuses)
        dirty_count = sum(1 for status in self._statuses if status.is_dirty)
        push_count = sum(1 for status in self._statuses if status.unpushed)
        attention_count = sum(1 for status in self._statuses if status.needs_attention)
        if count == 0:
            self._status_label.setText("No repositories found under paths_git_roots.")
            return
        if attention_count == 0:
            noun = "repository" if count == 1 else "repositories"
            self._status_label.setText(f"No commit or push needed · {count} {noun} listed.")
            return
        parts: list[str] = []
        if dirty_count:
            parts.append(f"{dirty_count} with uncommitted changes")
        if push_count:
            parts.append(f"{push_count} with unpushed commits")
        self._status_label.setText(", ".join(parts) + f" · {count} listed.")

    def _set_statuses(self, statuses: list[DirtyRepoStatus]) -> None:
        self._statuses = order_repo_statuses(statuses)
        self._populate_repos()
        self._set_status_text()
        self._update_commit_enabled()

    def _show_diff_text(self, text: str) -> None:
        """Show a textual diff, or an empty hint when there is nothing to display."""
        if text.strip():
            self._diff.setPlainText(text)
            self._right_stack.setCurrentWidget(self._diff)
            return
        if self._current_repo() is None:
            self._diff_empty.setText("Select a repository to review changes.")
        elif self._file_list.count() == 0:
            self._diff_empty.setText("No diff to show.\nWorking tree is clean.")
        else:
            self._diff_empty.setText("No diff to show.\nSelect a changed file to view its diff.")
        self._right_stack.setCurrentWidget(self._diff_empty)

    def _show_status_details(self, status: DirtyRepoStatus) -> None:
        """Fill files, suggestions, and the right pane from a cached repository status."""
        files = list(status.files)
        if not files:
            if is_cloud_access(status.access_kind) and status.unpushed > 0:
                self._populate_files([])
                self._clear_suggestions()
                self._show_unpushed_note(status)
                return
            self._populate_files([])
            self._clear_suggestions()
            self._show_diff_text("")
            self._update_commit_enabled()
            return
        self._populate_files(files)
        self._rebuild_suggestions()
        self._load_diff_async()

    def _show_unpushed_note(self, status: DirtyRepoStatus) -> None:
        """Explain a clean cloud repository and offer to push its commits."""
        noun = "commit" if status.unpushed == 1 else "commits"
        self._unpushed_label.setText(
            f"{status.unpushed} {noun} on this repository are not on the remote. The working tree is clean.",
        )
        self._unpushed_push.setText(f"Push {status.unpushed} {noun}")
        self._right_stack.setCurrentWidget(self._unpushed_note)
        self._update_commit_enabled()

    def _style_commit_button(self) -> None:
        """Use accent chrome for Commit on local repositories."""
        button = self._commit_button
        palette = palette_for(button)
        if self._commit_emphasized:
            button.setStyleSheet(accent_button_qss(palette))
        else:
            button.setStyleSheet(push_button_qss(palette))

    def _style_push_button(self) -> None:
        """Use accent chrome when Push is the only remaining action."""
        button = self._push_button
        palette = palette_for(button)
        if self._push_emphasized:
            button.setStyleSheet(accent_button_qss(palette))
            button.setIcon(create_lucide_icon("arrow-up-from-line", ICON_SIZE, color=palette.text_on_accent))
        else:
            button.setStyleSheet(push_button_qss(palette))
            button.setIcon(themed_icon("arrow-up-from-line", palette))
        button.setIconSize(QSize(ICON_SIZE, ICON_SIZE))

    def _style_repo_item(self, item: QListWidgetItem, status: DirtyRepoStatus) -> None:
        """Mute clean repositories so attention rows stand out at the top."""
        palette = palette_for(self)
        if status.needs_attention:
            item.setForeground(palette.text_primary)
            return
        item.setForeground(palette.text_secondary)

    def _sync_busy_chrome(self) -> None:
        """Block the Commit and Charts pages while a Git toast job is running."""
        if not self._ui_alive():
            return
        self.tabWidget.setEnabled(not self._busy)

    def _sync_suggestions_empty(self) -> None:
        """Show a hint when the suggestions list has no rows."""
        if self._suggestions.count():
            self._suggestions_stack.setCurrentWidget(self._suggestions)
            return
        if self._file_list.count() == 0:
            self._suggestions_empty.setText("No suggestions — working tree is clean.")
        elif self._suggestion_filter.strip():
            self._suggestions_empty.setText("No suggestions match the commit title.")
        else:
            self._suggestions_empty.setText("No suggestions for the selected files.")
        self._suggestions_stack.setCurrentWidget(self._suggestions_empty)

    def _toast(self, message: str) -> None:
        toast = ToastNotification(message, duration=2000, parent=self)
        toast.present(activate=False)

    def _ui_alive(self) -> bool:
        """Return whether this window and its repo list are still usable."""
        return not self._closing and isValid(self) and isValid(self._repo_list)

    def _update_commit_enabled(self) -> None:
        if not self._ui_alive():
            return
        self._sync_busy_chrome()
        enabled = (
            not self._busy
            and self._current_repo() is not None
            and bool(self._checked_paths())
            and bool(self._subject.text().strip())
        )
        self._commit_button.setEnabled(enabled)
        status = self._current_status()
        is_local = status is not None and status.access_kind == "local"
        # Local repos have no remote: hide push actions and make Commit the primary.
        self._commit_push_button.setVisible(not is_local)
        self._push_button.setVisible(not is_local)
        self._commit_emphasized = is_local
        self._style_commit_button()
        self._commit_button.setDefault(is_local)
        self._commit_push_button.setDefault(not is_local)
        # Any non-local repo can Commit & push (public, private, or unresolved remote).
        can_commit_push = enabled and not is_local
        self._commit_push_button.setEnabled(can_commit_push)
        self._commit_push_button.setToolTip(self._commit_push_tooltip(status, can_commit=enabled))
        can_push = not self._busy and status is not None and not is_local and status.unpushed > 0
        self._push_button.setEnabled(can_push)
        self._push_button.setToolTip(self._push_tooltip(status))
        # Accent Push when the tree is clean and only a cloud push remains.
        self._push_emphasized = can_push and self._file_list.count() == 0
        self._style_push_button()
        self._unpushed_push.setEnabled(can_push)
        self._desktop_button.setEnabled(self._current_repo() is not None and not self._busy)
        self._check_button.setEnabled(self._current_repo() is not None and not self._busy)
        self._rescan_button.setEnabled(not self._busy)
        self._add_button.setEnabled(not self._busy)
        pushable = statuses_needing_push(self._statuses)
        has_pushable = bool(pushable)
        self._push_all_button.setVisible(has_pushable)
        self._push_all_button.setEnabled(has_pushable and not self._busy)
        if has_pushable:
            repo_noun = "repository" if len(pushable) == 1 else "repositories"
            commit_total = sum(status.unpushed for status in pushable)
            commit_noun = "commit" if commit_total == 1 else "commits"
            self._push_all_button.setToolTip(
                f"Push {len(pushable)} {repo_noun} ({commit_total} {commit_noun} not on the remote)",
            )
        else:
            self._push_all_button.setToolTip(
                "Push every listed repository that has commits not on the remote",
            )


class _CheckableFileList(FluentListWidget):
    """Changed-file list: Fluent checkbox delegate, no stylesheet check glyph."""

    copy_path_clicked = Signal(str)

    def __init__(self, parent: QWidget | None = None) -> None:
        """Create a compact file list that paints its own checkboxes."""
        super().__init__(parent, compact=True)
        self.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        self.setMouseTracking(True)
        self._copy_hover_row = -1
        self._copy_flash_row = -1
        self._copy_flash_timer = QTimer(self)
        self._copy_flash_timer.setSingleShot(True)
        self._copy_flash_timer.timeout.connect(self._clear_copy_flash)
        self.setItemDelegate(_FileCheckDelegate(self))
        viewport = self.viewport()
        viewport.setMouseTracking(True)
        viewport.installEventFilter(self)

    def copy_row_flashed(self, row: int) -> bool:
        """Return whether `row` is showing the post-copy flash."""
        return row >= 0 and row == self._copy_flash_row

    def copy_row_hovered(self, row: int) -> bool:
        """Return whether the copy control on `row` is hovered."""
        return row >= 0 and row == self._copy_hover_row

    def eventFilter(self, watched: QObject, event: QEvent) -> bool:  # noqa: N802
        """Track copy-button hover for chrome, cursor, and tooltip."""
        if watched is self.viewport():
            etype = event.type()
            if etype == QEvent.Type.MouseMove and isinstance(event, QMouseEvent):
                self._update_copy_hover(event.position().toPoint())
            elif etype == QEvent.Type.Leave:
                self._clear_copy_hover()
            elif etype == QEvent.Type.ToolTip and isinstance(event, QHelpEvent):
                return self._handle_copy_tooltip(event)
        return super().eventFilter(watched, event)

    def flash_copy_row(self, row: int) -> None:
        """Briefly highlight the copy control after a successful copy."""
        if row < 0:
            return
        previous = self._copy_flash_row
        self._copy_flash_row = row
        self._copy_flash_timer.start(_COPY_FLASH_MS)
        self._refresh_row(previous)
        self._refresh_row(row)

    def refresh_theme(self) -> None:
        """Re-apply list chrome and collapse the native indicator."""
        super().refresh_theme()
        self.setStyleSheet(self.styleSheet() + "\nQListWidget::indicator { width: 0px; height: 0px; }\n")

    def _clear_copy_flash(self) -> None:
        previous = self._copy_flash_row
        self._copy_flash_row = -1
        self._refresh_row(previous)

    def _clear_copy_hover(self) -> None:
        previous = self._copy_hover_row
        self._copy_hover_row = -1
        self.viewport().unsetCursor()
        QToolTip.hideText()
        self._refresh_row(previous)

    def _handle_copy_tooltip(self, event: QHelpEvent) -> bool:
        """Show copy tip on the icon; otherwise let the row status tip win."""
        pos = event.pos()
        index = self.indexAt(pos)
        if not index.isValid():
            return False
        item = self.item(index.row())
        if item is None:
            return False
        hit = _file_copy_hit_rect(self.visualItemRect(item))
        if not hit.contains(pos):
            return False
        # Anchor below the plate so the tip does not sit under the cursor.
        tip_pos = self.viewport().mapToGlobal(QPoint(hit.center().x(), hit.bottom() + 4))
        QToolTip.showText(tip_pos, _COPY_PATH_TOOLTIP, self.viewport(), hit)
        return True

    def _refresh_row(self, row: int) -> None:
        if row < 0:
            return
        item = self.item(row)
        if item is None:
            return
        index = self.indexFromItem(item)
        if index.isValid():
            self.update(index)

    def _update_copy_hover(self, pos: QPoint) -> None:
        index = self.indexAt(pos)
        row = -1
        if index.isValid():
            item = self.item(index.row())
            if item is not None and _file_copy_hit_rect(self.visualItemRect(item)).contains(pos):
                row = index.row()
        previous = self._copy_hover_row
        if row != previous:
            self._copy_hover_row = row
            self._refresh_row(previous)
            self._refresh_row(row)
            if row >= 0:
                # Drop the row "Modified: …" tip so it cannot fight the copy tip.
                QToolTip.hideText()
        if row >= 0:
            self.viewport().setCursor(QCursor(Qt.CursorShape.PointingHandCursor))
        else:
            self.viewport().unsetCursor()


class _DenseRepoListDelegate(QStyledItemDelegate):
    """Force compact row height; QSS padding alone stays tall on Windows."""

    def sizeHint(self, option: QStyleOptionViewItem, index: QModelIndex | QPersistentModelIndex) -> QSize:  # noqa: N802
        """Return a compact height based on font and list icon size."""
        hint = super().sizeHint(option, index)
        # Always reserve icon height so section headers match repo rows (uniform sizes).
        height = max(option.fontMetrics.height(), ICON_SIZE) + 2 * _REPO_LIST_ROW_PAD
        hint.setHeight(height)
        widget = option.widget
        if widget is not None:
            width = widget.viewport().width()
            if width > 0:
                hint.setWidth(width)
        return hint


class _FileCheckDelegate(QStyledItemDelegate):
    """Paint a Fluent checkbox, status icon, path, and a copy-path control."""

    def editorEvent(  # noqa: N802
        self,
        event: QEvent,
        model: QAbstractItemModel,
        option: QStyleOptionViewItem,
        index: QModelIndex | QPersistentModelIndex,
    ) -> bool:
        """Handle clicks on the copy icon or the checkbox."""
        if (
            event.type() in {QEvent.Type.MouseButtonRelease, QEvent.Type.MouseButtonDblClick}
            and isinstance(event, QMouseEvent)
            and event.button() == Qt.MouseButton.LeftButton
        ):
            point = event.position().toPoint()
            if _file_copy_hit_rect(option.rect).contains(point):
                if event.type() == QEvent.Type.MouseButtonRelease:
                    path = index.data(_FILE_PATH_ROLE)
                    widget = option.widget
                    if isinstance(path, str) and path and isinstance(widget, _CheckableFileList):
                        widget.flash_copy_row(index.row())
                        widget.copy_path_clicked.emit(path)
                return True
            if not _file_check_rect(option.rect).contains(point):
                return False
            if event.type() == QEvent.Type.MouseButtonRelease:
                _toggle_check_state(model, index)
            return True
        return super().editorEvent(event, model, option, index)

    def paint(
        self,
        painter: QPainter,
        option: QStyleOptionViewItem,
        index: QModelIndex | QPersistentModelIndex,
    ) -> None:
        """Draw the row fill, checkbox, status icon, path, and copy control."""
        opt = QStyleOptionViewItem(option)
        self.initStyleOption(opt, index)
        checked = opt.checkState == Qt.CheckState.Checked
        text = opt.text
        opt.text = ""
        opt.checkState = Qt.CheckState.Unchecked
        opt.features = opt.features & ~QStyleOptionViewItem.ViewItemFeature.HasCheckIndicator
        widget = opt.widget
        style = widget.style() if widget is not None else None
        if style is None:
            super().paint(painter, option, index)
            return
        style.drawControl(QStyle.ControlElement.CE_ItemViewItem, opt, painter, widget)
        box = _file_check_rect(option.rect)
        paint_lucide_checkbox(
            painter,
            box,
            checked=checked,
            enabled=bool(opt.state & QStyle.StateFlag.State_Enabled),
            size=CHECKBOX_INDICATOR_PX,
            colors=indicator_colors(widget),
        )
        status = index.data(_FILE_STATUS_ROLE)
        icon_name, color_role, _ = _file_status_glyph(status if isinstance(status, str) else "")
        palette = palette_for(widget)
        icon_rect = QRect(
            box.right() + SPACE_S,
            option.rect.top() + max(0, (option.rect.height() - ICON_SIZE) // 2),
            ICON_SIZE,
            ICON_SIZE,
        )
        create_lucide_icon(icon_name, ICON_SIZE, color=_status_palette_color(palette, color_role)).paint(
            painter,
            icon_rect,
        )
        plate = _file_copy_hit_rect(option.rect)
        copy_rect = _file_copy_rect(option.rect)
        path_left = icon_rect.right() + SPACE_S
        path_right = plate.left() - SPACE_XS
        path_rect = QRect(path_left, option.rect.top(), max(0, path_right - path_left), option.rect.height())
        painter.save()
        painter.setFont(opt.font)
        elided = opt.fontMetrics.elidedText(text, Qt.TextElideMode.ElideRight, path_rect.width())
        painter.setPen(palette.text_primary)
        painter.drawText(
            path_rect,
            int(Qt.AlignmentFlag.AlignVCenter | Qt.AlignmentFlag.AlignLeft),
            elided,
        )
        painter.restore()
        list_widget = widget if isinstance(widget, _CheckableFileList) else None
        row = index.row()
        hovered = list_widget is not None and list_widget.copy_row_hovered(row)
        flashed = list_widget is not None and list_widget.copy_row_flashed(row)
        if hovered or flashed:
            fill = palette.subtle_hover if hovered and not flashed else palette.success_bg
            stroke = palette.success if flashed else palette.control_stroke
            paint_surface(painter, plate, fill, stroke, RADIUS_CONTROL)
        glyph = _COPY_DONE_ICON if flashed else COPY_BUTTON_ICON
        color = palette.success if flashed else (palette.text_primary if hovered else palette.text_secondary)
        create_lucide_icon(glyph, ICON_SIZE, color=color).paint(painter, copy_rect)

    def sizeHint(self, option: QStyleOptionViewItem, index: QModelIndex | QPersistentModelIndex) -> QSize:  # noqa: N802
        """Keep the row tall enough for the checkbox."""
        hint = super().sizeHint(option, index)
        hint.setHeight(max(hint.height(), CHECKBOX_INDICATOR_PX + SPACE_S))
        widget = option.widget
        if widget is not None:
            width = widget.viewport().width()
            if width > 0:
                hint.setWidth(width)
        return hint


class _FnWorker(QThread):
    """Run a callable off the UI thread."""

    finished_ok = Signal(object)
    failed = Signal(str)

    def __init__(self, fn: Callable[[], Any], parent: QObject | None = None) -> None:
        super().__init__(parent)
        self._fn = fn

    def run(self) -> None:
        try:
            self.finished_ok.emit(self._fn())
        except Exception as exc:
            self.failed.emit(str(exc))


class _FoundReposDialog(QDialog):
    """List every Git repository found under a folder added to config."""

    def __init__(self, result: GitRootAdd, repos: list[FoundGitRepo], parent: QWidget | None = None) -> None:
        """Show `repos` and say which of them stay in the commit window."""
        super().__init__(parent)
        self.setWindowTitle("Found repositories")
        self.setMinimumSize(520, 360)
        prepare_fluent_app_window(self)
        layout = QVBoxLayout(self)
        layout.setContentsMargins(SPACE_XL, SPACE_M, SPACE_XL, SPACE_XL)
        layout.setSpacing(SPACE_M)
        layout.addWidget(FluentText(_found_repos_summary(result, repos), self, role=TextRole.SECONDARY))
        repo_list = FluentListWidget(self, compact=True)
        if repos:
            for repo in repos:
                item = QListWidgetItem(_found_repo_label(repo))
                item.setToolTip(str(repo.path))
                repo_list.addItem(item)
        else:
            repo_list.addItem(QListWidgetItem("No Git repositories found"))
        layout.addWidget(repo_list, 1)
        close = FluentPrimaryButton("Close", self)
        close.clicked.connect(self.accept)
        layout.addWidget(close, 0, Qt.AlignmentFlag.AlignRight)
        install_fluent_app_window(self)


class _SuggestionFilterDelegate(QStyledItemDelegate):
    """Draw suggestion rows, dimming ones that miss the commit-title filter."""

    def paint(
        self,
        painter: QPainter,
        option: QStyleOptionViewItem,
        index: QModelIndex | QPersistentModelIndex,
    ) -> None:
        """Paint the Fluent row, then the subject in primary or muted ink."""
        opt = QStyleOptionViewItem(option)
        self.initStyleOption(opt, index)
        text = opt.text
        opt.text = ""
        widget = opt.widget
        style = widget.style() if widget is not None else None
        if style is None:
            super().paint(painter, option, index)
            return
        style.drawControl(QStyle.ControlElement.CE_ItemViewItem, opt, painter, widget)
        color = palette_for(widget).text_primary
        if index.data(_SUGGESTION_MATCH_ROLE) is False:
            color = palette_for(widget).text_secondary
        rect = style.subElementRect(QStyle.SubElement.SE_ItemViewItemText, opt, widget)
        if not rect.isValid():
            rect = opt.rect.adjusted(8, 0, -8, 0)
        elided = opt.fontMetrics.elidedText(text, Qt.TextElideMode.ElideRight, max(0, rect.width()))
        painter.save()
        painter.setPen(color)
        painter.setFont(opt.font)
        painter.drawText(
            rect,
            int(Qt.AlignmentFlag.AlignVCenter | Qt.AlignmentFlag.AlignLeft),
            elided,
        )
        painter.restore()


def preferred_repo_after_refresh(
    statuses: Sequence[DirtyRepoStatus],
    current: Path | None,
) -> Path | None:
    """Pick which repository to select after the list is rebuilt.

    When the previously selected repository no longer needs a commit or push
    but others still do, jump to the first Needs-commit-or-push entry instead of
    following the cleaned repository into Other.

    """
    attention = [status.path for status in statuses if status.needs_attention]
    if not statuses:
        return None
    if current is None:
        return attention[0] if attention else statuses[0].path
    current_status = next((status for status in statuses if status.path == current), None)
    if current_status is None:
        return attention[0] if attention else statuses[0].path
    if not current_status.needs_attention and attention:
        return attention[0]
    return current


def show_dirty_repos_commit_window(
    repos: Sequence[Path],
    parent: QWidget | None = None,
    *,
    initial_statuses: Sequence[DirtyRepoStatus] | None = None,
    quick_paste_db: str | Path | None = None,
    on_line: Callable[[str], None] | None = None,
) -> DirtyReposCommitWindow:
    """Show or raise the singleton dirty-repos commit window.

    When `initial_statuses` comes from the same scan that produced `repos`,
    the window skips a duplicate Git refresh before the first paint.

    """
    global _active_window  # noqa: PLW0603
    if _active_window is not None:
        try:
            if _active_window.isVisible():
                _active_window.replace_repos(
                    repos,
                    initial_statuses=initial_statuses,
                    on_line=on_line,
                )
                _active_window.raise_()
                _active_window.activateWindow()
                return _active_window
        except RuntimeError:
            _active_window = None
    window = DirtyReposCommitWindow(
        repos,
        parent,
        initial_statuses=initial_statuses,
        quick_paste_db=quick_paste_db,
        on_line=on_line,
    )
    _active_window = window
    window.show()
    window.raise_()
    window.activateWindow()
    return window


def stop_active_git_commit_window() -> None:
    """Join Git commit window workers and close the singleton (tray Exit / quit)."""
    window = _active_window
    if window is None:
        return
    window.stop_background_workers()
    window.close()


def _empty_hint(parent: QWidget, text: str) -> FluentText:
    """Return a centered secondary label for an empty pane."""
    label = FluentText(text, parent, role=TextRole.SECONDARY, word_wrap=True)
    label.setAlignment(Qt.AlignmentFlag.AlignHCenter | Qt.AlignmentFlag.AlignVCenter)
    label.setContentsMargins(SPACE_M, SPACE_M, SPACE_M, SPACE_M)
    return label


def _empty_stack(content: QWidget, empty_text: str, parent: QWidget) -> tuple[QStackedWidget, FluentText]:
    """Wrap `content` with a stack that can show a centered empty hint."""
    stack = QStackedWidget(parent)
    empty = _empty_hint(stack, empty_text)
    stack.addWidget(content)
    stack.addWidget(empty)
    stack.setCurrentWidget(empty)
    return stack, empty


def _file_check_rect(item_rect: QRect) -> QRect:
    """Return the checkbox rect, inset past the selection pill."""
    return QRect(
        item_rect.x() + SPACE_M,
        item_rect.y() + max(0, (item_rect.height() - CHECKBOX_INDICATOR_PX) // 2),
        CHECKBOX_INDICATOR_PX,
        CHECKBOX_INDICATOR_PX,
    )


def _file_copy_hit_rect(item_rect: QRect) -> QRect:
    """Return the padded hit/hover plate around the copy-path icon."""
    icon = _file_copy_rect(item_rect)
    pad = SPACE_XS
    return QRect(
        icon.x() - pad,
        item_rect.y() + max(0, (item_rect.height() - ICON_SIZE - 2 * pad) // 2),
        ICON_SIZE + 2 * pad,
        ICON_SIZE + 2 * pad,
    )


def _file_copy_rect(item_rect: QRect) -> QRect:
    """Return the copy-path icon rect on the trailing edge of the row."""
    return QRect(
        item_rect.right() - SPACE_M - ICON_SIZE,
        item_rect.y() + max(0, (item_rect.height() - ICON_SIZE) // 2),
        ICON_SIZE,
        ICON_SIZE,
    )


def _file_status_glyph(status: str) -> tuple[str, str, str]:
    """Return a Lucide name, palette role, and caption for a porcelain status.

    New and added paths use `square-plus`. Modified paths use `square-letter-m`.
    Deleted paths use `square-minus`.

    """
    code = _porcelain_code(status)
    if code in {"?", "A"}:
        caption = "Untracked" if code == "?" else "Added"
        return "square-plus", "success", caption
    if code == "D":
        return "square-minus", "critical", "Deleted"
    return "square-letter-m", "caution", "Modified"


def _found_repo_label(repo: FoundGitRepo) -> str:
    """Return one row for the found-repositories dialog."""
    status = repo.status
    if status is None:
        return f"{repo.path.name} - clean"
    parts: list[str] = []
    if status.changed_count:
        parts.append(f"{status.changed_count} uncommitted")
    if status.unpushed:
        parts.append(f"{status.unpushed} unpushed")
    detail = ", ".join(parts) if parts else "needs attention"
    return f"{repo.path.name} - {detail}"


def _found_repos_summary(result: GitRootAdd, repos: list[FoundGitRepo]) -> str:
    """Explain what was saved and how many repositories stay in the commit window."""
    attention = sum(1 for repo in repos if repo.needs_attention)
    lead = f"Added {result.path} to config.json." if result.added else f"{result.path} is already in config.json."
    if not repos:
        return f"{lead} No Git repositories found."
    noun = "repository" if len(repos) == 1 else "repositories"
    return f"{lead} Found {len(repos)} {noun}. {attention} need a commit or push and stay in this window."


def _porcelain_code(status: str) -> str:
    """Return the work-tree porcelain code, or the index code when the work tree is clean."""
    text = status.ljust(2)
    work = text[1]
    if work not in {" ", "?"}:
        return work
    index = text[0]
    return index if index != " " else work


def _status_palette_color(palette: FluentPalette, role: str) -> QColor:
    """Return `success`, `critical`, or `caution` from `palette`."""
    if role == "success":
        return palette.success
    if role == "critical":
        return palette.critical
    return palette.caution


def _toggle_check_state(model: QAbstractItemModel, index: QModelIndex | QPersistentModelIndex) -> None:
    """Flip `CheckStateRole` on `index`."""
    current = index.data(Qt.ItemDataRole.CheckStateRole)
    # QListWidget stores CheckStateRole as int 0/2; the enum does not compare equal to that int.
    if isinstance(current, Qt.CheckState):
        checked = current == Qt.CheckState.Checked
    elif isinstance(current, int):
        checked = current == Qt.CheckState.Checked.value
    else:
        checked = False
    nxt = Qt.CheckState.Unchecked if checked else Qt.CheckState.Checked
    model.setData(index, nxt, Qt.ItemDataRole.CheckStateRole)
