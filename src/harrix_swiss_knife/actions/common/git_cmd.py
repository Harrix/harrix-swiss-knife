"""Low-level Git subprocess helpers (no `actions.files` imports)."""

from __future__ import annotations

import subprocess
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pathlib import Path

_QUOTED_MIN_LEN = 2


def decode_git_path(path: str) -> str:
    r"""Decode a porcelain path and normalize separators to `/`.

    With default `core.quotepath`, non-ASCII paths arrive C-quoted with octal
    byte escapes (`\320\224...`). Those must be decoded to UTF-8 _before_
    turning remaining backslashes into slashes, or non-ASCII names become
    `/320/224...` and discard/diff miss the real files.

    """
    text = path.strip()
    if len(text) >= _QUOTED_MIN_LEN and text[0] == '"' and text[-1] == '"':
        text = text[1:-1]
    if "\\" in text:
        text = _unescape_git_c_quoted(text)
    return text.replace("\\", "/")


def git_porcelain(repo: Path) -> str:
    """Return `git status --porcelain` output for `repo` (UTF-8 paths)."""
    proc = git_run(repo, "-c", "core.quotepath=false", "status", "--porcelain")
    return proc.stdout if proc.returncode == 0 else ""


def git_run(cwd: Path, *args: str) -> subprocess.CompletedProcess[str]:
    """Run a Git command in `cwd` and return the completed process."""
    return subprocess.run(
        ["git", *args],  # noqa: S607
        cwd=cwd,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        check=False,
    )


def _unescape_git_c_quoted(text: str) -> str:
    r"""Turn Git C-quoted octal/`\n` escapes into a Unicode path string."""
    raw = bytearray()
    i = 0
    length = len(text)
    while i < length:
        char = text[i]
        if char != "\\" or i + 1 >= length:
            raw.extend(char.encode("utf-8"))
            i += 1
            continue
        nxt = text[i + 1]
        if nxt in "01234567":
            end = i + 2
            while end < length and end < i + 4 and text[end] in "01234567":
                end += 1
            raw.append(int(text[i + 1 : end], 8) & 0xFF)
            i = end
            continue
        simple = {"\\": 92, '"': 34, "n": 10, "r": 13, "t": 9, "a": 7, "b": 8, "f": 12, "v": 11}
        if nxt in simple:
            raw.append(simple[nxt])
            i += 2
            continue
        raw.extend(nxt.encode("utf-8"))
        i += 2
    return raw.decode("utf-8", errors="replace")
