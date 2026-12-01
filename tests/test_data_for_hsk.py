"""Tests for `data-for-hsk` folder setup and config path wiring."""

from __future__ import annotations

import json
import shutil
from pathlib import Path

import pytest
from PySide6.QtWidgets import QApplication

from harrix_swiss_knife.apps.common.db_git import ensure_folder_git_repo
from harrix_swiss_knife.data_for_hsk import (
    apply_data_for_hsk_to_config,
    create_data_for_hsk,
    ensure_missing_tracker_databases,
    needs_data_for_hsk_setup,
    persist_config_updates,
    relocate_sqlite_paths,
    suggest_data_for_hsk_root,
)
from harrix_swiss_knife.data_for_hsk_config import (
    DEFAULT_DATA_FOR_HSK_NOTES_FOLDERS,
    build_config_updates,
    is_path_parent_creatable,
)


@pytest.fixture
def qapp() -> QApplication:
    """Ensure a QApplication exists for Qt SQL drivers."""
    app = QApplication.instance()
    if app is None:
        return QApplication([])
    if not isinstance(app, QApplication):
        msg = "QApplication.instance() returned a non-QApplication object."
        raise TypeError(msg)
    return app


def test_apply_data_for_hsk_to_config_writes_config(tmp_path: Path, qapp: QApplication) -> None:  # noqa: ARG001
    config_path = tmp_path / "config.json"
    data_root = tmp_path / "data-for-hsk"
    apply_data_for_hsk_to_config(data_root, config_path=config_path, init_git=False)
    data = json.loads(config_path.read_text(encoding="utf-8"))
    assert data["data_for_hsk_setup_done"] is True
    assert Path(data["sqlite_food"]).name == "food.db"


def test_build_config_updates_maps_notes_and_databases(tmp_path: Path) -> None:
    data_root = tmp_path / "data-for-hsk"
    updates = build_config_updates(data_root, DEFAULT_DATA_FOR_HSK_NOTES_FOLDERS)
    assert updates["data_for_hsk_root"] == data_root.resolve().as_posix()
    assert updates["sqlite_finance"].endswith("/databases/finance.db")
    assert updates["path_notes"] == (data_root / "Notes" / "Notes").resolve().as_posix()
    assert updates["path_diary"] == (data_root / "Notes" / "Notes-Diaries").resolve().as_posix()
    assert updates["path_habit_comments"] == (data_root / "Notes" / "Notes-Habits").resolve().as_posix()
    assert updates["path_cases"] == (data_root / "Notes" / "Notes-External").resolve().as_posix()
    assert len(updates["paths_notes"]) == len(DEFAULT_DATA_FOR_HSK_NOTES_FOLDERS)
    assert updates["paths_notes_beautify_md_only"] == []
    assert updates["paths_git"][-1] == (data_root / "databases").resolve().as_posix()


def test_create_data_for_hsk_creates_structure(tmp_path: Path, qapp: QApplication) -> None:  # noqa: ARG001
    data_root = tmp_path / "parent" / "data-for-hsk"
    result = create_data_for_hsk(data_root, init_databases=True, init_git=False)
    assert result.data_root.is_dir()
    assert result.databases_dir.is_dir()
    assert result.notes_dir.is_dir()
    for name in DEFAULT_DATA_FOR_HSK_NOTES_FOLDERS:
        assert (result.notes_dir / name).is_dir()
    for db_name in ("finance.db", "fitness.db", "habits.db", "food.db", "snippets.db"):
        assert (result.databases_dir / db_name).is_file()


@pytest.mark.skipif(shutil.which("git") is None, reason="git is not on PATH")
def test_ensure_folder_git_repo_creates_gitkeep_commit(tmp_path: Path) -> None:
    folder = tmp_path / "Notes-Lists"
    assert ensure_folder_git_repo(folder) is True
    assert (folder / ".git").is_dir()
    assert (folder / ".gitkeep").is_file()


def test_ensure_missing_tracker_databases_creates_only_absent_files(
    tmp_path: Path,
    qapp: QApplication,  # noqa: ARG001
) -> None:
    data_root = tmp_path / "data-for-hsk"
    result = create_data_for_hsk(data_root, init_databases=True, init_git=False)
    snippets = result.databases_dir / "snippets.db"
    snippets.unlink()
    created = ensure_missing_tracker_databases(result.config_updates)
    assert created == ("snippets.db",)
    assert snippets.is_file()
    assert needs_data_for_hsk_setup(result.config_updates) is False


def test_ensure_missing_tracker_databases_skips_unreachable_parent(
    tmp_path: Path,
    qapp: QApplication,  # noqa: ARG001
) -> None:
    blocker = tmp_path / "not-a-dir"
    blocker.write_text("x", encoding="utf-8")
    config = {"sqlite_snippets": (blocker / "db" / "snippets.db").as_posix()}
    assert ensure_missing_tracker_databases(config) == ()
    assert not (blocker / "db" / "snippets.db").exists()


def test_is_path_parent_creatable_false_when_ancestor_is_file(tmp_path: Path) -> None:
    blocker = tmp_path / "file.txt"
    blocker.write_text("x", encoding="utf-8")
    assert is_path_parent_creatable(blocker / "nested" / "snippets.db") is False
    assert is_path_parent_creatable(tmp_path / "new-folder" / "snippets.db") is True


def test_needs_data_for_hsk_setup_false_when_complete(tmp_path: Path, qapp: QApplication) -> None:  # noqa: ARG001
    data_root = tmp_path / "data-for-hsk"
    result = create_data_for_hsk(data_root, init_databases=True, init_git=False)
    config = dict(result.config_updates)
    assert needs_data_for_hsk_setup(config) is False


def test_needs_data_for_hsk_setup_when_databases_missing(tmp_path: Path) -> None:
    data_root = tmp_path / "data-for-hsk"
    updates = build_config_updates(data_root, DEFAULT_DATA_FOR_HSK_NOTES_FOLDERS)
    config = {k: v for k, v in updates.items() if k != "data_for_hsk_setup_done"}
    assert needs_data_for_hsk_setup(config) is True


def test_persist_config_updates_keeps_snippet_references(tmp_path: Path) -> None:
    config_path = tmp_path / "config.json"
    config_path.write_text(
        '{\n  "bothub_api_key": "snippet:api-keys/bothub-api-key.txt",\n  "sqlite_food": "old.db"\n}\n',
        encoding="utf-8",
    )
    persist_config_updates({"sqlite_snippets": (tmp_path / "snippets.db").as_posix()}, config_path)
    data = json.loads(config_path.read_text(encoding="utf-8"))
    assert data["bothub_api_key"] == "snippet:api-keys/bothub-api-key.txt"
    assert data["sqlite_snippets"].endswith("snippets.db")


def test_relocate_sqlite_paths_moves_missing_db_next_to_existing(tmp_path: Path) -> None:
    databases = tmp_path / "data-for-hsk" / "databases"
    databases.mkdir(parents=True)
    (databases / "finance.db").write_bytes(b"x")
    missing = tmp_path / "other-machine" / "snippets.db"
    config = {
        "data_for_hsk_root": (tmp_path / "data-for-hsk").as_posix(),
        "sqlite_finance": (databases / "finance.db").as_posix(),
        "sqlite_snippets": missing.as_posix(),
    }
    updates = relocate_sqlite_paths(config)
    assert updates["sqlite_snippets"] == (databases / "snippets.db").as_posix()
    assert config["sqlite_snippets"] == (databases / "snippets.db").as_posix()
    assert config["sqlite_finance"] == (databases / "finance.db").as_posix()


def test_relocate_sqlite_paths_places_new_key_next_to_existing(tmp_path: Path) -> None:
    databases = tmp_path / "databases"
    databases.mkdir()
    (databases / "food.db").write_bytes(b"x")
    local = {"sqlite_food": (databases / "food.db").as_posix()}
    config = {
        "sqlite_food": (databases / "food.db").as_posix(),
        "sqlite_snippets": (tmp_path / "other-machine" / "snippets.db").as_posix(),
    }
    updates = relocate_sqlite_paths(config, local=local)
    assert updates["sqlite_snippets"] == (databases / "snippets.db").as_posix()


def test_suggest_data_for_hsk_root_uses_path_github(tmp_path: Path) -> None:
    github = tmp_path / "install-root"
    github.mkdir()
    suggested = suggest_data_for_hsk_root({"path_github": github.as_posix()})
    assert suggested == (github / "data-for-hsk").resolve()
