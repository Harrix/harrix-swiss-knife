"""Check a Cargo project with rustfmt, clippy, and cargo test."""

from __future__ import annotations

from pathlib import Path
from typing import Any

from harrix_swiss_knife.actions.common.base import ActionBase
from harrix_swiss_knife.actions.common.rust_cargo import (
    cargo_executable,
    check_rust_project,
    config_path_list,
    is_rust_project,
)


class OnCheckRustProject(ActionBase):
    """Run `cargo fmt --check`, `cargo clippy --all-targets`, and `cargo test`.

    The tray dialog lists folders from `paths_rust_projects` in `config.json`
    (or browse). CLI passes the project folder. Prefer `hsk rust format` first
    when `cargo fmt --check` fails.

    """

    icon = "🔬"
    title = "Check Rust code in …"
    cli_available = True
    cli_hint = "rust check"

    @ActionBase.handle_exceptions("rust check")
    def execute(
        self,
        *_args: Any,
        folder_path: Path | None = None,
        noninteractive: bool = False,
        **_kwargs: Any,
    ) -> None:
        """Check the Cargo project (sync for CLI, background thread for tray)."""
        if noninteractive and folder_path is None:
            self.handle_error(
                ValueError("folder_path is required when noninteractive is True"),
                self.title,
            )
            return

        if folder_path is not None:
            rust_dir = Path(folder_path).resolve()
        else:
            rust_dir = self.dialogs.get_folder_with_choice_option(
                config_path_list(self.config, "paths_rust_projects"),
                str(self.config.get("path_github") or ""),
            )
        if not rust_dir:
            return

        if cargo_executable() is None:
            self.add_line("❌ cargo not found on PATH.")
            if not noninteractive:
                self.show_result()
            return

        if not is_rust_project(rust_dir):
            self.add_line(f"❌ {rust_dir} is not a Cargo project (no Cargo.toml)")
            if not noninteractive:
                self.show_result()
            return

        if noninteractive:
            self._run_check(rust_dir)
            return

        self.folder_path = rust_dir
        self.start_thread(self.in_thread, self.thread_after, self.title)

    @ActionBase.handle_exceptions("rust check thread")
    def in_thread(self) -> str | None:
        """Run Rust checks in a worker thread for the tray UI."""
        rust_dir = getattr(self, "folder_path", None)
        if rust_dir is None:
            return None
        self._run_check(rust_dir)
        return None

    @ActionBase.handle_exceptions("rust check thread completion")
    def thread_after(self, result: Any) -> None:  # noqa: ARG002
        """Show toast and result dialog after a tray check."""
        failed = any(isinstance(line, str) and line.strip().startswith("❌") for line in self.result_lines)
        self.show_toast(f"{self.title} {'failed' if failed else 'completed'}")
        self.show_result()

    def _run_check(self, rust_dir: Path) -> None:
        """Invoke fmt, clippy, and test, then append output lines."""
        _ok, lines = check_rust_project(rust_dir)
        for line in lines:
            self.add_line(line)
