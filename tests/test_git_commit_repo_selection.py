"""Tests for Git commit window repository selection after refresh."""

from __future__ import annotations

from pathlib import Path

from harrix_swiss_knife.actions.common.git_dirty_ops import DirtyRepoStatus
from harrix_swiss_knife.apps.git_commit.window import preferred_repo_after_refresh, statuses_needing_push


def test_preferred_repo_defaults_to_first_attention_without_current() -> None:
    remaining = Path("/repos/hsk")
    statuses = [
        DirtyRepoStatus(path=remaining, files=(), unpushed=1, access_kind="public"),
        DirtyRepoStatus(path=Path("/repos/archive"), files=(), unpushed=0, access_kind="local"),
    ]
    assert preferred_repo_after_refresh(statuses, None) == remaining


def test_preferred_repo_jumps_to_first_attention_when_current_moves_to_other() -> None:
    cleaned = Path("/repos/notes")
    remaining = Path("/repos/hsk")
    other = Path("/repos/archive")
    statuses = [
        DirtyRepoStatus(path=remaining, files=(), unpushed=1, access_kind="public"),
        DirtyRepoStatus(path=cleaned, files=(), unpushed=0, access_kind="public"),
        DirtyRepoStatus(path=other, files=(), unpushed=0, access_kind="local"),
    ]
    assert preferred_repo_after_refresh(statuses, cleaned) == remaining


def test_preferred_repo_keeps_current_when_attention_list_is_empty() -> None:
    cleaned = Path("/repos/notes")
    statuses = [
        DirtyRepoStatus(path=cleaned, files=(), unpushed=0, access_kind="public"),
        DirtyRepoStatus(path=Path("/repos/archive"), files=(), unpushed=0, access_kind="local"),
    ]
    assert preferred_repo_after_refresh(statuses, cleaned) == cleaned


def test_preferred_repo_keeps_current_when_still_needs_attention() -> None:
    current = Path("/repos/notes")
    next_repo = Path("/repos/hsk")
    statuses = [
        DirtyRepoStatus(path=current, files=(), unpushed=1, access_kind="public"),
        DirtyRepoStatus(path=next_repo, files=(), unpushed=2, access_kind="public"),
    ]
    assert preferred_repo_after_refresh(statuses, current) == current


def test_statuses_needing_push_skips_local_and_clean() -> None:
    public = Path("/repos/hsk")
    private = Path("/repos/notes")
    statuses = [
        DirtyRepoStatus(path=public, files=(), unpushed=2, access_kind="public"),
        DirtyRepoStatus(path=private, files=(), unpushed=1, access_kind="private"),
        DirtyRepoStatus(path=Path("/repos/clean"), files=(), unpushed=0, access_kind="public"),
        DirtyRepoStatus(path=Path("/repos/local"), files=(), unpushed=0, access_kind="local"),
    ]
    assert [status.path for status in statuses_needing_push(statuses)] == [public, private]
