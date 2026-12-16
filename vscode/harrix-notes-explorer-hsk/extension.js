const vscode = require('vscode');
const { activateCollapseFolders } = require('./collapse-folders');
const { registerFileCommands } = require('./file-commands');
const { registerGitCommands } = require('./git-commands');
/** hsk integration — see harrix-cli.js and HARRIX_CLI.md */
const harrixCli = require('./harrix-cli');
const { activateIconsBrowse } = require('./icons-browse');
const { registerPreviewCopyMarkdownPlugin, registerPreviewCopyConfigRefresh } = require('./markdown-preview');
/** @hsk-sync:new-note — in-extension New note (no CLI) */
const { activateNewNote } = require('./new-note');
const { findFeaturedImagePath } = require('./note-assets');
const { registerNoteCommands } = require('./note-commands');
const { getNoteDisplayLabel, noteTitleCache } = require('./note-display');
const {
  materializeDroppedFilesForNote,
  getNoteDropSettings,
  formatDroppedMarkdownSnippet,
  toMarkdownRelativePath,
  registerMarkdownRelativeLinkDropProvider,
} = require('./note-drop');
/** @hsk-sync:note-meta — title/date resolution (keep synced with pyssg + Android) */
const noteMeta = require('./note-meta');
const { openHarrixNote } = require('./note-open');
const {
  noteUriFromTreeArg,
  normalizeFsPath,
  getNoteTreeParentDir,
  isDirectoryPath,
  isFilePath,
  uriToFsPath,
  resolveNotesFolderFsPath,
} = require('./note-paths');
/** Shared notes-tree / Icons Browse listing (no vscode dependency). */
const notesListing = require('./notes-listing');
const { NotesProvider } = require('./notes-provider');
const { activatePinnedBrowse } = require('./pinned-browse');
const {
  registerOpenMediaExternallyCommand,
  startOpenMediaHttpServer,
  stopOpenMediaHttpServer,
} = require('./preview-media');
const { getActiveMarkdownFsPath, registerTreeEvents } = require('./tree-navigation');
const { FolderExpansionMemory, NoteAssetsVisibility, treeClipboard } = require('./tree-state');
const { createNoteAssetsDragAndDrop, registerClipboardCommands } = require('./tree-transfer');
const { activateVisualEditor } = require('./visual-editor');

/**
 * @returns {Array<{path: string, name: string}>}
 */
function getWorkspaceRootEntries() {
  return (vscode.workspace.workspaceFolders ?? []).map((folder) => ({
    path: folder.uri.fsPath,
    name: folder.name,
  }));
}

function activate(context) {
  // Register commands synchronously, including in windows without a workspace.
  // Preview restoration must not wait for the optional local media server.
  activateWorkbench(context);
  void startOpenMediaHttpServer().catch((err) => {
    console.error('[Harrix Notes HSK] open-media HTTP server failed:', err);
  });
  return registerPreviewCopyMarkdownPlugin();
}

// The manifest switches button IDs via config.* when clauses. Keep the original
// handlers (including tree selection and editor URI arguments) for both icons.
function registerDefaultIconCommands(context) {
  const suffix = '.defaultIcon';
  for (const { command } of context.extension.packageJSON.contributes.commands) {
    if (!command.endsWith(suffix)) continue;
    const original = command.slice(0, -suffix.length);
    context.subscriptions.push(
      vscode.commands.registerCommand(command, (...args) => vscode.commands.executeCommand(original, ...args)),
    );
  }
}

function activateWorkbench(context) {
  registerDefaultIconCommands(context);
  registerOpenMediaExternallyCommand(context);
  registerPreviewCopyConfigRefresh(context);
  activateVisualEditor(context, {
    noteUriFromTreeArg,
    materializeDroppedFilesForNote,
    getNoteDropSettings,
    formatDroppedMarkdownSnippet,
    toMarkdownRelativePath,
  });

  const expansionMemory = new FolderExpansionMemory(context);
  context.subscriptions.push({
    dispose: () => {
      void expansionMemory.flush();
    },
  });

  const assetsVisibility = new NoteAssetsVisibility(context);

  const provider = new NotesProvider(getWorkspaceRootEntries(), expansionMemory, assetsVisibility);
  context.subscriptions.push(provider);
  registerMarkdownRelativeLinkDropProvider(context, provider);
  const view = vscode.window.createTreeView('harrixNotesExplorerHsk', {
    treeDataProvider: provider,
    // Custom collapse modes replace the built-in Collapse All control.
    showCollapseAll: false,
    dragAndDropController: createNoteAssetsDragAndDrop(provider),
  });
  context.subscriptions.push(view);

  try {
    activateCollapseFolders({
      context,
      view,
      provider,
      expansionMemory,
      normalizeFsPath,
      getActiveMarkdownFsPath,
      getNoteTreeParentDir,
    });
  } catch (err) {
    console.error('[Harrix Notes HSK] collapse folders setup failed:', err);
  }

  context.subscriptions.push(
    vscode.workspace.onDidChangeWorkspaceFolders(() => {
      provider.setRootEntries(getWorkspaceRootEntries());
    }),
  );

  const openNote = (uri) => openHarrixNote(uri, 'primary');
  activateIconsBrowse({
    context,
    provider,
    getCanPaste: () => treeClipboard.canPaste,
    getCutPaths: () => (treeClipboard.operation === 'cut' ? [...treeClipboard.paths] : []),
    openNote,
  });

  activatePinnedBrowse({
    context,
    provider,
    openNote,
    getNoteDisplayLabel,
    getNoteIcon: (filePath) => noteTitleCache.getIconFast(filePath) || '',
    findFeaturedImagePath: (noteDir) => findFeaturedImagePath(noteDir) || '',
    noteStemFromPath: noteMeta.noteStemFromName,
    isMd: notesListing.isMd,
    isDirectoryPath,
    isFilePath,
    uriToFsPath,
    noteUriFromTreeArg,
  });

  activateNewNote({
    context,
    provider,
    uriToFsPath,
    isDirectoryPath,
    isFilePath,
  });

  harrixCli.activateHarrixCliIntegration({
    context,
    provider,
    uriToFsPath,
    isDirectoryPath,
    isFilePath,
    normalizeFsPath,
    resolveNotesFolderFsPath,
  });

  registerGitCommands(context, provider);
  registerFileCommands(context, provider);
  registerClipboardCommands(context, provider, view);
  registerNoteCommands(context, provider, view);
  registerTreeEvents(context, provider, view, expansionMemory);
}

function deactivate() {
  stopOpenMediaHttpServer();
}

module.exports = { activate, deactivate };
