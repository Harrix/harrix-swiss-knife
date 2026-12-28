# Harrix Swiss Knife — Rust tray experiment

Native shell: **Rust** owns the system tray, global hotkeys, and GPUI app Windows. Catalog `On*` actions run in-process (no Python worker for the tray path).

## Requirements

- Rust toolchain (stable; edition 2021)
- Windows (tray, hotkeys, and window helpers are Windows-first)

## Run

From the repository root:

```powershell
cd rust
cargo run -p hsk-app
```

This starts `hsk_tray`.

### Environment overrides

| Variable | Purpose |
| --- | --- |
| `HSK_ROOT` | Repository root (auto-detected from `Cargo.toml` / `pyproject.toml` when unset) |

## Behaviour

- Left-click tray → show the GPUI Commands window (sidebar + search + cards)
- Right-click tray → GPUI Fluent tray menu with nested groups / actions (same catalog as Python)
- Search / click a card (or a tray menu item) to run a native action
- Global hotkeys from `config.json` `hotkeys[]` (Quick launcher, screenshots, Quick paste, …)
- App Windows hide on close and reopen with state (trackers, Icons, Git commit, Maintenance, Quick paste, …)
- **Quit** stops the Rust process
- Second `hsk_tray` launch activates the existing instance
- Classic `python src/harrix_swiss_knife/main.py` tray remains available as the non-experiment path

## Crates

| Crate | Role |
| --- | --- |
| `hsk-win` | Win32 tray, hotkeys, single-instance, window helpers |
| `hsk-app` | Binary `hsk_tray`: GPUI UI and native catalog actions |

UI stack: public [`gpui-kit`](https://crates.io/crates/gpui-kit) 1.x (same family as rustyfiles; no vendored `gpui-pre-windows` fork in this experiment).

## Follow-ups

- Tray submenu flicker / hover geometry polish (`PROMPT_tray_menu_submenu_flicker.md`)
- Fluent card grid / per-app deep parity (Finance auto-save, Fitness chart styles, Icons extras, …)
