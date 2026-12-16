const fs = require('node:fs');
const path = require('node:path');
const vscode = require('vscode');
/** @hsk-sync:note-meta — title/date resolution (keep synced with pyssg + Android) */
const noteMeta = require('./note-meta');
const { normalizeFsPath } = require('./note-paths');

const NOTE_TITLE_READ_BYTES = 16 * 1024;

function getShowNoteTitleFromContent() {
  const config = vscode.workspace.getConfiguration('harrixNotesExplorerHsk');
  return config.get('showNoteTitleFromContent', true) !== false;
}

function getShowNoteFileNameBesideTitle() {
  const config = vscode.workspace.getConfiguration('harrixNotesExplorerHsk');
  return config.get('showNoteFileNameBesideTitle', true) !== false;
}

function getSortDateNamesNewestFirst() {
  const config = vscode.workspace.getConfiguration('harrixNotesExplorerHsk');
  return config.get('sortDateNamesNewestFirst', true) !== false;
}

/**
 * Folder/note icon set — aligned with Android `NotesIconStyle`.
 * @returns {'harrix' | 'material'}
 */
function getNotesIconStyle() {
  const config = vscode.workspace.getConfiguration('harrixNotesExplorerHsk');
  const raw = String(config.get('iconStyle') || 'harrix')
    .trim()
    .toLowerCase();
  return raw === 'material' ? 'material' : 'harrix';
}

/**
 * Bundled Harrix Vector Icons (same assets as Harrix Notes Android).
 * @param {'folder' | 'note'} kind
 * @param {boolean} [muted]
 * @returns {vscode.Uri}
 */
function harrixIconUri(kind, muted = false) {
  const fileName = kind === 'folder' ? 'it__folder_01.svg' : 'it__file-text_01.svg';
  const iconPath = path.join(__dirname, 'media', 'icons', fileName);
  if (!muted) {
    return vscode.Uri.file(iconPath);
  }
  try {
    const svg = fs.readFileSync(iconPath, 'utf8').replace('<svg ', '<svg opacity="0.45" ');
    return vscode.Uri.parse(`data:image/svg+xml;base64,${Buffer.from(svg, 'utf8').toString('base64')}`);
  } catch {
    return vscode.Uri.file(iconPath);
  }
}

/**
 * Build a TreeItem icon from an emoji / short symbol (data-URI SVG).
 * @param {string} emoji
 * @returns {vscode.Uri | undefined}
 */
function noteIconPathFromEmoji(emoji, muted = false) {
  const text = String(emoji ?? '').trim();
  if (!text || !noteMeta.isNoteTreeEmojiIcon(text)) {
    return undefined;
  }
  const escaped = text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  const opacity = muted ? ' opacity="0.45"' : '';
  const svg =
    `<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"${opacity}>` +
    `<text x="8" y="12.5" text-anchor="middle" font-size="13">${escaped}</text></svg>`;
  return vscode.Uri.parse(`data:image/svg+xml;base64,${Buffer.from(svg, 'utf8').toString('base64')}`);
}

/** Caches note tree labels/icons by file path and mtime. Reads run in small batches. */
class NoteTitleCache {
  constructor() {
    /** @type {Map<string, { mtimeMs: number, label: string, icon: string }>} */
    this._entries = new Map();
  }

  clear() {
    this._entries.clear();
  }

  _freshEntry(filePath) {
    const cached = this._entries.get(normalizeFsPath(filePath));
    if (!cached) return undefined;
    try {
      return fs.statSync(filePath).mtimeMs === cached.mtimeMs ? cached : undefined;
    } catch {
      return undefined;
    }
  }

  /**
   * Fast path for the tree: cached content title when fresh, otherwise file stem.
   * Never opens the note file.
   * @param {string} filePath
   */
  getLabelFast(filePath) {
    return this._freshEntry(filePath)?.label ?? noteMeta.noteStemFromName(filePath);
  }

  /**
   * Fast path for YAML `icon:` when already resolved; otherwise `''` (default markdown icon).
   * @param {string} filePath
   */
  getIconFast(filePath) {
    return this._freshEntry(filePath)?.icon ?? '';
  }

  /**
   * @param {string} filePath
   */
  needsResolve(filePath) {
    return !this._freshEntry(filePath);
  }

  /**
   * Reads a note prefix and stores label + icon. Call from a background turn.
   * @param {string} filePath
   * @returns {{ label: string, icon: string, changed: boolean }}
   */
  resolveFromDisk(filePath) {
    const key = normalizeFsPath(filePath);
    const stem = noteMeta.noteStemFromName(filePath);
    const cached = this._entries.get(key);
    let mtimeMs;
    try {
      mtimeMs = fs.statSync(filePath).mtimeMs;
    } catch {
      this._entries.delete(key);
      return { label: stem, icon: '', changed: false };
    }
    if (cached?.mtimeMs === mtimeMs) return { label: cached.label, icon: cached.icon, changed: false };

    let label = stem;
    let icon = '';
    try {
      const buf = Buffer.alloc(NOTE_TITLE_READ_BYTES);
      const fd = fs.openSync(filePath, 'r');
      let read;
      try {
        read = fs.readSync(fd, buf, 0, buf.length, 0);
      } finally {
        fs.closeSync(fd);
      }
      const text = buf.toString('utf8', 0, read);
      const meta = noteMeta.extractNoteMetaFromMarkdown(text);
      label = noteMeta.resolveNoteTitle(text, { fileStem: stem });
      if (meta.icon) {
        icon = meta.icon;
      }
    } catch {
      // keep stem / empty icon
    }

    this._entries.set(key, { mtimeMs, label, icon });
    return {
      label,
      icon,
      changed: (getShowNoteTitleFromContent() && label !== stem) || Boolean(icon),
    };
  }
}

const noteTitleCache = new NoteTitleCache();

/**
 * @param {string} filePath
 */
function getNoteDisplayLabel(filePath) {
  if (!getShowNoteTitleFromContent()) {
    return noteMeta.noteStemFromName(filePath);
  }
  return noteTitleCache.getLabelFast(filePath);
}

module.exports = {
  noteTitleCache,
  getSortDateNamesNewestFirst,
  getNoteDisplayLabel,
  getShowNoteFileNameBesideTitle,
  getNotesIconStyle,
  harrixIconUri,
  noteIconPathFromEmoji,
};
