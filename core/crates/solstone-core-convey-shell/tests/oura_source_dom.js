// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

'use strict';

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (err) {
    console.error('FAIL [oura_source]:', name);
    throw err;
  }
}

class Target {
  constructor() { this.listeners = {}; }
  addEventListener(t, fn) { (this.listeners[t] = this.listeners[t] || []).push(fn); }
  removeEventListener(t, fn) {
    const list = this.listeners[t];
    if (!list) return;
    const i = list.indexOf(fn);
    if (i >= 0) list.splice(i, 1);
  }
  dispatchEvent(ev) {
    const list = (this.listeners[ev.type] || []).slice();
    list.forEach((fn) => fn(ev));
  }
}

class Elem extends Target {
  constructor(tag, doc) {
    super();
    this.tagName = String(tag).toUpperCase();
    this.nodeType = 1;
    this.ownerDocument = doc;
    this.attrs = {};
    this.children = [];
    this.parentNode = null;
    this._text = '';
    this.value = '';
    this.disabled = false;
  }
  get className() { return this.attrs.class || ''; }
  set className(v) { this.attrs.class = String(v || ''); }
  get id() { return this.attrs.id || ''; }
  set id(v) { this.attrs.id = String(v || ''); }
  setAttribute(k, v) { this.attrs[k] = String(v); }
  getAttribute(k) { return Object.prototype.hasOwnProperty.call(this.attrs, k) ? this.attrs[k] : null; }
  appendChild(c) {
    if (c.parentNode) {
      const idx = c.parentNode.children.indexOf(c);
      if (idx >= 0) c.parentNode.children.splice(idx, 1);
    }
    c.parentNode = this;
    this.children.push(c);
    return c;
  }
  replaceChildren(...nodes) {
    this.children.forEach((c) => { c.parentNode = null; });
    this.children = [];
    nodes.forEach((n) => this.appendChild(n));
  }
  get textContent() {
    if (this.children.length === 0) return this._text;
    return this._text + this.children.map((c) => c.textContent).join('');
  }
  set textContent(v) {
    this.children.forEach((c) => { c.parentNode = null; });
    this.children = [];
    this._text = String(v == null ? '' : v);
  }
  click() { if (!this.disabled) this.dispatchEvent({ type: 'click', target: this, preventDefault() {} }); }
  matches(sel) {
    if (sel.startsWith('#')) return this.id === sel.slice(1);
    if (sel.startsWith('.')) {
      const classes = this.className.split(/\s+/).filter(Boolean);
      return sel.slice(1).split('.').every((c) => classes.includes(c));
    }
    const attrM = sel.match(/^([a-z0-9_-]*)\[([^\]=]+)(?:="([^"]*)")?\]$/i);
    if (attrM) {
      if (attrM[1] && this.tagName.toLowerCase() !== attrM[1].toLowerCase()) return false;
      const val = this.getAttribute(attrM[2]);
      return attrM[3] === undefined ? val !== null : val === attrM[3];
    }
    return this.tagName.toLowerCase() === sel.toLowerCase();
  }
  querySelectorAll(sel) {
    const out = [];
    const visit = (n) => {
      n.children.forEach((c) => {
        if (c.matches(sel)) out.push(c);
        visit(c);
      });
    };
    visit(this);
    return out;
  }
  querySelector(sel) { return this.querySelectorAll(sel)[0] || null; }
}

function makeHarness(manifestDir, handler) {
  const doc = new Target();
  doc.createElement = (tag) => new Elem(tag, doc);
  doc.documentElement = doc.createElement('html');
  doc.body = doc.createElement('body');
  doc.documentElement.appendChild(doc.body);
  doc.activeElement = doc.body;
  doc.getElementById = (id) => doc.documentElement.querySelector('#' + id);
  doc.querySelector = (s) => doc.documentElement.querySelector(s);

  const root = doc.createElement('main');
  doc.body.appendChild(root);

  const win = new Target();
  let badgeRefreshes = 0;
  win.addEventListener('sol:refresh-shell-badges', () => { badgeRefreshes += 1; });
  win.document = doc;
  win.navigator = { userAgent: 'Mozilla/5.0', platform: 'Linux', maxTouchPoints: 0 };
  win.CustomEvent = function CustomEvent(type, init) { return { type, detail: init && init.detail }; };
  win.requestAnimationFrame = (fn) => fn();

  const ready = [];
  let disposed = false;
  const ctx = {
    get disposed() { return disposed; },
    ready: (s) => ready.push(s),
    on(target, type, fn) {
      target.addEventListener(type, fn);
      return () => target.removeEventListener(type, fn);
    },
    fetch(url, init = {}) {
      const method = String(init.method || 'GET').toUpperCase();
      const body = init.body ? JSON.parse(init.body) : null;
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
    navigator: win.navigator,
    CustomEvent: win.CustomEvent,
    AbortController,
    URL, Promise, Map, Set, Math, Number, String, Object, Array, Boolean, Date, Intl, JSON, Error, RegExp, console,
    setTimeout, clearTimeout,
  });
  context.globalThis = win;
  vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/sources/selective_sync_frame.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/sources/oura_source.js'), 'utf8'), context);

  const detail = win.SolSelectiveSync.getDetail('oura');
  const mounted = detail.mount(ctx, root, win.SolSelectiveSync);

  return {
    win, doc, root, ready,
    t: (k, a) => win.JournalI18n.render(k, a || []),
    badgeRefreshes: () => badgeRefreshes,
    async settle() { for (let i = 0; i < 8; i += 1) await new Promise((r) => setImmediate(r)); },
    dispose() { disposed = true; mounted.dispose(); },
  };
}

module.exports = async function ouraSourceCases(manifestDir) {
  cases = 0;

  await test('connected Oura with auth attention renders needs_attention, auth notice, and primary sign-in CTA', async () => {
    const h = makeHarness(manifestDir, () => ({
      status: 200,
      body: { has_app: true, connected: true, attention_code: 'auth' },
    }));
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    const notice = h.root.querySelector('.ss-notice.err');
    assert.notStrictEqual(notice, null);
    assert.ok(notice.textContent.includes(h.t('journal.window.sources.oura.attention.auth')));
    const pri = h.root.querySelector('.ss-btn.pri');
    assert.notStrictEqual(pri, null, 'auth attention promotes sign in again to primary');
    assert.strictEqual(pri.textContent, h.t('journal.window.settings.plaud.action.sign.in.again'));
    h.dispose();
  });

  await test('connected Oura with membership attention renders membership notice without primary sign-in button', async () => {
    const h = makeHarness(manifestDir, () => ({
      status: 200,
      body: { has_app: true, connected: true, attention_code: 'membership' },
    }));
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    const notice = h.root.querySelector('.ss-notice.err');
    assert.notStrictEqual(notice, null);
    assert.ok(notice.textContent.includes(h.t('journal.window.sources.oura.attention.membership')));
    assert.strictEqual(h.root.querySelector('.ss-btn.pri'), null, 'membership lapse does not misdirect to re-sign-in as primary');
    h.dispose();
  });

  await test('connected Oura with null attention_code stays calm on and disconnect refreshes badges', async () => {
    let connected = true;
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === '/app/settings/api/oura' && method === 'DELETE') {
        connected = false;
        return { status: 200, body: { disconnected: true } };
      }
      return { status: 200, body: { has_app: true, connected, attention_code: null } };
    });
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    assert.strictEqual(h.root.querySelector('.ss-notice.err'), null);

    const discBtn = h.root.querySelectorAll('button').find(
      (b) => b.textContent === h.t('journal.window.sources.selective.action.disconnect'),
    );
    discBtn.click();
    await h.settle();
    const confirmBtn = h.root.querySelectorAll('button').find(
      (b) => b.textContent === h.t('journal.window.sources.selective.action.disconnect'),
    );
    confirmBtn.click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'ready_to_set_up');
    assert.ok(h.badgeRefreshes() >= 1, 'disconnect notifies shell badges');
    h.dispose();
  });

  return cases;
};
