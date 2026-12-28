// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Network on the view contract, under plain Node: the real fragment's mount
// and the real pairing ceremony, through the real view contract, read store
// and router, in a stand-in page with events, focus, a history and a clock the
// cases move by hand. network_pairing_dom.js runs these after its own cases.
// Every compare is of plain values, ids or tag names: never an element.

const assert = require('assert');
const { answerQuestion } = require('./question_controls.js');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext, portalEnglishNoticeLocales } = require('./journal_catalog_dom.js');
const { loadMoves } = require('./moves_dom.js');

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
  const not = /^([^:]+):not\(([^()]+)\)$/.exec(part);
  if (not) return simpleMatch(el, not[1]) && !simpleMatch(el, not[2]);
  const re = /:nth-child\((\d+)\)|([a-zA-Z][a-zA-Z0-9-]*)|#([\w-]+)|\.([\w-]+)|\[([\w-]+)(?:=["']?([^\]"']*)["']?)?\]/g;
  let m;
  let any = false;
  while ((m = re.exec(part))) {
    any = true;
    if (m[1]) {
      if (!el.parentNode || el.parentNode.children.indexOf(el) + 1 !== Number(m[1])) return false;
      continue;
    }
    m.splice(1, 1);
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
    const parts = one.trim().replace(/\s*>\s*/g, ' > ').split(/\s+/);
    if (!simpleMatch(el, parts[parts.length - 1])) return false;
    let at = el.parentNode;
    for (let i = parts.length - 2; i >= 0; i -= 1) {
      // `a > b`: the parent itself must match.
      if (parts[i] === '>') {
        i -= 1;
        if (!(at && at.nodeType === 1 && simpleMatch(at, parts[i]))) return false;
        at = at.parentNode;
        continue;
      }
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
  get parentElement() { return this.parentNode && this.parentNode.nodeType === 1 ? this.parentNode : null; }
  get firstElementChild() { return this.children[0] || null; }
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
  matches(selector) { return matches(this, selector); }
  closest(selector) {
    for (let at = this; at && at.nodeType === 1; at = at.parentNode) if (matches(at, selector)) return at;
    return null;
  }
  get open() { return this.hasAttribute('open'); }
  set open(v) { this.toggleAttribute('open', !!v); }
  checkVisibility() {
    if (!this.isConnected) return false;
    for (let at = this; at && at.nodeType === 1; at = at.parentNode) {
      if (at.hasAttribute('hidden') || at.style.display === 'none') return false;
      // A closed disclosure shows only its summary.
      const parent = at.parentNode;
      if (parent && parent.tagName === 'DETAILS' && !parent.hasAttribute('open') && at.tagName !== 'SUMMARY') return false;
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
  scrollIntoView() { this.ownerDocument.scrolledTo = this.id || this.tagName; }
  // As in Chromium: content in a closed <details> still has boxes, while
  // checkVisibility() says it isn't shown.
  getClientRects() {
    if (!this.isConnected) return [];
    for (let at = this; at && at.nodeType === 1; at = at.parentNode) {
      if (at.hasAttribute('hidden') || at.style.display === 'none') return [];
    }
    return [{ width: 1, height: 1 }];
  }
  set outerHTML(html) { const holder = new Element(this.ownerDocument, "div"); parseInto(this.ownerDocument, holder, html); const parent = this.parentNode; if (!parent) return; const at = parent.childNodes.indexOf(this); parent.removeChild(this); holder.childNodes.forEach((n) => { n.parentNode = parent; }); parent.childNodes.splice(at, 0, ...holder.childNodes); }
  focus() {
    if (!this.isConnected || !this.checkVisibility()) return;
    // The shell's modal layer: outside an open dialog the page is inert,
    // its ancestors excepted, until the layer reconciles.
    const dialog = this.ownerDocument.inertDialog;
    if (dialog && !dialog.contains(this) && !this.contains(dialog)) return;
    this.ownerDocument.activeElement = this;
  }
  blur() { if (this.ownerDocument.activeElement === this) this.ownerDocument.activeElement = this.ownerDocument.body; }
  // A click with the browser's default: a link nobody prevented loads.
  click(init = {}) {
    const event = this.ownerDocument.dispatch(this, Object.assign({ type: 'click', button: 0 }, init));
    if (!event.defaultPrevented) {
      const link = this.closest('a[href]');
      if (link) this.ownerDocument.loads.push(link.href);
    }
    return event;
  }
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
  doc.title = 'network - journal';
  doc.readyState = 'complete';
  doc.hidden = false;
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
  // The browser's focus fixup: focus on something hidden, taken out or turned
  // off reads as the page itself.
  let focused = doc.body;
  Object.defineProperty(doc, 'activeElement', {
    get() {
      if (!focused || focused === doc.body) return doc.body;
      if (!focused.isConnected || !focused.checkVisibility() || focused.disabled) return doc.body;
      return focused;
    },
    set(node) { focused = node; },
  });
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

function apiError(status, body) {
  const error = new Error(body?.detail || body?.error || `HTTP ${status}`);
  error.status = status;
  error.payload = body;
  error.reasonCode = body?.reason_code;
  return error;
}


// ---- the journal the page reads

const DELIVERED = {
  cid: 'sha256:delivered', cid_short: 'delivered', display_label: 'suze', role: 'device', state: 'connected', capture_state: 'active',
  last_seen_at: '2026-11-13T10:00:00Z', last_accepted_ingest_at: '2026-11-13T10:00:00Z', paired_at: '2026-07-02T18:23:01Z',
  failing: false, owner_label: null, can_forget: false,
};
const NEVER = {
  cid: 'sha256:never', cid_short: 'never', display_label: 'old phone', role: 'device', state: 'disconnected', capture_state: 'no_capture',
  last_seen_at: null, last_accepted_ingest_at: null, paired_at: '2026-07-02T18:23:01Z', failing: false, owner_label: null, can_forget: true,
};

function material() {
  return {
    nonce: 'nonce-a', pair_link: 'https://go.example/p#ALPHANUMERIC', expires_in: 125, device_label: 'sample device',
    ca_fingerprint: 'abcdef0123456789', home_address_is_public: false,
  };
}

// Answers by address and method. `undefined` leaves the request out.
function journal(copy, overrides = {}) {
  return (url, opts) => {
    const u = new URL(url, ORIGIN);
    const method = String(opts?.method || 'GET').toUpperCase();
    const key = `${method} ${u.pathname}`;
    if (key in overrides) return typeof overrides[key] === 'function' ? overrides[key](u, opts) : overrides[key];
    switch (key) {
      case 'GET /app/network/api/state': return { posture: 'direct', link_copy: copy };
      case 'GET /app/network/api/status': return { posture: 'direct', reachability: 'online', device_addresses: [], vpn: null, home_address: '192.168.1.5:7657', home_candidates: [] };
      case 'GET /app/network/api/private-link': return { state: 'not_enabled' };
      case 'GET /app/network/api/local-network': return { open: true, can_change: true, windows_asks: false, listening_on: 'local_network', agents_on_network: false };
      case 'GET /app/network/api/identity': return { availability: 'none' };
      case 'GET /app/network/api/clients': return { clients: [DELIVERED, NEVER] };
      case 'GET /app/network/api/pair/nonce-status': return { present: true, used: false };
      case 'POST /app/network/pair-start': return material();
      case 'POST /app/network/local-network/open': return { open: true, can_change: true, windows_asks: false, listening_on: 'local_network' };
      case 'POST /app/network/private-link/enable': return { operation: { phase: 'waiting', portal_url: 'https://services.example/consent' } };
      default: break;
    }
    if (method === 'DELETE' && u.pathname.startsWith('/app/network/api/clients/')) return {};
    if (method === 'POST' && /\/forget$/.test(u.pathname)) return {};
    return {};
  };
}

// ---- one page with network in it

function makePage(env, address = '/app/network/', { answers, arrival = null, place = null, lang = null } = {}) {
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
  if (lang) doc.documentElement.lang = lang;
  doc.loads = loads;
  const clock = makeClock();
  // The page's own time moves only with that clock.
  const startedAt = Date.now();
  const calls = [];
  const errors = [];
  const shown = [];
  const opened = [];
  const linkListeners = new Set();
  const notices = [];
  const dismissed = [];
  const linkHears = new Set();
  let linkLost = false;
  const observers = [];
  const visible = new Set();
  let reconciles = 0;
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
    back() {
      if (index > 0) {
        index -= 1;
        location.set(entries[index].url);
        window.fire({ type: 'popstate', state: entries[index].state });
      }
    },
  };
  window.scrollY = 0;
  window.scrollTo = (_x, y) => { window.scrollY = y; };
  window.location = location;
  window.document = doc;
  window.setTimeout = clock.setTimeout;
  window.clearTimeout = clock.clearTimeout;
  window.setInterval = clock.setInterval;
  window.clearInterval = clock.clearInterval;
  window.requestAnimationFrame = (fn) => clock.setTimeout(fn, 16);
  window.matchMedia = () => ({ matches: false });
  const kept = new Map();
  window.sessionStorage = {
    getItem: (key) => (kept.has(key) ? kept.get(key) : null),
    setItem: (key, value) => { kept.set(key, String(value)); },
    removeItem: (key) => { kept.delete(key); },
  };
  window.CONVEY_COPY = { RELOAD_HINT: 'reload to try again.', STILL_WORKING: 'still working…', CONSOLE_SUMMARY_REQUEST_FAILED: "couldn't finish that request." };
  window.SurfaceState = {
    loading: ({ text = 'loading…' } = {}) => `<div class="surface-state surface-state--loading" role="status"><span class="surface-state-text">${text}</span></div>`,
    error: ({ heading = '', retry, detail } = {}) => { if (detail && process.env.NET_DBG) console.log('DBG2', String(detail.stack || detail).slice(0, 600)); return `<div class="surface-state surface-state--error" role="alert"><h2 class="surface-state-heading">${heading}</h2>${retry ? '<button type="button" class="surface-state-retry">try again</button>' : ''}</div>`; },
    empty: ({ heading = '', desc = '', action = '' } = {}) => `<div class="surface-state surface-state--empty"><h3>${heading}</h3><p>${desc}</p>${action}</div>`,
    replaceLoading(id, html) { const node = doc.getElementById(id); if (node) node.innerHTML = html; },
    serverMessageFrom: (err) => err?.serverMessage || '',
  };
  window.JournalFormat = { day: (key) => `day ${key}`, timestamp: (ts) => String(ts) };
  window.relativeTime = () => '2 minutes';
  // As the shell's own: it rests with the page, and runs once on the return.
  window.AppServices = {
    escapeHtml: (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;'),
    visibleInterval(fn, ms) {
      const id = clock.setInterval(() => { if (!window.solContinuity.resting()) fn(); }, ms);
      const stopReturn = window.solContinuity.onReturn(() => fn());
      visible.add(id);
      return () => { clock.clearInterval(id); stopReturn(); visible.delete(id); };
    },
    notifications: {
      show: (notice) => { notices.push(notice); return notices.length; },
      dismiss: (id) => { dismissed.push(notices[id - 1].title); },
    },
  };
  window.logError = (error, context) => { errors.push({ error, context }); };
  window.showError = (text) => {
    shown.push(text);
    doc.getElementById('errorMessage').textContent = text;
    doc.getElementById('errorModal').hidden = false;
  };
  window.solstoneOutside = { openDelayed: (url) => opened.push(url) };
  window.ConveyModalLayer = { reconcile() { reconciles += 1; } };
  window.appEvents = {
    buildChanged: () => false,
    onConnectionState: () => () => {},
    linkLost: () => linkLost,
    onLink(fn) { linkHears.add(fn); return () => linkHears.delete(fn); },
    verify: async () => !linkLost,
    listen(tract, fn) { const entry = { tract, fn }; linkListeners.add(entry); return () => linkListeners.delete(entry); },
  };
  window.qrcode = () => ({ addData() {}, make() {}, createSvgTag() { return '<svg></svg>'; }, getModuleCount() { return 23; } });
  window.__SOL_ENTRY_TABLE__ = { views: { network: { contract: true, fragment: '/app/network/workspace', scripts: [], styles: [] } } };
  window.solShellData = { apps: [{ name: 'network', label: 'network', workspace_url: '/app/network/workspace' }] };

  const serve = answers || journal(env.copy);
  const ask = (url, opts = {}) => new Promise((resolve, reject) => {
    const u = new URL(url, current.href);
    const call = {
      url: u.pathname + u.search,
      method: String(opts?.method || 'GET').toUpperCase(),
      body: opts?.body,
      aborted: false, settled: false,
      answer(body, status = 200) {
        if (call.settled) return;
        call.settled = true;
        resolve(new Response(JSON.stringify(body), { status }));
      },
      // The status arrived, and the link went before the body did.
      cut(status = 200) {
        if (call.settled) return;
        call.settled = true;
        resolve(new Response(new ReadableStream({ start(c) { c.error(new TypeError('network error')); } }), { status }));
      },
      fail(error) { if (!call.settled) { call.settled = true; reject(error); } },
    };
    if (opts?.signal) {
      const onAbort = () => { call.aborted = true; call.fail(abortError()); };
      if (opts.signal.aborted) onAbort();
      else opts.signal.addEventListener('abort', onAbort, { once: true });
    }
    calls.push(call);
    if (linkLost) { Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch'))); return; }
    const value = page.hold(call) ? undefined : serve(url, opts, call);
    if (value !== undefined) Promise.resolve().then(() => call.answer(value, page.status(call)));
  });
  window.fetch = ask;

  class ResizeObserverShim {
    constructor(fn) { this.fn = fn; this.on = false; observers.push(this); }
    observe() { this.on = true; }
    disconnect() { this.on = false; }
  }

  parseInto(doc, doc.body, '<nav id="app-rail"><a href="/app/home/">home</a><a href="/app/network/">network</a></nav><main id="main-content" tabindex="-1"></main><div id="view-announcer"></div>');
  const main = doc.getElementById('main-content');
  parseInto(doc, doc.body, '<div id="errorModal" hidden><button class="close"></button><pre id="errorMessage"></pre></div>');
  doc.querySelector('#errorModal .close').addEventListener('click', () => { doc.getElementById('errorModal').hidden = true; });

  const page = {
    env, window, doc, main, clock, calls, errors, shown, opened, loads, observers,
    notices, dismissed,
    holds: [],
    statuses: [],
    // The link goes, or comes back, as the live stream finds out.
    setLink(lost) { linkLost = lost; [...linkHears].forEach((fn) => fn(lost)); },
    hold(call) { return page.holds.some((test) => test(call)); },
    status(call) { const hit = page.statuses.find(([test]) => test(call)); return hit ? hit[1] : 200; },
    windowKeys: () => Object.keys(window).sort(),
    byId: (id) => doc.getElementById(id),
    q: (s) => doc.querySelector(s),
    reads: (prefix) => calls.filter((c) => c.method === 'GET' && c.url.startsWith(prefix)),
    writes: () => calls.filter((c) => c.method !== 'GET'),
    links: () => linkListeners.size,
    visibleIntervals: () => visible.size,
    liveObservers: () => observers.filter((o) => o.on).length,
    reconciles: () => reconciles,
    place() {
      main.replaceChildren();
      parseInto(doc, main, env.markup);
    },
    loadScript() {
      vm.runInContext(env.script, context, { filename: 'network-workspace.js' });
    },
    async mount() {
      page.ready = [];
      page.view = await window.SolViews.mount('network', { reportReady: (s) => page.ready.push(s) });
      await settle();
      return page.view;
    },
    // Another view takes the page, as the router's move and place() do.
    leave(next = '/app/home/') {
      window.history.pushState({ solRoute: { id: 'r' + entries.length, owner: 'router' } }, '', next);
      window.SolViews.dispose();
      main.replaceChildren();
      parseInto(doc, main, '<section id="home"><h1>home</h1></section>');
    },
    // Back onto network in the same document, as a move to it does.
    async arrive(addressAgain = '/app/network/', mode = 'push') {
      window.history.pushState({ solRoute: { id: 'a' + entries.length, owner: 'router' } }, '', addressAgain);
      arrivalMode = mode;
      page.place();
      return page.mount();
    },
    press(node) { return node.click(); },
  };
  let arrivalMode = arrival;

  const context = journalContext({
    window, document: doc, location, history: window.history,
    URL, URLSearchParams, AbortController, AbortSignal, DOMException, WeakMap, Map, Set, Promise, TextEncoder,
    // The page's waits vary a little by chance; here they are always the same.
    console, Math: Object.create(Math, { random: { value: () => 0.5 } }), Number, String, Object, Array, Boolean, Date: class extends Date {
      constructor(...args) { super(...(args.length ? args : [startedAt + clock.now()])); }
      static now() { return startedAt + clock.now(); }
    }, Intl, JSON, Error, TypeError, RegExp, Uint8Array, Symbol,
    Headers, Response, ReadableStream, TextDecoder,
    sessionStorage: window.sessionStorage,
    setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout,
    setInterval: clock.setInterval, clearInterval: clock.clearInterval,
    performance: { mark() {}, clearMarks() {} },
    fetch: window.fetch,
    confirm: () => { throw new Error("browser confirm is forbidden"); },
    navigator: { clipboard: { writeText: async () => {} } },
    CSS: { escape: (s) => String(s).replace(/["\\]/g, '\\$&') },
    ResizeObserver: ResizeObserverShim,
  });
  context.self = window;
  const shell = path.join(env.manifestDir, 'assets/static');
  // Reads, changes and the view's lifetime are the shell's own.
  for (const name of ['api.js', 'store.js', 'continuity.js', 'views.js', 'writes.js']) {
    if (name === 'views.js') loadMoves(context);
    vm.runInContext(fs.readFileSync(path.join(shell, name), 'utf8'), context, { filename: name });
  }
  vm.runInContext(fs.readFileSync(path.join(shell, 'router.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(shell, 'question.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(shell, 'focus.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(shell, 'device_card.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(shell, 'notice_context.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(env.manifestDir, 'assets/network/network.js'), 'utf8'), context);
  ['SolStore', 'SolViews', 'solRouter', 'SolDeviceCard', 'SolNotice', 'NetworkRender'].forEach((name) => { window[name] = context.window[name] || context[name]; });
  // Coming back: the shell gives the view what it saved as it was left (places.js).
  if (place) {
    vm.runInContext(fs.readFileSync(path.join(shell, 'places.js'), 'utf8'), context);
    window.solPlaces = { ...(context.window.solPlaces || context.solPlaces), arriving: () => place };
  }
  // The state is written down. What stands for words on their way is not.
  page.kept = () => {
    const { out, ...kept } = window.SolViews.current().ctx.kept.save();
    return { ...JSON.parse(JSON.stringify(kept)), out };
  };
  // How the view arrived: the real router's answer, set by the case.
  window.solRouter = Object.assign({}, window.solRouter, { arrival: () => arrivalMode });
  page.setArrival = (mode) => { arrivalMode = mode; };
  page.context = context;
  return page;
}

function flush() {
  return new Promise((resolve) => setImmediate(resolve));
}

async function settle() {
  for (let i = 0; i < 12; i += 1) await flush();
}

// Time on the page, a second at a time, with what each one starts let finish:
// a read that got no answer is asked again after a while.
async function pass(p, ms) {
  for (let left = ms; left > 0; left -= 1000) {
    p.clock.advance(Math.min(1000, left));
    await settle();
  }
}

async function boot(env, address, options) {
  const p = makePage(env, address, options);
  p.loadScript();
  p.place();
  await p.mount();
  await settle();
  return p;
}

function cards(p) {
  return p.byId('clientsList').querySelectorAll('.client-card');
}

function focusOn(p) {
  const active = p.doc.activeElement;
  return active ? (active.id ? `${active.tagName}#${active.id}` : active.tagName) : 'none';
}

const GONE = ['LinkCopy', 'linkPairingCeremony', 'loadClients', 'unpairClient', 'clientsList', 'escapeHtml', 'renderClients',
  'clientLabels', 'clientsEpoch', 'landOnDevices', 'forgetDevice', 'initClients', 'initLinkWorkspace', 'showToast'];

// Run from network_pairing_dom.js: answers with the number of cases.
module.exports = async function networkContractCases(manifestDir, copy) {
  const workspace = fs.readFileSync(path.join(manifestDir, 'assets/network/workspace.html'), 'utf8');
  const scriptStart = workspace.indexOf('<script>\n(function () {\n  function mountNetwork(ctx) {');
  assert.ok(scriptStart > 0, 'the fragment has its one inline mount');
  const scriptEnd = workspace.indexOf('</script>', scriptStart);
  const script = workspace.slice(scriptStart + '<script>'.length, scriptEnd);
  const markup = workspace.slice(0, scriptStart)
    .replace(/<style>[\s\S]*?<\/style>/g, '')
    .replace(/<script[^>]*><\/script>/g, '')
    .replace(/<link[^>]*>/g, '');
  const env = { manifestDir, script, markup, copy };

  await test('the fragment is a contract view with its two first reads, and no handler in it names a global', async () => {
    assert.ok(workspace.includes('<!-- view-contract -->'));
    assert.ok(workspace.includes('<!-- first-read: /app/network/ -> /app/network/api/state /app/network/api/clients -->'));
    assert.ok(!/\son[a-z]+="/.test(workspace), 'no inline handler attribute in the markup or the drawn cards');
    assert.ok((workspace.match(/<script>/g) || []).length === 1, 'one inline script');
  });

  await test('the script only registers: nothing reads, draws or listens at load', async () => {
    const p = makePage(env);
    p.place();
    const keys = p.windowKeys();
    const listeners = [p.window.listenerCount(), p.doc.listenerCount()];
    p.loadScript();
    assert.ok(p.calls.length === 0, 'no read at load');
    assert.deepStrictEqual(p.windowKeys(), keys, 'nothing is added to the window');
    assert.deepStrictEqual([p.window.listenerCount(), p.doc.listenerCount()], listeners, 'no listener at load');
    assert.ok(p.window.SolViews.registered('network') === true);
    assert.ok(p.clock.live() === 0, 'no timer at load');
  });

  await test('what the view needs before it opens is what mounting it asks for, by the address being opened', async () => {
    for (const [address, wanted] of [
      ['/app/network/', ['/app/network/api/state']],
      ['/app/network/#devices', ['/app/network/api/state']],
      ['/app/network/devices/a%20b', ['/app/network/api/state', '/app/network/api/clients']],
      ['/app/network/devices/a%20b/', ['/app/network/api/state', '/app/network/api/clients']],
    ]) {
      const p = makePage(env, address);
      let definition = null;
      const { register } = p.window.SolViews;
      p.window.SolViews.register = (name, given) => { definition = given; register(name, given); };
      p.loadScript();
      const asked = [];
      const { pathname, search, hash } = new URL(address, ORIGIN);
      // The page is still the old view's while this runs.
      p.window.location.set('/app/home/');
      await definition.needs({ view: 'network', pathname, search, hash }, async (url) => { asked.push(url); return {}; });
      p.window.location.set(address);
      assert.deepStrictEqual(asked, wanted, address);
      p.place();
      await p.mount();
      for (const url of asked) assert.ok(p.calls.some((call) => call.method === 'GET' && call.url === url), `${address} asks for ${url}`);
      await assert.rejects(definition.needs({ pathname, search, hash }, async () => { throw new Error('no answer'); }));
    }
  });

  await test('a mount reads each address once, through the store, draws the list and reports ready once', async () => {
    const p = await boot(env);
    for (const url of ['/app/network/api/state', '/app/network/api/clients', '/app/network/api/status', '/app/network/api/private-link', '/app/network/api/local-network', '/app/network/api/identity']) {
      assert.ok(p.reads(url).length === 1, `${url} is read once (${p.reads(url).length})`);
    }
    assert.ok(cards(p).length === 2, 'both devices are drawn');
    assert.ok(p.byId('link-dashboard-content').hidden === false, 'the page is shown');
    assert.deepStrictEqual(p.ready, ['content']);
    assert.ok(p.visibleIntervals() === 3, 'the two 15 s polls and the clients poll pause while the page is hidden');
    assert.ok(p.errors.length === 0, 'no error logged');
  });

  await test('dispose leaves no listener, timer, poll, read, observer, subscription or global, and network mounts again', async () => {
    const p = makePage(env, '/app/network/#devices');
    p.loadScript();
    p.place();
    // From a document's first change on, the shell listens for what may cut one off. That one is its own, and stays.
    await p.window.apiJson('/app/network/pair-start', { method: 'POST', body: '{}' });
    const keys = p.windowKeys();
    const counts = [p.window.listenerCount(), p.doc.listenerCount()];
    p.holds.push((call) => call.url.startsWith('/app/network/api/pair/nonce-status'));
    await p.mount();
    p.clock.advance(0);
    assert.ok(p.liveObservers() === 1, 'the #devices landing watches the page');
    assert.ok(p.window.listenerCount() > counts[0], 'the landing listens for the owner on the window');
    p.press(p.q('[data-pairing-action="open"]'));
    await settle();
    assert.ok(p.byId('link-pairing-material').hidden === false, 'the code is shown');
    assert.ok(p.links() === 1, 'the ceremony hears the stream');
    const view = p.view;
    const held = view.ctx.held();
    assert.ok(held.listeners >= 5 && held.intervals >= 1 && held.timeouts >= 1, 'listeners, the tick and the expiry are the mount\'s');
    p.leave();
    assert.deepStrictEqual(JSON.parse(JSON.stringify(view.ctx.held())), { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 });
    assert.deepStrictEqual([p.window.listenerCount(), p.doc.listenerCount()], counts, 'every window and document listener is gone');
    assert.ok(p.clock.live() === 0, `every timer and poll is gone (${p.clock.live()} live)`);
    assert.ok(p.visibleIntervals() === 0, 'every poll is stopped');
    assert.ok(p.liveObservers() === 0, 'the landing\'s observer is disconnected');
    assert.ok(p.links() === 0, 'no stream subscription');
    assert.ok(p.reconciles() >= 1, 'the modal layer is reconciled');
    assert.deepStrictEqual(p.windowKeys(), keys, 'nothing stays on the window');
    for (const name of GONE) assert.ok(!(name in p.window) && !(name in p.context), `${name} is not a global`);
    p.clock.advance(60000);
    await settle();
    assert.ok(p.byId('home') !== null && p.byId('link-pairing-qr') === null, 'no QR or link is left in the page');
    const before = p.calls.length;
    // And again, in the same document.
    await p.arrive('/app/network/');
    assert.ok(cards(p).length === 2, 'a second mount in one document draws the list');
    assert.ok(p.calls.length - before === 6, `the second mount reads each address once (${p.calls.length - before})`);
    assert.deepStrictEqual(p.ready, ['content']);
    assert.ok(p.errors.length === 0, 'no error logged');
  });

  await test('a mount that throws part-way takes back what it added', async () => {
    const p = makePage(env);
    p.loadScript();
    p.place();
    p.byId('clientsList').remove();
    const counts = [p.window.listenerCount(), p.doc.listenerCount()];
    await assert.rejects(p.window.SolViews.mount('network', {}));
    assert.deepStrictEqual([p.window.listenerCount(), p.doc.listenerCount()], counts, 'the listeners it added are gone');
    assert.ok(p.window.SolViews.current() === null);
    assert.ok(p.clock.live() === 0, 'no timer left');
  });

  await test('view:ready once: a failed state read, then its "try again"', async () => {
    const p = makePage(env);
    p.statuses.push([(call) => call.url === '/app/network/api/state' && p.reads('/app/network/api/state').length === 1, 500]);
    p.loadScript();
    p.place();
    await p.mount();
    assert.deepStrictEqual(p.ready, ['error']);
    p.press(p.byId('link-state-gate').querySelector('.surface-state-retry'));
    await settle();
    assert.ok(p.byId('link-dashboard-content').hidden === false, 'the page is shown after "try again"');
    assert.deepStrictEqual(p.ready.map((state) => state === 'error'), [true, false], 'and it says it has come');
  });

  await test('reads out when the view goes are aborted, and their late answers draw nothing', async () => {
    const p = makePage(env);
    p.holds.push((call) => call.method === 'GET');
    p.loadScript();
    p.place();
    await p.mount();
    const out = p.calls.filter((c) => c.method === 'GET');
    assert.ok(out.length === 2, 'state and clients are out');
    p.leave();
    assert.ok(out.every((c) => c.aborted), 'both are aborted');
    out.forEach((c) => c.answer(journal(copy)(c.url, { method: 'GET' })));
    await settle();
    assert.ok(p.calls.length === 2, 'nothing more is asked');
    assert.deepStrictEqual(p.ready, [], 'no readiness from a view that has gone');
    assert.ok(p.byId('home') !== null && p.errors.length === 0, 'the next view is untouched');
  });

  await test('a nonce read out when the owner leaves with the code shown is aborted, and the code\'s clock stops', async () => {
    const p = await boot(env);
    p.holds.push((call) => call.url.startsWith('/app/network/api/pair/nonce-status'));
    p.press(p.q('[data-pairing-action="open"]'));
    await settle();
    p.press(p.byId('link-pairing-check'));
    await settle();
    const nonce = p.reads('/app/network/api/pair/nonce-status')[0];
    assert.ok(nonce && !nonce.settled, 'the nonce read is out');
    p.leave();
    assert.ok(nonce.aborted, 'the nonce read is aborted');
    await settle();
    assert.ok(p.clock.live() === 0 && p.links() === 0, 'the tick, the expiry and the subscription are gone');
    assert.ok(p.byId('link-pairing-link-value') === null, 'no pairing link is left in the page');
  });

  await test('a paired view shows read-only closed network status without offering local-only changes', async () => {
    const answers = journal(copy, {
      'GET /app/network/api/local-network': {
        open: false, can_change: false, windows_asks: true, listening_on: 'this_pc',
        host_capabilities: { same_computer_pairing: true },
      },
      'POST /app/network/pair-start': { reason_code: 'local_network_closed' },
    });
    const p = await boot(env, '/app/network/', { answers });
    p.statuses.push([(call) => call.url === '/app/network/pair-start', 409]);
    assert.strictEqual(p.byId('link-local-network').hidden, false, 'read-only status stays visible when applies');
    assert.strictEqual(p.byId('link-local-network-state').textContent, copy.LOCAL_NETWORK_THIS_PC);
    assert.strictEqual(p.byId('link-local-network-note').hidden, false);
    assert.strictEqual(p.byId('link-local-network-note').textContent, copy.LOCAL_NETWORK_PAIRED_CLOSED_NOTE);
    assert.ok(!p.byId('link-local-network-note').textContent.includes(copy.LOCAL_NETWORK_WINDOWS_ASKS_NOTE));
    const toggle = p.byId('link-local-network-toggle');
    assert.strictEqual(toggle.hidden, true, 'toggle is hidden on paired views');
    assert.strictEqual(toggle.parentElement.hidden, true, 'toggle wrapper is hidden on paired views');
    assert.strictEqual(p.errors.length, 0, 'the status read is not a diagnostic error');
    p.press(toggle);
    await settle();
    assert.strictEqual(p.writes().length, 0, 'a hidden control cannot change the network');
    p.press(p.q('[data-pairing-action="open"]'));
    await settle();
    const writesAfterPairStart = p.writes().length;
    const bodyEl = p.q('#link-pairing-unavailable p');
    assert.strictEqual(bodyEl.getAttribute('data-copy'), 'PAIR_LOCAL_NETWORK_CLOSED_PAIRED_BODY');
    assert.strictEqual(bodyEl.textContent, copy.PAIR_LOCAL_NETWORK_CLOSED_PAIRED_BODY);
    assert.ok(typeof copy.PAIR_LOCAL_NETWORK_CLOSED_PAIRED_BODY === 'string' && copy.PAIR_LOCAL_NETWORK_CLOSED_PAIRED_BODY.length > 0);
    assert.ok(!bodyEl.textContent.includes(copy.LOCAL_NETWORK_WINDOWS_ASKS_NOTE));
    assert.strictEqual(p.q('[data-pairing-action="local-network-open"]').hidden, true, 'pairing offers no local-network write');
    assert.strictEqual(p.q('[data-pairing-action="this-computer"]').hidden, true, 'pairing offers no same-computer link remotely');
    assert.strictEqual(p.q('[data-pairing-action="private-link-repair"]').hidden, false, 'pairing offers relay setup');
    assert.strictEqual(p.q('[data-pairing-action="private-link-repair"]').getAttribute('data-copy'), 'MODE_HOSTED_SETUP_CTA');
    p.press(p.q('[data-pairing-action="local-network-open"]'));
    p.press(p.q('[data-pairing-action="this-computer"]'));
    await settle();
    assert.strictEqual(p.writes().length, writesAfterPairStart, 'hidden pairing actions issue zero writes');
    p.leave();
  });

  await test('paired open non-Windows hides local-network block; paired open Windows hides toggle with zero confirm dialog', async () => {
    const hiddenAnswers = journal(copy, {
      'GET /app/network/api/local-network': { open: true, can_change: false, windows_asks: false, listening_on: 'local_network' },
    });
    const pHidden = await boot(env, '/app/network/', { answers: hiddenAnswers });
    assert.strictEqual(pHidden.byId('link-local-network').hidden, true);
    pHidden.leave();

    const winAnswers = journal(copy, {
      'GET /app/network/api/local-network': { open: true, can_change: false, windows_asks: true, listening_on: 'local_network' },
    });
    const pWin = await boot(env, '/app/network/', { answers: winAnswers });
    assert.strictEqual(pWin.byId('link-local-network').hidden, false);
    assert.strictEqual(pWin.byId('link-local-network-toggle').hidden, true);
    assert.strictEqual(pWin.byId('link-local-network-toggle').parentElement.hidden, true);
    pWin.press(pWin.byId('link-local-network-toggle'));
    await settle();
    assert.strictEqual(pWin.writes().length, 0);
    assert.ok(pWin.q('.convey-question') === null, 'pressing hidden toggle opens no close confirmation');
    pWin.leave();
  });

  await test('workspace stylesheet defines top-level [hidden] display:none overrides for local-network toggle and wrapper', async () => {
    const html = fs.readFileSync(path.join(manifestDir, 'assets/network/workspace.html'), 'utf8');
    const styleBlocks = [...html.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/gi)].map((m) => m[1]);
    const stripped = styleBlocks.join('\n')
      .replace(/\/\*[\s\S]*?\*\//g, '')
      .replace(/@media[^{]*\{(?:[^{}]*|\{[^{}]*\})*\}/g, '');
    assert.match(stripped, /\.link-handoff\[hidden\]\s*\{[^}]*\bdisplay\s*:\s*none\b/, '.link-handoff[hidden] hides flex wrapper');
    assert.match(stripped, /\.link-btn-primary\[hidden\]\s*\{[^}]*\bdisplay\s*:\s*none\b/, '.link-btn-primary[hidden] hides inline-flex button');
  });

  await test('localhost 409 local_network_closed arriving before local-network read settles updates once can_change resolves', async () => {
    const answers = journal(copy, {
      'GET /app/network/api/local-network': {
        open: false, can_change: true, windows_asks: false, listening_on: 'this_pc',
        host_capabilities: { same_computer_pairing: true },
      },
      'POST /app/network/pair-start': { reason_code: 'local_network_closed' },
    });
    const p = makePage(env, '/app/network/', { answers });
    p.holds.push((call) => call.url === '/app/network/api/local-network');
    p.statuses.push([(call) => call.url === '/app/network/pair-start', 409]);
    p.loadScript();
    p.place();
    await p.mount();
    await settle();
    p.press(p.q('[data-pairing-action="open"]'));
    await settle();
    const bodyEl = p.q('#link-pairing-unavailable p');
    assert.strictEqual(bodyEl.getAttribute('data-copy'), 'PAIR_LOCAL_NETWORK_CLOSED_PAIRED_BODY', 'fail-closed before local-network resolves');
    assert.strictEqual(p.q('[data-pairing-action="local-network-open"]').hidden, true);
    for (const call of p.reads('/app/network/api/local-network')) {
      if (!call.settled) {
        call.answer({
          open: false, can_change: true, windows_asks: false, listening_on: 'this_pc',
          host_capabilities: { same_computer_pairing: true },
        });
      }
    }
    await settle();
    assert.strictEqual(bodyEl.getAttribute('data-copy'), 'PAIR_LOCAL_NETWORK_CLOSED_BODY', 'updates to localhost copy on settle');
    assert.strictEqual(p.q('[data-pairing-action="local-network-open"]').hidden, false);
    assert.strictEqual(p.q('[data-pairing-action="this-computer"]').hidden, false);
    p.leave();
  });

  await test('the mark shows its two words once, and its description is only for a screen reader', async () => {
    const icon = (name) => ({ name, rot: 45, svg: '<path d="M4 4h16"/>', color: { name: 'teal', hex: '#0f766e' } });
    const answers = journal(copy, {
      'GET /app/network/api/identity': {
        availability: 'ready', instance_id: 'sample-journal',
        mark: { icon1: icon('kite'), icon2: icon('anchor'), words: ['lantern', 'meadow'] },
      },
    });
    const p = await boot(env, '/app/network/', { answers });
    const mark = p.byId('link-identity-mark');
    const spoken = mark.children.filter((el) => el.getAttribute('aria-hidden') !== 'true');
    assert.strictEqual(spoken.length, 1, 'one thing for a screen reader to read');
    assert.ok(spoken[0].classList.contains('visually-hidden'), 'and it is not drawn beside the words');
    for (const part of ['kite', 'anchor', 'lantern', 'meadow']) assert.ok(spoken[0].textContent.includes(part), part);
    const drawn = mark.children.filter((el) => el !== spoken[0]).map((el) => el.textContent).join(' ');
    for (const word of ['lantern', 'meadow']) assert.strictEqual(drawn.split(word).length - 1, 1, `${word} is drawn once`);
    p.leave();
  });

  await test('localhost agents_on_network flipping true to false re-shows toggle and wrapper', async () => {
    let agents = true;
    const answers = journal(copy, {
      'GET /app/network/api/local-network': () => ({
        open: true, can_change: true, windows_asks: true, listening_on: 'local_network', agents_on_network: agents,
      }),
      'POST /app/network/pair-start': { reason_code: 'local_network_closed' },
    });
    const p = await boot(env, '/app/network/', { answers });
    const toggle = p.byId('link-local-network-toggle');
    assert.strictEqual(toggle.hidden, true);
    assert.strictEqual(toggle.parentElement.hidden, true);
    agents = false;
    p.statuses.push([(call) => call.url === '/app/network/pair-start', 409]);
    p.press(p.q('[data-pairing-action="open"]'));
    await settle();
    assert.strictEqual(toggle.hidden, false, 'toggle re-shown when agents_on_network turns off');
    assert.strictEqual(toggle.parentElement.hidden, false, 'toggle wrapper re-shown when agents_on_network turns off');
    p.leave();
  });

  await test('writes in flight when the owner leaves finish, and their answers draw, open and ask nothing', async () => {
    const answers = journal(copy, { 'GET /app/network/api/local-network': { open: false, can_change: true, windows_asks: false, listening_on: 'this_pc' } });
    const p = await boot(env, '/app/network/', { answers });
    p.holds.push((call) => call.method !== 'GET');
    // unpair from Device Detail (DELIVERED)
    p.press(p.q(`.client-card[data-cid="${DELIVERED.cid}"] .sol-device-card-head`));
    await settle();
    p.press(p.q('#network-device-detail [data-network-action="unpair"]'));
    answerQuestion(p);
    // back to list, open NEVER Device Detail, press forget
    p.press(p.q('#network-device-detail [data-device-back="true"]'));
    await settle();
    p.q('details[data-client-details="group-never"]').open = true;
    p.press(p.q(`.client-card[data-cid="${NEVER.cid}"] .sol-device-card-head`));
    await settle();
    const forgetRow = p.q('#network-device-detail .client-forget');
    p.press(forgetRow.querySelector('[data-forget-action="ask"]'));
    p.press(forgetRow.querySelector('[data-forget-action="confirm"]'));
    // back to list, local network + private link
    p.press(p.q('#network-device-detail [data-device-back="true"]'));
    await settle();
    p.press(p.byId('link-local-network-toggle'));
    p.press(p.byId('link-private-link-setup'));
    await settle();
    const writes = p.writes();
    assert.deepStrictEqual(writes.map((c) => `${c.method} ${c.url}`).sort(), [
      'DELETE /app/network/api/clients/sha256%3Adelivered',
      'POST /app/network/api/devices/sha256%3Anever/forget',
      'POST /app/network/local-network/open',
      'POST /app/network/private-link/enable',
    ]);
    const readsBefore = p.calls.filter((c) => c.method === 'GET').length;
    p.leave();
    assert.ok(writes.every((c) => !c.aborted), 'no write is cut short');
    writes.find((c) => c.method === 'DELETE').answer({ error: 'no' }, 500);
    writes.filter((c) => c.method !== 'DELETE').forEach((c) => c.answer(journal(copy)(c.url, { method: c.method })));
    await settle();
    p.clock.advance(5000);
    await settle();
    assert.ok(p.calls.filter((c) => c.method === 'GET').length === readsBefore, 'nothing is read after a write answers');
    assert.ok(p.shown.length === 0, 'a failed unpair shows nothing over the next view');
    assert.ok(p.opened.length === 0, 'no consent window opens once the owner has left');
    assert.ok(p.byId('home') !== null && p.errors.length === 0, 'the next view is untouched');
  });

  await test('answers that come after the owner left draw nothing into the view they belonged to', async () => {
    const p = await boot(env);
    p.holds.push((call) => call.method !== 'GET');
    p.press(p.q('[data-pairing-action="open"]'));
    p.q('details[data-client-details="group-never"]').open = true;
    p.press(p.q(`.client-card[data-cid="${NEVER.cid}"] .sol-device-card-head`));
    await settle();
    const forgetRow = p.q('#network-device-detail .client-forget');
    p.press(forgetRow.querySelector('[data-forget-action="ask"]'));
    p.press(forgetRow.querySelector('[data-forget-action="confirm"]'));
    await settle();
    // The view's markup, held only by this case, to read after it has gone.
    const dialog = p.byId('link-pairing-dialog');
    const status = forgetRow.querySelector('.client-forget-status');
    const statusBefore = status.textContent;
    p.leave();
    p.writes().find((c) => c.url === '/app/network/pair-start').answer(material());
    p.writes().find((c) => c.url.endsWith('/forget')).answer({ detail: 'refused' }, 409);
    await settle();
    assert.ok(dialog.querySelector('#link-pairing-link-value').textContent === '', 'no pairing link is drawn');
    assert.ok(dialog.querySelector('#link-pairing-material').hidden === true, 'no code is shown');
    assert.ok(status.textContent === statusBefore, 'the forget refusal is not drawn');
    assert.ok(p.clock.live() === 0 && p.links() === 0, 'nothing is armed');
  });

  await test('a private-link enable that answers while network is showing still opens its consent window', async () => {
    const p = await boot(env);
    p.press(p.byId('link-private-link-setup'));
    await settle();
    assert.deepStrictEqual(p.opened, ['https://services.example/consent']);
  });

  await test('unpair and closing the local network ask in-page: cancel does nothing, accept writes once, leaving cancels', async () => {
    for (const [target, route] of [
      ['#network-device-detail [data-network-action="unpair"]', '/app/network/devices/delivered'],
      ['#link-local-network-toggle', '/app/network/'],
    ]) {
      const answers = journal(copy, { 'GET /app/network/api/local-network': {open: true, can_change: true, windows_asks: true} });
      const p = await boot(env, route, {answers});
      const control = p.q(target);
      control.focus();
      p.press(control);
      assert.ok(p.q('.convey-question') && p.writes().length === 0, 'drawn before any write');
      answerQuestion(p, null);
      await settle();
      assert.ok(p.writes().length === 0 && p.doc.activeElement === control, 'cancel leaves state and focus as they were');
      p.press(control);
      p.holds.push(call => call.method !== 'GET');
      const accept = p.q('[data-question-accept]');
      answerQuestion(p);
      accept.click();
      await settle();
      assert.ok(p.writes().length === 1, 'accept authorizes one write');
      p.leave();
      await p.arrive(route);
      p.press(p.q(target));
      const oldAccept = p.q('[data-question-accept]');
      assert.ok(oldAccept, 'the question is drawn on the new mount');
      p.leave();
      p.main.focus();
      oldAccept.click();
      await settle();
      assert.ok(p.writes().length === 1 && p.q('.convey-question') === null, 'leaving adds no write');
      assert.ok(p.doc.activeElement === p.main, 'arrival focus stays on the next page');
    }
  });

  await test('a clients poll may redraw the opener while a question is up; cancel returns to its replacement', async () => {
    let clients = [DELIVERED, NEVER];
    const p = await boot(env, '/app/network/devices/delivered', {answers: journal(copy, {'GET /app/network/api/clients': () => ({clients})})});
    const selector = '#network-device-detail [data-network-action="unpair"]';
    const opener = p.q(selector);
    opener.focus();
    p.press(opener);
    clients = clients.map(c => c.cid === DELIVERED.cid ? {...c, display_label: 'new device label'} : c);
    p.clock.advance(30000);
    await settle();
    assert.ok(!opener.isConnected, 'the original control was redrawn');
    answerQuestion(p, null);
    await settle();
    assert.ok(p.doc.activeElement === p.q(selector), 'cancel returns to the current control for that device');
    assert.strictEqual(p.writes().length, 0, 'cancel never unpairs it');
  });

  await test('a device\'s unpair works by a dispatched click after an in-page mount', async () => {
    const p = await boot(env);
    p.leave();
    await p.arrive('/app/network/devices/delivered');
    const before = p.reads('/app/network/api/clients').length;
    p.press(p.q('#network-device-detail [data-network-action="unpair"]'));
    answerQuestion(p);
    await settle();
    assert.ok(p.writes().filter((c) => c.method === 'DELETE').length === 1, 'one unpair');
    assert.ok(p.reads('/app/network/api/clients').length === before + 1, 'the list is read again, of its own');
    assert.strictEqual(p.window.location.pathname, '/app/network/', 'returns to network list after unpair');
    assert.ok(p.errors.length === 0, 'no error');
  });

  await test('the clients poll asks of its own each time, and every poll stops with the view', async () => {
    const p = await boot(env);
    const reads = () => p.reads('/app/network/api/clients').length;
    const status = () => p.reads('/app/network/api/status').length;
    const start = [reads(), status()];
    p.clock.advance(30000);
    await settle();
    assert.ok(reads() === start[0] + 1, 'the 30 s poll reads the list');
    assert.ok(status() === start[1] + 2, 'the 15 s poll reads the status twice');
    p.leave();
    p.clock.advance(60000);
    await settle();
    assert.ok(reads() === start[0] + 1 && status() === start[1] + 2, 'no poll after the view goes');
  });

  await test('?pair= opens the ceremony on the page\'s first view only', async () => {
    const first = await boot(env, '/app/network/?pair=phone');
    assert.ok(first.writes().filter((c) => c.url === '/app/network/pair-start').length === 1, 'a full load asks for one link');
    for (const mode of ['pop', 'push', 'replace']) {
      const p = await boot(env, '/app/network/?pair=phone', { arrival: mode });
      assert.ok(p.writes().length === 0, `an in-page ${mode} asks for no link`);
      assert.ok(p.byId('link-pairing-dialog').hidden === true, `an in-page ${mode} opens no dialog`);
    }
  });

  await test('#devices lands on the devices heading once the page is shown and the list drawn, after the router, and not on a back', async () => {
    for (const mode of [null, 'push']) {
      const p = makePage(env, '/app/network/#devices', { arrival: mode });
      p.holds.push((call) => call.url === '/app/network/api/state');
      p.loadScript();
      p.place();
      await p.mount();
      p.clock.advance(100);
      assert.ok(focusOn(p) !== 'H2#devices', 'nothing lands while the page is still hidden');
      p.calls.find((c) => c.url === '/app/network/api/state').answer({ posture: 'direct', link_copy: copy });
      await settle();
      p.doc.activeElement = p.main;
      p.clock.advance(0);
      assert.ok(focusOn(p) === 'H2#devices', `${mode || 'full load'}: focus on the devices heading (it is on ${focusOn(p)})`);
      assert.ok(p.doc.scrolledTo === 'devices', 'the heading is scrolled into view');
    }
    const back = await boot(env, '/app/network/#devices', { arrival: 'pop' });
    back.doc.activeElement = back.main;
    back.clock.advance(100);
    assert.ok(focusOn(back) === 'MAIN#main-content', `a back keeps the router's focus and scroll (it is on ${focusOn(back)})`);
    assert.ok(back.liveObservers() === 0, 'a back watches nothing');
  });

  // ---- focus after network's own writes, polls and the pairing dialog

  // A press from the keyboard: focus, then the press. Answers whether the
  // control had focus first, so a case counts only a real press.
  function keyPress(p, node) {
    node.focus();
    assert.ok(p.doc.activeElement === node, `the control takes focus first (focus is on ${focusOn(p)})`);
    p.press(node);
  }
  function lastCall(p, method, url) {
    return p.calls.filter((c) => c.method === method && c.url.startsWith(url)).pop();
  }
  function busy(node) {
    return node.getAttribute('aria-disabled') === 'true' && node.getAttribute('aria-busy') === 'true' && node.disabled === false;
  }
  const TWO = (selected) => ({
    posture: 'direct', reachability: 'online', device_addresses: [], vpn: null, home_address: selected,
    home_candidates: ['192.168.1.5:7657', '10.0.0.5:7657'].map((address) => ({ address, selected: address === selected })),
  });
  function radios(p) { return p.byId('link-home-candidates-list').querySelectorAll('input'); }

  await test('host address "apply" and "clear" keep focus while the write is out, after it, and when it fails', async () => {
    for (const which of ['apply', 'clear']) {
      const answers = {};
      const p = await boot(env, '/app/network/', { answers: journal(copy, answers) });
      p.byId('link-host-address-override').open = true;
      p.holds.push((call) => call.url === '/app/network/host-address');
      const button = p.byId(`link-host-address-${which}`);
      keyPress(p, button);

      await settle();
      assert.ok(busy(button), `${which} is busy, not disabled, while the write is out`);
      assert.ok(focusOn(p) === `BUTTON#link-host-address-${which}`, `${which}: focus stays while the write is out (on ${focusOn(p)})`);
      p.press(button);
      assert.ok(p.writes().length === 1, `${which}: a press while busy sends nothing`);
      lastCall(p, 'POST', '/app/network/host-address').answer({});
      await settle();
      assert.ok(focusOn(p) === `BUTTON#link-host-address-${which}` && !busy(button), `${which}: focus stays after the redraw (on ${focusOn(p)})`);
      p.holds.length = 0;
      p.statuses.push([(call) => call.url === '/app/network/host-address', 400]);
      answers['POST /app/network/host-address'] = { reason_code: 'invalid_config_value', error: 'not an address' };
      keyPress(p, button);

      await settle();
      assert.ok(focusOn(p) === `BUTTON#link-host-address-${which}`, `${which}: a failed write leaves focus on the control (on ${focusOn(p)})`);
      assert.ok(p.byId('link-host-address-error').hidden === false, `${which}: and its error is shown`);
    }
  });

  await test('a home address choice by arrow keeps focus while saving, ignores another, and lands on the same address after the rebuild', async () => {
    for (const fails of [false, true]) {
      let chosen = '192.168.1.5:7657';
      const answers = journal(copy, {
        'GET /app/network/api/status': () => TWO(chosen),
        'POST /app/network/host-address': (_u, opts) => { if (!fails) chosen = JSON.parse(opts.body).home_address; return {}; },
      });
      const p = await boot(env, '/app/network/', { answers });
      if (fails) p.statuses.push([(call) => call.url === '/app/network/host-address', 500]);
      p.holds.push((call) => call.url === '/app/network/host-address');
      const [first, second] = radios(p);
      first.focus();
      assert.ok(p.doc.activeElement === first, 'the first choice has focus');
      // ArrowDown: the browser moves focus to the next choice and checks it.
      first.checked = false; second.checked = true; second.focus();
      p.doc.dispatch(second, { type: 'change' });
      await settle();
      assert.ok(busy(second) && busy(first), 'the choices are busy, not disabled');
      assert.ok(p.doc.activeElement === second, `focus stays on the pressed choice while saving (on ${focusOn(p)})`);
      second.checked = false; first.checked = true; first.focus();
      p.doc.dispatch(first, { type: 'change' });
      assert.ok(second.checked === true && p.writes().length === 1, 'another choice while saving puts the pending one back and sends nothing');
      second.focus();
      const write = lastCall(p, 'POST', '/app/network/host-address');
      if (fails) write.answer({ detail: 'refused' }, 500); else { answers(write.url, { method: 'POST', body: JSON.stringify({ home_address: '10.0.0.5:7657' }) }); write.answer({}); }
      await settle();
      const active = p.doc.activeElement;
      assert.ok(active.tagName === 'INPUT' && active.value === '10.0.0.5:7657', `${fails ? 'failed' : 'saved'}: focus on the rebuilt choice for the same address (on ${focusOn(p)})`);
      assert.ok(active !== second, 'the choices were rebuilt');
      assert.ok(!busy(active), 'and nothing is busy after');
    }
  });

  await test('the 15 s status poll keeps a focused home address choice, and leaves focus outside network alone', async () => {
    let status = TWO('192.168.1.5:7657');
    const answers = journal(copy, { 'GET /app/network/api/status': () => status });
    const p = await boot(env, '/app/network/', { answers });
    const [, second] = radios(p);
    second.focus();
    p.clock.advance(15000);
    await settle();
    assert.ok(p.doc.activeElement === second, `a read that changes nothing leaves the focused choice the same node (on ${focusOn(p)})`);
    // The journal now has the other address chosen: the choices are drawn again.
    status = TWO('10.0.0.5:7657');
    p.clock.advance(15000);
    await settle();
    const active = p.doc.activeElement;
    assert.ok(active.tagName === 'INPUT' && active.value === '10.0.0.5:7657' && active !== second, `the rebuilt choice for the same address (on ${focusOn(p)})`);
    const rail = p.q('#app-rail a');
    rail.focus();
    p.clock.advance(30000);
    await settle();
    assert.ok(p.doc.activeElement === rail, `a poll leaves focus on the rail (on ${focusOn(p)})`);
  });

  await test('private link "set up": busy keeps focus, then the status line when the button goes, the button when it fails', async () => {
    for (const fails of [false, true]) {
      let on = false;
      const answers = journal(copy, {
        'GET /app/network/api/status': () => (on ? { posture: 'spl', reachability: 'online', device_addresses: [], vpn: null } : { posture: 'direct', reachability: 'online', device_addresses: [], vpn: null, home_candidates: [] }),
        'GET /app/network/api/private-link': () => (on ? { state: 'enabled', operation: { phase: 'enabled' } } : { state: 'not_enabled' }),
      });
      const p = await boot(env, '/app/network/', { answers });
      p.press(p.byId('link-seg-hosted'));
      p.holds.push((call) => call.url === '/app/network/private-link/enable');
      const setup = p.byId('link-private-link-setup');
      keyPress(p, setup);
      await settle();
      assert.ok(busy(setup) && focusOn(p) === 'BUTTON#link-private-link-setup', `busy and focused while out (on ${focusOn(p)})`);
      p.press(setup);
      assert.ok(p.writes().length === 1, 'a press while busy sends nothing');
      const write = lastCall(p, 'POST', '/app/network/private-link/enable');
      if (fails) write.answer({ detail: 'refused' }, 500);
      else { on = true; write.answer({ operation: { phase: 'enabled' } }); }
      await settle();
      p.clock.advance(1000);
      await settle();
      if (fails) {
        assert.ok(focusOn(p) === 'BUTTON#link-private-link-setup', `a failure leaves focus on "set up" (on ${focusOn(p)})`);
        assert.ok(p.byId('link-private-link-operation').hidden === false, 'with the status line saying why');
      } else {
        assert.ok(p.byId('link-mode-hosted-setup').hidden === true, 'the setup body is gone once the private link is on');
        assert.ok(focusOn(p) === 'DIV#link-private-link-operation', `focus on the status line (on ${focusOn(p)})`);
      }
    }
  });

  await test('private link "turn off": busy keeps focus, then the status line when the body goes, the button when it fails', async () => {
    for (const fails of [false, true]) {
      let on = true;
      const answers = journal(copy, {
        'GET /app/network/api/status': () => (on ? { posture: 'spl', reachability: 'online', device_addresses: [], vpn: null } : { posture: 'direct', reachability: 'online', device_addresses: [], vpn: null, home_candidates: [] }),
        'GET /app/network/api/private-link': () => (on ? { state: 'enabled' } : { state: 'not_enabled' }),
      });
      const p = await boot(env, '/app/network/', { answers });
      p.holds.push((call) => call.url === '/app/network/private-link/disable');
      const off = p.byId('link-private-link-disable');
      keyPress(p, off);
      answerQuestion(p);
      await settle();
      assert.ok(busy(off) && focusOn(p) === 'BUTTON#link-private-link-disable', `busy and focused while out (on ${focusOn(p)})`);
      const write = lastCall(p, 'POST', '/app/network/private-link/disable');
      if (fails) write.answer({ detail: 'refused' }, 500);
      else { on = false; write.answer({ status: { state: 'not_enabled' } }); }
      await settle();
      if (fails) assert.ok(focusOn(p) === 'BUTTON#link-private-link-disable', `a failure leaves focus on "turn off" (on ${focusOn(p)})`);
      else {
        assert.ok(p.byId('link-mode-hosted-active').hidden === true, 'the private link body is gone');
        assert.ok(focusOn(p) === 'DIV#link-private-link-operation', `focus on the status line (on ${focusOn(p)})`);
      }
    }
  });

  await test('"open to devices on your network": the toggle keeps focus, "your own" takes it when the block goes, and a failure stays', async () => {
    const closed = { open: false, can_change: true, windows_asks: false, listening_on: 'this_pc', agents_on_network: false };
    for (const outcome of ['hidden', 'windows', 'fails']) {
      const local = outcome === 'windows' ? Object.assign({}, closed, { windows_asks: true }) : closed;
      const answers = journal(copy, { 'GET /app/network/api/local-network': local });
      const p = await boot(env, '/app/network/', { answers });
      p.holds.push((call) => call.url === '/app/network/local-network/open');
      const toggle = p.byId('link-local-network-toggle');
      keyPress(p, toggle);
      await settle();
      assert.ok(busy(toggle) && focusOn(p) === 'BUTTON#link-local-network-toggle', `${outcome}: busy and focused while out (on ${focusOn(p)})`);
      p.press(toggle);
      assert.ok(p.writes().length === 1, 'a press while busy sends nothing');
      const write = lastCall(p, 'POST', '/app/network/local-network/open');
      if (outcome === 'fails') write.answer({ detail: 'refused' }, 500);
      else write.answer({ open: true, can_change: true, windows_asks: outcome === 'windows', listening_on: 'local_network', agents_on_network: false });
      await settle();
      const want = outcome === 'hidden' ? 'BUTTON#link-seg-byo' : 'BUTTON#link-local-network-toggle';
      assert.ok(focusOn(p) === want, `${outcome}: focus on ${want} (on ${focusOn(p)})`);
      if (outcome === 'hidden') assert.ok(p.byId('link-local-network').hidden === true, 'the block is gone');
      if (outcome === 'fails') assert.ok(p.byId('link-local-network-error').hidden === false, 'the error is shown');
    }
  });

  const SECOND = Object.assign({}, DELIVERED, { cid: 'sha256:second', cid_short: 'second', display_label: 'pixel' });
  async function listPage(list) {
    const state = { clients: list };
    const answers = journal(copy, {
      'GET /app/network/api/clients': () => ({ clients: state.clients }),
      'DELETE': undefined,
    });
    const p = await boot(env, '/app/network/', { answers });
    p.state = state;
    return p;
  }
  function openUnusedFold(p) {
    const fold = p.q('details[data-client-details="group-never"]');
    if (fold) fold.open = true;
  }
  async function openDeviceDetail(p, cid) {
    const card = p.q(`.client-card[data-cid="${cid}"]`);
    if (card && card.closest('details')) card.closest('details').open = true;
    p.press(p.q(`.client-card[data-cid="${cid}"] .sol-device-card-head`));
    await settle();
  }

  await test('a device\'s "unpair" returns to the list and lands on the next card, else a collapsed group, else the devices heading; a failure keeps the button', async () => {
    const runs = [
      { list: [DELIVERED, SECOND, NEVER], gone: DELIVERED.cid, want: 'next card', cid: SECOND.cid },
      { list: [DELIVERED, NEVER], gone: DELIVERED.cid, want: 'remaining card', cid: NEVER.cid },
      { list: [DELIVERED], gone: DELIVERED.cid, want: 'H2#devices' },
      { list: [SECOND, DELIVERED], gone: DELIVERED.cid, want: 'previous card', cid: SECOND.cid },
      // The next card sits in the closed "nothing added yet" group: not shown, so the one before.
      { list: [SECOND, DELIVERED, NEVER], gone: DELIVERED.cid, want: 'previous card', cid: SECOND.cid },
    ];
    for (const run of runs) {
      const p = await listPage(run.list);
      await openDeviceDetail(p, run.gone);
      const button = p.q('#network-device-detail [data-network-action="unpair"]');
      p.state.clients = run.list.filter((c) => c.cid !== run.gone);
      keyPress(p, button);
      answerQuestion(p);
      await settle();
      const active = p.doc.activeElement;
      if (run.want.endsWith('card')) {
        const card = active?.closest?.('.client-card');
        assert.ok(card && card.dataset.cid === run.cid, `${run.want}: focus on the card link for ${run.cid} (on ${focusOn(p)} ${card?.dataset?.cid || ''})`);
      } else {
        assert.ok(focusOn(p) === run.want, `focus on ${run.want} (on ${focusOn(p)})`);
      }
    }
    const p = await listPage([DELIVERED, SECOND]);
    p.statuses.push([(call) => call.method === 'DELETE', 500]);
    await openDeviceDetail(p, DELIVERED.cid);
    const button = p.q('#network-device-detail [data-network-action="unpair"]');
    keyPress(p, button);
    answerQuestion(p);
    await settle();
    assert.ok(p.shown.length === 1, 'a failed unpair shows the shell\'s error');
    assert.ok(p.doc.activeElement === button, `and focus stays on unpair (on ${focusOn(p)})`);
  });

  await test('"forget" keeps focus while out, lands on the nearest card after, and keeps the confirm plus exposes unpair fallback when refused (E3)', async () => {
    for (const fails of [false, true]) {
      const p = await listPage([DELIVERED, NEVER]);
      await openDeviceDetail(p, NEVER.cid);
      p.press(p.q(`#network-device-detail .client-forget[data-forget-cid="${NEVER.cid}"] [data-forget-action="ask"]`));
      p.holds.push((call) => /\/forget$/.test(call.url));
      const confirmBtn = p.q(`#network-device-detail .client-forget[data-forget-cid="${NEVER.cid}"] [data-forget-action="confirm"]`);
      if (!fails) p.state.clients = [DELIVERED];
      keyPress(p, confirmBtn);
      await settle();
      assert.ok(busy(confirmBtn) && p.doc.activeElement === confirmBtn, `busy and focused while out (on ${focusOn(p)})`);
      p.press(confirmBtn);
      assert.ok(p.writes().length === 1, 'a press while busy sends nothing');
      const write = lastCall(p, 'POST', '/app/network/api/devices/');
      if (fails) write.answer({ reason_code: 'device_has_delivered', detail: 'that device has added material' }, 409); else write.answer({});
      await settle();
      const active = p.doc.activeElement;
      if (fails) {
        assert.ok(active === confirmBtn && !busy(confirmBtn), `a refusal keeps focus on the confirm (on ${focusOn(p)})`);
        assert.ok(p.q(`#network-device-detail .client-forget[data-forget-cid="${NEVER.cid}"] .client-forget-status`).hidden === false, 'with its status');
        assert.strictEqual(p.q('#network-device-detail [data-forget-fallback-unpair]').hidden, false, '409 exposes unpair fallback');
      } else {
        const card = active?.closest?.('.client-card');
        assert.ok(card && card.dataset.cid === DELIVERED.cid, `focus on the nearest card (on ${focusOn(p)})`);
      }
    }
  });

  await test('a clients poll that changes nothing leaves a focused card, unused fold, and detail controls the same nodes', async () => {
    const p = await listPage([DELIVERED, SECOND, NEVER]);
    const reFocus = (selector) => { const node = p.q(selector); node.focus(); return node; };
    for (const selector of [`.client-card[data-cid="${SECOND.cid}"] .sol-device-card-head`, 'details[data-client-details="group-never"] > summary']) {
      const before = reFocus(selector);
      p.clock.advance(30000);
      await settle();
      const after = p.q(selector);
      assert.ok(after === before && p.doc.activeElement === after, `the poll leaves ${selector} as it was (on ${focusOn(p)})`);
    }
    await openDeviceDetail(p, NEVER.cid);
    const ask = reFocus(`#network-device-detail .client-forget[data-forget-cid="${NEVER.cid}"] [data-forget-action="ask"]`);
    p.clock.advance(30000);
    await settle();
    assert.ok(p.doc.activeElement === ask, `the poll leaves detail forget control as it was (on ${focusOn(p)})`);
  });

  // Every node under network's root, text nodes included, in order.
  function pageNodes(p) {
    const out = [];
    const walk = (node) => { out.push(node); (node.childNodes || []).forEach(walk); };
    walk(p.byId('link-workspace-root'));
    return out;
  }
  function sameNodes(p, before, why) {
    const after = pageNodes(p);
    const moved = after.length === before.length ? after.findIndex((node, i) => node !== before[i]) : -2;
    assert.ok(moved === -1, `${why} (${moved === -2 ? `${before.length} → ${after.length} nodes` : `node ${moved} replaced`})`);
  }

  await test('the status, private link and devices polls that change nothing replace nothing, write nothing, and focus stays on its node', async () => {
    const status = Object.assign(TWO('192.168.1.5:7657'), {
      device_addresses: [{ address: '192.168.1.5:7657', scope: 'lan' }],
      vpn: { active: null, candidates: [{ address: '100.64.0.2:7657', label: 'tailnet' }] },
    });
    const answers = journal(copy, {
      'GET /app/network/api/status': () => status,
      'GET /app/network/api/private-link': () => ({ state: 'inconsistent' }),
    });
    const p = await boot(env, '/app/network/', { answers });
    const [, second] = radios(p);
    second.focus();
    const before = pageNodes(p);
    const reads = p.calls.filter((c) => c.method === 'GET').length;
    // Every attribute the polls write on the page, the same value or not.
    const root = p.byId('link-workspace-root');
    const writes = [];
    const { setAttribute, removeAttribute } = Element.prototype;
    Element.prototype.setAttribute = function (k, v) { if (root.contains(this)) writes.push(`${this.id || this.tagName} ${k}`); return setAttribute.call(this, k, v); };
    Element.prototype.removeAttribute = function (k) { if (root.contains(this) && this.hasAttribute(k)) writes.push(`${this.id || this.tagName} -${k}`); return removeAttribute.call(this, k); };
    try {
      p.clock.advance(15000);
      await settle();
      p.clock.advance(15000);
      await settle();
    } finally {
      Element.prototype.setAttribute = setAttribute;
      Element.prototype.removeAttribute = removeAttribute;
    }
    assert.ok(writes.length === 0, `the polls wrote no attribute (${writes.join(', ')})`);
    const urls = p.calls.filter((c) => c.method === 'GET').slice(reads).map((c) => c.url);
    assert.ok(['/app/network/api/status', '/app/network/api/private-link', '/app/network/api/clients'].every((u) => urls.includes(u)), `every poll read (${urls.join(', ')})`);
    assert.ok(p.doc.activeElement === second, `focus is on the same node (on ${focusOn(p)})`);
    sameNodes(p, before, 'nothing on the page was replaced');
  });

  await test('a host address typed, then "apply" after a status read, sends what was typed', async () => {
    const p = await boot(env);
    p.byId('link-host-address-override').open = true;
    const field = p.byId('link-host-address-input');
    field.focus();
    field.value = '10.9.9.9:7657';
    p.doc.dispatch(field, { type: 'input' });
    const apply = p.byId('link-host-address-apply');
    apply.focus();
    p.clock.advance(15000);
    await settle();
    assert.ok(field.value === '10.9.9.9:7657', `the status read leaves the typed address (${field.value})`);
    keyPress(p, apply);
    await settle();
    const sent = JSON.parse(lastCall(p, 'POST', '/app/network/host-address').body);
    assert.ok(sent.home_address === '10.9.9.9:7657', `"apply" sends the typed address (${sent.home_address})`);
    // Once a write has gone, the field shows the journal's address again.
    assert.ok(field.value === '192.168.1.5:7657', `after the write, the journal's address (${field.value})`);
  });

  await test('a device name being typed stays the same field through a clients poll that brings nothing new', async () => {
    const p = await listPage([DELIVERED, SECOND, NEVER]);
    await openDeviceDetail(p, SECOND.cid);
    const input = p.q('#network-device-detail [data-label-action="input"]');
    input.focus();
    input.value = 'pixel 9';
    p.doc.dispatch(input, { type: 'input' });
    input.setSelectionRange?.(3, 5);
    p.clock.advance(30000);
    await settle();
    assert.ok(p.q('#network-device-detail [data-label-action="input"]') === input, 'the same field');
    assert.ok(p.doc.activeElement === input && input.value === 'pixel 9', `with its text and focus (on ${focusOn(p)})`);
  });

  await test('a forget whose next list still shows the device puts focus on its card, not the page', async () => {
    const p = await listPage([DELIVERED, NEVER]);
    openUnusedFold(p);
    await openDeviceDetail(p, NEVER.cid);
    const row = p.q(`#network-device-detail .client-forget[data-forget-cid="${NEVER.cid}"]`);
    keyPress(p, row.querySelector('[data-forget-action="ask"]'));
    await settle();
    keyPress(p, row.querySelector('[data-forget-action="confirm"]'));
    await settle();
    await settle();
    const card = p.q(`.client-card[data-cid="${NEVER.cid}"]`);
    assert.ok(card && p.doc.activeElement && p.doc.activeElement !== p.doc.body && card.contains(p.doc.activeElement), `focus is on that card (on ${focusOn(p)})`);
  });

  await test('a clients poll where only the clock moved (including nested source_delivery.elapsed_ms) rewrites the "… ago" texts in place and replaces no node', async () => {
    const ago = (sec) => new Date(Date.now() - sec * 1000).toISOString();
    const added = ago(300);
    const live = (seen, srcElapsed) => Object.assign({}, SECOND, {
      capture_state: 'idle',
      capture_elapsed_ms: srcElapsed,
      last_seen_at: ago(seen),
      last_accepted_ingest_at: added,
      source_delivery: {
        audio: { state: 'current', elapsed_ms: srcElapsed, last_accepted_ingest_at: added, ingest_rejection: null },
      },
    });
    const p = await listPage([DELIVERED, live(50, 300000), NEVER]);
    let later = 0;
    p.window.relativeTime = (ms) => { const sec = Math.floor(ms / 1000) + later; return sec < 60 ? `${sec} seconds` : `${Math.floor(sec / 60)} minutes`; };
    const card = p.q(`.client-card[data-cid="${SECOND.cid}"]`);
    const head = card.querySelector('.sol-device-card-head');
    const pill = card.querySelector('[data-device-status-pill]');
    const firstPill = pill.textContent;
    const beforeList = pageNodes(p).filter((node) => node.nodeType === 1);
    head.focus();
    later = 120;
    p.state.clients = [DELIVERED, live(30, 390000), NEVER];
    p.clock.advance(30000);
    await settle();
    assert.ok(p.doc.activeElement === head, `list focus stays on the same card link (on ${focusOn(p)})`);
    const afterList = pageNodes(p).filter((node) => node.nodeType === 1);
    assert.ok(afterList.length === beforeList.length && afterList.every((node, i) => node === beforeList[i]), 'no list element was replaced');
    const wording = (age) => p.window.JournalI18n.render('journal.window.health.device.activity.last.added', [['age', age]]);
    assert.strictEqual(firstPill, wording(p.window.SolDeviceCard.formatRelativeAgo(Date.now() - 300000)), 'said as on status, with the age the rows use');
    assert.ok(pill.textContent !== firstPill, `status pill updated in place (${firstPill} -> ${pill.textContent})`);

    // Same invariant inside Device Detail for [data-check-in] even as source_delivery.audio.elapsed_ms ticks
    await openDeviceDetail(p, SECOND.cid);
    const checkIn = p.q('#network-device-detail [data-check-in]');
    const unpairBtn = p.q('#network-device-detail [data-network-action="unpair"]');
    const firstCheckIn = checkIn.textContent;
    const beforeDetail = pageNodes(p).filter((node) => node.nodeType === 1);
    unpairBtn.focus();
    later = 240;
    p.state.clients = [DELIVERED, live(10, 420000), NEVER];
    p.clock.advance(30000);
    await settle();
    assert.ok(p.doc.activeElement === unpairBtn, `detail focus stays on the same button (on ${focusOn(p)})`);
    const afterDetail = pageNodes(p).filter((node) => node.nodeType === 1);
    assert.ok(afterDetail.length === beforeDetail.length && afterDetail.every((node, i) => node === beforeDetail[i]), 'no detail element was replaced');
    assert.ok(checkIn.textContent === p.window.NetworkRender.checkInLabel(p.state.clients[1]) && checkIn.textContent !== firstCheckIn, `check-in updated in place (${checkIn.textContent})`);
  });

  // One device as the journal lists it: idle, last added something `min` minutes ago by the
  // journal's own count. Its timestamp is older, so an age taken from the page's clock is wrong.
  const FLAG = { version: '2.0.38', fixed_in: '2.0.75', notes: 'https://solstone.app/security/linux' };
  const TURNED_AWAY = { capture_state: 'degraded', failing: true, ingest_rejection: { reason_code: 'quota' } };
  const idleFor = (min, more) => Object.assign({}, SECOND, {
    capture_state: 'offline', capture_elapsed_ms: min * 60000, last_accepted_ingest_at: '2026-01-01T00:00:00Z',
  }, more);
  const rowOf = (p, cid = SECOND.cid) => p.q(`.client-card[data-cid="${cid}"]`);
  const heading = (p) => p.q('#network-device-detail .device-detail-header .sol-device-pill');
  const dangerous = (el) => el.classList.contains('sol-device-pill--danger');
  const warned = (p) => [Boolean(p.q('#network-device-detail [data-device-security-card]')), Boolean(p.q('#network-device-detail [data-device-delivery-card]'))];
  const words = (p) => ({
    flagged: p.window.JournalI18n.render('journal.window.devices.security.update.needed'),
    turnedAway: p.window.JournalI18n.render('journal.window.network.delivery.failing'),
  });
  async function openDevice(device) {
    const p = await listPage([DELIVERED, device, NEVER]);
    p.window.relativeTime = (ms) => `${Math.floor(ms / 60000)} minutes`;
    await openDeviceDetail(p, SECOND.cid);
    return p;
  }
  async function nextRead(p, device) {
    if (device) p.state.clients = [DELIVERED, device, NEVER];
    p.clock.advance(30000);
    await settle();
  }
  function typeName(p, text = 'pixel 9') {
    const input = p.q('#network-device-detail [data-label-action="input"]');
    input.focus();
    input.value = text;
    p.doc.dispatch(input, { type: 'input' });
    return () => {
      assert.ok(p.q('#network-device-detail [data-label-action="input"]') === input, 'the field being typed in is the same one');
      assert.ok(p.doc.activeElement === input && input.value === text, `with its text and focus (${input.value}, on ${focusOn(p)})`);
    };
  }
  function cancelName(p) {
    keyPress(p, p.q('#network-device-detail [data-label-action="cancel"]'));
  }

  await test('the open device\'s heading says what its list card says as time passes, and nothing on the page is replaced', async () => {
    const since = new Date(Date.now() - 40 * 60000).toISOString();
    const seen = { last_seen_at: new Date(Date.now() - 5 * 60000).toISOString() };
    const kinds = {
      'the journal\'s count': (min) => idleFor(min, seen),
      'the page\'s clock': () => idleFor(0, { ...seen, capture_elapsed_ms: null, last_accepted_ingest_at: since }),
    };
    for (const [kind, device] of Object.entries(kinds)) {
      const p = await openDevice(device(40));
      const typing = typeName(p);
      const said = heading(p).textContent;
      const checkIn = p.q('#network-device-detail [data-check-in]');
      const checkedIn = checkIn.textContent;
      const listed = rowOf(p).querySelector('[data-device-status-pill]');
      assert.strictEqual(said, listed.textContent, `${kind}: both start the same`);
      const before = pageNodes(p).filter((node) => node.nodeType === 1);
      await nextRead(p, device(41));
      await nextRead(p, device(41));
      const after = pageNodes(p).filter((node) => node.nodeType === 1);
      assert.ok(after.length === before.length && after.every((node, i) => node === before[i]), `${kind}: no element was replaced`);
      assert.notStrictEqual(listed.textContent, said, `${kind}: the list moved`);
      assert.strictEqual(heading(p).textContent, listed.textContent, `${kind}: and the heading with it`);
      assert.notStrictEqual(checkIn.textContent, checkedIn, `${kind}: the check-in moved too`);
      typing();
    }
  });

  await test('a heading that warns keeps its warning while only time passes, and an update that is needed comes before uploads turned away', async () => {
    const kinds = [
      [{ security_advisory: FLAG }, 'flagged'],
      [TURNED_AWAY, 'turnedAway'],
      [{ ...TURNED_AWAY, security_advisory: FLAG }, 'flagged'],
    ];
    for (const [more, word] of kinds) {
      const p = await openDevice(idleFor(40, more));
      for (const min of [40, 45]) {
        await nextRead(p, idleFor(min, more));
        assert.strictEqual(heading(p).textContent, words(p)[word]);
        assert.ok(dangerous(heading(p)), `${word} at ${min} minutes`);
      }
    }
  });

  await test('the bottom line of a card that needs an update keeps its time current beside the day it was paired', async () => {
    const lineOf = async (more) => {
      const p = await listPage([DELIVERED, idleFor(40, more), NEVER]);
      const line = rowOf(p).querySelector('.client-paired');
      const lines = [line.textContent];
      await nextRead(p, idleFor(45, more));
      assert.ok(rowOf(p).querySelector('.client-paired') === line, 'the same line');
      lines.push(line.textContent);
      const card = p.window.SolDeviceCard;
      const paired = p.window.JournalI18n.render('journal.window.network.paired.day', [['date', card.formatExplicitDate(SECOND.paired_at)]]);
      return { lines, paired, status: [40, 45].map((min) => card.deliveryStatusText(idleFor(min), Date.now())) };
    };
    const flagged = await lineOf({ security_advisory: FLAG });
    assert.notStrictEqual(flagged.status[0], flagged.status[1]);
    flagged.lines.forEach((line, i) => assert.ok(line.startsWith(flagged.status[i]) && line.endsWith(flagged.paired), line));
    const plain = await lineOf();
    assert.deepStrictEqual(plain.lines, [plain.paired, plain.paired]);
  });

  await test('a warning that arrives while a name is typed reaches the heading at once, and its card once the name is cancelled', async () => {
    const p = await openDevice(idleFor(40));
    const typing = typeName(p);
    const now = idleFor(40, { ...TURNED_AWAY, security_advisory: FLAG });
    for (let read = 0; read < 2; read += 1) {
      await nextRead(p, now);
      typing();
      assert.strictEqual(heading(p).textContent, words(p).flagged);
      assert.ok(dangerous(heading(p)));
    }
    cancelName(p);
    await settle();
    assert.deepStrictEqual(warned(p), [true, true], 'both warnings are drawn');
  });

  await test('a warning that comes and goes while a name is typed doesn\'t stay on the list card', async () => {
    const p = await openDevice(idleFor(40));
    const typing = typeName(p);
    await nextRead(p, idleFor(40, { security_advisory: FLAG }));
    assert.ok(rowOf(p).querySelector('[data-device-security-pill]'), 'the card warns while it holds');
    await nextRead(p, idleFor(40));
    typing();
    assert.ok(!rowOf(p).querySelector('[data-device-security-pill]'), 'and not once it is over');
    assert.ok(rowOf(p).querySelector('[data-device-status-pill]'));
    assert.strictEqual(heading(p).textContent, rowOf(p).querySelector('[data-device-status-pill]').textContent);
    assert.ok(!dangerous(heading(p)));
  });

  await test('a heading drawn as a warning stays with its warning card until both are drawn again', async () => {
    const p = await openDevice(idleFor(40, TURNED_AWAY));
    const typing = typeName(p);
    await nextRead(p, idleFor(40));
    typing();
    assert.strictEqual(heading(p).textContent, words(p).turnedAway);
    assert.deepStrictEqual(warned(p), [false, true]);
    cancelName(p);
    await settle();
    assert.deepStrictEqual(warned(p), [false, false]);
    assert.ok(!dangerous(heading(p)), heading(p).textContent);
  });

  await test('a source first heard from while a name is typed doesn\'t lend its time to another', async () => {
    const at = (min) => new Date(Date.now() - min * 60000).toISOString();
    const source = (min) => ({ state: 'current', elapsed_ms: min * 60000, last_accepted_ingest_at: at(min), ingest_rejection: null });
    const screen = source(50);
    const p = await openDevice(idleFor(40, { source_delivery: { screen } }));
    const row = p.q('#network-device-detail .sol-device-source-row');
    const name = row.dataset.source;
    const typing = typeName(p);
    const withAudio = idleFor(2, { source_delivery: { audio: source(2), screen } });
    await nextRead(p, withAudio);
    await nextRead(p, withAudio);
    typing();
    const card = p.window.SolDeviceCard;
    assert.strictEqual(card.sourceBadges(withAudio).findIndex((b) => b.label === name), 1, 'the new source is listed first');
    assert.strictEqual(row.querySelector('.sol-device-source-time').textContent, card.formatRelativeAgo(screen.last_accepted_ingest_at, Date.now() + p.clock.now()));
  });

  await test('a device opened from an access notice keeps the name being typed when the device changes', async () => {
    const occ = 'cccccccccccccccccccccccccccccccc';
    const state = { clients: [DELIVERED, idleFor(40)] };
    const p = await boot(env, `/app/network/?highlight=${occ}`, {
      answers: journal(copy, {
        'GET /app/network/api/clients': () => ({ clients: state.clients }),
        [`GET /app/network/api/access-highlight/${occ}`]: { card: SECOND.cid, cid_short: SECOND.cid_short, label: 'pixel' },
      }),
    });
    p.state = state;
    const notices = () => p.doc.querySelectorAll(`[data-notice-highlight="${occ}"]`).length;
    assert.strictEqual(notices(), 1);
    // The notice takes the focus first, as it does for an owner who hasn't touched the page.
    p.clock.advance(1000);
    await settle();
    const typing = typeName(p);
    for (let read = 0; read < 2; read += 1) {
      await nextRead(p, idleFor(40, { security_advisory: FLAG }));
      typing();
    }
    cancelName(p);
    await settle();
    assert.deepStrictEqual(warned(p), [true, false]);
    assert.strictEqual(notices(), 1, 'the notice is still marked once');
  });

  await test('a check-in never made, and a last segment whose key names no time, say so and keep the key', async () => {
    const p = await listPage([DELIVERED]);
    const { checkInLabel, segmentDisplay, firstSourceAttentionReason } = p.window.NetworkRender;
    assert.strictEqual(checkInLabel(NEVER), p.window.JournalI18n.render('journal.window.network.delivery.checkin.never'));
    p.window.relativeTime = (ms) => `${ms} ms`;
    assert.strictEqual(checkInLabel({ last_seen_at: '2026-09-06T03:12:58Z' }, Date.parse('2026-09-06T03:13:58Z')), '60000 ms');
    const named = segmentDisplay({ day: '20260901', name: '235249_304' });
    assert.strictEqual(named.key, '20260901/235249_304');
    assert.ok(named.readable && !named.readable.includes('20260901') && named.readable.includes('52'), named.readable);
    assert.strictEqual(segmentDisplay(null), null);
    for (const [segment, key] of [[{ day: 'nope', name: 'x' }, 'nope/x'], [{ day: '20260901', name: '995249' }, '20260901/995249']]) {
      assert.deepStrictEqual({ ...segmentDisplay(segment) }, { readable: '', key });
    }
    assert.strictEqual(firstSourceAttentionReason({ source_delivery: { audio: { state: 'current' }, obsidian: { state: 'needs_attention', ingest_rejection: { reason_code: 'obsidian_invalid' } } } }), 'obsidian_invalid');
    assert.strictEqual(firstSourceAttentionReason({ source_delivery: { audio: { state: 'current' } } }), null);
  });

  await test('a device lists each kind it sent lately, the page says that looks back only so far, and the times move in place', async () => {
    const now = Date.now();
    const at = (min) => new Date(now - min * 60000).toISOString();
    const sends = Object.assign({}, SECOND, {
      last_accepted_ingest_at: at(5),
      source_delivery: {
        'mobile-segment': {
          state: 'current', elapsed_ms: 300000, last_accepted_ingest_at: at(5), ingest_rejection: null,
          carried: ['screen'], carried_recently: { location: at(40), screen: at(5) },
        },
      },
    });
    const p = await listPage([sends, NEVER]);
    assert.strictEqual(p.byId('clientsRecentNote').hidden, false);
    const times = p.q(`.client-card[data-cid="${SECOND.cid}"]`).querySelectorAll('.sol-device-source-time');
    assert.strictEqual(times.length, 2);
    assert.notStrictEqual(times[0].textContent, times[1].textContent, 'each has its own time');
    p.window.SolDeviceCard.formatRelativeAgo = (ms) => `later than ${ms}`;
    p.clock.advance(30000);
    await settle();
    const recently = sends.source_delivery['mobile-segment'].carried_recently;
    assert.deepStrictEqual(times.map((el) => el.textContent), [recently.screen, recently.location].map((iso) => `later than ${Date.parse(iso)}`));
    await openDeviceDetail(p, SECOND.cid);
    assert.ok(p.q('#network-device-detail [data-device-sources-recent]'));

    const other = await listPage([DELIVERED]);
    assert.strictEqual(other.byId('clientsRecentNote').hidden, true);
    await openDeviceDetail(other, DELIVERED.cid);
    assert.ok(!other.q('#network-device-detail [data-device-sources-recent]'));
  });

  await test('the Sources link keeps its device identity and focus through a redraw, never through removal', async () => {
    const p = await openDevice(SECOND);
    const link = () => p.q('[data-device-sources-card] a');
    const before = link();
    const part = before.dataset.placePart;
    assert.ok(part && part.includes(SECOND.cid), 'the return identifies the full device');
    before.focus();
    await nextRead(p, { ...SECOND, failing: true });
    const after = link();
    assert.ok(after !== before && !before.isConnected, 'the detail was redrawn');
    assert.strictEqual(after.dataset.placePart, part);
    assert.ok(p.doc.activeElement === after, 'focus stays on the replacement link');

    p.state.clients = [DELIVERED, NEVER];
    await nextRead(p);
    assert.ok(p.q('[data-device-not-found]') && !link());
    assert.ok(!p.doc.activeElement.closest('a, button'), 'no other action inherits focus');
    assert.strictEqual(p.writes().length, 0);
  });

  await test('a clients poll that changes a card draws the list again and keeps focus on that card', async () => {
    const p = await listPage([DELIVERED, SECOND, NEVER]);
    const head = p.q(`.client-card[data-cid="${SECOND.cid}"] .sol-device-card-head`);
    head.focus();
    p.state.clients = [DELIVERED, Object.assign({}, SECOND, { failing: true }), NEVER];
    p.clock.advance(30000);
    await settle();
    const now = p.q(`.client-card[data-cid="${SECOND.cid}"] .sol-device-card-head`);
    assert.ok(now !== head && p.doc.activeElement === now, `drawn again, focus on the same card link (on ${focusOn(p)})`);
  });

  await test('per-source needs_attention surfaces attention on list card without leaking raw code, and shows reason_code inside Device Detail technical details', async () => {
    const sourceFailing = Object.assign({}, DELIVERED, {
      cid: 'sha256:multisource',
      cid_short: 'multisource',
      display_label: 'Studio Mac',
      failing: false,
      capture_state: 'active',
      ingest_rejection: null,
      source_delivery: {
        audio: { state: 'current', elapsed_ms: 2000, ingest_rejection: null },
        obsidian: {
          state: 'needs_attention',
          elapsed_ms: null,
          ingest_rejection: { reason_code: 'obsidian_invalid', active_count: 2 },
        },
      },
    });
    const p = await listPage([sourceFailing]);
    const card = p.q('.client-card[data-cid="sha256:multisource"]');
    assert.ok(card && card.classList.contains('is-attention'), 'card carries attention emphasis');
    assert.ok(card.querySelector('[data-device-attention-pill]'), 'card displays attention pill');
    assert.strictEqual(card.textContent.includes('obsidian_invalid'), false, 'list card hides raw reason_code');
    await openDeviceDetail(p, 'sha256:multisource');
    assert.strictEqual(p.q('[data-device-delivery-card]').textContent.includes('obsidian_invalid'), false, 'delivery attention card hides raw reason_code');
    const tech = p.q('.device-detail-tech');
    assert.ok(tech && tech.textContent.includes('obsidian_invalid'), `technical details shows per-source reason_code (${tech?.textContent})`);
  });

  async function dialogPage(nonce, more = {}) {
    const answers = journal(copy, { 'GET /app/network/api/pair/nonce-status': nonce || { present: true, used: false }, ...more });
    const p = await boot(env, '/app/network/', { answers });
    p.press(p.q('[data-pairing-action="open"]'));
    await settle();
    return p;
  }

  await test('"check pairing" keeps focus while out, then the outcome\'s own landing', async () => {
    const runs = [
      [{ present: true, used: false }, 200, 'BUTTON#link-pairing-check'],
      [{ present: true, used: true, device: { cid: 'sha256:new', display_label: 'pixel' } }, 200, 'H3#link-pairing-success-heading'],
      [{ present: false, used: false }, 200, 'window closed'],
      // No answer about the code: it stays, and so does the owner's place.
      [{ detail: 'nope' }, 500, 'BUTTON#link-pairing-check'],
    ];
    for (const [body, status, want] of runs) {
      const p = await dialogPage();
      p.holds.push((call) => call.url.startsWith('/app/network/api/pair/nonce-status'));
      const check = p.byId('link-pairing-check');
      keyPress(p, check);
      await settle();
      assert.ok(busy(check) && p.doc.activeElement === check, `busy and focused while out (on ${focusOn(p)})`);
      p.press(check);
      assert.ok(p.reads('/app/network/api/pair/nonce-status').length === 1, 'a press while busy asks nothing');
      lastCall(p, 'GET', '/app/network/api/pair/nonce-status').answer(body, status);
      await settle();
      const active = p.doc.activeElement;
      if (want === 'window closed') assert.ok(p.byId('link-pairing-window-closed').contains(active) && active.tagName === 'BUTTON', `the window-closed block's button (on ${focusOn(p)})`);
      else assert.ok(focusOn(p) === want, `${want} (on ${focusOn(p)})`);
    }
  });

  await test('"unpair this device" after pairing keeps focus while out, then the result line; a failure keeps the button', async () => {
    for (const fails of [false, true]) {
      const p = await dialogPage({ present: true, used: true, device: { cid: 'sha256:new', display_label: 'pixel' } }, {
        // What the journal lists decides a removal whose reply says nothing.
        'GET /app/network/api/clients': { clients: [Object.assign({}, NEVER, { cid: 'sha256:new', cid_short: 'new', display_label: 'pixel' })] },
      });
      p.press(p.byId('link-pairing-check'));
      await settle();
      const remove = p.byId('link-pairing-remove');
      assert.ok(remove.hidden === false, 'the success screen offers to unpair the new device');
      p.holds.push((call) => call.method === 'DELETE');
      keyPress(p, remove);
      await settle();
      assert.ok(busy(remove) && p.doc.activeElement === remove, `busy and focused while out (on ${focusOn(p)})`);
      p.press(remove);
      assert.ok(p.writes().filter((c) => c.method === 'DELETE').length === 1, 'a press while busy sends nothing');
      lastCall(p, 'DELETE', '/app/network/api/clients/').answer(fails ? { error: 'refused' } : {}, fails ? 503 : 200);
      await settle();
      const want = fails ? 'BUTTON#link-pairing-remove' : 'P#link-pairing-remove-result';
      assert.ok(focusOn(p) === want, `${fails ? 'failed' : 'unpaired'}: focus on ${want} (on ${focusOn(p)})`);
      assert.ok(p.byId('link-pairing-remove-result').hidden === false && !busy(remove), 'the result is shown and nothing is busy');
    }
  });

  await test('the code expiring and a new code keep focus in the dialog: its button, then the title', async () => {
    const p = await dialogPage();
    const copyBtn = p.q('[data-pairing-action="copy"]');
    copyBtn.focus();
    p.clock.advance(125000);
    await settle();
    const expired = p.byId('link-pairing-expired').querySelector('button');
    assert.ok(p.doc.activeElement === expired, `expiry: focus on "show a new one" (on ${focusOn(p)})`);
    p.press(expired);
    await settle();
    assert.ok(focusOn(p) === 'H3#link-pairing-dialog-title', `a new code: focus on the title (on ${focusOn(p)})`);
    assert.ok(p.byId('link-pairing-material').hidden === false, 'and the new code is shown');
  });

  await test('kept: closing the dialog by ×, "done" and Escape still goes back to "pair a device"', async () => {
    for (const how of ['x', 'done', 'escape']) {
      const p = await dialogPage();
      const opener = p.q('[data-pairing-action="open"]');
      const inside = how === 'x' ? p.q('#link-pairing-dialog .modal-close') : p.q('#link-pairing-material [data-pairing-action="close"]');
      inside.focus();
      if (how === 'escape') p.doc.dispatch(p.doc.body, { type: 'keydown', key: 'Escape' });
      else p.press(inside);
      p.clock.advance(16);
      await settle();
      assert.ok(p.byId('link-pairing-dialog').hidden === true, `${how}: the dialog is closed`);
      assert.ok(p.doc.activeElement === opener, `${how}: focus back on "pair a device" (on ${focusOn(p)})`);
    }
  });

  await test('bind_failed skips close confirmation, updates state on HTTP 500, hides this-computer pairing, and recovers on retry', async () => {
    const failedOpen = {
      open: true,
      can_change: true,
      windows_asks: false,
      listening_on: 'not_listening',
      bind_failed: true,
      agents_on_network: true,
      host_capabilities: { same_computer_pairing: true },
    };
    const recoveredOpen = {
      open: true,
      can_change: true,
      windows_asks: false,
      listening_on: 'local_network',
      bind_failed: false,
      agents_on_network: true,
      host_capabilities: { same_computer_pairing: true },
    };
    const answers = journal(copy, { 'GET /app/network/api/local-network': failedOpen });
    const p = await boot(env, '/app/network/', { answers });
    const toggle = p.byId('link-local-network-toggle');
    assert.strictEqual(p.byId('link-local-network').hidden, false, 'block shown on bind_failed');
    assert.strictEqual(toggle.hidden, false, 'retry toggle shown even when agents_on_network is true');
    assert.strictEqual(toggle.textContent, copy.LOCAL_NETWORK_OPEN_CTA, 'button invites opening');

    // First click retries POST /open directly (no close confirmation) and fails with HTTP 500.
    p.holds.push((call) => call.method === 'POST' && call.url.endsWith('/app/network/local-network/open'));
    p.press(toggle);
    await settle();
    assert.ok(p.q('.convey-question') === null, 'no close confirmation on bind_failed retry');
    assert.strictEqual(p.writes().length, 1, 'POST /open sent immediately');
    lastCall(p, 'POST', '/app/network/local-network/open').answer({ ...failedOpen, open: false }, 500);
    await settle();
    assert.strictEqual(p.byId('link-local-network-error').hidden, false, 'error alert shown on HTTP 500');
    assert.strictEqual(p.byId('link-local-network-state').textContent, copy.LOCAL_NETWORK_NOT_REACHABLE);
    assert.strictEqual(toggle.hidden, false, 'toggle remains retryable after HTTP 500');

    // Second click retries POST /open and recovers cleanly on HTTP 200.
    p.press(toggle);
    await settle();
    assert.strictEqual(p.writes().length, 2, 'second POST /open sent');
    lastCall(p, 'POST', '/app/network/local-network/open').answer(recoveredOpen, 200);
    await settle();
    assert.strictEqual(p.byId('link-local-network').hidden, true, 'non-Windows block hides after recovery');
    assert.strictEqual(p.byId('link-local-network-error').hidden, true, 'error alert clears after recovery');

    // Pairing recovery hides this-computer when POST /open leaves bind_failed: true.
    let local = {
      open: false,
      can_change: true,
      windows_asks: true,
      listening_on: 'this_pc',
      bind_failed: false,
      host_capabilities: { same_computer_pairing: true },
    };
    const pairAnswers = journal(copy, {
      'GET /app/network/api/local-network': () => local,
      'POST /app/network/pair-start': { reason_code: 'local_network_closed' },
    });
    const pm = await boot(env, '/app/network/', { answers: pairAnswers });
    pm.statuses.push([(call) => call.url === '/app/network/pair-start', 409]);
    pm.press(pm.q('[data-pairing-action="open"]'));
    await settle();
    const thisComputerBtn = pm.q('[data-pairing-action="this-computer"]');
    const openBtn = pm.q('[data-pairing-action="local-network-open"]');
    assert.strictEqual(thisComputerBtn.hidden, false, 'this-computer shown while loopback listens');
    assert.strictEqual(openBtn.hidden, false, 'open button shown in recovery');
    pm.holds.push((call) => call.method === 'POST' && call.url.endsWith('/app/network/local-network/open'));
    pm.press(openBtn);
    await settle();
    local = { ...local, listening_on: 'not_listening', bind_failed: true };
    lastCall(pm, 'POST', '/app/network/local-network/open').answer({
      open: false,
      can_change: true,
      windows_asks: true,
      listening_on: 'not_listening',
      bind_failed: true,
      host_capabilities: { same_computer_pairing: true },
    }, 500);
    await settle();
    assert.strictEqual(thisComputerBtn.hidden, true, 'this-computer hidden when bind_failed leaves loopback unbound');
    assert.strictEqual(openBtn.hidden, false, 'open button stays retryable after bind_failed 500');
  });

  await test('paired read-only bind_failed shows the block and issues zero writes on click', async () => {
    const answers = journal(copy, {
      'GET /app/network/api/local-network': {
        open: true,
        can_change: false,
        windows_asks: false,
        listening_on: 'not_listening',
        bind_failed: true,
        agents_on_network: true,
      },
    });
    const p = await boot(env, '/app/network/', { answers });
    assert.strictEqual(p.byId('link-local-network').hidden, false);
    assert.strictEqual(p.byId('link-local-network-toggle').hidden, true);
    assert.strictEqual(p.byId('link-local-network-note').textContent, copy.LOCAL_NETWORK_PAIRED_CHANGE_NOTE);
    p.press(p.byId('link-local-network-toggle'));
    await settle();
    assert.strictEqual(p.writes().length, 0, 'paired view never writes on click');
  });

  await test('omitting free_private_network keeps the legacy hosted setup and active portal handoff intact', async () => {
    const offPage = await boot(env, '/app/network/');
    offPage.press(offPage.byId('link-seg-hosted'));
    await settle();
    assert.strictEqual(offPage.byId('link-hosted-setup-legacy-note').hidden, false, 'legacy setup note shown when flag is absent');
    assert.strictEqual(offPage.byId('link-hosted-setup-free').hidden, true, 'free setup disclosure hidden when flag is absent');
    assert.strictEqual(offPage.byId('link-mode-hosted-paused').hidden, true, 'paused panel hidden when flag is absent');

    const activeAnswers = journal(copy, {
      'GET /app/network/api/state': { posture: 'spl', link_copy: copy },
      'GET /app/network/api/status': { posture: 'spl', reachability: 'online', device_addresses: [], vpn: null, home_address: '', home_candidates: [] },
      'GET /app/network/api/private-link': { state: 'enabled' },
    });
    const activePage = await boot(env, '/app/network/', { answers: activeAnswers });
    assert.strictEqual(activePage.byId('link-hosted-active-portal-handoff').hidden, false, 'legacy portal link shown when flag is absent');
    assert.strictEqual(activePage.byId('link-hosted-active-free').hidden, true, 'free active disclosure hidden when flag is absent');
  });

  await test('free private network shows relay disclosure before enabling, keeps preview side-effect-free, and turns on without portal handoff', async () => {
    let posture = 'direct';
    let plState = { state: 'not_enabled', reach_condition: 'off', actions: { enable: true, disable: false, cancel: false } };
    const answers = journal(copy, {
      'GET /app/network/api/state': () => ({ posture, link_copy: copy, free_private_network: true }),
      'GET /app/network/api/status': () => ({ posture, reachability: 'online', device_addresses: [], vpn: null, home_address: '192.168.1.5:7657', home_candidates: [] }),
      'GET /app/network/api/private-link': () => plState,
      'GET /app/network/api/clients': { clients: [DELIVERED] },
      'POST /app/network/private-link/enable': () => {
        posture = 'spl';
        plState = { state: 'enabled', reach_condition: 'ready', actions: { enable: false, disable: true, cancel: false } };
        return { state: 'enabled', status: plState };
      },
    });
    const p = await boot(env, '/app/network/', { answers });
    assert.strictEqual(p.byId('link-seg-byo').getAttribute('aria-checked'), 'true', 'starts on own network');
    assert.strictEqual(p.writes().length, 0, 'opening network issues no writes');

    p.press(p.byId('link-seg-hosted'));
    await settle();
    assert.strictEqual(p.writes().length, 0, 'previewing private network issues no writes');
    assert.strictEqual(p.byId('link-mode-hosted-setup').hidden, false, 'turn-on body shown');
    assert.strictEqual(p.byId('link-hosted-setup-legacy-note').hidden, true, 'legacy note hidden in free mode');
    assert.strictEqual(p.byId('link-hosted-setup-free').hidden, false, 'free disclosure container shown');
    assert.ok(p.byId('link-hosted-setup-free-surface').getAttribute('data-disclosure') === 'relay', 'surface relay disclosure present');
    assert.ok(p.byId('link-hosted-setup-free-details').getAttribute('data-disclosure') === 'relay-detail', 'expandable relay detail present');
    assert.strictEqual(p.byId('link-hosted-setup-free-details').hasAttribute('open'), false, 'detail disclosure starts collapsed');
    assert.strictEqual(p.byId('link-hosted-setup-away-note').hidden, false, 'paired-device away note shown when devices exist');

    p.press(p.byId('link-private-link-setup'));
    await settle();
    assert.strictEqual(p.writes().filter((c) => c.url === '/app/network/private-link/enable').length, 1, 'one POST /private-link/enable sent');
    assert.strictEqual(p.opened.length, 0, 'no external browser portal opened');
    assert.strictEqual(p.byId('link-mode-hosted-active').hidden, false, 'active body shown after turn-on');
    assert.strictEqual(p.byId('link-hosted-active-free').hidden, false, 'free active disclosure shown');
    assert.strictEqual(p.byId('link-hosted-active-portal-handoff').hidden, true, 'portal manage link hidden in free mode');
    assert.strictEqual(p.byId('link-hosted-active-away-note').hidden, false, 'active away note shown when devices exist');

    const emptyAnswers = journal(copy, {
      'GET /app/network/api/state': { posture: 'direct', link_copy: copy, free_private_network: true },
      'GET /app/network/api/private-link': { state: 'not_enabled', reach_condition: 'off' },
      'GET /app/network/api/clients': { clients: [] },
    });
    const emptyPage = await boot(env, '/app/network/', { answers: emptyAnswers });
    emptyPage.press(emptyPage.byId('link-seg-hosted'));
    await settle();
    assert.strictEqual(emptyPage.byId('link-hosted-setup-away-note').hidden, true, 'away note hidden when no devices are paired');
  });

  await test('free private network pending and enrollments_paused states are cancellable via POST /private-link/cancel', async () => {
    let plState = { state: 'not_enabled', reach_condition: 'off', actions: { enable: true, disable: false, cancel: false } };
    const answers = journal(copy, {
      'GET /app/network/api/state': { posture: 'direct', link_copy: copy, free_private_network: true },
      'GET /app/network/api/private-link': () => plState,
      'POST /app/network/private-link/enable': () => {
        plState = {
          state: 'pending',
          reach_condition: 'enrollments_paused',
          actions: { enable: false, disable: false, cancel: true },
          pending: { generation: 1, reason_code: 'enrollments_paused' },
        };
        return { state: 'pending', reason_code: 'enrollments_paused', status: plState };
      },
      'POST /app/network/private-link/cancel': () => {
        plState = { state: 'not_enabled', reach_condition: 'off', actions: { enable: true, disable: false, cancel: false } };
        return { success: true, service: 'spl', cancelled: true, status: plState };
      },
    });
    const p = await boot(env, '/app/network/', { answers });
    p.press(p.byId('link-seg-hosted'));
    await settle();
    p.press(p.byId('link-private-link-setup'));
    await settle();
    assert.strictEqual(p.byId('link-private-link-setup').hidden, true, 'turn-on button hidden while pending');
    assert.strictEqual(p.byId('link-private-link-operation').hidden, false, 'pending operation status visible');
    assert.strictEqual(p.byId('link-private-link-operation-cancel').hidden, false, 'cancel button visible while pending');
    assert.strictEqual(p.byId('link-private-link-operation-link').hidden, true, 'no portal link while pending');

    p.press(p.byId('link-private-link-operation-cancel'));
    await settle();
    assert.strictEqual(p.writes().filter((c) => c.url === '/app/network/private-link/cancel').length, 1, 'POST /private-link/cancel sent');
    assert.strictEqual(p.byId('link-private-link-operation-cancel').hidden, true, 'cancel button hidden after cancellation');
    assert.strictEqual(p.byId('link-seg-byo').getAttribute('aria-checked'), 'true', 'returns to own network after cancel');
    assert.strictEqual(p.byId('link-private-link-setup').hidden, false, 'turn-on choice available again after cancel');
  });

  await test('free private network surfaces renewal_outage, paused/suspended support, and lapsed legacy homes cleanly', async () => {
    const outageAnswers = journal(copy, {
      'GET /app/network/api/state': { posture: 'spl', link_copy: copy, free_private_network: true },
      'GET /app/network/api/status': { posture: 'spl', reachability: 'online', device_addresses: [], vpn: null, home_address: '192.168.1.5:7657', home_candidates: [] },
      'GET /app/network/api/private-link': { state: 'enabled', reach_condition: 'renewal_outage', actions: { enable: false, disable: true, cancel: false } },
      'GET /app/network/api/clients': { clients: [DELIVERED] },
    });
    const outagePage = await boot(env, '/app/network/', { answers: outageAnswers });
    assert.strictEqual(outagePage.byId('link-mode-hosted-active').hidden, false, 'outage keeps active controls mounted');
    assert.strictEqual(outagePage.byId('link-spl-check-again').hidden, false, 'outage shows check again button');
    assert.strictEqual(outagePage.byId('link-hosted-active-away-note').hidden, true, 'away note hidden during outage');
    assert.strictEqual(outagePage.byId('link-hosted-active-portal-handoff').hidden, true, 'no portal link during outage');
    assert.strictEqual(outagePage.byId('link-status-dot').classList.contains('is-amber'), true, 'outage shows amber status dot');

    for (const cond of ['paused', 'suspended']) {
      const pausedAnswers = journal(copy, {
        'GET /app/network/api/state': { posture: 'direct', link_copy: copy, free_private_network: true },
        'GET /app/network/api/private-link': { state: 'not_enabled', reach_condition: cond, actions: { enable: false, disable: false, cancel: false } },
      });
      const pausedPage = await boot(env, '/app/network/', { answers: pausedAnswers });
      assert.strictEqual(pausedPage.byId('link-mode-hosted-paused').hidden, false, `${cond} shows paused panel`);
      assert.strictEqual(pausedPage.byId('link-mode-hosted-setup').hidden, true, `${cond} hides turn-on button`);
      assert.strictEqual(pausedPage.byId('link-mode-hosted-active').hidden, true, `${cond} hides active body`);
      assert.strictEqual(pausedPage.byId('link-hosted-paused-support').getAttribute('href'), 'https://support.solstone.app/', `${cond} links to support`);
      assert.strictEqual(pausedPage.byId('link-status-dot').classList.contains('is-red'), true, `${cond} shows red status dot`);
    }

    const lapsedAnswers = journal(copy, {
      'GET /app/network/api/state': { posture: 'spl', link_copy: copy, free_private_network: true },
      'GET /app/network/api/status': { posture: 'spl', reachability: 'not-enrolled', device_addresses: [], vpn: null, home_address: '192.168.1.5:7657', home_candidates: [] },
      'GET /app/network/api/private-link': { state: 'not_enabled', reach_condition: 'lapsed', actions: { enable: true, disable: false, cancel: false } },
    });
    const lapsedPage = await boot(env, '/app/network/', { answers: lapsedAnswers });
    assert.strictEqual(lapsedPage.byId('link-seg-byo').getAttribute('aria-checked'), 'true', 'lapsed home presents as off');
    assert.strictEqual(lapsedPage.byId('link-mode-hosted-active').hidden, true, 'lapsed home hides active body');
    lapsedPage.press(lapsedPage.byId('link-seg-hosted'));
    await settle();
    assert.strictEqual(lapsedPage.byId('link-mode-hosted-setup').hidden, false, 'lapsed home offers turn-on choice');
    assert.strictEqual(lapsedPage.byId('link-mode-hosted-not-enrolled').hidden, true, 'lapsed home does not show legacy not-enrolled handoff');
  });

  await test('free private network turn-off skips portal links and pairing recovery routes through relay disclosure first', async () => {
    let posture = 'spl';
    let plState = { state: 'enabled', reach_condition: 'ready', actions: { enable: false, disable: true, cancel: false } };
    const disableAnswers = journal(copy, {
      'GET /app/network/api/state': () => ({ posture, link_copy: copy, free_private_network: true }),
      'GET /app/network/api/status': () => ({ posture, reachability: 'online', device_addresses: [], vpn: null, home_address: '192.168.1.5:7657', home_candidates: [] }),
      'GET /app/network/api/private-link': () => plState,
      'POST /app/network/private-link/disable': () => {
        posture = 'direct';
        plState = { state: 'not_enabled', reach_condition: 'off', actions: { enable: true, disable: false, cancel: false } };
        return { success: true, service: 'spl', result: { was_enabled: true }, status: plState };
      },
    });
    const p = await boot(env, '/app/network/', { answers: disableAnswers });
    p.press(p.byId('link-private-link-disable'));
    await settle();
    assert.ok(p.q('.convey-question'), 'turn-off asks confirmation first');
    answerQuestion(p, true);
    await settle();
    assert.strictEqual(p.writes().filter((c) => c.url === '/app/network/private-link/disable').length, 1, 'POST /private-link/disable sent');
    assert.strictEqual(p.byId('link-private-link-operation-link').hidden, true, 'post-turn-off keeps portal link hidden');

    const pairAnswers = journal(copy, {
      'GET /app/network/api/state': { posture: 'direct', link_copy: copy, free_private_network: true },
      'GET /app/network/api/private-link': { state: 'not_enabled', reach_condition: 'off' },
      'GET /app/network/api/local-network': { open: false, can_change: true, windows_asks: false, listening_on: 'this_pc', bind_failed: false },
      'POST /app/network/pair-start': { reason_code: 'local_network_closed' },
    });
    const pm = await boot(env, '/app/network/', { answers: pairAnswers });
    pm.statuses.push([(call) => call.url === '/app/network/pair-start', 409]);
    pm.press(pm.q('[data-pairing-action="open"]'));
    await settle();
    const repairBtn = pm.q('[data-pairing-action="private-link-repair"]');
    assert.strictEqual(repairBtn.hidden, false, 'pairing recovery offers private network option');
    pm.press(repairBtn);
    await settle();
    assert.strictEqual(pm.byId('link-pairing-dialog').hidden, true, 'pairing dialog closes to reveal network disclosure');
    assert.strictEqual(pm.byId('link-mode-hosted-setup').hidden, false, 'navigates to hosted turn-on disclosure');
    assert.strictEqual(pm.byId('link-hosted-setup-free').hidden, false, 'relay disclosure is visible before enabling');
    assert.strictEqual(pm.writes().filter((c) => c.url === '/app/network/private-link/enable').length, 0, 'pairing recovery does not enable before owner sees disclosure');
  });

  await test('SolDeviceCard.resolveDeviceBySlug fails closed on short, non-hex, unknown, or ambiguous prefixes and resolves unique >=6-hex prefixes', async () => {
    const p = makePage(env);
    const dc = p.window.SolDeviceCard;
    const list = [
      { cid: 'sha256:abcdef1111111111000000000000000000000000000000000000000000000001' },
      { cid: 'sha256:abcdef2222222222000000000000000000000000000000000000000000000002' },
    ];
    assert.strictEqual(dc.resolveDeviceBySlug(list, ''), null);
    assert.strictEqual(dc.resolveDeviceBySlug(list, 'abcde'), null, '<6 chars fails closed');
    assert.strictEqual(dc.resolveDeviceBySlug(list, 'zzzzzz'), null, 'non-hex fails closed');
    assert.strictEqual(dc.resolveDeviceBySlug(list, 'abcdef'), null, 'ambiguous 6-hex prefix fails closed');
    assert.strictEqual(dc.resolveDeviceBySlug(list, '999999'), null, 'unknown hex fails closed');
    assert.strictEqual(dc.resolveDeviceBySlug(list, 'abcdef1111111111'), list[0], 'unique 16-hex prefix resolves');
    assert.strictEqual(dc.resolveDeviceBySlug(list, 'abcdef2'), list[1], 'unique 7-hex prefix resolves');
    assert.strictEqual(dc.resolveDeviceBySlug(list, list[0].cid), list[0], 'full sha256 cid resolves');
  });

  await test('Network list layout puts mark -> devices -> reach by default, removes fake .link-app-onoff switch (E1), and auto-promotes reach when offline or 0 devices', async () => {
    const p = await boot(env);
    assert.ok(p.q('.link-app-onoff') === null, 'fake .link-app-onoff toggle is gone (E1)');
    const flow = p.byId('network-sections-flow');
    assert.strictEqual(flow.children[0].id, 'network-devices-section', 'healthy paired state puts devices before reach');
    assert.strictEqual(flow.children[1].id, 'link-reach-selector', 'reach selector follows devices');
    assert.strictEqual(p.byId('link-reach-jump').hidden, false, 'connection settings jump shown when reach is below');

    const emptyAnswers = journal(copy, { 'GET /app/network/api/clients': { clients: [] } });
    const emptyPage = await boot(env, '/app/network/', { answers: emptyAnswers });
    assert.strictEqual(emptyPage.byId('network-sections-flow').children[0].id, 'link-reach-selector', '0 paired devices auto-promotes reach above devices');

    const offlineAnswers = journal(copy, {
      'GET /app/network/api/status': { posture: 'direct', reachability: 'offline', device_addresses: [], vpn: null, home_address: '', home_candidates: [] },
    });
    const offlinePage = await boot(env, '/app/network/', { answers: offlineAnswers });
    assert.strictEqual(offlinePage.byId('network-sections-flow').children[0].id, 'link-reach-selector', 'offline state auto-promotes reach above devices');
  });

  await test('Network <-> Device Detail navigates in-place without re-fetching /api/state, restores via popstate, and degrades /api/push/paired-alerts cleanly', async () => {
    const cidHex = 'sha256:aaaa111122223333444455556666777788889999aaaabbbbccccddddeeeeffff';
    const device = Object.assign({}, DELIVERED, {
      cid: cidHex,
      cid_short: 'aaaa111122223333',
      display_label: 'Studio Mac',
      disambiguated_label: 'Studio Mac',
      security_advisory: { version: '2.0.100', fixed_in: '2.0.116', notes: 'https://solstone.app/releases/2.0.116' },
    });
    const answers = journal(copy, {
      'GET /app/network/api/clients': { clients: [device, NEVER] },
      'GET /api/push/paired-alerts': { items: [{ cid_short: 'aaaa111122223333', label: 'Studio Mac', paused: false, handle: 'h1' }] },
    });
    const p = await boot(env, '/app/network/', { answers });
    assert.strictEqual(p.reads('/app/network/api/state').length, 1);
    assert.strictEqual(p.reads('/api/push/paired-alerts').length, 0, 'paired-alerts not read on list view');

    p.press(p.q(`.client-card[data-cid="${cidHex}"] .sol-device-card-head`));
    await settle();
    assert.strictEqual(p.window.location.pathname, '/app/network/devices/aaaa111122223333');
    assert.strictEqual(p.reads('/app/network/api/state').length, 1, 'no /api/state re-fetch on in-place nav');
    assert.strictEqual(p.byId('network-list-shell').hidden, true);
    assert.strictEqual(p.byId('network-device-detail').hidden, false);
    assert.strictEqual(p.byId('network-device-detail').getAttribute('data-device-detail-ready'), 'true');
    assert.ok(p.q('[data-device-security-card]'), 'security advisory card shown on Device Detail');
    assert.ok(p.q('[data-device-alerts-row]'), 'matched alerts row rendered from /api/push/paired-alerts');
    assert.strictEqual(p.loads.length, 0, 'in-place click does not trigger full page navigation');

    p.window.history.back();
    await settle();
    assert.strictEqual(p.window.location.pathname, '/app/network/');
    assert.strictEqual(p.byId('network-list-shell').hidden, false);
    assert.strictEqual(p.byId('network-device-detail').hidden, true);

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
    p.press(p.q(`.client-card[data-cid="${cidHex}"] .sol-device-card-head`));
    await settle();
    p.press(p.byId('device-detail-back'));
    await settle();
    assert.strictEqual(p.window.location.pathname, '/app/network/');
    assert.deepStrictEqual(told, ['push,true,false', 'push,false,true']);

    // Unknown slug renders calm not-found state without error
    const missing = await boot(env, '/app/network/devices/deadbeefdeadbeef', { answers });
    assert.ok(missing.q('[data-device-not-found="true"]'), 'unknown slug renders calm not-found state');
    assert.strictEqual(missing.byId('network-device-detail').getAttribute('data-device-detail-ready'), 'true');

    // /api/push/paired-alerts 503 (injected BEFORE mount) degrades cleanly: fetched once, omits alerts row, no crash
    const errPage = makePage(env, '/app/network/devices/aaaa111122223333', {
      answers: journal(copy, { 'GET /app/network/api/clients': { clients: [device] } }),
    });
    errPage.statuses.push([(call) => call.url.startsWith('/api/push/paired-alerts'), 503]);
    errPage.loadScript();
    errPage.place();
    await errPage.mount();
    await settle();
    assert.strictEqual(errPage.reads('/api/push/paired-alerts').length, 1, 'paired-alerts was actually fetched');
    assert.ok(errPage.q('[data-device-alerts-row]') === null, '503 paired-alerts omits alerts row gracefully');
    assert.strictEqual(errPage.errors.length, 0);

    // Negative can_forget gating + G3-306 details contract:
    // can_forget: false -> unpair only, no .client-forget; details has last added, last check-in, .client-stat-note, zero <dt title=>
    assert.ok(errPage.q('#network-device-detail .client-forget') === null, 'can_forget: false omits forget');
    assert.ok(errPage.q('#network-device-detail [data-network-action="unpair"]'), 'can_forget: false renders unpair');
    const detailText = errPage.byId('network-device-detail').textContent;
    assert.ok(detailText.includes('last added') && detailText.includes('last check-in'), 'G3-306 labels present on Device Detail');
    assert.ok(errPage.q('#network-device-detail .client-stat-note'), 'G3-306 check-in explanation sits in .client-stat-note');
    assert.strictEqual(errPage.byId('network-device-detail').querySelectorAll('dt[title]').length, 0, 'G3-306 uses zero <dt title=>');

    // can_forget: true -> .client-forget present, fallback unpair starts hidden
    const forgetPage = await boot(env, '/app/network/devices/never');
    assert.ok(forgetPage.q('#network-device-detail .client-forget'), 'can_forget: true renders forget');
    assert.strictEqual(forgetPage.q('#network-device-detail [data-forget-fallback-unpair]').hidden, true, 'can_forget: true hides unpair fallback initially');
  });

  await test('access notice ?highlight={occ} replaces into Device Detail for still-paired device with one visible highlight, or stays on list if removed', async () => {
    const occ = 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa';
    const cidHex = 'sha256:bbbb111122223333444455556666777788889999aaaabbbbccccddddeeeeffff';
    const device = Object.assign({}, DELIVERED, { cid: cidHex, cid_short: 'bbbb111122223333', disambiguated_label: 'Phone (bbbb11)' });
    const pairedAnswers = journal(copy, {
      'GET /app/network/api/clients': { clients: [device] },
      [`GET /app/network/api/access-highlight/${occ}`]: { card: cidHex, cid_short: 'bbbb111122223333', label: 'Phone (bbbb11)' },
    });
    const p = await boot(env, `/app/network/?highlight=${occ}`, { answers: pairedAnswers });
    assert.strictEqual(p.window.location.pathname, '/app/network/devices/bbbb111122223333');
    assert.strictEqual(p.window.location.search, `?highlight=${occ}`);
    assert.strictEqual(p.byId('network-list-shell').hidden, true);
    assert.strictEqual(p.byId('network-device-detail').hidden, false);
    const highlighted = p.doc.querySelectorAll(`[data-notice-highlight="${occ}"]`);
    assert.strictEqual(highlighted.length, 1, 'exactly one highlighted node across the entire view');
    assert.ok(p.byId('network-device-detail').contains(highlighted[0]), 'highlight node lives inside Device Detail');
    assert.strictEqual(p.window.SolNotice.isNodeVisible(highlighted[0]), true, 'highlight banner is visible');
    assert.ok(highlighted[0].textContent.includes('Phone (bbbb11)'), 'banner uses canonical disambiguated label');

    const removedAnswers = journal(copy, {
      'GET /app/network/api/clients': { clients: [DELIVERED] },
      [`GET /app/network/api/access-highlight/${occ}`]: { banner: 'removed', label: 'Old Tablet' },
    });
    const rem = await boot(env, `/app/network/?highlight=${occ}`, { answers: removedAnswers });
    assert.strictEqual(rem.window.location.pathname, '/app/network/', 'removed device stays on list view');
    assert.strictEqual(rem.byId('network-list-shell').hidden, false);
    const remHighlighted = rem.doc.querySelectorAll(`[data-notice-highlight="${occ}"]`);
    assert.strictEqual(remHighlighted.length, 1);
    assert.ok(remHighlighted[0].textContent.includes('Old Tablet'));

    // Regression: navigating back to /app/network/ or unpairing after landing via ?highlight={occ}
    // must NOT be hijacked back to the highlighted device on subsequent polls or post-unpair reload.
    let clientsState = [device, DELIVERED];
    const navAnswers = journal(copy, {
      'GET /app/network/api/clients': () => ({ clients: clientsState }),
      [`GET /app/network/api/access-highlight/${occ}`]: { card: cidHex, cid_short: 'bbbb111122223333', label: 'Phone (bbbb11)' },
    });
    const navP = await boot(env, `/app/network/?highlight=${occ}`, { answers: navAnswers });
    assert.strictEqual(navP.window.location.pathname, '/app/network/devices/bbbb111122223333');
    navP.press(navP.q('#network-device-detail [data-device-back="true"]'));
    await settle();
    assert.strictEqual(navP.window.location.pathname, '/app/network/', 'back link leaves Device Detail');
    assert.strictEqual(navP.byId('network-list-shell').hidden, false);
    clientsState = [device, Object.assign({}, DELIVERED, { failing: true })];
    navP.clock.advance(30000);
    await settle();
    assert.strictEqual(navP.window.location.pathname, '/app/network/', '30s structural poll does not hijack owner back to highlighted device');
    assert.strictEqual(navP.byId('network-list-shell').hidden, false);

    // Unpairing the highlighted device returns cleanly to /app/network/ without hijacking back to not-found detail.
    let unpairClients = [device, DELIVERED];
    const unpairAnswers = journal(copy, {
      'GET /app/network/api/clients': () => ({ clients: unpairClients }),
      [`GET /app/network/api/access-highlight/${occ}`]: { card: cidHex, cid_short: 'bbbb111122223333', label: 'Phone (bbbb11)' },
    });
    const upP = await boot(env, `/app/network/?highlight=${occ}`, { answers: unpairAnswers });
    assert.strictEqual(upP.window.location.pathname, '/app/network/devices/bbbb111122223333');
    unpairClients = [DELIVERED];
    upP.press(upP.q('#network-device-detail [data-network-action="unpair"]'));
    answerQuestion(upP);
    await settle();
    assert.strictEqual(upP.window.location.pathname, '/app/network/', 'unpairing highlighted device returns to list');
    assert.strictEqual(upP.byId('network-list-shell').hidden, false, 'list stays visible after unpairing highlighted device');
    assert.strictEqual(upP.byId('network-device-detail').hidden, true, 'detail stays hidden after unpairing highlighted device');

    // Cold-loading /app/network/devices/{slug} when GET /app/network/api/clients returns 503 renders an error with retry and recovers.
    let failFirst = true;
    const coldPage = makePage(env, '/app/network/devices/delivered', {
      answers: journal(copy, { 'GET /app/network/api/clients': () => ({ clients: [DELIVERED] }) }),
    });
    coldPage.statuses.push([(call) => call.url.startsWith('/app/network/api/clients') && failFirst, 503]);
    coldPage.loadScript();
    coldPage.place();
    await coldPage.mount();
    await pass(coldPage, 6000);
    assert.strictEqual(coldPage.byId('network-device-detail').hidden, false);
    const retryBtn = coldPage.byId('device-detail-body').querySelector('.surface-state--error .surface-state-retry');
    assert.ok(retryBtn, 'cold-load 503 renders visible error with retry inside #device-detail-body');
    failFirst = false;
    coldPage.press(retryBtn);
    await settle();
    assert.ok(coldPage.byId('device-detail-body').querySelector('.device-detail-title'), 'retry recovers into Device Detail');
    assert.strictEqual(coldPage.byId('network-device-detail').getAttribute('data-device-detail-ready'), 'true');
  });

  await test('bundled code cleanups E3, E5, E6, E7, E9 behave cleanly', async () => {
    // E5: unpair preserves server removalunknown error verbatim
    const p5 = await boot(env, '/app/network/devices/delivered', {
      answers: journal(copy, {
        'DELETE /app/network/api/clients/sha256%3Adelivered': { reason_code: 'migration_state_unavailable', error: 'removalunknown: relay did not confirm revocation' },
      }),
    });
    p5.statuses.push([(call) => call.method === 'DELETE', 503]);
    p5.press(p5.q('#network-device-detail [data-network-action="unpair"]'));
    answerQuestion(p5);
    await settle();
    assert.strictEqual(p5.shown[0], 'removalunknown: relay did not confirm revocation', 'E5 preserves server error verbatim');

    // E3: 503 on forget exposes unpair fallback alongside server detail
    const p3 = await boot(env, '/app/network/devices/never', {
      answers: journal(copy, { 'POST /app/network/api/devices/sha256%3Anever/forget': { reason_code: 'device_activity_unavailable', detail: 'journal busy' } }),
    });
    p3.statuses.push([(call) => /\/forget$/.test(call.url), 503]);
    const forgetRow = p3.q('#network-device-detail .client-forget');
    p3.press(forgetRow.querySelector('[data-forget-action="ask"]'));
    p3.press(forgetRow.querySelector('[data-forget-action="confirm"]'));
    await settle();
    assert.strictEqual(p3.q('#network-device-detail [data-forget-fallback-unpair]').hidden, false, 'E3 503 exposes unpair fallback');

    // E7: radiogroup arrow keys switch reach mode and createClientLabels resets dirty when reverting to saved value
    const p7 = await boot(env);
    p7.byId('link-seg-byo').focus();
    p7.doc.dispatch(p7.byId('link-seg-byo'), { type: 'keydown', key: 'ArrowRight' });
    await settle();
    assert.strictEqual(p7.byId('link-seg-hosted').getAttribute('aria-checked'), 'true', 'E7 ArrowRight selects hosted');
    const labels = p7.window.NetworkRender.createClientLabels({
      request: async (_cid, label) => ({
        state: 'saved',
        value: {
          protocol_version: 1,
          revision: 2,
          owner_label: label,
          display_label: label || 'suze',
          reported: null,
          updated_at: '2026-12-20T00:00:00Z',
        },
      }),
      changed: () => {},
    });
    labels.receive([Object.assign({}, DELIVERED, { owner_label: 'desk', disambiguated_label: 'desk (delive)', description_revision: 1 })]);
    labels.input(DELIVERED.cid, 'desk 2');
    assert.strictEqual(labels.editor(DELIVERED.cid).dirty, true);
    labels.input(DELIVERED.cid, 'desk');
    assert.strictEqual(labels.editor(DELIVERED.cid).dirty, false, 'E7 reverting draft resets dirty');
    labels.input(DELIVERED.cid, 'Studio Pro');
    await labels.save(DELIVERED.cid);
    assert.strictEqual(labels.editor(DELIVERED.cid).row.disambiguated_label, null, 'save clears stale disambiguated_label immediately');
    assert.strictEqual(p7.window.SolDeviceCard.canonicalLabel(labels.editor(DELIVERED.cid).row), 'Studio Pro', 'canonicalLabel reflects renamed label immediately');

    // E9: clock-skewed device uses server capture_elapsed_ms rather than local Date.now() - last_accepted_ingest_at
    const skewed = Object.assign({}, DELIVERED, {
      cid: 'sha256:skewed',
      capture_state: 'idle',
      clock_skew: true,
      capture_elapsed_ms: 180000,
      last_accepted_ingest_at: '2020-01-01T00:00:00Z',
    });
    assert.strictEqual(p7.window.SolDeviceCard.effectiveCaptureElapsedMs(skewed, Date.now()), 180000, 'E9 respects server capture_elapsed_ms');
    const skewedNoElapsed = Object.assign({}, skewed, { capture_elapsed_ms: null });
    assert.strictEqual(p7.window.SolDeviceCard.effectiveCaptureElapsedMs(skewedNoElapsed, Date.now()), null, 'E9 fails safe without server elapsed when clock_skew is true');

    // Flagged Device Detail highlights app version row with inline security pill + target version,
    // and Enter-key rename redraws Security Advisory card body + colliding (cid6) title while restoring input focus.
    let currentOwnerLabel = null;
    let currentDisambiguated = 'Studio Box';
    const flaggedClient = () => Object.assign({}, DELIVERED, {
      cid: 'sha256:aaaa111122223333',
      cid_short: 'aaaa111122223333',
      owner_label: currentOwnerLabel,
      display_label: currentOwnerLabel || 'Studio Box',
      disambiguated_label: currentDisambiguated,
      description_revision: currentOwnerLabel ? 2 : 1,
      reported: { name: 'Studio Box', platform: 'linux', device_type: 'desktop', app_id: 'solstone-linux', app_version: '2.0.38' },
      security_advisory: { version: '2.0.38', fixed_in: '2.0.75', notes: 'https://solstone.app/security/linux' },
    });
    const peerClient = Object.assign({}, NEVER, {
      cid: 'sha256:bbbb222233334444',
      cid_short: 'bbbb222233334444',
      display_label: 'Desk',
      disambiguated_label: 'Desk (bbbb22)',
    });
    const pSec = await boot(env, '/app/network/devices/aaaa111122223333', {
      answers: journal(copy, {
        'GET /app/network/api/clients': () => ({ clients: [flaggedClient(), peerClient] }),
        'PATCH /app/network/api/clients/sha256%3Aaaaa111122223333/label': () => {
          currentOwnerLabel = 'Desk';
          currentDisambiguated = 'Desk (aaaa11)';
          return {
            protocol_version: 1,
            revision: 2,
            owner_label: 'Desk',
            display_label: 'Desk',
            reported: flaggedClient().reported,
            updated_at: '2026-12-20T00:00:00Z',
          };
        },
      }),
    });
    const verRow = pSec.q('#network-device-detail .device-detail-fact-row.is-security');
    assert.ok(verRow, 'flagged Device Detail highlights app version fact row');
    assert.ok(verRow.querySelector('.device-detail-version-outdated'), 'outdated version value highlighted');
    assert.ok(verRow.querySelector('.sol-device-pill.sol-device-pill--danger.is-security'), 'inline danger-wash security update pill rendered in app version row');
    assert.ok(verRow.textContent.includes('2.0.75'), 'target fixed version shown in app version row');
    const nameInput = pSec.q('#network-device-detail [data-label-action="input"]');
    nameInput.focus();
    nameInput.value = 'Desk';
    pSec.doc.dispatch(nameInput, { type: 'input' });
    pSec.doc.dispatch(nameInput.closest('form'), { type: 'submit' });
    await settle();
    assert.strictEqual(pSec.q('#network-device-detail .device-detail-title').textContent, 'Desk (aaaa11)', 'Enter-key rename updates colliding (cid6) title');
    assert.ok(
      pSec.q('#network-device-detail .device-detail-card--danger').textContent.includes('Desk (aaaa11)'),
      'Enter-key rename updates Security Advisory card body',
    );
    assert.strictEqual(pSec.doc.activeElement?.dataset?.labelAction, 'input', 'input focus preserved after Enter-key rename redraw');
  });

  // ---- changes whose reply is lost

  const said = (p, id, values) => p.window.JournalI18n.render(id, values);
  const unsettled = (p, state = 'unconfirmed') => p.window.SolWrites.unsettledText(state);

  // How the journal ends the change under test. `commit` makes it, and gives
  // the body of an ordinary answer.
  const ENDINGS = {
    ok: (call, commit) => call.answer(commit()),
    'commit-500': (call, commit) => { commit(); call.answer({ reason_code: 'internal_error', error: 'later work failed' }, 500); },
    'commit-503': (call, commit) => { commit(); call.answer({ error: 'later work failed' }, 503); },
    'commit-lost-body': (call, commit) => { commit(); call.cut(200); },
    'commit-no-answer': (call, commit) => { commit(); call.fail(new TypeError('Failed to fetch')); },
    never: (call) => call.fail(new TypeError('Failed to fetch')),
    ended: (call) => call.answer({ reason_code: 'pl_revoked', error: 'journal says no' }, 403),
    held: () => {},
  };
  const AFTER_COMMIT = Object.keys(ENDINGS).filter((name) => name.startsWith('commit-'));

  // A journal that keeps what it is told, and counts how often it was changed.
  function keeping(start = {}) {
    const j = {
      devices: [DELIVERED, NEVER].map((row) => Object.assign({ description_revision: 1 }, row)),
      home: '192.168.1.5:7657', open: true, free: false, link: { state: 'not_enabled', posture: 'direct' },
      ending: 'ok', commits: 0, changes: [], used: false, invitations: new Set(), codes: 0,
      ...start,
    };
    const drop = (cid) => { j.devices = j.devices.filter((row) => row.cid !== cid); return { ok: true }; };
    // Agents on the network keep it open whatever was chosen here.
    const local = () => {
      const open = j.open || j.agents === true;
      return { open, can_change: true, windows_asks: true, listening_on: open || j.closing ? 'local_network' : 'this_pc', agents_on_network: j.agents === true };
    };
    j.local = local;
    // A private network that lapsed isn't enabled, and its posture is still `spl`.
    const spl = () => (j.link.posture || (j.link.state === 'enabled' ? 'spl' : 'direct'));
    const link = (next) => { j.link = next; return { ok: true, state: next.state, status: next, operation: next.operation }; };
    const base = journal(copy, {
      'GET /app/network/api/state': () => ({ posture: spl(), link_copy: copy, free_private_network: j.free, keyed_pairing: j.keyed === true }),
      'GET /app/network/api/status': () => ({
        posture: spl(), reachability: 'online', device_addresses: [], vpn: null, home_address: j.home, home_candidates: [],
      }),
      'GET /app/network/api/clients': () => ({ clients: j.devices }),
      'GET /app/network/api/private-link': () => ({ posture: spl(), ...j.link }),
      'GET /app/network/api/local-network': local,
      'GET /app/network/api/pair/nonce-status': () => ({ present: true, used: j.used, device: j.used ? { cid: DELIVERED.cid, display_label: 'suze' } : undefined }),
    });
    const id = (path) => decodeURIComponent(path.split('/')[5]);
    const changes = [
      ['DELETE', /\/api\/clients\/[^/]+$/, (path) => drop(id(path))],
      ['POST', /\/forget$/, (path) => drop(id(path))],
      ['PATCH', /\/label$/, (path, body) => {
        const row = j.devices.find((at) => at.cid === id(path));
        Object.assign(row, { owner_label: body.label, display_label: body.label || 'reported', description_revision: row.description_revision + 1 });
        return { protocol_version: 1, revision: row.description_revision, owner_label: row.owner_label, display_label: row.display_label, reported: null, updated_at: '2026-12-20T00:00:00Z' };
      }],
      ['POST', /\/host-address$/, (_path, body) => { j.home = body.home_address; return { ok: true, home_address: j.home }; }],
      ['POST', /\/local-network\/(open|close)$/, (path) => { j.open = path.endsWith('open'); return local(); }],
      ['POST', /\/private-link\/enable$/, () => link(j.free
        ? { state: 'enabled', reach_condition: 'ready', actions: { disable: true } }
        : { state: 'not_enabled', operation: { phase: 'waiting', portal_url: 'https://services.example/consent' } })],
      ['POST', /\/private-link\/(disable|cancel)$/, () => link({ state: 'not_enabled', reach_condition: 'off' })],
      ['POST', /\/pair-start$/, (_path, body) => {
        if (body.invitation === 'close') { j.invitations.delete(body.window); return { present: false }; }
        j.codes += 1;
        if (body.invitation !== 'open') return material();
        const key = String(j.codes).padStart(32, '0');
        j.invitations.add(key);
        return { ...material(), nonce: undefined, window: key, mark: {} };
      }],
    ];
    j.answers = (url, opts, call) => {
      const { pathname } = new URL(url, ORIGIN);
      const body = opts?.body ? JSON.parse(opts.body) : {};
      if (body.invitation === 'check') return { present: j.invitations.has(body.window), pending: false, used: j.usedKeyed === true, device: j.usedKeyed ? { cid: DELIVERED.cid, display_label: 'suze' } : undefined };
      const hit = changes.find(([method, path]) => method === call.method && path.test(pathname));
      if (!hit) return base(url, opts);
      j.changes.push(call);
      const commit = () => { j.commits += 1; return hit[2](pathname, body); };
      const ending = typeof j.ending === 'function' ? j.ending : ENDINGS[j.ending];
      ending(call, commit);
      return undefined;
    };
    return j;
  }

  async function keepingPage(address, start) {
    const j = keeping(start);
    const p = await boot(env, address, { answers: j.answers });
    return { p, j };
  }

  function type(p, input, text) {
    input.focus();
    input.value = text;
    p.doc.dispatch(input, { type: 'input' });
  }

  const detail = (p, s) => p.q(`#network-device-detail ${s}`);
  const headline = (p) => p.byId('link-private-link-operation-headline').textContent;
  const HOSTED = (p) => { if (p.byId('link-seg-hosted').getAttribute('aria-checked') !== 'true') p.press(p.byId('link-seg-hosted')); };

  // `done` is what the owner sees of a change that was made, `says` where the
  // page tells what became of it, and `typed` what has to outlive a bad ending.
  const CHANGES = {
    unpair: {
      address: '/app/network/devices/delivered',
      act: (p) => { p.press(detail(p, '[data-network-action="unpair"]')); answerQuestion(p); },
      done: (p) => p.window.location.pathname === '/app/network/' && cards(p).length === 1,
      says: (p) => (p.byId('errorModal').hidden ? '' : p.byId('errorMessage').textContent),
      refusal: ['authorization_ledger_unreadable', 503],
    },
    forget: {
      address: '/app/network/devices/never',
      act: (p) => { p.press(detail(p, '[data-forget-action="ask"]')); p.press(detail(p, '[data-forget-action="confirm"]')); },
      done: (p) => p.window.location.pathname === '/app/network/' && cards(p).length === 1,
      says: (p) => detail(p, '.client-forget-status')?.textContent || '',
      refusal: ['device_has_delivered', 409],
    },
    rename: {
      address: '/app/network/devices/delivered', repeatable: true,
      act: (p) => { type(p, detail(p, '[data-label-action="input"]'), 'desk'); p.doc.dispatch(detail(p, '[data-label-cid]'), { type: 'submit' }); },
      done: (p) => detail(p, '.device-detail-title').textContent === 'desk'
        && detail(p, '.client-label-status').textContent === said(p, 'journal.window.network.device.label.saved'),
      says: (p) => detail(p, '.client-label-status').textContent,
      typed: (p) => detail(p, '[data-label-action="input"]').getAttribute('value') === 'desk',
      refusal: ['client_description_forbidden', 403],
    },
    'home address': {
      repeatable: true,
      act: (p) => {
        p.byId('link-host-address-override').open = true;
        type(p, p.byId('link-host-address-input'), '10.0.0.9:7657');
        p.press(p.byId('link-host-address-apply'));
      },
      done: (p) => p.byId('link-home-address').textContent === '10.0.0.9:7657' && p.byId('link-host-address-error').hidden,
      says: (p) => (p.byId('link-host-address-error').hidden ? '' : p.byId('link-host-address-error').textContent),
      typed: (p) => p.byId('link-host-address-input').value === '10.0.0.9:7657',
      refusal: ['invalid_config_value', 400],
    },
    'local network off': {
      repeatable: true,
      act: (p) => { p.press(p.byId('link-local-network-toggle')); if (p.q('.convey-question')) answerQuestion(p); },
      done: (p, j) => !j.open && p.byId('link-local-network-toggle').textContent === copy.LOCAL_NETWORK_OPEN_CTA && p.byId('link-local-network-error').hidden,
      says: (p) => (p.byId('link-local-network-error').hidden ? '' : p.byId('link-local-network-error').textContent),
      refusal: null,
    },
    'local network on': {
      repeatable: true, start: { open: false },
      act: (p) => p.press(p.byId('link-local-network-toggle')),
      done: (p, j) => j.open && p.byId('link-local-network-error').hidden && p.byId('link-local-network-toggle').textContent !== copy.LOCAL_NETWORK_OPEN_CTA,
      says: (p) => (p.byId('link-local-network-error').hidden ? '' : p.byId('link-local-network-error').textContent),
      refusal: null,
    },
    'private network on': {
      start: { free: true, link: { state: 'not_enabled', reach_condition: 'off', actions: { enable: true } } },
      act: (p) => { HOSTED(p); p.press(p.byId('link-private-link-setup')); },
      done: (p) => headline(p) === copy.PRIVATE_LINK_SETUP_SUCCESS,
      says: headline,
      again: (p) => p.press(p.byId('link-private-link-operation-retry')),
      refusal: null,
    },
    'private network on, by the older way': {
      act: (p) => { HOSTED(p); p.press(p.byId('link-private-link-setup')); },
      done: (p) => headline(p) === copy.PRIVATE_LINK_SETTING_UP && !p.byId('link-private-link-operation-link').hidden,
      // Its buttons wait for the setup it started, which runs in the journal.
      follows: true,
      says: headline,
      again: (p) => p.press(p.byId('link-private-link-operation-retry')),
      refusal: null,
    },
    'private network off': {
      repeatable: true, start: { free: true, link: { state: 'enabled', reach_condition: 'ready', actions: { disable: true } } },
      act: (p) => { p.press(p.byId('link-private-link-disable')); answerQuestion(p); },
      done: (p) => headline(p) === copy.PRIVATE_LINK_DISABLE_SUCCESS,
      says: headline,
      again: (p) => p.press(p.byId('link-private-link-operation-retry')),
      refusal: null,
    },
    'private network called off': {
      repeatable: true, start: { free: true, link: { state: 'pending', reach_condition: 'off', actions: { cancel: true } } },
      act: (p) => p.press(p.byId('link-private-link-operation-cancel')),
      done: (p) => headline(p) === said(p, 'journal.window.network.free.cancelled.headline'),
      // A start that still waits is drawn as that, with the doubt under it.
      says: (p) => (p.byId('link-private-link-operation-detail').textContent === unsettled(p) ? unsettled(p) : headline(p)),
      again: (p) => p.press(p.byId('link-private-link-operation-retry')),
      refusal: null,
    },
    'unpair the device just paired': {
      start: { used: true },
      before: async (p, j) => {
        p.press(p.q('[data-pairing-action="open"]'));
        await settle();
        p.press(p.byId('link-pairing-check'));
        await settle();
        j.commits = 0;
        j.changes.length = 0;
      },
      act: (p) => p.press(p.byId('link-pairing-remove')),
      done: (p) => p.byId('link-pairing-remove').hidden && p.byId('link-pairing-remove-result').textContent === copy.SUCCESS_REMOVED && cards(p).length === 1,
      says: (p) => (p.byId('link-pairing-remove-result').hidden ? '' : p.byId('link-pairing-remove-result').textContent),
      refusal: ['authorization_ledger_malformed', 503],
    },
  };

  async function pressed(change, ending) {
    const { p, j } = await keepingPage(change.address || '/app/network/', { ...change.start });
    await change.before?.(p, j);
    const quiet = stuck(p);
    j.ending = ending;
    change.act(p);
    await settle();
    return { p, j, busy: () => stuck(p) - quiet };
  }
  const stuck = (p) => p.main.querySelectorAll('[aria-busy="true"], [aria-disabled="true"], button[disabled]').length;

  for (const [name, change] of Object.entries(CHANGES)) {
    await test(`${name}: made, and the reply lost, it ends as made, sent once`, async () => {
      for (const ending of ['ok', ...AFTER_COMMIT]) {
        const { p, j, busy } = await pressed(change, ending);
        await pass(p, 1000);
        assert.ok(j.changes.length === 1 && j.commits === 1, `${ending}: ${j.changes.length} sent, ${j.commits} made`);
        assert.ok(change.done(p, j), `${ending}: shown as made (says "${change.says(p)}")`);
        assert.ok(change.says(p) !== unsettled(p), `${ending}: and no doubt left`);
        assert.ok(change.follows || busy() <= 0, `${ending}: nothing stays busy`);
      }
    });

    await test(`${name}: made while the link goes, it is shown as made on the return`, async () => {
      const { p, j } = await keepingPage(change.address || '/app/network/', { ...change.start });
      await change.before?.(p, j);
      j.ending = (call, commit) => { commit(); p.setLink(true); call.fail(new TypeError('Failed to fetch')); };
      change.act(p);
      await settle();
      assert.ok(!change.done(p, j), 'not shown as made before anyone knows');
      p.setLink(false);
      p.window.dispatchEvent?.({ type: 'online' });
      await pass(p, 6000);
      assert.ok(j.changes.length === 1 && j.commits === 1, `${j.changes.length} sent, ${j.commits} made`);
      assert.ok(change.done(p, j), `shown as made (says "${change.says(p)}")`);
    });

    await test(`${name}: not made, and no answer, it says it can't tell and never shows it as made`, async () => {
      const { p, j, busy } = await pressed(change, 'never');
      await pass(p, 1000);
      assert.ok(j.changes.length === 1 && j.commits === 0, 'sent once');
      assert.ok(!change.done(p, j), 'not shown as made');
      assert.ok(change.says(p) === unsettled(p), `the page says so (says "${change.says(p)}")`);
      assert.ok(busy() <= 0, 'and the control works at once');
      if (change.typed) assert.ok(change.typed(p), 'what was typed stays');
      // The same press again.
      j.ending = 'ok';
      (change.again || change.act)(p);
      await settle();
      if (change.repeatable) {
        await pass(p, 1000);
        assert.ok(j.changes.length === 2 && j.commits === 1 && change.done(p, j), `it goes again and is made (${j.changes.length} sent, says "${change.says(p)}")`);
        return;
      }
      assert.ok(j.changes.length === 1, 'nothing goes again by itself');
      assert.ok(p.q('.convey-question'), 'the owner is asked first');
      answerQuestion(p, null);
      await settle();
      assert.ok(j.changes.length === 1 && !change.done(p, j), 'and a no sends nothing');
    });

    await test(`${name}: made after the page gave up waiting, the late reply shows it`, async () => {
      const { p, j, busy } = await pressed(change, 'held');
      assert.ok(busy() > 0, 'busy while it is out');
      await pass(p, 62000);
      assert.ok(j.changes.length === 1 && change.says(p) === unsettled(p), `it says it can't tell (says "${change.says(p)}")`);
      // Landing now, its answer is all the page needs.
      let answer;
      j.ending = (_call, commit) => { answer = commit(); };
      const held = j.changes[0];
      j.answers(held.url, { method: held.method, body: held.body }, { method: held.method });
      j.changes.length = 1;
      held.answer(answer);
      await pass(p, 1000);
      assert.ok(change.done(p, j), `shown as made (says "${change.says(p)}")`);
    });

    await test(`${name}: an answer that access has ended is that, and nothing was removed or changed`, async () => {
      const { p, j } = await pressed(change, 'ended');
      assert.ok(j.changes.length === 1 && !change.done(p, j), 'not shown as made');
      assert.ok(change.says(p) !== unsettled(p) && change.says(p) !== '', `the journal's own words (says "${change.says(p)}")`);
      assert.ok(p.reads('/api/shell').length === 1, 'and access is checked');
    });

    if (change.refusal) {
      await test(`${name}: a refusal shows the journal's reason`, async () => {
        const [reason, status] = change.refusal;
        const { p, j, busy } = await pressed(change, (call) => call.answer({ reason_code: reason, error: 'journal says no' }, status));
        assert.ok(j.changes.length === 1 && !change.done(p, j), 'sent once, and not shown as made');
        assert.ok(change.says(p) === 'journal says no', `says "${change.says(p)}"`);
        assert.ok(busy() <= 0, 'nothing stays busy');
      });
    }
  }

  await test('a name the journal can\'t take says so, and stays to be changed', async () => {
    const { p, j, busy } = await pressed(CHANGES.rename, (call) => call.answer({ reason_code: 'client_description_invalid', error: 'journal says no' }, 400));
    assert.ok(CHANGES.rename.says(p) === said(p, 'journal.window.network.window.explanation.use.a.shorter.name.without.control'), CHANGES.rename.says(p));
    assert.ok(CHANGES.rename.typed(p) && busy() <= 0 && j.commits === 0);
  });

  await test('a removal that ends on another device\'s page leaves that page alone, and names the one it was about', async () => {
    for (const act of [CHANGES.unpair, CHANGES.forget]) {
      for (const ending of ['commit-500', 'never']) {
        const { p, j } = await keepingPage(act.address);
        j.ending = 'held';
        act.act(p);
        await settle();
        const cid = decodeURIComponent(j.changes[0].url.split('/')[5]);
        const name = cid === DELIVERED.cid ? DELIVERED.display_label : NEVER.display_label;
        const other = cid === DELIVERED.cid ? 'never' : 'delivered';
        // Straight to another device, with the first one's removal still out.
        p.window.history.pushState({ solRoute: { id: 'x', owner: 'network' } }, '', `/app/network/devices/${other}`);
        p.window.fire({ type: 'popstate', state: p.window.history.state });
        await settle();
        assert.ok(detail(p, '.device-detail-header').dataset.deviceCid === `sha256:${other}`, 'the other device is drawn');
        ENDINGS[ending](j.changes[0], () => { j.commits += 1; j.devices = j.devices.filter((row) => row.cid !== cid); });
        await pass(p, 1000);
        assert.ok(p.window.location.pathname === `/app/network/devices/${other}`, `${ending}: the owner stays where they went`);
        assert.ok(detail(p, '.device-detail-header').dataset.deviceCid === `sha256:${other}`);
        assert.ok(p.shown.length === 0 && !(detail(p, '.client-forget-status')?.textContent), `${ending}: nothing is said on the other device`);
        const told = p.notices.map((notice) => notice.title);
        if (ending === 'never') assert.ok(told.length === 1 && told[0].includes(name) && told[0].includes(unsettled(p)), `it says which device (${told})`);
        else assert.ok(told.length === 0, `nothing to tell (${told})`);
        if (ending !== 'never') continue;
        j.devices = j.devices.filter((row) => row.cid !== cid);
        await pass(p, 30000);
        assert.ok(p.dismissed.length === 1 && p.dismissed[0] === told[0], `and takes it back once a list shows it (${p.dismissed})`);
      }
    }
  });

  await test('a removal nobody could confirm is settled by the next list without the device', async () => {
    const { p, j } = await pressed(CHANGES.forget, 'never');
    j.devices = j.devices.filter((row) => row.cid !== NEVER.cid);
    p.clock.advance(30000);
    await settle();
    assert.ok(CHANGES.forget.done(p, j), 'shown as made');
    // Paired again since: a new press is a new removal, and asks nothing.
    j.devices.push(Object.assign({}, NEVER));
    p.window.history.pushState({ solRoute: { id: 'x', owner: 'network' } }, '', CHANGES.forget.address);
    p.window.fire({ type: 'popstate', state: p.window.history.state });
    p.clock.advance(30000);
    await settle();
    j.ending = 'ok';
    CHANGES.forget.act(p);
    await settle();
    assert.ok(!p.q('.convey-question') && j.changes.length === 2 && j.commits === 1, `sent (${j.changes.length})`);
  });

  // A device can also leave the list by going on under a new id, with its access.
  await test('a device that goes on under a new id is never shown as removed', async () => {
    const suze = Object.assign({}, DELIVERED, { device_label: 'suze' });
    const next = Object.assign({}, suze, { cid: 'sha256:onward', cid_short: 'onward' });
    const renamed = Object.assign({}, next, { device_label: 'other', display_label: 'other' });
    for (const [how, before, after] of [
      ['it joined since the press', [suze, NEVER], [renamed, NEVER]],
      ['both were listed at the press', [suze, next, NEVER], [next, NEVER]],
    ]) {
      const { p, j } = await pressed({ ...CHANGES.unpair, start: { devices: before } }, 'held');
      j.devices = after;
      ENDINGS.never(j.changes[0]);
      await pass(p, 1000);
      assert.ok(CHANGES.unpair.says(p) === unsettled(p) && p.window.location.pathname !== '/app/network/', `${how}: it can't tell (says "${CHANGES.unpair.says(p)}")`);
      const row = p.byId('clientsList').querySelector('.client-card[data-cid="sha256:onward"]');
      assert.ok(Boolean(row), `${how}: and the list shows what the journal lists now`);
    }
    const { p, j } = await pressed({ ...CHANGES['unpair the device just paired'], start: { used: true, devices: [suze, NEVER] } }, 'held');
    j.devices = [next, NEVER];
    ENDINGS.never(j.changes[0]);
    await pass(p, 1000);
    assert.ok(!CHANGES['unpair the device just paired'].done(p) && CHANGES['unpair the device just paired'].says(p) === unsettled(p), 'nor in the pairing dialog');
  });

  await test('a press while a removal is out sends nothing, also after the page has been redrawn', async () => {
    for (const act of [CHANGES.unpair, CHANGES.forget]) {
      const { p, j } = await pressed(act, 'held');
      const again = () => p.press(detail(p, act === CHANGES.unpair ? '[data-network-action="unpair"]' : '[data-forget-action="confirm"]'));
      again();
      j.devices = j.devices.map((row) => Object.assign({}, row, { last_seen_at: '2026-11-14T10:00:00Z', state: 'connected' }));
      p.clock.advance(30000);
      await settle();
      again();
      await settle();
      assert.ok(j.changes.length === 1 && !p.q('.convey-question'), `sent once (${j.changes.length})`);
      ENDINGS.ok(j.changes[0], () => { j.devices = []; });
      await settle();
      assert.ok(p.window.location.pathname === '/app/network/', 'and its end is drawn');
    }
  });

  await test('a read with no answer leaves the devices, one device\'s page and the status as they were', async () => {
    for (const address of ['/app/network/', '/app/network/devices/delivered']) {
      const { p } = await keepingPage(address);
      const before = [p.byId('clientsList').innerHTML, p.byId('device-detail-body').innerHTML, p.byId('link-home-address').textContent, p.byId('link-status-sentence')?.textContent];
      p.statuses.push([(call) => call.method === 'GET', 503]);
      const answered = p.calls.length;
      await pass(p, 40000);
      assert.ok(p.calls.length > answered, 'the polls did ask');
      const after = [p.byId('clientsList').innerHTML, p.byId('device-detail-body').innerHTML, p.byId('link-home-address').textContent, p.byId('link-status-sentence')?.textContent];
      assert.deepStrictEqual(after, before, address);
      assert.ok(!p.q('#link-dashboard-content .surface-state--error'), 'no error takes their place');
    }
  });

  await test('an older status that answers last draws nothing', async () => {
    const { p, j } = await keepingPage('/app/network/');
    p.holds.push((call) => call.url === '/app/network/api/status');
    p.clock.advance(15000);
    await settle();
    const older = lastCall(p, 'GET', '/app/network/api/status');
    p.holds.length = 0;
    CHANGES['home address'].act(p);
    await settle();
    assert.ok(CHANGES['home address'].done(p, j));
    older.answer({ posture: 'direct', reachability: 'online', device_addresses: [], vpn: null, home_address: '192.168.1.5:7657', home_candidates: [] });
    await settle();
    assert.ok(CHANGES['home address'].done(p, j), 'the saved address stays');
  });

  await test('an older list of devices that answers last brings no removed device back', async () => {
    const { p } = await keepingPage('/app/network/devices/delivered');
    p.holds.push((call) => call.url === '/app/network/api/clients');
    p.clock.advance(30000);
    await settle();
    const older = lastCall(p, 'GET', '/app/network/api/clients');
    assert.ok(Boolean(older) && !older.settled, 'a read is out');
    p.holds.length = 0;
    CHANGES.unpair.act(p);
    await settle();
    assert.ok(CHANGES.unpair.done(p), 'the device is gone');
    older.answer({ clients: [DELIVERED, NEVER] });
    await settle();
    assert.ok(cards(p).length === 1, `and stays gone (${cards(p).length} listed)`);
  });

  await test('what the page reads once is read again when it had no answer', async () => {
    const j = keeping();
    const p = makePage(env, '/app/network/', { answers: j.answers });
    const once = ['/app/network/api/local-network', '/app/network/api/identity'];
    p.holds.push((call) => once.includes(call.url));
    p.loadScript();
    p.place();
    await p.mount();
    once.forEach((url) => p.reads(url).forEach((call) => call.fail(new TypeError('Failed to fetch'))));
    p.holds.length = 0;
    p.statuses.push([(call) => once.includes(call.url), 503]);
    await pass(p, 10000);
    p.statuses.length = 0;
    const before = once.map((url) => p.reads(url).length);
    await pass(p, 15000);
    once.forEach((url, i) => assert.ok(p.reads(url).length === before[i] + 1, `${url} is read again`));
    assert.ok(p.byId('link-local-network').hidden === false, 'and drawn');
    await pass(p, 15000);
    once.forEach((url, i) => assert.ok(p.reads(url).length === before[i] + 1, `${url} is not read once more`));
  });

  await test('a setup the journal is running is followed past a read with no answer, and rests with the page', async () => {
    const { p, j } = await pressed(CHANGES['private network on, by the older way'], 'ok');
    assert.deepStrictEqual(p.opened, ['https://services.example/consent']);
    p.statuses.push([(call) => call.url === '/app/network/api/private-link', 500]);
    await pass(p, 3000);
    assert.ok(headline(p) === copy.PRIVATE_LINK_SETTING_UP, `still setting up (says "${headline(p)}")`);
    p.statuses.length = 0;
    p.setLink(true);
    const asked = p.calls.length;
    await pass(p, 5000);
    assert.ok(p.calls.length === asked, `nothing is asked while the link is lost (${p.calls.length - asked})`);
    j.link = { state: 'enabled', operation: { phase: 'enabled' } };
    p.setLink(false);
    await pass(p, 2000);
    assert.ok(headline(p) === copy.PRIVATE_LINK_SETUP_SUCCESS, `and its end is shown (says "${headline(p)}")`);
  });

  await test('a private network change nobody could confirm is shown as made once a poll sees it', async () => {
    for (const [name, next] of [
      ['private network on', { state: 'enabled', reach_condition: 'ready', actions: { disable: true } }],
      ['private network off', { state: 'not_enabled', reach_condition: 'off', actions: { enable: true } }],
      ['private network called off', { state: 'not_enabled', reach_condition: 'off', actions: { enable: true } }],
    ]) {
      const { p, j } = await pressed(CHANGES[name], 'never');
      await pass(p, 15000);
      // A start that still waits is drawn as that, with its own way to call it off.
      const stays = name === 'private network called off' ? said(p, 'journal.window.network.free.pending.headline') : unsettled(p);
      assert.ok(headline(p) === stays, `${name}: nothing is shown as made meanwhile (says "${headline(p)}")`);
      j.link = next;
      await pass(p, 15000);
      assert.ok(CHANGES[name].done(p, j), `${name}: shown as made (says "${headline(p)}")`);
    }
  });

  await test('an answer about the local network that carries its state is drawn, and is not a success', async () => {
    const { p, j } = await keepingPage('/app/network/');
    j.ending = (call, commit) => {
      commit();
      j.agents = true;
      call.answer({ ...j.local(), reason_code: 'agents_on_network', detail: 'agents keep it open' }, 409);
    };
    CHANGES['local network off'].act(p);
    await settle();
    assert.ok(j.changes.length === 1 && p.byId('link-local-network-error').textContent === 'agents keep it open');
    assert.ok(p.byId('link-local-network-state').textContent === copy.LOCAL_NETWORK_OPEN, 'still open');
  });

  await test('closed to the network only once it no longer listens there, and a later read says so', async () => {
    const off = CHANGES['local network off'];
    const { p, j } = await pressed({ ...off, start: { closing: true } }, 'commit-no-answer');
    await pass(p, 1000);
    assert.ok(off.says(p) === unsettled(p), `the choice is saved, and it still listens there (says "${off.says(p)}")`);
    await pass(p, 31000);
    assert.ok(p.byId('link-local-network-state').textContent === copy.LOCAL_NETWORK_OPEN, 'nor do the next reads');
    j.closing = false;
    await pass(p, 16000);
    assert.ok(off.done(p, j) && p.byId('link-local-network-state').textContent === copy.LOCAL_NETWORK_THIS_PC, `closed (says "${off.says(p)}")`);
    assert.ok(!p.window.sessionStorage.getItem('solstone.openWrites'), 'nothing is left open');
    const asked = p.reads('/app/network/api/local-network').length;
    await pass(p, 30000);
    assert.ok(p.reads('/app/network/api/local-network').length === asked, 'and nothing asks on');
  });

  await test('a setup whose wait ran out while the computer slept is looked at before anything is said', async () => {
    for (const end of ['enabled', 'waiting']) {
      const { p, j } = await pressed(CHANGES['private network on, by the older way'], 'ok');
      p.setLink(true);
      p.clock.advance(5000000);
      await settle();
      assert.ok(headline(p) === copy.PRIVATE_LINK_SETTING_UP, `nothing is known yet (says "${headline(p)}")`);
      j.link = { state: end === 'enabled' ? 'enabled' : 'not_enabled', operation: { phase: end } };
      p.setLink(false);
      await pass(p, 3000);
      const says = end === 'enabled' ? copy.PRIVATE_LINK_SETUP_SUCCESS : copy.PRIVATE_LINK_SETUP_FAILED;
      assert.ok(headline(p) === says, `${end}: says "${headline(p)}"`);
    }
  });

  // ---- pairing codes

  const openCode = async (start) => {
    const at = await keepingPage('/app/network/', start);
    at.dialog = (id) => at.p.byId(`link-pairing-${id}`);
    at.open = async () => { at.p.press(at.p.q('[data-pairing-action="open"]')); await settle(); };
    at.reason = () => at.dialog('unavailable').querySelector('p').textContent;
    return at;
  };

  await test('a code whose reply is lost is never followed by a second one by itself', async () => {
    for (const ending of AFTER_COMMIT.concat('never')) {
      const { p, j, dialog, open, reason } = await openCode({ ending });
      await open();
      await pass(p, 70000);
      assert.ok(j.changes.length === 1, `${ending}: asked once (${j.changes.length})`);
      assert.ok(!dialog('unavailable').hidden && reason() === unsettled(p), `${ending}: it can't tell (says "${reason()}")`);
      j.ending = 'ok';
      p.press(dialog('unavailable').querySelector('[data-pairing-action="regenerate"]'));
      await settle();
      assert.ok(j.changes.length === 1, `${ending}: the owner is asked first`);
      answerQuestion(p, null);
      await settle();
      assert.ok(j.changes.length === 1 && reason() === unsettled(p), `${ending}: a no makes none`);
      p.press(dialog('unavailable').querySelector('[data-pairing-action="regenerate"]'));
      await settle();
      answerQuestion(p);
      await settle();
      assert.ok(j.changes.length === 2 && !dialog('material').hidden, `${ending}: a yes makes one more`);
    }
  });

  // A browser can send one press twice, and each makes a code. They stand side by side in the journal.
  await test('the page asks about the code it shows, not about any other', async () => {
    const code = await openCode();
    await code.open();
    code.p.setLink(true);
    await pass(code.p, 1000);
    code.p.setLink(false);
    await pass(code.p, 5000);
    const asked = code.p.reads('/app/network/api/pair/nonce-status').map((call) => new URL(call.url, ORIGIN).searchParams.get('nonce'));
    assert.ok(asked.length === 1 && asked[0] === material().nonce && code.dialog('link-value').textContent === material().pair_link, `asked about its own (${asked})`);
  });

  await test('a code whose reply only took too long is shown when it comes', async () => {
    const { p, j, dialog, open, reason } = await openCode({ ending: 'held' });
    await open();
    await pass(p, 62000);
    assert.ok(reason() === unsettled(p), `says "${reason()}"`);
    j.changes[0].answer(material());
    await settle();
    assert.ok(!dialog('material').hidden && dialog('link-value').textContent === material().pair_link, 'the code is shown');
    assert.ok(j.changes.length === 1);
  });

  // The reply came after all, once the owner had left.
  await test('a code made earlier is shown with the time it has left, and not at all when that is over', async () => {
    for (const away of [60000, 126000]) {
      const { p, j, dialog, open } = await openCode({ ending: 'held' });
      await open();
      await pass(p, 62000);
      p.leave();
      j.changes[0].answer(material());
      await settle();
      await pass(p, away);
      j.ending = 'ok';
      await p.arrive('/app/network/');
      await open();
      assert.ok(j.changes.length === 1, `nothing new is made (${j.changes.length})`);
      const over = away > 125000;
      assert.ok(dialog('expired').hidden !== over && dialog('material').hidden === over, `${away}: ${over ? 'over' : 'shown'}`);
      assert.ok(dialog('link-value').textContent === (over ? '' : material().pair_link));
      if (!over) {
        assert.ok(dialog('network-line').textContent.includes('1:05'), dialog('network-line').textContent);
        await pass(p, 66000);
        assert.ok(!dialog('expired').hidden, 'and it ends when it ends');
      }
      p.press(dialog('expired').querySelector('[data-pairing-action="regenerate"]'));
      await settle();
      assert.ok(j.changes.length === 2 && !dialog('material').hidden, 'the next press makes a new one');
    }
  });

  // ---- a lock over the page

  // As dashboard-lock.js and moves.js do it. The page stays, behind the cover.
  const lock = async (p) => {
    p.window.solDashboardLock = { covered: true };
    for (const type of ['sol-dashboard-locked', 'sol-dashboard-lock-engaged', 'sol-dashboard-pin-needed']) p.window.fire({ type });
    p.window.SolWrites.lock();
    await settle();
  };
  const unlock = async (p) => {
    p.window.solDashboardLock = { covered: false };
    p.window.fire({ type: 'sol-dashboard-unlocked' });
    await settle();
    await pass(p, 1);
  };
  const READS = ['status', 'private-link', 'local-network', 'clients', '../../../api/push/paired-alerts'].map((url) => new URL(url, `${ORIGIN}/app/network/api/`).pathname);
  // How often each part of the page is read while `act` runs.
  const readsIn = async (p, act) => {
    const before = READS.map((url) => p.reads(url).length);
    await act();
    return READS.map((url, i) => p.reads(url).length - before[i]).join();
  };
  const ONCE = { '/app/network/': '1,1,1,1,0', '/app/network/devices/delivered': '1,1,1,1,1' };

  await test('a lock and an unlock read what the page shows once, and it works on', async () => {
    for (const address of Object.keys(ONCE)) {
      const { p, j } = await keepingPage(address, CHANGES['private network off'].start);
      const quiet = stuck(p);
      const asked = p.calls.length;
      await lock(p);
      j.home = '10.0.0.4:7657';
      j.devices[0] = { ...j.devices[0], display_label: 'renamed', owner_label: 'renamed', description_revision: 2 };
      j.link = { state: 'not_enabled', reach_condition: 'off', actions: { enable: true } };
      await pass(p, 40000);
      assert.ok(p.calls.length === asked, `${address}: nothing is asked behind the lock (${p.calls.length - asked})`);
      const reads = await readsIn(p, () => unlock(p));
      assert.ok(reads === ONCE[address], `${address}: each is read once (${reads})`);
      assert.ok(p.byId('link-home-address').textContent === '10.0.0.4:7657', 'the address');
      assert.ok(cards(p)[0].textContent.includes('renamed'), 'the devices');
      assert.ok(p.byId('link-mode-hosted-active').hidden, 'the private network');
      assert.ok(stuck(p) === quiet, 'nothing is held');
      const next = CHANGES[address === '/app/network/' ? 'home address' : 'rename'];
      next.act(p);
      await settle();
      assert.ok(j.changes.length === 1 && next.done(p, j), 'and the next change is made');
    }
  });

  await test('local network access changed behind a lock is shown after it', async () => {
    const { p, j } = await keepingPage('/app/network/');
    await lock(p);
    j.open = false;
    const reads = await readsIn(p, () => unlock(p));
    assert.ok(p.byId('link-local-network-state').textContent === copy.LOCAL_NETWORK_THIS_PC);
    // The status sentence goes with it, so that is read once more.
    assert.ok(reads === '2,1,1,1,0', `read once (${reads})`);
  });

  // Only what the change itself is about is counted where it starts another read.
  const ownRead = (name) => (name === 'rename' || name.includes('unpair') || name === 'forget' ? 3
    : name.startsWith('local') ? 2 : name.startsWith('private') ? 1 : 0);

  for (const [name, change] of Object.entries(CHANGES)) {
    await test(`${name}: a lock while it is out, already made: nothing is told behind it, then one read shows it`, async () => {
      for (const answered of [false, true]) {
        let body;
        const { p, j, busy } = await pressed(change, (_call, commit) => { body = commit(); });
        const says = change.says(p);
        await lock(p);
        if (answered) j.changes[0].answer(body);
        await pass(p, 5000);
        assert.ok(!change.done(p, j) || name.startsWith('local'), 'not shown as made behind the lock');
        assert.ok(change.says(p) === says && p.notices.length === 0 && p.shown.length === 0, 'and nothing is told there');
        const reads = (await readsIn(p, () => unlock(p))).split(',');
        assert.ok(change.follows || reads[ownRead(name)] === '1', `read once (${reads})`);
        assert.ok(reads[0] === '1' || name.startsWith('local'), `and so is the status (${reads})`);
        assert.ok(change.done(p, j), `shown as made (says "${change.says(p)}")`);
        assert.ok(change.says(p) !== unsettled(p), 'with no doubt left');
        assert.ok(j.changes.length === 1 && j.commits === 1 && busy() <= 0, 'sent once, and nothing stays busy');
      }
    });

    await test(`${name}: a lock while it is out, made only after the unlock: in doubt until the next return's read`, async () => {
      const { p, j, busy } = await pressed(change, 'held');
      const settled = [];
      const real = p.window.SolWrites.settled;
      p.window.SolWrites.settled = (ctx, subject) => { settled.push(subject); real(ctx, subject); };
      await lock(p);
      await unlock(p);
      assert.ok(!change.done(p, j) && change.says(p) === unsettled(p), `it can't tell (says "${change.says(p)}")`);
      assert.ok(busy() <= 0, 'nothing stays busy');
      if (change.typed) assert.ok(change.typed(p), 'what was typed stays');
      const held = j.changes[0];
      let body;
      j.ending = (_call, commit) => { body = commit(); };
      j.answers(held.url, { method: held.method, body: held.body }, { method: held.method });
      j.changes.length = 1;
      held.answer(body);
      await settle();
      assert.ok(change.says(p) === unsettled(p) && settled.length === 0 && p.notices.length === 0, 'its late answer tells nothing');
      await lock(p);
      const reads = (await readsIn(p, () => unlock(p))).split(',');
      assert.ok(change.follows || reads[ownRead(name)] === '1', `read once (${reads})`);
      assert.ok(change.done(p, j) && change.says(p) !== unsettled(p), `the next return's read shows it (says "${change.says(p)}")`);
      assert.ok(settled.length === 1 && j.changes.length === 1 && j.commits === 1, `settled once (${settled}), sent once`);
    });
  }

  await test('a change still out when the page comes back is answered before anything is read, and its own reads count', async () => {
    for (const [name, change] of Object.entries(CHANGES).filter(([, at]) => !at.follows)) {
      let body;
      const { p, j } = await pressed(change, (_call, commit) => { body = commit(); });
      const hide = async (hidden) => { p.doc.hidden = hidden; p.doc.dispatch(p.doc, { type: 'visibilitychange' }); await settle(); };
      await hide(true);
      const waits = await readsIn(p, async () => { await hide(false); await pass(p, 1); });
      assert.ok(waits === '0,0,0,0,0', `${name}: nothing is read yet (${waits})`);
      const reads = (await readsIn(p, async () => { j.changes[0].answer(body); await settle(); await pass(p, 1); })).split(',');
      assert.ok(change.done(p, j), `${name}: made`);
      assert.ok(reads.slice(1, 4).every((times) => times === '1' || (times === '0' && name.startsWith('local'))), `${name}: then each once (${reads})`);
    }
  });

  await test('a question that is open at a lock is still there after it, and the page is read once it is answered', async () => {
    for (const [address, start, ask] of [
      ['/app/network/devices/delivered', {}, (p) => p.press(detail(p, '[data-network-action="unpair"]'))],
      ['/app/network/', {}, (p) => p.press(p.byId('link-local-network-toggle'))],
      ['/app/network/', CHANGES['private network off'].start, (p) => p.press(p.byId('link-private-link-disable'))],
    ]) {
      const { p, j } = await keepingPage(address, start);
      ask(p);
      const text = p.q('.convey-question').textContent;
      await lock(p);
      const waits = await readsIn(p, () => unlock(p));
      assert.ok(p.q('.convey-question')?.textContent === text && waits === '0,0,0,0,0', `the question stays, and nothing is read under it (${waits})`);
      const reads = await readsIn(p, async () => { answerQuestion(p, null); await settle(); await pass(p, 1); });
      assert.ok(reads === ONCE[address], `then each is read once (${reads})`);
      assert.ok(j.changes.length === 0, 'and a no changes nothing');
    }
  });

  await test('what is typed or opened at a lock is still there after the read', async () => {
    const { p } = await keepingPage('/app/network/devices/never');
    type(p, detail(p, '[data-label-action="input"]'), 'half a na');
    p.press(detail(p, '[data-forget-action="ask"]'));
    detail(p, '.device-detail-tech').open = true;
    await lock(p);
    await unlock(p);
    assert.ok(detail(p, '[data-label-action="input"]').value === 'half a na' || detail(p, '[data-label-action="input"]').getAttribute('value') === 'half a na', 'the name');
    assert.ok(!detail(p, '.client-forget-confirm').hidden && detail(p, '.device-detail-tech').open === true, 'the question in the page, and the details');
    const list = await keepingPage('/app/network/');
    list.p.byId('link-host-address-override').open = true;
    type(list.p, list.p.byId('link-host-address-input'), '10.0');
    await lock(list.p);
    await unlock(list.p);
    assert.ok(list.p.byId('link-host-address-input').value === '10.0' && list.p.byId('link-host-address-override').open === true, 'the address');
  });

  await test('local network access opened from the pairing dialog is in doubt there until a read shows it', async () => {
    const refused = (call) => call.answer({ reason_code: 'local_network_closed', error: 'closed' }, 409);
    const { p, j, dialog, open, reason } = await openCode({ open: false, ending: refused });
    await open();
    j.ending = 'held';
    p.press(p.q('[data-pairing-action="local-network-open"]'));
    await settle();
    await lock(p);
    await unlock(p);
    assert.ok(reason() === unsettled(p) && !p.q('[data-pairing-action="local-network-open"]').hidden, `it can't tell (says "${reason()}")`);
    j.open = true;
    await lock(p);
    await unlock(p);
    const again = dialog('unavailable').querySelector('[data-pairing-action="regenerate"]');
    assert.ok(reason() === copy.PAIR_START_FAIL_BODY && !again.hidden && p.q('[data-pairing-action="local-network-open"]').hidden, `now the pairing is what's left (says "${reason()}")`);
    assert.ok(j.changes.length === 2, 'and nothing is made by itself');
    j.ending = 'ok';
    p.press(again);
    await settle();
    assert.ok(dialog('link-value').textContent === material().pair_link, 'the next press makes a code');
    // Opened from the page itself, it says nothing about a code in doubt.
    const page = await openCode({ open: false, ending: 'never' });
    page.p.press(page.p.byId('link-local-network-toggle'));
    await settle();
    await page.open();
    assert.ok(page.reason() === unsettled(page.p), 'the code is in doubt');
    page.j.open = true;
    await pass(page.p, 20000);
    assert.ok(page.p.byId('link-local-network-error').hidden && page.reason() === unsettled(page.p), `and still is (says "${page.reason()}")`);
  });

  await test('a code on the page when a lock comes is not there after it, and whether it was used is', async () => {
    for (const used of [false, true, null]) {
      const { p, j, dialog, open } = await openCode();
      await open();
      await lock(p);
      const gone = () => dialog('link-value').textContent === '' && dialog('qr').innerHTML === '';
      assert.ok(gone(), 'it leaves the page');
      j.used = used === true;
      if (used === null) p.statuses.push([(call) => call.url.startsWith('/app/network/api/pair/nonce-status'), 500]);
      await unlock(p);
      assert.ok(p.reads('/app/network/api/pair/nonce-status').length === 1, 'asked once');
      assert.ok(gone() && dialog('material').hidden);
      assert.ok(used ? !dialog('complete').hidden : p.byId('link-pairing-dialog').hidden, used ? 'paired' : 'the dialog has closed');
      if (used) continue;
      p.statuses.length = 0;
      await open();
      assert.ok(j.changes.length === 2 && dialog('link-value').textContent === material().pair_link, 'the next press makes one');
    }
  });

  await test('a code whose reply comes behind a lock, or after it, is never drawn', async () => {
    for (const late of [false, true]) {
      const { p, j, dialog, open, reason } = await openCode({ ending: 'held' });
      await open();
      await lock(p);
      if (!late) { j.changes[0].answer(material()); await settle(); }
      await unlock(p);
      if (late) j.changes[0].answer(material());
      await pass(p, 1000);
      assert.ok(dialog('link-value').textContent === '' && dialog('qr').innerHTML === '' && dialog('material').hidden, 'no code');
      assert.ok(!dialog('unavailable').hidden && reason() === unsettled(p), `it can't tell (says "${reason()}")`);
      j.ending = 'ok';
      p.press(dialog('unavailable').querySelector('[data-pairing-action="regenerate"]'));
      await settle();
      assert.ok(j.changes.length === 1 && p.q('.convey-question'), 'the next press asks first');
      answerQuestion(p);
      await settle();
      assert.ok(j.changes.length === 2 && dialog('link-value').textContent === material().pair_link, 'and makes a new one');
    }
  });

  await test('an invitation whose reply comes behind a lock, or after it, is closed again', async () => {
    for (const late of [false, true]) {
      const { p, j, dialog, open } = await openCode({ keyed: true });
      await open();
      let body;
      j.ending = (call, commit) => { if (JSON.parse(call.body).invitation === 'open') body = commit(); else call.answer(commit()); };
      p.press(p.q('[data-pairing-action="updated"]'));
      await settle();
      assert.ok(j.invitations.size === 1, 'one is open');
      await lock(p);
      if (!late) { j.changes.at(-1).answer(body); await settle(); }
      await unlock(p);
      if (late) j.changes.at(-1).answer(body);
      await pass(p, 1000);
      assert.ok(j.invitations.size === 0, 'and is closed, since nobody saw it');
      assert.ok(dialog('link-value').textContent === '' && p.notices.length === 0);
    }
  });

  await test('a check with no answer keeps the code, which the page has the only copy of', async () => {
    const { p, dialog, open } = await openCode();
    await open();
    for (const status of [500, 503]) {
      p.statuses.push([(call) => call.url.startsWith('/app/network/api/pair/nonce-status'), status]);
      p.press(dialog('check'));
      await pass(p, 6000);
      assert.ok(!dialog('material').hidden && dialog('link-value').textContent === material().pair_link, `${status}: the code stays`);
      p.statuses.length = 0;
    }
  });

  await test('a code that ran out while the computer slept ends on the return, and one that was used says so', async () => {
    for (const used of [false, true]) {
      const { p, j, dialog, open } = await openCode();
      await open();
      p.setLink(true);
      j.used = used;
      await pass(p, 126000);
      p.setLink(false);
      await pass(p, 5000);
      assert.ok(dialog('material').hidden && dialog('link-value').textContent === '', 'no code past its time');
      assert.ok(dialog('complete').hidden === !used && dialog('expired').hidden === used, used ? 'paired' : 'expired');
    }
  });

  await test('a device that paired while the page could not hear it is shown on the return', async () => {
    const { p, j, dialog, open } = await openCode();
    await open();
    p.setLink(true);
    j.used = true;
    await pass(p, 3000);
    p.setLink(false);
    await pass(p, 5000);
    assert.ok(!dialog('complete').hidden, 'paired');
    assert.ok(p.reads('/app/network/api/pair/nonce-status').length === 1, 'asked once');
  });

  await test('an updated app\'s link that ran out is asked about once more, and one used in time says so', async () => {
    const icon = (name) => ({ name, rot: 0, svg: '<path d="M0 0"/>', color: { name: 'red', hex: '#aa0000' } });
    const mark = { icon1: icon('kite'), icon2: icon('anchor'), words: ['one', 'two'] };
    for (const how of ['out of reach', 'a check out', 'on the page']) {
      for (const used of [false, true]) {
        const said = `${how}, ${used ? 'used' : 'unused'}`;
        const { p, j, dialog, open } = await openCode({ keyed: true });
        j.ending = (call, commit) => { const body = commit(); call.answer(body.window ? { ...body, mark } : body); };
        await open();
        p.press(p.q('[data-pairing-action="updated"]'));
        await settle();
        assert.ok(!dialog('material').hidden && dialog('link-value').textContent !== '', `${said}: shown`);
        const checks = () => p.writes().filter((call) => call.body && JSON.parse(call.body).invitation === 'check');
        if (how === 'out of reach') {
          p.setLink(true);
          j.usedKeyed = used;
          const before = checks().length;
          await pass(p, 126000);
          assert.ok(!dialog('expired').hidden && dialog('link-value').textContent === '', `${said}: its time is over`);
          assert.ok(checks().length === before, `${said}: nothing is asked while nobody can answer`);
          p.setLink(false);
          await pass(p, 5000);
        } else if (how === 'a check out') {
          await pass(p, 100000);
          p.holds.push((call) => call.body && JSON.parse(call.body).invitation === 'check');
          await pass(p, 27000);
          p.holds.length = 0;
          j.usedKeyed = used;
          // It was asked before the device paired.
          const waiting = checks().filter((call) => !call.settled);
          assert.ok(waiting.length === 1, `${said}: one is out (${waiting.length})`);
          waiting[0].answer({ present: true, pending: false, used: false });
          await settle();
        } else {
          await pass(p, 100000);
          j.usedKeyed = used;
          await pass(p, 27000);
        }
        assert.ok(dialog('complete').hidden === !used && dialog('expired').hidden === used, `${said}: ${used ? 'paired' : 'expired'}`);
        const asked = checks().length;
        p.setLink(true);
        await pass(p, 1000);
        p.setLink(false);
        await pass(p, 5000);
        assert.ok(checks().length === asked, `${said}: and not asked again`);
        const sent = j.changes.length;
        p.press(p.q('[data-pairing-action="close"]'));
        await settle();
        assert.ok(p.byId('link-pairing-dialog').hidden && j.changes.length === sent, `${said}: closed, with nothing left to end`);
      }
    }
  });

  await test('a link that ran out while nobody could say whether it was used is asked about until the journal does', async () => {
    const icon = (name) => ({ name, rot: 0, svg: '<path d="M0 0"/>', color: { name: 'red', hex: '#aa0000' } });
    for (const used of [true, false]) {
      const { p, j, dialog, open } = await openCode({ keyed: true });
      j.ending = (call, commit) => { const body = commit(); call.answer(body.window ? { ...body, mark: { icon1: icon('kite'), icon2: icon('anchor'), words: ['one', 'two'] } } : body); };
      await open();
      p.press(p.q('[data-pairing-action="updated"]'));
      await settle();
      const checks = () => p.writes().filter((call) => call.body && JSON.parse(call.body).invitation === 'check').length;
      p.statuses.push([(call) => Boolean(call.body) && JSON.parse(call.body).invitation === 'check', 500]);
      await pass(p, 140000);
      assert.ok(!dialog('expired').hidden, `${used}: its time is over`);
      p.statuses.length = 0;
      j.usedKeyed = used;
      await pass(p, 6000);
      assert.ok(dialog('complete').hidden === !used && dialog('expired').hidden === used, `${used}: the page says what became of it`);
      const asked = checks();
      await pass(p, 20000);
      assert.ok(checks() === asked, `${used}: and asks no more`);
    }
  });

  await test('a link that ran out unheard is nothing to the next one', async () => {
    const icon = (name) => ({ name, rot: 0, svg: '<path d="M0 0"/>', color: { name: 'red', hex: '#aa0000' } });
    const { p, j, dialog, open } = await openCode({ keyed: true });
    j.ending = (call, commit) => { const body = commit(); call.answer(body.window ? { ...body, mark: { icon1: icon('kite'), icon2: icon('anchor'), words: ['one', 'two'] } } : body); };
    await open();
    p.press(p.q('[data-pairing-action="updated"]'));
    await settle();
    p.statuses.push([(call) => Boolean(call.body) && JSON.parse(call.body).invitation === 'check', 503]);
    await pass(p, 127000);
    assert.ok(!dialog('expired').hidden, 'its time is over, and nobody could say whether it was used');
    p.statuses.length = 0;
    p.press(dialog('expired').querySelector('[data-pairing-action="regenerate"]'));
    await settle();
    assert.ok(!dialog('material').hidden, 'the next one is shown');
    j.usedKeyed = true;
    await pass(p, 3000);
    assert.ok(!dialog('complete').hidden, 'and pairs a device');
    const sent = j.changes.length;
    p.press(p.q('[data-pairing-action="close"]'));
    await settle();
    assert.ok(p.byId('link-pairing-dialog').hidden && j.changes.length === sent, 'used, it needs no ending');
  });

  await test('opening the network for one pairing does nothing to another, whatever its answer', async () => {
    for (const how of ['ok', 'never', 'commit-lost-body']) {
      for (const second of ['ok', 'refused']) {
        const said = `${how}, then ${second}`;
        const closed = (call) => call.answer({ reason_code: 'local_network_closed', error: 'closed' }, 409);
        const { p, j, dialog, open, reason } = await openCode({ open: false, ending: closed });
        await open();
        j.ending = 'held';
        p.press(p.q('[data-pairing-action="local-network-open"]'));
        await settle();
        const opening = j.changes.at(-1);
        p.press(p.q('[data-pairing-action="close"]'));
        await settle();
        j.ending = second === 'ok' ? 'ok' : (call) => call.answer({ reason_code: 'pairing_key_invalid', error: 'journal says no' }, 400);
        await open();
        const shown = () => [dialog('material').hidden, dialog('unavailable').hidden, dialog('link-value').textContent, reason(), j.changes.length].join('|');
        const before = shown();
        assert.ok(dialog('material').hidden === (second !== 'ok'), `${said}: the other one is there`);
        ENDINGS[how](opening, () => { j.open = true; return j.local(); });
        await pass(p, 3000);
        assert.ok(shown() === before, `${said}: it stays as it was (${before} → ${shown()})`);
      }
    }
  });

  await test('a private network that lapsed or was suspended is called off or off only once the journal\'s own posture says so', async () => {
    const offered = (condition) => ({ state: 'not_enabled', reach_condition: condition, posture: 'spl', actions: { enable: condition === 'lapsed', disable: false, cancel: false } });
    for (const condition of ['lapsed', 'suspended']) {
      for (const ending of ['never', (call) => call.answer({ reason_code: 'service_operation_failed', error: 'journal says no' }, 500)]) {
        const { p, j, open } = await openCode({ free: true, link: offered(condition), ending: (call) => call.answer({ reason_code: 'relay_pairing_unavailable', error: 'journal says no' }, 503) });
        await open();
        j.ending = ending;
        p.press(p.q('[data-pairing-action="private-link-disable"]'));
        await settle();
        answerQuestion(p);
        await pass(p, 3000);
        const sent = j.changes.filter((call) => call.url.endsWith('/disable')).length;
        assert.ok(sent === 1 && headline(p) === unsettled(p), `${condition}: it can't tell (says "${headline(p)}")`);
        await pass(p, 40000);
        assert.ok(headline(p) === unsettled(p), `${condition}: nor later (says "${headline(p)}")`);
        j.link = { state: 'not_enabled', reach_condition: 'off', posture: 'direct', actions: { enable: true } };
        await pass(p, 40000);
        assert.ok(headline(p) === copy.PRIVATE_LINK_DISABLE_SUCCESS, `${condition}: off, once it is (says "${headline(p)}")`);
      }
    }
    // A turn-on that ends by itself, at once or later, wasn't called off.
    for (const later of [0, 40000]) {
      const { p, j } = await keepingPage('/app/network/', { free: true, ending: 'never', link: { state: 'pending', reach_condition: 'off', posture: 'spl', actions: { cancel: true } } });
      CHANGES['private network called off'].act(p);
      await pass(p, later);
      j.link = offered('lapsed');
      for (const ms of [later ? 20000 : 3000, 40000]) {
        await pass(p, ms);
        assert.ok(j.changes.length === 1 && headline(p) === unsettled(p), `called off, ${later}: it can't tell (says "${headline(p)}")`);
      }
    }
  });

  await test('a refusal\'s own picture of the network never takes the place of a newer read', async () => {
    const { p, j } = await keepingPage('/app/network/', { open: true });
    const drawn = () => `${p.byId('link-local-network-state').textContent}|${p.byId('link-local-network-toggle').textContent}`;
    const before = drawn();
    const told = { ...j.local(), error: 'x', detail: 'could not close' };
    const press = async (then) => {
      j.ending = (call) => { call.answer(told, 500); then(); };
      CHANGES['local network off'].act(p);
      await settle();
    };
    // The choice is saved while the answer is on its way.
    await press(() => { j.open = false; j.closing = true; });
    assert.ok(drawn() !== before, 'the page shows what the journal listed last');
    assert.ok(p.byId('link-local-network-error').textContent === unsettled(p), p.byId('link-local-network-error').textContent);
    // Where the read says the same, the journal's reason stands.
    const { p: q, j: k } = await keepingPage('/app/network/', { open: true });
    k.ending = (call) => call.answer(told, 500);
    CHANGES['local network off'].act(q);
    await settle();
    assert.ok(q.byId('link-local-network-error').textContent === 'could not close', q.byId('link-local-network-error').textContent);
  });


  await test('an answer from in front of the journal takes "forget" from no device', async () => {
    for (const body of [{ error: 'bad gateway' }, { reason_code: 'service_busy', error: 'journal says no' }]) {
      const { p } = await pressed(CHANGES.forget, (call) => call.answer(body, 503));
      await pass(p, 3000);
      assert.ok(CHANGES.forget.says(p) === unsettled(p), `it can't tell (says "${CHANGES.forget.says(p)}")`);
      const offered = () => [detail(p, '[data-forget-action="ask"]') !== null, detail(p, '[data-forget-fallback-unpair]')?.hidden].join();
      assert.ok(offered() === 'true,true', `"forget" is offered, and not "unpair" (${offered()})`);
      p.press(p.q('[data-device-back]'));
      await settle();
      await openDeviceDetail(p, NEVER.cid);
      assert.ok(offered() === 'true,true', `also when it is opened again (${offered()})`);
    }
  });

  await test('a device nobody could confirm was forgotten is unpaired by the next press, asked about once', async () => {
    const { p, j } = await pressed(CHANGES.forget, (call) => call.answer({ reason_code: 'migration_state_unavailable', error: 'journal says no' }, 503));
    await pass(p, 3000);
    j.ending = 'ok';
    assert.ok(detail(p, '[data-forget-fallback-unpair]').hidden === false, '"unpair" is offered as well');
    p.press(detail(p, '[data-network-action="unpair"]'));
    answerQuestion(p);
    await settle();
    assert.ok(j.changes.length === 1 && Boolean(p.q('.convey-question')), 'the earlier one may still be made, so the owner is asked');
    answerQuestion(p);
    await settle();
    assert.ok(j.changes.length === 2 && CHANGES.unpair.done(p), `unpaired (${j.changes.length} sent)`);
  });

  await test('a home address is saved or cleared, one at a time', async () => {
    for (const [first, second] of [['link-host-address-apply', 'link-host-address-clear'], ['link-host-address-clear', 'link-host-address-apply']]) {
      const { p, j } = await keepingPage('/app/network/', { ending: 'held' });
      p.byId('link-host-address-override').open = true;
      type(p, p.byId('link-host-address-input'), '10.0.0.9:7657');
      p.press(p.byId(first));
      await settle();
      assert.ok([first, second].every((id) => p.byId(id).getAttribute('aria-disabled') === 'true'), `${first}: both wait`);
      p.press(p.byId(second));
      await pass(p, 40000);
      assert.ok(j.changes.length === 1 && p.byId('link-host-address-error').hidden, `${first}: the other one starts nothing`);
      j.home = first.endsWith('apply') ? '10.0.0.9:7657' : null;
      j.changes[0].answer({ ok: true, home_address: j.home });
      await settle();
      assert.ok([first, second].every((id) => !p.byId(id).hasAttribute('aria-disabled')), `${first}: both are free again`);
      j.ending = 'ok';
      p.press(p.byId(second));
      await settle();
      assert.ok(j.changes.length === 2, `${first}: and the other one goes`);
    }
  });

  await test('the network\'s own answer to an earlier press is drawn, also when the press that waits for it sent nothing', async () => {
    const { p, j } = await keepingPage('/app/network/', { open: false, ending: 'held' });
    const on = CHANGES['local network on'];
    on.act(p);
    await pass(p, 62000);
    assert.ok(on.says(p) === unsettled(p), `it can't tell (says "${on.says(p)}")`);
    on.act(p);
    await settle();
    assert.ok(j.changes.length === 1, 'the same press waits for the first');
    p.statuses.push([(call) => call.method === 'GET' && call.url === '/app/network/api/local-network', 500]);
    const closed = p.byId('link-local-network-toggle').textContent;
    j.open = true;
    j.changes[0].answer({ ...j.local(), error: 'x', detail: 'the port is taken' }, 409);
    await pass(p, 3000);
    assert.ok(p.byId('link-local-network-toggle').textContent !== closed, 'it is open, and the page says so');
    assert.ok(on.says(p) === 'the port is taken', `with the journal's reason (says "${on.says(p)}")`);
  });

  await test('a private network still starting is never called on', async () => {
    const on = CHANGES['private network on'];
    const { p, j } = await keepingPage('/app/network/', { ...on.start });
    j.ending = (call) => {
      j.link = { state: 'not_enabled', reach_condition: 'off', actions: { enable: true }, operation: { phase: 'starting' } };
      call.fail(new TypeError('Failed to fetch'));
    };
    on.act(p);
    await pass(p, 3000);
    assert.ok(headline(p) === unsettled(p), `it can't tell (says "${headline(p)}")`);
    j.link = { state: 'pending', reach_condition: 'pending', actions: { cancel: true } };
    await pass(p, 40000);
    assert.ok(headline(p) === said(p, 'journal.window.network.free.pending.headline') && p.byId('link-private-link-operation-detail').textContent !== unsettled(p), `it waits (says "${headline(p)}")`);
    assert.ok(j.changes.length === 1, 'sent once');
  });

  await test('a pairing told the network is closed is offered again once an earlier press has opened it', async () => {
    const closed = (call) => call.answer({ reason_code: 'local_network_closed', error: 'closed' }, 409);
    for (const how of ['ok', 'commit-lost-body']) {
      const { p, j, dialog, open, reason } = await openCode({ open: false, ending: closed });
      await open();
      j.ending = 'held';
      p.press(p.q('[data-pairing-action="local-network-open"]'));
      await settle();
      const opening = j.changes.at(-1);
      p.press(p.q('[data-pairing-action="close"]'));
      await settle();
      j.ending = closed;
      await open();
      const [opener, again] = ['local-network-open', 'regenerate'].map((action) => dialog('unavailable').querySelector(`[data-pairing-action="${action}"]`));
      assert.ok(!opener.hidden && again.hidden, `${how}: closed, as far as anyone knows`);
      const sent = j.changes.length;
      await pass(p, 100);
      opener.focus();
      ENDINGS[how](opening, () => { j.open = true; return j.local(); });
      await pass(p, 3000);
      assert.ok(dialog('unavailable').contains(p.doc.activeElement) && p.doc.activeElement !== opener, `${how}: focus stays in the dialog (on ${focusOn(p)})`);
      assert.ok(reason() === copy.PAIR_START_FAIL_BODY && opener.hidden && !again.hidden, `${how}: the pairing is what's left (says "${reason()}")`);
      assert.ok(j.changes.length === sent, `${how}: and nothing is made by itself`);
      j.ending = 'ok';
      p.press(again);
      await settle();
      assert.ok(dialog('link-value').textContent === material().pair_link, `${how}: the next press makes a code`);
    }
  });

  await test('a link to pair a device opens nothing once the page has been locked', async () => {
    for (const over of [false, true]) {
      const said = over ? 'over' : 'locked';
      const j = keeping();
      const p = makePage(env, '/app/network/?pair=phone', { answers: j.answers });
      p.holds.push((call) => call.url === '/app/network/api/state');
      p.loadScript();
      p.place();
      await p.mount();
      await settle();
      await lock(p);
      if (over) await unlock(p);
      p.holds.length = 0;
      p.calls.filter((call) => call.url === '/app/network/api/state' && !call.settled).forEach((call) => call.answer(j.answers(call.url, {}, call)));
      await pass(p, 1000);
      if (!over) await unlock(p);
      await pass(p, 5000);
      assert.ok(p.writes().length === 0 && p.byId('link-pairing-dialog').hidden, `${said}: no code is asked for (${p.writes().length} sent)`);
      p.press(p.q('[data-pairing-action="open"]'));
      await settle();
      assert.ok(p.byId('link-pairing-link-value').textContent === material().pair_link, `${said}: the button makes one`);
    }
  });

  await test('what was to follow a request that was out at a lock never goes', async () => {
    const icon = (name) => ({ name, rot: 0, svg: '<path d="M0 0"/>', color: { name: 'red', hex: '#aa0000' } });
    const mark = { icon1: icon('kite'), icon2: icon('anchor'), words: ['one', 'two'] };
    const marked = (call, commit) => { const body = commit(); call.answer(body.window ? { ...body, mark } : body); };
    const closed = (call) => call.answer({ reason_code: 'local_network_closed', error: 'closed' }, 409);
    const FOLLOWS = {
      'the network opened, then a code': [{ open: false, ending: closed }, ({ open }) => open(), '[data-pairing-action="local-network-open"]'],
      'a link closed, then another': [{ keyed: true, ending: marked }, async ({ p, open }) => { await open(); p.press(p.q('[data-pairing-action="updated"]')); await settle(); }, '[data-pairing-action="older"]'],
    };
    for (const [name, [start, before, press]] of Object.entries(FOLLOWS)) {
      for (const over of [false, true]) {
        const said = `${name}, ${over ? 'over' : 'locked'}`;
        const at = await openCode(start);
        const { p, j } = at;
        await before(at);
        let make;
        j.ending = (call, commit) => { make = () => call.answer(commit()); };
        p.press(p.q(press));
        await settle();
        const sent = j.changes.length;
        j.ending = 'ok';
        await lock(p);
        if (over) await unlock(p);
        make();
        await pass(p, 1000);
        if (!over) await unlock(p);
        await pass(p, 5000);
        assert.ok(j.changes.length === sent, `${said}: ${j.changes.length - sent} more sent (${j.changes.slice(sent).map((call) => `${call.url} ${call.body}`)})`);
      }
    }
  });

  await test('a control stays busy while the press that took it over is out', async () => {
    const refusing = (reason) => (call) => { if (call.url.endsWith('/pair-start')) call.answer({ reason_code: reason, error: 'journal says no' }, 503); };
    const busy = (el) => el.getAttribute('aria-disabled') === 'true';
    const { p, j, open } = await openCode({ ...CHANGES['private network on'].start, ending: refusing('relay_pairing_unavailable') });
    CHANGES['private network on'].act(p);
    await settle();
    await open();
    p.press(p.q('[data-pairing-action="private-link-disable"]'));
    await settle();
    answerQuestion(p);
    await settle();
    const setup = p.byId('link-private-link-setup');
    const out = () => j.changes.filter((call) => !call.url.endsWith('/pair-start'));
    assert.ok(out().length === 1 && busy(setup), 'turning it off waits for the turn-on');
    out()[0].answer({ ok: true, state: 'enabled', status: { state: 'enabled' } });
    await settle();
    assert.ok(busy(setup) && out().at(-1).url.endsWith('/disable'), 'and then goes');
    out().at(-1).answer({ ok: true, status: { state: 'not_enabled' } });
    await settle();
    assert.ok(!busy(setup), 'and it is free after both');

    const net = await openCode({ open: true, ending: (call) => { if (call.url.endsWith('/pair-start')) call.answer({ reason_code: 'local_network_closed', error: 'closed' }, 409); } });
    CHANGES['local network off'].act(net.p);
    await settle();
    await net.open();
    net.p.press(net.p.q('[data-pairing-action="local-network-open"]'));
    await settle();
    const toggle = net.p.byId('link-local-network-toggle');
    assert.ok(busy(toggle), 'opening it waits for the close');
    net.j.changes[0].answer({ ...net.j.local(), open: false });
    await settle();
    assert.ok(busy(toggle) && net.j.changes.at(-1).url.endsWith('/open'), 'and then goes');
    net.j.changes.at(-1).answer(net.j.local());
    await settle();
    assert.ok(!busy(toggle), 'and it is free after both');
  });

  // ---- coming back

  // Another view takes the page, `overrides` is what the journal says by now, and
  // the owner returns to the address that was kept.
  const comeBack = (p, overrides = {}) => {
    // On a back the browser is at the next page by the time the view is asked.
    p.window.history.pushState({}, '', '/app/home/');
    const { state: place, href } = p.kept();
    p.leave();
    return boot(env, href, { answers: journal(copy, overrides), place });
  };
  const nameField = (p) => detail(p, '[data-label-action="input"]');
  const nameIn = (p) => { const field = nameField(p); return field.value || field.getAttribute('value') || ''; };
  const onDevice = (p, cid) => p.q(`.client-card[data-cid="${cid}"] .sol-device-card-head`);
  const clientsNow = (...clients) => ({ 'GET /app/network/api/clients': { clients } });

  await test('the owner comes back to a device with the name they typed, twice, and nothing is sent', async () => {
    const p = await boot(env, '/app/network/devices/never');
    type(p, nameField(p), 'half a na');
    assert.strictEqual(p.kept().unfinished, true);
    let back = await comeBack(p);
    for (let trip = 1; trip <= 2; trip += 1) {
      assert.strictEqual(back.window.location.pathname, '/app/network/devices/never');
      assert.strictEqual(nameIn(back), 'half a na', `trip ${trip}`);
      assert.ok(!detail(back, '[data-label-action="cancel"]').hidden && back.writes().length === 0 && back.kept().unfinished);
      back = await comeBack(back);
    }
    back.press(detail(back, '[data-label-action="cancel"]'));
    await settle();
    assert.deepStrictEqual([nameIn(back), back.kept().unfinished, back.kept().state.names], ['', false, []]);
  });

  await test('the same name or address typed again, after its save and after the journal has gone on, is unsaved', async () => {
    const at = (p) => [p.kept().unfinished, p.window.SolWrites.standing(p.kept().out)];
    const label = (name, revision) => ({ protocol_version: 1, revision, display_label: name || 'phone', owner_label: name, reported: null, updated_at: null });
    const p = await boot(env, '/app/network/devices/never');
    const save = async (name) => {
      type(p, nameField(p), name);
      p.doc.dispatch(detail(p, '[data-label-cid]'), { type: 'submit' });
      await settle();
    };
    p.holds.push((call) => call.method === 'POST' || call.method === 'PUT' || call.method === 'PATCH');
    await save('kitchen');
    p.writes()[0].answer(label('kitchen', 1));
    await settle();
    await save('hall');
    p.writes()[1].answer(label('hall', 2));
    await settle();
    assert.deepStrictEqual(at(p), [false, null], 'both are saved');
    type(p, nameField(p), 'hall!');
    type(p, nameField(p), 'kitchen');
    assert.deepStrictEqual(at(p), [true, null], 'a name');
    // Clearing the name sends none of what is typed.
    p.press(detail(p, '[data-label-action="clear"]'));
    await settle();
    assert.deepStrictEqual([p.writes().length, ...at(p)], [3, true, null], 'clearing it');

    const own = await boot(env, '/app/network/');
    const field = own.byId('link-host-address-input');
    own.byId('link-host-address-override').open = true;
    own.holds.push((call) => call.url === '/app/network/host-address');
    type(own, field, '192.168.1.9:7657');
    own.press(own.byId('link-host-address-apply'));
    await settle();
    assert.deepStrictEqual(at(own), [true, 'going']);
    own.writes()[0].answer({ success: true });
    await settle();
    type(own, field, '192.168.1.10:7657');
    type(own, field, '192.168.1.9:7657');
    assert.strictEqual(own.window.SolWrites.standing(own.kept().out), null, 'an address');
    type(own, field, '192.168.1.11:7657');
    own.press(own.byId('link-host-address-clear'));
    await settle();
    assert.deepStrictEqual([own.writes().length, ...at(own)], [2, true, null], 'clearing the address');
  });

  await test('a name or an address says it is on its way while its save is out, and no longer once it was refused', async () => {
    const at = (p) => [p.kept().unfinished, p.window.SolWrites.standing(p.kept().out)];
    const named = await boot(env, '/app/network/devices/never');
    type(named, nameField(named), 'kitchen');
    assert.deepStrictEqual(at(named), [true, null], 'only typed');
    named.holds.push((call) => call.method === 'POST' || call.method === 'PUT' || call.method === 'PATCH');
    named.doc.dispatch(detail(named, '[data-label-cid]'), { type: 'submit' });
    await settle();
    assert.deepStrictEqual([named.writes().length, ...at(named)], [1, true, 'going']);
    named.calls.filter((call) => call.method !== 'GET').at(-1).answer({ reason_code: 'client_description_forbidden', error: 'no' }, 403);
    await settle();
    assert.deepStrictEqual(at(named), [true, null], 'refused');

    const offered = { posture: 'direct', reachability: 'online', device_addresses: [], vpn: null, home_address: '192.168.1.5:7657', home_candidates: [{ address: '192.168.1.5:7657', selected: true }, { address: '10.0.0.5:7657', selected: false }] };
    const p = await boot(env, '/app/network/', { answers: journal(copy, { 'GET /app/network/api/status': offered }) });
    p.byId('link-host-address-override').open = true;
    type(p, p.byId('link-host-address-input'), '192.168.1.9:7657');
    assert.deepStrictEqual(at(p), [true, null], 'only typed');
    p.holds.push((call) => call.url === '/app/network/host-address');
    p.press(p.byId('link-host-address-apply'));
    await settle();
    assert.deepStrictEqual([p.writes().length, ...at(p)], [1, true, 'going']);
    lastCall(p, 'POST', '/app/network/host-address').answer({ reason_code: 'invalid_config_value', error: 'no' }, 400);
    await settle();
    assert.deepStrictEqual(at(p), [true, null], 'refused');

    // One of the journal's own addresses is picked: that saves the one picked, and not
    // what was typed.
    const pick = p.byId('link-home-candidates-list').querySelectorAll('input')[1];
    pick.checked = true;
    p.doc.dispatch(pick, { type: 'change' });
    await settle();
    assert.deepStrictEqual([p.writes().length, lastCall(p, 'POST', '/app/network/host-address').settled], [2, false]);
    assert.deepStrictEqual(at(p), [true, null], 'the one picked is on its way');

    // An address nobody could vouch for turns out to be saved, with the next one on its way.
    let lost = '192.168.1.5:7657';
    const late = await boot(env, '/app/network/', { answers: journal(copy, { 'GET /app/network/api/status': () => ({ ...offered, home_address: lost }) }) });
    late.byId('link-host-address-override').open = true;
    late.holds.push((call) => call.url === '/app/network/host-address');
    type(late, late.byId('link-host-address-input'), '192.168.1.9:7657');
    late.press(late.byId('link-host-address-apply'));
    await settle();
    lastCall(late, 'POST', '/app/network/host-address').fail();
    await settle();
    await pass(late, 70000);
    assert.deepStrictEqual(at(late), [true, null], 'the first is lost');
    type(late, late.byId('link-host-address-input'), '192.168.1.10:7657');
    late.press(late.byId('link-host-address-apply'));
    await settle();
    if (late.q('.convey-question')) { late.press(late.q('.convey-question [data-question-accept]')); await settle(); }
    assert.deepStrictEqual(at(late), [true, 'going'], 'the next is on its way');
    lost = '192.168.1.9:7657';
    // With no answer to the second, the journal is asked what it has.
    const reads = () => late.calls.filter((call) => call.method === 'GET' && call.url.startsWith('/app/network/api/status')).length;
    const before = reads();
    while (reads() === before && late.clock.now() < 600000) await pass(late, 1000);
    assert.ok(reads() > before, 'the journal was asked');
    assert.deepStrictEqual(at(late), [true, 'going'], 'and still is, with the first one saved');

    // Nobody can say whether the name was taken, and the address is on its way after it.
    const both = await boot(env, '/app/network/devices/never');
    type(both, nameField(both), 'kitchen');
    both.holds.push((call) => call.method !== 'GET' || call.url.startsWith('/app/network/api/clients'));
    both.doc.dispatch(detail(both, '[data-label-cid]'), { type: 'submit' });
    await settle();
    both.calls.filter((call) => call.method !== 'GET').at(-1).fail();
    await settle();
    assert.deepStrictEqual(at(both), [true, null], 'lost');
    type(both, both.byId('link-host-address-input'), '192.168.1.9:7657');
    both.press(both.byId('link-host-address-apply'));
    await settle();
    assert.strictEqual(lastCall(both, 'POST', '/app/network/host-address').settled, false);
    assert.deepStrictEqual([both.kept().out, ...at(both)].slice(1), [true, null], 'the address alone is on its way');
  });

  // What is typed and saved, and what the journal has after it.
  const label = { protocol_version: 1, revision: 1, display_label: 'kitchen', owner_label: 'kitchen', reported: null, updated_at: null };
  const CASES = {
    name: {
      at: '/app/network/devices/never',
      field: (p) => nameField(p),
      send(p, again) { if (!again) type(p, nameField(p), 'kitchen'); p.doc.dispatch(detail(p, '[data-label-cid]'), { type: 'submit' }); },
      taken: label,
      had: { 'GET /app/network/api/clients': { clients: [DELIVERED, { ...NEVER, ...label }] } },
    },
    address: {
      at: '/app/network/',
      field: (p) => p.byId('link-host-address-input'),
      send(p, again) { if (!again) type(p, p.byId('link-host-address-input'), '192.168.1.9:7657'); p.press(p.byId('link-host-address-apply')); },
      taken: { success: true },
      had: { 'GET /app/network/api/status': { posture: 'direct', reachability: 'online', device_addresses: [], vpn: null, home_address: '192.168.1.9:7657', home_candidates: [] } },
    },
  };
  const isHeld = (p, one) => Boolean(one.field(p).readOnly || one.field(p).getAttribute('readonly') !== null);
  // Typed and saved, and the owner leaves and is back while that has no answer. `reads`
  // answers for the journal from the return on, and `lost` says which never get one.
  const backWhileOut = async (one, { reads = null, lost = () => false } = {}) => {
    const usual = journal(copy);
    const has = { answers: usual, lost: () => false };
    const p = await boot(env, one.at, { answers: (...asked) => has.answers(...asked) });
    p.holds.push((call) => call.method !== 'GET');
    one.send(p);
    await settle();
    const { state, out } = p.kept();
    p.leave();
    if (reads) has.answers = journal(copy, reads);
    p.holds.push((call) => call.method === 'GET' && lost(call));
    p.window.solPlaces = { ...p.window.solPlaces, arriving: () => state, arrivingOut: () => out };
    await p.arrive(one.at);
    await settle();
    return { p, has, sent: p.calls.filter(({ method }) => method !== 'GET') };
  };

  await test('a name or an address come back to while its save is out takes others again once that is over, however the page\'s other reads go', async () => {
    for (const [what, one] of Object.entries(CASES)) {
      const never = await backWhileOut(one);
      assert.strictEqual(isHeld(never.p, one), true, what);
      for (let n = 0; n < 7; n += 1) await pass(never.p, 10000);
      assert.deepStrictEqual([isHeld(never.p, one), never.p.kept().unfinished, never.sent.length], [false, true, 1], `${what}: it never ends`);
      never.p.leave();
      for (const answer of ['taken', 'refused']) {
        // The page's other half can't be read.
        const { p, has, sent } = await backWhileOut(one, { lost: ({ url }) => url.includes(what === 'name' ? '/api/status' : '/api/clients') });
        if (answer === 'taken') has.answers = journal(copy, one.had);
        sent[0].answer(...(answer === 'taken' ? [one.taken] : [{ reason_code: 'invalid_config_value', error: 'no' }, 400]));
        await settle();
        assert.deepStrictEqual([isHeld(p, one), p.kept().unfinished], [false, answer === 'refused'], `${what}: ${answer}`);
        p.leave();
      }
    }
  });

  await test('the journal\'s own address typed again while another can still be saved is a change, and is sent as one', async () => {
    const one = CASES.address;
    // Pressed while the other is still out, it doesn't go, and stays a change.
    for (const again of [false, true]) {
      const { p } = await backWhileOut(one);
      for (let n = 0; n < 7; n += 1) await pass(p, 10000);
      const had = p.byId('link-home-address').textContent;
      assert.notStrictEqual(one.field(p).value, had);
      type(p, one.field(p), had);
      assert.strictEqual(p.kept().unfinished, true, 'the save can still land');
      await pass(p, 40000);
      assert.deepStrictEqual([one.field(p).value, p.kept().unfinished], [had, true], 'also once the status was read again');
      const changes = () => p.calls.filter(({ method, url }) => method === 'POST' && url === '/app/network/host-address');
      if (again) {
        one.send(p, true);
        for (let n = 0; n < 5; n += 1) await pass(p, 10000);
        assert.deepStrictEqual([changes().length, one.field(p).value, p.kept().unfinished], [1, had, true], 'not sent');
      }
      one.send(p, true);
      await settle();
      // It goes once the one before it can't be made after it any more.
      assert.strictEqual(changes().length, 1);
      changes()[0].answer({ reason_code: 'invalid_config_value', error: 'no' }, 400);
      await settle();
      changes().at(-1).answer({ ok: true, home_address: had });
      await settle();
      await pass(p, 6000);
      const sent = changes().map(({ body }) => JSON.parse(body).home_address);
      assert.strictEqual(sent.length, 2);
      assert.deepStrictEqual([sent.at(-1), p.kept().unfinished], [had, false], 'and then saved');
      p.leave();
    }
  });

  await test('the old name typed again, when nobody could say whether another was saved, is unsaved until it is left at that', async () => {
    const one = CASES.name;
    const { p } = await backWhileOut(one);
    for (let n = 0; n < 7; n += 1) await pass(p, 10000);
    type(p, one.field(p), '');
    assert.strictEqual(p.kept().unfinished, true, 'the save can still land');
    await pass(p, 40000);
    assert.strictEqual(p.kept().unfinished, true, 'also once the list was read again');
    // Saved while the other is still out, it doesn't go, and is unsaved.
    p.doc.dispatch(detail(p, '[data-label-cid]'), { type: 'submit' });
    for (let n = 0; n < 5; n += 1) await pass(p, 10000);
    type(p, one.field(p), 'x');
    type(p, one.field(p), '');
    assert.deepStrictEqual([p.kept().unfinished, p.calls.filter(({ method }) => method !== 'GET').length], [true, 1], 'also after it was pressed');
    p.press(detail(p, '[data-label-action="cancel"]'));
    await settle();
    assert.strictEqual(p.kept().unfinished, false);
    p.leave();
  });

  await test('a name that was cleared is nothing the owner typed, also when the answer was lost', async () => {
    const at = '/app/network/devices/never';
    const named = (name, revision) => ({ ...NEVER, owner_label: name, display_label: name || 'old phone', description_revision: revision });
    const has = { answers: journal(copy, { 'GET /app/network/api/clients': { clients: [DELIVERED, named('hall', 1)] } }) };
    const p = await boot(env, at, { answers: (...asked) => has.answers(...asked) });
    p.holds.push((call) => call.method !== 'GET');
    p.press(detail(p, '[data-label-action="clear"]'));
    await settle();
    for (let n = 0; n < 7; n += 1) await pass(p, 10000);
    assert.strictEqual(p.calls.filter(({ method }) => method !== 'GET').length, 1, 'sent');
    const { state, out } = p.kept();
    assert.deepStrictEqual(state.names, []);
    p.leave();
    has.answers = journal(copy, { 'GET /app/network/api/clients': { clients: [DELIVERED, named(null, 2)] } });
    p.window.solPlaces = { ...p.window.solPlaces, arriving: () => state, arrivingOut: () => out };
    await p.arrive(at);
    await settle();
    await pass(p, 1000);
    assert.deepStrictEqual([p.kept().state.names, p.kept().state.apart, p.kept().unfinished], [[], [], false]);
    p.leave();
  });

  await test('the journal\'s own address typed again is a change also when a clear was held back in between', async () => {
    const one = CASES.address;
    const { p } = await backWhileOut(one);
    for (let n = 0; n < 7; n += 1) await pass(p, 10000);
    const had = p.byId('link-home-address').textContent;
    p.press(p.byId('link-host-address-clear'));
    await settle();
    for (let n = 0; n < 5; n += 1) await pass(p, 10000);
    type(p, one.field(p), had);
    assert.deepStrictEqual([p.kept().unfinished, p.kept().state.address], [true, had]);
    p.leave();
  });

  await test('the old name or address, typed again and left while another can still be saved, is the owner\'s on the return', async () => {
    for (const [what, one] of Object.entries(CASES)) for (const pressed of [false, true]) {
      const why = `${what}${pressed ? ', pressed' : ''}`;
      const { p } = await backWhileOut(one);
      for (let n = 0; n < 7; n += 1) await pass(p, 10000);
      const had = what === 'address' ? p.byId('link-home-address').textContent : '';
      const field = one.field(p);
      field.value = had;
      p.doc.dispatch(field, { type: 'input' });
      assert.strictEqual(p.kept().unfinished, true, `${why}: typed`);
      if (pressed) {
        one.send(p, true);
        for (let n = 0; n < 5; n += 1) await pass(p, 10000);
      }
      const { state, out } = p.kept();
      p.leave();
      p.window.solPlaces = { ...p.window.solPlaces, arriving: () => state, arrivingOut: () => out };
      await p.arrive(one.at);
      await settle();
      await pass(p, 1000);
      assert.deepStrictEqual([one.field(p).value, p.kept().unfinished, p.calls.filter(({ method }) => method !== 'GET').length], [had, true, 1], why);
      p.leave();
    }
  });

  await test('a name or an address saved while the owner was away, and changed again since, shows what the journal has', async () => {
    const newer = {
      name: { 'GET /app/network/api/clients': { clients: [DELIVERED, { ...NEVER, owner_label: 'hall', display_label: 'hall', description_revision: 2 }] } },
      address: { 'GET /app/network/api/status': { ...CASES.address.had['GET /app/network/api/status'], home_address: '192.168.1.20:7657' } },
    };
    for (const [what, one] of Object.entries(CASES)) {
      const usual = journal(copy);
      const since = journal(copy, newer[what]);
      let reads = () => false;
      const p = await boot(env, one.at, { answers: (...asked) => (reads() ? since : usual)(...asked) });
      p.holds.push((call) => call.method !== 'GET');
      one.send(p);
      await settle();
      const { state, out } = p.kept();
      p.leave();
      p.writes()[0].answer(one.taken);
      await settle();
      assert.strictEqual(p.window.SolWrites.standing(out), 'saved', what);
      // What the page is first drawn from is still from before the save.
      const from = p.calls.length;
      const path = what === 'name' ? '/app/network/api/clients' : '/app/network/api/status';
      reads = () => p.calls.slice(from).filter(({ method, url }) => method === 'GET' && url.split('?')[0].endsWith(path)).length > 1;
      p.window.solPlaces = { ...p.window.solPlaces, arriving: () => state, arrivingOut: () => out };
      await p.arrive(one.at);
      await settle();
      await pass(p, 6000);
      assert.deepStrictEqual([one.field(p).value || one.field(p).getAttribute('value'), isHeld(p, one), p.kept().unfinished, p.writes().length], [what === 'name' ? 'hall' : '192.168.1.20:7657', false, false, 1], what);
      p.leave();
    }
  });

  await test('a name or an address come back to while its save is out is saved or not once that has ended, also when the first look fails', async () => {
    for (const [what, one] of Object.entries(CASES)) {
      for (const answer of ['taken', 'refused']) {
        let has = {};
        const usual = journal(copy);
        const p = await boot(env, one.at, { answers: (...asked) => (has.answers || usual)(...asked) });
        const held = () => Boolean(one.field(p).readOnly || one.field(p).getAttribute('readonly') !== null);
        p.holds.push((call) => call.method !== 'GET');
        one.send(p);
        await settle();
        assert.strictEqual(held(), true, `${what}: no other words from the press on`);
        const { state, out } = p.kept();
        p.leave();
        p.window.solPlaces = { ...p.window.solPlaces, arriving: () => state, arrivingOut: () => out };
        await p.arrive(one.at);
        await settle();
        const call = p.calls.filter(({ method }) => method !== 'GET');
        assert.deepStrictEqual([call.length, p.kept().unfinished, held()], [1, true, true], `${what}: nobody knows yet`);
        assert.strictEqual(p.window.SolWrites.standing(p.kept().out), 'going', `${what}: known for another trip too`);
        one.send(p, true);
        await settle();
        let lost = true;
        if (answer === 'taken') has = { answers: journal(copy, one.had) };
        p.holds.push((read) => lost && read.method === 'GET');
        call[0].answer(...(answer === 'taken' ? [one.taken] : [{ reason_code: 'invalid_config_value', error: 'no' }, 400]));
        await settle();
        lost = false;
        p.calls.filter((read) => read.method === 'GET' && !read.settled).forEach((read) => read.fail(new TypeError('Failed to fetch')));
        await settle();
        await pass(p, 6000);
        assert.deepStrictEqual([p.kept().unfinished, held()], [answer === 'refused', false], `${what}: ${answer}`);
        assert.strictEqual(p.calls.filter(({ method }) => method !== 'GET').length, 1, `${what}: sent once`);
        p.leave();
      }
    }
  });

  await test('a name typed on one device waits while the owner is at another, or at the list', async () => {
    const p = await boot(env, '/app/network/devices/never');
    type(p, nameField(p), 'half a na');
    p.press(p.byId('device-detail-back'));
    await settle();
    const list = await comeBack(p);
    assert.ok(list.byId('network-device-detail').hidden && list.kept().unfinished, 'the list is what was left');
    list.press(onDevice(list, NEVER.cid));
    await settle();
    assert.strictEqual(nameIn(list), 'half a na');
  });

  const apart = (p) => p.byId('network-typed-apart').querySelectorAll('.typed-apart');
  const typedName = async () => { const p = await boot(env, '/app/network/devices/never'); type(p, nameField(p), 'kitchen'); return p; };
  const RENAMED = clientsNow(DELIVERED, { ...NEVER, owner_label: 'hall', display_label: 'hall', description_revision: 2 });

  await test('a device renamed meanwhile keeps its new name, with the one typed shown beside it, and one that has that name by now is not unsaved', async () => {
    const typed = typedName;
    const other = await comeBack(await typed(), RENAMED);
    assert.deepStrictEqual([detail(other, '.device-detail-title').textContent, nameIn(other), other.kept().unfinished, other.writes().length], ['hall', 'hall', true, 0]);
    assert.ok(apart(other).length === 1 && apart(other)[0].textContent.includes('kitchen'));
    const same = await comeBack(await typed(), clientsNow(DELIVERED, { ...NEVER, owner_label: 'kitchen', display_label: 'kitchen', description_revision: 2 }));
    assert.deepStrictEqual([nameIn(same), same.kept().unfinished, detail(same, '[data-label-action="cancel"]').hidden], ['kitchen', false, true]);
  });

  await test('a name typed for a device that has gone, or has another name by now, stays to read until it is discarded, over two trips and on the list', async () => {
    for (const now of [clientsNow(DELIVERED), RENAMED]) {
      let back = await comeBack(await typedName(), now);
      assert.strictEqual(Boolean(detail(back, '[data-device-not-found]')), now !== RENAMED);
      for (let trip = 1; trip <= 2; trip += 1) {
        assert.ok(apart(back).length === 1 && apart(back)[0].textContent.includes('kitchen') && detail(back, '.typed-apart'), `trip ${trip}`);
        assert.ok(back.kept().unfinished && back.writes().length === 0);
        back = await comeBack(back, now);
      }
      back.press(back.byId('device-detail-back'));
      await settle();
      assert.ok(apart(back).length === 1 && !detail(back, '.typed-apart'), 'on the list as well');
      const drop = apart(back)[0].querySelector('button');
      drop.focus();
      back.press(drop);
      assert.deepStrictEqual([apart(back).length, back.kept().unfinished, back.doc.activeElement === back.doc.body], [0, false, false]);
      const last = await comeBack(back, now);
      assert.deepStrictEqual([apart(last).length, last.kept().unfinished], [0, false]);
    }
  });

  await test('a name typed for a device that goes while the page is open stays to read, and one the owner forgets takes its name along', async () => {
    let gone = false;
    const p = await boot(env, '/app/network/devices/never', { answers: journal(copy, { 'GET /app/network/api/clients': () => ({ clients: gone ? [DELIVERED] : [DELIVERED, NEVER] }) }) });
    type(p, nameField(p), 'kitchen');
    p.byId('device-detail-back').focus();
    gone = true;
    await pass(p, 31000);
    assert.ok(detail(p, '[data-device-not-found]') && apart(p)[0].textContent.includes('kitchen') && p.kept().unfinished);

    const own = await typedName();
    own.press(detail(own, '[data-forget-action="ask"]'));
    own.press(detail(own, '[data-forget-action="confirm"]'));
    await settle();
    assert.ok(own.byId('network-device-detail').hidden, 'forgotten');
    assert.deepStrictEqual([apart(own).length, own.kept().unfinished], [0, false]);
  });

  await test('the page the owner was on is what is kept, though the browser is at the next one already', async () => {
    const p = await boot(env, '/app/network/#devices');
    const leaving = () => {
      const { pathname, search, hash } = p.window.location;
      p.window.history.pushState({}, '', '/app/home/');
      const { href } = p.kept();
      p.window.history.pushState({}, '', pathname + search + hash);
      return href;
    };
    assert.strictEqual(leaving(), '/app/network/#devices');
    p.press(onDevice(p, DELIVERED.cid));
    await settle();
    const device = p.window.location.pathname;
    assert.ok(device.startsWith('/app/network/devices/') && leaving() === device, device);
    // The browser can be there for a while, with the owner asked about something here.
    p.window.history.pushState({}, '', '/app/home/#now');
    p.window.fire({ type: 'hashchange' });
    assert.strictEqual(p.kept().href, device);
    p.window.history.pushState({}, '', device);
    p.press(p.byId('device-detail-back'));
    await settle();
    assert.strictEqual(leaving(), '/app/network/');
  });

  await test('nothing is kept but what is named here', async () => {
    const p = await boot(env, '/app/network/?pair=phone');
    assert.ok(!p.byId('link-pairing-dialog').hidden);
    const shown = p.byId('link-pairing-dialog').querySelector('#link-pairing-link-value').textContent;
    assert.strictEqual(shown, material().pair_link);
    const kept = p.kept().state;
    assert.deepStrictEqual(Object.keys(kept).sort(), ['address', 'apart', 'list', 'names', 'reach', 'unused']);
    for (const secret of [shown, material().nonce]) assert.ok(!JSON.stringify(kept).includes(secret), secret);
  });

  await test('a name typed for a device the owner forgets goes with it, also when the list says so before the answer', async () => {
    let gone = false;
    const own = await boot(env, '/app/network/devices/never', { answers: journal(copy, { 'GET /app/network/api/clients': () => ({ clients: gone ? [DELIVERED] : [DELIVERED, NEVER] }) }) });
    type(own, nameField(own), 'kitchen');
    own.holds.push((call) => call.url.endsWith('/forget'));
    own.press(detail(own, '[data-forget-action="ask"]'));
    own.press(detail(own, '[data-forget-action="confirm"]'));
    await settle();
    gone = true;
    own.byId('device-detail-back').focus();
    await pass(own, 31000);
    const forget = own.writes().find((call) => call.url.endsWith('/forget'));
    if (!forget.settled) forget.fail(new TypeError('Failed to fetch'));
    await pass(own, 31000);
    assert.deepStrictEqual([apart(own).length, own.kept().unfinished], [0, false]);
  });

  await test('a home address typed and not applied is there again, also after another way in was looked at or an offered one picked', async () => {
    const p = await boot(env, '/app/network/');
    p.byId('link-host-address-override').open = true;
    type(p, p.byId('link-host-address-input'), 'journal.example:7657');
    p.press(p.byId('link-seg-hosted'));
    const back = await comeBack(p);
    assert.deepStrictEqual([back.byId('link-host-address-input').value, back.byId('link-host-address-override').open, back.byId('link-seg-hosted').getAttribute('aria-checked'), back.kept().unfinished], ['journal.example:7657', true, 'true', true]);
    const saved = await comeBack(back, { 'GET /app/network/api/status': { posture: 'direct', reachability: 'online', device_addresses: [], vpn: null, home_address: 'journal.example:7657', home_candidates: [] } });
    assert.strictEqual(saved.kept().unfinished, false);
    const none = await boot(env, '/app/network/', { answers: journal(copy, { 'GET /app/network/api/status': { posture: 'direct', reachability: 'online', device_addresses: [], vpn: null, home_address: '', home_candidates: [] } }) });
    type(none, none.byId('link-host-address-input'), 'journal');
    type(none, none.byId('link-host-address-input'), '');
    assert.deepStrictEqual([none.kept().state.address, none.kept().unfinished], [null, false], 'typed and taken out again');

    const offered = { posture: 'direct', reachability: 'online', device_addresses: [], vpn: null, home_address: '192.168.1.5:7657', home_candidates: [{ address: '192.168.1.5:7657', selected: true }, { address: '10.0.0.5:7657', selected: false }] };
    const pick = await boot(env, '/app/network/', { answers: journal(copy, { 'GET /app/network/api/status': () => offered }) });
    type(pick, pick.byId('link-host-address-input'), 'journal.example:7657');
    const radio = pick.byId('link-home-candidates-list').querySelectorAll('input')[1];
    radio.checked = true;
    offered.home_address = '10.0.0.5:7657';
    pick.doc.dispatch(radio, { type: 'change' });
    await settle();
    await pass(pick, 16000);
    assert.strictEqual(pick.byId('link-host-address-input').value, 'journal.example:7657', 'what was typed stays');
  });

  await test('the way up from a device shows the list where it was, on that device, also after a trip', async () => {
    const opened = async () => {
      const p = await boot(env, '/app/network/');
      p.q('details[data-client-details="group-never"]').open = true;
      p.window.scrollY = 640;
      p.press(onDevice(p, NEVER.cid));
      await settle();
      assert.strictEqual(p.window.scrollY, 0);
      return p;
    };
    for (const p of [await opened(), await comeBack(await opened())]) {
      p.press(p.byId('device-detail-back'));
      await settle();
      assert.strictEqual(p.window.scrollY, 640);
      assert.ok(p.doc.activeElement === onDevice(p, NEVER.cid), focusOn(p));
      assert.ok(p.q('details[data-client-details="group-never"]').open === true, 'its fold is open still');
    }
    const p = await opened();
    p.window.history.back();
    await settle();
    assert.ok(p.window.scrollY === 640 && p.doc.activeElement === onDevice(p, NEVER.cid), 'and so does Back');
  });

  await test('another device opens with its technical details folded', async () => {
    const p = await boot(env, '/app/network/devices/never');
    detail(p, '.device-detail-tech').open = true;
    p.press(p.byId('device-detail-back'));
    p.press(onDevice(p, DELIVERED.cid));
    await settle();
    assert.ok(detail(p, '.device-detail-tech').open !== true);
  });

  await test('Back closes the pairing window and ends its code, and a return opens none', async () => {
    const p = await boot(env, '/app/network/?pair=phone');
    let back = null;
    let released = 0;
    const kept = JSON.stringify(p.kept());
    assert.ok(!p.byId('link-pairing-dialog').hidden && !kept.includes('go.example') && !kept.includes('nonce') && !kept.includes('pair='), 'the code and what opened it are not kept');
    p.doc.dispatch(p.byId('link-pairing-dialog'), { type: 'keydown', key: 'Escape' });
    await settle();
    p.window.solRouter.holdBack = (fn) => { back = fn; return () => { released += 1; }; };
    p.press(p.q('[data-pairing-action="open"]'));
    await settle();
    assert.ok(back !== null && !p.byId('link-pairing-dialog').hidden);
    back();
    await settle();
    assert.ok(p.byId('link-pairing-dialog').hidden && p.window.SolViews.current() !== null, 'the window goes, the view stays');
    p.press(p.q('[data-pairing-action="open"]'));
    await settle();
    p.doc.dispatch(p.byId('link-pairing-dialog'), { type: 'keydown', key: 'Escape' });
    await settle();
    assert.strictEqual(released, 1, 'closed another way, it gives its step back');
    const again = await comeBack(p);
    assert.ok(again.byId('link-pairing-dialog').hidden && again.writes().length === 0);
  });

  await test('a question whether to forget a device is not asked again by a return', async () => {
    const p = await boot(env, '/app/network/devices/never');
    p.press(detail(p, '[data-forget-action="ask"]'));
    const back = await comeBack(p);
    assert.ok(detail(back, '.client-forget-confirm').hidden && back.writes().length === 0);
  });

  await test('the services-portal English notice renders only in locales whose catalog carries it', async () => {
    const { shown, omitted } = portalEnglishNoticeLocales();
    for (const [lang, expected] of [[shown[0], true], [omitted[0], false], ['en', false]]) {
      const p = await boot(env, '/app/network/', { lang });
      const notices = p.doc.querySelectorAll('[data-portal-english-notice]');
      if (expected) {
        assert.ok(notices.length > 0, `${lang} renders the portal notice`);
        assert.strictEqual(notices[0].textContent, p.window.JournalI18n.portalEnglishNotice(), `${lang} notice matches JournalI18n`);
      } else {
        assert.strictEqual(notices.length, 0, `${lang} omits the portal notice`);
      }
    }
  });

  return cases;
};
