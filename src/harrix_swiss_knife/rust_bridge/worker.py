"""Long-lived Qt worker: JSON-lines TCP server for the Rust tray shell."""

from __future__ import annotations

import argparse
import json
import logging
import sys
from typing import TYPE_CHECKING, Any

from PySide6.QtCore import QObject, QTimer, Slot
from PySide6.QtNetwork import QHostAddress, QTcpServer, QTcpSocket
from PySide6.QtWidgets import QApplication

from harrix_swiss_knife.action_usage import list_recent_gui_action_names
from harrix_swiss_knife.config_model import (
    get_main_window_sort_mode,
    get_show_main_window_on_startup,
    get_ui_theme,
    set_main_window_sort_mode,
    set_show_main_window_on_startup,
    set_ui_theme,
)
from harrix_swiss_knife.fluent.theme import FluentTheme, ThemeMode
from harrix_swiss_knife.rust_bridge.catalog import build_action_index, build_catalog

if TYPE_CHECKING:
    from collections.abc import Callable, Mapping

    from harrix_swiss_knife.actions.common.base import ActionBase

logger = logging.getLogger(__name__)


class BridgeServer(QObject):
    """Accept TCP clients and dispatch catalog / run_action / shutdown."""

    def __init__(self, *, host: str, port: int, parent: QObject | None = None) -> None:
        """Listen on `host`:`port` and serve the action catalog over TCP."""
        super().__init__(parent)
        self._actions = build_action_index()
        self._server = QTcpServer(self)
        self._server.newConnection.connect(self._on_new_connection)
        address = QHostAddress.SpecialAddress.LocalHost if host in {"127.0.0.1", "localhost"} else QHostAddress(host)
        if not self._server.listen(address, port):
            msg = f"failed to listen on {host}:{port}: {self._server.errorString()}"
            raise RuntimeError(msg)
        _apply_fluent_theme(get_ui_theme())
        logger.info("rust_bridge listening on %s:%s (%s actions)", host, port, len(self._actions))

    @Slot()
    def _on_new_connection(self) -> None:
        while self._server.hasPendingConnections():
            socket = self._server.nextPendingConnection()
            if socket is None:
                continue
            _JsonLineSession(
                socket,
                actions=self._actions,
                on_shutdown=self._shutdown,
                parent=self,
            )

    def _shutdown(self) -> None:
        logger.info("rust_bridge shutdown requested")
        app = QApplication.instance()
        if app is not None:
            app.quit()


class _JsonLineSession(QObject):
    """One TCP client speaking newline-delimited JSON requests."""

    def __init__(
        self,
        socket: QTcpSocket,
        *,
        actions: Mapping[str, type[ActionBase]],
        on_shutdown: Callable[[], None],
        parent: QObject | None = None,
    ) -> None:
        """Attach line buffering and request dispatch to `socket`."""
        super().__init__(parent)
        self._socket = socket
        self._actions = actions
        self._on_shutdown = on_shutdown
        self._buffer = bytearray()
        socket.readyRead.connect(self._on_ready_read)
        socket.disconnected.connect(self.deleteLater)

    def _handle_line(self, raw: str) -> None:
        req_id: Any = None
        try:
            request = json.loads(raw)
            req_id = request.get("id")
            method = str(request.get("method") or "")
            params = request.get("params") or {}
            if method == "ping":
                self._reply(req_id, ok=True, result={"pong": True})
            elif method == "list_catalog":
                self._reply(req_id, ok=True, result=build_catalog())
            elif method == "get_prefs":
                self._reply(req_id, ok=True, result=_prefs_payload())
            elif method == "set_show_on_startup":
                set_show_main_window_on_startup(enabled=bool(params.get("enabled")))
                self._reply(req_id, ok=True, result=_prefs_payload())
            elif method == "set_ui_theme":
                theme = str(params.get("theme") or "light")
                set_ui_theme(theme=theme)
                _apply_fluent_theme(theme)
                self._reply(req_id, ok=True, result=_prefs_payload())
            elif method == "set_sort_mode":
                set_main_window_sort_mode(mode=str(params.get("mode") or "menu"))
                self._reply(req_id, ok=True, result=_prefs_payload())
            elif method == "list_recent":
                limit = int(params.get("limit") or 6)
                self._reply(req_id, ok=True, result={"ids": _recent_ids(limit=limit)})
            elif method == "show_usage_stats":
                class_name = str(params.get("id") or "") or None
                self._show_usage_stats(req_id, class_name)
            elif method == "run_action":
                action_id = str(params.get("id") or "")
                self._run_action(req_id, action_id, params if isinstance(params, dict) else {})
            elif method == "run_markdown_choice":
                self._run_markdown_choice(req_id, params if isinstance(params, dict) else {})
            elif method.startswith("icons_"):
                self._icons_call(req_id, method, params if isinstance(params, dict) else {})
            elif method == "shutdown":
                self._reply(req_id, ok=True, result={"bye": True})
                QTimer.singleShot(0, self._on_shutdown)
            else:
                self._reply(req_id, ok=False, error=f"unknown method: {method}")
        except Exception as exc:
            logger.exception("IPC request failed")
            self._reply(req_id, ok=False, error=str(exc))

    def _icons_call(self, req_id: Any, method: str, params: dict[str, Any]) -> None:
        """Dispatch Vector Icons IPC on the Qt thread (dialogs / file ops need it)."""

        def _invoke() -> None:
            try:
                from harrix_swiss_knife.rust_bridge import icons_api  # noqa: PLC0415

                if method == "icons_bootstrap":
                    result = icons_api.bootstrap()
                elif method == "icons_open":
                    result = icons_api.open_folder(str(params.get("path") or ""))
                elif method == "icons_refresh":
                    result = icons_api.refresh()
                elif method == "icons_snapshot":
                    result = icons_api.snapshot()
                elif method == "icons_set_prefs":
                    result = icons_api.set_ui_prefs(params)
                elif method == "icons_toggle_favorites":
                    ids = [str(item) for item in (params.get("ids") or [])]
                    result = icons_api.toggle_favorites(ids)
                elif method == "icons_delete":
                    ids = [str(item) for item in (params.get("ids") or [])]
                    result = icons_api.delete_families(ids)
                elif method == "icons_reveal":
                    result = icons_api.reveal_path(str(params.get("path") or ""))
                elif method == "icons_open_default":
                    result = icons_api.open_default(str(params.get("path") or ""))
                elif method == "icons_open_illustrator":
                    result = icons_api.open_illustrator(str(params.get("path") or ""))
                elif method == "icons_remember_selection":
                    ids = [str(item) for item in (params.get("ids") or [])]
                    result = icons_api.remember_selection(ids)
                elif method == "icons_launch_python":
                    result = icons_api.launch_python_window()
                elif method == "icons_pick_folder":
                    result = icons_api.pick_and_open_folder()
                elif method == "icons_pin_current":
                    result = icons_api.pin_current_folder()
                elif method == "icons_unpin_current":
                    result = icons_api.unpin_current_folder()
                elif method == "icons_manage_pinned":
                    result = icons_api.manage_pinned_folders()
                else:
                    self._reply(req_id, ok=False, error=f"unknown method: {method}")
                    return
                self._reply(req_id, ok=True, result=result)
            except Exception as exc:
                logger.exception("icons IPC %s failed", method)
                self._reply(req_id, ok=False, error=str(exc))

        QTimer.singleShot(0, _invoke)

    @Slot()
    def _on_ready_read(self) -> None:
        self._buffer.extend(bytes(self._socket.readAll().data()))
        while True:
            idx = self._buffer.find(b"\n")
            if idx < 0:
                break
            raw = bytes(self._buffer[:idx]).decode("utf-8", errors="replace").strip()
            del self._buffer[: idx + 1]
            if not raw:
                continue
            self._handle_line(raw)

    def _reply(self, req_id: Any, *, ok: bool, result: Any = None, error: str = "") -> None:
        payload: dict[str, Any] = {"id": req_id, "ok": ok}
        if ok:
            payload["result"] = result if result is not None else {}
        else:
            payload["error"] = error
            payload["result"] = {}
        data = (json.dumps(payload, ensure_ascii=False) + "\n").encode("utf-8")
        self._socket.write(data)
        self._socket.flush()

    def _run_action(self, req_id: Any, action_id: str, params: dict[str, Any] | None = None) -> None:
        """Run `action_id`, forwarding optional `image_paths`, `note`, and `ask_note`."""
        action_cls = self._actions.get(action_id)
        if action_cls is None:
            self._reply(req_id, ok=False, error=f"unknown action: {action_id}")
            return

        kwargs: dict[str, Any] = {}
        payload = params or {}
        image_paths = payload.get("image_paths")
        if image_paths:
            kwargs["image_paths"] = image_paths
        note = payload.get("note")
        if note:
            kwargs["note"] = note
        if payload.get("ask_note"):
            kwargs["ask_note"] = True

        def _invoke() -> None:
            try:
                if kwargs:
                    action_cls()(**kwargs)
                else:
                    action_cls()()
                self._reply(
                    req_id,
                    ok=True,
                    result={"id": action_id, "recent": _recent_ids(limit=12)},
                )
            except Exception as exc:
                logger.exception("run_action %s failed", action_id)
                self._reply(req_id, ok=False, error=str(exc))

        # Always hop onto the Qt event loop (socket slots are already on it, but keep explicit).
        QTimer.singleShot(0, _invoke)

    def _run_markdown_choice(self, req_id: Any, params: dict[str, Any]) -> None:
        """Run one New Markdown picker choice from the Rust Quick launcher."""
        title = str(params.get("title") or "")
        ai_screenshot = bool(params.get("ai_screenshot"))

        def _invoke() -> None:
            try:
                from harrix_swiss_knife.actions.markdown.new_markdown import OnNewMarkdown  # noqa: PLC0415

                OnNewMarkdown().execute_picker_choice(title, ai_screenshot=ai_screenshot)
                self._reply(req_id, ok=True, result={"title": title})
            except Exception as exc:
                logger.exception("run_markdown_choice %s failed", title)
                self._reply(req_id, ok=False, error=str(exc))

        QTimer.singleShot(0, _invoke)

    def _show_usage_stats(self, req_id: Any, class_name: str | None) -> None:
        def _invoke() -> None:
            try:
                from harrix_swiss_knife.actions.development.show_action_usage_stats import (  # noqa: PLC0415
                    open_action_usage_stats,
                )

                open_action_usage_stats(select_class_name=class_name)
                self._reply(req_id, ok=True, result={"id": class_name or ""})
            except Exception as exc:
                logger.exception("show_usage_stats failed")
                self._reply(req_id, ok=False, error=str(exc))

        QTimer.singleShot(0, _invoke)


def _apply_fluent_theme(theme: str) -> None:
    """Keep Qt FluentTheme in sync so action dialogs match the Commands window."""
    mode = ThemeMode.DARK if theme.strip().casefold() == "dark" else ThemeMode.LIGHT
    FluentTheme.instance().set_mode(mode, persist=False)


def _prefs_payload() -> dict[str, Any]:
    """Return Commands-window prefs shared with the Rust shell."""
    return {
        "show_on_startup": get_show_main_window_on_startup(),
        "ui_theme": get_ui_theme(),
        "sort_mode": get_main_window_sort_mode(),
    }


def _recent_ids(*, limit: int) -> list[str]:
    """Return recent GUI action class names for the Commands Recent strip."""
    return list_recent_gui_action_names(limit=max(1, limit))


def main(argv: list[str] | None = None) -> int:
    """Start QApplication + TCP bridge (no tray, no Commands window)."""
    parser = argparse.ArgumentParser(prog="harrix_swiss_knife.rust_bridge")
    parser.add_argument("--host", default="127.0.0.1")
    parser.add_argument("--port", type=int, required=True)
    args = parser.parse_args(argv)

    logging.basicConfig(
        level=logging.INFO,
        format="%(asctime)s %(levelname)s [rust_bridge] %(message)s",
    )

    app = QApplication.instance()
    if app is None:
        app = QApplication(sys.argv)
    app.setQuitOnLastWindowClosed(False)

    BridgeServer(host=args.host, port=args.port, parent=app)
    return int(app.exec())


if __name__ == "__main__":
    raise SystemExit(main())
