"""Isolated Qt process for region selection / screenshot capture.

Persistent daemon mode (default used by the tray app)::

    Python -m harrix_swiss_knife.screenshot.capture_process --daemon

Line-delimited JSON on stdin/stdout keeps one warm `QApplication` alive for the
lifetime of Harrix Swiss Knife so every capture opens instantaneously (~30 ms)
without cold-starting Python/PySide6 or writing full-screen PNGs to disk, while
remaining completely isolated from the tray app's modal dialogs.

Commands on stdin (one JSON object per line)::

    {`cmd`: `freeze`}
    {`cmd`: `clear_freeze`}
    {`cmd`: `capture`, `mode`: `image` | `rect`, `with_controls`: true,
     `hide_app`: false, `show_preview`: true, `ocr_translate`: false,
     `use_pending_freeze`: true, `out_image`: "<path.bmp>",
     `exclude_hwnds`: [], `extra_window_rects`: [[x, y, w, h], …]}
    {`cmd`: `resume`, `exclude_hwnds`: [], `extra_window_rects`: []}
    {`cmd`: `quit`}

Events on stdout (one JSON object per line)::

    {`event`: `ready`}
    {`event`: `frozen`, `OK`: true}
    {`event`: `set_hide_app`, `hide`: true}
    {`event`: `done`, `OK`: true, `cancelled`: false, `ocr_translate`: false,
     `clipboard_only`: false, `rect`: {`x`: 0, `y`: 0, `w`: 10, `h`: 10} | null}

"""

from __future__ import annotations

import json
import sys
import threading
from pathlib import Path
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from typing import TextIO

    from PySide6.QtCore import QRect

_RESUME_TIMEOUT_MS = 5000


def _parse_extra_rects(raw: object) -> list[QRect]:
    """Decode `[[x, y, w, h], ...]` from JSON into valid `QRect` instances."""
    from PySide6.QtCore import QRect  # noqa: PLC0415

    if not isinstance(raw, list):
        return []
    rects: list[QRect] = []
    for item in raw:
        if not isinstance(item, list) or len(item) != 4:  # noqa: PLR2004
            continue
        try:
            rect = QRect(int(item[0]), int(item[1]), int(item[2]), int(item[3]))
        except (TypeError, ValueError):
            continue
        if rect.isValid() and not rect.isEmpty():
            rects.append(rect)
    return rects


def _parse_hwnds(raw: object) -> list[int]:
    if not isinstance(raw, list):
        return []
    handles: list[int] = []
    for item in raw:
        try:
            value = int(item)
        except (TypeError, ValueError):
            continue
        if value:
            handles.append(value)
    return handles


def _run_daemon() -> int:
    """Keep a single warm Qt process serving capture commands over JSON lines."""
    protocol_out: TextIO = sys.stdout
    # Never let stray library prints corrupt the JSON-line protocol on stdout.
    sys.stdout = sys.stderr
    write_lock = threading.Lock()

    def send(message: dict[str, Any]) -> None:
        line = json.dumps(message) + "\n"
        with write_lock:
            try:
                protocol_out.write(line)
                protocol_out.flush()
            except OSError:
                return

    from PySide6.QtCore import QEventLoop, QObject, Qt, QTimer, Signal  # noqa: PLC0415
    from PySide6.QtWidgets import QApplication, QDialog  # noqa: PLC0415

    from harrix_swiss_knife.screenshot import capture as capture_mod  # noqa: PLC0415
    from harrix_swiss_knife.screenshot.region_overlay import (  # noqa: PLC0415
        RESULT_TOGGLE_ARRANGE,
        RESULT_TOGGLE_KEEP_WINDOWS,
        RegionOverlay,
    )
    from harrix_swiss_knife.screenshot.shutter_button import ArrangeModeDialog  # noqa: PLC0415
    from harrix_swiss_knife.screenshot.shutter_sound import (  # noqa: PLC0415
        play_screenshot_shutter_sound,
        preload_screenshot_shutter_sound,
    )
    from harrix_swiss_knife.screenshot.window_rects import list_snappable_window_rects  # noqa: PLC0415

    QApplication.setHighDpiScaleFactorRoundingPolicy(Qt.HighDpiScaleFactorRoundingPolicy.PassThrough)
    existing = QApplication.instance()
    if existing is None:
        # Distinct from the tray app so OpenGL / Chromium state never collide.
        QApplication.setAttribute(Qt.ApplicationAttribute.AA_ShareOpenGLContexts, on=True)
        app = QApplication(sys.argv[:1])
        app.setApplicationName("HarrixSwissKnifeCapture")
        app.setOrganizationName("Harrix")
    elif isinstance(existing, QApplication):
        app = existing
    else:
        send({"event": "error", "detail": "QApplication.instance() is not a QApplication"})
        return 1
    app.setQuitOnLastWindowClosed(False)
    preload_screenshot_shutter_sound()

    class _Controller(QObject):
        command_received = Signal(object)
        eof_received = Signal()

        def __init__(self) -> None:
            super().__init__()
            self._resume_loop: QEventLoop | None = None
            self._resume_payload: dict[str, Any] | None = None
            self.command_received.connect(self._on_command, Qt.ConnectionType.QueuedConnection)
            self.eof_received.connect(self._on_eof, Qt.ConnectionType.QueuedConnection)

        def _on_command(self, payload: object) -> None:
            if not isinstance(payload, dict):
                return
            cmd = str(payload.get("cmd") or "")
            if cmd == "quit":
                self._finish_resume(None)
                app.quit()
                return
            if cmd == "resume":
                self._finish_resume(payload)
                return
            if cmd == "freeze":
                ok = capture_mod.prepare_capture_long_press_freeze()
                send({"event": "frozen", "ok": ok})
                return
            if cmd == "clear_freeze":
                capture_mod.clear_pending_screen_freeze()
                return
            if cmd == "capture":
                self._handle_capture(payload)

        def _on_eof(self) -> None:
            self._finish_resume(None)
            app.quit()

        def _finish_resume(self, payload: dict[str, Any] | None) -> None:
            self._resume_payload = payload
            loop = self._resume_loop
            if loop is not None and loop.isRunning():
                loop.quit()

        def _request_parent_hide_toggle(self, *, hide: bool) -> dict[str, Any] | None:
            loop = QEventLoop()
            self._resume_loop = loop
            self._resume_payload = None
            timer = QTimer()
            timer.setSingleShot(True)
            timer.timeout.connect(loop.quit)
            timer.start(_RESUME_TIMEOUT_MS)
            send({"event": "set_hide_app", "hide": hide})
            try:
                loop.exec()
            finally:
                timer.stop()
                self._resume_loop = None
            return self._resume_payload

        def _handle_capture(self, data: dict[str, Any]) -> None:
            mode = str(data.get("mode") or "image")
            with_controls = bool(data.get("with_controls", True))
            hide_app = bool(data.get("hide_app", False))
            show_preview = bool(data.get("show_preview", True))
            ocr_translate = bool(data.get("ocr_translate", False))
            use_pending_freeze = bool(data.get("use_pending_freeze", not hide_app))
            out_image_raw = data.get("out_image")
            freeze_dir_raw = data.get("freeze_dir")
            exclude_hwnds = _parse_hwnds(data.get("exclude_hwnds"))
            extra_rects = _parse_extra_rects(data.get("extra_window_rects"))

            if isinstance(freeze_dir_raw, str) and freeze_dir_raw.strip():
                loaded = capture_mod.load_freeze_dir(Path(freeze_dir_raw))
                if loaded is not None:
                    capture_mod.set_pending_screen_freeze(loaded[0], loaded[1])
                    use_pending_freeze = True

            result: dict[str, Any] = {
                "event": "done",
                "ok": True,
                "cancelled": True,
                "ocr_translate": ocr_translate,
                "clipboard_only": not show_preview and not ocr_translate,
                "hide_app": hide_app,
                "rect": None,
            }
            adjust_mode = False
            guides_mode = False
            clipboard_only = not show_preview and not ocr_translate
            select_rect_only = mode == "rect"

            try:
                while True:
                    window_rects = list_snappable_window_rects(
                        exclude_hwnds=exclude_hwnds,
                        extra_preferred=() if hide_app else extra_rects,
                    )
                    grabs, geometry = capture_mod._grabs_for_overlay_pass(  # noqa: SLF001
                        use_pending=use_pending_freeze and not hide_app,
                    )
                    use_pending_freeze = False
                    if not grabs:
                        break

                    overlay = RegionOverlay(
                        grabs[0].pixmap,
                        geometry,
                        screen_grabs=grabs,
                        with_shutter_controls=with_controls,
                        window_rects=window_rects,
                        keep_windows=not hide_app,
                        clipboard_only=True if select_rect_only else clipboard_only,
                        ocr_translate=False if select_rect_only else ocr_translate,
                        select_rect_only=select_rect_only,
                        adjust_mode=adjust_mode,
                        guides_mode=guides_mode,
                        allow_keep_windows=True,
                    )
                    code = overlay.exec()
                    adjust_mode = overlay.adjust_mode
                    guides_mode = overlay.guides_mode
                    if not select_rect_only:
                        clipboard_only = overlay.clipboard_only
                        ocr_translate = overlay.ocr_translate
                        result["ocr_translate"] = ocr_translate
                        result["clipboard_only"] = clipboard_only

                    if code == int(QDialog.DialogCode.Accepted):
                        if select_rect_only:
                            rect = overlay.selected_rect
                            if rect is not None and not rect.isEmpty():
                                result["cancelled"] = False
                                result["rect"] = {
                                    "x": rect.x(),
                                    "y": rect.y(),
                                    "w": rect.width(),
                                    "h": rect.height(),
                                }
                            break
                        image = overlay.cropped_image
                        if image is None or image.isNull():
                            break
                        if not isinstance(out_image_raw, str) or not out_image_raw.strip():
                            result["ok"] = False
                            result["detail"] = "Missing out_image path"
                            break
                        out_path = Path(out_image_raw)
                        out_path.parent.mkdir(parents=True, exist_ok=True)
                        if not image.save(str(out_path)):
                            result["ok"] = False
                            result["detail"] = f"Failed to write {out_path}"
                            break
                        play_screenshot_shutter_sound()
                        result["cancelled"] = False
                        break

                    if code == RESULT_TOGGLE_KEEP_WINDOWS:
                        hide_app = not overlay.keep_windows
                        result["hide_app"] = hide_app
                        reply = self._request_parent_hide_toggle(hide=hide_app)
                        if isinstance(reply, dict):
                            exclude_hwnds = _parse_hwnds(reply.get("exclude_hwnds"))
                            extra_rects = _parse_extra_rects(reply.get("extra_window_rects"))
                        continue

                    if code != RESULT_TOGGLE_ARRANGE:
                        break

                    arrange = ArrangeModeDialog()
                    if arrange.exec() != int(QDialog.DialogCode.Accepted):
                        break
                    capture_mod._wait_ms(capture_mod._HIDE_SETTLE_MS)  # noqa: SLF001
            except Exception as exc:
                result["ok"] = False
                result["cancelled"] = True
                result["detail"] = str(exc)
            finally:
                # Never leave a stale freeze behind after a capture finishes.
                capture_mod.clear_pending_screen_freeze()

            send(result)

    controller = _Controller()

    def _stdin_reader() -> None:
        try:
            for raw_line in sys.stdin:
                text = raw_line.strip()
                if not text:
                    continue
                try:
                    parsed = json.loads(text)
                except json.JSONDecodeError:
                    continue
                controller.command_received.emit(parsed)
        finally:
            controller.eof_received.emit()

    reader = threading.Thread(target=_stdin_reader, name="hsk-capture-stdin", daemon=True)
    reader.start()

    send({"event": "ready"})
    return int(app.exec())


def _run_oneshot() -> int:
    """Read a single capture request from stdin and print the result as JSON."""
    try:
        raw = sys.stdin.read()
        data = json.loads(raw) if raw.strip() else {}
    except json.JSONDecodeError as exc:
        json.dump({"ok": False, "cancelled": True, "detail": f"Invalid capture payload: {exc}"}, sys.stdout)
        return 1
    if not isinstance(data, dict):
        json.dump({"ok": False, "cancelled": True, "detail": "Capture payload must be a JSON object"}, sys.stdout)
        return 1

    from PySide6.QtCore import Qt  # noqa: PLC0415
    from PySide6.QtWidgets import QApplication  # noqa: PLC0415

    from harrix_swiss_knife.screenshot import capture as capture_mod  # noqa: PLC0415

    QApplication.setHighDpiScaleFactorRoundingPolicy(Qt.HighDpiScaleFactorRoundingPolicy.PassThrough)
    existing = QApplication.instance()
    created_app = existing is None
    if created_app:
        QApplication.setAttribute(Qt.ApplicationAttribute.AA_ShareOpenGLContexts, on=True)
        app = QApplication(sys.argv[:1])
        app.setApplicationName("HarrixSwissKnifeCapture")
        app.setOrganizationName("Harrix")
    elif isinstance(existing, QApplication):
        app = existing
    else:
        json.dump(
            {"ok": False, "cancelled": True, "detail": "QApplication.instance() is not a QApplication"},
            sys.stdout,
        )
        return 1

    mode = str(data.get("mode") or "image")
    with_controls = bool(data.get("with_controls", True))
    show_preview = bool(data.get("show_preview", True))
    ocr_translate = bool(data.get("ocr_translate", False))
    freeze_dir_raw = data.get("freeze_dir")
    out_image_raw = data.get("out_image")

    freeze_dir = Path(str(freeze_dir_raw)) if isinstance(freeze_dir_raw, str) and freeze_dir_raw.strip() else None
    loaded_freeze = False
    if freeze_dir is not None:
        loaded = capture_mod.load_freeze_dir(freeze_dir)
        if loaded is not None:
            capture_mod.set_pending_screen_freeze(loaded[0], loaded[1])
            loaded_freeze = True

    session = capture_mod._HideSession(  # noqa: SLF001
        hide_app=not loaded_freeze,
        show_preview=show_preview and not ocr_translate,
        ocr_translate=ocr_translate,
    )

    result: dict[str, Any] = {
        "ok": True,
        "cancelled": True,
        "ocr_translate": False,
        "clipboard_only": not show_preview and not ocr_translate,
        "rect": None,
    }
    try:
        if mode == "rect":
            rect = capture_mod._select_loop_local(with_controls=with_controls, session=session)  # noqa: SLF001
            if rect is not None and not rect.isEmpty():
                result["cancelled"] = False
                result["rect"] = {"x": rect.x(), "y": rect.y(), "w": rect.width(), "h": rect.height()}
        else:
            image = capture_mod._capture_loop_local(with_controls=with_controls, session=session)  # noqa: SLF001
            result["ocr_translate"] = session.ocr_translate
            result["clipboard_only"] = not session.show_preview and not session.ocr_translate
            if image is not None and not image.isNull():
                if not isinstance(out_image_raw, str) or not out_image_raw.strip():
                    result = {"ok": False, "cancelled": True, "detail": "Missing out_image path"}
                else:
                    out_path = Path(out_image_raw)
                    out_path.parent.mkdir(parents=True, exist_ok=True)
                    if not image.save(str(out_path)):
                        result = {"ok": False, "cancelled": True, "detail": f"Failed to write {out_path}"}
                    else:
                        result["cancelled"] = False
    except Exception as exc:
        result = {"ok": False, "cancelled": True, "detail": str(exc)}
    finally:
        if created_app:
            app.quit()

    json.dump(result, sys.stdout)
    return 0 if result.get("ok") else 1


def main(argv: list[str] | None = None) -> int:
    """Entry point for daemon (`--daemon`) and legacy one-shot capture modes."""
    args = sys.argv[1:] if argv is None else list(argv)
    if "--daemon" in args:
        return _run_daemon()
    return _run_oneshot()


if __name__ == "__main__":
    raise SystemExit(main())
