// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { webcrypto } = require('node:crypto');
const { journalContext, markupNode } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');
// A finished import's stage label, as the catalog words it.
const IMPORT_SAVED = journalContext({}).JournalI18n.render('journal.window.import.import.view.recordings.saved');

const getRandomValues = webcrypto.getRandomValues.bind(webcrypto);

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');

function scriptFromWorkspace() {
  const source = fs.readFileSync(path.join(crateDir, 'assets/workspace.html'), 'utf8');
  const scripts = [...source.matchAll(/<script>([\s\S]*?)<\/script>/g)];
  const workspaceScript = scripts.find(([, script]) => script.includes('function setupQuickImportForm('));
  assert.ok(workspaceScript, 'workspace submission script exists');
  return workspaceScript[1];
}

// What import's mount gives the functions these cases pull out of it, over
// the case's own stand-ins: its `ctx` (history entries, timers, listeners,
// the live stream, reads), its write guard and its draft ids. `ctx.history`
// writes an entry as the router does, firing no hashchange; the entries it
// wrote are in `__entries`. The draft ids read and write the case's
// `window._…` fields, where the cases look for them.
const MOUNT_SCOPE = `
var __entries = globalThis.__entries || [];
function __writeEntry(url) {
  __entries.push(String(url));
  const loc = window.location;
  if (!loc) return;
  const hash = new __HostURL(String(url), 'http://journal.test/app/import/').hash;
  if (typeof loc.quiet === 'function') loc.quiet(hash);
  else loc.hash = hash;
}
var ctx = globalThis.ctx || {
  get disposed() { return !!globalThis.__disposed; },
  signal: undefined,
  history: { push: __writeEntry, replace: __writeEntry },
  setTimeout: (fn, ms, ...args) => setTimeout(fn, ms, ...args),
  clearTimeout: id => clearTimeout(id),
  on(target, type, fn, options) {
    target?.addEventListener?.(type, fn, options);
    return () => target?.removeEventListener?.(type, fn, options);
  },
  listen: (...args) => window.appEvents.listen(...args),
  onConnectionState: fn => (window.appEvents?.onConnectionState ? window.appEvents.onConnectionState(fn) : () => {}),
  read: (url, options) => window.apiJson(url, options),
  fetch: (url, init) => fetch(url, init),
  ready() {},
  onDispose() {},
};
var importSegment = globalThis.importSegment ?? null;
var returnOwed = false;
globalThis.importListHooks = globalThis.importListHooks ?? null;
var importDetailHooks = globalThis.importDetailHooks ?? null;
var importOwns = globalThis.importOwns || (() => true);
var importWrite = globalThis.importWrite || ((url, init) => fetch(url, init));
var saveIdsSent = new Set();
var ANOTHER_JOURNAL = 'another_journal';
// A change as the write helper would settle it, over this file's own fetch:
// one send, then the caller's own read. import_contract_dom.js runs the real one.
var importChange = globalThis.importChange || (async (subject, url, init, { refused = [], check, shown = Boolean }) => {
  let error = {};
  try {
    const response = await importWrite(url, init);
    // Not every refusal says why, or in JSON.
    const payload = await response.json().catch((failure) => { if (response.ok) throw failure; return null; });
    if (response.ok) return { state: 'saved', value: payload };
    error = { status: response.status, reasonCode: payload?.reason_code ?? null, payload };
    const listed = typeof refused === 'function' ? refused(error) : refused.some(entry => entry === error.status || entry === error.reasonCode);
    if (listed) return { state: 'refused', error };
  } catch (failure) { error = failure; }
  try {
    if (check && shown(await check()) === true) return { state: 'saved' };
  } catch (_) { /* Nothing to show for it. */ }
  return { state: 'unconfirmed', error };
});
var importMove = globalThis.importMove || (href => { window.location.href = href; });
// What the owner left behind is import_contract_dom.js's to check.
var shownPart = null;
var gridTop = null;
var givenUp = null;
var showGridAgain = () => {};
var fillDraft = () => {};
var draftHere = () => null;
var goesWith = () => null;
var DRAFT_FIELDS = [];
var draftIsIn = () => {};
var workLetGo = false;
var importDraft = globalThis.importDraft || {
  get quickClientItemId() { return window._quickClientItemId ?? null; },
  set quickClientItemId(value) { window._quickClientItemId = value; },
  get quickSaved() { return window._quickSaved ?? null; },
  set quickSaved(value) { window._quickSaved = value; },
  get guidedClientItemId() { return window._guidedClientItemId ?? null; },
  set guidedClientItemId(value) { window._guidedClientItemId = value; },
};
`;

// The mount's draw helpers over this file's plain stand-ins: each writes what
// it's given, as the base's direct writes did. import_contract_dom.js runs the
// real ones over its small document.
const SOL_FOCUS = require(path.resolve(crateDir, '../solstone-core-convey-shell/assets/static/focus.js'));
// The mount's own helpers around a change, as they are in the page.
const CHANGE_HELPERS = ['pinEntered', 'importTrash', 'importIsHere', 'importJson', 'importRefused', 'importUnsaved', 'importFailureText',
  'importOfItem', 'stagedImport', 'importHasStarted', 'importSameSetting', 'saveImportMeta', 'startSavedImport', 'afterImportMeta', 'afterImportStart', 'importStartedLate', 'importStepError',
  'discardStagedImport', 'ownJournal', 'strangeJournal', 'bodyFor', 'neverNamed', 'saysOfTheFile', 'findSave', 'saveTurnedAway', 'savedReply', 'savedUpload', 'answerBodyFacet', 'isTerminalState'];
const UNSETTLED = {
  unsettledText: (state) => (state === 'unconfirmed' || state === 'not_sent' ? `unsettled: ${state}` : ''),
  settled() {},
};
const DRAW_STAND_INS = {
  importListLanding: null,
  currentGuideSource: null,
  // Focus is the contract harness's to check; these cases leave it alone.
  importListRows: () => [],
  importHeld: () => null,
  importLand: () => false,
  landShownPart: () => {},
  drawMarkup: (el, html) => { if (!el) return false; el.innerHTML = String(html ?? ''); return true; },
  writeText: (el, text) => { if (el) el.textContent = String(text ?? ''); },
  writeAttr: (el, name, value) => {
    if (!el) return;
    const off = value === null || value === undefined || value === false;
    if (typeof el.setAttribute === 'function') { if (off) el.removeAttribute?.(name); else el.setAttribute(name, value === true ? '' : String(value)); return; }
    if (name.startsWith('data-') && el.dataset) el.dataset[name.slice(5).replace(/-([a-z])/g, (_, c) => c.toUpperCase())] = off ? undefined : String(value);
  },
  writeHidden: (el, hidden) => { if (el) el.hidden = !!hidden; },
  writeDisabled: (el, disabled) => { if (el) el.disabled = !!disabled; },
  writeClass: (el, name, on) => { const list = el?.classList; if (!list) return; if (on) list.add?.(name); else list.remove?.(name); },
};

// The addresses the view reads, as the page builds them.
function importAddresses() {
  const source = fs.readFileSync(path.join(crateDir, 'assets/workspace.html'), 'utf8');
  return ['IMPORT_PAGE_SIZE', 'IMPORT_SOURCES_URL', 'importDetailUrl', 'importListUrl'].map((name) => {
    const line = new RegExp(`^  const (${name} = .*;)$`, 'm').exec(source);
    assert.ok(line, `${name} is defined in workspace code`);
    return `var ${line[1]}`;
  }).join('\n');
}

function makeContext(globals) {
  const context = journalContext({ ...DRAW_STAND_INS, reportImportReady() {}, importEvents: {}, guidedFolderBusy: false, document: { getElementById: () => null, addEventListener: () => {} }, showError: message => { throw new Error(message); }, setTimeout: () => 0, clearTimeout: () => {}, ...globals });
  context.__HostURL = URL;
  vm.runInContext(MOUNT_SCOPE, context);
  vm.runInContext(importAddresses(), context);
  const source = scriptFromWorkspace();
  vm.runInContext(`
    let resumableUploadConfig = null;
    const importPreviews = { guided: null, quick: null };
    const previewRevisions = { guided: 0, quick: 0 };
    const importInFlight = { guided: false, quick: false };
    let thinkingProgressTimer = null;
    let guideRequest = 0;
    var detailLastData = null;
  `, context);
  // Keep the shell's focus and catalog runtimes on each case's window.
  let caseWindow = context.window;
  const copy = caseWindow.JournalI18n;
  context.__journalCopy = copy;
  const withShell = value => {
    if (value && typeof value === 'object') {
      value.SolFocus ??= SOL_FOCUS;
      value.JournalI18n ??= copy;
      value.SolWrites ??= UNSETTLED;
      // import_contract_dom.js runs the real one, and its locks.
      value.solDashboardLock ??= { journalName: 'one' };
      value.solContinuity = { visit: () => () => true, thisJournal: () => Object.assign(async () => 'same', { journal: 'one' }), ...value.solContinuity };
      value.readOutcome ??= () => 'failed';
      value.apiJson ??= async (url, options) => {
        const response = await context.fetch(url, options);
        if (!response.ok) throw new Error('unavailable');
        return response.json();
      };
    }
    return value;
  };
  withShell(caseWindow);
  Object.defineProperty(context, 'window', { configurable: true, enumerable: true, get: () => caseWindow, set: (value) => { caseWindow = withShell(value); } });
  for (const name of ['quantityArgs', 'historyLoadMoreLabel', 'guideStepLabel', 'formattedEntryCount',
    'normalizeStageKey', 'capitalizeStage', 'isGenericOutcomeError', 'stageOutcomeSummaryKey',
    'stageOutcomeNextKey', 'formatImportOutcomeDetail',
    'importCopyText', 'createImportDeleteCopy', 'importHost', 'enableHandoff', 'handoffText',
    'setImportButton', 'invalidateImportPreview', 'restoreImportButton',
    'saveBrowserForm', ...CHANGE_HELPERS, 'prepareImportPreview', 'renderThinkingProgress', 'scheduleThinkingProgress']) {
    vm.runInContext(functionSource(source, name), context);
  }
  // A source's name on the page: its card's word, else the page's own table.
  vm.runInContext(`const IMPORT_SOURCE_NAMES = ${balancedBlock(source, source.indexOf('const IMPORT_SOURCE_NAMES'))};`, context);
  for (const name of ['pageSourceName', 'eventSourceName']) {
    vm.runInContext(functionSource(source, name), context);
  }
  return context;
}

// The import content pane (renderContentItems and neighbors) lives in workspace.html's
// second <script> block, not the submission-form one scriptFromWorkspace() returns.
function contentPaneScriptFromWorkspace() {
  const source = fs.readFileSync(path.join(crateDir, 'assets/workspace.html'), 'utf8');
  const scripts = [...source.matchAll(/<script>([\s\S]*?)<\/script>/g)];
  const contentScript = scripts.find(([, script]) => script.includes('function renderContentItems('));
  assert.ok(contentScript, 'import content pane script exists');
  return contentScript[1];
}

function balancedBlock(source, start) {
  const open = source.indexOf('{', start);
  assert.ok(open >= 0, 'block opening brace exists');
  let depth = 0;
  for (let index = open; index < source.length; index += 1) {
    if (source[index] === '{') depth += 1;
    if (source[index] === '}' && --depth === 0) return source.slice(open, index + 1);
  }
  throw new Error('unterminated block');
}

function functionSource(source, name) {
  const match = new RegExp(`(?:async\\s+)?function\\s+${name}\\(`).exec(source);
  const start = match ? match.index : -1;
  assert.ok(start >= 0, `${name} is defined in workspace code`);
  const parenClose = source.indexOf(')', start);
  const openBrace = source.indexOf('{', parenClose);
  return source.slice(start, openBrace) + balancedBlock(source, parenClose);
}

function arrowBody(source, marker) {
  const start = source.indexOf(marker);
  assert.ok(start >= 0, `${marker} is defined in workspace code`);
  return balancedBlock(source, start);
}

function detailSource() {
  return fs.readFileSync(path.join(crateDir, 'assets/import_detail.js'), 'utf8');
}

// import_detail.js is an IIFE that hangs its renderer off window, so the whole
// shipped file runs and the tests call the real thing. The drawer chrome is the
// shell's; the body it is handed is what this crate renders.
function loadImportDetailModule(locale) {
  const context = makeContext({
    console,
    document: {
      ...(locale ? { documentElement: { lang: locale } } : {}),
      getElementById: () => null,
      addEventListener: () => {},
    },
  });
  context.window = {
    JournalFormat: {
      day: (value) => String(value), timestamp: (value) => `at ${new Date(value).toISOString()}`,
      eraseArgs: (value) => [['when', 'date'], ['erase_day', String(value)]],
    },
    JournalClock: { now: () => new Date(0), parts: () => ({ year: 2026 }) },
    Drawer: {
      render: (options) => `<div class="drawer" data-open="${Boolean(options.open)}">${options.bodyHtml}</div>`,
    },
  };
  vm.runInContext(detailSource(), context);
  assert.ok(context.window.ImportDetail, 'import_detail.js publishes its renderer on window');
  return context.window.ImportDetail;
}

// workspace.html's escapeHtml is a one-line delegate to AppServices.escapeHtml,
// which ships in the convey shell. import_detail.js carries this crate's own
// copy of that function -- the same five characters, the same entities -- so
// the harness renders through a real escaper instead of an identity stub. Every
// context that renders a server- or URL-derived string installs it, and
// assertEscaperIsReal below fails loudly if that copy ever stops escaping.
function realEscapeHtmlSource() {
  return functionSource(detailSource(), 'escapeHtml');
}

// Installs the real escapeHtml as a context global (and as
// window.AppServices.escapeHtml when the context already has a window). It has
// to run before any `const escapeHtml = ...` line would: a function declaration
// cannot follow a lexical binding of the same name in the same global.
function installRealEscapeHtml(context) {
  vm.runInContext(
    `${realEscapeHtmlSource()}\n`
    + "if (typeof window === 'object' && window) {\n"
    + '  window.AppServices = Object.assign({}, window.AppServices, { escapeHtml });\n'
    + '}\n',
    context
  );
}

const ESCAPE_PAYLOAD = 'x"y\'z<b>&';
const ESCAPED_PAYLOAD = 'x&quot;y&#39;z&lt;b&gt;&amp;';

function assertEscaperIsReal(context) {
  assert.strictEqual(
    vm.runInContext(`escapeHtml(${JSON.stringify(ESCAPE_PAYLOAD)})`, context),
    ESCAPED_PAYLOAD,
    'the harness renders through a real escapeHtml, not an identity stub'
  );
}

// What a browser actually stores in the fragment: a space, a double quote,
// angle brackets and a backtick come back percent-encoded, and so does anything
// outside ASCII. A value handed to the setter is therefore not always the value
// read back, which is what lets a "nothing changed" assignment look like a
// change to the caller that wrote it.
const FRAGMENT_ESCAPES = { ' ': '%20', '"': '%22', '<': '%3C', '>': '%3E', '`': '%60' };

function normalizeFragment(value) {
  return String(value)
    .replace(/[ "<>`]/g, (char) => FRAGMENT_ESCAPES[char])
    .replace(/[^\x00-\x7F]/g, (char) => encodeURIComponent(char));
}

// A browser normalizes what the hash setter is handed and delivers hashchange
// as a queued task -- never inside the assignment. Both halves matter: a dedup
// flag cleared on the line after the assignment is already clear when the
// handler runs, and an assignment that does not change the fragment fires
// nothing at all.
class QueuedHashLocation {
  constructor(initial = '') {
    this._hash = initial;
    this._tasks = [];
    this.onhashchange = null;
  }

  get hash() {
    return this._hash;
  }

  get pathname() {
    return '/app/import/';
  }

  get search() {
    return '';
  }

  get href() {
    return `http://journal.test/app/import/${this._hash}`;
  }

  // An entry written through the router's history: the address changes and
  // no hashchange fires.
  quiet(hash) {
    this._hash = normalizeFragment(hash || '');
  }

  set hash(value) {
    const raw = value === null || value === undefined ? '' : String(value);
    const next = normalizeFragment(!raw ? '' : (raw.startsWith('#') ? raw : `#${raw}`));
    if (next === this._hash) {
      return;
    }
    this._hash = next;
    this._tasks.push(new Promise((resolve, reject) => {
      setImmediate(() => {
        Promise.resolve(typeof this.onhashchange === 'function' ? this.onhashchange() : undefined)
          .then(resolve, reject);
      });
    }));
  }

  async settle() {
    while (this._tasks.length) {
      await Promise.all(this._tasks.splice(0, this._tasks.length));
    }
  }
}

// Delivers every queued hashchange and lets the work it starts finish.
async function drain(location) {
  await location.settle();
  for (let turn = 0; turn < 4; turn += 1) {
    await new Promise((resolve) => setImmediate(resolve));
    await location.settle();
  }
}

// Enough of CSS.escape for an attribute-selector value: everything that is not
// a plain identifier character is backslash-escaped, which is what the real one
// does with the quote this test turns on.
const cssEscape = (value) => String(value).replace(/[^a-zA-Z0-9_-]/g, (char) => `\\${char}`);

const ATTRIBUTE_SELECTOR = /^[a-zA-Z]*\[[a-zA-Z-]+="((?:[^"\\]|\\.)*)"\]$/;

// A browser throws a DOMException on a selector whose attribute string is not
// terminated -- an unescaped " closes it early and leaves junk behind. The
// harness's plain `() => null` stub swallowed exactly that, so dropping
// CSS.escape looked harmless.
function selectorLookup(rowsByValue) {
  return (selector) => {
    const match = ATTRIBUTE_SELECTOR.exec(selector);
    if (!match) {
      const error = new Error(`Failed to execute 'querySelector' on 'Document': '${selector}' is not a valid selector.`);
      error.name = 'SyntaxError';
      throw error;
    }
    const value = match[1].replace(/\\(.)/g, '$1');
    return rowsByValue[value] || null;
  };
}

// The same validation in front of a lookup that answers by selector shape
// rather than by attribute value: any attribute selector still has to parse.
function strictSelector(handler) {
  return (selector) => {
    if (selector.includes('[') && !ATTRIBUTE_SELECTOR.test(selector)) {
      const error = new Error(`Failed to execute 'querySelector': '${selector}' is not a valid selector.`);
      error.name = 'SyntaxError';
      throw error;
    }
    return handler(selector);
  };
}

class Element {
  constructor(value = '') {
    this.value = value;
    this.textContent = '';
    this.innerHTML = '';
    this.disabled = false;
    this.style = {};
    this.listeners = {};
    this.classList = { add() {}, remove() {} };
    this.focused = false;
    this.attrs = {};
  }

  setAttribute(key, value) { this.attrs[key] = String(value); }
  getAttribute(key) { return key in this.attrs ? this.attrs[key] : null; }
  hasAttribute(key) { return key in this.attrs; }
  removeAttribute(key) { delete this.attrs[key]; }

  focus() {
    if (this.disabled) return;
    this.focused = true;
  }

  addEventListener(type, listener) {
    (this.listeners[type] ||= []).push(listener);
  }
}

// A control that can't be pressed right now: turned off (unavailable), or
// busy or held while a write is out (aria-disabled).
function shut(el) {
  return el.disabled === true || (typeof el.getAttribute === 'function' && el.getAttribute('aria-disabled') === 'true');
}

class CapturedFormData {
  get(key) { return this.entries.find(([name]) => name === key)?.[1] ?? null; }

  constructor() {
    this.entries = [];
  }

  append(key, value) {
    this.entries.push([key, value]);
  }

  [Symbol.iterator]() {
    return this.entries[Symbol.iterator]();
  }
}

// An element that tells its document it has focus, and that can be detached the
// way a re-render detaches it: a browser takes focus off a node it removes.
class FocusableElement extends Element {
  constructor(id, ownerDocument, attributes = {}) {
    super('');
    this.id = id;
    this.ownerDocument = ownerDocument;
    this.attributes = attributes;
    this.attached = true;
  }

  getAttribute(name) {
    return Object.prototype.hasOwnProperty.call(this.attributes, name) ? this.attributes[name] : null;
  }

  focus() {
    super.focus();
    if (this.ownerDocument && this.attached) {
      this.ownerDocument.activeElement = this;
    }
  }

  detach() {
    this.attached = false;
    if (this.ownerDocument && this.ownerDocument.activeElement === this) {
      this.ownerDocument.activeElement = null;
    }
  }
}

function makeHarness(ids) {
  const elements = Object.fromEntries(Object.entries(ids).map(([id, value]) => [id, new Element(value)]));
  const requests = [];
  const navigations = [];
  const pending = [];
  const document = {
    getElementById(id) { return elements[id] || null; },
  };
  const fetch = async (url, options) => {
    requests.push({ url, options });
    return { ok: true, async json() { return url.endsWith('/preview') ? { preview_token: 'preview-1', size: { recordings: 2, days: 1, skipped: 0 } } : {}; } };
  };
  const window = { createViewReady: () => () => {},
    _quickClientItemId: null,
    _quickSaved: null,
    _guidedClientItemId: null,
    showError() {},
  };
  window.window = window;
  const context = makeContext({
    window,
    document,
    FormData: CapturedFormData,
    crypto: { randomUUID: () => 'test-client-item', getRandomValues },
    fetch,
    Error,
    console,
    navigations,
    pending,
  });
  vm.runInContext([
    "const settingInput = document.getElementById('settingInput');",
    "const startBtn = document.getElementById('startBtn');",
    'let currentFile = null;',
    'let currentGuidedSaved = null;',
    'var currentGuidedFile = null;',
    'let importEvents = {};',
    'const isTerminalDuplicate = () => false;',
    'const trackPendingImport = id => pending.push(id);',
    'const loadImports = () => { if (Array.isArray(window.__listReads)) window.__listReads.push(1); };',
    'const navigateTo = view => navigations.push(view);',
    'const closeDetectModal = () => {};',
    'const showDetect = () => { if (Array.isArray(window.__detected)) window.__detected.push(1); };',
  ].join('\n'), context);
  return { context, elements, requests, navigations, pending };
}

function formObject(formData) {
  return Object.fromEntries(formData.entries);
}

function assertFacetAbsentAndSettingPreserved(request, setting) {
  const payload = request.options.body instanceof CapturedFormData
    ? formObject(request.options.body)
    : JSON.parse(request.options.body);
  assert.strictEqual(payload.setting, setting, 'setting survives submission');
  assert.ok(!Object.prototype.hasOwnProperty.call(payload, 'facet'), 'submission omits facet');
}

const workspace = scriptFromWorkspace();
const contentPaneScript = contentPaneScriptFromWorkspace();
let cases = 0;

async function runQuickSubmit() {
  const harness = makeHarness({
    dropArea: '',
    fileInput: '',
    fileLabel: '',
    pasteText: 'quick text',
    importForm: '',
    quickSettingInput: 'quick setting',
    validateBtn: '',
  });
  vm.runInContext(functionSource(workspace, 'setupQuickImportForm'), harness.context);
  vm.runInContext('setupQuickImportForm()', harness.context);
  await harness.elements.importForm.onsubmit({ preventDefault() {} });
  assert.strictEqual(harness.requests.length, 1, 'quick submit posts once');
  assert.strictEqual(harness.requests[0].url, '/app/import/api/save');
  assertFacetAbsentAndSettingPreserved(harness.requests[0], 'quick setting');
  cases += 1;
}

async function runRefusedFileRetry() {
  const { createHash } = require('node:crypto');
  for (const kind of ['quick', 'guided']) {
    for (const reselect of [false, true]) {
      const content = Buffer.alloc(65537, 65);
      content[65536] = 66;
      const file = new File([content], 'notes.txt', {lastModified: 1000});
      const digest = createHash('sha256').update(content).digest('hex');
      const id = 'selected-item';
      const form = new CapturedFormData();
      form.append('file', file);
      form.append('client_item_id', id);
      form.append('setting', 'project notes');
      if (kind === 'guided') form.append('source_hint', 'evernote');
      const requests = [];
      const payload = [];
      let interruptCreate = reselect;
      const legacyKey = 'test:notes.txt:65537:1000:' + createHash('sha256').update(content.subarray(0, 65536)).digest('hex');
      const storage = new Map([
        [legacyKey, JSON.stringify({clientItemId: 'other-item', uploadId: 'other-upload', nextOffset: 65537})],
        ['index', JSON.stringify({'other-item': {fingerprintKey: legacyKey, uploadId: 'other-upload'}})],
      ]);
      const context = makeContext({
        AbortController, Uint8Array, form, kind, FormData: CapturedFormData,
        window: {crypto: require('node:crypto').webcrypto, localStorage: {
          getItem: key => storage.get(key) ?? null,
          setItem: (key, value) => storage.set(key, value),
          removeItem: key => storage.delete(key),
        }},
        renderTransferStrip() {}, renderHandoffTray() {},
        async fetch(url, init) {
          requests.push([init.method, url]);
          if (url.endsWith('/save')) return new Response('too large', {status: 413});
          if (url.endsWith('/uploads')) {
            const data = JSON.parse(init.body);
            assert.strictEqual(data.client_item_id, id);
            assert.strictEqual(data.sha256, digest);
            assert.strictEqual(data.source_hint, kind === 'guided' ? 'evernote' : undefined);
            assert.strictEqual(data.setting, 'project notes');
            if (interruptCreate) {
              interruptCreate = false;
              vm.runInContext('invalidateImportPreview(kind)', context);
              if (kind === 'guided') throw new TypeError('connection lost after create');
            }
            return Response.json({upload_id: 'current', next_offset: 0, chunk_bytes: 65536}, {status: 201});
          }
          if (init.method === 'GET') return Response.json({next_offset: 0});
          if (init.method === 'PUT') {
            payload.push(Buffer.from(init.body));
            return Response.json({next_offset: Buffer.concat(payload).length});
          }
          assert.ok(url.endsWith('/current/commit'));
          assert.strictEqual(JSON.parse(init.body).sha256, digest);
          return Response.json({status: 'staged'});
        },
      });
      vm.runInContext(workspace.slice(workspace.indexOf('const SHA256_K ='), workspace.indexOf('async function sha256HexForChunk')), context);
      for (const name of ['uploadBrowserFileResumable', 'advanceHasherOverFileRange', 'reconcileHasherToOffset',
        'sha256HexForChunk', 'readLocalResumeIndex', 'writeLocalResumeIndex', 'saveLocalResumeState',
        'clearLocalResumeByClientItem', 'readLocalResumeState', 'markLocalResumePaused']) {
        vm.runInContext(functionSource(workspace, name), context);
      }
      vm.runInContext(`
        const RESUMABLE_STORAGE_PREFIX = 'test:', RESUMABLE_ITEM_INDEX_KEY = 'index';
        const transferStripItems = new Map(), localBrowserUploads = new Map(), pageJournal = { name: null, gone: false };
        let pendingFileUploads = 0;
        resumableUploadConfig = {thresholdBytes: 131072, chunkBytes: 65536, maxFileBytes: 262144};
      `, context);
      const result = vm.runInContext('saveBrowserForm(form, kind, window.solContinuity.visit(), window.solContinuity.thisJournal())', context);
      if (reselect) {
        await assert.rejects(result, error => error.cancelled && error.superseded);
        assert.deepStrictEqual(requests.map(([method]) => method), ['POST', 'POST']);
        assert.strictEqual(JSON.parse(storage.get('index'))[id].activeTabBeatAt, 0);
        // A freshly opened form has a new ID and an empty optional context.
        form.entries = form.entries.filter(([key]) => key !== 'setting' && key !== 'client_item_id');
        form.append('client_item_id', 'fresh-selection');
        vm.runInContext("localBrowserUploads.clear(); transferStripItems.clear(); importDraft[kind + 'ClientItemId'] = 'fresh-selection';", context);
        const recovered = await vm.runInContext('saveBrowserForm(form, kind, window.solContinuity.visit(), window.solContinuity.thisJournal())', context);
        assert.strictEqual(recovered.data.status, 'staged');
        assert.strictEqual(requests.filter(([, path]) => path.endsWith('/save')).length, 1);
        assert.strictEqual(requests.filter(([, path]) => path.endsWith('/commit')).length, 1);
        assert.deepStrictEqual(Buffer.concat(payload), content);
        assert.deepStrictEqual(Object.keys(JSON.parse(storage.get('index'))), ['other-item']);
      } else {
        assert.strictEqual((await result).data.status, 'staged');
        assert.deepStrictEqual(requests.map(([method]) => method), ['POST', 'POST', 'PUT', 'PUT', 'POST']);
        assert.deepStrictEqual(Buffer.concat(payload), content);
      }
      assert.ok(storage.has(legacyKey));
      cases++;
    }
  }
}

// With no answer that said whose journal it is there is no name, and nothing goes.
async function runNoNameSendsNothing() {
  const context = makeContext({ FormData: CapturedFormData, window: {} });
  for (const body of [JSON.stringify({ path: '/a' }), new CapturedFormData()]) {
    assert.throws(() => context.bodyFor(async () => 'unread', body), /no journal/);
    cases += 1;
  }
}

// One more ZIP of a split export always goes up as an upload that names the
// import it is for. Saved in one request, it would become an import of its own.
async function runAddZipToWaitingImport() {
  const importId = '20261029_120000';
  const refusal = { error: 'nothing in it matches', reason_code: 'add_none_wanted' };
  for (const [at, reply] of [
    ['commit', () => Response.json({ timestamp: '20261029_120500' })],
    ['commit', () => Response.json(refusal, { status: 409 })],
    ['create', () => Response.json(refusal, { status: 409 })],
    ['create', () => new Response('not found', { status: 404 })],
  ]) {
    const file = new File([Buffer.from('zip')], 'two.zip', { lastModified: 1000 });
    const requests = [];
    const progress = [];
    const storage = new Map();
    const context = makeContext({
      AbortController, Uint8Array, file, importId, onProgress: line => progress.push(line),
      crypto: { randomUUID: () => 'added-item' },
      window: { crypto: require('node:crypto').webcrypto, localStorage: {
        getItem: key => storage.get(key) ?? null,
        setItem: (key, value) => storage.set(key, value),
        removeItem: key => storage.delete(key),
      } },
      renderTransferStrip() {}, renderHandoffTray() {},
      async fetch(url, init) {
        requests.push([init.method, url]);
        if (url.endsWith('/uploads')) {
          const data = JSON.parse(init.body);
          assert.deepStrictEqual([data.adds_to, data.source_hint], [importId, 'facebook']);
          return at === 'create' ? reply()
            : Response.json({ upload_id: 'current', next_offset: 0, chunk_bytes: 65536 }, { status: 201 });
        }
        if (init.method === 'PUT') return Response.json({ next_offset: 3 });
        assert.ok(url.endsWith('/current/commit'), url);
        return reply();
      },
    });
    vm.runInContext(workspace.slice(workspace.indexOf('const SHA256_K ='), workspace.indexOf('async function sha256HexForChunk')), context);
    for (const name of ['addedItem', 'addZipToWaitingImport', 'refusedToAdd', 'resumableUploadError', 'importErrorMessage',
      'transferCopy', 'formatHandoffSize', 'formatTransferSize', 'ownJournal', 'strangeJournal', 'bodyFor', 'neverNamed', 'saysOfTheFile', 'findSave', 'saveTurnedAway', 'uploadBrowserFileResumable', 'advanceHasherOverFileRange',
      'reconcileHasherToOffset', 'sha256HexForChunk', 'readLocalResumeIndex', 'writeLocalResumeIndex',
      'saveLocalResumeState', 'clearLocalResumeByClientItem', 'readLocalResumeState', 'markLocalResumePaused']) {
      vm.runInContext(functionSource(workspace, name), context);
    }
    vm.runInContext(`
      const RESUMABLE_STORAGE_PREFIX = 'test:', RESUMABLE_ITEM_INDEX_KEY = 'index';
      const transferStripItems = new Map(), localBrowserUploads = new Map(), pageJournal = { name: null, gone: false }, addedItems = new Map(), addedIds = new Set();
      let pendingFileUploads = 0;
      resumableUploadConfig = {thresholdBytes: 131072, chunkBytes: 65536, maxFileBytes: 262144};
    `, context);
    const added = vm.runInContext('addZipToWaitingImport(file, importId, onProgress)', context);
    const answer = reply();
    if (answer.ok) {
      assert.strictEqual(await added, '20261029_120500');
      assert.match(progress[0], /two\.zip/);
      assert.strictEqual(progress.at(-1), '', 'after the upload the journal is adding the pictures');
    } else {
      await assert.rejects(added, answer.status === 409 ? /nothing in it matches/ : /Failed to save import/);
      assert.strictEqual(vm.runInContext('transferStripItems.size', context), 0, 'nothing is left to resume');
    }
    assert.deepStrictEqual(Object.keys(JSON.parse(storage.get('index') || '{}')), []);
    assert.ok(!requests.some(([, url]) => url.endsWith('/save')));
    cases += 1;
  }
}

// One waiting import, the page's own upload, and a journal that answers as each case says.
function addZipPage(journal) {
  const importId = '20261029_120000';
  const storage = new Map();
  const calls = [];
  let items = 0;
  const page = { importId, next: '20261029_120500', calls, still: true, locks: 0, of: kind => calls.filter(call => call.kind === kind) };
  const context = makeContext({
    AbortController, Uint8Array, importId, onProgress() {},
    crypto: { randomUUID: () => `item-${items += 1}` },
    window: {
      crypto: require('node:crypto').webcrypto,
      setTimeout: (run) => { setImmediate(run); return 1; },
      clearTimeout() {},
      solContinuity: { visit: () => { const at = page.locks; return () => page.still && at === page.locks; } },
      localStorage: {
        getItem: key => storage.get(key) ?? null,
        setItem: (key, value) => storage.set(key, value),
        removeItem: key => storage.delete(key),
      },
    },
    renderTransferStrip() {}, renderHandoffTray() {},
    async fetch(url, init = {}) {
      const body = typeof init.body === 'string' ? JSON.parse(init.body) : null;
      const kind = url.includes('client_item_id=') ? 'look'
        : url.endsWith('/commit') ? 'commit'
          : init.method === 'PUT' ? 'part'
            : url.endsWith('/uploads') ? 'create'
              : url.includes('/uploads/') ? 'resync' : 'detail';
      calls.push({ kind, url, body });
      const given = await journal[kind]?.(page, calls.filter(call => call.kind === kind).length, body);
      if (given) return given;
      if (kind === 'create') return Response.json({ upload_id: `up-${body.client_item_id}`, next_offset: 0, chunk_bytes: 65536 }, { status: 201 });
      if (kind === 'part') return Response.json({ next_offset: Number(new URL(url, 'http://journal.test').searchParams.get('offset')) + init.body.length });
      if (kind === 'resync') return Response.json({ next_offset: context.file.size, chunk_bytes: 65536 });
      if (kind === 'commit') return Response.json({ timestamp: page.next });
      if (kind === 'look') return Response.json({ imports: [] });
      throw new Error(`unexpected ${url}`);
    },
  });
  vm.runInContext(workspace.slice(workspace.indexOf('const SHA256_K ='), workspace.indexOf('async function sha256HexForChunk')), context);
  for (const helper of ['addedItem', 'addZipToWaitingImport', 'refusedToAdd', 'resumableUploadError', 'importErrorMessage', 'sleepAbortable',
    'transferCopy', 'formatHandoffSize', 'formatTransferSize', 'ownJournal', 'strangeJournal', 'bodyFor', 'neverNamed', 'saysOfTheFile', 'findSave', 'saveTurnedAway', 'uploadBrowserFileResumable', 'advanceHasherOverFileRange',
    'reconcileHasherToOffset', 'resyncBrowserUploadStatus', 'sha256HexForChunk', 'readLocalResumeIndex', 'writeLocalResumeIndex',
    'saveLocalResumeState', 'clearLocalResumeByClientItem', 'readLocalResumeState', 'markLocalResumePaused']) {
    vm.runInContext(functionSource(workspace, helper), context);
  }
  vm.runInContext(`
    const RESUMABLE_STORAGE_PREFIX = 'test:', RESUMABLE_ITEM_INDEX_KEY = 'index', RESUMABLE_RETRY_MS = [1, 1, 1, 1];
    const transferStripItems = new Map(), localBrowserUploads = new Map(), pageJournal = { name: null, gone: false }, addedItems = new Map(), addedIds = new Set();
    let pendingFileUploads = 0;
    resumableUploadConfig = {thresholdBytes: 131072, chunkBytes: 65536, maxFileBytes: 262144};
  `, context);
  page.context = context;
  // Each press picks the file anew, as a picker does.
  page.add = (content = 'zip', name = 'two.zip') => {
    context.file = new File([Buffer.from(content)], name, { lastModified: 1000 });
    return vm.runInContext('addZipToWaitingImport(file, importId, onProgress)', context);
  };
  return page;
}

// What the page says of an added ZIP is only what the journal showed. The import that took the
// waiting one's place is found by the upload's own item, and nothing is sent that a look can answer.
async function runAddZipWithoutAnAnswer() {
  const lost = () => { throw new TypeError('Failed to fetch'); };
  const done = page => Response.json({ timestamp: page.next });
  const gone = () => Response.json({ error: 'gone', reason_code: 'upload_not_found' }, { status: 404 });
  const away = status => () => new Response('', { status });
  const torn = () => new Response('{"timest', { status: 200 });
  const refusal = () => Response.json({ error: 'nothing in it matches', reason_code: 'add_none_wanted' }, { status: 409 });
  const reason = () => Response.json({ error: 'the journal is being moved', reason_code: 'journal_busy' }, { status: 503 });
  for (const [name, replies, held, commits, looks, says] of [
    ['every answer lost, and it is in', [lost], true, 4, 1, null],
    ['every answer lost, and it is not there', [lost], false, 4, 1, /unsettled: unconfirmed/],
    ['one answer lost, then done', [lost, done], true, 2, 0, null],
    ['one answer lost, then refused', [lost, refusal], false, 2, 0, /nothing in it matches/],
    ['one answer lost, and then the upload is gone', [lost, gone], false, 2, 1, /unsettled: unconfirmed/],
    ['the journal was away, and then the upload is gone', [away(503), gone], false, 2, 1, /unsettled: unconfirmed/],
    ['away each time, 502', [away(502)], false, 4, 1, /unsettled: unconfirmed/],
    ['away each time, 503', [away(503)], false, 4, 1, /unsettled: unconfirmed/],
    ['away each time, 504, and it is in', [away(504)], true, 4, 1, null],
    ['away each time, with a reason', [reason], false, 4, 1, /the journal is being moved/],
    ['the upload is gone at the first try', [gone], false, 1, 1, /no longer open/],
    ['an answer that broke off, and it is in', [torn], true, 1, 1, null],
    ['an answer that broke off, and it is not there', [torn], false, 1, 1, /unsettled: unconfirmed/],
  ]) {
    const page = addZipPage({
      commit: (p, nth) => replies[Math.min(nth, replies.length) - 1](p),
      look: p => held && Response.json({ imports: [{ timestamp: p.next, client_item_id: 'item-1' }] }),
      detail: p => Response.json({ timestamp: p.next, import_json: { client_item_id: 'item-1', file_path: 'imports/made-up.zip', replaces: p.importId } }),
    });
    if (says) await assert.rejects(page.add(), says, name);
    else assert.strictEqual(await page.add(), page.next, name);
    assert.deepStrictEqual([page.of('commit').length, page.of('look').length], [commits, looks], name);
    cases += 1;
  }

  // A browser's own words for a lost request aren't the owner's.
  const cut = addZipPage({ create: lost });
  await assert.rejects(cut.add(), error => /Failed to save import/.test(error.message) && !/fetch/.test(error.message));

  // The PIN is needed once the file is up: no commit. The same file picked again goes on from there.
  const locked = addZipPage({ part: page => { page.still = false; } });
  await assert.rejects(locked.add(), /unsettled: not_sent/);
  assert.strictEqual(locked.of('commit').length, 0, 'nothing is committed behind the PIN');
  locked.still = true;
  assert.strictEqual(await locked.add(), locked.next);
  assert.deepStrictEqual(['create', 'part', 'resync', 'commit'].map(kind => locked.of(kind).length), [1, 1, 1, 1], 'nothing goes up twice');

  // Nobody knew, and it went through after all: the same file again finds the import it made.
  const late = addZipPage({
    commit: lost,
    resync: gone,
    create: (page, nth, body) => nth === 2 && Response.json({ status: 'already_staged', save_response: { timestamp: page.next, client_item_id: body.client_item_id } }),
  });
  await assert.rejects(late.add(), /unsettled: unconfirmed/);
  assert.strictEqual(await late.add(), late.next);
  assert.deepStrictEqual(late.of('create').map(call => call.body.client_item_id), ['item-1', 'item-1']);
  assert.strictEqual(late.of('part').length, 1, 'nothing goes up twice');

  // Another file is another item, also with the same name, size and date.
  for (const [content, name] of [['zap', 'two.zip'], ['zip', 'three.zip']]) {
    const other = addZipPage({ commit: (page, nth) => (nth <= 4 ? lost() : null) });
    await assert.rejects(other.add(), /unsettled: unconfirmed/);
    assert.strictEqual(await other.add(content, name), other.next);
    assert.deepStrictEqual(other.of('create').map(call => call.body.client_item_id), ['item-1', 'item-2'], name);
    assert.strictEqual(other.of('part').length, 2);
  }

  // The journal has the last part, but its answer was lost, and then every answer to the commit. A
  // file that begins the same and ends otherwise is another item, and the file itself the same one.
  const start = 'a'.repeat(65536);
  for (const [content, ids] of [[`${start}end`, ['item-1', 'item-1']], [`${start}End`, ['item-1', 'item-2']]]) {
    const ended = addZipPage({
      part: (page, nth) => (nth === 2 ? lost() : null),
      commit: (page, nth) => (nth <= 4 ? lost() : null),
      resync: (page, nth) => (nth > 1 ? gone() : null),
    });
    await assert.rejects(ended.add(`${start}end`), /unsettled: unconfirmed/);
    assert.deepStrictEqual([ended.of('part').length, ended.of('commit').length], [2, 4]);
    await ended.add(content);
    assert.deepStrictEqual(ended.of('create').map(call => call.body.client_item_id), ids);
  }

  // A lock between two tries of the commit: one was sent, so nobody knows, and no other goes.
  for (const answer of [lost, away(503), away(504)]) {
    const between = addZipPage({ commit: page => { page.still = false; return answer(); } });
    await assert.rejects(between.add(), /unsettled: unconfirmed/);
    assert.deepStrictEqual([between.of('commit').length, between.of('look').length], [1, 1]);
  }

  // A lock that came and went while the file was compared: that press was before it, so nothing goes.
  // The next one goes on from there.
  const during = addZipPage({ part: page => { page.still = false; } });
  await assert.rejects(during.add(), /unsettled: not_sent/);
  during.still = true;
  const compared = File.prototype.slice;
  File.prototype.slice = function slice(...args) { during.locks += 1; File.prototype.slice = compared; return compared.apply(this, args); };
  try { await assert.rejects(during.add(), /unsettled: not_sent/); } finally { File.prototype.slice = compared; }
  assert.strictEqual(during.of('commit').length, 0, 'nothing is committed for a press before the lock');
  assert.strictEqual(await during.add(), during.next);
  assert.deepStrictEqual([during.of('create').length, during.of('part').length, during.of('commit').length], [1, 1, 1]);

  // Cancelled by the owner is told as that, not as a failure.
  const stopped = addZipPage({ part: page => { vm.runInContext("localBrowserUploads.get('item-1').cancelled = true", page.context); return lost(); } });
  await assert.rejects(stopped.add(), error => error.cancelled === true);

  // The lock comes while the commit is out: it isn't sent again, and nothing is looked for before the PIN.
  let open = null;
  const out = addZipPage({
    commit: page => { page.still = false; page.context.window.solDashboardLock = { pinNeeded: true }; return lost(); },
    look: page => Response.json({ imports: [{ timestamp: page.next, client_item_id: 'item-1' }] }),
    detail: page => Response.json({ timestamp: page.next, import_json: { client_item_id: 'item-1', file_path: 'imports/made-up.zip' } }),
  });
  vm.runInContext('ctx.onReturn = fn => { returnTold = fn; return () => { returnTold = null; }; }; var returnTold = null;', out.context);
  const adding = out.add().then(next => { open = next; });
  // Reading the file takes as many turns as the computer needs.
  for (let turn = 0; turn < 20000 && !out.of('commit').length; turn += 1) await new Promise(setImmediate);
  for (let turn = 0; turn < 50; turn += 1) await new Promise(setImmediate);
  assert.deepStrictEqual([out.of('commit').length, out.of('look').length, open], [1, 0, null], 'behind the PIN');
  out.context.window.solDashboardLock.pinNeeded = false;
  vm.runInContext('returnTold()', out.context);
  await adding;
  assert.deepStrictEqual([out.of('commit').length, out.of('look').length, open], [1, 1, out.next]);
  cases += 13;
}

async function runQuickSaveFailureReadsOnce() {
  const harness = makeHarness({
    dropArea: '',
    fileInput: '',
    fileLabel: '',
    pasteText: 'quick text',
    importForm: '',
    quickSettingInput: '',
    validateBtn: '',
  });
  harness.context.window.__listReads = [];
  harness.context.showError = () => {};
  harness.context.fetch = async (url, options) => {
    harness.requests.push({ url, options });
    throw new Error('socket closed');
  };
  vm.runInContext(functionSource(workspace, 'setupQuickImportForm'), harness.context);
  vm.runInContext('setupQuickImportForm()', harness.context);
  const before = harness.context.window._quickClientItemId;
  await harness.elements.importForm.onsubmit({ preventDefault() {} });
  const saves = harness.requests.filter((request) => request.url === '/app/import/api/save');
  assert.strictEqual(saves.length, 1, 'a lost save is not posted again');
  const savedId = formObject(saves[0].options.body).client_item_id;
  assert.ok(savedId, 'the attempt keeps a client item id');
  assert.strictEqual(harness.context.window._quickClientItemId, savedId);
  assert.notStrictEqual(harness.context.window._quickClientItemId, before);
  assert.strictEqual(harness.context.window.__listReads.length, 1, 'the list is read once before the failure stands');
  cases += 1;
}

async function runGuidedSubmit() {
  const harness = makeHarness({
    guidedStartBtn: '',
    guidedSettingInput: 'guided setting',
  });
  vm.runInContext(functionSource(workspace, 'startGuidedImport'), harness.context);
  vm.runInContext("currentGuidedSaved = { path: '/saved', timestamp: '1700000000' };", harness.context);
  await harness.context.startGuidedImport({ name: 'notes', display_name: 'Notes' });
  assert.ok(!harness.requests.some(request => request.url.endsWith('/start')), 'first click previews without starting');
  await harness.context.startGuidedImport({ name: 'notes', display_name: 'Notes' });
  assert.deepStrictEqual(harness.requests.map((request) => request.url), [
    '/app/import/api/meta',
    '/app/import/api/preview',
    '/app/import/api/meta',
    '/app/import/api/start',
  ]);
  assertFacetAbsentAndSettingPreserved(harness.requests[0], 'guided setting');
  assert.ok(!Object.prototype.hasOwnProperty.call(JSON.parse(harness.requests[3].options.body), 'facet'));
  cases += 1;
}

const STRAVA_FACET_COPY = {
  heading: 'H', ask_existing: 'use {facet}?', ask_make_body: 'make body?', ask_unmute: 'unmute body?',
  no_means: 'NO-MEANS', yes: 'Y', no: 'N', this_import: 'THIS', none_option: 'NONE',
  files_earlier: 'EARLIER {facet}', none_hint: 'NONE-HINT', unanswered: 'UNANSWERED', answer_failed: 'FAILED',
  offer_changed: 'CHANGED',
};

function stravaFacetHarness(ids) {
  const harness = makeHarness({ guidedStartBtn: '', guidedSettingInput: '', ...ids });
  vm.runInContext('let stravaFacet = null;', harness.context);
  for (const name of ['startGuidedImport', 'stravaFacetText', 'stravaFacetTitle', 'stravaFacetChoice', 'renderStravaFacet']) {
    vm.runInContext(functionSource(workspace, name), harness.context);
  }
  installRealEscapeHtml(harness.context);
  return harness;
}

// The Apple Health card: its preview says what the export holds and what space it
// needs; Start stays shut when it doesn't fit; and the start carries the preview
// token as the owner's go-ahead.
function appleCardHarness(previewBody) {
  const harness = stravaFacetHarness({ guidedSizePreview: '' });
  for (const name of ['applePreviewText', 'showApplePreviewCancel']) {
    vm.runInContext(functionSource(workspace, name), harness.context);
  }
  const words = /const APPLE_WORDS = \{[\s\S]*?\n\};/.exec(workspace);
  assert.ok(words, 'the Apple Health card keeps its words in one place');
  vm.runInContext(`${words[0]}\nlet applePreviewAbort = null;`, harness.context);
  harness.context.AbortController = AbortController;
  const requests = harness.requests;
  harness.context.fetch = async (url, options) => {
    requests.push({ url, options });
    return { ok: true, async json() { return url.endsWith('/preview') ? previewBody : {}; } };
  };
  vm.runInContext("currentGuidedSaved = { path: '/saved/export.zip', timestamp: '20261010_120000' };", harness.context);
  return harness;
}

async function runAppleCardCarriesItsGoAheadAndRefusesWhatWontFit() {
  const apple = { name: 'apple_health', display_name: 'Apple Health' };
  const held = { span: ['2020-11-01', '2026-11-04'], workouts: 1299, nights: 2190, mindful_sessions: 0,
    readings: 2000000, daily_totals: 4000, logged: 10, not_read: { HKQuantityTypeIdentifierActiveEnergyBurned: 9 }, refused: 0, export_bytes: 1 };
  const size = { schema: 'solstone.import.size.v1', recordings: 0, days: 0, skipped: 0,
    other_units: ['Apple Health records', 2007499], apple_health: held };
  const fits = appleCardHarness({ preview_token: 'shown-token', size,
    space: { fits: true, need: 1, free: 2, need_words: '3.0 GB', free_words: '400.0 GB' } });
  await fits.context.startGuidedImport(apple);
  const panel = fits.elements.guidedSizePreview.textContent;
  assert.ok(panel.includes('2020-11-01 to 2026-11-04'), panel);
  assert.ok(panel.includes('2,190 nights put together from sleep stages'), panel);
  assert.ok(panel.includes('2,000,000 readings'), 'large counts are grouped: ' + panel);
  assert.ok(panel.includes('needs about 3.0 GB free, and 400.0 GB is free'), panel);
  assert.ok(!fits.requests.some(request => request.url.endsWith('/start')), 'the first click only previews');
  await fits.context.startGuidedImport(apple);
  const start = fits.requests.find(request => request.url.endsWith('/start'));
  assert.ok(start, 'the second click starts');
  assert.strictEqual(JSON.parse(start.options.body).body_confirmed, 'shown-token', 'the go-ahead is the preview it showed');
  cases += 1;

  const full = appleCardHarness({ preview_token: 'shown-token', size,
    space: { fits: false, need: 9, free: 1, words: 'TOO-FULL', need_words: '9 GB', free_words: '1 GB' } });
  await full.context.startGuidedImport(apple);
  assert.ok(full.elements.guidedSizePreview.textContent.includes('TOO-FULL'));
  assert.strictEqual(shut(full.elements.guidedStartBtn), true, 'Start stays shut when it does not fit');
  await full.context.startGuidedImport(apple);
  assert.ok(!full.requests.some(request => request.url.endsWith('/start')), 'nothing starts when it does not fit');
  cases += 1;

  // Any other card's start carries no go-ahead.
  const notes = stravaFacetHarness({});
  vm.runInContext("currentGuidedSaved = { path: '/saved', timestamp: '20261010_120000' };", notes.context);
  await notes.context.startGuidedImport({ name: 'notes', display_name: 'Notes' });
  await notes.context.startGuidedImport({ name: 'notes', display_name: 'Notes' });
  const other = notes.requests.find(request => request.url.endsWith('/start'));
  assert.ok(!Object.prototype.hasOwnProperty.call(JSON.parse(other.options.body), 'body_confirmed'));
  cases += 1;
}

// An Apple Health export dropped on quick import goes to its own card with that
// upload, and is never asked for a date.
async function runQuickImportSendsAnAppleExportToItsCard() {
  const harness = makeHarness({
    dropArea: '',
    fileLabel: '',
    importForm: '',
    fileInput: '',
    validateBtn: '',
    quickSettingInput: '',
    pasteText: '',
    guidedFileLabel: '',
  });
  const saved = { path: '/saved/export.zip', timestamp: '20261010_120000', metadata: { source_hint: 'apple_health', original_filename: 'export.zip' } };
  harness.context.fetch = async (url, options) => {
    harness.requests.push({ url, options });
    return { ok: true, async json() { return saved; } };
  };
  harness.context.window.__detected = [];
  vm.runInContext(functionSource(workspace, 'setupQuickImportForm'), harness.context);
  vm.runInContext('setupQuickImportForm()', harness.context);
  vm.runInContext("currentFile = { name: 'export.zip', size: 1 };", harness.context);
  await harness.elements.importForm.onsubmit({ preventDefault() {} });
  assert.deepStrictEqual(harness.navigations, ['guide/apple_health']);
  assert.strictEqual(harness.context.window.__detected.length, 0, 'no date is asked for');
  assert.strictEqual(vm.runInContext('currentGuidedSaved', harness.context), saved, 'the card keeps this upload');
  assert.strictEqual(harness.elements.guidedFileLabel.textContent, 'export.zip');
  cases += 1;
}

// The Strava card's facet goes with the import's settings: the one picked, none, or
// nothing at all when the question couldn't be shown. An unanswered question stops
// the import before anything is sent.
async function runStravaFacetTravelsWithTheImport() {
  const strava = { name: 'strava', display_name: 'Strava' };
  const offer = (state, facet) => JSON.stringify({ offer: { state, facet }, facets: [{ name: 'body', title: 'Body' }, { name: 'work', title: 'Work' }], copy: STRAVA_FACET_COPY });
  for (const [selected, expected] of [['work', { choice: 'facet', facet: 'work' }], ['', { choice: 'none' }], [null, undefined]]) {
    const harness = stravaFacetHarness(selected === null ? {} : { guidedFacetSelect: selected });
    if (selected !== null) vm.runInContext(`stravaFacet = ${offer('chosen', 'body')};`, harness.context);
    vm.runInContext("currentGuidedSaved = { path: '/saved', timestamp: '20261010_120000' };", harness.context);
    await harness.context.startGuidedImport(strava);
    const meta = JSON.parse(harness.requests[0].options.body);
    assert.strictEqual(harness.requests[0].url, '/app/import/api/meta');
    assert.deepStrictEqual(meta.body_facet, expected, `select ${selected}`);
    cases += 1;
  }
  const asked = stravaFacetHarness({});
  vm.runInContext(`stravaFacet = ${offer('ask_make_body', 'body')};`, asked.context);
  vm.runInContext("currentGuidedSaved = { path: '/saved', timestamp: '20261010_120000' };", asked.context);
  await assert.rejects(() => asked.context.startGuidedImport(strava), /UNANSWERED/);
  assert.deepStrictEqual(asked.requests, [], 'an unanswered question sends nothing');
  cases += 1;
}

// The question says what a no means before it's answered; once answered, the
// remembered facet is preselected and the hint says what picking one does.
function runStravaFacetSaysWhatANoMeansFirst() {
  const select = new Element('body');
  const hint = new Element('');
  const slot = new Element('');
  slot.querySelectorAll = () => [];
  slot.querySelector = (selector) => ({ '#guidedFacetSelect': select, '#guidedFacetHint': hint }[selector]);
  const harness = stravaFacetHarness({});
  harness.elements.guidedFacet = slot;
  const offer = (state, facet) => JSON.stringify({ offer: { state, facet }, facets: [{ name: 'body', title: 'Body' }], copy: STRAVA_FACET_COPY });
  for (const state of ['ask_existing', 'ask_make_body', 'ask_unmute']) {
    vm.runInContext(`stravaFacet = ${offer(state, 'body')}; renderStravaFacet();`, harness.context);
    assert.ok(slot.innerHTML.includes('NO-MEANS'), `${state} says what a no means`);
    assert.ok(slot.innerHTML.includes('data-body-facet-answer="no"'), `${state} offers a no`);
    assert.ok(!slot.innerHTML.includes('<select'), `${state} asks before offering a choice`);
    cases += 1;
  }
  vm.runInContext(`stravaFacet = ${offer('chosen', 'body')}; renderStravaFacet();`, harness.context);
  assert.ok(slot.innerHTML.includes('<option value="body" selected>'), 'the remembered facet is preselected');
  assert.ok(slot.innerHTML.includes('NONE'), 'no facet is always a choice');
  assert.strictEqual(hint.textContent, 'this files every workout in this download under Body, including any already listed on the activities view. the preview says how many of those would move.');
  vm.runInContext(`stravaFacet = ${offer('declined', null)}; renderStravaFacet();`, harness.context);
  assert.ok(slot.innerHTML.includes('<option value="" selected>'), 'a no preselects no facet');
  cases += 1;
}

// An answer names the question the card showed. One the journal refuses because the
// question has changed since is not taken as answered: the card shows the question as
// it is now. One it takes leaves the card showing the answer.
async function runStravaFacetAnswerNamesItsQuestion() {
  const slot = new Element('');
  const select = new Element('health');
  const hint = new Element('');
  slot.querySelectorAll = () => [];
  slot.querySelector = (selector) => ({ '#guidedFacetSelect': select, '#guidedFacetHint': hint }[selector]);
  const offer = (state, facet) => ({ offer: { state, facet }, facets: [{ name: 'body', title: 'Body' }], copy: STRAVA_FACET_COPY });
  for (const [postStatus, postBody, expected, errors] of [
    [409, { error: 'CHANGED', reason_code: 'body_facet_offer_changed' }, 'ask_make_body', ['CHANGED']],
    [200, offer('chosen', 'health'), 'chosen', []],
  ]) {
    const harness = stravaFacetHarness({});
    harness.elements.guidedFacet = slot;
    vm.runInContext('let facetAnswering = null;', harness.context);
    for (const name of ['loadStravaFacet', 'answerStravaFacet']) {
      vm.runInContext(functionSource(workspace, name), harness.context);
    }
    const shown = [];
    harness.context.showError = (message) => shown.push(message);
    harness.context.document.querySelectorAll = () => [];
    const requests = [];
    harness.context.fetch = async (url, options) => {
      requests.push({ url, options });
      const post = options && options.method === 'POST';
      const body = post ? postBody : offer('ask_make_body', 'body');
      return { ok: !post || postStatus === 200, status: post ? postStatus : 200, async json() { return body; } };
    };
    vm.runInContext(`stravaFacet = ${JSON.stringify(offer('ask_existing', 'health'))};`, harness.context);
    await harness.context.answerStravaFacet('yes');
    assert.deepStrictEqual(JSON.parse(requests[0].options.body), { answer: 'yes', offer: { state: 'ask_existing', facet: 'health' } });
    assert.strictEqual(vm.runInContext('stravaFacet.offer.state', harness.context), expected);
    assert.deepStrictEqual(shown, errors);
    assert.strictEqual(requests.length, postStatus === 409 ? 2 : 1, 'a refused answer reads the question again');
    cases += 1;
  }
}

async function runConfirmSubmit() {
  const harness = makeHarness({
    startBtn: '',
    timestampInput: '1700000001',
    savedPath: '/saved',
    settingInput: 'confirm setting',
  });
  const body = arrowBody(workspace, "startBtn.addEventListener('click', async () =>");
  vm.runInContext(`async function confirmImport() ${body}`, harness.context);
  await harness.context.confirmImport();
  assert.ok(!harness.requests.some(request => request.url.endsWith('/start')), 'first click previews without starting');
  await harness.context.confirmImport();
  assert.deepStrictEqual(harness.requests.map((request) => request.url), [
    '/app/import/api/meta',
    '/app/import/api/preview',
    '/app/import/api/meta',
    '/app/import/api/start',
  ]);
  assertFacetAbsentAndSettingPreserved(harness.requests[0], 'confirm setting');
  assert.ok(!Object.prototype.hasOwnProperty.call(JSON.parse(harness.requests[3].options.body), 'facet'));
  cases += 1;
}

async function runSourceTimeAndProgressIdentityStaySeparate() {
  for (const kind of ['guided', 'quick']) {
    for (const returnedId of ['20260623_183001', '20260701_120000']) {
      const sourceTime = '20260623_183000';
      const recordId = '20260623_183001';
      const h = makeHarness({ guidedStartBtn: '', guidedSettingInput: '',
        startBtn: '', timestampInput: sourceTime, savedPath: '/saved', settingInput: '', detectModal: '' });
      h.context.IMPORT_TERMINAL_EVENTS = new Set(['completed', 'error', 'declined']);
      h.context.fetch = async (url, options) => {
        h.requests.push({ url, options });
        return { ok: true, json: async () => url.endsWith('/preview')
          ? { preview_token: 'preview-1', size: { recordings: 1, days: 1 } }
          : url.endsWith('/start') ? { import_id: returnedId } : {} };
      };
      const saved = { path: '/saved', timestamp: recordId, source_timestamp: sourceTime };
      vm.runInContext(`currentGuidedSaved = ${JSON.stringify(saved)}`, h.context);
      h.context.window._quickSaved = saved;
      let start;
      if (kind === 'guided') {
        vm.runInContext(functionSource(workspace, 'startGuidedImport'), h.context);
        start = () => h.context.startGuidedImport({ name: 'image', display_name: 'Images' });
      } else {
        const body = arrowBody(workspace, "startBtn.addEventListener('click', async () =>");
        vm.runInContext(`async function confirmImport() ${body}`, h.context);
        start = () => h.context.confirmImport();
      }
      await start();
      await start();
      const submission = h.requests.find(row => row.url.endsWith('/start'));
      const payload = JSON.parse(submission.options.body);
      assert.strictEqual(payload.timestamp, sourceTime, `${kind} submits the source time`);
      assert.strictEqual(payload.import_id, recordId, `${kind} identifies the staged record`);
      assert.deepStrictEqual(h.pending, [returnedId], `${kind} tracks the returned identity`);
      assert.deepStrictEqual(h.navigations, [`progress/${returnedId}`], `${kind} follows the returned identity`);
      cases += 1;
    }
  }
}

function runHistoryHeaderSummary() {
  const context = makeContext({ console });
  vm.runInContext([
    "let importsCache = [];",
    "let importSourceOptions = [];",
    "const sourceMetadataByName = {};",
    "let currentSourceFilter = '';",
    "const window = { JournalI18n: __journalCopy, createViewReady: () => () => {},};",
  ].join('\n'), context);
  installRealEscapeHtml(context);
  assertEscaperIsReal(context);
  // The header is drawn as select mode paints it, so it reads the mode and its words.
  vm.runInContext(`const IMPORT_DELETE_COPY = createImportDeleteCopy();
    const importPick = { on: false, ids: new Set(), notes: new Map() };`, context);
  for (const name of ['sourceLabel', 'sourceFilterOptionsHtml', 'buildHistoryHeader']) {
    vm.runInContext(functionSource(workspace, name), context);
  }

  const html = vm.runInContext('buildHistoryHeader(417, 4951)', context);
  assert.ok(
    html.includes('417 imports, 4,951 entries.'),
    'G3-114: summary reads as one plain sentence with thousands separators'
  );
  assert.ok(
    !html.includes('entities found') && !html.includes('imports total'),
    'G3-114: the always-zero entity count and the comma-run wording are gone'
  );

  const singularHtml = vm.runInContext('buildHistoryHeader(1, 1)', context);
  assert.ok(singularHtml.includes('1 import, 1 entry.'), 'singular counts use singular nouns');

  const nullEntriesHtml = vm.runInContext('buildHistoryHeader(5, null)', context);
  assert.ok(nullEntriesHtml.includes('5 imports, count unavailable.'), 'null entries format as count unavailable');

  const undefinedEntriesHtml = vm.runInContext('buildHistoryHeader(5, undefined)', context);
  assert.ok(undefinedEntriesHtml.includes('5 imports, count unavailable.'), 'undefined entries format as count unavailable');
  cases += 1;
}

function runImportRowColumns() {
  const context = makeContext({ console });
  vm.runInContext([
    "const window = { JournalI18n: __journalCopy, createViewReady: () => () => {},",
    "  JournalFormat: { timestamp: () => '2026-07-22, 7:30 PM', day: (value) => value },",
    "};",
    "const sourceIconSvgByName = {};",
    "const sourceMetadataByName = {};",
  ].join('\n'), context);
  installRealEscapeHtml(context);
  assertEscaperIsReal(context);
  vm.runInContext(functionSource(workspace, 'renderSourceDisplay'), context);
  vm.runInContext(functionSource(workspace, 'formatImportStats'), context);
  vm.runInContext(functionSource(workspace, 'sourceLabel'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'renderImportRow'), context);
  assert.strictEqual(
    vm.runInContext("formatImportStats(0, 0)", context),
    '0 entries · 0 entities',
    'measured zero is 0 not a dash'
  );

  const sourcelessRow = {
    timestamp: 't1', status: 'success', imported_at: 1700000000, target_day: null,
    original_filename: 'note.opus', source_display: 'note.opus',
    total_files_created: 60, entries_written: 60, entities_seeded: 0,
  };
  const sourcelessHtml = vm.runInContext(`renderImportRow(${JSON.stringify(sourcelessRow)})`, context);
  assert.ok(
    /<td class="source-cell"><div class="import-source-label">—<\/div><\/td>/.test(sourcelessHtml),
    'G3-113: a row with no source type is the only row whose source cell is a dash'
  );
  vm.runInContext(functionSource(workspace, 'handoffText'), context);
  const photoHtml = vm.runInContext(`renderImportRow(${JSON.stringify({...sourcelessRow, imported_via:'mobile_photos'})})`, context);
  assert.ok(photoHtml.includes('</div><div>from a mobile device</div>'), 'live source updates must preserve the recorded origin');
  assert.ok(sourcelessHtml.includes('note.opus'), 'the file column still names the uploaded file');

  const namelessRow = {
    timestamp: 't3', status: 'success', imported_at: 1700000000, target_day: null,
    source_type: 'plaud', source_display: 'Plaud recorder',
    total_files_created: 60, entries_written: 60, entities_seeded: 0,
  };
  const namelessHtml = vm.runInContext(`renderImportRow(${JSON.stringify(namelessRow)})`, context);
  assert.ok(
    namelessHtml.includes('Plaud recorder'),
    'G3-113: an import with no filename still names its source instead of dashing the column'
  );
  assert.ok(
    /<td class="import-file-cell">—<\/td>/.test(namelessHtml),
    'G3-113: the file column holds a file or a dash, never a copy of the source'
  );

  // G3-308: the .opus imports recorded the uploaded file's name in source_display
  // and carried no source_type, so the source column repeated a filename while the
  // file column was a dash on every row. The file goes in the file column, and the
  // source column shows a source or nothing.
  const recordedFilenameRow = {
    timestamp: 't4', status: 'success', imported_at: 1700000000, target_day: '20260706',
    source_display: '2026-07-06_12_09_03.opus',
    total_files_created: 60, entries_written: 60, entities_seeded: 0,
  };
  const recordedFilenameHtml = vm.runInContext(`renderImportRow(${JSON.stringify(recordedFilenameRow)})`, context);
  assert.ok(
    recordedFilenameHtml.includes('<td class="import-file-cell">2026-07-06_12_09_03.opus</td>'),
    'G3-308: a recorded filename is shown in the file column'
  );
  assert.ok(
    /<td class="source-cell"><div class="import-source-label">—<\/div><\/td>/.test(recordedFilenameHtml),
    'G3-308: the source column does not repeat the filename'
  );

  const distinctRow = {
    timestamp: 't2', status: 'success', imported_at: 1700000000, target_day: '20260706',
    original_filename: 'note.opus', source_type: 'plaud', source_display: 'Plaud recorder',
    total_files_created: 60, entries_written: 60, entities_seeded: 0,
  };
  const distinctHtml = vm.runInContext(`renderImportRow(${JSON.stringify(distinctRow)})`, context);
  assert.ok(distinctHtml.includes('Plaud recorder'), 'source cell keeps text that genuinely differs from the file column');
  assert.ok(!/class="file-size/.test(distinctHtml), 'G3-113: the always-empty size column is gone');
  assert.ok(!/class="duration-cell/.test(distinctHtml), 'G3-113: the always-empty duration column is gone');
  assert.ok(!/class="files-cell/.test(distinctHtml), 'G3-113: files-created is dropped; stats carries the count instead');
  assert.ok(distinctHtml.includes('60 entries'), 'stats cell still reports the entry count');
  assert.ok(
    distinctHtml.indexOf('20260706') < distinctHtml.indexOf('2026-07-22, 7:30 PM'),
    'G3-209: the journal day the material landed on leads, and the constant import clock trails'
  );

  const singleEntryRow = Object.assign({}, distinctRow, { entries_written: 1 });
  const singleEntryHtml = vm.runInContext(`renderImportRow(${JSON.stringify(singleEntryRow)})`, context);
  assert.ok(singleEntryHtml.includes('1 entry'), 'G3-210: one entry reads as "1 entry"');
  assert.ok(!singleEntryHtml.includes('1 entries'), 'G3-210: "1 entries" is gone');

  const unconfirmedRow = {
    timestamp: 'u1', status: 'unconfirmed', imported_at: 1700000000, target_day: null,
    original_filename: 'doc.pdf', source_type: 'document',
  };
  const unconfirmedHtml = vm.runInContext(`renderImportRow(${JSON.stringify(unconfirmedRow)})`, context);
  assert.ok(unconfirmedHtml.includes('unconfirmed'), 'unconfirmed history row is not pending');
  assert.ok(!unconfirmedHtml.includes('>pending<'), 'unconfirmed does not render pending');

  const unavailableRow = {
    timestamp: 'u2', status: 'unavailable', imported_at: 1700000000, target_day: null,
    original_filename: 'doc.pdf', source_type: 'document',
  };
  const unavailableHtml = vm.runInContext(`renderImportRow(${JSON.stringify(unavailableRow)})`, context);
  assert.ok(unavailableHtml.includes('unavailable'), 'unavailable history row is not pending');
  assert.ok(!unavailableHtml.includes('>pending<'), 'unavailable does not render pending');

  // An older import that says when it finished and not how has no status.
  const olderHtml = vm.runInContext(`renderImportRow(${JSON.stringify({ ...unavailableRow, timestamp: 'u3', status: null })})`, context);
  assert.ok(olderHtml.includes('<td class="status-cell"></td>'), 'an older import with no status has an empty status cell');

  const gapRow = {
    timestamp: 'g1', status: 'success', imported_at: 1700000000, target_day: '20260706',
    original_filename: 'doc.pdf', source_type: 'document', has_gaps: true,
    entries_written: 1,
  };
  const gapHtml = vm.runInContext(`renderImportRow(${JSON.stringify(gapRow)})`, context);
  assert.ok(gapHtml.includes('contains gaps'), 'gap chip rendered on has_gaps row');

  const archiveRow = {
    timestamp: 'a1', status: 'success', imported_at: 1700000000, target_day: null,
    source_type: 'audio_archive', source_display: 'Audio Archive',
    saved: 42, remaining: 7, processing: 3, left_out: 2, unavailable_parts: 1,
  };
  const archiveHtml = vm.runInContext(`renderImportRow(${JSON.stringify(archiveRow)})`, context);
  assert.ok(archiveHtml.includes('data-saved="42"'), 'archive row sets data-saved');
  assert.ok(archiveHtml.includes('data-remaining="7"'), 'archive row sets data-remaining');
  assert.ok(archiveHtml.includes('data-processing="3"'), 'archive row sets data-processing');
  assert.ok(archiveHtml.includes('data-left-out="2"'), 'archive row sets data-left-out');
  assert.ok(archiveHtml.includes('data-unavailable="1"'), 'archive row sets data-unavailable');
  assert.ok(archiveHtml.includes('42'), 'stats cell includes saved count');
  assert.ok(archiveHtml.includes('7'), 'stats cell includes remaining count');
  assert.ok(archiveHtml.includes('3'), 'stats cell includes processing count');
  assert.ok(archiveHtml.includes('2'), 'stats cell includes left out count');

  cases += 1;
}

// G3-401: the progress panel's only live updater called renderProgressView, a
// name that exists nowhere in the workspace. Every importer event raised a
// ReferenceError that the SSE dispatcher caught and logged, so the row in the
// history table went to "completed" while the open panel stayed on its first
// render -- the frozen "preparing..." a field report showed us.
function runProgressPanelUpdatesOnCompletion() {
  const guideSteps = new Element();
  const context = makeContext({ console });
  vm.runInContext([
    "const window = { JournalI18n: __journalCopy, createViewReady: () => () => {},",
    "  location: { hash: '#progress/1700000000' },",
    "  CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },",
    "};",
    "let importsCache = [];",
    "let importSourceOptions = [];",
    "let importEvents = {};",
    "let currentGuideSource = null;",
    "const sourceMetadataByName = {};",
  ].join('\n'), context);
  installRealEscapeHtml(context);
  assertEscaperIsReal(context);
  context.document = { getElementById: (id) => (id === 'guideSteps' ? guideSteps : null) };
  vm.runInContext(`const STAGE_NAMES = ${arrowBody(workspace, 'const STAGE_NAMES =')};`, context);
  for (const name of [
    'capitalizeStage', 'humanStageName', 'formatElapsed', 'formatDateRange',
    'formatStatValue', 'formatProgressStats', 'renderProgressStats', 'getImportById',
    'bodyStateLabel', 'showProgressView', 'refreshInlineProgress',
  ]) {
    vm.runInContext(functionSource(workspace, name), context);
  }

  vm.runInContext("importEvents['1700000000'] = { import_id: '1700000000', event: 'started', stage: 'initialization', source_display: 'Images' };", context);
  vm.runInContext("showProgressView('1700000000')", context);
  assert.ok(guideSteps.innerHTML.includes('preparing'), 'the panel starts on the preparing stage');

  vm.runInContext("refreshInlineProgress('1700000000', { import_id: '1700000000', event: 'completed', entries_written: 1, entities_seeded: 0, duration_ms: 4000 })", context);
  assert.ok(
    guideSteps.innerHTML.includes(IMPORT_SAVED),
    'G3-401: a completed event re-renders the open progress panel'
  );
  assert.ok(
    guideSteps.innerHTML.includes('import another source'),
    'G3-401: the completed panel offers the way back to the upload prompt'
  );
  assert.ok(
    !guideSteps.innerHTML.includes('preparing'),
    'G3-401: the stale preparing stage is gone once the import is saved'
  );

  // An event for a different import must not repaint this panel.
  vm.runInContext("refreshInlineProgress('1700000099', { import_id: '1700000099', event: 'error', error: 'other import' })", context);
  assert.ok(
    !guideSteps.innerHTML.includes('other import'),
    'G3-401: only the displayed import repaints the panel'
  );
  cases += 1;
}

// A heartbeat carries one stage, so its row names the stage like a reading
// step and shows the elapsed time once, not the same time twice.
function runHeartbeatStatusReadsOnce() {
  const context = makeContext({ console });
  vm.runInContext(`const STAGE_NAMES = ${arrowBody(workspace, 'const STAGE_NAMES =')};`, context);
  for (const name of ['capitalizeStage', 'humanStageName', 'formatElapsed', 'statusElapsedDetail']) {
    vm.runInContext(functionSource(workspace, name), context);
  }
  assert.strictEqual(
    vm.runInContext("humanStageName('execution', 'Images')", context),
    vm.runInContext("humanStageName('importing', 'Images')", context),
    'an in-process import running reads as reading the import'
  );
  const total = vm.runInContext('formatElapsed(90000)', context);
  const once = vm.runInContext('statusElapsedDetail({ elapsed_ms: 90000, stage_elapsed_ms: 90000 })', context);
  assert.strictEqual(once.split(total).length - 1, 1, `one stage shows its time once: ${once}`);
  const twoStages = vm.runInContext('statusElapsedDetail({ elapsed_ms: 90000, stage_elapsed_ms: 30000 })', context);
  assert.ok(twoStages.includes(total) && twoStages.includes(vm.runInContext('formatElapsed(30000)', context)), twoStages);
  cases += 1;
}

// G3-402: initImportWorkspace acted on the hash without waiting for the import
// list, so a reload straight onto #progress/<id> rendered from an empty cache --
// a generic "Import / preparing..." panel for an import that had already
// finished, which no later event would correct.
function runInitWaitsForTheImportList() {
  const order = [];
  const context = makeContext({ console, Promise });
  context.window = {
    solPathContext: () => ({ segment: null }),
    appEvents: { listen: () => ({ pending: { track() {}, clear() {} } }) },
  };
  context.document = { getElementById: () => new Element() };
  vm.runInContext([
    "const IMPORT_STALL_TIMEOUT_MS = 1000;",
    "const IMPORT_ROW_EVENTS = new Set();",
    "const IMPORT_TERMINAL_EVENTS = new Set();",
    "let importEventsCleanup = null;",
    "const markRowStalled = () => {};",
    "const updateImportRow = () => {};",
    "const trackPendingImport = () => {};",
    "const clearPendingImport = () => {};",
    "const handleImporterEvent = () => {};",
  ].join('\n'), context);
  context.order = order;
  context.loadImports = async () => { await null; order.push('importList'); };
  context.handleHashChange = () => { order.push('hash'); };
  context.loadSourceGrid = () => { order.push('sourceGrid'); };
  vm.runInContext(functionSource(workspace, 'initImportWorkspace'), context);
  vm.runInContext('initImportWorkspace()', context);

  return new Promise((resolve) => setImmediate(resolve)).then(() => {
    assert.deepStrictEqual(
      order,
      ['importList', 'hash'],
      'G3-402: the hash is acted on only after the import list has loaded'
    );
    cases += 1;
  });
}

// G3-403: the panel's heading read only the live event while the summary below it
// also read the import list, so a reload onto a finished import headlined
// "preparing..." over its own completion summary. importEvents is in-memory and a
// reload empties it, which is exactly the case a reload lands in.
function runReloadedPanelAgreesWithItsOwnSummary() {
  const guideSteps = new Element();
  const context = makeContext({ console });
  vm.runInContext([
    "const window = { JournalI18n: __journalCopy, createViewReady: () => () => {},",
    "  location: { hash: '#progress/1700000000' },",
    "  CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },",
    "};",
    "let importEvents = {};",   // a reload empties this
    "let currentGuideSource = null;",
    "const sourceMetadataByName = {};",
    "let importsCache = [{ timestamp: '1700000000', status: 'success', source_display: 'Images', entries_written: 1, entities_seeded: 0 }];",
  ].join('\n'), context);
  installRealEscapeHtml(context);
  assertEscaperIsReal(context);
  context.document = { getElementById: (id) => (id === 'guideSteps' ? guideSteps : null) };
  vm.runInContext(`const STAGE_NAMES = ${arrowBody(workspace, 'const STAGE_NAMES =')};`, context);
  for (const name of [
    'capitalizeStage', 'humanStageName', 'formatElapsed', 'formatDateRange',
    'formatStatValue', 'formatProgressStats', 'renderProgressStats', 'getImportById', 'bodyStateLabel', 'showProgressView',
  ]) {
    vm.runInContext(functionSource(workspace, name), context);
  }

  vm.runInContext("showProgressView('1700000000')", context);
  assert.ok(
    guideSteps.innerHTML.includes(IMPORT_SAVED),
    'G3-403: a reload onto a finished import says so'
  );
  assert.ok(
    !guideSteps.innerHTML.includes('preparing'),
    'G3-403: the heading does not contradict the completion summary under it'
  );
  assert.ok(
    guideSteps.innerHTML.includes('import another source'),
    'G3-403: the reloaded panel still offers the way on'
  );

  // The same reading governs the failed case.
  vm.runInContext("importsCache = [{ timestamp: '1700000001', status: 'failed', error: 'disk full' }];", context);
  vm.runInContext("window.location.hash = '#progress/1700000001'; showProgressView('1700000001')", context);
  assert.ok(
    guideSteps.innerHTML.includes('import failed') && guideSteps.innerHTML.includes('disk full'),
    'G3-403: a reload onto a failed import says so, with the reason'
  );

  // An import still running is still reported as running.
  vm.runInContext("importsCache = [{ timestamp: '1700000002', status: 'running' }];", context);
  vm.runInContext("window.location.hash = '#progress/1700000002'; showProgressView('1700000002')", context);
  assert.ok(
    guideSteps.innerHTML.includes('preparing'),
    'G3-403: an unfinished import is not reported as complete'
  );

  // The list is only as fresh as the last load, so a live event outranks it: a
  // retry in progress must not wear the failure cached against its own id.
  vm.runInContext("importsCache = [{ timestamp: '1700000003', status: 'failed', error: 'disk full' }];", context);
  vm.runInContext("importEvents['1700000003'] = { import_id: '1700000003', event: 'status', stage: 'writing' };", context);
  vm.runInContext("window.location.hash = '#progress/1700000003'; showProgressView('1700000003')", context);
  assert.ok(
    guideSteps.innerHTML.includes('writing to journal'),
    'G3-403: a live event outranks a stale terminal row in the list'
  );
  assert.ok(
    !guideSteps.innerHTML.includes('disk full'),
    'G3-403: and the stale failure summary does not render under it'
  );
  cases += 1;
}

async function runRepeatSourceFocus() {
  const fileInput = new Element();
  const pathInput = new Element();
  const guide = new Element();
  const guideSteps = new Element();
  const context = makeContext({ console, Promise, setImmediate, setTimeout });
  let showGridCalled = false;
  let dropArea = null;

  let _hash = '#progress/1700000000';
  context.window = {
    location: {
      get hash() { return _hash; },
      set hash(val) {
        _hash = !val ? '' : (val.startsWith('#') ? val : '#' + val);
      }
    },
    _guidedClientItemId: 'item-1',
    CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
  };
  context.document = {
    getElementById: (id) => {
      if (id === 'guidedFileInput') return fileInput;
      if (id === 'guidedDropArea') return dropArea;
      if (id === 'guidedPathInput') return pathInput;
      if (id === 'importGuide' || id === 'importGrid') return guide;
      if (id === 'guideSteps') return guideSteps;
      return null;
    },
    querySelector: () => null,
  };
  context.importEvents = { '1700000000': { import_id: '1700000000' } };
  context.importGenerationFloor = {};
  context.currentGuideSource = null;
  context.sourceMetadataByName = { claude: { name: 'claude', display_name: 'Claude', has_guide: true } };
  context.getImportById = () => null;
  installRealEscapeHtml(context);
  context.humanStageName = (s) => s;
  context.formatElapsed = () => '0s';
  context.renderProgressStats = () => '';
  context.formatDateRange = () => '-';
  context.clearPendingImport = () => {};
  context.trackPendingImport = () => {};
  context.reconcileImportState = () => {};
  context.showGrid = () => { showGridCalled = true; };
  context.loadGuidedFlow = async () => {
    await new Promise((resolve) => setImmediate(resolve));
    dropArea = new Element();
  };
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
  context.IMPORT_TERMINAL_EVENTS = new Set(['completed', 'error', 'declined']);
  context.inFlightReconcile = new Set();
  context.navigatingHash = false;

  vm.runInContext(functionSource(workspace, 'formatStatValue'), context);
  vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'showProgressView'), context);
  vm.runInContext(functionSource(workspace, 'refreshInlineProgress'), context);
  vm.runInContext(functionSource(workspace, 'statusElapsedDetail'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'updateImportRow'), context);
  vm.runInContext(functionSource(workspace, 'navigateTo'), context);
  vm.runInContext(functionSource(workspace, 'repeatSource'), context);

  await vm.runInContext("repeatSource('claude')", context);

  assert.ok(dropArea, 'await navigateTo waits for has_guide loadGuidedFlow to create the drop area');
  assert.strictEqual(dropArea.focused, true, 'repeatSource focuses guidedDropArea when available');
  assert.strictEqual(fileInput.focused, false, 'repeatSource does not focus hidden fileInput');
  assert.strictEqual(context.window.location.hash, '#guide/claude', 'repeatSource navigates to #guide/claude');
  assert.strictEqual(context.window._guidedClientItemId, null, 'repeatSource clears _guidedClientItemId');
  assert.strictEqual(showGridCalled, false, 'repeatSource does not call showGrid');
  cases += 1;
}

function runTerminalImportEventsNotOverwrittenByStart() {
  const startButton = new Element();
  startButton.textContent = 'start';
  const settingInput = new Element();
  settingInput.value = '';

  const context = makeContext({ console, Promise });
  context.window = {
    location: { hash: '' },
    showError: () => {},
  };
  context.document = {
    getElementById: (id) => {
      if (id === 'guidedStartBtn') return startButton;
      if (id === 'guidedSettingInput') return settingInput;
      return null;
    },
    querySelector: () => null,
  };
  context.currentGuidedSaved = { path: '/tmp/test.png', timestamp: '1700000001' };
  context.currentGuidedFile = null;
  context.isTerminalDuplicate = () => false;
  context.trackPendingImport = () => {};
  context.clearPendingImport = () => {};
  context.loadImports = () => {};
  context.navigateTo = () => {};
  context.fetch = async url => ({
    ok: true,
    json: async () => url.endsWith('/preview') ? { preview_token: 'preview-1', size: { recordings: 1, days: 1 } } : { status: 'started' },
  });
  context.IMPORT_TERMINAL_EVENTS = new Set(['completed', 'error', 'declined']);
  context.importEvents = {
    '1700000001': { import_id: '1700000001', event: 'completed', entries_written: 5 }
  };

  vm.runInContext(functionSource(workspace, 'startGuidedImport'), context);

  return vm.runInContext("startGuidedImport({ name: 'image', display_name: 'Images', input_type: 'file_upload' })", context).then(() => vm.runInContext("startGuidedImport({ name: 'image', display_name: 'Images', input_type: 'file_upload' })", context)).then(() => {
    const event = context.importEvents['1700000001'];
    assert.strictEqual(event.event, 'completed', 'terminal completed event is not overwritten by start');
    assert.strictEqual(event.entries_written, 5, 'completed event properties are preserved');
    cases += 1;
  });
}

function runGenerationComparisonInRowUpdates() {
  const guideSteps = new Element();
  const context = makeContext({ console });
  context.importEvents = {
    '1700000001': { import_id: '1700000001', generation: 2, event: 'status', stage: 'writing' }
  };
  context.importGenerationFloor = { '1700000001': 2 };
  context.document = {
    querySelector: () => null,
    getElementById: (id) => (id === 'guideSteps' ? guideSteps : null),
  };
  context.window = {
    location: { hash: '#progress/1700000001' },
    CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
  };
  context.currentGuideSource = null;
  context.sourceMetadataByName = {};
  context.getImportById = () => null;
  installRealEscapeHtml(context);
  context.humanStageName = (s) => s;
  context.formatElapsed = () => '0s';
  context.renderProgressStats = () => '';
  context.formatDateRange = () => '-';
  context.clearPendingImport = () => {};
  context.trackPendingImport = () => {};
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
  context.IMPORT_TERMINAL_EVENTS = new Set(['completed', 'error', 'declined']);
  context.inFlightReconcile = new Set();

  vm.runInContext(functionSource(workspace, 'formatStatValue'), context);
  vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'showProgressView'), context);
  vm.runInContext(functionSource(workspace, 'refreshInlineProgress'), context);
  vm.runInContext(functionSource(workspace, 'statusElapsedDetail'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'updateImportRow'), context);

  // Older generation (1) is ignored against non-terminal state (m2 test)
  vm.runInContext("updateImportRow('1700000001', { import_id: '1700000001', generation: 1, event: 'status', stage: 'initialization' })", context);
  assert.strictEqual(context.importEvents['1700000001'].stage, 'writing', 'older generation event ignored on non-terminal state');

  // Generation null/undefined is ignored when currGen exists
  vm.runInContext("updateImportRow('1700000001', { import_id: '1700000001', event: 'status', stage: 'initialization' })", context);
  assert.strictEqual(context.importEvents['1700000001'].stage, 'writing', 'null generation event ignored');

  // Same generation status cannot overwrite completed terminal state (m5 test)
  context.importEvents['1700000001'] = { import_id: '1700000001', generation: 2, event: 'completed', status: 'success', entries_written: 10 };
  vm.runInContext("updateImportRow('1700000001', { import_id: '1700000001', generation: 2, event: 'status', stage: 'writing' })", context);
  assert.strictEqual(context.importEvents['1700000001'].event, 'completed', 'running event cannot overwrite terminal of same generation');
  assert.strictEqual(context.importEvents['1700000001'].entries_written, 10, 'completed facts preserved');

  // Higher generation running event is accepted
  vm.runInContext("updateImportRow('1700000001', { import_id: '1700000001', generation: 3, event: 'status', stage: 'processing' })", context);
  assert.strictEqual(context.importEvents['1700000001'].generation, 3, 'newer generation accepted');
  assert.strictEqual(context.importEvents['1700000001'].stage, 'processing', 'newer generation running event applied');
  cases += 1;
}

function runShowProgressViewDoesNotReconcile() {
  const guideSteps = new Element();
  const context = makeContext({ console });
  let reconcileCount = 0;
  context.document = {
    getElementById: (id) => (id === 'guideSteps' ? guideSteps : null),
  };
  context.window = {
    location: { hash: '#progress/1700000001' },
    CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
  };
  context.reconcileImportState = () => { reconcileCount += 1; };
  context.sourceMetadataByName = {};
  context.currentGuideSource = null;
  context.importEvents = {};
  context.getImportById = () => null;
  installRealEscapeHtml(context);
  context.humanStageName = (s) => s;
  context.formatElapsed = () => '0s';
  context.renderProgressStats = () => '';
  context.formatDateRange = () => '-';
  context.formatStatValue = (v) => String(v);

  vm.runInContext(functionSource(workspace, 'formatStatValue'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'showProgressView'), context);

  vm.runInContext("showProgressView('1700000001', { import_id: '1700000001', event: 'started' })", context);
  assert.strictEqual(reconcileCount, 0, 'showProgressView does not trigger reconcileImportState directly');
  cases += 1;
}

function runDistinctUnconfirmedAndUnavailablePanels() {
  const guideSteps = new Element();
  const context = makeContext({ console });
  context.document = {
    getElementById: (id) => (id === 'guideSteps' ? guideSteps : null),
  };
  context.window = {
    location: { hash: '#progress/1700000001' },
    CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
  };
  context.encodeURIComponent = encodeURIComponent;
  context.CSS = { escape: (s) => s };
  context.sourceMetadataByName = {};
  context.currentGuideSource = null;
  context.importEvents = {};
  context.getImportById = () => null;
  installRealEscapeHtml(context);
  context.humanStageName = (s) => s;
  context.formatElapsed = () => '0s';
  context.renderProgressStats = () => '';
  context.formatDateRange = () => '-';

  vm.runInContext(functionSource(workspace, 'formatStatValue'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'showProgressView'), context);

  // Unconfirmed panel
  vm.runInContext("showProgressView('1700000001', { import_id: '1700000001', status: 'unconfirmed', total_files_created: 1, entries_written: 1 })", context);
  assert.ok(guideSteps.innerHTML.includes('import incomplete') || guideSteps.innerHTML.includes('import unconfirmed'), 'unconfirmed title rendered');
  assert.ok(guideSteps.innerHTML.includes('check status'), 'check status button rendered');
  assert.ok(guideSteps.innerHTML.includes('browse what was imported'), 'browse button rendered when verified outputs exist');
  assert.ok(!guideSteps.innerHTML.includes('repeatSource'), 'no repeat button on unconfirmed');
  assert.ok(!guideSteps.innerHTML.includes('retry-import'), 'no retry-import on unconfirmed');

  // Unavailable panel
  vm.runInContext("showProgressView('1700000002', { import_id: '1700000002', status: 'unavailable', unavailable_description: 'metadata corrupted' })", context);
  assert.ok(guideSteps.innerHTML.includes('import status unavailable') || guideSteps.innerHTML.includes('import unavailable'), 'unavailable title rendered');
  // unavailable_description is a server field that can carry a provider's own
  // error text, so the panel states the fact in our own words instead of
  // repeating it. (This assertion previously required the server string to be
  // rendered; the surface it asserts is now the opposite one.)
  assert.ok(!guideSteps.innerHTML.includes('metadata corrupted'), 'the server description is not used as owner copy');
  assert.ok(guideSteps.innerHTML.includes('check status'), 'check status button rendered');
  assert.ok(!guideSteps.innerHTML.includes('repeatSource'), 'no repeat button on unavailable');

  // An older import with no status: nothing claimed, and the way to its own page.
  for (const show of [
    "showProgressView('1700000004', { import_id: '1700000004', event: 'ended', status: null, stalled: true })",
    "getImportById = () => ({ timestamp: '1700000004', status: null }); showProgressView('1700000004')",
  ]) {
    vm.runInContext(show, context);
    assert.ok(guideSteps.innerHTML.includes('<p class="import-progress-message"></p>'), 'no status is claimed for it');
    assert.ok(guideSteps.innerHTML.includes('href="/app/import/1700000004"'), 'its own page is one press away');
    assert.ok(!guideSteps.innerHTML.includes('data-import-check-status'), 'there is no status to check');
  }
  context.getImportById = () => null;

  vm.runInContext("showProgressView('1700000003', { import_id: '1700000003', event: 'error', status: 'failed', error: 'import failed' })", context);
  assert.ok(!guideSteps.innerHTML.includes('repeatSource'), 'no repeat on failed panel');
  assert.ok(!guideSteps.innerHTML.includes('data-source='), 'failed panel has no same-source repeat');

  vm.runInContext("currentGuideSource = 'image'; showProgressView('id/with space', { import_id: 'id/with space', event: 'completed', status: 'success' })", context);
  assert.ok(guideSteps.innerHTML.includes('data-source='), 'confirmed success offers data-source repeat');
  assert.ok(!guideSteps.innerHTML.includes("onclick=\"repeatSource("), 'no interpolated onclick repeatSource');
  assert.ok(guideSteps.innerHTML.includes('/app/import/id%2Fwith%20space'), 'browse href uses encodeURIComponent');
  cases += 1;
}

async function runSingleFlightReconcile() {
  const context = makeContext({ console, Promise });
  let fetchCount = 0;
  let resolveFirst;
  const firstPromise = new Promise((resolve) => { resolveFirst = resolve; });

  context.window = {
    apiJson: async () => {
      fetchCount += 1;
      await firstPromise;
      return { status: 'running' };
    },
  };
  context.document = { querySelector: () => null, getElementById: () => null };
  context.importEvents = {};
  context.clearPendingImport = () => {};
  context.updateImportRow = () => {};
  context.IMPORT_TERMINAL_EVENTS = new Set(['completed', 'error', 'declined']);
  context.inFlightReconcile = new Set();

  vm.runInContext(functionSource(workspace, 'reconcileImportState'), context);

  // Fire 3 simultaneous calls for the same importId
  const p1 = vm.runInContext("reconcileImportState('1700000001')", context);
  const p2 = vm.runInContext("reconcileImportState('1700000001')", context);
  const p3 = vm.runInContext("reconcileImportState('1700000001')", context);

  resolveFirst();
  await Promise.all([p1, p2, p3]);

  assert.strictEqual(fetchCount, 1, 'single-flight reconcile issues exactly 1 request');
  cases += 1;
}

async function runNavigateToProgressIssuesOnlyOneGet() {
  const guideSteps = new Element();
  const guide = new Element();
  const context = makeContext({ console, Promise });
  let fetchCount = 0;
  const location = new QueuedHashLocation('');
  context.window = {
    location,
    apiJson: async () => {
      fetchCount += 1;
      return { import_id: '1700000001', status: 'running', generation: 1 };
    },
    CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
  };
  context.document = {
    getElementById: (id) => {
      if (id === 'guideSteps') return guideSteps;
      if (id === 'sourceGuide' || id === 'importGuide') return guide;
      return null;
    },
    querySelector: () => null,
  };
  context.sourceMetadataByName = {};
  context.currentGuideSource = null;
  context.importEvents = {
    '1700000001': { import_id: '1700000001', event: 'started', generation: 1 }
  };
  context.getImportById = () => null;
  installRealEscapeHtml(context);
  context.humanStageName = (s) => s;
  context.formatElapsed = () => '0s';
  context.renderProgressStats = () => '';
  context.formatDateRange = () => '-';
  context.formatStatValue = (v) => String(v);
  context.clearPendingImport = () => {};
  context.trackPendingImport = () => {};
  context.importGenerationFloor = {};
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
  context.IMPORT_TERMINAL_EVENTS = new Set(['completed', 'error', 'declined']);
  context.inFlightReconcile = new Set();

  vm.runInContext(functionSource(workspace, 'formatStatValue'), context);
  vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
  vm.runInContext(functionSource(workspace, 'statusElapsedDetail'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'updateImportRow'), context);
  vm.runInContext(functionSource(workspace, 'refreshInlineProgress'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'showProgressView'), context);
  vm.runInContext(functionSource(workspace, 'reconcileImportState'), context);
  vm.runInContext(functionSource(workspace, 'navigateTo'), context);
  // The guard this test used to carry never ran: nothing in the harness had set
  // context._hashchange, because the workspace registers its listener at the top
  // level of the script, outside any function the harness extracts. The real
  // handler is wired to the real queued event instead.
  vm.runInContext(functionSource(workspace, 'handleHashChange'), context);
  context.navigatingHash = false;
  location.onhashchange = () => context.handleHashChange();

  await vm.runInContext("navigateTo('progress/1700000001')", context);
  await drain(location);

  assert.strictEqual(context.window.location.hash, '#progress/1700000001', 'hash is #progress/1700000001');
  assert.strictEqual(fetchCount, 1, 'navigateTo + showProgressView issues exactly 1 GET to reconcileImportState');
  cases += 1;
}

async function runConnectionStateReconcile() {
  const context = makeContext({ console, Promise });
  let reconciledId = null;
  let connectionCallback = null;
  let listReads = 0;
  context.importsCache = [];

  context.window = {
    location: { hash: '#progress/1700000002' },
    appEvents: {
      onConnectionState: (cb) => {
        connectionCallback = cb;
        return () => {};
      },
      listen: () => () => {},
    },
    solPathContext: () => ({ segment: null }),
  };
  context.document = {
    getElementById: () => null,
  };
  context.reconcileImportState = (id) => {
    reconciledId = id;
  };
  context.markRowStalled = () => {};
  context.handleImporterEvent = () => {};
  context.loadImports = () => { listReads += 1; return Promise.resolve(); };
  context.handleHashChange = () => {};
  context.connectionStateCleanup = null;
  context.IMPORT_STALL_TIMEOUT_MS = 600000;
  context.IMPORT_ROW_EVENTS = new Set();
  context.IMPORT_TERMINAL_EVENTS = new Set();

  vm.runInContext(functionSource(workspace, 'initImportWorkspace'), context);
  vm.runInContext("initImportWorkspace()", context);

  assert.ok(typeof connectionCallback === 'function', 'connection callback registered');

  // Disconnect event
  connectionCallback({ connected: false });
  assert.strictEqual(reconciledId, null, 'disconnect does not trigger reconcile');

  // Reconnect event
  connectionCallback({ connected: true });
  assert.strictEqual(reconciledId, '1700000002', 'reconnect triggers reconcile for active progress hash');
  assert.strictEqual(listReads, 1, 'with nothing running, a reconnect leaves the list alone');
  context.importsCache = [{ status: 'running' }];
  connectionCallback({ connected: true });
  assert.strictEqual(listReads, 2, 'a running import in it is read again: its events were missed');
  cases += 1;
}

async function runRepeatSourceThenDelayedOldGenCompleted() {
  const dropArea = new Element();
  const fileInput = new Element();
  const pathInput = new Element();
  const guide = new Element();
  const guideSteps = new Element();
  const context = makeContext({ console, Promise });

  let _hash = '#progress/1700000001';
  context.window = {
    location: {
      get hash() { return _hash; },
      set hash(val) {
        _hash = !val ? '' : (val.startsWith('#') ? val : '#' + val);
      }
    },
    _guidedClientItemId: 'client-item-1',
    CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
  };
  context.document = {
    getElementById: (id) => {
      if (id === 'guidedFileInput') return fileInput;
      if (id === 'guidedDropArea') return dropArea;
      if (id === 'guidedPathInput') return pathInput;
      if (id === 'importGuide' || id === 'importGrid') return guide;
      if (id === 'guideSteps') return guideSteps;
      return null;
    },
    querySelector: () => null,
  };
  context.importEvents = {
    '1700000001': { import_id: '1700000001', generation: 2, event: 'completed', status: 'success' }
  };
  context.importGenerationFloor = { '1700000001': 2 };
  context.currentGuideSource = null;
  context.sourceMetadataByName = {};
  context.getImportById = () => null;
  installRealEscapeHtml(context);
  context.humanStageName = (s) => s;
  context.formatElapsed = () => '0s';
  context.renderProgressStats = () => '';
  context.formatDateRange = () => '-';
  context.clearPendingImport = () => {};
  context.trackPendingImport = () => {};
  context.loadGuidedFlow = async () => {};
  context.showGrid = () => {};
  context.reconcileImportState = () => {};
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
  context.IMPORT_TERMINAL_EVENTS = new Set(['completed', 'error', 'declined']);
  context.inFlightReconcile = new Set();

  vm.runInContext(functionSource(workspace, 'formatStatValue'), context);
  vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'showProgressView'), context);
  vm.runInContext(functionSource(workspace, 'refreshInlineProgress'), context);
  vm.runInContext(functionSource(workspace, 'navigateTo'), context);
  vm.runInContext(functionSource(workspace, 'repeatSource'), context);
  vm.runInContext(functionSource(workspace, 'statusElapsedDetail'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'updateImportRow'), context);

  // Call repeatSource('image')
  await vm.runInContext("repeatSource('image')", context);
  assert.strictEqual(context.window.location.hash, '#guide/image', 'navigated to #guide/image');
  assert.strictEqual(context.window._guidedClientItemId, null, 'guided client item ID reset');
  assert.strictEqual(context.importEvents['1700000001'].stalled, false, 'old import kept with generation floor');

  // Delayed generation 1 event arrives
  vm.runInContext("updateImportRow('1700000001', { import_id: '1700000001', generation: 1, event: 'completed', status: 'success' })", context);

  // Verify that hash and guided state are undisturbed
  assert.strictEqual(context.window.location.hash, '#guide/image', 'view remains guided after delayed event');
  assert.strictEqual(context.window._guidedClientItemId, null, 'guided state is not corrupted by delayed event');
  cases += 1;
}

function runShowGridResetsGuidedClientItemId() {
  const context = makeContext({ console });
  let cancelled=0;
  context.window = { _guidedClientItemId: 'client-1', JournalOwnerFolders: { cancel() { cancelled += 1; } } };
  context.currentGuideSource = 'image';
  context.currentGuidedFile = 'file.png';
  context.currentGuidedSaved = {};
  context.navigateTo = () => {};

  vm.runInContext(functionSource(workspace, 'showGrid'), context);
  vm.runInContext('showGrid()', context);

  assert.strictEqual(context.window._guidedClientItemId, null, 'showGrid resets _guidedClientItemId');
  assert.strictEqual(context.currentGuideSource, null, 'showGrid resets currentGuideSource');
  assert.strictEqual(cancelled,1,'leaving the source card cancels its picker even before navigation');
  cases += 1;
}

function runAuthoritativeUpdateBypassesGenerationFloor() {
  const context = makeContext({ console });
  context.importEvents = {
    '1700000001': { import_id: '1700000001', generation: 1, event: 'started', status: 'running' }
  };
  context.importGenerationFloor = { '1700000001': 1 };
  context.document = { querySelector: () => null };
  context.refreshInlineProgress = () => {};
  context.clearPendingImport = () => {};
  context.trackPendingImport = () => {};
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);

  vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
  vm.runInContext(functionSource(workspace, 'statusElapsedDetail'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'updateImportRow'), context);

  // Non-authoritative update with null generation is ignored
  vm.runInContext("updateImportRow('1700000001', { import_id: '1700000001', generation: null, status: 'unavailable', event: 'error' })", context);
  assert.strictEqual(context.importEvents['1700000001'].status, 'running', 'non-authoritative null-gen update ignored');

  // Authoritative update with null generation updates the state
  vm.runInContext("updateImportRow('1700000001', { import_id: '1700000001', generation: null, status: 'unavailable', event: 'error' }, { authoritative: true })", context);
  assert.strictEqual(context.importEvents['1700000001'].status, 'unavailable', 'authoritative update applies regardless of generation floor');
  cases += 1;
}

function runLiveEventClearsStalled() {
  const context = makeContext({ console });
  context.importEvents = {
    '1700000001': { import_id: '1700000001', generation: 1, event: 'status', status: 'running', stalled: true }
  };
  context.importGenerationFloor = { '1700000001': 1 };
  context.document = { querySelector: () => null };
  context.refreshInlineProgress = () => {};
  context.clearPendingImport = () => {};
  context.trackPendingImport = () => {};
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);

  vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
  vm.runInContext(functionSource(workspace, 'statusElapsedDetail'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'updateImportRow'), context);

  // Live status event arrives without fromStall
  vm.runInContext("updateImportRow('1700000001', { import_id: '1700000001', generation: 1, event: 'status', status: 'running' })", context);
  assert.strictEqual(context.importEvents['1700000001'].stalled, false, 'live event clears stalled state');
  cases += 1;
}

function runSingularPageUnavailable() {
  const guideSteps = new Element();
  const context = makeContext({ console });
  context.document = {
    getElementById: (id) => (id === 'guideSteps' ? guideSteps : null),
  };
  context.window = {
    location: { hash: '#progress/1700000001' },
    CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
    AppServices: { escapeHtml: (s) => String(s) },
  };
  context.sourceMetadataByName = {};
  context.currentGuideSource = null;
  context.importEvents = {};
  context.getImportById = () => null;
  installRealEscapeHtml(context);
  context.humanStageName = (s) => s;
  context.formatElapsed = () => '0s';
  context.renderProgressStats = () => '';
  context.formatDateRange = () => '-';

  vm.runInContext(functionSource(workspace, 'formatStatValue'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'showProgressView'), context);

  vm.runInContext("showProgressView('1700000001', { import_id: '1700000001', status: 'success', unavailable_pages: 1 })", context);
  assert.ok(guideSteps.innerHTML.includes('1 page unavailable'), 'singular 1 page unavailable rendered');
  assert.ok(!guideSteps.innerHTML.includes('1 pages unavailable'), 'not plural for 1 page');

  vm.runInContext("showProgressView('1700000002', { import_id: '1700000002', status: 'success', unavailable_pages: 2 })", context);
  assert.ok(guideSteps.innerHTML.includes('2 pages unavailable'), 'plural 2 pages unavailable rendered');
  cases += 1;
}

function runAudioContentItemsLinkToTranscriptsInsteadOfExpanding() {
  const contentItems = new Element();
  const context = makeContext({ console });
  context.document = {
    getElementById: (id) => (id === 'contentItems' ? contentItems : null),
  };
  context.window = {
    JournalFormat: {
      day: (value) => value,
      segmentTime: (segment) => `${segment.slice(0, 2)}:${segment.slice(2, 4)}:${segment.slice(4, 6)}`,
    },
  };

  vm.runInContext(functionSource(contentPaneScript, 'escapeContentHtml'), context);
  vm.runInContext(functionSource(contentPaneScript, 'stripMarkdown'), context);
  vm.runInContext(functionSource(contentPaneScript, 'renderContentItems'), context);

  vm.runInContext(
    [
      'renderContentItems([',
      '  { id: "item_0", title: "voice-memo.m4a", date: "20260910", type: "audio", stream: "import.audio",',
      '    segments: [{ day: "20260910", key: "090000_300", stream: "import.audio" }] },',
      '  { id: "seg-0", title: "a chat segment", date: "20260910", type: "conversation", preview: "hi",',
      '    meta: {}, segments: [] }',
      '])',
    ].join('\n'),
    context
  );

  const html = contentItems.innerHTML;
  const audioMatch = html.match(/<a class="import-content-item import-content-item-link"[^>]*>[\s\S]*?<\/a>/);
  assert.ok(audioMatch, 'the audio item renders as a real anchor');
  assert.ok(
    audioMatch[0].includes('href="/app/memories/20260910?stream=import.audio#090000_300"'),
    `audio item deep-links to its own day/stream/segment: ${audioMatch[0]}`
  );
  assert.ok(audioMatch[0].includes('09:00:00'), 'segment time is shown via JournalFormat.segmentTime');
  assert.ok(
    !audioMatch[0].includes('data-content-toggle') && !audioMatch[0].includes('import-content-item-body'),
    'the audio item carries no expand-in-place affordance alongside its link'
  );
  assert.ok(
    html.includes('data-content-toggle'),
    'a non-audio item in the same list still gets the ordinary expand-in-place markup'
  );
  cases += 1;
}

function runFormatStatValueEscapesAndHandlesEmDash() {
  const context = makeContext({ console });
  installRealEscapeHtml(context);
  assertEscaperIsReal(context);

  vm.runInContext(functionSource(workspace, 'formatStatValue'), context);

  assert.strictEqual(vm.runInContext("formatStatValue(null)", context), '—', 'null returns em-dash');
  assert.strictEqual(vm.runInContext("formatStatValue(undefined)", context), '—', 'undefined returns em-dash');
  assert.strictEqual(vm.runInContext("formatStatValue(42)", context), '42', 'number formatted as string');
  assert.strictEqual(vm.runInContext("formatStatValue('<script>')", context), '&lt;script&gt;', 'html escaped in formatStatValue');
  cases += 1;
}

async function runAsyncNavigateToWithGuideFetch() {
  const grid = new Element();
  const guide = new Element();
  const context = makeContext({ console, Promise });
  let guideFlowFinished = false;
  context.window = {
    location: { hash: '' },
  };
  context.document = {
    getElementById: (id) => {
      if (id === 'importGrid') return grid;
      if (id === 'importGuide') return guide;
      return null;
    }
  };
  context.loadGuidedFlow = async () => {
    await new Promise((resolve) => setTimeout(resolve, 10));
    guideFlowFinished = true;
  };
  context.showProgressView = () => {};
  context.reconcileImportState = async () => {};

  vm.runInContext(functionSource(workspace, 'navigateTo'), context);

  const promise = vm.runInContext("navigateTo('guide/pdf')", context);
  assert.strictEqual(guideFlowFinished, false, 'guide flow in progress');
  await promise;
  assert.strictEqual(guideFlowFinished, true, 'navigateTo awaited loadGuidedFlow');
  cases += 1;
}

// The dedup flag navigateTo raises has to be consumed by the handler, because
// hashchange is queued: a flag dropped on the line after the assignment is
// already down when the handler reads it, and every programmatic navigation ran
// its work a second time.
async function runHashChangeDedupConsumesTheFlag() {
  const context = makeContext({ console, Promise });
  const location = new QueuedHashLocation('');
  const guideRuns = [];
  context.window = { location };
  context.document = { getElementById: () => null, querySelector: () => null };
  context.currentGuideSource = null;
  context.navigatingHash = false;
  context.loadGuidedFlow = async (name) => { guideRuns.push(name); };
  context.showProgressView = () => {};
  context.reconcileImportState = async () => {};

  vm.runInContext(functionSource(workspace, 'navigateTo'), context);
  vm.runInContext(functionSource(workspace, 'handleHashChange'), context);
  location.onhashchange = () => context.handleHashChange();

  await vm.runInContext("navigateTo('guide/claude')", context);
  await drain(location);
  assert.deepStrictEqual(
    guideRuns,
    ['claude'],
    'a programmatic navigation loads the guided flow once, not again when its own hashchange lands'
  );

  // An assignment that does not change the fragment fires no event at all, so
  // the flag must not be left raised: the owner's next hash change would be
  // swallowed by it.
  await vm.runInContext("navigateTo('guide/claude')", context);
  await drain(location);
  assert.deepStrictEqual(
    guideRuns,
    ['claude', 'claude'],
    'navigating to the view already on screen still renders it'
  );

  location.hash = '#guide/plaud';
  await drain(location);
  assert.deepStrictEqual(
    guideRuns,
    ['claude', 'claude', 'plaud'],
    'an owner-driven hash change is acted on, never eaten by a dedup flag left raised'
  );
  cases += 1;
}

// The browser stores a normalised fragment, so navigating twice to a view whose
// id carries a space (the quick flow's timestamp field is free text and flows
// into progress/<ts>) assigns a value that reads back identical: no event fires,
// and a flag left raised swallows the owner's next navigation.
async function runNavigateToDropsTheFlagWhenTheFragmentDoesNotChange() {
  const context = makeContext({ console, Promise });
  const location = new QueuedHashLocation('');
  const seen = [];
  context.window = { location, solContinuity: { resting: () => false } };
  context.document = { getElementById: () => null, querySelector: () => null };
  context.currentGuideSource = null;
  context.navigatingHash = false;
  context.loadGuidedFlow = async (name) => { seen.push(`guide:${name}`); };
  context.showProgressView = (id) => { seen.push(`progress:${id}`); };
  context.reconcileImportState = async () => {};

  vm.runInContext(functionSource(workspace, 'navigateTo'), context);
  vm.runInContext(functionSource(workspace, 'handleHashChange'), context);
  location.onhashchange = () => context.handleHashChange();

  await vm.runInContext("navigateTo('progress/20260919 1')", context);
  await drain(location);
  assert.strictEqual(
    location.hash,
    '#progress/20260919%201',
    'the browser stores the fragment percent-encoded'
  );

  // The stored hash no longer looks like the one navigateTo would write, so the
  // guard lets it through and the assignment changes nothing.
  await vm.runInContext("navigateTo('progress/20260919 1')", context);
  await drain(location);

  const before = seen.length;
  location.hash = '#guide/claude';
  await drain(location);
  assert.deepStrictEqual(
    seen.slice(before),
    ['guide:claude'],
    'the owner\'s next navigation is still acted on after an assignment that changed nothing'
  );

  // The same holds for the other characters a browser rewrites.
  for (const id of ['a"b', 'a<b>c', 'a`b', 'dagbok-ø']) {
    const runs = [];
    const scoped = makeContext({ console, Promise });
    const scopedLocation = new QueuedHashLocation('');
    scoped.window = { location: scopedLocation, solContinuity: { resting: () => false } };
    scoped.document = { getElementById: () => null, querySelector: () => null };
    scoped.currentGuideSource = null;
    scoped.navigatingHash = false;
    scoped.loadGuidedFlow = async (name) => { runs.push(name); };
    scoped.showProgressView = () => {};
    scoped.reconcileImportState = async () => {};
    vm.runInContext(functionSource(workspace, 'navigateTo'), scoped);
    vm.runInContext(functionSource(workspace, 'handleHashChange'), scoped);
    scopedLocation.onhashchange = () => scoped.handleHashChange();

    await vm.runInContext(`navigateTo(${JSON.stringify(`progress/${id}`)})`, scoped);
    await drain(scopedLocation);
    await vm.runInContext(`navigateTo(${JSON.stringify(`progress/${id}`)})`, scoped);
    await drain(scopedLocation);
    scopedLocation.hash = '#guide/plaud';
    await drain(scopedLocation);
    assert.deepStrictEqual(runs, ['plaud'], `a normalised ${id} does not leave the dedup flag raised`);
  }
  cases += 1;
}

// navigateTo writes the hash after its awaits. An owner who leaves while a read
// is in flight -- "import another source" goes to the grid -- must not be pulled
// back by the navigation that was already on its way out.
async function runNavigateToDoesNotReassertAStaleHash() {
  const context = makeContext({ console, Promise });
  const location = new QueuedHashLocation('#guide/image');
  let releaseRead;
  const readInFlight = new Promise((resolve) => { releaseRead = resolve; });
  context.window = { location, _guidedClientItemId: 'item-1' };
  context.document = { getElementById: () => null, querySelector: () => null };
  context.currentGuideSource = 'image';
  context.currentGuidedFile = null;
  context.currentGuidedSaved = null;
  context.navigatingHash = false;
  context.loadGuidedFlow = async () => {};
  context.showProgressView = () => {};
  context.reconcileImportState = async () => { await readInFlight; };

  vm.runInContext(functionSource(workspace, 'navigateTo'), context);
  vm.runInContext(functionSource(workspace, 'showGrid'), context);
  vm.runInContext(functionSource(workspace, 'handleHashChange'), context);
  location.onhashchange = () => context.handleHashChange();

  const pending = vm.runInContext("navigateTo('progress/1700000001')", context);
  // The owner does not wait for the read: they take the way back to the grid.
  vm.runInContext('showGrid()', context);
  assert.strictEqual(location.hash, '', 'the owner is on the grid');

  releaseRead();
  await pending;
  await drain(location);

  assert.strictEqual(
    location.hash,
    '',
    'the navigation that was mid-await does not write its hash over the owner\'s'
  );
  cases += 1;
}

// The panel repaints from what was stored, not from the raw event. An importer
// event that carries null for a count it cannot answer this tick had its nulls
// dropped on the way into the store and then put straight back for the repaint,
// blanking the "4/10 items" the owner was watching. Both call sites are
// exercised: with the import's row on screen, and without it.
function runRepaintSeesTheFactsThatWereStored() {
  for (const scenario of [{ name: 'no row on screen', row: false }, { name: 'row on screen', row: true }]) {
    const guideSteps = new Element();
    const statusCell = new Element();
    const context = makeContext({ console });
    const row = {
      classList: { add() {}, remove() {} },
      dataset: {},
      querySelector: (selector) => (selector === '.status-cell' ? statusCell : null),
    };
    context.window = {
      location: { hash: '#progress/1700000075' },
      CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
    };
    context.document = {
      getElementById: (id) => (id === 'guideSteps' ? guideSteps : null),
      querySelector: () => (scenario.row ? row : null),
    };
    context.importEvents = {
      '1700000075': {
        import_id: '1700000075', event: 'status', status: 'running', stage: 'writing',
        generation: 2, items_total: 10, items_processed: 4,
      },
    };
    context.importGenerationFloor = { '1700000075': 2 };
    context.sourceMetadataByName = {};
    context.currentGuideSource = null;
    context.getImportById = () => null;
    installRealEscapeHtml(context);
    assertEscaperIsReal(context);
    context.humanStageName = (s) => s;
    context.formatElapsed = () => '0s';
    context.formatDateRange = () => '';
    context.clearPendingImport = () => {};
    context.trackPendingImport = () => {};
    context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);

    vm.runInContext(functionSource(workspace, 'formatStatValue'), context);
    vm.runInContext(functionSource(workspace, 'formatProgressStats'), context);
    vm.runInContext(functionSource(workspace, 'renderProgressStats'), context);
    vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
    vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'showProgressView'), context);
    vm.runInContext(functionSource(workspace, 'refreshInlineProgress'), context);
    vm.runInContext(functionSource(workspace, 'statusElapsedDetail'), context);
    vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'updateImportRow'), context);

    vm.runInContext("showProgressView('1700000075')", context);
    assert.ok(
      guideSteps.innerHTML.includes('4/10 items'),
      `the panel starts on the progress it was given (${scenario.name})`
    );

    // The next importer tick knows the stage but not the item counts.
    vm.runInContext(
      "updateImportRow('1700000075', { import_id: '1700000075', event: 'status', status: 'running',"
      + ' stage: \'writing\', generation: 2, items_total: null, items_processed: null })',
      context
    );

    assert.strictEqual(
      context.importEvents['1700000075'].items_total,
      10,
      `the store keeps the count the event could not answer (${scenario.name})`
    );
    assert.ok(
      guideSteps.innerHTML.includes('4/10 items'),
      `and the repaint shows what the store kept, not the nulls that were dropped (${scenario.name})`
    );
    cases += 1;
  }
}

// repeatSource puts focus on the drop area the owner is about to use. The
// re-entrant loadGuidedFlow that the stale dedup flag allowed rewrote
// #guideSteps straight afterwards, detaching the node that had just taken it --
// a real Chrome reported document.activeElement as null after "import another
// image".
async function runRepeatSourceFocusSurvivesTheQueuedHashChange() {
  const variants = [
    { name: 'guided drop area', drop: true, path: true, quick: false, expected: 'guidedDropArea' },
    { name: 'guided path input', drop: false, path: true, quick: false, expected: 'guidedPathInput' },
    { name: 'quick drop area', drop: false, path: false, quick: true, expected: 'dropArea' },
  ];

  for (const variant of variants) {
    const context = makeContext({ console, Promise });
    const location = new QueuedHashLocation('#progress/1700000000');
    const guideSteps = new Element();
    const guide = new Element();
    const doc = { activeElement: null, querySelector: () => null };
    const guideRuns = [];
    let dropArea = null;
    let pathInput = null;
    let quickDropArea = null;

    doc.getElementById = (id) => {
      if (id === 'guidedDropArea') return dropArea;
      if (id === 'guidedPathInput') return pathInput;
      if (id === 'dropArea') return quickDropArea;
      if (id === 'guideSteps') return guideSteps;
      if (id === 'importGuide' || id === 'importGrid') return guide;
      return null;
    };
    context.document = doc;
    context.window = { location, _guidedClientItemId: 'item-1' };
    context.currentGuidedFile = null;
    context.currentGuidedSaved = null;
    context.currentGuideSource = null;
    context.navigatingHash = false;
    context.importEvents = { '1700000000': { import_id: '1700000000' } };
    context.clearPendingImport = () => {};
    context.showProgressView = () => {};
    context.reconcileImportState = async () => {};
    context.loadGuidedFlow = async (name) => {
      guideRuns.push(name);
      await new Promise((resolve) => setImmediate(resolve));
      // A guide render replaces everything inside #guideSteps. Whatever was
      // focused in there is detached, and a browser takes focus off a node it
      // removes.
      if (dropArea) dropArea.detach();
      if (pathInput) pathInput.detach();
      if (quickDropArea) quickDropArea.detach();
      dropArea = variant.drop ? new FocusableElement('guidedDropArea', doc) : null;
      pathInput = variant.path ? new FocusableElement('guidedPathInput', doc) : null;
      quickDropArea = variant.quick ? new FocusableElement('dropArea', doc) : null;
    };

    vm.runInContext(functionSource(workspace, 'navigateTo'), context);
    vm.runInContext(functionSource(workspace, 'handleHashChange'), context);
    vm.runInContext(functionSource(workspace, 'repeatSource'), context);
    location.onhashchange = () => context.handleHashChange();

    await vm.runInContext("repeatSource('claude')", context);
    await drain(location);

    assert.ok(doc.activeElement, `focus does not fall to the body after the queued hashchange (${variant.name})`);
    assert.strictEqual(
      doc.activeElement.id,
      variant.expected,
      `repeatSource leaves focus on the ${variant.name}`
    );
    assert.deepStrictEqual(guideRuns, ['claude'], `the guided flow renders once (${variant.name})`);
    cases += 1;
  }
}

// authoritative means "canonical for the generation gate" and nothing else. A
// read that says running does not un-complete a completed import: with a
// completed record in hand, one reconcile on the way into a progress view was
// rewriting it to running and blanking the counts the owner had been shown.
async function runAuthoritativeRunningReadKeepsACompletedImportComplete() {
  const guideSteps = new Element();
  const context = makeContext({ console, Promise });
  context.window = {
    location: { hash: '#progress/1700000060' },
    CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
    apiJson: async () => ({
      import_id: '1700000060',
      status: 'running',
      generation: 1,
      entries_written: null,
      entities_seeded: null,
      total_files_created: null,
      duration_ms: null,
      date_range: null,
      error: null,
      error_stage: null,
    }),
  };
  context.document = {
    getElementById: (id) => (id === 'guideSteps' ? guideSteps : null),
    querySelector: () => null,
  };
  context.importEvents = {
    '1700000060': {
      import_id: '1700000060',
      event: 'completed',
      status: 'success',
      entries_written: 60,
      entities_seeded: 3,
      duration_ms: 4000,
      generation: 1,
      source_display: 'Images',
    },
  };
  context.importGenerationFloor = { '1700000060': 1 };
  context.sourceMetadataByName = {};
  context.currentGuideSource = null;
  context.getImportById = () => null;
  installRealEscapeHtml(context);
  assertEscaperIsReal(context);
  context.humanStageName = (s) => s;
  context.formatElapsed = () => '0s';
  context.renderProgressStats = () => '';
  context.formatDateRange = () => '';
  context.clearPendingImport = () => {};
  context.trackPendingImport = () => {};
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
  context.IMPORT_TERMINAL_EVENTS = new Set(['completed', 'error', 'declined']);
  context.inFlightReconcile = new Set();

  vm.runInContext(functionSource(workspace, 'formatStatValue'), context);
  vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'showProgressView'), context);
  vm.runInContext(functionSource(workspace, 'refreshInlineProgress'), context);
  vm.runInContext(functionSource(workspace, 'statusElapsedDetail'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'updateImportRow'), context);
  vm.runInContext(functionSource(workspace, 'reconcileImportState'), context);

  vm.runInContext("showProgressView('1700000060')", context);
  assert.ok(guideSteps.innerHTML.includes(IMPORT_SAVED), 'the panel opens on the completed import');
  assert.ok(
    guideSteps.innerHTML.includes('<strong>entries written:</strong> 60'),
    'and it names what the import wrote'
  );

  await vm.runInContext("reconcileImportState('1700000060')", context);

  const event = context.importEvents['1700000060'];
  assert.strictEqual(event.event, 'completed', 'a canonical running read does not un-complete a completed import');
  assert.strictEqual(event.status, 'success', 'the terminal status survives the canonical read');
  assert.strictEqual(event.entries_written, 60, 'and the counts survive with it');
  assert.ok(guideSteps.innerHTML.includes(IMPORT_SAVED), 'the open panel still reads as complete');
  assert.ok(
    guideSteps.innerHTML.includes('<strong>entries written:</strong> 60'),
    'the open panel still names the entries'
  );
  cases += 1;
}

// A read of an import that is still going carries null for everything it cannot
// answer yet. Those nulls must not land on top of facts already known.
function runRunningReadKeepsKnownFacts() {
  const context = makeContext({ console });
  context.document = { querySelector: () => null, getElementById: () => null };
  context.importEvents = {
    '1700000070': {
      import_id: '1700000070', event: 'status', status: 'running', stage: 'writing',
      entries_written: 12, generation: 2,
    },
  };
  context.importGenerationFloor = { '1700000070': 2 };
  context.refreshInlineProgress = () => {};
  context.clearPendingImport = () => {};
  context.trackPendingImport = () => {};
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);

  vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
  vm.runInContext(functionSource(workspace, 'statusElapsedDetail'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'updateImportRow'), context);

  vm.runInContext(
    "updateImportRow('1700000070', { import_id: '1700000070', event: 'status', status: 'running',"
    + ' generation: 2, entries_written: null, entities_seeded: null, date_range: null },'
    + ' { authoritative: true })',
    context
  );

  const event = context.importEvents['1700000070'];
  assert.strictEqual(event.entries_written, 12, 'an unfinished read does not blank a count it cannot answer yet');
  assert.strictEqual(event.status, 'running', 'the running read itself still lands');
  cases += 1;
}

function runImporterStatusAfterTerminalDoesNotReArmPendingTimer() {
  const calls = [];
  const context = makeContext({ console });
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
  context.IMPORT_TERMINAL_EVENTS = new Set(['completed', 'error', 'declined']);
  context.importEvents = {};
  context.clearPendingImport = (id) => calls.push(['clear', id]);
  context.trackPendingImport = (id) => calls.push(['track', id]);
  context.updateImportRow = (id, data) => {
    calls.push(['row', id, data.event]);
    context.importEvents[id] = { ...(context.importEvents[id] || {}), ...data };
  };
  context.reconcileImportState = () => {};

  vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
  vm.runInContext(functionSource(workspace, 'handleImporterEvent'), context);

  const send = (data) => {
    calls.length = 0;
    vm.runInContext(`handleImporterEvent(${JSON.stringify(data)})`, context);
    return calls.map((call) => call.join(':')).join(' ');
  };

  // 1. started(g1) -> completed(g1) -> delayed status(g1)
  assert.strictEqual(
    send({ import_id: 'i1', event: 'started', generation: 1 }),
    'track:i1 row:i1:started',
    'started tracks pending import'
  );
  assert.strictEqual(
    send({ import_id: 'i1', event: 'completed', generation: 1 }),
    'clear:i1 row:i1:completed',
    'completed clears pending import'
  );
  assert.strictEqual(
    send({ import_id: 'i1', event: 'status', generation: 1 }),
    'row:i1:status',
    'delayed status on completed import does not re-arm pending timer'
  );

  // 2. started(g2) -> status(g2) -> status(g2)
  assert.strictEqual(
    send({ import_id: 'i2', event: 'started', generation: 2 }),
    'track:i2 row:i2:started',
    'started tracks pending import for active attempt'
  );
  assert.strictEqual(
    send({ import_id: 'i2', event: 'status', generation: 2 }),
    'track:i2 row:i2:status',
    'status tracks pending import during active attempt'
  );
  assert.strictEqual(
    send({ import_id: 'i2', event: 'status', generation: 2 }),
    'track:i2 row:i2:status',
    'subsequent status keeps tracking pending import'
  );

  // 3. After held terminal at g1, status at g2 does track
  assert.strictEqual(
    send({ import_id: 'i1', event: 'status', generation: 2 }),
    'track:i1 row:i1:status',
    'status with newer generation re-arms pending timer after terminal attempt'
  );

  cases += 1;
}

// Item 43: a "check status" read is the canonical answer for an import, so it
// lands even when it carries no generation at all -- which is what the detail
// route returns for an import whose state it cannot reconstruct.
function runImporterEventsReadTheRecordAfterATerminalEvent() {
  // Which live events trigger the follow-up read: the two terminal ones, and only those.
  const calls = [];
  const context = makeContext({ console });
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
  context.IMPORT_TERMINAL_EVENTS = new Set(['completed', 'error', 'declined']);
  context.clearPendingImport = (id) => calls.push(['clear', id]);
  context.trackPendingImport = (id) => calls.push(['track', id]);
  context.updateImportRow = (id, data) => calls.push(['row', id, data.event]);
  context.reconcileImportState = (id, options) => calls.push(['reconcile', id, options && options.quiet === true]);
  vm.runInContext(functionSource(workspace, 'handleImporterEvent'), context);
  const send = (event) => {
    calls.length = 0;
    vm.runInContext(`handleImporterEvent(${JSON.stringify({ import_id: 'i1', event })})`, context);
    return calls.map((call) => call.join(':')).join(' ');
  };
  assert.strictEqual(send('started'), 'track:i1 row:i1:started', 'a start only tracks and shows the row');
  assert.strictEqual(send('status'), 'track:i1 row:i1:status', 'a progress tick reads nothing');
  assert.strictEqual(send('completed'), 'clear:i1 row:i1:completed reconcile:i1:true', 'a completion reads the record quietly');
  assert.strictEqual(send('error'), 'clear:i1 row:i1:error reconcile:i1:true', 'an error reads the record quietly');
  assert.strictEqual(send('observing'), '', 'events the page does not show are ignored');
}

async function runCompletionThenAQuietReadShowsThePartialNotice() {
  // A live "completed" event carries the counts but not the gaps. The canonical read that
  // follows must add them to the open panel, and must say nothing if it fails.
  const build = (apiJson) => {
    const guideSteps = new Element();
    const failure = new Element();
    failure.setAttribute = () => {};
    const context = makeContext({ console, Promise });
    context.window = { location: { hash: '#progress/1700000090' }, apiJson };
    context.document = {
      getElementById: (id) => (id === 'guideSteps' ? guideSteps : id === 'progressReconcileError' ? failure : null),
      querySelector: () => null,
    };
    context.importEvents = {
      '1700000090': {
        import_id: '1700000090', event: 'completed', status: 'success', generation: 1,
        entries_written: 1, entities_seeded: 0, source_type: 'document', source_display: 'document',
      },
    };
    context.importGenerationFloor = { '1700000090': 1 };
    context.sourceMetadataByName = {};
    context.currentGuideSource = 'document';
    context.getImportById = () => null;
    installRealEscapeHtml(context);
    assertEscaperIsReal(context);
    context.humanStageName = (s) => s;
    context.formatElapsed = () => '0s';
    context.renderProgressStats = () => '';
    context.formatDateRange = () => '';
    context.clearPendingImport = () => {};
    context.trackPendingImport = () => {};
    context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
    context.IMPORT_TERMINAL_EVENTS = new Set(['completed', 'error', 'declined']);
    context.inFlightReconcile = new Set();
    for (const name of ['formatStatValue', 'isTerminalState', 'bodyStateLabel', 'showProgressView', 'refreshInlineProgress', 'statusElapsedDetail', 'updateImportRow', 'reconcileImportState']) {
      vm.runInContext(functionSource(workspace, name), context);
    }
    return { context, guideSteps, failure };
  };

  const ok = build(async () => ({
    import_id: '1700000090', status: 'success', generation: 1, entries_written: 1,
    unavailable_pages: 2, has_gaps: true, unavailable_description: null,
  }));
  vm.runInContext("showProgressView('1700000090')", ok.context);
  assert.ok(!ok.guideSteps.innerHTML.includes('partially extracted'), 'the live event alone carries no gap notice');
  await vm.runInContext("reconcileImportState('1700000090', { quiet: true })", ok.context);
  assert.ok(
    ok.guideSteps.innerHTML.includes('partially extracted (2 pages unavailable)'),
    'the panel gains the partial notice once the durable record is read'
  );
  assert.ok(ok.guideSteps.innerHTML.includes(IMPORT_SAVED), 'and stays complete');

  // The producer can emit a plain error when it could not record its own completion: the
  // canonical read then says "unconfirmed", and the panel must offer "check status".
  const unconfirmed = build(async () => ({
    import_id: '1700000090', status: 'unconfirmed', generation: 1,
    error: "this import couldn't be confirmed as finished.",
  }));
  unconfirmed.context.importEvents['1700000090'] = {
    import_id: '1700000090', event: 'error', status: 'failed', generation: 1, error: 'import failed',
  };
  vm.runInContext("showProgressView('1700000090')", unconfirmed.context);
  assert.ok(!unconfirmed.guideSteps.innerHTML.includes('check status'), 'a plain error event offers no check status');
  await vm.runInContext("reconcileImportState('1700000090', { quiet: true })", unconfirmed.context);
  assert.ok(unconfirmed.guideSteps.innerHTML.includes('import unconfirmed'), 'the canonical read reclassifies it as unconfirmed');
  assert.ok(unconfirmed.guideSteps.innerHTML.includes('check status'), 'and offers check status');

  const down = build(async () => { throw new Error('offline'); });
  vm.runInContext("showProgressView('1700000090')", down.context);
  await vm.runInContext("reconcileImportState('1700000090', { quiet: true })", down.context);
  assert.ok(!down.failure.textContent, 'a failed quiet read shows no error banner');
  await vm.runInContext("reconcileImportState('1700000090')", down.context);
  assert.strictEqual(down.failure.textContent, "couldn't check status. reload to try again.", 'an asked-for read still does');
}

async function runSourceListFailureEndsInTheHistoryErrorState() {
  cases += 1;
  const replaced = [];
  const ready = [];
  const context = makeContext({
    document: { getElementById: () => null, querySelector: () => null },
    window: {
      createViewReady: () => (state) => ready.push(state),
      apiJson: () => Promise.reject(new Error('history read must not start')),
      SurfaceState: { replaceLoading: (id, state) => replaced.push({ id, state }), error: x => x, serverMessageFrom: () => '' },
      CONVEY_COPY: { RELOAD_HINT: 'hint' },
    },
    loadSourceGrid: () => Promise.reject(new Error('sources unavailable')),
    clearImportListErrors() {}, pruneImportGenerationFloor() {}, loadWaitingImports() {},
  });
  vm.runInContext(`let currentPage = 1, historyRequestGeneration = 0, loadingMoreGeneration = null;
    let historyLoading = false, currentSourceFilter = '';
    const reportImportReady = window.createViewReady('import');`, context);
  context.drawHistoryJump = () => {};
  vm.runInContext(functionSource(workspace, 'loadImports'), context);
  await context.loadImports();
  assert.strictEqual(replaced.length, 1, 'the loading state is replaced');
  assert.strictEqual(replaced[0].id, 'importListContent');
  assert.deepStrictEqual(ready, ['error'], 'the view reports an error, not a spinner');
  assert.strictEqual(vm.runInContext('historyLoading', context), false);
}

async function runCanonicalReadOutranksTheGenerationFloor() {
  const guideSteps = new Element();
  const statusCell = new Element();
  const context = makeContext({ console, Promise });
  const row = {
    classList: { add() {}, remove() {} },
    dataset: {},
    querySelector: (selector) => (selector === '.status-cell' ? statusCell : null),
  };
  context.window = {
    location: { hash: '#progress/1700000001' },
    CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
    apiJson: async () => ({
      import_id: '1700000001',
      status: 'unavailable',
      generation: null,
      unavailable_description: 'metadata could not be read',
    }),
  };
  context.document = {
    getElementById: (id) => (id === 'guideSteps' ? guideSteps : null),
    querySelector: (selector) => (selector.startsWith('tr[') ? row : null),
  };
  context.importEvents = {
    '1700000001': {
      import_id: '1700000001', event: 'status', status: 'running', stage: 'writing', generation: 1,
    },
  };
  context.importGenerationFloor = { '1700000001': 1 };
  context.sourceMetadataByName = {};
  context.currentGuideSource = null;
  context.getImportById = () => null;
  installRealEscapeHtml(context);
  assertEscaperIsReal(context);
  context.humanStageName = (s) => s;
  context.formatElapsed = () => '0s';
  context.renderProgressStats = () => '';
  context.formatDateRange = () => '';
  context.clearPendingImport = () => {};
  context.trackPendingImport = () => {};
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
  context.IMPORT_TERMINAL_EVENTS = new Set(['completed', 'error', 'declined']);
  context.inFlightReconcile = new Set();

  vm.runInContext(functionSource(workspace, 'formatStatValue'), context);
  vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'showProgressView'), context);
  vm.runInContext(functionSource(workspace, 'refreshInlineProgress'), context);
  vm.runInContext(functionSource(workspace, 'statusElapsedDetail'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'updateImportRow'), context);
  vm.runInContext(functionSource(workspace, 'reconcileImportState'), context);

  await vm.runInContext("reconcileImportState('1700000001')", context);

  assert.ok(
    statusCell.innerHTML.includes('<span class="import-status unavailable">status unavailable</span>'),
    'the row goes from running to unavailable on the canonical read'
  );
  assert.ok(!statusCell.innerHTML.includes('import-status running'), 'and stops claiming to be running');
  assert.ok(
    guideSteps.innerHTML.includes('import status unavailable'),
    'the open panel says the status is unavailable'
  );
  assert.ok(
    !guideSteps.innerHTML.includes('metadata could not be read'),
    'and states it in our words rather than repeating the server description'
  );
  assert.strictEqual(
    context.importGenerationFloor['1700000001'],
    1,
    'a read with no generation does not move the generation floor'
  );
  cases += 1;
}

// A read that says an older import has no status ends whatever the page thought
// it was doing, and says nothing in its place.
async function runReadWithNoStatusEndsTheRow() {
  const statusCell = new Element();
  const cleared = [];
  const tracked = [];
  const context = makeContext({ console, Promise });
  const row = { classList: { add() {}, remove() {}, contains: () => false }, dataset: {}, querySelector: (selector) => (selector === '.status-cell' ? statusCell : null) };
  context.window = { location: { hash: '' }, apiJson: async () => ({ import_id: '1700000001', status: null }) };
  context.document = { getElementById: () => null, querySelector: (selector) => (selector.startsWith('tr[') ? row : null) };
  context.importEvents = { '1700000001': { import_id: '1700000001', event: 'status', status: 'running', stalled: true } };
  context.importGenerationFloor = {};
  context.sourceMetadataByName = {};
  context.clearPendingImport = id => cleared.push(id);
  context.trackPendingImport = id => tracked.push(id);
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
  context.IMPORT_TERMINAL_EVENTS = new Set(['completed', 'error', 'declined']);
  context.inFlightReconcile = new Set();
  installRealEscapeHtml(context);
  statusCell.innerHTML = '<span class="import-status running">reading</span>';
  for (const name of ['isTerminalState', 'refreshInlineProgress', 'statusElapsedDetail', 'bodyStateLabel', 'updateImportRow', 'reconcileImportState']) {
    vm.runInContext(functionSource(workspace, name), context);
  }
  await vm.runInContext("reconcileImportState('1700000001')", context);
  assert.strictEqual(statusCell.innerHTML, '', 'the row says nothing about its status');
  assert.deepStrictEqual([cleared, tracked], [['1700000001'], []], 'and it is not waited for');
  assert.strictEqual(context.importEvents['1700000001'].event, 'ended');
  cases += 1;
}

// isTerminalState is what the terminal guard reads, so a state missing from it
// is a state a later running update can overwrite. unconfirmed and unavailable
// are ends of the road as much as completed and failed are.
function runTerminalStateCoversEveryEndState() {
  const context = makeContext({ console });
  context.document = { querySelector: () => null, getElementById: () => null };
  context.refreshInlineProgress = () => {};
  context.clearPendingImport = () => {};
  context.trackPendingImport = () => {};
  context.importGenerationFloor = {};
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
  vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
  vm.runInContext(functionSource(workspace, 'statusElapsedDetail'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'updateImportRow'), context);

  for (const state of ['completed', 'success', 'failed', 'error', 'unconfirmed', 'unavailable', 'ended']) {
    assert.strictEqual(
      vm.runInContext(`isTerminalState(${JSON.stringify(state)})`, context),
      true,
      `${state} is an end state`
    );
  }
  for (const state of ['running', 'started', 'status', 'pending', undefined]) {
    assert.strictEqual(
      vm.runInContext(`isTerminalState(${JSON.stringify(state)})`, context),
      false,
      `${state} is not an end state`
    );
  }

  // And the guard reads it: a status-only unconfirmed answer is terminal, so it
  // lands on a completed record instead of being turned away as a downgrade.
  context.importEvents = {
    '1700000085': { import_id: '1700000085', event: 'completed', status: 'success', entries_written: 60 },
  };
  vm.runInContext(
    "updateImportRow('1700000085', { import_id: '1700000085', status: 'unconfirmed', entries_written: null })",
    context
  );
  assert.strictEqual(
    context.importEvents['1700000085'].status,
    'unconfirmed',
    'an unconfirmed answer is terminal, so it is allowed to land on a terminal record'
  );
  cases += 1;
}

// The floor is the memory that survives a record without a generation on it --
// the one startGuidedImport writes when an import starts. If nothing raises it,
// a delayed event from an older run walks straight back in.
function runGenerationFloorIsRaisedByEveryEvent() {
  const context = makeContext({ console });
  context.document = { querySelector: () => null, getElementById: () => null };
  context.importEvents = {};
  context.importGenerationFloor = {};
  context.refreshInlineProgress = () => {};
  context.clearPendingImport = () => {};
  context.trackPendingImport = () => {};
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
  vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
  vm.runInContext(functionSource(workspace, 'statusElapsedDetail'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'updateImportRow'), context);

  vm.runInContext(
    "updateImportRow('1700000086', { import_id: '1700000086', event: 'status', status: 'running',"
    + " stage: 'writing', generation: 3 })",
    context
  );
  assert.strictEqual(context.importGenerationFloor['1700000086'], 3, 'an event raises the floor to its generation');

  // startGuidedImport writes a record with no generation on it. The floor is
  // the only thing that still knows a generation 3 has been seen.
  context.importEvents['1700000086'] = {
    import_id: '1700000086', event: 'started', stage: 'initialization',
  };
  vm.runInContext(
    "updateImportRow('1700000086', { import_id: '1700000086', event: 'completed', status: 'success',"
    + ' generation: 2, entries_written: 999 })',
    context
  );
  assert.strictEqual(
    context.importEvents['1700000086'].event,
    'started',
    'a delayed event from an older generation is turned away by the floor alone'
  );
  assert.strictEqual(
    context.importEvents['1700000086'].entries_written,
    undefined,
    'and it brings none of its facts with it'
  );
  cases += 1;
}

// One payload, every attribute and text node an import writes from server- or
// URL-derived text. Each of these was an escape nothing would have noticed the
// loss of.
function runEveryOwnerSinkEscapes() {
  // --- the progress panel: failed error text, stalled import id ---
  const guideSteps = new Element();
  const panelContext = makeContext({ console });
  panelContext.document = { getElementById: (id) => (id === 'guideSteps' ? guideSteps : null) };
  panelContext.window = {
    location: { hash: `#progress/${ESCAPE_PAYLOAD}` },
    CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
  };
  panelContext.sourceMetadataByName = {};
  panelContext.currentGuideSource = null;
  panelContext.importEvents = {};
  panelContext.getImportById = () => null;
  installRealEscapeHtml(panelContext);
  assertEscaperIsReal(panelContext);
  panelContext.humanStageName = (s) => s;
  panelContext.formatElapsed = () => '0s';
  panelContext.renderProgressStats = () => '';
  panelContext.formatDateRange = () => '';
  vm.runInContext(functionSource(workspace, 'formatStatValue'), panelContext);
  vm.runInContext(functionSource(workspace, 'showProgressView'), panelContext);

  vm.runInContext(
    `showProgressView('1700000087', { import_id: '1700000087', event: 'error', status: 'failed',`
    + ` error: ${JSON.stringify(ESCAPE_PAYLOAD)} })`,
    panelContext
  );
  assert.ok(
    guideSteps.innerHTML.includes(ESCAPED_PAYLOAD),
    'the failed panel escapes the error it was handed'
  );
  assert.ok(!guideSteps.innerHTML.includes('<b>'), 'and no payload markup reaches the failed panel');

  vm.runInContext(
    `showProgressView(${JSON.stringify(ESCAPE_PAYLOAD)}, { import_id: ${JSON.stringify(ESCAPE_PAYLOAD)},`
    + ' stalled: true })',
    panelContext
  );
  assert.ok(
    guideSteps.innerHTML.includes(`<strong>import id:</strong> ${ESCAPED_PAYLOAD}`),
    'the stalled panel escapes the import id'
  );
  assert.ok(!guideSteps.innerHTML.includes('<b>'), 'and no payload markup reaches the stalled panel');

  // --- the live row: started stage, status detail, error detail, gap chip ---
  const statusCell = new Element();
  const rowContext = makeContext({ console });
  const row = {
    classList: { add() {}, remove() {} },
    dataset: {},
    querySelector: (selector) => (selector === '.status-cell' ? statusCell : null),
  };
  rowContext.document = { querySelector: () => row, getElementById: () => null };
  rowContext.window = { location: { hash: '' } };
  rowContext.importEvents = {};
  rowContext.importGenerationFloor = {};
  rowContext.sourceMetadataByName = {};
  rowContext.refreshInlineProgress = () => {};
  rowContext.clearPendingImport = () => {};
  rowContext.trackPendingImport = () => {};
  rowContext.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
  installRealEscapeHtml(rowContext);
  assertEscaperIsReal(rowContext);
  vm.runInContext(`const STAGE_NAMES = ${arrowBody(workspace, 'const STAGE_NAMES =')};`, rowContext);
  for (const name of [
    'capitalizeStage', 'humanStageName', 'formatElapsed', 'formatProgressStats',
    'renderSourceDisplay', 'formatImportStats', 'isTerminalState', 'statusElapsedDetail', 'bodyStateLabel', 'updateImportRow',
  ]) {
    vm.runInContext(functionSource(workspace, name), rowContext);
  }

  vm.runInContext(
    `updateImportRow('r1', { import_id: 'r1', event: 'started', stage: ${JSON.stringify(ESCAPE_PAYLOAD)} })`,
    rowContext
  );
  assert.ok(!statusCell.innerHTML.includes('<b>'), 'the started row never leaks raw markup from an unknown stage');
  assert.ok(!statusCell.innerHTML.includes('&lt;b&gt;'), 'unknown wire stages map to owner words instead of echoing raw tokens');
  vm.runInContext(
    `updateImportRow('r1', { import_id: 'r1', event: 'started', stage: 'importing', source_display: ${JSON.stringify(ESCAPE_PAYLOAD)} })`,
    rowContext
  );
  assert.ok(!statusCell.innerHTML.includes('<b>'), 'the started row escapes its source display name');
  assert.ok(statusCell.innerHTML.includes('&lt;b&gt;'), 'and renders it as text');

  vm.runInContext(
    `updateImportRow('r2', { import_id: 'r2', event: 'status', stage: 'writing', items_total: 2,`
    + ` items_processed: 1, earliest_date: ${JSON.stringify(ESCAPE_PAYLOAD)} })`,
    rowContext
  );
  assert.ok(!statusCell.innerHTML.includes('<b>'), 'the status row escapes its progress detail');
  assert.ok(statusCell.innerHTML.includes('&lt;b&gt;'), 'and renders the detail as text');

  // An Apple Health import's end is labelled by its own state, not "failed".
  rowContext.loadImports = () => {};
  vm.runInContext(
    "updateImportRow('a9', { import_id: 'a9', event: 'error', stage: 'stopped', error: 'it stopped before it finished.' })",
    rowContext
  );
  assert.ok(statusCell.innerHTML.includes('>stopped<') && !statusCell.innerHTML.includes('>failed<'), statusCell.innerHTML);
  vm.runInContext(
    `updateImportRow('r3', { import_id: 'r3', event: 'error', error: ${JSON.stringify(ESCAPE_PAYLOAD)} })`,
    rowContext
  );
  assert.ok(!statusCell.innerHTML.includes('<b>'), 'the error row escapes the error text');
  assert.ok(statusCell.innerHTML.includes('&lt;b&gt;'), 'and renders the error as text');

  vm.runInContext(
    "updateImportRow('r4', { import_id: 'r4', event: 'status', status: 'running', stage: 'writing', has_gaps: true })",
    rowContext
  );
  assert.ok(
    statusCell.innerHTML.includes('contains gaps'),
    'a live row that reports gaps still shows the chip that says so'
  );

  // --- the history table: row error detail, source cell, filter options ---
  const historyContext = makeContext({ console });
  vm.runInContext([
    "const window = { JournalI18n: __journalCopy, createViewReady: () => () => {},",
    "  JournalFormat: { timestamp: () => '2026-07-22, 7:30 PM', day: (value) => value },",
    "};",
    "const sourceIconSvgByName = {};",
    "const sourceMetadataByName = {};",
    "let currentSourceFilter = '';",
    `let importSourceOptions = [${JSON.stringify(ESCAPE_PAYLOAD)}];`,
    `let importsCache = [{ timestamp: 'h0', source_type: ${JSON.stringify(ESCAPE_PAYLOAD)}, source_display: ${JSON.stringify(ESCAPE_PAYLOAD)} }];`,
    'const IMPORT_DELETE_COPY = createImportDeleteCopy();',
    'const importPick = { on: false, ids: new Set(), notes: new Map() };',
  ].join('\n'), historyContext);
  installRealEscapeHtml(historyContext);
  assertEscaperIsReal(historyContext);
  for (const name of [
    'capitalizeStage', 'renderSourceDisplay', 'formatImportStats', 'sourceLabel', 'bodyStateLabel', 'renderImportRow',
    'sourceFilterOptionsHtml', 'buildHistoryHeader',
  ]) {
    vm.runInContext(functionSource(workspace, name), historyContext);
  }

  const failedRowHtml = vm.runInContext(
    `renderImportRow({ timestamp: 'h1', status: 'failed', imported_at: 1700000000,`
    + ` error: ${JSON.stringify(ESCAPE_PAYLOAD)}, error_stage: ${JSON.stringify(ESCAPE_PAYLOAD)} })`,
    historyContext
  );
  assert.ok(!failedRowHtml.includes('<b>'), 'the history row escapes the error it reports');
  assert.ok(failedRowHtml.includes('&lt;b&gt;'), 'and renders it as text');

  const sourceHtml = vm.runInContext(
    `renderSourceDisplay('plaud', ${JSON.stringify(ESCAPE_PAYLOAD)})`,
    historyContext
  );
  assert.ok(sourceHtml.includes(ESCAPED_PAYLOAD), 'the source cell escapes its display text');
  assert.ok(!sourceHtml.includes('<b>'), 'and no payload markup reaches the source cell');

  const headerHtml = vm.runInContext('buildHistoryHeader(1, 1)', historyContext);
  assert.ok(
    headerHtml.includes(`<option value="${ESCAPED_PAYLOAD}"`),
    'the source filter escapes the option value'
  );
  assert.ok(!headerHtml.includes('<b>'), 'and no payload markup reaches the filter');

  vm.runInContext(
    "importSourceOptions = ['audio', 'text', 'image']; importsCache = [{ source_type: 'audio', source_display: 'audio' }, { source_type: 'text', source_display: 'Text' },"
    + " { source_type: 'audio', source_display: 'audio' }];",
    historyContext
  );
  const filterHtml = vm.runInContext('sourceFilterOptionsHtml()', historyContext);
  const offered = [...filterHtml.matchAll(/<option value="([^"]*)"/g)].map((match) => match[1]);
  assert.deepStrictEqual(
    offered.filter(Boolean).sort(),
    ['audio', 'image', 'text'],
    'the source filter includes whole-history sources absent from the loaded page'
  );
  cases += 1;
}

// What a detail page says under a label of its details, and what it shows
// before them.
const factOf = (html, label) => (new RegExp(`<dt>${label}</dt><dd[^>]*>([^<]*)</dd>`).exec(html) || [])[1];
const aboveDetails = (html) => html.slice(0, html.indexOf('class="drawer"'));

// A clean success owes the owner nothing about failures. kvRow rendered a dash
// for every absent key, so a finished import listed "failed at -", "error -" and
// five more lines of things that had not happened.
function runDetailDropsFactsThatDoNotApply() {
  const ImportDetail = loadImportDetailModule();

  const cleanSuccess = {
    status: 'success',
    import_json: {
      original_filename: 'note.pdf',
      file_size: 2048,
      mime_type: 'application/pdf',
      upload_datetime: '2026-07-06T12:09:03',
      detected_timestamp: '20260706_120903',
      user_timestamp: '20260706_120903',
      setting: 'lunch with joe',
    },
    imported_json: {
      source_display: 'Images',
      target_day: '20260706',
      date_range: ['20260706', '20260706'],
      entries_written: 60,
      entities_seeded: 3,
      total_files_created: 61,
    },
    finished_at: '2026-07-06T12:19:03',
    duration_ms: 600000,
  };
  const successHtml = ImportDetail.renderDetail(cleanSuccess);
  assert.ok(aboveDetails(successHtml).includes('href="#content"'), 'a completed import can lead to its imported content');
  assert.ok(aboveDetails(successHtml).includes('href="/app/memories/20260706"'), 'and to its day');
  assert.ok(!successHtml.includes('no turn times found'), 'an import not marked untimed says nothing about times');
  const untimedHtml = ImportDetail.renderDetail({ ...cleanSuccess, untimed_transcript: true });
  assert.ok(
    untimedHtml.includes('no turn times found in this file, so it landed as one segment at the import&#39;s start time')
      && untimedHtml.includes('href="https://support.solstone.app/#report=v1&amp;app=import&amp;state=transcript%20times%20not%20recognized"'),
    'an untimed text import says so and links where to ask for its layout'
  );
  for (const label of ['unavailable description', 'unavailable pages', 'failed at', 'failed stage', 'error']) {
    assert.ok(!successHtml.includes(`<dt>${label}</dt>`), `a clean success says nothing about "${label}"`);
  }
  assert.ok(!successHtml.includes('<dd>—</dd>'), 'a clean success renders no dashes at all');
  assert.ok(successHtml.includes('<dt>entries</dt><dd>60 entries</dd>'), 'the facts it does have are still rendered');
  assert.ok(
    factOf(successHtml, 'completed at').includes('12:19') && !successHtml.includes('12:19:03'),
    'a completed import says when it finished, from the time the route sends, without its seconds'
  );
  assert.ok(successHtml.includes('10 minutes'), 'and how long it took');

  const canonicalSourceHtml = ImportDetail.renderDetail({
    ...cleanSuccess,
    source_type: 'image',
    source_display: 'image',
  });
  assert.ok(
    canonicalSourceHtml.includes('<dt>source</dt><dd>image</dd>'),
    'the detail uses the route’s canonical source name'
  );
  assert.ok(
    !canonicalSourceHtml.includes('<dt>source</dt><dd>Images</dd>'),
    'the raw import metadata cannot override the canonical source name'
  );

  const collisionHtml = ImportDetail.renderDetail({
    status: 'success',
    target_day: '20260706',
    import_json: {},
    imported_json: null,
    principal_collision: { target_name: 'Ada', source_name: 'Ada Lovelace' },
    merge_summary: { segments_copied: 4, segments_skipped: 1, entities_created: 2 },
  });
  assert.ok(
    aboveDetails(collisionHtml).includes('import-collision-callout') && aboveDetails(collisionHtml).includes('Ada Lovelace'),
    'a journal archive that names a different owner shows the identity warning'
  );
  assert.ok(
    aboveDetails(collisionHtml).includes('4 copied'),
    'a journal archive merge shows what it copied'
  );
  assert.ok(
    ImportDetail.renderDetail({
      status: 'success', target_day: '20260706', import_json: {}, imported_json: null,
      merge_summary: { imports_copied: 1, imports_skipped: 2 },
    }).includes('1 copied · 2 skipped'),
    'the imports row counts its own copied and skipped'
  );
  const zoneLineHtml = (hours) => ImportDetail.renderDetail({
    status: 'success',
    target_day: '20260706',
    import_json: {},
    imported_json: null,
    merge_summary: {
      segments_copied: 1,
      body_zones_differ: [{ source: 'Oura', hours }],
    },
  });
  assert.ok(zoneLineHtml(0).includes('less than an hour of Oura may show at the wrong time: it was'));
  assert.ok(zoneLineHtml(1).includes('1 hour of Oura may show at the wrong time: it was'));
  assert.ok(zoneLineHtml(3).includes('3 hours of Oura may show at the wrong time: they were'));
  const hiddenDaysHtml = (days) => ImportDetail.renderDetail({
    status: 'success',
    target_day: '20260706',
    import_json: {},
    imported_json: null,
    merge_summary: { segments_copied: 1, body_days_hidden: days },
  });
  const hiddenLines = (html) => html.split('data-copy-key="body_days_hidden"').length - 1;
  assert.strictEqual(hiddenLines(hiddenDaysHtml(2)), 1, 'a merge that brought hidden days says so once');
  assert.strictEqual(hiddenLines(hiddenDaysHtml(0)), 0, 'a merge that brought none says nothing');
  const stagedCollisionHtml = ImportDetail.renderDetail({
    status: 'success',
    target_day: '20260706',
    import_json: {},
    imported_json: null,
    principal_collision: { target_name: 'Ada', source_name: 'Ada Lovelace', staged: true },
    merge_summary: { segments_copied: 4, segments_skipped: 1, entities_created: 2 },
  });
  const calloutOf = (html) => html.slice(html.indexOf('import-collision-callout'));
  assert.ok(
    stagedCollisionHtml.includes('import-collision-callout') && stagedCollisionHtml.includes('Ada Lovelace'),
    'a staged owner claim shows the identity warning'
  );
  assert.notStrictEqual(
    calloutOf(stagedCollisionHtml),
    calloutOf(collisionHtml),
    'a staged owner claim does not say the other person came in as an entity'
  );

  for (const status of ['failed', 'unconfirmed', 'unavailable', 'running', 'pending']) {
    const html = ImportDetail.renderDetail({
      status,
      target_day: '20260706',
      import_json: {},
      imported_json: { target_day: '20260706' },
    });
    assert.ok(html.includes('class="drawer" data-open="false"'), `${status} has its details, closed`);
    assert.ok(!html.includes('href="#content"'), `${status} does not link to unsettled imported content`);
  }

  const successWithoutCounts = {
    status: 'success',
    import_json: { original_filename: 'note.pdf' },
    imported_json: {},
    finished_at: '2026-07-06T12:19:03',
  };
  const sparseHtml = ImportDetail.renderDetail(successWithoutCounts);
  assert.ok(
    sparseHtml.includes('<dt>entries</dt><dd>—</dd>'),
    'a count the status makes meaningful renders the dash: the blank is the answer'
  );
  assert.ok(!sparseHtml.includes('<dt>mime type</dt>'), 'a fact the upload never recorded is still dropped');
  assert.ok(!sparseHtml.includes('<dt>failed at</dt>'), 'and a success still says nothing about failing');

  const unavailableHtml = ImportDetail.renderDetail({ status: 'unavailable', import_json: {}, imported_json: {} });
  for (const label of ['entries', 'entities', 'files']) {
    assert.ok(
      unavailableHtml.includes(`<dt>${label}</dt><dd>—</dd>`),
      `an unavailable import shows the ${label} it cannot account for`
    );
  }
  for (const label of ['failed at', 'failed stage', 'mime type', 'file size', 'setting', 'unavailable pages']) {
    assert.ok(!unavailableHtml.includes(`<dt>${label}</dt>`), `and nothing about "${label}"`);
  }

  // An older import that says when it finished and not how: no status, no
  // warning, and still when it finished.
  const older = {
    timestamp: '20251121_155204', status: null, saved_start: { state: 'unknown', active: false },
    finished_at: '2025-11-21T15:53:10', deletable: true,
    import_json: { original_filename: 'notes.txt' }, imported_json: { source_type: 'text', entries_written: 3 },
  };
  assert.strictEqual(ImportDetail.deriveStatus(older).status, '', 'no status is made up for it');
  assert.ok(!ImportDetail.renderMeta(older).includes('status-badge'), 'its page has no status badge');
  const olderHtml = ImportDetail.renderDetail(older);
  assert.ok(!olderHtml.includes('data-import-status-note'), 'and no line about one');
  assert.ok(ImportDetail.renderMeta(older).includes('3 entries'), 'what came in is still said');
  assert.ok(!olderHtml.includes('data-import-outcome-card'), 'its page has no warning');
  assert.ok(!olderHtml.includes('data-saved-start-slot'), 'and offers no start');
  assert.ok(/<p class="drawer-provenance"[^>]*>processed [^<]*3:53/.test(olderHtml), 'its page still says when it finished');
  assert.ok(olderHtml.includes('data-import-delete="20251121_155204"'), 'and it can be deleted');

  // The provenance line names only what the record proves. It used to close every
  // import's drawer on "nothing left this machine", a custody claim the drawer
  // cannot back: importing a document calls a model, and which model answers is
  // one journal-wide setting the drawer never sees. With the clause gone, a record
  // with neither a time nor a source has nothing to say and must render no line,
  // rather than an empty paragraph.
  for (const [name, html] of [
    ['a clean success', successHtml],
    ['a sparse success', sparseHtml],
    ['an unavailable import', unavailableHtml],
  ]) {
    assert.ok(!html.includes('left this machine'), `${name} makes no claim about where the data went`);
  }
  assert.ok(!/>processed /.test(successHtml), 'a finish that has its own row is not said again');
  assert.ok(
    !unavailableHtml.includes('drawer-provenance'),
    'a record with no time and no source renders no empty provenance line'
  );

  const failedHtml = ImportDetail.renderDetail({
    status: 'failed', import_json: {}, imported_json: {}, error: 'disk full',
  });
  const failedAtHtml = ImportDetail.renderDetail({
    status: 'failed', import_json: {}, imported_json: {}, error: 'disk full', finished_at: '2026-07-06T12:19:03',
  });
  assert.ok(factOf(failedAtHtml, 'failed at').includes('12:19'), 'a failure says when it failed');
  assert.ok(!failedAtHtml.includes('<dt>completed at</dt>'), 'and never that it completed');
  assert.ok(failedHtml.includes('<dt>error</dt><dd>disk full</dd>'), 'a failure names its error');
  assert.ok(/<dt>failed at<\/dt><dd[^>]*>—<\/dd>/.test(failedHtml), 'and owes the owner the time, even unknown');
  assert.ok(!failedHtml.includes('<dt>entries</dt>'), 'a failure does not report counts it never produced');

  const highlightsHtml = ImportDetail.renderDetail({
    status: 'unconfirmed',
    import_json: {},
    imported_json: {},
    staged_entities: {
      rows: [
        { source_id: 'ent-1', source_name: 'Qxj<vpl&mzt', staging_path: 'entities/qxjvplmzt.json' },
        { source_id: 'ent-1', source_name: 'Qxjvplmzt-2', staging_path: 'entities/qxj<vpl&mzt-2.json' },
      ],
      omitted: 3,
    },
    principal_collision: {
      target_name: 'TargetPerson',
      source_name: 'SourcePerson',
      staged: true,
    },
  });
  assert.ok(
    highlightsHtml.includes('<span class="drawer-evidence-title">Qxj&lt;vpl&amp;mzt</span>'),
    'merge evidence names the escaped source'
  );
  assert.ok(
    highlightsHtml.includes('<span class="drawer-evidence-title">Qxjvplmzt-2</span>'),
    'merge evidence names the second row'
  );
  assert.ok(
    highlightsHtml.includes('<code>entities/qxjvplmzt.json</code>'),
    'merge evidence includes staging path'
  );
  assert.ok(
    highlightsHtml.includes('<code>entities/qxj&lt;vpl&amp;mzt-2.json</code>'),
    'merge evidence includes escaped staging path'
  );
  assert.ok(
    !highlightsHtml.includes('→') && !highlightsHtml.includes(' &gt; '),
    'no arrow used as an arrow between names'
  );
  assert.ok(
    !highlightsHtml.includes('completed at'),
    'an unconfirmed import does not say completed at'
  );
  assert.ok(
    highlightsHtml.includes('import-collision-callout'),
    'collision callout is present when principal collision is staged'
  );
  assert.ok(
    highlightsHtml.includes('data-omitted="3"'),
    'omitted count is set as data attribute'
  );

  assert.ok(
    ImportDetail.kvRow('status', ESCAPE_PAYLOAD).includes(`<dd>${ESCAPED_PAYLOAD}</dd>`),
    'the detail rows escape what they render'
  );
  cases += 1;
}

function runLoadErrorsAreShown() {
  const loadMoreError = new Element();
  const table = {
    parentNode: {
      insertBefore(element) {
        loadMoreError.innerHTML = element.innerHTML;
      },
      appendChild(element) {
        loadMoreError.innerHTML = element.innerHTML;
      },
    },
  };
  const context = makeContext({ console, Error, Promise });
  context.window = {
    CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
    SurfaceState: { serverMessageFrom: (err) => err?.serverMessage || err?.message || '' },
    apiJson: () => Promise.reject(new Error('network unavailable')),
  };
  context.document = {
    querySelector: (selector) => (selector === '.import-table' ? table : null),
    getElementById: (id) => (id === 'importLoadMoreError' ? null : null),
    createElement: () => new Element(),
  };
  context.importDetailTimestamp = 'import-1';
  context.importDetailRequest = 0;
  context.showImportOriginals = () => {};
  context.titleImportDetail = () => {};
  installRealEscapeHtml(context);
  assertEscaperIsReal(context);
  vm.runInContext(functionSource(workspace, 'renderLoadMoreError'), context);
  const fullWorkspace = fs.readFileSync(path.join(crateDir, 'assets/workspace.html'), 'utf8');
  vm.runInContext(functionSource(fullWorkspace, 'loadImportDetail'), context);

  vm.runInContext("renderLoadMoreError(new Error('network unavailable'))", context);
  assert.ok(loadMoreError.innerHTML.includes('reload to try again.'), 'the load-more failure offers the reload hint');
  assert.ok(loadMoreError.innerHTML.includes('network unavailable'), 'the load-more failure carries the error message');

  const importMeta = new Element();
  const overview = new Element();
  let headingFocused = false;
  const heading = { setAttribute() {}, focus() { headingFocused = true; } };
  overview.querySelector = () => null;
  context.document.getElementById = (id) => {
    if (id === 'importMeta') return importMeta;
    if (id === 'overviewContent') return overview;
    if (id === 'importDetailHeading') return heading;
    return null;
  };
  vm.runInContext('loadImportDetail()', context);
  return new Promise((resolve) => setImmediate(resolve)).then(async () => {
    assert.ok(importMeta.innerHTML.includes('surface-state-refresh-error'), 'the detail failure renders an error state');
    assert.ok(importMeta.innerHTML.includes('network unavailable'), 'the detail failure carries the error message');
    cases += 1;

    const retained = '<div>read-only status recovery</div>';
    overview.innerHTML = retained;
    overview.querySelector = () => ({ contains: () => false });
    await assert.rejects(vm.runInContext('loadImportDetail(true)', context));
    assert.strictEqual(overview.innerHTML, retained, 'failed status reads keep the recovery surface');
    cases += 1;

    const replies = [];
    const applied = [];
    context.window.apiJson = () => new Promise(resolve => replies.push(resolve));
    context.window.ImportDetail = {
      renderMeta: () => '', renderDetail: data => {
        applied.push(data.state); overview.querySelector = () => null; return '';
      },
      mountSavedStart: () => {},
    };
    overview.querySelector = () => ({ contains: () => true });
    const earlier = vm.runInContext('loadImportDetail()', context);
    const newer = vm.runInContext('loadImportDetail()', context);
    replies[1]({ state: 'consumed' }); await newer;
    replies[0]({ state: 'eligible' }); await earlier;
    assert.deepStrictEqual(applied, ['consumed'], 'out-of-order reads cannot restore earlier eligibility');
    assert.ok(headingFocused, 'accepted Start places focus at the detail heading when actions disappear');
    cases += 1;
  });
}

// The page is about the file: its name, or its source's when the name is made
// up, then when it came in and how much, as far as that is known.
function runDetailLeadsWithTheFileAndWhatCameIn() {
  const ImportDetail = loadImportDetailModule();
  const named = (name, extra = {}) => ImportDetail.titleOf({ import_json: { original_filename: name }, ...extra }, 'SOURCE');
  assert.strictEqual(named('notes.txt'), 'notes.txt');
  assert.strictEqual(named('two words'), 'two words', 'a folder has no ending');
  for (const made of ['', null, 'paste.txt', '20260706_120903.txt', '6f9619ff-8b86-d011-b42d-00c04fc964ff.jpg']) {
    assert.strictEqual(named(made), 'SOURCE', `${made} says nothing about the file`);
  }
  assert.strictEqual(named(null, { imported_json: { source_display: 'older.pdf' } }), 'older.pdf', 'where an older import kept it');
  assert.strictEqual(ImportDetail.titleOf({ import_json: null }), '', 'neither is known');

  const base = { imported_at: 1783354143.5, import_json: { original_filename: 'notes.txt', file_size: 2048 }, imported_json: {} };
  const line = (extra) => ImportDetail.renderMeta({ ...base, ...extra });
  const finished = line({ status: 'success', entries_written: 1200, entities_seeded: 0, total_files_created: 7 });
  assert.ok(finished.includes(`at ${new Date(1783354143500).toISOString()}`), 'the time its row in the history has');
  assert.ok(finished.includes('1,200 entries'));
  assert.ok(!finished.includes('entities') && !finished.includes('7 files'), 'none, and the files the entries are in, are left out');
  assert.ok(!finished.includes('notes.txt') && !finished.includes('KB'), 'the title has the name, the details the size');
  assert.ok(line({ status: 'success', total_files_created: 1 }).includes('1 file'), 'files when entries are not known');
  assert.ok(line({ status: 'success', entries_written: 0 }).includes('0 entries'), 'a finished import that brought nothing says so');
  assert.ok(line({ status: 'success', saved: 4 }).includes('4 parts saved'));
  for (const status of ['pending', 'running', 'failed', 'unconfirmed', 'unavailable']) {
    const html = line({ status, entries_written: status === 'failed' ? 0 : null, entities_seeded: 0, total_files_created: null });
    assert.ok(!/\d (?:entries|entities|files)/.test(html), `${status}: what is not known is not said to be none`);
  }

  // The details: sizes as other views write them, and one moment once.
  const page = (importJson, extra = {}) => ImportDetail.renderDetail({ ...base, ...extra, status: 'success', import_json: { ...base.import_json, ...importJson } });
  assert.strictEqual(factOf(page({}), 'file size'), '2 KB');
  assert.strictEqual(factOf(page({ file_size: 0 }), 'file size'), '0 B');
  assert.strictEqual(factOf(page({ file_size: 5_300_000 }), 'file size'), '5.3 MB');
  assert.strictEqual(factOf(page({ file_size: 2_500_000_000 }), 'file size'), '2.5 GB');
  assert.strictEqual(factOf(page({}), 'original file'), undefined, 'the title has it');
  assert.strictEqual(factOf(page({ original_filename: 'paste.txt' }), 'original file'), 'paste.txt', 'unless it is made up');
  const labels = ['uploaded at', 'detected time', 'import time'];
  const same = { detected_timestamp: '20260706_120903', user_timestamp: '20260706_120955' };
  const shown = (html) => labels.filter((label) => factOf(html, label) !== undefined);
  assert.deepStrictEqual(shown(page({ upload_datetime: '2026-07-06T12:09:03', ...same }, { imported_at: null })), [], 'the line has it');
  assert.deepStrictEqual(shown(page({ upload_datetime: '2026-07-06T12:09:03', ...same })), ['uploaded at'], 'one label for one moment');
  assert.deepStrictEqual(shown(page({ upload_datetime: '2026-07-06T12:09:03', detected_timestamp: '20250101_080000', user_timestamp: '20240101_080000' })), labels);
  assert.ok(factOf(page({ detected_timestamp: '20250101_080500' }), 'detected time').includes('2025'), 'another year is said');

  // What the owner must know is never inside the closed part.
  const above = (data) => aboveDetails(ImportDetail.renderDetail({ ...base, ...data }));
  assert.ok(above({ status: 'failed', error: 'disk full' }).includes('disk full'));
  assert.ok(above({ status: 'pending', saved_start: { state: 'unknown', active: false } }).includes('data-import-status-note'));
  assert.ok(above({ status: 'success', summary_errors: ['one segment was left out'] }).includes('one segment was left out'));
  assert.ok(above({ status: 'success', has_gaps: true }).includes('data-import-gap'));
  assert.strictEqual(above({ status: 'success', has_gaps: true, unavailable_pages: 2 }).split('data-import-gap').length, 2, 'the gap is said once');
  assert.ok(!above({ status: 'success' }).includes('import-leads-card'), 'nothing to say draws no empty card');

  // A recording that came in without some of its parts: which ones, where to look, and why.
  const reason = 'Invalid data found <when> processing input';
  const missing = (recording, at, start) => ({ recording, recorded_at: at, index: 1, start_offset_seconds: start, duration_seconds: 300, reason });
  const journals = above({ status: 'success', has_gaps: true, source_type: 'day_one', source_display: 'Day One',
    audio_gaps: [missing(1, '20261118_140300', 300), missing(1, '20261118_140300', 3600), missing(2, '20261118_140300', 0)] });
  const I18n = journalContext({}).JournalI18n;
  const words = (id, args) => I18n.render(id, args).replace(/&/g, '&amp;').replace(/'/g, '&#39;');
  const said = (count) => words('journal.window.import.detail.audio.gap.said', [['quantity', I18n.cardinalQuantity(count)], ['count', String(count)]]);
  assert.ok(journals.includes(said(2)), journals);
  assert.ok(journals.includes('5:00') && journals.includes('10:00') && journals.includes('1:00:00') && journals.includes('1:05:00'));
  assert.ok(journals.includes('Day One') && journals.includes('https://support.solstone.app/'));
  assert.strictEqual(journals.split('data-import-gap').length, 2, 'said once');
  assert.ok(!journals.includes('<when>'), 'drawn as text');
  const fold = journals.slice(journals.indexOf('<details'));
  assert.ok(fold.includes(words('journal.window.shell.technical.details')) && fold.includes('&lt;when&gt;') && !fold.startsWith('<details open'));
  assert.ok(!journals.slice(0, journals.indexOf('<details')).includes('Invalid data'), 'the error is inside the closed part');
  const plaud = above({ status: 'success', has_gaps: true, source_type: 'audio', source_display: 'audio',
    import_json: { ...base.import_json, plaud_file_id: 'p1' }, audio_gaps: [{ index: 0, start_offset_seconds: 0, duration_seconds: 300, reason }] });
  assert.ok(plaud.includes(said(1)) && plaud.includes('Plaud'), plaud);
  assert.ok(!above({ status: 'running', has_gaps: true, audio_gaps: [missing(1, '20261118_140300', 300)] }).includes('Invalid data'));
  cases += 1;
}

// One page is a page, not "1 pages".
function runDetailPageCountMatchesItsNumber() {
  const ImportDetail = loadImportDetailModule();

  const oneHtml = ImportDetail.renderDetail({
    status: 'success', import_json: {}, imported_json: {}, unavailable_pages: 1,
  });
  assert.ok(
    aboveDetails(oneHtml).includes('>1 page could not be extracted<'),
    'a single unavailable page reads as one page'
  );
  assert.ok(!oneHtml.includes('1 pages'), '"1 pages" is gone');

  const manyHtml = ImportDetail.renderDetail({
    status: 'success', import_json: {}, imported_json: {}, unavailable_pages: 4,
  });
  assert.ok(
    aboveDetails(manyHtml).includes('>4 pages could not be extracted<'),
    'more than one reads as pages'
  );

  const noneHtml = ImportDetail.renderDetail({
    status: 'success', import_json: {}, imported_json: {}, unavailable_pages: 0,
  });
  assert.ok(
    !noneHtml.includes('<dt>unavailable pages</dt>'),
    'an import that lost no pages says nothing about pages'
  );
  cases += 1;
}

// unavailable_description is a server field. It can carry a provider's own
// error text, and escaping it makes it safe to put on the page without making
// it something we are willing to say to an owner.
function runUnavailablePanelNeverEchoesTheServer() {
  const guideSteps = new Element();
  const context = makeContext({ console });
  const hostile = 'ORA-01017: invalid username/password; logon denied <b>at</b> pg-7';
  context.document = { getElementById: (id) => (id === 'guideSteps' ? guideSteps : null) };
  context.window = {
    location: { hash: '#progress/1700000088' },
    CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
  };
  context.sourceMetadataByName = {};
  context.currentGuideSource = null;
  context.importEvents = {};
  context.getImportById = () => ({
    timestamp: '1700000088', status: 'unavailable', unavailable_description: hostile,
  });
  installRealEscapeHtml(context);
  assertEscaperIsReal(context);
  context.humanStageName = (s) => s;
  context.formatElapsed = () => '0s';
  context.renderProgressStats = () => '';
  context.formatDateRange = () => '';

  vm.runInContext(functionSource(workspace, 'formatStatValue'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'showProgressView'), context);

  vm.runInContext(
    `showProgressView('1700000088', { import_id: '1700000088', status: 'unavailable',`
    + ` unavailable_description: ${JSON.stringify(hostile)} })`,
    context
  );

  assert.ok(
    guideSteps.innerHTML.includes('import status unavailable'),
    'the panel says what we can stand behind'
  );
  assert.ok(!guideSteps.innerHTML.includes('ORA-01017'), 'and never repeats the server text');
  assert.ok(!guideSteps.innerHTML.includes('logon denied'), 'not any part of it');
  assert.ok(guideSteps.innerHTML.includes('check status'), 'the way on is still offered');

  // The same holds when the panel falls back to the import list rather than a
  // live event.
  vm.runInContext("showProgressView('1700000088')", context);
  assert.ok(!guideSteps.innerHTML.includes('ORA-01017'), 'including when the description comes from the list');
  cases += 1;
}

// A source name is server data, and an inline onclick puts it in a script
// context where one escape is all that stands between the page and the string.
// The card carries it as data and the delegated listener reads it.
async function runSourceCardsCarryNoInlineHandler() {
  const grid = new Element();
  const context = makeContext({ console, Promise });
  context.document = { getElementById: (id) => (id === 'importGrid' ? grid : null) };
  context.window = {
    JournalI18n: context.JournalI18n,
    apiJson: async () => ({
      items: [
        { name: ESCAPE_PAYLOAD, display_name: 'Odd source', description: 'a source with a name like that', generic_catchall: false, categories: ['all'], catalog_rank: 1 },
        { name: 'quick', display_name: 'Quick import', description: 'paste or drop', generic_catchall: true, categories: [], catalog_rank: 93 },
      ],
      categories: [{ slug: 'all', label: 'all' }],
    }),
  };
  context.cachedSources = [];
  context.cachedCategories = [];
  context.activeCatalogFacet = 'all';
  context.catalogSearchQuery = '';
  context.GENERIC_CATCHALL_SLUGS = new Set(['document', 'image', 'recording', 'quick']);
  context.sourceMetadataByName = {};
  context.sourceIconSvgByName = {};
  context.setupUniversalDropzone = () => {};
  context.renderCatalogFacets = () => {};
  installRealEscapeHtml(context);
  assertEscaperIsReal(context);
  for (const name of ['isGenericCatchallSource', 'brandCatalogSources', 'sourceMatchesCatalogQuery', 'sourceScopeHtml', 'sourceFamilyHtml', 'blogGuidesHtml', 'renderSourceGridCards', 'loadSourceGrid']) {
    vm.runInContext(functionSource(workspace, name), context);
  }
  await vm.runInContext('loadSourceGrid()', context);

  assert.ok(!/onclick=/.test(grid.innerHTML), 'no source card carries an inline handler');
  assert.ok(
    grid.innerHTML.includes(`data-import-source="${ESCAPED_PAYLOAD}"`),
    'the source name is escaped into a data attribute'
  );
  const workspaceHtml = fs.readFileSync(path.join(crateDir, 'assets/workspace.html'), 'utf8');
  assert.ok(!grid.innerHTML.includes('data-import-quick="true"'), 'generic quick catch-all is excluded from the brand grid');
  assert.ok(workspaceHtml.includes('id="importDropPasteBtn"') && workspaceHtml.includes('data-import-quick="true"'), 'paste text button in the dropzone carries data-import-quick');
  assert.ok(!grid.innerHTML.includes('<b>'), 'no payload markup reaches the grid');

  // And the delegated listener acts on it, so the card is not inert.
  const clickContext = makeContext({ console });
  const navigated = [];
  let quickOpened = 0;
  clickContext.navigateTo = (view) => { navigated.push(view); };
  clickContext.showQuickImport = () => { quickOpened += 1; };
  clickContext.reconcileImportState = () => {};
  clickContext.repeatSource = () => {};
  clickContext.window = { location: { href: '' } };
  clickContext.document = { addEventListener: () => {} };
  vm.runInContext(
    `function handleDocumentClick(event) ${arrowBody(workspace, "ctx.on(importMain, 'click', event =>")}`,
    clickContext
  );

  const cardTarget = (attributes) => ({
    closest: (selector) => {
      const wanted = selector.split(',').map((part) => part.trim().replace(/^\[|\]$/g, ''));
      return wanted.some((name) => Object.prototype.hasOwnProperty.call(attributes, name))
        ? {
          hasAttribute: (name) => Object.prototype.hasOwnProperty.call(attributes, name),
          getAttribute: (name) => (Object.prototype.hasOwnProperty.call(attributes, name) ? attributes[name] : null),
        }
        : null;
    },
  });

  clickContext.sourceEvent = { target: cardTarget({ 'data-import-source': ESCAPE_PAYLOAD }), stopPropagation() {} };
  vm.runInContext('handleDocumentClick(sourceEvent)', clickContext);
  assert.deepStrictEqual(
    navigated,
    [`guide/${ESCAPE_PAYLOAD}`],
    'clicking a source card opens that source, name and all'
  );

  clickContext.quickEvent = { target: cardTarget({ 'data-import-quick': 'true' }), stopPropagation() {} };
  vm.runInContext('handleDocumentClick(quickEvent)', clickContext);
  assert.strictEqual(quickOpened, 1, 'and the quick card opens the quick flow');
  cases += 1;
}

// A measured zero is a number the import actually reported, not an unknown.
function runMeasuredZeroIsNotUnknown() {
  const guideSteps = new Element();
  const context = makeContext({ console });
  context.document = { getElementById: (id) => (id === 'guideSteps' ? guideSteps : null) };
  context.window = {
    location: { hash: '#progress/1700000050' },
    CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
  };
  context.sourceMetadataByName = {};
  context.currentGuideSource = null;
  context.importEvents = {};
  context.getImportById = () => null;
  installRealEscapeHtml(context);
  assertEscaperIsReal(context);
  context.humanStageName = (s) => s;
  context.formatElapsed = () => '0s';
  context.renderProgressStats = () => '';
  context.formatDateRange = () => '';

  vm.runInContext(functionSource(workspace, 'formatStatValue'), context);
  vm.runInContext(functionSource(workspace, 'formatImportStats'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'showProgressView'), context);

  assert.strictEqual(vm.runInContext('formatStatValue(0)', context), '0', 'a measured zero renders as 0');
  assert.strictEqual(
    vm.runInContext('formatImportStats(0, 0)', context),
    '0 entries · 0 entities',
    'a measured zero is not an unknown in the history stats either'
  );

  vm.runInContext(
    "showProgressView('1700000050', { import_id: '1700000050', event: 'completed', status: 'success',"
    + ' entries_written: 0, entities_seeded: 0 })',
    context
  );
  assert.ok(
    guideSteps.innerHTML.includes('<strong>entries written:</strong> 0'),
    'an import that wrote nothing says 0, not an em dash'
  );
  assert.ok(
    !guideSteps.innerHTML.includes('<strong>entries written:</strong> —'),
    'the em dash is reserved for what is genuinely unknown'
  );
  cases += 1;
}

// An import id goes into a CSS attribute selector, so it goes through
// CSS.escape: an id carrying a quote closes the selector string early and the
// browser throws a DOMException on the junk that follows.
function runImportIdSelectorsEscapeQuotes() {
  const importId = '17000"0001';
  const statusCell = new Element();
  const context = makeContext({ console });
  const row = {
    classList: { add() {}, remove() {} },
    dataset: {},
    querySelector: (selector) => (selector === '.status-cell' ? statusCell : null),
  };
  context.CSS = { escape: cssEscape };
  context.document = {
    querySelector: selectorLookup({ [importId]: row }),
    getElementById: () => null,
  };
  context.window = { CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' } };
  context.importEvents = {};
  context.importGenerationFloor = {};
  context.clearPendingImport = () => {};
  context.trackPendingImport = () => {};
  context.refreshInlineProgress = () => {};
  context.reconcileImportState = () => {};
  context.humanStageName = (s) => s;
  installRealEscapeHtml(context);
  assertEscaperIsReal(context);
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);

  vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
  vm.runInContext(functionSource(workspace, 'statusElapsedDetail'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'updateImportRow'), context);
  vm.runInContext(functionSource(workspace, 'markRowStalled'), context);

  vm.runInContext(`markRowStalled(${JSON.stringify(importId)})`, context);
  assert.ok(
    statusCell.innerHTML.includes('check status'),
    'the stalled row is still found when its id carries a quote'
  );
  assert.ok(
    statusCell.innerHTML.includes('data-import-check-status="17000&quot;0001"'),
    'and the id is escaped into the attribute it is written to'
  );

  vm.runInContext(
    `updateImportRow(${JSON.stringify(importId)}, { import_id: ${JSON.stringify(importId)},`
    + " event: 'error', status: 'failed', error: 'disk full' })",
    context
  );
  assert.ok(statusCell.innerHTML.includes('failed'), 'and the row update finds the same row');
  cases += 1;
}

// Every attribute an import writes from server- or URL-derived text, with a
// payload that would break out of each one.
function runOwnerSinksEscapeServerDerivedPayloads() {
  const rowContext = makeContext({ console });
  vm.runInContext([
    "const window = { JournalI18n: __journalCopy, createViewReady: () => () => {},",
    "  JournalFormat: { timestamp: () => '2026-07-22, 7:30 PM', day: (value) => value },",
    "};",
    "const sourceIconSvgByName = {};",
    "const sourceMetadataByName = {};",
  ].join('\n'), rowContext);
  installRealEscapeHtml(rowContext);
  assertEscaperIsReal(rowContext);
  vm.runInContext(functionSource(workspace, 'renderSourceDisplay'), rowContext);
  vm.runInContext(functionSource(workspace, 'formatImportStats'), rowContext);
  vm.runInContext(functionSource(workspace, 'capitalizeStage'), rowContext);
  vm.runInContext(functionSource(workspace, 'sourceLabel'), rowContext);
  vm.runInContext(functionSource(workspace, 'renderImportRow'), rowContext);

  const payloadRow = {
    timestamp: ESCAPE_PAYLOAD,
    status: 'success',
    imported_at: 1700000000,
    source_type: ESCAPE_PAYLOAD,
    source_display: 'Plaud recorder',
    entries_written: 1,
    entities_seeded: 0,
  };
  const rowHtml = vm.runInContext(`renderImportRow(${JSON.stringify(payloadRow)})`, rowContext);
  assert.ok(rowHtml.includes(`data-import-id="${ESCAPED_PAYLOAD}"`), 'data-import-id is escaped');
  assert.ok(rowHtml.includes(`data-source-type="${ESCAPED_PAYLOAD}"`), 'data-source-type is escaped');
  assert.ok(
    rowHtml.includes(`data-import-link="/app/import/${encodeURIComponent(ESCAPE_PAYLOAD)}"`),
    'the row link is percent-encoded'
  );
  assert.ok(!rowHtml.includes(`data-import-id="x"`), 'the raw quote never reaches the attribute');

  const guideSteps = new Element();
  const panelContext = makeContext({ console });
  panelContext.document = { getElementById: (id) => (id === 'guideSteps' ? guideSteps : null) };
  panelContext.window = {
    location: { hash: `#progress/${ESCAPE_PAYLOAD}` },
    CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
  };
  panelContext.encodeURIComponent = encodeURIComponent;
  panelContext.sourceMetadataByName = {};
  panelContext.currentGuideSource = ESCAPE_PAYLOAD;
  panelContext.importEvents = {};
  panelContext.getImportById = () => null;
  installRealEscapeHtml(panelContext);
  assertEscaperIsReal(panelContext);
  panelContext.humanStageName = (s) => s;
  panelContext.formatElapsed = () => '0s';
  panelContext.renderProgressStats = () => '';
  panelContext.formatDateRange = () => '';

  vm.runInContext(functionSource(workspace, 'formatStatValue'), panelContext);
  vm.runInContext(functionSource(workspace, 'showProgressView'), panelContext);

  vm.runInContext(
    `showProgressView(${JSON.stringify(ESCAPE_PAYLOAD)}, { import_id: ${JSON.stringify(ESCAPE_PAYLOAD)},`
    + " event: 'completed', status: 'success', entries_written: 1, entities_seeded: 0 })",
    panelContext
  );
  assert.ok(!guideSteps.innerHTML.includes('data-source='), 'one "import another source", not a second button naming the source');
  assert.strictEqual(guideSteps.innerHTML.split('import another source').length - 1, 1, 'it is offered once');
  assert.ok(
    guideSteps.innerHTML.includes(`href="/app/import/${encodeURIComponent(ESCAPE_PAYLOAD)}#content"`),
    'the browse link percent-encodes the import id'
  );
  assert.ok(!guideSteps.innerHTML.includes('<b>'), 'no payload markup reaches the panel');

  vm.runInContext(
    `showProgressView(${JSON.stringify(ESCAPE_PAYLOAD)}, { import_id: ${JSON.stringify(ESCAPE_PAYLOAD)},`
    + ` status: 'unavailable', unavailable_description: ${JSON.stringify(ESCAPE_PAYLOAD)} })`,
    panelContext
  );
  assert.ok(
    guideSteps.innerHTML.includes(`data-import-check-status="${ESCAPED_PAYLOAD}"`),
    'data-import-check-status is escaped'
  );
  assert.ok(!guideSteps.innerHTML.includes('<b>'), 'and the description is escaped with it');
  cases += 1;
}

// The answer to "check status" repaints the panel, so the button that was
// pressed is gone by the time focus is restored. It goes to the panel's own
// button, or to the panel itself -- never to the history row's button for the
// same import, and never to <body>.
async function runCheckStatusFocusLandsOnThePanel() {
  const scenarios = [
    { name: 'success', status: 'success', extra: { entries_written: 60, entities_seeded: 0 }, expected: 'panel' },
    { name: 'unconfirmed', status: 'unconfirmed', extra: { total_files_created: 1, entries_written: 1 }, expected: 'panelCheckStatus' },
  ];

  for (const scenario of scenarios) {
    // An id with a quote in it: the selector this restore builds goes through
    // CSS.escape like the row selectors do, or the browser throws on it.
    const importId = '1700000080"x';
    const context = makeContext({ console, Promise });
    const doc = { activeElement: null };
    const guideSteps = new Element();
    const panel = new FocusableElement('panel', doc);
    const rowButton = new FocusableElement('rowCheckStatus', doc, { 'data-import-check-status': importId });
    const pressedButton = new FocusableElement('panelCheckStatus', doc, { 'data-import-check-status': importId });
    let panelButton = pressedButton;
    let repaints = 0;

    Object.defineProperty(guideSteps, 'innerHTML', {
      configurable: true,
      get() { return this._html || ''; },
      set(value) {
        this._html = value;
        repaints += 1;
        assert.ok(
          value.includes('class="import-progress-panel" tabindex="-1"'),
          'the progress panel can take focus'
        );
        // The repaint replaces the panel's markup: the button that was pressed
        // is detached, and the new panel only has one if it rendered one.
        if (panelButton) panelButton.detach();
        panelButton = value.includes('data-import-check-status')
          ? new FocusableElement('panelCheckStatus', doc, { 'data-import-check-status': importId })
          : null;
      },
    });

    panel.querySelector = strictSelector((selector) => {
      assert.ok(
        selector.startsWith('[data-import-check-status='),
        'the panel is asked for its own check-status button'
      );
      return panelButton;
    });
    doc.getElementById = (id) => (id === 'guideSteps' ? guideSteps : null);
    doc.querySelector = strictSelector((selector) => {
      if (selector === '.import-progress-panel') return panel;
      // The history table comes before the panel in the document, so a
      // document-wide lookup returns its button, not the panel's.
      if (selector.startsWith('[data-import-check-status=')) return rowButton;
      return null;
    });
    doc.body = { contains: (element) => Boolean(element && element.attached) };
    doc.activeElement = pressedButton;

    context.document = doc;
    context.CSS = { escape: cssEscape };
    context.window = {
      location: { hash: `#progress/${importId}` },
      CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
      apiJson: async () => Object.assign({ import_id: importId, status: scenario.status, generation: 1 }, scenario.extra),
    };
    context.importEvents = {};
    context.importGenerationFloor = {};
    context.sourceMetadataByName = {};
    context.currentGuideSource = null;
    context.getImportById = () => null;
    installRealEscapeHtml(context);
    context.humanStageName = (s) => s;
    context.formatElapsed = () => '0s';
    context.renderProgressStats = () => '';
    context.formatDateRange = () => '';
    context.clearPendingImport = () => {};
    context.trackPendingImport = () => {};
    context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
    context.IMPORT_TERMINAL_EVENTS = new Set(['completed', 'error', 'declined']);
    context.inFlightReconcile = new Set();

    vm.runInContext(functionSource(workspace, 'formatStatValue'), context);
    vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
    vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'showProgressView'), context);
    vm.runInContext(functionSource(workspace, 'refreshInlineProgress'), context);
    vm.runInContext(functionSource(workspace, 'statusElapsedDetail'), context);
    vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'updateImportRow'), context);
    vm.runInContext(functionSource(workspace, 'reconcileImportState'), context);

    await vm.runInContext(`reconcileImportState(${JSON.stringify(importId)})`, context);

    assert.ok(repaints > 0, `the ${scenario.name} answer repaints the panel`);
    assert.ok(doc.activeElement, `focus does not fall to the body after a ${scenario.name} answer`);
    assert.notStrictEqual(
      doc.activeElement,
      rowButton,
      `focus does not jump to the history row's button after a ${scenario.name} answer`
    );
    assert.strictEqual(
      doc.activeElement.id,
      scenario.expected,
      `focus lands on the ${scenario.expected} after a ${scenario.name} answer`
    );
    cases += 1;
  }
}

// The stalled row and the panel it points at both name the import.
function runStalledRowNamesTheImportId() {
  const importId = '1700000090';
  const guideSteps = new Element();
  const statusCell = new Element();
  const context = makeContext({ console });
  const row = {
    classList: { add() {}, remove() {} },
    dataset: {},
    querySelector: (selector) => (selector === '.status-cell' ? statusCell : null),
  };
  context.CSS = { escape: cssEscape };
  context.document = {
    querySelector: selectorLookup({ [importId]: row }),
    getElementById: (id) => (id === 'guideSteps' ? guideSteps : null),
  };
  context.window = {
    location: { hash: `#progress/${importId}` },
    CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
  };
  context.importEvents = {};
  context.sourceMetadataByName = {};
  context.currentGuideSource = null;
  context.getImportById = () => null;
  context.clearPendingImport = () => {};
  context.reconcileImportState = () => {};
  installRealEscapeHtml(context);
  assertEscaperIsReal(context);
  context.humanStageName = (s) => s;
  context.formatElapsed = () => '0s';
  context.renderProgressStats = () => '';
  context.formatDateRange = () => '';

  vm.runInContext(functionSource(workspace, 'formatStatValue'), context);
  vm.runInContext(functionSource(workspace, 'bodyStateLabel'), context);
  vm.runInContext(functionSource(workspace, 'showProgressView'), context);
  vm.runInContext(functionSource(workspace, 'refreshInlineProgress'), context);
  vm.runInContext(functionSource(workspace, 'markRowStalled'), context);

  vm.runInContext(`markRowStalled(${JSON.stringify(importId)})`, context);

  assert.ok(statusCell.innerHTML.includes(importId), 'the stalled row names the import');
  assert.ok(guideSteps.innerHTML.includes(importId), 'and so does the panel the row points at');
  cases += 1;
}

// The floor was module state nothing ever pruned. It is bounded now, and the
// entry repeatSource depends on is pinned rather than swept.
function runGenerationFloorIsPruned() {
  const capMatch = /const IMPORT_GENERATION_FLOOR_CAP = (\d+);/.exec(workspace);
  assert.ok(capMatch, 'the generation floor carries a cap');
  const cap = Number(capMatch[1]);

  const context = makeContext({ console });
  context.window = { location: { hash: '#progress/open-panel' } };
  context.importEvents = {
    'live-event': { import_id: 'live-event', event: 'status', status: 'running' },
    // Finished, and no longer in the list: its own terminal state guards it, so
    // the floor is not what is keeping it honest.
    'finished-and-gone': { import_id: 'finished-and-gone', event: 'completed', status: 'success' },
  };
  context.importsCache = [{ timestamp: 'in-the-list' }];
  context.importGenerationFloor = {
    'in-the-list': 1, 'long-gone': 4, 'live-event': 2, 'open-panel': 3, 'finished-and-gone': 5,
  };
  vm.runInContext(`const IMPORT_GENERATION_FLOOR_CAP = ${cap};`, context);
  vm.runInContext(functionSource(workspace, 'isTerminalState'), context);
  vm.runInContext(functionSource(workspace, 'pruneImportGenerationFloor'), context);
  vm.runInContext('pruneImportGenerationFloor()', context);

  assert.deepStrictEqual(
    Object.keys(context.importGenerationFloor).sort(),
    ['in-the-list', 'live-event', 'open-panel'],
    'an id the history list no longer carries, and nothing in flight refers to, is dropped'
  );
  assert.strictEqual(
    context.importGenerationFloor['live-event'],
    2,
    'an import still running keeps its floor: a stale event can still arrive for it'
  );
  assert.strictEqual(
    context.importGenerationFloor['open-panel'],
    3,
    'the floor the open progress view relies on is never dropped: repeatSource reads it on the way out'
  );

  const listed = [];
  Object.keys(context.importGenerationFloor).forEach((id) => { delete context.importGenerationFloor[id]; });
  for (let index = 0; index < cap + 40; index += 1) {
    const id = `17000${String(index).padStart(5, '0')}`;
    listed.push({ timestamp: id });
    context.importGenerationFloor[id] = 1;
  }
  context.importGenerationFloor['open-panel'] = 3;
  context.importsCache = listed;
  context.importEvents = {};
  vm.runInContext('pruneImportGenerationFloor()', context);

  assert.strictEqual(Object.keys(context.importGenerationFloor).length, cap, 'the floor stops growing at the cap');
  assert.strictEqual(context.importGenerationFloor['open-panel'], 3, 'and the pinned entry survives the cap pass');
  assert.ok(
    !Object.prototype.hasOwnProperty.call(context.importGenerationFloor, '1700000000'),
    'the oldest ids are the ones that go'
  );

  assert.ok(
    functionSource(workspace, 'loadImports').includes('pruneImportGenerationFloor()'),
    'the import list prunes the floor as it reloads'
  );
  cases += 1;
}

async function runSourceChangeWhileUploading() {
  const h = makeHarness({ guidedStartBtn: '', guidedSettingInput: '' });
  h.context.currentGuidedFile = { name: 'old.txt' };
  let finish;
  h.context.fetch = async (url, options) => {
    h.requests.push({ url, options });
    return { ok: true, json: () => new Promise(resolve => { finish = resolve; }) };
  };
  for (const name of ['uploadGuidedSourceFile', 'startGuidedImport']) vm.runInContext(functionSource(workspace, name), h.context);
  const pending = h.context.startGuidedImport({ name: 'recording', input_type: 'file_upload' });
  await Promise.resolve();
  h.context.currentGuidedFile = { name: 'new.txt' };
  vm.runInContext("invalidateImportPreview('guided')", h.context);
  assert.strictEqual(shut(h.elements.guidedStartBtn), true, 'editing does not admit a concurrent start');
  await h.context.startGuidedImport({ name: 'recording', input_type: 'file_upload' });
  assert.strictEqual(h.requests.length, 1);
  finish({ path: '/old.txt', timestamp: '20261011_120000' });
  await pending;
  assert.strictEqual(vm.runInContext('currentGuidedSaved', h.context), null, 'old upload cannot become the selected source');
  assert.strictEqual(h.requests.length, 1, 'stale upload never previews or starts');
  assert.strictEqual(shut(h.elements.guidedStartBtn), false);
  cases += 1;
}

async function runPreviewWithOnlyMovesCanStartAndSaysHowMany() {
  const h = makeHarness({ guidedStartBtn: '', guidedSettingInput: 'first', guidedSizePreview: '' });
  h.context.fetch = async (url, options) => {
    h.requests.push({ url, options });
    return { ok: true, json: async () => url.endsWith('/preview')
      ? { preview_token: 'preview-1', size: { recordings: 0, days: 0, other_units: null,
        listed_moves: { count: 2, from: ['Work'] } } }
      : {} };
  };
  vm.runInContext("currentGuidedSaved = { path: '/saved', timestamp: '20261011_120000' }", h.context);
  vm.runInContext(functionSource(workspace, 'startGuidedImport'), h.context);
  await h.context.startGuidedImport({ name: 'workout' });
  const said = h.elements.guidedSizePreview.textContent;
  assert.ok(said.includes("2 workouts already listed on the activities view would move to this import's facet from Work"), said);
  assert.ok(!said.includes('nothing to import'), said);
  assert.strictEqual(h.elements.guidedStartBtn.focused, true, 'a preview with only moves can start');
  cases += 1;
}

async function runPreviewEditRequiresNewPreview() {
  const h = makeHarness({ guidedStartBtn: '', guidedSettingInput: 'first', guidedSizePreview: '' });
  vm.runInContext("currentGuidedSaved = { path: '/saved', timestamp: '20261011_120000' }", h.context);
  vm.runInContext(functionSource(workspace, 'startGuidedImport'), h.context);
  await h.context.startGuidedImport({ name: 'recording' });
  assert.ok(h.elements.guidedSizePreview.textContent.includes('2 segments'));
  assert.strictEqual(h.elements.guidedStartBtn.focused, true, 'the enabled final start button receives keyboard focus');
  h.elements.guidedSettingInput.value = 'changed';
  vm.runInContext("invalidateImportPreview('guided')", h.context);
  await h.context.startGuidedImport({ name: 'recording' });
  assert.strictEqual(h.requests.filter(request => request.url.endsWith('/preview')).length, 2);
  assert.ok(!h.requests.some(request => request.url.endsWith('/start')));
  cases += 1;
}

async function runThinkingRefreshKeepsControlsAndFocus() {
  let timer;
  const control = {};
  const panel = { innerHTML: '', contains: element => element === control };
  const context = makeContext({
    console,
    setTimeout: callback => { timer = callback; return 1; },
    clearTimeout: () => {},
    importEvents: { id: {} },
    document: { activeElement: control, querySelector: () => panel, createElement: markupNode, createTextNode: value => String(value) },
    window: { createViewReady: () => () => {}, location: { hash: '#progress/id' }, solContinuity: { resting: () => false }, apiJson: async () => ({ thinking: { status: 'current', recordings: 3, ready: 1, waiting: 1, held: 1, unreadable: 0 } }) },
  });
  context.importPage = context.document;
  installRealEscapeHtml(context);
  context.scheduleThinkingProgress();
  await timer();
  assert.strictEqual(panel.innerHTML, '', 'a focused Health link is not detached');
  context.document.activeElement = null;
  await timer();
  assert.ok(panel.innerHTML.includes('1'), 'thinking counts refresh without a publication event');
  const expectedLink = '<a href="/app/health/">';
  assert.ok(panel.innerHTML.includes(expectedLink), panel.innerHTML);
  assert.strictEqual(context.importEvents.id.thinking.ready, 1);
  context.window.location.hash = '#history';
  await timer();
  cases += 1;
}

// The history read goes out beside the source list, and the history is drawn
// only once the list (which names its sources) is in.
async function runHistoryReadStartsBesideTheSourceList() {
  const requests = [];
  let sourcesDone;
  const sources = new Promise(resolve => { sourcesDone = resolve; });
  const nodes = { importListContent: { innerHTML: '' }, importSourceFilter: {} };
  const context = makeContext({
    document: { getElementById: id => nodes[id] || null, querySelector: () => ({ insertAdjacentHTML() {} }) },
    window: { createViewReady: () => () => {},
      apiJson: url => new Promise(resolve => requests.push({ url, resolve })),
      SurfaceState: { replaceLoading() { throw new Error('unexpected read error'); }, error: x => x, serverMessageFrom: () => '' },
      CONVEY_COPY: {},
    },
    loadSourceGrid: () => sources, clearImportListErrors() {}, pruneImportGenerationFloor() {},
    buildHistoryHeader: () => '', renderImportRow: () => '', sourceFilterOptionsHtml: () => '',
    trackPendingImport() {}, clearPendingImport() {}, watchImportRow() {}, loadWaitingImports() {},
    importPick: { on: false, ids: new Set(), notes: new Map() }, importPickHeadHtml: () => '', paintImportPick() {},
  });
  vm.runInContext(`let currentPage = 1, historyRequestGeneration = 0, loadingMoreGeneration = null;
    let historyLoading = false, currentSourceFilter = '', importsCache = [], importSourceOptions = [], totalImports = 0;
`, context);
  context.drawHistoryJump = () => {};
  vm.runInContext(functionSource(workspace, 'loadImports'), context);
  const loading = context.loadImports();
  await new Promise(resolve => setImmediate(resolve));
  assert.deepStrictEqual(requests.map(r => r.url), ['/app/import/api/list?page=1&per_page=100&source='],
    'the history read is out while the source list is still loading');
  requests[0].resolve({ imports: [{ timestamp: 'one', source_type: 'text', status: 'success' }],
    source_options: ['text'], total: 1, pages: 1, page: 1 });
  await new Promise(resolve => setImmediate(resolve));
  assert.strictEqual(vm.runInContext('importsCache.length', context), 0, 'nothing is drawn before the source list');
  sourcesDone();
  await loading;
  assert.strictEqual(vm.runInContext('importsCache.map(row => row.timestamp).join()', context), 'one');
  cases += 1;
}

async function runHistoryFilterPaginationRaces() {
  const requests = [];
  const nodes = {
    importListContent: { innerHTML: '' }, importSourceFilter: {},
    importLoadMore: { innerHTML: '', remove() {} },
  };
  const tbody = { insertAdjacentHTML() {} };
  const context = makeContext({
    document: { getElementById: id => nodes[id] || null, querySelector: () => tbody },
    window: { createViewReady: () => () => {},
      apiJson: url => new Promise(resolve => requests.push({ url, resolve })),
      SurfaceState: { replaceLoading() { throw new Error('unexpected read error'); }, error: x => x, serverMessageFrom: () => '' },
      CONVEY_COPY: {},
    },
    loadSourceGrid: async () => {}, clearImportListErrors() {}, pruneImportGenerationFloor() {}, drawHistoryJump() {},
    buildHistoryHeader: () => '', renderImportRow: () => '', sourceFilterOptionsHtml: () => '',
    trackPendingImport() {}, clearPendingImport() {}, watchImportRow() {}, loadWaitingImports() {}, renderLoadMoreError() { throw new Error('unexpected paging error'); },
    importPick: { on: false, ids: new Set(), notes: new Map() }, importPickHeadHtml: () => '', paintImportPick() {},
  });
  vm.runInContext(`let currentPage = 1, historyRequestGeneration = 0, loadingMoreGeneration = null;
    let historyLoading = false, currentSourceFilter = '', importsCache = [], importSourceOptions = [], totalImports = 0;
`, context);
  for (const name of ['loadImports', 'loadMoreImports']) vm.runInContext(functionSource(workspace, name), context);
  const response = (id, page, source = 'image') => ({
    imports: [{ timestamp: id, source_type: source, status: 'success' }],
    source_options: ['image', 'text'], total: 2, pages: 2, page,
  });
  const initial = context.loadImports();
  await new Promise(resolve => setImmediate(resolve));
  requests[0].resolve(response('all-first', 1, 'text'));
  await initial;
  const staleMore = context.loadMoreImports();
  await context.loadMoreImports();
  assert.strictEqual(requests.length, 2, 'duplicate load-more clicks share one request');
  vm.runInContext("currentSourceFilter = 'image'", context);
  const filtered = context.loadImports();
  await new Promise(resolve => setImmediate(resolve));
  assert.ok(requests[2].url.includes('page=1') && requests[2].url.includes('source=image'));
  requests[2].resolve(response('image-first', 1));
  await filtered;
  requests[1].resolve(response('stale-all-second', 2, 'text'));
  await staleMore;
  assert.strictEqual(vm.runInContext('importsCache.map(row => row.timestamp).join()', context), 'image-first');
  const more = context.loadMoreImports();
  assert.ok(requests[3].url.includes('page=2') && requests[3].url.includes('source=image'), 'pagination uses the same population');
  requests[3].resolve(response('image-second', 2));
  await more;
  assert.strictEqual(vm.runInContext('importsCache.map(row => row.timestamp).join()', context), 'image-first,image-second');
  assert.strictEqual(vm.runInContext('currentPage', context), 2);
  cases += 1;
}

async function runFileAndFolderChoicesUseTheSameSourceCard() {
  for (const source of ['gemini', 'document']) for (const native of [true, false]) {
    const nodes = {};
    const guide = new Element();
    let html = '';
    Object.defineProperty(guide,'innerHTML',{get:()=>html,set:value=>{
      html=value;
      for (const key of Object.keys(nodes)) delete nodes[key];
      for (const match of value.matchAll(/\bid="([^"]+)"/g)) nodes[match[1]]=new Element();
    }});
    let uploads=0;
    const selected=[];
    const originals=[];
    const context=makeContext({
      document:{getElementById:id=>id==='guideSteps'?guide:nodes[id]||null},
      window:{JournalOwnerFolders:native?{cancel(){}}:null},
      loadSourceGrid:async()=>{},sourceMetadataByName:{[source]:{name:source,input_type:'file',has_guide:false,display_name:source,accept:'.zip,.pdf'}},
      currentGuideSource:null,currentGuidedFile:null,currentGuidedSaved:null,
      showImportOriginals(host,value){originals.push([host,value]);},
      setupGuidedUploadArea(){uploads++;},reconcileGuidedFolder:async()=>{},chooseGuidedFolder(value){selected.push(value.name);},
    });
    installRealEscapeHtml(context);
    vm.runInContext(functionSource(workspace,'folderControls'),context);
    for (const name of ['sourceScopeHtml','sourceFamilyHtml','blogGuidesHtml','loadGuidedFlow']) vm.runInContext(functionSource(workspace,name),context);
    await vm.runInContext(`loadGuidedFlow('${source}')`,context);
    assert.ok(nodes.guidedFileInput,'existing file entry stays available');
    assert.deepEqual(originals,[[nodes.guidedOriginals,source]],'file and folder starts use the same originals choice');
    assert.equal(uploads,1,'the file control remains wired alongside a folder choice');
    if (native) {
      assert.ok(nodes.guidedFolderBtn,`${source} must expose its supported native folder entry`);
      nodes.guidedFolderBtn.listeners.click[0]();
      assert.deepEqual(selected,[source],'the existing picker receives the same source family');
    } else assert.ok(!nodes.guidedFolderBtn,'a browser without the native adapter keeps its file entry');
    cases++;
  }
}

function dualInputHarness() {
  const fields=Object.fromEntries(['guidedDropArea','guidedFileInput','guidedFileLabel','guidedFolderBtn','guidedFolderStatus','guidedStartBtn'].map(id=>[id,new Element()]));
  const storage=new Map();
  let sequence=0;
  const context=makeContext({
    document:{getElementById:id=>fields[id]||null},
    window:{_guidedClientItemId:'prior-file'},
    crypto:{randomUUID:()=>`choice-${++sequence}`,getRandomValues},
    sessionStorage:{getItem:key=>storage.get(key),setItem:(key,value)=>storage.set(key,value)},
    loadImports:async()=>{},
  });
  vm.runInContext("let currentGuideSource='gemini';let currentGuidedSaved={path:'prior-tree'};let currentGuidedFile={name:'prior.zip'};let guidedFolderBusy=false;",context);
  for (const name of ['setupGuidedUploadArea','folderSelectionKey','folderSelection','folderControls','chooseGuidedFolder','reconcileGuidedFolder']) vm.runInContext(functionSource(workspace,name),context);
  fields.guidedFileLabel.textContent='prior.zip';
  fields.guidedFolderStatus.textContent='prior folder: saved';
  vm.runInContext("folderSelection({name:'gemini'},{client_item_id:'prior-folder'});setupGuidedUploadArea()",context);
  return {fields,context,run:code=>vm.runInContext(code,context)};
}

function runFileChoicePreservesCancelAndRetiresFolderSelection() {
  const h=dualInputHarness();
  h.fields.guidedFileInput.onchange({target:{files:[]}});
  assert.equal(h.run('currentGuidedSaved.path'),'prior-tree','a dismissed file picker preserves the existing source');
  assert.equal(h.run("folderSelection({name:'gemini'}).client_item_id"),'prior-folder');
  h.run('guidedFolderBusy=true;folderControls(true)');
  h.fields.guidedFileInput.onchange({target:{files:[{name:'blocked.zip'}]}});
  assert.equal(h.run('currentGuidedFile.name'),'prior.zip','file selection cannot overlap native folder ownership');
  h.run('guidedFolderBusy=false;folderControls(false)');
  h.fields.guidedFileInput.onchange({target:{files:[{name:'new.zip'}]}});
  assert.equal(h.run('currentGuidedFile.name'),'new.zip');
  assert.equal(h.run('currentGuidedSaved'),null);
  assert.equal(h.run("folderSelection({name:'gemini'})"),null,'an explicit file selection supersedes the active folder reference');
  assert.equal(h.fields.guidedFolderStatus.textContent,'');
  assert.equal(shut(h.fields.guidedStartBtn),false,'the file remains previewable without a saved folder');
  cases++;
}

async function runFolderChoicePreservesFileUntilAcknowledged() {
  const h=dualInputHarness();
  let acknowledge,reply;
  h.context.window.JournalOwnerFolders={choose(_source,_reference,phase){acknowledge=phase;return new Promise(resolve=>{reply=resolve;});}};
  let pending=h.run("chooseGuidedFolder({name:'gemini'})");
  assert.equal(h.run('currentGuidedFile.name'),'prior.zip');
  reply({state:'cancelled'});await pending;
  assert.equal(h.run('currentGuidedFile.name'),'prior.zip','folder picker dismissal preserves the chosen file');
  pending=h.run("chooseGuidedFolder({name:'gemini'})");
  assert.equal(acknowledge(),true,'reference retention still precedes folder copy');
  assert.equal(h.run('currentGuidedFile'),null);
  assert.equal(h.fields.guidedFileLabel.textContent,'');
  assert.equal(h.fields.guidedFileInput.disabled,true);
  reply({state:'saved',ok:true,folder_name:'Picked export',import_id:'20261014_090000',value:{path:'saved/tree',timestamp:'20261014_090000'}});
  await pending;
  assert.equal(h.run('currentGuidedSaved.path'),'saved/tree');
  assert.equal(h.fields.guidedFileInput.disabled,false,'both choices reopen after actual native result');
  cases++;
}

async function runFolderReadWithNoAnswerKeepsTheSavedFolder() {
  const h=dualInputHarness();
  h.context.window._guidedClientItemId='prior-folder';
  h.context.window.apiJson=async()=>{throw new TypeError('Failed to fetch');};
  h.run("currentGuidedFile=null;currentGuidedSaved={path:'saved/tree',client_item_id:'prior-folder'}");
  h.fields.guidedFolderStatus.textContent='saved';
  h.context.window.readOutcome=()=>'transient';
  await h.run("reconcileGuidedFolder({name:'gemini'})");
  assert.equal(h.run('currentGuidedSaved.path'),'saved/tree','no answer is not news about the folder');
  assert.equal(h.fields.guidedFolderStatus.textContent,'saved');
  h.context.window.readOutcome=()=>'failed';
  await h.run("reconcileGuidedFolder({name:'gemini'})");
  assert.ok(h.run('currentGuidedSaved')===null,'an answer that cannot confirm it is');
  cases++;
}

async function runLateFolderReadCannotReplaceANewerFileChoice() {
  for (const succeeds of [true, false]) for (const writable of [true, false]) {
  const h=dualInputHarness();
  h.context.window._guidedClientItemId='prior-folder';
  h.run('currentGuidedFile=null');
  let finish;
  const calls=[];
  h.context.fetch=async url=>{
    calls.push(url);
    if (url.includes('/list?')) return {ok:true,json:async()=>({imports:[{timestamp:'20261014_090000',client_item_id:'prior-folder'}]})};
    return {ok:true,json:()=>new Promise(resolve=>{finish=resolve;})};
  };
  const pending=h.run("reconcileGuidedFolder({name:'gemini'})");
  await new Promise(resolve=>setImmediate(resolve));
  if (!writable) h.context.sessionStorage.setItem=()=>{throw Error('storage write refused');};
  h.fields.guidedFileInput.onchange({target:{files:[{name:'newer.zip'}]}});
  h.run("currentGuidedSaved={path:'new-file/saved'}");
  finish(succeeds ? {import_json:{client_item_id:'prior-folder',source_hint:'gemini',file_path:'older/tree',original_filename:'older folder'}} : {});
  await pending;
  assert.equal(h.run('currentGuidedSaved.path'),'new-file/saved','late success or error cannot replace a newer saved file');
  assert.equal(h.run('currentGuidedFile.name'),'newer.zip');
  assert.equal(h.fields.guidedFolderStatus.textContent,'');
  assert.equal(calls.length,2,'reconciliation stays read-only');
  await h.run("reconcileGuidedFolder({name:'gemini'})");
  assert.equal(calls.length,2,'a fresh pageshow/status read also respects the current explicit file');
  assert.equal(h.run('currentGuidedSaved.path'),'new-file/saved');
  cases++;
  }
}

async function runNativeFolderBusyStateSurvivesGuideRemount() {
  for (const nextSource of ['gemini','document']) {
    const h=dualInputHarness();
    let acknowledge,reply,reference;
    h.context.window.JournalOwnerFolders={cancel(){},choose(_source,ref,phase){reference=ref;acknowledge=phase;return new Promise(resolve=>{reply=resolve;});}};
    const pending=h.run("chooseGuidedFolder({name:'gemini'})");
    assert.equal(acknowledge(),true);
    const guide=new Element();let html='';
    Object.defineProperty(guide,'innerHTML',{get:()=>html,set:value=>{
      html=value;
      for (const key of Object.keys(h.fields)) delete h.fields[key];
      for (const match of value.matchAll(/\bid="([^"]+)"/g)) h.fields[match[1]]=new Element();
    }});
    h.context.document.getElementById=id=>id==='guideSteps'?guide:h.fields[id]||null;
    h.context.loadSourceGrid=async()=>{};
    h.context.sourceMetadataByName={[nextSource]:{name:nextSource,input_type:'file',has_guide:false,display_name:nextSource,accept:nextSource==='gemini'?'.zip':'.pdf'}};
    const reads=[];
    h.context.fetch=async url=>{reads.push(url);return {ok:true,json:async()=>url.includes('/list?')
      ? {imports:[{timestamp:'20261014_090000',client_item_id:reference}]}
      : {import_json:{client_item_id:reference,source_hint:'gemini',file_path:'saved/tree',original_filename:'export'}}};};
    installRealEscapeHtml(h.context);
    h.context.showImportOriginals = () => {};
    for (const name of ['sourceScopeHtml','sourceFamilyHtml','blogGuidesHtml','loadGuidedFlow']) vm.runInContext(functionSource(workspace,name),h.context);
    await h.run(`loadGuidedFlow('${nextSource}')`);
    assert.equal(h.run('guidedFolderBusy'),true);
    assert.equal(h.fields.guidedFileInput.disabled,true,'replacement view inherits actual native ownership');
    assert.equal(shut(h.fields.guidedStartBtn),true);
    h.fields.guidedFileInput.onchange({target:{files:[{name:'too-early.zip'}]}});
    assert.equal(h.run('currentGuidedFile'),null,'remount cannot admit a conflicting file before native return');
    reply({state:'saved',ok:true,folder_name:'export',import_id:'20261014_090000',value:{path:'saved/tree'}});
    await pending;
    assert.equal(h.run('guidedFolderBusy'),false);
    assert.equal(h.fields.guidedFileInput.disabled,false,'actual return reopens the current controls');
    assert.equal(shut(h.fields.guidedFolderBtn),false);
    assert.equal(shut(h.fields.guidedStartBtn),false);
    if (nextSource==='gemini') {
      assert.equal(h.run('currentGuidedSaved.path'),'saved/tree','same-source remount re-reads the admitted matching reference');
      assert.equal(reads.length,2);
    } else {
      assert.equal(h.run('currentGuidedSaved'),null,'old terminal cannot inject another source into the new card');
      assert.equal(reads.length,0);
    }
    const name=nextSource==='gemini'?'after-return.zip':'after-return.pdf';
    h.fields.guidedFileInput.onchange({target:{files:[{name}]}});
    assert.equal(h.run('currentGuidedFile.name'),name,'owner can select a file after actual return');
    cases++;
  }
}

async function runNativeFolderSelectionAndReturnRead() {
  const script = scriptFromWorkspace();
  for (const scenario of ['cancel', 'saved', 'unconfirmed', 'registration_failed', 'other-source', 'unnotified-cancel', 'storage-denied']) {
    const status = { textContent: 'previous folder: saved' };
    const choose = new Element();
    const start = new Element();
    const storage = new Map();
    const calls = [];
    let selected, resolve;
    const context = makeContext({ console, Promise,
      document: { getElementById: id => ({ guidedFolderBtn: choose, guidedFolderStatus: status, guidedStartBtn: start }[id]), addEventListener() {} },
      crypto: { randomUUID: () => 'selected-reference', getRandomValues },
      sessionStorage: { getItem: key => storage.get(key), setItem: (key,value) => storage.set(key,value) },
      loadImports: async () => {},
      window: { createViewReady: () => () => {}, JournalOwnerFolders: { choose(source,reference,phase) {
        assert.strictEqual(source,'gemini'); assert.strictEqual(reference,'selected-reference');
        selected=phase; return new Promise(done => { resolve=done; });
      } } },
      fetch: async url => {
        calls.push(url);
        if (url.includes('/list?')) return { ok: true, json: async () => ({ imports: [] }) };
        throw new Error('unexpected request');
      },
    });
    vm.runInContext("let guidedFolderBusy=false; let currentGuideSource='gemini'; let currentGuidedSaved={path:'prior'};",context);
    for (const name of ['folderSelectionKey','folderSelection','folderControls','chooseGuidedFolder','reconcileGuidedFolder']) vm.runInContext(functionSource(script,name),context);
    const pending=vm.runInContext("chooseGuidedFolder({name:'gemini'})",context);
    assert.strictEqual(shut(start),true);
    assert.strictEqual(vm.runInContext('currentGuidedSaved.path',context),'prior');
    if (scenario === 'cancel') {
      resolve({state:'cancelled'});
    } else if (scenario === 'unnotified-cancel') {
      resolve({state:'outcome_unknown',client_item_id:'selected-reference'});
    } else if (scenario === 'storage-denied') {
      context.sessionStorage.setItem = () => { throw new Error('storage unavailable'); };
      assert.strictEqual(selected(),false,'native copy requires a retained reconciliation reference');
      assert.strictEqual(vm.runInContext('currentGuidedSaved.path',context),'prior');
      resolve({state:'refused'});
    } else {
      assert.strictEqual(selected(),true);
      assert.strictEqual(vm.runInContext('currentGuidedSaved',context),null);
      assert.match(status.textContent,/saving folder/);
      assert.strictEqual(JSON.parse([...storage.values()][0]).client_item_id,'selected-reference');
      if (scenario === 'other-source') vm.runInContext("currentGuideSource='document'",context);
      resolve(scenario === 'saved' || scenario === 'other-source'
        ? {ok:true,state:'saved',folder_name:'picked notes',import_id:'20261026_123456',value:{path:'admitted/tree',timestamp:'20261026_123456'}}
        : {state:scenario,folder_name:'picked notes',import_id:'20261026_123456'});
    }
    await pending;
    if (scenario === 'cancel') {
      assert.strictEqual(vm.runInContext('currentGuidedSaved.path',context),'prior');
      assert.strictEqual(status.textContent,'previous folder: saved');
      assert.strictEqual(storage.size,0);
    } else if (scenario === 'unnotified-cancel') {
      assert.strictEqual(JSON.parse([...storage.values()][0]).client_item_id,'selected-reference');
      assert.strictEqual(calls.length,1,'an unknown dispatched selection is checked even without its selected notification');
      assert.match(calls[0],/client_item_id=selected-reference/);
    } else if (scenario === 'storage-denied') {
      assert.strictEqual(vm.runInContext('currentGuidedSaved.path',context),'prior');
      assert.strictEqual(storage.size,0);
    } else if (scenario === 'saved') {
      assert.strictEqual(vm.runInContext('currentGuidedSaved.path',context),'admitted/tree');
      assert.strictEqual(status.textContent,'picked notes: saved');
      context.fetch=async url => {
        calls.push(url);
        return {ok:true,json:async () => url.includes('/list?')
          ? {imports:[{timestamp:'20261026_123456',client_item_id:'selected-reference'}]}
          : {import_json:{file_path:'original/admitted/tree',client_item_id:'selected-reference',source_hint:'gemini',original_filename:'picked notes'}}};
      };
      vm.runInContext('currentGuidedSaved=null',context);
      await vm.runInContext("reconcileGuidedFolder({name:'gemini'})",context);
      assert.strictEqual(vm.runInContext('currentGuidedSaved.path',context),'original/admitted/tree','a return read restores only the recorded source');
      assert.strictEqual(calls.length,2,'return recovery reads list and detail without saving again');
    } else if (scenario === 'registration_failed') {
      assert.strictEqual(JSON.parse([...storage.values()][0]).custody,'saved');
      assert.match(status.textContent,/saved, but import setup/);
      assert.strictEqual(shut(start),true);
    } else if (scenario === 'unconfirmed') {
      assert.strictEqual(calls.length,1);
      assert.match(calls[0],/client_item_id=selected-reference/);
      assert.strictEqual(shut(start),true);
    } else {
      assert.strictEqual(vm.runInContext('currentGuidedSaved',context),null,'an old result never populates another source');
    }
    if (scenario !== 'other-source') assert.strictEqual(choose.focused,true);
    cases += 1;
  }
}

async function runArchiveReturnRestoresReviewedOptionsWithoutOverwritingEdits() {
  const fields = Object.fromEntries(['guidedFolderStatus', 'guidedArchiveZone', 'guidedArchiveManifest'].map(id => [id, new Element()]));
  const context = makeContext({
    document: {getElementById: id => fields[id] || null},
    window: { createViewReady: () => () => {},},
    folderSelection: () => ({client_item_id:'archive-selection'}), folderControls() {},
    fetch: async url => ({ok:true,json:async()=>url.includes('/list?')
      ? {imports:[{timestamp:'20261014_090000',client_item_id:'archive-selection'}]}
      : {import_json:{client_item_id:'archive-selection',source_hint:'audio_archive',file_path:'original/tree',original_filename:'recordings',preview:{options:{source_zone:'UTC',archive_manifest:'members.json'}}}}}),
  });
  vm.runInContext("let guidedFolderBusy=false;let currentGuideSource='audio_archive';let currentGuidedSaved=null;",context);
  vm.runInContext(functionSource(workspace,'reconcileGuidedFolder'),context);
  await vm.runInContext("reconcileGuidedFolder({name:'audio_archive'})",context);
  assert.equal(fields.guidedArchiveZone.value,'UTC');
  assert.equal(fields.guidedArchiveManifest.value,'members.json');
  fields.guidedArchiveZone.value='';fields.guidedArchiveManifest.value='';
  await vm.runInContext("reconcileGuidedFolder({name:'audio_archive'})",context);
  assert.equal(fields.guidedArchiveZone.value,'','a return read preserves an explicit edit on the same selection');
  vm.runInContext('currentGuidedSaved=null',context);
  fields.guidedArchiveZone.value='America/Denver';
  await vm.runInContext("reconcileGuidedFolder({name:'audio_archive'})",context);
  assert.equal(fields.guidedArchiveZone.value,'America/Denver','an in-flight recovery read cannot overwrite typed options');
  assert.equal(fields.guidedArchiveManifest.value,'');
  cases++;
}

async function runArchivePreviewUsesMemberMetrics() {
  const panel = new Element();
  const button = new Element();
  let reads = 0;
  const context = makeContext({
    document: {getElementById: id => id === 'guidedSizePreview' ? panel : button, addEventListener() {}},
    fetch: async () => { reads++; return {ok:true,json:async()=>({preview_token:'archive-bound-token',size:{schema:'solstone.import.audio-archive.size.v1',members:2,source_bytes:33874,days:1,tiles:1,left_out:{missing_timestamp:1}}})}; },
  });
  await vm.runInContext("prepareImportPreview('guided',{source_zone:'UTC'},'',{})",context);
  assert.equal(vm.runInContext('importPreviews.guided.ready',context),true);
  assert.match(panel.textContent,/2 source files/);
  assert.match(panel.textContent,/33874 recording bytes/);
  assert.match(panel.textContent,/1 left out/);
  assert.equal(await vm.runInContext("prepareImportPreview('guided',{source_zone:'UTC'},'',{})",context),'archive-bound-token');
  assert.equal(reads,1,'an unchanged, reviewed archive preview may start without another preview request');
  await vm.runInContext("prepareImportPreview('guided',{source_zone:'America/Denver'},'',{})",context);
  assert.equal(reads,2,'a changed source time zone needs its own preview');
  cases++;
}

function runArchiveCountsKeepSavedAndProcessedDistinct() {
  const context=makeContext({});
  context.escapeHtml=value=>String(value);
  vm.runInContext(functionSource(workspace,'renderProgressStats'),context);
  const html=vm.runInContext("renderProgressStats({source_type:'audio_archive',saved_parts:1,processed_parts:0,processing:1,remaining:0,left_out:0})",context);
  assert.match(html,/1 audio part saved/);
  assert.match(html,/0 processed/);
  assert.match(html,/1 waiting for processing/);
  assert.match(vm.runInContext("renderProgressStats({source_type:'audio_archive'})",context),/— processed/,'unknown is never a fabricated zero');
  cases++;
}

async function runArchiveRunReferenceHonorsLaterNavigation() {
  const context=makeContext({Promise,Set});
  let release;
  const navigated=[];
  const cleared=[];
  context.window={location:{hash:'#progress/20261014_090000'},apiJson:()=>new Promise(resolve=>{release=resolve;})};
  context.inFlightReconcile=new Set();
  context.clearPendingImport=id=>cleared.push(id);
  context.navigateTo=async view=>navigated.push(view);
  vm.runInContext(functionSource(workspace,'reconcileImportState'),context);
  const pending=vm.runInContext("reconcileImportState('20261014_090000')",context);
  context.window.location.hash='#guide/gemini';
  release({archive_run_id:'20261027_043425'});
  assert.equal(await pending,'20261027_043425');
  assert.deepEqual(navigated,[],'a late alias read cannot pull the owner off a newer view');
  context.window.location.hash='#progress/20261014_090000';
  context.window.apiJson=async()=>({archive_run_id:'20261027_043425'});
  await vm.runInContext("reconcileImportState('20261014_090000')",context);
  assert.deepEqual(navigated,['progress/20261027_043425']);
  assert.deepEqual(cleared,['20261014_090000','20261014_090000']);
  cases++;
}

async function runArchiveObservedProgressDoesNotFetchTwice() {
  const context=makeContext({Promise,Set});
  const seen=[];
  const cleared=[];
  context.window={location:{hash:'#progress/20261027_043425'},apiJson:async()=>{throw new Error('duplicate read');}};
  context.inFlightReconcile=new Set();
  context.IMPORT_TERMINAL_EVENTS=new Set(['completed','error']);
  context.clearPendingImport=id=>cleared.push(id);
  context.trackPendingImport=()=>{};
  context.updateImportRow=(id,value)=>seen.push(value);
  vm.runInContext(functionSource(workspace,'reconcileImportState'),context);
  context.observed={source_type:'audio_archive',status:'pending',save_complete:true,saved_parts:1,processed_parts:0,processing:1};
  await vm.runInContext("reconcileImportState('20261027_043425',{quiet:true,observed})",context);
  assert.equal(seen.length,1);
  assert.equal(seen[0].processed_parts,0);
  assert.equal(seen[0].saved_parts,1);
  assert.equal(seen[0].stage,'processing');
  context.observed={import_json:{source_hint:'audio_archive'},status:'pending',archive_active:false};
  await vm.runInContext("reconcileImportState('20261014_090000',{quiet:true,observed})",context);
  assert.equal(seen[1].status,'unconfirmed','a retired run without a native reference is not success');
  assert.ok(cleared.includes('20261014_090000'));
  cases++;
}

async function runArchiveProgressTimerPausesInBackground() {
  let callback;
  let delay;
  let reads=0;
  let observed;
  const context=makeContext({setTimeout(fn,ms){callback=fn;delay=ms;return 1;},clearTimeout(){}});
  context.document={visibilityState:'visible',querySelector:()=>null};
  context.importEvents={'20261027_043425':{source_type:'audio_archive',status:'pending'}};
  const response={source_type:'audio_archive',status:'pending',thinking:{status:'not_published'}};
  context.window={location:{hash:'#progress/20261027_043425'},apiJson:async()=>{reads++;return response;},
    solContinuity:{resting:()=>context.document.visibilityState==='hidden'}};
  context.reconcileImportState=async(id,options)=>{observed=options.observed;};
  context.scheduleThinkingProgress();
  assert.equal(delay,5000);
  await callback();
  assert.equal(reads,1);
  assert.equal(observed,response,'the progress read is reused for status reconciliation');
  callback=null;
  context.document.visibilityState='hidden';
  context.scheduleThinkingProgress();
  assert.equal(callback,null,'the archive page does not keep polling in background');
  cases++;
}

// --- deleting imports: the dialog, select mode and the set's outcome ---
// A small element tree: enough for the delete block's createElement, append,
// classList, attributes and the few selectors it asks for.
class DeleteNode {
  constructor(tag, attributes = {}) {
    this.tag = tag;
    this.children = [];
    this.parent = null;
    this.className = attributes.class || '';
    this.attributes = { ...attributes };
    this.dataset = {};
    this.style = {};
    this.hidden = false;
    this.checked = false;
    this.listeners = {};
    this._text = '';
    const node = this;
    this.classList = {
      toggle(name, on) { const set = new Set(node.className.split(/\s+/).filter(Boolean)); if (on) set.add(name); else set.delete(name); node.className = [...set].join(' '); },
      contains(name) { return node.className.split(/\s+/).includes(name); },
    };
  }
  set textContent(value) { this._text = String(value); this.children = []; }
  get textContent() { return this._text + this.children.map((child) => child.textContent).join(''); }
  get firstChild() { return this._text ? { textContent: this._text } : this.children[0] || null; }
  append(...nodes) { nodes.forEach((node) => { node.parent = this; this.children.push(node); }); }
  replaceChildren(...nodes) { this.children = []; this._text = ''; this.append(...nodes); }
  remove() { if (this.parent) this.parent.children = this.parent.children.filter((child) => child !== this); this.parent = null; }
  getAttribute(name) { return Object.prototype.hasOwnProperty.call(this.attributes, name) ? this.attributes[name] : null; }
  addEventListener(name, fn) { (this.listeners[name] ||= []).push(fn); }
  focus() { deleteDocument.activeElement = this; }
  get parentElement() { return this.parent; }
  contains(node) { return node === this || this.children.some((child) => child.contains?.(node)); }
  matches(selector) {
    if (selector.startsWith('.')) return this.className.split(/\s+/).includes(selector.slice(1));
    const match = /^([a-z]+)\[([a-z-]+)\]$/.exec(selector);
    return Boolean(match) && this.tag === match[1] && match[2] in this.attributes;
  }
  querySelector(selector) {
    for (const child of this.children) {
      if (child.matches(selector)) return child;
      const deeper = child.querySelector(selector);
      if (deeper) return deeper;
    }
    return null;
  }
  all(cls) { const out = []; for (const child of this.children) { if (child.matches(`.${cls}`)) out.push(child); out.push(...child.all(cls)); } return out; }
}

let deleteDocument = null;

// The receipts that outlive the view, at the script's module level.
function importReceiptsBlock() {
  const start = workspace.indexOf('// ========== IMPORT RECEIPTS ==========');
  const end = workspace.indexOf('// ========== END IMPORT RECEIPTS ==========');
  assert.ok(start > 0 && end > start, 'the import receipts block is marked');
  return workspace.slice(start, end);
}

function importDeleteBlock() {
  const start = workspace.indexOf('// ========== IMPORT DELETE ==========');
  const end = workspace.indexOf('// ========== END IMPORT DELETE ==========');
  assert.ok(start > 0 && end > start, 'the import delete block is marked');
  return workspace.slice(start, end);
}

// The delete block in a page of its own: the dialog's elements, the strip's,
// and list rows built as renderImportRow builds them in select mode.
function importDeleteHarness({ rows = [], fetchAnswers = {} } = {}) {
  const ids = ['importDeleteModal', 'importDeleteModalHeader', 'importDeleteModalTitle', 'importDeleteModalBody',
    'importDeleteModalMoveFoot', 'importDeleteModalEraseFoot', 'importDeleteModalClose', 'importDeleteModalErase',
    'importDeleteModalCancel', 'importDeleteModalConfirm', 'importDeleteModalBack', 'importDeleteModalEraseConfirm',
    'importSelectBtn', 'importPickBar', 'importPickIdle', 'importPickSome', 'importPickAll', 'importPickAllLabel',
    'importPickCount', 'importPickDelete', 'importPickDoneIdle', 'importPickDoneSome'];
  const byId = Object.fromEntries(ids.map((id) => [id, new DeleteNode('div')]));
  new DeleteNode('div').append(byId.importDeleteModalBody);
  const tableRows = rows.map((row) => {
    const tr = new DeleteNode('tr', { 'data-import-id': row.timestamp, 'data-deletable': String(row.deletable === true) });
    const pick = new DeleteNode('td', { class: 'import-pick-col' });
    if (row.deletable === true) pick.append(new DeleteNode('input', { 'data-import-pick': '' }));
    const file = new DeleteNode('td', { class: 'import-file-cell' });
    file.textContent = row.original_filename || '—';
    tr.append(pick, file);
    return tr;
  });
  const notices = [];
  const requests = [];
  deleteDocument = {
    activeElement: null,
    body: { style: { overflow: '' } },
    getElementById: (id) => byId[id] || null,
    createElement: (tag) => new DeleteNode(tag),
    querySelector: () => null,
    querySelectorAll: (selector) => (selector.includes('tr[data-import-id]') ? tableRows : []),
    contains: () => true,
    addEventListener: () => {},
  };
  const window = {
    JournalFormat: { day: (key) => `d:${key}`, segmentTimeOfDay: (key) => `t:${key}`, eraseArgs: (key) => [['when', 'date'], ['erase_day', `d:${key}`]] },
    JournalClock: { dayKey: (instant) => instant.toISOString().slice(0, 10).replace(/-/g, '') },
    AppServices: { notifications: { show: (notice) => notices.push(notice) } },
    sessionStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    location: { href: '' },
    // Nothing of theirs waits in the trash. The shell's own runs in import_contract_dom.js.
    EraseOriginals: { ask: () => ({ node: new DeleteNode('div'), ready: true, failed: false, warns: '', lead() {}, again() {}, drop() {} }) },
  };
  const fetch = async (url, options = {}) => {
    requests.push({ url, options });
    const answer = fetchAnswers[`${options.method || 'GET'} ${url}`];
    if (answer instanceof Error) throw answer;
    const { status = 200, body = {} } = typeof answer === 'function' ? answer() : (answer || {});
    return { ok: status >= 200 && status < 300, status, json: async () => body };
  };
  const context = journalContext({ console, window, document: deleteDocument, fetch, Date, JSON, Promise, Set, Map, Number, Array, Object, String });
  context.__HostURL = URL;
  vm.runInContext(MOUNT_SCOPE, context);
  vm.runInContext(importAddresses(), context);
  // The mount's own setters and focus helpers, over this harness's nodes.
  window.SolFocus = SOL_FOCUS;
  context.importOwns = () => true;
  context.importPage = deleteDocument;
  vm.runInContext(/const IMPORT_CONTROLS = [^\n]*\n/.exec(workspace)[0] + /const IMPORT_KEYS = \[[\s\S]*?\];\n/.exec(workspace)[0], context);
  for (const name of ['writeText', 'writeAttr', 'writeHidden', 'writeDisabled', 'writeClass', 'importHeld', 'importSuccessor',
    'nearestControls', 'importFocusable', 'importLand', 'pressing', 'importHistoryHeading']) {
    vm.runInContext(functionSource(workspace, name), context);
  }
  vm.runInContext(importReceiptsBlock(), context);
  window.SolWrites = {
    ...UNSETTLED,
    page: () => ({ read: async (url, options) => (await fetch(url, options)).json(), onReturn: () => () => {} }),
    settle: (_page, { send }) => send().then(value => ({ state: 'saved', value }), error => ({ state: 'unconfirmed', error })),
  };
  for (const name of ['importJson', 'importRefused']) vm.runInContext(functionSource(workspace, name), context);
  installRealEscapeHtml(context);
  vm.runInContext(`const sourceMetadataByName = { chatgpt: { display_name: 'CARD:chatgpt' } };
    let importsCache = ${JSON.stringify(rows)};
    let importEvents = {};
    let listReads = 0;
    let nextList = null;
    async function loadImports() { listReads += 1; if (nextList) importsCache = nextList; return nextList !== false; }`, context);
  vm.runInContext(functionSource(workspace, 'sourceLabel'), context);
  vm.runInContext(`${importDeleteBlock()}\nthis.api = { IMPORT_DELETE_COPY, importPick, importOneListLines, importOneBody, importSetBody, importSetOutcome, importNoteText,
    openImportDeleteDialog, importOneSpec, deleteChosenImports, toggleImportPick, paintImportPick, enterImportPick, exitImportPick,
    selectAllImports, deleteSetFromList, deleteOneFromList, importSourceName };`, context);
  return { api: context.api, context, byId, tableRows, notices, requests };
}

const flushDelete = () => new Promise((resolve) => setImmediate(resolve));

function runImportDetailDeleteButton() {
  const ImportDetail = loadImportDetailModule();
  const done = { timestamp: '20261102_161200', status: 'success', source_type: 'chatgpt', import_json: {}, imported_json: {} };
  const has = (data) => ImportDetail.renderDetail(data).includes('data-import-delete=');
  assert.ok(has(done), 'a finished import of a kind that moves whole has the delete button');
  assert.ok(has({ ...done, status: 'failed' }), 'a failed import can be deleted too');
  for (const status of ['running', 'pending']) {
    assert.ok(!has({ ...done, status }), `a ${status} import has no delete`);
  }
  assert.ok(!has({ ...done, source_type: 'journal_archive' }), 'a journal archive merge has no delete');
  for (const source of ['strava', 'apple_health', 'oura']) {
    const html = ImportDetail.renderDetail({ ...done, source_type: source });
    assert.ok(html.includes('data-import-delete='), `${source} deletes as one import`);
    assert.ok(!html.includes('data-strava-import-delete='), `${source} has no delete of its own`);
  }
  assert.ok(!has({ ...done, deletable: false }), 'the server saying no wins');
  // Only the server knows that nothing works on one that never started.
  const never = { ...done, status: 'pending', deletable: true, saved_start: { state: 'unknown', active: false } };
  assert.ok(has(never), 'an import that never started has the delete button');
  assert.ok(ImportDetail.renderDetail(never).includes('data-import-delete-status="pending"'), 'and the dialog is told');
  const html = ImportDetail.renderDetail(done);
  assert.ok(html.indexOf('data-import-delete=') > html.indexOf('class="drawer"'), 'the button sits after the bookkeeping drawer');
  assert.ok(/class="import-secondary-btn" data-import-delete=/.test(html), 'it is the secondary button, not danger');
  cases += 1;
}

async function runImportDeleteDialog() {
  const preview = { id: '20261102_161200', source: 'chatgpt', segments: 12, days: ['20261005', '20261009'], originals: 1, bytes: 50331648 };
  const h = importDeleteHarness({ fetchAnswers: { 'GET /app/import/api/imports/20261102_161200/delete': { body: preview } } });
  const C = h.api.IMPORT_DELETE_COPY;

  // The preview's lines: only what is true, words without counts if it failed.
  const lines = (value) => Array.from(h.api.importOneListLines(value));
  assert.deepStrictEqual(lines(undefined), [], 'nothing is listed before the preview arrives');
  assert.deepStrictEqual(lines(null), [C.list.segmentsUnknown, C.list.originalUnknown, C.list.row]);
  const full = lines(preview);
  assert.strictEqual(full.length, 3);
  assert.ok(full[0].includes('12') && full[0].includes('d:20261005') && full[0].includes('d:20261009'));
  assert.strictEqual(full[1], 'the original file it kept');
  assert.strictEqual(full[2], C.list.row);
  assert.deepStrictEqual(lines({ segments: 0, originals: 0 }), [C.list.row], 'no segments and no original: only its row');
  assert.ok(lines({ segments: 3, days: ['20261005', '20261005'], originals: 2 })[0].includes('d:20261005'));
  assert.strictEqual(lines({ segments: 3, days: ['20261005', '20261005'], originals: 2 })[1], 'the 2 original files it kept');

  // One import's dialog opens at once, then fills from the preview.
  let acted = null;
  h.api.openImportDeleteDialog(h.api.importOneSpec({ id: '20261102_161200', source: 'ChatGPT' }, (erase) => { acted = erase; }));
  assert.strictEqual(h.byId.importDeleteModal.style.display, 'flex');
  assert.strictEqual(h.byId.importDeleteModalTitle.textContent, C.move.title);
  assert.ok(deleteDocument.activeElement === h.byId.importDeleteModalConfirm, 'focus lands on move to trash');
  assert.strictEqual(h.byId.importDeleteModalBody.all('import-delete-list')[0].children.length, 0);
  await flushDelete();
  await flushDelete();
  const body = h.byId.importDeleteModalBody;
  assert.strictEqual(body.all('import-delete-list')[0].children.length, 3, 'the list fills when the preview arrives');
  assert.strictEqual(body.all('trash-dlg-meta')[0].children[0].textContent, 'ChatGPT', 'the source leads the meta');
  assert.strictEqual(body.all('import-delete-size').length, 1, 'the first step shows the size');
  assert.strictEqual(body.all('import-delete-stays')[0].textContent, C.move.stays);

  // Erase now has its own step: danger, focus on back, no size.
  h.byId.importDeleteModalErase.listeners.click[0]();
  assert.strictEqual(h.byId.importDeleteModalTitle.textContent, C.erase.title);
  assert.ok(h.byId.importDeleteModalHeader.classList.contains('danger'));
  assert.strictEqual(h.byId.importDeleteModalMoveFoot.hidden, true);
  assert.strictEqual(h.byId.importDeleteModalEraseFoot.hidden, false);
  assert.ok(deleteDocument.activeElement === h.byId.importDeleteModalBack);
  assert.strictEqual(body.all('import-delete-size').length, 0);
  assert.strictEqual(body.all('import-delete-stays')[0].textContent, C.erase.stays);
  // Body data remakes nothing: its import keeps the line made for it.
  assert.strictEqual(
    h.api.importOneBody('move', { id: 'b', kind: 'apple_health' }, null)
      .find(node => node.className === 'import-delete-stays').textContent,
    C.move.staysBody,
  );
  h.byId.importDeleteModalBack.listeners.click[0]();
  assert.ok(deleteDocument.activeElement === h.byId.importDeleteModalErase, 'back returns focus to erase now');
  h.byId.importDeleteModalErase.listeners.click[0]();
  h.byId.importDeleteModalEraseConfirm.listeners.click[0]();
  assert.strictEqual(acted, true, 'erase now confirms through its own step');
  assert.strictEqual(h.byId.importDeleteModal.style.display, 'none');

  // A preview that fails falls back to words and never blocks the delete.
  const failing = importDeleteHarness({ fetchAnswers: { 'GET /app/import/api/imports/20261102_161200/delete': { status: 500 } } });
  failing.api.openImportDeleteDialog(failing.api.importOneSpec({ id: '20261102_161200', source: '' }, () => {}));
  await flushDelete();
  await flushDelete();
  const fallback = failing.byId.importDeleteModalBody;
  assert.deepStrictEqual(fallback.all('import-delete-list')[0].children.map((li) => li.textContent),
    [failing.api.IMPORT_DELETE_COPY.list.segmentsUnknown, failing.api.IMPORT_DELETE_COPY.list.originalUnknown, failing.api.IMPORT_DELETE_COPY.list.row]);
  assert.strictEqual(fallback.all('import-delete-size').length, 0, 'no size without a preview');
  assert.strictEqual(fallback.all('trash-dlg-meta')[0].children.length, 1, 'an unknown source leaves only the day');

  // Source names: the Import page's card, then its own table, else nothing.
  assert.strictEqual(h.api.importSourceName('chatgpt', ''), 'CARD:chatgpt');
  assert.ok(h.api.importSourceName('plaud', '').length > 0);
  assert.strictEqual(h.api.importSourceName('', 'x.pdf'), '');
  // Audio takes the journal's word: it alone knows a folder's file from a chosen one.
  assert.strictEqual(h.api.importSourceName('audio', 'audio'), 'audio');
  assert.strictEqual(h.api.importSourceName('audio', 'FOLDER'), 'FOLDER');
  cases += 1;
}

// An import that never started brought nothing in: its dialog says that, and
// nothing about what follows from what an import made.
async function runNeverStartedDeleteDialog() {
  const id = '20261102_161200';
  const answer = (body) => ({ fetchAnswers: { [`GET /app/import/api/imports/${id}/delete`]: { body } } });
  const text = (nodes, name) => Array.from(nodes).filter((node) => node.className === name).map((node) => String(node.textContent));
  const gone = ['import-delete-stays', 'import-delete-found', 'import-delete-again', 'import-delete-hide-day', 'import-delete-waiting', 'import-delete-shared'];
  const preview = { id, source: 'audio', segments: 0, days: null, originals: 1, kept: 1, bytes: 2000, never_started: true };
  const h = importDeleteHarness(answer(preview));
  const C = h.api.IMPORT_DELETE_COPY;
  const added = C.metaNeverStarted({ day: 'd:20261102' });
  for (const kind of ['audio', 'apple_health', 'strava']) {
    for (const step of ['move', 'erase']) {
      for (const read of [{ ...preview, source: kind }, null]) {
        const nodes = h.api.importOneBody(step, { id, kind, source: 'S', neverStarted: true }, read);
        assert.deepStrictEqual(text(nodes, 'import-delete-never-started'), [C.neverStarted.one], `${kind} ${step}`);
        gone.forEach((name) => assert.deepStrictEqual(text(nodes, name), [], `${kind} ${step}: no ${name}`));
        assert.deepStrictEqual(text(nodes, 'import-delete-lead'), [C[step].lead]);
        const list = nodes.find((node) => node.className === 'import-delete-list').children.map((li) => String(li.textContent));
        assert.deepStrictEqual(list, read ? [C.list.originals({ n: 1 }), C.list.row] : [C.list.originalUnknown, C.list.row]);
        assert.ok(nodes[0].textContent.includes(added), 'it was added, not imported');
      }
    }
  }
  // It ran while the page was open: what the server read now wins.
  const ran = h.api.importOneBody('move', { id, kind: 'audio', neverStarted: true }, { ...preview, segments: 2, never_started: false });
  assert.deepStrictEqual(text(ran, 'import-delete-stays'), [C.move.stays]);
  assert.deepStrictEqual(text(ran, 'import-delete-never-started'), []);

  // Chosen together: the line for all of them only when none started.
  const never = { id, source: 'S', kind: 'audio', neverStarted: true };
  const finished = { id: '20261103_161200', source: 'T', kind: 'oura' };
  for (const step of ['move', 'erase']) {
    const all = h.api.importSetBody(step, [never, { ...never, id: '20261104_161200' }]);
    assert.deepStrictEqual(text(all, 'import-delete-never-started'), [C.neverStarted.many]);
    assert.deepStrictEqual(text(all, 'import-delete-own'), [C[step].ownNeverStarted]);
    gone.forEach((name) => assert.deepStrictEqual(text(all, name), [], `${step}: no ${name}`));
    const mixed = h.api.importSetBody(step, [never, finished]);
    assert.deepStrictEqual(text(mixed, 'import-delete-never-started'), []);
    assert.deepStrictEqual(text(mixed, 'import-delete-stays'), [C[step].staysBodyMany], 'only the one that started has effects');
    const [first, second] = mixed[0].children.map((li) => String(li.textContent));
    assert.ok(first.includes(added) && !second.includes(C.metaNeverStarted({ day: 'd:20261103' })));
    // A recording's id is the day it was made, which isn't the day it came in.
    const [late] = h.api.importSetBody(step, [{ ...never, at: Date.parse('2026-12-24T12:00:00Z') }, finished])[0].children.map((li) => String(li.textContent));
    assert.ok(late.includes(C.metaNeverStarted({ day: 'd:20261224' })), late);
  }

  // The list row carries it: one chosen row opens the same dialog.
  const row = { timestamp: id, status: 'pending', source_type: 'audio', deletable: true };
  const listed = importDeleteHarness({ ...answer(preview), rows: [row] });
  listed.api.enterImportPick();
  listed.api.selectAllImports();
  listed.api.deleteChosenImports();
  assert.deepStrictEqual(text(listed.byId.importDeleteModalBody.children, 'import-delete-never-started'), [C.neverStarted.one]);
  await flushDelete();
  await flushDelete();
  assert.deepStrictEqual(text(listed.byId.importDeleteModalBody.children, 'import-delete-never-started'), [C.neverStarted.one]);

  // One of two was started elsewhere since the list was read, and failed with
  // some of it in: the dialog for both doesn't say that nothing came in.
  const other = '20261104_161200';
  const heard = importDeleteHarness({ rows: [row, { ...row, timestamp: other }] });
  const chosen = () => {
    heard.api.enterImportPick();
    heard.api.selectAllImports();
    heard.api.deleteChosenImports();
    return ['import-delete-never-started', 'import-delete-stays'].map((name) => text(heard.byId.importDeleteModalBody.children, name).length);
  };
  assert.deepStrictEqual(chosen(), [1, 0]);
  vm.runInContext(`importEvents['${other}'] = { event: 'error', import_id: '${other}' };`, heard.context);
  assert.deepStrictEqual(chosen(), [0, 1]);
  cases += 1;
}

function runImportSetDialogListsFiveThenMore() {
  const h = importDeleteHarness();
  const C = h.api.IMPORT_DELETE_COPY;
  const items = Array.from({ length: 7 }, (_, index) => ({ id: `2026110${index}_120000`, source: `S${index}` }));
  const [list, reach, own, stays] = h.api.importSetBody('move', items);
  assert.strictEqual(list.children.length, 6, 'five imports, then one more line');
  assert.ok(list.children[0].textContent.includes('S0') && list.children[0].textContent.includes('d:20261100'));
  const more = list.children[5];
  assert.ok(more.matches('.trash-set-more'));
  assert.strictEqual(more.textContent, 'and 2 more');
  assert.deepStrictEqual([reach.textContent, own.textContent, stays.textContent], [C.move.reachMany, C.move.ownMany, C.move.staysMany]);
  const five = h.api.importSetBody('erase', items.slice(0, 5))[0];
  assert.strictEqual(five.children.length, 5, 'five or fewer: no more line');
  assert.strictEqual(h.api.importSetBody('erase', items)[2].textContent, C.erase.ownMany);
  // Erase now says the segments waiting in the trash on their own go too.
  const W = C.waiting;
  const waits = (nodes) => Array.from(nodes).filter((node) => node.matches && node.matches('.import-delete-waiting')).map((node) => String(node.textContent));
  const withWaiting = [{ id: '20261101_120000', source: 'audio', waiting: 2 }, { id: '20261102_120000', source: 'audio', waiting: 1 }];
  assert.deepStrictEqual(waits(h.api.importSetBody('erase', withWaiting)), ['the 3 segments from them that wait in the trash on their own are erased with them.']);
  assert.deepStrictEqual(waits(h.api.importSetBody('move', withWaiting)), [], 'the move step leaves them in the trash');
  assert.deepStrictEqual(waits(h.api.importSetBody('erase', items)), [], 'none waiting: no line');
  const one = { id: '20261101_120000', source: 'audio' };
  assert.deepStrictEqual(waits(h.api.importOneBody('erase', one, { source: 'audio', segments: 1, waiting: 1 })), ['the segment from it that waits in the trash on its own is erased with it.']);
  assert.deepStrictEqual(waits(h.api.importOneBody('erase', one, { source: 'audio', segments: 1, waiting: 2 })), ['the 2 segments from it that wait in the trash on their own are erased with it.']);
  assert.deepStrictEqual(waits(h.api.importOneBody('erase', one, null)), [W.oneUnknown], 'no preview: the conditional line');
  assert.deepStrictEqual(waits(h.api.importOneBody('erase', one, { source: 'audio', segments: 1, waiting: 0 })), []);
  assert.deepStrictEqual(waits(h.api.importOneBody('move', one, null)), []);
  cases += 1;
}

// A day's hide holds against a body import coming in again: said once after
// the lines that say what brings it back, for one body import or a set holding
// any, and never for an import that brings in no body data.
function runImportDeleteSaysOnceThatAHiddenDayStaysHidden() {
  const h = importDeleteHarness();
  const C = h.api.IMPORT_DELETE_COPY;
  const hideDay = (nodes) => Array.from(nodes).filter((node) => node.matches('.import-delete-hide-day'));
  const afterAgain = (nodes) => {
    const list = Array.from(nodes);
    const line = list.findIndex((node) => node.matches('.import-delete-hide-day'));
    const again = list.map((node) => node.matches('.import-delete-again')).lastIndexOf(true);
    return line > again;
  };
  for (const step of ['move', 'erase']) {
    for (const kind of ['apple_health', 'strava', 'oura']) {
      for (const workouts of [1, 0]) {
        const preview = { id: '20261102_161200', source: kind, segments: 2, days: ['20261005'], originals: 0, shared_days: 0, workouts };
        const nodes = h.api.importOneBody(step, { id: '20261102_161200', source: kind, kind }, preview);
        const lines = hideDay(nodes);
        assert.strictEqual(lines.length, 1, `${step} ${kind}: once`);
        assert.strictEqual(lines[0].textContent, C.hideDay, `${step} ${kind}: its own key`);
        assert.ok(afterAgain(nodes), `${step} ${kind}: after what brings it back`);
      }
    }
    const other = { id: '20261102_161200', source: 'chatgpt', segments: 2, days: ['20261005'], originals: 0 };
    assert.strictEqual(hideDay(h.api.importOneBody(step, { id: other.id, kind: 'chatgpt' }, other)).length, 0, `${step}: not for a chat import`);
    assert.strictEqual(hideDay(h.api.importOneBody(step, { id: other.id, kind: 'oura' }, null)).length, 1, `${step}: once with no preview`);

    const mixed = ['apple_health', 'strava', 'oura', 'chatgpt'].map((kind, index) => ({ id: `2026110${index}_120000`, source: kind, kind }));
    const set = h.api.importSetBody(step, mixed);
    assert.strictEqual(hideDay(set).length, 1, `${step}: once for a mixed set`);
    assert.strictEqual(Array.from(set).filter((node) => node.matches('.import-delete-again')).length, 3, `${step}: the again lines don't change`);
    assert.ok(afterAgain(set), `${step}: after the again lines`);
    assert.strictEqual(hideDay(h.api.importSetBody(step, mixed.slice(1, 2))).length, 1, `${step}: once for a set of one body kind`);
    assert.strictEqual(hideDay(h.api.importSetBody(step, mixed.slice(3))).length, 0, `${step}: not for a set with no body import`);
  }
  cases += 1;
}

async function runImportSelectMode() {
  const rows = [
    { timestamp: '20261102_161200', source_type: 'chatgpt', original_filename: 'a.zip', deletable: true },
    { timestamp: '20261101_094000', source_type: 'document', original_filename: 'b.pdf', deletable: true },
    { timestamp: '20261101_093800', source_type: 'document', original_filename: 'c.pdf', deletable: true },
    { timestamp: '20261030_200200', source_type: 'strava', original_filename: 'd.zip', deletable: false },
  ];
  const h = importDeleteHarness({ rows });
  const { api, byId, tableRows } = h;
  const C = api.IMPORT_DELETE_COPY;
  api.paintImportPick();
  assert.strictEqual(byId.importSelectBtn.hidden, false);
  assert.strictEqual(byId.importSelectBtn.textContent, C.select);
  assert.strictEqual(byId.importPickBar.hidden, true);

  api.enterImportPick();
  assert.strictEqual(byId.importSelectBtn.hidden, true);
  assert.strictEqual(byId.importPickBar.hidden, false);
  assert.strictEqual(byId.importPickIdle.hidden, false, 'nothing selected: select all and done');
  assert.strictEqual(byId.importPickSome.hidden, true);

  // A press on a deletable row toggles it; one that can't be deleted has no checkbox.
  assert.strictEqual(api.toggleImportPick(tableRows[0]), true);
  assert.strictEqual(tableRows[0].querySelector('input[data-import-pick]').checked, true);
  assert.ok(tableRows[0].classList.contains('import-row--picked'));
  assert.strictEqual(byId.importPickSome.hidden, false);
  assert.ok(byId.importPickCount.textContent.includes('1'));
  assert.strictEqual(api.toggleImportPick(tableRows[3]), false, 'the strava row keeps opening its page');
  assert.strictEqual(api.toggleImportPick(tableRows[0]), true);
  assert.strictEqual(api.importPick.ids.size, 0, 'a second press clears it');

  // Select all takes the loaded rows that can be deleted.
  api.selectAllImports();
  assert.strictEqual(api.importPick.ids.size, 3);
  assert.ok(deleteDocument.activeElement === byId.importPickDelete);

  // done clears the selection and leaves the mode.
  api.exitImportPick();
  assert.strictEqual(api.importPick.on, false);
  assert.strictEqual(api.importPick.ids.size, 0);
  assert.strictEqual(byId.importPickBar.hidden, true);
  cases += 1;
}

async function runImportSetRefusalsStaySelected() {
  const rows = [
    { timestamp: '20261102_161200', source_type: 'chatgpt', original_filename: 'a.zip', deletable: true },
    { timestamp: '20261101_094000', source_type: 'document', original_filename: 'b.pdf', deletable: true },
    { timestamp: '20261101_093800', source_type: 'document', original_filename: 'c.pdf', deletable: true },
    { timestamp: '20261030_200200', source_type: 'ics', original_filename: 'e.ics', deletable: true },
  ];
  const ids = rows.map((row) => row.timestamp);
  const later = '2099-11-15T00:00:00.000Z';
  const answer = {
    done: [{ id: ids[0], result: { success: true, trash: { id: 't0', erase_at: later } } }],
    failed: [{ id: ids[1], key: 'busy', reason: 'x' }, { id: ids[2], key: 'importing', reason: 'x' }, { id: ids[3], key: 'other', reason: 'x' }],
  };
  const h = importDeleteHarness({ rows, fetchAnswers: { 'POST /app/import/api/imports/delete': { body: answer } } });
  const { api, tableRows, notices } = h;
  const C = api.IMPORT_DELETE_COPY;

  // The pure outcome: refused rows the reloaded list still shows stay, keyed by failure.
  const listed = new Set(ids.slice(1, 3));
  const moved = api.importSetOutcome(false, ids, answer, listed);
  assert.deepStrictEqual(Array.from(moved.keep, (entry) => Array.from(entry)), [[ids[1], 'busy'], [ids[2], 'importing']]);
  assert.strictEqual(moved.receipt, C.set.partMoved);
  assert.strictEqual(moved.message, "2 couldn't be moved and are marked below. 1 more is no longer listed.");
  assert.deepStrictEqual(Array.from(moved.buttons), ['recover', 'openTrash']);
  const erased = api.importSetOutcome(true, ids, answer, listed);
  assert.deepStrictEqual(Array.from(erased.keep, (entry) => entry[1]), ['busy', 'eraseImporting'], 'an erase keys its own notes');
  assert.strictEqual(erased.receipt, C.set.noneErased);
  assert.strictEqual(api.importSetOutcome(false, ids, answer, null).message, '', 'no reload: the title only');
  assert.strictEqual(api.importSetOutcome(false, ids, answer, null).keep.length, 0);
  const allMoved = api.importSetOutcome(false, ids.slice(0, 1).concat(ids[1]), {
    done: [answer.done[0], { id: ids[1], result: { success: true, trash: { id: 't1', erase_at: later } } }], failed: [],
  }, new Set());
  assert.strictEqual(allMoved.receipt, C.set.moved);
  assert.strictEqual(allMoved.settled, true);
  assert.strictEqual(api.importSetOutcome(false, ids, null, new Set(ids)).receipt, C.set.noAnswerMove);

  // The act end to end: the list reloads, the refused rows stay selected with their notes.
  vm.runInContext(`nextList = ${JSON.stringify(rows.slice(1))};`, h.context);
  api.enterImportPick();
  api.selectAllImports();
  api.deleteChosenImports();
  assert.strictEqual(h.byId.importDeleteModalTitle.textContent, 'delete 4 imports?');
  h.byId.importDeleteModalConfirm.listeners.click[0]();
  for (let turn = 0; turn < 4; turn += 1) await flushDelete();
  const post = h.requests.find((request) => request.options.method === 'POST');
  assert.deepStrictEqual(JSON.parse(post.options.body), { ids });
  assert.strictEqual(vm.runInContext('listReads', h.context), 1, 'the list reloads after the act');
  assert.strictEqual(api.importPick.on, true, 'some refused: select mode stays');
  assert.deepStrictEqual([...api.importPick.ids].sort(), ids.slice(1).sort());
  const note = (row) => row.querySelector('.import-row-note');
  assert.strictEqual(note(tableRows[1]).textContent, C.notes.busy);
  assert.strictEqual(note(tableRows[2]).textContent, C.notes.importing);
  assert.strictEqual(note(tableRows[3]).textContent, C.notes.other);
  assert.ok(note(tableRows[0]) === null);
  const notice = notices[notices.length - 1];
  assert.strictEqual(notice.title, 'moved 1 of 4 to the trash');
  assert.strictEqual(notice.message, "3 couldn't be moved and are still in your journal, marked below.");
  assert.strictEqual(notice.autoDismiss, undefined, 'a partial card stays');
  assert.strictEqual(notice.buttons[0].label, C.buttons.recover);

  // recover on that card brings back only what moved.
  notice.buttons[0].onClick();
  await flushDelete();
  const recover = h.requests.find((request) => request.url === '/app/settings/api/trash/recover');
  assert.deepStrictEqual(JSON.parse(recover.options.body), { ids: ['t0'], page: 'import' });

  // One selected uses the single dialog and the single delete.
  const one = importDeleteHarness({ rows, fetchAnswers: { [`DELETE /app/import/api/imports/${ids[0]}`]: { status: 409, body: { reason_code: 'import_delete_held', key: 'importing' } } } });
  one.api.enterImportPick();
  one.api.toggleImportPick(one.tableRows[0]);
  one.api.deleteChosenImports();
  assert.strictEqual(one.byId.importDeleteModalTitle.textContent, one.api.IMPORT_DELETE_COPY.move.title);
  one.byId.importDeleteModalConfirm.listeners.click[0]();
  for (let turn = 0; turn < 4; turn += 1) await flushDelete();
  assert.strictEqual(one.api.importPick.notes.get(ids[0]), 'importing');
  assert.strictEqual(one.notices[one.notices.length - 1].title, one.api.IMPORT_DELETE_COPY.receipt.moveRefused.title);
  assert.strictEqual(one.notices[one.notices.length - 1].message, C.notes.importing, 'why, and what to do');

  // Another import from the same app is running.
  const waits = importDeleteHarness({ rows, fetchAnswers: { [`DELETE /app/import/api/imports/${ids[0]}`]: { status: 409, body: { reason_code: 'import_delete_held', key: 'source_importing' } } } });
  waits.api.enterImportPick();
  waits.api.toggleImportPick(waits.tableRows[0]);
  waits.api.deleteChosenImports();
  waits.byId.importDeleteModalConfirm.listeners.click[0]();
  for (let turn = 0; turn < 4; turn += 1) await flushDelete();
  assert.strictEqual(waits.api.importPick.notes.get(ids[0]), 'sourceImporting');
  assert.strictEqual(waits.notices[waits.notices.length - 1].message, C.notes.sourceImporting);

  // A shared Daylio entry keeps an import here: it's named, one by one or in a set.
  const held = { key: 'note_unreadable', note: { day: '20260401', segment: '091500_300' } };
  const shared = importDeleteHarness({ rows, fetchAnswers: { [`DELETE /app/import/api/imports/${ids[0]}`]: { status: 409, body: { reason_code: 'import_delete_held', ...held } } } });
  shared.api.enterImportPick();
  shared.api.toggleImportPick(shared.tableRows[0]);
  shared.api.deleteChosenImports();
  shared.byId.importDeleteModalConfirm.listeners.click[0]();
  for (let turn = 0; turn < 4; turn += 1) await flushDelete();
  const why = shared.notices[shared.notices.length - 1].message;
  assert.strictEqual(shared.notices[shared.notices.length - 1].whole, true, 'what to do comes last, so none of it is cut');
  assert.ok(!waits.notices[waits.notices.length - 1].whole, 'a short reason needs no more room');
  assert.ok(why.includes('d:20260401') && why.includes('t:091500_300'), why);
  assert.strictEqual(note(shared.tableRows[0]).textContent, why);
  const inSet = shared.api.importSetOutcome(false, ids.slice(0, 1), { done: [], failed: [{ id: ids[0], ...held }] }, new Set(ids));
  assert.strictEqual(shared.api.importNoteText(inSet.keep[0][1]), why);
  cases += 1;
}

// A file an import still in the journal brought in is refused, and the page
// says so; the duplicate notice is only ever for one still on its way in.
// An Apple Health import ends in its row's own words: no generic saved label,
// no leftover phase line, its days as days, and the way to the body app.
function runAppleImportEndsInItsOwnWords() {
  const guideSteps = new Element();
  const context = makeContext({ console });
  context.document = { getElementById: (id) => (id === 'guideSteps' ? guideSteps : null) };
  context.window = { location: { hash: '#progress/a1' }, CONVEY_COPY: { RELOAD_HINT: 'reload to try again.' },
    JournalFormat: { day: () => 'Saturday', dayFull: (value) => `DAY(${value})` } };
  context.encodeURIComponent = encodeURIComponent;
  context.sourceMetadataByName = { apple_health: { name: 'apple_health', display_name: 'Apple Health' } };
  context.currentGuideSource = 'apple_health';
  context.importEvents = {};
  context.getImportById = () => null;
  installRealEscapeHtml(context);
  context.humanStageName = (s) => s;
  context.formatElapsed = () => '39s';
  context.renderProgressStats = () => 'PHASE LINE';
  context.formatDateRange = () => '';
  for (const name of ['formatStatValue', 'bodyStateLabel', 'showProgressView']) {
    vm.runInContext(functionSource(workspace, name), context);
  }
  const done = (extra) => vm.runInContext(`showProgressView('a1', ${JSON.stringify({ import_id: 'a1', event: 'completed',
    status: 'success', source_display: 'Apple_health', entries_written: 1743, date_range: ['20261024', '20261107'],
    duration_ms: 39000, ...extra })})`, context);
  done({ body_state: 'saved' });
  let html = guideSteps.innerHTML;
  assert.ok(html.includes('Apple Health') && !html.includes('Apple_health'), html);
  assert.ok(html.includes('>saved<') || html.includes('saved'), html);
  assert.ok(!html.includes(IMPORT_SAVED), 'an Apple import does not end on the generic saved label: ' + html);
  assert.ok(!html.includes('PHASE LINE'), 'no phase line once it ended');
  assert.ok(html.includes('DAY(20261024) to DAY(20261107) · 1,743 entries · took 39s'), html);
  assert.ok(html.includes('href="/app/body/"'), 'the way to the body app');
  done({ body_state: 'partly_saved', body_words: '2 parts of your journal didn\'t finish saving.' });
  html = guideSteps.innerHTML;
  assert.ok(html.includes('partly saved'), html);
  assert.ok(html.includes('2 parts of your journal didn'), 'its row words: ' + html);
  // While it runs: no generic stage or elapsed time that would stand still.
  vm.runInContext(`showProgressView('a1', ${JSON.stringify({ import_id: 'a1', event: 'status', status: 'running',
    stage: 'initialization', elapsed_ms: 300 })})`, context);
  assert.ok(!guideSteps.innerHTML.includes('initialization') && !guideSteps.innerHTML.includes('elapsed'), guideSteps.innerHTML);
  assert.ok(guideSteps.innerHTML.includes('Apple Health'), guideSteps.innerHTML);
  // The too-large refusal names the page's own bound, in the GB the card uses.
  const bound = vm.runInNewContext(workspace.match(/const MAX_UPLOAD_BYTES = ([^;]+);/)[1]);
  const appleWords = workspace.match(/const APPLE_WORDS = \{[\s\S]*?^\};/m)[0];
  vm.runInContext(appleWords, context);
  const tooBig = vm.runInContext('APPLE_WORDS.too_big', context);
  assert.ok(tooBig.includes(`larger than ${(bound / 1e9).toFixed(1)} GB`), tooBig);
  // Refused or stopped: the row's words, not "error:" or "couldn't be confirmed".
  vm.runInContext(`showProgressView('a1', ${JSON.stringify({ import_id: 'a1', event: 'error', status: 'failed',
    body_state: 'failed', body_words: 'the facet chosen for it is muted or gone, so nothing was brought in.', error: 'importer said no' })})`, context);
  assert.ok(guideSteps.innerHTML.includes('not brought in') && guideSteps.innerHTML.includes('the facet chosen for it'), guideSteps.innerHTML);
  assert.ok(!guideSteps.innerHTML.includes('error:') && !guideSteps.innerHTML.includes('importer said no'), guideSteps.innerHTML);
  vm.runInContext(`showProgressView('a1', ${JSON.stringify({ import_id: 'a1', status: 'unconfirmed', body_state: 'stopped',
    body_words: 'it stopped before it finished. import the export again to finish.' })})`, context);
  assert.ok(guideSteps.innerHTML.includes('import the export again') && !guideSteps.innerHTML.includes("couldn't be confirmed"), guideSteps.innerHTML);
  // The import's own page reads as its row does, not "start status unknown".
  const ImportDetail = loadImportDetailModule();
  const stopped = { timestamp: '20261109_225511', status: 'noted', body_state: 'stopped',
    body_words: 'stopped before it finished. your import of NOV-9 is running now.', error: 'import failed',
    error_stage: 'execution', saved_start: { state: 'consumed' }, source_display: 'Apple Health' };
  const stoppedHtml = ImportDetail.renderDetail(stopped);
  assert.ok(stoppedHtml.includes('stopped') && !stoppedHtml.includes('start status unknown'), stoppedHtml);
  assert.ok(!stoppedHtml.includes('import failed'), 'the row words say why, not a bare failure: ' + stoppedHtml);
  assert.ok(new RegExp('data-import-status-note>[^<]').test(aboveDetails(stoppedHtml)), 'and why it stopped, before the details');
  done({ body_state: 'saved', entries_written: 0, duration_ms: 1000 });
  assert.ok(guideSteps.innerHTML.includes('nothing new'), 'the same export again: ' + guideSteps.innerHTML);
  done({ body_state: 'saved', entries_written: 0, duration_ms: 400 });
  assert.ok(guideSteps.innerHTML.includes('nothing new') && !guideSteps.innerHTML.includes('took'), 'under a second says no time: ' + guideSteps.innerHTML);
  // The run's phase is said while it runs, and not once it has ended.
  const phaseWords = workspace.match(/const BODY_PHASE_WORDS = \{[\s\S]*?\};/)[0];
  vm.runInContext(phaseWords, context);
  vm.runInContext(functionSource(workspace, 'renderThinkingProgress'), context);
  const body = { phase: 'write', days_done: 15, days_total: 15 };
  assert.strictEqual(vm.runInContext(`renderThinkingProgress(${JSON.stringify({ status: 'body', live: true, body })})`, context),
    'saving · day 15 of 15');
  assert.strictEqual(vm.runInContext(`renderThinkingProgress(${JSON.stringify({ status: 'body', live: false, body })})`, context), '');
  cases += 1;
}

function runAlreadyImportedCopyNamesOnlyALiveImport() {
  const context = makeContext({ console });
  for (const name of ['duplicateNoticeText', 'importErrorMessage']) vm.runInContext(functionSource(workspace, name), context);
  const staged = vm.runInContext("duplicateNoticeText({ state: 'staged', import_id: 'x' })", context);
  assert.strictEqual(vm.runInContext("duplicateNoticeText({ state: 'imported', import_id: 'x' })", context), staged,
    'an imported state reads as the staged one; there is no imported branch');
  assert.notStrictEqual(vm.runInContext("duplicateNoticeText({}, true)", context), staged);
  const generic = vm.runInContext("importErrorMessage({ reason_code: 'invalid_operation_for_state', detail: 'something else' })", context);
  for (const detail of ['content already imported', 'content already imported; will not start']) {
    const message = vm.runInContext(`importErrorMessage({ reason_code: 'invalid_operation_for_state', detail: ${JSON.stringify(detail)} })`, context);
    assert.notStrictEqual(message, generic, detail);
    assert.match(message, /already imported/, detail);
  }
  cases += 1;
}

function runPhotoFallbackNoticeRendersOnLeadsCard() {
  const ImportDetail = loadImportDetailModule();
  const base = {
    status: 'success',
    import_json: {
      source: 'image',
      original_filename: 'clip.png',
      file_size: 4096,
      mime_type: 'image/png',
      upload_datetime: '2026-11-19T13:30:00',
      detected_timestamp: '20261119_133000',
      user_timestamp: '20261119_133000',
      timestamp_detection_method: 'upload_fallback',
    },
    imported_json: {
      source_display: 'Images',
      target_day: '20261119',
      entries_written: 1,
      total_files_created: 2,
    },
    finished_at: '2026-11-19T13:30:01',
    duration_ms: 1000,
  };
  const fallbackHtml = ImportDetail.renderDetail(base);
  assert.ok(
    fallbackHtml.includes('data-photo-date-source="upload_fallback"'),
    'upload-fallback photo surfaces its fallback notice on the overview leads card'
  );

  const captureHtml = ImportDetail.renderDetail({
    ...base,
    import_json: { ...base.import_json, timestamp_detection_method: 'deterministic' },
  });
  assert.ok(
    !captureHtml.includes('data-photo-date-source="upload_fallback"'),
    'deterministic capture-dated photo does not render the upload-fallback notice'
  );

  const ownerHtml = ImportDetail.renderDetail({
    ...base,
    import_json: { ...base.import_json, owner_timestamp: '20261112_083000' },
  });
  assert.ok(
    !ownerHtml.includes('data-photo-date-source="upload_fallback"'),
    'owner-dated photo does not render the upload-fallback notice'
  );
  cases += 1;
}

function runFinishReceiptRendersOnLeadsCard() {
  const ImportDetail = loadImportDetailModule();
  const base = {
    status: 'success',
    finish: '3 entries added. <kept>',
    import_json: {
      source: 'daylio',
      original_filename: 'diary.csv',
      file_size: 4096,
      upload_datetime: '2026-11-19T13:30:00',
      detected_timestamp: '20261119_133000',
      user_timestamp: '20261119_133000',
    },
    imported_json: {
      source_display: 'Daylio',
      target_day: '20261119',
      entries_written: 3,
      total_files_created: 1,
    },
    finished_at: '2026-11-19T13:30:01',
    duration_ms: 1000,
  };
  const html = ImportDetail.renderDetail(base);
  assert.ok(
    html.includes('&lt;kept&gt;'),
    'finish receipt renders with escaped HTML'
  );
  assert.ok(
    !html.includes('<kept>'),
    'finish receipt does not render as a raw HTML tag'
  );

  const noFinishHtml = ImportDetail.renderDetail({
    ...base,
    finish: undefined,
  });
  assert.ok(
    !noFinishHtml.includes('<p class="import-leads-notice"></p>'),
    'a success detail with no finish does not add an empty notice'
  );
  cases += 1;
}

function runLeadsCardBrowseByKindLinkRules() {
  const ImportDetail = loadImportDetailModule();

  const doneDoc = ImportDetail.renderDetail({
    timestamp: '20261201_140000',
    status: 'success',
    source_type: 'document',
    imported_json: { source_type: 'document', entries_written: 1, segments: [{ day: '20261201', segment: '140000_300' }] },
    import_json: { source_type: 'document', original_filename: 'report.pdf' },
  });
  assert.ok(
    doneDoc.includes('href="/app/items/?scope=import:20261201_140000"'),
    'completed supported import renders browse-by-kind link'
  );

  const failedDoc = ImportDetail.renderDetail({
    timestamp: '20261201_140500',
    status: 'failed',
    source_type: 'document',
    import_json: { source_type: 'document', original_filename: 'broken.pdf' },
  });
  assert.ok(
    !failedDoc.includes('/app/items/?scope=import:'),
    'failed import does not render browse-by-kind link'
  );

  const takeout = { source_type: 'google_takeout', original_filename: 'takeout.zip' };
  for (const [importJson, linked] of [
    [takeout, true],
    [{ ...takeout, photo_run: 'run', photo_selection: 'selection', selected: 3 }, false],
  ]) {
    const done = ImportDetail.renderDetail({
      timestamp: '20261201_140700',
      status: 'success',
      source_type: 'google_takeout',
      imported_json: { source_type: 'google_takeout', entries_written: 3 },
      import_json: importJson,
    });
    assert.equal(
      done.includes('href="/app/items/?scope=import:20261201_140700"'),
      linked,
      'only photos chosen from a Takeout render no browse-by-kind link'
    );
  }

  const doneHealth = ImportDetail.renderDetail({
    timestamp: '20261201_141000',
    status: 'success',
    source_type: 'apple_health',
    imported_json: { source_type: 'apple_health', entries_written: 10 },
    import_json: { source_type: 'apple_health' },
  });
  assert.ok(
    !doneHealth.includes('/app/items/?scope=import:'),
    'excluded body import does not render browse-by-kind link'
  );

  const doneArchive = ImportDetail.renderDetail({
    timestamp: '20261201_141500',
    status: 'success',
    source_type: 'audio_archive',
    imported_json: { source_type: 'audio_archive', entries_written: 3 },
    import_json: { source_type: 'audio_archive' },
  });
  assert.ok(
    !doneArchive.includes('/app/items/?scope=import:'),
    'excluded audio_archive import does not render browse-by-kind link'
  );

  for (const source of ['facebook', 'linkedin']) {
    const donePosts = ImportDetail.renderDetail({
      timestamp: '20261201_142000',
      status: 'success',
      source_type: source,
      imported_json: { source_type: source, entries_written: 3 },
      import_json: { source_type: source },
    });
    assert.ok(
      !donePosts.includes('/app/items/?scope=import:'),
      'posts are no kind of item, so their import does not render browse-by-kind link'
    );
  }
  cases += 1;
}

function runOutcomeStagesAndDetailCards() {
  const context = makeContext({ console });
  installRealEscapeHtml(context);
  assertEscaperIsReal(context);
  const copy = context.__journalCopy;
  context.window = {
    JournalI18n: copy,
    JournalFormat: { timestamp: () => '2026-12-13, 10:00 AM', day: (v) => String(v) },
    location: { hash: '' },
  };
  context.clearPendingImport = () => {};
  context.trackPendingImport = () => {};
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
  context.importGenerationFloor = {};
  vm.runInContext([
    "const sourceIconSvgByName = {};",
    "const sourceMetadataByName = {};",
    "const importPick = { on: false, ids: new Set(), notes: new Map() };",
    "let importsCache = [];",
    "const IMPORT_DELETE_COPY = createImportDeleteCopy();",
    "let currentGuideSource = null;",
  ].join('\n'), context);
  vm.runInContext(`const STAGE_NAMES = ${arrowBody(workspace, 'const STAGE_NAMES =')};`, context);
  for (const name of [
    'humanStageName', 'renderSourceDisplay', 'formatImportStats', 'sourceLabel', 'bodyStateLabel',
    'renderImportRow', 'formatStatValue', 'formatProgressStats', 'renderProgressStats', 'getImportById',
    'isTerminalState', 'statusElapsedDetail', 'formatElapsed', 'formatDateRange',
    'showProgressView', 'refreshInlineProgress', 'updateImportRow',
  ]) {
    vm.runInContext(functionSource(workspace, name), context);
  }
  const ImportDetail = loadImportDetailModule();

  const wireStages = [
    ['execution', 'journal.window.import.status.stage.execution'],
    ['publication', 'journal.window.import.status.stage.publication'],
    ['finalization', 'journal.window.import.status.stage.finalization'],
    ['timeout', 'journal.window.import.status.stage.timeout'],
    ['interrupted', 'journal.window.import.status.stage.interrupted'],
    ['storage', 'journal.window.import.status.stage.storage'],
    ['detect', 'journal.window.import.status.stage.detect'],
  ];
  for (const [wire, key] of wireStages) {
    const expected = copy.render(key);
    assert.strictEqual(vm.runInContext(`capitalizeStage(${JSON.stringify(wire)})`, context), expected);
    assert.strictEqual(ImportDetail.formatErrorStage(wire), expected);
  }
  const unknownWire = 'unknown_stage_xyz';
  const expectedUnknown = copy.render('journal.window.import.status.stage.unknown');
  assert.strictEqual(vm.runInContext(`capitalizeStage(${JSON.stringify(unknownWire)})`, context), expectedUnknown);
  assert.strictEqual(ImportDetail.formatErrorStage(unknownWire), expectedUnknown);
  const liveUnknown = vm.runInContext(`humanStageName(${JSON.stringify(unknownWire)}, '')`, context);
  assert.ok(!liveUnknown.includes(unknownWire), `humanStageName must never leak raw stage: ${liveUnknown}`);

  // No raw wire stage leaks on workspace history rows or detail view across all stages + unknown.
  for (const [wire] of [...wireStages, [unknownWire, null]]) {
    const rowHtml = vm.runInContext(
      `renderImportRow({ timestamp: '20261213_100000', status: 'failed', imported_at: 1700000000, error: 'import failed', error_stage: ${JSON.stringify(wire)} })`,
      context
    );
    const detailHtml = ImportDetail.renderDetail({
      timestamp: '20261213_100000', status: 'failed', error: 'import failed', error_stage: wire, import_json: {}, imported_json: {},
    });
    if (wire !== 'interrupted') {
      assert.ok(!rowHtml.includes(wire), `history row leaked raw wire stage ${wire}: ${rowHtml}`);
      assert.ok(!detailHtml.includes(wire), `detail view leaked raw wire stage ${wire}: ${detailHtml}`);
    }
    assert.ok(detailHtml.includes('data-import-outcome-card="failed"'), `failed detail renders outcome card for ${wire}`);
    assert.ok(detailHtml.includes('href="/app/import/"'), 'outcome card links back to /app/import/');
  }

  // Status-gated publication: unconfirmed/unavailable never renders failed stage label or failed summary.
  const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;');
  for (const status of ['unconfirmed', 'unavailable']) {
    const html = ImportDetail.renderDetail({
      timestamp: '20261213_100001', status, error_stage: 'publication', import_json: {}, imported_json: {},
    });
    assert.ok(html.includes(`<dt>${esc(copy.render('journal.window.import.strings.stage.stage'))}</dt>`), `${status} uses neutral stage label`);
    assert.ok(!html.includes(`<dt>${esc(copy.render('journal.window.import.strings.failed.stage.failed.stage'))}</dt>`), `${status} omits failed stage label`);
    assert.ok(html.includes(esc(copy.render('journal.window.import.detail.unconfirmed.lead.publication'))), `${status} uses unconfirmed publication lead`);
    assert.ok(!html.includes(esc(copy.render('journal.window.import.detail.failed.lead.publication'))), `${status} never uses failed publication lead`);
  }

  // Legacy failed + timeout renders timeout lead and next step rather than generic processing failure.
  const legacyTimeoutHtml = ImportDetail.renderDetail({
    timestamp: '20261213_100002', status: 'failed', error: 'Import never completed', error_stage: 'timeout', import_json: {}, imported_json: {},
  });
  assert.ok(legacyTimeoutHtml.includes(copy.render('journal.window.import.detail.failed.lead.timeout')));
  assert.ok(legacyTimeoutHtml.includes(copy.render('journal.window.import.detail.outcome.next.timeout')));
  assert.ok(!legacyTimeoutHtml.includes('class="import-outcome-cause"'), 'generic legacy sentinel suppressed in outcome card');

  // Two-directional cause suppression: generic suppressed, specific cause kept and escaped.
  const genericFailedHtml = ImportDetail.renderDetail({
    timestamp: '20261213_100003', status: 'failed', error: copy.render('journal.window.import.status.error.failed'), error_stage: 'execution', import_json: {}, imported_json: {},
  });
  assert.ok(!genericFailedHtml.includes('class="import-outcome-cause"'), 'generic error suppressed in outcome card');
  const specificMsg = 'calendar payload could not be parsed';
  const specificFailedHtml = ImportDetail.renderDetail({
    timestamp: '20261213_100004', status: 'failed', error: specificMsg, error_stage: 'detect', import_json: {}, imported_json: {},
  });
  assert.ok(specificFailedHtml.includes(`<p class="import-outcome-cause">${specificMsg}</p>`), 'specific cause renders in outcome card');
  const specificRowHtml = vm.runInContext(
    `renderImportRow({ timestamp: '20261213_100004', status: 'failed', imported_at: 1700000000, error: ${JSON.stringify(specificMsg)}, error_stage: 'detect' })`,
    context
  );
  assert.ok(specificRowHtml.includes(specificMsg), 'specific cause renders in history row');
  assert.ok(specificRowHtml.includes(copy.render('journal.window.import.status.stage.detect')), 'history row includes localized stage');

  // Live SSE error carrying stage (no error_stage) renders localized owner stage summary.
  const statusCell = new Element();
  const rowEl = new Element();
  rowEl.querySelector = (sel) => (sel === '.status-cell' ? statusCell : null);
  const guideSteps = new Element();
  context.document = {
    getElementById: (id) => (id === 'guideSteps' ? guideSteps : null),
    querySelector: (sel) => (sel.includes('20261213_100005') ? rowEl : null),
  };
  vm.runInContext("updateImportRow('20261213_100005', { import_id: '20261213_100005', event: 'error', stage: 'publication', error: 'import failed' });", context);
  assert.ok(statusCell.innerHTML.includes(copy.render('journal.window.import.status.failed.line.publication')), `live SSE error uses stage: ${statusCell.innerHTML}`);
  assert.ok(!statusCell.innerHTML.includes('publication'), `live SSE error never leaks raw stage: ${statusCell.innerHTML}`);

  // Apple Health record with body_state='stopped', empty body_words, and error_stage='execution' renders no outcome card and leaks no error_stage.
  const bodyStoppedHtml = ImportDetail.renderDetail({
    timestamp: '20261213_100006', status: 'noted', body_state: 'stopped', body_words: '', error_stage: 'execution', import_json: {}, imported_json: {},
  });
  assert.ok(!bodyStoppedHtml.includes('data-import-outcome-card'), 'body_state suppresses generic outcome card');
  assert.ok(!bodyStoppedHtml.includes('execution'), 'body_state suppresses raw error_stage');
  assert.ok(!bodyStoppedHtml.includes(copy.render('journal.window.import.status.stage.execution')), 'body_state suppresses stage row');

  cases += 1;
}

function runLiveSseOutcomeStatusAndRetryTransitions() {
  const workspace = scriptFromWorkspace();
  const context = makeContext({ console });
  installRealEscapeHtml(context);
  const copy = context.__journalCopy;
  context.window.location = { hash: '#progress/20261213_200001' };
  context.window.JournalFormat = { dayFull: (value) => String(value) };
  context.clearPendingImport = () => {};
  context.trackPendingImport = () => {};
  context.IMPORT_ROW_EVENTS = new Set(['started', 'status', 'completed', 'error']);
  context.importGenerationFloor = {};
  vm.runInContext([
    'const sourceIconSvgByName = {};',
    'const sourceMetadataByName = {};',
    'const importPick = { on: false, ids: new Set(), notes: new Map() };',
    'let importsCache = [];',
    'const IMPORT_DELETE_COPY = createImportDeleteCopy();',
    'let currentGuideSource = null;',
  ].join('\n'), context);
  vm.runInContext(`const STAGE_NAMES = ${arrowBody(workspace, 'const STAGE_NAMES =')};`, context);
  for (const name of [
    'humanStageName', 'renderSourceDisplay', 'formatImportStats', 'sourceLabel', 'bodyStateLabel',
    'renderImportRow', 'formatStatValue', 'formatProgressStats', 'renderProgressStats', 'getImportById',
    'isTerminalState', 'statusElapsedDetail', 'formatElapsed', 'formatDateRange',
    'showProgressView', 'refreshInlineProgress', 'updateImportRow',
  ]) {
    vm.runInContext(functionSource(workspace, name), context);
  }

  const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;');
  const makeRow = () => {
    const statusCell = new Element();
    const rowEl = new Element();
    rowEl.querySelector = (sel) => (sel === '.status-cell' ? statusCell : null);
    return { rowEl, statusCell };
  };

  // 1. Live SSE error carrying status='unconfirmed', stage='finalization' updates both row and progress view.
  const idUnconf = '20261213_200001';
  const rowUnconf = makeRow();
  const guideSteps = new Element();
  context.document = {
    getElementById: (id) => (id === 'guideSteps' ? guideSteps : null),
    querySelector: (sel) => (sel.includes(idUnconf) ? rowUnconf.rowEl : null),
  };
  vm.runInContext(
    `updateImportRow(${JSON.stringify(idUnconf)}, { import_id: ${JSON.stringify(idUnconf)}, event: 'started', stage: 'execution', source_type: 'document', source_display: 'Document', generation: 1 });`,
    context
  );
  vm.runInContext(
    `updateImportRow(${JSON.stringify(idUnconf)}, { import_id: ${JSON.stringify(idUnconf)}, event: 'error', status: 'unconfirmed', stage: 'finalization', error: "this import couldn't be confirmed as finished.", generation: 1 });`,
    context
  );
  assert.ok(rowUnconf.statusCell.innerHTML.includes(esc(copy.render('journal.window.import.visible.text.unconfirmed'))));
  assert.ok(rowUnconf.statusCell.innerHTML.includes(esc(copy.render('journal.window.import.status.unconfirmed.line.finalization'))));
  assert.ok(!rowUnconf.statusCell.innerHTML.includes(esc(copy.render('journal.window.import.status.text.failed'))));
  assert.ok(guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.import.view.import.unconfirmed'))));
  assert.ok(guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.status.unconfirmed.line.finalization'))));
  assert.ok(!guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.import.view.import.failed'))));
  assert.ok(!guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.status.failed.line.execution'))));

  // 2. Retry reset: gen 2 started (no status field) clears gen 1 unconfirmed status and keeps source identity.
  vm.runInContext(
    `updateImportRow(${JSON.stringify(idUnconf)}, { import_id: ${JSON.stringify(idUnconf)}, event: 'started', stage: 'execution', generation: 2 });`,
    context
  );
  assert.ok(!guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.import.view.import.unconfirmed'))), 'gen 2 started clears gen 1 unconfirmed');
  assert.ok(!guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.import.view.import.failed'))), 'gen 2 started clears failed');
  assert.strictEqual(context.importEvents[idUnconf].source_display, 'Document', 'gen 2 preserves source_display identity');
  assert.strictEqual(context.importEvents[idUnconf].status, undefined, 'gen 2 drops prior status');

  // 3. Gen 2 live error with stage='' must not fall back to gen 1 stale importInfo.error_stage='publication'.
  vm.runInContext(
    `importsCache = [{ timestamp: ${JSON.stringify(idUnconf)}, status: 'failed', error_stage: 'publication', source_type: 'document' }];`,
    context
  );
  vm.runInContext(
    `updateImportRow(${JSON.stringify(idUnconf)}, { import_id: ${JSON.stringify(idUnconf)}, event: 'error', status: 'unconfirmed', stage: '', error: "this import couldn't be confirmed as finished.", generation: 2 });`,
    context
  );
  assert.ok(guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.import.view.import.unconfirmed'))));
  assert.ok(!guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.status.unconfirmed.line.publication'))), 'empty stage must not pull stale importInfo.error_stage');

  // 4. Live SSE error carrying status='unavailable', stage='storage' renders unavailable in row & progress view.
  const idUnavail = '20261213_200002';
  const rowUnavail = makeRow();
  context.window.location.hash = `#progress/${idUnavail}`;
  context.document = {
    getElementById: (id) => (id === 'guideSteps' ? guideSteps : null),
    querySelector: (sel) => (sel.includes(idUnavail) ? rowUnavail.rowEl : null),
  };
  vm.runInContext(
    `updateImportRow(${JSON.stringify(idUnavail)}, { import_id: ${JSON.stringify(idUnavail)}, event: 'error', status: 'unavailable', stage: 'storage', error: 'import status unavailable', generation: 1 });`,
    context
  );
  assert.ok(rowUnavail.statusCell.innerHTML.includes(esc(copy.render('journal.window.import.visible.text.status.unavailable'))));
  assert.ok(rowUnavail.statusCell.innerHTML.includes(esc(copy.render('journal.window.import.status.unavailable.line.storage'))));
  assert.ok(guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.import.view.import.status.unavailable'))));
  assert.ok(guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.status.unavailable.line.storage'))));
  assert.ok(!guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.import.view.import.failed'))));

  // 5. Same-gen authoritative reconcile with error_stage: null (no stage field) after started(execution)
  // does not leak stale 'execution' into showProgressView; subsequent live error with stage='publication'
  // clears stale error_stage; and same-gen status='success' clears stale event='error' and stage.
  const idRecon = '20261213_200003';
  const rowRecon = makeRow();
  context.window.location.hash = `#progress/${idRecon}`;
  context.document = {
    getElementById: (id) => (id === 'guideSteps' ? guideSteps : null),
    querySelector: (sel) => (sel.includes(idRecon) ? rowRecon.rowEl : null),
  };
  vm.runInContext(
    `updateImportRow(${JSON.stringify(idRecon)}, { import_id: ${JSON.stringify(idRecon)}, event: 'started', stage: 'execution', generation: 1 });`,
    context
  );
  vm.runInContext(
    `updateImportRow(${JSON.stringify(idRecon)}, { import_id: ${JSON.stringify(idRecon)}, event: 'error', status: 'failed', error: 'import failed', error_stage: null, generation: 1 }, { authoritative: true });`,
    context
  );
  assert.ok(guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.import.view.import.failed'))));
  assert.ok(!guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.status.failed.line.execution'))), 'error_stage: null must not leak earlier started stage');
  vm.runInContext(
    `updateImportRow(${JSON.stringify(idRecon)}, { import_id: ${JSON.stringify(idRecon)}, event: 'error', status: 'failed', stage: 'publication', error: 'import failed', generation: 1 });`,
    context
  );
  assert.strictEqual(context.importEvents[idRecon].error_stage, undefined, 'same-gen live error with stage clears stale error_stage');
  assert.ok(guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.status.failed.line.publication'))), 'same-gen live error stage must not be shadowed by stale error_stage: null');
  vm.runInContext(
    `updateImportRow(${JSON.stringify(idRecon)}, { import_id: ${JSON.stringify(idRecon)}, status: 'success', generation: 1 }, { authoritative: true });`,
    context
  );
  assert.strictEqual(context.importEvents[idRecon].event, undefined, 'same-gen status=success clears stale event=error');
  assert.strictEqual(context.importEvents[idRecon].stage, undefined, 'same-gen status=success clears stale stage');
  assert.ok(guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.import.view.recordings.saved'))));

  // 6. Retry after gen 1 failed also resets cleanly on gen 2 started.
  const idRetryFailed = '20261213_200004';
  const rowRetryFailed = makeRow();
  context.window.location.hash = `#progress/${idRetryFailed}`;
  context.document = {
    getElementById: (id) => (id === 'guideSteps' ? guideSteps : null),
    querySelector: (sel) => (sel.includes(idRetryFailed) ? rowRetryFailed.rowEl : null),
  };
  vm.runInContext(
    `updateImportRow(${JSON.stringify(idRetryFailed)}, { import_id: ${JSON.stringify(idRetryFailed)}, event: 'error', status: 'failed', stage: 'publication', error: 'import failed', generation: 1 });`,
    context
  );
  assert.ok(guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.import.view.import.failed'))));
  vm.runInContext(
    `updateImportRow(${JSON.stringify(idRetryFailed)}, { import_id: ${JSON.stringify(idRetryFailed)}, event: 'started', stage: 'execution', generation: 2 });`,
    context
  );
  assert.ok(!guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.import.view.import.failed'))));

  // 7. Omitted-status negative twins after a running reconcile (same generation):
  // legacy event='error' (stage='publication') still renders failed, and Apple Health
  // event='error' (stage='stopped') still renders body-stopped instead of staying stuck running.
  const idLegacy = '20261213_200005';
  const rowLegacy = makeRow();
  context.window.location.hash = `#progress/${idLegacy}`;
  context.document = {
    getElementById: (id) => (id === 'guideSteps' ? guideSteps : null),
    querySelector: (sel) => (sel.includes(idLegacy) ? rowLegacy.rowEl : null),
  };
  vm.runInContext(
    `updateImportRow(${JSON.stringify(idLegacy)}, { import_id: ${JSON.stringify(idLegacy)}, event: 'status', status: 'running', generation: 1 }, { authoritative: true });`,
    context
  );
  vm.runInContext(
    `updateImportRow(${JSON.stringify(idLegacy)}, { import_id: ${JSON.stringify(idLegacy)}, event: 'error', stage: 'publication', error: 'import failed', generation: 1 });`,
    context
  );
  assert.strictEqual(context.importEvents[idLegacy].status, undefined, 'omitted-status error must clear stale running status');
  assert.ok(guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.import.view.import.failed'))));
  assert.ok(guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.status.failed.line.publication'))));

  const idApple = '20261213_200006';
  const rowApple = makeRow();
  context.window.location.hash = `#progress/${idApple}`;
  context.document = {
    getElementById: (id) => (id === 'guideSteps' ? guideSteps : null),
    querySelector: (sel) => (sel.includes(idApple) ? rowApple.rowEl : null),
  };
  vm.runInContext(`importsCache = [{ timestamp: ${JSON.stringify(idApple)}, source_hint: 'apple_health' }];`, context);
  vm.runInContext(
    `updateImportRow(${JSON.stringify(idApple)}, { import_id: ${JSON.stringify(idApple)}, event: 'status', status: 'running', generation: 1 }, { authoritative: true });`,
    context
  );
  vm.runInContext(
    `updateImportRow(${JSON.stringify(idApple)}, { import_id: ${JSON.stringify(idApple)}, event: 'error', stage: 'stopped', error: 'it stopped before it finished.', generation: 1 });`,
    context
  );
  assert.strictEqual(context.importEvents[idApple].status, undefined, 'Apple Health omitted-status error must clear stale running status');
  assert.ok(rowApple.statusCell.innerHTML.includes('it stopped before it finished.'));
  assert.ok(guideSteps.innerHTML.includes('it stopped before it finished.'));
  assert.ok(guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.body.label.stopped'))), 'Apple Health stopped error after running reconcile must render stopped state');
  assert.ok(!guideSteps.innerHTML.includes(esc(copy.render('journal.window.import.import.view.import.failed'))));

  cases += 1;
}

async function runContentItemsAndPreviewListSeparatorsLocalized() {
  const locales = [
    ['en-US', ', '],
    ['ja', '、'],
    ['zh-Hans', '、'],
    ['my', '၊ '],
    ['th', ' '],
  ];

  for (const [locale, sep] of locales) {
    // 1. renderContentItems: attendee_names & tags use locale list separators, preserve inner commas,
    // escape HTML, and leave item.preview untouched.
    const contentItems = new Element();
    const contentCtx = makeContext({
      console,
      document: {
        documentElement: { lang: locale },
        getElementById: (id) => (id === 'contentItems' ? contentItems : null),
        addEventListener: () => {},
      },
    });
    contentCtx.window = {
      JournalFormat: {
        day: (value) => value,
        segmentTime: (segment) => segment,
      },
    };
    vm.runInContext(functionSource(contentPaneScript, 'contentCount'), contentCtx);
    vm.runInContext(functionSource(contentPaneScript, 'escapeContentHtml'), contentCtx);
    vm.runInContext(functionSource(contentPaneScript, 'stripMarkdown'), contentCtx);
    vm.runInContext(functionSource(contentPaneScript, 'renderContentItems'), contentCtx);

    const previewLine = 'Alice、Doe, Jane';
    vm.runInContext(
      `renderContentItems([
        {
          id: 'ev-1',
          title: 'Sync',
          date: '20260401',
          type: 'event',
          preview: ${JSON.stringify(previewLine)},
          meta: {
            time_range: '09:00–09:30',
            attendee_names: ['Alice', 'Doe, Jane', '<b>Bob</b>'],
          },
          segments: [],
        },
        {
          id: 'note-1',
          title: 'Plan',
          date: '20260401',
          type: 'note',
          meta: {
            tags: ['Home', 'Work, personal', '<tag>'],
          },
          segments: [],
        },
      ]);`,
      contentCtx
    );
    const expectedAttendees = `Alice${sep}Doe, Jane${sep}&lt;b&gt;Bob&lt;/b&gt;`;
    const expectedTags = `Home${sep}Work, personal${sep}&lt;tag&gt;`;
    assert.ok(
      contentItems.innerHTML.includes(expectedAttendees),
      `${locale}: attendee_names meta strip expected "${expectedAttendees}" in: ${contentItems.innerHTML}`
    );
    assert.ok(
      !contentItems.innerHTML.includes('<b>Bob</b>'),
      `${locale}: attendee HTML must stay escaped`
    );
    assert.ok(
      contentItems.innerHTML.includes(`<div class="import-content-item-preview">${previewLine}</div>`),
      `${locale}: item.preview must stay untouched`
    );
    assert.ok(
      contentItems.innerHTML.includes(expectedTags),
      `${locale}: tags meta strip expected "${expectedTags}" in: ${contentItems.innerHTML}`
    );
    assert.ok(
      !contentItems.innerHTML.includes('<tag>'),
      `${locale}: tag HTML must stay escaped`
    );

    // 2. prepareImportPreview & ImportDetail.previewSummary: localized listed_moves.from + unified guard.
    const ImportDetail = loadImportDetailModule(locale);
    const previewPanel = new Element();
    const previewBtn = new Element();
    const makePreviewContext = (sizePayload) => {
      const ctx = makeContext({
        console,
        document: {
          documentElement: { lang: locale },
          getElementById: (id) => {
            if (id === 'guidedSizePreview') return previewPanel;
            if (id === 'guidedStartBtn') return previewBtn;
            return null;
          },
          addEventListener: () => {},
        },
        fetch: async () => ({
          ok: true,
          json: async () => ({ preview_token: 'tok-1', size: sizePayload }),
        }),
      });
      return ctx;
    };

    const positiveSize = {
      recordings: 0,
      days: 0,
      other_units: null,
      listed_moves: { count: 2, from: ['Work', 'Health'] },
    };
    const posCtx = makePreviewContext(positiveSize);
    await vm.runInContext("prepareImportPreview('guided', { source_type: 'strava' }, 'k-pos', document.getElementById('guidedStartBtn'))", posCtx);
    const expectedSources = `Work${sep}Health`;
    assert.strictEqual(
      vm.runInContext('importPreviews.guided.ready', posCtx),
      true,
      `${locale}: prepareImportPreview ready=true when listed_moves has count and sources`
    );
    assert.ok(
      previewPanel.textContent.includes(expectedSources),
      `${locale}: prepareImportPreview expected "${expectedSources}" in "${previewPanel.textContent}"`
    );
    if (sep !== ', ') {
      assert.ok(
        !previewPanel.textContent.includes('Work, Health'),
        `${locale}: prepareImportPreview must not emit English ", "`
      );
    }

    const posDetail = ImportDetail.previewSummary({ size: positiveSize });
    assert.strictEqual(posDetail.ready, true, `${locale}: previewSummary ready=true`);
    assert.strictEqual(posDetail.extraLines.length, 1, `${locale}: previewSummary emits one move line`);
    assert.ok(
      posDetail.extraLines[0].includes(expectedSources),
      `${locale}: previewSummary expected "${expectedSources}" in "${posDetail.extraLines[0]}"`
    );

    const baselineSize = { recordings: 0, days: 0, other_units: null };
    const baseCtx = makePreviewContext(baselineSize);
    await vm.runInContext("prepareImportPreview('guided', { source_type: 'strava' }, 'k-base', document.getElementById('guidedStartBtn'))", baseCtx);
    const baselineText = previewPanel.textContent;
    assert.strictEqual(vm.runInContext('importPreviews.guided.ready', baseCtx), false);

    for (const [label, badMoves] of [
      ['missing from', { count: 2 }],
      ['empty from', { count: 2, from: [] }],
      ['zero count', { count: 0, from: ['Work'] }],
    ]) {
      const negSize = { recordings: 0, days: 0, other_units: null, listed_moves: badMoves };
      const negCtx = makePreviewContext(negSize);
      await vm.runInContext("prepareImportPreview('guided', { source_type: 'strava' }, 'k-neg', document.getElementById('guidedStartBtn'))", negCtx);
      assert.strictEqual(
        vm.runInContext('importPreviews.guided.ready', negCtx),
        false,
        `${locale} (${label}): prepareImportPreview ready must be false`
      );
      assert.strictEqual(
        previewPanel.textContent,
        baselineText,
        `${locale} (${label}): prepareImportPreview must match no-move baseline`
      );

      const negDetail = ImportDetail.previewSummary({ size: negSize });
      assert.strictEqual(negDetail.ready, false, `${locale} (${label}): previewSummary ready must be false`);
      assert.strictEqual(negDetail.extraLines.length, 0, `${locale} (${label}): previewSummary extraLines must be empty`);
    }

    // 3. ImportDetail.renderDetail (processingFacts -> formatUnavailablePages): array vs numeric unavailable_pages.
    const arrayHtml = ImportDetail.renderDetail({
      status: 'success',
      import_json: {},
      imported_json: {},
      unavailable_pages: [2, 5, 9],
    });
    assert.ok(
      arrayHtml.includes(`<dd>2${sep}5${sep}9</dd>`),
      `${locale}: renderDetail unavailable_pages array expected "<dd>2${sep}5${sep}9</dd>" in: ${arrayHtml}`
    );
    if (sep !== ', ') {
      assert.ok(
        !arrayHtml.includes('<dd>2, 5, 9</dd>'),
        `${locale}: renderDetail unavailable_pages must not emit English ", "`
      );
    }

    const singleHtml = ImportDetail.renderDetail({
      status: 'success',
      import_json: {},
      imported_json: {},
      unavailable_pages: [2],
    });
    assert.ok(
      singleHtml.includes('<dd>2</dd>'),
      `${locale}: single-element unavailable_pages renders without separator`
    );

    const numericHtml = ImportDetail.renderDetail({
      status: 'success',
      import_json: {},
      imported_json: {},
      unavailable_pages: 2,
    });
    assert.ok(
      !numericHtml.includes('<dd>2</dd>'),
      `${locale}: numeric unavailable_pages is omitted from processingFacts kvRow`
    );
  }

  cases += 1;
}

Promise.resolve()
  .then(runArchivePreviewUsesMemberMetrics)
  .then(runArchiveCountsKeepSavedAndProcessedDistinct)
  .then(runArchiveReturnRestoresReviewedOptionsWithoutOverwritingEdits)
  .then(runArchiveRunReferenceHonorsLaterNavigation)
  .then(runArchiveObservedProgressDoesNotFetchTwice)
  .then(runArchiveProgressTimerPausesInBackground)
  .then(async () => { cases += await require('./saved_start_dom.js')(crateDir); })
  .then(async () => { cases += await require('./import_contract_dom.js')(crateDir); })
  .then(runHistoryFilterPaginationRaces)
  .then(runHistoryReadStartsBesideTheSourceList)
  .then(runNativeFolderSelectionAndReturnRead)
  .then(runFileAndFolderChoicesUseTheSameSourceCard)
  .then(runFileChoicePreservesCancelAndRetiresFolderSelection)
  .then(runFolderChoicePreservesFileUntilAcknowledged)
  .then(runFolderReadWithNoAnswerKeepsTheSavedFolder)
  .then(runLateFolderReadCannotReplaceANewerFileChoice)
  .then(runNativeFolderBusyStateSurvivesGuideRemount)
  .then(runSourceChangeWhileUploading)
  .then(runPreviewEditRequiresNewPreview)
  .then(runPreviewWithOnlyMovesCanStartAndSaysHowMany)
  .then(runThinkingRefreshKeepsControlsAndFocus)
  .then(runRefusedFileRetry)
  .then(runNoNameSendsNothing)
  .then(runAddZipToWaitingImport)
  .then(runAddZipWithoutAnAnswer)
  .then(runQuickSubmit)
  .then(runQuickSaveFailureReadsOnce)
  .then(runGuidedSubmit)
  .then(runStravaFacetTravelsWithTheImport)
  .then(runAppleCardCarriesItsGoAheadAndRefusesWhatWontFit)
  .then(runQuickImportSendsAnAppleExportToItsCard)
  .then(runStravaFacetSaysWhatANoMeansFirst)
  .then(runStravaFacetAnswerNamesItsQuestion)
  .then(runConfirmSubmit)
  .then(runSourceTimeAndProgressIdentityStaySeparate)
  .then(runHistoryHeaderSummary)
  .then(runImportRowColumns)
  .then(runProgressPanelUpdatesOnCompletion)
  .then(runInitWaitsForTheImportList)
  .then(runHeartbeatStatusReadsOnce)
  .then(runReloadedPanelAgreesWithItsOwnSummary)
  .then(runRepeatSourceFocus)
  .then(runTerminalImportEventsNotOverwrittenByStart)
  .then(runGenerationComparisonInRowUpdates)
  .then(runShowProgressViewDoesNotReconcile)
  .then(runDistinctUnconfirmedAndUnavailablePanels)
  .then(runSingleFlightReconcile)
  .then(runNavigateToProgressIssuesOnlyOneGet)
  .then(runConnectionStateReconcile)
  .then(runRepeatSourceThenDelayedOldGenCompleted)
  .then(runShowGridResetsGuidedClientItemId)
  .then(runAuthoritativeUpdateBypassesGenerationFloor)
  .then(runLiveEventClearsStalled)
  .then(runSingularPageUnavailable)
  .then(runAudioContentItemsLinkToTranscriptsInsteadOfExpanding)
  .then(runFormatStatValueEscapesAndHandlesEmDash)
  .then(runAsyncNavigateToWithGuideFetch)
  .then(runHashChangeDedupConsumesTheFlag)
  .then(runNavigateToDropsTheFlagWhenTheFragmentDoesNotChange)
  .then(runNavigateToDoesNotReassertAStaleHash)
  .then(runRepaintSeesTheFactsThatWereStored)
  .then(runRepeatSourceFocusSurvivesTheQueuedHashChange)
  .then(runAuthoritativeRunningReadKeepsACompletedImportComplete)
  .then(runRunningReadKeepsKnownFacts)
  .then(runCanonicalReadOutranksTheGenerationFloor)
  .then(runReadWithNoStatusEndsTheRow)
  .then(runSourceListFailureEndsInTheHistoryErrorState)
  .then(runCompletionThenAQuietReadShowsThePartialNotice)
  .then(runImporterStatusAfterTerminalDoesNotReArmPendingTimer)
  .then(runImporterEventsReadTheRecordAfterATerminalEvent)
  .then(runTerminalStateCoversEveryEndState)
  .then(runGenerationFloorIsRaisedByEveryEvent)
  .then(runEveryOwnerSinkEscapes)
  .then(runDetailDropsFactsThatDoNotApply)
  .then(runDetailLeadsWithTheFileAndWhatCameIn)
  .then(runDetailPageCountMatchesItsNumber)
  .then(runLoadErrorsAreShown)
  .then(runUnavailablePanelNeverEchoesTheServer)
  .then(runSourceCardsCarryNoInlineHandler)
  .then(runMeasuredZeroIsNotUnknown)
  .then(runImportIdSelectorsEscapeQuotes)
  .then(runOwnerSinksEscapeServerDerivedPayloads)
  .then(runCheckStatusFocusLandsOnThePanel)
  .then(runStalledRowNamesTheImportId)
  .then(runGenerationFloorIsPruned)
  .then(runImportDetailDeleteButton)
  .then(runImportDeleteDialog)
  .then(runNeverStartedDeleteDialog)
  .then(runImportSetDialogListsFiveThenMore)
  .then(runImportDeleteSaysOnceThatAHiddenDayStaysHidden)
  .then(runImportSelectMode)
  .then(runImportSetRefusalsStaySelected)
  .then(runAlreadyImportedCopyNamesOnlyALiveImport)
  .then(runAppleImportEndsInItsOwnWords)
  .then(runPhotoFallbackNoticeRendersOnLeadsCard)
  .then(runFinishReceiptRendersOnLeadsCard)
  .then(runLeadsCardBrowseByKindLinkRules)
  .then(runOutcomeStagesAndDetailCards)
  .then(runLiveSseOutcomeStatusAndRetryTransitions)
  .then(runContentItemsAndPreviewListSeparatorsLocalized)
  .then(() => console.log(`DOM CASES: ${cases} passed`))
  .catch((error) => {
    console.error(error.stack || error);
    process.exitCode = 1;
  });
