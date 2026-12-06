---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `quest_screenshots.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `OnBackupQuestScreenshots`](#%EF%B8%8F-class-onbackupquestscreenshots)
  - [⚙️ Method `execute`](#%EF%B8%8F-method-execute)
  - [⚙️ Method `in_thread`](#%EF%B8%8F-method-in_thread)
  - [⚙️ Method `thread_after`](#%EF%B8%8F-method-thread_after)
- [🏛️ Class `QuestScreenshotsBackupResult`](#%EF%B8%8F-class-questscreenshotsbackupresult)
- [🔧 Function `backup_quest_screenshots`](#-function-backup_quest_screenshots)
- [🔧 Function `is_quest_screenshot_name`](#-function-is_quest_screenshot_name)
- [🔧 Function `list_quest_screenshot_names`](#-function-list_quest_screenshot_names)

</details>

## 🏛️ Class `OnBackupQuestScreenshots`

```python
class OnBackupQuestScreenshots(ActionBase)
```

Copy all files from Quest `/sdcard/Oculus/Screenshots` into backups.

<details>
<summary>Code:</summary>

```python
class OnBackupQuestScreenshots(ActionBase):

    icon = "📷"
    title = "Backup Quest screenshots…"
    description = "Copy all Oculus Quest screenshots via adb into `{path_backups}/Oculus/Screenshots`."
    cli_available = True
    cli_hint = "android backup-quest-screenshots"
    bold_title = False

    _job_adb: Path | None = None
    _job_serial: str | None = None
    _job_dest: Path | None = None

    @ActionBase.handle_exceptions("Backup Quest screenshots")
    def execute(self, *_args: Any, noninteractive: bool = False, **_kwargs: Any) -> None:
        """Resolve the Quest device and copy screenshots into the backup folder."""
        picked = self._resolve_quest_device(noninteractive=noninteractive)
        if picked is None:
            return
        adb, serial = picked
        dest = oculus_screenshots_backup_root(self.config)
        self._job_adb = adb
        self._job_serial = serial
        self._job_dest = dest
        self.add_line(f"Device: `{self._device_label(adb, serial)}`")
        self.add_line(f"Destination: `{dest}`")
        if noninteractive:
            result = backup_quest_screenshots(adb, serial, dest, should_cancel=self.is_work_cancelled)
            self._report_result(result)
            return
        self.start_thread(self.in_thread, self.thread_after, "Copying Quest screenshots…", cancellable=True)

    @ActionBase.handle_exceptions("Backup Quest screenshots thread")
    def in_thread(self) -> QuestScreenshotsBackupResult:
        """Pull screenshots in a worker thread."""
        adb = self._job_adb
        serial = self._job_serial
        dest = self._job_dest
        if adb is None or serial is None or dest is None:
            return QuestScreenshotsBackupResult(
                ok=False,
                message="No adb device selected.",
                dest=dest or Path(),
                lines=["❌ No adb device selected."],
            )
        return backup_quest_screenshots(adb, serial, dest, should_cancel=self.is_work_cancelled)

    @ActionBase.handle_exceptions("Backup Quest screenshots thread completion")
    def thread_after(self, result: Any) -> None:
        """Show the copy report."""
        if isinstance(result, QuestScreenshotsBackupResult):
            self._report_result(result)
            return
        self.show_result()

    def _device_label(self, adb: Path, serial: str) -> str:
        model = adb_shell_getprop(adb, serial, "ro.product.model")
        if model:
            return f"{model} ({serial})"
        return serial

    def _report_result(self, result: QuestScreenshotsBackupResult) -> None:
        for line in result.lines:
            self.add_line(line)
        if result.ok:
            self.result_folder = result.dest
            self.show_toast("Quest screenshots backed up")
        else:
            self.show_toast("Quest screenshots backup failed")
        self.show_result()

    def _resolve_quest_device(self, *, noninteractive: bool) -> tuple[Path, str] | None:
        adb = resolve_adb()
        if adb is None:
            self.add_line(f"❌ adb not found. {ANDROID_SDK_SETUP_HINT}")
            if not noninteractive:
                self.show_result()
            return None
        authorized, unauthorized, output = list_adb_device_states(adb)
        if output:
            self.add_line(output)
        if unauthorized and not authorized:
            self.add_line("❌ Headset connected but unauthorized — allow USB debugging on the Quest.")
            if not noninteractive:
                self.show_result()
            return None
        if not authorized:
            self.add_line("❌ No authorized adb devices. Connect the Quest with USB debugging enabled.")
            if not noninteractive:
                self.show_result()
            return None
        if len(authorized) == 1 or noninteractive:
            return adb, authorized[0]
        labels = [self._device_label(adb, serial) for serial in authorized]
        chosen = self.get_choice_from_list(self.title, "Select Meta Quest / adb device:", labels)
        if chosen is None:
            self.add_line("Cancelled.")
            self.show_result()
            return None
        index = labels.index(chosen)
        return adb, authorized[index]
```

</details>

### ⚙️ Method `execute`

```python
def execute(self, *_args: Any, noninteractive: bool = False, **_kwargs: Any) -> None
```

Resolve the Quest device and copy screenshots into the backup folder.

<details>
<summary>Code:</summary>

```python
def execute(self, *_args: Any, noninteractive: bool = False, **_kwargs: Any) -> None:
        picked = self._resolve_quest_device(noninteractive=noninteractive)
        if picked is None:
            return
        adb, serial = picked
        dest = oculus_screenshots_backup_root(self.config)
        self._job_adb = adb
        self._job_serial = serial
        self._job_dest = dest
        self.add_line(f"Device: `{self._device_label(adb, serial)}`")
        self.add_line(f"Destination: `{dest}`")
        if noninteractive:
            result = backup_quest_screenshots(adb, serial, dest, should_cancel=self.is_work_cancelled)
            self._report_result(result)
            return
        self.start_thread(self.in_thread, self.thread_after, "Copying Quest screenshots…", cancellable=True)
```

</details>

### ⚙️ Method `in_thread`

```python
def in_thread(self) -> QuestScreenshotsBackupResult
```

Pull screenshots in a worker thread.

<details>
<summary>Code:</summary>

```python
def in_thread(self) -> QuestScreenshotsBackupResult:
        adb = self._job_adb
        serial = self._job_serial
        dest = self._job_dest
        if adb is None or serial is None or dest is None:
            return QuestScreenshotsBackupResult(
                ok=False,
                message="No adb device selected.",
                dest=dest or Path(),
                lines=["❌ No adb device selected."],
            )
        return backup_quest_screenshots(adb, serial, dest, should_cancel=self.is_work_cancelled)
```

</details>

### ⚙️ Method `thread_after`

```python
def thread_after(self, result: Any) -> None
```

Show the copy report.

<details>
<summary>Code:</summary>

```python
def thread_after(self, result: Any) -> None:
        if isinstance(result, QuestScreenshotsBackupResult):
            self._report_result(result)
            return
        self.show_result()
```

</details>

## 🏛️ Class `QuestScreenshotsBackupResult`

```python
class QuestScreenshotsBackupResult
```

Outcome of copying Quest screenshots to the backup folder.

<details>
<summary>Code:</summary>

```python
class QuestScreenshotsBackupResult:

    ok: bool
    message: str
    dest: Path
    copied: int = 0
    skipped: int = 0
    failed: int = 0
    lines: list[str] = field(default_factory=list)
```

</details>

## 🔧 Function `backup_quest_screenshots`

```python
def backup_quest_screenshots(adb: Path, serial: str, dest: Path, *, should_cancel: Callable[[], bool] | None = None) -> QuestScreenshotsBackupResult
```

Copy every Quest screenshot into `dest`, skipping files that already exist.

<details>
<summary>Code:</summary>

```python
def backup_quest_screenshots(
    adb: Path,
    serial: str,
    dest: Path,
    *,
    should_cancel: Callable[[], bool] | None = None,
) -> QuestScreenshotsBackupResult:
    dest.mkdir(parents=True, exist_ok=True)
    try:
        names = list_quest_screenshot_names(adb, serial)
    except RuntimeError as exc:
        return QuestScreenshotsBackupResult(
            ok=False,
            message=str(exc),
            dest=dest,
            lines=[f"❌ {exc}"],
        )

    if not names:
        return QuestScreenshotsBackupResult(
            ok=True,
            message="No screenshots found on Quest.",
            dest=dest,
            lines=[f"ℹ️ `{_QUEST_SCREENSHOTS_DIR}` is empty."],  # noqa: RUF001
        )

    copied = 0
    skipped = 0
    failed = 0
    lines: list[str] = [f"Found {len(names)} screenshot(s) on Quest."]
    for name in names:
        if should_cancel is not None and should_cancel():
            return QuestScreenshotsBackupResult(
                ok=False,
                message="Cancelled.",
                dest=dest,
                copied=copied,
                skipped=skipped,
                failed=failed,
                lines=[*lines, "Cancelled."],
            )
        local_path = dest / name
        if local_path.is_file():
            skipped += 1
            continue
        remote_path = f"{_QUEST_SCREENSHOTS_DIR}/{name}"
        process = adb_pull(adb, serial, remote_path, local_path)
        if process.returncode != 0 or not local_path.is_file():
            failed += 1
            detail = "\n".join(part for part in (process.stdout.strip(), process.stderr.strip()) if part)
            lines.append(f"❌ `{name}`: {detail or f'exit {process.returncode}'}")
            if local_path.is_file():
                local_path.unlink(missing_ok=True)
            continue
        copied += 1

    ok = failed == 0
    message = f"Copied {copied}, skipped {skipped}, failed {failed} → `{dest}`"
    if ok:
        lines.append(f"✅ {message}")
    else:
        lines.append(f"⚠️ {message}")
    return QuestScreenshotsBackupResult(
        ok=ok,
        message=message,
        dest=dest,
        copied=copied,
        skipped=skipped,
        failed=failed,
        lines=lines,
    )
```

</details>

## 🔧 Function `is_quest_screenshot_name`

```python
def is_quest_screenshot_name(name: str) -> bool
```

Return whether `name` looks like an image file in Oculus Screenshots.

<details>
<summary>Code:</summary>

```python
def is_quest_screenshot_name(name: str) -> bool:
    stem = name.strip()
    if not stem or stem in {".", ".."}:
        return False
    return Path(stem).suffix.casefold() in _IMAGE_SUFFIXES
```

</details>

## 🔧 Function `list_quest_screenshot_names`

```python
def list_quest_screenshot_names(adb: Path, serial: str) -> list[str]
```

List image filenames under `/sdcard/Oculus/Screenshots` on the headset.

<details>
<summary>Code:</summary>

```python
def list_quest_screenshot_names(adb: Path, serial: str) -> list[str]:
    process = _run_adb(adb, ["-s", serial, "shell", "ls", "-1", _QUEST_SCREENSHOTS_DIR])
    if process.returncode != 0:
        detail = "\n".join(part for part in (process.stdout.strip(), process.stderr.strip()) if part)
        msg = detail or f"adb ls failed with exit code {process.returncode}"
        raise RuntimeError(msg)
    names = [line.strip() for line in (process.stdout or "").splitlines() if is_quest_screenshot_name(line)]
    names.sort(key=str.casefold)
    return names
```

</details>
