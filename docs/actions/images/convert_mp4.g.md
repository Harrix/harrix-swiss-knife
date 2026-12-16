---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `convert_mp4.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `OnConvertMp4ToGif`](#%EF%B8%8F-class-onconvertmp4togif)
  - [⚙️ Method `execute`](#%EF%B8%8F-method-execute)
  - [⚙️ Method `in_thread`](#%EF%B8%8F-method-in_thread)
  - [⚙️ Method `thread_after`](#%EF%B8%8F-method-thread_after)

</details>

## 🏛️ Class `OnConvertMp4ToGif`

```python
class OnConvertMp4ToGif(ActionBase)
```

Convert selected MP4 files to GIF next to each source.

<details>
<summary>Code:</summary>

```python
class OnConvertMp4ToGif(ActionBase):

    icon = "🎥"
    title = "Convert MP4 to GIF…"
    bold_title = False
    cli_available = False
    quick_launcher = False

    @ActionBase.handle_exceptions("converting MP4 to GIF")
    def execute(self, *args: Any, **kwargs: Any) -> None:  # noqa: ARG002
        """Ask for MP4 files via drop dialog, then convert in a worker thread."""
        start = str(self.config.get("path_articles") or Path.home())
        selected = self.dialogs.get_open_filenames(
            "Select MP4",
            start,
            "MP4 files (*.mp4);;All files (*.*)",
        )
        if selected is None:
            return
        videos = [path for path in selected if path.suffix.casefold() == ".mp4"]
        if not videos:
            self.add_line("⚠️ No MP4 files selected.")
            self.show_result()
            return
        self._sources = videos
        self.start_thread(self.in_thread, self.thread_after, self.title)

    @ActionBase.handle_exceptions("converting MP4 to GIF thread")
    def in_thread(self) -> list[Mp4ConvertResult]:
        """Convert selected MP4 files in a background thread."""
        sources = getattr(self, "_sources", None)
        if not isinstance(sources, list) or not sources:
            msg = "No MP4 selected"
            raise TypeError(msg)
        results: list[Mp4ConvertResult] = []
        for source in sources:
            if not isinstance(source, Path):
                msg = "No MP4 selected"
                raise TypeError(msg)
            self.add_line(f"🔵 Converting MP4 to GIF: {source}")
            results.append(convert_mp4_to_gif(source))
        return results

    @ActionBase.handle_exceptions("converting MP4 to GIF thread completion")
    def thread_after(self, result: Any) -> None:
        """Report output paths and open the result dialog."""
        if not isinstance(result, list) or not result:
            self.add_line(str(result))
            self.show_result()
            return
        for item in result:
            if not isinstance(item, Mp4ConvertResult):
                self.add_line(str(item))
                continue
            self.add_line(f"✅ Wrote {item.output}")
        last = result[-1]
        if isinstance(last, Mp4ConvertResult):
            if len(result) == 1:
                self.show_toast(f"Saved {last.output.name}")
            else:
                self.show_toast(f"Saved {len(result)} GIF files")
        self.show_result()
```

</details>

### ⚙️ Method `execute`

```python
def execute(self, *args: Any, **kwargs: Any) -> None
```

Ask for MP4 files via drop dialog, then convert in a worker thread.

<details>
<summary>Code:</summary>

```python
def execute(self, *args: Any, **kwargs: Any) -> None:  # noqa: ARG002
        start = str(self.config.get("path_articles") or Path.home())
        selected = self.dialogs.get_open_filenames(
            "Select MP4",
            start,
            "MP4 files (*.mp4);;All files (*.*)",
        )
        if selected is None:
            return
        videos = [path for path in selected if path.suffix.casefold() == ".mp4"]
        if not videos:
            self.add_line("⚠️ No MP4 files selected.")
            self.show_result()
            return
        self._sources = videos
        self.start_thread(self.in_thread, self.thread_after, self.title)
```

</details>

### ⚙️ Method `in_thread`

```python
def in_thread(self) -> list[Mp4ConvertResult]
```

Convert selected MP4 files in a background thread.

<details>
<summary>Code:</summary>

```python
def in_thread(self) -> list[Mp4ConvertResult]:
        sources = getattr(self, "_sources", None)
        if not isinstance(sources, list) or not sources:
            msg = "No MP4 selected"
            raise TypeError(msg)
        results: list[Mp4ConvertResult] = []
        for source in sources:
            if not isinstance(source, Path):
                msg = "No MP4 selected"
                raise TypeError(msg)
            self.add_line(f"🔵 Converting MP4 to GIF: {source}")
            results.append(convert_mp4_to_gif(source))
        return results
```

</details>

### ⚙️ Method `thread_after`

```python
def thread_after(self, result: Any) -> None
```

Report output paths and open the result dialog.

<details>
<summary>Code:</summary>

```python
def thread_after(self, result: Any) -> None:
        if not isinstance(result, list) or not result:
            self.add_line(str(result))
            self.show_result()
            return
        for item in result:
            if not isinstance(item, Mp4ConvertResult):
                self.add_line(str(item))
                continue
            self.add_line(f"✅ Wrote {item.output}")
        last = result[-1]
        if isinstance(last, Mp4ConvertResult):
            if len(result) == 1:
                self.show_toast(f"Saved {last.output.name}")
            else:
                self.show_toast(f"Saved {len(result)} GIF files")
        self.show_result()
```

</details>
