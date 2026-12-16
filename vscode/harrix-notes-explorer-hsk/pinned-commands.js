/** Workspace pins shared by the tree, Markdown editors and the Icons Browse bar. */
const path = require('node:path');
const vscode = require('vscode');
const { findFeaturedImagePath } = require('./note-assets');
const { getNoteDisplayLabel, noteTitleCache } = require('./note-display');
const { isDirectoryPath, isFilePath, noteUriFromTreeArg } = require('./note-paths');
const { isMd } = require('./notes-listing');
const { createPinnedStore } = require('./pinned-items');

const ACTIVE_PINNED = 'harrixNotesExplorerHsk.activeNotePinned';

/**
 * @param {import('vscode').ExtensionContext} context
 * @param {import('./notes-provider').NotesProvider} provider
 * @param {() => void} onChange
 */
function registerPinnedCommands(context, provider, onChange) {
  const store = createPinnedStore(context, {
    getConfiguration: () => vscode.workspace.getConfiguration('harrixNotesExplorerHsk'),
  });

  function updateEditor() {
    const uri = vscode.window.activeTextEditor?.document?.uri;
    const pinned = uri?.scheme === 'file' && isMd(uri.fsPath) && store.isPinned(uri.fsPath);
    return vscode.commands.executeCommand('setContext', ACTIVE_PINNED, pinned);
  }

  async function prune() {
    const { changed } = await store.pruneMissing();
    if (changed) onChange();
    await updateEditor();
  }

  /**
   * @param {string} fsPath
   * @param {import('./pinned-items').PinnedKind} kind
   * @returns {Omit<import('./pinned-items').PinnedItem, 'id'>}
   */
  function describe(fsPath, kind) {
    if (kind === 'note') {
      return {
        kind,
        path: fsPath,
        title: getNoteDisplayLabel(fsPath),
        icon: noteTitleCache.getIconFast(fsPath),
        featuredIconPath: findFeaturedImagePath(path.dirname(fsPath)) || '',
        fileName: path.basename(fsPath),
      };
    }
    const root = provider.isWorkspaceRootPath(fsPath) && provider.findRootForPath(fsPath);
    return { kind: root ? 'home' : 'folder', path: fsPath, title: root ? root.name : path.basename(fsPath) };
  }

  function entries() {
    const items = store.list();
    provider.scheduleNoteTitleResolve(items.filter((item) => item.kind === 'note').map((item) => item.path));
    return items.map((item) => ({ id: item.id, ...describe(item.path, item.kind) }));
  }

  async function changePin(arg, action) {
    const fsPath = arg?.dirPath || (arg?.isNoteItem && arg.path) || noteUriFromTreeArg(arg)?.fsPath;
    if (action === 'unpin' || (action === 'togglePin' && fsPath && store.isPinned(fsPath))) {
      const key = arg?.id && store.isPinnedId(arg.id) ? arg.id : fsPath;
      if (!key || !(await store.unpin(key)).ok) return;
    } else {
      const folder = fsPath && isDirectoryPath(fsPath);
      if (!folder && !(fsPath && isMd(fsPath) && isFilePath(fsPath))) {
        void vscode.window.showErrorMessage('Select a notes folder or markdown note to pin.');
        return;
      }
      const result = await store.pin(describe(fsPath, folder ? 'folder' : 'note'));
      if (!result.ok) {
        if (result.reason === 'full') {
          void vscode.window.showWarningMessage(
            `Pinned list is full (max ${store.maxItems()}). Unpin something first or raise harrixNotesExplorerHsk.pinned.maxItems.`,
          );
        }
        return;
      }
    }
    onChange();
    await updateEditor();
  }

  for (const action of ['pin', 'unpin', 'togglePin']) {
    context.subscriptions.push(
      vscode.commands.registerCommand(`harrixNotesExplorerHsk.${action}Item`, (arg) => changePin(arg, action)),
    );
  }
  context.subscriptions.push(
    vscode.window.onDidChangeActiveTextEditor(updateEditor),
    provider.onDidChangeTreeData((element) => {
      if (!element) void prune();
    }),
    { dispose: () => void vscode.commands.executeCommand('setContext', ACTIVE_PINNED, false) },
  );
  void prune();

  return {
    entries,
    isPinned: store.isPinned,
    /** @param {string} id
     * @param {-1 | 1} delta */
    async move(id, delta) {
      if ((await store.move(id, delta)).ok) onChange();
    },
  };
}

module.exports = { registerPinnedCommands };
