const assert = require('node:assert/strict');
const fs = require('node:fs');
const Module = require('node:module');
const os = require('node:os');
const path = require('node:path');
const test = require('node:test');

// Run the same contract against the exported extension after sync.
const root = process.env.HNE_TEST_EXTENSION_DIR || __dirname;
const manifest = require(path.join(root, 'package.json'));
const viewId = manifest.contributes.views.explorer[0].id;

test('activation registers commands before a workspace opens and follows workspace changes', async (t) => {
  const commands = new Map();
  const serializers = new Map();
  const saved = new Map();
  const errors = [];
  const subscribe = () => ({ dispose() {} });
  let provider;
  let foldersChanged;
  let input;
  class Uri {
    constructor(fsPath) {
      this.fsPath = fsPath;
      this.scheme = 'file';
    }
    static file(fsPath) {
      return new Uri(fsPath);
    }
    static joinPath(uri, ...parts) {
      return Uri.file(path.join(uri.fsPath, ...parts));
    }
  }
  const vscode = {
    Uri,
    ViewColumn: { Active: 1 },
    EventEmitter: class {
      event = subscribe;
      fire() {}
      dispose() {}
    },
    TreeItem: class {},
    TreeItemCollapsibleState: { None: 0, Collapsed: 1, Expanded: 2 },
    languages: {},
    commands: {
      registerCommand(id, handler) {
        assert.ok(!commands.has(id), `Duplicate command: ${id}`);
        commands.set(id, handler);
        return subscribe();
      },
      executeCommand: async (id, ...args) => commands.get(id)?.(...args),
    },
    workspace: {
      getConfiguration: () => ({ get: (key, fallback) => (key === 'previewMarkdownItExtensions' ? true : fallback) }),
      openTextDocument: async (uri) => ({ uri }),
      onDidChangeWorkspaceFolders(fn) {
        foldersChanged = fn;
        return subscribe();
      },
      onDidChangeConfiguration: subscribe,
      createFileSystemWatcher: () => ({
        ...subscribe(),
        onDidCreate: subscribe,
        onDidDelete: subscribe,
        onDidChange: subscribe,
      }),
    },
    window: {
      createOutputChannel: subscribe,
      createTreeView(id, options) {
        assert.equal(id, viewId);
        provider = options.treeDataProvider;
        return {
          ...subscribe(),
          onDidChangeVisibility: subscribe,
          onDidExpandElement: subscribe,
          onDidCollapseElement: subscribe,
        };
      },
      registerWebviewPanelSerializer(type, serializer) {
        serializers.set(type, serializer);
        return subscribe();
      },
      registerCustomEditorProvider: subscribe,
      onDidChangeActiveTextEditor: subscribe,
      tabGroups: { onDidChangeTabs: subscribe },
      showInputBox: async () => input,
      showQuickPick: async (items) => items[0],
      showTextDocument: async () => {},
      showErrorMessage: (msg) => errors.push(msg),
    },
  };
  const load = Module._load;
  t.mock.method(Module, '_load', function (id, ...args) {
    if (id === 'vscode') return vscode;
    if (id === 'node:child_process') return { execFile: (...params) => params.at(-1)(null, { stdout: '[]' }) };
    return load.call(this, id, ...args);
  });
  t.mock.method(require(path.join(root, 'preview-media')), 'startOpenMediaHttpServer', async () => {});
  const extension = require(path.join(root, 'extension'));
  const context = {
    extension: { packageJSON: manifest },
    extensionUri: Uri.file(root),
    subscriptions: [],
    workspaceState: {
      get: (key, fallback) => saved.get(key) ?? fallback,
      update: async (key, value) => {
        saved.set(key, value);
      },
    },
  };
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'hne-test-'));
  t.after(() => {
    extension.deactivate();
    for (const d of context.subscriptions.reverse()) d.dispose();
    fs.rmSync(dir, { recursive: true, force: true });
  });
  const plugin = extension.activate(context);
  for (const { command } of manifest.contributes.commands) assert.ok(commands.has(command), command);
  assert.deepEqual(await provider.getChildren(), []);
  vscode.workspace.workspaceFolders = [{ name: 'Notes', uri: Uri.file(dir) }];
  foldersChanged();
  for (const [id, name] of [
    ['createNote', 'Sample'],
    ['createMarpNote', 'Slides'],
    ['createJupyterNote', 'Notebook'],
  ]) {
    input = name;
    await commands.get(`${viewId}.${id}`)();
    assert.deepEqual(errors, []);
    assert.ok(fs.readFileSync(path.join(dir, name, `${name}.md`), 'utf8').includes(`# ${name}`));
  }
  assert.ok(fs.statSync(path.join(dir, 'Slides', 'img')).isDirectory());
  const notebook = path.join(dir, 'Notebook', 'files', 'Notebook.ipynb');
  assert.equal(JSON.parse(fs.readFileSync(notebook, 'utf8')).nbformat, 4);
  const mdFile = path.join(dir, 'Notebook', 'Notebook.md');
  fs.writeFileSync(mdFile, 'custom note');
  fs.writeFileSync(notebook, 'custom notebook');
  await commands.get(`${viewId}.createJupyterNote`)();
  assert.equal(errors.length, 1);
  assert.equal(fs.readFileSync(mdFile, 'utf8'), 'custom note');
  assert.equal(fs.readFileSync(notebook, 'utf8'), 'custom notebook');
  const [workspaceRoot] = await provider.getChildren();
  assert.equal((await provider.getChildren(workspaceRoot)).length, 3);
  const md = plugin.extendMarkdownIt({
    block: { ruler: { enable: () => ['front_matter'] } },
    renderer: { rules: {}, render: () => '' },
    parse: () => [],
    render: () => '<p>Body</p>',
  });
  assert.match(md.render('---\ntitle: "Sample"\n---\nBody'), /<td>Sample<\/td>/);

  await t.test('restored pins, folder navigation, reordering and unpinning share one browser', async () => {
    let state;
    let receive;
    let reveals = 0;
    const key = `${viewId}.pinnedItems.v1`;
    const folder = path.join(dir, 'Slides');
    saved.set(key, [{ id: 'legacy', path: mdFile, kind: 'note', title: 'Notebook' }]);
    const panel = {
      ...subscribe(),
      onDidDispose: subscribe,
      reveal() {
        reveals++;
      },
      webview: {
        cspSource: 'webview:',
        asWebviewUri: (uri) => `webview:${uri.fsPath}`,
        onDidReceiveMessage(fn) {
          receive = fn;
        },
        postMessage(msg) {
          state = msg;
        },
      },
    };
    await serializers.get(`${viewId}.pinnedBrowse`).deserializeWebviewPanel(panel);
    assert.match(panel.webview.html, /id="pinnedBar".*<main class="main">/s);
    assert.deepEqual(
      state.pins.map((pin) => pin.id),
      ['legacy'],
    );
    await commands.get(`${viewId}.openPinnedBrowse`)();
    assert.equal(reveals, 1);
    await commands.get(`${viewId}.pinItem`)(Uri.file(folder));
    assert.deepEqual(
      state.pins.map((pin) => pin.path),
      [mdFile, folder],
    );
    await receive({ type: 'movePin', id: 'legacy', value: 1 });
    assert.deepEqual(
      saved.get(key).map((pin) => pin.path),
      [folder, mdFile],
    );
    await receive({ type: 'openFolder', path: folder });
    assert.equal(state.crumbs.at(-1).path, folder);
    assert.deepEqual(
      state.pins.map((pin) => pin.path),
      [folder, mdFile],
    );
    await receive({ type: 'runCommand', command: `${viewId}.unpinItem`, path: mdFile, kind: 'note' });
    await commands.get(`${viewId}.togglePinItem`)(Uri.file(folder));
    assert.deepEqual(state.pins, []);
    assert.equal(state.crumbs.at(-1).path, folder);
    assert.ok(!JSON.stringify(manifest.contributes).includes('.openPinnedBrowse'));
  });
});

test('folder marks preserve regular, merged, template and Git actions', () => {
  const menu = manifest.contributes.menus['view/item/context'];
  function matches(id, item) {
    const row = menu.find((entry) => entry.command === `${viewId}.${id}`);
    assert.ok(row, id);
    return new RegExp(row.when.match(/viewItem =~ \/([^/]+)\//)[1]).test(item);
  }
  for (const suffix of ['', 'AlwaysExpand', 'AlwaysCollapse']) {
    for (const prefix of ['notesFolder', 'gitNotesFolder']) {
      const folder = `${prefix}WithMergedDreams${suffix}`;
      for (const id of ['createFolder', 'copyPath', 'openMergedNote', 'togglePinItem']) assert.ok(matches(id, folder));
      assert.equal(matches('discardGitChangesInFolder', folder), prefix === 'gitNotesFolder');
      if (manifest.name.endsWith('-hsk')) {
        assert.ok(matches('newDreamNote', folder));
        assert.ok(matches('addFromTemplate', `${prefix}TemplateTarget${suffix}`));
      }
    }
  }
  assert.ok(matches('togglePinItem', 'noteWithAssetsNamedFolder'));
  assert.ok(!matches('togglePinItem', 'noteAssetFile'));
});

test('Icons Browse only offers installed actions and preserves Git in both builds', () => {
  const { buildIconsBrowseContextMenu } = require(path.join(root, 'icons-browse-menu'));
  const installed = new Set(manifest.contributes.commands.map(({ command }) => command));
  for (const background of [true, false]) {
    const entries = buildIconsBrowseContextMenu('gitNotesFolderWithMergedDreamsAlwaysExpand', { background });
    const ids = entries.filter((row) => row.type === 'item').map((row) => row.command);
    assert.equal(new Set(ids).size, ids.length);
    for (const id of ids) assert.ok(installed.has(id), id);
    assert.equal(ids.includes(`${viewId}.newDreamNote`), installed.has(`${viewId}.newDreamNote`));
    assert.equal(ids.includes(`${viewId}.beautifyMd`), !background && installed.has(`${viewId}.beautifyMd`));
    assert.equal(ids.includes(`${viewId}.discardGitChangesInFolder`), !background);
    assert.ok(!ids.includes(`${viewId}.discardGitChangesInNote`));
  }
});
