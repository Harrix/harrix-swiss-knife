"""Child-process entry for discarding Git working-tree paths.

Run with::

    Python -m harrix_swiss_knife.actions.common.git_discard_process

JSON on stdin: `{"repo": "<path>", "paths": ["a", "b"]}`.
JSON on stdout: `{"ok": true, "detail": "..."}`.

"""

from __future__ import annotations

import json
import sys
from pathlib import Path


def main(argv: list[str] | None = None) -> int:
    """Read discard request from stdin and print the result as JSON."""
    del argv  # Module entry; payload is always on stdin.
    try:
        raw = sys.stdin.read()
        data = json.loads(raw) if raw.strip() else {}
    except json.JSONDecodeError as exc:
        json.dump({"ok": False, "detail": f"Invalid discard payload: {exc}"}, sys.stdout)
        return 1
    if not isinstance(data, dict):
        json.dump({"ok": False, "detail": "Discard payload must be a JSON object"}, sys.stdout)
        return 1
    repo_raw = data.get("repo")
    paths_raw = data.get("paths")
    if not isinstance(repo_raw, str) or not repo_raw.strip():
        json.dump({"ok": False, "detail": "Missing repo path"}, sys.stdout)
        return 1
    if not isinstance(paths_raw, list):
        json.dump({"ok": False, "detail": "paths must be a list"}, sys.stdout)
        return 1
    paths = [str(path) for path in paths_raw]
    from harrix_swiss_knife.actions.common.git_dirty_ops import (  # noqa: PLC0415
        discard_changed_paths,
    )

    ok, detail = discard_changed_paths(Path(repo_raw), paths)
    json.dump({"ok": ok, "detail": detail}, sys.stdout)
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
