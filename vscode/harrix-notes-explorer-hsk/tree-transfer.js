const path = require('node:path');
const vscode = require('vscode');
const {
  copyDroppedPathOverwrite,
  getNoteDropSettings,
  ensureNoteInNamedFolder,
  materializeDroppedFilesForNote,
  formatDroppedMarkdownSnippet,
  readDroppedFileUris,
} = require('./note-drop');
const {
  isFilePath,
  normalizeFsPath,
  isCollapsedFolderNote,
  getNoteTreeParentDir,
  isDirectoryPath,
  pathExists,
} = require('./note-paths');
const { treeClipboard } = require('./tree-state');

/**
 * @param {import('./notes-provider').NotesProvider} provider
 * @param {string} targetDir
 * @param {vscode.Uri[]} sources
 */
async function dropFilesIntoDirectory(provider, targetDir, sources) {
  let copied = 0;
  for (const source of sources) {
    const baseName = path.basename(source.fsPath);
    if (!baseName || !isFilePath(source.fsPath)) {
      continue;
    }
    try {
      const destPath = path.join(targetDir, baseName);
      await copyDroppedPathOverwrite(source, destPath);
      copied += 1;
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      void vscode.window.showErrorMessage(`Could not copy "${baseName}": ${msg}`);
    }
  }
  if (copied > 0) {
    provider.refresh();
  }
}

/**
 * @param {import('./notes-provider').NotesProvider} provider
 * @param {string} noteMdPath
 * @param {vscode.Uri[]} sources
 */
async function dropFilesOntoNote(provider, noteMdPath, sources) {
  const settings = getNoteDropSettings();
  let notePath = noteMdPath;
  try {
    notePath = await ensureNoteInNamedFolder(noteMdPath, settings.moveIntoNamedFolder);
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e);
    void vscode.window.showErrorMessage(`Could not prepare note folder: ${msg}`);
    return;
  }

  const noteDir = path.dirname(notePath);
  const { copiedCount: copied } = await materializeDroppedFilesForNote(notePath, sources, settings);
  if (copied === 0) {
    if (notePath !== noteMdPath) provider.refresh();
    return;
  }

  if (!provider.isNoteAssetsVisible(noteDir)) {
    provider.setNoteAssetsVisible(noteDir, true);
  }
  provider.refresh();
  vscode.window.setStatusBarMessage(
    copied === 1 ? 'Copied 1 file into note' : `Copied ${copied} files into note`,
    2500,
  );
}

/** MIME type carrying tree items dragged inside the Harrix Notes (HSK) view. */
const HNE_TREE_MOVE_MIME = 'application/vnd.harrix.notes.hsk.move';

/**
 * @param {unknown} treeItemOrUri
 * @param {vscode.TreeView<vscode.TreeItem> | undefined} view
 * @returns {string[]}
 */
function getMovableSourcePathsFromArg(treeItemOrUri, view) {
  /** @type {Array<vscode.TreeItem & Record<string, unknown>>} */
  const items = [];
  if (Array.isArray(treeItemOrUri)) {
    items.push(...treeItemOrUri);
  } else if (treeItemOrUri && typeof treeItemOrUri === 'object') {
    items.push(/** @type {vscode.TreeItem & Record<string, unknown>} */ (treeItemOrUri));
  }
  if (items.length === 0 && view?.selection?.length) {
    items.push(.../** @type {Array<vscode.TreeItem & Record<string, unknown>>} */ (view.selection));
  }
  /** @type {string[]} */
  const paths = [];
  const seen = new Set();
  for (const el of items) {
    const srcPath = getMovableSourcePath(el);
    if (!srcPath) {
      continue;
    }
    const key = normalizeFsPath(srcPath);
    if (seen.has(key)) {
      continue;
    }
    seen.add(key);
    paths.push(srcPath);
  }
  return paths;
}

/**
 * Absolute path of the movable unit for a dragged tree item, or `null` if the
 * item cannot be moved (workspace root, note assets).
 * @param {vscode.TreeItem & Record<string, unknown>} el
 * @returns {string | null}
 */
function getMovableSourcePath(el) {
  if (!el || el.isWorkspaceRoot || el.isAssetFolder || el.contextValue === 'noteAssetFile') {
    return null;
  }
  if (el.isNoteItem && el.resourceUri?.fsPath) {
    const mdPath = el.resourceUri.fsPath;
    return isCollapsedFolderNote(mdPath) ? path.dirname(mdPath) : mdPath;
  }
  if (typeof el.dirPath === 'string' && el.dirPath) {
    return el.dirPath;
  }
  return null;
}

/**
 * Destination directory for an internal move, or `null` if the target cannot
 * accept moved items. Dropping onto a note targets the note's containing tree
 * folder (notes never become containers).
 * @param {import('./notes-provider').NotesProvider} provider
 * @param {(vscode.TreeItem & Record<string, unknown>) | undefined} target
 * @returns {string | null}
 */
function getMoveTargetDir(provider, target) {
  if (!target) {
    // Empty drop area: only safe when a single workspace folder is open.
    return provider.rootEntries.length === 1 ? provider.rootEntries[0].path : null;
  }
  if (target.isWorkspaceRoot && typeof target.dirPath === 'string') {
    return target.dirPath;
  }
  if (target.isNoteItem && target.resourceUri?.fsPath) {
    return getNoteTreeParentDir(target.resourceUri.fsPath);
  }
  if (target.isAssetFolder) {
    return null;
  }
  if (typeof target.dirPath === 'string' && isDirectoryPath(target.dirPath)) {
    return target.dirPath;
  }
  return null;
}

/**
 * @param {import('./notes-provider').NotesProvider} provider
 * @param {string} targetDir
 * @param {string[]} srcPaths
 * @param {'copy' | 'cut'} operation
 * @returns {Promise<number>} number of transferred items
 */
async function transferEntriesIntoDir(provider, targetDir, srcPaths, operation) {
  const targetNorm = normalizeFsPath(targetDir);
  let transferred = 0;
  for (const srcPath of srcPaths) {
    if (!srcPath || !pathExists(srcPath)) {
      continue;
    }
    const srcNorm = normalizeFsPath(srcPath);
    const parentNorm = normalizeFsPath(path.dirname(srcPath));
    if (parentNorm === targetNorm) {
      continue;
    }
    if (targetNorm === srcNorm || targetNorm.startsWith(srcNorm + path.sep)) {
      void vscode.window.showErrorMessage(`Cannot move "${path.basename(srcPath)}" into itself.`);
      continue;
    }
    const destPath = path.join(targetDir, path.basename(srcPath));
    if (pathExists(destPath)) {
      void vscode.window.showErrorMessage(`Target already exists: ${path.basename(destPath)}`);
      continue;
    }
    try {
      const sourceUri = vscode.Uri.file(srcPath);
      const destUri = vscode.Uri.file(destPath);
      if (operation === 'cut') {
        await vscode.workspace.fs.rename(sourceUri, destUri, { overwrite: false });
      } else {
        await vscode.workspace.fs.copy(sourceUri, destUri, { overwrite: false });
      }
      transferred += 1;
    } catch (e) {
      const verb = operation === 'cut' ? 'Move' : 'Copy';
      const msg = e instanceof Error ? e.message : String(e);
      void vscode.window.showErrorMessage(`${verb} failed for "${path.basename(srcPath)}": ${msg}`);
    }
  }
  if (transferred > 0) {
    provider.refresh();
    const verb = operation === 'cut' ? 'Moved' : 'Copied';
    vscode.window.setStatusBarMessage(transferred === 1 ? `${verb} 1 item` : `${verb} ${transferred} items`, 2500);
  }
  return transferred;
}

/**
 * @param {import('./notes-provider').NotesProvider} provider
 * @param {string} targetDir
 * @param {string[]} srcPaths
 */
async function moveEntriesIntoDir(provider, targetDir, srcPaths) {
  await transferEntriesIntoDir(provider, targetDir, srcPaths, 'cut');
}

/** @param {import('./notes-provider').NotesProvider} provider */
function createNoteAssetsDragAndDrop(provider) {
  return {
    dropMimeTypes: ['text/uri-list', 'application/vnd.code.uri-list', 'files', HNE_TREE_MOVE_MIME],
    dragMimeTypes: [HNE_TREE_MOVE_MIME, 'text/uri-list', 'text/plain'],

    /** @param {ReadonlyArray<vscode.TreeItem & Record<string, unknown>>} source */
    handleDrag(source, dataTransfer, _token) {
      /** @type {string[]} */
      const movePaths = [];
      const seenMove = new Set();
      /** @type {string[]} */
      const uriLines = [];
      const seenUri = new Set();
      /** @type {string[]} */
      const markdownSnippets = [];
      const settings = getNoteDropSettings();

      for (const el of source) {
        // Expose file URIs so Shift+drop into a Markdown editor can insert a relative link
        // (including attachments / noteAssetFile, which are not tree-movable).
        if (el.resourceUri instanceof vscode.Uri && el.resourceUri.scheme === 'file') {
          const fsPath = el.resourceUri.fsPath;
          const uriKey = normalizeFsPath(fsPath);
          if (!seenUri.has(uriKey)) {
            seenUri.add(uriKey);
            uriLines.push(el.resourceUri.toString(true));
          }

          // Prefer plain-text Markdown for same-note attachment drops (beats workspace-relative URI text).
          const parentMd =
            typeof el.parentNoteMdPath === 'string' && el.parentNoteMdPath
              ? el.parentNoteMdPath
              : typeof el.noteDirPath === 'string' && el.noteDirPath
                ? path.join(el.noteDirPath, `${path.basename(el.noteDirPath)}.md`)
                : '';
          if (parentMd && isFilePath(fsPath)) {
            markdownSnippets.push(formatDroppedMarkdownSnippet(fsPath, path.dirname(parentMd), settings));
          }
        }

        const srcPath = getMovableSourcePath(el);
        if (!srcPath) {
          continue;
        }
        const key = normalizeFsPath(srcPath);
        if (seenMove.has(key)) {
          continue;
        }
        seenMove.add(key);
        movePaths.push(srcPath);
      }

      if (uriLines.length > 0) {
        dataTransfer.set('text/uri-list', new vscode.DataTransferItem(uriLines.join('\r\n')));
      }
      if (markdownSnippets.length > 0) {
        dataTransfer.set('text/plain', new vscode.DataTransferItem(markdownSnippets.join('\n')));
      }
      if (movePaths.length > 0) {
        dataTransfer.set(HNE_TREE_MOVE_MIME, new vscode.DataTransferItem(movePaths));
      }
    },

    /** @param {vscode.TreeItem & Record<string, unknown>} target */
    async handleDrop(target, dataTransfer, _token) {
      const moveItem = dataTransfer.get(HNE_TREE_MOVE_MIME);
      if (moveItem) {
        const srcPaths = Array.isArray(moveItem.value) ? moveItem.value : [];
        const targetDir = getMoveTargetDir(provider, target);
        if (targetDir && srcPaths.length > 0) {
          await moveEntriesIntoDir(provider, targetDir, srcPaths);
        }
        return;
      }

      const sources = await readDroppedFileUris(dataTransfer);
      if (sources.length === 0) {
        return;
      }

      if (target?.isNoteItem && target.resourceUri?.fsPath && isFilePath(target.resourceUri.fsPath)) {
        await dropFilesOntoNote(provider, target.resourceUri.fsPath, sources);
        return;
      }

      if (target?.isAssetFolder && typeof target.dirPath === 'string' && isDirectoryPath(target.dirPath)) {
        await dropFilesIntoDirectory(provider, target.dirPath, sources);
      }
    },
  };
}

function registerClipboardCommands(context, provider, view) {
  treeClipboard.clear();
  treeClipboard.onDidChange = () => provider.refresh();
  context.subscriptions.push({
    dispose: () => {
      treeClipboard.onDidChange = null;
      treeClipboard.clear();
    },
  });

  for (const operation of /** @type {const} */ (['cut', 'copy'])) {
    context.subscriptions.push(
      vscode.commands.registerCommand(`harrixNotesExplorerHsk.${operation}`, (treeItemOrUri, selection) => {
        const paths = getMovableSourcePathsFromArg(
          Array.isArray(selection) && selection.length ? selection : treeItemOrUri,
          view,
        );
        if (paths.length === 0) {
          vscode.window.showErrorMessage('Select a note or folder in Harrix Notes (HSK).');
          return;
        }
        treeClipboard.set(operation, paths);
        const verb = operation === 'cut' ? 'Cut' : 'Copied';
        vscode.window.setStatusBarMessage(
          `${verb} ${paths.length} ${paths.length === 1 ? 'item' : 'items'} to clipboard`,
          1500,
        );
      }),
    );
  }

  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.paste', async (treeItemOrUri) => {
      if (!treeClipboard.canPaste) {
        return;
      }
      const targetDir = getMoveTargetDir(
        provider,
        /** @type {vscode.TreeItem & Record<string, unknown>} */ (treeItemOrUri),
      );
      if (!targetDir) {
        vscode.window.showErrorMessage('Select a folder or note to paste into.');
        return;
      }
      const operation = treeClipboard.operation;
      const paths = [...treeClipboard.paths];
      const transferred = await transferEntriesIntoDir(provider, targetDir, paths, operation || 'copy');
      if (operation === 'cut' && transferred > 0) {
        treeClipboard.clear();
      }
    }),
  );
}

module.exports = { createNoteAssetsDragAndDrop, registerClipboardCommands };
