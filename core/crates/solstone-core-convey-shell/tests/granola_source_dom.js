// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// End-to-end DOM tests for `/app/sources/granola` running on `SolSelectiveSync`.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

const GRANOLA = '/app/settings/api/granola';
const GRANOLA_SYNC = '/app/settings/api/granola/sync';

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    error.message = `granola_source_dom: ${name}: ${error.message}`;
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
  setAttribute(k, v) { this.attrs.set(k, String(v)); if (k === 'open') this.open = true; }
  getAttribute(k) { return this.attrs.has(k) ? this.attrs.get(k) : null; }
  hasAttribute(k) { return this.attrs.has(k); }
  removeAttribute(k) { this.attrs.delete(k); if (k === 'open') this.open = false; }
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
    const ev = { type: 'click', target: this, currentTarget: this, preventDefault() {} };
    this.fire(ev);
  }
}

function makeHarness(manifestDir, handler) {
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
  const timers = new Map();
  let nextTimer = 1;
  let badgeRefreshes = 0;
  win.addEventListener('sol:refresh-shell-badges', () => { badgeRefreshes += 1; });
  win.document = doc;
  win.logError = (err, meta) => { console.error('GRANOLA_DOM_ERR', meta, err); };
  win.location = { href: 'http://journal.test/app/sources/granola', pathname: '/app/sources/granola', origin: 'http://journal.test' };
  win.CustomEvent = function CustomEvent(type, init) { return { type, detail: init && init.detail }; };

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
      const rec = { url, method, body };
      calls.push(rec);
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
    URL, Promise, Map, Set, Math, Number, String, Object, Array, Boolean, Date, Intl, JSON, Error, RegExp, console,
  });
  context.globalThis = win;
  vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/sources/selective_sync_frame.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/sources/granola_source.js'), 'utf8'), context);

  const detail = win.SolSelectiveSync.getDetail('granola');
  const mounted = detail.mount(ctx, root, win.SolSelectiveSync);

  return {
    win, doc, root, calls, ready, timers,
    badgeRefreshes: () => badgeRefreshes,
    async settle() { for (let i = 0; i < 8; i += 1) await new Promise((r) => setImmediate(r)); },
    async fireTimers() {
      const due = [...timers.entries()];
      timers.clear();
      for (const [, entry] of due) entry.fn();
      for (let i = 0; i < 8; i += 1) await new Promise((r) => setImmediate(r));
    },
    dispose() { disposed = true; mounted.dispose(); },
  };
}

module.exports = async function granolaSourceCases(manifestDir) {
  await test('ready state validates empty key, connects, refreshes badges, and lands focus on check now', async () => {
    let status = { connected: false, syncing: false, meetings: 0, last_sync: null, last_added: null, attention: null, attention_code: null };
    const h = makeHarness(manifestDir, (url, method, body) => {
      if (url === GRANOLA && method === 'POST') {
        assert.strictEqual(body.api_key, 'grn_valid_123');
        status = { connected: true, syncing: false, meetings: 3, last_sync: '2026-11-25T21:00:00Z', last_added: '2026-11-25T20:00:00Z', attention: null, attention_code: null };
        return { status: 200, body: { ok: true } };
      }
      return { status: 200, body: status };
    });
    await h.settle();
    assert.deepStrictEqual(h.ready, ['content']);
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'ready_to_set_up');

    // Empty submit stays inline without POST.
    h.root.querySelector('[data-granola-action="connect"]').click();
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.method === 'POST').length, 0);
    assert.notStrictEqual(h.root.querySelector('#granolaKeyError'), null);

    // Valid key connects and notifies shell badges.
    const input = h.root.querySelector('#granolaKeyInput');
    input.value = 'grn_valid_123';
    input.fire({ type: 'input' });
    h.root.querySelector('[data-granola-action="connect"]').click();
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === GRANOLA && c.method === 'POST').length, 1);
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    assert.ok(h.badgeRefreshes() >= 1, 'badge refresh fired after connect');
    assert.strictEqual(h.doc.activeElement.getAttribute('data-focus-id'), 'granola-check');
    h.dispose();
  });

  await test('check now polls without clobbering DOM when unchanged and notifies badges when sync finishes', async () => {
    let status = { connected: true, syncing: false, meetings: 5, last_sync: '2026-11-25T21:00:00Z', last_added: '2026-11-25T20:00:00Z', attention: null, attention_code: null };
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === GRANOLA_SYNC && method === 'POST') {
        status = { ...status, syncing: true };
        return { status: 202, body: { ok: true } };
      }
      return { status: 200, body: status };
    });
    await h.settle();
    h.root.querySelector('[data-granola-action="check"]').click();
    await h.settle();
    assert.strictEqual(h.timers.size, 1, 'poll timer scheduled while syncing');

    const checkBtnBefore = h.root.querySelector('[data-granola-action="check"]');
    checkBtnBefore.focus();
    // Poll with identical snapshot must not rebuild DOM or drop node identity.
    await h.fireTimers();
    const checkBtnAfter = h.root.querySelector('[data-granola-action="check"]');
    assert.ok(checkBtnBefore === checkBtnAfter, 'unchanged poll keeps exact DOM node');
    assert.ok(h.doc.activeElement === checkBtnBefore, 'unchanged poll keeps focus');

    // Sync completes -> badges refreshed and polling stops.
    const badgesBefore = h.badgeRefreshes();
    status = { ...status, syncing: false, meetings: 6 };
    await h.fireTimers();
    assert.strictEqual(h.timers.size, 0, 'polling stops once syncing finishes');
    assert.ok(h.badgeRefreshes() > badgesBefore, 'badges refreshed on sync completion');
    h.dispose();
  });

  await test('key attention auto-opens key form without check now, and disconnect modal keeps meetings in off state', async () => {
    let status = { connected: true, syncing: false, meetings: 4, last_sync: null, last_added: null, attention: 'revoked', attention_code: 'key' };
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === GRANOLA && method === 'DELETE') {
        status = { connected: false, syncing: false, meetings: 4, last_sync: null, last_added: null, attention: null, attention_code: null };
        return { status: 200, body: { ok: true } };
      }
      return { status: 200, body: status };
    });
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    assert.notStrictEqual(h.root.querySelector('[data-granola-key-form]'), null, 'key fault auto-opens key form');
    assert.strictEqual(h.root.querySelector('[data-granola-action="check"]'), null, 'key fault hides check now');

    // Disconnect via confirmation modal.
    h.root.querySelector('[data-granola-action="disconnect"]').click();
    await h.settle();
    const modal = h.root.querySelector('[data-modal="disconnect-granola"]');
    assert.notStrictEqual(modal, null, 'disconnect confirm modal opens');
    modal.querySelector('[data-modal-confirm]').click();
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === GRANOLA && c.method === 'DELETE').length, 1);
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
    assert.ok(h.badgeRefreshes() >= 1, 'badges refreshed on disconnect');
    h.dispose();
  });

  await test('initial status error renders retry control and recovers cleanly', async () => {
    let fail = true;
    const h = makeHarness(manifestDir, () => {
      if (fail) return { status: 503, body: { error: 'down' } };
      return { status: 200, body: { connected: false, syncing: false, meetings: 0 } };
    });
    await h.settle();
    assert.deepStrictEqual(h.ready, ['error']);
    const retry = h.root.querySelector('[data-granola-action="retry-load"]');
    assert.notStrictEqual(retry, null);
    fail = false;
    retry.click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'ready_to_set_up');
    h.dispose();
  });

  await test('check now refusal surfaces inline error instead of failing silently', async () => {
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === GRANOLA_SYNC && method === 'POST') {
        return { status: 409, body: { error: 'sync busy right now' } };
      }
      return {
        status: 200,
        body: { connected: true, syncing: false, meetings: 3, last_sync: '2026-11-25T21:00:00Z', last_added: null, attention: null, attention_code: null },
      };
    });
    await h.settle();
    h.root.querySelector('[data-granola-action="check"]').click();
    await h.settle();
    assert.ok(h.root.textContent.includes('sync busy right now'));
    h.dispose();
  });

  await test('open disconnect modal survives changed sync poll and flushes deferred repaint on cancel', async () => {
    let status = { connected: true, syncing: true, meetings: 5, last_sync: '2026-11-25T21:00:00Z', last_added: '2026-11-25T20:00:00Z', attention: null, attention_code: null };
    const h = makeHarness(manifestDir, () => ({ status: 200, body: status }));
    await h.settle();
    assert.strictEqual(h.timers.size, 1);

    h.root.querySelector('[data-granola-action="disconnect"]').click();
    await h.settle();
    assert.notStrictEqual(h.root.querySelector('[data-modal="disconnect-granola"]'), null);

    // Sync poll returns changed state while modal is open: modal must stay open.
    status = { ...status, syncing: false, meetings: 9 };
    await h.fireTimers();
    assert.notStrictEqual(h.root.querySelector('[data-modal="disconnect-granola"]'), null, 'changed sync poll does not clobber open modal');

    // Closing modal flushes deferred repaint with updated count.
    h.root.querySelector('[data-modal="disconnect-granola"]').querySelector('[data-modal-cancel]').click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('[data-modal="disconnect-granola"]'), null);
    assert.ok(h.root.textContent.includes('9'), 'deferred repaint flushed on modal cancel');
    h.dispose();
  });

  return cases;
};
