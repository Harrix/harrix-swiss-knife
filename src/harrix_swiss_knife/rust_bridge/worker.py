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

from harrix_swiss_knife.config_model import (
    get_main_window_sort_mode,
    get_show_main_window_on_startup,
    get_ui_theme,
    set_main_window_sort_mode,
    set_show_main_window_on_startup,
    set_ui_theme,
)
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
                set_ui_theme(theme=str(params.get("theme") or "light"))
                self._reply(req_id, ok=True, result=_prefs_payload())
            elif method == "set_sort_mode":
                set_main_window_sort_mode(mode=str(params.get("mode") or "menu"))
                self._reply(req_id, ok=True, result=_prefs_payload())
            elif method == "run_action":
                action_id = str(params.get("id") or "")
                self._run_action(req_id, action_id)
            elif method == "shutdown":
                self._reply(req_id, ok=True, result={"bye": True})
                QTimer.singleShot(0, self._on_shutdown)
            else:
                self._reply(req_id, ok=False, error=f"unknown method: {method}")
        except Exception as exc:
            logger.exception("IPC request failed")
            self._reply(req_id, ok=False, error=str(exc))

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

    def _run_action(self, req_id: Any, action_id: str) -> None:
        action_cls = self._actions.get(action_id)
        if action_cls is None:
            self._reply(req_id, ok=False, error=f"unknown action: {action_id}")
            return

        def _invoke() -> None:
            try:
                action_cls()()
                self._reply(req_id, ok=True, result={"id": action_id})
            except Exception as exc:
                logger.exception("run_action %s failed", action_id)
                self._reply(req_id, ok=False, error=str(exc))

        # Always hop onto the Qt event loop (socket slots are already on it, but keep explicit).
        QTimer.singleShot(0, _invoke)


def _prefs_payload() -> dict[str, Any]:
    """Return Commands-window prefs shared with the Rust shell."""
    return {
        "show_on_startup": get_show_main_window_on_startup(),
        "ui_theme": get_ui_theme(),
        "sort_mode": get_main_window_sort_mode(),
    }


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
