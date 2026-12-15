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

/** Extra Lucide names used by the explorer view contribution icon. */
const EXTRA_LUCIDE = ['notebook'];

/**
 * @param {string} lucideName
 * @returns {string}
 */
function iconContribution(lucideName) {
  const rel = `media/icons/lucide/${lucideName}.svg`;
  return { light: rel, dark: rel };
}

/**
 * @param {string} lucideName
 */
function ensureLucideSvg(lucideName) {
  fs.mkdirSync(OUT_DIR, { recursive: true });
  const dest = path.join(OUT_DIR, `${lucideName}.svg`);
  const src = path.join(HSK_LUCIDE, `${lucideName}.svg`);
  if (fs.existsSync(src)) {
    let svg = fs.readFileSync(src, 'utf8');
    // Keep stroke theming; drop fixed pixel size so VS Code scales the icon.
    svg = svg.replace(/\swidth="24"/, '').replace(/\sheight="24"/, '');
    fs.writeFileSync(dest, svg, 'utf8');
    return;
  }
  if (fs.existsSync(dest)) {
    return;
  }
  throw new Error(`Missing Lucide SVG: ${lucideName} (looked in ${src})`);
}

function main() {
  const needed = new Set([...Object.values(COMMAND_LUCIDE), ...EXTRA_LUCIDE]);
  for (const name of needed) {
    ensureLucideSvg(name);
  }

  const pkg = JSON.parse(fs.readFileSync(PACKAGE_JSON, 'utf8'));
  const commands = pkg?.contributes?.commands;
  if (!Array.isArray(commands)) {
    throw new Error('package.json contributes.commands missing');
  }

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

  const views = pkg?.contributes?.views?.explorer;
  if (Array.isArray(views)) {
    for (const view of views) {
      if (view.id === 'harrixNotesExplorerHsk') {
        view.icon = iconContribution('notebook');
      }
    }
  }

  // Drop obsolete hand-drawn browse icon path if still referenced elsewhere — keep file for now.
  fs.writeFileSync(PACKAGE_JSON, `${JSON.stringify(pkg, null, 2)}\n`, 'utf8');
  console.log(`Synced ${needed.size} Lucide SVG(s) → ${path.relative(EXT_ROOT, OUT_DIR)}`);
  console.log(`Updated icons on ${updated} command(s); ${missingMap} unmapped.`);
}

main();
