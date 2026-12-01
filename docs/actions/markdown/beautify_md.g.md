---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `beautify_md.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `OnBeautifyMd`](#%EF%B8%8F-class-onbeautifymd)
  - [⚙️ Method `beautify_markdown_common`](#%EF%B8%8F-method-beautify_markdown_common)
  - [⚙️ Method `execute`](#%EF%B8%8F-method-execute)
  - [⚙️ Method `in_thread`](#%EF%B8%8F-method-in_thread)
  - [⚙️ Method `thread_after`](#%EF%B8%8F-method-thread_after)

</details>

## 🏛️ Class `OnBeautifyMd`

```python
class OnBeautifyMd(ActionBase)
```

Apply comprehensive beautification to Markdown notes.

When `paths_notes_beautify_md_only` is set, the GUI opens a checkbox list of
those folders (all checked by default). When that list is empty, falls back
to a single-folder picker from `paths_notes`. Does not regenerate combined
`.g.md` dumps (see Beautify MD and regenerate `.g.md`).

Operations include:

- Adding image captions
- Generating tables of contents
- Formatting YAML frontmatter
- Formatting Markdown with the harrix-pylib formatter

<details>
<summary>Code:</summary>

```python
class OnBeautifyMd(ActionBase):

    icon = "💎"
    title = "Beautify MD in …"
    cli_available = True
    cli_hint = "md beautify-md"

    def beautify_markdown_common(
        self: ActionBase,
        folder_path: str,
        *,
        is_include_summaries_and_combine: bool = False,
        delete_generated_g_md: bool = False,
    ) -> None:
        """Perform common beautification operations on Markdown files in a folder.

        This method applies a series of enhancement operations to all Markdown files
        in the specified folder, including file renaming (spaces to hyphens), image
        caption generation, table of contents creation, YAML formatting, and Markdown
        formatting. Optionally includes summary generation and file combination operations.

        Args:

        - `folder_path` (`str`): Path to the folder containing Markdown files to process.
        - `is_include_summaries_and_combine` (`bool`): Whether to include summary generation
          and file combination steps. Defaults to `False`.
        - `delete_generated_g_md` (`bool`): Whether to delete generated `*.g.md` dumps
          (keeps `*.include.g.md`) before formatting. Defaults to `False` so callers like
          `ruff-sort-docs` (which generate `.g.md` docs first) are not wiped. Ignored when
          `is_include_summaries_and_combine` is `True` (full `*.g.md` delete happens then).

        Returns:

        - `None`: This method performs operations and logs results but returns nothing.

        Note:

        - The method preserves the exact execution order of operations for consistency.
        - All operations are logged using `self.add_line()` for user feedback.
        - Section sorting uses YAML `sort-section: true`; list-entry date sorting uses
          YAML `sort-list-by-date: true` (fields `Date watching` / `Date reading` / `Date`).
        - If `is_include_summaries_and_combine` is `True`, the method first deletes all
          `*.g.md` files, generates summaries, formats Markdown (including
          `*.include.g.md`), then combines files so included tables keep formatting.
        - If only `delete_generated_g_md` is `True`, generated dumps are removed but
          `*.include.g.md` sources are kept (used by `beautify-md`).
        - File renaming converts spaces to hyphens in filenames for better URL compatibility.
        - After formatting, empty folders are removed via `h.file.remove_empty_folders`
          (ignored paths such as `.git` and `.venv` are skipped).

        """
        if is_include_summaries_and_combine:
            # Delete *.g.md files once for the whole tree (expects a folder, not per-file apply_func).
            self.add_line("🔵 Delete *.g.md files")
            self.add_line(h.md.delete_g_md_files_recursively(folder_path))
        elif delete_generated_g_md:
            self.add_line("🔵 Delete *.g.md files")
            self.add_line(OnBeautifyMd._delete_generated_g_md_files(folder_path))

        def skip_generated_g_md(path: Path) -> bool:
            return path.name.endswith(".g.md") and not path.name.endswith(".include.g.md")

        # Rename files with spaces to hyphens
        self.add_line("🔵 Rename files with spaces to hyphens")
        self.add_line(h.file.apply_func(folder_path, ".md", h.file.rename_file_spaces_to_hyphens))

        # Sort sections in Markdown files (using YAML frontmatter if present)
        self.add_line("🔵 Sort sections in Markdown files (YAML-controlled)")
        self.add_line(
            h.file.apply_func(
                folder_path,
                ".md",
                lambda filename: h.md.sort_sections(filename, is_sort_section_from_yaml=True),
                skip_file=skip_generated_g_md,
            )
        )

        # Sort list entries (movies/books/events) by date fields when YAML asks
        self.add_line("🔵 Sort list entries by date (YAML-controlled)")
        self.add_line(
            h.file.apply_func(
                folder_path,
                ".md",
                lambda filename: h.md.sort_list_by_date(filename, is_sort_from_yaml=True),
                skip_file=skip_generated_g_md,
            )
        )

        # Generate image captions
        self.add_line("🔵 Generate image captions")
        self.add_line(
            h.file.apply_func(
                folder_path,
                ".md",
                h.md.generate_image_captions,
                skip_file=skip_generated_g_md,
            )
        )

        # Generate TOC
        self.add_line("🔵 Generate TOC")
        self.add_line(
            h.file.apply_func(
                folder_path,
                ".md",
                h.md.generate_toc_with_links,
                skip_file=skip_generated_g_md,
            )
        )

        if is_include_summaries_and_combine:
            # Generate summaries (e.g. table.include.g.md) before Markdown formatting
            # so combine below picks up already-aligned tables and other format fixes.
            self.add_line("🔵 Generate summaries")
            for path_notes_for_summaries in self.config["paths_notes_for_summaries"]:
                if (Path(path_notes_for_summaries).resolve()).is_relative_to(Path(folder_path).resolve()):
                    self.add_line(h.md.generate_summaries(path_notes_for_summaries))

        # Format YAML (skip generated *.g.md dumps so raw-markdown fences stay intact).
        # When regenerating .g.md, this must run before combine so *.include.g.md
        # (and other sources) are formatted before their content is copied in.
        self.add_line("🔵 Format YAML")
        self.add_line(
            h.file.apply_func(
                folder_path,
                ".md",
                h.md.format_yaml,
                skip_file=skip_generated_g_md,
            )
        )

        # Format Markdown (same skip for generated dumps)
        self.add_line("🔵 Format Markdown")
        prose_wrap = getattr(self, "prose_wrap", "preserve")
        print_width = getattr(self, "print_width", 80)
        apply_prose_fixes = getattr(self, "apply_prose_fixes", True)
        format_code_blocks = getattr(self, "format_code_blocks", True)
        end_of_line = h.dev.get_preferred_end_of_line(folder_path)
        formatter = h.md_format.MdFormatter(
            end_of_line=end_of_line,
            prose_wrap=prose_wrap,
            print_width=print_width,
            apply_prose_fixes=apply_prose_fixes,
            format_code_blocks=format_code_blocks,
        )
        self.add_line(
            h.file.apply_func(
                folder_path,
                ".md",
                formatter.format_file,
                skip_file=skip_generated_g_md,
            )
        )

        if is_include_summaries_and_combine:
            # Combine after formatting so included tables keep column alignment.
            self.add_line("🔵 Combine MD files")
            self.add_line(h.md.combine_markdown_files_recursively(folder_path, is_delete_g_md_files=False))

        self.add_line("🔵 Remove empty folders")
        self.add_line(h.file.remove_empty_folders(folder_path))

    @ActionBase.handle_exceptions("beautifying markdown folder")
    def execute(
        self,
        *_args: Any,
        folder_path: Path | None = None,
        folder_paths: list[Path] | None = None,
        noninteractive: bool = False,
        prose_wrap: str = "preserve",
        print_width: int = 80,
        apply_prose_fixes: bool = True,
        format_code_blocks: bool = True,
        **_kwargs: Any,
    ) -> None:
        """Apply beautification to selected Markdown folders (no `.g.md` regenerate)."""
        self.prose_wrap = prose_wrap
        self.print_width = print_width
        self.apply_prose_fixes = apply_prose_fixes
        self.format_code_blocks = format_code_blocks

        selected = self._resolve_folder_paths(
            folder_path=folder_path,
            folder_paths=folder_paths,
            noninteractive=noninteractive,
        )
        if selected is None:
            self.mark_run_cancelled()
            return
        if not selected:
            self.add_line("❌ No note folders selected.")
            self.mark_run_cancelled()
            if not noninteractive:
                self.show_result()
            return

        kept: list[Path] = []
        for path in selected:
            if reject_python_project_for_md_beautify(self, path, noninteractive=True):
                continue
            if not path.is_dir():
                self.add_line(f"⚠️ Skip (not a directory): {path}")
                continue
            kept.append(path)
        if not kept:
            self.add_line("❌ No note folders to beautify.")
            self.mark_run_cancelled()
            if not noninteractive:
                self.show_result()
            return

        self.folder_paths = kept
        self.folder_path = kept[0]

        if noninteractive:
            self.in_thread()
            return

        self.start_thread(self.in_thread, self.thread_after, self.title)

    @ActionBase.handle_exceptions("beautifying markdown thread")
    def in_thread(self) -> str | None:
        """Execute code in a separate thread. For performing long-running operations."""
        folders = getattr(self, "folder_paths", None) or []
        if not folders and getattr(self, "folder_path", None) is not None:
            folders = [self.folder_path]
        total = len(folders)
        for index, folder in enumerate(folders, start=1):
            self.add_line(f"🔵 Starting processing for path ({index}/{total}): {folder}")
            self.beautify_markdown_common(
                str(folder),
                is_include_summaries_and_combine=False,
                delete_generated_g_md=True,
            )
        if total > 1:
            self.add_line(f"✅ Finished {total} note folder(s).")

    @ActionBase.handle_exceptions("beautifying markdown thread completion")
    def thread_after(self, result: Any) -> None:  # noqa: ARG002
        """Execute code in the main thread after in_thread(). For handling the results of thread execution."""
        self.show_toast(f"{self.title} completed")
        self.show_result()

    def _configured_beautify_only_folders(self) -> list[Path]:
        """Return existing directories from `paths_notes_beautify_md_only`."""
        raw = self.config.get("paths_notes_beautify_md_only")
        if not isinstance(raw, list):
            return []
        folders: list[Path] = []
        missing: list[Path] = []
        python_projects: list[Path] = []
        seen: set[Path] = set()
        for entry in raw:
            path = Path(str(entry)).expanduser()
            try:
                resolved = path.resolve()
            except OSError:
                self.add_line(f"⚠️ Could not resolve path: {entry}")
                continue
            if not resolved.is_dir():
                missing.append(resolved)
                continue
            if is_python_project(resolved):
                python_projects.append(resolved)
                continue
            if resolved in seen:
                continue
            seen.add(resolved)
            folders.append(resolved)
        if folders:
            return folders
        for resolved in missing:
            self.add_line(f"⚠️ Skip (not a directory): {resolved}")
        for resolved in python_projects:
            self.add_line(
                f"⚠️ Skip (Python project): {resolved}. Use `hsk py ruff-sort-docs` instead.",
            )
        return []

    @staticmethod
    def _delete_generated_g_md_files(folder_path: str | Path) -> str:
        """Delete generated `*.g.md` dumps, keeping `*.include.g.md` sources.

        Args:

        - `folder_path` (`str | Path`): Folder to scan recursively.

        Returns:

        - `str`: Status message after deletion.

        """
        for file in Path(folder_path).rglob("*.g.md"):
            if any(part.startswith(".") for part in file.parts):
                continue
            if file.name.endswith(".include.g.md"):
                continue
            if file.is_file():
                file.unlink()
        return "✅ Files `*.g.md` deleted (kept `*.include.g.md`)"

    def _prompt_note_folders(self) -> list[Path] | None:
        """Prompt for folders: beautify-only checkbox list, or single `paths_notes` pick."""
        folders = self._configured_beautify_only_folders()
        if folders:
            labels = [str(path) for path in folders]
            selected = self.dialogs.get_checkbox_selection(
                self.title,
                "Select note folders to beautify (no `.g.md` regenerate). All folders are checked by default.",
                labels,
                default_selected=list(labels),
            )
            if selected is None:
                return None
            return [Path(label).resolve() for label in selected]

        picked = self.dialogs.get_folder_with_choice_option(
            self.config["paths_notes"],
            self.config["path_notes"],
        )
        return [picked] if picked is not None else None

    def _resolve_folder_paths(
        self,
        *,
        folder_path: Path | None,
        folder_paths: list[Path] | None,
        noninteractive: bool,
    ) -> list[Path] | None:
        """Return folders to process, or `None` when the user cancelled."""
        if folder_paths is not None:
            return [Path(path).resolve() for path in folder_paths]
        if folder_path is not None:
            return [Path(folder_path).resolve()]
        if noninteractive:
            folders = self._configured_beautify_only_folders()
            if not folders:
                self.add_line(
                    "❌ folder_path is required when noninteractive is True and "
                    "`paths_notes_beautify_md_only` has no usable folders.",
                )
            return folders
        return self._prompt_note_folders()
```

</details>

### ⚙️ Method `beautify_markdown_common`

```python
def beautify_markdown_common(self: ActionBase, folder_path: str, *, is_include_summaries_and_combine: bool = False, delete_generated_g_md: bool = False) -> None
```

Perform common beautification operations on Markdown files in a folder.

This method applies a series of enhancement operations to all Markdown files
in the specified folder, including file renaming (spaces to hyphens), image
caption generation, table of contents creation, YAML formatting, and Markdown
formatting. Optionally includes summary generation and file combination operations.

Args:

- `folder_path` (`str`): Path to the folder containing Markdown files to process.
- `is_include_summaries_and_combine` (`bool`): Whether to include summary generation
  and file combination steps. Defaults to `False`.
- `delete_generated_g_md` (`bool`): Whether to delete generated `*.g.md` dumps
  (keeps `*.include.g.md`) before formatting. Defaults to `False` so callers like
  `ruff-sort-docs` (which generate `.g.md` docs first) are not wiped. Ignored when
  `is_include_summaries_and_combine` is `True` (full `*.g.md` delete happens then).

Returns:

- `None`: This method performs operations and logs results but returns nothing.

Note:

- The method preserves the exact execution order of operations for consistency.
- All operations are logged using `self.add_line()` for user feedback.
- Section sorting uses YAML `sort-section: true`; list-entry date sorting uses
  YAML `sort-list-by-date: true` (fields `Date watching` / `Date reading` / `Date`).
- If `is_include_summaries_and_combine` is `True`, the method first deletes all
  `*.g.md` files, generates summaries, formats Markdown (including
  `*.include.g.md`), then combines files so included tables keep formatting.
- If only `delete_generated_g_md` is `True`, generated dumps are removed but
  `*.include.g.md` sources are kept (used by `beautify-md`).
- File renaming converts spaces to hyphens in filenames for better URL compatibility.
- After formatting, empty folders are removed via `h.file.remove_empty_folders`
  (ignored paths such as `.git` and `.venv` are skipped).

<details>
<summary>Code:</summary>

```python
def beautify_markdown_common(
        self: ActionBase,
        folder_path: str,
        *,
        is_include_summaries_and_combine: bool = False,
        delete_generated_g_md: bool = False,
    ) -> None:
        if is_include_summaries_and_combine:
            # Delete *.g.md files once for the whole tree (expects a folder, not per-file apply_func).
            self.add_line("🔵 Delete *.g.md files")
            self.add_line(h.md.delete_g_md_files_recursively(folder_path))
        elif delete_generated_g_md:
            self.add_line("🔵 Delete *.g.md files")
            self.add_line(OnBeautifyMd._delete_generated_g_md_files(folder_path))

        def skip_generated_g_md(path: Path) -> bool:
            return path.name.endswith(".g.md") and not path.name.endswith(".include.g.md")

        # Rename files with spaces to hyphens
        self.add_line("🔵 Rename files with spaces to hyphens")
        self.add_line(h.file.apply_func(folder_path, ".md", h.file.rename_file_spaces_to_hyphens))

        # Sort sections in Markdown files (using YAML frontmatter if present)
        self.add_line("🔵 Sort sections in Markdown files (YAML-controlled)")
        self.add_line(
            h.file.apply_func(
                folder_path,
                ".md",
                lambda filename: h.md.sort_sections(filename, is_sort_section_from_yaml=True),
                skip_file=skip_generated_g_md,
            )
        )

        # Sort list entries (movies/books/events) by date fields when YAML asks
        self.add_line("🔵 Sort list entries by date (YAML-controlled)")
        self.add_line(
            h.file.apply_func(
                folder_path,
                ".md",
                lambda filename: h.md.sort_list_by_date(filename, is_sort_from_yaml=True),
                skip_file=skip_generated_g_md,
            )
        )

        # Generate image captions
        self.add_line("🔵 Generate image captions")
        self.add_line(
            h.file.apply_func(
                folder_path,
                ".md",
                h.md.generate_image_captions,
                skip_file=skip_generated_g_md,
            )
        )

        # Generate TOC
        self.add_line("🔵 Generate TOC")
        self.add_line(
            h.file.apply_func(
                folder_path,
                ".md",
                h.md.generate_toc_with_links,
                skip_file=skip_generated_g_md,
            )
        )

        if is_include_summaries_and_combine:
            # Generate summaries (e.g. table.include.g.md) before Markdown formatting
            # so combine below picks up already-aligned tables and other format fixes.
            self.add_line("🔵 Generate summaries")
            for path_notes_for_summaries in self.config["paths_notes_for_summaries"]:
                if (Path(path_notes_for_summaries).resolve()).is_relative_to(Path(folder_path).resolve()):
                    self.add_line(h.md.generate_summaries(path_notes_for_summaries))

        # Format YAML (skip generated *.g.md dumps so raw-markdown fences stay intact).
        # When regenerating .g.md, this must run before combine so *.include.g.md
        # (and other sources) are formatted before their content is copied in.
        self.add_line("🔵 Format YAML")
        self.add_line(
            h.file.apply_func(
                folder_path,
                ".md",
                h.md.format_yaml,
                skip_file=skip_generated_g_md,
            )
        )

        # Format Markdown (same skip for generated dumps)
        self.add_line("🔵 Format Markdown")
        prose_wrap = getattr(self, "prose_wrap", "preserve")
        print_width = getattr(self, "print_width", 80)
        apply_prose_fixes = getattr(self, "apply_prose_fixes", True)
        format_code_blocks = getattr(self, "format_code_blocks", True)
        end_of_line = h.dev.get_preferred_end_of_line(folder_path)
        formatter = h.md_format.MdFormatter(
            end_of_line=end_of_line,
            prose_wrap=prose_wrap,
            print_width=print_width,
            apply_prose_fixes=apply_prose_fixes,
            format_code_blocks=format_code_blocks,
        )
        self.add_line(
            h.file.apply_func(
                folder_path,
                ".md",
                formatter.format_file,
                skip_file=skip_generated_g_md,
            )
        )

        if is_include_summaries_and_combine:
            # Combine after formatting so included tables keep column alignment.
            self.add_line("🔵 Combine MD files")
            self.add_line(h.md.combine_markdown_files_recursively(folder_path, is_delete_g_md_files=False))

        self.add_line("🔵 Remove empty folders")
        self.add_line(h.file.remove_empty_folders(folder_path))
```

</details>

### ⚙️ Method `execute`

```python
def execute(self, *_args: Any, folder_path: Path | None = None, folder_paths: list[Path] | None = None, noninteractive: bool = False, prose_wrap: str = 'preserve', print_width: int = 80, apply_prose_fixes: bool = True, format_code_blocks: bool = True, **_kwargs: Any) -> None
```

Apply beautification to selected Markdown folders (no `.g.md` regenerate).

<details>
<summary>Code:</summary>

```python
def execute(
        self,
        *_args: Any,
        folder_path: Path | None = None,
        folder_paths: list[Path] | None = None,
        noninteractive: bool = False,
        prose_wrap: str = "preserve",
        print_width: int = 80,
        apply_prose_fixes: bool = True,
        format_code_blocks: bool = True,
        **_kwargs: Any,
    ) -> None:
        self.prose_wrap = prose_wrap
        self.print_width = print_width
        self.apply_prose_fixes = apply_prose_fixes
        self.format_code_blocks = format_code_blocks

        selected = self._resolve_folder_paths(
            folder_path=folder_path,
            folder_paths=folder_paths,
            noninteractive=noninteractive,
        )
        if selected is None:
            self.mark_run_cancelled()
            return
        if not selected:
            self.add_line("❌ No note folders selected.")
            self.mark_run_cancelled()
            if not noninteractive:
                self.show_result()
            return

        kept: list[Path] = []
        for path in selected:
            if reject_python_project_for_md_beautify(self, path, noninteractive=True):
                continue
            if not path.is_dir():
                self.add_line(f"⚠️ Skip (not a directory): {path}")
                continue
            kept.append(path)
        if not kept:
            self.add_line("❌ No note folders to beautify.")
            self.mark_run_cancelled()
            if not noninteractive:
                self.show_result()
            return

        self.folder_paths = kept
        self.folder_path = kept[0]

        if noninteractive:
            self.in_thread()
            return

        self.start_thread(self.in_thread, self.thread_after, self.title)
```

</details>

### ⚙️ Method `in_thread`

```python
def in_thread(self) -> str | None
```

Execute code in a separate thread. For performing long-running operations.

<details>
<summary>Code:</summary>

```python
def in_thread(self) -> str | None:
        folders = getattr(self, "folder_paths", None) or []
        if not folders and getattr(self, "folder_path", None) is not None:
            folders = [self.folder_path]
        total = len(folders)
        for index, folder in enumerate(folders, start=1):
            self.add_line(f"🔵 Starting processing for path ({index}/{total}): {folder}")
            self.beautify_markdown_common(
                str(folder),
                is_include_summaries_and_combine=False,
                delete_generated_g_md=True,
            )
        if total > 1:
            self.add_line(f"✅ Finished {total} note folder(s).")
```

</details>

### ⚙️ Method `thread_after`

```python
def thread_after(self, result: Any) -> None
```

Execute code in the main thread after in_thread(). For handling the results of thread execution.

<details>
<summary>Code:</summary>

```python
def thread_after(self, result: Any) -> None:  # noqa: ARG002
        self.show_toast(f"{self.title} completed")
        self.show_result()
```

</details>
