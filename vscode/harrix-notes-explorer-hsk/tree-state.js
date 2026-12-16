const vscode = require('vscode');
const { normalizeFsPath } = require('./note-paths');

function getRememberFolderExpansion() {
  const config = vscode.workspace.getConfiguration('harrixNotesExplorerHsk');
  return config.get('rememberFolderExpansion') !== false;
}

/**
 * Persists expanded/collapsed folder paths (normalized) in workspace state so the tree
 * restores after reload. Folders not in either set start collapsed when remembering is on.
 */
class FolderExpansionMemory {
  /**
   * @param {vscode.ExtensionContext} context
   */
  constructor(context) {
    this._context = context;
    this._key = 'harrixNotesExplorerHsk.folderExpansion.v1';
    const stored = context.workspaceState.get(this._key);
    this.expanded = new Set(
      Array.isArray(stored?.expanded) ? stored.expanded.map((x) => normalizeFsPath(String(x))) : [],
    );
    this.collapsed = new Set(
      Array.isArray(stored?.collapsed) ? stored.collapsed.map((x) => normalizeFsPath(String(x))) : [],
    );
    /** When true, read/write sets even if `rememberFolderExpansion` is off (collapse modes). */
    this._sessionOverride = false;
    /** Ignore expand/collapse view events while applying a collapse mode. */
    this._ignoreViewEvents = 0;
    /** @type {ReturnType<typeof setTimeout> | null} */
    this._saveTimer = null;
  }

  /**
   * @param {string} folderPath
   */
  isExpanded(folderPath) {
    if (!getRememberFolderExpansion() && !this._sessionOverride) {
      return false;
    }
    const key = normalizeFsPath(folderPath);
    if (this.collapsed.has(key)) {
      return false;
    }
    if (this.expanded.has(key)) {
      return true;
    }
    return false;
  }

  /**
   * Workspace root folder: expanded by default unless explicitly collapsed.
   * @param {string} folderPath
   */
  isWorkspaceRootExpanded(folderPath) {
    if (!getRememberFolderExpansion() && !this._sessionOverride) {
      return true;
    }
    const key = normalizeFsPath(folderPath);
    return !this.collapsed.has(key);
  }

  /** @param {string} folderPath */
  recordExpand(folderPath) {
    if (this._ignoreViewEvents > 0) {
      return;
    }
    if (!getRememberFolderExpansion() && !this._sessionOverride) {
      return;
    }
    const key = normalizeFsPath(folderPath);
    this.collapsed.delete(key);
    this.expanded.add(key);
    this._scheduleSave();
  }

  /** @param {string} folderPath */
  recordCollapse(folderPath) {
    if (this._ignoreViewEvents > 0) {
      return;
    }
    if (!getRememberFolderExpansion() && !this._sessionOverride) {
      return;
    }
    const key = normalizeFsPath(folderPath);
    this.expanded.delete(key);
    this.collapsed.add(key);
    this._scheduleSave();
  }

  /** Enable set-based expansion for collapse-mode apply (works with remember off). */
  beginSessionOverride() {
    this._sessionOverride = true;
  }

  /** Ignore TreeView expand/collapse events (programmatic collapse modes). */
  beginUiBatch() {
    this._ignoreViewEvents += 1;
  }

  endUiBatch() {
    this._ignoreViewEvents = Math.max(0, this._ignoreViewEvents - 1);
  }

  _scheduleSave() {
    if (this._saveTimer) {
      clearTimeout(this._saveTimer);
    }
    this._saveTimer = setTimeout(() => this.flush(), 250);
  }

  flush() {
    if (this._saveTimer) {
      clearTimeout(this._saveTimer);
      this._saveTimer = null;
    }
    return this._context.workspaceState.update(this._key, {
      expanded: Array.from(this.expanded),
      collapsed: Array.from(this.collapsed),
    });
  }
}

/**
 * Persists note folders whose attachments are shown in the tree.
 */
class NoteAssetsVisibility {
  /**
   * @param {vscode.ExtensionContext} context
   */
  constructor(context) {
    this._context = context;
    this._key = 'harrixNotesExplorerHsk.noteAssetsVisible.v1';
    const stored = context.workspaceState.get(this._key);
    this.visible = new Set(Array.isArray(stored) ? stored.map((x) => normalizeFsPath(String(x))) : []);
  }

  /** @param {string} noteDir */
  isVisible(noteDir) {
    return this.visible.has(normalizeFsPath(noteDir));
  }

  /**
   * @param {string} noteDir
   * @param {boolean} visible
   */
  setVisible(noteDir, visible) {
    const key = normalizeFsPath(noteDir);
    if (visible) {
      this.visible.add(key);
    } else {
      this.visible.delete(key);
    }
    void this._context.workspaceState.update(this._key, Array.from(this.visible));
  }

  /** Hide attachments for every note and persist the empty set. */
  clearAll() {
    if (this.visible.size === 0) {
      return false;
    }
    this.visible.clear();
    void this._context.workspaceState.update(this._key, []);
    return true;
  }
}

/** Context key: tree clipboard has a cut/copied note or folder. */
const HNE_CAN_PASTE_CONTEXT = 'harrixNotesExplorerHsk.canPaste';

/** In-memory clipboard for Cut / Copy / Paste in the notes tree. */
class TreeClipboard {
  constructor() {
    /** @type {string[]} */
    this.paths = [];
    /** @type {'copy' | 'cut' | null} */
    this.operation = null;
    /** @type {(() => void) | null} */
    this.onDidChange = null;
  }

  clear() {
    this.paths = [];
    this.operation = null;
    this._updateContext();
  }

  /**
   * @param {'copy' | 'cut'} operation
   * @param {string[]} paths
   */
  set(operation, paths) {
    this.operation = operation;
    this.paths = paths.filter(Boolean);
    this._updateContext();
  }

  get canPaste() {
    return this.paths.length > 0 && this.operation != null;
  }

  /** @param {string} fsPath */
  isCutPath(fsPath) {
    if (this.operation !== 'cut') {
      return false;
    }
    const key = normalizeFsPath(fsPath);
    return this.paths.some((cutPath) => normalizeFsPath(cutPath) === key);
  }

  _updateContext() {
    void vscode.commands.executeCommand('setContext', HNE_CAN_PASTE_CONTEXT, this.canPaste);
    this.onDidChange?.();
  }
}

const treeClipboard = new TreeClipboard();

module.exports = { treeClipboard, FolderExpansionMemory, NoteAssetsVisibility };
