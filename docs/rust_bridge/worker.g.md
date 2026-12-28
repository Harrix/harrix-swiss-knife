---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `worker.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `BridgeServer`](#%EF%B8%8F-class-bridgeserver)
  - [⚙️ Method `__init__`](#%EF%B8%8F-method-__init__)
- [🔧 Function `main`](#-function-main)

</details>

## 🏛️ Class `BridgeServer`

```python
class BridgeServer(QObject)
```

Accept TCP clients and dispatch catalog / run_action / shutdown.

<details>
<summary>Code:</summary>

```python
class BridgeServer(QObject):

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
```

</details>

### ⚙️ Method `__init__`

```python
def __init__(self, *, host: str, port: int, parent: QObject | None = None) -> None
```

Listen on `host`:`port` and serve the action catalog over TCP.

<details>
<summary>Code:</summary>

```python
def __init__(self, *, host: str, port: int, parent: QObject | None = None) -> None:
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
```

</details>

## 🔧 Function `main`

```python
def main(argv: list[str] | None = None) -> int
```

Start QApplication + TCP bridge (no tray, no Commands window).

<details>
<summary>Code:</summary>

```python
def main(argv: list[str] | None = None) -> int:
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
```

</details>
