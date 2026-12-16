const fs = require('node:fs');
const path = require('node:path');
const vscode = require('vscode');
const {
  pathExists,
  normalizeFsPath,
  uriFromTreeArgOrActiveEditor,
  uriToFsPath,
  folderUriFromTreeArg,
  isDirectoryPath,
  sanitizeEntryName,
  noteDirFromTreeArg,
  isFilePath,
  isNoteInNamedFolder,
} = require('./note-paths');
/** Shared notes-tree / Icons Browse listing (no vscode dependency). */
const notesListing = require('./notes-listing');

/**
 * Rename a note in ``Note/Note.md`` layout: folder and inner ``.md`` file together.
 * @param {string} mdPath absolute path to the note markdown file
 * @param {string} newStem new folder / file stem (no extension)
 * @returns {Promise<string>} absolute path to the renamed markdown file
 */
async function renameNamedFolderNote(mdPath, newStem) {
  const noteDir = path.dirname(mdPath);
  const grandParent = path.dirname(noteDir);
  const oldStem = path.basename(noteDir);

  if (oldStem === newStem) {
    return mdPath;
  }

  const targetFolder = path.join(grandParent, newStem);
  const targetMd = path.join(targetFolder, `${newStem}.md`);

  if (pathExists(targetFolder) && normalizeFsPath(targetFolder) !== normalizeFsPath(noteDir)) {
    throw new Error(`Target folder already exists: ${newStem}`);
  }
  if (pathExists(targetMd) && normalizeFsPath(targetMd) !== normalizeFsPath(mdPath)) {
    throw new Error(`Target note already exists: ${newStem}.md`);
  }

  await vscode.workspace.fs.rename(vscode.Uri.file(noteDir), vscode.Uri.file(targetFolder), {
    overwrite: false,
  });

  const mdAfterFolderRename = path.join(targetFolder, `${oldStem}.md`);
  if (normalizeFsPath(mdAfterFolderRename) !== normalizeFsPath(targetMd) && pathExists(mdAfterFolderRename)) {
    await vscode.workspace.fs.rename(vscode.Uri.file(mdAfterFolderRename), vscode.Uri.file(targetMd), {
      overwrite: false,
    });
  }

  return targetMd;
}

/**
 * Opens VS Code integrated terminal at the given folder (not an external terminal app).
 * @param {vscode.Uri} folderUri
 */
function openFolderInIntegratedTerminal(folderUri) {
  const terminal = vscode.window.createTerminal({
    cwd: folderUri,
    name: path.basename(folderUri.fsPath) || undefined,
  });
  terminal.show();
}

function registerFileCommands(context, provider) {
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.revealInOS', async (treeItemOrUri) => {
      const targetUri = uriFromTreeArgOrActiveEditor(treeItemOrUri);
      if (!targetUri) {
        vscode.window.showErrorMessage('Open a file or select an item in Harrix Notes (HSK).');
        return;
      }

      await vscode.commands.executeCommand('revealFileInOS', targetUri);
    }),
  );

  for (const [command, label] of [
    ['copyPath', 'path'],
    ['copyFilename', 'filename'],
  ]) {
    context.subscriptions.push(
      vscode.commands.registerCommand(`harrixNotesExplorerHsk.${command}`, async (treeItemOrUri) => {
        const fsPath = uriToFsPath(uriFromTreeArgOrActiveEditor(treeItemOrUri));
        if (!fsPath) {
          vscode.window.showErrorMessage('Open a file or select an item in Harrix Notes (HSK).');
          return;
        }
        await vscode.env.clipboard.writeText(command === 'copyFilename' ? path.basename(fsPath) : fsPath);
        vscode.window.setStatusBarMessage(`Copied ${label} to clipboard`, 1500);
      }),
    );
  }

  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.openInTerminal', async (treeItemOrUri) => {
      const folderUri = folderUriFromTreeArg(treeItemOrUri);
      if (!folderUri) {
        vscode.window.showErrorMessage('Select a note or folder in Harrix Notes (HSK).');
        return;
      }
      openFolderInIntegratedTerminal(folderUri);
    }),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.findInFolder', async (treeItemOrUri) => {
      const folderUri = folderUriFromTreeArg(treeItemOrUri);
      if (!folderUri) {
        vscode.window.showErrorMessage('Select a note or folder in Harrix Notes (HSK).');
        return;
      }
      await vscode.commands.executeCommand('filesExplorer.findInFolder', folderUri);
    }),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.createFolder', async (treeItemOrUri) => {
      const folderUri = folderUriFromTreeArg(treeItemOrUri);
      const baseDir =
        treeItemOrUri && typeof treeItemOrUri.dirPath === 'string' && treeItemOrUri.dirPath
          ? treeItemOrUri.dirPath
          : folderUri?.fsPath;
      if (!baseDir || !isDirectoryPath(baseDir)) {
        vscode.window.showErrorMessage('Select a folder in Harrix Notes (HSK).');
        return;
      }

      const name = await vscode.window.showInputBox({
        title: 'New Folder',
        prompt: 'Folder name',
        placeHolder: 'Folder',
      });
      if (!name) {
        return;
      }

      const safeName = sanitizeEntryName(name);
      if (!safeName) {
        vscode.window.showErrorMessage('Invalid folder name.');
        return;
      }

      const dest = path.join(baseDir, safeName);
      if (pathExists(dest)) {
        vscode.window.showErrorMessage(`Already exists: ${safeName}`);
        return;
      }

      try {
        fs.mkdirSync(dest);
        provider.refresh();
        vscode.window.setStatusBarMessage(`Created folder ${safeName}`, 2000);
      } catch (e) {
        const msg = e instanceof Error ? e.message : String(e);
        vscode.window.showErrorMessage(`New Folder failed: ${msg}`);
      }
    }),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.addFolderInNote', async (treeItemOrUri) => {
      const noteDir = noteDirFromTreeArg(treeItemOrUri);
      if (!noteDir || !isDirectoryPath(noteDir)) {
        vscode.window.showErrorMessage('Open a markdown note or select one in Harrix Notes (HSK).');
        return;
      }

      const name = await vscode.window.showInputBox({
        title: 'Add Folder',
        prompt: 'Folder name inside the note directory',
        placeHolder: 'img',
      });
      if (!name) {
        return;
      }

      const safeName = sanitizeEntryName(name);
      if (!safeName) {
        vscode.window.showErrorMessage('Invalid folder name.');
        return;
      }

      const dest = path.join(noteDir, safeName);
      if (pathExists(dest)) {
        vscode.window.showErrorMessage(`Already exists: ${safeName}`);
        return;
      }

      try {
        fs.mkdirSync(dest);
        provider.refresh();
        vscode.window.setStatusBarMessage(`Created folder ${safeName}`, 2000);
      } catch (e) {
        const msg = e instanceof Error ? e.message : String(e);
        vscode.window.showErrorMessage(`Add Folder failed: ${msg}`);
      }
    }),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.addFileInNote', async (treeItemOrUri) => {
      const noteDir = noteDirFromTreeArg(treeItemOrUri);
      if (!noteDir || !isDirectoryPath(noteDir)) {
        vscode.window.showErrorMessage('Open a markdown note or select one in Harrix Notes (HSK).');
        return;
      }

      const name = await vscode.window.showInputBox({
        title: 'Add File',
        prompt: 'File name inside the note directory (with extension if needed)',
        placeHolder: 'readme.txt',
      });
      if (!name) {
        return;
      }

      const safeName = sanitizeEntryName(name);
      if (!safeName) {
        vscode.window.showErrorMessage('Invalid file name.');
        return;
      }

      const dest = path.join(noteDir, safeName);
      if (pathExists(dest)) {
        vscode.window.showErrorMessage(`Already exists: ${safeName}`);
        return;
      }

      try {
        await vscode.workspace.fs.writeFile(vscode.Uri.file(dest), new Uint8Array());
        provider.refresh();
        vscode.window.setStatusBarMessage(`Created file ${safeName}`, 2000);
      } catch (e) {
        const msg = e instanceof Error ? e.message : String(e);
        vscode.window.showErrorMessage(`Add File failed: ${msg}`);
      }
    }),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.renameItem', async (treeItemOrUri) => {
      const itemUri = treeItemOrUri?.resourceUri ?? treeItemOrUri;
      const fsPath = uriToFsPath(itemUri);
      if (!fsPath) return;

      const isDir = isDirectoryPath(fsPath);
      const isFile = isFilePath(fsPath);
      if (!isDir && !isFile) return;

      const parentDir = path.dirname(fsPath);
      const oldBaseName = path.basename(fsPath);
      const isMarkdownFile = isFile && notesListing.isMd(oldBaseName);

      const fileExt = isFile
        ? isMarkdownFile
          ? notesListing.isGMd(oldBaseName)
            ? '.g.md'
            : '.md'
          : path.extname(oldBaseName)
        : '';

      const defaultValue = isFile
        ? isMarkdownFile
          ? notesListing.isGMd(oldBaseName)
            ? oldBaseName.replace(/\.g\.md$/i, '')
            : oldBaseName.replace(/\.md$/i, '')
          : fileExt
            ? oldBaseName.slice(0, oldBaseName.length - fileExt.length)
            : oldBaseName
        : oldBaseName;

      const newName = await vscode.window.showInputBox({
        title: 'Rename',
        prompt: isDir
          ? 'Enter new folder name'
          : isMarkdownFile
            ? 'Enter new note name (without extension)'
            : 'Enter new file name (without extension)',
        value: defaultValue,
      });
      if (!newName) return;

      const safeNew = newName.trim();
      if (!safeNew) return;

      let namedFolderMdPath = null;
      if (isMarkdownFile && isNoteInNamedFolder(fsPath)) {
        namedFolderMdPath = fsPath;
      } else if (isDir) {
        const folderName = path.basename(fsPath);
        const candidateMd = path.join(fsPath, `${folderName}.md`);
        if (pathExists(candidateMd) && isNoteInNamedFolder(candidateMd)) {
          namedFolderMdPath = candidateMd;
        }
      }

      if (namedFolderMdPath) {
        let newStem = safeNew;
        if (newStem.toLowerCase().endsWith('.g.md')) {
          newStem = newStem.slice(0, -5);
        } else if (newStem.toLowerCase().endsWith('.md')) {
          newStem = newStem.slice(0, -3);
        }
        newStem = sanitizeEntryName(newStem);
        if (!newStem) {
          vscode.window.showErrorMessage('Invalid note name.');
          return;
        }
        try {
          const newPath = await renameNamedFolderNote(namedFolderMdPath, newStem);
          provider.refresh();
          await vscode.commands.executeCommand('vscode.open', vscode.Uri.file(newPath));
        } catch (e) {
          const msg = e instanceof Error ? e.message : String(e);
          vscode.window.showErrorMessage(`Rename failed: ${msg}`);
        }
        return;
      }

      let newBaseName = safeNew;
      if (isFile) {
        if (isMarkdownFile) {
          newBaseName = safeNew.toLowerCase().endsWith('.md') ? safeNew : `${safeNew}${fileExt}`;
        } else {
          newBaseName = path.extname(safeNew) ? safeNew : `${safeNew}${fileExt}`;
        }
      }

      const newPath = path.join(parentDir, newBaseName);

      if (newPath === fsPath) return;
      if (pathExists(newPath)) {
        vscode.window.showErrorMessage('Target name already exists.');
        return;
      }

      try {
        await vscode.workspace.fs.rename(vscode.Uri.file(fsPath), vscode.Uri.file(newPath), { overwrite: false });
        provider.refresh();

        if (isFile) {
          await vscode.commands.executeCommand('vscode.open', vscode.Uri.file(newPath));
        }
      } catch (e) {
        const msg = e instanceof Error ? e.message : String(e);
        vscode.window.showErrorMessage(`Rename failed: ${msg}`);
      }
    }),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.deleteItem', async (treeItemOrUri) => {
      const itemUri = treeItemOrUri?.resourceUri ?? treeItemOrUri;
      const fsPath = uriToFsPath(itemUri);
      if (!fsPath) return;

      const isDir = isDirectoryPath(fsPath);
      const isFile = isFilePath(fsPath);
      if (!isDir && !isFile) return;

      const choice = await vscode.window.showWarningMessage(
        `Delete ${isDir ? 'folder' : 'note'} "${path.basename(fsPath)}"?`,
        { modal: true },
        'Delete',
      );
      if (choice !== 'Delete') return;

      await vscode.workspace.fs.delete(vscode.Uri.file(fsPath), { recursive: isDir, useTrash: true });
      try {
        const pinned = require('./pinned-browse');
        const pinnedStore = pinned.getPinnedStore?.();
        if (pinnedStore) {
          await pinnedStore.unpin(fsPath);
          pinned.refreshPinnedBrowseIfOpen?.();
        }
      } catch {
        // pinned module optional during teardown
      }
      provider.refresh();
    }),
  );
}

module.exports = { registerFileCommands };
