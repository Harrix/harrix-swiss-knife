---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `check_rust_projects.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `OnCheckRustProjects`](#%EF%B8%8F-class-oncheckrustprojects)
  - [⚙️ Method `execute`](#%EF%B8%8F-method-execute)
  - [⚙️ Method `in_thread`](#%EF%B8%8F-method-in_thread)
  - [⚙️ Method `thread_after`](#%EF%B8%8F-method-thread_after)

</details>

## 🏛️ Class `OnCheckRustProjects`

```python
class OnCheckRustProjects(ActionBase)
```

Run rustfmt check, clippy, and cargo test for all `paths_rust_projects`.

<details>
<summary>Code:</summary>

```python
class OnCheckRustProjects(ActionBase):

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
```

</details>

### ⚙️ Method `execute`

```python
def execute(self, *_args: Any, noninteractive: bool = False, **_kwargs: Any) -> None
```

Check each configured Cargo project.

<details>
<summary>Code:</summary>

```python
def execute(self, *_args: Any, noninteractive: bool = False, **_kwargs: Any) -> None:
        if noninteractive:
            self.add_line("🔵 Starting Rust checks for all projects")
            self._check_all()
            return
        self.start_thread(self.in_thread, self.thread_after, self.title)
```

</details>

### ⚙️ Method `in_thread`

```python
def in_thread(self) -> str | None
```

Run checks for every configured project in a worker thread.

<details>
<summary>Code:</summary>

```python
def in_thread(self) -> str | None:
        self._check_all()
        return None
```

</details>

### ⚙️ Method `thread_after`

```python
def thread_after(self, result: Any) -> None
```

Show toast and result dialog after checking all projects.

<details>
<summary>Code:</summary>

```python
def thread_after(self, result: Any) -> None:  # noqa: ARG002
        failed = any(isinstance(line, str) and line.strip().startswith("❌") for line in self.result_lines)
        self.show_toast(f"{self.title} {'failed' if failed else 'completed'}")
        self.show_result()
```

</details>
