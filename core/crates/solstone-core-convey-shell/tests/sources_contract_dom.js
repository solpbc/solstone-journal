// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Sources on the view contract, under plain Node: the real fragment and
// script, mounted through the real view contract and read store, in a
// stand-in page with focus, a media query and reads the cases answer by hand.
// sources_dom.js runs these after its own cases.
//
// Every compare of two elements is `assert.ok(a === b, …)` with a tag in the
// message: a failing case reports a line, never a diff of the page.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');
const { loadMoves } = require('./moves_dom.js');
const harness = require('./source_detail_harness.js');

const ORIGIN = 'http://journal.test';
const CLIENTS = '/app/network/api/clients';
const PLAUD = '/app/settings/api/plaud';
const GRANOLA = '/app/settings/api/granola';
const GARMIN = '/app/settings/api/garmin';
const BLUESKY = '/app/settings/api/bluesky';
const EMAIL = '/app/sources/api/email';
const PHOTOS = '/app/sources/photos/api/state';
const FOLDERS = '/app/sources/api/folders';
const IMPORTS = '/app/import/api/list?needs_review=1&per_page=100';
const CATALOG = '/app/sources/api/catalog';
const PLAUD_SYNC = '/app/settings/api/sync';
const PLAUD_KEEP = '/app/import/api/keep-originals';
const FIRST_READS = [CLIENTS, PLAUD, GRANOLA, GARMIN, BLUESKY, EMAIL, PHOTOS, FOLDERS, IMPORTS, CATALOG];

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    error.message = `${name}: ${error.message}`;
    throw error;
  }
}

// ---- a small document

class Target {
  constructor() { this.listeners = new Map(); }
  addEventListener(type, fn, options) {
    const capture = typeof options === 'boolean' ? options : !!options?.capture;
    const list = this.listeners.get(type) || [];
    if (!list.some((l) => l.fn === fn && l.capture === capture)) list.push({ fn, capture });
    this.listeners.set(type, list);
  }
  removeEventListener(type, fn, options) {
    const capture = typeof options === 'boolean' ? options : !!options?.capture;
    const list = this.listeners.get(type) || [];
    this.listeners.set(type, list.filter((l) => !(l.fn === fn && l.capture === capture)));
  }
  listenerCount() {
    let n = 0;
    this.listeners.forEach((list) => { n += list.length; });
    return n;
  }
  fire(event) {
    for (const entry of [...(this.listeners.get(event.type) || [])]) entry.fn.call(this, event);
  }
}

class TextNode {
  constructor(text) { this.nodeType = 3; this.data = String(text); this.parentNode = null; }
  get textContent() { return this.data; }
}

function simpleMatch(el, part) {
  const re = /([a-zA-Z][a-zA-Z0-9-]*)|#([\w-]+)|\.([\w-]+)|\[([\w-]+)(?:=["']?([^\]"']*)["']?)?\]/g;
  let m;
  let any = false;
  while ((m = re.exec(part))) {
    any = true;
    if (m[1] && el.tagName !== m[1].toUpperCase()) return false;
    if (m[2] && el.getAttribute('id') !== m[2]) return false;
    if (m[3] && !(el.getAttribute('class') || '').split(/\s+/).includes(m[3])) return false;
    if (m[4]) {
      if (!el.hasAttribute(m[4])) return false;
      if (m[5] !== undefined && el.getAttribute(m[4]) !== m[5]) return false;
    }
  }
  return any;
}

class Element extends Target {
  constructor(doc, tagName) {
    super();
    this.ownerDocument = doc;
    this.nodeType = 1;
    this.tagName = tagName.toUpperCase();
    this.attrs = new Map();
    this.childNodes = [];
    this.parentNode = null;
    this.style = {};
    this.value = '';
    this.checked = false;
    this.disabled = false;
    this.hidden = false;
  }
  get children() { return this.childNodes.filter((n) => n.nodeType === 1); }
  get className() { return this.getAttribute('class') || ''; }
  set className(v) { this.setAttribute('class', v); }
  get id() { return this.getAttribute('id') || ''; }
  set id(value) { this.setAttribute('id', value); }
  setAttribute(k, v) { this.attrs.set(k, String(v)); }
  getAttribute(k) { return this.attrs.has(k) ? this.attrs.get(k) : null; }
  hasAttribute(k) { return this.attrs.has(k); }
  removeAttribute(k) { this.attrs.delete(k); }
  get textContent() { return this.childNodes.map((n) => n.textContent).join(''); }
  set textContent(v) {
    [...this.childNodes].forEach((n) => this.removeChild(n));
    if (String(v ?? '')) this.appendChild(new TextNode(v));
  }
  get isConnected() {
    let at = this;
    while (at.parentNode) at = at.parentNode;
    return at === this.ownerDocument.documentElement;
  }
  contains(node) {
    for (let at = node; at; at = at.parentNode) if (at === this) return true;
    return false;
  }
  appendChild(node) {
    if (node.parentNode) node.parentNode.removeChild(node);
    node.parentNode = this;
    this.childNodes.push(node);
    return node;
  }
  removeChild(node) {
    const i = this.childNodes.indexOf(node);
    if (i >= 0) this.childNodes.splice(i, 1);
    node.parentNode = null;
    this.ownerDocument.dropFocusFrom(node);
    return node;
  }
  replaceChildren(...nodes) {
    [...this.childNodes].forEach((n) => this.removeChild(n));
    nodes.forEach((n) => this.appendChild(n));
  }
  // Walked in a loop, not a closure: while the engine compiles a closure in
  // the background it keeps the closure's matches, and through `parentNode`
  // the tree they came from.
  querySelectorAll(selector) {
    const parts = selector.split(',').map((one) => one.trim());
    const out = [];
    const pending = [this];
    while (pending.length) {
      const el = pending.pop();
      if (el !== this) {
        for (const part of parts) {
          if (simpleMatch(el, part)) { out.push(el); break; }
        }
      }
      const kids = el.children;
      for (let i = kids.length - 1; i >= 0; i -= 1) pending.push(kids[i]);
    }
    return out;
  }
  querySelector(selector) { return this.querySelectorAll(selector)[0] || null; }
  closest(selector) {
    for (let at = this; at; at = at.parentNode) if (at.nodeType === 1 && simpleMatch(at, selector)) return at;
    return null;
  }
  focusable() {
    return ['A', 'BUTTON', 'INPUT'].includes(this.tagName) || this.hasAttribute('tabindex');
  }
  scrollIntoView() {
    this.scrolledIntoView = (this.scrolledIntoView || 0) + 1;
  }
  focus() {
    if (!this.isConnected || !this.focusable()) return;
    this.ownerDocument.activeElement = this;
  }
  click() {
    const event = { type: 'click', target: this, button: 0, defaultPrevented: false, preventDefault() { this.defaultPrevented = true; } };
    for (let at = this; at; at = at.parentNode) at.fire(event);
    return event;
  }
}

function makeDocument() {
  const doc = new Target();
  doc.title = 'sources - journal';
  doc.createElement = (tag) => new Element(doc, tag);
  doc.createTextNode = (text) => new TextNode(text);
  doc.documentElement = new Element(doc, 'html');
  doc.body = new Element(doc, 'body');
  doc.documentElement.appendChild(doc.body);
  doc.activeElement = doc.body;
  doc.getElementById = (id) => doc.documentElement.querySelector('#' + id);
  doc.querySelector = (s) => doc.documentElement.querySelector(s);
  // Focus on a node the page takes out goes to the page, as a browser does.
  doc.dropFocusFrom = (node) => {
    for (let at = doc.activeElement; at; at = at.parentNode) {
      if (at === node) { doc.activeElement = doc.body; return; }
    }
  };
  return doc;
}

function abortError() {
  const error = new Error('The operation was aborted');
  error.name = 'AbortError';
  return error;
}

// ---- the journal the page reads

function device(label, minutesAgo) {
  return {
    display_label: label, owner_label: '', device_label: label, kind: 'cert',
    last_accepted_ingest_at: new Date(Date.now() - minutesAgo * 60000).toISOString(),
    source_delivery: { audio: { state: 'current', last_accepted_ingest_at: new Date(Date.now() - minutesAgo * 60000).toISOString() } },
    reported: { platform: 'linux', device_type: 'desktop' },
    capture_state: 'active', unassessed_reason: null,
  };
}

function makePage(env, { wide = true, withApi = false, withShell = false, withRouter = false } = {}) {
  const doc = makeDocument();
  const window = new Target();
  const calls = [];
  const errors = [];
  const timers = new Map();
  let serial = 0;
  window.document = doc;
  window.location = { href: ORIGIN + '/app/sources/', pathname: '/app/sources/', search: '', hash: '', origin: ORIGIN };
  window.setTimeout = (fn, _ms) => { serial += 1; timers.set(serial, fn); return serial; };
  window.clearTimeout = (id) => { timers.delete(id); };
  window.setInterval = window.setTimeout;
  window.clearInterval = window.clearTimeout;
  const media = new Target();
  media.matches = !wide;
  media.media = '(max-width: 700px)';
  window.matchMedia = (query) => { media.query = query; return media; };
  window.JournalFormat = { namedMonth: (label) => label };
  window.logError = (error, context) => { errors.push({ error, context }); };
  // A read the case answers: `call.answer(status, body)`, or hand the
  // response over now and the body later with `call.respond(status)`.
  window.fetch = (url, init = {}) => new Promise((resolve, reject) => {
    const call = {
      url: String(url),
      method: String(init.method || 'GET').toUpperCase(),
      bodyObj: init.body ? JSON.parse(init.body) : null,
      aborted: false,
      settled: false,
      respond(status) {
        let bodyDone;
        const body = new Promise((done) => { bodyDone = done; });
        call.body = (value) => bodyDone(value);
        call.settled = true;
        resolve({ ok: status === 200, status, redirected: false, headers: jsonHeaders, json: () => body, text: async () => JSON.stringify(await body) });
      },
      answer(status, value) {
        if (call.settled) return;
        call.settled = true;
        resolve({ ok: status === 200, status, redirected: false, headers: jsonHeaders, json: async () => value, text: async () => JSON.stringify(value) });
      },
    };
    if (init.signal) {
      const onAbort = () => { call.aborted = true; if (!call.settled) { call.settled = true; reject(abortError()); } };
      if (init.signal.aborted) onAbort();
      else init.signal.addEventListener('abort', onAbort, { once: true });
    }
    calls.push(call);
  });

  const jsonHeaders = { get: (name) => (String(name).toLowerCase() === 'content-type' ? 'application/json' : null) };

  const shellMain = doc.createElement('main');
  shellMain.setAttribute('id', 'main-content');
  shellMain.setAttribute('tabindex', '-1');
  doc.body.appendChild(shellMain);

  if (withRouter) {
    window.scrollY = 0;
    window.scrollTo = () => {};
    window.performance = { mark() {} };
    window.history = {
      state: null,
      scrollRestoration: 'auto',
      pushState(st, _title, url) {
        window.history.state = st;
        if (url) {
          const parsed = new URL(url, ORIGIN + '/');
          window.location.href = parsed.href;
          window.location.pathname = parsed.pathname;
          window.location.search = parsed.search;
          window.location.hash = parsed.hash;
        }
      },
      replaceState(st, _title, url) {
        window.history.state = st;
        if (url) {
          const parsed = new URL(url, ORIGIN + '/');
          window.location.href = parsed.href;
          window.location.pathname = parsed.pathname;
          window.location.search = parsed.search;
          window.location.hash = parsed.hash;
        }
      },
    };
    window.__solEarly = null; // the shell's first script sets it
    window.__SOL_ENTRY_TABLE__ = {
      views: {
        sources: { contract: true, fragment: '/app/sources/workspace.html', scripts: [], styles: [] },
      },
    };
    window.solShellData = {
      apps: [{ name: 'sources', label: 'Sources', workspace_url: '/app/sources/workspace.html' }],
    };
  }

  const context = journalContext({
    window, document: doc, location: window.location,
    URL, URLSearchParams, AbortController, AbortSignal, DOMException, Headers, Response, Map, Set, Promise, WeakMap,
    console, Math, Number, String, Object, Array, Boolean, Date, Intl, JSON, Error, TypeError, RegExp, Symbol,
    setTimeout: window.setTimeout, clearTimeout: window.clearTimeout,
    fetch: window.fetch,
    performance: window.performance || { mark() {} },
  });
  context.globalThis = window;
  const shell = path.join(env.manifestDir, 'assets/static');
  // The real read bounds and early-read adoption, where a case asks for them.
  if (withApi || withShell) vm.runInContext(fs.readFileSync(path.join(shell, 'api.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(shell, 'store.js'), 'utf8'), context);
  if (withShell) {
    window.appEvents = { linkLost: () => false, onLink: () => () => {}, verify: async () => true };
    vm.runInContext(fs.readFileSync(path.join(shell, 'continuity.js'), 'utf8'), context);
    const app = fs.readFileSync(path.join(shell, 'app.js'), 'utf8');
    const interval = /\n {2}visibleInterval\(fn, ms,[\s\S]*?\n {2}\},\n/.exec(app)[0];
    vm.runInContext(`window.AppServices = {${interval}};`, context);
  }
  context.window.JournalClock ??= { today: () => '20260101' };
  loadMoves(context);
  vm.runInContext(fs.readFileSync(path.join(shell, 'views.js'), 'utf8'), context);
  if (withShell) vm.runInContext(fs.readFileSync(path.join(shell, 'writes.js'), 'utf8'), context);
  if (withRouter) vm.runInContext(fs.readFileSync(path.join(shell, 'router.js'), 'utf8'), context);
  vm.runInContext(env.frameScript, context, { filename: 'selective_sync_frame.js' });

  const page = {
    window, doc, media, calls, errors, timers, main: shellMain,
    windowKeys: () => Object.keys(window).sort(),
    // The router's place(): the fragment's markup, scripts taken out.
    place() {
      shellMain.replaceChildren();
      const root = doc.createElement('main');
      root.setAttribute('id', 'sources-root');
      root.setAttribute('class', 'sources-page');
      root.setAttribute('tabindex', '-1');
      shellMain.appendChild(root);
    },
    loadScript() {
      vm.runInContext(env.script, context, { filename: 'sources.js' });
    },
    loadEmailScript() {
      vm.runInContext(env.emailScript, context, { filename: 'email_source.js' });
    },
    loadPhotosScript() {
      vm.runInContext(env.photosScript, context, { filename: 'photos_source.js' });
    },
    loadFolderPhotosScript() {
      vm.runInContext(env.folderPhotosScript, context, { filename: 'folder_photos_source.js' });
    },
    loadGranolaScript() {
      vm.runInContext(env.granolaScript, context, { filename: 'granola_source.js' });
    },
    loadPlaudScript() {
      vm.runInContext(env.plaudScript, context, { filename: 'plaud_source.js' });
    },
    loadGarminScript() {
      vm.runInContext(env.garminScript, context, { filename: 'garmin_source.js' });
    },
    loadBlueskyScript() {
      vm.runInContext(env.blueskyScript, context, { filename: 'bluesky_source.js' });
    },
    async mount() {
      page.ready = [];
      page.view = await window.SolViews.mount('sources', { reportReady: (s) => page.ready.push(s) });
      await settle();
      return page.view;
    },
    root: () => doc.getElementById('sources-root'),
    reads: () => calls.filter((c) => c.url === CLIENTS && c.method === 'GET'),
    readsOf: (url) => calls.filter((c) => c.url === url && c.method === 'GET'),
    answerSyncs({
      plaud = [200, { connected: false, syncing: false }],
      granola = [200, { connected: false, syncing: false }],
      garmin = [200, { available: true, connected: false, syncing: false }],
      bluesky = [200, { accounts: [] }],
      email = [200, { source: 'email', state: 'ready_to_set_up', phase: 'not_connected', connected: false, syncing: false }],
      photos = [200, { source: 'photos', state: 'ready_to_set_up', substate: 'never_set_up', capable_device_kinds: [], devices: [], scan: {}, choice: {}, ranges: {}, left_out: { total: 0, reasons: {} }, progress: {} }],
      folders = [200, { folders: [] }],
      imports = [200, { imports: [], active_uploads: [] }],
      catalog = [200, {
        version: 1,
        waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 },
        syncs: [
          { slug: 'granola', name: 'Granola', description: 'meeting notes', icon: 'file-text', status: 'available', status_label: 'not connected', href: '/app/sources/granola', synonyms: ['meetings'] },
        ],
        categories: [{ slug: 'popular', label: 'popular' }, { slug: 'all', label: 'all' }],
        importers: [
          { slug: 'day_one', name: 'Day One', description: 'journal', icon: 'book-open', scope_label: 'one-time import', categories: ['popular'], synonyms: [], family: [], popular: true, heavy_desktop: false, href: '/app/import/#guide/day_one' },
          { slug: 'evernote', name: 'Evernote', description: 'notes', icon: 'file-text', scope_label: 'one-time import', categories: ['notes'], synonyms: ['enex'], family: [], popular: false, heavy_desktop: false, href: '/app/import/#guide/evernote' },
        ],
        devices: [],
        devices_unavailable: false,
        device_sources: [],
      }],
    } = {}) {
      calls.filter((c) => c.url === PLAUD && !c.settled).forEach((c) => c.answer(plaud[0], plaud[1]));
      calls.filter((c) => c.url === GRANOLA && !c.settled).forEach((c) => c.answer(granola[0], granola[1]));
      calls.filter((c) => c.url === GARMIN && !c.settled).forEach((c) => c.answer(garmin[0], garmin[1]));
      calls.filter((c) => c.url === BLUESKY && !c.settled).forEach((c) => c.answer(bluesky[0], bluesky[1]));
      calls.filter((c) => c.url === EMAIL && !c.settled).forEach((c) => c.answer(email[0], email[1]));
      calls.filter((c) => c.url === PHOTOS && !c.settled).forEach((c) => c.answer(photos[0], photos[1]));
      calls.filter((c) => c.url === FOLDERS && !c.settled).forEach((c) => c.answer(folders[0], folders[1]));
      calls.filter((c) => c.url === IMPORTS && !c.settled).forEach((c) => c.answer(imports[0], imports[1]));
      calls.filter((c) => c.url === CATALOG && !c.settled).forEach((c) => c.answer(catalog[0], catalog[1]));
    },
    last: () => calls.filter((c) => c.url === CLIENTS && c.method === 'GET').slice(-1)[0],
    runTimers() {
      const pending = [...timers.entries()];
      timers.clear();
      pending.forEach(([, fn]) => { if (typeof fn === 'function') fn(); });
    },
    leave() {
      window.SolViews.dispose();
      shellMain.replaceChildren();
      const home = doc.createElement('section');
      home.setAttribute('id', 'home');
      shellMain.appendChild(home);
    },
  };
  return page;
}

function flush() {
  return new Promise((resolve) => setImmediate(resolve));
}

async function settle() {
  for (let i = 0; i < 8; i += 1) await flush();
}

async function boot(env, options) {
  const p = makePage(env, options);
  p.loadScript();
  p.place();
  await p.mount();
  return p;
}

function tagOf(node) {
  if (!node) return 'none';
  return node.tagName + (node.id ? '#' + node.id : '') + (node.className ? '.' + node.className.split(/\s+/).join('.') : '');
}

function focusIsSomewhere(p, label) {
  const active = p.doc.activeElement;
  assert.ok(active && active !== p.doc.body, `${label}: focus is never on the body (it is on ${tagOf(active)})`);
}

// Run from sources_dom.js: answers with the number of cases.
module.exports = async function sourcesContractCases(manifestDir) {
  const workspace = fs.readFileSync(path.join(manifestDir, 'assets/sources/workspace.html'), 'utf8');
  const frameScript = fs.readFileSync(path.join(manifestDir, 'assets/sources/selective_sync_frame.js'), 'utf8');
  const emailScript = fs.readFileSync(path.join(manifestDir, 'assets/sources/email_source.js'), 'utf8');
  const photosScript = fs.readFileSync(path.join(manifestDir, 'assets/sources/photos_source.js'), 'utf8');
  const folderPhotosScript = fs.readFileSync(path.join(manifestDir, 'assets/sources/folder_photos_source.js'), 'utf8');
  const granolaScript = fs.readFileSync(path.join(manifestDir, 'assets/sources/granola_source.js'), 'utf8');
  const plaudScript = fs.readFileSync(path.join(manifestDir, 'assets/sources/plaud_source.js'), 'utf8');
  const garminScript = fs.readFileSync(path.join(manifestDir, 'assets/sources/garmin_source.js'), 'utf8');
  const blueskyScript = fs.readFileSync(path.join(manifestDir, 'assets/sources/bluesky_source.js'), 'utf8');
  const script = fs.readFileSync(path.join(manifestDir, 'assets/sources/sources.js'), 'utf8');
  const env = { manifestDir, frameScript, emailScript, photosScript, folderPhotosScript, granolaScript, plaudScript, garminScript, blueskyScript, script, workspace };

  await test('the fragment declares the contract and its first reads', async () => {
    assert.ok(workspace.includes('<!-- view-contract -->'), 'the view-contract marker');
    assert.ok(workspace.includes(`<!-- first-read: /app/sources/ -> ${FIRST_READS.join(' ')} -->`), 'the first reads');
    assert.ok(workspace.includes(`<!-- first-read: /app/sources/email -> ${EMAIL} -->`), 'the email detail first read');
    assert.ok(workspace.includes(`<!-- first-read: /app/sources/photos -> ${PHOTOS} -->`), 'the photos detail first read');
    assert.ok(workspace.includes(`<!-- first-read: /app/sources/granola -> ${GRANOLA} -->`), 'the granola detail first read');
    assert.ok(workspace.includes(`<!-- first-read: /app/sources/plaud -> ${PLAUD} ${PLAUD_SYNC} ${PLAUD_KEEP} -->`), 'the plaud detail first reads');
    assert.ok(workspace.includes(`<!-- first-read: /app/sources/garmin -> ${GARMIN} -->`), 'the garmin detail first read');
    assert.ok(workspace.includes(`<!-- first-read: /app/sources/bluesky -> ${BLUESKY} -->`), 'the bluesky detail first read');
  });

  await test('the script only registers: nothing reads, draws, listens or times at load', async () => {
    const p = makePage(env);
    p.place();
    const keys = p.windowKeys();
    const listeners = p.window.listenerCount() + p.doc.listenerCount();
    p.loadScript();
    assert.strictEqual(p.calls.length, 0, 'no read at load');
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global at load');
    assert.strictEqual(p.media.listenerCount(), 0, 'no media listener at load');
    assert.strictEqual(p.window.listenerCount() + p.doc.listenerCount(), listeners, 'no listener at load');
    assert.strictEqual(p.timers.size, 0, 'no timer at load');
    assert.strictEqual(p.root().childNodes.length, 0, 'nothing is drawn');
    assert.strictEqual(p.window.SolViews.registered('sources'), true, 'it registers');
  });

  await test('a mount reads clients, syncs, folders, and pending imports once through the store, draws device cards and reports content', async () => {
    const p = await boot(env);
    assert.strictEqual(p.reads().length, 1, 'one clients read');
    assert.strictEqual(p.readsOf(PLAUD).length, 1, 'one plaud read');
    assert.strictEqual(p.readsOf(GRANOLA).length, 1, 'one granola read');
    assert.strictEqual(p.readsOf(GARMIN).length, 1, 'one garmin read');
    assert.strictEqual(p.readsOf(BLUESKY).length, 1, 'one bluesky read');
    assert.strictEqual(p.readsOf(EMAIL).length, 1, 'one email read');
    assert.strictEqual(p.readsOf(PHOTOS).length, 1, 'one photos read');
    assert.strictEqual(p.readsOf(FOLDERS).length, 1, 'one folders read');
    assert.strictEqual(p.readsOf(IMPORTS).length, 1, 'one imports read');
    assert.strictEqual(p.readsOf(CATALOG).length, 1, 'one catalog read');
    assert.ok(p.reads()[0].url === CLIENTS, 'of the clients, by its absolute address');
    assert.strictEqual(p.media.listenerCount(), 0, 'device cards need no matchMedia layout listener');
    p.reads()[0].answer(200, { clients: [device('studio', 5)] });
    p.answerSyncs();
    await settle();
    assert.strictEqual(p.root().querySelector('table'), null, 'no sparse matrix table is drawn');
    assert.strictEqual(p.root().querySelectorAll('article.sources-device').length, 1, 'one device card is drawn');
    assert.ok(p.root().querySelector('.sources-syncs') !== null, 'the syncs section is drawn');
    assert.strictEqual(p.root().querySelector('.sources-waiting'), null, 'waiting strip collapses when calm');
    assert.deepStrictEqual(p.ready, ['content'], 'ready as content');
    assert.strictEqual(p.errors.length, 0, 'no error');
  });

  for (const [label, status, body, state] of [
    ['no devices', 200, { clients: [] }, 'empty'],
    ['a failed read', 503, { reason_code: 'unavailable' }, 'error'],
    ['an unreadable device', 200, { clients: [Object.assign(device('studio', 5), { unassessed_reason: 'activity_unreadable' })] }, 'error'],
  ]) {
    await test(`${label} draws and reports ${state}`, async () => {
      const p = await boot(env);
      p.reads()[0].answer(status, body);
      p.answerSyncs();
      await settle();
      assert.deepStrictEqual(p.ready, [state]);
      assert.ok(p.root().querySelector('.sources-syncs') !== null, 'syncs still renders alongside devices state');
      if (state === 'empty') assert.ok(p.root().querySelector('.sources-empty') !== null, 'the empty state');
      if (state === 'error') assert.ok(p.root().querySelector('.sources-retry') !== null, 'the error state');
    });
  }

  await test('devices render as per-device cards across desktop and mobile without any table', async () => {
    for (const wide of [true, false]) {
      const p = await boot(env, { wide });
      p.reads()[0].answer(200, { clients: [device('studio', 5), device('phone', 8)] });
      p.answerSyncs();
      await settle();
      assert.strictEqual(p.root().querySelector('table'), null, `no table (wide=${wide})`);
      assert.strictEqual(p.root().querySelectorAll('article.sources-device').length, 2, `one card each (wide=${wide})`);
    }
  });

  await test('dispose leaves no listener, timer, read or global, and a second mount in the same document works', async () => {
    const p = makePage(env);
    p.loadScript();
    p.place();
    const keys = p.windowKeys();
    const listeners = p.window.listenerCount() + p.doc.listenerCount();
    await p.mount();
    p.reads()[0].answer(200, { clients: [device('studio', 5)] });
    p.answerSyncs();
    await settle();
    const view = p.view;
    p.leave();
    await settle();
    assert.deepStrictEqual(JSON.parse(JSON.stringify(view.ctx.held())), { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 });
    assert.strictEqual(p.media.listenerCount(), 0, 'no media listener');
    assert.strictEqual(p.window.listenerCount() + p.doc.listenerCount(), listeners, 'no listener stays');
    assert.strictEqual(p.timers.size, 0, 'no timer stays');
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global stays');
    // Again, in the same document.
    p.place();
    await p.mount();
    assert.strictEqual(p.reads().length, 2, 'the second mount reads its own');
    p.reads()[1].answer(200, { clients: [device('studio', 5)] });
    p.answerSyncs();
    await settle();
    assert.strictEqual(p.root().querySelectorAll('article.sources-device').length, 1, 'and draws');
    assert.deepStrictEqual(p.ready, ['content']);
  });

  await test('leaving while the reads are out aborts them, and their late answers draw nothing', async () => {
    const p = await boot(env);
    const allCalls = [...p.calls];
    assert.strictEqual(allCalls.length, FIRST_READS.length, 'all first reads in flight');
    const root = p.root();
    p.leave();
    await settle();
    const before = root.textContent;
    assert.ok(allCalls.every((c) => c.aborted), 'every read is aborted');
    allCalls.forEach((c) => { c.settled = false; });
    p.reads()[0].answer(200, { clients: [device('studio', 5)] });
    p.answerSyncs();
    await settle();
    assert.strictEqual(root.textContent, before, 'the old root draws nothing after leave');
    assert.strictEqual(root.querySelectorAll('article.sources-device').length, 0, 'late answers draw no device cards');
    assert.ok(p.doc.getElementById('home') !== null, 'the page stays the next view');
    assert.deepStrictEqual(p.ready, [], 'no readiness');
    assert.strictEqual(p.errors.length, 0, 'no error');
  });

  await test('leaving after the answer and before its body draws nothing', async () => {
    const p = await boot(env);
    const call = p.reads()[0];
    p.answerSyncs();
    const root = p.root();
    call.respond(200);
    await settle();
    p.leave();
    await settle();
    const before = root.textContent;
    call.body({ clients: [device('studio', 5)] });
    await settle();
    assert.strictEqual(root.textContent, before, 'the old root draws nothing after leave');
    assert.strictEqual(root.querySelectorAll('article.sources-device').length, 0, 'late body draws no device cards');
    assert.deepStrictEqual(p.ready, [], 'no readiness');
  });

  await test('a mount that throws part-way takes back what it added, and a second try mounts clean', async () => {
    const p = makePage(env);
    p.loadScript();
    let threw = false;
    try { await p.mount(); } catch (_) { threw = true; }
    assert.ok(threw, 'the mount throws without root');
    assert.strictEqual(p.window.SolViews.current(), null, 'nothing is mounted');
    assert.strictEqual(p.calls.length, 0, 'it read nothing');
    p.place();
    await p.mount();
    assert.strictEqual(p.reads().length, 1, 'the second try reads');
  });

  await test('"try again" makes a read of its own: never the early read that answered, nor one from an earlier arrival', async () => {
    const p = makePage(env, { withApi: true });
    const unreadable = { clients: [Object.assign(device('studio', 5), { unassessed_reason: 'activity_unreadable' })] };
    const mkEarly = (body) => ({
      response: Promise.resolve({ ok: true, status: 200, redirected: false, headers: { get: () => 'application/json' }, json: async () => body }),
      controller: null,
      startedAt: Date.now(),
      expect: 'json',
    });
    p.window.__solEarly = {
      view: 'sources',
      claimed: true,
      stats: {},
      reads: {
        [ORIGIN + CLIENTS]: mkEarly(unreadable),
        [ORIGIN + PLAUD]: mkEarly({ connected: false, syncing: false }),
        [ORIGIN + GRANOLA]: mkEarly({ connected: false, syncing: false }),
        [ORIGIN + GARMIN]: mkEarly({ available: true, connected: false, syncing: false }),
        [ORIGIN + BLUESKY]: mkEarly({ accounts: [] }),
        [ORIGIN + EMAIL]: mkEarly({ source: 'email', state: 'ready_to_set_up', phase: 'not_connected', connected: false, syncing: false }),
        [ORIGIN + PHOTOS]: mkEarly({ source: 'photos', state: 'ready_to_set_up', substate: 'never_set_up', devices: [], scan: {}, ranges: {}, left_out: { total: 0, reasons: {} }, progress: {} }),
        [ORIGIN + FOLDERS]: mkEarly({ folders: [] }),
        [ORIGIN + IMPORTS]: mkEarly({ imports: [], active_uploads: [] }),
        [ORIGIN + CATALOG]: mkEarly({
          version: 1,
          waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 },
          syncs: [],
          categories: [],
          importers: [],
          devices: [],
          devices_unavailable: false,
          device_sources: [],
        }),
      },
    };
    p.loadScript();
    p.place();
    await p.mount();
    assert.strictEqual(p.calls.length, 0, 'the first load takes all early reads and asks nothing');
    assert.strictEqual(p.window.__solEarly.stats.adopted, FIRST_READS.length, 'adopted all early reads');
    assert.deepStrictEqual(Object.keys(p.window.__solEarly.reads), [], 'all early reads are taken');
    assert.deepStrictEqual(p.ready, ['error'], 'it drew the unreadable device as the error state');
    p.root().querySelector('.sources-retry').click();
    assert.strictEqual(p.reads().length, 1, '"try again" asks the journal');
    p.reads()[0].answer(200, { clients: [device('studio', 5)] });
    await settle();
    assert.strictEqual(p.root().querySelectorAll('article.sources-device').length, 1, 'and draws its own answer');
    // An arrival after that one: no early read is left to take.
    p.leave();
    await settle();
    p.place();
    await p.mount();
    assert.strictEqual(p.reads().length, 2, 'the next arrival reads its own');
    p.reads()[1].answer(503, {});
    p.answerSyncs();
    await settle();
    p.root().querySelector('.sources-retry').click();
    assert.strictEqual(p.reads().length, 3, 'and its "try again" reads again');
    assert.ok(p.reads()[2] !== p.reads()[1], 'a new request, not the answered one');
  });

  // ---- focus, after a retry

  await test('"try again" that fails again keeps focus on "try again"; one that draws devices puts it on the view', async () => {
    const p = await boot(env);
    p.reads()[0].answer(503, {});
    p.answerSyncs();
    await settle();
    let retry = p.root().querySelector('.sources-retry');
    retry.focus();
    retry.click();
    p.last().answer(503, {});
    await settle();
    focusIsSomewhere(p, 'after a retry that fails');
    retry = p.root().querySelector('.sources-retry');
    assert.ok(p.doc.activeElement === retry, `focus on the new "try again" (it is on ${tagOf(p.doc.activeElement)})`);
    retry.click();
    p.last().answer(200, { clients: [device('studio', 5)] });
    await settle();
    focusIsSomewhere(p, 'after a retry that draws');
    assert.ok(p.doc.activeElement === p.root(), `focus on the view's root (it is on ${tagOf(p.doc.activeElement)})`);
    assert.deepStrictEqual(p.ready, ['error', 'content'], 'once it is drawn the view counts as loaded');
  });

  await test('waiting strip retry refetches failed pending imports and collapses once calm', async () => {
    const p = await boot(env);
    p.reads()[0].answer(200, { clients: [device('studio', 5)] });
    p.answerSyncs({ imports: [503, { error: 'unavailable' }] });
    await settle();
    let retry = p.root().querySelector('[data-retry-waiting]');
    assert.ok(retry !== null, 'degraded retry button shown when imports list fails');
    retry.focus();
    retry.click();
    assert.strictEqual(p.readsOf(IMPORTS).length, 2, 'retry refetches pending imports');
    assert.strictEqual(p.reads().length, 1, 'retry skips healthy clients read');
    p.readsOf(IMPORTS)[1].answer(200, { imports: [], active_uploads: [] });
    await settle();
    assert.strictEqual(p.root().querySelector('.sources-waiting'), null, 'waiting strip collapses cleanly after recovery');
    focusIsSomewhere(p, 'after waiting retry collapses');
  });

  await test('/app/sources/email mounts through the shared selective-sync frame and disposes cleanly', async () => {
    const p = makePage(env, { withShell: true });
    p.window.location.href = ORIGIN + '/app/sources/email';
    p.window.location.pathname = '/app/sources/email';
    p.place();
    const keys = p.windowKeys();
    p.loadEmailScript();
    p.loadScript();
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global added when loading email detail + sources');
    await p.mount();
    assert.strictEqual(p.readsOf(EMAIL).length, 1, 'one email status read');
    assert.strictEqual(p.reads().length, 0, 'does not read clients on detail route');
    p.readsOf(EMAIL)[0].answer(200, {
      source: 'email',
      state: 'setting_up',
      phase: 'scanning',
      provider: 'gmail',
      account: 'maya.chen@gmail.com',
      connected: true,
      syncing: true,
      scan: { complete: false, paused: false, checked: 100, total: 500, sent_found: 12, eligible_sent: 12, earliest_month: 'march 2020', bodies_read: 0 },
      sync: { active: false, done: 0, total: 0 },
      accounting: { sent_total: 12, in_journal: 0, removed_by_owner: 0, outside_choice: 12, left_out: { total: 0, calendar_responses: 0, automatic_replies: 0, drafts: 0, delivery_reports: 0 } },
      runs: [],
    });
    await settle();
    assert.deepStrictEqual(p.ready, ['content'], 'email detail reports content');
    assert.strictEqual(p.timers.size, 1, 'polling timer scheduled while scanning');
    const view = p.view;
    p.leave();
    await settle();
    assert.deepStrictEqual(JSON.parse(JSON.stringify(view.ctx.held())), { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 });
    assert.strictEqual(p.timers.size, 0, 'polling timer cleared on dispose');
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global left after dispose');
  });

  await test('/app/sources/folders/{folder_id}?device_cid=... mounts folder_photos_source.js and disposes cleanly', async () => {
    const p = makePage(env, { withShell: true });
    p.window.location.href = ORIGIN + '/app/sources/folders/f-1?device_cid=sha256%3Aaaa';
    p.window.location.pathname = '/app/sources/folders/f-1';
    p.window.location.search = '?device_cid=sha256%3Aaaa';
    p.place();
    const keys = p.windowKeys();
    p.loadFolderPhotosScript();
    p.loadScript();
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global added when loading folder photos detail + sources');
    await p.mount();
    const statusUrl = '/app/sources/api/folders/f-1/photos/status?device_cid=sha256%3Aaaa';
    assert.strictEqual(p.readsOf(statusUrl).length, 1, 'one folder photo status read');
    assert.strictEqual(p.reads().length, 0, 'does not read clients on folder photos detail route');
    p.readsOf(statusUrl)[0].answer(200, {
      contract_version: 1,
      collection: { kind: 'folder', device_cid: 'sha256:aaa', folder_id: 'f-1' },
      display_name: 'Trips',
      state: 'setting_up',
      substate: 'scanning',
      interpretation: null,
      keep_originals: false,
      selection_revision: null,
      attention: null,
      device_attention: [{ cid: 'sha256:aaa', name: 'Laptop', device_kind: 'linux', connected: true, access_state: 'authorized', waiting_on_device: 0, attention_code: null }],
      counts: { selected: 0, selected_originals: 0, received: 0, in_journal: 0, pending_analysis: 0, waiting_on_device: 0, available: 0, unavailable: 0, left_out: 0, moved_to_trash_by_owner: 0, left_out_reasons: {} },
      history_estimates: {},
      upgrade_state: 'pending_choice',
      recognized_export: null,
      dashboard: {
        chosen_range: null,
        range_start_at: null,
        facet: null,
        scan_items_checked: 10,
        scan_items_total: 100,
        last_scan_at: null,
        last_upload_at: null,
        duplicates_matched: 0,
        availability_breakdown: { cloud_only: 0, offline_referenced: 0, unavailable: 0, cloud_waiting: 0, unsupported_original: 0 },
        extra_kept_by_range: {},
        reviewable_counts: { undated: 0, uncertain: 0, left_out: 0 },
        upgraded_from_existing_folder: false,
        thinking_ready: true,
        band4_paused: false,
        device_label: 'Laptop',
        has_legacy_folder_activity: false,
        is_mixed_file_folder: false,
      },
    });
    await settle();
    assert.deepStrictEqual(p.ready, ['content'], 'folder photos detail reports content');
    assert.strictEqual(p.timers.size, 1, 'polling timer scheduled while scanning');
    const view = p.view;
    p.leave();
    await settle();
    assert.deepStrictEqual(JSON.parse(JSON.stringify(view.ctx.held())), { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 });
    assert.strictEqual(p.timers.size, 0, 'polling timer cleared on dispose');
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global left after dispose');
  });

  await test('/app/sources/photos mounts through the shared selective-sync frame and disposes cleanly', async () => {
    const p = makePage(env, { withShell: true });
    p.window.location.href = ORIGIN + '/app/sources/photos';
    p.window.location.pathname = '/app/sources/photos';
    p.place();
    const keys = p.windowKeys();
    p.loadPhotosScript();
    p.loadScript();
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global added when loading photos detail + sources');
    await p.mount();
    assert.strictEqual(p.readsOf(PHOTOS).length, 1, 'one photos state read');
    assert.strictEqual(p.reads().length, 0, 'does not read clients on photos detail route');
    p.readsOf(PHOTOS)[0].answer(200, {
      source: 'photos',
      state: 'setting_up',
      substate: 'scanning',
      devices: [{ cid: 'dev-1', name: 'Test Phone', kind: 'iphone', connected: true, access_state: 'authorized', icloud_waiting_count: 0 }],
      scan: { items_checked: 200, items_total: 1000, earliest_item_at: '2023-04-01T00:00:00Z', photos_brought_in_so_far: 0, paused: false },
      choice: { range: null, range_start_at: null, can_widen: true },
      ranges: {},
      left_out: { total: 0, reasons: {} },
      progress: { chosen_total: 0, arrived: 0, in_journal: 0, waiting_on_phone: 0, moved_to_trash_by_owner: 0 },
      band4_paused: false,
      thinking_ready: true,
      profile_pics_enabled: false,
    });
    await settle();
    assert.deepStrictEqual(p.ready, ['content'], 'photos detail reports content');
    assert.strictEqual(p.timers.size, 1, 'polling timer scheduled while scanning');
    const view = p.view;
    p.leave();
    await settle();
    assert.deepStrictEqual(JSON.parse(JSON.stringify(view.ctx.held())), { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 });
    assert.strictEqual(p.timers.size, 0, 'polling timer cleared on dispose');
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global left after dispose');
  });

  await test('/app/sources/granola mounts through the shared selective-sync frame and disposes cleanly', async () => {
    const p = makePage(env, { withShell: true });
    p.window.location.href = ORIGIN + '/app/sources/granola';
    p.window.location.pathname = '/app/sources/granola';
    p.place();
    const keys = p.windowKeys();
    p.loadGranolaScript();
    p.loadScript();
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global added when loading granola detail + sources');
    await p.mount();
    assert.strictEqual(p.readsOf(GRANOLA).length, 1, 'one granola status read');
    assert.strictEqual(p.reads().length, 0, 'does not read clients on granola detail route');
    p.readsOf(GRANOLA)[0].answer(200, {
      connected: true,
      syncing: true,
      meetings: 4,
      last_sync: '2026-11-25T21:00:00Z',
      last_added: '2026-11-25T20:00:00Z',
      attention: null,
      attention_code: null,
    });
    await settle();
    assert.deepStrictEqual(p.ready, ['content'], 'granola detail reports content');
    assert.strictEqual(p.timers.size, 1, 'polling timer scheduled while syncing');
    const view = p.view;
    p.leave();
    await settle();
    assert.deepStrictEqual(JSON.parse(JSON.stringify(view.ctx.held())), { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 });
    assert.strictEqual(p.timers.size, 0, 'polling timer cleared on dispose');
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global left after dispose');
  });

  await test('/app/sources/plaud mounts through the shared selective-sync frame with all three first reads and disposes cleanly', async () => {
    const p = makePage(env, { withShell: true });
    p.window.location.href = ORIGIN + '/app/sources/plaud';
    p.window.location.pathname = '/app/sources/plaud';
    p.place();
    const keys = p.windowKeys();
    p.loadPlaudScript();
    p.loadScript();
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global added when loading plaud detail + sources');
    await p.mount();
    assert.strictEqual(p.readsOf(PLAUD).length, 1, 'one plaud status read');
    assert.strictEqual(p.readsOf(PLAUD_SYNC).length, 1, 'one sync prefs read');
    assert.strictEqual(p.readsOf(PLAUD_KEEP).length, 1, 'one keep-originals read');
    assert.strictEqual(p.reads().length, 0, 'does not read clients on plaud detail route');
    p.readsOf(PLAUD)[0].answer(200, {
      connected: true,
      enabled: true,
      syncing: true,
      recordings: 7,
      account_label: 'Alex',
      last_sync: '2026-11-25T21:00:00Z',
      last_added: '2026-11-25T20:00:00Z',
      attention: null,
      attention_code: null,
    });
    p.readsOf(PLAUD_SYNC)[0].answer(200, { plaud: { available: true, enabled: true } });
    p.readsOf(PLAUD_KEEP)[0].answer(200, { keep_originals: { plaud: true } });
    await settle();
    assert.deepStrictEqual(p.ready, ['content'], 'plaud detail reports content');
    assert.strictEqual(p.timers.size, 1, 'polling timer scheduled while syncing');
    const view = p.view;
    p.leave();
    await settle();
    assert.deepStrictEqual(JSON.parse(JSON.stringify(view.ctx.held())), { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 });
    assert.strictEqual(p.timers.size, 0, 'polling timer cleared on dispose');
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global left after dispose');
  });

  const CARDS = {
    version: 1, waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 }, categories: [], devices: [], devices_unavailable: false,
    syncs: [{ slug: 'granola', name: 'Granola', status: 'available', status_label: 'not connected', href: '/app/sources/granola' }],
    importers: [
      { slug: 'day_one', name: 'Day One', popular: true, href: '/app/import/#guide/day_one' },
      { slug: 'evernote', name: 'Evernote', popular: false, href: '/app/import/#guide/evernote' },
    ],
    device_sources: [{ slug: 'screenshots', name: 'Screenshots' }],
  };
  // The list, as an owner opens it at `address` with what was kept of it.
  async function listAt(kept, { search = '', hash = '' } = {}) {
    const p = makePage(env, { withShell: true });
    p.window.solPlaces = { arriving: () => kept, drew() {} };
    Object.assign(p.window.location, { search, hash, href: ORIGIN + '/app/sources/' + search + hash });
    p.place();
    p.loadScript();
    await p.mount();
    p.last().answer(200, { clients: [Object.assign(device('laptop', 5), { cid: 'c-1' })] });
    p.readsOf(CATALOG)[0].answer(200, CARDS);
    await settle();
    p.cards = () => p.root().querySelectorAll('[data-discovery-slug]').map((card) => card.getAttribute('data-discovery-slug'));
    p.rest = async () => {
      p.answerSyncs();
      await settle();
      p.runTimers();
      await settle();
      assert.deepStrictEqual(p.errors.map(({ error }) => String(error)), []);
    };
    p.typed = () => p.doc.getElementById('sources-discovery-search').value;
    return p;
  }

  await test('sources opens with the search and the list it was left with, and does not follow the address it was first opened at', async () => {
    const p = await listAt({ search: 'ever', showAll: true }, { search: '?add=day_one', hash: '#add' });
    assert.deepStrictEqual([p.typed(), p.cards()], ['ever', ['evernote']], 'as soon as the cards are drawn');
    await p.rest();
    assert.deepStrictEqual([p.typed(), p.cards()], ['ever', ['evernote']]);
    assert.strictEqual(p.root().querySelectorAll('[data-highlighted]').length, 0);
    assert.strictEqual([p.root(), ...p.root().querySelectorAll('[id], [data-place]')].some((node) => node.scrolledIntoView), false);
    assert.deepStrictEqual(JSON.parse(JSON.stringify(p.view.ctx.kept.save())), { state: { search: 'ever', showAll: true } });
    p.doc.getElementById('sources-discovery-search').value = '';
    p.doc.getElementById('sources-discovery-search').fire({ type: 'input' });
    assert.ok(p.cards().includes('evernote') && p.cards().includes('day_one'), 'all of them, as it was left');
    assert.strictEqual(p.view.ctx.kept.save().state.search, '');
  });

  await test('sources opened by an address goes to the card it names', async () => {
    const p = await listAt(null, { search: '?add=evernote' });
    await p.rest();
    const card = p.root().querySelector('[data-place="importer:evernote"]');
    assert.ok(card.scrolledIntoView && card.hasAttribute('data-highlighted') && p.doc.activeElement === card);
  });

  await test('the focus stays where it is in sources each time an answer draws the list again', async () => {
    const find = (p, place, part) => (place ? p.root().querySelector(`[data-place="${place}"]`) : p.root()).querySelector(part) || null;
    for (const [what, at, kept] of [
      ['a card', (p) => p.root().querySelector('[data-place="importer:day_one"]')],
      ['a card that is no link', (p) => p.root().querySelector('[data-place="device_source:screenshots"]')],
      ['a device', (p) => p.root().querySelector('[data-place="device:c-1"]')],
      ['show all', (p) => find(p, null, '[data-place-part="show-all"]')],
      ['the search', (p) => find(p, null, '[data-place-part="search"]')],
      ['start over', (p) => find(p, null, '[data-place-part="reset"]'), { search: 'no such thing', showAll: false }],
    ]) {
      const p = await listAt(kept || null);
      const before = at(p);
      assert.ok(before, what);
      if (!before.focusable()) before.setAttribute('tabindex', '-1');
      before.focus();
      await p.rest();
      assert.notStrictEqual(at(p), before, `${what} is drawn again`);
      assert.strictEqual(p.doc.activeElement, at(p), what);
    }
  });

  await test('what is typed on a page of one source is not kept with its address', async () => {
    const p = makePage(env, { withShell: true });
    p.window.location.href = ORIGIN + '/app/sources/garmin';
    p.window.location.pathname = '/app/sources/garmin';
    p.place();
    p.loadGarminScript();
    p.loadScript();
    await p.mount();
    assert.deepStrictEqual(Object.keys(p.view.ctx.kept), []);
  });

  await test('/app/sources/garmin mounts through the shared selective-sync frame and disposes cleanly', async () => {
    const p = makePage(env, { withShell: true });
    p.window.location.href = ORIGIN + '/app/sources/garmin';
    p.window.location.pathname = '/app/sources/garmin';
    p.place();
    const keys = p.windowKeys();
    p.loadGarminScript();
    p.loadScript();
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global added when loading garmin detail + sources');
    await p.mount();
    assert.strictEqual(p.readsOf(GARMIN).length, 1, 'one garmin status read');
    assert.strictEqual(p.reads().length, 0, 'does not read clients on garmin detail route');
    p.readsOf(GARMIN)[0].answer(200, {
      available: true,
      connected: true,
      syncing: true,
      key_expires_on: '2027-06-01',
      key_expiring_soon: false,
      last_sync: '2026-11-25T21:00:00Z',
      last_added: '2026-11-25T20:00:00Z',
      attention: null,
      attention_code: null,
      days_covered: 12,
      workouts: 3,
      backfill: { complete: false, reached_day: '20261110' },
      runs: [],
    });
    await settle();
    p.readsOf(GARMIN + '/body-facet')[0].answer(200, { offer: null });
    await settle();
    assert.deepStrictEqual(p.ready, ['content'], 'garmin detail reports content');
    assert.strictEqual(p.timers.size, 1, 'polling timer scheduled while syncing');
    const view = p.view;
    p.leave();
    await settle();
    assert.deepStrictEqual(JSON.parse(JSON.stringify(view.ctx.held())), { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 });
    assert.strictEqual(p.timers.size, 0, 'polling timer cleared on dispose');
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global left after dispose');
  });

  await test('production router.js lifecycle preserves same-path popstate isolation, cross-path handoff, and zero-leak dispose', async () => {
    const p = makePage(env, { withRouter: true, withShell: true });
    const mkChooseSnap = (fid, cid, label) => ({
      contract_version: 1,
      collection: { kind: 'folder', device_cid: cid, folder_id: fid },
      display_name: `Folder ${fid}`,
      state: 'setting_up',
      substate: 'choose',
      interpretation: 'mixed',
      keep_originals: false,
      selection_revision: null,
      attention: null,
      device_attention: [{ cid, name: label, device_kind: 'linux', connected: true, access_state: 'authorized', waiting_on_device: 0, attention_code: null }],
      counts: { selected: 0, selected_originals: 0, received: 0, in_journal: 0, pending_analysis: 0, waiting_on_device: 0, available: 0, unavailable: 0, left_out: 0, moved_to_trash_by_owner: 0, left_out_reasons: {} },
      history_estimates: {
        '30d': { photos: 4, segments: 1, days: 1, thoughts: 1, delta_photos: 4, delta_segments: 1, delta_days: 1, delta_thoughts: 1, covered: false, earliest_date: '2026-11-10' },
        '6m': { photos: 8, segments: 2, days: 2, thoughts: 2, delta_photos: 8, delta_segments: 2, delta_days: 2, delta_thoughts: 2, covered: false, earliest_date: '2026-06-10' },
        '1y': { photos: 10, segments: 3, days: 3, thoughts: 3, delta_photos: 10, delta_segments: 3, delta_days: 3, delta_thoughts: 3, covered: false, earliest_date: '2026-01-10' },
        all: { photos: 12, segments: 4, days: 4, thoughts: 4, delta_photos: 12, delta_segments: 4, delta_days: 4, delta_thoughts: 4, covered: false, earliest_date: '2025-05-01' },
        none: { photos: 0, segments: 0, days: 0, thoughts: 0, delta_photos: 0, delta_segments: 0, delta_days: 0, delta_thoughts: 0, covered: false, earliest_date: null },
      },
      upgrade_state: 'pending_choice',
      recognized_export: null,
      dashboard: {
        chosen_range: null,
        range_start_at: null,
        facet: null,
        scan_items_checked: 12,
        scan_items_total: 12,
        last_scan_at: null,
        last_upload_at: null,
        duplicates_matched: 0,
        availability_breakdown: { cloud_only: 0, offline_referenced: 0, unavailable: 0, cloud_waiting: 0, unsupported_original: 0 },
        extra_kept_by_range: {},
        reviewable_counts: { undated: 0, uncertain: 0, left_out: 0 },
        upgraded_from_existing_folder: false,
        thinking_ready: true,
        band4_paused: false,
        device_label: label,
        has_legacy_folder_activity: false,
        is_mixed_file_folder: false,
      },
    });
    const mkSteadySnap = (fid, cid, label) => Object.assign(mkChooseSnap(fid, cid, label), {
      state: 'on',
      substate: 'steady',
      history_estimates: {
        '30d': { photos: 4, segments: 1, days: 1, thoughts: 1, delta_photos: 0, delta_segments: 0, delta_days: 0, delta_thoughts: 0, covered: true, earliest_date: '2026-11-10' },
        '6m': { photos: 8, segments: 2, days: 2, thoughts: 2, delta_photos: 4, delta_segments: 1, delta_days: 1, delta_thoughts: 1, covered: false, earliest_date: '2026-06-10' },
        '1y': { photos: 10, segments: 3, days: 3, thoughts: 3, delta_photos: 6, delta_segments: 2, delta_days: 2, delta_thoughts: 2, covered: false, earliest_date: '2026-01-10' },
        all: { photos: 12, segments: 4, days: 4, thoughts: 4, delta_photos: 8, delta_segments: 3, delta_days: 3, delta_thoughts: 3, covered: false, earliest_date: '2025-05-01' },
      },
      dashboard: Object.assign(mkChooseSnap(fid, cid, label).dashboard, { chosen_range: '30d' }),
    });

    p.window.mountWorkspaceFragment = async () => {
      p.window.SolViews.dispose();
      p.place();
      await p.mount();
    };

    const setLoc = (pathname, search = '') => {
      p.window.location.pathname = pathname;
      p.window.location.search = search;
      p.window.location.hash = '';
      p.window.location.href = ORIGIN + pathname + search;
    };

    setLoc('/app/sources/folders/f-1', '?device_cid=sha256%3Adev1');
    p.place();
    p.loadFolderPhotosScript();
    p.loadScript();
    await p.mount();
    p.window.solRouter.start('sources', '<!-- view-contract -->');

    // Capture post-router.start() baseline (excluding the mounted view's own popstate listener).
    const firstView = p.view;
    // The page's first change sets up what counts cut-off changes, once for the
    // life of the page: that is no view's to take down.
    const first = p.window.apiJson('/api/none', { method: 'POST' });
    p.calls.at(-1).answer(200, {});
    await first;
    const baseWindowKeys = p.windowKeys();
    const baseWinListeners = p.window.listenerCount() - 1;
    const baseDocListeners = p.doc.listenerCount();

    const statusA = '/app/sources/api/folders/f-1/photos/status?device_cid=sha256%3Adev1';
    assert.strictEqual(p.readsOf(statusA).length, 1);
    p.readsOf(statusA)[0].answer(200, mkChooseSnap('f-1', 'sha256:dev1', 'Laptop A'));
    await settle();

    // Submit choose form on A -> keep configure POST delayed.
    const formA = p.root().querySelector('form');
    formA.fire({ type: 'submit', preventDefault() {} });
    await flush();
    const cfgCalls = () => p.calls.filter((c) => c.method === 'POST' && c.url === '/app/sources/api/folders/f-1/photos/configure');
    assert.strictEqual(cfgCalls().length, 1);
    assert.strictEqual(cfgCalls()[0].bodyObj.device_cid, 'sha256:dev1');

    // Same-path popstate to device B: router.js leaves the view mounted; folder_photos_source resets cleanly.
    setLoc('/app/sources/folders/f-1', '?device_cid=sha256%3Adev2');
    p.window.fire({ type: 'popstate' });
    await settle();
    assert.ok(p.window.SolViews.current() === firstView, 'same-path popstate stays on the mounted view under router.js');
    const statusB = '/app/sources/api/folders/f-1/photos/status?device_cid=sha256%3Adev2';
    assert.strictEqual(p.readsOf(statusB).length, 1);
    p.readsOf(statusB)[0].answer(200, mkChooseSnap('f-1', 'sha256:dev2', 'Desktop B'));
    await settle();

    // Resolve delayed configure from A; verify B stays on dev2 with enabled submit, then submit B.
    cfgCalls()[0].answer(200, mkSteadySnap('f-1', 'sha256:dev1', 'Laptop A'));
    await settle();
    assert.strictEqual(p.root().querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev2');
    assert.strictEqual(p.root().querySelector('[data-action="choose-submit"]').disabled, false);
    p.root().querySelector('form').fire({ type: 'submit', preventDefault() {} });
    await flush();
    assert.strictEqual(cfgCalls().length, 2, 'B submits once after delayed A settles');
    assert.strictEqual(cfgCalls()[1].bodyObj.device_cid, 'sha256:dev2');
    cfgCalls()[1].answer(200, mkSteadySnap('f-1', 'sha256:dev2', 'Desktop B'));
    await settle();

    // Same-path popstate to &action=history opens widen with zero extra POSTs.
    setLoc('/app/sources/folders/f-1', '?device_cid=sha256%3Adev2&action=history');
    p.window.fire({ type: 'popstate' });
    await settle();
    assert.strictEqual(p.readsOf(statusB).length, 2);
    p.readsOf(statusB)[1].answer(200, mkSteadySnap('f-1', 'sha256:dev2', 'Desktop B'));
    await settle();
    assert.notStrictEqual(p.root().querySelector('[data-widen-panel]'), null, 'same-path &action=history opens widen');
    assert.strictEqual(cfgCalls().length, 2, 'opening &action=history sends zero POSTs');

    // Cross-path popstate to /app/sources/folders/f-2: f-1 stays until f-2 has
    // what it opens with, and f-2 takes that answer instead of asking again.
    setLoc('/app/sources/folders/f-2', '?device_cid=sha256%3Adev9');
    p.window.fire({ type: 'popstate' });
    await settle();
    const statusF2 = '/app/sources/api/folders/f-2/photos/status?device_cid=sha256%3Adev9';
    assert.strictEqual(p.readsOf(statusF2).length, 1);
    assert.ok(p.window.SolViews.current() === firstView, 'f-1 stays until f-2 can be drawn');
    p.readsOf(statusF2)[0].answer(200, mkSteadySnap('f-2', 'sha256:dev9', 'Mac C'));
    await settle();
    assert.strictEqual(p.readsOf(statusF2).length, 1, 'f-2 is read exactly once');
    assert.deepStrictEqual(
      JSON.parse(JSON.stringify(firstView.ctx.held())),
      { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 },
      'leaving f-1 view disposed with zero held resources'
    );
    const secondView = p.view;
    assert.ok(secondView !== firstView, 'router.js mounted a fresh view for f-2');
    assert.strictEqual(p.root().querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev9');

    // Cross-path popstate to /app/sources/ disposes f-2 cleanly and leaves zero view leaks after final leave().
    setLoc('/app/sources/', '');
    p.window.fire({ type: 'popstate' });
    await settle();
    assert.ok(p.window.SolViews.current() === secondView, 'f-2 stays until the list can be drawn');
    p.reads().at(-1).answer(200, { clients: [device('studio', 5)] });
    await settle();
    assert.deepStrictEqual(
      JSON.parse(JSON.stringify(secondView.ctx.held())),
      { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 },
      'leaving f-2 view disposed with zero held resources'
    );
    assert.strictEqual(p.readsOf(statusF2).length, 1, 'leaving f-2 did not issue extra folder status reads');
    const overviewView = p.view;
    p.leave();
    await settle();
    assert.deepStrictEqual(
      JSON.parse(JSON.stringify(overviewView.ctx.held())),
      { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 }
    );
    assert.strictEqual(p.timers.size, 0, 'zero timers leaked after router dispose');
    assert.strictEqual(p.window.listenerCount(), baseWinListeners, 'window listeners match post-router.start() baseline');
    assert.strictEqual(p.doc.listenerCount(), baseDocListeners, 'document listeners match post-router.start() baseline');
    assert.deepStrictEqual(p.windowKeys(), baseWindowKeys, 'window globals match post-router.start() baseline');
    assert.deepStrictEqual(p.errors, [], 'no router or view errors recorded');
  });

  await test('/app/sources/?add=<slug> and #add survive router settleAfterMove microtask, respond to hashchange, and dispose cleanly', async () => {
    const p = makePage(env);
    p.window.location.href = ORIGIN + '/app/sources/?add=evernote';
    p.window.location.pathname = '/app/sources/';
    p.window.location.search = '?add=evernote';
    p.window.location.hash = '';
    p.place();
    const listeners = p.window.listenerCount();
    const keys = p.windowKeys();
    p.loadScript();
    await p.mount();
    p.reads()[0].answer(200, { clients: [device('studio', 5)] });
    p.answerSyncs();
    await settle();

    // Simulate router.js settleAfterMove focusing the view root in a microtask after ready().
    p.root().focus();
    assert.ok(p.doc.activeElement === p.root(), 'router settleAfterMove focuses view root first');
    assert.strictEqual(p.timers.size, 1, 'deep-link macrotask scheduled via ctx.setTimeout');

    // Macrotask fires after settleAfterMove: highlights & focuses non-popular importer card.
    p.runTimers();
    const target = p.root().querySelector('[data-discovery-slug="evernote"]');
    assert.notStrictEqual(target, null, 'non-popular evernote auto-expanded for ?add=evernote');
    assert.strictEqual(target.getAttribute('data-highlighted'), 'true');
    assert.ok(p.doc.activeElement === target, '?add=<slug> focus wins after settleAfterMove');
    assert.ok(target.scrolledIntoView >= 1, '?add=<slug> scrolled into view');

    // Same-path hashchange to #add scrolls & focuses search without remounting.
    p.window.location.search = '';
    p.window.location.hash = '#add';
    p.window.fire({ type: 'hashchange' });
    assert.strictEqual(p.timers.size, 1, 'hashchange schedules macrotask');
    p.runTimers();
    const search = p.root().querySelector('.sources-discovery-search');
    assert.ok(p.doc.activeElement === search, 'same-path #add hashchange focuses discovery search');

    // Dispose cleans up hashchange listener and any pending timer cleanly.
    const view = p.view;
    p.window.fire({ type: 'hashchange' });
    assert.strictEqual(p.timers.size, 1);
    p.leave();
    await settle();
    assert.deepStrictEqual(JSON.parse(JSON.stringify(view.ctx.held())), { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 });
    assert.strictEqual(p.timers.size, 0, 'pending deep-link timer cleared on dispose');
    assert.strictEqual(p.window.listenerCount(), listeners, 'hashchange listener removed on dispose');
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global left after dispose');
  });

  // ---- the list in the shell's own scripts

  const ANSWERS = {
    [CLIENTS]: { clients: [device('studio', 5)] },
    [PLAUD]: { connected: false, syncing: false },
    [GRANOLA]: { connected: false, syncing: false },
    [GARMIN]: { available: true, connected: false, syncing: false },
    [BLUESKY]: { accounts: [] },
    [EMAIL]: { source: 'email', state: 'ready_to_set_up', phase: 'not_connected', connected: false, syncing: false },
    [PHOTOS]: { source: 'photos', state: 'ready_to_set_up', substate: 'never_set_up', devices: [], scan: {}, choice: {}, ranges: {}, left_out: { total: 0, reasons: {} }, progress: {} },
    [FOLDERS]: { folders: [] },
    [IMPORTS]: { imports: [], active_uploads: [] },
    [CATALOG]: {
      version: 1, waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 }, syncs: [],
      categories: [{ slug: 'popular', label: 'popular' }], devices: [], devices_unavailable: false, device_sources: [],
      importers: [{ slug: 'day_one', name: 'Day One', description: 'journal', icon: 'book-open', scope_label: 'one-time import', categories: ['popular'], synonyms: [], family: [], popular: true, heavy_desktop: false, href: '/app/import/#guide/day_one' }],
    },
  };
  const LOCKED = {
    source: 'email', state: 'needs_attention', phase: 'needs_attention', provider: 'microsoft', auth_mode: 'microsoft_graph',
    account: 'maya@example.com', connected: true, sign_in_custody: { system: 'ubuntu 24.04' }, attention_reason: 'keyring_locked',
  };
  await test('replies in reverse and a catalog retry keep the email that unlocked in between', async () => {
    const sources = require('../assets/sources/sources.js');
    const p = makePage(env);
    p.place();
    const pending = new Map();
    let poll;
    const opts = {
      now: Date.now(), timeZone: 'UTC',
      fetch: (url) => new Promise((resolve) => pending.set(url, resolve)),
      every(fn) { poll = fn; return () => { poll = null; }; },
    };
    const answer = (url, status, body) => {
      pending.get(url)({ status, json: async () => body });
      pending.delete(url);
    };
    const load = sources.load(p.doc, p.root(), opts);
    for (const url of [...FIRST_READS].reverse()) {
      answer(url, url === CATALOG ? 503 : 200, url === EMAIL ? LOCKED : ANSWERS[url]);
      await flush();
    }
    const first = await load;
    assert.strictEqual(first.body, ANSWERS[CLIENTS]);
    assert.strictEqual(first.status, 200);
    assert.strictEqual(first.email.body, LOCKED);
    assert.strictEqual(first.folders.body, ANSWERS[FOLDERS]);
    const retry = sources.load(p.doc, p.root(), opts, true);
    assert.deepStrictEqual([...pending.keys()], [CATALOG]);
    const unlock = poll();
    answer(EMAIL, 200, ANSWERS[EMAIL]);
    await unlock;
    assert.strictEqual(poll, null);
    answer(CATALOG, 200, ANSWERS[CATALOG]);
    const next = await retry;
    assert.strictEqual(next.catalog.body, ANSWERS[CATALOG]);
    assert.strictEqual(next.email.body, ANSWERS[EMAIL]);
    assert.strictEqual(poll, null);
  });

  await test('folder links keep focus within their own device and folder across redraws', async () => {
    const sources = require('../assets/sources/sources.js');
    for (const link of ['.sources-folder-browse', '.sources-folder-status']) {
      const p = makePage(env);
      p.place();
      const folders = ['first', 'second'].map((device_id) => ({
        device_id, id: 'shared', name: 'Projects', items_count: 1, backfill_active: true,
      }));
      const draw = () => sources.render(p.doc, p.root(), {
        clients: { status: 200, body: { clients: [] } }, folders: { status: 200, body: { folders } },
      }, { now: Date.now(), timeZone: 'UTC' });
      const second = () => p.root().querySelector('[data-device-cid="second"]');
      draw();
      second().querySelector(link).focus();
      draw();
      assert.ok(p.doc.activeElement === second().querySelector(link), link);
      folders[1].items_count = 0;
      folders[1].backfill_active = false;
      draw();
      assert.ok(p.doc.activeElement === second(), 'link gone, folder remains');
      folders.pop();
      draw();
      assert.ok(p.doc.activeElement === p.root(), 'never jump to a different device');
    }
  });

  async function listPage(answers = {}) {
    const h = harness(manifestDir, (url) => ({ body: h.answers[url] }), '', '', { list: true });
    h.answers = { ...ANSWERS, ...answers };
    h.asked = (from) => h.calls.slice(from).map((call) => call.url);
    await h.settle();
    return h;
  }
  const row = (h, id) => h.root.querySelector(`[data-sync="${id}"]`);
  const unavailable = (h) => Object.keys({ photos: 1, email: 1, granola: 1, plaud: 1, garmin: 1, bluesky: 1 })
    .filter((id) => row(h, id)?.querySelector('.ss-pill')?.getAttribute('data-state') === 'unavailable').join(' ');

  await test('what the view says it needs is what opening each page asks for', async () => {
    const list = await listPage();
    const folder = '/app/sources/api/folders/f-1/photos/status';
    for (const [at, script, usable = []] of [
      ['', ''], ['nothing-here', ''], ['constructor', ''],
      ['email', 'email_source.js'], ['photos', 'photos_source.js', [404]], ['granola', 'granola_source.js'],
      ['plaud', 'plaud_source.js'], ['garmin', 'garmin_source.js'], ['bluesky', 'bluesky_source.js'], ['oura', 'oura_source.js'],
      ['home-assistant', 'home_assistant.js'], ['lunchmoney', 'lunchmoney.js'], ['lunchmoney/', 'lunchmoney.js'],
      ['folders/f-1', 'folder_photos_source.js', [400, 404]],
      ['folders/f-1?action=history&device_cid=sha256%3Aaaa+b', 'folder_photos_source.js', [400, 404]],
    ]) {
      const h = harness(manifestDir, () => ({ status: 500, body: {} }), '', script, { list: true, path: at });
      await h.settle();
      const route = new URL('/app/sources/' + at, ORIGIN);
      const named = [];
      // Asked from the list, so an address taken from the page would show.
      await list.view.needs({ pathname: route.pathname, search: route.search }, async (url, options) => { named.push([url, Array.from(options.usable)]); });
      assert.deepStrictEqual(named.map((one) => one[1]), [usable], at);
      assert.ok(h.calls.some((call) => call.url === named[0][0]), at + ' asks for ' + named[0][0]);
      if (at.startsWith('folders')) assert.ok(named[0][0].startsWith(folder));
      h.dispose();
    }
    await assert.rejects(list.view.needs({ pathname: '/app/sources/' }, () => Promise.reject(new Error('no answer'))));
    list.dispose();
  });

  await test('on return the list is read again: a row that failed comes back, a change is drawn, and what was typed stays', async () => {
    const h = await listPage({ [GRANOLA]: null });
    h.readFails = (call) => call.url === PLAUD;
    h.dispose();
    h.mount();
    await h.settle();
    assert.strictEqual(unavailable(h), 'granola plaud');
    const search = h.root.querySelector('.sources-discovery-search');
    search.focus();
    h.type('.sources-discovery-search', 'day');
    search.setSelectionRange(1, 2);
    h.readFails = false;
    h.answers[GRANOLA] = { connected: true, syncing: false };
    const before = h.calls.length;
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.deepStrictEqual(h.asked(before).sort(), [...FIRST_READS].sort());
    assert.strictEqual(unavailable(h), '');
    assert.strictEqual(row(h, 'granola').querySelector('.ss-pill').getAttribute('data-state'), 'setting_up');
    const again = h.root.querySelector('.sources-discovery-search');
    assert.strictEqual(again.value, 'day');
    assert.ok(h.doc.activeElement === again);
    assert.deepStrictEqual([again.selectionStart, again.selectionEnd], [1, 2]);
    h.dispose();
  });

  await test('a return with no answer leaves the list, one with nothing new draws nothing, and a refusal shows', async () => {
    const h = await listPage({ [GRANOLA]: { connected: true, syncing: false } });
    const drawn = row(h, 'granola');
    const back = async (ms = 0) => {
      h.setHidden(true);
      h.setHidden(false);
      await h.advance(ms);
    };
    await back();
    for (const fails of [true, 502, 503, 504]) {
      h.readFails = fails;
      await back();
    }
    assert.ok(row(h, 'granola') === drawn, 'the same row');
    assert.strictEqual(unavailable(h), '');
    h.readFails = false;
    await h.advance(60000);
    await back();
    assert.ok(row(h, 'granola') !== drawn, 'how long ago is drawn again');
    h.readFails = 500;
    await back();
    assert.ok(unavailable(h).includes('granola'));
    h.dispose();
  });

  await test('a first load that the time away cut short is read again', async () => {
    const h = harness(manifestDir, (url) => ({ body: ANSWERS[url] }), '', '', { list: true });
    h.readFails = (call) => call.url === GRANOLA;
    h.readTakes = 3000;
    await h.settle();
    h.setHidden(true);
    h.setHidden(false);
    h.readFails = false;
    await h.advance(10000);
    assert.strictEqual(unavailable(h), '');
    h.dispose();
  });

  await test('a list that failed and was tried again counts as loaded: the next return reads and keeps what was typed', async () => {
    const h = harness(manifestDir, (url) => ({ body: ANSWERS[url] }), '', '', { list: true });
    h.readFails = 500;
    await h.settle();
    assert.strictEqual(h.win.SolViews.current().state, 'error');
    h.readFails = false;
    h.root.querySelector('.sources-retry').click();
    await h.settle();
    assert.strictEqual(h.win.SolViews.current().state, 'content');
    assert.deepStrictEqual(h.ready, ['error', 'content']);
    h.dispose();
  });

  await test('while email waits for the keyring its row alone is read, not while hidden, and once on return', async () => {
    const h = await listPage({ [EMAIL]: LOCKED });
    const label = h.t('journal.window.sources.email.keyring.row', [['system', 'ubuntu 24.04']]);
    assert.ok(h.root.textContent.includes(label));
    let before = h.calls.length;
    h.readFails = true;
    await h.advance(30000);
    h.readFails = false;
    assert.deepStrictEqual(h.asked(before), [EMAIL, EMAIL]);
    before = h.calls.length;
    h.setHidden(true);
    await h.advance(60000);
    assert.strictEqual(h.calls.length, before);
    h.setHidden(false);
    await h.settle();
    assert.deepStrictEqual(h.asked(before).sort(), [...FIRST_READS].sort());
    h.answers[EMAIL] = { ...LOCKED, state: 'on', phase: 'steady', attention_reason: null };
    await h.advance(15000);
    assert.ok(!h.root.textContent.includes(label));
    before = h.calls.length;
    await h.advance(60000);
    assert.strictEqual(h.calls.length, before);
    h.dispose();
  });

  return cases;
};
