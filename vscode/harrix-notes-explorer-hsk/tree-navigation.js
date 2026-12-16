const path = require('node:path');
const vscode = require('vscode');
const { normalizeFsPath } = require('./note-paths');
/** Shared notes-tree / Icons Browse listing (no vscode dependency). */
const notesListing = require('./notes-listing');

/**
 * @param {import('./notes-provider').NotesProvider} provider
 * @returns {Promise<void>}
 */
function waitForTreeRefresh(provider) {
  return new Promise((resolve) => {
    function finish() {
      clearTimeout(timeout);
      disposable.dispose();
      resolve();
    }
    const disposable = provider.onDidChangeTreeData(finish);
    const timeout = setTimeout(finish, 300);
  });
}

/**
 * @param {vscode.TreeView<vscode.TreeItem>} view
 * @param {import('./notes-provider').NotesProvider} provider
 * @param {vscode.TreeItem} item
 * @param {() => boolean} [isCurrent]
 */
async function revealAncestors(view, provider, item, isCurrent = () => true) {
  /** @type {vscode.TreeItem[]} */
  const chain = [];
  let cur = provider.getParent(item);
  while (cur) {
    chain.unshift(cur);
    cur = provider.getParent(cur);
  }
  for (const node of chain) {
    if (!isCurrent()) return;
    try {
      await view.reveal(node, { expand: true, focus: false, select: false });
    } catch {
      // ancestor may be off-screen; continue
    }
  }
}

/**
 * Expand a note's attachment subtree after Show/Reload Attachments.
 * Reveals the first attachment (not the note): that expands the note and keeps
 * attachment rows in view. Revealing the note alone pins it to the viewport bottom.
 * @param {vscode.TreeView<vscode.TreeItem>} view
 * @param {import('./notes-provider').NotesProvider} provider
 * @param {string} filePath
 */
async function expandNoteAttachmentsInTree(view, provider, filePath) {
  const noteItem = provider.createFileItem(filePath);
  const noteDir = path.dirname(filePath);
  const assets = provider.getNoteAssetChildren(noteDir, filePath);

  await revealAncestors(view, provider, noteItem);

  if (assets.length > 0) {
    try {
      // expand: 3 is the API max; asset folders are Expanded by default when loaded.
      await view.reveal(assets[0], { expand: 3, select: false, focus: false });
      return;
    } catch {
      // fall through — note may not be expandable in the view yet
    }
  }

  try {
    await view.reveal(noteItem, { expand: 3, select: true, focus: false });
  } catch {
    // ignore
  }
}

function getAutoRevealNotes() {
  const config = vscode.workspace.getConfiguration('harrixNotesExplorerHsk');
  return config.get('autoReveal') !== false;
}

/**
 * Active markdown file from the text editor or the active tab (incl. Markdown preview).
 * @returns {string | undefined}
 */
function getActiveMarkdownFsPath() {
  const ed = vscode.window.activeTextEditor;
  if (ed?.document?.uri?.scheme === 'file') {
    const fsPath = ed.document.uri.fsPath;
    if (notesListing.isMd(path.basename(fsPath))) {
      return fsPath;
    }
  }

  const tab = vscode.window.tabGroups.activeTabGroup?.activeTab;
  const input = tab?.input;
  if (input && typeof input === 'object' && 'uri' in input) {
    const uri = /** @type {{ uri?: vscode.Uri }} */ (input).uri;
    if (uri?.scheme === 'file' && notesListing.isMd(path.basename(uri.fsPath))) {
      return uri.fsPath;
    }
  }
  return undefined;
}

/**
 * Select the active note in the Harrix Notes tree when auto-reveal is on.
 * @param {vscode.TreeView<vscode.TreeItem>} view
 * @param {import('./notes-provider').NotesProvider} provider
 * @param {() => boolean} isCurrent
 */
async function syncNotesTreeToActiveEditor(view, provider, isCurrent) {
  if (!getAutoRevealNotes()) {
    return;
  }
  const filePath = getActiveMarkdownFsPath();
  if (!filePath || !provider.findRootForPath(filePath)) {
    return;
  }

  const selected = view.selection?.[0];
  if (selected?.resourceUri?.fsPath && normalizeFsPath(selected.resourceUri.fsPath) === normalizeFsPath(filePath)) {
    return;
  }

  const item = provider.createFileItem(filePath);
  await revealAncestors(view, provider, item, isCurrent);
  if (!isCurrent()) return;
  try {
    await view.reveal(item, { expand: true, select: true, focus: false });
  } catch {
    // The file may have moved since the editor changed.
  }
}

function registerTreeEvents(context, provider, view, expansionMemory) {
  let generation = 0;
  /** @type {ReturnType<typeof setTimeout> | null} */
  let autoRevealTimer = null;
  const queueAutoReveal = () => {
    const request = ++generation;
    if (autoRevealTimer) {
      clearTimeout(autoRevealTimer);
    }
    autoRevealTimer = setTimeout(() => {
      autoRevealTimer = null;
      void syncNotesTreeToActiveEditor(view, provider, () => request === generation);
    }, 50);
  };
  context.subscriptions.push({
    dispose: () => {
      generation++;
      if (autoRevealTimer) {
        clearTimeout(autoRevealTimer);
        autoRevealTimer = null;
      }
    },
  });

  context.subscriptions.push(
    vscode.window.onDidChangeActiveTextEditor(queueAutoReveal),
    vscode.window.tabGroups.onDidChangeTabs(queueAutoReveal),
    view.onDidChangeVisibility((e) => {
      if (e.visible) {
        queueAutoReveal();
      }
    }),
  );
  queueAutoReveal();

  context.subscriptions.push(
    view.onDidExpandElement((e) => {
      const el = /** @type {vscode.TreeItem & { dirPath?: string }} */ (e.element);
      if (el && typeof el.dirPath === 'string') {
        expansionMemory.recordExpand(el.dirPath);
      }
    }),
  );
  context.subscriptions.push(
    view.onDidCollapseElement((e) => {
      const el = /** @type {vscode.TreeItem & { dirPath?: string }} */ (e.element);
      if (el && typeof el.dirPath === 'string') {
        expansionMemory.recordCollapse(el.dirPath);
      }
    }),
  );

  // Both browse panels already subscribe to provider.onDidChangeTreeData.
  context.subscriptions.push(
    vscode.workspace.onDidChangeConfiguration((e) => {
      if (
        e.affectsConfiguration('harrixNotesExplorerHsk.rememberFolderExpansion') ||
        e.affectsConfiguration('harrixNotesExplorerHsk.showNoteTitleFromContent') ||
        e.affectsConfiguration('harrixNotesExplorerHsk.showNoteFileNameBesideTitle') ||
        e.affectsConfiguration('harrixNotesExplorerHsk.iconStyle') ||
        e.affectsConfiguration('harrixNotesExplorerHsk.sortDateNamesNewestFirst') ||
        e.affectsConfiguration('harrixNotesExplorerHsk.iconsBrowse') ||
        e.affectsConfiguration('harrixNotesExplorerHsk.pinned') ||
        e.affectsConfiguration('harrixNotesExplorerHsk.openNotesInPreview')
      ) {
        provider.refresh();
      }
      if (e.affectsConfiguration('harrixNotesExplorerHsk.autoReveal')) {
        queueAutoReveal();
      }
    }),
  );

  // A save or rename can produce multiple events. Rebuild the three views once.
  const watcher = vscode.workspace.createFileSystemWatcher('**/*.md');
  let refreshTimer;
  const queueRefresh = () => {
    if (refreshTimer) return;
    refreshTimer = setTimeout(() => {
      refreshTimer = undefined;
      provider.refresh();
    }, 75);
  };
  watcher.onDidCreate(queueRefresh);
  watcher.onDidDelete(queueRefresh);
  watcher.onDidChange(queueRefresh);
  context.subscriptions.push(watcher, { dispose: () => clearTimeout(refreshTimer) });
}

module.exports = { waitForTreeRefresh, expandNoteAttachmentsInTree, getActiveMarkdownFsPath, registerTreeEvents };
