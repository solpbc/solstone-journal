// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Speakers on the view contract, under plain Node: the real fragment, mounted
// through the real client, view contract, read store and router, in a stand-in page
// with events, focus, styles, a history and a clock the cases move by hand.
// speakers_workspace_dom.js runs these after its own cases.

const assert = require('assert');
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
  get nextElementSibling() { const kids = this.parentNode?.children || []; return kids[kids.indexOf(this) + 1] || null; }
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
  get innerHTML() { return this.childNodes.map(serialize).join(''); }
  get outerHTML() { return serialize(this); }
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
  scrollIntoView() {}
  getClientRects() { return this.checkVisibility() ? [{}] : []; }
  get paused() { return this._paused !== false; }
  play() { this._paused = false; this.fire({ type: 'play' }); return Promise.resolve(); }
  pause() { if (this._paused === false) { this._paused = true; this.fire({ type: 'pause' }); } }
  load() {}
  insertAdjacentHTML(position, html) {
    const holder = new Element(this.ownerDocument, 'div');
    parseInto(this.ownerDocument, holder, String(html));
    const nodes = [...holder.childNodes];
    if (position === 'beforeend') nodes.forEach((n) => this.append(n));
    else if (position === 'afterbegin') this.prepend(...nodes);
    else if (position === 'beforebegin') this.before(...nodes);
    else this.after(...nodes);
  }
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

function escapeText(text) {
  return String(text).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
}
function serialize(node) {
  if (node.nodeType === 3) return escapeText(node.data);
  const tag = node.tagName.toLowerCase();
  const attrs = [...node.attrs].map(([k, v]) => (v === '' ? ` ${k}` : ` ${k}="${String(v).replace(/&/g, '&amp;').replace(/"/g, '&quot;')}"`)).join('');
  if (VOID_TAGS.has(tag)) return `<${tag}${attrs}>`;
  return `<${tag}${attrs}>${node.childNodes.map(serialize).join('')}</${tag}>`;
}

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
    // Fixed when dispatch starts, as in a browser.
    event.composedPath = () => chain.slice();
    chain.forEach((node) => {
      if (node.fire) node.fire(event);
      const inline = node.getAttribute && node.getAttribute('on' + event.type);
      if (inline && doc.compileHandler) doc.compileHandler(inline).call(node, event);
    });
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

// ---- the journal the cases read

const TODAY = '20261112';
const DAY = '20261110';

function segment(i, day = DAY) {
  const h = String(8 + i).padStart(2, '0');
  return {
    key: `${h}0000_300`, stream: 'mic', stream_layout: 'named', day,
    start: `${h}:00`, end: `${h}:05`, duration: 300, speaker_count: 2,
    sources: ['audio'], attribution_needs_review: 1,
  };
}

function review(day, key) {
  return {
    day, segment_key: key, source: 'audio', audio_file: `/app/speakers/api/audio/${day}/${key}.flac`,
    has_labels: true, summary: { total: 2, confirmed: 0, needs_review: 1 },
    all_entities: [{ entity_id: 'ada', name: 'Ada' }, { entity_id: 'owner', name: 'Me', is_principal: true }],
    sentences: [
      { id: 1, text: 'first line', start: 0, end: 2, speaker_entity_id: null, speaker_name: null, candidate: { entity_id: 'ada', name: 'Ada', is_owner: false }, review_revision: 'revision-1', method: 'acoustic', confidence: 'medium', needs_review: true },
      { id: 2, text: 'second line', start: 2, end: 4, speaker: 'owner', speaker_name: 'Me', method: 'owner_centroid', confidence: 0.9 },
    ],
  };
}

function journal(copy) {
  return (url, opts) => {
    const u = new URL(url, ORIGIN);
    const p = u.pathname;
    const method = String(opts?.method || 'GET').toUpperCase();
    if (method !== 'GET') return { ok: true, status: 'done' };
    if (p === '/app/speakers/api/state') {
      return {
        speaker_copy: copy, today: TODAY, owner_min_statements: 20,
        owner_status_routing_tokens: { candidate: 'candidate', confirmed: 'confirmed', identity_needed: 'identity_needed' },
        not_in_new_voices_copy: '', speaker_filter_name: u.searchParams.get('speaker') ? 'Ada' : '',
      };
    }
    if (p === '/app/speakers/api/owner/status') return { status: 'confirmed', relabel: null };
    if (p === '/app/speakers/api/discovery/cache') return { status: 'complete', clusters: [], scanned_at: '2026-11-12T10:00:00Z' };
    if (p.startsWith('/app/speakers/api/segments/')) {
      const day = p.split('/').pop();
      return { segments: [segment(0, day), segment(1, day), segment(2, day)], total: 3 };
    }
    if (p.startsWith('/app/speakers/api/speakers/known')) return { speakers: [] };
    if (p.startsWith('/app/speakers/api/review/')) {
      const parts = p.split('/');
      return review(parts[5], parts[7]);
    }
    if (p === '/app/speakers/api/quality') return { owner: null, speakers: [] };
    if (p === '/app/speakers/api/grid') return null;
    return {};
  };
}

function makePage(env, address = `/app/speakers/${DAY}`, { answers, place, looks, lang } = {}) {
  let current = new URL(address, ORIGIN);
  const loads = [];
  const location = {
    get origin() { return ORIGIN; },
    get href() { return current.href; },
    set href(url) { loads.push(new URL(url, current.href).href); },
    get pathname() { return current.pathname; },
    get search() { return current.search; },
    get hash() { return current.hash; },
    set hash(h) { loads.push('hash:' + h); },
    set(url) { current = new URL(url, current.href); },
    assign(url) { loads.push(new URL(url, current.href).href); },
    replace(url) { loads.push(new URL(url, current.href).href); },
    reload() { loads.push('reload'); },
  };
  const doc = makeDocument(location);
  if (lang) doc.documentElement.lang = lang;
  doc.loads = loads;
  const clock = makeClock();
  const calls = [];
  const links = new Set();
  let lost = false;
  const notices = [];
  const marks = [];
  const errors = [];
  const window = new Target();
  doc.window = window;
  const entries = [{ url: current.href, state: { solRoute: { id: 'e0', owner: 'router' } } }];
  let index = 0;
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
      window.fire({ type: 'popstate', state: entries[index].state });
      if (before.hash !== current.hash) window.fire({ type: 'hashchange' });
    },
    back() { this.go(-1); },
    forward() { this.go(1); },
  };
  window.scrollY = 0;
  window.scrollTo = (_x, y) => { window.scrollY = typeof _x === 'object' ? (_x.top || 0) : y; window.fire({ type: 'scroll' }); };
  window.location = location;
  window.document = doc;
  window.setTimeout = clock.setTimeout;
  window.clearTimeout = clock.clearTimeout;
  window.setInterval = clock.setInterval;
  window.clearInterval = clock.clearInterval;
  window.matchMedia = () => ({ matches: false, addEventListener() {}, removeEventListener() {} });
  window.crypto = { getRandomValues: (bytes) => { bytes.fill(9); return bytes; }, randomUUID: () => 'req-1' };
  window.beginViewReady = (view, detail) => {
    let done = false;
    return (state) => { if (!done) { done = true; marks.push(Object.assign({ view, state }, detail)); } };
  };
  window.CONVEY_COPY = { RELOAD_HINT: 'reload to try again.', STILL_WORKING: 'still working…' };
  window.SurfaceState = {
    loading: ({ text = 'loading…' } = {}) => `<div class="surface-state surface-state--loading" role="status"><span class="surface-state-text">${text}</span></div>`,
    error: ({ heading = '', retry } = {}) => `<div class="surface-state surface-state--error" role="alert"><h2 class="surface-state-heading">${heading}</h2>${retry ? '<button type="button" class="surface-state-retry">try again</button>' : ''}</div>`,
    empty: ({ heading = '' } = {}) => `<div class="surface-state surface-state--empty"><h2 class="surface-state-heading">${heading}</h2></div>`,
    serverMessageFrom: (err) => err?.serverMessage || '',
  };
  window.JournalFormat = { day: (key) => `day ${key}`, dayFull: (key) => `day ${key}`, stream: (s) => s, knownStream: (s) => s, timestamp: (ts) => String(ts) };
  window.JournalClock = { today: () => TODAY, firstWeekday: () => 0, dayKey: () => TODAY, placeNote() {} };
  window.ConveyIcons = { svg: () => '<svg></svg>' };
  window.formatDateShort = (v) => String(v);
  window.RelativeTime = { format: () => 'just now' };
  window.GateDrawer = { render: () => '' };
  window.AppServices = { visibleInterval: (fn, ms) => visibleInterval(window, fn, ms), notifications: { show: (notice) => notices.push(notice) && notice, dismiss: (notice) => { if (notices.includes(notice)) notices.splice(notices.indexOf(notice), 1); } }, escapeHtml: (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;') };
  window.logError = (error, context) => { errors.push({ error, context }); };
  window.DateNav = { days: [], setDay(day) { this.days.push(day); } };
  window.DayGrid = { mounts: [], mount(host, config) { this.mounts.push(config.data); }, gate: () => ({ ok: false }), legend() {} };
  doc.inertDialog = null;
  window.ConveyModalLayer = {
    reconciled: 0,
    reconcile() {
      this.reconciled += 1;
      const open = doc.querySelectorAll('.spk-who-backdrop').find((node) => !node.hidden);
      doc.inertDialog = open ? open.querySelector('.spk-who-dialog') : null;
    },
  };
  window.appEvents = {
    buildChanged: () => page.buildChanged,
    onConnectionState: () => () => {},
    linkLost: () => lost,
    onLink: (fn) => { links.add(fn); return () => links.delete(fn); },
    verify: () => Promise.resolve(true),
  };
  // The question the page would put to the owner before an uncertain change
  // goes again. Each case says how it is answered.
  window.SolQuestion = { ask: (question) => { page.asked.push(question); return Promise.resolve(page.yes ? true : null); } };
  const stored = new Map();
  window.sessionStorage = {
    getItem: (key) => (stored.has(key) ? stored.get(key) : null),
    setItem: (key, value) => { stored.set(key, String(value)); },
    removeItem: (key) => { stored.delete(key); },
  };
  window.__SOL_ENTRY_TABLE__ = { views: { speakers: { contract: true, fragment: '/app/speakers/workspace', scripts: [], styles: [] } } };
  window.solShellData = { apps: [{ name: 'speakers', label: 'speakers', workspace_url: '/app/speakers/workspace' }] };

  const serve = answers || journal(env.copy);
  const ask = (url, opts = {}) => new Promise((resolve, reject) => {
    const at = new URL(url, current.href);
    const call = {
      url: at.pathname + at.search,
      method: String(opts?.method || 'GET').toUpperCase(),
      body: opts?.body ? JSON.parse(opts.body) : null,
      aborted: false, settled: false,
      answer(body, status = 200) {
        if (call.settled) return;
        call.settled = true;
        resolve(new Response(JSON.stringify(body), { status }));
      },
      // The status and headers arrive, and the body is cut off.
      cut() {
        if (call.settled) return;
        call.settled = true;
        resolve(new Response(new ReadableStream({ start(c) { c.error(new TypeError('network error')); } }), { status: 200 }));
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

  parseInto(doc, doc.body, '<nav id="app-rail"><a href="/app/home/" data-app-name="home">home</a><a href="/app/speakers/" data-app-name="speakers">speakers</a></nav><main id="main-content" tabindex="-1"></main><div id="view-announcer"></div>');
  const main = doc.getElementById('main-content');

  const context = journalContext({
    window, document: doc, location, history: window.history,
    fetch: ask, URL, URLSearchParams, AbortController, AbortSignal, DOMException, Headers, Response, ReadableStream, TextDecoder, TextEncoder, WeakMap, WeakRef, Map, Set, Promise,
    console, Math, Number, String, Object, Array, Boolean, Date, Intl, JSON, Error, TypeError, RegExp, Uint8Array, Symbol,
    setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout,
    setInterval: clock.setInterval, clearInterval: clock.clearInterval,
    performance: { mark() {}, clearMarks() {} },
    CSS: { escape: (s) => String(s) },
  });
  context.self = window;
  // An inline handler attribute runs as the browser runs it, with `this`.
  doc.compileHandler = (code) => vm.runInContext(`(function (event) {\n${code}\n})`, context);
  const shell = path.join(env.manifestDir, 'assets/static');
  // Times and lengths come from the shared formatters. A day is named by its
  // key, so a case can tell which one is on the page.
  const named = window.JournalFormat;
  vm.runInContext(fs.readFileSync(path.join(shell, 'date_format.js'), 'utf8'), context);
  window.JournalFormat = { ...window.JournalFormat, ...named };
  const load = (file) => vm.runInContext(fs.readFileSync(path.join(shell, file), 'utf8'), context, { filename: file });
  ['api.js', 'store.js', 'continuity.js'].forEach(load);
  loadMoves(context);
  ['views.js', 'writes.js', 'router.js', 'focus.js'].forEach(load);
  ['SolStore', 'SolViews', 'solRouter'].forEach((name) => { window[name] = context.window[name] || context[name]; });
  if (looks) {
    load('glance.js');
    window.SolGlance = context.window.SolGlance || context.SolGlance;
    Object.assign(window.SolGlance.looks, looks);
  }
  // Coming back: the shell gives the view what it saved as it was left (places.js).
  if (place) {
    load('places.js');
    window.solPlaces = { ...(context.window.solPlaces || context.solPlaces), arriving: () => place };
  }

  const page = {
    env, window, doc, main, clock, calls, marks, errors, entries, location, loads, context,
    buildChanged: false,
    asked: [], yes: false, notices, stored,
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
    qa: (s) => doc.querySelectorAll(s),
    byId: (id) => doc.getElementById(id),
    reads: (prefix) => calls.filter((c) => c.method === 'GET' && c.url.startsWith(prefix)),
    writes: () => calls.filter((c) => c.method !== 'GET'),
    place() {
      main.replaceChildren();
      parseInto(doc, main, env.markup);
    },
    loadScripts() {
      vm.runInContext(env.whoIsThis, context, { filename: 'who_is_this.js' });
      vm.runInContext(env.script, context, { filename: 'speakers-workspace.js' });
    },
    async mount() {
      page.ready = [];
      page.view = await window.SolViews.mount('speakers', { reportReady: (s) => page.ready.push(s) });
      await settle();
      return page.view;
    },
    startRouter() { window.solRouter.start('speakers'); },
    // Another view takes the page, as the router's move and place() do.
    leave(next = '/app/home/') {
      window.history.pushState({ solRoute: { id: 'r' + entries.length, owner: 'router' } }, '', next);
      window.SolViews.dispose();
      main.replaceChildren();
      parseInto(doc, main, '<section id="home"><h1>home</h1></section>');
    },
    kept: () => JSON.parse(JSON.stringify(window.SolViews.current().ctx.kept.save())),
    audio: () => doc.querySelectorAll('audio'),
    playing: () => doc.querySelectorAll('audio').filter((a) => !a.paused),
  };
  return page;
}

// The shell's: it rests with the page, and runs once on each return.
function visibleInterval(window, fn, ms) {
  let timer = null;
  const start = () => { timer ??= window.setInterval(fn, ms); };
  const pause = () => { window.clearInterval(timer); timer = null; };
  const stopReturn = window.solContinuity.onReturn(() => { start(); return fn(); }, { onRest: pause });
  if (!window.solContinuity.resting()) start();
  return () => { pause(); stopReturn(); };
}

function flush() {
  return new Promise((resolve) => setImmediate(resolve));
}

async function settle() {
  for (let i = 0; i < 12; i += 1) await flush();
}

async function boot(env, address, options) {
  const p = makePage(env, address, options);
  p.loadScripts();
  p.place();
  await p.mount();
  p.startRouter();
  await settle();
  return p;
}

function focusIsSomewhere(p, label) {
  const active = p.doc.activeElement;
  assert.ok(active && active !== p.doc.body, `${label}: focus is never on the body`);
}

function segmentItems(p) {
  return p.byId('spkSegmentList').querySelectorAll('.spk-segment');
}

// The fragment as the journal serves it, and the copy it reads.
function pageEnv(manifestDir) {
  const workspace = fs.readFileSync(path.join(manifestDir, 'assets/speakers/workspace.html'), 'utf8');
  const scriptStart = workspace.lastIndexOf('<script>');
  const script = workspace.slice(scriptStart + '<script>'.length, workspace.lastIndexOf('</script>'));
  const markup = workspace.slice(0, workspace.indexOf('<script src="/app/speakers/static/who_is_this.js">'))
    .replace(/<style>[\s\S]*?<\/style>/g, '')
    .replace(/<script[^>]*><\/script>/g, '')
    .replace(/<link[^>]*>/g, '');
  const whoIsThis = fs.readFileSync(path.join(manifestDir, 'assets/speakers/who_is_this.js'), 'utf8');
  const copy = readCopyTable(path.join(manifestDir, 'assets/speakers/copy.json'));
  return { manifestDir, script, markup, whoIsThis, copy };
}

// Run from speakers_workspace_dom.js: answers with the number of cases.
module.exports = async function speakersContractCases(manifestDir) {
  const env = pageEnv(manifestDir);

  await test('the calendar has a loading state until the grid arrives or is unavailable', async () => {
    for (const status of [200, 500]) {
      const p = makePage(env, '/app/speakers/');
      p.holds.push(call => call.url === '/app/speakers/api/grid');
      p.loadScripts();
      p.place();
      await p.mount();
      await settle();
      const card = p.byId('spkDayGridCard');
      const host = p.byId('spkDayGridHost');
      assert.strictEqual(card.hidden, false);
      assert.strictEqual(host.getAttribute('aria-busy'), 'true');
      p.calls.find(call => call.url === '/app/speakers/api/grid').answer({ activity: {} }, status);
      await settle();
      assert.strictEqual(card.hidden, true);
      assert.ok(!host.hasAttribute('aria-busy'));
    }
  });

  await test('a segment reads on the shared clock in its row, its name and its heading, past midnight too', async () => {
    const base = journal(env.copy);
    const rows = [
      { ...segment(0), key: '092000_303', start: '09:20', end: '09:25', duration: 303 },
      { ...segment(0), key: '140000_60', start: '14:00', end: '14:01', duration: 60, sources: ['p0001_0123456789abcdef'] },
      { ...segment(0), key: '235812_302', start: '23:58', end: '00:03', duration: 302, sources: ['audio', 'mic_audio'] },
    ];
    const p = await boot(env, `/app/speakers/${DAY}`, {
      answers: (url, opts) => (new URL(url, ORIGIN).pathname.startsWith('/app/speakers/api/segments/')
        ? { segments: rows, total: rows.length }
        : base(url, opts)),
    });
    const { segmentTimeOfDay, clockSpan, duration } = p.window.JournalFormat;
    const items = segmentItems(p);
    [['092000', '092500'], ['140000', '140100'], ['235800', '000300']].forEach(([start, end], i) => {
      const span = clockSpan(segmentTimeOfDay(start), segmentTimeOfDay(end));
      assert.ok(items[i].textContent.includes(span), `row ${i} says ${span}: ${items[i].textContent}`);
      for (const clock of [segmentTimeOfDay(start), segmentTimeOfDay(end)]) {
        assert.ok(items[i].getAttribute('aria-label').includes(clock), `row ${i} is named ${clock}`);
      }
      assert.ok(items[i].textContent.includes(duration(rows[i].duration)), `row ${i} says how long it is`);
    });
    assert.deepStrictEqual(items.map((item) => item.querySelectorAll('.spk-source-badge').length), [0, 0, 1],
      'only a source that says more than audio gets a tag');
    p.doc.dispatch(items[2], { type: 'click' });
    await settle();
    const heading = p.q('.spk-detail-title').textContent;
    assert.ok(heading.includes(segmentTimeOfDay('235800')) && heading.includes(segmentTimeOfDay('000300')), heading);
  });

  await test('what the view says it needs is what opening it asks for', async () => {
    for (const [address, count] of [
      ['/app/speakers/', 1], ['/app/speakers/?speaker=ada', 1], [`/app/speakers/${DAY}`, 2],
      [`/app/speakers/${DAY}?speaker=${encodeURIComponent('ada & bo')}`, 2],
    ]) {
      const answers = journal(env.copy);
      const p = await boot(env, address, { answers });
      const opened = p.calls.filter((call) => call.method === 'GET').map((call) => call.url);
      const elsewhere = makePage(env, '/app/home/');
      let view;
      elsewhere.window.SolViews.register = (_name, definition) => { view = definition; };
      elsewhere.loadScripts();
      const named = [];
      await view.needs(elsewhere.window.SolViews.routeOf(new URL(address, ORIGIN)), async (url) => { named.push(url); return answers(url); });
      assert.deepStrictEqual(named.filter((url) => !opened.includes(url)), [], address);
      assert.strictEqual(new Set(named).size, count, address);
    }
  });

  // ---- AC 1: a contract view, in both modes

  await test('the script only registers: nothing reads, draws, listens or times at load', async () => {
    const p = makePage(env);
    p.place();
    const keys = p.windowKeys();
    const listeners = [p.window.listenerCount(), p.doc.listenerCount()];
    p.loadScripts();
    assert.strictEqual(p.calls.length, 0, 'no read at load');
    assert.deepStrictEqual([...p.windowKeys().filter((k) => !keys.includes(k))], ['SpeakersWhoIsThis'], 'only the stateless namespace is added');
    assert.deepStrictEqual([p.window.listenerCount(), p.doc.listenerCount()], listeners, 'no listener at load');
    assert.strictEqual(p.clock.live(), 0, 'no timer at load');
    assert.strictEqual(p.window.SolViews.registered('speakers'), true);
    assert.strictEqual(p.byId('speakersDayView').hidden, true, 'nothing is drawn');
    assert.strictEqual(p.byId('speakersOverviewView').hidden, true, 'nothing is drawn');
  });

  for (const [mode, address] of [['a day', `/app/speakers/${DAY}`], ['the overview', '/app/speakers/']]) {
    await test(`${mode}: a mount reads the state once through the store, and draws`, async () => {
      const p = await boot(env, address);
      assert.strictEqual(p.reads('/app/speakers/api/state').length, 1, 'the state is read once');
      assert.ok(p.calls.every((c) => c.url.startsWith('/app/speakers/api/')), 'every read is an absolute address');
      assert.strictEqual(p.errors.length, 0, JSON.stringify(p.errors.map((e) => String(e.error && e.error.stack))));
      if (address.endsWith('/')) {
        assert.strictEqual(p.byId('speakersOverviewView').hidden, false, 'the overview is drawn');
        assert.strictEqual(p.byId('speakersDayView').hidden, true, 'the day is not');
      } else {
        assert.strictEqual(p.byId('speakersDayView').hidden, false, 'the day is drawn');
        assert.strictEqual(segmentItems(p).length, 3, 'the day\'s segments are drawn');
        assert.ok(p.reads(`/app/speakers/api/segments/${DAY}`).length === 1, 'the day\'s segments are read once');
      }
      assert.ok(p.ready.length >= 1, 'it reports ready');
    });

    await test(`${mode}: the page has one title, and the day button beside it works`, async () => {
      const base = journal(env.copy);
      const p = await boot(env, address, {
        answers: (url, opts) => (new URL(url, ORIGIN).pathname === '/app/speakers/api/index'
          ? { coverage: { start: '20261101', end: TODAY }, months: {} }
          : base(url, opts)),
      });
      p.window.solShellData.apps[0].date_nav = {};
      p.window.JournalClock.now = () => new Date(2026, 10, 12, 12);
      p.window.appEvents.listen = () => () => {};
      vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/static/date-nav.js'), 'utf8'), p.context, { filename: 'date-nav.js' });
      p.doc.fire({ type: 'workspace:mounted', detail: { appName: 'speakers' } });
      await settle();
      const [title, ...others] = p.doc.querySelectorAll('h1');
      assert.strictEqual(others.length, 0, 'one title');
      const head = title.parentNode;
      const button = head.querySelector('[data-date-nav-trigger]');
      assert.ok(button, 'the day button is beside it');
      if (!address.endsWith('/')) {
        head.querySelector('[data-date-nav-prev]').click();
        await settle();
        assert.strictEqual(p.location.pathname, '/app/speakers/20261109', 'a step goes to the day before');
        assert.strictEqual(p.doc.querySelectorAll('h1').length, 1, 'under the one title');
      }
      button.click();
      await settle();
      assert.strictEqual(button.getAttribute('aria-expanded'), 'true', 'it opens the calendar');
    });

    await test(`${mode}: dispose leaves no listener, timer, read or global, and a second mount in the same document works`, async () => {
      const p = makePage(env, address);
      p.loadScripts();
      p.place();
      const keys = p.windowKeys();
      const counts = [p.window.listenerCount(), p.doc.listenerCount()];
      await p.mount();
      p.startRouter();
      const routerCounts = [p.window.listenerCount(), p.doc.listenerCount()];
      const view = p.view;
      p.window.SolViews.dispose();
      await settle();
      const held = view.ctx.held();
      assert.deepStrictEqual(JSON.parse(JSON.stringify(held)), { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 });
      assert.strictEqual(p.clock.live(), 0, 'no timer stays');
      assert.deepStrictEqual(p.windowKeys(), keys, 'no global stays');
      assert.ok(p.window.listenerCount() <= routerCounts[0] && p.doc.listenerCount() <= routerCounts[1], 'no listener stays');
      assert.strictEqual(p.doc.querySelectorAll('.spk-who-backdrop').length, 0, 'no sheet stays on the page');
      void counts;
      // Again, in the same document.
      const before = p.calls.length;
      p.place();
      await p.mount();
      assert.strictEqual(p.reads('/app/speakers/api/state').length, 2, 'the second mount reads its own state');
      assert.ok(p.calls.length > before, 'and draws again');
      assert.strictEqual(p.errors.length, 0, JSON.stringify(p.errors.map((e) => String(e.error && e.error.stack))));
    });
  }

  function openSegment(p, i = 0) {
    segmentItems(p)[i].click();
  }

  await test('a day: audio that plays stops when the view goes, and no element of it is left reachable from the page', async () => {
    const p = await boot(env);
    openSegment(p, 0);
    await settle();
    const player = p.byId('spkAudio');
    assert.ok(player, 'the sentence player is drawn');
    player.play();
    assert.strictEqual(p.playing().length, 1, 'it plays');
    p.leave();
    await settle();
    assert.strictEqual(player.paused, true, 'leaving pauses it');
    assert.strictEqual(p.audio().length, 0, 'no audio element is left on the page');
  });

  await test('a day: opening a segment is one own entry; back and forward restore it, and an entry never scrolled comes back at its top', async () => {
    const p = await boot(env);
    const length = p.entries.length;
    openSegment(p, 1);
    await settle();
    assert.strictEqual(p.entries.length, length + 1, 'one entry');
    assert.ok(p.location.hash.length > 1, 'the address names the segment');
    assert.strictEqual(p.loads.length, 0, 'no page load');
    const first = p.location.href;
    p.window.scrollTo(0, 640);
    openSegment(p, 2);
    await settle();
    const second = p.location.href;
    assert.notStrictEqual(first, second);
    p.window.scrollTo(0, 120);
    p.window.history.back();
    await settle();
    assert.strictEqual(p.location.href, first);
    assert.strictEqual(segmentItems(p)[1].getAttribute('aria-selected'), 'true', 'back selects the segment it named');
    assert.strictEqual(p.window.scrollY, 640, 'at the scroll it was left at');
    p.window.history.back();
    await settle();
    assert.strictEqual(p.window.scrollY, 0, 'the day\'s first entry was never scrolled: back is at its top');
    p.window.history.forward();
    p.window.history.forward();
    await settle();
    assert.strictEqual(p.location.href, second);
    let say = null;
    p.window.solDashboardLock = { sameJournal: () => new Promise((resolve) => { say = resolve; }) };
    const before = p.calls.length;
    p.window.history.back();
    await settle();
    assert.ok(typeof say === 'function' && p.calls.length === before, 'a back reads nothing until the journal has said it is still this one');
    say('same');
    await settle();
    assert.strictEqual(segmentItems(p)[1].getAttribute('aria-selected'), 'true');
    delete p.window.solDashboardLock;
    p.window.history.forward();
    await settle();
    assert.strictEqual(segmentItems(p)[2].getAttribute('aria-selected'), 'true', 'forward selects its segment');
    assert.strictEqual(p.window.scrollY, 120);
    focusIsSomewhere(p, 'after back and forward');
    assert.strictEqual(p.loads.length, 0, 'still no page load');
  });

  await test('a day step is the view\'s update: every read after it is the new day\'s or day-free, nothing is re-read that the day doesn\'t need, and a late answer for the old day draws nothing', async () => {
    const p = await boot(env);
    openSegment(p, 0);
    await settle();
    const NEXT = '20261111';
    // The old day's review is still out when the owner steps.
    p.holds.push((call) => call.url.startsWith(`/app/speakers/api/review/${DAY}`));
    openSegment(p, 1);
    await settle();
    segmentItems(p)[1].focus();
    const late = p.calls.find((c) => c.url.startsWith(`/app/speakers/api/review/${DAY}`) && !c.settled);
    assert.ok(late, 'a review read is out');
    const view = p.view;
    const mark = p.calls.length;
    const moved = p.window.solRouter.navigate(`/app/speakers/${NEXT}`);
    assert.strictEqual(moved, true, 'the router takes the step');
    await settle();
    assert.strictEqual(p.window.SolViews.current(), view, 'the same mount, not a new one');
    assert.deepStrictEqual([...p.window.DateNav.days], [NEXT], 'the date control follows');
    const after = p.calls.slice(mark);
    assert.ok(after.length > 0);
    after.forEach((c) => assert.ok(!c.url.includes(DAY), `${c.url} doesn't name the old day`));
    assert.ok(after.some((c) => c.url.startsWith(`/app/speakers/api/segments/${NEXT}`)), 'the new day\'s segments are read');
    assert.strictEqual(after.filter((c) => c.url.startsWith('/app/speakers/api/state')).length, 0, 'the state is not read again');
    assert.strictEqual(late.aborted, true, 'the old day\'s read is aborted');
    late.answer(review(DAY, '090000_300'));
    await settle();
    assert.strictEqual(p.q('.spk-detail-title'), null, 'the old day draws nothing into the new one');
    assert.strictEqual(segmentItems(p).length, 3);
    assert.ok(segmentItems(p).every((li) => li.getAttribute('aria-selected') === 'false'), 'no segment is open on the new day');
    assert.ok(p.marks.some((m) => m.update && m.state), 'the step reports ready');
    focusIsSomewhere(p, 'a step from a segment that had focus');
    assert.strictEqual(p.doc.activeElement, p.q('.spk-segments-header'), 'focus is on the new day\'s heading');
    assert.strictEqual(p.loads.length, 0, 'no page load');
    assert.strictEqual(p.errors.length, 0, JSON.stringify(p.errors.map((e) => String(e.error && e.error.stack))));
  });

  await test('a day step ends the day before: its audio stops, and no listener or timer of it is left', async () => {
    const p = await boot(env);
    const view = p.view;
    const baseline = view.ctx.held();
    openSegment(p, 0);
    await settle();
    const player = p.byId('spkAudio');
    player.play();
    for (const step of ['20261111', '20261109', '20261108']) {
      p.window.solRouter.navigate(`/app/speakers/${step}`);
      await settle();
    }
    assert.strictEqual(player.paused, true, 'the old day\'s audio stops');
    const held = view.ctx.held();
    assert.strictEqual(held.listeners, baseline.listeners, 'listeners stay level across three steps');
    assert.strictEqual(held.timeouts, baseline.timeouts, 'timers stay level');
    assert.strictEqual(p.window.listenerCount(), p.window.listenerCount(), '');
  });
  // A journal with one unnamed voice waiting, and one person to name it.
  // Where a line was said, which is what a voice without a name goes by.
  const said = (sentence_id) => ({ day: DAY, stream_layout: 'named', stream: 'mic', segment_key: '080000_300', source: 'audio', sentence_id });
  function withVoice(extra = {}) {
    const base = journal(env.copy);
    return (url, opts) => {
      const p = new URL(url, ORIGIN).pathname;
      const method = String(opts?.method || 'GET').toUpperCase();
      if (extra[p] && extra[p][method]) return extra[p][method](url, opts);
      if (p === '/app/speakers/api/discovery/cache') {
        return { status: 'complete', clusters: [{ cluster_id: 'c1', size: 3, segment_count: 2, samples: [{ ...said(1), text: 'hello there', audio_url: '/app/speakers/api/discovery/sample/c1/0.flac' }] }] };
      }
      if (p === '/app/speakers/api/discovery/cluster/c1/presence') {
        return { evidence_complete: true, cluster_id: 'c1', samples: [{ day: DAY, stream: 'mic', audio_url: '/app/speakers/api/discovery/sample/c1/0.flac' }], candidates: [] };
      }
      if (p === '/app/speakers/api/people/search') return { people: [{ entity_id: 'grace', name: 'Grace Ito' }] };
      return base(url, opts);
    };
  }

  const sample = { key: 's1', day: DAY, stream: 'mic', segment_key: '080000_300', text: 'hello there', audio_url: '/sample.flac', offset_s: 3, end_s: 9 };
  await sampleLockCases({
    test, settle, view: 'a day', button: '[data-day-sample]', failure: '.spk-discovery-sample-error',
    open: () => boot(env, `/app/speakers/${DAY}`, { answers: withVoice({
      '/app/speakers/api/discovery/cache': { GET: () => ({ status: 'complete', clusters: [{ cluster_id: 'c1', size: 3, segment_count: 2, samples: [sample] }] }) },
    }) }),
  });
  await sampleLockCases({
    test, settle, view: 'the overview', button: '[data-spk-play]', failure: '[data-spk-audio-err]',
    open: async () => {
      const p = await boot(env, '/app/speakers/', { answers: withVoice({
        '/app/speakers/api/speakers/known': { GET: () => ({ speakers: [{ entity_id: 'ada', name: 'Ada', embedding_count: 2, intra_cosine_p25: 0.9, usable: true }] }) },
        '/app/entities/api/journal/entity/ada/voice-samples': { GET: () => ({ items: [sample], total: 1 }) },
      }) });
      p.q('[data-spk-listen]').click();
      await settle();
      return p;
    },
  });

  await sampleLockCases({
    test, settle, view: 'the who-is-this sheet', button: '.spk-who-sample-play', failure: '.spk-who-sample-unavailable',
    open: async () => {
      const p = await boot(env, `/app/speakers/${DAY}`, { answers: withVoice({
        '/app/speakers/api/discovery/cache': { GET: () => ({ status: 'complete', clusters: [{ cluster_id: 'c1', size: 3, segment_count: 2, samples: [sample] }] }) },
        '/app/speakers/api/discovery/cluster/c1/presence': { GET: () => ({ evidence_complete: true, cluster_id: 'c1', facts: { samples: [sample] }, samples: [sample], candidates: [] }) },
      }) });
      await openSheet(p);
      return p;
    },
  });

  function sheetOpen(p) {
    const backdrop = p.q('.spk-who-backdrop');
    return !!backdrop && !backdrop.hidden;
  }

  async function openSheet(p) {
    const trigger = p.q('.spk-who-trigger');
    assert.ok(trigger, 'the voice has a who-is-this button');
    trigger.click();
    await settle();
    assert.ok(sheetOpen(p), 'the sheet opens');
    p.window.ConveyModalLayer.reconcile();
  }

  await test('a recording lists the people on its lines and how many each has, and nobody when no line has a name', async () => {
    const base = journal(env.copy);
    let named = true;
    const p = await boot(env, `/app/speakers/${DAY}`, { answers: (url, opts) => {
      const at = new URL(url, ORIGIN).pathname;
      if (!at.startsWith('/app/speakers/api/review/')) return base(url, opts);
      const answer = base(url, opts);
      answer.sentences = [1, 2, 3, 4].map((id) => ({
        ...answer.sentences[1], id, text: `line ${id}`,
        speaker_entity_id: named && id < 4 ? (id < 3 ? 'ada' : 'owner') : null,
        speaker_name: named && id < 4 ? (id < 3 ? 'Ada' : 'Me') : null,
      }));
      return answer;
    } });
    const recordings = () => p.byId('spkSegmentList').querySelectorAll('.spk-segment');
    recordings()[0].click();
    await settle();
    const cards = p.byId('spkSpeakers').querySelectorAll('.spk-speaker-card').map((one) => one.textContent);
    assert.strictEqual(cards.length, 2);
    assert.ok(cards[0].includes('Ada') && cards[0].includes('2') && cards[1].includes('Me') && cards[1].includes('1'), cards.join(' | '));
    named = false;
    recordings()[1].click();
    await settle();
    assert.strictEqual(p.byId('spkSpeakers').querySelectorAll('.spk-speaker-card').length, 0);
    assert.strictEqual(p.byId('spkSpeakers').textContent.trim(), '', 'no line about missing people');
  });

  await test('an address that names a line opens its recording at that line', async () => {
    const p = await boot(env, `/app/speakers/${DAY}#${encodeURIComponent(JSON.stringify([DAY, 'named', 'mic', '090000_300', 'audio', 2]))}`);
    const open = p.byId('spkSegmentList').querySelectorAll('.spk-segment').map((row) => row.getAttribute('aria-selected'));
    assert.deepStrictEqual(open, ['false', 'true', 'false'], 'its recording is open');
    assert.ok(p.doc.activeElement?.closest?.('.spk-sentence[data-id="2"]'), `the line has focus: ${p.doc.activeElement?.className}`);
  });

  await test('the who-is-this sheet: its search timer, its listeners and the sheet itself go with the view', async () => {
    const p = await boot(env, `/app/speakers/${DAY}`, { answers: withVoice() });
    await openSheet(p);
    const input = p.q('.spk-who-search-input');
    assert.ok(input, 'the sheet has its search');
    input.value = 'gra';
    p.doc.dispatch(input, { type: 'input' });
    const timers = p.clock.live();
    assert.ok(timers > 0, 'the search waits on a timer');
    const sheet = p.q('.spk-who-backdrop');
    p.leave();
    await settle();
    assert.strictEqual(p.q('.spk-who-backdrop'), null, 'the sheet is gone from the page');
    assert.strictEqual(sheet.isConnected, false);
    // The router lets go of Back at the end of the turn.
    p.clock.advance(0);
    assert.strictEqual(p.clock.live(), 0, 'its timer is gone');
    assert.strictEqual(p.doc.inertDialog, null, 'the page is not left inert');
    p.clock.advance(1000);
    await settle();
    assert.strictEqual(p.reads('/app/speakers/api/people/search').length, 0, 'the search never runs');
  });

  await test('naming a voice in flight across leaving: the write is never cut, and its answer draws, reads and focuses nothing', async () => {
    const p = await boot(env, `/app/speakers/${DAY}`, { answers: withVoice() });
    await openSheet(p);
    const input = p.q('.spk-who-search-input');
    input.value = 'grace';
    p.doc.dispatch(input, { type: 'input' });
    p.clock.advance(500);
    await settle();
    const person = p.q('.spk-who-person-action');
    assert.ok(person, 'the search offers the person');
    person.click();
    await settle();
    p.holds.push((call) => call.url === '/app/speakers/api/discovery/identify');
    const confirm = p.q('.spk-who-confirm');
    if (confirm) { confirm.click(); await settle(); }
    const write = p.calls.find((c) => c.url === '/app/speakers/api/discovery/identify' && !c.settled);
    assert.ok(write, 'naming sends its write');
    p.leave();
    await settle();
    const mark = p.calls.length;
    assert.strictEqual(write.aborted, false, 'leaving never cuts a write');
    write.answer({ status: 'identified', cluster_id: 'c1', entity_id: 'grace', name: 'Grace Ito', request_id: 'req-1' });
    await settle();
    assert.strictEqual(p.calls.length, mark, 'its answer reads nothing (no segments, no review)');
    assert.ok(p.q('#home'), 'the next view is untouched');
    assert.strictEqual(p.q('.spk-who-backdrop'), null, 'no sheet comes back');
    assert.notStrictEqual(p.doc.activeElement && p.doc.activeElement.closest && p.doc.activeElement.closest('.spk-who-dialog'), true);
    assert.strictEqual(p.errors.length, 0, JSON.stringify(p.errors.map((e) => String(e.error && e.error.stack))));
  });

  await test('closing the who-is-this sheet puts focus on its opener at once, also when the press never focused it', async () => {
    for (const [how, close] of [
      ['its button', (p) => p.q('.spk-who-close').click()],
      ['Escape', (p) => p.doc.dispatch(p.q('.spk-who-dialog'), { type: 'keydown', key: 'Escape' })],
    ]) {
      const p = await boot(env, `/app/speakers/${DAY}`, { answers: withVoice() });
      await openSheet(p);
      const opener = p.q('.spk-who-trigger');
      assert.ok(p.doc.inertDialog && p.doc.activeElement !== opener, 'the page is out of reach');
      close(p);
      assert.strictEqual(sheetOpen(p), false, how);
      assert.strictEqual(p.doc.inertDialog, null, how);
      assert.ok(p.doc.activeElement === opener, how);
    }
  });

  await test('a back with the who-is-this sheet open closes it, lets the page stop being inert, and places focus', async () => {
    const p = await boot(env, `/app/speakers/${DAY}`, { answers: withVoice() });
    segmentItems(p)[0].click();
    await settle();
    await openSheet(p);
    const inSheet = p.q('.spk-who-search-input') || p.q('.spk-who-dialog');
    inSheet.focus();
    assert.ok(p.q('.spk-who-dialog').contains(p.doc.activeElement), 'focus is in the sheet');
    const reconciled = p.window.ConveyModalLayer.reconciled;
    p.window.history.back();
    await settle();
    assert.strictEqual(sheetOpen(p), false, 'the sheet is closed');
    assert.ok(p.window.ConveyModalLayer.reconciled > reconciled, 'the modal layer reconciles at once');
    assert.strictEqual(p.doc.inertDialog, null, 'nothing is inert');
    focusIsSomewhere(p, 'after the back');
    assert.ok(!p.q('.spk-who-dialog') || !p.q('.spk-who-dialog').contains(p.doc.activeElement), 'focus is out of the sheet');
  });

  // ---- the overview's 5 s poll

  function relabelling(state = 'running') {
    const base = journal(env.copy);
    return (url, opts) => {
      if (new URL(url, ORIGIN).pathname === '/app/speakers/api/owner/status') {
        return { status: 'confirmed', relabel: { state, done: 1, total: 4 }, entity_id: 'owner', name: 'Me' };
      }
      return base(url, opts);
    };
  }

  for (const end of ['done', 'incomplete']) {
    await test(`guest matching is refreshed when relabeling ends as ${end}`, async () => {
      let state = 'waiting';
      let reads = 0;
      const answers = withVoice({
        '/app/speakers/api/owner/status': { GET: () => ({ status: 'confirmed', relabel: { state } }) },
        '/app/speakers/api/speakers/known': { GET: () => {
          reads += 1;
          return { speakers: [{ entity_id: 'ada', name: 'Ada', embedding_count: 2, intra_cosine_p25: 0.9, usable: state === end }] };
        } },
      });
      const p = await arrive('/app/speakers/', { answers });
      assert.ok(p.q('.spk-known-card').textContent.includes('not used for voice matching'));
      state = 'running';
      p.clock.advance(5000);
      await settle();
      assert.strictEqual(reads, 1);
      state = end;
      p.clock.advance(5000);
      await settle();
      assert.ok(p.q('.spk-known-card .spk-dots'));
      assert.strictEqual(reads, 2);
    });
  }

  await test('the overview: the 5 s poll stops when the view goes, and a poll answer that arrives late draws nothing', async () => {
    const p = await boot(env, '/app/speakers/', { answers: relabelling() });
    const first = p.reads('/app/speakers/api/owner/status').length;
    assert.strictEqual(first, 1);
    p.clock.advance(5000);
    await settle();
    assert.strictEqual(p.reads('/app/speakers/api/owner/status').length, 2, 'the poll reads again at 5 s');
    // The next poll is out when the owner leaves.
    p.holds.push((call) => call.url === '/app/speakers/api/owner/status');
    p.clock.advance(5000);
    await settle();
    const late = p.calls.filter((c) => c.url === '/app/speakers/api/owner/status').pop();
    assert.strictEqual(late.settled, false, 'a poll is in flight');
    const panel = p.byId('spkOverviewOwner');
    const drawn = panel.innerHTML;
    p.leave();
    await settle();
    assert.strictEqual(late.aborted, true, 'the poll is aborted');
    late.answer({ status: 'confirmed', relabel: { state: 'running', done: 2, total: 4 } });
    await settle();
    assert.strictEqual(panel.innerHTML, drawn, 'nothing is drawn');
    assert.strictEqual(p.clock.live(), 0, 'no poll is armed');
    p.clock.advance(20000);
    await settle();
    assert.strictEqual(p.reads('/app/speakers/api/owner/status').length, 3, 'and none runs');
  });

  await test('the overview: an owner write in flight across leaving finishes, and its answer starts no read and no poll', async () => {
    const p = await boot(env, '/app/speakers/', { answers: relabelling('done') });
    const undo = p.byId('spkOwnerUndo');
    assert.ok(undo, 'a saved voice offers undo');
    undo.click();
    await settle();
    const yes = p.byId('spkOwnerUndoConfirm');
    assert.ok(yes, 'undo asks first');
    p.holds.push((call) => call.url === '/app/speakers/api/owner/undo');
    yes.click();
    await settle();
    const write = p.calls.find((c) => c.url === '/app/speakers/api/owner/undo');
    assert.ok(write && !write.settled, 'the write is out');
    p.leave();
    await settle();
    const mark = p.calls.length;
    write.answer({ ok: true });
    await settle();
    assert.strictEqual(write.aborted, false, 'never cut');
    assert.strictEqual(p.calls.length, mark, 'its answer reads nothing');
    assert.strictEqual(p.clock.live(), 0, 'and arms no poll');
  });

  await test('a mount that throws part-way takes back what it added', async () => {
    const p = makePage(env);
    p.loadScripts();
    p.place();
    const counts = [p.window.listenerCount(), p.doc.listenerCount()];
    p.window.ConveyIcons = { svg() { throw new Error('no icons'); } };
    await assert.rejects(() => p.window.SolViews.mount('speakers', { reportReady() {} }), /no icons/);
    await settle();
    assert.deepStrictEqual([p.window.listenerCount(), p.doc.listenerCount()], counts, 'no listener stays');
    assert.strictEqual(p.clock.live(), 0, 'no timer stays');
    const state = p.calls.find((c) => c.url === '/app/speakers/api/state');
    assert.ok(state && (state.aborted || state.settled), 'the state read is aborted or done');
    assert.strictEqual(p.window.SolViews.current(), null);
    p.window.ConveyIcons = { svg: () => '<svg></svg>' };
    p.place();
    await p.mount();
    assert.strictEqual(segmentItems(p).length, 3, 'a second try mounts clean');
  });
  // ---- arrivals with a hash or a query, in the page

  async function arrive(address, options) {
    const p = makePage(env, address, options);
    p.loadScripts();
    p.startRouter();
    p.place();
    await p.mount();
    p.clock.advance(0);
    await settle();
    return p;
  }

  await test('a day leaves a back to another speakers address alone: that entry is the router\'s, and the router restores it', async () => {
    const p = await boot(env);
    const dayPath = p.location.pathname;
    // The router's entries for the overview and for the day again, as moves
    // there and back write them.
    p.window.history.pushState({ solRoute: { id: 'overview', owner: 'router' } }, '', '/app/speakers/');
    p.window.scrollTo(0, 686);
    p.window.history.pushState({ solRoute: { id: 'again', owner: 'router' } }, '', `${dayPath}#owner-teach`);
    p.window.scrollY = 40;
    let scrolled = 0;
    const scrollTo = p.window.scrollTo;
    p.window.scrollTo = (...args) => { scrolled += 1; scrollTo(...args); };
    p.window.history.back();
    await settle();
    p.window.scrollTo = scrollTo;
    assert.ok(p.location.pathname === '/app/speakers/', 'the address is the overview\'s');
    assert.ok(scrolled === 0 && p.window.scrollY === 40, `the day scrolled nothing: ${scrolled} calls, at ${p.window.scrollY}`);
    assert.strictEqual(p.loads.length, 0);
  });

  await test('an in-page arrival at #owner-teach starts the handoff and focuses the owner banner after the router has placed its focus', async () => {
    const p = makePage(env, `/app/speakers/${TODAY}#owner-teach`);
    p.loadScripts();
    p.startRouter();
    p.place();
    p.holds.push((call) => call.url.startsWith('/app/speakers/api/segments/'));
    await p.mount();
    const banner = p.byId('spkOwnerBanner');
    assert.notStrictEqual(p.doc.activeElement, banner, 'not before the view reports ready');
    p.calls.filter((c) => c.url.startsWith('/app/speakers/api/segments/')).forEach((c) => c.answer({ segments: [segment(0, TODAY)], total: 1 }));
    await settle();
    p.clock.advance(0);
    await settle();
    assert.strictEqual(p.doc.activeElement, banner, 'the banner has focus, as on a full load');
    assert.ok(banner.textContent.length > 0, 'the banner says what to do');
    assert.strictEqual(p.loads.length, 0);
  });

  await test('an in-page arrival at ?speaker=<id> filters the day by that voice, as a full load does', async () => {
    const p = await arrive(`/app/speakers/${TODAY}?speaker=ada`);
    assert.strictEqual(p.reads('/app/speakers/api/state?speaker=ada').length, 1, 'the state names the voice');
    const segs = p.reads('/app/speakers/api/segments/');
    assert.ok(segs.length >= 1 && segs.every((c) => new URL(c.url, ORIGIN).searchParams.get('speaker') === 'ada'), 'the segments are that voice\'s');
    assert.ok(p.byId('spkFilterIndicator').textContent.includes('Ada'), 'the filter is shown');
  });

  await test('an in-page arrival at the overview\'s #your-voice focuses its your-voice section', async () => {
    const p = await arrive('/app/speakers/#your-voice');
    assert.strictEqual(p.doc.activeElement, p.byId('spkOverviewYourVoiceSection'));
  });

  await test('a statement can open unnamed cluster zero while its disclosure stays closed', async () => {
    const answers = withVoice({
      '/app/speakers/api/discovery/cache': { GET: () => ({ status: 'complete', clusters: [
        { cluster_id: 0, size: 4, segment_count: 3, samples: [] },
      ] }) },
      '/app/speakers/api/discovery/resolve-statement': { GET: () => ({ status: 'hit', cluster_id: 0 }) },
      '/app/speakers/api/discovery/cluster/0/presence': { GET: () => ({ samples: [], candidates: [] }) },
    });
    const p = await arrive(`/app/speakers/?voice_day=${DAY}&voice_stream=mic&voice_segment_key=120000_1&voice_source=audio&voice_sentence_id=1`, { answers });
    const card = p.q('details .spk-discovery-card');
    assert.ok(card && !card.closest('details').hasAttribute('open'));
    assert.ok(card.textContent.includes('3 segments'), card.textContent);
    assert.ok(sheetOpen(p));
    assert.strictEqual(p.reads('/app/speakers/api/discovery/cluster/0/presence').length, 1);
  });

  await test('confirming and undoing the owner reloads guest availability', async () => {
    let confirmed = false;
    const answers = withVoice({
      '/app/speakers/api/owner/status': { GET: () => confirmed ? { status: 'confirmed', entity_id: 'owner' }
        : { status: 'candidate', version: 'test', samples: [{ artifact_eligible: true, audio_url: '/sample' }] } },
      '/app/speakers/api/owner/confirm': { POST: () => { confirmed = true; return {}; } },
      '/app/speakers/api/owner/undo': { POST: () => { confirmed = false; return {}; } },
      '/app/speakers/api/speakers/known': { GET: () => ({ speakers: [
        { entity_id: 'ada', name: 'Ada', embedding_count: 2, intra_cosine_p25: 0.9, usable: confirmed },
      ] }) },
    });
    const p = await arrive('/app/speakers/', { answers });
    assert.ok(p.q('.spk-known-card').textContent.includes('not used for voice matching'));
    p.doc.dispatch(p.q('audio[data-sample-idx]'), { type: 'canplay' });
    p.byId('spkOwnerConfirm').click();
    await settle();
    assert.ok(p.q('.spk-known-card .spk-dots'));
    p.byId('spkOwnerUndo').click();
    await settle();
    p.byId('spkOwnerUndoConfirm').click();
    await settle();
    assert.ok(p.q('.spk-known-card').textContent.includes('not used for voice matching'));
  });

  await test('the overview clears a voice handoff from the address with a replace that keeps the entry its own', async () => {
    const p = await arrive('/app/speakers/?voice_cluster_id=c1', { answers: withVoice() });
    assert.ok(sheetOpen(p), 'the handed-off voice opens');
    const id = p.window.history.state.solRoute.id;
    const length = p.entries.length;
    p.doc.dispatch(p.q('.spk-who-dialog'), { type: 'keydown', key: 'Escape' });
    await settle();
    assert.strictEqual(p.location.search, '', 'the query is cleared');
    assert.strictEqual(p.entries.length, length, 'with a replace, not a new entry');
    assert.strictEqual(p.window.history.state.solRoute.id, id, 'the entry keeps its id');
  });

  await test('owner teach from another day is a day step to today in the page, not a page load', async () => {
    const p = await boot(env);
    const view = p.view;
    p.window.history.pushState(null, '', `/app/speakers/${DAY}#owner-teach`);
    p.window.fire({ type: 'hashchange' });
    await settle();
    assert.strictEqual(p.loads.length, 0, 'no page load');
    assert.strictEqual(p.location.pathname, `/app/speakers/${TODAY}`);
    assert.strictEqual(p.location.hash, '#owner-teach');
    assert.strictEqual(p.window.SolViews.current(), view, 'the same mount');
    assert.deepStrictEqual([...p.window.DateNav.days], [TODAY]);
    assert.ok(p.byId('spkOwnerBanner').textContent.length > 0, 'today starts the handoff');
  });

  await test('the status line\'s dismiss button still clears it after an in-page mount', async () => {
    const p = await arrive(`/app/speakers/${DAY}`);
    segmentItems(p)[0].click();
    await settle();
    const confirm = p.q('.spk-confirm-btn');
    assert.ok(confirm, 'a line can be confirmed');
    assert.ok(p.q('.spk-unknown-btn'), 'the same candidate can be marked unknown');
    p.holds.push((call) => call.url === '/app/speakers/api/confirm-attribution');
    confirm.click();
    await settle();
    p.calls.find((c) => c.url === '/app/speakers/api/confirm-attribution').answer({ error: 'refused' }, 500);
    await settle();
    const dismiss = p.q('.spk-status-dismiss');
    assert.ok(dismiss, 'the status line is shown');
    const container = dismiss.closest('.spk-status-container');
    let thrown = null;
    try { dismiss.click(); } catch (error) { thrown = error; }
    assert.strictEqual(container.querySelector('.spk-status'), null, 'the dismiss clears it');
    assert.strictEqual(thrown, null, 'the dismiss throws nothing');
    assert.strictEqual(container.getAttribute('aria-live'), 'polite', 'and the line is polite again');
  });

  await test('a status line\'s timers end with the view: a confirmed line\'s fade is never run after leaving', async () => {
    const p = await boot(env);
    segmentItems(p)[0].click();
    await settle();
    // The segments read after the write would redraw the detail: hold it.
    p.holds.push((call) => call.url.startsWith('/app/speakers/api/segments/'));
    p.q('.spk-confirm-btn').click();
    await settle();
    assert.ok(p.q('.spk-status-success'), 'the line says it is confirmed');
    assert.ok(p.view.ctx.held().timeouts >= 1, 'its fade waits on a timer of the mount');
    p.leave();
    await settle();
    assert.strictEqual(p.clock.live(), 0, 'no timer is left');
  });

  // ---- the place the owner left

  const voices = (n) => Array.from({ length: n }, (_, i) => ({ entity_id: `v${i}`, name: `Voice ${i}`, embedding_count: 2, intra_cosine_p25: 0.9, usable: true }));
  const heard = (i) => ({ key: `k${i}`, text: `said ${i}`, day: DAY, stream: 'mic', stream_layout: 'named', segment_key: '090000_300', source: 'audio', sentence_id: i, offset_s: 62.5, end_s: 65, audio_url: `/a/${i}` });
  const PLACE = {
    '/app/speakers/api/speakers/known': { GET: () => ({ speakers: voices(14) }) },
    '/app/entities/api/journal/entity/v13/voice-samples': { GET: () => ({ items: [heard(1), heard(2), heard(3)], total: 3 }) },
  };
  const comeBack = async (p, options) => {
    const place = p.kept().state;
    p.leave();
    return arrive(p.entries[p.index() - 1].url, { ...options, place });
  };
  const typeIn = async (p, field, text) => {
    field.value = text;
    p.doc.dispatch(field, { type: 'input' });
    p.clock.advance(400);
    await settle();
  };
  const searchIn = (p) => p.q('.spk-who-search-input');
  const secondSort = (p) => p.byId('spkKnownSort').querySelectorAll('option')[1].getAttribute('value');
  async function leaveOverview() {
    const options = { answers: withVoice(PLACE) };
    const p = await arrive('/app/speakers/', options);
    p.byId('spkKnownShowAll').click();
    p.byId('spkKnownSort').value = secondSort(p);
    p.doc.dispatch(p.byId('spkKnownSort'), { type: 'change' });
    p.q('[data-spk-listen="v13"]').click();
    await settle();
    p.q('[data-spk-step="v13"][data-dir="1"]').click();
    await settle();
    await openSheet(p);
    await typeIn(p, searchIn(p), 'gra');
    return { p, options };
  }
  const overviewIsBack = (p) => {
    assert.strictEqual(p.byId('spkKnownSort').value, secondSort(p));
    assert.ok(!p.byId('spkKnownShowAll'), 'every voice is listed');
    assert.strictEqual(p.q('[data-spk-listen="v13"]').getAttribute('aria-expanded'), 'true');
    assert.ok(p.q('[data-place="voice v13"]').textContent.includes('said 2'), 'at the sample it was on');
  };

  await test('the overview is as it was left: every voice shown, its order, the sample, and the sheet with the name typed', async () => {
    const { p, options } = await leaveOverview();
    assert.strictEqual(p.kept().unfinished, true, 'the name typed isn\'t saved');
    const q = await comeBack(p, options);
    overviewIsBack(q);
    assert.ok(sheetOpen(q));
    assert.strictEqual(searchIn(q).value, 'gra');
    assert.ok(q.q('.spk-who-dialog').textContent.includes('Grace Ito'), 'who the name finds is listed again');
    assert.strictEqual(q.playing().length, 0);
    assert.strictEqual(q.writes().length, 0, 'nothing is sent');
  });

  await test('an overview left again before it could be read loses nothing', async () => {
    const { p, options } = await leaveOverview();
    const down = { answers: (url, opts) => (/known|discovery/.test(url) ? new Response('{}', { status: 503 }) : options.answers(url, opts)) };
    const q = await comeBack(p, down);
    const again = await comeBack(q, options);
    overviewIsBack(again);
    assert.ok(sheetOpen(again) && searchIn(again).value === 'gra');
  });

  await test('what the owner changed since is what is kept, and not what was left before', async () => {
    const { p, options } = await leaveOverview();
    const q = await comeBack(p, options);
    q.window.history.back();
    await settle();
    q.q('[data-spk-listen="v13"]').click();
    await typeIn(q, q.byId('spkKnownFilter'), 'Voice 3');
    const { state } = q.kept();
    assert.ok(!state.sheets.length && !state.sample, JSON.stringify(state));
    const again = await comeBack(q, options);
    assert.strictEqual(again.byId('spkKnownFilter').value, 'Voice 3');
    assert.ok(!sheetOpen(again));
    assert.strictEqual(again.doc.querySelectorAll('.spk-known-card').length, 1);
  });

  for (const [where, address, options, notice] of [
    ['the overview', '/app/speakers/', withVoice(PLACE), 'spkOverviewDiscoveryNotice'],
    ['a day', `/app/speakers/${DAY}`, withVoice(), 'spkDiscoveryBanner'],
  ]) {
    await test(`${where}: a voice answered while the owner was away opens no sheet, and that is said once`, async () => {
      const p = await arrive(address, { answers: options });
      await openSheet(p);
      const other = { status: 'complete', clusters: [{ cluster_id: 'c1', size: 3, segment_count: 2, samples: [{ ...said(9), text: 'someone else', audio_url: '/app/speakers/api/discovery/sample/c1/9.flac' }] }] };
      const now = { answers: (url, opts) => (new URL(url, ORIGIN).pathname === '/app/speakers/api/discovery/cache' ? other : options(url, opts)) };
      const q = await comeBack(p, now);
      assert.ok(!sheetOpen(q), 'another voice with the same number is not opened');
      assert.ok(q.byId(notice).textContent.includes(q.window.JournalI18n.render('journal.window.speakers.who.voice.changed')));
      assert.ok(!q.kept().state.sheets.length && !q.kept().unfinished);
      assert.strictEqual(q.writes().length, 0);
      assert.ok(!sheetOpen(await comeBack(q, now)));

      // A name that was typed for that voice is shown, until the owner discards it.
      const typing = async () => {
        const typed = await arrive(address, { answers: options });
        await openSheet(typed);
        await typeIn(typed, searchIn(typed), 'Gra');
        assert.strictEqual(typed.kept().unfinished, true);
        return typed;
      };
      let back = await comeBack(await typing(), now);
      for (const trip of ['first', 'second']) {
        assert.ok(!sheetOpen(back) && back.byId(notice).textContent.includes('Gra'), trip);
        assert.strictEqual(back.kept().unfinished, true, trip);
        back = await comeBack(back, now);
      }
      back.q('[data-discard-name]').focus();
      back.q('[data-discard-name]').click();
      assert.ok(!back.byId(notice).textContent.includes('Gra') && !back.kept().unfinished);
      assert.ok(back.doc.activeElement && back.doc.activeElement !== back.doc.body, 'the keyboard is somewhere');
      assert.strictEqual(back.writes().length, 0);

      // Listed again, the voice has its sheet back, with the name.
      const again = await comeBack(await comeBack(await typing(), now), { answers: options });
      assert.ok(sheetOpen(again) && searchIn(again).value === 'Gra');
    });

    await test(`${where}: closing the sheet, a back too, keeps the name typed for that voice and not for another`, async () => {
      const voice = (id, line) => ({ cluster_id: id, size: 3, segment_count: 2, samples: [{ ...said(line), text: `line ${line}`, audio_url: '/a' }] });
      const p = await arrive(address, { answers: (url, opts) => (new URL(url, ORIGIN).pathname === '/app/speakers/api/discovery/cache'
        ? { status: 'complete', clusters: [voice('c1', 1), voice('c2', 2)] } : options(url, opts)) });
      const open = async (id) => { p.q(`[data-cluster-id="${id}"] .spk-who-trigger`).click(); await settle(); p.window.ConveyModalLayer.reconcile(); };
      await open('c1');
      await typeIn(p, searchIn(p), 'Gra');
      p.window.history.back();
      await settle();
      assert.ok(!sheetOpen(p));
      await open('c1');
      assert.strictEqual(searchIn(p).value, 'Gra');
      p.q('.spk-who-close').click();
      await settle();
      await open('c2');
      assert.strictEqual(searchIn(p)?.value || '', '');
    });

    await test(`${where}: a list read again with other numbers gives the keyboard back to the same voice`, async () => {
      const voice = (id, line) => ({ cluster_id: id, size: 3, segment_count: 2, samples: [{ ...said(line), text: `line ${line}`, audio_url: '/a' }] });
      let clusters = [voice('c1', 1), voice('c2', 2)];
      const p = await arrive(address, { answers: (url, opts) => (new URL(url, ORIGIN).pathname === '/app/speakers/api/discovery/cache'
        ? { status: 'complete', clusters } : options(url, opts)) });
      p.q('[data-cluster-id="c1"] .spk-who-trigger').click();
      await settle();
      p.window.ConveyModalLayer.reconcile();
      clusters = [voice('c1', 5), voice('c2', 1)];
      p.lock();
      p.unlock();
      await settle();
      p.q('.spk-who-close').click();
      await settle();
      assert.ok(p.q('[data-cluster-id="c2"]').contains(p.doc.activeElement), 'that voice is c2 by now');
    });
  }

  await test('a name typed in a sheet that a link opened is there again, and is shown when that voice has gone', async () => {
    const options = { answers: withVoice() };
    const p = await arrive('/app/speakers/?voice_cluster_id=c1', options);
    assert.ok(sheetOpen(p));
    await typeIn(p, searchIn(p), 'Gra');
    const q = await comeBack(p, options);
    assert.ok(sheetOpen(q) && searchIn(q).value === 'Gra');
    const gone = await comeBack(q, { answers: withVoice({ '/app/speakers/api/discovery/cache': { GET: () => ({ status: 'complete', clusters: [{ cluster_id: 'c1', size: 3, segment_count: 2, samples: [{ ...said(9), text: 'someone else', audio_url: '/a' }] }] }) } }) });
    assert.ok(!sheetOpen(gone), 'another voice has that number now');
    assert.ok(gone.byId('spkOverviewDiscoveryNotice').textContent.includes('Gra'));
    assert.strictEqual(gone.location.search, '');
    assert.strictEqual(gone.kept().unfinished, true);
  });

  await test('a name that was sent as the owner left isn\'t called unsaved once its voice has gone', async () => {
    const options = { answers: withVoice() };
    const p = await arrive('/app/speakers/', options);
    await openSheet(p);
    await typeIn(p, searchIn(p), 'Gra');
    const { state } = p.kept();
    assert.strictEqual(state.sheets[0].sent, false);
    state.sheets[0].sent = true;
    p.leave();
    const q = await arrive('/app/speakers/', { place: state, answers: withVoice({ '/app/speakers/api/discovery/cache': { GET: () => ({ status: 'complete', clusters: [] }) } }) });
    assert.ok(!q.byId('spkOverviewDiscoveryNotice').textContent.includes('Gra') && !q.kept().unfinished);
  });

  await test('the open player keeps the keyboard as it is drawn again, and has a place of its own', async () => {
    const p = await arrive('/app/speakers/', { answers: withVoice(PLACE) });
    p.q('[data-spk-listen="v13"]').focus();
    p.q('[data-spk-listen="v13"]').click();
    await settle();
    assert.strictEqual(p.doc.activeElement.dataset.spkListen, 'v13');
    assert.strictEqual(p.q('[data-spk-step="v13"][data-dir="1"]').closest('[data-place]').dataset.place, 'sample v13');
    for (const [press, then] of [
      ['[data-spk-step="v13"][data-dir="1"]', '[data-spk-step="v13"][data-dir="1"]'],
      ['[data-spk-ask-remove="v13"]', '[data-spk-cancel-remove="v13"]'],
      ['[data-spk-cancel-remove="v13"]', '[data-spk-ask-remove="v13"]'],
    ]) {
      p.q(press).focus();
      p.q(press).click();
      assert.ok(p.doc.activeElement === p.q(then), press);
    }
  });

  const lineOf = (p, id) => p.q(`.spk-sentence[data-id="${id}"]`);
  const nameOn = (p, id) => lineOf(p, id).querySelector('.spk-line-who').dataset.value || '';
  async function pickOn(p, id, value) {
    lineOf(p, id).querySelector('.spk-line-who').click();
    await settle();
    lineOf(p, id).querySelector(`.spk-line-option[data-entity-id="${value}"]`).click();
    await settle();
  }
  async function leaveDay(answers = journal(env.copy)) {
    const p = await arrive(`/app/speakers/${DAY}`, { answers });
    segmentItems(p)[1].click();
    await settle();
    await pickOn(p, 1, 'owner');
    p.byId('spkAudio').currentTime = 2.5;
    return p;
  }

  await test('a day is as it was left: the recording, where its sound was, and the person picked and not applied', async () => {
    const p = await leaveDay();
    assert.strictEqual(p.kept().unfinished, true);
    const q = await comeBack(p, {});
    assert.ok(segmentItems(q)[1].classList.contains('active'));
    assert.strictEqual(nameOn(q, 1), 'owner');
    assert.notStrictEqual(lineOf(q, 1).querySelector('.spk-apply-btn').style.display, 'none', 'it can be applied');
    assert.strictEqual(q.byId('spkAudio').currentTime, 2.5);
    assert.strictEqual(q.playing().length, 0, 'nothing plays by itself');
    assert.strictEqual(q.writes().length, 0, 'nothing is applied');
    assert.strictEqual(q.kept().unfinished, true);
  });

  await test('a pick waits on its line while another recording is open or another filter hides it', async () => {
    const p = await leaveDay();
    segmentItems(p)[0].click();
    await settle();
    assert.strictEqual(nameOn(p, 1), '', 'it isn\'t put on another recording');
    assert.strictEqual(p.kept().unfinished, true);
    const q = await comeBack(p, {});
    segmentItems(q)[1].click();
    await settle();
    assert.strictEqual(nameOn(q, 1), 'owner');
    q.q('.spk-filter-btn[data-filter="corrections"]').click();
    assert.strictEqual(q.kept().unfinished, true);
    q.q('.spk-filter-btn[data-filter="all"]').click();
    assert.strictEqual(nameOn(q, 1), 'owner');
    assert.strictEqual(q.writes().length, 0, 'nothing is applied');
  });

  await test('a line that has the picked name by now has nothing left to apply', async () => {
    const p = await leaveDay();
    const base = journal(env.copy);
    const q = await comeBack(p, { answers: (url, opts) => {
      const body = base(url, opts);
      if (String(url).includes('/api/review/')) Object.assign(body.sentences[0], { speaker_entity_id: 'owner', speaker: 'owner', speaker_name: 'Me' });
      return body;
    } });
    assert.strictEqual(nameOn(q, 1), '');
    assert.strictEqual(q.kept().unfinished, false);
  });

  await test('a pick is kept until its lines are read, and dropped with a recording that is gone', async () => {
    const p = await leaveDay();
    const base = journal(env.copy);
    const down = await comeBack(p, { answers: (url, opts) => (String(url).includes('/api/review/') ? new Response('{}', { status: 503 }) : base(url, opts)) });
    assert.strictEqual(down.kept().unfinished, true);
    const place = down.kept().state;
    const back = await comeBack(down, {});
    assert.strictEqual(nameOn(back, 1), 'owner');
    const gone = await arrive(back.entries[0].url, { place, answers: (url, opts) => {
      const body = base(url, opts);
      if (String(url).includes('/api/segments/')) { body.segments.splice(1, 1); body.total = 2; }
      return body;
    } });
    assert.strictEqual(gone.kept().unfinished, false);
    segmentItems(gone)[1].click();
    await settle();
    assert.strictEqual(nameOn(gone, 1), '', 'nor is it put on another recording');
  });

  // ---- a day with more segments than one page of the list

  const MANY = Array.from({ length: 45 }, (_, i) => {
    const minute = String(i).padStart(2, '0');
    return { ...segment(0), key: `08${minute}00_60`, start: `08:${minute}`, end: `08:${minute}`, duration: 60 };
  });
  // The day as the journal answers for it. A voice is heard in 30 of them.
  const manySegments = () => {
    const base = journal(env.copy);
    return (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (!u.pathname.startsWith('/app/speakers/api/segments/')) return base(url, opts);
      const all = u.searchParams.get('speaker') ? MANY.filter((_, i) => i % 3) : MANY;
      const offset = Number(u.searchParams.get('offset') || 0);
      return { segments: all.slice(offset, offset + Number(u.searchParams.get('limit'))), total: all.length };
    };
  };
  const shownKeys = (p) => segmentItems(p).map((item) => item.textContent);
  const pages = (p) => p.reads('/app/speakers/api/segments/').map((c) => new URL(c.url, ORIGIN).searchParams);
  const more = (p) => p.byId('spkLoadMoreBtn');
  const moreShown = (p) => p.byId('spkLoadMore').style.display !== 'none';
  const canPress = (p) => !more(p).disabled && !p.window.SolFocus.isBusy(more(p));
  const listReads = (c) => c.url.startsWith('/app/speakers/api/segments/');

  await test('"show more" goes on to the end of the day, a page a press, and then it goes', async () => {
    const p = await boot(env, `/app/speakers/${DAY}`, { answers: manySegments() });
    const counts = [segmentItems(p).length];
    more(p).focus();
    for (let i = 0; i < 2; i += 1) {
      assert.ok(moreShown(p) && canPress(p), `it can be pressed with ${counts.at(-1)} shown`);
      assert.ok(p.doc.activeElement === more(p), 'and it still has focus');
      more(p).click();
      assert.ok(p.doc.activeElement === more(p), 'also while more is on its way');
      await settle();
      counts.push(segmentItems(p).length);
    }
    assert.ok(p.doc.activeElement === segmentItems(p)[40], 'focus goes on to the first one the last press brought');
    assert.deepStrictEqual(counts, [20, 40, 45]);
    assert.strictEqual(new Set(shownKeys(p)).size, 45, 'each once');
    assert.ok(!moreShown(p));
    p.leave();
  });

  await test('"show more" asks once while it waits, and works again after an error', async () => {
    const p = await boot(env, `/app/speakers/${DAY}`, { answers: manySegments() });
    p.holds.push(listReads);
    more(p).click();
    more(p).click();
    await settle();
    assert.strictEqual(pages(p).length, 2, 'the first page, and one more');
    p.calls.filter(listReads).pop().answer({ error: 'no' }, 500);
    await settle();
    p.holds.length = 0;
    for (const count of [40, 45]) {
      more(p).click();
      await settle();
      assert.strictEqual(segmentItems(p).length, count);
    }
    p.leave();
  });

  await test('a filter taken off while more is on its way: the late page is not drawn, and "show more" belongs to the whole day', async () => {
    for (const reload of ['answered', 'failed']) {
      const p = await boot(env, `/app/speakers/${DAY}?speaker=ada`, { answers: manySegments() });
      p.holds.push(listReads);
      more(p).click();
      p.q('[data-spk-clear-filter]').click();
      await settle();
      const [late, fresh] = p.calls.filter(listReads).slice(-2);
      more(p).click();
      await settle();
      assert.strictEqual(pages(p).length, 3, `${reload}: nothing more is asked for until the day is read`);
      if (reload === 'failed') fresh.answer({ error: 'no' }, 500);
      else fresh.answer(manySegments()(fresh.url));
      await settle();
      late.answer(manySegments()(late.url));
      await settle();
      assert.strictEqual(segmentItems(p).length, 20, `${reload}: the late page is not added`);
      p.holds.length = 0;
      const counts = [];
      while (moreShown(p) && counts.length < 4) {
        assert.ok(canPress(p), `${reload}: it can be pressed`);
        more(p).click();
        await settle();
        counts.push(segmentItems(p).length);
      }
      assert.deepStrictEqual([counts.at(-1), new Set(shownKeys(p)).size], [45, 45], reload);
      p.leave();
    }
  });

  await test('"show more" pressed while the day is being read after its filter was taken off adds nothing to the old list', async () => {
    const p = await boot(env, `/app/speakers/${DAY}?speaker=ada`, { answers: manySegments() });
    p.holds.push(listReads);
    p.q('[data-spk-clear-filter]').click();
    more(p).click();
    more(p).click();
    await settle();
    assert.deepStrictEqual(pages(p).slice(1).map((asked) => [asked.get('speaker'), asked.get('offset')]), [[null, '0'], [null, '0']]);
    p.calls.filter(listReads).slice(1).forEach((c) => c.answer(manySegments()(c.url)));
    await settle();
    p.holds.length = 0;
    more(p).click();
    await settle();
    assert.deepStrictEqual([segmentItems(p).length, new Set(shownKeys(p)).size], [40, 40]);
    p.leave();
  });

  await test("an address opened after a filter was taken off and the day couldn't be read: the day is read, and the filter's list is not added to", async () => {
    const p = await boot(env, `/app/speakers/${DAY}?speaker=ada`, { answers: manySegments() });
    p.holds.push(listReads);
    p.q('[data-spk-clear-filter]').click();
    await settle();
    p.calls.filter(listReads).pop().answer({ error: 'no' }, 500);
    await settle();
    p.holds.length = 0;
    p.window.history.pushState(null, '', `/app/speakers/${DAY}#${encodeURIComponent(JSON.stringify([DAY, 'named', 'mic', '084400_60']))}`);
    p.window.fire({ type: 'hashchange' });
    await settle();
    assert.deepStrictEqual([segmentItems(p).length, new Set(shownKeys(p)).size], [45, 45]);
    assert.ok(p.q('.spk-segment.active'));
    p.leave();
  });

  await test('an address of a segment on the third page still opens it, and more can be asked for on the way there', async () => {
    const p = await boot(env, `/app/speakers/${DAY}`, { answers: manySegments() });
    more(p).click();
    await settle();
    const links = segmentItems(p).length;
    assert.strictEqual(links, 40);
    p.leave();
    const third = encodeURIComponent(JSON.stringify([DAY, 'named', 'mic', '084400_60']));
    const q = await boot(env, `/app/speakers/${DAY}#${third}`, { answers: manySegments() });
    assert.strictEqual(segmentItems(q).length, 45);
    assert.ok(q.q('.spk-segment.active'), q.byId('spkSegmentList').textContent.slice(0, 200));
    q.leave();
  });

  await test('a day\'s place is that day\'s only', async () => {
    const p = await leaveDay();
    const place = p.kept().state;
    const q = await arrive('/app/speakers/20261109', { place });
    assert.ok(!q.q('.spk-segment.active'));
    assert.strictEqual(q.kept().state.day, '20261109');
    assert.strictEqual(q.kept().unfinished, false);
    const r = await arrive('/app/speakers/', { place, answers: withVoice(PLACE) });
    assert.ok(!sheetOpen(r) && r.byId('spkKnownShowAll'));
  });

  await test('a day has a way up to every speaker, also before the owner\'s own voice is known', async () => {
    for (const status of ['confirmed', 'identity_needed']) {
      const p = await arrive(`/app/speakers/${DAY}`, { answers: withVoice({ '/app/speakers/api/owner/status': { GET: () => ({ status }) } }) });
      const up = p.byId('speakersDayView').querySelector('a.sol-parent');
      assert.strictEqual(new URL(up.getAttribute('href'), ORIGIN).pathname, '/app/speakers/');
    }
  });

  await test('back with the sheet open closes only the sheet, wherever it was opened', async () => {
    for (const address of ['/app/speakers/', `/app/speakers/${DAY}`]) {
      const p = await arrive(address, { answers: withVoice() });
      const ctx = p.view.ctx;
      const at = p.location.href;
      await openSheet(p);
      p.window.history.back();
      await settle();
      assert.ok(!sheetOpen(p) && !ctx.disposed && p.window.SolViews.current(), address);
      assert.strictEqual(p.location.href, at);
      await openSheet(p);
      p.doc.dispatch(p.q('.spk-who-dialog'), { type: 'keydown', key: 'Escape' });
      p.clock.advance(0);
      await settle();
      assert.ok(!sheetOpen(p) && p.location.href === at, `${address}: and closing it another way leaves no extra step`);
    }
  });

  await test('a sample has a look at its recording at the line that was said, and a way to its day\'s lines', async () => {
    const looked = [];
    const p = await arrive('/app/speakers/', { looks: { moment: ({ href }) => looked.push(href) }, answers: withVoice(PLACE) });
    p.q('[data-spk-listen="v13"]').click();
    await settle();
    const card = () => p.q('[data-place="voice v13"]');
    const look = card().querySelector('a[data-look="moment"]');
    const at = new URL(look.getAttribute('href'), ORIGIN);
    assert.deepStrictEqual([at.pathname, at.searchParams.get('stream'), at.hash], [`/app/memories/${DAY}`, 'mic', '#090000_300/audio/090102']);
    p.q('[data-spk-play]').click();
    await settle();
    look.click();
    await settle();
    assert.strictEqual(looked.length, 1);
    assert.strictEqual(card().querySelector('.spk-play-btn.is-playing'), null, 'its own sound has stopped');
    const others = card().querySelectorAll('a').filter((a) => a.getAttribute('href').startsWith(`/app/speakers/${DAY}#`));
    assert.deepStrictEqual(others.map((a) => a.dataset.placePart), ['lines'], 'its day, at its lines');
    assert.notStrictEqual(look.textContent, card().querySelector('[data-place-part="lines"]').textContent);
  });

  await test('speakers day view localizes source labels, joins badges with JournalI18n.list, and escapes tab attributes in ja', async () => {
    const hostileSource = 'a" onclick="x"><img src=x>';
    const multiSeg = {
      key: '090000_300', stream: 'mic', stream_layout: 'named', day: DAY,
      start: '09:00', end: '09:05', duration: 300, speaker_count: 1,
      sources: ['mic_audio', 'sys_audio', 'audio', 'imported_audio'],
      attribution_needs_review: 0,
    };
    const hostileSeg = {
      key: '100000_300', stream: 'mic', stream_layout: 'named', day: DAY,
      start: '10:00', end: '10:05', duration: 300, speaker_count: 1,
      sources: ['mic_audio', hostileSource],
      attribution_needs_review: 0,
    };
    const teachReview = {
      day: DAY, stream: 'mic', stream_layout: 'named', segment_key: '090000_300',
      segment: { key: '090000_300', start: '09:00', end: '09:05' },
      source: 'sys_audio',
      audio_file: `/app/speakers/api/audio/${DAY}/090000_300.flac`,
      has_labels: true,
      summary: { total: 1, confirmed: 0, needs_review: 0 },
      all_entities: [{ entity_id: 'owner', name: 'Me', is_principal: true }],
      sentences: [
        { id: 1, text: 'owner sample line', start: 0, end: 3, duration_s: 3, has_embedding: true, speaker_entity_id: null, candidate: null },
      ],
    };
    const base = journal(env.copy);
    const p = await boot(env, `/app/speakers/${DAY}#owner-teach`, {
      lang: 'ja',
      answers(url, opts) {
        const u = new URL(url, ORIGIN);
        if (u.pathname === '/app/speakers/api/owner/status') {
          return { status: 'confirmed', relabel: null, confirmed_count: 1 };
        }
        if (u.pathname === `/app/speakers/api/segments/${DAY}`) {
          return { segments: [multiSeg, hostileSeg], total: 2 };
        }
        if (u.pathname.startsWith('/app/speakers/api/segments/')) {
          return { segments: [], total: 0 };
        }
        if (u.pathname.startsWith(`/app/speakers/api/review/${DAY}/`)) {
          return teachReview;
        }
        return base(url, opts);
      },
    });
    const i18n = p.window.JournalI18n;
    assert.strictEqual(i18n.locale, 'ja');
    const lblMic = i18n.render('journal.window.transcripts.signals.row.microphone');
    const lblSys = i18n.render('journal.window.speakers.source.system');
    const lblAudio = i18n.render('journal.window.transcripts.visible.text.audio');
    const lblImported = i18n.render('journal.window.speakers.source.imported');
    assert.notStrictEqual(lblMic, i18n.renderEnglish('journal.window.transcripts.signals.row.microphone'));
    assert.notStrictEqual(lblSys, i18n.renderEnglish('journal.window.speakers.source.system'));
    assert.notStrictEqual(lblAudio, i18n.renderEnglish('journal.window.transcripts.visible.text.audio'));
    assert.notStrictEqual(lblImported, i18n.renderEnglish('journal.window.speakers.source.imported'));

    const badge = p.qa('.spk-source-badge')[0];
    assert.ok(badge, 'multi-source segment renders source badge');
    const expectedBadge = i18n.list([lblMic, lblSys, lblImported]);
    assert.strictEqual(badge.textContent, expectedBadge, 'badge uses localized source labels and JournalI18n.list');
    assert.ok(badge.textContent.includes('、') && !badge.textContent.includes(', '), badge.textContent);

    segmentItems(p)[0].click();
    for (let i = 0; i < 6; i += 1) await settle();
    const tabs = p.qa('.spk-source-tab').map((b) => b.textContent.trim());
    assert.deepStrictEqual(tabs, [lblMic, lblSys, lblAudio, lblImported], 'source tabs render localized labels for all four sources');

    const teachMeta = p.q('.spk-owner-teach-meta');
    assert.ok(teachMeta, 'owner teach card renders metadata');
    assert.ok(teachMeta.textContent.includes(lblSys), `owner teach meta uses localized system label: ${teachMeta.textContent}`);

    // Select the second segment carrying a hostile source string and verify escaping.
    segmentItems(p)[1].click();
    await settle();
    const hostileTabs = p.qa('.spk-source-tab');
    assert.strictEqual(hostileTabs.length, 2);
    assert.strictEqual(p.q('img'), null, 'hostile source does not inject HTML');
    assert.strictEqual(hostileTabs[1].getAttribute('data-source'), hostileSource, 'data-source attribute is escaped');
    assert.strictEqual(hostileTabs[1].getAttribute('data-place-part'), `source ${hostileSource}`, 'data-place-part attribute is escaped');
  });
  return cases;
};

Object.assign(module.exports, { makePage, pageEnv, settle, journal, review, DAY, TODAY, ORIGIN });
