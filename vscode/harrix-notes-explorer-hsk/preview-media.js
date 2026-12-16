const { execFile } = require('node:child_process');
const crypto = require('node:crypto');
const http = require('node:http');
const path = require('node:path');
const vscode = require('vscode');
const { pathExists, isFilePath } = require('./note-paths');

const PREVIEW_VIDEO_EXTENSIONS = new Set(['.mp4', '.webm', '.mov', '.m4v', '.ogv', '.mkv']);

const PREVIEW_AUDIO_EXTENSIONS = new Set(['.mp3', '.wav', '.ogg', '.oga', '.m4a', '.flac', '.aac', '.opus']);

const OPEN_MEDIA_EXTERNALLY_COMMAND = 'harrixNotesExplorerHsk.openMediaExternally';

/** @type {import('node:http').Server | null} */
let openMediaHttpServer = null;

/** @type {number} */
let openMediaHttpPort = 0;

/** @type {Map<string, string>} token -> absolute fs path (avoids Unicode paths in URLs) */
const openMediaPathByToken = new Map();

/**
 * @param {string} src
 * @returns {string}
 */
function mediaExtFromSrc(src) {
  const pathOnly = String(src).split('?')[0].split('#')[0];
  const match = pathOnly.match(/(\.[a-z0-9]+)$/i);
  return match ? match[1].toLowerCase() : '';
}

/**
 * @param {string} value
 * @returns {string}
 */
function escapeHtmlAttr(value) {
  return String(value).replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;');
}

/**
 * Try to recover an absolute path from a Markdown preview webview resource URI.
 * @param {string} src
 * @returns {string | null}
 */
function fsPathFromWebviewMediaSrc(src) {
  const raw = String(src || '').trim();
  if (!raw || /^(https?:\/\/127\.0\.0\.1|https?:\/\/localhost|data:)/i.test(raw)) {
    return null;
  }
  try {
    const uri = vscode.Uri.parse(raw);
    if (uri.scheme === 'file' && uri.fsPath) {
      return uri.fsPath;
    }
    // vscode-file://vscode-app/d:/... or similar
    if (uri.fsPath && (/^[a-zA-Z]:[\\/]/.test(uri.fsPath) || path.isAbsolute(uri.fsPath))) {
      return path.normalize(uri.fsPath);
    }
  } catch {
    // continue
  }
  try {
    const u = new URL(raw);
    let p = decodeURIComponent(u.pathname || '');
    if (process.platform === 'win32' && /^\/[a-zA-Z]:/.test(p)) {
      p = p.slice(1);
    }
    if (/^[a-zA-Z]:[\\/]/.test(p) || path.isAbsolute(p)) {
      return path.normalize(p);
    }
  } catch {
    // ignore
  }
  return null;
}

/**
 * Resolve markdown media src to an absolute local filesystem path, or null if remote/unknown.
 * @param {string} dataSrc original markdown path (`data-src`) or src
 * @param {string} webviewSrc converted preview `src`
 * @param {{ currentDocument?: vscode.Uri }} [env]
 * @returns {string | null}
 */
function resolveLocalMediaFsPath(dataSrc, webviewSrc, env) {
  let raw = String(dataSrc || '').trim();
  if (raw && !/^(https?:|data:)/i.test(raw)) {
    raw = raw.replace(/^<|>$/g, '');
    try {
      raw = decodeURIComponent(raw);
    } catch {
      // keep raw
    }
    if (!/^(https?:|data:)/i.test(raw)) {
      if (raw.startsWith('file:')) {
        try {
          return vscode.Uri.parse(raw).fsPath;
        } catch {
          // fall through
        }
      } else if (path.isAbsolute(raw) || /^[a-zA-Z]:[\\/]/.test(raw)) {
        return path.normalize(raw);
      } else {
        const doc = env?.currentDocument;
        if (doc?.scheme === 'file') {
          return path.resolve(path.dirname(doc.fsPath), raw);
        }
      }
    }
  }
  return fsPathFromWebviewMediaSrc(webviewSrc || dataSrc);
}

/**
 * Link under local media. Uses http://127.0.0.1 + opaque token (not the file path)
 * so Unicode paths are not corrupted in the URL.
 * @param {string} absFsPath
 * @returns {string}
 */
function renderOpenInSystemPlayerLink(absFsPath) {
  if (!openMediaHttpPort) {
    return '';
  }
  const token = crypto.randomBytes(16).toString('hex');
  openMediaPathByToken.set(token, absFsPath);
  while (openMediaPathByToken.size > 200) {
    const oldest = openMediaPathByToken.keys().next().value;
    openMediaPathByToken.delete(oldest);
  }
  const href = `http://127.0.0.1:${openMediaHttpPort}/open-media?t=${token}`;
  return (
    `<p class="hne-md-media-actions">` +
    `<a class="hne-md-open-external" href="${escapeHtmlAttr(href)}">Open in system player</a>` +
    `</p>\n`
  );
}

/**
 * @param {string | undefined} fsPath
 */
async function openMediaInSystemPlayer(fsPath) {
  if (!fsPath || typeof fsPath !== 'string') {
    vscode.window.showErrorMessage('Open in system player: missing file path.');
    return;
  }
  if (!pathExists(fsPath) || !isFilePath(fsPath)) {
    vscode.window.showErrorMessage(`Open in system player: file not found:\n${fsPath}`);
    return;
  }
  try {
    if (process.platform === 'win32') {
      await new Promise((resolve, reject) => {
        execFile('cmd', ['/c', 'start', '', fsPath], { windowsHide: true }, (err) => {
          if (err) {
            reject(err);
          } else {
            resolve(undefined);
          }
        });
      });
      return;
    }
    const ok = await vscode.env.openExternal(vscode.Uri.file(fsPath));
    if (!ok) {
      vscode.window.showErrorMessage(`Could not open file in system player:\n${fsPath}`);
    }
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e);
    vscode.window.showErrorMessage(`Could not open file in system player:\n${fsPath}\n${msg}`);
  }
}

/**
 * Local-only helper so Markdown preview `http:` links can trigger openExternal.
 * @returns {Promise<void>}
 */
function startOpenMediaHttpServer() {
  return new Promise((resolve, reject) => {
    if (openMediaHttpServer) {
      resolve();
      return;
    }
    const server = http.createServer((req, res) => {
      try {
        const url = new URL(req.url || '/', 'http://127.0.0.1');
        if (url.pathname !== '/open-media') {
          res.writeHead(404);
          res.end();
          return;
        }
        const token = url.searchParams.get('t') || '';
        const fsPath = openMediaPathByToken.get(token) || '';
        void openMediaInSystemPlayer(fsPath);
        res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
        res.end(
          '<!DOCTYPE html><html><head><meta charset="utf-8"><title>Opening…</title></head>' +
            '<body><p>Opening in system player…</p>' +
            '<script>window.close();</script></body></html>',
        );
      } catch {
        res.writeHead(500);
        res.end();
      }
    });
    openMediaHttpServer = server;
    server.once('error', (err) => {
      if (openMediaHttpServer === server) openMediaHttpServer = null;
      reject(err);
    });
    server.listen(0, '127.0.0.1', () => {
      if (openMediaHttpServer !== server) {
        server.close();
        resolve();
        return;
      }
      const addr = server.address();
      openMediaHttpPort = typeof addr === 'object' && addr ? addr.port : 0;
      resolve();
    });
  });
}

function stopOpenMediaHttpServer() {
  if (openMediaHttpServer) {
    if (openMediaHttpServer.listening) openMediaHttpServer.close();
    openMediaHttpServer = null;
    openMediaHttpPort = 0;
  }
  openMediaPathByToken.clear();
}

/**
 * @param {vscode.ExtensionContext} context
 */
function registerOpenMediaExternallyCommand(context) {
  context.subscriptions.push(
    vscode.commands.registerCommand(OPEN_MEDIA_EXTERNALLY_COMMAND, async (fsPath) => {
      await openMediaInSystemPlayer(typeof fsPath === 'string' ? fsPath : '');
    }),
  );
  context.subscriptions.push({ dispose: () => stopOpenMediaHttpServer() });
}

module.exports = {
  escapeHtmlAttr,
  mediaExtFromSrc,
  resolveLocalMediaFsPath,
  renderOpenInSystemPlayerLink,
  PREVIEW_VIDEO_EXTENSIONS,
  PREVIEW_AUDIO_EXTENSIONS,
  registerOpenMediaExternallyCommand,
  startOpenMediaHttpServer,
  stopOpenMediaHttpServer,
};
