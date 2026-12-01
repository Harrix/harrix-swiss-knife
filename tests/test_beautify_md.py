"""Tests for Markdown beautify helpers."""

from __future__ import annotations

from pathlib import Path
from typing import TYPE_CHECKING, Any, cast
from unittest.mock import MagicMock

from harrix_swiss_knife.actions.common.python_project import (
    is_python_project,
    reject_python_project_for_md_beautify,
)
from harrix_swiss_knife.actions.markdown.beautify_md import OnBeautifyMd
from harrix_swiss_knife.actions.markdown.beautify_md_and_regenerate_g_md import OnBeautifyMdAndRegenerateGMd
from harrix_swiss_knife.actions.markdown.regenerate_g_md import OnRegenerateGMd

if TYPE_CHECKING:
    import pytest


def test_beautify_common_default_does_not_delete_g_md(tmp_path: Path) -> None:
    """Callers like ruff-sort-docs must keep freshly generated *.g.md docs."""
    dump = tmp_path / "module.g.md"
    dump.write_text("# Docs\n", encoding="utf-8")
    action = MagicMock()
    action.config = {"paths_notes_for_summaries": []}
    action.prose_wrap = "preserve"
    action.print_width = 80
    action.apply_prose_fixes = False
    action.format_code_blocks = False

    OnBeautifyMd.beautify_markdown_common(
        action,
        str(tmp_path),
        is_include_summaries_and_combine=False,
    )

    assert dump.exists()


def test_beautify_md_noninteractive_uses_beautify_md_only(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """CLI without folder_path processes `paths_notes_beautify_md_only`."""
    content_a = tmp_path / "a"
    content_b = tmp_path / "b"
    content_a.mkdir()
    content_b.mkdir()
    action = OnBeautifyMd()
    cast("Any", action)._cached_config = {
        "paths_notes": [str(tmp_path / "notes")],
        "paths_notes_beautify_md_only": [str(content_a), str(content_b)],
        "paths_notes_for_summaries": [],
    }
    calls: list[str] = []

    def fake_beautify(
        owner: object,
        folder: str,
        *,
        is_include_summaries_and_combine: bool = False,
        delete_generated_g_md: bool = False,
    ) -> None:
        del owner, is_include_summaries_and_combine, delete_generated_g_md
        calls.append(folder)

    monkeypatch.setattr(OnBeautifyMd, "beautify_markdown_common", fake_beautify)
    action.execute(noninteractive=True)
    assert [Path(path).resolve() for path in calls] == [content_a.resolve(), content_b.resolve()]


def test_beautify_md_prompts_beautify_only_checkbox(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Interactive Beautify MD uses a checkbox list of beautify-only folders."""
    content_a = tmp_path / "a"
    content_b = tmp_path / "b"
    content_a.mkdir()
    content_b.mkdir()
    labels = [str(content_a.resolve()), str(content_b.resolve())]
    action = OnBeautifyMd()
    cast("Any", action)._cached_config = {
        "paths_notes": [str(tmp_path / "notes")],
        "paths_notes_beautify_md_only": [str(content_a), str(content_b)],
        "path_notes": str(tmp_path / "notes"),
        "paths_notes_for_summaries": [],
    }
    action.dialogs = MagicMock()
    action.dialogs.get_checkbox_selection.return_value = list(labels)
    calls: list[str] = []

    def fake_beautify(
        owner: object,
        folder: str,
        *,
        is_include_summaries_and_combine: bool = False,
        delete_generated_g_md: bool = False,
    ) -> None:
        del owner, is_include_summaries_and_combine, delete_generated_g_md
        calls.append(folder)

    monkeypatch.setattr(OnBeautifyMd, "beautify_markdown_common", fake_beautify)
    monkeypatch.setattr(action, "start_thread", lambda work, _after, _title: work())

    action.execute()

    action.dialogs.get_checkbox_selection.assert_called_once()
    call = action.dialogs.get_checkbox_selection.call_args
    assert call.args[2] == labels
    assert call.kwargs.get("default_selected") == labels
    assert [Path(path).resolve() for path in calls] == [content_a.resolve(), content_b.resolve()]


def test_beautify_regenerate_cancels_when_only_python_projects(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Only Python projects left → incomplete run (no checklist green tint)."""
    py_project = tmp_path / "lib"
    py_project.mkdir()
    (py_project / "pyproject.toml").write_text("[project]\nname = 'x'\n", encoding="utf-8")
    action = OnBeautifyMdAndRegenerateGMd()
    cast("Any", action)._cached_config = {
        "paths_notes": [str(py_project)],
        "paths_notes_for_summaries": [],
    }
    recorded: list[str] = []

    def _record(class_name: str, *, via_cli: bool) -> None:
        del via_cli
        recorded.append(class_name)

    monkeypatch.setattr(
        "harrix_swiss_knife.actions.common.base.record_action_usage",
        _record,
    )
    action(folder_paths=[py_project], noninteractive=True)
    assert action.run_completed is False
    assert recorded == []
    assert any("No note folders to beautify" in line for line in action.result_lines)


def test_beautify_regenerate_excludes_beautify_md_only(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Folders in `paths_notes_beautify_md_only` are omitted from regenerate."""
    notes = tmp_path / "notes"
    content = tmp_path / "content"
    notes.mkdir()
    content.mkdir()
    action = OnBeautifyMdAndRegenerateGMd()
    cast("Any", action)._cached_config = {
        "paths_notes": [str(notes), str(content)],
        "paths_notes_beautify_md_only": [str(content)],
        "paths_notes_for_summaries": [],
    }
    calls: list[str] = []

    def fake_beautify(
        owner: object,
        folder: str,
        *,
        is_include_summaries_and_combine: bool = False,
        delete_generated_g_md: bool = False,
    ) -> None:
        del owner, is_include_summaries_and_combine, delete_generated_g_md
        calls.append(folder)

    monkeypatch.setattr(OnBeautifyMd, "beautify_markdown_common", staticmethod(fake_beautify))
    action.execute(noninteractive=True)
    assert [Path(path).resolve() for path in calls] == [notes.resolve()]


def test_beautify_regenerate_noninteractive_uses_all_paths_notes(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """CLI without folder_path processes every existing regenerate-eligible directory."""
    folder_a = tmp_path / "notes-a"
    folder_b = tmp_path / "notes-b"
    folder_a.mkdir()
    folder_b.mkdir()
    action = OnBeautifyMdAndRegenerateGMd()
    cast("Any", action)._cached_config = {
        "paths_notes": [str(folder_a), str(folder_b)],
        "paths_notes_beautify_md_only": [],
        "paths_notes_for_summaries": [],
    }
    calls: list[str] = []

    def fake_beautify(owner: object, folder: str, *, is_include_summaries_and_combine: bool) -> None:
        del owner, is_include_summaries_and_combine
        calls.append(folder)

    monkeypatch.setattr(OnBeautifyMd, "beautify_markdown_common", staticmethod(fake_beautify))
    action.execute(noninteractive=True)
    assert [Path(path).resolve() for path in calls] == [folder_a.resolve(), folder_b.resolve()]


def test_beautify_regenerate_omits_python_and_missing_from_checkbox(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Python projects and missing paths are not offered in the checkbox list."""
    notes = tmp_path / "notes"
    notes.mkdir()
    py_project = tmp_path / "lib"
    py_project.mkdir()
    (py_project / "pyproject.toml").write_text("[project]\nname = 'x'\n", encoding="utf-8")
    missing = tmp_path / "gone"
    action = OnBeautifyMdAndRegenerateGMd()
    cast("Any", action)._cached_config = {
        "paths_notes": [str(notes), str(py_project), str(missing)],
        "paths_notes_beautify_md_only": [],
        "paths_notes_for_summaries": [],
        "path_notes": str(notes),
    }
    action.dialogs = MagicMock()
    action.dialogs.get_checkbox_selection.return_value = [str(notes.resolve())]
    monkeypatch.setattr(OnBeautifyMd, "beautify_markdown_common", staticmethod(lambda *_a, **_k: None))
    monkeypatch.setattr(action, "start_thread", lambda work, _after, _title: work())

    action.execute()

    labels = action.dialogs.get_checkbox_selection.call_args.args[2]
    assert labels == [str(notes.resolve())]
    assert action.run_completed is True
    assert not any("Skip" in line for line in action.result_lines)


def test_beautify_regenerate_prompts_paths_notes_all_checked_by_default(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Interactive run opens a checkbox list of regenerate folders with every folder selected."""
    folder_a = tmp_path / "a"
    folder_b = tmp_path / "b"
    folder_a.mkdir()
    folder_b.mkdir()
    labels = [str(folder_a.resolve()), str(folder_b.resolve())]
    action = OnBeautifyMdAndRegenerateGMd()
    cast("Any", action)._cached_config = {
        "paths_notes": [str(folder_a), str(folder_b)],
        "paths_notes_beautify_md_only": [],
        "paths_notes_for_summaries": [],
        "path_notes": str(folder_a),
    }
    action.dialogs = MagicMock()
    action.dialogs.get_checkbox_selection.return_value = list(labels)
    calls: list[str] = []

    def fake_beautify(owner: object, folder: str, *, is_include_summaries_and_combine: bool) -> None:
        del owner, is_include_summaries_and_combine
        calls.append(folder)

    monkeypatch.setattr(OnBeautifyMd, "beautify_markdown_common", staticmethod(fake_beautify))
    monkeypatch.setattr(action, "start_thread", lambda work, _after, _title: work())

    action.execute()

    action.dialogs.get_checkbox_selection.assert_called_once()
    call = action.dialogs.get_checkbox_selection.call_args
    assert call.args[2] == labels
    assert call.kwargs.get("default_selected") == labels
    assert [Path(path).resolve() for path in calls] == [folder_a.resolve(), folder_b.resolve()]


def test_delete_generated_g_md_keeps_include(tmp_path: Path) -> None:
    dump = tmp_path / "_Notes.g.md"
    include = tmp_path / "table.include.g.md"
    note = tmp_path / "note.md"
    dump.write_text("dump\n", encoding="utf-8")
    include.write_text("include\n", encoding="utf-8")
    note.write_text("# Note\n", encoding="utf-8")

    message = OnBeautifyMd._delete_generated_g_md_files(tmp_path)

    assert "deleted" in message.lower()
    assert not dump.exists()
    assert include.exists()
    assert note.exists()


def test_is_python_project_detects_pyproject(tmp_path: Path) -> None:
    assert not is_python_project(tmp_path)
    (tmp_path / "pyproject.toml").write_text("[project]\nname = 'x'\n", encoding="utf-8")
    assert is_python_project(tmp_path)


def test_regenerate_g_md_does_not_change_source_md(tmp_path: Path) -> None:
    """Regenerate rebuilds `.g.md` dumps and leaves source notes unchanged."""
    original = "---\nlang: ru\n---\n\n# Note\n\nHello world.\n"
    note = tmp_path / "note.md"
    note.write_text(original, encoding="utf-8")
    stale = tmp_path / "_stale.g.md"
    stale.write_text("old dump\n", encoding="utf-8")

    action = MagicMock()
    action.config = {"paths_notes_for_summaries": []}
    action.prose_wrap = "preserve"
    action.print_width = 80
    action.apply_prose_fixes = False
    action.format_code_blocks = False

    OnRegenerateGMd.regenerate_g_md_common(action, str(tmp_path))

    assert note.read_text(encoding="utf-8") == original
    assert not stale.exists()
    combined = tmp_path / f"_{tmp_path.name}.g.md"
    assert combined.exists()


def test_reject_python_project_for_md_beautify(tmp_path: Path) -> None:
    (tmp_path / "pyproject.toml").write_text("[project]\nname = 'x'\n", encoding="utf-8")
    action = MagicMock()
    assert reject_python_project_for_md_beautify(action, tmp_path, noninteractive=True) is True
    action.add_line.assert_called_once()
    assert "Python project" in action.add_line.call_args.args[0]
    action.show_result.assert_not_called()
