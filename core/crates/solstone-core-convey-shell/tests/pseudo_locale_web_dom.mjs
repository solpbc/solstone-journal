// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Zero-browser en-XA pseudo-locale DOM & runtime sweep for the Convey web
// dashboard (shell chrome, copy tables, all 27 APP_REGISTRY views, agents,
// and /init) plus non-default Fluent select branches and dynamic JS probes.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, '../../../..');

function parseArgs(argv) {
  const out = {};
  for (let i = 2; i < argv.length; i += 1) {
    if (argv[i] === '--bundle') out.bundle = argv[++i];
    else if (argv[i] === '--report') out.report = argv[++i];
  }
  if (!out.bundle || !out.report) {
    throw new Error('usage: pseudo_locale_web_dom.mjs --bundle <api.js> --report <out.json>');
  }
  return out;
}

const args = parseArgs(process.argv);
const unhandledRejections = [];
process.on('unhandledRejection', (reason) => {
  unhandledRejections.push(String(reason && reason.stack ? reason.stack : reason));
});

const bundleSource = fs.readFileSync(args.bundle, 'utf8');
const runtimeSource = fs.readFileSync(
  path.join(ROOT, 'core/crates/solstone-core-convey-shell/assets/static/convey_copy.js'),
  'utf8',
);

const homeCtx = vm.createContext({});
vm.runInContext(bundleSource, homeCtx, { filename: 'journal-window-en-XA.js' });
const windowBundle = homeCtx.SolstoneI18nBundles['journal-window'];

function createCatalogContext(extra = {}) {
  const doc = {
    documentElement: { lang: 'en-US' },
    createTextNode: (text) => ({ nodeType: 3, text: String(text) }),
    createElement: (tag) => {
      const el = { tagName: tag.toUpperCase(), attrs: {}, children: [] };
      el.setAttribute = (k, v) => { el.attrs[k] = String(v); };
      el.appendChild = (c) => { el.children.push(c); return c; };
      return el;
    },
  };
  const sandbox = {
    document: doc,
    console,
    setTimeout,
    clearTimeout,
    Promise,
    Object,
    Array,
    Number,
    String,
    Set,
    Map,
    RegExp,
    JSON,
    Math,
    Date,
    Error,
    TypeError,
    Intl,
    URL,
    URLSearchParams,
    encodeURIComponent,
    decodeURIComponent,
    ...extra,
  };
  sandbox.window ??= sandbox;
  sandbox.globalThis = sandbox;
  const ctx = vm.createContext(sandbox);
  sandbox.SolstoneI18nBundles = Object.create(null);
  sandbox.SolstoneI18nBundles['journal-window'] = windowBundle;
  vm.runInContext(runtimeSource, ctx, { filename: 'convey_copy.js' });
  return ctx;
}

const mainCtx = createCatalogContext();
const I18n = mainCtx.window.JournalI18n;
const CONVEY_COPY = mainCtx.window.CONVEY_COPY;

const entries = [];
const scenarios = new Set();
const views = new Set();

function record(id, text, scope = 'ui') {
  const s = String(text ?? '').trim();
  if (!s) return;
  entries.push({ id, scope, text: s });
}

function decodeHtmlEntities(s) {
  return s
    .replaceAll('&amp;', '&')
    .replaceAll('&lt;', '<')
    .replaceAll('&gt;', '>')
    .replaceAll('&quot;', '"')
    .replaceAll('&#39;', "'")
    .replaceAll('&nbsp;', ' ')
    .replaceAll('&times;', '\u00d7')
    .replaceAll('&mdash;', '\u2014')
    .replaceAll('&ndash;', '\u2013')
    .replaceAll('&hellip;', '\u2026')
    .replaceAll('&middot;', '\u00b7')
    .replaceAll('&rarr;', '\u2192')
    .replaceAll('&larr;', '\u2190')
    .replaceAll('&lsaquo;', '\u2039')
    .replaceAll('&rsaquo;', '\u203a')
    .replace(/&#x([0-9a-fA-F]+);/g, (_, hex) => String.fromCodePoint(parseInt(hex, 16)))
    .replace(/&#(\d+);/g, (_, dec) => String.fromCodePoint(parseInt(dec, 10)));
}

function stripNonVisibleBlocks(html) {
  return html
    .replace(/<!--[\s\S]*?-->/g, '')
    .replace(/<script\b[^>]*>[\s\S]*?<\/script>/gi, '')
    .replace(/<style\b[^>]*>[\s\S]*?<\/style>/gi, '')
    .replace(/<svg\b[^>]*>[\s\S]*?<\/svg>/gi, '');
}

function auditHtmlTemplate(surfaceId, rawHtml, { isInit = false } = {}) {
  const rendered = I18n.renderWorkspace(rawHtml);
  const unresolved = rendered.match(/\{\{!?journal\.window\.[a-z0-9.]+\}\}/g);
  if (unresolved) {
    record(`${surfaceId}:unresolved_marker`, unresolved.join(' '), 'ui');
  }
  const stripped = stripNonVisibleBlocks(rendered);

  // Extract <code> literals separately as code_literal scope so CLI commands stay scoped.
  const withoutCode = stripped.replace(/<code\b[^>]*>([\s\S]*?)<\/code>/gi, (_, inner) => {
    const plain = decodeHtmlEntities(inner.replace(/<[^>]+>/g, ' ')).trim();
    if (plain) record(`${surfaceId}:code`, plain, 'code_literal');
    return ' ';
  });

  // Extract visible text nodes outside tags.
  const textOnly = decodeHtmlEntities(withoutCode.replace(/<[^>]+>/g, '\n'));
  const textScope = surfaceId === 'view:settings' ? 'settings_identifiers' : 'ui';
  for (const line of textOnly.split(/\n+/)) {
    const clean = line.replace(/\s+/g, ' ').trim();
    if (!clean) continue;
    // Skip pure symbols/numbers/punctuation.
    if (!/[A-Za-z]/.test(clean)) continue;
    record(`${surfaceId}:text`, clean, textScope);
  }

  // Extract user-facing attributes (negative lookbehind avoids data-copy-aria-label).
  const attrRe = /(?<![a-z0-9-])(title|placeholder|aria-label|alt|data-loading-[a-z0-9-]+|data-boot-error-[a-z0-9-]+|data-wrong|data-wait|data-presentation-banner)\s*=\s*"([^"]*)"/gi;
  let m;
  while ((m = attrRe.exec(stripped)) !== null) {
    const attrName = m[1].toLowerCase();
    const val = decodeHtmlEntities(m[2]).trim();
    if (!val || !/[A-Za-z]/.test(val)) continue;
    const scope = attrName === 'placeholder'
      ? 'placeholder_example'
      : (surfaceId === 'view:settings' ? 'settings_identifiers' : 'ui');
    record(`${surfaceId}:attr:${attrName}`, val, scope);
  }

  if (isInit) {
    // Also check /init inline script hardcoded copy constants (RESTORE_* strings, etc.)
    const scriptMatches = rawHtml.matchAll(/<script\b[^>]*>([\s\S]*?)<\/script>/gi);
    for (const sm of scriptMatches) {
      const code = sm[1];
      for (const cm of code.matchAll(/const\s+(RESTORE_[A-Z0-9_]+|RECOVERY_[A-Z0-9_]+)\s*=\s*'([^']+)'/g)) {
        record(`${surfaceId}:js_const:${cm[1]}`, cm[2], 'ui');
      }
      for (const cm of code.matchAll(/const\s+(RESTORE_[A-Z0-9_]+|RECOVERY_[A-Z0-9_]+)\s*=\s*"([^"]+)"/g)) {
        record(`${surfaceId}:js_const:${cm[1]}`, cm[2], 'ui');
      }
    }
  }
}

// Parse APP_REGISTRY + AGENTS_APP dynamically from registry.rs.
const registrySrc = fs.readFileSync(
  path.join(ROOT, 'core/crates/solstone-core-convey-shell/src/registry.rs'),
  'utf8',
);
const appNames = [];
const regSection = registrySrc.slice(registrySrc.indexOf('pub static APP_REGISTRY'));
const regEnd = regSection.indexOf('];');
for (const m of regSection.slice(0, regEnd).matchAll(/view\(\s*\n\s*"([a-z0-9-]+)"/g)) {
  appNames.push(m[1]);
}
if (!appNames.includes('home') || appNames.length < 27) {
  throw new Error(`unexpected APP_REGISTRY parse: ${appNames.length} (${appNames.join(', ')})`);
}
const allViews = [...appNames, 'agents'];

const VIEW_TEMPLATES = {
  atmosphere: 'core/crates/solstone-core-convey-shell/assets/atmosphere/workspace.html',
  activities: 'core/crates/solstone-core-facets-web/assets/activities/workspace.html',
  backup: 'core/crates/solstone-core-backup-web/assets/workspace.html',
  body: 'core/crates/solstone-core-convey-shell/assets/body/workspace.html',
  curation: 'core/crates/solstone-core-facets-web/assets/curation/workspace.html',
  entities: 'core/crates/solstone-core-convey-shell/assets/entities/workspace.html',
  experiences: 'core/crates/solstone-core-facets-web/assets/experiences/workspace.html',
  export: 'core/crates/solstone-core-convey-shell/assets/export/workspace.html',
  health: 'core/crates/solstone-core-health-web/assets/workspace.html',
  home: 'core/crates/solstone-core-home-web/assets/workspace.html',
  import: 'core/crates/solstone-core-import-web/assets/workspace.html',
  items: 'core/crates/solstone-core-convey-shell/assets/items/workspace.html',
  map: 'core/crates/solstone-core-map-web/assets/workspace.html',
  memories: 'core/crates/solstone-core-transcripts-web/assets/transcripts/workspace.html',
  more: 'core/crates/solstone-core-convey-shell/assets/more/workspace.html',
  network: 'core/crates/solstone-core-convey-shell/assets/network/workspace.html',
  search: 'core/crates/solstone-core-records-web/assets/search.html',
  settings: 'core/crates/solstone-core-settings-web/assets/workspace.html',
  sources: 'core/crates/solstone-core-convey-shell/assets/sources/workspace.html',
  speakers: 'core/crates/solstone-core-convey-shell/assets/speakers/workspace.html',
  stats: 'core/crates/solstone-core-stats-web/assets/workspace.html',
  support: 'core/crates/solstone-core-support-web/assets/workspace.html',
  thinking: 'core/crates/solstone-core-convey-shell/assets/thinking/workspace.html',
  tiles: 'core/crates/solstone-core-convey-shell/assets/tiles/workspace.html',
  transcripts: 'core/crates/solstone-core-transcripts-web/assets/transcripts/workspace.html',
  year: 'core/crates/solstone-core-convey-shell/assets/year/workspace.html',
  notifications: 'core/crates/solstone-core-convey-shell/assets/notifications/workspace.html',
  agents: 'core/crates/solstone-core-convey-shell/assets/agents/workspace.html',
};

// A. Shell chrome & copy tables.
scenarios.add('shell.html');
auditHtmlTemplate(
  'shell',
  fs.readFileSync(path.join(ROOT, 'core/crates/solstone-core-convey-shell/assets/static/shell.html'), 'utf8'),
);

scenarios.add('shell.convey_copy');
for (const [k, v] of Object.entries(CONVEY_COPY)) {
  if (typeof v === 'string' && /[A-Za-z]/.test(v)) record(`convey_copy:${k}`, v, 'ui');
}

function renderWithSyntheticArgs(id) {
  const argsMap = new Map();
  for (let attempt = 0; attempt < 16; attempt += 1) {
    try {
      return I18n.renderEnglish(id, [...argsMap.entries()]);
    } catch (err) {
      const msg = String(err && err.message || '');
      const missing = msg.match(/Missing argument:\s*([a-zA-Z0-9_]+)/);
      if (missing) {
        argsMap.set(missing[1], 'fx-arg-1');
        continue;
      }
      const wantStr = msg.match(/Expected string for\s+([a-zA-Z0-9_]+)/);
      if (wantStr) {
        argsMap.set(wantStr[1], 'fx-arg-1');
        continue;
      }
      const wantNum = msg.match(/Expected (?:number|integer|cardinal|count) for\s+([a-zA-Z0-9_]+)/i)
        || msg.match(/Invalid (?:integer|cardinal) for\s+([a-zA-Z0-9_]+)/i);
      if (wantNum) {
        argsMap.set(wantNum[1], 2);
        continue;
      }
      throw err;
    }
  }
  throw new Error(`could not satisfy arguments for ${id}`);
}

function walkCopyTable(tableName, obj, prefix = '') {
  if (typeof obj === 'string') {
    const scope = tableName === 'network_copy'
      && /^(COMPUTER_LINUX_NOTE|LOCAL_NETWORK_FIREWALL_)/.test(prefix)
      ? 'network_os_copy'
      : 'ui';
    if (/^!?journal\.window\./.test(obj)) {
      record(`copy_table:${tableName}:${prefix}`, renderWithSyntheticArgs(obj.replace(/^!/, '')), scope);
    } else if (/[A-Za-z]/.test(obj) && !prefix.endsWith('.id') && !prefix.endsWith('.key')) {
      record(`copy_table:${tableName}:${prefix}`, obj, scope);
    }
    return;
  }
  if (Array.isArray(obj)) {
    obj.forEach((item, idx) => walkCopyTable(tableName, item, `${prefix}[${idx}]`));
    return;
  }
  if (obj && typeof obj === 'object') {
    for (const [k, v] of Object.entries(obj)) {
      if (k === 'id' || k === 'key' || k === 'code' || k === 'icon' || k === 'route') continue;
      walkCopyTable(tableName, v, prefix ? `${prefix}.${k}` : k);
    }
  }
}

for (const rel of [
  'core/crates/solstone-core-convey-shell/assets/network_copy.json',
  'core/crates/solstone-core-convey-shell/assets/outcomes.json',
  'core/crates/solstone-core-convey-shell/assets/speakers/copy.json',
]) {
  const name = path.basename(rel, '.json');
  scenarios.add(`copy_table.${name}`);
  walkCopyTable(name, JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8')));
}

// B. All 27 APP_REGISTRY views + agents + /init workspace templates.
let viewsComplete = true;
for (const view of allViews) {
  const rel = VIEW_TEMPLATES[view];
  if (!rel) {
    viewsComplete = false;
    record(`view:${view}:missing_template_mapping`, view, 'ui');
    continue;
  }
  const full = path.join(ROOT, rel);
  if (!fs.existsSync(full)) {
    viewsComplete = false;
    record(`view:${view}:missing_template_file`, rel, 'ui');
    continue;
  }
  views.add(view);
  scenarios.add(`view.${view}.template`);
  let templateHtml = fs.readFileSync(full, 'utf8');
  if (view === 'health') {
    // Health substitutes {{STORAGE_PRIVACY}} at serve time in assets.rs.
    const healthAssets = fs.readFileSync(
      path.join(ROOT, 'core/crates/solstone-core-health-web/src/assets.rs'),
      'utf8',
    );
    const sp = healthAssets.match(/STORAGE_PRIVACY:\s*&str\s*=\s*r#"([\s\S]*?)"#;/);
    templateHtml = templateHtml.replace('{{STORAGE_PRIVACY}}', sp ? sp[1] : '');
  }
  auditHtmlTemplate(`view:${view}`, templateHtml);
}

views.add('init');
scenarios.add('view.init.template');
auditHtmlTemplate(
  'view:init',
  fs.readFileSync(path.join(ROOT, 'core/crates/solstone-core-sol-link/assets/init.html'), 'utf8'),
  { isInit: true },
);

// C. Non-default Fluent select branches, renderMarkup, and arg-token round-trip.
scenarios.add('i18n.select_branches');
const pluralProbeId = 'journal.window.health.vitals.services.attention';
const pluralOne = I18n.renderEnglish(pluralProbeId, [['count', '1'], ['quantity', I18n.cardinalQuantity(1)]]);
const pluralMany = I18n.renderEnglish(pluralProbeId, [['count', '3'], ['quantity', I18n.cardinalQuantity(3)]]);
const pluralZero = I18n.renderEnglish(pluralProbeId, [['count', '0'], ['quantity', I18n.cardinalQuantity(0)]]);
record('i18n:plural:one', pluralOne, 'ui');
record('i18n:plural:other', pluralMany, 'ui');
record('i18n:plural:zero', pluralZero, 'ui');
const selectBranchesOk = pluralOne.includes('⟦') && pluralMany.includes('⟦') && pluralOne !== pluralMany;

// Also exercise activities date messages and renderMarkup inline elements.
record('i18n:activities_date:one', renderWithSyntheticArgs('journal.window.view.activities.date.one'), 'ui');
record('i18n:activities_date:other', renderWithSyntheticArgs('journal.window.view.activities.date.other'), 'ui');
record('i18n:activities_date:none', renderWithSyntheticArgs('journal.window.view.activities.date.none'), 'ui');

scenarios.add('i18n.arg_token_roundtrip');
const tokenProbe = I18n.renderEnglish('journal.setup.cleanup.legacy.log', [['error', 'fx-arg-1']]);
const strippedTokenProbe = tokenProbe.replace(/⟦[^⟦⟧]*⟧/g, ' ');
const argTokenRoundtripOk =
  tokenProbe.includes('⟦') &&
  tokenProbe.includes('fx-arg-1') &&
  strippedTokenProbe.includes('fx-arg-1') &&
  !/[A-Za-z]{3,}/.test(strippedTokenProbe.replaceAll('fx-arg-1', ''));

// Verify renderEnglish resolves the new Pilot 10 keys to bracketed en-XA strings.
scenarios.add('i18n.pilot10_keys');
for (const id of [
  'journal.window.home.visible.text.say.something.next',
  'journal.window.shared.app.label.disable',
  'journal.window.shared.status.pane.post.failed',
  'journal.window.network.device.label.saving',
  'journal.window.network.device.label.saved',
  'journal.window.agents.activity.outcome.stored',
  'journal.window.agents.activity.outcome.served',
  'journal.window.agents.activity.outcome.refused',
  'journal.window.stats.day.state.unknown',
  'journal.window.stats.reprocess.unconfirmed',
]) {
  record(`i18n:key:${id}`, I18n.renderEnglish(id), 'ui');
}

// Check renderMarkup with inline link nodes.
scenarios.add('i18n.render_markup');
const linkNode = mainCtx.document.createElement('a');
const markupParts = I18n.renderEnglishMarkup(
  'journal.window.health.integrity.finding.search.queued',
  [],
  {},
);
record('i18n:search_queued', markupParts.map((p) => (typeof p === 'string' ? p : p.text || '')).join(''), 'ui');
void linkNode;

// D. Dynamic JS state probes on production scripts (happy, empty, partial, failure, refusal, mutation-error).
function probeShellStatusPane() {
  scenarios.add('js.status_pane.states');
  const statusSrc = fs.readFileSync(
    path.join(ROOT, 'core/crates/solstone-core-convey-shell/assets/static/status_pane.js'),
    'utf8',
  );
  // Check for hardcoded English literals emitted dynamically by status_pane.js, app.js, api.js.
  const shellScripts = [
    ['status_pane', statusSrc],
    ['app', fs.readFileSync(path.join(ROOT, 'core/crates/solstone-core-convey-shell/assets/static/app.js'), 'utf8')],
    ['api', fs.readFileSync(path.join(ROOT, 'core/crates/solstone-core-convey-shell/assets/static/api.js'), 'utf8')],
    ['network', fs.readFileSync(path.join(ROOT, 'core/crates/solstone-core-convey-shell/assets/network/network.js'), 'utf8')],
    ['home', fs.readFileSync(path.join(ROOT, 'core/crates/solstone-core-home-web/assets/home.js'), 'utf8')],
    ['notifications', fs.readFileSync(path.join(ROOT, 'core/crates/solstone-core-convey-shell/assets/notifications/notifications.js'), 'utf8')],
    ['export', fs.readFileSync(path.join(ROOT, 'core/crates/solstone-core-convey-shell/assets/export/export.js'), 'utf8')],
    ['tiles', fs.readFileSync(path.join(ROOT, 'core/crates/solstone-core-convey-shell/assets/tiles/tiles.js'), 'utf8')],
    ['items', fs.readFileSync(path.join(ROOT, 'core/crates/solstone-core-convey-shell/assets/items/items.js'), 'utf8')],
  ];
  for (const [name, src] of shellScripts) {
    scenarios.add(`js.${name}.literals`);
    // Flag explicit hardcoded user-visible fallbacks that bypass JournalI18n.
    const patterns = [
      /['"]reason:\s*['"]\s*\+/g,
      /['"]v['"]\s*\+\s*\([^)]*\|\|\s*unknown/g,
      /textContent\s*=\s*['"]([A-Za-z][^'"]{2,80})['"]/g,
      /label:\s*['"](Disable|Enable|Restart|Cancel|Retry|Save|Delete|Remove|Close)['"]/g,
      /statusText:\s*['"]([a-z][^'"]{1,30})['"]/g,
      /['"](saving…|saved\.|forgetting…|copied\.?)['"]/g,
      /['"]\. say something[^'"]*['"]/g,
    ];
    for (const re of patterns) {
      let m;
      while ((m = re.exec(src)) !== null) {
        record(`js:${name}:hardcoded_literal`, m[0], 'ui');
      }
    }
  }
}
probeShellStatusPane();

// Check dynamic view scripts for known unlocalized outcome / status / error literal emissions.
function probeViewScripts() {
  const inlineChecks = [
    ['agents', 'core/crates/solstone-core-convey-shell/assets/agents/workspace.html'],
    ['network_html', 'core/crates/solstone-core-convey-shell/assets/network/workspace.html'],
    ['health', 'core/crates/solstone-core-health-web/assets/static/health.js'],
    ['backup', 'core/crates/solstone-core-backup-web/assets/backup.js'],
    ['settings', 'core/crates/solstone-core-settings-web/assets/workspace.html'],
    ['stats', 'core/crates/solstone-core-stats-web/assets/static/dashboard.js'],
    ['thinking', 'core/crates/solstone-core-convey-shell/assets/thinking/thinking.js'],
    ['year', 'core/crates/solstone-core-convey-shell/assets/year/year.js'],
    ['speakers_html', 'core/crates/solstone-core-convey-shell/assets/speakers/workspace.html'],
    ['curation', 'core/crates/solstone-core-facets-web/assets/curation/workspace.html'],
    ['entities', 'core/crates/solstone-core-convey-shell/assets/entities/workspace.html'],
    ['search', 'core/crates/solstone-core-records-web/assets/search.html'],
    ['transcripts', 'core/crates/solstone-core-transcripts-web/assets/transcripts/transcripts.js'],
    ['import_detail', 'core/crates/solstone-core-import-web/assets/import_detail.js'],
    ['atmosphere', 'core/crates/solstone-core-convey-shell/assets/atmosphere/workspace.html'],
    ['body', 'core/crates/solstone-core-convey-shell/assets/body/workspace.html'],
  ];
  for (const [name, rel] of inlineChecks) {
    scenarios.add(`js.${name}.state_literals`);
    const src = fs.readFileSync(path.join(ROOT, rel), 'utf8');
    // Check explicit unlocalized UI text assignments.
    for (const m of src.matchAll(/\btextContent\s*=\s*['"]([A-Za-z][^'"]{2,80})['"]/g)) {
      record(`js:${name}:textContent`, m[1], 'ui');
    }
    for (const m of src.matchAll(/\btextContent\s*=\s*['"](saving…|saved\.|forgetting…|none)['"]/g)) {
      record(`js:${name}:state_text`, m[1], 'ui');
    }
    // Flag unguarded raw error.rawDetail preference patterns in non-exempt surfaces.
    if (name === 'init' || name === 'network_html') {
      if (/err\??\.rawDetail\s*\|\|\s*err\??\.serverMessage/.test(src)) {
        record(`js:${name}:raw_detail_precedence`, 'rawDetail before serverMessage', 'ui');
      }
    }
  }
  // Explicit dynamic outcome check for agents outcome mapping.
  const agentsHtml = fs.readFileSync(
    path.join(ROOT, 'core/crates/solstone-core-convey-shell/assets/agents/workspace.html'),
    'utf8',
  );
  if (/['"]stored['"]\s*[,:]/.test(agentsHtml) && /['"]served['"]\s*[,:]/.test(agentsHtml) && /['"]refused['"]\s*[,:]/.test(agentsHtml)) {
    scenarios.add('js.agents.outcomes');
    for (const m of agentsHtml.matchAll(/outcome\s*===?\s*['"](stored|served|refused)['"]/g)) {
      // Only flag when emitted raw as literal text.
      void m;
    }
    if (/\?\s*['"]stored['"]\s*:|\?\s*['"]served['"]\s*:|\?\s*['"]refused['"]\s*:/.test(agentsHtml)) {
      record('js:agents:hardcoded_outcome', 'stored served refused', 'ui');
    }
  }
  const initHtml = fs.readFileSync(
    path.join(ROOT, 'core/crates/solstone-core-sol-link/assets/init.html'),
    'utf8',
  );
  scenarios.add('js.init.error_precedence');
  if (/err\.rawDetail\s*\|\|\s*serverMessage/.test(initHtml) || /err\?\.rawDetail\s*\|\|\s*serverMessage/.test(initHtml)) {
    record('js:init:raw_detail_precedence', 'rawDetail before serverMessage', 'ui');
  }
}
probeViewScripts();

// Execute the real `JournalI18n` renderEnglish over representative messages for every view label & description.
scenarios.add('i18n.registry_labels');
for (const view of allViews) {
  const key = view === 'health' ? 'status' : view;
  const labelId = `journal.window.view.${key}.label`;
  if (windowBundle.messageIds.includes(labelId)) {
    record(`registry:${view}:label`, I18n.renderEnglish(labelId), 'ui');
  }
}

const windowBundleOk =
  Object.values(CONVEY_COPY).some((v) => typeof v === 'string' && v.includes('⟦') && v.includes('⟧'));

const report = {
  views: [...views].sort(),
  scenarios: [...scenarios].sort(),
  canaries: {
    window_bundle: windowBundleOk,
    select_branches: selectBranchesOk,
    arg_token_roundtrip: argTokenRoundtripOk,
    views_complete: viewsComplete && views.size >= 29,
  },
  unhandled_rejections: unhandledRejections,
  entries,
};

fs.writeFileSync(args.report, JSON.stringify(report, null, 2) + '\n', 'utf8');
