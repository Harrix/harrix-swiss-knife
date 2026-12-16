const fs = require('node:fs');
const path = require('node:path');
const vscode = require('vscode');
const { isMarpMarkdown, renderMarpPresentWebview } = require('./marp-deck');
const { noteDirHasAttachments } = require('./note-assets');
const { openHarrixNote } = require('./note-open');
const {
  noteUriFromTreeArg,
  isFilePath,
  uriToFsPath,
  isDirectoryPath,
  mergedNotePath,
  pathExists,
} = require('./note-paths');
const { waitForTreeRefresh, expandNoteAttachmentsInTree } = require('./tree-navigation');

/**
 * Rewrite relative Marp image URLs to webview URIs.
 * @param {string} markdown
 * @param {import('vscode').Webview} webview
 * @param {string} noteDir
 * @returns {string}
 */
function rewriteMarpRelativeImages(markdown, webview, noteDir) {
  return String(markdown || '').replace(/!\[([^\]]*)]\(([^)]+)\)/g, (all, alt, src) => {
    const trimmed = String(src || '').trim();
    if (!trimmed || /^(https?:|data:|vscode-webview:)/i.test(trimmed)) {
      return all;
    }
    const abs = path.resolve(noteDir, trimmed);
    if (!fs.existsSync(abs)) {
      return all;
    }
    const uri = webview.asWebviewUri(vscode.Uri.file(abs)).toString();
    return `![${alt}](${uri})`;
  });
}

function registerNoteCommands(context, provider, view) {
  const openModes = /** @type {const} */ ({
    openNote: 'primary',
    openNoteInEditor: 'editor',
    openNoteInPreview: 'preview',
  });
  for (const [command, mode] of Object.entries(openModes)) {
    context.subscriptions.push(
      vscode.commands.registerCommand(`harrixNotesExplorerHsk.${command}`, (arg) => {
        const uri = noteUriFromTreeArg(arg);
        if (uri) return openHarrixNote(uri, mode);
      }),
    );
  }
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.showNoteAssets', async (treeItemOrUri) => {
      const uri = noteUriFromTreeArg(treeItemOrUri);
      if (!uri || !isFilePath(uri.fsPath)) {
        vscode.window.showErrorMessage('Open a markdown note or select one in Harrix Notes (HSK).');
        return;
      }
      const noteDir = path.dirname(uri.fsPath);
      if (!noteDirHasAttachments(noteDir)) {
        void vscode.window.showInformationMessage(
          'No attachments in this note folder (no featured image and no asset folders such as images or files).',
        );
        return;
      }
      const refreshDone = waitForTreeRefresh(provider);
      provider.setNoteAssetsVisible(noteDir, true);
      await refreshDone;
      // Let the tree apply the refreshed note row before expand/reveal.
      await new Promise((resolve) => setTimeout(resolve, 50));
      await expandNoteAttachmentsInTree(view, provider, uri.fsPath);
    }),
  );
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.hideNoteAssets', (treeItemOrUri) => {
      const uri = noteUriFromTreeArg(treeItemOrUri);
      if (!uri || !isFilePath(uri.fsPath)) {
        vscode.window.showErrorMessage('Open a markdown note or select one in Harrix Notes (HSK).');
        return;
      }
      provider.setNoteAssetsVisible(path.dirname(uri.fsPath), false);
    }),
  );
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.reloadNoteAssets', async (treeItemOrUri) => {
      const uri = noteUriFromTreeArg(treeItemOrUri);
      if (!uri || !isFilePath(uri.fsPath)) {
        vscode.window.showErrorMessage('Open a markdown note or select one in Harrix Notes (HSK).');
        return;
      }
      const noteDir = path.dirname(uri.fsPath);
      if (!provider.isNoteAssetsVisible(noteDir)) {
        void vscode.window.showInformationMessage(
          'Attachments are not shown for this note. Use Show Attachments first.',
        );
        return;
      }
      const refreshDone = waitForTreeRefresh(provider);
      provider.refreshNoteAssets(uri.fsPath);
      await refreshDone;
      await new Promise((resolve) => setTimeout(resolve, 50));
      await expandNoteAttachmentsInTree(view, provider, uri.fsPath);
    }),
  );
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.hideAllNoteAssets', () => {
      if (!provider.hideAllNoteAssets()) {
        void vscode.window.showInformationMessage('No notes have attachments shown.');
      }
    }),
  );
  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.openMarkdownPreviewTabInEditor', async () => {
      try {
        await vscode.commands.executeCommand('markdown.showSource');
      } catch {
        // Built-in Markdown extension unavailable or no active preview resource.
      }
    }),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.refresh', () => provider.refresh()),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.openMergedNote', async (treeItemOrUri) => {
      const itemUri = treeItemOrUri?.resourceUri ?? treeItemOrUri;
      const fsPath = uriToFsPath(itemUri);
      if (!fsPath || !isDirectoryPath(fsPath)) return;

      const folderName = path.basename(fsPath);
      const gPath = mergedNotePath(fsPath, folderName);
      if (!pathExists(gPath)) {
        vscode.window.showWarningMessage(`No merged note for this folder (_${folderName}.g.md).`);
        return;
      }
      const gUri = vscode.Uri.file(gPath);
      try {
        // Prefer preview: merged notes are meant to be viewed, not edited.
        await vscode.commands.executeCommand('markdown.showPreview', gUri, undefined, { locked: true });
      } catch {
        await vscode.commands.executeCommand('vscode.open', gUri);
      }
    }),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.presentMarp', async () => {
      const editor = vscode.window.activeTextEditor;
      const doc = editor?.document;
      if (doc?.languageId !== 'markdown') {
        vscode.window.showErrorMessage('Open a Markdown Marp note to present.');
        return;
      }
      let markdown = doc.getText();
      if (!isMarpMarkdown(markdown)) {
        vscode.window.showErrorMessage('This note is not a Marp presentation (`type: marp` or `marp: true`).');
        return;
      }
      const noteDir = path.dirname(doc.uri.fsPath);
      const panel = vscode.window.createWebviewPanel(
        'harrixNotesExplorerHsk.marpPresent',
        path.basename(doc.fileName),
        vscode.ViewColumn.Beside,
        {
          enableScripts: true,
          retainContextWhenHidden: true,
          localResourceRoots: [vscode.Uri.file(noteDir), vscode.Uri.joinPath(context.extensionUri, 'media')],
        },
      );
      markdown = rewriteMarpRelativeImages(markdown, panel.webview, noteDir);
      const markedSrc = panel.webview
        .asWebviewUri(vscode.Uri.joinPath(context.extensionUri, 'media', 'vendor', 'marked.min.js'))
        .toString();
      panel.webview.html = renderMarpPresentWebview(markdown, {
        markedSrc,
        cspSource: panel.webview.cspSource,
      });
    }),
  );
}

module.exports = { registerNoteCommands };
