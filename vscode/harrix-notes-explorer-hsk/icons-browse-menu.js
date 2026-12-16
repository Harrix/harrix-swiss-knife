/**
 * Context menu for Icons Browse — mirrors `view/item/context` in package.json
 * for folders and notes (not asset rows).
 * `Open in Notes Icons Browse` stays on the Harrix Notes (HSK) tree only.
 */

const { contributes } = require('./package.json');
const CMD = {
  openNote: 'harrixNotesExplorerHsk.openNote',
  openNoteInEditor: 'harrixNotesExplorerHsk.openNoteInEditor',
  openNoteInPreview: 'harrixNotesExplorerHsk.openNoteInPreview',
  openNoteInVisualEditor: 'harrixNotesExplorerHsk.openNoteInVisualEditor',
  pinItem: 'harrixNotesExplorerHsk.pinItem',
  unpinItem: 'harrixNotesExplorerHsk.unpinItem',
  createNote: 'harrixNotesExplorerHsk.createNote',
  createMarpNote: 'harrixNotesExplorerHsk.createMarpNote',
  createJupyterNote: 'harrixNotesExplorerHsk.createJupyterNote',
  createFolder: 'harrixNotesExplorerHsk.createFolder',
  addFolderInNote: 'harrixNotesExplorerHsk.addFolderInNote',
  addFileInNote: 'harrixNotesExplorerHsk.addFileInNote',
  showNoteAssets: 'harrixNotesExplorerHsk.showNoteAssets',
  hideNoteAssets: 'harrixNotesExplorerHsk.hideNoteAssets',
  reloadNoteAssets: 'harrixNotesExplorerHsk.reloadNoteAssets',
  hideAllNoteAssets: 'harrixNotesExplorerHsk.hideAllNoteAssets',
  openMergedNote: 'harrixNotesExplorerHsk.openMergedNote',
  copyPath: 'harrixNotesExplorerHsk.copyPath',
  copyFilename: 'harrixNotesExplorerHsk.copyFilename',
  openInTerminal: 'harrixNotesExplorerHsk.openInTerminal',
  findInFolder: 'harrixNotesExplorerHsk.findInFolder',
  cut: 'harrixNotesExplorerHsk.cut',
  copy: 'harrixNotesExplorerHsk.copy',
  paste: 'harrixNotesExplorerHsk.paste',
  discardGitChangesInFolder: 'harrixNotesExplorerHsk.discardGitChangesInFolder',
  discardGitChangesInNote: 'harrixNotesExplorerHsk.discardGitChangesInNote',
  renameItem: 'harrixNotesExplorerHsk.renameItem',
  deleteItem: 'harrixNotesExplorerHsk.deleteItem',
  revealInOS: 'harrixNotesExplorerHsk.revealInOS',
  addAlwaysExpandFolder: 'harrixNotesExplorerHsk.addAlwaysExpandFolder',
  removeAlwaysExpandFolder: 'harrixNotesExplorerHsk.removeAlwaysExpandFolder',
  addAlwaysCollapseFolder: 'harrixNotesExplorerHsk.addAlwaysCollapseFolder',
  removeAlwaysCollapseFolder: 'harrixNotesExplorerHsk.removeAlwaysCollapseFolder',
};

// Optional actions come from the installed manifest. The public build omits them.
const titles = new Map(contributes.commands.map(({ command, title }) => [command, title]));
const folderActions = contributes.menus['view/item/context']
  .filter(
    ({ group, command }) =>
      group?.startsWith('2_notesCli@') &&
      command !== CMD.discardGitChangesInNote &&
      command !== CMD.discardGitChangesInFolder,
  )
  .map(({ command }) => item(command, titles.get(command)));

/**
 * @param {string} contextValue
 * @returns {{ base: string, isGit: boolean }}
 */
function parseContextValue(contextValue) {
  const cv = String(contextValue || '');
  if (cv.startsWith('git') && cv.length > 3) {
    return {
      isGit: true,
      base: cv.charAt(3).toLowerCase() + cv.slice(4),
    };
  }
  return { isGit: false, base: cv };
}

/**
 * @param {string} command
 * @param {string} title
 * @returns {{ type: 'item', command: string, title: string }}
 */
function item(command, title) {
  return { type: 'item', command, title };
}

/** @returns {{ type: 'separator' }} */
function sep() {
  return { type: 'separator' };
}

/**
 * @param {string} contextValue
 * @param {{
 *   canPaste?: boolean,
 *   openNotesInPreview?: boolean,
 *   isWorkspaceRoot?: boolean,
 *   background?: boolean,
 *   isPinned?: boolean,
 *   isAlwaysExpand?: boolean,
 *   isAlwaysCollapse?: boolean,
 * }} [opts]
 * @returns {Array<{ type: 'item', command: string, title: string } | { type: 'separator' }>}
 */
function buildIconsBrowseContextMenu(contextValue, opts) {
  const { base, isGit } = parseContextValue(contextValue);
  const canPaste = opts?.canPaste === true;
  const openNotesInPreview = opts?.openNotesInPreview !== false;
  const isWorkspaceRoot = opts?.isWorkspaceRoot === true;
  const pinned = opts?.isPinned === true;
  const cv = String(contextValue || '');
  const alwaysExpand = opts?.isAlwaysExpand === true || cv.includes('AlwaysExpand');
  const alwaysCollapse = opts?.isAlwaysCollapse === true || cv.includes('AlwaysCollapse');
  /** @type {Array<{ type: 'item', command: string, title: string } | { type: 'separator' }>} */
  const out = [];

  const pushPin = () => {
    out.push(item(pinned ? CMD.unpinItem : CMD.pinItem, pinned ? 'Unpin' : 'Pin'));
    out.push(sep());
  };

  const pushKeepMarks = () => {
    out.push(
      item(
        alwaysExpand ? CMD.removeAlwaysExpandFolder : CMD.addAlwaysExpandFolder,
        alwaysExpand ? 'Remove Always Expand' : 'Always Expand (Keep Always-Expand)',
      ),
    );
    out.push(
      item(
        alwaysCollapse ? CMD.removeAlwaysCollapseFolder : CMD.addAlwaysCollapseFolder,
        alwaysCollapse ? 'Remove Always Collapse' : 'Always Collapse (Keep Always-Collapse)',
      ),
    );
  };

  const pushCommonNav = () => {
    out.push(item(CMD.copyPath, 'Copy Path'));
    out.push(item(CMD.copyFilename, 'Copy Filename'));
    out.push(sep());
    out.push(item(CMD.openInTerminal, 'Open in Integrated Terminal'));
    out.push(item(CMD.findInFolder, 'Find in Folder...'));
  };

  const pushPaste = () => {
    if (canPaste) {
      out.push(sep());
      out.push(item(CMD.paste, 'Paste'));
    }
  };

  const pushCutCopyPaste = () => {
    if (isWorkspaceRoot) {
      pushPaste();
      return;
    }
    out.push(sep());
    out.push(item(CMD.cut, 'Cut'));
    out.push(item(CMD.copy, 'Copy'));
    if (canPaste) {
      out.push(item(CMD.paste, 'Paste'));
    }
  };

  const pushEdit = () => {
    out.push(sep());
    out.push(item(CMD.renameItem, 'Rename…'));
    out.push(item(CMD.deleteItem, 'Delete'));
    out.push(sep());
    out.push(item(CMD.revealInOS, 'Reveal in File Explorer'));
  };

  const pushFolderActions = () => {
    if (!isGit && !folderActions.length) return;
    out.push(sep());
    out.push(...folderActions);
    if (isGit) {
      out.push(item(CMD.discardGitChangesInFolder, 'Discard Git Changes in Folder…'));
    }
  };

  const pushNewNotes = () => {
    out.push(item(CMD.createNote, 'New Note…'));
    out.push(item(CMD.createMarpNote, 'New Marp Presentation…'));
    out.push(item(CMD.createJupyterNote, 'New Jupyter Notebook…'));
  };

  const pushCreateActions = () => {
    pushNewNotes();
    out.push(item(CMD.createFolder, 'New Folder…'));
    for (const [kind, action] of [
      ['Diary', 'newDiaryNote'],
      ['Dreams', 'newDreamNote'],
      ['Cases', 'newCasesNote'],
      ['TemplateTarget', 'addFromTemplate'],
    ]) {
      const command = `harrixNotesExplorerHsk.${action}`;
      if (base.includes(kind) && titles.has(command)) out.push(item(command, titles.get(command)));
    }
  };

  if (opts?.background === true) {
    pushCreateActions();
    pushPaste();
    out.push(sep());
    pushCommonNav();
    out.push(sep());
    out.push(item(CMD.revealInOS, 'Reveal in File Explorer'));
    return out;
  }

  if (base.startsWith('notesFolder')) {
    pushPin();
    pushKeepMarks();
    out.push(sep());
    pushCreateActions();
    if (base.includes('WithMerged')) {
      out.push(sep());
      out.push(item(CMD.openMergedNote, 'Show Merged Note'));
    }
    pushFolderActions();
    out.push(sep());
    pushCommonNav();
    pushCutCopyPaste();
    pushEdit();
    return out;
  }

  if (base.startsWith('note')) {
    pushPin();
    out.push(item(CMD.openNote, 'Open'));
    if (openNotesInPreview) {
      out.push(item(CMD.openNoteInEditor, 'Open in Editor'));
    } else {
      out.push(item(CMD.openNoteInPreview, 'Open in Preview'));
    }
    out.push(item(CMD.openNoteInVisualEditor, 'Open in Visual Editor'));
    out.push(sep());
    pushNewNotes();
    out.push(item(CMD.addFolderInNote, 'Add Folder in Note…'));
    out.push(item(CMD.addFileInNote, 'Add File in Note…'));

    if (base.includes('HasAttachments')) {
      out.push(sep());
      out.push(item(CMD.showNoteAssets, 'Show Attachments'));
    }
    if (base.includes('WithAssets')) {
      out.push(sep());
      out.push(item(CMD.hideNoteAssets, 'Hide Attachments'));
      out.push(item(CMD.reloadNoteAssets, 'Reload Attachments'));
      out.push(item(CMD.hideAllNoteAssets, 'Hide All Attachments'));
    }

    if (base.includes('NamedFolder')) {
      pushFolderActions();
    }
    if (isGit) {
      out.push(sep());
      out.push(item(CMD.discardGitChangesInNote, 'Discard Git Changes in Note…'));
    }

    out.push(sep());
    pushCommonNav();
    pushCutCopyPaste();
    pushEdit();
    return out;
  }

  // Fallback: basic actions
  pushCommonNav();
  pushCutCopyPaste();
  pushEdit();
  return out;
}

module.exports = {
  buildIconsBrowseContextMenu,
  parseContextValue,
  CMD,
};
