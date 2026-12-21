// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// End-to-end DOM tests for `/app/sources/garmin` running on `SolSelectiveSync`.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

const GARMIN = '/app/settings/api/garmin';
const GARMIN_SYNC = '/app/settings/api/garmin/sync';
const GARMIN_FACET = '/app/settings/api/garmin/body-facet';
const GARMIN_RUNS = '/app/settings/api/garmin/runs';
const TRASH_RECOVER = '/app/settings/api/trash/recover';

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    error.message = `garmin_source_dom: ${name}: ${error.message}`;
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
  setAttribute(k, v) { this.attrs.set(k, String(v)); if (k === 'disabled') this.disabled = true; if (k === 'open') this.open = true; }
  getAttribute(k) { return this.attrs.has(k) ? this.attrs.get(k) : null; }
  hasAttribute(k) { return this.attrs.has(k); }
  removeAttribute(k) { this.attrs.delete(k); if (k === 'disabled') this.disabled = false; if (k === 'open') this.open = false; }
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
  win.logError = (err, meta) => { console.error('GARMIN_DOM_ERR', meta, err); };
  win.location = { href: 'http://journal.test/app/sources/garmin', pathname: '/app/sources/garmin', origin: 'http://journal.test' };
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
    URL, Promise, Map, Set, Math, Number, String, Object, Array, Boolean, Date, Intl, JSON, Error, RegExp, console,
  });
  context.globalThis = win;
  vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/sources/selective_sync_frame.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/sources/garmin_source.js'), 'utf8'), context);

  const detail = win.SolSelectiveSync.getDetail('garmin');
  const mounted = detail.mount(ctx, root, win.SolSelectiveSync);

  return {
    win, doc, root, calls, ready, timers,
    badgeRefreshes: () => badgeRefreshes,
    async settle() { for (let i = 0; i < 10; i += 1) await new Promise((r) => setImmediate(r)); },
    async fireTimers() {
      const due = [...timers.entries()];
      timers.clear();
      for (const [, entry] of due) entry.fn();
      for (let i = 0; i < 10; i += 1) await new Promise((r) => setImmediate(r));
    },
    dispose() { disposed = true; mounted.dispose(); },
  };
}

const GARMIN_BASE = {
  available: true,
  connected: false,
  syncing: false,
  key_expires_on: null,
  key_expiring_soon: false,
  last_sync: null,
  last_added: null,
  attention: null,
  attention_code: null,
  days_covered: 0,
  workouts: 0,
  backfill: { complete: true, reached_day: null },
  runs: [],
};

module.exports = async function garminSourceCases(manifestDir) {
  await test('available: false hides controls cleanly without reading body-facet', async () => {
    const h = makeHarness(manifestDir, (url) => {
      if (url === GARMIN) return { status: 200, body: { ...GARMIN_BASE, available: false } };
      return { status: 200, body: {} };
    });
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === GARMIN_FACET).length, 0, 'zero body-facet reads when unavailable');
    assert.strictEqual(h.root.querySelector('[data-garmin-key-form]'), null);
    h.dispose();
  });

  await test('connect sends key + optional key_expires_on, refreshes badges, and lands focus on check now', async () => {
    let status = { ...GARMIN_BASE };
    const h = makeHarness(manifestDir, (url, method, body) => {
      if (url === GARMIN && method === 'POST') {
        assert.strictEqual(body.api_key, 'garmin_key_123');
        assert.strictEqual(body.key_expires_on, '2027-06-01');
        status = { ...GARMIN_BASE, connected: true, last_sync: '2026-11-25T21:00:00Z', key_expires_on: '2027-06-01', days_covered: 10, workouts: 2 };
        return { status: 200, body: { ok: true } };
      }
      if (url === GARMIN_FACET) return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      return { status: 200, body: status };
    });
    await h.settle();
    const keyInput = h.root.querySelector('#garminKeyInput');
    const expInput = h.root.querySelector('#garminExpiresInput');
    keyInput.value = 'garmin_key_123';
    keyInput.fire({ type: 'input' });
    expInput.value = '2027-06-01';
    expInput.fire({ type: 'input' });
    h.root.querySelector('[data-garmin-action="connect"]').click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    assert.ok(h.badgeRefreshes() >= 1);
    assert.strictEqual(h.doc.activeElement.getAttribute('data-focus-id'), 'garmin-check');
    h.dispose();
  });

  await test('attention states: key fault hides check now; key_expiring keeps check now with calm notice', async () => {
    const hKey = makeHarness(manifestDir, (url) => {
      if (url === GARMIN_FACET) return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      return { status: 200, body: { ...GARMIN_BASE, connected: true, attention: 'expired', attention_code: 'key' } };
    });
    await hKey.settle();
    assert.strictEqual(hKey.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    assert.notStrictEqual(hKey.root.querySelector('[data-garmin-key-form]'), null, 'key fault auto-opens form');
    assert.strictEqual(hKey.root.querySelector('[data-garmin-action="check"]'), null, 'key fault hides check now');
    hKey.dispose();

    const hExp = makeHarness(manifestDir, (url) => {
      if (url === GARMIN_FACET) return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      return { status: 200, body: { ...GARMIN_BASE, connected: true, key_expiring_soon: true, key_expires_on: '2026-12-10' } };
    });
    await hExp.settle();
    assert.strictEqual(hExp.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    assert.notStrictEqual(hExp.root.querySelector('[data-garmin-action="check"]'), null, 'key_expiring keeps check now');
    const replaceBtn = hExp.root.querySelector('[data-garmin-action="replace"]');
    assert.notStrictEqual(replaceBtn, null);
    assert.ok(replaceBtn.className.includes('pri'), 'key_expiring promotes replace-key CTA to primary');
    hExp.dispose();
  });

  await test('first-connect body_facet offer handles 409 refresh and submits clean choice', async () => {
    let offer = { state: 'ask_use_body', facet: 'body' };
    let firstPost = true;
    const h = makeHarness(manifestDir, (url, method, body) => {
      if (url === GARMIN) return { status: 200, body: { ...GARMIN_BASE, connected: true, last_sync: '2026-11-25T21:00:00Z', days_covered: 3 } };
      if (url === GARMIN_FACET && method === 'GET') {
        return { status: 200, body: { offer, facets: [{ name: 'body', title: 'Body' }], copy: { heading: 'Body facet', question_use_body: 'Put Garmin body data in Body?' } } };
      }
      if (url === GARMIN_FACET && method === 'POST') {
        if (firstPost) {
          firstPost = false;
          offer = { state: 'ask_make_body', facet: null };
          return { status: 409, body: { error: 'offer changed', reason_code: 'body_facet_offer_changed' } };
        }
        assert.strictEqual(body.answer, 'yes');
        assert.strictEqual(body.offer.state, 'ask_make_body');
        offer = { state: 'decided', facet: 'body' };
        return { status: 200, body: { offer, facets: [{ name: 'body', title: 'Body' }], copy: {} } };
      }
      return { status: 200, body: {} };
    });
    await h.settle();
    assert.notStrictEqual(h.root.querySelector('[data-garmin-facet-offer]'), null);

    // First click hits 409 -> refreshes offer and surfaces server error.
    h.root.querySelector('[data-garmin-action="facet-yes"]').click();
    await h.settle();
    assert.ok(h.root.textContent.includes('offer changed'));
    assert.notStrictEqual(h.root.querySelector('[data-garmin-facet-offer]'), null, 'offer stays open after 409 refresh');

    // Second click succeeds with refreshed offer -> hides offer card.
    h.root.querySelector('[data-garmin-action="facet-yes"]').click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('[data-garmin-facet-offer]'), null);
    h.dispose();
  });

  await test('per-run Trash fetches preview first, surfaces preview failure, trashes chosen run, and recovers inline with /app/settings/#trash link', async () => {
    let runs = [{ id: 'run-42', imported_at: '2026-11-25T18:00:00Z', days: ['20261120', '20261125'], days_count: 6, rows: 14, workouts: 2 }];
    let failPreview = true;
    const h = makeHarness(manifestDir, (url, method, body) => {
      if (url === GARMIN && method === 'GET') return { status: 200, body: { ...GARMIN_BASE, connected: true, last_sync: '2026-11-25T18:00:00Z', days_covered: 6, workouts: 2, runs } };
      if (url === GARMIN_FACET) return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      if (url === `${GARMIN_RUNS}/run-42/delete` && method === 'GET') {
        if (failPreview) return { status: 503, body: { error: 'preview unavailable' } };
        return { status: 200, body: { summary: { days: ['20261120', '20261125'], days_count: 6, rows: 14, workouts: 2 }, erase_after_days: 7 } };
      }
      if (url === `${GARMIN_RUNS}/run-42` && method === 'DELETE') {
        runs = [];
        return { status: 200, body: { trash: { id: 'trash-99', erase_at: '2026-12-02T18:00:00Z' } } };
      }
      if (url === TRASH_RECOVER && method === 'POST') {
        assert.deepStrictEqual(body.ids, ['trash-99']);
        runs = [{ id: 'run-42', imported_at: '2026-11-25T18:00:00Z', days: ['20261120', '20261125'], days_count: 6, rows: 14, workouts: 2 }];
        return { status: 200, body: { done: ['trash-99'] } };
      }
      return { status: 200, body: {} };
    });
    await h.settle();

    // Preview error stays inline and does NOT open a broken modal.
    h.root.querySelector('[data-garmin-trash-run="run-42"]').click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('[data-modal="trash-garmin-run"]'), null, 'no modal opened on preview error');
    assert.ok(h.root.textContent.includes('preview unavailable'));

    // Preview succeeds -> opens modal -> confirm trashes run and renders receipt + /app/settings/#trash link.
    failPreview = false;
    h.root.querySelector('[data-garmin-trash-run="run-42"]').click();
    await h.settle();
    const modal = h.root.querySelector('[data-modal="trash-garmin-run"]');
    assert.notStrictEqual(modal, null, 'modal opens after preview succeeds');
    modal.querySelector('[data-modal-confirm]').click();
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === `${GARMIN_RUNS}/run-42` && c.method === 'DELETE').length, 1);
    const receipt = h.root.querySelector('[data-garmin-receipt]');
    assert.notStrictEqual(receipt, null);
    assert.strictEqual(receipt.querySelector('a').getAttribute('href'), '/app/settings/#trash');

    // Inline recover posts /app/settings/api/trash/recover.
    receipt.querySelector('[data-garmin-action="recover-run"]').click();
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === TRASH_RECOVER && c.method === 'POST').length, 1);
    h.dispose();
  });

  await test('disconnect keeps days in off state and unchanged poll skips DOM rebuild', async () => {
    let status = { ...GARMIN_BASE, connected: true, syncing: true, days_covered: 12, workouts: 4 };
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === GARMIN && method === 'DELETE') {
        status = { ...GARMIN_BASE, connected: false, syncing: false, days_covered: 12, workouts: 4 };
        return { status: 200, body: { ok: true } };
      }
      if (url === GARMIN_FACET) return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      return { status: 200, body: status };
    });
    await h.settle();
    const checkBtn = h.root.querySelector('[data-garmin-action="check"]');
    checkBtn.focus();
    await h.fireTimers();
    assert.ok(h.root.querySelector('[data-garmin-action="check"]') === checkBtn, 'unchanged poll skips DOM rebuild');
    assert.ok(h.doc.activeElement === checkBtn, 'focus preserved on unchanged poll');

    status = { ...status, syncing: false };
    await h.fireTimers();
    h.root.querySelector('[data-garmin-action="disconnect"]').click();
    await h.settle();
    const modal = h.root.querySelector('[data-modal="disconnect-garmin"]');
    assert.notStrictEqual(modal, null);
    modal.querySelector('[data-modal-confirm]').click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
    assert.ok(h.badgeRefreshes() >= 1);
    h.dispose();
  });

  await test('check now refusal surfaces inline error instead of failing silently', async () => {
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === GARMIN_SYNC && method === 'POST') {
        return { status: 409, body: { error: 'garmin check busy' } };
      }
      if (url === GARMIN_FACET) return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      return { status: 200, body: { ...GARMIN_BASE, connected: true, last_sync: '2026-11-25T21:00:00Z' } };
    });
    await h.settle();
    h.root.querySelector('[data-garmin-action="check"]').click();
    await h.settle();
    assert.ok(h.root.textContent.includes('garmin check busy'));
    h.dispose();
  });

  await test('open disconnect modal survives changed sync poll and unchanged facet offer load, flushing deferred repaint on cancel', async () => {
    let status = { ...GARMIN_BASE, connected: true, syncing: true, last_sync: '2026-11-25T21:00:00Z', days_covered: 4, workouts: 1 };
    const h = makeHarness(manifestDir, (url) => {
      if (url === GARMIN_FACET) return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      return { status: 200, body: status };
    });
    await h.settle();
    assert.strictEqual(h.timers.size, 1);

    h.root.querySelector('[data-garmin-action="disconnect"]').click();
    await h.settle();
    assert.notStrictEqual(h.root.querySelector('[data-modal="disconnect-garmin"]'), null);

    status = { ...status, syncing: false, days_covered: 11, workouts: 3 };
    await h.fireTimers();
    assert.notStrictEqual(h.root.querySelector('[data-modal="disconnect-garmin"]'), null, 'changed poll does not clobber open garmin modal');

    h.root.querySelector('[data-modal="disconnect-garmin"]').querySelector('[data-modal-cancel]').click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('[data-modal="disconnect-garmin"]'), null);
    assert.ok(h.root.textContent.includes('11'), 'deferred repaint flushed on modal cancel');
    h.dispose();
  });

  await test('declined facet offer skips DOM rebuild, and async ask_* facet offer defers while disconnect modal is open', async () => {
    let releaseDeclined;
    const declinedGate = new Promise((resolve) => { releaseDeclined = resolve; });
    const hDeclined = makeHarness(manifestDir, async (url) => {
      if (url === GARMIN_FACET) {
        await declinedGate;
        return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      }
      return { status: 200, body: { ...GARMIN_BASE, connected: true, last_sync: '2026-11-25T21:00:00Z', days_covered: 4 } };
    });
    await hDeclined.settle();
    const checkBtn = hDeclined.root.querySelector('[data-garmin-action="check"]');
    assert.notStrictEqual(checkBtn, null);
    releaseDeclined();
    await hDeclined.settle();
    assert.strictEqual(
      hDeclined.root.querySelector('[data-garmin-action="check"]'),
      checkBtn,
      'declined facet offer does not rebuild DOM unnecessarily',
    );
    hDeclined.dispose();

    let releaseAsk;
    const askGate = new Promise((resolve) => { releaseAsk = resolve; });
    const hAsk = makeHarness(manifestDir, async (url) => {
      if (url === GARMIN_FACET) {
        await askGate;
        return { status: 200, body: { offer: { state: 'ask_use_body', facet: 'body' }, facets: [{ name: 'body', title: 'Body' }], copy: { heading: 'Body facet', ask_use_body: 'Use Body?' } } };
      }
      return { status: 200, body: { ...GARMIN_BASE, connected: true, last_sync: '2026-11-25T21:00:00Z', days_covered: 4 } };
    });
    await hAsk.settle();
    hAsk.root.querySelector('[data-garmin-action="disconnect"]').click();
    await hAsk.settle();
    assert.notStrictEqual(hAsk.root.querySelector('[data-modal="disconnect-garmin"]'), null);
    releaseAsk();
    await hAsk.settle();
    assert.notStrictEqual(hAsk.root.querySelector('[data-modal="disconnect-garmin"]'), null, 'ask_* facet offer resolving while modal is open does not clobber modal');
    hAsk.root.querySelector('[data-modal="disconnect-garmin"]').querySelector('[data-modal-cancel]').click();
    await hAsk.settle();
    assert.notStrictEqual(hAsk.root.querySelector('[data-garmin-facet-offer]'), null, 'deferred ask_* facet offer renders after modal cancel');
    hAsk.dispose();
  });

  return cases;
};
