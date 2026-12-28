"""IPC bridge so the Rust tray / Commands shell can run existing On* actions."""

from __future__ import annotations

from harrix_swiss_knife.rust_bridge.worker import main

__all__ = ["main"]
