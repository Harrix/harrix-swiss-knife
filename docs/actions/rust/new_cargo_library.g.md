---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `new_cargo_library.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `OnNewCargoLibrary`](#%EF%B8%8F-class-onnewcargolibrary)
  - [⚙️ Method `execute`](#%EF%B8%8F-method-execute)
  - [⚙️ Method `in_thread`](#%EF%B8%8F-method-in_thread)
  - [⚙️ Method `thread_after`](#%EF%B8%8F-method-thread_after)

</details>

## 🏛️ Class `OnNewCargoLibrary`

```python
class OnNewCargoLibrary(ActionBase)
```

Create a new Cargo library with `cargo new --lib`.

The tray dialog lists folders from `paths_rust_project_creation` (or
browse). The action asks for a crate name, writes rustdoc crate comments,
and opens the project in the configured editor.

<details>
<summary>Code:</summary>

```python
class OnNewCargoLibrary(ActionBase):

    icon = "🦀"
    title = "New cargo library in …"

    @ActionBase.handle_exceptions("creating new cargo library")
    def execute(self, *_args: Any, **_kwargs: Any) -> None:
        """Pick a folder and crate name, then create the library."""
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

        self.library_name = self.dialogs.get_text_input_with_auto(
            "Library name",
            "Enter the name of the library (English, without spaces):",
            auto_generator=generate_auto_name,
            validator=validate_cargo_package_name,
        )
        if not self.library_name:
            return

        self.start_thread(self.in_thread, self.thread_after, self.title)

    @ActionBase.handle_exceptions("creating cargo library thread")
    def in_thread(self) -> str | None:
        """Run `cargo new --lib` in a worker thread."""
        if self.library_name is None or self.folder_path is None:
            return None
        self.add_line(
            create_cargo_project(
                self.library_name.replace(" ", "-"),
                self.folder_path,
                library=True,
                editor=str(self.config.get("editor") or ""),
            ),
        )
        return None

    @ActionBase.handle_exceptions("creating cargo library thread completion")
    def thread_after(self, result: Any) -> None:  # noqa: ARG002
        """Show toast and result dialog after creating the library."""
        self.show_toast(f"{self.title} completed")
        self.show_result()
```

</details>

### ⚙️ Method `execute`

```python
def execute(self, *_args: Any, **_kwargs: Any) -> None
```

Pick a folder and crate name, then create the library.

<details>
<summary>Code:</summary>

```python
def execute(self, *_args: Any, **_kwargs: Any) -> None:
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

        self.library_name = self.dialogs.get_text_input_with_auto(
            "Library name",
            "Enter the name of the library (English, without spaces):",
            auto_generator=generate_auto_name,
            validator=validate_cargo_package_name,
        )
        if not self.library_name:
            return

        self.start_thread(self.in_thread, self.thread_after, self.title)
```

</details>

### ⚙️ Method `in_thread`

```python
def in_thread(self) -> str | None
```

Run `cargo new --lib` in a worker thread.

<details>
<summary>Code:</summary>

```python
def in_thread(self) -> str | None:
        if self.library_name is None or self.folder_path is None:
            return None
        self.add_line(
            create_cargo_project(
                self.library_name.replace(" ", "-"),
                self.folder_path,
                library=True,
                editor=str(self.config.get("editor") or ""),
            ),
        )
        return None
```

</details>

### ⚙️ Method `thread_after`

```python
def thread_after(self, result: Any) -> None
```

Show toast and result dialog after creating the library.

<details>
<summary>Code:</summary>

```python
def thread_after(self, result: Any) -> None:  # noqa: ARG002
        self.show_toast(f"{self.title} completed")
        self.show_result()
```

</details>
