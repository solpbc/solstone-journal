// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Agents on the view contract, under plain Node: the real fragment's mount
// through the shell's real requests, reads, changes, view contract and router,
// in a stand-in page with events, focus, a history and a clock the cases move by hand.
// agents_workspace_dom.js runs these after its own cases. Every compare is of
// plain values, ids or tag names: never an element.

const assert = require('assert');
const { answerQuestion } = require('./question_controls.js');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');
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
  const re = /:nth-child\((\d+)\)|(:checked)|([a-zA-Z][a-zA-Z0-9-]*)|#([\w-]+)|\.([\w-]+)|\[([\w-]+)(?:=["']?([^\]"']*)["']?)?\]/g;
  let m;
  let any = false;
  while ((m = re.exec(part))) {
    any = true;
    if (m[1]) {
      if (!el.parentNode || el.parentNode.children.indexOf(el) + 1 !== Number(m[1])) return false;
      continue;
    }
    if (m[2]) {
      if (!el.checked) return false;
      continue;
    }
    m.splice(1, 2);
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
    // A field's value follows its `value` attribute until something sets it, as a browser's does,
    // with a caret that a new value puts at the end.
    this._value = null;
    this._caret = null;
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
  get value() { return this._value ?? this.getAttribute('value') ?? ''; }
  set value(v) { this._value = String(v ?? ''); this._caret = null; }
  get defaultValue() { return this.getAttribute('value') ?? ''; }
    get defaultChecked() { return this.hasAttribute('checked'); }
  get selectionStart() { return this._caret ? this._caret[0] : this.value.length; }
  get selectionEnd() { return this._caret ? this._caret[1] : this.value.length; }
  get selectionDirection() { return this._caret ? this._caret[2] : 'none'; }
  setSelectionRange(start, end, direction = 'none') { this._caret = [start, end, direction]; }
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
  setAttribute(k, v) { this.attrs.set(k, String(v)); if (k === 'style') this._style = null; if (k === 'checked') this.checked = true; if (k === 'disabled') this.disabled = true; }
  getAttribute(k) { return this.attrs.has(k) ? this.attrs.get(k) : null; }
  hasAttribute(k) { return this.attrs.has(k); }
  removeAttribute(k) { this.attrs.delete(k); if (k === 'checked') this.checked = false; if (k === 'disabled') this.disabled = false; }
  toggleAttribute(k, on) { if (on) this.setAttribute(k, ''); else this.removeAttribute(k); }
  get textContent() { return this.childNodes.map((n) => n.textContent).join(''); }
  set textContent(v) { this.replaceChildren(); if (String(v ?? '')) this.append(String(v)); }
  get innerText() { return this.textContent; }
  set innerHTML(html) { this.replaceChildren(); parseInto(this.ownerDocument, this, String(html ?? '')); }
  get innerHTML() {
    return this.childNodes.map(node => node.nodeType === 1
      ? node.outerHTML : node.textContent.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;')).join('');
  }
  get outerHTML() {
    const name = this.tagName.toLowerCase();
    const attrs = [...this.attrs].map(([key, value]) => ` ${key}="${value.replaceAll('&', '&amp;').replaceAll('"', '&quot;')}"`).join('');
    return `<${name}${attrs}>${this.innerHTML}</${name}>`;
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
  // the tree they came from, past a collection case's `gc()` rounds.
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
  // `:last-of-type` is modelled as the last match, which is how the view uses it.
  querySelector(selector) {
    if (selector.includes(':last-of-type')) { const all = this.querySelectorAll(selector.replace(/:last-of-type/g, '')); return all[all.length - 1] || null; }
    return this.querySelectorAll(selector)[0] || null;
  }
  insertAdjacentHTML(position, html) {
    const holder = new Element(this.ownerDocument, 'div');
    parseInto(this.ownerDocument, holder, html);
    const kids = [...holder.childNodes];
    if (position === 'beforeend') kids.forEach((k) => this.append(k));
    else if (position === 'afterbegin') { const kept = this.childNodes.splice(0); kids.forEach((k) => this.append(k)); kept.forEach((k) => this.childNodes.push(k)); }
    else throw new Error(`insertAdjacentHTML ${position} isn't modelled`);
  }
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
    // As in a browser, only a focusable element takes focus: a control, a link, or one with a tabindex.
    const focusable = ['BUTTON', 'INPUT', 'SELECT', 'TEXTAREA', 'SUMMARY'].includes(this.tagName) || (this.tagName === 'A' && this.hasAttribute('href')) || this.hasAttribute('tabindex');
    if (!focusable) return;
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
  doc.title = 'agents - journal';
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
      // A browser holds no node it has taken out of the page.
      if (!focused.isConnected) { focused = doc.body; return doc.body; }
      if (!focused.checkVisibility() || focused.disabled) return doc.body;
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

// ---- the journal the page reads

const SOURCE = 'a'.repeat(64);
const MEMORY = { day: '20261101', stream: `agent-memory-${SOURCE}`, segment: '120000_1', content: 'the owner prefers short answers', created_at: '2026-11-01T12:00:00Z' };
const MEMORY_HASH = `#memories/${SOURCE}/20261101/120000_1`;
function connection(kind, id, name, door, extra = {}) {
  return { kind, id, key: `${kind}:${id}`, name, door, created_at: '2026-11-01T12:00:00Z', permission: null, requests_this_week: 2, last_request_at: null, activity_complete: true, ...extra };
}
const CLAUDE = connection('oauth', 'g1', 'Claude', 'local', { memory_source: SOURCE });
const PAUSED = connection('oauth', 'g2', 'Codex', 'local', { paused: { by: 'owner', since: '2026-11-02T12:00:00Z' }, paused_attempts: { count: 2, last_at: '2026-11-03T12:00:00Z' } });
const KEY = connection('bearer', 'k1', 'Script', null);
const ENTRY = {
  timestamp: '2026-11-03T09:42:00Z', name: 'Claude', memory_source: SOURCE, tool: 'search', outcome: 'served',
  request: { arguments: { query: 'standup' } },
  result: { targets: ['entity:alex', '20261103/default/094200_1/audio.jsonl', 'week:20261102', 'facet:work', `20261101/agent-memory-${SOURCE}/120000_1/note.txt`] },
};

const permissionKinds = [
  ['transcripts', 'transcripts', true, null, 'everyday'],
  ['audio_media', 'include audio', false, 'transcripts', 'everyday'],
  ['entities', 'entities', true, null, 'everyday'],
  ['profile_pics', 'profile pics', true, 'entities', 'everyday'],
  ['facets', 'summaries', true, null, 'everyday'],
  ['screen_text', 'screen text', false, null, 'sensitive'],
  ['screenshots', 'include screenshots', false, 'screen_text', 'sensitive'],
  ['body', 'body', false, null, 'sensitive'],
  ['womens_health', 'cycle and pregnancy', false, 'body', 'sensitive'],
  ['notes', 'notes', true, null, 'everyday'],
  ['documents', 'documents', true, null, 'everyday'],
  ['calendar', 'calendar', true, null, 'everyday'],
  ['places', 'places', false, null, 'sensitive'],
  ['photos', 'photos', false, null, 'sensitive'],
  ['home', 'home', false, null, 'sensitive'],
  ['social', 'social media', false, null, 'sensitive'],
].map(([word, label, checked_by_default, option_of = null, group = 'sensitive']) => ({
  word, label, checked_by_default, description: `description of ${label}`, option_of, group,
}));

function agentsState(overrides = {}) {
  return {
    enabled: false, status: 'off', local_agent_helpers: true, owner_state: null, certificate: { current: false },
    local_door: { enabled: true, listening: true, address: 'http://127.0.0.1:7659/mcp' },
    connections: [CLAUDE, PAUSED, KEY], facets: [], permission_kinds: permissionKinds, pairing: null, ...overrides,
  };
}

// Answers by address and method. `undefined` leaves the request out.
function journal(overrides = {}) {
  return (url, opts) => {
    const u = new URL(url, ORIGIN);
    const method = String(opts?.method || 'GET').toUpperCase();
    const key = `${method} ${u.pathname}`;
    if (key in overrides) return typeof overrides[key] === 'function' ? overrides[key](u, opts) : overrides[key];
    switch (key) {
      case 'GET /app/agents/api/state': return agentsState();
      case 'GET /app/agents/api/memories': return { agents: [{ source: SOURCE, count: 1, label: 'Claude', latest_at: '2026-11-01T12:00:00Z' }], complete: true };
      case `GET /app/agents/api/memories/${SOURCE}`: return { memories: [MEMORY], next: null, complete: true };
      case 'GET /app/agents/api/activity': return { entries: [ENTRY], counts: { served: 1 }, examination_complete: true };
      case 'GET /app/agents/api/pairing': return { now: '2026-11-14T12:00:00Z', today: '20261114', pairing: { generation: 1, locked: false, door: 'local' }, connections: [] };
      case 'GET /app/agents/api/enable': return { operation: null };
      case 'POST /app/agents/api/pairing': return { code: 'LABONLY1', expires_at: '2026-11-14T12:10:00Z', now: '2026-11-14T12:00:00Z', generation: 1, door: 'local' };
      case 'POST /app/agents/api/enable': return { operation: { phase: 'waiting', portal_url: 'https://services.example/consent' } };
      case 'POST /app/settings/api/trash/recover': return { done: ['trash-1'], failed: [] };
      default: break;
    }
    if (method === 'DELETE' && u.pathname.startsWith('/app/transcripts/api/segment/')) return { trash: { id: 'trash-1', erase_at: '2026-11-21T12:00:00Z' } };
    return {};
  };
}

// ---- one page with agents in it

function makePage(env, address = '/app/agents/', { answers, place = null } = {}) {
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
  // The page's own time moves only with that clock.
  const startedAt = Date.now();
  const calls = [];
  const errors = [];
  const notices = [];
  const opened = [];
  const moves = [];
  const linkHears = new Set();
  let linkLost = false;
  const visible = new Set();
  let reconciles = 0;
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
    back() { this.go(-1); },
    go(steps) {
      if (!steps || !entries[index + steps]) return;
      const from = new URL(entries[index].url);
      index += steps;
      location.set(entries[index].url);
      window.solEntry.how = 'traverse';
      window.fire({ type: 'popstate', state: entries[index].state });
      const to = new URL(entries[index].url);
      if (from.pathname + from.search === to.pathname + to.search && from.hash !== to.hash) window.fire({ type: 'hashchange' });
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
  window.JournalFormat = { day: (key) => `day ${key}`, eraseArgs: (key) => [['when', 'date'], ['erase_day', `day ${key}`]] };
  window.AppServices = {
    escapeHtml: (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;'),
    // As the shell's own: it rests with the page, and runs once on the return.
    visibleInterval(fn, ms) {
      const id = clock.setInterval(() => { if (!window.solContinuity.resting()) fn(); }, ms);
      const stopReturn = window.solContinuity.onReturn(() => fn());
      visible.add(id);
      return () => { clock.clearInterval(id); stopReturn(); visible.delete(id); };
    },
    notifications: {
      show(notice) { notices.push(notice); return notices.length; },
      dismiss(id) { notices[id - 1].gone = true; },
    },
  };
  window.logError = (error, context) => { errors.push({ error, context }); };
  window.solstoneOutside = { openDelayed: (url) => opened.push(url) };
  window.ConveyModalLayer = { reconcile() { reconciles += 1; } };
  window.appEvents = {
    buildChanged: () => false,
    onConnectionState: () => () => {},
    linkLost: () => linkLost,
    onLink(fn) { linkHears.add(fn); return () => linkHears.delete(fn); },
    verify: async () => !linkLost,
    listen: () => () => {},
  };
  window.__SOL_ENTRY_TABLE__ = { views: { agents: { contract: true, fragment: '/app/agents/workspace', scripts: [], styles: [] } } };
  window.solShellData = { apps: [{ name: 'agents', label: 'agents', workspace_url: '/app/agents/workspace' }] };

  const serve = answers || journal();
  const ask = (url, opts = {}) => new Promise((resolve, reject) => {
    const u = new URL(url, current.href);
    const call = {
      url: u.pathname + u.search,
      method: String(opts?.method || 'GET').toUpperCase(),
      body: opts?.body,
      window: page,
      aborted: false, settled: false,
      answer(body, status = 200) {
        if (call.settled) return;
        call.settled = true;
        resolve(new Response(status === 204 ? null : JSON.stringify(body), { status }));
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

  parseInto(doc, doc.body, '<nav id="app-rail"><a href="/app/home/">home</a><a href="/app/agents/">agents</a></nav><main id="main-content" tabindex="-1"></main><div id="view-announcer"></div>');
  const main = doc.getElementById('main-content');

  const page = {
    env, window, doc, main, clock, calls, errors, notices, opened, loads, moves,
    // The link goes, or comes back, as the live stream finds out.
    setLink(lost) { linkLost = lost; [...linkHears].forEach((fn) => fn(lost)); },
    holds: [],
    statuses: [],
    hold(call) { return page.holds.some((test) => test(call)); },
    status(call) { const hit = page.statuses.find(([test]) => test(call)); return hit ? hit[1] : 200; },
    windowKeys: () => Object.keys(window).sort(),
    byId: (id) => doc.getElementById(id),
    q: (s) => doc.querySelector(s),
    qa: (s) => doc.querySelectorAll(s),
    reads: (prefix) => calls.filter((c) => c.method === 'GET' && c.url.startsWith(prefix)),
    writes: () => calls.filter((c) => c.method !== 'GET'),
    visibleIntervals: () => visible.size,
    reconciles: () => reconciles,
    entries,
    entry: () => entries[index],
    place() {
      main.replaceChildren();
      parseInto(doc, main, env.markup);
    },
    loadScript() {
      vm.runInContext(env.script, context, { filename: 'agents-workspace.js' });
    },
    async mount() {
      page.ready = [];
      page.view = await window.SolViews.mount('agents', { reportReady: (s) => page.ready.push(s) });
      await settle();
      return page.view;
    },
    // Another view takes the page, as the router's move and place() do.
    leave(next = '/app/home/') {
      window.history.pushState({ solRoute: { id: 'r' + entries.length, owner: 'router' } }, '', next);
      window.SolViews.dispose();
      main.replaceChildren();
      parseInto(doc, main, '<section id="home"><h1>home</h1><p id="home-text">home as it was</p></section>');
    },
    // Back onto agents in the same document, as a move to it does.
    async arrive(addressAgain = '/app/agents/') {
      window.history.pushState({ solRoute: { id: 'a' + entries.length, owner: 'router' } }, '', addressAgain);
      page.place();
      return page.mount();
    },
    press(node) {
      assert.ok(node, 'the control to press is drawn');
      return node.click();
    },
    find(selector, text) {
      return page.qa(selector).find((node) => node.textContent.trim() === text) || null;
    },
  };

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
    prompt: () => { throw new Error("browser prompt is forbidden"); },
    navigator: { clipboard: { writeText: async () => {} } },
  });
  context.self = window;
  const shell = path.join(env.manifestDir, 'assets/static');
  context.window.JournalClock ??= { today: () => '20260101' };
  for (const name of ['api.js', 'store.js', 'continuity.js', 'views.js', 'writes.js']) {
    if (name === 'views.js') loadMoves(context);
    vm.runInContext(fs.readFileSync(path.join(shell, name), 'utf8'), context, { filename: name });
  }
  vm.runInContext(fs.readFileSync(path.join(shell, 'router.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(shell, 'question.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(shell, 'focus.js'), 'utf8'), context);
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
  page.blocks = () => window.SolViews.current().ctx.kept.blocks();
  // The page's router is on, as it is once a contract view has mounted: it owns the history's ids.
  window.solRouter.start('agents');
  // Opening another page is the router's; the cases only ask where to.
  window.solRouter = { ...window.solRouter, navigate: (url) => { moves.push(url); return true; } };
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

function focusOn(p) {
  const active = p.doc.activeElement;
  return active ? (active.id ? `${active.tagName}#${active.id}` : active.tagName) : 'none';
}

const GONE = ['reload', 'render', 'state', 'view', 'api', 'openMemoryFromAddress', 'recoverMemory', 'deleteMemory', 'pollWatch', 'pollEnable',
  'agentsHooks', 'recoverClick', 'trashReceipt', 'TRASH_COPY', 'reportAgentsReady', 'closeDialog', 'mountAgents'];

// Run from agents_workspace_dom.js: answers with the number of cases.
module.exports = async function agentsContractCases(manifestDir) {
  const workspace = fs.readFileSync(path.join(manifestDir, 'assets/agents/workspace.html'), 'utf8');
  const scriptStart = workspace.indexOf("<script>\n(() => {\n  'use strict';");
  assert.ok(scriptStart > 0, 'the fragment has its one inline script');
  const scriptEnd = workspace.indexOf('</script>', scriptStart);
  const script = workspace.slice(scriptStart + '<script>'.length, scriptEnd);
  const markup = workspace.slice(0, scriptStart).replace(/<style>[\s\S]*?<\/style>/g, '');
  const env = { manifestDir, script, markup };

  await test('the fragment is a contract view with its two first reads, and no handler in it names a global', async () => {
    assert.ok(workspace.includes('<!-- view-contract -->'));
    assert.ok(workspace.includes('<!-- first-read: /app/agents/ -> /app/agents/api/state /app/agents/api/memories -->'));
    assert.ok(!/\son[a-z]+="/.test(workspace), 'no inline handler attribute in the markup or what it draws');
    assert.ok((workspace.match(/<script>/g) || []).length === 1, 'one inline script');
    assert.ok(!/history\.replaceState|history\.pushState/.test(script), 'the address is written only through the view contract');
  });

  await test('the script only registers: nothing reads, draws, listens or starts a timer at load', async () => {
    const p = makePage(env);
    p.place();
    const keys = p.windowKeys();
    const listeners = [p.window.listenerCount(), p.doc.listenerCount()];
    const timers = p.clock.live();
    p.loadScript();
    assert.ok(p.calls.length === 0, 'no read at load');
    assert.deepStrictEqual(p.windowKeys(), keys, 'nothing is added to the window');
    assert.deepStrictEqual([p.window.listenerCount(), p.doc.listenerCount()], listeners, 'no listener at load');
    assert.ok(p.window.SolViews.registered('agents') === true);
    assert.ok(p.clock.live() === timers, 'no timer at load');
    assert.ok(p.q('h1') === null, 'nothing drawn');
  });

  await test('a mount asks for the state and the memory summary together, once each, draws and reports ready once', async () => {
    const p = makePage(env);
    p.loadScript();
    p.place();
    p.holds.push((call) => call.method === 'GET');
    const mounting = p.mount();
    await settle();
    assert.ok(p.reads('/app/agents/api/state').length === 1 && p.reads('/app/agents/api/memories').length === 1, 'both first reads are out before either answers');
    p.holds.length = 0;
    p.calls.slice().forEach((call) => { if (!call.settled) call.answer(journal()(call.url, { method: call.method })); });
    await mounting;
    await settle();
    assert.ok(p.q('h1')?.textContent === 'agents', 'the page is drawn');
    assert.ok(p.qa('.ag-row').length === 3, 'each agent has its row');
    assert.ok(p.reads('/app/agents/api/state').length === 1 && p.reads('/app/agents/api/memories').length === 1, 'each is asked once');
    assert.deepStrictEqual(p.ready, ['content']);
    assert.ok(p.visibleIntervals() === 1, 'the 20 s poll pauses while the page is hidden');
    assert.ok(p.errors.length === 0, 'no error logged');
  });

  await test('the 20 s poll and "check again" ask of their own each time', async () => {
    const answers = journal({ 'GET /app/agents/api/state': agentsState({ local_door: { enabled: true, listening: false, reason: 'not_running', address: 'http://127.0.0.1:7659/mcp' } }) });
    const p = await boot(env, '/app/agents/', { answers });
    const before = p.reads('/app/agents/api/state').length;
    p.clock.advance(20000);
    await settle();
    p.clock.advance(20000);
    await settle();
    assert.ok(p.reads('/app/agents/api/state').length === before + 2, `the poll re-read the state twice (${p.reads('/app/agents/api/state').length - before})`);
    // One press at a time: a press while its read is out is ignored (busy).
    p.press(p.find('button', 'check again'));
    await settle();
    p.press(p.find('button', 'check again'));
    await settle();
    assert.ok(p.reads('/app/agents/api/state').length === before + 4, 'each "check again" asks of its own');
  });

  await test('solstone.me turning on polls every 2 s, stops once on, skips fast poll while rate-limited, and leaves clean', async () => {
    let current = agentsState({
      enabled: true,
      status: 'turning_on',
      owner_state: { status: 'turning_on', address: 'k7q2m9xa.solstone.me', address_leg: 'done', certificate_leg: 'in_progress', relay_leg: 'waiting' },
    });
    const answers = journal({ 'GET /app/agents/api/state': () => current });
    const p = await boot(env, '/app/agents/', { answers });
    const before = p.reads('/app/agents/api/state').length;
    p.clock.advance(2000);
    await settle();
    assert.strictEqual(p.reads('/app/agents/api/state').length, before + 1, 'polls after 2 s while turning on');
    current = agentsState({
      enabled: true,
      status: 'on',
      address: 'k7q2m9xa.solstone.me',
      owner_state: { status: 'on', address: 'k7q2m9xa.solstone.me', address_leg: 'done', certificate_leg: 'done', relay_leg: 'done' },
    });
    p.clock.advance(2000);
    await settle();
    assert.strictEqual(p.reads('/app/agents/api/state').length, before + 2, 'polls again and sees on');
    p.clock.advance(10000);
    await settle();
    assert.strictEqual(p.reads('/app/agents/api/state').length, before + 2, 'fast poll stops once solstone.me is on');

    // Rate-limited turning_on does not fast-poll every 2 s.
    const limitedAnswers = journal({
      'GET /app/agents/api/state': agentsState({
        enabled: true,
        status: 'turning_on',
        owner_state: { status: 'turning_on', address: 'k7q2m9xa.solstone.me', address_leg: 'done', certificate_leg: 'not_this_week', relay_leg: 'waiting' },
      }),
    });
    const p2 = await boot(env, '/app/agents/', { answers: limitedAnswers });
    const limitedBefore = p2.reads('/app/agents/api/state').length;
    p2.clock.advance(6000);
    await settle();
    assert.strictEqual(p2.reads('/app/agents/api/state').length, limitedBefore, 'rate-limited turning_on waits for the 20 s poll');

    // Leaving while turning_on clears the fast poll timer and asks no more.
    const turningAnswers = journal({
      'GET /app/agents/api/state': agentsState({
        enabled: true,
        status: 'turning_on',
        owner_state: { status: 'turning_on', address: 'k7q2m9xa.solstone.me', address_leg: 'done', certificate_leg: 'in_progress', relay_leg: 'waiting' },
      }),
    });
    const p3 = makePage(env, '/app/agents/', { answers: turningAnswers });
    p3.loadScript();
    p3.place();
    const baseTimers = p3.clock.live();
    await p3.mount();
    assert.ok(p3.clock.live() > baseTimers, 'fast poll timer is live while turning on');
    const askedBeforeLeave = p3.reads('/app/agents/api/state').length;
    p3.leave();
    await settle();
    assert.strictEqual(p3.clock.live(), baseTimers, 'leaving while turning on clears every timer');
    p3.clock.advance(6000);
    await settle();
    assert.strictEqual(p3.reads('/app/agents/api/state').length, askedBeforeLeave, 'no poll after leaving');
  });

  await test('dispose leaves no listener, timer, poll, read or global, even with a dialog and both polls running, and agents mounts again', async () => {
    // A solstone.me sign-up waiting for the owner's approval: the enable poll runs.
    const answers = journal({ 'GET /app/agents/api/enable': { operation: { phase: 'waiting', portal_url: 'https://services.example/consent' } } });
    const p = makePage(env, '/app/agents/', { answers });
    p.loadScript();
    p.place();
    const keys = p.windowKeys();
    // The page's first change sets up what counts cut-off changes, once for the
    // life of the page: that is no view's to take down.
    await p.window.apiJson('/api/none', { method: 'POST' }).catch(() => {});
    const counts = [p.window.listenerCount(), p.doc.listenerCount()];
    const timers = p.clock.live();
    await p.mount();
    const enableReads = p.reads('/app/agents/api/enable').length;
    p.clock.advance(1500);
    await settle();
    assert.ok(p.reads('/app/agents/api/enable').length > enableReads, 'the enable poll runs');
    // The connect dialog: pick an agent, mint a code, and follow the watch.
    p.press(p.q('[data-action="connect"]'));
    await settle();
    p.press(p.q('[data-agent="claude-code"]'));
    await settle();
    p.press(p.q('[data-action="new-code"]'));
    await settle();
    assert.ok(p.q('.copy-code')?.textContent === 'LABO NLY1', 'the spaced code is shown');
    p.holds.push((call) => call.method === 'GET' && call.url.startsWith('/app/agents/api/pairing'));
    p.clock.advance(2000);
    await settle();
    const out = p.calls.filter((c) => !c.settled);
    assert.ok(out.length >= 1, 'a watch read is out');
    assert.ok(p.clock.live() > timers, 'timers run while agents is here');
    p.leave();
    await settle();
    assert.ok(out.every((c) => c.aborted), 'the reads out are aborted');
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global is left');
    assert.deepStrictEqual([p.window.listenerCount(), p.doc.listenerCount()], counts, 'no listener is left');
    assert.ok(p.clock.live() === timers, `no timer is left (${p.clock.live() - timers})`);
    assert.ok(p.visibleIntervals() === 0, 'the poll stopped');
    assert.ok(p.q('.modal') === null, 'no dialog is left');
    const asked = p.calls.length;
    p.clock.advance(60000);
    await settle();
    assert.ok(p.calls.length === asked, 'nothing is asked after the view went');
    assert.ok(p.byId('home-text')?.textContent === 'home as it was', 'the next view is untouched');
    p.holds.length = 0;
    await p.arrive();
    assert.ok(p.q('h1')?.textContent === 'agents', 'agents mounts again');
    assert.deepStrictEqual(p.ready, ['content']);
    assert.ok(p.q('.modal') === null, 'a second mount starts clean');
    for (const name of GONE) assert.ok(!(name in p.window), `${name} is not on the window`);
  });

  await test('leaving while the connect watch waits for its next look stops it', async () => {
    const p = await boot(env);
    const timers = p.clock.live();
    p.press(p.q('[data-action="connect"]'));
    await settle();
    p.press(p.q('[data-agent="claude-code"]'));
    await settle();
    p.press(p.q('[data-action="new-code"]'));
    await settle();
    p.clock.advance(2000);
    await settle();
    const looks = p.reads('/app/agents/api/pairing').length;
    assert.ok(looks >= 2, 'the watch looked again');
    assert.ok(p.calls.every((c) => c.settled), 'nothing is out: the watch waits on its clock');
    assert.ok(p.clock.live() > timers, 'its next look is scheduled');
    p.leave();
    assert.ok(p.clock.live() === timers - 1, `only the view's poll and its next look went (${p.clock.live() - timers})`);
    p.clock.advance(10000);
    await settle();
    assert.ok(p.reads('/app/agents/api/pairing').length === looks, 'it looks no more');
  });

  await test('a mount that throws part-way takes back what it added', async () => {
    const p = makePage(env);
    p.loadScript();
    p.place();
    const counts = [p.window.listenerCount(), p.doc.listenerCount()];
    const timers = p.clock.live();
    p.window.AppServices.visibleInterval = () => { throw new Error('no poll'); };
    let threw = false;
    try { await p.mount(); } catch (_) { threw = true; }
    assert.ok(threw, 'the mount threw');
    await settle();
    assert.deepStrictEqual([p.window.listenerCount(), p.doc.listenerCount()], counts, 'its listeners are gone');
    assert.ok(p.clock.live() === timers, 'no timer is left');
    assert.ok(p.calls.filter((c) => c.method === 'GET').every((c) => c.aborted || c.settled), 'its reads ended');
    assert.ok(p.window.SolViews.current() === null, 'nothing is mounted');
  });

  await test('view:ready once: a failed state read, then its "try again"', async () => {
    const p = makePage(env);
    p.loadScript();
    p.place();
    p.statuses.push([(call) => call.url === '/app/agents/api/state', 500]);
    await p.mount();
    assert.deepStrictEqual(p.ready, ['error']);
    assert.ok(p.find('button', 'try again'), 'the error page offers to try again');
    p.statuses.length = 0;
    p.press(p.find('button', 'try again'));
    await settle();
    assert.ok(p.q('h1')?.textContent === 'agents', 'the page draws');
    assert.deepStrictEqual(p.ready, ['error', 'content'], 'and it says it has come');
  });

  await test('reads out when the view goes are aborted, and late answers draw nothing', async () => {
    const p = makePage(env);
    p.loadScript();
    p.place();
    p.holds.push((call) => call.method === 'GET');
    const mounting = p.mount();
    await settle();
    const out = p.calls.slice();
    p.leave();
    await mounting;
    await settle();
    assert.ok(out.length === 2 && out.every((c) => c.aborted), 'state and memories are aborted');
    out.forEach((c) => c.answer(journal()(c.url, { method: c.method })));
    await settle();
    assert.ok(p.byId('home-text')?.textContent === 'home as it was', 'nothing is drawn');
    assert.deepStrictEqual(p.ready, [], 'no readiness');
    assert.ok(p.errors.length === 0 && p.notices.length === 0, 'nothing is logged or noticed');
  });

  await test('writes in flight when the owner leaves finish, and their answers draw, read, open and say nothing', async () => {
    for (const [label, press, match] of [
      ['a door', (p) => p.press(p.q('[data-action="own-off"]')) && p.press(p.q('[data-action="door-off"]')), (c) => c.url === '/app/agents/api/local-door'],
      ['a permission', (p) => p.press(p.q('[data-connection="oauth:g1"]')) && settleThen(p, () => p.press(p.q('[data-save-permission]'))), (c) => c.url.endsWith('/permission')],
      ['solstone.me', (p) => p.press(p.q('[data-lane="me"]')) && settleThen(p, () => p.press(p.q('[data-action="turn-on"]'))), (c) => c.url === '/app/agents/api/enable' && c.method === 'POST'],
      ['a code', (p) => p.press(p.q('[data-action="connect"]')) && settleThen(p, () => p.press(p.q('[data-agent="claude-code"]'))) && settleThen(p, () => p.press(p.q('[data-action="new-code"]'))), (c) => c.url === '/app/agents/api/pairing' && c.method === 'POST'],
    ]) {
      const p = await boot(env);
      p.holds.push((call) => call.method !== 'GET' && match(call));
      await press(p);
      await settle();
      const write = p.calls.find((c) => c.method !== 'GET' && match(c));
      assert.ok(write && !write.settled, `${label}: the write is out`);
      p.leave();
      await settle();
      assert.ok(!write.aborted, `${label}: the write is not cut`);
      const asked = p.calls.length;
      write.answer({ changed: true, operation: { phase: 'waiting', portal_url: 'https://services.example/consent' }, code: 'LABONLY2', expires_at: '2026-11-14T12:10:00Z', generation: 2, door: 'local' });
      await settle();
      p.clock.advance(30000);
      await settle();
      assert.ok(p.calls.length === asked, `${label}: nothing is asked after its answer`);
      assert.ok(p.opened.length === 0, `${label}: no consent window opens`);
      assert.ok(p.notices.length === 0 && p.errors.length === 0, `${label}: nothing is said`);
      assert.ok(p.byId('home-text')?.textContent === 'home as it was' && p.q('.modal') === null, `${label}: nothing is drawn`);
    }
  });

  await test('a write nobody can speak for after the owner left says so, and one that answers draws nothing into the gone markup', async () => {
    const byo = { hostname: 'journal.example.com', enabled: false, account_uri: 'https://acme.example/acct/1', caa_record: '0 issue "x"', dns_verdict: 'unchecked', socket_listening: false, certificate_active: false, socket_path: '/tmp/x.sock', next_action: 'publish_caa' };
    const answers = journal({ 'GET /app/agents/api/state': agentsState({ byo }), 'GET /app/agents/api/byo/relay/commands': { setup: 'lab', remove: 'lab' } });
    const p = await boot(env, '/app/agents/', { answers });
    p.press(p.q('[data-lane="byo"]'));
    await settle();
    p.holds.push((call) => call.method === 'POST');
    p.press(p.q('[data-action="byo-dns-check"]'));
    await settle();
    const check = p.calls.find((c) => c.method === 'POST' && c.url === '/app/agents/api/byo/dns-check');
    assert.ok(check && !check.settled, 'the check is out');
    const gone = p.byId('agents-view');
    const drawn = gone.textContent;
    p.leave();
    check.answer({ verdict: 'admitted', addresses: ['203.0.113.10'], diagnostics: [] });
    await settle();
    assert.ok(gone.textContent === drawn, 'the gone markup is not drawn again');
    // A door write refused after the owner left.
    const q = await boot(env);
    q.holds.push((call) => call.url === '/app/agents/api/local-door');
    q.press(q.q('[data-action="own-off"]'));
    q.press(q.q('[data-action="door-off"]'));
    await settle();
    const door = q.calls.find((c) => c.url === '/app/agents/api/local-door');
    q.leave();
    door.answer({ detail: 'refused' }, 409);
    await settle();
    assert.ok(q.notices.length === 1 && q.notices[0].title === q.window.SolWrites.unsettledText('unconfirmed'), 'a door that may or may not be off is told of, once');
  });

  await test('the receipt and its recover hold nothing of the gone view', async () => {
    if (typeof global.gc !== 'function') throw new Error('run with --expose-gc');
    const p = await boot(env);
    p.press(p.q('[data-connection="oauth:g1"]'));
    await settle();
    p.press(p.q('[data-memory-delete]'));
    p.press(p.q('[data-memory-confirm]'));
    await settle();
    assert.ok(p.notices.length === 1, 'the receipt is up');
    const notices = p.notices;
    const gone = new WeakRef(p.byId('agents-view'));
    p.leave();
    p.view = null;
    await settle();
    // deref() keeps its target for the rest of the job, so each collection runs in a job of its own.
    let collected = false;
    for (let i = 0; i < 6 && !collected; i += 1) {
      await flush();
      global.gc();
      await flush();
      collected = gone.deref() === undefined;
    }
    // The page keeps the receipt; the view's markup must not be reachable through it.
    const kept = notices[0];
    assert.ok(kept.buttons.length === 2, 'the receipt keeps its buttons');
    assert.ok(collected, 'the gone view\'s markup was collected while its receipt is still up');
  });

  await test('a delete answered after the owner left still says so, and its recover works from the next view without the mount', async () => {
    const p = await boot(env);
    p.press(p.q('[data-connection="oauth:g1"]'));
    await settle();
    p.press(p.q('[data-memory-delete]'));
    p.holds.push((call) => call.method === 'DELETE');
    p.press(p.q('[data-memory-confirm]'));
    await settle();
    const del = p.calls.find((c) => c.method === 'DELETE');
    assert.ok(del && !del.settled, 'the delete is out');
    p.leave();
    await settle();
    del.answer({ trash: { id: 'trash-1', erase_at: '2026-11-21T12:00:00Z' } });
    await settle();
    assert.ok(p.notices.length === 1 && p.notices[0].title === 'moved to the trash', 'the receipt says it moved');
    const recover = p.notices[0].buttons.find((b) => b.label === 'recover');
    assert.ok(recover, 'with its recover');
    const asked = p.calls.length;
    await recover.onClick();
    await settle();
    const after = p.calls.slice(asked);
    assert.ok(after.length === 1 && after[0].method === 'POST' && after[0].url === '/app/settings/api/trash/recover', `recover asks the journal itself, and reads nothing (${after.map((c) => c.method + ' ' + c.url).join(', ')})`);
    assert.ok(p.notices.length === 2 && p.notices[1].title === 'memory recovered', 'its own card says it came back');
    assert.ok(p.byId('home-text')?.textContent === 'home as it was', 'the view on the page is untouched');
    assert.ok(p.errors.length === 0, 'no error');
  });

  await test('recover pressed while agents is on the page reads the memories again there', async () => {
    const p = await boot(env);
    p.press(p.q('[data-connection="oauth:g1"]'));
    await settle();
    p.press(p.q('[data-memory-delete]'));
    p.press(p.q('[data-memory-confirm]'));
    await settle();
    const recover = p.notices[0].buttons.find((b) => b.label === 'recover');
    const asked = p.calls.length;
    await recover.onClick();
    await settle();
    const urls = p.calls.slice(asked).map((c) => c.method + ' ' + c.url);
    assert.ok(urls.includes('POST /app/settings/api/trash/recover') && urls.includes(`GET /app/agents/api/memories/${SOURCE}`) && urls.includes('GET /app/agents/api/memories'), `reads the memories again (${urls.join(', ')})`);
    assert.ok(p.notices[p.notices.length - 1].title === 'memory recovered');
  });

  await test('a pending rename or disconnect goes with its view and never writes from its old buttons', async () => {
    for (const [connection, selector] of [['bearer:k1', '[data-rename]'], ['oauth:g1', '[data-revoke]']]) {
      const p = await boot(env);
      p.press(p.q(`[data-connection="${connection}"]`));
      await settle();
      p.press(p.q(selector));
      const oldAccept = p.q('[data-question-accept]');
      assert.ok(oldAccept && p.writes().length === 0, 'a question is drawn, nothing has acted');
      p.leave();
      p.main.focus();
      oldAccept.click();
      await settle();
      assert.ok(p.q('.convey-question') === null && p.writes().length === 0, 'leaving cancels; old buttons cannot act');
      assert.ok(p.doc.activeElement === p.main, 'arrival focus stays on the new page');
      await p.arrive();
      assert.ok(p.q('.convey-question') === null, 'returning starts with no pending question');
    }
  });

  await test('the controls work by a dispatched click after an in-page mount', async () => {
    const p = await boot(env);
    p.leave();
    await p.arrive();
    // A way in.
    p.press(p.q('[data-lane="me"]'));
    await settle();
    assert.ok(p.q('[data-lane="me"]').getAttribute('aria-selected') === 'true', 'a way is chosen');
    // A dialog, and its close.
    p.press(p.q('[data-action="connect"]'));
    await settle();
    assert.ok(p.q('[role="dialog"]'), 'the connect dialog opens');
    p.press(p.q('.modal-card [data-close-modal]'));
    await settle();
    assert.ok(p.q('[role="dialog"]') === null, 'and closes');
    // A connection's page, a rename behind prompt(), and a disconnect behind confirm().
    p.press(p.q('[data-connection="bearer:k1"]'));
    await settle();
    p.press(p.q('[data-rename]'));
    assert.strictEqual(p.q('.convey-question input').value, 'Script', 'rename starts with the current name');
    answerQuestion(p, 'renamed');
    await settle();
    assert.ok(p.writes().some((c) => c.method === 'PATCH' && c.url === '/app/agents/api/connections/bearer/k1'), 'rename writes');
    p.press(p.q('[data-connection="oauth:g1"]'));
    await settle();
    p.press(p.q('[data-revoke]'));
    answerQuestion(p);
    await settle();
    assert.ok(p.writes().some((c) => c.method === 'DELETE' && c.url === '/app/agents/api/connections/oauth/g1'), 'disconnect writes');
    // The paused card's "see what it tried" is a link to "#": the view takes it, not the router.
    p.press(p.q('[data-connection="oauth:g2"]'));
    await settle();
    const tried = p.q('a[data-activity-connection]');
    const event = p.press(tried);
    await settle();
    assert.ok(event.defaultPrevented, 'the link is the view\'s');
    assert.ok(p.loads.length === 0, 'no load');
    assert.ok(p.q('h1')?.textContent.startsWith('activity'), 'the activity page is drawn');
    assert.ok(p.errors.length === 0, 'no error');
  });

  await test('a #memories address opens that memory on the first view and clears the hash keeping the entry\'s place', async () => {
    const p = await boot(env, `/app/agents/${MEMORY_HASH}`);
    assert.ok(p.q('.mem.here'), 'the memory is marked');
    assert.ok(p.doc.scrolledTo !== undefined, 'and scrolled to');
    assert.ok(p.window.location.hash === '' && p.window.location.pathname === '/app/agents/', 'the hash is cleared');
    assert.ok(p.window.history.state?.solRoute?.id === 'e0' && p.window.history.state.solRoute.owner === 'router', 'the entry keeps its id and owner');
  });

  await test('an in-page arrival with #memories opens it too, and a back onto the cleared entry keeps its id', async () => {
    const p = await boot(env);
    p.leave();
    await p.arrive(`/app/agents/${MEMORY_HASH}`);
    await settle();
    assert.ok(p.q('.mem.here'), 'the memory is open');
    const kept = p.window.history.state?.solRoute;
    assert.ok(kept && kept.id === p.window.solRouter.held().entryId, `the entry keeps the router's id (${kept && kept.id})`);
    assert.ok(kept.owner === 'router', 'and its owner');
    assert.ok(p.window.location.hash === '', 'the hash is cleared');
  });

  await test('the request dialog\'s #memories link opens the memory in place and closes the dialog', async () => {
    const p = await boot(env);
    p.press(p.q('[data-route="activity"]'));
    await settle();
    p.press(p.q('[data-activity-index="0"]'));
    await settle();
    const dialog = p.q('[role="dialog"]');
    assert.ok(dialog, 'one request is open');
    const links = dialog.querySelectorAll('a[href]').map((a) => a.getAttribute('href'));
    assert.ok(links.includes('/app/entities/?entity=alex') && links.includes('/app/settings/?facet=work') && links.includes(`/app/agents/${MEMORY_HASH}`), `its links (${links.join(' ')})`);
    // The browser's fragment navigation: a new entry with no state, popstate, then hashchange.
    p.window.history.pushState(null, '', MEMORY_HASH);
    p.window.fire({ type: 'popstate', state: null });
    p.window.fire({ type: 'hashchange' });
    await settle();
    assert.ok(p.q('[role="dialog"]') === null, 'the dialog is gone');
    assert.ok(p.q('.mem.here'), 'the memory is open');
    assert.ok(p.window.history.state?.solRoute?.id, 'the cleared entry has an id');
    assert.ok(p.window.solRouter.held().entryId === p.window.history.state.solRoute.id, 'and it is the router\'s');
  });

  await test('leaving with a dialog open leaves nothing of it; a back onto an own entry closes one', async () => {
    const p = await boot(env);
    p.press(p.q('[data-route="activity"]'));
    await settle();
    p.press(p.q('[data-activity-index="0"]'));
    await settle();
    const before = p.reconciles();
    p.leave();
    await settle();
    assert.ok(p.q('[role="dialog"]') === null, 'no dialog is left');
    assert.ok(p.reconciles() > before, 'the modal layer is told');
    // An own entry: a hash on agents' path, then a dialog, then back.
    const q = await boot(env);
    q.window.history.pushState(null, '', '#x');
    q.window.fire({ type: 'popstate', state: null });
    q.press(q.q('[data-action="connect"]'));
    await settle();
    const close = q.q('.modal-card [data-close-modal]');
    close.focus();
    assert.ok(q.doc.activeElement === close, 'focus is in the dialog');
    q.window.history.back();
    await settle();
    assert.ok(q.q('[role="dialog"]') === null, 'the back closed the dialog');
    assert.ok(focusOn(q) === 'MAIN#main-content', `focus is on the workspace (${focusOn(q)})`);
  });

  // ---- focus that stays where the owner is (each press by the keyboard: focus, then the press)

  const DOOR_OFF = { enabled: false, listening: false, address: 'http://127.0.0.1:7659/mcp' };
  const DOOR_ON = { enabled: true, listening: true, address: 'http://127.0.0.1:7659/mcp' };
  const LAN_OFF = { enabled: false, listening: false, port: 7660, fingerprint: 'AA:BB', addresses: [{ url: 'https://192.168.4.47:7660/mcp', listening: false }] };
  // Turned off and not closed yet, as the journal lists it.
  const LAN_CLOSING = { enabled: false, listening: false, port: 7660, reason: 'disabled', addresses: [{ url: 'https://192.168.4.47:7660/mcp', listening: false, reason: 'tls_unavailable' }] };
  const LAN_ON = { ...LAN_OFF, enabled: true, listening: true, addresses: [{ url: 'https://192.168.4.47:7660/mcp', listening: true }] };
  const ME_ON = { enabled: true, status: 'on', owner_state: { address: 'abcd1234.solstone.me', status: 'on' } };
  const BYO = { hostname: 'journal.example.test', enabled: false, account_uri: 'https://acme.example.test/acct/1', caa_record: '0 issue "example.test"',
    dns_verdict: 'unchecked', socket_listening: false, certificate_active: false, socket_path: '/tmp/test.sock', next_action: 'publish_caa',
    relay: { address: '203.0.113.24', port: 22, state: 'connected' } };
  const SECOND = { ...MEMORY, segment: '090000_1', content: 'a second note', created_at: '2026-11-01T09:00:00Z' };

  // A journal whose state answers what its writes did.
  function living(start, writes = {}) {
    const box = { st: agentsState(start), memories: [MEMORY, SECOND] };
    const answers = journal(Object.assign({
      'GET /app/agents/api/state': () => box.st,
      [`GET /app/agents/api/memories/${SOURCE}`]: () => ({ memories: box.memories, next: null, complete: true }),
      'GET /app/agents/api/byo/relay/commands': { setup: 'echo setup', remove: 'echo remove' },
    }, Object.fromEntries(Object.entries(writes).map(([key, fn]) => [key, (u, opts) => fn(box, u, opts)]))));
    return { box, answers };
  }
  function where(p) {
    const a = p.doc.activeElement;
    if (!a || a === p.doc.body) return 'BODY';
    const named = [...a.attrs.keys()].filter((k) => k.startsWith('data-') || k === 'id' || k === 'aria-label');
    return `${a.tagName}${named.map((k) => `[${k}=${a.getAttribute(k)}]`).join('')} "${a.textContent.trim().slice(0, 40)}"`;
  }
  async function keyPress(p, node) {
    assert.ok(node, 'the control to press is drawn');
    node.focus();
    assert.ok(p.doc.activeElement === node, `the press starts on its control (${where(p)})`);
    p.press(node);
    await settle();
  }
  // Yes to leaving a page with picks on it. The shell asks once the browser is still.
  async function leavePicks(p) {
    await pass(p, 1);
    answerQuestion(p);
    await pass(p, 1);
  }
  function escape(p) {
    const event = p.doc.dispatch(p.doc.activeElement, { type: 'keydown', key: 'Escape' });
    return settle().then(() => event);
  }
  const lands = (p, node, what) => assert.ok(node && p.doc.activeElement === node, `${what} (focus on ${where(p)})`);
  const notBusy = (node, what) => assert.ok(node && !node.hasAttribute('aria-busy') && !node.hasAttribute('aria-disabled'), `${what} isn't busy`);
  // The harness's matcher splits on spaces, so a spaced label is found by hand.
  const sw = (p, label) => p.qa('[role="switch"]').find((node) => node.getAttribute('aria-label') === label) || null;
  const row = (p, key) => p.q(`.ag-row[data-connection="${key}"]`);
  const goTo = async (p, key) => { await keyPress(p, row(p, key)); };

  await test('a switch\'s write: focus stays on the switch, drawn again with its new state', async () => {
    const { answers } = living({ local_door: DOOR_OFF, lan_door: LAN_OFF }, {
      'PUT /app/agents/api/local-door': (box) => { box.st = { ...box.st, local_door: DOOR_ON }; return {}; },
      'PUT /app/agents/api/lan-door': (box) => { box.st = { ...box.st, lan_door: LAN_ON }; return {}; },
    });
    const p = await boot(env, '/app/agents/', { answers });
    const own = sw(p, 'agents on the same device as your journal');
    await keyPress(p, own);
    assert.ok(own.isConnected === false, 'the switch was drawn again');
    lands(p, sw(p, 'agents on the same device as your journal'), 'this device on: the same switch');
    assert.ok(p.doc.activeElement.getAttribute('aria-checked') === 'true', 'now on');
    await keyPress(p, sw(p, 'agents on your network'));
    assert.ok(p.q('[role="dialog"] [data-action="lan-door-on"]'), 'your network on: opens confirm modal first');
    await keyPress(p, p.q('[role="dialog"] [data-action="lan-door-on"]'));
    lands(p, sw(p, 'agents on your network'), 'your network on: the same switch');
    assert.ok(p.doc.activeElement.getAttribute('aria-checked') === 'true', 'now on');
  });

  await test('a control whose write is out is busy, never disabled, ignores presses, stays busy through a redraw, and clears on its answer', async () => {
    const { box, answers } = living({ local_door: DOOR_OFF }, { 'PUT /app/agents/api/local-door': (box) => { box.st = { ...box.st, local_door: DOOR_ON }; return {}; } });
    const p = await boot(env, '/app/agents/', { answers });
    p.holds.push((call) => call.method === 'PUT');
    const own = sw(p, 'agents on the same device as your journal');
    await keyPress(p, own);
    assert.ok(own.getAttribute('aria-busy') === 'true' && own.getAttribute('aria-disabled') === 'true' && !own.hasAttribute('disabled'), 'busy, not disabled');
    lands(p, own, 'focus stays on it while the write is out');
    p.press(own);
    await settle();
    assert.ok(p.writes().length === 1, `a press while busy writes nothing (${p.writes().length})`);
    // A 20 s poll that changes nothing leaves the switch, busy, as it was, and writes nothing to it.
    let marks = 0;
    const set = own.setAttribute;
    own.setAttribute = function (...args) { marks += 1; return set.apply(this, args); };
    p.clock.advance(20000);
    await settle();
    own.setAttribute = set;
    assert.ok(sw(p, 'agents on the same device as your journal') === own && own.getAttribute('aria-busy') === 'true', 'a poll that changes nothing leaves the busy switch alone');
    assert.ok(marks === 0, `and marks nothing on it again (${marks})`);
    // One that changes something draws the page again while the write is out.
    box.st = { ...box.st, lan_door: LAN_ON };
    p.clock.advance(20000);
    await settle();
    const redrawn = sw(p, 'agents on the same device as your journal');
    assert.ok(redrawn !== own && redrawn.getAttribute('aria-busy') === 'true', 'drawn busy again by the redraw');
    lands(p, redrawn, 'and focus is still on it');
    p.holds.length = 0;
    p.calls.filter((c) => c.method === 'PUT' && !c.settled).forEach((c) => c.answer(answers(c.url, { method: 'PUT' })));
    await settle();
    notBusy(sw(p, 'agents on the same device as your journal'), 'once answered, the switch');
    lands(p, sw(p, 'agents on the same device as your journal'), 'focus on the switch');
  });

  await test('a draw moves nothing when focus wasn\'t in the view: the first draw, and a poll with focus on the page', async () => {
    const down = { enabled: true, listening: false, reason: 'not_running', address: 'http://127.0.0.1:7659/mcp' };
    const p = await boot(env, '/app/agents/', { answers: living({ local_door: down }).answers });
    assert.ok(where(p) === 'BODY', `a full load's first draw leaves focus where it was (${where(p)})`);
    p.clock.advance(20000);
    await settle();
    assert.ok(where(p) === 'BODY', `so does a poll's (${where(p)})`);
  });

  await test('a draw that opens a dialog leaves focus to the modal layer', async () => {
    const p = await boot(env);
    await keyPress(p, p.q('.sh [data-action="connect"]'));
    assert.ok(p.q('[role="dialog"]'), 'the dialog is open');
    // The layer puts focus in a dialog it hasn't seen; the view moves nothing itself.
    assert.ok(where(p) === 'BODY', `the view moved nothing (${where(p)})`);
  });

  await test('a write that fails leaves focus on the control that sent it, no longer busy', async () => {
    const p = await boot(env, '/app/agents/', { answers: living({ local_door: DOOR_OFF }).answers });
    p.statuses.push([(call) => call.method === 'PUT', 503]);
    const own = sw(p, 'agents on the same device as your journal');
    await keyPress(p, own);
    lands(p, own, 'the switch');
    notBusy(own, 'the switch');
    assert.ok(p.notices.length === 1, 'and the error is said');
  });

  await test('turning a door off from its dialog lands on the switch that opened it', async () => {
    const { answers } = living({ local_door: DOOR_ON, lan_door: LAN_ON }, {
      'PUT /app/agents/api/local-door': (box) => { box.st = { ...box.st, local_door: DOOR_OFF }; return {}; },
      'PUT /app/agents/api/lan-door': (box) => { box.st = { ...box.st, lan_door: LAN_OFF }; return {}; },
    });
    const p = await boot(env, '/app/agents/', { answers });
    await keyPress(p, sw(p, 'agents on the same device as your journal'));
    await keyPress(p, p.q('[role="dialog"] [data-action="door-off"]'));
    assert.ok(p.q('[role="dialog"]') === null, 'the dialog is gone');
    lands(p, sw(p, 'agents on the same device as your journal'), 'this device off: its switch');
    await keyPress(p, sw(p, 'agents on your network'));
    await keyPress(p, p.q('[role="dialog"] [data-action="lan-door-off"]'));
    lands(p, sw(p, 'agents on your network'), 'your network off: its switch');
  });

  await test('turning lan-door off on a closed paired view removes the switch and lands focus on the your own lane', async () => {
    const { answers } = living(
      { local_door: DOOR_ON, lan_door: { ...LAN_ON, can_enable: false } },
      {
        'PUT /app/agents/api/lan-door': (box) => {
          box.st = { ...box.st, lan_door: { ...LAN_OFF, can_enable: false } };
          return { enabled: false, changed: true };
        },
      },
    );
    const p = await boot(env, '/app/agents/', { answers });
    await keyPress(p, sw(p, 'agents on your network'));
    await keyPress(p, p.q('[role="dialog"] [data-action="lan-door-off"]'));
    assert.ok(p.q('[role="dialog"]') === null, 'dialog closed');
    assert.ok(sw(p, 'agents on your network') === null, 'switch removed after turning off when can_enable is false');
    lands(p, p.q('.lanes [data-lane="own"]'), 'focus lands specifically on the your own lane button');
  });

  await test('raced 409 local_network_closed closes modal, notifies rawDetail, reloads read-only, and lands focus on your own lane; unrelated 409 does not', async () => {
    const closedDetail = journalContext({}).JournalI18n.renderEnglish('journal.window.agents.error.local.network.closed');
    const { answers } = living(
      { local_door: DOOR_ON, lan_door: { ...LAN_OFF, can_enable: true } },
      {
        'PUT /app/agents/api/lan-door': (box) => {
          box.st = { ...box.st, lan_door: { ...LAN_OFF, can_enable: false } };
          return {
            code: 'local_network_closed',
            error: 'local_network_closed',
            reason_code: 'local_network_closed',
            detail: closedDetail,
          };
        },
      },
    );
    const p = await boot(env, '/app/agents/', { answers });
    p.statuses.push([(call) => call.method === 'PUT' && call.url === '/app/agents/api/lan-door', 409]);
    await keyPress(p, sw(p, 'agents on your network'));
    await keyPress(p, p.q('[role="dialog"] [data-action="lan-door-on"]'));
    assert.ok(p.q('[role="dialog"]') === null, 'raced 409 closes dialog');
    assert.ok(sw(p, 'agents on your network') === null, 'reloaded view removes switch');
    assert.strictEqual(p.notices.length, 1);
    assert.strictEqual(p.notices[0].message, closedDetail);
    assert.notStrictEqual(p.notices[0].message, 'local_network_closed');
    lands(p, p.q('.lanes [data-lane="own"]'), 'focus lands specifically on the your own lane button after raced 409');

    // Negative twin: 409 with another reason_code stays on the modal and does not spoof local_network_closed.
    const { answers: otherAnswers } = living(
      { local_door: DOOR_ON, lan_door: { ...LAN_OFF, can_enable: true } },
      {
        'PUT /app/agents/api/lan-door': () => ({
          code: 'agents_config_invalid',
          error: 'agents_config_invalid',
          reason_code: 'agents_config_invalid',
          detail: 'config invalid detail',
        }),
      },
    );
    const p2 = await boot(env, '/app/agents/', { answers: otherAnswers });
    p2.statuses.push([(call) => call.method === 'PUT' && call.url === '/app/agents/api/lan-door', 409]);
    await keyPress(p2, sw(p2, 'agents on your network'));
    await keyPress(p2, p2.q('[role="dialog"] [data-action="lan-door-on"]'));
    assert.ok(p2.q('[role="dialog"] [data-action="lan-door-on"]'), 'unrelated 409 leaves modal open');
    assert.strictEqual(p2.notices.length, 1);
    assert.notStrictEqual(p2.notices[0].message, closedDetail);
  });

  await test('a dialog\'s close, by its button or Escape, puts focus back on what opened it', async () => {
    const p = await boot(env);
    const opener = () => p.q('.sh [data-action="connect"]');
    await keyPress(p, opener());
    p.q('[role="dialog"] [data-close-modal]').focus();
    await keyPress(p, p.q('[role="dialog"] button[data-close-modal]'));
    lands(p, opener(), 'connect, close: "connect an agent"');
    await keyPress(p, opener());
    p.q('[role="dialog"] button[data-close-modal]').focus();
    await escape(p);
    assert.ok(p.q('[role="dialog"]') === null, 'Escape closed it');
    lands(p, opener(), 'connect, Escape: "connect an agent"');
    await keyPress(p, sw(p, 'agents on the same device as your journal'));
    await keyPress(p, p.find('[role="dialog"] button', 'keep it on'));
    lands(p, sw(p, 'agents on the same device as your journal'), 'turn off this device, keep it on: the switch');
    await goTo(p, 'oauth:g1');
    const del = () => p.q(`[data-memory-delete="20261101/agent-memory-${SOURCE}/120000_1"]`);
    await keyPress(p, del());
    lands(p, p.q('[role="dialog"] [data-memory-confirm]'), 'the delete dialog opens on "move to trash"');
    await keyPress(p, p.find('[role="dialog"] button', 'cancel'));
    lands(p, del(), 'delete a memory, cancel: its "delete"');
    await keyPress(p, del());
    await escape(p);
    lands(p, del(), 'delete a memory, Escape: its "delete"');
  });

  await test('set up solstone.me lands on its next step, and turning it off on its switch', async () => {
    const { answers } = living({ local_door: DOOR_ON }, { 'PUT /app/agents/api/capability': (box) => { box.st = { ...box.st, enabled: false, status: 'off', owner_state: { address: 'abcd1234.solstone.me', status: 'off' } }; return {}; } });
    const p = await boot(env, '/app/agents/', { answers });
    await keyPress(p, p.q('[data-lane="me"]'));
    await keyPress(p, p.q('button[data-action="turn-on"]'));
    lands(p, p.q('a[data-solstone-outside]'), 'set up: "continue to approve"');
    const q = await boot(env, '/app/agents/', { answers: living({ local_door: DOOR_ON, ...ME_ON }, { 'PUT /app/agents/api/capability': (box) => { box.st = { ...box.st, enabled: false, status: 'off' }; return {}; } }).answers });
    await keyPress(q, q.q('[data-lane="me"]'));
    await keyPress(q, sw(q, 'solstone.me'));
    await keyPress(q, q.q('[role="dialog"] [data-action="turn-off"]'));
    lands(q, sw(q, 'solstone.me'), 'turn off: the solstone.me switch');
    assert.ok(q.doc.activeElement.getAttribute('aria-checked') === 'false', 'now off');
  });

  await test('your own domain: each check keeps its button, turning on lands on "turn off", remove on what to do next, replace on the DNS step', async () => {
    const { box, answers } = living({ local_door: DOOR_ON, byo: BYO }, {
      'POST /app/agents/api/byo/relay/check': () => ({ code: 'relay_ok' }),
      'POST /app/agents/api/byo/dns-check': () => ({ verdict: 'admitted', addresses: ['203.0.113.24'], diagnostics: [] }),
      'PUT /app/agents/api/byo': (b, _u, opts) => { b.st = { ...b.st, byo: { ...b.st.byo, enabled: JSON.parse(opts.body).enabled } }; return {}; },
      'DELETE /app/agents/api/byo': (b) => { b.st = { ...b.st, byo: { hostname: null } }; return {}; },
      'POST /app/agents/api/byo/account/replace': (b) => { b.st = { ...b.st, byo: { ...b.st.byo, next_action: 'publish_caa' } }; return {}; },
    });
    const p = await boot(env, '/app/agents/', { answers });
    await keyPress(p, p.q('[data-lane="byo"]'));
    for (const action of ['byo-relay-check', 'byo-dns-check']) {
      const button = p.q(`[data-action="${action}"]`);
      await keyPress(p, button);
      // Drawn again where its answer changed the page, left as it was where it didn't.
      lands(p, p.q(`[data-action="${action}"]`), `${action}: the same button`);
    }
    await keyPress(p, p.q('[data-action="byo-on"]'));
    lands(p, p.q('[data-action="byo-off"]'), 'turn it on: "turn off"');
    await keyPress(p, p.q('[data-action="byo-off"]'));
    lands(p, p.q('[data-action="byo-on"]'), 'turn off: "turn it on"');
    // A fresh page on a journal that lost its registration.
    box.st = { ...box.st, byo: { ...BYO, next_action: 'account_key_lost' } };
    const q = await boot(env, '/app/agents/', { answers });
    await keyPress(q, q.q('[data-lane="byo"]'));
    await keyPress(q, q.q('[data-action="byo-replace"]'));
    answerQuestion(q);
    await settle();
    assert.ok(q.q('[data-action="byo-replace"]') === null, 'the key-lost notice is gone');
    lands(q, q.q('[data-byo-step="dns"]'), 'replace: the DNS records step');
    await keyPress(q, q.q('[data-action="byo-remove"]'));
    answerQuestion(q);
    await settle();
    assert.ok(q.q('[data-action="byo-remove"]') === null, 'the address is gone');
    lands(q, q.q('[data-byo-removed]'), 'remove: what to do next');
  });

  await test('pause lands on resume and resume on pause, the same agent\'s other half', async () => {
    const { answers } = living({}, { 'PUT /app/agents/api/connections/oauth/g1/pause': (box, _u, opts) => {
      const paused = JSON.parse(opts.body).paused;
      box.st = { ...box.st, connections: box.st.connections.map((c) => (c.id === 'g1' ? { ...c, paused: paused ? { by: 'owner', since: '2026-11-14T12:00:00Z' } : null } : c)) };
      return {};
    } });
    const p = await boot(env, '/app/agents/', { answers });
    await goTo(p, 'oauth:g1');
    await keyPress(p, p.q('[data-pause="oauth:g1"][data-paused-to="true"]'));
    assert.ok(p.q('[data-paused-to="true"]') === null, 'the pause section is gone');
    lands(p, p.q('.paused-card [data-pause="oauth:g1"]'), 'pause: "resume"');
    await keyPress(p, p.q('.paused-card [data-pause="oauth:g1"]'));
    assert.ok(p.q('.paused-card') === null, 'the paused card is gone');
    lands(p, p.q('[data-pause="oauth:g1"][data-paused-to="true"]'), 'resume: "pause"');
  });

  await test('saving what an agent may see, and renaming a key, land on that agent\'s row', async () => {
    const { answers } = living({}, { 'PATCH /app/agents/api/connections/bearer/k1': (box) => {
      box.st = { ...box.st, connections: box.st.connections.map((c) => (c.id === 'k1' ? { ...c, name: 'renamed' } : c)) };
      return {};
    } });
    const p = await boot(env, '/app/agents/', { answers });
    await goTo(p, 'oauth:g1');
    for (const kind of permissionKinds) {
      const input = p.q(`input[name="category"][value="${kind.word}"]`);
      assert.equal(input.hasAttribute('checked'), kind.checked_by_default, kind.word);
    }
    assert.ok(p.q('input[name="category"][value="video"]') === null);
    await keyPress(p, p.q('[data-save-permission="oauth:g1"]'));
    lands(p, row(p, 'oauth:g1'), 'save: its row');
    await goTo(p, 'bearer:k1');
    await keyPress(p, p.q('[data-rename="k1"]'));
    answerQuestion(p, 'renamed');
    await settle();
    lands(p, row(p, 'bearer:k1'), 'rename: its row');
    assert.ok(p.doc.activeElement.textContent.includes('renamed'), 'with its new name');
  });

  await test('a disconnect or revoke lands on the next agent, the previous when it was last, and the heading when none are left', async () => {
    const gone = (box, id) => { box.st = { ...box.st, connections: box.st.connections.filter((c) => c.id !== id) }; return {}; };
    const { answers } = living({}, {
      'DELETE /app/agents/api/connections/oauth/g1': (b) => gone(b, 'g1'),
      'DELETE /app/agents/api/connections/oauth/g2': (b) => gone(b, 'g2'),
      'DELETE /app/agents/api/connections/bearer/k1': (b) => gone(b, 'k1'),
    });
    const p = await boot(env, '/app/agents/', { answers });
    await goTo(p, 'oauth:g1');
    await keyPress(p, p.q('[data-revoke="oauth:g1"]'));
    answerQuestion(p);
    await settle();
    assert.ok(row(p, 'oauth:g1') === null, 'its row is gone');
    lands(p, row(p, 'oauth:g2'), 'disconnect: the next agent');
    await goTo(p, 'bearer:k1');
    await keyPress(p, p.q('[data-revoke="bearer:k1"]'));
    answerQuestion(p);
    await settle();
    lands(p, row(p, 'oauth:g2'), 'revoke the last: the previous agent');
    await goTo(p, 'oauth:g2');
    await keyPress(p, p.q('[data-revoke="oauth:g2"]'));
    answerQuestion(p);
    await settle();
    assert.ok(p.qa('.list .ag-row[data-connection]').length === 0, 'no agent is left');
    lands(p, p.q('[data-agents-heading]'), 'the last one: "your agents"');
  });

  await test('a cancelled confirm or prompt, or an empty one, writes nothing and clears busy at once; the same name writes as before and clears on its answer', async () => {
    const p = await boot(env, '/app/agents/', { answers: living({ byo: { ...BYO, next_action: 'account_key_lost' } }).answers });
    await goTo(p, 'oauth:g1');
    const revoke = p.q('[data-revoke="oauth:g1"]');
    await keyPress(p, revoke);
    answerQuestion(p, null);
    await settle();
    assert.ok(p.writes().length === 0, 'a cancelled disconnect writes nothing');
    notBusy(revoke, 'disconnect, cancelled,');
    lands(p, revoke, 'and focus stays on it');
    await keyPress(p, p.q('[data-route="home"]'));
    await keyPress(p, p.q('[data-lane="byo"]'));
    for (const action of ['byo-remove', 'byo-replace']) {
      const button = p.q(`[data-action="${action}"]`);
      await keyPress(p, button);
      answerQuestion(p, null);
      await settle();
      assert.ok(p.writes().length === 0, `a cancelled ${action} writes nothing`);
      notBusy(button, `${action}, cancelled,`);
      lands(p, button, 'and focus stays on it');
    }
    await goTo(p, 'bearer:k1');
    for (const answer of [null, '']) {
      const rename = p.q('[data-rename="k1"]');
      await keyPress(p, rename);
      answerQuestion(p, answer);
      await settle();
      assert.ok(p.writes().length === 0, `a rename answered ${JSON.stringify(answer)} writes nothing`);
      notBusy(rename, `rename, answered ${JSON.stringify(answer)},`);
      lands(p, rename, 'and focus stays on it');
    }
    p.holds.push((call) => call.method === 'PATCH');
    const rename = p.q('[data-rename="k1"]');
    await keyPress(p, rename);
    answerQuestion(p, 'Script');
    await settle();
    assert.ok(p.writes().length === 1 && rename.getAttribute('aria-busy') === 'true', 'the same name writes, as before, and is busy while it does');
    p.holds.length = 0;
    p.calls.filter((c) => c.method === 'PATCH').forEach((c) => c.answer({}));
    await settle();
    notBusy(row(p, 'bearer:k1'), 'answered, its row');
    lands(p, row(p, 'bearer:k1'), 'focus on the key\'s row');
  });

  await test('a deleted memory lands on the next one\'s "delete", the previous when it was last, then the line that none are left; a failed one on its own "delete"', async () => {
    const at = (m) => `20261101/agent-memory-${SOURCE}/${m.segment}`;
    const { box, answers } = living({}, {});
    const take = (u) => { const seg = u.pathname.split('/').pop(); box.memories = box.memories.filter((m) => m.segment !== decodeURIComponent(seg)); return { trash: { id: 'trash-1', erase_at: '2026-11-21T12:00:00Z' } }; };
    const served = journal();
    let held = true;
    const all = (u, opts) => (String(opts?.method).toUpperCase() === 'DELETE' && u.pathname.startsWith('/app/transcripts/api/segment/') ? (held ? { reason_code: 'segment_delete_held', error: 'held' } : take(u)) : answers(u.href, opts));
    const p = await boot(env, '/app/agents/', { answers: (url, opts) => all(new URL(url, ORIGIN), opts) });
    assert.ok(served);
    await goTo(p, 'oauth:g1');
    p.statuses.push([(call) => call.method === 'DELETE', 409]);
    await keyPress(p, p.q(`[data-memory-delete="${at(MEMORY)}"]`));
    await keyPress(p, p.q('[role="dialog"] [data-memory-confirm]'));
    lands(p, p.q(`[data-memory-delete="${at(MEMORY)}"]`), 'a refused delete: its own "delete"');
    p.statuses.length = 0;
    held = false;
    await keyPress(p, p.q(`[data-memory-delete="${at(MEMORY)}"]`));
    await keyPress(p, p.q('[role="dialog"] [data-memory-confirm]'));
    assert.ok(p.q(`[data-memory-delete="${at(MEMORY)}"]`) === null, 'the memory is gone');
    lands(p, p.q(`[data-memory-delete="${at(SECOND)}"]`), 'delete: the next memory\'s "delete"');
    await keyPress(p, p.q(`[data-memory-delete="${at(SECOND)}"]`));
    await keyPress(p, p.q('[role="dialog"] [data-memory-erase-step]'));
    await keyPress(p, p.q('[role="dialog"] [data-memory-erase]'));
    assert.ok(p.qa('[data-memory-delete]').length === 0, 'none are left');
    lands(p, p.q('[data-memories-none]'), 'erase the last: the line that says none are left');
  });

  await test('a dismissed replay notice lands on the next one, then "your agents"', async () => {
    const two = [{ id: 'n1', name: 'Claude', door: 'this device', dismissed: false }, { id: 'n2', name: 'Codex', door: 'this device', dismissed: false }];
    const { answers } = living({ replay_notices: two }, {
      'POST /app/agents/api/replay-notices/n1/dismiss': (b) => { b.st = { ...b.st, replay_notices: b.st.replay_notices.filter((n) => n.id !== 'n1') }; return {}; },
      'POST /app/agents/api/replay-notices/n2/dismiss': (b) => { b.st = { ...b.st, replay_notices: b.st.replay_notices.filter((n) => n.id !== 'n2') }; return {}; },
    });
    const p = await boot(env, '/app/agents/', { answers });
    await keyPress(p, p.q('[data-action="dismiss-replay"][data-notice="n1"]'));
    lands(p, p.q('[data-action="dismiss-replay"][data-notice="n2"]'), 'the next notice\'s "dismiss"');
    await keyPress(p, p.q('[data-action="dismiss-replay"][data-notice="n2"]'));
    lands(p, p.q('[data-agents-heading]'), 'the last: "your agents"');
  });

  await test('moving between agents\' own pages: forward to the page\'s heading, back to what opened it', async () => {
    const p = await boot(env);
    await keyPress(p, p.q('[data-lane="me"]'));
    lands(p, p.q('[data-lane="me"]'), 'a lane choice: the same choice');
    await goTo(p, 'oauth:g1');
    lands(p, p.q('h1'), 'an agent\'s page: its heading');
    assert.ok(p.doc.activeElement.textContent.startsWith('Claude'), 'named for the agent');
    await keyPress(p, p.q('[data-route="home"]'));
    lands(p, row(p, 'oauth:g1'), 'back to agents: its row');
    await keyPress(p, p.q('[data-route="activity"]'));
    lands(p, p.q('h1'), 'recent activity: its heading');
    await keyPress(p, p.q('[data-route="home"]'));
    lands(p, p.q('a[data-route="activity"]'), 'back from activity: "recent activity"');
  });

  // ---- a poll that changes nothing leaves the page alone; a field being typed in keeps its text
  const viewNodes = (p) => {
    const out = [];
    const walk = (node) => { out.push(node); (node.childNodes || []).forEach(walk); };
    walk(p.q('#agents-view'));
    return out;
  };
  const sameNodes = (p, before, why) => {
    const after = viewNodes(p);
    assert.ok(after.length === before.length && after.every((node, i) => node === before[i]), why);
  };
  await test('a poll that changes nothing leaves the page alone; one that changes something keeps focus where it was', async () => {
    const down = { enabled: true, listening: false, reason: 'not_running', address: 'http://127.0.0.1:7659/mcp' };
    const { box, answers } = living({ local_door: down });
    const p = await boot(env, '/app/agents/', { answers });
    const own = sw(p, 'agents on the same device as your journal');
    own.focus();
    const nodes = viewNodes(p);
    const reads = p.reads('/app/agents/api/state').length;
    p.clock.advance(20000);
    await settle();
    assert.ok(p.reads('/app/agents/api/state').length === reads + 1, 'the poll read');
    assert.ok(own.isConnected && p.doc.activeElement === own, 'the 20 s re-read with nothing changed: the same switch, the same node');
    sameNodes(p, nodes, 'and every node in the view is the one it was');
    box.st = { ...box.st, local_door: { ...down, reason: 'port_in_use' } };
    p.clock.advance(20000);
    await settle();
    assert.ok(!own.isConnected, 'a re-read that changes something draws again');
    lands(p, sw(p, 'agents on the same device as your journal'), 'the 20 s re-read: the same switch');
  });

  // The DNS check answers what `dns.verdict` says, so a test can change it between polls.
  function byoJournal(start, dns) {
    return living({ byo: BYO, ...start }, {
      'POST /app/agents/api/byo/dns-check': () => ({ verdict: dns.verdict, addresses: dns.addresses || [], diagnostics: [] }),
    });
  }

  await test('your own domain: a DNS poll that changes nothing leaves the page alone', async () => {
    const dns = { verdict: 'unchecked' };
    const { answers } = byoJournal({}, dns);
    const p = await boot(env, '/app/agents/', { answers });
    await keyPress(p, p.q('[data-lane="byo"]'));
    p.clock.advance(20000);
    await settle();
    const check = p.q('[data-action="byo-dns-check"]');
    check.focus();
    const before = viewNodes(p);
    p.clock.advance(20000);
    await settle();
    assert.ok(p.calls.filter((c) => c.url.endsWith('/byo/dns-check')).length >= 2, 'the poll asked again');
    lands(p, check, 'the DNS poll with nothing new: the same "check", the same node');
    sameNodes(p, before, 'and every node in the view is the one it was');
  });

  await test('a read with the same state after an error draws the page again, and a copied button reads "copy" again at the next draw', async () => {
    const down = { enabled: true, listening: false, reason: 'not_running', address: 'http://127.0.0.1:7659/mcp' };
    const p = await boot(env, '/app/agents/', { answers: living({ local_door: down }).answers });
    p.statuses.push([(call) => call.url === '/app/agents/api/state', 500]);
    p.clock.advance(20000);
    await settle();
    assert.ok(p.q('[data-action="reload"]'), 'the poll\'s failed read drew the error');
    p.statuses.length = 0;
    await keyPress(p, p.q('[data-action="reload"]'));
    assert.ok(!p.q('[data-action="reload"]') && sw(p, 'agents on the same device as your journal'), 'the same state as before the error draws the page again');
    const copy = p.q('[data-copy]');
    p.press(copy);
    await settle();
    assert.ok(copy.textContent === 'copied', 'the button says it copied');
    p.clock.advance(20000);
    await settle();
    assert.ok(p.q('[data-copy]').textContent === 'copy', `the next draw puts "copy" back (${p.q('[data-copy]').textContent})`);
  });

  await test('your own domain: the DNS poll keeps the server address being typed, its caret and focus', async () => {
    const dns = { verdict: 'unchecked' };
    const { answers } = byoJournal({}, dns);
    const p = await boot(env, '/app/agents/', { answers });
    await keyPress(p, p.q('[data-lane="byo"]'));
    const field = p.q('#byo-relay-address');
    field.focus();
    field.value = '198.51.100.7';
    field.setSelectionRange(4, 7, 'forward');
    dns.verdict = 'admitted';
    dns.addresses = ['203.0.113.24'];
    p.clock.advance(20000);
    await settle();
    const now = p.q('#byo-relay-address');
    assert.ok(now !== field, 'the poll drew the lane again');
    assert.ok(now.value === '198.51.100.7', `the typed address is kept (${now.value})`);
    lands(p, now, 'focus stays in the field');
    assert.ok(now.selectionStart === 4 && now.selectionEnd === 7 && now.selectionDirection === 'forward', 'with its caret');
  });

  await test('your own domain: the SSH port being typed keeps its text, and its box stays open', async () => {
    const dns = { verdict: 'unchecked' };
    const { answers } = byoJournal({}, dns);
    const p = await boot(env, '/app/agents/', { answers });
    await keyPress(p, p.q('[data-lane="byo"]'));
    const port = p.q('#byo-relay-port');
    port.closest('details').open = true;
    port.focus();
    port.value = '2222';
    port.setSelectionRange(4, 4);
    dns.verdict = 'admitted';
    p.clock.advance(20000);
    await settle();
    const now = p.q('#byo-relay-port');
    assert.ok(now !== port && now.closest('details').open, 'drawn again, in a box still open');
    assert.ok(now.value === '2222', `the typed port is kept (${now.value})`);
    lands(p, now, 'focus stays in the port');
    assert.ok(now.selectionStart === 4 && now.selectionEnd === 4, 'with its caret');
  });

  await test('your own domain: the 20 s re-read keeps the address being typed, and the journal\'s own value wins once it changes', async () => {
    const { box, answers } = living({ lan_door: LAN_ON, byo: { hostname: null } });
    const p = await boot(env, '/app/agents/', { answers });
    await keyPress(p, p.q('[data-lane="byo"]'));
    await keyPress(p, p.q('[data-action="byo-setup"]'));
    const field = p.q('#byo-hostname');
    field.focus();
    field.value = 'journal.exam';
    field.setSelectionRange(12, 12);
    // solstone.me goes offline meanwhile: its choice above the lane says so.
    box.st = { ...box.st, enabled: true, status: 'offline', owner_state: { address: 'abcd1234.solstone.me', status: 'offline' } };
    p.clock.advance(20000);
    await settle();
    const now = p.q('#byo-hostname');
    assert.ok(now !== field, 'the re-read drew the page again');
    assert.ok(now.value === 'journal.exam', `the typed address is kept (${now.value})`);
    lands(p, now, 'focus stays in the field');
    assert.ok(now.selectionStart === 12 && now.selectionEnd === 12, 'with its caret');
    // A server address the owner typed, then saved elsewhere: the journal's value wins.
    const saved = living({ lan_door: LAN_ON, byo: BYO });
    const q = await boot(env, '/app/agents/', { answers: saved.answers });
    await keyPress(q, q.q('[data-lane="byo"]'));
    const typed = q.q('#byo-relay-address');
    typed.focus();
    typed.value = '198.51.100.7';
    saved.box.st = { ...saved.box.st, byo: { ...BYO, relay: { ...BYO.relay, address: '192.0.2.9' } } };
    q.clock.advance(20000);
    await settle();
    assert.ok(q.q('#byo-relay-address').value === '192.0.2.9', `the journal's new value is shown (${q.q('#byo-relay-address').value})`);
  });

  await test('a back onto an own entry with the box open, opened from its focused control, lands on the workspace', async () => {
    const q = await boot(env);
    q.window.history.pushState(null, '', '#x');
    q.window.fire({ type: 'popstate', state: null });
    await settle();
    // The modal layer's two moves that matter here, as the shell's makes them: focus moved out of
    // the open dialog is pulled back into it, and once the dialog is gone the control that last had
    // focus outside it gets it back, if it's still on the page and the close wasn't a move's.
    const focus = Element.prototype.focus;
    let open = null;
    let outside = null;
    Element.prototype.focus = function () {
      focus.call(this);
      if (q.doc.activeElement !== this) return;
      if (open && open.isConnected && !open.contains(this)) focus.call(open.querySelector('button'));
      else if (!open) outside = this;
    };
    q.window.ConveyModalLayer = {
      reconcile(options) {
        const dialog = q.q('[role="dialog"]');
        if (dialog) { open = dialog; return; }
        const was = open;
        open = null;
        if (was && !(options && options.restore === false) && outside && outside.isConnected) outside.focus();
      },
    };
    try {
      await keyPress(q, q.q('[data-action="connect"]'));
      q.window.ConveyModalLayer.reconcile();
      q.q('.modal-card [data-close-modal]').focus();
      assert.ok(q.doc.activeElement.closest('[role="dialog"]'), 'focus is in the dialog');
      const hops = [];
      const layer = Element.prototype.focus;
      Element.prototype.focus = function () { layer.call(this); hops.push(focusOn(q)); };
      q.window.history.back();
      await settle();
      Element.prototype.focus = layer;
      assert.ok(q.q('[role="dialog"]') === null, 'the back closed the dialog');
      assert.ok(focusOn(q) === 'MAIN#main-content', `focus is on the workspace, not the page (${focusOn(q)})`);
      // One move, straight there: nothing pulled back into the closing dialog for a reader to speak.
      assert.ok(hops.join(' → ') === 'MAIN#main-content', `focus moved once (${hops.join(' → ')})`);
      // Opened by a tap that left focus on agents' root, as Safari's does: the back still lands on
      // the workspace, with no stop on the root on the way.
      q.window.history.pushState(null, '', '#y');
      q.q('#agents-root').focus();
      q.press(q.q('[data-action="connect"]'));
      await settle();
      q.window.ConveyModalLayer.reconcile();
      q.q('.modal-card [data-close-modal]').focus();
      const seen = [];
      const record = Element.prototype.focus;
      Element.prototype.focus = function () { record.call(this); seen.push(focusOn(q)); };
      q.window.history.back();
      await settle();
      Element.prototype.focus = record;
      assert.ok(q.q('[role="dialog"]') === null && focusOn(q) === 'MAIN#main-content', `a tap's box: the back lands on the workspace (${focusOn(q)})`);
      assert.ok(!seen.includes('MAIN#agents-root'), `with no stop on agents' root (${seen.join(' → ')})`);
      // Focus already lost to the page when the back comes: the workspace too.
      q.window.history.pushState(null, '', '#z');
      await keyPress(q, q.q('[data-action="connect"]'));
      q.window.ConveyModalLayer.reconcile();
      q.doc.activeElement.blur();
      q.window.history.back();
      await settle();
      assert.ok(focusOn(q) === 'MAIN#main-content', `focus lost before the back: the workspace (${focusOn(q)})`);
    } finally {
      Element.prototype.focus = focus;
    }
  });

  await test('a draw that changes nothing still shows the time-zone note once the journal\'s zone differs', async () => {
    const zone = { differs: false };
    const offline = { enabled: true, status: 'starting', owner_state: { address: 'abcd1234.solstone.me', status: 'starting', certificate_leg: 'not_this_week', next_attempt_at: '2026-11-14T12:00:00Z' } };
    const { answers } = living({ ...offline, lan_door: LAN_ON });
    const p = await boot(env, '/app/agents/', { answers });
    {
      p.window.JournalClock = {
        formatInstant: () => '12:00',
        differs: () => zone.differs,
        zoneNoteText: () => 'journal time',
        placeNote(anchor, options) {
          const doc = anchor.ownerDocument;
          let note = anchor.querySelector('[data-zone-note]');
          if (!zone.differs) { note?.remove(); return; }
          if (!note) { note = doc.createElement('span'); note.setAttribute('data-zone-note', ''); anchor.append(note); }
          note.textContent = 'journal time';
        },
      };
    }
    await keyPress(p, p.q('[data-lane="me"]'));
    assert.ok(p.q('[data-next-attempt]'), 'the page shows when solstone.me tries again');
    assert.ok(!p.q('[data-zone-note]'), 'no note while the zones agree');
    zone.differs = true;
    p.clock.advance(20000);
    await settle();
    assert.ok(p.q('[data-zone-note]'), 'the next draw shows the note, though the page is otherwise the same');
  });

  await test('a redraw leaves focus outside agents alone: on the rail, or on a shell notice', async () => {
    const down = { enabled: true, listening: false, reason: 'not_running', address: 'http://127.0.0.1:7659/mcp' };
    const p = await boot(env, '/app/agents/', { answers: living({ local_door: down }).answers });
    const reads = p.reads('/app/agents/api/state').length;
    const rail = p.q('#app-rail a');
    rail.focus();
    p.clock.advance(20000);
    await settle();
    lands(p, rail, 'focus on the rail stays there');
    parseInto(p.doc, p.doc.body, '<section id="notices"><button id="notice-recover">recover</button></section>');
    const notice = p.byId('notice-recover');
    notice.focus();
    p.clock.advance(20000);
    await settle();
    lands(p, notice, 'focus on a shell notice stays there');
    assert.ok(p.reads('/app/agents/api/state').length === reads + 2, 'both polls read and drew');
  });

  await test('the enable poll\'s redraw keeps focus on its link', async () => {
    let op = { phase: 'waiting', portal_url: 'https://services.example/consent' };
    const { answers } = living({ local_door: DOOR_ON }, { 'GET /app/agents/api/enable': () => ({ operation: op }) });
    const p = await boot(env, '/app/agents/', { answers });
    await keyPress(p, p.q('[data-lane="me"]'));
    const link = p.q('a[data-solstone-outside]');
    link.focus();
    op = { phase: 'needs_subscription', guidance: 'not yet', subscribe_url: 'https://services.example/portal' };
    p.clock.advance(20000);
    await settle();
    assert.ok(!link.isConnected, 'the lane was drawn again');
    lands(p, p.q('a[data-solstone-outside]'), 'the same kind of link');
  });

  await test('a control a redraw takes away inside a lane lands on the lane\'s choice', async () => {
    let op = { phase: 'waiting', portal_url: 'https://services.example/consent' };
    const { box, answers } = living({ local_door: DOOR_ON }, { 'GET /app/agents/api/enable': () => ({ operation: op }) });
    const p = await boot(env, '/app/agents/', { answers });
    await keyPress(p, p.q('[data-lane="me"]'));
    p.q('a[data-solstone-outside]').focus();
    // The portal approved it: the next poll finds it on and turning on, with no link left.
    op = { phase: 'enabled' };
    box.st = { ...box.st, enabled: true, status: 'starting', owner_state: { address: 'abcd1234.solstone.me', status: 'starting' } };
    p.clock.advance(20000);
    await settle();
    assert.ok(p.q('a[data-solstone-outside]') === null, 'the link is gone');
    lands(p, p.q('[data-lane="me"]'), 'the lane\'s choice, solstone.me');
  });

  await test('the request dialog\'s #memories link lands on the memory it names', async () => {
    const p = await boot(env);
    await keyPress(p, p.q('[data-route="activity"]'));
    await keyPress(p, p.q('[data-activity-index="0"]'));
    const link = p.q(`[role="dialog"] a[href="/app/agents/${MEMORY_HASH}"]`);
    await keyPress(p, link);
    // The browser's fragment navigation follows the press: a new entry, popstate, then hashchange.
    p.window.history.pushState(null, '', MEMORY_HASH);
    p.window.fire({ type: 'popstate', state: null });
    p.window.fire({ type: 'hashchange' });
    await settle();
    assert.ok(p.q('[role="dialog"]') === null, 'the dialog is gone');
    lands(p, p.q('.mem.here'), 'the memory');
  });

  await test('kept: making a code stays on "make a new code", and an agent connecting lands on the dialog\'s heading', async () => {
    let seen = { now: '2026-11-14T12:00:00Z', today: '20261114', pairing: { generation: 1, locked: false, door: 'local' }, connections: [] };
    const { answers } = living({ local_door: DOOR_ON }, { 'GET /app/agents/api/pairing': () => seen });
    const p = await boot(env, '/app/agents/', { answers });
    await keyPress(p, p.q('.sh [data-action="connect"]'));
    await keyPress(p, p.q('[role="dialog"] [data-agent="claude-code"]'));
    await keyPress(p, p.find('[role="dialog"] button', 'make a pairing code'));
    lands(p, p.q('[role="dialog"] [data-action="new-code"]'), 'make a code: "make a new code"');
    seen = { ...seen, pairing: null, connections: [{ ...CLAUDE, key: 'oauth:new', id: 'new', name: 'New agent', created_at: '2026-11-14T12:01:00Z', paired_at: '2026-11-14T12:01:00Z' }] };
    p.clock.advance(2000);
    await settle();
    assert.ok(p.q('[data-connect-phase="connected"]'), 'the agent connected');
    lands(p, p.q('[role="dialog"] h2'), 'the dialog\'s heading');
    assert.ok(p.doc.activeElement.textContent.includes('is connected'), 'which says so');
  });

  await test('option_of sub-options (body -> womens_health, screen_text -> screenshots) hide and disable when parent is unchecked and omit disabled children on save', async () => {
    let saved = null;
    const withBody = connection('oauth', 'g-body', 'Coach', 'local', {
      permission: { read: { categories: ['transcripts', 'body', 'womens_health'], scope: { kind: 'whole_journal' } } },
    });
    const withoutBody = connection('oauth', 'g-nobody', 'Reader', 'local', {
      permission: { read: { categories: ['transcripts'], scope: { kind: 'whole_journal' } } },
    });
    const { answers } = living({ local_door: DOOR_ON, connections: [withBody, withoutBody] }, {
      'PUT /app/agents/api/connections/oauth/g-body/permission': (_box, _u, opts) => { saved = JSON.parse(opts.body); return { ok: true }; },
    });
    const p = await boot(env, '/app/agents/', { answers });
    // Connection without body starts with womens_health hidden & disabled.
    await keyPress(p, p.q('[data-connection="oauth:g-nobody"]'));
    const hiddenRow = p.q('label[data-option-of="body"]');
    const hiddenBox = hiddenRow.querySelector('input[name="category"]');
    assert.ok(hiddenRow.classList.contains('hidden'), 'womens_health starts hidden when body is off');
    assert.ok(hiddenBox.disabled, 'womens_health starts disabled when body is off');

    // Turning body on reveals and enables womens_health (still unchecked by default).
    const bodyBox0 = p.q('input[name="category"][value="body"]');
    bodyBox0.checked = true;
    p.doc.dispatch(bodyBox0, { type: 'change' });
    assert.ok(!hiddenRow.classList.contains('hidden'), 'womens_health shows when body turns on');
    assert.ok(!hiddenBox.disabled, 'womens_health enables when body turns on');
    assert.ok(!hiddenBox.checked, 'womens_health remains unchecked until explicitly chosen');

    // Connection with body + womens_health: unchecking body hides/disables womens_health and drops it from PUT payload.
    await keyPress(p, p.q('[data-route="home"]'));
    await leavePicks(p);
    await keyPress(p, p.q('[data-connection="oauth:g-body"]'));
    const row = p.q('label[data-option-of="body"]');
    const whBox = row.querySelector('input[name="category"]');
    const bodyBox = p.q('input[name="category"][value="body"]');
    assert.ok(!row.classList.contains('hidden') && !whBox.disabled && whBox.checked, 'womens_health shown and checked with body');
    bodyBox.checked = false;
    p.doc.dispatch(bodyBox, { type: 'change' });
    assert.ok(row.classList.contains('hidden') && whBox.disabled, 'unchecking body hides and disables womens_health');
    await keyPress(p, p.q('[data-save-permission="oauth:g-body"]'));
    assert.ok(saved && Array.isArray(saved.categories), 'permission save ran');
    assert.ok(!saved.categories.includes('body') && !saved.categories.includes('womens_health'), `orphaned womens_health omitted: ${JSON.stringify(saved.categories)}`);
  });

  await test('transcripts -> audio_media sub-option stays unchecked by default and hides/disables when transcripts is unchecked', async () => {
    let saved = null;
    const withAudio = connection('oauth', 'g-audio', 'Listener', 'local', {
      permission: { read: { categories: ['transcripts', 'audio_media', 'entities'], scope: { kind: 'whole_journal' } } },
    });
    const withoutAudio = connection('oauth', 'g-tx', 'Reader', 'local', {
      permission: { read: { categories: ['transcripts'], scope: { kind: 'whole_journal' } } },
    });
    const { answers } = living({ local_door: DOOR_ON, connections: [withAudio, withoutAudio] }, {
      'PUT /app/agents/api/connections/oauth/g-audio/permission': (_box, _u, opts) => { saved = JSON.parse(opts.body); return { ok: true }; },
    });
    const p = await boot(env, '/app/agents/', { answers });
    // Transcripts-only connection shows audio_media enabled and unchecked.
    await keyPress(p, p.q('[data-connection="oauth:g-tx"]'));
    const txAudioRow = p.q('label[data-option-of="transcripts"]');
    const txAudioBox = txAudioRow.querySelector('input[name="category"]');
    assert.ok(!txAudioRow.classList.contains('hidden'), 'audio_media shows when transcripts is on');
    assert.ok(!txAudioBox.disabled, 'audio_media is enabled when transcripts is on');
    assert.ok(!txAudioBox.checked, 'audio_media stays unchecked for transcripts-only grants');

    // Unchecking transcripts hides/disables audio_media and drops it from PUT payload.
    await keyPress(p, p.q('[data-route="home"]'));
    await keyPress(p, p.q('[data-connection="oauth:g-audio"]'));
    const audioRow = p.q('label[data-option-of="transcripts"]');
    const audioBox = audioRow.querySelector('input[name="category"]');
    const txBox = p.q('input[name="category"][value="transcripts"]');
    assert.ok(!audioRow.classList.contains('hidden') && !audioBox.disabled && audioBox.checked, 'audio_media shown and checked with transcripts');
    txBox.checked = false;
    p.doc.dispatch(txBox, { type: 'change' });
    assert.ok(audioRow.classList.contains('hidden') && audioBox.disabled, 'unchecking transcripts hides and disables audio_media');
    await keyPress(p, p.q('[data-save-permission="oauth:g-audio"]'));
    assert.ok(saved && Array.isArray(saved.categories), 'permission save ran');
    assert.ok(!saved.categories.includes('transcripts') && !saved.categories.includes('audio_media'), `orphaned audio_media omitted: ${JSON.stringify(saved.categories)}`);
  });

  await test('copy-chip copies clean 8-char code without mutating .copy-code, reverts button after 2.5s, and handles clipboard failure safely', async () => {
    let copied = [];
    let failWrite = false;
    const { answers } = living({ local_door: DOOR_ON }, {
      'GET /app/agents/api/pairing': () => ({ now: '2026-11-14T12:00:00Z', today: '20261114', pairing: null, connections: [] }),
    });
    const p = await boot(env, '/app/agents/', { answers });
    p.context.navigator.clipboard = {
      writeText: async (text) => {
        if (failWrite) throw new Error('denied');
        copied.push(text);
      },
    };
    const baselineTimers = p.clock.live();
    await keyPress(p, p.q('.sh [data-action="connect"]'));
    await keyPress(p, p.q('[role="dialog"] [data-agent="claude-code"]'));
    assert.strictEqual(p.q('.copy-code')?.textContent, 'LABO NLY1', 'spaced code rendered after auto-mint');
    const chip = p.q('[data-copy-chip="LABONLY1"]');
    const copyBtn = p.q('[data-copy-code]');
    assert.ok(chip && copyBtn, 'chip button and copy button both render');
    p.press(chip);
    await settle();
    assert.deepStrictEqual(copied, ['LABONLY1'], 'copies raw unspaced 8-char code');
    assert.strictEqual(p.q('.copy-code')?.textContent, 'LABO NLY1', 'chip text stays intact after copy');
    assert.strictEqual(copyBtn.textContent, 'copied', 'sibling copy button confirms copy');
    p.clock.advance(2500);
    await settle();
    assert.strictEqual(copyBtn.textContent, 'copy', 'copy button reverts after 2.5s');

    // Clipboard failure and missing clipboard API never claim copied and never throw unhandled rejection.
    failWrite = true;
    p.press(chip);
    await settle();
    assert.strictEqual(copyBtn.textContent, 'copy', 'failed clipboard leaves copy label unchanged');
    p.context.navigator.clipboard = undefined;
    p.press(chip);
    await settle();
    assert.strictEqual(copyBtn.textContent, 'copy', 'missing clipboard leaves copy label unchanged');

    // Closing the dialog while mounted returns live timers to baseline (no leaked watch or expiry interval).
    await keyPress(p, p.q('[role="dialog"] [data-close-modal]'));
    assert.strictEqual(p.clock.live(), baselineTimers, 'closing modal clears watch and countdown timers');
  });

  await test('relative expiry countdown uses server now (immune to host clock skew), ticks in place without stealing focus, and handles remote own-minimized persistence and focus landing', async () => {
    const serverNowMs = Date.parse('2026-11-14T12:00:00Z');
    let elapsedMs = 0;
    const seen = {
      now: '2026-11-14T12:00:00Z',
      today: '20261114',
      pairing: null,
      connections: [],
    };
    const { box, answers } = living({ viewer_on_journal_computer: false, local_door: DOOR_ON, lan_door: LAN_ON, enabled: true, status: 'on', owner_state: { address: 'abcd1234.solstone.me', status: 'on' } }, {
      'GET /app/agents/api/pairing': () => ({ ...seen, now: new Date(serverNowMs + elapsedMs).toISOString() }),
      'POST /app/agents/api/pairing': () => {
        seen.pairing = { generation: 1, locked: false, door: 'relay', expires_at: '2026-11-14T12:10:00Z' };
        return { code: 'LABONLY1', expires_at: '2026-11-14T12:10:00Z', now: '2026-11-14T12:00:00Z', generation: 1, door: 'relay' };
      },
      'PUT /app/agents/api/lan-door': () => {
        box.st = { ...box.st, lan_door: { ...box.st.lan_door, enabled: false, listening: false, can_enable: false, reason: 'disabled' } };
        return { changed: true };
      },
    });
    const p = await boot(env, '/app/agents/', { answers });
    // Remote viewer starts with minimized your own disclosure closed; expanding persists across a 20s poll.
    const ownDet = p.q('[data-own-minimized]');
    assert.ok(ownDet && !ownDet.hasAttribute('open'), 'remote own disclosure starts collapsed');
    ownDet.open = true;
    ownDet.setAttribute('open', '');
    p.doc.dispatch(ownDet, { type: 'toggle' });
    p.clock.advance(20000);
    await settle();
    assert.ok(p.q('[data-own-minimized]')?.hasAttribute('open'), 'expanded remote own disclosure survives poll');

    // Turning off LAN door on a remote viewer whose switch disappears lands focus on [data-own-minimized] > summary.
    await keyPress(p, p.q('[data-action="lan-off"]'));
    await keyPress(p, p.q('[data-action="lan-door-off"]'));
    lands(p, p.q('[data-own-minimized] > summary'), 'remote lan-door-off lands focus on minimized summary');

    // Shift host Date.now() +2h ahead of server now: countdown must still read 10 min using server now.
    const origNow = p.context.Date.now;
    let mockNow = serverNowMs + 2 * 3600 * 1000;
    p.context.Date.now = () => mockNow;
    try {
      await keyPress(p, p.q('.sh [data-action="connect"]'));
      await keyPress(p, p.q('[role="dialog"] [data-agent="chatgpt"]'));
      const cd = p.q('[data-expiry-countdown]');
      assert.ok(cd && cd.textContent.includes('10 min'), `countdown starts at 10 min under +2h host skew (${cd?.textContent})`);
      const copyBtn = p.q('[data-copy-code]');
      copyBtn.focus();
      // Advance 9m 30s -> less than a minute, updating in place without stealing focus.
      elapsedMs = 9 * 60 * 1000 + 30 * 1000;
      mockNow += elapsedMs;
      p.clock.advance(15000);
      await settle();
      assert.ok(p.q('[data-expiry-countdown]')?.textContent.includes('less than a minute'), `under-minute text (${p.q('[data-expiry-countdown]')?.textContent})`);
      lands(p, copyBtn, 'in-place countdown tick keeps focus on copy button');
      // Advance past expiry -> shows expired copy.
      elapsedMs = 10 * 60 * 1000 + 5000;
      mockNow = serverNowMs + 2 * 3600 * 1000 + elapsedMs;
      p.clock.advance(15000);
      await settle();
      assert.ok(p.q('[data-expiry-countdown]')?.textContent.includes('expired'), `expired text (${p.q('[data-expiry-countdown]')?.textContent})`);
    } finally {
      p.context.Date.now = origNow;
    }
  });

  await test('closing the connect dialog while auto-mint is in flight drops the late response and leaks no watch or countdown timer', async () => {
    const { answers } = living({ local_door: DOOR_ON }, {
      'GET /app/agents/api/pairing': () => ({ now: '2026-11-14T12:00:00Z', today: '20261114', pairing: null, connections: [] }),
    });
    const p = await boot(env, '/app/agents/', { answers });
    const baselineTimers = p.clock.live();
    p.holds.push((call) => call.method === 'POST' && call.url === '/app/agents/api/pairing');
    await keyPress(p, p.q('.sh [data-action="connect"]'));
    p.press(p.q('[role="dialog"] [data-agent="claude-code"]'));
    await settle();
    assert.ok(p.q('[data-minting-code]'), 'shows in-flight making-a-code status while POST is held');
    assert.ok(p.q('[data-action="new-code"]') === null, 'no duplicate new-code button while auto-mint is in flight');
    const heldPost = p.calls.find((c) => c.method === 'POST' && c.url === '/app/agents/api/pairing' && !c.settled);
    assert.ok(heldPost, 'POST /api/pairing is held in flight');
    await keyPress(p, p.q('[role="dialog"] [data-close-modal]'));
    heldPost.answer({ code: 'LATECODE', expires_at: '2026-11-14T12:10:00Z', now: '2026-11-14T12:00:00Z', generation: 9, door: 'local' });
    await settle();
    assert.ok(p.q('.modal') === null, 'late auto-mint response does not reopen dialog');
    assert.strictEqual(p.clock.live(), baselineTimers, 'late auto-mint response starts no watch or countdown timer');
  });

  await test('permission editor uses all-facets checkbox, quick presets, and grouped sensitivity sections', async () => {
    let saved = null;
    const { answers } = living({
      local_door: DOOR_ON,
      facets: [{ id: 'f1', name: 'work', title: 'Work', color: '#3B82F6' }],
    }, {
      'PUT /app/agents/api/connections/oauth/g1/permission': (_box, _u, opts) => { saved = JSON.parse(opts.body); return { ok: true }; },
    });
    const p = await boot(env, '/app/agents/', { answers });
    await goTo(p, 'oauth:g1');
    assert.strictEqual(p.qa('.perm-group-head').length, 2, 'renders everyday and sensitive group headings');
    const allFacets = p.byId('all-facets');
    const facetField = p.byId('facet-field');
    assert.ok(allFacets && allFacets.checked, 'all facets starts checked');
    assert.ok(facetField.classList.contains('hidden'), 'individual facets stay hidden while all facets is checked');

    // Uncheck all facets -> reveals facet list and saves facet-scoped payload.
    allFacets.checked = false;
    p.doc.dispatch(allFacets, { type: 'change' });
    assert.ok(!facetField.classList.contains('hidden'), 'facet list reveals when all facets is unchecked');
    const workFacet = p.q('input[name="facet"][value="work"]');
    workFacet.checked = true;

    // Quick preset "everything" checks sensitive kinds except explicitly selected kinds.
    p.press(p.q('[data-perm-preset="everything"]'));
    await settle();
    assert.ok(p.q('input[name="category"][value="body"]').checked, 'everything turns on body');
    assert.ok(p.q('input[name="category"][value="womens_health"]').checked, 'everything turns on cycle and pregnancy');
    assert.ok(!p.q('input[name="category"][value="home"]').checked);
    assert.ok(!p.q('input[name="category"][value="social"]').checked, 'everything leaves social media off');
    assert.ok(!p.byId('places-precision-field').classList.contains('hidden'), 'places precision reveals under everything');

    // Quick preset "everyday" resets back to everyday defaults and hides sensitive children.
    p.press(p.q('[data-perm-preset="everyday"]'));
    await settle();
    assert.ok(p.q('input[name="category"][value="calendar"]').checked, 'everyday includes calendar');
    assert.ok(!p.q('input[name="category"][value="body"]').checked, 'everyday turns off body');
    assert.ok(p.byId('places-precision-field').classList.contains('hidden'), 'places precision hides under everyday');

    await keyPress(p, p.q('[data-save-permission="oauth:g1"]'));
    assert.strictEqual(saved?.scope, 'facets', 'unchecked all facets saves facet scope');
    assert.deepStrictEqual(saved?.facets, ['work'], 'saves selected facet');
    assert.ok(saved.categories.includes('calendar') && !saved.categories.includes('body'), `everyday categories saved: ${JSON.stringify(saved.categories)}`);
  });

  await test('glows permission orders right after messages when registered, responds to presets and save, and stays absent when off', async () => {
    const i18n = journalContext({}).JournalI18n;
    const glowsLabel = i18n.render('journal.window.agents.permission.kind.glows.label');
    const glowsDesc = i18n.render('journal.window.agents.permission.kind.glows.description');

    // Negative twin (glow-dev OFF): default permissionKinds omits glows completely.
    {
      let savedOff = null;
      const { answers } = living({ local_door: DOOR_ON }, {
        'PUT /app/agents/api/connections/oauth/g1/permission': (_box, _u, opts) => { savedOff = JSON.parse(opts.body); return { ok: true }; },
      });
      const pOff = await boot(env, '/app/agents/', { answers });
      await goTo(pOff, 'oauth:g1');
      assert.ok(pOff.q('input[name="category"][value="glows"]') === null, 'glows checkbox absent when glow-dev is off');
      pOff.press(pOff.q('[data-perm-preset="everything"]'));
      await settle();
      await keyPress(pOff, pOff.q('[data-save-permission="oauth:g1"]'));
      assert.ok(!savedOff.categories.includes('glows'), 'everything preset omits glows when glow-dev is off');
    }

    // Positive case (glow-dev ON): permission_kinds includes messages + glows with catalog copy.
    const kindsWithGlows = [
      ...permissionKinds,
      {
        word: 'messages',
        label: i18n.render('journal.window.agents.permission.kind.messages.label'),
        description: i18n.render('journal.window.agents.permission.kind.messages.description'),
        checked_by_default: false,
        option_of: null,
        group: 'sensitive',
      },
      {
        word: 'glows',
        label: glowsLabel,
        description: glowsDesc,
        checked_by_default: false,
        option_of: null,
        group: 'sensitive',
      },
    ];
    let savedOn = null;
    const { answers } = living({
      local_door: DOOR_ON,
      permission_kinds: kindsWithGlows,
      connections: [{
        kind: 'oauth',
        id: 'g1',
        key: 'oauth:g1',
        name: 'Claude',
        door: 'local',
        created_at: '2026-09-24T12:00:00Z',
        permission: { read: { scope: { kind: 'whole_journal' }, categories: ['transcripts', 'glows'] } },
        requests_this_week: 1,
        last_request_at: null,
        activity_complete: true,
      }],
    }, {
      'PUT /app/agents/api/connections/oauth/g1/permission': (_box, _u, opts) => { savedOn = JSON.parse(opts.body); return { ok: true }; },
    });
    const p = await boot(env, '/app/agents/', { answers });
    // permissionLine() renders the localized catalog label for glows.
    assert.ok(p.q('[data-connection="oauth:g1"]').textContent.includes(glowsLabel), 'permission summary prints localized glows label');
    await goTo(p, 'oauth:g1');

    // Ordering inside the sensitive group places glows right after messages and before screen_text.
    const sensitiveGroup = p.qa('.kind-checks')[1];
    assert.ok(sensitiveGroup, 'sensitive kind-checks group present');
    const orderedWords = sensitiveGroup.querySelectorAll('input[name="category"]').map((el) => el.value);
    const msgIdx = orderedWords.indexOf('messages');
    const glowIdx = orderedWords.indexOf('glows');
    const screenIdx = orderedWords.indexOf('screen_text');
    assert.ok(msgIdx >= 0 && glowIdx === msgIdx + 1 && screenIdx > glowIdx, `sensitive order: ${JSON.stringify(orderedWords)}`);

    // Preset "everyday" unchecks glows; Save transmits updated categories without glows.
    p.press(p.q('[data-perm-preset="everyday"]'));
    await settle();
    assert.strictEqual(p.q('input[name="category"][value="glows"]').checked, false, 'everyday unchecks glows');
    await keyPress(p, p.q('[data-save-permission="oauth:g1"]'));
    assert.ok(!savedOn.categories.includes('glows'), 'save after everyday omits glows');

    // Reopen connection if save returned home; preset "everything" checks glows and Save includes it.
    if (!p.q('[data-perm-preset="everything"]')) await goTo(p, 'oauth:g1');
    p.press(p.q('[data-perm-preset="everything"]'));
    await settle();
    assert.strictEqual(p.q('input[name="category"][value="glows"]').checked, true, 'everything checks glows');
    await keyPress(p, p.q('[data-save-permission="oauth:g1"]'));
    assert.ok(savedOn.categories.includes('glows'), 'save after everything includes glows');
  });

  await test('subview routes push hash history so browser back returns to agents home, and permission summary folds audio and screenshots as nouns', async () => {
    const withMedia = connection('oauth', 'g-media', 'Reader', 'local', {
      permission: { read: { categories: ['transcripts', 'audio_media', 'screen_text', 'screenshots'], scope: { kind: 'whole_journal' } } },
    });
    const { answers } = living({ local_door: DOOR_ON, connections: [withMedia] }, {
      'GET /app/agents/api/activity': () => ({ items: [], next_cursor: null, total: 0 }),
    });
    const p = await boot(env, '/app/agents/', { answers });
    const summaryText = p.q('[data-connection="oauth:g-media"]').textContent;
    assert.ok(summaryText.includes('transcripts (with audio)'), `folds audio_media into transcripts: ${summaryText}`);
    assert.ok(summaryText.includes('screen text (with screenshots)'), `folds screenshots into screen text: ${summaryText}`);
    assert.ok(!summaryText.includes('read all of your journal: transcripts, include audio'), 'never outputs verb phrase in summary');
    await keyPress(p, p.q('[data-connection="oauth:g-media"]'));
    assert.strictEqual(p.context.location.hash, '#agent/oauth/g-media', 'agent subview updates hash');
    assert.ok(!p.main.textContent.includes('transcripts (with audio)'), 'its own page leaves what it can see to the checkboxes');

    // Browser back from agent subview returns to agents home.
    p.context.history.back();
    await settle();
    assert.strictEqual(p.context.location.hash, '', 'back clears subview hash');
    assert.ok(p.q('[data-connection="oauth:g-media"]'), 'agents home is restored on back');

    // Open activity log, then browser back returns to agents home.
    await keyPress(p, p.q('[data-route="activity"]'));
    assert.strictEqual(p.context.location.hash, '#activity', 'activity subview updates hash');
    p.context.history.back();
    await settle();
    assert.ok(p.q('[data-connection="oauth:g-media"]'), 'back from activity returns to agents home');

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
    for (const opens of ['[data-connection="oauth:g-media"]', '[data-route="activity"]']) {
      await keyPress(p, p.q(opens));
      await keyPress(p, p.q('[data-route="home"]'));
      assert.strictEqual(p.context.location.hash, '', opens);
      assert.deepStrictEqual(told.splice(0), ['push,true,false', 'push,false,true'], opens);
    }
  });

  await test('tiles is a single separate permission checkbox, presets check it, tiles-only never widens, and unreadable omits tiles on save', async () => {
    const tilesSummary = journalContext({}).JournalI18n.renderEnglish('journal.window.agents.tiles.permission.summary');
    const nothingText = journalContext({}).JournalI18n.renderEnglish('journal.window.agents.window.explanation.nothing.until.you.choose');
    const tilesUnreadable = journalContext({}).JournalI18n.renderEnglish('journal.window.agents.tiles.permission.unreadable');
    const accessLabel = journalContext({}).JournalI18n.renderEnglish('journal.window.agents.visible.text.access');

    const saved = [];
    const conns = [
      connection('bearer', 'b-none', 'Fresh Key', 'local', { permission: null, tiles: false, pending_tile_suggestions: 0 }),
      connection('bearer', 'b-tiles', 'Tiles Only', 'local', { permission: null, tiles: true, pending_tile_suggestions: 0 }),
      connection('oauth', 'o-both', 'Both Agent', 'local', {
        permission: { read: { categories: ['transcripts'], scope: { kind: 'whole_journal' } } },
        tiles: true,
        pending_tile_suggestions: 1,
      }),
      connection('oauth', 'o-unreadable', 'Unreadable Agent', 'local', {
        permission: { read: { categories: ['transcripts'], scope: { kind: 'whole_journal' } } },
        tiles: null,
        pending_tile_suggestions: 0,
      }),
    ];
    const { answers } = living({ local_door: DOOR_ON, tiles_enabled: true, connections: conns }, {
      'PUT /app/agents/api/connections/bearer/b-tiles/permission': (_b, _u, opts) => { saved.push(['b-tiles', JSON.parse(opts.body)]); return { ok: true }; },
      'PUT /app/agents/api/connections/oauth/o-both/permission': (_b, _u, opts) => { saved.push(['o-both', JSON.parse(opts.body)]); return { ok: true }; },
      'PUT /app/agents/api/connections/oauth/o-unreadable/permission': (_b, _u, opts) => { saved.push(['o-unreadable', JSON.parse(opts.body)]); return { ok: true }; },
      'PUT /app/agents/api/connections/bearer/b-none/permission': (_b, _u, opts) => { saved.push(['b-none', JSON.parse(opts.body)]); return { ok: true }; },
    });
    const p = await boot(env, '/app/agents/', { answers });

    // 1. List summaries: nothing-until-you-choose ONLY when neither read nor tiles is granted.
    const rowNone = p.q('[data-connection="bearer:b-none"]');
    const rowTiles = p.q('[data-connection="bearer:b-tiles"]');
    const rowBoth = p.q('[data-connection="oauth:o-both"]');
    assert.ok(rowNone.textContent.includes(nothingText), `fresh key summary: ${rowNone.textContent}`);
    assert.ok(!rowNone.textContent.includes(tilesSummary), 'fresh key omits tiles summary');
    assert.ok(rowTiles.textContent.includes(tilesSummary), `tiles-only summary: ${rowTiles.textContent}`);
    assert.ok(!rowTiles.textContent.includes(nothingText), 'tiles-only does not say nothing until you choose');
    assert.ok(rowBoth.textContent.includes(tilesSummary), `both summary includes tiles: ${rowBoth.textContent}`);

    // 2. Fresh key details: tiles checkbox starts unchecked, outside .kind-checks, no switch, no suggestions card.
    await goTo(p, 'bearer:b-none');
    assert.ok(p.q('[data-tiles-permission-group]'), 'tiles permission group rendered');
    assert.ok(p.q('[data-tile-suggestions-switch]') === null, 'old switch removed');
    assert.ok(p.q('[data-tile-suggestions-card]') === null, 'suggestions card hidden when 0 pending');
    const freshTiles = p.q('input[name="tiles"]');
    assert.strictEqual(freshTiles.checked, false, 'fresh key tiles starts unchecked');
    assert.strictEqual(p.qa('.kind-checks input[name="tiles"]').length, 0, 'tiles checkbox is outside journal kind-checks');
    // Preset everyday checks tiles; save transmits tiles: true.
    p.press(p.q('[data-perm-preset="everyday"]'));
    await settle();
    assert.strictEqual(p.q('input[name="tiles"]').checked, true, 'everyday checks tiles');
    await keyPress(p, p.q('[data-save-permission="bearer:b-none"]'));
    assert.strictEqual(saved.at(-1)[0], 'b-none');
    assert.strictEqual(saved.at(-1)[1].tiles, true);

    // 3. Tiles-only details: picker leaves ALL journal category checkboxes unchecked (never silently widens).
    await goTo(p, 'bearer:b-tiles');
    const checkedCats = p.qa('input[name="category"]').filter((el) => el.checked);
    assert.strictEqual(checkedCats.length, 0, `tiles-only leaves all categories unchecked: ${checkedCats.map((e) => e.value)}`);
    const tilesBox = p.q('input[name="tiles"]');
    assert.strictEqual(tilesBox.checked, true, 'tiles-only checks tiles box');
    // Unchecking tiles and saving sends categories: [], tiles: false.
    tilesBox.checked = false;
    await keyPress(p, p.q('[data-save-permission="bearer:b-tiles"]'));
    assert.strictEqual(saved.at(-1)[0], 'b-tiles');
    assert.deepStrictEqual(saved.at(-1)[1].categories, []);
    assert.strictEqual(saved.at(-1)[1].tiles, false);

    // 4. Both + 1 pending suggestion: suggestions card renders without switch; everything preset checks tiles.
    await goTo(p, 'oauth:o-both');
    assert.ok(p.q('[data-tile-suggestions-card]'), 'suggestions card renders when pending > 0');
    assert.ok(p.q('[data-tile-suggestions-switch]') === null, 'suggestions card has no switch');
    p.q('input[name="tiles"]').checked = false;
    p.press(p.q('[data-perm-preset="everything"]'));
    await settle();
    assert.strictEqual(p.q('input[name="tiles"]').checked, true, 'everything checks tiles');
    await keyPress(p, p.q('[data-save-permission="oauth:o-both"]'));
    assert.strictEqual(saved.at(-1)[1].tiles, true);

    // 5. Unreadable tiles (null): checkbox disabled, shows unreadable description, omitted from PUT payload on save.
    await goTo(p, 'oauth:o-unreadable');
    const unreadBox = p.q('input[name="tiles"]');
    assert.strictEqual(unreadBox.disabled, true, 'unreadable tiles checkbox is disabled');
    assert.strictEqual(unreadBox.checked, false, 'unreadable tiles checkbox is unchecked');
    assert.ok(p.q('[data-tiles-permission-group]').textContent.includes(tilesUnreadable), 'unreadable description shown');
    await keyPress(p, p.q('[data-save-permission="oauth:o-unreadable"]'));
    assert.strictEqual(saved.at(-1)[0], 'o-unreadable');
    assert.strictEqual('tiles' in saved.at(-1)[1], false, 'unreadable tiles omitted from PUT payload');

    // 6. When tiles_enabled is false, all tiles controls and summary fragments are hidden.
    const { answers: offAnswers } = living({ local_door: DOOR_ON, tiles_enabled: false, connections: [
      connection('bearer', 'b-off', 'No Tiles Build', 'local', { permission: null, tiles: true, pending_tile_suggestions: 3 }),
    ] });
    const pOff = await boot(env, '/app/agents/', { answers: offAnswers });
    assert.ok(pOff.q('[data-connection="bearer:b-off"]').textContent.includes(nothingText), 'off build ignores tiles in summary');
    assert.ok(!pOff.q('[data-connection="bearer:b-off"]').textContent.includes(tilesSummary));
    await goTo(pOff, 'bearer:b-off');
    assert.ok(pOff.q('[data-tiles-permission-group]') === null);
    assert.ok(pOff.q('input[name="tiles"]') === null);
    assert.ok(pOff.q('[data-tile-suggestions-card]') === null);
    assert.ok(accessLabel.length > 0);
  });

  // ---- changes whose reply is lost

  const said = (p, id, values) => p.window.JournalI18n.render(id, values);
  const unsettled = (p, state = 'unconfirmed') => p.window.SolWrites.unsettledText(state);
  const told = (p) => p.notices.map((notice) => notice.message || notice.title);
  // What the owner has been told and is still on the page.
  const standing = (p) => p.notices.filter((notice) => !notice.gone).map((notice) => notice.message);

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
  const ADDRESS_ME = 'abcd1234.solstone.me';

  // A journal that keeps what it is told, and counts how often it was changed.
  function keeping(start = {}) {
    const access = (id) => ({ connection: id, schema: 1, generation: 1, evaluation: 'enforce', read: { categories: ['transcripts', 'notes'], scope: { kind: 'whole_journal' } } });
    const j = {
      me: false, address: ADDRESS_ME, status: null, operation: null, local: true, lan: false, byo: null, sme: null, notices: [], tiles: false,
      agents: [CLAUDE, PAUSED, KEY].map((row) => ({ ...row, permission: access(row.key) })),
      memories: [MEMORY, SECOND], trash: [], activity: [ENTRY], code: null, generation: 4, accounts: 1,
      ending: 'ok', commits: 0, changes: [], ...start,
    };
    const status = () => j.status || (j.me ? 'on' : 'off');
    const state = () => agentsState({
      enabled: j.me, status: status(), owner_state: j.address ? { address: j.address, status: status() } : null,
      local_door: { ...DOOR_ON, enabled: j.local, listening: j.local }, lan_door: j.lan ? LAN_ON : LAN_OFF,
      connections: j.agents, replay_notices: j.notices, pairing: j.code, sme_account: j.sme, tiles_enabled: j.tiles,
      facets: [{ id: 'f1', name: 'work', title: 'work' }, { id: 'f2', name: 'home', title: 'home' }],
      ...(j.byo ? { byo: j.byo } : {}),
    });
    const agent = (path) => { const [kind, id] = path.split('/').slice(5, 7).map(decodeURIComponent); return j.agents.find((row) => row.kind === kind && row.id === id); };
    const set = (path, fields) => { j.agents = j.agents.map((row) => (row === agent(path) ? { ...row, ...fields } : row)); };
    const byo = (fields) => { j.byo = { ...j.byo, ...fields }; return state(); };
    const base = journal({
      'GET /app/agents/api/state': state,
      'GET /app/agents/api/enable': () => ({ operation: j.operation }),
      'GET /app/agents/api/pairing': () => ({ now: '2026-11-14T12:00:00Z', today: '20261114', pairing: j.code, connections: j.agents.filter((row) => row.kind === 'oauth') }),
      'POST /app/agents/api/byo/dns-check': () => j.dns || {},
      'GET /app/agents/api/byo/relay/commands': { setup: 'echo setup', remove: 'echo remove' },
      'GET /app/agents/api/memories': () => j.summary || { agents: [{ source: SOURCE, count: 1, label: 'Claude', latest_at: '2026-11-01T12:00:00Z' }], complete: true },
      'GET /app/agents/api/activity': (url) => (j.requests ? j.requests(url) : { entries: j.activity, counts: { served: j.activity.length }, examination_complete: true }),
      'GET /app/settings/api/trash': () => ({
        items: j.trash.map(({ day, stream, segment }) => ({ id: 'trash-1', kind: 'memory', day, stream, segment, trashed_at: '2026-11-14T12:00:00Z', erase_at: '2026-11-21T12:00:00Z' })),
      }),
      [`GET /app/agents/api/memories/${SOURCE}`]: (u) => {
        const before = [u.searchParams.get('before_day'), u.searchParams.get('before_segment')];
        const under = (row) => before[0] === null || row.day < before[0] || (row.day === before[0] && row.segment < before[1]);
        const rows = j.memories.filter(under).sort((a, b) => (`${b.day}${b.segment}` < `${a.day}${a.segment}` ? -1 : 1));
        const page = rows.slice(0, j.pageSize || 30);
        const last = page.at(-1);
        return { memories: page, next: rows.length > page.length ? { day: last.day, segment: last.segment } : null, complete: true };
      },
    });
    const changes = [
      ['PUT', /\/api\/capability$/, (_path, body) => { j.me = body.enabled; return { enabled: j.me }; }],
      ['POST', /\/api\/enable$/, () => { j.operation = { phase: 'waiting', portal_url: 'https://services.example/consent' }; return { operation: j.operation }; }],
      ['PUT', /\/api\/local-door$/, (_path, body) => { j.local = body.enabled; return {}; }],
      ['PUT', /\/api\/lan-door$/, (_path, body) => { j.lan = body.enabled; return {}; }],
      ['PUT', /\/api\/byo$/, (_path, body) => byo(body.hostname ? { ...BYO, hostname: body.hostname.toLowerCase(), enabled: body.enabled, account_uri: null, next_action: 'register_account' } : { enabled: body.enabled })],
      ['DELETE', /\/api\/byo$/, () => { j.byo = { hostname: null, enabled: false }; return state(); }],
      ['PUT', /\/api\/byo\/relay$/, (_path, body) => byo({ relay: { ...body, state: 'connecting' } })],
      ['POST', /\/trust-again$/, () => { byo({ relay: { ...j.byo.relay, state: 'connected' } }); return { ok: true }; }],
      ['POST', /\/api\/byo\/account(\/replace)?$/, () => { j.accounts += 1; return byo({ account_uri: `https://acme.example.test/acct/${j.accounts}`, next_action: 'publish_caa', enabled: false }); }],
      ['POST', /\/account\/replace$/, () => { j.sme = { ...j.sme, replace_pending: true }; return state(); }],
      ['POST', /\/account\/notice\/dismiss$/, () => { j.sme = null; return {}; }],
      ['POST', /\/replay-notices\/[^/]+\/dismiss$/, (path) => { const id = path.split('/').at(-2); j.notices = j.notices.filter((row) => row.id !== id); return {}; }],
      ['PUT', /\/suggestions$/, (path, body) => { set(path, { suggestions_enabled: body.enabled }); return { enabled: body.enabled }; }],
      ['PUT', /\/pause$/, (path, body) => { set(path, { paused: body.paused ? { by: 'owner', since: '2026-11-14T12:00:00Z' } : null, paused_attempts: { count: 0, last_at: null } }); return { ok: true }; }],
      ['PUT', /\/permission$/, (path, body) => {
        const categories = [...body.categories];
        if (categories.includes('entities') && !categories.includes('profile_pics')) categories.push('no_profile_pics');
        if (categories.includes('places')) categories.push(`places_${body.places_precision || 'full'}`);
        const scope = body.scope === 'facets' ? { kind: 'facets', ids: body.facets.map((name) => ({ work: 'f1', home: 'f2' })[name]) } : { kind: 'whole_journal' };
        set(path, { permission: categories.length ? { ...agent(path).permission, read: { categories, scope } } : null, ...(body.tiles === undefined ? {} : { tiles: body.tiles }) });
        return { permission: agent(path).permission, tiles: agent(path).tiles };
      }],
      ['PATCH', /\/connections\/bearer\/[^/]+$/, (path, body) => { set(path, { name: body.name.replace(/ +/g, ' ').trim() }); return { name: body.name }; }],
      ['DELETE', /\/api\/connections\/[^/]+\/[^/]+$/, (path) => { const gone = agent(path); j.agents = j.agents.filter((row) => row !== gone); return null; }],
      ['POST', /\/api\/pairing$/, (_path, body) => {
        j.generation += 1;
        j.code = { expires_at: '2026-11-14T12:10:00Z', generation: j.generation, locked: false, door: body.door };
        return { code: `CODE000${j.generation}`, now: '2026-11-14T12:00:00Z', ...j.code };
      }],
      ['DELETE', /\/api\/segment\//, (path, body) => {
        const gone = j.memories.find((row) => row.segment === decodeURIComponent(path.split('/').at(-1)));
        j.memories = j.memories.filter((row) => row !== gone);
        if (body.erase) return { erased: true };
        j.trash.push(gone);
        return { trash: { id: 'trash-1', erase_at: '2026-11-21T12:00:00Z' } };
      }],
      ['POST', /\/trash\/recover$/, (_path, body) => { j.memories = [...j.memories, ...j.trash.splice(0)]; return { done: body.ids, failed: [] }; }],
    ];
    j.answers = (url, opts, call) => {
      const { pathname } = new URL(url, ORIGIN);
      const body = opts?.body ? JSON.parse(opts.body) : {};
      const hit = changes.find(([method, path]) => method === call.method && path.test(pathname));
      if (!hit) return base(url, opts);
      j.changes.push(call);
      const commit = () => { j.commits += 1; return hit[2](pathname, body); };
      const ending = typeof j.ending === 'function' ? j.ending : ENDINGS[j.ending];
      ending(call, commit);
      return undefined;
    };
    // Makes a change that is out, as the journal would once it gets to it.
    j.make = (call) => {
      const { pathname } = new URL(call.url, ORIGIN);
      j.commits += 1;
      return changes.find(([method, path]) => method === call.method && path.test(pathname))[2](pathname, call.body ? JSON.parse(call.body) : {});
    };
    return j;
  }

  async function keepingPage(start, address = '/app/agents/') {
    const j = keeping(start);
    const p = await boot(env, address, { answers: j.answers });
    return { p, j };
  }

  const LANE = (id) => async (p) => { p.press(p.q(`[data-lane="${id}"]`)); await settle(); };
  const act = (action) => (p) => p.press(p.qa(`[data-action="${action}"]`).at(-1));
  const agentPage = (key) => async (p) => { p.press(p.q(`[data-connection="${key}"]`)); await settle(); };
  // Each switch, by what a press on it does while it is on, and while it is off.
  const POWER = { 'solstone.me': ['me-off', 'turn-on'], network: ['lan-off', 'lan-on'], device: ['own-off', 'own-on'] };
  const power = (p, name) => POWER[name].map((action) => p.q(`[role="switch"][data-action="${action}"]`)).find(Boolean);
  const onOff = (p, name) => power(p, name)?.getAttribute('aria-checked');
  const dialogOpen = (p) => Boolean(p.q('.modal'));
  const listed = (p, key) => Boolean(p.q(`.ag-row[data-connection="${key}"]`));
  const asked = (selector) => (p) => { p.press(p.q(selector)); answerQuestion(p); };
  const tick = (p, word, on) => { const box = p.q(`input[name="category"][value="${word}"]`); box.checked = on; p.doc.dispatch(box, { type: 'change' }); };
  const ticked = (p, word) => Boolean(p.q(`input[name="category"][value="${word}"]`)?.checked);
  const place = (memory) => `${memory.day}/${memory.stream}/${memory.segment}`;
  const recoverIn = (p) => p.notices.flatMap((notice) => notice.buttons || []).filter((button) => button.label === said(p, 'journal.window.agents.trash.copy.recover.recover')).at(-1);

  // On an agent's page still, with what the journal lists for it told once.
  const stays = (p, name) => {
    const notices = p.notices.filter((notice) => !notice.gone && notice.title === name);
    return Boolean(p.q('[data-save-permission]')) && notices.length === 1 && notices[0].message !== unsettled(p);
  };

  // `done` is what the owner sees of a change that was made, `late` the same where
  // that came once the page couldn't tell, if it differs, and `typed` what has
  // to outlive a bad ending, and `about` whom a notice names once the owner
  // has gone somewhere else. `replyOnly`: no read can show that it was made.
  const CHANGES = {
    'solstone.me off': {
      start: { me: true }, before: async (p) => { await LANE('me')(p); p.press(power(p, 'solstone.me')); },
      act: act('turn-off'), done: (p) => onOff(p, 'solstone.me') === 'false' && !dialogOpen(p), repeatable: true,
    },
    'solstone.me on': {
      before: LANE('me'), act: act('turn-on'), done: (p) => onOff(p, 'solstone.me') === 'true', repeatable: true,
      refusal: ['agents_config_invalid', 409],
    },
    'solstone.me, asking for approval': {
      start: { address: null }, before: LANE('me'), act: act('turn-on'), done: (p) => Boolean(p.q('a[data-solstone-outside]')), follows: true,
    },
    'your network on': {
      before: (p) => p.press(power(p, 'network')), act: act('lan-door-on'), done: (p) => onOff(p, 'network') === 'true' && !dialogOpen(p), repeatable: true,
    },
    'your network off': {
      start: { lan: true }, before: (p) => p.press(power(p, 'network')), act: act('lan-door-off'), done: (p) => onOff(p, 'network') === 'false' && !dialogOpen(p), repeatable: true,
    },
    'this device on': { start: { local: false }, act: act('own-on'), done: (p) => onOff(p, 'device') === 'true', repeatable: true },
    'this device off': { before: (p) => p.press(power(p, 'device')), act: act('door-off'), done: (p) => onOff(p, 'device') === 'false' && !dialogOpen(p), repeatable: true },
    'disconnect an agent': {
      before: agentPage('oauth:g1'), act: asked('[data-revoke]'), done: (p) => Boolean(p.q('[data-agents-heading]')) && !listed(p, 'oauth:g1') && listed(p, 'oauth:g2'),
      about: CLAUDE.name, asks: true,
    },
    'revoke a key': {
      before: agentPage('bearer:k1'), act: asked('[data-revoke]'), done: (p) => Boolean(p.q('[data-agents-heading]')) && !listed(p, 'bearer:k1') && listed(p, 'oauth:g2'),
      about: KEY.name, asks: true,
    },
    'what an agent may see': {
      before: async (p) => { await agentPage('oauth:g1')(p); tick(p, 'places', true); tick(p, 'notes', false); },
      act: (p) => p.press(p.q('[data-save-permission]')),
      done: (p, j) => listed(p, 'oauth:g1') && j.agents[0].permission.read.categories.includes('places') && !j.agents[0].permission.read.categories.includes('notes'),
      late: (p, j) => stays(p, CLAUDE.name) && j.agents[0].permission.read.categories.includes('places'),
      typed: (p) => ticked(p, 'places') && !ticked(p, 'notes') && ticked(p, 'transcripts'), about: CLAUDE.name, repeatable: true,
      refusal: ['permission_conflict', 409],
    },
    'a key\'s name': {
      before: agentPage('bearer:k1'), act: (p) => { p.press(p.q('[data-rename]')); answerQuestion(p, 'my  script'); },
      done: (p) => listed(p, 'bearer:k1') && p.q('.ag-row[data-connection="bearer:k1"]').textContent.includes('my script'), about: KEY.name, repeatable: true,
      late: (p) => stays(p, 'my script') && p.q('h1').textContent.includes('my script'),
      refusal: ['connection_rename_unsupported', 409],
    },
    pause: {
      before: agentPage('oauth:g1'), act: (p) => p.press(p.q('[data-pause]')), done: (p) => Boolean(p.q('[data-paused="owner"]')), about: CLAUDE.name, repeatable: true,
      refusal: ['connection_store_unavailable', 503],
    },
    resume: { before: agentPage('oauth:g2'), act: (p) => p.press(p.q('[data-pause]')), done: (p) => !p.q('[data-paused]') && Boolean(p.q('[data-pause]')), about: PAUSED.name, repeatable: true },
    suggestions: {
      before: agentPage('oauth:g1'), act: (p) => p.press(p.q('[data-suggestions-switch]')), done: (p) => p.q('[data-suggestions-switch]')?.getAttribute('aria-checked') === 'false',
      about: CLAUDE.name, repeatable: true, refusal: ['not_found', 404],
    },
    'your domain on': { start: { byo: BYO }, before: LANE('byo'), act: act('byo-on'), done: (p) => Boolean(p.q('[data-action="byo-off"]')), repeatable: true, refusal: ['byo_transition_failed', 409] },
    'your domain off': { start: { byo: { ...BYO, enabled: true } }, before: LANE('byo'), act: act('byo-off'), done: (p) => Boolean(p.q('[data-action="byo-on"]')), repeatable: true, replyOnly: true },
    'your domain removed': {
      start: { byo: BYO }, before: LANE('byo'), act: asked('[data-action="byo-remove"]'), done: (p) => Boolean(p.q('[data-byo-removed]')) && !p.q('[data-action="byo-remove"]'),
      asks: true, refusal: ['byo_transition_failed', 409], replyOnly: true,
    },
    'your domain registered': {
      start: { byo: { ...BYO, account_uri: null, next_action: 'register_account' } }, before: LANE('byo'), act: act('byo-register'), done: (p) => Boolean(p.q('[data-byo-step="dns"]')),
      refusal: ['account_state_corrupt', 409],
    },
    'the certificate registration replaced': {
      start: { byo: { ...BYO, next_action: 'account_key_lost' } }, before: LANE('byo'), act: asked('[data-action="byo-replace"]'), done: (p) => !p.q('[data-action="byo-replace"]'),
      asks: true, refusal: ['account_dir_failed', 500],
    },
    'your server': {
      start: { byo: BYO }, before: async (p) => { await LANE('byo')(p); p.byId('byo-relay-address').value = '203.0.113.99'; p.byId('byo-relay-port').value = '2222'; },
      act: act('byo-relay-save'), done: (p, j) => j.byo.relay.address === '203.0.113.99' && p.byId('byo-relay-address').defaultValue === '203.0.113.99',
      typed: (p) => p.byId('byo-relay-address').value === '203.0.113.99' && p.byId('byo-relay-port').value === '2222', repeatable: true, refusal: ['byo_relay_mutation_failed', 409],
    },
    'the server trusted again': {
      start: { byo: { ...BYO, enabled: true, socket_listening: true, relay: { ...BYO.relay, state: 'host_key_changed' } } }, before: LANE('byo'), act: act('byo-relay-trust-again'),
      done: (p) => !p.q('[data-action="byo-relay-trust-again"]'),
    },
    'the address brought back': {
      start: { me: true, status: 'account_changed', sme: { replace_pending: false } }, before: LANE('me'), act: act('sme-account-replace'), done: (p) => !p.q('[data-action="sme-account-replace"]'),
    },
    'the notice of an address brought back': {
      start: { me: true, sme: { replaced: { address: ADDRESS_ME, replaced_at: '2026-11-13T12:00:00Z' } } }, act: act('dismiss-sme-replaced'), done: (p) => !p.q('[data-sme-replaced]'), repeatable: true,
    },
    'a replay notice': {
      start: { notices: [{ id: 'n1', name: 'Claude', door: 'local', dismissed: false }] }, act: act('dismiss-replay'), done: (p) => !p.q('[data-action="dismiss-replay"]'), repeatable: true,
    },
    'a memory moved to the trash': {
      before: agentPage('oauth:g1'), act: (p) => { p.press(p.q(`[data-memory-delete="${place(MEMORY)}"]`)); p.press(p.q('[data-memory-confirm]')); },
      done: (p) => Boolean(p.q('[data-memory-delete]')) && !p.q(`[data-memory-delete="${place(MEMORY)}"]`), refusal: ['segment_delete_held', 409],
    },
    'a memory erased': {
      before: agentPage('oauth:g1'), act: (p) => { p.press(p.q(`[data-memory-delete="${place(MEMORY)}"]`)); p.press(p.q('[data-memory-erase-step]')); p.press(p.q('[data-memory-erase]')); },
      done: (p) => Boolean(p.q('[data-memory-delete]')) && !p.q(`[data-memory-delete="${place(MEMORY)}"]`), refusal: ['segment_delete_held', 409],
    },
    'a memory recovered': {
      before: async (p) => { await agentPage('oauth:g1')(p); p.press(p.q(`[data-memory-delete="${place(MEMORY)}"]`)); p.press(p.q('[data-memory-confirm]')); await settle(); },
      made: 1, act: (p) => { void recoverIn(p).onClick(); }, done: (p) => Boolean(p.q(`[data-memory-delete="${place(MEMORY)}"]`)), quiet: true,
    },
  };

  const waits = (el) => el?.getAttribute('aria-disabled') === 'true';
  const stuck = (p) => p.main.querySelectorAll('[aria-busy="true"], [aria-disabled="true"]').length;
  async function pressed(change, ending) {
    const { p, j } = await keepingPage(change.start);
    await change.before?.(p, j);
    await settle();
    // What `before` did is behind it.
    j.changes.length = j.commits = 0;
    const quiet = stuck(p);
    j.ending = ending;
    change.act(p);
    await settle();
    return { p, j, busy: () => stuck(p) - quiet };
  }

  for (const [name, change] of Object.entries(CHANGES)) {
    await test(`${name}: made, and the reply lost, it ends as made, sent once`, async () => {
      for (const ending of ['ok', ...(change.replyOnly ? [] : AFTER_COMMIT)]) {
        const { p, j, busy } = await pressed(change, ending);
        await pass(p, 1000);
        assert.ok(j.changes.length === 1 && j.commits === 1, `${ending}: ${j.changes.length} sent, ${j.commits} made`);
        assert.ok(change.done(p, j), `${ending}: shown as made (says "${told(p)}")`);
        assert.ok(!told(p).includes(unsettled(p)) && !told(p).includes('later work failed'), `${ending}: and no doubt left (says "${told(p)}")`);
        assert.ok(busy() <= 0, `${ending}: nothing stays busy`);
      }
    });

    if (!change.replyOnly) await test(`${name}: made while the link goes, it is shown as made on the return`, async () => {
      const { p, j } = await pressed(change, (call, commit) => { commit(); call.window.setLink(true); call.fail(new TypeError('Failed to fetch')); });
      assert.ok(!change.done(p, j), 'not shown as made before anyone knows');
      p.setLink(false);
      await pass(p, 6000);
      assert.ok(j.changes.length === 1 && j.commits === 1, `${j.changes.length} sent, ${j.commits} made`);
      assert.ok(change.done(p, j), `shown as made (says "${told(p)}")`);
    });

    await test(`${name}: not made, and no answer, it says it can't tell and never shows it as made`, async () => {
      const { p, j, busy } = await pressed(change, 'never');
      await pass(p, 1000);
      assert.ok(j.changes.length === 1 && j.commits === 0, 'sent once');
      assert.ok(!change.done(p, j), 'not shown as made');
      assert.ok(told(p).at(-1) === unsettled(p), `the page says so (says "${told(p)}")`);
      assert.ok(busy() <= 0, 'and the control works at once');
      if (change.typed) assert.ok(change.typed(p), 'what was picked or typed stays');
      // The same press again.
      j.ending = 'ok';
      change.act(p);
      await settle();
      if (change.repeatable) {
        await pass(p, 1000);
        assert.ok(j.changes.length === 2 && j.commits === 1 && change.done(p, j), `it goes again and is made (${j.changes.length} sent, says "${told(p)}")`);
        return;
      }
      assert.ok(j.changes.length === 1, 'nothing goes again by itself');
      assert.ok(Boolean(p.q('.convey-question')), 'the owner is asked first');
      answerQuestion(p, null);
      await settle();
      assert.ok(j.changes.length === 1 && !change.done(p, j), 'and a no sends nothing');
    });

    await test(`${name}: made after the page gave up waiting, the late reply shows it`, async () => {
      const { p, j, busy } = await pressed(change, 'held');
      assert.ok(change.quiet || busy() > 0 || !p.q('.modal'), 'busy while it is out');
      await pass(p, 125000);
      assert.ok(j.changes.length === 1 && told(p).at(-1) === unsettled(p), `it says it can't tell (says "${told(p)}")`);
      const held = j.changes[0];
      held.answer(j.make(held));
      await pass(p, 1000);
      assert.ok((change.late || change.done)(p, j), `shown as made (says "${told(p)}")`);
    });

    await test(`${name}: an answer that access has ended is that, and nothing was removed or changed`, async () => {
      const { p, j } = await pressed(change, 'ended');
      assert.ok(j.changes.length === 1 && !change.done(p, j), 'not shown as made');
      assert.ok(told(p).at(-1) === 'journal says no', `the journal's own words (says "${told(p)}")`);
      assert.ok(p.reads('/api/shell').length === 1, 'and access is checked');
    });

    if (change.refusal) {
      await test(`${name}: a refusal shows the journal's reason`, async () => {
        const [reason, status] = change.refusal;
        const { p, j, busy } = await pressed(change, (call) => call.answer({ reason_code: reason, error: 'journal says no' }, status));
        assert.ok(j.changes.length === 1 && !change.done(p, j), 'sent once, and not shown as made');
        assert.ok(told(p).at(-1) === 'journal says no', `says "${told(p)}"`);
        assert.ok(busy() <= 0, 'nothing stays busy');
        if (change.typed) assert.ok(change.typed(p), 'what was picked or typed stays');
      });
    }

    if (change.about) {
      await test(`${name}: ending somewhere else, it leaves that page alone and names whom it was about`, async () => {
        for (const ending of ['commit-500', 'never']) {
          const { p, j } = await pressed(change, 'held');
          // Back to the list, with the change still out, and to another agent.
          p.press(p.q('[data-route="home"]'));
          await settle();
          const other = change.about === CLAUDE.name ? 'oauth:g2' : 'oauth:g1';
          await agentPage(other)(p);
          const heading = p.q('h1').textContent;
          const call = j.changes[0];
          ENDINGS[ending](call, () => j.make(call));
          await pass(p, 1000);
          assert.ok(p.q('h1').textContent === heading && p.window.location.hash === `#agent/${other.replace(':', '/')}`, `${ending}: the owner stays where they went (${p.q('h1').textContent})`);
          if (ending === 'never') assert.ok(p.notices.length === 1 && p.notices[0].title === change.about && p.notices[0].message === unsettled(p), `it says whom (${p.notices.map((notice) => notice.title)})`);
          else assert.ok(p.notices.length === 0, `nothing to tell (${told(p)})`);
        }
      });
    }
  }

  // ---- a code that only its own reply ever shows

  // The connect dialog with an agent picked, which asks for a code by itself.
  async function connecting(ending, start) {
    const { p, j } = await keepingPage(start);
    j.ending = ending;
    p.press(p.q('[data-action="connect"]'));
    await settle();
    p.press(p.q('[data-agent="codex"]'));
    await settle();
    return { p, j };
  }
  const codeShown = (p) => p.q('.copy-code')?.textContent.replace(/\s/g, '') || '';
  const openKind = (p) => p.q('[data-open-pairing]')?.getAttribute('data-open-pairing');
  const minting = (p) => Boolean(p.q('[data-minting-code]'));

  await test('a code whose reply is lost is asked for once: the page can\'t confirm it, and the dialog says one is open', async () => {
    for (const ending of AFTER_COMMIT) {
      const { p, j } = await connecting(ending);
      await pass(p, 1000);
      assert.ok(j.changes.length === 1 && j.commits === 1, `${ending}: ${j.changes.length} sent`);
      assert.ok(codeShown(p) === '' && !minting(p) && openKind(p) === 'same', `${ending}: it says a code is open (${openKind(p)})`);
      assert.ok(told(p).join() === unsettled(p), `${ending}: nothing claims it failed, or is ready (${told(p)})`);
      // Neither another agent, nor the dialog opened again, asks for a second one.
      p.press(p.q('[data-agent="claude-code"]') || p.q('[data-agent]'));
      await settle();
      p.press(p.q('button[data-close-modal]'));
      await settle();
      p.press(p.q('[data-action="connect"]'));
      await settle();
      p.press(p.q('[data-agent="codex"]'));
      await pass(p, 30000);
      assert.ok(j.changes.length === 1 && openKind(p) === 'same', `${ending}: still one (${j.changes.length})`);
      // The owner's own press does, and shows it.
      j.ending = 'ok';
      p.press(p.q('[data-action="new-code"]'));
      await settle();
      assert.ok(j.changes.length === 2 && codeShown(p) === `CODE000${j.generation}`, `${ending}: the new one is shown (${codeShown(p)})`);
    }
  });

  await test('a code nobody could confirm: the page says so, and only the owner\'s yes asks for another', async () => {
    const { p, j } = await connecting('never');
    await pass(p, 1000);
    assert.ok(j.changes.length === 1 && told(p).join() === unsettled(p), `says it can't tell (${told(p)})`);
    assert.ok(!minting(p) && Boolean(p.q('[data-action="new-code"]')), 'and the dialog works on');
    j.ending = 'ok';
    p.press(p.q('button[data-close-modal]'));
    await settle();
    p.press(p.q('[data-action="connect"]'));
    await settle();
    p.press(p.q('[data-agent="codex"]'));
    await settle();
    assert.ok(j.changes.length === 1 && !p.q('.convey-question'), 'picking an agent asks for none by itself');
    p.press(p.q('[data-action="new-code"]'));
    await settle();
    assert.ok(j.changes.length === 1 && Boolean(p.q('.convey-question')), 'the button asks the owner first');
    answerQuestion(p, null);
    await settle();
    assert.ok(j.changes.length === 1 && codeShown(p) === '', 'a no asks for none');
    p.press(p.q('[data-action="new-code"]'));
    await settle();
    answerQuestion(p);
    await settle();
    assert.ok(j.changes.length === 2 && codeShown(p) !== '', 'a yes asks for one, and shows it');
  });

  await test('a code that comes late is shown while its dialog is still open, and only then', async () => {
    for (const closed of [false, true]) {
      const { p, j } = await connecting('held');
      assert.ok(minting(p), 'the dialog says it is being made');
      await pass(p, 65000);
      assert.ok(!minting(p) && told(p).join() === unsettled(p), 'then that nobody can tell');
      if (closed) { p.press(p.q('button[data-close-modal]')); await settle(); }
      j.changes[0].answer(j.make(j.changes[0]));
      await settle();
      assert.ok(j.changes.length === 1 && codeShown(p) === (closed ? '' : 'CODE0005'), `${closed}: ${codeShown(p)}`);
      assert.ok(dialogOpen(p) !== closed, 'and no dialog opens by itself');
    }
  });

  await test('a code refused says why, one asked for as access ended says that, and one that can\'t be asked for was never sent', async () => {
    const refused = await connecting((call) => call.answer({ reason_code: 'pairing_create_failed', error: 'journal says no' }, 400));
    assert.ok(told(refused.p).join() === 'journal says no' && !minting(refused.p), told(refused.p).join());
    // The same code with a 500 is a write that went wrong, and can have made one.
    const broken = await connecting((call, commit) => { commit(); call.answer({ reason_code: 'pairing_create_failed', error: 'journal says no' }, 500); });
    assert.ok(told(broken.p).join() === unsettled(broken.p) && openKind(broken.p) === 'same', told(broken.p).join());
    const ended = await connecting('ended');
    assert.ok(told(ended.p).join() === 'journal says no' && ended.p.reads('/api/shell').length === 1, 'access is checked');
    const { p, j } = await keepingPage();
    p.press(p.q('[data-action="connect"]'));
    p.setLink(true);
    p.press(p.q('[data-agent="codex"]'));
    await pass(p, 6000);
    assert.ok(j.changes.length === 0 && told(p).join() === unsettled(p, 'not_sent') && !minting(p), `not sent (${told(p)})`);
  });

  await test('a late code for one way in is never shown for another', async () => {
    const { p, j } = await connecting('held', { lan: true });
    const ways = () => p.qa('[data-way]').map((node) => node.getAttribute('data-way'));
    await pass(p, 65000);
    const other = ways().find((way) => way !== JSON.parse(j.changes[0].body).door);
    assert.ok(Boolean(other), `there is another way (${ways()})`);
    p.press(p.q(`[data-way="${other}"]`));
    await settle();
    j.changes[0].answer(j.make(j.changes[0]));
    await settle();
    assert.ok(j.changes.length === 1 && dialogOpen(p) && codeShown(p) === '', `no code under the other way (${codeShown(p)})`);
  });

  // A browser can send one press twice, and each makes a code that ends the one before it.
  await test('a code that another one has replaced is never left, or shown, as one that works', async () => {
    const shown = await connecting('ok');
    assert.ok(codeShown(shown.p) === 'CODE0005');
    shown.j.make(shown.j.changes[0]);
    await pass(shown.p, 10000);
    assert.ok(codeShown(shown.p) === '' && shown.p.q('[data-connect-phase]')?.getAttribute('data-connect-phase') === 'replaced', 'the dialog says it was replaced');
    assert.ok(shown.j.changes.length === 1, 'and makes none by itself');
    // While the reply is out, the look at the code before it has seen that there is a newer one.
    const { p, j } = await connecting('ok');
    j.ending = 'held';
    p.press(p.q('[data-action="new-code"]'));
    await settle();
    const first = j.make(j.changes[1]);
    j.make(j.changes[1]);
    await pass(p, 10000);
    // Nothing the dialog asks from here on is answered.
    p.statuses.push([(call) => call.method === 'GET' && call.url === '/app/agents/api/pairing', 503]);
    j.changes[1].answer(first);
    await settle();
    assert.ok(codeShown(p) === '' && openKind(p) === 'same' && told(p).join() === unsettled(p), `nor is it shown when it comes (${codeShown(p)})`);
  });

  await test('a registration made again since is read while the owner is at its record', async () => {
    const { p, j } = await pressed(CHANGES['the certificate registration replaced'], 'ok');
    const record = '0 issue "example.test; accounturi=https://acme.example.test/acct/9"';
    j.byo = { ...j.byo, account_uri: 'https://acme.example.test/acct/9', caa_record: record };
    await pass(p, 21000);
    assert.ok(p.qa('.records code').some((node) => node.textContent === record), 'the page shows the one there is');
  });

  await test('a new code that nobody could confirm isn\'t taken for the one that was open before', async () => {
    const { p, j } = await connecting('ok');
    j.ending = 'never';
    p.press(p.q('[data-action="new-code"]'));
    await pass(p, 1000);
    assert.ok(j.changes.length === 2 && told(p).join() === unsettled(p), `it can't tell (${told(p)})`);
  });

  await test('a new code whose reply is lost takes the old one off the page, since it no longer works', async () => {
    const { p, j } = await connecting('ok');
    assert.ok(codeShown(p) === 'CODE0005');
    j.ending = 'commit-no-answer';
    p.press(p.q('[data-action="new-code"]'));
    await pass(p, 1000);
    assert.ok(j.changes.length === 2 && codeShown(p) === '' && openKind(p) === 'same', `no dead code is left (${codeShown(p)})`);
  });

  // ---- what a read or a redraw may not take away

  const noAnswer = (p, prefix, status = 503) => p.statuses.push([(call) => call.method === 'GET' && call.url.startsWith(prefix), status]);

  await test('a re-read with no answer leaves the page as it was, what was typed included, and the next one is taken', async () => {
    const { p, j } = await keepingPage({ byo: { ...BYO, enabled: true } });
    await LANE('byo')(p);
    p.byId('byo-relay-address').value = '198.51.100.7';
    noAnswer(p, '/app/agents/api/state');
    await pass(p, 30000);
    assert.ok(p.reads('/app/agents/api/state').length > 1, 'it was asked');
    assert.ok(Boolean(p.q('[data-action="byo-off"]')) && p.byId('byo-relay-address').value === '198.51.100.7', 'the page and the typing stay');
    p.statuses.length = 0;
    j.byo = { ...j.byo, enabled: false };
    await pass(p, 21000);
    assert.ok(Boolean(p.q('[data-action="byo-on"]')) && p.byId('byo-relay-address').value === '198.51.100.7', 'the next answer is drawn');
  });

  await test('an older state never takes the place of a newer one', async () => {
    const { p, j } = await keepingPage({ me: true, status: 'offline' });
    p.holds.push((call) => call.url === '/app/agents/api/state');
    p.clock.advance(20000);
    await settle();
    const older = p.calls.filter((call) => call.url === '/app/agents/api/state').at(-1);
    p.holds.length = 0;
    const before = agentsState({ connections: j.agents });
    p.press(power(p, 'device'));
    p.press(p.q('[data-action="door-off"]'));
    await settle();
    assert.ok(onOff(p, 'device') === 'false', 'the switch shows the change');
    older.answer(before);
    await settle();
    assert.ok(onOff(p, 'device') === 'false', 'and keeps showing it');
  });

  await test('a change that was made is shown as made when the read after it gets no answer', async () => {
    for (const name of ['solstone.me off', 'disconnect an agent', 'pause', 'suggestions', 'your domain off', 'a key\'s name']) {
      const change = CHANGES[name];
      const { p, j } = await keepingPage(change.start);
      await change.before(p, j);
      await settle();
      noAnswer(p, '/app/agents/api/state', 500);
      change.act(p);
      await pass(p, 6000);
      assert.ok(j.changes.length === 1 && change.done(p, j), `${name}: shown as made`);
      assert.ok(!told(p).includes(unsettled(p)), `${name}: no doubt (${told(p)})`);
    }
  });

  await test('a door turned off is shown as off only once the journal says it has closed', async () => {
    for (const [name, door, which] of [['your network off', 'lan_door', 'network'], ['this device off', 'local_door', 'device']]) {
      const change = CHANGES[name];
      // Saved, and the read after it has no answer.
      const { p, j } = await keepingPage(change.start);
      await change.before(p, j);
      await settle();
      noAnswer(p, '/app/agents/api/state', 500);
      change.act(p);
      await pass(p, 6000);
      assert.ok(j.changes.length === 1 && !dialogOpen(p) && onOff(p, which) === 'true', `${name}: not off on a guess`);
      assert.ok(told(p).join() === unsettled(p), `${name}: and it says it can't tell (${told(p)})`);
      p.statuses.length = 0;
      await pass(p, 21000);
      assert.ok(onOff(p, which) === 'false', `${name}: the next read shows it`);
      // Saved, and still open when the journal answers.
      for (const ending of ['ok', 'commit-no-answer']) {
        let open = true;
        const slow = keeping({ ...change.start, ending });
        const answers = (url, opts, call) => {
          const answer = slow.answers(url, opts, call);
          const off = answer?.[door] && !answer[door].enabled && open;
          return off ? { ...answer, [door]: door === 'lan_door' ? LAN_CLOSING : { ...answer[door], listening: true } } : answer;
        };
        const q = await boot(env, '/app/agents/', { answers });
        await change.before(q, slow);
        await settle();
        change.act(q);
        await pass(q, 1000);
        assert.ok(onOff(q, which) === 'true', `${name}, ${ending}: still open, and shown so`);
        for (const ms of [0, 21000]) {
          await pass(q, ms);
          assert.ok(standing(q).join() === unsettled(q), `${name}, ${ending}, ${ms}: and it says it can't tell (${standing(q)})`);
        }
        open = false;
        await pass(q, 21000);
        assert.ok(onOff(q, which) === 'false' && slow.changes.length === 1, `${name}, ${ending}: closed, once it has`);
        assert.ok(standing(q).length === 0, `${name}, ${ending}: and nothing is in doubt (${standing(q)})`);
      }
    }
  });

  await test('a door turned off twice while it closes is in doubt once, and no longer than that', async () => {
    for (const [name, door, which] of [['your network off', 'lan_door', 'network'], ['this device off', 'local_door', 'device']]) {
      const change = CHANGES[name];
      let open = true;
      const j = keeping(change.start);
      const answers = (url, opts, call) => {
        const answer = j.answers(url, opts, call);
        const off = answer?.[door] && !answer[door].enabled && open;
        return off ? { ...answer, [door]: door === 'lan_door' ? LAN_CLOSING : { ...answer[door], listening: true } } : answer;
      };
      const p = await boot(env, '/app/agents/', { answers });
      for (const press of [1, 2]) {
        await change.before(p, j);
        await settle();
        change.act(p);
        await pass(p, 1000);
        assert.ok(j.changes.length === press && standing(p).join() === unsettled(p), `${name}, press ${press}: it can't tell, once (${standing(p)})`);
      }
      open = false;
      await pass(p, 21000);
      assert.ok(onOff(p, which) === 'false' && standing(p).length === 0, `${name}: closed, and nothing is in doubt (${standing(p)})`);
    }
  });

  await test('a change in doubt that is pressed again and made is no longer in doubt', async () => {
    const again = async (p, change) => {
      change.act(p);
      await settle();
      if (p.q('.convey-question')) answerQuestion(p);
      await pass(p, 1000);
    };
    // The press that recovers a memory takes its own button away.
    for (const [name, change] of Object.entries(CHANGES).filter(([, one]) => !one.quiet)) {
      const { p, j } = await pressed(change, 'never');
      await pass(p, 1000);
      assert.ok(standing(p).join() === unsettled(p), `${name}: it can't tell (${standing(p)})`);
      j.ending = 'ok';
      await again(p, change);
      assert.ok(j.changes.length === 2 && j.commits === 1 && !standing(p).includes(unsettled(p)), `${name}: made, and nothing is in doubt (${standing(p)})`);
    }
    // Refused, it says nothing of the one before, which can still land.
    for (const name of ['pause', 'a memory moved to the trash']) {
      const change = CHANGES[name];
      const { p, j } = await pressed(change, 'never');
      await pass(p, 1000);
      j.ending = (call) => call.answer({ reason_code: change.refusal[0], error: 'journal says no' }, change.refusal[1]);
      await again(p, change);
      assert.ok(standing(p).join() === [unsettled(p), 'journal says no'].join(), `${name}: refused, with the first in doubt (${standing(p)})`);
      j.make(j.changes[0]);
      p.setLink(true);
      await pass(p, 1000);
      p.setLink(false);
      await pass(p, 3000);
      assert.ok(change.done(p) && !standing(p).includes(unsettled(p)), `${name}: until a read shows it (${standing(p)})`);
    }
  });

  await test('a memory\'s deletion is told once, by the reply that came late', async () => {
    for (const name of ['a memory moved to the trash', 'a memory erased']) {
      const { p, j } = await pressed(CHANGES[name], 'held');
      await pass(p, 125000);
      j.changes[0].answer(j.make(j.changes[0]));
      await pass(p, 1000);
      const now = () => p.notices.filter((notice) => !notice.gone).map((notice) => notice.title);
      const once = now();
      assert.ok(once.length === 1 && !told(p).slice(1).includes(unsettled(p)), `${name}: no longer in doubt (${once})`);
      p.setLink(true);
      await pass(p, 1000);
      p.setLink(false);
      await pass(p, 3000);
      assert.ok(now().join() === once.join(), `${name}: and the next list says nothing more (${now()})`);
    }
  });

  await test('ticks not saved yet outlive a redraw, and give way to a change of the journal\'s own', async () => {
    const { p, j } = await keepingPage();
    await agentPage('oauth:g1')(p);
    tick(p, 'places', true);
    tick(p, 'transcripts', false);
    p.q('input[name="places_precision"][value="approx"]') && (p.q('input[name="places_precision"][value="approx"]').checked = true);
    // Somebody took the notes away meanwhile.
    j.agents = j.agents.map((item) => (item.id === 'g1' ? { ...item, permission: { ...item.permission, read: { ...item.permission.read, categories: ['transcripts'] } } } : item));
    p.press(p.q('[data-suggestions-switch]'));
    await settle();
    assert.ok(p.q('[data-suggestions-switch]').getAttribute('aria-checked') === 'false', 'the page was drawn again');
    assert.ok(ticked(p, 'places') && !ticked(p, 'transcripts'), 'the owner\'s own ticks stay');
    assert.ok(!ticked(p, 'notes'), 'the journal\'s change shows');
    // Another agent's page starts from its own access.
    p.press(p.q('[data-route="home"]'));
    await leavePicks(p);
    await agentPage('oauth:g2')(p);
    assert.ok(!ticked(p, 'places') && ticked(p, 'transcripts'), 'and none of it is on another agent\'s page');
  });

  await test('a key\'s name asked for again starts from what was typed, and a name the journal can\'t take says so', async () => {
    const { p, j } = await pressed(CHANGES['a key\'s name'], 'never');
    await pass(p, 1000);
    p.press(p.q('[data-rename]'));
    assert.ok(p.q('.convey-question input').value === 'my  script', p.q('.convey-question input').value);
    j.ending = (call) => call.answer({ reason_code: 'connection_rename_failed', error: 'journal says no' }, 400);
    answerQuestion(p, 'what?');
    await settle();
    // The first name may still be saved, so the owner is asked before another goes.
    answerQuestion(p);
    await settle();
    assert.ok(told(p).at(-1) === 'journal says no', told(p).at(-1));
    // The same code for a name it could take can be a write that went wrong.
    p.press(p.q('[data-rename]'));
    answerQuestion(p, 'fine');
    await settle();
    assert.ok(told(p).at(-1) === unsettled(p), told(p).at(-1));
  });

  // Whether what a notice says of an agent is what its row says.
  const onRow = async (p, key, name) => {
    const message = p.notices.filter((notice) => !notice.gone && notice.title === name).at(-1)?.message;
    p.press(p.q('[data-route="home"]'));
    await settle();
    return Boolean(message) && p.q(`.ag-row[data-connection="${key}"]`).textContent.includes(message);
  };

  await test('what is said of access found saved later is what the list of agents says', async () => {
    const { p, j } = await pressed(CHANGES['what an agent may see'], 'held');
    await pass(p, 65000);
    j.changes[0].answer(j.make(j.changes[0]));
    await pass(p, 1000);
    assert.ok(ticked(p, 'places') && !ticked(p, 'notes'), 'untouched, the page stays too');
    assert.ok(await onRow(p, 'oauth:g1', CLAUDE.name), `(${standing(p)})`);
  });

  await test('the same access saved again, found saved from the press before, says so and stays', async () => {
    const { p, j } = await pressed(CHANGES['what an agent may see'], 'never');
    await pass(p, 1000);
    j.make(j.changes[0]);
    p.press(p.q('[data-save-permission]'));
    await pass(p, 1000);
    assert.ok(j.changes.length === 1 && stays(p, CLAUDE.name), `nothing more is sent (${j.changes.length}, says "${standing(p)}")`);
  });

  await test('picks for the next visit to an agent\'s page come from the journal alone', async () => {
    const { p, j } = await pressed(CHANGES['what an agent may see'], 'never');
    await pass(p, 1000);
    p.press(p.q('[data-route="home"]'));
    await leavePicks(p);
    await agentPage('oauth:g1')(p);
    assert.ok(!ticked(p, 'places') && ticked(p, 'notes'), 'what the journal lists');
    j.make(j.changes[0]);
    p.setLink(true);
    await pass(p, 1000);
    p.setLink(false);
    await pass(p, 3000);
    assert.ok(ticked(p, 'places') && !ticked(p, 'notes'), 'and what it lists now');
  });

  await test('an older change stays in doubt while the next one never went', async () => {
    const { p, j } = await pressed(CHANGES['what an agent may see'], 'never');
    await pass(p, 1000);
    assert.ok(standing(p).join() === unsettled(p));
    tick(p, 'transcripts', false);
    p.setLink(true);
    p.press(p.q('[data-save-permission]'));
    await pass(p, 1000);
    assert.ok(j.changes.length === 1 && standing(p).at(-1) === unsettled(p, 'not_sent'), `not sent (${standing(p)})`);
    j.make(j.changes[0]);
    p.setLink(false);
    await pass(p, 3000);
    assert.ok(!standing(p).includes(unsettled(p)) && standing(p).includes(unsettled(p, 'not_sent')), `the first is shown as made, the second still as not sent (${standing(p)})`);
    assert.ok(!p.window.sessionStorage.getItem('solstone.openWrites'), 'and nothing is left open');
  });

  await test('a memory\'s deletion stays in doubt while the next one never went', async () => {
    const { p, j } = await pressed(CHANGES['a memory moved to the trash'], 'never');
    await pass(p, 1000);
    const doubt = () => p.notices.filter((notice) => !notice.gone).length;
    assert.ok(doubt() === 1);
    p.setLink(true);
    CHANGES['a memory erased'].act(p);
    await pass(p, 1000);
    assert.ok(j.changes.length === 1 && doubt() === 2, `not sent (${standing(p)})`);
    j.make(j.changes[0]);
    p.setLink(false);
    await pass(p, 3000);
    const now = p.notices.filter((notice) => !notice.gone);
    assert.ok(CHANGES['a memory erased'].done(p) && p.notices[0].gone && Boolean(recoverIn(p)) && now.length === 2, `the first is shown as made (${now.map((notice) => notice.title)})`);
  });

  await test('a refusal is told also to an owner who left while it was read back', async () => {
    for (const made of [false, true]) {
      const { p, j } = await pressed(CHANGES['what an agent may see'], 'held');
      p.holds.push((call) => call.url === '/app/agents/api/state');
      j.changes[0].answer({ reason_code: 'permission_facets_invalid', error: 'journal says no' }, 400);
      await settle();
      p.leave();
      p.holds.length = 0;
      // The refusal can be for a second copy of one that was made.
      if (made) j.make(j.changes[0]);
      p.calls.filter((call) => call.url === '/app/agents/api/state' && !call.settled).forEach((call) => call.answer(j.answers(call.url, {}, call)));
      await pass(p, 1000);
      assert.ok(told(p).join() === (made ? '' : 'journal says no'), `${made}: says "${told(p)}"`);
      if (!made) assert.ok(p.notices[0].title === CLAUDE.name, 'and whom it was about');
    }
  });

  await test('a code on the page goes once a newer one may have been made', async () => {
    for (const ending of ['commit-500', 'never', 'commit-no-answer']) {
      const { p, j } = await connecting('ok');
      const old = codeShown(p);
      assert.ok(old !== '');
      // Nothing can be read any more, either.
      j.ending = (call, commit) => { p.setLink(true); ENDINGS[ending](call, commit); };
      p.press(p.q('[data-action="new-code"]'));
      await pass(p, 70000);
      assert.ok(told(p).at(-1) === unsettled(p), `${ending}: it can't tell (${told(p)})`);
      const gone = () => codeShown(p) === '' && !p.q('[data-copy-code]') && !minting(p) && openKind(p) === 'same';
      assert.ok(gone(), `${ending}: the old one isn't shown, and one is said to be open (${codeShown(p)}, ${openKind(p)})`);
      p.setLink(false);
      await pass(p, 6000);
      assert.ok(gone() && j.changes.length === 2, `${ending}: nor on the return`);
    }
  });

  await test('a registration replaced with no word on the domain\'s door leaves the door in doubt', async () => {
    const change = { ...CHANGES['the certificate registration replaced'], start: { byo: { ...BYO, enabled: true, next_action: 'account_key_lost' } } };
    const off = (j) => { j.byo = { ...j.byo, enabled: false }; };
    const doubt = (p) => Boolean(p.q('[data-byo-unproved]')) && Boolean(p.q('[data-action="byo-off"]')) && !p.q('[data-action="byo-on"]');
    for (const [name, ending, open] of [
      ['cutover', (call, _commit, j) => { off(j); call.answer({ reason_code: 'byo_cutover_unconfirmed', error: 'journal says no' }, 503); }, true],
      ['no answer', (call, _commit, j) => { off(j); call.fail(new TypeError('Failed to fetch')); }, true],
      // These come only once the door has closed.
      ['registration', (call, _commit, j) => { off(j); call.answer({ reason_code: 'acme_registration_failed', error: 'journal says no' }, 500); }, false],
      ['made, no answer', (call, commit) => { commit(); call.fail(new TypeError('Failed to fetch')); }, false],
      // And this one before anything is done.
      ['refused', (call) => call.answer({ reason_code: 'byo_transition_failed', error: 'journal says no' }, 409), false],
    ]) {
      let kept;
      const { p, j } = await pressed({ ...change, before: async (q, journalNow) => { kept = journalNow; await change.before(q, journalNow); } }, (call, commit) => ending(call, commit, kept));
      await pass(p, 1000);
      assert.ok(j.changes.length === 1 && doubt(p) === open, `${name}: ${open ? 'it can\'t tell' : 'no doubt'} (says "${told(p)}")`);
      if (open) {
        j.ending = 'ok';
        p.press(p.q('[data-action="byo-off"]'));
        await pass(p, 1000);
      }
      assert.ok(!p.q('[data-byo-unproved]'), `${name}: nothing in doubt once the door has answered`);
      assert.ok(name !== 'refused' || Boolean(p.q('[data-action="byo-off"]')), `${name}: on, as before`);
    }
  });

  await test('a registration the page has seen change is not replaced by a press that waited', async () => {
    const change = CHANGES['the certificate registration replaced'];
    const { p, j } = await pressed(change, 'held');
    const other = async (number) => { j.byo = { ...j.byo, account_uri: `https://acme.example.test/acct/${number}` }; await pass(p, 21000); };
    // The owner comes back to it. Another window has replaced it, and lost that one too.
    p.leave();
    await p.arrive('/app/agents/');
    await LANE('byo')(p);
    await other(8);
    change.act(p);
    await settle();
    assert.ok(j.changes.length === 1, 'the second waits for the first');
    await other(9);
    j.ending = 'ok';
    j.changes[0].answer({ reason_code: 'byo_transition_failed', error: 'journal says no' }, 409);
    await pass(p, 1000);
    assert.ok(j.changes.length === 1 && told(p).includes(unsettled(p, 'not_sent')), `${j.changes.length} sent (says "${told(p)}")`);
    assert.ok(j.byo.account_uri.endsWith('/9'), 'and the journal keeps the one it has');
  });

  await test('an earlier answer never passes for the press just made, where no read could show it', async () => {
    // A key trusted again, and another one at the server since.
    const start = { byo: { ...BYO, enabled: true, relay: { ...BYO.relay, state: 'connecting' } } };
    const j = keeping({ ...start, ending: 'held' });
    const p = await boot(env, '/app/agents/', { answers: (url, opts, call) => (url.endsWith('/relay/check') ? { code: 'relay_host_key_changed' } : j.answers(url, opts, call)) });
    const warned = async () => { await LANE('byo')(p); p.press(p.q('[data-action="byo-relay-check"]')); await settle(); };
    const again = () => p.q('[data-action="byo-relay-trust-again"]');
    await warned();
    p.press(again());
    await pass(p, 65000);
    p.leave();
    j.changes[0].answer({ ok: true });
    await settle();
    await p.arrive('/app/agents/');
    await warned();
    p.notices.length = 0;
    j.ending = 'ok';
    p.press(again());
    await pass(p, 1000);
    assert.ok(j.changes.length === 1 && Boolean(again()), 'nothing was sent, and the warning stays');
    assert.ok(told(p).join() === unsettled(p, 'not_sent'), `says "${told(p)}"`);
    p.press(again());
    await pass(p, 1000);
    assert.ok(j.changes.length === 2 && !again(), 'the next press sends it');

    // The domain removed, and set up again from another window since.
    const remove = CHANGES['your domain removed'];
    const { p: q, j: k } = await pressed(remove, 'held');
    await pass(q, 65000);
    q.leave();
    k.changes[0].answer(k.make(k.changes[0]));
    await settle();
    k.byo = { ...BYO, enabled: true };
    await q.arrive('/app/agents/');
    await LANE('byo')(q);
    q.notices.length = 0;
    k.ending = 'ok';
    remove.act(q);
    await pass(q, 1000);
    assert.ok(k.changes.length === 1 && Boolean(q.q('[data-action="byo-remove"]')) && !q.q('[data-byo-removed]'), 'nothing was sent, and it is still listed');
    assert.ok(told(q).join() === unsettled(q, 'not_sent'), `says "${told(q)}"`);
    remove.act(q);
    await pass(q, 1000);
    assert.ok(k.changes.length === 2 && remove.done(q, k), 'the next press removes it');
  });

  await test('memories already read stay while nothing answers, with the way to older ones', async () => {
    const { p } = await keepingPage({ pageSize: 1, memories: [MEMORY, SECOND, { ...SECOND, segment: '080000_1' }] });
    await agentPage('oauth:g1')(p);
    p.press(p.q('[data-memories]'));
    await settle();
    const rows = () => p.qa('[data-memory-delete]').length;
    p.press(p.q('[data-memories-older]'));
    await settle();
    assert.ok(rows() === 2, `two are read (${rows()})`);
    noAnswer(p, '/app/agents/api/memories');
    p.press(p.q('[data-memories-older]'));
    await pass(p, 6000);
    assert.ok(rows() === 2 && Boolean(p.q('[data-memories-failed]')) && Boolean(p.q('[data-memories-older]')), `they stay, and it says the rest couldn't be read (${rows()})`);
    p.statuses.length = 0;
    p.press(p.q('[data-memories-retry]'));
    await settle();
    assert.ok(rows() === 3 && !p.q('[data-memories-failed]'), `trying again goes on from there (${rows()})`);
    // The count on the agent's row stays as well.
    p.press(p.q('.sol-parent'));
    await settle();
    p.press(p.q('[data-route="home"]'));
    await settle();
    const drawn = p.q('.ag-row[data-connection="oauth:g1"]').textContent;
    noAnswer(p, '/app/agents/api/memories');
    await agentPage('oauth:g1')(p);
    await pass(p, 6000);
    assert.ok(p.qa('[data-memory-delete]').length > 0 && !p.q('[data-memories-failed]'), 'its memories stay on its page');
    p.press(p.q('[data-route="home"]'));
    await pass(p, 6000);
    assert.ok(p.q('.ag-row[data-connection="oauth:g1"]').textContent === drawn, 'and its count');
  });

  await test('a link to one memory stops looking when older ones can\'t be read, and doesn\'t say it is gone', async () => {
    const j = keeping({ pageSize: 1 });
    const answers = (url, opts, call) => (url.includes('before_day') ? undefined : j.answers(url, opts, call));
    const p = makePage(env, `/app/agents/#memories/${SOURCE}/${SECOND.day}/${SECOND.segment}`, { answers });
    p.loadScript();
    p.place();
    p.view = p.window.SolViews.mount('agents', {});
    await settle();
    for (let i = 0; i < 4; i += 1) {
      p.calls.filter((call) => call.url.includes('before_day') && !call.settled).forEach((call) => call.answer({ error: 'no' }, 500));
      await settle();
    }
    assert.ok(p.reads(`/app/agents/api/memories/${SOURCE}?before_day`).length === 1, 'asked once');
    assert.ok(Boolean(p.q('[data-memories-failed]')) && !p.q('[data-memory-gone]'), 'it says the rest couldn\'t be read');
  });

  // ---- where the owner is

  await test('activity that answers after the owner went elsewhere, or asked for other activity, is dropped', async () => {
    const { p } = await keepingPage();
    p.holds.push((call) => call.url.startsWith('/app/agents/api/activity'));
    p.press(p.q('[data-route="activity"]'));
    await settle();
    await agentPage('oauth:g2')(p);
    const heading = p.q('h1').textContent;
    p.calls.at(-1).answer({ entries: [ENTRY], counts: {} });
    p.calls.filter((call) => call.url.startsWith('/app/agents/api/activity')).forEach((call) => call.answer({ entries: [ENTRY], counts: {} }));
    await settle();
    assert.ok(p.q('h1').textContent === heading && p.window.location.hash === '#agent/oauth/g2', `${p.q('h1').textContent}`);
  });

  await test('an agent the journal no longer lists has no page left, and a change to it says so', async () => {
    const { p, j } = await keepingPage();
    await agentPage('oauth:g1')(p);
    j.agents = j.agents.filter((item) => item.id !== 'g1');
    j.ending = (call) => call.answer({ reason_code: 'connection_not_found', error: 'journal says no' }, 404);
    p.press(p.q('[data-pause]'));
    await settle();
    assert.ok(told(p).join() === 'journal says no' && Boolean(p.q('[data-agents-heading]')) && !listed(p, 'oauth:g1'), 'the list without it is shown');
  });

  await test('a pause is never shown as lifted because the journal can\'t read what it keeps', async () => {
    const held = (item) => ({ ...item, paused: null, permission: { ...item.permission, evaluation: 'hold' } });
    for (const seen of [
      (j) => ({ ...agentsState({ connections: j.agents.map((item) => ({ ...item, paused: null })) }), agent_state_unreadable: true }),
      (j) => agentsState({ connections: j.agents.map(held) }),
    ]) {
      const { p, j } = await keepingPage();
      await agentPage('oauth:g2')(p);
      j.ending = 'commit-500';
      p.holds.push((call) => call.url === '/app/agents/api/state');
      p.press(p.q('[data-pause]'));
      await settle();
      p.calls.filter((call) => call.url === '/app/agents/api/state' && !call.settled).forEach((call) => call.answer(seen(j)));
      await settle();
      assert.ok(told(p).at(-1) === unsettled(p), `it can't tell (${told(p)})`);
    }
  });

  await test('a removal nobody could confirm is settled by the next list without the agent', async () => {
    const { p, j } = await pressed({ ...CHANGES['disconnect an agent'], start: { me: true, status: 'offline' } }, 'never');
    await pass(p, 1000);
    const marks = () => p.window.sessionStorage.getItem('solstone.openWrites');
    assert.ok(marks() !== null && listed(p, 'oauth:g1') === false, 'it is open, on the agent\'s own page');
    p.press(p.q('[data-route="home"]'));
    await settle();
    assert.ok(listed(p, 'oauth:g1'), 'still listed, since the journal lists it');
    j.agents = j.agents.filter((item) => item.id !== 'g1');
    await pass(p, 21000);
    assert.ok(!listed(p, 'oauth:g1') && marks() === null, `gone from the list, and settled (${marks()})`);
  });

  // ---- the owner's own domain, in steps

  await test('a domain\'s address and its registration are two changes, and the second waits for the first', async () => {
    const start = { byo: { hostname: null, enabled: false, relay: null, next_action: 'set_hostname' } };
    const typed = async (ending) => {
      const { p, j } = await keepingPage(start);
      await LANE('byo')(p);
      if (p.q('[data-action="byo-setup"]')) { p.press(p.q('[data-action="byo-setup"]')); await settle(); }
      p.byId('byo-hostname').value = 'Journal.example.test';
      j.ending = ending;
      p.press(p.q('[data-action="byo-save"]'));
      await pass(p, 1000);
      return { p, j };
    };
    const lost = await typed('never');
    assert.ok(lost.j.changes.length === 1 && told(lost.p).join() === unsettled(lost.p), `the first alone (${lost.j.changes.length})`);
    assert.ok(lost.p.byId('byo-hostname').value === 'Journal.example.test', 'the name stays');
    const done = await typed('commit-no-answer');
    assert.ok(done.j.changes.length === 2, `both, once each (${done.j.changes.length})`);
    const half = await typed((call, commit) => (call.method === 'PUT' ? call.answer(commit()) : call.answer({ reason_code: 'key_generation_failed', error: 'journal says no' }, 500)));
    assert.ok(told(half.p).join() === 'journal says no' && Boolean(half.p.q('[data-action="byo-remove"]')), 'the address is saved, and the page says what isn\'t');
    half.j.ending = 'ok';
    half.p.press(half.p.q('[data-action="byo-register"]'));
    await settle();
    assert.ok(half.j.changes.length === 3 && half.j.changes[2].url === '/app/agents/api/byo/account' && Boolean(half.p.q('[data-byo-step="dns"]')), 'the rest goes on from there');
  });

  await test('the undo of a domain turned off says how it ended, also from another view', async () => {
    for (const away of [false, true]) {
      for (const [ending, words] of [
        ['commit-500', (p) => ''],
        ['never', (p) => unsettled(p)],
        [(call) => call.answer({ reason_code: 'byo_transition_failed', error: 'journal says no' }, 409), () => 'journal says no'],
      ]) {
        const { p, j } = await keepingPage({ byo: { ...BYO, enabled: true } });
        await LANE('byo')(p);
        p.press(p.q('[data-action="byo-off"]'));
        await settle();
        const undo = p.notices.at(-1).buttons[0];
        p.notices.length = 0;
        if (away) p.leave();
        j.ending = ending;
        undo.onClick();
        await pass(p, 2000);
        assert.ok(j.changes.length === 2 && told(p).join() === words(p), `${away}: says "${told(p)}"`);
        assert.ok(j.byo.enabled === (ending === 'commit-500'));
        if (!away) assert.ok(Boolean(p.q('[data-action="byo-off"]')) === j.byo.enabled, 'and the page shows what the journal has');
      }
    }
  });

  await test('a turn-on that is running already is shown, not called a failure', async () => {
    const { p, j } = await keepingPage({ address: null });
    await LANE('me')(p);
    j.operation = { phase: 'waiting', portal_url: 'https://services.example/consent' };
    j.ending = (call) => call.answer({ reason_code: 'service_busy', error: 'journal says no' }, 503);
    act('turn-on')(p);
    await settle();
    assert.ok(Boolean(p.q('a[data-solstone-outside]')) && p.notices.length === 0 && p.opened.length === 0, `the way on is shown (${told(p)})`);
  });

  await test('the way to approval opens by itself for the press alone, never for a late answer', async () => {
    const change = CHANGES['solstone.me, asking for approval'];
    const quick = await pressed(change, 'ok');
    assert.ok(quick.p.opened.length === 1, 'the press opens it');
    const { p, j } = await pressed(change, 'held');
    await pass(p, 65000);
    j.changes[0].answer(j.make(j.changes[0]));
    await settle();
    assert.ok(change.done(p) && p.opened.length === 0, 'late, the page only shows it');
  });

  await test('a refused turn-off can have called off a waiting approval, so it isn\'t told as nothing changed', async () => {
    const { p, j } = await pressed(CHANGES['solstone.me off'], (call) => call.answer({ reason_code: 'agents_config_invalid', error: 'journal says no' }, 409));
    assert.ok(j.changes.length === 1 && told(p).join() === unsettled(p) && onOff(p, 'solstone.me') === 'true', `it can't tell (${told(p)})`);
  });

  await test('a domain turned off or removed is shown so only on the journal\'s own word that its door has closed', async () => {
    for (const name of ['your domain off', 'your domain removed']) {
      for (const ending of ['commit-no-answer', (call, commit) => { commit(); call.answer({ reason_code: 'byo_cutover_unconfirmed', error: 'journal says no' }, 503); }]) {
        const change = { ...CHANGES[name], start: { byo: { ...BYO, enabled: true } } };
        const { p, j, busy } = await pressed(change, ending);
        await pass(p, 1000);
        assert.ok(j.changes.length === 1 && j.commits === 1 && told(p).join() === unsettled(p), `${name}: it can't tell (says "${told(p)}")`);
        const control = name === 'your domain off' ? 'byo-off' : 'byo-remove';
        const open = () => !change.done(p, j) && Boolean(p.q(`[data-action="${control}"]`)) && Boolean(p.q('[data-byo-unproved]')) && p.q('[data-lane="byo"]').textContent.includes(said(p, 'journal.window.agents.status.needs.attention'));
        assert.ok(open() && busy() <= 0, `${name}: nothing says that it has closed`);
        // No read shows it, nor does the view opened again.
        await pass(p, 21000);
        assert.ok(open(), `${name}: nor later`);
        p.leave();
        await p.arrive('/app/agents/');
        await LANE('byo')(p);
        assert.ok(open(), `${name}: nor on the way back`);
        p.notices.length = 0;
        j.ending = 'ok';
        change.act(p);
        await settle();
        if (p.q('.convey-question')) answerQuestion(p);
        await pass(p, 1000);
        assert.ok(j.changes.length === 2 && change.done(p, j) && !p.q('[data-byo-unproved]'), `${name}: asked again, it is (says "${told(p)}")`);
      }
    }
  });

  await test('a refused turn-off of the domain leaves no doubt about its door', async () => {
    const { p, j } = await pressed(CHANGES['your domain off'], (call) => call.answer({ reason_code: 'byo_transition_failed', error: 'journal says no' }, 409));
    assert.ok(told(p).join() === 'journal says no' && Boolean(p.q('[data-action="byo-off"]')) && !p.q('[data-byo-unproved]'), `it is on (says "${told(p)}")`);
    // Turned off from another window since.
    j.byo = { ...j.byo, enabled: false };
    await pass(p, 21000);
    assert.ok(Boolean(p.q('[data-action="byo-on"]')) && !p.q('[data-byo-unproved]'), 'and off is off');
  });

  await test('a registration is replaced only while it is the one the owner was asked about', async () => {
    const change = CHANGES['the certificate registration replaced'];
    const start = async (byo = {}) => {
      const { p, j } = await keepingPage({ byo: { ...change.start.byo, ...byo } });
      await LANE('byo')(p);
      p.press(p.q('[data-action="byo-replace"]'));
      return { p, j };
    };
    // Replaced from another window while the question was open.
    const other = await start();
    other.j.byo = { ...other.j.byo, account_uri: 'https://acme.example.test/acct/9', next_action: 'publish_caa' };
    other.j.ending = 'never';
    answerQuestion(other.p);
    await pass(other.p, 1000);
    assert.ok(other.j.changes.length === 0 && told(other.p).join() === unsettled(other.p, 'not_sent'), `${other.j.changes.length} sent (says "${told(other.p)}")`);
    assert.ok(change.done(other.p), 'and the page shows the one there is');
    // Nobody can say which one there is.
    const blind = await start();
    noAnswer(blind.p, '/app/agents/api/state');
    answerQuestion(blind.p);
    await pass(blind.p, 6000);
    assert.ok(blind.j.changes.length === 0 && told(blind.p).join() === unsettled(blind.p, 'not_sent'), `${blind.j.changes.length} sent (says "${told(blind.p)}")`);
    // The owner leaves while that is read.
    const gone = await start();
    gone.p.holds.push((call) => call.url === '/app/agents/api/state');
    answerQuestion(gone.p);
    await settle();
    gone.p.leave();
    gone.p.calls.filter((call) => call.url === '/app/agents/api/state' && !call.settled).forEach((call) => call.answer(agentsState({ byo: gone.j.byo })));
    await settle();
    assert.ok(gone.j.changes.length === 0 && told(gone.p).join() === unsettled(gone.p, 'not_sent'), `${gone.j.changes.length} sent (says "${told(gone.p)}")`);
  });

  await test('a registration or a code asked for much later is a new one, whatever became of the last', async () => {
    const replace = CHANGES['the certificate registration replaced'];
    const { p, j } = await pressed(replace, 'never');
    await pass(p, 1000);
    p.leave();
    j.make(j.changes[0]);
    j.byo = { ...j.byo, next_action: 'account_key_lost' };
    const second = j.byo.account_uri;
    j.ending = 'ok';
    await p.arrive('/app/agents/');
    await LANE('byo')(p);
    replace.act(p);
    await pass(p, 1000);
    assert.ok(j.changes.length === 2 && j.byo.account_uri !== second, `replaced again (${j.changes.length} sent)`);

    const code = await connecting('never');
    await pass(code.p, 1000);
    code.p.leave();
    code.j.make(code.j.changes[0]);
    code.j.ending = 'ok';
    await code.p.arrive('/app/agents/');
    code.p.press(code.p.q('[data-action="connect"]'));
    await settle();
    code.p.press(code.p.q('[data-agent="codex"]'));
    await settle();
    assert.ok(code.j.changes.length === 1 && openKind(code.p) === 'same', 'the page says one is open');
    code.p.press(code.p.q('[data-action="new-code"]'));
    await settle();
    assert.ok(code.j.changes.length === 2 && codeShown(code.p) === 'CODE0006', `the press makes one (${code.j.changes.length} sent, shows "${codeShown(code.p)}")`);
  });

  await test('a new code that never left the page says so, however the owner went on', async () => {
    for (const how of ['no answer', 'left', 'closed']) {
      const { p, j } = await connecting('ok');
      if (how === 'no answer') noAnswer(p, '/app/agents/api/pairing');
      else p.holds.push((call) => call.url === '/app/agents/api/pairing');
      p.press(p.q('[data-action="new-code"]'));
      await settle();
      if (how === 'left') p.leave();
      if (how === 'closed') p.press(p.q('button[data-close-modal]'));
      if (how !== 'no answer') {
        p.calls.filter((call) => call.url === '/app/agents/api/pairing' && !call.settled).forEach((call) => call.answer({ now: '2026-11-14T12:00:00Z', today: '20261114', pairing: j.code, connections: [] }));
      }
      await pass(p, 6000);
      assert.ok(j.changes.length === 1 && told(p).join() === unsettled(p, 'not_sent'), `${how}: ${j.changes.length} sent (says "${told(p)}")`);
      if (how === 'no answer') assert.ok(codeShown(p) === 'CODE0005', 'and the code that still works stays');
    }
  });

  await test('a code whose time runs out while nothing can be read is no longer shown as one that works', async () => {
    const { p, j } = await connecting('ok');
    p.setLink(true);
    await pass(p, 11 * 60000);
    assert.ok(codeShown(p) === '' && Boolean(p.q('[data-connect-phase="expired"]')) && Boolean(p.q('[data-action="new-code"]')), `it has expired (${codeShown(p)})`);
    // An agent that used it in time is still found.
    j.code = null;
    j.agents = [...j.agents, { ...CLAUDE, key: 'oauth:g9', id: 'g9', name: 'Codex', door: 'local', created_at: '2026-11-14T12:05:00Z', paired_at: '2026-11-14T12:05:00Z' }];
    p.setLink(false);
    await pass(p, 6000);
    assert.ok(Boolean(p.q('[data-connected-agent], [data-connect-phase="connected"]')), 'it shows as connected');
  });

  // As the shell covers the page and uncovers it.
  const cover = async (p) => {
    p.window.solDashboardLock = { covered: true };
    for (const type of ['sol-dashboard-locked', 'sol-dashboard-lock-engaged', 'sol-dashboard-pin-needed']) p.window.fire({ type });
    p.window.SolWrites.lock();
    await settle();
  };
  const uncover = async (p) => {
    p.window.solDashboardLock = { covered: false };
    p.window.fire({ type: 'sol-dashboard-unlocked' });
    await settle();
    await pass(p, 1);
  };

  // Work of more than one request, with the reads in it held up. `over`: the
  // lock has come and gone by the time they are answered.
  const lockedAmid = async (p, j, url, over) => {
    await cover(p);
    if (over) await uncover(p);
    p.holds.length = 0;
    const held = p.calls.filter((call) => call.method === 'GET' && call.url === url && !call.settled);
    assert.ok(held.length > 0, 'a read is out');
    held.forEach((call) => call.answer(j.answers(call.url, {}, call)));
    await pass(p, 1000);
    if (!over) await uncover(p);
    await pass(p, 5000);
  };
  const yes = async (p) => { await settle(); if (p.q('.convey-question')) answerQuestion(p); await pass(p, 1000); };

  await test('a code still being prepared at a lock is never asked for, and the button asks for one afterwards', async () => {
    const PAIRING = '/app/agents/api/pairing';
    // With one open already, only the button asks for another.
    const code = { expires_at: '2026-11-14T12:10:00Z', generation: 4, locked: false, door: 'local' };
    for (const [how, start, press] of [['an agent picked', {}, '[data-agent="codex"]'], ['a new code', { code }, '[data-action="new-code"]']]) {
      for (const over of [false, true]) {
        const said = `${how}, ${over ? 'over' : 'locked'}`;
        const { p, j } = start.code ? await connecting('ok', start) : await keepingPage();
        if (!start.code) p.press(p.q('[data-action="connect"]'));
        await settle();
        p.holds.push((call) => call.method === 'GET' && call.url === PAIRING);
        p.press(p.q(press));
        await settle();
        await lockedAmid(p, j, PAIRING, over);
        assert.ok(j.changes.length === 0, `${said}: nothing goes (${j.changes.length} sent)`);
        assert.ok(told(p).join() === unsettled(p, 'not_sent') && !minting(p), `${said}: and the page says so (${told(p)})`);
        p.press(p.q('[data-action="new-code"]'));
        await yes(p);
        assert.ok(j.changes.length === 1 && codeShown(p) === `CODE000${j.generation}`, `${said}: the next press makes one (${codeShown(p)})`);
      }
    }
  });

  await test('an address saved before a lock is not registered by itself after it', async () => {
    const STATE = '/app/agents/api/state';
    for (const over of [false, true]) {
      const said = over ? 'over' : 'locked';
      const { p, j } = await keepingPage({ byo: { hostname: null, enabled: false } });
      await LANE('byo')(p);
      if (p.q('[data-action="byo-setup"]')) { act('byo-setup')(p); await settle(); }
      p.byId('byo-hostname').value = 'jurnal.example.test';
      p.holds.push((call) => call.method === 'GET' && call.url === STATE);
      act('byo-save')(p);
      await settle();
      assert.ok(j.changes.length === 1 && j.byo.hostname === 'jurnal.example.test', `${said}: the address is saved`);
      await lockedAmid(p, j, STATE, over);
      assert.ok(j.changes.length === 1 && told(p).join() === unsettled(p, 'not_sent'), `${said}: nothing follows, and the page says so (${j.changes.length} sent, ${told(p)})`);
      const register = p.q('[data-action="byo-register"]');
      assert.ok(Boolean(register) && !waits(register), `${said}: the address is there, to be registered`);
      p.press(register);
      await yes(p);
      assert.ok(j.changes.length === 2 && Boolean(j.byo.account_uri), `${said}: which the next press does (${j.changes.length} sent)`);
    }
  });

  await test('a registration looked at before it is replaced is left alone by a lock', async () => {
    const STATE = '/app/agents/api/state';
    const change = CHANGES['the certificate registration replaced'];
    for (const over of [false, true]) {
      const said = over ? 'over' : 'locked';
      const { p, j } = await keepingPage(change.start);
      await change.before(p);
      p.holds.push((call) => call.method === 'GET' && call.url === STATE);
      change.act(p);
      await settle();
      await lockedAmid(p, j, STATE, over);
      assert.ok(j.changes.length === 0 && told(p).join() === unsettled(p, 'not_sent'), `${said}: nothing goes, and the page says so (${j.changes.length} sent, ${told(p)})`);
      change.act(p);
      await yes(p);
      assert.ok(j.changes.length === 1 && change.done(p), `${said}: the next press replaces it (${j.changes.length} sent)`);
    }
  });

  // The rest of a page the owner is still working on is theirs.
  const HOWS = {
    'a late reply': { ending: 'held', wait: 65000, then: async (p, j) => j.changes[0].answer(j.make(j.changes[0])) },
    'another press\'s read': { ending: 'never', wait: 1000, then: async (p, j) => { j.make(j.changes[0]); j.ending = 'ok'; p.press(p.q('[data-suggestions-switch]')); } },
    'a read on the return': { ending: 'never', wait: 1000, then: async (p, j) => { j.make(j.changes[0]); p.setLink(true); await pass(p, 1000); p.setLink(false); } },
    'a read after a lock': { ending: 'held', wait: 0, then: async (p, j) => { await cover(p); await uncover(p); j.make(j.changes[0]); await cover(p); await uncover(p); } },
    'its own reply, in time': { ending: 'held', wait: 0, then: async (p, j) => j.changes[0].answer(j.make(j.changes[0])) },
  };

  await test('access found saved later leaves the page, and what was picked since, as they are', async () => {
    for (const [how, { ending, wait, then }] of Object.entries(HOWS)) {
      const { p, j } = await keepingPage();
      await agentPage('oauth:g1')(p);
      tick(p, 'places', true);
      j.ending = ending;
      p.press(p.q('[data-save-permission]'));
      await pass(p, wait);
      // The owner thinks again: no places after all, and no transcripts.
      tick(p, 'places', false);
      tick(p, 'transcripts', false);
      await then(p, j);
      await pass(p, 1000);
      const given = () => j.agents.find((row) => row.id === 'g1').permission.read.categories;
      assert.ok(given().includes('places'), `${how}: it is saved`);
      assert.ok(Boolean(p.q('[data-save-permission]')) && p.window.location.hash.includes('g1'), `${how}: the page stays (${p.window.location.hash})`);
      assert.ok(!ticked(p, 'places') && !ticked(p, 'transcripts') && ticked(p, 'notes'), `${how}: with the last picks`);
      assert.ok(stays(p, CLAUDE.name) && !standing(p).includes(unsettled(p)), `${how}: and says what is saved (${standing(p)})`);
      j.ending = 'ok';
      const sent = j.changes.length;
      p.press(p.q('[data-save-permission]'));
      await settle();
      if (p.q('.convey-question')) answerQuestion(p);
      await pass(p, 1000);
      if (how === 'a read after a lock') {
        assert.ok(j.changes.length === sent, `${how}: its reply is still out, and nothing passes it`);
        await pass(p, 31000);
        assert.ok(j.changes.length === sent && standing(p).includes(unsettled(p, 'not_sent')), `${how}: nothing goes (${standing(p)})`);
        assert.ok(!ticked(p, 'places') && !ticked(p, 'transcripts') && ticked(p, 'notes'), `${how}: the last picks stay`);
        j.changes[0].answer({});
        await pass(p, 1000);
        assert.ok(j.changes.length === sent, `${how}: nor by itself`);
        p.press(p.q('[data-save-permission]'));
        await settle();
        if (p.q('.convey-question')) answerQuestion(p);
        await pass(p, 1000);
      }
      assert.ok(j.changes.length === sent + 1 && !given().includes('places') && !given().includes('transcripts'), `${how}: saved, they are what the agent has (${given()})`);
      assert.ok(listed(p, 'oauth:g1'), `${how}: and that leads home`);
    }
  });

  await test('a question open when a save lands still gets its answer', async () => {
    const access = CHANGES['what an agent may see'];
    const renamed = (j) => j.agents.find((row) => row.id === 'k1')?.name;
    for (const [what, key, press, answer, made] of [
      ['disconnect', 'oauth:g1', '[data-revoke]', true, (j) => !j.agents.some((row) => row.id === 'g1')],
      ['revoke a key', 'bearer:k1', '[data-revoke]', true, (j) => !j.agents.some((row) => row.id === 'k1')],
      ['rename a key', 'bearer:k1', '[data-rename]', 'my script', (j) => renamed(j) === 'my script'],
    ]) {
      for (const says of ['yes', 'no']) {
        const said = `${what}, ${says}`;
        const { p, j } = await keepingPage();
        await agentPage(key)(p);
        const name = j.agents.find((row) => key.endsWith(row.id)).name;
        tick(p, 'places', true);
        j.ending = 'held';
        access.act(p);
        await settle();
        p.press(p.q(press));
        await settle();
        j.changes[0].answer(j.make(j.changes[0]));
        await settle();
        assert.ok(Boolean(p.q('.convey-question')) && stays(p, name), `${said}: the page stays under the question, and says what is saved (${standing(p)})`);
        j.ending = 'ok';
        answerQuestion(p, says === 'yes' ? answer : null);
        await pass(p, 1000);
        assert.ok(j.changes.length === (says === 'yes' ? 2 : 1) && made(j) === (says === 'yes'), `${said}: it counts (${j.changes.length} sent)`);
        assert.ok(says === 'yes' ? Boolean(p.q('[data-agents-heading]')) : stays(p, name), `${said}: and leads where it always does (${p.window.location.hash})`);
        assert.ok(ticked(p, 'places') === (says === 'no'), `${said}: with the access that was saved`);
      }
    }
  });

  await test('activity that answers under a question leaves the page, and the question its answer', async () => {
    const { p, j } = await keepingPage();
    await agentPage('oauth:g1')(p);
    p.holds.push((call) => call.url.includes('/api/activity'));
    p.press(p.q('[data-activity-connection]'));
    await settle();
    p.press(p.q('[data-revoke]'));
    await settle();
    p.holds.length = 0;
    p.calls.find((call) => call.url.includes('/api/activity')).answer({ entries: [ENTRY], counts: { served: 1 }, examination_complete: true });
    await settle();
    answerQuestion(p);
    await pass(p, 1000);
    assert.ok(j.changes.length === 1 && CHANGES['disconnect an agent'].done(p), `disconnected (${j.changes.length} sent, at ${p.window.location.hash})`);
  });

  await test('a save takes nobody home from a later visit to the same page', async () => {
    for (const [name, key] of [['what an agent may see', 'oauth:g1'], ['a key\'s name', 'bearer:k1']]) {
      // An open network is looked at while the list is there, and shows the save before its reply does.
      const { p, j } = await pressed({ ...CHANGES[name], start: { lan: true } }, 'held');
      const body = j.make(j.changes[0]);
      p.press(p.q('[data-route="home"]'));
      await pass(p, 21000);
      await agentPage(key)(p);
      j.changes[0].answer(body);
      await pass(p, 1000);
      assert.ok(Boolean(p.q('[data-save-permission]')) && p.window.location.hash.includes(key.replace(':', '/')), `${name}: the page stays (${p.window.location.hash})`);
    }
  });

  await test('a key\'s new name takes no picks away, whenever it is found saved', async () => {
    for (const [how, { ending, wait, then }] of Object.entries(HOWS).filter(([name]) => name !== 'another press\'s read')) {
      const { p, j } = await pressed(CHANGES['a key\'s name'], ending);
      await pass(p, wait);
      tick(p, 'transcripts', false);
      await then(p, j);
      await pass(p, 1000);
      assert.ok(Boolean(p.q('[data-save-permission]')) && !ticked(p, 'transcripts') && ticked(p, 'notes'), `${how}: the page and its picks stay`);
      assert.ok(p.q('h1').textContent.includes('my script') && !standing(p).includes(unsettled(p)), `${how}: under the new name (${standing(p)})`);
    }
  });

  await test('a code on the page when a lock comes is not there after it, nor one that comes behind it or later', async () => {
    for (const late of ['', 'behind it', 'after it']) {
      const { p, j } = await connecting(late ? 'held' : 'ok');
      await cover(p);
      const body = late && j.make(j.changes[0]);
      if (late === 'behind it') j.changes[0].answer(body);
      await settle();
      assert.ok(codeShown(p) === '' && dialogOpen(p), `${late}: it isn't on the page (${codeShown(p)})`);
      await uncover(p);
      if (late === 'after it') j.changes[0].answer(body);
      await pass(p, 5000);
      assert.ok(codeShown(p) === '' && openKind(p) === 'same' && !minting(p) && j.changes.length === 1, `${late}: the dialog says one is open (${openKind(p)}, ${j.changes.length} sent)`);
      assert.ok(standing(p).join() === (late ? unsettled(p) : ''), `${late}: and the page that it can't confirm it (${standing(p)})`);
      j.ending = 'ok';
      p.press(p.q('[data-action="new-code"]'));
      await settle();
      if (late) {
        assert.ok(j.changes.length === 1 && p.q('.convey-question'), 'the next press asks first');
        answerQuestion(p);
        await settle();
      }
      assert.ok(j.changes.length === 2 && codeShown(p) === `CODE000${j.generation}`, `${late}: the next press makes one`);
    }
  });

  const STATE_URL = '/app/agents/api/state';
  // How often the state is read while `run` runs, and one agent's memories.
  const readsIn = async (p, run) => {
    const count = () => [STATE_URL, `/app/agents/api/memories/${MEMORY.stream.replace('agent-memory-', '')}`].map((url) => p.calls.filter((call) => call.method === 'GET' && call.url === url).length);
    const before = count();
    await run();
    return count().map((times, i) => times - before[i]).join();
  };

  await test('a lock and an unlock read each page once, and it works on', async () => {
    const source = MEMORY.stream.replace('agent-memory-', '');
    for (const [where, address, go, once, shows, next] of [
      ['the list', '/app/agents/', async () => {}, '1,0', (p) => !listed(p, 'oauth:g2'), 'this device off'],
      ['an agent', '/app/agents/', agentPage('oauth:g1'), '1,1', (p) => Boolean(p.q('[data-paused="owner"]')) && p.qa('[data-memory-delete]').length === 1, 'suggestions'],
      ['its memories', `/app/agents/#memories/${source}`, async () => {}, '1,1', (p) => p.qa('[data-memory-delete]').length === 1],
      ['activity', '/app/agents/#activity', async () => {}, '1,0', (p) => p.qa('[data-activity-index]').length === 2],
      ['the connect dialog', '/app/agents/', async (p) => { p.press(p.q('[data-action="connect"]')); await settle(); }, '1,0', (p) => dialogOpen(p) && !listed(p, 'oauth:g2')],
    ]) {
      const { p, j } = await keepingPage({}, address);
      await settle();
      await go(p);
      const [quiet, asked] = [stuck(p), p.calls.length];
      await cover(p);
      j.agents = j.agents.filter((item) => item.id !== 'g2').map((item) => (item.id === 'g1' ? { ...item, paused: { by: 'owner', since: '2026-11-14T12:00:00Z' } } : item));
      j.memories = [SECOND];
      j.activity = [ENTRY, ENTRY];
      await pass(p, 40000);
      assert.ok(p.calls.length === asked, `${where}: nothing is asked behind the lock (${p.calls.length - asked})`);
      const reads = await readsIn(p, () => uncover(p));
      assert.ok(reads === once, `${where}: each is read once (${reads})`);
      assert.ok(shows(p), `${where}: the page is the journal's own`);
      assert.ok(stuck(p) === quiet && p.notices.length === 0, `${where}: nothing is held, or told`);
      if (!next) continue;
      if (where === 'the list') await CHANGES[next].before(p, j);
      await settle();
      CHANGES[next].act(p);
      await settle();
      assert.ok(j.changes.length === 1 && CHANGES[next].done(p, j), `${where}: and the next change is made`);
    }
  });

  for (const [name, change] of Object.entries(CHANGES)) {
    const memories = name.startsWith('a memory') ? '1' : null;
    const once = (reads) => reads.split(',')[0] === '1' && (!memories || reads.split(',')[1] === memories);

    await test(`${name}: a lock while it is out, already made: nothing is told behind it, then one read shows it`, async () => {
      for (const answered of [false, true]) {
        const { p, j, busy } = await pressed(change, 'held');
        const body = j.make(j.changes[0]);
        const before = p.notices.length;
        await cover(p);
        if (answered) j.changes[0].answer(body);
        await pass(p, 5000);
        assert.ok(!change.done(p, j) && p.notices.length === before, `${answered}: nothing is shown or told behind it`);
        const reads = await readsIn(p, () => uncover(p));
        assert.ok(once(reads), `${answered}: read once (${reads})`);
        assert.ok(j.changes.length === 1 && busy() <= 0, `${answered}: sent once, and nothing stays busy`);
        if (change.replyOnly && !answered) {
          assert.ok(!change.done(p, j) && standing(p).at(-1) === unsettled(p), 'no read can show it, so it can\'t tell');
          continue;
        }
        assert.ok((change.late || change.done)(p, j), `${answered}: shown as made (says "${standing(p)}")`);
        assert.ok(!standing(p).includes(unsettled(p)), `${answered}: with no doubt left (${standing(p)})`);
        assert.ok(p.opened.length === 0, 'and nothing opens by itself');
      }
    });

    await test(`${name}: a lock while it is out, made only after the unlock: in doubt until the next return's read`, async () => {
      const { p, j, busy } = await pressed(change, 'held');
      const settled = [];
      const real = p.window.SolWrites.settled;
      p.window.SolWrites.settled = (ctx, subject) => { settled.push(subject); real(ctx, subject); };
      await cover(p);
      await uncover(p);
      assert.ok(!change.done(p, j) && standing(p).at(-1) === unsettled(p), `it can't tell (says "${standing(p)}")`);
      assert.ok(busy() <= 0, 'nothing stays busy');
      if (change.typed) assert.ok(change.typed(p), 'what was picked or typed stays');
      const says = p.notices.length;
      j.changes[0].answer(j.make(j.changes[0]));
      await settle();
      assert.ok(!change.done(p, j) && p.notices.length === says && settled.length === 0, 'its late answer tells nothing');
      await cover(p);
      const reads = await readsIn(p, () => uncover(p));
      assert.ok(once(reads), `read once (${reads})`);
      assert.ok((change.late || change.done)(p, j) && !standing(p).includes(unsettled(p)), `the next return's read shows it (says "${standing(p)}")`);
      assert.ok(settled.length === 1 && j.changes.length === 1, `settled once (${settled}), sent once`);
    });
  }

  await test('a domain turned on again from its receipt is in doubt after a lock until a read shows it', async () => {
    const { p, j } = await pressed(CHANGES['your domain off'], 'ok');
    j.ending = 'held';
    void p.notices.at(-1).buttons[0].onClick();
    await settle();
    await cover(p);
    await uncover(p);
    assert.ok(standing(p).at(-1) === unsettled(p) && !p.q('[data-action="byo-off"]'), `it can't tell (says "${standing(p)}")`);
    j.make(j.changes[1]);
    await cover(p);
    const reads = await readsIn(p, () => uncover(p));
    assert.ok(reads === '1,0' && Boolean(p.q('[data-action="byo-off"]')) && !standing(p).includes(unsettled(p)), `and then it is on (${reads}, says "${standing(p)}")`);
  });

  await test('a change still out when the page comes back is answered before anything is read, and its own read counts', async () => {
    for (const [name, change] of Object.entries(CHANGES).filter(([, at]) => !at.follows)) {
      const { p, j } = await pressed(change, 'held');
      const body = j.make(j.changes[0]);
      const hide = async (hidden) => { p.doc.hidden = hidden; p.doc.dispatch(p.doc, { type: 'visibilitychange' }); await settle(); };
      await hide(true);
      const waits = await readsIn(p, async () => { await hide(false); await pass(p, 1); });
      assert.ok(waits === '0,0', `${name}: nothing is read yet (${waits})`);
      const reads = await readsIn(p, async () => { j.changes[0].answer(body); await settle(); await pass(p, 1); });
      assert.ok(change.done(p, j) && reads.startsWith('1,'), `${name}: made, and read once (${reads})`);
    }
  });

  await test('a question or a dialog that is open at a lock is still there after it, and the page is read once it is closed', async () => {
    const no = async (p) => { answerQuestion(p, null); await settle(); };
    const closed = async (p) => { p.press(p.q('button[data-close-modal]')); await settle(); };
    const box = (p) => p.q('.convey-question') || p.q('.modal');
    for (const [where, start, open, close, address] of [
      ['disconnecting', {}, async (p) => { await agentPage('oauth:g1')(p); p.press(p.q('[data-revoke]')); }, no],
      ['a name', {}, async (p) => { await agentPage('bearer:k1')(p); p.press(p.q('[data-rename]')); }, no],
      ['removing the domain', { byo: BYO }, async (p) => { await LANE('byo')(p); act('byo-remove')(p); }, no],
      ['this device off', {}, (p) => p.press(power(p, 'device')), closed],
      ['a memory', {}, async (p) => { await agentPage('oauth:g1')(p); p.press(p.q(`[data-memory-delete="${place(MEMORY)}"]`)); p.press(p.q('[data-memory-erase-step]')); }, async (p) => { p.press(p.q('[data-memory-back]')); await settle(); await closed(p); }],
      ['a request', {}, (p) => p.press(p.q('[data-activity-index]')), closed, '/app/agents/#activity'],
    ]) {
      const { p, j } = await keepingPage(start, address);
      await settle();
      await open(p);
      await settle();
      const text = box(p).textContent;
      await cover(p);
      const waits = await readsIn(p, () => uncover(p));
      assert.ok(box(p)?.textContent === text && waits === '0,0', `${where}: it stays, and nothing is read under it (${waits})`);
      const reads = await readsIn(p, async () => { await close(p); await pass(p, 1); });
      assert.ok(!box(p) && reads.startsWith('1,'), `${where}: then the page is read once (${reads})`);
      assert.ok(j.changes.length === 0, `${where}: and nothing is changed`);
    }
  });

  await test('what is typed or picked at a lock is still there after the read', async () => {
    const domain = await keepingPage({ byo: BYO });
    await LANE('byo')(domain.p);
    domain.p.byId('byo-relay-address').value = '203.0';
    await cover(domain.p);
    domain.j.agents = domain.j.agents.slice(1);
    await uncover(domain.p);
    assert.ok(domain.p.byId('byo-relay-address').value === '203.0', 'the server\'s address');
    const agent = await keepingPage();
    await agentPage('oauth:g1')(agent.p);
    tick(agent.p, 'places', true);
    await cover(agent.p);
    agent.j.agents = agent.j.agents.map((item) => (item.id === 'g1' ? { ...item, paused: { by: 'owner', since: '2026-11-14T12:00:00Z' } } : item));
    await uncover(agent.p);
    assert.ok(Boolean(agent.p.q('[data-paused="owner"]')) && ticked(agent.p, 'places'), 'what it may see');
    const activity = await keepingPage({}, '/app/agents/#activity');
    await settle();
    activity.p.byId('a-tool').value = 'search';
    await cover(activity.p);
    activity.j.activity = [ENTRY, ENTRY];
    await uncover(activity.p);
    assert.ok(activity.p.qa('[data-activity-index]').length === 2 && activity.p.byId('a-tool').value === 'search', 'the filter');
  });

  await test('a refusal that answers a second copy of a change is not a failure where the journal has it', async () => {
    for (const [name, reason, status] of [
      ['what an agent may see', 'permission_conflict', 409],
      ['your domain on', 'byo_transition_failed', 409],
      ['your server', 'byo_relay_mutation_failed', 409],
      ['a memory moved to the trash', 'segment_delete_held', 409],
      ['solstone.me, asking for approval', 'service_busy', 409],
    ]) {
      const change = CHANGES[name];
      const { p, j } = await pressed(change, (call, commit) => { commit(); call.answer({ reason_code: reason, error: 'journal says no' }, status); });
      await pass(p, 1000);
      assert.ok(j.changes.length === 1 && change.done(p, j) && !told(p).includes('journal says no'), `${name}: made (says "${told(p)}")`);
    }
  });

  await test('a return reads the page once more, whatever is on it', async () => {
    const STATE = '/app/agents/api/state';
    for (const [where, go, shows] of [
      ['the list', async () => {}, (p) => !listed(p, 'oauth:g2')],
      ['an agent', agentPage('oauth:g1'), (p) => Boolean(p.q('[data-paused="owner"]'))],
    ]) {
      const { p, j } = await keepingPage();
      await go(p);
      p.setLink(true);
      await pass(p, 1000);
      j.agents = j.agents.filter((item) => item.id !== 'g2').map((item) => (item.id === 'g1' ? { ...item, paused: { by: 'owner', since: '2026-11-14T12:00:00Z' } } : item));
      const before = p.reads(STATE).length;
      p.setLink(false);
      await settle();
      assert.ok(p.reads(STATE).length === before + 1 && shows(p), `${where}: ${p.reads(STATE).length - before} reads`);
    }
  });

  await test('memories a miss kept from the page, or left old on it, are read again on the return', async () => {
    const { p, j } = await keepingPage();
    noAnswer(p, '/app/agents/api/memories');
    p.press(p.q('[data-connection="oauth:g1"]'));
    await pass(p, 6000);
    assert.ok(Boolean(p.q('[data-memories-failed]')) && !p.q('[data-memory-delete]'), 'they could not be read');
    p.setLink(true);
    await pass(p, 1000);
    p.statuses.length = 0;
    p.setLink(false);
    await settle();
    assert.ok(p.qa('[data-memory-delete]').length === 2 && !p.q('[data-memories-failed]'), 'and now they are');
    // One deleted meanwhile leaves the page.
    p.setLink(true);
    await pass(p, 1000);
    j.memories = [SECOND];
    p.setLink(false);
    await settle();
    assert.ok(p.qa('[data-memory-delete]').length === 1, 'the list is the journal\'s own');
    // And the count on its row.
    p.press(p.q('[data-route="home"]'));
    await settle();
    const drawn = p.q('.ag-row[data-connection="oauth:g1"]').textContent;
    j.summary = { agents: [] };
    p.setLink(true);
    await pass(p, 1000);
    p.setLink(false);
    await settle();
    assert.ok(p.q('.ag-row[data-connection="oauth:g1"]').textContent !== drawn, 'and so is the count');
  });

  await test('a change nobody could confirm is looked for while the list is open, also when nothing else is followed', async () => {
    const { p, j } = await pressed(CHANGES['disconnect an agent'], 'never');
    await pass(p, 1000);
    p.press(p.q('[data-route="home"]'));
    await settle();
    j.agents = j.agents.filter((item) => item.id !== 'g1');
    await pass(p, 21000);
    assert.ok(!listed(p, 'oauth:g1') && !p.window.sessionStorage.getItem('solstone.openWrites'), 'gone from the list, and settled');
    const before = p.reads('/app/agents/api/state').length;
    await pass(p, 60000);
    assert.ok(p.reads('/app/agents/api/state').length === before, 'and nothing asks on');
  });

  await test('a turn-on nobody could confirm is followed once the journal has it running', async () => {
    const change = CHANGES['solstone.me, asking for approval'];
    const { p, j } = await pressed(change, 'never');
    await pass(p, 1000);
    assert.ok(told(p).join() === unsettled(p) && !change.done(p));
    j.make(j.changes[0]);
    await pass(p, 21000);
    assert.ok(change.done(p) && p.opened.length === 0, 'the way on is shown, and nothing opens by itself');
    assert.ok(!p.window.sessionStorage.getItem('solstone.openWrites'), 'and it is settled');
    const before = p.reads('/app/agents/api/enable').length;
    await pass(p, 5000);
    assert.ok(p.reads('/app/agents/api/enable').length > before, 'and followed');
  });

  await test('an address brought back, or a server trusted again, is shown so only by what it leads to', async () => {
    for (const [name, meanwhile] of [
      ['the address brought back', (j) => { j.me = false; j.status = 'off'; }],
      ['the server trusted again', (j) => { j.byo = { ...j.byo, relay: { ...j.byo.relay, state: 'unreachable' } }; }],
    ]) {
      const { p, j } = await pressed(CHANGES[name], 'held');
      meanwhile(j);
      ENDINGS.never(j.changes[0]);
      await pass(p, 1000);
      assert.ok(told(p).join() === unsettled(p), `${name}: it can't tell (says "${told(p)}")`);
    }
  });

  // ---- a memory's receipts

  await test('a delete known only from the list claims no more than that, and an item already back counts as recovered', async () => {
    const title = (kind) => said(kind.p, kind.id);
    const moved = await pressed(CHANGES['a memory moved to the trash'], 'commit-500');
    const labels = (notice) => (notice.buttons || []).map((button) => button.label);
    const noAnswerTitle = said(moved.p, 'journal.window.agents.title.your.journal.didn.t.answer');
    const [recover, openTrash] = ['journal.window.agents.trash.copy.recover.recover', 'journal.window.agents.trash.copy.open.trash.open.trash'].map((id) => said(moved.p, id));
    assert.ok(moved.p.notices.at(-1).title === title({ p: moved.p, id: 'journal.window.agents.title.moved.to.the.trash' }) && labels(moved.p.notices.at(-1)).join() === [recover, openTrash].join(), labels(moved.p.notices.at(-1)).join());
    moved.p.notices.at(-1).buttons[1].onClick();
    assert.ok(moved.p.moves.join() === '/app/settings#trash' && moved.p.loads.length === 0, 'the trash opens through the router');
    // Gone from the list, and not in the trash either, or nobody can say whether it is.
    for (const unread of [false, true]) {
      const trash = [];
      const lost = await pressed({ ...CHANGES['a memory moved to the trash'], start: { trash } }, (call, commit) => {
        commit();
        if (unread) noAnswer(call.window, '/app/settings/api/trash', 500);
        else trash.length = 0;
        call.fail(new TypeError('Failed to fetch'));
      });
      await pass(lost.p, 1000);
      assert.ok(lost.p.notices.at(-1).title === noAnswerTitle && lost.p.notices.at(-1).message === unsettled(lost.p), `${unread}: it isn't told as moved (${told(lost.p)})`);
      assert.ok(!lost.p.q(`[data-memory-delete="${place(MEMORY)}"]`), `${unread}: and the list is the journal's`);
    }
    const erased = await pressed(CHANGES['a memory erased'], 'commit-500');
    assert.ok(erased.p.notices.at(-1).title === said(erased.p, 'journal.window.agents.title.your.journal.didn.t.answer'), 'it may be erased or in the trash');
    // Deleted from another window before.
    const gone = await pressed(CHANGES['a memory moved to the trash'], (call, commit) => { commit(); call.answer({ reason_code: 'invalid_segment_or_stream', error: 'journal says no' }, 404); });
    assert.ok(CHANGES['a memory moved to the trash'].done(gone.p) && !told(gone.p).includes('journal says no'));
    // Recovered from the trash page before this press.
    const back = await pressed(CHANGES['a memory recovered'], (call, commit) => { commit(); call.answer({ done: [], failed: [{ id: 'trash-1', reason: 'journal says no' }] }); });
    assert.ok(back.p.notices.at(-1).title === said(back.p, 'journal.window.agents.memory.receipt.recovered'), back.p.notices.at(-1).title);
    const left = await pressed(CHANGES['a memory recovered'], (call) => call.answer({ done: [], failed: [{ id: 'trash-1', reason: 'journal says no' }] }));
    assert.ok(told(left.p).at(-1) === 'journal says no' && labels(left.p.notices.at(-1)).join() === openTrash && recover !== openTrash, told(left.p).at(-1));
  });

  // ---- what follows a running step

  await test('the code\'s watch and the turn-on\'s rest with the page, look once on the return, and outlast a look with no answer', async () => {
    const watched = await connecting('ok');
    const running = await keepingPage({ address: null, operation: { phase: 'waiting', portal_url: 'https://services.example/consent' } });
    for (const [{ p }, url, every] of [[watched, '/app/agents/api/pairing', 2000], [running, '/app/agents/api/enable', 1500]]) {
      const looks = () => p.reads(url).length;
      let before = looks();
      await pass(p, every * 2);
      assert.ok(looks() > before, `${url} is followed`);
      noAnswer(p, url);
      await pass(p, 8000);
      p.statuses.length = 0;
      before = looks();
      await pass(p, 8000);
      assert.ok(looks() > before, `${url}: a look with no answer doesn't end it`);
      p.setLink(true);
      await pass(p, 1000);
      before = looks();
      await pass(p, 30000);
      assert.ok(looks() === before, `${url}: nothing is asked while the link is lost (${looks() - before})`);
      p.setLink(false);
      await settle();
      assert.ok(looks() === before + 1, `${url}: one look on the return (${looks() - before})`);
      await pass(p, every * 3);
      assert.ok(looks() > before + 1, `${url}: and it goes on`);
    }
  });

  await test('what the view needs before it opens is what mounting it asks for, by the address being opened', async () => {
    const STATE = '/app/agents/api/state';
    for (const [address, wanted] of [
      ['/app/agents/', [STATE]],
      ['/app/agents/?highlight=x#agent/oauth/g1', [STATE]],
      [`/app/agents/${MEMORY_HASH}`, [STATE, `/app/agents/api/memories/${SOURCE}`]],
      [`/app/agents/#memories/${SOURCE}`, [STATE, `/app/agents/api/memories/${SOURCE}`]],
      ['/app/agents/#activity', [STATE, '/app/agents/api/activity']],
      ['/app/agents/#activity/oauth%3Ag1', [STATE, '/app/agents/api/activity?connection=oauth%3Ag1']],
      ['/app/agents/#activity/%', [STATE, '/app/agents/api/activity?connection=%25']],
    ]) {
      const p = makePage(env, address);
      let definition = null;
      const { register } = p.window.SolViews;
      p.window.SolViews.register = (name, given) => { definition = given; register(name, given); };
      p.loadScript();
      const wants = [];
      const { pathname, search, hash } = new URL(address, ORIGIN);
      // The page is still the old view's while this runs.
      p.window.location.set('/app/home/');
      await definition.needs({ view: 'agents', pathname, search, hash }, async (url) => { wants.push(url); return {}; });
      p.window.location.set(address);
      assert.deepStrictEqual(wants, wanted, address);
      p.place();
      await p.mount();
      for (const url of wants) assert.ok(p.calls.some((call) => call.method === 'GET' && call.url === url), `${address} asks for ${url}`);
      await assert.rejects(definition.needs({ pathname, search, hash }, async () => { throw new Error('no answer'); }));
    }
  });


  const deleter = (p, memory) => p.q(`[data-memory-delete="${place(memory)}"]`);

  await test('a memory on its way out holds its own control, and not the dialog of the next one', async () => {
    const { p, j } = await pressed(CHANGES['a memory moved to the trash'], 'held');
    if (p.q('.modal')) p.press(p.q('button[data-close-modal]'));
    await settle();
    assert.ok(waits(deleter(p, MEMORY)), 'its own control waits');
    p.press(deleter(p, MEMORY));
    await settle();
    assert.ok(!p.q('.modal'), 'and opens nothing');
    p.press(deleter(p, SECOND));
    await settle();
    assert.ok(!waits(p.q('[data-memory-confirm]')), 'the next one can be moved');
    p.press(p.q('[data-memory-confirm]'));
    await settle();
    assert.ok(j.changes.length === 2 && j.changes[1].url.includes(SECOND.segment), `and is (${j.changes.length} sent)`);
    j.changes[1].answer({ reason_code: 'segment_delete_held', error: 'journal says no' }, 409);
    await settle();
    assert.ok(waits(deleter(p, MEMORY)) && !waits(deleter(p, SECOND)), 'each is free when its own is answered');
    j.changes[0].answer(j.make(j.changes[0]));
    await settle();
    assert.ok(!deleter(p, MEMORY) && Boolean(deleter(p, SECOND)), 'one went, one stays');
  });

  await test('a memory that did go to the trash is erased without a question about the move', async () => {
    const { p, j } = await keepingPage();
    const moving = CHANGES['a memory moved to the trash'];
    await moving.before(p);
    noAnswer(p, '/app/agents/api/memories');
    j.ending = 'commit-no-answer';
    moving.act(p);
    await pass(p, 70000);
    assert.ok(told(p).at(-1) === unsettled(p) && Boolean(deleter(p, MEMORY)), `it can't tell (says "${told(p)}")`);
    p.statuses.length = 0;
    j.ending = (call) => call.answer({ reason_code: 'invalid_segment_or_stream', error: 'journal says no' }, 404);
    CHANGES['a memory erased'].act(p);
    await settle();
    assert.ok(!p.q('.convey-question') && j.changes.length === 2, `the trash has it, so nothing is asked (${j.changes.length} sent)`);
    await pass(p, 3000);
    assert.ok(!deleter(p, MEMORY) && p.notices.at(-1).title === said(p, 'journal.window.agents.title.your.journal.didn.t.answer'), `it is gone from the list, and nothing says erased (${p.notices.at(-1).title})`);
  });

  await test('an erased memory is known to be gone, also when the trash can\'t be read', async () => {
    const { p } = await keepingPage({ ending: 'commit-no-answer' });
    const erasing = CHANGES['a memory erased'];
    await erasing.before(p);
    noAnswer(p, '/app/settings/api/trash', 500);
    erasing.act(p);
    await pass(p, 3000);
    assert.ok(erasing.done(p) && p.notices.length === 1 && !told(p).includes(unsettled(p)), `gone (says "${told(p)}")`);
  });

  await test('a name typed after the one that was saved stays for the next time', async () => {
    const { p, j } = await pressed(CHANGES['a key\'s name'], 'never');
    await pass(p, 1000);
    p.setLink(true);
    p.press(p.q('[data-rename]'));
    answerQuestion(p, 'newer name');
    await settle();
    assert.ok(j.changes.length === 1 && told(p).at(-1) === unsettled(p, 'not_sent'), `the newer one never went (says "${told(p)}")`);
    j.make(j.changes[0]);
    p.setLink(false);
    await settle();
    await pass(p, 1000);
    assert.ok(p.q('h1').textContent.includes('my script'), 'the first one is saved after all');
    p.press(p.q('[data-rename]'));
    await settle();
    const typed = p.q('.convey-question input').value;
    assert.ok(typed === 'newer name', `the newer one is still there (${typed})`);
  });

  await test('a server address typed after "save" stays when the save goes through', async () => {
    const { p, j } = await pressed(CHANGES['your server'], 'held');
    p.byId('byo-relay-address').value = '198.51.100.7';
    j.changes[0].answer(j.make(j.changes[0]));
    await settle();
    const at = [p.byId('byo-relay-address').value, p.byId('byo-relay-address').defaultValue, p.byId('byo-relay-port').value];
    assert.ok(at.join() === '198.51.100.7,203.0.113.99,2222', `the newer one is still there (${at})`);
  });

  await test('a server address says it is on its way while its save is out, and not when more was typed since', async () => {
    const { p } = await pressed(CHANGES['your server'], 'held');
    const on = (page) => [page.kept().unfinished, page.window.SolWrites.standing(page.kept().out)];
    const at = () => on(p);
    assert.deepStrictEqual(at(), [true, 'going']);
    p.byId('byo-relay-address').value = '198.51.100.7';
    assert.deepStrictEqual(at(), [true, null]);
    const refused = await pressed(CHANGES['your server'], 'refused');
    assert.deepStrictEqual(on(refused.p), [true, null]);
    // So does a domain, which is saved as soon as the journal says so, before the page has read it.
    for (const [ending, said] of [['held', [true, 'going']], ['ok', [true, 'saved']]]) {
      const { p: own, j } = await keepingPage({ byo: { hostname: null, enabled: false } });
      await LANE('byo')(own);
      if (own.q('[data-action="byo-setup"]')) { act('byo-setup')(own); await settle(); }
      own.byId('byo-hostname').value = 'jurnal.example.test';
      assert.deepStrictEqual(on(own), [true, null], 'only typed');
      own.holds.push((call) => call.method === 'GET' && call.url === '/app/agents/api/state');
      j.ending = ending;
      act('byo-save')(own);
      await settle();
      assert.deepStrictEqual(on(own), said, ending);
    }
  });

  await test('the same server address typed again, after its save and after the journal has gone on, is unsaved', async () => {
    const { p, j } = await pressed(CHANGES['your server'], 'ok');
    const on = () => [p.kept().unfinished, p.window.SolWrites.standing(p.kept().out)];
    const field = () => p.byId('byo-relay-address');
    const { value } = field();
    assert.deepStrictEqual(on(), [false, null], 'saved');
    j.byo = { ...j.byo, relay: { ...j.byo.relay, address: '198.51.100.7' } };
    for (const hidden of [true, false]) {
      p.doc.hidden = hidden;
      p.doc.dispatch(p.doc, { type: 'visibilitychange' });
      await pass(p, 1);
    }
    assert.strictEqual(field().value, '198.51.100.7');
    field().value = value;
    assert.deepStrictEqual(on(), [true, null]);
  });

  await test('a name typed for a key is unsaved until the journal has it, and is there for the next time', async () => {
    for (const [ending, on] of [['held', [true, 'going']], ['refused', [true, null]], ['ok', [false, null]]]) {
      const { p, j } = await pressed(CHANGES['a key\'s name'], ending);
      const { state, unfinished, out } = p.kept();
      assert.deepStrictEqual([unfinished, p.window.SolWrites.standing(out), state.names.length], [...on, ending === 'ok' ? 0 : 1], ending);
      if (ending !== 'refused') continue;
      const [[, name]] = state.names;
      p.press(p.q('[data-rename]'));
      await settle();
      assert.strictEqual(p.q('.convey-question input').value, name);
      answerQuestion(p, null);
      await settle();
      assert.deepStrictEqual([p.kept().unfinished, j.changes.length], [false, 1], 'the owner leaves it at that');
    }
  });

  await test('a name on its way as the owner leaves and comes back is saved or not once its change has ended', async () => {
    for (const landed of [true, false]) {
      const { p, j } = await pressed(CHANGES['a key\'s name'], 'held');
      const { out, state } = p.kept();
      p.leave();
      p.window.solPlaces = { arriving: () => state, arrivingOut: () => out, drew() {} };
      await p.arrive('/app/agents/#connection/bearer%3Ak1');
      assert.strictEqual(p.kept().unfinished, true, 'nobody knows yet');
      const [call] = j.changes;
      if (landed) call.answer(j.make(call));
      else call.answer({ error: 'no', reason_code: 'connection_rename_unsupported' }, 409);
      await settle();
      await pass(p, 1000);
      assert.deepStrictEqual([p.kept().unfinished, p.kept().state.names.length, j.changes.length], landed ? [false, 0, 1] : [true, 1, 1], landed ? 'saved' : 'refused');
      p.leave();
    }
  });

  await test('what was on its way is looked for after a first read that failed, and what was open opens then', async () => {
    // The journal answers again before that change has ended, or only after it.
    for (const change of ['a key\'s name', 'a domain']) for (const early of [true, false]) {
      const { p, j } = change === 'a domain' ? await keepingPage({ byo: { hostname: null, enabled: false } }) : await pressed(CHANGES[change], 'held');
      if (change === 'a domain') {
        await LANE('byo')(p);
        if (p.q('[data-action="byo-setup"]')) { act('byo-setup')(p); await settle(); }
        p.byId('byo-hostname').value = 'jurnal.example.test';
        j.ending = 'held';
        act('byo-save')(p);
        await settle();
        assert.strictEqual(p.byId('byo-hostname').readOnly, true, 'no other words from the press on');
      }
      const { out, state } = p.kept();
      assert.strictEqual(p.window.SolWrites.standing(out), 'going', change);
      const at = p.entry().url;
      p.leave();
      p.window.solPlaces = { arriving: () => state, arrivingOut: () => out, drew() {}, risk: () => null };
      let lost = true;
      p.holds.push((call) => lost && call.method === 'GET');
      await p.arrive(at);
      const fail = async () => { p.calls.filter((call) => call.method === 'GET' && !call.settled).forEach((call) => call.fail(new TypeError('Failed to fetch'))); await settle(); };
      await fail();
      if (early) lost = false;
      assert.strictEqual(p.window.SolWrites.standing(p.kept().out), 'going', `${change}: known for another trip too`);
      const [call] = j.changes;
      call.answer(j.make(call));
      await settle();
      if (!early) { await fail(); lost = false; await pass(p, 9000); }
      const says = `${change}, ${early ? 'the journal answers first' : 'the journal answers later'}`;
      assert.deepStrictEqual([p.kept().unfinished, j.changes.length], [false, 1], `${says}: saved`);
      assert.ok(change === 'a domain' ? p.byId('byo-hostname')?.value === 'jurnal.example.test' || p.main.textContent.includes('jurnal.example.test') : p.q('[data-rename]'), `${says}: what was open is open`);
      p.leave();
    }
  });

  const WORD_SAVES = {
    'a domain': { start: { byo: { hostname: null, enabled: false } }, words: { 'byo-hostname': 'jurnal.example.test' }, save: 'byo-save' },
    'a server\'s address': { start: { byo: { hostname: 'journal.example.test', enabled: false } }, words: { 'byo-relay-address': '203.0.113.9', 'byo-relay-port': '2222' }, save: 'byo-relay-save' },
  };
  // Typed and saved with the button of its own, and the save has no answer.
  const wordsOut = async (one) => {
    const { p, j } = await keepingPage(one.start);
    await LANE('byo')(p);
    if (p.q('[data-action="byo-setup"]')) { act('byo-setup')(p); await settle(); }
    Object.entries(one.words).forEach(([id, value]) => { p.byId(id).value = value; });
    j.ending = 'held';
    act(one.save)(p);
    await settle();
    return { p, j, field: () => p.byId(Object.keys(one.words)[0]) };
  };
  const backTo = async (p, { out, state } = p.kept()) => {
    p.leave();
    p.window.solPlaces = { arriving: () => state, arrivingOut: () => out, drew() {}, risk: () => null };
    await p.arrive('/app/agents/');
  };

  await test('of a server\'s address and port, one changed elsewhere meanwhile takes neither of the typed ones away', async () => {
    const own = { address: '203.0.113.5', port: 22 };
    for (const [which, relay, field, box] of [
      ['address', { ...own, address: '192.0.2.9' }, ['byo-relay-port', '2222'], ['byo-relay-address', '203.0.113.9']],
      ['port', { ...own, port: 2022 }, ['byo-relay-address', '203.0.113.9'], ['byo-relay-port', '2222']],
    ]) {
      const { p, j } = await keepingPage({ byo: { hostname: 'journal.example.test', enabled: false, relay: own } });
      await LANE('byo')(p);
      for (const [id, text] of [['byo-relay-address', '203.0.113.9'], ['byo-relay-port', '2222']]) {
        const el = p.byId(id);
        el.value = text;
        p.doc.dispatch(el, { type: 'input' });
      }
      j.byo = { ...j.byo, relay };
      await backTo(p);
      await settle();
      await pass(p, 1000);
      const { words, wordsOver } = p.kept().state;
      assert.deepStrictEqual([p.byId(field[0]).value, words.map(([id, { value }]) => [id, value]), wordsOver.map(({ id, value }) => [id, value])],
        [field[1], [field], [box]], `the ${which} changed elsewhere`);
      p.leave();
    }
  });

  await test('a key\'s old name, given back and not sent, is kept for as long as another can still land', async () => {
    const { p, j } = await pressed(CHANGES['a key\'s name'], 'never');
    for (let n = 0; n < 8; n += 1) await pass(p, 10000);
    p.press(p.q('[data-rename]'));
    await settle();
    const old = p.q('h1').textContent;
    answerQuestion(p, old);
    await settle();
    await pass(p, 27000);
    // It would go after a change nobody can vouch for.
    assert.ok(p.q('.convey-question'), 'asked');
    answerQuestion(p, null);
    await settle();
    for (let n = 0; n < 6; n += 1) await pass(p, 10000);
    assert.deepStrictEqual([p.kept().state.names.map(([, name]) => name), p.kept().unfinished, j.changes.length], [[old], true, 1]);
    p.leave();
  });

  await test('a server\'s own address typed and saved again while another can still be saved stays the owner\'s until it is saved', async () => {
    const one = WORD_SAVES['a server\'s address'];
    const { p, j } = await wordsOut({ ...one, start: { byo: { hostname: 'journal.example.test', enabled: false, relay: { address: '203.0.113.5', port: 22 } } } });
    await pass(p, 70000);
    const both = () => ['byo-relay-address', 'byo-relay-port'].map((id) => p.byId(id));
    both().forEach((el) => { el.value = el.defaultValue; });
    assert.strictEqual(p.kept().unfinished, true, 'typed');
    act(one.save)(p);
    await settle();
    for (let n = 0; n < 8; n += 1) await pass(p, 10000);
    const shown = () => both().map((el) => el.value);
    assert.deepStrictEqual([shown(), p.kept().unfinished, j.changes.length], [['203.0.113.5', '22'], true, 1], 'not sent');
    await backTo(p);
    await settle();
    assert.deepStrictEqual([shown(), p.kept().unfinished, j.changes.length], [['203.0.113.5', '22'], true, 1], 'and so on a return');
    j.changes[0].answer(j.make(j.changes[0]));
    await settle();
    await pass(p, 6000);
    assert.deepStrictEqual([shown(), p.kept().unfinished], [['203.0.113.5', '22'], true], 'the other one landed');
    j.ending = 'ok';
    act(one.save)(p);
    await settle();
    await pass(p, 6000);
    assert.deepStrictEqual([shown(), p.kept().unfinished, j.changes.length], [['203.0.113.5', '22'], false, 2], 'saved');
    p.leave();
  });

  // As if typed after the press.
  await test('a port typed after its address was sent isn\'t taken for saved on a return, whatever becomes of the save', async () => {
    const one = WORD_SAVES['a server\'s address'];
    for (const [id, text] of [['byo-relay-port', '2200'], ['byo-relay-address', '203.0.113.77']]) for (const answer of ['taken', 'refused', 'never']) for (const again of [false, true]) {
      const why = `${id}, ${answer}${again ? ', left once more' : ''}`;
      const { p, j } = await wordsOut(one);
      p.byId(id).value = text;
      await backTo(p);
      assert.deepStrictEqual([p.byId(id).value, p.kept().unfinished], [text, true], why);
      if (again) await backTo(p);
      const [call] = j.changes;
      if (answer === 'taken') call.answer(j.make(call));
      else if (answer === 'refused') call.answer({ error: 'no', reason_code: 'relay_invalid' }, 409);
      await settle();
      await pass(p, answer === 'never' ? 70000 : 6000);
      if (again && answer !== 'never') await backTo(p);
      assert.deepStrictEqual([p.byId(id)?.value, p.kept().unfinished, j.changes.length], [text, true, 1], why);
      p.leave();
    }
  });

  await test('a domain or a server\'s address whose save never ends can be typed and saved again, on the page and after a return', async () => {
    for (const [name, one] of Object.entries(WORD_SAVES)) for (const away of [false, true]) {
      const { p, j, field } = await wordsOut(one);
      if (away) await backTo(p);
      const why = `${name}, ${away ? 'back' : 'on the page'}`;
      assert.strictEqual(field().readOnly, true, why);
      await pass(p, 65000);
      const [first] = Object.values(one.words);
      assert.deepStrictEqual([field().readOnly, field().value, p.kept().unfinished, j.changes.length], [false, first, true, 1], `${why}: nobody could say`);
      // The journal's own text again: the save can still land.
      const other = name === 'a domain' ? 'another.example.test' : '203.0.113.10';
      field().value = other;
      assert.strictEqual(p.kept().unfinished, true, why);
      // It never goes while the one before it could still be made after it.
      j.ending = 'ok';
      act(one.save)(p);
      await settle();
      for (let n = 0; n < 8; n += 1) await pass(p, 10000);
      assert.deepStrictEqual([j.changes.length, field().readOnly, field().value, p.kept().unfinished], [1, false, other, true], `${why}: not sent, and the owner's to save`);
      assert.ok(told(p).includes(unsettled(p, 'not_sent')), `${why}: which is said`);
      j.changes[0].answer({ error: 'no', reason_code: name === 'a domain' ? 'invalid_hostname' : 'relay_invalid' }, 409);
      await settle();
      act(one.save)(p);
      await settle();
      await pass(p, 6000);
      // Connecting a domain is a change after its own.
      assert.ok(j.changes[1].body.includes(other), `${why}: sent`);
      assert.deepStrictEqual([field()?.readOnly || false, p.kept().unfinished], [false, false], `${why}: saved`);
      p.leave();
    }
  });

  await test('a domain or a server\'s address saved while the owner was away is saved on the return, also when the first read is from before it', async () => {
    for (const [name, one] of Object.entries(WORD_SAVES)) for (const ends of ['before the page is there', 'while the first read is out']) {
      const why = `${name}, ${ends}`;
      const { p, j, field } = await wordsOut(one);
      const kept = p.kept();
      const [call] = j.changes;
      const before = JSON.parse(JSON.stringify(await j.answers(`${ORIGIN}/app/agents/api/state`, {}, { method: 'GET' })));
      const early = [];
      let first = true;
      p.holds.push((read) => first && read.method === 'GET' && read.url.endsWith('/api/state') && Boolean(early.push(read)));
      p.leave();
      const saved = async () => { call.answer(j.make(call)); await settle(); };
      if (ends === 'before the page is there') await saved();
      p.window.solPlaces = { arriving: () => kept.state, arrivingOut: () => kept.out, drew() {}, risk: () => null };
      const arrived = p.arrive('/app/agents/');
      await settle();
      assert.ok(early.length, why);
      if (ends !== 'before the page is there') await saved();
      first = false;
      early.forEach((read) => read.answer(before));
      await arrived;
      await settle();
      await pass(p, 3000);
      assert.deepStrictEqual([p.kept().unfinished, field()?.readOnly || false, j.changes.length], [false, false, 1], why);
      p.leave();
    }
  });

  await test('a domain or a server\'s address takes no other words while it is being saved, and sends nothing twice, also after a return', async () => {
    for (const [name, one] of Object.entries(WORD_SAVES)) for (const answer of ['taken', 'refused']) {
      const { p, j } = await keepingPage(one.start);
      const field = () => p.byId(Object.keys(one.words)[0]);
      await LANE('byo')(p);
      if (p.q('[data-action="byo-setup"]')) { act('byo-setup')(p); await settle(); }
      Object.entries(one.words).forEach(([id, value]) => { p.byId(id).value = value; });
      j.ending = 'held';
      act(one.save)(p);
      await settle();
      assert.strictEqual(field().readOnly, true, `${name}: from the press on`);
      const { out, state } = p.kept();
      p.leave();
      p.window.solPlaces = { arriving: () => state, arrivingOut: () => out, drew() {}, risk: () => null };
      await p.arrive('/app/agents/');
      assert.deepStrictEqual([field().value, field().readOnly], [Object.values(one.words)[0], true], `${name}: as at the press`);
      act(one.save)(p);
      await settle();
      const { length } = j.changes;
      const [call] = j.changes;
      call.answer(...(answer === 'taken' ? [j.make(call)] : [{ error: 'no', reason_code: 'relay_invalid' }, 409]));
      await settle();
      await pass(p, 6000);
      assert.deepStrictEqual([length, p.kept().unfinished, field()?.readOnly || false], [1, answer === 'refused', false], `${name}: ${answer}`);
      p.leave();
    }
  });

  await test('a name that wasn\'t saved outlives a Back that closes the question, and not a no', async () => {
    const { p } = await pressed(CHANGES['a key\'s name'], 'refused');
    const names = () => p.kept().state.names.map(([, name]) => name);
    const had = names();
    assert.strictEqual(had.length, 1);
    p.press(p.q('[data-rename]'));
    await settle();
    p.window.fire({ type: 'popstate', state: p.entry().state });
    await settle();
    assert.ok(!p.q('.convey-question'));
    assert.deepStrictEqual([names(), p.kept().unfinished], [had, true], 'the owner never said no');
  });

  await test('a saved domain counts as saved until what the journal has is on the page', async () => {
    const { p: own } = await keepingPage({ byo: { hostname: null, enabled: false } });
    await LANE('byo')(own);
    if (own.q('[data-action="byo-setup"]')) { act('byo-setup')(own); await settle(); }
    own.byId('byo-hostname').value = 'jurnal.example.test';
    // The page's own reads: the journal's state answers, and what is drawn with it doesn't yet.
    own.doc.hidden = true;
    own.doc.dispatch(own.doc, { type: 'visibilitychange' });
    own.doc.hidden = false;
    own.holds.push((call) => call.method === 'GET' && call.url === '/app/agents/api/memories');
    act('byo-save')(own);
    await settle();
    const field = own.byId('byo-hostname');
    const typed = field && field.value !== field.defaultValue;
    const { unfinished, out } = own.kept();
    assert.ok(!unfinished || own.window.SolWrites.standing(out) === 'saved', `${typed}, ${unfinished}`);
  });

  await test('another server address, typed after a save nobody can vouch for, isn\'t saved by that one\'s late answer', async () => {
    const { p, j } = await pressed(CHANGES['your server'], 'held');
    const stands = () => p.window.SolWrites.standing(p.kept().out);
    p.byId('byo-relay-address').value = '198.51.100.7';
    j.changes[0].answer(j.make(j.changes[0]));
    await settle();
    assert.deepStrictEqual([p.kept().unfinished, stands()], [true, null], 'only the first one is saved');
  });

  await test('turning the domain off and removing it are one at a time', async () => {
    const start = { byo: { ...BYO, enabled: true } };
    for (const [first, second] of [['byo-off', 'byo-remove'], ['byo-remove', 'byo-off']]) {
      const { p, j } = await keepingPage(start);
      await LANE('byo')(p);
      j.ending = 'held';
      act(first)(p);
      if (p.q('.convey-question')) answerQuestion(p);
      await settle();
      assert.ok(waits(p.q(`[data-action="${second}"]`)), `${first}: the other one waits`);
      act(second)(p);
      await settle();
      assert.ok(j.changes.length === 1 && !p.q('.convey-question'), `${first}: and starts nothing`);
      j.changes[0].answer({ reason_code: 'byo_transition_failed', error: 'journal says no' }, 409);
      await settle();
      assert.ok(!waits(p.q(`[data-action="${second}"]`)) && !waits(p.q(`[data-action="${first}"]`)), `${first}: both are free again`);
    }
  });

  await test('what was found out about one domain is not said of the next', async () => {
    const { p, j } = await keepingPage({ byo: BYO, dns: { verdict: 'admitted', addresses: ['203.0.113.24'], diagnostics: [] } });
    await LANE('byo')(p);
    act('byo-dns-check')(p);
    await settle();
    const found = p.window.JournalI18n.renderEnglish('journal.window.agents.visible.text.both.records.found');
    const says = () => p.q('.byo-setup, .lane-body').textContent.includes(found);
    assert.ok(says(), 'both records are there');
    j.ending = 'held';
    asked('[data-action="byo-remove"]')(p);
    await settle();
    p.press(p.q('[data-action="connect"]'));
    await settle();
    j.changes[0].answer(j.make(j.changes[0]));
    await settle();
    p.press(p.q('button[data-close-modal]'));
    j.dns = null;
    j.byo = { ...BYO, hostname: 'other.example.test' };
    p.setLink(true);
    p.setLink(false);
    await settle();
    assert.ok(p.q('#agents-view').textContent.includes('other.example.test') && !says(), 'nobody has looked at the next one yet');
  });

  await test('registering one address holds no button of the next', async () => {
    const { p, j } = await keepingPage({ byo: { hostname: null, enabled: false } });
    await LANE('byo')(p);
    if (p.q('[data-action="byo-setup"]')) { act('byo-setup')(p); await settle(); }
    p.byId('byo-hostname').value = 'jurnal.example.test';
    j.ending = (call, commit) => { if (call.url.endsWith('/api/byo')) call.answer(commit()); };
    act('byo-save')(p);
    await settle();
    assert.ok(j.changes.length === 2 && waits(p.q('[data-action="byo-register"]')), `saved, and being registered (${j.changes.length} sent)`);
    asked('[data-action="byo-remove"]')(p);
    await settle();
    if (p.q('[data-action="byo-setup"]')) { act('byo-setup')(p); await settle(); }
    assert.ok(Boolean(p.byId('byo-hostname')) && !waits(p.q('[data-action="byo-save"]')), 'another address can be saved');
    p.byId('byo-hostname').value = 'journal.example.test';
    act('byo-save')(p);
    await settle();
    assert.ok(j.byo.hostname === 'journal.example.test', `and is (${j.byo.hostname})`);
  });

  // ---- coming back

  // Another view takes the page, and the owner returns to the address that was kept.
  const comeBack = async (p, j) => {
    // On a back the browser is at the next page by the time the view is asked.
    p.window.history.pushState({}, '', '/app/home/');
    const { state: place, href } = p.kept();
    p.leave();
    j.changes.length = 0;
    const back = await boot(env, href, { answers: j.answers, place });
    assert.deepStrictEqual([back.ready, j.changes.length], [['content'], 0], 'drawn once, and nothing is sent');
    return back;
  };
  const type = (p, id, text) => {
    const field = p.byId(id);
    field.focus();
    field.value = text;
    p.doc.dispatch(field, { type: 'input' });
  };
  const OLDER = Array.from({ length: 5 }, (_, i) => ({ ...MEMORY, segment: `0${i + 1}0000_1`, content: `note ${i}` }));

  await test('the owner comes back to each of agents\' own pages, and its way up leads to the first one', async () => {
    for (const [open, heading] of [
      [agentPage('oauth:g2'), 'Codex'],
      [async (p) => { p.press(p.q('[data-route="activity"]')); await settle(); }, 'activity'],
      [async (p) => { await agentPage('oauth:g1')(p); p.press(p.q('[data-memories]')); await settle(); }, 'Claude'],
    ]) {
      const { p, j } = await keepingPage({ memories: [MEMORY, SECOND, ...OLDER], pageSize: 3 });
      p.window.scrollY = 420;
      await open(p);
      const title = p.q('h1').textContent;
      assert.ok(title.toLowerCase().includes(heading.toLowerCase()), title);
      const back = await comeBack(await comeBack(p, j), j);
      assert.strictEqual(back.q('h1').textContent, title);
      back.window.scrollY = 30;
      back.press(back.q('.sol-parent'));
      await settle();
      if (!back.q('[data-agents-heading]')) { back.press(back.q('.sol-parent')); await settle(); }
      assert.ok(back.q('[data-agents-heading]'), 'the first page');
      assert.strictEqual(back.window.scrollY, 420, 'where it was');
    }
  });

  await test('as many memories as were on the page are there again, and one that was opened is', async () => {
    const { p, j } = await keepingPage({ memories: [MEMORY, SECOND, ...OLDER.slice(0, 4), { ...OLDER[4], content: 'long '.repeat(80) }], pageSize: 3 });
    await agentPage('oauth:g1')(p);
    p.press(p.q('[data-memories]'));
    await settle();
    p.press(p.q('[data-memories-older]'));
    await settle();
    p.press(p.q('[data-memory-open]'));
    const rows = p.qa('.mem').length;
    assert.ok(rows === 6 && !p.q('[data-memory-open]'), `${rows}`);
    const back = await comeBack(p, j);
    assert.deepStrictEqual([back.qa('.mem').length, back.q('[data-memory-open]')], [6, null]);
    assert.strictEqual(new Set(back.qa('.mem').map((row) => row.dataset.place)).size, 6, 'each row has a name of its own');
  });

  await test('activity comes back with the filters in effect and the ones only picked, which are marked as waiting', async () => {
    const { p, j } = await keepingPage();
    p.press(p.q('[data-route="activity"]'));
    await settle();
    const waiting = (page) => !page.q('[data-filters-waiting]').hidden;
    p.byId('a-outcome').value = 'served';
    act('filter-activity')(p);
    await settle();
    assert.strictEqual(waiting(p), false);
    p.byId('a-from').value = '2026-11-01';
    p.doc.dispatch(p.byId('a-from'), { type: 'change' });
    assert.strictEqual(waiting(p), true);
    const back = await comeBack(p, j);
    assert.deepStrictEqual([back.byId('a-outcome').value, back.byId('a-from').value, waiting(back)], ['served', '2026-11-01', true]);
    const asked = back.calls.filter((call) => call.url.startsWith('/app/agents/api/activity')).map((call) => call.url).at(-1);
    assert.ok(asked.includes('served') && !asked.includes('from='), asked);
  });

  await test('older requests join the list and its totals, and stay through a refresh and a return', async () => {
    const { p, j } = await keepingPage();
    const row = (day) => ({ ...ENTRY, timestamp: `2026-11-${day}T09:00:00Z` });
    j.requests = (u) => ({
      '': { entries: [row('03')], counts: { served: 1 }, examination_complete: false, next: { day: '20261103', segment: '090000_1' } },
      // None of what this page read matched.
      '20261103/090000_1': { entries: [], counts: {}, examination_complete: false, next: { day: '20261102', segment: '100000_1' } },
      '20261102/100000_1': { entries: [row('02'), row('01')], counts: { served: 1, error: 1 }, examination_complete: true, next: null },
    }[[u.searchParams.get('after_day'), u.searchParams.get('after_segment')].filter(Boolean).join('/')]);
    const rows = (page) => page.qa('[data-activity-index]').length;
    const tallies = (page) => page.qa('[data-tally]').map((el) => el.getAttribute('data-tally')).sort().join();
    p.press(p.q('[data-route="activity"]'));
    await settle();
    assert.deepStrictEqual([rows(p), tallies(p), Boolean(p.q('.summary-note'))], [1, 'served', true]);
    await keyPress(p, p.q('[data-activity-older]'));
    assert.deepStrictEqual([rows(p), tallies(p)], [3, 'error,served']);
    assert.ok(!p.q('[data-activity-older]') && !p.q('.summary-note'), 'that is all of them');
    assert.strictEqual(p.doc.activeElement?.getAttribute('data-activity-index'), '1', 'the first that came has the focus');
    for (const hidden of [true, false]) {
      p.doc.hidden = hidden;
      p.doc.dispatch(p.doc, { type: 'visibilitychange' });
      await settle();
    }
    assert.strictEqual(rows(p), 3, 'a refresh');
    const back = await comeBack(p, j);
    assert.strictEqual(rows(back), 3, 'a return');
    back.press(back.q('.sol-parent'));
    await settle();
    assert.strictEqual(rows(back), 0);
    back.window.history.back();
    await settle();
    assert.strictEqual(rows(back), 3, 'Back');
  });

  await test('activity reads on past a page where nothing matched, and keeps what came when a read fails', async () => {
    const { p, j } = await keepingPage();
    const at = { day: '20261103', segment: '090000_1' }, later = { day: '20261102', segment: '090000_1' };
    let fails = false;
    j.requests = (u) => {
      if (!u.searchParams.get('after_day')) return { entries: [], counts: {}, examination_complete: false, next: at };
      if (u.searchParams.get('after_day') === at.day) return { entries: [ENTRY], counts: { served: 1 }, examination_complete: false, next: later };
      if (fails) throw new Error('the journal is busy');
      return { entries: [{ ...ENTRY, timestamp: '2026-11-01T09:00:00Z' }], counts: { served: 1 }, examination_complete: true, next: null };
    };
    p.press(p.q('[data-route="activity"]'));
    await settle();
    assert.strictEqual(p.qa('[data-activity-index]').length, 1, 'not "nothing matches"');
    p.press(p.q('[data-activity-older]'));
    await settle();
    assert.strictEqual(p.qa('[data-activity-index]').length, 2);
    fails = true;
    const back = await comeBack(p, j);
    assert.strictEqual(back.qa('[data-activity-index]').length, 1);
    assert.ok(back.q('[data-activity-older]'), 'the rest can be asked for again');
  });

  await test('a request names a facet by its title and links the activity it read', async () => {
    const id = '0f0e0d0c-0b0a-4908-8706-050403020100', gone = '1f0e0d0c-0b0a-4908-8706-050403020100';
    const facets = [{ id, name: 'work', title: 'day job' }];
    const entry = { ...ENTRY, tool: 'get_activity_sources', request: { arguments: { speaker: 'owner', facet: id } },
      result: { targets: [`facet:${id}/day:20261103/activity:standup_1`, `facet:${id}`, `facet:${gone}`], targets_truncated: true } };
    const p = await boot(env, '/app/agents/', { answers: journal({
      'GET /app/agents/api/state': agentsState({ facets }),
      'GET /app/agents/api/activity': { entries: [entry], counts: { served: 1 }, examination_complete: true },
    }) });
    p.press(p.q('[data-route="activity"]'));
    await settle();
    p.press(p.q('[data-activity-index="0"]'));
    await settle();
    const dialog = p.q('[role="dialog"]');
    const links = dialog.querySelectorAll('a[href]').map((a) => a.getAttribute('href'));
    assert.ok(links.includes('/app/activities/20261103?facet=work#work/standup_1') && links.includes('/app/settings/?facet=work'), links.join(' '));
    // The request as it was sent stays under the technical details.
    const said = dialog.textContent.replace(dialog.querySelector('details').textContent, '');
    assert.ok(said.includes('day job') && said.includes(p.window.JournalI18n.render('journal.window.agents.activity.asked.speaker.owner')), said);
    assert.ok(!said.includes(id) && !said.includes(gone), said);
  });

  await test('a return reads the activity with the filters it had before the page is drawn', async () => {
    const asked = [];
    const read = async (url) => { asked.push(url); };
    const { p } = await keepingPage();
    await p.window.SolViews.needs('agents', { pathname: '/app/agents/', search: '', hash: '#activity', place: { filters: { outcome: 'served', tool: '', agent: '', from: '', to: '' } } }, read);
    assert.ok(asked.some((url) => url.includes('activity') && url.includes('outcome=served')), asked.join());
  });

  await test('a return that could not be read tells the page it has come once a try does', async () => {
    const { p, j } = await keepingPage();
    await agentPage('oauth:g2')(p);
    const title = p.q('h1').textContent;
    const { state: place, href } = p.kept();
    p.leave();
    const back = makePage(env, href, { answers: j.answers, place });
    back.statuses.push([(call) => call.url === '/app/agents/api/state', 500]);
    back.loadScript();
    back.place();
    await back.mount();
    await settle();
    assert.deepStrictEqual(back.ready, ['error']);
    back.statuses.length = 0;
    back.press(back.q('[data-action="reload"]'));
    await settle();
    assert.deepStrictEqual([back.ready, back.q('h1').textContent], [['error', 'content'], title]);
  });

  await test('a return that could not be read comes by itself once the journal answers', async () => {
    const { p, j } = await keepingPage();
    await agentPage('oauth:g2')(p);
    const title = p.q('h1').textContent;
    const { state: place, href } = p.kept();
    p.leave();
    const back = makePage(env, href, { answers: j.answers, place });
    back.statuses.push([(call) => call.url === '/app/agents/api/state', 500]);
    back.loadScript();
    back.place();
    await back.mount();
    await settle();
    await pass(back, 20000);
    assert.strictEqual(back.ready.includes('content'), false);
    back.statuses.length = 0;
    await pass(back, 20000);
    assert.deepStrictEqual([back.ready.at(-1), back.q('h1').textContent], ['content', title]);
  });

  await test('a back or forward to one of agents\' own pages opens it at its address', async () => {
    const { p } = await keepingPage({ memories: [MEMORY, SECOND, ...OLDER], pageSize: 3 });
    await agentPage('oauth:g1')(p);
    const pages = [p.q('h1').textContent];
    p.press(p.q('[data-memories]'));
    await settle();
    pages.push(p.q('h1').textContent);
    assert.notStrictEqual(pages[0], pages[1]);
    const { hash } = p.window.location;
    assert.ok(hash.startsWith('#memories/'), hash);
    for (let trip = 0; trip < 2; trip += 1) {
      p.window.history.back();
      await settle();
      assert.strictEqual(p.q('h1').textContent, pages[0], 'the page before it');
      p.window.history.go(1);
      await settle();
      assert.deepStrictEqual([p.window.location.hash, p.q('h1').textContent, p.qa('.mem').length], [hash, pages[1], 3], `trip ${trip}`);
    }
  });

  await test('an address typed for the owner\'s own domain is there again, twice, and also after another page of agents', async () => {
    const { p, j } = await keepingPage({ byo: { hostname: null, enabled: false } });
    await LANE('byo')(p);
    if (p.q('[data-action="byo-setup"]')) { act('byo-setup')(p); await settle(); }
    type(p, 'byo-hostname', 'jurnal.exam');
    await agentPage('oauth:g2')(p);
    assert.strictEqual(p.kept().unfinished, true, 'typed on the page behind this one');
    p.press(p.q('.sol-parent'));
    await settle();
    assert.strictEqual(p.byId('byo-hostname').value, 'jurnal.exam');
    let back = p;
    for (let trip = 1; trip <= 2; trip += 1) {
      back = await comeBack(back, j);
      assert.deepStrictEqual([back.byId('byo-hostname').value, back.kept().unfinished], ['jurnal.exam', true], `trip ${trip}`);
    }
    type(back, 'byo-hostname', '');
    assert.strictEqual(back.kept().unfinished, false);
  });

  await test('words whose field has something newer by now are shown beside it, until they are discarded', async () => {
    const own = { ...BYO, relay: { address: '203.0.113.24', port: 22, state: 'connected' } };
    for (const [start, id, change] of [
      [{ byo: { hostname: null, enabled: false } }, 'byo-hostname', (j) => { j.byo = { ...BYO, hostname: 'other.example.test' }; }],
      [{ byo: own }, 'byo-relay-address', (j) => { j.byo = { ...own, relay: { ...own.relay, address: '198.51.100.7' } }; }],
    ]) {
      const { p, j } = await keepingPage(start);
      await LANE('byo')(p);
      if (p.q('[data-action="byo-setup"]')) { act('byo-setup')(p); await settle(); }
      type(p, id, 'my own words');
      change(j);
      const back = await comeBack(p, j);
      const box = back.q('[data-words-over]');
      assert.ok(box?.textContent.includes('my own words') && back.byId(id)?.value !== 'my own words', id);
      assert.strictEqual(back.kept().unfinished, true);
      const again = await comeBack(back, j);
      assert.ok(again.q('[data-words-over]')?.textContent.includes('my own words'), 'and again');
      const drop = again.q('[data-words-drop]');
      drop.focus();
      again.press(drop);
      await settle();
      assert.deepStrictEqual([again.q('[data-words-over]'), again.kept().unfinished], [null, false]);
      assert.strictEqual(again.doc.activeElement, again.q('h1'));
    }
  });

  await test('permission picks that aren\'t saved are asked about on every way off the page, and never brought back', async () => {
    const ways = {
      'the way up': (p) => p.press(p.q('.sol-parent')),
      'all its memories': (p) => p.press(p.q('[data-memories]')),
      'its requests': (p) => p.press(p.q('[data-activity-connection]')),
    };
    for (const [name, leave] of Object.entries(ways)) {
      const { p } = await keepingPage({ memories: [MEMORY, SECOND, ...OLDER], pageSize: 3 });
      await agentPage('oauth:g1')(p);
      const box = () => p.qa('input[name=category]').find((node) => node.value === 'calendar');
      const drawn = box().checked;
      box().checked = !drawn;
      p.doc.dispatch(box(), { type: 'change' });
      assert.strictEqual(p.blocks(), true, name);
      const title = p.q('h1').textContent;
      leave(p);
      await pass(p, 1);
      answerQuestion(p, null);
      await settle();
      assert.deepStrictEqual([p.q('h1').textContent, box().checked, p.q('.convey-question')], [title, !drawn, null], `${name}: no stays`);
      leave(p);
      await leavePicks(p);
      assert.ok(p.q('h1').textContent !== title && !p.blocks(), `${name}: yes goes on`);
    }
    const { p, j } = await keepingPage();
    await agentPage('oauth:g1')(p);
    const before = p.qa('input[name=category]').map((node) => node.checked);
    p.qa('input[name=category]').forEach((node) => { node.checked = !node.checked; });
    assert.ok(!/calendar|transcripts|category/.test(JSON.stringify(p.kept())), 'no pick is in what is kept');
    const back = await comeBack(p, j);
    assert.deepStrictEqual([back.qa('input[name=category]').map((node) => node.checked), back.blocks()], [before, false]);
  });

  await test('permissions picked while a back waits for the journal are asked about before the page turns', async () => {
    for (const first of [false, true]) for (const yes of [false, true]) {
      const { p } = await keepingPage();
      await agentPage('oauth:g1')(p);
      const box = (value) => p.qa('input[name=category]').find((node) => node.value === value);
      const pick = (value) => { box(value).checked = !box(value).checked; p.doc.dispatch(box(value), { type: 'change' }); };
      const title = p.q('h1').textContent;
      if (first) pick('calendar');
      const waiting = [];
      const say = async () => { waiting.splice(0).forEach((resolve) => resolve('same')); await settle(); await pass(p, 1); };
      p.window.solDashboardLock = { ...p.window.solDashboardLock, sameJournal: () => new Promise((resolve) => { waiting.push(resolve); }) };
      p.window.history.back();
      await settle();
      if (first) await leavePicks(p);
      assert.deepStrictEqual([p.q('.convey-question'), waiting.length, p.q('h1').textContent], [null, 1, title], 'the page stays up until the journal has said');
      pick('transcripts');
      const picked = p.qa('input[name=category]').map((node) => node.checked);
      await say();
      assert.ok(p.q('.convey-question'), 'asked about what was picked since');
      answerQuestion(p, yes ? undefined : null);
      await pass(p, 1);
      await say();
      assert.strictEqual(p.q('.convey-question'), null, 'and only once');
      if (yes) assert.ok(p.q('[data-agents-heading]') && !p.blocks());
      else assert.deepStrictEqual([p.q('h1').textContent, p.qa('input[name=category]').map((node) => node.checked), p.blocks()], [title, picked, true]);
      assert.strictEqual(p.writes().length, 0);
    }
  });

  await test('picks given up for a step that then fails leave the page as the journal has it, options and all', async () => {
    const { p } = await keepingPage();
    await agentPage('oauth:g1')(p);
    const drawn = () => [p.byId('facet-field').classList.contains('hidden'), ...p.qa('input[name=category], #all-facets').map((node) => `${node.value} ${node.checked} ${node.disabled}`),
      ...p.qa('label[data-option-of]').map((node) => node.classList.contains('hidden'))];
    const before = drawn();
    ['input[name=category][value=body]', 'input[name=category][value=transcripts]', '#all-facets'].forEach((name) => {
      const box = p.q(name);
      box.checked = !box.checked;
      p.doc.dispatch(box, { type: 'change' });
    });
    assert.notDeepStrictEqual(drawn(), before);
    p.holds.push((call) => { if (!call.url.startsWith('/app/agents/api/activity')) return false; Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch'))); return true; });
    p.press(p.q('[data-activity-connection]'));
    await leavePicks(p);
    assert.ok(p.q('[data-save-permission]'), 'still on the page of the agent');
    assert.deepStrictEqual(drawn(), before);
  });

  await test('picks that are on their way aren\'t asked about, and ones the journal refused are', async () => {
    const { p, j } = await keepingPage();
    await agentPage('oauth:g1')(p);
    j.ending = () => {};
    const box = p.qa('input[name=category]').find((node) => node.value === 'calendar');
    box.checked = !box.checked;
    p.press(p.q('[data-save-permission]'));
    await settle();
    assert.deepStrictEqual([j.changes.length, p.blocks()], [1, false]);
    j.changes[0].answer({ reason_code: 'permission_conflict', error: 'journal says no' }, 409);
    await settle();
    assert.strictEqual(p.blocks(), true);
  });

  await test('the title comes first, and under it, once in the view, that an agent reads only what it may', async () => {
    const { p } = await keepingPage();
    const line = said(p, 'journal.window.agents.visible.text.whichever.way.an.agent.uses.it');
    const [title, under] = p.byId('agents-view').children;
    assert.deepStrictEqual([title.tagName, under.textContent], ['H1', line]);
    assert.strictEqual(p.qa('p').filter((node) => node.textContent === line).length, 1);
  });

  // The bar for what isn't saved on an agent's page: how many it says, or 0 where it isn't shown.
  // The form has one "save", in its own row until there is a bar.
  const unsavedText = (p, count) => said(p, 'journal.window.agents.permission.unsaved.count', [['quantity', p.window.JournalI18n.cardinalQuantity(count)], ['count', String(count)]]);
  function unsaved(p) {
    const bar = p.q('[data-unsaved-bar]');
    const saves = p.qa('[data-save-permission]');
    assert.ok(bar && saves.length === 1, 'the page has the bar and one "save"');
    assert.strictEqual(bar.contains(saves[0]), !bar.hidden, 'save is in the bar while that shows');
    assert.ok(saves[0].checkVisibility(), 'and can be reached either way');
    if (bar.hidden) return 0;
    const count = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12].find((n) => p.byId('unsaved-count').textContent === unsavedText(p, n));
    assert.ok(count, 'it says how many');
    return count;
  }
  const spoken = (p) => p.byId('agents-unsaved-said').textContent;
  const undoButton = (p) => p.q('[data-action="undo-permission"]');
  const WIDE = { read: { categories: ['transcripts', 'notes', 'body', 'womens_health', 'places', 'places_approx'], scope: { kind: 'whole_journal' } } };
  const wideAgents = () => ({ agents: [CLAUDE, PAUSED].map((row) => ({ ...row, permission: WIDE })) });
  const precise = (p, value) => p.qa('input[name=places_precision]').forEach((radio) => {
    radio.checked = radio.value === value;
    if (radio.checked) p.doc.dispatch(radio, { type: 'change' });
  });

  await test('what isn\'t saved on an agent\'s page is counted as it changes, each choice once, and no more once it is put back', async () => {
    const { p, j } = await keepingPage(wideAgents());
    await agentPage('oauth:g1')(p);
    assert.strictEqual(unsaved(p), 0);
    p.doc.scrolledTo = null;
    tick(p, 'calendar', true);
    assert.strictEqual(unsaved(p), 1);
    assert.strictEqual(p.doc.scrolledTo, 'INPUT', 'the box is brought clear of the bar that comes');
    p.doc.scrolledTo = null;
    tick(p, 'body', false);
    assert.strictEqual(unsaved(p), 2, 'an option that goes with its parent isn\'t one more');
    precise(p, 'full');
    assert.strictEqual(unsaved(p), 3, 'another choice of a set is one');
    assert.strictEqual(p.doc.scrolledTo, null, 'the page moves only as the bar comes');
    const all = p.byId('all-facets');
    const change = (box, on) => { box.checked = on; p.doc.dispatch(box, { type: 'change' }); };
    change(all, false);
    change(p.q('input[name="facet"][value="work"]'), true);
    assert.strictEqual(unsaved(p), 5);
    change(all, true);
    assert.strictEqual(unsaved(p), 3, 'facets under "all of them" are none');
    precise(p, 'approx');
    tick(p, 'body', true);
    tick(p, 'calendar', false);
    assert.strictEqual(unsaved(p), 0);
    assert.strictEqual(p.blocks(), false, 'and leaving asks nothing, the hidden facet included');
    assert.strictEqual(j.changes.length, 0, 'nothing was sent');
  });

  await test('a screen reader hears of changes not saved once, until there are none', async () => {
    const { p } = await keepingPage(wideAgents());
    await agentPage('oauth:g1')(p);
    assert.strictEqual(spoken(p), '');
    tick(p, 'calendar', true);
    assert.strictEqual(spoken(p), unsavedText(p, 1));
    tick(p, 'documents', true);
    assert.strictEqual(unsaved(p), 2);
    assert.strictEqual(spoken(p), unsavedText(p, 1), 'the next ones are shown, not said');
    assert.strictEqual(p.byId('unsaved-count').closest('[aria-live]').getAttribute('aria-live'), 'off');
    tick(p, 'calendar', false);
    tick(p, 'documents', false);
    assert.strictEqual(spoken(p), '');
    tick(p, 'documents', true);
    assert.strictEqual(spoken(p), unsavedText(p, 1), 'and the first one after that is');
    p.press(p.q('[data-route="home"]'));
    await leavePicks(p);
    assert.strictEqual(spoken(p), '', 'nothing of it is left on the next page');
  });

  await test('"undo" puts an agent\'s page back as the journal has it, and focus on what was changed last', async () => {
    const { p, j } = await keepingPage(wideAgents());
    await agentPage('oauth:g1')(p);
    const drawn = () => [p.byId('facet-field').classList.contains('hidden'), ...p.qa('input').map((node) => `${node.id || node.value} ${node.checked} ${node.disabled}`),
      ...p.qa('label[data-option-of]').map((node) => node.classList.contains('hidden'))];
    const before = drawn();
    tick(p, 'calendar', true);
    tick(p, 'body', false);
    precise(p, 'full');
    tick(p, 'notes', false);
    await keyPress(p, undoButton(p));
    assert.deepStrictEqual(drawn(), before);
    assert.strictEqual(unsaved(p), 0);
    lands(p, p.q('input[name="category"][value="notes"]'), 'undo');
    precise(p, 'full');
    await keyPress(p, undoButton(p));
    lands(p, p.q('input[name="places_precision"][value="approx"]'), 'undo of a set of choices: the one that is saved');
    await keyPress(p, p.q('[data-perm-preset="everyday"]'));
    assert.ok(unsaved(p) > 1, 'a preset changes several');
    await keyPress(p, undoButton(p));
    assert.deepStrictEqual(drawn(), before);
    assert.strictEqual(p.doc.activeElement.tagName, 'INPUT', `undo of a preset: a box it changed (${where(p)})`);
    assert.deepStrictEqual([j.changes.length, p.blocks()], [0, false]);
  });

  await test('what a new agent\'s page starts with isn\'t saved: it counts, and "undo" leaves nothing ticked', async () => {
    const { p, j } = await keepingPage({ agents: [CLAUDE, PAUSED] });
    await agentPage('oauth:g1')(p);
    const start = permissionKinds.filter((kind) => kind.checked_by_default).length;
    const kinds = () => p.qa('input[name="category"]').filter((box) => box.checked).length;
    assert.deepStrictEqual([kinds(), unsaved(p)], [start, start]);
    assert.strictEqual(p.blocks(), false, 'leaving asks nothing about what the owner didn\'t pick');
    tick(p, 'calendar', false);
    assert.deepStrictEqual([unsaved(p), p.blocks()], [start - 1, true]);
    tick(p, 'calendar', true);
    assert.deepStrictEqual([unsaved(p), p.blocks()], [start, false]);
    await keyPress(p, undoButton(p));
    assert.deepStrictEqual([kinds(), unsaved(p), p.blocks()], [0, 0, false]);
    assert.strictEqual(p.doc.activeElement.tagName, 'INPUT', `undo: a box it changed (${where(p)})`);
    const bar = p.q('[data-unsaved-bar]');
    p.press(p.q('[data-suggestions-switch]'));
    await settle();
    assert.ok(p.q('[data-unsaved-bar]') !== bar, 'the page was drawn again');
    assert.deepStrictEqual([kinds(), unsaved(p)], [0, 0], 'and they don\'t come back');
    tick(p, 'notes', true);
    assert.strictEqual(unsaved(p), 1);
    await keyPress(p, p.q('[data-save-permission]'));
    assert.deepStrictEqual(j.agents.find((agent) => agent.id === 'g1').permission.read.categories, ['notes'], 'as many as it said');
  });

  await test('a box put back while its save is on the way is a change not saved, and leaving asks', async () => {
    for (const agents of [wideAgents().agents, [CLAUDE, PAUSED]]) {
      const { p, j } = await keepingPage({ agents });
      await agentPage('oauth:g1')(p);
      const held = agents[0].permission?.read.categories || [];
      tick(p, 'calendar', true);
      j.ending = () => {};
      await keyPress(p, p.q('[data-save-permission]'));
      assert.strictEqual(p.blocks(), false, 'what was sent is on its way');
      const sent = unsaved(p);
      for (const box of p.qa('input[name="category"]')) tick(p, box.value, held.includes(box.value));
      assert.deepStrictEqual([unsaved(p) > 0, p.blocks()], [true, true]);
      for (const word of JSON.parse(j.changes[0].body).categories) tick(p, word, true);
      assert.deepStrictEqual([unsaved(p), p.blocks()], [sent, false], 'picked as it was sent again');
      for (const box of p.qa('input[name="category"]')) tick(p, box.value, held.includes(box.value));
      j.changes[0].answer({ reason_code: 'permission_conflict', error: 'journal says no' }, 409);
      await settle();
      assert.deepStrictEqual([unsaved(p), p.blocks()], [0, false], 'refused, and as the journal has it');
    }
  });

  await test('an agent the owner lets see nothing starts with nothing ticked from then on, and others as before', async () => {
    const { p, j } = await keepingPage({ tiles: true, agents: [{ ...CLAUDE, permission: WIDE, tiles: false }, { ...PAUSED, tiles: false }] });
    const kinds = () => p.qa('input[name="category"]').filter((box) => box.checked).length;
    await agentPage('oauth:g1')(p);
    for (const box of p.qa('input[name="category"]')) tick(p, box.value, false);
    await keyPress(p, p.q('[data-save-permission]'));
    assert.strictEqual(j.agents.find((agent) => agent.id === 'g1').permission, null);
    await agentPage('oauth:g1')(p);
    assert.deepStrictEqual([kinds(), unsaved(p)], [0, 0]);
    p.press(p.q('[data-route="home"]'));
    await settle();
    await agentPage('oauth:g2')(p);
    assert.ok(kinds() > 0);
    await keyPress(p, undoButton(p));
    for (const key of ['oauth:g1', 'oauth:g2']) {
      p.press(p.q('[data-route="home"]'));
      await settle();
      await agentPage(key)(p);
      assert.deepStrictEqual([kinds(), unsaved(p)], [0, 0], key);
    }
  });

  await test('the bar stays with its count while a save is out and where it is refused, and goes with the page once it is made', async () => {
    const { p, j } = await keepingPage(wideAgents());
    await agentPage('oauth:g1')(p);
    tick(p, 'calendar', true);
    j.ending = () => {};
    await keyPress(p, p.q('[data-save-permission]'));
    assert.strictEqual(unsaved(p), 1);
    assert.deepStrictEqual([p.q('[data-save-permission]'), undoButton(p)].map((node) => node.getAttribute('aria-busy')), ['true', 'true']);
    p.press(undoButton(p));
    assert.ok(ticked(p, 'calendar'), 'what was sent isn\'t taken back while it is out');
    j.changes[0].answer({ reason_code: 'permission_conflict', error: 'journal says no' }, 409);
    await settle();
    assert.strictEqual(unsaved(p), 1);
    notBusy(p.q('[data-save-permission]'), 'save');
    notBusy(undoButton(p), 'undo');
    lands(p, p.q('[data-save-permission]'), 'a refused save');
    j.ending = 'ok';
    await keyPress(p, p.q('[data-save-permission]'));
    assert.ok(j.agents.find((agent) => agent.id === 'g1').permission.read.categories.includes('calendar'));
    lands(p, row(p, 'oauth:g1'), 'a made one');
    assert.strictEqual(spoken(p), '');
  });

  await test('a redraw keeps the bar, its count and the focus in it', async () => {
    const { p } = await keepingPage(wideAgents());
    await agentPage('oauth:g1')(p);
    tick(p, 'calendar', true);
    undoButton(p).focus();
    const bar = p.q('[data-unsaved-bar]');
    p.press(p.q('[data-suggestions-switch]'));
    await settle();
    assert.ok(p.q('[data-unsaved-bar]') !== bar, 'the page was drawn again');
    assert.strictEqual(unsaved(p), 1);
    lands(p, undoButton(p), 'undo');
  });

  await test('"undo" after a save nobody could confirm shows it once the journal has it, as saved', async () => {
    const { p, j } = await pressed(CHANGES['what an agent may see'], 'never');
    await pass(p, 1000);
    assert.ok(unsaved(p) > 0, 'not known to be saved');
    await keyPress(p, undoButton(p));
    assert.deepStrictEqual([unsaved(p), ticked(p, 'places')], [0, false]);
    j.make(j.changes[0]);
    p.setLink(true);
    await pass(p, 1000);
    p.setLink(false);
    await pass(p, 3000);
    assert.deepStrictEqual([unsaved(p), ticked(p, 'places')], [0, true]);
  });

  await test('picks on one agent\'s page are asked about while the same ones for another are on their way', async () => {
    const { p, j } = await keepingPage();
    const pick = () => {
      const box = p.qa('input[name=category]').find((node) => node.value === 'calendar');
      box.checked = !box.checked;
      p.doc.dispatch(box, { type: 'change' });
    };
    await agentPage('oauth:g1')(p);
    j.ending = () => {};
    pick();
    p.press(p.q('[data-save-permission]'));
    await settle();
    p.press(p.q('.sol-parent'));
    await settle();
    await agentPage('oauth:g2')(p);
    assert.strictEqual(p.blocks(), false, 'nothing is picked here yet');
    pick();
    assert.strictEqual(p.blocks(), true);
  });

  await test('a page still opening is given up before picks are asked about, and never when there are none', async () => {
    for (const [mode, picked, given] of [['push', true, ['cancelled']], ['pop', true, []], ['push', false, []]]) {
      const why = `${mode}, ${picked ? 'picks' : 'none'}`;
      const { p } = await keepingPage();
      await agentPage('oauth:g1')(p);
      if (picked) {
        const box = p.qa('input[name=category]')[0];
        box.checked = !box.checked;
        p.doc.dispatch(box, { type: 'change' });
      }
      const ended = [];
      const { current } = p.window.solMoves || {};
      p.window.solMoves = { ...p.window.solMoves, current: () => (ended.length ? null : { asked: true, committed: false, mode, end: (how) => ended.push(how) }) };
      p.press(p.q('.sol-parent'));
      assert.deepStrictEqual(ended, given, `${why}: before the question`);
      p.window.solMoves.current = current || (() => null);
      await pass(p, 1);
      assert.strictEqual(Boolean(p.q('.convey-question')), picked, why);
    }
  });

  await test('opening an agent that was connected again asks about the picks behind the dialog', async () => {
    const { p, j } = await keepingPage();
    await agentPage('oauth:g1')(p);
    const calendar = () => p.qa('input[name=category]').find((node) => node.value === 'calendar');
    const had = calendar().checked;
    calendar().checked = !had;
    p.doc.dispatch(calendar(), { type: 'change' });
    p.press(p.q('[data-again]'));
    await settle();
    p.press(p.q('.modal [data-agent="claude-code"]'));
    await settle();
    if (!j.code) { act('new-code')(p); await settle(); }
    const { door } = j.code;
    j.code = null;
    j.agents = j.agents.map((row) => (row.id === 'g1' ? { ...row, door, paired_at: '2026-11-14T12:01:00Z' } : row));
    await pass(p, 6000);
    const open = () => p.q('[data-action="open-connection"]');
    assert.ok(open(), 'the dialog says it is connected');
    for (const [answer, now] of [[null, !had], [true, had]]) {
      p.press(open());
      await pass(p, 1);
      answerQuestion(p, answer);
      await pass(p, 1);
      assert.deepStrictEqual([calendar().checked, Boolean(open()), p.blocks(), j.changes.filter((call) => call.method === 'PUT').length], [now, answer === null, answer === null, 0], String(answer));
    }
  });

  await test('an address saved in small letters is not called unsaved, and another one is', async () => {
    for (const [has, beside] of [['journal.example.test', 0], ['other.example.test', 1]]) {
      const { p, j } = await keepingPage({ byo: { hostname: null, enabled: false } });
      await LANE('byo')(p);
      if (p.q('[data-action="byo-setup"]')) { act('byo-setup')(p); await settle(); }
      type(p, 'byo-hostname', 'Journal.example.test');
      j.byo = { ...BYO, hostname: has };
      const back = await comeBack(p, j);
      assert.deepStrictEqual([back.qa('[data-words-over]').length, back.kept().unfinished], [beside, beside === 1], has);
    }
  });

  await test('a return that could not be read keeps the page and the filters it was for', async () => {
    const { p, j } = await keepingPage();
    p.press(p.q('[data-route="activity"]'));
    await settle();
    p.byId('a-outcome').value = 'served';
    act('filter-activity')(p);
    await settle();
    const { state: place, href } = p.kept();
    p.leave();
    const back = makePage(env, href, { answers: j.answers, place });
    back.statuses.push([(call) => call.url === '/app/agents/api/state', 500]);
    back.loadScript();
    back.place();
    await back.mount();
    await settle();
    const kept = back.kept();
    const part = ({ filters, picks, memories }) => ({ filters, picks, memories });
    assert.deepStrictEqual([kept.href, part(kept.state)], [undefined, part(place)]);
    assert.strictEqual(kept.state.filters.outcome, 'served');
  });

  await test('an agent that has gone says so on the first page, on a return and by its own address', async () => {
    const { p, j } = await keepingPage();
    await agentPage('oauth:g1')(p);
    j.agents = j.agents.filter((item) => item.id !== 'g1');
    const back = await comeBack(p, j);
    const direct = await boot(env, '/app/agents/#agent/oauth/g1', { answers: j.answers });
    for (const page of [back, direct]) assert.ok(page.q('[data-agent-gone]') && page.q('[data-agents-heading]') && page.window.location.hash === '');
    await agentPage('oauth:g2')(back);
    back.press(back.q('.sol-parent'));
    await settle();
    assert.strictEqual(back.q('[data-agent-gone]'), null, 'told once');
  });

  await test('a way of connecting comes back without a dialog or a code, and nothing is kept but what is named here', async () => {
    const { p, j } = await keepingPage({ me: true });
    await LANE('me')(p);
    p.press(p.q('[data-action="connect"]'));
    await settle();
    p.press(p.q('[data-agent="codex"]'));
    await settle();
    const code = codeShown(p);
    assert.ok(code.startsWith('CODE'), 'the code is on the page');
    const kept = p.kept();
    assert.ok(!JSON.stringify(kept).includes(code) && !JSON.stringify(kept).includes('CODE'));
    assert.deepStrictEqual(Object.keys(kept.state).sort(), ['byoSetup', 'filters', 'homeAt', 'lane', 'memories', 'memoryOpen', 'names', 'ownOpen', 'picks', 'relaySent', 'requests', 'words', 'wordsOver']);
    // A server's address and port, and only while their save is out.
    assert.strictEqual(kept.state.relaySent, null);
    const back = await comeBack(p, j);
    assert.ok(back.q('[data-lane="me"]').getAttribute('aria-selected') === 'true' && !back.q('.modal'));
    assert.strictEqual(back.calls.filter((call) => call.url.includes('pairing') && call.method === 'POST').length, 0);
  });

  return cases;
};

function settleThen(p, fn) {
  return settle().then(fn).then(() => true);
}

module.exports.permissionKinds = permissionKinds;
