const { execFile } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const util = require('node:util');
const vscode = require('vscode');
const {
  isNoteInNamedFolder,
  normalizeFsPath,
  resolveNotesFolderFsPath,
  uriToFsPath,
  isFilePath,
} = require('./note-paths');
/** Shared notes-tree / Icons Browse listing (no vscode dependency). */
const notesListing = require('./notes-listing');

const execFileAsync = util.promisify(execFile);

const GIT_EXEC_OPTS_BASE = { windowsHide: true, maxBuffer: 10 * 1024 * 1024 };

/**
 * @param {string} gitRoot
 * @param {string[]} args
 * @returns {Promise<{ ok: true, stdout: string, stderr: string } | { ok: false, stdout: string, stderr: string, code?: number, message: string }>}
 */
async function gitExecInRepo(gitRoot, args) {
  try {
    const r = await execFileAsync('git', args, { ...GIT_EXEC_OPTS_BASE, cwd: gitRoot });
    return {
      ok: true,
      stdout: (r.stdout || '').toString(),
      stderr: (r.stderr || '').toString(),
    };
  } catch (err) {
    const stdout = err.stdout ? err.stdout.toString() : '';
    const stderr = err.stderr ? err.stderr.toString() : '';
    return {
      ok: false,
      stdout,
      stderr,
      code: typeof err.code === 'number' ? err.code : undefined,
      message: (err.message || '').trim() || 'git command failed',
    };
  }
}

/**
 * Resolve repository root and a pathspec (POSIX, trailing `/` for subfolders) for Git commands.
 * @param {string} folderPath
 * @returns {Promise<{ gitRoot: string, pathspec: string }>}
 */
async function resolveGitFolderPathspec(folderPath) {
  const resolved = path.resolve(folderPath);
  let gitRootRaw;
  try {
    const { stdout } = await execFileAsync('git', ['rev-parse', '--show-toplevel'], {
      ...GIT_EXEC_OPTS_BASE,
      cwd: resolved,
    });
    gitRootRaw = (stdout || '').toString().trim();
  } catch (err) {
    const stderr = err.stderr ? err.stderr.toString().trim() : '';
    const out = err.stdout ? err.stdout.toString().trim() : '';
    const msg = (stderr || out || err.message || '').trim();
    throw new Error(msg || 'Not a Git repository.');
  }
  if (!gitRootRaw) {
    throw new Error('Could not determine Git repository root.');
  }
  const gitRoot = path.resolve(gitRootRaw);
  const rel = path.relative(gitRoot, resolved);
  if (rel.startsWith('..') || path.isAbsolute(rel)) {
    throw new Error('Folder is outside the Git repository.');
  }
  if (!rel || rel === '.') {
    return { gitRoot, pathspec: '.' };
  }
  const posix = rel.split(path.sep).join('/');
  const pathspec = posix.endsWith('/') ? posix : `${posix}/`;
  return { gitRoot, pathspec };
}

/**
 * @param {string} filePath absolute path to a note `.md` file
 * @returns {Promise<{ gitRoot: string, pathspec: string, cleanRecursive: boolean }>}
 */
async function resolveGitNotePathspec(filePath) {
  const resolved = path.resolve(filePath);
  if (isNoteInNamedFolder(resolved)) {
    const { gitRoot, pathspec } = await resolveGitFolderPathspec(path.dirname(resolved));
    return { gitRoot, pathspec, cleanRecursive: true };
  }
  const { gitRoot } = await resolveGitFolderPathspec(path.dirname(resolved));
  const rel = path.relative(gitRoot, resolved);
  if (rel.startsWith('..') || path.isAbsolute(rel)) {
    throw new Error('Note is outside the Git repository.');
  }
  const pathspec = rel.split(path.sep).join('/');
  return { gitRoot, pathspec, cleanRecursive: false };
}

/**
 * Pathspec for `git restore` / `git ls-files` (directory trailing `/` is not always accepted).
 * @param {string} pathspec
 * @returns {string}
 */
function gitRestorePathspec(pathspec) {
  if (pathspec === '.' || pathspec === './') {
    return '.';
  }
  return pathspec.endsWith('/') ? pathspec.slice(0, -1) : pathspec;
}

/**
 * @param {string} gitRoot
 * @param {string} pathspec
 * @returns {Promise<boolean>}
 */
async function gitPathspecHasTrackedFiles(gitRoot, pathspec) {
  const restoreSpec = gitRestorePathspec(pathspec);
  const ls = await gitExecInRepo(gitRoot, ['ls-files', '--', restoreSpec]);
  if (!ls.ok) {
    return false;
  }
  return Boolean(ls.stdout.trim());
}

/** @param {string} stOut */
function gitStatusLines(stOut) {
  return stOut
    ? stOut
        .split(/\r?\n/)
        .map((l) => l.trimEnd())
        .filter(Boolean)
    : [];
}

/**
 * @param {{ gitRoot: string, pathspec: string, targetLabel: string, cleanRecursive: boolean, confirmTitle: string, successMessage: string, notTrackedMessage: string, logChannel: vscode.OutputChannel, onSuccess?: () => void }} opts
 */
async function runGitDiscardWorkflow(opts) {
  const { gitRoot, pathspec, targetLabel, cleanRecursive, confirmTitle, successMessage, logChannel, onSuccess } = opts;
  const cleanDryArgs = cleanRecursive ? ['clean', '-nd', '--', pathspec] : ['clean', '-nf', '--', pathspec];
  const cleanArgs = cleanRecursive ? ['clean', '-fd', '--', pathspec] : ['clean', '-f', '--', pathspec];
  const restoreSpec = gitRestorePathspec(pathspec);

  logChannel.clear();
  logChannel.appendLine(`Git root: ${gitRoot}`);
  logChannel.appendLine(`Pathspec: ${pathspec}`);
  logChannel.appendLine('');

  logChannel.appendLine(`> git status --porcelain -- ${pathspec}`);
  const st = await gitExecInRepo(gitRoot, ['status', '--porcelain', '--', pathspec]);
  if (!st.ok) {
    logChannel.appendLine(st.stderr.trimEnd() || st.stdout.trimEnd() || st.message);
    logChannel.show(true);
    vscode.window.showErrorMessage(`git status failed: ${st.stderr.trim() || st.message}`);
    return;
  }
  const stOut = st.stdout.trimEnd();
  const statusLines = gitStatusLines(stOut);
  if (stOut) {
    logChannel.appendLine(stOut);
  } else {
    logChannel.appendLine('(no staged/unstaged changes under pathspec)');
  }
  logChannel.appendLine('');

  logChannel.appendLine(`> git ls-files -- ${restoreSpec}`);
  const hasTracked = await gitPathspecHasTrackedFiles(gitRoot, pathspec);
  if (hasTracked) {
    logChannel.appendLine('(tracked files present under pathspec)');
  } else {
    logChannel.appendLine('(no tracked files under pathspec)');
  }
  logChannel.appendLine('');

  if (!hasTracked) {
    if (statusLines.length === 0) {
      logChannel.appendLine('Nothing to discard.');
      logChannel.show(true);
      vscode.window.showInformationMessage('Nothing to discard.');
      return;
    }

    // If nothing under this pathspec is tracked, porcelain output can only contain untracked files.
    // We never run `git clean` in this case to avoid deleting user files in a non-tracked area.
    logChannel.appendLine('Nothing to discard: this path is not tracked by Git.');
    logChannel.show(true);
    vscode.window.showInformationMessage(
      String(opts.notTrackedMessage || 'This path is not tracked by Git. Nothing to discard.'),
    );
    return;
  }

  if (statusLines.length === 0) {
    logChannel.appendLine('Nothing to discard.');
    logChannel.show(true);
    vscode.window.showInformationMessage('Nothing to discard.');
    return;
  }

  if (hasTracked) {
    logChannel.appendLine(`> git ${cleanDryArgs.join(' ')}`);
    const dry = await gitExecInRepo(gitRoot, cleanDryArgs);
    if (!dry.ok) {
      logChannel.appendLine(dry.stderr.trimEnd() || dry.stdout.trimEnd() || dry.message);
      logChannel.show(true);
      vscode.window.showErrorMessage(`git clean dry-run failed: ${dry.stderr.trim() || dry.message}`);
      return;
    }
    const dryOut = dry.stdout.trimEnd();
    const dryErr = dry.stderr.trimEnd();
    if (dryErr) logChannel.appendLine(dryErr);
    if (dryOut) {
      logChannel.appendLine(dryOut);
    } else if (!dryErr) {
      logChannel.appendLine('(nothing untracked would be removed)');
    }
    logChannel.appendLine('');
  }

  logChannel.show(true);

  /** @type {string[]} */
  const confirmLines = [confirmTitle, '', '• Tracked files: reset to HEAD (staged + working tree).'];
  if (hasTracked) {
    confirmLines.push(
      cleanRecursive
        ? '• Untracked files and empty dirs inside this path: permanently deleted.'
        : '• Untracked copy of this file: permanently deleted.',
    );
  }
  confirmLines.push('• Ignored files: not touched.', '', targetLabel);

  const confirm = await vscode.window.showWarningMessage(
    confirmLines.join('\n'),
    { modal: true, detail: 'Requires Git 2.23+ (git restore).' },
    'Discard',
  );
  if (confirm !== 'Discard') {
    logChannel.appendLine('');
    logChannel.appendLine('Cancelled.');
    logChannel.show(true);
    return;
  }

  logChannel.appendLine('');
  if (hasTracked) {
    logChannel.appendLine(`> git restore --source=HEAD --staged --worktree -- ${restoreSpec}`);
    const restore = await gitExecInRepo(gitRoot, [
      'restore',
      '--source=HEAD',
      '--staged',
      '--worktree',
      '--',
      restoreSpec,
    ]);
    if (!restore.ok) {
      const errText = (restore.stderr || restore.message || '').trim();
      logChannel.appendLine(restore.stderr.trimEnd() || restore.stdout.trimEnd() || restore.message);
      if (/did not match any file\(s\) known to git/i.test(errText)) {
        logChannel.appendLine('(skipping git restore — no tracked files matched pathspec)');
      } else {
        logChannel.show(true);
        vscode.window.showErrorMessage(`git restore failed: ${restore.stderr.trim() || restore.message}`);
        return;
      }
    } else {
      if (restore.stderr.trim()) logChannel.appendLine(restore.stderr.trimEnd());
      logChannel.appendLine('OK');
    }

    logChannel.appendLine('');
    logChannel.appendLine(`> git ${cleanArgs.join(' ')}`);
    const clean = await gitExecInRepo(gitRoot, cleanArgs);
    if (!clean.ok) {
      logChannel.appendLine(clean.stderr.trimEnd() || clean.stdout.trimEnd() || clean.message);
      logChannel.show(true);
      vscode.window.showErrorMessage(`git clean failed: ${clean.stderr.trim() || clean.message}`);
      return;
    }
    if (clean.stdout.trim()) logChannel.appendLine(clean.stdout.trimEnd());
    if (clean.stderr.trim()) logChannel.appendLine(clean.stderr.trimEnd());
    if (!clean.stdout.trim() && !clean.stderr.trim()) {
      logChannel.appendLine('(done)');
    }
  }

  logChannel.show(true);
  vscode.window.showInformationMessage(successMessage);
  onSuccess?.();
}

/**
 * Shows a busy state on the folder row while `fn` runs (spinner icon).
 * @param {import('./notes-provider').NotesProvider} provider
 * @param {string} folderPath
 * @param {() => Promise<void>} fn
 */
async function withFolderBusy(provider, folderPath, fn) {
  const key = normalizeFsPath(folderPath);
  provider.setFolderBusy(key, true);
  try {
    return await fn();
  } finally {
    provider.setFolderBusy(key, false);
  }
}

/**
 * True if `dir` has a `.git` file or directory (work tree or linked worktree).
 * @param {string} dir
 */
function pathHasGitMeta(dir) {
  try {
    const st = fs.statSync(path.join(dir, '.git'));
    return st.isDirectory() || st.isFile();
  } catch {
    return false;
  }
}

/**
 * Walk parents for a `.git` meta entry (no `git` subprocess — fast under large folders).
 * @param {string} folderPath
 */
function isInsideGitWorkTreeFs(folderPath) {
  let cur = path.resolve(folderPath);
  for (;;) {
    if (pathHasGitMeta(cur)) {
      return true;
    }
    const parent = path.dirname(cur);
    if (parent === cur) {
      return false;
    }
    cur = parent;
  }
}

function registerGitCommands(context, provider) {
  const logChannel = vscode.window.createOutputChannel('Harrix Notes Explorer (HSK)');
  context.subscriptions.push(logChannel);

  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.discardGitChangesInFolder', async (treeItemOrUri) => {
      const itemUri = treeItemOrUri?.resourceUri ?? treeItemOrUri;
      const folderPath = resolveNotesFolderFsPath(itemUri);
      if (!folderPath) {
        vscode.window.showErrorMessage('Select a folder or a Note/Note.md note in Harrix Notes (HSK).');
        return;
      }

      try {
        await withFolderBusy(provider, folderPath, async () => {
          const { gitRoot, pathspec } = await resolveGitFolderPathspec(folderPath);
          await runGitDiscardWorkflow({
            gitRoot,
            pathspec,
            targetLabel: folderPath,
            cleanRecursive: true,
            confirmTitle: 'Discard all local changes under this folder?',
            successMessage: 'Git discard completed for folder.',
            notTrackedMessage: 'This folder is not tracked by Git. Nothing to discard.',
            logChannel,
            onSuccess: () => provider.refresh(),
          });
        });
      } catch (e) {
        const msg = e instanceof Error ? e.message : String(e);
        logChannel.clear();
        logChannel.appendLine('Discard Git changes in folder (failed)');
        logChannel.appendLine(msg);
        logChannel.show(true);
        vscode.window.showErrorMessage(`Discard Git changes failed: ${msg}`);
      }
    }),
  );

  context.subscriptions.push(
    vscode.commands.registerCommand('harrixNotesExplorerHsk.discardGitChangesInNote', async (treeItemOrUri) => {
      const itemUri = treeItemOrUri?.resourceUri ?? treeItemOrUri;
      const fsPath = uriToFsPath(itemUri);
      if (!fsPath || !isFilePath(fsPath) || !notesListing.isMd(path.basename(fsPath))) {
        vscode.window.showErrorMessage('Select a note in Harrix Notes (HSK).');
        return;
      }

      try {
        await withFolderBusy(provider, path.dirname(fsPath), async () => {
          const { gitRoot, pathspec, cleanRecursive } = await resolveGitNotePathspec(fsPath);
          const targetLabel = cleanRecursive ? path.dirname(fsPath) : fsPath;
          await runGitDiscardWorkflow({
            gitRoot,
            pathspec,
            targetLabel,
            cleanRecursive,
            confirmTitle: cleanRecursive
              ? 'Discard all local changes for this note folder?'
              : 'Discard all local changes for this note?',
            successMessage: 'Git discard completed for note.',
            notTrackedMessage: 'This note is not tracked by Git. Nothing to discard.',
            logChannel,
            onSuccess: () => provider.refresh(),
          });
        });
      } catch (e) {
        const msg = e instanceof Error ? e.message : String(e);
        logChannel.clear();
        logChannel.appendLine('Discard Git changes in note (failed)');
        logChannel.appendLine(msg);
        logChannel.show(true);
        vscode.window.showErrorMessage(`Discard Git changes failed: ${msg}`);
      }
    }),
  );
}

module.exports = { isInsideGitWorkTreeFs, registerGitCommands };
