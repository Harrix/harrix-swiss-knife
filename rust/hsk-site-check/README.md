# hsk-site-check

Standalone Windows tool that reproduces the factual report from Harrix Swiss Knife
`OnCheckSiteBlocking` (DNS, TCP, TLS, HTTP, traceroute, Cloudflare vs origin).
No HSK install, config, or AI.

Default URL: `https://harrix.dev/`

## Build

Requires [Rust](https://rustup.rs/) (stable).

```powershell
cd rust/hsk-site-check
cargo build --release
```

EXE: `target/release/hsk-site-check.exe`

Copy that file to another PC; no install and no config are needed.

## Run

```powershell
# GUI (double-click or no args)
.\target\release\hsk-site-check.exe

# CLI report to stdout
.\target\release\hsk-site-check.exe https://harrix.dev/
.\target\release\hsk-site-check.exe --cli https://example.com/
```

GUI: enter URL → **Check** → read report → **Copy** or **Save**.

## Tests

```powershell
cargo test
```

Offline unit tests mirror the Python suite in `tests/test_check_site_blocking.py`.
