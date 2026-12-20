"""Shared helpers for Cargo format, check, docs, and project scaffolding."""

from __future__ import annotations

import re
import shutil
import subprocess
from pathlib import Path

from harrix_swiss_knife.actions.common.subprocess_run import run_argv

CARGO_TIMEOUT_SECONDS = 900.0
RUST_TOOLCHAIN_HINT = "Install the Rust toolchain (rustup) so `cargo`, `rustfmt`, and `clippy` are on PATH."

_CARGO_NAME_RE = re.compile(r"^[a-zA-Z0-9][a-zA-Z0-9_-]*$")
_DOC_SKIP_DIRS = {"src", "implementors", "settings"}


def build_rust_docs(folder: Path) -> tuple[bool, list[str]]:
    """Run `cargo doc --no-deps` and report rustdoc HTML paths.

    Args:

    - `folder` (`Path`): Cargo project directory.

    Returns:

    - `tuple[bool, list[str]]`: Success flag and log lines.

    """
    lines = [
        f"🔵 Starting cargo doc in {folder}",
        "$ cargo doc --no-deps",
        "Crate docs are Markdown in rustdoc comments (`//!` / `///`).",
    ]
    code, output = run_cargo(folder, ["doc", "--no-deps"])
    if output:
        lines.append(output)
    if code != 0:
        lines.append(f"❌ cargo doc failed (exit code {code}).")
        lines.append(f"Hint: {RUST_TOOLCHAIN_HINT}")
        return False, lines
    indexes = docs_index_paths(folder)
    if indexes:
        lines.append("Documentation:")
        lines.extend(f"- {path}" for path in indexes)
    else:
        lines.append(f"Documentation folder: {folder / 'target' / 'doc'}")
    lines.append("✅ cargo doc completed.")
    return True, lines


def cargo_executable() -> str | None:
    """Return the `cargo` executable path, or `None` when it is not on PATH.

    Returns:

    - `str | None`: Absolute or resolved `cargo` path.

    """
    return shutil.which("cargo")


def check_rust_project(folder: Path) -> tuple[bool, list[str]]:
    """Run `cargo fmt --check`, `cargo clippy`, and `cargo test` in `folder`.

    Args:

    - `folder` (`Path`): Cargo project directory.

    Returns:

    - `tuple[bool, list[str]]`: Success flag and log lines.

    """
    lines = [f"🔵 Starting Rust checks in {folder}"]
    steps: list[tuple[str, list[str]]] = [
        ("cargo fmt --check", ["fmt", "--check"]),
        ("cargo clippy --all-targets", ["clippy", "--all-targets"]),
        ("cargo test", ["test"]),
    ]
    failed: list[str] = []
    for label, args in steps:
        lines.append(f"$ {label}")
        code, output = run_cargo(folder, args)
        if output:
            lines.append(output)
        if code != 0:
            lines.append(f"❌ {label} failed (exit code {code}).")
            failed.append(label)
        else:
            lines.append(f"✅ {label} completed.")
    if failed:
        lines.append(f"❌ Rust checks failed: {', '.join(failed)}")
        lines.append(f"Hint: {RUST_TOOLCHAIN_HINT}")
        return False, lines
    lines.append("✅ Rust checks completed (fmt, clippy, test).")
    return True, lines


def config_path_list(config: dict[str, object], key: str) -> list[str]:
    """Return string entries from a config list key.

    Args:

    - `config` (`dict[str, object]`): Application config.
    - `key` (`str`): Config key.

    Returns:

    - `list[str]`: Folder paths, or an empty list when the key is missing.

    """
    raw = config.get(key)
    if not isinstance(raw, list):
        return []
    return [str(item) for item in raw if str(item).strip()]


def create_cargo_project(
    name: str,
    folder: Path | str,
    *,
    library: bool,
    editor: str = "",
) -> str:
    """Create a Cargo binary or library and open it in the configured editor.

    Args:

    - `name` (`str`): Package name.
    - `folder` (`Path | str`): Parent directory.
    - `library` (`bool`): When `True`, run `cargo new --lib`.
    - `editor` (`str`): Editor command from config. Example: `cursor`.

    Returns:

    - `str`: Log text describing the created project.

    """
    parent = Path(folder)
    package = name.strip().replace(" ", "-")
    error = validate_cargo_package_name(package)
    if error:
        return f"❌ {error}"
    dest = parent / package
    if dest.exists():
        return f"❌ Already exists: {dest}"
    if cargo_executable() is None:
        return f"❌ cargo not found on PATH. {RUST_TOOLCHAIN_HINT}"

    args = ["new", package]
    if library:
        args.append("--lib")
    code, output = run_cargo(parent, args, timeout=120.0)
    lines = [f"$ cargo {' '.join(args)}"]
    if output:
        lines.append(output)
    if code != 0 or not dest.is_dir():
        lines.append(f"❌ cargo new failed (exit code {code}).")
        return "\n".join(lines)

    crate_kind = "Library" if library else "Binary"
    _seed_crate_docs(dest, package, library=library)
    _write_project_readme(dest, package)
    opened = _open_in_editor(dest, library=library, editor=editor)
    lines.append(f"✅ Created {crate_kind.lower()} crate {dest}")
    if opened:
        lines.append(opened)
    return "\n".join(lines)


def docs_index_paths(folder: Path) -> list[Path]:
    """Return crate `index.html` files produced by `cargo doc`.

    Args:

    - `folder` (`Path`): Cargo project directory.

    Returns:

    - `list[Path]`: Sorted crate documentation entry points.

    """
    doc_root = folder / "target" / "doc"
    if not doc_root.is_dir():
        return []
    found: list[Path] = []
    for index in sorted(doc_root.glob("*/index.html")):
        if index.parent.name in _DOC_SKIP_DIRS:
            continue
        found.append(index)
    return found


def format_rust_project(folder: Path) -> tuple[bool, list[str]]:
    """Run `cargo fmt` in `folder`.

    Args:

    - `folder` (`Path`): Cargo project directory.

    Returns:

    - `tuple[bool, list[str]]`: Success flag and log lines.

    """
    lines = [f"🔵 Starting cargo fmt in {folder}", "$ cargo fmt"]
    code, output = run_cargo(folder, ["fmt"])
    if output:
        lines.append(output)
    if code != 0:
        lines.append(f"❌ cargo fmt failed (exit code {code}).")
        lines.append(f"Hint: {RUST_TOOLCHAIN_HINT}")
        return False, lines
    lines.append("✅ cargo fmt completed.")
    return True, lines


def is_rust_project(folder: Path | str) -> bool:
    """Return whether `folder` contains a `Cargo.toml`.

    Args:

    - `folder` (`Path | str`): Directory to inspect.

    Returns:

    - `bool`: `True` when `Cargo.toml` exists.

    """
    return (Path(folder) / "Cargo.toml").is_file()


def run_cargo(folder: Path, args: list[str], *, timeout: float = CARGO_TIMEOUT_SECONDS) -> tuple[int, str]:
    """Run `cargo` with `args` in `folder` and return `(exit_code, combined_output)`.

    Args:

    - `folder` (`Path`): Cargo project directory.
    - `args` (`list[str]`): Arguments after `cargo`.
    - `timeout` (`float`): Seconds before the process is stopped.

    Returns:

    - `tuple[int, str]`: Process exit code and stripped stdout/stderr.

    """
    cargo = cargo_executable() or "cargo"
    process = run_argv([cargo, *args], cwd=folder, timeout=timeout)
    output = "\n".join(part for part in (process.stdout.strip(), process.stderr.strip()) if part)
    return process.returncode, output


def validate_cargo_package_name(name: str) -> str | None:
    """Return an error message when `name` is invalid for a Cargo package.

    Args:

    - `name` (`str`): Crate or folder name to validate.

    Returns:

    - `str | None`: Error text, or `None` when the name is valid.

    """
    stripped = name.strip()
    if not stripped:
        return "Name must not be empty."
    if " " in name:
        return "Name must not contain spaces."
    if not _CARGO_NAME_RE.fullmatch(stripped):
        return "Name must contain only English letters, digits, hyphens, and underscores."
    return None


def _open_in_editor(project: Path, *, library: bool, editor: str) -> str:
    """Open the new crate in `editor` when the command is available."""
    command = editor.strip()
    if not command:
        return ""
    executable = shutil.which(command) or command
    source = project / "src" / ("lib.rs" if library else "main.rs")
    try:
        subprocess.Popen(
            [executable, "--new-window", str(project), str(source)],
            cwd=str(project),
        )
    except OSError as exc:
        return f"⚠️ Could not open editor `{command}`: {exc}"
    return f"Opened {project} in {command}."


def _seed_crate_docs(project: Path, name: str, *, library: bool) -> None:
    """Prepend a crate-level rustdoc comment to the crate root."""
    root = project / "src" / ("lib.rs" if library else "main.rs")
    if not root.is_file():
        return
    original = root.read_text(encoding="utf-8")
    if original.lstrip().startswith("//!"):
        return
    kind = "Library" if library else "Binary"
    header = f"//! {kind} crate `{name}`.\n\n"
    root.write_text(header + original, encoding="utf-8")


def _write_project_readme(project: Path, name: str) -> None:
    """Write a short README that points at rustdoc comments and Cargo commands."""
    readme = project / "README.md"
    text = (
        f"# {name}\n\n"
        "Crate documentation is Markdown in rustdoc comments (`//!` for the crate, "
        "`///` for items). Build HTML with `cargo doc --no-deps`.\n\n"
        "## CLI\n\n"
        "- `cargo fmt` — format the crate.\n"
        "- `cargo clippy --all-targets` — lint the crate.\n"
        "- `cargo test` — run tests.\n"
        "- `cargo doc --no-deps` — build rustdoc HTML.\n"
    )
    readme.write_text(text, encoding="utf-8")
