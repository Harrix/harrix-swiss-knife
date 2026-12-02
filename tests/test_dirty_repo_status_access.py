"""Tests for DirtyRepoStatus remote fields used by the Git commit UI."""

from __future__ import annotations

from pathlib import Path

from harrix_swiss_knife.actions.common.git_dirty_ops import DirtyRepoStatus


def test_dirty_repo_status_as_access_defaults_to_local() -> None:
    status = DirtyRepoStatus(path=Path("/repos/local"), files=())
    access = status.as_access()
    assert access.kind == "local"
    assert access.remote_url == ""
    assert access.github_slug == ""


def test_dirty_repo_status_as_access_uses_cached_fields() -> None:
    status = DirtyRepoStatus(
        path=Path("/repos/notes"),
        files=(),
        unpushed=1,
        access_kind="public",
        remote_url="https://github.com/harrix/notes.git",
        github_slug="harrix/notes",
    )
    access = status.as_access()
    assert access.kind == "public"
    assert access.remote_url == "https://github.com/harrix/notes.git"
    assert access.github_slug == "harrix/notes"
