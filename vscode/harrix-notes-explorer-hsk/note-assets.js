const path = require('node:path');
const vscode = require('vscode');
const { getNoteDropSettings } = require('./note-drop');
const { isFeaturedImageFileName } = require('./note-paths');
/** Shared notes-tree / Icons Browse listing (no vscode dependency). */
const notesListing = require('./notes-listing');

const DEFAULT_ASSET_FOLDER_NAMES = ['images', 'files', 'img', 'assets', 'attachments', 'media'];

function getAssetFolderNames() {
  const config = vscode.workspace.getConfiguration('harrixNotesExplorerHsk');
  const raw = config.get('assetFolderNames', DEFAULT_ASSET_FOLDER_NAMES);
  if (!Array.isArray(raw) || raw.length === 0) {
    return new Set(DEFAULT_ASSET_FOLDER_NAMES.map((x) => x.toLowerCase()));
  }
  return new Set(raw.map((x) => String(x).trim().toLowerCase()).filter(Boolean));
}

function isAssetFolderName(name) {
  return getAssetFolderNames().has(String(name).toLowerCase());
}

/** `featured-image.png`, `featured_image.jpg`, etc. SVG ranks first for icon-note glyphs. */
const FEATURED_IMAGE_RANK = {
  '.svg': 0,
  '.png': 1,
  '.webp': 2,
  '.jpg': 3,
  '.jpeg': 3,
  '.gif': 4,
  '.avif': 5,
};

/**
 * Note-folder `featured-image.*` (Harrix Vector Icons and any note with a featured preview).
 * @param {string} noteDir
 * @returns {string | undefined}
 */
function findFeaturedImagePath(noteDir) {
  let best;
  let bestRank = 99;
  for (const entry of notesListing.safeReaddir(noteDir)) {
    if (!entry.isFile() || !isFeaturedImageFileName(entry.name)) {
      continue;
    }
    const rank = FEATURED_IMAGE_RANK[path.extname(entry.name).toLowerCase()] ?? 9;
    if (rank < bestRank) {
      bestRank = rank;
      best = path.join(noteDir, entry.name);
    }
  }
  return best;
}

/** @param {string} noteDir */
function noteDirHasAttachments(noteDir) {
  const drop = getNoteDropSettings();
  for (const entry of notesListing.safeReaddir(noteDir)) {
    if (entry.isFile() && isFeaturedImageFileName(entry.name)) {
      return true;
    }
    if (entry.isDirectory()) {
      const lower = entry.name.toLowerCase();
      if (
        isAssetFolderName(entry.name) ||
        lower === drop.imagesFolderName.toLowerCase() ||
        lower === drop.filesFolderName.toLowerCase()
      ) {
        return true;
      }
    }
  }
  return false;
}

module.exports = { isAssetFolderName, findFeaturedImagePath, noteDirHasAttachments };
