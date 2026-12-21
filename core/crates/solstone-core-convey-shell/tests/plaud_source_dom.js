// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// End-to-end DOM tests for `/app/sources/plaud` running on `SolSelectiveSync`
// with the real `SolExternalNavigation` and `SolOAuthBroker`.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

const PLAUD = '/app/settings/api/plaud';
const PLAUD_SYNC = '/app/settings/api/plaud/sync';
const PLAUD_SIGNIN = '/app/settings/api/plaud/sign-in';
const SYNC_PREFS = '/app/settings/api/sync';
const KEEP_ORIGINALS = '/app/import/api/keep-originals';

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    error.message = `plaud_source_dom: ${name}: ${error.message}`;
    throw error;
  }
}

class Target {
  constructor() { this.listeners = new Map(); }
  addEventListener(type, fn) {
    const list = this.listeners.get(type) || [];
    if (!list.includes(fn)) list.push(fn);
    this.listeners.set(type, list);
  }
  removeEventListener(type, fn) {
    const list = this.listeners.get(type) || [];
    this.listeners.set(type, list.filter((f) => f !== fn));
  }
  dispatchEvent(event) { this.fire(event); return true; }
  fire(event) {
    for (const fn of [...(this.listeners.get(event.type) || [])]) fn.call(this, event);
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
    this.open = false;
  }
  get children() { return this.childNodes.filter((n) => n.nodeType === 1); }
  get className() { return this.getAttribute('class') || ''; }
  set className(v) { this.setAttribute('class', v); }
  get id() { return this.getAttribute('id') || ''; }
  setAttribute(k, v) { this.attrs.set(k, String(v)); if (k === 'disabled') this.disabled = true; }
  getAttribute(k) { return this.attrs.has(k) ? this.attrs.get(k) : null; }
  hasAttribute(k) { return this.attrs.has(k); }
  removeAttribute(k) { this.attrs.delete(k); if (k === 'disabled') this.disabled = false; }
  get textContent() { return this.childNodes.map((n) => n.textContent).join(''); }
  set textContent(v) {
    [...this.childNodes].forEach((n) => this.removeChild(n));
    if (String(v ?? '')) this.appendChild(new TextNode(v));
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
    if (this.ownerDocument.activeElement === node) this.ownerDocument.activeElement = this.ownerDocument.body;
    return node;
  }
  remove() { if (this.parentNode) this.parentNode.removeChild(this); }
  contains(node) {
    for (let at = node; at; at = at.parentNode) if (at === this) return true;
    return false;
  }
  replaceChildren(...nodes) {
    [...this.childNodes].forEach((n) => this.removeChild(n));
    nodes.forEach((n) => this.appendChild(n));
  }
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
  focus() { this.ownerDocument.activeElement = this; }
  click() {
    if (this.disabled) return;
    this.fire({ type: 'click', target: this, currentTarget: this, preventDefault() {} });
  }
}

function makeHarness(manifestDir, handler, opts = {}) {
  const doc = new Target();
  doc.createElement = (tag) => new Element(doc, tag);
  doc.createTextNode = (t) => new TextNode(t);
  doc.documentElement = new Element(doc, 'html');
  doc.body = new Element(doc, 'body');
  doc.documentElement.appendChild(doc.body);
  doc.activeElement = doc.body;
  doc.getElementById = (id) => doc.documentElement.querySelector('#' + id);
  doc.querySelector = (s) => doc.documentElement.querySelector(s);

  const root = doc.createElement('main');
  root.setAttribute('id', 'sources-root');
  doc.body.appendChild(root);

  const win = new Target();
  const calls = [];
  const opened = [];
  const timers = new Map();
  let nextTimer = 1;
  let badgeRefreshes = 0;
  win.addEventListener('sol:refresh-shell-badges', () => { badgeRefreshes += 1; });
  win.document = doc;
  win.top = win;
  win.logError = (err, meta) => { console.error('PLAUD_DOM_ERR', meta, err); };
  win.solstoneAuthContract = {
    version: 2,
    capability: 'solstoneJournalHost',
    prepare: 'auth.prepare',
    prepared: 'auth.prepared',
    authorize: 'auth.authorize',
    result: 'auth.result',
    cancel: 'auth.cancel',
    unsupported: 'auth.unsupported',
  };
  const origin = opts.origin || 'http://127.0.0.1:5015';
  const parsed = new URL(origin + '/app/sources/plaud');
  win.location = {
    href: parsed.href,
    pathname: parsed.pathname,
    hostname: parsed.hostname,
    host: parsed.host,
    origin: parsed.origin,
    protocol: parsed.protocol,
  };
  win.open = (url) => {
    if (url && url !== 'about:blank') opened.push(url);
    let locHref = url || 'about:blank';
    return {
      closed: false,
      close() { this.closed = true; },
      location: {
        get href() { return locHref; },
        set href(next) { locHref = String(next); opened.push(locHref); },
        replace(next) { locHref = String(next); opened.push(locHref); },
      },
    };
  };
  win.CustomEvent = function CustomEvent(type, init) { return { type, detail: init && init.detail }; };
  if (opts.journalHost) win.solstoneJournalHost = opts.journalHost;

  const ready = [];
  let disposed = false;
  const ctx = {
    get disposed() { return disposed; },
    ready: (s) => ready.push(s),
    on(target, type, fn) {
      target.addEventListener(type, fn);
      return () => target.removeEventListener(type, fn);
    },
    setTimeout(fn, ms) {
      const id = nextTimer++;
      timers.set(id, { fn, ms });
      return id;
    },
    clearTimeout(id) { timers.delete(id); },
    fetch(url, init = {}) {
      const method = String(init.method || 'GET').toUpperCase();
      const body = init.body ? JSON.parse(init.body) : null;
      calls.push({ url, method, body });
      return Promise.resolve(handler(url, method, body)).then((res) => {
        const status = res.status || 200;
        const jsonBody = res.body === undefined ? {} : res.body;
        return { ok: status >= 200 && status < 300, status, json: async () => jsonBody };
      });
    },
  };

  const context = journalContext({
    window: win,
    document: doc,
    location: win.location,
    CustomEvent: win.CustomEvent,
    AbortController, AbortSignal, DOMException,
    URL, Promise, Map, Set, Math, Number, String, Object, Array, Boolean, Date, Intl, JSON, Error, TypeError, RegExp, console,
    setTimeout: (fn, ms) => ctx.setTimeout(fn, ms),
    clearTimeout: (id) => ctx.clearTimeout(id),
  });
  context.globalThis = win;
  const staticDir = path.join(manifestDir, 'assets/static');
  vm.runInContext(fs.readFileSync(path.join(staticDir, 'external-navigation.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(staticDir, 'oauth-broker.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/sources/selective_sync_frame.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/sources/plaud_source.js'), 'utf8'), context);

  const detail = win.SolSelectiveSync.getDetail('plaud');
  const mounted = detail.mount(ctx, root, win.SolSelectiveSync);

  return {
    win, doc, root, calls, opened, ready, timers,
    badgeRefreshes: () => badgeRefreshes,
    async settle() { for (let i = 0; i < 12; i += 1) await new Promise((r) => setImmediate(r)); },
    async fireTimers() {
      const due = [...timers.entries()];
      timers.clear();
      for (const [, entry] of due) entry.fn();
      for (let i = 0; i < 12; i += 1) await new Promise((r) => setImmediate(r));
    },
    dispose() { disposed = true; mounted.dispose(); },
  };
}

module.exports = async function plaudSourceCases(manifestDir) {
  await test('native_broker sign-in runs first when solstoneJournalHost is present and shows nickname', async () => {
    let status = { connected: false, account_label: null, enabled: false, syncing: false, recordings: 0, last_sync: null, last_added: null, attention: null, attention_code: null };
    const brokerMessages = [];
    const journalHost = {
      version: 2,
      types: ['auth.prepare', 'auth.authorize', 'auth.cancel'],
      async send(msg) {
        brokerMessages.push(msg);
        if (msg.type === 'auth.prepare') {
          return { type: 'auth.prepared', id: msg.id, outcome: 'ready', session_id: 'sess-1', mode: 'loopback', redirect_uri: 'http://127.0.0.1:49999/auth/callback' };
        }
        if (msg.type === 'auth.authorize') {
          return { type: 'auth.result', id: msg.id, outcome: 'callback', callback_url: 'http://127.0.0.1:49999/auth/callback?code=c1&state=st-1' };
        }
        return { type: 'auth.cancelled', id: msg.id };
      },
    };
    const h = makeHarness(manifestDir, (url, method, body) => {
      if (url === PLAUD && method === 'GET') return { status: 200, body: status };
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: true } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      if (url === PLAUD_SIGNIN && method === 'POST') {
        assert.strictEqual(body.redirect_uri, 'http://127.0.0.1:49999/auth/callback');
        return { status: 200, body: { attempt_id: 'att-1', authorize_url: 'https://auth.plaud.test/go', expected_state: 'st-1', redirect_uri: body.redirect_uri } };
      }
      if (url === `${PLAUD_SIGNIN}/att-1/finish` && method === 'POST') {
        assert.strictEqual(body.callback_url, 'http://127.0.0.1:49999/auth/callback?code=c1&state=st-1');
        status = { ...status, connected: true, enabled: true, account_label: 'Alex Rivera' };
        return { status: 200, body: { connected: true, account_label: 'Alex Rivera' } };
      }
      return { status: 200, body: {} };
    }, { journalHost });
    await h.settle();
    h.root.querySelector('[data-plaud-action="sign-in"]').click();
    await h.settle();
    assert.strictEqual(brokerMessages.map((m) => m.type).join(','), 'auth.prepare,auth.authorize');
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    assert.ok(h.root.textContent.includes('Alex Rivera'));
    assert.ok(h.badgeRefreshes() >= 1);
    h.dispose();
  });

  await test('cancel sends DELETE on active sign-in, while dispose during pending does not cancel server attempt', async () => {
    let status = { connected: false, account_label: null, enabled: false, syncing: false, recordings: 0 };
    let attempt = { state: 'pending' };
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === PLAUD) return { status: 200, body: status };
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: false } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      if (url === PLAUD_SIGNIN && method === 'POST') {
        return { status: 200, body: { attempt_id: 'att-loop', authorize_url: 'https://auth.plaud.test/loop', expected_state: 'st-loop', redirect_uri: 'http://127.0.0.1:5015/cb' } };
      }
      if (url === PLAUD_SIGNIN && method === 'DELETE') return { status: 200, body: { success: true } };
      if (url === `${PLAUD_SIGNIN}/att-loop` && method === 'GET') return { status: 200, body: attempt };
      return { status: 200, body: {} };
    }, { origin: 'http://127.0.0.1:5015' });
    await h.settle();
    h.root.querySelector('[data-plaud-action="sign-in"]').click();
    await h.settle();
    assert.deepStrictEqual(h.opened, ['https://auth.plaud.test/loop']);
    assert.notStrictEqual(h.root.querySelector('[data-plaud-pending]'), null);

    // Explicit Cancel sends DELETE /app/settings/api/plaud/sign-in.
    h.root.querySelector('[data-plaud-action="cancel-sign-in"]').click();
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === PLAUD_SIGNIN && c.method === 'DELETE').length, 1);

    // Loopback poll completion works cleanly on next start, and dispose during pending does NOT send DELETE.
    h.root.querySelector('[data-plaud-action="sign-in"]').click();
    await h.settle();
    h.dispose();
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === PLAUD_SIGNIN && c.method === 'DELETE').length, 1);

    // Separate harness verifying loopback poll -> signed_in transitions cleanly.
    const h2 = makeHarness(manifestDir, (url, method) => {
      if (url === PLAUD) return { status: 200, body: status };
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: true } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      if (url === PLAUD_SIGNIN && method === 'POST') {
        return { status: 200, body: { attempt_id: 'att-loop2', authorize_url: 'https://auth.plaud.test/loop2', expected_state: 'st-2', redirect_uri: 'http://127.0.0.1:5015/cb' } };
      }
      if (url === `${PLAUD_SIGNIN}/att-loop2` && method === 'GET') return { status: 200, body: attempt };
      return { status: 200, body: {} };
    }, { origin: 'http://127.0.0.1:5015' });
    await h2.settle();
    h2.root.querySelector('[data-plaud-action="sign-in"]').click();
    await h2.settle();
    status = { connected: true, enabled: true, syncing: false, recordings: 0, account_label: 'Loopback User' };
    attempt = { state: 'signed_in', account_label: 'Loopback User' };
    await h2.fireTimers();
    assert.strictEqual(h2.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    assert.ok(h2.root.textContent.includes('Loopback User'));
    h2.dispose();
  });

  await test('remote browser uses paste_url fallback and submits pasted callback URL', async () => {
    let status = { connected: false, syncing: false, recordings: 0, account_label: null };
    const h = makeHarness(manifestDir, (url, method, body) => {
      if (url === PLAUD) return { status: 200, body: status };
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: true } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      if (url === PLAUD_SIGNIN && method === 'POST') {
        return { status: 200, body: { attempt_id: 'att-paste', authorize_url: 'https://auth.plaud.test/paste', expected_state: 'st-1', redirect_uri: 'http://127.0.0.1:43210/auth/callback' } };
      }
      if (url === `${PLAUD_SIGNIN}/att-paste/finish` && method === 'POST') {
        assert.strictEqual(body.callback_url, 'http://127.0.0.1:43210/auth/callback?code=pasted&state=st-1');
        status = { connected: true, enabled: true, syncing: false, recordings: 0, account_label: 'Remote' };
        return { status: 200, body: { connected: true, account_label: 'Remote' } };
      }
      return { status: 200, body: { state: 'pending' } };
    }, { origin: 'https://remote.journal.example' });
    await h.settle();
    h.root.querySelector('[data-plaud-action="sign-in"]').click();
    await h.settle();
    const input = h.root.querySelector('#plaudPasteUrlInput');
    assert.notStrictEqual(input, null, 'paste URL field shown for remote browser');
    input.value = 'http://127.0.0.1:43210/auth/callback?code=pasted&state=st-1';
    input.fire({ type: 'input' });
    h.root.querySelector('[data-plaud-action="paste-submit"]').click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    assert.ok(h.badgeRefreshes() >= 1);
    h.dispose();
  });

  await test('hourly sync and keep originals toggles save via PUT and lock safely when partial prefs load fails', async () => {
    let syncEnabled = true;
    let keepOriginals = false;
    let failKeepLoad = true;
    const h = makeHarness(manifestDir, (url, method, body) => {
      if (url === PLAUD) {
        return { status: 200, body: { connected: true, enabled: syncEnabled, syncing: false, recordings: 5, account_label: 'Owner' } };
      }
      if (url === SYNC_PREFS && method === 'GET') {
        return { status: 200, body: { plaud: { available: true, enabled: syncEnabled } } };
      }
      if (url === SYNC_PREFS && method === 'PUT') {
        syncEnabled = Boolean(body.plaud && body.plaud.enabled);
        return { status: 200, body: { plaud: { available: true, enabled: syncEnabled } } };
      }
      if (url === KEEP_ORIGINALS && method === 'GET') {
        if (failKeepLoad) return { status: 503, body: { error: 'busy' } };
        return { status: 200, body: { keep_originals: { plaud: keepOriginals } } };
      }
      if (url === KEEP_ORIGINALS && method === 'PUT') {
        assert.strictEqual(body.source, 'plaud');
        keepOriginals = Boolean(body.keep);
        return { status: 200, body: { keep: keepOriginals } };
      }
      return { status: 200, body: {} };
    });
    await h.settle();

    // Partial load failure: keep-originals toggle MUST be disabled (never interactive unchecked false).
    const keepToggleDisabled = h.root.querySelector('#plaudKeepOriginalsInput');
    const syncToggleHealthy = h.root.querySelector('#plaudSyncEnabledInput');
    assert.strictEqual(keepToggleDisabled.disabled, true, 'failed keep-originals load locks toggle disabled');
    assert.strictEqual(syncToggleHealthy.disabled, false, 'healthy hourly-sync toggle stays interactive');
    assert.notStrictEqual(h.root.querySelector('[data-plaud-action="retry-prefs"]'), null, 'inline retry offered');

    // Retry prefs recovers keep-originals and unlocks it.
    failKeepLoad = false;
    h.root.querySelector('[data-plaud-action="retry-prefs"]').click();
    await h.settle();
    const keepToggle = h.root.querySelector('#plaudKeepOriginalsInput');
    assert.strictEqual(keepToggle.disabled, false);
    assert.strictEqual(keepToggle.checked, false);

    // Flip keep-originals ON -> sends PUT /app/import/api/keep-originals { source: 'plaud', keep: true }.
    keepToggle.checked = true;
    keepToggle.fire({ type: 'change' });
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === KEEP_ORIGINALS && c.method === 'PUT').length, 1);
    assert.strictEqual(keepOriginals, true);

    // Flip hourly sync OFF -> sends PUT /app/settings/api/sync { plaud: { enabled: false } }.
    const syncToggle = h.root.querySelector('#plaudSyncEnabledInput');
    syncToggle.checked = false;
    syncToggle.fire({ type: 'change' });
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === SYNC_PREFS && c.method === 'PUT').length, 1);
    assert.strictEqual(syncEnabled, false);
    h.dispose();
  });

  await test('action errors persist across status refresh, disconnect preserves recordings, and disconnected storage fault stays needs_attention', async () => {
    let status = { connected: true, enabled: true, syncing: false, recordings: 4, account_label: 'Owner', attention: null, attention_code: null };
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === PLAUD && method === 'DELETE') {
        status = { connected: false, enabled: false, syncing: false, recordings: 4, account_label: null, attention: null, attention_code: null };
        return { status: 200, body: { ok: true } };
      }
      if (url === PLAUD_SYNC && method === 'POST') {
        return { status: 409, body: { error: 'already checking plaud' } };
      }
      if (url === PLAUD) return { status: 200, body: status };
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: true } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: true } } };
      return { status: 200, body: {} };
    });
    await h.settle();
    assert.strictEqual(h.root.querySelector('#plaudKeepOriginalsInput').checked, true, 'keep_originals.plaud=true checks toggle');
    h.root.querySelector('[data-plaud-action="check"]').click();
    await h.settle();
    assert.ok(h.root.textContent.includes('already checking plaud'), 'action error stays visible after status refresh');

    // Disconnect via modal keeps 4 recordings in off state.
    h.root.querySelector('[data-plaud-action="disconnect"]').click();
    await h.settle();
    const modal = h.root.querySelector('[data-modal="disconnect-plaud"]');
    assert.notStrictEqual(modal, null);
    modal.querySelector('[data-modal-confirm]').click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
    assert.ok(h.badgeRefreshes() >= 1);
    h.dispose();

    // Disconnected Plaud with attention_code 'storage' renders needs_attention (matching /api/shell/badges).
    const h2 = makeHarness(manifestDir, (url) => {
      if (url === PLAUD) {
        return { status: 200, body: { connected: false, enabled: false, syncing: false, recordings: 2, attention: 'disk full', attention_code: 'storage' } };
      }
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: false } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      return { status: 200, body: {} };
    });
    await h2.settle();
    assert.strictEqual(h2.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    h2.dispose();

    // Disconnected Plaud with attention_code 'credentials_unreadable' falls back to dedicated credentials.unreadable key.
    const h3 = makeHarness(manifestDir, (url) => {
      if (url === PLAUD) {
        return { status: 200, body: { connected: false, enabled: false, syncing: false, recordings: 1, attention: null, attention_code: 'credentials_unreadable' } };
      }
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: false } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      return { status: 200, body: {} };
    });
    await h3.settle();
    assert.strictEqual(h3.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    assert.ok(h3.root.textContent.includes(h3.win.JournalI18n.render('journal.window.settings.plaud.response.credentials.unreadable', [])));
    h3.dispose();
  });

  await test('open disconnect modal survives changed sync poll, and loopback attempt poll pauses when hidden and bounds transport errors', async () => {
    let status = { connected: true, enabled: true, syncing: true, recordings: 4, account_label: 'Owner', attention: null, attention_code: null };
    const h = makeHarness(manifestDir, (url) => {
      if (url === PLAUD) return { status: 200, body: status };
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: true } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      return { status: 200, body: {} };
    });
    await h.settle();
    h.root.querySelector('[data-plaud-action="disconnect"]').click();
    await h.settle();
    assert.notStrictEqual(h.root.querySelector('[data-modal="disconnect-plaud"]'), null);

    status = { ...status, syncing: false, recordings: 11 };
    await h.fireTimers();
    assert.notStrictEqual(h.root.querySelector('[data-modal="disconnect-plaud"]'), null, 'changed sync poll does not clobber open plaud modal');

    h.root.querySelector('[data-modal="disconnect-plaud"]').querySelector('[data-modal-cancel]').click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('[data-modal="disconnect-plaud"]'), null);
    assert.ok(h.root.textContent.includes('11'), 'deferred repaint flushed on modal cancel');
    h.dispose();

    // Loopback poll pauses on hidden, resumes on visible, and stops after 12 consecutive errors.
    let statusChecks = 0;
    const hLoop = makeHarness(manifestDir, (url, method) => {
      if (url === PLAUD) return { status: 200, body: { connected: false, syncing: false, recordings: 0 } };
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: true } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      if (url === PLAUD_SIGNIN && method === 'POST') {
        return { status: 200, body: { attempt_id: 'att-err', authorize_url: 'https://auth.plaud.test/err', expected_state: 'st-e', redirect_uri: 'http://127.0.0.1:5015/cb' } };
      }
      if (url === `${PLAUD_SIGNIN}/att-err` && method === 'GET') {
        statusChecks += 1;
        return { status: 503, body: { error: 'unavailable' } };
      }
      return { status: 200, body: {} };
    }, { origin: 'http://127.0.0.1:5015' });
    await hLoop.settle();
    hLoop.root.querySelector('[data-plaud-action="sign-in"]').click();
    await hLoop.settle();
    assert.strictEqual(hLoop.timers.size, 1);

    hLoop.doc.visibilityState = 'hidden';
    hLoop.doc.fire({ type: 'visibilitychange' });
    assert.strictEqual(hLoop.timers.size, 0, 'hidden tab pauses loopback sign-in poll');

    hLoop.doc.visibilityState = 'visible';
    hLoop.doc.fire({ type: 'visibilitychange' });
    await hLoop.settle();
    assert.strictEqual(statusChecks, 1, 'visible tab resumes loopback sign-in poll immediately');

    for (let i = 0; i < 15 && hLoop.timers.size > 0; i += 1) {
      await hLoop.fireTimers();
    }
    assert.strictEqual(statusChecks, 12, 'bounded consecutive transport errors stop polling at 12');
    assert.strictEqual(hLoop.timers.size, 0, 'no poll timer remains after bounded failure');
    assert.notStrictEqual(hLoop.root.querySelector('.ss-notice.err'), null, 'bounded failure surfaces error notice');
    hLoop.dispose();
  });

  await test('resumes pending_setup on loadInitial (including reconnect while connected) and explicit cancel works without startSignIn controller', async () => {
    let pending = {
      attempt_id: 'att-resumed',
      authorize_url: 'https://auth.plaud.test/resumed',
      redirect_uri: 'http://127.0.0.1:41234/auth/callback',
      mode: 'loopback',
    };
    let failDelete = true;
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === PLAUD && method === 'GET') {
        return {
          status: 200,
          body: {
            connected: true,
            enabled: true,
            syncing: false,
            recordings: 3,
            account_label: 'Alex',
            attention_code: 'auth',
            attention: 'sign in again',
            ...(pending ? { pending_setup: pending } : {}),
          },
        };
      }
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: true } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      if (url === `${PLAUD_SIGNIN}/att-resumed` && method === 'GET') {
        return { status: 200, body: { state: 'pending' } };
      }
      if (url === PLAUD_SIGNIN && method === 'DELETE') {
        if (failDelete) return { status: 503, body: { error: 'cancel unavailable' } };
        pending = null;
        return { status: 200, body: { success: true } };
      }
      return { status: 200, body: {} };
    });
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'setting_up', 'resumed reconnect shows setting_up');
    assert.notStrictEqual(h.root.querySelector('[data-plaud-pending]'), null, 'resumed pending panel rendered');
    assert.strictEqual(h.timers.size, 1, 'resumed loopback schedules status poll');

    // Failed explicit cancel keeps pending panel open and renders error.
    h.root.querySelector('[data-plaud-action="cancel-sign-in"]').click();
    await h.settle();
    assert.notStrictEqual(h.root.querySelector('[data-plaud-pending]'), null, 'failed cancel keeps pending panel');
    assert.ok(h.root.textContent.includes('cancel unavailable'), 'failed cancel renders server error');

    // Successful explicit cancel clears pending panel and returns to reconnect view.
    failDelete = false;
    h.root.querySelector('[data-plaud-action="cancel-sign-in"]').click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('[data-plaud-pending]'), null, 'successful cancel clears resumed pending panel');
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    h.dispose();
  });

  return cases;
};
