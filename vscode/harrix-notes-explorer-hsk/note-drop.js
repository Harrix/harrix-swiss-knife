const fs = require('node:fs');
const path = require('node:path');
const vscode = require('vscode');
const {
  normalizeFsPath,
  sanitizeEntryName,
  isNoteInNamedFolder,
  pathExists,
  isFeaturedImageFileName,
  isFilePath,
  isPathInsideDir,
} = require('./note-paths');

/**
 * @param {vscode.DataTransfer} dataTransfer
 * @returns {Promise<vscode.Uri[]>}
 */
async function readDroppedFileUris(dataTransfer) {
  /** @type {vscode.Uri[]} */
  const uris = [];
  const seen = new Set();

  const addUri = (uri) => {
    if (uri.scheme !== 'file') {
      return;
    }
    const key = normalizeFsPath(uri.fsPath);
    if (seen.has(key)) {
      return;
    }
    seen.add(key);
    uris.push(uri);
  };

  const uriList = dataTransfer.get('text/uri-list') ?? dataTransfer.get('application/vnd.code.uri-list');
  if (uriList) {
    const raw = await uriList.asString();
    for (const line of raw.split(/\r?\n/)) {
      const trimmed = line.trim();
      if (!trimmed) {
        continue;
      }
      try {
        addUri(vscode.Uri.parse(trimmed));
      } catch {
        // skip invalid URI
      }
    }
  }

  for (const [mime, item] of dataTransfer) {
    if (mime === 'files' && typeof item.asFile === 'function') {
      const file = await item.asFile();
      if (file?.uri) {
        addUri(file.uri);
      }
      continue;
    }
    if (mime === 'text/uri-list' || mime === 'application/vnd.code.uri-list') {
      continue;
    }
    if (item.uri) {
      addUri(item.uri);
    }
  }

  return uris;
}

/**
 * Path of `toFile` relative to `fromDir`, always with `/` separators (Markdown-friendly).
 * @param {string} fromDir
 * @param {string} toFile
 */
function toMarkdownRelativePath(fromDir, toFile) {
  let rel = path.relative(fromDir, toFile);
  if (!rel) {
    rel = path.basename(toFile);
  }
  return rel.split(path.sep).join('/');
}

/** @param {string} mdPath */
function escapeMarkdownLinkPath(mdPath) {
  // biome-ignore lint/suspicious/noControlCharactersInRegex: sanitize paths that contain ASCII control chars
  if (mdPath.startsWith('<') || /\s|[\u007F\u0000-\u001f]/.test(mdPath) || /[()]/.test(mdPath)) {
    return `<${mdPath.replace(/[<>]/g, '')}>`;
  }
  return mdPath;
}

/**
 * Drop into a Markdown editor: copy into note folders when needed, then insert
 * `![](img/…)` / `` [`file`](files/…) `` relative to the target `.md`.
 * @param {import('./notes-provider').NotesProvider | null | undefined} notesProvider
 */
function createMarkdownRelativeLinkDropProvider(notesProvider) {
  return {
    /**
     * @param {vscode.TextDocument} document
     * @param {vscode.Position} _position
     * @param {vscode.DataTransfer} dataTransfer
     * @param {vscode.CancellationToken} token
     */
    async provideDocumentDropEdits(document, _position, dataTransfer, token) {
      if (document.uri.scheme !== 'file' || document.languageId !== 'markdown') {
        return undefined;
      }

      const uris = await readDroppedFileUris(dataTransfer);
      if (token.isCancellationRequested || uris.length === 0) {
        return undefined;
      }

      const settings = getNoteDropSettings();
      const noteMdPath = document.uri.fsPath;
      const noteDir = path.dirname(noteMdPath);
      const { destPaths, copiedCount } = await materializeDroppedFilesForNote(noteMdPath, uris, settings);
      if (token.isCancellationRequested || destPaths.length === 0) {
        return undefined;
      }

      if (copiedCount > 0 && notesProvider) {
        if (!notesProvider.isNoteAssetsVisible(noteDir)) {
          notesProvider.setNoteAssetsVisible(noteDir, true);
        }
        notesProvider.refresh();
      }

      const insert = buildDropMarkdownInsert(destPaths, noteDir, settings);
      let imageCount = 0;
      for (const destPath of destPaths) {
        const ext = path.extname(destPath).toLowerCase();
        if (settings.imageExtensions.has(ext)) {
          imageCount += 1;
        }
      }

      const edit = new vscode.DocumentDropEdit(insert);
      edit.title =
        imageCount > 0
          ? imageCount > 1
            ? 'Insert Relative Markdown Images'
            : 'Insert Relative Markdown Image'
          : destPaths.length > 1
            ? 'Insert Relative Markdown Links'
            : 'Insert Relative Markdown Link';

      // Built-in Markdown drop yields to `markdown.link.image.attachment`, so this
      // kind wins over plain URI text and copy-into-workspace media inserts.
      if (vscode.DocumentDropOrPasteEditKind) {
        edit.kind =
          imageCount > 0
            ? vscode.DocumentDropOrPasteEditKind.Empty.append('markdown', 'link', 'image', 'attachment')
            : vscode.DocumentDropOrPasteEditKind.Empty.append('markdown', 'link', 'uri');
      }

      return edit;
    },
  };
}

/**
 * @param {import('vscode').ExtensionContext} context
 * @param {import('./notes-provider').NotesProvider | null | undefined} [notesProvider]
 */
function registerMarkdownRelativeLinkDropProvider(context, notesProvider) {
  if (typeof vscode.languages.registerDocumentDropEditProvider !== 'function') {
    return;
  }
  const dropProvider = createMarkdownRelativeLinkDropProvider(notesProvider);
  const selector = { language: 'markdown', scheme: 'file' };
  const dropMimeTypes = ['text/uri-list', 'application/vnd.code.uri-list', 'files'];
  try {
    const kinds = vscode.DocumentDropOrPasteEditKind
      ? [
          vscode.DocumentDropOrPasteEditKind.Empty.append('markdown', 'link', 'image', 'attachment'),
          vscode.DocumentDropOrPasteEditKind.Empty.append('markdown', 'link', 'uri'),
        ]
      : undefined;
    context.subscriptions.push(
      vscode.languages.registerDocumentDropEditProvider(selector, dropProvider, {
        dropMimeTypes,
        providedDropEditKinds: kinds,
      }),
    );
  } catch {
    context.subscriptions.push(vscode.languages.registerDocumentDropEditProvider(selector, dropProvider));
  }
}

const DEFAULT_NOTE_DROP_IMAGE_EXTENSIONS = [
  '.jpg',
  '.jpeg',
  '.png',
  '.gif',
  '.webp',
  '.avif',
  '.bmp',
  '.svg',
  '.ico',
  '.mp4',
  '.mov',
  '.webm',
  '.mkv',
  '.m4v',
  '.ogv',
  '.mp3',
  '.wav',
  '.ogg',
  '.oga',
  '.m4a',
  '.flac',
  '.aac',
  '.opus',
];

function getNoteDropSettings() {
  const config = vscode.workspace.getConfiguration('harrixNotesExplorerHsk');
  const rawExt = config.get('noteDrop.imageExtensions', DEFAULT_NOTE_DROP_IMAGE_EXTENSIONS);
  const imageExtensions = new Set();
  if (Array.isArray(rawExt)) {
    for (const entry of rawExt) {
      const raw = String(entry).trim().toLowerCase();
      if (!raw) {
        continue;
      }
      imageExtensions.add(raw.startsWith('.') ? raw : `.${raw}`);
    }
  }
  if (imageExtensions.size === 0) {
    for (const ext of DEFAULT_NOTE_DROP_IMAGE_EXTENSIONS) {
      imageExtensions.add(ext);
    }
  }
  const imagesFolder = String(config.get('noteDrop.imagesFolderName', 'img') || 'img').trim() || 'img';
  const filesFolder = String(config.get('noteDrop.filesFolderName', 'files') || 'files').trim() || 'files';
  return {
    moveIntoNamedFolder: config.get('noteDrop.moveIntoNamedFolder', true) !== false,
    copyAllToNoteRoot: config.get('noteDrop.copyAllToNoteRoot', false) === true,
    imagesFolderName: sanitizeEntryName(imagesFolder) || 'img',
    filesFolderName: sanitizeEntryName(filesFolder) || 'files',
    imageExtensions,
  };
}

/**
 * @param {string} noteMdPath
 * @param {boolean} moveEnabled
 * @returns {Promise<string>} absolute path to the note .md after move
 */
async function ensureNoteInNamedFolder(noteMdPath, moveEnabled) {
  if (!moveEnabled || isNoteInNamedFolder(noteMdPath)) {
    return noteMdPath;
  }
  const stem = path.basename(noteMdPath, path.extname(noteMdPath));
  const parentDir = path.dirname(noteMdPath);
  const targetDir = path.join(parentDir, stem);
  const targetMd = path.join(targetDir, `${stem}.md`);
  if (pathExists(targetMd) && normalizeFsPath(targetMd) !== normalizeFsPath(noteMdPath)) {
    throw new Error(`Note folder already exists: ${stem}`);
  }
  fs.mkdirSync(targetDir, { recursive: true });
  await vscode.workspace.fs.rename(vscode.Uri.file(noteMdPath), vscode.Uri.file(targetMd), {
    overwrite: false,
  });
  return targetMd;
}

/**
 * @param {string} baseName
 * @param {ReturnType<typeof getNoteDropSettings>} settings
 * @returns {'root' | 'images' | 'files'}
 */
function classifyDroppedFile(baseName, settings) {
  if (settings.copyAllToNoteRoot) {
    return 'root';
  }
  if (isFeaturedImageFileName(baseName)) {
    return 'root';
  }
  const ext = path.extname(baseName).toLowerCase();
  if (settings.imageExtensions.has(ext)) {
    return 'images';
  }
  return 'files';
}

/**
 * @param {vscode.Uri} source
 * @param {string} destPath
 */
async function copyDroppedPathOverwrite(source, destPath) {
  if (normalizeFsPath(source.fsPath) !== normalizeFsPath(destPath)) {
    await vscode.workspace.fs.copy(source, vscode.Uri.file(destPath), { overwrite: true });
  }
}

/**
 * Destination directory path for a drop category (does not create folders).
 * @param {string} noteDir
 * @param {'root' | 'images' | 'files'} category
 * @param {ReturnType<typeof getNoteDropSettings>} settings
 */
function noteDropDestDirPath(noteDir, category, settings) {
  if (category === 'root') {
    return noteDir;
  }
  const folderName = category === 'images' ? settings.imagesFolderName : settings.filesFolderName;
  return path.join(noteDir, folderName);
}

/**
 * One Markdown image or link line (no trailing newlines).
 * @param {string} destPath absolute path of the linked file
 * @param {string} noteDir absolute note directory (parent of the `.md`)
 * @param {ReturnType<typeof getNoteDropSettings>} settings
 */
function formatDroppedMarkdownSnippet(destPath, noteDir, settings) {
  const rel = escapeMarkdownLinkPath(toMarkdownRelativePath(noteDir, destPath));
  const ext = path.extname(destPath).toLowerCase();
  if (settings.imageExtensions.has(ext)) {
    return `![](${rel})`;
  }
  return `[\`${path.basename(destPath)}\`](${rel})`;
}

/**
 * Copy dropped files into the note's img/files/root when needed.
 * @param {string} noteMdPath
 * @param {vscode.Uri[]} sourceUris
 * @param {ReturnType<typeof getNoteDropSettings>} settings
 * @returns {Promise<{ destPaths: string[], copiedCount: number }>}
 */
async function materializeDroppedFilesForNote(noteMdPath, sourceUris, settings) {
  const noteDir = path.dirname(noteMdPath);
  /** @type {string[]} */
  const destPaths = [];
  let copiedCount = 0;

  for (const source of sourceUris) {
    const srcPath = source.fsPath;
    if (!isFilePath(srcPath)) {
      continue;
    }
    const baseName = path.basename(srcPath);
    if (!baseName) {
      continue;
    }
    const category = classifyDroppedFile(baseName, settings);
    const destDir = noteDropDestDirPath(noteDir, category, settings);
    if (isPathInsideDir(srcPath, destDir)) {
      destPaths.push(srcPath);
      continue;
    }
    try {
      fs.mkdirSync(destDir, { recursive: true });
      const destPath = path.join(destDir, baseName);
      await copyDroppedPathOverwrite(source, destPath);
      copiedCount += 1;
      destPaths.push(destPath);
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      void vscode.window.showErrorMessage(`Could not copy "${baseName}": ${msg}`);
    }
  }

  return { destPaths, copiedCount };
}

/**
 * @param {string[]} destPaths
 * @param {string} noteDir
 * @param {ReturnType<typeof getNoteDropSettings>} settings
 */
function buildDropMarkdownInsert(destPaths, noteDir, settings) {
  if (destPaths.length === 0) {
    return '';
  }
  const snippets = destPaths.map((p) => formatDroppedMarkdownSnippet(p, noteDir, settings));
  return snippets.join('\n');
}

module.exports = {
  getNoteDropSettings,
  copyDroppedPathOverwrite,
  ensureNoteInNamedFolder,
  formatDroppedMarkdownSnippet,
  readDroppedFileUris,
  materializeDroppedFilesForNote,
  toMarkdownRelativePath,
  registerMarkdownRelativeLinkDropProvider,
};
