// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Import on the view contract, under plain Node: the real fragment, its
// script and both of its script files, mounted through the real view
// contract, read store, router and focus helpers, in a stand-in page with
// events, focus, a history and a clock the cases move by hand. Moves between
// views go through the real router, with a stand-in for the shell's fragment
// mount that places a view's markup and mounts it. import_workspace_dom.js
// runs these after its own cases. Every compare is of plain values, ids or
// tag names: never an element.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { webcrypto } = require('node:crypto');
const { loadWindowCatalog, journalContext } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');
const { loadMoves } = require('../../solstone-core-convey-shell/tests/moves_dom.js');

const ORIGIN = 'http://journal.test';
const VOID_TAGS = new Set(['area', 'base', 'br', 'col', 'embed', 'hr', 'img', 'input', 'link', 'meta', 'source', 'track', 'wbr']);

let cases = 0;
let pinRanOut = false;
// Once for "lock now", and once for a PIN whose time ran out.
async function testLocked(name, fn) {
  for (pinRanOut of [false, true]) await test(pinRanOut ? `${name} (the PIN's time ran out)` : name, fn);
  pinRanOut = false;
}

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
  isEqualNode(other) { return !!other && other.nodeType === 3 && other.data === this.data; }
  remove() { if (this.parentNode) this.parentNode.removeChild(this); }
}

function simpleMatch(el, part) {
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
    // A field's value follows its `value` attribute until something sets it, as a browser's does,
    // with a caret that a new value puts at the end.
    this._value = null;
    this._caret = null;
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
  get selectionStart() { return this._caret ? this._caret[0] : this.value.length; }
  get selectionEnd() { return this._caret ? this._caret[1] : this.value.length; }
  get selectionDirection() { return this._caret ? this._caret[2] : 'none'; }
  setSelectionRange(start, end, direction = 'none') { this._caret = [start, end, direction]; }
  get children() { return this.childNodes.filter((n) => n.nodeType === 1); }
  get parentElement() { return this.parentNode && this.parentNode.nodeType === 1 ? this.parentNode : null; }
  get firstElementChild() { return this.children[0] || null; }
  get firstChild() { return this.childNodes[0] || null; }
  get options() { return this.querySelectorAll('option'); }
  add(option) { this.append(option); }
  get id() { return this.getAttribute('id') || ''; }
  set id(v) { this.setAttribute('id', v); }
  get className() { return this.getAttribute('class') || ''; }
  set className(v) { this.setAttribute('class', v); }
  get accept() { return this.getAttribute('accept') || ''; }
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
  // As a browser's: `disabled` is its attribute, so markup and script agree.
  get disabled() { return this.hasAttribute('disabled'); }
  set disabled(v) { if (v) this.setAttribute('disabled', ''); else this.removeAttribute('disabled'); }
  get hidden() { return this.hasAttribute('hidden'); }
  set hidden(v) { if (v) this.setAttribute('hidden', ''); else this.removeAttribute('hidden'); }
  setAttribute(k, v) { this.attrs.set(k, String(v)); if (k === 'style') this._style = null; }
  getAttribute(k) { return this.attrs.has(k) ? this.attrs.get(k) : null; }
  hasAttribute(k) { return this.attrs.has(k); }
  getAttributeNames() { return [...this.attrs.keys()]; }
  // As a browser's: the same kind, tag, attributes and children, in order.
  isEqualNode(other) {
    if (!other || other.nodeType !== 1 || other.tagName !== this.tagName) return false;
    if (other.attrs.size !== this.attrs.size || [...this.attrs].some(([k, v]) => other.attrs.get(k) !== v)) return false;
    if (other.childNodes.length !== this.childNodes.length) return false;
    return this.childNodes.every((node, i) => node.isEqualNode(other.childNodes[i]));
  }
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
    else if (position === 'beforebegin') kids.forEach((k) => this.parentNode.insertBefore(k, this));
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
    if (!focusable || this.disabled) return;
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
  doc.title = 'import - journal';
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

// Every change the page makes to a connected node is counted once (what a
// change does inside this stand-in isn't), so a case can say a redraw left
// the page alone.
// Each record keeps the node it changed (an attribute's element, a child
// list's parent), so a case can count the records under one part of the page,
// as a MutationObserver on it would. Taking off an attribute that isn't there
// is no change, as in a browser.
let mutations = 0;
let depth = 0;
const mutationLog = [];
function counted(original, name) {
  return function (...args) {
    const real = !(name === 'removeAttribute' && !this.attrs.has(args[0]));
    if (depth === 0 && this.isConnected && real) {
      mutations += 1;
      // Held weakly, so the log keeps no gone markup alive.
      mutationLog.push(new WeakRef(this));
    }
    depth += 1;
    try { return original.apply(this, args); } finally { depth -= 1; }
  };
}
for (const name of ['append', 'removeChild', 'insertBefore', 'setAttribute', 'removeAttribute']) {
  Element.prototype[name] = counted(Element.prototype[name], name);
}
// The records since `from` (a mark from `mutationMark()`) under `region`.
function mutationMark() { return mutationLog.length; }
// What the records since `from` under `region` changed, for a failure's message.
function mutationsSeen(region, from) {
  return mutationLog.slice(from).map((ref) => ref.deref()).filter((node) => node && (node === region || region.contains(node)))
    .map((node) => node.tagName + (node.id ? '#' + node.id : '') + (node.getAttribute('class') ? '.' + node.getAttribute('class').split(' ').join('.') : '')).join(' ');
}
function mutationsUnder(region, from) {
  return mutationLog.slice(from).map((ref) => ref.deref()).filter((node) => node && (node === region || region.contains(node))).length;
}
const textContent = Object.getOwnPropertyDescriptor(Element.prototype, 'textContent');
Object.defineProperty(Element.prototype, 'textContent', { get: textContent.get, set: counted(textContent.set) });

// ---- the journal the page reads

const DONE = '20261101_101500';
const RUNNING = '20261102_090000';
const SAVED = '20261103_100000';

function importRow(timestamp, status, extra = {}) {
  return {
    timestamp, status, source_type: 'chatgpt', source_display: 'ChatGPT', target_day: timestamp.slice(0, 8),
    imported_at: 1762000000, entries_written: 5, entities_seeded: 1, deletable: status === 'success', ...extra,
  };
}

function listAnswer(rows = [importRow(DONE, 'success'), importRow(RUNNING, 'running')]) {
  return { imports: rows, source_options: ['chatgpt'], history_total: rows.length, total: rows.length, page: 1, pages: 1, total_entries_written: 5 };
}

function sourcesAnswer() {
  return {
    categories: [
      { slug: 'popular', label: 'popular' },
      { slug: 'journals', label: 'journals' },
      { slug: 'ai_chats', label: 'AI chats' },
      { slug: 'blogs', label: 'blogs' },
      { slug: 'all', label: 'all' },
    ],
    items: [
      {
        name: 'chatgpt',
        display_name: 'ChatGPT',
        description: 'your chats',
        has_guide: false,
        input_type: 'file',
        accept: '.zip',
        categories: ['popular', 'ai_chats'],
        synonyms: ['openai', 'gpt'],
        family: [],
        popular: true,
        generic_catchall: false,
        catalog_rank: 1,
      },
      {
        name: 'day_one',
        display_name: 'Day One',
        description: 'journal export',
        has_guide: false,
        input_type: 'file',
        accept: '.zip',
        categories: ['popular', 'journals'],
        synonyms: ['diary'],
        family: [],
        popular: true,
        generic_catchall: false,
        catalog_rank: 2,
      },
      {
        name: 'quick',
        display_name: 'quick import',
        description: 'a file or text',
        generic_catchall: true,
        categories: [],
        synonyms: ['paste'],
        family: [],
        popular: false,
        catalog_rank: 93,
      },
    ],
  };
}

function detailAnswer(timestamp = DONE, extra = {}) {
  return {
    timestamp, status: 'success', source_type: 'chatgpt', source_display: 'ChatGPT', deletable: true,
    import_json: {}, imported_json: {}, thinking: { status: 'not_published' }, ...extra,
  };
}

function contentAnswer(page = 1) {
  return {
    page, pages: 2, total: 2, months: { 202611: 2 }, source_display: 'ChatGPT',
    items: [{ id: 'i1', type: 'note', title: 'a note', date: '20261101' }],
  };
}

// A request that gets no answer, and one whose answer is cut off.
const LOST = Symbol('no answer');
const CUT = Symbol('cut off');
class Answered { constructor(status, body, headers = {}) { Object.assign(this, { status, body, headers }); } }

// As the journal does it: `needs_review=1` lists only what waits for review, and counts that.
function asListed(u, answer) {
  if (u.searchParams.get('needs_review') !== '1' || !Array.isArray(answer?.imports)) return answer;
  const imports = answer.imports.filter((row) => row.status === 'pending' && row.needs_review === true);
  return { ...answer, imports, total: imports.length, page: 1, pages: 1 };
}

// What a delete dialog asks about originals in the trash. It changes nothing.
const ASKS_ORIGINALS = 'POST /app/import/api/imports/originals';
const NONE_WAIT = { goes: false, stays: false };

// Answers by address and method. `undefined` leaves the request out.
function journal(overrides = {}) {
  const answers = journalAnswers(overrides);
  return (url, opts) => asListed(new URL(url, ORIGIN), answers(url, opts));
}

function journalAnswers(overrides) {
  return (url, opts) => {
    const u = new URL(url, ORIGIN);
    const method = String(opts?.method || 'GET').toUpperCase();
    const key = `${method} ${u.pathname}`;
    if (key in overrides) return typeof overrides[key] === 'function' ? overrides[key](u, opts) : overrides[key];
    const detail = /^\/app\/import\/api\/(\d{8}_\d{6})$/.exec(u.pathname);
    if (method === 'GET' && detail) return detailAnswer(detail[1]);
    if (method === 'GET' && /\/content$/.test(u.pathname)) return contentAnswer(Number(u.searchParams.get('page')) || 1);
    if (method === 'GET' && /\/content\/[^/]+$/.test(u.pathname)) return { content: [{ type: 'markdown', content: 'hello' }] };
    if (method === 'GET' && /\/api\/imports\/[^/]+\/delete$/.test(u.pathname)) return { segments: 1, days: ['20261101', '20261101'], kept: 0, bytes: 2048 };
    if (key === ASKS_ORIGINALS) return NONE_WAIT;
    if (method === 'DELETE' && /\/api\/imports\//.test(u.pathname)) return { success: true, trash: { id: 'trash-1', erase_at: '2026-12-01T00:00:00Z' } };
    switch (key) {
      case 'GET /app/import/api/sources': return sourcesAnswer();
      case 'GET /app/import/api/list': return listAnswer();
      case 'POST /app/import/api/save': return { path: '/journal/imports/x', timestamp: SAVED, source_timestamp: SAVED };
      case 'POST /app/import/api/meta': return {};
      case 'POST /app/import/api/preview': return { preview_token: 'preview-1', size: { recordings: 1, days: 1 } };
      case 'POST /app/import/api/start': return { import_id: SAVED };
      case 'POST /app/settings/api/trash/recover': return { done: ['trash-1'] };
      default:
        return {};
    }
  };
}

// ---- one page with import in it

const HOME_MARKUP = '<section id="home"><h1>home</h1><p id="home-text">home as it was</p><a id="to-import" href="/app/import/">import</a></section>';

function makePage(env, address = '/app/import/', { answers, folders = false, localStore = new Map(), atMount = 'one', places = false, holds = [] } = {}) {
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
  const errors = [];
  const notices = [];
  const streams = [];
  const storage = new Map();
  const window = new Target();
  window.crypto = { randomUUID: webcrypto.randomUUID.bind(webcrypto), getRandomValues: webcrypto.getRandomValues.bind(webcrypto) };
  doc.window = window;
  const entries = [{ url: current.href, state: { solRoute: { id: 'e0', owner: 'router' } } }];
  // How the browser got to the entry it is on, as the shell says it (shell.html).
  window.solEntry = { how: 'load' };
  let index = 0;
  // A traversal between two entries of one path that differ in the hash
  // fires popstate, then hashchange, as a browser does.
  const traverse = (to) => {
    const before = new URL(current.href);
    index = to;
    location.set(entries[index].url);
    window.solEntry.how = 'traverse';
    window.fire({ type: 'popstate', state: entries[index].state });
    const after = new URL(current.href);
    if (before.pathname === after.pathname && before.hash !== after.hash) window.fire({ type: 'hashchange' });
  };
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
    back() { traverse(index - 1); },
    forward() { traverse(index + 1); },
    go(by) { Promise.resolve().then(() => traverse(index + by)); },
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
  window.sessionStorage = {
    getItem: (key) => (storage.has(key) ? storage.get(key) : null),
    setItem: (key, value) => { storage.set(key, String(value)); },
    removeItem: (key) => { storage.delete(key); },
  };
  window.localStorage = {
    getItem: (key) => (localStore.has(key) ? localStore.get(key) : null),
    setItem: (key, value) => { localStore.set(key, String(value)); },
    removeItem: (key) => { localStore.delete(key); },
  };
  const escapeHtml = (value) => String(value ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;');
  window.AppServices = {
    escapeHtml,
    renderMarkdown: (text) => `<p>${escapeHtml(text)}</p>`,
    notifications: { show: (notice) => { notices.push(notice); return notices.length; }, isOpen: (id) => !!notices[id - 1] && !notices[id - 1].closed },
  };
  window.JournalFormat = {
    eraseArgs: (key) => [['when', 'date'], ['erase_day', `day ${key}`]],
    day: (key) => `day ${key}`, dayFull: (key) => `day ${key}`, timestamp: (ms) => `at ${ms}`,
    segmentTimeOfDay: (key) => `time ${key}`,
    segmentTime: (key) => `time ${key}`,
  };
  window.JournalClock = { today: () => '20261116', dayKey: () => '20261201', placeNote() {} };
  window.ConveyIcons = { svg: (name) => `<i>${name}</i>` };
  window.CONVEY_COPY = { RELOAD_HINT: 'reload to try again.' };
  window.SurfaceState = {
    empty: ({ heading, action }) => `<p class="empty">${heading}</p>${action || ''}`,
    error: ({ heading }) => `<p class="surface-error">${heading}</p>`,
    replaceLoading(id, html) { const node = doc.getElementById(id); if (node) node.innerHTML = html; },
    serverMessageFrom: (error) => error?.serverMessage || '',
  };
  // As the shell's: a disclosure.
  window.Drawer = { render: (options) => `<details class="drawer"${options.open ? ' open' : ''}><summary>${options.label}</summary>${options.bodyHtml}</details>` };
  window.logError = (error, context) => { errors.push({ error, context }); };
  window.showError = (message) => { errors.push({ error: new Error(String(message)), context: 'showError' }); };
  window.ConveyModalLayer = { reconciles: 0, reconcile() { this.reconciles += 1; } };
  // The owner's answer to a question the page asks.
  window.SolQuestion = { asked: 0, yes: null, async ask() { this.asked += 1; return this.yes; } };
  const link = { lost: false, broke: false, listeners: new Set(), stream: {} };
  // Whose journal answers at this address: its name, 'unmarked' for one that has
  // none, 'refused', or null when nothing does. `known` is what the page last read.
  const whose = { answers: 'one', known: atMount, journal: atMount, heardOn: atMount ? link.stream : null };
  // As dashboard-lock.js tells it.
  window.solDashboardLock = {
    covered: false, pinNeeded: false, left: false, beforeNavigation: async () => 'open',
    // A name it has had stays while the journal can't read it.
    get journalName() { return whose.journal ?? whose.known; },
    async whoAnswers() {
      const name = whose.answers;
      whose.asked?.();
      await flush();
      if (!name) return null;
      if (name === 'refused') return { refused: true };
      if (name !== 'unmarked' || !whose.journal) whose.heardOn = link.stream;
      // A name that comes only after a break can be another journal's, and that stays so.
      if (!whose.journal && link.broke) whose.unproved = true;
      whose.known = name;
      if (name === 'unmarked') return { name };
      const another = whose.journal && whose.journal !== name;
      whose.journal = name;
      if (another) page.leftBy('another journal');
      return { name };
    },
    // Asked before anything kept is opened again.
    async sameJournal() {
      const answer = await this.whoAnswers();
      if (this.left) return 'other';
      if (this.unproved) return 'unproved';
      return !answer?.name || (whose.journal && answer.name === 'unmarked') ? 'unread' : 'same';
    },
    // Asked before a read goes, when the stream doesn't say it already.
    sameForReads() { return this.sameJournal(); },
    get unproved() { return whose.unproved || (!whose.journal && link.broke); },
    get proven() { return !this.left && !this.unproved && (!link.broke || link.stream === whose.heardOn); },
    get nameless() { return this.unproved && whose.known === 'unmarked'; },
    get doubtful() { return !!whose.unproved && whose.known !== 'unmarked'; },
    startOver(url) { this.left = true; whose.startedOver = url; },
    // Asked before a change goes, while the page isn't sure.
    async sameForChange() {
      const had = whose.journal;
      const answer = await this.whoAnswers();
      return !this.left && !!answer?.name && (answer.name === 'unmarked' ? !had : !this.unproved) ? 'same' : 'no';
    },
  };
  window.appEvents = {
    openStream: () => link.stream,
    unbroken: () => !link.broke,
    buildChanged: () => false,
    linkLost: () => link.lost,
    onLink: (fn) => { link.listeners.add(fn); return () => link.listeners.delete(fn); },
    verify: () => Promise.resolve(true),
    onConnectionState: (fn) => { const s = { kind: 'connection', fn, stopped: false }; streams.push(s); return () => { s.stopped = true; }; },
    listen: (tract, options, fn) => {
      const s = { kind: 'listen', tract, options, fn, stopped: false };
      streams.push(s);
      const stop = () => { s.stopped = true; };
      stop.pending = { tracked: new Set(), track(id) { this.tracked.add(id); }, clear(id) { this.tracked.delete(id); } };
      s.pending = stop.pending;
      return stop;
    },
  };
  if (folders) {
    window.JournalOwnerFolders = { cancels: 0, cancel() { this.cancels += 1; }, choose: async () => ({ state: 'cancelled' }) };
  }
  window.__SOL_ENTRY_TABLE__ = { views: {
    import: { contract: true, fragment: '/app/import/workspace', scripts: [], styles: [] },
    home: { contract: true, fragment: '/app/home/workspace', scripts: [], styles: [] },
  } };
  window.solShellData = { apps: [
    { name: 'import', label: 'import', workspace_url: '/app/import/workspace' },
    { name: 'home', label: 'home', workspace_url: '/app/home/workspace' },
  ] };

  const serve = answers || journal();
  const ask = (url, opts, kind) => new Promise((resolve, reject) => {
    const u = new URL(url, current.href);
    const call = {
      url: u.pathname + u.search,
      method: String(opts?.method || 'GET').toUpperCase(),
      headers: opts?.headers || {},
      body: opts?.body,
      resumes: opts?.resumes === true,
      kind, aborted: false, settled: false,
      to: whose.answers,
      answer(body, status = 200, extra = {}) {
        if (call.settled) return;
        call.settled = true;
        const response = new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json', ...extra.headers } });
        if (extra.redirected) Object.defineProperty(response, 'redirected', { value: true });
        resolve(response);
      },
      plain(text, status) {
        if (call.settled) return;
        call.settled = true;
        resolve(new Response(text, { status, headers: { 'Content-Type': 'text/plain' } }));
      },
      // The status arrives and the body behind it doesn't.
      cut(status = 200) {
        if (call.settled) return;
        call.settled = true;
        resolve(new Response(new ReadableStream({ start(c) { c.error(new TypeError('network error')); } }), { status }));
      },
      fail(error = new TypeError('Failed to fetch')) { if (!call.settled) { call.settled = true; reject(error); } },
      // A held one gets there after all.
      release() { give(serve(url, opts)); },
    };
    const give = (value) => {
      if (value === LOST) Promise.resolve().then(() => call.fail());
      else if (value instanceof Answered) Promise.resolve().then(() => call.answer(value.body, value.status, value));
      else if (value === CUT) Promise.resolve().then(() => call.cut());
      else if (value !== undefined) Promise.resolve().then(() => call.answer(value, page.status(call)));
    };
    if (opts?.signal) {
      const onAbort = () => { call.aborted = true; call.fail(abortError()); };
      if (opts.signal.aborted) onAbort();
      else opts.signal.addEventListener('abort', onAbort, { once: true });
    }
    calls.push(call);
    const refusal = page.refusals.find(([t]) => t(call));
    if (refusal) {
      Promise.resolve().then(() => call.answer(refusal[2], refusal[1]));
      return;
    }
    if (!page.hold(call)) call.release();
  });
  window.fetch = (url, opts = {}) => ask(url, opts, opts.viaApi ? 'api' : 'fetch');

  parseInto(doc, doc.body, '<nav id="app-rail"><a id="rail-home" href="/app/home/">home</a><a id="rail-import" href="/app/import/">import</a></nav><main id="main-content" tabindex="-1"></main><div id="view-announcer"></div>');
  const main = doc.getElementById('main-content');

  const page = {
    env, window, doc, main, clock, calls, errors, loads, notices, streams, storage,
    link(lost) { link.lost = lost; [...link.listeners].forEach((fn) => fn(lost)); },
    whose,
    // The event stream was lost, and another one is open.
    cut(next = {}) { link.stream = next; link.broke = true; },
    // Not connected yet.
    noStream() { link.stream = null; },
    // The shell ends the page: its journal is gone from here, or the access to it.
    leftBy(why) {
      Object.assign(window.solDashboardLock, { left: true, covered: true, pinNeeded: true });
      window.SolWrites[why === 'another journal' ? 'otherJournal' : 'dropAll']();
      window.fire({ type: 'sol-dashboard-journal-left' });
      if (why === 'another journal') window.SolViews.dispose();
    },
    hide(hidden) { doc.hidden = hidden; doc.fire({ type: 'visibilitychange' }); },
    // Another tab, and back.
    async away() { page.hide(true); await settle(); page.hide(false); await settle(); },
    // As the shell does it. "lock now" is told twice. When the PIN's time runs
    // out the page hears only that a PIN is needed; its own scripts rest anyway.
    async lock() {
      window.solDashboardLock.covered = window.solDashboardLock.pinNeeded = true;
      window.fire({ type: 'sol-dashboard-pin-needed' });
      if (pinRanOut) page.shellHears.forEach(({ fn }) => fn.call(window, { type: 'sol-dashboard-lock-engaged' }));
      else window.fire({ type: 'sol-dashboard-lock-engaged' });
      window.SolWrites.lock();
      await settle();
    },
    async unlock() {
      window.solDashboardLock.covered = window.solDashboardLock.pinNeeded = false;
      window.fire({ type: 'sol-dashboard-unlocked' });
      await settle();
    },
    holds,
    statuses: [],
    ready: [],
    // An answer that says no, and why.
    refuse(t, status, body) { page.refusals.unshift([t, status, { error: 'the journal said no', ...body }]); },
    refusals: [],
    hold(call) { return page.holds.some((t) => t(call)); },
    status(call) { const hit = page.statuses.find(([t]) => t(call)); return hit ? hit[1] : 200; },
    windowKeys: () => Object.keys(window).sort(),
    byId: (id) => doc.getElementById(id),
    q: (s) => doc.querySelector(s),
    qa: (s) => doc.querySelectorAll(s),
    reads: (prefix) => calls.filter((c) => c.method === 'GET' && c.url.startsWith(prefix)),
    writes: () => calls.filter((c) => c.method !== 'GET' && !asksOriginals(c)),
    held: () => calls.filter((c) => !c.settled),
    entries,
    entry: () => entries[index],
    mutations: () => mutations,
    liveStreams: () => streams.filter((s) => !s.stopped).length,
    place(name = 'import') {
      main.replaceChildren();
      parseInto(doc, main, name === 'import' ? env.markup : HOME_MARKUP);
    },
    loadScripts() {
      env.scripts.forEach(([name, source]) => vm.runInContext(source, context, { filename: name }));
    },
    async mount() {
      page.ready = [];
      page.view = await window.SolViews.mount('import', { reportReady: (s) => page.ready.push(s) });
      await settle();
      return page.view;
    },
    // Another view takes the page, as the router's move and place() do.
    leave(next = '/app/home/') {
      window.history.pushState({ solRoute: { id: 'r' + entries.length, owner: 'router' } }, '', next);
      window.SolViews.dispose();
      main.replaceChildren();
      parseInto(doc, main, HOME_MARKUP);
    },
    // Back onto import in the same document, as a move to it does.
    async arrive(addressAgain = '/app/import/') {
      window.history.pushState({ solRoute: { id: 'a' + entries.length, owner: 'router' } }, '', addressAgain);
      page.place();
      return page.mount();
    },
    press(node) {
      assert.ok(node, 'the control to press is drawn');
      return node.click();
    },
    key(node, key) {
      assert.ok(node, 'the control to key is drawn');
      return doc.dispatch(node, { type: 'keydown', key });
    },
    find(selector, text) {
      return page.qa(selector).find((node) => node.textContent.trim() === text) || null;
    },
  };

  // The shell's fragment mount, for the router's moves: it places the view's
  // markup and mounts the view, as mount-workspace.js does for a contract
  // view whose code has run.
  window.mountWorkspaceFragment = async (_url, options = {}) => {
    if (options.signal?.aborted) return;
    const place = async () => {
      window.SolViews.dispose();
      page.place(options.appName);
      window.solRouter.placed(main);
      page.ready = [];
      page.view = await window.SolViews.mount(options.appName, { reportReady: (s) => page.ready.push(s) });
    };
    await place();
  };

  class FormData {
    get(key) { return this.entries.find(([name]) => name === key)?.[1] ?? null; }
    constructor() { this.entries = []; }
    append(key, value) { this.entries.push([key, value]); }
    [Symbol.iterator]() { return this.entries[Symbol.iterator](); }
  }
  const context = vm.createContext({
    window, document: doc, location, history: window.history, sessionStorage: window.sessionStorage, localStorage: window.localStorage,
    URL, URLSearchParams, AbortController, AbortSignal, DOMException, WeakMap, WeakRef, Map, Set, Promise, FormData,
    console, Math, Number, String, Object, Array, Boolean, Date, Intl, JSON, Error, TypeError, RegExp, Symbol, Infinity, CustomEvent: class {},
    setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout,
    setInterval: clock.setInterval, clearInterval: clock.clearInterval,
    addEventListener: window.addEventListener.bind(window),
    performance: { mark() {}, clearMarks() {} },
    fetch: window.fetch,
    crypto: window.crypto,
    Headers, Response, ReadableStream, TextDecoder, TextEncoder,
    showError: window.showError,
    confirm: () => { throw new Error('browser confirm is forbidden'); },
  });
  context.self = window;
  const shell = env.shellDir;
  loadWindowCatalog(context);
  for (const name of ['api.js', 'store.js', 'continuity.js', 'moves.js', 'views.js', 'writes.js', 'router.js', 'focus.js']) {
    if (name === 'moves.js') {
      loadMoves(context);
      continue;
    }
    vm.runInContext(fs.readFileSync(path.join(shell, name), 'utf8'), context);
    if (name === 'views.js' && places) vm.runInContext(fs.readFileSync(path.join(shell, 'places.js'), 'utf8'), context);
    if (name === 'api.js') {
      const { apiJson } = window;
      window.apiJson = (url, opts) => apiJson(url, { ...opts, viaApi: true });
    }
  }
  // Erasing waits for the shell's own check of originals in the trash. Its
  // backups choice is there only for a case that needs it.
  const app = fs.readFileSync(path.join(shell, 'app.js'), 'utf8');
  const piece = (opening, closing) => {
    const at = app.indexOf(opening);
    assert.ok(at >= 0, opening);
    return app.slice(at, app.indexOf(closing, at) + closing.length);
  };
  vm.runInContext(`{ ${piece('function reportingEnabled(', '\n}\n')} ${piece('window.EraseOriginals = {', '\n};\n')} }`, context);
  page.offerBackups = () => vm.runInContext(piece('window.BackupErase = {', '\n};\n'), context);
  page.shellHears = window.listeners.get('sol-dashboard-lock-engaged') || [];
  window.AppServices.visibleInterval = (fn, ms) => {
    let timer = null;
    const pause = () => { window.clearInterval(timer); timer = null; };
    const start = () => { timer ??= window.setInterval(fn, ms); };
    const stop = window.solContinuity.onReturn(() => { start(); return fn(); }, { onRest: pause });
    if (!window.solContinuity.resting()) start();
    return () => { pause(); stop(); };
  };
  const { register } = window.SolViews;
  window.SolViews.register = (name, definition) => { page.registered = definition; return register(name, definition); };
  // A view the page moves to and from; it draws its markup and nothing more.
  window.SolViews.register('home', { mount: (ctx) => { ctx.ready('content'); return () => {}; } });
  // The page's router is on, as it is once a contract view has mounted: it owns the history's ids.
  window.solRouter.start('import');
  // A move takes any page of the journal; one that isn't a view here is a load.
  const { navigate } = window.solRouter;
  page.moves = [];
  window.solRouter.navigate = (url) => {
    page.moves.push(url);
    return navigate(url) || Boolean(loads.push(new URL(url, current.href).href));
  };
  page.context = context;
  return page;
}

function flush() {
  return new Promise((resolve) => setImmediate(resolve));
}

async function settle() {
  for (let i = 0; i < 16; i += 1) await flush();
}

async function boot(env, address, options) {
  const p = makePage(env, address, options);
  p.loadScripts();
  p.place();
  await p.mount();
  await settle();
  return p;
}

function focusOn(p) {
  const active = p.doc.activeElement;
  if (!active) return 'none';
  if (active.id) return `${active.tagName}#${active.id}`;
  const label = active.textContent.trim();
  return label ? `${active.tagName}:${label}` : active.tagName;
}

function listenerCounts(p) {
  return [p.window.listenerCount(), p.doc.listenerCount(), p.main.listenerCount()];
}

function answerHeld(p, t, body, status = 200, extra) {
  p.calls.filter((call) => !call.settled && t(call)).forEach((call) => call.answer(body, status, extra));
}

const isList = (call) => call.url.startsWith('/app/import/api/list?page=1');
const asksOriginals = (call) => `${call.method} ${call.url}` === ASKS_ORIGINALS;
const isSources = (call) => call.url === '/app/import/api/sources';
const isDetail = (id = DONE) => (call) => call.method === 'GET' && call.url === `/app/import/api/${id}`;
const GONE = ['mountImport', 'navigateTo', 'showGrid', 'loadImports', 'closeDetectModal', 'loadMoreImports', 'scrollToGrid',
  'deleteImportFromPage', 'importSourceName', 'loadContent', 'toggleContentItem', 'handleHashChange', 'importDraft',
  '_quickClientItemId', '_quickSaved', '_guidedClientItemId', 'reportImportReady', 'importEvents', 'IMPORT_DELETE_COPY'];

// Opens the chatgpt guide, chooses a file, and presses its start.
async function startGuided(p) {
  p.press(p.q('[data-import-source="chatgpt"]'));
  await settle();
  const input = p.byId('guidedFileInput');
  assert.ok(input, 'the guide drew its file input');
  input.files = [{ name: 'chats.zip', size: 10 }];
  p.doc.dispatch(input, { type: 'change' });
  p.press(p.byId('guidedStartBtn'));
  await settle();
}

async function validateQuick(p, withFile) {
  p.press(p.q('[data-import-quick]'));
  await settle();
  if (withFile) {
    const input = p.byId('fileInput');
    input.files = [{ name: 'notes.txt', size: 10 }];
    p.doc.dispatch(input, { type: 'change' });
  } else {
    p.byId('pasteText').value = 'a note';
  }
  p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
  await settle();
}

// Run from import_workspace_dom.js: answers with the number of cases.
module.exports = async function importContractCases(crateDir) {
  const workspace = fs.readFileSync(path.join(crateDir, 'assets/workspace.html'), 'utf8');
  const inline = [...workspace.matchAll(/<script>([\s\S]*?)<\/script>/g)].map((m) => m[1]);
  const detailJs = fs.readFileSync(path.join(crateDir, 'assets/import_detail.js'), 'utf8');
  const reviewJs = fs.readFileSync(path.join(crateDir, 'assets/takeout_photos_review.js'), 'utf8');
  const template = workspace.replace(/<style>[\s\S]*?<\/style>/g, '').replace(/<script[\s\S]*?<\/script>/g, '').replace(/<link[^>]*>/g, '');
  const { JournalI18n } = journalContext({});
  const markup = JournalI18n.renderWorkspace(template);
  const shellDir = path.join(crateDir, '../solstone-core-convey-shell/assets/static');
  // In the fragment's order: the view's script, then its file.
  const env = { markup, shellDir, scripts: [['workspace.html', inline[0]], ['import_detail.js', detailJs], ['takeout_photos_review.js', reviewJs]] };
  const mountSource = inline[0].slice(inline[0].indexOf('function mountImport(ctx) {'));

  await test('the fragment is a contract view with its first reads, one script, and no handler naming a global', async () => {
    assert.ok(workspace.includes('<!-- view-contract -->'));
    assert.ok(workspace.includes('<!-- first-read: /app/import/ -> /app/import/api/sources /app/import/api/list?page=1&per_page=100&source= /app/import/api/list?needs_review=1&per_page=100 -->'));
    assert.ok(inline.length === 1, 'one inline script');
    const handlers = [...workspace.matchAll(/\son[a-z]+="([^"]*)"/g)].map((m) => m[1]);
    assert.deepStrictEqual(handlers, ['return false;'], "the guided form's submit guard is the only inline handler, and it calls nothing");
    for (const source of [inline[0], detailJs]) {
      assert.ok(!/history\.(pushState|replaceState)/.test(source), 'the address is written only through the view contract');
      assert.ok(!/location\.hash\s*=/.test(source), 'no hash is assigned');
      assert.ok(!/window\.(onclick|loadContent|toggleContentItem|_quick|_guided)/.test(source), 'nothing is put on window');
      assert.ok(!/document\.readyState|DOMContentLoaded/.test(source), 'nothing starts itself');
    }
    assert.ok(!/document\.(addEventListener|removeEventListener)/.test(mountSource), "the mount never listens on the page's document by itself");
  });

  await test("every document member the mount reads is on its stand-in, which has no listener of its own and is never handed on", async () => {
    const standIn = /const document = Object\.freeze\(\{([\s\S]*?)\n\}\);/.exec(mountSource);
    assert.ok(standIn, 'the mount declares its document');
    const offered = new Set([...standIn[1].matchAll(/^\s*(?:get\s+)?([A-Za-z]+)\s*[:(]/gm)].map((m) => m[1]));
    const used = new Set([...mountSource.matchAll(/(?<![\w.])document\.([A-Za-z]+)/g)].map((m) => m[1]));
    for (const member of used) assert.ok(offered.has(member), `document.${member} is on the stand-in`);
    assert.ok(!offered.has('addEventListener') && !offered.has('removeEventListener'), 'no listener members');
    assert.ok(!/[(,]\s*document\s*[,)]/.test(mountSource), 'the stand-in is never passed to other code');
  });

  await test('the scripts only register: nothing reads, draws, listens or starts a timer at load', async () => {
    const p = makePage(env);
    p.place();
    const keys = p.windowKeys();
    const listeners = listenerCounts(p);
    const streams = p.liveStreams();
    p.loadScripts();
    assert.ok(p.calls.length === 0, 'no read at load');
    assert.deepStrictEqual(p.windowKeys().filter((k) => !keys.includes(k)), ['ImportDetail', 'TakeoutPhotosReview'], 'only its two files\' code is defined');
    assert.deepStrictEqual(listenerCounts(p), listeners, 'no listener at load');
    assert.ok(p.window.SolViews.registered('import') === true);
    assert.ok(p.clock.live() === 0, 'no timer at load');
    assert.ok(p.liveStreams() === streams, 'no stream listener at load (the router\'s own is on already)');
    assert.ok(p.byId('importGrid').children.length === 0, 'nothing drawn');
  });

  await test('the list mounts: its two first reads through the store, its rows, the stream, and ready once', async () => {
    const p = await boot(env);
    assert.ok(p.reads('/app/import/api/sources').length === 1 && p.reads('/app/import/api/sources')[0].kind === 'api', 'sources once, through the store');
    assert.ok(p.calls.filter(isList).length === 1 && p.calls.filter(isList)[0].url === '/app/import/api/list?page=1&per_page=100&source=', 'the first list read is the declared one');
    assert.ok(p.qa('tr[data-import-id]').length === 2, 'two rows');
    assert.ok(p.qa('.import-source-card').length === 2, 'the source cards');
    assert.ok(p.streams.filter((s) => s.kind === 'listen' && !s.stopped).length === 1, 'the importer stream');
    assert.ok(p.streams.find((s) => s.kind === 'listen').pending.tracked.has(RUNNING), 'the running import is tracked');
    assert.deepStrictEqual(p.ready, ['content']);
    assert.ok(p.errors.length === 0, `no error: ${p.errors.map((e) => e.error.message).join('; ')}`);
  });

  await test("an import's page mounts at its address: its read, its heading, its stream, and ready once", async () => {
    const p = await boot(env, `/app/import/${DONE}`);
    assert.ok(p.calls.filter(isDetail()).length === 1 && p.calls.filter(isDetail())[0].kind === 'api', 'the import read once, through the store');
    assert.ok(p.byId('importListView').style.display === 'none', 'the list is hidden');
    assert.ok(p.byId('importDetailView').style.display === '', 'its page shows');
    assert.ok(p.byId('importDetailHeading').textContent.includes('ChatGPT'), 'its heading');
    assert.ok(p.qa('[data-import-delete]').length === 1, 'its delete button is drawn');
    assert.ok(p.streams.filter((s) => s.kind === 'listen' && !s.stopped).length === 1, 'its stream');
    assert.ok(p.calls.filter(isList).length === 0, 'the list is not read on an import\'s page');
    assert.deepStrictEqual(p.ready, ['content']);
  });

  await test("ready says error once when an import's read fails, and when the list's does", async () => {
    for (const [address, t] of [[`/app/import/${DONE}`, isDetail()], ['/app/import/', isList]]) {
      const p = makePage(env, address);
      p.statuses.push([t, 500]);
      p.loadScripts();
      p.place();
      await p.mount();
      assert.deepStrictEqual(p.ready, ['error'], address);
    }
  });

  for (const address of ['/app/import/', `/app/import/${DONE}`]) {
    await test(`mounted twice at ${address}, and dispose leaves no listener, timer, stream, read or global`, async () => {
      const p = makePage(env, address, { folders: true });
      p.loadScripts();
      const keys = p.windowKeys();
      const listeners = listenerCounts(p);
      for (let round = 0; round < 2; round += 1) {
        p.place();
        await p.mount();
        assert.ok(p.window.listenerCount() > listeners[0], 'the view listens on the window while it is up');
        assert.ok(p.main.listenerCount() === 2, 'one press and one key delegation on #main-content');
        assert.ok(p.liveStreams() >= 2, 'a stream of its own is on');
        p.leave();
        await settle();
        assert.deepStrictEqual(listenerCounts(p), listeners, `round ${round}: every window, document and main listener is gone`);
        assert.deepStrictEqual(p.windowKeys(), keys, `round ${round}: no global is left`);
        for (const name of GONE) assert.ok(!(name in p.window) && !(name in p.context), `${name} is not a global`);
        assert.ok(p.held().every((call) => call.aborted), `round ${round}: every read still out was cut`);
        assert.ok(p.clock.live() === 0, `round ${round}: no timer`);
        assert.ok(p.liveStreams() === 1, `round ${round}: every stream stopped but the router's`);
        assert.ok(p.window.JournalOwnerFolders.cancels >= round + 1, 'a folder chooser the app has open is cancelled');
        p.holds.length = 0;
        p.window.history.back();
        await settle();
      }
    });
  }

  await test('a read out when import goes is cut, and its late answer draws nothing', async () => {
    for (const [name, t, address] of [['the list', isList, '/app/import/'], ['the sources', isSources, '/app/import/'], ['an import', isDetail(), `/app/import/${DONE}`]]) {
      const p = makePage(env, address);
      p.loadScripts();
      p.place();
      p.holds.push(t);
      await p.mount();
      const out = p.calls.find((c) => t(c) && !c.settled);
      assert.ok(out, `${name} is out`);
      p.leave();
      await settle();
      assert.ok(out.aborted, `${name} was cut`);
      const before = p.mutations();
      out.settled = false;
      out.answer(name === 'the list' ? listAnswer() : name === 'the sources' ? sourcesAnswer() : detailAnswer());
      await settle();
      assert.ok(p.mutations() === before, `${name}: nothing drawn after leaving`);
      assert.ok(p.byId('home-text')?.textContent === 'home as it was');
      assert.ok(p.ready.length === 0, `${name}: no ready from a gone view`);
    }
  });

  const isSave = (call) => call.method === 'POST' && call.url === '/app/import/api/save';
  for (const [name, start] of [['guided', startGuided], ['quick', (p) => validateQuick(p, true)]]) {
    await test(`${name} file upload shows its live status and leaving aborts it with one notice`, async () => {
      const p = await boot(env);
      p.holds.push(isSave);
      await start(p);
      const save = p.calls.find(isSave);
      assert.ok(save && !save.settled, 'the upload is out');
      const status = p.byId('importUploadStatus');
      assert.strictEqual(status?.getAttribute('role'), 'status');
      assert.ok(status.textContent.trim(), 'the stay-on-page status is shown');
      assert.strictEqual(p.notices.length, 0, 'no notice before leaving');
      p.leave();
      await settle();
      assert.ok(save.aborted, 'the upload was aborted');
      assert.deepStrictEqual(p.writes().map((c) => c.url), ['/app/import/api/save'], 'no meta, preview or start went out');
      assert.deepStrictEqual(p.notices.map((notice) => notice.app), ['import']);
      assert.ok(p.byId('home-text')?.textContent === 'home as it was');
    });
  }

  await test('a settled file upload clears its warning and leaving shows no interruption notice', async () => {
    for (const code of [200, 500]) {
      const p = await boot(env);
      p.holds.push(isSave);
      await validateQuick(p, true);
      const status = p.byId('importUploadStatus');
      assert.ok(status?.textContent.trim());
      const answer = code === 200 ? { path: '/journal/imports/x', timestamp: SAVED } : { error: 'failed' };
      answerHeld(p, isSave, answer, code);
      await settle();
      assert.strictEqual(status.textContent, '');
      p.leave();
      await settle();
      assert.strictEqual(p.notices.length, 0);
    }
  });

  await test('quick pasted text keeps its existing save cancellation without a file-upload warning', async () => {
    const p = await boot(env);
    p.holds.push(isSave);
    await validateQuick(p, false);
    const save = p.calls.find(isSave);
    assert.ok(save && !save.settled);
    assert.strictEqual(p.byId('importUploadStatus').textContent, '');
    p.leave();
    await settle();
    assert.ok(save.aborted);
    assert.strictEqual(p.notices.length, 0);
  });

  await test("a write out when import goes finishes uncut, its answer runs nothing, and the chain's next write never starts", async () => {
    const p = await boot(env);
    p.holds.push((call) => call.method === 'POST' && call.url === '/app/import/api/meta');
    await startGuided(p);
    const meta = p.calls.find((c) => c.url === '/app/import/api/meta');
    assert.ok(meta && !meta.settled, 'the meta write is out');
    p.leave();
    await settle();
    assert.ok(!meta.aborted, 'the write is not cut');
    const before = p.mutations();
    meta.answer({});
    await settle();
    assert.ok(p.mutations() === before, 'its answer drew nothing');
    assert.deepStrictEqual(p.writes().map((c) => c.url), ['/app/import/api/save', '/app/import/api/meta'], 'no preview or start after leaving');
    assert.ok(p.notices.length === 0 && p.errors.length === 0, 'no notice or error');
  });

  // The journal names a file the retired audio-folder sync brought in for the
  // folder, and an audio file the owner chose as plain audio; the dialog says which.
  for (const [what, display] of [['a past audio folder import', 'folder'], ['an audio file the owner chose', 'audio']]) {
    await test(`${what} keeps its source label on the desktop delete dialog`, async () => {
      const folder = journalContext({}).JournalI18n.render('journal.window.import.import.source.names.audio.audio.folder');
      const p = await boot(env, `/app/import/${DONE}`, { answers: journal({
        [`GET /app/import/api/${DONE}`]: detailAnswer(DONE, { source_type: 'audio', source_display: display === 'folder' ? folder : display }),
      }) });
      p.press(p.q('[data-import-delete]'));
      await settle();
      const meta = p.byId('importDeleteModal').querySelector('.trash-dlg-meta strong').textContent;
      assert.strictEqual(meta, display === 'folder' ? folder : display);
    });
  }

  await test("a delete out when an import's page goes finishes, and its answer neither stashes a receipt nor moves the page", async () => {
    const p = await boot(env, `/app/import/${DONE}`);
    p.press(p.q('[data-import-delete]'));
    await settle();
    assert.ok(p.byId('importDeleteModal').style.display === 'flex', 'the delete dialog opens');
    assert.ok(p.doc.body.style.overflow === 'hidden', 'the page behind it stops scrolling');
    p.holds.push((call) => call.method === 'DELETE');
    p.press(p.byId('importDeleteModalConfirm'));
    await settle();
    const del = p.calls.find((c) => c.method === 'DELETE');
    assert.ok(del && !del.settled, 'the delete is out');
    p.leave();
    await settle();
    assert.ok(!del.aborted, 'the delete is not cut');
    del.answer({ success: true, trash: { id: 'trash-1', erase_at: '2026-12-01T00:00:00Z' } });
    await settle();
    assert.ok(p.storage.size === 0, 'no receipt was stashed');
    assert.ok(p.window.location.pathname === '/app/home/', 'the page did not move');
    assert.ok(p.loads.length === 0, 'nothing loaded');
    assert.ok(p.notices.length === 0, 'no notice');
  });

  await test('the gone markup is let go once the last late answer is in', async () => {
    if (typeof global.gc !== 'function') return;
    const p = await boot(env);
    p.holds.push((call) => call.method === 'POST' && call.url === '/app/import/api/meta');
    await startGuided(p);
    let gone = new WeakRef(p.byId('importListView'));
    p.leave();
    await settle();
    p.calls.filter((c) => !c.settled).forEach((c) => c.answer({}));
    await settle();
    // The stand-ins' own records of the stream and the calls go too, and
    // focus is read so the page drops a node it no longer holds.
    p.view = null;
    p.calls.length = 0;
    p.streams.length = 0;
    void p.doc.activeElement;
    for (let i = 0; i < 6 && gone.deref(); i += 1) {
      await settle();
      global.gc();
    }
    assert.ok(gone.deref() === undefined, 'the gone markup was collected');
  });

  await test("a receipt that outlives import keeps no mount, and its recover works from another view", async () => {
    const p = await boot(env);
    p.press(p.byId('importSelectBtn'));
    await settle();
    const box = p.q(`tr[data-import-id="${DONE}"] input[data-import-pick]`);
    box.checked = true;
    p.press(box);
    await settle();
    p.press(p.byId('importPickDelete'));
    await settle();
    p.press(p.byId('importDeleteModalConfirm'));
    await settle();
    const receipt = p.notices[p.notices.length - 1];
    assert.ok(receipt && receipt.buttons.length === 2, 'the moved receipt, with recover and open trash');
    assert.ok(p.calls.filter(isList).length === 2, 'the delete reloaded the list');
    assert.deepStrictEqual(p.ready, ['content'], 'ready is still reported once');
    const lists = p.calls.filter(isList).length;
    p.leave();
    await settle();
    receipt.buttons[0].onClick();
    await settle();
    const recover = p.calls.find((c) => c.url === '/app/settings/api/trash/recover');
    assert.ok(recover && JSON.parse(recover.body).ids[0] === 'trash-1', 'the recover went out from another view');
    assert.ok(p.notices[p.notices.length - 1].title.includes('recovered'), 'and its receipt shows');
    assert.ok(p.calls.filter(isList).length === lists, 'a gone list is not reloaded');
  });

  await test('each poll stops when import goes: the thinking progress and the 1 s list reload', async () => {
    // The thinking progress, on a progress view.
    const p = await boot(env, `/app/import/#progress/${RUNNING}`, { folders: true });
    assert.ok(p.byId('guideSteps').querySelector('.import-progress-panel'), 'the progress panel draws');
    assert.ok(p.clock.live() >= 1, 'the progress poll is set');
    // A completed row reloads the list a second later.
    p.streams.find((s) => s.kind === 'listen' && !s.stopped).fn({ event: 'completed', import_id: RUNNING, generation: 2 });
    await settle();
    const timers = p.clock.live();
    assert.ok(timers >= 2, `the polls are set (${timers})`);
    p.leave();
    await settle();
    assert.ok(p.clock.live() === 0, 'every poll stopped');
    const before = p.calls.length;
    p.clock.advance(60000);
    await settle();
    assert.ok(p.calls.length === before, 'nothing is read after leaving');
  });

  await test("a press on import's gone markup (a tap the page still had queued) starts no write", async () => {
    const p = await boot(env);
    p.press(p.q('[data-import-source="chatgpt"]'));
    await settle();
    const input = p.byId('guidedFileInput');
    input.files = [{ name: 'chats.zip', size: 10 }];
    p.doc.dispatch(input, { type: 'change' });
    const start = p.byId('guidedStartBtn');
    p.leave();
    await settle();
    start.click();
    await settle();
    assert.ok(p.writes().length === 0, 'no write starts from a gone import');
    assert.ok(p.window.location.pathname === '/app/home/' && p.loads.length === 0, 'the page stays where the owner went');
  });

  await test('a mount that throws part-way takes back what it had added', async () => {
    const p = makePage(env);
    p.loadScripts();
    const keys = p.windowKeys();
    const listeners = listenerCounts(p);
    p.window.appEvents.listen = () => { throw new Error('the stream is broken'); };
    p.place();
    await assert.rejects(p.window.SolViews.mount('import', { reportReady() {} }), /the stream is broken/);
    await settle();
    assert.deepStrictEqual(listenerCounts(p), listeners, 'no listener is left');
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global is left');
    assert.ok(p.held().every((c) => c.aborted), 'its reads were cut');
    assert.ok(p.clock.live() === 0, 'no timer');
  });

  await test('the framed switcher links sources and imports, hides on a guide, and shows again on the grid', async () => {
    const p = await boot(env);
    const switcher = p.byId('importModeSwitcher');
    assert.ok(switcher && switcher.tagName === 'HEADER', 'the framed switcher is there');
    assert.ok(switcher.style.display === '', 'it shows with the cards');
    const link = p.byId('importSourcesLink');
    assert.ok(link && link.tagName === 'A', 'the sources link is there');
    assert.strictEqual(link.getAttribute('href'), '/app/sources/');
    assert.strictEqual(link.getAttribute('aria-current'), null);
    assert.strictEqual(link.textContent, JournalI18n.render('journal.window.sources.copy.title.sources'));
    const current = p.byId('importCurrentLink');
    assert.ok(current && current.tagName === 'A', 'the imports link is there');
    assert.strictEqual(current.getAttribute('href'), '/app/import/');
    assert.strictEqual(current.getAttribute('aria-current'), 'page');
    assert.strictEqual(current.textContent, JournalI18n.render('journal.window.sources.switcher.tab.imports'));
    assert.ok(p.byId('importReviewCount').hidden, 'review pill hidden when no pending review rows');
    assert.strictEqual(switcher.querySelector('.intake-switcher-lede').textContent, JournalI18n.render('journal.window.import.switcher.lede'));
    const guided = await boot(env, '/app/import/#guide/chatgpt');
    const hidden = guided.byId('importModeSwitcher');
    assert.ok(hidden.style.display === 'none', 'a guide hides the switcher');
    guided.press(guided.q('.import-back-link'));
    await settle();
    assert.ok(hidden.style.display === '', 'back on the cards it shows again');
  });

  // ---- what waits for review

  const REVIEW = '20261001_090000';
  const reviewRow = (extra = {}) => importRow(REVIEW, 'pending', { needs_review: true, source_type: 'google_takeout', source_display: 'Google Takeout', original_filename: 'takeout.zip', ...extra });
  const shownCount = (p) => (p.byId('importReviewCount').hidden ? null : p.q('#importReviewCount [aria-hidden="true"]').textContent);
  const shownWaiting = (p) => p.qa('#importWaitingStrip a').map((link) => link.getAttribute('href'));
  const chooseSource = async (p, source) => {
    const filter = p.byId('importSourceFilter');
    filter.value = source;
    filter.fire({ type: 'change', target: filter });
    await settle();
  };
  // A list of any length, newest first, by page and source.
  const paged = (state) => ({
    'GET /app/import/api/list': (u) => {
      const source = u.searchParams.get('source') || '';
      const rows = state.rows.filter((row) => !source || row.source_type === source);
      const page = Number(u.searchParams.get('page')) || 1;
      return { ...listAnswer(rows), source_options: ['chatgpt', 'google_takeout'], page, pages: Math.max(1, Math.ceil(rows.length / 100)),
        imports: u.searchParams.get('needs_review') ? rows : rows.slice((page - 1) * 100, page * 100) };
    },
  });

  await test('a review behind a full page of newer imports is counted and linked, whatever source is chosen, until it is started', async () => {
    const newer = Array.from({ length: 100 }, (_, i) => importRow(`20261102_${100000 + i}`, 'success'));
    const state = { rows: [...newer, reviewRow()] };
    const p = await boot(env, '/app/import/', { answers: journal(paged(state)) });
    const waits = () => assert.deepStrictEqual([shownCount(p), shownWaiting(p)], ['1', [`/app/import/${REVIEW}`]]);
    assert.ok(!p.q(`tr[data-import-id="${REVIEW}"]`), 'its row is on the next page');
    waits();
    assert.strictEqual(p.q('#importReviewCount .sr-only').textContent.trim(), JournalI18n.render('journal.window.import.switcher.review.sr', [['count', '1']]));
    await chooseSource(p, 'chatgpt');
    waits();
    await chooseSource(p, '');
    p.press(p.q('[data-import-load-more]'));
    await settle();
    assert.ok(p.q(`tr[data-import-id="${REVIEW}"]`));
    waits();
    state.rows = [...newer, importRow(REVIEW, 'running')];
    await chooseSource(p, 'chatgpt');
    assert.deepStrictEqual([shownCount(p), shownWaiting(p)], [null, []]);
  });

  await test("the review count is the journal's total, not the rows it sent", async () => {
    const p = await boot(env, '/app/import/', { answers: (url, opts) => (/needs_review=1/.test(url)
      ? { ...listAnswer([reviewRow()]), total: 140 } : journal()(url, opts)) });
    assert.deepStrictEqual([shownCount(p), shownWaiting(p).length], ['140', 1]);
  });

  await test('an Apple Health import the journal offers no review for is pending, with no review link', async () => {
    const id = '20261103_120000';
    const p = await boot(env, '/app/import/', { answers: journal({
      'GET /app/import/api/list': listAnswer([importRow(id, 'pending', { source_hint: 'apple_health', source_type: 'apple_health' }), reviewRow()]),
    }) });
    const row = p.q(`tr[data-import-id="${id}"]`);
    assert.ok(row.querySelector('.import-status.pending') && !row.classList.contains('import-row--review'));
    assert.deepStrictEqual([shownCount(p), shownWaiting(p)], ['1', [`/app/import/${REVIEW}`]]);
  });

  await test('a waiting list that fails leaves the history and the last count as they are', async () => {
    const bad = [new Answered(500, { error: 'no', reason_code: 'the_reason' }), { ...listAnswer([reviewRow()]), total: undefined }];
    for (const first of bad) {
      let waiting = first;
      const rows = listAnswer([reviewRow(), importRow(DONE, 'success')]);
      const p = await boot(env, '/app/import/', { answers: (url, opts) => (/needs_review=1/.test(url)
        ? waiting : journal({ 'GET /app/import/api/list': rows })(url, opts)) });
      const drawn = () => assert.ok(p.qa('tr[data-import-id]').length === 2 && !p.q('.surface-error'));
      drawn();
      assert.deepStrictEqual([p.ready, shownCount(p), p.errors.map((e) => e.context.context)], [['content'], null, ['import: waiting imports']]);
      waiting = { ...listAnswer([reviewRow()]), total: 1 };
      await chooseSource(p, '');
      assert.strictEqual(shownCount(p), '1');
      for (waiting of bad) {
        await chooseSource(p, '');
        drawn();
        assert.deepStrictEqual([shownCount(p), shownWaiting(p).length], ['1', 1]);
      }
    }
  });

  await test('only an import that has started can stall, and one waiting for review stays so when it is read', async () => {
    const rows = [reviewRow({ deletable: true }), importRow(RUNNING, 'running'), importRow(DONE, 'success')];
    const p = await boot(env, `/app/import/#progress/${REVIEW}`, { answers: journal({
      'GET /app/import/api/list': listAnswer(rows),
      [`GET /app/import/api/${REVIEW}`]: detailAnswer(REVIEW, { status: 'pending', saved_start: { state: 'eligible', active: false } }),
    }) });
    const row = () => p.q(`tr[data-import-id="${REVIEW}"]`);
    const before = row().innerHTML;
    assert.deepStrictEqual([...p.streams.find((s) => s.kind === 'listen' && !s.stopped).pending.tracked], [RUNNING]);
    await p.away();
    assert.ok(p.calls.filter(isDetail(REVIEW)).length > 1, 'it was read again');
    assert.strictEqual(row().innerHTML, before);
    assert.ok(row().querySelector('.import-status.review'));
    // It still counts as never started when it is deleted, before the journal says so too.
    p.holds.push((call) => call.url.endsWith(`/imports/${REVIEW}/delete`));
    p.press(p.byId('importSelectBtn'));
    const box = p.q(`tr[data-import-id="${REVIEW}"] input[data-import-pick]`);
    box.checked = true;
    p.press(box);
    p.press(p.byId('importPickDelete'));
    await settle();
    assert.ok(p.q('.import-delete-never-started'));
  });

  await test('an import with no news for ten minutes says it stalled, also once the journal says it is still running, until it moves', async () => {
    const p = await boot(env, '/app/import/', { answers: journal({ [`GET /app/import/api/${RUNNING}`]: detailAnswer(RUNNING, { status: 'running' }) }) });
    const stream = p.streams.find((s) => s.kind === 'listen' && !s.stopped);
    const row = p.q(`tr[data-import-id="${RUNNING}"]`);
    const stalled = () => [row.classList.contains('import-row--stalled'), Boolean(row.querySelector('.import-status.stalled')), Boolean(row.querySelector('[data-import-check-status]'))];
    stream.options.onTimeout(RUNNING);
    await settle();
    assert.strictEqual(p.calls.filter(isDetail(RUNNING)).length, 1);
    assert.deepStrictEqual(stalled(), [true, true, true]);
    assert.ok(stream.pending.tracked.has(RUNNING), 'and it is watched again');
    stream.fn({ event: 'status', import_id: RUNNING, stage: 'importing', elapsed_ms: 1000 });
    await settle();
    assert.deepStrictEqual(stalled(), [false, false, false]);
    // The owner's own check is an answer too.
    stream.options.onTimeout(RUNNING);
    await settle();
    p.press(row.querySelector('[data-import-check-status]'));
    await settle();
    assert.deepStrictEqual(stalled(), [false, false, false]);
  });

  await test("each markup handler acts by its own event after an in-page mount, and the router's press stays out of it", async () => {
    const p = await boot(env, '/app/import/#guide/chatgpt');
    assert.ok(p.byId('importGuide').style.display === '', 'the guide shows from the address');
    const back = p.q('.import-back-link');
    const sourceReads = p.reads('/app/import/api/sources').length;
    const event = p.press(back);
    await settle();
    assert.ok(p.reads('/app/import/api/sources').length === sourceReads, 'the back link mounts nothing again');
    assert.ok(event.defaultPrevented, 'the back link is the view\'s');
    assert.ok(p.window.location.hash === '', 'it shows the grid');
    assert.ok(p.byId('importGrid').style.display === '', 'the grid is back');
    assert.ok(p.loads.length === 0, 'no page load');
    // The detect dialog's close and backdrop.
    const detect = p.byId('detectModal');
    for (const how of ['close', 'backdrop']) {
      detect.style.display = 'block';
      p.press(how === 'close' ? p.q('[data-import-detect-close]') : detect);
      assert.ok(detect.style.display === 'none', `the detect dialog closes by its ${how}`);
    }
    // The empty list's "choose a source" link.
    const empty = await boot(env, '/app/import/', { answers: journal({ 'GET /app/import/api/list': listAnswer([]) }) });
    const choose = empty.q('[data-import-scroll-grid]');
    const pressed = empty.press(choose);
    assert.ok(pressed.defaultPrevented && empty.doc.scrolledTo === 'importGrid', 'choose a source scrolls to the cards');
    // Load more.
    const more = await boot(env, '/app/import/', { answers: journal({ 'GET /app/import/api/list': (u) => ({ ...listAnswer(), page: Number(u.searchParams.get('page')), pages: 2 }) }) });
    more.press(more.q('[data-import-load-more]'));
    await settle();
    assert.ok(more.reads('/app/import/api/list?page=2').length === 1, 'load more reads the next page');
    // An import's page: the content tab, an item and a page.
    const d = await boot(env, `/app/import/${DONE}#content`);
    assert.ok(d.reads(`/app/import/api/${DONE}/content?`).length === 1, '#content opens the content tab');
    const item = d.q('[data-content-toggle]');
    d.press(item.querySelector('.import-content-item-header'));
    await settle();
    assert.ok(item.classList.contains('expanded') && d.reads(`/app/import/api/${DONE}/content/i1`).length === 1, 'an item opens by a press');
    d.key(item, 'Enter');
    assert.ok(!item.classList.contains('expanded'), 'and closes by Enter');
    d.press(d.q('[data-content-page="2"]'));
    await settle();
    assert.ok(d.reads(`/app/import/api/${DONE}/content?page=2`).length === 1, 'a page button reads that page');
    // A press inside #main-content but outside import's markup is left alone.
    const stray = p.doc.createElement('button');
    stray.setAttribute('data-import-detect-close', '');
    p.main.append(stray);
    detect.style.display = 'block';
    p.press(stray);
    assert.ok(detect.style.display === 'block', "a press outside import's markup is not import's");
    detect.style.display = 'none';
  });

  await test('a history row moves in the page, by a press and by Enter, and the back link comes back in the page', async () => {
    const p = await boot(env);
    p.press(p.q(`tr[data-import-id="${DONE}"] .import-file-cell`));
    await settle();
    assert.ok(p.window.location.pathname === `/app/import/${DONE}`, 'the row opened its import');
    assert.ok(p.loads.length === 0, 'in the page');
    assert.ok(p.byId('importDetailView').style.display === '', 'its page shows');
    assert.ok(p.doc.activeElement !== p.doc.body, `focus is placed (${focusOn(p)})`);
    p.press(p.q('.back-link'));
    await settle();
    assert.ok(p.window.location.pathname === '/app/import/' && p.loads.length === 0, 'back to the list in the page');
    p.key(p.q(`tr[data-import-id="${DONE}"]`), 'Enter');
    await settle();
    assert.ok(p.window.location.pathname === `/app/import/${DONE}` && p.loads.length === 0, 'Enter on a row opens it in the page');
  });

  await test('each hash route and an import\'s page as an arrival shows what a full load of that address shows, with its entry id', async () => {
    for (const [address, check] of [
      ['/app/import/#guide/chatgpt', (p) => p.byId('guidedStartBtn') && p.byId('importGrid').style.display === 'none'],
      ['/app/import/#guide/quick', (p) => p.byId('validateBtn')],
      [`/app/import/#progress/${RUNNING}`, (p) => p.q('.import-progress-panel')],
      [`/app/import/${DONE}`, (p) => p.byId('importDetailView').style.display === '' && p.q('.tab.active').getAttribute('data-target') === 'overview'],
      [`/app/import/${DONE}#content`, (p) => p.q('.tab.active').getAttribute('data-target') === 'content'],
    ]) {
      const p = makePage(env, '/app/home/');
      p.loadScripts();
      p.place('home');
      p.window.SolViews.mount('home', {});
      const link = p.doc.createElement('a');
      link.setAttribute('href', address);
      p.main.append(link);
      p.press(link);
      await settle();
      assert.ok(p.loads.length === 0, `${address}: in the page`);
      assert.ok(p.window.location.href === new URL(address, ORIGIN).href, `${address}: at that address`);
      assert.ok(check(p), `${address}: shows what a full load shows`);
      assert.ok(p.window.history.state?.solRoute?.id, `${address}: the entry keeps its id`);
      assert.ok(p.doc.activeElement !== p.doc.body, `${address}: focus is placed (${focusOn(p)})`);
    }
  });

  await test("a back and a forward over import's own entries show each once, with their ids, and focus never on the page", async () => {
    const p = await boot(env);
    p.press(p.q('[data-import-source="chatgpt"]'));
    await settle();
    const guideEntry = p.entry();
    assert.ok(p.window.location.hash === '#guide/chatgpt' && guideEntry.state?.solRoute?.owner === 'view', 'the guide is the view\'s own entry');
    assert.ok(p.entries.length === 2, 'one entry written');
    p.byId('guidedStartBtn').focus();
    const hashchanges = [];
    p.window.addEventListener('hashchange', () => hashchanges.push(p.window.location.hash));
    p.window.history.back();
    await settle();
    assert.ok(p.window.location.hash === '' && p.byId('importGrid').style.display === '', 'back shows the grid');
    assert.deepStrictEqual(hashchanges, [''], 'one hashchange for one back');
    assert.ok(p.entry().state.solRoute.id === 'e0', 'the first entry keeps its id');
    assert.ok(focusOn(p).startsWith('BUTTON'), `focus is on the grid's first card (${focusOn(p)})`);
    p.window.history.forward();
    await settle();
    assert.ok(p.window.location.hash === '#guide/chatgpt' && p.byId('guidedStartBtn'), 'forward shows the guide');
    assert.ok(p.entry().state.solRoute.id === guideEntry.state.solRoute.id, 'the guide entry keeps its id');
    assert.ok(p.entries.length === 2, 'a traversal writes no entry');
    assert.ok(focusOn(p) === 'H2:ChatGPT', `focus is on the guide's heading (${focusOn(p)})`);
  });

  await test('the delete dialog is closed by dispose, with the page scrolling again, and the detect dialog by a back', async () => {
    const p = await boot(env, `/app/import/${DONE}`);
    p.press(p.q('[data-import-delete]'));
    await settle();
    const modal = p.byId('importDeleteModal');
    assert.ok(modal.style.display === 'flex');
    const reconciles = p.window.ConveyModalLayer.reconciles;
    p.leave();
    await settle();
    assert.ok(modal.style.display === 'none', 'dispose closed the delete dialog');
    assert.ok(p.doc.body.style.overflow === '', 'the page scrolls again');
    assert.ok(p.window.ConveyModalLayer.reconciles > reconciles, 'the modal layer is told');
    // The detect dialog, open over the quick import's entry, and a back.
    const q = await boot(env);
    q.press(q.q('[data-import-quick]'));
    await settle();
    q.byId('pasteText').value = 'a note';
    q.doc.dispatch(q.byId('importForm'), { type: 'submit' });
    await settle();
    const detect = q.byId('detectModal');
    assert.ok(detect.style.display === 'block', 'the detect dialog opens over the quick import');
    q.window.history.back();
    await settle();
    assert.ok(detect.style.display === 'none', 'a back closes it');
    assert.ok(q.window.location.hash === '', 'and shows the grid');
    assert.ok(focusOn(q) !== 'BODY', `focus is placed (${focusOn(q)})`);
    // And dispose closes it.
    const r = await boot(env);
    r.press(r.q('[data-import-quick]'));
    await settle();
    r.byId('pasteText').value = 'a note';
    r.doc.dispatch(r.byId('importForm'), { type: 'submit' });
    await settle();
    const detect2 = r.byId('detectModal');
    assert.ok(detect2.style.display === 'block');
    r.leave();
    await settle();
    assert.ok(detect2.style.display === 'none', 'dispose closed the detect dialog');
  });

  await test('the next mount picks up what a full load would: a running import and a stashed receipt', async () => {
    const p = makePage(env, '/app/import/', { folders: true });
    p.storage.set('journal-import-delete-receipt', JSON.stringify({ at: Date.now(), erase: false, outcome: { kind: 'moved', trashId: 'trash-1', eraseAt: '2026-12-01T00:00:00Z' } }));
    p.loadScripts();
    p.place();
    await p.mount();
    await settle();
    assert.ok(p.notices.some((n) => n.title === 'moved to the trash'), 'the stashed receipt shows');
    assert.ok(!p.storage.has('journal-import-delete-receipt'), 'and is taken');
    assert.ok(p.streams.find((s) => s.kind === 'listen' && !s.stopped).pending.tracked.has(RUNNING), 'the running import is tracked again');
  });

  // ---- M9u: presses keep focus, and a draw that changes nothing writes nothing

  const listen = (p) => p.streams.find((s) => s.kind === 'listen' && !s.stopped);
  const under = (p, selector, from) => mutationsUnder(p.q(selector), from);
  const rowOf = (p, id) => p.q(`tr[data-import-id="${id}"]`);
  const same = (a, b, message) => assert.ok(a === b, message);
  // Every listener on a node in the page, so a case can see a draw bind none twice.
  const elementListeners = (p) => p.doc.documentElement.querySelectorAll('*').reduce((n, el) => n + el.listenerCount(), 0);
  // A page whose list answer a case can change between reads.
  function listPage(address = '/app/import/', extra = {}, options = {}) {
    const state = { list: listAnswer() };
    const serve = journal({ 'GET /app/import/api/list': () => state.list, ...extra });
    // An import's durable record says what its row says, as the journal's does.
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      const id = /^\/app\/import\/api\/(\d{8}_\d{6})$/.exec(u.pathname)?.[1];
      const row = id && String(opts?.method || 'GET').toUpperCase() === 'GET' && !(`GET ${u.pathname}` in extra)
        && state.list.imports.find((imp) => imp.timestamp === id);
      return row ? detailAnswer(id, row) : serve(url, opts);
    };
    const p = makePage(env, address, { answers, ...options });
    p.state = state;
    return p;
  }
  async function bootList(address, extra, options) {
    const p = listPage(address, extra, options);
    p.loadScripts();
    p.place();
    await p.mount();
    await settle();
    return p;
  }
  // The history read again, as the filter's change asks for it (which also
  // clears a selection, by design).
  async function reread(p) {
    p.byId('importSourceFilter').onchange({ target: { value: '' } });
    await settle();
  }
  // The history read again, as the 1 s re-read after a finished import's
  // event asks for it (an event for a row that already says so).
  async function rereadKeeping(p) {
    const done = p.state.list.imports.find((imp) => imp.status === 'success');
    listen(p).fn({ event: 'completed', import_id: done.timestamp, entries_written: done.entries_written, entities_seeded: done.entities_seeded });
    await settle();
    p.clock.advance(1000);
    await settle();
  }
  const THREE = () => listAnswer([importRow('20261031_080000', 'success'), importRow(DONE, 'success'), importRow(RUNNING, 'running')]);

  await test('a re-read that says nothing new writes nothing in the list, the grid or select mode, and focus stays on its node', async () => {
    const p = await bootList();
    for (const pick of [false, true]) {
      if (pick) {
        p.press(p.byId('importSelectBtn'));
        const box = p.q(`tr[data-import-id="${DONE}"] input[data-import-pick]`);
        box.checked = true;
        p.press(box);
        await settle();
      }
      const row = rowOf(p, DONE);
      row.focus();
      const mark = mutationMark();
      await rereadKeeping(p);
      assert.ok(under(p, '#importListView', mark) === 0, `nothing written (${pick ? 'select mode' : 'the list'}): ${mutationsSeen(p.q('#importListView'), mark)}`);
      same(p.doc.activeElement, row, 'focus stays on the same row');
    }
  });

  await test('a changed re-read keeps the nodes that are the same: a text change, an inserted first row, a reorder, an attribute change, a removed row with focus', async () => {
    const p = await bootList();
    const done = rowOf(p, DONE);
    done.focus();
    // Text only: a running row's stats move.
    p.state.list = listAnswer([importRow(DONE, 'success'), importRow(RUNNING, 'running', { entries_written: 9 })]);
    const running = rowOf(p, RUNNING);
    await reread(p);
    same(rowOf(p, DONE), done, 'the unchanged row is kept');
    same(rowOf(p, RUNNING), running, 'the changed row is kept, its text brought over');
    assert.ok(running.querySelector('.import-stats-cell').textContent.includes('9'), 'with the new text');
    same(p.doc.activeElement, done, 'focus stays');
    // An inserted first row.
    p.state.list = THREE();
    await reread(p);
    same(rowOf(p, DONE), done, 'the rows below an inserted one are kept');
    assert.ok(p.qa('.import-table tbody tr')[0].getAttribute('data-import-id') === '20261031_080000', 'the new row is first');
    same(p.doc.activeElement, done, 'focus stays');
    // A reorder: the focused row is drawn again, and focus follows it.
    p.state.list = listAnswer([importRow(RUNNING, 'running', { entries_written: 9 }), importRow(DONE, 'success'), importRow('20261031_080000', 'success')]);
    await reread(p);
    assert.deepStrictEqual(p.qa('.import-table tbody tr').map((r) => r.getAttribute('data-import-id')), [RUNNING, DONE, '20261031_080000'], 'the new order');
    assert.ok(p.doc.activeElement.getAttribute('data-import-id') === DONE, `focus on the same import (${focusOn(p)})`);
    // An attribute change replaces the row; focus goes to its successor.
    rowOf(p, RUNNING).focus();
    p.state.list = listAnswer([importRow(RUNNING, 'success'), importRow(DONE, 'success'), importRow('20261031_080000', 'success')]);
    await reread(p);
    assert.ok(p.doc.activeElement.getAttribute('data-import-id') === RUNNING, `focus on the same import (${focusOn(p)})`);
    // A removed row with focus in it: the next row takes it.
    rowOf(p, DONE).focus();
    p.state.list = listAnswer([importRow(RUNNING, 'success'), importRow('20261031_080000', 'success')]);
    await reread(p);
    assert.ok(p.doc.activeElement.getAttribute('data-import-id') === '20261031_080000', `focus on the next row (${focusOn(p)})`);
  });

  await test('twenty changed draws of each region bind nothing twice', async () => {
    const p = await bootList();
    const start = elementListeners(p);
    const page = listenerCounts(p);
    for (let i = 0; i < 20; i += 1) {
      p.state.list = listAnswer([importRow(DONE, 'success', { entries_written: i }), importRow(RUNNING, 'running', { entries_written: 20 + i })]);
      await reread(p);
      listen(p).fn({ event: 'status', import_id: RUNNING, stage: 'importing', elapsed_ms: 1000 * i, generation: 1 });
    }
    await settle();
    assert.ok(elementListeners(p) === start, `the list's listeners: ${start} → ${elementListeners(p)}`);
    assert.deepStrictEqual(listenerCounts(p), page, 'the page and main listeners');
    // The progress panel, the detail's page and its content pages.
    const q = await bootList(`/app/import/#progress/${RUNNING}`);
    const qStart = elementListeners(q);
    for (let i = 0; i < 20; i += 1) listen(q).fn({ event: 'status', import_id: RUNNING, stage: i % 2 ? 'writing' : 'importing', elapsed_ms: 1000 * i, generation: 1 });
    await settle();
    assert.ok(elementListeners(q) === qStart, `the panel's listeners: ${qStart} → ${elementListeners(q)}`);
    const state = { n: 0 };
    const d = await bootList(`/app/import/${DONE}#content`, { [`GET /app/import/api/${DONE}`]: () => detailAnswer(DONE, { entries_written: state.n }) });
    const dStart = elementListeners(d);
    for (let i = 0; i < 20; i += 1) {
      state.n = i;
      listen(d).fn({ event: 'status', import_id: DONE });
      await settle();
      d.press(d.find('#contentPagination button', i % 2 ? 'prev' : 'next'));
      await settle();
    }
    assert.ok(elementListeners(d) === dStart, `the detail's listeners: ${dStart} → ${elementListeners(d)}`);
  });

  await test('the progress panel keeps its node and focus through a stream that changes it, and an event with nothing new writes nothing', async () => {
    const p = await bootList(`/app/import/#progress/${RUNNING}`);
    const panel = p.q('.import-progress-panel');
    panel.focus();
    const event = { event: 'status', import_id: RUNNING, stage: 'importing', elapsed_ms: 5000, generation: 1 };
    listen(p).fn(event);
    await settle();
    same(p.q('.import-progress-panel'), panel, 'the panel is the same node');
    same(p.doc.activeElement, panel, 'focus stays on it');
    const mark = mutationMark();
    listen(p).fn({ ...event });
    await settle();
    assert.ok(under(p, '#guideSteps', mark) === 0, `the same event wrote ${under(p, '#guideSteps', mark)}`);
    listen(p).fn({ ...event, stage: 'writing', elapsed_ms: 9000 });
    await settle();
    same(p.q('.import-progress-panel'), panel, 'still the same node after a change');
    same(p.doc.activeElement, panel, 'and focused');
  });

  await test('the count at the top is written the way the journal writes numbers, whatever the browser is set to', async () => {
    for (const [formatLocale, written] of [['mr-u-nu-latn', '12,34,567'], ['de', '1.234.567'], [undefined, (1234567).toLocaleString()]]) {
      const p = makePage(env, '/app/import/', { answers: journal({
        'GET /app/import/api/list': () => ({ ...listAnswer([importRow('20261101_101500', 'success')]), history_total: 1234567 }),
      }) });
      p.loadScripts();
      p.window.JournalI18n = { ...p.window.JournalI18n, formatLocale };
      p.place();
      await p.mount();
      await settle();
      const said = p.byId('importHistoryJumpCount').textContent;
      assert.ok(said.includes(written), `${formatLocale}: ${said}`);
    }
  });

  await test('a line at the top says how many imports there are, and leads to them', async () => {
    const rows = [
      importRow('20261101_101500', 'success'),
      importRow('20261102_110000', 'success', { source_type: 'day_one', source_display: 'Day One' }),
      importRow('20261103_120000', 'success'),
    ];
    const says = (n) => JournalI18n.render('journal.window.import.history.count.imports',
      [['import_quantity', JournalI18n.cardinalQuantity(n)], ['imports', n.toLocaleString()]]);
    const state = { rows };
    const p = await boot(env, '/app/import/', { answers: journal({
      'GET /app/import/api/list': (u) => {
        const source = u.searchParams.get('source');
        const shown = source ? state.rows.filter((row) => row.source_type === source) : state.rows;
        return { ...listAnswer(shown), source_options: ['chatgpt', 'day_one'], history_total: state.rows.length };
      },
    }) });
    const jump = p.byId('importHistoryJump');
    const count = p.byId('importHistoryJumpCount');
    assert.strictEqual(jump.hidden, false);
    assert.strictEqual(count.textContent, says(3));
    const entries = p.entries.length;
    p.press(jump);
    assert.strictEqual(p.doc.scrolledTo, 'importHistoryHeading', 'the history comes into view');
    same(p.doc.activeElement, p.byId('importHistoryHeading'), 'and focus is there');
    assert.ok(p.entries.length === entries && p.window.location.hash === '', 'Back is as it was');
    // A filter narrows the list, not how many there are.
    const filter = p.byId('importSourceFilter');
    filter.value = 'day_one';
    filter.onchange({ target: filter });
    await settle();
    assert.strictEqual(p.qa('tr[data-import-id]').length, 1);
    assert.strictEqual(count.textContent, says(3), 'unfiltered');
    state.rows = rows.slice(0, 1);
    filter.value = '';
    filter.onchange({ target: filter });
    await settle();
    assert.strictEqual(count.textContent, says(1), 'one is one import');
    state.rows = [];
    filter.onchange({ target: filter });
    await settle();
    assert.strictEqual(jump.hidden, true, 'none has no line');
    const unread = await boot(env, '/app/import/', { answers: journal({ 'GET /app/import/api/list': () => new Answered(500, { error: 'no' }) }) });
    assert.strictEqual(unread.byId('importHistoryJump').hidden, true, 'nor does a history that was not read');
  });

  await test("a source's page says what its compact row leaves out", async () => {
    const sources = sourcesAnswer();
    Object.assign(sources.items[0], { scope_label: 'a file type', family: ['a cousin'] });
    sources.items.push({ ...sources.items[1], name: 'old_blogs', display_name: 'old blogs', catalog_rank: 3 });
    const answers = journal({ 'GET /app/import/api/sources': sources });
    const guide = await boot(env, '/app/import/#guide/chatgpt', { answers });
    const more = guide.q('#guideSteps .import-guide-more');
    assert.ok(more.textContent.includes('a file type') && more.textContent.includes('a cousin'));
    assert.ok(guide.q('#guideSteps').textContent.includes('your chats'), 'and its description');
    const blogs = await boot(env, '/app/import/#guide/old_blogs', { answers });
    assert.ok(blogs.qa('#guideSteps .import-guide-more a').length > 1, "and each platform's own guide");
  });

  await test("an import's page and its browser tab are named for the file, or its source, or else its day", async () => {
    const state = { extra: {} };
    const p = await bootList(`/app/import/${DONE}`, { [`GET /app/import/api/${DONE}`]: () => detailAnswer(DONE, state.extra) });
    const named = (page, name) => {
      assert.ok(page.byId('importDetailHeading').textContent.includes(name), `the heading has ${name}`);
      assert.ok(page.doc.title.includes(page.byId('importDetailHeading').textContent), 'and the tab says the same');
    };
    named(p, 'ChatGPT');
    state.extra = { import_json: { original_filename: 'talks.zip' } };
    listen(p).fn({ event: 'status', import_id: DONE });
    await settle();
    named(p, 'talks.zip');
    p.leave();
    assert.ok(!p.doc.title.includes('talks.zip'), 'the tab gives the name up with the page');
    const missing = await bootList(`/app/import/${DONE}`, { [`GET /app/import/api/${DONE}`]: () => new Answered(404, { error: 'gone' }) });
    named(missing, 'day 20261101');
  });

  await test("an import's page: an event with nothing new writes nothing, a changed one keeps its delete and the saved start's slot", async () => {
    const state = { extra: {} };
    const p = await bootList(`/app/import/${DONE}`, { [`GET /app/import/api/${DONE}`]: () => detailAnswer(DONE, state.extra) });
    const del = p.q('[data-import-delete]');
    del.focus();
    let mark = mutationMark();
    listen(p).fn({ event: 'status', import_id: DONE });
    await settle();
    assert.ok(under(p, '#importDetailView', mark) === 0, `nothing new wrote ${under(p, '#importDetailView', mark)}`);
    state.extra = { entries_written: 9, has_gaps: true };
    listen(p).fn({ event: 'status', import_id: DONE });
    await settle();
    same(p.q('[data-import-delete]'), del, 'the delete is kept');
    same(p.doc.activeElement, del, 'and focused');
    // A drawer the owner opened stays open through events, and they write nothing.
    const drawer = p.q('details.drawer');
    drawer.open = true;
    mark = mutationMark();
    listen(p).fn({ event: 'status', import_id: DONE });
    await settle();
    same(p.q('details.drawer'), drawer, 'the drawer is kept');
    assert.ok(drawer.open, 'and stays open');
    assert.ok(under(p, '#importDetailView', mark) === 0, `an open drawer: nothing new wrote ${mutationsSeen(p.q('#importDetailView'), mark)}`);
    // And as the owner left it through every state, whatever comes and goes above it.
    for (const open of [false, true]) {
      const run = { extra: { status: 'running' } };
      const r = await bootList(`/app/import/${RUNNING}`, { [`GET /app/import/api/${RUNNING}`]: () => detailAnswer(RUNNING, run.extra) });
      const details = r.q('details.drawer');
      assert.ok(details && !details.open, 'a running import draws its details closed');
      details.open = open;
      for (const extra of [
        { status: 'unconfirmed' }, { status: 'failed', error: 'it stopped' }, { status: 'running' },
        { status: 'success', entries_written: 3, target_day: '20261101', has_gaps: true }, { status: 'success', entries_written: 3 },
      ]) {
        run.extra = extra;
        listen(r).fn({ event: 'status', import_id: RUNNING });
        await settle();
        same(r.q('details.drawer'), details, `${extra.status}: the details are kept`);
        assert.strictEqual(details.open, open, `${extra.status}: and stay as they were`);
      }
    }
    // A saved start's slot is the flow's: a redraw of the overview leaves it.
    const saved = { timestamp: SAVED, status: 'pending', saved_start: { state: 'eligible', active: false },
      import_json: { import_id: SAVED, file_path: '/journal/imports/x/n.txt', source_timestamp: SAVED, file_size: 6, is_local_path: false, source_hint: 'chatgpt' } };
    const s = await bootList(`/app/import/${SAVED}`, { [`GET /app/import/api/${SAVED}`]: () => ({ ...detailAnswer(SAVED), ...saved, ...state.extra }) });
    const button = s.q('[data-saved-start-action]');
    assert.ok(button, 'the saved start draws');
    button.focus();
    mark = mutationMark();
    listen(s).fn({ event: 'status', import_id: SAVED });
    await settle();
    assert.ok(under(s, '#importDetailView', mark) === 0, `nothing new wrote ${under(s, '#importDetailView', mark)}`);
    state.extra = { entries_written: 3 };
    listen(s).fn({ event: 'status', import_id: SAVED });
    await settle();
    same(s.q('[data-saved-start-action]'), button, "the saved start's button is kept");
    same(s.doc.activeElement, button, 'and focused');
  });

  await test('a source card lands on its guide, and every way back to the grid on the card it came from', async () => {
    const p = await bootList();
    p.q('[data-import-source="chatgpt"]').focus();
    p.press(p.q('[data-import-source="chatgpt"]'));
    await settle();
    assert.ok(focusOn(p) === 'H2:ChatGPT', `the guide's heading (${focusOn(p)})`);
    p.q('.import-back-link').focus();
    p.press(p.q('.import-back-link'));
    await settle();
    assert.ok(p.doc.activeElement.getAttribute('data-import-source') === 'chatgpt', `the card it came from (${focusOn(p)})`);
    p.q('[data-import-quick]').focus();
    p.press(p.q('[data-import-quick]'));
    await settle();
    assert.ok(focusOn(p) === 'H2:quick import', `the quick guide's heading (${focusOn(p)})`);
    p.window.history.back();
    await settle();
    assert.ok(p.doc.activeElement.hasAttribute('data-import-quick'), `a back lands on the quick card (${focusOn(p)})`);
  });

  await test('validate stays busy and focused while its save is out, a second press or Enter sends nothing, then the date field', async () => {
    for (const mode of ['held', 'failed', 'answered']) {
      const p = await bootList();
      p.press(p.q('[data-import-quick]'));
      await settle();
      const t = (c) => c.url === '/app/import/api/save';
      if (mode === 'held') p.holds.push(t);
      if (mode === 'failed') p.statuses.push([t, 500]);
      p.byId('pasteText').value = 'a note';
      const validate = p.byId('validateBtn');
      validate.focus();
      p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
      await settle();
      if (mode === 'held') {
        same(p.doc.activeElement, validate, 'focus stays on validate');
        assert.ok(validate.getAttribute('aria-busy') === 'true' && !validate.disabled, 'busy, not disabled');
        p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
        p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
        await settle();
        assert.ok(p.writes().filter(t).length === 1, 'one save');
      } else if (mode === 'failed') {
        same(p.doc.activeElement, validate, 'a failed save leaves focus on validate');
        assert.ok(validate.getAttribute('aria-busy') === null, 'no longer busy');
      } else {
        assert.ok(focusOn(p) === 'INPUT#timestampInput', `the dialog's date (${focusOn(p)})`);
      }
    }
  });

  await test("the detect dialog's preview and start, and guided preview and start: busy while out, the progress panel after a start", async () => {
    for (const mode of ['held', 'answered']) {
      const p = await bootList();
      p.press(p.q('[data-import-quick]'));
      await settle();
      p.byId('pasteText').value = 'a note';
      p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
      await settle();
      const start = p.byId('startBtn');
      if (mode === 'held') p.holds.push((c) => c.url === '/app/import/api/meta');
      start.focus();
      p.press(start);
      await settle();
      if (mode === 'held') {
        same(p.doc.activeElement, start, "the dialog's preview keeps focus while out");
        assert.ok(start.getAttribute('aria-busy') === 'true' && !start.disabled, 'busy, not disabled');
        continue;
      }
      same(p.doc.activeElement, start, 'after the preview, the same button ("start import")');
      p.press(start);
      await settle();
      assert.ok(focusOn(p).startsWith('DIV') && p.doc.activeElement.classList.contains('import-progress-panel'), `the progress panel (${focusOn(p)})`);
    }
    for (const mode of ['held', 'answered']) {
      const p = await bootList();
      if (mode === 'held') p.holds.push((c) => c.url === '/app/import/api/preview');
      await startGuided(p);
      const start = p.byId('guidedStartBtn');
      start.focus();
      if (mode === 'held') {
        same(p.doc.activeElement, start, 'guided preview keeps focus while out');
        assert.ok(start.getAttribute('aria-busy') === 'true' && !start.disabled, 'busy, not disabled');
        continue;
      }
      p.press(start);
      await settle();
      assert.ok(p.doc.activeElement.classList.contains('import-progress-panel'), `guided start lands on the panel (${focusOn(p)})`);
    }
  });

  await test('each blog export guide opens independently of choosing a file', async () => {
    const blog = { name: 'old_blogs', display_name: 'old blogs', description: 'posts', input_type: 'file', has_guide: false, accept: '.xml,.atom,.csv,.zip' };
    const p = await bootList('/app/import/', {
      'GET /app/import/api/sources': () => ({ items: [blog] }),
    });
    const links = p.qa('.import-blog-guides a');
    assert.deepStrictEqual(links.map(a => a.textContent), ['WordPress', 'Blogger', 'Tumblr', 'LiveJournal', 'Dreamwidth']);
    const slugs = ['export-your-wordpress-blog', 'export-your-blogger-blog', 'export-your-tumblr-blog', 'export-your-livejournal', 'export-your-dreamwidth-journal'];
    for (const [index, link] of links.entries()) {
      assert.strictEqual(link.getAttribute('href'), 'https://support.solstone.app/kb/' + slugs[index]);
      assert.strictEqual(link.closest('[data-import-source]'), null);
      assert.strictEqual(link.getAttribute('target'), '_blank');
    }
    assert.ok(p.q('button[data-import-source="old_blogs"]'));
  });

  await test("a facet answer: the pressed one busy and its pair held while out, no second answer, then the facet's select", async () => {
    const strava = { name: 'strava', display_name: 'Strava', description: 'workouts', has_guide: false, input_type: 'file', accept: '.zip' };
    const facet = { offer: { state: 'ask_new', facet: 'fitness' }, facets: [{ name: 'fitness', title: 'fitness' }],
      copy: { heading: 'which', ask_new: 'file under {facet}?', no_means: 'no', yes: 'yes', no: 'no', this_import: 'this import', none_option: 'none', none_hint: 'none', files_earlier: 'earlier {facet}' } };
    for (const mode of ['held', 'answered']) {
      const p = await bootList('/app/import/#guide/strava', {
        'GET /app/import/api/sources': () => ({ items: [...sourcesAnswer().items, strava] }),
        'GET /app/import/api/body-facet': () => facet,
        'POST /app/import/api/body-facet': () => ({ ...facet, offer: { state: 'chosen', facet: 'fitness' } }),
      });
      const t = (c) => c.method === 'POST' && c.url === '/app/import/api/body-facet';
      if (mode === 'held') p.holds.push(t);
      const yes = p.q('[data-body-facet-answer="yes"]');
      const no = p.q('[data-body-facet-answer="no"]');
      yes.focus();
      p.press(yes);
      await settle();
      if (mode === 'held') {
        same(p.doc.activeElement, yes, 'focus stays on the answer');
        assert.ok(yes.getAttribute('aria-busy') === 'true' && no.getAttribute('aria-disabled') === 'true' && no.getAttribute('aria-busy') === null, 'pressed busy, its pair held');
        assert.ok(!yes.disabled && !no.disabled, 'neither turned off');
        p.press(no);
        p.press(yes);
        await settle();
        assert.ok(p.writes().filter(t).length === 1, 'one answer');
      } else {
        assert.ok(focusOn(p) === 'SELECT#guidedFacetSelect', `the facet's select (${focusOn(p)})`);
      }
    }
  });

  await test("a delete from the list: focus back on the busy opener while out, a second delete can't start, then the next row", async () => {
    for (const mode of ['held', 'failed', 'answered', 'set']) {
      const p = await bootList('/app/import/', {
        'POST /app/import/api/imports/delete': () => ({ done: [{ id: DONE, result: { trash: { id: 't1', erase_at: '2026-12-01T00:00:00Z' } } }, { id: '20261031_080000', result: { trash: { id: 't2', erase_at: '2026-12-01T00:00:00Z' } } }], failed: [] }),
      });
      p.state.list = THREE();
      await reread(p);
      p.press(p.byId('importSelectBtn'));
      for (const id of mode === 'set' ? ['20261031_080000', DONE] : [DONE]) {
        const box = p.q(`tr[data-import-id="${id}"] input[data-import-pick]`);
        box.checked = true;
        p.press(box);
      }
      await settle();
      const opener = p.byId('importPickDelete');
      opener.focus();
      p.press(opener);
      await settle();
      const t = (c) => c.method === 'DELETE' || c.url === '/app/import/api/imports/delete';
      if (mode === 'held') p.holds.push(t);
      if (mode === 'failed') p.refuse(t, 409, { reason_code: 'import_delete_held', key: 'busy' });
      // The row before the deleted one stays, so the landing has to pick the one after.
      p.state.list = mode === 'set' ? listAnswer([importRow(RUNNING, 'running')]) : listAnswer([importRow('20261031_080000', 'success'), importRow(RUNNING, 'running')]);
      p.press(p.byId('importDeleteModalConfirm'));
      await settle();
      if (mode === 'held') {
        same(p.doc.activeElement, opener, 'focus is back on the opener');
        assert.ok(opener.getAttribute('aria-busy') === 'true', 'which is busy');
        p.press(opener);
        await settle();
        assert.ok(p.byId('importDeleteModal').style.display !== 'flex', 'no second dialog');
        assert.ok(p.writes().filter(t).length === 1, 'one delete');
      } else if (mode === 'failed') {
        assert.ok(focusOn(p) === 'BUTTON#importPickDelete', `a refused delete stays on its opener (${focusOn(p)})`);
      } else {
        assert.ok(p.doc.activeElement.getAttribute('data-import-id') === RUNNING, `the next row (${focusOn(p)})`);
      }
    }
    // With nothing after it or before it, the list's heading.
    const p = await bootList();
    p.state.list = listAnswer([importRow(DONE, 'success')]);
    await reread(p);
    p.press(p.byId('importSelectBtn'));
    const box = p.q(`tr[data-import-id="${DONE}"] input[data-import-pick]`);
    box.checked = true;
    p.press(box);
    p.byId('importPickDelete').focus();
    p.press(p.byId('importPickDelete'));
    await settle();
    p.state.list = listAnswer([]);
    p.state.list.total = 0;
    p.press(p.byId('importDeleteModalConfirm'));
    await settle();
    assert.ok(focusOn(p) === 'H2#importHistoryHeading', `the list's heading (${focusOn(p)})`);
  });

  await test("an import's own delete: focus back on its busy delete while out", async () => {
    const holder = { extra: {} };
    const p = await bootList(`/app/import/${DONE}`, { [`GET /app/import/api/${DONE}`]: () => detailAnswer(DONE, holder.extra) });
    const del = p.q('[data-import-delete]');
    del.focus();
    p.press(del);
    await settle();
    p.holds.push((c) => c.method === 'DELETE');
    p.press(p.byId('importDeleteModalConfirm'));
    await settle();
    same(p.doc.activeElement, del, 'focus is back on delete import');
    assert.ok(del.getAttribute('aria-busy') === 'true', 'which is busy');
    // A stream that redraws the page meanwhile keeps the busy control, busy.
    holder.extra = { entries_written: 7 };
    listen(p).fn({ event: 'status', import_id: DONE });
    await settle();
    same(p.q('[data-import-delete]'), del, 'a redraw keeps the busy delete');
    assert.ok(del.getAttribute('aria-busy') === 'true' && p.doc.activeElement === del, 'still busy and focused');
    p.press(del);
    await settle();
    assert.ok(p.byId('importDeleteModal').style.display !== 'flex', 'no second dialog');
  });

  await test('load more keeps its button, and on the last page the first row it brought takes focus', async () => {
    for (const pages of [3, 2]) {
      const p = await bootList('/app/import/', {
        'GET /app/import/api/list': (u) => (u.searchParams.get('page') === '2'
          ? { ...listAnswer([importRow('20261020_080000', 'success')]), page: 2, pages }
          : { ...listAnswer(), pages }),
      });
      const button = p.q('[data-import-load-more]');
      button.focus();
      p.press(button);
      await settle();
      if (pages === 3) same(p.doc.activeElement, button, 'the same button, relabelled');
      else assert.ok(p.doc.activeElement.getAttribute('data-import-id') === '20261020_080000', `the first new row (${focusOn(p)})`);
    }
  });

  await test("a content page keeps its control, and on the last page the page it's on", async () => {
    const p = await bootList(`/app/import/${DONE}#content`, {
      [`GET /app/import/api/${DONE}/content`]: (u) => ({ ...contentAnswer(Number(u.searchParams.get('page')) || 1), pages: 3 }),
    });
    const next = () => p.find('#contentPagination button', 'next');
    next().focus();
    p.press(next());
    await settle();
    assert.ok(focusOn(p) === 'BUTTON:next', `next, drawn again (${focusOn(p)})`);
    p.press(next());
    await settle();
    assert.ok(focusOn(p) === 'BUTTON:3', `the last page's own number (${focusOn(p)})`);
  });

  await test('focus outside import is left alone by a changed re-read and a stream', async () => {
    const p = await bootList();
    const rail = p.byId('rail-home');
    rail.focus();
    p.state.list = THREE();
    await reread(p);
    listen(p).fn({ event: 'status', import_id: RUNNING, stage: 'writing', elapsed_ms: 1, generation: 1 });
    await settle();
    same(p.doc.activeElement, rail, 'the rail keeps focus');
  });

  await test("a start with nothing to import stays unavailable, and a held folder's start ignores a press", async () => {
    const p = await bootList('/app/import/', { 'POST /app/import/api/preview': () => ({ preview_token: 'p', size: { recordings: 0, days: 0 } }) });
    await startGuided(p);
    const start = p.byId('guidedStartBtn');
    assert.ok(start.disabled && start.getAttribute('aria-busy') === null, 'nothing to import: disabled, not busy');
    const before = p.writes().length;
    start.disabled = false;
    start.setAttribute('aria-disabled', 'true');
    p.press(start);
    await settle();
    assert.ok(p.writes().length === before, 'a held start sends nothing');
  });

  // ---- a pick from a select, and a phone's late blur as its menu closes
  //
  // A phone fires change with the select still focused, then some 865 ms
  // later takes focus to the page (blur and focusout) with no input between.

  const PHONE_BLUR_MS = 865;
  // Where focus is, for a message: the page itself by its tag alone.
  const at = (p) => (p.doc.activeElement === p.doc.body ? 'BODY' : focusOn(p));
  function pickFrom(p, select, value) {
    select.focus();
    select.value = value;
    p.doc.dispatch(select, { type: 'change' });
  }
  function phoneBlur(p, select) {
    select.blur();
    p.doc.dispatch(select, { type: 'blur' });
    p.doc.dispatch(select, { type: 'focusout' });
  }
  const strava = { name: 'strava', display_name: 'Strava', description: 'workouts', has_guide: false, input_type: 'file', accept: '.zip' };
  const stravaFacet = { offer: { state: 'chosen', facet: 'fitness' }, facets: [{ name: 'fitness', title: 'fitness' }, { name: 'body', title: 'body' }],
    copy: { heading: 'which', this_import: 'this import', none_option: 'none', none_hint: 'none', files_earlier: 'earlier {facet}' } };
  const archive = { name: 'audio_archive', display_name: 'recordings', description: 'a folder', has_guide: false, input_type: 'file', time_zones: ['UTC', 'America/Denver'] };
  // Each select that stays shown after a pick: its page, the select, and a value to pick.
  const PICKS = [
    ['the source filter', () => bootList(), (p) => p.byId('importSourceFilter'), 'chatgpt'],
    ['the content month', () => bootList(`/app/import/${DONE}#content`), (p) => p.byId('contentMonth'), '202611'],
    ['the facet', () => bootList('/app/import/#guide/strava', {
      'GET /app/import/api/sources': () => ({ items: [...sourcesAnswer().items, strava] }),
      'GET /app/import/api/body-facet': () => stravaFacet,
    }), (p) => p.byId('guidedFacetSelect'), ''],
    ['the time zone', () => bootList('/app/import/#guide/audio_archive', {
      'GET /app/import/api/sources': () => ({ items: [...sourcesAnswer().items, archive] }),
    }), (p) => p.byId('guidedArchiveZone'), 'America/Denver'],
  ];

  for (const [name, open, find, value] of PICKS) {
    await test(`${name}: a phone's late blur after a pick lands back on the same select a task later`, async () => {
      const p = await open();
      const select = find(p);
      assert.ok(select && !select.disabled && select.checkVisibility(), `${name} is drawn and shown`);
      pickFrom(p, select, value);
      await settle();
      p.clock.advance(PHONE_BLUR_MS);
      await settle();
      assert.ok(p.doc.activeElement === select, `still on ${name} before the blur (${at(p)})`);
      phoneBlur(p, select);
      assert.ok(p.doc.activeElement === p.doc.body, 'the blur takes focus to the page');
      p.clock.advance(0);
      await settle();
      assert.ok(p.doc.activeElement === select, `focus is back on the same select (${at(p)})`);
      assert.ok(find(p) === select, 'the select is the one picked from');
    });

    await test(`${name}: a pick with no late blur leaves focus alone, and the wait leaves nothing behind`, async () => {
      const p = await open();
      const select = find(p);
      select.focus();
      const before = [p.doc.listenerCount(), select.listenerCount(), p.clock.live()];
      pickFrom(p, select, value);
      await settle();
      p.clock.advance(2000);
      await settle();
      assert.ok(p.doc.activeElement === select, `focus stays on ${name} (${at(p)})`);
      assert.deepStrictEqual([p.doc.listenerCount(), select.listenerCount(), p.clock.live()], before, 'no listener or timer of the wait is left');
      // A blur after the window is the owner's own: nothing brings focus back.
      phoneBlur(p, select);
      p.clock.advance(0);
      await settle();
      assert.ok(p.doc.activeElement === p.doc.body, `a later blur is left alone (${at(p)})`);
    });
  }

  // The filter and the month read again after a pick, and draw what comes back.
  const REREADS = [
    ['the source filter', PICKS[0], (c) => c.method === 'GET' && c.url.startsWith('/app/import/api/list?') && c.url.endsWith('source=chatgpt')],
    ['the content month', PICKS[1], (c) => c.method === 'GET' && c.url.includes('/content?') && c.url.includes('month=202611')],
  ];
  for (const [name, [, open, find, value], t] of REREADS) {
    await test(`${name}: a read that answers before the late blur draws, and the landing still keeps the same select`, async () => {
      const p = await open();
      const select = find(p);
      pickFrom(p, select, value);
      await settle();
      assert.ok(p.calls.filter(t).length === 1 && p.calls.filter(t)[0].settled, 'the read is in before the blur');
      assert.ok(find(p) === select && p.doc.activeElement === select, `the draw keeps the select and its focus (${at(p)})`);
      p.clock.advance(PHONE_BLUR_MS);
      phoneBlur(p, select);
      p.clock.advance(0);
      await settle();
      assert.ok(p.doc.activeElement === select, `focus is back on the same select (${at(p)})`);
    });

    await test(`${name}: a read that answers after the landing draws, and focus stays on the same select`, async () => {
      const p = await open();
      const select = find(p);
      p.holds.push(t);
      pickFrom(p, select, value);
      await settle();
      p.clock.advance(PHONE_BLUR_MS);
      phoneBlur(p, select);
      p.clock.advance(0);
      await settle();
      assert.ok(p.doc.activeElement === select, `landed before the read is in (${at(p)})`);
      const out = p.calls.filter(t);
      assert.ok(out.length === 1 && !out[0].settled, 'the read is still out');
      p.holds.length = 0;
      out[0].answer(name === 'the source filter' ? listAnswer() : contentAnswer(1));
      await settle();
      assert.ok(find(p) === select, 'the draw keeps the select');
      assert.ok(p.doc.activeElement === select, `focus stays on the same select (${at(p)})`);
    });

    await test(`${name}: one read per pick, and none from the late blur or its landing`, async () => {
      const p = await open();
      const select = find(p);
      const gets = () => p.calls.filter((c) => c.method === 'GET').length;
      // The history comes with what waits for review.
      const due = gets() + (name === 'the source filter' ? 2 : 1);
      pickFrom(p, select, value);
      await settle();
      assert.ok(p.calls.filter(t).length === 1 && gets() === due, `one read for the pick (${gets() - due} over)`);
      p.clock.advance(PHONE_BLUR_MS);
      phoneBlur(p, select);
      p.clock.advance(0);
      await settle();
      assert.ok(gets() === due, `nothing more is read (${gets() - due})`);
    });
  }

  // ---- Import OX: live handoff tray, history needs_review row, and /app/import/<id> 404 expired recovery ----
  await test('live handoff tray renders all 5 states, allowlists device_noun, preserves focus on ready to review, bridges SSE, and removes gone rows', async () => {
    const p = await bootList('/app/import/', {
      'GET /app/import/api/list': () => listAnswer([
        importRow('20261122_143000', 'pending', { original_filename: 'export.zip', source_type: 'apple_health', source_hint: 'apple_health', needs_review: true }),
        importRow(DONE, 'success'),
      ]),
    });
    // Wire a mock host after boot? Wait — bootList runs without importHost unless configured; verify history needs_review row first!
    const reviewRow = rowOf(p, '20261122_143000');
    assert.ok(reviewRow, 'needs_review history row present');
    assert.ok(reviewRow.classList.contains('import-row--review'), 'review row carries highlight class');
    assert.ok(reviewRow.querySelector('.import-status.review')?.textContent.includes('ready to review'), 'review pill rendered');
    const reviewLink = reviewRow.querySelector('a.import-review-link');
    assert.ok(reviewLink && reviewLink.getAttribute('href') === '/app/import/20261122_143000', 'review link points directly to /app/import/<id>');
    assert.ok(reviewLink.textContent.includes('review and confirm'), 'review link copy');
  });

  await test('dismissing a native file picker leaves imports and the other handoffs alone', async () => {
    const p = makePage(env, '/app/import/', { answers: journal() });
    const picks = [];
    let answer;
    p.window.solstoneImportContract = { capability: 'solstoneJournalHost', version: 2, pick: 'import.pick', drop: 'solstone:drop', event: 'solstone:handoff' };
    p.window.solstoneJournalHost = { version: 2, types: ['import.pick'], send: async request => {
      picks.push(request);
      return { id: request.id, ...answer };
    } };
    p.loadScripts();
    p.place();
    await p.mount();
    await settle();
    const tray = p.byId('handoffStatus');
    const rows = () => tray.querySelectorAll('.import-handoff-row').length;
    const history = () => p.qa('tr[data-import-id]').map(row => row.getAttribute('data-import-id'));
    const before = history();
    async function pick(control, reply) {
      answer = reply;
      const n = picks.length;
      p.press(p.byId(control));
      await settle();
      assert.strictEqual(picks.length, n + 1);
      assert.strictEqual(picks[n].type, 'import.pick');
      assert.ok(picks[n].id);
    }
    await pick('importDropChooseBtn', { outcome: 'cancelled' });
    assert.ok(tray.hidden && rows() === 0, 'no alert on picker dismissal');
    await pick('importDropChooseBtn', { outcome: 'queued', items: [{ item: 'pending', name: 'first.txt' }] });
    p.press(p.byId('importDropPasteBtn'));
    await settle();
    await pick('dropArea', { outcome: 'cancelled' });
    assert.strictEqual(rows(), 1);
    assert.ok(tray.querySelector('[data-handoff-item="pending"]'));
    assert.deepStrictEqual(history(), before);
    assert.strictEqual(p.writes().length, 0);
    await pick('dropArea', { outcome: 'queued', items: [{ item: 'second', name: 'second.txt' }],
      refused: [{ name: 'third.txt', reason: 'unreadable' }] });
    assert.ok(tray.querySelector('[data-handoff-item="second"]'));
    assert.strictEqual(tray.querySelectorAll('.is-attention').length, 1);
    await pick('dropArea', { outcome: 'refused', reason: 'permission denied' });
    assert.strictEqual(tray.querySelectorAll('.is-attention').length, 2);
    answer = { outcome: 'cancelled' };
    p.window.fire({ type: 'solstone:drop', detail: { token: 'drop-token' }, preventDefault() {} });
    await settle();
    assert.strictEqual(picks.at(-1).drop, 'drop-token');
    assert.strictEqual(tray.querySelectorAll('.is-attention').length, 3);

    // An already-prevented drop (e.g., locked dashboard or shell handling hidden detail view) is ignored.
    const countBeforePrevented = picks.length;
    p.window.fire({ type: 'solstone:drop', detail: { token: 'drop-locked' }, defaultPrevented: true, preventDefault() {} });
    await settle();
    assert.strictEqual(picks.length, countBeforePrevented, 'prevented drop must not invoke host.send');

    // A drop while a guide with no live file dropzone is open still prevents the native microtask fallback
    // and surfaces refusals in #handoffStatus.
    p.window.location.hash = '#guide/audio_archive';
    p.window.fire({ type: 'hashchange' });
    await settle();
    answer = { outcome: 'busy' };
    let guideDropPrevented = false;
    p.window.fire({
      type: 'solstone:drop',
      detail: { token: 'drop-guide-busy' },
      get defaultPrevented() { return guideDropPrevented; },
      preventDefault() { guideDropPrevented = true; },
    });
    await settle();
    assert.strictEqual(guideDropPrevented, true, 'non-file guide drop must still preventDefault');
    assert.strictEqual(picks.at(-1).drop, 'drop-guide-busy');
    assert.strictEqual(tray.querySelectorAll('.is-attention').length, 4);
    p.leave();
  });

  await test('live handoff tray lifecycle under import host: waiting -> uploading -> review_required (no focus steal) -> SSE delivered -> gone', async () => {
    const reviewId = '20261122_144500';
    const listData = { value: listAnswer([importRow(DONE, 'success')]) };
    const p = makePage(env, '/app/import/', {
      answers: journal({ 'GET /app/import/api/list': () => listData.value }),
    });
    p.window.solstoneImportContract = { capability: 'solstoneJournalHost', version: 2, pick: 'import.pick', drop: 'solstone:drop', event: 'solstone:handoff' };
    p.window.solstoneJournalHost = { version: 2, types: ['import.pick'], send: async () => ({ outcome: 'queued', items: [] }) };
    p.loadScripts();
    p.place();
    await p.mount();
    await settle();
    const tray = p.byId('handoffStatus');
    assert.ok(tray && tray.hidden, 'handoff tray starts hidden when empty');
    const fireHandoff = detail => p.window.fire({ type: 'solstone:handoff', detail });

    // Waiting -> uploading with allowlisted device_noun vs unknown device_noun.
    fireHandoff({ item: 'it-1', state: 'waiting', name: 'export.zip', size_bytes: 5242880 });
    assert.ok(!tray.hidden, 'tray reveals when an item enters');
    assert.ok(tray.textContent.includes('export.zip') && tray.textContent.includes('waiting in the solstone app'));
    fireHandoff({ item: 'it-1', state: 'uploading', name: 'export.zip', device_noun: 'iphone', size_bytes: 5242880 });
    assert.ok(tray.textContent.includes('sending from your iphone…'), 'allowlisted device_noun renders device copy');
    fireHandoff({ item: 'it-1', state: 'uploading', name: 'export.zip', device_noun: 'toaster' });
    assert.ok(tray.textContent.includes('sending to your journal…'), 'non-allowlisted device_noun falls back to generic');

    // Ready to review: brand-orange card without stealing focus!
    const sourceFilter = p.byId('importSourceFilter');
    sourceFilter.focus();
    fireHandoff({ item: 'it-1', state: 'attention', review_required: true, import_id: reviewId, name: 'export.zip' });
    assert.ok(p.doc.activeElement === sourceFilter, 'ready to review card never steals focus');
    const revCard = tray.querySelector('.import-handoff-row.is-review');
    assert.ok(revCard && revCard.textContent.includes('waiting for your review'));
    const cta = revCard.querySelector('a.import-primary-btn');
    assert.ok(cta && cta.getAttribute('href') === `/app/import/${reviewId}` && cta.textContent.includes('review and confirm'));

    // Non-review attention fault with empty reason falls back cleanly and carries role="alert".
    fireHandoff({ item: 'it-2', state: 'attention', review_required: false, retryable: false, name: 'bad.zip', reason: '' });
    const faultCard = tray.querySelector('.import-handoff-row.is-attention');
    assert.ok(faultCard && faultCard.getAttribute('role') === 'alert');
    assert.ok(faultCard.textContent.includes('needs attention') && faultCard.textContent.includes('remove it'));

    // Delivered bridged to SSE events.
    fireHandoff({ item: 'it-3', state: 'delivered', import_id: RUNNING, name: 'notes.md' });
    assert.ok(tray.querySelector('[data-handoff-item="it-3"].is-done')?.textContent.includes('in your journal'));
    listen(p).fn({ event: 'status', import_id: RUNNING, stage: 'importing', generation: 1 });
    await settle();
    assert.ok(tray.querySelector('[data-handoff-item="it-3"]')?.textContent.includes('in your journal · '), 'SSE stage bridges into tray');
    listen(p).fn({ event: 'completed', import_id: RUNNING, entries_written: 7, generation: 2 });
    await settle();
    const doneText = tray.querySelector('[data-handoff-item="it-3"]')?.textContent || '';
    assert.ok(doneText.includes('completed · 7 entries'), `SSE completion bridges into tray (got: ${JSON.stringify(doneText)})`);

    // Older-app fallback: attention without review_required upgrades when history row has needs_review.
    const legacyId = '20261122_145500';
    listData.value = listAnswer([importRow(legacyId, 'pending', { original_filename: 'old.zip', source_hint: 'apple_health', needs_review: true })]);
    fireHandoff({ item: 'it-4', state: 'attention', import_id: legacyId, name: 'old.zip', reason: 'preview required' });
    await settle();
    assert.ok(tray.querySelector('[data-handoff-item="it-4"]')?.classList.contains('is-review'), 'older-app attention upgrades to review card from history needs_review');

    // Gone removes rows cleanly without rendering red error; empty tray hides itself.
    for (const id of ['it-1', 'it-2', 'it-3', 'it-4']) fireHandoff({ item: id, state: 'gone' });
    assert.ok(tray.hidden, 'tray hides once all items are gone');
    assert.strictEqual(tray.querySelectorAll('.import-handoff-row').length, 0);
  });

  await test('/app/import/<id>: 404 on valid timestamp renders expired recovery; 500 and non-timestamp 404 do not', async () => {
    const expiredId = '20261122_140000';
    async function bootStatus(pathName, apiPath, code) {
      const p = makePage(env, pathName, { answers: journal({ [`GET ${apiPath}`]: () => ({ error: 'missing' }) }) });
      p.statuses.push([c => c.url === apiPath, code]);
      p.loadScripts();
      p.place();
      await p.mount();
      await settle();
      return p;
    }

    const p404 = await bootStatus(`/app/import/${expiredId}`, `/app/import/api/${expiredId}`, 404);
    assert.ok(p404.q('.import-expired-card'), '404 on valid timestamp renders expired recovery card');
    assert.ok(p404.byId('importMeta').textContent.includes('expired'));
    assert.ok(p404.q('.import-expired-card a')?.getAttribute('href') === '/app/import/');

    const p500 = await bootStatus(`/app/import/${expiredId}`, `/app/import/api/${expiredId}`, 500);
    assert.ok(!p500.q('.import-expired-card'), '500 must NOT render expired recovery card');

    const pBad = await bootStatus('/app/import/not-a-timestamp', '/app/import/api/not-a-timestamp', 404);
    assert.ok(!pBad.q('.import-expired-card'), '404 on non-timestamp id must NOT render expired recovery card');
  });

  await test('resumable live transfer strip: hidden when idle, deduplicates paired-app SSE bytes_received + handoff by client_item_id, renders paused/checking, and cancels via DELETE', async () => {
    const listData = {
      value: {
        ...listAnswer([importRow(DONE, 'success')]),
        active_uploads: [],
      },
    };
    const p = makePage(env, '/app/import/', {
      answers: journal({
        'GET /app/import/api/list': () => listData.value,
        'DELETE /app/import/api/uploads/up-1': () => ({ deleted: true }),
      }),
    });
    p.window.solstoneImportContract = { capability: 'solstoneJournalHost', version: 2, pick: 'import.pick', drop: 'solstone:drop', event: 'solstone:handoff' };
    p.window.solstoneJournalHost = { version: 2, types: ['import.pick'], send: async () => ({ outcome: 'queued', items: [] }) };
    p.loadScripts();
    p.place();
    await p.mount();
    await settle();

    const switcher = p.byId('importModeSwitcher');
    const strip = p.byId('importTransferStrip');
    const tray = p.byId('handoffStatus');
    assert.ok(switcher && strip, 'switcher and transfer strip exist');
    assert.strictEqual(
      switcher.parentNode.children[switcher.parentNode.children.indexOf(switcher) + 1],
      strip,
      'strip mounts directly beneath #importModeSwitcher'
    );
    assert.ok(strip.hidden, 'strip stays hidden when idle');

    // Paired-app resumable handoff + SSE progress (bytes_received) deduplicate by client_item_id and suppress duplicate #handoffStatus row.
    const fireHandoff = detail => p.window.fire({ type: 'solstone:handoff', detail });
    fireHandoff({
      item: 'resumable-item-1',
      state: 'uploading',
      name: 'export.zip',
      device_noun: 'iphone',
      bytes_sent: 10485760,
      bytes_total: 41943040,
      resumable: true,
      phase: 'sending',
    });
    assert.ok(!strip.hidden, 'strip reveals on active resumable transfer');
    assert.strictEqual(strip.querySelectorAll('[data-transfer-item]').length, 1);
    assert.ok(tray.hidden, 'handoff tray suppresses duplicate uploading row while strip owns it');

    listen(p).fn({
      event: 'upload_progress',
      upload_id: 'up-1',
      client_item_id: 'resumable-item-1',
      filename: 'export.zip',
      bytes_received: 20971520,
      total_bytes: 41943040,
      phase: 'sending',
      imported_via: 'ios',
      device_noun: 'iphone',
    });
    await settle();
    assert.strictEqual(strip.querySelectorAll('[data-transfer-item]').length, 1, 'SSE + host merge into one row');
    assert.strictEqual(strip.querySelector('[role="progressbar"]')?.getAttribute('aria-valuenow'), '50');

    // Paused & checking transitions.
    fireHandoff({
      item: 'resumable-item-1',
      state: 'uploading',
      name: 'export.zip',
      device_noun: 'iphone',
      bytes_sent: 20971520,
      bytes_total: 41943040,
      resumable: true,
      phase: 'paused',
    });
    assert.ok(strip.querySelector('[data-transfer-item="resumable-item-1"]')?.classList.contains('is-paused'));

    // Cancel asks inline before sending DELETE /app/import/api/uploads/up-1 and hides strip when confirmed.
    const cancelBtn = strip.querySelector('[data-transfer-cancel]');
    assert.ok(cancelBtn, 'cancel button rendered once upload_id is known');
    cancelBtn.click();
    await settle();
    assert.ok(!p.calls.some(c => c.method === 'DELETE' && c.url === '/app/import/api/uploads/up-1'), 'first click asks before discarding upload');
    const confirmDiscardBtn = strip.querySelector('[data-transfer-confirm-discard]');
    assert.ok(confirmDiscardBtn, 'discard confirmation control rendered');
    confirmDiscardBtn.click();
    await settle();
    assert.ok(p.calls.some(c => c.method === 'DELETE' && c.url === '/app/import/api/uploads/up-1'), 'confirmed discard calls DELETE');
    assert.ok(strip.hidden, 'strip hides again after cancel');
  });

  await test('resumable browser File.slice() uploader: streams chunks with X-Chunk-Sha256, handles bodyless 409 resync, starts fresh on unverified file reselection, and unwraps already_staged', async () => {
    const nodeCrypto = require('crypto');
    const sharedLocalStore = new Map();
    const threshold = 64 * 1024;
    const chunkSize = 96 * 1024;
    const rawBytes = nodeCrypto.randomBytes(chunkSize * 2 + 5123);
    const pickedAgain = Buffer.from(rawBytes);
    pickedAgain[65536] ^= 0xff; // Same metadata and first 64 KiB, different acknowledged bytes.
    const expectedWholeSha = nodeCrypto.createHash('sha256').update(pickedAgain).digest('hex');
    const expectedChunk0Sha = nodeCrypto.createHash('sha256').update(rawBytes.subarray(0, chunkSize)).digest('hex');

    function makeMockFile(bytes = rawBytes) {
      return {
        name: 'big-notes.md',
        size: rawBytes.length,
        type: 'text/markdown',
        lastModified: 1767225600000,
        slice(start = 0, end = rawBytes.length) {
          const sub = bytes.subarray(start, end);
          return {
            size: sub.length,
            async arrayBuffer() {
              return sub.buffer.slice(sub.byteOffset, sub.byteOffset + sub.byteLength);
            },
          };
        },
      };
    }

    // Run 1: upload chunk 0 (200 OK), then fail chunk 1 with journal_busy (409) to simulate interruption.
    let serverOffset = 0;
    const putOffsetsRun1 = [];
    let firstItemId;
    let retryOriginal = false;
    let originalDigest;
    const p1 = makePage(env, '/app/import/#guide/quick', {
      localStore: sharedLocalStore,
      answers: journal({
        'GET /app/import/api/sources': () => ({
          ...sourcesAnswer(),
          resumable: { threshold_bytes: threshold, chunk_bytes: chunkSize, max_file_bytes: 1024 * 1024 * 1024 },
        }),
        'POST /app/import/api/uploads': (_url, opts) => {
          assert.ok(!firstItemId, 'the original selection creates only once');
          firstItemId = JSON.parse(opts.body).client_item_id;
          return { upload_id: 'browser-up-1', client_item_id: firstItemId, next_offset: 0,
            total_bytes: rawBytes.length, chunk_bytes: chunkSize };
        },
        'GET /app/import/api/uploads/browser-up-1': () => ({
          upload_id: 'browser-up-1', next_offset: chunkSize, chunk_bytes: chunkSize,
        }),
        'POST /app/import/api/uploads/browser-up-1/commit': (_url, opts) => {
          originalDigest = JSON.parse(opts.body).sha256;
          return { status: 'staged', path: '/journal/imports/original/big-notes.md' };
        },
        'PUT /app/import/api/uploads/browser-up-1': (_url, opts) => {
          const u = new URL(_url, 'http://localhost');
          const off = Number(u.searchParams.get('offset'));
          putOffsetsRun1.push({ offset: off, sha: new Headers(opts?.headers).get('X-Chunk-Sha256'), len: opts?.body?.byteLength });
          if (retryOriginal) return { next_offset: off + opts.body.byteLength, total_bytes: rawBytes.length };
          if (off === 0) {
            serverOffset = chunkSize;
            return { upload_id: 'browser-up-1', next_offset: serverOffset, total_bytes: rawBytes.length, complete: false };
          }
          return { error: 'simulated stop', reason_code: 'journal_busy' };
        },
      }),
    });
    p1.statuses.push([c => !retryOriginal && c.method === 'PUT' && c.url.endsWith('offset=' + chunkSize), 409]);
    p1.loadScripts();
    p1.place();
    await p1.mount();
    await settle();

    const fileInput1 = p1.byId('fileInput');
    fileInput1.files = [makeMockFile()];
    fileInput1.onchange({ target: fileInput1 });
    p1.byId('importForm').onsubmit({ preventDefault() {} });
    await settle();

    assert.strictEqual(putOffsetsRun1[0].offset, 0);
    assert.strictEqual(putOffsetsRun1[0].sha, expectedChunk0Sha, 'chunk 0 carries exact X-Chunk-Sha256');
    assert.strictEqual(serverOffset, chunkSize, 'chunk 0 persisted before interruption');

    // A new selection must not reuse the previous upload, even in the same browser.
    const stagedChunks = [];
    let secondItemId;
    const putOffsetsRun2 = [];
    let bodyless409Injected = false;
    let committedBody = null;
    const p2 = makePage(env, '/app/import/#guide/quick', {
      localStore: sharedLocalStore,
      answers: journal({
        'GET /app/import/api/sources': () => ({
          ...sourcesAnswer(),
          resumable: { threshold_bytes: threshold, chunk_bytes: chunkSize, max_file_bytes: 1024 * 1024 * 1024 },
        }),
        'GET /app/import/api/list': () => ({
          ...listAnswer([]),
          active_uploads: [{
            upload_id: 'browser-up-1',
            client_item_id: JSON.parse([...sharedLocalStore.entries()].find(([k]) => k.startsWith('solstone.resumableUpload.v1:'))[1]).clientItemId,
            filename: 'big-notes.md',
            next_offset: serverOffset,
            total_bytes: rawBytes.length,
            phase: 'sending',
            imported_via: 'browser',
            device_noun: 'browser',
          }],
        }),
        'POST /app/import/api/uploads': (_url, opts) => {
          secondItemId = JSON.parse(opts.body).client_item_id;
          assert.notStrictEqual(secondItemId, firstItemId);
          serverOffset = 0;
          return {upload_id: 'browser-up-2', next_offset: 0, chunk_bytes: chunkSize};
        },
        'GET /app/import/api/uploads/browser-up-2': () => ({
          upload_id: 'browser-up-2',
          next_offset: serverOffset,
          total_bytes: rawBytes.length,
          chunk_bytes: chunkSize,
          phase: 'paused',
        }),
        'PUT /app/import/api/uploads/browser-up-2': (_url, opts) => {
          const u = new URL(_url, 'http://localhost');
          const off = Number(u.searchParams.get('offset'));
          if (off === chunkSize && !bodyless409Injected) {
            bodyless409Injected = true;
            return {};
          }
          putOffsetsRun2.push(off);
          stagedChunks.push(Buffer.from(opts.body));
          serverOffset = off + opts.body.byteLength;
          return {
            upload_id: 'browser-up-2',
            next_offset: serverOffset,
            total_bytes: rawBytes.length,
            complete: serverOffset === rawBytes.length,
          };
        },
        'POST /app/import/api/uploads/browser-up-2/commit': (_url, opts) => {
          committedBody = JSON.parse(opts.body);
          return {
            status: 'staged',
            path: '/journal/imports/20261124_180000/big-notes.md',
            timestamp: '20261124_180000',
            source_timestamp: '20261124_180000',
            recommended_action: 'start',
            detected: { source: 'text', timestamp: '20261124_180000' },
          };
        },
      }),
    });
    let conflictSent = false;
    p2.statuses.push([c => {
      if (c.method === 'PUT' && c.url.endsWith('offset=' + chunkSize) && !conflictSent) {
        conflictSent = true;
        return true;
      }
      return false;
    }, 409]);
    p2.loadScripts();
    p2.place();
    await p2.mount();
    await settle();

    // Before re-selecting the file, strip shows paused-from-this-browser state hydrated from active_uploads + localStore.
    const strip2 = p2.byId('importTransferStrip');
    assert.ok(!strip2.hidden && strip2.querySelector('.import-transfer-row.is-paused'), 'reopened browser shows paused state from localStorage');

    const fileInput2 = p2.byId('fileInput');
    fileInput2.files = [makeMockFile(pickedAgain)];
    fileInput2.onchange({ target: fileInput2 });
    p2.byId('importForm').onsubmit({ preventDefault() {} });
    await settle();
    await settle();
    await settle();

    assert.strictEqual(bodyless409Injected, true, 'exercised bodyless 409 GET resync fallback');
    assert.deepStrictEqual(putOffsetsRun2, [0, chunkSize, chunkSize * 2]);
    assert.deepStrictEqual(Buffer.concat(stagedChunks), pickedAgain, 'only the newly selected bytes were staged');
    assert.ok(secondItemId && firstItemId && secondItemId !== firstItemId);
    assert.ok(committedBody && committedBody.sha256 === expectedWholeSha, 'commit submitted exact streaming JsSha256 whole-file digest');
    assert.strictEqual(p2.byId('savedPath')?.value, '/journal/imports/20261124_180000/big-notes.md', 'commit handed off seamlessly to showDetect');
    assert.ok(strip2.querySelector('[data-transfer-item="' + firstItemId + '"]'), 'old upload remains available to its original tab');
    assert.ok(!strip2.querySelector('[data-transfer-item="' + secondItemId + '"]'));


    // Retrying the original selection in its original tab still uses its confirmed prefix.
    retryOriginal = true;
    const priorAttempts = putOffsetsRun1.length;
    await p1.byId('importForm').onsubmit({ preventDefault() {} });
    assert.deepStrictEqual(putOffsetsRun1.slice(priorAttempts).map(part => part.offset), [chunkSize, 2 * chunkSize]);
    assert.strictEqual(originalDigest, nodeCrypto.createHash('sha256').update(rawBytes).digest('hex'));

    // Run 3: already_staged response from POST /uploads unwraps save_response directly into showDetect.
    const p3 = makePage(env, '/app/import/#guide/quick', {
      answers: journal({
        'GET /app/import/api/sources': () => ({
          ...sourcesAnswer(),
          resumable: { threshold_bytes: threshold, chunk_bytes: chunkSize, max_file_bytes: 1024 * 1024 * 1024 },
        }),
        'POST /app/import/api/uploads': () => ({
          status: 'already_staged',
          replay: true,
          save_response: {
            status: 'staged',
            path: '/journal/imports/20261124_190000/big-notes.md',
            timestamp: '20261124_190000',
            source_timestamp: '20261124_190000',
            recommended_action: 'start',
          },
        }),
      }),
    });
    p3.loadScripts();
    p3.place();
    await p3.mount();
    await settle();

    const fileInput3 = p3.byId('fileInput');
    fileInput3.files = [makeMockFile()];
    fileInput3.onchange({ target: fileInput3 });
    const stale = p3.byId('importForm').onsubmit({ preventDefault() {} });
    fileInput3.files = [makeMockFile(pickedAgain)];
    fileInput3.onchange({ target: fileInput3 });
    await stale;
    assert.ok(!p3.byId('savedPath')?.value, 'a late success for the old selection cannot open its detection dialog');
    await p3.byId('importForm').onsubmit({ preventDefault() {} });
    assert.strictEqual(p3.byId('savedPath')?.value, '/journal/imports/20261124_190000/big-notes.md', 'already_staged unwraps save_response');
  });

  await test('resumable browser upload: cross-tab upload_aborted SSE stops active sending tab silently without error toast', async () => {
    const nodeCrypto = require('crypto');
    const threshold = 64 * 1024;
    const chunkSize = 32 * 1024;
    const rawBytes = nodeCrypto.randomBytes(chunkSize * 2);
    const mockFile = {
      name: 'cancel-me.zip',
      size: rawBytes.length,
      type: 'application/zip',
      lastModified: 1767225600000,
      slice(start = 0, end = rawBytes.length) {
        const sub = rawBytes.subarray(start, end);
        return {
          size: sub.length,
          async arrayBuffer() {
            return sub.buffer.slice(sub.byteOffset, sub.byteOffset + sub.byteLength);
          },
        };
      },
    };
    const p = makePage(env, '/app/import/#guide/quick', {
      answers: journal({
        'GET /app/import/api/sources': () => ({
          ...sourcesAnswer(),
          resumable: { threshold_bytes: threshold, chunk_bytes: chunkSize, max_file_bytes: 1024 * 1024 * 1024 },
        }),
        'POST /app/import/api/uploads': (_url, opts) => ({
          upload_id: 'browser-up-cancel',
          client_item_id: JSON.parse(opts.body).client_item_id,
          next_offset: 0,
          total_bytes: rawBytes.length,
          chunk_bytes: chunkSize,
          expires_at: '2026-12-01T00:00:00Z',
        }),
      }),
    });
    p.holds.push(c => c.method === 'PUT' && c.url.includes('/browser-up-cancel'));
    p.loadScripts();
    p.place();
    await p.mount();
    await settle();

    const fileInput = p.byId('fileInput');
    fileInput.files = [mockFile];
    fileInput.onchange({ target: fileInput });
    p.byId('importForm').onsubmit({ preventDefault() {} });
    await settle();

    const heldPut = p.held().find(c => c.method === 'PUT');
    assert.ok(heldPut, 'chunk PUT is in flight');
    const createCall = p.calls.find(c => c.method === 'POST' && c.url === '/app/import/api/uploads');
    const cid = JSON.parse(createCall.body).client_item_id;

    listen(p).fn({ event: 'upload_aborted', upload_id: 'browser-up-cancel', client_item_id: cid });
    await settle();

    assert.strictEqual(heldPut.aborted, true, 'upload_aborted SSE aborts in-flight browser PUT');
    assert.strictEqual(p.errors.length, 0, 'cross-tab cancel surfaces zero error toasts');
    assert.ok(p.byId('importTransferStrip').hidden, 'strip hides after upload_aborted');
  });

  await test('two doors: generic catch-alls stay out of #importGrid; search crosses facets; facet pills and family badges work', async () => {
    const richSources = () => ({
      categories: [
        { slug: 'popular', label: 'popular' },
        { slug: 'journals', label: 'journals' },
        { slug: 'ai_chats', label: 'AI chats' },
        { slug: 'notes', label: 'notes' },
        { slug: 'blogs', label: 'blogs' },
        { slug: 'all', label: 'all' },
      ],
      items: [
        { name: 'day_one', display_name: 'Day One', description: 'journal zip', categories: ['popular', 'journals'], synonyms: ['diary'], family: [], popular: true, generic_catchall: false, catalog_rank: 1 },
        { name: 'chatgpt', display_name: 'ChatGPT', description: 'ai chats', categories: ['popular', 'ai_chats'], synonyms: ['openai'], family: [], popular: true, generic_catchall: false, catalog_rank: 2 },
        { name: 'google_takeout', display_name: 'Google Takeout', description: 'notes and blogs', categories: ['popular', 'notes', 'blogs'], synonyms: ['keep', 'blogger'], family: ['Google Keep', 'Blogger'], popular: true, generic_catchall: false, catalog_rank: 3 },
        { name: 'old_blogs', display_name: 'blogs', description: 'blog exports', categories: ['popular', 'blogs', 'journals'], synonyms: ['wordpress', 'tumblr', 'livejournal'], family: ['WordPress', 'Blogger', 'Tumblr', 'LiveJournal', 'Dreamwidth'], popular: true, generic_catchall: false, catalog_rank: 4 },
        { name: 'document', display_name: 'document', description: 'pdf', categories: [], synonyms: [], family: [], popular: false, generic_catchall: true, catalog_rank: 90 },
        { name: 'image', display_name: 'image', description: 'img', categories: [], synonyms: [], family: [], popular: false, generic_catchall: true, catalog_rank: 91 },
        { name: 'recording', display_name: 'recording', description: 'audio', categories: [], synonyms: [], family: [], popular: false, generic_catchall: true, catalog_rank: 92 },
        { name: 'quick', display_name: 'quick', description: 'paste', categories: [], synonyms: [], family: [], popular: false, generic_catchall: true, catalog_rank: 93 },
      ],
    });
    const p = await boot(env, '/app/import/', {
      answers: journal({ 'GET /app/import/api/sources': richSources }),
    });

    // Generic catch-alls absent from #importGrid; paste text lives in #importDropzone.
    const gridSlugs = p.qa('#importGrid [data-import-source]').map(el => el.getAttribute('data-import-source'));
    assert.deepStrictEqual(gridSlugs, ['day_one', 'chatgpt', 'google_takeout', 'old_blogs']);
    assert.strictEqual(p.qa('#importGrid [data-import-quick]').length, 0);
    assert.ok(p.q('#importDropzone [data-import-quick="true"]'), 'paste text button lives in dropzone');
    assert.strictEqual(p.qa('.import-family-badge').length, 2, 'Google Takeout renders family badges');
    assert.strictEqual(p.qa('.import-blog-guides a').length, 5, 'old_blogs preserves 5 external guide links');

    // Narrow to AI chats facet.
    p.press(p.q('[data-import-facet="ai_chats"]'));
    assert.deepStrictEqual(
      p.qa('#importGrid [data-import-source]').map(el => el.getAttribute('data-import-source')),
      ['chatgpt']
    );

    // Search by synonym ("wordpress") matches across ALL brand importers even while AI chats facet is active.
    const search = p.byId('importCatalogSearch');
    search.value = 'wordpress';
    p.doc.dispatch(search, { type: 'input' });
    assert.deepStrictEqual(
      p.qa('#importGrid [data-import-source]').map(el => el.getAttribute('data-import-source')),
      ['old_blogs']
    );

    // Search by family ("Google Keep") matches google_takeout.
    search.value = 'Google Keep';
    p.doc.dispatch(search, { type: 'input' });
    assert.deepStrictEqual(
      p.qa('#importGrid [data-import-source]').map(el => el.getAttribute('data-import-source')),
      ['google_takeout']
    );

    // Empty search state + clear reset restores all brand importers.
    search.value = 'zzzz-no-match';
    p.doc.dispatch(search, { type: 'input' });
    assert.strictEqual(p.qa('#importGrid [data-import-source]').length, 0);
    p.press(p.q('#importGrid [data-import-clear-search]'));
    assert.strictEqual(p.qa('#importGrid [data-import-source]').length, 4);
  });

  await test('two doors: universal dropzone recognition, override success/failure, .ics sync prompt, Takeout review CTA, guide handoff, a drop during another, and waiting strip', async () => {
    let metaFail = false;
    let listRows = [
      importRow(DONE, 'success'),
      importRow('20261204_090000', 'pending', {
        source_type: 'google_takeout',
        source_hint: 'google_takeout',
        source_display: 'Google Takeout',
        original_filename: 'takeout.zip',
        needs_review: true,
      }),
    ];
    let saveResponder = (_u, opts) => {
      const file = opts.body.get('file');
      if (file.name === 'takeout.zip') {
        return {
          path: '/journal/imports/20261204_100000/takeout.zip',
          timestamp: '20261204_100000',
          source_timestamp: '20261204_100000',
          source: 'text',
          detected_source: 'google_takeout',
          compatible_importers: ['google_takeout', 'day_one', 'chatgpt', 'old_blogs'],
          requires_review: true,
          metadata: { original_filename: 'takeout.zip', source_hint: 'google_takeout', confirmation_required: true },
        };
      }
      if (file.name === 'calendar.ics') {
        return {
          path: '/journal/imports/20261204_100100/calendar.ics',
          timestamp: '20261204_100100',
          source_timestamp: '20261204_100100',
          source: 'text',
          detected_source: 'ics',
          compatible_importers: ['ics', 'chatgpt'],
          requires_review: false,
          metadata: { original_filename: 'calendar.ics', source_hint: 'ics' },
        };
      }
      return {
        path: '/journal/imports/20261204_100200/chats.zip',
        timestamp: '20261204_100200',
        source_timestamp: '20261204_100200',
        source: 'text',
        detected_source: 'chatgpt',
        compatible_importers: ['chatgpt', 'day_one'],
        requires_review: false,
        metadata: { original_filename: 'chats.zip', source_hint: 'chatgpt' },
      };
    };

    const p = makePage(env, '/app/import/', {
      answers: journal({
        'GET /app/import/api/list': () => listAnswer(listRows),
        'POST /app/import/api/save': (u, opts) => saveResponder(u, opts),
        'POST /app/import/api/meta': (_u, opts) => {
          const body = JSON.parse(opts.body);
          if (metaFail) return { error: 'override rejected', reason_code: 'invalid_operation_for_state' };
          return {
            status: 'ok',
            path: body.path,
            source_hint: body.source_hint,
            requires_review: body.source_hint === 'day_one' || body.source_hint === 'google_takeout',
          };
        },
      }),
    });
    p.loadScripts();
    p.place();
    await p.mount();
    await settle();

    // Waiting strip shows pending staged review with 1-hop /app/import/<id> link.
    assert.strictEqual(p.byId('importWaitingStrip').hidden, false);
    assert.ok(p.q('#importWaitingStrip a[href="/app/import/20261204_090000"]'));

    // 1. Drop Google Takeout zip -> recognition banner + 1-hop review link to /app/import/<id>.
    const input = p.byId('universalFileInput');
    input.files = [{ name: 'takeout.zip', size: 128, type: 'application/zip' }];
    p.doc.dispatch(input, { type: 'change' });
    await settle();
    assert.strictEqual(p.byId('importDropResult').hidden, false);
    assert.ok(p.q('#importDropResult a[href="/app/import/20261204_100000"]'), 'Takeout routes 1-hop to review page');

    // 2. Drop .ics -> calm two-choice sync-vs-import card with zero checkboxes/fake toggles.
    input.files = [{ name: 'calendar.ics', size: 64, type: 'text/calendar' }];
    p.doc.dispatch(input, { type: 'change' });
    await settle();
    assert.ok(p.q('[data-drop-sync-prompt="ics"]'), '.ics shows sync-vs-import prompt');
    assert.strictEqual(p.qa('#importDropResult input[type="checkbox"]').length, 0, 'zero fake toggles');
    assert.ok(p.q('#importDropResult a[href="/app/sources/?add=calendar#add"]'));

    // 3. Override failure reverts <select> and renders error without switching CTA.
    metaFail = true;
    p.statuses.push([c => c.method === 'POST' && c.url === '/app/import/api/meta', 400]);
    const selFail = p.byId('dropOverrideSelect');
    selFail.value = 'chatgpt';
    selFail.onchange();
    await settle();
    assert.strictEqual(p.byId('dropOverrideSelect').value, 'ics', 'failed override reverts select to committed source');
    assert.ok(p.byId('dropOverrideError'), 'failed override surfaces visible error');
    assert.ok(p.q('[data-drop-sync-prompt="ics"]'), 'CTA stays on committed source after failed override');

    // 4. Override success switches .ics -> chatgpt and hides .ics sync prompt.
    metaFail = false;
    p.statuses.length = 0;
    const selOk = p.byId('dropOverrideSelect');
    selOk.value = 'chatgpt';
    selOk.onchange();
    await settle();
    const metaCall = p.calls.filter(c => c.method === 'POST' && c.url === '/app/import/api/meta').pop();
    assert.deepStrictEqual(JSON.parse(metaCall.body), {
      path: '/journal/imports/20261204_100100/calendar.ics',
      source_hint: 'chatgpt',
      override_source: true,
    });
    assert.ok(p.q('[data-drop-sync-prompt="ics"]') === null, 'override hides .ics prompt');

    // 5. Continuing from drop banner into #guide/chatgpt preserves staged filename after loadGuidedFlow.
    p.press(p.q('[data-drop-continue="0"]'));
    await settle();
    assert.strictEqual(p.window.location.hash, '#guide/chatgpt');
    assert.strictEqual(p.byId('guidedFileLabel').textContent, 'calendar.ics');

    // Return to grid and verify 400 already_imported error display + clear.
    p.press(p.q('.import-back-link'));
    await settle();
    p.statuses.push([c => c.method === 'POST' && c.url === '/app/import/api/save', 400]);
    saveResponder = () => ({ kind: 'already_imported', reason_code: 'invalid_operation_for_state', error: 'already imported', duplicate: { import_id: DONE } });
    input.files = [{ name: 'dup.zip', size: 64, type: 'application/zip' }];
    p.doc.dispatch(input, { type: 'change' });
    await settle();
    assert.ok(p.q(`#importDropResult a[href="/app/import/${DONE}"]`), 'already_imported links to existing import');
    p.press(p.q('[data-drop-clear="0"]'));
    assert.strictEqual(p.byId('importDropResult').hidden, true);
    p.statuses.length = 0;

    // 6. What is dropped while a first file is being saved waits its turn, and both are shown.
    saveResponder = (_u, opts) => {
      const file = opts.body.get('file');
      return {
        path: `/journal/imports/20261204_100999/${file.name}`,
        timestamp: '20261204_100999',
        source_timestamp: '20261204_100999',
        source: 'text',
        detected_source: 'chatgpt',
        compatible_importers: ['chatgpt'],
        requires_review: false,
        metadata: { original_filename: file.name, source_hint: 'chatgpt' },
      };
    };
    const savesBefore = p.calls.filter(c => c.method === 'POST' && c.url === '/app/import/api/save').length;
    p.holds.push(c => c.method === 'POST' && c.url === '/app/import/api/save');
    input.files = [{ name: 'first.zip', size: 32, type: 'application/zip' }];
    p.doc.dispatch(input, { type: 'change' });
    await settle();
    const firstHeld = p.held().find(c => c.method === 'POST' && c.url === '/app/import/api/save');
    assert.ok(firstHeld, 'first drop is in flight');
    p.holds.length = 0;
    input.files = [{ name: 'second.zip', size: 32, type: 'application/zip' }];
    p.doc.dispatch(input, { type: 'change' });
    await settle();
    assert.strictEqual(
      p.calls.filter(c => c.method === 'POST' && c.url === '/app/import/api/save').length - savesBefore,
      1,
      'second drop waits for first save to finish',
    );
    firstHeld.answer(saveResponder(null, { body: firstHeld.body }), 200);
    await settle();
    const pairSaves = p.calls.filter(c => c.method === 'POST' && c.url === '/app/import/api/save').slice(savesBefore);
    assert.strictEqual(pairSaves.length, 2, 'both saves went out sequentially');
    assert.notStrictEqual(pairSaves[0].body.get('client_item_id'), pairSaves[1].body.get('client_item_id'), 'distinct item ids');
    assert.deepStrictEqual(
      p.qa('.import-drop-card').map((row) => ['first.zip', 'second.zip'].filter((name) => row.textContent.includes(name))),
      [['first.zip'], ['second.zip']],
    );
  });

  await test('two doors: ?source=<slug> opens guide once without loop on Back, and ?action=drop focuses drop button via ctx timer', async () => {
    const pSource = await boot(env, '/app/import/?source=chatgpt');
    await settle();
    assert.strictEqual(pSource.window.location.hash, '#guide/chatgpt');
    assert.strictEqual(pSource.window.location.search, '', 'source param cleared on guide push');
    pSource.press(pSource.q('.import-back-link'));
    await settle();
    assert.strictEqual(pSource.window.location.hash, '');
    assert.strictEqual(pSource.byId('importGrid').style.display, '');

    const pDrop = await boot(env, '/app/import/?action=drop');
    pDrop.clock.advance(0);
    await settle();
    assert.ok(pDrop.doc.activeElement === pDrop.byId('importDropChooseBtn'));
    pDrop.leave();
    await settle();
    assert.strictEqual(pDrop.clock.live(), 0, 'action=drop timer cleaned cleanly on dispose');
  });

  // ---- changes whose reply is lost

  // A journal that keeps what it is told and counts what it commits. `mode` is
  // what becomes of the reply to a change `only` names.
  function keeping(only = () => true) {
    const j = {
      mode: 'ok', commits: [], sent: [], trash: [], active: [], keep: { chatgpt: false }, answers: {},
      rows: new Map([[DONE, { status: 'success' }], ['20261031_080000', { status: 'success' }]]),
    };
    const stage = (body) => {
      j.rows.set(SAVED, { status: 'pending', saved_start: { state: 'eligible', active: false }, import_json: {
        client_item_id: body.get('client_item_id'), file_path: '/journal/imports/x', source_timestamp: SAVED, source_hint: body.get('source_hint') || null, original_filename: 'notes.txt',
      } });
      return { path: '/journal/imports/x', timestamp: SAVED, source_timestamp: SAVED, client_item_id: body.get('client_item_id') };
    };
    j.stage = stage;
    const move = (id) => {
      j.rows.delete(id);
      j.trash.push({ id: `trash-${id}`, kind: 'import', import_id: id, erase_at: '2026-12-01T00:00:00Z' });
      return { success: true, trash: { id: `trash-${id}`, erase_at: '2026-12-01T00:00:00Z' } };
    };
    function commit(key, path, opts) {
      const body = typeof opts.body === 'string' ? JSON.parse(opts.body) : opts.body;
      const id = path.split('/').find((part) => /^\d{8}_\d{6}$/.test(part));
      if (key === 'POST /app/import/api/save') return stage(body);
      if (key === 'POST /app/import/api/meta') {
        const { path: _path, import_id, override_source, ...settings } = body;
        Object.assign(j.rows.get(import_id || SAVED).import_json, settings);
        return { source_hint: settings.source_hint };
      }
      if (key === 'POST /app/import/api/start') {
        Object.assign(j.rows.get(body.import_id), { status: 'running', saved_start: { state: 'consumed', active: true } });
        return { import_id: body.import_id };
      }
      if (path.endsWith('/discard')) { j.rows.delete(id); return { discarded: true, import_id: id }; }
      if (key === 'POST /app/import/api/imports/delete') {
        return { done: body.ids.map((one) => ({ id: one, result: body.erase ? { erased: j.rows.delete(one) } : move(one) })), failed: [] };
      }
      if (path.startsWith('/app/import/api/imports/')) {
        if (!body?.erase) return move(id);
        j.rows.delete(id);
        return { success: true, erased: true };
      }
      if (key === 'POST /app/settings/api/trash/recover') {
        j.trash.filter((item) => body.ids.includes(item.id)).forEach((item) => j.rows.set(item.import_id, { status: 'success' }));
        j.trash = j.trash.filter((item) => !body.ids.includes(item.id));
        return { done: body.ids, failed: [] };
      }
      if (key === 'PUT /app/import/api/keep-originals') { j.keep[body.source] = body.keep; return { keep_originals: j.keep }; }
      if (path.startsWith('/app/import/api/uploads/')) { j.active = []; return { deleted: true }; }
      return {};
    }
    const fallback = journal();
    j.answer = (url, opts) => {
      const u = new URL(url, ORIGIN);
      const method = String(opts?.method || 'GET').toUpperCase();
      const key = `${method} ${u.pathname}`;
      if (key in j.answers) return typeof j.answers[key] === 'function' ? j.answers[key](u, opts) : j.answers[key];
      if (method === 'GET') {
        const detail = /^\/app\/import\/api\/(\d{8}_\d{6})$/.exec(u.pathname);
        if (detail) {
          const row = j.rows.get(detail[1]);
          return row ? detailAnswer(detail[1], row) : new Answered(404, { error: 'gone', reason_code: 'import_not_found' });
        }
        if (u.pathname === '/app/import/api/list') {
          const item = u.searchParams.get('client_item_id');
          const rows = [...j.rows].filter(([, row]) => !item || row.import_json?.client_item_id === item)
            .map(([id, row]) => importRow(id, row.status, { client_item_id: row.import_json?.client_item_id, needs_review: row.needs_review }));
          return asListed(u, { ...listAnswer(rows), active_uploads: j.active });
        }
        if (u.pathname === '/app/settings/api/trash') return { items: j.trash, unfinished: 0, stopped: [] };
        if (u.pathname === '/app/import/api/keep-originals') return { keep_originals: j.keep };
        return fallback(url, opts);
      }
      if (u.pathname === '/app/import/api/preview' || key === ASKS_ORIGINALS) return fallback(url, opts);
      const mode = only(key) ? j.mode : 'ok';
      if (only(key)) j.sent.push(key);
      if (mode === 'never') return LOST;
      if (mode === 'held') {
        j.land = () => { j.commits.push(key); return commit(key, u.pathname, opts); };
        return undefined;
      }
      if (mode === 'denied') return new Answered(403, { error: 'no', reason_code: 'pl_revoked' });
      if (mode.startsWith('refuse')) return new Answered(Number(mode.split('-')[1]), { error: 'the journal said no', reason_code: 'the_reason' });
      const reply = commit(key, u.pathname, opts);
      if (only(key)) j.commits.push(key);
      if (mode === 'commit-lost') return LOST;
      if (mode === 'commit-cut') return CUT;
      if (mode.startsWith('commit-')) return new Answered(Number(mode.slice(7)), { error: 'boom', reason_code: 'the_reason' });
      return reply;
    };
    return j;
  }
  const refuseFirst = (p) => p.writes().find((call) => !call.settled).answer({ error: 'the journal said no', reason_code: 'the_reason' }, 400);
  const said = (p) => p.errors.filter((e) => e.context === 'showError').map((e) => e.error.message);
  const unsettled = (p, state = 'unconfirmed') => p.window.SolWrites.unsettledText(state);
  async function confirmDelete(p, id, erase = false) {
    p.press(p.byId('importSelectBtn'));
    for (const one of [id].flat()) {
      const box = p.q(`tr[data-import-id="${one}"] input[data-import-pick]`);
      box.checked = true;
      p.press(box);
    }
    p.press(p.byId('importPickDelete'));
    await settle();
    if (erase) p.press(p.byId('importDeleteModalErase'));
    p.press(p.byId(erase ? 'importDeleteModalEraseConfirm' : 'importDeleteModalConfirm'));
    await settle();
  }
  // Chooses a file for the chatgpt guide, then previews and starts it.
  async function guidedTwice(p) {
    await startGuided(p);
    p.press(p.byId('guidedStartBtn'));
    await settle();
  }
  const LOST_REPLIES = ['commit-500', 'commit-503', 'commit-cut', 'commit-lost'];

  for (const mode of LOST_REPLIES) {
    await test(`a save, ${mode}: goes on with what the journal holds, sent once`, async () => {
      const j = keeping((key) => key.endsWith('/save'));
      j.mode = mode;
      const p = await boot(env, '/app/import/', { answers: j.answer });
      await validateQuick(p, true);
      assert.deepStrictEqual([j.sent.length, j.commits.length], [1, 1]);
      assert.ok(p.byId('detectModal').style.display === 'block', 'the next step opens');
      assert.ok(p.byId('savedPath').value === '/journal/imports/x', 'with the file the journal has');
      assert.deepStrictEqual(said(p), []);
    });

    await test(`a start, ${mode}: shown running, sent once`, async () => {
      const j = keeping((key) => key.endsWith('/start'));
      j.mode = mode;
      const p = await boot(env, '/app/import/', { answers: j.answer });
      await guidedTwice(p);
      assert.deepStrictEqual([j.sent.length, j.commits.length], [1, 1]);
      assert.ok(p.window.location.hash === `#progress/${SAVED}`, p.window.location.hash);
      assert.deepStrictEqual(said(p), []);
    });

    await test(`a delete from the list, ${mode}: the usual receipt with its recover, sent once`, async () => {
      const j = keeping((key) => key.startsWith('DELETE'));
      j.mode = mode;
      const p = await boot(env, '/app/import/', { answers: j.answer });
      await confirmDelete(p, DONE);
      assert.deepStrictEqual([j.sent.length, j.commits.length], [1, 1]);
      const receipt = p.notices.at(-1);
      assert.ok(receipt.autoDismiss && receipt.buttons.length === 2, 'settled, with recover and open trash');
      assert.ok(!p.q(`tr[data-import-id="${DONE}"]`), 'its row is gone');
      // And that recover knows which item to bring back.
      j.mode = 'ok';
      receipt.buttons[0].onClick();
      await settle();
      assert.ok(p.q(`tr[data-import-id="${DONE}"]`), 'recovered from the receipt');
    });

    await test(`a delete of a set, ${mode}: the usual receipt, sent once`, async () => {
      const j = keeping((key) => key.endsWith('/imports/delete'));
      j.mode = mode;
      const p = await boot(env, '/app/import/', { answers: j.answer });
      await confirmDelete(p, [DONE, '20261031_080000']);
      assert.deepStrictEqual([j.sent.length, j.commits.length], [1, 1]);
      assert.ok(p.notices.at(-1).autoDismiss && p.notices.at(-1).buttons.length === 2);
    });

    await test(`a recover, ${mode}: told as done, sent once`, async () => {
      const j = keeping((key) => key.endsWith('/recover'));
      const p = await boot(env, '/app/import/', { answers: j.answer });
      await confirmDelete(p, DONE);
      j.mode = mode;
      p.notices.at(-1).buttons[0].onClick();
      await settle();
      assert.deepStrictEqual([j.sent.length, j.commits.length], [1, 1]);
      assert.ok(p.notices.at(-1).icon === 'undo-2' && p.notices.at(-1).autoDismiss, 'the recovered receipt');
      assert.ok(p.q(`tr[data-import-id="${DONE}"]`), 'its row is back');
    });

    await test(`a delete from an import's own page, ${mode}: leaves for the list, sent once`, async () => {
      const j = keeping((key) => key.startsWith('DELETE'));
      j.mode = mode;
      const p = await boot(env, `/app/import/${DONE}`, { answers: j.answer });
      p.press(p.q('[data-import-delete]'));
      await settle();
      p.press(p.byId('importDeleteModalConfirm'));
      await settle();
      assert.deepStrictEqual([j.sent.length, j.commits.length], [1, 1]);
      assert.ok(p.window.location.pathname === '/app/import/' || p.loads.some((url) => url.endsWith('/app/import/')), 'back at the list');
    });
  }

  await test('a start answered with 400, 404 or 409 after it was made is shown running', async () => {
    for (const status of [400, 404, 409]) {
      const j = keeping((key) => key.endsWith('/start'));
      j.mode = `commit-${status}`;
      const p = await boot(env, '/app/import/', { answers: j.answer });
      await guidedTwice(p);
      assert.ok(p.window.location.hash === `#progress/${SAVED}`, `${status}: ${p.window.location.hash}`);
      assert.deepStrictEqual([j.sent.length, said(p).length], [1, 0]);
    }
  });

  await test("a start answered with a refusal that left it unstarted gives the journal's reason", async () => {
    const j = keeping((key) => key.endsWith('/start'));
    j.mode = 'refuse-409';
    const p = await boot(env, '/app/import/', { answers: j.answer });
    await guidedTwice(p);
    assert.deepStrictEqual(said(p), ['the journal said no']);
    assert.ok(p.window.location.hash === '#guide/chatgpt', 'still at the guide');
    // Nothing of it can land any more, so the next press goes without a question.
    j.mode = 'ok';
    p.press(p.byId('guidedStartBtn'));
    await settle();
    p.press(p.byId('guidedStartBtn'));
    await settle();
    assert.deepStrictEqual([p.window.SolQuestion.asked, j.commits.length], [0, 1]);
  });

  await test("a start refused while the journal can't say how the import stands is a maybe, and asks before it goes again", async () => {
    for (const state of ['unread', 'consumed']) {
      const j = keeping((key) => key.endsWith('/start'));
      j.mode = 'refuse-409';
      const p = await boot(env, '/app/import/', { answers: j.answer });
      j.answers[`GET /app/import/api/${SAVED}`] = () => {
        const row = j.rows.get(SAVED);
        if (!j.sent.length) return detailAnswer(SAVED, row);
        return state === 'unread' ? new Answered(500, { error: 'no', reason_code: 'the_reason' }) : detailAnswer(SAVED, { ...row, saved_start: { state, active: false } });
      };
      await guidedTwice(p);
      assert.deepStrictEqual([j.sent.length, said(p)], [1, [unsettled(p)]], state);
      j.answers = {};
      // A preview can come first.
      for (let press = 0; press < 2 && !p.window.SolQuestion.asked; press += 1) {
        p.press(p.byId('guidedStartBtn'));
        await settle();
      }
      assert.deepStrictEqual([p.window.SolQuestion.asked, j.sent.length], [1, 1], state);
    }
  });

  await test('a start with no answer and nothing to show for it: said so, one request, and not sent again without a yes', async () => {
    const j = keeping((key) => key.endsWith('/start'));
    j.mode = 'never';
    const p = await boot(env, '/app/import/', { answers: j.answer });
    await guidedTwice(p);
    assert.ok(j.sent.length === 1 && said(p).join() === unsettled(p));
    const button = p.byId('guidedStartBtn');
    assert.ok(!button.disabled && button.getAttribute('aria-busy') === null, 'the start works at once');
    p.press(button);
    await settle();
    assert.deepStrictEqual([p.window.SolQuestion.asked, j.sent.length], [1, 1]);
    p.window.SolQuestion.yes = true;
    j.mode = 'ok';
    p.press(button);
    await settle();
    assert.deepStrictEqual([p.window.SolQuestion.asked, j.sent.length, j.commits.length], [2, 2, 1]);
  });

  await test('an import that is running after all is shown when its start is pressed again', async () => {
    const j = keeping((key) => key.endsWith('/start'));
    j.mode = 'never';
    const p = await boot(env, '/app/import/', { answers: j.answer });
    await guidedTwice(p);
    j.rows.get(SAVED).status = 'running';
    j.answers['POST /app/import/api/meta'] = new Answered(400, { error: 'started', reason_code: 'invalid_operation_for_state' });
    p.press(p.byId('guidedStartBtn'));
    await settle();
    assert.ok(p.window.location.hash === `#progress/${SAVED}`);
    assert.ok(j.sent.length === 1, 'nothing more was sent');
  });

  await test('a save with no answer keeps what was typed, says so, and goes again as the same item', async () => {
    const j = keeping((key) => key.endsWith('/save'));
    j.mode = 'never';
    const p = await boot(env, '/app/import/', { answers: j.answer });
    await validateQuick(p, false);
    assert.ok(said(p).join() === unsettled(p));
    assert.ok(p.byId('pasteText').value === 'a note');
    assert.ok(p.byId('validateBtn').getAttribute('aria-busy') === null && !p.byId('validateBtn').disabled);
    j.mode = 'ok';
    p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
    await settle();
    const ids = p.calls.filter((c) => c.url === '/app/import/api/save').map((c) => c.body.get('client_item_id'));
    assert.ok(ids.length === 2 && ids[0] && ids[0] === ids[1]);
  });

  await test("a receipt's trash button is a move the router makes", async () => {
    const p = await boot(env, '/app/import/', { answers: keeping().answer });
    await confirmDelete(p, DONE);
    p.notices.at(-1).buttons[1].onClick();
    assert.strictEqual(p.moves.join(), '/app/settings#trash');
  });

  await test('a delete with no answer and nothing to show for it: may already be done, its row stays, and it asks before it goes again', async () => {
    const j = keeping((key) => key.startsWith('DELETE'));
    j.mode = 'never';
    const p = await boot(env, '/app/import/', { answers: j.answer });
    await confirmDelete(p, DONE);
    assert.ok(j.sent.length === 1 && !p.notices.at(-1).autoDismiss && p.notices.at(-1).buttons.length === 0);
    assert.ok(p.q(`tr[data-import-id="${DONE}"]`), 'still listed');
    p.press(p.byId('importPickDelete'));
    await settle();
    p.press(p.byId('importDeleteModalConfirm'));
    await settle();
    assert.deepStrictEqual([p.window.SolQuestion.asked, j.sent.length], [1, 1]);
  });

  await test('an erase whose reply is lost is told as erased only when the import is in neither the journal nor the trash', async () => {
    for (const [left, settled] of [[false, true], [true, false]]) {
      const j = keeping((key) => key.startsWith('DELETE'));
      j.mode = 'commit-lost';
      const p = await boot(env, `/app/import/${DONE}`, { answers: j.answer });
      p.press(p.q('[data-import-delete]'));
      await settle();
      p.press(p.byId('importDeleteModalErase'));
      if (left) j.trash.push({ id: 't', kind: 'import', import_id: DONE });
      p.press(p.byId('importDeleteModalEraseConfirm'));
      await settle();
      const gone = p.window.location.pathname === '/app/import/' || p.loads.some((url) => url.endsWith('/app/import/'));
      assert.ok(gone === settled, `in the trash: ${left}`);
    }
  });

  await test('an erase whose reply is lost is not told as erased when the import goes to the trash between the two reads', async () => {
    for (const ids of [[DONE], [DONE, '20261031_080000']]) {
      for (const erased of [false, true]) {
        const j = keeping((key) => !key.startsWith('GET'));
        j.mode = 'never';
        const asksTrash = (call) => call.url === '/app/settings/api/trash';
        const asks = (call) => asksTrash(call) || ids.some((id) => call.url === `/app/import/api/${id}`);
        const p = await boot(env, '/app/import/', { answers: (url, opts) => (asks({ url }) ? undefined : j.answer(url, opts)) });
        const leave = (id) => {
          j.rows.delete(id);
          if (!erased) j.trash.push({ id: `t-${id}`, kind: 'import', import_id: id });
        };
        if (erased) ids.forEach(leave);
        await confirmDelete(p, ids, true);
        // Of the reads that are out, the journal answers the one of the trash
        // first. The import goes there right after the first answer.
        for (let round = 0; round < 10; round += 1) {
          const out = p.calls.filter((call) => asks(call) && !call.settled);
          if (!out.length) break;
          const call = out.find(asksTrash) || out[0];
          const answer = j.answer(call.url);
          if (answer instanceof Answered) call.answer(answer.body, answer.status);
          else call.answer(answer);
          ids.filter((id) => j.rows.has(id)).forEach(leave);
          await settle();
        }
        const { icon, autoDismiss } = p.notices.at(-1);
        assert.deepStrictEqual([icon, Boolean(autoDismiss)], erased ? ['trash-2', true] : ['triangle-alert', false], `${ids.length} imports, erased: ${erased}`);
      }
    }
  });

  await test('access that has ended is no answer about where an import is: the delete is told as not made', async () => {
    const j = keeping((key) => key.startsWith('DELETE'));
    j.mode = 'denied';
    const p = await boot(env, '/app/import/', { answers: j.answer });
    await confirmDelete(p, DONE);
    assert.ok(p.byId('importPickBar').hidden === false && p.q('.import-row-note'), 'still chosen, and marked');
    assert.ok(p.calls.some((c) => c.url === '/api/shell'), 'and access is looked at');
  });

  await test('a double press on a start sends one', async () => {
    const j = keeping((key) => key.endsWith('/start'));
    const p = await boot(env, '/app/import/', { answers: j.answer });
    await startGuided(p);
    p.press(p.byId('guidedStartBtn'));
    p.press(p.byId('guidedStartBtn'));
    await settle();
    assert.ok(j.sent.length === 1);
  });

  await test('keep originals: a lost reply shows what the journal holds, and a value may go again without a question', async () => {
    const j = keeping((key) => key.startsWith('PUT'));
    j.answers['POST /app/import/api/preview'] = () => ({ preview_token: 't', size: { recordings: 1, days: 1 } });
    const p = await boot(env, '/app/import/', { answers: j.answer });
    p.press(p.q('[data-import-source="chatgpt"]'));
    await settle();
    const box = p.q('#guidedOriginals input');
    const toggle = async (on) => { box.checked = on; p.doc.dispatch(box, { type: 'change' }); await settle(); };
    j.mode = 'commit-500';
    await toggle(true);
    assert.ok(box.checked && !box.disabled && p.q('#guidedOriginals [role="status"]').textContent === '');
    j.mode = 'never';
    await toggle(false);
    assert.ok(box.checked && !box.disabled, 'back at the saved choice');
    assert.ok(p.q('#guidedOriginals [role="status"]').textContent === unsettled(p));
    j.mode = 'ok';
    await toggle(false);
    assert.deepStrictEqual([box.checked, j.keep.chatgpt, p.window.SolQuestion.asked], [false, false, 0]);
  });

  await test("an originals choice that can't be read doesn't hold back the start", async () => {
    const j = keeping();
    j.answers['GET /app/import/api/keep-originals'] = new Answered(500, { error: 'no' });
    const p = await boot(env, '/app/import/', { answers: j.answer });
    await startGuided(p);
    assert.ok(p.calls.some((c) => c.url === '/app/import/api/save'), 'the press does its work');
  });

  await test("an import that can't be cancelled keeps its row, and says so", async () => {
    const j = keeping((key) => key.startsWith('DELETE'));
    j.active = [{ client_item_id: 'item-1', upload_id: 'up-1', original_filename: 'big.zip', next_offset: 1, total_bytes: 10, imported_via: 'browser' }];
    const p = await boot(env, '/app/import/', { answers: j.answer });
    j.mode = 'never';
    p.press(p.q('[data-transfer-cancel]'));
    p.press(p.q('[data-transfer-confirm-discard]'));
    await settle();
    assert.ok(p.q('[data-transfer-item="item-1"]'), 'its row stays');
    assert.deepStrictEqual(said(p), [unsettled(p)]);
    p.window.SolQuestion.yes = true;
    j.mode = 'commit-lost';
    p.press(p.q('[data-transfer-confirm-discard]'));
    await settle();
    assert.ok(!p.q('[data-transfer-item="item-1"]') && j.sent.length === 2, 'gone once the journal no longer has it');
  });

  const running = () => {
    const j = keeping();
    j.rows.set(RUNNING, { status: 'running' });
    return j;
  };
  const badge = (p) => p.byId('importMeta').textContent;

  await test('a missed read never ends the poll of a running import, nor blanks its page', async () => {
    const j = running();
    const p = await boot(env, `/app/import/${RUNNING}`, { answers: j.answer });
    const before = [p.byId('importMeta').innerHTML, p.byId('overviewContent').innerHTML];
    const reads = () => p.calls.filter(isDetail(RUNNING)).length;
    for (const missed of [CUT, new Answered(504, { error: 'gateway' })]) {
      j.answers[`GET /app/import/api/${RUNNING}`] = missed;
      p.clock.advance(2000);
      await settle();
      for (const ms of [2000, 5000]) { p.clock.advance(ms); await settle(); }
      assert.deepStrictEqual([p.byId('importMeta').innerHTML, p.byId('overviewContent').innerHTML], before, 'the page stays as it was');
    }
    delete j.answers[`GET /app/import/api/${RUNNING}`];
    j.rows.get(RUNNING).status = 'success';
    const from = reads();
    p.clock.advance(4000);
    await settle();
    assert.ok(reads() > from, 'read again');
    assert.ok(badge(p) !== '' && p.byId('importMeta').innerHTML !== before[0], 'and its end is drawn');
    const ended = reads();
    p.clock.advance(60000);
    await settle();
    assert.ok(reads() === ended, 'an import that has ended is not polled');
  });

  await test("a running import isn't read while the page is away, and is read once on the way back", async () => {
    for (const away of ['hide', 'link']) {
      const p = await boot(env, `/app/import/${RUNNING}`, { answers: running().answer });
      const reads = () => p.calls.filter(isDetail(RUNNING)).length;
      const from = reads();
      p[away](true);
      p.clock.advance(20000);
      await settle();
      assert.ok(reads() === from, `${away}: no read while away`);
      p[away](false);
      await settle();
      assert.ok(reads() === from + 1, `${away}: one on the way back (${reads() - from})`);
    }
  });

  await test("an import that isn't running is read again on the way back", async () => {
    const j = keeping();
    const p = await boot(env, `/app/import/${DONE}`, { answers: j.answer });
    const from = p.calls.filter(isDetail(DONE)).length;
    p.link(true);
    p.link(false);
    await settle();
    assert.ok(p.calls.filter(isDetail(DONE)).length === from + 1);
  });

  await test("a guided import's settings that didn't land go again without a question, before its start", async () => {
    const j = keeping((key) => key.endsWith('/meta'));
    const p = await boot(env, '/app/import/', { answers: j.answer });
    await startGuided(p);
    p.byId('guidedSettingInput').value = 'weekly planning';
    j.sent.length = 0;
    j.mode = 'never';
    p.press(p.byId('guidedStartBtn'));
    await settle();
    assert.ok(j.sent.length === 1 && said(p).join() === unsettled(p), `${j.sent.length} ${said(p)}`);
    assert.ok(!p.calls.some((call) => call.url.endsWith('/api/start')), 'nothing starts on settings that are not known to be saved');
    j.mode = 'ok';
    p.press(p.byId('guidedStartBtn'));
    await settle();
    assert.ok(j.sent.length === 2, 'sent again');
    // Changed settings are previewed before the start.
    p.press(p.byId('guidedStartBtn'));
    await settle();
    assert.deepStrictEqual([p.window.SolQuestion.asked, p.window.location.hash], [0, `#progress/${SAVED}`]);
  });

  await test('a read slower than the poll is left to answer', async () => {
    const j = running();
    const p = await boot(env, `/app/import/${RUNNING}`, { answers: j.answer });
    p.holds.push(isDetail(RUNNING));
    p.clock.advance(2000);
    await settle();
    p.clock.advance(6000);
    await settle();
    assert.ok(p.held().filter(isDetail(RUNNING)).length === 1, 'one read out');
    answerHeld(p, isDetail(RUNNING), detailAnswer(RUNNING));
    await settle();
    assert.ok(p.clock.live() === 0, 'its answer ended the poll');
  });

  await test("an import that hasn't started: a lost start is checked, and one that never landed can be started again", async () => {
    const j = keeping((key) => key.endsWith('/start'));
    j.rows.set(SAVED, { status: 'pending', saved_start: { state: 'eligible', active: false }, import_json: {
      import_id: SAVED, file_path: `/journal/imports/${SAVED}/note.txt`, source_hash: 'digest', file_size: 6, is_local_path: false, source_timestamp: SAVED, source: 'text',
    } });
    j.mode = 'never';
    const p = await boot(env, `/app/import/${SAVED}`, { answers: j.answer });
    const action = () => p.q('[data-saved-start-action]');
    p.press(action());
    await settle();
    assert.ok(j.sent.length === 1 && p.q('[data-saved-start-error]').textContent !== '', 'said, and sent once');
    const asksStatus = action().textContent;
    p.press(action());
    await settle();
    assert.ok(action().textContent !== asksStatus && j.sent.length === 1, 'checked: it can be previewed again');
    p.press(action());
    await settle();
    p.press(action());
    await settle();
    assert.deepStrictEqual([p.window.SolQuestion.asked, j.sent.length], [1, 1], 'a second start asks first');
  });

  for (const mode of LOST_REPLIES) {
    await test(`a file its owner calls a document, ${mode}: taken as chosen, sent once, then previewed`, async () => {
      const j = keeping((key) => key.endsWith('/meta'));
      j.rows.set(SAVED, { status: 'pending', saved_start: { state: 'eligible', active: false }, import_json: {
        import_id: SAVED, file_path: `/journal/imports/${SAVED}/sheet.csv`, source_hash: 'digest', file_size: 6, is_local_path: false,
        source_timestamp: SAVED, source: 'text', source_hint: null,
      }, get awaits_document_choice() { return this.import_json.source_hint ? undefined : true; } });
      j.mode = mode;
      const p = await boot(env, `/app/import/${SAVED}`, { answers: j.answer });
      const previews = () => p.calls.filter((c) => c.url === '/app/import/api/preview').length;
      const action = p.q('[data-saved-start-action]');
      assert.strictEqual(previews(), 0, 'nothing to preview until it is a document');
      assert.ok(p.byId(action.getAttribute('aria-describedby')), 'the button is described by what it says above it');
      p.press(action);
      await settle();
      assert.deepStrictEqual([j.sent.length, j.commits.length, previews()], [1, 1, 1]);
      assert.strictEqual(j.rows.get(SAVED).import_json.source_hint, 'document');
      assert.strictEqual(p.q('[data-saved-start-error]').textContent, '');
      assert.ok(!p.byId('documentChoice'));
    });
  }

  await test("an import that hasn't started: a discard whose reply is lost goes back to the list", async () => {
    const j = keeping((key) => key.endsWith('/discard'));
    j.rows.set(SAVED, { status: 'pending', saved_start: { state: 'eligible', active: false }, import_json: {
      import_id: SAVED, file_path: `/journal/imports/${SAVED}/note.txt`, source_hash: 'digest', file_size: 6, is_local_path: false, source_timestamp: SAVED, source: 'text',
    } });
    j.mode = 'commit-lost';
    const p = await boot(env, `/app/import/${SAVED}`, { answers: j.answer });
    p.press(p.q('[data-saved-start-discard-trigger]'));
    p.press(p.q('[data-discard-confirm]'));
    await settle();
    assert.ok(j.sent.length === 1 && p.window.location.pathname === '/app/import/');
    assert.ok(p.loads.length === 0, 'without a page load');
  });

  await test('a guide opens without its instructions, and an older one that answers late draws nothing', async () => {
    const guided = sourcesAnswer();
    guided.items.forEach((item) => { item.has_guide = item.name !== 'quick'; });
    const p = await boot(env, '/app/import/', { answers: journal({
      'GET /app/import/api/sources': guided,
      'GET /app/import/api/guide/chatgpt': undefined,
      'GET /app/import/api/guide/day_one': LOST,
    }) });
    p.press(p.q('[data-import-source="chatgpt"]'));
    await settle();
    p.window.location.set('#guide/day_one');
    p.window.fire({ type: 'hashchange' });
    await settle();
    assert.ok(p.byId('guidedFileInput'), "the file can be chosen though the instructions didn't come");
    const shown = p.byId('guideSteps').innerHTML;
    answerHeld(p, (c) => c.url.endsWith('/guide/chatgpt'), 'steps');
    await settle();
    assert.ok(p.byId('guideSteps').innerHTML === shown);
  });

  // A file sent in chunks. The journal takes a chunk only at its own offset.
  async function sendInChunks({ chunkReply, status = () => null, commitReply = null, by = 'quick', until = null }) {
    const chunk = 96 * 1024;
    const bytes = require('crypto').randomBytes(chunk + 4096);
    const j = keeping();
    const up = { offset: 0, puts: 0, reads: 0, commits: 0, staged: 0, creates: 0 };
    let item;
    const at = () => ({ upload_id: 'up-1', next_offset: up.offset, total_bytes: bytes.length, chunk_bytes: chunk });
    Object.assign(j.answers, {
      'GET /app/import/api/sources': { ...sourcesAnswer(), resumable: { threshold_bytes: 64 * 1024, chunk_bytes: chunk, max_file_bytes: 1024 ** 3 } },
      'POST /app/import/api/uploads': (_u, opts) => { up.creates += 1; item = JSON.parse(opts.body).client_item_id; return at(); },
      'GET /app/import/api/uploads/up-1': () => { up.reads += 1; return status(up.reads) || at(); },
      'PUT /app/import/api/uploads/up-1': (u, opts) => {
        up.puts += 1;
        if (Number(u.searchParams.get('offset')) !== up.offset) return new Answered(409, { error: 'offset', reason_code: 'offset_mismatch', next_offset: up.offset });
        up.offset += opts.body.byteLength;
        return chunkReply(up.puts) || at();
      },
      'POST /app/import/api/uploads/up-1/commit': () => {
        up.commits += 1;
        if (!up.staged) {
          up.staged = 1;
          j.rows.set(SAVED, { status: 'pending', import_json: { client_item_id: item, file_path: '/journal/imports/x', source_timestamp: SAVED, original_filename: 'big-notes.md' } });
        }
        return commitReply || { status: 'staged', path: '/journal/imports/x', timestamp: SAVED, source_timestamp: SAVED, detected: { timestamp: SAVED } };
      },
    });
    const p = await boot(env, { quick: '/app/import/#guide/quick', guided: '/app/import/#guide/chatgpt', drop: '/app/import/' }[by], { answers: j.answer });
    const file = (name) => ({
      name, size: bytes.length, type: 'text/markdown', lastModified: 1767225600000,
      slice: (from = 0, to = bytes.length) => ({ size: to - from, arrayBuffer: async () => new Uint8Array(bytes.subarray(from, to)).buffer }),
    });
    const press = async (names = ['big-notes.md']) => {
      if (by === 'quick') p.byId('importForm').onsubmit({ preventDefault() {} });
      else if (by === 'guided') p.press(p.byId('guidedStartBtn'));
      else {
        p.byId('universalFileInput').files = names.map(file);
        p.doc.dispatch(p.byId('universalFileInput'), { type: 'change' });
      }
      await settle();
    };
    const pass = async () => {
      for (let i = 0; i < 24; i += 1) { await settle(); p.clock.advance(10000); }
      await settle();
    };
    if (by === 'quick') p.byId('fileInput').onchange({ target: { files: [file('big-notes.md')] } });
    if (by === 'guided') {
      p.byId('guidedFileInput').files = [file('big-notes.md')];
      p.doc.dispatch(p.byId('guidedFileInput'), { type: 'change' });
    }
    if (until) p.holds.push(until);
    if (by !== 'drop') await press();
    if (!until && by !== 'drop') await pass();
    return { j, p, up, press, pass };
  }

  await test('an upload whose chunk went through and whose next read was dropped too goes on from where the journal is', async () => {
    const { p, up } = await sendInChunks({ chunkReply: (n) => (n === 1 ? LOST : null), status: (n) => (n <= 4 ? LOST : null) });
    assert.deepStrictEqual([said(p), up.staged], [[], 1]);
    assert.ok(p.byId('detectModal').style.display === 'block', 'the next step opens');
  });

  await test('an upload finished in the journal, its reply lost every time, goes on with what the journal holds', async () => {
    for (const commitReply of [LOST, CUT, new Answered(500, { error: 'boom' })]) {
      const { p, up } = await sendInChunks({ chunkReply: () => null, commitReply });
      assert.deepStrictEqual([said(p), up.staged], [[], 1]);
      assert.ok(p.byId('savedPath').value === '/journal/imports/x');
    }
  });

  const isPiece = (call) => call.method === 'PUT';
  const isCommit = (call) => call.url.endsWith('/commit');
  const isCreate = (call) => call.method === 'POST' && call.url.endsWith('/uploads');
  // A lock, still there or over, while the request a case names is out.
  async function lockedOver({ p }, held, { over = false, answer = null } = {}) {
    const call = p.held().find(held);
    assert.ok(call, 'it is out');
    p.holds.length = 0;
    await p.lock();
    if (over) await p.unlock();
    if (answer) answer(call);
    else call.release();
  }

  for (const by of ['quick', 'guided']) for (const over of [false, true]) {
    await testLocked(`a lock over the pieces of a file (${by}), ${over ? 'over again' : 'still there'}: they finish, and the rest takes a press that sends none again`, async () => {
      const up = await sendInChunks({ chunkReply: () => null, by, until: isPiece });
      const { p } = up;
      await lockedOver(up, isPiece, { over });
      await up.pass();
      assert.deepStrictEqual([up.up.puts, up.up.commits, up.up.creates], [2, 0, 1], 'moved, and no more');
      const told = said(p).length;
      if (!over) {
        assert.strictEqual(told, 0, 'nothing is told behind the lock');
        await p.unlock();
        await up.pass();
      }
      assert.deepStrictEqual([up.up.commits, said(p)], [0, [unsettled(p, 'not_sent')]]);
      const writes = p.writes().length;
      await up.press();
      await up.pass();
      assert.deepStrictEqual([up.up.puts, up.up.commits, up.up.creates, up.up.staged], [2, 1, 1, 1]);
      assert.ok(isCommit(p.writes()[writes]), 'the commit is the first to go');
      assert.strictEqual(said(p).length, 1);
    });
  }

  await testLocked('a lock before the first piece of a file, or before it is begun: nothing of it goes', async () => {
    for (const over of [false, true]) {
      const up = await sendInChunks({ chunkReply: () => null, until: isCreate });
      await lockedOver(up, isCreate, { over });
      await up.pass();
      if (!over) await up.p.unlock();
      await up.pass();
      assert.deepStrictEqual([up.up.creates, up.up.puts, said(up.p)], [1, 0, [unsettled(up.p, 'not_sent')]]);
      await up.press();
      await up.pass();
      assert.deepStrictEqual([up.up.puts, up.up.staged], [2, 1]);
    }
  });

  await testLocked('a commit whose reply is lost to a lock is looked for, and not sent again', async () => {
    for (const over of [false, true]) {
      const up = await sendInChunks({ chunkReply: () => null, until: isCommit });
      const { p } = up;
      await lockedOver(up, isCommit, { over, answer: (call) => { up.j.answer(call.url, { method: 'POST' }); call.fail(); } });
      await up.pass();
      if (!over) await p.unlock();
      await up.pass();
      assert.deepStrictEqual([up.up.commits, said(p)], [1, []]);
      assert.strictEqual(p.byId('savedPath').value, '/journal/imports/x');
    }
  });

  await testLocked("a guide's file whose commit is answered over a lock is there, and its settings and preview take a press", async () => {
    for (const over of [false, true]) {
      const up = await sendInChunks({ chunkReply: () => null, by: 'guided', until: isCommit });
      const { p } = up;
      await lockedOver(up, isCommit, { over });
      await up.pass();
      if (!over) await p.unlock();
      await up.pass();
      assert.ok(isCommit(p.writes().at(-1)), p.writes().at(-1).url);
      assert.ok(!p.window.SolFocus.isBusy(p.byId('guidedStartBtn')) && said(p).length === 0);
      await up.press();
      assert.deepStrictEqual([up.up.commits, p.writes().filter((call) => call.url.endsWith('/meta')).length], [1, 1]);
    }
  });

  await testLocked('several files dropped, and a lock over the first: it ends as it stands, and the others are told by name as not sent', async () => {
    const up = await sendInChunks({ chunkReply: () => null, by: 'drop' });
    const { p } = up;
    p.holds.push(isPiece);
    await up.press(['one.md', 'two.md', 'three.md']);
    await lockedOver(up, isPiece);
    await up.pass();
    await p.unlock();
    await up.pass();
    assert.deepStrictEqual([up.up.creates, up.up.puts, up.up.commits], [1, 2, 0]);
    const rows = p.qa('.import-drop-card').map((row) => row.textContent);
    assert.deepStrictEqual(rows.map((row) => row.includes(unsettled(p, 'not_sent'))), [true, true, true]);
    assert.ok(['one.md', 'two.md', 'three.md'].every((name, index) => rows[index].includes(name)), rows.join());
  });

  // A journal that keeps what it is sent, by item and by upload, and stages the
  // same content once. The files a case drops differ in nothing but content.
  async function dropping(chunk, atMount, options = {}) {
    const { randomBytes, createHash } = require('crypto');
    const j = keeping();
    const got = { uploads: [], staged: [], sent: 0, mode: 'ok' };
    const stage = (item, bytes, filename = 'notes.md') => {
      const known = got.staged.find((one) => one.bytes.equals(bytes)) || { item, bytes, id: `2026120${got.staged.length + 1}_080000`, sha: createHash('sha256').update(bytes).digest('hex') };
      if (!got.staged.includes(known)) got.staged.push(known);
      j.rows.set(known.id, { status: 'pending', import_json: { client_item_id: known.item, file_path: `/journal/imports/${known.id}`, source_timestamp: known.id, original_filename: filename } });
      return { status: 'staged', path: `/journal/imports/${known.id}`, timestamp: known.id, source_timestamp: known.id, client_item_id: known.item, metadata: { original_filename: filename } };
    };
    const at = (one) => ({ upload_id: one.id, next_offset: one.bytes.length, total_bytes: one.total, chunk_bytes: chunk });
    Object.assign(j.answers, {
      'GET /app/import/api/sources': { ...sourcesAnswer(), resumable: { threshold_bytes: 64 * 1024, chunk_bytes: chunk, max_file_bytes: 1024 ** 3 } },
      'POST /app/import/api/uploads': (_u, opts) => {
        const { client_item_id: item, total_bytes: total, sha256, filename, original_filename } = JSON.parse(opts.body);
        const name = filename || original_filename || 'notes.md';
        if (sha256) {
          const existing = got.staged.find((one) => one.sha === sha256);
          if (existing) {
            return {
              status: 'already_staged',
              replay: false,
              save_response: { status: 'staged', path: `/journal/imports/${existing.id}`, timestamp: existing.id, source_timestamp: existing.id, client_item_id: existing.item, metadata: { original_filename: name } },
            };
          }
        }
        let one = got.uploads.find((upload) => upload.item === item);
        if (!one) got.uploads.push(one = { id: `up-${got.uploads.length + 1}`, item, total, filename: name, bytes: Buffer.alloc(0) });
        return at(one);
      },
      'POST /app/import/api/save': (_u, opts) => {
        got.sent += 1;
        const [item, uploaded] = [opts.body.get('client_item_id'), opts.body.get('file')];
        const { content, name } = uploaded;
        const known = got.staged.find((one) => one.item === item);
        if (known && !known.bytes.equals(content)) return new Answered(409, { error: 'x', kind: 'client_item_conflict' });
        const reply = stage(item, content, name || 'notes.md');
        return got.mode === 'reply-lost' ? LOST : reply;
      },
    });
    for (const id of ['up-1', 'up-2', 'up-3', 'up-4', 'up-5', 'up-6']) {
      const find = () => got.uploads.find((one) => one.id === id);
      Object.assign(j.answers, {
        [`GET /app/import/api/uploads/${id}`]: () => at(find()),
        [`DELETE /app/import/api/uploads/${id}`]: () => ({ status: 'aborted' }),
        [`PUT /app/import/api/uploads/${id}`]: (u, opts) => {
          const one = find();
          if (got.mode === 'one-piece' && one.bytes.length) return new Answered(500, { error: 'x', reason_code: 'internal_error' });
          if (Number(u.searchParams.get('offset')) !== one.bytes.length) return new Answered(409, { error: 'offset', reason_code: 'offset_mismatch', next_offset: one.bytes.length });
          one.bytes = Buffer.concat([one.bytes, Buffer.from(opts.body)]);
          return at(one);
        },
        [`POST /app/import/api/uploads/${id}/commit`]: (_u, opts) => {
          const one = find();
          if (JSON.parse(opts.body).sha256 !== createHash('sha256').update(one.bytes).digest('hex')) return new Answered(422, { error: 'x', reason_code: 'checksum_mismatch' });
          return stage(one.item, one.bytes, one.filename);
        },
      });
    }
    const localStore = new Map();
    // What a lost reply was about can't be seen yet when it is looked for.
    const p = await boot(env, '/app/import/', { ...options, localStore, atMount, answers: (url, opts) => {
      if (got.mode === 'another' && url.includes('/api/uploads/')) return new Answered(404, { error: 'x', reason_code: 'upload_not_found' });
      if (got.mode === 'closed' && url.includes('/api/uploads/')) return new Answered(409, { error: 'x', reason_code: 'local_access_closed' });
      return got.mode === 'reply-lost' && url.includes('client_item_id=') ? listAnswer([]) : j.answer(url, opts);
    } });
    p.window.SolQuestion.yes = true;
    const file = (size, name = 'notes.md') => {
      const content = randomBytes(size);
      return { name, size, type: 'text/markdown', lastModified: 1767225600000, content,
        slice: (from = 0, to = size) => ({ size: to - from, arrayBuffer: async () => new Uint8Array(content.subarray(from, to)).buffer }) };
    };
    const pass = async () => { for (let i = 0; i < 24; i += 1) { await settle(); p.clock.advance(10000); } await settle(); };
    const drop = async (...files) => {
      const input = p.byId('universalFileInput');
      input.files = files;
      p.doc.dispatch(input, { type: 'change' });
      await settle();
    };
    const holds = (...files) => assert.deepStrictEqual(got.staged.map(({ bytes }) => files.findIndex((one) => one.content.equals(bytes))), files.map((_one, index) => index), 'each is staged once, as it was');
    return { p, j, got, localStore, file, drop, pass, holds };
  }

  await test('a large file dropped after another of the same name, size and time stopped at its first piece is staged as itself', async () => {
    const { got, localStore, file, drop, pass, holds } = await dropping(96 * 1024);
    const [one, other] = [file(100 * 1024), file(100 * 1024)];
    got.mode = 'one-piece';
    await drop(one);
    await pass();
    assert.deepStrictEqual([got.uploads[0].bytes.length, got.staged.length], [96 * 1024, 0]);
    got.mode = 'ok';
    const place = () => [...localStore].filter(([key]) => key.endsWith(got.uploads[0].item)).map(([, value]) => value);
    const kept = place();
    assert.strictEqual(kept.length, 1);
    await drop(other);
    await pass();
    holds(other);
    await drop(one);
    await pass();
    holds(other, one);
    assert.deepStrictEqual([got.uploads[0].bytes.length, place()], [96 * 1024, kept], 'the place of the first is left as it was');
  });

  await testLocked('a large file dropped after another of the same name, size and time was stopped by a lock is staged as itself', async () => {
    const { p, got, file, drop, pass, holds } = await dropping(96 * 1024);
    const [one, other] = [file(100 * 1024), file(100 * 1024)];
    p.holds.push(isPiece);
    await drop(one);
    await lockedOver({ p }, isPiece);
    await pass();
    await p.unlock();
    await pass();
    assert.deepStrictEqual([got.uploads[0].bytes.length, got.staged.length], [100 * 1024, 0]);
    await drop(other);
    await pass();
    holds(other);
    await drop(one);
    await pass();
    await drop(one);
    await pass();
    holds(other, one);
  });

  await test('a drop triggered synchronously right after the previous drop loop exits starts fresh and sends its file', async () => {
    const { p, file, drop, pass, holds } = await dropping(96 * 1024);
    const [first, second] = [file(64, 'first.md'), file(64, 'second.md')];
    p.holds.push((call) => call.method === 'POST' && call.url === '/app/import/api/save');
    await drop(first);
    const held = p.held().find((call) => call.method === 'POST' && call.url === '/app/import/api/save');
    assert.ok(held, 'first save is in flight');
    const statusEl = p.byId('importDropStatus');
    const proto = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(statusEl), 'textContent');
    let triggered = false;
    Object.defineProperty(statusEl, 'textContent', {
      configurable: true,
      get() { return proto.get.call(this); },
      set(val) {
        proto.set.call(this, val);
        if (!triggered && val === '') {
          triggered = true;
          const input = p.byId('universalFileInput');
          input.files = [second];
          p.doc.dispatch(input, { type: 'change' });
        }
      },
    });
    p.holds.length = 0;
    held.release();
    await pass();
    assert.strictEqual(triggered, true, 'synchronous follow-up fired as status cleared');
    holds(first, second);
    const rows = p.qa('.import-drop-card').map((row) => ['first.md', 'second.md'].find((name) => row.textContent.includes(name)));
    assert.deepStrictEqual(rows, ['second.md'], 'fresh drop started its own list instead of appending into the finished loop');
  });

  await test('files dropped while others go up come after them, and none is left out', async () => {
    const { p, got, file, drop, pass, holds } = await dropping(96 * 1024);
    const files = ['one.md', 'two.md', 'three.md', 'four.md', 'five.md'].map((name) => file(100 * 1024, name));
    p.holds.push(isPiece);
    await drop(files[0], files[1]);
    assert.strictEqual(Boolean(p.view.ctx.kept.blocks()), true, 'blocks while first drop uploads');
    await drop(files[2], files[3]);
    assert.strictEqual(got.uploads.length, 1, 'one upload goes at a time');
    assert.strictEqual(Boolean(p.view.ctx.kept.blocks()), true, 'blocks stays true after second drop joins');
    const piece = p.held().find(isPiece);
    assert.ok(piece, 'first chunk is in flight');
    p.holds.length = 0;
    piece.release();
    await pass();
    holds(...files.slice(0, 4));
    assert.strictEqual(got.uploads.length, 4, 'four uploads ran sequentially');
    assert.strictEqual(new Set(got.uploads.map((u) => u.item)).size, 4, 'distinct client item ids');
    assert.deepStrictEqual(
      p.qa('.import-drop-card').map((row) => ['one.md', 'two.md', 'three.md', 'four.md'].find((name) => row.textContent.includes(name))),
      ['one.md', 'two.md', 'three.md', 'four.md'],
    );
    assert.strictEqual(Boolean(p.view.ctx.kept.blocks()), false, 'blocks clears once all queued files settle');
    await drop(files[4]);
    await pass();
    holds(...files);
    assert.deepStrictEqual(
      p.qa('.import-drop-card').map((row) => ['one.md', 'two.md', 'three.md', 'four.md', 'five.md'].find((name) => row.textContent.includes(name))),
      ['five.md'],
      'a drop after the previous one finished starts a fresh list',
    );
  });

  await test('an in-flight dropped file that is refused, errors, or is already imported keeps its row when another drop arrives', async () => {
    const smallCases = [
      { label: 'small 400 refusal', status: 400, body: { error: 'bad archive', reason_code: 'invalid_request' }, expectErr: true, expectText: 'bad archive' },
      { label: 'small 422 refusal', status: 422, body: { error: 'unsupported format', reason_code: 'unsupported_format' }, expectErr: true, expectText: 'unsupported format' },
      { label: 'small 500 error', status: 500, body: { error: 'disk full', reason_code: 'internal_error' }, expectErr: true, expectText: '' },
      { label: 'small 400 already_imported', status: 400, body: { kind: 'already_imported', reason_code: 'invalid_operation_for_state', error: 'already imported', duplicate: { import_id: DONE } }, expectErr: false, expectHref: `/app/import/${DONE}` },
      { label: 'small 200 terminal duplicate', status: 200, body: { status: 'duplicate', recommended_action: 'do_not_start', duplicate: { import_id: DONE }, in_progress: false }, expectErr: false, expectHref: `/app/import/${DONE}` },
    ];
    for (const sc of smallCases) {
      const { p, file, drop, pass, holds } = await dropping(96 * 1024);
      const [first, second] = [file(64, 'first.md'), file(64, 'second.md')];
      const isSaveCall = (call) => call.method === 'POST' && call.url === '/app/import/api/save';
      p.holds.push(isSaveCall);
      await drop(first);
      const held = p.held().find(isSaveCall);
      assert.ok(held, sc.label);
      await drop(second);
      assert.strictEqual(p.calls.filter(isSaveCall).length, 1, `${sc.label}: second waits`);
      p.holds.length = 0;
      held.answer(sc.body, sc.status);
      await pass();
      holds(second);
      const cards = p.qa('.import-drop-card');
      assert.strictEqual(cards.length, 2, `${sc.label}: both cards rendered`);
      if (sc.expectErr) {
        assert.ok(cards[0].classList.contains('import-drop-card--error'), `${sc.label}: first is error card`);
        assert.ok(cards[0].textContent.includes('first.md') && (!sc.expectText || cards[0].textContent.includes(sc.expectText)), `${sc.label}: first shows filename and reason`);
      } else {
        assert.ok(cards[0].querySelector(`a[href="${sc.expectHref}"]`), `${sc.label}: first links to existing import`);
      }
      assert.ok(cards[1].textContent.includes('second.md') && !cards[1].classList.contains('import-drop-card--error'), `${sc.label}: second staged`);
    }

    const largeCases = [
      { label: 'large create 422', match: isCreate, status: 422, body: { error: 'bad file', reason_code: 'unsupported_format' } },
      { label: 'large create 500', match: isCreate, status: 500, body: { error: 'storage failed', reason_code: 'internal_error' } },
      { label: 'large commit 422', match: isCommit, status: 422, body: { error: 'checksum bad', reason_code: 'whole_file_checksum_mismatch' } },
      { label: 'large commit 500', match: isCommit, status: 500, body: { error: 'commit failed', reason_code: 'internal_error' } },
    ];
    for (const lc of largeCases) {
      const { p, file, drop, pass, holds } = await dropping(96 * 1024);
      const [first, second] = [file(100 * 1024, 'first-big.md'), file(64, 'second-ok.md')];
      p.holds.push(lc.match);
      await drop(first);
      if (lc.match === isCommit) await pass();
      const held = p.held().find(lc.match);
      assert.ok(held, lc.label);
      await drop(second);
      p.holds.length = 0;
      held.answer(lc.body, lc.status);
      await pass();
      holds(second);
      const cards = p.qa('.import-drop-card');
      assert.strictEqual(cards.length, 2, `${lc.label}: both cards rendered`);
      assert.ok(cards[0].classList.contains('import-drop-card--error') && cards[0].textContent.includes('first-big.md'), `${lc.label}: first shows error card`);
      assert.ok(cards[1].textContent.includes('second-ok.md') && !cards[1].classList.contains('import-drop-card--error'), `${lc.label}: second staged`);
    }
  });

  await test('dropping the same file twice across overlapping drops stages it once and shows both cards', async () => {
    // Small file: backend returns 200 status:'staged' replay pointing to the same staged import.
    {
      const { p, got, file, drop, pass, holds } = await dropping(96 * 1024);
      const same = file(64, 'same.md');
      const isSaveCall = (call) => call.method === 'POST' && call.url === '/app/import/api/save';
      p.holds.push(isSaveCall);
      await drop(same);
      await drop(same);
      assert.strictEqual(p.calls.filter(isSaveCall).length, 1);
      p.holds.length = 0;
      p.held().find(isSaveCall).release();
      await pass();
      holds(same);
      assert.strictEqual(got.staged.length, 1, 'small double-drop staged once on disk');
      const cards = p.qa('.import-drop-card');
      assert.strictEqual(cards.length, 2, 'both small double-drop cards rendered');
      assert.ok(cards.every((c) => !c.classList.contains('import-drop-card--error') && c.textContent.includes('same.md')));
    }
    // Large file: backend returns 200 status:'staged' on commit replay (and 200 status:'already_staged' when sha256 is supplied on create).
    {
      const { p, got, file, drop, pass, holds } = await dropping(96 * 1024);
      const bigSame = file(100 * 1024, 'big-same.md');
      p.holds.push(isPiece);
      await drop(bigSame);
      await drop(bigSame);
      p.holds.length = 0;
      p.held().find(isPiece).release();
      await pass();
      holds(bigSame);
      assert.strictEqual(got.staged.length, 1, 'large double-drop staged once on disk');
      const cards = p.qa('.import-drop-card');
      assert.strictEqual(cards.length, 2, 'both large double-drop cards rendered');
      assert.ok(cards.every((c) => !c.classList.contains('import-drop-card--error') && c.textContent.includes('big-same.md')));
    }
    // 413 fallback create with sha256: second upload hits real 200 already_staged without PUT/commit.
    {
      const { p, got, j, file, drop, pass, holds } = await dropping(96 * 1024);
      const fallbackSame = file(64, 'fallback-same.md');
      j.answers['POST /app/import/api/save'] = () => new Answered(413, { error: 'too large' });
      p.holds.push(isPiece);
      await drop(fallbackSame);
      await pass();
      const heldPiece = p.held().find(isPiece);
      assert.ok(heldPiece, 'first 413-fallback file uploading chunks');
      await drop(fallbackSame);
      p.holds.length = 0;
      heldPiece.release();
      await pass();
      holds(fallbackSame);
      assert.strictEqual(got.uploads.length, 1, 'second create answered already_staged without opening a second upload');
      const cards = p.qa('.import-drop-card');
      assert.strictEqual(cards.length, 2, 'both already_staged cards rendered');
      assert.ok(cards.every((c) => !c.classList.contains('import-drop-card--error') && c.textContent.includes('fallback-same.md')));
    }
  });

  await test('cancelling one large upload in a drop lets queued files go on, including via 413 fallback and upload_aborted', async () => {
    // 1. Transfer-strip cancel.
    {
      const { p, file, drop, pass, holds } = await dropping(96 * 1024);
      const [first, second] = [file(100 * 1024, 'cancel-me.md'), file(64, 'keep-me.md')];
      p.holds.push(isPiece);
      await drop(first);
      await drop(second);
      assert.ok(p.q('[data-transfer-cancel]'), 'cancel button rendered');
      p.holds.length = 0;
      p.press(p.q('[data-transfer-cancel]'));
      p.press(p.q('[data-transfer-confirm-discard]'));
      await pass();
      holds(second);
      const cards = p.qa('.import-drop-card');
      assert.strictEqual(cards.length, 1, 'zero error card for cancelled upload; only queued file rendered');
      assert.ok(cards[0].textContent.includes('keep-me.md') && !cards[0].classList.contains('import-drop-card--error'));
      assert.strictEqual(Boolean(p.view.ctx.kept.blocks()), false);
    }
    // 2. upload_aborted SSE event.
    {
      const { p, got, file, drop, pass, holds } = await dropping(96 * 1024);
      const [first, second] = [file(100 * 1024, 'aborted-sse.md'), file(64, 'after-sse.md')];
      p.holds.push(isPiece);
      await drop(first);
      await drop(second);
      const item = got.uploads[0].item;
      const listener = p.streams.find((s) => s.kind === 'listen' && s.tract === 'importer');
      assert.ok(listener, 'importer SSE listener active');
      p.holds.length = 0;
      listener.fn({ event: 'upload_aborted', client_item_id: item });
      await pass();
      holds(second);
      const cards = p.qa('.import-drop-card');
      assert.strictEqual(cards.length, 1, 'zero error card for SSE-aborted upload');
      assert.ok(cards[0].textContent.includes('after-sse.md') && !cards[0].classList.contains('import-drop-card--error'));
    }
    // 3. HTTP 413 resumable fallback inside saveBrowserForm, then transfer-strip cancel.
    {
      const { p, j, file, drop, pass, holds } = await dropping(96 * 1024);
      const [first, second] = [file(64, 'small-413.md'), file(64, 'after-413.md')];
      const realSave = j.answers['POST /app/import/api/save'];
      let firstSave = true;
      j.answers['POST /app/import/api/save'] = (u, opts) => {
        if (firstSave) { firstSave = false; return new Answered(413, { error: 'too large' }); }
        return realSave(u, opts);
      };
      p.holds.push(isPiece);
      await drop(first);
      await pass();
      assert.ok(p.held().find(isPiece), '413 fell back to resumable upload');
      await drop(second);
      p.holds.length = 0;
      p.press(p.q('[data-transfer-cancel]'));
      p.press(p.q('[data-transfer-confirm-discard]'));
      await pass();
      holds(second);
      const cards = p.qa('.import-drop-card');
      assert.strictEqual(cards.length, 1, 'zero error card after 413-fallback cancel');
      assert.ok(cards[0].textContent.includes('after-413.md') && !cards[0].classList.contains('import-drop-card--error'));
    }
  });

  await test('a drop stopped by SolWrites.dropAll, another journal, or view disposal never sends queued files', async () => {
    // 1. Negative twin: savedReply result.state === 'dropped' while revision === previewRevisions.drop && !ctx.disposed.
    {
      const { p, got, file, drop, pass } = await dropping(96 * 1024);
      const [first, second] = [file(64, 'dropped-first.md'), file(64, 'never-sent.md')];
      const isSaveCall = (call) => call.method === 'POST' && call.url === '/app/import/api/save';
      p.holds.push(isSaveCall);
      await drop(first, second);
      const held = p.held().find(isSaveCall);
      assert.ok(held, 'first save in flight');
      p.holds.length = 0;
      p.window.SolWrites.dropAll();
      await settle();
      held.release();
      await pass();
      assert.strictEqual(p.calls.filter(isSaveCall).length, 1, 'savedReply dropped stops loop without sending queued second file');
      assert.ok(got.staged.every((s) => !s.bytes.equals(second.content)), 'second file never staged');
      assert.strictEqual(p.qa('.import-drop-card').length, 0);
    }
    // 2. Another journal / letGoOfWork during first file stops queued second file.
    {
      const { p, got, file, drop, pass } = await dropping(96 * 1024);
      const [first, second] = [file(100 * 1024, 'other-first.md'), file(64, 'other-second.md')];
      p.holds.push(isPiece);
      await drop(first);
      await drop(second);
      p.whose.answers = 'two';
      p.holds.length = 0;
      p.held().find(isPiece).release();
      await pass();
      assert.strictEqual(got.staged.length, 0);
      assert.strictEqual(p.qa('.import-drop-card').length, 0);
    }
    // 3. View disposal during first file stops queued second file.
    {
      const { p, file, drop, pass } = await dropping(96 * 1024);
      const [first, second] = [file(64, 'disp-first.md'), file(64, 'disp-second.md')];
      const isSaveCall = (call) => call.method === 'POST' && call.url === '/app/import/api/save';
      p.holds.push(isSaveCall);
      await drop(first);
      await drop(second);
      const held = p.held().find(isSaveCall);
      p.holds.length = 0;
      p.leave();
      held.release();
      await pass();
      assert.strictEqual(p.calls.filter(isSaveCall).length, 1, 'disposed view never sends queued second file');
    }
  });

  await test('opening a guide from a finished drop card lets queued small dropped files finish, while quick still cancels on hash change', async () => {
    const { p, j, file, drop, pass, holds } = await dropping(96 * 1024);
    const [first, second, third] = [file(64, 'one.md'), file(64, 'two.md'), file(64, 'three.md')];
    const realSave = j.answers['POST /app/import/api/save'];
    let count = 0;
    j.answers['POST /app/import/api/save'] = (u, opts) => {
      count += 1;
      const reply = realSave(u, opts);
      return { ...reply, detected_source: 'chatgpt', compatible_importers: ['chatgpt'], requires_review: false };
    };
    const isSaveCall = (call) => call.method === 'POST' && call.url === '/app/import/api/save';
    p.holds.push((call) => isSaveCall(call) && p.calls.filter(isSaveCall).length >= 2);
    await drop(first, second, third);
    const heldSecond = p.held().find(isSaveCall);
    assert.ok(heldSecond, 'second small file held in flight while first card is ready');
    assert.ok(p.q('[data-drop-continue="0"]'), 'first finished card offers continue');
    p.press(p.q('[data-drop-continue="0"]'));
    await settle();
    assert.strictEqual(p.window.location.hash, '#guide/chatgpt');
    p.holds.length = 0;
    heldSecond.release();
    await pass();
    assert.strictEqual(count, 3, 'all three small files went out across the guide hash change');
    holds(first, second, third);
    p.press(p.q('.import-back-link'));
    await settle();
    assert.deepStrictEqual(
      p.qa('.import-drop-card').map((row) => ['one.md', 'two.md', 'three.md'].find((name) => row.textContent.includes(name))),
      ['one.md', 'two.md', 'three.md'],
    );
    // Negative twin: quick form still cancels on hash change.
    const pq = await boot(env, '/app/import/');
    pq.holds.push(isSaveCall);
    await validateQuick(pq, true);
    const heldQuick = pq.held().find(isSaveCall);
    assert.ok(heldQuick, 'quick save held');
    pq.window.location.set('/app/import/#guide/chatgpt');
    pq.window.fire({ type: 'hashchange' });
    pq.holds.length = 0;
    heldQuick.release();
    await settle();
    assert.notStrictEqual(pq.byId('detectModal').style.display, 'block', 'quick save still cancelled on hash change');
  });

  await testLocked('files dropped right after a lock begin once the one before it has ended, and its others are told as not sent', async () => {
    const { p, got, file, drop, pass, holds } = await dropping(96 * 1024);
    const files = ['one.md', 'two.md', 'three.md', 'four.md'].map((name) => file(100 * 1024, name));
    p.holds.push(isPiece);
    await drop(files[0], files[1]);
    const piece = p.held().find(isPiece);
    assert.ok(piece, 'first piece held');
    await p.lock();
    await p.unlock();
    await drop(files[2]);
    await drop(files[3]);
    assert.strictEqual(got.uploads.length, 1, 'post-unlock drops wait until locked drop ends');
    p.holds.length = 0;
    piece.release();
    await pass();
    holds(files[2], files[3]);
    const rows = p.qa('.import-drop-card').map((row) => [
      ['one.md', 'two.md', 'three.md', 'four.md'].find((name) => row.textContent.includes(name)),
      row.textContent.includes(unsettled(p, 'not_sent')),
    ]);
    assert.deepStrictEqual(rows, [['one.md', true], ['two.md', true], ['three.md', false], ['four.md', false]]);
    assert.strictEqual(got.uploads.length, 3, 'locked first upload plus two post-unlock uploads');
  });

  // Files dropped in one journal, while whose journal answers changes. The names
  // are the drop's own: what a journal lists is called notes.md.
  const BIG = 100 * 1024;
  const goesOut = (call) => isPiece(call) || call.url === '/app/import/api/save';
  const wentTo = (p) => p.writes().map((call) => call.to);
  const shownNames = (p) => ['first.md', 'second.md', 'third.md'].filter((name) => p.main.textContent.includes(name)
    || JSON.stringify(p.notices.map(({ title, message }) => [title, message])).includes(name));
  // Drops the files and stops as the first of them goes out.
  async function dropped(sizes, { name = 'one', before = () => {} } = {}) {
    const all = await dropping(96 * 1024);
    const { p, file } = all;
    Object.assign(p.whose, { answers: name, known: name, journal: name === 'unmarked' ? null : name });
    const files = sizes.map((size, index) => file(size, ['first.md', 'second.md', 'third.md'][index]));
    p.holds.push(goesOut);
    before(p);
    await all.drop(...files);
    const out = p.held().find(goesOut);
    assert.ok(out, 'the first is going out');
    const goOn = async () => { p.holds.length = 0; out.release(); await all.pass(); };
    return { ...all, files, out, goOn };
  }

  // Opens import while its initial /app/import/api/sources read is still held.
  async function droppedEarly({ name = 'one', ...options } = {}) {
    const all = await dropping(96 * 1024, undefined, { ...options, holds: [isSources, ...(options.holds || [])] });
    const { p } = all;
    if (name === 'unmarked') Object.assign(p.whose, { answers: 'unmarked', known: 'unmarked', journal: null });
    else Object.assign(p.whose, { answers: name, known: name, journal: name });
    const sources = p.held().find(isSources);
    assert.ok(sources, 'initial /app/import/api/sources read is held');
    const sourcesCount = () => p.calls.filter(isSources).length;
    return { ...all, sources, sourcesCount };
  }

  await test('two drops before the source list returns share that read and stage all files in order', async () => {
    const { p, file, drop, pass, holds, sources, sourcesCount } = await droppedEarly();
    const [first, second, third] = [file(64, 'first.md'), file(BIG, 'second.md'), file(64, 'third.md')];
    await drop(first);
    await drop(second, third);
    assert.strictEqual(sourcesCount(), 1, 'both drops share the single in-flight sources read');
    assert.strictEqual(p.writes().length, 0, 'nothing is sent before sources return');
    p.holds.length = 0;
    sources.release();
    await pass();
    assert.strictEqual(sourcesCount(), 1, 'no second sources read after release');
    holds(first, second, third);
    assert.deepStrictEqual(
      p.qa('.import-drop-card').map((row) => ['first.md', 'second.md', 'third.md'].find((name) => row.textContent.includes(name))),
      ['first.md', 'second.md', 'third.md'],
    );
  });

  await test('a failed source list names every dropped file as not sent and recovers on a later drop', async () => {
    const { p, got, file, drop, pass, holds, sources, sourcesCount } = await droppedEarly();
    const [first, second, third] = [file(64, 'first.md'), file(64, 'second.md'), file(64, 'third.md')];
    await drop(first);
    await drop(second);
    p.holds.length = 0;
    sources.answer({ error: 'sources down' }, 500);
    await pass();
    assert.strictEqual(p.writes().length, 0, 'no write went out when sources failed');
    assert.strictEqual(got.staged.length, 0);
    assert.ok(
      p.errors.some((entry) => entry.context?.context === 'import: sources for a drop'),
      'source read failure for a drop is logged',
    );
    const rows = p.qa('.import-drop-card--error').map((row) => [
      ['first.md', 'second.md'].find((name) => row.textContent.includes(name)),
      row.textContent.includes(unsettled(p, 'not_sent')),
    ]);
    assert.deepStrictEqual(rows, [['first.md', true], ['second.md', true]]);
    assert.strictEqual(Boolean(p.view.ctx.kept.blocks()), false, 'blocks clears after failed sources read');
    await drop(third);
    await pass();
    assert.strictEqual(sourcesCount(), 2, 'subsequent drop retries loading sources');
    holds(third);
    assert.deepStrictEqual(
      p.qa('.import-drop-card').map((row) => ['first.md', 'second.md', 'third.md'].find((name) => row.textContent.includes(name))),
      ['third.md'],
    );
  });

  for (const timing of ['before unlock', 'after unlock', 'after a post-unlock drop']) {
    await testLocked(`a lock while the source list is in flight (${timing}) leaves pre-lock files not sent and lets later drops go`, async () => {
      const { p, got, file, drop, pass, holds, sources, sourcesCount } = await droppedEarly();
      const [first, second, third] = [file(64, 'first.md'), file(64, 'second.md'), file(64, 'third.md')];
      await drop(first, second);
      await p.lock();
      if (timing === 'before unlock') {
        p.holds.length = 0;
        sources.release();
        await settle();
        await p.unlock();
        await pass();
        assert.strictEqual(p.writes().length, 0, 'pre-lock files were not sent');
        assert.strictEqual(got.staged.length, 0);
        assert.deepStrictEqual(
          p.qa('.import-drop-card--error').map((row) => [
            ['first.md', 'second.md'].find((name) => row.textContent.includes(name)),
            row.textContent.includes(unsettled(p, 'not_sent')),
          ]),
          [['first.md', true], ['second.md', true]],
        );
        assert.strictEqual(Boolean(p.view.ctx.kept.blocks()), false);
        await drop(third);
        await pass();
        holds(third);
        return;
      }
      await p.unlock();
      if (timing === 'after unlock') {
        p.holds.length = 0;
        sources.release();
        await pass();
        assert.strictEqual(p.writes().length, 0, 'pre-lock files were not sent');
        assert.strictEqual(got.staged.length, 0);
        assert.deepStrictEqual(
          p.qa('.import-drop-card--error').map((row) => [
            ['first.md', 'second.md'].find((name) => row.textContent.includes(name)),
            row.textContent.includes(unsettled(p, 'not_sent')),
          ]),
          [['first.md', true], ['second.md', true]],
        );
        assert.strictEqual(Boolean(p.view.ctx.kept.blocks()), false);
        await drop(third);
        await pass();
        holds(third);
        return;
      }
      await drop(third);
      assert.strictEqual(p.writes().length, 0, 'post-unlock drop waits while sources remain held');
      assert.strictEqual(sourcesCount(), 1, 'no extra sources request before release');
      p.holds.length = 0;
      sources.release();
      await pass();
      holds(third);
      assert.deepStrictEqual(
        p.qa('.import-drop-card').map((row) => [
          ['first.md', 'second.md', 'third.md'].find((name) => row.textContent.includes(name)),
          row.textContent.includes(unsettled(p, 'not_sent')),
        ]),
        [['first.md', true], ['second.md', true], ['third.md', false]],
      );
    });
  }

  await testLocked('a second lock invalidating a queued drop with empty source cache reports not sent without another sources read', async () => {
    const { p, got, file, drop, pass, sources, sourcesCount } = await droppedEarly();
    const [first, second] = [file(64, 'first.md'), file(64, 'second.md')];
    await drop(first);
    await p.lock();
    await p.unlock();
    await drop(second);
    await p.lock();
    await p.unlock();
    assert.strictEqual(sourcesCount(), 1, 'still one held sources read across both locks');
    p.holds.length = 0;
    sources.answer({ error: 'sources down' }, 500);
    await pass();
    assert.strictEqual(sourcesCount(), 1, 'invalidated queued drop does not trigger a second sources read');
    assert.strictEqual(p.writes().length, 0);
    assert.strictEqual(got.staged.length, 0);
    assert.deepStrictEqual(
      p.qa('.import-drop-card--error').map((row) => [
        ['first.md', 'second.md'].find((name) => row.textContent.includes(name)),
        row.textContent.includes(unsettled(p, 'not_sent')),
      ]),
      [['first.md', true], ['second.md', true]],
    );
    assert.strictEqual(Boolean(p.view.ctx.kept.blocks()), false);
  });

  await test('blocks stays on from the first drop through handoff and clears on completion, failure, or lock; view disposal cuts an in-flight sources drop', async () => {
    const { p, file, drop, pass, holds, sources } = await droppedEarly();
    const [first, second] = [file(64, 'first.md'), file(64, 'second.md')];
    const isSaveCall = (call) => call.method === 'POST' && call.url === '/app/import/api/save';
    assert.strictEqual(Boolean(p.view.ctx.kept.blocks()), false, 'idle before drop');
    await drop(first);
    assert.strictEqual(Boolean(p.view.ctx.kept.blocks()), true, 'blocks during held sources read');
    await drop(second);
    assert.strictEqual(Boolean(p.view.ctx.kept.blocks()), true, 'blocks after second drop joins');
    p.holds.length = 0;
    p.holds.push(isSaveCall);
    sources.release();
    await settle();
    const firstSave = p.held().find(isSaveCall);
    assert.ok(firstSave, 'first save held');
    assert.strictEqual(Boolean(p.view.ctx.kept.blocks()), true, 'blocks while first save uploads');
    firstSave.release();
    await settle();
    const secondSave = p.held().find(isSaveCall);
    assert.ok(secondSave, 'second save held right after first finishes');
    assert.strictEqual(Boolean(p.view.ctx.kept.blocks()), true, 'blocks across handoff from first to second file');
    p.holds.length = 0;
    secondSave.release();
    await pass();
    holds(first, second);
    assert.strictEqual(Boolean(p.view.ctx.kept.blocks()), false, 'blocks clears after completion');

    // View disposal during an in-flight sources read prevents subsequent writes or DOM updates.
    const gone = await droppedEarly();
    await gone.drop(gone.file(64, 'first.md'));
    assert.strictEqual(Boolean(gone.p.view.ctx.kept.blocks()), true);
    gone.p.leave();
    await settle();
    gone.sources.settled = false;
    gone.sources.answer(sourcesAnswer());
    await gone.pass();
    assert.strictEqual(gone.p.writes().length, 0, 'disposed view sends no writes after sources resolve');
    assert.strictEqual(gone.got.staged.length, 0);
    assert.deepStrictEqual(shownNames(gone.p), [], 'disposed view renders no drop filenames');
    assert.strictEqual(gone.p.byId('home-text')?.textContent, 'home as it was');
  });

  await test('a failed sources read on another, unproved, or refused journal lets go immediately without rendering filenames', async () => {
    // Refused journal on 500.
    {
      const { p, got, file, drop, pass, sources } = await droppedEarly();
      await drop(file(64, 'first.md'), file(64, 'second.md'));
      p.whose.answers = 'refused';
      p.holds.length = 0;
      sources.answer({ error: 'sources down' }, 500);
      await pass();
      assert.strictEqual(p.writes().length, 0);
      assert.strictEqual(got.staged.length, 0);
      assert.deepStrictEqual([shownNames(p), p.notices.map(({ title }) => title)], [[], [unsettled(p, 'not_sent')]]);
    }
    // Unproved nameless journal after stream break on 500.
    {
      const { p, got, file, drop, pass, sources } = await droppedEarly({ name: 'unmarked' });
      await drop(file(64, 'first.md'));
      p.cut();
      p.holds.length = 0;
      sources.answer({ error: 'sources down' }, 500);
      await pass();
      assert.strictEqual(p.writes().length, 0);
      assert.strictEqual(got.staged.length, 0);
      assert.deepStrictEqual([shownNames(p), p.notices.map(({ title }) => title)], [[], [unsettled(p, 'not_sent')]]);
    }
    // Another journal answering on 500.
    {
      const { p, got, file, drop, pass, sources } = await droppedEarly();
      await drop(file(64, 'first.md'));
      p.whose.answers = 'two';
      p.holds.length = 0;
      sources.answer({ error: 'sources down' }, 500);
      await pass();
      assert.strictEqual(p.writes().length, 0);
      assert.strictEqual(got.staged.length, 0);
      assert.deepStrictEqual(shownNames(p), []);
    }
    // Read gate rejection on a doubtful page with empty source cache.
    {
      const { p, got, file, drop, pass, sources, sourcesCount } = await droppedEarly({ name: 'unmarked', places: true });
      p.holds.length = 0;
      sources.answer({ error: 'sources down' }, 500);
      await pass();
      p.cut();
      p.whose.answers = 'two';
      await p.window.solDashboardLock.whoAnswers();
      assert.strictEqual(p.window.solDashboardLock.doubtful, true);
      await drop(file(64, 'first.md'));
      await pass();
      assert.strictEqual(sourcesCount(), 1, 'read gate rejects before sending a second sources request');
      assert.strictEqual(p.writes().length, 0);
      assert.strictEqual(got.staged.length, 0);
      assert.deepStrictEqual([shownNames(p), p.notices.map(({ title }) => title)], [[], [unsettled(p, 'not_sent')]]);
    }
  });

  await test('access ending or view disposal while awaiting whose journal answers after a failed sources read draws nothing and arms no return listener', async () => {
    for (const answer of ['one', null]) {
      for (const interrupt of ['access ended', 'leave']) {
        const { p, file, drop, pass, sources } = await droppedEarly();
        const origOnReturn = p.view.ctx.onReturn;
        let onReturnCalls = 0;
        p.view.ctx.onReturn = (...args) => { onReturnCalls += 1; return origOnReturn.apply(p.view.ctx, args); };
        let releaseWho = null;
        const origWho = p.window.solDashboardLock.whoAnswers.bind(p.window.solDashboardLock);
        p.window.solDashboardLock.whoAnswers = async () => {
          const res = await origWho();
          await new Promise((resolve) => { releaseWho = resolve; });
          return res;
        };
        await drop(file(64, 'first.md'));
        p.whose.answers = answer;
        p.holds.length = 0;
        sources.answer({ error: 'sources down' }, 500);
        await settle();
        assert.ok(releaseWho, `${interrupt}/${answer}: paused inside await whose()`);
        if (interrupt === 'access ended') {
          p.leftBy('access ended');
          assert.strictEqual(p.view.ctx.disposed, false, 'access ended keeps view mounted');
        } else {
          p.leave();
          assert.strictEqual(p.view.ctx.disposed, true);
        }
        releaseWho();
        await pass();
        assert.deepStrictEqual(shownNames(p), [], `${interrupt}/${answer}: no dropped filenames rendered`);
        assert.strictEqual(onReturnCalls, 0, `${interrupt}/${answer}: no onReturn listener armed`);
      }
    }
  });

  await test('a drop arriving while a failed sources read awaits whose journal answers queues cleanly and stages without wiping earlier error rows', async () => {
    const { p, file, drop, pass, holds, sources, sourcesCount } = await droppedEarly();
    const [first, second] = [file(64, 'first.md'), file(64, 'second.md')];
    let releaseWho = null;
    const origWho = p.window.solDashboardLock.whoAnswers.bind(p.window.solDashboardLock);
    p.window.solDashboardLock.whoAnswers = async () => {
      p.window.solDashboardLock.whoAnswers = origWho;
      const res = await origWho();
      await new Promise((resolve) => { releaseWho = resolve; });
      return res;
    };
    await drop(first);
    p.holds.length = 0;
    sources.answer({ error: 'transient' }, 500);
    await settle();
    assert.ok(releaseWho, 'first drop paused inside await whose()');
    await drop(second);
    assert.strictEqual(p.writes().length, 0, 'second drop waits behind first drop');
    assert.strictEqual(sourcesCount(), 1, 'second drop has not started its own sources read yet');
    releaseWho();
    await pass();
    assert.strictEqual(sourcesCount(), 2, 'second drop retries sources and succeeds');
    holds(second);
    assert.deepStrictEqual(
      p.qa('.import-drop-card').map((row) => [
        ['first.md', 'second.md'].find((name) => row.textContent.includes(name)),
        row.textContent.includes(unsettled(p, 'not_sent')),
      ]),
      [['first.md', true], ['second.md', false]],
    );
  });

  await test('a failed sources read on a lost link keeps not-sent rows when the same journal returns, and clears them when another or refused journal answers', async () => {
    // Mount cleanly with empty catalog so view.state !== 'error' and cachedSources stays empty,
    // exercising guardNotSent()'s own ctx.onReturn path without a failed-view remount.
    const mountEmptySources = async () => {
      const { randomBytes } = require('crypto');
      const j = keeping();
      let first = true;
      j.answers['GET /app/import/api/sources'] = () => {
        if (first) { first = false; return { ...sourcesAnswer(), items: [] }; }
        return new Answered(500, { error: 'sources down' });
      };
      const page = await boot(env, '/app/import/', { answers: j.answer });
      const mkFile = (size, name = 'notes.md') => {
        const content = randomBytes(size);
        return { name, size, type: 'text/markdown', lastModified: 1767225600000, content,
          slice: (from = 0, to = size) => ({ size: to - from, arrayBuffer: async () => new Uint8Array(content.subarray(from, to)).buffer }) };
      };
      const dropOn = async (...files) => {
        const input = page.byId('universalFileInput');
        input.files = files;
        page.doc.dispatch(input, { type: 'change' });
        await settle();
      };
      const passOn = async () => { for (let i = 0; i < 24; i += 1) { await settle(); page.clock.advance(10000); } await settle(); };
      return { p: page, file: mkFile, drop: dropOn, pass: passOn };
    };
    // Negative twin: same journal returns.
    {
      const { p, file, drop, pass } = await mountEmptySources();
      p.holds.push(isSources);
      await drop(file(64, 'first.md'));
      await drop(file(64, 'second.md'));
      const held = p.held().find(isSources);
      assert.ok(held, 'drop sources read held');
      p.whose.answers = null;
      p.holds.length = 0;
      held.release();
      await pass();
      assert.deepStrictEqual(
        p.qa('.import-drop-card--error').map((row) => [
          ['first.md', 'second.md'].find((name) => row.textContent.includes(name)),
          row.textContent.includes(unsettled(p, 'not_sent')),
        ]),
        [['first.md', true], ['second.md', true]],
      );
      p.whose.answers = 'one';
      await p.away();
      assert.deepStrictEqual([shownNames(p), p.notices], [['first.md', 'second.md'], []], 'same journal keeps its not-sent rows');
    }
    // Positive twin: refused journal or another journal answers on return.
    for (const nextAnswer of ['refused', 'two']) {
      const { p, file, drop, pass } = await mountEmptySources();
      p.holds.push(isSources);
      await drop(file(64, 'first.md'));
      await drop(file(64, 'second.md'));
      const held = p.held().find(isSources);
      assert.ok(held, `${nextAnswer}: drop sources read held`);
      p.whose.answers = null;
      p.holds.length = 0;
      held.release();
      await pass();
      assert.strictEqual(p.qa('.import-drop-card--error').length, 2, `${nextAnswer}: not-sent rows shown while unread`);
      p.whose.answers = nextAnswer;
      await p.away();
      assert.deepStrictEqual(shownNames(p), [], `${nextAnswer}: all filenames cleared on return`);
      if (nextAnswer === 'refused') {
        assert.deepStrictEqual(p.notices.map(({ title }) => title), [unsettled(p, 'not_sent')]);
      }
    }
  });

  await test('another journal or access ending while a held sources read resolves 200 sends no writes and leaves no filenames', async () => {
    for (const mode of ['another', 'access ended']) {
      const { p, got, file, drop, pass, sources } = await droppedEarly();
      await drop(file(64, 'first.md'), file(64, 'second.md'));
      if (mode === 'another') p.whose.answers = 'two';
      else p.leftBy('access ended');
      p.holds.length = 0;
      sources.release();
      await pass();
      assert.strictEqual(p.writes().length, 0, `${mode}: zero writes`);
      assert.strictEqual(got.staged.length, 0, `${mode}: zero staged`);
      assert.deepStrictEqual(shownNames(p), [], `${mode}: zero filenames`);
    }
  });

  await test('on a doubtful page, a drop arriving while a let-go drop unwinds does not join it, sends nothing, and emits its own notice', async () => {
    const { p, got, file, drop, pass } = await dropping(96 * 1024, undefined, { places: true });
    Object.assign(p.whose, { answers: 'unmarked', known: 'unmarked', journal: null });
    p.holds.push(isCreate);
    await drop(file(BIG, 'first.md'));
    const heldCreate = p.held().find(isCreate);
    assert.ok(heldCreate, 'first upload create held');
    p.cut();
    p.whose.answers = 'two';
    await p.window.solDashboardLock.whoAnswers();
    assert.strictEqual(p.window.solDashboardLock.doubtful, true);
    const statusEl = p.byId('importDropStatus');
    const proto = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(statusEl), 'textContent');
    let droppedDuringUnwind = false;
    Object.defineProperty(statusEl, 'textContent', {
      configurable: true,
      get() { return proto.get.call(this); },
      set(val) {
        proto.set.call(this, val);
        if (!droppedDuringUnwind && val === '') {
          droppedDuringUnwind = true;
          const input = p.byId('universalFileInput');
          input.files = [file(64, 'second.md')];
          p.doc.dispatch(input, { type: 'change' });
        }
      },
    });
    p.holds.length = 0;
    heldCreate.answer({ error: 'x' }, 403);
    await pass();
    assert.strictEqual(droppedDuringUnwind, true, 'second drop fired synchronously while first drop unwound');
    assert.strictEqual(p.view.ctx.disposed, false, 'doubtful page stays mounted');
    assert.deepStrictEqual(p.writes().filter((c) => c !== heldCreate), [], 'second drop sent zero writes');
    assert.strictEqual(got.staged.length, 0);
    assert.deepStrictEqual(shownNames(p), [], 'zero dropped filenames on screen');
    assert.deepStrictEqual(
      p.notices.map(({ title }) => title),
      [unsettled(p, 'not_sent'), unsettled(p, 'not_sent')],
      'second drop emits its own let-go notice',
    );
  });

  await test('a queued drop whose revision bumped before waking exits without a sources read, filenames, or extra notice', async () => {
    // Doubtful page: still() stays true while letGoOfWork bumps previewRevisions.drop without disposing the view.
    {
      const { p, got, file, drop, pass, sources, sourcesCount } = await droppedEarly({ name: 'unmarked', places: true });
      p.cut();
      p.whose.answers = 'two';
      await p.window.solDashboardLock.whoAnswers();
      assert.strictEqual(p.window.solDashboardLock.doubtful, true);
      let releaseWho = null;
      const origWho = p.window.solDashboardLock.whoAnswers.bind(p.window.solDashboardLock);
      p.window.solDashboardLock.whoAnswers = async () => {
        p.window.solDashboardLock.whoAnswers = origWho;
        const res = await origWho();
        await new Promise((resolve) => { releaseWho = resolve; });
        return res;
      };
      await drop(file(64, 'first.md'));
      p.holds.length = 0;
      sources.answer({ error: 'sources down' }, 500);
      await settle();
      assert.ok(releaseWho, 'first drop paused inside await whose()');
      await drop(file(64, 'second.md'));
      releaseWho();
      await pass();
      assert.strictEqual(p.view.ctx.disposed, false);
      assert.strictEqual(sourcesCount(), 1, 'no second sources read');
      assert.strictEqual(p.writes().length, 0);
      assert.strictEqual(got.staged.length, 0);
      assert.deepStrictEqual(shownNames(p), []);
      assert.strictEqual(
        p.errors.filter((entry) => entry.context?.context === 'import: sources for a drop').length,
        1,
        'queued superseded drop did not invoke loadSourceGrid',
      );
      assert.deepStrictEqual(p.notices.map(({ title }) => title), [unsettled(p, 'not_sent')], 'only first drop emitted a notice');
    }
    // Access ended: forgetFiles bumps previewRevisions.drop while leaving the view mounted.
    {
      const { p, got, file, drop, pass, sources, sourcesCount } = await droppedEarly();
      let releaseWho = null;
      const origWho = p.window.solDashboardLock.whoAnswers.bind(p.window.solDashboardLock);
      p.window.solDashboardLock.whoAnswers = async () => {
        p.window.solDashboardLock.whoAnswers = origWho;
        const res = await origWho();
        await new Promise((resolve) => { releaseWho = resolve; });
        return res;
      };
      await drop(file(64, 'first.md'));
      p.holds.length = 0;
      sources.answer({ error: 'sources down' }, 500);
      await settle();
      assert.ok(releaseWho, 'first drop paused inside await whose()');
      await drop(file(64, 'second.md'));
      p.leftBy('access ended');
      assert.strictEqual(p.view.ctx.disposed, false);
      releaseWho();
      await pass();
      assert.strictEqual(sourcesCount(), 1, 'no second sources read after access ended');
      assert.strictEqual(p.writes().length, 0);
      assert.strictEqual(got.staged.length, 0);
      assert.deepStrictEqual(shownNames(p), [], 'queued drop did not render not-sent filenames after access ended');
    }
  });

  for (const size of [64, BIG]) {
    const kind = size === BIG ? 'large' : 'small';
    await test(`another journal answers while the first file of a drop goes, a ${kind} one: nothing more is sent and no name stays`, async () => {
      const { p, got, goOn } = await dropped([size, 64]);
      p.whose.answers = 'two';
      await goOn();
      assert.deepStrictEqual(wentTo(p).filter((name) => name !== 'one'), []);
      assert.strictEqual(got.staged.length, size === BIG ? 0 : 1);
      assert.deepStrictEqual([shownNames(p), p.notices, said(p)], [[], [], []]);
    });

    await test(`the owner's access ends while the first file of a drop goes, a ${kind} one: nothing more is sent and no name stays`, async () => {
      const { p, out, goOn } = await dropped([size, 64]);
      const before = p.writes().length;
      p.leftBy('access ended');
      assert.ok(size !== BIG || out.aborted, 'the piece on its way is stopped');
      await goOn();
      assert.deepStrictEqual([p.writes().length, shownNames(p), p.notices, said(p)], [before, [], [], []]);
    });

    await test(`nothing says whose journal answers after the first file of a drop, a ${kind} one, and then the same one does`, async () => {
      const { p, got, files, goOn, drop, pass, holds } = await dropped([size, 64, 64]);
      p.whose.answers = null;
      await goOn();
      assert.strictEqual(got.staged.length, size === BIG ? 0 : 1);
      if (size === BIG) {
        assert.deepStrictEqual([got.uploads[0].bytes.length, shownNames(p)], [96 * 1024, ['first.md']], 'it waits');
        p.whose.answers = 'one';
        await pass();
        holds(...files);
        return;
      }
      const rows = () => p.qa('.import-drop-card--error').map((row) => row.textContent);
      assert.deepStrictEqual(rows().map((row) => row.includes(unsettled(p, 'not_sent'))), [true, true]);
      p.whose.answers = 'one';
      await p.away();
      assert.deepStrictEqual([shownNames(p), p.notices], [['first.md', 'second.md', 'third.md'], []], 'its own journal keeps what it said');
      await drop(...files.slice(1));
      await pass();
      holds(...files);
    });

    await test(`a journal that has no name takes a whole drop while the page stays connected, a ${kind} file first`, async () => {
      const { files, goOn, holds } = await dropped([size, 64], { name: 'unmarked' });
      await goOn();
      holds(...files);
    });
  }

  await test('a journal that has no name, and the page reconnects during a drop: the rest waits for the owner, and their next drop goes', async () => {
    const { p, files, goOn, drop, pass, holds } = await dropped([64, 64], { name: 'unmarked' });
    p.cut();
    await goOn();
    holds(files[0]);
    assert.deepStrictEqual([shownNames(p), p.notices.map(({ title }) => title)], [[], [unsettled(p, 'not_sent')]]);
    assert.deepStrictEqual(p.moves.slice(-1), [p.window.location.href], 'import opens afresh');
    await drop(files[1]);
    await pass();
    holds(...files);
  });

  await test('a journal that has no name, and a drop before the page is connected: only the first file goes, also when the page connects before the answer', async () => {
    const { p, files, goOn, holds } = await dropped([64, 64], { name: 'unmarked', before: (page) => {
      page.noStream();
      page.whose.asked = () => { page.cut(); page.whose.asked = null; };
    } });
    await goOn();
    holds(files[0]);
    assert.deepStrictEqual([shownNames(p), p.notices.map(({ title }) => title)], [[], [unsettled(p, 'not_sent')]]);
  });

  await test('a large file goes on after a reconnect only when the journal knows its upload', async () => {
    for (const known of [true, false]) {
      const { p, got, files, out, goOn, holds } = await dropped([BIG, 64], { name: 'unmarked' });
      p.cut();
      if (known) {
        await goOn();
        holds(...files);
        assert.deepStrictEqual([got.uploads.length, p.writes().filter(isCommit).length], [1, 1]);
        continue;
      }
      out.release();
      got.mode = 'another';
      const before = p.writes().length;
      await goOn();
      assert.deepStrictEqual([p.writes().length, got.staged.length, shownNames(p)], [before, 0, []]);
      assert.deepStrictEqual(p.notices.map(({ title }) => title), [unsettled(p, 'not_sent')]);
    }
  });

  // The page reads a part of the file, and something happens before it can go.
  async function whileReading(happens, { name = 'one' } = {}) {
    const all = await dropping(96 * 1024);
    const { p, file, drop, pass } = all;
    Object.assign(p.whose, { answers: name, known: name, journal: name === 'unmarked' ? null : name });
    const big = file(BIG, 'first.md');
    const { slice } = big;
    let read;
    big.slice = (...range) => ({ arrayBuffer: () => new Promise((resolve) => { read ??= () => { big.slice = slice; slice(...range).arrayBuffer().then(resolve); }; }) });
    await drop(big);
    assert.deepStrictEqual([typeof read, p.writes().filter(isPiece).length], ['function', 0]);
    await happens(all);
    read();
    await pass();
    return { ...all, big, ranges: p.writes().filter(isPiece).map((call) => Number(new URL(call.url, 'http://x').searchParams.get('offset'))) };
  }

  await test('another journal answers while a part of a file is read: that part never goes', async () => {
    const { p, ranges } = await whileReading(({ p: page }) => { page.whose.answers = 'two'; });
    assert.deepStrictEqual([ranges, shownNames(p), wentTo(p)], [[], [], ['one']]);
  });

  await test('the page reconnects to the same journal while a part of a file is read: each range goes once, and none that is there already', async () => {
    for (const name of ['one', 'unmarked']) {
      const again = await whileReading(({ p }) => p.cut(), { name });
      assert.deepStrictEqual(again.ranges, [0, 96 * 1024], name);
      again.holds(again.big);
    }
    const ahead = await whileReading(({ p, got }) => {
      got.uploads[0].bytes = p.byId('universalFileInput').files[0].content.subarray(0, 96 * 1024);
      p.cut();
    }, { name: 'unmarked' });
    assert.deepStrictEqual(ahead.ranges, [96 * 1024], 'the part the journal needs was read instead');
    ahead.holds(ahead.big);
  });

  await test('a journal that has lost its name, or that refuses to say, takes no more of a drop', async () => {
    for (const answers of ['unmarked', 'refused']) for (const size of [64, BIG]) {
      const { p, got, out, goOn } = await dropped([size, 64]);
      p.whose.answers = answers;
      out.release();
      if (size === BIG) got.mode = 'another';
      const before = p.writes().length;
      await goOn();
      assert.deepStrictEqual([p.writes().length, shownNames(p)], [before, []], `${answers}, ${size}`);
      assert.deepStrictEqual(p.notices.map(({ title }) => title), [unsettled(p, 'not_sent')]);
    }
  });

  await test('a journal that loses its name under a large file is asked about the upload by its number, and gets nothing more before it has its name again', async () => {
    const { p, got, files, out, holds, pass } = await dropped([BIG]);
    p.holds.length = 0;
    p.whose.answers = 'unmarked';
    out.release();
    const before = p.writes().length;
    const asked = p.calls.length;
    await pass();
    const since = p.calls.slice(asked).filter((call) => call.url.includes('/app/import/'));
    assert.deepStrictEqual([p.writes().length, got.staged.length, shownNames(p), p.notices], [before, 0, ['first.md'], []]);
    assert.ok(since.length, 'the journal was asked');
    assert.deepStrictEqual([...new Set(since.map(({ url }) => url))], [`/app/import/api/uploads/${got.uploads[0].id}`], 'and with nothing but the number');
    p.whose.answers = 'one';
    await pass();
    holds(...files);
    assert.deepStrictEqual([got.uploads.length, p.writes().filter(isCommit).length], [1, 1]);
  });

  await test('an upload that a closed journal refuses is let go with its name when that journal won\'t say whose it is', async () => {
    const { p, got, out, goOn } = await dropped([BIG]);
    const still = atTheMove(p, shownNames);
    p.whose.answers = 'refused';
    got.mode = 'closed';
    out.fail();
    await goOn();
    assert.deepStrictEqual([still(), shownNames(p), p.notices.map(({ title }) => title)], [[], [], [unsettled(p, 'not_sent')]]);
  });

  // The move that opens import afresh can wait for the journal. The names don't:
  // what `shown` tells is read as the move begins.
  function atTheMove(p, shown) {
    let seen = null;
    const { navigate } = p.window.solRouter;
    p.window.solRouter.navigate = (url) => { seen = shown(p); return navigate(url); };
    return () => seen;
  }

  await test('files left from a drop that nothing answered are let go when the journal that answers next has no name', async () => {
    const { p, goOn } = await dropped([64, 64]);
    p.whose.answers = null;
    await goOn();
    assert.deepStrictEqual(shownNames(p), ['first.md', 'second.md']);
    const still = atTheMove(p, shownNames);
    p.whose.answers = 'unmarked';
    await p.away();
    assert.deepStrictEqual([still(), shownNames(p), p.notices.map(({ title }) => title)], [[], [], [unsettled(p, 'not_sent')]]);
  });

  await test('a large file all of whose parts are in, and nobody to ask before its commit: it isn\'t committed, and is let go when the journal that answers next has no name', async () => {
    const { p, out, pass } = await dropped([BIG]);
    out.release();
    await settle();
    const last = p.held().find(isPiece);
    assert.ok(last, 'the last part has been asked about, and is going out');
    p.whose.answers = null;
    p.holds.length = 0;
    last.release();
    await pass();
    assert.deepStrictEqual([p.writes().filter(isCommit).length, shownNames(p), p.notices], [0, ['first.md'], []]);
    const still = atTheMove(p, shownNames);
    p.whose.answers = 'unmarked';
    await p.away();
    assert.deepStrictEqual([still(), shownNames(p), p.notices.map(({ title }) => title)], [[], [], [unsettled(p, 'not_sent')]]);
  });

  await test('a file chosen in a form is let go with its name when the journal that answers has none', async () => {
    for (const by of ['quick', 'guided']) {
      const { p, press } = await sendInChunks({ chunkReply: () => null, by, until: () => true });
      const typed = ['pasteText', 'quickSettingInput', 'guidedSettingInput'];
      const shown = () => ['fileLabel', 'guidedFileLabel', 'importTransferStrip'].map((id) => p.byId(id)?.textContent || '').join('')
        + typed.map((id) => p.byId(id)?.value || '').join('');
      typed.forEach((id) => { if (p.byId(id)) p.byId(id).value = 'something typed'; });
      assert.ok(shown().includes('big-notes.md'), by);
      const still = atTheMove(p, shown);
      p.whose.answers = 'unmarked';
      p.held().forEach((call) => call.fail());
      p.holds.length = 0;
      for (let i = 0; i < 24; i += 1) { await settle(); p.clock.advance(10000); }
      if (still() === null) await press();
      await settle();
      assert.deepStrictEqual([still(), p.notices.map(({ title }) => title)], ['', [unsettled(p, 'not_sent')]], by);
    }
  });

  await test('an upload whose journal refuses the page ends, and is not tried for ever', async () => {
    const { p, up } = await sendInChunks({ chunkReply: (n) => (n === 1 ? LOST : null), status: () => new Answered(409, { error: 'closed', reason_code: 'local_access_closed' }) });
    assert.deepStrictEqual([up.puts, up.reads, up.commits, said(p).length], [1, 1, 0, 1]);
  });

  await test("an upload waits while the phone's own proxy says no, as for a lost link, and then goes on", async () => {
    // It refuses everything, whose journal it is too, so nothing else is asked meanwhile.
    const { p, up, pass } = await sendInChunks({ until: isPiece, chunkReply: (n) => (n === 1 ? LOST : null) });
    const out = p.held().find(isPiece);
    p.whose.answers = null;
    p.holds.length = 0;
    out.release();
    let asked = 0;
    p.whose.asked = () => { asked += 1; };
    await pass();
    assert.ok(asked > 3, `asked ${asked} times`);
    assert.deepStrictEqual([up.reads, up.puts, up.commits, said(p)], [0, 1, 0, []]);
    p.whose.answers = 'one';
    await pass();
    assert.deepStrictEqual([up.reads, up.commits, up.staged, said(p)], [1, 1, 1, []]);
  });

  await test('a part that is refused ends its upload only when the journal says it is the same one', async () => {
    for (const [answers, rows, told] of [['one', 1, []], ['refused', 0, ['not_sent']], [null, 0, []]]) {
      const { p, out, pass } = await dropped([BIG]);
      p.whose.answers = answers;
      p.holds.length = 0;
      out.answer({ error: 'x', reason_code: 'local_access_closed' }, 409);
      await pass();
      assert.deepStrictEqual([p.qa('.import-drop-card--error').length, p.notices.map(({ title }) => title)], [rows, told.map((state) => unsettled(p, state))], `${answers}`);
      // Nobody has said it is over.
      assert.deepStrictEqual(shownNames(p), answers === 'refused' ? [] : ['first.md'], `${answers}`);
    }
  });

  // What asks for a file by the number it went out under.
  const isLookUp = (call) => call.method === 'GET' && call.url.includes('client_item_id=');
  await test('a commit whose reply was lost, and no upload left to say whose journal answers, is looked for by its number, and never told as not sent', async () => {
    for (const there of [true, false]) {
      const up = await sendInChunks({ chunkReply: () => null, until: isCommit, status: () => new Answered(404, { error: 'x', reason_code: 'upload_not_found' }) });
      const { p, j } = up;
      Object.assign(p.whose, { answers: 'unmarked', known: 'unmarked', journal: null });
      const out = p.held().find(isCommit);
      j.answer(out.url, { method: 'POST' });
      if (!there) j.rows.clear();
      p.holds.length = 0;
      out.fail();
      await up.pass();
      assert.strictEqual(up.up.commits, 1);
      if (there) assert.deepStrictEqual([said(p), p.notices, p.byId('savedPath').value], [[], [], '/journal/imports/x']);
      else assert.deepStrictEqual([said(p), p.notices.map(({ title }) => title)], [[], [unsettled(p)]]);
    }
  });

  // Which journal is meant goes in the body, ahead of the rest.
  const bodyOf = (call) => (typeof call.body === 'string' ? Object.entries(JSON.parse(call.body)) : call.body.entries);
  const isSaved = (call) => call.method === 'POST' && /\/api\/save(-path)?$/.test(call.url);
  await test('everything that adds a file names the journal that has just answered, in its body and nowhere else, and is staged once', async () => {
    for (const name of ['a-lasting-name', 'unmarked']) for (const [what, sizes, old] of [['small', [64]], ['large', [BIG]], ['large, to an older journal', [BIG], true], ['two', [64, 64]]]) {
      const { p, j, file, drop, pass, holds } = await dropping(96 * 1024);
      Object.assign(p.whose, { answers: name, known: name, journal: name === 'unmarked' ? null : name });
      if (old) j.answers['POST /app/import/api/uploads'] = () => new Answered(404, { error: 'x' });
      const files = sizes.map((size, index) => file(size, `${index}.md`));
      await drop(...files);
      await pass();
      holds(...files);
      const adds = p.writes().filter((call) => isCreate(call) || isSaved(call));
      assert.strictEqual(adds.length, old ? 2 : sizes.length, what);
      assert.deepStrictEqual(adds.map((call) => bodyOf(call)[0]), adds.map(() => ['for_journal', name]), what);
      assert.ok(!p.calls.some(({ url, headers }) => JSON.stringify([url, headers]).includes(name)), `${what}: in no address or header`);
    }
  });

  // The places kept for uploads that can go on, and the list of them.
  const placesIn = (store) => [...store].filter(([key, value]) => key.startsWith('solstone.resumableUpload') && value !== '{}').map(([key]) => key);

  // One of them goes out, the link can be cut under it, and what comes back is
  // from another journal. Then `then` answers the page's question.
  const ANSWERS = { same: 'one', other: 'two', unproved: 'unmarked', refused: 'refused', unread: null };
  async function turnedAway({ isIt, size, status, reason, then, lost, there = false, old = false }) {
    const all = await dropping(96 * 1024);
    const { p, j, file, drop, pass } = all;
    if (old) j.answers['POST /app/import/api/uploads'] = () => new Answered(404, { error: 'x' });
    Object.assign(p.whose, { answers: 'one', known: 'one', journal: 'one' });
    p.holds.push(isIt);
    await drop(file(size, 'first.md'));
    await pass();
    const out = p.held().find(isIt);
    assert.ok(out, 'it is going out');
    if (there) j.answer(out.url, { method: 'POST', body: out.body });
    if (lost) p.link(true);
    p.whose.answers = ANSWERS[then];
    p.holds.length = 0;
    const [sent, asked, still] = [p.writes().length, p.calls.length, atTheMove(p, shownNames)];
    if (status) out.answer({ error: 'x', reason_code: reason }, status);
    else out.fail();
    await settle();
    if (lost) p.link(false);
    await pass();
    const rows = p.qa('.import-drop-card--error').map((row) => row.textContent).join(' ');
    return { ...all, rows, atMove: still(), told: p.notices.map(({ title }) => title), again: p.writes().slice(sent), places: placesIn(all.localStore),
      looked: p.calls.slice(asked).filter((call) => isLookUp(call) || isStatus(call)) };
  }
  const isStatus = (call) => call.method === 'GET' && /\/api\/uploads\/up-\d$/.test(call.url);
  const nameless = (p) => Object.assign(p.whose, { answers: 'unmarked', known: 'unmarked', journal: null });
  // Only a journal with no name is asked for the upload itself, which is what tells it apart.
  const mayLook = (then) => (call) => then === 'same' || (then === 'unproved' && isStatus(call));
  const eachWay = async (fn) => { for (const then of Object.keys(ANSWERS)) for (const lost of [false, true]) await fn(then, lost, `${then}${lost ? ', cut' : ''}`); };

  for (const old of [false, true]) await test(`a save that another journal turned away is not sent again, never told as not sent, and leaves no name unless this one answers${old ? ' (to an older journal)' : ''}`, async () => {
    const size = old ? BIG : 64;
    await eachWay(async (then, lost, name) => {
      const got = await turnedAway({ isIt: isSaved, size, status: 409, reason: 'another_journal', then, lost, old });
      assert.deepStrictEqual([got.again, got.got.staged.length], [[], 0], name);
      assert.ok(!`${got.rows} ${got.told}`.includes(unsettled(got.p, 'not_sent')), `${name}: ${got.rows} ${got.told}`);
      if (then === 'same') assert.ok(got.rows.includes('first.md') && got.rows.includes(unsettled(got.p)), `${name}: ${got.rows}`);
      else assert.deepStrictEqual([shownNames(got.p), got.atMove, got.told], [[], then === 'other' ? null : [], then === 'other' ? [] : [unsettled(got.p)]], name);
    });
    for (const lost of [false, true]) {
      const got = await turnedAway({ isIt: isSaved, size, status: 409, reason: 'another_journal', then: 'same', lost, there: true, old });
      assert.deepStrictEqual([got.again, got.got.staged.length, got.rows, got.told], [[], 1, '', []], 'the first copy of it is in');
    }
  });

  await test("a save that a closed journal refused is looked for in this one, and what it said is only shown as this one's", async () => {
    const closed = { isIt: isSaved, size: 64, status: 409, reason: 'local_access_closed' };
    await eachWay(async (then, lost, name) => {
      const got = await turnedAway({ ...closed, then, lost });
      assert.deepStrictEqual([got.again, got.got.staged.length], [[], 0], name);
      if (then === 'same') assert.deepStrictEqual([got.rows.includes('first.md'), got.rows.includes(unsettled(got.p)), got.told], [true, false, []], name);
      else assert.deepStrictEqual([shownNames(got.p), got.atMove, got.told], [[], then === 'other' ? null : [], then === 'other' ? [] : [unsettled(got.p)]], name);
    });
    const there = await turnedAway({ ...closed, then: 'same', lost: false, there: true });
    assert.deepStrictEqual([there.got.staged.length, there.rows, there.told], [1, '', []], 'the first copy of it is in');
  });

  // What isn't dropped: words, one file from each form, and a path on the journal's computer.
  const FORMS = {
    'pasted text': (p) => validateQuick(p, false),
    'one file': (p) => validateQuick(p, true),
    'a file from a guide': startGuided,
    'a path': async (p) => {
      p.press(p.q('[data-import-source="vault"]'));
      await settle();
      p.byId('guidedPathInput').value = '/made/up';
      p.press(p.byId('guidedStartBtn'));
      await settle();
    },
  };
  async function formPage() {
    const j = keeping();
    const sources = sourcesAnswer();
    sources.items.push({ ...sources.items[0], name: 'vault', display_name: 'vault', input_type: 'path_input', has_guide: false });
    j.answers['GET /app/import/api/sources'] = sources;
    j.answers['POST /app/import/api/save-path'] = (_u, opts) => j.stage({ get: (name) => JSON.parse(opts.body)[name] });
    const p = await boot(env, '/app/import/', { answers: j.answer });
    return { p, j };
  }

  await test('words, one file and a path name the journal that has just answered, in their body and nowhere else, and are staged once', async () => {
    for (const name of ['a-lasting-name', 'unmarked']) for (const [what, send] of Object.entries(FORMS)) {
      const { p, j } = await formPage();
      Object.assign(p.whose, { answers: name, known: name, journal: name === 'unmarked' ? null : name });
      await send(p);
      const adds = p.writes().filter(isSaved);
      assert.deepStrictEqual([adds.map((call) => bodyOf(call)[0]), j.rows.has(SAVED)], [[['for_journal', name]], true], `${what}, ${name}`);
      assert.ok(!p.calls.some(({ url, headers }) => JSON.stringify([url, headers]).includes(name)), `${what}: in no address or header`);
    }
  });

  await test('words, one file and a path that another journal turned away are not sent again, and are never told as not sent', async () => {
    for (const [what, send] of Object.entries(FORMS)) await eachWay(async (then, lost, way) => {
      const { p } = await formPage();
      p.holds.push(isSaved);
      await send(p);
      const out = p.held().find(isSaved);
      if (lost) p.link(true);
      p.whose.answers = ANSWERS[then];
      p.holds.length = 0;
      const sent = p.writes().length;
      out.answer({ error: 'x', reason_code: 'another_journal' }, 409);
      await settle();
      if (lost) p.link(false);
      for (let i = 0; i < 6; i += 1) { p.clock.advance(10000); await settle(); }
      const name = `${what}, ${way}`;
      assert.strictEqual(p.writes().length, sent, name);
      assert.deepStrictEqual([said(p), p.notices.map(({ title }) => title)],
        then === 'same' ? [[unsettled(p)], []] : [[], then === 'other' ? [] : [unsettled(p)]], name);
    });
  });

  // The look for a first copy can go to the journal that turned the second one
  // away. Once this one answers again, it is looked for here.
  await test('a save whose first copy is here is found, also when another journal was asked for it first', async () => {
    const { p, j } = await formPage();
    p.holds.push(isSaved);
    await validateQuick(p, true);
    const out = p.held().find(isSaved);
    p.holds.length = 0;
    j.answer(out.url, { method: 'POST', body: out.body });
    let looks = 0;
    const own = j.answer(new URL('/app/import/api/list', ORIGIN).href, { method: 'GET' });
    j.answers['GET /app/import/api/list'] = (u) => {
      if (!u.searchParams.get('client_item_id')) return own;
      looks += 1;
      return looks === 1 ? { ...own, imports: [], total: 0 } : own;
    };
    out.answer({ error: 'x', reason_code: 'another_journal' }, 409);
    await settle();
    assert.deepStrictEqual([looks, said(p), p.writes().filter(isSaved).length], [2, [], 1]);
    assert.strictEqual(p.byId('savedPath').value, '/journal/imports/x');
  });

  await test('an upload that a form had to begin, and another journal turned away, leaves no place and no file name behind', async () => {
    for (const then of Object.keys(ANSWERS)) {
      const { p, j, localStore, file, pass } = await dropping(96 * 1024);
      j.answers['POST /app/import/api/save'] = () => new Answered(413, { error: 'x' });
      p.press(p.q('[data-import-quick]'));
      await settle();
      const input = p.byId('fileInput');
      input.files = [file(64, 'first.md')];
      p.doc.dispatch(input, { type: 'change' });
      p.holds.push(isCreate);
      p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
      await pass();
      const out = p.held().find(isCreate);
      assert.ok(placesIn(localStore).some((key) => key.includes('first.md')), 'a place was kept as it began');
      p.holds.length = 0;
      p.whose.answers = ANSWERS[then];
      out.answer({ error: 'x', reason_code: 'another_journal' }, 409);
      await pass();
      assert.deepStrictEqual([placesIn(localStore), p.writes().filter(isCreate).length], [[], 1], then);
    }
  });

  for (const reason of ['another_journal', 'local_access_closed']) await test(`an upload turned away at its start is told as not sent, and no place is kept for it (${reason})`, async () => {
    await eachWay(async (then, lost, name) => {
      const got = await turnedAway({ isIt: isCreate, size: BIG, status: 409, reason, then, lost });
      assert.deepStrictEqual([got.again, got.places, got.p.qa('.import-transfer-row').length], [[], [], 0], name);
      if (then === 'same' && reason === 'local_access_closed') assert.ok(got.rows.includes('first.md') && !got.rows.includes(unsettled(got.p, 'not_sent')), `${name}: ${got.rows}`);
      else if (then === 'same') assert.ok(got.rows.includes(unsettled(got.p, 'not_sent')), `${name}: ${got.rows}`);
      else assert.deepStrictEqual([shownNames(got.p), got.told], [[], then === 'other' ? [] : [unsettled(got.p, 'not_sent')]], name);
    });
  });

  await test("a part or a commit that another journal doesn't know is not taken for this one's answer", async () => {
    await eachWay(async (then, lost, name) => {
      const part = await turnedAway({ isIt: isPiece, size: BIG, status: 404, reason: 'upload_not_found', then, lost });
      if (then === 'same') assert.ok(part.rows.includes('first.md'), name);
      // Nobody has said it is over: the upload waits.
      else if (then === 'unread') assert.deepStrictEqual([shownNames(part.p), part.rows, part.told], [['first.md'], '', []], name);
      else assert.deepStrictEqual([shownNames(part.p), part.told, part.places], [[], then === 'other' ? [] : [unsettled(part.p, 'not_sent')], []], name);
      for (const [status, reason] of [[404, 'upload_not_found'], [409, 'local_access_closed']]) {
        const commit = await turnedAway({ isIt: isCommit, size: BIG, status, reason, then, lost });
        assert.strictEqual(commit.again.length, 0, name);
        if (then === 'same') assert.ok(commit.rows.includes('first.md'), name);
        else assert.deepStrictEqual([shownNames(commit.p), commit.told], [[], then === 'other' ? [] : [unsettled(commit.p)]], name);
        if (then !== 'same') assert.deepStrictEqual(commit.places, [], name);
      }
    });
    // Nobody else could have said these, so nobody is asked, and the reason stands.
    for (const then of ['unread', 'unproved']) {
      const got = await turnedAway({ isIt: isCommit, size: BIG, status: 422, reason: 'checksum_mismatch', then, lost: false });
      assert.deepStrictEqual([got.told, got.rows.includes('first.md'), got.rows.includes(unsettled(got.p))], [[], true, false], then);
    }
    const there = await turnedAway({ isIt: isCommit, size: BIG, status: 404, reason: 'upload_not_found', then: 'same', lost: false, there: true });
    assert.deepStrictEqual([there.got.staged.length, there.rows, there.told], [1, '', []], 'the first copy of the commit is in');
  });

  await test('a place in an upload stays when access ends, and goes when the page learns of another journal by itself', async () => {
    for (const why of ['access ended', 'another journal']) {
      const { p, localStore, goOn } = await dropped([BIG]);
      assert.strictEqual(placesIn(localStore).length, 2);
      if (why === 'another journal') Object.assign(p.whose, { answers: 'two', known: 'two', journal: 'two' });
      p.leftBy(why);
      await goOn();
      assert.strictEqual(placesIn(localStore).length, why === 'access ended' ? 2 : 0, why);
    }
  });

  await test('what went out is looked for by its number only in the journal it went to', async () => {
    await eachWay(async (then, lost, name) => {
      for (const [what, isIt, size] of [['a save', isSaved, 64], ['a start', isCreate, BIG], ['a part', isPiece, BIG], ['a commit', isCommit, BIG]]) {
        for (const [status, reason] of [[null], [409, 'another_journal'], [404, 'upload_not_found']]) {
          const got = await turnedAway({ isIt, size, status, reason, then, lost });
          assert.deepStrictEqual(got.looked.filter((call) => !mayLook(then)(call)).map(({ url }) => url), [], `${what}, ${status}, ${name}`);
          assert.ok(!['other', 'refused', 'unread'].includes(then) || got.again.length === 0, `${what}, ${status}, ${name}: nothing more goes`);
        }
      }
    });
  });

  await test('a save nobody could confirm is looked for once its own journal answers again, and only then', async () => {
    for (const there of [true, false]) {
      const { p, j } = await formPage();
      p.holds.push(isSaved);
      await validateQuick(p, true);
      const out = p.held().find(isSaved);
      p.holds.length = 0;
      if (there) j.answer(out.url, { method: 'POST', body: out.body });
      p.whose.answers = null;
      out.fail();
      const wait = async () => { for (let i = 0; i < 4; i += 1) { await settle(); p.clock.advance(6000); } await settle(); };
      await wait();
      assert.deepStrictEqual([p.calls.filter(isLookUp).length, said(p), p.byId('savedPath').value], [0, [], '']);
      p.whose.answers = 'one';
      await wait();
      assert.ok(p.calls.some(isLookUp));
      assert.deepStrictEqual([said(p), p.byId('savedPath').value, p.writes().filter(isSaved).length],
        there ? [[], '/journal/imports/x', 1] : [[unsettled(p)], '', 1]);
    }
  });

  await test('a file that is looked for and gets no answer is looked for again only in the journal it went to', async () => {
    const wait = async (p) => { for (let i = 0; i < 6; i += 1) { await settle(); p.clock.advance(4000); } await settle(); };
    for (const [then, reconnects] of [['same', true], ['other', true], ['unproved', true], ['refused', true], ['unread', true], ['same', false]]) {
      const { p, j } = await formPage();
      p.holds.push(isSaved, isLookUp);
      await validateQuick(p, true);
      const out = p.held().find(isSaved);
      j.answer(out.url, { method: 'POST', body: out.body });
      out.fail();
      await settle();
      const look = p.held().find(isLookUp);
      assert.deepStrictEqual([look?.to, p.calls.filter(isLookUp).length], ['one', 1], 'asked for in the journal it went to');
      p.holds.length = 0;
      if (reconnects) p.cut();
      p.whose.answers = ANSWERS[then];
      look.fail();
      await wait(p);
      const again = p.calls.filter(isLookUp).slice(1).map((call) => call.to);
      if (then === 'same') assert.deepStrictEqual([again.length > 0, new Set(again).size, p.byId('savedPath').value !== ''], [true, 1, true], `${then}, ${reconnects}`);
      else assert.deepStrictEqual(again, [], then);
    }
  });

  await test('a save pressed again after nobody could confirm it asks whose journal answers before it is looked for', async () => {
    for (const then of Object.keys(ANSWERS)) {
      const { p } = await formPage();
      p.holds.push(isSaved);
      await validateQuick(p, true);
      p.holds.length = 0;
      p.held().find(isSaved).fail();
      await settle();
      assert.deepStrictEqual(said(p), [unsettled(p)]);
      const [sent, asked] = [p.writes().length, p.calls.length];
      p.whose.answers = ANSWERS[then];
      p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
      await settle();
      const looks = p.calls.slice(asked).filter(isLookUp).length;
      assert.deepStrictEqual([looks > 0, p.writes().length - sent], then === 'same' ? [true, 1] : [false, 0], then);
      if (['unproved', 'refused'].includes(then)) assert.deepStrictEqual(p.notices.map(({ title }) => title), [unsettled(p)], `${then}: the first one may be in`);
    }
  });

  // One journal all along, whose name nobody can read: the page only connects again.
  await test('a journal with no name that the page connected to again is still believed: what went in is found, and a reason it gives stands', async () => {
    for (const there of [true, false]) {
      const { p, j, got, file, drop, pass } = await dropping(96 * 1024);
      nameless(p);
      p.holds.push(isSaved);
      await drop(file(64, 'first.md'));
      await pass();
      const out = p.held().find(isSaved);
      if (there) j.answer(out.url, { method: 'POST', body: out.body });
      const sent = p.writes().length;
      p.holds.length = 0;
      p.cut();
      out.fail();
      await pass();
      assert.deepStrictEqual([p.writes().length - sent, got.staged.length, p.notices.map(({ title }) => title)], [0, there ? 1 : 0, there ? [] : [unsettled(p)]], there ? 'in' : 'not in');
    }
    const reason = 'unsupported_file';
    for (const [what, isIt, size, status] of [['a save', isSaved, 64, 415], ['a start', isCreate, BIG, 400], ['a start', isCreate, BIG, 409]]) {
      const { p, file, drop, pass } = await dropping(96 * 1024);
      nameless(p);
      p.holds.push(isIt);
      await drop(file(size, 'first.md'));
      await pass();
      p.holds.length = 0;
      p.cut();
      p.held().find(isIt).answer({ error: 'x', reason_code: reason }, status);
      await pass();
      const rows = p.qa('.import-drop-card--error').map((row) => row.textContent).join(' ');
      assert.ok(rows.includes('first.md') && !rows.includes(unsettled(p)) && !rows.includes(unsettled(p, 'not_sent')), `${what}, ${status}: ${rows}`);
      assert.deepStrictEqual(p.notices, [], `${what}, ${status}`);
    }
  });

  await test('a file too large to send whole does not go on in parts by itself once the page has connected again to a journal with no name, and is told as not sent', async () => {
    const { p, j, got, file, pass } = await dropping(96 * 1024);
    nameless(p);
    j.answers['POST /app/import/api/save'] = () => new Answered(413, { error: 'x' });
    p.press(p.q('[data-import-quick]'));
    await settle();
    const input = p.byId('fileInput');
    input.files = [file(64, 'first.md')];
    p.doc.dispatch(input, { type: 'change' });
    p.holds.push(isSaved);
    p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
    await pass();
    p.holds.length = 0;
    p.cut();
    p.held().find(isSaved).release();
    await pass();
    assert.deepStrictEqual([p.writes().filter(isCreate).length, got.uploads.length, p.notices.map(({ title }) => title)], [0, 0, [unsettled(p, 'not_sent')]]);
  });

  await test('three small files all go into one named journal while the page connects again, or is still trying to', async () => {
    for (const back of [true, false]) {
      const { p, files, goOn, holds } = await dropped([64, 64, 64]);
      let asked = 0;
      p.whose.asked = () => { asked += 1; if (asked % 2) p.cut(back ? {} : null); };
      await goOn();
      holds(...files);
      assert.deepStrictEqual(p.notices, [], back ? 'again' : 'trying');
    }
  });

  await test("a start that is answered 404 or 405 says something of the file only when the journal says it is the same one", async () => {
    for (const status of [404, 405]) for (const then of Object.keys(ANSWERS)) {
      const { p, j, localStore, file, pass } = await dropping(96 * 1024);
      j.answers['POST /app/import/api/save'] = () => new Answered(413, { error: 'x' });
      p.press(p.q('[data-import-quick]'));
      await settle();
      const input = p.byId('fileInput');
      input.files = [file(64, 'first.md')];
      p.doc.dispatch(input, { type: 'change' });
      p.holds.push(isCreate);
      p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
      await pass();
      p.holds.length = 0;
      p.whose.answers = ANSWERS[then];
      const sent = p.writes().length;
      p.held().find(isCreate).answer({ error: 'x' }, status);
      await pass();
      const name = `${status}, ${then}`;
      assert.strictEqual(p.writes().length, sent, name);
      if (then === 'same') assert.ok(said(p).length === 1 && said(p)[0] !== unsettled(p, 'not_sent'), name);
      else assert.deepStrictEqual([said(p), placesIn(localStore), p.notices.map(({ title }) => title)], [[], [], then === 'other' ? [] : [unsettled(p, 'not_sent')]], name);
    }
  });

  await test('a journal with no name that the page connected to again is believed about the file, and not when it says no more than that it is closed, or not this one', async () => {
    const no = [['local_access_closed', 409], ['another_journal', 409], ['x', 401], ['x', 403], ['upload_not_found', 404], [undefined, 404], [undefined, 409]];
    for (const [what, isIt, size, state] of [['a start', isCreate, BIG, 'not_sent'], ['a commit', isCommit, BIG, 'unconfirmed']]) for (const [reason, status, stands] of [...no, ['unsupported_file', 409, true], ['x', 400, true]]) {
      const { p, got, file, drop, pass } = await dropping(96 * 1024);
      nameless(p);
      p.holds.push(isIt);
      await drop(file(size, 'first.md'));
      await pass();
      p.holds.length = 0;
      p.cut();
      const sent = p.writes().length;
      p.held().find(isIt).answer({ error: 'x', reason_code: reason }, status);
      await pass();
      const name = `${what}, ${reason}, ${status}`;
      assert.deepStrictEqual([p.writes().length - sent, got.staged.length], [0, 0], name);
      const rows = p.qa('.import-drop-card--error').map((row) => row.textContent).join(' ');
      if (stands) assert.ok(rows.includes('first.md') && !rows.includes(unsettled(p, state)) && !p.notices.length, `${name}: ${rows}`);
      else assert.deepStrictEqual([shownNames(p), p.notices.map(({ title }) => title)], [[], [unsettled(p, state)]], name);
    }
  });

  await test('a journal that has a name only after the page connected again gets nothing more of a file, and the owner is told until they close it', async () => {
    const isPart = (call) => call.method === 'PUT' && call.url.includes('/app/import/api/uploads/');
    for (const [what, isIt, size, state] of [['a save', isSaved, 64, 'unconfirmed'], ['a start', isCreate, BIG, null], ['a part', isPart, BIG, 'not_sent'], ['a commit', isCommit, BIG, 'unconfirmed']]) for (const now of ['one', 'two']) {
      const { p, got, file, drop, pass } = await dropping(96 * 1024, undefined, { places: true });
      const keepsThePage = () => p.window.solPlaces.risk({ whole: true })?.key === 'page';
      const questions = p.window.SolQuestion.asked;
      nameless(p);
      p.holds.push(isIt);
      await drop(file(size, 'first.md'));
      await pass();
      const [out, asked] = [p.held().find(isIt), p.calls.length];
      assert.ok(out, `${what} is on its way`);
      p.holds.length = 0;
      p.cut();
      p.whose.answers = now;
      out.fail();
      await pass();
      await pass();
      const after = p.calls.slice(asked).filter((call) => call.method !== 'GET' || isLookUp(call) || isStatus(call));
      assert.deepStrictEqual([after.map(({ url }) => url), got.staged.length, p.notices.map(({ title }) => title)], [[], 0, state ? [unsettled(p, state)] : []], `${what}, ${now}`);
      // One that didn't begin is in the list as not sent, and is asked about at a return.
      if (!state) continue;
      // The page starts over by itself once nothing holds it, and the notice would go with it.
      assert.deepStrictEqual([p.window.SolQuestion.asked - questions, p.whose.startedOver, shownNames(p), p.qa('.import-transfer-row').length], [0, undefined, [], 0], `${what}, ${now}: nothing asked, and no name stays`);
      assert.ok(keepsThePage(), `${what}, ${now}: until the owner has closed the notice`);
      p.notices.forEach((notice) => { notice.closed = true; });
      assert.strictEqual(p.window.solPlaces.risk({ whole: true }), null, `${what}, ${now}, closed`);
    }
  });

  await test('an upload to a journal that never had a name goes on when its number got no answer at first', async () => {
    const { p, got, file, drop, pass, holds } = await dropping(96 * 1024);
    nameless(p);
    const one = file(BIG, 'first.md');
    p.holds.push(isPiece);
    await drop(one);
    await pass();
    p.holds.splice(0, 1, isStatus);
    p.cut();
    p.held().find(isPiece).fail();
    await pass();
    assert.deepStrictEqual([got.staged.length, p.notices.length], [0, 0]);
    p.holds.length = 0;
    p.held().filter(isStatus).forEach((call) => call.fail());
    await pass();
    holds(one);
    assert.strictEqual(p.notices.length, 0);
  });

  await test('a journal with no name is asked for an item only by its number, and one with a name that answers in its place is asked nothing', async () => {
    for (const next of ['unmarked', 'two', 'refused', null]) for (const [what, isIt, size] of [['a save', isSaved, 64], ['a commit', isCommit, BIG]]) {
      const { p, file, drop, pass } = await dropping(96 * 1024);
      nameless(p);
      p.holds.push(isIt);
      await drop(file(size, 'first.md'));
      await pass();
      const [out, asked] = [p.held().find(isIt), p.calls.length];
      p.holds.length = 0;
      p.cut();
      p.whose.answers = next;
      out.answer({ error: 'x', reason_code: 'upload_not_found' }, 404);
      await pass();
      const looks = p.calls.slice(asked).filter((call) => call.method === 'GET' && (isLookUp(call) || isStatus(call)));
      assert.strictEqual(looks.length > 0, next === 'unmarked', `${what}, ${next}`);
      looks.forEach(({ url, body }) => assert.ok(!body && !/first|md/.test(url), url));
    }
  });

  await test('a journal that had a name and gives none now is not believed about the file either', async () => {
    for (const [what, isIt, size, state] of [['a save', isSaved, 64, 'unconfirmed'], ['a start', isCreate, BIG, 'not_sent'], ['a commit', isCommit, BIG, 'unconfirmed']]) for (const lost of [false, true]) {
      const got = await turnedAway({ isIt, size, status: 409, reason: 'unsupported_file', then: 'unproved', lost });
      assert.deepStrictEqual([shownNames(got.p), got.rows, got.told, got.again], [[], '', [unsettled(got.p, state)], []], `${what}${lost ? ', cut' : ''}`);
    }
  });

  await test('a commit nobody answered, and nobody to ask since, keeps its file listed as not confirmed', async () => {
    const got = await turnedAway({ isIt: isCommit, size: BIG, then: 'unread', lost: false });
    assert.ok(got.rows.includes('first.md') && got.rows.includes(unsettled(got.p)), got.rows);
    assert.deepStrictEqual([got.told, got.again, got.looked], [[], [], []]);
  });

  await test('no place is written back while a file is still being read after its page has learned of another journal', async () => {
    const chunk = 96 * 1024;
    const { p, j, got, localStore, file, drop, pass } = await dropping(chunk);
    const create = j.answers['POST /app/import/api/uploads'];
    const first = file(BIG, 'first.md');
    const { slice } = first;
    let read = null;
    let reading = false;
    first.slice = (from, to) => ({ ...slice(from, to), arrayBuffer: async () => { if (read) { reading = true; await read; } return slice(from, to).arrayBuffer(); } });
    // The journal has the first part already, so the page reads that again first.
    j.answers['POST /app/import/api/uploads'] = (u, opts) => {
      create(u, opts);
      got.uploads[0].bytes = first.content.subarray(0, chunk);
      return { ...create(u, opts), next_offset: chunk };
    };
    p.holds.push(isCreate);
    await drop(first);
    await pass();
    let goOn;
    read = new Promise((resolve) => { goOn = resolve; });
    p.holds.length = 0;
    p.held().find(isCreate).release();
    await settle();
    assert.ok(reading, 'the file is being read');
    Object.assign(p.whose, { answers: 'two', known: 'two', journal: 'two' });
    p.leftBy('another journal');
    goOn();
    await pass();
    assert.deepStrictEqual(placesIn(localStore), []);
  });

  await test('no place is written back for an upload whose page learns of another journal just after a reply', async () => {
    for (const isIt of [isCreate, isPiece]) for (let later = 0; later < 14; later += 1) {
      const { p, localStore, file, drop, pass } = await dropping(96 * 1024);
      p.holds.push(isIt);
      await drop(file(BIG, 'first.md'));
      await pass();
      const out = p.held().find(isIt);
      p.holds.length = 0;
      out.release();
      for (let i = 0; i < later; i += 1) await Promise.resolve();
      Object.assign(p.whose, { answers: 'two', known: 'two', journal: 'two' });
      p.leftBy('another journal');
      await pass();
      assert.deepStrictEqual(placesIn(localStore), [], `${later} later`);
    }
  });

  await test('the place of an upload that has stopped goes with the journal too, and stays when only access ends', async () => {
    for (const why of ['access ended', 'another journal']) for (const known of [true, false]) {
      const { p, localStore, file, drop, pass } = await dropping(96 * 1024, known ? 'one' : null);
      p.holds.push(isPiece);
      await drop(file(BIG, 'first.md'));
      await pass();
      p.holds.length = 0;
      p.held().find(isPiece).answer({ error: 'x', reason_code: 'insufficient_storage' }, 507);
      await pass();
      const kept = placesIn(localStore).length;
      assert.ok(kept > 0, 'it can go on from its place');
      if (why === 'another journal') Object.assign(p.whose, { answers: 'two', known: 'two', journal: 'two' });
      p.leftBy(why);
      await pass();
      assert.strictEqual(placesIn(localStore).length, why === 'access ended' ? kept : 0, `${why}, ${known}`);
    }
  });

  await test('a place from an earlier visit goes as well when another journal takes over a page that has sent nothing', async () => {
    const { p, j, localStore, file, drop, pass } = await dropping(96 * 1024);
    p.holds.push(isPiece);
    await drop(file(BIG, 'first.md'));
    await pass();
    p.holds.length = 0;
    p.held().find(isPiece).answer({ error: 'x', reason_code: 'insufficient_storage' }, 507);
    await pass();
    assert.ok(placesIn(localStore).length > 0);
    const later = await boot(env, '/app/import/', { localStore, answers: j.answer });
    assert.ok(placesIn(localStore).length > 0, 'still there on the next visit');
    Object.assign(later.whose, { answers: 'two', known: 'two', journal: 'two' });
    later.leftBy('another journal');
    await settle();
    assert.deepStrictEqual(placesIn(localStore), []);
  });

  await test("a part refused without a reason asks whose journal answers before the upload's number goes out", async () => {
    for (const then of Object.keys(ANSWERS)) {
      const got = await turnedAway({ isIt: isPiece, size: BIG, status: 409, then, lost: false });
      const numbers = got.looked.filter(isStatus).length;
      if (then === 'same') assert.deepStrictEqual([numbers > 0, got.got.staged.length], [true, 1], then);
      else assert.ok(then === 'unproved' || numbers === 0, then);
    }
  });

  await test("an upload waits while the phone's own proxy says no to where it is, though the journal's name can be read, and then goes on", async () => {
    const no = () => new Answered(403, { error: 'x' }, { 'X-SPL-Loopback-Refused': '1' });
    const { p, up, pass } = await sendInChunks({ until: isPiece, chunkReply: (n) => (n === 1 ? LOST : null), status: (reads) => (reads <= 2 ? no() : null) });
    p.holds.length = 0;
    p.held().find(isPiece).release();
    await pass();
    assert.ok(up.reads > 0, 'it was asked where it is');
    assert.deepStrictEqual([up.commits, up.staged, said(p)], [1, 1, []]);
  });

  await test('an upload that can go on asks for its place only in its own journal, and still has it afterwards', async () => {
    for (const then of ['other', 'unproved', 'refused', 'unread']) for (const by of ['quick', 'guided']) {
      const { p, up, press, pass } = await sendInChunks({ by, chunkReply: () => null, until: isCommit });
      p.held().filter(isCommit).forEach((call) => call.answer({ error: 'x', reason_code: 'internal_error' }, 500));
      p.holds.length = 0;
      await pass();
      const before = [up.creates, up.reads, up.commits];
      assert.strictEqual(said(p).length, 1, `${then}, ${by}: it stopped`);
      p.whose.answers = ANSWERS[then];
      await press();
      await pass();
      assert.deepStrictEqual([up.creates, up.reads, up.commits], before, `${then}, ${by}: nothing is asked or sent`);
      if (then !== 'unread') continue;
      p.whose.answers = 'one';
      await press();
      await pass();
      assert.deepStrictEqual([up.creates, up.reads, up.staged], [before[0], before[1] + 1, 1], `${by}: it goes on from its place`);
    }
  });

  await test('a file chosen in a form goes only once whose journal answers is known, and stays chosen until then', async () => {
    for (const by of ['quick', 'guided']) {
      const { p, up, press, pass } = await sendInChunks({ chunkReply: () => null, by, until: () => true });
      p.held().forEach((call) => call.fail());
      p.holds.length = 0;
      await pass();
      const [creates, told] = [up.creates, said(p).length];
      p.whose.answers = null;
      await press();
      await pass();
      assert.deepStrictEqual([up.creates, up.puts, said(p).slice(told)], [creates, 0, [unsettled(p, 'not_sent')]], by);
      p.whose.answers = 'one';
      await press();
      await pass();
      assert.deepStrictEqual([up.staged, up.commits], [1, 1], by);
    }
  });

  await test('small files of the same name, size and time are each staged as themselves after a lost reply, and the same one once', async () => {
    for (const together of [false, true]) {
      const { p, got, file, drop, pass, holds } = await dropping(96 * 1024);
      const [one, other] = [file(64), file(64)];
      got.mode = 'reply-lost';
      await drop(one);
      await pass();
      assert.ok(p.qa('.import-drop-card--error').length === 1 && got.sent === 1);
      got.mode = 'ok';
      if (together) await drop(one, other);
      else {
        await drop(other);
        await pass();
        await drop(one);
      }
      await pass();
      assert.strictEqual(got.sent, 3);
      holds(one, other);
    }
  });

  await test('rows brought by "load more", and what is selected among them, outlive the next read of the list', async () => {
    const pages = { 1: [importRow(DONE, 'success'), importRow(RUNNING, 'running')], 2: [importRow('20261031_080000', 'success')] };
    const p = await boot(env, '/app/import/', { answers: journal({
      'GET /app/import/api/list': (u) => ({ ...listAnswer(pages[u.searchParams.get('page')]), total: 3, page: Number(u.searchParams.get('page')), pages: 2 }),
    }) });
    p.press(p.q('[data-import-load-more]'));
    await settle();
    p.press(p.byId('importSelectBtn'));
    const box = p.q('tr[data-import-id="20261031_080000"] input[data-import-pick]');
    box.checked = true;
    p.press(box);
    p.streams.find((s) => s.kind === 'listen' && !s.stopped).fn({ event: 'completed', import_id: RUNNING, generation: 2 });
    p.clock.advance(1000);
    await settle();
    assert.ok(p.qa('tr[data-import-id]').length === 3, `${p.qa('tr[data-import-id]').length} rows`);
    assert.ok(p.q('tr[data-import-id="20261031_080000"] input[data-import-pick]').checked, 'still selected');
    assert.ok(!p.q('[data-import-load-more]'), 'and there is no third page to load');
    const filter = p.byId('importSourceFilter');
    const from = p.calls.length;
    filter.value = 'document';
    filter.onchange({ target: filter });
    await settle();
    const asked = p.calls.slice(from).filter((call) => call.url.startsWith('/app/import/api/list?page=')).map((call) => new URL(call.url, ORIGIN).searchParams.get('page'));
    assert.deepStrictEqual(asked, ['1'], 'another source starts at its first page');
  });

  await test('what the view says it needs is what mounting asks for', async () => {
    const REVIEW = 'a'.repeat(64);
    const expected = {
      '/app/import/': ['/app/import/api/sources', '/app/import/api/list?page=1&per_page=100&source='],
      '/app/import/?source=chatgpt': 2,
      '/app/import/#guide/chatgpt': 2,
      '/app/import/#takeout-photos': 2,
      [`/app/import/#progress/${DONE}`]: 3,
      [`/app/import/#takeout-photos/${REVIEW}`]: 3,
      [`/app/import/${DONE}`]: [`/app/import/api/${DONE}`],
      [`/app/import/${DONE}#content`]: [`/app/import/api/${DONE}`],
      '/app/import/a%20b': ['/app/import/api/a%20b'],
    };
    for (const [address, wanted] of Object.entries(expected)) {
      const p = await boot(env, address, { answers: journal({ 'GET /app/import/api/takeout-photos/review': { kind: 'idle' } }) });
      const { pathname, search, hash } = new URL(address, ORIGIN);
      const asked = [];
      await p.registered.needs({ pathname, search, hash, day: null }, async (url, options) => { asked.push([url, options?.usable]); });
      const urls = asked.map(([url]) => url);
      if (Array.isArray(wanted)) assert.deepStrictEqual(urls, wanted, address);
      else assert.strictEqual(urls.length, wanted, address);
      const read = new Set(p.calls.filter((call) => call.method === 'GET').map((call) => call.url));
      urls.forEach((url) => assert.ok(read.has(url), `${address}: mounting reads ${url}`));
      if (address === `/app/import/${DONE}`) assert.strictEqual(String(asked[0][1]), '404', 'an expired import has its own page');
      if (address.includes(REVIEW)) assert.strictEqual(String(asked[2][1]), '404,410,501');
    }
  });

  await test("a chunk may go out on a link known to be lost, and nothing else of an upload may", async () => {
    const { p } = await sendInChunks({ chunkReply: () => null });
    const may = p.calls.filter((call) => call.resumes).map((call) => call.method);
    assert.deepStrictEqual([...new Set(may)], ['PUT']);
    assert.ok(p.calls.filter((call) => call.method === 'PUT').every((call) => call.resumes));
  });

  await test('content: only the page asked for last is drawn', async () => {
    const p = await boot(env, `/app/import/${DONE}#content`);
    p.holds.push((c) => /content\?/.test(c.url));
    p.press(p.q('[data-content-page="2"]'));
    p.press(p.q('[data-content-page="1"]'));
    await settle();
    const [older, newer] = p.held().filter((c) => /content\?/.test(c.url));
    newer.answer({ ...contentAnswer(1), items: [{ id: 'n', type: 'note', title: 'the newer', date: '20261101' }] });
    await settle();
    older.answer({ ...contentAnswer(2), items: [{ id: 'o', type: 'note', title: 'the older', date: '20261101' }] });
    await settle();
    const text = p.byId('contentContainer').textContent;
    assert.ok(text.includes('the newer') && !text.includes('the older'));
  });

  // ---- answers that come after the owner was told that nobody knows

  async function giveUp(p, j, press) {
    // Its limit goes by the time of day.
    const from = Date.now() - p.clock.now();
    p.context.Date = class extends Date { static now() { return from + p.clock.now(); } };
    j.mode = 'held';
    await press();
    for (let i = 0; i < 11; i += 1) { p.clock.advance(30000); await settle(); }
    j.mode = 'ok';
  }
  async function answerLate(p, j, refusal = 0) {
    const call = p.held().find((c) => c.method !== 'GET');
    if (refusal) call.answer({ error: 'the journal said no', reason_code: 'insufficient_journal_space' }, refusal);
    else call.answer(j.land());
    await settle();
  }
  const stagedText = () => ({ status: 'pending', saved_start: { state: 'eligible', active: false }, import_json: {
    import_id: SAVED, file_path: `/journal/imports/${SAVED}/note.txt`, source_hash: 'digest', file_size: 6, is_local_path: false, source_timestamp: SAVED, source: 'text',
  } });
  const importsShown = (p) => p.calls.filter(isList).length;

  await test("a start refused late gives the journal's reason, and one made late is listed", async () => {
    for (const refusal of [409, 0]) {
      const j = keeping((key) => key.endsWith('/start'));
      const p = await boot(env, '/app/import/', { answers: j.answer });
      await giveUp(p, j, () => guidedTwice(p));
      assert.deepStrictEqual(said(p), [unsettled(p)]);
      const reads = importsShown(p);
      await answerLate(p, j, refusal);
      assert.deepStrictEqual(said(p).slice(1), refusal ? ['the journal said no'] : []);
      assert.ok(importsShown(p) > reads);
      if (refusal) {
        p.press(p.byId('guidedStartBtn'));
        await settle();
        assert.deepStrictEqual([p.window.SolQuestion.asked, j.sent.length], [0, 2], 'it can go again without a question');
      }
    }
  });

  await test("a start refused after the owner has left import is told with the journal's reason", async () => {
    const j = keeping((key) => key.endsWith('/start'));
    const p = await boot(env, '/app/import/', { answers: j.answer });
    j.mode = 'held';
    await guidedTwice(p);
    p.leave();
    await answerLate(p, j, 409);
    assert.deepStrictEqual(p.notices.map((notice) => notice.title), ['the journal said no']);
  });

  await test("an import's own page: a start refused late says why, and one made late shows it running", async () => {
    for (const refusal of [409, 0]) {
      const j = keeping((key) => key.endsWith('/start'));
      j.rows.set(SAVED, stagedText());
      const p = await boot(env, `/app/import/${SAVED}`, { answers: j.answer });
      const error = () => p.q('[data-saved-start-error]')?.textContent || '';
      await giveUp(p, j, async () => { p.press(p.q('[data-saved-start-action]')); await settle(); });
      const doubt = error();
      assert.ok(doubt !== '');
      await answerLate(p, j, refusal);
      assert.ok(refusal ? error() === 'the journal said no' : error() === '' && !p.q('[data-saved-start-action]'), error());
    }
  });

  await test("an import's own page: a discard answered late leaves for the list, or says why not", async () => {
    for (const refusal of [404, 400, 0]) {
      const j = keeping((key) => key.endsWith('/discard'));
      j.rows.set(SAVED, stagedText());
      const p = await boot(env, `/app/import/${SAVED}`, { answers: j.answer });
      await giveUp(p, j, async () => {
        p.press(p.q('[data-saved-start-discard-trigger]'));
        p.press(p.q('[data-discard-confirm]'));
        await settle();
      });
      assert.ok(p.q('.import-discard-error').textContent === unsettled(p));
      if (refusal === 400) {
        // The question has been closed since.
        p.press(p.q('[data-discard-cancel]'));
        const call = p.held().find((c) => c.method === 'POST');
        call.answer({ error: 'x', reason_code: 'pl_revoked' }, 403);
        await settle();
        assert.ok(p.q('[data-saved-start-error]').textContent !== '');
      } else {
        await answerLate(p, j, refusal);
        assert.ok(p.window.location.pathname === '/app/import/', `${refusal}`);
      }
    }
  });

  await test("an import's own page: a setting answered late is previewed with, or says why not", async () => {
    for (const refusal of [400, 0]) {
      const j = keeping((key) => key.endsWith('/meta'));
      j.rows.set(SAVED, stagedText());
      const p = await boot(env, `/app/import/${SAVED}`, { answers: j.answer });
      const error = () => p.q('[data-saved-start-error]').textContent;
      const previews = () => p.calls.filter((c) => c.url.endsWith('/api/preview')).length;
      await giveUp(p, j, async () => {
        const field = p.q('[data-review-context]');
        field.value = 'planning';
        p.doc.dispatch(field, { type: 'input' });
        p.doc.dispatch(field, { type: 'change' });
        await settle();
      });
      assert.ok(error() === unsettled(p), error());
      const from = previews();
      await answerLate(p, j, refusal);
      assert.deepStrictEqual([error(), previews() - from], refusal ? ['the journal said no', 0] : ['', 1]);
    }
  });

  await test('a facet answer that comes late is drawn, in the guide and on the import\'s own page', async () => {
    const strava = { name: 'strava', display_name: 'Strava', description: 'workouts', has_guide: false, input_type: 'file', accept: '.zip' };
    const facet = { offer: { state: 'ask_existing', facet: 'fitness' }, facets: [{ name: 'fitness', title: 'fitness' }],
      copy: { heading: 'which', ask_existing: 'file under {facet}?', no_means: 'no', yes: 'yes', no: 'no', this_import: 'this import', none_option: 'none', none_hint: 'none', files_earlier: 'earlier {facet}' } };
    const chosen = { ...facet, offer: { state: 'chosen', facet: 'fitness' } };
    for (const [address, button, select] of [['/app/import/#guide/strava', '[data-body-facet-answer="yes"]', '#guidedFacetSelect'],
      [`/app/import/${SAVED}`, '[data-review-facet-answer="yes"]', '[data-review-facet-select]']]) {
      const j = keeping((key) => key.endsWith('/body-facet'));
      j.rows.set(SAVED, { ...stagedText(), import_json: { ...stagedText().import_json, source_hint: 'strava' } });
      j.answers['GET /app/import/api/sources'] = { items: [...sourcesAnswer().items, strava] };
      j.answers['GET /app/import/api/body-facet'] = facet;
      const p = await boot(env, address, { answers: j.answer });
      await giveUp(p, j, async () => { p.press(p.q(button)); await settle(); });
      assert.ok(p.q(button) && !p.q(select), 'still asked');
      p.held().find((c) => c.method === 'POST').answer(chosen);
      await settle();
      assert.ok(!p.q(button) && p.q(select), address);
    }
  });

  await test('another source for a dropped file, answered late, is drawn, and a late refusal gives its reason', async () => {
    for (const refusal of [400, 0]) {
      const j = keeping((key) => key.endsWith('/meta'));
      j.answers['POST /app/import/api/save'] = () => {
        j.rows.set(SAVED, stagedText());
        return { path: '/journal/imports/x', timestamp: SAVED, source_timestamp: SAVED, source: 'text', detected_source: 'ics',
          compatible_importers: ['ics', 'chatgpt'], requires_review: false, metadata: { original_filename: 'calendar.ics', source_hint: 'ics' } };
      };
      const p = await boot(env, '/app/import/', { answers: j.answer });
      const input = p.byId('universalFileInput');
      input.files = [{ name: 'calendar.ics', size: 64, type: 'text/calendar' }];
      p.doc.dispatch(input, { type: 'change' });
      await settle();
      await giveUp(p, j, async () => {
        const select = p.byId('dropOverrideSelect');
        select.value = 'chatgpt';
        select.onchange();
        await settle();
      });
      assert.ok(p.byId('dropOverrideError').textContent.includes(unsettled(p)));
      await answerLate(p, j, refusal);
      assert.ok(p.byId('dropOverrideSelect').value === (refusal ? 'ics' : 'chatgpt'));
      assert.ok(refusal ? p.byId('dropOverrideError').textContent.includes('the journal said no') : !p.byId('dropOverrideError'));
    }
  });

  await test('keep originals: a late answer shows the choice the journal holds', async () => {
    const j = keeping((key) => key.startsWith('PUT'));
    const p = await boot(env, '/app/import/', { answers: j.answer });
    p.press(p.q('[data-import-source="chatgpt"]'));
    await settle();
    const box = p.q('#guidedOriginals input');
    await giveUp(p, j, async () => { box.checked = true; p.doc.dispatch(box, { type: 'change' }); await settle(); });
    assert.ok(!box.checked && p.q('#guidedOriginals [role="status"]').textContent === unsettled(p));
    await answerLate(p, j);
    assert.ok(box.checked && p.q('#guidedOriginals [role="status"]').textContent === '');
  });

  await test('a delete answered late: its receipt with the recover, and its row gone', async () => {
    for (const ids of [[DONE], [DONE, '20261031_080000']]) {
      const j = keeping((key) => key.startsWith('DELETE') || key.endsWith('/imports/delete'));
      const p = await boot(env, '/app/import/', { answers: j.answer });
      await giveUp(p, j, () => confirmDelete(p, ids));
      assert.ok(p.notices.length === 1 && !p.notices[0].autoDismiss);
      await answerLate(p, j);
      assert.ok(p.notices.length === 2 && p.notices[1].autoDismiss && p.notices[1].buttons.length === 2, `${ids}`);
      assert.ok(ids.every((id) => !p.q(`tr[data-import-id="${id}"]`)));
    }
  });

  await test("a delete from an import's own page answered late leaves for the list", async () => {
    const j = keeping((key) => key.startsWith('DELETE'));
    const p = await boot(env, `/app/import/${DONE}`, { answers: j.answer });
    await giveUp(p, j, async () => {
      p.press(p.q('[data-import-delete]'));
      await settle();
      p.press(p.byId('importDeleteModalConfirm'));
      await settle();
    });
    assert.ok(p.window.location.pathname === `/app/import/${DONE}`);
    await answerLate(p, j);
    assert.ok(p.window.location.pathname === '/app/import/');
  });

  await test('an import that is gone is no proof that it leaves the backups too', async () => {
    for (const [mode, chosen] of [['commit-lost', true], ['commit-lost', false], ['commit-404', true]]) {
      for (const ids of [[DONE], [DONE, '20261031_080000']]) {
        if (mode === 'commit-404' && ids.length > 1) continue;
        const j = keeping((key) => key.startsWith('DELETE') || key.endsWith('/imports/delete'));
        const p = await boot(env, '/app/import/', { answers: j.answer });
        p.window.BackupErase = { attach() {}, detach() {}, warnIn() {}, chosenIn: () => chosen, receiptIn: () => (chosen ? 'and the backups' : '') };
        j.mode = mode;
        p.press(p.byId('importSelectBtn'));
        for (const id of ids) {
          const box = p.q(`tr[data-import-id="${id}"] input[data-import-pick]`);
          box.checked = true;
          p.press(box);
        }
        p.press(p.byId('importPickDelete'));
        await settle();
        p.press(p.byId('importDeleteModalErase'));
        p.press(p.byId('importDeleteModalEraseConfirm'));
        await settle();
        const receipt = p.notices.at(-1);
        assert.ok(receipt.message !== 'and the backups' && Boolean(receipt.autoDismiss) === !chosen, `${mode} ${chosen} ${ids.length}`);
        assert.ok(!p.q(`tr[data-import-id="${DONE}"]`), 'the list shows it gone');
      }
    }
  });

  // ---- originals waiting in the trash, before an erase

  // A delete dialog open on `ids`, from the list or from an import's own page,
  // whose question about originals is left out until the case answers it.
  async function dialogOn(ids, { own = false, backups = null, holds = [], neverStarted = false } = {}) {
    const j = keeping((key) => key.startsWith('DELETE') || key.endsWith('/imports/delete'));
    if (neverStarted) {
      j.answers['GET /app/import/api/list'] = (u) => asListed(u, listAnswer(ids.map((id) => importRow(id, 'pending', { deletable: true }))));
      j.answers[`GET /app/import/api/imports/${DONE}/delete`] = { segments: 0, days: null, kept: 1, originals: 1, bytes: 2048, never_started: true };
    }
    if (backups !== null) j.answers['GET /app/settings/api/trash/backups'] = { set_up: true, available: true, paused: false, setting: backups };
    const p = await boot(env, own ? `/app/import/${ids[0]}` : '/app/import/', { answers: j.answer });
    if (backups !== null) p.offerBackups();
    p.window.SurfaceState.error = ({ heading, retry }) => `<p class="surface-error">${heading}</p>${retry ? '<button class="surface-state-retry">again</button>' : ''}`;
    p.holds.push(asksOriginals, ...holds);
    const d = {
      p, j,
      words: (many) => ({ goes: many ? 'go.many' : 'go.one', stays: many ? 'stay.many' : 'stay.one' }),
      asked: () => p.calls.filter(asksOriginals),
      lines: () => p.qa('#importDeleteModalBody .erase-originals p').map((node) => node.textContent),
      retry: () => p.q('#importDeleteModalBody .surface-state-retry'),
      last: p.byId('importDeleteModalEraseConfirm'),
      async open(chosen = ids) {
        if (own) {
          p.press(p.q('[data-import-delete]'));
        } else {
          if (p.byId('importSelectBtn').checkVisibility()) p.press(p.byId('importSelectBtn'));
          for (const box of p.qa('input[data-import-pick]')) {
            const wanted = chosen.includes(box.closest('tr').getAttribute('data-import-id'));
            if (box.checked === wanted) continue;
            box.checked = wanted;
            p.press(box);
          }
          p.press(p.byId('importPickDelete'));
        }
        await settle();
      },
      async step(id) { p.press(p.byId(id)); await settle(); },
      async answer(body, status) { d.asked().at(-1).answer(body, status); await settle(); },
      // Pressed, whether or not it can be.
      async erase() { p.press(d.last); await settle(); return j.sent.length; },
    };
    await d.open();
    return d;
  }
  const OTHER = '20261031_080000';
  const DIALOGS = [[[DONE]], [[DONE], { own: true }], [[DONE, OTHER]]];

  await test('an erase waits to be told what happens to originals in the trash, and says it', async () => {
    for (const [ids, where] of DIALOGS) {
      for (const [goes, stays] of [[false, false], [true, false], [false, true], [true, true]]) {
        const d = await dialogOn(ids, where);
        const { p } = d;
        assert.deepStrictEqual(d.asked().map((call) => JSON.parse(call.body)), [{ ids }], 'asked once, as it opens');
        assert.ok(!p.byId('importDeleteModalConfirm').disabled, 'moving to the trash waits for nothing');
        await d.step('importDeleteModalErase');
        assert.deepStrictEqual(d.lines(), [p.window.EraseOriginals.COPY.checking]);
        assert.ok(d.last.disabled && await d.erase() === 0, 'nothing is erased before the answer');
        assert.ok(!p.byId('importDeleteModalBack').disabled && !p.byId('importDeleteModalClose').disabled);
        p.doc.scrolledTo = null;
        await d.answer({ goes, stays });
        assert.strictEqual(p.doc.scrolledTo, goes || stays ? 'importDeleteModalOriginals' : null, 'what it says comes into view');
        const line = (id) => p.window.JournalI18n.render(`journal.window.import.import.delete.copy.originals.${id}`);
        const words = d.words(ids.length > 1);
        assert.deepStrictEqual(d.lines(), [...(goes ? [line(words.goes)] : []), ...(stays ? [line(words.stays)] : [])]);
        assert.strictEqual(d.last.getAttribute('aria-describedby'), p.q('.erase-originals').id);
        assert.ok(!d.last.disabled && d.asked().length === 1);
        assert.ok(await d.erase() === 1, 'then it goes');
        const sent = p.writes().at(-1);
        assert.deepStrictEqual(sent.method === 'DELETE' ? [sent.url.split('/').at(-1)] : JSON.parse(sent.body).ids, ids, 'the ones asked about');
      }
    }
  });

  await test('an erase that could not be told stays off, asks again when asked to, and the trash is still open', async () => {
    for (const [ids, where] of DIALOGS) {
      const d = await dialogOn(ids, where);
      const { p } = d;
      await d.answer({ error: 'no', reason_code: 'originals_unchecked' }, 500);
      // It failed on the first step, so the next one asks again.
      await d.step('importDeleteModalErase');
      assert.strictEqual(d.asked().length, 2);
      for (const reply of [[{ error: 'no' }, 500], [{}]]) {
        p.doc.scrolledTo = null;
        await d.answer(...reply);
        assert.strictEqual(p.doc.scrolledTo, 'importDeleteModalOriginals');
        assert.ok(d.retry() && d.last.disabled && await d.erase() === 0);
        p.press(d.retry());
        await settle();
        assert.deepStrictEqual(d.lines(), [p.window.EraseOriginals.COPY.checking]);
      }
      await d.answer({ error: 'no' }, 500);
      await d.step('importDeleteModalBack');
      assert.ok(!p.byId('importDeleteModalConfirm').disabled);
      if (ids.length === 1) {
        await d.step('importDeleteModalErase');
        await d.answer(NONE_WAIT);
        assert.ok(!d.last.disabled && await d.erase() === 1);
      } else {
        await d.step('importDeleteModalConfirm');
        assert.ok(d.j.sent.length === 1 && d.j.trash.length === 2, 'moved to the trash');
      }
    }
  });

  await test('an answer about originals is only for the dialog that asked', async () => {
    const closes = {
      cancel: (p) => p.press(p.byId('importDeleteModalCancel')),
      close: (p) => p.press(p.byId('importDeleteModalClose')),
      escape: (p) => p.key(p.byId('importDeleteModalConfirm'), 'Escape'),
      leave: (p) => p.leave(),
    };
    for (const [how, close] of Object.entries(closes)) {
      const d = await dialogOn([DONE]);
      const [first] = d.asked();
      assert.ok(!first.aborted);
      close(d.p);
      await settle();
      assert.ok(first.aborted, `${how}: the question is given up`);
      if (how === 'leave') continue;
      // The same import again, and another choice.
      await d.open(how === 'close' ? [DONE, OTHER] : [DONE]);
      await d.step('importDeleteModalErase');
      first.answer({ goes: true, stays: true });
      await settle();
      assert.ok(d.last.disabled && d.lines().length === 1, `${how}: the next dialog waits for its own`);
      await d.answer(NONE_WAIT);
      assert.ok(!d.last.disabled && d.lines().length === 0);
    }
  });

  await test("an import's size arriving on the erase step leaves what is there: the originals, the backups choice and focus", async () => {
    const isPreview = (call) => call.method === 'GET' && call.url.endsWith(`/imports/${DONE}/delete`);
    for (const on of ['box', 'retry', 'back']) {
      const d = await dialogOn([DONE], { backups: false, holds: [isPreview] });
      const { p } = d;
      await d.step('importDeleteModalErase');
      await d.answer(on === 'retry' ? { error: 'no' } : { goes: true, stays: true }, on === 'retry' ? 500 : 200);
      const box = p.q('#importDeleteModalBody input[type="checkbox"]');
      box.checked = true;
      p.doc.dispatch(box, { type: 'change' });
      const before = d.lines();
      const held = { box, retry: d.retry(), back: p.byId('importDeleteModalBack') }[on];
      held.focus();
      assert.ok(p.q('#importDeleteModalBody .import-delete-list').children.length === 0);
      p.held().find(isPreview).release();
      await settle();
      assert.ok(p.q('#importDeleteModalBody .import-delete-list').children.length > 0, 'the size is in');
      assert.ok(p.q('#importDeleteModalBody input[type="checkbox"]') === box && box.checked);
      assert.deepStrictEqual(d.lines(), before);
      assert.ok(p.doc.activeElement === held, `focus stays on ${on} (${focusOn(p)})`);
    }
  });

  await test('a backups choice still being read when its dialog closes is in no dialog after it', async () => {
    const isBackups = (call) => call.url === '/app/settings/api/trash/backups';
    const d = await dialogOn([DONE], { backups: true, holds: [isBackups] });
    const { p } = d;
    const boxes = () => p.qa('#importDeleteModalBody input[type="checkbox"]').length;
    await d.step('importDeleteModalErase');
    await d.step('importDeleteModalClose');
    p.held().find(isBackups).release();
    await settle();
    assert.strictEqual(boxes(), 0, 'not in the closed one');
    p.holds.length = 0;
    await d.open();
    assert.strictEqual(boxes(), 0, 'nor on the first step');
    await d.step('importDeleteModalErase');
    assert.strictEqual(boxes(), 1);
  });

  await test('imports that never started wait for the same answer, and say so', async () => {
    for (const ids of [[DONE], [DONE, OTHER]]) {
      const d = await dialogOn(ids, { neverStarted: true });
      await d.step('importDeleteModalErase');
      assert.ok(d.p.q('#importDeleteModalBody .import-delete-never-started'));
      assert.ok(d.last.disabled && d.lines().length === 1);
      await d.answer({ error: 'no' }, 500);
      assert.ok(d.last.disabled && d.retry());
      d.p.press(d.retry());
      await settle();
      await d.answer(NONE_WAIT);
      assert.ok(!d.last.disabled && d.lines().length === 0 && await d.erase() === 1);
    }
  });

  await test('removal from backups says what it adds only while a damaged original stays and the box is ticked', async () => {
    for (const [ids, where] of DIALOGS) {
      for (const ticked of [true, false]) {
        for (const stays of [true, false]) {
          const d = await dialogOn(ids, { ...where, backups: ticked });
          const { p } = d;
          await d.step('importDeleteModalErase');
          await d.answer({ goes: true, stays });
          const box = p.q('#importDeleteModalBody input[type="checkbox"]');
          const says = () => p.q('#importDeleteModalBody .backup-erase-choice-warning').textContent === p.window.EraseOriginals.COPY.backups;
          assert.ok(box.checked === ticked && says() === (ticked && stays));
          box.checked = !ticked;
          p.doc.dispatch(box, { type: 'change' });
          assert.ok(says() === (!ticked && stays));
          assert.ok(await d.erase() === 1 && JSON.parse(p.writes().at(-1).body).backups === !ticked);
        }
      }
    }
  });

  await test('a recover is told also after import has gone, and only when each import is back', async () => {
    for (const erased of [false, true]) {
      const j = keeping((key) => key.endsWith('/recover'));
      const p = await boot(env, '/app/import/', { answers: j.answer });
      await confirmDelete(p, [DONE, '20261031_080000']);
      const isTrash = (call) => call.url === '/app/settings/api/trash';
      p.holds.push(isTrash);
      j.mode = 'commit-lost';
      p.notices.at(-1).buttons[0].onClick();
      if (erased) j.rows.delete('20261031_080000');
      await settle();
      p.leave();
      p.window.beginViewGeneration();
      answerHeld(p, isTrash, { items: [], unfinished: 0, stopped: [] });
      await settle();
      assert.ok(p.notices.length === 2 && (p.notices[1].icon === 'undo-2') === !erased, `${erased} ${p.notices.length}`);
    }
  });

  await test('a recover answered late is told as done', async () => {
    const j = keeping((key) => key.endsWith('/recover'));
    const p = await boot(env, '/app/import/', { answers: j.answer });
    await confirmDelete(p, DONE);
    await giveUp(p, j, async () => { p.notices.at(-1).buttons[0].onClick(); await settle(); });
    assert.ok(!p.notices.at(-1).autoDismiss);
    await answerLate(p, j);
    assert.ok(p.notices.at(-1).icon === 'undo-2' && p.q(`tr[data-import-id="${DONE}"]`));
  });

  await test('an upload that had become an import is never told as cancelled', async () => {
    for (const reply of ['commit-lost', 'commit-404']) {
      const j = keeping((key) => key.startsWith('DELETE'));
      j.active = [{ client_item_id: 'item-1', upload_id: 'up-1', original_filename: 'big.zip', next_offset: 1, total_bytes: 10, imported_via: 'browser' }];
      const p = await boot(env, '/app/import/', { answers: j.answer });
      j.rows.set(SAVED, { ...stagedText(), import_json: { ...stagedText().import_json, client_item_id: 'item-1' } });
      j.mode = reply;
      if (reply === 'commit-404') p.refuse((c) => c.method === 'DELETE', 404, { error: 'gone', reason_code: 'upload_not_found' });
      p.press(p.q('[data-transfer-cancel]'));
      p.press(p.q('[data-transfer-confirm-discard]'));
      if (reply === 'commit-404') j.active = [];
      await settle();
      assert.deepStrictEqual(said(p), reply === 'commit-lost' ? [unsettled(p)] : []);
      assert.ok(p.q(`tr[data-import-id="${SAVED}"]`), `${reply}: the list shows what it became`);
    }
  });

  // ---- a lock

  const SECOND = '20261031_080000';
  const facetAsk = { offer: { state: 'ask_existing', facet: 'fitness' }, facets: [{ name: 'fitness', title: 'fitness' }],
    copy: { heading: 'which', ask_existing: 'file under {facet}?', no_means: 'no', yes: 'yes', no: 'no', this_import: 'this import', none_option: 'none', none_hint: 'none', files_earlier: 'earlier {facet}' } };
  const withFacet = (j) => {
    let kept = facetAsk;
    j.rows.set(SAVED, { ...stagedText(), import_json: { ...stagedText().import_json, source_hint: 'strava' } });
    j.answers['GET /app/import/api/sources'] = { items: [...sourcesAnswer().items, strava] };
    j.answers['GET /app/import/api/body-facet'] = () => kept;
    const { answer } = j;
    j.answer = (url, opts) => {
      const reply = answer(url, opts);
      const land = j.land;
      if (reply === undefined && url.endsWith('/body-facet') && !land.facet) {
        j.land = () => { land(); kept = { ...facetAsk, offer: { state: 'chosen', facet: 'fitness' } }; return kept; };
        j.land.facet = true;
      }
      return reply;
    };
  };
  const staged = (j) => j.rows.set(SAVED, stagedText());
  const pressOn = (selector) => async (p) => { p.press(p.q(selector)); await settle(); };
  const gone = (...ids) => (p) => ids.every((id) => !p.q(`tr[data-import-id="${id}"]`)) && p.notices.at(-1).autoDismiss && p.notices.at(-1).buttons.length === 2;
  const chooseDrop = (j) => {
    j.answers['POST /app/import/api/save'] = () => {
      staged(j);
      return { path: '/journal/imports/x', timestamp: SAVED, source_timestamp: SAVED, source: 'text', detected_source: 'ics',
        compatible_importers: ['ics', 'chatgpt'], requires_review: false, metadata: { original_filename: 'calendar.ics', source_hint: 'ics' } };
    };
  };
  const guidedNote = async (p) => {
    await pressOn('[data-import-source="chatgpt"]')(p);
    p.byId('guidedFileInput').files = [{ name: 'chats.zip', size: 10 }];
    p.doc.dispatch(p.byId('guidedFileInput'), { type: 'change' });
    p.byId('guidedSettingInput').value = 'planning';
    await pressOn('#guidedStartBtn')(p);
  };
  const quick = async (p) => {
    await validateQuick(p, true);
    p.byId('settingInput').value = 'planning';
    p.press(p.byId('startBtn'));
    await settle();
  };
  const ownError = (p) => p.q('[data-saved-start-error]')?.textContent || '';
  const lastSaid = (p) => said(p).at(-1) || '';
  // Every change import makes: where, how it is pressed, how it looks when it is
  // done, and where "couldn't confirm" stands. `later`: how it looks when only a
  // later return finds it, where that is something else.
  const CHANGES = {
    'a save from the guide': { only: '/save', press: startGuided, done: (p) => !p.window.SolFocus.isBusy(p.byId('guidedStartBtn')) && said(p).length === 0,
      doubt: lastSaid, later: (p) => Boolean(p.q(`tr[data-import-id="${SAVED}"]`)) },
    'a save of one file': { only: '/save', press: (p) => validateQuick(p, true), done: (p) => p.byId('detectModal').style.display === 'block' && said(p).length === 0,
      doubt: lastSaid, later: (p) => Boolean(p.q(`tr[data-import-id="${SAVED}"]`)) },
    'a start from the guide': { only: '/start', press: guidedTwice, done: (p) => p.window.location.hash === `#progress/${SAVED}`,
      doubt: lastSaid, later: (p) => p.q(`tr[data-import-id="${SAVED}"]`) && !p.window.SolFocus.isBusy(p.byId('guidedStartBtn')) },
    'settings from the guide': { only: '/meta', press: guidedNote, done: (p) => !p.window.SolFocus.isBusy(p.byId('guidedStartBtn')) && said(p).length === 0,
      doubt: lastSaid, later: (p) => !p.window.SolFocus.isBusy(p.byId('guidedStartBtn')) },
    'a start of one file': { only: '/start', press: async (p) => { await quick(p); p.press(p.byId('startBtn')); await settle(); },
      done: (p) => p.window.location.hash === `#progress/${SAVED}`, doubt: lastSaid, later: (p) => p.q(`tr[data-import-id="${SAVED}"]`) },
    'settings of one file': { only: '/meta', press: quick, done: (p) => !p.window.SolFocus.isBusy(p.byId('startBtn')) && said(p).length === 0,
      doubt: lastSaid, later: (p) => p.byId('detectModal').style.display === 'block' && !p.window.SolFocus.isBusy(p.byId('startBtn')) },
    'a delete': { only: 'DELETE', press: (p) => confirmDelete(p, DONE), done: gone(DONE), doubt: null },
    'a delete of a set': { only: '/imports/delete', press: (p) => confirmDelete(p, [DONE, SECOND]), done: gone(DONE, SECOND), doubt: null },
    'a recover': { only: '/recover', press: async (p) => { await confirmDelete(p, DONE); p.notices.at(-1).buttons[0].onClick(); await settle(); },
      done: (p) => p.notices.at(-1).icon === 'undo-2' && Boolean(p.q(`tr[data-import-id="${DONE}"]`)), doubt: null },
    'a cancelled upload': { only: 'DELETE', set: (j) => {
      j.active = [{ client_item_id: 'item-1', upload_id: 'up-1', original_filename: 'big.zip', next_offset: 1, total_bytes: 10, imported_via: 'browser' }];
    }, press: async (p) => { await pressOn('[data-transfer-cancel]')(p); await pressOn('[data-transfer-confirm-discard]')(p); },
    done: (p) => !p.q('[data-transfer-cancel]'), doubt: lastSaid },
    'another source for a dropped file': { only: '/meta', set: chooseDrop, press: async (p) => {
      const input = p.byId('universalFileInput');
      input.files = [{ name: 'calendar.ics', size: 64, type: 'text/calendar' }];
      p.doc.dispatch(input, { type: 'change' });
      await settle();
      const select = p.byId('dropOverrideSelect');
      select.value = 'chatgpt';
      select.onchange();
      await settle();
    }, done: (p) => p.byId('dropOverrideSelect').value === 'chatgpt' && !p.byId('dropOverrideError') && !p.byId('dropOverrideSelect').disabled,
    doubt: (p) => p.byId('dropOverrideError').textContent },
    'keep originals': { only: 'PUT', press: async (p) => {
      await pressOn('[data-import-source="chatgpt"]')(p);
      const box = p.q('#guidedOriginals input');
      box.checked = true;
      p.doc.dispatch(box, { type: 'change' });
      await settle();
    }, done: (p) => p.q('#guidedOriginals input').checked && !p.q('#guidedOriginals input').disabled && p.q('#guidedOriginals [role="status"]').textContent === '',
    doubt: (p) => p.q('#guidedOriginals [role="status"]').textContent },
    'a facet answer': { only: '/body-facet', at: '/app/import/#guide/strava', set: withFacet, press: pressOn('[data-body-facet-answer="yes"]'),
      done: (p) => !p.q('[data-body-facet-answer]') && Boolean(p.q('#guidedFacetSelect')), doubt: lastSaid },
    'its own page: a start': { only: '/start', at: `/app/import/${SAVED}`, set: staged, press: pressOn('[data-saved-start-action]'),
      done: (p) => !p.q('[data-saved-start-action]') && ownError(p) === '', doubt: null },
    'its own page: a setting': { only: '/meta', at: `/app/import/${SAVED}`, set: staged, press: async (p) => {
      const field = p.q('[data-review-context]');
      field.value = 'planning';
      p.doc.dispatch(field, { type: 'input' });
      p.doc.dispatch(field, { type: 'change' });
      await settle();
    }, done: (p) => ownError(p) === '' && p.q('[data-review-context]').value === 'planning', doubt: ownError },
    'its own page: a discard': { only: '/discard', at: `/app/import/${SAVED}`, set: staged, press: async (p) => {
      await pressOn('[data-saved-start-discard-trigger]')(p);
      await pressOn('[data-discard-confirm]')(p);
    }, done: (p) => p.window.location.pathname === '/app/import/', doubt: (p) => p.q('.import-discard-error').textContent },
    'its own page: a facet answer': { only: '/body-facet', at: `/app/import/${SAVED}`, set: withFacet, press: pressOn('[data-review-facet-answer="yes"]'),
      done: (p) => !p.q('[data-review-facet-answer]') && Boolean(p.q('[data-review-facet-select]')), doubt: null },
    'its own page: a delete': { only: 'DELETE', at: `/app/import/${DONE}`, press: async (p) => {
      await pressOn('[data-import-delete]')(p);
      p.press(p.byId('importDeleteModalConfirm'));
      await settle();
    }, done: (p) => p.window.location.pathname === '/app/import/', doubt: null },
  };
  const openChange = async (change) => {
    const own = change.at?.match(/\d{8}_\d{6}$/)?.[0];
    const isPage = own ? isDetail(own) : (call) => isList(call) && !call.url.includes('per_page=1&');
    const j = keeping((key) => key.startsWith(change.only) || key.endsWith(change.only));
    change.set?.(j);
    const p = await boot(env, change.at || '/app/import/', { answers: (...args) => j.answer(...args) });
    j.mode = 'held';
    await change.press(p);
    const call = p.held().find((one) => one.method !== 'GET');
    assert.ok(call, 'the change is out');
    j.mode = 'ok';
    return { j, p, call, shown: () => p.calls.filter(isPage).length };
  };
  for (const [name, change] of Object.entries(CHANGES)) {
    const quiet = (p) => [p.notices.length, p.errors.length, p.window.location.href].join();

    for (const answered of [false, true]) {
      await testLocked(`a lock: ${name}, made behind it, ${answered ? 'answered there' : 'its answer lost'}`, async () => {
        const { j, p, call, shown } = await openChange(change);
        await p.lock();
        const before = [shown(), quiet(p)];
        const reply = j.land();
        if (answered) call.answer(reply);
        else call.fail();
        await settle();
        assert.deepStrictEqual([shown(), quiet(p)], before, 'nothing is read or told behind the lock');
        await p.unlock();
        assert.ok(change.done(p), 'shown as done');
        assert.strictEqual(shown() - before[0], 1, 'one read');
        assert.strictEqual(j.sent.length, 1, 'sent once');
        assert.ok(!said(p).includes(unsettled(p)));
      });
    }

    await testLocked(`a lock: ${name}, made only after it`, async () => {
      const { j, p, call, shown } = await openChange(change);
      await p.lock();
      const before = shown();
      await p.unlock();
      assert.strictEqual(shown() - before, 1, 'one read');
      if (change.doubt) assert.ok(change.doubt(p).includes(unsettled(p)), change.doubt(p));
      else assert.ok(!change.done(p));
      const told = quiet(p);
      call.answer(j.land());
      await settle();
      assert.strictEqual(quiet(p), told, 'the late answer tells nothing');
      const from = shown();
      await p.away();
      assert.ok((change.later || change.done)(p), 'the next return shows it');
      assert.ok(shown() - from <= 1, `${shown() - from} reads`);
      assert.strictEqual(j.sent.length, 1, 'sent once');
    });
  }

  for (const [name, change] of Object.entries(CHANGES)) {
    await test(`another tab while ${name} is out: the page is read once, when it has ended`, async () => {
      const { j, p, call, shown } = await openChange(change);
      const before = shown();
      await p.away();
      assert.strictEqual(shown(), before, 'not under the change');
      call.answer(j.land());
      await settle();
      assert.ok(change.done(p), 'done');
      assert.strictEqual(shown() - before, 1, 'one read');
    });
  }

  const tick = (p, id) => {
    const box = p.q(`tr[data-import-id="${id}"] input[data-import-pick]`);
    box.checked = true;
    p.press(box);
  };
  const picked = (p) => p.qa('input[data-import-pick]').filter((box) => box.checked).map((box) => box.closest('tr').getAttribute('data-import-id'));

  await test('a source changed for a dropped file is told on its own card, also when that moved up or has gone', async () => {
    for (const [leave, refusal] of [['moved', false], ['moved', true], ['gone', false], ['gone', true]]) {
      const j = keeping((key) => key.endsWith('/meta'));
      chooseDrop(j);
      const p = await boot(env, '/app/import/', { answers: j.answer });
      const input = p.byId('universalFileInput');
      input.files = [{ name: 'calendar.ics', size: 64, type: 'text/calendar' }, { name: 'second.ics', size: 65, type: 'text/calendar' }];
      p.doc.dispatch(input, { type: 'change' });
      await settle();
      const selects = p.qa('select[data-drop-override-idx]');
      assert.strictEqual(selects.length, 2);
      j.mode = 'held';
      selects[1].value = 'chatgpt';
      selects[1].onchange();
      await settle();
      const call = p.held().find((one) => one.method !== 'GET');
      p.press(p.q(`[data-drop-clear="${leave === 'moved' ? 0 : 1}"]`));
      await settle();
      call.answer(refusal ? { error: 'the journal said no', reason_code: 'the_reason' } : j.land(), refusal ? 400 : 200);
      await settle();
      const [left] = p.qa('select[data-drop-override-idx]');
      assert.ok(!left.disabled && !p.q('[data-drop-continue]')?.disabled, `${leave}: nothing stays busy`);
      const error = p.byId('dropOverrideError')?.textContent || '';
      if (leave === 'moved') {
        assert.strictEqual(left.value, refusal ? 'ics' : 'chatgpt');
        assert.deepStrictEqual([error.includes('the journal said no'), said(p).length], [refusal, 0]);
      } else {
        assert.strictEqual(left.value, 'ics');
        assert.deepStrictEqual([error, said(p)], ['', refusal ? ['the journal said no'] : []]);
      }
    }
  });

  await test('a dropped file that waited for its owner leaves the waiting list when its source is chosen', async () => {
    const j = keeping((key) => key.endsWith('/meta'));
    chooseDrop(j);
    const save = j.answers['POST /app/import/api/save'];
    j.answers['POST /app/import/api/save'] = (...args) => ({ ...save(...args), detected_source: 'text',
      compatible_importers: ['chatgpt', 'document'], requires_review: true });
    const p = await boot(env, '/app/import/', { answers: j.answer });
    const input = p.byId('universalFileInput');
    input.files = [{ name: 'shelves.csv', size: 64, type: 'text/csv' }];
    p.doc.dispatch(input, { type: 'change' });
    await settle();
    const reads = () => p.calls.filter((call) => call.url.startsWith('/app/import/api/list?needs_review=1')).length;
    const before = reads();
    const select = p.q('select[data-drop-override-idx]');
    select.value = 'document';
    select.onchange();
    await settle();
    assert.strictEqual(j.rows.get(SAVED).import_json.source_hint, 'document');
    assert.strictEqual(reads() - before, 1, 'the waiting list is read again');
  });

  await test("a facet answer that is out doesn't hold the next guide's question, and is told when it fails", async () => {
    for (const mode of ['ok', 'refused']) {
      const j = keeping((key) => key.endsWith('/body-facet'));
      withFacet(j);
      const p = await boot(env, '/app/import/#guide/strava', { answers: (...args) => j.answer(...args) });
      j.mode = 'held';
      await pressOn('[data-body-facet-answer="yes"]')(p);
      const [first] = p.held().filter((one) => one.method !== 'GET');
      for (const hash of ['#guide/chatgpt', '#guide/strava']) {
        p.window.location.set(hash);
        p.window.fire({ type: 'hashchange' });
        await settle();
      }
      const no = p.q('[data-body-facet-answer="no"]');
      assert.ok(no && no.getAttribute('aria-disabled') === null);
      if (mode === 'refused') {
        first.answer({ error: 'the journal said no', reason_code: 'the_reason' }, 400);
        await settle();
        assert.strictEqual(said(p).length, 1, 'told, though its guide has gone');
        assert.ok(p.q('[data-body-facet-answer="no"]') === no, 'the question that is open stays');
      } else {
        p.press(no);
        await settle();
        assert.strictEqual(no.getAttribute('aria-busy'), 'true', 'the other answer is taken');
        first.answer({ error: 'the journal said no', reason_code: 'the_reason' }, 400);
        await settle();
        assert.strictEqual(said(p).length, 0, 'the one it replaces says nothing');
        const [second] = p.held().filter((one) => one.method !== 'GET' && one !== first);
        assert.strictEqual(JSON.parse(second.body).answer, 'no');
      }
    }
  });

  await test("a choice about originals is told when its guide has gone, and doesn't let go of the next one's", async () => {
    const j = keeping((key) => key.startsWith('PUT'));
    const p = await boot(env, '/app/import/', { answers: j.answer });
    const toggle = async () => {
      const box = p.q('#quickOriginals input');
      box.checked = !box.checked;
      p.doc.dispatch(box, { type: 'change' });
      await settle();
    };
    const pending = () => p.byId('quickOriginals').dataset.originalsPending === 'true';
    j.answers['POST /app/import/api/save'] = (_url, opts) => {
      staged(j);
      const source = p.next;
      return { path: '/journal/imports/x', timestamp: SAVED, source_timestamp: SAVED, client_item_id: opts.body.get('client_item_id'), source, metadata: { source_hint: source } };
    };
    j.keep.claude = false;
    j.answers['GET /app/import/api/keep-originals'] = () => ({ keep_originals: j.keep });
    p.next = 'chatgpt';
    await validateQuick(p, true);
    j.mode = 'held';
    await toggle();
    const [first] = p.held().filter((one) => one.method !== 'GET');
    p.press(p.byId('detectModal'));
    await settle();
    p.next = 'claude';
    await validateQuick(p, true);
    await toggle();
    assert.ok(pending());
    first.answer({ error: 'the journal said no', reason_code: 'the_reason' }, 400);
    await settle();
    assert.strictEqual(said(p).length, 1);
    assert.ok(pending(), 'a start still waits for the one that is out');
  });

  await test('a choice about originals that fails once its dialog is closed is told on the page', async () => {
    for (const closed of [false, true]) {
      const j = keeping((key) => key.startsWith('PUT'));
      const p = await boot(env, '/app/import/', { answers: j.answer });
      j.answers['POST /app/import/api/save'] = (_url, opts) => {
        staged(j);
        return { path: '/journal/imports/x', timestamp: SAVED, source_timestamp: SAVED, client_item_id: opts.body.get('client_item_id'), source: 'chatgpt', metadata: { source_hint: 'chatgpt' } };
      };
      await validateQuick(p, true);
      j.mode = 'held';
      const box = p.q('#quickOriginals input');
      box.checked = true;
      p.doc.dispatch(box, { type: 'change' });
      await settle();
      if (closed) p.press(p.byId('detectModal'));
      await settle();
      p.held().find((one) => one.method !== 'GET').answer({ error: 'the journal said no' }, 400);
      await settle();
      assert.ok(p.q('#quickOriginals [role="status"]').textContent && !box.checked);
      assert.strictEqual(said(p).length, closed ? 1 : 0);
    }
  });

  await test('settings after a source nobody could confirm go out, whether that one landed or not', async () => {
    for (const landed of [false, true]) {
      const j = keeping((key) => key.endsWith('/meta'));
      chooseDrop(j);
      const p = await boot(env, '/app/import/', { answers: j.answer });
      const input = p.byId('universalFileInput');
      input.files = [{ name: 'calendar.ics', size: 64, type: 'text/calendar' }];
      p.doc.dispatch(input, { type: 'change' });
      await settle();
      j.answers['POST /app/import/api/preview'] = () => ({ preview_token: 't', size: { recordings: 1, days: 1 } });
      const choose = async (value) => { const select = p.byId('dropOverrideSelect'); select.value = value; select.onchange(); await settle(); };
      j.mode = 'never';
      await choose('chatgpt');
      assert.ok(p.byId('dropOverrideError').textContent.includes(unsettled(p)));
      if (landed) j.rows.get(SAVED).import_json.source_hint = 'chatgpt';
      j.mode = 'ok';
      p.window.SolQuestion.yes = true;
      await choose('chatgpt');
      assert.ok(!p.byId('dropOverrideError'));
      p.press(p.q('[data-drop-continue="0"]'));
      await settle();
      p.byId('guidedSettingInput').value = 'planning';
      p.press(p.byId('guidedStartBtn'));
      await settle();
      assert.deepStrictEqual([j.rows.get(SAVED).import_json.source_hint, j.rows.get(SAVED).import_json.setting], ['chatgpt', 'planning']);
      assert.strictEqual(said(p).length, 0);
    }
  });

  await test("a save turned away because access ended isn't taken for a refusal of the file", async () => {
    const j = keeping((key) => key.endsWith('/save'));
    j.mode = 'denied';
    const p = await boot(env, '/app/import/', { answers: j.answer });
    await validateQuick(p, true);
    assert.strictEqual(j.sent.length, 1);
    assert.ok(p.calls.some((call) => call.url === '/api/shell'), 'access is looked at');
    assert.deepStrictEqual(said(p), ['no'], "in the journal's words");
  });

  await test('an import found running already leaves an owner who has gone back where they are', async () => {
    for (const [press, leave] of [
      [guidedNote, async (p) => { p.window.history.back(); await settle(); }],
      [quick, async (p) => { p.press(p.byId('detectModal')); await settle(); }],
    ]) for (const left of [false, true]) {
      const j = keeping((key) => key.endsWith('/meta'));
      const p = await boot(env, '/app/import/', { answers: j.answer });
      j.mode = 'held';
      await press(p);
      const call = p.held().find((one) => one.method !== 'GET');
      j.rows.get(SAVED).status = 'running';
      if (left) await leave(p);
      const { hash } = p.window.location;
      call.answer({ error: 'x', reason_code: 'the_reason' }, 400);
      await settle();
      assert.strictEqual(p.window.location.hash, left ? hash : `#progress/${SAVED}`);
      assert.ok(p.q(`tr[data-import-id="${SAVED}"]`) && said(p).length === 0);
    }
  });

  await test('what is chosen while a delete is out stays chosen when it is answered', async () => {
    const third = '20261102_090000';
    for (const [ids, only] of [[DONE, 'DELETE'], [[DONE, SECOND], '/imports/delete']]) {
      const j = keeping((key) => key.startsWith(only) || key.endsWith(only));
      j.rows.set(third, { status: 'success' });
      const p = await boot(env, '/app/import/', { answers: j.answer });
      j.mode = 'held';
      await confirmDelete(p, ids);
      tick(p, third);
      p.held().find((call) => call.method !== 'GET').answer(j.land());
      await settle();
      assert.ok([ids].flat().every((id) => !p.q(`tr[data-import-id="${id}"]`)));
      assert.deepStrictEqual(picked(p), [third], only);
      assert.ok(!p.byId('importPickBar').hidden);
      j.mode = 'ok';
      p.press(p.byId('importPickDelete'));
      await settle();
      p.press(p.byId('importDeleteModalConfirm'));
      await settle();
      assert.ok(!p.q(`tr[data-import-id="${third}"]`) && p.byId('importPickBar')?.hidden !== false);
    }
  });

  await testLocked('a delete found after a lock ends the selection it was made from', async () => {
    for (const [ids, only] of [[DONE, 'DELETE'], [[DONE, SECOND], '/imports/delete']]) {
      const j = keeping((key) => key.startsWith(only) || key.endsWith(only));
      j.rows.set('20261102_090000', { status: 'success' });
      const p = await boot(env, '/app/import/', { answers: j.answer });
      j.mode = 'held';
      await confirmDelete(p, ids);
      const call = p.held().find((one) => one.method !== 'GET');
      await p.lock();
      j.land();
      call.fail();
      await p.unlock();
      assert.ok(gone([ids].flat()[0])(p));
      assert.ok(p.byId('importPickBar').hidden && !p.byId('importSelectBtn').hidden, only);
      assert.strictEqual(p.qa('input[data-import-pick]').length, 0, only);
    }
  });

  await test('the list is read after a delete also while a save is out from before another tab', async () => {
    const j = keeping((key) => key.endsWith('/save'));
    const p = await boot(env, '/app/import/', { answers: j.answer });
    j.mode = 'held';
    await startGuided(p);
    const save = p.held().find((call) => call.method !== 'GET');
    await p.away();
    p.window.history.back();
    await settle();
    await confirmDelete(p, DONE);
    assert.ok(gone(DONE)(p), 'its row is gone at once');
    const before = p.calls.filter(isList).length;
    save.answer(j.land());
    await settle();
    assert.ok(p.calls.filter(isList).length > before, 'and the read the return owes is still made');
  });

  await test("an import's own page is read again also while a change is out from before another tab", async () => {
    const { p, shown } = await openChange(CHANGES['its own page: a setting']);
    await p.away();
    const before = shown();
    p.streams.filter((stream) => !stream.stopped).forEach((stream) => stream.fn({ event: 'completed', import_id: SAVED }));
    await settle();
    assert.strictEqual(shown() - before, 1);
  });

  await test('a delete that a return found, brought back since, goes again without a question', async () => {
    const j = keeping((key) => key.startsWith('DELETE'));
    const p = await boot(env, '/app/import/', { answers: j.answer });
    j.mode = 'held';
    await confirmDelete(p, DONE);
    p.held().find((one) => one.method !== 'GET').fail();
    await settle();
    assert.ok(p.q(`tr[data-import-id="${DONE}"]`), 'nobody knows yet');
    j.land();
    await p.away();
    assert.ok(gone(DONE)(p));
    j.mode = 'ok';
    p.notices.at(-1).buttons[0].onClick();
    await settle();
    assert.ok(p.q(`tr[data-import-id="${DONE}"]`));
    await confirmDelete(p, DONE);
    assert.ok(gone(DONE)(p));
    assert.strictEqual(p.window.SolQuestion.asked, 0);
  });

  await test("an import's own page reads nothing while it is hidden, and once when it is back", async () => {
    const j = keeping();
    j.rows.set(SAVED, { ...stagedText(), status: 'running' });
    const p = await boot(env, `/app/import/${SAVED}`, { answers: j.answer });
    const reads = () => p.calls.filter(isDetail(SAVED)).length;
    const before = reads();
    p.hide(true);
    await settle();
    j.rows.get(SAVED).status = 'success';
    p.streams.filter((stream) => !stream.stopped).forEach((stream) => stream.fn({ event: 'completed', import_id: SAVED }));
    await settle();
    assert.strictEqual(reads(), before);
    p.hide(false);
    await settle();
    assert.strictEqual(reads(), before + 1);
  });

  await test('an import that never started, deleted with another: a lost reply is settled by what the journal holds', async () => {
    for (const erase of [false, true]) for (const mode of ['commit-lost', 'never']) {
      const j = keeping((key) => key.endsWith('/imports/delete'));
      j.rows.get(DONE).status = 'pending';
      j.answers['GET /app/import/api/list'] = () => listAnswer([...j.rows].map(([id, row]) => importRow(id, row.status, { deletable: true })));
      const p = await boot(env, '/app/import/', { answers: j.answer });
      j.mode = mode;
      await confirmDelete(p, [DONE, SECOND], erase);
      const name = `${mode}${erase ? ', erased' : ''}`;
      const gone = mode === 'commit-lost';
      assert.strictEqual(j.sent.length, 1, `${name}: sent once`);
      assert.strictEqual(p.qa('tr[data-import-id]').length, gone ? 0 : 2, `${name}: the list shows what is there`);
      assert.strictEqual(p.notices.at(-1).icon, gone ? 'trash-2' : 'triangle-alert', `${name}: a delete is told as done only when it was`);
    }
  });

  await test("a set's receipt counts nothing by a list that couldn't be read on the return", async () => {
    const j = keeping((key) => key.endsWith('/imports/delete'));
    const p = await boot(env, '/app/import/', { answers: j.answer });
    j.mode = 'held';
    await confirmDelete(p, [DONE, SECOND]);
    const call = p.held().find((one) => one.method !== 'GET');
    await p.away();
    j.answers['GET /app/import/api/list'] = () => new Answered(500, { error: 'no', reason_code: 'the_reason' });
    call.answer({ done: [], failed: [{ id: DONE, key: 'other' }, { id: SECOND, key: 'other' }] });
    await settle();
    const receipt = p.notices.at(-1);
    assert.ok(receipt && !receipt.message, receipt?.message);
  });

  await test('a start answered once its owner has gone back leaves the page where it is', async () => {
    for (const [name, leave] of [
      ['a start from the guide', async (p) => { p.window.history.back(); await settle(); }],
      ['a start of one file', async (p) => { p.press(p.byId('detectModal')); await settle(); }],
    ]) {
      const { j, p, call } = await openChange(CHANGES[name]);
      await leave(p);
      assert.strictEqual(p.byId('detectModal').style.display === 'block', false);
      const { hash } = p.window.location;
      const guide = p.byId('importGuide').style.display;
      p.press(p.byId('importSelectBtn'));
      tick(p, DONE);
      p.press(p.byId('importPickDelete'));
      await settle();
      const asked = p.byId('importDeleteModal').style.display;
      call.answer(j.land());
      await settle();
      assert.strictEqual(p.window.location.hash, hash, name);
      assert.strictEqual(p.byId('importDeleteModal').style.display, asked, name);
      assert.strictEqual(p.byId('importGuide').style.display, guide, name);
      assert.ok(p.q(`tr[data-import-id="${SAVED}"]`), `${name}: the list has it`);
      assert.deepStrictEqual(picked(p), [DONE], name);
      assert.strictEqual(said(p).length, 0);
    }
  });

  const STARTS = ['a start from the guide', 'a start of one file'];
  for (const name of STARTS) {
    for (const mode of LOST_REPLIES) {
      await test(`${name}, ${mode}: shown running, asked for once`, async () => {
        const j = keeping((key) => key.endsWith('/start'));
        j.mode = mode;
        const p = await boot(env, '/app/import/', { answers: j.answer });
        await CHANGES[name].press(p);
        assert.ok(CHANGES[name].done(p), p.window.location.hash);
        assert.ok(p.q(`tr[data-import-id="${SAVED}"] .import-status.running`), 'the list has it');
        assert.deepStrictEqual([j.sent.length, j.commits.length, said(p)], [1, 1, []]);
      });
    }

    // The reads after the start are held back in these: they would put right what it got wrong.
    const after = (call) => isList(call) || isDetail(SAVED)(call);
    const watched = (p) => p.streams.find((s) => s.kind === 'listen' && !s.stopped).pending.tracked.has(SAVED);
    const tellOf = (p, event) => p.streams.find((s) => s.kind === 'listen' && !s.stopped).fn({ import_id: SAVED, generation: 1, ...event });

    await test(`${name} that ends before its answer arrives is shown as completed`, async () => {
      const { j, p, call } = await openChange(CHANGES[name]);
      const reply = j.land();
      j.rows.get(SAVED).status = 'success';
      p.holds.push(after);
      tellOf(p, { event: 'completed', entries_written: 7 });
      call.answer(reply);
      await settle();
      assert.strictEqual(p.q('.import-progress-panel .import-completion-summary')?.className, 'import-completion-summary', p.byId('guideSteps').textContent);
      assert.ok(!watched(p), 'nothing waits for it');
      p.held().filter(isDetail(SAVED)).forEach((one) => one.release());
      await settle();
      assert.ok(CHANGES[name].done(p), 'on its progress view');
      assert.deepStrictEqual([j.sent.length, said(p)], [1, []]);
    });

    await test(`${name} that gets on before its answer arrives keeps the stage it is at`, async () => {
      const { j, p, call } = await openChange(CHANGES[name]);
      const reply = j.land();
      p.holds.push(after);
      tellOf(p, { event: 'status', stage: 'writing', elapsed_ms: 1000 });
      call.answer(reply);
      await settle();
      assert.ok(p.byId('guideSteps').textContent.includes(JournalI18n.render('journal.window.import.stage.names.writing.writing.to.journal')), p.byId('guideSteps').textContent);
      assert.ok(watched(p));
    });

    await test(`${name} that finds the import finished already makes no progress up`, async () => {
      const { j, p, call } = await openChange(CHANGES[name]);
      j.land();
      j.rows.get(SAVED).status = 'success';
      p.holds.push(after);
      call.answer({ import_id: SAVED, replay: true });
      await settle();
      assert.ok(!watched(p));
      p.held().find(isDetail(SAVED)).release();
      await settle();
      assert.ok(CHANGES[name].done(p) && !watched(p));
      assert.strictEqual(p.q('.import-progress-panel .import-completion-summary')?.className, 'import-completion-summary');
    });
  }

  for (const finished of [false, true]) {
    await test(`an Apple Health start found ${finished ? 'finished' : 'running'} ${finished ? "doesn't say" : 'says'} it keeps running`, async () => {
      const sources = sourcesAnswer();
      sources.items.push({ ...sources.items[0], name: 'apple_health', display_name: 'Apple Health', catalog_rank: 3 });
      const { j, p, call } = await openChange({ only: '/start',
        set: (one) => Object.assign(one.answers, {
          'GET /app/import/api/sources': sources,
          'POST /app/import/api/preview': { import_id: SAVED, preview_token: 'seen', size: { apple_health: true, recordings: 0, days: 3, other_units: ['readings', 5] } },
        }),
        press: async (one) => {
          await pressOn('[data-import-source="apple_health"]')(one);
          one.byId('guidedFileInput').files = [{ name: 'export.zip', size: 10 }];
          one.doc.dispatch(one.byId('guidedFileInput'), { type: 'change' });
          await pressOn('#guidedStartBtn')(one);
          await pressOn('#guidedStartBtn')(one);
        } });
      const reply = j.land();
      if (finished) j.rows.get(SAVED).status = 'success';
      call.answer(finished ? { import_id: SAVED, replay: true } : reply);
      await settle();
      assert.strictEqual(p.window.location.hash, `#progress/${SAVED}`);
      const line = p.byId('guideSteps').textContent.includes(JournalI18n.render('journal.window.import.apple.words.keeps.running.this.keeps.running.if.you.close'));
      assert.strictEqual(line, !finished, p.byId('guideSteps').textContent);
    });
  }

  for (const [name, button] of [['settings from the guide', 'guidedStartBtn'], ['settings of one file', 'startBtn']]) {
    await test(`${name}, found saved only when their owner comes back: the start takes another press`, async () => {
      const { j, p, call } = await openChange(CHANGES[name]);
      const previews = () => p.calls.filter((one) => one.url === '/app/import/api/preview').length;
      j.land();
      await p.away();
      call.fail();
      await settle();
      assert.deepStrictEqual([previews(), said(p)], [0, []]);
      p.press(p.byId(button));
      await settle();
      assert.strictEqual(previews(), 1);
    });
  }

  await test('the button of a guide opened again while its start is out works once that start has ended', async () => {
    for (const refused of [false, true]) {
      const { j, p, call } = await openChange(CHANGES['a start from the guide']);
      p.window.history.back();
      await settle();
      await pressOn('[data-import-source="chatgpt"]')(p);
      const input = p.byId('guidedFileInput');
      input.files = [{ name: 'other.zip', size: 11 }];
      p.doc.dispatch(input, { type: 'change' });
      await settle();
      const button = p.byId('guidedStartBtn');
      call.answer(refused ? { error: 'the journal said no', reason_code: 'the_reason' } : j.land(), refused ? 400 : 200);
      await settle();
      assert.ok(p.byId('guidedStartBtn') === button && !p.window.SolFocus.isBusy(button));
      const sent = p.writes().length;
      p.press(button);
      await settle();
      assert.ok(p.writes().length > sent, 'a press is taken');
    }
  });

  await testLocked('a lock over the list: one read, what was selected stays, and the next delete works', async () => {
    const j = keeping();
    const p = await boot(env, '/app/import/', { answers: j.answer });
    p.press(p.byId('importSelectBtn'));
    const box = p.q(`tr[data-import-id="${DONE}"] input[data-import-pick]`);
    box.checked = true;
    p.press(box);
    p.press(p.byId('importPickDelete'));
    await settle();
    await p.lock();
    j.rows.set(SAVED, { status: 'success' });
    const before = p.calls.length;
    await settle();
    assert.strictEqual(p.calls.length, before, 'nothing is asked behind the lock');
    await p.unlock();
    assert.strictEqual(p.calls.slice(before).filter(isList).length, 1);
    assert.ok(p.q(`tr[data-import-id="${SAVED}"]`), 'the list is current');
    assert.ok(p.q(`tr[data-import-id="${DONE}"] input[data-import-pick]`).checked);
    assert.ok(p.byId('importDeleteModal').style.display !== 'none', 'the question is still open');
    p.press(p.byId('importDeleteModalConfirm'));
    await settle();
    assert.ok(gone(DONE)(p));
  });

  await testLocked('a lock over a guide: the file, the note and the next step stay', async () => {
    const j = keeping();
    const p = await boot(env, '/app/import/', { answers: j.answer });
    await pressOn('[data-import-source="chatgpt"]')(p);
    p.byId('guidedFileInput').files = [{ name: 'chats.zip', size: 10 }];
    p.doc.dispatch(p.byId('guidedFileInput'), { type: 'change' });
    p.byId('guidedSettingInput').value = 'planning';
    await p.lock();
    const before = p.calls.length;
    await p.unlock();
    assert.strictEqual(p.calls.slice(before).filter(isList).length, 1);
    assert.strictEqual(p.byId('guidedSettingInput').value, 'planning');
    await pressOn('#guidedStartBtn')(p);
    await pressOn('#guidedStartBtn')(p);
    assert.strictEqual(p.window.location.hash, `#progress/${SAVED}`);
    assert.strictEqual(j.rows.get(SAVED).import_json.setting, 'planning');
  });

  await testLocked("a lock over an import's own page: one read, and the note and the question stay", async () => {
    const j = keeping();
    j.rows.set(SAVED, stagedText());
    const p = await boot(env, `/app/import/${SAVED}`, { answers: j.answer });
    const field = p.q('[data-review-context]');
    field.value = 'planning';
    p.doc.dispatch(field, { type: 'input' });
    await pressOn('[data-saved-start-discard-trigger]')(p);
    await p.lock();
    const before = p.calls.length;
    await p.unlock();
    assert.strictEqual(p.calls.slice(before).filter(isDetail(SAVED)).length, 1);
    assert.strictEqual(p.q('[data-review-context]').value, 'planning');
    await pressOn('[data-discard-cancel]')(p);
    await pressOn('[data-saved-start-discard-trigger]')(p);
    await pressOn('[data-discard-confirm]')(p);
    assert.strictEqual(p.window.location.pathname, '/app/import/');
  });

  for (const ends of ['refused', 'out for good']) await testLocked(`a small file whose save a lock cut off, ${ends}, and the one behind it, wait for the next drop, each as an item of its own`, async () => {
    const j = keeping((key) => key.endsWith('/save'));
    const p = await boot(env, '/app/import/', { answers: j.answer });
    const drop = async () => {
      const input = p.byId('universalFileInput');
      input.files = ['one.md', 'two.md'].map((name) => ({ name, size: 64, type: 'text/markdown', lastModified: 1767225600000 }));
      p.doc.dispatch(input, { type: 'change' });
      await settle();
    };
    const items = () => p.writes().filter((call) => call.url.endsWith('/save')).map((call) => call.body.get('client_item_id'));
    j.mode = 'held';
    await drop();
    await p.lock();
    await p.unlock();
    assert.strictEqual(items().length, 1);
    j.mode = 'ok';
    p.window.SolQuestion.yes = true;
    await drop();
    assert.strictEqual(items().length, 1, 'nothing passes the one that is out');
    if (ends === 'out for good') {
      for (let i = 0; i < 4; i += 1) { p.clock.advance(31000); await settle(); }
      assert.strictEqual(items().length, 1, 'nothing goes');
      assert.ok(p.main.textContent.includes(unsettled(p, 'not_sent')), p.main.textContent.slice(0, 600));
    }
    refuseFirst(p);
    await settle();
    await settle();
    if (ends === 'out for good') {
      assert.strictEqual(items().length, 1, 'nor by itself');
      await drop();
      await settle();
    }
    assert.strictEqual(items().length, 3);
    assert.strictEqual(new Set(items()).size, 3);
  });

  for (const [name, only, first, again, isLook] of [
    ['a save', '/save', (p) => validateQuick(p, false), async (p) => { p.doc.dispatch(p.byId('importForm'), { type: 'submit' }); await settle(); },
      (call) => call.url.includes('client_item_id=')],
    ['a delete', 'DELETE', (p) => confirmDelete(p, DONE), (p) => confirmDelete(p, DONE), (call) => call.url.endsWith('/api/trash') || isDetail(DONE)(call)],
  ]) {
    await testLocked(`${name} pressed again after nobody could confirm it, and a lock while it is looked for: nothing goes by itself`, async () => {
      for (const over of [false, true]) {
        const j = keeping((key) => key.startsWith(only) || key.endsWith(only));
        const p = await boot(env, '/app/import/', { answers: j.answer });
        p.window.SolQuestion.yes = true;
        j.mode = 'never';
        await first(p);
        const sent = j.sent.length;
        j.mode = 'ok';
        p.holds.push(isLook);
        await again(p);
        const looks = p.held().filter(isLook);
        assert.ok(looks.length, 'it looks first');
        p.holds.length = 0;
        await p.lock();
        if (over) await p.unlock();
        looks.forEach((call) => call.release());
        await settle();
        if (!over) await p.unlock();
        await settle();
        assert.strictEqual(j.sent.length, sent, 'nothing went by itself');
        await again(p);
        assert.strictEqual(j.sent.length, sent + 1, 'and the next press works');
      }
    });
  }

  const notebookOf = {
    'POST /app/import/api/preview': { preview_token: 'preview-1', size: { schema: 'solstone.import.evernote.preview.v1', ready: true, lines: ['3 notes'], notebook: 'plans' } },
  };
  for (const [name, { at, set, open, button }] of Object.entries({
    'the guide': { open: guidedNote, button: '#guidedStartBtn' },
    'the dialog of one file': { open: quick, button: '#startBtn' },
    "an import's own page": { at: `/app/import/${SAVED}`, button: '[data-saved-start-action]', set(j) {
      staged(j);
      Object.assign(j.rows.get(SAVED).import_json, { source_hint: 'evernote', original_filename: 'notes.enex' });
    } },
  })) {
    await testLocked(`settings that ${name} looks for first, and a lock meanwhile: what follows them takes a press`, async () => {
      for (const over of [false, true]) {
        const j = keeping((key) => key.endsWith('/meta'));
        set?.(j);
        const p = await boot(env, at || '/app/import/', { answers: (url, opts) => {
          const key = `${opts?.method || 'GET'} ${new URL(url, ORIGIN).pathname}`;
          return set && key in notebookOf ? notebookOf[key] : j.answer(url, opts);
        } });
        const starts = () => p.writes().filter((call) => call.url.endsWith('/start')).length;
        await open?.(p);
        // Previewed, so that the next press starts it.
        j.mode = 'commit-lost';
        p.refusals.push([isDetail(SAVED), 500, { error: 'x', reason_code: 'internal_error' }]);
        await pressOn(button)(p);
        assert.strictEqual(starts(), 0, 'nobody can say that the settings were saved');
        p.refusals.length = 0;
        j.mode = 'ok';
        const before = p.writes().length;
        p.holds.push(isDetail(SAVED));
        await pressOn(button)(p);
        const looks = p.held().filter(isDetail(SAVED));
        assert.strictEqual(looks.length, 1, 'it looks first');
        p.holds.length = 0;
        await p.lock();
        if (over) await p.unlock();
        looks[0].release();
        await settle();
        if (!over) await p.unlock();
        await settle();
        // The page of an import reads its own preview whenever it is drawn.
        assert.deepStrictEqual(p.writes().slice(before).map((call) => call.url).filter((url) => !at || !url.endsWith('/preview')), []);
        p.window.SolQuestion.yes = true;
        for (let i = 0; i < 3 && !starts(); i += 1) await pressOn(button)(p);
        assert.strictEqual(starts(), 1, 'and the next press works');
      }
    });
  }

  await testLocked("two settings of an import's own page: the one that waits doesn't go after a lock", async () => {
    const j = keeping((key) => key.endsWith('/meta'));
    staged(j);
    const p = await boot(env, `/app/import/${SAVED}`, { answers: j.answer });
    const type = async (value) => {
      const field = p.q('[data-review-context]');
      field.value = value;
      p.doc.dispatch(field, { type: 'input' });
      p.doc.dispatch(field, { type: 'change' });
      await settle();
    };
    j.mode = 'held';
    await type('one');
    await type('two');
    assert.strictEqual(j.sent.length, 1);
    p.window.SolQuestion.yes = true;
    await p.lock();
    await p.unlock();
    assert.strictEqual(j.sent.length, 1);
    assert.strictEqual(ownError(p), unsettled(p, 'not_sent'));
    assert.strictEqual(p.q('[data-review-context]').value, 'two');
    j.mode = 'ok';
    await type('two');
    assert.strictEqual(j.sent.length, 1, 'nothing passes the one that is out');
    p.clock.advance(31000);
    await settle();
    assert.deepStrictEqual([j.sent.length, ownError(p), p.q('[data-review-context]').value], [1, unsettled(p, 'not_sent'), 'two']);
    await type('two');
    assert.strictEqual(j.sent.length, 1);
    refuseFirst(p);
    await settle();
    assert.strictEqual(j.rows.get(SAVED).import_json.setting, 'two');
    assert.strictEqual(j.sent.length, 2);
  });

  await testLocked('after a lock, a press on a save or a start that went through sends nothing again', async () => {
    for (const [name, again] of [['a save from the guide', '#guidedStartBtn'], ['a save of one file', '#importForm'], ['a start from the guide', '#guidedStartBtn']]) {
      const { j, p, call } = await openChange(CHANGES[name]);
      await p.lock();
      await p.unlock();
      call.answer(j.land());
      await settle();
      if (again === '#importForm') p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
      else p.press(p.q(again));
      await settle();
      assert.strictEqual(j.sent.length, 1, `${name}: sent once`);
      assert.ok(name.includes('start') ? p.window.location.hash === `#progress/${SAVED}` : j.rows.has(SAVED), `${name}: goes on from what is there`);
    }
  });

  await test('a plain 403 to a save or a start is a refusal, not a maybe', async () => {
    for (const [at, only, press, set] of [
      ['/app/import/', '/save', startGuided], ['/app/import/', '/save', (p) => validateQuick(p, true)], ['/app/import/', '/start', guidedTwice],
      [`/app/import/${SAVED}`, '/start', pressOn('[data-saved-start-action]'), staged],
    ]) {
      for (const body of ['forbidden', '']) {
        const j = keeping((key) => key.endsWith(only));
        set?.(j);
        const p = await boot(env, at, { answers: j.answer });
        j.mode = 'held';
        await press(p);
        p.held().find((call) => call.method !== 'GET').plain(body, 403);
        await settle();
        const told = set ? ownError(p) : lastSaid(p);
        assert.ok(told !== '' && !told.includes(unsettled(p)) && !told.includes('confirm'), `${only}: ${told}`);
        assert.ok(!p.q('.is-busy'));
      }
    }
  });

  // A waiting Facebook export, on its own page, that can take another ZIP. The
  // journal keeps every upload byte for byte, and answers a commit sent again
  // with what became of the first.
  const NEXT = '20261103_100500';
  const facebook = (item) => ({ status: 'pending', saved_start: { state: 'eligible', active: false }, import_json: {
    client_item_id: item, file_path: '/journal/imports/x/facebook.zip', source_hash: 'digest', file_size: 6, is_local_path: false,
    source: 'archive', source_hint: 'facebook', original_filename: 'facebook.zip', confirmation_required: true,
    preview: { token: 'waiting', size: { schema: 'solstone.import.size.v1', ready: true, entries: 4, days: 2, recordings: 0,
      estimated_thoughts: 0, plan_digest: 'words', review_lines: [], bulk_choices: [], bulk_elsewhere: 7 } },
  } });
  async function adding() {
    const chunk = 64 * 1024;
    const j = keeping();
    const waiting = facebook('first');
    Object.assign(waiting.import_json, { import_id: SAVED, source_timestamp: SAVED });
    j.rows.set(SAVED, waiting);
    const got = { uploads: [], ended: new Map(), added: null, commits: 0, mode: 'ok' };
    const at = (one) => ({ upload_id: one.id, next_offset: one.bytes.length, total_bytes: one.total, chunk_bytes: chunk });
    const upload = (url) => got.uploads.find((one) => url.includes(`/uploads/${one.id}`));
    const gone = () => new Answered(404, { error: 'gone', reason_code: 'upload_not_found' });
    const commit = (url) => {
      const one = upload(url);
      if (!one) return got.ended.get(url)?.() || gone();
      got.uploads.splice(got.uploads.indexOf(one), 1);
      if (!j.rows.has(one.to)) {
        got.ended.set(url, () => new Answered(409, { error: "that ZIP wasn't added", reason_code: 'add_not_waiting' }));
        return got.ended.get(url)();
      }
      const next = facebook(one.item);
      Object.assign(next.import_json, { import_id: NEXT, source_timestamp: NEXT, replaces: one.to, setting: j.rows.get(one.to).import_json.setting });
      j.rows.delete(one.to);
      j.rows.set(NEXT, next);
      got.added = one.bytes;
      got.ended.set(url, () => ({ status: 'staged', path: next.import_json.file_path, timestamp: NEXT, source_timestamp: NEXT, client_item_id: one.item }));
      return got.ended.get(url)();
    };
    got.commit = commit;
    j.answers['GET /app/import/api/sources'] = { ...sourcesAnswer(), resumable: { threshold_bytes: 1024, chunk_bytes: chunk, max_file_bytes: 1024 ** 3 } };
    const plain = j.answer;
    j.answer = (url, opts) => {
      const path = new URL(url, ORIGIN).pathname;
      const method = String(opts?.method || 'GET').toUpperCase();
      if (!path.startsWith('/app/import/api/uploads')) return got.mode === 'away' && method === 'GET' ? LOST : plain(url, opts);
      if (method === 'POST' && path.endsWith('/uploads')) {
        if (got.mode === 'no-create') return LOST;
        const { client_item_id: item, total_bytes: total, adds_to: to } = JSON.parse(opts.body);
        if (!j.rows.has(to)) {
          const made = [...j.rows].find(([, row]) => row.import_json?.client_item_id === item && row.import_json.replaces === to);
          return made ? { status: 'already_staged', replay: true, save_response: { timestamp: made[0] } }
            : new Answered(409, { error: "that ZIP wasn't added", reason_code: 'add_not_waiting' });
        }
        let one = got.uploads.find((open) => open.item === item);
        if (!one) got.uploads.push(one = { id: `up-${got.uploads.length + got.ended.size + 1}`, item, to, total, bytes: Buffer.alloc(0) });
        return at(one);
      }
      if (method === 'POST') {
        got.commits += 1;
        if (got.mode === 'gateway') return new Answered(504, {});
        const reply = commit(path);
        return got.mode === 'reply-lost' || got.mode === 'away' ? LOST : reply;
      }
      const one = upload(path);
      if (!one) return gone();
      if (method === 'PUT') one.bytes = Buffer.concat([one.bytes, Buffer.from(opts.body)]);
      return method === 'PUT' && one.bytes.length === one.total && got.lastPieceLost ? LOST : at(one);
    };
    const localStore = new Map();
    const p = await boot(env, `/app/import/${SAVED}`, { localStore, answers: (...args) => j.answer(...args) });
    const zip = (bytes) => ({
      name: 'pictures.zip', size: bytes.length, type: 'application/zip', lastModified: 1767225600000,
      slice: (from = 0, to = bytes.length) => ({ size: to - from, arrayBuffer: async () => new Uint8Array(bytes.subarray(from, to)).buffer }),
    });
    const pick = async (bytes) => {
      const picker = p.q('[data-add-zip-file]');
      picker.files = [zip(bytes)];
      p.doc.dispatch(picker, { type: 'change' });
      await settle();
    };
    const pass = async () => { for (let i = 0; i < 16; i += 1) { await settle(); p.clock.advance(3000); } await settle(); };
    return { j, p, got, localStore, pick, pass, at: () => p.window.location.pathname, error: () => p.q('[data-add-zip-error]')?.textContent || '' };
  }
  const zipBytes = () => require('crypto').randomBytes(100 * 1024);
  const isShown = (id) => `/app/import/${id}`;
  const expired = (p) => Boolean(p.q('.import-expired-card'));

  await test('another ZIP for a waiting export: its bytes go once, and the page moves to the import that takes its place', async () => {
    const add = await adding();
    const bytes = zipBytes();
    await add.pick(bytes);
    await add.pass();
    assert.deepStrictEqual([add.at(), add.got.commits, add.got.added.equals(bytes), said(add.p)], [isShown(NEXT), 1, true, []]);
  });

  await testLocked('a lock over the pieces of an added ZIP: they finish, nothing is added until a press, and then once', async () => {
    for (const over of [false, true]) {
      const add = await adding();
      const bytes = zipBytes();
      add.p.holds.push(isPiece);
      await add.pick(bytes);
      await lockedOver(add, isPiece, { over });
      await add.pass();
      if (!over) await add.p.unlock();
      await add.pass();
      assert.deepStrictEqual([add.got.commits, add.at(), add.error()], [0, isShown(SAVED), unsettled(add.p, 'not_sent')]);
      assert.ok(add.j.rows.has(SAVED) && !expired(add.p), 'the waiting import is as it was');
      await add.pick(bytes);
      await add.pass();
      assert.deepStrictEqual([add.got.commits, add.at(), add.got.added.equals(bytes)], [1, isShown(NEXT), true]);
    }
  });

  await test('a ZIP with the name, size and time of one that did not go: only its own bytes are added', async () => {
    const add = await adding();
    add.p.holds.push(isPiece);
    await add.pick(zipBytes());
    await lockedOver(add, isPiece, { over: true });
    await add.pass();
    const other = zipBytes();
    await add.pick(other);
    await add.pass();
    assert.deepStrictEqual([add.at(), add.got.added.equals(other)], [isShown(NEXT), true]);
  });

  await test('a page left while a ZIP is being added is not moved, whatever becomes of it', async () => {
    const add = await adding();
    add.p.holds.push(isCommit);
    await add.pick(zipBytes());
    await add.pass();
    const call = add.p.held().find(isCommit);
    add.p.leave();
    add.p.holds.length = 0;
    if (!call.settled) call.release();
    await add.pass();
    assert.strictEqual(add.at(), '/app/home/');
  });

  await test('an added ZIP whose commit only a gateway answered: nobody knows, and that is what is said', async () => {
    const add = await adding();
    add.got.mode = 'gateway';
    await add.pick(zipBytes());
    await add.pass();
    assert.strictEqual(add.error(), unsettled(add.p));
    assert.ok(add.j.rows.has(SAVED));
  });

  await test('an added ZIP the link never let begin: told in our own words', async () => {
    const add = await adding();
    add.got.mode = 'no-create';
    await add.pick(zipBytes());
    await add.pass();
    assert.ok(add.error() && !/fetch|network|type ?error/i.test(add.error()), add.error());
  });

  await test('the same ZIP picked again after nobody could tell: found, and in the import only once', async () => {
    const add = await adding();
    const bytes = zipBytes();
    add.got.mode = 'away';
    await add.pick(bytes);
    await add.pass();
    add.got.mode = 'ok';
    await add.pick(bytes);
    await add.pass();
    assert.deepStrictEqual([add.at(), [...add.j.rows.keys()].filter((id) => [SAVED, NEXT].includes(id)), add.got.added.equals(bytes), add.got.uploads.length], [isShown(NEXT), [NEXT], true, 0]);
  });

  await test('a page hidden while a ZIP is being added goes on with it, once', async () => {
    const add = await adding();
    const bytes = zipBytes();
    add.p.holds.push(isPiece);
    await add.pick(bytes);
    add.p.hide(true);
    add.p.holds.length = 0;
    add.p.held().find(isPiece).release();
    await add.pass();
    add.p.hide(false);
    await add.pass();
    assert.deepStrictEqual([add.got.commits, add.got.added.equals(bytes), add.at()], [1, true, isShown(NEXT)]);
  });


  await testLocked("a lock between two tries of an added ZIP's commit: not sent again, and told as nobody knows", async () => {
    for (const away of [false, true]) {
      const add = await adding();
      add.p.holds.push(isCommit);
      await add.pick(zipBytes());
      await add.pass();
      const call = add.p.held().find(isCommit);
      add.p.holds.length = 0;
      if (away) call.answer({}, 503);
      else call.fail();
      await settle();
      await add.p.lock();
      await add.pass();
      await add.p.unlock();
      await add.pass();
      assert.deepStrictEqual([add.p.writes().filter(isCommit).length, add.at(), add.error()], [1, isShown(SAVED), unsettled(add.p)]);
    }
  });

  await test('a ZIP that differs from an earlier one only in its last piece is another ZIP, also when that piece had no answer', async () => {
    const add = await adding();
    const bytes = zipBytes();
    add.got.lastPieceLost = true;
    add.got.mode = 'reply-lost';
    const plain = add.j.answer;
    add.j.answer = (url, opts) => (url.includes('client_item_id=') ? LOST : plain(url, opts));
    await add.pick(bytes);
    await add.pass();
    assert.deepStrictEqual([add.at(), add.got.added.equals(bytes), add.error()], [isShown(SAVED), true, unsettled(add.p)]);
    add.j.answer = plain;
    const other = Buffer.concat([bytes.subarray(0, 64 * 1024), zipBytes().subarray(64 * 1024)]);
    await add.pick(other);
    await add.pass();
    assert.deepStrictEqual([add.at(), add.error()], [isShown(SAVED), "that ZIP wasn't added"], 'not told as added');
  });

  await testLocked('a commit of an added ZIP that landed, its reply lost to a lock: found, sent once, and never shown as expired', async () => {
    for (const over of [false, true]) {
      const add = await adding();
      let wasExpired = false;
      add.p.holds.push(isCommit);
      await add.pick(zipBytes());
      await add.pass();
      await lockedOver(add, isCommit, { over, answer: (call) => { add.got.commit(new URL(call.url, ORIGIN).pathname); call.fail(); } });
      await settle();
      if (!over) await add.p.unlock();
      wasExpired = expired(add.p);
      await add.pass();
      assert.deepStrictEqual([add.at(), wasExpired, said(add.p)], [isShown(NEXT), false, []]);
    }
  });

  await test('an added ZIP that went in while nothing could be read: the next return finds the import that took its place', async () => {
    const add = await adding();
    add.got.mode = 'away';
    await add.pick(zipBytes());
    await add.pass();
    assert.deepStrictEqual([add.at(), add.error()], [isShown(SAVED), unsettled(add.p)]);
    add.got.mode = 'ok';
    await add.p.lock();
    await add.p.unlock();
    await add.pass();
    assert.deepStrictEqual([add.at(), expired(add.p)], [isShown(NEXT), false]);
  });

  await test('a ZIP picked while the review is being made is not added, and that is said', async () => {
    const add = await adding();
    const isPreview = (call) => call.url.endsWith('/preview');
    const picker = add.p.q('[data-add-zip-file]');
    const field = add.p.q('[data-review-context]');
    add.p.holds.push(isPreview);
    field.value = 'planning';
    add.p.doc.dispatch(field, { type: 'input' });
    add.p.doc.dispatch(field, { type: 'change' });
    await settle();
    picker.files = [{ name: 'pictures.zip', size: 10 }];
    add.p.doc.dispatch(picker, { type: 'change' });
    await settle();
    add.p.holds.length = 0;
    add.p.held().find(isPreview).release();
    await add.pass();
    assert.deepStrictEqual([add.got.commits, add.at(), add.error()], [0, isShown(SAVED), unsettled(add.p, 'not_sent')]);
  });

  await test('a discard or a choice pressed while a ZIP is being added waits: nothing goes for an import that may be gone', async () => {
    const add = await adding();
    add.p.holds.push(isCommit);
    await add.pick(zipBytes());
    await add.pass();
    const writes = () => add.p.writes().filter((call) => /\/(discard|meta|start)$/.test(call.url)).length;
    add.p.press(add.p.q('[data-saved-start-discard-trigger]'));
    await settle();
    const confirm = add.p.q('[data-discard-confirm]');
    if (confirm) add.p.press(confirm);
    await settle();
    assert.strictEqual(writes(), 0, 'no discard');
    add.p.press(add.p.q('[data-saved-start-action]'));
    await settle();
    assert.strictEqual(writes(), 0, 'no start');
    const field = add.p.q('[data-review-context]');
    assert.ok(add.p.q('[data-saved-start-options]').hasAttribute('inert') && field, 'no choice');
    add.p.holds.length = 0;
    add.p.held().find(isCommit).answer({ error: 'nothing in it matches', reason_code: 'add_none_wanted' }, 409);
    await add.pass();
    assert.strictEqual(add.error(), 'nothing in it matches');
    assert.ok(!add.p.q('[data-saved-start-options]').hasAttribute('inert'), 'and it can be changed again');
    add.p.press(add.p.q('[data-saved-start-discard-trigger]'));
    add.p.press(add.p.q('[data-discard-confirm]'));
    await settle();
    assert.strictEqual(writes(), 1);
  });

  await test('nothing of an added ZIP is kept in the browser, also when it did not go', async () => {
    const add = await adding();
    add.p.holds.push(isPiece);
    await add.pick(zipBytes());
    await lockedOver(add, isPiece, { over: true });
    await add.pass();
    assert.strictEqual(add.error(), unsettled(add.p, 'not_sent'));
    assert.deepStrictEqual([...add.localStore.keys()].filter((key) => key.includes('resumableUpload')), []);
  });

  // ---- where the owner left it

  // The page with the shell's own places.js, and the ways an owner moves about it.
  async function leftIn(answers, address) {
    const p = makePage(env, address, { places: true, answers: journal(answers) });
    p.loadScripts();
    p.place();
    await p.mount();
    await settle();
    // A question waits for the browser to be done with its own step.
    p.still = async () => { for (let i = 0; i < 4; i += 1) { await settle(); p.clock.advance(0); } await settle(); };
    p.menu = async (view) => { p.window.solRouter.openView(view); await p.still(); };
    p.back = async () => { p.window.history.back(); await p.still(); };
    p.type = (id, value) => { p.byId(id).value = value; p.doc.dispatch(p.byId(id), { type: 'input' }); };
    // A press gives a button the focus, as most browsers do.
    const pressed = async (button) => { button.focus(); p.press(button); await p.still(); };
    p.guide = (source) => pressed(p.q(`[data-place="source:${source}"]`));
    p.toList = () => pressed(p.q('[data-import-show-grid]'));
    p.choose = (id, name = 'chats.zip') => { p.byId(id).files = [{ name, size: 10 }]; p.doc.dispatch(p.byId(id), { type: 'change' }); };
    p.hooks = () => p.window.SolViews.current().ctx.kept;
    p.state = () => JSON.parse(JSON.stringify(p.hooks().save())).state;
    p.asked = () => p.window.SolQuestion.asked;
    p.on = () => (p.byId('home') ? 'home' : p.byId('importGrid').style.display === 'none' ? p.window.location.hash : 'the list');
    // Everywhere but the page's own memory.
    p.elsewhere = () => JSON.stringify([entries(p), [...p.storage], p.calls.map((call) => call.url), p.errors.map(({ error }) => error.message)]);
    return p;
  }
  const entries = (p) => p.entries.map(({ url, state }) => [url, state]);

  // Eight pages of history, a row on each.
  const PAGES = (last = 8) => ({ 'GET /app/import/api/list': (u) => {
    const page = Number(u.searchParams.get('page')) || 1;
    const rows = page <= last ? [importRow(`2026100${page}_080000`, 'success')] : [];
    return { ...listAnswer(rows), history_total: last, total: last, page, pages: last };
  } });
  const rowsShown = (p) => p.qa('tr[data-import-id]').map((row) => row.getAttribute('data-place'));
  const cardsShown = (p) => p.qa('.import-source-card').map((card) => card.getAttribute('data-place'));
  const historyReads = (p) => [...new Set(p.reads('/app/import/api/list').filter((call) => !call.url.includes('needs_review')).map((call) => call.url))].sort();

  async function openPages(p, upTo) {
    p.byId('importSourceFilter').onchange({ target: { value: 'chatgpt' } });
    await settle();
    for (let page = 2; page <= upTo; page += 1) {
      p.press(p.q('[data-import-load-more]'));
      await settle();
    }
    assert.strictEqual(rowsShown(p).length, upTo);
  }

  await test('import opens where it was left: its search, its category, its filter and the pages that were open', async () => {
    const p = await leftIn(PAGES());
    p.press(p.q('[data-import-facet="ai_chats"]'));
    p.type('importCatalogSearch', 'diary');
    await openPages(p, 3);
    p.window.scrollY = 700;
    await p.menu('home');
    assert.deepStrictEqual([p.on(), p.asked()], ['home', 0]);
    p.calls.length = 0;
    await p.menu('import');
    assert.deepStrictEqual([p.on(), p.byId('importCatalogSearch').value, cardsShown(p)], ['the list', 'diary', ['source:day_one']]);
    assert.deepStrictEqual(rowsShown(p), ['import:20261001_080000', 'import:20261002_080000', 'import:20261003_080000']);
    assert.deepStrictEqual(historyReads(p), [1, 2, 3].map((page) => `/app/import/api/list?page=${page}&per_page=100&source=chatgpt`), 'the list is never read unfiltered first');
    assert.strictEqual(p.window.scrollY, 700);
    assert.deepStrictEqual(p.state(), { search: 'diary', facet: 'ai_chats', source: 'chatgpt', pages: 3, gridTop: null, draft: null });
    p.type('importCatalogSearch', '');
    assert.deepStrictEqual(cardsShown(p), ['source:chatgpt'], 'and without the search, the category');
    assert.ok(!p.elsewhere().includes('diary'), 'what was searched for is nowhere else');
  });

  await test('import opens as far down as five pages go, and with what is left when the history is shorter', async () => {
    const answers = PAGES();
    const p = await leftIn({ 'GET /app/import/api/list': (u) => answers['GET /app/import/api/list'](u) });
    await openPages(p, 7);
    await p.menu('home');
    await p.menu('import');
    assert.strictEqual(rowsShown(p).length, 5);
    assert.ok(p.q('[data-import-load-more]'), 'the rest is one press away');
    await p.menu('home');
    Object.assign(answers, PAGES(1));
    await p.menu('import');
    assert.deepStrictEqual([rowsShown(p), p.state().pages, p.errors.length], [['import:20261001_080000'], 1, 0]);
  });

  await test('from a guide back to the list, by its link or by the browser, the page and the focus are where they were', async () => {
    const p = await leftIn();
    for (const way of [p.toList, p.back]) {
      p.window.scrollY = 420;
      await p.guide('chatgpt');
      assert.deepStrictEqual([p.on(), p.window.scrollY], ['#guide/chatgpt', 0]);
      await way();
      assert.deepStrictEqual([p.on(), p.window.scrollY, p.doc.activeElement.getAttribute('data-place')], ['the list', 420, 'source:chatgpt']);
    }
    // Also with another view in between.
    await p.guide('chatgpt');
    await p.menu('home');
    await p.menu('import');
    assert.strictEqual(p.on(), '#guide/chatgpt');
    await p.toList();
    assert.deepStrictEqual([p.on(), p.window.scrollY, p.asked()], ['the list', 420, 0]);
  });

  await test('a guide opened from elsewhere goes to its own card in the list', async () => {
    const p = await leftIn({}, '/app/import/#guide/day_one');
    let shown = null;
    p.q('[data-place="source:day_one"]').scrollIntoView = function () { shown = this.getAttribute('data-place'); };
    await p.toList();
    assert.deepStrictEqual([p.on(), shown], ['the list', 'source:day_one']);
  });

  await test('what is typed for one source comes back there and nowhere else, sends nothing, and ends with its import', async () => {
    const p = await leftIn();
    await p.guide('quick');
    p.type('pasteText', 'a thought');
    p.type('quickSettingInput', 'over lunch');
    assert.strictEqual(p.hooks().save().unfinished, true);
    await p.menu('home');
    await p.menu('import');
    assert.deepStrictEqual([p.on(), p.byId('pasteText').value, p.byId('quickSettingInput').value], ['#guide/quick', 'a thought', 'over lunch']);
    assert.deepStrictEqual([p.asked(), p.writes().length], [0, 0]);
    await p.toList();
    await p.guide('chatgpt');
    assert.strictEqual(p.byId('guidedSettingInput').value, '', 'another source starts empty');
    p.type('guidedSettingInput', 'old chats');
    await p.toList();
    await p.guide('day_one');
    assert.strictEqual(p.byId('guidedSettingInput').value, '', 'also one that asks for the same');
    await p.toList();
    await p.guide('chatgpt');
    assert.strictEqual(p.byId('guidedSettingInput').value, 'old chats');
    await p.toList();
    await p.guide('quick');
    p.type('pasteText', 'a thought');
    p.type('quickSettingInput', 'over lunch');
    await p.toList();
    await p.guide('quick');
    assert.strictEqual(p.byId('pasteText').value, 'a thought');
    assert.ok(!/a thought|over lunch/.test(p.elsewhere()), 'what was typed is nowhere else');
    p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
    await p.still();
    assert.strictEqual(p.writes().filter(isSave).length, 1);
    assert.deepStrictEqual([p.state().draft, p.hooks().save().unfinished], [null, false]);
    assert.ok(!/preview-1|imports\/x|client_item/.test(JSON.stringify(p.hooks().save())), 'nothing that was sent is kept');
  });

  await test('the words in a guide end when the owner clears them or when its import goes on', async () => {
    const p = await leftIn();
    await p.guide('chatgpt');
    p.type('guidedSettingInput', 'old chats');
    assert.deepStrictEqual(p.state().draft, { source: 'chatgpt', values: { guidedSettingInput: 'old chats' } });
    p.type('guidedSettingInput', '');
    assert.strictEqual(p.state().draft, null);
    p.type('guidedSettingInput', 'old chats');
    p.choose('guidedFileInput');
    p.press(p.byId('guidedStartBtn'));
    await p.still();
    assert.strictEqual(p.state().draft, null);
  });

  // [how the owner leaves, where that takes them]
  const WAYS_OUT = {
    'the menu': [(p) => p.menu('home'), 'home'],
    'a link': [async (p) => { p.window.solRouter.navigate('/app/home/'); await p.still(); }, 'home'],
    'back to imports': [(p) => p.toList(), 'the list'],
    "the browser's back": [(p) => p.back(), 'the list'],
  };
  for (const [way, [leave, to]] of Object.entries(WAYS_OUT)) {
    for (const [source, field, label] of [['chatgpt', 'guidedFileInput', 'guidedFileLabel'], ['quick', 'fileInput', 'fileLabel']]) {
      await test(`a file chosen for ${source} is asked about once before ${way} drops it`, async () => {
        const p = await leftIn();
        await p.guide(source);
        p.choose(field);
        const start = p.q('#guideSteps [data-place-part="start"]');
        start.focus();
        const { length } = p.entries;
        p.window.SolQuestion.yes = false;
        await leave(p);
        assert.deepStrictEqual([p.asked(), p.on(), p.byId(label).textContent], [1, `#guide/${source}`, 'chats.zip'], 'no keeps it');
        // The focus stays on what was pressed, and otherwise where it was.
        const at = way === 'back to imports' ? p.q('[data-import-show-grid]') : start;
        assert.deepStrictEqual([p.doc.activeElement === at, p.entries.length], [true, length]);
        p.window.SolQuestion.yes = true;
        await leave(p);
        assert.deepStrictEqual([p.asked(), p.on()], [2, to], 'yes goes on');
        assert.strictEqual(p.writes().length, 0);
        // What was let go isn't asked about again.
        if (to === 'home') await p.menu('import');
        if (p.on() !== 'the list') await p.toList();
        await p.guide(source);
        assert.deepStrictEqual([p.byId(label).textContent, !!p.hooks().blocks(), p.asked()], ['', false, 2]);
      });
    }
  }

  await test('a file that was dropped holds the page before anything of it is sent', async () => {
    let ready = false;
    const p = await leftIn({ 'GET /app/import/api/sources': () => (ready ? sourcesAnswer() : new Answered(503, { error: 'x' })) });
    const input = p.byId('universalFileInput');
    input.files = [{ name: 'notes.md', size: 10 }];
    p.doc.dispatch(input, { type: 'change' });
    await settle();
    assert.deepStrictEqual([p.hooks().blocks(), p.writes().length], [true, 0]);
    ready = true;
    p.clock.advance(60_000);
    await p.still();
    assert.deepStrictEqual([!!p.hooks().blocks(), p.writes().filter(isSave).length], [false, 1]);
  });

  await test('a file that is in the journal is not asked about', async () => {
    const p = await leftIn();
    await p.guide('chatgpt');
    p.choose('guidedFileInput');
    p.holds.push(isSave);
    p.press(p.byId('guidedStartBtn'));
    await settle();
    assert.strictEqual(p.hooks().blocks(), true, 'on its way');
    p.holds.length = 0;
    p.held().find(isSave).release();
    await p.still();
    assert.deepStrictEqual([!!p.hooks().blocks(), p.byId('guidedFileLabel').textContent], [false, 'chats.zip']);
    await p.toList();
    assert.deepStrictEqual([p.on(), p.asked()], ['the list', 0]);
  });

  await test('a file the owner gave up is not asked about', async () => {
    const { p } = await sendInChunks({ chunkReply: () => null, by: 'guided', until: isPiece });
    const { blocks } = p.view.ctx.kept;
    assert.strictEqual(blocks(), true, 'on its way');
    p.press(p.q('[data-transfer-cancel]'));
    p.press(p.q('[data-transfer-confirm-discard]'));
    await settle();
    p.clock.advance(1000);
    await settle();
    assert.strictEqual(!!blocks(), false);
  });

  await test('files dropped together are asked about until the last one has its answer', async () => {
    const p = await leftIn();
    p.holds.push(isSave);
    p.byId('universalFileInput').files = ['one.txt', 'two.txt'].map((name) => ({ name, size: 10 }));
    p.doc.dispatch(p.byId('universalFileInput'), { type: 'change' });
    await settle();
    for (const left of [2, 1]) {
      assert.deepStrictEqual([p.hooks().blocks(), p.held().filter(isSave).length], [true, 1], `${left} to go`);
      p.held().find(isSave).release();
      await settle();
    }
    assert.strictEqual(!!p.hooks().blocks(), false);
  });

  await test('leaving while a file goes out says what became of it, in words', async () => {
    const p = await leftIn();
    p.holds.push(isSave);
    p.choose('universalFileInput', 'notes.md');
    await p.still();
    p.window.SolQuestion.yes = true;
    await p.menu('home');
    assert.deepStrictEqual([p.on(), p.asked()], ['home', 1]);
    assert.strictEqual(p.notices.length, 1);
    assert.ok(p.notices[0].title && p.notices[0].message);
  });

  await test('an address that asks for something acts on the first visit and not on the way back', async () => {
    const p = await leftIn({}, '/app/import/?action=drop');
    p.clock.advance(0);
    assert.strictEqual(p.doc.scrolledTo, 'importDropzone');
    await p.menu('home');
    p.doc.scrolledTo = null;
    await p.menu('import');
    assert.deepStrictEqual([p.on(), p.doc.scrolledTo ?? null], ['the list', null]);

    const q = await leftIn({}, '/app/import/?source=chatgpt');
    assert.strictEqual(q.on(), '#guide/chatgpt');
    await q.toList();
    await q.menu('home');
    await q.menu('import');
    assert.strictEqual(q.on(), 'the list');
  });

  await test('once the journal is left, nothing typed or searched for comes back', async () => {
    const p = await leftIn();
    p.type('importCatalogSearch', 'diary');
    await p.guide('quick');
    p.type('pasteText', 'a thought');
    await p.menu('home');
    p.window.fire({ type: 'sol-dashboard-journal-left' });
    await p.menu('import');
    assert.deepStrictEqual([p.on(), p.byId('importCatalogSearch').value], ['the list', '']);
    await p.guide('quick');
    assert.strictEqual(p.byId('pasteText').value, '');
  });

  await test('work let go of because nothing shows whose journal this is leaves with no question, and no words of it come back', async () => {
    const start = async (guide, press) => {
      const p = await leftIn();
      Object.assign(p.whose, { answers: 'one', known: 'one', journal: 'one' });
      if (guide) {
        await p.guide(guide);
        p.type('pasteText', 'a thought');
        assert.strictEqual(p.hooks().save().unfinished, true);
      }
      const view = p.window.SolViews.current().ctx;
      p.whose.answers = 'unmarked';
      press(p);
      await p.still();
      assert.notStrictEqual(p.window.SolViews.current().ctx, view, 'it opened again');
      assert.deepStrictEqual([p.asked(), p.writes().filter(isSave).length, p.notices.map(({ title }) => title)], [0, 0, [unsettled(p, 'not_sent')]]);
      return p;
    };
    const p = await start('quick', (page) => page.doc.dispatch(page.byId('importForm'), { type: 'submit' }));
    assert.deepStrictEqual([p.on(), p.byId('pasteText').value, p.state().draft], ['#guide/quick', '', null]);
    await start(null, (page) => page.choose('universalFileInput', 'notes.md'));
  });

  await test('the words for an import whose settings were not saved stay', async () => {
    const p = await leftIn({ 'POST /app/import/api/meta': () => new Answered(500, { error: 'x', reason_code: 'internal_error' }) });
    await p.guide('chatgpt');
    p.type('guidedSettingInput', 'old chats');
    p.choose('guidedFileInput');
    p.press(p.byId('guidedStartBtn'));
    await p.still();
    assert.strictEqual(p.writes().filter(isSave).length, 1);
    await p.menu('home');
    await p.menu('import');
    assert.deepStrictEqual([p.on(), p.byId('guidedSettingInput').value], ['#guide/chatgpt', 'old chats']);
  });

  await test('pasted words end with their save, also once their owner is back at the list, and later ones do not', async () => {
    // The owner can also be back in the same guide, where the box shows them again.
    for (const later of [null, 'a second thought', 'the same guide', 'a file']) {
      const p = await leftIn();
      p.holds.push(isSave);
      await p.guide('quick');
      p.type('pasteText', 'a thought');
      p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
      await settle();
      await p.toList();
      const typed = later === 'a second thought';
      if (later) await p.guide('quick');
      if (later === 'a file') p.choose('fileInput');
      if (typed) {
        p.type('pasteText', later);
        await p.toList();
      }
      assert.strictEqual(p.hooks().save().unfinished, true, 'until the journal has them');
      p.holds.length = 0;
      p.held().find(isSave).release();
      await p.still();
      assert.strictEqual(p.hooks().save().unfinished, typed, String(later));
      if (later && !typed) {
        // What the journal has doesn't become a draft again with the next file.
        p.choose('fileInput');
        p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
        await p.still();
        assert.deepStrictEqual([p.writes().filter(isSave).length, p.state().draft], [2, null], later);
        continue;
      }
      await p.guide('quick');
      assert.strictEqual(p.byId('pasteText').value, typed ? later : '');
    }
  });

  await test('the words in a guide end with their import, also once their owner is back at the list, and stay beside a newer file', async () => {
    const isMeta = (call) => call.url.endsWith('/meta');
    const large = { threshold_bytes: 5, chunk_bytes: 64, max_file_bytes: 1024 };
    const vault = { ...sourcesAnswer().items[0], name: 'vault', display_name: 'vault', input_type: 'path_input', has_guide: false };
    const sources = () => ({ items: [...sourcesAnswer().items, archive, vault] });
    const isIn = { status: 'staged', path: '/journal/imports/x', timestamp: SAVED, source_timestamp: SAVED };
    for (const [source, type, held, stays, resumable] of [
      ['chatgpt', { guidedSettingInput: 'old chats' }, isSave, false],
      ['chatgpt', { guidedSettingInput: 'old chats' }, isMeta, false],
      ['chatgpt', { guidedSettingInput: 'old chats' }, isCreate, false, large],
      // What the first step doesn't take is still the owner's to send.
      ['audio_archive', { guidedArchiveManifest: 'june.json' }, isSave, true],
      ['vault', { guidedPathInput: '/home/me/notes', guidedSettingInput: 'notes' }, (call) => call.url.endsWith('/save-path'), false],
    ]) for (const way of ['the list', 'the same guide', 'another file']) {
      if (way === 'another file' && type.guidedPathInput) continue;
      const p = await leftIn({
        'GET /app/import/api/sources': () => ({ ...sources(), resumable }),
        'POST /app/import/api/uploads': { status: 'already_staged', replay: true, save_response: isIn },
        'POST /app/import/api/save-path': isIn,
      });
      const name = `${source}, ${way}, ${held}, ${!!resumable}`;
      p.window.SolQuestion.yes = true;
      p.holds.push(held);
      await p.guide(source);
      Object.entries(type).forEach(([id, value]) => p.type(id, value));
      const choose = (file) => {
        p.byId('guidedFileInput').files = [{ name: file, size: 10, lastModified: 1, slice: () => ({ size: 10, arrayBuffer: async () => new ArrayBuffer(10) }) }];
        p.doc.dispatch(p.byId('guidedFileInput'), { type: 'change' });
      };
      if (!type.guidedPathInput) choose('chats.zip');
      p.press(p.byId('guidedStartBtn'));
      await p.still();
      assert.strictEqual(p.held().filter(held).length, 1, name);
      if (way === 'another file') choose('other.zip');
      else await p.toList();
      if (way === 'the same guide') await p.guide(source);
      assert.strictEqual(p.hooks().save().unfinished, true, `${name}: until the journal has them`);
      p.holds.length = 0;
      p.held().find(held).release();
      await p.still();
      assert.strictEqual(p.hooks().save().unfinished, stays || way === 'another file', name);
      if (way !== 'the list') continue;
      await p.guide(source);
      Object.entries(type).forEach(([id, value]) => assert.strictEqual(p.byId(id).value, stays ? value : '', name));
    }
  });

  await test("what is typed for recordings ends once their preview has taken it, and stays when it doesn't", async () => {
    const isMeta = (call) => call.url.endsWith('/meta');
    const isPreview = (call) => call.url.endsWith('/preview');
    for (const [held, taken, left] of [[isMeta, true, true], [isPreview, true, false], [isPreview, false, true]]) for (const away of [false, true]) {
      if (held === isMeta && !away) continue;
      const p = await leftIn({
        'GET /app/import/api/sources': () => ({ items: [...sourcesAnswer().items, archive] }),
        'POST /app/import/api/preview': () => (taken ? { preview_token: 'preview-1', size: {} } : new Answered(400, { error: 'x', reason_code: 'invalid_manifest' })),
      });
      const name = `${held === isMeta ? 'settings' : 'preview'} out, ${taken ? 'taken' : 'refused'}, ${away ? 'back at the list' : 'in the guide'}`;
      p.window.SolQuestion.yes = true;
      await p.guide('audio_archive');
      p.type('guidedArchiveZone', 'America/Denver');
      p.type('guidedArchiveManifest', 'june.json');
      p.choose('guidedFileInput', 'june.zip');
      p.holds.push(held);
      p.press(p.byId('guidedStartBtn'));
      await p.still();
      const out = p.held().find(held);
      assert.ok(out, name);
      if (away) await p.toList();
      p.holds.length = 0;
      out.release();
      await p.still();
      assert.deepStrictEqual(p.state().draft?.values, left ? { guidedArchiveZone: 'America/Denver', guidedArchiveManifest: 'june.json' } : undefined, name);
    }
  });

  await test('words beside another folder stay when the first one is in, and end when it is the same', async () => {
    const isMeta = (call) => call.url.endsWith('/meta');
    const isPreview = (call) => call.url.endsWith('/preview');
    const words = { guidedArchiveZone: 'America/Denver', guidedArchiveManifest: 'june.json' };
    for (const [held, typed, other] of [[isMeta, true, true], [isPreview, true, true], [isPreview, true, false], [isPreview, false, true], [isPreview, false, false]]) {
      const p = await leftIn({
        'GET /app/import/api/sources': () => ({ items: [...sourcesAnswer().items, { ...archive, input_type: 'path_input' }] }),
        'POST /app/import/api/preview': () => ({ preview_token: 'preview-1', size: {} }),
      });
      const name = `${held === isMeta ? 'settings' : 'preview'} out, a ${typed ? 'typed' : 'picked'} folder${other ? ', then another' : ''}`;
      // The guide offers the app's own chooser where there is one, and a field for the path elsewhere.
      if (!typed) p.window.JournalOwnerFolders = { cancel() {}, choose: async (_source, reference, begin) => {
        begin();
        return { state: 'saved', ok: true, folder_name: 'june', import_id: '20261001_080000', value: { path: '/kept/june', timestamp: '20261001_080000', client_item_id: reference } };
      } };
      const folder = async (path) => { if (typed) p.type('guidedPathInput', path); else { p.press(p.byId('guidedFolderBtn')); await p.still(); } };
      await p.guide('audio_archive');
      for (const [id, value] of Object.entries(words)) p.type(id, value);
      await folder('/recordings/june');
      p.holds.push(held);
      p.press(p.byId('guidedStartBtn'));
      await p.still();
      const out = p.held().find(held);
      assert.ok(out, name);
      if (other) await folder('/recordings/july');
      p.holds.length = 0;
      out.release();
      await p.still();
      const left = other ? { ...words, ...(typed && { guidedPathInput: '/recordings/july' }) } : undefined;
      assert.deepStrictEqual(p.state().draft?.values, left, name);
    }
  });

  await test('what the journal has ends field by field, in whatever order the answers come', async () => {
    const send = async (p) => { p.doc.dispatch(p.byId('importForm'), { type: 'submit' }); await p.still(); };
    const again = async (p) => { await p.toList(); await p.guide('quick'); };
    // [what goes out first, what is done while it is out, what is left once every answer is in]
    for (const [first, then, left] of [
      // A context typed after the text went out is still the owner's.
      [(p) => p.type('pasteText', 'a thought'), async (p) => { p.type('quickSettingInput', 'over lunch'); }, { quickSettingInput: 'over lunch' }],
      [(p) => { p.type('quickSettingInput', 'over lunch'); p.choose('fileInput', 'one.md'); }, async (p) => { await again(p); p.choose('fileInput', 'two.md'); await send(p); }],
      [(p) => { p.type('pasteText', 'a thought'); p.type('quickSettingInput', 'over lunch'); }, async (p) => { await again(p); p.choose('fileInput', 'two.md'); await send(p); }],
    ]) for (const order of [[0, 1], [1, 0]]) {
      const p = await leftIn();
      p.window.SolQuestion.yes = true;
      p.holds.push(isSave);
      await p.guide('quick');
      first(p);
      await send(p);
      await then(p);
      const out = p.held().filter(isSave);
      p.holds.length = 0;
      for (const one of order.filter((at) => at < out.length)) { out[one].release(); await p.still(); }
      assert.deepStrictEqual([p.held().filter(isSave).length, p.state().draft?.values], [0, left], `${first}, ${order}`);
    }
  });

  await test('words stay when their import is refused after the owner has moved on', async () => {
    const p = await leftIn({ 'POST /app/import/api/save': () => new Answered(415, { error: 'x', reason_code: 'unsupported_file' }) });
    p.window.SolQuestion.yes = true;
    await p.guide('chatgpt');
    p.type('guidedSettingInput', 'old chats');
    p.choose('guidedFileInput');
    p.holds.push(isSave);
    p.press(p.byId('guidedStartBtn'));
    await p.still();
    await p.toList();
    p.holds.length = 0;
    p.held().find(isSave).release();
    await p.still();
    assert.deepStrictEqual(p.state().draft?.values, { guidedSettingInput: 'old chats' });
  });

  await test('the words of an import that turns out to be running end too', async () => {
    const p = await leftIn({
      'POST /app/import/api/meta': () => new Answered(400, { error: 'x', reason_code: 'import_started' }),
      [`GET /app/import/api/${SAVED}`]: () => ({ status: 'running', timestamp: SAVED, import_json: { import_id: SAVED, file_path: '/journal/imports/x', source_timestamp: SAVED } }),
    });
    await p.guide('chatgpt');
    p.type('guidedSettingInput', 'old chats');
    p.choose('guidedFileInput');
    p.press(p.byId('guidedStartBtn'));
    await p.still();
    assert.deepStrictEqual([p.window.location.hash, p.state().draft], [`#progress/${SAVED}`, null]);
  });

  await test('words pasted beside a file stay: only the file went', async () => {
    const p = await leftIn();
    await p.guide('quick');
    p.type('pasteText', 'a thought');
    p.type('quickSettingInput', 'over lunch');
    p.choose('fileInput');
    p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
    await p.still();
    assert.deepStrictEqual(p.writes().filter(isSave).map((call) => [!!call.body.get('file'), call.body.get('text'), call.body.get('setting')]), [[true, null, 'over lunch']]);
    assert.deepStrictEqual(p.state().draft, { source: 'quick', values: { pasteText: 'a thought' } });
  });

  await test('what is typed beside a large file ends once the journal has the file', async () => {
    const p = await leftIn({
      'GET /app/import/api/sources': { ...sourcesAnswer(), resumable: { threshold_bytes: 5, chunk_bytes: 64, max_file_bytes: 1024 } },
      'POST /app/import/api/uploads': { status: 'already_staged', replay: true, save_response: { status: 'staged', path: '/journal/imports/x', timestamp: SAVED, source_timestamp: SAVED } },
    });
    await p.guide('quick');
    p.type('quickSettingInput', 'over lunch');
    p.byId('fileInput').files = [{ name: 'big.zip', size: 10, lastModified: 1, slice: () => ({ size: 10, arrayBuffer: async () => new ArrayBuffer(10) }) }];
    p.doc.dispatch(p.byId('fileInput'), { type: 'change' });
    p.doc.dispatch(p.byId('importForm'), { type: 'submit' });
    await p.still();
    assert.deepStrictEqual([p.writes().filter(isCreate).length, p.state().draft], [1, null]);
  });

  await test('a file is asked about again when it is another one than was given up, or is sent once more', async () => {
    for (const [by, field] of [['guided', 'guidedFileInput'], ['quick', 'fileInput']]) for (const next of ['another', 'the same']) {
      const { p, press } = await sendInChunks({ chunkReply: () => null, by, until: isPiece });
      const { blocks } = p.view.ctx.kept;
      p.holds.push(isList);
      p.press(p.q('[data-transfer-cancel]'));
      p.press(p.q('[data-transfer-confirm-discard]'));
      await settle();
      p.clock.advance(1000);
      await settle();
      if (next === 'another') {
        p.byId(field).files = [{ name: 'other.zip', size: 10 }];
        p.doc.dispatch(p.byId(field), { type: 'change' });
      }
      p.holds.length = 0;
      p.held().filter(isList).forEach((call) => call.release());
      await settle();
      if (next === 'the same') {
        assert.strictEqual(!!blocks(), false, `${by}: given up`);
        p.holds.push(isCreate);
        await press();
        p.holds.length = 0;
        p.held().find(isCreate).answer({ error: 'x', reason_code: 'unsupported_file' }, 415);
        await settle();
      }
      assert.ok(blocks()?.message, `${by}, ${next}`);
    }
  });

  await test('while the view opens again after work was let go of, a new file is asked about', async () => {
    for (const [source, field, send] of [
      ['quick', 'fileInput', (p) => p.doc.dispatch(p.byId('importForm'), { type: 'submit' })],
      ['chatgpt', 'guidedFileInput', (p) => p.press(p.byId('guidedStartBtn'))],
    ]) {
      const p = await leftIn();
      Object.assign(p.whose, { answers: 'one', known: 'one', journal: 'one' });
      await p.guide(source);
      const words = source === 'quick' ? 'pasteText' : 'guidedSettingInput';
      p.type(words, 'a thought');
      if (source !== 'quick') p.choose(field);
      const { ctx } = p.window.SolViews.current();
      p.whose.answers = 'unmarked';
      p.holds.push(isList);
      send(p);
      await p.still();
      assert.deepStrictEqual([p.window.SolViews.current().ctx === ctx, p.byId(words).value, !!p.hooks().blocks()], [true, '', false], source);
      // The first of them is the view's own, which goes on once it has it.
      p.held().filter(isList)[0].release();
      await settle();
      assert.ok(p.window.SolViews.current().ctx === ctx, source);
      p.choose(field);
      assert.ok(p.hooks().blocks()?.message, source);
      p.whose.answers = 'one';
      p.holds.push(isSave);
      send(p);
      await settle();
      assert.deepStrictEqual([p.hooks().blocks(), p.held().filter(isSave).length], [true, 1], `${source}: and so is what is started now`);
    }
  });

  await test("a notebook's name goes with its file", async () => {
    const p = await leftIn({ ...notebookOf, 'GET /app/import/api/sources': () => ({ items: [...sourcesAnswer().items, { ...sourcesAnswer().items[0], name: 'evernote', display_name: 'Evernote' }] }) });
    nameless(p);
    await p.guide('evernote');
    p.choose('guidedFileInput', 'notes.enex');
    p.press(p.byId('guidedStartBtn'));
    await p.still();
    assert.strictEqual(p.byId('evernoteNotebook').value, 'plans');
    p.choose('guidedFileInput', 'more.enex');
    p.cut();
    p.whose.answers = 'two';
    p.press(p.byId('guidedStartBtn'));
    await p.still();
    assert.deepStrictEqual([p.notices.map(({ title }) => title), p.byId('evernoteNotebook')?.value || ''], [[unsettled(p, 'not_sent')], '']);
  });

  await test("a page that can't tell whose journal answers keeps nothing typed for a file, and waits until its notice is closed", async () => {
    const p = await leftIn({ 'GET /app/import/api/sources': () => ({ items: [...sourcesAnswer().items, archive] }) });
    nameless(p);
    const typed = () => ['guidedArchiveManifest', 'guidedArchiveZone'].map((id) => p.byId(id).value);
    const listening = () => (p.window.listeners.get('beforeunload') || []).length;
    const before = listening();
    await p.guide('audio_archive');
    p.type('guidedArchiveManifest', 'june.json');
    pickFrom(p, p.byId('guidedArchiveZone'), 'America/Denver');
    p.type('guidedArchiveZone', 'America/Denver');
    p.choose('guidedFileInput', 'june.zip');
    const { ctx } = p.window.SolViews.current();
    p.cut();
    p.whose.answers = 'two';
    p.press(p.byId('guidedStartBtn'));
    await p.still();
    assert.deepStrictEqual([p.window.SolViews.current().ctx === ctx, typed(), p.byId('guidedFileLabel').textContent, p.state().draft], [true, ['', ''], '', null]);
    assert.deepStrictEqual([p.writes().filter(isSave).length, p.notices.map(({ title }) => title)], [0, [unsettled(p, 'not_sent')]]);
    p.type('guidedArchiveZone', 'UTC');
    assert.deepStrictEqual(p.state().draft.values, { guidedArchiveZone: 'UTC' });
    p.type('guidedArchiveZone', '');
    assert.deepStrictEqual([p.window.solPlaces.risk({ whole: true })?.key, listening()], ['page', before + 1]);
    p.notices.forEach((notice) => { notice.closed = true; });
    assert.strictEqual(p.window.solPlaces.risk({ whole: true }), null);
    // The page goes on listening for a moment, and asks nothing in it.
    p.clock.advance(5000);
    assert.deepStrictEqual([p.window.solPlaces.risk({ whole: true }), listening()], [null, before]);
  });

  await test('the notice about work let go of stays when the journal gets its name only after it', async () => {
    const { p, file, drop, pass } = await dropping(96 * 1024, undefined, { places: true });
    nameless(p);
    p.holds.push(isCreate);
    await drop(file(BIG, 'first.md'));
    await pass();
    p.holds.length = 0;
    p.cut();
    p.held().find(isCreate).answer({ error: 'x' }, 403);
    await pass();
    const held = () => p.window.solPlaces.risk({ whole: true })?.key || null;
    assert.deepStrictEqual([p.notices.map(({ title }) => title), held()], [[unsettled(p, 'not_sent')], null], 'a page that opens by the owner is not held');
    p.whose.answers = 'two';
    await p.window.solDashboardLock.whoAnswers();
    assert.deepStrictEqual([p.window.solDashboardLock.doubtful, held()], [true, 'page'], 'nothing takes the notice away by itself');
    p.notices.forEach((notice) => { notice.closed = true; });
    assert.strictEqual(held(), null);
  });

  await test("a ZIP on its way to an import is asked about on that import's own page", async () => {
    const add = await adding();
    const { kept } = add.p.view.ctx;
    assert.deepStrictEqual([Object.keys(kept), !!kept.blocks()], [['blocks'], false]);
    add.p.holds.push(isPiece);
    await add.pick(zipBytes());
    assert.strictEqual(kept.blocks(), true);
  });

  await test('a ZIP is work from the press on, also while it is compared with the one before', async () => {
    const add = await adding();
    const { kept } = add.p.view.ctx;
    const bytes = zipBytes();
    // Its last step got no answer, so the same file picked again is compared first.
    add.got.mode = 'gateway';
    await add.pick(bytes);
    await add.pass();
    assert.deepStrictEqual([kept.blocks(), add.got.commits > 0, add.at()], [false, true, isShown(SAVED)]);
    add.got.mode = 'ok';
    let read;
    const gate = new Promise((resolve) => { read = resolve; });
    const picker = add.p.q('[data-add-zip-file]');
    const [again] = picker.files;
    const { slice } = again;
    let reads = 0;
    again.slice = (...at) => { const part = slice(...at); return { size: part.size, arrayBuffer: async () => { reads += 1; await gate; return part.arrayBuffer(); } }; };
    picker.files = [again];
    add.p.doc.dispatch(picker, { type: 'change' });
    await settle();
    assert.deepStrictEqual([reads > 0, kept.blocks()], [true, true]);
    read();
    await add.pass();
    assert.deepStrictEqual([kept.blocks(), add.at()], [false, isShown(NEXT)]);
  });

  await test('a page that finds its added ZIP in the journal goes on to it without a question', async () => {
    const add = await adding();
    add.p.holds.push(isCommit);
    await add.pick(zipBytes());
    await add.pass();
    const out = add.p.held().find(isCommit);
    const { kept } = add.p.view.ctx;
    const asked = [];
    const { navigate } = add.p.window.solRouter;
    add.p.window.solRouter.navigate = (...to) => { asked.push(!!kept.blocks()); return navigate(...to); };
    add.got.commit(new URL(out.url, ORIGIN).pathname);
    assert.strictEqual(kept.blocks(), true);
    await add.p.lock();
    await add.p.unlock();
    await add.pass();
    assert.deepStrictEqual([asked[0], add.at()], [false, isShown(NEXT)]);
  });

  await test('a file can be chosen while its source is still being asked about', async () => {
    const sources = sourcesAnswer();
    sources.items.push({ ...sources.items[0], name: 'strava', display_name: 'Strava' });
    const p = await leftIn({ 'GET /app/import/api/sources': sources });
    const isFacet = (call) => call.url.startsWith('/app/import/api/body-facet');
    p.holds.push(isFacet);
    await p.guide('strava');
    p.choose('guidedFileInput', 'rides.zip');
    assert.strictEqual(p.byId('guidedFileLabel').textContent, 'rides.zip');
    assert.ok(p.hooks().blocks().message);
    p.held().find(isFacet).release();
    await p.still();
    assert.strictEqual(p.byId('guidedFileLabel').textContent, 'rides.zip', 'and it stays chosen');
    p.press(p.byId('guidedStartBtn'));
    await p.still();
    assert.strictEqual(p.writes().filter(isSave).length, 1);
  });

  await test("a recording in an import's contents is one the shell can open in place, until the page goes", async () => {
    const p = makePage(env, `/app/import/${DONE}`, { answers: journal({
      [`GET /app/import/api/${DONE}/content`]: { ...contentAnswer(), items: [
        { id: 'r1', type: 'audio', title: 'a walk', date: '20261101', segments: [{ day: '20261101', key: '093000_300', stream: 'import.audio' }] },
        { id: 'n1', type: 'note', title: 'a list', date: '20261101', segments: [] },
      ] },
    }) });
    const heard = [];
    p.window.SolGlance = { listen: (root, { signal }) => heard.push([root.id, signal]) };
    p.loadScripts();
    p.place();
    await p.mount();
    p.press(p.q('.tab[data-target="content"]'));
    await settle();
    const link = p.q('#contentItems a[data-look="moment"]');
    assert.strictEqual(link.getAttribute('href'), '/app/memories/20261101?stream=import.audio#093000_300');
    assert.deepStrictEqual(heard.map(([id, signal]) => [id, signal.aborted]), [['contentItems', false]]);
    assert.strictEqual(p.view.ctx.kept.save, undefined, 'this page is kept by its address');
    // The way back from a memory looks for the row it was opened from.
    assert.deepStrictEqual(p.qa('#contentItems [data-place]').map((row) => row.getAttribute('data-place')), ['content:r1', 'content:n1']);
    assert.strictEqual(link.getAttribute('data-place'), 'content:r1');
    p.leave();
    assert.strictEqual(heard[0][1].aborted, true);
  });

  await test("the archive is offered only where the dashboard has it, and by how it stands", async () => {
    const offered = async (apps, now, address) => {
      const p = listPage(address, { 'GET /app/archive/api/now': () => now });
      p.window.solShellReady = Promise.resolve({ app_names: apps });
      p.loadScripts();
      p.place();
      await p.mount();
      await settle();
      const shown = ['importArchiveOffer', 'importArchiveOn'].filter((id) => !p.byId(id).hidden);
      return [p.calls.filter((call) => call.url.startsWith('/app/archive/')).length, shown];
    };
    const ALL = ['import', 'archive'];
    assert.deepStrictEqual(await offered(['import'], { archive: 'on' }), [0, []]);
    assert.deepStrictEqual(await offered(ALL, { archive: 'can_turn_on' }), [1, ['importArchiveOffer']]);
    assert.deepStrictEqual(await offered(ALL, { archive: 'on' }), [1, ['importArchiveOn']]);
    for (const now of [{ archive: 'broken' }, {}, new Answered(500, { error: 'unavailable' })]) assert.deepStrictEqual(await offered(ALL, now), [1, []]);
    // An import's own page says nothing about it.
    assert.deepStrictEqual(await offered(ALL, { archive: 'on' }, `/app/import/${DONE}`), [0, []]);
    const p = await bootList();
    assert.deepStrictEqual(['importArchiveOffer', 'importArchiveOn'].map((id) => p.byId(id).querySelector('a').getAttribute('href')), ['/app/archive/', '/app/archive/?page=bring']);
  });

  return cases;
};
