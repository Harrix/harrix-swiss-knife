const crypto = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');
const vscode = require('vscode');
const { withAlwaysExpandContextValue } = require('./collapse-folders');
const { isInsideGitWorkTreeFs } = require('./git-commands');
const { isAssetFolderName, findFeaturedImagePath, noteDirHasAttachments } = require('./note-assets');
const {
  noteTitleCache,
  getSortDateNamesNewestFirst,
  getNoteDisplayLabel,
  getShowNoteFileNameBesideTitle,
  getNotesIconStyle,
  harrixIconUri,
  noteIconPathFromEmoji,
} = require('./note-display');
/** @hsk-sync:note-meta — title/date resolution (keep synced with pyssg + Android) */
const noteMeta = require('./note-meta');
const {
  normalizeFsPath,
  getNoteTreeParentDir,
  isFeaturedImageFileName,
  isDirectoryPath,
  hasMergedNoteFs,
  isNoteInNamedFolder,
  isPathInsideDir,
} = require('./note-paths');
/** Shared notes-tree / Icons Browse listing (no vscode dependency). */
const notesListing = require('./notes-listing');
const { treeClipboard } = require('./tree-state');

/**
 * Opaque TreeItem id so a parent path is never a string prefix of a child id.
 * @param {'f' | 'n'} kind
 * @param {string} fsPath
 */
function opaqueTreeItemId(kind, fsPath) {
  const hash = crypto.createHash('sha1').update(normalizeFsPath(fsPath)).digest('hex');
  return `${kind}:${hash}`;
}

/**
 * @typedef {{ path: string, name: string }} WorkspaceRootEntry
 * @typedef {import('./tree-state').FolderExpansionMemory} FolderExpansionMemory
 * @typedef {import('./tree-state').NoteAssetsVisibility} NoteAssetsVisibility
 */

class NotesProvider {
  /**
   * @param {WorkspaceRootEntry[]} rootEntries
   * @param {FolderExpansionMemory | null} expansionMemory
   * @param {NoteAssetsVisibility | null} assetsVisibility
   */
  constructor(rootEntries, expansionMemory, assetsVisibility) {
    /** @type {WorkspaceRootEntry[]} */
    this.rootEntries = Array.isArray(rootEntries) ? rootEntries.slice() : [];
    /** @type {FolderExpansionMemory | null} */
    this._expansion = expansionMemory;
    /** @type {NoteAssetsVisibility | null} */
    this._assetsVisibility = assetsVisibility;
    this._emitter = new vscode.EventEmitter();
    this.onDidChangeTreeData = this._emitter.event;
    /** @type {Set<string>} resolved fs paths */
    this._busyFolderPaths = new Set();
    /** @type {Map<string, Array<{id: string, title: string}>>} */
    this._templateTargets = new Map();
    // The optional CLI integration supplies more specific folder types.
    /** @type {(folder: { name: string, hasMerged: boolean, templateItems: Array<{id: string, title: string}> }) => string} */
    this.resolveFolderContext = ({ hasMerged }) => (hasMerged ? 'notesFolderWithMerged' : 'notesFolder');
    /** @type {Map<string, boolean>} normalized folder path -> inside git work tree */
    this._gitWorkTreeCache = new Map();
    /** @type {Map<string, vscode.TreeItem>} normalized folder path -> stable TreeItem */
    this._folderItems = new Map();
    /** @type {Map<string, vscode.TreeItem>} normalized note path -> stable TreeItem */
    this._noteItems = new Map();
    /** @type {Set<string>} note paths waiting for background title resolve */
    this._titleResolveQueued = new Set();
    /** @type {Set<string>} parent dirs that need a delayed re-sort after title updates */
    this._titleResolveParentsPendingSort = new Set();
    /** @type {ReturnType<typeof setTimeout> | null} */
    this._titleResolveTimer = null;
    /** @type {ReturnType<typeof setTimeout> | null} */
    this._titleResolveParentSortTimer = null;
    /** True when a resolved title differs from the label already shown */
    this._titleResolveDirty = false;
  }

  /** First workspace folder path (fallback for commands with no selection). */
  get rootPath() {
    return this.rootEntries[0]?.path;
  }

  /**
   * @param {WorkspaceRootEntry[]} rootEntries
   */
  setRootEntries(rootEntries) {
    this.rootEntries = Array.isArray(rootEntries) ? rootEntries.slice() : [];
    this.refresh();
  }

  /**
   * Longest matching workspace root that contains `fsPath`, or `undefined`.
   * @param {string} fsPath
   * @returns {WorkspaceRootEntry | undefined}
   */
  findRootForPath(fsPath) {
    /** @type {WorkspaceRootEntry | undefined} */
    let best;
    let bestLen = -1;
    for (const entry of this.rootEntries) {
      const rootNorm = normalizeFsPath(entry.path);
      if (rootNorm.length > bestLen && isPathInsideDir(fsPath, rootNorm)) {
        best = entry;
        bestLen = rootNorm.length;
      }
    }
    return best;
  }

  /**
   * @param {string} fsPath
   * @returns {boolean}
   */
  isWorkspaceRootPath(fsPath) {
    const norm = normalizeFsPath(fsPath);
    return this.rootEntries.some((entry) => normalizeFsPath(entry.path) === norm);
  }

  refresh() {
    this._clearCaches();
    this._emitter.fire();
  }

  dispose() {
    this._clearCaches();
    this._emitter.dispose();
  }

  _clearCaches() {
    this._gitWorkTreeCache.clear();
    this._folderItems.clear();
    this._noteItems.clear();
    noteTitleCache.clear();
    this._titleResolveQueued.clear();
    this._titleResolveParentsPendingSort.clear();
    this._titleResolveDirty = false;
    if (this._titleResolveTimer != null) {
      clearTimeout(this._titleResolveTimer);
      this._titleResolveTimer = null;
    }
    if (this._titleResolveParentSortTimer != null) {
      clearTimeout(this._titleResolveParentSortTimer);
      this._titleResolveParentSortTimer = null;
    }
  }

  /**
   * Queue content reads (YAML title + icon) after the tree has already painted.
   * Titles apply only when the setting is on; icons always apply once resolved.
   * @param {string[]} filePaths
   */
  scheduleNoteTitleResolve(filePaths) {
    if (!Array.isArray(filePaths) || filePaths.length === 0) {
      return;
    }
    for (const filePath of filePaths) {
      if (noteTitleCache.needsResolve(filePath)) {
        this._titleResolveQueued.add(normalizeFsPath(filePath));
      }
    }
    this._kickTitleResolve();
  }

  _kickTitleResolve() {
    if (this._titleResolveTimer != null || this._titleResolveQueued.size === 0) {
      return;
    }
    this._titleResolveTimer = setTimeout(() => {
      this._titleResolveTimer = null;
      this._runTitleResolveBatch();
    }, 0);
  }

  _runTitleResolveBatch() {
    /** @type {string[]} */
    const changedNotes = [];
    let processed = 0;
    for (const filePath of this._titleResolveQueued) {
      if (processed++ >= 12) break;
      this._titleResolveQueued.delete(filePath);
      if (noteTitleCache.resolveFromDisk(filePath).changed) {
        this._titleResolveDirty = true;
        changedNotes.push(filePath);
      }
    }

    // Update leaf labels immediately without re-listing parent folders (avoids
    // VS Code AsyncDataTree races when another workspace root is expanding).
    for (const filePath of changedNotes) {
      this._emitter.fire(this.createFileItem(filePath));
      // Year/date stems sort by name; a title change cannot reorder them.
      if (noteMeta.dateNameSortKey(noteMeta.noteStemFromName(filePath)) == null) {
        this._titleResolveParentsPendingSort.add(normalizeFsPath(getNoteTreeParentDir(filePath)));
      }
    }

    if (this._titleResolveQueued.size > 0) {
      this._kickTitleResolve();
      return;
    }

    if (!this._titleResolveDirty) {
      this._titleResolveParentsPendingSort.clear();
      return;
    }
    this._titleResolveDirty = false;
    this._scheduleParentSortRefresh();
  }

  /**
   * Debounce parent re-list so label-based sort can update after expand settles.
   * Firing parents immediately races concurrent getChildren for other roots.
   */
  _scheduleParentSortRefresh() {
    if (this._titleResolveParentSortTimer != null) {
      clearTimeout(this._titleResolveParentSortTimer);
    }
    this._titleResolveParentSortTimer = setTimeout(() => {
      this._titleResolveParentSortTimer = null;
      const parents = [...this._titleResolveParentsPendingSort];
      this._titleResolveParentsPendingSort.clear();
      for (const parentDir of parents) {
        this._fireFolderForTitleRefresh(parentDir);
      }
    }, 300);
  }

  /**
   * @param {string} parentDir
   */
  _fireFolderForTitleRefresh(parentDir) {
    // Fire the cached element for this path only — a fresh TreeItem can race
    // AsyncDataTree and attach another folder's children to the wrong row.
    if (this.isWorkspaceRootPath(parentDir)) {
      const entry = this.findRootForPath(parentDir);
      this._emitter.fire(this.createWorkspaceRootFolderItem(parentDir, entry?.name));
      return;
    }
    const cached = this._folderItems.get(normalizeFsPath(parentDir));
    if (cached) {
      this._emitter.fire(cached);
      return;
    }
    this._emitter.fire(this.createFolderItem(parentDir, path.basename(parentDir), this.folderDepthForPath(parentDir)));
  }

  /**
   * @param {string} folderPath
   * @returns {boolean}
   */
  isFolderInsideGitWorkTree(folderPath) {
    const key = normalizeFsPath(folderPath);
    if (this._gitWorkTreeCache.has(key)) {
      return /** @type {boolean} */ (this._gitWorkTreeCache.get(key));
    }
    const inside = isInsideGitWorkTreeFs(folderPath);
    this._gitWorkTreeCache.set(key, inside);
    return inside;
  }

  /** @param {Map<string, Array<{id: string, title: string}>>} map */
  setTemplateTargets(map) {
    this._templateTargets = map;
    this._emitter.fire();
  }

  /**
   * @param {string} folderPath
   * @returns {Array<{id: string, title: string}>}
   */
  getTemplatesForFolder(folderPath) {
    return this._templateTargets.get(normalizeFsPath(folderPath)) || [];
  }

  /**
   * @param {string} folderPath absolute or relative folder path
   * @param {boolean} busy
   */
  setFolderBusy(folderPath, busy) {
    const key = normalizeFsPath(folderPath);
    if (busy) {
      this._busyFolderPaths.add(key);
    } else {
      this._busyFolderPaths.delete(key);
    }
    this._emitter.fire();
  }

  isFolderBusy(folderPath) {
    return this._busyFolderPaths.has(normalizeFsPath(folderPath));
  }

  /** @param {string} noteDir */
  isNoteAssetsVisible(noteDir) {
    return this._assetsVisibility?.isVisible(noteDir);
  }

  /**
   * @param {string} noteDir
   * @param {boolean} visible
   */
  setNoteAssetsVisible(noteDir, visible) {
    if (this._assetsVisibility == null) {
      return;
    }
    this._assetsVisibility.setVisible(noteDir, visible);
    this._emitter.fire();
  }

  /** Hide attachments under every note. @returns {boolean} whether anything changed */
  hideAllNoteAssets() {
    if (this._assetsVisibility == null) {
      return false;
    }
    const changed = this._assetsVisibility.clearAll();
    if (changed) {
      this._emitter.fire();
    }
    return changed;
  }

  /**
   * Rebuild a note row and its attachment subtree (when attachments are shown).
   * @param {string} noteMdPath
   */
  refreshNoteAssets(noteMdPath) {
    const noteItem = this.createFileItem(noteMdPath);
    const parent = this.getParent(noteItem);
    // Refresh parent so the note TreeItem itself is rebuilt; children reload on expand.
    this._emitter.fire(parent);
    this._emitter.fire(noteItem);
  }

  getTreeItem(el) {
    // Rebuild notes so title/icon fires apply without re-listing the parent folder.
    if (el?.isNoteItem && el.resourceUri?.fsPath) {
      return this.createFileItem(el.resourceUri.fsPath);
    }
    return el;
  }

  /**
   * @param {vscode.TreeItem} a
   * @param {vscode.TreeItem} b
   */
  sortTreeItems(a, b) {
    const labelToString = (label) => {
      if (!label) return '';
      if (typeof label === 'string') return label;
      if (typeof label === 'object' && typeof label.label === 'string') return label.label;
      return String(label);
    };
    const nameOf = (item) => {
      if (item?.isNoteItem && item.resourceUri?.fsPath) {
        return noteMeta.noteStemFromName(item.resourceUri.fsPath);
      }
      const fsPath = item?.resourceUri?.fsPath || item?.dirPath;
      if (fsPath) {
        return path.basename(fsPath);
      }
      return labelToString(item?.label);
    };
    const aLabel = labelToString(a.label);
    const bLabel = labelToString(b.label);
    if (getSortDateNamesNewestFirst()) {
      return noteMeta.compareNamesNewestDatesFirst(nameOf(a), nameOf(b), aLabel, bLabel);
    }
    return aLabel.localeCompare(bLabel, undefined, {
      numeric: true,
      sensitivity: 'base',
    });
  }

  /**
   * @param {string} dir
   * @param {string | undefined} noteDirPath
   * @param {string | undefined} parentNoteMdPath
   */
  getAssetFolderChildren(dir, noteDirPath, parentNoteMdPath) {
    const entries = notesListing.safeReaddir(dir);
    const items = [];
    for (const entry of entries) {
      const fullPath = path.join(dir, entry.name);
      if (entry.isDirectory()) {
        items.push(this.createAssetFolderItem(fullPath, entry.name, noteDirPath, parentNoteMdPath));
      } else if (entry.isFile()) {
        items.push(this.createAssetFileItem(fullPath, entry.name, noteDirPath, parentNoteMdPath));
      }
    }
    return items.sort((a, b) => this.sortTreeItems(a, b));
  }

  /**
   * @param {string} noteDir
   * @param {string | undefined} parentNoteMdPath
   */
  getNoteAssetChildren(noteDir, parentNoteMdPath) {
    const entries = notesListing.safeReaddir(noteDir);
    const items = [];
    for (const entry of entries) {
      const fullPath = path.join(noteDir, entry.name);
      if (entry.isFile() && isFeaturedImageFileName(entry.name)) {
        items.push(this.createAssetFileItem(fullPath, entry.name, noteDir, parentNoteMdPath));
      } else if (entry.isDirectory() && isAssetFolderName(entry.name)) {
        items.push(this.createAssetFolderItem(fullPath, entry.name, noteDir, parentNoteMdPath));
      }
    }
    return items.sort((a, b) => this.sortTreeItems(a, b));
  }

  /**
   * @param {string} folderPath
   */
  folderDepthForPath(folderPath) {
    const root = this.findRootForPath(folderPath);
    if (!root) {
      return 1;
    }
    const rel = path.relative(root.path, folderPath);
    if (!rel || rel.startsWith('..')) {
      return 1;
    }
    const parts = rel.split(path.sep).filter(Boolean);
    return Math.max(1, parts.length);
  }

  /**
   * @param {vscode.TreeItem} element
   * @returns {vscode.TreeItem | undefined}
   */
  getParent(element) {
    if (!element) {
      return undefined;
    }

    if (element.isNoteItem && element.resourceUri?.fsPath) {
      const parentDir = getNoteTreeParentDir(element.resourceUri.fsPath);
      if (this.isWorkspaceRootPath(parentDir)) {
        return this.createWorkspaceRootFolderItem(parentDir);
      }
      return this.createFolderItem(parentDir, path.basename(parentDir), this.folderDepthForPath(parentDir));
    }

    if (
      (element.isAssetFolder || element.contextValue === 'noteAssetFile') &&
      element.resourceUri?.fsPath &&
      element.parentNoteMdPath
    ) {
      const itemPath = element.resourceUri.fsPath;
      const parentPath = path.dirname(itemPath);
      const noteDir = element.noteDirPath;
      if (noteDir && normalizeFsPath(parentPath) === normalizeFsPath(noteDir)) {
        return this.createFileItem(element.parentNoteMdPath);
      }
      if (isDirectoryPath(parentPath)) {
        return this.createAssetFolderItem(
          parentPath,
          path.basename(parentPath),
          element.noteDirPath,
          element.parentNoteMdPath,
        );
      }
    }

    if (element.dirPath && element.folderDepth != null && !element.isAssetFolder) {
      const parentDir = path.dirname(element.dirPath);
      if (this.isWorkspaceRootPath(element.dirPath)) {
        return undefined;
      }
      if (this.isWorkspaceRootPath(parentDir)) {
        return this.createWorkspaceRootFolderItem(parentDir);
      }
      if (normalizeFsPath(parentDir) === normalizeFsPath(element.dirPath)) {
        return undefined;
      }
      const depth = typeof element.folderDepth === 'number' ? Math.max(1, element.folderDepth - 1) : 1;
      return this.createFolderItem(parentDir, path.basename(parentDir), depth);
    }

    return undefined;
  }

  getChildren(element) {
    try {
      return this._getChildrenUnguarded(element);
    } catch (err) {
      const dir = element?.dirPath || '(root)';
      console.error(`[Harrix Notes HSK] getChildren failed for ${dir}:`, err);
      return [];
    }
  }

  /**
   * @param {vscode.TreeItem | undefined} element
   */
  _getChildrenUnguarded(element) {
    if (element?.isNoteItem && element.noteDirPath && this.isNoteAssetsVisible(element.noteDirPath)) {
      const noteMdPath = element.resourceUri?.fsPath;
      return this.getNoteAssetChildren(element.noteDirPath, noteMdPath);
    }
    if (element?.isAssetFolder && element.dirPath) {
      return this.getAssetFolderChildren(element.dirPath, element.noteDirPath, element.parentNoteMdPath);
    }

    if (!element) {
      return this.rootEntries.map((entry) => this.createWorkspaceRootFolderItem(entry.path, entry.name));
    }

    const dir = element.dirPath;
    if (!dir || !fs.existsSync(dir)) return [];

    const parentFolderDepth =
      element && typeof element.folderDepth === 'number' && Number.isFinite(element.folderDepth)
        ? element.folderDepth
        : 0;

    const specs = notesListing.collectNotesDirChildSpecs(dir, {
      templateCountFor: (folderPath) => this.getTemplatesForFolder(folderPath).length,
    });
    const items = specs.map((spec) =>
      spec.kind === 'folder'
        ? this.createFolderItem(spec.path, spec.name, parentFolderDepth + 1)
        : this.createFileItem(spec.path),
    );

    const sorted = items.sort((a, b) => this.sortTreeItems(a, b));
    const notePaths = sorted
      .filter((item) => item.isNoteItem && item.resourceUri?.fsPath)
      .map((item) => item.resourceUri.fsPath);
    this.scheduleNoteTitleResolve(notePaths);
    return sorted;
  }

  /**
   * Plain entries for the Icons Browse webview (same rules as the tree folder children).
   * Pass `null` / `undefined` for the multi-root workspace picker.
   *
   * @param {string | null | undefined} dirPath
   * @returns {Array<{ kind: 'folder' | 'note', path: string, name: string, label: string, iconEmoji: string, featuredIconPath: string, description: string }>}
   */
  listIconsBrowseEntries(dirPath) {
    if (dirPath == null || dirPath === '') {
      return this.rootEntries
        .map((entry) => {
          const item = this.createWorkspaceRootFolderItem(entry.path, entry.name);
          return {
            kind: /** @type {'folder'} */ ('folder'),
            path: entry.path,
            name: entry.name,
            label: typeof item.label === 'string' ? item.label : entry.name,
            iconEmoji: '',
            featuredIconPath: '',
            description: '',
            contextValue: String(item.contextValue || 'notesFolder'),
            isWorkspaceRoot: true,
          };
        })
        .sort((a, b) => a.label.localeCompare(b.label, undefined, { numeric: true, sensitivity: 'base' }));
    }

    const specs = notesListing.collectNotesDirChildSpecs(dirPath, {
      templateCountFor: (folderPath) => this.getTemplatesForFolder(folderPath).length,
    });

    /** @type {Array<{ kind: 'folder' | 'note', path: string, name: string, label: string, iconEmoji: string, featuredIconPath: string, description: string, contextValue: string, isWorkspaceRoot?: boolean }>} */
    const entries = [];
    /** @type {string[]} */
    const notePaths = [];

    for (const spec of specs) {
      if (spec.kind === 'folder') {
        const item = this.createFolderItem(spec.path, spec.name, 1);
        entries.push({
          kind: 'folder',
          path: spec.path,
          name: spec.name,
          label: spec.name,
          iconEmoji: '',
          featuredIconPath: '',
          description: '',
          contextValue: String(item.contextValue || 'notesFolder'),
        });
        continue;
      }

      notePaths.push(spec.path);
      if (noteTitleCache.needsResolve(spec.path)) {
        noteTitleCache.resolveFromDisk(spec.path);
      }
      const item = this.createFileItem(spec.path);
      const label = getNoteDisplayLabel(spec.path);
      const stem = noteMeta.noteStemFromName(spec.path);
      entries.push({
        kind: 'note',
        path: spec.path,
        name: stem,
        label,
        iconEmoji: noteTitleCache.getIconFast(spec.path) || '',
        featuredIconPath: findFeaturedImagePath(path.dirname(spec.path)) || '',
        description: label !== stem && getShowNoteFileNameBesideTitle() ? stem : '',
        contextValue: String(item.contextValue || 'note'),
      });
    }

    this.scheduleNoteTitleResolve(notePaths);
    return entries.sort((a, b) => a.label.localeCompare(b.label, undefined, { numeric: true, sensitivity: 'base' }));
  }

  /**
   * Folder metadata for the Icons Browse current-directory (empty-area) menu.
   *
   * @param {string | null | undefined} dirPath
   * @returns {{ kind: 'folder', path: string, name: string, label: string, contextValue: string, isWorkspaceRoot: boolean } | null}
   */
  getIconsBrowseFolderEntry(dirPath) {
    if (dirPath == null || dirPath === '') {
      return null;
    }
    if (this.isWorkspaceRootPath(dirPath)) {
      const root = this.findRootForPath(dirPath);
      const name = root?.name || path.basename(dirPath);
      const item = this.createWorkspaceRootFolderItem(dirPath, name);
      return {
        kind: 'folder',
        path: dirPath,
        name,
        label: typeof item.label === 'string' ? item.label : name,
        contextValue: String(item.contextValue || 'notesFolder'),
        isWorkspaceRoot: true,
      };
    }
    const name = path.basename(dirPath);
    const item = this.createFolderItem(dirPath, name, 1);
    return {
      kind: 'folder',
      path: dirPath,
      name,
      label: name,
      contextValue: String(item.contextValue || 'notesFolder'),
      isWorkspaceRoot: false,
    };
  }

  /**
   * @param {string} folderPath
   * @param {string} [displayName] workspace folder name (may differ from basename)
   */
  createWorkspaceRootFolderItem(folderPath, displayName) {
    const diskName = path.basename(folderPath);
    const entry = this.findRootForPath(folderPath);
    const label =
      (typeof displayName === 'string' && displayName.trim() ? displayName.trim() : '') ||
      (entry && typeof entry.name === 'string' && entry.name.trim() ? entry.name.trim() : '') ||
      diskName;
    const item = this.createFolderItem(folderPath, diskName, 1);
    item.label = label;
    item.folderDepth = 0;
    item.isWorkspaceRoot = true;
    item.tooltip = folderPath;
    const expanded = this._expansion == null ? true : this._expansion.isWorkspaceRootExpanded(folderPath);
    item.collapsibleState = expanded
      ? vscode.TreeItemCollapsibleState.Expanded
      : vscode.TreeItemCollapsibleState.Collapsed;
    return item;
  }

  createFolderItem(folderPath, name, folderDepth) {
    const depth =
      typeof folderDepth === 'number' && Number.isFinite(folderDepth) ? Math.max(1, Math.floor(folderDepth)) : 1;
    const expanded = this._expansion != null ? this._expansion.isExpanded(folderPath) : false;
    const collapsible = expanded ? vscode.TreeItemCollapsibleState.Expanded : vscode.TreeItemCollapsibleState.Collapsed;
    const key = normalizeFsPath(folderPath);
    let item = this._folderItems.get(key);
    if (!item) {
      item = new vscode.TreeItem(name, collapsible);
      item.id = opaqueTreeItemId('f', folderPath);
      this._folderItems.set(key, item);
    }
    item.resourceUri = vscode.Uri.file(folderPath);
    item.dirPath = folderPath;
    if (!item.isWorkspaceRoot) {
      item.label = name;
      item.folderDepth = depth;
      item.collapsibleState = collapsible;
    }
    item.tooltip = folderPath;
    item.templateItems = this.getTemplatesForFolder(folderPath);
    item.contextValue = this.resolveFolderContext({
      name,
      hasMerged: hasMergedNoteFs(folderPath, name),
      templateItems: item.templateItems,
    });
    if (this.isFolderInsideGitWorkTree(folderPath)) {
      const base = item.contextValue;
      item.contextValue = `git${base.charAt(0).toUpperCase()}${base.slice(1)}`;
    }
    // Git prefix capitalizes `notesFolder` → `gitNotesFolder`; menu when-clauses must
    // match that form. Always-expand is encoded in contextValue (not setContext alone).
    item.contextValue = withAlwaysExpandContextValue(item.contextValue, folderPath);
    const isCut = treeClipboard.isCutPath(folderPath);
    if (this.isFolderBusy(folderPath)) {
      item.iconPath = new vscode.ThemeIcon('loading~spin');
      item.description = '…';
    } else {
      item.description = undefined;
      if (getNotesIconStyle() === 'harrix') {
        item.iconPath = harrixIconUri('folder', isCut);
      } else {
        item.iconPath = isCut
          ? new vscode.ThemeIcon('folder', new vscode.ThemeColor('disabledForeground'))
          : vscode.ThemeIcon.Folder;
      }
    }
    return item;
  }

  createFileItem(filePath) {
    const noteDir = path.dirname(filePath);
    const stem = noteMeta.noteStemFromName(filePath);
    const displayName = getNoteDisplayLabel(filePath);
    const assetsVisible = this.isNoteAssetsVisible(noteDir);
    const key = normalizeFsPath(filePath);
    let item = this._noteItems.get(key);
    if (!item) {
      item = new vscode.TreeItem(
        displayName,
        assetsVisible ? vscode.TreeItemCollapsibleState.Expanded : vscode.TreeItemCollapsibleState.None,
      );
      item.id = opaqueTreeItemId('n', filePath);
      this._noteItems.set(key, item);
    }
    item.label = displayName;
    item.collapsibleState = assetsVisible
      ? vscode.TreeItemCollapsibleState.Expanded
      : vscode.TreeItemCollapsibleState.None;
    item.resourceUri = vscode.Uri.file(filePath);
    item.noteDirPath = noteDir;
    item.isNoteItem = true;
    if (displayName !== stem && getShowNoteFileNameBesideTitle()) {
      item.description = stem;
    } else {
      item.description = undefined;
    }
    item.command = {
      command: 'harrixNotesExplorerHsk.openNote',
      title: 'Open',
      arguments: [vscode.Uri.file(filePath)],
    };
    const tooltipLines = [filePath];
    if (displayName !== stem && getShowNoteFileNameBesideTitle()) {
      tooltipLines.push(`File: ${stem}`);
    }
    tooltipLines.push('', 'Drop files to copy into this note (featured-image → root, images → img, others → files).');
    item.tooltip = tooltipLines.join('\n');

    const movablePath = isNoteInNamedFolder(filePath) ? path.dirname(filePath) : filePath;
    const isCut = treeClipboard.isCutPath(movablePath);
    const emojiIcon = noteIconPathFromEmoji(noteTitleCache.getIconFast(filePath), isCut);
    const featuredPath = findFeaturedImagePath(noteDir);
    if (emojiIcon) {
      item.iconPath = emojiIcon;
    } else if (featuredPath) {
      item.iconPath = vscode.Uri.file(featuredPath);
    } else if (getNotesIconStyle() === 'harrix') {
      item.iconPath = harrixIconUri('note', isCut);
    } else {
      item.iconPath = new vscode.ThemeIcon('markdown', isCut ? new vscode.ThemeColor('disabledForeground') : undefined);
    }
    if (assetsVisible) {
      item.contextValue = 'noteWithAssets';
    } else if (noteDirHasAttachments(noteDir)) {
      item.contextValue = 'noteHasAttachments';
    } else {
      item.contextValue = 'note';
    }
    // Note/Note.md (same-name folder): enable folder-level context commands
    if (isNoteInNamedFolder(filePath)) {
      item.contextValue += 'NamedFolder';
    }
    if (this.isFolderInsideGitWorkTree(noteDir)) {
      const base = item.contextValue;
      item.contextValue = `git${base.charAt(0).toUpperCase()}${base.slice(1)}`;
    }
    return item;
  }

  /**
   * @param {string} filePath
   * @param {string} displayName
   * @param {string | undefined} noteDirPath
   * @param {string | undefined} parentNoteMdPath
   */
  createAssetFileItem(filePath, displayName, noteDirPath, parentNoteMdPath) {
    const item = new vscode.TreeItem(displayName, vscode.TreeItemCollapsibleState.None);
    item.id = `asset-file:${normalizeFsPath(filePath)}`;
    item.resourceUri = vscode.Uri.file(filePath);
    item.tooltip = filePath;
    item.noteDirPath = noteDirPath;
    item.parentNoteMdPath = parentNoteMdPath;
    item.command = {
      command: 'vscode.open',
      title: 'Open',
      arguments: [item.resourceUri],
    };
    const ext = path.extname(displayName).toLowerCase();
    const imageExts = new Set(['.png', '.jpg', '.jpeg', '.gif', '.webp', '.avif', '.svg', '.bmp', '.ico']);
    item.iconPath = imageExts.has(ext) ? vscode.Uri.file(filePath) : new vscode.ThemeIcon('file');
    item.contextValue = 'noteAssetFile';
    return item;
  }

  /**
   * @param {string} folderPath
   * @param {string} name
   * @param {string | undefined} noteDirPath
   * @param {string | undefined} parentNoteMdPath
   */
  createAssetFolderItem(folderPath, name, noteDirPath, parentNoteMdPath) {
    // Expanded so Show attachments / note-with-assets trees open nested folders fully.
    const item = new vscode.TreeItem(name, vscode.TreeItemCollapsibleState.Expanded);
    item.id = `asset-folder:${normalizeFsPath(folderPath)}`;
    item.resourceUri = vscode.Uri.file(folderPath);
    item.dirPath = folderPath;
    item.noteDirPath = noteDirPath;
    item.parentNoteMdPath = parentNoteMdPath;
    item.isAssetFolder = true;
    item.tooltip = `${folderPath}\n\nDrop files here to copy into this folder.`;
    item.iconPath = new vscode.ThemeIcon('folder');
    item.contextValue = 'noteAssetFolder';
    return item;
  }
}

module.exports = { NotesProvider };
