"""`python -m harrix_swiss_knife.rust_bridge` entry."""

from __future__ import annotations

from harrix_swiss_knife.rust_bridge.worker import main

if __name__ == "__main__":
    raise SystemExit(main())
