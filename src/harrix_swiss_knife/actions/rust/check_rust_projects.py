"""Check every Cargo project listed in `paths_rust_projects`."""

from __future__ import annotations

from pathlib import Path
from typing import Any

from harrix_swiss_knife.actions.common.base import ActionBase
from harrix_swiss_knife.actions.common.rust_cargo import cargo_executable, check_rust_project, is_rust_project


class OnCheckRustProjects(ActionBase):
    """Run rustfmt check, clippy, and cargo test for all `paths_rust_projects`."""

    icon = "🔬"
    title = "Check all Rust projects"
    cli_available = True
    cli_hint = "rust check-all"

    @ActionBase.handle_exceptions("checking all Rust projects")
    def execute(self, *_args: Any, noninteractive: bool = False, **_kwargs: Any) -> None:
        """Check each configured Cargo project."""
        if noninteractive:
            self.add_line("🔵 Starting Rust checks for all projects")
            self._check_all()
            return
        self.start_thread(self.in_thread, self.thread_after, self.title)

    @ActionBase.handle_exceptions("checking all Rust projects thread")
    def in_thread(self) -> str | None:
        """Run checks for every configured project in a worker thread."""
        self._check_all()
        return None

    @ActionBase.handle_exceptions("checking all Rust projects thread completion")
    def thread_after(self, result: Any) -> None:  # noqa: ARG002
        """Show toast and result dialog after checking all projects."""
        failed = any(isinstance(line, str) and line.strip().startswith("❌") for line in self.result_lines)
        self.show_toast(f"{self.title} {'failed' if failed else 'completed'}")
        self.show_result()

    def _check_all(self) -> None:
        """Resolve `paths_rust_projects` and check each existing Cargo folder."""
        if cargo_executable() is None:
            self.add_line("❌ cargo not found on PATH.")
            return

        raw = self.config.get("paths_rust_projects")
        if not isinstance(raw, list):
            self.add_line('❌ config "paths_rust_projects" must be a list.')
            return

        project_paths: list[Path] = []
        for entry in raw:
            path = Path(str(entry)).expanduser()
            try:
                resolved = path.resolve()
            except OSError:
                self.add_line(f"⚠️ Could not resolve path: {entry}")
                continue
            if not resolved.is_dir():
                self.add_line(f"⚠️ Skip (not a directory): {resolved}")
                continue
            if not is_rust_project(resolved):
                self.add_line(f"⚠️ Skip (no Cargo.toml): {resolved}")
                continue
            project_paths.append(resolved)

        if not project_paths:
            self.add_line("❌ No valid Cargo projects in paths_rust_projects.")
            return

        failed_projects: list[str] = []
        for project_path in project_paths:
            self.add_line(f"\n=== {project_path.name} ({project_path}) ===")
            ok, lines = check_rust_project(project_path)
            for line in lines:
                self.add_line(line)
            if not ok:
                failed_projects.append(project_path.name)

        passed_count = len(project_paths) - len(failed_projects)
        total_count = len(project_paths)
        if not failed_projects:
            self.add_line(f"\n✅ All projects passed all checks ({passed_count}/{total_count}).")
            return
        self.add_line(f"\n❌ Checks failed in {len(failed_projects)} project(s):")
        for name in failed_projects:
            self.add_line(f"- {name}")
