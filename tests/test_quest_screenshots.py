"""Tests for Oculus Quest screenshot backup helpers."""

from __future__ import annotations

from pathlib import Path
from unittest.mock import MagicMock, patch

from harrix_swiss_knife.actions.android.quest_screenshots import (
    backup_quest_screenshots,
    is_quest_screenshot_name,
    list_quest_screenshot_names,
)
from harrix_swiss_knife.backup_paths import oculus_screenshots_backup_root


def test_backup_quest_screenshots_skips_existing(tmp_path: Path) -> None:
    dest = tmp_path / "Screenshots"
    dest.mkdir()
    (dest / "keep.jpg").write_bytes(b"old")
    list_process = MagicMock(returncode=0, stdout="keep.jpg\nnew.jpg\n", stderr="")
    pull_process = MagicMock(returncode=0, stdout="", stderr="")

    def fake_pull(_adb: Path, _serial: str, _remote: str, local: Path) -> MagicMock:
        local.write_bytes(b"new")
        return pull_process

    with (
        patch("harrix_swiss_knife.actions.android.quest_screenshots._run_adb", return_value=list_process),
        patch("harrix_swiss_knife.actions.android.quest_screenshots.adb_pull", side_effect=fake_pull),
    ):
        result = backup_quest_screenshots(Path("adb"), "serial", dest)

    assert result.ok
    assert result.copied == 1
    assert result.skipped == 1
    assert result.failed == 0
    assert (dest / "new.jpg").read_bytes() == b"new"
    assert (dest / "keep.jpg").read_bytes() == b"old"


def test_is_quest_screenshot_name() -> None:
    assert is_quest_screenshot_name("com.beatgames.beatsaber-20201225-015048.jpg")
    assert is_quest_screenshot_name("photo.PNG")
    assert not is_quest_screenshot_name("notes.txt")
    assert not is_quest_screenshot_name(".")
    assert not is_quest_screenshot_name("")


def test_list_quest_screenshot_names_filters_images() -> None:
    process = MagicMock()
    process.returncode = 0
    process.stdout = "a.jpg\nreadme.txt\nb.PNG\n.\n"
    process.stderr = ""
    with patch("harrix_swiss_knife.actions.android.quest_screenshots._run_adb", return_value=process):
        names = list_quest_screenshot_names(Path("adb"), "serial")
    assert names == ["a.jpg", "b.PNG"]


def test_oculus_screenshots_backup_root(tmp_path: Path) -> None:
    config_path = tmp_path / "config.json"
    config_path.write_text("{}", encoding="utf-8")
    root = oculus_screenshots_backup_root(
        {"path_backups": str(tmp_path / "Backups")},
        config_path=str(config_path),
    )
    assert root == tmp_path / "Backups" / "Oculus" / "Screenshots"
    assert root.is_dir()
