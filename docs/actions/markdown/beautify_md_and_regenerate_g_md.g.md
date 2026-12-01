---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `beautify_md_and_regenerate_g_md.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `OnBeautifyMdAndRegenerateGMd`](#%EF%B8%8F-class-onbeautifymdandregenerategmd)
  - [⚙️ Method `execute`](#%EF%B8%8F-method-execute)
  - [⚙️ Method `in_thread`](#%EF%B8%8F-method-in_thread)
  - [⚙️ Method `thread_after`](#%EF%B8%8F-method-thread_after)

</details>

## 🏛️ Class `OnBeautifyMdAndRegenerateGMd`

```python
class OnBeautifyMdAndRegenerateGMd(ActionBase)
```

Beautify Markdown notes and regenerate `.g.md` summaries and combined files.

Uses configured note directories from `paths_notes`, excluding folders listed in
`paths_notes_beautify_md_only` (those get Beautify MD without regenerating
`.g.md`). Operations include:

- Adding image captions
- Generating tables of contents
- Creating summaries for specified directories
- Combining related Markdown files
- Formatting YAML frontmatter
- Formatting Markdown with the harrix-pylib formatter

In the GUI it opens a checkbox list (all checked by default) so several
folders can be processed in one run. Missing paths, Python projects (use
`hsk py ruff-sort-docs`), and beautify-only folders are omitted from that
list.

<details>
<summary>Code:</summary>

```python
class OnBeautifyMdAndRegenerateGMd(ActionBase):

    icon = "💎"
    title = "Beautify MD and regenerate `.g.md` in …"
    bold_title = True
    cli_available = True
    cli_hint = "md beautify-regenerate-g-md"

    @ActionBase.handle_exceptions("beautifying markdown folder and regenerating g.md")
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
        """Apply comprehensive beautification to selected Markdown note folders."""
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
            # Batch filter: log once at the end via helper only for unexpected
            # explicit paths (checkbox list already omits Python projects).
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

    @ActionBase.handle_exceptions("beautifying and regenerating thread")
    def in_thread(self) -> str | None:
        """Execute code in a separate thread. For performing long-running operations."""
        folders = getattr(self, "folder_paths", None) or []
        if not folders and getattr(self, "folder_path", None) is not None:
            folders = [self.folder_path]
        total = len(folders)
        for index, folder in enumerate(folders, start=1):
            self.add_line(f"🔵 Starting processing for path ({index}/{total}): {folder}")
            OnBeautifyMd.beautify_markdown_common(self, str(folder), is_include_summaries_and_combine=True)
        if total > 1:
            self.add_line(f"✅ Finished {total} note folder(s).")

    @ActionBase.handle_exceptions("beautifying and regenerating thread completion")
    def thread_after(self, result: Any) -> None:  # noqa: ARG002
        """Execute code in the main thread after in_thread(). For handling the results of thread execution."""
        self.show_toast(f"{self.title} completed")
        self.show_result()

    def _beautify_md_only_resolved(self) -> set[Path]:
        """Return resolved paths from `paths_notes_beautify_md_only`."""
        raw = self.config.get("paths_notes_beautify_md_only")
        if not isinstance(raw, list):
            return set()
        found: set[Path] = set()
        for entry in raw:
            path = Path(str(entry)).expanduser()
            try:
                found.add(path.resolve())
            except OSError:
                continue
        return found

    def _configured_note_folders(self) -> list[Path]:
        """Return existing note directories from `paths_notes` for regenerate.

        Omits missing paths, Python projects, and folders listed in
        `paths_notes_beautify_md_only`. Warnings are logged only when nothing
        usable remains, so a normal maintenance run is not noisy.

        """
        raw = self.config.get("paths_notes")
        if not isinstance(raw, list):
            return []
        exclude = self._beautify_md_only_resolved()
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
            if resolved in exclude:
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

    def _prompt_note_folders(self) -> list[Path] | None:
        """Show a checkbox list of regenerate folders with every folder checked by default."""
        folders = self._configured_note_folders()
        if not folders:
            default = str(self.config.get("path_notes") or ".")
            picked = self.dialogs.get_existing_directory("Select note folder", default)
            return [picked] if picked is not None else None

        labels = [str(path) for path in folders]
        selected = self.dialogs.get_checkbox_selection(
            self.title,
            "Select note folders to beautify and regenerate `.g.md`. All folders are checked by default.",
            labels,
            default_selected=list(labels),
        )
        if selected is None:
            return None
        return [Path(label).resolve() for label in selected]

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
            folders = self._configured_note_folders()
            if not folders:
                self.add_line(
                    "❌ folder_path is required when noninteractive is True and `paths_notes` "
                    "has no usable note folders for regenerate.",
                )
            return folders
        return self._prompt_note_folders()
```

</details>

### ⚙️ Method `execute`

```python
def execute(self, *_args: Any, folder_path: Path | None = None, folder_paths: list[Path] | None = None, noninteractive: bool = False, prose_wrap: str = 'preserve', print_width: int = 80, apply_prose_fixes: bool = True, format_code_blocks: bool = True, **_kwargs: Any) -> None
```

Apply comprehensive beautification to selected Markdown note folders.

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
            # Batch filter: log once at the end via helper only for unexpected
            # explicit paths (checkbox list already omits Python projects).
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
            OnBeautifyMd.beautify_markdown_common(self, str(folder), is_include_summaries_and_combine=True)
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
