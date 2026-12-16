/** Webview host for Notes Icons Browse and its pinned shortcuts. */

const path = require('node:path');

/**
 * Create or reconnect a panel. Each host supplies its own resource scope and static toolbar markup.
 *
 * @param {typeof import('vscode')} vscode
 * @param {import('vscode').ExtensionContext} context
 * @param {{
 *   viewType: string, title: string, assetName: string, localResourceRoots: import('vscode').Uri[],
 *   header: string, actions: string, statusText?: string, extraMenus?: string,
 *   onDispose: () => void, onMessage: (message: unknown) => Promise<void>
 * }} options
 * @param {import('vscode').WebviewPanel} [restoredPanel]
 */
function setupBrowsePanel(vscode, context, options, restoredPanel) {
  const { viewType, title, localResourceRoots, onDispose, onMessage } = options;
  const webviewOptions = { enableScripts: true, localResourceRoots };
  const panel =
    restoredPanel ??
    vscode.window.createWebviewPanel(
      viewType,
      title,
      { viewColumn: vscode.ViewColumn.Active, preserveFocus: false },
      { ...webviewOptions, retainContextWhenHidden: true },
    );
  const { webview } = panel;
  webview.options = webviewOptions;
  const asset = (ext) =>
    webview.asWebviewUri(vscode.Uri.joinPath(context.extensionUri, 'media', options.assetName + ext));
  webview.html = browseHtml(webview.cspSource, asset('.css'), asset('.js'), options);
  panel.onDidDispose(onDispose, null, context.subscriptions);
  webview.onDidReceiveMessage(onMessage, null, context.subscriptions);
  return panel;
}

function browseHtml(cspSource, cssUri, jsUri, { title, header, actions, statusText = '', extraMenus = '' }) {
  const csp = [
    `default-src 'none'`,
    `style-src ${cspSource}`,
    `script-src ${cspSource}`,
    `img-src ${cspSource} data:`,
    `font-src ${cspSource}`,
  ].join('; ');

  return `<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta http-equiv="Content-Security-Policy" content="${csp}" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <link rel="stylesheet" href="${cssUri}" />
  <title>${title}</title>
</head>
<body>
  <header class="chrome">
    ${header}
    <div class="chrome-actions">
      ${actions}
      <button type="button" id="refreshBtn" class="icon-btn" title="Refresh" aria-label="Refresh">
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="16" height="16" fill="currentColor" aria-hidden="true">
          <path d="M17.65 6.35A7.95 7.95 0 0 0 12 4V1L7 6l5 5V7c2.76 0 5 2.24 5 5a4.99 4.99 0 0 1-.86 2.82l1.46 1.46A6.97 6.97 0 0 0 19 12c0-1.94-.78-3.7-2.35-5.65zM6 12c0-.85.17-1.66.48-2.4L4.95 8.07A6.97 6.97 0 0 0 5 12c0 1.94.78 3.7 2.35 5.65A7.95 7.95 0 0 0 12 20v3l5-5-5-5v3c-2.76 0-5-2.24-5-5z"/>
        </svg>
      </button>
    </div>
  </header>
  <nav id="pinnedBar" class="pinned-bar" aria-label="Pinned" hidden>
    <span class="pinned-title">Pinned</span>
    <div id="pinnedItems" class="pinned-items"></div>
  </nav>
  <main class="main">
    <div id="status" class="status" hidden>${statusText}</div>
    <div id="grid" class="grid" role="list"></div>
  </main>
  <div id="ctxMenu" class="ctx-menu" hidden role="menu"></div>${extraMenus}
  <script src="${jsUri}"></script>
</body>
</html>`;
}

/**
 * @param {Array<{ thumbnailImagePath?: string, featuredIconPath?: string }>} entries
 */
function browseImageDirs(entries) {
  const dirs = new Set();
  for (const { thumbnailImagePath, featuredIconPath } of entries) {
    if (thumbnailImagePath) {
      dirs.add(path.dirname(thumbnailImagePath));
    }
    if (featuredIconPath) {
      dirs.add(path.dirname(featuredIconPath));
    }
  }
  return [...dirs];
}

/**
 * @param {typeof import('vscode')} vscode
 * @param {import('vscode').Webview} webview
 * @param {import('vscode').Uri} extensionUri
 * @param {import('vscode').WorkspaceConfiguration} config
 */
function browseIconState(vscode, webview, extensionUri, config) {
  const style = String(config.get('iconStyle') || 'harrix')
    .trim()
    .toLowerCase();
  const icon = (name) => webview.asWebviewUri(vscode.Uri.joinPath(extensionUri, 'media', 'icons', name)).toString();
  return {
    iconStyle: style === 'material' ? 'material' : 'harrix',
    icons: { folder: icon('it__folder_01.svg'), note: icon('it__file-text_01.svg') },
  };
}

module.exports = { setupBrowsePanel, browseImageDirs, browseIconState };
