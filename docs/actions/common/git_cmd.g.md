---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `git_cmd.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🔧 Function `decode_git_path`](#-function-decode_git_path)
- [🔧 Function `git_porcelain`](#-function-git_porcelain)
- [🔧 Function `git_run`](#-function-git_run)

</details>

## 🔧 Function `decode_git_path`

```python
def decode_git_path(path: str) -> str
```

Decode a porcelain path and normalize separators to `/`.

With default `core.quotepath`, non-ASCII paths arrive C-quoted with octal
byte escapes (`\320\224...`). Those must be decoded to UTF-8 _before_
turning remaining backslashes into slashes, or non-ASCII names become
`/320/224...` and discard/diff miss the real files.

<details>
<summary>Code:</summary>

```python
def decode_git_path(path: str) -> str:
    text = path.strip()
    if len(text) >= _QUOTED_MIN_LEN and text[0] == '"' and text[-1] == '"':
        text = text[1:-1]
    if "\\" in text:
        text = _unescape_git_c_quoted(text)
    return text.replace("\\", "/")
```

</details>

## 🔧 Function `git_porcelain`

```python
def git_porcelain(repo: Path) -> str
```

Return `git status --porcelain` output for `repo` (UTF-8 paths).

<details>
<summary>Code:</summary>

```python
def git_porcelain(repo: Path) -> str:
    proc = git_run(repo, "-c", "core.quotepath=false", "status", "--porcelain")
    return proc.stdout if proc.returncode == 0 else ""
```

</details>

## 🔧 Function `git_run`

```python
def git_run(cwd: Path, *args: str) -> subprocess.CompletedProcess[str]
```

Run a Git command in `cwd` and return the completed process.

<details>
<summary>Code:</summary>

```python
def git_run(cwd: Path, *args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["git", *args],  # noqa: S607
        cwd=cwd,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        check=False,
    )
```

</details>
