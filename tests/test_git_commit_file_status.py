"""Lucide glyphs for porcelain file status in the Git commit window."""

from __future__ import annotations

from typing import TYPE_CHECKING, Any, cast
from unittest.mock import MagicMock

from harrix_swiss_knife.apps.git_commit import window as git_commit_window
from harrix_swiss_knife.apps.git_commit.window import (
    DirtyReposCommitWindow,
    _file_status_glyph,
    stop_active_git_commit_window,
)

if TYPE_CHECKING:
    import pytest


def test_deleted_uses_square_minus() -> None:
    """Deleted paths use `square-minus`."""
    assert _file_status_glyph(" D") == ("square-minus", "critical", "Deleted")
    assert _file_status_glyph("D ") == ("square-minus", "critical", "Deleted")


def test_modified_uses_square_letter_m() -> None:
    """Staged and unstaged edits use `square-letter-m`."""
    assert _file_status_glyph(" M") == ("square-letter-m", "caution", "Modified")
    assert _file_status_glyph("M ") == ("square-letter-m", "caution", "Modified")
    assert _file_status_glyph("MM") == ("square-letter-m", "caution", "Modified")


def test_stop_active_git_commit_window_noop_without_window() -> None:
    """Quit cleanup is safe when the Git commit window was never opened."""
    stop_active_git_commit_window()


def test_sync_busy_chrome_disables_commit_tabs(monkeypatch: pytest.MonkeyPatch) -> None:
    """A Git toast job must block repository, file, and tab interaction."""
    window = DirtyReposCommitWindow.__new__(DirtyReposCommitWindow)
    window._busy = True
    tab = MagicMock()
    window.tabWidget = tab
    monkeypatch.setattr(window, "_ui_alive", lambda: True)
    window._sync_busy_chrome()
    window._busy = False
    window._sync_busy_chrome()
    enabled_calls = [call.args[0] for call in tab.setEnabled.call_args_list]
    assert enabled_calls == [False, True]


def test_ui_alive_false_when_closing(monkeypatch: pytest.MonkeyPatch) -> None:
    """Closing must skip late worker UI updates before Fluent widgets die."""
    window = DirtyReposCommitWindow.__new__(DirtyReposCommitWindow)
    window._closing = True
    cast("Any", window)._repo_list = object()
    monkeypatch.setattr(git_commit_window, "isValid", lambda _obj: True)
    assert window._ui_alive() is False
    window._update_commit_enabled()


def test_untracked_and_added_use_square_plus() -> None:
    """New paths use `square-plus`."""
    assert _file_status_glyph("??") == ("square-plus", "success", "Untracked")
    assert _file_status_glyph("A ") == ("square-plus", "success", "Added")
