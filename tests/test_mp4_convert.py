"""Tests for MP4 to GIF conversion helpers and actions."""

from __future__ import annotations

import subprocess
from pathlib import Path

import pytest

from harrix_swiss_knife.actions.common.mp4_convert import convert_mp4_to_gif
from harrix_swiss_knife.actions.images.convert_mp4 import OnConvertMp4ToGif
from harrix_swiss_knife.apps.common.audio_compress import ffmpeg_exe_path, is_ffmpeg_available
from harrix_swiss_knife.paths import get_project_root


def test_convert_mp4_to_gif_action_metadata() -> None:
    action = OnConvertMp4ToGif()
    assert action.title == "Convert MP4 to GIF…"
    assert action.icon == "🎥"
    assert action.quick_launcher is False


def test_convert_mp4_to_gif_rejects_non_mp4(tmp_path: Path) -> None:
    source = tmp_path / "clip.avi"
    source.write_bytes(b"x")
    with pytest.raises(ValueError, match="Expected an MP4"):
        convert_mp4_to_gif(source, project_root=tmp_path)


@pytest.mark.skipif(not is_ffmpeg_available(get_project_root()), reason="ffmpeg.exe missing")
def test_convert_mp4_to_gif_writes_beside_source(tmp_path: Path) -> None:
    root = get_project_root()
    source = tmp_path / "clip.mp4"
    ffmpeg = ffmpeg_exe_path(root)
    completed = subprocess.run(
        [
            str(ffmpeg),
            "-hide_banner",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "color=c=blue:s=64x48:d=0.5",
            "-pix_fmt",
            "yuv420p",
            str(source),
        ],
        check=False,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    assert completed.returncode == 0, completed.stderr
    assert source.is_file()

    result = convert_mp4_to_gif(source, project_root=root)
    assert result.output == tmp_path / "clip.gif"
    assert result.output.is_file()
    assert result.output.stat().st_size > 0
