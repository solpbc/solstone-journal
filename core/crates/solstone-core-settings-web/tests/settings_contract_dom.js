// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Settings on the view contract, under plain Node: the real fragment, its
// script and settings.js, mounted through the real view contract, read
// store, router and focus helpers, in a stand-in page with events, focus, a
// history and a clock the cases move by hand. Moves between views go through
// the real router, with a stand-in for the shell's fragment mount that places
// a view's markup and mounts it. facets_dom.js runs these after its own cases.
// Every compare is of plain values, ids or tag names: never an element.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { loadWindowCatalog } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');
const { loadMoves } = require('../../solstone-core-convey-shell/tests/moves_dom.js');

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
  listenerCount(type = null) {
    let n = 0;
    this.listeners.forEach((list, at) => { if (type === null || type === at) n += list.length; });
    return n;
  }
  fire(event) {
    event.currentTarget = this;
    for (const entry of [...(this.listeners.get(event.type) || [])]) {
      // One that an earlier listener took off isn't called.
      if (!this.listeners.get(event.type).includes(entry)) continue;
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
  // `:not(...)` holds when what's inside it doesn't.
  let negated = false;
  part = part.replace(/:not\(([^)]*)\)/g, (_m, inner) => {
    if (simpleMatch(el, inner)) negated = true;
    return '';
  });
  if (negated) return false;
  if (part === '') return true;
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
  // As a browser holds it: a text box has its own line ends, and the list of
  // pronouns only what it offers.
  set value(v) {
    let value = String(v ?? '');
    if (this.tagName === 'TEXTAREA') value = value.replace(/\r\n?/g, '\n');
    if (this.id === 'field-pronouns' && !this.querySelectorAll('option').some((option) => option.getAttribute('value') === value)) value = '';
    this._value = value;
    this._caret = null;
  }
  get defaultValue() { return this.getAttribute('value') ?? ''; }
  get selectionStart() { return this._caret ? this._caret[0] : this.value.length; }
  get selectionEnd() { return this._caret ? this._caret[1] : this.value.length; }
  get selectionDirection() { return this._caret ? this._caret[2] : 'none'; }
  setSelectionRange(start, end, direction = 'none') { this._caret = [start, end, direction]; }
  get children() { return this.childNodes.filter((n) => n.nodeType === 1); }
  get parentElement() { return this.parentNode && this.parentNode.nodeType === 1 ? this.parentNode : null; }
  get firstElementChild() { return this.children[0] || null; }
  get lastElementChild() { return this.children.at(-1) || null; }
  get firstChild() { return this.childNodes[0] || null; }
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
  dispatchEvent({ type }) { return this.ownerDocument.dispatch(this, { type, bubbles: false }); }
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
  querySelectorAll(selector, firstOnly = false) {
    // Resolve simple IDs directly while walking the live tree in document order.
    const id = /^#([\w-]+)$/.exec(selector)?.[1];
    const out = [];
    const pending = [this];
    while (pending.length) {
      const el = pending.pop();
      if (el !== this && (id ? el.getAttribute('id') === id : matches(el, selector))) {
        out.push(el);
        if (firstOnly) break;
      }
      const kids = el.children;
      for (let i = kids.length - 1; i >= 0; i -= 1) pending.push(kids[i]);
    }
    return out;
  }
  // `:last-of-type` is modelled as the last match, which is how the view uses it.
  querySelector(selector) {
    if (selector.includes(':last-of-type')) { const all = this.querySelectorAll(selector.replace(/:last-of-type/g, '')); return all[all.length - 1] || null; }
    return this.querySelectorAll(selector, true)[0] || null;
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
    if (!focusable || this.disabled) return;
    // The shell's modal layer: outside an open dialog the page is inert,
    // its ancestors excepted, until the layer reconciles.
    const dialog = this.ownerDocument.inertDialog;
    if (dialog && !dialog.contains(this) && !this.contains(dialog)) return;
    if (this.ownerDocument.activeElement === this) return;
    this.ownerDocument.activeElement = this;
    this.ownerDocument.dispatch(this, { type: 'focusin' });
  }
  blur() { if (this.ownerDocument.activeElement === this) this.ownerDocument.activeElement = this.ownerDocument.body; }
  select() {}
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

const SLUG = 'work';
function trashItem(id) {
  return { id, kind: 'segment', day: '20261101', stream: 'field', segment: '070000_300', erase_at: '2099-11-15T00:00:00.000Z', bytes: 2048, replaces: false };
}
function journal(overrides = {}) {
  const answers = {
    '/app/settings/api/state': { settings_copy: {}, install_copy: {} },
    '/app/settings/api/config': { identity: { name: 'owner', timezone: 'UTC' }, transcribe: {}, env: {}, runtime_env: {}, key_validation: {}, trash: { erase_after_days: 7 } },
    '/app/settings/api/transcribe': { backends: [], owner_voice: null },
    '/app/settings/api/transcribe/owner-voice': { stored: false },
    '/app/settings/api/vision': { max_extractions: 20, category_defaults: {}, categories: {}, redaction: [] },
    '/app/settings/api/sync': { plaud: { available: false, enabled: false } },
    '/app/settings/api/plaud': { connected: false, account_label: null, enabled: false, syncing: false, recordings: 0, last_sync: null, last_added: null, attention: null, attention_code: null },
    '/app/settings/api/granola': { configured: false, syncing: false },
    '/app/settings/api/garmin': { available: true, connected: false, syncing: false, key_expires_on: null, key_expiring_soon: false, last_sync: null, last_added: null, attention: null, attention_code: null, days_covered: 0, workouts: 0, backfill: { complete: true, reached_day: null }, runs: [] },
    '/app/settings/api/garmin/body-facet': { offer: { state: 'declined', facet: null }, facets: [], copy: {} },
    '/app/settings/api/storage/config': { maintenance_time: '02:00', retention: { raw_media: 'keep', raw_media_days: null, keep_empty_audio: false, per_stream: {}, journal_logs: { enabled: true, days: 30 } }, streams: [] },
    '/app/settings/api/storage': { summary: { raw_media_human: '0 B', derived_human: '0 B', total_segments: 0, segments_with_raw: 0, segments_purged: 0 }, warnings: [] },
    '/app/settings/api/storage/removals': { entries: [], total: 0 },
    '/app/settings/api/trash': { erase_after_days: 7, items: [trashItem('t1')] },
    '/app/settings/api/trash/backups': { set_up: false, available: false },
    '/app/settings/api/facets?all=true': { facets: [{ name: SLUG, title: 'Work', color: '#c00', muted: false }, { name: 'home', title: 'Home', color: '#0c0', muted: false }] },
    [`/app/settings/api/facet/${SLUG}`]: { facet: SLUG, config: { title: 'Work', color: '#c00', emoji: '', icon: '', muted: false, description: '' } },
    [`/app/settings/api/facet/${SLUG}/activities`]: { attached: [], defaults: [] },
    [`/app/settings/api/facet/${SLUG}/logs`]: { day: '', entries: [], next_cursor: null },
    '/app/settings/api/config#PUT': { success: true, config: { identity: { name: 'owner', timezone: 'UTC' }, transcribe: {}, env: {} } },
    '/app/settings/api/trash/erase#POST': { done: ['t1'], failed: [] },
    '/app/settings/api/trash/recover#POST': { done: ['t9'], failed: [] },
    '/api/system/about': { about: 'journal test' },
    '/app/network/api/clients': { clients: [] },
    ...overrides,
  };
  return (url, opts) => {
    const u = new URL(url, ORIGIN);
    const key = u.pathname + u.search;
    const method = String(opts?.method || 'GET').toUpperCase();
    if (method !== 'GET') return answers[`${key}#${method}`] ?? { success: true };
    if (key === '/app/settings/api/local-access') return overrides[key];
    return answers[key] ?? {};
  };
}

const HOME_MARKUP = '<section id="home"><h1>home</h1><p id="home-text">home as it was</p><a id="to-settings" href="/app/settings/">settings</a><a id="to-trash" href="/app/settings#trash">trash</a></section>';

function makePage(env, address = '/app/settings/', { answers, origin = ORIGIN, journalHost = null, nativeV1Capability = false, place = null, placeControl = null } = {}) {
  let current = new URL(address, origin);
  const loads = [];
  const openedUrls = [];
  const location = {
    get origin() { return current.origin; },
    get hostname() { return current.hostname; },
    get href() { return current.href; },
    set href(url) { loads.push(new URL(url, current.href).href); },
    get pathname() { return current.pathname; },
    get search() { return current.search; },
    get hash() { return current.hash; },
    get host() { return 'journal.test'; },
    set(url) { current = new URL(url, current.href); },
    assign(url) { loads.push(new URL(url, current.href).href); },
    replace(url) { loads.push(new URL(url, current.href).href); },
    reload() { loads.push('reload'); },
  };
  const doc = makeDocument(location);
  doc.loads = loads;
  doc.visibilityState = 'visible';
  Object.defineProperty(doc, 'hidden', { get: () => doc.visibilityState === 'hidden' });
  const clock = makeClock();
  const calls = [];
  const errors = [];
  const notices = [];
  const shown = [];
  const storage = new Map();
  const window = new Target();
  doc.window = window;
  const entries = [{ url: current.href, state: { solRoute: { id: 'e0', owner: 'router' } } }];
  let index = 0;
  const traverse = (to) => {
    const before = new URL(current.href);
    index = to;
    location.set(entries[index].url);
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
    go(steps) { traverse(index + steps); },
  };
  window.scrollY = 0;
  window.scrollTo = (_x, y) => { window.scrollY = y; };
  window.location = location;
  window.crypto = require('crypto').webcrypto;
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
  const escapeHtml = (value) => String(value ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;');
  window.AppServices = {
    escapeHtml,
    notifications: {
      show(notice) { notices.push(notice); shown.push(notice); return shown.length; },
      dismiss(id) { const at = notices.indexOf(shown[id - 1]); if (at >= 0) notices.splice(at, 1); },
    },
    // As app.js has it: rests with the page, and asks once on its return.
    visibleInterval(fn, ms) {
      let timer = null;
      const start = () => { timer ??= window.setInterval(fn, ms); };
      const pause = () => { window.clearInterval(timer); timer = null; };
      const stop = window.solContinuity.onReturn(() => { start(); return fn(); }, { onRest: pause });
      if (!window.solContinuity.resting()) start();
      return () => { pause(); stop(); };
    },
  };
  window.JournalFormat = { day: (key) => `day ${key}`, entityType: (type) => String(type || '').toLowerCase(), eraseArgs: (key) => [['when', 'date'], ['erase_day', `day ${key}`]], time: (ms) => `at ${ms}`, stream: (s) => `stream ${s}`, duration: (s) => `${s} s` };
  window.JournalClock = { today: () => '20261116', dayKey: () => '20261201', placeNote() {} };
  window.CONVEY_COPY = { RELOAD_HINT: 'reload to try again.' };
  window.SurfaceState = {
    loading: ({ text }) => `<p class="loading">${text}</p>`,
    error: ({ heading }) => `<div><p class="surface-error">${heading}</p><button type="button" class="surface-state-retry">try again</button></div>`,
    serverMessageFrom: (error) => error?.serverMessage || '',
  };
  window.Drawer = {
    formatLine: (text) => escapeHtml(text),
    render: (options) => `<details class="drawer"><summary>${escapeHtml(options.line || '')}</summary>${options.bodyHtml || ''}</details>`,
    preserveOpen: (_mount, fn) => fn(),
  };
  window.BackupErase = {
    forgets: 0,
    async row() { return null; },
    attach() {}, detach() {},
    chosen: () => false, chosenIn: () => false,
    receipt: () => '', receiptIn: () => '',
    warn() {},
    forget() { this.forgets += 1; },
  };
  // The backup view's own help and error, as it draws them.
  window.BackupStatus = {
    helpAction: (help, heading) => {
      const action = window.document.createElement('button');
      action.className = 'backup-way-out-help';
      action.asks = { help, heading };
      return action;
    },
    errorDetails: (errors) => {
      const details = window.document.createElement('details');
      const summary = window.document.createElement('summary');
      details.append(summary);
      details.holds = errors;
      return details;
    },
  };
  // No originals wait in the trash. trash_dom.js runs the shell's own.
  window.EraseOriginals = { ask: () => ({ node: window.document.createElement('div'), ready: true, warns: '', drop() {} }) };
  window.convey = { copyToClipboard: async () => {} };
  window.logError = (error, context) => { errors.push({ error, context }); };
  window.ConveyModalLayer = { reconciles: 0, reconcile() { this.reconciles += 1; } };
  // The link, which a case loses and finds again.
  const linkHeard = new Set();
  window.appEvents = {
    buildChanged: () => false,
    lost: false,
    linkLost: () => window.appEvents.lost,
    onLink(fn) { linkHeard.add(fn); return () => linkHeard.delete(fn); },
    verify: async () => !window.appEvents.lost,
    checkLink: async () => !window.appEvents.lost,
    heartbeatLate: () => false,
    want: () => () => {},
    setLost(lost) { window.appEvents.lost = lost; linkHeard.forEach((fn) => fn(lost)); },
  };
  window.SolQuestion = { asked: 0, yes: false, async ask() { this.asked += 1; return this.yes || null; } };
  window.__SOL_ENTRY_TABLE__ = { views: {
    settings: { contract: true, fragment: '/app/settings/workspace', scripts: [], styles: [] },
    home: { contract: true, fragment: '/app/home/workspace', scripts: [], styles: [] },
  } };
  window.solShellData = { apps: [
    { name: 'settings', label: 'settings', workspace_url: '/app/settings/workspace' },
    { name: 'home', label: 'home', workspace_url: '/app/home/workspace' },
  ] };

  const serve = answers || journal();
  const ask = (url, opts) => new Promise((resolve, reject) => {
    const u = new URL(url, current.href);
    const call = {
      url: u.pathname + u.search,
      method: String(opts?.method || 'GET').toUpperCase(),
      opts,
      body: opts?.body,
      keepalive: !!opts?.keepalive,
      aborted: false, settled: false,
      answer(body, status = 200) {
        if (call.settled) return;
        call.settled = true;
        const text = JSON.stringify(body);
        resolve({
          ok: status < 400, status, statusText: '', redirected: false, url: u.href,
          headers: new Headers({ 'content-type': 'application/json' }),
          json: async () => JSON.parse(text),
          text: async () => { if (call.cut) throw new TypeError('network error'); return text; },
        });
      },
      fail(error) { if (!call.settled) { call.settled = true; reject(error); } },
    };
    if (opts?.signal) {
      const onAbort = () => { call.aborted = true; call.fail(abortError()); };
      if (opts.signal.aborted) onAbort();
      else opts.signal.addEventListener('abort', onAbort, { once: true });
    }
    calls.push(call);
    if (page.hold(call)) return;
    const value = serve(url, opts);
    Promise.resolve().then(() => (value === undefined ? call.answer({ error: 'not found' }, 404) : call.answer(value, page.status(call))));
  });
  window.fetch = (url, opts = {}) => ask(url, opts);

  parseInto(doc, doc.body, '<nav id="app-rail"><a id="rail-home" href="/app/home/">home</a><a id="rail-settings" href="/app/settings/">settings</a></nav><main id="main-content" tabindex="-1"></main><div id="view-announcer"></div>');
  const main = doc.getElementById('main-content');

  const page = {
    env, window, doc, main, clock, calls, errors, loads, notices, storage, openedUrls,
    holds: [],
    statuses: [],
    ready: [],
    hold(call) { return page.holds.some((t) => t(call)); },
    status(call) { const hit = page.statuses.find(([t]) => t(call)); return hit ? hit[1] : 200; },
    windowKeys: () => Object.keys(window).sort(),
    byId: (id) => doc.getElementById(id),
    q: (s) => doc.querySelector(s),
    qa: (s) => doc.querySelectorAll(s),
    // What the view gives the shell as it's left.
    kept: (about) => JSON.parse(JSON.stringify(window.SolViews.current().ctx.kept.save(about))),
    reads: (prefix) => calls.filter((c) => c.method === 'GET' && c.url.startsWith(prefix)),
    writes: () => calls.filter((c) => c.method !== 'GET'),
    held: () => calls.filter((c) => !c.settled),
    entries,
    entry: () => entries[index],
    place(name = 'settings') {
      main.replaceChildren();
      parseInto(doc, main, name === 'settings' ? window.JournalI18n.renderWorkspace(env.markup) : HOME_MARKUP);
    },
    loadScripts() {
      env.scripts.forEach(([name, source]) => vm.runInContext(source, context, { filename: name }));
    },
    async mount() {
      page.ready = [];
      page.view = await window.SolViews.mount('settings', { reportReady: (s) => page.ready.push(s) });
      await settle();
      return page.view;
    },
    leave(next = '/app/home/') {
      window.history.pushState({ solRoute: { id: 'r' + entries.length, owner: 'router' } }, '', next);
      window.SolViews.dispose();
      main.replaceChildren();
      parseInto(doc, main, HOME_MARKUP);
    },
    async arrive(addressAgain = '/app/settings/') {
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
    shownModals() {
      return ['ownerVoiceConsentModal', 'facesClearModal', 'customActivityModal', 'iconPickerModal', 'colorPickerModal', 'cleanupModal', 'facetDeleteModal', 'trashConfirmModal', 'cleanupLogsModal', 'facetCreateModal']
        .filter((id) => { const m = doc.getElementById(id); return m && m.style.display && m.style.display !== 'none'; });
    },
  };

  const placeView = async (name) => {
    window.SolViews.dispose();
    page.place(name);
    window.solRouter.placed(main);
    page.ready = [];
    page.view = await window.SolViews.mount(name, { reportReady: (s) => page.ready.push(s) });
  };
  window.mountWorkspaceFragment = async (_url, options = {}) => {
    if (options.signal?.aborted) return;
    const place = () => placeView(options.appName);
    if (typeof options.swap === 'function') await options.swap(place);
    else await place();
  };
  // Where a move has the next view ready before this one goes.
  window.readFragment = async () => '';
  window.prepareView = async (app) => ({ place: () => placeView(app.name) });
  window.__solEarlyRoute = () => ({ reads: {}, stats: {} });

  window.top = window;
  window.navigator = window.navigator || { userAgent: 'Mozilla/5.0' };
  window.open = (url) => {
    const popup = { closed: false, opener: null, location: { href: url, replace(next) { this.href = next; } }, close() { this.closed = true; } };
    openedUrls.push(popup);
    return popup;
  };
  // The time of day moves with the clock.
  const started = Date.now();
  class PageDate extends Date {
    constructor(...args) { super(...(args.length ? args : [started + clock.now()])); }
    static now() { return started + clock.now(); }
  }
  const context = vm.createContext({
    window, document: doc, location, history: window.history, sessionStorage: window.sessionStorage,
    URL, URLSearchParams, AbortController, AbortSignal, DOMException, WeakMap, WeakRef, Map, Set, Promise,
    crypto: { randomUUID: () => require('crypto').randomUUID() },
    navigator: window.navigator,
    console, Math, Number, String, Object, Array, Boolean, Date: PageDate, Intl, JSON, Error, TypeError, ReferenceError, RegExp, Symbol, Infinity, Headers, Request, Response, CustomEvent: class {}, Event: class { constructor(type) { this.type = type; } },
    setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout,
    setInterval: clock.setInterval, clearInterval: clock.clearInterval,
    addEventListener: window.addEventListener.bind(window),
    performance: { mark() {}, clearMarks() {} },
    fetch: window.fetch,
    requestAnimationFrame: window.requestAnimationFrame,
    confirm: () => { throw new Error('browser confirm is forbidden'); },
    module: undefined,
  });
  context.self = window;
  loadWindowCatalog(context);
  const plainFormat = window.JournalFormat;
  vm.runInContext(fs.readFileSync(path.join(env.shellDir, 'date_format.js'), 'utf8'), context);
  window.JournalFormat = { ...plainFormat, clockSpan: window.JournalFormat.clockSpan };
  for (const name of ['api.js', 'store.js', 'continuity.js', 'moves.js', 'views.js', 'writes.js', 'router.js', 'focus.js', 'journal-web-host.js']) {
    // The router needs it where the shell has it.
    if (name === 'moves.js' && !fs.existsSync(path.join(env.shellDir, name))) continue;
    vm.runInContext(fs.readFileSync(path.join(env.shellDir, name), 'utf8'), context);
  }
  // Coming back: the shell gives the view what it saved as it was left (places.js).
  if (place) {
    vm.runInContext(fs.readFileSync(path.join(env.shellDir, 'places.js'), 'utf8'), context);
    // The next page settings opens by itself isn't given it again.
    let arrived = place;
    window.solPlaces = { ...window.solPlaces, arrivingControl: () => placeControl, arriving() { const one = arrived; arrived = null; return one; } };
  }
  if (nativeV1Capability) {
    window[window.solstoneJournalWebHost.javascriptCapability] = 1;
  }
  if (journalHost) {
    window[window.solstoneAuthContract.capability] = journalHost;
  }
  for (const name of ['external-navigation.js', 'oauth-broker.js']) {
    vm.runInContext(fs.readFileSync(path.join(env.shellDir, name), 'utf8'), context);
  }
  window.SolViews.register('home', { mount: (ctx) => { ctx.ready('content'); return () => {}; } });
  window.solRouter.start('settings');
  page.context = context;
  return page;
}

function flush() {
  return new Promise((resolve) => setImmediate(resolve));
}

async function settle() {
  for (let i = 0; i < 16; i += 1) await flush();
}

async function boot(env, address, { before = () => {}, ...options } = {}) {
  const p = makePage(env, address, options);
  before(p);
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

// The shell can start to listen at the first change it sends, and goes on.
async function firstChange(p) {
  await p.window.apiJson('/app/settings/api/none', { method: 'POST', body: '{}' }).catch(() => {});
  p.calls.length = 0;
}

function listenerCounts(p) {
  return [p.window.listenerCount(), p.doc.listenerCount(), p.main.listenerCount()];
}

function activeSection(p) {
  const section = p.q('.settings-section.active');
  return section ? section.id : null;
}

const GONE = ['mountSettings', 'switchSection', 'initSettingsWorkspace', 'loadConfig', 'loadTrash', 'saveField',
  'reportSettingsReady', 'configData', 'VALID_SECTIONS', 'settingsAbout', 'loadGranola', 'facetDialog', 'FACET_DELETE_COPY'];

// What the journal of the lost-reply cases holds besides its config.
// What the stand-in journal keeps besides its settings: speech and text packs,
// faces and what was removed.
const activityIn = (id, extra = {}) => ({ id, name: id, description: `about ${id}`, instructions: '', priority: 'normal', always_on: false, ...extra });
const clueIn = (name) => ({ entity_id: name.toLowerCase(), name, entity_type: 'Person', notes: 1, latest_observed_at: 1, total_notes: 1, other_facets: [] });
const PACKS_BINDING = '7f3a1c2d4e5f60718293a4b5c6d7e8f9011223344556677889900aabbccddeef';
const KEPT_MORE = () => ({
  transcribe: {
    backends: [{ name: 'parakeet', label: 'parakeet' }, { name: 'whisper', label: 'whisper' }],
    parakeet_embedded: false,
    speech_language: {
      schema_version: 1, configured_mode: 'follow', configured_tag: null, journal_language_raw: 'en-US',
      effective_tag: 'en-US', effective_autonym: 'English', active_lane: 'local', target_eligible: true,
      offer_state: 'baseline', route_tier: 'baseline', route_eligibility: { local: 'baseline', confidential: 'not_offered' },
      readiness: { state: 'ready', usable_now: true, update_status: 'none', waiting_count: 0 },
      options: [{ tag: 'en-US', autonym: 'English', tier: 'baseline', offer_state: 'baseline' }, { tag: 'te', autonym: 'te', tier: 'ga', offer_state: 'ga', model_bytes: 1000000, total_bytes_complete: true }],
    },
    speech_packs: {
      schema_version: 1, journal_binding_id: PACKS_BINDING, auto_download: true, suppressed_languages: [], metered_connection: 'unmetered',
      metered_detection_supported: true, total_disk_used_bytes: 0,
      packs: [{
        tag: 'te', autonym: 'te', tier: 'ga', offer_state: 'ga', shared_with_offered_tags: [], shared_with_other_journals: false,
        state: 'not_installed_manual', usable_now: false, predecessor_usable: false, update_status: 'none', suppressed: false, waiting_count: 0,
        model_bytes: 1000000, incremental_bytes: 1000000, bytes_received: 0, bytes_total: 1000000, total_bytes_complete: true, resumable_bytes: 0,
        disk_used_bytes: 0, reclaimable_bytes: 0, peak_install_bytes: 2000000, rollback_available: false, notices_available: true, operation_id: null,
      }],
    },
  },
  ocr: {
    applicable: true, read_only: false, pack_id: 'te', language_tag: 'te', total_bytes: 1000000, downloaded_bytes: 0, resumable_bytes: 0,
    disk_used_bytes: 0, reclaimable_bytes: 0, auto_download: false, shared_with_other_journals: false, notice_available: true,
    journal_binding_id: PACKS_BINDING, metered_connection: 'unmetered', state: 'not_installed', operation_id: null,
  },
  removals: { entries: [], total: 0 },
  trash: { erase_after_days: 7, items: [trashItem('t1'), trashItem('t2'), trashItem('t3')], backups: { set_up: true, available: true, setting: false, state: 'idle', pending: 0 } },
  logs: 4,
  facets: [
    { id: 'f1', name: SLUG, title: 'Work', color: '#cc0000', emoji: '', icon: '', muted: false, description: '', clues: ['Alice', 'Bob'] },
    { id: 'f2', name: 'home', title: 'Home', color: '#00cc00', emoji: '', icon: '', muted: false, description: '', clues: ['Cleo'] },
  ],
  activities: [activityIn('meeting'), activityIn('coding')],
  alerts: { items: [{ label: 'phone', this_device: true, registered_at: '2026-04-05T12:00:00Z', handle: 'a'.repeat(32), paused: false }] },
});
const readMore = (kept, path) => {
  if (path === '/app/settings/api/transcribe') {
    const { language, speech_packs: packs } = kept.config.transcribe;
    kept.transcribe.speech_packs.auto_download = packs?.auto_download !== false;
    if (language) Object.assign(kept.transcribe.speech_language, { configured_mode: 'explicit', configured_tag: language });
    return kept.transcribe;
  }
  if (path === '/app/settings/api/ocr-packs') return kept.ocr;
  if (path === '/app/settings/api/storage/removals') return kept.removals;
  if (path === '/app/settings/api/trash') return { ...kept.trash, erase_after_days: kept.config.trash?.erase_after_days ?? 7, backups: { ...kept.trash.backups, setting: kept.config.trash?.erase_from_backups === true } };
  if (path === '/api/push/paired-alerts') return kept.alerts;
  if (path === '/app/settings/api/facets') return { facets: kept.facets };
  if (path === '/app/settings/api/facets/clues') {
    return { cap: 20, active_facet_count: kept.facets.length, muted_facets: [], facets: kept.facets.map((facet) => ({ ...facet, icon_svg: null, attached_count: facet.clues.length, has_principal: false, listed: facet.clues.map(clueIn), waiting: [], shared: [] })) };
  }
  if (path === '/app/entities/api/types') return { types: ['Person', 'Tool'] };
  const facet = kept.facets.find(({ name }) => path === `/app/settings/api/facet/${name}`);
  if (facet) return { facet: facet.name, config: facet };
  if (path === `/app/settings/api/facet/${SLUG}/activities`) return { activities: kept.activities, defaults: [activityIn('meeting'), activityIn('coding'), activityIn('email')] };
  if (path === '/app/settings/api/transcribe/owner-voice') return { available: true, today: { left_out_s: 0, recordings: 0 }, pending_deletions: 0 };
  return undefined;
};
const packAnswer = (pack, action, ready, off) => {
  if (action === 'install' || action === 'retry') Object.assign(pack, { state: 'downloading', operation_id: 'op:new' });
  if (action === 'cancel') Object.assign(pack, { state: off, operation_id: null });
  if (action === 'remove') { Object.assign(pack, { state: off, operation_id: null }, ready); return { removed: true, reclaimed_bytes: 5000000 }; }
  return { ...pack, status: pack.state };
};
const pruned = (dry, files) => ({ enabled: true, dry_run: dry, files_deleted: files, dirs_deleted: 0, retention_log: { lines_removed: 0 } });
// The history names a thing that left the trash by its item.
const leftTrash = (kept, event, id, kind = 'segment') => {
  kept.trash.items = kept.trash.items.filter((item) => item.id !== id);
  kept.removals.entries.unshift({ id: `op-${event}-${id}-u1`, operation: 'op', event, at: '2026-07-10T12:00:00Z', action: event === 'recovered' ? 'recover' : 'erase', surface: 'web', unit: { kind } });
};
const commitMore = (kept, call, sent) => {
  const act = call.url.match(/^\/app\/settings\/api\/trash\/([a-z]+)$/)?.[1];
  if (act) {
    const done = sent.ids;
    done.forEach((id) => leftTrash(kept, act === 'recover' ? 'recovered' : 'erased', id));
    return { done, failed: [] };
  }
  if (call.url === '/app/settings/api/storage/prune-logs') {
    const files = kept.logs;
    kept.logs = 0;
    return pruned(false, files);
  }
  if (call.url === '/app/settings/api/storage/list') return { marked: [{}, {}], standing_total: 2 };
  if (call.url === '/api/notifications/test') return { v: 1, requested: true, id: 'b'.repeat(32) };
  if (call.url === '/app/settings/api/facet') {
    kept.facets.push({ id: 'f9', name: 'lab-new', emoji: '', icon: '', muted: false, description: '', clues: [], ...sent });
    return { success: true, facet: 'lab-new' };
  }
  const [, slug, part, id] = call.url.match(/^\/app\/settings\/api\/facet\/([^/]+)(\/activities)?(?:\/([^/]+))?$/) || [];
  if (part) {
    const at = kept.activities.findIndex((activity) => activity.id === id);
    if (call.method === 'DELETE') kept.activities.splice(at, 1);
    else if (id) Object.assign(kept.activities[at], sent);
    else kept.activities.push(activityIn(sent.id || 'own', sent));
    return { success: true, activity: id ? kept.activities[at] : kept.activities.at(-1) };
  }
  if (slug) {
    const facet = kept.facets.find(({ name }) => name === slug);
    if (call.method === 'PUT') return { success: true, config: Object.assign(facet, sent) };
    kept.facets = kept.facets.filter((other) => other !== facet);
    kept.trash.items = [{ ...trashItem('gone-facet'), kind: 'facet', name: slug, label: facet.title, trashed_at: '2026-07-10T12:00:00Z' }, ...kept.trash.items];
    if (sent.erase) leftTrash(kept, 'erased', 'gone-facet', 'facet');
    return { success: true, erased: sent.erase === true, trash: { id: 'gone-facet', erase_at: '2099-11-15T00:00:00.000Z' } };
  }
  const facetOf = (name) => kept.facets.find((facet) => facet.name === name);
  if (call.url === '/app/entities/api/move') {
    facetOf(sent.from_facet).clues = facetOf(sent.from_facet).clues.filter((name) => name !== sent.entity);
    facetOf(sent.to_facet).clues.push(sent.entity);
    return { success: true };
  }
  const [, into, , out] = call.url.match(/^\/app\/entities\/api\/([^/]+)(\/entity\/([^/]+))?$/) || [];
  if (out) facetOf(into).clues = facetOf(into).clues.filter((name) => name.toLowerCase() !== out);
  else if (into) facetOf(into).clues.push(sent.name);
  if (call.url === '/api/push/paired-alerts') {
    kept.alerts.items[0].paused = sent.paused;
    return kept.alerts;
  }
  const [, kind, action] = call.url.match(/\/api\/(speech|ocr)-packs\/([a-z]+)$/) || [];
  if (kind === 'speech') return packAnswer(kept.transcribe.speech_packs.packs[0], action, { usable_now: false, suppressed: true }, action === 'remove' ? 'suppressed' : 'not_installed_manual');
  if (kind === 'ocr') return packAnswer(kept.ocr, action, {}, action === 'remove' ? 'removed' : 'not_installed');
  if (call.url === '/app/entities/api/journal/faces/clear') {
    kept.removals.entries.unshift({ id: `gone-${kept.removals.entries.length + 1}`, operation: 'op', event: 'removed', at: '2026-07-10T12:00:00Z', action: 'faces_wipe', surface: 'web', unit: { kind: 'faces' } });
    return { removed: 3 };
  }
  return { success: true };
};
const CHANGES_MORE = ({ tick, picked, typed, lineOf }) => {
  const speechPack = (kept) => kept.transcribe.speech_packs.packs[0];
  const pack = (p, action) => p.q(`.speech-pack-row[data-pack-tag="te"] [data-pack-action="${action}"]`);
  const packLine = (p) => p.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-status"]')?.textContent || '';
  const ocr = (p, action) => p.byId('ocrPackStatus').querySelector(`[data-ocr-action="${action}"]`);
  const ocrState = (p) => p.byId('ocrPackStatus').getAttribute('data-ocr-pack-state');
  const speechWords = (p) => p.window.JournalI18n.render('journal.window.settings.speech.packs.error.unavailable');
  const ocrWords = (p) => p.window.JournalI18n.render('journal.window.settings.ocr.packs.error.unavailable');
  const installed = { state: 'ready', usable_now: true, disk_used_bytes: 1000000, reclaimable_bytes: 1000000, operation_id: 'op:1' };
  const own = (reason) => (p, mode) => (mode === 'revoked' ? 'access ended' : reason(p));
  const WORK = `facets/${SLUG}`;
  const where = (p) => new URL(p.entry().url).pathname;
  const receiptWords = (p, id) => p.window.JournalI18n.render(`journal.window.settings.consent.facet.delete.copy.${id}`);
  const activityIds = (p) => p.qa('#attachedActivitiesList .activity-item').map((row) => row.dataset.id).join(' ');
  const clueNames = (p) => p.qa('#facetCluesListed .clues-row-name').map((el) => el.textContent).join(' ');
  const clueAct = async (p, act) => {
    // One that didn't go stays ticked, and goes again from the bar.
    p.press(p.byId(act === 'move' ? 'facetCluesPickMove' : 'facetCluesPickKeepOut') || p.qa('#facetCluesListed .clues-row-actions button')[act === 'move' ? 0 : 1]);
    p.clock.advance(20);
    await settle();
  };
  const deleteFacet = async (p) => {
    p.press(p.byId('facetDeleteBtn'));
    p.clock.advance(20);
    await settle();
    p.press(p.byId('facetDeleteModalConfirm'));
  };
  const trashed = (p) => p.qa('#trashList input[type="checkbox"]').map((box) => box.dataset.trashId).join(' ');
  const trashWords = (p, id) => p.window.JournalI18n.render(`journal.window.settings.consent.trash.copy.${id}`);
  const fromTrash = async (p, id) => {
    const box = p.qa('#trashList input[type="checkbox"]').find((el) => el.dataset.trashId === 't2');
    if (id !== 'trashEmptyBtn' && !box.checked) tick(p, box);
    p.press(p.byId(id));
    p.clock.advance(20);
    await settle();
    if (id !== 'trashRecoverBtn') p.press(p.byId('trashConfirmErase'));
  };
  const cleanup = async (p, dialog, opener) => {
    if (p.byId(dialog).style.display === 'block') return;
    p.press(p.byId(opener));
    p.clock.advance(20);
    await settle();
  };
  return {
    'where speech is processed': { at: '#transcription', same: true, given: (kept) => { kept.transcribe.parakeet_embedded = true; }, press: (p) => picked(p, p.byId('field-transcribe-processing'), 'confidential'), shows: (p) => p.byId('field-transcribe-processing').value === 'confidential' && !p.byId('field-transcribe-processing').disabled, keeps: (p) => p.byId('field-transcribe-processing').value === 'default' && !p.byId('field-transcribe-processing').disabled },
    'the transcriber': { at: '#transcription', same: true, press: (p) => picked(p, p.byId('field-transcribe-backend'), 'whisper'), shows: (p) => p.q('.status-saved') && p.byId('field-transcribe-backend').value === 'whisper', keeps: (p) => p.byId('field-transcribe-backend').value === 'parakeet' },
    'its device': { at: '#transcription', same: true, press: (p) => picked(p, p.byId('field-parakeet-device'), 'cpu'), shows: (p) => p.q('.status-saved') && p.byId('field-parakeet-device').value === 'cpu', keeps: (p) => p.byId('field-parakeet-device').value === 'auto' },
    'the spoken language': { at: '#transcription', same: true, press: (p) => picked(p, p.byId('field-transcribe-language'), 'te'), shows: (p) => lineOf(p, 'transcribeLanguageReceipt') === p.window.JournalI18n.render('journal.window.settings.spoken.language.saved'), keeps: (p) => p.byId('field-transcribe-language').value === 'follow' },
    'leaving out other voices': { at: '#transcription', same: true, press: async (p) => { tick(p, p.byId('ownerVoiceOnly')); await settle(); p.press(p.byId('ownerVoiceConsentConfirm')); }, shows: (p) => p.byId('ownerVoiceOnly').checked && p.q('.status-saved'), keeps: (p) => !p.byId('ownerVoiceOnly').checked && !p.byId('ownerVoiceOnly').disabled },
    'faces': { at: '#vision', same: true, press: (p) => tick(p, p.byId('facesEnabled')), shows: (p) => !p.byId('facesEnabled').checked && p.q('.status-saved'), keeps: (p) => p.byId('facesEnabled').checked && !p.byId('facesEnabled').disabled },
    'erasing faces': { at: '#vision', anew: true, given: (kept) => { kept.config.faces = { enabled: false }; }, press: async (p) => { p.press(p.byId('facesClearBtn')); await settle(); p.press(p.byId('facesClearConfirm')); }, shows: (p) => p.byId('facesClearResult').textContent, refusal: [{ error: 'faces are on', reason_code: 'faces_enabled' }, 409], reason: own((p) => p.window.JournalI18n.render('journal.window.settings.settings.copy.text.profile.pic.suggestions.are.on.so')) },
    'automatic speech downloads': { at: '#transcription', same: true, press: (p) => tick(p, p.byId('speechPacksAutoDownload')), shows: (p) => !p.byId('speechPacksAutoDownload').checked && lineOf(p, 'speechPacksPolicyReceipt'), keeps: (p) => p.byId('speechPacksAutoDownload').checked },
    'a speech download': { at: '#transcription', press: (p) => p.press(pack(p, 'install')), shows: (p) => p.q('.speech-pack-row').dataset.packState === 'downloading' && packLine(p), reason: own(speechWords) },
    'a speech download stopped': { at: '#transcription', given: (kept) => Object.assign(speechPack(kept), { state: 'downloading', operation_id: 'op:1' }), press: (p) => p.press(pack(p, 'cancel')), shows: (p) => p.q('.speech-pack-row').dataset.packState === 'not_installed_manual' && packLine(p), reason: own(speechWords) },
    'a speech pack taken off': { at: '#transcription', given: (kept) => Object.assign(speechPack(kept), installed), press: async (p) => { if (!pack(p, 'confirm-remove')) p.press(pack(p, 'open-remove')); await settle(); p.press(pack(p, 'confirm-remove')); }, shows: (p) => p.q('.speech-pack-row').dataset.packState === 'suppressed', reason: own(speechWords) },
    'a text download': { at: '#profile', press: (p) => p.press(ocr(p, 'download')), shows: (p) => ocrState(p) === 'downloading', reason: own(ocrWords) },
    'a text download stopped': { at: '#profile', given: (kept) => Object.assign(kept.ocr, { state: 'downloading', operation_id: 'op:1' }), press: (p) => p.press(ocr(p, 'cancel')), shows: (p) => ocrState(p) === 'not_installed', reason: own(ocrWords) },
    'days in the trash': { at: '#trash', same: true, press: (p) => typed(p, 'trashEraseAfterDays', '9'), shows: (p) => p.q('.status-saved'), keeps: (p) => p.byId('trashEraseAfterDays').value === '9' },
    'taking erased things out of backups': { at: '#trash', same: true, press: (p) => tick(p, p.byId('trashBackupsSetting')), shows: (p) => p.byId('trashBackupsSetting').checked && lineOf(p, 'trashBackupsNote') === trashWords(p, 'settingnoteon.erase.now.starts.ticked.and.what'), keeps: (p) => !p.byId('trashBackupsSetting').checked && lineOf(p, 'trashBackupsNote') === trashWords(p, 'settingnoteoff.erase.now.shows.the.choice.unticked') },
    'an erase': { at: '#trash', press: (p) => fromTrash(p, 'trashEraseBtn'), shows: (p) => trashed(p) === 't1 t3' && lineOf(p, 'trashResult'), keeps: (p) => trashed(p) === 't1 t2 t3', reason: own((p) => trashWords(p, 'erasefailedone.couldn.t.erase.that.so.it')) },
    'a recover': { at: '#trash', press: (p) => fromTrash(p, 'trashRecoverBtn'), shows: (p) => trashed(p) === 't1 t3' && lineOf(p, 'trashResult'), keeps: (p) => trashed(p) === 't1 t2 t3', reason: own((p) => trashWords(p, 'recoverfailedone.couldn.t.recover.that.so.it')) },
    'an empty trash': { at: '#trash', press: (p) => fromTrash(p, 'trashEmptyBtn'), shows: (p) => trashed(p) === '' && lineOf(p, 'trashResult'), keeps: (p) => trashed(p) === 't1 t2 t3', reason: own((p) => trashWords(p, 'emptyfailed.couldn.t.empty.the.trash.what')) },
    'logs deleted now': { at: '#storage', press: async (p) => { await cleanup(p, 'cleanupLogsModal', 'cleanupLogsBtn'); if (p.byId('cleanupLogsConfirmBtn').disabled) p.press(p.byId('cleanupLogsPreviewBtn')); await settle(); p.press(p.byId('cleanupLogsConfirmBtn')); }, shows: (p) => p.byId('cleanupLogsModal').style.display === 'none', keeps: (p) => p.byId('cleanupLogsModal').style.display !== 'none' && !p.byId('cleanupLogsConfirmBtn').disabled },
    'a notice paused': { at: '#notices', same: true, press: (p) => p.press(p.q('[data-notice-pause]')), shows: (p) => p.q('[data-notice-pause]').getAttribute('data-notice-paused') === 'true', keeps: (p) => p.q('[data-notice-pause]').getAttribute('data-notice-paused') === 'false', refusal: [{ error: 'the journal says why', reason_code: 'not_current' }, 409] },
    'a facet added': { at: '#facets', press: async (p) => {
      if (p.byId('facetCreateModal').style.display !== 'block') p.press(p.qa('.facets-list-action')[0]);
      await settle();
      p.byId('facetCreateName').value = 'lab new';
      p.doc.dispatch(p.byId('facetCreateForm'), { type: 'submit' });
    }, shows: (p) => where(p) === '/app/settings/facets/lab-new', keeps: (p) => p.byId('facetCreateModal').style.display === 'block' && p.byId('facetCreateName').value === 'lab new' },
    "a facet's name": { at: WORK, same: true, press: (p) => {
      const input = p.byId('facetTitleInput');
      input.select = () => {};
      if (input.style.display !== 'block') p.press(p.byId('facetTitleDisplay'));
      input.value = 'work now';
      p.doc.dispatch(input, { type: 'blur', bubbles: false });
    }, shows: (p) => p.byId('facetTitleDisplay').textContent === 'work now' && p.byId('facetTitleInput').style.display !== 'block', keeps: (p) => p.byId('facetTitleInput').value === 'work now' && p.byId('facetTitleInput').style.display === 'block' },
    "a facet's mute": { at: WORK, same: true, press: (p) => p.press(p.byId('facetMuteAction')), shows: (p) => p.byId('facetMuteToastUnmute'), keeps: (p) => !p.byId('facetMuteToastUnmute') },
    'an activity added': { at: `${WORK}#activities`, press: (p) => p.press(p.qa('#defaultActivitiesList .activity-chip').find((chip) => chip.dataset.id === 'email')), shows: (p) => activityIds(p) === 'meeting coding email', keeps: (p) => activityIds(p) === 'meeting coding' },
    "an activity's priority": { at: `${WORK}#activities`, same: true, press: (p) => picked(p, p.qa('.activity-priority')[0], 'high'), shows: (p) => p.qa('.activity-priority')[0].value === 'high', keeps: (p) => p.qa('.activity-priority')[0].dataset.saved === 'normal' && p.qa('.activity-priority')[0].value !== 'high' },
    "an activity's description": { at: `${WORK}#activities`, same: true, press: async (p) => {
      const made = p.doc.createElement;
      p.doc.createElement = (tag) => Object.assign(made.call(p.doc, tag), { select() {} });
      if (!p.q('.activity-desc-input')) p.press(p.qa('.activity-desc-editable')[0]);
      p.q('.activity-desc-input').value = 'mine';
      p.doc.dispatch(p.q('.activity-desc-input'), { type: 'blur', bubbles: false });
    }, shows: (p) => p.qa('.activity-desc-editable')[0].textContent === 'mine' && !p.q('.activity-desc-input'), keeps: (p) => p.q('.activity-desc-input').value === 'mine' },
    'an activity taken out': { at: `${WORK}#activities`, press: (p) => p.press(p.qa('.activity-remove')[0]), shows: (p) => activityIds(p) === 'coding', keeps: (p) => activityIds(p) === 'meeting coding' },
    'an activity of their own': { at: `${WORK}#activities`, press: async (p) => {
      if (p.byId('customActivityModal').style.display !== 'block') p.press(p.byId('addCustomActivityBtn'));
      await settle();
      p.byId('customActivityName').value = 'gardening';
      p.press(p.byId('saveCustomActivityBtn'));
    }, shows: (p) => activityIds(p) === 'meeting coding own', keeps: (p) => p.byId('customActivityName').value === 'gardening' && p.byId('customActivityModal').style.display === 'block' },
    'a clue moved': { at: `${WORK}#clues`, press: async (p) => { await clueAct(p, 'move'); p.press(p.byId('facetCluesMoveConfirm')); }, shows: (p) => clueNames(p) === 'Bob', keeps: (p) => clueNames(p) === 'Alice Bob' },
    'a clue kept out': { at: `${WORK}#clues`, press: async (p) => { await clueAct(p, 'keep_out'); p.press(p.byId('facetCluesKeepOutConfirm')); }, shows: (p) => clueNames(p) === 'Bob', keeps: (p) => clueNames(p) === 'Alice Bob', refusal: null },
    'a facet put in the trash': { at: WORK, press: (p) => deleteFacet(p), shows: (p) => where(p) === '/app/settings/' && p.notices.at(-1).buttons.length === 2, unsure: (p) => receiptWords(p, 'message.it.may.already.be.in.the'), reason: (p) => receiptWords(p, 'message.it.s.still.in.your.journal') },
    'a text pack taken off': { at: '#profile', given: (kept) => Object.assign(kept.ocr, installed), press: async (p) => { if (!ocr(p, 'confirm-remove')) p.press(ocr(p, 'open-remove')); await settle(); p.press(ocr(p, 'confirm-remove')); }, shows: (p) => ocrState(p) === 'removed', reason: own(ocrWords) },
  };
};

// Run from facets_dom.js: answers with the number of cases.
module.exports = async function settingsContractCases(crateDir) {
  const workspace = fs.readFileSync(path.join(crateDir, 'assets/workspace.html'), 'utf8');
  const inline = [...workspace.matchAll(/<script>([\s\S]*?)<\/script>/g)].map((m) => m[1]);
  const settingsJs = fs.readFileSync(path.join(crateDir, 'assets/settings.js'), 'utf8');
  const markup = workspace.replace(/<style>[\s\S]*?<\/style>/g, '').replace(/<script[\s\S]*?<\/script>/g, '').replace(/<!--[\s\S]*?-->/g, '');
  const shellDir = path.join(crateDir, '../solstone-core-convey-shell/assets/static');
  // In the fragment's order: settings.js, then the view's script.
  const env = { markup, shellDir, scripts: [['settings.js', settingsJs], ['workspace.html', inline[inline.length - 1]]] };
  const viewScript = inline[inline.length - 1];
  const mountSource = viewScript.slice(viewScript.indexOf('function mountSettings(ctx) {'));

  await test('the fragment is a contract view with its first read, and no handler naming a global', async () => {
    assert.ok(workspace.includes('<!-- view-contract -->'), 'the view-contract marker');
    assert.ok(workspace.startsWith('<!-- first-read: /app/settings/ -> /app/settings/api/state -->'), 'the first read is declared');
    assert.strictEqual(inline.length, 1, 'one inline script');
    const handlers = [...markup.matchAll(/ on(click|change|input|submit|keydown)="([^"]*)"/g)].map((m) => m[2]);
    assert.ok(handlers.every((h) => h === 'return false;'), `only form guards remain: ${handlers.filter((h) => h !== 'return false;').join(' | ')}`);
    assert.ok(!/['`]api\//.test(mountSource), 'no relative api/ address in the mount');
    assert.ok(!/window\.setTimeout|window\.setInterval|history\.(push|replace)State|readyState|createViewReady/.test(mountSource), 'no page timer, history write, load check or ready of its own');
    assert.ok(!/(window|document)\.addEventListener/.test(mountSource), 'every listener outside the markup goes through ctx');
  });

  await test("every document member the mount reads is on its stand-in, which has no listener of its own and is never handed on", async () => {
    const offered = new Set(['getElementById', 'querySelector', 'querySelectorAll', 'activeElement', 'body', 'visibilityState', 'contains', 'createElement', 'createTextNode']);
    const used = new Set([...mountSource.matchAll(/(?<![\w.])document\.([a-zA-Z]+)/g)].map((m) => m[1]));
    const missing = [...used].filter((name) => !offered.has(name));
    assert.ok(missing.length === 0, `not on the stand-in: ${missing.join(', ')}`);
    assert.ok(!/[(,]\s*document\s*[,)]/.test(mountSource), 'the stand-in is never passed as an argument');
  });

  await test('the scripts only register: nothing reads, draws, listens or starts a timer at load', async () => {
    const p = makePage(env);
    p.place();
    const before = listenerCounts(p);
    const keys = p.windowKeys();
    p.loadScripts();
    await settle();
    assert.strictEqual(p.calls.length, 0, 'no read at load');
    assert.strictEqual(p.clock.live(), 0, 'no timer at load');
    assert.deepStrictEqual(listenerCounts(p), before, 'no listener at load');
    assert.ok(p.window.SolViews.registered('settings'), 'settings is registered');
    const added = p.windowKeys().filter((k) => !keys.includes(k));
    assert.deepStrictEqual(added, ['SettingsRender'], 'only settings.js\'s renderer is made at load');
    GONE.forEach((name) => assert.ok(!(name in p.window) && !(name in p.context), `${name} is not a global`));
  });

  await test('the index mounts: its first read through the store, its sections, and ready once', async () => {
    const p = await boot(env, '/app/settings/');
    assert.deepStrictEqual(p.ready, ['content']);
    assert.strictEqual(p.reads('/app/settings/api/state').length, 1);
    assert.strictEqual(p.reads('/app/settings/api/config').length, 1, 'config reads after the state');
    assert.strictEqual(p.reads('/app/settings/api/storage').length, 0, 'storage scan defers until #storage opens');
    assert.strictEqual(p.reads('/app/settings/api/transcribe/owner-voice').length, 0, 'owner-voice defers until #transcription opens');
    assert.strictEqual(p.reads('/app/settings/api/trash').length, 0, 'trash defers until #trash opens');
    assert.strictEqual(p.byId('settings-index-view').hidden, false);
    assert.strictEqual(p.byId('settings-facet-detail-view').hidden, true);
    assert.ok(p.errors.length === 0, `no error: ${p.errors.map((e) => `${e.context?.context || e.context}: ${e.error?.message}`).join(' | ')}`);
  });

  await test("a facet's page mounts at its address: its two reads, its page, and ready once", async () => {
    const p = await boot(env, `/app/settings/facets/${SLUG}`);
    assert.deepStrictEqual(p.ready, ['content']);
    assert.strictEqual(p.reads(`/app/settings/api/facet/${SLUG}`).length >= 1, true);
    assert.strictEqual(p.byId('settings-facet-detail-view').hidden, false);
    assert.strictEqual(p.byId('settings-index-content').hidden, true);
    assert.strictEqual(p.reads('/app/settings/api/trash').length, 0, "a facet's page doesn't read the sections");
  });

  await test('mounted twice in one document, the index and a facet page each start fresh, and a mount adds nothing to window', async () => {
    const p = makePage(env, '/app/settings/');
    p.loadScripts();
    const keys = p.windowKeys();
    const base = listenerCounts(p);
    p.place();
    await p.mount();
    const once = listenerCounts(p);
    p.leave();
    await p.arrive('/app/settings/');
    assert.deepStrictEqual(listenerCounts(p), once, 'a second mount holds what the first did');
    assert.deepStrictEqual(p.ready, ['content']);
    p.leave();
    await p.arrive(`/app/settings/facets/${SLUG}`);
    assert.deepStrictEqual(p.ready, ['content']);
    assert.strictEqual(p.byId('settings-facet-detail-view').hidden, false);
    p.leave();
    assert.deepStrictEqual(listenerCounts(p), base, 'nothing is left after the last dispose');
    assert.deepStrictEqual(p.windowKeys(), keys, 'no mount added to window');
  });

  await test('dispose leaves no listener, timer, poll or read', async () => {
    const p = makePage(env, '/app/settings/');
    p.loadScripts();
    const base = listenerCounts(p);
    p.place();
    const view = await p.mount();
    const timersBefore = p.clock.live();
    p.leave();
    const held = view.ctx.held();
    assert.deepStrictEqual([held.listeners, held.timeouts, held.intervals, held.reads, held.undo], [0, 0, 0, 0, 0]);
    assert.deepStrictEqual(listenerCounts(p), base);
    assert.ok(p.clock.live() <= timersBefore, 'no timer of the view is left');
  });

  await test('a read out when settings goes is cut, and its late answer draws nothing', async () => {
    const p = makePage(env, '/app/settings/#trash');
    p.holds.push((call) => call.url === '/app/settings/api/trash');
    p.loadScripts();
    p.place();
    await p.mount();
    const list = p.byId('trashList');
    const read = p.calls.find((call) => call.url === '/app/settings/api/trash');
    assert.ok(read && !read.settled, 'the trash read is out');
    const drawn = list.textContent;
    p.leave();
    assert.ok(read.aborted, 'the read was aborted with the view');
    read.answer({ erase_after_days: 7, items: [trashItem('late')] });
    await settle();
    assert.ok(list.textContent === drawn, 'the late answer drew nothing into the gone markup');
    assert.strictEqual(p.errors.filter((e) => !/abort/i.test(String(e.error?.name || e.error?.message))).length, 0);
  });

  await test("a write out when settings goes finishes uncut, and its answer runs nothing", async () => {
    const p = makePage(env, '/app/settings/#trash');
    p.holds.push((call) => call.url === '/app/settings/api/trash/erase');
    p.loadScripts();
    p.place();
    await p.mount();
    const box = p.q('#trashList input[type="checkbox"]');
    box.checked = true;
    p.doc.dispatch(box, { type: 'change' });
    await settle();
    p.press(p.byId('trashEraseBtn'));
    await settle();
    p.press(p.byId('trashConfirmErase'));
    await settle();
    const erase = p.calls.find((call) => call.url === '/app/settings/api/trash/erase');
    assert.ok(erase && !erase.settled, 'the erase is out');
    const readsBefore = p.reads('/app/settings/api/trash').length;
    p.leave();
    assert.strictEqual(erase.aborted, false, 'the erase is not cut');
    erase.answer({ done: ['t1'], failed: [] });
    await settle();
    assert.strictEqual(p.reads('/app/settings/api/trash').length, readsBefore, 'no list read after the answer');
    assert.strictEqual(p.notices.length, 0, 'no notice after the answer');
    assert.deepStrictEqual(p.loads, [], 'no page load');
  });

  await test("a field's save not yet sent is sent when settings goes, once, and its answer runs nothing", async () => {
    const p = makePage(env, '/app/settings/#profile');
    p.holds.push((call) => call.method === 'PUT');
    p.loadScripts();
    p.place();
    await p.mount();
    const field = p.byId('field-name');
    field.value = 'a new name';
    p.doc.dispatch(field, { type: 'change' });
    p.doc.dispatch(field, { type: 'blur', bubbles: false });
    p.clock.advance(200);
    assert.strictEqual(p.writes().length, 0, 'not sent within its half second');
    p.leave();
    const writes = p.writes();
    assert.strictEqual(writes.length, 1, 'leaving sends it');
    assert.strictEqual(writes[0].url, '/app/settings/api/config');
    assert.deepStrictEqual(JSON.parse(writes[0].body), { section: 'identity', data: { name: 'a new name' } });
    p.clock.advance(1000);
    assert.strictEqual(p.writes().length, 1, 'and only once');
    writes[0].answer({ success: true, config: { identity: { name: 'a new name' } } });
    await settle();
    assert.strictEqual(p.errors.length, 0);
  });

  await test('retired #sync and #section-sync redirect to /app/sources/ before reading settings state', async () => {
    for (const hash of ['#sync', '#section-sync']) {
      const p = makePage(env, `/app/settings/${hash}`);
      p.statuses.push([(call) => call.url === '/app/settings/api/state', 500]);
      p.loadScripts();
      p.place();
      await p.mount();
      assert.deepStrictEqual(p.loads, [ORIGIN + '/app/sources/'], `${hash} replaces to /app/sources/`);
      assert.strictEqual(p.reads('/app/settings/api/').length, 0, `${hash} makes zero settings API reads before redirecting`);
      assert.strictEqual(p.byId('tab-sync'), null, 'sync tab is gone');
      assert.strictEqual(p.byId('section-sync'), null, 'sync section is gone');
      assert.strictEqual(p.byId('emailSyncPointer'), null, 'email sync pointer is gone');
      assert.strictEqual(p.byId('garminRunTrashModal'), null, 'garmin run trash modal is gone');
      assert.strictEqual(p.qa('#settingsSectionSelect option').some((opt) => opt.getAttribute('value') === 'sync'), false, 'mobile select omits sync');
    }
    const live = await boot(env, '/app/settings/#guide');
    live.window.location.set(ORIGIN + '/app/settings/#sync');
    live.window.fire({ type: 'hashchange' });
    await settle();
    assert.deepStrictEqual(live.loads, [ORIGIN + '/app/sources/'], 'hashchange to #sync redirects to /app/sources/');
  });

  await test('what settings says it needs is what opening it asks for, at every address', async () => {
    const state = '/app/settings/api/state';
    const facet = `/app/settings/api/facet/${SLUG}`;
    const addresses = {
      '/app/settings/': [state],
      '/app/settings/#guide': [state],
      '/app/settings/?x=1#nowhere': [state],
      '/app/settings/#notices': [state],
      '/app/settings/#profile': [state, '/app/settings/api/config'],
      '/app/settings/#transcription': [state, '/app/settings/api/transcribe', '/app/settings/api/config'],
      '/app/settings/#vision': [state, '/app/settings/api/vision'],
      '/app/settings/#storage': [state, '/app/settings/api/storage/config'],
      '/app/settings/#trash': [state, '/app/settings/api/trash'],
      '/app/settings/#facets': [state, '/app/settings/api/facets?all=true'],
      '/app/settings/#lock': [state, '/api/dashboard-lock'],
      '/app/settings/#localaccess': [state, '/app/settings/api/local-access'],
      [`/app/settings/facets/${SLUG}`]: [state, facet],
      [`/app/settings/facets/${SLUG}#activities`]: [state, facet, `${facet}/activities`],
      [`/app/settings/facets/${SLUG}#clues`]: [state, facet, '/app/settings/api/facets/clues'],
      [`/app/settings/facets/${SLUG}#activity`]: [state, facet, `${facet}/logs`],
      '/app/settings/#sync': [],
      '/app/settings/#observer': [],
    };
    for (const [address, reads] of Object.entries(addresses)) {
      const p = makePage(env, address);
      const views = p.window.SolViews;
      let entry = null;
      const register = views.register;
      views.register = (name, made) => { entry = made; return register(name, made); };
      p.loadScripts();
      const named = [];
      const { pathname, search, hash } = new URL(address, ORIGIN);
      // The address being opened, while the page is still on another one.
      p.window.location.set(`${ORIGIN}/app/home/`);
      await entry.needs({ pathname, search, hash, day: null }, async (url, options) => { named.push(url); return options; });
      p.window.location.set(ORIGIN + address);
      assert.deepStrictEqual([...named].sort(), [...reads].sort(), address);
      p.place();
      await p.mount();
      const asked = p.calls.filter((call) => call.method === 'GET').map((call) => call.url);
      assert.ok(named.every((url) => asked.includes(url)), `${address} asks for ${named.filter((url) => !asked.includes(url)).join(' ')}`);
      if (!reads.length) assert.strictEqual(p.reads('/app/settings/api/').length, 0);
      p.leave();
    }
  });

  await test('a journal without local access opens its page all the same', async () => {
    const p = makePage(env, '/app/settings/#localaccess');
    let entry = null;
    const { register } = p.window.SolViews;
    p.window.SolViews.register = (name, made) => { entry = made; return register(name, made); };
    p.loadScripts();
    const usable = {};
    await entry.needs({ pathname: '/app/settings/', search: '', hash: '#localaccess' }, async (url, options) => { usable[url] = options?.usable; });
    assert.strictEqual(JSON.stringify(usable), JSON.stringify({ '/app/settings/api/state': undefined, '/app/settings/api/local-access': [404] }));
  });

  await test("a section that moved is left through the router, and Back doesn't meet it again", async () => {
    for (const [hash, url] of [['#sync', '/app/sources/'], ['#devices', '/app/network/#devices'], ['#support', '/app/support/']]) {
      for (const open of [false, true]) {
        const p = makePage(env, `/app/settings/${open ? '#profile' : hash}`);
        const moves = [];
        const router = p.window.solRouter;
        p.window.solRouter = { ...router, navigate: (to) => { moves.push([to, p.window.location.hash]); return true; } };
        p.loadScripts();
        p.place();
        await p.mount();
        if (open) {
          p.window.location.set(`${ORIGIN}/app/settings/${hash}`);
          p.window.fire({ type: 'hashchange' });
          await settle();
        }
        assert.deepStrictEqual(moves, [[url, open ? '#profile' : '#guide']], hash);
        assert.deepStrictEqual(p.loads, []);
        p.leave();
      }
    }
  });

  await test('ready says error once, across "try again"', async () => {
    const p = makePage(env, '/app/settings/');
    p.statuses.push([(call) => call.url === '/app/settings/api/state', 500]);
    p.loadScripts();
    p.place();
    await p.mount();
    assert.deepStrictEqual(p.ready, ['error']);
    p.statuses.length = 0;
    p.press(p.q('.surface-state-retry'));
    await settle();
    assert.strictEqual(p.byId('settings-index-view').hidden, false, 'try again draws the index');
    assert.deepStrictEqual(p.ready, ['error', 'content'], 'and says it has come');
  });

  await test('a mount that throws part-way takes back what it added', async () => {
    const p = makePage(env, '/app/settings/');
    p.loadScripts();
    const base = listenerCounts(p);
    p.place();
    p.byId('settingsAboutCopy').remove();
    let threw = false;
    try { await p.window.SolViews.mount('settings', {}); } catch (_) { threw = true; }
    assert.ok(threw, 'the mount threw');
    assert.deepStrictEqual(listenerCounts(p), base, 'no listener is left');
    assert.strictEqual(p.window.SolViews.current(), null);
  });

  await test('each markup handler runs by its own event after an in-page mount', async () => {
    const p = await boot(env, '/app/settings/#storage');
    const toggle = p.byId('emptyAudioKeep');
    toggle.checked = !toggle.checked;
    p.doc.dispatch(toggle, { type: 'change' });
    await settle();
    assert.ok(p.writes().some((call) => call.url === '/app/settings/api/storage' && call.method === 'PUT'), 'storage empty-audio toggle saves via PUT');
    assert.ok(!p.byId('revalidateAllKeys'), 'no re-validate button: nothing here can check a key');
    const forms = p.qa('form').filter((form) => form.getAttribute('onsubmit'));
    assert.ok(forms.length === 5, `the five form guards: ${forms.length}`);
  });

  await test('dashboard lock opens the supporting app setting even with no journal PIN', async () => {
    const page = await boot(env, '/app/settings/#lock', { answers: journal({
      '/api/dashboard-lock': { enabled: false, revision: 'off', timeout_seconds: 300 },
    }) });
    const button = page.byId('pinDevice');
    assert.ok(button.hidden);
    let opened = 0;
    page.window.solDashboardLock = { deviceSupported: true, openDeviceSettings() { opened++; } };
    page.window.fire({ type: 'sol-dashboard-policy' });
    assert.strictEqual(button.hidden, false);
    page.press(button);
    assert.strictEqual(opened, 1);
    assert.deepStrictEqual(page.writes(), []);
  });

  await test('dashboard lock settings state tracks PIN policy, device unlock, and live transitions', async () => {
    const off = { enabled: false, revision: 'off', timeout_seconds: 300 };
    const on = { enabled: true, revision: 'rev1', timeout_seconds: 300 };
    const page = await boot(env, '/app/settings/#lock', { answers: journal({
      '/api/dashboard-lock': off,
      '/api/dashboard-lock/set#POST': on,
      '/api/dashboard-lock/disable#POST': off,
    }) });
    const render = key => page.window.JournalI18n.render('journal.window.settings.pin.' + key);
    const state = page.byId('pinState');
    const button = page.byId('pinDevice');
    assert.ok(render('deviceonly').length > 0 && render('off').length > 0);
    assert.notStrictEqual(render('deviceonly'), render('off'));

    // Browser (no solDashboardLock): PIN off, device button hidden.
    assert.strictEqual(state.textContent, render('off'));
    assert.strictEqual(button.hidden, true);

    // Unsupported host (e.g. Windows 10 with switch off): PIN off, device button hidden.
    page.window.solDashboardLock = {
      deviceSupported: false,
      deviceEnabled: false,
      changed() {},
      beginSettingsWrite: () => ({ signal: new AbortController().signal, finish() {} }),
    };
    page.window.fire({ type: 'sol-dashboard-policy' });
    assert.strictEqual(state.textContent, render('off'));
    assert.strictEqual(button.hidden, true);

    // Supported host, device unlock off or paused: PIN off, device button visible.
    page.window.solDashboardLock.deviceSupported = true;
    page.window.solDashboardLock.deviceEnabled = false;
    page.window.fire({ type: 'sol-dashboard-policy' });
    assert.strictEqual(state.textContent, render('off'));
    assert.strictEqual(button.hidden, false);

    // Live transition: device unlock turned on while no PIN is set -> deviceonly.
    page.window.solDashboardLock.deviceEnabled = true;
    page.window.fire({ type: 'sol-dashboard-policy' });
    assert.strictEqual(state.textContent, render('deviceonly'));
    assert.strictEqual(button.hidden, false);

    // Live transition: device unlock paused/turned off -> back to off, button still visible.
    page.window.solDashboardLock.deviceEnabled = false;
    page.window.fire({ type: 'sol-dashboard-policy' });
    assert.strictEqual(state.textContent, render('off'));
    assert.strictEqual(button.hidden, false);

    // Set PIN while device unlock is off -> on; then turn device unlock on -> deviceon.
    page.press(page.byId('pinSet'));
    page.byId('pinNew').value = '1234';
    page.byId('pinConfirm').value = '1234';
    page.doc.dispatch(page.byId('pinEdit'), { type: 'submit' });
    await settle();
    assert.strictEqual(state.textContent, render('on'));
    page.window.solDashboardLock.deviceEnabled = true;
    page.window.fire({ type: 'sol-dashboard-policy' });
    assert.strictEqual(state.textContent, render('deviceon'));

    // Disable PIN while device unlock stays on -> deviceonly (not off).
    page.press(page.byId('pinDisable'));
    page.byId('pinCurrent').value = '1234';
    page.doc.dispatch(page.byId('pinEdit'), { type: 'submit' });
    await settle();
    assert.strictEqual(state.textContent, render('deviceonly'));

    // Host becomes unsupported -> device button hides again.
    page.window.solDashboardLock.deviceSupported = false;
    page.window.solDashboardLock.deviceEnabled = false;
    page.window.fire({ type: 'sol-dashboard-policy' });
    assert.strictEqual(state.textContent, render('off'));
    assert.strictEqual(button.hidden, true);

    // Load failure: sol-dashboard-policy must not overwrite loaderror or reveal controls.
    const failed = makePage(env, '/app/settings/#lock', { answers: journal({
      '/api/dashboard-lock': { error: 'unavailable' },
    }) });
    failed.statuses.push([(call) => call.url === '/api/dashboard-lock', 503]);
    failed.loadScripts();
    failed.place();
    await failed.mount();
    await readsOver(failed);
    assert.strictEqual(failed.byId('pinState').textContent, render('loaderror'));
    assert.strictEqual(failed.byId('pinControls').hidden, true);
    failed.window.solDashboardLock = { deviceSupported: true, deviceEnabled: true };
    failed.window.fire({ type: 'sol-dashboard-policy' });
    assert.strictEqual(failed.byId('pinState').textContent, render('loaderror'));
    assert.strictEqual(failed.byId('pinControls').hidden, true);
  });

  await test('a dashboard PIN stays a digit string of the chosen length and saves only on submit', async () => {
    const policy = { enabled: false, revision: 'off', timeout_seconds: 300 };
    const on = { enabled: true, revision: 'rev1', timeout_seconds: 300 };
    const page = await boot(env, '/app/settings/#lock', { answers: journal({
      '/api/dashboard-lock': policy,
      '/api/dashboard-lock/set#POST': on,
      '/api/dashboard-lock/change#POST': { ...on, revision: 'rev2' },
    }) });
    const revisions = [];
    page.window.solDashboardLock = {
      changed: policy => revisions.push(policy.revision),
      beginSettingsWrite: () => ({ signal: new AbortController().signal, finish() {} }),
    };
    page.press(page.byId('pinSet'));
    page.byId('pinNew').value = '0';
    page.byId('pinConfirm').value = '0';
    page.doc.dispatch(page.byId('pinConfirm'), { type: 'input' });
    assert.strictEqual(page.writes().length, 0);
    page.doc.dispatch(page.byId('pinEdit'), { type: 'submit' });
    await settle();
    assert.deepStrictEqual(JSON.parse(page.writes()[0].body), { revision: 'off', pin: '0' });
    Object.assign(policy, on);
    page.press(page.byId('pinChange'));
    const longPin = '000123456789'.repeat(8);
    page.byId('pinCurrent').value = '0';
    page.byId('pinNew').value = longPin;
    page.byId('pinConfirm').value = '1';
    page.doc.dispatch(page.byId('pinEdit'), { type: 'submit' });
    assert.strictEqual(page.writes().length, 1);
    page.byId('pinConfirm').value = longPin;
    page.doc.dispatch(page.byId('pinEdit'), { type: 'submit' });
    await settle();
    assert.deepStrictEqual(JSON.parse(page.writes()[1].body), { revision: 'rev1', pin: longPin, current_pin: '0' });
    assert.deepStrictEqual(revisions, ['rev1', 'rev2']);
    assert.strictEqual(page.byId('pinNew').value, '');
  });

  await test("the PIN: the lock is told which change a receipt is of, and one it turns down isn't shown as what is there now", async () => {
    for (const taken of [true, false]) {
      const policy = { enabled: false, revision: 'off', timeout_seconds: 300 };
      const page = await boot(env, '/app/settings/#lock', { answers: journal({
        '/api/dashboard-lock': policy,
        '/api/dashboard-lock/set#POST': { enabled: true, revision: 'mine', timeout_seconds: 300 },
      }) });
      const write = { signal: new AbortController().signal, finish() {} };
      const told = [];
      page.window.solDashboardLock = {
        beginSettingsWrite: (under) => { told.push(under); return write; },
        changed: (receipt, sent) => { told.push(receipt.revision, sent === write); return taken; },
        refresh() {},
      };
      page.press(page.byId('pinSet'));
      page.byId('pinNew').value = '0';
      page.byId('pinConfirm').value = '0';
      // The lock on the page can have another number than the one this section read.
      page.doc.dispatch(page.byId('pinEdit'), { type: 'submit' });
      await settle();
      assert.strictEqual(page.writes().length, 1);
      assert.deepStrictEqual(told, ['off', 'mine', true], `${taken}`);
      assert.deepStrictEqual([page.byId('pinEdit').hidden, page.byId('pinSet').hidden, page.byId('pinChange').hidden], [true, taken, !taken], `${taken}: what the section shows`);
      assert.strictEqual(page.byId('pinNew').value, '');
    }
  });

  await test('each section is an arrival by its hash, the bare path takes the slashed address, and ?facet= shows the index', async () => {
    const sections = ['notices', 'about', 'guide', 'profile', 'transcription', 'vision', 'storage', 'trash', 'facets', 'lock', 'localaccess'];
    // Only a journal whose browser port can be closed has the last one.
    const local = { available: true, open: true, closed_now: false, message: null, account_check: true };
    for (const section of sections) {
      const p = await boot(env, `/app/settings/#${section}`, { answers: journal({ '/app/settings/api/local-access': local }) });
      assert.strictEqual(activeSection(p), `section-${section}`, section);
    }
    const retired = await boot(env, '/app/settings/#apikeys');
    assert.strictEqual(retired.byId('tab-apikeys'), null, 'empty API keys tab is gone');
    assert.strictEqual(retired.byId('section-apikeys'), null, 'empty API keys section is gone');
    assert.strictEqual(activeSection(retired), 'section-guide', 'retired #apikeys falls back to default section');
    const bare = await boot(env, '/app/settings#trash');
    assert.strictEqual(new URL(bare.entry().url).pathname + new URL(bare.entry().url).hash, '/app/settings/#trash', 'the address a full load ends on');
    assert.strictEqual(activeSection(bare), 'section-trash');
    assert.strictEqual(bare.entries.length, 1, 'replaced, not a new entry');
    assert.ok(bare.reads('/app/settings/api/').every((call) => call.url.startsWith('/app/settings/api/')), 'every read at its absolute address');
    const query = await boot(env, `/app/settings/?facet=${SLUG}`);
    assert.strictEqual(activeSection(query), 'section-guide', 'the index at its default section');
  });

  await test("a back and a forward over settings' section entries keep their ids, close a dialog, and put focus on the section's tab", async () => {
    const p = await boot(env, '/app/settings/');
    p.press(p.byId('tab-storage'));
    await settle();
    assert.strictEqual(p.entries.length, 2);
    const pushed = p.entry().state?.solRoute;
    assert.ok(pushed && pushed.id && pushed.owner === 'view', 'the section entry has its id');
    p.press(p.byId('cleanupNowBtn'));
    await settle();
    assert.deepStrictEqual(p.shownModals(), ['cleanupModal']);
    p.window.history.back();
    await settle();
    assert.deepStrictEqual(p.shownModals(), [], 'the back closed the dialog');
    assert.strictEqual(activeSection(p), 'section-guide');
    assert.strictEqual(focusOn(p), 'BUTTON#tab-guide', 'focus on the shown section\'s tab');
    p.window.history.forward();
    await settle();
    assert.strictEqual(activeSection(p), 'section-storage');
    assert.strictEqual(p.entry().state?.solRoute?.id, pushed.id, 'the same entry, its id intact');
    assert.strictEqual(focusOn(p), 'BUTTON#tab-storage');
  });

  await test('each dialog is closed by dispose, and the modal layer is reconciled', async () => {
    const opens = [
      ['#storage', 'cleanupNowBtn', 'cleanupModal'],
      ['#storage', 'cleanupLogsBtn', 'cleanupLogsModal'],
      ['#trash', null, 'trashConfirmModal'],
      ['#facets', null, 'facetCreateModal'],
    ];
    for (const [hash, button, modal] of opens) {
      const p = await boot(env, `/app/settings/${hash}`);
      if (modal === 'trashConfirmModal') {
        p.press(p.q('#trashList input[type="checkbox"]'));
        await settle();
        p.press(p.byId('trashEraseBtn'));
      } else if (modal === 'facetCreateModal') {
        p.press(p.qa('.facets-list-action')[0]);
      } else {
        try { p.press(p.byId(button)); } catch (_) { /* the logs dialog's open throws at the base */ }
      }
      await settle();
      assert.deepStrictEqual(p.shownModals(), [modal], `${modal} is open`);
      const reconciles = p.window.ConveyModalLayer.reconciles;
      p.leave();
      const gone = p.env.markup && true;
      assert.ok(gone);
      assert.ok(p.window.ConveyModalLayer.reconciles > reconciles, `the layer is reconciled after ${modal}`);
    }
    const f = await boot(env, `/app/settings/facets/${SLUG}`);
    const deleteButton = f.byId('facetDeleteBtn');
    deleteButton.hidden = false;
    f.press(deleteButton);
    await settle();
    assert.deepStrictEqual(f.shownModals(), ['facetDeleteModal']);
    assert.strictEqual(f.doc.body.style.overflow, 'hidden');
    f.leave();
    assert.strictEqual(f.doc.body.style.overflow, '', "the page scrolls again once settings has gone");
  });

  // The trash as the journal has it, which can change under a page that drew it.
  const changingTrash = async (items) => {
    const kept = { items };
    const rest = journal({ '/app/settings/api/trash/recover#POST': { done: [], failed: [] }, '/app/settings/api/trash/empty#POST': { done: [], failed: [] } });
    const answers = (url, opts) => (url.endsWith('/app/settings/api/trash') ? { erase_after_days: 7, items: kept.items.map((item) => ({ ...item })) } : rest(url, opts));
    const p = await boot(env, '/app/settings/#trash', { answers });
    const press = async (el) => { p.press(el); p.clock.advance(20); await settle(); };
    const sent = () => p.writes().filter((call) => call.url.startsWith('/app/settings/api/trash/')).map((call) => [call.url.split('/').pop(), ...JSON.parse(call.body).ids]);
    const rowButton = (id) => p.qa('#trashList .trash-row-recover').find((btn) => btn.dataset.trashRecoverId === id);
    return { p, kept, press, sent, rowButton, asked: () => p.shownModals().includes('trashConfirmModal') };
  };

  await test('a recover that has come to replace something is asked about before it goes', async () => {
    const { p, kept, press, sent, rowButton, asked } = await changingTrash([trashItem('t1'), trashItem('t2')]);
    const plain = rowButton('t1').textContent;
    // Its place was taken after the list was drawn.
    kept.items[0].replaces = true;
    await press(rowButton('t1'));
    assert.ok(asked(), 'the owner is asked');
    assert.deepStrictEqual(sent(), [], 'and nothing is sent');
    assert.notStrictEqual(rowButton('t1').textContent, plain, 'the row says it too');
    await press(p.byId('trashConfirmCancel'));
    assert.ok(!asked());
    assert.deepStrictEqual(sent(), [], 'keeping what is there sends nothing');
    await press(rowButton('t1'));
    await press(p.byId('trashConfirmErase'));
    assert.ok(!asked(), 'asked once');
    assert.deepStrictEqual(sent(), [['recover', 't1']]);
  });

  await test('a selection already asked about is asked again for a row that came to replace something since', async () => {
    const { p, kept, press, sent, asked } = await changingTrash([trashItem('t1'), trashItem('t2'), { ...trashItem('t3'), replaces: true }]);
    for (const box of p.qa('#trashList input[type="checkbox"]')) {
      box.checked = true;
      p.doc.dispatch(box, { type: 'change' });
    }
    await press(p.byId('trashRecoverBtn'));
    assert.ok(asked(), 'for the row that replaces something');
    const first = p.byId('trashConfirmBody').textContent;
    // One of them goes, and the place of another is taken, while the owner reads.
    kept.items = [{ ...trashItem('t2'), replaces: true }, { ...trashItem('t3'), replaces: true }];
    await press(p.byId('trashConfirmErase'));
    assert.ok(asked(), 'asked for what it replaces now');
    assert.notStrictEqual(p.byId('trashConfirmBody').textContent, first);
    assert.deepStrictEqual(sent(), []);
    await press(p.byId('trashConfirmErase'));
    assert.ok(!asked(), 'the same rows and the same replacements go through');
    assert.deepStrictEqual(sent(), [['recover', 't2', 't3']]);
  });

  await test('a facet already asked about, and a recording that came to replace something since: asked again about both, and cancel sends nothing', async () => {
    const facet = { id: 'f1', kind: 'facet', title: 'Spare', erase_at: '2099-11-15T00:00:00.000Z', replaces: true };
    const { p, kept, press, sent, asked } = await changingTrash([facet, trashItem('t1')]);
    for (const box of p.qa('#trashList input[type="checkbox"]')) {
      box.checked = true;
      p.doc.dispatch(box, { type: 'change' });
    }
    const lines = () => Array.from(p.byId('trashConfirmBody').children).map((line) => line.textContent);
    await press(p.byId('trashRecoverBtn'));
    const [forFacet, ...more] = lines();
    assert.deepStrictEqual([Boolean(forFacet), more], [true, []], 'the facet alone');
    const keep = p.byId('trashConfirmCancel').textContent;
    kept.items = [facet, { ...trashItem('t1'), replaces: true }];
    await press(p.byId('trashConfirmErase'));
    assert.ok(asked());
    assert.deepStrictEqual([lines().length, lines()[0]], [2, forFacet], 'the facet, and what else is replaced');
    assert.notStrictEqual(p.byId('trashConfirmCancel').textContent, keep);
    await press(p.byId('trashConfirmCancel'));
    assert.deepStrictEqual([asked(), sent()], [false, []]);
    await press(p.byId('trashRecoverBtn'));
    assert.strictEqual(lines().length, 2);
    await press(p.byId('trashConfirmErase'));
    assert.deepStrictEqual(sent(), [['recover', 'f1', 't1']]);
  });

  await test('nothing else in the trash can be started while a replace question is on its way', async () => {
    const { p, kept, press, sent, rowButton, asked } = await changingTrash([trashItem('t1'), trashItem('t2')]);
    kept.items[0].replaces = true;
    // The list drawn under the question is slow to come.
    let reads = 0;
    p.holds.push((call) => call.url === '/app/settings/api/trash' && (reads += 1) > 1);
    await press(rowButton('t1'));
    const list = p.calls.find((call) => call.url === '/app/settings/api/trash' && !call.settled);
    assert.ok(list, 'the list is being read');
    await press(p.byId('trashEmptyBtn'));
    await press(rowButton('t2'));
    assert.ok(!asked(), 'no other question is asked');
    p.holds.length = 0;
    list.answer({ erase_after_days: 7, items: kept.items });
    await settle();
    assert.ok(asked(), 'the owner is asked about what it replaces');
    await press(p.byId('trashConfirmErase'));
    assert.deepStrictEqual(sent(), [['recover', 't1']], 'and what they confirm is that');
  });

  await test('an older trash question still being put together is dropped', async () => {
    const { p, press, sent, rowButton, asked } = await changingTrash([trashItem('t1'), { ...trashItem('t2'), replaces: true }]);
    let choice;
    p.window.BackupErase.row = () => new Promise((resolve) => { choice = resolve; });
    await press(p.byId('trashEmptyBtn'));
    assert.ok(!asked(), 'its choice is still being read');
    await press(rowButton('t2'));
    assert.ok(asked(), 'the newer question is up');
    const text = p.byId('trashConfirmBody').textContent;
    choice(null);
    await settle();
    assert.strictEqual(p.byId('trashConfirmBody').textContent, text, 'and stays as asked');
    await press(p.byId('trashConfirmErase'));
    assert.deepStrictEqual(sent(), [['recover', 't2']]);
  });

  await test('however an erase is left, its question about originals is given up', async () => {
    const ways = {
      cancel: (p) => p.press(p.byId('trashConfirmCancel')),
      escape: (p) => p.key(p.byId('trashConfirmModal'), 'Escape'),
      outside: (p) => p.press(p.byId('trashConfirmModal')),
      'another page': (p) => p.leave(),
    };
    for (const [way, leave] of Object.entries(ways)) {
      const { p, press, asked } = await changingTrash([trashItem('t1')]);
      const said = [];
      const { ask } = p.window.EraseOriginals;
      p.window.EraseOriginals.ask = () => { said.push('asked'); return { ...ask(), drop: () => said.push('dropped') }; };
      p.doc.dispatch(p.byId('trashSelectAll'), { type: 'change' });
      await press(p.byId('trashEraseBtn'));
      assert.deepStrictEqual([asked(), ...said], [true, 'asked'], way);
      leave(p);
      await settle();
      assert.deepStrictEqual([asked(), ...said], [false, 'asked', 'dropped'], way);
    }
  });

  await test('a trash confirm still being put together stays closed after a change of address', async () => {
    const { p, press, asked } = await changingTrash([trashItem('t1')]);
    const { row } = p.window.BackupErase;
    let ready;
    p.window.BackupErase.row = async (count) => { await new Promise((resolve) => { ready = resolve; }); return row(count); };
    p.doc.dispatch(p.byId('trashSelectAll'), { type: 'change' });
    await press(p.byId('trashEraseBtn'));
    p.window.location.set(`${ORIGIN}/app/settings/#storage`);
    p.window.fire({ type: 'hashchange' });
    await settle();
    ready();
    await settle();
    assert.ok(!asked());
  });

  await test('emptying sends the rows the owner confirmed, not one trashed since', async () => {
    const { p, kept, press, sent } = await changingTrash([trashItem('t1'), trashItem('t2')]);
    await press(p.byId('trashEmptyBtn'));
    kept.items = [trashItem('t3'), ...kept.items];
    await press(p.byId('trashConfirmErase'));
    assert.deepStrictEqual(sent(), [['empty', 't1', 't2']]);
  });

  await test("a facet deleted on its page moves to the list in the page, which shows the receipt, and its recover works from another view", async () => {
    const p = await boot(env, `/app/settings/facets/${SLUG}`, { answers: journal({ [`/app/settings/api/facet/${SLUG}#DELETE`]: { success: true, trash: { id: 't9', erase_at: '2099-11-15T00:00:00.000Z' } } }) });
    const deleteButton = p.byId('facetDeleteBtn');
    deleteButton.hidden = false;
    p.press(deleteButton);
    await settle();
    p.press(p.byId('facetDeleteModalConfirm') || p.q('#facetDeleteModal .btn-danger, #facetDeleteModal button.primary'));
    await settle();
    await settle();
    assert.deepStrictEqual(p.loads, [], 'no page load');
    assert.strictEqual(new URL(p.entry().url).pathname + new URL(p.entry().url).hash, '/app/settings/#facets');
    assert.strictEqual(activeSection(p), 'section-facets');
    const receipt = p.notices[p.notices.length - 1];
    assert.ok(receipt && receipt.buttons.length === 2, 'the receipt with recover and open trash');
    p.leave();
    receipt.buttons[0].onClick();
    await settle();
    assert.ok(p.writes().some((call) => call.url === '/app/settings/api/trash/recover'), 'recover posts from another view');
    assert.ok(p.notices.length >= 2, 'and says how it went');
  });

  await test('the gone markup is let go once settings has gone', async () => {
    if (typeof global.gc !== 'function') return;
    const p = makePage(env, '/app/settings/#trash');
    p.loadScripts();
    p.place();
    await p.mount();
    const ref = new WeakRef(p.byId('trashList'));
    p.leave();
    // The case's own hold on the mounted view goes too.
    p.view = null;
    await settle();
    let collected = false;
    for (let i = 0; i < 20 && !collected; i += 1) {
      global.gc();
      await flush();
      collected = ref.deref() === undefined;
    }
    assert.ok(collected, 'the gone trash list was collected');
  });

  await test("the logs cleanup dialog opens, closes by its own ×, and a cleanup that ran doesn't say it failed", async () => {
    const answers = journal({ '/app/settings/api/storage/prune-logs#POST': { enabled: true, files_deleted: 2, dirs_deleted: 0, retention_log: { lines_removed: 0 } } });
    const p = await boot(env, '/app/settings/#storage', { answers });
    const opener = p.byId('cleanupLogsBtn');
    opener.focus();
    p.press(opener);
    p.clock.advance(20);
    await settle();
    assert.deepStrictEqual(p.shownModals(), ['cleanupLogsModal']);
    assert.strictEqual(p.errors.length, 0, 'opening it throws nothing');
    p.press(p.byId('cleanupLogsModalClose'));
    await settle();
    assert.deepStrictEqual(p.shownModals(), [], 'its × closes it');
    assert.strictEqual(focusOn(p), 'BUTTON#cleanupLogsBtn', 'focus goes back to the button that opened it');
    p.press(opener);
    await settle();
    p.press(p.byId('cleanupLogsPreviewBtn'));
    await settle();
    p.press(p.byId('cleanupLogsConfirmBtn'));
    await settle();
    assert.ok(p.writes().some((call) => call.url === '/app/settings/api/storage/prune-logs' && JSON.parse(call.body).dry_run === false), 'the cleanup was sent');
    assert.deepStrictEqual(p.shownModals(), [], 'the dialog closes once it has run');
    assert.ok(!p.notices.some((notice) => notice.icon === 'circle-x'), 'and no failure notice follows a cleanup that ran');
  });

  await test('a press on the gone markup after settings has gone starts no write', async () => {
    const p = await boot(env, '/app/settings/#storage');
    const gone = p.byId('emptyAudioKeep');
    p.leave();
    gone.checked = !gone.checked;
    p.doc.dispatch(gone, { type: 'change' });
    await settle();
    assert.strictEqual(p.writes().length, 0, 'no write from a gone control');
  });

  await test("a write's failure that answers after settings has gone is told in a notice, and draws nothing", async () => {
    const p = await boot(env, '/app/settings/#facets');
    p.holds.push((call) => call.method === 'POST' && call.url === '/app/settings/api/facet');
    p.press(p.qa('.facets-list-action')[0]);
    await settle();
    p.byId('facetCreateName').value = 'lab late';
    p.doc.dispatch(p.byId('facetCreateForm'), { type: 'submit' });
    await settle();
    const create = p.calls.find((call) => call.method === 'POST' && call.url === '/app/settings/api/facet');
    assert.ok(create && !create.settled, 'the create is out');
    p.leave();
    create.answer({ error: 'facet already exists' }, 400);
    await settle();
    assert.deepStrictEqual(p.notices.map((notice) => notice.title), ['facet already exists']);
    assert.deepStrictEqual(p.loads, []);
  });

  await test('a plain read out when settings goes is cut too', async () => {
    const p = makePage(env, '/app/settings/#facets');
    p.holds.push((call) => call.url === '/app/settings/api/facets?all=true');
    p.loadScripts();
    p.place();
    await p.mount();
    const read = p.calls.find((call) => call.url === '/app/settings/api/facets?all=true');
    assert.ok(read && !read.settled, 'the facets read is out');
    p.leave();
    assert.ok(read.aborted, 'aborted with the view');
  });

  // ---- presses that keep focus: the trash, storage and local access

  // A journal whose trash list is what the last act left, and whose local
  // access answers (the base journal() leaves it out).
  async function livePage(address, { items = ['t1', 't2', 't3'], local = null, extra = {} } = {}) {
    let listed = items.map((id) => (typeof id === 'string' ? trashItem(id) : id));
    const base = journal(extra);
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      const method = String(opts?.method || 'GET').toUpperCase();
      const body = opts?.body ? JSON.parse(opts.body) : {};
      if (u.pathname === '/app/settings/api/trash' && method === 'GET') return { erase_after_days: 7, items: listed };
      if (u.pathname === '/app/settings/api/trash/erase' || u.pathname === '/app/settings/api/trash/recover') {
        listed = listed.filter((item) => !body.ids.includes(item.id));
        return { done: body.ids, failed: [] };
      }
      if (u.pathname === '/app/settings/api/trash/empty') {
        const done = listed.map((item) => item.id);
        listed = [];
        return { done, failed: [] };
      }
      if (u.pathname === '/app/settings/api/local-access') {
        if (!local) return undefined;
        if (method === 'PUT') local = { ...local, open: !!body.open };
        return local;
      }
      if (u.pathname === '/app/settings/api/storage' && method === 'PUT') {
        return { success: true, retention: { empty_audio: body.empty_audio } };
      }
      return base(url, opts);
    };
    const page = await boot(env, address, { answers });
    // A held write never reaches the fixture: what its answer takes, by hand.
    page.take = (ids) => { listed = listed.filter((item) => !ids.includes(item.id)); };
    return page;
  }
  // The focused node by tag and id only: a failure message stays small.
  const at = (p) => { const a = p.doc.activeElement; return a ? a.tagName + (a.id ? '#' + a.id : '') + (a.dataset?.trashId ? '[' + a.dataset.trashId + ']' : '') : 'none'; };
  const box = (p, id) => p.qa('#trashList input[type="checkbox"]').find((el) => el.dataset.trashId === id);
  function holdOnce(p, url) {
    const held = { release: null };
    p.holds.push((call) => {
      if (call.url !== url || held.release) return false;
      held.release = () => { p.holds.length = 0; call.answer(p.env.answerOf ? null : undefined); };
      held.call = call;
      return true;
    });
    return held;
  }
  // A box pressed by Space: it ticks, then its change fires.
  const tick = (p, el) => { el.checked = !el.checked; p.doc.dispatch(el, { type: 'change' }); };
  // A write that fails: answered 503 without reaching the journal.
  // A read that got no answer is asked again after a moment.
  async function readsOver(p) {
    for (let i = 0; i < 4; i += 1) { p.clock.advance(5000); await settle(); }
  }
  function failing(p, test, status = 503) {
    p.holds.push((call) => {
      if (!test(call)) return false;
      Promise.resolve().then(() => call.answer({ error: 'down' }, status));
      return true;
    });
  }
  async function eraseVia(p, ids, opener = 'trashEraseBtn') {
    // The stand-in's click doesn't tick a box: tick it, then its change.
    for (const id of ids) { const el = box(p, id); el.checked = true; p.doc.dispatch(el, { type: 'change' }); }
    await settle();
    const button = p.byId(opener);
    button.focus();
    p.press(button);
    p.clock.advance(20);
    await settle();
  }

  await test('an erase lands on the row after the first one erased, else the one before, else the trash heading', async () => {
    const p = await livePage('/app/settings/#trash');
    await eraseVia(p, ['t2']);
    p.press(p.byId('trashConfirmErase'));
    await settle();
    assert.ok(p.doc.activeElement === box(p, 't3'), `the next row: ${at(p)}`);
    await eraseVia(p, ['t3']);
    p.press(p.byId('trashConfirmErase'));
    await settle();
    assert.ok(p.doc.activeElement === box(p, 't1'), `the one before: ${at(p)}`);
    await eraseVia(p, ['t1']);
    p.press(p.byId('trashConfirmErase'));
    await settle();
    assert.strictEqual(at(p), 'H2#trashHeading', 'the heading once nothing is left');
  });

  await test('an erase of two lands on the row after the first of them', async () => {
    const p = await livePage('/app/settings/#trash', { items: ['t1', 't2', 't3', 't4'] });
    await eraseVia(p, ['t2', 't3']);
    p.press(p.byId('trashConfirmErase'));
    await settle();
    assert.ok(p.doc.activeElement === box(p, 't4'), `the row after: ${at(p)}`);
  });

  await test('the trash confirm gives focus back to its opener as it closes, the layer reconciled at once', async () => {
    const p = await livePage('/app/settings/#trash');
    p.holds.push((call) => call.url === '/app/settings/api/trash/erase');
    await eraseVia(p, ['t1']);
    const reconciles = p.window.ConveyModalLayer.reconciles;
    p.press(p.byId('trashConfirmErase'));
    assert.ok(p.window.ConveyModalLayer.reconciles > reconciles, 'the layer is reconciled as the dialog closes');
    assert.strictEqual(at(p), 'BUTTON#trashEraseBtn', 'focus is on the opener with no frame waited');
  });

  await test('a held erase keeps its opener focused and busy; the other acts are off, and no press starts a second', async () => {
    const p = await livePage('/app/settings/#trash');
    p.holds.push((call) => call.url === '/app/settings/api/trash/erase');
    await eraseVia(p, ['t1']);
    p.press(p.byId('trashConfirmErase'));
    await settle();
    const erase = p.byId('trashEraseBtn');
    const recover = p.byId('trashRecoverBtn');
    assert.ok(p.doc.activeElement === erase, `focus stays on erase now: ${at(p)}`);
    assert.ok(erase.getAttribute('aria-busy') === 'true' && erase.getAttribute('aria-disabled') === 'true', 'it is busy');
    assert.ok(!erase.disabled, 'and not disabled');
    assert.ok(recover.getAttribute('aria-disabled') === 'true' && recover.getAttribute('aria-busy') === null, 'recover is off, not busy');
    p.press(erase);
    p.press(recover);
    p.press(p.byId('trashEmptyBtn'));
    p.clock.advance(20);
    await settle();
    assert.deepStrictEqual(p.shownModals(), [], 'no second confirm opens');
    const acts = p.writes().filter((call) => call.url.startsWith('/app/settings/api/trash/')).length;
    assert.ok(acts === 1, `one act sent: ${acts}`);
    p.held().forEach((call) => call.answer({ done: ['t1'], failed: [] }));
    await settle();
    assert.ok(erase.getAttribute('aria-busy') === null && recover.getAttribute('aria-disabled') === null, 'the answer clears both');
  });

  await test("a refused erase lands on the line that says so; one nothing can vouch for keeps its picks and its button", async () => {
    for (const status of [400, 503]) {
      const p = await livePage('/app/settings/#trash');
      failing(p, (call) => call.url === '/app/settings/api/trash/erase', status);
      await eraseVia(p, ['t2']);
      p.press(p.byId('trashConfirmErase'));
      await settle();
      const unsure = status === 503;
      assert.strictEqual(at(p), unsure ? 'BUTTON#trashEraseBtn' : 'DIV#trashResult', `${status}`);
      assert.ok(!p.byId('trashResult').hidden, 'the line is shown');
      assert.strictEqual(p.byId('trashResult').textContent === p.window.SolWrites.unsettledText('unconfirmed'), unsure);
      assert.strictEqual(p.qa('#trashList input[type="checkbox"]').filter((box) => box.checked).length, unsure ? 1 : 0, 'the picks');
    }
  });

  await test('an empty lands on the trash heading; a failed one stays on its button', async () => {
    const p = await livePage('/app/settings/#trash');
    const empty = p.byId('trashEmptyBtn');
    empty.focus();
    p.press(empty);
    p.clock.advance(20);
    await settle();
    failing(p, (call) => call.url === '/app/settings/api/trash/empty', 400);
    p.press(p.byId('trashConfirmErase'));
    await settle();
    assert.ok(p.doc.activeElement === empty, `a failed empty: ${at(p)}`);
    p.holds.length = 0;
    p.press(empty);
    p.clock.advance(20);
    await settle();
    p.press(p.byId('trashConfirmErase'));
    await settle();
    assert.strictEqual(at(p), 'H2#trashHeading', 'an empty that answered');
  });

  await test('a recover lands as an erase does, busy while it is out, and one at a time', async () => {
    const p = await livePage('/app/settings/#trash');
    p.holds.push((call) => call.url === '/app/settings/api/trash/recover');
    await eraseVia(p, ['t2'], 'trashRecoverBtn');
    const recover = p.byId('trashRecoverBtn');
    assert.ok(p.doc.activeElement === recover && recover.getAttribute('aria-busy') === 'true', `busy and focused: ${at(p)}`);
    p.press(recover);
    await settle();
    const sent = p.writes().filter((call) => call.url === '/app/settings/api/trash/recover').length;
    assert.ok(sent === 1, `one recover: ${sent}`);
    p.holds.length = 0;
    p.take(['t2']);
    p.held().forEach((call) => call.answer({ done: ['t2'], failed: [] }));
    await settle();
    assert.ok(p.doc.activeElement === box(p, 't3'), `the next row: ${at(p)}`);
  });

  await test('a recover over a facet confirms, and lands as a recover', async () => {
    const facet = { id: 'f1', kind: 'facet', title: 'Spare', erase_at: '2099-11-15T00:00:00.000Z', replaces: true };
    const p = await livePage('/app/settings/#trash', { items: ['t1', facet, 't3'] });
    await eraseVia(p, ['f1'], 'trashRecoverBtn');
    assert.deepStrictEqual(p.shownModals(), ['trashConfirmModal'], 'its replace confirm');
    p.press(p.byId('trashConfirmErase'));
    await settle();
    assert.ok(p.doc.activeElement === box(p, 't3'), `the next row: ${at(p)}`);
  });

  await test("a held audio-with-no-speech save keeps the toggle focused and busy, a second press sends nothing, and a failure keeps it there with the choice the journal holds", async () => {
    const p = await livePage('/app/settings/#storage');
    p.holds.push((call) => call.url === '/app/settings/api/storage' && call.method === 'PUT');
    const toggle = p.byId('emptyAudioKeep');
    toggle.focus();
    tick(p, toggle);
    await settle();
    assert.ok(p.doc.activeElement === toggle, `focus stays on the toggle: ${at(p)}`);
    assert.ok(toggle.getAttribute('aria-busy') === 'true' && !toggle.disabled, 'busy, not disabled');
    tick(p, toggle);
    await settle();
    const puts = () => p.writes().filter((call) => call.url === '/app/settings/api/storage').length;
    assert.ok(puts() === 1, `one save: ${puts()}`);
    p.held().forEach((call) => call.answer({ error: 'down' }, 503));
    await settle();
    assert.ok(!toggle.disabled && !toggle.checked && toggle.getAttribute('aria-busy') === null, 'the choice the journal holds, free to change');
    assert.ok(p.byId('emptyAudioField').textContent.includes(p.window.SolWrites.unsettledText('unconfirmed')), 'and the field says so');
    assert.ok(p.doc.activeElement === toggle, `focus stays: ${at(p)}`);
  });

  await test('an answered audio-with-no-speech save keeps the toggle', async () => {
    const p = await livePage('/app/settings/#storage');
    const toggle = p.byId('emptyAudioKeep');
    toggle.focus();
    tick(p, toggle);
    await settle();
    assert.ok(p.doc.activeElement === toggle && !toggle.disabled && toggle.getAttribute('aria-busy') === null, `kept: ${at(p)}`);
  });

  await test("a held logs cleanup keeps its delete focused and busy in the open dialog, and a second press sends nothing", async () => {
    const answers = { '/app/settings/api/storage/prune-logs#POST': { enabled: true, files_deleted: 2, dirs_deleted: 0, retention_log: { lines_removed: 0 } } };
    const p = await livePage('/app/settings/#storage', { extra: answers });
    p.press(p.byId('cleanupLogsBtn'));
    p.clock.advance(20);
    await settle();
    p.press(p.byId('cleanupLogsPreviewBtn'));
    await settle();
    p.holds.push((call) => call.url === '/app/settings/api/storage/prune-logs' && JSON.parse(call.body).dry_run === false);
    const del = p.byId('cleanupLogsConfirmBtn');
    del.focus();
    p.press(del);
    await settle();
    assert.ok(p.doc.activeElement === del, `focus stays on delete: ${at(p)}`);
    assert.ok(del.getAttribute('aria-busy') === 'true' && !del.disabled, 'busy, not disabled');
    p.press(del);
    await settle();
    const runs = p.writes().filter((call) => call.url === '/app/settings/api/storage/prune-logs' && JSON.parse(call.body).dry_run === false).length;
    assert.ok(runs === 1, `one delete: ${runs}`);
  });

  const LOCAL = { available: true, open: true, closed_now: false, message: null, account_check: true };
  async function confirmLocal(p) {
    const toggle = p.byId('field-local-access-open');
    toggle.focus();
    tick(p, toggle);
    await settle();
    const yes = p.byId('localAccessConfirmYes');
    yes.focus();
    return { toggle, yes };
  }

  await test("local access's confirm lands on its toggle once the group hides, answered or failed", async () => {
    const p = await livePage('/app/settings/#localaccess', { local: LOCAL });
    let { toggle, yes } = await confirmLocal(p);
    p.press(yes);
    await settle();
    assert.ok(p.byId('localAccessConfirm').hidden, 'the group hides');
    assert.ok(p.doc.activeElement === toggle, `answered: ${at(p)}`);
    ({ toggle, yes } = await confirmLocal(p));
    failing(p, (call) => call.url === '/app/settings/api/local-access' && call.method === 'PUT');
    p.press(yes);
    await settle();
    assert.ok(p.doc.activeElement === toggle, `failed: ${at(p)}`);
  });

  await test("closing local access says so when the list of programs couldn't be read", async () => {
    for (const fails of [false, true]) {
      const p = await livePage('/app/settings/#localaccess', { local: { ...LOCAL, account_check: false } });
      if (fails) failing(p, (call) => call.url === '/app/health/api/local-programs');
      await confirmLocal(p);
      await readsOver(p);
      const said = p.byId('localAccessConfirmDetail').textContent;
      assert.strictEqual(said.includes("couldn't check which programs"), fails, said);
      assert.strictEqual(said.includes('has reached your journal without a browser'), !fails, said);
    }
  });

  await test("local access's 'keep it open' lands on the toggle", async () => {
    const p = await livePage('/app/settings/#localaccess', { local: LOCAL });
    const { toggle } = await confirmLocal(p);
    p.press(p.byId('localAccessConfirmNo'));
    await settle();
    assert.ok(p.doc.activeElement === toggle, `kept open: ${at(p)}`);
  });

  await test("a held local access choice keeps its confirm focused and busy, and nothing else hides the group or sends a second", async () => {
    const p = await livePage('/app/settings/#localaccess', { local: LOCAL });
    p.holds.push((call) => call.url === '/app/settings/api/local-access' && call.method === 'PUT');
    const { toggle, yes } = await confirmLocal(p);
    p.press(yes);
    await settle();
    assert.ok(p.doc.activeElement === yes, `focus stays on it: ${at(p)}`);
    assert.ok(yes.getAttribute('aria-busy') === 'true' && !yes.disabled, 'busy, not disabled');
    p.press(yes);
    p.press(p.byId('localAccessConfirmNo'));
    toggle.checked = !toggle.checked;
    p.doc.dispatch(toggle, { type: 'change' });
    await settle();
    assert.ok(!p.byId('localAccessConfirm').hidden, 'the group stays while the choice is out');
    assert.ok(p.doc.activeElement === yes, `and focus stays on its confirm: ${at(p)}`);
    const puts = p.writes().filter((call) => call.url === '/app/settings/api/local-access').length;
    assert.ok(puts === 1, `one save: ${puts}`);
  });

  await test("a local access answer that turns the toggle off lands on the line that says what happened", async () => {
    const p = await livePage('/app/settings/#localaccess', { local: LOCAL });
    p.holds.push((call) => {
      if (call.url !== '/app/settings/api/local-access' || call.method !== 'PUT') return false;
      Promise.resolve().then(() => call.answer({ ...LOCAL, open: false, available: false, message: 'unavailable here' }));
      return true;
    });
    const { yes } = await confirmLocal(p);
    p.press(yes);
    await settle();
    assert.strictEqual(at(p), 'P#localAccessResult', 'the result line');
  });

  await test('local access is told closed when the gate says so, and never open when nothing vouches for it', async () => {
    const ROUTE = '/app/settings/api/local-access';
    const gate = [{ error: 'closed', reason_code: 'local_access_closed' }, 409];
    const lost = [{ error: 'gone' }, 502];
    const cases = {
      // The browser's second copy, after the answer to the first was lost.
      'the gate answers the change': { put: gate, get: gate, open: false, says: /^local access is closed\.$/ },
      'the gate answers the look after a lost change': { put: lost, get: gate, open: false, says: /^local access is closed\.$/ },
      'the look finds it closed': { put: lost, get: [{ ...LOCAL, open: false }, 200], open: false, says: /^local access is closed\.$/ },
      'the endpoint refuses': { put: [{ error: 'not possible here' }, 409], get: [LOCAL, 200], open: true, says: /not possible here/ },
      'nothing answers': { put: lost, get: lost, open: true, says: /couldn.t confirm/ },
    };
    for (const [name, { put, get, open, says }] of Object.entries(cases)) {
      const p = await livePage('/app/settings/#localaccess', { local: LOCAL });
      const { toggle, yes } = await confirmLocal(p);
      p.holds.push((call) => {
        if (call.url !== ROUTE) return false;
        Promise.resolve().then(() => call.answer(...(call.method === 'PUT' ? put : get)));
        return true;
      });
      p.press(yes);
      // Past the minute after which an unanswered change is told as such.
      for (let i = 0; i < 4; i += 1) await readsOver(p);
      const said = p.byId('localAccessResult').textContent;
      assert.match(said, says, `${name}: ${said}`);
      assert.strictEqual(toggle.checked, open, name);
      assert.strictEqual(p.byId('localAccessState').textContent.startsWith(open ? 'open' : 'closed'), true, name);
      assert.strictEqual(p.writes().filter((call) => call.url === ROUTE).length, 1, `${name}: sent once`);
    }
  });

  await test('focus elsewhere when an act answers is left where it is', async () => {
    const p = await livePage('/app/settings/#trash');
    p.holds.push((call) => call.url === '/app/settings/api/trash/erase');
    await eraseVia(p, ['t2']);
    p.press(p.byId('trashConfirmErase'));
    await settle();
    const rail = p.byId('rail-home');
    rail.focus();
    p.holds.length = 0;
    p.held().forEach((call) => call.answer({ done: ['t2'], failed: [] }));
    await settle();
    assert.strictEqual(at(p), 'A#rail-home', 'the rail keeps it');
  });

  // ---- the keys and the per-field saves keep focus, and a pending save goes out as the page goes

  const configPuts = (p) => p.writes().filter((call) => call.url === '/app/settings/api/config' && call.method === 'PUT');
  const typeInto = (el, text) => { el.focus(); el.value = text; };
  const leaveField = (p, el) => { el.blur(); p.doc.dispatch(el, { type: 'blur', bubbles: false }); };
  const FIELDS = [['field-name', 'a new name', '#profile'], ['field-preferred', 'lab', '#profile'], ['field-aliases', 'lab, labby', '#profile'],
    ['field-emails', 'lab@example.com', '#profile'], ['field-timezone', 'Europe/Paris', '#profile']];

  await test('Enter in each auto-save field saves it once, after its half second, and keeps focus in the field: answered, failed and held', async () => {
    for (const [id, text, hash] of FIELDS) {
      for (const mode of ['answered', 'failed', 'held']) {
        const p = await boot(env, `/app/settings/${hash}`);
        if (mode === 'held') p.holds.push((call) => call.method === 'PUT');
        if (mode === 'failed') failing(p, (call) => call.method === 'PUT');
        const field = p.byId(id);
        typeInto(field, text);
        p.key(field, 'Enter');
        assert.ok(p.doc.activeElement === field, `${id} ${mode}: focus stays in the field: ${at(p)}`);
        assert.ok(configPuts(p).length === 0, `${id} ${mode}: not before its half second`);
        p.clock.advance(600);
        await settle();
        assert.ok(configPuts(p).length === 1, `${id} ${mode}: one save: ${configPuts(p).length}`);
        assert.ok(p.doc.activeElement === field, `${id} ${mode}: still in the field: ${at(p)}`);
      }
    }
  });

  await test("a second Enter, and leaving the field, while its save is out send nothing more; a new value still saves", async () => {
    for (const [id, text, hash] of [FIELDS[1], FIELDS[4]]) {
      const p = await boot(env, `/app/settings/${hash}`);
      p.holds.push((call) => call.method === 'PUT');
      const field = p.byId(id);
      typeInto(field, text);
      p.key(field, 'Enter');
      p.clock.advance(200);
      p.key(field, 'Enter');
      p.clock.advance(600);
      await settle();
      assert.ok(configPuts(p).length === 1, `${id}: one save: ${configPuts(p).length}`);
      p.key(field, 'Enter');
      p.doc.dispatch(field, { type: 'change' });
      leaveField(p, field);
      p.clock.advance(600);
      await settle();
      assert.ok(configPuts(p).length === 1, `${id}: still one while it's out: ${configPuts(p).length}`);
      field.focus();
      field.value = `${text} two`;
      p.key(field, 'Enter');
      p.clock.advance(600);
      await settle();
      assert.ok(configPuts(p).length === 1, `${id}: a new value waits for the one before: ${configPuts(p).length}`);
      p.held().filter((call) => call.method === 'PUT').forEach((call) => call.answer({ success: true, config: {} }));
      await settle();
      assert.ok(configPuts(p).length === 2, `${id}: and is then its own save: ${configPuts(p).length}`);
      assert.ok(configPuts(p)[1].body.includes(`${text.split(',')[0]}`) && configPuts(p)[1].body.includes('two'), 'with the newest value');
    }
  });

  await test('leaving an unset field unchanged sends nothing: bio, pronouns, aliases, emails, the preferred name; a set one cleared still saves', async () => {
    const p = await boot(env, '/app/settings/#profile');
    for (const id of ['field-bio', 'field-pronouns', 'field-aliases', 'field-emails', 'field-preferred']) {
      const field = p.byId(id);
      field.focus();
      p.doc.dispatch(field, { type: 'change' });
      leaveField(p, field);
    }
    p.clock.advance(600);
    await settle();
    assert.ok(configPuts(p).length === 0, `nothing written: ${configPuts(p).map((call) => call.body).join(' ')}`);
    const bio = p.byId('field-bio');
    bio.focus();
    bio.value = 'a bio';
    leaveField(p, bio);
    const name = p.byId('field-name');
    name.focus();
    name.value = '';
    leaveField(p, name);
    p.clock.advance(600);
    await settle();
    const sent = configPuts(p).map((call) => JSON.parse(call.body).data);
    assert.deepStrictEqual(sent, [{ bio: 'a bio' }, { name: '' }]);
  });

  async function pendingPreferred(p) {
    p.holds.push((call) => call.method === 'PUT');
    const field = p.byId('field-preferred');
    typeInto(field, 'lab');
    leaveField(p, field);
    p.clock.advance(200);
    assert.ok(configPuts(p).length === 0, 'not yet sent');
    return field;
  }

  await test("a field's save not yet sent goes out as the page goes, once, with keepalive; a restore, a hide, a leave and its timer send nothing more", async () => {
    const p = await boot(env, '/app/settings/#profile');
    await pendingPreferred(p);
    p.window.fire({ type: 'pagehide', persisted: true });
    assert.ok(configPuts(p).length === 1, `the page going sends it: ${configPuts(p).length}`);
    assert.ok(configPuts(p)[0].keepalive === true, 'with keepalive');
    assert.deepStrictEqual(JSON.parse(configPuts(p)[0].body), { section: 'identity', data: { preferred: 'lab' } });
    p.window.fire({ type: 'pageshow', persisted: true });
    p.clock.advance(1000);
    p.doc.visibilityState = 'hidden';
    p.doc.fire({ type: 'visibilitychange' });
    p.leave();
    p.clock.advance(1000);
    await settle();
    assert.ok(configPuts(p).length === 1, `once: ${configPuts(p).length}`);
  });

  await test("hiding the page sends a save not yet sent, once, with keepalive; showing it and the page going after send nothing", async () => {
    const p = await boot(env, '/app/settings/#profile');
    await pendingPreferred(p);
    p.doc.visibilityState = 'hidden';
    p.doc.fire({ type: 'visibilitychange' });
    assert.ok(configPuts(p).length === 1 && configPuts(p)[0].keepalive === true, `hiding sends it, with keepalive: ${configPuts(p).length}`);
    p.doc.visibilityState = 'visible';
    p.doc.fire({ type: 'visibilitychange' });
    p.window.fire({ type: 'pagehide', persisted: false });
    p.clock.advance(1000);
    await settle();
    assert.ok(configPuts(p).length === 1, `once: ${configPuts(p).length}`);
  });

  // Some browsers end the page's connection before `pagehide`, and with it what says
  // whose journal answers.
  const GOING = {
    beforeunload: (p) => p.window.fire({ type: 'beforeunload' }),
    pagehide: (p) => p.window.fire({ type: 'pagehide', persisted: false }),
    'sol-page-resting': (p) => p.window.fire({ type: 'sol-page-resting' }),
    hidden: (p) => { p.doc.visibilityState = 'hidden'; p.doc.fire({ type: 'visibilitychange' }); },
  };
  const shownAgain = (p) => { p.doc.visibilityState = 'visible'; p.doc.fire({ type: 'visibilitychange' }); };
  const typeOn = (p, field, text) => { typeInto(field, text); p.doc.dispatch(field, { type: 'input' }); };
  const putNames = (p) => configPuts(p).map((call) => JSON.parse(call.body).data.preferred);

  await test("a field left just before the page goes, and one the owner is still in, save as it goes, once, with keepalive", async () => {
    for (const still of [false, true]) {
      for (const [going, go] of Object.entries(GOING)) {
        const why = `${going}, ${still ? 'still in the field' : 'left'}`;
        const p = await boot(env, '/app/settings/#profile');
        if (still) {
          p.holds.push((call) => call.method === 'PUT');
          typeOn(p, p.byId('field-preferred'), 'lab');
        } else await pendingPreferred(p);
        go(p);
        assert.deepStrictEqual(putNames(p), ['lab'], why);
        assert.ok(configPuts(p)[0].keepalive === true, `${why}: with keepalive`);
        for (const then of Object.values(GOING)) then(p);
        p.clock.advance(1000);
        await settle();
        assert.deepStrictEqual(putNames(p), ['lab'], `${why}: once`);
      }
    }
  });

  await test('words still in the field go as settings is left for another view too, once, blur or no blur', async () => {
    for (const blurs of [false, true]) {
      const p = await boot(env, '/app/settings/#profile');
      p.holds.push((call) => call.method === 'PUT');
      const field = p.byId('field-preferred');
      typeOn(p, field, 'lab');
      p.leave();
      if (blurs) leaveField(p, field);
      p.clock.advance(1000);
      await settle();
      assert.deepStrictEqual(putNames(p), ['lab'], blurs ? 'a blur after' : 'no blur');
      assert.ok(configPuts(p)[0].keepalive === false, 'plainly');
    }
  });

  await test('the page listens for beforeunload only while there is something to send', async () => {
    const p = await boot(env, '/app/settings/#profile');
    const listens = () => p.window.listenerCount('beforeunload');
    const field = p.byId('field-preferred');
    const drawn = field.value;
    assert.strictEqual(listens(), 0, 'nothing changed');
    typeOn(p, field, 'lab');
    typeOn(p, field, 'labs');
    assert.strictEqual(listens(), 1, 'typing');
    typeOn(p, field, drawn);
    leaveField(p, field);
    assert.strictEqual(listens(), 0, 'left as it was');
    typeOn(p, field, 'lab');
    leaveField(p, field);
    assert.strictEqual(listens(), 1, 'waiting its half second');
    const other = p.byId('field-name');
    typeOn(p, other, 'a new name');
    p.clock.advance(600);
    await settle();
    assert.deepStrictEqual(putNames(p), ['lab']);
    assert.strictEqual(listens(), 1, 'the owner is in another field by then');
    leaveField(p, other);
    p.clock.advance(600);
    await settle();
    assert.strictEqual(listens(), 0, 'both are sent');
    typeOn(p, field, 'lab two');
    p.leave();
    assert.strictEqual(listens(), 0, 'settings has gone');
  });

  // While the page isn't sure whose journal answers, the shell sends no change. The page can
  // be hidden then and stay open.
  const hide = async (p, visibilityState) => {
    p.doc.visibilityState = visibilityState;
    p.doc.fire({ type: 'visibilitychange' });
    await settle();
  };
  const fieldSays = (p, field) => field.closest('.settings-field').textContent.includes(p.window.SolWrites.unsettledText('not_sent'));
  // A journal that has what was saved to it when the page reads it again.
  const rememberingJournal = () => {
    const base = journal();
    const saved = {};
    const answers = (url, opts) => {
      const answer = base(url, opts);
      if (new URL(url, ORIGIN).pathname !== '/app/settings/api/config') return answer;
      if (String(opts?.method || 'GET').toUpperCase() === 'PUT') Object.assign(saved, JSON.parse(opts.body).data);
      if (answer.config) return { ...answer, config: { ...answer.config, identity: { ...answer.config.identity, ...saved } } };
      return { ...answer, identity: { ...answer.identity, ...saved } };
    };
    return { answers, saved };
  };

  await test("a field's save the page couldn't send as it was hidden keeps its text and says so, and goes once the owner saves it again", async () => {
    for (const lock of [null, { doubtful: false, proven: true }, { doubtful: true, proven: false }, { doubtful: true, proven: false, left: true }]) {
      const p = await boot(env, '/app/settings/#profile');
      const field = await pendingPreferred(p);
      p.holds.length = 0;
      if (lock) p.window.solDashboardLock = lock;
      await hide(p, 'hidden');
      const name = JSON.stringify(lock);
      if (!lock?.doubtful) {
        assert.strictEqual(configPuts(p).length, 1, name);
        assert.ok(!fieldSays(p, field) && !p.kept().unfinished, name);
        continue;
      }
      await hide(p, 'visible');
      p.clock.advance(5000);
      await settle();
      assert.strictEqual(configPuts(p).length, 0, `${name}: not sent, then or later`);
      assert.strictEqual(field.value, 'lab', name);
      assert.ok(fieldSays(p, field) && p.kept().unfinished, `${name}: said, and still to save`);
      if (lock.left) continue;
      lock.doubtful = false;
      lock.proven = true;
      p.clock.advance(5000);
      await settle();
      assert.strictEqual(configPuts(p).length, 0, 'nothing goes by itself once the page is sure');
      typeInto(field, 'labs');
      leaveField(p, field);
      p.clock.advance(600);
      await settle();
      assert.deepStrictEqual(configPuts(p).map((call) => JSON.parse(call.body).data), [{ preferred: 'labs' }]);
      assert.ok(!fieldSays(p, field) && !p.kept().unfinished, 'saved');
    }
  });

  await test("a page hidden while it's still asking whose journal answers sends no field's save to another, and keeps the text", async () => {
    for (const same of [true, false]) {
      const p = await boot(env, '/app/settings/#profile', { answers: rememberingJournal().answers });
      const field = await pendingPreferred(p);
      p.holds.length = 0;
      let answer;
      const asked = new Promise((resolve) => { answer = resolve; });
      const lock = p.window.solDashboardLock = { doubtful: false, proven: false, sameForChange: () => asked };
      const holds = new Set();
      p.window.solPlaces = { ...p.window.solPlaces, holdPage(fn) { holds.add(fn); return () => holds.delete(fn); } };
      const asks = () => [...holds].some((fn) => fn());
      await hide(p, 'hidden');
      assert.strictEqual(configPuts(p).length, 0, 'nothing goes before the answer');
      await hide(p, 'visible');
      assert.strictEqual(field.value, 'lab', 'shown again before the answer');
      assert.ok(asks() && p.kept().state.typed.some(({ now }) => now === 'lab'), 'its words are kept, and a close is asked about');
      Object.assign(lock, same ? { proven: true } : { doubtful: true, left: true });
      answer(same ? 'same' : 'no');
      await settle();
      p.clock.advance(5000);
      await settle();
      const sent = configPuts(p).map((call) => JSON.parse(call.body).data);
      assert.strictEqual(field.value, 'lab');
      assert.deepStrictEqual(sent, same ? [{ preferred: 'lab' }] : [], 'once to its own, never to another');
      assert.deepStrictEqual([fieldSays(p, field), p.kept().unfinished], [!same, !same], 'and said when it is still to save');
    }
  });

  await test("closing the page is asked about while a field's save is unsent and the page isn't sure whose journal answers", async () => {
    const holds = new Set();
    const p = await boot(env, '/app/settings/#profile');
    p.window.solPlaces = { holdPage(fn) { holds.add(fn); return () => holds.delete(fn); } };
    const asks = () => [...holds].some((fn) => fn());
    const lock = p.window.solDashboardLock = { doubtful: false, proven: true };
    const field = await pendingPreferred(p);
    p.holds.length = 0;
    assert.ok(!asks(), 'the page is sure: it goes with the page');
    for (const unsure of [{ proven: false }, { proven: false, doubtful: true }]) {
      Object.assign(lock, { doubtful: false, proven: true }, unsure);
      assert.ok(asks(), JSON.stringify(unsure));
    }
    Object.assign(lock, { doubtful: false, proven: false, nameless: true });
    assert.ok(!asks(), 'a journal with no name of its own isn\'t waited for');
    Object.assign(lock, { nameless: false, proven: true });
    p.clock.advance(600);
    await settle();
    assert.deepStrictEqual([configPuts(p).length, holds.size], [1, 0], 'sent, and nothing listens any more');
    typeInto(field, 'labs');
    leaveField(p, field);
    Object.assign(lock, { doubtful: true, proven: false });
    p.clock.advance(600);
    await settle();
    assert.ok(fieldSays(p, field) && holds.size === 0, 'refused and said: no longer on its way');
  });

  await test("a field's save that waits for the one before it isn't lost when the page is hidden and couldn't send it", async () => {
    for (const sure of [true, false]) {
      const { answers, saved } = rememberingJournal();
      const p = await boot(env, '/app/settings/#profile', { answers });
      const field = p.byId('field-preferred');
      p.holds.push((call) => call.method === 'PUT' && configPuts(p).length === 1);
      for (const text of ['lab', 'labs']) {
        typeInto(field, text);
        leaveField(p, field);
        p.clock.advance(600);
        await settle();
      }
      assert.strictEqual(configPuts(p).length, 1, 'the second waits');
      const lock = p.window.solDashboardLock = { doubtful: true, proven: false };
      await hide(p, 'hidden');
      await hide(p, 'visible');
      assert.strictEqual(configPuts(p).length, 1, 'not sent as the page was hidden');
      if (sure) Object.assign(lock, { doubtful: false, proven: true });
      saved.preferred = 'lab';
      configPuts(p)[0].answer({ success: true, config: { identity: { preferred: 'lab' } } });
      await settle();
      p.clock.advance(1000);
      await settle();
      assert.deepStrictEqual(configPuts(p).map((call) => JSON.parse(call.body).data.preferred), sure ? ['lab', 'labs'] : ['lab'], 'in its turn, if the page is sure by then');
      assert.deepStrictEqual([field.value, fieldSays(p, field), p.kept().unfinished], ['labs', !sure, !sure]);
    }
  });

  await test('an in-page leave still sends a pending save without keepalive, and adds no listener that outlives settings', async () => {
    const p = await boot(env, '/app/settings/#profile');
    await firstChange(p);
    const before = listenerCounts(p);
    await pendingPreferred(p);
    p.leave();
    assert.ok(configPuts(p).length === 1 && configPuts(p)[0].keepalive === false, 'sent by the leave, plainly');
    p.window.fire({ type: 'pagehide', persisted: false });
    assert.ok(configPuts(p).length === 1, 'a pagehide after sends nothing');
    const after = listenerCounts(p);
    assert.ok(after[0] < before[0] && after[1] < before[1], `the window's and the document's listeners go with settings: ${before} → ${after}`);
  });

  const busyNotDisabled = (el) => el.getAttribute('aria-busy') === 'true' && el.getAttribute('aria-disabled') === 'true' && !el.disabled;
  const offNotBusy = (el) => el.getAttribute('aria-disabled') === 'true' && el.getAttribute('aria-busy') === null && !el.disabled;
  function holdGranola(p, method, url) {
    const held = {};
    p.holds.push((call) => {
      if (call.url !== url || call.method !== method || held.call) return false;
      held.call = call;
      return true;
    });
    held.release = (body = {}, status = 200) => { p.holds.length = 0; held.call.answer(body, status); };
    return held;
  }

  // ---- speech processing, leave out other voices, photos of people

  await test('speech processing stays focused and busy while its save is out; unreadable after, it keeps focus and the choice from before, and says so', async () => {
    const extra = { '/app/settings/api/transcribe': { backends: [], parakeet_embedded: true } };
    const base = journal(extra);
    const read = { fails: false };
    const p = await boot(env, '/app/settings/#transcription', { answers: (url, opts) => {
      const method = String(opts?.method || 'GET').toUpperCase();
      if (url.startsWith('/app/settings/api/config') && method === 'GET' && read.fails) return undefined;
      return base(url, opts);
    } });
    const select = p.byId('field-transcribe-processing');
    const held = holdGranola(p, 'PUT', '/app/settings/api/config');
    select.focus();
    select.value = 'confidential';
    p.doc.dispatch(select, { type: 'change' });
    await settle();
    assert.ok(p.doc.activeElement === select && busyNotDisabled(select), `busy and focused: ${at(p)}`);
    select.value = 'local';
    p.doc.dispatch(select, { type: 'change' });
    await settle();
    assert.ok(configPuts(p).length === 1, `one save: ${configPuts(p).length}`);
    read.fails = true;
    held.release({ success: false }, 503);
    await settle();
    await readsOver(p);
    assert.ok(!select.disabled && select.getAttribute('aria-busy') === null && select.value === 'default', 'the choice from before, free to change');
    assert.ok(p.doc.activeElement === select, `focus stays: ${at(p)}`);
    assert.ok(p.byId('transcribeProcessingHelp').textContent.includes(p.window.SolWrites.unsettledText('unconfirmed')), 'and it says so');
  });

  await test('leave out other voices stays focused and busy while turning off, and a second press sends nothing; its confirm focuses the switch at once', async () => {
    const extra = {
      '/app/settings/api/config': { identity: { name: 'owner', timezone: 'UTC' }, transcribe: { owner_voice_only: true }, env: {}, runtime_env: {}, key_validation: {}, trash: { erase_after_days: 7 } },
      '/app/settings/api/transcribe/owner-voice': { available: true, today: { left_out_s: 0, recordings: 0 }, pending_deletions: 0 },
    };
    const p = await boot(env, '/app/settings/#transcription', { answers: journal(extra) });
    const held = holdGranola(p, 'PUT', '/app/settings/api/config');
    const toggle = p.byId('ownerVoiceOnly');
    toggle.focus();
    tick(p, toggle);
    await settle();
    assert.ok(p.doc.activeElement === toggle && busyNotDisabled(toggle), `busy and focused: ${at(p)}`);
    tick(p, toggle);
    await settle();
    assert.ok(configPuts(p).length === 1, `one save: ${configPuts(p).length}`);
    held.release({ success: true, config: { transcribe: { owner_voice_only: false } } });
    await settle();
    assert.ok(p.doc.activeElement === toggle && toggle.getAttribute('aria-busy') === null, `kept: ${at(p)}`);
    // On again, through its confirm: the switch has focus at once, busy.
    p.holds.push((call) => call.method === 'PUT');
    tick(p, toggle);
    await settle();
    const before = p.window.ConveyModalLayer.reconciles;
    p.press(p.byId('ownerVoiceConsentConfirm'));
    assert.ok(p.window.ConveyModalLayer.reconciles > before, 'the layer reconciled as the dialog closed');
    await settle();
    assert.ok(p.doc.activeElement === toggle && busyNotDisabled(toggle), `the switch, busy: ${at(p)}`);
  });

  await test('photos of people stays focused and busy while its save is out; its erase keeps its button busy and focused through the confirm', async () => {
    const extra = { '/app/settings/api/config': { identity: { name: 'owner', timezone: 'UTC' }, transcribe: {}, faces: { enabled: false }, env: {}, runtime_env: {}, key_validation: {}, trash: { erase_after_days: 7 } } };
    const p = await boot(env, '/app/settings/#vision', { answers: journal(extra) });
    const clearHeld = holdGranola(p, 'POST', '/app/entities/api/journal/faces/clear');
    const clear = p.byId('facesClearBtn');
    clear.focus();
    p.press(clear);
    await settle();
    p.press(p.byId('facesClearConfirm'));
    await settle();
    assert.ok(p.doc.activeElement === clear && busyNotDisabled(clear), `the erase, busy: ${at(p)}`);
    const toggle = p.byId('facesEnabled');
    assert.ok(offNotBusy(toggle), 'the switch is off while the erase is out');
    tick(p, toggle);
    await settle();
    assert.ok(configPuts(p).length === 0, 'and a press on it sends nothing');
    p.press(clear);
    await settle();
    assert.ok(p.shownModals().length === 0, 'no second confirm');
    clearHeld.release({ removed: 2 });
    await settle();
    assert.ok(p.doc.activeElement === clear && clear.getAttribute('aria-busy') === null, `kept after: ${at(p)}`);
    const held = holdGranola(p, 'PUT', '/app/settings/api/config');
    toggle.focus();
    tick(p, toggle);
    await settle();
    assert.ok(p.doc.activeElement === toggle && busyNotDisabled(toggle), `the switch, busy: ${at(p)}`);
    tick(p, toggle);
    await settle();
    assert.ok(configPuts(p).length === 1, `one save: ${configPuts(p).length}`);
    held.release({ success: true, config: { faces: { enabled: true } } });
    await settle();
    assert.ok(p.doc.activeElement === toggle, `kept: ${at(p)}`);
  });

  await test('photos of people uses widened copy by default on desktop and reverts when photo_match_enabled is false or unavailable', async () => {
    const slotIds = [
      'facesToggleLabel',
      'facesDescription',
      'facesHowRuns',
      'facesHowPace',
      'facesHowAgents',
      'facesHowMatching',
      'facesClearIntro',
      'facesClearStays',
    ];
    const baseCfg = {
      identity: { name: 'owner', timezone: 'UTC' },
      transcribe: {},
      faces: { enabled: false, photo_match_enabled: false },
      env: {},
      runtime_env: {},
      key_validation: {},
      trash: { erase_after_days: 7 },
    };
    const pOff = await boot(env, '/app/settings/#vision', {
      answers: journal({ '/app/settings/api/config': baseCfg }),
    });
    const offTexts = Object.fromEntries(slotIds.map((id) => [id, pOff.byId(id).textContent]));

    const pDefault = await boot(env, '/app/settings/#vision', {
      answers: journal({
        '/app/settings/api/config': {
          ...baseCfg,
          faces: undefined,
        },
      }),
    });
    for (const id of slotIds) {
      const onText = pDefault.byId(id).textContent;
      assert.ok(onText && onText.length > 0, `slot ${id} renders text by default on desktop`);
      assert.notStrictEqual(onText, offTexts[id], `slot ${id} uses widened key by default on desktop`);
    }

    const pMobile = await boot(env, '/app/settings/#vision', {
      answers: journal({
        '/app/settings/api/config': {
          ...baseCfg,
          faces: { enabled: false, available: false },
        },
      }),
    });
    for (const id of slotIds) {
      assert.strictEqual(pMobile.byId(id).textContent, offTexts[id], `slot ${id} keeps meeting-only copy when unavailable`);
    }
  });


  // ---- the facet pages keep focus

  const FP = `/app/settings/facets/${SLUG}`;
  const facetPuts = (p) => p.writes().filter((call) => call.url === `/app/settings/api/facet/${SLUG}` && call.method === 'PUT');
  const writesTo = (p, method, url) => p.writes().filter((call) => call.method === method && call.url === url);
  // As a browser does, blur() fires the element's blur.
  // An input's select() has nothing to model here.
  const editable = (el) => { el.select = () => {}; return el; };
  const blurFires = (p, el) => { const own = el.blur; el.blur = function () { const was = p.doc.activeElement === this; own.call(this); if (was) p.doc.dispatch(this, { type: 'blur', bubbles: false }); }; };
  const ACT = (id, extra = {}) => ({ id, name: id, description: '', emoji: '', icon_svg: '', priority: 'normal', ...extra });
  // A facet page whose activities answer as the journal does: a remove takes
  // one out, an add puts one in.
  async function activitiesPage({ attached = ['a1', 'a2', 'a3'], defaults = ['a1', 'a2', 'a3'], extra = {} } = {}) {
    let on = [...attached];
    const base = journal(extra);
    const acts = `/app/settings/api/facet/${SLUG}/activities`;
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      const method = String(opts?.method || 'GET').toUpperCase();
      if (u.pathname === acts && method === 'GET') return { activities: on.map((id) => ACT(id)), defaults: defaults.map((id) => ACT(id)) };
      if (u.pathname === acts && method === 'POST') { on.push(JSON.parse(opts.body).id); return { success: true }; }
      if (u.pathname.startsWith(acts + '/') && method === 'DELETE') { on = on.filter((id) => id !== u.pathname.slice(acts.length + 1)); return { success: true }; }
      return base(url, opts);
    };
    const p = await boot(env, FP, { answers });
    p.press(p.byId('facetDetailTabActivities'));
    await settle();
    p.take = (id) => { on = on.filter((x) => x !== id); };
    p.put = (id) => { on.push(id); };
    return p;
  }
  const removeOf = (p, id) => p.qa('#attachedActivitiesList .activity-remove').find((el) => el.dataset.id === id);
  const priorityOf = (p, id) => p.qa('#attachedActivitiesList .activity-priority').find((el) => el.dataset.id === id);
  const chipOf = (p, id) => p.qa('#defaultActivitiesList .activity-chip').find((el) => el.dataset.id === id);

  await test("the facet create dialog's add stays focused and busy while it is out, and a second press or Enter in the name sends nothing; refused, it keeps focus", async () => {
    const p = await boot(env, '/app/settings/#facets');
    const held = holdGranola(p, 'POST', '/app/settings/api/facet');
    p.press(p.qa('.facets-list-action')[0]);
    await settle();
    p.byId('facetCreateName').value = 'lab new';
    const submit = p.byId('facetCreateSubmit');
    submit.focus();
    p.doc.dispatch(p.byId('facetCreateForm'), { type: 'submit' });
    await settle();
    assert.ok(p.doc.activeElement === submit && busyNotDisabled(submit), `the add, busy: ${at(p)}`);
    p.doc.dispatch(p.byId('facetCreateForm'), { type: 'submit' });
    await settle();
    assert.ok(writesTo(p, 'POST', '/app/settings/api/facet').length === 1, `one add: ${writesTo(p, 'POST', '/app/settings/api/facet').length}`);
    held.release({ success: false, error: 'a facet with that name already exists' }, 409);
    await settle();
    assert.ok(p.doc.activeElement === submit && submit.getAttribute('aria-busy') === null && !submit.disabled, `refused, kept on the add: ${at(p)}`);
  });

  await test("a facet's mute stays focused and busy while its save is out, a second press sends nothing, and it is the same button after", async () => {
    const p = await boot(env, FP);
    const held = holdGranola(p, 'PUT', `/app/settings/api/facet/${SLUG}`);
    const mute = p.byId('facetMuteAction');
    mute.focus();
    p.press(mute);
    await settle();
    assert.ok(p.doc.activeElement === mute && busyNotDisabled(mute), `the mute, busy: ${at(p)}`);
    p.press(mute);
    await settle();
    assert.ok(facetPuts(p).length === 1, `one save: ${facetPuts(p).length}`);
    assert.ok(p.doc.activeElement === mute && busyNotDisabled(mute), `still busy after a second press: ${at(p)}`);
    held.release({ success: true, config: { title: 'Work', color: '#c00', muted: true } });
    await settle();
    assert.ok(p.doc.activeElement === mute && mute.getAttribute('aria-busy') === null, `kept after: ${at(p)}`);
    assert.ok(mute.textContent === 'unmute', 'and says what it does now');
  });

  await test("Enter in the facet's name saves it once and puts focus on the name as shown; the same name again while it's out sends nothing", async () => {
    const p = await boot(env, FP);
    const held = holdGranola(p, 'PUT', `/app/settings/api/facet/${SLUG}`);
    const display = p.byId('facetTitleDisplay');
    const input = editable(p.byId('facetTitleInput'));
    blurFires(p, input);
    display.focus();
    p.key(display, 'Enter');
    assert.ok(p.doc.activeElement === input, `editing: ${at(p)}`);
    input.value = 'Work two';
    p.key(input, 'Enter');
    await settle();
    assert.ok(p.doc.activeElement === display, `the name as shown: ${at(p)}`);
    assert.ok(facetPuts(p).length === 1, `one save: ${facetPuts(p).length}`);
    p.key(display, 'Enter');
    input.value = 'Work two';
    p.key(input, 'Enter');
    await settle();
    assert.ok(facetPuts(p).length === 1, `the value on its way isn't sent again: ${facetPuts(p).length}`);
    held.release({ success: true, config: { title: 'Work two', color: '#c00', muted: false } });
    await settle();
    assert.ok(p.doc.activeElement === display, `kept after: ${at(p)}`);
    p.key(display, 'Enter');
    input.value = '';
    p.key(input, 'Enter');
    await settle();
    assert.ok(p.doc.activeElement === display && facetPuts(p).length === 1, `an emptied name saves nothing and lands on the name: ${at(p)}`);
  });

  await test("a facet's icon and color pickers open from the keyboard and restore focus", async () => {
    const p = await boot(env, FP, {
      answers: journal({
        '/app/settings/api/icons?q=': { icons: [{ name: 'briefcase', svg: '<svg viewBox="0 0 24 24"></svg>' }] },
        '/app/settings/api/emojis?q=': { emojis: [{ emoji: '🧪', label: 'test tube' }] },
        [`/app/settings/api/facet/${SLUG}`]: { facet: SLUG, config: { title: 'Work', color: '#cc0000', emoji: '', icon: '', muted: false } },
        [`/app/settings/api/facet/${SLUG}#PUT`]: { success: true, config: { title: 'Work', color: '#cc0000', emoji: '🧪', icon: '', muted: false } },
      }),
    });
    const trigger = p.byId('iconTrigger');
    trigger.focus();
    p.press(trigger);
    await settle();
    assert.deepStrictEqual(p.shownModals(), ['iconPickerModal']);
    p.press(p.byId('iconTabEmoji'));
    await settle();
    const emojiBtn = p.qa('#iconResultsGrid .icon-result-btn')[0];
    assert.ok(emojiBtn, 'emoji results render');
    p.press(emojiBtn);
    p.press(p.byId('applyIconBtn'));
    await settle();
    assert.strictEqual(p.doc.activeElement, trigger, `focus returns to icon trigger: ${at(p)}`);
    const puts = facetPuts(p);
    assert.ok(puts.length === 1 && JSON.parse(puts[0].body).emoji === '🧪' && JSON.parse(puts[0].body).icon === '', 'one save clearing icon and setting emoji');
    const color = p.byId('colorTrigger');
    color.focus();
    p.key(color, ' ');
    await settle();
    assert.deepStrictEqual(p.shownModals(), ['colorPickerModal']);
  });

  await test("the unified icon picker's paste emoji box takes one joined emoji whole, refuses a digit or a word, and Escape closes without saving", async () => {
    const p = await boot(env, FP, {
      answers: journal({
        '/app/settings/api/icons?q=': { icons: [{ name: 'briefcase', svg: '<svg viewBox="0 0 24 24"></svg>' }] },
        '/app/settings/api/emojis?q=': { emojis: [{ emoji: '🎩', label: 'top hat' }] },
        [`/app/settings/api/facet/${SLUG}#PUT`]: { success: true, config: { title: 'Work', color: '#cc0000', emoji: '🧑‍💻', icon: '', muted: false } },
      }),
    });
    const trigger = p.byId('iconTrigger');
    const paste = p.byId('emojiPasteInput');
    const feedback = p.byId('emojiPasteFeedback');
    p.press(trigger);
    await settle();
    p.press(p.byId('iconTabEmoji'));
    await settle();
    for (const refused of ['2', 'hat 🎩']) {
      paste.value = refused;
      p.doc.dispatch(paste, { type: 'input' });
      p.key(paste, 'Enter');
      await settle();
      assert.ok(facetPuts(p).length === 0 && !feedback.hidden, `${refused} is refused and not saved`);
    }
    paste.value = '🎩';
    p.doc.dispatch(paste, { type: 'input' });
    p.key(p.byId('iconPickerModal'), 'Escape');
    await settle();
    assert.ok(facetPuts(p).length === 0 && p.doc.activeElement === trigger, `Escape saves nothing and returns focus: ${at(p)}`);
    p.press(trigger);
    await settle();
    p.press(p.byId('iconTabEmoji'));
    await settle();
    paste.value = '🧑‍💻';
    p.doc.dispatch(paste, { type: 'input' });
    p.key(paste, 'Enter');
    await settle();
    const puts = facetPuts(p);
    assert.ok(puts.length === 1 && JSON.parse(puts[0].body).emoji === '🧑‍💻' && JSON.parse(puts[0].body).icon === '', `a joined emoji is saved whole: ${puts.map((c) => c.body)}`);
  });

  await test("an activity's remove stays busy while it is out and sends one; its answer lands on the next row's priority, else the one before, else the heading", async () => {
    const p = await activitiesPage();
    const held = holdGranola(p, 'DELETE', `/app/settings/api/facet/${SLUG}/activities/a2`);
    const remove = removeOf(p, 'a2');
    remove.focus();
    p.press(remove);
    await settle();
    assert.ok(p.doc.activeElement === remove && busyNotDisabled(remove), `the remove, busy: ${at(p)}`);
    p.press(remove);
    await settle();
    assert.ok(p.writes().filter((c) => c.method === 'DELETE').length === 1, 'one remove');
    p.take('a2');
    held.release({ success: true });
    await settle();
    assert.ok(p.doc.activeElement === priorityOf(p, 'a3'), `the next row: ${at(p)} ${p.doc.activeElement.dataset?.id}`);
    removeOf(p, 'a3').focus();
    p.press(removeOf(p, 'a3'));
    await settle();
    assert.ok(p.doc.activeElement === priorityOf(p, 'a1'), `the one before: ${at(p)} ${p.doc.activeElement.dataset?.id}`);
    removeOf(p, 'a1').focus();
    p.press(removeOf(p, 'a1'));
    await settle();
    assert.ok(p.doc.activeElement === p.q('#facetDetailActivities h3'), `the heading: ${at(p)}`);
  });

  await test("an activity's priority stays busy while its save is out and keeps the choice sent; a failure puts the saved choice back at once, and lands on it drawn again once the pick has settled", async () => {
    const p = await activitiesPage();
    const held = holdGranola(p, 'PUT', `/app/settings/api/facet/${SLUG}/activities/a2`);
    const select = priorityOf(p, 'a2');
    select.focus();
    select.value = 'high';
    p.doc.dispatch(select, { type: 'change' });
    await settle();
    assert.ok(p.doc.activeElement === select && busyNotDisabled(select), `busy: ${at(p)}`);
    select.value = 'low';
    p.doc.dispatch(select, { type: 'change' });
    await settle();
    assert.ok(p.writes().filter((c) => c.method === 'PUT').length === 1 && select.value === 'high', `one save, the choice sent: ${select.value}`);
    held.release({ error: 'lab: failed' }, 503);
    await settle();
    assert.ok(priorityOf(p, 'a2') === select && select.value === 'normal' && p.doc.activeElement === select, `put back at once, on the same select: ${select.value} ${at(p)}`);
    p.clock.advance(2000);
    await settle();
    const again = priorityOf(p, 'a2');
    assert.ok(again !== select && p.doc.activeElement === again, `the same choice, drawn again: ${at(p)}`);
  });

  await test("a default's priority, on a facet that shows every default: one PUT of the priority alone, and kept when it's answered, with nothing drawn again", async () => {
    const all = ['meeting', 'coding', 'email'];
    const p = await activitiesPage({ attached: all, defaults: all });
    const url = `/app/settings/api/facet/${SLUG}/activities/coding`;
    const held = holdGranola(p, 'PUT', url);
    const select = priorityOf(p, 'coding');
    const reads = () => p.calls.filter((c) => c.method === 'GET' && c.url === `/app/settings/api/facet/${SLUG}/activities`).length;
    const readsBefore = reads();
    select.focus();
    select.value = 'high';
    p.doc.dispatch(select, { type: 'change' });
    await settle();
    held.release({ success: true, activity: ACT('coding', { priority: 'high' }) }, 200);
    await settle();
    const puts = writesTo(p, 'PUT', url);
    assert.ok(puts.length === 1 && JSON.stringify(JSON.parse(puts[0].body)) === '{"priority":"high"}', `one PUT, the priority alone: ${JSON.stringify(puts)}`);
    assert.ok(priorityOf(p, 'coding') === select && select.value === 'high', `kept, not drawn again: ${select.value}`);
    assert.ok(p.doc.activeElement === select, `focus on the select: ${at(p)}`);
    assert.ok(reads() === readsBefore, `no read after: ${reads() - readsBefore}`);
  });

  // A default's description, instructions and remove, on a facet that shows
  // every default: what the page does with the journal's answer, a refusal (as
  // a facet that stores none answered before) or a save.
  const DEFAULTS_SHOWN = ['meeting', 'coding', 'email'];
  const listGets = (p) => p.calls.filter((c) => c.method === 'GET' && c.url === `/app/settings/api/facet/${SLUG}/activities`).length;
  const failed = (p) => p.notices.filter((notice) => notice.icon === 'circle-x').length;
  const NOT_FOUND = [{ error: 'activity not found', reason_code: 'activity_not_found' }, 404];
  // A click opens the field's edit; its input takes focus.
  function openEdit(p, kind, id) {
    const made = p.doc.createElement.bind(p.doc);
    p.doc.createElement = (tag) => { const el = editable(made(tag)); blurFires(p, el); return el; };
    const field = p.qa(`#attachedActivitiesList .activity-${kind}-editable`).find((el) => el.dataset.id === id);
    p.press(field);
    const input = p.q('#attachedActivitiesList .activity-desc-input');
    assert.ok(input && p.doc.activeElement === input, `editing: ${at(p)}`);
    return { field, input };
  }
  const editedTo = async (p, kind, id, text, answer, leave = 'Enter') => {
    const url = `/app/settings/api/facet/${SLUG}/activities/${id}`;
    const held = holdGranola(p, 'PUT', url);
    const { field, input } = openEdit(p, kind, id);
    const gets = listGets(p);
    const next = priorityOf(p, id);
    input.value = text;
    if (leave === 'Enter') p.key(input, 'Enter');
    else { next.focus(); p.doc.dispatch(input, { type: 'blur', bubbles: false }); }
    await settle();
    held.release(...answer);
    await settle();
    return { field, next, gets, puts: writesTo(p, 'PUT', url) };
  };
  for (const [kind, key] of [['desc', 'description'], ['instructions', 'instructions']]) {
    await test(`a default's ${key} edit, then Enter: refused, one PUT, the list drawn again with the text still being edited, and focus on the page; saved, one PUT, nothing drawn again, the text kept`, async () => {
      {
        const p = await activitiesPage({ attached: DEFAULTS_SHOWN, defaults: DEFAULTS_SHOWN });
        const { field, gets, puts } = await editedTo(p, kind, 'coding', 'mine', NOT_FOUND);
        assert.ok(puts.length === 1 && JSON.stringify(JSON.parse(puts[0].body)) === JSON.stringify({ [key]: 'mine' }), `one PUT of the ${key}: ${puts.length}`);
        assert.ok(failed(p) === 1, `a failure notice: ${failed(p)}`);
        assert.ok(listGets(p) === gets + 1 && !field.isConnected, `drawn again: ${listGets(p) - gets}`);
        const still = p.qa('#attachedActivitiesList .activity-desc-input');
        assert.ok(still.length === 1 && still[0].value === 'mine' && still[0].dataset.id === 'coding', 'what was typed is still there to send');
        assert.ok(p.doc.activeElement === p.doc.body, `focus on the page: ${at(p)}`);
      }
      {
        const p = await activitiesPage({ attached: DEFAULTS_SHOWN, defaults: DEFAULTS_SHOWN });
        const { field, gets, puts } = await editedTo(p, kind, 'coding', 'mine', [{ success: true, activity: ACT('coding', { [key]: 'mine' }) }, 200]);
        assert.ok(puts.length === 1, `one PUT: ${puts.length}`);
        assert.ok(failed(p) === 0, `no failure notice: ${failed(p)}`);
        assert.ok(listGets(p) === gets && field.isConnected && field.textContent === 'mine', `not drawn again, the text kept: ${listGets(p) - gets}`);
        assert.ok(p.doc.activeElement === p.doc.body, `focus on the page: ${at(p)}`);
      }
    });
  }

  await test("a default's description edit, then Tab to its priority: refused, focus on that priority drawn again; saved, on the same priority, nothing drawn again", async () => {
    {
      const p = await activitiesPage({ attached: DEFAULTS_SHOWN, defaults: DEFAULTS_SHOWN });
      const { next, gets, puts } = await editedTo(p, 'desc', 'coding', 'mine', NOT_FOUND, 'Tab');
      const again = priorityOf(p, 'coding');
      assert.ok(puts.length === 1 && listGets(p) === gets + 1, `one PUT, drawn again: ${puts.length} ${listGets(p) - gets}`);
      assert.ok(again !== next && p.doc.activeElement === again, `the priority drawn again: ${at(p)}`);
    }
    {
      const p = await activitiesPage({ attached: DEFAULTS_SHOWN, defaults: DEFAULTS_SHOWN });
      const { next, gets, puts } = await editedTo(p, 'desc', 'coding', 'mine', [{ success: true, activity: ACT('coding', { description: 'mine' }) }, 200], 'Tab');
      assert.ok(puts.length === 1 && listGets(p) === gets, `one PUT, not drawn again: ${puts.length} ${listGets(p) - gets}`);
      assert.ok(priorityOf(p, 'coding') === next && p.doc.activeElement === next, `the same priority: ${at(p)}`);
    }
  });

  await test("a default's remove: refused, one DELETE, nothing drawn again and focus kept on it; saved, one DELETE, drawn again and focus on the next row's priority", async () => {
    const url = `/app/settings/api/facet/${SLUG}/activities/coding`;
    {
      const p = await activitiesPage({ attached: DEFAULTS_SHOWN, defaults: DEFAULTS_SHOWN });
      const held = holdGranola(p, 'DELETE', url);
      const remove = removeOf(p, 'coding');
      const gets = listGets(p);
      remove.focus();
      p.press(remove);
      await settle();
      held.release({ error: 'that one stays', reason_code: 'activity_protected' }, 400);
      await settle();
      assert.ok(writesTo(p, 'DELETE', url).length === 1 && failed(p) === 1, `one DELETE, a failure notice: ${failed(p)}`);
      // Read once, in case the refusal was of a second copy the browser sent.
      assert.ok(listGets(p) === gets + 1 && removeOf(p, 'coding') === remove, `not drawn again: ${listGets(p) - gets}`);
      assert.ok(p.doc.activeElement === remove && remove.getAttribute('aria-busy') === null, `kept on the remove: ${at(p)}`);
    }
    {
      const p = await activitiesPage({ attached: DEFAULTS_SHOWN, defaults: DEFAULTS_SHOWN });
      const held = holdGranola(p, 'DELETE', url);
      const remove = removeOf(p, 'coding');
      const gets = listGets(p);
      remove.focus();
      p.press(remove);
      await settle();
      p.take('coding');
      held.release({ success: true }, 200);
      await settle();
      assert.ok(writesTo(p, 'DELETE', url).length === 1 && failed(p) === 0, `one DELETE, no failure notice: ${failed(p)}`);
      assert.ok(listGets(p) === gets + 1 && !removeOf(p, 'coding'), `drawn again without it: ${listGets(p) - gets}`);
      assert.ok(p.doc.activeElement === priorityOf(p, 'email'), `the next row: ${at(p)} ${p.doc.activeElement.dataset?.id}`);
    }
  });

  await test('a default activity adds by Enter or Space, once while out, and lands on the next one left to add, else on "add custom activity"', async () => {
    const p = await activitiesPage({ attached: [], defaults: ['a1', 'a2'] });
    const held = holdGranola(p, 'POST', `/app/settings/api/facet/${SLUG}/activities`);
    const chip = chipOf(p, 'a1');
    chip.focus();
    p.key(chip, 'Enter');
    await settle();
    assert.ok(p.doc.activeElement === chip && chip.getAttribute('aria-busy') === 'true', `the chip, busy: ${at(p)}`);
    p.key(chip, ' ');
    p.press(chip);
    await settle();
    assert.ok(p.writes().filter((c) => c.method === 'POST').length === 1, 'one add');
    p.put('a1');
    held.release({ success: true });
    await settle();
    assert.ok(p.doc.activeElement === chipOf(p, 'a2'), `the next chip: ${at(p)} ${p.doc.activeElement.dataset?.id}`);
    p.key(chipOf(p, 'a2'), ' ');
    await settle();
    assert.ok(p.doc.activeElement === p.byId('addCustomActivityBtn'), `none left: ${at(p)}`);
  });

  await test("a custom activity's add stays busy while it is out, and a second press sends nothing", async () => {
    const p = await activitiesPage();
    const held = holdGranola(p, 'POST', `/app/settings/api/facet/${SLUG}/activities`);
    p.press(p.byId('addCustomActivityBtn'));
    await settle();
    p.byId('customActivityName').value = 'lab';
    const save = p.byId('saveCustomActivityBtn');
    save.focus();
    p.press(save);
    await settle();
    assert.ok(p.doc.activeElement === save && busyNotDisabled(save), `busy: ${at(p)}`);
    p.press(save);
    await settle();
    assert.ok(p.writes().filter((c) => c.method === 'POST').length === 1, 'one add');
    held.release({ error: 'lab: failed' }, 503);
    await settle();
    assert.ok(p.doc.activeElement === save && save.getAttribute('aria-busy') === null, `failed, kept: ${at(p)}`);
  });

  await test('"load older" reads one day at a time and, once nothing older is left, lands on the first of what it loaded', async () => {
    const day = (d, next) => ({ day: d, entries: [{ action: 'facet_update', actor: 'owner', source: 'app', params: {} }], next_cursor: next });
    const logs = `/app/settings/api/facet/${SLUG}/logs`;
    const base = journal();
    const answers = (url, opts) => (new URL(url, ORIGIN).pathname === logs ? (url.includes('cursor=') ? day('20261115', null) : day('20261116', 'c1')) : base(url, opts));
    const p = await boot(env, FP, { answers });
    p.press(p.byId('facetDetailTabActivity'));
    await settle();
    const more = p.byId('logMoreBtn');
    const held = holdGranola(p, 'GET', `${logs}?cursor=c1`);
    more.focus();
    p.press(more);
    await settle();
    assert.ok(p.doc.activeElement === more && more.getAttribute('aria-busy') === 'true', `busy: ${at(p)}`);
    p.press(more);
    await settle();
    assert.ok(p.reads(`${logs}?cursor=`).length === 1, 'one read');
    held.release(day('20261115', null));
    await settle();
    const summaries = p.qa('#logEntries summary');
    assert.ok(p.doc.activeElement === summaries[summaries.length - 1], `the first of the older day: ${at(p)}`);
  });

  await test("the facet delete's confirm puts focus on its opener at once, busy while the delete is out, with no second dialog; refused, the opener keeps it", async () => {
    const p = await boot(env, FP);
    const held = holdGranola(p, 'DELETE', `/app/settings/api/facet/${SLUG}`);
    const opener = p.byId('facetDeleteBtn');
    opener.hidden = false;
    opener.focus();
    p.press(opener);
    await settle();
    const reconciles = p.window.ConveyModalLayer.reconciles;
    p.press(p.byId('facetDeleteModalConfirm'));
    assert.ok(p.window.ConveyModalLayer.reconciles > reconciles, 'the layer is reconciled at once');
    assert.ok(p.doc.activeElement === opener && busyNotDisabled(opener), `the opener, busy: ${at(p)}`);
    p.press(opener);
    await settle();
    assert.deepStrictEqual(p.shownModals(), [], 'no second dialog');
    held.release({ success: false, reason: 'busy' }, 409);
    await settle();
    assert.ok(p.doc.activeElement === opener && opener.getAttribute('aria-busy') === null, `refused, kept: ${at(p)}`);
    assert.ok(p.writes().filter((c) => c.method === 'DELETE').length === 1, 'one delete');
  });

  // ---- the narrow section menu: a phone's menu can blur the select as it closes, after the change

  const pickSection = (p, value) => { const s = p.byId('navSelect'); s.focus(); s.value = value; p.doc.dispatch(s, { type: 'change' }); return s; };
  const menuBlur = (p, s) => { s.blur(); p.doc.dispatch(s, { type: 'focusout', relatedTarget: null }); };
  const ctxListeners = (p) => p.view.ctx.held().listeners;
  const NAV_WINDOW = 1730; // the view's wait
  const PHONE_BLUR = 865; // the slowest delay seen on a phone from the change to its blur

  await test("a pick from the narrow section menu, then the menu's own blur, puts focus back on the select, for every section that keeps it", async () => {
    for (const value of ['transcription', 'profile', 'about', 'vision', 'storage', 'trash', 'guide']) {
      const p = await boot(env, '/app/settings/#profile');
      const before = p.view.ctx.held();
      const select = pickSection(p, value);
      await settle();
      assert.ok(activeSection(p) === `section-${value}`, `${value} is shown`);
      p.clock.advance(PHONE_BLUR);
      menuBlur(p, select);
      assert.ok(p.doc.activeElement === p.doc.body, `${value}: the blur leaves the page`);
      p.clock.advance(0);
      assert.ok(p.doc.activeElement === select, `${value}: back on the select: ${at(p)}`);
      const after = p.view.ctx.held();
      assert.ok(after.listeners === before.listeners && after.timeouts === before.timeouts, `${value}: the landing ends the wait`);
    }
  });

  await test('a pick with no late blur leaves focus where it is, and the wait ends with its window', async () => {
    const p = await boot(env, '/app/settings/#profile');
    const base = ctxListeners(p);
    const timers = p.clock.live();
    const select = pickSection(p, 'transcription');
    await settle();
    p.clock.advance(NAV_WINDOW - 1);
    assert.ok(p.doc.activeElement === select, `kept: ${at(p)}`);
    assert.ok(ctxListeners(p) > base, 'the wait is armed inside its window');
    p.clock.advance(1);
    assert.ok(ctxListeners(p) === base, 'the wait takes its listeners back');
    assert.ok(p.clock.live() <= timers, 'and its timer');
    menuBlur(p, select);
    p.clock.advance(0);
    assert.ok(p.doc.activeElement === p.doc.body, `a blur after the window is left alone: ${at(p)}`);
  });

  await test("a blur in the window's last moment still lands", async () => {
    const p = await boot(env, '/app/settings/#profile');
    const select = pickSection(p, 'transcription');
    await settle();
    p.clock.advance(NAV_WINDOW - 1);
    menuBlur(p, select);
    p.clock.advance(0);
    assert.ok(p.doc.activeElement === select, `back on the select: ${at(p)}`);
  });

  await test('a second pick ends the first wait before it arms its own', async () => {
    const p = await boot(env, '/app/settings/#profile');
    const base = ctxListeners(p);
    pickSection(p, 'transcription');
    const one = ctxListeners(p) - base;
    pickSection(p, 'about');
    assert.ok(ctxListeners(p) - base === one, 'one wait');
    p.clock.advance(NAV_WINDOW);
    assert.ok(ctxListeners(p) === base, 'none left');
  });

  await test('a tap, a press or a key after a pick is the owner moving: the blur that follows is left alone', async () => {
    for (const type of ['pointerdown', 'touchstart', 'mousedown']) {
      const p = await boot(env, '/app/settings/#profile');
      const select = pickSection(p, 'transcription');
      await settle();
      p.doc.dispatch(p.q('#section-transcription'), { type });
      menuBlur(p, select);
      p.clock.advance(1000);
      assert.ok(p.doc.activeElement === p.doc.body, `${type} on the page: left on it: ${at(p)}`);
    }
    {
      const p = await boot(env, '/app/settings/#profile');
      const select = pickSection(p, 'transcription');
      await settle();
      const next = p.qa('#section-transcription button, #section-transcription select, #section-transcription input').find((el) => el.checkVisibility() && !el.disabled);
      assert.ok(next, 'a control in the section');
      p.doc.dispatch(next, { type: 'pointerdown' });
      next.focus();
      p.doc.dispatch(select, { type: 'focusout', relatedTarget: next });
      p.clock.advance(1000);
      assert.ok(p.doc.activeElement === next, `a tap on another control keeps it: ${at(p)}`);
    }
    {
      const p = await boot(env, '/app/settings/#profile');
      const select = pickSection(p, 'transcription');
      await settle();
      p.key(select, 'Tab');
      const next = p.qa('#section-transcription button, #section-transcription select, #section-transcription input').find((el) => el.checkVisibility() && !el.disabled);
      next.focus();
      p.doc.dispatch(select, { type: 'focusout', relatedTarget: next });
      p.clock.advance(1000);
      assert.ok(p.doc.activeElement === next, `a Tab keeps the next control: ${at(p)}`);
    }
  });

  await test("after the landing a second blur is left alone: no tug of war with the phone", async () => {
    const p = await boot(env, '/app/settings/#profile');
    const select = pickSection(p, 'transcription');
    await settle();
    menuBlur(p, select);
    p.clock.advance(0);
    assert.ok(p.doc.activeElement === select, `landed: ${at(p)}`);
    menuBlur(p, select);
    p.clock.advance(1000);
    assert.ok(p.doc.activeElement === p.doc.body, `left: ${at(p)}`);
  });

  await test('a Tab off the end of the page after a pick is left there', async () => {
    const p = await boot(env, '/app/settings/#profile');
    const select = pickSection(p, 'transcription');
    await settle();
    p.key(select, 'Tab');
    menuBlur(p, select);
    p.clock.advance(1000);
    assert.ok(p.doc.activeElement === p.doc.body, `left: ${at(p)}`);
  });

  await test('a tap between the blur and its landing is the owner moving too', async () => {
    const p = await boot(env, '/app/settings/#profile');
    const select = pickSection(p, 'transcription');
    await settle();
    menuBlur(p, select);
    p.doc.dispatch(p.q('#section-transcription'), { type: 'touchstart' });
    p.clock.advance(1000);
    assert.ok(p.doc.activeElement === p.doc.body, `left on the page: ${at(p)}`);
  });

  await test('a blur that moved focus somewhere shown, with no input first, is left there', async () => {
    const p = await boot(env, '/app/settings/#profile');
    const select = pickSection(p, 'transcription');
    await settle();
    const rail = p.byId('rail-home');
    rail.focus();
    p.doc.dispatch(select, { type: 'focusout', relatedTarget: rail });
    p.clock.advance(0);
    assert.ok(p.doc.activeElement === rail, `kept: ${at(p)}`);
  });

  await test('settings going between the blur and its landing lands nothing and leaves nothing', async () => {
    const p = await boot(env, '/app/settings/#profile');
    const view = p.view;
    const select = pickSection(p, 'transcription');
    await settle();
    menuBlur(p, select);
    p.leave();
    p.clock.advance(1000);
    const held = view.ctx.held();
    assert.deepStrictEqual([held.listeners, held.timeouts], [0, 0]);
    assert.ok(p.doc.activeElement !== select, 'the gone select takes nothing');
  });

  await test('a change with focus elsewhere, a pick of support and a pick of facets arm no wait', async () => {
    {
      const p = await boot(env, '/app/settings/#profile');
      const base = ctxListeners(p);
      const select = p.byId('navSelect');
      p.byId('rail-home').focus();
      select.value = 'transcription';
      p.doc.dispatch(select, { type: 'change' });
      assert.ok(ctxListeners(p) === base, 'focus elsewhere: no wait');
    }
    {
      const p = await boot(env, '/app/settings/#profile');
      const base = ctxListeners(p);
      pickSection(p, 'support');
      assert.ok(ctxListeners(p) === base, 'support: no wait');
    }
    {
      // Narrow layout keeps the mobile select visible on #section-facets (only
      // facet-detail-open hides it), so picking facets keeps focus on #navSelect.
      const p = await boot(env, '/app/settings/#profile');
      const select = pickSection(p, 'facets');
      await settle();
      assert.ok(p.doc.activeElement === select, `facets keeps select focused: ${at(p)}`);
      const wrap = p.byId('settings-index-view');
      assert.ok(!wrap.classList.contains('facets-section-open'), 'dead facets-section-open class is not toggled');
    }
  });

  await test('settings going before the blur lands nothing and leaves nothing', async () => {
    const p = await boot(env, '/app/settings/#profile');
    const view = p.view;
    const select = pickSection(p, 'transcription');
    await settle();
    p.leave();
    menuBlur(p, select);
    p.clock.advance(1000);
    const held = view.ctx.held();
    assert.deepStrictEqual([held.listeners, held.timeouts], [0, 0]);
    assert.ok(p.doc.activeElement !== select, 'the gone select takes nothing');
  });

  // ---- every other select that stays shown after a pick: a phone's late blur, then focus back on it

  // As a phone does as its menu closes: blur, then focusout, with nothing pressed first.
  const lateBlur = (p, s) => { s.blur(); p.doc.dispatch(s, { type: 'blur', bubbles: false }); p.doc.dispatch(s, { type: 'focusout', relatedTarget: null }); };
  // A move off the select: a Tab, then its blur to the next control.
  const moveOff = (p, s) => {
    p.key(s, 'Tab');
    const next = p.byId('rail-home');
    next.focus();
    p.doc.dispatch(s, { type: 'blur', bubbles: false, relatedTarget: next });
    p.doc.dispatch(s, { type: 'focusout', relatedTarget: next });
  };
  const pickFrom = (p, s, value) => { s.focus(); s.value = value; p.doc.dispatch(s, { type: 'change' }); return s; };
  const holdWrites = (p) => { p.holds.push((call) => call.method !== 'GET'); };
  // The shell's save helper with its revert, as api.js has it: a refused save
  // puts back the value it read before the write.
  const reverting = (p) => {
    p.window.saveControl = async ({ el, fetchArgs, onSuccess, onError, revertOnError = true, readValue }) => {
      const previous = typeof readValue === 'function' ? readValue(el) : el.value;
      try {
        const result = await fetchArgs();
        if (typeof onSuccess === 'function') onSuccess(result);
        return result;
      } catch (error) {
        if (revertOnError !== false) el.value = previous ?? '';
        if (typeof onError === 'function') onError(error);
        throw error;
      }
    };
  };
  await test("daily maintenance uses the saved time after reopening and restores it after a refused edit", async () => {
    const config = '/app/settings/api/storage/config';
    const write = '/app/settings/api/storage/maintenance-time';
    const base = journal();
    let time = '02:00';
    const answers = (url, opts) => {
      const { pathname } = new URL(url, ORIGIN);
      if (pathname === config) return { ...base(url, opts), maintenance_time: time };
      if (pathname === write && opts.method === 'PUT') {
        time = JSON.parse(opts.body).maintenance_time;
        return { maintenance_time: time };
      }
      return base(url, opts);
    };
    const page = () => boot(env, '/app/settings/#storage', { answers });
    const edit = (p, value) => {
      const field = p.byId('maintenanceTime');
      field.value = value;
      p.doc.dispatch(field, { type: 'change' });
      return field;
    };
    let p = await page();
    assert.strictEqual(p.byId('maintenanceTime').value, '02:00');
    // Chromium fires change for each valid intermediate value as minutes are typed.
    edit(p, '04:03');
    await settle();
    assert.ok(!p.byId('maintenanceTime').readOnly);
    edit(p, '04:35');
    assert.strictEqual(p.writes().length, 0);
    p.press(p.byId('applyMaintenanceTime'));
    await settle();
    assert.strictEqual(time, '04:35');
    assert.strictEqual(p.writes().length, 1);
    p.leave();
    p = await page();
    reverting(p);
    assert.strictEqual(p.byId('maintenanceTime').value, '04:35');
    const held = holdGranola(p, 'PUT', write);
    const field = edit(p, '19:10');
    p.doc.dispatch(field, { type: 'keydown', key: 'Enter' });
    await settle();
    assert.ok(field.readOnly);
    held.release({ error: 'refused' }, 400);
    await settle();
    assert.strictEqual(field.value, '04:35');
    assert.ok(!field.readOnly);
    edit(p, '');
    p.press(p.byId('applyMaintenanceTime'));
    await settle();
    assert.strictEqual(field.value, '04:35');
    assert.strictEqual(p.writes().length, 1);
    p.leave();
    time = null;
    p = await page();
    assert.strictEqual(p.byId('maintenanceTime').value, '');
    assert.ok(p.byId('maintenanceTime').disabled);
    assert.ok(p.byId('applyMaintenanceTime').disabled);
    assert.ok(!p.byId('storageSettingsForm').hidden);
  });

  const configOf = (identity, transcribe) => ({ identity: { name: 'owner', timezone: 'UTC', ...identity }, transcribe, env: {}, runtime_env: {}, key_validation: {}, trash: { erase_after_days: 7 } });
  const BACKENDS = [{ name: 'parakeet', label: 'parakeet' }, { name: 'whisper', label: 'whisper' }];
  const CONFIG_URL = '/app/settings/api/config';
  // Each select, the state that draws it, a pick, and the one write it makes.
  const PICKS = {
    'pronouns': {
      address: '/app/settings/#profile', id: 'field-pronouns', value: 'they/them/their/themselves',
      write: ['PUT', CONFIG_URL, { section: 'identity', data: { pronouns: { subject: 'they', object: 'them', possessive: 'their', reflexive: 'themselves' } } }],
    },
    'speech processing': {
      address: '/app/settings/#transcription', id: 'field-transcribe-processing', value: 'confidential',
      extra: {
        '/app/settings/api/transcribe': { backends: [], parakeet_embedded: true },
        [`${CONFIG_URL}#PUT`]: { success: true, config: configOf({}, { backend: 'confidential', confidential_audio: true }) },
      },
      write: ['PUT', CONFIG_URL, { section: 'transcribe', data: { backend: 'confidential', confidential_audio: true } }],
    },
    'backend': {
      address: '/app/settings/#transcription', id: 'field-transcribe-backend', value: 'whisper',
      extra: { '/app/settings/api/transcribe': { backends: BACKENDS } },
      write: ['PUT', CONFIG_URL, { section: 'transcribe', data: { backend: 'whisper' } }],
    },
    'parakeet model': {
      address: '/app/settings/#transcription', id: 'field-parakeet-model-version', value: 'v3',
      extra: { '/app/settings/api/transcribe': { backends: BACKENDS } },
      write: ['PUT', CONFIG_URL, { section: 'transcribe', data: { parakeet: { model_version: 'v3' } } }],
    },
    'parakeet device': {
      address: '/app/settings/#transcription', id: 'field-parakeet-device', value: 'cpu',
      extra: { '/app/settings/api/transcribe': { backends: BACKENDS } },
      write: ['PUT', CONFIG_URL, { section: 'transcribe', data: { parakeet: { device: 'cpu' } } }],
    },
    'parakeet.cpp device': {
      address: '/app/settings/#transcription', id: 'field-parakeet-cpp-device', value: 'cpu',
      extra: { '/app/settings/api/transcribe': { backends: [...BACKENDS, { name: 'parakeet-cpp', label: 'parakeet.cpp' }] }, [CONFIG_URL]: configOf({}, { backend: 'parakeet-cpp' }) },
      write: ['PUT', CONFIG_URL, { section: 'transcribe', data: { 'parakeet-cpp': { device: 'cpu' } } }],
    },
    "an activity's priority": {
      activity: 'a2', value: 'high',
      write: ['PUT', `/app/settings/api/facet/${SLUG}/activities/a2`, { priority: 'high' }],
    },
    "the cleanup dialog's stream filter": { address: '/app/settings/#storage', id: 'cleanupStreamFilter', value: '', dialog: 'cleanupNowBtn' },
  };
  const WRITERS = Object.keys(PICKS).filter((name) => name !== 'pronouns' && PICKS[name].write);
  async function pickPage(name) {
    const spec = PICKS[name];
    let p;
    if (spec.activity) {
      p = await activitiesPage();
    } else {
      p = await boot(env, spec.address, spec.extra ? { answers: journal(spec.extra) } : undefined);
      if (spec.dialog) {
        p.press(p.byId(spec.dialog));
        await settle();
        p.clock.advance(16);
      }
    }
    const select = () => (spec.activity ? priorityOf(p, spec.activity) : p.byId(spec.id));
    assert.ok(select() && p.window.SolFocus.isShown(select()) && !select().disabled, `${name} is drawn and on`);
    return { p, spec, select };
  }
  const writesOf = (p, [method, url, body]) => p.writes().filter((call) => call.method === method && call.url === url && call.body === JSON.stringify(body));

  for (const name of Object.keys(PICKS)) {
    await test(`a pick from ${name}, then a phone's late blur, puts focus back on the select`, async () => {
      const { p, spec, select } = await pickPage(name);
      holdWrites(p);
      const picked = pickFrom(p, select(), spec.value);
      await settle();
      p.clock.advance(PHONE_BLUR);
      lateBlur(p, picked);
      assert.ok(p.doc.activeElement === p.doc.body, 'the blur leaves the page');
      p.clock.advance(0);
      assert.ok(p.doc.activeElement === picked, `back on the select: ${at(p)}`);
    });
  }

  await test("a pick from each of those selects with no late blur leaves focus on it, and what the wait added is gone after its window", async () => {
    for (const name of Object.keys(PICKS)) {
      const { p, spec, select } = await pickPage(name);
      holdWrites(p);
      const before = p.view.ctx.held();
      const picked = pickFrom(p, select(), spec.value);
      await settle();
      p.clock.advance(2000);
      await settle();
      assert.ok(p.doc.activeElement === picked, `${name}: kept: ${at(p)}`);
      const after = p.view.ctx.held();
      // A save still out has two timers of its own.
      assert.ok(after.listeners === before.listeners && after.timeouts <= before.timeouts + 2, `${name}: nothing left: ${after.listeners}/${before.listeners} ${after.timeouts}/${before.timeouts}`);
    }
  });

  // Pronouns save on change and on blur: a phone's late blur, the landing and
  // a later move off it send nothing past the one save.
  const THEY = PICKS.pronouns.write[2].data.pronouns;
  const HE = { subject: 'he', object: 'him', possessive: 'his', reflexive: 'himself' };
  async function pronounsPage() {
    const p = await boot(env, '/app/settings/#profile', { answers: journal({ [CONFIG_URL]: configOf({ pronouns: HE }, {}) }) });
    reverting(p);
    const held = holdGranola(p, 'PUT', CONFIG_URL);
    const select = pickFrom(p, p.byId('field-pronouns'), PICKS.pronouns.value);
    p.clock.advance(500);
    await settle();
    assert.ok(configPuts(p).length === 1, `sent after its half second: ${configPuts(p).length}`);
    return { p, held, select };
  }
  const pronounsEnd = async (p, select) => {
    p.clock.advance(PHONE_BLUR - 500);
    lateBlur(p, select);
    p.clock.advance(0);
    await settle();
    moveOff(p, select);
    p.clock.advance(1000);
    await settle();
  };
  const onePronounsSave = (p) => {
    assert.ok(writesOf(p, PICKS.pronouns.write).length === 1, `one save of the pick: ${writesOf(p, PICKS.pronouns.write).length}`);
    assert.ok(p.writes().length === 1, `nothing else: ${p.writes().length}`);
  };

  await test('pronouns: a save still out at the late blur is sent once, through the landing and a later move', async () => {
    const { p, held, select } = await pronounsPage();
    await pronounsEnd(p, select);
    held.release({ success: true, config: configOf({ pronouns: THEY }, {}) });
    await settle();
    p.clock.advance(1000);
    await settle();
    onePronounsSave(p);
  });

  await test('pronouns: a save answered before the late blur is sent once, through the landing and a later move', async () => {
    const { p, held, select } = await pronounsPage();
    held.release({ success: true, config: configOf({ pronouns: THEY }, {}) });
    await settle();
    await pronounsEnd(p, select);
    onePronounsSave(p);
    assert.ok(select.value === PICKS.pronouns.value, 'the pick stays');
  });

  await test('pronouns: a save refused before the late blur puts back the saved choice, and neither blur sends it again', async () => {
    const { p, held, select } = await pronounsPage();
    held.release({ error: 'refused' }, 500);
    await settle();
    assert.ok(select.value === 'he/him/his/himself', `the saved choice: ${select.value}`);
    await pronounsEnd(p, select);
    onePronounsSave(p);
  });

  await test("each change-only writer sends one write per pick, and nothing from a phone's late blur, the landing or a later move", async () => {
    for (const name of WRITERS) {
      const { p, spec, select } = await pickPage(name);
      const picked = pickFrom(p, select(), spec.value);
      await settle();
      p.clock.advance(PHONE_BLUR);
      lateBlur(p, picked);
      p.clock.advance(0);
      await settle();
      moveOff(p, picked);
      p.clock.advance(2000);
      await settle();
      assert.ok(writesOf(p, spec.write).length === 1, `${name}: one write of the pick: ${writesOf(p, spec.write).length}`);
      assert.ok(p.writes().length === 1, `${name}: nothing else: ${p.writes().length}`);
    }
  });

  // A write each writer's code takes as refused.
  const REFUSALS = {
    'pronouns': [{ error: 'refused' }, 500],
    'speech processing': [{ success: false }, 503],
    'backend': [{ success: false, error: 'refused' }, 400],
    'parakeet model': [{ success: false, error: 'refused' }, 400],
    'parakeet device': [{ success: false, error: 'refused' }, 400],
    'parakeet.cpp device': [{ success: false, error: 'refused' }, 400],
    "an activity's priority": [{ error: 'refused' }, 404],
  };
  // The picked select, or for a priority, the same activity's drawn again.
  const sameControl = (p, spec, picked) => (spec.activity ? priorityOf(p, spec.activity) : picked);

  await test("a refused write, answered before or after a phone's late blur, leaves focus on the select, or on the same activity's priority drawn again", async () => {
    for (const name of Object.keys(REFUSALS)) {
      for (const answered of ['before', 'after']) {
        const { p, spec, select } = await pickPage(name);
        if (name === 'pronouns') reverting(p);
        const held = holdGranola(p, spec.write[0], spec.write[1]);
        const picked = pickFrom(p, select(), spec.value);
        await settle();
        if (name === 'pronouns') p.clock.advance(500);
        await settle();
        if (answered === 'before') { held.release(...REFUSALS[name]); await settle(); }
        p.clock.advance(PHONE_BLUR - p.clock.now());
        lateBlur(p, picked);
        p.clock.advance(0);
        if (answered === 'after') { held.release(...REFUSALS[name]); await settle(); }
        p.clock.advance(2000);
        await settle();
        const same = sameControl(p, spec, picked);
        assert.ok(same && p.doc.activeElement === same, `${name}, refused ${answered} the blur: ${at(p)}`);
        if (spec.activity) assert.ok(same !== picked, `${name}: drawn again`);
        assert.ok(p.writes().length === 1, `${name}: one write: ${p.writes().length}`);
      }
    }
  });

  // A refused priority isn't drawn again under a phone's closing menu: its
  // choice goes back on the same select, and the list is drawn again once
  // the pick has settled.
  const listReads = (p) => p.calls.filter((c) => c.method === 'GET' && c.url === `/app/settings/api/facet/${SLUG}/activities`).length;
  const refusedPriority = async (refusal) => {
    const { p, spec, select } = await pickPage("an activity's priority");
    const held = holdGranola(p, spec.write[0], spec.write[1]);
    const reads = listReads(p);
    const picked = pickFrom(p, select(), spec.value);
    await settle();
    held.release(...refusal);
    await settle();
    return { p, spec, picked, reads };
  };
  const REFUSED_SHAPES = {
    'a 404': REFUSALS["an activity's priority"],
    'a 400 with its reason': [{ error: 'refused', reason_code: 'invalid_config_value' }, 400],
  };

  for (const [shape, refusal] of Object.entries(REFUSED_SHAPES)) {
    await test(`a priority refused (${shape}) before a phone's late blur: the saved choice back at once, the blur lands on that select, then one read draws the list again and focus is on the new copy`, async () => {
      const { p, spec, picked, reads } = await refusedPriority(refusal);
      assert.ok(priorityOf(p, spec.activity) === picked && picked.value === 'normal', `the same select, its saved choice: ${picked.value}`);
      assert.ok(p.doc.activeElement === picked && listReads(p) === reads, `not drawn again yet: ${at(p)} ${listReads(p) - reads}`);
      p.clock.advance(PHONE_BLUR - p.clock.now());
      lateBlur(p, picked);
      p.clock.advance(0);
      assert.ok(p.doc.activeElement === picked, `landed back on it first: ${at(p)}`);
      await settle();
      const again = priorityOf(p, spec.activity);
      assert.ok(listReads(p) === reads + 1, `one read: ${listReads(p) - reads}`);
      assert.ok(again && again !== picked && p.doc.activeElement === again, `the new copy, focused: ${at(p)}`);
      p.clock.advance(3000);
      await settle();
      assert.ok(p.writes().length === 1 && listReads(p) === reads + 1, `one write, one read: ${p.writes().length} ${listReads(p) - reads}`);
    });
  }

  await test("a priority refused when the save can't reach the journal (the fetch fails): the choice back at once, and drawn again once settled", async () => {
    const { p, spec } = await pickPage("an activity's priority");
    const reads = listReads(p);
    p.holds.push((call) => {
      if (call.method !== 'PUT') return false;
      Promise.resolve().then(() => call.fail(new TypeError('Load failed')));
      return true;
    });
    const picked = pickFrom(p, priorityOf(p, spec.activity), spec.value);
    await settle();
    // One read, to see whether the journal has it after all.
    assert.ok(picked.value === 'normal' && p.doc.activeElement === picked && listReads(p) === reads + 1, `back at once, not drawn: ${picked.value}`);
    p.clock.advance(2000);
    await settle();
    assert.ok(listReads(p) === reads + 2 && p.doc.activeElement === priorityOf(p, spec.activity) && priorityOf(p, spec.activity) !== picked, `drawn again at the window: ${at(p)}`);
  });

  await test("a priority refused with no late blur (a desktop, Android): drawn again at the window, not before, landing on the new copy", async () => {
    const { p, spec, picked, reads } = await refusedPriority(REFUSALS["an activity's priority"]);
    p.clock.advance(1729 - p.clock.now());
    await settle();
    assert.ok(listReads(p) === reads && p.doc.activeElement === picked, `not before the window: ${listReads(p) - reads}`);
    p.clock.advance(1);
    p.clock.advance(0);
    await settle();
    const again = priorityOf(p, spec.activity);
    assert.ok(listReads(p) === reads + 1 && again !== picked && p.doc.activeElement === again, `at the window, on the new copy: ${at(p)}`);
  });

  await test("a priority refused, then a tap off it before the window: drawn again at once, and focus stays where the tap put it", async () => {
    const { p, spec, picked, reads } = await refusedPriority(REFUSALS["an activity's priority"]);
    p.clock.advance(300);
    const heading = p.qa('#facetDetailActivities h3')[0];
    p.doc.dispatch(heading, { type: 'pointerdown' });
    lateBlur(p, picked);
    p.clock.advance(0);
    await settle();
    assert.ok(listReads(p) === reads + 1 && priorityOf(p, spec.activity) !== picked, `drawn again at the tap: ${listReads(p) - reads}`);
    assert.ok(p.doc.activeElement === p.doc.body, `left where the tap put it: ${at(p)}`);
  });

  await test("a priority refused, then picked again before it settles: the first redraw gives way, and a saved second pick draws nothing", async () => {
    const { p, spec, picked, reads } = await refusedPriority(REFUSALS["an activity's priority"]);
    const held = holdGranola(p, spec.write[0], spec.write[1]);
    pickFrom(p, picked, 'low');
    await settle();
    held.release({ success: true }, 200);
    await settle();
    p.clock.advance(3000);
    await settle();
    assert.ok(listReads(p) === reads && priorityOf(p, spec.activity) === picked, `not drawn: ${listReads(p) - reads}`);
    assert.ok(picked.value === 'low' && picked.dataset.saved === 'low', `the second choice, saved: ${picked.value} ${picked.dataset.saved}`);
    assert.ok(p.writes().length === 2, `two writes: ${p.writes().length}`);
  });

  await test("a priority refused, then a key that picks again before it settles: the key ends the wait, and its own pick, a moment later, still drops the first redraw", async () => {
    const { p, spec, picked, reads } = await refusedPriority(REFUSALS["an activity's priority"]);
    const held = holdGranola(p, spec.write[0], spec.write[1]);
    p.clock.advance(300);
    // A browser's ArrowDown: the keydown first, then the change it makes.
    p.doc.dispatch(picked, { type: 'keydown', key: 'ArrowDown' });
    pickFrom(p, picked, 'low');
    p.clock.advance(0);
    await settle();
    held.release({ success: true }, 200);
    await settle();
    p.clock.advance(3000);
    await settle();
    assert.ok(listReads(p) === reads, `not drawn: ${listReads(p) - reads}`);
    assert.ok(picked.value === 'low' && priorityOf(p, spec.activity) === picked, `the second pick kept: ${picked.value}`);
  });

  await test("a priority refused, then the list drawn again by another write before it settles: nothing more is drawn when it settles", async () => {
    const { p, spec, picked, reads } = await refusedPriority(REFUSALS["an activity's priority"]);
    p.clock.advance(300);
    p.doc.dispatch(removeOf(p, 'a3'), { type: 'click' });
    await settle();
    const afterRemove = listReads(p);
    assert.ok(afterRemove > reads && priorityOf(p, spec.activity) !== picked, `the remove drew the list: ${afterRemove - reads}`);
    p.clock.advance(3000);
    await settle();
    assert.ok(listReads(p) === afterRemove, `nothing more at the window: ${listReads(p) - afterRemove}`);
  });

  await test("a saved priority, then a refused one: the choice put back is the one saved, not the one first drawn", async () => {
    const { p, spec } = await pickPage("an activity's priority");
    let held = holdGranola(p, spec.write[0], spec.write[1]);
    const select = pickFrom(p, priorityOf(p, spec.activity), 'high');
    await settle();
    held.release({ success: true }, 200);
    await settle();
    p.clock.advance(2000);
    await settle();
    held = holdGranola(p, spec.write[0], spec.write[1]);
    pickFrom(p, select, 'low');
    await settle();
    held.release({ error: 'refused' }, 404);
    await settle();
    assert.ok(select.value === 'high', `put back to the saved choice: ${select.value}`);
  });

  await test("a priority refused, then settings goes before it settles: nothing is drawn", async () => {
    const { p, picked, reads } = await refusedPriority(REFUSALS["an activity's priority"]);
    p.leave();
    p.clock.advance(3000);
    await settle();
    assert.ok(listReads(p) === reads, `no read after leaving: ${listReads(p) - reads}`);
    assert.ok(picked.value === 'normal', `the choice was put back before it went: ${picked.value}`);
  });

  await test("speech processing not confirmed after a phone's late blur, its choice unreadable after, keeps focus on the select", async () => {
    const extra = PICKS['speech processing'].extra;
    const base = journal(extra);
    const read = { fails: false };
    const p = await boot(env, '/app/settings/#transcription', { answers: (url, opts) => {
      if (url.startsWith(CONFIG_URL) && String(opts?.method || 'GET').toUpperCase() === 'GET' && read.fails) return undefined;
      return base(url, opts);
    } });
    const held = holdGranola(p, 'PUT', CONFIG_URL);
    const select = pickFrom(p, p.byId('field-transcribe-processing'), 'confidential');
    await settle();
    p.clock.advance(PHONE_BLUR);
    lateBlur(p, select);
    p.clock.advance(0);
    assert.ok(p.doc.activeElement === select && busyNotDisabled(select), `back on the select, busy: ${at(p)}`);
    read.fails = true;
    held.release({ success: false }, 503);
    await settle();
    await readsOver(p);
    assert.ok(!select.disabled && p.doc.activeElement === select, `still on the select: ${at(p)}`);
  });

  await test("the backend's pick redraws its fieldsets, and the landing finds the same select", async () => {
    const { p, select } = await pickPage('backend');
    holdWrites(p);
    const picked = select();
    assert.ok(p.window.SolFocus.isShown(p.byId('parakeet-settings')), "parakeet's fieldset before");
    pickFrom(p, picked, 'whisper');
    await settle();
    assert.ok(!p.window.SolFocus.isShown(p.byId('parakeet-settings')), "parakeet's fieldset hidden");
    p.clock.advance(PHONE_BLUR);
    lateBlur(p, picked);
    p.clock.advance(0);
    assert.ok(p.byId('field-transcribe-backend') === picked, 'the same select');
    assert.ok(p.doc.activeElement === picked, `focus on it: ${at(p)}`);
  });

  await test("a pick of facets after an earlier pick keeps the visible mobile select focused through a phone's late blur", async () => {
    const p = await boot(env, '/app/settings/#profile');
    const select = p.byId('navSelect');
    const base = ctxListeners(p);
    pickSection(p, 'transcription');
    await settle();
    assert.ok(ctxListeners(p) > base, 'the earlier pick waits');
    pickSection(p, 'facets');
    await settle();
    assert.ok(p.doc.activeElement === select, `the select stays focused: ${at(p)}`);
    menuBlur(p, select);
    p.clock.advance(0);
    assert.ok(p.doc.activeElement === select, `focus returns to the visible select after late blur: ${at(p)}`);
    p.clock.advance(NAV_WINDOW);
    assert.ok(ctxListeners(p) === base, 'no wait left');
  });

  await test('settings transcription speech language Variant B picker, speech packs update-retry-cancel-update sequence, stale op, shared 0 MB remove, lazy notices, and polling lifecycle', async () => {
    const BINDING = '7f3a1c2d4e5f60718293a4b5c6d7e8f9011223344556677889900aabbccddeef';
    const dup = (v) => JSON.parse(JSON.stringify(v));
    const makeTranscribePayload = (packOverrides = {}, topOverrides = {}) => ({
      backends: [],
      owner_voice: null,
      speech_language: {
        schema_version: 1,
        configured_mode: 'explicit',
        configured_tag: 'zh-Hant',
        journal_language_raw: 'my',
        journal_language_autonym: 'မြန်မာ',
        effective_tag: 'zh-Hant',
        effective_autonym: 'zh-Hant',
        active_lane: 'local',
        target_eligible: true,
        offer_state: 'not_offered',
        route_tier: 'unsupported',
        route_eligibility: { local: 'not_offered', confidential: 'not_offered' },
        readiness: {
          state: 'not_installed_auto',
          usable_now: false,
          update_status: 'none',
          waiting_count: 0,
          transfer: { model_bytes: 0, total_bytes_complete: true },
        },
        options: [
          { tag: 'en-US', autonym: 'English', tier: 'baseline', offer_state: 'baseline' },
          { tag: 'de', autonym: 'Deutsch', tier: 'baseline', offer_state: 'baseline' },
          { tag: 'es-419', autonym: 'español (Latinoamérica)', tier: 'baseline', offer_state: 'baseline' },
          { tag: 'fr', autonym: 'français', tier: 'baseline', offer_state: 'baseline' },
          { tag: 'it', autonym: 'italiano', tier: 'baseline', offer_state: 'baseline' },
          { tag: 'te', autonym: 'తెలుగు', tier: 'ga', offer_state: 'ga', model_bytes: 660678093, total_bytes_complete: false },
        ],
        availability_summary: {
          baseline_count: 25,
          local_enabled_tags: ['te'],
          confidential_enabled_tags: [],
          still_working_on_tags: ['zh-Hans', 'hi', 'th', 'my'],
        },
        ...(topOverrides.speech_language || {}),
      },
      speech_packs: {
        schema_version: 1,
        journal_binding_id: BINDING,
        auto_download: true,
        suppressed_languages: [],
        metered_connection: 'unmetered',
        metered_detection_supported: true,
        total_disk_used_bytes: 660678093,
        packs: [{
          tag: 'te',
          autonym: 'తెలుగు',
          tier: 'ga',
          offer_state: 'ga',
          family_id: 'indic-600m-ext2',
          shared_with_offered_tags: [],
          shared_with_other_journals: true,
          state: 'ready',
          usable_now: true,
          predecessor_usable: true,
          update_status: 'failed',
          suppressed: false,
          waiting_count: 0,
          model_bytes: 660678093,
          bytes_received: null,
          bytes_total: null,
          total_bytes_complete: false,
          resumable_bytes: 0,
          disk_used_bytes: 660678093,
          reclaimable_bytes: 0,
          peak_install_bytes: 1400000000,
          rollback_available: true,
          notices_available: true,
          operation_id: null,
          ...packOverrides,
        }],
        ...(topOverrides.speech_packs || {}),
      },
    });

    let currentTranscribe = makeTranscribePayload();
    const speechPosts = [];
    const noticesGets = [];
    let removeMode = 'deferred';
    const baseAnswers = journal();
    const p = await boot(env, '/app/settings/#transcription', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        const method = String(opts?.method || 'GET').toUpperCase();
        if (u.pathname === '/app/settings/api/transcribe' && method === 'GET') {
          return dup(currentTranscribe);
        }
        if (u.pathname === '/app/settings/api/speech-packs/notices/te' && method === 'GET') {
          noticesGets.push(u.pathname);
          return { tag: 'te', title: 'IndicConformer 600M', text: 'MIT License <script>alert(1)</script>' };
        }
        if (u.pathname.startsWith('/app/settings/api/speech-packs/') && method === 'POST') {
          const body = opts?.body ? JSON.parse(opts.body) : {};
          speechPosts.push({ url: u.pathname, body });
          if (u.pathname.endsWith('/retry')) {
            currentTranscribe = makeTranscribePayload({ state: 'ready', usable_now: true, update_status: 'downloading', bytes_received: 92000000, operation_id: 'op:5' });
            return { status: 'ready', tag: 'te', usable_now: true, update_status: 'downloading', journal_binding_id: BINDING, operation_id: 'op:5' };
          }
          if (u.pathname.endsWith('/cancel')) {
            currentTranscribe = makeTranscribePayload({ state: 'ready', usable_now: true, update_status: 'none', suppressed: false, operation_id: null });
            return { status: 'cancelled', cancelled_update_only: true, idempotent_replay: false, suppressed: false, journal_binding_id: BINDING };
          }
          if (u.pathname.endsWith('/remove')) {
            currentTranscribe = makeTranscribePayload({ state: 'suppressed', usable_now: false, update_status: 'none', suppressed: true, operation_id: null });
            if (removeMode === 'deferred') {
              return { status: 'removed', tag: 'te', reclaimed_bytes: 0, deferred_reclaim: true, suppressed: true, journal_binding_id: BINDING };
            }
            return { status: 'removed', tag: 'te', reclaimed_bytes: 0, deferred_reclaim: false, suppressed: true, journal_binding_id: BINDING };
          }
          if (u.pathname.endsWith('/rollback')) {
            currentTranscribe = makeTranscribePayload({ rollback_available: false, update_status: 'none' });
            return { status: 'rolled_back', tag: 'te', usable_now: true, rollback_available: false, journal_binding_id: BINDING };
          }
        }
        return baseAnswers(url, opts);
      },
    });

    const t = (id, args) => p.window.JournalI18n.render(id, args);

    // 1. Variant B picker: follow resolves Burmese autonym (never "null"), 5 EU + Telugu + preserved zh-Hant
    const langField = p.byId('transcribeLanguageField');
    assert.strictEqual(langField.hidden, false);
    const langSelect = p.byId('field-transcribe-language');
    const optValues = langSelect.options.map((o) => o.value);
    assert.deepStrictEqual(optValues, ['follow', 'en-US', 'de', 'es-419', 'fr', 'it', 'te', 'zh-Hant']);
    assert.strictEqual(langSelect.options[0].textContent, t('journal.window.settings.spoken.language.option.follow', [['language', 'မြန်မာ']]));
    assert.strictEqual(langSelect.options[7].textContent, t('journal.window.settings.spoken.language.option.saved.unavailable', [['language', 'zh-Hant']]));
    assert.strictEqual(langSelect.value, 'zh-Hant');

    // The languages that work only on this computer are named under the list
    assert.strictEqual(p.byId('transcribeLanguagesLocalDetail').hidden, false);

    // 2. EXACT supervisor click sequence: installed + update_failed -> retry -> cancel update (NOT cancel download)
    const retryBtn = p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="retry"]');
    assert.ok(retryBtn, 'retry button shown on installed + update_failed');
    assert.strictEqual(p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="cancel"]'), null, 'no cancel when operation_id is null');
    p.doc.dispatch(retryBtn, { type: 'click' });
    await settle();
    assert.strictEqual(speechPosts[0].url, '/app/settings/api/speech-packs/retry');
    assert.strictEqual(speechPosts[0].body.expected_journal_binding_id, BINDING);

    const cancelUpdateBtn = p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="cancel"]');
    assert.ok(cancelUpdateBtn, 'cancel update shown during active update');
    assert.strictEqual(cancelUpdateBtn.dataset.cancelKind, 'update');
    assert.strictEqual(cancelUpdateBtn.dataset.operationId, 'op:5');
    assert.strictEqual(cancelUpdateBtn.textContent, t('journal.window.settings.speech.packs.action.cancel.update'));

    // Click cancel update -> sends BOTH expected_journal_binding_id & captured expected_operation_id -> keeps pack ready & unsuppressed!
    p.doc.dispatch(cancelUpdateBtn, { type: 'click' });
    await settle();
    assert.strictEqual(speechPosts[1].url, '/app/settings/api/speech-packs/cancel');
    assert.deepStrictEqual(speechPosts[1].body, {
      tag: 'te',
      expected_journal_binding_id: BINDING,
      expected_operation_id: 'op:5',
    });
    const rowAfterCancel = p.q('.speech-pack-row[data-pack-tag="te"]');
    assert.strictEqual(rowAfterCancel.dataset.usableNow, 'true', 'installed pack remains usable after cancel update');
    assert.strictEqual(
      rowAfterCancel.querySelector('[data-role="pack-status"]').textContent,
      t('journal.window.settings.speech.packs.receipt.update.cancelled', [['language', 'తెలుగు']]),
    );

    // 3. Lazy notices: 0 fetches while closed, 1 fetch on open, plain text (zero HTML injection)
    assert.strictEqual(noticesGets.length, 0, 'zero notices fetches while closed');
    const noticesFold = rowAfterCancel.querySelector('details[data-role="pack-notices"]');
    noticesFold.open = true;
    p.doc.dispatch(noticesFold, { type: 'toggle' });
    await settle();
    assert.strictEqual(noticesGets.length, 1, '1 lazy notice fetch on first open');
    assert.strictEqual(noticesFold.querySelector('script'), null, 'HTML-like notice text stays plain text');

    // 4. 3-beat Remove confirm: shared_with_other_journals 0 MB freed, Escape returns focus, confirm handles deferred_reclaim: true
    p.doc.dispatch(rowAfterCancel.querySelector('[data-pack-action="open-remove"]'), { type: 'click' });
    await settle();
    const keepBtn = p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="cancel-remove"]');
    assert.strictEqual(p.doc.activeElement, keepBtn, 'open remove confirm focuses keep button');
    assert.strictEqual(
      p.q('[data-role="remove-confirm-space"]').textContent,
      t('journal.window.settings.speech.packs.remove.confirm.shared.journal', [['language', 'తెలుగు'], ['family_size', '661 MB']]),
    );
    p.doc.dispatch(p.q('[data-role="pack-remove-confirm"]'), { type: 'keydown', key: 'Escape' });
    await settle();
    assert.strictEqual(p.doc.activeElement, p.q('[data-pack-action="open-remove"]'), 'Escape returns focus to remove button');

    p.doc.dispatch(p.q('[data-pack-action="open-remove"]'), { type: 'click' });
    await settle();
    p.doc.dispatch(p.q('[data-pack-action="confirm-remove"]'), { type: 'click' });
    await settle();
    assert.strictEqual(
      p.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-status"]').textContent,
      t('journal.window.settings.speech.packs.receipt.removed.deferred', [['language', 'తెలుగు']]),
    );

    // 5. Active-progress polling runs while downloading and stops immediately when Settings unmounts
    const pollTranscribe = makeTranscribePayload({ state: 'downloading', usable_now: false, update_status: 'none', bytes_received: 50000000, bytes_total: 660678093, operation_id: 'op:8' });
    const pollPage = await boot(env, '/app/settings/#transcription', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname === '/app/settings/api/transcribe' && String(opts?.method || 'GET').toUpperCase() === 'GET') {
          return dup(pollTranscribe);
        }
        return baseAnswers(url, opts);
      },
    });
    const readsBeforeTick = pollPage.reads('/app/settings/api/transcribe').length;
    pollPage.clock.advance(3100);
    await settle();
    assert.ok(pollPage.reads('/app/settings/api/transcribe').length > readsBeforeTick, 'active download polls on 3s interval');
    pollPage.leave();
    const readsAfterLeave = pollPage.reads('/app/settings/api/transcribe').length;
    pollPage.clock.advance(10000);
    await settle();
    assert.strictEqual(pollPage.reads('/app/settings/api/transcribe').length, readsAfterLeave, 'polling stops immediately on Settings unmount');

    // 6. Old-server / dark baseline hides both sections cleanly with zero optional requests
    const darkPage = await boot(env, '/app/settings/#transcription');
    assert.strictEqual(darkPage.byId('transcribeLanguageField').hidden, true);
    assert.strictEqual(darkPage.byId('transcribeSpeechPacks').hidden, true);
    assert.ok(!darkPage.calls.some((c) => String(c.url).includes('/speech-packs/')));
  });

  await test('settings speech packs edge contracts: 409 stale_operation, 409 low_disk, 409 metered_hold, 0-network ready install, verifying/metered update, auto_download truthfulness & 503 revert, single-flight', async () => {
    const BINDING = '7f3a1c2d4e5f60718293a4b5c6d7e8f9011223344556677889900aabbccddeef';
    const dup = (v) => JSON.parse(JSON.stringify(v));
    const makePayload = (packOverrides = {}, packsTop = {}) => ({
      backends: [],
      owner_voice: null,
      speech_language: {
        schema_version: 1,
        configured_mode: 'explicit',
        configured_tag: 'te',
        journal_language_raw: 'en-US',
        effective_tag: 'te',
        effective_autonym: 'తెలుగు',
        active_lane: 'local',
        target_eligible: true,
        offer_state: 'ga',
        route_tier: 'ga',
        route_eligibility: { local: 'ga', confidential: 'not_offered' },
        readiness: {
          state: 'ready',
          usable_now: true,
          update_status: 'none',
          waiting_count: 0,
          transfer: { model_bytes: 660678093, total_bytes_complete: true, incremental_bytes: 0 },
        },
        options: [
          { tag: 'en-US', autonym: 'English', tier: 'baseline', offer_state: 'baseline' },
          { tag: 'te', autonym: 'తెలుగు', tier: 'ga', offer_state: 'ga', model_bytes: 660678093, total_bytes_complete: true },
        ],
      },
      speech_packs: {
        schema_version: 1,
        journal_binding_id: BINDING,
        auto_download: true,
        suppressed_languages: [],
        metered_connection: 'unmetered',
        metered_detection_supported: true,
        total_disk_used_bytes: 660678093,
        packs: [{
          tag: 'te',
          autonym: 'తెలుగు',
          tier: 'ga',
          offer_state: 'ga',
          family_id: 'indic-600m-ext2',
          shared_with_offered_tags: [],
          shared_with_other_journals: false,
          state: 'ready',
          usable_now: true,
          predecessor_usable: true,
          update_status: 'verifying',
          suppressed: false,
          waiting_count: 0,
          model_bytes: 660678093,
          incremental_bytes: 0,
          bytes_received: 660678093,
          bytes_total: 660678093,
          total_bytes_complete: true,
          resumable_bytes: 0,
          disk_used_bytes: 660678093,
          reclaimable_bytes: 660678093,
          peak_install_bytes: 1400000000,
          rollback_available: false,
          notices_available: true,
          operation_id: 'op:5',
          ...packOverrides,
        }],
        ...packsTop,
      },
    });

    let current = makePayload();
    let configStatus = 200;
    let nextInstallResp = { status: 409, body: { reason_code: 'low_disk', error: 'Low disk' } };
    let nextCancelResp = { status: 409, body: { reason_code: 'stale_operation', error: 'Stale' } };
    let keepDownloadingOnAutoOff = true;
    const postLog = [];
    const baseAnswers = journal();

    const p = await boot(env, '/app/settings/#transcription', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        const method = String(opts?.method || 'GET').toUpperCase();
        if (u.pathname === '/app/settings/api/transcribe' && method === 'GET') {
          return dup(current);
        }
        if (u.pathname === '/app/settings/api/config' && method === 'PUT') {
          const body = opts?.body ? JSON.parse(opts.body) : {};
          if (configStatus !== 200) return { reason_code: 'invalid_config_value', error: 'the journal says why' };
          const nextAuto = Boolean(body?.data?.speech_packs?.auto_download);
          if (!nextAuto && !keepDownloadingOnAutoOff) {
            current = makePayload({ state: 'not_installed_manual', usable_now: false, update_status: 'none', resumable_bytes: 148000000, operation_id: null }, { auto_download: false });
          } else {
            current = makePayload(current.speech_packs.packs[0], { auto_download: nextAuto });
          }
          return { success: true, config: { transcribe: { speech_packs: { auto_download: nextAuto } } } };
        }
        if (u.pathname.startsWith('/app/settings/api/speech-packs/') && method === 'POST') {
          const body = opts?.body ? JSON.parse(opts.body) : {};
          postLog.push({ url: u.pathname, body });
          if (u.pathname.endsWith('/cancel')) {
            current = makePayload({ state: 'ready', usable_now: true, update_status: 'metered_hold', operation_id: null });
            return nextCancelResp.body;
          }
          if (u.pathname.endsWith('/install')) {
            if (nextInstallResp.status === 200) {
              current = makePayload({ state: 'ready', usable_now: true, update_status: 'none', operation_id: null });
            }
            return nextInstallResp.body;
          }
          if (u.pathname.endsWith('/retry')) {
            current = makePayload({ state: 'downloading', usable_now: false, update_status: 'none', bytes_received: 50000000, bytes_total: 660678093, operation_id: 'op:7' });
            return { status: 'downloading', tag: 'te', operation_id: 'op:7' };
          }
        }
        return baseAnswers(url, opts);
      },
    });
    p.status = (call) => {
      if (call.url === '/app/settings/api/config' && call.method === 'PUT') return configStatus;
      if (call.url === '/app/settings/api/speech-packs/cancel' && call.method === 'POST') return nextCancelResp.status;
      if (call.url === '/app/settings/api/speech-packs/install' && call.method === 'POST') return nextInstallResp.status;
      return 200;
    };
    const t = (id, args) => p.window.JournalI18n.render(id, args);

    // 1. update_status: 'verifying' renders distinct installed.verifying label (not downloading)
    assert.strictEqual(
      p.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-state-line"]').textContent,
      t('journal.window.settings.speech.packs.state.installed.verifying', [['disk_used', '661 MB']]),
    );

    // 2. Stale cancel sends captured op:5, handles 409 stale_operation after refreshing latest status
    const staleCancelBtn = p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="cancel"]');
    p.doc.dispatch(staleCancelBtn, { type: 'click' });
    await settle();
    assert.strictEqual(postLog[0].body.expected_operation_id, 'op:5');
    assert.strictEqual(
      p.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-status"]').textContent,
      t('journal.window.settings.speech.packs.error.stale.operation'),
    );

    // 3. Refreshed state is ready + update_status: 'metered_hold' -> exposes download anyway (allow_metered: true)
    assert.strictEqual(
      p.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-state-line"]').textContent,
      t('journal.window.settings.speech.packs.state.installed.update.metered', [['disk_used', '661 MB']]),
    );
    const meteredRetryBtn = p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="retry"]');
    assert.ok(meteredRetryBtn && meteredRetryBtn.textContent === t('journal.window.settings.speech.packs.action.download.anyway'));
    p.doc.dispatch(meteredRetryBtn, { type: 'click' });
    await settle();
    assert.strictEqual(postLog[1].url, '/app/settings/api/speech-packs/retry');
    assert.strictEqual(postLog[1].body.allow_metered, true);

    // 4. auto_download=false while an explicit/shared download stays running emits receipt.auto.off (NOT paused.active)
    const toggle = p.byId('speechPacksAutoDownload');
    toggle.checked = false;
    p.doc.dispatch(toggle, { type: 'change' });
    await settle();
    assert.strictEqual(p.byId('speechPacksPolicyReceipt').textContent, t('journal.window.settings.speech.packs.receipt.auto.off'));

    // Re-enable auto_download, then disable when backend actually pauses the automatic download -> emits paused.active
    keepDownloadingOnAutoOff = false;
    const toggle2 = p.byId('speechPacksAutoDownload');
    toggle2.checked = true;
    p.doc.dispatch(toggle2, { type: 'change' });
    await settle();
    const toggle3 = p.byId('speechPacksAutoDownload');
    toggle3.checked = false;
    p.doc.dispatch(toggle3, { type: 'change' });
    await settle();
    assert.strictEqual(
      p.byId('speechPacksPolicyReceipt').textContent,
      t('journal.window.settings.speech.packs.policy.auto.paused.active', [['saved', '148 MB']]),
    );

    // 5. PUT /config refused reverts checkbox & shows error.save.failed
    configStatus = 400;
    const toggle4 = p.byId('speechPacksAutoDownload');
    toggle4.checked = true;
    p.doc.dispatch(toggle4, { type: 'change' });
    await settle();
    assert.strictEqual(p.byId('speechPacksAutoDownload').checked, false, 'checkbox reverts when refused');
    assert.strictEqual(p.byId('speechPacksPolicyReceipt').textContent, 'the journal says why');
    configStatus = 200;

    // 6. Zero-extra not_installed_manual + 409 low_disk + 409 metered_hold -> download anyway + 0-network ready install + single-flight guard
    const installBtn = p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="install"]');
    assert.strictEqual(
      p.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-state-line"]').textContent,
      t('journal.window.settings.speech.packs.state.not.installed.manual.zero.extra'),
    );
    p.doc.dispatch(installBtn, { type: 'click' });
    await settle();
    assert.strictEqual(
      p.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-status"]').textContent,
      t('journal.window.settings.speech.packs.error.low.disk', [['language', 'తెలుగు']]),
    );

    // 409 metered_hold on not_installed_manual immediately exposes download anyway (allow_metered: true)
    nextInstallResp = { status: 409, body: { reason_code: 'metered_hold', error: 'Metered' } };
    p.doc.dispatch(p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="install"]'), { type: 'click' });
    await settle();
    assert.strictEqual(
      p.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-status"]').textContent,
      t('journal.window.settings.speech.packs.error.metered.hold'),
    );
    const meteredOverrideBtn = p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="install"]');
    assert.ok(meteredOverrideBtn && meteredOverrideBtn.textContent === t('journal.window.settings.speech.packs.action.download.anyway'));
    assert.strictEqual(meteredOverrideBtn.dataset.allowMetered, 'true');

    // Hold 0-network ready install to verify single-flight double-click guard and receipt.install.ready
    nextInstallResp = { status: 200, body: { status: 'ready', tag: 'te', journal_binding_id: BINDING } };
    p.holds.push((call) => call.url === '/app/settings/api/speech-packs/install' && call.method === 'POST');
    const installBtn2 = p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="install"]');
    p.doc.dispatch(installBtn2, { type: 'click' });
    p.doc.dispatch(installBtn2, { type: 'click' });
    await settle();
    const heldInstalls = p.held().filter((c) => c.url === '/app/settings/api/speech-packs/install');
    assert.strictEqual(heldInstalls.length, 1, 'single-flight prevents duplicate install POST');
    assert.strictEqual(JSON.parse(heldInstalls[0].body).allow_metered, true, 'download anyway sends allow_metered: true');
    p.holds.length = 0;
    current = makePayload({ state: 'ready', usable_now: true, update_status: 'none', operation_id: null });
    heldInstalls[0].answer(nextInstallResp.body, 200);
    await settle();
    assert.strictEqual(
      p.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-status"]').textContent,
      t('journal.window.settings.speech.packs.receipt.install.ready', [['language', 'తెలుగు']]),
    );
  });

  await test('speech packs fast settlement receipts and terminal failures', async () => {
    const BINDING = 'bind-fast-settle-01';
    const dup = (v) => JSON.parse(JSON.stringify(v));
    const makePayload = (packOverrides = {}, packsTop = {}) => ({
      backends: [],
      owner_voice: null,
      speech_language: {
        schema_version: 1,
        configured_mode: 'explicit',
        configured_tag: 'te',
        journal_language_raw: 'en-US',
        effective_tag: 'te',
        effective_autonym: 'తెలుగు',
        active_lane: 'local',
        target_eligible: true,
        offer_state: 'ga',
        route_tier: 'ga',
        route_eligibility: { local: 'ga', confidential: 'not_offered' },
        readiness: {
          state: 'ready',
          usable_now: true,
          update_status: 'none',
          waiting_count: 0,
          transfer: {
            model_bytes: 660678093,
            runtime_bytes: 0,
            notices_bytes: 2121,
            incremental_bytes: 0,
            bytes_received: null,
            bytes_total: 660680214,
            total_bytes_complete: true,
            resumable_bytes: 0,
          },
        },
        options: [
          { tag: 'en-US', autonym: 'English', tier: 'baseline', offer_state: 'baseline' },
          { tag: 'te', autonym: 'తెలుగు', tier: 'ga', offer_state: 'ga', model_bytes: 660678093, total_bytes_complete: true },
        ],
      },
      speech_packs: {
        schema_version: 1,
        journal_binding_id: BINDING,
        auto_download: true,
        suppressed_languages: [],
        metered_connection: 'unmetered',
        metered_detection_supported: true,
        total_disk_used_bytes: 660678093,
        packs: [{
          tag: 'te',
          autonym: 'తెలుగు',
          tier: 'ga',
          offer_state: 'ga',
          family_id: 'indic-600m-ext2',
          shared_with_offered_tags: [],
          shared_with_other_journals: false,
          state: 'ready',
          usable_now: true,
          predecessor_usable: true,
          update_status: 'failed',
          suppressed: false,
          waiting_count: 0,
          model_bytes: 660678093,
          incremental_bytes: 0,
          bytes_received: 0,
          bytes_total: 660678093,
          total_bytes_complete: true,
          resumable_bytes: 0,
          disk_used_bytes: 660678093,
          reclaimable_bytes: 660678093,
          peak_install_bytes: 1400000000,
          rollback_available: false,
          notices_available: true,
          operation_id: null,
          ...packOverrides,
        }],
        ...packsTop,
      },
    });

    let current = makePayload({ state: 'ready', usable_now: true, update_status: 'failed', operation_id: null });
    let nextActionResp = null;
    const baseAnswers = journal();

    const p = await boot(env, '/app/settings/#transcription', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        const method = String(opts?.method || 'GET').toUpperCase();
        if (u.pathname === '/app/settings/api/transcribe' && method === 'GET') {
          return dup(current);
        }
        if (u.pathname.startsWith('/app/settings/api/speech-packs/') && method === 'POST') {
          return dup(nextActionResp);
        }
        return baseAnswers(url, opts);
      },
    });
    const t = (id, args) => p.window.JournalI18n.render(id, args);

    // 1. ready + update_status: 'failed' on retry keeps predecessor usable, renders formatted $disk_used,
    //    never renders raw {$...} placeholder, and exposes zero Cancel button / fabricated operation_id.
    current = makePayload({ state: 'ready', usable_now: true, update_status: 'failed', operation_id: null });
    nextActionResp = {
      status: 'ready',
      tag: 'te',
      usable_now: true,
      update_status: 'failed',
      journal_binding_id: BINDING,
      operation_id: null,
      speech_packs: current.speech_packs,
    };
    p.doc.dispatch(p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="retry"]'), { type: 'click' });
    await settle();
    const updFailReceipt = p.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-status"]').textContent;
    assert.strictEqual(
      updFailReceipt,
      t('journal.window.settings.speech.packs.state.installed.update.failed', [['disk_used', '661 MB']]),
    );
    assert.ok(!updFailReceipt.includes('{$'), 'receipt must never contain raw Fluent placeholders');
    assert.ok(!p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="cancel"]'), 'no Cancel button when operation_id is null');
    assert.ok(p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="retry"]'), 'Retry stays available');

    // 2. ready + update_status: 'metered_hold' keeps predecessor usable and reports metered hold.
    current = makePayload({ state: 'ready', usable_now: true, update_status: 'metered_hold', operation_id: null });
    nextActionResp = {
      status: 'ready',
      tag: 'te',
      usable_now: true,
      update_status: 'metered_hold',
      journal_binding_id: BINDING,
      operation_id: null,
      speech_packs: current.speech_packs,
    };
    p.doc.dispatch(p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="retry"]'), { type: 'click' });
    await settle();
    assert.strictEqual(
      p.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-status"]').textContent,
      t('journal.window.settings.speech.packs.error.metered.hold'),
    );
    assert.ok(!p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="cancel"]'));

    // 3. ready + update_status: 'none' (immediate success) renders receipt.install.ready.
    current = makePayload({ state: 'ready', usable_now: true, update_status: 'none', operation_id: null });
    nextActionResp = {
      status: 'ready',
      tag: 'te',
      usable_now: true,
      update_status: 'none',
      journal_binding_id: BINDING,
      operation_id: null,
      speech_packs: current.speech_packs,
    };
    p.doc.dispatch(p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="retry"]'), { type: 'click' });
    await settle();
    assert.strictEqual(
      p.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-status"]').textContent,
      t('journal.window.settings.speech.packs.receipt.install.ready', [['language', 'తెలుగు']]),
    );

    // 4. Cold fast terminal failures on HTTP 200 (via install) must NEVER claim "started downloading"
    //    and must never fabricate operation_id.
    const coldCases = [
      {
        state: 'low_disk',
        resumable_bytes: 0,
        expected: t('journal.window.settings.speech.packs.error.low.disk', [['language', 'తెలుగు']]),
      },
      {
        state: 'metered_hold',
        resumable_bytes: 0,
        expected: t('journal.window.settings.speech.packs.error.metered.hold'),
      },
      {
        state: 'offline_retrying',
        resumable_bytes: 42000000,
        expected: t('journal.window.settings.speech.packs.state.offline', [['saved', '42 MB']]),
      },
      {
        state: 'offline_retrying',
        resumable_bytes: 0,
        expected: t('journal.window.settings.speech.packs.state.offline.zero.saved'),
      },
      {
        state: 'failed_integrity',
        resumable_bytes: 0,
        expected: t('journal.window.settings.speech.packs.state.failed'),
      },
      {
        state: 'failed_runtime',
        resumable_bytes: 0,
        expected: t('journal.window.settings.speech.packs.state.failed'),
      },
    ];

    for (const c of coldCases) {
      let coldCurrent = makePayload({
        state: 'not_installed_manual',
        usable_now: false,
        predecessor_usable: false,
        update_status: 'none',
        disk_used_bytes: 0,
        resumable_bytes: c.resumable_bytes,
        operation_id: null,
      }, { auto_download: false, total_disk_used_bytes: 0 });
      const nextPack = makePayload({
        state: c.state,
        usable_now: false,
        predecessor_usable: false,
        update_status: 'none',
        disk_used_bytes: 0,
        resumable_bytes: c.resumable_bytes,
        operation_id: null,
      }, { auto_download: false, total_disk_used_bytes: 0 });
      const coldResp = {
        status: c.state,
        tag: 'te',
        usable_now: false,
        update_status: 'none',
        suppressed: false,
        journal_binding_id: BINDING,
        operation_id: null,
        speech_packs: nextPack.speech_packs,
      };
      const cp = await boot(env, '/app/settings/#transcription', {
        answers: (url, opts) => {
          const u = new URL(url, ORIGIN);
          const method = String(opts?.method || 'GET').toUpperCase();
          if (u.pathname === '/app/settings/api/transcribe' && method === 'GET') {
            return dup(coldCurrent);
          }
          if (u.pathname === '/app/settings/api/speech-packs/install' && method === 'POST') {
            coldCurrent = nextPack;
            return dup(coldResp);
          }
          return baseAnswers(url, opts);
        },
      });
      const btn = cp.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="install"]');
      assert.ok(btn, `expected install button before ${c.state}`);
      cp.doc.dispatch(btn, { type: 'click' });
      await settle();
      const receipt = cp.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-status"]').textContent;
      assert.strictEqual(receipt, c.expected, `cold fast state ${c.state} (saved=${c.resumable_bytes})`);
      assert.ok(!receipt.includes('{$'), `no raw placeholder for ${c.state}`);
      assert.ok(!cp.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="cancel"]'), `no Cancel button for ${c.state}`);
    }
  });

  await test('dual-enrolled Indic (te+hi): Note C plural, backend help, warm 0B reuse, active-sibling remove confirm & receipts, readiness sync, and Hindi script note gating', async () => {
    const BINDING = 'bind-dual-indic-01';
    const dup = (v) => JSON.parse(JSON.stringify(v));

    const makeDualPayload = ({
      effectiveTag = 'te',
      activeLane = 'local',
      readinessState = 'ready',
      readinessTransfer = { model_bytes: 660678093, incremental_bytes: 0, total_bytes_complete: true },
      familyId = 'indic-600m-ext2',
      tePack = {},
      hiPack = {},
      offeredTags = ['te', 'hi'],
      workingTags = ['zh-Hans', 'th', 'my'],
    } = {}) => ({
      backends: [],
      owner_voice: null,
      speech_language: {
        schema_version: 1,
        configured_mode: 'explicit',
        configured_tag: effectiveTag,
        journal_language_raw: 'en-US',
        effective_tag: effectiveTag,
        effective_autonym: effectiveTag === 'hi' ? 'हिन्दी' : 'తెలుగు',
        active_lane: activeLane,
        target_eligible: true,
        offer_state: 'ga',
        route_tier: 'ga',
        route_eligibility: { local: 'ga', confidential: 'not_offered' },
        readiness: {
          state: readinessState,
          usable_now: readinessState === 'ready',
          update_status: 'none',
          waiting_count: 0,
          transfer: readinessTransfer,
          family: familyId ? { id: familyId, shared_with_offered_tags: offeredTags } : null,
        },
        options: [
          { tag: 'en-US', autonym: 'English', tier: 'baseline', offer_state: 'baseline' },
          ...(offeredTags.includes('te') ? [{ tag: 'te', autonym: 'తెలుగు', tier: 'ga', offer_state: 'ga', model_bytes: 660678093, total_bytes_complete: true }] : []),
          ...(offeredTags.includes('hi') ? [{ tag: 'hi', autonym: 'हिन्दी', tier: 'ga', offer_state: 'ga', model_bytes: 660678093, incremental_bytes: 0, total_bytes_complete: true }] : []),
        ],
        availability_summary: {
          baseline_count: 25,
          local_enabled_tags: offeredTags,
          confidential_enabled_tags: [],
          still_working_on_tags: workingTags,
        },
      },
      speech_packs: {
        schema_version: 1,
        journal_binding_id: BINDING,
        auto_download: true,
        suppressed_languages: [],
        metered_connection: 'unmetered',
        metered_detection_supported: true,
        total_disk_used_bytes: 660678093,
        packs: [
          {
            tag: 'te',
            autonym: 'తెలుగు',
            tier: 'ga',
            offer_state: 'ga',
            family_id: 'indic-600m-ext2',
            shared_with_offered_tags: ['hi'],
            shared_with_other_languages: false,
            shared_with_other_journals: true,
            state: 'ready',
            usable_now: true,
            predecessor_usable: false,
            update_status: 'none',
            suppressed: false,
            waiting_count: 0,
            model_bytes: 660678093,
            incremental_bytes: 0,
            total_bytes_complete: true,
            resumable_bytes: 0,
            disk_used_bytes: 660678093,
            reclaimable_bytes: 0,
            peak_install_bytes: 1400000000,
            rollback_available: false,
            notices_available: true,
            operation_id: null,
            ...tePack,
          },
          {
            tag: 'hi',
            autonym: 'हिन्दी',
            tier: 'ga',
            offer_state: 'ga',
            family_id: 'indic-600m-ext2',
            shared_with_offered_tags: ['te'],
            shared_with_other_languages: false,
            shared_with_other_journals: false,
            state: 'not_installed_auto',
            usable_now: false,
            predecessor_usable: false,
            update_status: 'none',
            suppressed: false,
            waiting_count: 0,
            model_bytes: 660678093,
            incremental_bytes: 0,
            total_bytes_complete: true,
            resumable_bytes: 0,
            disk_used_bytes: 0,
            reclaimable_bytes: 0,
            peak_install_bytes: 1400000000,
            rollback_available: false,
            notices_available: true,
            operation_id: null,
            ...hiPack,
          },
        ],
      },
    });

    // 1. Cold single-installed te + unclaimed hi + shared_with_other_journals: true
    //    -> backend help switches to local.multilingual, te remove confirm blames another journal (NOT unclaimed hi!),
    //       and hi warm 0B row offers install हिन्दी (NOT download for offline use).
    let state1 = makeDualPayload({ effectiveTag: 'te', tePack: { shared_with_other_languages: false, shared_with_other_journals: true, reclaimable_bytes: 0 } });
    const baseAnswers = journal();
    let nextPostResp = null;
    const p1 = await boot(env, '/app/settings/#transcription', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        const method = String(opts?.method || 'GET').toUpperCase();
        if (u.pathname === '/app/settings/api/transcribe' && method === 'GET') return dup(state1);
        if (u.pathname.startsWith('/app/settings/api/speech-packs/') && method === 'POST') return dup(nextPostResp);
        return baseAnswers(url, opts);
      },
    });
    const t1 = (id, args) => p1.window.JournalI18n.render(id, args);

    assert.strictEqual(
      p1.byId('transcribeBackendLabel').textContent,
      t1('journal.window.settings.field.label.backend.european.baseline'),
      'an offered language relabels backend field to backend for European languages',
    );
    assert.strictEqual(
      p1.byId('transcribeBackendHelp').textContent,
      t1('journal.window.settings.transcribe.backend.description.local.multilingual'),
      'an offered language updates backend help line to local.multilingual',
    );
    assert.strictEqual(
      p1.q('#transcribeLanguageReadiness [data-role="readiness-route-note"]').textContent,
      t1('journal.window.settings.spoken.readiness.route.local.indic', [['language', 'తెలుగు']]),
      'Telugu local readiness identifies IndicConformer 600M CPU pack (not Parakeet)',
    );
    assert.strictEqual(p1.q('#transcribeLanguageReadiness [data-role="readiness-script-note"]'), null, 'Telugu readiness has no Hindi script note');

    // Warm 0B Hindi row button uses install हिन्दी (not download for offline use)
    const hiInstallBtn = p1.q('.speech-pack-row[data-pack-tag="hi"] [data-pack-action="install"]');
    assert.strictEqual(hiInstallBtn.textContent, t1('journal.window.settings.speech.packs.action.install', [['language', 'हिन्दी']]));

    // Removing te while hi is UNCLAIMED and another journal shares -> confirm says another journal, NOT हिन्दी!
    p1.doc.dispatch(p1.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="open-remove"]'), { type: 'click' });
    await settle();
    assert.strictEqual(
      p1.q('.speech-pack-row[data-pack-tag="te"] [data-role="remove-confirm-space"]').textContent,
      t1('journal.window.settings.speech.packs.remove.confirm.shared.journal', [['language', 'తెలుగు'], ['family_size', '661 MB']]),
    );
    // Confirm removal -> post-removal receipt blames another journal (even though refreshed te pack resets shared_with_other_journals to false)
    const afterTeRemoveOtherJournal = makeDualPayload({
      effectiveTag: 'te',
      tePack: { state: 'suppressed', usable_now: false, suppressed: true, disk_used_bytes: 0, reclaimable_bytes: 0, shared_with_other_journals: false },
    });
    nextPostResp = {
      status: 'removed',
      tag: 'te',
      reclaimed_bytes: 0,
      deferred_reclaim: false,
      suppressed: true,
      journal_binding_id: BINDING,
      speech_packs: afterTeRemoveOtherJournal.speech_packs,
    };
    p1.doc.dispatch(p1.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="confirm-remove"]'), { type: 'click' });
    await settle();
    assert.strictEqual(
      p1.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-status"]').textContent,
      t1('journal.window.settings.speech.packs.receipt.removed.shared.journal', [['language', 'తెలుగు'], ['family_size', '661 MB']]),
    );

    // 2. Dual-installed (te + hi), effectiveTag = hi:
    //    -> readiness shows ready.shared + Hindi Devanagari note;
    //    -> removing te names हिन्दी in confirm AND post-removal receipt;
    //    -> refreshed hi row drops stale pack-shared-languages and readiness card syncs from ready.shared to ready!
    let state2 = makeDualPayload({
      effectiveTag: 'hi',
      readinessState: 'not_installed_auto',
      tePack: { shared_with_other_languages: false, shared_with_other_journals: false, reclaimable_bytes: 660678093 },
      hiPack: { state: 'not_installed_auto', usable_now: false, disk_used_bytes: 0, incremental_bytes: 0, total_bytes_complete: true },
    });
    const p2 = await boot(env, '/app/settings/#transcription', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        const method = String(opts?.method || 'GET').toUpperCase();
        if (u.pathname === '/app/settings/api/transcribe' && method === 'GET') return dup(state2);
        if (u.pathname.startsWith('/app/settings/api/speech-packs/') && method === 'POST') return dup(nextPostResp);
        return baseAnswers(url, opts);
      },
    });
    const t2 = (id, args) => p2.window.JournalI18n.render(id, args);

    // Before installing hi: readiness shows auto.zero.extra + IndicConformer route note + Hindi Devanagari note
    assert.strictEqual(
      p2.q('#transcribeLanguageReadiness [data-role="readiness-body"]').textContent,
      t2('journal.window.settings.spoken.readiness.auto.zero.extra', [['language', 'हिन्दी']]),
    );
    assert.strictEqual(
      p2.q('#transcribeLanguageReadiness [data-role="readiness-route-note"]').textContent,
      t2('journal.window.settings.spoken.readiness.route.local.indic', [['language', 'हिन्दी']]),
      'Hindi local readiness identifies IndicConformer 600M CPU pack (not Parakeet)',
    );
    assert.strictEqual(
      p2.q('#transcribeLanguageReadiness [data-role="readiness-script-note"]').textContent,
      t2('journal.window.settings.spoken.readiness.hindi.script.note', [['language', 'हिन्दी']]),
    );
    // Installed te row has NO active sibling yet -> no pack-shared-languages subline
    assert.strictEqual(p2.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-shared-languages"]'), null);

    // Install hi (0-byte warm adoption) -> readiness card syncs immediately to ready.shared!
    const bothInstalled = makeDualPayload({
      effectiveTag: 'hi',
      readinessState: 'ready',
      tePack: { shared_with_other_languages: true, shared_with_other_journals: false, reclaimable_bytes: 0 },
      hiPack: { state: 'ready', usable_now: true, disk_used_bytes: 660678093, reclaimable_bytes: 0, shared_with_other_languages: true, shared_with_other_journals: false },
    });
    nextPostResp = {
      status: 'ready',
      tag: 'hi',
      usable_now: true,
      update_status: 'none',
      suppressed: false,
      journal_binding_id: BINDING,
      operation_id: null,
      speech_packs: bothInstalled.speech_packs,
    };
    p2.doc.dispatch(p2.q('.speech-pack-row[data-pack-tag="hi"] [data-pack-action="install"]'), { type: 'click' });
    await settle();
    assert.strictEqual(
      p2.q('#transcribeLanguageReadiness [data-role="readiness-body"]').textContent,
      t2('journal.window.settings.spoken.readiness.ready.shared'),
      'readiness card syncs to ready.shared right after warm Hindi install',
    );
    assert.ok(p2.q('.speech-pack-row[data-pack-tag="hi"] [data-role="pack-shared-languages"]'), 'both installed shows shared subline');

    // Remove te while hi stays installed -> confirm names हिन्दी -> post-removal receipt names हिन्दी -> hi readiness syncs to ready!
    p2.doc.dispatch(p2.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="open-remove"]'), { type: 'click' });
    await settle();
    assert.strictEqual(
      p2.q('.speech-pack-row[data-pack-tag="te"] [data-role="remove-confirm-space"]').textContent,
      t2('journal.window.settings.speech.packs.remove.confirm.shared.lang', [
        ['other_count', p2.window.JournalI18n.cardinalQuantity(1)],
        ['language', 'తెలుగు'],
        ['family_size', '661 MB'],
        ['other_languages', 'हिन्दी'],
      ]),
    );
    const afterTeRemovedHiStays = makeDualPayload({
      effectiveTag: 'hi',
      readinessState: 'ready',
      tePack: { state: 'suppressed', usable_now: false, suppressed: true, disk_used_bytes: 0, reclaimable_bytes: 0, shared_with_other_languages: false, shared_with_other_journals: false },
      hiPack: { state: 'ready', usable_now: true, disk_used_bytes: 660678093, reclaimable_bytes: 660678093, shared_with_other_languages: false, shared_with_other_journals: false },
    });
    nextPostResp = {
      status: 'removed',
      tag: 'te',
      reclaimed_bytes: 0,
      deferred_reclaim: false,
      suppressed: true,
      journal_binding_id: BINDING,
      speech_packs: afterTeRemovedHiStays.speech_packs,
    };
    p2.doc.dispatch(p2.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="confirm-remove"]'), { type: 'click' });
    await settle();
    assert.strictEqual(
      p2.q('.speech-pack-row[data-pack-tag="te"] [data-role="pack-status"]').textContent,
      t2('journal.window.settings.speech.packs.receipt.removed.shared.lang', [
        ['other_count', p2.window.JournalI18n.cardinalQuantity(1)],
        ['language', 'తెలుగు'],
        ['other_languages', 'हिन्दी'],
        ['family_size', '661 MB'],
      ]),
    );
    assert.strictEqual(
      p2.q('.speech-pack-row[data-pack-tag="hi"] [data-role="pack-shared-languages"]'),
      null,
      'sole remaining installed hi row no longer claims to share with turned-off te',
    );
    assert.strictEqual(
      p2.q('#transcribeLanguageReadiness [data-role="readiness-body"]').textContent,
      t2('journal.window.settings.spoken.readiness.ready'),
      'sole remaining hi readiness card syncs from ready.shared back to ready',
    );

    // 3. Negative twin: hosted_unavailable Hindi on Confidential Processing must NOT show Devanagari script note
    const hostedHi = makeDualPayload({
      effectiveTag: 'hi',
      activeLane: 'confidential',
      readinessState: 'hosted_unavailable',
    });
    const p3 = await boot(env, '/app/settings/#transcription', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname === '/app/settings/api/transcribe' && String(opts?.method || 'GET').toUpperCase() === 'GET') return dup(hostedHi);
        return baseAnswers(url, opts);
      },
    });
    assert.strictEqual(
      p3.q('#transcribeLanguageReadiness [data-role="readiness-route-note"]'),
      null,
      'hosted_unavailable Hindi must not show local recognizer route note',
    );
    assert.strictEqual(
      p3.q('#transcribeLanguageReadiness [data-role="readiness-script-note"]'),
      null,
      'hosted_unavailable Hindi must not show local Devanagari script note',
    );

    // 4. Negative twin: non-Indic local pack family shows generic .route.local.pack, and missing family omits route note
    const otherFamily = makeDualPayload({ effectiveTag: 'hi', readinessState: 'ready', familyId: 'custom-pack-v2' });
    const p4 = await boot(env, '/app/settings/#transcription', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname === '/app/settings/api/transcribe' && String(opts?.method || 'GET').toUpperCase() === 'GET') return dup(otherFamily);
        return baseAnswers(url, opts);
      },
    });
    const t4 = (id, args) => p4.window.JournalI18n.render(id, args);
    assert.strictEqual(
      p4.q('#transcribeLanguageReadiness [data-role="readiness-route-note"]').textContent,
      t4('journal.window.settings.spoken.readiness.route.local.pack', [['language', 'हिन्दी']]),
    );
    assert.strictEqual(p4.q('#transcribeLanguageReadiness [data-role="readiness-script-note"]'), null);

    const noFamily = makeDualPayload({ effectiveTag: 'hi', readinessState: 'ready', familyId: null });
    noFamily.speech_language.readiness.family = null;
    const p5 = await boot(env, '/app/settings/#transcription', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname === '/app/settings/api/transcribe' && String(opts?.method || 'GET').toUpperCase() === 'GET') return dup(noFamily);
        return baseAnswers(url, opts);
      },
    });
    assert.strictEqual(
      p5.q('#transcribeLanguageReadiness [data-role="readiness-route-note"]'),
      null,
      'missing family object must not render pack route note',
    );
  });

  await test('Mandarin, Thai, Burmese, Indonesian, and all six together: named as local, generic local pack route note, family isolation, and hosted_unavailable', async () => {
    const BINDING = 'journal-binding-all-six';
    const dup = (v) => JSON.parse(JSON.stringify(v));
    const baseAnswers = journal();

    // 1. All six are named as working on this computer, and the page isolates non-Indic families (zh-Hans, th, my, id) from shared-Indic (te, hi) removal text.
    const makeAllSixPayload = ({ effectiveTag = 'zh-Hans', effectiveAutonym = '中文（简体）', familyId = 'x-asr-zh-en-ext2', activeLane = 'local', readinessState = 'ready', modelBytes = 175024009 } = {}) => ({
      backends: [{ name: 'parakeet', label: 'Parakeet (local processing)', description: 'on-device Parakeet', env_key: null, settings: [] }],
      config: { backend: 'parakeet' },
      speech_language: {
        schema_version: 1,
        configured_mode: 'explicit',
        configured_tag: effectiveTag,
        effective_tag: effectiveTag,
        effective_autonym: effectiveAutonym,
        journal_language_tag: 'en-US',
        journal_language_autonym: 'English',
        active_lane: activeLane,
        target_eligible: true,
        offer_state: 'ga',
        route_tier: 'ga',
        route_eligibility: { local: 'ga', confidential: 'not_offered' },
        options: [
          { value: 'follow', tag: 'en-US', autonym: 'English', tier: 'baseline', offer_state: 'baseline', selectable: true },
          { value: 'en-US', tag: 'en-US', autonym: 'English', tier: 'baseline', offer_state: 'baseline', selectable: true },
          { value: 'zh-Hans', tag: 'zh-Hans', autonym: '中文（简体）', tier: 'ga', offer_state: 'ga', selectable: true },
          { value: 'hi', tag: 'hi', autonym: 'हिन्दी', tier: 'ga', offer_state: 'ga', selectable: true },
          { value: 'th', tag: 'th', autonym: 'ไทย', tier: 'ga', offer_state: 'ga', selectable: true },
          { value: 'te', tag: 'te', autonym: 'తెలుగు', tier: 'ga', offer_state: 'ga', selectable: true },
          { value: 'my', tag: 'my', autonym: 'မြန်မာ', tier: 'ga', offer_state: 'ga', selectable: true },
          { value: 'id', tag: 'id', autonym: 'Bahasa Indonesia', tier: 'ga', offer_state: 'ga', selectable: true },
        ],
        availability_summary: {
          baseline_count: 25,
          local_enabled_tags: ['zh-Hans', 'hi', 'th', 'te', 'my', 'id'],
          still_working_on_tags: [],
        },
        readiness: {
          state: readinessState,
          usable_now: readinessState === 'ready',
          update_status: 'none',
          waiting_count: 0,
          next_action: readinessState === 'hosted_unavailable' ? 'open_thinking' : 'none',
          family: familyId ? { id: familyId, label: familyId, model_bytes: modelBytes } : null,
          transfer: { model_bytes: modelBytes, incremental_bytes: modelBytes, total_bytes_complete: false },
        },
      },
      speech_packs: {
        schema_version: 1,
        journal_binding_id: BINDING,
        auto_download: true,
        suppressed_languages: [],
        metered_connection: 'unmetered',
        metered_detection_supported: true,
        total_disk_used_bytes: 2849554202,
        packs: [
          { tag: 'zh-Hans', autonym: '中文（简体）', tier: 'ga', offer_state: 'ga', family_id: 'x-asr-zh-en-ext2', shared_with_offered_tags: [], shared_with_other_languages: false, shared_with_other_journals: false, state: 'ready', usable_now: true, predecessor_usable: false, update_status: 'none', suppressed: false, waiting_count: 0, model_bytes: 175024009, incremental_bytes: 0, total_bytes_complete: true, resumable_bytes: 0, disk_used_bytes: 175024009, reclaimable_bytes: 175024009, peak_install_bytes: 360000000, rollback_available: false, notices_available: true, operation_id: null },
          { tag: 'hi', autonym: 'हिन्दी', tier: 'ga', offer_state: 'ga', family_id: 'indic-600m-ext2', shared_with_offered_tags: ['te'], shared_with_other_languages: true, shared_with_other_journals: false, state: 'ready', usable_now: true, predecessor_usable: false, update_status: 'none', suppressed: false, waiting_count: 0, model_bytes: 660678093, incremental_bytes: 0, total_bytes_complete: true, resumable_bytes: 0, disk_used_bytes: 660678093, reclaimable_bytes: 0, peak_install_bytes: 1400000000, rollback_available: false, notices_available: true, operation_id: null },
          { tag: 'th', autonym: 'ไทย', tier: 'ga', offer_state: 'ga', family_id: 'pathumma-0.6b-ext2', shared_with_offered_tags: [], shared_with_other_languages: false, shared_with_other_journals: false, state: 'ready', usable_now: true, predecessor_usable: false, update_status: 'none', suppressed: false, waiting_count: 0, model_bytes: 693581411, incremental_bytes: 0, total_bytes_complete: true, resumable_bytes: 0, disk_used_bytes: 693581411, reclaimable_bytes: 693581411, peak_install_bytes: 1450000000, rollback_available: false, notices_available: true, operation_id: null },
          { tag: 'te', autonym: 'తెలుగు', tier: 'ga', offer_state: 'ga', family_id: 'indic-600m-ext2', shared_with_offered_tags: ['hi'], shared_with_other_languages: true, shared_with_other_journals: false, state: 'ready', usable_now: true, predecessor_usable: false, update_status: 'none', suppressed: false, waiting_count: 0, model_bytes: 660678093, incremental_bytes: 0, total_bytes_complete: true, resumable_bytes: 0, disk_used_bytes: 660678093, reclaimable_bytes: 0, peak_install_bytes: 1400000000, rollback_available: false, notices_available: true, operation_id: null },
          { tag: 'my', autonym: 'မြန်မာ', tier: 'ga', offer_state: 'ga', family_id: 'nara-sar-ext2', shared_with_offered_tags: [], shared_with_other_languages: false, shared_with_other_journals: false, state: 'ready', usable_now: true, predecessor_usable: false, update_status: 'none', suppressed: false, waiting_count: 0, model_bytes: 366021725, incremental_bytes: 0, total_bytes_complete: true, resumable_bytes: 0, disk_used_bytes: 366021725, reclaimable_bytes: 366021725, peak_install_bytes: 760000000, rollback_available: false, notices_available: true, operation_id: null },
          { tag: 'id', autonym: 'Bahasa Indonesia', tier: 'ga', offer_state: 'ga', family_id: 'perkutut-0.6b-ext2', shared_with_offered_tags: [], shared_with_other_languages: false, shared_with_other_journals: false, state: 'ready', usable_now: true, predecessor_usable: false, update_status: 'none', suppressed: false, waiting_count: 0, model_bytes: 954248964, incremental_bytes: 0, total_bytes_complete: true, resumable_bytes: 0, disk_used_bytes: 954248964, reclaimable_bytes: 954248964, peak_install_bytes: 1920000000, rollback_available: false, notices_available: true, operation_id: null },
        ],
      },
    });

    for (const offered of [
      { tag: 'zh-Hans', autonym: '中文（简体）', familyId: 'x-asr-zh-en-ext2', modelBytes: 175024009, sizeStr: '175 MB' },
      { tag: 'th', autonym: 'ไทย', familyId: 'pathumma-0.6b-ext2', modelBytes: 693581411, sizeStr: '694 MB' },
      { tag: 'my', autonym: 'မြန်မာ', familyId: 'nara-sar-ext2', modelBytes: 366021725, sizeStr: '366 MB' },
      { tag: 'id', autonym: 'Bahasa Indonesia', familyId: 'perkutut-0.6b-ext2', modelBytes: 954248964, sizeStr: '954 MB' },
    ]) {
      const payload = makeAllSixPayload({ effectiveTag: offered.tag, effectiveAutonym: offered.autonym, familyId: offered.familyId, modelBytes: offered.modelBytes });
      const p = await boot(env, '/app/settings/#transcription', {
        answers: (url, opts) => {
          const u = new URL(url, ORIGIN);
          if (u.pathname === '/app/settings/api/transcribe' && String(opts?.method || 'GET').toUpperCase() === 'GET') return dup(payload);
          return baseAnswers(url, opts);
        },
      });
      const t = (id, args) => p.window.JournalI18n.render(id, args);

      const expectedList = new Intl.ListFormat(p.window.JournalI18n.formatLocale || 'en-US', { style: 'long', type: 'conjunction' }).format([
        t('journal.window.settings.transcribe.language.name.zh.hans'),
        t('journal.window.settings.transcribe.language.name.hi'),
        t('journal.window.settings.transcribe.language.name.th'),
        t('journal.window.settings.transcribe.language.name.te'),
        t('journal.window.settings.transcribe.language.name.my'),
        t('journal.window.settings.transcribe.language.name.id'),
      ]);
      assert.strictEqual(
        p.byId('transcribeLanguagesBody').textContent,
        t('journal.window.settings.transcribe.languages.body.with.local', [['languages', expectedList]]),
      );
      assert.strictEqual(
        p.byId('transcribeLanguagesLocalDetail').textContent,
        t('journal.window.settings.transcribe.languages.detail.local', [['languages', expectedList]]),
      );

      // Readiness route note uses generic local pack key (not Indic) and never leaks Hindi script note
      assert.strictEqual(
        p.q('#transcribeLanguageReadiness [data-role="readiness-route-note"]').textContent,
        t('journal.window.settings.spoken.readiness.route.local.pack', [['language', offered.autonym]]),
        `${offered.tag} uses generic local pack route note`,
      );
      assert.strictEqual(
        p.q('#transcribeLanguageReadiness [data-role="readiness-script-note"]'),
        null,
        `${offered.tag} must never show Hindi Devanagari script note`,
      );

      // Non-Indic pack row has no shared-language subline and remove confirm reclaims its own bytes
      assert.strictEqual(p.q(`.speech-pack-row[data-pack-tag="${offered.tag}"] [data-role="pack-shared-languages"]`), null);
      p.doc.dispatch(p.q(`.speech-pack-row[data-pack-tag="${offered.tag}"] [data-pack-action="open-remove"]`), { type: 'click' });
      await settle();
      assert.strictEqual(
        p.q(`.speech-pack-row[data-pack-tag="${offered.tag}"] [data-role="remove-confirm-space"]`).textContent,
        t('journal.window.settings.speech.packs.remove.confirm.frees', [['language', offered.autonym], ['reclaimable', offered.sizeStr]]),
        `${offered.tag} removal frees its own model bytes independently of Indic`,
      );
    }

    // 2. Burmese hosted_unavailable readiness uses hosted.unavailable.can.local without route/script notes
    const hostedMy = makeAllSixPayload({
      effectiveTag: 'my',
      effectiveAutonym: 'မြန်မာ',
      familyId: 'nara-sar-ext2',
      activeLane: 'confidential',
      readinessState: 'hosted_unavailable',
      modelBytes: 366021725,
    });
    const pHosted = await boot(env, '/app/settings/#transcription', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname === '/app/settings/api/transcribe' && String(opts?.method || 'GET').toUpperCase() === 'GET') return dup(hostedMy);
        return baseAnswers(url, opts);
      },
    });
    const th = (id, args) => pHosted.window.JournalI18n.render(id, args);
    assert.strictEqual(
      pHosted.q('#transcribeLanguageReadiness [data-role="readiness-body"]').textContent,
      th('journal.window.settings.spoken.readiness.hosted.unavailable.can.local', [['language', 'မြန်မာ']]),
    );
    assert.strictEqual(pHosted.q('#transcribeLanguageReadiness [data-role="readiness-route-note"]'), null);
    assert.strictEqual(pHosted.q('#transcribeLanguageReadiness [data-role="readiness-script-note"]'), null);

    // 3. A language that waits until it is offered says so, whether the journal follows it or names it
    for (const mode of ['follow', 'explicit']) {
      const waiting = makeAllSixPayload({ effectiveTag: 'mr', effectiveAutonym: 'मराठी', familyId: null, readinessState: 'not_offered_yet' });
      Object.assign(waiting.speech_language, { configured_mode: mode, offer_state: 'not_offered' });
      const pWaiting = await boot(env, '/app/settings/#transcription', {
        answers: (url, opts) => {
          const u = new URL(url, ORIGIN);
          if (u.pathname === '/app/settings/api/transcribe' && String(opts?.method || 'GET').toUpperCase() === 'GET') return dup(waiting);
          return baseAnswers(url, opts);
        },
      });
      const card = pWaiting.q('#transcribeLanguageReadiness');
      assert.strictEqual(card.getAttribute('data-readiness-state'), 'not_offered_yet', mode);
      assert.strictEqual(
        pWaiting.q('#transcribeLanguageReadiness [data-role="readiness-body"]').textContent,
        pWaiting.window.JournalI18n.render('journal.window.settings.spoken.readiness.not.offered.yet', [['language', 'मराठी']]),
        mode,
      );
    }
  });

  await test('Settings speech notes and picker name every additional speech language including Korean and Japanese', async () => {
    const dup = (v) => JSON.parse(JSON.stringify(v));
    const baseAnswers = journal();
    const additionalTags = (process.env.SOLSTONE_ADDITIONAL_SPEECH_TAGS || 'zh-Hans,hi,th,te,my,id,ko,ja,mr,vi,ar')
      .split(',')
      .map((s) => s.trim())
      .filter(Boolean);
    assert.ok(additionalTags.includes('ko'), 'additional speech tags must include ko');
    assert.ok(additionalTags.includes('ja'), 'additional speech tags must include ja');
    assert.ok(additionalTags.includes('mr'), 'additional speech tags must include mr');
    assert.ok(additionalTags.includes('vi'), 'additional speech tags must include vi');
    assert.ok(additionalTags.includes('ar'), 'additional speech tags must include ar');

    const keyFor = (tag) => `journal.window.settings.transcribe.language.name.${tag.toLowerCase().replace(/-/g, '.')}`;
    const makePayload = ({
      journalLanguageRaw = 'en-US',
      journalLanguageAutonym = undefined,
      offeredTags = [],
      workingTags = [],
      options = [
        { value: 'en-US', tag: 'en-US', autonym: 'English', tier: 'baseline', offer_state: 'baseline', selectable: true },
      ],
    }) => {
      const speechLanguage = {
        schema_version: 1,
        configured_mode: 'explicit',
        configured_tag: 'en-US',
        journal_language_raw: journalLanguageRaw,
        effective_tag: 'en-US',
        effective_autonym: 'English',
        active_lane: 'local',
        target_eligible: true,
        offer_state: 'baseline',
        route_tier: 'baseline',
        route_eligibility: { local: 'baseline', confidential: 'baseline' },
        options,
        availability_summary: {
          baseline_count: 25,
          local_enabled_tags: offeredTags,
          confidential_enabled_tags: [],
          still_working_on_tags: workingTags,
        },
        readiness: {
          state: 'ready',
          usable_now: true,
          update_status: 'none',
          waiting_count: 0,
          next_action: 'none',
          family: null,
          transfer: { model_bytes: 0, incremental_bytes: 0, total_bytes_complete: true },
        },
      };
      if (journalLanguageAutonym !== undefined) {
        speechLanguage.journal_language_autonym = journalLanguageAutonym;
      }
      return {
        backends: [{ name: 'parakeet', label: 'Parakeet (local processing)', description: 'on-device Parakeet', env_key: null, settings: [] }],
        config: { backend: 'parakeet' },
        speech_language: speechLanguage,
      };
    };

    const bootWith = (payload) => boot(env, '/app/settings/#transcription', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname === '/app/settings/api/transcribe' && String(opts?.method || 'GET').toUpperCase() === 'GET') {
          return dup(payload);
        }
        return baseAnswers(url, opts);
      },
    });

    // 1. Every additional speech language renders through its catalog name (never bare tag or endonym fallback)
    const pAll = await bootWith(makePayload({ offeredTags: additionalTags, workingTags: [] }));
    const tAll = (id, args) => pAll.window.JournalI18n.render(id, args);
    const expectedAllNames = additionalTags.map((tag) => {
      const name = tAll(keyFor(tag));
      assert.ok(name && name.trim().length > 0, `catalog name must exist for ${tag}`);
      assert.notStrictEqual(name, tag, `catalog name must not be bare tag for ${tag}`);
      return name;
    });
    assert.notStrictEqual(tAll(keyFor('ko')), '한국어', 'ko catalog name must be localized, not endonym fallback');
    assert.notStrictEqual(tAll(keyFor('ja')), '日本語', 'ja catalog name must be localized, not endonym fallback');
    const allList = new Intl.ListFormat(pAll.window.JournalI18n.formatLocale || 'en-US', { style: 'long', type: 'conjunction' }).format(expectedAllNames);
    assert.strictEqual(
      pAll.byId('transcribeLanguagesBody').textContent,
      tAll('journal.window.settings.transcribe.languages.body.with.local', [['languages', allList]]),
    );
    assert.strictEqual(
      pAll.byId('transcribeLanguagesLocalDetail').textContent,
      tAll('journal.window.settings.transcribe.languages.detail.local', [['languages', allList]]),
    );
    assert.ok(!/\b(ko|ja)\b/.test(pAll.byId('transcribeLanguagesBody').textContent), 'body must not contain bare ko/ja');
    assert.ok(!/\b(ko|ja)\b/.test(pAll.byId('transcribeLanguagesLocalDetail').textContent), 'local detail must not contain bare ko/ja');

    // 2. Only a language that works here is named, never one still being worked on
    const pKoJa = await bootWith(makePayload({ offeredTags: ['ko'], workingTags: ['ja'] }));
    const tKoJa = (id, args) => pKoJa.window.JournalI18n.render(id, args);
    assert.strictEqual(
      pKoJa.byId('transcribeLanguagesBody').textContent,
      tKoJa('journal.window.settings.transcribe.languages.body.with.local', [['languages', tKoJa(keyFor('ko'))]]),
    );
    assert.strictEqual(
      pKoJa.byId('transcribeLanguagesLocalDetail').textContent,
      tKoJa('journal.window.settings.transcribe.languages.detail.local', [['languages', tKoJa(keyFor('ko'))]]),
    );
    assert.ok(!pKoJa.byId('transcribeLanguagesBody').textContent.includes(tKoJa(keyFor('ja'))));

    // 3. The choice to follow the journal names its language as the server does,
    //    even when that language isn't among the options
    for (const row of [
      { raw: 'ko', autonym: '한국어', expected: '한국어', label: 'ko from server' },
      { raw: 'vi', autonym: 'tiếng Việt', expected: 'tiếng Việt', label: 'vi from server' },
      { raw: 'ko-KR', autonym: '한국어', expected: '한국어', label: 'regional ko-KR from server' },
      { raw: 'ja-JP', autonym: '日本語', expected: '日本語', label: 'regional ja-JP from server' },
      { raw: 'mr-IN', autonym: 'मराठी', expected: 'मराठी', label: 'regional mr-IN from server' },
    ]) {
      const pPick = await bootWith(makePayload({
        journalLanguageRaw: row.raw,
        journalLanguageAutonym: row.autonym,
        offeredTags: ['ko'],
        workingTags: [],
      }));
      const followOption = pPick.byId('field-transcribe-language').options[0];
      assert.strictEqual(
        followOption.textContent,
        pPick.window.JournalI18n.render('journal.window.settings.spoken.language.option.follow', [['language', row.expected]]),
        row.label,
      );
      assert.ok(!/\b(ko|ja|ko-KR|ja-JP)\b/.test(followOption.textContent), `${row.label} must not show bare tag`);
    }
  });

  await test('settings notices card uses btn-secondary CTA, handles permission/test/paired-alerts/pause busy+focus+unconfirmed without /api/push/status fallback, and disposes cleanly', async () => {
    const baseAnswers = journal();
    const H1 = 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa';
    const H2 = 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb';
    let pairedMode = 'ok';
    let pairedPaused = false;
    const presentedTests = [];
    const makeNoticePage = (address, opts = {}) => {
      const p = makePage(env, address, {
        ...opts,
        answers: (url, fetchOpts) => {
          const u = new URL(url, ORIGIN);
          const method = String(fetchOpts?.method || 'GET').toUpperCase();
          if (u.pathname === '/api/push/paired-alerts' && method === 'GET') {
            if (pairedMode === '404') return undefined;
            if (pairedMode === 'empty') return { items: [] };
            return {
              items: [
                { label: 'Work Phone', this_device: true, registered_at: '2026-04-05T12:00:00Z', handle: H1, paused: pairedPaused },
                { label: 'Old Tablet', this_device: false, registered_at: '2026-04-04T12:00:00Z', handle: H2, paused: true },
                { label: 'Unknown Device', this_device: false, registered_at: '2026-04-03T12:00:00Z', handle: null, paused: null },
              ],
            };
          }
          if (u.pathname === '/api/push/paired-alerts' && method === 'POST') {
            const body = JSON.parse(fetchOpts.body || '{}');
            if (body.handle === H1) pairedPaused = Boolean(body.paused);
            return { ok: true };
          }
          if (u.pathname === '/api/notifications/test' && method === 'POST') {
            return { v: 1, requested: true, id: H1 };
          }
          return baseAnswers(url, fetchOpts);
        },
      });
      let perm = 'permission' in opts ? opts.permission : 'default';
      if (perm !== null) {
        p.context.Notification = {
          get permission() { return perm; },
          set permission(v) { perm = v; },
        };
      }
      p.window.AppServices = {
        ...p.window.AppServices,
        requestNotificationPermission: async () => { perm = 'granted'; return 'granted'; },
        notifications: {
          ...p.window.AppServices?.notifications,
          presentTest: async (rec) => { presentedTests.push({ id: rec && rec.id }); },
        },
      };
      return p;
    };

    // 1. History CTA uses .btn-secondary, permission default -> granted -> sends test -> presents test; paired alerts pause/busy/focus/unconfirmed + clean dispose.
    const p = makeNoticePage('/app/settings/#notices');
    await firstChange(p);
    p.loadScripts();
    const baseListeners = listenerCounts(p);
    const keysBefore = p.windowKeys();
    p.place();
    await p.mount();

    const historyCta = p.q('[data-notice-card="history"] a[href="/app/notifications/"]');
    assert.ok(historyCta && historyCta.classList.contains('btn-secondary'), 'history CTA uses btn-secondary');
    assert.strictEqual(historyCta.classList.contains('notices-action'), false, 'notices-action removed');

    assert.strictEqual(p.byId('notice-permission').hidden, false);
    assert.strictEqual(p.byId('notice-test').hidden, true);
    p.press(p.byId('notice-permission'));
    await settle();
    assert.strictEqual(p.byId('notice-permission').disabled, true);
    assert.strictEqual(p.byId('notice-test').hidden, false);

    p.press(p.byId('notice-test'));
    await settle();
    assert.deepStrictEqual(presentedTests, [{ id: H1 }]);
    assert.strictEqual(p.byId('notice-test-result').hidden, false);
    assert.strictEqual(p.byId('notice-test').disabled, false, 'another can be asked for');

    // Paired list renders this-device, paused, and ambiguous rows.
    assert.ok(p.q('[data-notice-this-device="true"]'));
    assert.ok(p.q('[data-notice-ambiguous="true"]'));
    const pauseBtn = p.q(`[data-notice-pause="${H1}"]`);
    pauseBtn.focus();
    p.holds.push((call) => call.url === '/api/push/paired-alerts' && call.method === 'POST');
    p.press(pauseBtn);
    await settle();
    assert.strictEqual(pauseBtn.getAttribute('aria-disabled'), 'true');
    assert.strictEqual(pauseBtn.getAttribute('aria-busy'), 'true');
    assert.strictEqual(p.q(`[data-notice-pause="${H2}"]`).getAttribute('aria-disabled'), 'true');
    assert.strictEqual(p.q(`[data-notice-pause="${H2}"]`).getAttribute('aria-busy'), null);

    const heldPost = p.calls.find((c) => c.url === '/api/push/paired-alerts' && c.method === 'POST' && !c.settled);
    p.holds.length = 0;
    pairedPaused = true;
    heldPost.answer({ ok: true }, 200);
    await settle();
    const updatedBtn = p.q(`[data-notice-pause="${H1}"]`);
    assert.strictEqual(updatedBtn.getAttribute('data-notice-paused'), 'true');
    assert.strictEqual(p.doc.activeElement, updatedBtn, 'focus restored to matching handle button after reload');

    // Unconfirmed 503 POST reads back and appends role="status" feedback.
    failing(p, (call) => call.url === '/api/push/paired-alerts' && call.method === 'POST');
    p.press(updatedBtn);
    await settle();
    assert.ok(p.q('#notice-devices p[role="status"]').textContent === p.window.SolWrites.unsettledText('unconfirmed'), 'unconfirmed pause write appends status note');

    p.leave();
    assert.deepStrictEqual(listenerCounts(p), baseListeners, 'notices section leaks zero listeners on dispose');
    assert.deepStrictEqual(p.windowKeys(), keysBefore, 'notices section adds zero window globals');

    // 2. 404 on /api/push/paired-alerts fails directly with ZERO /api/push/status fallback!
    pairedMode = '404';
    const p404 = makeNoticePage('/app/settings/#notices', { permission: 'denied' });
    p404.loadScripts();
    p404.place();
    await p404.mount();
    assert.strictEqual(p404.reads('/api/push/status').length, 0, 'never falls back to retired /api/push/status');
    assert.ok(p404.q('[data-notice-devices="failed"]'));
    assert.strictEqual(p404.byId('notice-devices-retry').hidden, false);
    assert.strictEqual(p404.byId('notice-permission').disabled, true);
    p404.leave();

    // 3. Empty paired-alerts list renders [data-notice-devices="empty"] cleanly.
    pairedMode = 'empty';
    const pEmpty = makeNoticePage('/app/settings/#notices', { permission: null });
    pEmpty.loadScripts();
    pEmpty.place();
    await pEmpty.mount();
    assert.ok(pEmpty.q('[data-notice-devices="empty"]'));
    assert.strictEqual(pEmpty.byId('notice-permission').hidden, true);
    pEmpty.leave();
  });

  await test('profile OCR pack strip: default hidden, active lifecycle, preserved details across 3s poll, remove confirm + Escape, read-only omission, and language-switch race guard', async () => {
    const BINDING = '11223344556677889900aabbccddeeff11223344556677889900aabbccddeeff';
    const dup = (v) => JSON.parse(JSON.stringify(v));
    const baseAnswers = journal();

    // 1. Default en-US: applicable=false keeps #ocrPackStatus hidden with zero notices fetches.
    const enPage = await boot(env, '/app/settings/#profile', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname === '/app/settings/api/ocr-packs') return { applicable: false, read_only: false };
        return baseAnswers(url, opts);
      },
    });
    assert.strictEqual(enPage.byId('ocrPackStatus').hidden, true, 'default locale hides #ocrPackStatus');
    assert.ok(!enPage.calls.some((c) => String(c.url).includes('/ocr-packs/notices/')), 'no notices fetch on default locale');
    enPage.leave();

    // 2. Active Telugu lifecycle: not_installed -> download -> downloading (3s poll preserves open details!) -> ready -> Escape + confirm remove (deferred + shared)
    let currentOcr = {
      applicable: true,
      read_only: false,
      pack_id: 'te',
      language_tag: 'te',
      language_name: 'తెలుగు',
      size_bytes: 7909949,
      total_bytes: 7909949,
      downloaded_bytes: 0,
      resumable_bytes: 0,
      disk_used_bytes: 0,
      reclaimable_bytes: 0,
      auto_download: false,
      shared_with_other_journals: false,
      notice_available: true,
      journal_binding_id: BINDING,
      metered_connection: 'unmetered',
      state: 'not_installed',
      operation_id: null,
    };
    const ocrPosts = [];
    const noticesGets = [];
    let removeReply = { removed: true, pack_id: 'te', reclaimed_bytes: 0, deferred_reclaim: true, shared_with_other_journals: false };

    const p = await boot(env, '/app/settings/#profile', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        const method = String(opts?.method || 'GET').toUpperCase();
        if (u.pathname === '/app/settings/api/journal-language' && method === 'GET') {
          return { selected: 'te', options: [{ tag: 'en-US', name: 'English' }, { tag: 'te', name: 'తెలుగు' }, { tag: 'my', name: 'မြန်မာ' }] };
        }
        if (u.pathname === '/app/settings/api/ocr-packs' && method === 'GET') {
          return dup(currentOcr);
        }
        if (u.pathname === '/app/settings/api/ocr-packs/notices/te' && method === 'GET') {
          noticesGets.push(u.pathname);
          return { pack_id: 'te', language_tag: 'te', source: 'embedded_fallback', text: 'Apache-2.0 <script>alert(1)</script>' };
        }
        if (u.pathname.startsWith('/app/settings/api/ocr-packs/') && method === 'POST') {
          const body = opts?.body ? JSON.parse(opts.body) : {};
          ocrPosts.push({ url: u.pathname, body });
          if (u.pathname.endsWith('/install')) {
            currentOcr = { ...currentOcr, state: 'downloading', downloaded_bytes: 3950000, operation_id: 'op:ocr-1' };
            return dup(currentOcr);
          }
          if (u.pathname.endsWith('/cancel')) {
            return { status: 409, reason_code: 'stale_operation', error: 'stale' };
          }
          if (u.pathname.endsWith('/remove')) {
            currentOcr = { ...currentOcr, state: 'removed', disk_used_bytes: 0, reclaimable_bytes: 0 };
            return dup(removeReply);
          }
        }
        return baseAnswers(url, opts);
      },
    });
    const t = (id, args) => p.window.JournalI18n.render(id, args);

    const strip = p.byId('ocrPackStatus');
    const langField = p.byId('journalLanguageField');
    assert.strictEqual(strip.hidden, false, '#ocrPackStatus shown for active te');
    assert.strictEqual(strip.getAttribute('data-ocr-pack-tag'), 'te');
    assert.strictEqual(strip.getAttribute('data-ocr-pack-state'), 'not_installed');
    const siblings = langField.parentNode.children;
    assert.strictEqual(siblings[siblings.indexOf(langField) + 1], strip, '#ocrPackStatus sits directly after #journalLanguageField');
    assert.ok(strip.querySelector('[data-role="ocr-pack-body"]').textContent.includes('7.9 MB'), '1-decimal MB formatting renders 7.9 MB');

    // Click download -> downloading with determinate progress and cancel button.
    p.doc.dispatch(strip.querySelector('[data-ocr-action="download"]'), { type: 'click' });
    await settle();
    assert.strictEqual(ocrPosts[0].url, '/app/settings/api/ocr-packs/install');
    assert.strictEqual(ocrPosts[0].body.expected_journal_binding_id, BINDING);
    assert.strictEqual(strip.getAttribute('data-ocr-pack-state'), 'downloading');
    const prog = strip.querySelector('progress[data-role="ocr-pack-progress"]');
    assert.ok(prog && prog.getAttribute('value') === '3950000' && prog.getAttribute('max') === '7909949');
    assert.ok(!prog.hasAttribute('aria-live'), 'progress never carries aria-live');

    // Open offline attribution fold -> lazy fetch plain text, <pre tabindex="0" aria-label>, preserved across 3s poll tick!
    assert.strictEqual(noticesGets.length, 0, '0 notices fetches while closed');
    const noticesFold = strip.querySelector('details[data-role="ocr-pack-notices"]');
    noticesFold.open = true;
    p.doc.dispatch(noticesFold, { type: 'toggle' });
    await settle();
    assert.strictEqual(noticesGets.length, 1, '1 lazy notice fetch on open');
    const pre = noticesFold.querySelector('pre.speech-pack-notices-text');
    assert.ok(pre && pre.getAttribute('tabindex') === '0' && pre.getAttribute('aria-label'));
    assert.strictEqual(noticesFold.querySelector('script'), null, 'notices rendered as plain text only');

    // 3s poll tick updates progress bytes WITHOUT closing details or re-fetching notices!
    currentOcr = { ...currentOcr, downloaded_bytes: 6000000 };
    p.clock.advance(3100);
    await settle();
    assert.strictEqual(strip.querySelector('details[data-role="ocr-pack-notices"]'), noticesFold, 'details node preserved across poll tick');
    assert.strictEqual(noticesFold.open, true, 'expanded details stays open across 3s poll');
    assert.strictEqual(strip.querySelector('progress').getAttribute('value'), '6000000');

    // Transition to ready -> inline 3-beat remove confirm + Escape returns focus + deferred_reclaim receipt!
    currentOcr = { ...currentOcr, state: 'ready', disk_used_bytes: 7909949, reclaimable_bytes: 7909949, operation_id: null };
    p.clock.advance(3100);
    await settle();
    assert.strictEqual(strip.getAttribute('data-ocr-pack-state'), 'ready');
    assert.ok(strip.classList.contains('speech-readiness-card--ready'));

    p.doc.dispatch(strip.querySelector('[data-ocr-action="open-remove"]'), { type: 'click' });
    await settle();
    assert.strictEqual(p.doc.activeElement, strip.querySelector('[data-ocr-action="cancel-remove"]'), 'open remove focuses keep button');
    p.doc.dispatch(strip.querySelector('[data-role="ocr-pack-remove-confirm"]'), { type: 'keydown', key: 'Escape' });
    await settle();
    assert.strictEqual(p.doc.activeElement, strip.querySelector('[data-ocr-action="open-remove"]'), 'Escape returns focus to remove button');

    p.doc.dispatch(strip.querySelector('[data-ocr-action="open-remove"]'), { type: 'click' });
    await settle();
    p.doc.dispatch(strip.querySelector('[data-ocr-action="confirm-remove"]'), { type: 'click' });
    await settle();
    assert.strictEqual(
      strip.querySelector('[data-role="ocr-pack-status"]').textContent,
      t('journal.window.settings.ocr.packs.receipt.removed.deferred', [['language', 'తెలుగు']]),
    );
    assert.strictEqual(strip.getAttribute('data-ocr-pack-state'), 'removed');

    // A failed status read after switching languages must not show the old pack.
    const langSelect = p.byId('field-journal-language');
    const receipt = p.byId('journalLanguageSavedReceipt');
    const help = p.byId('journalLanguageHelp');
    const pick = async (tag) => {
      langSelect.value = tag;
      p.doc.dispatch(langSelect, { type: 'change' });
      p.clock.advance(600);
      await settle();
    };
    p.statuses.push([(call) => call.url === '/app/settings/api/ocr-packs', 503]);
    await pick('my');
    await readsOver(p);
    assert.strictEqual(strip.getAttribute('data-ocr-pack-tag'), 'my');
    assert.strictEqual(strip.getAttribute('data-ocr-pack-state'), 'unknown');
    assert.strictEqual(receipt.textContent, t('journal.window.settings.journal.language.burmese.saved'));
    p.clock.advance(2500);
    assert.strictEqual(help.textContent, t('journal.window.settings.journal.language.burmese.help'));
    p.statuses.length = 0;

    // An earlier save must not confirm the next selection while its write is pending.
    p.holds.push((call) => call.method === 'PUT');
    await pick('te');
    const pending = p.held().find((call) => call.method === 'PUT');
    await pick('my');
    pending.answer({ success: true, config: { identity: { language: 'te' } } });
    await settle();
    assert.strictEqual(receipt.style.display, 'none');
    currentOcr = { ...currentOcr, state: 'not_installed', language_tag: 'my', language_name: 'မြန်မာ', pack_id: 'burmese' };
    const latest = p.held().find((call) => call.method === 'PUT');
    assert.strictEqual(JSON.parse(latest.body).data.language, 'my');
    latest.answer({ success: true, config: { identity: { language: 'my' } } });
    await settle();
    p.holds.length = 0;
    assert.strictEqual(receipt.style.display, 'block');
    assert.strictEqual(strip.getAttribute('data-ocr-pack-tag'), 'my');
    assert.strictEqual(strip.getAttribute('data-ocr-pack-state'), 'not_installed');

    // Language switch via real #field-journal-language change event hides strip and rescues focus!
    strip.querySelector('[data-ocr-action="download"]').focus();
    currentOcr = { applicable: false, read_only: false };
    await pick('en-US');
    assert.strictEqual(strip.hidden, true, 'switching to en-US hides #ocrPackStatus');
    assert.strictEqual(p.doc.activeElement, langSelect, 'hiding strip rescues focus to #field-journal-language');
    assert.strictEqual(help.textContent, t('journal.window.settings.journal.language.help'));
    assert.strictEqual(receipt.textContent, t('journal.window.settings.journal.language.saved'));
    p.leave();

    // 3. Low-disk with available_bytes: null uses unknown.free variant (never false 0 MB!)
    const lowDiskPage = await boot(env, '/app/settings/#profile', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname === '/app/settings/api/ocr-packs') {
          return {
            applicable: true,
            read_only: false,
            pack_id: 'te',
            language_tag: 'te',
            language_name: 'తెలుగు',
            size_bytes: 7909949,
            total_bytes: 7909949,
            required_bytes: 20000000,
            available_bytes: null,
            state: 'low_disk',
            notice_available: true,
            journal_binding_id: BINDING,
          };
        }
        return baseAnswers(url, opts);
      },
    });
    assert.strictEqual(
      lowDiskPage.byId('ocrPackStatus').querySelector('[data-role="ocr-pack-body"]').textContent,
      t('journal.window.settings.ocr.packs.state.low.disk.unknown.free', [['required', '20.0 MB'], ['language', 'తెలుగు']]),
    );
    lowDiskPage.leave();

    // 4. Offline with auto_download: false uses manual copy (never promises auto-retry)
    const manualOfflinePage = await boot(env, '/app/settings/#profile', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname === '/app/settings/api/ocr-packs') {
          return {
            applicable: true,
            read_only: false,
            pack_id: 'te',
            language_tag: 'te',
            language_name: 'తెలుగు',
            size_bytes: 7909949,
            total_bytes: 7909949,
            resumable_bytes: 1500000,
            auto_download: false,
            state: 'offline',
            notice_available: true,
            journal_binding_id: BINDING,
          };
        }
        return baseAnswers(url, opts);
      },
    });
    assert.strictEqual(
      manualOfflinePage.byId('ocrPackStatus').querySelector('[data-role="ocr-pack-body"]').textContent,
      t('journal.window.settings.ocr.packs.state.offline.manual', [['saved', '1.5 MB']]),
    );
    manualOfflinePage.leave();

    // 5. Read-only mode: renders honest status + offline notices fold, omits ALL mutating buttons!
    const roPage = await boot(env, '/app/settings/#profile', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname === '/app/settings/api/ocr-packs') {
          return {
            applicable: true,
            read_only: true,
            pack_id: 'hi',
            language_tag: 'hi',
            language_name: 'हिन्दी',
            size_bytes: 7897077,
            total_bytes: 7897077,
            disk_used_bytes: 7897077,
            state: 'ready',
            notice_available: true,
            journal_binding_id: BINDING,
          };
        }
        return baseAnswers(url, opts);
      },
    });
    const roStrip = roPage.byId('ocrPackStatus');
    assert.strictEqual(roStrip.hidden, false);
    assert.strictEqual(roStrip.querySelectorAll('[data-ocr-action]').length, 0, 'read-only omits all mutating buttons');
    assert.ok(roStrip.querySelector('details[data-role="ocr-pack-notices"]'), 'read-only keeps offline notices readable');
    roPage.leave();

    // 6. Auto-download not_installed polls boundedly so a background coordinator start transitions
    //    into downloading/ready without requiring a manual page reload.
    let autoPolls = 0;
    let autoSnap = {
      applicable: true,
      read_only: false,
      pack_id: 'te',
      language_tag: 'te',
      language_name: 'తెలుగు',
      size_bytes: 7909949,
      total_bytes: 7909949,
      downloaded_bytes: 0,
      auto_download: true,
      notice_available: true,
      journal_binding_id: BINDING,
      state: 'not_installed',
    };
    const autoPage = await boot(env, '/app/settings/#profile', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname === '/app/settings/api/ocr-packs') {
          autoPolls += 1;
          if (autoPolls === 2) {
            autoSnap = { ...autoSnap, state: 'downloading', downloaded_bytes: 2000000, operation_id: 'op:auto-1' };
          } else if (autoPolls >= 3) {
            autoSnap = { ...autoSnap, state: 'ready', disk_used_bytes: 7909949, reclaimable_bytes: 7909949, operation_id: null };
          }
          return dup(autoSnap);
        }
        return baseAnswers(url, opts);
      },
    });
    assert.strictEqual(autoPage.byId('ocrPackStatus').getAttribute('data-ocr-pack-state'), 'not_installed');
    autoPage.clock.advance(3100);
    await settle();
    assert.strictEqual(autoPage.byId('ocrPackStatus').getAttribute('data-ocr-pack-state'), 'downloading');
    autoPage.clock.advance(3100);
    await settle();
    assert.strictEqual(autoPage.byId('ocrPackStatus').getAttribute('data-ocr-pack-state'), 'ready');
    autoPage.leave();

    // 7. A failed first read still offers a retry in the selected language.
    for (const [tag, name, packId] of [['ja', '日本語', 'japanese'], ['vi', 'tiếng Việt', 'vietnamese']]) {
      const page = await boot(env, '/app/settings/#profile', {
        before: (pg) => {
          pg.statuses.push([(call) => call.url === '/app/settings/api/ocr-packs', 503]);
        },
        answers: (url, opts) => {
          const u = new URL(url, ORIGIN);
          if (u.pathname === '/app/settings/api/config') {
            const base = baseAnswers(url, opts);
            return { ...base, identity: { ...(base.identity || {}), language: tag } };
          }
          if (u.pathname === '/app/settings/api/journal-language') {
            return { selected: tag, options: [{ tag: 'en-US', name: 'English' }, { tag, name }] };
          }
          if (u.pathname === '/app/settings/api/ocr-packs') {
            return { ...currentOcr, applicable: true, language_tag: tag, language_name: name, pack_id: packId, state: 'ready' };
          }
          return baseAnswers(url, opts);
        },
      });
      await readsOver(page);
      const status = page.byId('ocrPackStatus');
      assert.strictEqual(status.hidden, false);
      assert.strictEqual(status.getAttribute('data-ocr-pack-state'), 'unknown');
      assert.strictEqual(status.getAttribute('data-ocr-pack-tag'), tag);
      assert.strictEqual(status.querySelector(`[lang="${tag}"]`).textContent, name);
      page.statuses.length = 0;
      page.press(status.querySelector('[data-ocr-action="reload"]'));
      await settle();
      assert.strictEqual(status.getAttribute('data-ocr-pack-state'), 'ready');
      page.leave();
    }
  });

  await test('Settings About and Notices link canonical devices to Device Detail, About shows security pill, and Vision lives under AI group', async () => {
    const baseAnswers = journal();
    const cidA = 'sha256:aaaa111122223333444455556666777788889999aaaabbbbccccddddeeeeffff';
    const p = await boot(env, '/app/settings/#about', {
      answers: (url, opts) => {
        const u = new URL(url, ORIGIN);
        if (u.pathname === '/api/system/about') {
          return { about: 'journal 2.0.116' };
        }
        if (u.pathname === '/app/network/api/clients') {
          return {
            clients: [{
              cid: cidA,
              cid_short: 'aaaa111122223333',
              display_label: 'studio',
              disambiguated_label: 'studio (aaaa11)',
              reported: { app_id: 'solstone-linux', app_version: '2.0.38', platform: 'linux', device_type: 'desktop' },
              security_advisory: { version: '2.0.38', fixed_in: '2.0.75', notes: 'https://solstone.app/n' },
            }],
          };
        }
        if (u.pathname === '/api/push/paired-alerts') {
          return {
            protocol_version: 1,
            items: [{
              label: 'studio (aaaa11)',
              cid_short: 'aaaa111122223333',
              registered_at: '2026-08-13T00:00:00Z',
              this_device: false,
              handle: 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
              paused: false,
            }],
          };
        }
        return baseAnswers(url, opts);
      },
    });
    const aboutDevices = p.byId('settingsAboutDevices');
    const aboutLink = aboutDevices.querySelector('a');
    assert.ok(aboutLink, 'Settings About renders clickable device link');
    assert.strictEqual(aboutLink.getAttribute('href'), '/app/network/devices/aaaa111122223333');
    assert.strictEqual(aboutLink.textContent, 'studio (aaaa11)');
    assert.ok(aboutDevices.textContent.includes('security update needed'), 'Settings About surfaces security pill');

    // E10: vision is under AI group; empty devices group removed.
    const visionBtn = p.byId('tab-vision');
    assert.ok(visionBtn && visionBtn.parentNode.contains(p.byId('tab-transcription')), 'vision sits in the AI nav group alongside transcription');
    const navGroups = p.byId('settingsNav').querySelectorAll('.settings-nav-label').map((el) => el.textContent.trim().toLowerCase());
    assert.strictEqual(navGroups.includes('devices'), false, 'empty devices group removed from Settings sidebar');

    // Settings Notices links paired alert rows to Device Detail via cid_short.
    p.press(p.byId('tab-notices'));
    await settle();
    const noticeLink = p.byId('notice-devices').querySelector('ul a');
    assert.ok(noticeLink, 'Settings Notices links device name to Device Detail');
    assert.strictEqual(noticeLink.getAttribute('href'), '/app/network/devices/aaaa111122223333');
    assert.strictEqual(noticeLink.textContent, 'studio (aaaa11)');
    p.leave();
  });

  // One rule changed as the journal does it: in the list it has, whatever the
  // page shows. A page that sends a whole list is broken.
  const ruleChanged = (rules, { redact, redact_change: change }) => {
    if (redact) throw new Error('a whole list of rules was sent');
    if (!change) return rules;
    const { from, to } = change;
    const stays = (rule) => rule !== from && rule !== to;
    const at = [rules.indexOf(from), rules.indexOf(to), rules.length].find((i) => i >= 0);
    const made = rules.filter(stays);
    if (to !== null) made.splice(rules.slice(0, at).filter(stays).length, 0, to);
    return made;
  };

  // Kinds of screen changed as the journal does it. A whole choice replaces a kind's,
  // or drops it for null. A change is made to the halves it names, in the choice the
  // journal has, and null takes one out.
  const kindsChanged = (kept, { categories = {}, category_change: change = {} }) => {
    for (const [name, choice] of Object.entries(categories)) {
      if (choice === null) delete kept[name];
      else kept[name] = choice;
    }
    for (const [name, halves] of Object.entries(change)) {
      const made = Object.fromEntries(Object.entries({ ...kept[name], ...halves }).filter(([, half]) => half !== null));
      if (Object.keys(made).length) kept[name] = made;
      else delete kept[name];
    }
  };

  // A journal that keeps kinds of screen as the real one does, and answers a PUT with
  // everything.
  function visionJournal() {
    const base = journal();
    const kinds = {
      calendar: { label: 'calendar', extraction: 'read each new week', importance: 'high' },
      gaming: { label: 'gaming', extraction: '', importance: 'ignore' },
      social: { label: 'social', extraction: 'read each new thread', importance: 'normal' },
    };
    const saved = { redact: ['first rule', 'second rule'], categories: { calendar: { extraction: 'read the day view' } } };
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      if (u.pathname !== '/app/settings/api/vision') return base(url, opts);
      const sent = opts?.body ? JSON.parse(opts.body) : {};
      saved.redact = ruleChanged(saved.redact, sent);
      kindsChanged(saved.categories, sent);
      return JSON.parse(JSON.stringify({ max_extractions: 20, category_defaults: kinds, ...saved }));
    };
    return { answers, saved };
  }
  const kindRow = (p, name) => p.q(`.vision-kind[data-category="${name}"]`);
  const kindSends = (p) => p.writes().filter((c) => c.url === '/app/settings/api/vision').map((c) => JSON.parse(c.body)).map((sent) => sent.category_change ?? sent.categories);
  const pick = (p, select, value) => { select.focus(); select.value = value; p.doc.dispatch(select, { type: 'change' }); };
  const returned = async (p) => {
    for (const state of ['hidden', 'visible']) { p.doc.visibilityState = state; p.doc.hidden = state === 'hidden'; p.doc.fire({ type: 'visibilitychange' }); }
    for (let i = 0; i < 6; i += 1) await settle();
  };

  await test("a kind of screen's menu saves its level with its own instruction, and the row and the focus stay where they are", async () => {
    const { answers, saved } = visionJournal();
    const p = await boot(env, '/app/settings/#vision', { answers });
    const order = () => p.qa('.vision-kind').map((row) => row.dataset.category);
    const before = order();
    const level = kindRow(p, 'calendar').querySelector('.vision-kind-level');
    assert.strictEqual(level.value, 'high');
    pick(p, level, 'low');
    await settle();
    assert.deepStrictEqual(kindSends(p), [{ calendar: { importance: 'low' } }]);
    assert.deepStrictEqual(saved.categories.calendar, { importance: 'low', extraction: 'read the day view' });
    assert.deepStrictEqual(order(), before);
    assert.ok(p.doc.activeElement === level, `the menu keeps focus: ${focusOn(p)}`);
    // Back at its default level only the instruction is still the owner's.
    pick(p, level, 'high');
    await settle();
    assert.deepStrictEqual(saved.categories, { calendar: { extraction: 'read the day view' } });
    // At its defaults nothing is kept for a kind.
    const social = kindRow(p, 'social').querySelector('.vision-kind-level');
    pick(p, social, 'ignore');
    await settle();
    assert.deepStrictEqual(saved.categories.social, { importance: 'ignore' });
    pick(p, social, 'normal');
    await settle();
    assert.ok(!('social' in saved.categories));
    p.leave();
  });

  await test('a kind of screen changed on another device and not drawn here: what the owner leaves as it was stays the journal\'s', async () => {
    const wrote = { importance: 'low', extraction: 'words from\r\nthe phone' };
    const opened = async () => {
      const { answers, saved } = visionJournal();
      const p = await boot(env, '/app/settings/#vision', { answers });
      saved.categories = { ...saved.categories, social: { ...wrote } };
      // Another kind's choice is saved, and its answer has the phone's words too.
      const others = p.qa('.vision-kind-level').find((el) => el !== kindRow(p, 'social').querySelector('.vision-kind-level'));
      pick(p, others, 'ignore');
      await settle();
      const row = kindRow(p, 'social');
      const [level, text] = ['.vision-kind-level', '.vision-kind-text'].map((part) => row.querySelector(part));
      assert.deepStrictEqual([level.value, text.value], ['normal', 'read each new thread'], 'still drawn as it was');
      const leave = async () => { p.doc.dispatch(text, { type: 'blur', bubbles: false }); await settle(); };
      const before = kindSends(p).length;
      return { p, answers, others, saved, level, text, leave, sends: () => kindSends(p).slice(before) };
    };
    let it = await opened();
    await it.leave();
    it.text.value = 'read each new threadx';
    it.text.value = 'read each new thread';
    it.p.key(it.text, 'Enter');
    await settle();
    assert.deepStrictEqual([it.sends(), it.saved.categories.social], [[], wrote], 'entered and left');
    it.p.leave();
    it = await opened();
    it.text.value = 'typed here';
    await it.leave();
    assert.deepStrictEqual(it.saved.categories.social, { importance: 'low', extraction: 'typed here' }, 'the level stays the phone\'s');
    await it.leave();
    assert.strictEqual(it.sends().length, 1);
    it.p.leave();
    it = await opened();
    pick(it.p, it.level, 'high');
    await settle();
    assert.deepStrictEqual(it.saved.categories.social, { importance: 'high', extraction: wrote.extraction }, 'the words stay the phone\'s');
    assert.strictEqual(it.text.value, 'words from\nthe phone');
    await it.leave();
    assert.strictEqual(it.sends().length, 1, 'shown with other line ends, it is no edit');
    it.p.leave();
    // Two in a row, the second made while the first is on its way.
    it = await opened();
    pick(it.p, it.level, 'high');
    pick(it.p, it.level, 'normal');
    await settle();
    await settle();
    assert.deepStrictEqual(it.saved.categories.social, { extraction: wrote.extraction }, 'the last level counts, and the words stay the phone\'s');
    assert.deepStrictEqual([it.sends().length, it.text.value], [2, 'words from\nthe phone']);
    it.p.leave();
    // Sent, the box is the owner's: typed back to what it showed at first, before
    // the answer is there, is an edit too.
    it = await opened();
    it.p.holds.push((c) => c.method === 'PUT');
    it.text.value = 'A';
    it.p.key(it.text, 'Enter');
    await settle();
    it.text.value = 'read each new thread';
    await it.leave();
    it.p.holds.length = 0;
    it.p.held().filter((c) => c.method === 'PUT').forEach((c) => c.answer(it.answers('/app/settings/api/vision', { body: c.body })));
    await settle();
    await settle();
    assert.deepStrictEqual(it.sends().map(({ social }) => social?.extraction ?? null), ['A', null], 'the default text is kept as no text');
    assert.deepStrictEqual(it.saved.categories.social, { importance: 'low' });
    it.p.leave();
    // A level picked and saved is the journal's again.
    it = await opened();
    pick(it.p, it.level, 'high');
    await settle();
    it.saved.categories.social = { importance: 'low', extraction: 'words from the phone' };
    pick(it.p, it.others, 'normal');
    await settle();
    it.text.value = 'typed here';
    await it.leave();
    assert.deepStrictEqual(it.saved.categories.social, { importance: 'low', extraction: 'typed here' });
    it.p.leave();
    // A return draws a row nobody touched as the journal has it, also with
    // other line ends.
    it = await opened();
    await returned(it.p);
    assert.deepStrictEqual([it.level.value, it.text.value], ['low', 'words from\nthe phone']);
    it.saved.categories.social = { importance: 'low', extraction: 'the phone again' };
    await returned(it.p);
    assert.deepStrictEqual([it.text.value, it.sends()], ['the phone again', []]);
    it.p.leave();
    // Put back with Escape, it is the journal's text again.
    it = await opened();
    it.text.value = 'typed here';
    it.p.key(it.text, 'Escape');
    assert.strictEqual(it.text.value, 'words from\nthe phone');
    await it.leave();
    assert.deepStrictEqual([it.sends(), it.saved.categories.social], [[], wrote]);
    it.p.leave();
  });

  await test("an instruction typed back to what the box showed at first is saved, whatever was sent in between", async () => {
    const first = 'read each new thread';
    const isPut = (c) => c.method === 'PUT' && c.url === '/app/settings/api/vision';
    const opened = async () => {
      const { answers, saved } = visionJournal();
      saved.categories = { ...saved.categories, social: { extraction: first + ' here' } };
      const p = await boot(env, '/app/settings/#vision', { answers });
      const row = kindRow(p, 'social');
      const [level, text, reset] = ['level', 'text', 'reset'].map((part) => row.querySelector(`.vision-kind-${part}`));
      p.press(row.querySelector('.vision-kind-name'));
      text.focus();
      assert.ok(p.doc.activeElement === text, 'the box is open and has the focus');
      const enter = async () => { p.key(text, 'Enter'); await settle(); };
      const leave = async () => { p.doc.dispatch(text, { type: 'blur', bubbles: false }); p.doc.body.focus?.(); await settle(); await settle(); };
      const held = () => { p.holds.push(isPut); };
      const answer = async () => {
        const [call] = p.held().filter(isPut);
        p.holds.length = 0;
        call.answer(answers('/app/settings/api/vision', { body: call.body }));
        await settle();
        await settle();
      };
      return { p, saved, level, text, reset, enter, leave, held, answer, was: text.value };
    };
    const ORDERS = {
      'typed on while it was out': async (it) => { it.held(); it.text.value = 'A'; await it.enter(); it.text.value = 'AB'; await it.answer(); it.text.value = it.was; },
      'typed back while it was out': async (it) => { it.held(); it.text.value = 'A'; await it.enter(); it.text.value = it.was; await it.answer(); },
      'put back with Escape while it was out': async (it) => { it.held(); it.text.value = 'A'; await it.enter(); it.p.key(it.text, 'Escape'); assert.strictEqual(it.text.value, it.was); await it.answer(); },
      'refused, then changed on another device': async (it) => {
        it.p.holds.push((c) => isPut(c) && (Promise.resolve().then(() => c.answer({ error: 'not that' }, 400)), true));
        it.text.value = 'A';
        await it.enter();
        it.p.holds.length = 0;
        assert.strictEqual(it.text.value, 'A');
        it.saved.categories.social = { extraction: 'the phone' };
        await returned(it.p);
        assert.strictEqual(it.text.value, 'A', 'what was not saved stays in the box');
        it.text.value = it.was;
      },
    };
    for (const [name, order] of Object.entries(ORDERS)) for (const ends of ['leaving', 'a level picked']) {
      const it = await opened();
      await order(it);
      if (ends === 'a level picked') { pick(it.p, it.level, 'low'); await settle(); await settle(); }
      await it.leave();
      assert.deepStrictEqual([it.text.value, it.saved.categories.social], [it.was, { ...(ends === 'a level picked' && { importance: 'low' }), extraction: it.was }], `${name}, ${ends}`);
      it.p.leave();
    }
  });

  await test("a kind of screen's instruction opens from its row, is saved once, survives a refusal, and goes back to the default with the focus kept in the row", async () => {
    const { answers, saved } = visionJournal();
    const p = await boot(env, '/app/settings/#vision', { answers });
    const row = kindRow(p, 'social');
    const name = row.querySelector('.vision-kind-name');
    const text = row.querySelector('.vision-kind-text');
    const reset = row.querySelector('.vision-kind-reset');
    assert.ok(!text.checkVisibility() && name.getAttribute('aria-expanded') === 'false');
    p.press(name);
    assert.ok(text.checkVisibility() && name.getAttribute('aria-expanded') === 'true');
    assert.strictEqual(text.value, 'read each new thread', 'the default is there to edit');
    assert.ok(!reset.checkVisibility(), 'nothing to put back yet');
    // Leaving it as it was saves nothing.
    p.doc.dispatch(text, { type: 'blur', bubbles: false });
    await settle();
    assert.strictEqual(kindSends(p).length, 0);

    p.holds.push((c) => {
      if (c.method !== 'PUT' || c.url !== '/app/settings/api/vision') return false;
      Promise.resolve().then(() => c.answer({ error: 'not that' }, 400));
      return true;
    });
    text.focus();
    text.value = 'read replies to me';
    p.key(text, 'Enter');
    await settle();
    assert.strictEqual(text.value, 'read replies to me', 'words that were not saved stay in the box');
    p.holds.length = 0;
    p.key(text, 'Enter');
    p.doc.dispatch(text, { type: 'blur', bubbles: false });
    await settle();
    assert.strictEqual(kindSends(p).length, 2, 'the refused try and one save');
    assert.deepStrictEqual(saved.categories.social, { extraction: 'read replies to me' });

    assert.ok(reset.checkVisibility());
    reset.focus();
    p.press(reset);
    await settle();
    assert.ok(!('social' in saved.categories));
    assert.strictEqual(text.value, 'read each new thread');
    assert.ok(p.doc.activeElement === name, `focus stays in the row: ${focusOn(p)}`);
    p.leave();
  });

  await test("two choices on a kind of screen are sent in order, and the first one's answer doesn't undo the second", async () => {
    const { answers, saved } = visionJournal();
    const p = await boot(env, '/app/settings/#vision', { answers });
    const level = kindRow(p, 'social').querySelector('.vision-kind-level');
    const isWrite = (c) => c.method === 'PUT' && c.url === '/app/settings/api/vision';
    p.holds.push(isWrite);
    pick(p, level, 'high');
    await settle();
    pick(p, level, 'low');
    await settle();
    const first = p.held().filter(isWrite);
    assert.strictEqual(first.length, 1, 'the second waits for the first');
    p.holds.length = 0;
    first[0].answer(answers('/app/settings/api/vision', { body: first[0].body }));
    await flush();
    assert.strictEqual(level.value, 'low');
    await settle();
    assert.strictEqual(level.value, 'low');
    assert.deepStrictEqual(saved.categories.social, { importance: 'low' });
    p.leave();
  });

  await test('taking out something to leave out moves the focus to the next one, then to the box that adds one', async () => {
    const { answers, saved } = visionJournal();
    const p = await boot(env, '/app/settings/#vision', { answers });
    const remove = () => { const button = p.q('.redact-remove'); button.focus(); p.press(button); };
    remove();
    await settle();
    assert.deepStrictEqual(saved.redact, ['second rule']);
    assert.ok(p.doc.activeElement === p.q('.redact-text'), `the next one: ${focusOn(p)}`);
    remove();
    await settle();
    assert.deepStrictEqual(saved.redact, []);
    assert.strictEqual(focusOn(p), 'INPUT#redactAddInput');
    p.leave();
  });

  // ---- changes whose reply is lost

  // A journal that keeps what it's sent, and counts it. `mode` is what becomes
  // of the reply to each change until it's set back to null.
  async function keptPage(address, change = () => {}, place = null, before = () => {}) {
    const clone = (value) => JSON.parse(JSON.stringify(value));
    const base = journal();
    const kept = {
      config: base('/app/settings/api/config'),
      storage: { ...base('/app/settings/api/storage/config'), streams: [{ name: 'field' }, { name: 'desk' }] },
      vision: visionJournal().answers('/app/settings/api/vision'),
      local: { ...LOCAL },
      pin: { enabled: true, revision: 'rev1', timeout_seconds: 300 },
      ...KEPT_MORE(),
    };
    change(kept);
    const journalAt = { mode: null, commits: [], sent: [], late: [], kept, commit: (call) => commit(call) };
    const read = (path) => {
      if (path === '/app/settings/api/config') return kept.config;
      if (path === '/app/settings/api/storage/config') return kept.storage;
      if (path === '/app/settings/api/vision') return kept.vision;
      if (path === '/app/settings/api/local-access') return kept.local;
      if (path === '/api/dashboard-lock') return kept.pin;
      if (path === '/app/settings/api/journal-language') return { options: [{ tag: 'en-US', name: 'English' }, { tag: 'my', name: 'my', portal_language: 'my' }], selected: kept.config.identity.language || 'en-US', region: { device: 'US', automatic: 0, selected: kept.config.identity.region, days: { US: 0, EG: 6 } } };
      return readMore(kept, path);
    };
    const commit = (call) => {
      const path = call.url;
      const sent = call.body ? JSON.parse(call.body) : {};
      journalAt.commits.push(`${call.method} ${path}`);
      if (path === '/app/settings/api/config') {
        const section = (kept.config[sent.section] ??= {});
        for (const [key, value] of Object.entries(sent.data)) {
          const nested = value && typeof value === 'object' && !Array.isArray(value) && key !== 'pronouns';
          section[key] = nested ? { ...section[key], ...value } : value;
        }
        return { success: true, config: kept.config, key_validation: {} };
      }
      if (path === '/app/settings/api/storage') {
        const { per_stream_change: change, journal_logs: logs, ...rest } = sent;
        if (logs) Object.assign(kept.storage.retention.journal_logs, logs);
        Object.assign(kept.storage.retention, rest);
        // Made to the streams it names, in the rules the journal has.
        const rules = { ...kept.storage.retention.per_stream };
        for (const [name, rule] of Object.entries(change || {})) {
          if (rule === null) delete rules[name];
          else rules[name] = { ...rules[name], ...rule };
        }
        if (change) kept.storage.retention.per_stream = rules;
        if (change) return { success: true, retention: kept.storage.retention, per_stream_change_applied: true };
        if (sent.empty_audio) kept.storage.retention.keep_empty_audio = sent.empty_audio === 'keep';
        return { success: true, retention: kept.storage.retention };
      }
      if (path === '/app/settings/api/storage/maintenance-time') {
        kept.storage.maintenance_time = sent.maintenance_time;
        return { maintenance_time: sent.maintenance_time };
      }
      if (path === '/app/settings/api/vision') {
        kept.vision.redact = ruleChanged(kept.vision.redact, sent);
        if (sent.max_extractions) kept.vision.max_extractions = sent.max_extractions;
        kindsChanged(kept.vision.categories, sent);
        return kept.vision;
      }
      if (path === '/app/settings/api/local-access') {
        kept.local.open = sent.open;
        return kept.local;
      }
      if (path.startsWith('/api/dashboard-lock/')) {
        kept.pin = { ...kept.pin, revision: `rev${journalAt.commits.length + 1}`, enabled: !path.endsWith('/disable'), timeout_seconds: sent.timeout_seconds || kept.pin.timeout_seconds };
        return kept.pin;
      }
      return commitMore(kept, call, sent);
    };
    const answers = (url, opts) => {
      const u = new URL(url, ORIGIN);
      const found = read(u.pathname);
      return found === undefined ? base(url, opts) : clone(found);
    };
    const p = await boot(env, address, { answers, place, before: (page) => {
      // A facet that isn't there is answered as that from the first read on.
      page.holds.push((call) => {
        const [, name] = call.method === 'GET' && call.url.match(/^\/app\/settings\/api\/facet\/([^/]+)$/) || [];
        if (!name || kept.facets.some((facet) => facet.name === name)) return false;
        Promise.resolve().then(() => call.answer({ error: 'gone', reason_code: 'facet_not_found' }, 404));
        return true;
      });
      before(page);
    } });
    p.window.solDashboardLock = {
      changes: [],
      // How often it was told to read the policy, and ask for the PIN.
      asks: 0,
      changed(policy) { this.changes.push(policy.revision); },
      refresh() { this.asks += 1; },
      beforeNavigation: async () => 'open',
      sameJournal: async () => 'same',
      beginSettingsWrite: () => ({ signal: new AbortController().signal, finish() {} }),
    };
    p.holds.push((call) => {
      if (call.method === 'GET') return false;
      // What a delete would remove, asked for: it changes nothing.
      if (call.body && JSON.parse(call.body).dry_run) {
        Promise.resolve().then(() => call.answer(pruned(true, kept.logs)));
        return true;
      }
      const { mode } = journalAt;
      journalAt.sent.push(call);
      const reply = mode === null || mode === 'held' || mode === 'twice' || mode.startsWith('commit') ? clone(commit(call)) : null;
      if (mode === 'late') journalAt.late.push(() => call.answer(clone(commit(call))));
      if (mode === 'held') journalAt.late.push(() => call.answer(reply));
      if (mode === 'late' || mode === 'held') return true;
      Promise.resolve().then(() => {
        if (mode === null) call.answer(reply);
        else if (mode === 'commit-500') call.answer({ error: 'boom' }, 500);
        else if (mode === 'commit-history') {
          const patch = JSON.parse(call.body);
          const fields = Object.keys(patch.data || patch).filter(key => key !== 'expected_id');
          call.answer({ ...historyFailure, saved_fields: fields, history_unconfirmed: fields }, 500);
        }
        else if (mode === 'commit-cut') { call.cut = true; call.answer(reply); }
        else if (mode === 'twice') call.answer({ error: 'the second copy finds it made', reason_code: 'second_copy' }, 409);
        else if (mode === 'busy') call.answer({ error: 'the first copy is still in it', reason: 'busy', reason_code: 'journal_busy' }, 409);
        else if (mode === 'refuse') call.answer(...(journalAt.refusal || [{ error: 'the journal says why', reason_code: 'invalid_config_value' }, 400]));
        else if (mode === 'revoked') call.answer({ error: 'access ended', reason_code: 'pl_revoked' }, 403);
        else call.fail(new TypeError('Failed to fetch'));
      });
      return true;
    });
    p.journal = journalAt;
    p.unsettled = (state) => p.window.SolWrites.unsettledText(state);
    p.said = () => `${p.main.textContent} ${JSON.stringify(p.notices)}`;
    return p;
  }

  // Here because a snapshot of the heap grows with every case before it.
  await test('no PIN stays in memory once its change has gone, or once a lock has come before it', async () => {
    const digits = (from) => Array.from({ length: 18 }, (_, i) => (i * 7 + from) % 10).join('');
    const change = async (p, pin) => {
      p.journal.mode = 'none';
      p.press(p.byId('pinChange'));
      p.byId('pinCurrent').value = '1';
      for (const id of ['pinNew', 'pinConfirm']) p.byId(id).value = pin;
      p.doc.dispatch(p.byId('pinEdit'), { type: 'submit' });
      await settle();
    };
    const gone = await keptPage('/app/settings/#lock');
    await change(gone, digits(1));
    assert.strictEqual(gone.byId('pinResult').textContent, gone.unsettled('unconfirmed'));
    gone.press(gone.byId('pinCancel'));

    const locked = await keptPage('/app/settings/#lock');
    let policy = null;
    locked.holds.unshift((call) => call.url === '/api/dashboard-lock' && Boolean(policy = call));
    await change(locked, digits(2));
    locked.window.solDashboardLock.covered = true;
    locked.window.fire({ type: 'sol-dashboard-locked' });
    policy.answer(locked.journal.kept.pin);
    await settle();
    assert.deepStrictEqual([gone.journal.sent.length, locked.journal.sent.length], [1, 0]);

    // The harness's own copies.
    for (const call of gone.calls) { call.body = null; delete call.opts?.body; }
    // Looked for as bytes, which a snapshot leaves out.
    const pins = [1, 2, 3].map((from) => Buffer.from(digits(from)));
    const kept = [digits(3)];
    const found = [false, false, false];
    global.gc();
    await settle();
    global.gc();
    let rest = '';
    for await (const part of require('v8').getHeapSnapshot()) {
      const now = Buffer.from(rest + part);
      pins.forEach((pin, i) => { found[i] ||= now.includes(pin); });
      rest = now.toString('latin1', now.length - 17);
    }
    assert.deepStrictEqual([found, kept.length], [[false, false, true], 1]);
    [gone, locked].forEach((p) => p.leave());
  });

  const typed = (p, id, text) => {
    const field = p.byId(id);
    field.focus();
    field.value = text;
    p.doc.dispatch(field, { type: 'input' });
    p.doc.dispatch(field, { type: 'change' });
  };
  const picked = (p, el, value) => { el.value = value; p.doc.dispatch(el, { type: 'change' }); };
  const waited = async (p) => { p.clock.advance(600); await settle(); };
  const ruleAt = (p, i) => ({ text: p.qa('.redact-text')[i], input: p.qa('.redact-input')[i], remove: p.qa('.redact-remove')[i] });
  // The rules that aren't in the list, with why.
  const unsavedRules = (p) => p.qa('.redact-unsaved').map((el) => [el.children[0].textContent, el.querySelector('.control-save-error')?.textContent ?? '']);
  const rulesKept = (p) => p.qa('.redact-text').map((el) => el.textContent);
  const lineOf = (p, id) => p.byId(id).textContent;
  const openSection = async (p, name) => {
    p.press(p.q(`.settings-nav-item[data-section="${name}"]`));
    await settle();
  };

  // Each change: where it's made, how, and what the page shows of it once the
  // journal has it. `same` is a value set, which may be sent again unasked.
  const CHANGES = {
    'a typed field': { at: '#profile', same: true, press: (p) => typed(p, 'field-name', 'a new name'), shows: (p) => p.q('.status-saved'), keeps: (p) => p.byId('field-name').value === 'a new name' },
    'the time zone': { at: '#profile', same: true, press: (p) => { typed(p, 'field-timezone', 'Europe/Paris'); p.press(p.byId('saveTimezoneBtn')); }, shows: (p) => lineOf(p, 'timezoneSavedReceipt').includes('Europe/Paris'), keeps: (p) => p.byId('field-timezone').value === 'Europe/Paris' },
    'the language': { at: '#profile', same: true, press: (p) => picked(p, p.byId('field-journal-language'), 'my'), shows: (p) => p.byId('journalLanguageSavedReceipt').textContent && p.byId('field-journal-language').value === 'my' },
    'pronouns': { at: '#profile', same: true, press: (p) => picked(p, p.byId('field-pronouns'), 'they/them/their/themselves'), shows: (p) => p.q('.status-saved') },
    'days to keep originals': { at: '#storage', same: true, press: (p) => typed(p, 'retentionDaysInput', '45'), shows: (p) => lineOf(p, 'retentionStatus').includes('45'), keeps: (p) => String(p.byId('retentionDaysInput').value) === '45' && !lineOf(p, 'retentionStatus').includes('45') },
    'originals after processing': { at: '#storage', same: true, press: (p) => tick(p, p.byId('retentionDontRetain')), shows: (p) => p.byId('retentionDontRetain').checked, keeps: (p) => !p.byId('retentionDontRetain').checked },
    'days to keep logs': { at: '#storage', same: true, press: (p) => typed(p, 'logRetentionDaysInput', '12'), shows: (p) => lineOf(p, 'logRetentionStatus').includes('12'), keeps: (p) => String(p.byId('logRetentionDaysInput').value) === '12' && !lineOf(p, 'logRetentionStatus').includes('12') },
    'one stream': { at: '#storage', same: true, press: (p) => picked(p, p.qa('.stream-override-select')[0], 'processed'), shows: (p) => p.qa('.stream-override-select')[0].value === 'processed', keeps: (p) => p.qa('.stream-override-select')[0].value === '' },
    'audio with no speech': { at: '#storage', same: true, press: (p) => tick(p, p.byId('emptyAudioKeep')), shows: (p) => p.byId('emptyAudioKeep').checked, keeps: (p) => !p.byId('emptyAudioKeep').checked },
    'the daily time': { at: '#storage', same: true, press: (p) => { p.byId('maintenanceTime').value = '04:35'; p.press(p.byId('applyMaintenanceTime')); }, shows: (p) => p.q('.status-saved'), keeps: (p) => p.byId('maintenanceTime').value === '04:35' },
    'local access': { at: '#localaccess', same: true, press: async (p) => { if (p.byId('localAccessConfirm').hidden) tick(p, p.byId('field-local-access-open')); await settle(); p.press(p.byId('localAccessConfirmYes')); }, shows: (p) => !p.byId('field-local-access-open').checked && lineOf(p, 'localAccessResult'), keeps: (p) => p.byId('field-local-access-open').checked },
    'the PIN': { at: '#lock', same: true, press: (p) => {
      if (p.byId('pinEdit').hidden) p.press(p.byId('pinChange'));
      for (const [id, value] of [['pinCurrent', '1'], ['pinNew', '22'], ['pinConfirm', '22']]) p.byId(id).value = value;
      p.doc.dispatch(p.byId('pinEdit'), { type: 'submit' });
    }, shows: (p) => p.byId('pinEdit').hidden && p.window.solDashboardLock.changes.length + p.window.solDashboardLock.asks === 1, keeps: (p) => !p.byId('pinEdit').hidden && p.byId('pinNew').value === '22' },
    'when the PIN is asked for': { at: '#lock', same: true, press: (p) => picked(p, p.byId('pinDelay'), '60'), shows: (p) => p.window.solDashboardLock.changes.length + p.window.solDashboardLock.asks === 1, keeps: (p) => p.byId('pinDelay').value === '300' },
    'a kind of screen': { at: '#vision', same: true, press: (p) => picked(p, kindRow(p, 'social').querySelector('.vision-kind-level'), 'low'), shows: (p) => kindRow(p, 'social').dataset.importance === 'low', keeps: (p) => kindRow(p, 'social').querySelector('.vision-kind-level').value === 'normal' },
    'the most to read': { at: '#vision', same: true, press: (p) => typed(p, 'field-max-extractions', '33'), shows: (p) => p.q('.status-saved'), keeps: (p) => p.byId('field-max-extractions').value === '33' },
    'a rule added': { at: '#vision', same: true, press: (p) => { p.byId('redactAddInput').value = 'third rule'; p.press(p.byId('redactAddBtn')); }, shows: (p) => p.qa('.redact-text').length === 3 && p.byId('redactAddInput').value === '' && !unsavedRules(p).length, keeps: (p) => unsavedRules(p).map(([rule]) => rule).join() === 'third rule' },
    'a rule changed': { at: '#vision', same: true, press: (p) => {
      const { text, input } = ruleAt(p, 0);
      if (input.style.display !== 'block') p.press(text);
      input.value = 'another rule';
      p.key(input, 'Enter');
      p.doc.dispatch(input, { type: 'blur', bubbles: false });
    }, shows: (p) => ruleAt(p, 0).text.textContent === 'another rule' && !unsavedRules(p).length, keeps: (p) => ruleAt(p, 0).text.textContent === 'first rule' && unsavedRules(p).map(([rule]) => rule).join() === 'another rule' },
    'a rule taken out': { at: '#vision', same: true, press: (p) => p.press(ruleAt(p, 0).remove), shows: (p) => p.qa('.redact-text').length === 1, keeps: (p) => p.qa('.redact-text').length === 2 },
    ...CHANGES_MORE({ tick, picked, typed, lineOf }),
  };

  for (const [name, change] of Object.entries(CHANGES)) {
    const make = async (p) => { await change.press(p); await settle(); await waited(p); };
    for (const mode of ['commit-500', 'commit-cut', 'commit-no-answer']) {
      await test(`${name}, ${mode}: shown as done, sent once`, async () => {
        const p = await keptPage(`/app/settings/${change.at}`, change.given);
        p.journal.mode = mode;
        await make(p);
        assert.strictEqual(p.journal.commits.length, 1);
        assert.strictEqual(p.journal.sent.length, 1);
        assert.ok(change.shows(p), 'the change shows');
        assert.ok(!p.said().includes(p.unsettled('unconfirmed')) && !p.said().includes('boom'), 'and nothing says otherwise');
        p.leave();
      });
    }

    await test(`${name}, no answer and nothing kept: said to be unconfirmed, sent once, nothing left busy`, async () => {
      const p = await keptPage(`/app/settings/${change.at}`, change.given);
      const off = () => p.main.querySelectorAll('button, input, select').filter((el) => el.disabled && el.id).map((el) => el.id);
      const offBefore = off();
      p.journal.mode = 'none';
      await make(p);
      assert.strictEqual(p.journal.sent.length, 1);
      assert.deepStrictEqual(off().filter((id) => !offBefore.includes(id)), [], 'nothing is left off');
      assert.ok(p.said().includes(change.unsure ? change.unsure(p) : p.unsettled('unconfirmed')), 'it says so');
      assert.ok(!change.keeps || change.keeps(p), 'what was typed, or what the journal has, stands');
      assert.strictEqual(p.main.querySelectorAll('[aria-busy="true"]').length, 0, 'nothing is left busy');
      // Pressed again, a value goes again; anything else only on a yes.
      p.journal.mode = null;
      await make(p);
      assert.strictEqual(p.window.SolQuestion.asked, change.same ? 0 : 1);
      assert.strictEqual(p.journal.sent.length, change.same ? 2 : 1);
      if (change.same) assert.ok(change.shows(p), 'and shows');
      p.leave();
    });

    await test(`${name}, made after it was said to be unconfirmed: pressed again it is told as done, and so it is if it lands while that is asked`, async () => {
      for (const meanwhile of change.same ? [false] : [false, true]) {
        const p = await keptPage(`/app/settings/${change.at}`, change.given);
        const land = () => p.journal.commit(p.journal.sent[0]);
        const question = p.window.SolQuestion;
        p.journal.mode = 'none';
        await make(p);
        p.journal.mode = null;
        if (meanwhile) question.ask = async () => { question.asked += 1; land(); return true; };
        else land();
        await make(p);
        // Only what erases faces goes again: more can have come since.
        assert.deepStrictEqual([question.asked, p.journal.sent.length], [meanwhile ? 1 : 0, change.anew ? 2 : 1], String(meanwhile));
        assert.ok(change.shows(p), `it shows: ${meanwhile}`);
        assert.ok(!p.said().includes(change.unsure ? change.unsure(p) : p.unsettled('unconfirmed')), `and nothing says otherwise: ${meanwhile}`);
        p.leave();
      }
    });

    await test(`${name}, refused, or refused with access ended: the reason is shown`, async () => {
      for (const [mode, reason] of [['refuse', 'the journal says why'], ['revoked', 'access ended']]) {
        // It is only ever refused as busy, or as out already.
        if (mode === 'refuse' && change.refusal === null) continue;
        const p = await keptPage(`/app/settings/${change.at}`, change.given);
        p.journal.mode = mode;
        p.journal.refusal = change.refusal;
        await make(p);
        assert.ok(p.said().includes(change.reason ? change.reason(p, mode) : reason), `${mode}: said`);
        assert.ok(!p.said().includes(p.unsettled('unconfirmed')));
        assert.strictEqual(p.main.querySelectorAll('[aria-busy="true"]').length, 0, 'nothing is left busy');
        assert.strictEqual(p.reads('/api/shell').length, mode === 'revoked' ? 1 : 0, 'ended access is asked about');
        p.leave();
      }
    });
  }

  const historyFailure = {
    error: 'saved with a history problem', reason_code: 'settings_operation_failed',
    detail: 'No space left on device (os error 28)', saved_fields: ['name'], history_unconfirmed: ['name'],
  };
  const checkHistory = p => {
    const blocks = p.qa('[data-save-history]');
    assert.strictEqual(blocks.length, 1, 'one warning for the edit');
    assert.strictEqual(blocks[0].querySelector('details').holds[0].message, historyFailure.detail);
    assert.strictEqual(blocks[0].querySelector('.backup-way-out-help').asks.help.message, historyFailure.detail);
  };
  for (const name of ['a typed field', 'faces', 'the transcriber', "a facet's name", "a facet's mute"]) {
    await test(name + ': a saved value and a failed history write are both shown', async () => {
      const change = CHANGES[name];
      const p = await keptPage('/app/settings/' + change.at, change.given);
      p.journal.mode = 'commit-history';
      await change.press(p);
      await settle();
      await waited(p);
      assert.ok(change.shows(p), name);
      assert.strictEqual(p.journal.sent.length, 1);
      checkHistory(p);
      p.leave();
    });
  }

  await test('a confirmed country change leaves the history warning and help visible', async () => {
    const p = await keptPage('/app/settings/#profile');
    p.journal.mode = 'commit-history';
    picked(p, p.byId('field-region'), 'EG');
    p.press(p.byId('saveRegionBtn'));
    await settle();
    await waited(p);
    assert.strictEqual(p.journal.kept.config.identity.region, 'EG');
    assert.strictEqual(p.byId('regionWeekStart').textContent, p.window.JournalI18n.render('journal.window.settings.region.reload'));
    checkHistory(p);
    assert.deepStrictEqual(p.loads, []);
    p.leave();
  });

  // ---- text that saves itself, and what comes after it

  const sentNames = (p) => p.journal.sent.map((call) => JSON.parse(call.body).data?.name);
  const nameOut = async (p) => {
    p.journal.mode = 'late';
    typed(p, 'field-name', 'first');
    await waited(p);
    assert.deepStrictEqual(sentNames(p), ['first']);
    typed(p, 'field-name', 'first and more');
  };

  await test('a history warning belongs to the facet that was edited, even after leaving', async () => {
    const from = '/app/settings/' + CHANGES["a facet's name"].at;
    for (const late of [false, true]) {
      const p = await keptPage(from);
      p.journal.mode = late ? 'held' : 'commit-history';
      p.press(p.byId('facetMuteAction'));
      await settle();
      if (!late) checkHistory(p);
      p.window.solRouter.navigate('/app/settings/facets/home');
      await settle();
      if (late) {
        p.journal.sent[0].answer({ ...historyFailure, saved_fields: ['muted'], history_unconfirmed: ['muted'] }, 500);
        await settle();
        assert.strictEqual(p.notices.length, 1, JSON.stringify(p.notices));
        assert.ok(p.notices[0].action.startsWith(from));
        assert.strictEqual(p.notices[0].message, historyFailure.detail);
      }
      assert.strictEqual(p.byId('facetTitleDisplay').textContent, 'Home');
      assert.ok(!p.q('[data-save-history]'));
      p.leave();
    }
  });

  await test('typing a new time zone before the queued save goes leaves it unsaved', async () => {
    const p = await keptPage('/app/settings/#profile');
    p.journal.mode = 'commit-history';
    CHANGES['the time zone'].press(p);
    typed(p, 'field-timezone', 'Asia/Tokyo');
    assert.strictEqual(p.journal.sent.length, 0);
    await waited(p);
    assert.strictEqual(p.journal.kept.config.identity.timezone, 'Europe/Paris');
    assert.strictEqual(p.byId('field-timezone').value, 'Asia/Tokyo');
    checkHistory(p);
    assert.strictEqual(p.q('[data-save-history] p').textContent,
      p.window.JournalI18n.render('journal.window.settings.logs.response.earlier'));
    p.leave();
  });

  await test('the log error arrives after readback confirmed the edit and typing continued', async () => {
    const p = await keptPage('/app/settings/#profile');
    p.journal.mode = 'held';
    typed(p, 'field-name', 'first');
    await waited(p);
    p.clock.advance(31000);
    await settle();
    assert.ok(p.q('.status-saved'));
    assert.ok(!p.q('[data-save-history]'));
    typed(p, 'field-name', 'new words');
    p.journal.sent[0].answer(historyFailure, 500);
    await settle();
    checkHistory(p);
    assert.strictEqual(p.byId('field-name').value, 'new words');
    assert.strictEqual(p.journal.sent.length, 1);
    const earlier = p.window.JournalI18n.render('journal.window.settings.logs.response.earlier');
    assert.strictEqual(p.q('[data-save-history] p').textContent, earlier);
    p.journal.mode = 'refuse';
    await waited(p);
    assert.strictEqual(p.journal.sent.length, 2);
    assert.ok(p.said().includes('the journal says why'));
    assert.strictEqual(p.q('[data-save-history] p').textContent, earlier);
    p.leave();
  });

  await test('an early copy sent on leaving can report a history problem independently', async () => {
    const p = await keptPage('/app/settings/#profile');
    await nameOut(p);
    p.journal.mode = 'commit-history';
    p.window.fire({ type: 'pagehide', persisted: true });
    await settle();
    p.journal.mode = null;
    p.journal.late[0]();
    await settle();
    checkHistory(p);
    assert.deepStrictEqual(sentNames(p), ['first', 'first and more', 'first and more']);
    p.leave();
  });

  await test('text typed while a save is out goes once that one is answered, also after leaving, and the journal ends with it', async () => {
    for (const leave of ['stays', 'typing', 'waiting']) {
      const p = await keptPage('/app/settings/#profile');
      await nameOut(p);
      if (leave !== 'typing') await waited(p);
      if (leave !== 'stays') p.leave();
      await settle();
      assert.deepStrictEqual(sentNames(p), ['first'], `${leave}: it waits its turn`);
      p.journal.mode = null;
      p.journal.late.forEach((answer) => answer());
      await settle();
      assert.deepStrictEqual(sentNames(p), ['first', 'first and more'], leave);
      assert.strictEqual(p.journal.kept.config.identity.name, 'first and more');
      assert.strictEqual(p.notices.length, 0);
      if (leave === 'stays') assert.strictEqual(p.byId('field-name').value, 'first and more');
    }
  });

  await test('the owner who stays after all has the field as it was, and what they type on is saved, once', async () => {
    for (const going of ['beforeunload', 'hidden', 'sol-page-resting']) {
      for (const mode of [null, 'late']) {
        const why = `${going}, ${mode === null ? 'answered' : 'still out'}`;
        const p = await keptPage('/app/settings/#profile');
        p.journal.mode = mode;
        const field = p.byId('field-name');
        typeOn(p, field, 'one');
        GOING[going](p);
        await settle();
        shownAgain(p);
        assert.deepStrictEqual([p.doc.activeElement === field, field.value, !!field.disabled], [true, 'one', false], why);
        // Nothing typed since: another hide has nothing to send.
        GOING.hidden(p);
        shownAgain(p);
        await settle();
        assert.deepStrictEqual(sentNames(p), ['one'], `${why}: nothing new`);
        typeOn(p, field, 'one two');
        GOING.hidden(p);
        shownAgain(p);
        await settle();
        assert.deepStrictEqual(sentNames(p), ['one', 'one two'], why);
        typeOn(p, field, 'one two three');
        leaveField(p, field);
        GOING.beforeunload(p);
        GOING.pagehide(p);
        assert.deepStrictEqual(sentNames(p), ['one', 'one two', 'one two three'], `${why}: the last words go as the page does`);
        p.journal.mode = null;
        p.journal.late.splice(0).forEach((answer) => answer());
        p.clock.advance(1000);
        await settle();
        assert.strictEqual(p.journal.kept.config.identity.name, 'one two three', why);
        assert.strictEqual(field.value, 'one two three', why);
        assert.strictEqual(p.notices.length, 0, why);
        // Answered each time, no value goes twice.
        if (mode === null) assert.strictEqual(p.journal.sent.length, 3, why);
        assert.strictEqual(p.window.listenerCount('beforeunload'), 0, `${why}: nothing left to send`);
      }
    }
  });

  await test('"saved" is said only of the words that were: not of what is typed on, before the answer or after it', async () => {
    for (const going of ['beforeunload', 'hidden']) {
      for (const answered of ['after more is typed', 'before']) {
        const why = `${going}, answered ${answered}`;
        const p = await keptPage('/app/settings/#profile');
        const field = p.byId('field-name');
        const under = () => { const small = field.closest('.settings-field').querySelector('small'); return [small.classList.contains('status-saved'), small.textContent]; };
        const [, help] = under();
        p.journal.mode = answered === 'before' ? null : 'late';
        typeOn(p, field, 'one');
        GOING[going](p);
        await settle();
        shownAgain(p);
        if (answered === 'before') assert.strictEqual(under()[0], true, `${why}: the first words are saved`);
        typeOn(p, field, 'one two');
        assert.strictEqual(under()[0], false, `${why}: more is typed`);
        p.journal.mode = null;
        p.journal.late.splice(0).forEach((answer) => answer());
        await settle();
        assert.deepStrictEqual(under(), [false, help], `${why}: the first answer says nothing of them`);
        leaveField(p, field);
        p.clock.advance(600);
        await settle();
        assert.strictEqual(p.journal.kept.config.identity.name, 'one two', why);
        assert.strictEqual(under()[0], true, `${why}: now they are`);
      }
    }
  });

  await test('as the page goes, or settings is left for another view, nothing is sent to a journal the page can\'t vouch for, and what went before stays the only one', async () => {
    const unsure = (p) => Object.assign(p.window.solDashboardLock, { proven: false, sameForChange: async () => 'no' });
    for (const still of [true, false]) {
      for (const [going, go] of [...Object.entries(GOING), ['another view', (p) => p.leave()]]) {
        const why = `${going}, ${still ? 'still in the field' : 'left'}`;
        const words = (p) => { const field = p.byId('field-name'); typeOn(p, field, 'one'); if (!still) leaveField(p, field); };
        const p = await keptPage('/app/settings/#profile');
        words(p);
        unsure(p);
        go(p);
        await settle();
        p.clock.advance(1000);
        await settle();
        assert.deepStrictEqual(sentNames(p), [], `${why}: the connection broke before`);
        // As Chromium and Firefox do it: sure of its journal at `beforeunload`, and not after.
        const q = await keptPage('/app/settings/#profile');
        words(q);
        GOING.beforeunload(q);
        unsure(q);
        go(q);
        await settle();
        q.clock.advance(1000);
        await settle();
        assert.deepStrictEqual(sentNames(q), ['one'], `${why}: the connection ends as the page goes`);
      }
    }
  });

  await test('words still in the field that nothing vouches for go once, however often the page is hidden after', async () => {
    const p = await keptPage('/app/settings/#profile');
    p.journal.mode = 'none';
    typeOn(p, p.byId('field-name'), 'one');
    for (let i = 0; i < 3; i += 1) {
      GOING.hidden(p);
      shownAgain(p);
      p.clock.advance(20000);
      await settle();
    }
    assert.deepStrictEqual(p.journal.sent.map((call) => JSON.parse(call.body).data), [{ name: 'one' }]);
  });

  await test('the page going, or hidden, while a save is out sends the newest text at once with keepalive, and again in its turn if the page stays', async () => {
    for (const going of ['pagehide', 'hidden', 'sol-page-resting']) {
      for (const typing of [true, false]) {
        const p = await keptPage('/app/settings/#profile');
        await nameOut(p);
        if (!typing) await waited(p);
        const resumes = [];
        const { apiJson } = p.window;
        p.window.apiJson = (url, options) => { if (options?.method === 'PUT') resumes.push(!!options.resumes); return apiJson(url, options); };
        if (going === 'hidden') { p.doc.visibilityState = 'hidden'; p.doc.fire({ type: 'visibilitychange' }); } else p.window.fire({ type: going, persisted: true });
        assert.deepStrictEqual(sentNames(p), ['first', 'first and more'], going);
        assert.strictEqual(p.journal.sent[1].keepalive, true);
        p.window.fire({ type: 'pagehide', persisted: true });
        assert.strictEqual(p.journal.sent.length, 2, 'once');
        p.journal.mode = null;
        // The first one lands last.
        p.journal.late.reverse().forEach((answer) => answer());
        await settle();
        assert.strictEqual(p.journal.kept.config.identity.name, 'first and more');
        // Saved on the way out already, so nothing is told when this one can't go.
        assert.deepStrictEqual(resumes, [false, true], `${going}, ${typing ? 'typing' : 'waiting'}`);
        p.leave();
      }
    }
  });

  await test('sent on the way out, an older value lands over it and the last send fails: only what the journal holds is told as saved', async () => {
    const LAST = {
      // The page can't tell whose journal answers, so the last one never goes.
      stopped: (p) => Object.assign(p.window.solDashboardLock, { proven: false, sameForChange: async () => 'no' }),
      lost: (p) => { p.journal.mode = 'none'; },
    };
    for (const [how, last] of Object.entries(LAST)) {
      for (const order of ['the older lands last', 'the newest lands last']) {
        for (const reads of [true, false]) {
          for (const left of [false, true]) {
            const why = [how, order, reads ? 'read' : 'no read', left ? 'left' : 'stays'].join(', ');
            const p = await keptPage('/app/settings/#profile');
            await nameOut(p);
            p.window.fire({ type: 'pagehide', persisted: true });
            assert.deepStrictEqual(sentNames(p), ['first', 'first and more'], why);
            if (left) p.leave();
            const [first, direct] = p.journal.late;
            last(p);
            if (!reads) {
              p.holds.unshift((call) => {
                if (call.method !== 'GET' || call.url !== '/app/settings/api/config') return false;
                Promise.resolve().then(() => call.answer({ error: 'no' }, 404));
                return true;
              });
            }
            // The first save's answer comes last, in both orders.
            if (order === 'the older lands last') { direct(); await settle(); first(); } else { first(); direct(); }
            await settle();
            await waited(p);
            const kept = order === 'the older lands last' ? 'first' : 'first and more';
            assert.strictEqual(p.journal.kept.config.identity.name, kept, why);
            const saved = reads && kept === 'first and more';
            assert.strictEqual(p.journal.sent.length, how === 'lost' ? 3 : 2, why);
            // Without a read nobody knows whether the older one landed over it.
            const state = how === 'lost' || !reads ? 'unconfirmed' : 'not_sent';
            if (left) {
              assert.deepStrictEqual(p.notices.map((notice) => notice.title), saved ? [] : [p.unsettled(state)], why);
              continue;
            }
            assert.strictEqual(p.said().includes(p.unsettled(state)), !saved, `${why}: ${saved ? 'nothing is told' : 'it is told'}`);
            assert.strictEqual(p.byId('field-name').value, 'first and more', `${why}: what was typed stays`);
            if (!saved) {
              // The same words go again from the field.
              if (!reads) p.holds.shift();
              Object.assign(p.window.solDashboardLock, { proven: true });
              p.journal.mode = null;
              p.byId('field-name').focus();
              leaveField(p, p.byId('field-name'));
              await waited(p);
              assert.strictEqual(p.journal.kept.config.identity.name, 'first and more', `${why}: and go again`);
            }
            p.leave();
          }
        }
      }
    }
  });

  await test('a field changed again while the journal is read for a value sent on the way out: the newer change stands, and only its end is told', async () => {
    for (const [name, id, first, second, newer, make] of [
      ['words', 'field-name', 'first', 'first and more', 'the newest', (p, value) => typed(p, 'field-name', value)],
      ['a choice', 'field-journal-language', 'my', 'en-US', 'my', (p, value) => picked(p, p.byId('field-journal-language'), value)],
    ]) {
      for (const ends of ['saved', 'refused']) {
        const why = `${name}, the newer is ${ends}`;
        const p = await keptPage('/app/settings/#profile');
        p.journal.mode = 'late';
        make(p, first); await waited(p);
        make(p, second);
        p.window.fire({ type: 'pagehide', persisted: true });
        assert.strictEqual(p.journal.sent.length, 2, why);
        Object.assign(p.window.solDashboardLock, { proven: false, sameForChange: async () => 'no' });
        let read = null;
        p.holds.unshift((call) => {
          if (read || call.method !== 'GET' || call.url !== '/app/settings/api/config') return false;
          read = call;
          return true;
        });
        const old = JSON.parse(JSON.stringify(p.journal.kept.config));
        const [older, direct] = p.journal.late;
        older(); direct();
        await settle();
        await waited(p);
        assert.ok(read, `${why}: the journal is read`);
        // The page is sure again, and the field changes before the read answers.
        Object.assign(p.window.solDashboardLock, { proven: true });
        p.journal.mode = ends === 'saved' ? null : 'refuse';
        make(p, newer); await waited(p);
        assert.strictEqual(p.journal.sent.length, 3, why);
        const shown = p.byId(id).value;
        const told = p.notices.length;
        const words = p.byId('section-profile').textContent;
        read.answer(old);
        await settle();
        await waited(p);
        assert.deepStrictEqual([p.byId(id).value, p.notices.length, p.byId('section-profile').textContent], [shown, told, words], `${why}: the older end changes nothing`);
        if (ends === 'saved') {
          assert.strictEqual(shown, newer, why);
          assert.ok(!p.said().includes(p.unsettled('not_sent')) && !p.said().includes(p.unsettled('unconfirmed')), why);
          // Nothing is left to send.
          p.byId(id).focus();
          leaveField(p, p.byId(id));
          await waited(p);
          assert.strictEqual(p.journal.sent.length, 3, `${why}: the page knows what the journal holds`);
        }
        p.leave();
      }
    }
  });

  await test('another field saved while the journal is read for this one: put back to what it was, it is a change and goes', async () => {
    // The read is for a value sent on the way out, or for a save whose answer was lost.
    for (const why of ['sent on the way out', 'its answer lost']) {
      const p = await keptPage('/app/settings/#profile');
      const before = p.byId('field-preferred').value;
      let read = null;
      const hold = (call) => {
        if (read || call.method !== 'GET' || call.url !== '/app/settings/api/config') return false;
        read = call;
        return true;
      };
      if (why === 'sent on the way out') {
        await nameOut(p);
        p.window.fire({ type: 'pagehide', persisted: true });
        Object.assign(p.window.solDashboardLock, { proven: false, sameForChange: async () => 'no' });
        p.holds.unshift(hold);
        p.journal.late.forEach((answer) => answer());
      } else {
        p.holds.unshift(hold);
        p.journal.mode = 'commit-cut';
        typed(p, 'field-name', 'first and more');
      }
      await settle();
      await waited(p);
      assert.ok(read, `${why}: the journal is read`);
      const old = JSON.parse(JSON.stringify(p.journal.kept.config));
      assert.strictEqual(old.identity.name, 'first and more', why);
      Object.assign(p.window.solDashboardLock, { proven: true });
      p.journal.mode = null;
      typed(p, 'field-preferred', 'lab');
      await waited(p);
      assert.strictEqual(p.journal.kept.config.identity.preferred, 'lab', why);
      read.answer(old);
      await settle();
      await waited(p);
      typed(p, 'field-preferred', before);
      await waited(p);
      assert.strictEqual(p.journal.kept.config.identity.preferred, before, why);
      // The one that was read for is known, and isn't sent again.
      const sent = p.journal.sent.length;
      p.byId('field-name').focus();
      leaveField(p, p.byId('field-name'));
      await waited(p);
      assert.strictEqual(p.journal.sent.length, sent, why);
      p.leave();
    }
  });

  await test('a save that ends badly after leaving is told in a notice, with the way back', async () => {
    const p = await keptPage('/app/settings/#profile');
    p.journal.mode = 'none';
    typed(p, 'field-name', 'a new name');
    p.leave();
    await settle();
    await waited(p);
    assert.strictEqual(p.notices.length, 1);
    assert.deepStrictEqual([p.notices[0].title, p.notices[0].action], [p.unsettled('unconfirmed'), '/app/settings/#profile']);
  });

  await test("a name nothing vouches for stays typed, and the next blur sends it; what was there before can be put back too", async () => {
    for (const next of ['a new name', 'owner']) {
      const p = await keptPage('/app/settings/#profile');
      p.window.SolQuestion.yes = true;
      p.journal.mode = 'none';
      typed(p, 'field-name', 'a new name');
      await waited(p);
      p.journal.mode = null;
      p.byId('field-name').value = next;
      leaveField(p, p.byId('field-name'));
      await waited(p);
      assert.deepStrictEqual(sentNames(p), ['a new name', next]);
      assert.strictEqual(p.byId('field-name').value, next);
      p.leave();
    }
  });

  await test('a value put back while its change is out is a change of its own', async () => {
    const p = await keptPage('/app/settings/#profile');
    p.journal.mode = 'late';
    typed(p, 'field-name', 'first');
    await waited(p);
    typed(p, 'field-name', 'owner');
    await waited(p);
    p.journal.mode = null;
    p.journal.late.forEach((answer) => answer());
    await settle();
    assert.strictEqual(p.journal.kept.config.identity.name, 'owner');
    p.leave();
  });

  await test('an answer that comes after all is drawn as saved', async () => {
    const p = await keptPage('/app/settings/#profile');
    p.journal.mode = 'late';
    typed(p, 'field-name', 'first');
    await waited(p);
    for (let i = 0; i < 4; i += 1) { p.clock.advance(31000); await settle(); }
    assert.ok(p.said().includes(p.unsettled('unconfirmed')));
    p.journal.late.forEach((answer) => answer());
    await settle();
    assert.ok(p.q('.status-saved') && !p.said().includes(p.unsettled('unconfirmed')));
    p.leave();
  });

  await test('a language picked just before leaving, over one still out, is saved and used', async () => {
    const p = await keptPage('/app/settings/#profile');
    const used = [];
    p.window.solstoneOutside = { setPortalLanguage: (tag) => used.push(tag) };
    p.journal.mode = 'late';
    picked(p, p.byId('field-journal-language'), 'my');
    await waited(p);
    picked(p, p.byId('field-journal-language'), 'en-US');
    p.leave();
    p.journal.mode = null;
    p.journal.late.forEach((answer) => answer());
    await settle();
    assert.strictEqual(p.journal.kept.config.identity.language, 'en-US');
    assert.strictEqual(used.at(-1), null);
  });

  await test('days typed go as one save, the newest, and the line says what the journal does until then', async () => {
    for (const [id, line, of] of [['retentionDaysInput', 'retentionStatus', (r) => r.raw_media_days], ['logRetentionDaysInput', 'logRetentionStatus', (r) => r.journal_logs.days]]) {
      const p = await keptPage('/app/settings/#storage');
      const before = lineOf(p, line);
      for (const text of ['1', '12', '123']) { p.byId(id).value = text; p.doc.dispatch(p.byId(id), { type: 'input' }); }
      await settle();
      assert.deepStrictEqual([p.journal.sent.length, lineOf(p, line)], [0, before]);
      await waited(p);
      assert.deepStrictEqual([p.journal.sent.length, of(p.journal.kept.storage.retention)], [1, 123]);
      assert.ok(lineOf(p, line).includes('123'));
      // Typed and left before it was sent.
      p.byId(id).value = '45';
      p.doc.dispatch(p.byId(id), { type: 'input' });
      p.leave();
      await settle();
      assert.strictEqual(of(p.journal.kept.storage.retention), 45);
    }
  });

  await test('days to keep logs, typed at an owner\'s speed: a save on the way isn\'t put back in the box', async () => {
    const p = await keptPage('/app/settings/#storage');
    const box = p.byId('logRetentionDaysInput');
    const type = (text) => { box.value = text; p.doc.dispatch(box, { type: 'input' }); };
    type('3');
    type('');
    await waited(p);
    assert.strictEqual(p.journal.kept.storage.retention.journal_logs.days, 3);
    for (const key of '60') type(`${box.value}${key}`);
    await waited(p);
    assert.deepStrictEqual([String(box.value), p.journal.kept.storage.retention.journal_logs.days], ['60', 60]);
    p.leave();
  });

  await test("taking out a stream's override is told by its being gone, not by what is left of the list", async () => {
    const p = await keptPage('/app/settings/#storage', (kept) => { kept.storage.retention.per_stream = { field: { raw_media: 'processed', raw_media_days: null } }; });
    p.journal.mode = 'none';
    picked(p, p.qa('.stream-override-select')[0], '');
    await settle();
    assert.ok(p.said().includes(p.unsettled('unconfirmed')));
    assert.strictEqual(p.qa('.stream-override-select')[0].value, 'processed');
    p.leave();
  });

  const levelOf = (p, kind = 'social') => kindRow(p, kind).querySelector('.vision-kind-level');
  const wordsOf = (p, kind = 'social') => kindRow(p, kind).querySelector('.vision-kind-text');
  const writes = async (p, words, kind = 'social') => {
    const text = wordsOf(p, kind);
    text.value = words;
    p.doc.dispatch(text, { type: 'input' });
    p.doc.dispatch(text, { type: 'blur', bubbles: false });
    await settle();
  };
  // What was sent, all of it: a change names what was changed and nothing else.
  const bodies = (p, url) => p.writes().filter((c) => c.url === `/app/settings/api/${url}`).map((c) => JSON.parse(c.body));
  const answered = async (p) => {
    p.journal.mode = null;
    for (let i = 0; i < 6; i += 1) { p.journal.late.splice(0).forEach((answer) => answer()); await settle(); }
  };

  const logDays = 'logRetentionDaysInput';
  const logSwitch = 'logRetentionEnabled';
  const switchLogs = (p, checked) => {
    const box = p.byId(logSwitch);
    box.checked = checked;
    p.doc.dispatch(box, { type: 'change' });
  };
  const logsShown = p => [p.byId(logSwitch).checked, String(p.byId(logDays).value), p.byId(logDays).disabled];

  await test('two storage windows edit separate log choices, even when the answer is lost', async () => {
    for (const mode of [null, 'commit-500']) for (const daysFirst of [true, false]) {
      const a = await keptPage('/app/settings/#storage');
      const b = await keptPage('/app/settings/#storage', kept => { kept.storage = a.journal.kept.storage; });
      b.journal.mode = mode;
      const days = p => typed(p, logDays, '73');
      const off = p => switchLogs(p, false);
      (daysFirst ? days : off)(a);
      await waited(a);
      (daysFirst ? off : days)(b);
      await waited(b);
      assert.deepStrictEqual([a, b].flatMap(p => bodies(p, 'storage').map(body => body.journal_logs)),
        daysFirst ? [{days: 73}, {enabled: false}] : [{enabled: false}, {days: 73}]);
      assert.deepStrictEqual(a.journal.kept.storage.retention.journal_logs, {enabled: false, days: 73});
      assert.deepStrictEqual(logsShown(b), [false, '73', true]);
      const line = lineOf(b, 'logRetentionStatus');
      switchLogs(b, true);
      await waited(b);
      assert.ok(lineOf(b, 'logRetentionStatus').includes('73') && !line.includes('73'));
      a.leave(); b.leave();
    }
  });

  await test('log days still being typed and a switch both survive a delayed answer', async () => {
    const p = await keptPage('/app/settings/#storage');
    p.journal.mode = 'held';
    typed(p, logDays, '3');
    await waited(p);
    typed(p, logDays, '60');
    switchLogs(p, false);
    await waited(p);
    p.journal.late.pop()();
    await settle();
    await answered(p);
    assert.deepStrictEqual(bodies(p, 'storage').map(body => body.journal_logs), [{days: 3}, {enabled: false}, {days: 60}]);
    assert.deepStrictEqual(logsShown(p), [false, '60', true]);
    assert.deepStrictEqual(p.journal.kept.storage.retention.journal_logs, {enabled: false, days: 60});
    p.leave();
  });

  await test('a blank or refused log draft survives a switch, and refused switches roll back', async () => {
    const p = await keptPage('/app/settings/#storage');
    typed(p, logDays, '');
    switchLogs(p, false);
    await settle();
    assert.deepStrictEqual(logsShown(p), [false, '', true]);
    switchLogs(p, true);
    await settle();
    p.journal.mode = 'refuse';
    typed(p, logDays, '92');
    await waited(p);
    p.journal.mode = null;
    switchLogs(p, false);
    await settle();
    assert.deepStrictEqual(logsShown(p), [false, '92', true]);
    assert.ok(p.q('#logRetentionField [data-control-save-error]'));
    p.journal.mode = 'refuse';
    switchLogs(p, true);
    await settle();
    assert.deepStrictEqual(logsShown(p), [false, '92', true]);
    assert.deepStrictEqual(p.journal.kept.storage.retention.journal_logs, {enabled: false, days: 30});
    p.journal.mode = null;
    switchLogs(p, true);
    await settle();
    assert.deepStrictEqual(logsShown(p), [true, '92', false]);
    assert.ok(p.q('#logRetentionField [data-control-save-error]'));
    p.leave();
  });

  await test('a refused log switch stays reported when the days finish saving', async () => {
    const p = await keptPage('/app/settings/#storage');
    typed(p, logDays, '60');
    p.journal.mode = 'refuse';
    switchLogs(p, false);
    await settle();
    p.journal.mode = null;
    await waited(p);
    assert.deepStrictEqual(logsShown(p), [true, '60', false]);
    assert.ok(p.q('#logRetentionField [data-control-save-error]'));
    p.leave();
  });

  await test('a log refresh shows the saved switch without wiping unfinished days', async () => {
    const p = await keptPage('/app/settings/#storage');
    typed(p, logDays, '');
    p.journal.kept.storage.retention.journal_logs = { enabled: false, days: 87 };
    await returned(p);
    assert.deepStrictEqual(logsShown(p), [false, '', true]);
    assert.ok(p.qa('#logRetentionDaysField .settings-preset-btn').every(button => button.disabled));
    switchLogs(p, true);
    await settle();
    assert.deepStrictEqual(logsShown(p), [true, '', false]);
    assert.ok(lineOf(p, 'logRetentionStatus').includes('87'));
    p.leave();
  });

  await test('an older log reply cannot reverse a switch already confirmed in the same page', async () => {
    const p = await keptPage('/app/settings/#storage');
    p.journal.mode = 'held';
    typed(p, logDays, '49');
    await waited(p);
    p.journal.mode = null;
    switchLogs(p, false);
    await settle();
    assert.deepStrictEqual(bodies(p, 'storage').at(-1), {journal_logs: {enabled: false}});
    assert.deepStrictEqual(logsShown(p), [false, '49', true]);
    await answered(p);
    assert.deepStrictEqual(logsShown(p), [false, '49', true]);
    assert.ok(!lineOf(p, 'logRetentionStatus').includes('49'));
    p.leave();
  });

  await test('a log switch changed elsewhere during the typing delay comes back with the next save', async () => {
    const p = await keptPage('/app/settings/#storage');
    p.journal.mode = 'held';
    typed(p, logDays, '3');
    await waited(p);
    p.journal.kept.storage.retention.journal_logs.enabled = false;
    typed(p, logDays, '60');
    await answered(p);
    await waited(p);
    assert.deepStrictEqual(logsShown(p), [false, '60', true]);
    assert.deepStrictEqual(p.journal.kept.storage.retention.journal_logs, {enabled: false, days: 60});
    p.leave();
  });

  await test('a cleared clue search stays empty when its reply arrives and the next search works', async () => {
    const p = await keptPage(`/app/settings/${CHANGES['a clue moved'].at}`);
    p.press(p.byId('facetCluesAddBtn'));
    await settle();
    const searches = [];
    p.holds.push(call => call.url.startsWith('/app/entities/api/journal?') && !!searches.push(call));
    const results = () => p.qa('#facetCluesAddResults button');
    for (const name of ['Dana', 'Cora']) {
      typed(p, 'facetCluesAddInput', name.slice(0, 2));
      await waited(p);
      const search = searches.shift();
      assert.ok(search);
      if (name === 'Dana') typed(p, 'facetCluesAddInput', '');
      search.answer({entities: [{name, entity_id: name.toLowerCase()}]});
      await settle();
      if (name === 'Dana') assert.deepStrictEqual([results().length, lineOf(p, 'facetCluesAddResults')], [0, '']);
      else assert.ok(results().length && lineOf(p, 'facetCluesAddResults').includes(name));
    }
    p.leave();
  });

  await test('two windows on a kind of screen: each saves the half that was changed in it, and leaves the other one', async () => {
    const both = { importance: 'low', extraction: 'my own words' };
    const changes = { words: (p) => writes(p, both.extraction), level: async (p) => { pick(p, levelOf(p), both.importance); await settle(); } };
    for (const [first, second] of [['words', 'level'], ['level', 'words']]) for (const mode of [null, 'commit-500']) {
      const a = await keptPage('/app/settings/#vision');
      const b = await keptPage('/app/settings/#vision', (kept) => { kept.vision = a.journal.kept.vision; });
      await changes[first](a);
      b.journal.mode = mode;
      await changes[second](b);
      await waited(b);
      assert.deepStrictEqual(a.journal.kept.vision.categories.social, both, `${first}, then ${second}`);
      assert.deepStrictEqual({ importance: levelOf(b).value, extraction: wordsOf(b).value }, both, 'and the second window shows both');
      assert.ok(!b.said().includes(b.unsettled('unconfirmed')));
      const sends = { words: { extraction: both.extraction }, level: { importance: both.importance } };
      assert.deepStrictEqual([a, b].map((p) => bodies(p, 'vision')), [first, second].map((half) => [{ category_change: { social: sends[half] } }]));
      [a, b].forEach((p) => p.leave());
    }
  });

  await test('one half of a kind of screen put back to its default leaves the half another window changed', async () => {
    for (const half of ['level', 'words']) {
      const a = await keptPage('/app/settings/#vision', (kept) => { kept.vision.categories.social = { importance: 'low', extraction: 'my own words' }; });
      const b = await keptPage('/app/settings/#vision', (kept) => { kept.vision = a.journal.kept.vision; });
      if (half === 'level') await writes(a, 'newer words');
      else { pick(a, levelOf(a), 'high'); await settle(); }
      if (half === 'level') { pick(b, levelOf(b), 'normal'); await settle(); }
      else await writes(b, '');
      assert.deepStrictEqual(a.journal.kept.vision.categories.social, half === 'level' ? { extraction: 'newer words' } : { importance: 'high' });
      assert.deepStrictEqual(bodies(b, 'vision'), [{ category_change: { social: half === 'level' ? { importance: null } : { extraction: null } } }]);
      [a, b].forEach((p) => p.leave());
    }
  });

  await test('a kind of screen put back to its default: what was chosen before it stays gone, and what is chosen after it stays', async () => {
    for (const after of ['level', 'words']) {
      const p = await keptPage('/app/settings/#vision', (kept) => { kept.vision.categories.social = { importance: 'high', extraction: 'old words' }; });
      p.journal.mode = 'late';
      if (after === 'level') await writes(p, 'typed before');
      else { pick(p, levelOf(p), 'low'); await settle(); }
      p.press(kindRow(p, 'social').querySelector('.vision-kind-reset'));
      if (after === 'level') pick(p, levelOf(p), 'low');
      else await writes(p, 'typed after');
      await answered(p);
      assert.deepStrictEqual(p.journal.kept.vision.categories.social, after === 'level' ? { importance: 'low' } : { extraction: 'typed after' });
      assert.deepStrictEqual([levelOf(p).value, wordsOf(p).value], after === 'level' ? ['low', 'read each new thread'] : ['normal', 'typed after']);
      p.leave();
    }
  });

  await test('a kind of screen put back to its default is seen to be saved when only the answer is lost', async () => {
    const p = await keptPage('/app/settings/#vision', (kept) => { kept.vision.categories.social = { importance: 'high', extraction: 'old words' }; });
    p.journal.mode = 'commit-500';
    p.press(kindRow(p, 'social').querySelector('.vision-kind-reset'));
    await waited(p);
    assert.ok(!p.said().includes(p.unsettled('unconfirmed')));
    assert.deepStrictEqual([levelOf(p).value, wordsOf(p).value], ['normal', 'read each new thread']);
    assert.deepStrictEqual(bodies(p, 'vision'), [{ categories: { social: null } }]);
    p.leave();
    // One the journal never made isn't taken for it.
    const lost = await keptPage('/app/settings/#vision', (kept) => { kept.vision.categories.social = { importance: 'high', extraction: 'old words' }; });
    lost.journal.mode = 'none';
    lost.press(kindRow(lost, 'social').querySelector('.vision-kind-reset'));
    await waited(lost);
    assert.ok(lost.said().includes(lost.unsettled('unconfirmed')));
    assert.deepStrictEqual([levelOf(lost).value, wordsOf(lost).value], ['high', 'old words']);
    lost.leave();
  });

  const streamRow = (p, name) => p.qa('.stream-override-row').find((row) => row.querySelector('.stream-override-name').textContent === name);
  const streamPick = (p, name, mode) => picked(p, streamRow(p, name).querySelector('.stream-override-select'), mode);
  const streamShows = (p) => Object.fromEntries(p.qa('.stream-override-row').map((row) => [row.querySelector('.stream-override-name').textContent, row.querySelector('.stream-override-select').value]));
  const KEEP = { raw_media: 'keep', raw_media_days: null };
  const PROCESSED = { raw_media: 'processed', raw_media_days: null };
  const threeStreams = (kept) => { kept.storage.streams = ['field', 'desk', 'tablet'].map((name) => ({ name })); };

  await test('two windows on the storage rules of two streams: both stay, with one for a stream that is not listed', async () => {
    const a = await keptPage('/app/settings/#storage', (kept) => { threeStreams(kept); kept.storage.retention.per_stream = { gone: KEEP, tablet: KEEP }; });
    const b = await keptPage('/app/settings/#storage', (kept) => { kept.storage = a.journal.kept.storage; });
    streamPick(a, 'field', 'keep');
    await settle();
    streamPick(b, 'desk', 'processed');
    await settle();
    const rules = () => a.journal.kept.storage.retention.per_stream;
    assert.deepStrictEqual(rules(), { gone: KEEP, tablet: KEEP, field: KEEP, desk: PROCESSED });
    // One goes back to the rule for all of them, from the window that never saw the others.
    streamPick(a, 'tablet', '');
    await settle();
    assert.deepStrictEqual(rules(), { gone: KEEP, field: KEEP, desk: PROCESSED });
    // The same with its answer lost: that it has gone is what says it was saved.
    b.journal.mode = 'commit-500';
    streamPick(b, 'desk', '');
    await waited(b);
    assert.deepStrictEqual([rules(), streamShows(b).desk], [{ gone: KEEP, field: KEEP }, '']);
    assert.ok(!b.said().includes(b.unsettled('unconfirmed')));
    assert.deepStrictEqual([a, b].map((p) => bodies(p, 'storage')), [
      [{ per_stream_change: { field: KEEP } }, { per_stream_change: { tablet: null } }],
      [{ per_stream_change: { desk: PROCESSED } }, { per_stream_change: { desk: null } }],
    ]);
    [a, b].forEach((p) => p.leave());
  });

  await test('two more streams changed while the first one is out, and every answer lost: all three are kept and shown', async () => {
    const p = await keptPage('/app/settings/#storage', threeStreams);
    p.journal.mode = 'late';
    streamPick(p, 'field', 'keep');
    await settle();
    streamPick(p, 'desk', 'processed');
    streamPick(p, 'tablet', 'keep');
    await settle();
    // Each lands, and its answer doesn't come.
    p.journal.mode = 'commit-500';
    p.journal.late.length = 0;
    p.held().filter((c) => c.method === 'PUT').forEach((c) => { p.journal.commit(c); c.fail(new TypeError('Failed to fetch')); });
    await waited(p);
    await readsOver(p);
    assert.deepStrictEqual(p.journal.kept.storage.retention.per_stream, { field: KEEP, desk: PROCESSED, tablet: KEEP });
    assert.deepStrictEqual(streamShows(p), { field: 'keep', desk: 'processed', tablet: 'keep' });
    assert.ok(!p.said().includes(p.unsettled('unconfirmed')));
    p.leave();
  });

  await test("a stream's rule that was refused goes back on its own row, and stays told when another one is saved", async () => {
    const p = await keptPage('/app/settings/#storage', (kept) => { threeStreams(kept); kept.storage.retention.per_stream = { field: KEEP }; });
    p.journal.mode = 'late';
    streamPick(p, 'field', 'processed');
    streamPick(p, 'desk', 'processed');
    await settle();
    const told = () => p.q('#retentionModeField [data-control-save-error]')?.textContent;
    p.journal.late.shift();
    p.journal.sent[0].answer({ error: 'one value was invalid', reason_code: 'invalid_config_value', detail: 'not that' }, 400);
    await settle();
    const ended = { field: 'keep', desk: 'processed', tablet: '' };
    assert.deepStrictEqual(streamShows(p), ended);
    assert.ok(told());
    await answered(p);
    assert.deepStrictEqual([streamShows(p), p.journal.kept.storage.retention.per_stream], [ended, { field: KEEP, desk: PROCESSED }]);
    assert.ok(told(), 'the one that was not saved is still told');
    p.journal.mode = 'refuse';
    streamPick(p, 'field', '');
    await settle();
    assert.deepStrictEqual(streamShows(p), ended, 'its own rule is still known once another was saved');
    p.journal.mode = null;
    streamPick(p, 'field', 'processed');
    await settle();
    assert.strictEqual(told(), undefined);
    p.leave();
  });

  await test("a stream's rule on its way stays on its row over a return, the last of two picks counts, and another window's is drawn", async () => {
    const p = await keptPage('/app/settings/#storage', threeStreams);
    p.journal.mode = 'late';
    streamPick(p, 'field', 'keep');
    streamPick(p, 'field', 'processed');
    await returned(p);
    // Another window's rule comes with what is read once the picks have ended.
    p.journal.kept.storage.retention.per_stream = { desk: KEEP };
    assert.strictEqual(streamShows(p).field, 'processed');
    await answered(p);
    await readsOver(p);
    assert.deepStrictEqual([streamShows(p), p.journal.kept.storage.retention.per_stream], [{ field: 'processed', desk: 'keep', tablet: '' }, { desk: KEEP, field: PROCESSED }]);
    p.leave();
  });

  await test("days typed for a stream while its first save is out stay, and are saved when the owner leaves the box", async () => {
    for (const ending of ['saved', 'not known']) {
      const p = await keptPage('/app/settings/#storage', threeStreams);
      p.q('#streamOverridesMount details').open = true;
      p.journal.mode = ending === 'saved' ? 'late' : 'commit-500';
      streamPick(p, 'desk', 'days');
      const { select, days } = { select: streamRow(p, 'desk').querySelector('.stream-override-select'), days: streamRow(p, 'desk').querySelector('.stream-override-days') };
      days.focus();
      days.value = '3';
      p.doc.dispatch(days, { type: 'input' });
      if (ending === 'saved') await answered(p);
      else await waited(p);
      assert.deepStrictEqual([select.value, String(days.value), days.style.display], ['days', '3', ''], ending);
      assert.ok(p.doc.activeElement === days, 'and the box keeps focus');
      p.journal.mode = null;
      days.value = '30';
      p.doc.dispatch(days, { type: 'change' });
      await settle();
      assert.deepStrictEqual(p.journal.kept.storage.retention.per_stream, { desk: { raw_media: 'days', raw_media_days: 30 } });
      assert.strictEqual(String(days.value), '30');
      p.leave();
    }
  });

  await test("a return after a stream's rule was saved, and one that brings another window's, leave the focus and the days being typed", async () => {
    const p = await keptPage('/app/settings/#storage', (kept) => { threeStreams(kept); kept.storage.retention.per_stream = { field: KEEP, desk: KEEP }; });
    p.q('#streamOverridesMount details').open = true;
    const days = streamRow(p, 'field').querySelector('.stream-override-days');
    streamPick(p, 'field', 'days');
    await settle();
    days.focus();
    days.value = '30';
    p.doc.dispatch(days, { type: 'input' });
    for (const other of [null, { tablet: PROCESSED }]) {
      Object.assign(p.journal.kept.storage.retention.per_stream, other);
      await returned(p);
      await readsOver(p);
      assert.ok(p.doc.activeElement === days && days.isConnected, 'the box is the same one');
      assert.strictEqual(String(days.value), '30');
    }
    assert.deepStrictEqual(streamShows(p), { field: 'days', desk: 'keep', tablet: 'processed' });
    p.doc.dispatch(days, { type: 'change' });
    await settle();
    assert.strictEqual(p.journal.kept.storage.retention.per_stream.field.raw_media_days, 30);
    p.leave();
  });

  await test("a stream's rule that couldn't be confirmed and is saved after all is on its row, and its error goes", async () => {
    const p = await keptPage('/app/settings/#storage', threeStreams);
    p.journal.mode = 'late';
    streamPick(p, 'desk', 'keep');
    const error = () => Boolean(p.q('#retentionModeField [data-control-save-error]'));
    for (let i = 0; i < 40 && !error(); i += 1) { p.clock.advance(5000); await settle(); }
    assert.deepStrictEqual([error(), streamShows(p).desk], [true, '']);
    await answered(p);
    assert.deepStrictEqual([error(), streamShows(p).desk], [false, 'keep']);
    p.leave();
  });

  await test('rules are saved one at a time from the list the last one left, and an open edit is not drawn over', async () => {
    const p = await keptPage('/app/settings/#vision');
    p.journal.mode = 'late';
    CHANGES['a rule added'].press(p);
    p.press(p.byId('redactAddBtn'));
    p.press(ruleAt(p, 0).remove);
    p.press(ruleAt(p, 1).text);
    ruleAt(p, 1).input.value = 'being typed';
    await settle();
    assert.strictEqual(p.journal.sent.length, 1, 'one add, and the next waits');
    p.journal.mode = null;
    p.journal.late.forEach((answer) => answer());
    await settle();
    assert.deepStrictEqual(p.journal.kept.vision.redact, ['second rule', 'third rule']);
    assert.strictEqual(ruleAt(p, 1).input.value, 'being typed');
    p.key(ruleAt(p, 1).input, 'Enter');
    p.doc.dispatch(ruleAt(p, 1).input, { type: 'blur', bubbles: false });
    await settle();
    assert.deepStrictEqual(p.journal.kept.vision.redact, ['being typed', 'third rule']);
    assert.deepStrictEqual(p.qa('.redact-text').map((el) => el.textContent), ['being typed', 'third rule']);
    p.leave();
  });

  await test('two rules typed one after the other are two rules, though the first isn\'t answered yet', async () => {
    const p = await keptPage('/app/settings/#vision');
    const box = p.byId('redactAddInput');
    const add = (text) => { for (const key of text) box.value += key; p.key(box, 'Enter'); };
    const before = [...p.journal.kept.vision.redact];
    p.journal.mode = 'late';
    add('salary');
    await settle();
    add('health');
    await settle();
    assert.strictEqual(p.journal.sent.length, 1, 'neither is answered');
    p.journal.mode = null;
    p.journal.late.forEach((answer) => answer());
    await settle();
    assert.deepStrictEqual([p.journal.kept.vision.redact, p.qa('.redact-text').map((el) => el.textContent), box.value], [[...before, 'salary', 'health'], [...before, 'salary', 'health'], '']);
    p.leave();
  });

  const VISION = '/app/settings/api/vision';
  const addRule = (p, text) => { p.byId('redactAddInput').value = text; p.key(p.byId('redactAddInput'), 'Enter'); };
  const untilUnsure = async (p) => { for (let i = 0; i < 16; i += 1) { p.clock.advance(5000); await settle(); } };
  const againAt = (p, i) => p.byId('redactUnsavedList').querySelectorAll('.redact-add-btn')[i];

  await test('a rule refused while the next one is typed stays on the page, named only there, and goes again on a press', async () => {
    const p = await keptPage('/app/settings/#vision');
    p.journal.mode = 'late';
    addRule(p, 'rule A');
    await settle();
    p.byId('redactAddInput').value = 'rule B';
    p.journal.sent[0].answer({ error: 'one value was invalid', reason_code: 'invalid_config_value', detail: 'at most 50 rules' }, 400);
    await settle();
    assert.deepStrictEqual([unsavedRules(p), p.byId('redactAddInput').value], [[['rule A', 'at most 50 rules']], 'rule B']);
    p.journal.mode = 'refuse';
    addRule(p, 'rule B');
    await settle();
    assert.deepStrictEqual(unsavedRules(p).map(([rule]) => rule), ['rule A', 'rule B']);
    assert.ok(!JSON.stringify(p.notices).includes('rule'), 'no notice names one');
    // Sent again once, however often it's pressed, and it can't go meanwhile.
    p.journal.mode = 'late';
    const before = p.journal.sent.length;
    p.press(againAt(p, 0));
    await settle();
    p.press(againAt(p, 0));
    p.press(p.q('.redact-drop'));
    await settle();
    assert.deepStrictEqual([unsavedRules(p)[0], p.journal.sent.length - before], [['rule A', ''], 1]);
    p.journal.late.forEach((answer) => answer());
    p.journal.mode = null;
    await settle();
    assert.deepStrictEqual([p.journal.kept.vision.redact.slice(2), unsavedRules(p).map(([rule]) => rule)], [['rule A'], ['rule B']]);
    const sent = p.journal.sent.length;
    p.press(p.q('.redact-drop'));
    await settle();
    assert.deepStrictEqual([unsavedRules(p), p.journal.sent.length, p.journal.kept.vision.redact.slice(2)], [[], sent, ['rule A']]);
    p.leave();
  });

  await test("a rule saved without anybody knowing is still there after the next one, and isn't shown as unsaved", async () => {
    const p = await keptPage('/app/settings/#vision');
    p.holds.unshift((call) => {
      if (call.method !== 'GET' || call.url !== VISION || unsavedRules(p).length) return false;
      Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
      return true;
    });
    p.journal.mode = 'commit-no-answer';
    addRule(p, 'rule A');
    await settle();
    p.journal.mode = null;
    addRule(p, 'rule B');
    p.byId('redactAddInput').value = 'half a ru';
    await untilUnsure(p);
    assert.deepStrictEqual(p.journal.kept.vision.redact.slice(2), ['rule A', 'rule B']);
    assert.deepStrictEqual([rulesKept(p).slice(2), unsavedRules(p), p.byId('redactAddInput').value], [['rule A', 'rule B'], [], 'half a ru']);
    p.leave();
  });

  await test("a rule whose answer comes long after the next one was saved: both are there, whichever landed first", async () => {
    for (const first of [true, false]) {
      const p = await keptPage('/app/settings/#vision');
      p.journal.mode = first ? 'held' : 'late';
      // Nothing can be read until it's said to be unconfirmed.
      p.holds.unshift((call) => {
        if (call.method !== 'GET' || call.url !== VISION || unsavedRules(p).length) return false;
        Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
        return true;
      });
      addRule(p, 'rule A');
      await settle();
      await untilUnsure(p);
      assert.deepStrictEqual(unsavedRules(p), [['rule A', p.unsettled('unconfirmed')]]);
      p.journal.mode = null;
      addRule(p, 'rule B');
      await settle();
      assert.strictEqual(p.window.SolQuestion.asked, 0);
      p.journal.late.forEach((answer) => answer());
      await settle();
      const both = first ? ['rule A', 'rule B'] : ['rule B', 'rule A'];
      assert.deepStrictEqual([p.journal.kept.vision.redact.slice(2), rulesKept(p).slice(2), unsavedRules(p)], [both, both, []]);
      assert.strictEqual(p.window.sessionStorage.getItem('solstone.openWrites'), null, 'nothing is left to ask about');
      p.leave();
    }
  });

  // Rule A was sent, its answer is still out, and nothing can be read. `held` is
  // in the journal already, `late` only once it answers.
  const ruleInDoubt = async (mode, section) => {
    const p = await keptPage('/app/settings/#vision');
    p.reads = false;
    p.holds.unshift((call) => {
      if (call.method !== 'GET' || call.url !== VISION || p.reads) return false;
      Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
      return true;
    });
    p.journal.mode = mode;
    addRule(p, 'rule A');
    await settle();
    if (section) await openSection(p, section);
    await untilUnsure(p);
    assert.deepStrictEqual(unsavedRules(p), [['rule A', p.unsettled('unconfirmed')]]);
    p.journal.mode = null;
    return p;
  };

  await test("a rule's late answer leaves the list and its row as they are while nothing can be read", async () => {
    const p = await ruleInDoubt('late');
    addRule(p, 'rule B');
    await settle();
    p.journal.late.forEach((answer) => answer());
    await settle();
    await untilUnsure(p);
    assert.deepStrictEqual([rulesKept(p).slice(2), unsavedRules(p)], [['rule B'], [['rule A', p.unsettled('unconfirmed')]]]);
    p.reads = true;
    addRule(p, 'rule C');
    await settle();
    assert.deepStrictEqual([rulesKept(p).slice(2), unsavedRules(p)], [['rule B', 'rule A', 'rule C'], []]);
    p.leave();
  });

  await test('two rules whose answers cross are both on the page', async () => {
    const p = await ruleInDoubt('late');
    p.reads = true;
    p.journal.mode = 'held';
    addRule(p, 'rule B');
    await settle();
    const [answerA, answerB] = p.journal.late;
    answerA();
    await settle();
    answerB();
    await settle();
    assert.deepStrictEqual([rulesKept(p).slice(2), unsavedRules(p)], [['rule B', 'rule A'], []]);
    p.leave();
  });

  await test("a rule taken out while its late answer is looked up doesn't come back", async () => {
    const p = await ruleInDoubt('held');
    const reads = [];
    p.holds.unshift((call) => call.method === 'GET' && call.url === VISION && reads.push(call) > 0);
    p.journal.mode = 'held';
    addRule(p, 'rule B');
    await settle();
    const [answerA, answerB] = p.journal.late;
    answerA();
    await settle();
    answerB();
    await settle();
    assert.deepStrictEqual([rulesKept(p).slice(2), reads.length], [['rule A', 'rule B'], 1]);
    p.journal.mode = null;
    p.press(ruleAt(p, 2).remove);
    await settle();
    for (let i = 0; i < reads.length; i += 1) { reads[i].answer(p.journal.kept.vision); await settle(); }
    assert.deepStrictEqual([rulesKept(p).slice(2), unsavedRules(p), p.journal.kept.vision.redact.slice(2)], [['rule B'], [], ['rule B']]);
    p.leave();
  });

  await test('rules that are no list on disk are an error, not rules', async () => {
    const p = await keptPage('/app/settings/#vision', (kept) => { kept.vision.redact = 'not a list'; });
    assert.deepStrictEqual(rulesKept(p), []);
    assert.ok(p.byId('visionLoadState').textContent.includes(p.window.JournalI18n.render('journal.window.settings.settings.copy.heading.couldn.t.load.vision.settings')));
    p.leave();
  });

  await test("another setting's answer from before a rule was saved never takes it off the page", async () => {
    const p = await keptPage('/app/settings/#vision');
    p.journal.mode = 'held';
    typed(p, 'field-max-extractions', '33');
    await settle();
    p.journal.mode = null;
    addRule(p, 'rule A');
    await settle();
    p.journal.late.forEach((answer) => answer());
    p.journal.mode = 'refuse';
    addRule(p, 'rule B');
    await settle();
    assert.deepStrictEqual(rulesKept(p).slice(2), ['rule A']);
    p.leave();
  });

  await test("another setting's late answer never takes a rule saved since off the page", async () => {
    const p = await keptPage('/app/settings/#vision');
    p.holds.unshift((call) => {
      if (call.method !== 'GET' || call.url !== VISION) return false;
      Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
      return true;
    });
    p.journal.mode = 'held';
    typed(p, 'field-max-extractions', '33');
    await settle();
    await untilUnsure(p);
    p.journal.mode = null;
    addRule(p, 'rule A');
    await settle();
    p.journal.late.forEach((answer) => answer());
    await settle();
    // Drawn again from what the page holds.
    p.journal.mode = 'refuse';
    addRule(p, 'rule B');
    await settle();
    assert.deepStrictEqual(rulesKept(p).slice(2), ['rule A']);
    p.leave();
  });

  await test("a rule in doubt that a later answer shows is over: its row, its notice, and what a reload would ask", async () => {
    const p = await ruleInDoubt('held', 'about');
    const open = () => p.window.sessionStorage.getItem('solstone.openWrites');
    const [told] = p.notices.slice(-1);
    assert.ok(open() && JSON.stringify(told).includes(p.unsettled('unconfirmed')) && !JSON.stringify(told).includes('rule'), JSON.stringify(told));
    await openSection(p, 'vision');
    addRule(p, 'rule B');
    await settle();
    assert.deepStrictEqual([rulesKept(p).slice(2), unsavedRules(p), open()], [['rule A', 'rule B'], [], null]);
    assert.ok(!p.notices.includes(told), 'and its notice went');
    p.journal.late.forEach((answer) => answer());
    await settle();
    assert.deepStrictEqual([rulesKept(p).slice(2), unsavedRules(p)], [['rule A', 'rule B'], []]);
    p.leave();
  });

  await test("a rule's row that was taken away stays away, and nothing is sent", async () => {
    const p = await ruleInDoubt('held');
    const sent = p.journal.sent.length;
    p.q('.redact-drop').focus();
    p.press(p.q('.redact-drop'));
    assert.deepStrictEqual([unsavedRules(p), p.doc.activeElement === p.byId('redactAddInput')], [[], true]);
    p.journal.sent[0].answer({ error: 'the journal says why', reason_code: 'invalid_config_value' }, 400);
    await settle();
    addRule(p, 'rule B');
    await settle();
    assert.deepStrictEqual([unsavedRules(p), p.journal.sent.length - sent, p.window.sessionStorage.getItem('solstone.openWrites')], [[], 1, null]);
    p.leave();
  });

  await test("a rule that couldn't be taken out stays in the list, with why in a notice, and can be again", async () => {
    const p = await keptPage('/app/settings/#vision');
    p.journal.mode = 'refuse';
    p.press(ruleAt(p, 0).remove);
    await settle();
    assert.deepStrictEqual([rulesKept(p), unsavedRules(p)], [['first rule', 'second rule'], []]);
    assert.ok(p.said().includes('the journal says why'), p.said().slice(-300));
    p.journal.mode = null;
    p.press(ruleAt(p, 0).remove);
    await settle();
    assert.deepStrictEqual([rulesKept(p), p.journal.kept.vision.redact], [['second rule'], ['second rule']]);
    p.leave();
  });

  await test("an answer that says saved without the rule in it isn't taken for one", async () => {
    const p = await keptPage('/app/settings/#vision');
    p.holds.unshift((call) => {
      if (call.method === 'GET' || call.url !== VISION) return false;
      Promise.resolve().then(() => call.answer(p.journal.kept.vision));
      return true;
    });
    addRule(p, 'rule A');
    await settle();
    assert.deepStrictEqual(unsavedRules(p).map(([rule, why]) => [rule, Boolean(why)]), [['rule A', true]]);
    p.leave();
  });

  await test('a rule that is in the list twice is drawn once, and goes in one press', async () => {
    const p = await keptPage('/app/settings/#vision', (kept) => { kept.vision.redact = ['same', 'other', 'same']; });
    assert.deepStrictEqual(rulesKept(p), ['same', 'other']);
    p.press(ruleAt(p, 0).remove);
    await settle();
    assert.deepStrictEqual([rulesKept(p), p.journal.kept.vision.redact], [['other'], ['other']]);
    p.leave();
  });

  await test("a rule's row stays until the list can be drawn again, when an open edit is over", async () => {
    const p = await keptPage('/app/settings/#vision');
    p.journal.mode = 'refuse';
    addRule(p, 'rule A');
    await settle();
    p.journal.mode = null;
    p.press(ruleAt(p, 0).text);
    p.press(againAt(p, 0));
    await settle();
    assert.deepStrictEqual([p.journal.kept.vision.redact.slice(2), unsavedRules(p)], [['rule A'], [['rule A', '']]]);
    p.key(ruleAt(p, 0).input, 'Escape');
    p.doc.dispatch(ruleAt(p, 0).input, { type: 'blur', bubbles: false });
    await settle();
    assert.deepStrictEqual([rulesKept(p).slice(2), unsavedRules(p)], [['rule A'], []]);
    p.leave();
  });

  await test('a rule changed to new words is never lost, though the one it was made from has gone', async () => {
    const p = await keptPage('/app/settings/#vision');
    p.press(ruleAt(p, 0).text);
    ruleAt(p, 0).input.value = 'new words';
    p.journal.kept.vision.redact = ['second rule', 'from elsewhere'];
    p.doc.dispatch(ruleAt(p, 0).input, { type: 'blur', bubbles: false });
    await settle();
    assert.deepStrictEqual(p.journal.kept.vision.redact, ['second rule', 'from elsewhere', 'new words']);
    assert.deepStrictEqual(rulesKept(p), p.journal.kept.vision.redact);
    p.leave();
  });

  await test('two presses on a control whose save is out send one', async () => {
    for (const name of ['audio with no speech', 'local access', 'the PIN', 'a rule added', 'the daily time', 'a facet added', "a facet's mute", 'an activity added', 'an activity taken out', 'an activity of their own', 'logs deleted now', 'a notice paused']) {
      const p = await keptPage(`/app/settings/${CHANGES[name].at}`);
      p.journal.mode = 'late';
      await CHANGES[name].press(p);
      if (name === 'local access') p.press(p.byId('localAccessConfirmYes'));
      else await CHANGES[name].press(p);
      await settle();
      assert.strictEqual(p.journal.sent.length, 1, name);
      p.leave();
    }
  });

  // ---- reads that get no answer, and drawing again

  // Every read of `url` gets no answer until the hold is taken off.
  const unanswered = (p, url, now = () => true) => {
    const hold = (call) => {
      if (call.method !== 'GET' || call.url !== url || !now()) return false;
      Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
      return true;
    };
    p.holds.unshift(hold);
    return () => p.holds.splice(p.holds.indexOf(hold), 1);
  };
  await test('a list read again with no answer stays as drawn, with what is picked in it', async () => {
    const drawn = {
      trash: ['/app/settings/api/trash', (p) => p.qa('#trashList input[type="checkbox"]').map((box) => `${box.dataset.trashId}${box.checked}`).join(' ')],
      facets: ['/app/settings/api/facets?all=true', (p) => p.byId('facetsList').textContent],
      notices: ['/api/push/paired-alerts', (p) => p.byId('notice-devices').textContent],
    };
    for (const [section, [url, shown]] of Object.entries(drawn)) {
      const p = await keptPage(`/app/settings/#${section}`);
      if (section === 'trash') tick(p, p.qa('#trashList input[type="checkbox"]')[1]);
      const before = shown(p);
      const reads = p.reads(url).length;
      unanswered(p, url);
      await openSection(p, 'profile');
      await openSection(p, section);
      await readsOver(p);
      assert.ok(p.reads(url).length > reads, `${section} was read again`);
      assert.ok(before && shown(p) === before, `${section} stays`);
      p.leave();
    }
  });

  await test('what the trash says it did is gone from the list when the list itself cannot be read', async () => {
    const p = await keptPage('/app/settings/#trash');
    // From the erase on: one that can't be looked at before isn't sent.
    unanswered(p, '/app/settings/api/trash', () => p.journal.sent.length > 0);
    await CHANGES['an erase'].press(p);
    await readsOver(p);
    await readsOver(p);
    assert.ok(CHANGES['an erase'].shows(p));
    p.leave();
  });

  await test('a section whose first read got no answer is read again when a section is opened, and when the page is used again', async () => {
    const sections = {
      storage: ['/app/settings/api/storage/config', (p) => !p.byId('storageSettingsForm').hidden && !p.byId('retentionDaysInput').disabled],
      vision: ['/app/settings/api/vision', (p) => p.qa('.redact-text').length === 2],
      profile: ['/app/settings/api/config', (p) => p.byId('field-name').value === 'owner'],
    };
    for (const [section, [url, shown]] of Object.entries(sections)) {
      for (const how of ['opened', 'used again']) {
        const p = makePage(env, `/app/settings/#${section}`, { answers: visionJournal().answers });
        const answer = unanswered(p, url);
        p.loadScripts();
        p.place();
        await p.mount();
        await readsOver(p);
        assert.ok(!shown(p), `${section} didn't come`);
        answer();
        if (how === 'opened') { await openSection(p, 'guide'); await openSection(p, section); } else {
          p.doc.visibilityState = 'hidden'; p.doc.fire({ type: 'visibilitychange' });
          p.clock.advance(60000);
          p.doc.visibilityState = 'visible'; p.doc.fire({ type: 'visibilitychange' });
        }
        await readsOver(p);
        assert.ok(shown(p), `${section}, ${how}`);
        p.leave();
      }
    }
  });

  await test("the whole journal's size: a missed look doesn't end the count, and nothing asks while the page is hidden", async () => {
    const url = '/app/export/api/estimate?max_age_secs=86400';
    let estimate = { status: 'measuring' };
    const base = journal();
    const p = await boot(env, '/app/settings/#storage', { answers: (to, opts) => (to.endsWith(url) ? estimate : base(to, opts)) });
    const line = p.byId('storageSummaryWhole');
    const counting = p.window.JournalI18n.render('journal.window.settings.storage.whole.counting');
    assert.strictEqual(line.textContent, counting);
    const answer = unanswered(p, url);
    p.clock.advance(10000);
    await readsOver(p);
    assert.ok(!line.hidden && line.textContent === counting, 'still counting');
    answer();
    await readsOver(p);
    p.doc.visibilityState = 'hidden'; p.doc.fire({ type: 'visibilitychange' });
    await settle();
    const reads = p.reads(url).length;
    p.clock.advance(60000);
    await settle();
    assert.strictEqual(p.reads(url).length, reads, 'none while hidden');
    estimate = { status: 'ready', breakdown: { full_bytes: 5000 } };
    p.doc.visibilityState = 'visible'; p.doc.fire({ type: 'visibilitychange' });
    await settle();
    p.clock.advance(10000);
    await settle();
    assert.ok(!line.hidden && line.textContent !== counting, 'and the size once it is back');
    const after = p.reads(url).length;
    p.clock.advance(60000);
    await settle();
    assert.strictEqual(p.reads(url).length, after, 'a finished count is not asked for again');
    p.leave();
  });

  await test('a download goes on being followed after a look that got no answer, and rests while the page is hidden', async () => {
    const packs = {
      'a speech download stopped': ['/app/settings/api/transcribe', (kept) => kept.transcribe.speech_packs.packs[0], (p) => p.q('.speech-pack-row').dataset.packState],
      'a text download stopped': ['/app/settings/api/ocr-packs', (kept) => kept.ocr, (p) => p.byId('ocrPackStatus').getAttribute('data-ocr-pack-state')],
    };
    for (const [name, [url, pack, state]] of Object.entries(packs)) {
      const p = await keptPage(`/app/settings/${CHANGES[name].at}`, CHANGES[name].given);
      const answer = unanswered(p, url);
      p.clock.advance(3000);
      await readsOver(p);
      assert.strictEqual(state(p), 'downloading', name);
      answer();
      await readsOver(p);
      p.doc.visibilityState = 'hidden'; p.doc.fire({ type: 'visibilitychange' });
      const reads = p.reads(url).length;
      p.clock.advance(30000);
      await settle();
      assert.strictEqual(p.reads(url).length, reads, `${name}: none while hidden`);
      Object.assign(pack(p.journal.kept), { state: 'ready', operation_id: null, usable_now: true });
      p.doc.visibilityState = 'visible'; p.doc.fire({ type: 'visibilitychange' });
      await settle();
      p.clock.advance(3000);
      await settle();
      assert.strictEqual(state(p), 'ready', name);
      p.leave();
    }
  });

  await test('an answer that comes long after is drawn as done', async () => {
    for (const name of ['an erase', 'logs deleted now', 'a facet added', "a facet's mute", 'an activity added', 'an activity of their own', 'a clue moved', 'a facet put in the trash', 'faces', 'a rule added', 'a kind of screen', 'the most to read', 'an activity taken out', 'a notice paused', 'the transcriber', 'days to keep originals', 'pronouns', 'the spoken language', 'where speech is processed', 'taking erased things out of backups']) {
      const p = await keptPage(`/app/settings/${CHANGES[name].at}`, CHANGES[name].given);
      p.journal.mode = 'late';
      await CHANGES[name].press(p);
      await settle();
      for (let i = 0; i < 12; i += 1) { p.clock.advance(31000); await settle(); }
      assert.ok(p.said().includes(CHANGES[name].unsure ? CHANGES[name].unsure(p) : p.unsettled('unconfirmed')), `${name}: said`);
      assert.strictEqual(p.main.querySelectorAll('[aria-busy="true"]').length, 0, `${name}: nothing is left busy`);
      p.journal.late.forEach((answer) => answer());
      await settle();
      const done = name === 'logs deleted now' ? p.journal.kept.logs === 0 : name === 'a facet added' ? p.byId('facetsList').textContent.includes('lab new') || CHANGES[name].shows(p) : CHANGES[name].shows(p);
      assert.ok(done, name);
      p.leave();
    }
  });

  await test('what left the trash is told in the same words with its reply and without, and of the backups only what the journal says', async () => {
    const eraseFacet = async (p) => {
      for (const id of ['facetDeleteBtn', 'facetDeleteModalErase', 'facetDeleteModalEraseConfirm']) { p.press(p.byId(id)); p.clock.advance(20); await settle(); }
    };
    for (const name of ['an erase', 'a recover', 'an empty trash', 'a facet erased']) {
      const facet = name === 'a facet erased';
      const at = facet ? CHANGES['a facet put in the trash'].at : CHANGES[name].at;
      let normal = null;
      for (const mode of [null, 'commit-500', 'commit-cut', 'commit-no-answer', 'pressed again']) {
        const p = await keptPage(`/app/settings/${at}`);
        for (const name of ['receipt', 'receiptIn']) p.window.BackupErase[name] = (_choice, n) => `and ${n} from the backups`;
        const make = async () => { await (facet ? eraseFacet(p) : CHANGES[name].press(p)); await settle(); };
        p.journal.mode = mode === 'pressed again' ? 'none' : mode;
        await make();
        if (mode === 'pressed again') {
          p.journal.commit(p.journal.sent[0]);
          p.journal.mode = null;
          await make();
        }
        assert.strictEqual(p.journal.sent.length, 1);
        const said = facet ? JSON.stringify([p.notices.at(-1)].map(({ title, message }) => [title, message])) : lineOf(p, 'trashResult');
        normal ??= said;
        assert.strictEqual(said.includes('from the backups'), facet, said);
        assert.strictEqual(said, normal, `${name}, ${mode}`);
        p.leave();
      }
    }
  });

  await test("a facet's recover from its receipt whose reply is lost is looked up, and sent once", async () => {
    for (const mode of ['commit-500', 'commit-no-answer', 'none']) {
      const p = await keptPage(`/app/settings/${CHANGES['a facet put in the trash'].at}`);
      const [gone] = p.journal.kept.facets;
      await CHANGES['a facet put in the trash'].press(p);
      await settle();
      const recover = p.notices.at(-1).buttons[0];
      p.leave();
      p.journal.mode = mode;
      p.journal.sent.length = 0;
      if (mode !== 'none') p.journal.kept.facets.push(gone);
      recover.onClick();
      await settle();
      assert.strictEqual(p.journal.sent.length, 1);
      const told = p.notices.at(-1).title;
      const words = (id) => p.window.JournalI18n.render(`journal.window.settings.consent.facet.delete.copy.title.${id}`);
      assert.strictEqual(told === words('your.journal.didn.t.answer'), mode === 'none', `${mode}: ${told}`);
    }
  });

  await test('a clean-up leaves the days being typed alone', async () => {
    const p = await keptPage('/app/settings/#storage');
    p.byId('retentionDaysInput').value = '45';
    await CHANGES['logs deleted now'].press(p);
    await settle();
    assert.strictEqual(p.byId('cleanupLogsModal').style.display, 'none');
    assert.strictEqual(p.byId('retentionDaysInput').value, '45');
    p.leave();
  });

  await test('a preview for another number of days is not drawn over the one asked for since', async () => {
    const p = await keptPage('/app/settings/#storage');
    p.press(p.byId('cleanupLogsBtn'));
    p.clock.advance(20);
    await settle();
    const out = [];
    p.holds.unshift((call) => (call.body && JSON.parse(call.body).dry_run ? out.push(call) > 0 : false));
    p.press(p.byId('cleanupLogsPreviewBtn'));
    p.byId('cleanupLogsDaysInput').value = '3';
    p.doc.dispatch(p.byId('cleanupLogsDaysInput'), { type: 'input' });
    out[0].answer({ enabled: true, files_deleted: 9, dirs_deleted: 0, retention_log: { lines_removed: 0 } });
    await settle();
    assert.ok(p.byId('cleanupLogsConfirmBtn').disabled, 'nothing to confirm yet');
    p.leave();
  });

  await test("a refused activity log says so, never that nothing was logged; a failed 'load older' keeps the rows", async () => {
    const logs = `/app/settings/api/facet/${SLUG}/logs`;
    const base = journal({ [logs]: { day: '20261101', entries: [{ timestamp: '2026-11-01T10:00:00Z', action: 'facet_update', params: {} }], next_cursor: 'c1' } });
    for (const failsFirst of [true, false]) {
      const p = makePage(env, `${FP}#activity`, { answers: base });
      p.statuses.push([(call) => call.url === (failsFirst ? logs : `${logs}?cursor=c1`), 500]);
      p.loadScripts();
      p.place();
      await p.mount();
      const failed = p.window.JournalI18n.render('journal.window.settings.visible.text.error.loading.logs');
      if (failsFirst) assert.strictEqual(p.byId('logEntries').textContent, failed);
      else {
        const rows = p.byId('logEntries').textContent;
        p.press(p.byId('logMore').querySelector('button') || p.byId('logMore'));
        await settle();
        assert.strictEqual(p.byId('logEntries').textContent, rows);
        assert.ok(p.notices.some((notice) => notice.title === failed), 'and it says so');
      }
      p.leave();
    }
  });

  // The activity log, answered from `days`: the first page under '', then each
  // cursor's. An answer with a reason code comes as a failure.
  const LOGS = `/app/settings/api/facet/${SLUG}/logs`;
  const logDay = (day, next) => ({ day, entries: [{ timestamp: '2026-11-01T10:00:00Z', action: 'facet_update', actor: 'owner', source: 'app', params: {} }], next_cursor: next });
  const logUnread = (detail, where = {}) => ({ error: "these actions couldn't be read.", reason_code: 'activity_log_unreadable', detail, ...where });
  async function logsPage(days, tab = 'activity', place = null) {
    const base = journal();
    const asked = (url) => { const u = new URL(url, ORIGIN); return u.pathname === LOGS ? days[u.searchParams.get('cursor') || ''] : null; };
    const p = makePage(env, `${FP}#${tab}`, { answers: (url, opts) => asked(url) || base(url, opts), place });
    p.statuses.push([(call) => !!asked(call.url)?.reason_code, 500]);
    p.loadScripts();
    p.place();
    await p.mount();
    await settle();
    return p;
  }
  const comeBack = async (p) => {
    for (const state of ['hidden', 'visible']) { p.doc.visibilityState = state; p.doc.fire({ type: 'visibilitychange' }); }
    await settle();
  };
  const loadOlder = async (p) => { p.byId('logMoreBtn').focus(); p.press(p.byId('logMoreBtn')); await settle(); };
  // What the log shows, top to bottom: a day, how many changes, a reason.
  const logShows = (p) => p.byId('logEntries').children.map((el) => {
    if (el.classList.contains('log-day')) return `day ${el.querySelector('.log-day-label').textContent}`;
    if (el.classList.contains('log-way-out')) return el.querySelector('p').textContent;
    return el.classList.contains('log-empty') ? el.textContent : 'a change';
  });
  const wayOut = (p) => {
    const blocks = p.qa('#logEntries .log-way-out');
    assert.strictEqual(blocks.length, 1, 'one reason');
    return { asks: blocks[0].querySelector('.backup-way-out-help').asks, holds: blocks[0].querySelector('details').holds };
  };
  const helpWith = (detail) => ({
    asks: { help: { app: 'settings', code: 'activity_log_unreadable', message: detail }, heading: "these actions couldn't be read." },
    holds: [{ code: 'activity_log_unreadable', message: detail }],
  });
  const plain = (value) => JSON.parse(JSON.stringify(value));

  await test("a newest day that can't be read says why, with help and the error, and the days before it still load", async () => {
    const detail = '20261103.jsonl: Permission denied (os error 13)';
    const days = {
      '': logUnread(detail, { day: '20261103', next_cursor: '20261103' }),
      20261103: logDay('20261102', '20261102'),
      20261102: logDay('20261101', null),
    };
    const p = await logsPage(days);
    const reason = "these actions couldn't be read.";
    assert.deepStrictEqual(logShows(p).slice(1), [reason]);
    assert.ok(logShows(p)[0].startsWith('day '), logShows(p)[0]);
    assert.deepStrictEqual(plain(wayOut(p)), helpWith(detail));
    assert.ok(p.byId('logMore').style.display === 'block', 'the days before it can be loaded');
    const drawn = p.q('#logEntries .log-way-out');
    await loadOlder(p);
    assert.deepStrictEqual(logShows(p).filter((shown) => !shown.startsWith('day ')), [reason, 'a change']);
    // Coming back reads it again, and the same answer leaves the page as it was.
    let reads = p.reads(LOGS).length;
    await comeBack(p);
    assert.ok(p.reads(LOGS).length > reads, 'read again');
    assert.ok(p.q('#logEntries .log-way-out') === drawn, 'the open error stays');
    assert.strictEqual(p.qa('#logEntries .log-day').length, 2, 'and so does the older day');
    await loadOlder(p);
    assert.strictEqual(p.qa('#logEntries .log-day').length, 3);
    assert.ok(p.byId('logMore').style.display === 'none', 'nothing older is left');
    days[''] = logDay('20261103', null);
    await comeBack(p);
    assert.deepStrictEqual(logShows(p).slice(1), ['a change'], 'once it can be read, it is drawn');
    assert.strictEqual(p.notices.length, 0);
    p.leave();
  });

  await test("a newest day that couldn't be read is read again after a return on another tab, and when its tab is opened again", async () => {
    for (const how of ['return', 'tab']) {
      const days = { '': logUnread('20261103.jsonl: x', { day: '20261103', next_cursor: null }) };
      const p = await logsPage(days);
      p.press(p.byId('facetDetailTabAppearance'));
      await settle();
      days[''] = logDay('20261103', null);
      const reads = p.reads(LOGS).length;
      if (how === 'return') await comeBack(p);
      else { p.press(p.byId('facetDetailTabActivity')); await settle(); }
      assert.strictEqual(p.reads(LOGS).length, reads + 1, `${how}: read again`);
      assert.deepStrictEqual(logShows(p).slice(1), ['a change'], how);
      p.leave();
    }
  });

  await test("'load older' reaching a day that can't be read keeps the rows, lands on that day, and goes on past it", async () => {
    const detail = '20261102.jsonl: row 1: invalid type';
    const p = await logsPage({
      '': logDay('20261103', '20261103'),
      20261103: logUnread(detail, { day: '20261102', next_cursor: '20261102' }),
      20261102: logDay('20261101', null),
    });
    await loadOlder(p);
    const reason = "these actions couldn't be read.";
    assert.deepStrictEqual(logShows(p).filter((shown) => !shown.startsWith('day ')), ['a change', reason]);
    assert.deepStrictEqual(plain(wayOut(p)), helpWith(detail));
    assert.strictEqual(p.qa('#logEntries .log-day').length, 2);
    await loadOlder(p);
    assert.deepStrictEqual(logShows(p).map((shown) => (shown.startsWith('day ') ? 'day' : shown)), ['day', 'a change', 'day', reason, 'day', 'a change']);
    assert.strictEqual(p.notices.length, 0, 'the page says it in place, not in a notice');
    p.leave();

    const last = await logsPage({ '': logDay('20261103', '20261103'), 20261103: logUnread(detail, { day: '20261102', next_cursor: null }) });
    await loadOlder(last);
    const labels = last.qa('#logEntries .log-day-label');
    assert.ok(last.doc.activeElement === labels[1], `the day, not its error: ${last.doc.activeElement?.tagName}`);
    last.leave();
  });

  await test("the days that were open are there again on a return, with one that can't be read among them", async () => {
    const days = {
      '': logDay('20261103', '20261103'),
      20261103: logUnread('20261102.jsonl: Permission denied (os error 13)', { day: '20261102', next_cursor: '20261102' }),
      20261102: logDay('20261101', '20261101'),
      20261101: logDay('20261031', null),
    };
    const p = await logsPage(days);
    await loadOlder(p);
    await loadOlder(p);
    const shown = logShows(p);
    assert.strictEqual(p.qa('#logEntries .log-day').length, 3);
    const { state } = p.kept();
    p.leave();
    const back = await logsPage(days, 'activity', state);
    assert.deepStrictEqual(logShows(back), shown);
    assert.ok(back.byId('logMore').style.display === 'block', 'and the day before them can still be loaded');
    assert.strictEqual(back.notices.length, 0);
    back.leave();
  });

  await test("a log folder that can't be read says why in place of the list, and later keeps the rows", async () => {
    const detail = 'logs: Permission denied (os error 13)';
    const days = { '': logUnread(detail) };
    const p = await logsPage(days);
    assert.deepStrictEqual(logShows(p), ["these actions couldn't be read."]);
    assert.deepStrictEqual(plain(wayOut(p)), helpWith(detail));
    assert.ok(p.byId('logMore').style.display === 'none', 'no day to go back from');
    days[''] = logDay('20261103', '20261103');
    days['20261103'] = logUnread(detail);
    await comeBack(p);
    assert.deepStrictEqual(logShows(p).slice(1), ['a change']);
    await loadOlder(p);
    assert.deepStrictEqual(logShows(p).slice(1), ['a change'], 'the rows stay');
    assert.ok(p.notices.some((notice) => notice.title === p.window.JournalI18n.render('journal.window.settings.visible.text.error.loading.logs')), 'and it says so');
    assert.ok(p.byId('logMore').style.display === 'block', 'and it can be tried again');
    p.leave();
  });

  await test("a facet's name being typed stays through another choice's answer, and an answer for the facet before never draws on this one", async () => {
    const p = await keptPage(`/app/settings/${CHANGES["a facet's name"].at}`);
    p.journal.mode = 'late';
    p.press(p.byId('facetMuteAction'));
    const input = p.byId('facetTitleInput');
    input.select = () => {};
    p.press(p.byId('facetTitleDisplay'));
    input.value = 'being typed';
    p.journal.late.splice(0).forEach((answer) => answer());
    await settle();
    assert.deepStrictEqual([input.value, input.style.display], ['being typed', 'block']);
    p.doc.dispatch(input, { type: 'blur', bubbles: false });
    await settle();
    p.window.solRouter.navigate('/app/settings/facets/home');
    await settle();
    assert.strictEqual(p.byId('facetTitleDisplay').textContent, 'Home');
    p.journal.late.splice(0).forEach((answer) => answer());
    await settle();
    assert.strictEqual(p.byId('facetTitleDisplay').textContent, 'Home');
    assert.strictEqual(p.journal.kept.facets[0].title, 'being typed');
    p.leave();
  });

  await test("an activity being edited, and a clue being added, stay through a redraw", async () => {
    let p = await keptPage(`/app/settings/${CHANGES['an activity added'].at}`);
    const made = p.doc.createElement;
    p.doc.createElement = (tag) => Object.assign(made.call(p.doc, tag), { select() {} });
    p.press(p.qa('.activity-desc-editable')[0]);
    p.q('.activity-desc-input').value = 'being typed';
    await CHANGES['an activity added'].press(p);
    await settle();
    assert.ok(CHANGES['an activity added'].shows(p));
    assert.strictEqual(p.q('.activity-desc-input').value, 'being typed');
    p.leave();
    p = await keptPage(`/app/settings/${CHANGES['a clue kept out'].at}`);
    p.press(p.byId('facetCluesAddOpen') || p.byId('facetCluesAddBtn'));
    await settle();
    p.byId('facetCluesAddInput').value = 'Dana';
    p.doc.dispatch(p.byId('facetCluesAddInput'), { type: 'input' });
    await CHANGES['a clue kept out'].press(p);
    await settle();
    assert.ok(CHANGES['a clue kept out'].shows(p));
    assert.strictEqual(p.byId('facetCluesAddInput').value, 'Dana');
    p.leave();
  });

  const heldReads = (p, url) => {
    const out = [];
    p.holds.unshift((call) => call.method === 'GET' && call.url === url && out.push(call) > 0);
    return out;
  };

  await test('text typed before the profile could be read stays when it can', async () => {
    const p = makePage(env, '/app/settings/#profile', { answers: visionJournal().answers });
    const answer = unanswered(p, '/app/settings/api/config');
    p.loadScripts();
    p.place();
    await p.mount();
    await readsOver(p);
    p.byId('field-preferred').value = 'typed early';
    answer();
    await openSection(p, 'guide');
    await openSection(p, 'profile');
    await readsOver(p);
    assert.deepStrictEqual([p.byId('field-name').value, p.byId('field-preferred').value], ['owner', 'typed early']);
    p.leave();
  });

  await test("a storage choice made while the one before it is out stays as picked, and an answer's figures that can't be read stay", async () => {
    const p = await keptPage('/app/settings/#storage');
    const figures = () => ['storageSummaryRaw', 'storageSummaryDerived', 'storageSummarySegments'].map((id) => p.byId(id).textContent).join();
    const before = figures();
    unanswered(p, '/app/settings/api/storage');
    p.journal.mode = 'late';
    const box = p.byId('retentionDontRetain');
    tick(p, box);
    tick(p, box);
    await settle();
    assert.strictEqual(p.journal.sent.length, 1);
    p.journal.late.splice(0).forEach((answer) => answer());
    await settle();
    assert.deepStrictEqual([box.checked, p.journal.sent.length], [false, 2], 'the first answer is not the last word');
    p.journal.late.splice(0).forEach((answer) => answer());
    p.journal.mode = null;
    await CHANGES['audio with no speech'].press(p);
    await readsOver(p);
    assert.strictEqual(p.journal.kept.storage.retention.raw_media !== 'processed', true);
    assert.ok(!before.includes('—') && figures() === before, figures());
    p.leave();
  });

  await test('a list refusal gives its reason without confirming the change', async () => {
    for (const code of ['retention_refused', 'settings_operation_failed']) {
      const p = await keptPage('/app/settings/#storage');
      p.journal.mode = 'refuse';
      const reason = '<sample> not removed';
      p.journal.refusal = [{reason_code: code, error: 'failed', detail: reason}, 500];
      p.press(p.byId('cleanupNowBtn'));
      p.clock.advance(20);
      await settle();
      p.press(p.byId('cleanupPreviewBtn'));
      await settle();
      const line = p.byId('cleanupPreviewText');
      assert.ok(line.textContent.includes(p.window.SolWrites.unsettledText('unconfirmed')), line.textContent);
      assert.strictEqual(line.textContent.includes(reason), code === 'retention_refused', line.textContent);
      assert.strictEqual(line.children.length, 0);
      p.leave();
    }
  });

  await test('speech routes distinguish setup failures, active work and installed files', async () => {
    const states = ['ready', 'hosted_unavailable', 'lane_disabled', 'target_unsupported', 'not_offered_yet', 'unknown',
      'not_installed_auto', 'not_installed_manual', 'downloading', 'verifying', 'offline_retrying', 'metered_hold',
      'suppressed', 'low_disk', 'failed_integrity', 'failed_runtime'];
    for (const usable of [false, true]) {
      const p = await keptPage('/app/settings/#transcription', kept => {
        const {speech_language: lang, speech_packs: packs} = kept.transcribe;
        Object.assign(lang, { active_lane: 'confidential', route_tier: 'ga', target_eligible: false });
        lang.readiness.update_status = 'failed';
        const base = packs.packs[0];
        packs.packs = states.map((state, i) => ({...base, state, tag: 't' + i, usable_now: usable, waiting_count: 1}));
        packs.packs.push({...base, state: 'ready', operation_id: 'op:1'}, {...base, tag: 'idle', state: 'ready'});
      });
      const t = id => p.window.JournalI18n.render(id);
      const card = p.q('#transcribeLanguageReadiness [data-role="readiness-body"]');
      assert.strictEqual(card.textContent, t('journal.window.settings.spoken.readiness.ready.baseline.confidential'));
      const cancel = p.q('.speech-pack-row[data-pack-tag="te"] [data-pack-action="cancel"]');
      assert.strictEqual(cancel?.dataset.operationId, 'op:1');
      assert.strictEqual(cancel.dataset.journalBindingId, PACKS_BINDING);
      assert.ok(!p.q('.speech-pack-row[data-pack-tag="idle"]'));
      states.forEach((state, i) => {
        const row = p.q('.speech-pack-row[data-pack-tag="t' + i + '"]');
        assert.ok(row, state);
        assert.strictEqual(Boolean(row.querySelector('[data-pack-action="open-remove"]')), usable, state);
        assert.strictEqual(row.querySelector('[data-role="pack-state-line"]')?.textContent === t('journal.window.settings.speech.packs.state.failed'),
          !usable && ['failed_integrity', 'failed_runtime'].includes(state), state);
      });
      p.leave();
    }
  });

  await test('what a dialog was asked for is not drawn in its next showing', async () => {
    let p = await keptPage('/app/settings/#storage');
    p.journal.mode = 'late';
    const opened = async () => { p.press(p.byId('cleanupNowBtn')); p.clock.advance(20); await settle(); };
    await opened();
    p.press(p.byId('cleanupPreviewBtn'));
    await settle();
    assert.strictEqual(p.journal.sent.length, 1);
    p.press(p.byId('cleanupModalClose'));
    p.clock.advance(20);
    await opened();
    const fresh = p.byId('cleanupPreviewText').textContent;
    p.journal.late.splice(0).forEach((answer) => answer());
    await settle();
    assert.strictEqual(p.byId('cleanupPreviewText').textContent, fresh);
    p.leave();

    p = await keptPage('/app/settings/#facets');
    p.journal.mode = 'late';
    await CHANGES['a facet added'].press(p);
    await settle();
    p.byId('facetCreateModal')._closeAccessible();
    p.press(p.qa('.facets-list-action')[0]);
    await settle();
    p.byId('facetCreateName').value = 'another';
    p.journal.mode = null;
    p.journal.late.splice(0).forEach((answer) => answer());
    await settle();
    assert.deepStrictEqual([p.byId('facetCreateModal').style.display, p.byId('facetCreateName').value], ['block', 'another']);
    assert.ok(p.byId('facetsList').textContent.includes('lab new'), 'the list has it');
    p.leave();
  });

  await test('a facet of that title that was there before does not stand for the one just asked for', async () => {
    const p = await keptPage('/app/settings/#facets', (kept) => { kept.facets[1].title = 'lab new'; });
    p.journal.mode = 'none';
    await CHANGES['a facet added'].press(p);
    await settle();
    assert.ok(p.said().includes(p.unsettled('unconfirmed')));
    p.leave();
  });

  await test('of two reads of a list, the older one landing last is not drawn', async () => {
    let p = await keptPage('/app/settings/#facets');
    let out = heldReads(p, '/app/settings/api/facets?all=true');
    const again = async () => { await openSection(p, 'profile'); await openSection(p, 'facets'); };
    await again();
    await again();
    assert.strictEqual(out.length, 2);
    const facets = (title) => ({ facets: p.journal.kept.facets.map((facet) => ({ ...facet, title })) });
    out[1].answer(facets('newer'));
    await settle();
    out[0].answer(facets('older'));
    await settle();
    assert.ok(p.byId('facetsList').textContent.includes('newer') && !p.byId('facetsList').textContent.includes('older'));
    p.leave();

    p = await keptPage(`/app/settings/${CHANGES['a clue kept out'].at}`);
    const url = '/app/settings/api/facets/clues';
    out = heldReads(p, url);
    const roster = (clues) => ({
      cap: 20, active_facet_count: 2, muted_facets: [],
      facets: p.journal.kept.facets.map((facet) => ({ ...facet, attached_count: 1, has_principal: false, listed: clues.map(clueIn), waiting: [], shared: [] })),
    });
    await CHANGES['a clue kept out'].press(p);
    await settle();
    p.window.solRouter.navigate('/app/settings/facets/home#clues');
    await settle();
    assert.strictEqual(out.length, 2);
    out[1].answer(roster(['Newer']));
    await settle();
    out[0].answer(roster(['Older']));
    await settle();
    const names = () => p.qa('#facetCluesListed .clues-row-name').map((el) => el.textContent).join(' ');
    assert.strictEqual(names(), 'Newer');
    p.leave();
  });

  await test("a recover that says it didn't is not told as recovered, unless the facet is back", async () => {
    for (const back of [false, true]) {
      const p = await keptPage(`/app/settings/${CHANGES['a facet put in the trash'].at}`);
      const [gone] = p.journal.kept.facets;
      await CHANGES['a facet put in the trash'].press(p);
      await settle();
      const recover = p.notices.at(-1).buttons[0];
      p.leave();
      p.holds.unshift((call) => {
        if (call.url !== '/app/settings/api/trash/recover') return false;
        if (back) { p.journal.kept.facets.push(gone); leftTrash(p.journal.kept, 'recovered', 'gone-facet', 'facet'); }
        Promise.resolve().then(() => call.answer({ done: [], failed: [{ id: 'gone-facet', reason: 'gone' }] }));
        return true;
      });
      recover.onClick();
      await settle();
      const words = p.window.JournalI18n.render('journal.window.settings.facet.receipt.recovered');
      assert.strictEqual(p.notices.at(-1).title === words, back, p.notices.at(-1).title);
    }
  });

  await test('after a saved change whose list cannot be read again, what was drawn stays', async () => {
    const lists = {
      'an activity added': [`/app/settings/api/facet/${SLUG}/activities`, (p) => p.qa('#attachedActivitiesList .activity-item').length],
      'a clue kept out': ['/app/settings/api/facets/clues', (p) => p.qa('#facetCluesListed .clues-row-name').length],
      'an erase': ['/app/settings/api/storage/removals', (p) => p.byId('removalHistoryList').children.length],
    };
    for (const [name, [url, rows]] of Object.entries(lists)) {
      const p = await keptPage(`/app/settings/${CHANGES[name].at}`, (kept) => {
        kept.removals.entries.push({ id: 'gone-1', operation: 'op', event: 'removed', at: '2026-07-10T12:00:00Z', action: 'faces_wipe', surface: 'web', unit: { kind: 'faces' } });
      });
      const before = rows(p);
      const reads = p.reads(url).length;
      unanswered(p, url);
      await CHANGES[name].press(p);
      await readsOver(p);
      assert.strictEqual(p.journal.commits.length, 1);
      assert.ok(p.reads(url).length > reads, `${name}: read again`);
      assert.ok(before > 0 && rows(p) === before, `${name}: ${before}, then ${rows(p)}`);
      p.leave();
    }
  });

  await test("an activity already gone is as removed as one the journal takes out, and an answer for the facet before draws nothing on this one", async () => {
    let p = await keptPage(`/app/settings/${CHANGES['an activity taken out'].at}`);
    p.journal.kept.activities.shift();
    p.journal.mode = 'refuse';
    p.journal.refusal = [{ error: 'the journal says why', reason_code: 'activity_not_found' }, 404];
    await CHANGES['an activity taken out'].press(p);
    await settle();
    assert.ok(CHANGES['an activity taken out'].shows(p) && !p.said().includes('the journal says why'));
    p.leave();

    p = await keptPage(`/app/settings/${CHANGES['an activity added'].at}`);
    p.journal.mode = 'late';
    await CHANGES['an activity added'].press(p);
    p.window.solRouter.navigate('/app/settings/facets/home#activities');
    await settle();
    const url = `/app/settings/api/facet/${SLUG}/activities`;
    const reads = p.reads(url).length;
    p.journal.late.splice(0).forEach((answer) => answer());
    await settle();
    assert.strictEqual(p.reads(url).length, reads);
    p.leave();
  });

  await test("a wrong PIN is said to be wrong, keeps the new one typed, and isn't taken for access that ended", async () => {
    const p = await keptPage('/app/settings/#lock');
    p.journal.mode = 'refuse';
    p.journal.refusal = [{ error: 'not that one', reason_code: 'wrong_pin' }, 401];
    await CHANGES['the PIN'].press(p);
    await settle();
    assert.deepStrictEqual([p.byId('pinResult').textContent, p.byId('pinCurrent').value, p.byId('pinNew').value], ['not that one', '', '22']);
    assert.strictEqual(p.reads('/api/shell').length, 0);
    p.leave();
  });

  // ---- what a lost reply is compared with

  // Once a change has been sent, reads of `url` fail for good, until the hold
  // is taken off: nothing can vouch for the change.
  const blindAfter = (p, url) => {
    const hold = (call) => {
      if (call.method !== 'GET' || call.url !== url || !p.journal.sent.length) return false;
      Promise.resolve().then(() => call.answer({ error: 'unreadable' }, 500));
      return true;
    };
    p.holds.unshift(hold);
    return () => p.holds.splice(p.holds.indexOf(hold), 1);
  };
  await test('clearing a pinned description restores the suggestion even if its log fails', async () => {
    for (const blind of [false, true]) {
      const p = await keptPage('/app/settings/facets/' + SLUG, kept => {
        Object.assign(kept.facets[0], { description: 'pinned', description_suggestion: 'suggested' });
      });
      if (blind) blindAfter(p, '/app/settings/api/facet/' + SLUG);
      p.journal.mode = 'held';
      const input = p.byId('facetDescInput');
      input.select = () => {};
      p.press(p.byId('facetDescDisplay'));
      input.value = '';
      p.doc.dispatch(input, { type: 'blur', bubbles: false });
      await settle();
      assert.strictEqual(p.journal.kept.facets[0].description, '');
      // GET projects the automatic text in place of the empty stored value.
      Object.assign(p.journal.kept.facets[0], { description: 'suggested', description_automatic: true });
      p.journal.sent[0].answer({ ...historyFailure, saved_fields: ['description'], history_unconfirmed: ['description'] }, 500);
      await settle();
      checkHistory(p);
      assert.strictEqual(p.byId('facetDescDisplay').textContent, 'suggested');
      assert.ok(!p.byId('facetDescKeep').hidden);
      assert.ok(!p.said().includes(p.unsettled('unconfirmed')));
      assert.strictEqual(p.journal.sent.length, 1);
      p.leave();
    }
  });

  await test('a saved change still has its receipt when the next read fails', async () => {
    const p = await keptPage('/app/settings/#vision');
    blindAfter(p, '/app/settings/api/config');
    p.journal.mode = 'commit-history';
    tick(p, p.byId('facesEnabled'));
    await settle();
    checkHistory(p);
    assert.ok(!p.byId('facesEnabled').checked && !p.byId('facesEnabled').disabled);
    assert.ok(!p.said().includes(p.unsettled('unconfirmed')));
    p.leave();
  });

  const HISTORY = '/app/settings/api/storage/removals';
  const FACETS = '/app/settings/api/facets?all=true';
  const done = async (p, name) => { await CHANGES[name].press(p); await settle(); await waited(p); };
  const pageOf = (name, given = CHANGES[name].given) => keptPage(`/app/settings/${CHANGES[name].at}`, given);
  const unsure = (p, name) => p.said().includes(CHANGES[name]?.unsure ? CHANGES[name].unsure(p) : p.unsettled('unconfirmed'));

  await test('what changed elsewhere since the page last read it does not stand for the change just made', async () => {
    const cases = {
      'a facet added': (kept) => kept.facets.push({ ...kept.facets[1], id: 'f8', name: 'lab-other', title: 'lab new' }),
      'erasing faces': (kept) => kept.removals.entries.unshift({ id: 'gone-other', event: 'removed', action: 'faces_wipe', surface: 'cli', at: '2026-07-10T12:00:00Z', unit: { kind: 'faces' } }),
      'a facet put in the trash': (kept) => { kept.trash.items.unshift({ ...trashItem('older'), kind: 'facet', name: SLUG, trashed_at: '2026-07-01T12:00:00Z' }); },
    };
    for (const [name, elsewhere] of Object.entries(cases)) {
      const p = await pageOf(name);
      elsewhere(p.journal.kept);
      p.journal.mode = 'none';
      if (name === 'a facet put in the trash') p.holds.unshift((call) => { if (call.method === 'DELETE') p.journal.kept.facets.shift(); return false; });
      await done(p, name);
      assert.strictEqual(p.journal.sent.length, 1, name);
      assert.ok(unsure(p, name), name);
      p.leave();
    }
  });

  await test('faces erased while the owner is being asked are not taken for the erase that follows', async () => {
    const name = 'erasing faces';
    const p = await pageOf(name);
    p.journal.mode = 'none';
    await done(p, name);
    p.window.SolQuestion.ask = async () => { p.journal.kept.removals.entries.unshift({ id: 'gone-other', event: 'removed', unit: { kind: 'faces' } }); return true; };
    await done(p, name);
    assert.strictEqual(p.journal.sent.length, 2);
    assert.strictEqual(p.byId('facesClearResult').firstChild.textContent, p.unsettled('unconfirmed'));
    p.leave();
  });

  await test('a PIN changed elsewhere since it was read is not changed again, and the page says so', async () => {
    for (const mode of [null, 'none']) {
      const p = await pageOf('the PIN');
      p.journal.kept.pin = { ...p.journal.kept.pin, revision: 'rev-other' };
      p.journal.mode = mode;
      await done(p, 'the PIN');
      assert.strictEqual(p.journal.sent.length, 0);
      assert.deepStrictEqual([p.window.solDashboardLock.changes.length, p.byId('pinResult').textContent], [0, p.window.JournalI18n.render('journal.window.settings.pin.conflict')]);
      p.leave();
    }
  });

  await test('gone from the trash is not enough: an erase and a recover are each told only by their own', async () => {
    for (const [name, other] of [['an erase', 'recovered'], ['a recover', 'erased'], ['an empty trash', 'recovered']]) {
      const p = await pageOf(name);
      p.journal.mode = 'none';
      p.holds.unshift((call) => {
        if (call.method === 'POST') p.journal.kept.trash.items.slice().forEach((item) => { if (name === 'an empty trash' || item.id === 't2') leftTrash(p.journal.kept, other, item.id); });
        return false;
      });
      await done(p, name);
      assert.ok(unsure(p, name), name);
      p.leave();
    }
    // The receipt's recover, for a facet that was erased and made again.
    const p = await pageOf('a facet put in the trash');
    const [gone] = p.journal.kept.facets;
    await done(p, 'a facet put in the trash');
    const recover = p.notices.at(-1).buttons[0];
    p.leave();
    p.journal.mode = 'none';
    leftTrash(p.journal.kept, 'erased', 'gone-facet', 'facet');
    p.journal.kept.facets.push(gone);
    recover.onClick();
    await settle();
    assert.strictEqual(p.notices.at(-1).title, p.window.JournalI18n.render('journal.window.settings.consent.facet.delete.copy.title.your.journal.didn.t.answer'));
  });

  // As the journal's own erase and recover answer: an erase of what isn't in the
  // trash any more counts as done, with nothing recorded and the backups not asked.
  const actsAsJournal = (p) => {
    p.asked = [];
    p.window.BackupErase.chosen = () => p.ticked === true;
    p.window.BackupErase.receipt = (_choice, n) => (p.ticked ? `and ${n} from the backups` : '');
    p.holds.unshift((call) => {
      const [, act] = call.url.match(/\/api\/trash\/(erase|recover|empty)$/) || [];
      if (call.method !== 'POST' || !act || p.journal.mode !== null) return false;
      const { ids, backups } = JSON.parse(call.body);
      const { kept } = p.journal;
      p.journal.sent.push(call);
      p.meanwhile?.();
      const answer = { done: [], failed: [] };
      for (const id of ids || kept.trash.items.map((item) => item.id)) {
        const there = kept.trash.items.some((item) => item.id === id);
        if (there) leftTrash(kept, act === 'recover' ? 'recovered' : 'erased', id);
        if (there && backups) p.asked.push(id);
        if (there || act !== 'recover') answer.done.push(id);
        else answer.failed.push({ id, reason: 'gone' });
      }
      Promise.resolve().then(() => call.answer(answer));
      return true;
    });
  };
  const trashCount = (p, act, n) => p.window.JournalI18n.render(`journal.window.settings.trash.${act}.segment.count`, [['quantity', p.window.JournalI18n.cardinalQuantity(n)], ['count', String(n)]]);
  const goneOne = (p) => p.window.JournalI18n.render('journal.window.settings.consent.trash.copy.goneone.that.s.no.longer.in.the');

  await test('what left the trash before a press is not sent, and is told as the history has it, with no word of the backups', async () => {
    for (const [name, how, act] of [['an erase', 'recovered', 'recover'], ['an erase', 'erased', 'erase'], ['a recover', 'erased', 'erase'], ['a recover', 'recovered', 'recover'], ['an empty trash', 'recovered', 'recover']]) {
      const p = await pageOf(name);
      actsAsJournal(p);
      p.ticked = true;
      const left = name === 'an empty trash' ? ['t1', 't2', 't3'] : ['t2'];
      left.forEach((id) => leftTrash(p.journal.kept, how, id));
      await done(p, name);
      assert.strictEqual(p.journal.sent.length, 0, `${name}: ${how}`);
      assert.strictEqual(lineOf(p, 'trashResult'), trashCount(p, act, left.length), `${name}: ${how}`);
      p.leave();
    }
    // Nothing in the history says which.
    const p = await pageOf('an erase');
    p.journal.kept.trash.items.splice(1, 1);
    await done(p, 'an erase');
    assert.deepStrictEqual([p.journal.sent.length, lineOf(p, 'trashResult')], [0, goneOne(p)]);
    p.leave();
  });

  await test('of several picked, only those still in the trash are sent, and each is told as what became of it', async () => {
    const p = await pageOf('an erase');
    actsAsJournal(p);
    tick(p, p.qa('#trashList input[type="checkbox"]')[0]);
    leftTrash(p.journal.kept, 'recovered', 't1');
    await done(p, 'an erase');
    assert.deepStrictEqual(p.journal.sent.map((call) => JSON.parse(call.body).ids), [['t2']]);
    assert.strictEqual(lineOf(p, 'trashResult'), `${trashCount(p, 'erase', 1)} ${trashCount(p, 'recover', 1)}`);
    p.leave();
  });

  await test("an erase answered as done is told as erased only where the history says so: recovered after the last look, or with nothing to say it", async () => {
    for (const how of ['recovered', 'replacing', 'unsaid', 'unreadable']) {
      const p = await pageOf('an erase');
      actsAsJournal(p);
      p.ticked = true;
      const { kept } = p.journal;
      p.meanwhile = () => {
        if (how === 'recovered' || how === 'replacing') leftTrash(kept, 'recovered', 't2');
        // What the recover replaced is recorded under the same item.
        if (how === 'replacing') kept.removals.entries.push({ ...kept.removals.entries[0], id: 'op-erased-t2-u2', event: 'erased' });
        if (how === 'unsaid') kept.trash.items.splice(1, 1);
      };
      const seen = how === 'unreadable' ? blindAfter(p, HISTORY) : null;
      await done(p, 'an erase');
      assert.deepStrictEqual([p.journal.sent.length, p.asked.length], [1, how === 'unreadable' ? 1 : 0], how);
      assert.strictEqual(lineOf(p, 'trashResult'), how === 'unsaid' || how === 'unreadable' ? goneOne(p) : trashCount(p, 'recover', 1), how);
      seen?.();
      p.leave();
    }
    const p = await pageOf('an empty trash');
    actsAsJournal(p);
    p.meanwhile = () => leftTrash(p.journal.kept, 'recovered', 't3');
    await done(p, 'an empty trash');
    assert.strictEqual(lineOf(p, 'trashResult'), `${trashCount(p, 'erase', 2)} ${trashCount(p, 'recover', 1)}`);
    p.leave();
  });

  await test('an erase after a recover, or after an erase without the backups, that was made after all says what that one did', async () => {
    for (const [before, act] of [['a recover', 'recover'], ['an erase', 'erase']]) {
      const p = await pageOf(before);
      actsAsJournal(p);
      p.journal.mode = 'none';
      await done(p, before);
      p.journal.commit(p.journal.sent[0]);
      p.journal.mode = null;
      p.ticked = true;
      await done(p, 'an erase');
      assert.deepStrictEqual([p.journal.sent.length, p.asked, p.window.SolQuestion.asked], [1, [], 0], before);
      assert.strictEqual(lineOf(p, 'trashResult'), trashCount(p, act, 1), before);
      p.leave();
    }
  });

  await test('a stretch of time in the trash is told as erased once every part of it is', async () => {
    for (const whole of [true, false]) {
      const p = await pageOf('an erase', (kept) => { kept.trash.items[1] = { ...trashItem('t2'), kind: 'stretch', ids: ['20261101T070000000Z-aa', '20261101T070000000Z-bb'], imports: [], kinds: [], from: '2026-11-01T07:00:00', to: '2026-11-01T08:00:00' }; });
      p.journal.mode = 'none';
      p.holds.unshift((call) => {
        if (call.method === 'POST') {
          leftTrash(p.journal.kept, 'erased', '20261101T070000000Z-aa');
          leftTrash(p.journal.kept, whole ? 'erased' : 'recovered', '20261101T070000000Z-bb');
          p.journal.kept.trash.items = p.journal.kept.trash.items.filter((item) => item.id !== 't2');
        }
        return false;
      });
      await done(p, 'an erase');
      assert.strictEqual(unsure(p, 'an erase'), !whole);
      p.leave();
    }
  });

  await test('a facet that left the journal without this press erasing it is not told as erased', async () => {
    for (const erased of [true, false]) {
      const p = await pageOf('a facet put in the trash');
      p.journal.mode = 'none';
      p.holds.unshift((call) => {
        if (call.method !== 'DELETE') return false;
        p.journal.kept.facets.shift();
        if (erased) leftTrash(p.journal.kept, 'erased', 'gone-facet', 'facet');
        return false;
      });
      p.press(p.byId('facetDeleteBtn'));
      p.press(p.byId('facetDeleteModalErase'));
      p.press(p.byId('facetDeleteModalEraseConfirm'));
      await settle();
      assert.strictEqual(p.journal.sent.length, 1);
      const words = p.window.JournalI18n.render('journal.window.settings.consent.facet.delete.copy.title.your.journal.didn.t.answer');
      assert.strictEqual(p.notices.at(-1).title === words, !erased, p.notices.at(-1).title);
      p.leave();
    }
  });

  await test('a download that finished, or stopped by itself, is not told as cancelled', async () => {
    const speech = (kept) => kept.transcribe.speech_packs.packs[0];
    const ended = { state: 'ready', usable_now: true, update_status: 'none', operation_id: 'op:2' };
    const cases = [
      ['a speech download stopped', speech, ended],
      ['a speech download stopped', speech, { state: 'failed_integrity', operation_id: null }],
      ['a text download stopped', (kept) => kept.ocr, { state: 'ready', operation_id: null }],
      ['a text download stopped', (kept) => kept.ocr, { state: 'failed', operation_id: null }],
    ];
    for (const [name, pack, now] of cases) {
      const p = await pageOf(name);
      p.journal.mode = 'none';
      p.holds.unshift((call) => { if (call.method === 'POST') Object.assign(pack(p.journal.kept), now); return false; });
      await done(p, name);
      assert.ok(unsure(p, name), `${name}: ${now.state}`);
      p.leave();
    }
    // An update that finished reads the same as one that was stopped.
    const p = await pageOf(cases[0][0], (kept) => Object.assign(speech(kept), ended, { update_status: 'downloading' }));
    p.journal.mode = 'commit-no-answer';
    p.holds.unshift((call) => { if (call.method === 'POST') Object.assign(speech(p.journal.kept), ended); return false; });
    await done(p, cases[0][0]);
    assert.ok(unsure(p, cases[0][0]));
    p.leave();
  });

  await test('a pack already as asked for, after a reply that got lost, is told as such', async () => {
    for (const [name, pack] of [['a speech download', (kept) => kept.transcribe.speech_packs.packs[0]], ['a text download', (kept) => kept.ocr]]) {
      const p = await pageOf(name);
      p.journal.mode = 'commit-no-answer';
      p.holds.unshift((call) => { if (call.method === 'POST') Object.assign(pack(p.journal.kept), { state: 'downloading', operation_id: null }); return false; });
      await done(p, name);
      assert.ok(!unsure(p, name) && CHANGES[name].shows(p), name);
      p.leave();
    }
  });

  await test('an activity or an entity already there under that name: an activity is told only when it is as typed', async () => {
    let p = await pageOf('an activity of their own', (kept) => kept.activities.push(activityIn('gardening', { description: 'as it was' })));
    p.journal.mode = 'none';
    await done(p, 'an activity of their own');
    assert.ok(unsure(p, 'an activity of their own'));
    p.leave();
    p = await pageOf('an activity of their own', (kept) => kept.activities.push(activityIn('gardening', { description: '' })));
    p.journal.mode = 'none';
    await done(p, 'an activity of their own');
    assert.ok(!unsure(p, 'an activity of their own'));
    p.leave();
  });

  // ---- a press on what an earlier one had already done

  await test('emptying the trash again, after an empty nobody could vouch for, empties what came since', async () => {
    const name = 'an empty trash';
    const p = await pageOf(name);
    p.journal.mode = 'commit-no-answer';
    const seen = blindAfter(p, HISTORY);
    await done(p, name);
    assert.ok(unsure(p, name));
    seen();
    p.journal.mode = null;
    p.journal.kept.trash.items.push(trashItem('t9'));
    await openSection(p, 'storage');
    await openSection(p, 'trash');
    assert.strictEqual(p.qa('#trashList input[type="checkbox"]').length, 1);
    await done(p, name);
    assert.deepStrictEqual([p.journal.sent.length, p.journal.kept.trash.items.length], [2, 0]);
    assert.ok(CHANGES[name].shows(p));
    p.leave();
  });

  await test('erasing faces again, after an erase nobody could vouch for, erases again and never says that nothing was there', async () => {
    const name = 'erasing faces';
    const p = await pageOf(name);
    p.journal.mode = 'commit-no-answer';
    const seen = blindAfter(p, HISTORY);
    await done(p, name);
    assert.ok(unsure(p, name));
    seen();
    p.journal.mode = null;
    p.holds.unshift((call) => {
      if (call.method !== 'POST') return false;
      p.journal.sent.push(call);
      Promise.resolve().then(() => call.answer({ removed: 0 }));
      return true;
    });
    await done(p, name);
    assert.strictEqual(p.journal.sent.length, 2);
    assert.strictEqual(p.byId('facesClearResult').textContent, p.window.JournalI18n.render('journal.window.settings.settings.description.face.data.erased'));
    p.leave();
  });

  await test('a test notice or a list of originals asked for again, after one answered once the page had gone, is made again', async () => {
    const presses = {
      notices: (p) => p.press(p.byId('notice-test')),
      storage: async (p) => {
        p.press(p.byId('cleanupNowBtn'));
        p.clock.advance(20);
        await settle();
        p.press(p.byId('cleanupPreviewBtn'));
      },
    };
    for (const [section, press] of Object.entries(presses)) {
      const p = await keptPage('/app/settings/#profile');
      p.context.Notification = { permission: 'granted' };
      const asked = async () => {
        await p.arrive(`/app/settings/#${section}`);
        await settle();
        await press(p);
        await settle();
      };
      p.leave();
      p.journal.mode = 'late';
      await asked();
      for (let i = 0; i < 12; i += 1) { p.clock.advance(31000); await settle(); }
      assert.ok(p.said().includes(p.unsettled('unconfirmed')), section);
      p.leave();
      p.journal.late.splice(0).forEach((answer) => answer());
      await settle();
      p.journal.mode = null;
      await asked();
      assert.strictEqual(p.journal.sent.length, 2, section);
      assert.ok(!p.said().includes(p.unsettled('unconfirmed')), section);
      p.leave();
    }
  });

  // ---- an ending that comes after it was said that nothing can vouch for it

  await test('a refusal that comes late still says why', async () => {
    for (const name of ['a rule added', 'a kind of screen', 'a clue moved', 'a recover', 'logs deleted now']) {
      const p = await pageOf(name);
      p.holds.unshift((call) => {
        if (call.method === 'GET' || (call.body && JSON.parse(call.body).dry_run)) return false;
        p.journal.sent.push(call);
        p.journal.late.push(() => call.answer({ error: 'the journal says why', reason_code: 'invalid_request' }, 400));
        return true;
      });
      await done(p, name);
      for (let i = 0; i < 12; i += 1) { p.clock.advance(31000); await settle(); }
      assert.ok(unsure(p, name), name);
      const words = CHANGES[name].reason ? CHANGES[name].reason(p, 'refuse') : 'the journal says why';
      assert.ok(!p.said().includes(words), name);
      p.journal.late.forEach((answer) => answer());
      await settle();
      assert.ok(p.said().includes(words), name);
      p.leave();
    }
  });

  await test("logs or a clue done after all: the dialog closes and the doubt goes, but not over a dialog opened since", async () => {
    let p = await pageOf('a clue kept out');
    p.journal.mode = 'late';
    await done(p, 'a clue kept out');
    for (let i = 0; i < 4; i += 1) { p.clock.advance(31000); await settle(); }
    assert.ok(p.main.textContent.includes(p.unsettled('unconfirmed')));
    p.journal.late.forEach((answer) => answer());
    await settle();
    assert.ok(CHANGES['a clue kept out'].shows(p) && !p.main.textContent.includes(p.unsettled('unconfirmed')));
    p.leave();

    for (const again of [false, true]) {
      p = await pageOf('logs deleted now');
      p.journal.mode = 'late';
      await done(p, 'logs deleted now');
      for (let i = 0; i < 12; i += 1) { p.clock.advance(31000); await settle(); }
      if (again) {
        p.press(p.byId('cleanupLogsModalClose'));
        p.clock.advance(20);
        p.press(p.byId('cleanupLogsBtn'));
      }
      p.journal.late.forEach((answer) => answer());
      await settle();
      assert.strictEqual(p.byId('cleanupLogsModal').style.display !== 'none', again);
      p.leave();
    }
  });

  await test("a recover refused late, while an erase is out, is told on its own and leaves the erase's line", async () => {
    const p = await pageOf('a recover');
    p.journal.mode = 'late';
    await done(p, 'a recover');
    for (let i = 0; i < 12; i += 1) { p.clock.advance(31000); await settle(); }
    assert.ok(unsure(p, 'a recover'));
    tick(p, p.qa('#trashList input[type="checkbox"]').find((el) => el.dataset.trashId === 't2'));
    tick(p, p.qa('#trashList input[type="checkbox"]')[0]);
    p.press(p.byId('trashEraseBtn'));
    await settle();
    p.press(p.byId('trashConfirmErase'));
    await settle();
    const [first] = p.journal.sent;
    first.answer({ error: 'the journal says why', reason_code: 'invalid_request_value' }, 400);
    await settle();
    assert.ok(p.notices.some((notice) => JSON.stringify(notice).includes('the journal says why')));
    assert.strictEqual(p.byId('trashEraseBtn').getAttribute('aria-busy'), 'true');
    p.leave();
  });

  // ---- the owner has moved on when the ending comes

  await test('text typed after the press stays where it is, and what was sent is still drawn', async () => {
    const addClue = async (p) => {
      p.press(p.byId('facetCluesAddBtn'));
      await settle();
      p.byId('facetCluesAddInput').value = 'Dana';
      p.doc.dispatch(p.byId('facetCluesAddInput'), { type: 'input' });
      p.press(p.qa('#facetCluesAddPanel .clues-add-match .save-color-btn').at(-1));
    };
    const TABLE = {
      'a facet added': ['facetCreateName', CHANGES['a facet added'].press, (p) => p.byId('facetCreateModal').style.display === 'block' && p.byId('facetsList').textContent.includes('lab new'), 'facet.create.created.this.facet'],
      'an activity of their own': ['customActivityName', CHANGES['an activity of their own'].press, (p) => p.byId('customActivityModal').style.display === 'block' && CHANGES['an activity of their own'].shows(p), 'activity.create.created.an.activity'],
      'a clue kept out': ['facetCluesAddInput', addClue, (p) => !p.byId('facetCluesAddPanel').hidden && p.qa('#facetCluesListed .clues-row-name').at(-1).textContent === 'Dana'],
    };
    for (const [name, [field, press, drawn, made]] of Object.entries(TABLE)) {
      const p = await keptPage(`/app/settings/${CHANGES[name].at}`);
      const address = () => new URL(p.entry().url).pathname;
      const before = address();
      p.journal.mode = 'late';
      await press(p);
      await settle();
      const sent = p.byId(field).value.trim();
      p.byId(field).value = 'typed since';
      p.journal.late.forEach((answer) => answer());
      await settle();
      assert.ok(drawn(p), field);
      // The dialog that stays open doesn't show what was made.
      assert.deepStrictEqual(p.notices.map(({ title, message }) => [title, message]),
        made ? [[p.window.JournalI18n.render(`journal.window.settings.facet.action.labels.${made}`), sent]] : [], name);
      assert.deepStrictEqual([p.byId(field).value, address()], ['typed since', before]);
      p.leave();
    }
  });

  await test('what was picked while another change was out stays picked', async () => {
    let p = await keptPage(`/app/settings/${CHANGES['a clue moved'].at}`);
    const picks = () => p.qa('#facetCluesListed input[type="checkbox"]').map((box) => box.checked);
    p.press(p.byId('facetCluesSelectBtn'));
    await settle();
    tick(p, p.qa('#facetCluesListed input[type="checkbox"]')[0]);
    await settle();
    p.journal.mode = 'late';
    await CHANGES['a clue moved'].press(p);
    await settle();
    tick(p, p.qa('#facetCluesListed input[type="checkbox"]')[1]);
    p.journal.late.forEach((answer) => answer());
    await settle();
    assert.ok(CHANGES['a clue moved'].shows(p));
    assert.deepStrictEqual(picks(), [true]);
    p.leave();

    p = await keptPage('/app/settings/#trash');
    const box = (id) => p.qa('#trashList input[type="checkbox"]').find((el) => el.dataset.trashId === id);
    p.journal.mode = 'late';
    await CHANGES['a recover'].press(p);
    await settle();
    tick(p, box('t3'));
    p.journal.late.forEach((answer) => answer());
    await settle();
    assert.deepStrictEqual([box('t2') === undefined, box('t3').checked, box('t1').checked], [true, true, false]);
    p.leave();
  });

  await test('a second choice about clues goes after the first, and what never went when the page is left is named', async () => {
    const pickAll = async (p) => {
      p.press(p.byId('facetCluesSelectBtn'));
      await settle();
      tick(p, p.byId('facetCluesPickAll'));
      await settle();
    };
    let p = await keptPage(`/app/settings/${CHANGES['a clue moved'].at}`);
    await pickAll(p);
    p.journal.mode = 'late';
    await CHANGES['a clue kept out'].press(p);
    await settle();
    await CHANGES['a clue moved'].press(p);
    await settle();
    assert.strictEqual(p.journal.sent.length, 1);
    p.journal.mode = null;
    p.journal.late.forEach((answer) => answer());
    await settle();
    await settle();
    assert.deepStrictEqual(p.journal.sent.map((call) => call.method), ['DELETE', 'DELETE', 'POST', 'POST'], 'all of the first, then the second');
    p.leave();

    p = await keptPage(`/app/settings/${CHANGES['a clue moved'].at}`);
    await pickAll(p);
    p.journal.mode = 'late';
    await CHANGES['a clue kept out'].press(p);
    await settle();
    p.leave();
    p.journal.late.forEach((answer) => answer());
    await settle();
    assert.strictEqual(p.journal.sent.length, 1);
    assert.deepStrictEqual(p.notices.map(({ title, message, action }) => [title, message, action]), [[p.unsettled('not_sent'), 'Bob', `/app/settings/facets/${SLUG}#clues`]]);
  });

  await test('logs can be deleted only as they were listed: other days picked meanwhile have to be listed first', async () => {
    const p = await keptPage(`/app/settings/${CHANGES['logs deleted now'].at}`);
    const confirm = p.byId('cleanupLogsConfirmBtn');
    for (const [ending, listed] of [['refused', false], ['saved', false], ['refused', true], ['saved', true]]) {
      p.journal.sent.length = 0;
      p.journal.late.length = 0;
      p.journal.kept.logs = 4;
      p.journal.mode = null;
      if (p.byId('cleanupLogsModal').style.display !== 'block') p.press(p.byId('cleanupLogsBtn'));
      p.clock.advance(20);
      p.press(p.byId('cleanupLogsPreviewBtn'));
      await settle();
      p.journal.mode = 'late';
      p.press(confirm);
      await settle();
      p.byId('cleanupLogsDaysInput').value = '60';
      p.doc.dispatch(p.byId('cleanupLogsDaysInput'), { type: 'input' });
      if (listed) p.press(p.byId('cleanupLogsPreviewBtn'));
      await settle();
      if (ending === 'saved') p.journal.late.forEach((answer) => answer());
      else p.journal.sent[0].answer({ error: 'the journal says why', reason_code: 'invalid_request_value' }, 400);
      await settle();
      assert.deepStrictEqual([confirm.disabled, confirm.getAttribute('aria-busy'), p.byId('cleanupLogsModal').style.display], [!listed, null, 'block'], `${ending}, ${listed}`);
      assert.strictEqual(confirm.textContent, p.window.JournalI18n.render('journal.window.settings.button.label.delete.logs'));
    }
    p.leave();
  });

  await test('an ending takes no focus from where the owner is by then', async () => {
    for (const [name, elsewhere] of [['a speech download', 'field-transcribe-language'], ['a text download', 'field-name']]) {
      for (const refused of [false, true]) {
        for (const moved of [false, true]) {
          const p = await pageOf(name);
          p.journal.mode = 'late';
          CHANGES[name].press(p);
          await settle();
          if (moved) p.byId(elsewhere).focus();
          if (refused) p.journal.sent[0].answer({ error: 'no', reason_code: 'read_only' }, 409);
          else p.journal.late.forEach((answer) => answer());
          await settle();
          const { id, dataset } = p.doc.activeElement;
          assert.strictEqual(moved ? id : dataset.role, moved ? elsewhere : name === 'a text download' ? 'ocr-pack-status' : 'pack-status', `${name}, ${refused}`);
          p.leave();
        }
      }
    }
  });

  await test('a changed rule that was not saved is on the page with its text, also beside another being edited', async () => {
    const p = await keptPage('/app/settings/#vision');
    p.journal.mode = 'late';
    p.press(ruleAt(p, 0).text);
    ruleAt(p, 0).input.value = 'first now';
    p.doc.dispatch(ruleAt(p, 0).input, { type: 'blur', bubbles: false });
    await settle();
    p.press(ruleAt(p, 1).text);
    ruleAt(p, 1).input.value = 'being typed';
    p.journal.sent[0].answer({ error: 'the journal says why', reason_code: 'invalid_config_value' }, 400);
    await settle();
    assert.deepStrictEqual(unsavedRules(p), [['first now', 'the journal says why']]);
    assert.deepStrictEqual([ruleAt(p, 1).input.style.display, ruleAt(p, 1).input.value], ['block', 'being typed']);
    p.leave();
  });

  await test('a change that failed once another section is open is told in a notice that leads back', async () => {
    const names = Object.keys(CHANGES).filter((name) => CHANGES[name].at.startsWith('#'));
    for (const name of names) {
      for (const ending of ['refused', 'unconfirmed']) {
        const p = await pageOf(name);
        p.journal.mode = 'late';
        await CHANGES[name].press(p);
        p.clock.advance(600);
        await settle();
        if (!p.journal.sent.length) { p.leave(); continue; }
        await openSection(p, 'about');
        const notices = p.notices.length;
        if (ending === 'refused') p.journal.sent[0].answer(...(CHANGES[name].refusal || [{ error: 'the journal says why', reason_code: 'invalid_config_value' }, 400]));
        else p.journal.sent[0].fail(new TypeError('Failed to fetch'));
        await settle();
        await waited(p);
        const told = p.notices.slice(notices);
        assert.strictEqual(told.length, 1, `${name}, ${ending}: ${JSON.stringify(told)}`);
        if (ending === 'unconfirmed') assert.ok(JSON.stringify(told).includes(p.unsettled('unconfirmed')), name);
        assert.strictEqual(new URL(told[0].action || 'x:', 'http://journal.test').hash, CHANGES[name].at, `${name}, ${ending}: ${JSON.stringify(told)}`);
        p.leave();
      }
    }
  });

  // ---- reads that miss

  await test('what a read that got no answer leaves drawn is asked for again on the return', async () => {
    const TABLE = {
      notices: ['#notices', '/api/push/paired-alerts', 'a notice paused'],
      facets: ['#facets', FACETS, null],
      activities: [`facets/${SLUG}#activities`, `/app/settings/api/facet/${SLUG}/activities`, 'an activity added'],
      clues: [`facets/${SLUG}#clues`, '/app/settings/api/facets/clues', null],
      trash: ['#trash', '/app/settings/api/trash', null],
      history: ['#trash', HISTORY, null],
      voice: ['#profile', '/app/settings/api/transcribe/owner-voice', null, 'transcription'],
      packs: ['#transcription', '/app/settings/api/transcribe', 'automatic speech downloads'],
      text: ['#profile', '/app/settings/api/ocr-packs', 'the language'],
      figures: ['#storage', '/app/settings/api/storage', 'audio with no speech'],
    };
    for (const [name, [address, url, change, tab = address.split('#')[1]]] of Object.entries(TABLE)) {
      const p = await keptPage(`/app/settings/${address}`);
      const answer = unanswered(p, url);
      const reads = p.reads(url).length;
      if (change) await done(p, change);
      else {
        // Reading it anew, as opening its section or its tab does.
        if (address.startsWith('facets/')) await CHANGES['a clue kept out'].press(p);
        else { await openSection(p, 'guide'); await openSection(p, tab); }
      }
      await readsOver(p);
      assert.ok(p.reads(url).length > reads, `${name}: read`);
      const missed = p.reads(url).length;
      answer();
      p.window.appEvents.setLost(true);
      await settle();
      p.window.appEvents.setLost(false);
      await settle();
      assert.ok(p.reads(url).length > missed, `${name}: read again`);
      p.leave();
    }
  });

  await test('settings read again on a return, with no answer, stay as drawn', async () => {
    const p = makePage(env, '/app/settings/#profile', { answers: visionJournal().answers });
    p.holds.unshift((call) => {
      if (call.url !== '/app/settings/api/transcribe') return false;
      Promise.resolve().then(() => call.answer({ error: 'unreadable' }, 500));
      return true;
    });
    p.loadScripts();
    p.place();
    await p.mount();
    await readsOver(p);
    p.holds.shift();
    ['/app/settings/api/transcribe', '/app/settings/api/config'].forEach((url) => unanswered(p, url));
    const before = p.notices.length;
    const reads = p.reads('/app/settings/api/config').length;
    p.window.appEvents.setLost(true);
    p.window.appEvents.setLost(false);
    // One is read after the other.
    await readsOver(p);
    await readsOver(p);
    assert.ok(p.reads('/app/settings/api/config').length > reads);
    assert.deepStrictEqual([p.notices.length, p.byId('field-name').value], [before, 'owner']);
    p.leave();
  });

  await test('a change left behind while the page reads what it needs is not sent, and a notice says so', async () => {
    for (const [name, url] of [['erasing faces', HISTORY], ['a facet added', FACETS], ['the PIN', '/api/dashboard-lock']]) {
      const p = await pageOf(name);
      const out = heldReads(p, url);
      await CHANGES[name].press(p);
      await settle();
      assert.strictEqual(out.length, 1, name);
      p.leave();
      out.forEach((call) => call.answer(name === 'the PIN' ? p.journal.kept.pin : { entries: [], facets: [] }));
      await settle();
      assert.strictEqual(p.journal.sent.length, 0, name);
      // The shared helper's own notice, which leads to the page.
      assert.deepStrictEqual(p.notices.map((notice) => [notice.title, notice.action.split('#')[0]]), [[p.unsettled('not_sent'), '/app/settings/']], name);
    }
  });

  await test('a change whose first read gets no answer is not sent, and one whose first read fails is, with nothing to vouch for it', async () => {
    for (const [name, url] of [['erasing faces', HISTORY], ['a facet added', FACETS]]) {
      let p = await pageOf(name);
      unanswered(p, url);
      await done(p, name);
      await readsOver(p);
      assert.strictEqual(p.journal.sent.length, 0, name);
      assert.ok(p.said().includes(p.unsettled('not_sent')), name);
      p.leave();
      p = await pageOf(name);
      p.holds.unshift((call) => {
        if (call.method !== 'GET' || call.url !== url || p.journal.sent.length) return false;
        Promise.resolve().then(() => call.answer({ error: 'unreadable' }, 500));
        return true;
      });
      p.journal.mode = 'commit-no-answer';
      await done(p, name);
      assert.strictEqual(p.journal.sent.length, 1, name);
      assert.ok(unsure(p, name), name);
      p.leave();
    }
  });

  // ---- a change that never left, and one a lock covered

  await test('after a change that never left, no control is busy or off, and each shows what the journal has', async () => {
    for (const [name, change] of Object.entries(CHANGES)) {
      const p = await pageOf(name);
      const off = () => p.main.querySelectorAll('button, input, select').filter((el) => el.disabled && el.id).map((el) => el.id);
      const offBefore = off();
      p.window.SolWrites.settle = async () => ({ state: 'not_sent' });
      await done(p, name);
      assert.strictEqual(p.main.querySelectorAll('[aria-busy="true"]').length, 0, `${name}: busy`);
      assert.deepStrictEqual(off().filter((id) => !offBefore.includes(id)), [], `${name}: off`);
      assert.ok(p.said().includes(p.unsettled('not_sent')), `${name}: said`);
      assert.ok(!change.keeps || change.keeps(p), `${name}: kept`);
      p.leave();
    }
  });

  await test('a PIN whose section was left while it was out: any ending but saved is told in a notice that leads back', async () => {
    const words = (p, name, args) => p.window.JournalI18n.render(`journal.window.settings.pin.${name}`, args);
    const endings = {
      wrong: [(call) => call.answer({ reason_code: 'wrong_pin' }, 401), (p) => words(p, 'wrong')],
      cooldown: [(call) => call.answer({ reason_code: 'dashboard_lock_cooldown', retry_after: 30 }, 429), (p) => words(p, 'wait', [['seconds', 30]])],
      changed: [(call) => call.answer({ reason_code: 'dashboard_lock_changed' }, 409), (p) => words(p, 'conflict')],
      'no answer': [(call) => call.fail(new TypeError('Failed to fetch')), (p) => p.unsettled('unconfirmed')],
      saved: [(call, p) => call.answer(p.journal.commit(call)), null],
      'saved, no answer': [(call, p) => { p.journal.commit(call); call.fail(new TypeError('Failed to fetch')); }, null],
    };
    for (const [name, [end, said]] of Object.entries(endings)) {
      for (const back of [false, true]) {
        const p = await pageOf('the PIN');
        p.journal.mode = 'late';
        await done(p, 'the PIN');
        await openSection(p, 'profile');
        if (back) {
          await openSection(p, 'lock');
          p.press(p.byId('pinChange'));
          p.byId('pinNew').value = 'typed since';
        }
        end(p.journal.sent[0], p);
        await settle();
        assert.deepStrictEqual(p.notices.map(({ title, message, action }) => [title, message, action]),
          said ? [[said(p), words(p, 'title'), '/app/settings/#lock']] : [], `${name}, ${back}`);
        if (back) assert.strictEqual(p.byId('pinNew').value, 'typed since', name);
        const { changes, asks } = p.window.solDashboardLock;
        assert.deepStrictEqual([changes.length, asks], { saved: [1, 0], 'saved, no answer': [0, 1] }[name] || [0, 0], name);
        p.leave();
      }
    }
  });

  await test("another device's PIN is never taken for this one: a conflict is said, and this tab is let in only by its own reply", async () => {
    for (const mode of ['set', 'change']) {
      for (const [ending, cut] of [['conflict', ''], ['conflict', 'hidden'], ['conflict', 'link lost'], ['no answer', '']]) {
        const p = await keptPage('/app/settings/#lock', (kept) => { kept.pin.enabled = mode === 'change'; });
        p.journal.mode = 'late';
        p.press(p.byId(mode === 'set' ? 'pinSet' : 'pinChange'));
        for (const id of ['pinCurrent', 'pinNew', 'pinConfirm']) p.byId(id).value = '22';
        p.doc.dispatch(p.byId('pinEdit'), { type: 'submit' });
        await settle();
        const about = `${mode}, ${ending}, ${cut}`;
        p.journal.kept.pin = { enabled: true, revision: 'theirs', timeout_seconds: 300 };
        if (cut === 'hidden') for (const state of ['hidden', 'visible']) { p.doc.visibilityState = state; p.doc.hidden = state === 'hidden'; p.doc.fire({ type: 'visibilitychange' }); }
        // A refusal can then be of a second copy.
        if (cut === 'link lost') for (const lost of [true, false]) p.window.appEvents.setLost(lost);
        if (ending === 'conflict') p.journal.sent[0].answer({ reason_code: 'dashboard_lock_changed' }, 409);
        else p.journal.sent[0].fail(new TypeError('Failed to fetch'));
        await settle();
        const { changes, asks } = p.window.solDashboardLock;
        assert.strictEqual(changes.length, 0, `${about}: not let in`);
        const line = lineOf(p, 'pinResult');
        if (ending === 'conflict') assert.ok([p.window.JournalI18n.render('journal.window.settings.pin.conflict'), ...(cut === 'link lost' ? [p.unsettled('unconfirmed')] : [])].includes(line), `${about}: ${line}`);
        else assert.deepStrictEqual([line, asks, p.byId('pinEdit').hidden], ['', 1, true], about);
        p.leave();
      }
    }
  });

  await test("a dashboard lock over a PIN being saved leaves the form usable, and what came of it is read once it ends", async () => {
    for (const mode of ['done', 'wrong']) {
      const p = await pageOf('the PIN');
      p.journal.mode = 'late';
      await done(p, 'the PIN');
      p.window.fire({ type: 'sol-dashboard-locked' });
      p.window.fire({ type: 'sol-dashboard-unlocked' });
      await settle();
      p.press(p.byId('pinChange'));
      assert.deepStrictEqual(['pinSubmit', 'pinCancel', 'pinDelay'].map((id) => p.byId(id).disabled), [false, false, false]);
      p.press(p.byId('pinCancel'));
      const reads = p.reads('/api/dashboard-lock').length;
      if (mode === 'done') p.journal.late.forEach((answer) => answer());
      else p.journal.sent[0].answer({ error: 'not that one', reason_code: 'wrong_pin' }, 401);
      await settle();
      assert.strictEqual(p.reads('/api/dashboard-lock').length, reads + 1);
      assert.strictEqual(p.window.solDashboardLock.changes.length, 0, 'this tab is not let in by a change made before the lock');
      assert.strictEqual(p.byId('pinResult').textContent, mode === 'done' ? '' : 'not that one');
      p.leave();
    }
  });

  // ---- two kinds of change about one thing

  // Where a later press has to ask about an earlier one of another kind.
  const ABOUT_ONE = [
    ['a recover', 'an erase'],
    ['a clue moved', 'a clue kept out'],
    ['a facet put in the trash', 'a facet erased'],
    ['the PIN', 'when the PIN is asked for'],
    ['the PIN', 'the PIN turned off'],
    ['when the PIN is asked for', 'the PIN turned off'],
  ];
  const ALSO = {
    'a facet erased': { ...CHANGES['a facet put in the trash'], press: async (p) => {
      p.press(p.byId('facetDeleteBtn'));
      p.clock.advance(20);
      await settle();
      p.press(p.byId('facetDeleteModalErase'));
      await settle();
      p.press(p.byId('facetDeleteModalEraseConfirm'));
    }, shows: (p) => new URL(p.entry().url).pathname === '/app/settings/', unsure: (p) => p.window.JournalI18n.render('journal.window.settings.consent.facet.delete.copy.message.it.may.already.be.erased.reload') },
    'the PIN turned off': { at: '#lock', press: (p) => {
      if (!p.byId('pinEdit').hidden) p.press(p.byId('pinCancel'));
      p.press(p.byId('pinDisable'));
      p.byId('pinCurrent').value = '1';
      p.doc.dispatch(p.byId('pinEdit'), { type: 'submit' });
    }, shows: (p) => !p.byId('pinSet').hidden },
  };
  const either = (name) => CHANGES[name] || ALSO[name];
  for (const [first, next] of ABOUT_ONE.flatMap(([a, b]) => [[a, b], [b, a]])) {
    const make = async (p, name) => {
      if (name === 'the PIN' && !p.byId('pinEdit').hidden) p.press(p.byId('pinCancel'));
      await either(name).press(p);
      await settle();
      await waited(p);
    };
    const open = async () => {
      const p = await keptPage(`/app/settings/${either(first).at}`);
      p.journal.mode = 'none';
      await make(p, first);
      assert.ok(p.said().includes(either(first).unsure ? either(first).unsure(p) : p.unsettled('unconfirmed')));
      p.journal.mode = null;
      p.window.SolQuestion.yes = true;
      return p;
    };

    await test(`${first}, unconfirmed and never made, then ${next}: asked about once, and then made`, async () => {
      const p = await open();
      await make(p, next);
      assert.deepStrictEqual([p.window.SolQuestion.asked, p.journal.sent.length, p.journal.commits.length], [1, 2, 1]);
      assert.ok(either(next).shows(p), 'it shows');
      p.leave();
    });

    await test(`${first}, unconfirmed but made after all, then ${next}: a read shows it, and this one isn't held back`, async () => {
      const p = await open();
      p.journal.commit(p.journal.sent[0]);
      p.journal.mode = 'refuse';
      await make(p, next);
      // The PIN's other changes are made from the policy as this page read it,
      // and what has left the trash can't be recovered or erased any more.
      const pin = either(next).at === '#lock';
      const over = pin || either(next).at === '#trash';
      assert.deepStrictEqual([p.window.SolQuestion.asked, p.journal.sent.length], [0, over ? 1 : 2]);
      if (pin) assert.strictEqual(lineOf(p, 'pinResult'), p.window.JournalI18n.render('journal.window.settings.pin.conflict'));
      else assert.ok(p.said().includes('the journal says why') || !p.said().includes(p.unsettled('not_sent')));
      p.leave();
    });
  }

  // ---- the dashboard's lock, and the one read each return makes

  // As dashboard-lock.js and moves.js do it.
  const lock = async (p) => {
    p.window.solDashboardLock.covered = true;
    ['sol-dashboard-locked', 'sol-dashboard-lock-engaged', 'sol-dashboard-pin-needed'].forEach((type) => p.window.fire({ type }));
    p.window.SolWrites.lock();
    await settle();
  };
  // Answers with what was asked for from the unlock on, and which of it twice.
  const unlock = async (p) => {
    const from = p.calls.length;
    p.window.solDashboardLock.covered = false;
    p.window.fire({ type: 'sol-dashboard-unlocked' });
    return since(p, from);
  };
  const since = async (p, from) => {
    await settle();
    await settle();
    const asked = p.calls.slice(from).filter((call) => call.method === 'GET').map((call) => call.url);
    return { asked, twice: asked.filter((url, i) => asked.indexOf(url) !== i) };
  };
  const hidden = async (p, state) => {
    p.doc.visibilityState = state ? 'hidden' : 'visible';
    p.doc.hidden = state;
    p.doc.fire({ type: 'visibilitychange' });
    await settle();
  };
  await test('settings left while a change is still out on a return, and opened again: what it shows is read', async () => {
    for (const [change, address, url] of [
      ['an erase', '/app/settings/#trash', '/app/settings/api/trash'],
      ['an activity added', `/app/settings/facets/${SLUG}#activities`, `/app/settings/api/facet/${SLUG}/activities`],
    ]) {
      const p = await keptPage(address);
      p.journal.mode = 'late';
      await CHANGES[change].press(p);
      await settle();
      assert.strictEqual(p.journal.sent.length, 1, change);
      await hidden(p, true);
      await hidden(p, false);
      p.leave();
      await settle();
      await settle();
      p.journal.mode = null;
      const known = p.calls.length;
      await p.arrive(address);
      await readsOver(p);
      const asked = p.calls.slice(known).filter((call) => call.method === 'GET' && call.url === url);
      assert.ok(asked.length > 0 && asked.every((call) => call.settled), `${change}: read by the page that was opened`);
      p.leave();
    }
  });

  await test('a field changed while settings is read again on a return, settings left and opened again with its save still out: a lock and each return after it read what is shown', async () => {
    const CONFIG = '/app/settings/api/config';
    const p = await keptPage('/app/settings/#profile');
    p.holds.unshift((call) => call.method === 'PUT');
    const configs = heldReads(p, CONFIG);
    await hidden(p, true);
    await hidden(p, false);
    assert.strictEqual(configs.length, 1);
    typed(p, 'field-name', 'a new name');
    p.clock.advance(600);
    await settle();
    const save = p.calls.filter((call) => call.method === 'PUT').at(-1);
    p.holds.splice(0, 1);
    configs[0].answer(p.journal.kept.config);
    await settle();
    p.leave();
    await settle();
    await p.arrive('/app/settings/#profile');
    await settle();
    await lock(p);
    const { asked } = await unlock(p);
    assert.ok(!save.settled, 'the save is still out');
    assert.ok(asked.includes(CONFIG), `after the unlock: ${asked}`);
    p.clock.advance(6000);
    await settle();
    const from = p.calls.length;
    await hidden(p, true);
    await hidden(p, false);
    const next = (await since(p, from)).asked;
    assert.ok(next.includes(CONFIG), `on the next return: ${next}`);
    p.leave();
  });

  await test('an erase whose own look at the trash ends after settings was left: the trash opened on the next visit is read', async () => {
    const TRASH = '/app/settings/api/trash';
    const p = await keptPage('/app/settings/#trash');
    const looks = [];
    let erased = false;
    p.holds.unshift((call) => { erased ||= call.method === 'POST'; return erased && call.method === 'GET' && call.url === TRASH && looks.push(call) > 0; });
    await CHANGES['an erase'].press(p);
    await settle();
    await settle();
    assert.ok(looks.length > 0, 'its look is out');
    p.holds.splice(0, 1);
    p.leave();
    await settle();
    await p.arrive('/app/settings/#profile');
    const configs = heldReads(p, '/app/settings/api/config');
    await hidden(p, true);
    await hidden(p, false);
    p.holds.splice(0, 1);
    assert.strictEqual(configs.length, 1, 'the return is still reading');
    looks.forEach((call) => call.answer(p.journal.kept.trash));
    await settle();
    await settle();
    await openSection(p, 'trash');
    await readsOver(p);
    const rows = p.qa('#trashList input[type="checkbox"]').map((box) => box.dataset.trashId);
    assert.deepStrictEqual([...rows], ['t1', 't3'], p.byId('trashList').textContent);
    configs[0].answer(p.journal.kept.config);
    await settle();
    p.leave();
  });

  await test('a value changed on another device and not drawn here: a field left as it was drawn sends nothing, whichever way; an edit does', async () => {
    const enter = (p, id) => { p.byId(id).focus(); p.doc.dispatch(p.byId(id), { type: 'focus', bubbles: false }); };
    const input = (p, id, text) => { p.byId(id).value = text; p.doc.dispatch(p.byId(id), { type: 'input' }); };
    const leave = async (p, id) => {
      p.byId(id).blur();
      p.doc.dispatch(p.byId(id), { type: 'blur', bubbles: false });
      await waited(p);
      await settle();
    };
    const save = async (p, id, text) => { typed(p, id, text); await waited(p); await settle(); };
    const sent = (p) => p.journal.sent.map((call) => JSON.stringify(JSON.parse(call.body).data));
    const elsewhere = (p, data) => { p.journal.kept.config.identity = { ...p.journal.kept.config.identity, ...data }; };
    for (const edited of [false, true]) {
      const p = await keptPage('/app/settings/#profile');
      if (edited) await save(p, 'field-name', 'mine');
      elsewhere(p, { name: 'from the phone' });
      await save(p, 'field-preferred', 'pref');
      const drawn = p.byId('field-name').value;
      const before = sent(p).length;
      enter(p, 'field-name');
      await leave(p, 'field-name');
      assert.deepStrictEqual(sent(p).slice(before), [], 'entered and left');
      enter(p, 'field-name');
      p.key(p.byId('field-name'), 'Enter');
      await leave(p, 'field-name');
      assert.deepStrictEqual(sent(p).slice(before), [], 'Enter');
      enter(p, 'field-name');
      input(p, 'field-name', `${drawn}x`);
      input(p, 'field-name', drawn);
      p.doc.dispatch(p.byId('field-name'), { type: 'change' });
      await leave(p, 'field-name');
      assert.deepStrictEqual(sent(p).slice(before), [], 'a letter typed and taken out');
      assert.strictEqual(p.journal.kept.config.identity.name, 'from the phone');
      await save(p, 'field-name', 'typed here');
      await save(p, 'field-name', drawn);
      // Text that came without a typing event, as from autofill or a script.
      enter(p, 'field-name');
      p.byId('field-name').value = 'filled in';
      await leave(p, 'field-name');
      // The journal's own value typed here, and then changed on the phone again.
      elsewhere(p, { name: 'the same' });
      await save(p, 'field-preferred', 'pref two');
      await save(p, 'field-name', 'the same');
      elsewhere(p, { name: 'from the phone again' });
      await save(p, 'field-preferred', 'pref three');
      enter(p, 'field-name');
      await leave(p, 'field-name');
      assert.deepStrictEqual(sent(p).slice(before), ['{"name":"typed here"}', JSON.stringify({ name: drawn }), '{"name":"filled in"}', '{"preferred":"pref two"}', '{"preferred":"pref three"}']);
      p.leave();
    }
    const p = await keptPage('/app/settings/#profile');
    p.journal.mode = 'refuse';
    picked(p, p.byId('field-pronouns'), 'they/them/their/themselves');
    await waited(p);
    await settle();
    p.journal.mode = null;
    elsewhere(p, { pronouns: { subject: 'xe', object: 'xem', possessive: 'xyr', reflexive: 'xemself' }, timezone: 'Europe/Berlin' });
    await save(p, 'field-preferred', 'pref');
    const before = sent(p).length;
    enter(p, 'field-pronouns');
    await leave(p, 'field-pronouns');
    assert.deepStrictEqual(sent(p).slice(before), [], 'a refused pick, then only entered and left');
    // Set and then taken back, that's an edit like any other.
    for (const pick of ['they/them/their/themselves', '']) {
      picked(p, p.byId('field-pronouns'), pick);
      await waited(p);
      await settle();
    }
    assert.deepStrictEqual(sent(p).slice(before), ['{"pronouns":{"subject":"they","object":"them","possessive":"their","reflexive":"themselves"}}', '{"pronouns":""}']);
    // Its own save button says the value shown is meant.
    const zone = p.byId('field-timezone').value;
    assert.ok(zone && zone !== 'Europe/Berlin');
    p.press(p.byId('saveTimezoneBtn'));
    await waited(p);
    await settle();
    assert.deepStrictEqual(sent(p).slice(before + 2), [JSON.stringify({ timezone: zone })]);
    p.leave();
  });

  await test("a field that can't hold what another client wrote: entered and left it sends nothing, and an edit is saved", async () => {
    const THEIRS = { subject: 'ey', object: 'em', possessive: 'eir', reflexive: 'emself' };
    const BIO = 'first line\r\nsecond line';
    const passed = async (p) => {
      for (const id of ['field-pronouns', 'field-bio']) {
        const el = p.byId(id);
        el.focus();
        p.doc.dispatch(el, { type: 'focus', bubbles: false });
        p.doc.dispatch(el, { type: 'blur', bubbles: false });
        await waited(p);
        await settle();
      }
    };
    const sent = (p) => p.journal.sent.map((call) => JSON.parse(call.body).data);
    for (const how of ['there on opening', 'come with a return']) {
      const p = await keptPage('/app/settings/#profile', (kept) => { if (how === 'there on opening') Object.assign(kept.config.identity, { pronouns: THEIRS, bio: BIO }); });
      if (how !== 'there on opening') {
        p.journal.kept.config.identity = { ...p.journal.kept.config.identity, pronouns: THEIRS, bio: BIO };
        await lock(p);
        await unlock(p);
        await readsOver(p);
      }
      assert.deepStrictEqual([p.byId('field-pronouns').value, p.byId('field-bio').value], ['', 'first line\nsecond line'], how);
      await passed(p);
      assert.deepStrictEqual([sent(p), p.journal.kept.config.identity.pronouns, p.journal.kept.config.identity.bio], [[], THEIRS, BIO], how);
      // The blank entry picked takes them out, though the field looks the same.
      picked(p, p.byId('field-pronouns'), '');
      await waited(p);
      await settle();
      await passed(p);
      assert.deepStrictEqual([sent(p), p.journal.kept.config.identity.pronouns], [[{ pronouns: '' }], ''], `${how}: the blank entry`);
      picked(p, p.byId('field-pronouns'), 'they/them/their/themselves');
      await waited(p);
      await settle();
      typed(p, 'field-bio', 'first line\nanother');
      await waited(p);
      await settle();
      assert.deepStrictEqual(sent(p).slice(1), [{ pronouns: { subject: 'they', object: 'them', possessive: 'their', reflexive: 'themselves' } }, { bio: 'first line\nanother' }], how);
      p.leave();
    }
  });

  await test('a text half typed stays through a lock, also when another device changed the field, and is saved on leaving it', async () => {
    const p = await keptPage('/app/settings/#profile');
    const bio = p.byId('field-bio');
    bio.focus();
    bio.value = 'half a b';
    p.doc.dispatch(bio, { type: 'input' });
    p.journal.kept.config.identity = { ...p.journal.kept.config.identity, bio: 'from the phone' };
    await lock(p);
    await unlock(p);
    await readsOver(p);
    assert.strictEqual(bio.value, 'half a b');
    assert.strictEqual(p.journal.sent.length, 0);
    p.doc.dispatch(bio, { type: 'blur', bubbles: false });
    await waited(p);
    await settle();
    assert.deepStrictEqual(p.journal.sent.map((call) => JSON.parse(call.body).data), [{ bio: 'half a b' }]);
    p.leave();
  });

  await test("a facet's name and description changed on another device: opened and left as they were, they send nothing", async () => {
    const p = await keptPage(`/app/settings/facets/${SLUG}`);
    const facet = p.journal.kept.facets.find((one) => one.name === SLUG);
    Object.assign(facet, { title: 'from the phone', description: 'words from the phone' });
    p.press(p.byId('facetMuteAction'));
    await waited(p);
    await readsOver(p);
    const before = p.journal.sent.length;
    assert.ok(before > 0, 'another choice is saved');
    for (const [display, field] of [['facetTitleDisplay', 'facetTitleInput'], ['facetDescDisplay', 'facetDescInput']]) {
      const input = p.byId(field);
      input.select = () => {};
      p.press(p.byId(display));
      assert.strictEqual(input.style.display, 'block');
      p.doc.dispatch(input, { type: 'blur', bubbles: false });
      await waited(p);
      await settle();
    }
    assert.strictEqual(p.journal.sent.length, before);
    p.leave();
  });

  await test('a save whose reply is lost while the next visit reads the same, and that visit left too: it is told, and the same change can be made again', async () => {
    const FACET = `/app/settings/api/facet/${SLUG}`;
    for (const [what, address, url, press] of [
      ['a facet put in the trash', `/app/settings/facets/${SLUG}`, FACET, (p) => CHANGES['a facet put in the trash'].press(p)],
      ['a name', '/app/settings/#profile', '/app/settings/api/config', (p) => { typed(p, 'field-name', 'a new name'); p.clock.advance(600); }],
    ]) {
      const p = await keptPage(address);
      p.journal.mode = 'late';
      await press(p);
      await settle();
      await settle();
      assert.strictEqual(p.journal.sent.length, 1, what);
      p.leave();
      await settle();
      p.journal.mode = null;
      await p.arrive(address);
      await readsOver(p);
      heldReads(p, url);
      await hidden(p, true);
      await hidden(p, false);
      p.holds.splice(0, 1);
      p.journal.sent[0].fail(new TypeError('Failed to fetch'));
      await settle();
      await settle();
      p.leave();
      const minutes = async () => { for (let i = 0; i < 6; i += 1) { p.clock.advance(30000); await settle(); } };
      await minutes();
      assert.ok(p.notices.length > 0, `${what}: told`);
      await p.arrive(address);
      await readsOver(p);
      // It was looked up once more as settings was left, and isn't on a later leaving.
      const from = p.calls.length;
      p.leave();
      await minutes();
      assert.deepStrictEqual(p.calls.slice(from).map((call) => call.url), [], what);
      await p.arrive(address);
      await readsOver(p);
      p.window.SolQuestion.yes = true;
      await press(p);
      await settle();
      await minutes();
      assert.strictEqual(p.journal.sent.length, 2, `${what}: sent again`);
      p.leave();
    }
  });

  // One save is out, the owner types on, and a lock comes and goes. Then the
  // field is left, and the owner says yes to the question.
  const typedOnOverALock = async ({ away = false } = {}) => {
    const p = await keptPage('/app/settings/#profile');
    p.window.SolQuestion.yes = true;
    p.journal.mode = 'late';
    typed(p, 'field-name', 'A');
    await waited(p);
    const draft = () => {
      p.byId('field-name').focus();
      p.byId('field-name').value = 'AB';
      p.doc.dispatch(p.byId('field-name'), { type: 'input' });
    };
    if (!away) draft();
    await lock(p);
    await unlock(p);
    if (away) {
      p.leave();
      await settle();
      await p.arrive('/app/settings/#profile');
      await readsOver(p);
      draft();
    }
    p.journal.mode = null;
    p.leaveName = async () => {
      p.doc.dispatch(p.byId('field-name'), { type: 'blur', bubbles: false });
      await waited(p);
      await settle();
    };
    p.names = () => p.journal.sent.map((call) => JSON.parse(call.body).data.name);
    p.saved = () => p.journal.kept.config.identity.name;
    await p.leaveName();
    assert.deepStrictEqual([p.window.SolQuestion.asked, p.names()], [1, ['A']], 'asked, and nothing passes the older save');
    return p;
  };
  const olderEnds = {
    'is made late': { how: (p) => p.journal.late.splice(0).forEach((answer) => answer()) },
    'is refused late': { how: (p) => p.journal.sent[0].answer({ error: 'the journal says why', reason_code: 'invalid_config_value' }, 400) },
    'is made late, settings opened again since': { away: true, how: (p) => p.journal.late.splice(0).forEach((answer) => answer()) },
  };
  for (const [name, { how, away }] of Object.entries(olderEnds)) {
    await test(`a newer text after a lock waits for the save before it, which ${name}: the newer one is what the journal keeps`, async () => {
      const p = await typedOnOverALock({ away });
      how(p);
      await settle();
      await settle();
      await waited(p);
      assert.deepStrictEqual([p.names(), p.saved(), p.byId('field-name').value], [['A', 'AB'], 'AB', 'AB']);
      assert.strictEqual(p.window.SolQuestion.asked, 1);
      p.leave();
    });
  }

  for (const end of ['never ends', 'is lost']) {
    await test(`a newer text after a lock, and the save before it ${end}: it is said not to be saved, stays in the field, and goes with the next press`, async () => {
      const p = await typedOnOverALock();
      if (end === 'is lost') p.journal.sent[0].fail(new TypeError('Failed to fetch'));
      else p.clock.advance(31000);
      await settle();
      await settle();
      assert.deepStrictEqual([p.names(), p.byId('field-name').value], [['A'], 'AB']);
      assert.ok(p.main.textContent.includes(p.unsettled('not_sent')), 'told');
      if (end !== 'is lost') p.journal.late.splice(0).forEach((answer) => answer());
      await settle();
      assert.deepStrictEqual(p.names(), ['A'], 'nothing goes by itself');
      await p.leaveName();
      await settle();
      assert.deepStrictEqual([p.names(), p.saved(), p.byId('field-name').value], [['A', 'AB'], 'AB', 'AB']);
      p.leave();
    });
  }

  await test('a newer text waiting for the save before it: another lock ends it unsent, and typing on replaces it', async () => {
    let p = await typedOnOverALock();
    await lock(p);
    p.journal.late.splice(0).forEach((answer) => answer());
    await settle();
    const from = p.calls.length;
    await settle();
    assert.deepStrictEqual([p.names(), p.calls.length], [['A'], from], 'nothing behind the lock');
    await unlock(p);
    await readsOver(p);
    assert.deepStrictEqual([p.names(), p.byId('field-name').value], [['A'], 'AB'], 'nor after it by itself');
    await p.leaveName();
    assert.deepStrictEqual([p.names(), p.saved()], [['A', 'AB'], 'AB']);
    p.leave();

    p = await typedOnOverALock();
    typed(p, 'field-name', 'ABC');
    await waited(p);
    await settle();
    assert.deepStrictEqual(p.names(), ['A']);
    p.journal.late.splice(0).forEach((answer) => answer());
    await settle();
    await waited(p);
    assert.deepStrictEqual([p.names(), p.saved(), p.byId('field-name').value], [['A', 'ABC'], 'ABC', 'ABC']);
    // With nothing in the way the next one goes as it is asked for.
    typed(p, 'field-name', 'D');
    p.clock.advance(600);
    assert.deepStrictEqual(p.names(), ['A', 'ABC', 'D']);
    await settle();
    p.leave();
  });

  await test('a newer text after two locks still waits; another field neither asks nor waits', async () => {
    const p = await typedOnOverALock();
    await lock(p);
    await unlock(p);
    await readsOver(p);
    typed(p, 'field-preferred', 'pref');
    await waited(p);
    await settle();
    assert.deepStrictEqual([p.window.SolQuestion.asked, p.journal.sent.length, p.journal.kept.config.identity.preferred], [1, 2, 'pref']);
    await p.leaveName();
    assert.deepStrictEqual([p.window.SolQuestion.asked, p.journal.sent.length], [2, 2], 'asked again, and it waits');
    p.journal.late.splice(0).forEach((answer) => answer());
    await settle();
    await waited(p);
    assert.deepStrictEqual([p.names().at(-1), p.journal.sent.length, p.saved()], ['AB', 3, 'AB']);
    p.leave();
  });

  await test('settings left while a newer text waits, after the yes: it goes once the save before it has ended, or the owner is told', async () => {
    for (const ends of [true, false]) {
      const p = await typedOnOverALock();
      p.leave();
      await settle();
      assert.deepStrictEqual(p.names(), ['A']);
      if (ends) p.journal.late.splice(0).forEach((answer) => answer());
      else p.clock.advance(31000);
      await settle();
      await settle();
      assert.deepStrictEqual([p.names(), p.notices.map(({ title }) => title)], ends ? [['A', 'AB'], []] : [['A'], [p.unsettled('not_sent')]]);
      if (ends) assert.strictEqual(p.saved(), 'AB');
    }
  });

  await test('an erase waiting for the one before it reads nothing any more once a lock or its time has ended it', async () => {
    for (const end of ['a lock', 'its time']) {
      const p = await pageOf('an erase');
      p.window.SolQuestion.yes = true;
      p.journal.mode = 'late';
      await done(p, 'an erase');
      await lock(p);
      await unlock(p);
      await readsOver(p);
      p.journal.mode = null;
      await done(p, 'an erase');
      assert.deepStrictEqual([p.window.SolQuestion.asked, p.journal.sent.length], [1, 1], end);
      if (end === 'a lock') await lock(p);
      else p.clock.advance(31000);
      await settle();
      await readsOver(p);
      const from = p.calls.length;
      p.journal.sent[0].fail(new TypeError('Failed to fetch'));
      for (let i = 0; i < 4; i += 1) await settle();
      assert.deepStrictEqual([p.calls.slice(from).map((call) => call.url), p.journal.sent.length], [[], 1], end);
      if (end === 'a lock') await unlock(p);
      p.leave();
    }
  });

  await test('a change nothing vouches for, looked up after a lock and on three returns: leaving settings then asks for nothing more', async () => {
    for (const name of ['a typed field', 'an erase']) {
      const p = await pageOf(name);
      p.journal.mode = 'none';
      await done(p, name);
      await waited(p);
      await lock(p);
      await unlock(p);
      for (let i = 0; i < 3; i += 1) {
        p.clock.advance(20000);
        await settle();
        await hidden(p, true);
        await hidden(p, false);
        await readsOver(p);
      }
      const from = p.calls.length;
      p.leave();
      for (let i = 0; i < 4; i += 1) { await settle(); p.clock.advance(30000); }
      assert.deepStrictEqual(p.calls.slice(from).map((call) => call.url), [], name);
      assert.strictEqual(p.journal.sent.length, 1, name);
    }
  });

  await test('a list half typed as the page is hidden stays as it was typed, and the next one is an item of its own', async () => {
    for (const [id, key] of [['field-emails', 'email_addresses'], ['field-aliases', 'aliases']]) {
      const p = await keptPage('/app/settings/#profile');
      const field = p.byId(id);
      typeOn(p, field, 'a@x.example, ');
      await hidden(p, true);
      p.clock.advance(20000);
      await hidden(p, false);
      await readsOver(p);
      assert.deepStrictEqual([p.journal.kept.config.identity[key], field.value], [['a@x.example'], 'a@x.example, '], id);
      typeOn(p, field, `${field.value}b@y.example`);
      leaveField(p, field);
      await waited(p);
      assert.deepStrictEqual(p.journal.kept.config.identity[key], ['a@x.example', 'b@y.example'], id);
      // Out of the field, it's tidied as before.
      typeOn(p, field, 'a@x.example,  b@y.example, ');
      leaveField(p, field);
      p.byId('field-name').focus();
      await waited(p);
      await hidden(p, true);
      p.clock.advance(20000);
      await hidden(p, false);
      await readsOver(p);
      assert.strictEqual(field.value, 'a@x.example, b@y.example', id);
    }
  });

  await test('a switch nothing vouches for, then an erase looked up again as settings is left: the settings opened next still read the config on every return', async () => {
    const TRASH = '/app/settings/api/trash';
    const p = await keptPage('/app/settings/#vision');
    p.journal.mode = 'none';
    await CHANGES.faces.press(p);
    await settle();
    await waited(p);
    p.journal.mode = 'late';
    await openSection(p, 'trash');
    await readsOver(p);
    p.clock.advance(20000);
    await settle();
    await CHANGES['an erase'].press(p);
    await settle();
    await settle();
    await hidden(p, true);
    await hidden(p, false);
    const looks = heldReads(p, TRASH);
    p.journal.mode = null;
    p.journal.late.splice(0).forEach((answer) => answer());
    await settle();
    await settle();
    p.holds.splice(0, 1);
    assert.ok(looks.length > 0, 'the erase is looked up');
    p.leave();
    await settle();
    await p.arrive('/app/settings/#profile');
    await readsOver(p);
    const held = heldReads(p, '/app/settings/api/transcribe');
    await hidden(p, true);
    await hidden(p, false);
    looks.forEach((call) => call.answer(p.journal.kept.trash));
    await settle();
    await settle();
    p.holds.splice(0, 1);
    held.forEach((call) => call.answer(p.journal.kept.transcribe));
    await settle();
    await settle();
    p.journal.kept.config.identity = { ...p.journal.kept.config.identity, name: 'from the phone' };
    for (let i = 0; i < 2; i += 1) {
      p.clock.advance(20000);
      await settle();
      const from = p.calls.length;
      await hidden(p, true);
      await hidden(p, false);
      await readsOver(p);
      assert.ok(p.calls.slice(from).some((call) => call.url === '/app/settings/api/config'), `return ${i + 1} reads the config`);
    }
    assert.strictEqual(p.byId('field-name').value, 'from the phone');
    p.leave();
  });

  await test('nothing of the trash is sent once a lock has come between the look before it and the change, also when it is over by then', async () => {
    for (const name of ['an erase', 'a recover', 'an empty trash']) {
      const p = await pageOf(name);
      const looks = heldReads(p, '/app/settings/api/trash');
      await CHANGES[name].press(p);
      await settle();
      assert.strictEqual(looks.length, 1, name);
      await lock(p);
      await unlock(p);
      looks[0].answer(p.journal.kept.trash);
      await settle();
      assert.strictEqual(p.journal.sent.length, 0, name);
      looks.slice(1).forEach((look) => look.answer(p.journal.kept.trash));
      await settle();
      assert.strictEqual(lineOf(p, 'trashResult'), p.unsettled('not_sent'), name);
      p.leave();
    }
  });

  await test('clues that wait for a change before them are sent by no unlock and no time limit: they are told as not sent, and stay picked', async () => {
    for (const how of ['a lock', 'no answer']) {
      const p = await pageOf('a clue moved');
      const act = async (row, button, confirm) => {
        p.press(p.qa('#facetCluesListed .clues-row')[row].querySelectorAll('.clues-row-actions button')[button]);
        p.clock.advance(20);
        await settle();
        p.press(p.byId(confirm));
        await settle();
      };
      p.journal.mode = 'late';
      await act(0, 1, 'facetCluesKeepOutConfirm');
      await act(1, 0, 'facetCluesMoveConfirm');
      if (how === 'a lock') {
        await lock(p);
        await unlock(p);
      } else for (let i = 0; i < 14; i += 1) { p.clock.advance(5000); await settle(); }
      assert.deepStrictEqual(p.journal.sent.map((call) => call.method), ['DELETE'], how);
      assert.deepStrictEqual(p.notices.map(({ title, message, action }) => [title, message, action]),
        [[p.unsettled('not_sent'), 'Bob', `/app/settings/facets/${SLUG}#clues`]], how);
      assert.ok(p.main.textContent.includes(p.unsettled('unconfirmed')), `${how}: the first keeps its own line`);
      const boxes = () => p.qa('#facetCluesListed input[type="checkbox"]');
      assert.deepStrictEqual(boxes().map((box) => box.checked), [true, true], how);
      // The next press isn't held up by them.
      tick(p, boxes()[0]);
      await settle();
      p.journal.mode = null;
      await CHANGES['a clue moved'].press(p);
      await settle();
      assert.deepStrictEqual(p.journal.sent.slice(1).map((call) => JSON.parse(call.body).entity), ['Bob'], how);
      p.leave();
    }
  });

  await test('several clues stop at a lock, also when it is over before the next one goes', async () => {
    const p = await pageOf('a clue moved');
    p.press(p.byId('facetCluesSelectBtn'));
    await settle();
    tick(p, p.byId('facetCluesPickAll'));
    await settle();
    const looks = heldReads(p, '/app/settings/api/facets/clues');
    p.journal.mode = 'refuse';
    await CHANGES['a clue moved'].press(p);
    await settle();
    assert.deepStrictEqual([p.journal.sent.length, looks.length], [1, 1], 'the refusal is read back');
    await lock(p);
    await unlock(p);
    p.holds.shift();
    looks.forEach((look) => look.answer({
      cap: 20, active_facet_count: 2, muted_facets: [],
      facets: p.journal.kept.facets.map((facet) => ({ ...facet, attached_count: 1, has_principal: false, listed: facet.clues.map(clueIn), waiting: [], shared: [] })),
    }));
    await settle();
    await settle();
    assert.strictEqual(p.journal.sent.length, 1);
    assert.ok(p.main.textContent.includes(p.unsettled('not_sent')));
    p.leave();
  });

  await test('clues that wait for their turn hold the page, and one refused after the owner has left leads back to the clues', async () => {
    const p = await pageOf('a clue moved');
    const holds = new Set();
    p.window.solPlaces = { ...p.window.solPlaces, holdPage(fn) { holds.add(fn); return () => holds.delete(fn); } };
    p.window.solDashboardLock = { doubtful: false, proven: true };
    const asks = () => [...holds].some((fn) => fn());
    p.press(p.byId('facetCluesSelectBtn'));
    await settle();
    tick(p, p.byId('facetCluesPickAll'));
    await settle();
    p.journal.mode = 'late';
    await CHANGES['a clue moved'].press(p);
    await waited(p);
    assert.deepStrictEqual([p.journal.sent.length, asks()], [1, true]);
    p.press(p.qa('[data-facet-detail-tab]').find((tab) => tab.dataset.facetDetailTab === 'appearance'));
    p.journal.late[0]();
    await waited(p);
    assert.deepStrictEqual([p.journal.sent.length, asks()], [2, false], 'the last one is out');
    p.leave();
    p.journal.sent[1].answer({ error: 'no', reason_code: 'invalid_request' }, 400);
    await settle();
    assert.deepStrictEqual(p.notices.map((one) => one.action), [`/app/settings/${CHANGES['a clue moved'].at}`]);
  });

  await test("a PIN refused as changed elsewhere is told also when the policy can't be read then, or its section is left", async () => {
    for (const how of ['not read', 'left']) {
      const p = await keptPage('/app/settings/#lock', (kept) => { kept.pin.enabled = false; });
      p.journal.mode = 'late';
      p.press(p.byId('pinSet'));
      for (const id of ['pinNew', 'pinConfirm']) p.byId(id).value = '22';
      p.doc.dispatch(p.byId('pinEdit'), { type: 'submit' });
      await settle();
      const reads = heldReads(p, '/api/dashboard-lock');
      p.journal.sent[0].answer({ reason_code: 'dashboard_lock_changed' }, 409);
      await settle();
      reads[0].answer(p.journal.kept.pin);
      await settle();
      assert.strictEqual(reads.length, 2, how);
      if (how === 'left') {
        await openSection(p, 'profile');
        reads[1].answer(p.journal.kept.pin);
      } else {
        for (let i = 1; i < 4; i += 1) {
          reads[i]?.fail(new TypeError('Failed to fetch'));
          await settle();
          p.clock.advance(6000);
          await settle();
        }
      }
      await settle();
      assert.deepStrictEqual(p.notices.map(({ title, message, action }) => [title, message, action]),
        [['conflict', 'title'].map((id) => p.window.JournalI18n.render(`journal.window.settings.pin.${id}`)).concat('/app/settings/#lock')], how);
      p.leave();
    }
  });

  // How these show it when a read says so, and not the reply.
  const LOCKED = {
    "an activity's priority": { shows: (p) => p.qa('.activity-priority')[0].dataset.saved === 'high' },
    'the PIN': { shows: (p) => p.byId('pinEdit').hidden && !p.byId('pinControls').hidden && lineOf(p, 'pinResult') === '' },
    'when the PIN is asked for': { shows: (p) => p.byId('pinDelay').value === '60' && lineOf(p, 'pinResult') === '' },
  };
  const tellsUnsure = (p, name) => p.said().includes(CHANGES[name].unsure ? CHANGES[name].unsure(p) : p.unsettled('unconfirmed'));

  for (const name of Object.keys(CHANGES)) {
    const change = { ...CHANGES[name], ...LOCKED[name] };
    for (const reply of ['never comes', 'comes behind the lock']) {
      await test(`${name}, a lock after the journal has it, and the reply ${reply}: nothing is told behind the lock, then one read shows it`, async () => {
        const p = await pageOf(name);
        p.journal.mode = 'held';
        await done(p, name);
        assert.strictEqual(p.journal.sent.length, 1);
        await lock(p);
        const before = p.said();
        if (reply !== 'never comes') p.journal.late.splice(0).forEach((answer) => answer());
        await settle();
        assert.strictEqual(p.said(), before, 'nothing is told behind the lock');
        const at = p.entry().url;
        const { twice } = await unlock(p);
        // A page it goes on to has reads of its own.
        if (p.entry().url === at) assert.deepStrictEqual(twice, [], 'nothing is read twice');
        assert.ok(change.shows(p), 'it shows');
        assert.ok(!tellsUnsure(p, name), 'and nothing says otherwise');
        assert.strictEqual(p.main.querySelectorAll('[aria-busy="true"]').length, 0, 'nothing is left busy');
        assert.strictEqual(p.journal.sent.length, 1);
        p.leave();
      });
    }

    await test(`${name}, a lock before the journal has it: said to be unconfirmed, its late answer tells nothing, and the next return shows it`, async () => {
      const p = await pageOf(name);
      p.journal.mode = 'late';
      await done(p, name);
      await lock(p);
      await unlock(p);
      assert.ok(tellsUnsure(p, name), 'said to be unconfirmed');
      assert.strictEqual(p.main.querySelectorAll('[aria-busy="true"]').length, 0, 'nothing is left busy');
      const before = p.said();
      p.journal.late.splice(0).forEach((answer) => answer());
      await settle();
      assert.strictEqual(p.said(), before, 'its late answer tells nothing');
      await lock(p);
      await unlock(p);
      assert.ok(change.shows(p), 'the next return shows it');
      assert.ok(!tellsUnsure(p, name), 'and takes that away');
      assert.strictEqual(p.journal.sent.length, 1);
      p.leave();
    });
  }

  // Where the page can be, what it reads there, what someone else changed
  // behind the lock, what shows it, and a change to make after it.
  const PLACES = {
    '#notices': ['/api/push/paired-alerts', (kept) => { kept.alerts.items[0].label = 'other phone'; }, (p) => p.byId('notice-devices').textContent.includes('other phone'), 'a notice paused'],
    '#profile': ['/app/settings/api/config', (kept) => { kept.config.identity.name = 'from elsewhere'; }, (p) => p.byId('field-name').value === 'from elsewhere', 'a typed field'],
    '#transcription': ['/app/settings/api/transcribe', (kept) => { kept.config.transcribe.backend = 'whisper'; }, (p) => p.byId('field-transcribe-backend').value === 'whisper', 'faces'],
    '#vision': ['/app/settings/api/vision', (kept) => { kept.vision.redact[0] = 'from elsewhere'; }, (p) => p.qa('.redact-text')[0].textContent === 'from elsewhere', 'a rule added'],
    '#storage': ['/app/settings/api/storage/config', (kept) => { kept.storage.maintenance_time = '05:10'; }, (p) => p.byId('maintenanceTime').value === '05:10', 'days to keep logs'],
    '#trash': ['/app/settings/api/trash', (kept) => { kept.trash.items.pop(); }, (p) => p.qa('#trashList input[type="checkbox"]').length === 2, 'an erase'],
    '#lock': ['/api/dashboard-lock', (kept) => { kept.pin.timeout_seconds = 60; }, (p) => p.byId('pinDelay').value === '60', 'the PIN'],
    '#localaccess': ['/app/settings/api/local-access', (kept) => { kept.local.open = true; }, (p) => p.byId('field-local-access-open').checked, null],
    '#facets': ['/app/settings/api/facets?all=true', (kept) => { kept.facets[1].title = 'elsewhere'; }, (p) => p.byId('facetsList').textContent.includes('elsewhere'), 'a facet added'],
    [`facets/${SLUG}`]: [`/app/settings/api/facet/${SLUG}`, (kept) => { kept.facets[0].title = 'elsewhere'; }, (p) => p.byId('facetTitleDisplay').textContent === 'elsewhere', "a facet's name"],
    [`facets/${SLUG}#activities`]: [`/app/settings/api/facet/${SLUG}/activities`, (kept) => { kept.activities[0].description = 'elsewhere'; }, (p) => p.qa('.activity-desc-editable')[0].textContent === 'elsewhere', 'an activity added'],
    [`facets/${SLUG}#clues`]: ['/app/settings/api/facets/clues', (kept) => { kept.facets[0].clues = ['Bob', 'Dana']; }, (p) => p.byId('facetCluesListed').textContent.includes('Dana'), null],
  };
  for (const [at, [url, change, current, next]] of Object.entries(PLACES)) {
    await test(`${at}, a lock with nothing out: it is read once and is current, and the next change is made`, async () => {
      const p = await keptPage(`/app/settings/${at}`);
      await lock(p);
      const from = p.calls.length;
      change(p.journal.kept);
      await settle();
      assert.strictEqual(p.calls.length, from, 'nothing is asked behind the lock');
      const { asked, twice } = await unlock(p);
      assert.deepStrictEqual([asked.filter((read) => read === url).length, twice], [1, []]);
      assert.ok(current(p), 'current');
      if (next) {
        await done(p, next);
        assert.strictEqual(p.journal.sent.length, 1);
        assert.ok(next === 'an erase' ? lineOf(p, 'trashResult') : CHANGES[next].shows(p), 'the next change is made');
      }
      p.leave();
    });
  }

  for (const name of Object.keys(CHANGES)) {
    const change = { ...CHANGES[name], ...LOCKED[name] };
    // Values set go the same way: one of them for each place will do here.
    const one = !change.same || name === 'the PIN' || Object.keys(CHANGES).find((other) => CHANGES[other].same && CHANGES[other].at === change.at) === name;

    if (one) await test(`${name}, a lock while it is out, never made: the next press asks first and doesn't pass it, and one after it has ended goes`, async () => {
      const p = await pageOf(name);
      p.journal.mode = 'late';
      await done(p, name);
      await lock(p);
      await unlock(p);
      p.journal.mode = null;
      p.window.SolQuestion.yes = true;
      await done(p, name);
      assert.deepStrictEqual([p.window.SolQuestion.asked, p.journal.sent.length], [1, 1], 'not past the one that is out');
      p.journal.sent[0].fail(new TypeError('Failed to fetch'));
      await settle();
      await settle();
      assert.strictEqual(p.journal.sent.length, 1, 'nothing goes by itself');
      await done(p, name);
      assert.deepStrictEqual([p.window.SolQuestion.asked, p.journal.sent.length, p.journal.commits.length], [2, 2, 1]);
      assert.ok(CHANGES[name].shows(p), 'it shows');
      p.leave();
    });

    if (one) await test(`${name}, back in sight while it is out: nothing is read until it has been answered, then once`, async () => {
      const p = await pageOf(name);
      p.journal.mode = 'late';
      await done(p, name);
      const from = p.calls.length;
      const reads = () => p.calls.slice(from).filter((call) => call.method === 'GET').map((call) => call.url);
      await hidden(p, true);
      await hidden(p, false);
      assert.deepStrictEqual(reads(), [], 'not while it is out');
      p.journal.sent[0].answer(...(change.refusal || [{ error: 'the journal says why', reason_code: 'invalid_config_value' }, 400]));
      await settle();
      if (name === 'the PIN') {
        // Its form is open again, and the policy is read once that is left.
        assert.deepStrictEqual(reads(), [], 'not under the form');
        p.press(p.byId('pinCancel'));
      }
      const { asked, twice } = await since(p, from);
      assert.ok(asked.length > 0, 'read once it was answered');
      assert.deepStrictEqual(twice, [], 'nothing is read twice');
      p.leave();
    });

    await test(`${name}, sent twice by the browser: the second copy finds it busy, and nothing says it was refused`, async () => {
      const p = await pageOf(name);
      p.journal.mode = 'busy';
      await done(p, name);
      assert.ok(tellsUnsure(p, name) && !p.said().includes('the first copy is still in it'));
      assert.strictEqual(p.journal.sent.length, 1);
      p.leave();
    });

    if (change.same) continue;
    await test(`${name}, sent twice by the browser: the second copy finds it made, and it is told as done`, async () => {
      const p = await pageOf(name);
      p.journal.mode = 'twice';
      await done(p, name);
      assert.ok(CHANGES[name].shows(p), 'it shows');
      assert.ok(!p.said().includes('the second copy finds it made') && !unsure(p, name), 'and nothing says it failed');
      assert.strictEqual(p.journal.sent.length, 1);
      p.leave();
    });

    if (change.same) continue;
    await test(`${name}, back in sight with its question open: nothing is read until that is answered`, async () => {
      const p = await pageOf(name);
      p.journal.mode = 'none';
      await done(p, name);
      let answer;
      p.window.SolQuestion.ask = () => new Promise((resolve) => { answer = resolve; });
      await done(p, name);
      assert.ok(answer, 'it asks');
      const from = p.calls.length;
      await hidden(p, true);
      await hidden(p, false);
      assert.deepStrictEqual(p.calls.slice(from).filter((call) => call.method === 'GET').map((call) => call.url), [], 'not while it is open');
      answer(null);
      const { asked, twice } = await since(p, from);
      assert.ok(asked.length > 0, 'read once it was answered');
      assert.deepStrictEqual(twice, [], 'nothing is read twice');
      assert.strictEqual(p.journal.sent.length, 1);
      p.leave();
    });
  }

  await test('a return that waited into a lock makes no read of its own beside the one after it', async () => {
    for (const name of ['the language', 'a kind of screen', 'days to keep logs', 'a clue moved', 'an erase', 'a facet added']) {
      const p = await pageOf(name);
      p.journal.mode = 'held';
      await done(p, name);
      await hidden(p, true);
      await hidden(p, false);
      await lock(p);
      const at = p.entry().url;
      const { asked, twice } = await unlock(p);
      assert.ok(asked.length > 0, name);
      if (p.entry().url === at) assert.deepStrictEqual(twice, [], name);
      assert.ok(CHANGES[name].shows(p), name);
      p.leave();
    }
  });

  await test('a return that shows a change leaves nothing open behind it', async () => {
    for (const name of ['a kind of screen', 'a clue moved', 'an erase', 'an activity added']) {
      const p = await pageOf(name);
      // The mark a reload would find.
      const open = () => p.window.sessionStorage.getItem('solstone.openWrites');
      p.journal.mode = 'none';
      p.holds.unshift((call) => { if (call.method !== 'GET') p.journal.late.push(call); return false; });
      await done(p, name);
      assert.ok(unsure(p, name) && open(), name);
      p.journal.commit(p.journal.late[0]);
      await hidden(p, true);
      await hidden(p, false);
      await settle();
      await settle();
      assert.ok(CHANGES[name].shows(p) && !unsure(p, name), name);
      assert.strictEqual(open(), null, name);
      p.leave();
    }
  });

  // What is typed or open and not sent yet, by place: how, and what stays.
  const DRAFTS = {
    'a name being typed': ['#profile', (p) => { p.byId('field-name').focus(); p.byId('field-name').value = 'half a na'; p.doc.dispatch(p.byId('field-name'), { type: 'input' }); }, (p) => p.byId('field-name').value],
    'a rule being typed': ['#vision', (p) => { p.byId('redactAddInput').value = 'half a ru'; p.doc.dispatch(p.byId('redactAddInput'), { type: 'input' }); }, (p) => p.byId('redactAddInput').value],
    'a rule open to be changed': ['#vision', (p) => { p.press(ruleAt(p, 0).text); ruleAt(p, 0).input.value = 'half a ru'; }, (p) => `${ruleAt(p, 0).input.value} ${ruleAt(p, 0).input.style.display}`],
    'the question before local access': ['#localaccess', (p) => tick(p, p.byId('field-local-access-open')), (p) => !p.byId('localAccessConfirm').hidden],
    'things picked in the trash': ['#trash', (p) => tick(p, p.qa('#trashList input[type="checkbox"]')[1]), (p) => p.qa('#trashList input[type="checkbox"]').map((box) => box.checked).join()],
    'the question before an erase': ['#trash', (p) => { tick(p, p.qa('#trashList input[type="checkbox"]')[1]); p.press(p.byId('trashEraseBtn')); }, (p) => Boolean(p.byId('trashConfirmErase')) && p.byId('trashConfirmErase').isConnected],
    'the dialog of a new facet': ['#facets', async (p) => { p.press(p.qa('.facets-list-action')[0]); await settle(); p.byId('facetCreateName').value = 'half a na'; }, (p) => `${p.byId('facetCreateModal').style.display} ${p.byId('facetCreateName').value}`],
    'the question before a facet goes': [`facets/${SLUG}`, (p) => p.press(p.byId('facetDeleteBtn')), (p) => p.byId('facetDeleteModal').style.display],
    'a facet\'s name being typed': [`facets/${SLUG}`, (p) => { p.byId('facetTitleInput').select = () => {}; p.press(p.byId('facetTitleDisplay')); p.byId('facetTitleInput').value = 'half a na'; }, (p) => `${p.byId('facetTitleInput').value} ${p.byId('facetTitleInput').style.display}`],
    'an activity\'s description being typed': [`facets/${SLUG}#activities`, (p) => {
      const made = p.doc.createElement;
      p.doc.createElement = (tag) => Object.assign(made.call(p.doc, tag), { select() {} });
      p.press(p.qa('.activity-desc-editable')[0]);
      p.q('.activity-desc-input').value = 'half a de';
    }, (p) => p.q('.activity-desc-input')?.value],
    'the dialog of their own activity': [`facets/${SLUG}#activities`, async (p) => { p.press(p.byId('addCustomActivityBtn')); await settle(); p.byId('customActivityName').value = 'half a na'; }, (p) => `${p.byId('customActivityModal').style.display} ${p.byId('customActivityName').value}`],
  };
  for (const [name, [at, open, state]] of Object.entries(DRAFTS)) {
    await test(`${name} is still there after a lock`, async () => {
      const p = await keptPage(`/app/settings/${at}`);
      await open(p);
      p.clock.advance(20);
      await settle();
      const before = state(p);
      assert.ok(before, 'it is there');
      await lock(p);
      const { twice } = await unlock(p);
      assert.strictEqual(state(p), before);
      assert.deepStrictEqual(twice, []);
      assert.strictEqual(p.journal.sent.length, 0);
      p.leave();
    });
  }

  await test('a PIN typed is cleared by a lock, and one that had not gone yet never goes', async () => {
    let p = await keptPage('/app/settings/#lock');
    p.press(p.byId('pinChange'));
    p.byId('pinNew').value = '4321';
    await lock(p);
    await unlock(p);
    assert.strictEqual(p.byId('pinNew').value, '');
    p.leave();
    p = await keptPage('/app/settings/#lock');
    const policy = heldReads(p, '/api/dashboard-lock');
    await done(p, 'the PIN');
    assert.strictEqual(policy.length, 1, 'the policy is read first');
    await lock(p);
    policy[0].answer(p.journal.kept.pin);
    await settle();
    p.holds.shift();
    await unlock(p);
    assert.strictEqual(p.journal.sent.length, 0);
    assert.ok(p.said().includes(p.unsettled('not_sent')), 'it says so');
    assert.ok(!p.byId('pinNew').value);
    p.leave();
  });

  await test("an answer to an older choice, a no included, doesn't speak while a newer one is out", async () => {
    const p = await pageOf('days to keep originals');
    p.journal.mode = 'late';
    typed(p, 'retentionDaysInput', '45');
    await waited(p);
    typed(p, 'retentionDaysInput', '46');
    await waited(p);
    p.journal.sent[0].answer({ error: 'the journal says why', reason_code: 'invalid_config_value' }, 400);
    await settle();
    assert.strictEqual(p.journal.sent.length, 2);
    assert.ok(!p.said().includes('the journal says why'));
    p.journal.late.at(-1)();
    await settle();
    assert.ok(lineOf(p, 'retentionStatus').includes('46'));
    p.leave();
  });

  await test('clues read twice at once are drawn from the newer read, whichever comes last', async () => {
    const p = await pageOf('a clue kept out');
    const out = heldReads(p, '/app/settings/api/facets/clues');
    const roster = (clues) => ({
      cap: 20, active_facet_count: 2, muted_facets: [],
      facets: p.journal.kept.facets.map((facet) => ({ ...facet, attached_count: 1, has_principal: false, listed: clues.map(clueIn), waiting: [], shared: [] })),
    });
    for (let i = 0; i < 2; i += 1) {
      await CHANGES['a clue kept out'].press(p);
      await settle();
    }
    assert.strictEqual(out.length, 2);
    out[1].answer(roster(['Newer']));
    await settle();
    out[0].answer(roster(['Older']));
    await settle();
    assert.deepStrictEqual(p.qa('#facetCluesListed .clues-row-name').map((el) => el.textContent), ['Newer']);
    p.leave();
  });

  await test('muting the last facet that is on, and a test notice the journal refuses, are told as refused', async () => {
    let p = await pageOf("a facet's mute");
    p.journal.mode = 'refuse';
    p.journal.refusal = [{ error: 'the journal says why', reason_code: 'last_enabled_facet' }, 409];
    await done(p, "a facet's mute");
    assert.ok(p.said().includes('the journal says why') && !p.said().includes(p.unsettled('unconfirmed')));
    p.leave();
    p = await keptPage('/app/settings/#profile');
    p.context.Notification = { permission: 'granted' };
    p.leave();
    await p.arrive('/app/settings/#notices');
    await settle();
    p.journal.mode = 'refuse';
    p.press(p.byId('notice-test'));
    await settle();
    assert.strictEqual(p.byId('notice-test-result').textContent, p.window.JournalI18n.render('journal.window.notifications.settings.browser.test.failed'));
    p.leave();
  });

  await test('about lists devices with a version, and folds the ones that sent none under a line that counts them', async () => {
    const device = (label, reported, extra = {}) => ({ display_label: label, cid_short: 'bbbb111122223333', reported, ...extra });
    const boots = (clients) => boot(env, '/app/settings/#about', { answers: journal({ '/app/network/api/clients': { clients } }) });
    let p = await boots([
      device('bare', {}),
      device('desk', { app_id: 'solstone-linux', app_version: '3.1.0', platform: 'linux' }),
      device('platform only', { platform: 'android' }),
      device('needs an update', {}, { security_advisory: { fixed_in: '3.2.0' } }),
    ]);
    const list = p.byId('settingsAboutDevices');
    const rows = list.children.map((el) => el.querySelectorAll('a').map((a) => a.textContent));
    assert.deepStrictEqual(rows, [['desk'], ['needs an update'], ['bare', 'platform only']]);
    const fold = list.children[2];
    assert.strictEqual(fold.tagName, 'DETAILS');
    assert.ok(!fold.hasAttribute('open'));
    assert.ok(/\b2\b/.test(fold.querySelector('summary').textContent));
    p.leave();
    p = await boots([device('desk', { app_version: '3.1.0' })]);
    assert.ok(!p.byId('settingsAboutDevices').querySelector('details'), 'no line when every device has a version');
    p.leave();
  });

  await test('about follows a device across groups and leaves its place on the heading if gone', async () => {
    const first = { cid_short: 'aaaa111122223333', display_label: 'first', reported: {} };
    const second = { cid_short: 'bbbb111122223333', display_label: 'second', reported: {} };
    const boots = (clients, place, row) => boot(env, '/app/settings/#about', {
      answers: journal({ '/app/network/api/clients': { clients } }), place, placeControl: { row },
    });
    const page = await boots([first, second]);
    const fold = page.byId('settingsAboutDevices').querySelector('details');
    assert.ok(!fold.open);
    fold.open = true;
    const link = fold.querySelectorAll('a')[1];
    // Following a link need not focus it. The shell supplies what was pressed.
    const { state } = page.kept();
    page.leave();
    const back = await boots([{ ...second, reported: { app_version: '3.1.0' } }, first], state, link.dataset.place);
    const list = back.byId('settingsAboutDevices');
    assert.ok(list.querySelector('details').open);
    const moved = list.querySelector('a');
    assert.ok(moved.dataset.place);
    assert.strictEqual(moved.dataset.place, link.dataset.place);
    list.querySelector('details').open = false;
    const again = back.kept().state;
    back.leave();
    const folded = await boots([second, first], again, moved.dataset.place);
    assert.ok(folded.byId('settingsAboutDevices').querySelector('details').open);
    folded.leave();
    const gone = await boots([first], again, moved.dataset.place);
    assert.strictEqual(gone.byId('settingsAboutDevicesHeading').dataset.place, link.dataset.place);
    assert.ok(!gone.byId('settingsAboutDevices').querySelector('details').open);
    gone.leave();
  });

  // ---- coming back to settings

  // Leaves settings and comes back, as the shell does it: what the view saved as it
  // was left is all that the next one is given. `change` is what the journal has by then.
  const cameBack = async (p, change = () => {}) => {
    // On a back the browser is at the next page by the time settings is asked.
    const was = `${p.window.location.pathname}${p.window.location.hash}`;
    p.window.history.pushState({}, '', '/app/home/');
    const { state, href } = p.kept();
    const at = href || was;
    p.leave();
    await settle();
    const back = await keptPage(at, (kept) => {
      Object.assign(kept, JSON.parse(JSON.stringify(p.journal.kept)));
      change(kept);
    }, state);
    await settle();
    return back;
  };
  const lookedAgain = async (p) => { p.clock.advance(4000); await settle(); };
  const errorBy = (p, el) => el.closest('.settings-field, .vision-kind').querySelector('.status-error')?.textContent ?? '';
  const boxes = (p) => p.qa('.typed-over');
  const refuse = async (p, act) => { p.journal.mode = 'refuse'; await act(); await waited(p); p.journal.mode = null; };

  await test("a name that wasn't saved comes back in its field, which says so, and nothing is sent again", async () => {
    const p = await keptPage('/app/settings/#profile');
    assert.strictEqual(p.kept().unfinished, false);
    await refuse(p, () => typed(p, 'field-name', 'kept words'));
    p.byId('tab-profile').focus();
    assert.strictEqual(p.kept().unfinished, true);
    const back = await cameBack(p);
    assert.strictEqual(activeSection(back), 'section-profile');
    assert.strictEqual(back.byId('field-name').value, 'kept words');
    assert.ok(errorBy(back, back.byId('field-name')));
    assert.strictEqual(back.kept().unfinished, true);
    await readsOver(back);
    assert.deepStrictEqual([back.journal.sent.length, boxes(back).length], [0, 0]);
    // Another trip keeps them as well.
    const again = await cameBack(back);
    assert.strictEqual(again.byId('field-name').value, 'kept words');
    await cameBack(again, (kept) => { kept.config.identity.name = 'kept words'; }).then((then) => {
      assert.deepStrictEqual([then.byId('field-name').value, errorBy(then, then.byId('field-name')), then.kept().unfinished], ['kept words', '', false]);
      then.leave();
    });
  });

  await test("words over a field that has something newer stay beside it until they're discarded", async () => {
    const p = await keptPage('/app/settings/#profile');
    await refuse(p, () => typed(p, 'field-name', 'kept words'));
    p.byId('tab-profile').focus();
    let back = await cameBack(p, (kept) => { kept.config.identity.name = 'from the phone'; });
    for (let trip = 0; trip < 2; trip += 1) {
      assert.strictEqual(back.byId('field-name').value, 'from the phone');
      assert.deepStrictEqual(boxes(back).map((box) => box.textContent.includes('kept words')), [true], `trip ${trip}`);
      assert.strictEqual(back.kept().unfinished, true);
      back = await cameBack(back);
    }
    const discard = back.q('.typed-over button');
    discard.focus();
    back.press(discard);
    assert.strictEqual(focusOn(back), 'INPUT#field-name');
    assert.deepStrictEqual([boxes(back).length, back.kept().unfinished, back.journal.sent.length], [0, false, 0]);
    back = await cameBack(back);
    assert.strictEqual(boxes(back).length, 0);
    back.leave();
  });

  await test('the field being typed in as settings is left by a back is saved, and on return it says nothing until the journal has been asked again', async () => {
    for (const landed of [true, false]) {
      const p = await keptPage('/app/settings/#profile');
      p.journal.mode = 'late';
      const field = p.byId('field-name');
      blurFires(p, field);
      typeOn(p, field, 'still typing');
      assert.strictEqual(p.kept().unfinished, false, 'it is saved as it is left');
      const back = await cameBack(p);
      assert.deepStrictEqual(p.journal.sent.map((call) => JSON.parse(call.body).data), [{ name: 'still typing' }]);
      assert.strictEqual(back.byId('field-name').value, 'still typing');
      assert.strictEqual(errorBy(back, back.byId('field-name')), '');
      if (landed) back.journal.kept.config.identity.name = 'still typing';
      await lookedAgain(back);
      assert.strictEqual(Boolean(errorBy(back, back.byId('field-name'))), !landed, `landed: ${landed}`);
      assert.deepStrictEqual([back.byId('field-name').value, back.journal.sent.length, back.kept().unfinished], ['still typing', 0, !landed]);
      back.leave();
    }
  });

  // The stand-in's own blur tells nobody.
  const blursAsABrowser = (p, field) => {
    field.blur = function () { if (p.doc.activeElement !== this) return; p.doc.activeElement = p.doc.body; p.doc.dispatch(this, { type: 'blur', bubbles: false }); p.doc.dispatch(this, { type: 'focusout' }); };
  };

  await test('a list left with its comma just typed is saved, and comes back with it: the next one is an item of its own', async () => {
    for (const [id, key] of [['field-emails', 'email_addresses'], ['field-aliases', 'aliases']]) {
      for (const seenTo of [false, true]) {
        const why = `${id}, ${seenTo ? 'saved before' : 'saved'} as settings is left`;
        let p = await keptPage('/app/settings/#profile');
        blurFires(p, p.byId(id));
        typeOn(p, p.byId(id), 'a@x.example, ');
        if (seenTo) {
          GOING.hidden(p);
          await settle();
          shownAgain(p);
          await settle();
          assert.strictEqual(p.kept().unfinished, false, `${why}: nothing is unsaved`);
        }
        for (const trip of ['one trip', 'and another']) {
          const { length } = p.journal.sent;
          const back = await cameBack(p);
          assert.strictEqual(p.journal.sent.length - length, trip === 'one trip' && !seenTo ? 1 : 0, `${why}, ${trip}: sent once`);
          assert.deepStrictEqual(back.journal.kept.config.identity[key], ['a@x.example'], why);
          const field = back.byId(id);
          field.focus();
          await lookedAgain(back);
          assert.deepStrictEqual([field.value, errorBy(back, field), boxes(back).length, back.journal.sent.length, back.kept().unfinished], ['a@x.example, ', '', 0, 0, false], `${why}, ${trip}`);
          p = back;
        }
        const field = p.byId(id);
        typeOn(p, field, `${field.value}b@y.example`);
        leaveField(p, field);
        await waited(p);
        assert.deepStrictEqual(p.journal.kept.config.identity[key], ['a@x.example', 'b@y.example'], why);
        p.leave();
      }
    }
  });

  await test("words saved without the space after them aren't called unsaved on the return", async () => {
    const facet = `/app/settings/facets/${SLUG}`;
    const fields = {
      "a facet's name": [facet, (p) => { p.press(p.byId('facetTitleDisplay')); return p.byId('facetTitleInput'); }],
      "a facet's description": [facet, (p) => { p.press(p.byId('facetDescDisplay')); return p.byId('facetDescInput'); }],
      "an activity's words": [`${facet}#activities`, (p) => { p.press(p.qa('.activity-desc-editable')[0]); return p.q('.activity-desc-input'); }],
      'the words for a kind of screen': ['/app/settings/#vision', (p) => { const row = kindRow(p, 'social'); p.press(row.querySelector('.vision-kind-name')); return row.querySelector('.vision-kind-text'); }],
      'a rule': ['/app/settings/#vision', (p) => { p.press(p.qa('.redact-text')[0]); return p.qa('.redact-input')[0]; }],
      'a name': ['/app/settings/#profile', (p) => p.byId('field-name')],
    };
    for (const [name, [address, open]] of Object.entries(fields)) {
      const p = await keptPage(address);
      const field = open(p);
      blursAsABrowser(p, field);
      typeOn(p, field, 'my own words ');
      const back = await cameBack(p);
      assert.strictEqual(p.journal.sent.length, 1, `${name}: sent once`);
      await lookedAgain(back);
      assert.deepStrictEqual([boxes(back).length, unsavedRules(back).length, back.qa('.status-error').length, back.journal.sent.length, back.kept().unfinished], [0, 0, 0, 0, false], name);
      back.leave();
    }
  });

  await test("words typed before settings could be read stay, with the ones that were kept beside them", async () => {
    const p = await keptPage('/app/settings/#profile');
    await refuse(p, () => typed(p, 'field-name', 'kept words'));
    p.byId('tab-profile').focus();
    const { state } = p.kept();
    p.leave();
    let answers = null;
    const back = await keptPage('/app/settings/#profile', () => {}, state, (page) => { answers = unanswered(page, '/app/settings/api/config'); });
    await readsOver(back);
    const field = back.byId('field-name');
    field.focus();
    field.value = 'newer words';
    back.doc.dispatch(field, { type: 'input' });
    answers();
    await returned(back);
    await readsOver(back);
    assert.strictEqual(field.value, 'newer words');
    assert.deepStrictEqual([boxes(back).map((box) => box.textContent.includes('kept words')), back.kept().unfinished], [[true], true]);
    back.leave();
  });

  await test('every text that is saved as it is left goes with a page that closes, in a request that outlives it', async () => {
    const facet = `/app/settings/facets/${SLUG}`;
    const fields = {
      "a facet's name": [facet, (p) => { p.press(p.byId('facetTitleDisplay')); return p.byId('facetTitleInput'); }],
      "a facet's description": [facet, (p) => { p.press(p.byId('facetDescDisplay')); return p.byId('facetDescInput'); }],
      "an activity's words": [`${facet}#activities`, (p) => { p.press(p.qa('.activity-desc-editable')[0]); return p.q('.activity-desc-input'); }],
      'the words for a kind of screen': ['/app/settings/#vision', (p) => { const row = kindRow(p, 'social'); p.press(row.querySelector('.vision-kind-name')); return row.querySelector('.vision-kind-text'); }],
      'a rule': ['/app/settings/#vision', (p) => { p.press(p.qa('.redact-text')[0]); return p.qa('.redact-input')[0]; }],
    };
    for (const [name, [address, open]] of Object.entries(fields)) {
      for (const shown of [false, true]) {
        const p = await keptPage(address);
        if (shown) {
          p.window.fire({ type: 'pagehide', persisted: true });
          p.window.fire({ type: 'pageshow', persisted: true });
        }
        const field = open(p);
        blursAsABrowser(p, field);
        typeOn(p, field, 'my own words');
        if (shown) field.blur();
        else p.window.fire({ type: 'pagehide', persisted: false });
        await settle();
        const sent = p.writes().filter((call) => call.method !== 'GET').map((call) => [call.keepalive, call.body.includes('my own words')]);
        assert.deepStrictEqual(sent, [[!shown, true]], `${name}, ${shown ? 'on a page that was shown again' : 'as the page closes'}`);
        p.leave();
      }
    }
  });

  await test("a page closed with the owner still in a field sends what is there, and is asked about while it isn't sure whose journal answers", async () => {
    const holds = new Set();
    const p = await boot(env, '/app/settings/#profile');
    p.window.solPlaces = { holdPage(fn) { holds.add(fn); return () => holds.delete(fn); } };
    const asks = () => [...holds].some((fn) => fn());
    const lock = p.window.solDashboardLock = { doubtful: false, proven: false };
    p.holds.push((call) => call.method === 'PUT');
    const field = p.byId('field-preferred');
    const had = field.value;
    const write = (text) => { typeInto(field, text); p.doc.dispatch(field, { type: 'input' }); };
    blursAsABrowser(p, field);
    assert.ok(!asks(), 'nothing is typed');
    write('lab');
    assert.ok(asks(), 'not sure whose journal answers');
    write(had);
    assert.ok(!asks(), 'typed and taken out again');
    write('lab');
    lock.proven = true;
    assert.ok(!asks(), 'the page is sure: it goes with the page');
    p.window.fire({ type: 'pagehide', persisted: false });
    assert.deepStrictEqual(configPuts(p).map((call) => [JSON.parse(call.body).data, call.keepalive]), [[{ preferred: 'lab' }, true]]);
    assert.strictEqual(holds.size, 1, 'on its way, it is still asked about when the page stays after all');
    lock.proven = false;
    assert.ok(asks());
    configPuts(p)[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
    await settle();
    assert.strictEqual(holds.size, 0, 'once it has its answer nothing listens any more');
  });

  await test("words that weren't saved after the owner had left are there when settings is opened from the notice", async () => {
    const p = await keptPage('/app/settings/#profile');
    const holds = new Set();
    p.window.solPlaces = { arriving: () => null, drew() {}, ...p.window.solPlaces, holdPage(fn) { holds.add(fn); return () => holds.delete(fn); } };
    const held = () => [holds.size > 0, [...holds].some((fn) => fn())];
    p.journal.mode = 'late';
    typed(p, 'field-name', 'kept words');
    await waited(p);
    p.leave();
    p.journal.sent[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
    await settle();
    assert.strictEqual(p.notices.length, 1);
    assert.deepStrictEqual(held(), [true, true], 'nothing sends them again, so the page asks before it goes');
    p.journal.mode = null;
    await p.arrive(p.notices[0].action);
    await readsOver(p);
    assert.deepStrictEqual(held(), [false, false], 'the shell asks settings about them from here on');
    const field = p.byId('field-name');
    assert.deepStrictEqual([activeSection(p), field.value, Boolean(errorBy(p, field)), p.kept().unfinished], ['section-profile', 'kept words', true, true]);
    assert.strictEqual(p.journal.sent.length, 1, 'and nothing is sent again');
    p.leave();
    await p.arrive('/app/settings/#profile');
    await readsOver(p);
    assert.ok(p.byId('field-name').value !== 'kept words', 'once');
    p.leave();
    await settle();
    assert.deepStrictEqual(held(), [false, false]);
    // Taken after the owner had left, there is nothing to ask about.
    await p.arrive('/app/settings/#profile');
    await readsOver(p);
    p.journal.mode = 'late';
    typed(p, 'field-name', 'taken words');
    await waited(p);
    p.leave();
    p.journal.late.at(-1)();
    await settle();
    assert.deepStrictEqual(held(), [false, false]);
  });

  await test("a kind's words and a rule that waited their turn as the owner left are there too, and not in another journal", async () => {
    for (const another of [false, true]) {
      const p = await keptPage('/app/settings/#vision');
      const had = kindRow(p, 'social').querySelector('.vision-kind-text').value;
      p.journal.mode = 'late';
      for (const [kind, words] of [['calendar', 'the first ones'], ['social', 'my own words']]) {
        const row = kindRow(p, kind);
        p.press(row.querySelector('.vision-kind-name'));
        row.querySelector('.vision-kind-text').value = words;
        p.doc.dispatch(row.querySelector('.vision-kind-text'), { type: 'blur', bubbles: false });
      }
      for (const rule of ['third rule', 'fourth rule']) {
        p.byId('redactAddInput').value = rule;
        p.press(p.byId('redactAddBtn'));
      }
      await settle();
      const { length } = p.journal.sent;
      const holds = new Set();
      p.window.solPlaces = { arriving: () => null, drew() {}, ...p.window.solPlaces, holdPage(fn) { holds.add(fn); return () => holds.delete(fn); } };
      p.leave();
      await settle();
      assert.ok(p.journal.sent.length === length && p.notices.length > 0, 'what waited is told, and not sent');
      assert.ok([...holds].some((fn) => fn()), 'and the page asks before it goes');
      if (another) p.window.solDashboardLock = { ...p.window.solDashboardLock, left: true };
      p.journal.mode = null;
      await p.arrive('/app/settings/#vision');
      await readsOver(p);
      assert.strictEqual(kindRow(p, 'social').querySelector('.vision-kind-text').value, another ? had : 'my own words');
      assert.strictEqual(kindRow(p, 'social').querySelector('.vision-kind-panel').hidden, another, 'and the row with them is open');
      await lookedAgain(p);
      assert.deepStrictEqual(unsavedRules(p).map(([rule]) => rule), another ? [] : ['fourth rule'], 'the other is still on its way');
      p.journal.sent.forEach((call) => call.answer({ error: 'no', reason_code: 'invalid_config_value' }, 400));
      await waited(p);
      assert.deepStrictEqual(unsavedRules(p).map(([rule]) => rule), another ? [] : ['fourth rule', 'third rule'], 'the journal has neither');
      p.leave();
    }
  });

  // Where the owner's words are in each of the page's own fields: how it's opened, and what it shows.
  const OWN_FIELDS = {
    'a name': ['/app/settings/#profile', (p) => p.byId('field-name'), (p) => p.byId('field-name').value],
    'the words for a kind of screen': ['/app/settings/#vision', (p) => { const row = kindRow(p, 'social'); p.press(row.querySelector('.vision-kind-name')); return row.querySelector('.vision-kind-text'); }, (p) => kindRow(p, 'social').querySelector('.vision-kind-text').value],
    'a rule': ['/app/settings/#vision', (p) => { p.press(p.qa('.redact-text')[0]); return p.qa('.redact-input')[0]; }, (p) => unsavedRules(p).map(([rule]) => rule).join()],
    "a facet's name": [`/app/settings/facets/${SLUG}`, (p) => { p.press(p.byId('facetTitleDisplay')); return p.byId('facetTitleInput'); }, (p) => p.byId('facetTitleInput').value],
    "a facet's description": [`/app/settings/facets/${SLUG}`, (p) => { p.press(p.byId('facetDescDisplay')); return p.byId('facetDescInput'); }, (p) => p.byId('facetDescInput').value],
    "an activity's words": [`/app/settings/facets/${SLUG}#activities`, (p) => { p.press(p.qa('.activity-desc-editable')[0]); return p.q('.activity-desc-input'); }, (p) => p.q('.activity-desc-input')?.value],
  };

  await test('words that would only get in line as the page goes hold it, and nothing else in the field does', async () => {
    const lines = {
      'a kind of screen': ['calendar', (p) => { const row = kindRow(p, 'social'); p.press(row.querySelector('.vision-kind-name')); return row.querySelector('.vision-kind-text'); }],
      'a rule': [null, (p) => { p.press(p.qa('.redact-text')[0]); return p.qa('.redact-input')[0]; }],
    };
    for (const [name, [kind, into]] of Object.entries(lines)) {
      const p = await keptPage('/app/settings/#vision');
      const holds = new Set();
      p.window.solPlaces = { ...p.window.solPlaces, holdPage(fn) { holds.add(fn); return () => holds.delete(fn); } };
      p.window.solDashboardLock = { ...p.window.solDashboardLock, proven: true };
      const asks = () => [...holds].some((fn) => fn());
      const field = into(p);
      blursAsABrowser(p, field);
      const had = field.value;
      typeOn(p, field, 'typed with nothing before it');
      assert.strictEqual(asks(), false, `${name}: leaving it sends it`);
      typeOn(p, field, had);
      p.journal.mode = 'late';
      if (kind) {
        const other = kindRow(p, kind).querySelector('.vision-kind-text');
        other.value = 'the first ones';
        p.doc.dispatch(other, { type: 'blur', bubbles: false });
      } else {
        p.byId('redactAddInput').value = 'the first rule';
        p.press(p.byId('redactAddBtn'));
      }
      await waited(p);
      assert.deepStrictEqual([p.journal.sent.length, asks()], [1, false], `${name}: as it was`);
      typeOn(p, field, 'behind another');
      assert.strictEqual(asks(), true, name);
      p.journal.late[0]();
      await waited(p);
      assert.strictEqual(asks(), false, `${name}: the one before it is over`);
      p.leave();
    }
  });

  await test('what leaving a field would still send is unsent, also a rule emptied and a value put back after a save nobody could vouch for', async () => {
    const holds = new Set();
    const unsent = (p) => { p.window.solDashboardLock.proven = false; const asks = [...holds].some((fn) => fn()); p.window.solDashboardLock.proven = true; return [p.kept({ whole: true }).unfinished, asks]; };
    const at = async (address) => { const p = await keptPage(address); holds.clear(); p.window.solPlaces = { ...p.window.solPlaces, holdPage(fn) { holds.add(fn); return () => holds.delete(fn); } }; return p; };
    let p = await at('/app/settings/#vision');
    p.press(p.qa('.redact-text')[0]);
    const rule = p.qa('.redact-input')[0];
    blursAsABrowser(p, rule);
    const had = rule.value;
    typeOn(p, rule, '');
    assert.deepStrictEqual(unsent(p), [true, true], 'a rule emptied');
    typeOn(p, rule, had);
    assert.deepStrictEqual(unsent(p), [false, false], 'and written again');
    typeOn(p, rule, '');
    rule.blur();
    await settle();
    assert.strictEqual(p.journal.sent.length, 1, 'it is what leaving it sends');
    p.leave();
    // Saved with Enter, and the owner still in the field.
    p = await at('/app/settings/#vision');
    const words = OWN_FIELDS['the words for a kind of screen'][1](p);
    blursAsABrowser(p, words);
    const old = words.value;
    p.journal.mode = 'late';
    typeOn(p, words, 'my own words');
    p.key(words, 'Enter');
    await waited(p);
    typeOn(p, words, old);
    assert.deepStrictEqual(unsent(p), [true, true], 'put back while they are on their way');
    typeOn(p, words, 'my own words');
    p.journal.late[0]();
    await settle();
    assert.deepStrictEqual([p.journal.sent.length, unsent(p)], [1, [false, false]], 'saved, and the owner still there');
    p.leave();
    p = await at('/app/settings/#profile');
    const field = p.byId('field-name');
    const name = field.value;
    blursAsABrowser(p, field);
    p.journal.mode = 'none';
    typed(p, 'field-name', 'other words');
    await waited(p);
    p.clock.advance(70000);
    await settle();
    p.journal.mode = null;
    typeOn(p, field, name);
    assert.deepStrictEqual(unsent(p), [true, true], 'put back, and what was sent can still land');
    p.leave();
  });

  await test("the notice about words that weren't saved after the owner had left opens the place they belong to", async () => {
    const placeOf = (p) => (p.window.location.pathname.includes('/facets/') ? p.q('[data-facet-detail-tab][aria-selected="true"]').dataset.facetDetailTab : p.q('.settings-section.active').id);
    const ways = Object.entries(OWN_FIELDS).flatMap(([name, [address, open, shows]]) => [[name, address, open, shows, true], [`${name}, still in the field`, address, open, shows, false]]);
    const [, open, shows] = OWN_FIELDS["an activity's words"];
    ways.push(["an activity's words, on a tab opened by hand", `/app/settings/facets/${SLUG}`, async (p) => { p.press(p.q('[data-facet-detail-tab="activities"]')); await settle(); return open(p); }, shows, false]);
    for (const [name, address, into, words, left] of ways) {
      const p = await keptPage(address);
      p.journal.mode = 'late';
      const field = await into(p);
      const place = placeOf(p);
      blursAsABrowser(p, field);
      typeOn(p, field, 'my own words');
      if (left) field.blur();
      await waited(p);
      p.leave();
      await settle();
      assert.strictEqual(p.journal.sent.length, 1, name);
      p.journal.sent[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
      await settle();
      assert.strictEqual(p.notices.length, 1, name);
      p.journal.mode = null;
      await p.arrive(p.notices[0].action);
      await readsOver(p);
      assert.deepStrictEqual([placeOf(p), words(p)], [place, 'my own words'], name);
      p.leave();
    }
    // Back to another section first, with the owner still in the field, and then out of settings.
    let p = await keptPage('/app/settings/#vision');
    const [, kind] = OWN_FIELDS['the words for a kind of screen'];
    const field = kind(p);
    blursAsABrowser(p, field);
    p.journal.mode = 'late';
    typeOn(p, field, 'my own words');
    p.window.location.set(`${ORIGIN}/app/settings/#guide`);
    p.window.fire({ type: 'hashchange' });
    await settle();
    assert.strictEqual(activeSection(p), 'section-guide');
    p.leave();
    await settle();
    p.journal.sent[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
    await settle();
    assert.deepStrictEqual(p.notices.map((one) => one.action), ['/app/settings/#vision']);
    // One that had to wait its turn was asked for where it was typed, whatever is open as it goes.
    p = await keptPage('/app/settings/#vision');
    const add = (text) => { p.byId('redactAddInput').value = text; p.key(p.byId('redactAddInput'), 'Enter'); };
    p.journal.mode = 'late';
    add('the first one');
    add('the second one');
    await waited(p);
    await openSection(p, 'storage');
    p.journal.late[0]();
    await settle();
    p.leave();
    await settle();
    p.journal.sent[1].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
    await settle();
    assert.deepStrictEqual(p.notices.map((one) => one.action), ['/app/settings/#vision']);
  });

  await test('words whose save was on its way are there however settings is opened next, unless the journal has them by then', async () => {
    for (const [name, [address, open, shows]] of Object.entries(OWN_FIELDS)) {
      for (const landed of [false, true]) {
        const why = `${name}, ${landed ? 'saved' : 'refused'}`;
        const p = await keptPage(address);
        p.journal.mode = 'late';
        const field = open(p);
        blursAsABrowser(p, field);
        typeOn(p, field, 'my own words');
        field.blur();
        await waited(p);
        assert.deepStrictEqual([p.journal.sent.length, p.kept().unfinished], [1, false], why);
        p.leave();
        if (landed) p.journal.late[0]();
        else p.journal.sent[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
        await settle();
        p.journal.mode = null;
        await p.arrive(address);
        await readsOver(p);
        await lookedAgain(p);
        await readsOver(p);
        if (!landed) assert.strictEqual(shows(p), 'my own words', why);
        assert.deepStrictEqual([p.kept().unfinished, boxes(p).length, p.journal.sent.length], [!landed, 0, 1], why);
        p.leave();
      }
    }
  });

  // Where words are again on a return. A rule is written anew each time.
  const IN = {
    'a name': (p) => p.byId('field-name'),
    'the words for a kind of screen': (p) => kindRow(p, 'social').querySelector('.vision-kind-text'),
    "a facet's name": (p) => p.byId('facetTitleInput'),
    "a facet's description": (p) => p.byId('facetDescInput'),
    "an activity's words": (p) => p.q('.activity-desc-input'),
  };

  // Whether something holds the page.
  const asksOf = (p) => {
    const holds = new Set();
    p.window.solPlaces = { arriving: () => null, drew() {}, ...p.window.solPlaces, holdPage(fn) { holds.add(fn); return () => holds.delete(fn); } };
    p.window.solDashboardLock = { doubtful: false, proven: true };
    return () => [...holds].some((fn) => fn());
  };
  // At the field, or as a notice.
  const saysSo = (p) => p.qa('.status-error, .control-save-error').some((el) => el.textContent) || p.notices.some((one) => !one.gone);

  await test('what is typed after coming back to settings while a save is out is saved after it, and the same words are not sent again', async () => {
    for (const [name, [address, open, shows]] of Object.entries(OWN_FIELDS)) {
      if (!IN[name]) continue;
      for (const landed of [true, false]) for (const next of ['the same', 'other words', 'what was there']) {
        const why = `${name}, ${landed ? 'saved' : 'refused'}, ${next}`;
        const p = await keptPage(address);
        p.journal.mode = 'late';
        const field = open(p);
        blursAsABrowser(p, field);
        const had = field.value;
        typeOn(p, field, 'my own words');
        field.blur();
        await waited(p);
        p.leave();
        p.journal.mode = null;
        await p.arrive(address);
        await readsOver(p);
        await lookedAgain(p);
        // The words of an activity show in its row while they are being saved, and an editor
        // opened there starts from them.
        const inRow = !IN[name](p);
        assert.strictEqual(inRow, name === "an activity's words", why);
        if (inRow) assert.ok(p.qa('.activity-desc-editable').some((el) => el.textContent === 'my own words'), why);
        const again = IN[name](p) || open(p);
        assert.deepStrictEqual([again.value, p.journal.sent.length], ['my own words', 1], why);
        // A facet's description takes no others while it is being saved, as after any press.
        assert.strictEqual(Boolean(again.readOnly), name === "a facet's description", why);
        if (again.readOnly && next !== 'the same') { p.leave(); continue; }
        const text = { 'the same': 'my own words', 'other words': 'other words', 'what was there': had }[next];
        blursAsABrowser(p, again);
        typeOn(p, again, text);
        again.blur();
        await waited(p);
        assert.strictEqual(p.journal.sent.length, 1, `${why}: one at a time`);
        if (landed) p.journal.late[0]();
        else p.journal.sent[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
        await settle();
        await readsOver(p);
        await waited(p);
        await readsOver(p);
        // Taken back, and refused: the journal has it already.
        const sent = next === 'the same' || (next === 'what was there' && !landed && p.journal.sent.length === 1) ? 1 : 2;
        assert.deepStrictEqual([p.journal.sent.length, p.kept().unfinished], [sent, next === 'the same' && !landed], why);
        const seen = [shows(p), IN[name](p)?.value, ...p.qa('.activity-desc-editable').map((el) => el.textContent)];
        assert.ok(seen.some((one) => one?.includes(text)), `${why}: ${seen}`);
        p.leave();
      }
    }
  });

  await test('what the journal had, typed again while nobody knows whether other words were saved, is a change, also after a return', async () => {
    for (const [name, [address, open, shows]] of Object.entries(OWN_FIELDS)) {
      if (!IN[name]) continue;
      for (const away of [false, true]) {
        const why = `${name}, ${away ? 'back' : 'on the page'}`;
        const p = await keptPage(address);
        p.journal.mode = 'late';
        const field = open(p);
        blursAsABrowser(p, field);
        const had = field.value;
        typeOn(p, field, 'my own words');
        field.blur();
        await waited(p);
        p.journal.mode = null;
        if (away) { p.leave(); await p.arrive(address); await readsOver(p); }
        for (let n = 0; n < 8; n += 1) { p.clock.advance(10000); await settle(); await readsOver(p); }
        const again = IN[name](p)?.checkVisibility?.() === false ? open(p) : IN[name](p) || open(p);
        assert.strictEqual(again.value, 'my own words', why);
        blursAsABrowser(p, again);
        typeOn(p, again, had);
        // Saved as the owner leaves the field, so it counts as on its way.
        assert.ok(p.kept().state.typed.some((one) => one.now === had.trim()), `${why}: typed`);
        again.blur();
        await waited(p);
        // The other one lands after all, and then this one goes.
        assert.strictEqual(p.journal.sent.length, 1, `${why}: one at a time`);
        p.journal.late[0]();
        await settle();
        await readsOver(p);
        await waited(p);
        await readsOver(p);
        assert.strictEqual(p.journal.sent.length, 2, `${why}: sent`);
        assert.strictEqual(p.kept().unfinished, false, `${why}: saved`);
        assert.ok([shows(p), ...p.qa('.activity-desc-editable').map((el) => el.textContent)].some((one) => one?.includes(had)), why);
        p.leave();
      }
    }
  });

  // The daily time has a button of its own.
  const TIMED = { ...Object.fromEntries(Object.entries(OWN_FIELDS).filter(([name]) => IN[name])), 'the daily time': ['/app/settings/#storage', (p) => p.byId('maintenanceTime'), (p) => p.byId('maintenanceTime').value] };
  const mineIn = (name) => (name === 'the daily time' ? '05:15' : 'my own words');
  const into = (p, name) => {
    const field = name === 'the daily time' ? p.byId('maintenanceTime') : IN[name](p);
    const el = field && field.checkVisibility?.() !== false ? field : TIMED[name][1](p);
    blursAsABrowser(p, el);
    return el;
  };
  const sends = async (p, name, field) => {
    if (name === 'the daily time') p.press(p.byId('applyMaintenanceTime'));
    else { field.focus(); field.blur(); }
    await waited(p);
  };
  const minute = async (p, times = 8) => { for (let n = 0; n < times; n += 1) { p.clock.advance(10000); await settle(); await readsOver(p); } };
  // Typed and sent, and nobody knows for a minute.
  const outForLong = async (name, mode = 'late') => {
    const p = await keptPage(TIMED[name][0]);
    p.journal.mode = mode;
    const field = into(p, name);
    const had = field.value;
    typeOn(p, field, mineIn(name));
    await sends(p, name, field);
    p.journal.mode = null;
    await minute(p);
    return { p, had };
  };
  const wordsKept = (p) => p.kept().state.typed.map((one) => one.now);

  await test('what the journal had, sent again while another save has no answer, stays the owner\'s until it is saved', async () => {
    for (const name of Object.keys(TIMED)) {
      const { p, had } = await outForLong(name);
      let field = into(p, name);
      typeOn(p, field, had);
      await sends(p, name, field);
      await minute(p, 5);
      field = into(p, name);
      assert.deepStrictEqual([field.value, wordsKept(p), p.journal.sent.length], [had, [had.trim()], 1], `${name}: it didn't go`);
      p.journal.late[0]();
      await settle();
      await readsOver(p);
      field = into(p, name);
      assert.deepStrictEqual([field.value, wordsKept(p)], [had, [had.trim()]], `${name}: the other one landed`);
      await sends(p, name, field);
      await readsOver(p);
      await waited(p);
      await readsOver(p);
      assert.deepStrictEqual([p.kept().unfinished, p.journal.sent.length], [false, 2], `${name}: saved`);
      p.leave();
    }
  });

  await test('what the journal had, typed again and left while another save can still land, is the owner\'s on the return', async () => {
    for (const name of Object.keys(TIMED)) for (const how of ['at once', 'after a minute']) {
      const why = `${name}, ${how}`;
      const p = await keptPage(TIMED[name][0]);
      p.journal.mode = 'late';
      let field = into(p, name);
      const had = field.value;
      typeOn(p, field, mineIn(name));
      await sends(p, name, field);
      p.journal.mode = null;
      if (how !== 'at once') await minute(p);
      field = into(p, name);
      // It takes nothing until its save has ended, or for a minute.
      if (field.readOnly) { assert.strictEqual(how, 'at once', why); p.leave(); continue; }
      typeOn(p, field, had);
      await sends(p, name, field);
      p.leave();
      await p.arrive(TIMED[name][0]);
      await readsOver(p);
      await minute(p, 5);
      p.journal.late[0]();
      await settle();
      await readsOver(p);
      await minute(p, 2);
      const lost = p.journal.sent.length === 1 && !p.kept().unfinished;
      assert.deepStrictEqual([into(p, name).value, lost], [had, false], why);
      p.leave();
    }
  });

  await test('what the journal had, typed again after another save got no answer that says anything, is a change', async () => {
    for (const name of Object.keys(TIMED)) {
      const { p, had } = await outForLong(name, 'none');
      const field = into(p, name);
      field.focus();
      typeOn(p, field, had);
      assert.deepStrictEqual(wordsKept(p), [had.trim()], name);
      p.leave();
    }
  });

  await test('what is typed over a save without an answer stays when the save is found in the journal', async () => {
    for (const name of Object.keys(TIMED)) for (const text of ['had', 'other']) {
      const why = `${name}, ${text}`;
      const { p, had } = await outForLong(name);
      const next = text === 'had' ? had : name === 'the daily time' ? '06:30' : 'other words';
      const field = into(p, name);
      field.focus();
      typeOn(p, field, next);
      p.journal.commit(p.journal.sent[0]);
      await lock(p);
      await unlock(p);
      await settle();
      await readsOver(p);
      assert.deepStrictEqual([into(p, name).value, wordsKept(p)], [next, [next.trim()]], why);
      p.leave();
    }
  });

  await test("a facet's description typed on after a minute stays when the first one lands", async () => {
    for (const away of [false, true]) for (const next of ['other words', 'my own words, and more']) {
      const { p } = await outForLong("a facet's description");
      if (away) { p.leave(); await p.arrive(TIMED["a facet's description"][0]); await readsOver(p); await minute(p); }
      let field = into(p, "a facet's description");
      field.focus();
      typeOn(p, field, next);
      p.journal.late[0]();
      await settle();
      await readsOver(p);
      field = p.byId('facetDescInput');
      assert.deepStrictEqual([field.style.display, field.value, wordsKept(p)], ['block', next, [next]], next);
      blursAsABrowser(p, field);
      field.blur();
      await waited(p);
      await readsOver(p);
      assert.deepStrictEqual([p.kept().unfinished, p.journal.sent.length, p.byId('facetDescDisplay').textContent], [false, 2, next], `${next}: saved`);
      p.leave();
    }
  });

  await test('a field that was only clicked into sends nothing, also while a save of it has no answer', async () => {
    // A reset, and own words given up with Escape: the box has the journal's old text.
    for (const how of ['reset', 'escape']) for (const landed of ['before', 'after', 'while in it']) {
      const why = `${how}, landed ${landed}`;
      const p = await keptPage('/app/settings/#vision');
      const name = how === 'reset' ? 'calendar' : 'social';
      const row = kindRow(p, name);
      const text = row.querySelector('.vision-kind-text');
      p.press(row.querySelector('.vision-kind-name'));
      blursAsABrowser(p, text);
      const had = text.value;
      p.journal.mode = 'late';
      if (how === 'reset') p.press(row.querySelector('.vision-kind-reset'));
      else { typeOn(p, text, 'my own words'); text.blur(); }
      await waited(p);
      if (how === 'reset') { text.focus(); text.blur(); await waited(p); }
      p.journal.mode = null;
      await minute(p);
      if (how === 'escape') { text.focus(); p.key(text, 'Escape'); text.blur(); await waited(p); }
      const lands = async () => { p.journal.late[0](); await settle(); await readsOver(p); await waited(p); };
      const click = async () => { text.focus(); if (landed === 'while in it') await lands(); text.blur(); await waited(p); await readsOver(p); };
      if (landed === 'before') await lands();
      await click();
      if (landed === 'after') await lands();
      const { extraction } = p.journal.kept.vision.categories[name] || {};
      assert.deepStrictEqual([p.kept().unfinished, p.journal.sent.length, extraction], [false, 1, how === 'reset' ? undefined : 'my own words'], why);
      if (extraction) assert.strictEqual(text.value, extraction, `${why}: the box has what the journal has`);
      else assert.notStrictEqual(text.value, had, `${why}: the box has the default`);
      p.leave();
    }
    // An activity's row, a facet's name and its description, opened on what the journal has.
    for (const name of ["an activity's words", "a facet's name", "a facet's description"]) {
      const { p } = await outForLong(name);
      p.key(into(p, name), 'Escape');
      const field = into(p, name);
      const had = field.value;
      const { length } = p.journal.sent;
      if (had === 'my own words') { p.leave(); continue; }
      p.journal.late[0]();
      await settle();
      field.focus();
      field.blur();
      await waited(p);
      await readsOver(p);
      assert.strictEqual(p.journal.sent.length, length, name);
      p.leave();
    }
  });

  await test('what the journal had, typed on a later visit after an answer was lost, is saved as the field is left', async () => {
    const ZONE = ['/app/settings/#profile', (p) => p.byId('field-timezone')];
    for (const name of [...Object.keys(TIMED), 'the time zone']) {
      const zone = name === 'the time zone';
      const p = await keptPage(zone ? ZONE[0] : TIMED[name][0]);
      const field = () => (zone ? ZONE[1](p) : into(p, name));
      const press = async () => (zone ? (p.press(p.byId('saveTimezoneBtn')), waited(p)) : sends(p, name, field()));
      p.journal.mode = 'none';
      const had = field().value;
      typeOn(p, field(), zone ? 'Europe/Berlin' : mineIn(name));
      await press();
      await minute(p, 1);
      p.leave();
      await p.arrive(zone ? ZONE[0] : TIMED[name][0]);
      await readsOver(p);
      await minute(p, 1);
      // What the lost one left behind.
      p.journal.mode = null;
      p.journal.commit(p.journal.sent[0]);
      typeOn(p, field(), had);
      assert.ok(wordsKept(p).includes(had.trim()), `${name}: a change`);
      await press();
      await readsOver(p);
      await waited(p);
      assert.deepStrictEqual([p.journal.sent.length, p.kept().unfinished, field().value], [2, false, had], name);
      p.leave();
    }
  });

  await test('words still being typed as the page goes are asked about when an earlier save there has no answer', async () => {
    for (const name of Object.keys(TIMED).filter((one) => one !== 'the daily time')) {
      // The name goes with the page, whatever went before it.
      const goes = name === 'a name';
      for (const visit of ['the same visit', 'a later visit']) for (const words of ['others', 'the same as before', 'what was there']) {
        const why = `${name}, ${visit}, ${words}`;
        const p = await keptPage(TIMED[name][0]);
        const asks = asksOf(p);
        p.journal.mode = 'none';
        const had = into(p, name).value;
        typeOn(p, into(p, name), mineIn(name));
        await sends(p, name, into(p, name));
        await minute(p, 1);
        p.journal.mode = null;
        if (visit === 'a later visit') {
          p.leave();
          await p.arrive(TIMED[name][0]);
          await readsOver(p);
          await minute(p, 1);
        }
        assert.strictEqual(asks(), false, `${why}: nothing typed yet`);
        const field = into(p, name);
        field.focus();
        typeOn(p, field, `${had}q`);
        typeOn(p, field, { others: 'typed as the page goes', 'the same as before': mineIn(name), 'what was there': had }[words]);
        assert.strictEqual(asks(), !goes, why);
        assert.strictEqual(p.kept({ whole: true }).unfinished, true, `${why}: a load of the whole page is held`);
        // Only an answer that isn't certain is asked about when it does go with the page.
        p.window.solDashboardLock.proven = false;
        assert.strictEqual(asks(), true, `${why}: nobody knows whose journal answers`);
        p.leave();
      }
    }
  });

  await test('a saved list put back to what it was on a later visit, after an answer was lost, is kept', async () => {
    const p = await keptPage('/app/settings/#profile', (kept) => { kept.config.identity.email_addresses = ['a@x.example', 'b@x.example']; });
    const field = () => { const el = p.byId('field-emails'); blursAsABrowser(p, el); return el; };
    const had = field().value;
    p.journal.mode = 'none';
    field().focus();
    typeOn(p, field(), 'z@y.example');
    field().blur();
    await waited(p);
    await minute(p, 1);
    p.leave();
    await p.arrive('/app/settings/#profile');
    await readsOver(p);
    await minute(p, 1);
    p.journal.mode = null;
    field().focus();
    typeOn(p, field(), had);
    assert.deepStrictEqual(p.kept().state.typed.map(({ id, now }) => [id, now]), [['field-emails', had]]);
    p.leave();
  });

  await test('a redaction rule takes no other words while a change of it is on its way, and does again once that is over', async () => {
    const at = '/app/settings/#vision';
    const texts = (p) => p.qa('.redact-text').map((el) => el.textContent);
    const opens = (p, n = 0) => { p.press(p.qa('.redact-text')[n]); return p.qa('.redact-input')[n].style.display === 'block'; };
    for (const visit of ['the same visit', 'after a return']) for (const how of ['saved', 'never answered']) {
      const why = `${visit}, ${how}`;
      const p = await keptPage(at);
      const [had, other] = texts(p);
      assert.ok(opens(p));
      let input = p.qa('.redact-input')[0];
      blursAsABrowser(p, input);
      p.journal.mode = 'late';
      typeOn(p, input, 'my own rule');
      input.blur();
      await settle();
      p.journal.mode = null;
      if (visit === 'after a return') {
        const { state, out } = p.kept();
        const given = JSON.parse(JSON.stringify(state));
        p.leave();
        p.window.solPlaces = { drew() {}, holdPage: () => () => {}, ...p.window.solPlaces, arriving: () => given, arrivingOut: () => out };
        await p.arrive(at);
        await readsOver(p);
      }
      assert.deepStrictEqual([texts(p)[0], opens(p)], [had, false], `${why}: held`);
      p.press(p.qa('.redact-remove')[0]);
      await settle();
      assert.strictEqual(p.journal.sent.length, 1, `${why}: nor is it taken out`);
      assert.ok(opens(p, 1), `${why}: another rule isn't`);
      input = p.qa('.redact-input')[1];
      blursAsABrowser(p, input);
      input.blur();
      if (how === 'saved') p.journal.late[0]();
      await settle();
      await readsOver(p);
      await waited(p);
      await minute(p);
      if (how === 'saved') {
        assert.deepStrictEqual([texts(p), unsavedRules(p).length], [['my own rule', other], 0], why);
        assert.ok(opens(p), `${why}: open again`);
        input = p.qa('.redact-input')[0];
        blursAsABrowser(p, input);
        typeOn(p, input, had);
        input.blur();
        await waited(p);
        await readsOver(p);
        assert.deepStrictEqual([texts(p), unsavedRules(p).length, p.kept().unfinished], [[had, other], 0, false], `${why}: changed back`);
      } else {
        // Nobody knows whether it was made, and the page says so.
        assert.deepStrictEqual([texts(p)[0], unsavedRules(p)[0]?.[0], opens(p)], [had, 'my own rule', true], why);
        assert.strictEqual(p.journal.sent.length, 1, `${why}: sent once`);
        input = p.qa('.redact-input')[0];
        blursAsABrowser(p, input);
        input.blur();
        // Other words go with the page. The same ones again wouldn't, as nobody knows about
        // the first.
        const asks = asksOf(p);
        p.press(p.qa('.redact-text')[0]);
        input.focus();
        for (const [words, due] of [['another rule', false], ['my own rule', true]]) {
          typeOn(p, input, words);
          assert.strictEqual(asks(), due, `${why}: closing with ${words} typed`);
        }
      }
      p.leave();
    }
  });

  await test("a facet's name typed while another of its changes is saved goes with the page, and nobody is asked", async () => {
    const p = await keptPage(TIMED["a facet's name"][0]);
    const asks = asksOf(p);
    p.journal.mode = 'late';
    const description = into(p, "a facet's description");
    typeOn(p, description, 'my own words');
    await sends(p, "a facet's description", description);
    const field = into(p, "a facet's name");
    field.focus();
    typeOn(p, field, 'typed as the page goes');
    assert.strictEqual(asks(), false);
    const before = p.journal.sent.length;
    p.window.fire({ type: 'pagehide', persisted: false });
    await settle();
    assert.deepStrictEqual(p.journal.sent.slice(before).map(({ keepalive }) => keepalive), [true]);
    p.leave();
  });

  await test('the words a kind of screen had, typed again and not sent, are still said to be unsaved after a return', async () => {
    const { p, had } = await outForLong('the words for a kind of screen');
    const name = 'the words for a kind of screen';
    typeOn(p, into(p, name), had);
    await sends(p, name, into(p, name));
    await minute(p, 5);
    const given = JSON.parse(JSON.stringify(p.kept().state));
    p.leave();
    p.window.solPlaces = { drew() {}, holdPage: () => () => {}, ...p.window.solPlaces, arriving: () => given };
    await p.arrive(TIMED[name][0]);
    await readsOver(p);
    await waited(p);
    await minute(p, 2);
    const field = into(p, name);
    assert.deepStrictEqual([field.value, p.kept().unfinished], [had, true]);
    assert.ok(errorBy(p, field), 'the field says so');
    p.leave();
  });

  await test("a click into a facet's name doesn't drop the one that waits to be saved", async () => {
    const { p, had } = await outForLong("a facet's name");
    let field = into(p, "a facet's name");
    typeOn(p, field, had);
    field.blur();
    await waited(p);
    for (const when of ['while it waits', 'once it was not sent']) {
      field = into(p, "a facet's name");
      field.focus();
      assert.deepStrictEqual(wordsKept(p), [had], when);
      await minute(p, 5);
    }
    assert.strictEqual(p.kept().unfinished, true);
    p.leave();
  });

  await test('words for a kind of screen that were not saved stay when a level is picked that is not saved either', async () => {
    for (const mode of ['refuse', 'none']) {
      const p = await keptPage('/app/settings/#vision');
      const row = kindRow(p, 'social');
      const text = row.querySelector('.vision-kind-text');
      p.press(row.querySelector('.vision-kind-name'));
      blursAsABrowser(p, text);
      p.journal.mode = mode;
      text.focus();
      typeOn(p, text, 'my own words');
      text.blur();
      await waited(p);
      await readsOver(p);
      pick(p, row.querySelector('.vision-kind-level'), 'high');
      await waited(p);
      await readsOver(p);
      await waited(p);
      assert.deepStrictEqual([text.value, wordsKept(p)], ['my own words', ['my own words']], mode);
      p.leave();
    }
  });

  await test('escape in the box of a kind of screen that is being reset leaves the reset alone', async () => {
    const p = await keptPage('/app/settings/#vision');
    const row = kindRow(p, 'calendar');
    const text = row.querySelector('.vision-kind-text');
    p.press(row.querySelector('.vision-kind-name'));
    blursAsABrowser(p, text);
    p.journal.mode = 'late';
    p.press(row.querySelector('.vision-kind-reset'));
    text.focus();
    p.key(text, 'Escape');
    text.blur();
    await waited(p);
    p.journal.mode = null;
    p.journal.late[0]();
    await settle();
    await readsOver(p);
    await waited(p);
    assert.deepStrictEqual([p.journal.sent.length, p.journal.kept.vision.categories.calendar?.extraction, p.kept().unfinished], [1, undefined, false]);
    p.leave();
  });

  await test("what the journal had, typed in an activity's row before a late save is read, isn't lost", async () => {
    const name = "an activity's words";
    const { p, had } = await outForLong(name);
    let field = into(p, name);
    field.focus();
    typeOn(p, field, had);
    const reads = heldReads(p, `/app/settings/api/facet/${SLUG}/activities`);
    p.journal.late[0]();
    await settle();
    assert.deepStrictEqual(wordsKept(p), [had]);
    field = into(p, name);
    field.focus();
    field.blur();
    await waited(p);
    assert.strictEqual(p.journal.sent.length, 2, 'sent, before the list was read');
    p.holds.shift();
    reads.splice(0).forEach((call) => call.answer(JSON.parse(JSON.stringify({ activities: p.journal.kept.activities, defaults: [] }))));
    await settle();
    await readsOver(p);
    assert.deepStrictEqual([p.kept().unfinished, p.journal.kept.activities[0].description], [false, had]);
    p.leave();
  });

  await test("the words of an activity that weren't saved are there to be saved again, whatever its row went through meanwhile", async () => {
    const [address, open] = OWN_FIELDS["an activity's words"];
    const id = (p) => p.qa('.activity-desc-editable')[0].dataset.id;
    const rowOf = (p, at) => p.qa('.activity-desc-editable').find((el) => el.dataset.id === at);
    const editorOf = (p) => p.q('.activity-desc-input');
    const redraw = async (p) => {
      p.press(p.qa('#defaultActivitiesList .activity-chip').find((chip) => chip.dataset.id === 'email'));
      await settle();
      await readsOver(p);
    };
    const MEANWHILE = {
      nothing: async () => {},
      'drawn again': redraw,
      'opened again': async (p, at) => { p.press(rowOf(p, at)); assert.strictEqual(editorOf(p).value, 'my own words'); },
      'drawn again and opened': async (p, at) => { await redraw(p); assert.strictEqual(rowOf(p, at).textContent, 'my own words'); p.press(rowOf(p, at)); assert.strictEqual(editorOf(p).value, 'my own words'); },
      'opened and left as it is': async (p, at) => { p.press(rowOf(p, at)); blursAsABrowser(p, editorOf(p)); editorOf(p).focus(); editorOf(p).blur(); await waited(p); assert.strictEqual(rowOf(p, at).textContent, 'my own words'); },
      'opened and drawn again': async (p, at) => { p.press(rowOf(p, at)); await redraw(p); },
    };
    for (const [name, meanwhile] of Object.entries(MEANWHILE)) for (const away of [false, true]) for (const answer of ['refused', 'never', 'taken']) {
      const why = `${name}, ${away ? 'back' : 'on the page'}, ${answer}`;
      const p = await keptPage(address);
      const at = id(p);
      p.journal.mode = 'late';
      const field = open(p);
      blursAsABrowser(p, field);
      const had = field.value;
      typeOn(p, field, 'my own words');
      field.blur();
      await waited(p);
      p.journal.mode = null;
      if (away) { p.leave(); await p.arrive(address); await readsOver(p); await lookedAgain(p); }
      assert.strictEqual(rowOf(p, at).textContent, 'my own words', why);
      await meanwhile(p, at);
      const sent = p.journal.sent.length;
      if (answer === 'taken') p.journal.late[0]();
      else if (answer === 'refused') p.journal.sent[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
      await settle();
      await readsOver(p);
      if (answer === 'never') for (let n = 0; n < 8; n += 1) { p.clock.advance(10000); await settle(); await readsOver(p); }
      if (answer === 'taken') {
        assert.deepStrictEqual([p.kept().unfinished, editorOf(p)?.value ?? rowOf(p, at).textContent], [false, 'my own words'], why);
        p.leave();
        continue;
      }
      assert.deepStrictEqual([p.kept().state.typed.map((one) => one.now), editorOf(p)?.value, p.journal.sent.length], [['my own words'], 'my own words', sent], why);
      const again = editorOf(p);
      assert.strictEqual(again.dataset.was, had, `${why}: what the journal has`);
      blursAsABrowser(p, again);
      again.focus();
      again.blur();
      await waited(p);
      // Nobody knew about the first one until it lands after all: then nothing goes twice.
      if (answer === 'never') { p.journal.late[0](); await settle(); }
      await readsOver(p);
      assert.deepStrictEqual([p.kept().unfinished, p.journal.sent.length, rowOf(p, at).textContent], [false, sent + (answer === 'never' ? 0 : 1), 'my own words'], `${why}: saved again`);
      p.leave();
    }
  });

  await test("the words of an activity that is gone by the time they are refused are beside the list", async () => {
    const [address, open] = OWN_FIELDS["an activity's words"];
    const p = await keptPage(address);
    p.journal.mode = 'late';
    const field = open(p);
    blursAsABrowser(p, field);
    const at = field.dataset.id;
    typeOn(p, field, 'my own words');
    field.blur();
    await waited(p);
    p.journal.mode = null;
    p.journal.kept.activities = p.journal.kept.activities.filter((activity) => activity.id !== at);
    p.press(p.qa('#defaultActivitiesList .activity-chip').find((chip) => chip.dataset.id === 'email'));
    await settle();
    await readsOver(p);
    assert.strictEqual(p.qa('.activity-desc-editable').some((el) => el.dataset.id === at), false, 'gone');
    p.journal.sent[0].answer({ error: 'gone', reason_code: 'activity_not_found' }, 404);
    await settle();
    await readsOver(p);
    assert.deepStrictEqual([boxes(p).length, p.kept().unfinished], [1, true]);
    assert.ok(boxes(p)[0].textContent.includes('my own words'));
  });

  await test('a save that never ends holds nothing for longer than a minute after settings is opened again', async () => {
    for (const [name, [address, open]] of Object.entries(OWN_FIELDS)) {
      if (!IN[name]) continue;
      const p = await keptPage(address);
      const asks = asksOf(p);
      p.journal.mode = 'late';
      const field = open(p);
      blursAsABrowser(p, field);
      typeOn(p, field, 'my own words');
      field.blur();
      await waited(p);
      p.leave();
      p.journal.mode = null;
      await p.arrive(address);
      await readsOver(p);
      for (let n = 0; n < 8; n += 1) { p.clock.advance(10000); await settle(); await readsOver(p); }
      // Nobody knows whether it was saved, so leaving the page is still asked about.
      assert.deepStrictEqual([IN[name](p)?.value, Boolean(IN[name](p)?.readOnly), p.kept().unfinished || asks(), saysSo(p), p.journal.sent.length], ['my own words', false, true, true, 1], name);
      p.leave();
    }
  });

  await test('a read that has nothing to do with a field decides nothing about it after a return', async () => {
    const p = await keptPage('/app/settings/#profile');
    p.journal.mode = 'late';
    const field = p.byId('field-name');
    blursAsABrowser(p, field);
    typeOn(p, field, 'my own words');
    field.blur();
    await waited(p);
    p.leave();
    p.journal.mode = null;
    let failed = 0;
    p.holds.push((call) => {
      if (call.method !== 'GET' || !call.url.includes('/api/transcribe')) return false;
      failed += 1;
      Promise.resolve().then(() => call.answer({ error: 'no' }, 500));
      return true;
    });
    await p.arrive('/app/settings/#profile');
    await readsOver(p);
    p.journal.late[0]();
    await settle();
    await readsOver(p);
    await lookedAgain(p);
    const again = p.byId('field-name');
    assert.ok(failed > 0, 'the read was asked for and failed');
    assert.deepStrictEqual([again.value, Boolean(again.readOnly), p.kept().unfinished, p.journal.sent.length], ['my own words', false, false, 1]);
    blursAsABrowser(p, again);
    typeOn(p, again, 'other words');
    again.blur();
    await waited(p);
    await readsOver(p);
    assert.deepStrictEqual([p.journal.kept.config.identity.name, p.kept().unfinished, p.journal.sent.length], ['other words', false, 2]);
  });

  await test('words whose save is still out when settings is opened again hold the page until it has ended, and are saved or called unsaved then', async () => {
    for (const [name, [address, open, shows]] of Object.entries(OWN_FIELDS)) {
      for (const landed of [true, false]) {
        const why = `${name}, ${landed ? 'saved' : 'refused'}`;
        const p = await keptPage(address);
        const asks = asksOf(p);
        p.journal.mode = 'late';
        const field = open(p);
        blursAsABrowser(p, field);
        const had = field.value;
        typeOn(p, field, 'my own words');
        field.blur();
        await waited(p);
        p.leave();
        assert.strictEqual(asks(), true, `${why}: left`);
        p.journal.mode = null;
        await p.arrive(address);
        await readsOver(p);
        await lookedAgain(p);
        const said = () => p.qa('.status-error, .control-save-error').map((el) => el.textContent).join('');
        assert.deepStrictEqual([asks(), p.kept().unfinished, said()], [true, false, ''], `${why}: back`);
        if (landed) p.journal.late[0]();
        else p.journal.sent[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
        await settle();
        await readsOver(p);
        // The words of an activity are open to be saved again.
        if (!landed && name !== "an activity's words") assert.ok(saysSo(p), `${why}: told`);
        assert.deepStrictEqual([asks(), p.kept().unfinished, p.journal.sent.length], [false, !landed, 1], `${why}: ended`);
        if (!landed) assert.strictEqual(shows(p), 'my own words', why);
        if (landed && IN[name]) {
          // Put back as it was, it is a change like any other.
          p.journal.mode = null;
          // The kind is unfolded already.
          const again = name === 'the words for a kind of screen' ? IN[name](p) : open(p);
          blursAsABrowser(p, again);
          assert.strictEqual(again.value, 'my own words', `${why}: what the journal has`);
          typeOn(p, again, had);
          again.blur();
          await waited(p);
          assert.strictEqual(p.journal.sent.length, 2, `${why}: put back`);
          await readsOver(p);
          assert.strictEqual(p.kept().unfinished, false, `${why}: and saved`);
        }
        p.leave();
      }
    }
    // A name typed for a facet's clues goes the same way.
    const p = await keptPage(`${CHANGES['a clue moved'].at.startsWith('/') ? '' : '/app/settings/'}${CHANGES['a clue moved'].at}`);
    const asks = asksOf(p);
    p.press(p.byId('facetCluesAddBtn'));
    await settle();
    p.byId('facetCluesAddInput').value = 'Dana';
    p.doc.dispatch(p.byId('facetCluesAddInput'), { type: 'input' });
    assert.strictEqual(p.kept().unfinished, true, 'a clue, only typed');
    p.journal.mode = 'late';
    p.press(p.qa('#facetCluesAddPanel .clues-add-match .save-color-btn').at(-1));
    await settle();
    assert.deepStrictEqual([p.journal.sent.length, p.kept().unfinished], [1, false], 'a clue on its way');
    p.leave();
    assert.strictEqual(asks(), true, 'a clue, left');
    p.journal.sent[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
    await settle();
    assert.strictEqual(asks(), true, 'a clue, refused');
  });

  await test('words sent with a button of their own hold the page until their save has ended, however settings is opened again', async () => {
    const clueTyped = async (p, name) => {
      p.press(p.byId('facetCluesAddBtn'));
      await settle();
      p.byId('facetCluesAddInput').value = name;
      p.doc.dispatch(p.byId('facetCluesAddInput'), { type: 'input' });
      p.clock.advance(200);
      await settle();
    };
    const clueShown = (p) => (p.byId('facetCluesAddPanel').hidden ? '' : p.byId('facetCluesAddInput').value);
    const CLUES = `/app/settings/${CHANGES['a clue moved'].at}`;
    // How each is typed and sent, where its words show, and whether the page has them saved.
    const OWN_BUTTON = {
      'the time zone': ['/app/settings/#profile', CHANGES['the time zone'].press, (p) => p.byId('field-timezone').value, 'Europe/Paris', 'Asia/Tokyo'],
      'the daily time': ['/app/settings/#storage', CHANGES['the daily time'].press, (p) => p.byId('maintenanceTime').value, '04:35', '05:10'],
      'a clue added': [CLUES, async (p) => { await clueTyped(p, 'Dana'); p.press(p.qa('#facetCluesAddPanel .clues-add-match .save-color-btn').at(-1)); }, clueShown, 'Dana', null],
      'a clue moved here': [CLUES, async (p) => {
        p.holds.unshift((call) => call.url.startsWith('/app/entities/api/journal?q=') && (call.answer({ entities: [{ id: 'erin', name: 'Erin', type: 'Person', facets: [{ name: 'home', title: 'Home' }] }] }), true));
        await clueTyped(p, 'Erin');
        p.press(p.q('#facetCluesAddPanel .clues-add-match .save-color-btn'));
      }, clueShown, 'Erin', null],
    };
    const said = (p) => p.qa('.status-error, .control-save-error').map((el) => el.textContent).join('');
    for (const [name, [address, press, shows, words, others]] of Object.entries(OWN_BUTTON)) {
      for (const landed of [true, false]) {
        const why = `${name}, ${landed ? 'saved' : 'refused'}`;
        const p = await keptPage(address);
        const asks = asksOf(p);
        const had = shows(p);
        p.journal.mode = 'late';
        await press(p);
        await waited(p);
        assert.strictEqual(p.journal.sent.length, 1, `${why}: sent`);
        p.leave();
        assert.strictEqual(asks(), true, `${why}: left`);
        p.journal.mode = null;
        await p.arrive(address);
        await readsOver(p);
        await lookedAgain(p);
        assert.deepStrictEqual([asks(), p.kept().unfinished, shows(p), said(p)], [true, false, words, ''], `${why}: back`);
        const into = () => p.byId({ 'the time zone': 'field-timezone', 'the daily time': 'maintenanceTime' }[name] || 'facetCluesAddInput');
        if (!others) {
          // Pressed again meanwhile, it isn't added twice.
          p.press(p.qa('#facetCluesAddPanel .clues-add-match .save-color-btn').at(-1));
          await settle();
          assert.strictEqual(p.journal.sent.length, 1, `${why}: once`);
        }
        if (landed) p.journal.late[0]();
        else p.journal.sent[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
        await settle();
        await readsOver(p);
        assert.deepStrictEqual([asks(), p.kept().unfinished, p.journal.sent.length], [false, !landed, 1], `${why}: ended`);
        // A name that is a clue now is in the list, and its field is done with.
        assert.strictEqual(shows(p), landed && !others ? '' : words, why);
        if (landed && name === 'the daily time') {
          // Put back as it was, it is a change like any other.
          into().value = had;
          assert.strictEqual(p.kept().unfinished, true, `${why}: put back`);
          p.press(p.byId('applyMaintenanceTime'));
          await settle();
          await readsOver(p);
          assert.deepStrictEqual([p.journal.sent.length, shows(p), p.kept().unfinished], [2, had, false], `${why}: and saved`);
        }
        if (others) assert.strictEqual(Boolean(said(p)), !landed, `${why}: said`);
        else if (landed) assert.ok(p.byId('facetCluesListed').textContent.includes(words), `${why}: in the list`);
        // The journal has something else by now, and the same words are typed again.
        if (landed && others) {
          if (name === 'the time zone') p.journal.kept.config.identity.timezone = others;
          else p.journal.kept.storage.maintenance_time = others;
          p.leave();
          await p.arrive(address);
          await readsOver(p);
          assert.deepStrictEqual([shows(p), p.kept().unfinished], [others, false], `${why}: the journal's own`);
          p.byId(name === 'the time zone' ? 'field-timezone' : 'maintenanceTime').value = words;
          assert.strictEqual(p.kept().unfinished, true, `${why}: typed again`);
        }
        assert.ok(others || had === '', 'the panel was closed to begin with');
        p.leave();
      }
    }
  });

  await test("a clue that wasn't added is in its field again, also when settings is opened from the notice about it", async () => {
    const CLUES = `/app/settings/${CHANGES['a clue moved'].at}`;
    const p = await keptPage(CLUES);
    p.window.solPlaces = { arriving: () => null, drew() {}, ...p.window.solPlaces, holdPage: () => () => {} };
    p.press(p.byId('facetCluesAddBtn'));
    await settle();
    p.byId('facetCluesAddInput').value = 'Dana';
    p.doc.dispatch(p.byId('facetCluesAddInput'), { type: 'input' });
    p.journal.mode = 'late';
    p.press(p.qa('#facetCluesAddPanel .clues-add-match .save-color-btn').at(-1));
    await settle();
    p.leave();
    p.journal.sent[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
    await settle();
    p.journal.mode = null;
    assert.strictEqual(p.notices.length, 1);
    await p.arrive(p.notices[0].action);
    await readsOver(p);
    assert.deepStrictEqual([p.byId('facetCluesAddPanel').hidden, p.byId('facetCluesAddInput').value, p.kept().unfinished, p.journal.sent.length], [false, 'Dana', true, 1]);
  });

  await test('words that waited behind older ones as settings was left are not saved by those, and are there again', async () => {
    for (const name of ["a facet's name", "an activity's words", 'the words for a kind of screen']) {
      const [address, open, shows] = OWN_FIELDS[name];
      const p = await keptPage(address);
      const holds = new Set();
      p.window.solPlaces = { arriving: () => null, drew() {}, ...p.window.solPlaces, holdPage(fn) { holds.add(fn); return () => holds.delete(fn); } };
      p.window.solDashboardLock = { doubtful: false, proven: true };
      p.journal.mode = 'late';
      let field = null;
      for (const words of ['the first words', 'the next words']) {
        // The words for a kind stay open, and pressing its name again would fold them.
        if (!field || !name.includes('kind')) field = open(p);
        blursAsABrowser(p, field);
        p.doc.activeElement = field;
        typeOn(p, field, words);
        field.blur();
        await waited(p);
      }
      assert.strictEqual(p.journal.sent.length, 1, `${name}: the newer ones wait`);
      p.leave();
      p.journal.late[0]();
      await settle();
      assert.ok(p.journal.sent.length === 1 && [...holds].some((fn) => fn()), `${name}: nothing sends them any more`);
      p.journal.mode = null;
      await p.arrive(address);
      await readsOver(p);
      await lookedAgain(p);
      await readsOver(p);
      // The older ones are what the journal has by now, so these are beside the field.
      const there = [shows(p), ...boxes(p).map((box) => box.textContent)].filter((text) => text?.includes('the next words'));
      assert.deepStrictEqual([there.length, p.kept().unfinished, p.journal.sent.length], [1, true, 1], name);
      p.leave();
    }
  });

  await test("words that weren't saved stay the owner's in a settings that can't read what the journal has", async () => {
    for (const answer of ['none', 'an error']) {
      const p = await keptPage('/app/settings/#profile');
      p.journal.mode = 'late';
      typed(p, 'field-name', 'kept words');
      await waited(p);
      p.leave();
      p.journal.sent[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
      await settle();
      p.journal.mode = null;
      p.holds.unshift((call) => {
        if (call.method !== 'GET' || call.url !== '/app/settings/api/config') return false;
        if (answer === 'an error') Promise.resolve().then(() => call.answer({ error: 'boom' }, 500));
        return true;
      });
      await p.arrive('/app/settings/#profile');
      await settle();
      const kept = p.kept();
      assert.deepStrictEqual([kept.unfinished, kept.state.typed.map((one) => one.now)], [true, ['kept words']], answer);
      p.leave();
    }
  });

  await test('words still being typed hold back a load of the whole page, and so do ones whose save failed with the owner still in the field', async () => {
    for (const [name, [address, open]] of Object.entries(OWN_FIELDS)) {
      const p = await keptPage(address);
      typeOn(p, open(p), 'my own words');
      assert.deepStrictEqual([p.kept().unfinished, p.kept({ whole: true }).unfinished], [false, true], `${name}: leaving settings saves them, a load may not`);
      p.leave();
    }
    const p = await keptPage('/app/settings/#profile');
    const field = p.byId('field-name');
    await refuse(p, () => { typeOn(p, field, 'my own words'); p.doc.dispatch(field, { type: 'change' }); });
    assert.deepStrictEqual([p.doc.activeElement === field, field.value, p.journal.sent.length], [true, 'my own words', 1]);
    assert.deepStrictEqual([p.kept().unfinished, p.kept({ whole: true }).unfinished], [true, true], 'nothing sends them again');
    typeOn(p, field, 'my own words now');
    assert.strictEqual(p.kept().unfinished, false, 'typed in again, they go as it is left');
    p.leave();
  });

  await test('whatever has not been sent yet holds back a load of the whole page', async () => {
    const both = (p) => [p.kept().unfinished, p.kept({ whole: true }).unfinished];
    // Typed again while the save before it is out.
    for (const [name, [address, open]] of Object.entries(OWN_FIELDS).filter(([one]) => ['a name', "a facet's name", 'the words for a kind of screen'].includes(one))) {
      const p = await keptPage(address);
      p.journal.mode = 'late';
      const field = open(p);
      blursAsABrowser(p, field);
      typeOn(p, field, 'the first words');
      field.blur();
      await waited(p);
      assert.deepStrictEqual([p.journal.sent.length, ...both(p)], [1, false, false], `${name}: sent`);
      const now = name === 'a name' ? field : open(p);
      typeOn(p, now, 'and the next ones');
      assert.deepStrictEqual(both(p), [false, true], `${name}: typed again`);
      p.leave();
    }
    // Asked for, and still in its half second.
    let p = await keptPage('/app/settings/#profile');
    typed(p, 'field-name', 'my own words');
    assert.deepStrictEqual([p.journal.sent.length, ...both(p)], [0, false, true], 'before it is sent');
    p.leave();
    // Typed and taken out again.
    p = await keptPage('/app/settings/#profile');
    const had = p.byId('field-name').value;
    typeOn(p, p.byId('field-name'), 'my own words');
    typeOn(p, p.byId('field-name'), had);
    assert.deepStrictEqual(both(p), [false, false], 'as it was');
    p.leave();
    // A number that is saved as its field is left.
    p = await keptPage('/app/settings/#storage');
    typeOn(p, p.byId('retentionDaysInput'), '45');
    assert.deepStrictEqual(both(p), [false, true], 'a number');
    p.leave();
  });

  await test('a change that waits for the one before it holds the page until it is sent, also once settings has gone', async () => {
    const CASES = {
      'rules': ['#vision', (p, text) => { p.byId('redactAddInput').value = text; p.key(p.byId('redactAddInput'), 'Enter'); }, false],
      'a name': ['#profile', (p, text) => typed(p, 'field-name', text), true],
    };
    for (const [what, [at, ask, goesWithPage]] of Object.entries(CASES)) for (const leaves of [false, true]) {
      const why = `${what}, ${leaves ? 'settings left' : 'settings there'}`;
      const p = await keptPage(`/app/settings/${at}`);
      const holds = new Set();
      p.window.solPlaces = { ...p.window.solPlaces, holdPage(fn) { holds.add(fn); return () => holds.delete(fn); } };
      p.window.solDashboardLock = { doubtful: false, proven: true };
      const asks = () => [...holds].some((fn) => fn());
      p.journal.mode = 'late';
      ask(p, 'the first one');
      await waited(p);
      assert.deepStrictEqual([p.journal.sent.length, asks()], [1, false], `${why}: one that is sent holds nothing`);
      ask(p, 'the second one');
      await waited(p);
      assert.deepStrictEqual([p.journal.sent.length, asks()], [1, !goesWithPage], `${why}: the second waits`);
      if (leaves) p.leave();
      assert.strictEqual(asks(), leaves || !goesWithPage, why);
      p.journal.late[0]();
      await waited(p);
      // Once settings has gone, a rule whose turn has come isn't sent: it's the owner's to save again.
      // A name is, and can still be refused.
      assert.strictEqual(asks(), leaves, `${why}: its turn has come`);
      if (goesWithPage) {
        p.journal.late[1]();
        await waited(p);
        assert.strictEqual(asks(), false, `${why}: the journal has it`);
      }
      if (!leaves) p.leave();
    }
  });

  await test('one asked for again after it may have been made holds the page until it is sent', async () => {
    const p = await keptPage('/app/settings/#vision', (kept) => { kept.config.faces = { enabled: false }; });
    await readsOver(p);
    const holds = new Set();
    p.window.solPlaces = { ...p.window.solPlaces, holdPage(fn) { holds.add(fn); return () => holds.delete(fn); } };
    p.window.solDashboardLock = { doubtful: false, proven: true };
    const asks = () => [...holds].some((fn) => fn());
    const press = async () => { p.press(p.byId('facesClearBtn')); await settle(); p.press(p.byId('facesClearConfirm')); await settle(); };
    let unread = true;
    let held = null;
    p.holds.unshift((call) => {
      if (call.method !== 'GET' || !call.url.includes('/storage/removals') || p.journal.sent.length !== 1) return false;
      if (unread) Promise.resolve().then(() => call.answer({ error: 'boom' }, 500));
      else if (!held) held = call;
      return unread || held === call;
    });
    p.journal.mode = 'commit-cut';
    await press();
    p.clock.advance(130000);
    await settle();
    unread = false;
    p.journal.mode = null;
    await press();
    assert.deepStrictEqual([p.journal.sent.length, Boolean(held), asks()], [1, true, true], 'it looks first whether the one before was made');
    held.answer(p.journal.kept.removals);
    await waited(p);
    assert.strictEqual(asks(), false, `sent ${p.journal.sent.length}: ${p.byId('facesClearResult').textContent}`);
    p.leave();
  });

  await test("words that were on their way as settings was left don't hold back a load once they are back", async () => {
    const p = await keptPage('/app/settings/#profile');
    typeOn(p, p.byId('field-name'), 'my own words');
    const { state } = p.kept({ whole: true });
    assert.deepStrictEqual(state, p.kept().state, 'what is kept is the same');
    p.leave();
    const back = await keptPage('/app/settings/#profile', (kept) => { kept.config.identity.name = 'my own words'; }, state, (page) => { unanswered(page, '/app/settings/api/config'); });
    await readsOver(back);
    assert.deepStrictEqual([back.kept().state.typed.length, back.kept({ whole: true }).unfinished], [1, false]);
    back.leave();
  });

  await test("a newer draft of a new facet or activity is in its dialog, and an older place's is shown beside the list", async () => {
    for (const [what, id] of [['a facet added', 'facetCreateName'], ['an activity of their own', 'customActivityName']]) {
      const address = `/app/settings/${CHANGES[what].at}`;
      const p = await keptPage(address);
      p.byId(id).value = 'an older draft';
      const { state } = p.kept();
      p.leave();
      await p.arrive(address);
      await readsOver(p);
      p.journal.mode = 'late';
      await CHANGES[what].press(p);
      await waited(p);
      const { value } = p.byId(id);
      p.leave();
      p.journal.sent[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
      await settle();
      p.journal.mode = null;
      const { solPlaces } = p.window;
      p.window.solPlaces = { ...solPlaces, arriving: () => { p.window.solPlaces = solPlaces; return state; } };
      await p.arrive(address);
      await readsOver(p);
      assert.deepStrictEqual([p.byId(id).value, boxes(p).map((box) => box.textContent.includes('an older draft')), p.kept().unfinished], [value, [true], true], what);
      p.leave();
    }
  });

  await test('a new facet or activity that takes long to be added is on its way when asked for again, and over once it is made', async () => {
    for (const [what, id] of [['a facet added', 'facetCreateName'], ['an activity of their own', 'customActivityName']]) {
      for (const [long, again] of [[false, true], [true, true], [true, false]]) {
        const why = `${what}, ${long ? 'back for a while' : 'just back'}, ${again ? 'asked for again' : 'left alone'}`;
        const at = `/app/settings/${CHANGES[what].at}`;
        const p = await keptPage(at);
        p.journal.mode = 'late';
        await CHANGES[what].press(p);
        await readsOver(p);
        p.leave();
        await p.arrive(at);
        await settle();
        if (long) await readsOver(p);
        assert.strictEqual(p.kept().unfinished, false, why);
        if (again) await CHANGES[what].press(p);
        await settle();
        assert.deepStrictEqual([p.journal.sent.length, p.kept().unfinished], [1, false], why);
        p.leave();
        p.journal.late[0]();
        p.journal.mode = null;
        await p.arrive(at);
        await readsOver(p);
        await lookedAgain(p);
        await readsOver(p);
        assert.deepStrictEqual([p.byId(id).value, p.kept().unfinished, p.journal.sent.length], ['', false, 1], why);
        p.leave();
      }
    }
  });

  await test('a new facet and a new activity that were being added are over once they are made, and are there to add again when they are not', async () => {
    for (const [what, id, words] of [['a facet added', 'facetCreateName', 'lab new'], ['an activity of their own', 'customActivityName', 'gardening']]) {
      for (const made of [true, false]) {
        const p = await keptPage(`/app/settings/${CHANGES[what].at}`);
        p.journal.mode = 'late';
        await CHANGES[what].press(p);
        await readsOver(p);
        assert.deepStrictEqual([p.journal.sent.length, p.kept().unfinished], [1, false], `${what}: on its way`);
        p.leave();
        if (made) p.journal.late[0]();
        else p.journal.sent[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
        p.journal.mode = null;
        if (made) {
          // Opened and left again before anything is known, it's still on its way.
          await p.arrive('/app/settings/#profile');
          p.leave();
        }
        await p.arrive(`/app/settings/${CHANGES[what].at}`);
        await readsOver(p);
        await lookedAgain(p);
        await readsOver(p);
        assert.deepStrictEqual([p.byId(id).value, p.kept().unfinished, p.journal.sent.length], made ? ['', false, 1] : [words, true, 1], `${what}: ${made}`);
        p.leave();
      }
    }
  });

  await test("words the owner has replaced don't come back, and the newer ones are shown before an older place's", async () => {
    let p = await keptPage('/app/settings/#profile');
    p.journal.mode = 'late';
    typed(p, 'field-name', 'first words');
    await waited(p);
    p.leave();
    await p.arrive('/app/settings/#profile');
    await readsOver(p);
    typed(p, 'field-name', 'the right words');
    await waited(p);
    p.journal.mode = null;
    p.journal.sent[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
    await settle();
    await waited(p);
    p.journal.late.slice(1).forEach((go) => go());
    await settle();
    assert.strictEqual(p.journal.kept.config.identity.name, 'the right words');
    p.leave();
    await p.arrive('/app/settings/#profile');
    await readsOver(p);
    assert.deepStrictEqual([p.byId('field-name').value, boxes(p).length, p.kept().unfinished], ['the right words', 0, false]);
    p.leave();

    p = await keptPage('/app/settings/#profile');
    await refuse(p, () => typed(p, 'field-name', 'older words'));
    p.byId('tab-profile').focus();
    const { state } = p.kept();
    p.leave();
    await p.arrive('/app/settings/#profile');
    await readsOver(p);
    p.journal.mode = 'late';
    typed(p, 'field-name', 'newer words');
    await waited(p);
    p.leave();
    p.journal.sent.at(-1).answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
    await settle();
    p.journal.mode = null;
    const { solPlaces } = p.window;
    p.window.solPlaces = { ...solPlaces, arriving: () => { p.window.solPlaces = solPlaces; return state; } };
    await p.arrive('/app/settings/#profile');
    await readsOver(p);
    assert.strictEqual(p.byId('field-name').value, 'newer words');
    assert.deepStrictEqual(boxes(p).map((box) => box.textContent.includes('older words')), [true]);
    p.leave();
  });

  await test("a trash time that wasn't saved after the owner had left is told, and leaves nothing unfinished", async () => {
    const p = await keptPage('/app/settings/#trash');
    const had = p.byId('trashEraseAfterDays').value;
    p.journal.mode = 'late';
    typed(p, 'trashEraseAfterDays', '9');
    await waited(p);
    p.leave();
    p.journal.sent[0].answer({ error: 'no', reason_code: 'invalid_config_value' }, 400);
    await settle();
    p.journal.mode = null;
    assert.strictEqual(p.notices.length, 1);
    await p.arrive(p.notices[0].action);
    await readsOver(p);
    assert.deepStrictEqual([activeSection(p), p.byId('trashEraseAfterDays').value, p.kept().unfinished], ['section-trash', had, false]);
    p.leave();
  });

  await test("words typed where the journal's own couldn't be read come back beside them", async () => {
    const p = await keptPage('/app/settings/#profile', () => {}, null, (page) => { unanswered(page, '/app/settings/api/config'); });
    await readsOver(p);
    await refuse(p, () => typed(p, 'field-name', 'kept words'));
    p.byId('tab-profile').focus();
    assert.strictEqual(p.kept().unfinished, true);
    const back = await cameBack(p);
    await readsOver(back);
    assert.strictEqual(back.byId('field-name').value, back.journal.kept.config.identity.name);
    assert.deepStrictEqual([boxes(back).map((box) => box.textContent.includes('kept words')), back.kept().unfinished], [[true], true]);
    back.leave();
  });

  await test("a journal that never answers isn't asked again without end", async () => {
    // Settings asks again by itself for what it couldn't read. Words on their way add a few looks to that, and no more.
    const asked = [];
    for (const words of [false, true]) {
      const p = await keptPage('/app/settings/#profile');
      p.journal.mode = 'late';
      if (words) { typed(p, 'field-name', 'on its way'); await waited(p); }
      const back = await cameBack(p);
      unanswered(back, '/app/settings/api/config');
      const reads = () => back.calls.filter((call) => call.method === 'GET' && call.url === '/app/settings/api/config').length;
      for (let i = 0; i < 30; i += 1) await lookedAgain(back);
      const before = reads();
      for (let i = 0; i < 30; i += 1) await lookedAgain(back);
      asked.push(reads() - before);
      if (words) assert.deepStrictEqual([back.byId('field-name').value, errorBy(back, back.byId('field-name'))], ['on its way', '']);
      back.leave();
    }
    assert.strictEqual(asked[1], asked[0]);
  });

  // The shell's own hold: one listener, there only while something is held.
  const closes = (p) => {
    const holds = new Set();
    let armed = false;
    const onUnload = (event) => { if ([...holds].some((fn) => fn())) event.preventDefault(); };
    const arm = () => {
      if (armed === holds.size > 0) return;
      armed = !armed;
      p.window[armed ? 'addEventListener' : 'removeEventListener']('beforeunload', onUnload);
    };
    p.window.solPlaces = { ...p.window.solPlaces, holdPage(fn) { holds.add(fn); arm(); return () => { holds.delete(fn); arm(); }; } };
    return () => {
      let asked = false;
      p.window.fire({ type: 'beforeunload', preventDefault() { asked = true; } });
      return asked;
    };
  };

  await test("a close is asked about, every time, while words can't go with the page, and not when they can", async () => {
    for (const [name, [address, open]] of Object.entries(OWN_FIELDS)) {
      const p = await keptPage(address);
      const close = closes(p);
      let answer;
      const asked = new Promise((resolve) => { answer = resolve; });
      const lock = Object.assign(p.window.solDashboardLock, { doubtful: false, proven: false, sameForChange: () => asked });
      assert.strictEqual(close(), false, `${name}: nothing is typed`);
      const field = open(p);
      blursAsABrowser(p, field);
      typeOn(p, field, 'my own words');
      for (const time of ['the first', 'the next']) {
        assert.strictEqual(close(), true, `${name}: ${time} time`);
        await settle();
        assert.strictEqual(p.journal.sent.length, 0, name);
      }
      lock.proven = true;
      answer('same');
      await waited(p);
      assert.deepStrictEqual([p.journal.sent.length, close()], [1, false], `${name}: sent once the page is sure`);
      p.leave();

      const sure = await keptPage(address);
      const closeSure = closes(sure);
      const own = open(sure);
      blursAsABrowser(sure, own);
      typeOn(sure, own, 'my own words');
      assert.strictEqual(closeSure(), false, `${name}: it goes with the page`);
      assert.deepStrictEqual(sure.journal.sent.map((call) => call.keepalive), [true], name);
      sure.leave();
    }
  });

  await test("a journal that can't be asked again says nothing about words that were on their way", async () => {
    const p = await keptPage('/app/settings/#profile');
    p.journal.mode = 'late';
    typed(p, 'field-name', 'on its way');
    await waited(p);
    assert.strictEqual(p.kept().unfinished, false);
    const back = await cameBack(p);
    const answers = unanswered(back, '/app/settings/api/config');
    await lookedAgain(back);
    await readsOver(back);
    assert.strictEqual(errorBy(back, back.byId('field-name')), '');
    answers();
    await readsOver(back);
    assert.ok(errorBy(back, back.byId('field-name')));
    back.leave();
  });

  await test('the words for a kind of screen come back in its open row, or beside the list when the journal has newer ones or ignores it', async () => {
    const left = async () => {
      const p = await keptPage('/app/settings/#vision');
      const row = kindRow(p, 'social');
      p.press(row.querySelector('.vision-kind-name'));
      const text = row.querySelector('.vision-kind-text');
      await refuse(p, async () => {
        text.value = 'my own words';
        p.doc.dispatch(text, { type: 'blur', bubbles: false });
        await settle();
      });
      return p;
    };
    let back = await cameBack(await left());
    const row = kindRow(back, 'social');
    assert.deepStrictEqual([row.querySelector('.vision-kind-text').value, row.querySelector('.vision-kind-panel').hidden], ['my own words', false]);
    assert.ok(kindRow(back, 'calendar').querySelector('.vision-kind-panel').hidden);
    assert.ok(errorBy(back, row));
    assert.deepStrictEqual([back.journal.sent.length, boxes(back).length], [0, 0]);
    back.leave();
    for (const [importance, extraction] of [['normal', 'words from the phone'], ['ignore', 'read each new thread']]) {
      back = await cameBack(await left(), (kept) => { kept.vision.categories.social = { importance, extraction }; });
      assert.strictEqual(kindRow(back, 'social').querySelector('.vision-kind-text').value, extraction);
      assert.deepStrictEqual(boxes(back).map((box) => box.textContent.includes('my own words')), [true], importance);
      back.leave();
    }
  });

  await test("a rule that wasn't saved, one being changed and one not added yet come back, and only a press sends them", async () => {
    const p = await keptPage('/app/settings/#vision');
    await refuse(p, () => CHANGES['a rule added'].press(p));
    assert.strictEqual(unsavedRules(p).length, 1);
    p.byId('redactAddInput').value = 'half a ru';
    const back = await cameBack(p);
    assert.deepStrictEqual([unsavedRules(back).map(([rule]) => rule), rulesKept(back).length, back.byId('redactAddInput').value], [['third rule'], 2, 'half a ru']);
    assert.strictEqual(back.journal.sent.length, 0);
    back.press(back.q('#redactUnsavedList .redact-add-btn'));
    await settle();
    assert.deepStrictEqual([unsavedRules(back).length, rulesKept(back)], [0, ['first rule', 'second rule', 'third rule']]);
    const last = await cameBack(back);
    assert.strictEqual(unsavedRules(last).length, 0);
    last.leave();
  });

  await test("a facet's page comes back on its tab with an activity's words still being edited, and says so when the activity is gone", async () => {
    const left = async () => {
      const p = await keptPage(`/app/settings/facets/${SLUG}`);
      p.press(p.byId('facetDetailTabActivities'));
      await settle();
      p.press(p.qa('.activity-desc-editable')[0]);
      p.q('.activity-desc-input').value = 'being typed';
      p.byId('facetDetailTabActivities').focus();
      assert.deepStrictEqual([p.kept().href, p.kept().unfinished], [`/app/settings/facets/${SLUG}#activities`, true]);
      return p;
    };
    let back = await cameBack(await left());
    assert.deepStrictEqual([back.q('.activity-desc-input').value, back.journal.sent.length], ['being typed', 0]);
    assert.strictEqual(back.byId('facetDetailTabActivities').getAttribute('aria-selected'), 'true');
    back.leave();
    back = await cameBack(await left(), (kept) => { kept.activities.shift(); });
    assert.ok(!back.q('.activity-desc-input'));
    assert.ok(boxes(back)[0].textContent.includes('being typed'));
    back.press(back.q('.typed-over button'));
    assert.deepStrictEqual([boxes(back).length, back.kept().unfinished], [0, false]);
    back.leave();
  });

  await test("a facet's description comes back open for editing, and is still there to copy when the facet is gone", async () => {
    const left = async () => {
      const p = await keptPage(`/app/settings/facets/${SLUG}`);
      const field = p.byId('facetDescInput');
      p.press(p.byId('facetDescDisplay'));
      field.value = 'what it is for';
      p.byId('facetDetailTabAppearance').focus();
      return p;
    };
    let back = await cameBack(await left());
    assert.deepStrictEqual([back.byId('facetDescInput').style.display, back.byId('facetDescInput').value, back.journal.sent.length], ['block', 'what it is for', 0]);
    back.leave();
    back = await cameBack(await left(), (kept) => { kept.facets = kept.facets.filter(({ name }) => name !== SLUG); });
    assert.deepStrictEqual([back.ready, boxes(back).length], [['content'], 1]);
    assert.ok(boxes(back)[0].textContent.includes('what it is for'));
    back.press(back.q('.typed-over button'));
    assert.strictEqual(back.kept().unfinished, false);
    back.leave();
  });

  await test("words for a facet that's gone, a new activity's as well, are there to read on every return and after every try, until they're discarded", async () => {
    const without = (kept) => { kept.facets = kept.facets.filter(({ name }) => name !== SLUG); };
    const p = await keptPage(`/app/settings/facets/${SLUG}#activities`);
    p.press(p.byId('addCustomActivityBtn'));
    p.byId('customActivityName').value = 'gard';
    p.byId('customActivityInstructions').value = 'look for beds';
    p.press(p.byId('customActivityClose'));
    p.press(p.byId('facetDescDisplay'));
    p.byId('facetDescInput').value = 'what it is for';
    p.byId('facetDetailTabAppearance').focus();
    let back = await cameBack(p, without);
    const words = ['what it is for', 'gard', 'look for beds'];
    const allThere = (page, when) => {
      const gate = boxes(page).filter((box) => page.byId('settings-state-gate').contains(box)).map((box) => box.textContent);
      assert.strictEqual(gate.length, words.length, when);
      words.forEach((text) => assert.ok(gate.some((said) => said.includes(text)), `${when}: ${text}`));
      assert.ok(page.kept().unfinished);
    };
    for (let trip = 1; trip <= 3; trip += 1) {
      allThere(back, `trip ${trip}`);
      back.press(back.q('.surface-state-retry'));
      await settle();
      allThere(back, `trip ${trip}, tried again`);
      back = await cameBack(back);
    }
    for (let left = words.length; left > 0; left -= 1) back.press(back.q('.typed-over button'));
    assert.deepStrictEqual([boxes(back).length, back.kept().unfinished], [0, false]);
    back.leave();
  });

  await test('nothing is kept but what is named here', async () => {
    for (const at of [`/app/settings/facets/${SLUG}`, '/app/settings/#lock']) {
      const p = await keptPage(at);
      const secrets = p.qa('input[type="password"]');
      assert.ok(secrets.length > 0);
      secrets.forEach((field, i) => { field.focus(); field.value = `secret-${i}`; p.doc.dispatch(field, { type: 'input' }); });
      const kept = p.kept();
      assert.deepStrictEqual(Object.keys(kept.state).sort(), ['clues', 'facetsTab', 'folds', 'kinds', 'logDays', 'newActivity', 'newFacet', 'over', 'removals', 'rules', 'trash', 'typed']);
      assert.ok(!JSON.stringify(kept).includes('secret-'), at);
      p.leave();
    }
  });

  await test("a facet's clues come back with the filter, the ticks and a name not added yet; a tick on one that has left the facet doesn't", async () => {
    const p = await keptPage(`/app/settings/facets/${SLUG}#clues`);
    p.press(p.byId('facetCluesAddBtn'));
    await settle();
    p.byId('facetCluesAddInput').value = 'Dana';
    p.doc.dispatch(p.byId('facetCluesAddInput'), { type: 'input' });
    p.press(p.byId('facetCluesSelectBtn'));
    for (const at of [0, 1]) tick(p, p.qa('#facetCluesListed .clues-row-tick')[at]);
    await settle();
    const back = await cameBack(p, (kept) => { kept.facets[0].clues = ['Alice', 'Cleo']; });
    assert.deepStrictEqual(back.qa('#facetCluesListed .clues-row-tick').map((box) => box.checked), [true, false]);
    assert.strictEqual(back.byId('facetCluesAddInput').value, 'Dana');
    assert.strictEqual(back.journal.sent.length, 0);
    const filter = back.byId('facetCluesFilterInput');
    filter.value = 'ali';
    back.doc.dispatch(filter, { type: 'input' });
    back.clock.advance(1000);
    await settle();
    const last = await cameBack(back);
    assert.deepStrictEqual([last.byId('facetCluesFilterInput').value, last.qa('#facetCluesListed .clues-row-name').map((el) => el.textContent)], ['ali', ['Alice']]);
    last.leave();
  });

  await test("a clue's name that comes back is in its field, also when its panel wasn't open, and stays through a redraw", async () => {
    const p = await keptPage(`/app/settings/facets/${SLUG}#clues`);
    p.press(p.byId('facetCluesAddBtn'));
    await settle();
    p.byId('facetCluesAddInput').value = 'Dana';
    p.doc.dispatch(p.byId('facetCluesAddInput'), { type: 'input' });
    const { state } = p.kept();
    p.leave();
    state.clues.adding = false;
    const back = await keptPage(`/app/settings/facets/${SLUG}#clues`, () => {}, state);
    await settle();
    const shown = () => [back.byId('facetCluesAddPanel').hidden, back.byId('facetCluesAddInput').value, boxes(back).length, back.kept().unfinished];
    assert.deepStrictEqual(shown(), [false, 'Dana', 0, true]);
    await CHANGES['a clue kept out'].press(back);
    await settle();
    assert.ok(CHANGES['a clue kept out'].shows(back));
    assert.deepStrictEqual(shown(), [false, 'Dana', 0, true], 'after a redraw');
    back.byId('facetCluesAddInput').value = '';
    back.doc.dispatch(back.byId('facetCluesAddInput'), { type: 'input' });
    assert.strictEqual(back.kept().unfinished, false);
    back.leave();
  });

  await test("what was ticked in the trash is still ticked, also when its list can't be read at first, and what has left it isn't", async () => {
    const ticks = (p) => p.qa('#trashList input[type="checkbox"]').filter((box) => box.checked).map((box) => box.dataset.trashId);
    const p = await keptPage('/app/settings/#trash');
    for (const at of [0, 2]) tick(p, p.qa('#trashList input[type="checkbox"]')[at]);
    let back = await cameBack(p);
    assert.deepStrictEqual(ticks(back), ['t1', 't3']);
    assert.strictEqual(back.byId('trashBarSome').hidden, false);
    const { state } = back.kept();
    back.leave();
    back = makePage(env, '/app/settings/#trash', { answers: journal({ '/app/settings/api/trash': { erase_after_days: 7, items: [trashItem('t1'), trashItem('t2')] } }), place: state });
    const answers = unanswered(back, '/app/settings/api/trash');
    back.loadScripts();
    back.place();
    await back.mount();
    await readsOver(back);
    assert.deepStrictEqual([ticks(back), back.byId('trashBar').hidden, back.kept().state.trash], [[], true, ['t1', 't3']]);
    answers();
    await returned(back);
    await readsOver(back);
    assert.deepStrictEqual(ticks(back), ['t1']);
    back.leave();
  });

  await test("a new facet's words outlive its dialog: a back, a close and leaving keep them, and cancel and the facet itself end them", async () => {
    const open = async (p) => { p.press(p.qa('.facets-list-action')[0]); await settle(); };
    const words = (p) => ['Name', 'Desc'].map((field) => p.byId(`facetCreate${field}`).value);
    let p = await keptPage('/app/settings/#facets');
    await open(p);
    p.byId('facetCreateName').value = 'the lab';
    p.byId('facetCreateDesc').value = 'what we try out';
    const at = p.window.location.href;
    p.window.history.back();
    await settle();
    assert.deepStrictEqual([p.shownModals(), p.window.location.href, activeSection(p)], [[], at, 'section-facets']);
    await open(p);
    assert.deepStrictEqual(words(p), ['the lab', 'what we try out']);
    p.press(p.byId('facetCreateClose'));
    p.clock.advance(20);
    await settle();
    assert.strictEqual(p.kept().unfinished, true);
    p = await cameBack(p);
    assert.deepStrictEqual(p.shownModals(), [], 'no dialog opens by itself');
    await open(p);
    assert.deepStrictEqual(words(p), ['the lab', 'what we try out']);
    p.press(p.byId('facetCreateCancel'));
    await open(p);
    assert.deepStrictEqual([words(p), p.kept().unfinished], [['', ''], false]);
    p.press(p.byId('facetCreateClose'));
    await CHANGES['a facet added'].press(p);
    await settle();
    assert.ok(CHANGES['a facet added'].shows(p));
    assert.strictEqual(p.kept().state.newFacet, null);
    p.leave();
  });

  await test('a dialog closed by its button or Escape has the page back under it before its opener takes the focus', async () => {
    const p = await keptPage('/app/settings/#facets');
    const modal = p.byId('facetCreateModal');
    const layer = p.window.ConveyModalLayer;
    p.window.ConveyModalLayer = { reconcile() { p.doc.inertDialog = modal.style.display === 'block' ? modal : null; } };
    for (const close of [() => p.press(p.byId('facetCreateClose')), () => p.key(modal, 'Escape')]) {
      const opener = p.qa('.facets-list-action')[0];
      p.press(opener);
      await settle();
      p.window.ConveyModalLayer.reconcile();
      p.byId('facetCreateName').focus();
      close();
      assert.deepStrictEqual([p.shownModals(), p.doc.inertDialog], [[], null]);
      assert.ok(p.doc.activeElement === opener, focusOn(p));
    }
    p.window.ConveyModalLayer = layer;
    p.leave();
  });

  await test("a new activity's words outlive its dialog, until it's added", async () => {
    const p = await keptPage(`/app/settings/facets/${SLUG}#activities`);
    p.press(p.byId('addCustomActivityBtn'));
    p.byId('customActivityName').value = 'gard';
    p.byId('customActivityInstructions').value = 'look for beds';
    p.press(p.byId('customActivityClose'));
    const back = await cameBack(p);
    assert.deepStrictEqual(back.shownModals(), []);
    back.press(back.byId('addCustomActivityBtn'));
    assert.deepStrictEqual(['Name', 'Instructions'].map((field) => back.byId(`customActivity${field}`).value), ['gard', 'look for beds']);
    await CHANGES['an activity of their own'].press(back);
    await settle();
    assert.strictEqual(back.kept().state.newActivity, null);
    back.leave();
  });

  await test("a new activity's words go when the owner cancels it", async () => {
    const p = await keptPage(`/app/settings/facets/${SLUG}#activities`);
    p.press(p.byId('addCustomActivityBtn'));
    p.byId('customActivityName').value = 'gard';
    p.press(p.byId('customActivityCancel'));
    assert.deepStrictEqual([p.shownModals(), p.kept().state.newActivity, p.kept().unfinished], [[], null, false]);
    p.leave();
  });

  await test('a section pressed beside a facet opens in the page, and the way up is a link to the list', async () => {
    const p = await keptPage(`/app/settings/facets/${SLUG}`);
    const up = p.qa('#settings-facet-detail-view a.sol-parent, #settings-index-view a.sol-parent').map((link) => link.getAttribute('href'));
    assert.ok(up.includes('/app/settings/#facets'), String(up));
    p.press(p.byId('tab-trash'));
    await settle();
    assert.deepStrictEqual([p.window.location.pathname + p.window.location.hash, activeSection(p), p.loads], ['/app/settings/#trash', 'section-trash', []]);
    p.leave();
  });

  await test("an address of a section this journal doesn't have opens the first one", async () => {
    const p = await boot(env, '/app/settings/#localaccess');
    assert.deepStrictEqual([activeSection(p), p.window.location.hash], ['section-guide', '#guide']);
    p.leave();
  });

  await test('nothing typed for the PIN is in what settings keeps', async () => {
    const p = await keptPage('/app/settings/#lock');
    p.press(p.byId('pinChange'));
    ['pinCurrent', 'pinNew', 'pinConfirm'].forEach((id, at) => { p.byId(id).value = `9081${at}`; });
    const { state, unfinished } = p.kept();
    assert.ok(!JSON.stringify(state).includes('9081'));
    assert.strictEqual(unfinished, false);
    assert.strictEqual(p.qa('#pinEdit [data-place-part]').length, 0, 'its form is closed on a return, so nothing in it is a place to come back to');
    const back = await cameBack(p);
    assert.deepStrictEqual([activeSection(back), back.byId('pinCurrent').value, back.byId('pinEdit').hidden], ['section-lock', '', true]);
    back.leave();
  });

  return cases;
};
