---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# hsk boundary

This extension can be built **with** or **without** integration to `hsk`. All CLI-specific code lives behind a single boundary.

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [Files (CLI layer)](#files-cli-layer)
- [Not part of the CLI layer](#not-part-of-the-cli-layer)
- [Public build checklist](#public-build-checklist)
- [Core (not CLI) — New note](#core-not-cli--new-note)
- [CLI commands (registered in `harrix-cli.js`)](#cli-commands-registered-in-harrix-clijs)
- [Settings (CLI only)](#settings-cli-only)

</details>

## Files (CLI layer)

| File                                                                         | Role                                                                                    |
| ---------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| [`harrix-cli.js`](harrix-cli.js)                                             | CLI runners, command registration, template loading, Diary/Dreams/Cases tree helpers    |
| [`package.harrix-cli.contributes.json`](package.harrix-cli.contributes.json) | Manifest keys and command IDs to remove from `package.json` for a public build          |
| [`extension.js`](extension.js)                                               | Core tree/UI; imports `harrix-cli` only via `require('./harrix-cli')` and `harrixCli.*` |
| [`icons-browse-menu.js`](icons-browse-menu.js)                               | Icons Browse context menu; CLI items (`beautifyMd`, …) are stripped in the public build |

## Not part of the CLI layer

`extension.js` wires the following modules together in both builds:

- `notes-provider.js`, `notes-listing.js`, `tree-state.js`, `tree-navigation.js` — tree data, expansion and editor synchronization
- `git-commands.js` — Git discard commands use `git` directly
- `file-commands.js`, `note-commands.js`, `tree-transfer.js`, `note-drop.js` — file and note actions, clipboard and drag-and-drop
- `openIconsBrowse` / Icons Browse webview panel — local filesystem only (`icons-browse.js`, `icons-browse-menu.js`)
- `iconStyle` (`harrix` / `material`) + bundled `media/icons/*.svg` (same as Harrix Notes Android)
- `openMergedNote`, merged `*.g.md` tree rules — file open only (beautify/regenerate is CLI)
- `note-display.js`, `markdown-preview.js`, `preview-media.js` — titles, icons, preview and media

`NotesProvider` defaults to an empty template map and ordinary `notesFolder` / `notesFolderWithMerged` contexts. Only `activateHarrixCliIntegration` installs the CLI folder context resolver and loads template targets.

## Public build checklist

1. Keep CLI commands and settings in [`package.harrix-cli.contributes.json`](package.harrix-cli.contributes.json). Keep the CLI import and activation call in `extension.js` so the exporter can remove them.
2. Run `hsk vscode format`, `hsk vscode check` and `npm test` in the extension project.
3. Confirm the public working tree is clean. `hsk vscode sync-notes-explorer` replaces it with the public build, excluding CLI files, commands, settings and menu items.
4. Set `HNE_TEST_EXTENSION_DIR` to the exported directory and run `node --test extension.test.js` from this directory to check the public build.

## Core (not CLI) — New note

- `harrixNotesExplorerHsk.createNote` — implemented in `new-note.js` (`@hsk-sync:new-note`); keep in public builds.
- `harrixNotesExplorerHsk.createMarpNote` — same New note path with `type: marp` / `marp: true`.
- `harrixNotesExplorerHsk.createJupyterNote` — same New note path with `type: jupyter`, `files/*.ipynb`, and a Markdown link to the notebook.
- `harrixNotesExplorerHsk.presentMarp` — fullscreen slideshow webview for Marp notes.
- Jupyter preview — `jupyter-notebook.js` + Markdown preview (`@hsk-sync:jupyter-notebook`).

## CLI commands (registered in `harrix-cli.js`)

- `harrixNotesExplorerHsk.newDiaryNote`
- `harrixNotesExplorerHsk.newDreamNote`
- `harrixNotesExplorerHsk.newCasesNote`
- `harrixNotesExplorerHsk.addFromTemplate`
- `harrixNotesExplorerHsk.beautifyMd`
- `harrixNotesExplorerHsk.regenerateGMd`
- `harrixNotesExplorerHsk.beautifyRegenerateGMd`
- `harrixNotesExplorerHsk.checkMarkdownInFolder`
- `harrixNotesExplorerHsk.optimizeImagesFolder`
- `harrixNotesExplorerHsk.optimizeImagesFolderNoSizeLimit`
- `harrixNotesExplorerHsk.beautifyMdOptimizeImagesFolder`
- `harrixNotesExplorerHsk.beautifyMdOptimizeImagesFolderNoSizeLimit`
- `harrixNotesExplorerHsk.beautifyRegenerateGMdOptimizeImagesFolder`
- `harrixNotesExplorerHsk.beautifyRegenerateGMdOptimizeImagesFolderNoSizeLimit`
- `harrixNotesExplorerHsk.convertToSiteArticleLink` (local convert; does not run `hsk` in Terminal)

## Settings (CLI only)

- `harrixNotesExplorerHsk.cliExecutable`
- `harrixNotesExplorerHsk.optimizeImagesFolderMaxSize` (default `1024`)
- `harrixNotesExplorerHsk.siteLink.defaultLanguage` (default `ru`)
- `harrixNotesExplorerHsk.siteLink.siteName` (default `harrix.dev`)
- `harrixNotesExplorerHsk.siteLink.githubUser` (default `Harrix`)
