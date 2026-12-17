# Harrix Swiss Knife — Rust tray experiment

Hybrid shell: **Rust** owns the system tray and a GPUI Commands window; a long-lived **Python** worker still runs existing `On*` actions over local JSON-lines TCP.

## Requirements

- Rust toolchain (stable; edition 2021)
- Project venv with Harrix Swiss Knife installed editable (`.venv`)
- Windows (tray + worker path are Windows-first)

## Run

From the repository root:

```powershell
cd rust
cargo run -p hsk-app
```

This starts `hsk_tray`, which spawns:

```text
.venv\Scripts\python.exe -m harrix_swiss_knife.rust_bridge --host 127.0.0.1 --port <ephemeral>
```

### Environment overrides

| Variable | Purpose |
| --- | --- |
| `HSK_ROOT` | Repository root (auto-detected from `Cargo.toml` / `pyproject.toml` when unset) |
| `HSK_PYTHON` | Python interpreter for the worker (default: `.venv\Scripts\python.exe`) |

## Behaviour

- Left-click tray → show the GPUI Commands window (sidebar + search + cards)
- Right-click tray → native menu with nested groups / actions (same catalog as Python)
- Search / click a card (or a tray menu item) to run an action (IPC → Python `On*`)
- **Quit** stops the Rust process and asks the Python worker to shut down
- Second `hsk_tray` launch activates the existing instance
- Classic `python src/harrix_swiss_knife/main.py` tray remains available as the non-experiment path

## Crates

| Crate | Role |
| --- | --- |
| `hsk-win` | Win32 tray + single-instance activate port |
| `hsk-app` | Binary `hsk_tray`: GPUI UI, worker lifecycle, IPC client |

UI stack: public [`gpui-kit`](https://crates.io/crates/gpui-kit) 1.x (same family as rustyfiles; no vendored `gpui-pre-windows` fork in this experiment).

## Follow-ups (not in v1)

- Nested tray menu from catalog
- Global hotkeys from `config.json`
- Hide-on-close window residency polish / Fluent card grid parity
