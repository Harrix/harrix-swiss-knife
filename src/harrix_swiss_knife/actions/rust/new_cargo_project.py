"""Create a new Cargo binary project."""

from __future__ import annotations

from typing import Any

import harrix_pylib as h

from harrix_swiss_knife.actions.common.base import ActionBase
from harrix_swiss_knife.actions.common.rust_cargo import (
    config_path_list,
    create_cargo_project,
    validate_cargo_package_name,
)


class OnNewCargoProject(ActionBase):
    """Create a new Cargo binary project with `cargo new`.

    The tray dialog lists folders from `paths_rust_project_creation` (or
    browse). The action asks for a crate name, writes rustdoc crate comments,
    and opens the project in the configured editor.

    """

    icon = "🦀"
    title = "New cargo project in …"

    @ActionBase.handle_exceptions("creating new cargo project")
    def execute(self, *_args: Any, **_kwargs: Any) -> None:
        """Pick a folder and crate name, then create the project."""
        self.folder_path = self.dialogs.get_folder_with_choice_option(
            config_path_list(self.config, "paths_rust_project_creation"),
            str(self.config.get("path_github") or ""),
        )
        if not self.folder_path:
            return

        def generate_auto_name() -> str:
            start_pattern = str(self.config.get("start_pattern_rust_projects") or "rust-project-")
            max_number = h.file.find_max_folder_number(str(self.folder_path), start_pattern)
            return f"{start_pattern}{f'{(max_number + 1):02}'}"

        self.project_name = self.dialogs.get_text_input_with_auto(
            "Project name",
            "Enter the name of the project (English, without spaces):",
            auto_generator=generate_auto_name,
            validator=validate_cargo_package_name,
        )
        if not self.project_name:
            return

        self.start_thread(self.in_thread, self.thread_after, self.title)

    @ActionBase.handle_exceptions("creating cargo project thread")
    def in_thread(self) -> str | None:
        """Run `cargo new` in a worker thread."""
        if self.project_name is None or self.folder_path is None:
            return None
        self.add_line(
            create_cargo_project(
                self.project_name.replace(" ", "-"),
                self.folder_path,
                library=False,
                editor=str(self.config.get("editor") or ""),
            ),
        )
        return None

    @ActionBase.handle_exceptions("creating cargo project thread completion")
    def thread_after(self, result: Any) -> None:  # noqa: ARG002
        """Show toast and result dialog after creating the project."""
        self.show_toast(f"{self.title} completed")
        self.show_result()
