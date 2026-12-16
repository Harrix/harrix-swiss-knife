const fs = require('node:fs');
const vscode = require('vscode');
const { isJupyterMarkdown, renderJupyterPreviewHtml } = require('./jupyter-notebook');
const { isMarpMarkdown, renderMarpPreviewHtml } = require('./marp-deck');
const { unquoteYamlScalar } = require('./note-meta');
const { normalizeFsPath } = require('./note-paths');
const {
  escapeHtmlAttr,
  mediaExtFromSrc,
  resolveLocalMediaFsPath,
  renderOpenInSystemPlayerLink,
  PREVIEW_VIDEO_EXTENSIONS,
  PREVIEW_AUDIO_EXTENSIONS,
} = require('./preview-media');

/** @returns {Record<string, unknown>} */
function getPreviewCopyConfig() {
  const config = vscode.workspace.getConfiguration('harrixNotesExplorerHsk');
  const zone = Number(config.get('previewCopy.bottomHoverZonePx', 80));
  return {
    enabled: config.get('previewCopy.enabled', true) !== false,
    showTop: config.get('previewCopy.showTopButton', true) !== false,
    showBottom: config.get('previewCopy.showBottomButton', true) !== false,
    topAlwaysVisible: config.get('previewCopy.topAlwaysVisible', true) !== false,
    bottomHoverZonePx: Number.isFinite(zone) && zone >= 0 ? zone : 80,
    backgroundColor: normalizePreviewCopyColor(config.get('previewCopy.backgroundColor', '#fefefe'), '#fefefe'),
    borderColor: normalizePreviewCopyColor(config.get('previewCopy.borderColor', '#7f7f7f'), '#7f7f7f'),
    copiedColor: normalizePreviewCopyColor(config.get('previewCopy.copiedColor', '#388a34'), '#388a34'),
    collapseFrontmatter: config.get('previewFrontmatter.collapse', true) !== false,
    frontmatterSummary: normalizePreviewFrontmatterSummary(config.get('previewFrontmatter.summary', '📋 YAML')),
    colorizeHex: config.get('previewColorize.enabled', true) !== false,
  };
}

/** @param {unknown} value */
function normalizePreviewFrontmatterSummary(value) {
  const raw = String(value ?? '').trim();
  return raw || '📋 YAML';
}

/**
 * @param {unknown} value
 * @param {string} fallback
 */
function normalizePreviewCopyColor(value, fallback) {
  const raw = String(value ?? '').trim();
  if (!raw) {
    return fallback;
  }
  return raw.startsWith('#') ? raw : `#${raw}`;
}

/**
 * Format an indented YAML block under a top-level key (lists / nested maps).
 * @param {string[]} blockLines
 */
function formatYamlBlockValue(blockLines) {
  /** @type {string[]} */
  const simpleListItems = [];
  let isSimpleScalarList = true;
  for (const line of blockLines) {
    if (!line.trim() || line.trimStart().startsWith('#')) {
      continue;
    }
    const listItem = line.match(/^\s+-\s+(.*)$/);
    if (!listItem) {
      isSimpleScalarList = false;
      break;
    }
    const item = listItem[1].trim();
    // Nested map entry in a list: `- author: …` / continuation lines → not a simple list.
    if (/^[A-Za-z0-9_.-]+\s*:/.test(item)) {
      isSimpleScalarList = false;
      break;
    }
    simpleListItems.push(unquoteYamlScalar(item));
  }
  if (isSimpleScalarList && simpleListItems.length > 0) {
    return simpleListItems.join(', ');
  }
  return blockLines
    .map((line) => line.replace(/\s+$/, ''))
    .filter((line, idx, arr) => line.trim() || (idx > 0 && idx < arr.length - 1))
    .join('\n')
    .replace(/^\n+|\n+$/g, '');
}

/**
 * Parse YAML frontmatter into table rows. Handles `key: value` and indented lists
 * (`tags:\n  - a\n  - b` → `tags` / `a, b`). Nested maps keep a compact multi-line value.
 * @param {string} fmText
 * @returns {Array<[string, string]>}
 */
function parseFrontmatterRows(fmText) {
  const lines = String(fmText || '').split(/\r?\n/);
  /** @type {Array<[string, string]>} */
  const rows = [];
  let i = 0;
  while (i < lines.length) {
    const line = lines[i];
    if (!line.trim() || line.trimStart().startsWith('#')) {
      i += 1;
      continue;
    }
    // Top-level keys only (no leading indent).
    const kv = line.match(/^([A-Za-z0-9_.-]+)\s*:\s*(.*)$/);
    if (!kv) {
      i += 1;
      continue;
    }
    const key = kv[1];
    const value = kv[2].trim();
    i += 1;
    if (value) {
      rows.push([key, unquoteYamlScalar(value)]);
      continue;
    }
    /** @type {string[]} */
    const blockLines = [];
    while (i < lines.length) {
      const next = lines[i];
      if (!next.trim()) {
        // Blank line inside a block: keep only if more indented content follows.
        let look = i + 1;
        while (look < lines.length && !lines[look].trim()) {
          look += 1;
        }
        if (look < lines.length && /^\s+\S/.test(lines[look])) {
          blockLines.push(next);
          i += 1;
          continue;
        }
        break;
      }
      if (next.trimStart().startsWith('#') && /^\s+#/.test(next)) {
        i += 1;
        continue;
      }
      if (!/^\s+\S/.test(next)) {
        break;
      }
      blockLines.push(next);
      i += 1;
    }
    rows.push([key, formatYamlBlockValue(blockLines)]);
  }
  return rows;
}

/**
 * Escape text for an HTML table cell; preserve line breaks for nested YAML blocks.
 * @param {string} value
 */
function formatFrontmatterCellHtml(value) {
  return escapeHtmlAttr(value).replace(/\r\n|\n|\r/g, '<br>');
}

/**
 * @param {string} text
 * @returns {string} raw YAML body between `---` markers, or `''`
 */
function rawYamlFrontmatterFromText(text) {
  let src = typeof text === 'string' ? text : String(text ?? '');
  if (src.charCodeAt(0) === 0xfeff) {
    src = src.slice(1);
  }
  const match = src.match(/^---[ \t]*\r?\n([\s\S]*?)\r?\n---[ \t]*(?:\r?\n|$)/);
  return match ? match[1] : '';
}

/**
 * Split leading YAML frontmatter from Markdown source (fallback when engine has no front_matter rule).
 * @param {string} src
 * @returns {{ body: string, rows: Array<[string, string]>, raw: string } | null}
 */
function extractYamlFrontmatter(src) {
  let text = typeof src === 'string' ? src : String(src ?? '');
  if (text.charCodeAt(0) === 0xfeff) {
    text = text.slice(1);
  }
  if (!text.startsWith('---')) {
    return null;
  }
  const match = text.match(/^---[ \t]*\r?\n([\s\S]*?)\r?\n---[ \t]*(?:\r?\n|$)/);
  if (!match) {
    return null;
  }
  const raw = match[1];
  const rows = parseFrontmatterRows(raw);
  if (rows.length === 0 && !raw.trim()) {
    return null;
  }
  return { body: text.slice(match[0].length), rows, raw };
}

/**
 * Build frontmatter HTML (table when possible; otherwise a raw YAML `<pre>`).
 * @param {Array<[string, string]>} rows
 * @param {{ collapseFrontmatter?: boolean, frontmatterSummary?: string }} cfg
 * @param {string} [rawYaml]
 */
function buildFrontmatterPreviewHtml(rows, cfg, rawYaml = '') {
  let inner = '';
  if (rows.length > 0) {
    const tableRows = rows
      .map(([key, value]) => `<tr><td>${escapeHtmlAttr(key)}</td><td>${formatFrontmatterCellHtml(value)}</td></tr>`)
      .join('');
    inner = `<table class="frontmatter hne-frontmatter-table"><tbody>${tableRows}</tbody></table>\n`;
  } else if (String(rawYaml || '').trim()) {
    inner = `<pre class="hne-frontmatter-raw"><code>${escapeHtmlAttr(String(rawYaml).replace(/\n$/, ''))}</code></pre>\n`;
  } else {
    return '';
  }
  if (cfg.collapseFrontmatter === false) {
    return inner;
  }
  const summary = escapeHtmlAttr(normalizePreviewFrontmatterSummary(cfg.frontmatterSummary || '📋 YAML'));
  return (
    `<details class="hne-frontmatter-details">` +
    `<summary class="hne-frontmatter-summary">${summary}</summary>\n` +
    `${inner}` +
    `</details>\n`
  );
}

/**
 * Raw YAML content from a markdown-it front_matter token (VS Code yamlPreamble / markdown-it-front-matter).
 * @param {import('markdown-it/lib/token') | undefined} token
 */
function frontMatterContentFromToken(token) {
  if (!token) {
    return '';
  }
  if (typeof token.meta === 'string' && token.meta.trim()) {
    return token.meta;
  }
  if (token.meta && typeof token.meta === 'object') {
    if (typeof token.meta.content === 'string' && token.meta.content) {
      return token.meta.content;
    }
    // Some hosts put parsed key/value pairs directly on meta (no `.content`).
    if (!('content' in token.meta)) {
      try {
        const entries = Object.entries(token.meta);
        if (entries.length > 0) {
          return entries
            .map(([k, v]) => `${k}: ${v == null ? '' : typeof v === 'string' ? v : JSON.stringify(v)}`)
            .join('\n');
        }
      } catch {
        // ignore
      }
    }
  }
  if (typeof token.content === 'string' && token.content) {
    return token.content;
  }
  if (typeof token.info === 'string' && token.info.trim()) {
    return token.info;
  }
  return '';
}

/**
 * Resolve document URI from markdown-it render `env` (VS Code / Cursor shapes).
 * @param {unknown} env
 * @returns {vscode.Uri | undefined}
 */
function uriFromMarkdownRenderEnv(env) {
  if (!env || typeof env !== 'object') {
    return undefined;
  }
  const record = /** @type {Record<string, unknown>} */ (env);
  const candidates = [record.currentDocument, record.resource, record.uri, record.document];
  for (const c of candidates) {
    if (c instanceof vscode.Uri) {
      return c;
    }
    if (c && typeof c === 'object' && /** @type {{ uri?: unknown }} */ (c).uri instanceof vscode.Uri) {
      return /** @type {{ uri: vscode.Uri }} */ (c).uri;
    }
    if (typeof c === 'string' && c) {
      try {
        return c.includes(':') ? vscode.Uri.parse(c) : vscode.Uri.file(c);
      } catch {
        // ignore
      }
    }
  }
  return undefined;
}

/**
 * Read YAML frontmatter body from the note file when the front_matter token has no content
 * (seen in Cursor classic preview).
 * @param {unknown} env
 */
function resolveFrontmatterRawFromEnv(env) {
  const uri = uriFromMarkdownRenderEnv(env);
  if (uri?.scheme !== 'file') {
    return '';
  }
  const target = normalizeFsPath(uri.fsPath);
  for (const doc of vscode.workspace.textDocuments) {
    if (doc.uri.scheme === 'file' && normalizeFsPath(doc.uri.fsPath) === target) {
      return rawYamlFrontmatterFromText(doc.getText());
    }
  }
  try {
    return rawYamlFrontmatterFromText(fs.readFileSync(uri.fsPath, 'utf8'));
  } catch {
    return '';
  }
}

/**
 * @param {import('markdown-it/lib/token') | undefined} token
 * @param {unknown} env
 */
function resolveFrontmatterRaw(token, env) {
  let raw = frontMatterContentFromToken(token);
  if (!String(raw).trim()) {
    raw = resolveFrontmatterRawFromEnv(env);
  }
  return raw;
}

/**
 * markdown-it block rule for `---` YAML frontmatter (used when the host has no built-in rule).
 * @type {import('markdown-it/lib/parser_block').RuleBlock}
 */
function hneFrontMatterBlockRule(state, startLine, endLine, silent) {
  if (startLine !== 0 || state.tShift[startLine] !== 0) {
    return false;
  }
  const firstLine = state.src.slice(state.bMarks[startLine], state.eMarks[startLine]).replace(/\s+$/, '');
  if (firstLine !== '---' && firstLine !== '\uFEFF---') {
    return false;
  }
  let nextLine = startLine + 1;
  let foundEnd = false;
  for (; nextLine < endLine; nextLine += 1) {
    if (state.tShift[nextLine] !== 0) {
      continue;
    }
    const line = state.src.slice(state.bMarks[nextLine], state.eMarks[nextLine]).replace(/\s+$/, '');
    if (line === '---') {
      foundEnd = true;
      break;
    }
  }
  if (!foundEnd) {
    return false;
  }
  if (silent) {
    return true;
  }
  const rawContent = state.src.slice(state.bMarks[startLine + 1], state.bMarks[nextLine]).replace(/\n$/, '');
  const token = state.push('front_matter', '', 0);
  token.block = true;
  token.hidden = false;
  token.markup = '---';
  token.map = [startLine, nextLine + 1];
  token.meta = { content: rawContent };
  token.content = rawContent;
  state.line = nextLine + 1;
  return true;
}

function applyPreviewMarkdownItExtensions(/** @type {import('markdown-it')} */ md) {
  const defaultImageRender =
    md.renderer.rules.image || ((tokens, idx, options, _env, self) => self.renderToken(tokens, idx, options));

  md.renderer.rules.image = (tokens, idx, options, env, self) => {
    const token = tokens[idx];
    const src = token.attrGet('src') || '';
    const dataSrc = token.attrGet('data-src') || '';
    const ext = mediaExtFromSrc(dataSrc || src);
    if (!PREVIEW_VIDEO_EXTENSIONS.has(ext) && !PREVIEW_AUDIO_EXTENSIONS.has(ext)) {
      return defaultImageRender(tokens, idx, options, env, self);
    }
    const title = token.attrGet('title');
    const titleAttr = title ? ` title="${escapeHtmlAttr(title)}"` : '';

    const localFsPath = resolveLocalMediaFsPath(dataSrc, src, env);
    const openLink = localFsPath ? renderOpenInSystemPlayerLink(localFsPath) : '';

    if (PREVIEW_VIDEO_EXTENSIONS.has(ext)) {
      return (
        `<div class="hne-md-media">` +
        `<video class="hne-md-video" controls playsinline src="${escapeHtmlAttr(src)}"${titleAttr}></video>\n` +
        `${openLink}</div>`
      );
    }
    return (
      `<div class="hne-md-media">` +
      `<audio class="hne-md-audio" controls src="${escapeHtmlAttr(src)}"${titleAttr}></audio>\n` +
      `${openLink}</div>`
    );
  };

  // Do not override `front_matter`: VS Code yamlPreamble assigns its renderer
  // after this plugin. Extra HTML (`<details>`, a hooked rule) blanks the
  // Source|Preview tab in current VS Code / Cursor. Collapse is done in
  // preview-copy.js on the classic webview table.

  // If the host has no front_matter block rule, add one (older / stripped engines).
  let hasFrontMatterRule = true;
  try {
    md.block.ruler.enable(['front_matter'], true);
  } catch {
    hasFrontMatterRule = false;
  }
  if (!hasFrontMatterRule) {
    try {
      md.block.ruler.before('fence', 'front_matter', hneFrontMatterBlockRule, {
        alt: ['paragraph', 'reference', 'blockquote', 'list'],
      });
    } catch {
      try {
        md.block.ruler.push('front_matter', hneFrontMatterBlockRule, {
          alt: ['paragraph', 'reference', 'blockquote', 'list'],
        });
      } catch {
        // ignore
      }
    }
  }

  const originalParse = md.parse.bind(md);
  md.parse = (src, env) => {
    const nextEnv = env && typeof env === 'object' ? env : {};
    const text = typeof src === 'string' ? src : String(src ?? '');
    nextEnv.hneMarpSource = text;
    nextEnv.hneIsMarp = isMarpMarkdown(text);
    nextEnv.hneJupyterSource = text;
    nextEnv.hneIsJupyter = isJupyterMarkdown(text);
    return originalParse(src, nextEnv);
  };

  const originalRendererRender = md.renderer.render.bind(md.renderer);
  md.renderer.render = (tokens, options, env) => {
    try {
      const json = escapeHtmlAttr(JSON.stringify(getPreviewCopyConfig()));
      const configHtml = `<div id="hne-preview-copy-config" style="display:none" data-config="${json}"></div>`;
      const renderFragment = (markdown) => originalRendererRender(originalParse(markdown || ' ', {}), options, {});
      if (env?.hneIsMarp && env.hneMarpSource) {
        return configHtml + renderMarpPreviewHtml(env.hneMarpSource, renderFragment);
      }
      if (env?.hneIsJupyter && env.hneJupyterSource) {
        const noteUri = uriFromMarkdownRenderEnv(env);
        const notebookHtml = renderJupyterPreviewHtml(
          env.hneJupyterSource,
          noteUri?.scheme === 'file' ? noteUri.fsPath : undefined,
          renderFragment,
        );
        if (notebookHtml) {
          return configHtml + notebookHtml;
        }
      }
      if (Array.isArray(tokens)) {
        for (const token of tokens) {
          if (token?.type !== 'front_matter') {
            continue;
          }
          if (frontMatterContentFromToken(token).trim()) {
            continue;
          }
          const raw = resolveFrontmatterRaw(token, env);
          if (!String(raw).trim()) {
            continue;
          }
          token.meta = { ...(token.meta && typeof token.meta === 'object' ? token.meta : {}), content: raw };
          token.content = raw;
        }
      }
      return configHtml + originalRendererRender(tokens, options, env);
    } catch (err) {
      console.error('[Harrix Notes HSK] markdown-it render failed:', err);
      return originalRendererRender(tokens, options, env);
    }
  };

  // Fallback for hosts that still call `md.render(src)` (and may lack front_matter tokens).
  const render = md.render.bind(md);
  md.render = (src, env) => {
    const cfg = getPreviewCopyConfig();
    const text = typeof src === 'string' ? src : String(src ?? '');
    const extracted = extractYamlFrontmatter(text);
    if (!extracted) {
      return render(src, env);
    }
    const withTokens = render(src, env);
    if (
      withTokens.includes('hne-frontmatter-table') ||
      withTokens.includes('hne-frontmatter-details') ||
      withTokens.includes('hne-frontmatter-raw')
    ) {
      return withTokens;
    }
    // No front_matter token emitted — strip YAML and inject our block after the config div.
    const bodyHtml = render(extracted.body, env);
    const fmHtml = buildFrontmatterPreviewHtml(extracted.rows, cfg, extracted.raw);
    const configClose = '</div>';
    const configMark = 'id="hne-preview-copy-config"';
    const markAt = bodyHtml.indexOf(configMark);
    if (markAt !== -1) {
      const closeAt = bodyHtml.indexOf(configClose, markAt);
      if (closeAt !== -1) {
        const insertAt = closeAt + configClose.length;
        return bodyHtml.slice(0, insertAt) + fmHtml + bodyHtml.slice(insertAt);
      }
    }
    return fmHtml + bodyHtml;
  };

  return md;
}

function registerPreviewCopyMarkdownPlugin() {
  return {
    extendMarkdownIt(/** @type {import('markdown-it')} */ md) {
      // Source|Preview in Cursor and current VS Code is Tiptap/ProseMirror and
      // still loads `markdown.markdownItPlugins`. Extra HTML (config <div>,
      // <details>, custom front_matter) blanks the pane. Classic
      // `markdown.showPreview` is enhanced only by preview-copy.js / CSS.
      try {
        if (vscode.workspace.getConfiguration('harrixNotesExplorerHsk').get('previewMarkdownItExtensions') === true) {
          return applyPreviewMarkdownItExtensions(md);
        }
      } catch (err) {
        console.error('[Harrix Notes HSK] extendMarkdownIt failed:', err);
      }
      return md;
    },
  };
}

/**
 * @param {vscode.ExtensionContext} context
 */
function registerPreviewCopyConfigRefresh(context) {
  context.subscriptions.push(
    vscode.workspace.onDidChangeConfiguration((e) => {
      if (
        !e.affectsConfiguration('harrixNotesExplorerHsk.previewCopy') &&
        !e.affectsConfiguration('harrixNotesExplorerHsk.previewFrontmatter') &&
        !e.affectsConfiguration('harrixNotesExplorerHsk.previewColorize') &&
        !e.affectsConfiguration('harrixNotesExplorerHsk.previewMarkdownItExtensions')
      ) {
        return;
      }
      void vscode.commands.executeCommand('markdown.preview.refresh');
    }),
  );
}

module.exports = { registerPreviewCopyMarkdownPlugin, registerPreviewCopyConfigRefresh };
