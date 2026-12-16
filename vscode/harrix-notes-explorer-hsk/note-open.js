const vscode = require('vscode');
const { isFilePath } = require('./note-paths');

/**
 * @param {number} viewColumn
 */
async function focusEditorGroupByViewColumn(viewColumn) {
  if (viewColumn === vscode.ViewColumn.One || viewColumn === 1) {
    await vscode.commands.executeCommand('workbench.action.focusFirstEditorGroup');
    return;
  }
  if (viewColumn === vscode.ViewColumn.Two || viewColumn === 2) {
    await vscode.commands.executeCommand('workbench.action.focusSecondEditorGroup');
    return;
  }
  if (viewColumn === vscode.ViewColumn.Three || viewColumn === 3) {
    await vscode.commands.executeCommand('workbench.action.focusThirdEditorGroup');
  }
}

/**
 * Closes every tab in editor groups to the right of the leftmost group.
 * Used when leaving split (editor left, preview right) on a simple note click.
 */
async function closeTabsInRightSplitGroups() {
  const closeRightGroupsWithCommands = async () => {
    let groups = vscode.window.tabGroups.all;
    let guard = 0;
    while (groups.length > 1 && guard < 10) {
      guard += 1;
      const minColumn = Math.min(...groups.map((g) => g.viewColumn ?? vscode.ViewColumn.One));
      const rightGroup = groups.find((g) => (g.viewColumn ?? vscode.ViewColumn.One) > minColumn);
      if (!rightGroup) {
        break;
      }
      await focusEditorGroupByViewColumn(rightGroup.viewColumn ?? vscode.ViewColumn.Two);
      await vscode.commands.executeCommand('workbench.action.closeEditorsInGroup');
      groups = vscode.window.tabGroups.all;
    }
  };

  const groups = vscode.window.tabGroups.all;
  if (groups.length <= 1) {
    return;
  }

  const columns = groups.map((g) => g.viewColumn ?? vscode.ViewColumn.One);
  const minColumn = Math.min(...columns);

  if (vscode.window.tabGroups?.close) {
    for (const group of groups) {
      const col = group.viewColumn ?? vscode.ViewColumn.One;
      if (col <= minColumn) {
        continue;
      }
      for (const tab of [...group.tabs]) {
        try {
          await vscode.window.tabGroups.close(tab);
        } catch {
          // ignore
        }
      }
    }
    if (vscode.window.tabGroups.all.length > 1) {
      await closeRightGroupsWithCommands();
    }
    return;
  }

  await closeRightGroupsWithCommands();
}

/**
 * @param {number} maxColumnToKeep
 */
async function closeEditorGroupsRightOfColumn(maxColumnToKeep) {
  const groups = vscode.window.tabGroups.all;
  for (const group of groups) {
    const col = group.viewColumn ?? vscode.ViewColumn.One;
    if (col <= maxColumnToKeep) {
      continue;
    }
    if (vscode.window.tabGroups?.close) {
      for (const tab of [...group.tabs]) {
        try {
          await vscode.window.tabGroups.close(tab);
        } catch {
          // ignore
        }
      }
    }
  }

  let remaining = vscode.window.tabGroups.all;
  let guard = 0;
  while (remaining.some((g) => (g.viewColumn ?? vscode.ViewColumn.One) > maxColumnToKeep) && guard < 10) {
    guard += 1;
    const overflow = remaining.find((g) => (g.viewColumn ?? vscode.ViewColumn.One) > maxColumnToKeep);
    if (!overflow) {
      break;
    }
    await focusEditorGroupByViewColumn(overflow.viewColumn ?? vscode.ViewColumn.Three);
    await vscode.commands.executeCommand('workbench.action.closeEditorsInGroup');
    remaining = vscode.window.tabGroups.all;
  }
}

/**
 * Closes all non-text editor tabs in the given column (preview, webview, custom editors).
 * @param {number} viewColumn
 */
async function closeNonTextTabsInColumn(viewColumn) {
  if (!vscode.window.tabGroups?.close) {
    return;
  }
  const group = vscode.window.tabGroups.all.find((g) => (g.viewColumn ?? vscode.ViewColumn.One) === viewColumn);
  if (!group) {
    return;
  }
  for (const tab of [...group.tabs]) {
    const input = tab.input;
    if (input instanceof vscode.TabInputText) {
      continue;
    }
    try {
      await vscode.window.tabGroups.close(tab);
    } catch {
      // ignore
    }
  }
}

/** @param {number} ms */
function delay(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

/**
 * After opening preview on the right, VS Code may add/sync a preview tab in the left group.
 * Keep only the text editor active in column 1.
 * @param {vscode.Uri} uri
 */
async function focusSourceEditorInLeftColumn(uri) {
  const leftColumn = vscode.ViewColumn.One;

  // VS Code spawns the duplicate preview tab asynchronously, so retry several times.
  for (let i = 0; i < 8; i++) {
    await closeNonTextTabsInColumn(leftColumn);
    await delay(100);
  }

  await focusEditorGroupByViewColumn(leftColumn);
  try {
    await vscode.window.showTextDocument(uri, {
      viewColumn: leftColumn,
      preview: false,
      preserveFocus: false,
    });
  } catch {
    // ignore
  }
}

/**
 * @param {vscode.Uri} uri
 * @param {'editorLeft' | 'previewLeft'} layout
 */
async function openHarrixNoteSplit(uri, layout) {
  const leftColumn = vscode.ViewColumn.One;
  const rightColumn = vscode.ViewColumn.Two;

  const openSourceInColumn = async (viewColumn) => {
    try {
      await vscode.window.showTextDocument(uri, {
        viewColumn,
        preview: false,
        preserveFocus: false,
      });
    } catch {
      await vscode.commands.executeCommand('vscode.open', uri);
    }
  };

  const openPreviewLockedInActiveColumn = async () => {
    try {
      await vscode.commands.executeCommand('markdown.showPreview', uri, undefined, { locked: true });
      return true;
    } catch {
      return false;
    }
  };

  const openPreviewToSide = async () => {
    try {
      await vscode.commands.executeCommand('markdown.showPreviewToSide', uri);
      return true;
    } catch {
      try {
        await vscode.commands.executeCommand('markdown.showPreview', uri, undefined, { locked: true });
        return true;
      } catch {
        return false;
      }
    }
  };

  // Never accumulate a third+ editor column when opening split repeatedly.
  await closeEditorGroupsRightOfColumn(2);

  if (layout === 'editorLeft') {
    await closeNonTextTabsInColumn(rightColumn);
    await focusEditorGroupByViewColumn(leftColumn);
    await openSourceInColumn(leftColumn);
    await openPreviewToSide();
    await focusSourceEditorInLeftColumn(uri);
    return;
  }

  // previewLeft: preview in column 1, source in column 2
  await closeNonTextTabsInColumn(leftColumn);
  await focusEditorGroupByViewColumn(leftColumn);
  await openPreviewLockedInActiveColumn();
  await openSourceInColumn(vscode.ViewColumn.Beside);
}

function getOpenInSplit() {
  const config = vscode.workspace.getConfiguration('harrixNotesExplorerHsk');

  const unified = config.get('openInSplit');
  if (typeof unified === 'boolean') {
    return unified;
  }

  // Backward compatibility for older settings.
  const legacyEditor = config.get('openInEditorSplit');
  if (typeof legacyEditor === 'boolean') {
    return legacyEditor;
  }
  const legacyPreview = config.get('openInPreviewSplit');
  if (typeof legacyPreview === 'boolean') {
    return legacyPreview;
  }

  return true;
}

/**
 * @param {vscode.Uri} uri
 * @param {'primary' | 'editor' | 'preview'} mode
 */
async function openHarrixNote(uri, mode) {
  if (!(uri instanceof vscode.Uri) || !isFilePath(uri.fsPath)) {
    return;
  }
  let usePreview;
  if (mode === 'editor') {
    usePreview = false;
  } else if (mode === 'preview') {
    usePreview = true;
  } else {
    const config = vscode.workspace.getConfiguration('harrixNotesExplorerHsk');
    usePreview = config.get('openNotesInPreview') !== false;
  }

  const openSource = async (viewColumn = vscode.ViewColumn.Active) => {
    try {
      await vscode.window.showTextDocument(uri, {
        viewColumn,
        preview: false,
        preserveFocus: false,
      });
    } catch {
      await vscode.commands.executeCommand('vscode.open', uri);
    }
  };

  const openPreviewOnly = async () => {
    try {
      await vscode.commands.executeCommand('markdown.showPreview', uri, undefined, { locked: true });
    } catch {
      await openSource(vscode.ViewColumn.Active);
    }
  };

  if (mode === 'editor') {
    if (getOpenInSplit()) {
      await openHarrixNoteSplit(uri, 'editorLeft');
    } else {
      await openSource(vscode.ViewColumn.Active);
    }
    return;
  }

  if (mode === 'preview') {
    if (getOpenInSplit()) {
      await openHarrixNoteSplit(uri, 'previewLeft');
    } else {
      await openPreviewOnly();
    }
    return;
  }

  // Simple tree click: close the right split pane (preview), keep left editor tabs.
  await closeTabsInRightSplitGroups();
  try {
    await vscode.commands.executeCommand('workbench.action.focusFirstEditorGroup');
  } catch {
    // ignore
  }

  if (usePreview) {
    try {
      await vscode.commands.executeCommand('markdown.showPreview', uri, vscode.ViewColumn.One, {
        locked: true,
      });
    } catch {
      await openSource(vscode.ViewColumn.One);
    }
  } else {
    await openSource(vscode.ViewColumn.Active);
  }
}

module.exports = { openHarrixNote };
