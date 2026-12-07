"""Convert MP4 videos to GIF next to the source file."""

from __future__ import annotations

import subprocess
from dataclasses import dataclass
from pathlib import Path  # noqa: TC003

from harrix_swiss_knife.actions.common.avif_convert import default_output_path
from harrix_swiss_knife.actions.common.subprocess_run import hidden_subprocess_kwargs
from harrix_swiss_knife.apps.common.audio_compress import (
    FfmpegNotFoundError,
    ffmpeg_exe_path,
    is_ffmpeg_available,
)
from harrix_swiss_knife.paths import get_project_root

_CONVERT_TIMEOUT = 600.0
# Same single-pass palette graph as screen-record GIF export.
_GIF_VF = (
    "fps=12,scale=trunc(iw/2)*2:trunc(ih/2)*2:flags=lanczos,split[s0][s1];"
    "[s0]palettegen=stats_mode=diff[p];[s1][p]paletteuse=dither=bayer:bayer_scale=5"
)


@dataclass(frozen=True, slots=True)
class Mp4ConvertResult:
    """Outcome of writing a GIF next to the MP4 source."""

    source: Path
    output: Path


def convert_mp4_to_gif(source: Path, *, project_root: Path | None = None) -> Mp4ConvertResult:
    """Encode `source` MP4 as a GIF beside it via ffmpeg.

    Existing outputs are not overwritten; a numeric suffix is added instead.

    Raises:

    - `ValueError`: When `source` is not an `.mp4` file.
    - `FfmpegNotFoundError`: When `ffmpeg.exe` is missing from the project root.
    - `RuntimeError`: When ffmpeg fails or produces an empty file.
    - `OSError`: When the source path is invalid.

    """
    if source.suffix.casefold() != ".mp4":
        msg = f"Expected an MP4 file, got {source.name}"
        raise ValueError(msg)
    if not source.is_file():
        msg = f"Source not found: {source}"
        raise OSError(msg)

    root = project_root if project_root is not None else get_project_root()
    if not is_ffmpeg_available(root):
        msg = f"ffmpeg.exe not found in {root}"
        raise FfmpegNotFoundError(msg)

    output = default_output_path(source, ".gif")
    ffmpeg = ffmpeg_exe_path(root)
    args = [
        str(ffmpeg),
        "-hide_banner",
        "-y",
        "-i",
        str(source.resolve()),
        "-an",
        "-vf",
        _GIF_VF,
        str(output.resolve()),
    ]
    try:
        completed = subprocess.run(
            args,
            check=False,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=_CONVERT_TIMEOUT,
            **hidden_subprocess_kwargs(),
        )
    except subprocess.TimeoutExpired as exc:
        msg = f"ffmpeg timed out converting {source.name}"
        raise RuntimeError(msg) from exc

    if completed.returncode != 0 or not output.is_file() or output.stat().st_size <= 0:
        detail = (completed.stderr or completed.stdout or "").strip()
        msg = detail[-2000:] or f"ffmpeg failed converting {source.name} ({completed.returncode})"
        raise RuntimeError(msg)
    return Mp4ConvertResult(source=source, output=output)
