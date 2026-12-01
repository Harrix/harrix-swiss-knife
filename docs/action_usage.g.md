---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `action_usage.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `ActionUsageEntry`](#%EF%B8%8F-class-actionusageentry)
- [🔧 Function `list_recent_gui_action_names`](#-function-list_recent_gui_action_names)
- [🔧 Function `load_action_usage`](#-function-load_action_usage)
- [🔧 Function `merge_action_usage_maps`](#-function-merge_action_usage_maps)
- [🔧 Function `record_action_usage`](#-function-record_action_usage)
- [🔧 Function `write_action_usage`](#-function-write_action_usage)

</details>

## 🏛️ Class `ActionUsageEntry`

```python
class ActionUsageEntry(TypedDict)
```

Usage counters for one action class.

<details>
<summary>Code:</summary>

```python
class ActionUsageEntry(TypedDict):

    count: int
    gui: int
    cli: int
    last_used: str
    last_used_gui: str
```

</details>

## 🔧 Function `list_recent_gui_action_names`

```python
def list_recent_gui_action_names(*, limit: int = RECENT_GUI_ACTIONS_LIMIT, path: Path | None = None, excluded: frozenset[str] | None = None) -> list[str]
```

Return class names of the most recently used GUI actions, newest first.

CLI invocations are ignored. Entries without a GUI timestamp are skipped,
except historical GUI-only records that only have `last_used`.
Class names in `excluded` (Exit by default) are omitted before the limit.

<details>
<summary>Code:</summary>

```python
def list_recent_gui_action_names(
    *,
    limit: int = RECENT_GUI_ACTIONS_LIMIT,
    path: Path | None = None,
    excluded: frozenset[str] | None = None,
) -> list[str]:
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
```

</details>

## 🔧 Function `load_action_usage`

```python
def load_action_usage(path: Path | None = None) -> ActionUsageMap
```

Load usage map from JSON; return empty dict if missing or invalid.

<details>
<summary>Code:</summary>

```python
def load_action_usage(path: Path | None = None) -> ActionUsageMap:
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
```

</details>

## 🔧 Function `merge_action_usage_maps`

```python
def merge_action_usage_maps(local: ActionUsageMap, incoming: ActionUsageMap) -> ActionUsageMap
```

Merge two usage maps without double-counting on re-import.

Keeps the higher counters per action and the newer timestamps.

<details>
<summary>Code:</summary>

```python
def merge_action_usage_maps(local: ActionUsageMap, incoming: ActionUsageMap) -> ActionUsageMap:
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
```

</details>

## 🔧 Function `record_action_usage`

```python
def record_action_usage(class_name: str, *, via_cli: bool, path: Path | None = None) -> None
```

Increment counters for `class_name` and persist atomically.

Errors are logged and swallowed so statistics never break actions.

<details>
<summary>Code:</summary>

```python
def record_action_usage(class_name: str, *, via_cli: bool, path: Path | None = None) -> None:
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
```

</details>

## 🔧 Function `write_action_usage`

```python
def write_action_usage(path: Path, data: ActionUsageMap) -> None
```

Persist a usage map atomically (same writer as live recording).

<details>
<summary>Code:</summary>

```python
def write_action_usage(path: Path, data: ActionUsageMap) -> None:
    with _lock:
        _write_atomic(path, data)
```

</details>
