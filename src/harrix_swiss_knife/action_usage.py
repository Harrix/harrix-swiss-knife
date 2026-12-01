"""Persist and load per-action invocation counts (GUI and CLI)."""

from __future__ import annotations

import json
import logging
import os
import tempfile
import threading
import time
from datetime import UTC, datetime
from pathlib import Path
from typing import Any, TypedDict

from harrix_swiss_knife.paths import get_action_usage_path

logger = logging.getLogger(__name__)

_lock = threading.Lock()
_REPLACE_RETRY_DELAYS_S: tuple[float, ...] = (0.05, 0.1, 0.2, 0.4, 0.8)

RECENT_GUI_ACTIONS_LIMIT = 6
RECENT_GUI_EXCLUDED_CLASS_NAMES = frozenset({"OnExit"})


class ActionUsageEntry(TypedDict):
    """Usage counters for one action class."""

    count: int
    gui: int
    cli: int
    last_used: str
    last_used_gui: str


def list_recent_gui_action_names(
    *,
    limit: int = RECENT_GUI_ACTIONS_LIMIT,
    path: Path | None = None,
    excluded: frozenset[str] | None = None,
) -> list[str]:
    """Return class names of the most recently used GUI actions, newest first.

    CLI invocations are ignored. Entries without a GUI timestamp are skipped,
    except historical GUI-only records that only have `last_used`.
    Class names in `excluded` (Exit by default) are omitted before the limit.

    """
    if limit <= 0:
        return []
    skip = RECENT_GUI_EXCLUDED_CLASS_NAMES if excluded is None else excluded
    ranked: list[tuple[datetime, str]] = []
    for class_name, entry in load_action_usage(path).items():
        if class_name in skip:
            continue
        stamp = _effective_last_used_gui(entry)
        if not stamp:
            continue
        ranked.append((_parse_usage_timestamp(stamp), class_name))
    ranked.sort(key=lambda item: (item[0], item[1]), reverse=True)
    return [name for _, name in ranked[:limit]]


def load_action_usage(path: Path | None = None) -> ActionUsageMap:
    """Load usage map from JSON; return empty dict if missing or invalid."""
    usage_path = path if path is not None else get_action_usage_path()
    if not usage_path.is_file():
        return {}
    try:
        raw = json.loads(usage_path.read_text(encoding="utf8"))
    except (OSError, json.JSONDecodeError):
        logger.exception("Failed to load action usage from %s", usage_path)
        return {}
    if not isinstance(raw, dict):
        return {}
    result: ActionUsageMap = {}
    for key, value in raw.items():
        if not isinstance(key, str) or not isinstance(value, dict):
            continue
        entry = _normalize_entry(value)
        if entry is not None:
            result[key] = entry
    return result


def merge_action_usage_maps(local: ActionUsageMap, incoming: ActionUsageMap) -> ActionUsageMap:
    """Merge two usage maps without double-counting on re-import.

    Keeps the higher counters per action and the newer timestamps.

    """
    merged: ActionUsageMap = {
        name: ActionUsageEntry(
            count=entry["count"],
            gui=entry["gui"],
            cli=entry["cli"],
            last_used=entry["last_used"],
            last_used_gui=entry["last_used_gui"],
        )
        for name, entry in local.items()
    }
    for name, other in incoming.items():
        current = merged.get(name)
        if current is None:
            merged[name] = ActionUsageEntry(
                count=other["count"],
                gui=other["gui"],
                cli=other["cli"],
                last_used=other["last_used"],
                last_used_gui=other["last_used_gui"],
            )
            continue
        merged[name] = ActionUsageEntry(
            count=max(current["count"], other["count"]),
            gui=max(current["gui"], other["gui"]),
            cli=max(current["cli"], other["cli"]),
            last_used=_newer_stamp(current["last_used"], other["last_used"]),
            last_used_gui=_newer_stamp(current["last_used_gui"], other["last_used_gui"]),
        )
    return merged


def record_action_usage(class_name: str, *, via_cli: bool, path: Path | None = None) -> None:
    """Increment counters for `class_name` and persist atomically.

    Errors are logged and swallowed so statistics never break actions.

    """
    if not class_name:
        return
    usage_path = path if path is not None else get_action_usage_path()
    try:
        with _lock:
            data = load_action_usage(usage_path)
            entry = data.get(class_name) or ActionUsageEntry(
                count=0,
                gui=0,
                cli=0,
                last_used="",
                last_used_gui="",
            )
            entry["count"] = int(entry["count"]) + 1
            if via_cli:
                entry["cli"] = int(entry["cli"]) + 1
            else:
                entry["gui"] = int(entry["gui"]) + 1
            now = datetime.now(UTC).astimezone().isoformat(timespec="seconds")
            entry["last_used"] = now
            if not via_cli:
                entry["last_used_gui"] = now
            data[class_name] = entry
            _write_atomic(usage_path, data)
    except Exception:
        logger.exception("Failed to record action usage for %s", class_name)


def write_action_usage(path: Path, data: ActionUsageMap) -> None:
    """Persist a usage map atomically (same writer as live recording)."""
    with _lock:
        _write_atomic(path, data)


def _effective_last_used_gui(entry: ActionUsageEntry) -> str:
    """Return the GUI recency stamp, with a fallback for older usage files."""
    if entry["last_used_gui"]:
        return entry["last_used_gui"]
    if entry["gui"] > 0 and entry["cli"] == 0:
        return entry["last_used"]
    return ""


def _newer_stamp(left: str, right: str) -> str:
    """Return the later non-empty ISO stamp."""
    if not left:
        return right
    if not right:
        return left
    return left if _parse_usage_timestamp(left) >= _parse_usage_timestamp(right) else right


def _normalize_entry(value: dict[str, Any]) -> ActionUsageEntry | None:
    """Return a typed entry from a raw dict, or `None` if unusable."""
    try:
        count = int(value.get("count", 0))
        gui = int(value.get("gui", 0))
        cli = int(value.get("cli", 0))
        last_used = value.get("last_used", "")
        if not isinstance(last_used, str):
            last_used = ""
        last_used_gui = value.get("last_used_gui", "")
        if not isinstance(last_used_gui, str):
            last_used_gui = ""
    except (TypeError, ValueError):
        return None
    return ActionUsageEntry(
        count=max(count, 0),
        gui=max(gui, 0),
        cli=max(cli, 0),
        last_used=last_used,
        last_used_gui=last_used_gui,
    )


def _parse_usage_timestamp(value: str) -> datetime:
    """Parse an ISO usage stamp; invalid values sort as oldest."""
    try:
        parsed = datetime.fromisoformat(value)
    except ValueError:
        return datetime.min.replace(tzinfo=UTC)
    if parsed.tzinfo is None:
        return parsed.replace(tzinfo=UTC)
    return parsed


def _replace_or_overwrite(tmp_path: Path, path: Path, payload: str) -> None:
    """Replace `path` with `tmp_path`, retrying Windows lock errors.

    `Path.replace` on Windows raises `[WinError 5] Access is denied` when the
    destination is briefly locked (another instance, indexer). Retry, then
    overwrite in place.

    """
    last_error: OSError | None = None
    for delay in (0.0, *_REPLACE_RETRY_DELAYS_S):
        if delay:
            time.sleep(delay)
        try:
            tmp_path.replace(path)
        except OSError as exc:
            last_error = exc
        else:
            return
    try:
        path.write_text(payload, encoding="utf8")
    except OSError as exc:
        raise last_error or exc from exc
    finally:
        tmp_path.unlink(missing_ok=True)


def _write_atomic(path: Path, data: ActionUsageMap) -> None:
    """Write JSON via a unique sibling temp file then replace."""
    path.parent.mkdir(parents=True, exist_ok=True)
    payload = json.dumps(data, ensure_ascii=False, indent=2) + "\n"
    fd, tmp_name = tempfile.mkstemp(prefix=f"{path.stem}.", suffix=".tmp", dir=path.parent)
    tmp_path = Path(tmp_name)
    try:
        with os.fdopen(fd, "w", encoding="utf8") as handle:
            handle.write(payload)
            handle.flush()
            os.fsync(handle.fileno())
        _replace_or_overwrite(tmp_path, path, payload)
    except Exception:
        tmp_path.unlink(missing_ok=True)
        raise


ActionUsageMap = dict[str, ActionUsageEntry]
