/**
 * Copy Lucide SVGs used by command icons and write `icon` entries into package.json.
 *
 * Source (when present): ../../src/harrix_swiss_knife/assets/lucide
 * Target: media/icons/lucide/*.svg
 *
 * Run: node sync-command-lucide-icons.js
 */

const fs = require('node:fs');
const path = require('node:path');

const EXT_ROOT = __dirname;
const PACKAGE_JSON = path.join(EXT_ROOT, 'package.json');
const OUT_DIR = path.join(EXT_ROOT, 'media', 'icons', 'lucide');
const HSK_LUCIDE = path.resolve(EXT_ROOT, '..', '..', 'src', 'harrix_swiss_knife', 'assets', 'lucide');

/** @type {Record<string, string>} commandId -> lucide name (without .svg) */
const COMMAND_LUCIDE = {
  'harrixNotesExplorerHsk.refresh': 'refresh-cw',
  'harrixNotesExplorerHsk.collapseFolders': 'fold-vertical',
  'harrixNotesExplorerHsk.collapseFoldersMenu': 'list-filter',
  'harrixNotesExplorerHsk.collapseFolders.all': 'chevrons-down-up',
  'harrixNotesExplorerHsk.collapseFolders.level1': 'list-tree',
  'harrixNotesExplorerHsk.collapseFolders.level2': 'folder-tree',
  'harrixNotesExplorerHsk.collapseFolders.level1Keep': 'bookmark',
  'harrixNotesExplorerHsk.collapseFolders.keepCurrentNote': 'file-text',
  'harrixNotesExplorerHsk.collapseFolders.expandAll': 'unfold-vertical',
  'harrixNotesExplorerHsk.addAlwaysExpandFolder': 'bookmark',
  'harrixNotesExplorerHsk.removeAlwaysExpandFolder': 'bookmark-x',
  'harrixNotesExplorerHsk.addAlwaysCollapseFolder': 'fold-vertical',
  'harrixNotesExplorerHsk.removeAlwaysCollapseFolder': 'unfold-vertical',
  'harrixNotesExplorerHsk.openIconsBrowse': 'layout-grid',
  'harrixNotesExplorerHsk.openPinnedBrowse': 'pin',
  'harrixNotesExplorerHsk.pinItem': 'pin',
  'harrixNotesExplorerHsk.unpinItem': 'pin-off',
  'harrixNotesExplorerHsk.togglePinItem': 'pin',
  'harrixNotesExplorerHsk.revealInOS': 'folder-open',
  'harrixNotesExplorerHsk.openMediaExternally': 'external-link',
  'harrixNotesExplorerHsk.copyPath': 'clipboard-copy',
  'harrixNotesExplorerHsk.copyFilename': 'clipboard',
  'harrixNotesExplorerHsk.openInTerminal': 'terminal',
  'harrixNotesExplorerHsk.findInFolder': 'folder-search',
  'harrixNotesExplorerHsk.cut': 'scissors',
  'harrixNotesExplorerHsk.copy': 'copy',
  'harrixNotesExplorerHsk.paste': 'clipboard-paste',
  'harrixNotesExplorerHsk.openNote': 'file-text',
  'harrixNotesExplorerHsk.openNoteInEditor': 'square-pen',
  'harrixNotesExplorerHsk.openNoteInPreview': 'eye',
  'harrixNotesExplorerHsk.openNoteInVisualEditor': 'palette',
  'harrixNotesExplorerHsk.showNoteAssets': 'paperclip',
  'harrixNotesExplorerHsk.hideNoteAssets': 'eye-off',
  'harrixNotesExplorerHsk.reloadNoteAssets': 'refresh-cw',
  'harrixNotesExplorerHsk.hideAllNoteAssets': 'paperclip',
  'harrixNotesExplorerHsk.openMarkdownPreviewTabInEditor': 'code',
  'harrixNotesExplorerHsk.createNote': 'file-plus',
  'harrixNotesExplorerHsk.createMarpNote': 'presentation',
  'harrixNotesExplorerHsk.createJupyterNote': 'notebook-pen',
  'harrixNotesExplorerHsk.presentMarp': 'play',
  'harrixNotesExplorerHsk.createFolder': 'folder-plus',
  'harrixNotesExplorerHsk.addFolderInNote': 'folder-plus',
  'harrixNotesExplorerHsk.addFileInNote': 'file-plus',
  'harrixNotesExplorerHsk.renameItem': 'pencil',
  'harrixNotesExplorerHsk.deleteItem': 'trash-2',
  'harrixNotesExplorerHsk.openMergedNote': 'layers',
  'harrixNotesExplorerHsk.beautifyMd': 'wand-sparkles',
  'harrixNotesExplorerHsk.regenerateGMd': 'refresh-cw',
  'harrixNotesExplorerHsk.beautifyRegenerateGMd': 'sparkles',
  'harrixNotesExplorerHsk.checkMarkdownInFolder': 'list-checks',
  'harrixNotesExplorerHsk.optimizeImagesFolder': 'image',
  'harrixNotesExplorerHsk.optimizeImagesFolderNoSizeLimit': 'images',
  'harrixNotesExplorerHsk.beautifyMdOptimizeImagesFolder': 'wand-sparkles',
  'harrixNotesExplorerHsk.beautifyMdOptimizeImagesFolderNoSizeLimit': 'images',
  'harrixNotesExplorerHsk.beautifyRegenerateGMdOptimizeImagesFolder': 'sparkles',
  'harrixNotesExplorerHsk.beautifyRegenerateGMdOptimizeImagesFolderNoSizeLimit': 'images',
  'harrixNotesExplorerHsk.convertToSiteArticleLink': 'link-2',
  'harrixNotesExplorerHsk.discardGitChangesInFolder': 'undo-2',
  'harrixNotesExplorerHsk.discardGitChangesInNote': 'undo-2',
  'harrixNotesExplorerHsk.newDiaryNote': 'book-open',
  'harrixNotesExplorerHsk.newDreamNote': 'moon',
  'harrixNotesExplorerHsk.newCasesNote': 'briefcase',
  'harrixNotesExplorerHsk.addFromTemplate': 'layout-template',
};

const DEFAULT_ICONS = {
  collapseFolders: 'collapse-all',
  collapseFoldersMenu: 'list-filter',
  openIconsBrowse: 'extensions',
  openPinnedBrowse: 'pinned',
  refresh: 'refresh',
  pinItem: 'pin',
  unpinItem: 'pinned',
  openNoteInVisualEditor: 'symbol-color',
  openNoteInEditor: 'edit',
  openNoteInPreview: 'open-preview',
  presentMarp: 'play',
  openMergedNote: 'layers',
};

const ICON_SETTING = 'config.harrixNotesExplorerHsk.useLucideIcons';
const DEFAULT_SUFFIX = '.defaultIcon';

// VS Code binds an icon to a command, not a menu entry. Give only visible
// buttons a second command, hidden from the palette, with the same arguments.
function syncDefaultIconButtons({ commands, menus }) {
  const originals = new Map(commands.map((cmd) => [cmd.command, cmd]));
  const aliases = new Set();
  menus.commandPalette = menus.commandPalette.filter((entry) => !entry.command.endsWith(DEFAULT_SUFFIX));
  for (const [menu, group] of [
    ['view/title', 'navigation'],
    ['editor/title', 'navigation'],
    ['view/item/context', 'inline'],
  ]) {
    menus[menu] = menus[menu].flatMap((entry) => {
      if (entry.command.endsWith(DEFAULT_SUFFIX)) return [];
      if (entry.group?.split('@')[0] !== group) return [entry];
      const original = originals.get(entry.command);
      const icon = DEFAULT_ICONS[entry.command.split('.').pop()];
      if (!original || !icon) throw new Error(`Missing default icon for ${entry.command}`);
      const command = entry.command + DEFAULT_SUFFIX;
      if (!aliases.has(command)) {
        aliases.add(command);
        commands.push({ ...original, command, icon: `$(${icon})` });
        menus.commandPalette.push({ command, when: 'false' });
      }
      const prefix = `${ICON_SETTING} && `;
      const when = entry.when.startsWith(prefix) ? entry.when : `${prefix}(${entry.when})`;
      return [
        { ...entry, when },
        { ...entry, command, when: `!${when}` },
      ];
    });
  }
}

/**
 * @param {string} lucideName
 * @returns {{ light: string, dark: string }}
 */
function iconContribution(lucideName) {
  const base = `media/icons/lucide/${lucideName}`;
  return { light: `${base}.light.svg`, dark: `${base}.svg` };
}

/**
 * VS Code displays command SVGs as images on toolbar and inline buttons.
 * Regular tree context menu entries are text-only.
 *
 * @param {string} svg
 * @param {string} ink
 * @returns {string}
 */
function prepareVsCodeCommandSvg(svg, ink) {
  const out = svg
    .trim()
    .replace(/^<svg\b([^>]*)>/, (_, attrs) => {
      // Only size the root; Lucide shapes such as <rect> have their own dimensions.
      const rest = attrs.replace(/\s(?:class|width|height)="[^"]*"/g, '');
      return `<svg width="16" height="16"${rest}>`;
    })
    .replace(/\b(stroke|fill)="(?:currentColor|#[0-9a-f]{6})"/gi, `$1="${ink}"`);
  return `${out}\n`;
}

/**
 * @param {string} lucideName
 */
function ensureLucideSvg(lucideName) {
  const icons = iconContribution(lucideName);
  const src = path.join(HSK_LUCIDE, `${lucideName}.svg`);
  // The standalone extension can regenerate both variants from its bundled SVG.
  const dark = path.join(EXT_ROOT, icons.dark);
  const svg = fs.readFileSync(fs.existsSync(src) ? src : dark, 'utf8');
  fs.writeFileSync(path.join(EXT_ROOT, icons.light), prepareVsCodeCommandSvg(svg, '#424242'), 'utf8');
  fs.writeFileSync(dark, prepareVsCodeCommandSvg(svg, '#ffffff'), 'utf8');
}

function main() {
  fs.mkdirSync(OUT_DIR, { recursive: true });
  const needed = new Set(Object.values(COMMAND_LUCIDE));
  for (const name of needed) {
    ensureLucideSvg(name);
  }

  const pkg = JSON.parse(fs.readFileSync(PACKAGE_JSON, 'utf8'));
  if (!Array.isArray(pkg?.contributes?.commands)) {
    throw new Error('package.json contributes.commands missing');
  }
  const commands = pkg.contributes.commands.filter((cmd) => !cmd.command.endsWith(DEFAULT_SUFFIX));
  pkg.contributes.commands = commands;

  let updated = 0;
  let missingMap = 0;
  for (const cmd of commands) {
    const lucideName = COMMAND_LUCIDE[cmd.command];
    if (!lucideName) {
      missingMap += 1;
      console.warn(`No Lucide mapping for ${cmd.command}`);
      continue;
    }
    cmd.icon = iconContribution(lucideName);
    updated += 1;
  }
  syncDefaultIconButtons(pkg.contributes);

  // Keep the explorer view on a codicon: custom SVG here can break the section
  // title / activity-bar glyph in Cursor and leave the tree looking empty.
  const views = pkg?.contributes?.views?.explorer;
  if (Array.isArray(views)) {
    for (const view of views) {
      if (view.id === 'harrixNotesExplorerHsk') {
        view.icon = '$(notebook)';
      }
    }
  }

  fs.writeFileSync(PACKAGE_JSON, `${JSON.stringify(pkg, null, 2)}\n`, 'utf8');
  console.log(`Synced ${needed.size} Lucide icon pairs → ${path.relative(EXT_ROOT, OUT_DIR)}`);
  console.log(`Updated icons on ${updated} command(s); ${missingMap} unmapped.`);
}

main();
