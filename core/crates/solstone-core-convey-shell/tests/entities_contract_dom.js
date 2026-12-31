// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Entities on the view contract, under plain Node: the real fragment, mounted
// through the real client, view contract, read store and router, in a stand-in page
// with events, focus, styles, a history and a clock the cases move by hand.
// entities_workspace_dom.js runs these after its own cases.

const assert = require('assert');
const { answerQuestion } = require('./question_controls.js');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext, readCopyTable } = require('./journal_catalog_dom.js');
const { loadMoves } = require('./moves_dom.js');
const sampleLockCases = require('./sample_lock_dom.js');

const ORIGIN = 'http://journal.test';
const VOID_TAGS = new Set(['area', 'base', 'br', 'col', 'embed', 'hr', 'img', 'input', 'link', 'meta', 'source', 'track', 'wbr']);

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
    if (!list.some((l) => l.fn === fn && l.capture === capture)) list.push({ fn, capture, once: !!options?.once });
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
    event.currentTarget = this;
    for (const entry of [...(this.listeners.get(event.type) || [])]) {
      if (entry.once) this.removeEventListener(event.type, entry.fn, entry.capture);
      entry.fn.call(this, event);
    }
    const handler = this['on' + event.type];
    if (typeof handler === 'function') handler.call(this, event);
  }
}

class TextNode {
  constructor(text) { this.nodeType = 3; this.data = String(text); this.parentNode = null; }
  get textContent() { return this.data; }
  set textContent(v) { this.data = String(v); }
  get isConnected() { return !!this.parentNode && this.parentNode.isConnected; }
}

function simpleMatch(el, part) {
  const re = /([a-zA-Z][a-zA-Z0-9-]*)|#([\w-]+)|\.([\w-]+)|\[([\w-]+)(?:=["']?([^\]"']*)["']?)?\]/g;
  let m;
  let any = false;
  while ((m = re.exec(part))) {
    any = true;
    if (m[1] && el.tagName !== m[1].toUpperCase()) return false;
    if (m[2] && el.getAttribute('id') !== m[2]) return false;
    if (m[3] && !el.classList.contains(m[3])) return false;
    if (m[4]) {
      if (!el.hasAttribute(m[4])) return false;
      if (m[5] !== undefined && el.getAttribute(m[4]) !== m[5]) return false;
    }
  }
  return any;
}

function matches(el, selector) {
  return selector.split(',').some((one) => {
    // A value in brackets can have spaces of its own.
    const parts = one.trim().match(/(?:\[[^\]]*\]|[^\s[])+/g);
    if (!simpleMatch(el, parts[parts.length - 1])) return false;
    let at = el.parentNode;
    for (let i = parts.length - 2; i >= 0; i -= 1) {
      while (at && !(at.nodeType === 1 && simpleMatch(at, parts[i]))) at = at.parentNode;
      if (!at) return false;
      at = at.parentNode;
    }
    return true;
  });
}

function makeStyle(el) {
  const props = new Map();
  const style = {
    setProperty(name, value) { props.set(name, String(value)); },
    removeProperty(name) { props.delete(name); },
    getPropertyValue(name) { return props.get(name) || ''; },
  };
  ['display', 'overflow', 'backgroundColor', 'color', 'width'].forEach((key) => {
    Object.defineProperty(style, key, {
      get: () => props.get(key) || '',
      set: (v) => { props.set(key, String(v)); },
    });
  });
  const inline = /display:\s*([a-z-]+)/.exec(el.getAttribute('style') || '');
  if (inline) props.set('display', inline[1]);
  return style;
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
    this.value = '';
    this.disabled = false;
    this.checked = false;
    this._style = null;
    const self = this;
    this.classList = {
      list: () => (self.getAttribute('class') || '').split(/\s+/).filter(Boolean),
      add(...cs) { const l = this.list(); cs.forEach((c) => { if (!l.includes(c)) l.push(c); }); self.setAttribute('class', l.join(' ')); },
      remove(...cs) { self.setAttribute('class', this.list().filter((x) => !cs.includes(x)).join(' ')); },
      contains(c) { return this.list().includes(c); },
      toggle(c, on) { const want = on === undefined ? !this.contains(c) : !!on; if (want) this.add(c); else this.remove(c); return want; },
    };
    this.dataset = new Proxy({}, {
      get: (_, key) => self.getAttribute('data-' + String(key).replace(/[A-Z]/g, (c) => '-' + c.toLowerCase())) ?? undefined,
      set: (_, key, v) => { self.setAttribute('data-' + String(key).replace(/[A-Z]/g, (c) => '-' + c.toLowerCase()), v); return true; },
      deleteProperty: (_, key) => { self.removeAttribute('data-' + String(key).replace(/[A-Z]/g, (c) => '-' + c.toLowerCase())); return true; },
    });
  }
  get style() { if (!this._style) this._style = makeStyle(this); return this._style; }
  get children() { return this.childNodes.filter((n) => n.nodeType === 1); }
  get firstElementChild() { return this.children[0] || null; }
  get parentElement() { return this.parentNode?.nodeType === 1 ? this.parentNode : null; }
  beside(step) {
    const all = this.parentNode?.children || [];
    return all[all.indexOf(this) + step] || null;
  }
  get nextElementSibling() { return this.beside(1); }
  get previousElementSibling() { return this.beside(-1); }
  get options() { return this.querySelectorAll('option'); }
  add(option) { this.append(option); }
  get id() { return this.getAttribute('id') || ''; }
  set id(v) { this.setAttribute('id', v); }
  get className() { return this.getAttribute('class') || ''; }
  set className(v) { this.setAttribute('class', v); }
  get type() { return this.getAttribute('type') || ''; }
  set type(v) { this.setAttribute('type', v); }
  get title() { return this.getAttribute('title') || ''; }
  set title(v) { this.setAttribute('title', v); }
  get placeholder() { return this.getAttribute('placeholder') || ''; }
  set placeholder(v) { this.setAttribute('placeholder', v); }
  get tabIndex() { const v = this.getAttribute('tabindex'); return v === null ? -1 : Number(v); }
  set tabIndex(v) { this.setAttribute('tabindex', String(v)); }
  get href() {
    const raw = this.getAttribute('href');
    return raw === null ? '' : new URL(raw, this.ownerDocument.location.href).href;
  }
  set href(v) { this.setAttribute('href', v); }
  get target() { return this.getAttribute('target') || ''; }
  get hidden() { return this.hasAttribute('hidden'); }
  set hidden(v) { if (v) this.setAttribute('hidden', ''); else this.removeAttribute('hidden'); }
  setAttribute(k, v) { this.attrs.set(k, String(v)); if (k === 'style') this._style = null; }
  getAttribute(k) { return this.attrs.has(k) ? this.attrs.get(k) : null; }
  hasAttribute(k) { return this.attrs.has(k); }
  removeAttribute(k) { this.attrs.delete(k); }
  toggleAttribute(k, on) { if (on) this.setAttribute(k, ''); else this.removeAttribute(k); }
  get textContent() { return this.childNodes.map((n) => n.textContent).join(''); }
  set textContent(v) { this.replaceChildren(); if (String(v ?? '')) this.append(String(v)); }
  get innerText() { return this.textContent; }
  set innerHTML(html) { this.replaceChildren(); parseInto(this.ownerDocument, this, String(html ?? '')); }
  get innerHTML() { return this.textContent; }
  get isConnected() {
    let at = this;
    while (at.parentNode) at = at.parentNode;
    return at === this.ownerDocument.documentElement;
  }
  contains(node) {
    for (let at = node; at; at = at.parentNode) if (at === this) return true;
    return false;
  }
  closest(selector) {
    for (let at = this; at && at.nodeType === 1; at = at.parentNode) if (matches(at, selector)) return at;
    return null;
  }
  checkVisibility() {
    if (!this.isConnected) return false;
    for (let at = this; at && at.nodeType === 1; at = at.parentNode) {
      if (at.hasAttribute('hidden') || at.style.display === 'none') return false;
    }
    return true;
  }
  adopt(node) {
    if (node.parentNode) node.parentNode.removeChild(node);
    node.parentNode = this;
    return node;
  }
  append(...nodes) {
    for (let node of nodes) {
      if (node === null || node === undefined) continue;
      if (typeof node === 'string' || typeof node === 'number') node = new TextNode(node);
      if (node.nodeType === 11) {
        const kids = [...node.childNodes];
        node.childNodes = [];
        kids.forEach((k) => { k.parentNode = this; this.childNodes.push(k); });
        continue;
      }
      this.childNodes.push(this.adopt(node));
    }
  }
  prepend(...nodes) {
    const kept = this.childNodes.splice(0);
    this.append(...nodes);
    kept.forEach((k) => this.childNodes.push(k));
  }
  appendChild(node) { this.append(node); return node; }
  insertBefore(node, ref) {
    if (!ref) return this.appendChild(node);
    this.adopt(node);
    this.childNodes.splice(this.childNodes.indexOf(ref), 0, node);
    return node;
  }
  after(...nodes) {
    const parent = this.parentNode;
    if (!parent) return;
    let at = parent.childNodes.indexOf(this) + 1;
    nodes.forEach((node) => {
      if (typeof node === 'string') node = new TextNode(node);
      parent.adopt(node);
      parent.childNodes.splice(at, 0, node);
      at += 1;
    });
  }
  before(...nodes) {
    const parent = this.parentNode;
    if (!parent) return;
    let at = parent.childNodes.indexOf(this);
    nodes.forEach((node) => {
      if (typeof node === 'string') node = new TextNode(node);
      parent.adopt(node);
      parent.childNodes.splice(at, 0, node);
      at += 1;
    });
  }
  removeChild(node) {
    const i = this.childNodes.indexOf(node);
    if (i >= 0) this.childNodes.splice(i, 1);
    node.parentNode = null;
    this.ownerDocument.dropFocusFrom(node);
    return node;
  }
  remove() { if (this.parentNode) this.parentNode.removeChild(this); }
  replaceWith(node) {
    const parent = this.parentNode;
    if (!parent) return;
    const i = parent.childNodes.indexOf(this);
    parent.adopt(node);
    parent.childNodes.splice(parent.childNodes.indexOf(this), 1, node);
    this.parentNode = null;
    void i;
  }
  replaceChildren(...nodes) {
    [...this.childNodes].forEach((n) => this.removeChild(n));
    this.append(...nodes);
  }
  // Walked in a loop, not a closure: while the engine compiles a closure in
  // the background it keeps the closure's matches, and through `parentNode`
  // the tree they came from.
  querySelectorAll(selector) {
    const out = [];
    const pending = [this];
    while (pending.length) {
      const el = pending.pop();
      if (el !== this && matches(el, selector)) out.push(el);
      const kids = el.children;
      for (let i = kids.length - 1; i >= 0; i -= 1) pending.push(kids[i]);
    }
    return out;
  }
  querySelector(selector) { return this.querySelectorAll(selector)[0] || null; }
  getBoundingClientRect() { return { left: 0, top: 0, width: 0, height: 0 }; }
  // Text wraps at 40 characters to a line.
  get offsetHeight() { return Math.ceil(this.textContent.length / 40) * LINE_HEIGHT; }
  get clientWidth() { return 320; }
  scrollIntoView() {}
  focus() {
    if (this.disabled || !this.isConnected || !this.checkVisibility()) return;
    // The shell's modal layer: outside an open dialog the page is inert,
    // its ancestors excepted, until the layer reconciles.
    const dialog = this.ownerDocument.inertDialog;
    if (dialog && !dialog.contains(this) && !this.contains(dialog)) return;
    this.ownerDocument.activeElement = this;
  }
  blur() { if (this.ownerDocument.activeElement === this) this.ownerDocument.activeElement = this.ownerDocument.body; }
  // A click with the browser's default: a link nobody prevented loads.
  click(init = {}) {
    if (this.disabled) return undefined;
    const event = this.ownerDocument.dispatch(this, Object.assign({ type: 'click', button: 0 }, init));
    if (!event.defaultPrevented) {
      const link = this.closest('a[href]');
      if (link) this.ownerDocument.loads.push(link.href);
    }
    return event;
  }
}

const LINE_HEIGHT = 20;
const ENTITIES = { '&times;': '×', '&hellip;': '…', '&rarr;': '→', '&larr;': '←', '&nbsp;': ' ', '&middot;': '·' };
function decode(text) {
  return text.replace(/&[a-z]+;/g, (e) => ENTITIES[e] || e)
    .replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&amp;/g, '&');
}

// A tiny parser for the fragment's own markup and the strings it draws.
function parseInto(doc, parent, html) {
  const stack = [parent];
  const re = /<!--[\s\S]*?-->|<\/([a-zA-Z0-9]+)\s*>|<([a-zA-Z][a-zA-Z0-9-]*)((?:\s+[^\s=>]+(?:=(?:"[^"]*"|'[^']*'|[^\s>]+))?)*)\s*\/?>|([^<]+)/g;
  let m;
  while ((m = re.exec(html))) {
    const top = stack[stack.length - 1];
    if (m[0].startsWith('<!--')) continue;
    if (m[1]) {
      const tag = m[1].toUpperCase();
      while (stack.length > 1 && stack.pop().tagName !== tag) {}
      continue;
    }
    if (m[2]) {
      const el = doc.createElement(m[2]);
      const attrRe = /([^\s=>]+)(?:=("[^"]*"|'[^']*'|[^\s>]+))?/g;
      let a;
      while ((a = attrRe.exec(m[3] || ''))) {
        let v = a[2] === undefined ? '' : a[2];
        if (/^["']/.test(v)) v = v.slice(1, -1);
        el.setAttribute(a[1], decode(v));
      }
      top.append(el);
      if (!VOID_TAGS.has(m[2].toLowerCase())) stack.push(el);
      continue;
    }
    if (m[4] && m[4].trim()) top.append(decode(m[4]));
  }
}

function makeDocument(location) {
  const doc = new Target();
  doc.location = location;
  doc.title = 'entities - journal';
  doc.readyState = 'complete';
  doc.createElement = (tag) => new Element(doc, tag);
  doc.createTextNode = (t) => new TextNode(t);
  doc.createDocumentFragment = () => {
    const f = new Element(doc, 'fragment');
    f.nodeType = 11;
    return f;
  };
  doc.documentElement = new Element(doc, 'html');
  doc.body = new Element(doc, 'body');
  doc.documentElement.append(doc.body);
  doc.activeElement = doc.body;
  doc.getElementById = (id) => doc.documentElement.querySelector('#' + id);
  doc.querySelector = (s) => doc.documentElement.querySelector(s);
  doc.querySelectorAll = (s) => doc.documentElement.querySelectorAll(s);
  doc.contains = (node) => doc.documentElement.contains(node);
  // Focus on a node the page takes out goes to the page, as a browser does.
  doc.dropFocusFrom = (node) => {
    for (let at = doc.activeElement; at; at = at.parentNode) {
      if (at === node) { doc.activeElement = doc.body; return; }
    }
  };
  doc.dispatch = (target, init) => {
    const event = Object.assign({
      target,
      bubbles: true,
      defaultPrevented: false,
      metaKey: false, ctrlKey: false, shiftKey: false, altKey: false,
      preventDefault() { this.defaultPrevented = true; },
      stopPropagation() {},
    }, init);
    const chain = [];
    for (let at = target; at; at = at.parentNode) chain.push(at);
    chain.forEach((node) => { if (node.fire) node.fire(event); });
    doc.fire(event);
    if (doc.window) doc.window.fire(event);
    return event;
  };
  return doc;
}

// ---- a clock the cases move

function makeClock() {
  let now = 0;
  let serial = 0;
  const timers = new Map();
  return {
    setTimeout(fn, ms = 0, ...args) { serial += 1; timers.set(serial, { at: now + ms, fn, args }); return serial; },
    clearTimeout(id) { timers.delete(id); },
    setInterval(fn, ms, ...args) { serial += 1; timers.set(serial, { at: now + ms, fn, args, every: ms }); return serial; },
    clearInterval(id) { timers.delete(id); },
    advance(ms) {
      const end = now + ms;
      for (;;) {
        const due = [...timers.entries()].filter(([, t]) => t.at <= end).sort((a, b) => a[1].at - b[1].at)[0];
        if (!due) break;
        const [id, t] = due;
        now = t.at;
        if (t.every) t.at += t.every; else timers.delete(id);
        t.fn(...t.args);
      }
      now = end;
    },
    live: () => timers.size,
    now: () => now,
  };
}

function abortError() {
  const error = new Error('The operation was aborted');
  error.name = 'AbortError';
  return error;
}

// ---- the journal the page reads

function summary({ offset = 0, total = 120, folder = '' } = {}) {
  const count = Math.max(0, Math.min(50, total - offset));
  return {
    items: Array.from({ length: count }, (_, i) => ({
      id: `${folder || 'p'}${offset + i}`,
      entity_id: `${folder || 'p'}${offset + i}`,
      name: `${folder === 'hidden' ? 'Hidden ' : 'Person '}${offset + i}`,
      type: 'Person',
      type_bucket: 'people',
      facets: ['work'],
      total_observation_count: 2,
      last_active_ts: 1, last_active_day: '20261101',
      blocked: folder === 'hidden',
    })),
    total,
    offset,
    entity_total: 125,
    folder_counts: { all: 120, people: 120, hidden: 5 },
    facet_counts: { work: 3 },
  };
}

function detail(id) {
  return {
    entity: {
      id, entity_id: id, name: `Person ${id}`, type: 'Person', aka: [], facets: [], blocked: false,
      is_principal: false, total_observation_count: 0,
    },
  };
}

// Answers by address. A function that returns `undefined` leaves the read out.
function journal(copy) {
  return (url, opts) => {
    const u = new URL(url, ORIGIN);
    const method = String(opts?.method || 'GET').toUpperCase();
    if (method !== 'GET') return undefined;
    if (u.pathname === '/app/entities/api/state') return { entities_copy: copy, attendance_kinds: [] };
    if (u.pathname === '/app/settings/api/facets') return { facets: [{ name: 'work', title: 'Work', color: '#2f6fdd' }] };
    if (u.pathname === '/app/entities/api/types') return { types: [{ name: 'Person' }, { name: 'Company' }, { name: 'Project' }, { name: 'Tool' }, { name: 'Place' }] };
    if (u.pathname === '/app/entities/api/journal/summary') {
      const hidden = u.searchParams.get('hidden') === 'only';
      return summary({ offset: Number(u.searchParams.get('offset') || 0), total: hidden ? 5 : (u.searchParams.get('q') ? 3 : 120), folder: hidden ? 'hidden' : '' });
    }
    if (u.pathname === '/app/entities/api/journal/tidy-up') return { id_shaped: { count: 0, members: [], items: [] }, duplicates: { count: 0, members: [], items: [] }, damage: { count: 0, paths: [] } };
    const entity = /^\/app\/entities\/api\/journal\/entity\/([^/]+)$/.exec(u.pathname);
    if (entity) return detail(decodeURIComponent(entity[1]));
    if (/^\/app\/entities\/api\/journal\/entity\/[^/]+\/(history|suggestions|preview)/.test(u.pathname)) return { items: [] };
    const facetEntity = /^\/app\/entities\/api\/work\/entity\/([^/]+)$/.exec(u.pathname);
    if (facetEntity) return { entity: { id: facetEntity[1], name: 'Work One', type: 'Person', aka: [], attached: true, detached: false }, observations: [] };
    if (/^\/app\/entities\/api\/work\/entity\/[^/]+\/grid/.test(u.pathname)) return { coverage: null, days: {} };
    if (u.pathname === '/app/entities/api/work') return { attached: [{ id: 'w1', name: 'Work One', type: 'Person' }], detected: [], hidden: [] };
    if (u.pathname.startsWith('/app/entities/api/network') || u.pathname.startsWith('/app/entities/api/history')) return { neighbors: [], items: [] };
    return {};
  };
}

// ---- one page with entities in it

function makePage(env, address = '/app/entities/', { answers, storage, place, looks } = {}) {
  let current = new URL(address, ORIGIN);
  const loads = [];
  const location = {
    get origin() { return ORIGIN; },
    get href() { return current.href; },
    set href(url) { loads.push(new URL(url, current.href).href); },
    get pathname() { return current.pathname; },
    get search() { return current.search; },
    get hash() { return current.hash; },
    set(url) { current = new URL(url, current.href); },
    assign(url) { loads.push(new URL(url, current.href).href); },
    replace(url) { loads.push(new URL(url, current.href).href); },
    reload() { loads.push('reload'); },
  };
  const doc = makeDocument(location);
  doc.loads = loads;
  const clock = makeClock();
  const calls = [];
  const links = new Set();
  let lost = false;
  const marks = [];
  const notices = [];
  const errors = [];
  const window = new Target();
  doc.window = window;
  const entries = [{ url: current.href, state: { solRoute: { id: 'e0', owner: 'router' } } }];
  let index = 0;
  // How the browser got to the entry it is on, as the shell says it (shell.html).
  window.solEntry = { how: 'load' };
  window.history = {
    get state() { return entries[index].state; },
    get length() { return entries.length; },
    scrollRestoration: 'auto',
    pushState(state, _t, url) {
      entries.splice(index + 1);
      entries.push({ url: new URL(url, current.href).href, state });
      index += 1;
      location.set(entries[index].url);
    },
    replaceState(state, _t, url) {
      entries[index] = { url: url === undefined || url === '' ? entries[index].url : new URL(url, current.href).href, state };
      location.set(entries[index].url);
    },
    go(delta) {
      const next = index + delta;
      if (next < 0 || next >= entries.length) return;
      const before = new URL(current.href);
      index = next;
      location.set(entries[index].url);
      window.solEntry.how = 'traverse';
      window.fire({ type: 'popstate', state: entries[index].state });
      if (before.hash !== current.hash) window.fire({ type: 'hashchange' });
    },
    back() { this.go(-1); },
    forward() { this.go(1); },
  };
  window.scrollY = 0;
  window.scrollTo = (_x, y) => { window.scrollY = y; window.fire({ type: 'scroll' }); };
  window.location = location;
  window.document = doc;
  window.setTimeout = clock.setTimeout;
  window.clearTimeout = clock.clearTimeout;
  window.setInterval = clock.setInterval;
  window.clearInterval = clock.clearInterval;
  window.matchMedia = () => ({ matches: false });
  window.confirm = () => { throw new Error("browser confirm is forbidden"); };
  window.crypto = { getRandomValues: (bytes) => { bytes.fill(9); return bytes; } };
  const store = storage || new Map();
  window.sessionStorage = {
    getItem: (k) => (store.has(k) ? store.get(k) : null),
    setItem: (k, v) => store.set(k, String(v)),
    removeItem: (k) => store.delete(k),
  };
  window.beginViewReady = (view, detail) => {
    let done = false;
    return (state) => { if (!done) { done = true; marks.push(Object.assign({ view, state }, detail)); } };
  };
  window.CONVEY_COPY = { RELOAD_HINT: 'reload to try again.', STILL_WORKING: 'still working…' };
  window.SurfaceState = {
    loading: ({ text = 'loading…' } = {}) => `<div class="surface-state surface-state--loading" role="status"><span class="surface-state-text">${text}</span></div>`,
    error: ({ heading = '', retry } = {}) => `<div class="surface-state surface-state--error" role="alert"><h2 class="surface-state-heading">${heading}</h2>${retry ? '<button type="button" class="surface-state-retry">try again</button>' : ''}</div>`,
    replaceLoading(id, html) { const node = doc.getElementById(id); if (node) node.innerHTML = html; },
    serverMessageFrom: (err) => err?.serverMessage || '',
  };
  window.JournalFormat = { day: (key) => `day ${key}`, dayFull: (key) => `day ${key}`, stream: (raw) => raw, knownStream: (raw) => raw, segmentTimeOfDay: (key) => key, eraseArgs: (key) => [['when', 'date'], ['erase_day', `day ${key}`]], timestamp: (ts) => String(ts), entityType: (type) => String(type || '').toLowerCase().replace('company', 'organization'), isPlace: (entity) => String(entity?.type || '').toLowerCase() === 'place' };
  window.AppServices = { notifications: { show: (notice) => notices.push(notice) && notice, dismiss: (notice) => { if (notices.includes(notice)) notices.splice(notices.indexOf(notice), 1); } }, escapeHtml: (s) => String(s) };
  window.logError = (error, context) => { errors.push({ error, context }); };
  // The modal layer reconciles a frame after a dialog opens or closes; the
  // cases call `reconcile` where that frame would come.
  doc.inertDialog = null;
  window.ConveyModalLayer = {
    reconcile() {
      const open = ['entityDeleteModal', 'detachConfirmModal'].map((id) => doc.getElementById(id))
        .find((node) => node && node.style.display === 'flex');
      doc.inertDialog = open || null;
    },
  };
  window.appEvents = {
    buildChanged: () => page.buildChanged,
    onConnectionState: () => () => {},
    linkLost: () => lost,
    onLink: (fn) => { links.add(fn); return () => links.delete(fn); },
    verify: () => Promise.resolve(true),
  };
  window.__SOL_ENTRY_TABLE__ = { views: { entities: { contract: true, fragment: '/app/entities/workspace', scripts: [], styles: [] } } };
  window.solShellData = { apps: [{ name: 'entities', label: 'entities', workspace_url: '/app/entities/workspace' }] };

  const serve = answers || journal(env.copy);
  const ask = (url, opts = {}) => new Promise((resolve, reject) => {
    const call = {
      url: new URL(url, current.href).pathname + new URL(url, current.href).search,
      method: String(opts?.method || 'GET').toUpperCase(),
      body: opts?.body ? JSON.parse(opts.body) : null,
      aborted: false, settled: false,
      answer(body, status = 200) {
        if (call.settled) return;
        call.settled = true;
        resolve(new Response(JSON.stringify(body), { status }));
      },
      fail(error) { if (!call.settled) { call.settled = true; reject(error); } },
    };
    if (opts?.signal) {
      const onAbort = () => { call.aborted = true; call.fail(abortError()); };
      if (opts.signal.aborted) onAbort();
      else opts.signal.addEventListener('abort', onAbort, { once: true });
    }
    calls.push(call);
    const value = page.hold(call) ? undefined : serve(url, opts);
    if (value instanceof Error) Promise.resolve().then(() => call.fail(value));
    else if (value instanceof Response) Promise.resolve().then(() => { call.settled = true; resolve(value); });
    else if (value !== undefined) Promise.resolve().then(() => call.answer(value));
  });
  window.fetch = ask;

  // The shell around the view: a rail with home and entities, and <main>.
  parseInto(doc, doc.body, '<nav id="app-rail"><a href="/app/home/" data-app-name="home">home</a><a href="/app/entities/" data-app-name="entities">entities</a></nav><main id="main-content" tabindex="-1"></main><div id="view-announcer"></div>');
  const main = doc.getElementById('main-content');

  // It goes on with the clock the cases move, as the timers do.
  const began = Date.now();
  const PageDate = class extends Date {};
  PageDate.now = () => began + clock.now();
  const context = journalContext({
    window, document: doc, location, history: window.history,
    fetch: ask, URL, URLSearchParams, AbortController, AbortSignal, DOMException, Headers, Response, ReadableStream, TextDecoder, TextEncoder, WeakMap, WeakRef, Map, Set, Promise,
    console, Math, Number, String, Object, Array, Boolean, Date: PageDate, Intl, JSON, Error, TypeError, RegExp, Uint8Array, Symbol,
    setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout,
    setInterval: clock.setInterval, clearInterval: clock.clearInterval,
    performance: { mark() {}, clearMarks() {} },
    getComputedStyle: () => ({ lineHeight: `${LINE_HEIGHT}px` }),
  });
  context.self = window;
  // The window's own names, and the view's code sees the page's names.
  Object.keys(window).forEach(() => {});
  const shell = path.join(env.manifestDir, 'assets/static');
  const load = (file) => vm.runInContext(fs.readFileSync(path.join(shell, file), 'utf8'), context, { filename: file });
  ['api.js', 'store.js', 'continuity.js'].forEach(load);
  context.window.JournalClock ??= { today: () => '20260101' };
  loadMoves(context);
  ['views.js', 'writes.js', 'router.js', 'question.js'].forEach(load);
  // The window is the context's global object in a browser; here the
  // contract's own names are copied across.
  ['SolStore', 'SolViews', 'solRouter'].forEach((name) => { window[name] = context.window[name] || context[name]; });
  if (looks) {
    load('glance.js');
    window.SolGlance = context.window.SolGlance || context.SolGlance;
    Object.assign(window.SolGlance.looks, looks);
  }
  // Coming back: the shell gives the view what it saved as it was left (places.js).
  if (place) {
    load('places.js');
    // Each visit has it to itself.
    const given = JSON.parse(JSON.stringify(place));
    window.solPlaces = { ...(context.window.solPlaces || context.solPlaces), arriving: () => given };
  }

  const page = {
    env, window, doc, main, clock, calls, marks, notices, errors, entries, location, loads, store, context,
    buildChanged: false,
    holds: [],
    // The link goes, or the journal answers again.
    link(up) {
      lost = !up;
      [...links].forEach((fn) => fn(lost));
    },
    // Covers the page, or uncovers it, as dashboard-lock.js and moves.js do.
    lock() {
      window.solDashboardLock = { covered: true };
      window.fire({ type: 'sol-dashboard-locked' });
      window.fire({ type: 'sol-dashboard-lock-engaged' });
      window.fire({ type: 'sol-dashboard-pin-needed' });
      window.SolWrites.lock();
    },
    unlock() {
      window.solDashboardLock.covered = false;
      window.fire({ type: 'sol-dashboard-unlocked' });
    },
    hold(call) { return page.holds.some((test) => test(call)); },
    index: () => index,
    windowKeys: () => Object.keys(window).sort(),
    q: (s) => doc.querySelector(s),
    byId: (id) => doc.getElementById(id),
    reads: (prefix) => calls.filter((c) => c.method === 'GET' && c.url.startsWith(prefix)),
    writes: () => calls.filter((c) => c.method !== 'GET'),
    place() {
      main.replaceChildren();
      parseInto(doc, main, env.markup);
    },
    loadScript() {
      vm.runInContext(env.script, context, { filename: 'entities-workspace.js' });
    },
    async mount() {
      page.ready = [];
      page.view = await window.SolViews.mount('entities', { reportReady: (s) => page.ready.push(s) });
      await settle();
      return page.view;
    },
    startRouter() {
      window.solRouter.start('entities');
    },
    // What the view gives the shell to keep, as the plain data the shell keeps it as.
    saved: () => JSON.parse(JSON.stringify(window.SolViews.current().ctx.kept.save().state)),
    // Another view takes the page, as the router's move and place() do.
    leave(next = '/app/home/') {
      window.history.pushState({ solRoute: { id: 'r' + entries.length, owner: 'router' } }, '', next);
      window.SolViews.dispose();
      main.replaceChildren();
      parseInto(doc, main, '<section id="home"><h1>home</h1></section>');
    },
    type(id, value) {
      const field = doc.getElementById(id);
      field.value = value;
      doc.dispatch(field, { type: 'input' });
    },
    visible(id) {
      const node = doc.getElementById(id);
      return !!node && node.checkVisibility();
    },
  };
  return page;
}

function flush() {
  return new Promise((resolve) => setImmediate(resolve));
}

async function settle() {
  for (let i = 0; i < 12; i += 1) await flush();
}

async function boot(env, address, options) {
  const p = makePage(env, address, options);
  p.loadScript();
  p.place();
  await p.mount();
  p.startRouter();
  await settle();
  return p;
}

function listRows(p) {
  return p.byId('journal-entity-cards-content').querySelectorAll('.journal-row');
}

function focusIsSomewhere(p, label) {
  const active = p.doc.activeElement;
  assert.ok(active && active !== p.doc.body, `${label}: focus is never on the body`);
}

// The fragment as the journal serves it, and the copy it reads.
function pageEnv(manifestDir) {
  const workspace = fs.readFileSync(path.join(manifestDir, 'assets/entities/workspace.html'), 'utf8');
  const scriptStart = workspace.indexOf('<script>\n// Entities on the view contract');
  const script = workspace.slice(scriptStart + '<script>'.length, workspace.lastIndexOf('</script>'));
  const markup = workspace.slice(0, scriptStart)
    .replace(/<style>[\s\S]*?<\/style>/g, '')
    .replace(/<script[^>]*><\/script>/g, '')
    .replace(/<link[^>]*>/g, '');
  const copy = readCopyTable(path.join(manifestDir, '../solstone-core-entities/src/data/entities_copy.json'));
  return { manifestDir, script, markup, copy };
}

// How the page names the entity a request is about, for the same cases.
function chosenSource(workspace) {
  return workspace.slice(workspace.indexOf('  function journalEntityUrl('), workspace.indexOf('  function facetEntitiesUrl('));
}

// The page's `settleChange` for cases that run one of its functions alone,
// with the answer as all there is to go by.
function settleChangeAlone(apiJson) {
  return async ({ url, method = 'POST', payload, refused = [], already = [] }) => {
    try {
      return { state: 'saved', value: await apiJson(url, { method, body: payload === undefined ? undefined : JSON.stringify(payload) }) };
    } catch (error) {
      return { state: [...refused, ...already].includes(error.reasonCode) ? 'refused' : 'unconfirmed', error };
    }
  };
}

// The same for the page's `followChange`: the owner is still where they pressed.
async function followChangeAlone(start, { fallback, done, failed, told }) {
  const result = await start(() => {});
  if (result.state !== 'saved') {
    failed(fallback, result);
    return;
  }
  await done(result);
  told?.(result);
}

// Run from entities_workspace_dom.js: answers with the number of cases.
module.exports = async function entitiesContractCases(manifestDir) {
  const env = pageEnv(manifestDir);
  const { copy } = env;

  // ---- AC 1: a contract view

  await test('what the view says it needs is what opening it asks for', async () => {
    const base = journal(env.copy);
    const answers = (url, opts) => (new URL(url, ORIGIN).searchParams.get('type') === 'nonsense'
      ? new Response(JSON.stringify({ error: 'no', reason_code: 'invalid_entity_type' }), { status: 400 })
      : base(url, opts));
    for (const [address, count] of [
      ['/app/entities/', 3], ['/app/entities/?q=bo%20b&folder=hidden&sort=name&page=2', 3], ['/app/entities/?type=person', 3],
      ['/app/entities/?folder=duplicates&q=bo', 4], ['/app/entities/?folder=nonsense&page=3', 4],
      ['/app/entities/#p1', 3], ['/app/entities/?facet=work', 4], ['/app/entities/?facet=work#w1', 5],
      ['/app/entities/?facet=gone', 3], ['/app/entities/?facet=gone#p1', 4],
    ]) {
      const p = await boot(env, address, { answers });
      const opened = p.calls.filter((call) => call.method === 'GET').map((call) => call.url);
      const elsewhere = makePage(env, '/app/home/');
      let view;
      elsewhere.window.SolViews.register = (_name, definition) => { view = definition; };
      elsewhere.loadScript();
      const named = [];
      const usable = {};
      await view.needs(elsewhere.window.SolViews.routeOf(new URL(address, ORIGIN)), async (url, options) => {
        named.push(url);
        usable[url] = [...(options?.usable || [])];
        const value = answers(url);
        return value instanceof Response ? value.json() : value;
      });
      assert.deepStrictEqual(named.filter((url) => !opened.includes(url)), [], address);
      assert.strictEqual(new Set(named).size, count, address);
      named.forEach((url) => {
        const drawn = /\/entity\//.test(url) ? [404] : url.includes('type=') ? [400] : [];
        assert.deepStrictEqual(usable[url], drawn, url);
      });
    }
  });

  await test('the script only registers: nothing reads, draws or listens at load', async () => {
    const p = makePage(env);
    p.place();
    const keys = p.windowKeys();
    const listeners = [p.window.listenerCount(), p.doc.listenerCount()];
    p.loadScript();
    assert.strictEqual(p.calls.length, 0, 'no read at load');
    assert.deepStrictEqual(p.windowKeys(), keys, 'nothing is added to the window');
    assert.deepStrictEqual([p.window.listenerCount(), p.doc.listenerCount()], listeners, 'no listener at load');
    assert.strictEqual(p.window.SolViews.registered('entities'), true);
    assert.strictEqual(p.clock.live(), 0, 'no timer at load');
  });

  await test('a mount reads its first reads once each, through the store, and draws the list', async () => {
    const p = await boot(env);
    for (const url of ['/app/entities/api/state', '/app/settings/api/facets', '/app/entities/api/journal/summary?offset=0&limit=50&hidden=exclude']) {
      assert.strictEqual(p.calls.filter((c) => c.url === url).length, 1, `${url} is read once`);
    }
    assert.ok(p.calls.every((c) => c.url.startsWith('/app/')), 'every read is an absolute address');
    assert.strictEqual(listRows(p).length, 50, 'the first page of the list is drawn');
    assert.deepStrictEqual(p.ready, ['content']);
  });

  await test('dispose leaves no listener, timer, read, global or onclick, and the view mounts again', async () => {
    const p = makePage(env);
    p.loadScript();
    p.place();
    const keys = p.windowKeys();
    const counts = [p.window.listenerCount(), p.doc.listenerCount()];
    const timers = p.clock.live();
    p.holds.push((call) => call.url.startsWith('/app/entities/api/journal/tidy-up'));
    await p.mount();
    // Open the scope menu (a capture press on the document), start a search's
    // debounce and an inline error's timer, then leave with all of it live.
    p.byId('entities-scope-trigger').click();
    p.type('journal-entity-card-search', 'per');
    assert.ok(p.clock.live() > timers, 'the debounce is a live timer');
    assert.ok(p.view.ctx.held().listeners >= 5, 'window and document listeners are the mount\'s');
    const tidy = p.calls.find((c) => c.url.startsWith('/app/entities/api/journal/tidy-up'));
    const view = p.view;
    p.leave();
    await settle();
    assert.strictEqual(tidy.aborted, true, 'a read in flight is aborted');
    assert.deepStrictEqual(JSON.parse(JSON.stringify(view.ctx.held())), { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 });
    assert.deepStrictEqual([p.window.listenerCount(), p.doc.listenerCount()], counts, 'every window and document listener is gone');
    assert.strictEqual(p.clock.live(), timers, 'every timer is gone');
    assert.deepStrictEqual(p.windowKeys(), keys, 'nothing stays on the window');
    assert.strictEqual(p.window.onclick, undefined, 'no onclick slot is taken');
    p.clock.advance(5000);
    await settle();
    assert.strictEqual(p.byId('home') !== null, true, 'the next view is untouched');
    // And again, in the same document.
    p.window.history.pushState({ solRoute: { id: 'again', owner: 'router' } }, '', '/app/entities/');
    p.place();
    await p.mount();
    assert.strictEqual(listRows(p).length, 50, 'a second mount in one document draws the list');
    assert.strictEqual(p.errors.length, 0, 'no error logged');
  });

  await test('a mount that throws part-way takes back what it added', async () => {
    const p = makePage(env);
    p.loadScript();
    p.place();
    p.byId('journal-detail-edit-form').remove();
    const counts = [p.window.listenerCount(), p.doc.listenerCount()];
    await assert.rejects(p.window.SolViews.mount('entities', {}));
    assert.deepStrictEqual([p.window.listenerCount(), p.doc.listenerCount()], counts, 'the listeners it added are gone');
    assert.strictEqual(p.window.SolViews.current(), null);
  });

  await test('leaving with the delete dialog open gives the page its scroll back', async () => {
    const p = await boot(env, '/app/entities/#p3');
    p.byId('journal-detail-delete-btn').click();
    await settle();
    assert.strictEqual(p.doc.body.style.overflow, 'hidden', 'the dialog holds the page');
    p.leave();
    assert.strictEqual(p.doc.body.style.overflow, '', 'the next view scrolls');
  });

  // ---- AC 2: a write is never lost or doubled by leaving

  await test('a merge in flight when the owner leaves finishes, and its late answer sets no address and draws nothing', async () => {
    const serve = journal(copy);
    const answers = (url, opts) => {
      if (opts?.method === 'POST' && String(url) === '/app/entities/api/merge') {
        const body = JSON.parse(opts.body);
        return body.commit ? undefined : { aliases_added: 1, emails_added: 0 };
      }
      return serve(url, opts);
    };
    const p = await boot(env, '/app/entities/#p3', { answers });
    p.type('journal-detail-merge-target', 'Person 1');
    p.clock.advance(400);
    await settle();
    const option = p.byId('journal-detail-merge-results').querySelectorAll('button').find((b) => /Person 1/.test(b.textContent));
    assert.ok(option, 'the merge picker offers the target');
    option.click();
    p.byId('journal-detail-merge-btn').click();
    await settle();
    p.byId('journal-detail-merge-preview').querySelector('button').click();
    answerQuestion(p);
    await settle();
    const commit = p.calls.find((c) => c.method === 'POST' && c.body?.commit);
    assert.ok(commit, 'the merge is committed');
    p.leave();
    const entries = p.entries.map((e) => e.url);
    const homeText = p.main.textContent;
    const reads = p.calls.length;
    assert.strictEqual(commit.aborted, false, 'leaving never cuts a write');
    commit.answer({ merge_id: 'm1' });
    await settle();
    assert.deepStrictEqual(p.entries.map((e) => e.url), entries, 'no hash is written onto the next view');
    assert.strictEqual(p.location.href, `${ORIGIN}/app/home/`);
    assert.strictEqual(p.main.textContent, homeText, 'nothing is drawn on the next view');
    assert.strictEqual(p.calls.length, reads, 'no list read after the view has gone');
    assert.strictEqual(p.calls.filter((c) => c.method === 'POST' && c.body?.commit).length, 1, 'the merge went out once');
  });

  await test('a merge that answers while entities is showing opens the target, one entry', async () => {
    const serve = journal(copy);
    const answers = (url, opts) => {
      if (opts?.method === 'POST' && String(url) === '/app/entities/api/merge') {
        return JSON.parse(opts.body).commit ? { merge_id: 'm1' } : { aliases_added: 0, emails_added: 0 };
      }
      return serve(url, opts);
    };
    const p = await boot(env, '/app/entities/#p3', { answers });
    p.type('journal-detail-merge-target', 'Person 1');
    p.clock.advance(400);
    await settle();
    p.byId('journal-detail-merge-results').querySelectorAll('button').find((b) => /Person 1/.test(b.textContent)).click();
    p.byId('journal-detail-merge-btn').click();
    await settle();
    const i = p.index();
    p.byId('journal-detail-merge-preview').querySelector('button').click();
    answerQuestion(p);
    await settle();
    assert.strictEqual(p.index(), i + 1, 'one entry, as the hash was');
    assert.strictEqual(p.location.hash, '#p1');
    assert.ok(p.calls.some((c) => c.url === '/app/entities/api/journal/entity/p1'), 'the target is read');
  });

  await test('a delete in flight when the owner leaves is not cut, and its late answer shows nothing', async () => {
    const p = await boot(env, '/app/entities/#p3');
    p.holds.push((call) => call.method === 'DELETE');
    p.byId('journal-detail-delete-btn').click();
    await settle();
    p.byId('entityDeleteModalConfirm').click();
    await settle();
    const del = p.calls.find((c) => c.method === 'DELETE');
    assert.ok(del, 'the delete went out');
    const notices = p.notices.length;
    p.leave();
    const entries = p.entries.length;
    assert.strictEqual(del.aborted, false, 'leaving never cuts a write');
    const homeText = p.main.textContent;
    del.answer({ success: true, trash: { id: 't1', erase_at: null } });
    await settle();
    assert.strictEqual(p.notices.length, notices, 'no receipt after the view has gone');
    assert.strictEqual(p.entries.length, entries, 'no history entry is written');
    assert.strictEqual(p.main.textContent, homeText, 'nothing is drawn on the next view');
    assert.strictEqual(p.calls.filter((c) => c.method === 'DELETE').length, 1, 'the write went out once');
    assert.strictEqual(p.errors.length, 0);
  });

  await test('leaving during tidy-up ends as a reload does: stopped, the same operation, on return', async () => {
    const storage = new Map();
    const ids = Array.from({ length: 120 }, (_, i) => `id${i}`);
    const serve = journal(copy);
    const answers = (url, opts) => {
      if (String(url).startsWith('/app/entities/api/journal/tidy-up')) {
        return { id_shaped: { count: ids.length, actionable: true, members: ids, items: ids.slice(0, 50).map((id) => ({ id, name: id })) }, duplicates: { count: 0, members: [], items: [] }, damage: { count: 0, paths: [] } };
      }
      if (opts?.method === 'POST' && String(url) === '/app/entities/api/journal/block') {
        const body = JSON.parse(opts.body);
        return { hidden: body.ids, already_hidden: [], missing: [], unreadable: [] };
      }
      return serve(url, opts);
    };
    const p = await boot(env, '/app/entities/?folder=ids', { answers, storage });
    // The second batch is still out when the owner leaves.
    p.holds.push((call) => call.method === 'POST' && call.body?.ids?.[0] === 'id50');
    const hide = p.byId('journal-ids-panel').querySelector('[data-action="tidy-hide"]');
    assert.ok(hide, 'the panel offers its bulk hide');
    assert.strictEqual(hide.disabled, true, 'look like an ID starts unselected');
    const selectAll = p.byId('journal-ids-panel').querySelector('[data-action="ids-select-all"]');
    assert.ok(selectAll, 'the panel offers selecting all ID-like items');
    selectAll.click();
    const hideReady = p.byId('journal-ids-panel').querySelector('[data-action="tidy-hide"]');
    assert.strictEqual(hideReady.disabled, false, 'bulk hide enables after selection');
    hideReady.click();
    await settle();
    p.clock.advance(200);
    await settle();
    const second = p.calls.find((c) => c.method === 'POST' && c.body?.ids?.[0] === 'id50');
    assert.ok(second, 'the second batch is in flight');
    const record = JSON.parse(storage.get('entities.tidyOperation'));
    assert.strictEqual(record.phase, 'hiding');
    p.leave();
    second.answer({ hidden: second.body.ids, already_hidden: [], missing: [], unreadable: [] });
    await settle();
    p.clock.advance(5000);
    await settle();
    assert.strictEqual(p.calls.filter((c) => c.method === 'POST').length, 2, 'no batch starts after the view has gone');
    assert.deepStrictEqual(JSON.parse(storage.get('entities.tidyOperation')), record, 'the record is the one a reload finds');
    // Back to entities.
    p.window.history.pushState({ solRoute: { id: 'back', owner: 'router' } }, '', '/app/entities/?folder=ids');
    p.place();
    await p.mount();
    const toast = p.byId('journal-tidy-toast');
    assert.strictEqual(toast.getAttribute('data-tidy-state'), 'hide-stopped', 'the toast shows it stopped');
    toast.querySelectorAll('button').find((b) => b.getAttribute('data-action') === 'retry-hide').click();
    await settle();
    const again = p.calls.filter((c) => c.method === 'POST').at(-1);
    assert.strictEqual(again.body.operation, record.id, 'going on keeps its operation id');
  });

  await test('a recover from a receipt after leaving runs the same write and draws only its notice', async () => {
    const p = await boot(env, '/app/entities/#p3');
    p.byId('journal-detail-delete-btn').click();
    await settle();
    p.holds.push(() => false);
    const del = () => p.calls.find((c) => c.method === 'DELETE');
    p.byId('entityDeleteModalConfirm').click();
    await settle();
    del().answer({ success: true, trash: { id: 't9', erase_at: null } });
    await settle();
    const receipt = p.notices.at(-1);
    const recover = receipt.buttons.find((b) => b.label === receipt.buttons[0].label);
    p.leave();
    const homeText = p.main.textContent;
    const entries = p.entries.length;
    const reads = p.calls.filter((c) => c.method === 'GET').length;
    const done = recover.onClick();
    await settle();
    const post = p.calls.find((c) => c.method === 'POST' && c.url === '/app/settings/api/trash/recover');
    assert.ok(post && post.body.ids[0] === 't9', 'the recover goes out');
    post.answer({ done: ['t9'] });
    await done;
    await settle();
    assert.ok(/back|recover/i.test(p.notices.at(-1).title), 'its receipt is shown');
    assert.strictEqual(p.main.textContent, homeText, 'nothing is drawn on the next view');
    assert.strictEqual(p.entries.length, entries, 'no history entry');
    assert.strictEqual(p.calls.filter((c) => c.method === 'GET').length, reads, 'no list read');
  });

  // ---- AC 3: its own moves, in the page

  await test('a folder, a page, a search, an entity and back: one entry each, or a replace where the list replaces', async () => {
    const p = await boot(env);
    const at = () => p.index();
    let i = at();
    p.byId('journal-folders').querySelectorAll('button').find((b) => b.getAttribute('data-folder') === 'hidden').click();
    await settle();
    assert.strictEqual(at(), i + 1, 'a folder is one entry');
    assert.strictEqual(p.location.search, '?folder=hidden');
    focusIsSomewhere(p, 'folder');
    assert.strictEqual(p.doc.activeElement.getAttribute('data-folder'), 'hidden', 'focus is on the folder chosen');
    p.byId('journal-folders').querySelectorAll('button').find((b) => b.getAttribute('data-folder') === '').click();
    await settle();
    i = at();
    p.byId('journal-list-pager').querySelectorAll('button')[1].click();
    await settle();
    assert.strictEqual(at(), i + 1, 'a page is one entry');
    assert.strictEqual(p.location.search, '?page=2');
    focusIsSomewhere(p, 'page');
    i = at();
    p.type('journal-entity-card-search', 'per');
    p.clock.advance(300);
    await settle();
    assert.strictEqual(at(), i, 'a search replaces, as it did');
    assert.strictEqual(p.location.search, '?q=per');
    i = at();
    listRows(p)[1].click();
    await settle();
    assert.strictEqual(at(), i + 1, 'opening an entity is one entry');
    assert.strictEqual(p.location.hash, '#p1');
    assert.ok(p.visible('journal-entity-detail-view'), 'the entity is shown');
    assert.strictEqual(p.doc.activeElement, p.byId('journal-detail-name'), 'focus is on its name');
    assert.ok(p.marks.some((m) => m.view === 'entities' && m.update), 'an own move reports ready');
    i = at();
    p.q('#journal-entity-detail-view [data-entities-action="list"]').click();
    await settle();
    assert.strictEqual(at(), i + 1, 'back to the list is one entry');
    assert.strictEqual(p.location.hash, '');
    assert.ok(p.visible('journal-entities-view'), 'the list is shown');
    assert.strictEqual(p.doc.activeElement.getAttribute('data-entity-id'), 'p1', 'focus is on the entity just left');
    assert.ok(p.entries.every((e) => e.state?.solRoute?.id), 'every entry carries its router id');
    assert.strictEqual(p.loads.length, 0, 'no page load');
  });

  await test('an entity opened from the list opens at its top, and its back link puts the list back where it was', async () => {
    const p = await boot(env);
    // What the view tells the router of its own entries: a phone's Back goes by it.
    const told = [];
    const { viewEntry } = p.window.solRouter;
    p.window.solRouter = {
      ...p.window.solRouter,
      viewEntry(kind, url, options) {
        told.push([kind, Boolean(options?.link), Boolean(options?.back)].join());
        viewEntry(kind, url, options);
      }
    };
    p.window.scrollTo(0, 820);
    listRows(p)[20].click();
    await settle();
    assert.strictEqual(p.window.scrollY, 0, 'the entity\'s page at its top, its name in view');
    p.window.scrollTo(0, 300);
    p.q('#journal-entity-detail-view [data-entities-action="list"]').click();
    await settle();
    assert.deepStrictEqual(told.filter((one) => one.startsWith('push')), ['push,true,false', 'push,false,true']);
    assert.strictEqual(p.window.scrollY, 820, 'the list where it was');
    assert.strictEqual(p.doc.activeElement.getAttribute('data-entity-id'), 'p20', 'on the row just left');
  });

  await test('back and forward restore the list, the entity and the scroll, without reading the list again', async () => {
    const p = await boot(env);
    p.byId('journal-list-pager').querySelectorAll('button')[1].click();
    await settle();
    p.window.scrollTo(0, 640);
    listRows(p)[3].click();
    await settle();
    p.window.scrollTo(0, 0);
    const summaries = p.reads('/app/entities/api/journal/summary').length;
    p.window.history.back();
    await settle();
    assert.strictEqual(p.location.search, '?page=2');
    assert.ok(p.visible('journal-entities-view'), 'back shows the list');
    assert.strictEqual(listRows(p)[0].getAttribute('data-entity-id'), 'p50', 'on its page');
    assert.strictEqual(p.reads('/app/entities/api/journal/summary').length, summaries, 'the list it holds, no read');
    assert.strictEqual(p.window.scrollY, 640, 'its scroll');
    focusIsSomewhere(p, 'back');
    p.window.history.forward();
    await settle();
    assert.strictEqual(p.location.hash, '#p53');
    assert.ok(p.visible('journal-entity-detail-view'), 'forward shows the entity');
    p.window.history.back();
    p.window.history.back();
    await settle();
    assert.strictEqual(p.location.search, '');
    assert.strictEqual(listRows(p)[0].getAttribute('data-entity-id'), 'p0', 'the first page again');
    assert.strictEqual(p.loads.length, 0);
  });

  await test('a step through the history reads nothing until the journal has said it is still this one', async () => {
    const p = await boot(env);
    listRows(p)[3].click();
    await settle();
    p.window.history.back();
    await settle();
    const before = p.calls.length;
    let say = null;
    p.window.solDashboardLock = { sameJournal: () => new Promise((resolve) => { say = resolve; }) };
    p.window.history.forward();
    await settle();
    assert.ok(typeof say === 'function', 'it is asked');
    assert.deepStrictEqual([p.calls.length, p.visible('journal-entities-view')], [before, true]);
    say('same');
    await settle();
    assert.ok(p.visible('journal-entity-detail-view') && p.calls.length > before, 'then the entity is read and drawn');
  });

  await test('a facet is one entry, back restores the whole journal, and the inline links work after an in-page mount', async () => {
    const p = await boot(env, '/app/entities/');
    const i = p.index();
    p.byId('entities-scope-trigger').click();
    p.byId('entities-scope-menu').querySelectorAll('[role="option"]')[1].click();
    await settle();
    assert.strictEqual(p.index(), i + 1, 'a facet is one entry');
    assert.strictEqual(p.location.search, '?facet=work');
    assert.strictEqual(p.doc.activeElement, p.byId('entities-scope-trigger'), 'focus is on the scope control');
    // The facet's card opens its entity; its back link and "in all facets" work.
    p.window.history.pushState(p.window.history.state, '', '/app/entities/?facet=work');
    p.context.window.solRouter.viewEntry('push', '/app/entities/?facet=work#w1');
    p.window.fire({ type: 'popstate' });
    await settle();
    assert.ok(p.visible('entity-detail-view'), 'the facet\'s entity is shown');
    p.q('#entity-detail-view [data-entities-action="list"]').click();
    await settle();
    assert.ok(p.visible('entities-list-view'), 'its back link shows the facet\'s list');
    p.context.window.solRouter.viewEntry('push', '/app/entities/?facet=work#w1');
    p.window.fire({ type: 'popstate' });
    await settle();
    p.q('[data-entities-action="all-facets"]').click();
    await settle();
    assert.strictEqual(p.location.search, '', '"in all facets" leaves the facet');
    assert.strictEqual(p.location.hash, '#w1');
    p.window.history.back();
    await settle();
    assert.strictEqual(p.location.search, '?facet=work', 'back restores the facet');
    assert.strictEqual(p.loads.length, 0);
  });

  await test('a facet with nothing attached shows what can be starred there, and offers an add', async () => {
    const reads = {
      starrable: { attached: [], detected: [{ name: 'Rosalind', type: 'Person', count: 2, last_seen: '20261101' }], hidden: [] },
      cleared: { attached: [], detected: [], hidden: [{ name: 'Noise', type: 'Tool', count: 1, last_seen: '20261101' }] },
      unreadable: { attached: [], detected: [], hidden: [], hidden_unreadable: true },
      bare: { attached: [], detected: [], hidden: [], hidden_unreadable: false },
    };
    const base = journal(env.copy);
    const answers = (url, opts) => {
      const { pathname } = new URL(url, ORIGIN);
      if (pathname === '/app/settings/api/facets') {
        return { facets: ['work', ...Object.keys(reads)].map((name) => ({ name, title: name, color: '#2f6fdd' })) };
      }
      if (pathname === '/app/entities/api/starrable/detected/hide') return { search_queued: true };
      const facet = /^\/app\/entities\/api\/([^/]+)$/.exec(pathname)?.[1];
      return reads[facet] || base(url, opts);
    };
    const adds = (p, host) => p.byId(host).querySelectorAll('a').map((a) => a.getAttribute('href') || a.href);
    const addTo = (facet) => `/app/settings/facets/${facet}?add=name#clues`;
    // The summary counts none of these facets, so only the facet's own read can tell them apart.
    for (const facet of ['starrable', 'cleared', 'unreadable']) {
      const p = await boot(env, `/app/entities/?facet=${facet}`, { answers });
      assert.ok(p.visible('entities-list-view'), `${facet}: the list is shown`);
      assert.ok(!p.visible('facet-entities-empty-view'), `${facet}: not the page-level empty state`);
      assert.deepStrictEqual(adds(p, 'no-facet-entities'), [addTo(facet)], `${facet}: the cards region offers the add`);
    }
    const starrable = await boot(env, '/app/entities/?facet=starrable', { answers });
    assert.strictEqual(starrable.byId('all-entities-tbody').querySelectorAll('tr').length, 1, 'the detected name can be starred');
    const cardsLine = (p) => p.byId('no-facet-entities').querySelector('p').textContent;
    const invitesStar = cardsLine(starrable);
    assert.strictEqual(invitesStar, env.copy.ENT_CARDS_EMPTY, 'the cards line points at the name below');
    starrable.byId('all-entities-tbody').querySelector('.ent-hide-btn').click();
    await settle();
    assert.notStrictEqual(cardsLine(starrable), invitesStar, 'with the last one hidden, it stops');
    const bare = await boot(env, '/app/entities/?facet=bare', { answers });
    assert.ok(bare.visible('facet-entities-empty-view') && !bare.visible('entities-list-view'), 'a facet with nothing to show has the page-level empty state');
    assert.deepStrictEqual(adds(bare, 'facet-entities-empty-add'), [addTo('bare')]);
  });

  await test('a facet read that lands or fails after the owner moved to another facet is dropped', async () => {
    for (const outcome of ['lands', 'fails']) {
      const base = journal(env.copy);
      const answers = (url, opts) => {
        const { pathname } = new URL(url, ORIGIN);
        if (pathname === '/app/settings/api/facets') return { facets: ['work', 'bare'].map((name) => ({ name, title: name, color: '#2f6fdd' })) };
        if (pathname === '/app/entities/api/work') return undefined;
        if (pathname === '/app/entities/api/bare') return { attached: [], detected: [], hidden: [] };
        return base(url, opts);
      };
      const p = await boot(env, '/app/entities/?facet=work', { answers });
      const work = p.calls.find((call) => call.url === '/app/entities/api/work');
      p.byId('entities-scope-trigger').click();
      p.byId('entities-scope-menu').querySelectorAll('[role="option"]')[2].click();
      await settle();
      assert.strictEqual(p.location.search, '?facet=bare');
      if (outcome === 'lands') work.answer({ attached: [{ id: 'w1', name: 'Work One', type: 'Person' }], detected: [], hidden: [] });
      else work.answer({ error: 'no' }, 500);
      await settle();
      assert.ok(p.visible('facet-entities-empty-view') && !p.visible('entities-list-view'), `${outcome}: the facet on screen is the one selected`);
      assert.strictEqual(p.byId('entities-loading').querySelectorAll('.surface-state--error').length, 0, `${outcome}: no error from the one left`);
    }
  });

  await test('the detach dialog\'s buttons work after an in-page mount, and closing it keeps focus', async () => {
    const p = await boot(env, '/app/entities/?facet=work#w1');
    const opener = p.doc.createElement('button');
    p.byId('entity-detail-view').append(opener);
    opener.focus();
    p.context.window.__show = null;
    const modal = p.byId('detachConfirmModal');
    modal.style.display = 'flex';
    p.q('#detachConfirmModal [data-entities-action="detach-close"]').click();
    assert.strictEqual(modal.style.display, 'none', 'cancel closes it');
    await settle();
    focusIsSomewhere(p, 'detach close');
    modal.style.display = 'flex';
    p.byId('confirmDetachBtn').click();
    assert.strictEqual(modal.style.display, 'none', 'detach closes it');
    await settle();
    focusIsSomewhere(p, 'detach confirm');
  });

  await test('the no-slash address opens what a full load opens, at the address a full load lands on', async () => {
    const p = await boot(env, '/app/entities#p7');
    assert.strictEqual(p.location.pathname, '/app/entities/');
    assert.strictEqual(p.location.hash, '#p7');
    assert.ok(p.visible('journal-entity-detail-view'), 'the entity\'s page');
    assert.strictEqual(p.calls.filter((c) => c.url === '/app/entities/api/journal/entity/p7').length >= 1, true);
    const q = await boot(env, '/app/entities');
    assert.strictEqual(q.location.pathname, '/app/entities/');
    assert.ok(q.visible('journal-entities-view'), 'the list');
    const r = await boot(env, '/app/entities/#p2');
    assert.ok(r.visible('journal-entity-detail-view'), 'search\'s hash link opens the entity');
  });

  await test('the rail\'s entities on a folder or an entity is entities\' own entry, back to the list', async () => {
    const p = await boot(env, '/app/entities/?folder=hidden#h2');
    const i = p.index();
    const reads = p.calls.length;
    const view = p.window.SolViews.current();
    const rail = p.q('#app-rail a[data-app-name="entities"]');
    rail.focus();
    const event = rail.click();
    await settle();
    assert.strictEqual(event.defaultPrevented, true, 'no page load');
    assert.strictEqual(p.index(), i + 1, 'one entry');
    assert.strictEqual(p.location.href, `${ORIGIN}/app/entities/`);
    assert.strictEqual(p.window.SolViews.current(), view, 'not a fresh mount');
    assert.ok(p.visible('journal-entities-view'), 'the whole journal\'s list');
    assert.strictEqual(p.doc.activeElement, rail, 'focus stays on the rail');
    assert.ok(p.calls.length > reads, 'the default list is read');
    assert.strictEqual(p.loads.length, 0);
  });

  await test('a new build loads nothing by itself: moves inside the view and Back stay in the page', async () => {
    const p = await boot(env);
    p.buildChanged = true;
    const i = p.index();
    p.byId('journal-folders').querySelectorAll('button').find((b) => b.getAttribute('data-folder') === 'hidden').click();
    await settle();
    assert.strictEqual(p.index(), i + 1, 'one entry');
    assert.strictEqual(p.location.search, '?folder=hidden');
    p.window.history.back();
    await settle();
    assert.strictEqual(p.location.search, '');
    assert.ok(p.visible('journal-entities-view'));
    assert.deepStrictEqual(p.loads, []);
  });

  await test('an entity read still out when the owner leaves draws nothing, and later pops are not entities\'', async () => {
    const p = await boot(env);
    p.holds.push((call) => call.url === '/app/entities/api/journal/entity/p4');
    listRows(p)[4].click();
    await settle();
    const read = p.calls.find((c) => c.url === '/app/entities/api/journal/entity/p4');
    assert.ok(read, 'the entity is being read');
    p.leave('/app/search/');
    assert.strictEqual(read.aborted, true, 'its read ends with the view');
    const entries = p.entries.map((e) => e.url);
    const homeText = p.main.textContent;
    read.answer(detail('p4'));
    p.window.fire({ type: 'popstate' });
    p.window.fire({ type: 'hashchange' });
    await settle();
    assert.deepStrictEqual(p.entries.map((e) => e.url), entries, 'nothing is written');
    assert.strictEqual(p.main.textContent, homeText, 'nothing is drawn');
  });

  await test('back with the delete dialog or the detach dialog open closes it and gives the page its scroll back', async () => {
    const p = await boot(env);
    listRows(p)[3].click();
    await settle();
    p.byId('journal-tab-manage').click();
    await settle();
    const button = p.byId('journal-detail-delete-btn');
    button.focus();
    button.click();
    await settle();
    assert.strictEqual(p.byId('entityDeleteModal').style.display, 'flex', 'the dialog is open');
    assert.strictEqual(p.doc.body.style.overflow, 'hidden');
    p.window.history.back();
    await settle();
    assert.ok(p.visible('journal-entities-view'), 'back shows the list');
    assert.strictEqual(p.byId('entityDeleteModal').style.display, 'none', 'the dialog went with the entity\'s page');
    assert.strictEqual(p.doc.body.style.overflow, '', 'the list scrolls');
    focusIsSomewhere(p, 'after back');
    assert.strictEqual(p.writes().length, 0, 'nothing was deleted');
    // The detach dialog, on a facet's entity, the same way.
    const q = await boot(env, '/app/entities/?facet=work');
    p.window.history.pushState(null, '', '/app/entities/?facet=work');
    q.context.window.solRouter.viewEntry('push', '/app/entities/?facet=work#w1');
    q.window.fire({ type: 'popstate' });
    await settle();
    q.byId('detachConfirmModal').style.display = 'flex';
    q.window.history.back();
    await settle();
    assert.strictEqual(q.byId('detachConfirmModal').style.display, 'none', 'the detach dialog went too');
    focusIsSomewhere(q, 'after back from detach');
  });

  await test('back with the delete dialog open, focus on its button, puts focus on the row, not the page', async () => {
    const p = await boot(env);
    listRows(p)[3].click();
    await settle();
    p.byId('journal-tab-manage').click();
    await settle();
    p.byId('journal-detail-delete-btn').click();
    await settle();
    p.window.ConveyModalLayer.reconcile();
    assert.strictEqual(p.doc.activeElement, p.byId('entityDeleteModalConfirm'), 'focus is on the dialog\'s button');
    p.window.history.back();
    await settle();
    // An engine that finds focus on a hidden element drops it to the page.
    if (!p.doc.activeElement.checkVisibility()) p.doc.activeElement = p.doc.body;
    p.window.ConveyModalLayer.reconcile();
    assert.strictEqual(p.doc.activeElement.getAttribute('data-entity-id'), 'p3', 'focus is on the row of the entity left');
  });

  await test('back to a list that was never scrolled shows it at its top', async () => {
    const p = await boot(env);
    assert.strictEqual(p.window.scrollY, 0);
    listRows(p)[3].click();
    await settle();
    p.window.scrollTo(0, 700);
    p.window.history.back();
    await settle();
    assert.ok(p.visible('journal-entities-view'), 'the list');
    assert.strictEqual(p.window.scrollY, 0, 'at its top, not the entity page\'s scroll');
    p.window.history.forward();
    await settle();
    assert.strictEqual(p.window.scrollY, 700, 'forward to the entity keeps its scroll');
  });

  await test('a delete from the entity\'s page goes back to the list with focus in the view', async () => {
    const serve = journal(copy);
    const answers = (url, opts) => (opts?.method === 'DELETE' ? { success: true, trash: { id: 't1', erase_at: null } } : serve(url, opts));
    const p = await boot(env, '/app/entities/#p3', { answers });
    p.byId('journal-tab-manage').click();
    await settle();
    const button = p.byId('journal-detail-delete-btn');
    button.focus();
    button.click();
    await settle();
    p.byId('entityDeleteModalConfirm').click();
    await settle();
    assert.ok(p.visible('journal-entities-view'), 'the list');
    focusIsSomewhere(p, 'after the delete');
    assert.ok(p.notices.length >= 1, 'its receipt');
  });

  await test('a dialog closed after its opener has gone leaves focus in the view', async () => {
    const p = await boot(env, '/app/entities/#p3');
    p.byId('journal-tab-manage').click();
    await settle();
    const button = p.byId('journal-detail-delete-btn');
    button.focus();
    button.click();
    await settle();
    button.remove();
    p.byId('entityDeleteModalCancel').click();
    await settle();
    focusIsSomewhere(p, 'cancel');
  });

  await test('unhide and try again from a hidden name\'s notice, after leaving, run their write and draw only a notice', async () => {
    const serve = journal(copy);
    const answers = (url, opts) => {
      const u = String(url);
      if (u === '/app/entities/api/work' && !opts?.method) return { attached: [], detected: [{ name: 'Ada', type: 'Person', count: 2, last_seen: '20261101' }], hidden: [] };
      if (opts?.method === 'POST' && u === '/app/entities/api/work/detected/hide') return { success: true, changed: true, search_queued: false };
      if (opts?.method === 'POST' && u === '/app/entities/api/work/detected/unhide') return { success: true, changed: true, still_hidden_by: { id: 'p9', name: 'Person 9' } };
      return serve(url, opts);
    };
    const p = await boot(env, '/app/entities/?facet=work', { answers });
    const hide = p.byId('all-entities-tbody').querySelector('.ent-hide-btn');
    assert.ok(hide, 'the name has its hide');
    hide.click();
    await settle();
    const receipt = p.notices.at(-1);
    assert.strictEqual(receipt.buttons.length, 2, 'try again and unhide');
    p.leave();
    const homeText = p.main.textContent;
    const entries = p.entries.length;
    const gets = p.calls.filter((c) => c.method === 'GET').length;
    await receipt.buttons[0].onClick();
    await settle();
    assert.strictEqual(p.calls.filter((c) => c.method === 'POST' && c.url.endsWith('/detected/hide')).length, 2, 'try again hides again');
    assert.strictEqual(p.notices.at(-1).buttons.length, 2, 'and shows its own notice');
    await receipt.buttons[1].onClick();
    await settle();
    assert.ok(p.calls.some((c) => c.method === 'POST' && c.url.endsWith('/detected/unhide') && c.body.name === 'Ada'), 'unhide posts the name');
    const still = p.notices.at(-1);
    assert.ok(still.buttons[0].label && still.title, 'the still-hidden notice');
    assert.strictEqual(p.main.textContent, homeText, 'nothing is drawn on the next view');
    assert.strictEqual(p.entries.length, entries, 'no entry');
    assert.strictEqual(p.calls.filter((c) => c.method === 'GET').length, gets, 'no read');
    // Its button opens entities' address through the router, or as a page.
    still.buttons[0].onClick();
    await settle();
    assert.deepStrictEqual(p.loads, [`${ORIGIN}/app/entities/#p9`]);
  });

  // ---- where a moment, a connection and the list's order lead

  await test('a facet page\'s moment opens the day it came up in memories', async () => {
    const serve = journal(copy);
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/entities/api/work/entity/w1') {
        return { entity: { id: 'w1', name: 'Work One', type: 'Person', aka: [], attached: true, detached: false }, observations: [{ id: 1, content: 'met at the lab', source_day: '20261101', observed_at: 0 }], total: 1, has_more: false };
      }
      return serve(url, opts);
    };
    const p = await boot(env, '/app/entities/?facet=work#w1', { answers });
    const day = p.byId('detail-observations').querySelector('.observation-meta a');
    assert.ok(day, 'the moment\'s day is a link');
    assert.strictEqual(day.getAttribute('href'), '/app/memories/20261101');
  });

  await test('the all-facets page shows moments from every facet, each with its facet, a page at a time', async () => {
    const serve = journal(copy);
    const moment = (i) => ({ id: i, facet: i % 2 ? 'work' : 'home', facet_title: i % 2 ? 'Work' : 'Home', facet_color: '#2f6fdd', content: `moment ${i}`, observed_at: 0, source_day: '20261101' });
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/entities/api/journal/entity/p3/observations') {
        const offset = Number(u.searchParams.get('offset'));
        const items = Array.from({ length: Math.max(0, Math.min(50, 60 - offset)) }, (_, i) => moment(offset + i));
        return { total: 60, offset, limit: 50, has_more: offset + items.length < 60, items };
      }
      return serve(url, opts);
    };
    const p = await boot(env, '/app/entities/#p3', { answers });
    const box = p.byId('journal-detail-moments');
    const items = () => box.querySelectorAll('.observation-item');
    assert.ok(p.visible('journal-detail-moments-section'), 'the moments are on the page');
    assert.strictEqual(p.byId('journal-detail-moments-heading').textContent, copy.ENT_OBS_HEADING, 'under the moments heading');
    assert.strictEqual(items().length, 50, 'the first page');
    const facet = items()[0].querySelector('.observation-facet');
    assert.strictEqual(facet.getAttribute('data-facet'), 'home', 'each moment names its facet');
    assert.ok(facet.textContent.includes('Home'), 'by the facet\'s title');
    assert.strictEqual(items()[1].querySelector('.observation-facet').getAttribute('data-facet'), 'work');
    assert.strictEqual(items()[0].querySelector('.observation-meta a').getAttribute('href'), '/app/memories/20261101', 'its day opens in memories');
    box.querySelector('.entity-observation-show-all').click();
    await settle();
    assert.strictEqual(p.reads('/app/entities/api/journal/entity/p3/observations?offset=50').length, 1, 'the next page is asked for after the first');
    assert.strictEqual(items().length, 60, 'and added below it');
    assert.strictEqual(box.querySelector('.entity-observation-show-all'), null, 'nothing more to show');
    focusIsSomewhere(p, 'show more');
  });

  await test('a moment\'s line ends at its day: the time the journal wrote it down is not shown', async () => {
    const serve = journal(copy);
    const written = Date.parse('2026-11-03T21:15:00Z');
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/entities/api/work/entity/w1') {
        return { entity: { id: 'w1', name: 'Work One', type: 'Person', aka: [], attached: true, detached: false }, observations: [{ id: 1, content: 'met at the lab', source_day: '20261101', observed_at: written }], total: 1, has_more: false };
      }
      if (u.pathname === '/app/entities/api/journal/entity/p3/observations') {
        return { total: 1, offset: 0, limit: 50, has_more: false, items: [{ id: 1, facet: 'work', facet_title: 'Work', facet_color: '#2f6fdd', content: 'met at the lab', source_day: '20261101', observed_at: written }] };
      }
      return serve(url, opts);
    };
    for (const [address, box] of [['/app/entities/?facet=work#w1', 'detail-observations'], ['/app/entities/#p3', 'journal-detail-moments']]) {
      const p = await boot(env, address, { answers });
      const meta = p.byId(box).querySelector('.observation-meta');
      assert.ok(meta, `${box}: the moment has its line`);
      const day = meta.querySelector('a');
      assert.strictEqual(meta.childNodes.at(-1), day, `${box}: its day is the line's last part`);
    }
  });

  await test('an entity\'s all-facets page leaves a muted facet out of its facet list and facet count', async () => {
    const page = async (facets) => {
      const serve = journal(copy);
      const answers = (url, opts) => {
        if (new URL(url, ORIGIN).pathname === '/app/entities/api/journal/entity/p3') {
          const body = detail('p3');
          body.entity.facets = facets;
          body.entity.total_observation_count = 2;
          return body;
        }
        return serve(url, opts);
      };
      return boot(env, '/app/entities/#p3', { answers });
    };
    const work = { name: 'work', title: 'Work', color: '#2f6fdd', observation_count: 2 };
    const quiet = { name: 'quiet', title: 'Quiet', color: '#888888', observation_count: 3, muted: true };
    const withMuted = await page([work, quiet]);
    const without = await page([work]);
    const rows = withMuted.byId('journal-detail-facets').querySelectorAll('.facet-relationship-row');
    assert.strictEqual(rows.length, 1, 'only the unmuted facet is listed');
    assert.ok(rows[0].textContent.includes('Work') && !rows[0].textContent.includes('Quiet'), 'and it is the unmuted one');
    assert.strictEqual(withMuted.byId('journal-detail-indicators').innerHTML, without.byId('journal-detail-indicators').innerHTML,
      'the header counts what an entity in the unmuted facet alone would show');
  });

  await test('an entity only in muted facets says so instead of saying it is in none', async () => {
    const page = async (facets) => {
      const serve = journal(copy);
      const answers = (url, opts) => {
        if (new URL(url, ORIGIN).pathname === '/app/entities/api/journal/entity/p3') {
          const body = detail('p3');
          body.entity.facets = facets;
          return body;
        }
        return serve(url, opts);
      };
      return boot(env, '/app/entities/#p3', { answers });
    };
    const quiet = { name: 'quiet', title: 'Quiet', color: '#888888', observation_count: 3, muted: true };
    const onlyMuted = await page([quiet]);
    const none = await page([]);
    const said = (p) => p.byId('journal-detail-facets').querySelector('.no-facet-relationships').textContent;
    assert.strictEqual(said(onlyMuted), onlyMuted.window.JournalI18n.render('journal.window.entities.visible.text.only.in.facets.you.muted'));
    assert.strictEqual(said(none), none.window.JournalI18n.render('journal.window.entities.visible.text.not.attached.to.any.facets.yet'));
  });

  await test('a hidden entity\'s all-facets page shows no moments and asks for none', async () => {
    const serve = journal(copy);
    const answers = (url, opts) => {
      if (new URL(url, ORIGIN).pathname === '/app/entities/api/journal/entity/p3') {
        const body = detail('p3');
        body.entity.blocked = true;
        return body;
      }
      return serve(url, opts);
    };
    const p = await boot(env, '/app/entities/#p3', { answers });
    assert.ok(!p.visible('journal-detail-moments-section'), 'no moments section');
    assert.strictEqual(p.reads('/app/entities/api/journal/entity/p3/observations').length, 0, 'no moments read');
  });

  await test('a connection\'s day opens its recording when the evidence names one, else the day', async () => {
    const serve = journal(copy);
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/entities/api/network') return { resolved: 'p3', neighbors: [], reference_day: '20261101' };
      if (u.pathname === '/app/entities/api/history') {
        return {
          total: 3, peer_id: 'me', evidence: [
            { day: '20261101', kind: 'spoke-with', source: 'speaker', anchor: '20261101/talk/082000_720' },
            { day: '20261031', kind: 'mentioned', source: 'mention', anchor: '20261031/090000_300' },
            { day: '20261030', kind: 'attended-with', source: 'participation', anchor: 'call_073000_240' },
          ],
        };
      }
      return serve(url, opts);
    };
    const p = await boot(env, '/app/entities/#p3', { answers });
    p.byId('journal-tab-connections').click();
    await settle();
    p.byId('journal-detail-connections').querySelector('.entity-conn-with-you-toggle').click();
    await settle();
    const days = p.byId('journal-detail-connections').querySelectorAll('a.entity-conn-evidence-date').map((a) => a.getAttribute('href'));
    assert.deepStrictEqual(days, [
      '/app/memories/20261101?stream=talk#082000_720',
      '/app/memories/20261031?stream=_default#090000_300',
      '/app/memories/20261030',
    ]);
  });

  await test('on a narrow screen the folders open under one button that names the folder in use', async () => {
    const p = makePage(env, '/app/entities/');
    const listeners = [];
    const narrow = { matches: true, addEventListener: (_type, fn) => listeners.push(fn), removeEventListener() {} };
    p.window.matchMedia = () => narrow;
    p.loadScript();
    p.place();
    await p.mount();
    p.startRouter();
    await settle();
    const toggle = p.byId('journal-folder-toggle');
    const filter = p.byId('journal-folder-filter');
    const open = () => toggle.getAttribute('aria-expanded');
    const choose = (folder) => p.byId('journal-folders').querySelectorAll('button').find((b) => b.getAttribute('data-folder') === folder).click();
    assert.strictEqual(open(), 'false');
    assert.ok(filter.previousElementSibling.classList.contains('journal-list-head'), 'after the search');
    const everyone = toggle.textContent;
    toggle.click();
    assert.strictEqual(open(), 'true');
    choose('person');
    await settle();
    assert.strictEqual(open(), 'false', 'choosing closes them');
    assert.strictEqual(p.doc.activeElement, toggle, 'and leaves the button');
    assert.notStrictEqual(toggle.textContent, everyone);
    // The two tidy folders hide the list, and the button stays.
    choose('ids');
    await settle();
    assert.ok(p.byId('journal-list-panel').hidden && !filter.closest('[hidden]'));
    choose('');
    await settle();
    assert.ok(filter.previousElementSibling.classList.contains('journal-list-head'));
    narrow.matches = false;
    listeners.forEach((fn) => fn({ matches: false }));
    assert.ok(filter.nextElementSibling.classList.contains('journal-browse-main'), 'beside the list on a wide one');
  });

  await test('the list\'s sort is in the address: a change is one entry, and back and a reload restore it', async () => {
    const summaryReads = (page) => page.reads('/app/entities/api/journal/summary').map((c) => new URL(c.url, ORIGIN).searchParams.get('sort'));
    const p = await boot(env);
    const sort = p.byId('journal-entity-sort');
    assert.strictEqual(sort.value, '', 'recent by default');
    assert.deepStrictEqual(summaryReads(p), [null], 'the default read asks for no sort');
    const sortWord = (id) => p.window.JournalI18n.render(id);
    assert.strictEqual(p.byId('journal-entity-sort-default').textContent, sortWord('journal.window.entities.list.sort.type'), 'across every type, the list\'s own order is by type');
    p.byId('journal-folders').querySelectorAll('button').find((b) => b.getAttribute('data-folder') === 'person').click();
    await settle();
    assert.strictEqual(p.byId('journal-entity-sort-default').textContent, sortWord('journal.window.entities.list.sort.recent'), 'inside one type, it is the most recent first');
    p.window.history.back();
    await settle();
    const i = p.index();
    sort.value = 'name';
    p.doc.dispatch(sort, { type: 'change' });
    await settle();
    assert.strictEqual(p.index(), i + 1, 'a sort is one entry');
    assert.strictEqual(p.location.search, '?sort=name');
    assert.strictEqual(summaryReads(p).at(-1), 'name', 'the list is read by name');
    assert.strictEqual(p.doc.activeElement, sort, 'focus stays on the sort');
    p.byId('journal-list-pager').querySelectorAll('button')[1].click();
    await settle();
    assert.strictEqual(p.location.search, '?sort=name&page=2', 'paging keeps the sort');
    p.window.history.back();
    p.window.history.back();
    await settle();
    assert.strictEqual(p.location.search, '', 'back to the list\'s own order');
    assert.strictEqual(sort.value, '');
    assert.strictEqual(summaryReads(p).at(-1), null);
    const q = await boot(env, '/app/entities/?sort=name');
    assert.strictEqual(q.byId('journal-entity-sort').value, 'name', 'a reload keeps the sort');
    assert.deepStrictEqual(summaryReads(q), ['name']);
  });

  for (const outcome of ['loaded', 'failed', 'switched', 'cached']) {
    await test(`a late tidy count cannot replace a new sort: ${outcome}`, async () => {
      const p = makePage(env);
      p.loadScript();
      p.place();
      p.holds.push(call => call.url.includes('/tidy-up') || call.url.includes('sort=name'));
      await p.mount();
      p.startRouter();
      await settle();
      const sort = p.byId('journal-entity-sort');
      const cards = p.byId('journal-entity-cards-content');
      const choose = value => {
        sort.value = value;
        p.doc.dispatch(sort, { type: 'change' });
      };
      p.byId('journal-select-btn').click();
      choose('name');
      await settle();
      const all = p.byId('journal-pick-all');
      assert.ok(all.disabled);
      p.doc.dispatch(all, { type: 'change' });
      assert.strictEqual(p.byId('journal-pick-some').hidden, true);
      const request = p.reads('/app/entities/api/journal/summary').at(-1);
      const tidy = p.reads('/app/entities/api/journal/tidy-up')[0];
      const groups = journal(copy)(tidy.url);
      if (outcome === 'failed') {
        request.answer({ error: 'unavailable' }, 400);
        await settle();
      }
      tidy.answer(groups);
      await settle();
      assert.strictEqual(listRows(p).length, 0);
      if (outcome === 'failed') {
        assert.ok(cards.querySelector('.surface-state--error'));
        assert.ok(all.disabled);
        p.byId('journal-pick-done-idle').click();
        assert.ok(p.byId('journal-pick-bar').hidden);
        p.byId('journal-entity-cards-error').querySelector('button').click();
        await settle();
      }
      assert.ok(cards.querySelector('.surface-state--loading'));
      assert.strictEqual(cards.getAttribute('aria-busy'), 'true');
      const folder = key => p.byId('journal-folders').querySelectorAll('button').find(b => b.dataset.folder === key).click();
      if (outcome === 'cached') choose('');
      if (outcome === 'switched') folder('duplicates');
      const data = summary({ total: 2 });
      data.items.reverse();
      p.reads('/app/entities/api/journal/summary').at(-1).answer(data);
      await settle();
      if (outcome === 'switched') {
        assert.strictEqual(p.byId('journal-dups-panel').hidden, false);
        folder('');
        await settle();
        assert.strictEqual(p.byId('journal-list-panel').hidden, false);
        assert.ok(cards.querySelector('.surface-state--loading'));
        p.reads('/app/entities/api/journal/summary').at(-1).answer(data);
        await settle();
      }
      assert.strictEqual(listRows(p).length, outcome === 'cached' ? 50 : 2);
      assert.ok(!cards.hasAttribute('aria-busy'));
      assert.ok(p.byId('journal-entity-cards-error').hidden);
      assert.ok(!all.disabled);
    });
  }

  await test('a failed page turn has no stale rows or next button and retries the requested page', async () => {
    const p = await boot(env);
    p.holds.push(call => call.url.includes('/journal/summary'));
    const pager = p.byId('journal-list-pager');
    pager.querySelectorAll('button')[1].click();
    await settle();
    const read = () => p.reads('/app/entities/api/journal/summary').at(-1);
    const url = read().url;
    read().answer({ error: 'unavailable' }, 400);
    await settle();
    assert.strictEqual(listRows(p).length, 0);
    assert.strictEqual(pager.querySelectorAll('button').length, 0);
    assert.strictEqual(p.byId('journal-card-search-count').style.display, 'none');
    p.byId('journal-entity-cards-error').querySelector('button').click();
    await settle();
    assert.strictEqual(read().url, url);
    read().answer(summary({ offset: 50 }));
    await settle();
    assert.strictEqual(listRows(p).length, 50);
    assert.strictEqual(p.location.search, '?page=2');
  });

  await test('either duplicate opens its own detail and back restores the exact occurrence and selection', async () => {
    const serve = journal(copy);
    const members = Array.from({ length: 52 }, (_, i) => ({
      pair: ['slug', 'target' + i], folders: ['p3', 'p' + (4 + i)],
      names: [i === 50 ? '' : 'Same', 'Same'], facets: [], bases: [],
    }));
    const p = await boot(env, '/app/entities/?folder=duplicates', { answers(url, opts) {
      const reply = serve(url, opts);
      if (String(url).includes('/tidy-up')) {
        const offset = Number(new URL(url, ORIGIN).searchParams.get('offset'));
        reply.duplicates = { count: members.length, members, items: members.slice(offset, offset + 50) };
      }
      return reply;
    } });
    const panel = p.byId('journal-dups-panel');
    const turn = index => panel.querySelectorAll('.journal-tidy-pager button')[index].click();
    p.holds.push(call => call.url.includes('/tidy-up'));
    turn(1);
    await settle();
    const late = p.reads('/app/entities/api/journal/tidy-up').at(-1);
    turn(0);
    late.answer({ duplicates: { count: members.length, members, items: members.slice(50) } });
    await settle();
    assert.strictEqual(panel.querySelectorAll('.journal-dup-row').length, 50);
    p.holds.pop();
    turn(1);
    await settle();
    const boxes = () => panel.querySelectorAll('.journal-dup-row input');
    const names = () => panel.querySelectorAll('[data-dup-person]');
    assert.strictEqual(boxes().length, 2);
    assert.strictEqual(names()[0].textContent, 'slug');
    boxes()[0].checked = true;
    p.doc.dispatch(boxes()[0], { type: 'change' });
    for (const [index, hash] of [[2, '#p3'], [3, '#p55']]) {
      names()[index].focus();
      names()[index].click();
      await settle();
      assert.strictEqual(p.location.hash, hash);
      if (index === 2) p.window.history.back();
      else p.byId('journal-entity-detail-view').querySelector('[data-entities-action="list"]').click();
      await settle();
      assert.strictEqual(p.location.search, '?folder=duplicates');
      assert.deepStrictEqual(boxes().map(box => box.checked), [true, false]);
      assert.ok(p.doc.activeElement === names()[index], 'focus returns to the same name on page two');
    }
    assert.ok(!p.calls.some(call => call.method !== 'GET'));
  });

  const makeIdReply = (list, offset = 0) => ({
    id_shaped: { count: list.length, actionable: true, members: list, items: list.slice(offset, offset + 50).map((id) => ({ id, folder: id, name: id })) },
    duplicates: { count: 0, members: [], items: [] },
    damage: { count: 0, paths: [] },
  });
  const openIdsTidy = async (getList, extraAnswers) => {
    const serve = journal(copy);
    const p = await boot(env, '/app/entities/?folder=ids', { answers(url, opts) {
      if (extraAnswers) {
        const hit = extraAnswers(url, opts);
        if (hit !== undefined) return hit;
      }
      if (String(url).includes('/tidy-up')) {
        return makeIdReply(getList(), Number(new URL(url, ORIGIN).searchParams.get('offset') || 0));
      }
      return serve(url, opts);
    } });
    const panel = p.byId('journal-ids-panel');
    const rowIds = () => panel.querySelectorAll('.journal-row').map((row) => row.dataset.entityId);
    const boxes = () => panel.querySelectorAll('.journal-row input');
    const rangeText = () => panel.querySelector('.journal-tidy-pager .journal-tidy-count')?.textContent || '';
    const countText = () => panel.querySelector('[data-tidy-count="ids"]')?.textContent || '';
    const folderCount = () => p.byId('journal-folders').querySelectorAll('.journal-folder').find((b) => b.dataset.folder === 'ids').querySelector('.journal-folder-count')?.textContent || '';
    const turn = (index) => panel.querySelectorAll('.journal-tidy-pager button')[index].click();
    const openFolder = (key) => p.byId('journal-folders').querySelectorAll('.journal-folder').find((b) => b.dataset.folder === key).click();
    const tidyReads = () => p.reads('/app/entities/api/journal/tidy-up');
    const tickBox = (i, checked = true) => { boxes()[i].checked = checked; p.doc.dispatch(boxes()[i], { type: 'change' }); };
    return { p, panel, rowIds, boxes, rangeText, countText, folderCount, turn, openFolder, tidyReads, tickBox };
  };

  await test('ID-like names reentry, rapid paging, delayed answers, retry, and cross-page ticks stay consistent', async () => {
    const ids = Array.from({ length: 112 }, (_, i) => `code-${String(i).padStart(3, '0')}`);
    const t = await openIdsTidy(() => ids);

    // Page 2 -> leave -> re-enter: reuses page 1 without extra fetch and shows page-1 rows + range.
    t.turn(1);
    await settle();
    assert.strictEqual(t.rowIds()[0], 'code-050');
    assert.ok(t.rangeText().includes('51') && t.rangeText().includes('100'));
    const readsBefore = t.tidyReads().length;
    t.openFolder('');
    await settle();
    t.openFolder('ids');
    await settle();
    assert.strictEqual(t.tidyReads().length, readsBefore);
    assert.strictEqual(t.rowIds()[0], 'code-000');
    assert.ok(t.rangeText().includes('1') && t.rangeText().includes('50'));

    // Held page-2 fetch across leave + reentry: delayed success or failure cannot overwrite page 1.
    for (const fails of [false, true]) {
      t.p.holds.push((call) => call.url.includes('/tidy-up'));
      t.turn(1);
      await settle();
      const delayed = t.tidyReads().at(-1);
      t.openFolder('');
      await settle();
      t.openFolder('ids');
      await settle();
      t.p.holds.length = 0;
      delayed.answer(fails ? { error: 'failed' } : makeIdReply(ids, 50), fails ? 500 : 200);
      await settle();
      assert.strictEqual(t.rowIds()[0], 'code-000');
      assert.ok(!t.panel.querySelector('[data-tidy-state="load-error"]'));
    }

    // Tick on page 1, switch to page 2 (held) -> back to page 1 (cache reuse); delayed page 2 ignored.
    t.tickBox(0);
    assert.ok(t.countText().includes('1') && t.countText().includes('112'));
    for (const fails of [false, true]) {
      t.p.holds.push((call) => call.url.includes('/tidy-up'));
      t.turn(1);
      await settle();
      const delayed = t.tidyReads().at(-1);
      const beforeBack = t.tidyReads().length;
      t.turn(0);
      await settle();
      assert.strictEqual(t.tidyReads().length, beforeBack);
      t.p.holds.length = 0;
      delayed.answer(fails ? { error: 'failed' } : makeIdReply(ids, 50), fails ? 500 : 200);
      await settle();
      assert.strictEqual(t.rowIds()[0], 'code-000');
      assert.strictEqual(t.boxes()[0].checked, true);
    }

    // Rapid page 1 -> page 2 (held) -> page 3 (resolves first) -> delayed page 2 (ok and error) ignored.
    for (const fails of [false, true]) {
      t.p.holds.push((call) => call.url.includes('/tidy-up'));
      t.turn(1);
      await settle();
      const slowP2 = t.tidyReads().at(-1);
      t.turn(1);
      await settle();
      const fastP3 = t.tidyReads().at(-1);
      assert.ok(fastP3.url.includes('offset=100'));
      fastP3.answer(makeIdReply(ids, 100));
      await settle();
      assert.strictEqual(t.rowIds().length, 12);
      assert.strictEqual(t.rowIds()[0], 'code-100');
      t.p.holds.length = 0;
      slowP2.answer(fails ? { error: 'failed' } : makeIdReply(ids, 50), fails ? 500 : 200);
      await settle();
      assert.strictEqual(t.rowIds().length, 12);
      assert.strictEqual(t.rowIds()[0], 'code-100');
      t.turn(0); await settle(); t.turn(0); await settle();
    }

    // Same-page rapid switch: page 2 (slow) -> page 1 -> page 2 (fresh); slow page 2 ignored.
    t.p.holds.push((call) => call.url.includes('/tidy-up'));
    t.turn(1); await settle();
    const firstP2 = t.tidyReads().at(-1);
    t.turn(0); await settle();
    t.turn(1); await settle();
    const secondP2 = t.tidyReads().at(-1);
    firstP2.answer(makeIdReply(ids.map((id) => `stale-${id}`), 50));
    await settle();
    assert.strictEqual(t.rowIds().length, 0);
    t.p.holds.length = 0;
    secondP2.answer(makeIdReply(ids, 50));
    await settle();
    assert.strictEqual(t.rowIds()[0], 'code-050');

    // Cross-page selection survives page turns and failed page-2 retry.
    t.tickBox(1);
    assert.ok(t.countText().includes('2') && t.countText().includes('112'));
    t.turn(0); await settle();
    assert.strictEqual(t.boxes()[0].checked, true);
    t.p.holds.push((call) => call.url.includes('/tidy-up'));
    t.turn(1); await settle();
    t.tidyReads().at(-1).answer({ error: 'failed' }, 500);
    await settle();
    const retry = t.panel.querySelector('[data-tidy-state="load-error"] button');
    assert.ok(retry);
    t.p.holds.length = 0;
    retry.click();
    await settle();
    assert.strictEqual(t.rowIds()[0], 'code-050');
    assert.strictEqual(t.boxes()[1].checked, true);

    // Inactive tab and disposed view ignore delayed page answers.
    t.p.holds.push((call) => call.url.includes('/tidy-up'));
    t.turn(1); await settle();
    const inactiveP3 = t.tidyReads().at(-1);
    t.openFolder(''); await settle();
    const beforeInactive = t.panel.children.slice();
    t.p.holds.length = 0;
    inactiveP3.answer(makeIdReply(ids, 100));
    await settle();
    assert.deepStrictEqual(t.panel.children, beforeInactive);

    t.openFolder('ids'); await settle();
    t.p.holds.push((call) => call.url.includes('/tidy-up'));
    t.turn(1); await settle();
    const disposedP2 = t.tidyReads().at(-1);
    t.p.leave(); await settle();
    const rowsBefore = t.rowIds();
    t.p.holds.length = 0;
    disposedP2.answer(makeIdReply(ids, 50));
    await settle();
    assert.deepStrictEqual(t.rowIds(), rowsBefore);
  });

  await test('overlapping loadTidyGroups({force:true}) keeps newer rows, counts and ticks, and recovers failed refresh on page 2', async () => {
    const oldIds = Array.from({ length: 55 }, (_, i) => `old-${String(i).padStart(2, '0')}`);
    const newIds = Array.from({ length: 52 }, (_, i) => `new-${String(i).padStart(2, '0')}`);
    let current = oldIds;
    const t = await openIdsTidy(() => current, (url) => {
      if (String(url).endsWith('/journal/block')) {
        current = newIds;
        return { hidden: ['old-00'], already_hidden: [], missing: [], unreadable: [] };
      }
    });

    // Older groups read held while bulk hide triggers forced refresh; newer completes first, older arrives last (ok & error).
    for (const olderFails of [false, true]) {
      current = oldIds;
      t.p.holds.push((call) => call.url.includes('/tidy-up'));
      t.turn(1); await settle();
      t.tidyReads().at(-1).answer({ error: 'err' }, 500);
      await settle();
      t.panel.querySelector('[data-tidy-state="load-error"] button').click();
      await settle();
      const olderRead = t.tidyReads().filter((c) => !c.settled && c.url.includes('offset=0')).at(-1);
      t.turn(0); await settle();
      t.tickBox(0);
      t.panel.querySelector('[data-action="tidy-hide"]').click();
      await settle();
      const newerRead = t.tidyReads().filter((c) => !c.settled && c !== olderRead && c.url.includes('offset=0')).at(-1);
      assert.ok(newerRead);
      newerRead.answer(makeIdReply(newIds, 0));
      await settle();
      assert.strictEqual(t.rowIds()[0], 'new-00');
      assert.strictEqual(t.folderCount(), '52');
      t.tickBox(1);
      t.p.holds.length = 0;
      olderRead.answer(olderFails ? { error: 'stale' } : makeIdReply(oldIds, 0), olderFails ? 500 : 200);
      await settle();
      assert.strictEqual(t.rowIds()[0], 'new-00');
      assert.strictEqual(t.folderCount(), '52');
      assert.strictEqual(t.boxes()[1].checked, true);
      assert.ok(!t.panel.querySelector('[data-tidy-state="load-error"]'));
      t.p.byId('journal-tidy-toast').querySelector('.journal-tidy-toast-close')?.click();
      await settle();
    }

    // On page 2: refresh #1 holds page-2 fetch while superseding refresh #2 fails at offset 0 -> shows Try again, ignores stale page 2, recovers on retry.
    current = newIds;
    t.p.holds.push((call) => call.url.includes('/tidy-up'));
    t.turn(1); await settle();
    t.tidyReads().at(-1).answer({ error: 'e' }, 500);
    await settle();
    t.panel.querySelector('[data-tidy-state="load-error"] button').click();
    await settle();
    t.tidyReads().filter((c) => !c.settled && c.url.includes('offset=0')).at(-1).answer(makeIdReply(oldIds, 0));
    await settle();
    const r1p2 = t.tidyReads().filter((c) => !c.settled && c.url.includes('offset=50')).at(-1);
    assert.ok(r1p2);
    t.p.link(false); await settle();
    t.p.link(true); await settle();
    t.tidyReads().filter((c) => !c.settled && c.url.includes('offset=0')).at(-1).answer({ error: 'down' }, 500);
    await settle();
    const retry = t.panel.querySelector('[data-tidy-state="load-error"] button');
    assert.ok(retry);
    r1p2.answer(makeIdReply(oldIds, 50));
    await settle();
    assert.ok(t.panel.querySelector('[data-tidy-state="load-error"]'));
    t.p.holds.length = 0;
    retry.click();
    await settle();
    assert.strictEqual(t.rowIds()[0], 'new-50');
  });

  await test('entity page shows live facet clues pill, inline context edit, add-to-facet, and kept-out add-back', async () => {
    const serve = journal(copy);
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/settings/api/facets') {
        return {
          facets: [
            { name: 'work', title: 'Work', color: '#2f6fdd' },
            { name: 'home', title: 'Home', color: '#3a7a42' },
            { name: 'club', title: 'Club', color: '#9a5a20' },
          ],
        };
      }
      if (u.pathname === '/app/entities/api/journal/entity/p3') {
        const body = detail('p3');
        body.entity.clue_facet = 'work';
        body.entity.active_facet_count = 3;
        body.entity.facets = [
          { name: 'work', title: 'Work', color: '#2f6fdd', description: 'lead designer', observation_count: 3, detached: false },
          { name: 'home', title: 'Home', color: '#3a7a42', observation_count: 2, detached: true },
        ];
        return body;
      }
      if (opts?.method === 'PUT' || opts?.method === 'POST' || opts?.method === 'DELETE') {
        return { success: true };
      }
      return serve(url, opts);
    };
    const p = await boot(env, '/app/entities/#p3', { answers });
    const facetsBox = p.byId('journal-detail-facets');
    const pill = facetsBox.querySelector('.facet-rel-clue-pill');
    assert.ok(pill, 'clue pill renders on the active clue facet');
    const cluesLink = facetsBox.querySelector('.facet-rel-clues-link');
    assert.strictEqual(cluesLink.getAttribute('href'), '/app/settings/facets/work#clues', 'links directly to that facet clues tab');

    // Inline context edit sends PUT /description
    facetsBox.querySelector('[data-facet-action="context"]').click();
    const editArea = facetsBox.querySelector('.facet-rel-inline-edit textarea');
    assert.ok(editArea, 'inline context editor opens');
    editArea.value = 'principal designer';
    facetsBox.querySelector('.facet-rel-inline-edit .btn-primary').click();
    await settle();
    assert.ok(
      p.writes().some((w) => w.method === 'PUT' && w.url === '/app/entities/api/work/entity/p3/description' && w.body?.description === 'principal designer'),
      'inline context edit updates the facet description'
    );

    // + add to a facet attaches to unattached active facet (club)
    facetsBox.querySelector('[data-facet-action="add-toggle"]').click();
    const addSubmit = facetsBox.querySelector('[data-facet-action="add-submit"]');
    addSubmit.click();
    await settle();
    assert.ok(
      p.writes().some((w) => w.method === 'POST' && w.url === '/app/entities/api/club' && w.body?.name === 'Person p3'),
      'add to a facet posts to the selected unattached facet'
    );

    // kept out strip offers add back for detached facet (home)
    const keptOutChip = facetsBox.querySelector('.facet-kept-out-chip');
    assert.strictEqual(keptOutChip.getAttribute('data-facet-name'), 'home', 'detached facet appears in kept out strip');
    keptOutChip.querySelector('[data-facet-action="add-back"]').click();
    await settle();
    assert.ok(
      p.writes().some((w) => w.method === 'POST' && w.url === '/app/entities/api/home' && w.body?.name === 'Person p3'),
      'add back posts to re-attach the detached facet'
    );
  });

  await test('entity page supports adding, filtering, editing, moving, hiding, and restoring notes', async () => {
    const serve = journal(copy);
    let movedToHome = false;
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/settings/api/facets') {
        return {
          facets: [
            { name: 'work', title: 'Work', color: '#2f6fdd' },
            { name: 'home', title: 'Home', color: '#3a7a42' },
          ],
        };
      }
      if (u.pathname === '/app/entities/api/journal/entity/p3') {
        const body = detail('p3');
        body.entity.clue_facet = movedToHome ? 'home' : 'work';
        body.entity.active_facet_count = 2;
        body.entity.facets = [
          { name: 'work', title: 'Work', color: '#2f6fdd', observation_count: 1, detached: false },
          { name: 'home', title: 'Home', color: '#3a7a42', observation_count: 1, detached: false },
        ];
        return body;
      }
      if (u.pathname === '/app/entities/api/journal/entity/p3/observations') {
        return {
          total: 2,
          offset: 0,
          limit: 50,
          has_more: false,
          items: [
            { id: 10, facet: 'work', facet_title: 'Work', facet_color: '#2f6fdd', content: 'runs sprint planning', source_day: '20261101', edited: true },
            { id: 11, facet: 'home', facet_title: 'Home', facet_color: '#3a7a42', content: 'loves baking sourdough', source_day: '20261102', edited: false },
          ],
          hidden_count: 1,
          hidden_items: [
            { id: 12, facet: 'work', facet_title: 'Work', content: 'stale old note', source_day: '20261015' },
          ],
        };
      }
      if (opts?.method === 'POST' && u.pathname.endsWith('/move')) {
        movedToHome = true;
        return { success: true, new_id: 20, moved_from: 'work', moved_to: 'home', attached_to_destination: false };
      }
      if (opts?.method === 'PATCH' || opts?.method === 'POST') {
        return { success: true };
      }
      return serve(url, opts);
    };
    const p = await boot(env, '/app/entities/#p3', { answers });

    // Facet filter pills appear for 2+ facets
    const filterPills = p.byId('journal-notes-filters').querySelectorAll('.notes-filter-pill');
    assert.strictEqual(filterPills.length, 3, 'all + 2 facet filter pills');
    filterPills[1].click();
    assert.strictEqual(p.byId('journal-detail-moments').querySelectorAll('.observation-item').length, 1, 'filtering narrows notes to chosen facet');
    filterPills[0].click();

    // + add note calls /observe
    p.byId('journal-add-note-btn').click();
    const composer = p.byId('journal-notes-composer');
    composer.querySelector('textarea').value = 'met at quarterly review';
    composer.querySelector('.btn-primary').click();
    await settle();
    assert.ok(
      p.writes().some((w) => w.method === 'POST' && w.url === '/app/entities/api/work/observe' && w.body?.content === 'met at quarterly review' && w.body.entity_id === 'p3'),
      'add note posts to facet observe route, for the person whose page it is'
    );

    // Edit note sends PATCH
    const firstItem = p.byId('journal-detail-moments').querySelector('.observation-item');
    assert.ok(firstItem.querySelector('.note-edited-tag'), 'edited flag renders edited marker');
    firstItem.querySelector('.note-menu-btn').click();
    firstItem.querySelector('[data-note-action="edit"]').click();
    firstItem.querySelector('textarea').value = 'leads weekly design review';
    firstItem.querySelector('.btn-primary').click();
    await settle();
    assert.ok(
      p.writes().some((w) => w.method === 'PATCH' && w.url === '/app/entities/api/work/entity/p3/observations/10' && w.body?.content === 'leads weekly design review'),
      'edit sends PATCH to observation route'
    );

    // Move note sends POST /move and refreshes clue pill
    const refreshedFirst = p.byId('journal-detail-moments').querySelector('.observation-item');
    refreshedFirst.querySelector('.note-menu-btn').click();
    refreshedFirst.querySelector('[data-note-action="move"]').click();
    refreshedFirst.querySelector('.note-move-panel .btn-primary').click();
    await settle();
    assert.ok(
      p.writes().some((w) => w.method === 'POST' && w.url === '/app/entities/api/work/entity/p3/observations/10/move' && w.body?.to_facet === 'home'),
      'move sends POST to observation move route'
    );
    assert.strictEqual(
      p.byId('journal-detail-facets').querySelector('.facet-rel-clues-link').getAttribute('href'),
      '/app/settings/facets/home#clues',
      'reloading after note move updates live clue facet pill'
    );

    // Hide note sends POST /hide and hidden disclosure restores via POST /unhide
    const afterMoveFirst = p.byId('journal-detail-moments').querySelector('.observation-item');
    afterMoveFirst.querySelector('.note-menu-btn').click();
    afterMoveFirst.querySelector('[data-note-action="hide"]').click();
    await settle();
    assert.ok(
      p.writes().some((w) => w.method === 'POST' && w.url === '/app/entities/api/work/entity/p3/observations/10/hide'),
      'hide sends POST to observation hide route'
    );

    const restoreBtn = p.byId('journal-hidden-notes').querySelector('[data-note-action="restore"]');
    assert.ok(restoreBtn, 'hidden note appears in hidden notes disclosure');
    restoreBtn.click();
    await settle();
    assert.ok(
      p.writes().some((w) => w.method === 'POST' && w.url === '/app/entities/api/work/entity/p3/observations/12/unhide'),
      'restore sends POST to observation unhide route'
    );
  });

  await test('entity page shows side-by-side hide vs delete cards and omits delete for principal', async () => {
    const serve = journal(copy);
    const open = (overrides) => boot(env, '/app/entities/#p3', {
      answers: (url, opts) => {
        if (new URL(url, ORIGIN).pathname === '/app/entities/api/journal/entity/p3') {
          const body = detail('p3');
          Object.assign(body.entity, overrides);
          return body;
        }
        return serve(url, opts);
      },
    });
    const normal = await open({ is_principal: false, blocked: false });
    normal.byId('journal-tab-manage').click();
    await settle();
    assert.ok(normal.visible('journal-lifecycle-hide-card'), 'hide card is shown');
    assert.ok(normal.visible('journal-lifecycle-delete-card'), 'delete card is shown beside hide for non-principal');
    normal.byId('journal-detail-delete-btn').click();
    await settle();
    assert.strictEqual(normal.byId('entityDeleteModalHideInstead').hidden, false, 'delete modal offers hide instead for active non-principal entity');

    const principal = await open({ is_principal: true, blocked: false });
    principal.byId('journal-tab-manage').click();
    await settle();
    assert.ok(!principal.visible('journal-lifecycle-section'), 'principal omits lifecycle hide/delete section');
    assert.ok(!principal.visible('journal-lifecycle-hide-card'), 'principal omits hide card');
    assert.ok(!principal.visible('journal-lifecycle-delete-card'), 'principal omits delete card');
    assert.strictEqual(principal.byId('journal-detail-block-btn').disabled, true, 'principal cannot be hidden');
  });

  await test('entity page uses server facet_counts, pages per facet, and recovers to all when active facet empties', async () => {
    const serve = journal(copy);
    let homeCount = 55;
    const makeRow = (facet, id) => ({
      id,
      facet,
      facet_title: facet === 'work' ? 'Work' : 'Home',
      facet_color: facet === 'work' ? '#2f6fdd' : '#3a7a42',
      content: `${facet} note ${id}`,
      source_day: '20261101',
      edited: false,
    });
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/entities/api/journal/entity/p3') {
        const body = detail('p3');
        body.entity.facets = [
          { name: 'work', title: 'Work', color: '#2f6fdd', observation_count: 50, detached: false },
          { name: 'home', title: 'Home', color: '#3a7a42', observation_count: homeCount, detached: false },
        ];
        return body;
      }
      if (u.pathname === '/app/entities/api/journal/entity/p3/observations') {
        const offset = Number(u.searchParams.get('offset') || 0);
        const facet = u.searchParams.get('facet');
        const facetCounts = homeCount > 0
          ? [
              { facet: 'home', title: 'Home', color: '#3a7a42', count: homeCount },
              { facet: 'work', title: 'Work', color: '#2f6fdd', count: 50 },
            ]
          : [{ facet: 'work', title: 'Work', color: '#2f6fdd', count: 50 }];
        const allCount = 50 + homeCount;
        if (!facet) {
          // Page 0 of `all` contains ONLY work rows (0 home rows) to prove pills read server facet_counts,
          // and work#1 is folded with home#1 so switching to home tests non-collision of (facet, id).
          const items = Array.from({ length: Math.min(50, allCount - offset) }, (_, i) => {
            const row = makeRow('work', offset + i + 1);
            if (offset === 0 && i === 0 && homeCount > 0) {
              row.copies = [{ ...row }, { ...makeRow('home', 1), source_day: '20261010' }];
            }
            return row;
          });
          return { total: allCount, all_count: allCount, facet_counts: facetCounts, offset, limit: 50, has_more: offset + items.length < allCount, items };
        }
        if (facet === 'home') {
          const items = Array.from({ length: Math.max(0, Math.min(50, homeCount - offset)) }, (_, i) => makeRow('home', offset + i + 1));
          return { total: homeCount, all_count: allCount, facet_counts: facetCounts, offset, limit: 50, has_more: offset + items.length < homeCount, items };
        }
        return { total: 0, all_count: allCount, facet_counts: facetCounts, offset, limit: 50, has_more: false, items: [] };
      }
      if (opts?.method === 'POST' && u.pathname.endsWith('/hide')) {
        homeCount = 0;
        return { success: true, hidden: true };
      }
      return serve(url, opts);
    };

    const p = await boot(env, '/app/entities/#p3', { answers });
    const pills = () => p.byId('journal-notes-filters').querySelectorAll('.notes-filter-pill');
    assert.strictEqual(pills().length, 3, 'all + Home + Work pills from server facet_counts even though page 0 had 0 Home rows');
    assert.ok(pills()[0].textContent.includes('105'), 'all pill uses server all_count');
    assert.ok(pills()[1].textContent.includes('Home (55)'), 'Home pill uses server count');
    assert.ok(pills()[2].textContent.includes('Work (50)'), 'Work pill uses server count');

    // Focus pill and click Home -> fetches ?facet=home&offset=0, keeps pill bar mounted, shows show-more
    pills()[1].focus();
    pills()[1].click();
    await settle();
    const homeReq0 = p.reads('/app/entities/api/journal/entity/p3/observations').at(-1);
    const homeParams0 = new URL(homeReq0.url, ORIGIN).searchParams;
    assert.strictEqual(homeParams0.get('facet'), 'home', 'clicking Home requests facet=home');
    assert.strictEqual(homeParams0.get('offset'), '0', 'starts at offset=0');
    assert.strictEqual(p.byId('journal-detail-moments').querySelectorAll('.observation-item').length, 50, 'renders first 50 home rows');
    assert.strictEqual(p.doc.activeElement, pills()[1], 'pill focus stays on Home after switch');

    // Clicking "show more" while filtered to Home pages offset=50 with facet=home
    const showMore = p.byId('journal-detail-moments').querySelector('.entity-observation-show-all');
    assert.ok(showMore, 'show more stays visible when filtered to a single facet');
    showMore.click();
    await settle();
    const homeReq1 = p.reads('/app/entities/api/journal/entity/p3/observations').at(-1);
    const homeParams1 = new URL(homeReq1.url, ORIGIN).searchParams;
    assert.strictEqual(homeParams1.get('facet'), 'home', 'show more keeps facet=home');
    assert.strictEqual(homeParams1.get('offset'), '50', 'show more requests offset=50');
    assert.strictEqual(p.byId('journal-detail-moments').querySelectorAll('.observation-item').length, 55, 'appends remaining 5 home rows');

    // Hiding while filtered to Home empties Home (homeCount -> 0); reload must detect Home vanished and re-fetch `all` page 0
    const firstHome = p.byId('journal-detail-moments').querySelector('.observation-item');
    firstHome.querySelector('.note-menu-btn').click();
    firstHome.querySelector('[data-note-action="hide"]').click();
    await settle();
    const lastObsReq = p.reads('/app/entities/api/journal/entity/p3/observations').at(-1);
    assert.strictEqual(new URL(lastObsReq.url, ORIGIN).searchParams.get('facet'), null, 'auto-recovers by re-fetching all without facet=');
    assert.strictEqual(p.byId('journal-detail-moments').querySelectorAll('.observation-item').length, 50, 'all notes render instead of an empty state');
    assert.ok(!p.visible('journal-notes-filters'), 'filter bar hides once fewer than 2 facets have live notes');

    // Switch back to all explicitly when 2+ facets exist
    homeCount = 5;
    const p2 = await boot(env, '/app/entities/#p3', { answers });
    const p2Pills = () => p2.byId('journal-notes-filters').querySelectorAll('.notes-filter-pill');
    p2Pills()[1].click();
    await settle();
    p2Pills()[0].click();
    await settle();
    const backToAll = p2.reads('/app/entities/api/journal/entity/p3/observations').at(-1);
    assert.strictEqual(new URL(backToAll.url, ORIGIN).searchParams.get('facet'), null, 'clicking all omits facet=');
    assert.strictEqual(new URL(backToAll.url, ORIGIN).searchParams.get('offset'), '0');
  });

  await test('rapid facet-pill switch and switch during show-more discard stale out-of-order responses', async () => {
    const serve = journal(copy);
    const facetCounts = [
      { facet: 'work', title: 'Work', color: '#2f6fdd', count: 55 },
      { facet: 'home', title: 'Home', color: '#3a7a42', count: 10 },
    ];
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/entities/api/journal/entity/p3/observations') {
        const offset = Number(u.searchParams.get('offset') || 0);
        const facet = u.searchParams.get('facet');
        if (!facet && offset === 0) {
          return {
            total: 65, all_count: 65, facet_counts: facetCounts, offset: 0, limit: 50, has_more: true,
            items: Array.from({ length: 50 }, (_, i) => ({ id: i + 1, facet: 'work', facet_title: 'Work', facet_color: '#2f6fdd', content: `all ${i + 1}`, source_day: '20261101' })),
          };
        }
        return undefined;
      }
      return serve(url, opts);
    };
    const p = await boot(env, '/app/entities/#p3', { answers });
    p.holds.push((call) => call.url.startsWith('/app/entities/api/journal/entity/p3/observations'));

    // Start show-more for `all`, then immediately click Work, then Home before any resolves
    p.byId('journal-detail-moments').querySelector('.entity-observation-show-all').click();
    const pills = p.byId('journal-notes-filters').querySelectorAll('.notes-filter-pill');
    pills[1].click(); // Work
    pills[2].click(); // Home
    await settle();

    const pending = p.reads('/app/entities/api/journal/entity/p3/observations').filter((c) => !c.settled);
    assert.strictEqual(pending.length, 3, 'all 3 requests fired (not blocked by a loading guard)');
    const [showMoreCall, workCall, homeCall] = pending;
    assert.strictEqual(new URL(showMoreCall.url, ORIGIN).searchParams.get('offset'), '50');
    assert.strictEqual(new URL(workCall.url, ORIGIN).searchParams.get('facet'), 'work');
    assert.strictEqual(new URL(homeCall.url, ORIGIN).searchParams.get('facet'), 'home');

    // Resolve newest (Home) first, then stale Work and stale all-page-2 afterward
    homeCall.answer({
      total: 1, all_count: 65, facet_counts: facetCounts, offset: 0, limit: 50, has_more: false,
      items: [{ id: 99, facet: 'home', facet_title: 'Home', facet_color: '#3a7a42', content: 'home final winner', source_day: '20261105' }],
    });
    await settle();
    workCall.answer({
      total: 1, all_count: 65, facet_counts: facetCounts, offset: 0, limit: 50, has_more: false,
      items: [{ id: 88, facet: 'work', facet_title: 'Work', facet_color: '#2f6fdd', content: 'stale work', source_day: '20261104' }],
    });
    showMoreCall.answer({
      total: 65, all_count: 65, facet_counts: facetCounts, offset: 50, limit: 50, has_more: false,
      items: [{ id: 77, facet: 'work', facet_title: 'Work', facet_color: '#2f6fdd', content: 'stale page 2', source_day: '20261103' }],
    });
    await settle();

    const rendered = p.byId('journal-detail-moments').querySelectorAll('.observation-item');
    assert.strictEqual(rendered.length, 1, 'stale Work and stale show-more responses were discarded');
    assert.strictEqual(rendered[0].querySelector('.observation-content').textContent, 'home final winner');
  });

  await test('folded multi-facet notes render same-day, different-day, and mixed provenance and handle curation + partial failures', async () => {
    const serve = journal(copy);
    const facetCounts = [
      { facet: 'work', title: 'Work', color: '#2f6fdd', count: 4 },
      { facet: 'home', title: 'Home', color: '#3a7a42', count: 3 },
      { facet: 'club', title: 'Club', color: '#9a5a20', count: 1 },
    ];
    const observationsPayload = () => ({
      total: 4,
      all_count: 4,
      facet_counts: facetCounts,
      offset: 0,
      limit: 50,
      has_more: false,
      items: [
        // 0: same-day 2-facet folded
        {
          id: 1, facet: 'work', facet_title: 'Work', facet_color: '#2f6fdd',
          content: 'Moving to Portland in March.', source_day: '20261116', edited: false,
          copies: [
            { id: 1, facet: 'work', facet_title: 'Work', facet_color: '#2f6fdd', source_day: '20261116', edited: false },
            { id: 2, facet: 'home', facet_title: 'Home', facet_color: '#3a7a42', source_day: '20261116', edited: false },
          ],
        },
        // 1: different-day 3-facet folded
        {
          id: 3, facet: 'work', facet_title: 'Work', facet_color: '#2f6fdd',
          content: 'Allergic to shellfish.', source_day: '20261012', edited: true,
          copies: [
            { id: 3, facet: 'work', facet_title: 'Work', facet_color: '#2f6fdd', source_day: '20261012', edited: false },
            { id: 4, facet: 'home', facet_title: 'Home', facet_color: '#3a7a42', source_day: '20260604', edited: true },
            { id: 5, facet: 'club', facet_title: 'Club', facet_color: '#9a5a20', source_day: '20260501', edited: false },
          ],
        },
        // 2: mixed dated + undated folded
        {
          id: 6, facet: 'work', facet_title: 'Work', facet_color: '#2f6fdd',
          content: 'Speaks fluent Japanese.', source_day: '20260901', edited: false,
          copies: [
            { id: 6, facet: 'work', facet_title: 'Work', facet_color: '#2f6fdd', source_day: '20260901', edited: false },
            { id: 7, facet: 'home', facet_title: 'Home', facet_color: '#3a7a42', source_day: null, edited: false },
          ],
        },
        // 3: ordinary single-facet row
        {
          id: 8, facet: 'work', facet_title: 'Work', facet_color: '#2f6fdd',
          content: 'Leads design reviews.', source_day: '20260801', edited: false,
        },
      ],
    });

    const failUrls = new Set();
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/settings/api/facets') {
        return { facets: facetCounts.map((f) => ({ name: f.facet, title: f.title, color: f.color })) };
      }
      if (u.pathname === '/app/entities/api/journal/entity/p3') {
        const body = detail('p3');
        body.entity.facets = facetCounts.map((f) => ({ name: f.facet, title: f.title, color: f.color, observation_count: f.count, detached: false }));
        return body;
      }
      if (u.pathname === '/app/entities/api/journal/entity/p3/observations') {
        const all = observationsPayload();
        const facet = u.searchParams.get('facet');
        if (facet) all.items = all.items.flatMap(({ copies, ...row }) => copies?.map((one) => ({ ...row, ...one })) || row).filter((one) => one.facet === facet);
        return all;
      }
      if (opts?.method === 'PATCH' || opts?.method === 'POST') {
        if (failUrls.has(`${opts.method} ${u.pathname}`)) return undefined;
        return { success: true };
      }
      return serve(url, opts);
    };

    const p = await boot(env, '/app/entities/#p3', { answers });
    p.holds.push((call) => failUrls.has(`${call.method} ${call.url}`));
    const items = () => p.byId('journal-detail-moments').querySelectorAll('.observation-item');
    assert.strictEqual(items().length, 4);

    // Provenance checks: same-day, different-day, mixed dated+undated, single-facet
    const sameMeta = items()[0].querySelector('.observation-meta');
    assert.strictEqual(sameMeta.querySelectorAll('.observation-facet').length, 2, 'same-day shows both facet badges');
    assert.strictEqual(sameMeta.querySelectorAll('a').length, 1, 'same-day shows 1 shared day link');
    assert.strictEqual(sameMeta.childNodes.at(-1), sameMeta.querySelector('a'), 'same-day meta ends at day link');

    const diffMeta = items()[1].querySelector('.observation-meta');
    const diffPairs = diffMeta.querySelectorAll('.observation-facet-provenance');
    assert.strictEqual(diffPairs.length, 3, 'different-day wraps each copy in provenance pair');
    assert.deepStrictEqual(
      diffMeta.querySelectorAll('a').map((a) => a.getAttribute('href')),
      ['/app/memories/20261012', '/app/memories/20260604', '/app/memories/20260501']
    );

    const mixedMeta = items()[2].querySelector('.observation-meta');
    const mixedPairs = mixedMeta.querySelectorAll('.observation-facet-provenance');
    assert.strictEqual(mixedPairs.length, 2, 'mixed dated+undated uses per-copy provenance pairs');
    assert.strictEqual(mixedPairs[0].querySelectorAll('a').length, 1, 'dated copy gets day link');
    assert.strictEqual(mixedPairs[1].querySelectorAll('a').length, 0, 'undated copy gets no day link');
    assert.ok(!mixedPairs[1].textContent.includes('·'), 'undated copy has no trailing separator');

    const singleMeta = items()[3].querySelector('.observation-meta');
    assert.strictEqual(singleMeta.childNodes.at(-1), singleMeta.querySelector('a'), 'single-facet row keeps trailing day link');

    // Folded rows offer [data-note-action="keep"] (no move); single-facet row keeps [data-note-action="move"]
    assert.ok(items()[0].querySelector('[data-note-action="keep"]'), 'folded row exposes keep');
    assert.strictEqual(items()[0].querySelector('[data-note-action="move"]'), null, 'folded row omits move');
    assert.ok(items()[3].querySelector('[data-note-action="move"]'), 'single-facet row keeps move');
    assert.strictEqual(items()[3].querySelector('[data-note-action="keep"]'), null, 'single-facet row omits keep');

    // Edit on folded row names live facets in helper and PATCHes both copies sequentially
    items()[0].querySelector('.note-menu-btn').click();
    items()[0].querySelector('[data-note-action="edit"]').click();
    const helperText = items()[0].querySelector('.note-edit-helper').textContent;
    assert.ok(helperText.includes('Work') && helperText.includes('Home'), 'multi-facet edit helper names both live facets');
    items()[0].querySelector('textarea').value = 'Moving to Portland in April.';
    items()[0].querySelector('.btn-primary').click();
    await settle();
    const patchUrls = p.writes().filter((w) => w.method === 'PATCH').map((w) => w.url);
    assert.deepStrictEqual(patchUrls, [
      '/app/entities/api/work/entity/p3/observations/1',
      '/app/entities/api/home/entity/p3/observations/2',
    ]);

    // Keep in one facet on 3-copy folded row hides ONLY the non-kept facets (0 calls on kept facet) and undo restores them
    const beforeKeepWrites = p.writes().length;
    items()[1].querySelector('.note-menu-btn').click();
    items()[1].querySelector('[data-note-action="keep"]').click();
    const keepEffect = items()[1].querySelector('.note-move-panel .note-edit-helper').textContent;
    assert.ok(keepEffect.includes('Work') && keepEffect.includes('Home') && keepEffect.includes('Club'));
    items()[1].querySelector('.note-move-panel .btn-primary').click();
    await settle();
    const keepHides = p.writes().slice(beforeKeepWrites).map((w) => `${w.method} ${w.url}`);
    assert.deepStrictEqual(keepHides, [
      'POST /app/entities/api/home/entity/p3/observations/4/hide',
      'POST /app/entities/api/club/entity/p3/observations/5/hide',
    ], 'keep hides only non-kept facets, never the kept facet');
    const keepToast = p.notices.at(-1);
    assert.ok(keepToast.title.includes('Work') && keepToast.title.includes('Home') && keepToast.title.includes('Club'));
    const beforeKeepUndo = p.writes().length;
    await keepToast.buttons[0].onClick();
    await settle();
    const keepUndos = p.writes().slice(beforeKeepUndo).map((w) => `${w.method} ${w.url}`);
    assert.deepStrictEqual(keepUndos, [
      'POST /app/entities/api/home/entity/p3/observations/4/unhide',
      'POST /app/entities/api/club/entity/p3/observations/5/unhide',
    ], 'keep undo restores only the hidden copies, zero calls on kept facet');

    // Hide on folded row hides all copies + toast names live facets + undo restores all copies
    const beforeHide = p.writes().length;
    items()[0].querySelector('.note-menu-btn').click();
    items()[0].querySelector('[data-note-action="hide"]').click();
    await settle();
    assert.deepStrictEqual(
      p.writes().slice(beforeHide).map((w) => `${w.method} ${w.url}`),
      [
        'POST /app/entities/api/work/entity/p3/observations/1/hide',
        'POST /app/entities/api/home/entity/p3/observations/2/hide',
      ]
    );
    const hideToast = p.notices.at(-1);
    assert.ok(hideToast.title.includes('Work') && hideToast.title.includes('Home'));
    const beforeHideUndo = p.writes().length;
    await hideToast.buttons[0].onClick();
    await settle();
    assert.deepStrictEqual(
      p.writes().slice(beforeHideUndo).map((w) => `${w.method} ${w.url}`),
      [
        'POST /app/entities/api/work/entity/p3/observations/1/unhide',
        'POST /app/entities/api/home/entity/p3/observations/2/unhide',
      ]
    );

    // Partial failure on copy 2 of edit -> reloads entity to disk truth AND emits persistent error notification
    failUrls.add('PATCH /app/entities/api/home/entity/p3/observations/2');
    const readsBeforePartialEdit = p.reads('/app/entities/api/journal/entity/p3').length;
    const noticesBeforePartialEdit = p.notices.length;
    items()[0].querySelector('.note-menu-btn').click();
    items()[0].querySelector('[data-note-action="edit"]').click();
    items()[0].querySelector('textarea').value = 'Partial edit text';
    items()[0].querySelector('.btn-primary').click();
    await settle();
    const failedPatch = p.calls.find((c) => !c.settled && c.method === 'PATCH' && c.url.endsWith('/observations/2'));
    failedPatch.answer({ error: 'no', reason_code: 'missing_required_field' }, 400);
    await settle();
    assert.ok(p.reads('/app/entities/api/journal/entity/p3').length > readsBeforePartialEdit, 'partial edit failure reloads entity');
    assert.strictEqual(p.notices.length, noticesBeforePartialEdit + 1, 'partial edit failure emits persistent error toast');
    assert.strictEqual(p.notices.at(-1).icon, 'triangle-alert');
    failUrls.clear();

    // Partial failure on copy 2 of 3-copy keep -> reloads entity AND emits persistent error notification
    failUrls.add('POST /app/entities/api/club/entity/p3/observations/5/hide');
    const readsBeforePartialKeep = p.reads('/app/entities/api/journal/entity/p3').length;
    const noticesBeforePartialKeep = p.notices.length;
    items()[1].querySelector('.note-menu-btn').click();
    items()[1].querySelector('[data-note-action="keep"]').click();
    items()[1].querySelector('.note-move-panel .btn-primary').click();
    await settle();
    p.calls.find((c) => !c.settled && c.url.endsWith('/observations/5/hide')).answer({ error: 'no', reason_code: 'missing_required_field' }, 400);
    await settle();
    assert.ok(p.reads('/app/entities/api/journal/entity/p3').length > readsBeforePartialKeep, 'partial keep failure reloads entity');
    assert.strictEqual(p.notices.length, noticesBeforePartialKeep + 1, 'partial keep failure emits error toast');
    failUrls.clear();

    // Partial failure on copy 2 of hide -> reloads entity AND emits persistent error notification
    failUrls.add('POST /app/entities/api/home/entity/p3/observations/2/hide');
    const readsBeforePartialHide = p.reads('/app/entities/api/journal/entity/p3').length;
    const noticesBeforePartialHide = p.notices.length;
    items()[0].querySelector('.note-menu-btn').click();
    items()[0].querySelector('[data-note-action="hide"]').click();
    await settle();
    p.calls.find((c) => !c.settled && c.url.endsWith('/observations/2/hide')).answer({ error: 'no', reason_code: 'missing_required_field' }, 400);
    await settle();
    assert.ok(p.reads('/app/entities/api/journal/entity/p3').length > readsBeforePartialHide, 'partial hide failure reloads entity');
    assert.strictEqual(p.notices.length, noticesBeforePartialHide + 1, 'partial hide failure emits error toast');
    failUrls.clear();

    // Partial failure on copy 2 of multi-copy undo -> still reloads entity AND emits restore error toast
    failUrls.add('POST /app/entities/api/home/entity/p3/observations/2/unhide');
    const readsBeforePartialUndo = p.reads('/app/entities/api/journal/entity/p3').length;
    const noticesBeforePartialUndo = p.notices.length;
    const undoPromise = hideToast.buttons[0].onClick();
    await settle();
    p.calls.find((c) => !c.settled && c.url.endsWith('/observations/2/unhide')).answer({ error: 'no', reason_code: 'missing_required_field' }, 400);
    await undoPromise;
    await settle();
    assert.ok(p.reads('/app/entities/api/journal/entity/p3').length > readsBeforePartialUndo, 'partial undo failure reloads entity');
    assert.strictEqual(p.notices.length, noticesBeforePartialUndo + 1, 'partial undo failure emits restore error toast');
    failUrls.clear();
  });

  await test('deep-linking an entity opens moments first, skips summary and tidy-up, and lazy-loads other tabs', async () => {
    const serve = journal(copy);
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/entities/api/journal/entity/p3') {
        const body = detail('p3');
        body.voice_sample_count = 2;
        body.looks_like_id = false;
        return body;
      }
      if (u.pathname === '/app/entities/api/network') {
        return {
          resolved: 'p3',
          reference_day: '20261101',
          neighbors: [
            { entity_id: 'n1', name: 'Direct Peer', evidence_class: 'semantic', total: 3, last_day: '20261101', kinds: { 'spoke-with': { count: 3 } } },
            { entity_id: 'n2', name: 'Event Peer', evidence_class: 'attendance', total: 2, last_day: '20261030', kinds: { 'attended-with': { count: 2 } } },
          ],
        };
      }
      if (u.pathname === '/app/entities/api/journal/entity/p3/voice-samples') {
        return { total: 1, cursor: null, items: [{ key: 'k1', day: '20261101', stream: 'watch', stream_layout: 'named', segment_key: '080000_60', source: 'audio', sentence_id: 1, removed: false, audio_url: '/app/speakers/api/serve_audio/20261101/watch/080000_60/audio.flac', text: 'hello there', offset_s: 1.0, end_s: 3.0, duration_s: 2.0 }] };
      }
      return serve(url, opts);
    };
    const p = await boot(env, '/app/entities/#p3', { answers });
    assert.strictEqual(p.reads('/app/entities/api/journal/summary').length, 0, 'deep-link skips journal summary');
    assert.strictEqual(p.reads('/app/entities/api/journal/tidy-up').length, 0, 'deep-link skips tidy-up');
    assert.strictEqual(p.reads('/app/entities/api/network').length, 0, 'connections tab lazy-loads on click');
    assert.strictEqual(p.reads('/app/entities/api/journal/entity/p3/voice-samples').length, 0, 'voice tab lazy-loads on click');
    assert.strictEqual(p.reads('/app/entities/api/journal/entity/p3/history').length, 0, 'manage tab lazy-loads on click');
    assert.strictEqual(p.byId('journal-tab-moments').getAttribute('aria-selected'), 'true', 'moments tab is active on open');
    assert.strictEqual(p.byId('journal-tab-count-voice').textContent, '2', 'voice tab badge comes from single-entity payload');

    // Connections tab lazy-loads once and folds events-only peers behind a disclosure
    p.byId('journal-tab-connections').click();
    await settle();
    assert.strictEqual(p.reads('/app/entities/api/network').length, 1, 'connections reads once when opened');
    assert.ok(p.byId('journal-detail-connections').querySelector('.entity-conn-events-disclosure'), 'events-only peers fold behind disclosure');

    // Voice tab lazy-loads hydrated samples with ?hydrate=1
    p.byId('journal-tab-voice').click();
    await settle();
    const voiceReads = p.calls.filter((c) => c.url.includes('/voice-samples'));
    assert.strictEqual(voiceReads.length, 1, 'voice tab reads once when opened');
    assert.ok(voiceReads[0].url.includes('hydrate=1'), 'voice tab requests hydrated playback data');

    // Manage tab lazy-loads history once
    p.byId('journal-tab-manage').click();
    await settle();
    assert.strictEqual(p.reads('/app/entities/api/journal/entity/p3/history').length, 1, 'manage tab reads history when opened');

    // Navigating back to the list loads summary on demand
    p.q('#journal-entity-detail-view [data-entities-action="list"]').click();
    await settle();
    assert.strictEqual(p.reads('/app/entities/api/journal/summary').length, 1, 'returning to list loads summary');
  });

  await test('each possible duplicate has one row, with its reasons, its facets by title and the same review as the banner', async () => {
    const serve = journal(copy);
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/entities/api/journal/entity/p3') {
        const body = detail('p3');
        body.open_merge_suggestions = [
          { other_id: 'ada_r', other_dir: 'ada_r', other_name: 'Ada R', bases: ['same-email', 'shared-alias'], facets: ['Work', 'Home'] },
          { other_id: 'ada_x', other_dir: 'ada_x', other_name: 'Ada X', bases: ['name-variant'], facets: [] },
        ];
        return body;
      }
      return serve(url, opts);
    };
    const reviews = (p) => p.calls.filter((c) => c.method === 'POST' && c.url.includes('/merge')).map((c) => [c.url, c.body]);
    const fromBanner = await boot(env, '/app/entities/#p3', { answers });
    assert.strictEqual(fromBanner.byId('journal-tab-dot-manage').hidden, false, 'the manage tab is marked');
    fromBanner.byId('journal-detail-hero-banners').querySelector('.entity-hero-banner-actions button').click();
    await settle();

    const p = await boot(env, '/app/entities/?tab=manage#p3', { answers });
    const rows = p.byId('journal-detail-suggestions').querySelectorAll('.entity-merge-row');
    assert.deepStrictEqual(rows.map((row) => row.querySelector('strong').textContent), ['Ada R', 'Ada X'], 'one row a name');
    const bases = rows.map((row) => row.querySelectorAll('span').map((node) => node.dataset.mergeBasis).filter(Boolean));
    assert.deepStrictEqual(bases, [['same-email', 'shared-alias'], ['name-variant']], 'every reason for it');
    assert.ok(rows[0].textContent.includes('Work and Home'), 'the facets by title');
    rows[0].querySelector('button').click();
    await settle();
    assert.ok(reviews(p).length > 0, 'review asks for the preview');
    assert.deepStrictEqual(reviews(p), reviews(fromBanner), 'the same review as the banner, and nothing merges');
    assert.strictEqual(p.byId('journal-detail-merge-target').value, 'Ada R', 'with the other one chosen');
    focusIsSomewhere(p, 'review merge');
  });

  await test('a hidden entity offers no merge', async () => {
    const serve = journal(copy);
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname !== '/app/entities/api/journal/entity/p3') return serve(url, opts);
      const body = detail('p3');
      body.entity.blocked = true;
      body.open_merge_suggestions = [{ other_id: 'ada_r', other_dir: 'ada_r', other_name: 'Ada R', bases: ['same-email'], facets: [] }];
      return body;
    };
    const p = await boot(env, '/app/entities/?tab=manage#p3', { answers });
    assert.strictEqual(p.byId('journal-detail-suggestions').querySelector('button'), null, 'no review to open');
    assert.ok(p.byId('journal-tab-dot-manage').hidden, 'and no mark on the tab');
  });

  await test('other names past two lines fold behind a count, open in place and close again, on both entity pages', async () => {
    const serve = journal(copy);
    const names = Array.from({ length: 1240 }, (_, i) => `Alias ${i}`);
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/entities/api/journal/entity/p3') {
        const body = detail('p3');
        body.entity.aka = names;
        return body;
      }
      if (u.pathname === '/app/entities/api/work/entity/w1') {
        return { entity: { id: 'w1', name: 'Work One', type: 'Person', aka: names, attached: true, detached: false }, observations: [] };
      }
      return serve(url, opts);
    };
    for (const [address, id] of [['/app/entities/#p3', 'journal-detail-aka'], ['/app/entities/?facet=work#w1', 'detail-aka']]) {
      const p = await boot(env, address, { answers });
      const box = p.byId(id);
      const toggle = box.querySelector('button');
      const text = () => p.byId(toggle.getAttribute('aria-controls')).textContent;
      const drawn = () => names.filter((name) => text().split(/, |: /).includes(name)).length;
      const shown = drawn();
      assert.ok(shown > 0 && shown < names.length, `${id}: only what fits is drawn`);
      assert.ok(toggle.textContent.includes((names.length - shown).toLocaleString('en-US')), `${id}: the rest are counted`);
      assert.strictEqual(toggle.getAttribute('aria-expanded'), 'false');
      toggle.focus();
      toggle.click();
      assert.strictEqual(drawn(), names.length, `${id}: all of them open in place`);
      assert.strictEqual(toggle.getAttribute('aria-expanded'), 'true');
      assert.strictEqual(p.doc.activeElement, toggle, `${id}: focus stays on the control`);
      toggle.click();
      assert.strictEqual(drawn(), shown, `${id}: and close again`);
      assert.strictEqual(toggle.getAttribute('aria-expanded'), 'false');
    }
  });

  await test('the connections tab, its summary and its end all count every connection, not the ones loaded', async () => {
    const serve = journal(copy);
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname !== '/app/entities/api/network') return serve(url, opts);
      return {
        resolved: 'p3',
        reference_day: '20261101',
        total_neighbors: 1374,
        evidence_class_totals: { semantic: 1200, mixed: 100, attendance: 74 },
        neighbors: [{ entity_id: 'n1', name: 'Direct Peer', evidence_class: 'semantic', total: 3, last_day: '20261101', kinds: { 'spoke-with': { count: 3 } } }],
      };
    };
    const p = await boot(env, '/app/entities/?tab=connections#p3', { answers });
    const box = p.byId('journal-detail-connections');
    assert.strictEqual(p.byId('journal-tab-count-connections').textContent, '1,374');
    const summary = box.querySelector('.entity-conn-summary').textContent;
    assert.ok(summary.includes('1,300') && summary.includes('74'), summary);
    assert.ok(box.querySelector('.entity-conn-more-bar').textContent.includes('1,374'), 'the end of the list agrees');
  });

  await test('deep-linking with ?tab=voice opens the voice tab immediately', async () => {
    const serve = journal(copy);
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/entities/api/journal/entity/p3/voice-samples') {
        return { total: 0, cursor: null, items: [] };
      }
      return serve(url, opts);
    };
    const p = await boot(env, '/app/entities/?tab=voice#p3', { answers });
    assert.strictEqual(p.byId('journal-tab-voice').getAttribute('aria-selected'), 'true', 'voice tab is selected from ?tab=voice');
    assert.strictEqual(p.calls.filter((c) => c.url.includes('/voice-samples')).length, 1, 'voice samples load immediately for ?tab=voice');
  });

  await test('the tab a person\'s page is on is in the address, without a new step to go back through', async () => {
    const p = await boot(env, '/app/entities/#p3', { answers: journal(copy) });
    const steps = p.window.history.length;
    p.byId('journal-tab-voice').click();
    await settle();
    assert.strictEqual(p.location.search, '?tab=voice');
    assert.strictEqual(p.location.hash, '#p3');
    p.byId('journal-tab-moments').click();
    await settle();
    assert.strictEqual(p.location.search, '', 'the first tab needs no name');
    assert.strictEqual(p.window.history.length, steps);
  });

  await test('back and a reload return to a person\'s voice tab, with as many samples drawn, at the same scroll', async () => {
    const serve = journal(copy);
    const samples = Array.from({ length: 45 }, (_, i) => ({ key: `s${i}`, day: '20261110', stream: 'mic', stream_layout: 'named', segment_key: '080000_300', source: 'audio', sentence_id: i }));
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (!u.pathname.endsWith('/p3/voice-samples')) return serve(url, opts);
      const from = Number(u.searchParams.get('cursor')) || 0;
      return { total: 45, cursor: from + 20 < 45 ? from + 20 : null, items: samples.slice(from, from + 20) };
    };
    const storage = new Map();
    const p = await boot(env, '/app/entities/#p3', { answers, storage });
    const rows = (page) => page.byId('journal-detail-voice-samples').querySelectorAll('.voice-sample-row').length;
    p.byId('journal-tab-voice').click();
    await settle();
    assert.strictEqual(rows(p), 20);
    p.byId('journal-detail-voice-samples').querySelectorAll('button').at(-1).click();
    await settle();
    assert.strictEqual(rows(p), 40);
    p.window.scrollTo(0, 2600);

    p.window.fire({ type: 'pagehide' });
    const again = await boot(env, p.location.href, { answers, storage });
    assert.strictEqual(again.byId('journal-tab-voice').getAttribute('aria-selected'), 'true');
    assert.deepStrictEqual([rows(again), again.window.scrollY], [40, 2600], 'after a reload');

    p.q('#journal-entity-detail-view [data-entities-action="list"]').click();
    await settle();
    p.window.scrollTo(0, 0);
    p.window.history.back();
    await settle();
    assert.strictEqual(p.byId('journal-tab-voice').getAttribute('aria-selected'), 'true');
    assert.deepStrictEqual([rows(p), p.window.scrollY], [40, 2600], 'after back');
  });

  await test('a voice sample\'s link to its recording carries its line', async () => {
    const serve = journal(copy);
    const p = await boot(env, '/app/entities/?tab=voice#p3', { answers: (url, opts) => (new URL(url, ORIGIN).pathname.endsWith('/p3/voice-samples')
      ? { total: 1, cursor: null, items: [{ key: 's1', day: '20261110', stream: 'mic', stream_layout: 'named', segment_key: '080000_300', source: 'audio', sentence_id: 7, text: 'hello there', audio_url: '/sample.flac', offset_s: 190, end_s: 194 }] }
      : serve(url, opts)) });
    const links = p.byId('journal-detail-voice-samples').querySelectorAll('a').map((a) => a.getAttribute('href') || a.href);
    const line = links.filter((href) => href.startsWith('/app/speakers/20261110#')).map((href) => JSON.parse(decodeURIComponent(href.split('#')[1])));
    assert.deepStrictEqual(line, [['20261110', 'named', 'mic', '080000_300', 'audio', 7]]);
  });

  await sampleLockCases({
    test, settle, view: 'the voice tab', button: '[data-voice-action="play"]', failure: '.voice-sample-status-note',
    open: () => {
      const serve = journal(copy);
      const sample = { key: 's1', day: '20261110', stream: 'mic', segment_key: '080000_300', source: 'audio', sentence_id: 1, text: 'hello there', audio_url: '/sample.flac', offset_s: 3, end_s: 9 };
      return boot(env, '/app/entities/?tab=voice#p3', { answers: (url, opts) => (new URL(url, ORIGIN).pathname.endsWith('/p3/voice-samples')
        ? { total: 1, cursor: null, items: [sample] } : serve(url, opts)) });
    },
  });

  await test('unhide failure surfaces inline in the hidden banner, hide triggers one summary read, and hidden folder suppresses tidy-up', async () => {
    const serve = journal(copy);
    let failUnhide = true;
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/entities/api/journal/entity/p3') {
        const body = detail('p3');
        body.entity.blocked = true;
        return body;
      }
      if (u.pathname === '/app/entities/api/journal/entity/p3/unblock' && opts?.method === 'POST') {
        if (failUnhide) return new Response(JSON.stringify({ error: 'refused', reason_code: 'entity_operation_failed', detail: 'failed' }), { status: 500 });
        return { unblocked: true };
      }
      if (u.pathname === '/app/entities/api/journal/entity/p3/block' && opts?.method === 'POST') {
        return { facets_detached: 0 };
      }
      return serve(url, opts);
    };
    const p = await boot(env, '/app/entities/#p3', { answers });
    const heroBtn = p.byId('journal-hero-unhide-btn');
    assert.ok(heroBtn, 'hidden hero banner renders unhide button');
    heroBtn.click();
    await settle();
    const heroErr = p.byId('journal-hero-unhide-error');
    assert.ok(heroErr && heroErr.style.display !== 'none' && heroErr.textContent.trim().length > 0, 'failed unhide shows error inline inside the visible hidden banner');
    assert.strictEqual(heroBtn.disabled, false, 'hero unhide button re-enables after failure');

    // Hidden folder hides unused facet-dot legend when no rows carry facets.
    const hiddenPage = await boot(env, '/app/entities/?folder=hidden', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname === '/app/entities/api/journal/summary') {
          return {
            items: [{ id: 'h1', name: 'Hidden Row', type: 'Person', blocked: true, facets: [], total_observation_count: 0 }],
            total: 1,
            entity_total: 1,
            offset: 0,
            folder_counts: { all: 1, people: 1, companies: 0, projects: 0, tools: 0, other: 0, hidden: 1 },
            facet_counts: {},
          };
        }
        return serve(url, opts);
      },
    });
    assert.strictEqual(hiddenPage.byId('journal-entity-legend').hidden, true, 'hidden folder hides facet-dot legend when no row has facet dots');

    // A folder of places is there once there is one, or while it is the one open.
    const withPlaces = (address, places) => boot(env, address, {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname !== '/app/entities/api/journal/summary') return serve(url, opts);
        const type = u.searchParams.get('type');
        const items = [{ id: 'ada', name: 'Ada', type: 'Person', type_bucket: 'person' }, ...(places ? [{ id: 'rome', name: 'Rome', type: 'Place', type_bucket: 'place' }] : [])]
          .filter((item) => !type || item.type_bucket === type).map((item) => ({ ...item, facets: [], total_observation_count: 0 }));
        return {
          items, total: items.length, entity_total: 1 + places, offset: 0, facet_counts: {},
          folder_counts: { all: 1 + places, people: 1, companies: 0, projects: 0, tools: 0, places, other: 0, hidden: 0 },
        };
      },
    });
    const foldersListed = (page) => page.byId('journal-folders').querySelectorAll('button').map((button) => button.dataset.folder);
    const none = await withPlaces('/app/entities/', 0);
    assert.ok(foldersListed(none).includes('tool') && !foldersListed(none).includes('place'), 'no empty folder of places');
    const one = await withPlaces('/app/entities/', 1);
    assert.ok(foldersListed(one).includes('place'));
    assert.strictEqual(one.byId('journal-places-note').hidden, true, 'its note is for the folder alone');
    for (const places of [0, 1]) {
      const open = await withPlaces('/app/entities/?folder=place', places);
      assert.ok(foldersListed(open).includes('place'), 'a folder that is open is listed');
      assert.strictEqual(open.byId('journal-places-note').hidden, false);
    }

    // A row's dots are the facets the entity's own page counts: not a muted one, nor one it was taken out of.
    const facet = (name, extra) => ({ name, title: name, color: '#123456', ...extra });
    const listWith = (total, facets) => boot(env, '/app/entities/', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname !== '/app/entities/api/journal/summary') return serve(url, opts);
        const offset = Number(u.searchParams.get('offset') || 0);
        return {
          items: [{ id: `row${offset}`, name: `Row ${offset}`, type: 'Person', facets, total_observation_count: 0 }],
          total, entity_total: total, offset,
          folder_counts: { all: total, people: total, companies: 0, projects: 0, tools: 0, other: 0, hidden: 0 },
          facet_counts: {},
        };
      },
    });
    const dots = (page) => page.byId('journal-entity-cards-content').querySelectorAll('.entity-facet-dot').length;
    const mixed = await listWith(1, [facet('work'), facet('quiet', { muted: true }), facet('old', { detached: true })]);
    assert.strictEqual(dots(mixed), 1);
    assert.strictEqual(mixed.byId('journal-entity-legend').hidden, false);
    const quiet = await listWith(1, [facet('quiet', { muted: true })]);
    assert.strictEqual(dots(quiet), 0);
    assert.strictEqual(quiet.byId('journal-entity-legend').hidden, true, 'no legend for dots that are not there');

    // The arrows under the last row turn the page like the ones above the first, and neither shows for one page.
    const arrows = (page, id) => page.byId(id).querySelectorAll('button');
    assert.strictEqual(arrows(quiet, 'journal-list-pager-end').length, 0);
    const long = await listWith(120, []);
    assert.strictEqual(arrows(long, 'journal-list-pager').length, 2);
    arrows(long, 'journal-list-pager-end')[1].click();
    await settle();
    assert.strictEqual(long.location.search, '?page=2');
    assert.strictEqual(arrows(long, 'journal-list-pager-end')[0].disabled, false);

    // Labels that enough entities share are filters, last in the list, eight before "show all".
    const labelCounts = Array.from({ length: 10 }, (_, i) => ({ key: `kind ${i}`, label: `Kind ${i}`, count: 20 - i }));
    // The journal's key folds accents, so it isn't the label in lower case.
    labelCounts[1] = { key: 'medico', label: 'Médico', count: 19 };
    const labelled = await boot(env, '/app/entities/', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname !== '/app/entities/api/journal/summary') return serve(url, opts);
        const label = u.searchParams.get('label');
        const q = u.searchParams.get('q');
        return {
          items: [{ id: 'p1', name: label === 'kind 9' ? 'Pepper' : 'Mint', type: 'Person', label: 'Kind 9', facets: [], total_observation_count: 0, ...(q ? { label_matched: true } : {}) }],
          total: 1, entity_total: 200, offset: 0,
          folder_counts: { all: 200, people: 200, companies: 0, projects: 0, tools: 0, other: 0, hidden: 0 },
          label_counts: label ? labelCounts.map((one) => (one.key === label ? { ...one, count: 1 } : one)) : labelCounts,
          facet_counts: {},
        };
      },
    });
    const folders = () => [...labelled.byId('journal-folders').querySelectorAll('.journal-folder')].map((one) => one.dataset.folder).filter((one) => one?.startsWith('label:'));
    const rowLabel = () => labelled.byId('journal-entity-cards-content').querySelector('.journal-row-label')?.textContent;
    assert.deepStrictEqual(folders(), labelCounts.slice(0, 8).map((one) => `label:${one.key}`));
    assert.strictEqual(rowLabel(), undefined, 'a row shows no label until a search finds it by one');
    const last = [...labelled.byId('journal-folders').children].at(-1);
    assert.strictEqual(last.id, 'journal-labels-more');
    last.click();
    assert.strictEqual(folders().length, 10);
    assert.strictEqual(labelled.doc.activeElement.dataset.folder, 'label:kind 8');
    labelled.byId('journal-folders').querySelector('[data-folder="label:kind 9"]').click();
    await settle();
    assert.strictEqual(new URLSearchParams(labelled.location.search).get('folder'), 'label:kind 9');
    assert.strictEqual(labelled.byId('journal-entity-cards-content').querySelector('.journal-row-name').textContent, 'Pepper');
    assert.strictEqual(labelled.doc.activeElement.dataset.folder, 'label:kind 9');
    const asked = new URL(labelled.reads('/app/entities/api/journal/summary').at(-1).url, ORIGIN).searchParams;
    assert.deepStrictEqual([asked.get('label'), asked.get('type')], ['kind 9', null]);
    labelled.byId('journal-folders').querySelector('[data-folder="label:medico"]').click();
    await settle();
    assert.strictEqual(labelled.byId('journal-folders').querySelector('[aria-current="true"]')?.dataset.folder, 'label:medico', 'an accented filter is the one marked');
    labelled.byId('journal-folders').querySelector('[data-folder="label:kind 9"]').click();
    await settle();
    labelled.byId('journal-labels-more').click();
    assert.strictEqual(folders().at(-1), 'label:kind 9', 'the filter being looked at stays when the rest fold away');
    assert.strictEqual(labelled.doc.activeElement.id, 'journal-labels-more');
    labelled.byId('journal-labels-more').click();
    labelled.byId('journal-folders').querySelector('[data-folder="label:kind 8"]').click();
    await settle();
    labelled.byId('journal-labels-more').click();
    labelled.byId('journal-labels-more').click();
    assert.strictEqual(labelled.doc.activeElement.dataset.folder, 'label:kind 9', 'skip the already visible selection');
    const searched = await boot(env, '/app/entities/?q=kind', { answers: (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname !== '/app/entities/api/journal/summary') return serve(url, opts);
      return { items: [{ id: 'p1', name: 'Pepper', type: 'Person', label: 'Kind 9', label_matched: true, facets: [], total_observation_count: 0 }], total: 1, entity_total: 1, offset: 0, folder_counts: { all: 1 }, facet_counts: {} };
    } });
    assert.strictEqual(searched.byId('journal-entity-cards-content').querySelector('.journal-row-label').textContent, 'Kind 9');

    // Hiding an entity from detail issues a single summary read (not duplicate parallel reads).
    const active = await boot(env, '/app/entities/#p3', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname === '/app/entities/api/journal/entity/p3/block' && opts?.method === 'POST') {
          return { facets_detached: 0 };
        }
        return serve(url, opts);
      },
    });
    active.byId('journal-tab-manage').click();
    await settle();
    const beforeReads = active.reads('/app/entities/api/journal/summary').length;
    active.byId('journal-detail-block-btn').click();
    await settle();
    const afterReads = active.reads('/app/entities/api/journal/summary').length;
    assert.strictEqual(afterReads - beforeReads, 1, 'hiding an entity reloads the summary once');
  });

  // ---- coming back to where the owner was

  // Leaves for another view and comes back in a new entry at the same address, as the
  // return button and the menu do: nothing in this page's memory is there.
  const comeBack = async (p, options) => {
    const place = p.saved();
    p.leave();
    return boot(env, p.entries[p.index() - 1].url, { ...options, place });
  };
  const noteRows = (p) => p.byId('journal-detail-moments').querySelectorAll('[data-place]').filter((row) => row.dataset.place.startsWith('note '));

  await test('notes are there again, as many pages of them, in the facet the owner had picked', async () => {
    const serve = journal(copy);
    const facetCounts = [{ facet: 'home', title: 'Home', color: '#3a7a42', count: 120 }, { facet: 'work', title: 'Work', color: '#2f6fdd', count: 10 }];
    let fails = false;
    const options = { answers: (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/entities/api/journal/entity/p3') {
        const body = detail('p3');
        body.entity.facets = facetCounts.map(({ facet, title, color, count }) => ({ name: facet, title, color, observation_count: count, detached: false }));
        return body;
      }
      if (u.pathname !== '/app/entities/api/journal/entity/p3/observations') return serve(url, opts);
      if (fails) return new Error('no answer');
      const facet = u.searchParams.get('facet') || 'work';
      const offset = Number(u.searchParams.get('offset'));
      const limit = Number(u.searchParams.get('limit'));
      const total = facet === 'home' ? 120 : 10;
      const items = Array.from({ length: Math.max(0, Math.min(limit, total - offset)) }, (_, i) => ({ id: offset + i + 1, facet, facet_title: facet, content: `${facet} note ${offset + i + 1}`, source_day: '20261101', edited: false }));
      return { total, all_count: 130, facet_counts: facetCounts, offset, limit, has_more: offset + items.length < total, items };
    } };
    const p = await boot(env, '/app/entities/#p3', options);
    p.byId('journal-notes-filters').querySelectorAll('button').find((button) => button.textContent.includes('Home')).click();
    await settle();
    p.byId('journal-detail-moments').querySelectorAll('button').at(-1).click();
    await settle();
    assert.strictEqual(noteRows(p).length, 100, 'two pages are open');

    const back = await comeBack(p, options);
    assert.strictEqual(noteRows(back).length, 100);
    assert.ok(noteRows(back).every((row) => row.dataset.place.startsWith('note home ')), 'the facet the owner had picked');
    assert.strictEqual(new Set(noteRows(back).map((row) => row.dataset.place)).size, 100, 'each has a name of its own');

    // A read that fails gives nothing up: leaving again and coming back still has it.
    fails = true;
    const failed = await comeBack(back, options);
    assert.strictEqual(noteRows(failed).length, 0);
    fails = false;
    const later = await comeBack(failed, options);
    assert.strictEqual(noteRows(later).length, 100, 'after a visit whose read failed');

    // Another entity, and this one opened again, start on their own.
    later.window.location.set('/app/entities/#p4');
    later.window.fire({ type: 'hashchange' });
    await settle();
    later.window.location.set('/app/entities/#p3');
    later.window.fire({ type: 'hashchange' });
    await settle();
    assert.strictEqual(noteRows(later).length, 10, 'opened again, it is on every facet, from the first page');
  });

  await test('the evidence the owner had open under a connection is open again, as far as it was read', async () => {
    const serve = journal(copy);
    const evidence = (from, count) => Array.from({ length: count }, (_, i) => ({ day: '20261101', kind: 'spoke-with', source: 'speaker', anchor: `20261101/talk/08${String(from + i).padStart(2, '0')}00_60` }));
    const options = { answers: (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/entities/api/network') {
        return { resolved: 'p3', reference_day: '20261101', neighbors: [
          { entity_id: 'n1', name: 'Direct Peer', evidence_class: 'semantic', total: 30, last_day: '20261101', kinds: { 'spoke-with': { count: 30 } } },
          { entity_id: 'n2', name: 'Event Peer', evidence_class: 'attendance', total: 2, last_day: '20261030', kinds: { 'attended-with': { count: 2 } } },
        ] };
      }
      if (u.pathname !== '/app/entities/api/history') return serve(url, opts);
      const total = u.searchParams.get('peer') === 'n1' ? 30 : 4;
      const offset = Number(u.searchParams.get('offset') || 0);
      return { total, peer_id: u.searchParams.get('peer') || 'me', evidence: evidence(offset, Math.max(0, Math.min(Number(u.searchParams.get('limit')), total - offset))) };
    } };
    const p = await boot(env, '/app/entities/?tab=connections#p3', options);
    const pane = (page, peer) => page.byId('journal-detail-connections').querySelectorAll('.entity-conn-evidence').find((one) => one.dataset.peer === peer);
    const opens = (page, peer) => pane(page, peer).parentNode.querySelector('[data-place-part="evidence"]');
    const lines = (page, peer) => pane(page, peer).querySelectorAll('.entity-conn-evidence-row').length;
    opens(p, 'n1').click();
    opens(p, '').click();
    await settle();
    pane(p, 'n1').querySelector('.entity-conn-evidence-more').click();
    await settle();
    assert.deepStrictEqual([lines(p, 'n1'), lines(p, '')], [16, 4]);

    const back = await comeBack(p, options);
    assert.deepStrictEqual([lines(back, 'n1'), lines(back, '')], [16, 4]);
    assert.deepStrictEqual(['n1', '', 'n2'].map((peer) => [!pane(back, peer).hidden, opens(back, peer).getAttribute('aria-expanded')]), [[true, 'true'], [true, 'true'], [false, 'false']]);
    assert.strictEqual(pane(back, 'n1').closest('.entity-conn-neighbor, [data-place]').dataset.place, 'with n1');

    // Closed by the owner, it stays closed.
    opens(back, 'n1').click();
    const again = await comeBack(back, options);
    assert.ok(pane(again, 'n1').hidden && !pane(again, '').hidden);
  });

  await test('a person\'s voice samples are drawn as far as the owner had read them', async () => {
    const serve = journal(copy);
    const samples = Array.from({ length: 45 }, (_, i) => ({ key: `s${i}`, day: '20261110', stream: 'mic', stream_layout: 'named', segment_key: '080000_300', source: 'audio', sentence_id: i }));
    const options = { answers: (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (!u.pathname.endsWith('/p3/voice-samples')) return serve(url, opts);
      const from = Number(u.searchParams.get('cursor')) || 0;
      return { total: 45, cursor: from + 20 < 45 ? from + 20 : null, items: samples.slice(from, from + 20) };
    } };
    const p = await boot(env, '/app/entities/?tab=voice#p3', options);
    const rows = (page) => page.byId('journal-detail-voice-samples').querySelectorAll('.voice-sample-row');
    p.byId('journal-detail-voice-samples').querySelectorAll('button').at(-1).click();
    await settle();
    assert.strictEqual(rows(p).length, 40);
    const back = await comeBack(p, options);
    assert.deepStrictEqual([rows(back).length, rows(back)[25].dataset.place], [40, 'voice s25']);
  });

  await test('what the owner picked to delete or tidy up is still picked, and nothing is asked or sent', async () => {
    const p = await boot(env);
    p.byId('journal-select-btn').click();
    await settle();
    const boxes = (page) => page.doc.querySelectorAll('input[data-entity-pick]');
    assert.ok(boxes(p).length > 3, 'selecting is on');
    for (const i of [1, 3]) {
      boxes(p)[i].checked = true;
      p.doc.dispatch(boxes(p)[i], { type: 'change' });
    }
    const back = await comeBack(p);
    assert.deepStrictEqual(boxes(back).map((box) => box.checked).slice(0, 5), [false, true, false, true, false]);

    const serve = journal(copy);
    const members = Array.from({ length: 52 }, (_, i) => ({ pair: ['slug', 'target' + i], folders: ['p3', 'p' + (4 + i)], names: ['Same', 'Same'], facets: [], bases: [] }));
    const ids = Array.from({ length: 52 }, (_, i) => `id${i}`);
    const options = { answers: (url, opts) => {
      const reply = serve(url, opts);
      if (String(url).includes('/tidy-up')) {
        const offset = Number(new URL(url, ORIGIN).searchParams.get('offset'));
        reply.duplicates = { count: 52, members, items: members.slice(offset, offset + 50) };
        reply.id_shaped = { count: 52, actionable: true, members: ids, items: ids.slice(offset, offset + 50).map((id) => ({ id, name: id })) };
      }
      return reply;
    } };
    for (const [folder, panel] of [['duplicates', 'journal-dups-panel'], ['ids', 'journal-ids-panel']]) {
      const at = await boot(env, `/app/entities/?folder=${folder}`, options);
      const ticks = (page) => page.byId(panel).querySelectorAll('.journal-row input');
      at.byId(panel).querySelectorAll('.journal-tidy-pager button')[1].click();
      await settle();
      assert.strictEqual(ticks(at).length, 2, `${folder}: the second page`);
      ticks(at)[1].checked = true;
      at.doc.dispatch(ticks(at)[1], { type: 'change' });
      const then = await comeBack(at, options);
      assert.deepStrictEqual(ticks(then).map((box) => box.checked), [false, true], folder);
      assert.deepStrictEqual(then.writes(), [], folder);
    }
    assert.deepStrictEqual(back.writes(), []);
  });

  await test('the way up from a person the owner came back to shows the list where they left it', async () => {
    const p = await boot(env);
    p.window.scrollTo(0, 640);
    listRows(p)[3].click();
    await settle();
    p.window.scrollTo(0, 0);
    const back = await comeBack(p);
    assert.strictEqual(back.location.hash, p.entries[1].url.split('/entities/')[1], 'at the person');
    back.q('#journal-entity-detail-view [data-entities-action="list"]').click();
    await settle();
    assert.strictEqual(back.window.scrollY, 640);
  });

  // ---- what the owner was writing

  // One person in "work" with a note in two facets, and in no other facet. `now` is the
  // journal's own text, which a save changes and a case can change behind the owner's back.
  const written = () => {
    const serve = journal(copy);
    const now = { name: 'Ana', type: 'Person', aka: ['A'], context: 'lead', note: 'likes tea', extra: [], copies: ['work:10', 'home:11'], facets: ['work', 'home'], entity_id: 'p3', attached: true, added: '', out: [], blocked: false, gone: false, idLike: false, onlyIn: null, holds: () => false };
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      const method = String(opts?.method || 'GET').toUpperCase();
      if (method !== 'GET') return now.holds() ? undefined : { success: true };
      const link = (name) => ({ name, title: name, color: '#2f6fdd', description: { work: now.context, club: now.added }[name] || '', observation_count: 1, detached: now.out.includes(name) });
      const record = { name: now.name, type: now.type, aka: now.aka, entity_id: now.entity_id, blocked: now.blocked };
      const missing = () => new Response(JSON.stringify({ error: 'gone', reason_code: 'entity_not_found' }), { status: 404 });
      if (u.pathname === '/app/settings/api/facets') return { facets: ['work', 'home', 'club', ...(now.also || [])].map((name) => ({ name, title: name, color: '#2f6fdd' })) };
      if (u.pathname === '/app/entities/api/journal/entity/p3') {
        if (now.gone) return missing();
        const body = detail('p3');
        Object.assign(body.entity, record, { active_facet_count: 3, facets: now.facets.map(link) });
        if (now.idLike) body.looks_like_id = true;
        return body;
      }
      if (u.pathname === '/app/entities/api/journal/entity/p3/observations') {
        const [facet, id] = now.copies[0].split(':');
        const row = { id: Number(id), facet, facet_title: facet, content: now.note, source_day: '20261101' };
        row.copies = now.copies.map((one) => ({ ...row, facet: one.split(':')[0], facet_title: one.split(':')[0], id: Number(one.split(':')[1]) }));
        // `onlyIn`: what was added last is only on the page of that facet.
        const items = now.onlyIn && u.searchParams.get('facet') !== now.onlyIn ? [row] : [row, ...now.extra];
        return { total: items.length, offset: 0, limit: 50, has_more: false, items };
      }
      if (u.pathname === '/app/entities/api/work/entity/p3') {
        if (now.gone) return missing();
        // In the facet it has just its id. One that isn't has its folder and its id.
        if (now.attached && now.entity_id === 'p3') return { entity: { ...record, entity_id: undefined, id: 'p3', detached: false, description: now.context }, observations: [] };
        return { entity: { ...record, id: 'p3', needs_attachment: true }, observations: [] };
      }
      return serve(url, opts);
    };
    return { now, options: { answers, storage: new Map() } };
  };
  const inside = (id, selector) => (p) => p.byId(id).querySelector(selector);
  const WRITING = 'WORDS OF MY OWN';
  const EDITORS = {
    'a note': { at: '#p3', open: async (p) => {
      p.q('.note-menu-btn').click();
      p.q('[data-note-action="edit"]').click();
    }, field: inside('journal-detail-moments', 'textarea'), save: inside('journal-detail-moments', '.facet-rel-inline-actions .btn-primary'), cancel: inside('journal-detail-moments', '.facet-rel-inline-actions .btn-secondary'), change: (now) => { now.note = 'likes coffee'; }, later: 'likes coffee', saved: (now) => { now.note = WRITING; }, shown: 'likes tea' },
    'a new note': { at: '#p3', open: async (p) => p.byId('journal-add-note-btn').click(), field: inside('journal-notes-composer', 'textarea'), save: inside('journal-notes-composer', '.btn-primary'), cancel: inside('journal-notes-composer', '.btn-secondary'),
      change: (now) => { now.facets = ['home']; now.copies = ['home:11']; }, saved: (now) => { now.extra = [{ id: 12, facet: 'work', facet_title: 'work', content: WRITING, source_day: '20261101' }]; } },
    'a facet\'s context': { at: '?tab=facets#p3', open: async (p) => p.q('[data-facet-action="context"]').click(), field: inside('journal-detail-facets', '.facet-rel-inline-edit textarea'), save: inside('journal-detail-facets', '.facet-rel-inline-edit .btn-primary'), cancel: inside('journal-detail-facets', '.facet-rel-inline-edit .btn-secondary'), change: (now) => { now.context = 'someone else wrote this'; }, later: 'someone else wrote this', saved: (now) => { now.context = WRITING; }, shown: 'lead' },
    'adding to a facet': { at: '?tab=facets#p3', open: async (p) => p.q('[data-facet-action="add-toggle"]').click(), field: inside('journal-detail-facets', '.facet-add-composer input'), save: inside('journal-detail-facets', '[data-facet-action="add-submit"]'), cancel: (p) => p.q('.facet-add-composer .btn-secondary'), saved: (now) => { now.facets = ['work', 'home', 'club']; now.added = WRITING; } },
    'the name': { at: '?tab=manage#p3', open: async () => {}, field: (p) => p.byId('journal-detail-edit-name'), save: (p) => p.byId('journal-detail-save-btn'), change: (now) => { now.name = 'Annika'; }, later: 'Annika', saved: (now) => { now.name = WRITING; }, form: 'journal-detail-edit-form' },
    'other names': { at: '?tab=manage#p3', open: async () => {}, field: (p) => p.byId('journal-detail-edit-akas'), save: (p) => p.byId('journal-detail-save-btn'), change: (now) => { now.aka = ['B']; }, later: 'B', saved: (now) => { now.aka = [WRITING]; }, form: 'journal-detail-edit-form' },
    'a description': { at: '?facet=work#p3', open: async (p) => p.q('.entity-desc-display').click(), field: inside('detail-description-container', 'textarea'), save: inside('detail-description-container', '.btn-primary'), cancel: inside('detail-description-container', '.btn-secondary'), change: (now) => { now.context = 'someone else wrote this'; }, later: 'someone else wrote this', saved: (now) => { now.context = WRITING; } },
    'attaching': { at: '?facet=work#p3', first: (now) => { now.attached = false; now.facets = ['home']; }, open: async () => {}, field: (p) => p.byId('attach-description'), save: (p) => p.byId('attach-entity-btn'), saved: (now) => { now.attached = true; now.facets = ['work', 'home']; now.context = WRITING; } },
  };
  const begin = async (editor, journalOf = written(), text = WRITING, more = {}) => {
    editor.first?.(journalOf.now);
    const p = await boot(env, `/app/entities/${editor.at}`, { ...journalOf.options, ...more });
    await editor.open(p);
    const field = editor.field(p);
    field.value = text;
    p.doc.dispatch(field, { type: 'input' });
    return { p, ...journalOf };
  };
  const press = async (p, editor) => {
    if (editor.form) p.doc.dispatch(p.byId(editor.form), { type: 'submit' });
    else editor.save(p).click();
    await settle();
  };
  // The page is back after a rest, and reads its entity again in place.
  const readAgain = async (p) => {
    p.lock();
    p.unlock();
    await settle();
  };
  const wordsShown = (p) => p.doc.querySelectorAll('.entity-kept-words').map((box) => box.textContent);
  const unfinished = (p) => p.window.SolViews.current().ctx.kept.save().unfinished;

  await test('words typed in a note with two copies are saved once both have them, also when the owner left meanwhile', async () => {
    for (const answer of ['taken', 'refused']) {
      const { p } = await begin(EDITORS['a note'], written(), WRITING, { place: {} });
      const { solPlaces } = p.window;
      solPlaces.start({ view: 'entities', entry: 'r1', at: 0 });
      solPlaces.drew('entities');
      p.holds.push((call) => call.method !== 'GET');
      await press(p, EDITORS['a note']);
      p.writes()[0].answer({ success: true });
      await settle();
      assert.strictEqual(p.writes().length, 2, 'the other copy has its turn');
      const left = solPlaces.capture({ href: '/app/entities/#p3', entry: 'r1', at: 0 });
      p.leave();
      solPlaces.turn({ view: 'home', mode: 'push', intent: 'menu', left, entry: 'r2', at: 1 });
      assert.ok(solPlaces.risk({ whole: true }), 'it can still be refused');
      p.writes()[1].answer(...(answer === 'taken' ? [{ success: true }] : [{ error: 'no', reason_code: 'missing_required_field' }, 400]));
      await settle();
      assert.strictEqual(Boolean(solPlaces.risk({ whole: true })), answer === 'refused', answer);
    }
  });

  const stands = (p) => {
    const kept = p.window.SolViews.current().ctx.kept.save();
    return [kept.unfinished, p.window.SolWrites.standing(kept.out)];
  };
  // Answers every change that is out, and those that go after it.
  const answerAll = async (p, from = 0) => {
    for (let n = from; n < p.writes().length; n += 1) {
      p.writes()[n].answer({ success: true });
      await settle();
    }
  };

  await test('the same words typed again, after their save and after the journal has gone on, are unsaved', async () => {
    for (const [name, editor] of Object.entries(EDITORS)) {
      const { p, now } = await begin(editor);
      const before = JSON.stringify({ facets: now.facets, copies: now.copies, attached: now.attached, note: now.note, context: now.context, name: now.name, aka: now.aka, extra: now.extra });
      p.holds.push((call) => call.method !== 'GET');
      await press(p, editor);
      editor.saved(now);
      await answerAll(p);
      assert.deepStrictEqual(stands(p), [false, null], `${name}: saved`);
      // Another device puts back what was there.
      Object.assign(now, JSON.parse(before));
      await readAgain(p);
      if (!editor.field(p) || editor.field(p).closest('[hidden]')) await editor.open(p);
      const field = editor.field(p);
      field.value = WRITING;
      p.doc.dispatch(field, { type: 'input' });
      assert.deepStrictEqual(stands(p), [true, null], `${name}: typed again`);
      p.leave();
    }
  });

  await test('what was there before a save, typed again with the editor still open, is unsaved', async () => {
    const seen = [];
    for (const [name, editor] of Object.entries(EDITORS)) {
      const { now, options } = written();
      editor.first?.(now);
      const p = await boot(env, `/app/entities/${editor.at}`, options);
      await editor.open(p);
      const field = editor.field(p);
      const had = field.value;
      field.value = WRITING;
      p.doc.dispatch(field, { type: 'input' });
      p.holds.push((call) => call.method !== 'GET');
      await press(p, editor);
      field.value = `${WRITING} and more`;
      p.doc.dispatch(field, { type: 'input' });
      editor.saved(now);
      await answerAll(p);
      if (had && editor.field(p) === field) {
        field.value = had;
        p.doc.dispatch(field, { type: 'input' });
        assert.deepStrictEqual(stands(p), [true, null], name);
        seen.push(name);
      }
      p.leave();
    }
    assert.ok(seen.includes('a note') && seen.includes('a description') && seen.includes('the name'), seen.join());
  });

  await test('words for another facet than the one they are being saved for are unsaved', async () => {
    for (const [name, facets] of [['a new note', ['work', 'home']], ['adding to a facet', ['club', 'garden']]]) {
      const editor = EDITORS[name];
      const journalOf = written();
      if (name === 'adding to a facet') journalOf.now.also = ['garden'];
      const { p } = await begin(editor, journalOf);
      const select = editor.field(p).closest('.facet-add-composer, #journal-notes-composer').querySelector('select');
      assert.deepStrictEqual(select.querySelectorAll('option').map((one) => one.value), facets, name);
      p.holds.push((call) => call.method !== 'GET');
      await press(p, editor);
      assert.deepStrictEqual(stands(p), [true, 'going'], name);
      select.value = facets[1];
      p.doc.dispatch(select, { type: 'change' });
      assert.deepStrictEqual(stands(p), [true, null], `${name}: the other one`);
      select.value = facets[0];
      p.doc.dispatch(select, { type: 'change' });
      assert.deepStrictEqual(stands(p), [true, 'going'], `${name}: the first again`);
      p.leave();
    }
  });

  // Typed and pressed, and the owner leaves and is back while that has no answer.
  // `after`: what the owner does between the press and leaving.
  const backWhileOut = async (editor, journalOf = written(), before = () => {}, after = () => {}) => {
    editor.first?.(journalOf.now);
    const p = await boot(env, `/app/entities/${editor.at}`, { ...journalOf.options, place: {} });
    await editor.open(p);
    const field = editor.field(p);
    const had = field.value;
    field.value = WRITING;
    p.doc.dispatch(field, { type: 'input' });
    before(p);
    p.holds.push((call) => call.method !== 'GET');
    await press(p, editor);
    after(p, had);
    const again = async () => {
      const { state, out } = p.window.SolViews.current().ctx.kept.save();
      const given = JSON.parse(JSON.stringify(state));
      p.leave();
      p.window.history.pushState({ solRoute: { id: 'back', owner: 'router' } }, '', `/app/entities/${editor.at}`);
      p.window.solPlaces = { ...p.window.solPlaces, arriving: () => given, arrivingOut: () => out };
      p.place();
      await p.mount();
      await settle();
    };
    await again();
    return { back: { p, again }, had, now: journalOf.now };
  };
  // What the journal answers each before it has changed anything. Another answer proves
  // nothing: the change may have been made.
  const REFUSED = {
    'a facet\'s context': 'missing_request_body',
    'the name': 'missing_request_body', 'other names': 'missing_request_body', 'a description': 'missing_request_body',
  };
  const no = (name) => [{ error: 'no', reason_code: REFUSED[name] || 'missing_required_field' }, 400];
  const end = async (p, answer, name = '') => {
    p.writes()[0].answer(...(answer === 'taken' ? [{ success: true }] : no(name)));
    await settle();
  };

  await test('once a save that was out on the return has ended, the page is read again until it can be', async () => {
    for (const name of ['the name', 'a description', 'a facet\'s context']) {
      const { back: { p }, now } = await backWhileOut(EDITORS[name]);
      let lost = true;
      p.holds.push((call) => lost && call.method === 'GET');
      EDITORS[name].saved(now);
      await end(p, 'taken');
      const fail = async () => {
        p.calls.filter((call) => call.method === 'GET' && !call.settled).forEach((call) => { call.settled = true; call.fail(new TypeError('Failed to fetch')); });
        await settle();
      };
      await fail();
      for (let n = 0; n < 3; n += 1) { p.clock.advance(2000); await settle(); await fail(); }
      lost = false;
      for (let n = 0; n < 6; n += 1) { p.clock.advance(5000); await settle(); }
      const shown = p.byId(name === 'a description' ? 'detail-description-container' : 'journal-detail-view') || p.main;
      assert.ok(shown.textContent.includes(WRITING) || EDITORS[name].field(p)?.value === WRITING, name);
      assert.deepStrictEqual([unfinished(p), p.writes().length], [false, 1], name);
      p.leave();
    }
  });

  await test('in a facet, what each group is reads in the language of the page', async () => {
    const p = await boot(env, '/app/entities/?facet=work', {});
    p.window.JournalFormat.entityType = (stored) => `translated ${stored}`;
    p.byId('entity-card-search').value = 'work';
    p.doc.dispatch(p.byId('entity-card-search'), { type: 'input' });
    await settle();
    assert.deepStrictEqual(p.byId('entity-cards-content').querySelectorAll('.entity-type-header').map((head) => head.textContent), ['translated person']);
    p.leave();
  });

  await test('an older organization shares one word with a company, and keeps what is stored', async () => {
    for (const stored of ['Organization', 'Company', 'Book']) {
      const serve = journal(env.copy);
      const p = await boot(env, '/app/entities/?tab=manage#p3', {
        answers: (url, opts) => {
          const u = new URL(url, ORIGIN);
          if (u.pathname === '/app/entities/api/types') return { types: ['Person', 'Company', 'Project', 'Tool', 'Place'].map((name) => ({ name })) };
          const answer = serve(url, opts);
          if (u.pathname === '/app/entities/api/journal/entity/p3' && answer) answer.entity.type = stored;
          if (u.pathname === '/app/entities/api/journal/entity/p4' && answer) answer.entity.type = '';
          return answer;
        },
      });
      const type = p.byId('journal-detail-edit-type');
      const offered = () => type.querySelectorAll('option').map((option) => [option.value, option.textContent]);
      assert.strictEqual(type.value, stored);
      const words = offered().map(([, word]) => word);
      assert.strictEqual(new Set(words).size, words.length, JSON.stringify(offered()));
      assert.strictEqual(words.filter((word) => word === 'organization').length, 1, stored);
      // The next entity opened here gets the offered type back, whether or not it has a type.
      for (const [id, next] of [['p4', ''], ['p3', stored], ['p5', 'Person']]) {
        p.context.window.solRouter.viewEntry('push', `/app/entities/?tab=manage#${id}`);
        p.window.fire({ type: 'popstate' });
        await settle();
        assert.strictEqual(type.value, next, `${stored}: ${id}`);
        const company = offered().filter(([, word]) => word === 'organization').map(([value]) => value);
        assert.deepStrictEqual(company, [id === 'p3' && stored === 'Organization' ? 'Organization' : 'Company'], `${stored}: ${id}`);
      }
      p.leave();
    }
  });

  await test('switching something to or from a place reads its connections again', async () => {
    for (const [from, to, again] of [['Person', 'Place', true], ['Place', 'Person', true], ['Person', 'Company', false]]) {
      const serve = journal(env.copy);
      let saved = from;
      const p = await boot(env, '/app/entities/?tab=connections#p3', {
        answers: (url, opts) => {
          const u = new URL(url, ORIGIN);
          if (u.pathname === '/app/entities/api/types') return { types: ['Person', 'Company', 'Project', 'Tool', 'Place'].map((name) => ({ name })) };
          if (u.pathname === '/app/entities/api/journal/entity/p3/cadence') return { last_seen: '20260501' };
          const answer = serve(url, opts);
          if (u.pathname === '/app/entities/api/journal/entity/p3' && answer) answer.entity.type = saved;
          return answer;
        },
      });
      const reads = p.reads('/app/entities/api/network').length;
      assert.ok(reads > 0);
      const spoke = () => Boolean(p.byId('journal-detail-indicators').querySelector('[data-entity-cadence]'));
      assert.strictEqual(spoke(), from === 'Person');
      p.byId('journal-tab-manage').click();
      await settle();
      p.byId('journal-detail-edit-type').value = to;
      p.doc.dispatch(p.byId('journal-detail-edit-form'), { type: 'submit' });
      await settle();
      saved = to;
      p.writes()[0].answer({ success: true, entity: { ...detail('p3').entity, type: to } });
      await settle();
      assert.strictEqual(p.reads('/app/entities/api/network').length > reads, again, `${from} to ${to}`);
      assert.strictEqual(spoke(), to === 'Person', 'when you last spoke or met is said of people alone');
      assert.strictEqual(p.byId('journal-tab-voice').hidden, to !== 'Person', 'only people have a voice');
      p.leave();
    }
  });

  await test('a type picked after coming back while a save is out is neither lost nor taken for saved', async () => {
    for (const next of ['Company', 'Person']) {
      const { back: { p }, now } = await backWhileOut(EDITORS['the name'], written(), (page) => { page.byId('journal-detail-edit-type').value = 'Project'; });
      const type = p.byId('journal-detail-edit-type');
      assert.deepStrictEqual([type.value, unfinished(p)], ['Project', true]);
      type.value = next;
      assert.strictEqual(unfinished(p), true, next);
      EDITORS['the name'].saved(now);
      now.type = 'Project';
      p.writes()[0].answer({ success: true, entity: { ...now, id: 'p3', name: WRITING, type: 'Project', aka: now.aka || [] } });
      await settle();
      assert.deepStrictEqual([type.value, unfinished(p), p.writes().length], [next, true, 1], next);
      p.leave();
    }
  });

  // Typed in another field of the form after the press, which the page doesn't hold.
  const SINCE = {
    'other names': [(p) => p.byId('journal-detail-edit-akas'), 'A, TYPED SINCE'],
    'the type': [(p) => p.byId('journal-detail-edit-type'), 'Company'],
  };
  await test('what is typed in the form after its save went isn\'t taken for saved on a return, whatever becomes of the save', async () => {
    for (const [name, [field, text]] of Object.entries(SINCE)) for (const answer of ['taken', 'refused', 'never']) for (const again of [false, true]) {
      const why = `${name}, ${answer}${again ? ', left once more' : ''}`;
      const typing = (p) => { field(p).value = text; p.doc.dispatch(field(p), { type: 'input' }); };
      const { back, now } = await backWhileOut(EDITORS['the name'], written(), undefined, typing);
      const { p } = back;
      assert.deepStrictEqual([field(p).value, EDITORS['the name'].field(p).value, unfinished(p)], [text, WRITING, true], why);
      if (answer === 'taken') EDITORS['the name'].saved(now);
      if (again) await back.again();
      if (answer === 'never') { for (let n = 0; n < 8; n += 1) { p.clock.advance(10000); await settle(); } }
      else await end(p, answer);
      for (let n = 0; n < 3; n += 1) { p.clock.advance(5000); await settle(); }
      if (again && answer !== 'never') await back.again();
      assert.deepStrictEqual([field(p).value, EDITORS['the name'].field(p).value, unfinished(p), p.writes().length], [text, WRITING, true, 1], why);
      const words = p.window.SolViews.current().ctx.kept.save().state.entity.words.map(({ now: one }) => one);
      assert.ok(words.includes(text), why);
      assert.strictEqual(words.includes(WRITING), answer !== 'taken', `${why}: the name`);
      p.leave();
    }
  });

  await test('the journal\'s own text, saved again while another save has no answer, stays the owner\'s until it is saved', async () => {
    for (const name of ['a note', 'a facet\'s context', 'the name', 'a description']) for (const away of [false, true]) {
      const why = `${name}${away ? ', left and back' : ''}`;
      const editor = EDITORS[name];
      const { options, now } = written();
      const p = await boot(env, `/app/entities/${editor.at}`, { ...options, place: {} });
      await editor.open(p);
      const had = editor.field(p).value;
      const write = (text) => { const field = editor.field(p); field.value = text; p.doc.dispatch(field, { type: 'input' }); };
      const wait = async (times) => { for (let n = 0; n < times; n += 1) { p.clock.advance(10000); await settle(); } };
      write(WRITING);
      p.holds.push((call) => call.method !== 'GET');
      await press(p, editor);
      await wait(8);
      write(had);
      assert.strictEqual(unfinished(p), true, `${why}: typed`);
      await press(p, editor);
      await wait(5);
      assert.deepStrictEqual([editor.field(p)?.value, unfinished(p), p.writes().length], [had, true, 1], `${why}: it didn't go`);
      if (away) {
        const { state, out } = p.window.SolViews.current().ctx.kept.save();
        const given = JSON.parse(JSON.stringify(state));
        p.leave();
        p.window.history.pushState({ solRoute: { id: 'back', owner: 'router' } }, '', `/app/entities/${editor.at}`);
        p.window.solPlaces = { ...p.window.solPlaces, arriving: () => given, arrivingOut: () => out };
        p.place();
        await p.mount();
        await settle();
        assert.deepStrictEqual([editor.field(p)?.value, unfinished(p)], [had, true], `${why}: back`);
      }
      editor.saved(now);
      p.writes()[0].answer({ success: true });
      await settle();
      await wait(2);
      await readAgain(p);
      assert.deepStrictEqual([editor.field(p)?.value, unfinished(p)], [had, true], `${why}: the other one landed`);
      p.leave();
    }
  });

  // A save whose answer is lost, then another page of the dashboard and back with nothing kept.
  const lostThen = async (editor, at) => {
    const { options, now } = written();
    const p = await boot(env, `/app/entities/${editor.at}`, { ...options, place: {} });
    const wait = async (times) => { for (let n = 0; n < times; n += 1) { p.clock.advance(10000); await settle(); } };
    const write = (field, text) => { field.value = text; p.doc.dispatch(field, { type: 'input' }); };
    await editor.open(p);
    const had = editor.field(p).value;
    write(editor.field(p), WRITING);
    let hold = true;
    p.holds.push((call) => hold && call.method !== 'GET');
    await press(p, editor);
    p.writes()[0].answer({ error: 'boom' }, 500);
    await settle();
    await wait(2);
    p.leave();
    p.window.history.pushState({ solRoute: { id: 'back', owner: 'router' } }, '', `/app/entities/${at}`);
    p.window.solPlaces = { ...p.window.solPlaces, arriving: () => null, arrivingOut: () => null };
    p.place();
    await p.mount();
    await settle();
    await wait(1);
    return { p, now, had, wait, write, answers: () => { hold = false; } };
  };

  await test('a field nobody typed in is no change on a later visit, though a save of it can still land', async () => {
    for (const name of ['a note', 'a facet\'s context', 'the name', 'a description']) {
      const editor = EDITORS[name];
      const { p } = await lostThen(editor, editor.at);
      if (!editor.field(p) || editor.cancel) await editor.open(p);
      await settle();
      assert.deepStrictEqual([unfinished(p), (p.window.SolViews.current().ctx.kept.save().state.entity?.words || []).length], [false, 0], name);
      p.leave();
    }
  });

  await test('a name nobody typed in follows the journal, and saving another field sends the name it has', async () => {
    for (const how of ['the lost one lands', 'another device renames']) {
      const editor = EDITORS['the name'];
      const { p, now, wait, write, answers } = await lostThen(editor, editor.at);
      if (how === 'the lost one lands') editor.saved(now);
      else now.name = 'Annika';
      await readAgain(p);
      await wait(1);
      assert.strictEqual(editor.field(p).value, now.name, `${how}: drawn`);
      write(p.byId('journal-detail-edit-akas'), 'Another');
      const before = p.writes().length;
      answers();
      await press(p, editor);
      await wait(1);
      for (let n = 0; n < 4 && p.q('.convey-question'); n += 1) { answerQuestion(p); await settle(); await wait(1); }
      assert.deepStrictEqual(p.writes().slice(before).map(({ body }) => body.name), [now.name], how);
      p.leave();
    }
  });

  await test('fields nobody typed in follow the journal while a save of the form they are in has no answer', async () => {
    const editor = EDITORS['the name'];
    const { options, now } = written();
    const p = await boot(env, `/app/entities/${editor.at}`, { ...options, place: {} });
    const wait = async (times) => { for (let n = 0; n < times; n += 1) { p.clock.advance(10000); await settle(); } };
    const write = (field, text) => { field.value = text; p.doc.dispatch(field, { type: 'input' }); };
    write(editor.field(p), WRITING);
    let hold = true;
    p.holds.push((call) => hold && call.method !== 'GET');
    await press(p, editor);
    p.writes()[0].answer({ error: 'boom' }, 500);
    await settle();
    await wait(2);
    for (const names of [['Bee'], ['Cee'], ['Dee']]) {
      now.aka = names;
      await readAgain(p);
      await wait(1);
      assert.strictEqual(p.byId('journal-detail-edit-akas').value, names[0]);
    }
    hold = false;
    const before = p.writes().length;
    await press(p, editor);
    await wait(1);
    for (let n = 0; n < 4 && p.q('.convey-question'); n += 1) { answerQuestion(p); await settle(); await wait(1); }
    const sent = p.writes().slice(before).map(({ body }) => JSON.stringify([body.name, body.aka]));
    assert.deepStrictEqual(sent, [JSON.stringify([WRITING, ['Dee']])]);
    p.leave();
  });

  await test('what a facet says about an entity is the same text on both pages that edit it', async () => {
    for (const [from, to] of [['a facet\'s context', 'a description'], ['a description', 'a facet\'s context']]) {
      const editor = EDITORS[to];
      const { p, write } = await lostThen(EDITORS[from], editor.at);
      await editor.open(p);
      const had = editor.field(p).value;
      write(editor.field(p), `${had}x`);
      write(editor.field(p), had);
      assert.strictEqual(unfinished(p), true, `${from}, then ${to}`);
      p.leave();
    }
  });

  await test('the journal\'s own text, typed on a return after a save whose answer was lost, is unsaved', async () => {
    for (const name of ['a note', 'a facet\'s context', 'the name', 'a description']) for (const how of ['lost', 'never answered', 'a second one waited']) {
      const why = `${name}, ${how}`;
      const editor = EDITORS[name];
      const { options } = written();
      const p = await boot(env, `/app/entities/${editor.at}`, { ...options, place: {} });
      await editor.open(p);
      const had = editor.field(p).value;
      const write = (text) => { const field = editor.field(p); field.value = text; p.doc.dispatch(field, { type: 'input' }); };
      const wait = async (times) => { for (let n = 0; n < times; n += 1) { p.clock.advance(10000); await settle(); } };
      write(WRITING);
      p.holds.push((call) => call.method !== 'GET');
      await press(p, editor);
      if (how === 'lost') { p.writes()[0].answer({ error: 'boom' }, 500); await settle(); }
      await wait(8);
      const mine = how === 'a second one waited' ? `${WRITING}, and more` : WRITING;
      if (mine !== WRITING) { write(mine); await press(p, editor); }
      const { state, out } = p.window.SolViews.current().ctx.kept.save();
      const given = JSON.parse(JSON.stringify(state));
      p.leave();
      p.window.history.pushState({ solRoute: { id: 'back', owner: 'router' } }, '', `/app/entities/${editor.at}`);
      p.window.solPlaces = { ...p.window.solPlaces, arriving: () => given, arrivingOut: () => out };
      p.place();
      await p.mount();
      await settle();
      await wait(8);
      assert.deepStrictEqual([editor.field(p)?.value, unfinished(p)], [mine, true], `${why}: back`);
      write(had);
      assert.strictEqual(unfinished(p), true, why);
      p.leave();
    }
  });

  await test('a field changed back after its save went is still a change on a return, and stays as the owner left it', async () => {
    for (const [name, editor] of [['the type', null], ['a note', EDITORS['a note']], ['a description', EDITORS['a description']]]) {
      const type = (p) => p.byId('journal-detail-edit-type');
      const field = editor ? editor.field : type;
      let had = 'Person';
      const { back, now } = await backWhileOut(editor || EDITORS['the name'], written(), (page) => { if (!editor) type(page).value = 'Project'; }, (page, was) => {
        if (editor) had = was;
        field(page).value = had;
        page.doc.dispatch(field(page), { type: 'input' });
      });
      const { p } = back;
      assert.deepStrictEqual([field(p)?.value, unfinished(p)], [had, true], name);
      if (editor) editor.saved(now);
      else { EDITORS['the name'].saved(now); now.type = 'Project'; }
      await end(p, 'taken');
      for (let n = 0; n < 3; n += 1) { p.clock.advance(5000); await settle(); }
      assert.deepStrictEqual([field(p)?.value, unfinished(p)], [had, true], `${name}: saved`);
      p.leave();
    }
  });

  await test('another facet picked after coming back while a save is out keeps the editor open', async () => {
    for (const [name, facets] of [['a new note', ['work', 'home']], ['adding to a facet', ['club', 'garden']]]) {
      const slot = name === 'a new note' ? 'journal-notes-composer' : 'journal-detail-facets';
      const journalOf = written();
      if (name === 'adding to a facet') journalOf.now.also = ['garden'];
      const { back: { p }, now } = await backWhileOut(EDITORS[name], journalOf);
      const select = () => p.byId(slot).querySelector(name === 'a new note' ? 'select' : '.facet-add-composer select');
      const other = facets.find((value) => value !== select().value);
      select().value = other;
      p.doc.dispatch(select(), { type: 'change' });
      assert.strictEqual(unfinished(p), true, name);
      EDITORS[name].saved(now);
      await end(p, 'taken');
      assert.deepStrictEqual([unfinished(p), EDITORS[name].field(p)?.value, select()?.value, p.writes().length], [true, WRITING, other, 1], name);
      p.leave();
    }
  });

  await test('the journal\'s own text typed again while a save of another is out takes that back, and isn\'t lost', async () => {
    for (const name of ['a note', 'a facet\'s context', 'the name', 'other names', 'a description']) for (const answer of ['taken', 'refused', 'unclear']) {
      const editor = EDITORS[name];
      const journalOf = written();
      const p = await boot(env, `/app/entities/${editor.at}`, journalOf.options);
      await editor.open(p);
      const first = editor.field(p).value;
      const write = (text) => { editor.field(p).value = text; p.doc.dispatch(editor.field(p), { type: 'input' }); };
      write(WRITING);
      p.holds.push((call) => call.method !== 'GET');
      await press(p, editor);
      write(first);
      assert.deepStrictEqual(stands(p), [true, null], name);
      const place = p.saved();
      const url = p.entries[p.index()].url;
      if (answer !== 'taken') {
        p.writes()[0].answer(...(answer === 'refused' ? no(name) : [{ error: 'boom' }, 500]));
        await settle();
        assert.deepStrictEqual(stands(p), [answer === 'unclear', null], `${name}: ${answer === 'unclear' ? 'it may have been made' : 'there is nothing to take back'}`);
        continue;
      }
      p.leave();
      editor.saved(journalOf.now);
      const back = await boot(env, url, { ...journalOf.options, place });
      assert.deepStrictEqual([editor.field(back)?.value, unfinished(back)], [first, true], `${name}: it is there to be saved`);
    }
  });

  await test('words typed in a note that was refused aren\'t on their way with the change that hides it', async () => {
    const { p } = await begin(EDITORS['a note']);
    p.holds.push((call) => call.method !== 'GET');
    await press(p, EDITORS['a note']);
    p.writes()[0].answer({ error: 'no', reason_code: 'missing_required_field' }, 400);
    await settle();
    const { length } = p.writes();
    p.q('[data-note-action="hide"]').click();
    await settle();
    assert.strictEqual(p.writes().length, length + 1, 'hiding it is on its way');
    const kept = p.window.SolViews.current().ctx.kept.save();
    assert.deepStrictEqual([kept.unfinished, p.window.SolWrites.standing(kept.out)], [true, null]);
  });

  for (const [name, editor] of Object.entries(EDITORS)) {
    await test(`words typed in ${name} are in it again, unsaved, and saving sends what it would have`, async () => {
      const stayed = await begin(editor);
      await press(stayed.p, editor);
      const sent = stayed.p.writes().map(({ url, method, body }) => ({ url, method, body }));
      assert.ok(sent.length && JSON.stringify(sent).includes(WRITING), 'the fixture\'s save sends the words');

      const { p, options } = await begin(editor);
      assert.strictEqual(unfinished(p), true);
      const placed = editor.field(p).dataset.place;
      const back = await comeBack(p, options);
      assert.strictEqual(editor.field(back)?.value, WRITING);
      assert.ok(placed && editor.field(back).dataset.place === placed, 'the shell finds the field again');
      assert.deepStrictEqual([wordsShown(back), back.writes()], [[], []]);
      if (editor.shown) assert.ok(back.byId('main-content').textContent.includes(editor.shown), 'the page has the journal\'s own text');
      assert.ok(back.doc.activeElement !== editor.field(back), 'the shell gives the keyboard back, not the editor');
      const twice = await comeBack(back, options);
      assert.strictEqual(editor.field(twice)?.value, WRITING, 'and after another trip');
      await press(twice, editor);
      assert.deepStrictEqual(twice.writes().map(({ url, method, body }) => ({ url, method, body })), sent);

      for (const page of [p, back, twice]) {
        page.window.fire({ type: 'pagehide' });
        assert.ok(!JSON.stringify([[...page.store], page.entries]).includes(WRITING), 'no words in storage or an address');
      }
    });

    await test(`words typed in ${name} say they are on their way while their save is out`, async () => {
      const { p } = await begin(editor);
      const out = () => p.window.SolWrites.standing(p.window.SolViews.current().ctx.kept.save().out) === 'going';
      assert.strictEqual(out(), false, 'only typed');
      p.holds.push((call) => call.method !== 'GET');
      await press(p, editor);
      assert.ok(p.writes().length, 'the save is out');
      assert.strictEqual(out(), name !== 'a note', 'the other copy of the note is still to go');
      editor.field(p).value = `${WRITING}, and more`;
      p.doc.dispatch(editor.field(p), { type: 'input' });
      assert.strictEqual(out(), false, 'more was typed since');
    });

    await test(`words typed in ${name}, left while their save is out, are unsaved for the page until the journal has all of it`, async () => {
      for (const answer of ['taken', 'refused']) {
        const { p } = await begin(editor, written(), WRITING, { place: {} });
        const { solPlaces } = p.window;
        solPlaces.start({ view: 'entities', entry: 'r1', at: 0 });
        solPlaces.drew('entities');
        p.holds.push((call) => call.method !== 'GET');
        await press(p, editor);
        const left = solPlaces.capture({ href: `/app/entities/${editor.at}`, entry: 'r1', at: 0 });
        p.leave();
        solPlaces.turn({ view: 'home', mode: 'push', intent: 'menu', left, entry: 'r2', at: 1 });
        assert.ok(solPlaces.risk({ whole: true }), 'it can still be refused');
        assert.strictEqual(p.writes().length, 1);
        p.writes()[0].answer(...(answer === 'taken' ? [{ success: true }] : [{ error: 'no', reason_code: 'missing_required_field' }, 400]));
        await settle();
        // The other copy of the note never went.
        const some = name === 'a note';
        assert.deepStrictEqual([p.writes().length, Boolean(solPlaces.risk({ whole: true }))], [1, some || answer === 'refused'], answer);
      }
    });

    await test(`words typed in ${name}, come back to while their save is out, are saved or not as if the owner had stayed, and never sent twice`, async () => {
      for (const answer of ['taken', 'refused', 'never']) {
        const { back, now } = await backWhileOut(editor);
        const { p } = back;
        assert.deepStrictEqual([editor.field(p)?.value, unfinished(p), editor.field(p).readOnly || false], [WRITING, true, false], `${answer}: nobody knows yet`);
        await press(p, editor);
        assert.strictEqual(p.writes().length, 1, `${answer}: not sent again`);
        // The other copy of the note never went, and only a press sends it.
        const some = name === 'a note';
        if (answer === 'taken' && !some) editor.saved(now);
        if (answer === 'never') {
          for (let n = 0; n < 7; n += 1) { p.clock.advance(10000); await settle(); }
        } else await end(p, answer, name);
        const saved = answer === 'taken' && !some;
        if (saved) assert.deepStrictEqual([unfinished(p), wordsShown(p)], [false, []], 'saved, and nothing is left to do');
        else assert.deepStrictEqual([unfinished(p), editor.field(p)?.value, Boolean(editor.save(p).disabled)], [true, WRITING, false], `${answer}: they are the owner's to save`);
        assert.strictEqual(p.writes().length, 1);
        p.leave();
      }
    });

    await test(`what else is typed in ${name} after coming back while its save is out stays, and is unsaved`, async () => {
      for (const answer of ['taken', 'refused']) for (const text of ['other words', 'what was there']) {
        const { back: { p }, now, had } = await backWhileOut(editor);
        const next = text === 'other words' ? text : had;
        const why = `${answer}, ${text}`;
        if (next) {
          const field = editor.field(p);
          field.value = next;
          p.doc.dispatch(field, { type: 'input' });
          assert.deepStrictEqual(stands(p), [true, null], why);
          if (answer === 'taken' && name !== 'a note') editor.saved(now);
          await end(p, answer, name);
          const shown = [...p.doc.querySelectorAll('textarea, input')].some((one) => one.value === next && !one.closest('[hidden]'));
          assert.deepStrictEqual([shown || wordsShown(p).some((box) => box.includes(next)), p.writes().length], [true, 1], why);
          // Taken back, and refused: there is nothing left to save.
          const nothing = answer === 'refused' && next === had;
          assert.strictEqual(unfinished(p), !nothing, why);
        }
        p.leave();
      }
    });

    if (editor.change) {
      await test(`words typed in ${name}, changed in the journal since, are shown and can only be discarded`, async () => {
        const { p, now, options } = await begin(editor);
        const place = p.saved();
        const placed = editor.field(p).dataset.place;
        p.leave();
        editor.change(now);
        const back = await boot(env, `/app/entities/${editor.at}`, { ...options, place });
        assert.strictEqual(wordsShown(back).length, 1);
        assert.ok(back.q(`[data-place="${placed}"]`) === back.q('.entity-kept-words'), 'the shell brings the owner to it');
        assert.ok(wordsShown(back)[0].includes(WRITING) && editor.field(back)?.value !== WRITING);
        assert.strictEqual(unfinished(back), true);
        const again = await comeBack(back, options);
        assert.strictEqual(wordsShown(again).length, 1, 'until they are discarded');
        again.q('.entity-kept-words button').click();
        focusIsSomewhere(again, name);
        assert.deepStrictEqual([wordsShown(again), unfinished(again), again.writes()], [[], false, []]);
        assert.deepStrictEqual(wordsShown(await comeBack(again, options)), []);
      });
    }

    // Clearing a note, a new note or a field that was empty leaves nothing to keep.
    if (editor.later) {
      await test(`clearing ${name} is there again, and a change in the journal since leaves nothing unsaved`, async () => {
        const { p, options } = await begin(editor, written(), '');
        assert.strictEqual(unfinished(p), true);
        const back = await comeBack(p, options);
        assert.deepStrictEqual([editor.field(back)?.value, wordsShown(back), unfinished(back)], ['', [], true]);

        const other = await begin(editor, written(), '');
        const place = other.p.saved();
        other.p.leave();
        editor.change(other.now);
        const changed = await boot(env, `/app/entities/${editor.at}`, { ...other.options, place });
        assert.deepStrictEqual([wordsShown(changed), unfinished(changed), changed.writes()], [[], false, []]);
        const drawn = editor.form ? editor.field(changed).value : changed.byId('main-content').textContent;
        assert.ok(editor.form ? drawn === editor.later : drawn.includes(editor.later), 'what the journal has is what shows');
      });
    }

    await test(`words sent from ${name} as the owner left are not unsaved once the journal has them`, async () => {
      const journalOf = written();
      journalOf.now.holds = () => true;
      const { p, now, options } = await begin(editor, journalOf);
      await press(p, editor);
      const place = p.saved();
      p.leave();
      editor.saved(now);
      now.holds = () => false;
      const back = await boot(env, `/app/entities/${editor.at}`, { ...options, place });
      assert.deepStrictEqual([wordsShown(back), unfinished(back)], [[], false]);
      if (!editor.form) assert.ok(!editor.field(back)?.isConnected || editor.field(back).value !== WRITING, 'no editor is open on them');
    });

    if (editor.cancel) {
      await test(`${name}: cancelled, or typed back to what it was, nothing is kept`, async () => {
        const { p } = await begin(editor);
        editor.cancel(p).click();
        assert.strictEqual(unfinished(p), false, 'cancelled');
        const typed = await begin(editor);
        const again = await boot(env, `/app/entities/${editor.at}`, typed.options);
        await editor.open(again);
        editor.field(typed.p).value = editor.field(again).value;
        assert.strictEqual(unfinished(typed.p), false, 'typed back');
      });
    }
  }

  await test('a note in more facets than it was opened in, a hidden person, a folder with someone else and one that has gone show the words', async () => {
    for (const [why, change] of [
      ['another copy', (now) => { now.copies = ['club:9', 'work:10', 'home:11']; now.facets = ['work', 'home', 'club']; }],
      ['hidden', (now) => { now.blocked = true; }],
      ['someone else', (now) => { now.entity_id = 'other'; }],
      ['gone', (now) => { now.gone = true; }],
    ]) {
      const { p, now, options } = await begin(EDITORS['a note']);
      const place = p.saved();
      p.leave();
      change(now);
      const back = await boot(env, '/app/entities/#p3', { ...options, place });
      assert.ok(wordsShown(back).length === 1 && wordsShown(back)[0].includes(WRITING), why);
      assert.ok(back.q('.entity-kept-words button').checkVisibility(), why);
      assert.deepStrictEqual(back.writes(), [], why);
      if (why === 'gone') continue;
      await readAgain(back);
      assert.deepStrictEqual([wordsShown(back).length, unfinished(back)], [1, true], `${why}, read again`);
    }
  });

  for (const [name, editor] of Object.entries(EDITORS)) {
    await test(`words typed in ${name} never open in an editor on someone else's page, however often the owner is back, and do on their own`, async () => {
      const { p, now, options } = await begin(editor);
      const place = p.saved();
      p.leave();
      now.entity_id = 'other';
      let back = await boot(env, `/app/entities/${editor.at}`, { ...options, place });
      for (const trip of ['first', 'second', 'third']) {
        assert.deepStrictEqual([wordsShown(back).length, unfinished(back)], [1, true], trip);
        assert.ok(wordsShown(back)[0].includes(WRITING), trip);
        assert.notStrictEqual(editor.field(back)?.value, WRITING, trip);
        back = await comeBack(back, options);
      }
      now.entity_id = 'p3';
      const theirs = await comeBack(back, options);
      assert.deepStrictEqual([wordsShown(theirs), editor.field(theirs)?.value], [[], WRITING]);
      assert.deepStrictEqual([back.writes(), theirs.writes()], [[], []]);
    });

    await test(`${name}: with someone else in the folder when the page is read again, the words are shown and in no editor`, async () => {
      for (const own of ['other', null]) {
        const { p, now } = await begin(editor);
        Object.assign(now, { entity_id: own, name: 'Bo' });
        editor.field(p).focus();
        await readAgain(p);
        assert.ok(p.doc.activeElement?.closest?.('#main-content'), `the keyboard is on the page: ${own}`);
        assert.strictEqual(p.byId(editor.at.includes('facet=') ? 'detail-name' : 'journal-detail-name').textContent, 'Bo');
        assert.deepStrictEqual([wordsShown(p).length, unfinished(p)], [1, true], String(own));
        assert.notStrictEqual(editor.field(p)?.value, WRITING);
        assert.deepStrictEqual(p.writes(), []);
        // Whatever can be pressed there is about the one who is there.
        if (editor.save(p)?.checkVisibility()) await press(p, editor);
        assert.ok(!JSON.stringify(p.writes()).includes(WRITING), String(own));
        assert.strictEqual(wordsShown(p).length, 1, String(own));
      }
    });

    await test(`${name}: on a record that has no id of its own, what is typed goes in no editor once the page is read again`, async () => {
      const journalOf = written();
      Object.assign(journalOf.now, { entity_id: null });
      if (name === 'a description') {
        // One without an id is in no facet, so its page there offers to attach it.
        const p = await boot(env, `/app/entities/${editor.at}`, journalOf.options);
        assert.ok(p.byId('entity-detail-view').classList.contains('needs-attachment') && p.byId('attach-description').checkVisibility());
        assert.strictEqual(editor.field(p), null);
        return;
      }
      for (const [how, again] of [
        ['in place', async (p) => { await readAgain(p); return p; }],
        ['after a trip', (p) => comeBack(p, journalOf.options)],
      ]) {
        let { p } = await begin(editor, journalOf);
        for (const _ of [0, 1, 2]) {
          p = await again(p);
          assert.deepStrictEqual([wordsShown(p).length, unfinished(p)], [1, true], how);
          assert.ok(wordsShown(p)[0].includes(WRITING), how);
          assert.notStrictEqual(editor.field(p)?.value, WRITING, how);
          assert.deepStrictEqual(p.writes(), [], how);
        }
      }
    });

    await test(`${name}: with the same person there when the page is read again, the words stay in their field and are sent for that person`, async () => {
      const { p } = await begin(editor);
      const field = editor.field(p);
      await readAgain(p);
      assert.ok(editor.field(p) === field && field.checkVisibility(), 'the same field');
      assert.deepStrictEqual([field.value, wordsShown(p), unfinished(p)], [WRITING, [], true]);
      await press(p, editor);
      const stayed = await begin(editor);
      await press(stayed.p, editor);
      const sent = (page) => page.writes().map(({ url, method, body }) => ({ url, method, body }));
      assert.ok(JSON.stringify(sent(p)).includes(WRITING));
      assert.deepStrictEqual(sent(p), sent(stayed.p));
    });
  }

  const description = EDITORS['a description'];
  await test('attached elsewhere while the owner was writing to attach it: the words go on in the description, or are shown beside one it has by now', async () => {
    for (const [context, opens] of [['', true], ['someone else wrote this', false]]) {
      const { p, now, options } = await begin(EDITORS.attaching);
      Object.assign(now, { attached: true, context });
      await readAgain(p);
      for (const again of [false, true]) {
        const page = again ? await comeBack(p, options) : p;
        assert.ok(!page.byId('attach-description').checkVisibility());
        assert.deepStrictEqual([description.field(page)?.value, wordsShown(page).length, unfinished(page)], opens ? [WRITING, 0, true] : [undefined, 1, true], context);
        assert.deepStrictEqual(page.writes(), []);
      }
    }
  });

  await test('taken out of the facet elsewhere while its description was being written: the words are shown, and are in the description again once it is back', async () => {
    const { p, now } = await begin(description);
    now.attached = false;
    await readAgain(p);
    assert.deepStrictEqual([description.field(p)?.value, p.byId('attach-description').value, wordsShown(p).length, unfinished(p)], [undefined, '', 1, true]);
    now.attached = true;
    await readAgain(p);
    assert.deepStrictEqual([description.field(p)?.value, wordsShown(p), unfinished(p)], [WRITING, [], true]);
  });

  await test('words about a facet that has no editor any more when the page is read again are shown, and go back to one that has', async () => {
    const context = EDITORS['a facet\'s context'];
    const adding = EDITORS['adding to a facet'];
    for (const [why, editor, change, undo] of [
      ['out of the facet', context, (now) => { now.facets = ['home']; now.copies = ['home:11']; }, (now) => { now.facets = ['work', 'home']; }],
      ['kept out of the facet it was for', adding, (now) => { now.facets = ['work', 'home', 'club']; now.out = ['club']; }, (now) => { now.facets = ['work', 'home']; }],
      ['a context, and hidden', context, (now) => { now.blocked = true; }, (now) => { now.blocked = false; }],
      ['an add, and hidden', adding, (now) => { now.blocked = true; }, (now) => { now.blocked = false; }],
    ]) {
      const { p, now } = await begin(editor);
      change(now);
      await readAgain(p);
      assert.deepStrictEqual([wordsShown(p).length, unfinished(p)], [1, true], why);
      assert.ok(wordsShown(p)[0].includes(WRITING) && !editor.field(p)?.checkVisibility(), why);
      undo(now);
      await readAgain(p);
      assert.deepStrictEqual([wordsShown(p), editor.field(p)?.value, unfinished(p)], [[], WRITING, true], why);
      assert.deepStrictEqual(p.writes(), [], why);
    }
  });

  // The owner goes on writing after they have pressed it.
  const MORE = `${WRITING}, AND MORE`;
  const facetPage = (url) => new URL(url, ORIGIN).pathname === '/app/entities/api/work/entity/p3';
  const attachOut = async () => {
    const journalOf = written();
    const { answers } = journalOf.options;
    const state = { unread: false };
    journalOf.options.answers = (url, opts) => (state.unread && facetPage(url) ? new Response(JSON.stringify({ error: 'no' }), { status: 500 }) : answers(url, opts));
    const begun = await begin(EDITORS.attaching, journalOf);
    begun.p.holds.push((call) => call.method === 'POST');
    await press(begun.p, EDITORS.attaching);
    const out = begun.p.calls.find((call) => call.method === 'POST');
    begun.p.holds.length = 0;
    Object.assign(begun.now, { attached: true, context: WRITING });
    return { ...begun, state, lands: async () => { out.answer({ success: true }); await settle(); } };
  };

  await test('what is typed after attaching was pressed is in its field until the page can be read, also over a trip away, and then in the description', async () => {
    const field = (p) => p.byId('attach-description');
    const failed = await attachOut();
    failed.state.unread = true;
    field(failed.p).value = MORE;
    await failed.lands();
    assert.ok(field(failed.p).checkVisibility());
    assert.deepStrictEqual([field(failed.p).value, wordsShown(failed.p), unfinished(failed.p)], [MORE, [], true]);
    failed.state.unread = false;
    failed.p.q('#detail-error-slot .surface-state-retry').click();
    await settle();
    assert.deepStrictEqual([description.field(failed.p)?.value, field(failed.p).checkVisibility(), wordsShown(failed.p), unfinished(failed.p)], [MORE, false, [], true]);

    for (const unread of [true, false]) {
      const away = await attachOut();
      if (unread) away.state.unread = true;
      else away.p.holds.push((call) => call.method === 'GET' && facetPage(call.url));
      await away.lands();
      field(away.p).value = MORE;
      const place = away.p.saved();
      away.p.leave();
      away.state.unread = false;
      const back = await boot(env, '/app/entities/?facet=work#p3', { ...away.options, place });
      assert.deepStrictEqual([description.field(back)?.value, wordsShown(back), unfinished(back)], [MORE, [], true], String(unread));
      description.save(back).click();
      await settle();
      assert.deepStrictEqual(back.writes().map(({ body }) => body.description), [MORE]);
    }

    const same = await attachOut();
    await same.lands();
    assert.deepStrictEqual([description.field(same.p)?.value, wordsShown(same.p), unfinished(same.p)], [undefined, [], false], 'nothing more was typed');
  });

  await test('someone else in the folder right after the attach: only what was typed since is shown, and is in no field of theirs', async () => {
    for (const [typed, left] of [[MORE, 1], [WRITING, 0]]) {
      const { p, now, lands } = await attachOut();
      p.byId('attach-description').value = typed;
      Object.assign(now, { entity_id: 'other', name: 'Bo' });
      await lands();
      assert.strictEqual(p.byId('detail-name').textContent, 'Bo');
      assert.deepStrictEqual([wordsShown(p).length, unfinished(p), p.byId('attach-description').value, description.field(p)?.value], [left, Boolean(left), '', undefined]);
      assert.strictEqual(p.byId('attach-entity-btn').disabled, false);
    }
  });

  await test('a name being written for someone who is hidden by now is shown, not left in a form that takes nothing', async () => {
    const editor = EDITORS['the name'];
    const typed = await begin(editor);
    typed.now.blocked = true;
    typed.p.lock();
    typed.p.unlock();
    await settle();
    const left = await begin(editor);
    const place = left.p.saved();
    left.p.leave();
    left.now.blocked = true;
    const back = await boot(env, `/app/entities/${editor.at}`, { ...left.options, place });
    const again = { ...left.options, place: back.saved() };
    for (const p of [typed.p, back, await boot(env, `/app/entities/${editor.at}`, again)]) {
      assert.deepStrictEqual([wordsShown(p).length, editor.field(p).value, unfinished(p)], [1, 'Ana', true]);
      p.q('.entity-kept-words button').click();
      assert.deepStrictEqual([wordsShown(p), unfinished(p), p.writes()], [[], false, []]);
    }
  });

  await test('a new note that was saved as the owner left is looked for in its own facet, and is not offered again', async () => {
    const editor = EDITORS['a new note'];
    const journalOf = written();
    journalOf.now.holds = () => true;
    const { p, now, options } = await begin(editor, journalOf);
    await press(p, editor);
    const place = p.saved();
    p.leave();
    editor.saved(now);
    now.onlyIn = 'work';
    now.holds = () => false;
    const back = await boot(env, '/app/entities/#p3', { ...options, place });
    assert.deepStrictEqual([wordsShown(back), editor.field(back)?.value, unfinished(back)], [[], undefined, false]);

    // Until that can be read the words are shown, with nothing to add them by.
    const inFacet = (url) => { const u = new URL(url, ORIGIN); return u.pathname.endsWith('/p3/observations') && u.searchParams.get('facet') === 'work'; };
    const answers = (url, opts) => (now.unread && inFacet(url) ? new Response(JSON.stringify({ error: 'no' }), { status: 500 }) : options.answers(url, opts));
    now.unread = true;
    const unsure = await boot(env, '/app/entities/#p3', { ...options, answers, place });
    assert.deepStrictEqual([wordsShown(unsure).length, editor.field(unsure)?.value, unfinished(unsure)], [1, undefined, true]);
    now.unread = false;
    const sure = await comeBack(unsure, { ...options, answers });
    assert.deepStrictEqual([wordsShown(sure), editor.field(sure)?.value, unfinished(sure)], [[], undefined, false]);
  });

  await test('what was typed after a save went out is there again, on what that save made', async () => {
    const editor = EDITORS['a note'];
    const journalOf = written();
    journalOf.now.holds = () => true;
    const { p, now, options } = await begin(editor, journalOf);
    await press(p, editor);
    editor.field(p).value = `${WRITING} AND MORE`;
    p.doc.dispatch(editor.field(p), { type: 'input' });
    assert.strictEqual(unfinished(p), true);
    const place = p.saved();
    p.leave();
    editor.saved(now);
    now.holds = () => false;
    const back = await boot(env, '/app/entities/#p3', { ...options, place });
    assert.deepStrictEqual([wordsShown(back), editor.field(back)?.value, unfinished(back)], [[], `${WRITING} AND MORE`, true]);
  });

  // The shell asks once the browser is still.
  const turn = async (p) => {
    for (const _ of [0, 1]) {
      p.clock.advance(1);
      await settle();
    }
  };

  // The page goes elsewhere once the journal has answered, and the owner writes meanwhile.
  await test('what is typed while a merge, a hide or a detach is out comes along when it lands', async () => {
    const CHANGES = {
      merge: { editor: 'a note', at: '#p1', start: async (p) => {
        p.type('journal-detail-merge-target', 'Person 1');
        p.clock.advance(400);
        await settle();
        p.byId('journal-detail-merge-results').querySelectorAll('button').find((b) => /Person 1/.test(b.textContent)).click();
        p.byId('journal-detail-merge-btn').click();
        await settle();
        p.byId('journal-detail-merge-preview').querySelector('button').click();
        answerQuestion(p);
      }, sent: (call) => call.body?.commit === true, answer: { merge_id: 'm1' } },
      hide: { editor: 'a note', at: '#p3', start: async (p) => p.byId('journal-detail-block-btn').click(), sent: (call) => call.url.includes('/block'), answer: { facets_detached: 0 }, lands: (now) => { now.blocked = true; } },
      detach: { editor: 'a description', at: '#p3', start: async (p) => {
        p.byId('detail-detach-btn').click();
        p.byId('confirmDetachBtn').click();
      }, sent: (call) => call.method === 'DELETE' || /detach/.test(call.url), answer: { success: true }, lands: (now) => { now.facets = ['home']; now.copies = ['home:11']; } },
    };
    for (const [change, { editor: which, at, start, sent, answer, lands }] of Object.entries(CHANGES)) {
      const editor = EDITORS[which];
      const { now, options } = written();
      const answers = (url, opts) => (String(url).endsWith('/merge') && !JSON.parse(opts.body).commit ? { aliases_added: 0, emails_added: 0 } : options.answers(url, opts));
      const p = await boot(env, `/app/entities/${editor.at}`, { ...options, answers });
      p.holds.push(sent);
      await start(p);
      await settle();
      const call = p.calls.find(sent);
      assert.ok(call, `${change} is out`);
      await editor.open(p);
      editor.field(p).focus();
      editor.field(p).value = WRITING;
      lands?.(now);
      p.holds.length = 0;
      call.answer(answer);
      await settle();
      assert.deepStrictEqual([p.location.hash, p.location.search], [at, ''], change);
      assert.ok(wordsShown(p).length === 1 && wordsShown(p)[0].includes(WRITING), `${change}: the words are shown`);
      // The facet's page keeps its field, out of sight, until it is opened again.
      const field = editor.field(p);
      assert.deepStrictEqual([unfinished(p), Boolean(field?.checkVisibility() && field.value === WRITING)], [true, false], change);
      focusIsSomewhere(p, change);
    }
  });

  await test('the other ways off a page being written on ask first too', async () => {
    const steps = {
      'the group of names that look like ids': [EDITORS['the name'], (p) => p.q('.entity-hero-banner .journal-tidy-link').click()],
      'the page for every facet': [EDITORS['a description'], (p) => p.q('[data-entities-action="all-facets"]').click()],
    };
    for (const [step, [editor, go]] of Object.entries(steps)) {
      const journalOf = written();
      journalOf.now.idLike = true;
      const { p } = await begin(editor, journalOf);
      const from = p.location.href;
      go(p);
      await turn(p);
      assert.ok(p.q('.convey-question'), `${step} asks`);
      answerQuestion(p, null);
      await turn(p);
      assert.deepStrictEqual([p.location.href, editor.field(p)?.value], [from, WRITING], `${step}: no stays`);
      go(p);
      await turn(p);
      answerQuestion(p);
      await turn(p);
      assert.notStrictEqual(p.location.href, from, `${step}: yes goes`);
      assert.strictEqual(unfinished(p), false, step);
    }
  });

  await test('a first read that fails keeps the words, and trying again opens the editor', async () => {
    const { p, now, options } = await begin(EDITORS['a note']);
    const place = p.saved();
    p.leave();
    now.gone = true;
    const back = await boot(env, '/app/entities/#p3', { ...options, place });
    now.gone = false;
    back.byId('journal-detail-error-slot').querySelector('.surface-state-retry').click();
    await settle();
    assert.deepStrictEqual([wordsShown(back), EDITORS['a note'].field(back)?.value], [[], WRITING]);
  });

  await test('words whose save is refused once the owner is at somebody else are in the notice', async () => {
    for (const [name, editor] of Object.entries(EDITORS)) {
      const { p } = await begin(editor);
      p.holds.push((call) => call.method !== 'GET');
      await press(p, editor);
      const link = p.doc.createElement('a');
      link.href = '/app/entities/#p4';
      p.main.append(link);
      link.click();
      await turn(p);
      assert.deepStrictEqual([Boolean(p.q('.convey-question')), p.location.hash], [false, '#p4'], `${name}: on its way`);
      const { length } = p.notices;
      p.writes()[0].answer({ error: 'no', reason_code: 'missing_required_field' }, 400);
      await settle();
      assert.ok(p.notices.length === length + 1 && JSON.stringify(p.notices.at(-1)).includes(WRITING), `${name}: ${JSON.stringify(p.notices.at(-1))}`);
      p.leave();
    }
  });

  await test('a step inside entities that would lose what is typed asks first', async () => {
    const editor = EDITORS['a note'];
    const steps = {
      list: (p) => p.q('#journal-entity-detail-view [data-entities-action="list"]').click(),
      'a link to someone': (p) => {
        const link = p.doc.createElement('a');
        link.href = '/app/entities/#p4';
        p.main.append(link);
        link.click();
      },
      back: (p) => p.window.history.back(),
    };
    for (const [step, go] of Object.entries(steps)) {
      const { p } = await begin(editor);
      // An entry of the view's own to go back to.
      if (step === 'back') {
        p.entries.unshift({ url: `${ORIGIN}/app/entities/`, state: { solRoute: { id: 'e-before', owner: 'router', at: -1 } } });
        p.window.history.go(1);
        await settle();
        if (!editor.field(p)) {
          await editor.open(p);
          editor.field(p).value = WRITING;
        }
      }
      go(p);
      await turn(p);
      assert.ok(p.q('.convey-question'), `${step} asks`);
      answerQuestion(p, null);
      await turn(p);
      assert.deepStrictEqual([p.location.hash, editor.field(p)?.value], ['#p3', WRITING], `${step}: no stays`);
      go(p);
      await turn(p);
      answerQuestion(p);
      await turn(p);
      assert.notStrictEqual(p.location.hash, '#p3', `${step}: yes goes`);
      assert.strictEqual(unfinished(p), false, step);
    }
    // Nothing typed, or only what is on its way: no question.
    const plain = await boot(env, '/app/entities/#p3', written().options);
    steps.list(plain);
    await turn(plain);
    assert.ok(!plain.q('.convey-question') && !plain.location.hash);
    const journalOf = written();
    journalOf.now.holds = () => true;
    const saving = await begin(editor, journalOf);
    await press(saving.p, editor);
    steps.list(saving.p);
    await turn(saving.p);
    assert.ok(!saving.p.q('.convey-question') && !saving.p.location.hash, 'a save on its way');
  });

  await test('a page still opening is given up before typed words are asked about, and never when nothing is', async () => {
    const editor = EDITORS['a note'];
    for (const [mode, typed, given] of [['push', true, ['cancelled']], ['pop', true, []], ['push', false, []]]) {
      const why = `${mode}, ${typed ? 'words' : 'none'}`;
      const p = typed ? (await begin(editor)).p : await boot(env, '/app/entities/#p3', written().options);
      const ended = [];
      const { current } = p.window.solMoves || {};
      p.window.solMoves = { ...p.window.solMoves, current: () => (ended.length ? null : { asked: true, committed: false, mode, end: (how) => ended.push(how) }) };
      p.q('#journal-entity-detail-view [data-entities-action="list"]').click();
      assert.deepStrictEqual([ended, Boolean(p.q('.convey-question'))], [given, false], `${why}: before the question`);
      p.window.solMoves.current = current || (() => null);
      await turn(p);
      assert.strictEqual(Boolean(p.q('.convey-question')), typed, why);
      if (!typed) continue;
      answerQuestion(p, null);
      await turn(p);
      assert.deepStrictEqual([p.location.hash, editor.field(p)?.value], ['#p3', WRITING], `${why}: no stays`);
    }
  });

  await test('what is typed while a back waits for the journal is asked about before the page turns', async () => {
    const editor = EDITORS['a note'];
    for (const first of ['', WRITING]) for (const yes of [false, true]) {
      const p = await boot(env, '/app/entities/', written().options);
      listRows(p)[3].click();
      await settle();
      await editor.open(p);
      const type = (text) => { editor.field(p).value = text; p.doc.dispatch(editor.field(p), { type: 'input' }); };
      if (first) type(first);
      const waiting = [];
      const say = async () => { waiting.splice(0).forEach((resolve) => resolve('same')); await turn(p); };
      p.window.solDashboardLock = { sameJournal: () => new Promise((resolve) => { waiting.push(resolve); }) };
      p.window.history.back();
      await turn(p);
      if (first) {
        answerQuestion(p);
        await turn(p);
      }
      assert.deepStrictEqual([Boolean(p.q('.convey-question')), waiting.length, Boolean(editor.field(p))], [false, 1, true], 'the page stays up until the journal has said');
      const last = `${first} and more`;
      type(last);
      await say();
      assert.ok(p.q('.convey-question'), 'asked about what came since');
      answerQuestion(p, yes ? undefined : null);
      await turn(p);
      await say();
      assert.ok(!p.q('.convey-question'), 'and only once');
      if (yes) assert.deepStrictEqual([p.location.hash, p.visible('journal-entities-view'), unfinished(p)], ['', true, false]);
      else assert.deepStrictEqual([p.location.hash, editor.field(p)?.value, unfinished(p)], ['#p3', last, true]);
      assert.strictEqual(p.writes().length, 0);
    }
  });

  await test('a link to one recording opens as a look, and one to a day is a link', async () => {
    const serve = journal(copy);
    const looked = [];
    const options = { looks: { moment: ({ href }) => looked.push(href) }, answers: (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname === '/app/entities/api/network') return { resolved: 'p3', neighbors: [], reference_day: '20261101' };
      if (u.pathname === '/app/entities/api/history') {
        return { total: 2, peer_id: 'me', evidence: [
          { day: '20261101', kind: 'spoke-with', source: 'speaker', anchor: '20261101/talk/082000_720' },
          { day: '20261030', kind: 'attended-with', source: 'participation', anchor: 'call_073000_240' },
        ] };
      }
      return serve(url, opts);
    } };
    const p = await boot(env, '/app/entities/?tab=connections#p3', options);
    p.byId('journal-detail-connections').querySelector('.entity-conn-with-you-toggle').click();
    await settle();
    const [recording, day] = p.byId('journal-detail-connections').querySelectorAll('a.entity-conn-evidence-date');
    const places = [recording, day].map((link) => link.closest('[data-place]').dataset.place);
    assert.ok(new Set(places).size === 2 && places.every((place) => p.doc.querySelectorAll('[data-place]').filter((row) => row.dataset.place === place).length === 1), 'each has a place of its own to be found by');
    assert.deepStrictEqual([recording, day].map((link) => link.getAttribute('aria-haspopup')), ['dialog', null]);
    recording.click({ ctrlKey: true });
    assert.deepStrictEqual(looked, [], 'a press for a new tab is the browser\'s');
    recording.click();
    assert.deepStrictEqual(looked, ['/app/memories/20261101?stream=talk#082000_720']);
    assert.ok(p.byId('journal-detail-connections').isConnected && p.location.hash === '#p3', 'the page stays');
  });

  return cases;
};

Object.assign(module.exports, { makePage, pageEnv, settle, journal, detail, boot, settleChangeAlone, followChangeAlone, chosenSource, ORIGIN });
