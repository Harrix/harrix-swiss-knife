---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `capture_daemon_client.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `CaptureDaemonClient`](#%EF%B8%8F-class-capturedaemonclient)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
  - [⚙️ Method `clear_freeze`](#%EF%B8%8F-method-clear_freeze)
  - [⚙️ Method `ensure_ready`](#%EF%B8%8F-method-ensure_ready)
  - [⚙️ Method `freeze`](#%EF%B8%8F-method-freeze)
  - [⚙️ Method `is_ready`](#%EF%B8%8F-method-is_ready)
  - [⚙️ Method `run_capture`](#%EF%B8%8F-method-run_capture)
  - [⚙️ Method `shutdown`](#%EF%B8%8F-method-shutdown)
  - [⚙️ Method `start`](#%EF%B8%8F-method-start)
- [🏛️ Class `HideToggleCallback`](#%EF%B8%8F-class-hidetogglecallback)
  - [⚙️ Method `__call__`](#%EF%B8%8F-method-__call__)
- [🔧 Function `daemon_python_executable`](#-function-daemon_python_executable)

</details>

## 🏛️ Class `CaptureDaemonClient`

```python
class CaptureDaemonClient(QObject)
```

Manage one persistent `capture_process --daemon` child via `QProcess`.

<details>
<summary>Code:</summary>

```python
class CaptureDaemonClient(QObject):

    def __init__(self) -> None:
        """Initialize the idle client without spawning the helper yet."""
        super().__init__(None)
        self._process: QProcess | None = None
        self._ready = False
        self._stdout_buf = bytearray()
        self._event_queue: deque[dict[str, Any]] = deque()
        self._draining = False

        self._ready_loop: QEventLoop | None = None
        self._freeze_loop: QEventLoop | None = None
        self._freeze_ok = False
        self._capture_loop: QEventLoop | None = None
        self._capture_result: dict[str, Any] | None = None
        self._on_hide_toggle: HideToggleCallback | None = None

    def clear_freeze(self) -> None:
        """Ask the running helper to drop any stashed screen freeze."""
        if self.is_ready():
            self._write_json({"cmd": "clear_freeze"})

    def ensure_ready(self, *, timeout_ms: int = _READY_TIMEOUT_MS) -> bool:
        """Start the helper if needed and wait until it emits `ready`."""
        if self.is_ready():
            return True
        self.start()
        if self.is_ready():
            return True
        if self._process is None or self._process.state() == QProcess.ProcessState.NotRunning:
            return False

        loop = QEventLoop()
        self._ready_loop = loop
        timer = QTimer()
        timer.setSingleShot(True)
        timer.timeout.connect(loop.quit)
        timer.start(timeout_ms)
        try:
            loop.exec()
        finally:
            timer.stop()
            self._ready_loop = None
        return self.is_ready()

    def freeze(self, *, timeout_ms: int = _FREEZE_TIMEOUT_MS) -> bool:
        """Capture all monitors into the warm helper's RAM (~25 ms, no disk I/O)."""
        if not self.is_ready():
            return False
        self._freeze_ok = False
        loop = QEventLoop()
        self._freeze_loop = loop
        timer = QTimer()
        timer.setSingleShot(True)
        timer.timeout.connect(loop.quit)
        timer.start(timeout_ms)
        if not self._write_json({"cmd": "freeze"}):
            timer.stop()
            self._freeze_loop = None
            return False
        try:
            loop.exec()
        finally:
            timer.stop()
            self._freeze_loop = None
        return self._freeze_ok

    def is_ready(self) -> bool:
        """Return whether the persistent helper is running and ready for commands."""
        return self._process is not None and self._process.state() == QProcess.ProcessState.Running and self._ready

    def run_capture(
        self,
        payload: dict[str, Any],
        *,
        on_hide_toggle: HideToggleCallback | None = None,
        timeout_ms: int = _CAPTURE_TIMEOUT_MS,
    ) -> dict[str, Any]:
        """Run one capture session in the isolated helper without blocking Qt events."""
        if not self.ensure_ready():
            return {"ok": False, "cancelled": True, "detail": "Capture helper failed to start"}

        self._capture_result = None
        self._on_hide_toggle = on_hide_toggle
        loop = QEventLoop()
        self._capture_loop = loop
        timer = QTimer()
        timer.setSingleShot(True)
        timer.timeout.connect(loop.quit)
        timer.start(timeout_ms)
        try:
            if not self._write_json({"cmd": "capture", **payload}):
                return {"ok": False, "cancelled": True, "detail": "Failed to send capture command"}
            loop.exec()
        finally:
            timer.stop()
            self._capture_loop = None
            self._on_hide_toggle = None

        if self._capture_result is None:
            return {"ok": False, "cancelled": True, "detail": "Capture helper exited unexpectedly"}
        return self._capture_result

    def shutdown(self) -> None:
        """Stop the persistent helper cleanly on tray exit."""
        proc = self._process
        self._process = None
        self._ready = False
        self._stdout_buf.clear()
        self._event_queue.clear()
        self._quit_active_loops()
        if proc is None:
            return
        try:
            if proc.state() != QProcess.ProcessState.NotRunning:
                proc.write(b'{"cmd":"quit"}\n')
                proc.closeWriteChannel()
                if not proc.waitForFinished(_SHUTDOWN_WAIT_MS):
                    proc.terminate()
                    if not proc.waitForFinished(500):
                        proc.kill()
                        proc.waitForFinished(500)
        except RuntimeError:
            return
        finally:
            proc.deleteLater()

    def start(self) -> None:
        """Spawn the background helper process if it is not already running."""
        if self._process is not None and self._process.state() != QProcess.ProcessState.NotRunning:
            return
        self._reset_dead_process()
        proc = QProcess(self)
        env = QProcessEnvironment.systemEnvironment()
        env.insert(_CAPTURE_CHILD_ENV, "1")
        env.insert("PYTHONUNBUFFERED", "1")
        # Child is plain Qt Widgets; do not inherit the tray app Chromium flags.
        env.remove("QTWEBENGINE_CHROMIUM_FLAGS")
        env.remove("QTWEBENGINEPROCESS_PATH")
        proc.setProcessEnvironment(env)
        proc.readyReadStandardOutput.connect(self._on_ready_read_stdout)
        proc.finished.connect(self._on_process_finished)
        proc.errorOccurred.connect(self._on_process_error)
        self._process = proc
        self._ready = False
        self._stdout_buf.clear()
        self._event_queue.clear()
        proc.start(
            daemon_python_executable(),
            ["-m", "harrix_swiss_knife.screenshot.capture_process", "--daemon"],
        )

    def _drain_events(self) -> None:
        if self._draining:
            return
        self._draining = True
        try:
            while self._event_queue:
                self._handle_event(self._event_queue.popleft())
        finally:
            self._draining = False

    def _handle_event(self, msg: dict[str, Any]) -> None:
        event = str(msg.get("event") or "")
        if event == "ready":
            self._ready = True
            if self._ready_loop is not None and self._ready_loop.isRunning():
                self._ready_loop.quit()
            return
        if event == "frozen":
            self._freeze_ok = bool(msg.get("ok"))
            if self._freeze_loop is not None and self._freeze_loop.isRunning():
                self._freeze_loop.quit()
            return
        if event == "set_hide_app":
            hide = bool(msg.get("hide"))
            exclude_hwnds: list[int] = []
            extra_rects: list[list[int]] = []
            if self._on_hide_toggle is not None:
                exclude_hwnds, extra_rects = self._on_hide_toggle(hide=hide)
            self._write_json(
                {
                    "cmd": "resume",
                    "exclude_hwnds": exclude_hwnds,
                    "extra_window_rects": extra_rects,
                },
            )
            return
        if event == "done":
            self._capture_result = msg
            if self._capture_loop is not None and self._capture_loop.isRunning():
                self._capture_loop.quit()

    def _on_process_error(self, _error: QProcess.ProcessError) -> None:
        if self._process is None or self._process.state() == QProcess.ProcessState.NotRunning:
            self._ready = False
            self._quit_active_loops()

    def _on_process_finished(self, _code: int, _status: QProcess.ExitStatus) -> None:
        self._ready = False
        self._quit_active_loops()

    def _on_ready_read_stdout(self) -> None:
        proc = self._process
        if proc is None:
            return
        chunk = bytes(proc.readAllStandardOutput().data())
        if not chunk:
            return
        self._stdout_buf.extend(chunk)
        while b"\n" in self._stdout_buf:
            raw_line, _, rest = self._stdout_buf.partition(b"\n")
            self._stdout_buf = bytearray(rest)
            text = raw_line.decode("utf-8", errors="replace").strip()
            if not text:
                continue
            try:
                parsed = json.loads(text)
            except json.JSONDecodeError:
                continue
            if isinstance(parsed, dict):
                self._event_queue.append(parsed)
        self._drain_events()

    def _quit_active_loops(self) -> None:
        for loop in (self._ready_loop, self._freeze_loop, self._capture_loop):
            if loop is not None and loop.isRunning():
                loop.quit()

    def _reset_dead_process(self) -> None:
        if self._process is not None:
            self._process.deleteLater()
            self._process = None
        self._ready = False

    def _write_json(self, payload: dict[str, Any]) -> bool:
        proc = self._process
        if proc is None or proc.state() != QProcess.ProcessState.Running:
            return False
        data = (json.dumps(payload) + "\n").encode("utf-8")
        return proc.write(data) >= 0
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self) -> None
```

Initialize the idle client without spawning the helper yet.

<details>
<summary>Code:</summary>

```python
def __init__(self) -> None:
        super().__init__(None)
        self._process: QProcess | None = None
        self._ready = False
        self._stdout_buf = bytearray()
        self._event_queue: deque[dict[str, Any]] = deque()
        self._draining = False

        self._ready_loop: QEventLoop | None = None
        self._freeze_loop: QEventLoop | None = None
        self._freeze_ok = False
        self._capture_loop: QEventLoop | None = None
        self._capture_result: dict[str, Any] | None = None
        self._on_hide_toggle: HideToggleCallback | None = None
```

</details>

### ⚙️ Method `clear_freeze`

```python
def clear_freeze(self) -> None
```

Ask the running helper to drop any stashed screen freeze.

<details>
<summary>Code:</summary>

```python
def clear_freeze(self) -> None:
        if self.is_ready():
            self._write_json({"cmd": "clear_freeze"})
```

</details>

### ⚙️ Method `ensure_ready`

```python
def ensure_ready(self, *, timeout_ms: int = _READY_TIMEOUT_MS) -> bool
```

Start the helper if needed and wait until it emits `ready`.

<details>
<summary>Code:</summary>

```python
def ensure_ready(self, *, timeout_ms: int = _READY_TIMEOUT_MS) -> bool:
        if self.is_ready():
            return True
        self.start()
        if self.is_ready():
            return True
        if self._process is None or self._process.state() == QProcess.ProcessState.NotRunning:
            return False

        loop = QEventLoop()
        self._ready_loop = loop
        timer = QTimer()
        timer.setSingleShot(True)
        timer.timeout.connect(loop.quit)
        timer.start(timeout_ms)
        try:
            loop.exec()
        finally:
            timer.stop()
            self._ready_loop = None
        return self.is_ready()
```

</details>

### ⚙️ Method `freeze`

```python
def freeze(self, *, timeout_ms: int = _FREEZE_TIMEOUT_MS) -> bool
```

Capture all monitors into the warm helper's RAM (~25 ms, no disk I/O).

<details>
<summary>Code:</summary>

```python
def freeze(self, *, timeout_ms: int = _FREEZE_TIMEOUT_MS) -> bool:
        if not self.is_ready():
            return False
        self._freeze_ok = False
        loop = QEventLoop()
        self._freeze_loop = loop
        timer = QTimer()
        timer.setSingleShot(True)
        timer.timeout.connect(loop.quit)
        timer.start(timeout_ms)
        if not self._write_json({"cmd": "freeze"}):
            timer.stop()
            self._freeze_loop = None
            return False
        try:
            loop.exec()
        finally:
            timer.stop()
            self._freeze_loop = None
        return self._freeze_ok
```

</details>

### ⚙️ Method `is_ready`

```python
def is_ready(self) -> bool
```

Return whether the persistent helper is running and ready for commands.

<details>
<summary>Code:</summary>

```python
def is_ready(self) -> bool:
        return self._process is not None and self._process.state() == QProcess.ProcessState.Running and self._ready
```

</details>

### ⚙️ Method `run_capture`

```python
def run_capture(self, payload: dict[str, Any], *, on_hide_toggle: HideToggleCallback | None = None, timeout_ms: int = _CAPTURE_TIMEOUT_MS) -> dict[str, Any]
```

Run one capture session in the isolated helper without blocking Qt events.

<details>
<summary>Code:</summary>

```python
def run_capture(
        self,
        payload: dict[str, Any],
        *,
        on_hide_toggle: HideToggleCallback | None = None,
        timeout_ms: int = _CAPTURE_TIMEOUT_MS,
    ) -> dict[str, Any]:
        if not self.ensure_ready():
            return {"ok": False, "cancelled": True, "detail": "Capture helper failed to start"}

        self._capture_result = None
        self._on_hide_toggle = on_hide_toggle
        loop = QEventLoop()
        self._capture_loop = loop
        timer = QTimer()
        timer.setSingleShot(True)
        timer.timeout.connect(loop.quit)
        timer.start(timeout_ms)
        try:
            if not self._write_json({"cmd": "capture", **payload}):
                return {"ok": False, "cancelled": True, "detail": "Failed to send capture command"}
            loop.exec()
        finally:
            timer.stop()
            self._capture_loop = None
            self._on_hide_toggle = None

        if self._capture_result is None:
            return {"ok": False, "cancelled": True, "detail": "Capture helper exited unexpectedly"}
        return self._capture_result
```

</details>

### ⚙️ Method `shutdown`

```python
def shutdown(self) -> None
```

Stop the persistent helper cleanly on tray exit.

<details>
<summary>Code:</summary>

```python
def shutdown(self) -> None:
        proc = self._process
        self._process = None
        self._ready = False
        self._stdout_buf.clear()
        self._event_queue.clear()
        self._quit_active_loops()
        if proc is None:
            return
        try:
            if proc.state() != QProcess.ProcessState.NotRunning:
                proc.write(b'{"cmd":"quit"}\n')
                proc.closeWriteChannel()
                if not proc.waitForFinished(_SHUTDOWN_WAIT_MS):
                    proc.terminate()
                    if not proc.waitForFinished(500):
                        proc.kill()
                        proc.waitForFinished(500)
        except RuntimeError:
            return
        finally:
            proc.deleteLater()
```

</details>

### ⚙️ Method `start`

```python
def start(self) -> None
```

Spawn the background helper process if it is not already running.

<details>
<summary>Code:</summary>

```python
def start(self) -> None:
        if self._process is not None and self._process.state() != QProcess.ProcessState.NotRunning:
            return
        self._reset_dead_process()
        proc = QProcess(self)
        env = QProcessEnvironment.systemEnvironment()
        env.insert(_CAPTURE_CHILD_ENV, "1")
        env.insert("PYTHONUNBUFFERED", "1")
        # Child is plain Qt Widgets; do not inherit the tray app Chromium flags.
        env.remove("QTWEBENGINE_CHROMIUM_FLAGS")
        env.remove("QTWEBENGINEPROCESS_PATH")
        proc.setProcessEnvironment(env)
        proc.readyReadStandardOutput.connect(self._on_ready_read_stdout)
        proc.finished.connect(self._on_process_finished)
        proc.errorOccurred.connect(self._on_process_error)
        self._process = proc
        self._ready = False
        self._stdout_buf.clear()
        self._event_queue.clear()
        proc.start(
            daemon_python_executable(),
            ["-m", "harrix_swiss_knife.screenshot.capture_process", "--daemon"],
        )
```

</details>

## 🏛️ Class `HideToggleCallback`

```python
class HideToggleCallback(Protocol)
```

Callback invoked when the helper toggles Show Harrix app mid-capture.

<details>
<summary>Code:</summary>

```python
class HideToggleCallback(Protocol):

    def __call__(self, *, hide: bool) -> tuple[list[int], list[list[int]]]:
        """Hide or restore parent Windows and return updated snap metadata."""
        ...
```

</details>

### ⚙️ Method `__call__`

```python
def __call__(self, *, hide: bool) -> tuple[list[int], list[list[int]]]
```

Hide or restore parent Windows and return updated snap metadata.

<details>
<summary>Code:</summary>

```python
def __call__(self, *, hide: bool) -> tuple[list[int], list[list[int]]]:
        ...
```

</details>

## 🔧 Function `daemon_python_executable`

```python
def daemon_python_executable() -> str
```

Return `pythonw.exe` next to `sys.executable` on Windows to avoid a console window.

<details>
<summary>Code:</summary>

```python
def daemon_python_executable() -> str:
    if sys.platform == "win32":
        pyw = Path(sys.executable).with_name("pythonw.exe")
        if pyw.is_file():
            return str(pyw)
    return sys.executable
```

</details>
