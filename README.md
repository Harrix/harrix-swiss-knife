# Harrix Swiss Knife

![Featured image](https://raw.githubusercontent.com/Harrix/harrix-swiss-knife/refs/heads/main/img/featured-image.svg)

🤖 Python application for automating personal tasks in Windows.

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [✨ Features](#-features)
- [📋 List of commands](#-list-of-commands)
- [🛠️ Deploy on an empty machine (Windows)](#️-deploy-on-an-empty-machine-windows)
  - [Prerequisites](#prerequisites)
  - [Quick install (online)](#quick-install-online)
  - [Uninstall](#uninstall)
  - [Offline install (local bundle)](#offline-install-local-bundle)
  - [Installation steps (manual)](#installation-steps-manual)
  - [Running from command line](#running-from-command-line)
- [💻 CLI commands](#-cli-commands)
  - [`hsk md`](#hsk-md)
  - [`hsk py`](#hsk-py)
  - [`hsk rust`](#hsk-rust)
  - [`hsk android`](#hsk-android)
  - [`hsk vscode`](#hsk-vscode)
  - [`hsk site`](#hsk-site)
  - [`hsk file` / `hsk text`](#hsk-file--hsk-text)
  - [`hsk dev`](#hsk-dev)
- [⚙️ Development](#️-development)
- [🔗 Create a shortcut](#-create-a-shortcut)
- [📄 License](#-license)
- [👤 Author](#-author)

</details>

This is a **personal** project tailored to **specific personal** tasks.

![GitHub](https://img.shields.io/badge/GitHub-harrix--swiss--knife-blue?logo=github) ![GitHub](https://img.shields.io/github/license/Harrix/harrix-swiss-knife)

GitHub: <https://github.com/Harrix/harrix-swiss-knife>

Documentation: [docs](https://github.com/Harrix/harrix-swiss-knife/blob/main/docs/index.g.md)

This project provides a Windows application with a system tray context menu, featuring mini-programs designed to automate specific personal tasks:

![Screenshot](https://raw.githubusercontent.com/Harrix/harrix-swiss-knife/refs/heads/main/img/screenshot.png)

_Figure 1: Screenshot_

## ✨ Features

- 🖼️ **Image Processing** - Optimize, resize, convert images with advanced compression
- 📁 **File Operations** - Batch file management, archive extraction, folder organization
- 📝 **Markdown Tools** - Document processing, TOC generation, content formatting
- 🐍 **Python Development** - Project setup, code formatting, PyPI publishing
- 🖥️ **System Tray Integration** - Quick access through Windows system tray menu
- ⚡ **Personal Automation** - Custom workflows tailored for specific tasks

## 📋 List of commands

- **Android**
  - 📷 Backup Quest screenshots… ꟲᴸᴵ
  - 🎮 Beat Saber saves… ꟲᴸᴵ
  - 📱 ★ Build Android APK in … ꟲᴸᴵ
  - 🔬 Check Android code in … ꟲᴸᴵ
  - ✨ Format Android code in … ꟲᴸᴵ
  - 📥 Install / Update JDK and Android SDK ꟲᴸᴵ
- **Dev**
  - ℹ️ About
  - 🚀 Add to Windows autostart
  - 🚀 Build installer EXEs ꟲᴸᴵ
  - 🧹 Clear temp folder
  - 🔗 Create desktop shortcut
  - ⬇️ Download ffmpeg, avifenc, avifdec
  - 🧩 Fluent widget gallery
  - ⌨️ Install CLI (hsk on PATH) ꟲᴸᴵ
  - ⚙️ Open `config.json`
  - 📁 Set up data-for-hsk ꟲᴸᴵ
  - ⚙️ Settings Editor
  - 📊 Show action usage stats ꟲᴸᴵ
  - 📌 Sync Quick Access folders to Total Commander
  - 📦 Transfer private data ꟲᴸᴵ
  - 🗑️ Uninstall Harrix Swiss Knife…
  - ⬆️ ★ Update Harrix Swiss Knife from GitHub…
  - ⬇️ Update Lucide icons
  - 📥 Update Node.js
  - 📥 Update uv
  - 📦 Update/Install global NPM packages
  - 📦 Upgrade packages (uv)
  - 📋 View recent action logs
- **File operations**
  - 🎵 Check MusicBee playlists
  - ✅ Check featured_image in all folders
  - ✅ Check featured_image in …
  - 🧽 Clean temporary files
  - 🛑 Close all Adobe apps
  - 🤖 ★ Combine files for AI…
  - ↩️ Discard uncommitted Git changes in … ꟲᴸᴵ
  - 📦 Extract ZIP archives in …
  - 🔀 Flip slashes
  - 🎯 Git commit message…
  - 📄 List files in …
  - 📄 List files in … (ignore hidden folders)
  - 📄 List files in … (only current folder)
  - 🔒 Lock disks (BitLocker)
  - 🗂️ Move and flatten files in …
  - 🏷️ Name Git commit with AI…
  - 📄 PDF: shrink for bottom margin…
  - 🗑️ Remove empty folders in …
  - 📚 Rename FB2, Epub, PDF files in …
  - 📅 Rename date in filenames DD.MM.YYYY → YYYY.MM.DD in …
  - 📝 Rename files by mapping in …
  - 🖲️ Rename largest images to featured_image in …
  - 🔖 Sync Chrome and Yandex bookmarks
  - ├ Tree view in …
  - ├ Tree view in … (ignore hidden folders)
- **Icons**
  - 💎 Beautify and optimize icons
  - 🚧 Check images
- **Images**
  - 💬 Ask AI…
  - 📸 Open photos in image viewer
  - 📊 Recognize table (AI)…
  - 🤖 Recognize text (AI)…
  - 🔤 Recognize text (OCR, local)…
  - 🚀 ★ Optimize images
  - 🔝 Optimize images (high quality)
  - ⬆️ Optimize images in … and replace
  - 🖼️ Optimize one image in …
  - ↔️ ★ Resize and optimize images…
  - 🖼️ Convert AVIF to JPG…
  - 🖼️ Convert AVIF to PNG…
  - 🎥 Convert MP4 to GIF…
  - 🧹 Clear folders `images` and `optimized_images`
  - 📂 Open folder `images`
  - 📂 Open folder `optimized_images`
  - 🚀 Optimize image from clipboard
  - 🚀 Optimize image from clipboard as …
  - 🎥 Record region
  - 📷 Screenshot region
  - 📷 Screenshot region (OCR + translate)
  - 📷 Screenshot region (clipboard)
- **Markdown**
  - 📝 ★ New Markdown… ꟲᴸᴵ
  - 🎬 Get a list of movies, books for web…
  - 👈 Heading level: Decrease…
  - 👉 Heading level: Increase…
  - 🏷️ Append YAML tag in …
  - 💎 ★ Beautify MD and regenerate `.g.md` in … ꟲᴸᴵ
  - 💎 Beautify MD in … ꟲᴸᴵ
  - 🚧 Check MD in … ꟲᴸᴵ
  - 📥 Download images in …
  - ❞ Fix MD with quotes in …
  - 📑 Generate a short version with only TOC in …
  - 📋 Get set variables from YAML in …
  - 📁 Move MD into named folders in …
  - 🖼️ Optimize images in MD in … ꟲᴸᴵ
  - 🖼️ ★ Optimize selected images in …
  - 📜 Regenerate `.g.md` in … ꟲᴸᴵ
  - 📶 Sort sections in …
- **Python**
  - 🚧 Full PY check all projects ꟲᴸᴵ
  - 🚧 Full PY check in … ꟲᴸᴵ
  - 🚧 Harrix PY check in … ꟲᴸᴵ
  - 🐍 New uv library in …
  - 📓 New uv notebook in …
  - 🐍 New uv project in …
  - ⚡ Publish Python library to PyPI in …
  - 🌟 Ruff sort, ruff format, sort PY in … ꟲᴸᴵ
  - 🌟 ★ Ruff sort, ruff format, sort, make docs PY in … ꟲᴸᴵ
- **Rust**
  - 📚 Build Rust docs in … ꟲᴸᴵ
  - 🔬 Check Rust code in … ꟲᴸᴵ
  - 🔬 Check all Rust projects ꟲᴸᴵ
  - ✨ Format Rust code in … ꟲᴸᴵ
  - 🦀 New cargo library in …
  - 🦀 New cargo project in …
- **Site**
  - 📦 Add site content submodule… ꟲᴸᴵ
  - 🔍 Check why a site is blocked… ꟲᴸᴵ
  - 🔗 Fix site article link titles in … ꟲᴸᴵ
  - 🌐 Generate static site…
  - ⬇️ Pull site submodules ꟲᴸᴵ
  - ✂️ Slice HTML template… ꟲᴸᴵ
- **Text**
  - 📖 Add Russian word forms with AI…
  - 🤖 Fix text with AI from clipboard
  - 🤖 Fix text with AI… ꟲᴸᴵ
  - ✍️ Rewrite text with AI…
  - 🎙️ Speech to text with AI…
- **VS Code**
  - 💾 ★ Backup Cursor AI… ꟲᴸᴵ
  - 🔬 Check VS Code extension ꟲᴸᴵ
  - ✨ Format VS Code extension ꟲᴸᴵ
  - 🔄 Sync Harrix Notes Explorer public repo ꟲᴸᴵ
  - 🔄 Sync Saved Commands between editors… ꟲᴸᴵ
  - 📦 ★ Update/install Harrix Notes Explorer extension for VS Code… ꟲᴸᴵ
- 🎮 Beat Saber tracker
- 🗂️ Commands
- 💰 Finance tracker
- 🏃🏻 Fitness tracker
- 🍔 Food tracker
- 📌 Git commit ꟲᴸᴵ
- ✅ Habit tracker
- 🛠️ Maintenance checklist ꟲᴸᴵ
- ⚡ Quick launcher
- 📋 Quick paste
- 🎨 Vector Icons
- × Exit

## 🛠️ Deploy on an empty machine (Windows)

### Prerequisites

The **GUI installer** can install Git, uv, VS Code (if no editor is found), and managed CPython. In the wizard you can leave all suggested tools checked, clear some, or skip them. You only need them already installed for the **manual** steps below, or if you uncheck those tools.

On a **very fresh** Windows image, **winget** may be missing until you install **Microsoft App Installer** from the Microsoft Store. Docs: <https://learn.microsoft.com/windows/package-manager/winget/>

### Quick install (online)

Copy **`harrix-swiss-knife-online.exe`** to the target PC and double-click it. No Python and no unzip step are required (the EXE carries a frozen wizard). Mode is fixed by which EXE you run (online vs offline).

The wizard:

1. Shows detected tools and lets you choose Git / uv / VS Code / managed Python
2. Asks for the install parent folder (defaults: existing `D:\GitHub` / `C:\GitHub` / Documents\GitHub, else `C:\harrix-swiss-knife`, or under the user profile) and whether to create desktop / Startup shortcuts
3. Extracts the embedded payload (progress bar), then installs tools, clones repos, runs `uv sync`, installs the global **`hsk`** CLI, and creates shortcuts

UAC appears **once, at launch**. The EXE carries a `requireAdministrator` manifest, so Windows asks before the wizard window opens, and the installer never restarts itself mid-run.

What the online installer does:

1. Installs the selected missing Git / uv / VS Code via **bundled installers**, **winget**, or download fallbacks
2. Installs managed CPython with **`uv python install`** when selected (pin from `.python-version`)
3. Clones **harrix-pylib**, **harrix-pyssg**, and **harrix-swiss-knife** as siblings (full `git clone`)
4. Runs `uv sync` in each repo
5. Runs `uv tool install -e .` (global **`hsk`** CLI; ensures `%USERPROFILE%\.local\bin` is on the user PATH)
6. Creates a **desktop shortcut** and/or **Windows Startup** shortcut when checked (defaults on)
7. Downloads **ffmpeg** / **libavif** executables into the project root (or copies them from the embedded `dependencies\` when present)
8. Registers the app in **Apps & Features** for uninstall (databases are kept on uninstall)

The bundled **Harrix Notes Explorer (HSK)** VS Code extension is **not** installed automatically. Use the tray app (**Dev** → **Install or update Harrix Notes Explorer (HSK) extension**) when you want it in a specific editor.

### Uninstall

Use **Apps & Features** (Harrix Swiss Knife), **Dev** → **Uninstall Harrix Swiss Knife…**, or:

```powershell
& ".\.venv\Scripts\pythonw.exe" ".\launch_uninstall.py"
```

(from the `harrix-swiss-knife` folder). The wizard removes the app repos, shortcuts, the Apps & Features entry, and the global `hsk` CLI. **Databases, `api-keys`, and fitness images are moved** to `Harrix Swiss Knife Data` next to the install parent (for example `C:\harrix-swiss-knife\Harrix Swiss Knife Data`). Git, uv, VS Code, and managed Python are not removed.

Default install parent is `C:\harrix-swiss-knife` when no `GitHub` folder already exists (`D:\GitHub` / `C:\GitHub` / `Documents\GitHub` are reused when present). Layout: `C:\harrix-swiss-knife\{harrix-swiss-knife,harrix-pylib,harrix-pyssg}`. Prefer that over Program Files — the app must write into `.venv` as a normal user. The installer writes stack paths into `config.json` (sibling repos, DBs under `data/databases/`); personal note/photo/site folders remain for you to configure.

A live log appears in the wizard; the Finished page shows a summary. `install.log` is copied into the install folder when setup succeeds, and the temporary `C:\hsk-setup` work folder is deleted (kept only when the install fails).

Shortcuts run `"<install>\.venv\Scripts\pythonw.exe" "<install>\launch_tray.py"`. The `.venv\Scripts\` folder also holds generated entry-point wrappers (`hsk.exe` for the CLI, `harrix-swiss-knife.exe` for the GUI, `harrix-pyssg.exe` from the `harrix-pyssg` dependency); shortcuts avoid them because `pythonw.exe` + `launch_tray.py` also reports import errors in a dialog and in `logs\startup-crash.log`.

### Offline install (local bundle)

Use this when the target machine has slow or blocked internet. Build the offline EXE once on a machine with internet, then run it on the target.

**On the builder machine** (with internet), from a checkout that already has sibling `harrix-pylib` / `harrix-pyssg`:

1. Run **Dev** → **Build installer EXEs** (checkbox steps; tray defaults to a **quick rebuild** when `install\dependencies\` already exists, or a **full rebuild** when empty), or:

   ```text
   hsk dev build-install-zips
   ```

   A full rebuild populates `install\dependencies\` (ignored by Git) with installers, media binaries, VS Code Python VSIX files, repo snapshots, and uv caches (often tens of minutes for uv cache), freezes a reusable PyInstaller stub if needed, then writes the two EXEs. Iterative re-packs skip those heavy steps by default in the tray (existing files are reused by presence, not version-checked). Details: [`DEVELOPMENT.md`](https://github.com/Harrix/harrix-swiss-knife/blob/main/DEVELOPMENT.md#building-windows-installer-exes).

2. Copy `install\harrix-swiss-knife-offline.exe` to the target machine (the online EXE is optional for air-gapped targets).

**On the target machine:**

1. Double-click `harrix-swiss-knife-offline.exe`
2. Answer the wizard (tools, folder, shortcuts)

Offline mode extracts repo snapshots and copies ffmpeg/avif from the bundle (no network download of those tools). Prefer offline installers and uv caches from the embedded payload; falls back to winget/network only when something is missing.

### Installation steps (manual)

Commands for PowerShell. Manual install does **not** create the desktop shortcut or Windows autostart; after first run use **Dev** → **Create desktop shortcut** and **Dev** → **Add to Windows autostart**, or use the GUI installer above.

1. Install [uv](https://docs.astral.sh/uv/) ([Installing and Working with uv (Python) in VSCode](https://github.com/Harrix/harrix.dev-articles-2025-en/blob/main/uv-vscode-python/uv-vscode-python.md)):
   ```shell
   powershell -ExecutionPolicy ByPass -c "irm https://astral.sh/uv/install.ps1 | iex"
   ```
2. Restart PowerShell and clone projects:

   ```shell
   mkdir D:/GitHub
   cd D:/GitHub
   git clone https://github.com/Harrix/harrix-pylib.git
   git clone https://github.com/Harrix/harrix-pyssg.git
   git clone https://github.com/Harrix/harrix-swiss-knife.git
   ```

3. Open the folder `D:/GitHub/harrix-pylib` in Cursor (or VSCode) and open a terminal `Ctrl` + ```.

4. Install dependencies:

   ```shell
   uv sync
   ```

5. Open the folder `D:/GitHub/harrix-pyssg` in Cursor (or VSCode), open a terminal, and run:

   ```shell
   uv sync
   ```

6. Open the folder `D:/GitHub/harrix-swiss-knife` in Cursor (or VSCode) and open a terminal `Ctrl` + ```.

7. Install dependencies:

   ```shell
   uv sync
   ```

8. Download required executables:

   - `ffmpeg.exe`: Download from [FFmpeg Builds](https://github.com/BtbN/FFmpeg-Builds/releases) (e.g., `ffmpeg-master-latest-win64-gpl.zip`)
   - `libavif` executables (`avifdec.exe`, `avifenc.exe`): Download from [libavif releases](https://github.com/AOMediaCodec/libavif/releases) (e.g., `libavif-v1.3.0-windows-x64-dynamic.zip`)

   Licensing / attribution for downloaded binaries: see [`THIRD_PARTY_NOTICES.md`](https://github.com/Harrix/harrix-swiss-knife/blob/main/THIRD_PARTY_NOTICES.md).

   Copy all executables to the project folder `D:/GitHub/harrix-swiss-knife`. Alternatively, use the Dev menu action **Download Optimize dependencies (ffmpeg, avifenc, avifdec)** to fetch and extract them automatically.

9. Install the global `hsk` CLI so commands work from any folder (`uv tool` adds shims to `%USERPROFILE%\.local\bin`):

   ```shell
   uv tool install -e "D:/GitHub/harrix-swiss-knife"
   ```

   The GUI installer runs this automatically. To reinstall later (for example after `pyproject.toml` changes), use **Dev** → **Install CLI (hsk on PATH)** or `hsk dev install-cli`.

10. Install VS Code extension Harrix Notes Explorer (HSK) (local copy of the `vscode\harrix-notes-explorer-hsk` folder). Prefer the tray app (**Dev** → **Install or update Harrix Notes Explorer (HSK) extension**) so **`extensions.json`** is updated; a plain **`Copy-Item`** alone may not register the extension in current VS Code builds. Restart VS Code or Cursor.

11. Run the application:

Open `src\harrix_swiss_knife\main.py` and run (or run `D:/GitHub/harrix-swiss-knife/.venv/Scripts/pythonw.exe D:/GitHub/harrix-swiss-knife/src/harrix_swiss_knife/main.py` in a terminal).

### Running from command line

After installation, you can run the script from terminal:

```shell
D:/GitHub/harrix-swiss-knife/.venv/Scripts/pythonw.exe D:/GitHub/harrix-swiss-knife/src/harrix_swiss_knife/main.py
```

## 💻 CLI commands

Folder arguments are optional (default: current directory) for commands that take a positional `FOLDER`. Icons match the tray action when the command wraps one.

### `hsk md`

| Icon | Command                                                                         | Description                                                                  |
| ---- | ------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| 💎   | `hsk md beautify-md [FOLDER]`                                                   | Beautify Markdown; deletes generated `*.g.md` first (keeps `*.include.g.md`) |
| 💎   | `hsk md beautify-md [FOLDER] --no-prose-fixes`                                  | Skip MdChecker typography autofixes in MdFormatter                           |
| 💎   | `hsk md beautify-md [FOLDER] --no-format-code-blocks`                           | Skip formatting fenced code bodies (e.g. `latex`)                            |
| 💎   | `hsk md beautify-md [FOLDER] --prose-wrap always --print-width 80`              | Prettier prose wrap (`always` / `never` / `preserve`)                        |
| 💎   | `hsk md beautify-regenerate-g-md [FOLDER]`                                      | Beautify Markdown and regenerate `.g.md`                                     |
| 💎   | `hsk md beautify-regenerate-g-md [FOLDER] --no-prose-fixes`                     | Skip MdChecker typography autofixes in MdFormatter                           |
| 💎   | `hsk md beautify-regenerate-g-md [FOLDER] --no-format-code-blocks`              | Skip formatting fenced code bodies (e.g. `latex`)                            |
| 💎   | `hsk md beautify-regenerate-g-md [FOLDER] --prose-wrap always --print-width 80` | Prettier prose wrap (`always` / `never` / `preserve`)                        |
| 📜   | `hsk md regenerate-g-md [FOLDER]`                                               | Delete, regenerate, and beautify only `*.g.md` (source `.md` unchanged)      |
| 📜   | `hsk md regenerate-g-md [FOLDER] --no-prose-fixes`                              | Skip MdChecker typography autofixes in MdFormatter                           |
| 📜   | `hsk md regenerate-g-md [FOLDER] --no-format-code-blocks`                       | Skip formatting fenced code block bodies (e.g. `latex`)                      |
| 📜   | `hsk md regenerate-g-md [FOLDER] --prose-wrap always --print-width 80`          | Prettier prose wrap (`always` / `never` / `preserve`)                        |
| 🚧   | `hsk md check [FOLDER]`                                                         | All Harrix MD rules                                                          |
| 🚧   | `hsk md check [FOLDER] --include-g-md`                                          | All Harrix MD rules, including `.g.md`                                       |
| 🚧   | `hsk md check [FOLDER] --rule H001`                                             | Check only selected rule ids (repeatable `--rule`)                           |
| 🖼️   | `hsk md optimize-images-folder [FOLDER]`                                        | Optimize images referenced by Markdown under the folder                      |
| 🖼️   | `hsk md optimize-images-folder [FOLDER] --max-size 1920`                        | Resize when width or height exceeds max px                                   |
| 📝   | `hsk md new-note`                                                               | Create a new note (interactive)                                              |
| 📝   | `hsk md new-note --folder PATH --name "My note"`                                | Create a new note non-interactively                                          |
| 📝   | `hsk md new-note-with-images`                                                   | Create a new note with images (interactive)                                  |
| 📝   | `hsk md new-note-with-images --folder PATH --name "My note"`                    | Create a note with images non-interactively                                  |
| 📝   | `hsk md new-diary-note`                                                         | Create a diary note (interactive)                                            |
| 📝   | `hsk md new-diary-note --folder PATH`                                           | Create a diary note in `PATH`                                                |
| 📝   | `hsk md new-dream-note`                                                         | Create a dream note (interactive)                                            |
| 📝   | `hsk md new-dream-note --folder PATH`                                           | Create a dream note in `PATH`                                                |
| 📝   | `hsk md new-cases-note`                                                         | Create a cases note (interactive)                                            |
| 📝   | `hsk md new-cases-note --folder PATH`                                           | Create a cases note in `PATH`                                                |
| 📝   | `hsk md list-templates`                                                         | List `markdown_templates` as JSON                                            |
| 📝   | `hsk md add-from-template --template "Movie"`                                   | Add a note via a `markdown_templates` entry (opens Qt UI)                    |
| 📝   | `hsk md edit-from-template --template "Movie"`                                  | Edit existing Markdown via a `markdown_templates` entry                      |

### `hsk py`

| Icon | Command                                           | Description                                                              |
| ---- | ------------------------------------------------- | ------------------------------------------------------------------------ |
| 🚧   | `hsk py check [FOLDER]`                           | ty, ruff, pytest (`-m 'not slow'`), Harrix PY/MD for one folder          |
| 🚧   | `hsk py check [FOLDER] --only-changed`            | Same, but only Git working-tree-changed `.py`/`.md` (and related tests)  |
| 🚧   | `hsk py check-all`                                | Same checks for all `paths_python_projects`                              |
| 🚧   | `hsk py harrix-check [FOLDER]`                    | Harrix PY rules + docstring Markdown (incl. Private; locations in `.py`) |
| 🌟   | `hsk py ruff-sort [FOLDER]`                       | Ruff sort/format + sort PY (no docs generation)                          |
| 🌟   | `hsk py ruff-sort [FOLDER] --only-changed`        | Same, but only Git working-tree-changed `.py` files                      |
| 🌟   | `hsk py ruff-sort-docs [FOLDER]`                  | Ruff sort/format + sort + generate docs / format MD                      |
| 🌟   | `hsk py ruff-sort-docs [FOLDER] --only-changed`   | Same, but only Git working-tree-changed `.py` files (and their docs)     |
| 🌟   | `hsk py ruff-sort-docs [FOLDER] --no-prose-fixes` | Skip MdChecker typography autofixes in docstrings and generated Markdown |

### `hsk rust`

| Icon | Command                      | Description                                                              |
| ---- | ---------------------------- | ------------------------------------------------------------------------ |
| ✨   | `hsk rust format [FOLDER]`   | `cargo fmt` (tray uses `paths_rust_projects`)                            |
| 🔬   | `hsk rust check [FOLDER]`    | `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test`          |
| 🔬   | `hsk rust check-all`         | Same checks for all `paths_rust_projects`                                |
| 📚   | `hsk rust docs [FOLDER]`     | `cargo doc --no-deps` from rustdoc comments (`//!` / `///`)               |

### `hsk android`

| Icon | Command                                      | Description                                                                                                |
| ---- | -------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| 📥   | `hsk android setup`                          | Install JDK 17 and Android SDK (`%LOCALAPPDATA%`; Windows)                                                 |
| 📥   | `hsk android setup --android-studio`         | Same, plus Android Studio via winget                                                                       |
| ✨   | `hsk android format [FOLDER]`                | Spotless (ktlint) format (tray uses `paths_android_projects`)                                              |
| 🔬   | `hsk android check [FOLDER]`                 | Spotless check + Detekt + Android Lint (`qualityCheck`)                                                    |
| 📱   | `hsk android build [FOLDER] [debug/release]` | Build APK; variant from `android_build_variant` in `config.json` when omitted (default `release`; Windows) |
| 📱   | `hsk android build debug`                    | Build debug APK in `.`                                                                                     |
| 📱   | `hsk android build release`                  | Build release APK in `.` (debug-signed for sideload)                                                       |
| 📱   | `hsk android build --all`                    | Build/install all `paths_android_projects` sequentially                                                    |
| 📱   | `hsk android build --all release`            | Same with explicit variant                                                                                 |
| 🎮   | `hsk android beat-saber-saves export pc`     | Export PC Beat Saber LocalLow saves to `{path_backups}/BeatSaber/`                                         |
| 🎮   | `hsk android beat-saber-saves export quest`  | Export Quest Beat Saber saves via adb                                                                      |
| 🎮   | `hsk android beat-saber-saves import pc`     | Import Beat Saber ZIP into PC LocalLow (requires `--zip`)                                                  |
| 🎮   | `hsk android beat-saber-saves import quest`  | Import Beat Saber ZIP onto Quest via adb (requires `--zip`)                                                |
| 🎮   | `hsk android beat-saber-saves … --zip PATH`  | Override ZIP path for export or import                                                                     |

### `hsk vscode`

| Icon | Command                                   | Description                                                                        |
| ---- | ----------------------------------------- | ---------------------------------------------------------------------------------- |
| ✨   | `hsk vscode format`                       | Biome format for `vscode/harrix-notes-explorer-hsk/`                               |
| 🔬   | `hsk vscode check`                        | Biome lint + format check for the VS Code extension                                |
| 🔄   | `hsk vscode sync-notes-explorer`          | Sync HSK extension into public `path_harrix_notes_explorer` repo                   |
| 🔄   | `hsk vscode sync-save-commands`           | Union global Saved Commands across editors with the Save Commands extension        |
| 🔄   | `hsk vscode sync-save-commands EDITOR...` | Same for explicit editors (`cursor`, `insiders`, `vscode`, …)                      |
| 🔄   | `hsk vscode sync-save-commands --force`   | Write even if selected editors are running                                         |
| 💾   | `hsk vscode backup-cursor`                | Zip Cursor settings, chats, home `.cursor`, and project `.cursor` folders          |
| 💾   | `hsk vscode backup-cursor --part PART`    | Limit to `cursor-user`, `dot-cursor`, `dot-cursor-extensions`, or `project-cursor` |
| 💾   | `hsk vscode backup-cursor --output PATH`  | Write the ZIP to an explicit path (default: `path_backups`/Cursor/…)               |
| 💾   | `hsk vscode backup-cursor --force`        | Pack even if Cursor is running                                                     |

### `hsk site`

| Icon | Command                                                              | Description                                              |
| ---- | -------------------------------------------------------------------- | -------------------------------------------------------- |
| 📦   | `hsk site add-submodule PATH`                                        | Add folder as Git submodule of `path_site_repo`          |
| 🔍   | `hsk site check-blocking`                                            | Check where a site is blocked from this computer         |
| 🔍   | `hsk site check-blocking URL`                                        | Same check for an explicit URL, without the input dialog |
| 🔗   | `hsk site fix-article-links [FOLDER]`                                | Fix titles in site article dual links                    |
| ⬇️    | `hsk site pull-submodules`                                           | Pull `origin main` in each submodule of `path_site_repo` |
| ⬇️    | `hsk site pull-submodules PATH`                                      | Same for an explicit site repo folder                    |
| ✂️   | `hsk site slice-html-template DIST THEME`                            | Slice built HTML into a pyssg theme folder               |
| ✂️   | `hsk site slice-html-template DIST THEME --source-html article.html` | Custom shell HTML filename (default `article.html`)      |

### `hsk git`

| Icon | Command                            | Description                                                                   |
| ---- | ---------------------------------- | ----------------------------------------------------------------------------- |
| 📌   | `hsk git status`                   | List dirty / unpushed repos under `paths_git_roots`                           |
| 📌   | `hsk git push-all-repositories`    | Push every cloud repo under `paths_git_roots` that still has unpushed commits |

### `hsk file` / `hsk text`

| Icon | Command                                          | Description                                                            |
| ---- | ------------------------------------------------ | ---------------------------------------------------------------------- |
| 📌   | `hsk file check-git-repos-needing-commit`        | Alias for `hsk git status`                                             |
| ↩️    | `hsk file discard-git-changes [FOLDER]`          | `git reset --hard` + `git clean -fd` in each Git repo under the folder |
| ↩️    | `hsk file discard-git-changes [FOLDER] --status` | Only list repositories with uncommitted changes (no discard)           |
| 🤖   | `hsk text fix-text-with-ai`                      | BotHub fix via dialog; result copied to clipboard                      |

### `hsk dev`

| Icon | Command                                                                                               | Description                                                                                                                                 |
| ---- | ----------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| 📊   | `hsk dev action-usage`                                                                                | Show sorted action invocation statistics (unused first)                                                                                     |
| 🛠️   | `hsk dev maintenance-checklist`                                                                       | List maintenance / update / sync checklist steps (CLI); GUI opens Fluent dialog                                                             |
| 📅   | `hsk dev generate-action-added-at`                                                                    | Fill `config/action_added_at.json` from Git history (merge keeps existing dates; `now()` when Git has no hit)                               |
| 📅   | `hsk dev generate-action-added-at --force`                                                            | Overwrite existing dates from Git                                                                                                           |
| ⌨️   | `hsk dev install-cli`                                                                                 | Global `hsk` on PATH via `uv tool install -e`                                                                                               |
| 📁   | `hsk dev setup-data-for-hsk --parent PATH`                                                            | Create `data-for-hsk` under `PATH` (databases, Notes folders, Git repos)                                                                    |
| 🚀   | `hsk dev build-install-zips`                                                                          | Python installer-EXE pipeline (Windows; needs PyInstaller in the dev group)                                                                 |
| 🚀   | `hsk dev build-install-zips --no-wipe --skip-binaries --skip-installers --skip-repos --skip-uv-cache` | Quick rebuild; reuse existing `install/dependencies`                                                                                        |
| 📦   | `hsk dev install-harrix-notes-explorer-hsk EDITOR`                                                    | Install HSK into editor (`vscode`, `insiders`, `cursor`, `vscodium`, `windsurf`, `antigravity`; Windows)                                    |
| 📦   | `hsk dev install-harrix-notes-explorer-hsk EDITOR --with-public`                                      | Also install public `harrix-notes-explorer` into the editor profile                                                                         |
| 📦   | `hsk dev private-data export`                                                                         | Pack API keys / `config.json` / spellcheck / action usage / fitness / finance / food into `install/private-data-harrix-swiss-knife.zip` (omit part flags to export all) |
| 📦   | `hsk dev private-data export --zip PATH`                                                              | Write the personal ZIP to `PATH`                                                                                                            |
| 📦   | `hsk dev private-data export --api-keys`                                                              | Export only API keys                                                                                                                        |
| 📦   | `hsk dev private-data export --config`                                                                | Export only `config/config.json`                                                                                                            |
| 📦   | `hsk dev private-data export --spellcheck-dict`                                                       | Export only `config/spellcheck_user_dict.txt`                                                                                               |
| 📦   | `hsk dev private-data export --action-usage`                                                          | Export only `config/action_usage.json`                                                                                                      |
| 📦   | `hsk dev private-data export --fitness`                                                               | Export only exercise catalog and images                                                                                                     |
| 📦   | `hsk dev private-data export --finance`                                                               | Export only finance catalog                                                                                                                 |
| 📦   | `hsk dev private-data export --food`                                                                  | Export only food catalog                                                                                                                    |
| 📦   | `hsk dev private-data import`                                                                         | Install parts present in the ZIP                                                                                                            |
| 📦   | `hsk dev private-data import --zip PATH`                                                              | Install from `PATH` instead of the default ZIP                                                                                              |
| 📦   | `hsk dev private-data import --api-keys`                                                              | Import only API keys                                                                                                                        |
| 📦   | `hsk dev private-data import --config`                                                                | Import only `config/config.json`                                                                                                            |
| 📦   | `hsk dev private-data import --spellcheck-dict`                                                       | Import only spellcheck dictionary                                                                                                           |
| 📦   | `hsk dev private-data import --action-usage`                                                          | Import only action usage stats                                                                                                              |
| 📦   | `hsk dev private-data import --fitness`                                                               | Import only exercise catalog and images                                                                                                     |
| 📦   | `hsk dev private-data import --finance`                                                               | Import only finance catalog                                                                                                                 |
| 📦   | `hsk dev private-data import --food`                                                                  | Import only food catalog                                                                                                                    |

## ⚙️ Development

[`DEVELOPMENT.md`](https://github.com/Harrix/harrix-swiss-knife/blob/main/DEVELOPMENT.md)

## 🔗 Create a shortcut

The automated installer creates the desktop shortcut and Windows autostart entry. From the tray app you can also use **Dev** → **Create desktop shortcut** and **Dev** → **Add to Windows autostart**.

Manual target for a `.lnk` file:

```shell
D:/GitHub/harrix-swiss-knife/.venv/Scripts/pythonw.exe D:/GitHub/harrix-swiss-knife/src/harrix_swiss_knife/main.py
```

## 📄 License

This project is licensed under the [MIT License](https://github.com/Harrix/harrix-swiss-knife/blob/main/LICENSE.md).

## 👤 Author

Author: [Anton Sergienko](https://github.com/Harrix).
