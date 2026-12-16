const assert = require('node:assert/strict');
const path = require('node:path');
const test = require('node:test');
const { setupBrowsePanel, browseImageDirs, browseIconState } = require('./browse-common');

const Uri = { joinPath: path.posix.join };
const asWebviewUri = (uri) => `webview:${uri}`;

test('browse image roots ignore absent images and keep first occurrence order', () => {
  assert.deepEqual(
    browseImageDirs([
      { thumbnailImagePath: 'img/canvas.png', featuredIconPath: 'note/featured-image.svg' },
      {},
      { featuredIconPath: 'img/icon.png' },
      { featuredIconPath: '' },
    ]),
    ['img', 'note'],
  );
});

test('both icon styles include the webview fallback glyphs', () => {
  for (const [value, iconStyle] of [
    [' Material ', 'material'],
    ['other', 'harrix'],
    [undefined, 'harrix'],
  ]) {
    const config = { get: (key) => (key === 'iconStyle' ? value : undefined) };
    assert.deepEqual(browseIconState({ Uri }, { asWebviewUri }, '/ext', config), {
      iconStyle,
      icons: {
        folder: 'webview:/ext/media/icons/it__folder_01.svg',
        note: 'webview:/ext/media/icons/it__file-text_01.svg',
      },
    });
  }
});

test('new and restored panels use the same resource scope, markup and listeners', () => {
  const context = { extensionUri: '/ext', subscriptions: [] };
  const options = {
    viewType: 'browse',
    title: 'Notes',
    assetName: 'icons-browse',
    localResourceRoots: ['/ext/media', '/notes'],
    header: 'Breadcrumbs',
    actions: 'Sort',
    onDispose() {},
    async onMessage() {},
  };
  const makePanel = () => ({
    webview: { cspSource: 'webview:', asWebviewUri, onDidReceiveMessage: register },
    onDidDispose: register,
  });
  function register(callback, _, subscriptions) {
    subscriptions.push(callback);
  }
  const window = {
    createWebviewPanel(type, title, column, settings) {
      assert.equal(type, options.viewType);
      assert.equal(title, options.title);
      assert.deepEqual(column, { viewColumn: 1, preserveFocus: false });
      assert.equal(settings.retainContextWhenHidden, true);
      return makePanel();
    },
  };
  const panel = setupBrowsePanel({ Uri, window, ViewColumn: { Active: 1 } }, context, options);
  const restored = makePanel();
  assert.equal(setupBrowsePanel({ Uri }, context, options, restored), restored);
  assert.deepEqual(restored.webview.options, { enableScripts: true, localResourceRoots: options.localResourceRoots });
  assert.equal(restored.webview.html, panel.webview.html);
  assert.match(panel.webview.html, /default-src 'none'; style-src webview:; script-src webview:/);
  assert.match(panel.webview.html, /webview:\/ext\/media\/icons-browse\.css/);
  assert.match(panel.webview.html, /webview:\/ext\/media\/icons-browse\.js/);
  assert.match(panel.webview.html, /Breadcrumbs.*Sort.*id="refreshBtn"/s);
  assert.deepEqual(context.subscriptions, [options.onDispose, options.onMessage, options.onDispose, options.onMessage]);
});
