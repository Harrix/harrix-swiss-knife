/**
 * Collapse / expand modes for the Harrix Notes (HSK) tree toolbar.
 *
 * Modes:
 * - `all` — collapse every folder
 * - `level1` — expand workspace roots only (first-level children visible, collapsed)
 * - `level2` — expand roots and their child folders
 * - `level1Keep` — like `level1`, plus Always-Expand folders (and ancestors);
 *   Always-Collapse folders stay collapsed unless needed as ancestors of Always-Expand
 * - `keepCurrentNote` — collapse all except the path to the active note
 * - `expandAll` — expand every folder under workspace roots
 */

const vscode = require('vscode');
const path = require('node:path');
const fs = require('node:fs');
const notesListing = require('./notes-listing');

const CONFIG_SECTION = 'harrixNotesExplorerHsk';
const DEFAULT_MODE_KEY = 'collapseFolders.defaultMode';
const ALWAYS_EXPAND_STATE_KEY = 'harrixNotesExplorerHsk.alwaysExpandFolders.v1';
const ALWAYS_COLLAPSE_STATE_KEY = 'harrixNotesExplorerHsk.alwaysCollapseFolders.v1';
const CTX_SELECTED_ALWAYS_EXPAND = 'harrixNotesExplorerHsk.selectedFolderAlwaysExpand';
const CTX_SELECTED_ALWAYS_COLLAPSE = 'harrixNotesExplorerHsk.selectedFolderAlwaysCollapse';
/** Appended to folder `contextValue` when the folder is in the always-expand list. */
const ALWAYS_EXPAND_CONTEXT_SUFFIX = 'AlwaysExpand';
/** Appended to folder `contextValue` when the folder is in the always-collapse list. */
const ALWAYS_COLLAPSE_CONTEXT_SUFFIX = 'AlwaysCollapse';

/** @typedef {'all' | 'level1' | 'level2' | 'level1Keep' | 'keepCurrentNote' | 'expandAll'} CollapseMode */

/** @type {Array<{ id: CollapseMode, label: string, description: string }>} */
const MODE_ITEMS = [
  {
    id: 'all',
    label: 'Collapse all',
    description: 'Collapse every folder',
  },
  {
    id: 'level1',
    label: 'Collapse to first level',
    description: 'Show root children (e.g. Notes-Diaries), keep them collapsed',
  },
  {
    id: 'level2',
    label: 'Collapse to second level',
    description: 'Expand one folder level under each root',
  },
  {
    id: 'level1Keep',
    label: 'Collapse to first level (Keep Always-Expand)',
    description: 'Default: first level + Always-Expand; Always-Collapse stays closed',
  },
  {
    id: 'keepCurrentNote',
    label: 'Collapse all except current note path',
    description: 'Keep folders leading to the active markdown note',
  },
  {
    id: 'expandAll',
    label: 'Expand all folders',
    description: 'Open every folder under workspace roots',
  },
];

/**
 * @typedef {object} CollapseFoldersDeps
 * @property {import('vscode').ExtensionContext} context
 * @property {import('vscode').TreeView<import('vscode').TreeItem>} view
 * @property {{
 *   rootEntries: Array<{ path: string, name: string }>,
 *   findRootForPath: (fsPath: string) => { path: string, name: string } | undefined,
 *   isWorkspaceRootPath: (fsPath: string) => boolean,
 *   folderDepthForPath: (folderPath: string) => number,
 *   createWorkspaceRootFolderItem: (folderPath: string, displayName?: string) => import('vscode').TreeItem,
 *   createFolderItem: (folderPath: string, name: string, folderDepth: number) => import('vscode').TreeItem,
 *   refresh: () => void,
 * }} provider
 * @property {{
 *   expanded: Set<string>,
 *   collapsed: Set<string>,
 *   recordExpand: (folderPath: string) => void,
 *   recordCollapse: (folderPath: string) => void,
 *   flush: () => Thenable<void>,
 *   beginSessionOverride?: () => void,
 *   beginUiBatch?: () => void,
 *   endUiBatch?: () => void,
 * }} expansionMemory
 * @property {(p: string) => string} normalizeFsPath
 * @property {() => string | undefined} getActiveMarkdownFsPath
 * @property {(filePath: string) => string} getNoteTreeParentDir
 */

/** @type {CollapseFoldersDeps | undefined} */
let deps;
/** @type {FolderMarkStore | undefined} */
let alwaysExpandStore;
/** @type {FolderMarkStore | undefined} */
let alwaysCollapseStore;

/**
 * Workspace-state set of folder paths for Always-Expand or Always-Collapse.
 * A folder may be in at most one of the two lists.
 */
class FolderMarkStore {
  /**
   * @param {import('vscode').ExtensionContext} context
   * @param {(p: string) => string} normalizeFsPath
   * @param {string} stateKey
   */
  constructor(context, normalizeFsPath, stateKey) {
    this._context = context;
    this._normalize = normalizeFsPath;
    this._stateKey = stateKey;
    const stored = context.workspaceState.get(stateKey);
    this._paths = new Set(Array.isArray(stored) ? stored.map((x) => this._normalize(String(x))).filter(Boolean) : []);
  }

  /** @returns {string[]} */
  list() {
    return Array.from(this._paths);
  }

  /** @param {string} folderPath */
  has(folderPath) {
    return this._paths.has(this._normalize(folderPath));
  }

  /**
   * @param {string} folderPath
   * @returns {Promise<boolean>} true if added
   */
  async add(folderPath) {
    const key = this._normalize(folderPath);
    if (this._paths.has(key)) {
      return false;
    }
    this._paths.add(key);
    await this._save();
    return true;
  }

  /**
   * @param {string} folderPath
   * @returns {Promise<boolean>} true if removed
   */
  async remove(folderPath) {
    const key = this._normalize(folderPath);
    if (!this._paths.has(key)) {
      return false;
    }
    this._paths.delete(key);
    await this._save();
    return true;
  }

  async _save() {
    await this._context.workspaceState.update(this._stateKey, Array.from(this._paths));
  }
}

/**
 * @param {CollapseFoldersDeps} nextDeps
 */
function activateCollapseFolders(nextDeps) {
  deps = nextDeps;
  alwaysExpandStore = new FolderMarkStore(nextDeps.context, nextDeps.normalizeFsPath, ALWAYS_EXPAND_STATE_KEY);
  alwaysCollapseStore = new FolderMarkStore(nextDeps.context, nextDeps.normalizeFsPath, ALWAYS_COLLAPSE_STATE_KEY);
  const { context, view } = nextDeps;

  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.collapseFolders', async () => {
      await runDefaultCollapseMode();
    }),
  );
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.collapseFoldersMenu', async () => {
      await pickAndRunCollapseMode();
    }),
  );
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.collapseFolders.all', async () => {
      await applyCollapseMode('all');
    }),
  );
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.collapseFolders.level1', async () => {
      await applyCollapseMode('level1');
    }),
  );
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.collapseFolders.level2', async () => {
      await applyCollapseMode('level2');
    }),
  );
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.collapseFolders.level1Keep', async () => {
      await applyCollapseMode('level1Keep');
    }),
  );
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.collapseFolders.keepCurrentNote', async () => {
      await applyCollapseMode('keepCurrentNote');
    }),
  );
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.collapseFolders.expandAll', async () => {
      await applyCollapseMode('expandAll');
    }),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.addAlwaysExpandFolder', async (treeItem) => {
      await setFolderKeepMark(folderPathFromTreeArg(treeItem), 'expand');
    }),
  );
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.removeAlwaysExpandFolder', async (treeItem) => {
      await clearFolderKeepMark(folderPathFromTreeArg(treeItem), 'expand');
    }),
  );
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.addAlwaysCollapseFolder', async (treeItem) => {
      await setFolderKeepMark(folderPathFromTreeArg(treeItem), 'collapse');
    }),
  );
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.removeAlwaysCollapseFolder', async (treeItem) => {
      await clearFolderKeepMark(folderPathFromTreeArg(treeItem), 'collapse');
    }),
  );

  context.subscriptions.push(
    view.onDidChangeSelection((e) => {
      const el = e.selection?.[0];
      const folderPath =
        el && typeof (/** @type {{ dirPath?: string }} */ (el).dirPath) === 'string'
          ? /** @type {{ dirPath: string }} */ (el).dirPath
          : undefined;
      void updateSelectedFolderKeepContext(folderPath);
    }),
  );

  context.subscriptions.push({
    dispose: () => {
      deps = undefined;
      alwaysExpandStore = undefined;
      alwaysCollapseStore = undefined;
      void vscode.commands.executeCommand('setContext', CTX_SELECTED_ALWAYS_EXPAND, false);
      void vscode.commands.executeCommand('setContext', CTX_SELECTED_ALWAYS_COLLAPSE, false);
    },
  });

  void updateSelectedFolderKeepContext(undefined);
}

/**
 * @returns {CollapseMode}
 */
function getDefaultCollapseMode() {
  const raw = vscode.workspace.getConfiguration(CONFIG_SECTION).get(DEFAULT_MODE_KEY, 'level1Keep');
  if (MODE_ITEMS.some((item) => item.id === raw)) {
    return /** @type {CollapseMode} */ (raw);
  }
  return 'level1Keep';
}

async function runDefaultCollapseMode() {
  await applyCollapseMode(getDefaultCollapseMode());
}

async function pickAndRunCollapseMode() {
  const defaultMode = getDefaultCollapseMode();
  const picks = MODE_ITEMS.map((item) => ({
    label: item.id === defaultMode ? `$(check) ${item.label}` : item.label,
    description: item.id === defaultMode ? 'Default' : item.description,
    detail: item.id === defaultMode ? item.description : undefined,
    mode: item.id,
  }));
  const chosen = await vscode.window.showQuickPick(picks, {
    title: 'Collapse / expand folders',
    placeHolder: 'Choose how to collapse or expand the notes tree',
  });
  if (!chosen) {
    return;
  }
  await applyCollapseMode(chosen.mode);
}

/**
 * @param {CollapseMode} mode
 */
async function applyCollapseMode(mode) {
  if (!deps || !alwaysExpandStore || !alwaysCollapseStore) {
    return;
  }
  const { view, provider, expansionMemory, normalizeFsPath, getActiveMarkdownFsPath, getNoteTreeParentDir } = deps;

  /** @type {Set<string>} */
  const toExpand = new Set();

  if (mode === 'expandAll') {
    for (const root of provider.rootEntries) {
      collectAllFoldersUnder(root.path, toExpand, normalizeFsPath);
    }
  } else if (mode === 'all') {
    // leave empty — everything collapsed
  } else if (mode === 'level1' || mode === 'level2' || mode === 'level1Keep') {
    const maxDepth = mode === 'level2' ? 1 : 0;
    for (const root of provider.rootEntries) {
      collectFoldersUpToDepth(root.path, maxDepth, toExpand, normalizeFsPath);
    }
    if (mode === 'level1Keep') {
      for (const folderPath of alwaysExpandStore.list()) {
        if (!fs.existsSync(folderPath)) {
          continue;
        }
        addFolderAndAncestors(folderPath, toExpand, provider, normalizeFsPath);
      }
    }
  } else if (mode === 'keepCurrentNote') {
    const notePath = getActiveMarkdownFsPath();
    if (notePath && provider.findRootForPath(notePath)) {
      const parentDir = getNoteTreeParentDir(notePath);
      addFolderAndAncestors(parentDir, toExpand, provider, normalizeFsPath);
    } else {
      // No active note in tree — fall back to first level
      for (const root of provider.rootEntries) {
        collectFoldersUpToDepth(root.path, 0, toExpand, normalizeFsPath);
      }
    }
  }

  applyAlwaysCollapseOverrides(toExpand, normalizeFsPath);

  expansionMemory.beginSessionOverride?.();
  expansionMemory.beginUiBatch?.();
  try {
    syncExpansionMemory(expansionMemory, provider, toExpand, normalizeFsPath);
    await expansionMemory.flush();

    // Stable TreeItem.id keeps prior UI expansion across refresh — collapse after
    // refresh, then reveal only the folders that should stay open.
    provider.refresh();
    await delay(40);
    await collapseTreeView(view);
    await delay(20);

    if (toExpand.size === 0) {
      return;
    }

    // Parents must expand before children exist in the tree; do a few depth passes.
    const maxDepth = Math.max(0, ...Array.from(toExpand, (folderPath) => provider.folderDepthForPath(folderPath)));
    const passes = Math.min(Math.max(maxDepth + 1, 1), 8);
    for (let pass = 0; pass < passes; pass += 1) {
      await revealFolders(view, provider, toExpand);
      await delay(25);
    }
  } finally {
    expansionMemory.endUiBatch?.();
  }
}

/**
 * @param {import('vscode').TreeView<import('vscode').TreeItem>} view
 */
async function collapseTreeView(view) {
  try {
    await view.collapseAll();
  } catch {
    // TreeView.collapseAll may throw if the view is not ready
  }
  try {
    await vscode.commands.executeCommand('workbench.actions.treeView.harrixNotesExplorerHsk.collapseAll');
  } catch {
    // Command id varies by VS Code version; ignore if missing
  }
}

/**
 * @param {CollapseFoldersDeps['expansionMemory']} expansionMemory
 * @param {CollapseFoldersDeps['provider']} provider
 * @param {Set<string>} toExpand
 * @param {(p: string) => string} normalizeFsPath
 */
function syncExpansionMemory(expansionMemory, provider, toExpand, normalizeFsPath) {
  expansionMemory.expanded.clear();
  expansionMemory.collapsed.clear();
  for (const key of toExpand) {
    expansionMemory.expanded.add(key);
  }
  for (const root of provider.rootEntries) {
    const key = normalizeFsPath(root.path);
    if (!toExpand.has(key)) {
      expansionMemory.collapsed.add(key);
    }
  }
}

/**
 * @param {import('vscode').TreeView<import('vscode').TreeItem>} view
 * @param {CollapseFoldersDeps['provider']} provider
 * @param {Set<string>} toExpand
 */
async function revealFolders(view, provider, toExpand) {
  const ordered = Array.from(toExpand).sort((a, b) => {
    const da = provider.folderDepthForPath(a);
    const db = provider.folderDepthForPath(b);
    if (da !== db) {
      return da - db;
    }
    return a.length - b.length;
  });

  for (const folderPath of ordered) {
    if (!fs.existsSync(folderPath)) {
      continue;
    }
    try {
      const item = treeItemForFolder(provider, folderPath);
      await view.reveal(item, { expand: true, focus: false, select: false });
    } catch {
      // Node may not be attached yet; skip
    }
  }
}

/**
 * @param {CollapseFoldersDeps['provider']} provider
 * @param {string} folderPath
 */
function treeItemForFolder(provider, folderPath) {
  if (provider.isWorkspaceRootPath(folderPath)) {
    const root = provider.findRootForPath(folderPath);
    return provider.createWorkspaceRootFolderItem(folderPath, root?.name);
  }
  const depth = provider.folderDepthForPath(folderPath);
  return provider.createFolderItem(folderPath, path.basename(folderPath), depth);
}

/**
 * Expand folders with relative depth <= maxDepth (0 = roots only).
 * @param {string} rootPath
 * @param {number} maxDepth
 * @param {Set<string>} out
 * @param {(p: string) => string} normalizeFsPath
 */
function collectFoldersUpToDepth(rootPath, maxDepth, out, normalizeFsPath) {
  out.add(normalizeFsPath(rootPath));
  if (maxDepth <= 0) {
    return;
  }

  /**
   * @param {string} dir
   * @param {number} depth
   */
  function walk(dir, depth) {
    for (const child of listChildFolderPaths(dir)) {
      out.add(normalizeFsPath(child));
      if (depth < maxDepth) {
        walk(child, depth + 1);
      }
    }
  }

  walk(rootPath, 1);
}

/**
 * @param {string} rootPath
 * @param {Set<string>} out
 * @param {(p: string) => string} normalizeFsPath
 */
function collectAllFoldersUnder(rootPath, out, normalizeFsPath) {
  out.add(normalizeFsPath(rootPath));
  for (const child of listChildFolderPaths(rootPath)) {
    collectAllFoldersUnder(child, out, normalizeFsPath);
  }
}

/**
 * @param {string} dir
 * @returns {string[]}
 */
function listChildFolderPaths(dir) {
  if (!fs.existsSync(dir)) {
    return [];
  }
  const specs = notesListing.collectNotesDirChildSpecs(dir, {});
  return specs.filter((spec) => spec.kind === 'folder').map((spec) => spec.path);
}

/**
 * @param {string} folderPath
 * @param {Set<string>} out
 * @param {CollapseFoldersDeps['provider']} provider
 * @param {(p: string) => string} normalizeFsPath
 */
function addFolderAndAncestors(folderPath, out, provider, normalizeFsPath) {
  const root = provider.findRootForPath(folderPath);
  if (!root) {
    return;
  }
  const rootNorm = normalizeFsPath(root.path);
  let current = path.resolve(folderPath);
  const guard = new Set();
  while (true) {
    const key = normalizeFsPath(current);
    if (guard.has(key)) {
      break;
    }
    guard.add(key);
    out.add(key);
    if (key === rootNorm) {
      break;
    }
    const parent = path.dirname(current);
    if (normalizeFsPath(parent) === key) {
      break;
    }
    current = parent;
  }
}

/**
 * @param {unknown} treeItem
 * @returns {string | undefined}
 */
function folderPathFromTreeArg(treeItem) {
  if (!treeItem || typeof treeItem !== 'object') {
    return undefined;
  }
  const withDir = /** @type {{ dirPath?: string, resourceUri?: import('vscode').Uri }} */ (treeItem);
  if (typeof withDir.dirPath === 'string' && withDir.dirPath) {
    return withDir.dirPath;
  }
  const uri = withDir.resourceUri;
  if (uri && typeof uri.fsPath === 'string' && fs.existsSync(uri.fsPath) && fs.statSync(uri.fsPath).isDirectory()) {
    return uri.fsPath;
  }
  return undefined;
}

/**
 * @param {string | undefined} folderPath
 * @returns {boolean}
 */
function isAlwaysExpandFolder(folderPath) {
  return Boolean(folderPath && alwaysExpandStore?.has(folderPath));
}

/**
 * @param {string | undefined} folderPath
 * @returns {boolean}
 */
function isAlwaysCollapseFolder(folderPath) {
  return Boolean(folderPath && alwaysCollapseStore?.has(folderPath));
}

/**
 * Mark folder `contextValue` for Always-Expand or Always-Collapse (menu when-clauses).
 * Only one suffix is applied — the marks are mutually exclusive.
 *
 * @param {string} contextValue
 * @param {string | undefined} folderPath
 * @returns {string}
 */
function withAlwaysExpandContextValue(contextValue, folderPath) {
  const suffixRe = new RegExp(`(${ALWAYS_EXPAND_CONTEXT_SUFFIX}|${ALWAYS_COLLAPSE_CONTEXT_SUFFIX})$`);
  const base = String(contextValue || '').replace(suffixRe, '');
  if (!base) {
    return base;
  }
  if (isAlwaysExpandFolder(folderPath)) {
    return `${base}${ALWAYS_EXPAND_CONTEXT_SUFFIX}`;
  }
  if (isAlwaysCollapseFolder(folderPath)) {
    return `${base}${ALWAYS_COLLAPSE_CONTEXT_SUFFIX}`;
  }
  return base;
}

/**
 * Drop Always-Collapse folders from the expand set, except ancestors needed to
 * reach Always-Expand folders (those stay open so the expand mark can work).
 *
 * @param {Set<string>} toExpand
 * @param {(p: string) => string} normalizeFsPath
 */
function applyAlwaysCollapseOverrides(toExpand, normalizeFsPath) {
  if (!alwaysCollapseStore || !alwaysExpandStore || !deps) {
    return;
  }
  /** @type {Set<string>} */
  const requiredAncestors = new Set();
  for (const folderPath of alwaysExpandStore.list()) {
    if (!fs.existsSync(folderPath)) {
      continue;
    }
    addFolderAndAncestors(folderPath, requiredAncestors, deps.provider, normalizeFsPath);
  }
  for (const folderPath of alwaysCollapseStore.list()) {
    const key = normalizeFsPath(folderPath);
    if (requiredAncestors.has(key)) {
      continue;
    }
    toExpand.delete(key);
  }
}

/**
 * @param {'expand' | 'collapse'} mark
 * @param {string | undefined} folderPath
 */
async function setFolderKeepMark(folderPath, mark) {
  if (!folderPath || !alwaysExpandStore || !alwaysCollapseStore) {
    return;
  }
  if (mark === 'expand') {
    await alwaysCollapseStore.remove(folderPath);
    const added = await alwaysExpandStore.add(folderPath);
    if (added) {
      vscode.window.setStatusBarMessage(`Always Expand (Keep Always-Expand): ${path.basename(folderPath)}`, 2500);
    }
  } else {
    await alwaysExpandStore.remove(folderPath);
    const added = await alwaysCollapseStore.add(folderPath);
    if (added) {
      vscode.window.setStatusBarMessage(`Always Collapse (Keep Always-Collapse): ${path.basename(folderPath)}`, 2500);
    }
  }
  await updateSelectedFolderKeepContext(folderPath);
  deps?.provider.refresh();
}

/**
 * @param {'expand' | 'collapse'} mark
 * @param {string | undefined} folderPath
 */
async function clearFolderKeepMark(folderPath, mark) {
  if (!folderPath || !alwaysExpandStore || !alwaysCollapseStore) {
    return;
  }
  const store = mark === 'expand' ? alwaysExpandStore : alwaysCollapseStore;
  const removed = await store.remove(folderPath);
  if (removed) {
    const label = mark === 'expand' ? 'Always Expand' : 'Always Collapse';
    vscode.window.setStatusBarMessage(`Removed ${label}: ${path.basename(folderPath)}`, 2500);
  }
  await updateSelectedFolderKeepContext(folderPath);
  deps?.provider.refresh();
}

/**
 * @param {string | undefined} folderPath
 */
async function updateSelectedFolderKeepContext(folderPath) {
  await vscode.commands.executeCommand('setContext', CTX_SELECTED_ALWAYS_EXPAND, isAlwaysExpandFolder(folderPath));
  await vscode.commands.executeCommand('setContext', CTX_SELECTED_ALWAYS_COLLAPSE, isAlwaysCollapseFolder(folderPath));
}

/**
 * @param {number} ms
 */
function delay(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

module.exports = {
  activateCollapseFolders,
  MODE_ITEMS,
  getDefaultCollapseMode,
  isAlwaysExpandFolder,
  isAlwaysCollapseFolder,
  withAlwaysExpandContextValue,
  ALWAYS_EXPAND_CONTEXT_SUFFIX,
  ALWAYS_COLLAPSE_CONTEXT_SUFFIX,
};
