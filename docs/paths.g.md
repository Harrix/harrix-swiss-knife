---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `paths.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `clear_directory_contents`](#-function-clear_directory_contents)
- [🔧 Function `clear_temp_folder`](#-function-clear_temp_folder)
- [🔧 Function `ensure_local_config`](#-function-ensure_local_config)
- [🔧 Function `ensure_temp_config`](#-function-ensure_temp_config)
- [🔧 Function `ensure_temp_config_file`](#-function-ensure_temp_config_file)
- [🔧 Function `get_action_added_at_path`](#-function-get_action_added_at_path)
- [🔧 Function `get_action_output_dir`](#-function-get_action_output_dir)
- [🔧 Function `get_action_usage_path`](#-function-get_action_usage_path)
- [🔧 Function `get_config_path`](#-function-get_config_path)
- [🔧 Function `get_config_path_str`](#-function-get_config_path_str)
- [🔧 Function `get_project_root`](#-function-get_project_root)
- [🔧 Function `get_spellcheck_user_dict_path`](#-function-get_spellcheck_user_dict_path)
- [🔧 Function `get_temp_config_path`](#-function-get_temp_config_path)
- [🔧 Function `get_temp_config_path_str`](#-function-get_temp_config_path_str)
- [🔧 Function `list_recent_action_output_files`](#-function-list_recent_action_output_files)
- [🔧 Function `new_action_output_file_path`](#-function-new_action_output_file_path)
- [🔧 Function `prune_action_output_dir`](#-function-prune_action_output_dir)
- [🔧 Function `resolve_config_file`](#-function-resolve_config_file)
- [🔧 Function `sibling_temp_config_path`](#-function-sibling_temp_config_path)

</details>

## 🔧 Function `clear_directory_contents`

```python
def clear_directory_contents(directory: Path, *, keep_names: frozenset[str] | set[str] | None = None) -> None
```

Remove files and subdirectories inside `directory`; the directory itself remains.

Args:

- `directory` (`Path`): Folder whose children are removed.
- `keep_names` (`frozenset[str] | set[str] | None`): Top-level child names to leave
  untouched (for example `.venv` or `data` during an in-place ZIP update).

<details>
<summary>Code:</summary>

```python
def clear_directory_contents(
    directory: Path,
    *,
    keep_names: frozenset[str] | set[str] | None = None,
) -> None:
    if not directory.is_dir():
        return
    keep = keep_names or frozenset()
    for child in list(directory.iterdir()):
        if child.name in keep:
            continue
        if child.is_dir():
            shutil.rmtree(child, ignore_errors=True)
        else:
            with contextlib.suppress(OSError):
                child.unlink()
```

</details>

## 🔧 Function `clear_temp_folder`

```python
def clear_temp_folder(temp_dir: Path | None = None) -> list[str]
```

Clear project `temp/`: empty reserved dirs; remove everything else.

Reserved dirs (`action_output`, `images`, `optimized_images`) are emptied in place
(or created when missing). Returns human-readable log lines.

<details>
<summary>Code:</summary>

```python
def clear_temp_folder(temp_dir: Path | None = None) -> list[str]:
    root = temp_dir if temp_dir is not None else get_project_root() / "temp"
    root.mkdir(parents=True, exist_ok=True)
    lines: list[str] = []

    for child in list(root.iterdir()):
        if child.name in TEMP_RESERVED_DIR_NAMES:
            if child.is_dir():
                clear_directory_contents(child)
                lines.append(f"Folder `{child}` is clean.")
            else:
                with contextlib.suppress(OSError):
                    child.unlink()
                lines.append(f"Removed `{child}` (reserved name was not a directory).")
            continue
        if child.is_dir():
            shutil.rmtree(child, ignore_errors=True)
            lines.append(f"Removed folder `{child}`.")
        else:
            with contextlib.suppress(OSError):
                child.unlink()
            lines.append(f"Removed file `{child}`.")

    for name in sorted(TEMP_RESERVED_DIR_NAMES):
        reserved = root / name
        if not reserved.is_dir():
            reserved.mkdir(parents=True, exist_ok=True)
            lines.append(f"Created folder `{reserved}`.")

    if not lines:
        lines.append(f"Folder `{root}` is already clean.")
    return lines
```

</details>

## 🔧 Function `ensure_local_config`

```python
def ensure_local_config() -> Path
```

Ensure `config/config.json` exists, copying from the example when missing.

Personal machine paths live in the local `config.json` (gitignored). New clones
start from `config/config.example.json`.

Returns:

- `Path`: Absolute path to the local config file.

<details>
<summary>Code:</summary>

```python
def ensure_local_config() -> Path:
    config_path = get_project_root() / "config" / "config.json"
    if config_path.is_file():
        return config_path

    example_path = get_project_root() / "config" / "config.example.json"
    if example_path.is_file():
        shutil.copy2(example_path, config_path)
        return config_path

    msg = f"Missing config file and example: {config_path} / {example_path}"
    raise FileNotFoundError(msg)
```

</details>

## 🔧 Function `ensure_temp_config`

```python
def ensure_temp_config() -> None
```

Create an empty `config-temp.json` when the file is missing or blank.

<details>
<summary>Code:</summary>

```python
def ensure_temp_config() -> None:
    ensure_temp_config_file(get_temp_config_path())
```

</details>

## 🔧 Function `ensure_temp_config_file`

```python
def ensure_temp_config_file(temp_config_path: Path) -> None
```

Create an empty temp config at `temp_config_path` when missing or blank.

<details>
<summary>Code:</summary>

```python
def ensure_temp_config_file(temp_config_path: Path) -> None:
    temp_config_path.parent.mkdir(parents=True, exist_ok=True)
    if not temp_config_path.exists() or temp_config_path.stat().st_size == 0:
        temp_config_path.write_text("{}", encoding="utf-8")
```

</details>

## 🔧 Function `get_action_added_at_path`

```python
def get_action_added_at_path() -> Path
```

Return absolute path to action first-added timestamps JSON.

<details>
<summary>Code:</summary>

```python
def get_action_added_at_path() -> Path:
    return get_project_root() / "config" / "action_added_at.json"
```

</details>

## 🔧 Function `get_action_output_dir`

```python
def get_action_output_dir() -> Path
```

Return directory for per-run action log files (under project `temp/` when writable).

Uses environment variable `HSK_ACTION_OUTPUT_DIR` when set. Otherwise prefers
`<project>/temp/action_output` if the project `temp` directory can be created and
written to; falls back to a per-user data directory when the tree is read-only.

Result is cached for the process lifetime (startup builds many menu actions).

<details>
<summary>Code:</summary>

```python
def get_action_output_dir() -> Path:
    override = os.environ.get("HSK_ACTION_OUTPUT_DIR", "").strip()
    if override:
        return Path(override).expanduser().resolve()

    root = get_project_root()
    project_temp = root / "temp"
    if _can_use_project_temp_dir(project_temp):
        return project_temp / "action_output"
    return _default_user_action_output_dir()
```

</details>

## 🔧 Function `get_action_usage_path`

```python
def get_action_usage_path() -> Path
```

Return absolute path to persistent action usage statistics JSON.

<details>
<summary>Code:</summary>

```python
def get_action_usage_path() -> Path:
    return get_project_root() / "config" / "action_usage.json"
```

</details>

## 🔧 Function `get_config_path`

```python
def get_config_path() -> Path
```

Return absolute path to main config file (creates from example if needed).

<details>
<summary>Code:</summary>

```python
def get_config_path() -> Path:
    return ensure_local_config()
```

</details>

## 🔧 Function `get_config_path_str`

```python
def get_config_path_str() -> str
```

Return config path as a string (for APIs expecting str).

<details>
<summary>Code:</summary>

```python
def get_config_path_str() -> str:
    return str(get_config_path())
```

</details>

## 🔧 Function `get_project_root`

```python
def get_project_root() -> Path
```

Return project root directory as detected by harrix_pylib.

<details>
<summary>Code:</summary>

```python
def get_project_root() -> Path:
    return h.dev.get_project_root()
```

</details>

## 🔧 Function `get_spellcheck_user_dict_path`

```python
def get_spellcheck_user_dict_path() -> Path
```

Return absolute path to the personal spellcheck word list (UTF-8, one word per line).

<details>
<summary>Code:</summary>

```python
def get_spellcheck_user_dict_path() -> Path:
    return get_project_root() / "config" / "spellcheck_user_dict.txt"
```

</details>

## 🔧 Function `get_temp_config_path`

```python
def get_temp_config_path() -> Path
```

Return absolute path to temp config file.

<details>
<summary>Code:</summary>

```python
def get_temp_config_path() -> Path:
    return get_project_root() / "config" / "config-temp.json"
```

</details>

## 🔧 Function `get_temp_config_path_str`

```python
def get_temp_config_path_str() -> str
```

Return temp config path as a string (for APIs expecting str).

<details>
<summary>Code:</summary>

```python
def get_temp_config_path_str() -> str:
    return str(get_temp_config_path())
```

</details>

## 🔧 Function `list_recent_action_output_files`

```python
def list_recent_action_output_files(directory: Path | None = None, *, limit: int = DEFAULT_RECENT_ACTION_OUTPUT_LIST_LIMIT, non_empty_only: bool = False) -> list[Path]
```

Return up to `limit` newest `*.txt` paths under the action output dir (newest first).

Excludes `pending.txt` (placeholder name before a run assigns a real path).
When `non_empty_only` is `True`, only files with size greater than zero bytes are included.

<details>
<summary>Code:</summary>

```python
def list_recent_action_output_files(
    directory: Path | None = None,
    *,
    limit: int = DEFAULT_RECENT_ACTION_OUTPUT_LIST_LIMIT,
    non_empty_only: bool = False,
) -> list[Path]:
    root = directory if directory is not None else get_action_output_dir()
    if not root.is_dir():
        return []
    paths = [p for p in root.glob("*.txt") if p.is_file() and p.name != "pending.txt"]
    paths.sort(key=lambda p: p.stat().st_mtime, reverse=True)
    if non_empty_only:
        paths = [p for p in paths if p.stat().st_size > 0]
    return paths[:limit]
```

</details>

## 🔧 Function `new_action_output_file_path`

```python
def new_action_output_file_path(output_dir: Path, class_name: str) -> Path
```

Return a new unique path `{ClassName}_{uuid12}.txt` under `output_dir`.

<details>
<summary>Code:</summary>

```python
def new_action_output_file_path(output_dir: Path, class_name: str) -> Path:
    stem = _sanitize_action_class_stem(class_name)
    suffix = uuid.uuid4().hex[:12]
    return output_dir / f"{stem}_{suffix}.txt"
```

</details>

## 🔧 Function `prune_action_output_dir`

```python
def prune_action_output_dir(directory: Path | None = None, *, max_files: int = DEFAULT_MAX_ACTION_OUTPUT_FILES) -> None
```

Delete oldest `*.txt` files in the action output dir, keeping `max_files` newest by mtime.

<details>
<summary>Code:</summary>

```python
def prune_action_output_dir(
    directory: Path | None = None,
    *,
    max_files: int = DEFAULT_MAX_ACTION_OUTPUT_FILES,
) -> None:
    root = directory if directory is not None else get_action_output_dir()
    if not root.is_dir():
        return
    paths = sorted(root.glob("*.txt"), key=lambda p: p.stat().st_mtime, reverse=True)
    for path in paths[max_files:]:
        with contextlib.suppress(OSError):
            path.unlink()
```

</details>

## 🔧 Function `resolve_config_file`

```python
def resolve_config_file(config_path: str) -> Path
```

Return the on-disk path `harrix_pylib` uses for `config_path`.

<details>
<summary>Code:</summary>

```python
def resolve_config_file(config_path: str) -> Path:
    path = Path(config_path)
    if path.is_absolute():
        return path
    return get_project_root() / path
```

</details>

## 🔧 Function `sibling_temp_config_path`

```python
def sibling_temp_config_path(config_path: str) -> Path
```

Return `config-temp.json` next to the given `config.json` path.

<details>
<summary>Code:</summary>

```python
def sibling_temp_config_path(config_path: str) -> Path:
    path = resolve_config_file(config_path)
    return path.with_name(f"{path.stem}-temp{path.suffix}")
```

</details>
