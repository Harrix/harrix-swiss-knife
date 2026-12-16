const assert = require('node:assert/strict');
const fs = require('node:fs');
const Module = require('node:module');
const os = require('node:os');
const path = require('node:path');
const test = require('node:test');
const { FolderMarks } = require('./folder-marks');

const prefix = 'harrixNotesExplorerHsk.';
const expandKey = `${prefix}alwaysExpandFolders.v1`;
const collapseKey = `${prefix}alwaysCollapseFolders.v1`;

function workspaceState(values = {}) {
  return {
    get: (key) => values[key],
    update: async (key, value) => {
      values[key] = value;
    },
  };
}

test('v1 lists load as exclusive normalized marks and round-trip without stale entries', async () => {
  const normalize = (p) => path.win32.resolve(p).toLowerCase();
  const folder = 'C:\\Notes\\Work';
  const child = 'C:\\Notes\\Work\\Next';
  const state = workspaceState({
    [expandKey]: [folder, child, child.toLowerCase(), null, ''],
    [collapseKey]: [folder.toUpperCase()],
  });
  const marks = new FolderMarks(state, normalize);
  assert.equal(marks.get(folder), 'collapse');
  assert.deepEqual(marks.list('expand'), [normalize(child)]);
  assert.equal(await marks.clear(folder, 'expand'), false);
  assert.equal(await marks.set(folder, 'expand'), true);
  assert.equal(await marks.set(folder.toLowerCase(), 'expand'), false);
  assert.deepEqual(state.get(collapseKey), []);
  assert.equal(await marks.set(folder, 'collapse'), true);
  assert.deepEqual(state.get(expandKey), [normalize(child)]);
  assert.deepEqual(state.get(collapseKey), [normalize(folder)]);

  const restored = new FolderMarks(state, normalize);
  assert.equal(restored.get(folder), 'collapse');
  assert.equal(await restored.clear(folder, 'collapse'), true);
  assert.equal(restored.get(folder), undefined);
  assert.equal(restored.get(child), 'expand');
  assert.deepEqual(state.get(collapseKey), []);
});

// Stub only the VS Code host while loading the command module in plain Node.
function loadCommands(t, commands) {
  const vscode = {
    commands: {
      registerCommand(id, handler) {
        commands.set(id, handler);
        return { dispose: () => commands.delete(id) };
      },
      executeCommand: async () => {},
    },
    window: { setStatusBarMessage() {} },
  };
  const load = Module._load;
  const stub = t.mock.method(Module, '_load', function (id, ...args) {
    return id === 'vscode' ? vscode : load.call(this, id, ...args);
  });
  try {
    return require('./collapse-folders');
  } finally {
    stub.mock.restore();
  }
}

test('only level1Keep blocks marked branches, including roots, without losing descendant preferences', async (t) => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'hsk-collapse-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const branch = path.join(root, 'Work');
  const child = path.join(branch, 'Next');
  const sibling = path.join(root, 'Workshops');
  const note = path.join(child, 'task.md');
  fs.mkdirSync(child, { recursive: true });
  fs.mkdirSync(sibling);
  fs.writeFileSync(note, '');
  fs.writeFileSync(path.join(sibling, 'topic.md'), '');

  const commands = new Map();
  const api = loadCommands(t, commands);
  const context = { workspaceState: workspaceState(), subscriptions: [] };
  t.after(() => {
    for (const item of context.subscriptions) item.dispose();
  });
  const expansionMemory = { expanded: new Set(), collapsed: new Set(), flush: async () => {} };
  const revealed = new Set();
  const rootEntry = { path: root, name: path.basename(root) };
  api.activateCollapseFolders({
    context,
    view: {
      collapseAll: async () => revealed.clear(),
      reveal: async (item) => revealed.add(item.dirPath),
    },
    provider: {
      rootEntries: [rootEntry],
      findRootForPath: () => rootEntry,
      isWorkspaceRootPath: (p) => p === root,
      folderDepthForPath: (p) => (p === root ? 0 : path.relative(root, p).split(path.sep).length),
      createWorkspaceRootFolderItem: (dirPath) => ({ dirPath }),
      createFolderItem: (dirPath) => ({ dirPath }),
      refresh() {},
    },
    expansionMemory,
    normalizeFsPath: (p) => path.resolve(p),
    getActiveMarkdownFsPath: () => note,
    getNoteTreeParentDir: path.dirname,
  });
  const run = (id, dirPath) => commands.get(prefix + id)({ dirPath });
  async function expectExpanded(mode, ...expected) {
    await run(`collapseFolders.${mode}`);
    assert.deepEqual(expansionMemory.expanded, new Set(expected), mode);
    assert.deepEqual(revealed, new Set(expected), mode);
    assert.equal(expansionMemory.collapsed.has(root), !expected.includes(root), mode);
  }

  await run('addAlwaysExpandFolder', child);
  await run('addAlwaysExpandFolder', sibling);
  await run('addAlwaysCollapseFolder', branch);
  await expectExpanded('level1Keep', root, sibling);
  assert.equal(api.isAlwaysExpandFolder(child), true);
  assert.equal(api.isAlwaysCollapseFolder(branch), true);
  await run('addAlwaysCollapseFolder', root);
  await expectExpanded('level1Keep');
  await expectExpanded('all');
  await expectExpanded('level1', root);
  await expectExpanded('level2', root, branch, sibling);
  await expectExpanded('keepCurrentNote', root, branch, child);
  await expectExpanded('expandAll', root, branch, child, sibling);

  await run('removeAlwaysCollapseFolder', root);
  await run('removeAlwaysCollapseFolder', branch);
  await expectExpanded('level1Keep', root, branch, child, sibling);
  await run('removeAlwaysExpandFolder', child);
  await expectExpanded('level1Keep', root, sibling);
});
