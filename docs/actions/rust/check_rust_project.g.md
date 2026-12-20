---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `check_rust_project.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `OnCheckRustProject`](#%EF%B8%8F-class-oncheckrustproject)
  - [⚙️ Method `execute`](#%EF%B8%8F-method-execute)
  - [⚙️ Method `in_thread`](#%EF%B8%8F-method-in_thread)
  - [⚙️ Method `thread_after`](#%EF%B8%8F-method-thread_after)

</details>

## 🏛️ Class `OnCheckRustProject`

```python
class OnCheckRustProject(ActionBase)
```

Run `cargo fmt --check`, `cargo clippy --all-targets`, and `cargo test`.

The tray dialog lists folders from `paths_rust_projects` in `config.json`
(or browse). CLI passes the project folder. Prefer `hsk rust format` first
when `cargo fmt --check` fails.

<details>
<summary>Code:</summary>

```python
class OnCheckRustProject(ActionBase):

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
```

</details>

### ⚙️ Method `execute`

```python
def execute(self, *_args: Any, folder_path: Path | None = None, noninteractive: bool = False, **_kwargs: Any) -> None
```

Check the Cargo project (sync for CLI, background thread for tray).

<details>
<summary>Code:</summary>

```python
def execute(
        self,
        *_args: Any,
        folder_path: Path | None = None,
        noninteractive: bool = False,
        **_kwargs: Any,
    ) -> None:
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
```

</details>

### ⚙️ Method `in_thread`

```python
def in_thread(self) -> str | None
```

Run Rust checks in a worker thread for the tray UI.

<details>
<summary>Code:</summary>

```python
def in_thread(self) -> str | None:
        rust_dir = getattr(self, "folder_path", None)
        if rust_dir is None:
            return None
        self._run_check(rust_dir)
        return None
```

</details>

### ⚙️ Method `thread_after`

```python
def thread_after(self, result: Any) -> None
```

Show toast and result dialog after a tray check.

<details>
<summary>Code:</summary>

```python
def thread_after(self, result: Any) -> None:  # noqa: ARG002
        failed = any(isinstance(line, str) and line.strip().startswith("❌") for line in self.result_lines)
        self.show_toast(f"{self.title} {'failed' if failed else 'completed'}")
        self.show_result()
```

</details>
