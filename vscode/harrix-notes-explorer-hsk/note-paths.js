const fs = require('node:fs');
const path = require('node:path');
const vscode = require('vscode');
/** Shared notes-tree / Icons Browse listing (no vscode dependency). */
const notesListing = require('./notes-listing');

function normalizeFsPath(p) {
  const resolved = path.resolve(String(p));
  return process.platform === 'win32' ? resolved.toLowerCase() : resolved;
}

/** `featured-image.png`, `featured_image.jpg`, etc. */
function isFeaturedImageFileName(name) {
  const ext = path.extname(name);
  const base = name.slice(0, name.length - ext.length).toLowerCase();
  return base === 'featured-image' || base === 'featured_image';
}

/**
 * Folder shown as a single note item (`Folder/Folder.md` with no visible subfolders).
 * @param {string} filePath absolute path to the .md file
 */
function isCollapsedFolderNote(filePath) {
  return notesListing.isCollapsedFolderNote(filePath, normalizeFsPath);
}

/**
 * Parent folder that actually contains this note in the Harrix Notes (HSK) tree.
 * @param {string} filePath
 */
function getNoteTreeParentDir(filePath) {
  return notesListing.getNoteTreeParentDir(filePath, normalizeFsPath);
}

/**
 * @param {string} noteMdPath
 */
function isNoteInNamedFolder(noteMdPath) {
  const noteDir = path.dirname(noteMdPath);
  const stem = path.basename(noteMdPath, path.extname(noteMdPath));
  if (path.basename(noteDir).toLowerCase() !== stem.toLowerCase()) {
    return false;
  }
  const expectedMd = path.join(noteDir, `${path.basename(noteDir)}.md`);
  return normalizeFsPath(expectedMd) === normalizeFsPath(noteMdPath);
}

/**
 * @param {string} filePath
 * @param {string} dirPath
 */
function isPathInsideDir(filePath, dirPath) {
  const fileNorm = normalizeFsPath(filePath);
  const dirNorm = normalizeFsPath(dirPath);
  if (fileNorm === dirNorm) {
    return true;
  }
  const prefix = dirNorm.endsWith(path.sep) ? dirNorm : dirNorm + path.sep;
  return fileNorm.startsWith(prefix);
}

/** Combined folder note: _<FolderName>.g.md next to sibling .md files */
function mergedNotePath(folderPath, folderName) {
  return path.join(folderPath, `_${folderName}.g.md`);
}

function hasMergedNoteFs(folderPath, folderName) {
  return pathExists(mergedNotePath(folderPath, folderName));
}

function uriToFsPath(uri) {
  return uri instanceof vscode.Uri ? uri.fsPath : undefined;
}

function pathExists(fsPath) {
  try {
    fs.accessSync(fsPath);
    return true;
  } catch {
    return false;
  }
}

function isDirectoryPath(fsPath) {
  try {
    return fs.statSync(fsPath).isDirectory();
  } catch {
    return false;
  }
}

function isFilePath(fsPath) {
  try {
    return fs.statSync(fsPath).isFile();
  } catch {
    return false;
  }
}

/**
 * Folder path for folder-level commands: directory as-is, or parent of Note/Note.md.
 * @param {unknown} uri
 * @returns {string | undefined}
 */
function resolveNotesFolderFsPath(uri) {
  const fsPath = uriToFsPath(uri);
  if (!fsPath) {
    return undefined;
  }
  if (isDirectoryPath(fsPath)) {
    return fsPath;
  }
  if (isFilePath(fsPath) && notesListing.isMd(path.basename(fsPath)) && isNoteInNamedFolder(fsPath)) {
    return path.dirname(fsPath);
  }
  return undefined;
}

/** @param {unknown} treeItemOrUri */
function uriFromTreeArgOrActiveEditor(treeItemOrUri) {
  const itemUri = treeItemOrUri?.resourceUri ?? treeItemOrUri;
  if (itemUri instanceof vscode.Uri) {
    return itemUri;
  }
  return vscode.window.activeTextEditor?.document?.uri;
}

/** @param {unknown} treeItemOrUri */
function noteUriFromTreeArg(treeItemOrUri) {
  const itemUri = treeItemOrUri?.resourceUri ?? treeItemOrUri;
  if (itemUri instanceof vscode.Uri) {
    return itemUri;
  }
  const activeUri = vscode.window.activeTextEditor?.document?.uri;
  if (activeUri?.scheme === 'file' && notesListing.isMd(path.basename(activeUri.fsPath))) {
    return activeUri;
  }
  return undefined;
}

/** @param {unknown} treeItemOrUri */
function noteDirFromTreeArg(treeItemOrUri) {
  const uri = noteUriFromTreeArg(treeItemOrUri);
  if (!uri || !isFilePath(uri.fsPath)) {
    return undefined;
  }
  return path.dirname(uri.fsPath);
}

/**
 * Folder URI for tree commands that operate on a note's directory or a folder item.
 * @param {unknown} treeItemOrUri
 * @returns {vscode.Uri | undefined}
 */
function folderUriFromTreeArg(treeItemOrUri) {
  const itemUri = treeItemOrUri?.resourceUri ?? treeItemOrUri;
  if (itemUri instanceof vscode.Uri && itemUri.scheme === 'file') {
    const fsPath = itemUri.fsPath;
    if (isDirectoryPath(fsPath)) {
      return itemUri;
    }
    if (isFilePath(fsPath)) {
      return vscode.Uri.file(path.dirname(fsPath));
    }
  }
  const activeUri = vscode.window.activeTextEditor?.document?.uri;
  if (activeUri?.scheme === 'file' && isFilePath(activeUri.fsPath)) {
    return vscode.Uri.file(path.dirname(activeUri.fsPath));
  }
  return undefined;
}

/**
 * @param {string} raw
 */
function sanitizeEntryName(raw) {
  const name = String(raw ?? '')
    .trim()
    // biome-ignore lint/suspicious/noControlCharactersInRegex: strip Windows-illegal and control chars from names
    .replace(/[<>:"/\\|?*\u0000-\u001f]/g, '_')
    .trim();
  if (!name || name === '.' || name === '..') {
    return '';
  }
  return name;
}

module.exports = {
  isNoteInNamedFolder,
  normalizeFsPath,
  resolveNotesFolderFsPath,
  uriToFsPath,
  isFilePath,
  getNoteTreeParentDir,
  isFeaturedImageFileName,
  isDirectoryPath,
  hasMergedNoteFs,
  sanitizeEntryName,
  pathExists,
  isPathInsideDir,
  noteUriFromTreeArg,
  mergedNotePath,
  uriFromTreeArgOrActiveEditor,
  folderUriFromTreeArg,
  noteDirFromTreeArg,
  isCollapsedFolderNote,
};
