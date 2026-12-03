"""Tests for persisting the Android build Release checkbox."""

from __future__ import annotations

from typing import TYPE_CHECKING

from harrix_swiss_knife.actions.android.android_build import OnAndroidBuild

if TYPE_CHECKING:
    from pathlib import Path

    import pytest


def test_config_variant_is_release(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    config_path = tmp_path / "config.json"
    config_path.write_text('{\n  "android_build_variant": "debug"\n}\n', encoding="utf-8")
    action = OnAndroidBuild()
    monkeypatch.setattr(action, "config_path", str(config_path))

    assert action._config_variant_is_release() is False

    action._persist_build_variant("release", quiet=True)

    assert action._config_variant_is_release() is True


def test_on_release_checkbox_toggled_persists_quietly(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    config_path = tmp_path / "config.json"
    config_path.write_text('{\n  "android_build_variant": "release"\n}\n', encoding="utf-8")
    action = OnAndroidBuild()
    monkeypatch.setattr(action, "config_path", str(config_path))
    lines: list[str] = []
    monkeypatch.setattr(action, "add_line", lines.append)

    action._on_release_checkbox_toggled(False)  # noqa: FBT003

    assert action.config["android_build_variant"] == "debug"
    assert '"android_build_variant": "debug"' in config_path.read_text(encoding="utf-8")
    assert lines == []


def test_persist_build_variant_skips_unchanged(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    config_path = tmp_path / "config.json"
    original = '{\n  "android_build_variant": "release"\n}\n'
    config_path.write_text(original, encoding="utf-8")
    action = OnAndroidBuild()
    monkeypatch.setattr(action, "config_path", str(config_path))
    saved: list[tuple[str, object]] = []
    monkeypatch.setattr(action, "_save_config_value", lambda key, value: saved.append((key, value)))

    action._persist_build_variant("release")

    assert saved == []
    assert config_path.read_text(encoding="utf-8") == original


def test_persist_build_variant_writes_config(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    config_path = tmp_path / "config.json"
    config_path.write_text('{\n  "android_build_variant": "release"\n}\n', encoding="utf-8")
    action = OnAndroidBuild()
    monkeypatch.setattr(action, "config_path", str(config_path))
    lines: list[str] = []
    monkeypatch.setattr(action, "add_line", lines.append)

    action._persist_build_variant("debug")

    assert action.config["android_build_variant"] == "debug"
    assert '"android_build_variant": "debug"' in config_path.read_text(encoding="utf-8")
    assert any("android_build_variant" in line for line in lines)
