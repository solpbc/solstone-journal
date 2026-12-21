// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

'use strict';

const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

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
  remove() {
    if (!this.parentNode) return;
    this.parentNode.children.splice(this.parentNode.children.indexOf(this), 1);
    this.parentNode = null;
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
  focus() { this.ownerDocument.activeElement = this; }
  reportValidity() { return true; }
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

module.exports = function makeHarness(manifestDir, handler, detailName, script) {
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
  win.clearTimeout = clearTimeout;
  win.setTimeout = setTimeout;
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
  vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/sources/' + script), 'utf8'), context);

  const detail = win.SolSelectiveSync.getDetail(detailName);
  const mounted = detail.mount(ctx, root, win.SolSelectiveSync);

  return {
    win, doc, root, ready,
    t: (k, a) => win.JournalI18n.render(k, a || []),
    badgeRefreshes: () => badgeRefreshes,
    async settle() { for (let i = 0; i < 8; i += 1) await new Promise((r) => setImmediate(r)); },
    dispose() { mounted.dispose(); disposed = true; },
  };
};
