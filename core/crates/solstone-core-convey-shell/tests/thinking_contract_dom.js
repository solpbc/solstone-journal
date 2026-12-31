// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Thinking on the view contract, under plain Node: the real fragment and
// script, mounted through the real view contract, read store, router and
// focus helpers, in a stand-in page with events, focus, a history and a
// clock the cases move by hand. The journal's answers are the recorded ones
// in the thinking corpus. thinking_runs_dom.js runs these after its own
// cases. Every compare is of plain values, ids or tag names: never an
// element.

const assert = require('assert');
const { webcrypto } = require('crypto');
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

const SIMPLE_RE = /:nth-child\((\d+)\)|([a-zA-Z][a-zA-Z0-9-]*)|#([\w-]+)|\.([\w-]+)|\[([\w-]+)(?:=["']?([^\]"']*)["']?)?\]/g;
const SELECTOR_CACHE = new Map();

function parseSimple(part) {
  if (!part) return null;
  SIMPLE_RE.lastIndex = 0;
  let m;
  let any = false;
  let tag = null;
  let id = null;
  let classes = null;
  let attrs = null;
  let nthChild = null;
  while ((m = SIMPLE_RE.exec(part))) {
    any = true;
    if (m[1]) {
      const n = Number(m[1]);
      if (nthChild !== null && nthChild !== n) return null;
      nthChild = n;
      continue;
    }
    if (m[2]) {
      const upper = m[2].toUpperCase();
      if (tag !== null && tag !== upper) return null;
      tag = upper;
    } else if (m[3]) {
      if (id !== null && id !== m[3]) return null;
      id = m[3];
    } else if (m[4]) {
      if (!classes) classes = [];
      classes.push(m[4]);
    } else if (m[5]) {
      if (!attrs) attrs = [];
      attrs.push([m[5], m[6]]);
    }
  }
  return any ? { tag, id, classes, attrs, nthChild } : null;
}

function matchSimple(el, spec) {
  if (!spec) return false;
  if (spec.tag !== null && el.tagName !== spec.tag) return false;
  if (spec.id !== null && el.getAttribute('id') !== spec.id) return false;
  if (spec.classes !== null) {
    const cl = el.classList;
    for (let i = 0; i < spec.classes.length; i += 1) {
      if (!cl.contains(spec.classes[i])) return false;
    }
  }
  if (spec.attrs !== null) {
    for (let i = 0; i < spec.attrs.length; i += 1) {
      const pair = spec.attrs[i];
      if (!el.hasAttribute(pair[0])) return false;
      if (pair[1] !== undefined && el.getAttribute(pair[0]) !== pair[1]) return false;
    }
  }
  if (spec.nthChild !== null) {
    const parent = el.parentNode;
    if (!parent) return false;
    let index = 0;
    const nodes = parent.childNodes;
    for (let i = 0; i < nodes.length; i += 1) {
      const node = nodes[i];
      if (node.nodeType === 1) {
        index += 1;
        if (node === el) return index === spec.nthChild;
      }
    }
    return false;
  }
  return true;
}

function parseSelector(selector) {
  let parsed = SELECTOR_CACHE.get(selector);
  if (parsed !== undefined) return parsed;
  parsed = [];
  const branches = selector.split(',');
  for (let b = 0; b < branches.length; b += 1) {
    const trimmed = branches[b].trim();
    if (!trimmed) continue;
    const parts = trimmed.replace(/\s*>\s*/g, ' > ').split(/\s+/);
    const self = parseSimple(parts[parts.length - 1]);
    if (!self) continue;
    const steps = [];
    let valid = true;
    for (let i = parts.length - 2; i >= 0; i -= 1) {
      let direct = false;
      if (parts[i] === '>') {
        direct = true;
        i -= 1;
        if (i < 0) { valid = false; break; }
      }
      const spec = parseSimple(parts[i]);
      if (!spec) { valid = false; break; }
      steps.push({ direct, spec });
    }
    if (valid) parsed.push({ self, steps });
  }
  SELECTOR_CACHE.set(selector, parsed);
  return parsed;
}

function matchesParsed(el, chains) {
  for (let c = 0; c < chains.length; c += 1) {
    const chain = chains[c];
    if (!matchSimple(el, chain.self)) continue;
    let at = el.parentNode;
    let ok = true;
    const steps = chain.steps;
    for (let s = 0; s < steps.length; s += 1) {
      const step = steps[s];
      if (step.direct) {
        if (!(at && at.nodeType === 1 && matchSimple(at, step.spec))) { ok = false; break; }
        at = at.parentNode;
      } else {
        while (at && !(at.nodeType === 1 && matchSimple(at, step.spec))) at = at.parentNode;
        if (!at) { ok = false; break; }
        at = at.parentNode;
      }
    }
    if (ok) return true;
  }
  return false;
}

function matches(el, selector) {
  return matchesParsed(el, parseSelector(selector));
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
      // As in a browser: a toggle that changes nothing writes nothing.
      toggle(c, on) { const want = on === undefined ? !this.contains(c) : !!on; if (want === this.contains(c)) return want; if (want) this.add(c); else this.remove(c); return want; },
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
  // `disabled` reflects its attribute, as in a browser, so writing it is a change.
  get disabled() { return this.hasAttribute('disabled'); }
  set disabled(v) { if (v) this.setAttribute('disabled', ''); else this.removeAttribute('disabled'); }
  get hidden() { return this.hasAttribute('hidden'); }
  set hidden(v) { if (v) this.setAttribute('hidden', ''); else this.removeAttribute('hidden'); }
  setAttribute(k, v) { this.attrs.set(k, String(v)); if (k === 'style') this._style = null; }
  getAttribute(k) { return this.attrs.has(k) ? this.attrs.get(k) : null; }
  hasAttribute(k) { return this.attrs.has(k); }
  // Removing an attribute that isn't there changes nothing, in a browser too.
  removeAttribute(k) { if (!this.attrs.has(k)) return; this.attrs.delete(k); }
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
    const chains = parseSelector(selector);
    const out = [];
    if (!chains.length) return out;
    const pending = [this];
    while (pending.length) {
      const el = pending.pop();
      if (el !== this && matchesParsed(el, chains)) out.push(el);
      const kids = el.childNodes;
      for (let i = kids.length - 1; i >= 0; i -= 1) {
        if (kids[i].nodeType === 1) pending.push(kids[i]);
      }
    }
    return out;
  }
  // `:last-of-type` is modelled as the last match, which is how the view uses it.
  querySelector(selector) {
    if (selector.includes(':last-of-type')) {
      const all = this.querySelectorAll(selector.replace(/:last-of-type/g, ''));
      return all[all.length - 1] || null;
    }
    const chains = parseSelector(selector);
    if (!chains.length) return null;
    const pending = [this];
    while (pending.length) {
      const el = pending.pop();
      if (el !== this && matchesParsed(el, chains)) return el;
      const kids = el.childNodes;
      for (let i = kids.length - 1; i >= 0; i -= 1) {
        if (kids[i].nodeType === 1) pending.push(kids[i]);
      }
    }
    return null;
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
  doc.title = 'thinking - journal';
  doc.readyState = 'complete';
  doc.createElement = (tag) => new Element(doc, tag);
  doc.createElementNS = (_namespace, tag) => new Element(doc, tag);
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
let mutations = 0;
let depth = 0;
function counted(original, changes = () => true) {
  return function (...args) {
    if (depth === 0 && this.isConnected && changes.apply(this, args)) mutations += 1;
    depth += 1;
    try { return original.apply(this, args); } finally { depth -= 1; }
  };
}
for (const name of ['append', 'removeChild', 'insertBefore', 'setAttribute']) {
  Element.prototype[name] = counted(Element.prototype[name]);
}
Element.prototype.removeAttribute = counted(Element.prototype.removeAttribute, function (k) { return this.attrs.has(k); });
const textContent = Object.getOwnPropertyDescriptor(Element.prototype, 'textContent');
Object.defineProperty(Element.prototype, 'textContent', { get: textContent.get, set: counted(textContent.set) });

// A native <dialog>, as far as the view uses one.
Element.prototype.showModal = function () {
  if (!this.isConnected) throw new Error('InvalidStateError: the dialog is not in the page');
  this.setAttribute('open', '');
};
Element.prototype.close = function () { this.removeAttribute('open'); };

// ---- the journal the page reads: the recorded corpus

const TODAY = '20261114';
const RUN_DAY = '20261113';

function recorded(crateDir, phase) {
  const corpus = JSON.parse(fs.readFileSync(path.join(crateDir, '../../fixtures/convey_thinking_corpus.json'), 'utf8'));
  const answers = new Map();
  for (const entry of corpus.phases[phase]) {
    if (entry.method === 'GET' && entry.status === 200 && entry.json !== undefined && !answers.has(entry.path)) {
      answers.set(entry.path, entry.json);
    }
  }
  return answers;
}

const clone = (value) => JSON.parse(JSON.stringify(value));

function runsDay() {
  return {
    day: RUN_DAY,
    facets: [],
    uses: [{ id: 'use-1', name: 'pulse', day: RUN_DAY, status: 'done', start: 1763020800, runtime_seconds: 30, provider: 'google', model: 'gemini' }],
  };
}

function runRecord() {
  return { id: 'use-1', name: 'pulse', day: RUN_DAY, status: 'done', prompt: 'the saved request', events: [], output_file: '' };
}

// Answers by method and address; a recorded GET otherwise, and {} for any
// other read. `undefined` leaves the request out.
function journal(answers, overrides = {}) {
  return (url, opts) => {
    const u = new URL(url, ORIGIN);
    const method = String(opts?.method || 'GET').toUpperCase();
    const full = `${method} ${u.pathname}${u.search}`;
    const bare = `${method} ${u.pathname}`;
    for (const key of [full, bare]) {
      if (key in overrides) return typeof overrides[key] === 'function' ? overrides[key](u, opts) : clone(overrides[key]);
    }
    if (method === 'GET') {
      if (u.pathname.startsWith('/app/thinking/api/talents/')) return runsDay();
      if (u.pathname.startsWith('/app/thinking/api/run/')) return runRecord();
      if (u.pathname === '/app/thinking/api/updated-days') return [];
      if (u.pathname === '/app/thinking/api/preview/pulse') return { full_prompt: 'the template' };
      const kept = answers.get(u.pathname + u.search) ?? answers.get(u.pathname);
      if (kept !== undefined) return clone(kept);
      return {};
    }
    return {};
  };
}

// ---- one page with thinking in it, or with the view `env` names

function makePage(env, address = '/app/thinking/', { phase = 'bundled_local', overrides = {}, storage = {}, place = null, lang = null } = {}) {
  const { name = 'thinking' } = env;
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
  doc.visibilityState = 'visible';
  const clock = makeClock();
  const calls = [];
  const errors = [];
  const opened = [];
  const reserved = [];
  const reconciles = [];
  const window = new Target();
  window.crypto ||= webcrypto;
  doc.window = window;
  const entries = [{ url: current.href, state: { solRoute: { id: 'e0', owner: 'router' } } }];
  let index = 0;
  // A move between entries: popstate, then hashchange when only the hash
  // differs, as a browser sends them.
  const traverse = (to) => {
    const before = new URL(entries[index].url);
    index = to;
    location.set(entries[index].url);
    window.fire({ type: 'popstate', state: entries[index].state });
    const after = new URL(entries[index].url);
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
  window.navigator = { userAgent: 'Mozilla/5.0 (X11; Linux x86_64)', platform: 'Linux' };
  const storageMap = new Map(Object.entries(storage));
  window.sessionStorage = {
    getItem: (k) => (storageMap.has(k) ? storageMap.get(k) : null),
    setItem: (k, v) => { storageMap.set(k, String(v)); },
    removeItem: (k) => { storageMap.delete(k); },
  };
  window.JournalFormat = {
    filedDay: (key) => `date ${key}`,
    day: (key) => `day ${key}`, duration: (s) => `${s} s`, timestamp: () => 'at a time', processingLane: (lane) => String(lane || ''),
    stream: (s) => String(s), compactTokens: (n) => String(n), segmentTime: () => 'a time',
  };
  window.JournalClock = { today: () => TODAY, firstWeekday: () => 0, dayKey: () => TODAY, now: () => new Date('2026-11-14T12:00:00Z'), formatInstant: (at, options) => options?.year ? new Date(at).toLocaleDateString('en-US', options) : 'nov 14', placeNote() {} };
  window.SurfaceState = {
    loading: ({ text }) => `<div class="surface-state" role="status"><span>${text}</span></div>`,
    error: ({ heading, retry }) => `<div class="surface-state"><h2>${heading}</h2>${retry ? '<button type="button" class="surface-state-retry">try again</button>' : ''}</div>`,
    serverMessageFrom: () => '',
    empty: ({ heading }) => `<p class="empty">${heading}</p>`,
  };
  window.CONVEY_COPY = { RELOAD_HINT: 'try again', CONSOLE_SUMMARY_REQUEST_FAILED: "couldn't finish that request." };
  const notices = [];
  window.AppServices = { renderMarkdown: (text) => String(text || ''), notifications: { show: (notice) => { notices.push(notice); } } };
  window.solstoneOutside = {
    openDelayed: (url) => { opened.push(url); },
    allowedUrl: (url) => typeof url === 'string' && url.startsWith('https://'),
    reserveBlank: () => {
      const reservation = { closed: false, href: 'about:blank', close() { this.closed = true; } };
      reserved.push(reservation);
      return reservation;
    },
    navigateReserved: (reservation, url) => { reservation.href = url; return true; },
  };
  window.ConveyModalLayer = { reconcile: (options) => { reconciles.push(options || null); } };
  window.logError = (error, context) => { errors.push({ error, context }); };
  // The live connection: `page.lose()` and `page.link()` end it and bring it back.
  const linkListeners = new Set();
  let lost = false;
  const setLink = (now) => { lost = now; linkListeners.forEach((fn) => fn(lost)); };
  window.appEvents = {
    buildChanged: () => false,
    onConnectionState: () => () => {},
    listen: () => () => {},
    linkLost: () => lost,
    onLink(fn) { linkListeners.add(fn); return () => linkListeners.delete(fn); },
    verify: async () => !lost,
  };
  window.SolQuestion = { ask: async () => null };
  window.__SOL_ENTRY_TABLE__ = {
    views: {
      [name]: { contract: true, fragment: `/app/${name}/workspace`, scripts: [], styles: [] },
      network: { contract: true, fragment: '/app/network/workspace', scripts: [], styles: [] },
    },
  };
  window.solShellData = { apps: [
    { name, label: name, workspace_url: `/app/${name}/workspace` },
    { name: 'network', label: 'network', workspace_url: '/app/network/workspace' },
  ] };

  const serve = journal(env.answers(phase), overrides);
  const ask = (url, opts, kind) => new Promise((resolve, reject) => {
    const u = new URL(url, current.href);
    const call = {
      url: u.pathname + u.search,
      asked: String(url),
      method: String(opts?.method || 'GET').toUpperCase(),
      body: opts?.body,
      kind, aborted: false, settled: false,
      answer(body, status = 200) {
        if (call.settled) return;
        call.settled = true;
        resolve(new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } }));
      },
      // The status arrives and the body behind it doesn't.
      cut(status = 200) {
        if (call.settled) return;
        call.settled = true;
        resolve(new Response(new ReadableStream({ start(c) { c.error(new TypeError('network error')); } }), { status }));
      },
      fail(error) { if (!call.settled) { call.settled = true; reject(error); } },
    };
    if (opts?.signal) {
      const onAbort = () => { call.aborted = true; call.fail(opts.signal.reason || abortError()); };
      if (opts.signal.aborted) onAbort();
      else opts.signal.addEventListener('abort', onAbort, { once: true });
    }
    calls.push(call);
    const value = page.hold(call) ? undefined : serve(url, opts);
    if (value !== undefined) Promise.resolve().then(() => call.answer(value, page.status(call)));
  });
  window.fetch = (url, opts = {}) => ask(url, opts, 'fetch');
  // The router's move, as far as these cases need it: the leaving view goes,
  // the next one's markup goes in, and it mounts. The fragment and its code
  // are the page's already.
  window.mountWorkspaceFragment = async (_url, options) => {
    const place = () => {
      window.SolViews.dispose();
      if (options.appName === name) page.place();
      else { main.replaceChildren(); parseInto(doc, main, OTHER_VIEW); }
      window.solRouter.placed(main);
      page.ready = [];
      return window.SolViews.mount(options.appName, { reportReady: (s) => page.ready.push(s) }).then((view) => { page.view = view; });
    };
    await place();
  };

  parseInto(doc, doc.body, '<nav id="app-rail"><a href="/app/home/">home</a><a href="/app/thinking/">thinking</a></nav><main id="main-content" tabindex="-1"></main><div id="view-announcer"></div>');
  const main = doc.getElementById('main-content');

  const page = {
    env, window, doc, main, clock, calls, errors, notices, loads, opened, reserved, reconciles, storageMap,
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
    held: () => calls.filter((c) => !c.settled),
    lose: () => setLink(true),
    link: () => setLink(false),
    // As dashboard-lock.js and moves.js do it. The view stays behind the cover.
    lock() {
      window.solDashboardLock = { covered: true, pinNeeded: true };
      window.fire({ type: 'sol-dashboard-lock-engaged' });
      window.fire({ type: 'sol-dashboard-pin-needed' });
      window.SolWrites.lock();
    },
    unlock() {
      window.solDashboardLock = { covered: false, pinNeeded: false };
      window.fire({ type: 'sol-dashboard-unlocked' });
    },
    hide(hidden) {
      doc.hidden = hidden;
      doc.visibilityState = hidden ? 'hidden' : 'visible';
      doc.dispatch(doc, { type: 'visibilitychange', bubbles: false });
    },
    entries,
    entry: () => entries[index],
    // What the view gives the shell to keep, as the plain data it is kept as.
    // The state is written down. What stands for words on their way is not.
    kept: () => {
      const { out, ...kept } = window.SolViews.current().ctx.kept.save();
      return { ...JSON.parse(JSON.stringify(kept)), out };
    },
    mutations: () => mutations,
    place() {
      main.replaceChildren();
      parseInto(doc, main, env.markup);
    },
    loadScripts() {
      vm.runInContext(env.script, context, { filename: `${name}.js` });
    },
    async mount() {
      page.ready = [];
      page.view = await window.SolViews.mount(name, { reportReady: (s) => page.ready.push(s) });
      await settle();
      return page.view;
    },
    // Another contract view takes the page, through the router's move.
    leave(next = '/app/network/') {
      assert.ok(window.solRouter.navigate(next) === true, 'the move stays in the page');
    },
    // Thinking again in the same document, through the router's move.
    async arrive(again = '/app/thinking/') {
      assert.ok(window.solRouter.navigate(again) === true, 'the move stays in the page');
      await settle();
      return page.view;
    },
    press(node) {
      assert.ok(node, 'the control to press is drawn');
      return node.click();
    },
  };

  const context = journalContext({
    window, document: doc, location, history: window.history, navigator: window.navigator, sessionStorage: window.sessionStorage,
    URL, URLSearchParams, AbortController, AbortSignal, DOMException, WeakMap, WeakRef, Map, Set, Promise,
    console, Math, Number, String, Object, Array, Boolean, Date, Intl, JSON, Error, TypeError, RegExp, Symbol, Infinity, CustomEvent: class {},
    setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout,
    setInterval: clock.setInterval, clearInterval: clock.clearInterval,
    requestAnimationFrame: window.requestAnimationFrame,
    addEventListener: window.addEventListener.bind(window),
    performance: { mark() {}, clearMarks() {} },
    // What the shell's own reader goes out on.
    fetch: (url, opts = {}) => ask(url, opts, 'api'),
    Headers, Response, ReadableStream, TextDecoder,
    encodeURIComponent, decodeURIComponent,
  });
  context.self = window;
  window.__solEarly = null; // The shell's first script sets it.
  const shell = env.shellDir;
  const load = (file) => vm.runInContext(fs.readFileSync(path.join(shell, file), 'utf8'), context, { filename: file });
  ['api.js', 'store.js', 'continuity.js'].forEach(load);
  loadMoves(context);
  ['views.js', 'writes.js'].forEach(load);
  vm.runInContext(fs.readFileSync(path.join(shell, 'router.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(shell, 'focus.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(shell, 'date-nav.js'), 'utf8'), context);
  // Coming back: the shell gives the view what it saved as it was left (places.js).
  if (place) {
    load('places.js');
    window.solPlaces = { ...window.solPlaces, arriving: (view) => (view === name ? place : null) };
  }
  // The page's router is on, as it is once a contract view has mounted.
  window.SolViews.register('network', { mount(ctx) { ctx.ready('content'); return () => {}; } });
  window.solRouter.start(name);
  page.context = context;
  return page;
}

// The router's own timers after a move (its announcement, its ten-second
// loading line and scroll hold) run out; the view's are gone already.
async function drain(p) {
  await run(p, 11000, 1000);
}

const OTHER_VIEW = '<section id="other"><h1>network</h1><p id="home-text">home as it was</p></section>';

function flush() {
  return new Promise((resolve) => setImmediate(resolve));
}

async function settle() {
  for (let i = 0; i < 16; i += 1) await flush();
}

// The clock moves in steps, so each poll's read answers before its next sleep.
async function run(p, ms, step = 500) {
  for (let at = 0; at < ms; at += step) {
    p.clock.advance(step);
    await settle();
  }
}

async function boot(env, address, options) {
  const p = makePage(env, address, options);
  env.prepare?.(p);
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
  return active.tagName;
}

function listenerCounts(p) {
  return [p.window.listenerCount(), p.doc.listenerCount()];
}

function answerHeld(p, test, body, status = 200) {
  p.calls.filter((call) => !call.settled && test(call)).forEach((call) => call.answer(body, status));
}

function shownSections(p) {
  return p.qa('#providers [data-view]').filter((s) => !s.hidden).map((s) => s.dataset.view)
    .concat(p.qa('[data-thinking-section]').filter((s) => !s.hidden).map((s) => s.dataset.thinkingSection));
}

async function collected(ref) {
  for (let i = 0; i < 10 && ref.deref(); i += 1) {
    await flush();
    global.gc();
  }
  return !ref.deref();
}

const isState = (call) => call.url === '/app/thinking/api/state';
const isProviders = (call) => call.method === 'GET' && call.url.startsWith('/app/thinking/api/providers');

// What a full load of thinking's states needs, on top of the recorded answers.
function installing(answers) {
  const status = clone(answers.get('/app/thinking/api/local/bootstrap/status'));
  return Object.assign(status || {}, { install_state: 'downloading', attempt_id: 'attempt-1' });
}

function confidentialTurningOn(answers) {
  const providers = clone(answers.get('/app/thinking/api/providers'));
  providers.active_lane = Object.assign({}, providers.active_lane, { confidential_operation: { phase: 'waiting', portal_url: 'https://services.example/consent' } });
  return providers;
}

// The page's first read while the journal asks about the subscription.
function accessAsked(env, state = 'unknown') {
  const answer = clone(env.answers('confidential').get('/app/thinking/api/state'));
  const link = state === 'ended' ? 'https://services.solstone.app/confidential-processing' : null;
  return Object.assign(answer, { access: { state, subscribe_url: link, checking: true } });
}

// Local chosen and installed, with processing yet to confirm it.
function awaitingConfirmation(answers) {
  const providers = clone(answers.get('/app/thinking/api/providers'));
  providers.active_lane = Object.assign({}, providers.active_lane, { lane: 'local' });
  providers.provider_status = Object.assign({}, providers.provider_status, { local: { generate_ready: false, issues: [], selected: true } });
  providers.local_override = { enabled: false };
  return providers;
}

// A check of what thinks here that is under way.
function brainUnderCheck(answers) {
  const providers = clone(answers.get('/app/thinking/api/providers'));
  providers.brain = Object.assign({}, providers.brain, { state: 'checking', headline: 'checking thinking', action: { label: 'check again', refresh: true } });
  return providers;
}

const ATTEMPT = JSON.stringify({ id: 'attempt-1', authorizeUrl: 'https://auth.example/authorize' });

// Run from thinking_runs_dom.js: answers with the number of cases.
module.exports = async function thinkingContractCases(crateDir) {
  assert.ok(typeof global.gc === 'function', 'node runs with --expose-gc');
  const workspace = fs.readFileSync(path.join(crateDir, 'assets/thinking/workspace.html'), 'utf8');
  const script = fs.readFileSync(path.join(crateDir, 'assets/thinking/thinking.js'), 'utf8');
  const markup = workspace.replace(/<style>[\s\S]*?<\/style>/g, '').replace(/<script[\s\S]*?<\/script>/g, '');
  const shellDir = path.join(crateDir, 'assets/static');
  const phases = new Map();
  const env = {
    markup, script, shellDir,
    answers(phase) {
      if (!phases.has(phase)) phases.set(phase, recorded(crateDir, phase));
      return phases.get(phase);
    },
  };
  const local = env.answers('bundled_local');

  await test('the fragment is a contract view with its first read, and the script writes nothing around the contract', async () => {
    assert.ok(workspace.includes('<!-- view-contract -->'));
    assert.ok(workspace.includes('<!-- first-read: /app/thinking/ -> /app/thinking/api/state -->'));
    assert.ok(!/\son[a-z]+="/.test(workspace), 'no inline handler attribute');
    assert.ok(!/<script>/.test(workspace), 'no inline script');
    const order = [...workspace.matchAll(/<script src="([^"]+)"/g)].map((m) => m[1]);
    assert.deepStrictEqual(order, ['/static/date-nav.js', '/static/vendor/marked/marked.min.js', '/static/vendor/dompurify/dompurify.min.js', '/app/thinking/static/thinking.js']);
    assert.ok(!/history\.(pushState|replaceState)/.test(script), 'the address is written only through the view contract');
    assert.ok(!/window\.apiJson/.test(script), 'every read goes through the view\'s store');
    assert.ok(!/(^|[^.\w])setTimeout\(/m.test(script), 'every timer goes through the view');
    assert.ok(!/(document|window)\.addEventListener/.test(script), 'nothing listens on the page but through the view');
  });

  await test('the script only registers: nothing reads, draws, listens or starts a timer at load', async () => {
    const p = makePage(env);
    p.place();
    const keys = p.windowKeys();
    const listeners = listenerCounts(p);
    p.loadScripts();
    assert.ok(p.calls.length === 0, 'no read at load');
    assert.deepStrictEqual(p.windowKeys().filter((k) => !keys.includes(k)), [], 'nothing is defined on the window');
    assert.deepStrictEqual(listenerCounts(p), listeners, 'no listener at load');
    assert.ok(p.window.SolViews.registered('thinking') === true);
    assert.ok(p.clock.live() === 0, 'no timer at load');
    assert.ok(p.byId('thinkingApp').hidden === true, 'nothing drawn');
  });

  await test('a mount reads its state through the store, draws, reports ready once, and asks only absolute addresses', async () => {
    const p = await boot(env);
    assert.ok(p.reads('/app/thinking/api/state').length === 1, 'state asked once');
    assert.ok(p.reads('/app/thinking/api/state')[0].kind === 'api', 'through the store\'s read, so the early read is adopted');
    assert.ok(p.byId('thinkingApp').hidden === false, 'drawn');
    assert.ok(p.byId('thinkingHeading').textContent.length > 0, 'the heading is written');
    assert.deepStrictEqual(p.ready, ['content']);
    for (const call of p.calls) assert.ok(call.asked.startsWith('/'), `absolute: ${call.asked}`);
    assert.ok(p.reads('/app/thinking/api/keys').length === 1, 'keys, after the first paint');
    assert.ok(p.reads('/app/thinking/api/local/models').length === 1, 'the model list');
    assert.ok(p.reads('/app/network/api/clients').length === 1, 'the devices invite');
  });

  await test('dispose leaves no listener, timer, read or global, and thinking mounts again in the same page', async () => {
    const p = makePage(env);
    p.loadScripts();
    const keys = p.windowKeys();
    const listeners = listenerCounts(p);
    p.place();
    for (let round = 0; round < 2; round += 1) {
      p.holds.push((call) => call.url.startsWith('/app/thinking/api/local/runtime'));
      if (round === 0) await p.mount();
      else { p.window.history.back(); await settle(); }
      assert.ok(p.byId('thinkingApp').hidden === false, `round ${round}: drawn`);
      assert.ok(listenerCounts(p)[0] > listeners[0], `round ${round}: the view listens on the window`);
      p.leave();
      await settle();
      const asked = p.calls.length;
      p.hide(true);
      p.hide(false);
      await drain(p);
      assert.ok(p.calls.length === asked, `round ${round}: nothing more is asked, not by a return either`);
      assert.deepStrictEqual(listenerCounts(p), listeners, `round ${round}: every window and document listener is gone`);
      assert.deepStrictEqual(p.windowKeys(), keys, `round ${round}: no global is left`);
      assert.ok(p.held().every((call) => call.aborted), `round ${round}: every read still out was cut`);
      assert.ok(p.clock.live() === 0, `round ${round}: no timer`);
      p.holds.length = 0;
    }
  });

  // Each poll, running when the owner leaves: it stops at once, its read
  // still out is cut, and nothing it would have done afterwards happens.
  const polls = [
    ['install status', '/app/thinking/', { overrides: { 'GET /app/thinking/api/local/bootstrap/status': installing(local) } }, '/app/thinking/api/local/bootstrap/status'],
    ['local runtime', '/app/thinking/#local-setup', { overrides: { 'GET /app/thinking/api/local/runtime': Object.assign(clone(local.get('/app/thinking/api/local/runtime') || {}), { poll: true }) } }, '/app/thinking/api/local/runtime'],
    ['confidential turn-on', '/app/thinking/', { overrides: { 'GET /app/thinking/api/providers': confidentialTurningOn(local) } }, '/app/thinking/api/providers'],
    ['local confirmation', '/app/thinking/#main', { overrides: { 'GET /app/thinking/api/providers': awaitingConfirmation(local), 'GET /app/thinking/api/local/availability': { available: true, reason_code: 'ready' } } }, '/app/thinking/api/providers'],
    ['access', '/app/thinking/', { phase: 'confidential', overrides: { 'GET /app/thinking/api/state': accessAsked(env) } }, '/app/thinking/api/state'],
    ['ChatGPT sign-in', '/app/thinking/#byo-setup', { storage: { 'solstone.thinking.chatgptAttempt': ATTEMPT }, overrides: { 'GET /app/thinking/api/chatgpt/sign-in/attempt-1': { state: 'pending' } } }, '/app/thinking/api/chatgpt/sign-in/attempt-1'],
  ];
  for (const [name, address, options, prefix] of polls) {
    await test(`the ${name} poll stops when thinking goes, sleeping or reading`, async () => {
      for (const when of ['sleeping', 'reading']) {
        const p = await boot(env, address, options);
        const before = p.reads(prefix).length;
        if (when === 'reading') p.holds.push((call) => call.url.startsWith(prefix));
        await run(p, 4000);
        assert.ok(p.reads(prefix).length > before, `${name}: it polls while thinking is up (${before} → ${p.reads(prefix).length})`);
        if (when === 'reading') assert.ok(p.held().some((call) => call.url.startsWith(prefix)), `${name}: a read is out`);
        const out = p.held().filter((call) => call.method === 'GET');
        p.leave();
        await settle();
        assert.ok(out.every((call) => call.aborted), `${name} (${when}): the reads out were cut`);
        const asked = p.calls.length;
        p.holds.length = 0;
        await drain(p);
        assert.ok(p.clock.live() === 0, `${name} (${when}): no timer`);
        const drawn = p.mutations();
        await run(p, 120000, 1500);
        assert.ok(p.calls.length === asked, `${name} (${when}): nothing more is asked`);
        assert.ok(p.mutations() === drawn, `${name} (${when}): nothing is drawn`);
        assert.ok(p.byId('home-text').textContent === 'home as it was', `${name} (${when}): the next view is left alone`);
      }
    });
  }

  // ---- what setup follows stays with setup

  const setupPolls = [
    ['install status', '/app/thinking/#local-setup', { overrides: { 'GET /app/thinking/api/local/bootstrap/status': installing(local) } }, '/app/thinking/api/local/bootstrap/status'],
    ['install status, from the lanes', '/app/thinking/', { overrides: { 'GET /app/thinking/api/local/bootstrap/status': installing(local) } }, '/app/thinking/api/local/bootstrap/status'],
    ['local runtime', '/app/thinking/#local-setup', { overrides: { 'GET /app/thinking/api/local/runtime': Object.assign(clone(local.get('/app/thinking/api/local/runtime') || {}), { poll: true }) } }, '/app/thinking/api/local/runtime'],
    ['local confirmation', '/app/thinking/', { overrides: { 'GET /app/thinking/api/providers': awaitingConfirmation(local), 'GET /app/thinking/api/local/availability': { available: true, reason_code: 'ready' } } }, '/app/thinking/api/providers'],
    ['ChatGPT sign-in', '/app/thinking/#byo-setup', { storage: { 'solstone.thinking.chatgptAttempt': ATTEMPT }, overrides: { 'GET /app/thinking/api/chatgpt/sign-in/attempt-1': { state: 'pending' } } }, '/app/thinking/api/chatgpt/sign-in/attempt-1'],
    ['brain follow', '/app/thinking/', { overrides: { 'GET /app/thinking/api/providers': brainUnderCheck(local), 'POST /app/thinking/api/brain/check': { ok: true } } }, '/app/thinking/api/providers'],
  ];
  for (const [name, address, options, prefix] of setupPolls) {
    await test(`the ${name} poll waits while runs or thoughts per hour are open, and goes on back in setup`, async () => {
      for (const tab of ['thinkingRunsTab', 'thinkingPaceTab']) {
        const p = await boot(env, address, options);
        const polls = async (ms = 9000) => {
          const before = p.reads(prefix).length;
          await run(p, ms);
          return p.reads(prefix).length - before;
        };
        if (name === 'brain follow') {
          p.press(p.byId('brainCheckAction'));
          await settle();
        }
        assert.ok(await polls() > 1, `${name}: it polls in setup`);
        p.press(p.byId(tab));
        await run(p, 500);
        assert.strictEqual(await polls(), 0, `${name}: nothing is asked for setup under ${tab}`);
        p.window.history.back();
        await run(p, 500);
        assert.ok(await polls() > 1, `${name}: it polls again back from ${tab}`);
      }
    });
  }

  await test('a page opened at runs or thoughts per hour starts no setup poll until setup opens', async () => {
    for (const [prefix, overrides] of [
      ['/app/thinking/api/providers', setupPolls[3][2].overrides],
      ['/app/thinking/api/local/bootstrap/status', setupPolls[1][2].overrides],
    ]) {
      for (const address of [`/app/thinking/#runs/${RUN_DAY}`, '/app/thinking/#per-hour']) {
        const p = await boot(env, address, { overrides });
        await run(p, 1000);
        const before = p.reads(prefix).length;
        await run(p, 9000);
        assert.strictEqual(p.reads(prefix).length, before, `${address}: no more reads of ${prefix}`);
        p.press(p.byId('thinkingSetupTab'));
        await run(p, 9000);
        assert.ok(p.reads(prefix).length > before + 1, `${address}: ${prefix} is followed in setup`);
      }
    }
  });

  await test('an install that ends while runs are open is read with what it changed, whichever way setup opens again', async () => {
    const none = env.answers('none');
    for (const address of ['/app/thinking/#local-setup', '/app/thinking/']) {
      for (const way of ['its tab', 'back']) {
        let done = false;
        const p = await boot(env, address, { phase: 'none', overrides: {
          'GET /app/thinking/api/local/bootstrap/status': () => (done ? { install_state: 'installed' } : installing(none)),
          'GET /app/thinking/api/local/availability': () => (done
            ? { available: true, reason: '', reason_code: '' } : { available: false, reason: '', reason_code: 'model_missing' }),
        } });
        const shown = () => [...p.byId('localLaneStatus').textContent, p.byId('localBootstrap').hidden, p.byId('localActivate').hidden].join('');
        await run(p, 3000);
        p.press(p.byId('thinkingRunsTab'));
        await run(p, 500);
        done = true;
        await run(p, 5000);
        if (way === 'back') p.window.history.back();
        else p.press(p.byId('thinkingSetupTab'));
        await run(p, 5000);
        const said = `${address}, ${way}: ${shown()}`;
        assert.strictEqual(p.byId('localLaneStatus').textContent, p.window.JournalI18n.render('journal.window.thinking.status.text.turn.on.local'), said);
        assert.deepStrictEqual([p.byId('localBootstrap').hidden, p.byId('localActivate').hidden], [true, false], said);
      }
    }
  });

  await test('an install poll that gave up on an error starts again, back from runs', async () => {
    const read = '/app/thinking/api/local/bootstrap/status';
    for (const address of ['/app/thinking/#local-setup', '/app/thinking/']) {
      const p = await boot(env, address, { overrides: { [`GET ${read}`]: installing(local) } });
      await run(p, 3000);
      p.holds.push((call) => {
        if (!call.url.startsWith(read)) return false;
        Promise.resolve().then(() => call.answer({ error: 'no' }, 500));
        return true;
      });
      await run(p, 9000);
      const gaveUp = p.reads(read).length;
      await run(p, 9000);
      assert.strictEqual(p.reads(read).length, gaveUp, `${address}: the poll gave up`);
      p.holds.length = 0;
      p.press(p.byId('thinkingRunsTab'));
      await run(p, 500);
      p.window.history.back();
      await run(p, 9000);
      assert.ok(p.reads(read).length > gaveUp + 1, `${address}: it is followed again`);
    }
  });

  await test('the lanes are read again when they open from another setup page by way of runs', async () => {
    const p = await boot(env, '/app/thinking/#byo-setup');
    p.press(p.byId('thinkingRunsTab'));
    await run(p, 500);
    const before = p.reads('/app/thinking/api/providers').length;
    p.press(p.byId('thinkingSetupTab'));
    await run(p, 500);
    assert.deepStrictEqual(shownSections(p).filter((name) => name === 'main'), ['main']);
    assert.ok(p.reads('/app/thinking/api/providers').length > before, 'providers are read again');
  });

  await test('a sign-in whose read is out while runs are open is followed on, back at its page', async () => {
    const read = '/app/thinking/api/chatgpt/sign-in/attempt-1';
    const p = await boot(env, '/app/thinking/#byo-setup', { storage: { 'solstone.thinking.chatgptAttempt': ATTEMPT }, overrides: { [`GET ${read}`]: { state: 'pending' } } });
    p.holds.push((call) => call.url.startsWith(read));
    await run(p, 9000);
    assert.ok(p.held().some((call) => call.url.startsWith(read)), 'a read is out');
    p.press(p.byId('thinkingRunsTab'));
    await run(p, 500);
    p.window.history.back();
    await run(p, 500);
    p.holds.length = 0;
    answerHeld(p, (call) => call.url.startsWith(read), { state: 'pending' });
    const before = p.reads(read).length;
    await run(p, 9000);
    assert.ok(p.reads(read).length > before, 'it is asked again');
  });

  await test('a return to the page reads the day again while the list of updated days is still out', async () => {
    const p = await boot(env, `/app/thinking/#runs/${RUN_DAY}`, { overrides: { 'GET /app/thinking/api/updated-days': () => undefined } });
    const day = () => p.reads('/app/thinking/api/talents/').length;
    assert.ok(p.held().some((call) => call.url.startsWith('/app/thinking/api/updated-days')), 'the updated days are out');
    const before = day();
    p.hide(true);
    p.hide(false);
    await run(p, 1500, 100);
    assert.strictEqual(day(), before + 1, 'the day is read again');
  });

  await test('a check of the GPU that failed sends nobody to the hardware requirements', async () => {
    const links = async (reason) => {
      const runtime = { status: 'blocked', phase: 'host-blocked', reason_code: reason, poll: false };
      const providers = Object.assign(awaitingConfirmation(local), { local_runtime: runtime });
      const p = await boot(env, '/app/thinking/#local-setup', { overrides: {
        'GET /app/thinking/api/providers': providers,
        'GET /app/thinking/api/local/runtime': runtime,
        'GET /app/thinking/api/local/availability': { available: true, reason: '', reason_code: '' },
        'GET /app/thinking/api/local/bootstrap/status': { install_state: 'installed' },
      } });
      return p.byId('localSetupLinks').querySelectorAll('a').length;
    };
    assert.strictEqual(await links('gpu-memory-insufficient'), 1, 'a GPU that is too small does');
    assert.strictEqual(await links('gpu-probe-failed'), 0, 'a check that failed does not');
  });

  await test('local thinking in use, with nothing reported about it yet, is waiting for confirmation', async () => {
    const card = async (reported) => {
      const providers = awaitingConfirmation(local);
      if (!reported) delete providers.provider_status.local;
      const p = await boot(env, '/app/thinking/', { overrides: {
        'GET /app/thinking/api/providers': providers,
        'GET /app/thinking/api/local/availability': { available: true, reason: '', reason_code: '' },
      } });
      const drawn = ['localLanePill', 'localLaneDescription', 'localLaneStatus'].map((id) => p.byId(id).textContent);
      assert.notStrictEqual(drawn[0], p.window.JournalI18n.render('journal.window.thinking.status.off'), 'it is the one in use');
      p.press(p.byId('lane-local'));
      await settle();
      assert.strictEqual(p.byId('localActivate').hidden, true, 'it is not offered again');
      assert.notStrictEqual(p.byId('localSetupPill').getAttribute('data-tone'), 'bad', 'waiting is no failure');
      return [...drawn, p.byId('localSetupPill').textContent, p.byId('localSetupSub').textContent];
    };
    assert.deepStrictEqual(await card(false), await card(true));
  });

  await test('the brain follow stops when thinking goes', async () => {
    const providers = clone(local.get('/app/thinking/api/providers'));
    providers.brain = Object.assign({}, providers.brain, { state: 'unknown', headline: 'thinking status unknown', action: { label: 'check again', refresh: true } });
    const p = await boot(env, '/app/thinking/', { overrides: { 'GET /app/thinking/api/providers': providers, 'POST /app/thinking/api/brain/check': { ok: true } } });
    const check = p.byId('brainCheckAction');
    assert.ok(check && !check.hidden, 'the brain card offers a check');
    p.press(check);
    await settle();
    assert.ok(p.writes().some((c) => c.url === '/app/thinking/api/brain/check'), 'the check is asked');
    const before = p.reads('/app/thinking/api/providers').length;
    await run(p, 7000);
    assert.ok(p.reads('/app/thinking/api/providers').length > before, 'the follow re-reads');
    p.leave();
    await settle();
    const asked = p.calls.length;
    await drain(p);
    assert.ok(p.clock.live() === 0, 'no timer');
    await run(p, 150000, 3000);
    assert.ok(p.calls.length === asked, 'nothing more is asked');
  });

  await test('a read out when thinking goes is cut, and its late answer draws nothing', async () => {
    for (const [name, prefix] of [['state', '/app/thinking/api/state'], ['keys', '/app/thinking/api/keys'], ['runs day', '/app/thinking/api/talents/']]) {
      const p = makePage(env, name === 'runs day' ? `/app/thinking/#runs/${RUN_DAY}` : '/app/thinking/');
      p.loadScripts();
      p.place();
      p.holds.push((call) => call.url.startsWith(prefix));
      await p.mount();
      const out = p.calls.find((c) => c.url.startsWith(prefix) && !c.settled);
      assert.ok(out, `${name} is out`);
      p.leave();
      await settle();
      assert.ok(out.aborted, `${name} was cut`);
      await drain(p);
      const before = p.mutations();
      out.settled = false;
      out.answer(name === 'state' ? clone(local.get('/app/thinking/api/state')) : {});
      await run(p, 10000);
      assert.ok(p.mutations() === before, `${name}: its late answer draws nothing`);
      assert.ok(p.errors.length === 0, `${name}: nothing logged`);
    }
  });

  await test('a write out when thinking goes finishes uncut, draws into neither the next view nor a new thinking, and lets the gone markup go', async () => {
    for (const next of ['home', 'thinking again']) {
      const p = await boot(env, '/app/thinking/#byo-setup');
      const isWrite = (call) => call.method === 'POST' && call.url === '/app/thinking/api/local/endpoint';
      p.holds.push(isWrite);
      p.byId('localEndpointUrl').value = 'http://127.0.0.1:8080/v1';
      p.byId('localEndpointModel').value = 'model';
      p.press(p.byId('localEndpointSave'));
      await settle();
      const write = p.calls.find((c) => isWrite(c) && !c.settled);
      assert.ok(write, 'the save is out');
      let gone = new WeakRef(p.byId('providers'));
      p.leave();
      await settle();
      if (next === 'thinking again') {
        p.holds.length = 0;
        p.holds.push(isWrite);
        await p.arrive();
      }
      await settle();
      assert.ok(!write.aborted, 'the write was not cut');
      await drain(p);
      const before = p.mutations();
      const markupNow = p.byId('providers');
      write.answer({ ok: true, endpoint: { endpoint_url: 'http://127.0.0.1:8080/v1', served_model_id: 'model' } });
      await run(p, 10000);
      assert.ok(p.mutations() === before, `${next}: the late answer draws nothing in the page`);
      if (next === 'thinking again') assert.ok(p.byId('providers') === markupNow, 'the new thinking keeps its markup');
      assert.ok(await collected(gone), `${next}: the gone markup is let go after the last late answer`);
      gone = null;
    }
  });

  await test('a lane switch that answers after the owner left and came back draws nothing, writes no entry, and skips its redraw', async () => {
    const p = await boot(env, '/app/thinking/#byo-setup');
    const isSwitch = (call) => call.method === 'PUT' && call.url === '/app/thinking/api/providers';
    p.holds.push(isSwitch);
    const button = p.qa('[data-switch-lane]')[0];
    assert.ok(button, 'a lane switch is drawn');
    // The lane the switch panel names, as renderLaneSwitch writes it.
    button.setAttribute('data-switch-lane', 'local');
    p.press(button);
    await settle();
    const put = p.calls.find((c) => isSwitch(c) && !c.settled);
    assert.ok(put, 'the switch is out');
    const goneRoot = p.byId('providers');
    p.leave();
    await settle();
    // The old markup's lookups after it has gone: the answer's own lines only.
    let lookups = 0;
    const look = goneRoot.querySelector.bind(goneRoot);
    goneRoot.querySelector = (selector) => { lookups += 1; return look(selector); };
    const lookAll = goneRoot.querySelectorAll.bind(goneRoot);
    goneRoot.querySelectorAll = (selector) => { lookups += 1; return lookAll(selector); };
    p.holds.length = 0;
    p.holds.push(isSwitch);
    await p.arrive('/app/thinking/#byo-setup');
    await drain(p);
    const entries = p.entries.length;
    const address = p.window.location.href;
    const drawn = p.mutations();
    put.answer(clone(local.get('/app/thinking/api/providers')));
    await run(p, 10000);
    assert.ok(p.entries.length === entries && p.window.location.href === address, `no entry is written (${p.window.location.hash})`);
    assert.ok(p.mutations() === drawn, 'the new thinking is left as it was');
    assert.ok(lookups < 20, `the gone view skips its redraw (${lookups} lookups)`);
  });

  await test('a "clear key" that answers after the owner left and came back leaves the new thinking\'s typed key alone', async () => {
    const p = await boot(env, '/app/thinking/#byo-setup', { phase: 'byo_cloud' });
    const isClear = (call) => call.method === 'PUT' && call.url === '/app/thinking/api/keys';
    p.holds.push(isClear);
    p.press(p.byId('byoClearKey'));
    await settle();
    assert.ok(!p.byId('byoClearKeyConfirm').hidden, 'active clear key opens its inline confirm before sending');
    assert.ok(!p.calls.some(isClear), 'opening clear-key confirm sends no write');
    p.press(p.byId('byoClearKeyConfirmBtn'));
    await settle();
    const put = p.calls.find((c) => isClear(c) && !c.settled);
    assert.ok(put, 'the clear is out');
    p.leave();
    await settle();
    p.holds.length = 0;
    await p.arrive('/app/thinking/#byo-setup');
    await drain(p);
    p.byId('byoKeyInput').value = 'typed in the new thinking';
    put.answer(clone(env.answers('none').get('/app/thinking/api/keys')));
    await run(p, 5000);
    assert.ok(p.byId('byoKeyInput').value === 'typed in the new thinking', 'the late answer clears nothing in the new thinking');
  });

  await test('a key check that answers after the owner left sends no save', async () => {
    const p = await boot(env, '/app/thinking/#byo-setup', { phase: 'none', overrides: { 'POST /app/thinking/api/keys/check': { valid: true } } });
    const isCheck = (call) => call.method === 'POST' && call.url === '/app/thinking/api/keys/check';
    p.holds.push(isCheck);
    p.press(p.q('[data-byo-provider="openai"]'));
    await settle();
    p.byId('byoKeyInput').value = 'sk-lab';
    p.press(p.byId('byoSaveKey'));
    await settle();
    const check = p.calls.find((c) => isCheck(c) && !c.settled);
    assert.ok(check, 'the check is out');
    p.leave();
    await settle();
    check.answer({ valid: true });
    await run(p, 5000);
    assert.ok(!check.aborted, 'the check itself was not cut');
    assert.ok(!p.writes().some((c) => c.method === 'PUT' && c.url === '/app/thinking/api/keys'), 'the save it would send next is never sent');
  });

  await test('a confidential turn-on that answers after the owner left opens no consent window, and the return follows it', async () => {
    const overrides = {};
    const p = await boot(env, '/app/thinking/#confidential-setup', { overrides });
    const isEnable = (call) => call.method === 'POST' && call.url === '/app/thinking/api/confidential/enable';
    p.holds.push(isEnable);
    p.press(p.byId('confidentialEnable'));
    await settle();
    const enable = p.calls.find((c) => isEnable(c) && !c.settled);
    assert.ok(enable, 'the turn-on is out');
    p.leave();
    await settle();
    enable.answer({ operation: { phase: 'waiting', portal_url: 'https://services.example/consent' } });
    await run(p, 5000);
    assert.ok(p.opened.length === 0, 'no window opens over the next view');
    assert.ok(p.byId('home-text').textContent === 'home as it was', 'the next view is left alone');
    // Back to thinking: the journal says the turn-on is open, and it is followed.
    overrides['GET /app/thinking/api/providers'] = confidentialTurningOn(local);
    p.holds.length = 0;
    p.window.history.back();
    await settle();
    assert.ok(p.window.SolViews.current()?.name === 'thinking', 'thinking is back, in the page');
    const reads = p.reads('/app/thinking/api/providers').length;
    await run(p, 4000);
    assert.ok(p.reads('/app/thinking/api/providers').length >= reads + 2, 'the return follows the turn-on');
    assert.ok(p.opened.length === 0, 'and opens no window by itself');
  });

  await test('the next mount picks up what is still running in the journal, as a full load does', async () => {
    for (const [name, address, options, prefix] of [polls[0], polls[2], polls[5]]) {
      const p = await boot(env, address, options);
      p.leave();
      await settle();
      const before = p.reads(prefix).length;
      p.window.history.back();
      await settle();
      await run(p, 4000);
      assert.ok(p.reads(prefix).length >= before + 2, `${name}: the return polls again (${before} → ${p.reads(prefix).length})`);
      if (name === 'ChatGPT sign-in') assert.ok(p.storageMap.get('solstone.thinking.chatgptAttempt') === ATTEMPT, 'the stored attempt is kept');
    }
  });

  await test('"Continue with ChatGPT" answering after the owner left still sends its window to the sign-in and keeps the attempt', async () => {
    const p = await boot(env, '/app/thinking/#byo-setup');
    const isStart = (call) => call.method === 'POST' && call.url === '/app/thinking/api/chatgpt/sign-in';
    p.holds.push(isStart);
    p.press(p.byId('chatgptCardContinue'));
    await settle();
    const start = p.calls.find((c) => isStart(c) && !c.settled);
    assert.ok(start, 'the sign-in start is out');
    assert.ok(p.reserved.length === 1 && p.reserved[0].href === 'about:blank', 'its window is reserved on the press');
    p.leave();
    await settle();
    await drain(p);
    const drawn = p.mutations();
    start.answer({ attempt_id: 'attempt-2', id: 'attempt-2', authorize_url: 'https://auth.example/authorize', authorizeUrl: 'https://auth.example/authorize' });
    await run(p, 5000);
    assert.ok(p.mutations() === drawn, 'nothing is drawn');
    assert.ok(p.reserved[0].href.startsWith('https://auth.example/'), `the window goes to the sign-in (${p.reserved[0].href})`);
    assert.ok(!!p.storageMap.get('solstone.thinking.chatgptAttempt'), 'the attempt is kept for the return');
    assert.ok(!p.writes().some((c) => c.url.includes('/finish')), 'nothing finishes without the owner');
  });

  await test('ready reports once, across the error and its "try again"', async () => {
    const p = makePage(env);
    p.loadScripts();
    p.place();
    p.statuses.push([isState, 500]);
    await p.mount();
    assert.deepStrictEqual(p.ready, ['error']);
    p.statuses.length = 0;
    p.press(p.q('.surface-state-retry'));
    await settle();
    assert.ok(p.byId('thinkingApp').hidden === false, 'try again draws');
    assert.deepStrictEqual(p.ready, ['error'], 'and reports nothing more');
  });

  await test('a mount that throws part-way takes back what it added', async () => {
    const p = makePage(env);
    p.loadScripts();
    p.place();
    const keys = p.windowKeys();
    const listeners = listenerCounts(p);
    const original = p.doc.getElementById;
    p.doc.getElementById = () => { throw new Error('part-way'); };
    let threw = false;
    try { await p.window.SolViews.mount('thinking', { reportReady() {} }); } catch (_) { threw = true; }
    p.doc.getElementById = original;
    assert.ok(threw, 'the mount threw');
    assert.ok(p.window.SolViews.current() === null, 'nothing is mounted');
    assert.deepStrictEqual(listenerCounts(p), listeners);
    assert.deepStrictEqual(p.windowKeys(), keys);
    assert.ok(p.clock.live() === 0);
    // Its first draw failing after the listeners are on: dispose still takes them back.
    await p.mount();
    p.leave();
    await settle();
    await drain(p);
    assert.deepStrictEqual(listenerCounts(p), listeners, 'gone with the view');
  });

  await test('every markup control works by a click after an in-page mount', async () => {
    const p = await boot(env);
    p.leave();
    await settle();
    await p.arrive();
    p.press(p.byId('thinkingRunsTab'));
    await settle();
    assert.ok(p.window.location.hash === `#runs/${TODAY}`, `the runs tab moves to today's runs (${p.window.location.hash})`);
    const nextDay = p.q('#thinkingRunsDay [data-date-nav-next]');
    assert.ok(nextDay.disabled === true, 'nothing after today');
    p.press(p.q('#thinkingRunsDay [data-date-nav-prev]'));
    await settle();
    assert.ok(p.window.location.hash === '#runs/20261113', `the previous day (${p.window.location.hash})`);
    assert.ok(nextDay.disabled === false, 'and today again');
    const pick = p.q('#thinkingRunsDay [data-date-nav-field]');
    pick.value = '2026-10-02';
    pick.fire({ type: 'change' });
    await settle();
    assert.ok(p.window.location.hash === '#runs/20261002', `a day picked from the field (${p.window.location.hash})`);
    p.press(p.byId('thinkingSetupTab'));
    await settle();
    assert.ok(p.window.location.hash === '#main', `setup (${p.window.location.hash})`);
    for (const opener of p.qa('[data-open-view]')) {
      if (opener.hidden || opener.closest('[hidden]')) continue;
      const view = opener.dataset.openView;
      p.press(opener);
      await settle();
      assert.ok(shownSections(p).includes(view) || p.window.location.hash === '#main', `"${view}" opens (${shownSections(p).join(',')})`);
      p.window.history.back();
      await settle();
    }
    const asked = p.writes().length;
    p.press(p.byId('localRefresh'));
    await settle();
    assert.ok(p.reads('/app/thinking/api/local/runtime').length >= 2, 'refresh reads again');
    assert.ok(p.writes().length === asked, 'and writes nothing');
    assert.ok(p.errors.every((e) => !/is not defined/.test(String(e.error?.message))), 'no handler reaches for a global');
  });

  // The journal's pace answer: one thinking hour of 12 in each view.
  function paceAnswer({thoughts = 12, thisHour = 0} = {}) {
    const hour = (start) => ({start, day: '20261118', hour: 10, recent: thoughts, older: 0});
    const view = (key, bars) => ({
      key, hours: 24, thinking_hours: thoughts ? 1 : 0, thoughts, older: 0, unfinished: 0,
      median: thoughts ? thoughts : null,
      busiest: thoughts ? {start: 1795021200, day: '20261118', hour: 10, thoughts} : null,
      ...bars,
    });
    return {
      zone: 'America/Denver', through: 1795024800, this_hour: thisHour,
      views: [
        view('day', {hour_bars: [hour(1795021200)]}),
        view('week', {hour_bars: [hour(1795021200)]}),
        view('month', {day_bars: [{day: '20261118', hours: 11, thinking_hours: thoughts ? 1 : 0, recent: thoughts, older: 0, thoughts, older_thoughts: 0}]}),
      ],
    };
  }

  await test('thoughts per hour: the glance reads the pace once, its line opens the tab, and the tab draws the answer', async () => {
    const overrides = {'GET /app/thinking/api/pace': paceAnswer()};
    const p = await boot(env, '/app/thinking/', {overrides});
    assert.ok(p.reads('/app/thinking/api/pace').length === 1, 'the setup glance asks once');
    const trail = p.byId('thinkingPaceTrail');
    assert.ok(trail.hidden === false, 'the glance line shows a typical hour');
    p.press(trail);
    await settle();
    assert.ok(p.window.location.hash === '#per-hour', `the line opens the tab (${p.window.location.hash})`);
    assert.deepStrictEqual(shownSections(p), ['pace']);
    assert.ok(p.byId('thinkingPaceTab').getAttribute('aria-selected') === 'true', 'its tab is selected');
    assert.ok(p.byId('thinkingIntro').hidden === true, "setup's intro stays with setup");
    assert.ok(p.byId('paceBody').hidden === false && p.byId('paceEmpty').hidden === true, 'the answer is drawn');
    assert.ok(p.byId('paceMedian').textContent === '12', `the typical hour (${p.byId('paceMedian').textContent})`);
    assert.ok(p.byId('paceRange-day').getAttribute('aria-pressed') === 'true', 'it opens on the last 24 hours');
    p.press(p.byId('paceRange-month'));
    await settle();
    assert.ok(p.byId('paceRange-month').getAttribute('aria-pressed') === 'true', 'a range is picked');
    assert.ok(p.byId('paceRange-day').getAttribute('aria-pressed') === 'false', 'and only one');
    assert.ok(p.byId('paceTableBody').children.length === 1, 'the table holds the range\'s bars');
    p.press(p.byId('thinkingSetupTab'));
    await settle();
    assert.ok(p.byId('thinkingIntro').hidden === false, 'setup brings its intro back');
    assert.ok(p.errors.length === 0, `no error (${p.errors.map((e) => e.error?.message).join(' ')})`);
  });

  await test('thoughts per hour: a quiet journal says so, and a failed or wrong answer offers a retry, never a drawing', async () => {
    const overrides = {'GET /app/thinking/api/pace': paceAnswer({thoughts: 0, thisHour: 3})};
    const p = await boot(env, '/app/thinking/#per-hour', {overrides});
    assert.ok(p.byId('paceEmpty').hidden === false && p.byId('paceBody').hidden === true, 'nothing finished: the empty note');
    assert.ok(p.byId('paceEmptySetup').hidden === true, 'thinking this hour: no setup link');
    assert.ok(p.byId('thinkingPaceTrail').hidden === true, 'no typical hour, no glance line');
    const fresh = await boot(env, '/app/thinking/#per-hour', {overrides: {'GET /app/thinking/api/pace': {}}});
    assert.ok(fresh.byId('paceFailed').hidden === false, 'a wrong answer is a failed read');
    assert.ok(fresh.byId('paceBody').hidden === true, 'and draws nothing');
    const asked = fresh.reads('/app/thinking/api/pace').length;
    fresh.press(fresh.byId('paceRetry'));
    await settle();
    assert.ok(fresh.reads('/app/thinking/api/pace').length === asked + 1, 'retry reads again');
  });

  await test('each address is an arrival that lands where a full load does, keeping its entry id', async () => {
    const cases = [
      ['', ['main']], ['#main', ['main']], ['#byo-setup', ['byo-setup']], ['#confidential-setup', ['confidential-setup']],
      ['#local-setup', ['local-setup']], ['#lane-switch', ['main']], [`#runs/${RUN_DAY}`, ['runs']], [`#runs/${RUN_DAY}/pulse`, ['runs']],
      [`#runs/${RUN_DAY}/pulse/use-1`, ['runs']], ['#runs', ['runs']], ['#runs/run/use-1', ['runs']], ['#per-hour', ['pace']],
    ];
    const full = new Map();
    for (const [hash, sections] of cases) {
      const f = await boot(env, `/app/thinking/${hash}`);
      full.set(hash, { sections: shownSections(f), address: f.window.location.hash });
      assert.deepStrictEqual(shownSections(f), sections, `a full load of ${hash || 'thinking'}`);
      const p = await boot(env, '/app/thinking/#main');
      p.leave();
      await settle();
      await p.arrive(`/app/thinking/${hash}`);
      const id = p.entry().state?.solRoute?.id;
      assert.ok(p.entry().state.solRoute.owner === 'router', `${hash}: the move's entry`);
      assert.ok(focusOn(p) !== 'BODY', `${hash}: focus is not on the page (${focusOn(p)})`);
      assert.deepStrictEqual(shownSections(p), full.get(hash).sections, `in the page, ${hash || 'thinking'} shows what a full load shows`);
      assert.ok(p.window.location.hash === full.get(hash).address, `and its address (${p.window.location.hash} / ${full.get(hash).address})`);
      assert.ok(typeof id === 'string' && id === p.window.history.state.solRoute.id, `${hash}: the entry keeps its id`);
      assert.ok(p.window.solRouter.held().entryId === id, `${hash}: the router knows the entry`);
    }
  });

  await test('a slashless address takes thinking\'s own, keeping its entry', async () => {
    const p = await boot(env, '/app/thinking/#main');
    p.leave();
    await settle();
    const reads = p.reads('/app/thinking/api/state').length;
    await p.arrive(`/app/thinking#runs/${RUN_DAY}`);
    assert.ok(p.window.location.pathname === '/app/thinking/', `the address is thinking's (${p.window.location.pathname})`);
    assert.ok(p.window.location.hash === `#runs/${RUN_DAY}`, 'with its hash');
    assert.ok(p.entries.length === 3, 'replaced, not added');
    assert.ok(p.window.solRouter.held().mountedPath === '/app/thinking/', 'the router follows the address');
    assert.ok(p.window.solRouter.held().entryId === p.window.history.state.solRoute.id, 'and keeps the entry');
    assert.ok(p.reads('/app/thinking/api/state').length === reads + 1, 'state read once');
  });

  await test('a back and a forward over thinking\'s entries show each and keep the router\'s ids', async () => {
    const p = await boot(env);
    p.press(p.byId('thinkingRunsTab'));
    await settle();
    p.press(p.q('#thinkingRunsDay [data-date-nav-prev]'));
    await settle();
    const ids = p.entries.map((e) => e.state?.solRoute?.id);
    assert.ok(ids.every((id) => typeof id === 'string') && new Set(ids).size === ids.length, `each entry has its own id (${ids.join(',')})`);
    assert.ok(p.entries.slice(1).every((e) => e.state.solRoute.owner === 'view'), 'thinking\'s own entries');
    p.window.history.back();
    await settle();
    assert.ok(p.window.location.hash === `#runs/${TODAY}` && shownSections(p).includes('runs'), 'back: today\'s runs');
    assert.ok(p.window.solRouter.held().entryId === ids[1], 'the router follows the entry');
    // The section's heading, or the tab the owner is on, as at the base: never the page.
    assert.ok(['H2#thinkingRunsHeading', 'BUTTON#thinkingRunsTab'].includes(focusOn(p)) || p.byId('thinkingRunsDay').contains(p.doc.activeElement), `focus stays with thinking (${focusOn(p)})`);
    p.window.history.back();
    await settle();
    assert.ok(shownSections(p).includes('main'), 'back: setup');
    p.window.history.forward();
    await settle();
    assert.ok(p.window.location.hash === `#runs/${TODAY}`, 'forward: runs');
    p.window.history.forward();
    await settle();
    assert.ok(p.window.location.hash === '#runs/20261113', 'forward: the day before');
    assert.ok(p.window.solRouter.held().entryId === ids[2]);
    // Leaving, then back onto a runs entry from the other view: a new mount at that address.
    p.leave();
    await settle();
    p.window.history.back();
    await settle();
    assert.ok(p.window.SolViews.current()?.name === 'thinking', 'thinking, in the page');
    assert.ok(p.window.location.hash === '#runs/20261113' && shownSections(p).includes('runs'), 'the runs day, as a full load of it');
    assert.ok(focusOn(p) !== 'BODY', `focus is not on the page (${focusOn(p)})`);
    assert.ok(p.window.history.state.solRoute.id === ids[2], 'the entry kept its id');
  });

  await test('the run dialog closes with dispose and with a back', async () => {
    const p = await boot(env, `/app/thinking/#runs/${RUN_DAY}/pulse/use-1`);
    p.press(p.byId('thinkingRunsPrompt'));
    await settle();
    assert.ok(p.byId('thinkingRunsPromptModal').open === true, 'the dialog is open');
    const modal = p.byId('thinkingRunsPromptModal');
    p.reconciles.length = 0;
    p.leave();
    await settle();
    assert.ok(modal.open === false, 'dispose closed it');
    assert.ok(p.reconciles.some((o) => o && o.restore === false), 'and the modal layer was told without a restore');
    // A back that leaves the run's entry for another of thinking's.
    const q = await boot(env, `/app/thinking/#runs/${RUN_DAY}`);
    q.press(q.qa('#thinkingRunsList button, .thinking-runs-cards button').find((b) => !b.closest('[hidden]')) || null);
    await settle();
    assert.ok(q.window.location.hash.endsWith('/use-1'), `a run is open (${q.window.location.hash})`);
    q.press(q.byId('thinkingRunsPrompt'));
    await settle();
    assert.ok(q.byId('thinkingRunsPromptModal').open === true, 'the dialog is open');
    q.reconciles.length = 0;
    q.window.history.back();
    await settle();
    assert.ok(q.byId('thinkingRunsPromptModal').open === false, 'the back closed it');
    // The layer hears the close at once, so it doesn't pull the focus that
    // follows back into a closed dialog.
    assert.ok(q.reconciles.some((o) => o && o.restore === false), 'the modal layer was told, without a restore');
    assert.ok(focusOn(q) !== 'BODY', `focus is not on the page (${focusOn(q)})`);
  });

  await test('a run opens on its own with what it read, and its day\'s list is one link away', async () => {
    const read = { ...runRecord(), read: { activities: 3, entries: 5, since_ms: 1763020800000, incomplete: false } };
    const p = await boot(env, '/app/thinking/#runs/run/use-1', { overrides: { 'GET /app/thinking/api/run/use-1': read } });
    assert.ok(p.byId('thinkingRunsDayView').hidden, 'the day\'s list is out of the way');
    assert.ok(!p.byId('thinkingRunsDetail').hidden && !p.byId('thinkingRunsDetailRead').hidden, 'the run says what it read');
    assert.ok(/\b3\b/.test(p.byId('thinkingRunsDetailRead').textContent), p.byId('thinkingRunsDetailRead').textContent);
    assert.strictEqual(p.byId('thinkingRunsDetailAll').getAttribute('href'), `#runs/${RUN_DAY}`);
  });

  await test('coming back from a run shows the list, with focus on the run just left', async () => {
    const p = await boot(env, `/app/thinking/#runs/${RUN_DAY}`);
    const opener = p.qa('.thinking-runs-run-control').find((b) => !b.closest('[hidden]'));
    opener.focus();
    p.press(opener);
    await settle();
    assert.ok(p.byId('thinkingRunsDayView').hidden && !p.byId('thinkingRunsDetail').hidden, 'the run, without the list');
    assert.ok(focusOn(p) !== 'BODY', `focus is not on the page (${focusOn(p)})`);
    p.window.history.back();
    await settle();
    assert.ok(!p.byId('thinkingRunsDayView').hidden && p.byId('thinkingRunsDetail').hidden, 'the list, without the run');
    assert.strictEqual(p.doc.activeElement.dataset.useId, 'use-1', `focus is on the run just left (${focusOn(p)})`);
  });

  await test('a run whose record has nothing about what it read says nothing about it', async () => {
    const p = await boot(env, `/app/thinking/#runs/${RUN_DAY}/pulse/use-1`);
    assert.ok(!p.byId('thinkingRunsDetail').hidden, 'the run is open');
    assert.ok(p.byId('thinkingRunsDetailRead').hidden, 'with no line about reading');
  });

  // ---- a poll whose answer changes nothing leaves the page alone

  const brainChecking = clone(local.get('/app/thinking/api/providers'));
  brainChecking.brain = Object.assign({}, brainChecking.brain, { state: 'checking', headline: 'checking thinking', action: { label: 'check again', refresh: true } });
  const runtimePolling = Object.assign(clone(local.get('/app/thinking/api/local/runtime') || {}), { poll: true, status: 'starting', phase: 'starting' });
  const quietPolls = [
    ['install status', '/app/thinking/#local-setup', { overrides: { 'GET /app/thinking/api/local/bootstrap/status': installing(local) } }, '/app/thinking/api/local/bootstrap/status', 'localCancel'],
    ['local runtime', '/app/thinking/#local-setup', { overrides: { 'GET /app/thinking/api/local/runtime': runtimePolling } }, '/app/thinking/api/local/runtime', 'localRefresh'],
    ['confidential turn-on', '/app/thinking/#confidential-setup', { overrides: { 'GET /app/thinking/api/providers': confidentialTurningOn(local) } }, '/app/thinking/api/providers', 'confidentialLaneOperationLink'],
    ['ChatGPT sign-in', '/app/thinking/#byo-setup', { storage: { 'solstone.thinking.chatgptAttempt': ATTEMPT }, overrides: { 'GET /app/thinking/api/chatgpt/sign-in/attempt-1': { state: 'pending' } } }, '/app/thinking/api/chatgpt/sign-in/attempt-1', 'chatgptFinish'],
    ['brain follow', '/app/thinking/', { overrides: { 'GET /app/thinking/api/providers': brainChecking, 'POST /app/thinking/api/brain/check': { brain: brainChecking.brain } } }, '/app/thinking/api/providers', 'brainCheckAction'],
    ['access', '/app/thinking/', { phase: 'confidential', overrides: { 'GET /app/thinking/api/state': accessAsked(env) } }, '/app/thinking/api/state', 'thinkingRunsTab'],
    ['access, local blocked', '/app/thinking/', { phase: 'confidential', overrides: { 'GET /app/thinking/api/state': Object.assign(accessAsked(env), { local_capability: { overall: 'blocked', reason_code: 'gpu', detail: 'this computer has no GPU local thinking can use.' } }) } }, '/app/thinking/api/state', 'thinkingRunsTab'],
  ];
  for (const [name, address, options, prefix, focusId] of quietPolls) {
    await test(`the ${name} poll, answering what the page already shows, writes nothing and keeps the focused node`, async () => {
      const p = await boot(env, address, options);
      if (name === 'brain follow') {
        p.press(p.byId('brainCheckAction'));
        await settle();
      }
      // Each poll's first answer can still differ from the first read; the
      // ones after it say the same thing.
      await run(p, 3000);
      const control = p.byId(focusId);
      control.focus();
      assert.ok(focusOn(p) === `${control.tagName}#${focusId}`, `${name}: focus is on ${focusId} (${focusOn(p)})`);
      const asked = p.reads(prefix).length;
      const before = p.mutations();
      await run(p, 4500);
      assert.ok(p.reads(prefix).length > asked, `${name}: the poll read again`);
      assert.ok(p.mutations() === before, `${name}: a poll that changes nothing writes nothing (${p.mutations() - before} writes)`);
      assert.ok(p.doc.activeElement === control, `${name}: the same node keeps focus (${focusOn(p)})`);
    });
  }

  // What the journal says of a subscription, and the link that shows once its
  // access has ended.
  const accessSays = (state, checking = false) => Object.assign(accessAsked(env, state).access, { checking });
  const accessPage = async (says, overrides = {}) => {
    const p = await boot(env, '/app/thinking/#confidential-setup', { phase: 'confidential', overrides: Object.assign({
      'GET /app/thinking/api/state': () => Object.assign(accessAsked(env), { access: says() }),
    }, overrides) });
    return {
      p,
      linked: () => !p.byId('confidentialLaneOperationLink').hidden && p.byId('confidentialLaneOperationLink').href.includes('confidential-processing'),
      reads: () => p.reads('/app/thinking/api/state').length,
      back: async () => {
        p.hide(true);
        p.hide(false);
        await run(p, 1500, 100);
      },
    };
  };

  await test('a renewed subscription shows on a return to the page, also after a check that failed', async () => {
    let now = accessSays('ended');
    const { p, linked, reads, back } = await accessPage(() => clone(now));
    await run(p, 20000);
    assert.strictEqual(reads(), 1, 'an answer that is in is not asked for again');
    assert.ok(linked(), 'the purchase link shows');
    now = accessSays('ended', true);
    await back();
    assert.ok(linked(), 'it stays while the journal asks');
    now = accessSays('unknown');
    await run(p, 10000);
    assert.ok(!linked(), 'nothing is claimed after a check that failed');
    now = accessSays('ended');
    await back();
    assert.ok(linked(), 'the next return asks again');
    now = accessSays('active');
    await back();
    assert.ok(!linked(), 'the link goes once the journal knows');
  });

  await test('a subscription is read when confidential processing starts thinking here, wherever that was done', async () => {
    const on = clone(env.answers('confidential').get('/app/thinking/api/providers'));
    const off = clone(local.get('/app/thinking/api/providers'));
    for (const [then, name] of [['active', 'ended, then renewed'], ['ended', 'not known here before']]) {
      let thinks = then === 'active' ? on : off;
      let now = accessSays(then === 'active' ? 'ended' : 'active');
      const p = await boot(env, '/app/thinking/', { phase: 'confidential', overrides: {
        'GET /app/thinking/api/providers': () => clone(thinks),
        'GET /app/thinking/api/state': () => {
          const answer = Object.assign(accessAsked(env), { providers: clone(thinks), access: clone(now) });
          if (thinks === off) delete answer.access;
          return answer;
        },
      } });
      const card = () => p.byId('confidentialLaneDescription').textContent;
      const says = [];
      says.push(card());
      if (then === 'active') {
        // This page sees it stop, and somewhere else it starts again.
        thinks = off;
        p.hide(true);
        p.hide(false);
        await run(p, 1500, 100);
      }
      p.hide(true);
      thinks = on;
      now = accessSays(then);
      p.hide(false);
      await run(p, 1500, 100);
      says.push(card());
      const plain = await boot(env, '/app/thinking/', { phase: 'confidential', overrides: {
        'GET /app/thinking/api/providers': on,
        'GET /app/thinking/api/state': Object.assign(accessAsked(env), { providers: on, access: accessSays(then) }),
      } });
      await run(plain, 1500, 100);
      assert.strictEqual(says[1], plain.byId('confidentialLaneDescription').textContent, `${name}: the card says what a fresh page says`);
      assert.notStrictEqual(says[0], says[1], `${name}: which is not what it said`);
    }
  });

  await test('a read of the subscription is its own, not one that was out before the owner left', async () => {
    let now = accessSays('ended', true);
    const { p, linked } = await accessPage(() => clone(now));
    p.holds.push((call) => call.url === '/app/thinking/api/state');
    await run(p, 1500);
    const first = p.held().filter((call) => call.url === '/app/thinking/api/state');
    assert.strictEqual(first.length, 1, 'a read is out');
    p.holds.length = 0;
    now = accessSays('active');
    p.hide(true);
    p.hide(false);
    await run(p, 1500, 100);
    assert.ok(!linked(), 'the new read is what shows');
    if (!first[0].settled) first[0].answer(Object.assign(accessAsked(env), { access: accessSays('ended') }));
    await run(p, 1500, 100);
    assert.ok(!linked(), 'and the late one is not drawn');
  });

  await test('following a subscription leaves every other message on the page', async () => {
    let now = accessSays('ended', true);
    const { p, linked, reads } = await accessPage(() => clone(now));
    const messages = ['switchStatus', 'thinkingActiveDetail'].map((id) => p.byId(id));
    messages.forEach((node) => { node.textContent = 'that could not be changed'; });
    const before = reads();
    now = accessSays('active');
    await run(p, 1500);
    assert.ok(reads() > before && !linked(), 'the new answer shows');
    messages.forEach((node) => assert.strictEqual(node.textContent, 'that could not be changed', node.id));
  });

  await test('a press of recheck reads the subscription, also when thinking cannot be checked', async () => {
    let now = accessSays('ended');
    const providers = clone(env.answers('confidential').get('/app/thinking/api/providers'));
    providers.active_lane.confidential_attestation = { state: 'stale' };
    providers.brain.identity = Object.assign({}, providers.brain.identity, { lane: 'spp' });
    const { p, linked } = await accessPage(() => clone(now), {
      'GET /app/thinking/api/providers': providers,
      'GET /app/thinking/api/state': () => Object.assign(accessAsked(env), { providers, access: clone(now) }),
      'POST /app/thinking/api/brain/check': { ok: false, error: 'check_not_started', brain: providers.brain },
    });
    const recheck = p.byId('confidentialRecheck');
    assert.ok(!recheck.hidden && linked(), 'its recheck and the purchase link show');
    now = accessSays('active');
    p.press(recheck);
    await run(p, 1500, 100);
    assert.ok(!linked(), 'the link goes');
  });

  await test('a subscription is not asked about while the page is out of use', async () => {
    const { p, reads } = await accessPage(() => accessSays('unknown', true));
    await run(p, 1500);
    p.hide(true);
    const before = reads();
    await run(p, 60000);
    assert.strictEqual(reads(), before, 'no read while it is hidden');
    p.hide(false);
    await run(p, 1500);
    assert.ok(reads() > before, 'it goes on after the return');
  });

  await test('a poll that changes something draws it, and focus stays on the same control', async () => {
    const one = installing(local);
    const p = await boot(env, '/app/thinking/#local-setup', { overrides: { 'GET /app/thinking/api/local/bootstrap/status': () => one } });
    await run(p, 3000);
    const cancel = p.byId('localCancel');
    cancel.focus();
    const before = p.mutations();
    Object.assign(one, { progress_bytes_received: 2e9, progress_bytes_total: 5e9 });
    await run(p, 3000);
    assert.ok(p.mutations() > before, 'the new progress is drawn');
    assert.ok(p.byId('localSetupMessage').textContent.includes('2.0 GB'), 'the line says so');
    assert.ok(p.doc.activeElement === cancel, `focus stays on cancel (${focusOn(p)})`);
  });

  await test('a redraw keeps an endpoint the owner is typing, and a field nobody has touched shows a new saved value', async () => {
    const turning = confidentialTurningOn(env.answers('byo_endpoint'));
    const p = await boot(env, '/app/thinking/#byo-setup', { phase: 'byo_endpoint', overrides: { 'GET /app/thinking/api/providers': () => turning } });
    p.press(p.byId('byoModeEndpoint'));
    await settle();
    const url = p.byId('localEndpointUrl');
    const model = p.byId('localEndpointModel');
    url.value = 'http://127.0.0.1:9';
    url.focus();
    url.setSelectionRange(3, 5);
    model.value = 'half-typ';
    await run(p, 4500);
    assert.ok(p.reads('/app/thinking/api/providers').length > 1, 'the turn-on poll redrew');
    assert.ok(url.value === 'http://127.0.0.1:9' && model.value === 'half-typ', `typed text stays (${url.value} · ${model.value})`);
    assert.ok(p.doc.activeElement === url && url.selectionStart === 3 && url.selectionEnd === 5, 'focus and caret stay');
    turning.local_override = Object.assign({}, turning.local_override, { endpoint_url: 'http://saved.example/v1', served_model_id: 'saved-model' });
    await run(p, 3000);
    assert.ok(url.value === 'http://127.0.0.1:9' && model.value === 'half-typ', `also when another one is saved (${url.value} · ${model.value})`);
    url.value = 'http://saved.example/v1';
    model.value = 'saved-model';
    turning.local_override = Object.assign({}, turning.local_override, { endpoint_url: 'http://next.example', served_model_id: 'next-model' });
    await run(p, 3000);
    assert.ok(url.value === 'http://next.example' && model.value === 'next-model', `a field that holds the saved one goes with it (${url.value} · ${model.value})`);
  });

  // ---- presses keep focus where the owner is

  // A keyboard press: focus on the control, then its click.
  async function pressFrom(p, id, ms = 2000) {
    const el = typeof id === 'string' ? p.byId(id) : id;
    assert.ok(el && !el.hidden && !el.closest('[hidden]'), `${typeof id === 'string' ? id : el.id} is drawn`);
    el.focus();
    assert.ok(p.doc.activeElement === el, `focus is on ${el.id || el.tagName} before its press (${focusOn(p)})`);
    p.press(el);
    await run(p, ms);
    return el;
  }

  const byoKeys = clone(env.answers('byo_cloud').get('/app/thinking/api/keys'));
  const noKeys = clone(env.answers('none').get('/app/thinking/api/keys'));
  const validOpenai = Object.assign(clone(byoKeys), { api_keys: Object.assign({}, byoKeys.api_keys, { openai: true }), key_validation: { openai: { valid: true, timestamp: '2026-11-14T12:00:00Z' } } });
  const byoProviders = clone(env.answers('byo_cloud').get('/app/thinking/api/providers'));
  const localProviders = clone(local.get('/app/thinking/api/providers'));
  const confProviders = clone(env.answers('confidential').get('/app/thinking/api/providers'));
  const confOff = clone(env.answers('confidential_inactive').get('/app/thinking/api/providers'));
  confOff.active_lane = Object.assign({}, confOff.active_lane, { confidential_provenance_configured: false, confidential_operation: null, confidential_attestation: { state: 'off' } });
  const confStarting = clone(confOff);
  confStarting.active_lane = Object.assign({}, confStarting.active_lane, { confidential_operation: { phase: 'waiting', portal_url: 'https://services.example/consent' } });
  const signedIn = { signed_in: true, email: 'owner@example.com' };
  const models = { models: [{ slug: 'gpt-lab', display_name: 'lab model' }] };

  // A journal whose bundled model isn't installed yet.
  const missingProviders = clone(env.answers('none').get('/app/thinking/api/providers'));
  missingProviders.provider_status = Object.assign({}, missingProviders.provider_status, { local: { generate_ready: false, issues: ['model_missing'], selected: false } });
  const notInstalled = {
    'GET /app/thinking/api/providers': missingProviders,
    'GET /app/thinking/api/local/availability': { available: false, reason_code: 'model_missing', reason: 'the model is not installed' },
  };
  // [row, address, options, steps before the press, the control, expected landing after success, and after failure]
  const rows = [
    ['check this key →', '/app/thinking/#byo-setup', { phase: 'none', overrides: { 'POST /app/thinking/api/keys/check': { valid: true }, 'PUT /app/thinking/api/keys': validOpenai } },
      async (p) => { await pressFrom(p, p.q('[data-byo-provider="openai"]'), 500); p.byId('byoKeyInput').value = 'sk-lab'; }, 'byoSaveKey', 'H3#byoModelHeading',
      { 'POST /app/thinking/api/keys/check': { valid: false, reason_code: 'invalid' } }, 'BUTTON#byoSaveKey'],
    ['clear key', '/app/thinking/#byo-setup', { phase: 'byo_cloud', overrides: { 'PUT /app/thinking/api/keys': noKeys } },
      async (p) => { await pressFrom(p, p.q('[data-byo-provider="openai"]'), 500); await pressFrom(p, 'byoDifferentKey', 500); await pressFrom(p, 'byoClearKey', 200); }, 'byoClearKeyConfirmBtn', 'INPUT#byoKeyInput',
      { 'PUT /app/thinking/api/keys': () => { throw Object.assign(new Error('no'), { status: 500 }); } }, 'BUTTON#byoClearKeyConfirmBtn'],
    ['use this model', '/app/thinking/#byo-setup', { phase: 'byo_cloud', overrides: { 'POST /app/thinking/api/validate-model': { valid: true }, 'PUT /app/thinking/api/providers': byoProviders } },
      async (p) => { await pressFrom(p, p.q('[data-byo-provider="openai"]'), 500); p.byId('byoModelInput').value = 'gpt-lab'; p.doc.dispatch(p.byId('byoModelInput'), { type: 'input' }); }, 'byoModelSave', 'BUTTON#byoLaneStatus',
      { 'POST /app/thinking/api/validate-model': { valid: false, reason_code: 'model_not_found' } }, 'BUTTON#byoModelSave'],
    ['turn on confidential processing', '/app/thinking/#confidential-setup', { phase: 'confidential_inactive', overrides: { 'GET /app/thinking/api/providers': () => (turnedOn ? confStarting : confOff), 'POST /app/thinking/api/confidential/enable': () => { turnedOn = true; return { operation: { phase: 'waiting', portal_url: 'https://services.example/consent' } }; } } },
      () => { turnedOn = false; }, 'confidentialEnable', 'A#confidentialLaneOperationLink',
      { 'POST /app/thinking/api/confidential/enable': () => ({ __status: 500 }) }, 'BUTTON#confidentialEnable'],
    ['turn off confidential processing', '/app/thinking/#confidential-setup', { phase: 'confidential', overrides: { 'POST /app/thinking/api/confidential/disable': { ok: true } } },
      async (p) => { await pressFrom(p, 'confidentialDisable', 200); }, 'confidentialDisableConfirmBtn', 'BUTTON#confidentialLaneStatus',
      { 'POST /app/thinking/api/confidential/disable': () => ({ __status: 500 }) }, 'BUTTON#confidentialDisableConfirmBtn'],
    ['clear endpoint', '/app/thinking/#byo-setup', { phase: 'byo_endpoint', overrides: { 'DELETE /app/thinking/api/local/endpoint': { local_endpoint: {} } } },
      async (p) => { await pressFrom(p, 'byoModeEndpoint', 500); await pressFrom(p, 'localEndpointClear', 200); }, 'localEndpointClearConfirmBtn', 'BUTTON#byoModeEndpoint',
      { 'DELETE /app/thinking/api/local/endpoint': () => ({ __status: 500 }) }, 'BUTTON#localEndpointClearConfirmBtn'],
    ['Continue with ChatGPT', '/app/thinking/#byo-setup', { phase: 'none', overrides: { 'POST /app/thinking/api/chatgpt/sign-in': { attempt_id: 'attempt-1', authorize_url: 'https://auth.example/authorize' }, 'GET /app/thinking/api/chatgpt/sign-in/attempt-1': { state: 'pending' } } },
      null, 'chatgptCardContinue', 'H3#chatgptPendingHeading',
      { 'POST /app/thinking/api/chatgpt/sign-in': () => ({ __status: 500 }) }, 'BUTTON#chatgptCardContinue'],
    ['sign out (ChatGPT)', '/app/thinking/#byo-setup', { phase: 'none', overrides: { 'GET /app/thinking/api/chatgpt/status': () => signedInNow(), 'GET /app/thinking/api/chatgpt/models': models, 'POST /app/thinking/api/chatgpt/sign-out': () => { signedOut = true; return { revoked: true }; } } },
      async (p) => { await pressFrom(p, 'chatgptCardManage', 1000); }, 'chatgptSignOut', 'BUTTON#chatgptCardContinue',
      null, null],
    ['finish signing in', '/app/thinking/#byo-setup', { phase: 'none', storage: { 'solstone.thinking.chatgptAttempt': ATTEMPT }, overrides: { 'GET /app/thinking/api/chatgpt/sign-in/attempt-1': { state: 'pending' }, 'POST /app/thinking/api/chatgpt/sign-in/attempt-1/finish': () => { finished = true; return { reason: 'signed_in' }; }, 'GET /app/thinking/api/chatgpt/status': () => (finished ? signedIn : { signed_in: false }), 'GET /app/thinking/api/chatgpt/models': models } },
      (p) => { p.byId('chatgptRedirectUrl').value = 'http://localhost:1455/auth/callback?code=lab'; }, 'chatgptFinish', 'LEGEND#chatgptModelHeading',
      { 'POST /app/thinking/api/chatgpt/sign-in/attempt-1/finish': { reason: 'refused' } }, 'BUTTON#chatgptFinish'],
    ['install', '/app/thinking/#local-setup', { phase: 'none', overrides: { ...notInstalled, 'POST /app/thinking/api/local/bootstrap': () => { installStatus = installing(local); return installStatus; }, 'GET /app/thinking/api/local/bootstrap/status': () => installStatus } },
      () => { installStatus = Object.assign(clone(local.get('/app/thinking/api/local/bootstrap/status') || {}), { install_state: 'idle' }); }, 'localBootstrap', 'BUTTON#localCancel',
      { 'POST /app/thinking/api/local/bootstrap': () => ({ __status: 500 }) }, 'BUTTON#localBootstrap'],
    ['cancel the install', '/app/thinking/#local-setup', { phase: 'none', overrides: { ...notInstalled, 'POST /app/thinking/api/local/bootstrap/cancel': () => { installStatus = Object.assign(clone(installStatus), { install_state: 'idle' }); return installStatus; }, 'GET /app/thinking/api/local/bootstrap/status': () => installStatus } },
      () => { installStatus = Object.assign(installing(local), { attempt_id: 'attempt-9' }); }, 'localCancel', 'BUTTON#localBootstrap',
      null, null],
  ];
  let signedOut = false;
  let turnedOn = false;
  let finished = false;
  let disabled = false;
  let installStatus = null;
  function signedInNow() { return signedOut ? { signed_in: false } : signedIn; }

  for (const [row, address, options, before, control, landing, failing, failLanding] of rows) {
    for (const outcome of failing ? ['success', 'failure'] : ['success']) {
      await test(`${row}: after ${outcome === 'success' ? 'it answers' : 'it fails'}, focus is on ${outcome === 'success' ? landing : failLanding}, never the page`, async () => {
        const overrides = Object.assign({}, options.overrides, outcome === 'failure' ? failing : {});
        for (const [key, value] of Object.entries(overrides)) {
          if (typeof value === 'function') {
            const fn = value;
            // The page keeps what it is given, so each answer is its own copy.
            overrides[key] = (...args) => {
              const answer = fn(...args);
              return answer === undefined ? undefined : clone(answer);
            };
          }
        }
        signedOut = false;
        turnedOn = false;
        finished = false;
        // A step that takes no page sets the journal's state before the load.
        if (before && before.length === 0) await before();
        const p = await boot(env, address, Object.assign({}, options, { overrides }));
        // A failure answer is marked by `__status`.
        p.statuses.push([(call) => call.method !== 'GET' && Object.keys(failing || {}).includes(`${call.method} ${call.url.split('?')[0]}`) && outcome === 'failure', 500]);
        if (before && before.length > 0) await before(p);
        await pressFrom(p, control, 4000);
        const expected = outcome === 'success' ? landing : failLanding;
        assert.ok(focusOn(p) === expected, `${row} (${outcome}): focus on ${expected}, not ${focusOn(p)}`);
        assert.ok(p.byId(control).getAttribute('aria-busy') === null, `${row} (${outcome}): not busy once answered`);
      });
    }
  }

  await test('switch: focus goes to the new lane\'s control', async () => {
    const ready = clone(localProviders);
    ready.provider_status = Object.assign({}, ready.provider_status, { local: { generate_ready: true, issues: [], selected: false } });
    const byo = Object.assign(clone(byoProviders), { provider_status: Object.assign({}, byoProviders.provider_status, { local: { generate_ready: true, issues: [], selected: false } }), local_override: { enabled: false } });
    let current = byo;
    const p = await boot(env, '/app/thinking/#local-setup', { phase: 'byo_cloud', overrides: {
      'GET /app/thinking/api/providers': () => current,
      'GET /app/thinking/api/local/availability': { available: true, reason_code: 'ready' },
      'GET /app/thinking/api/local/bootstrap/status': Object.assign(clone(local.get('/app/thinking/api/local/bootstrap/status') || {}), { install_state: 'installed' }),
      'PUT /app/thinking/api/providers': () => { current = ready; return ready; },
    } });
    await pressFrom(p, 'localActivate', 500);
    assert.ok(shownSections(p).includes('lane-switch'), `the switch is asked (${shownSections(p)})`);
    await pressFrom(p, 'switchConfirmPrimary', 3000);
    assert.ok(focusOn(p) === 'BUTTON#localLaneStatus', `focus on the local lane's control (${focusOn(p)})`);
  });

  await test('turn on local: focus goes to the nearest control left, not the status line', async () => {
    const ready = clone(localProviders);
    ready.active_lane = Object.assign({}, ready.active_lane, { lane: 'none' });
    ready.provider_status = Object.assign({}, ready.provider_status, { local: { generate_ready: true, issues: [], selected: false } });
    const on = clone(localProviders);
    on.active_lane = Object.assign({}, on.active_lane, { lane: 'local' });
    on.provider_status = Object.assign({}, on.provider_status, { local: { generate_ready: true, issues: [], selected: true } });
    const runtimeReady = Object.assign(clone(local.get('/app/thinking/api/local/runtime') || {}), { status: 'ok', phase: 'ready', poll: false });
    on.local_runtime = runtimeReady;
    let current = ready;
    const p = await boot(env, '/app/thinking/#local-setup', { overrides: {
      'GET /app/thinking/api/local/runtime': () => (current === on ? runtimeReady : Object.assign(clone(runtimeReady), { phase: 'stopped', status: 'stopped' })),
      'GET /app/thinking/api/providers': () => current,
      'GET /app/thinking/api/local/availability': { available: true, reason_code: 'ready' },
      'GET /app/thinking/api/local/bootstrap/status': Object.assign(clone(local.get('/app/thinking/api/local/bootstrap/status') || {}), { install_state: 'installed' }),
      'PUT /app/thinking/api/providers': () => { current = on; return on; },
    } });
    await pressFrom(p, 'localActivate', 3000);
    assert.ok(p.byId('localActivate').hidden, 'turn on local is gone');
    assert.ok(focusOn(p) === 'BUTTON#localRefresh', `focus on "check again" (${focusOn(p)})`);
  });

  await test('a press held open keeps focus on its control: busy, drawn, not turned off, and a second press sends nothing', async () => {
    const held = [
      ['localBootstrap', '/app/thinking/#local-setup', { phase: 'none', overrides: notInstalled }, '/app/thinking/api/local/bootstrap', null],
      ['confidentialDisableConfirmBtn', '/app/thinking/#confidential-setup', { phase: 'confidential' }, '/app/thinking/api/confidential/disable', 'confidentialDisable'],
      ['confidentialEnable', '/app/thinking/#confidential-setup', { phase: 'confidential_inactive', overrides: { 'GET /app/thinking/api/providers': confOff } }, '/app/thinking/api/confidential/enable', null],
    ];
    for (const [id, address, options, write, opener] of held) {
      const p = await boot(env, address, options);
      if (opener) await pressFrom(p, opener, 200);
      p.holds.push((call) => call.method !== 'GET' && call.url.startsWith(write));
      const el = await pressFrom(p, id, 1000);
      assert.ok(p.doc.activeElement === el, `${id}: focus stays while its write is out (${focusOn(p)})`);
      assert.ok(el.getAttribute('aria-busy') === 'true' && el.getAttribute('aria-disabled') === 'true' && el.disabled === false, `${id}: busy, not turned off`);
      p.press(el);
      await settle();
      assert.ok(p.writes().filter((c) => c.url.startsWith(write)).length === 1, `${id}: a second press sends nothing`);
    }
  });

  await test('save endpoint: busy through its check, the clears unusable meanwhile, and a read lands on the lane', async () => {
    const p = await boot(env, '/app/thinking/#byo-setup', { phase: 'byo_endpoint', overrides: {
      'POST /app/thinking/api/local/endpoint': { local_endpoint: { endpoint_url: 'http://127.0.0.1:8080/v1', served_model_id: 'lab' } },
    } });
    await pressFrom(p, 'byoModeEndpoint', 500);
    p.holds.push((call) => call.url.startsWith('/app/thinking/api/local/endpoint/check'));
    const save = await pressFrom(p, 'localEndpointSave', 1500);
    assert.ok(p.doc.activeElement === save && save.getAttribute('aria-busy') === 'true' && !save.disabled, `save keeps focus, busy (${focusOn(p)})`);
    const clear = p.byId('localEndpointClear');
    assert.ok(clear.getAttribute('aria-disabled') === 'true' && clear.getAttribute('aria-busy') === null && !clear.disabled, 'clear is unusable, not busy, not off');
    p.press(clear);
    await settle();
    assert.ok(!p.writes().some((c) => c.method === 'DELETE'), 'a press on clear does nothing meanwhile');
    answerHeld(p, (call) => call.url.startsWith('/app/thinking/api/local/endpoint/check'), { image_check: { status: 'read' } });
    p.holds.length = 0;
    await run(p, 2000);
    assert.ok(shownSections(p).includes('main'), 'the form closes back to the lanes');
    assert.ok(focusOn(p) === 'BUTTON#byoLaneStatus', `focus on the lane's control (${focusOn(p)})`);
    assert.ok(clear.getAttribute('aria-disabled') === null, 'clear is usable again');
  });

  await test('the audio toggle stays drawn and busy with the owner\'s choice while its write is out, and keeps focus', async () => {
    const p = await boot(env, '/app/thinking/#confidential-setup', { phase: 'confidential' });
    const toggle = p.byId('confidentialAudioToggle');
    assert.ok(!p.byId('confidentialAudioRow').hidden, 'the row is drawn');
    const was = toggle.checked;
    p.holds.push((call) => call.url.startsWith('/app/settings/api/config'));
    toggle.focus();
    toggle.checked = !was;
    p.doc.dispatch(toggle, { type: 'change' });
    await settle();
    assert.ok(!p.byId('confidentialAudioRow').hidden && p.doc.activeElement === toggle, `drawn, with focus (${focusOn(p)})`);
    assert.ok(toggle.checked === !was && toggle.getAttribute('aria-busy') === 'true' && !toggle.disabled, 'the owner\'s choice, busy, not off');
    assert.ok(p.byId('confidentialAudioDescription').textContent === '' && p.byId('confidentialTrustEgress').textContent === '', 'nothing says where audio goes meanwhile');
    answerHeld(p, (call) => call.url.startsWith('/app/settings/api/config'), {});
    p.holds.length = 0;
    await run(p, 1500);
    assert.ok(p.doc.activeElement === toggle && toggle.getAttribute('aria-busy') === null, `the same toggle, answered (${focusOn(p)})`);
  });

  await test('a press whose work throws still applies its kept hide, and one that ends after thinking has gone touches nothing', async () => {
    const p = await boot(env, '/app/thinking/#confidential-setup', { phase: 'confidential', overrides: { 'POST /app/thinking/api/confidential/disable': { ok: true } } });
    // The re-read after the write fails: the press throws, the turn-off still hid.
    let reads = 0;
    p.statuses.push([(call) => isProviders(call) && (reads += 1) > 0 && p.writes().length > 0, 500]);
    p.holds.push((call) => call.url.startsWith('/app/thinking/api/confidential/disable'));
    await pressFrom(p, 'confidentialDisable', 200);
    const off = await pressFrom(p, 'confidentialDisableConfirmBtn', 500);
    const confOffNow = clone(confOff);
    p.env.lateProviders = confOffNow;
    answerHeld(p, (call) => call.url.startsWith('/app/thinking/api/confidential/disable'), { ok: true });
    p.holds.length = 0;
    await run(p, 2000);
    assert.ok(off.getAttribute('aria-busy') === null, 'not busy after the throw');
    assert.ok(focusOn(p) !== 'BODY', `focus is not on the page (${focusOn(p)})`);
    // Gone before its answer: nothing drawn, no focus moved.
    const q = await boot(env, '/app/thinking/#confidential-setup', { phase: 'confidential', overrides: { 'POST /app/thinking/api/confidential/disable': { ok: true } } });
    q.holds.push((call) => call.url.startsWith('/app/thinking/api/confidential/disable'));
    await pressFrom(q, 'confidentialDisable', 200);
    const gone = await pressFrom(q, 'confidentialDisableConfirmBtn', 500);
    q.leave();
    await drain(q);
    const drawn = q.mutations();
    answerHeld(q, (call) => call.url.startsWith('/app/thinking/api/confidential/disable'), { ok: true });
    await run(q, 3000);
    assert.ok(q.mutations() === drawn, 'nothing is drawn after thinking has gone');
    assert.ok(gone.getAttribute('aria-busy') === 'true', 'the gone markup is left as it was');
  });

  await test('focus outside thinking is left alone, through a poll and through a press\'s draw', async () => {
    const one = Object.assign(installing(local), { attempt_id: 'attempt-9' });
    const p = await boot(env, '/app/thinking/#local-setup', { overrides: { 'GET /app/thinking/api/local/bootstrap/status': () => one, 'POST /app/thinking/api/local/bootstrap/cancel': () => Object.assign(one, { install_state: 'idle' }) } });
    await run(p, 3000);
    const rail = p.q('#app-rail a');
    p.press(p.byId('localCancel'));
    rail.focus();
    await run(p, 3000);
    assert.ok(p.byId('localCancel').hidden, 'cancel went');
    assert.ok(p.doc.activeElement === rail, `the rail keeps focus (${focusOn(p)})`);
  });

  await test('a built part someone else wrote into is built again, even with the same values', async () => {
    const p = await boot(env, '/app/thinking/#byo-setup', { phase: 'none', overrides: { 'GET /app/thinking/api/chatgpt/status': signedIn, 'GET /app/thinking/api/chatgpt/models': models } });
    await pressFrom(p, 'chatgptCardManage', 1000);
    const choices = p.byId('chatgptModelChoices');
    assert.ok(choices.querySelectorAll('input').length === 1, 'the model is drawn');
    // Something else writes into it, leaving as many nodes as it had.
    choices.replaceChildren(p.doc.createElement('span'));
    // Coming back to the tab re-reads and draws the page again.
    p.hide(true);
    p.hide(false);
    await run(p, 1500);
    assert.ok(choices.querySelectorAll('input').length === 1, 'drawn again after something else emptied it');
  });

  await test('a press keeps its own control drawn while its reads are still out, then moves focus once', async () => {
    const p = await boot(env, '/app/thinking/#confidential-setup', { phase: 'confidential', overrides: {
      'POST /app/thinking/api/confidential/disable': { ok: true },
      'GET /app/thinking/api/providers': () => (disabled ? confOff : confProviders),
      // Following access reads the whole state; it says the same.
      'GET /app/thinking/api/state': () => Object.assign(accessAsked(env), { providers: disabled ? confOff : confProviders }),
    } });
    disabled = false;
    p.holds.push((call) => call.url.startsWith('/app/thinking/api/keys'));
    await pressFrom(p, 'confidentialDisable', 200);
    const off = await pressFrom(p, 'confidentialDisableConfirmBtn', 0);
    disabled = true;
    await run(p, 1500);
    assert.ok(p.reads('/app/thinking/api/providers').length > 0 && p.held().some((c) => c.url.startsWith('/app/thinking/api/keys')), 'the providers read answered; the keys read is out');
    assert.ok(!off.hidden && p.doc.activeElement === off && off.getAttribute('aria-busy') === 'true', `still drawn, busy, with focus (${focusOn(p)})`);
    answerHeld(p, (c) => c.url.startsWith('/app/thinking/api/keys'), clone(byoKeys));
    p.holds.length = 0;
    await run(p, 1500);
    assert.ok(focusOn(p) === 'BUTTON#confidentialLaneStatus', `then the lane's control (${focusOn(p)})`);
    assert.ok(!p.byId('confidentialOffReceipt').hidden, 'confidential off receipt banner renders on main');
    assert.ok(p.byId('confidentialOffPortalLink').href.includes('services.solstone.app/confidential-processing'), 'receipt links to services portal');
  });

  await test('a turn-on that answers after thinking has gone leaves its gone control as it was', async () => {
    const q = await boot(env, '/app/thinking/#confidential-setup', { phase: 'confidential_inactive', overrides: { 'GET /app/thinking/api/providers': confOff } });
    q.holds.push((call) => call.url.startsWith('/app/thinking/api/confidential/enable'));
    const on = await pressFrom(q, 'confidentialEnable', 500);
    q.leave();
    await drain(q);
    answerHeld(q, (call) => call.url.startsWith('/app/thinking/api/confidential/enable'), { operation: { phase: 'waiting', portal_url: 'https://services.example/consent' } });
    await run(q, 3000);
    assert.ok(on.getAttribute('aria-busy') === 'true' && !on.hidden, 'the gone markup is not touched');
    assert.ok(q.opened.length === 0, 'and no window opens');
  });

  await test('a control that goes takes focus to the nearest control in its own row before anything else in the part', async () => {
    let cancelled = false;
    let status = Object.assign(installing(local), { attempt_id: 'attempt-9' });
    const p = await boot(env, '/app/thinking/#local-setup', { phase: 'none', overrides: {
      'GET /app/thinking/api/providers': missingProviders,
      // A computer the install can't finish on: once stopped, nothing is offered but "check again" and the links.
      'GET /app/thinking/api/local/availability': { available: false, reason_code: 'gpu_unavailable', reason: 'no GPU' },
      'GET /app/thinking/api/local/bootstrap/status': () => status,
      'POST /app/thinking/api/local/bootstrap/cancel': () => { cancelled = true; status = Object.assign(clone(status), { install_state: 'idle' }); return status; },
    } });
    await run(p, 2000);
    await pressFrom(p, 'localCancel', 4000);
    assert.ok(p.byId('localBootstrap').hidden && p.byId('localCancel').hidden, 'neither install nor cancel is offered now');
    assert.ok(p.qa('#localSetupLinks a, #localSetupLinks button').length > 0, 'the part has links after the row');
    assert.ok(focusOn(p) === 'BUTTON#localRefresh', `focus on "check again", in cancel's own row (${focusOn(p)})`);
  });

  // ---- moves inside thinking: a lane's control, and back to the lanes

  for (const [name, phase, control, section, heading] of [
    ['local', 'bundled_local', 'localLaneStatus', 'local-setup', 'H2#localSetupHeading'],
    ['confidential', 'confidential', 'confidentialLaneStatus', 'confidential-setup', 'H2#confidentialSetupHeading'],
    ['confidential ("how it works")', 'confidential', 'confidentialLaneMore', 'confidential-setup', 'H2#confidentialSetupHeading'],
    ['your own model', 'byo_cloud', 'byoLaneStatus', 'byo-setup', 'H2#byoSetupTitle'],
  ]) {
    await test(`opening the ${name} lane lands on its heading, and its back link on the lane's control`, async () => {
      const p = await boot(env, '/app/thinking/', { phase });
      await pressFrom(p, control, 1500);
      assert.ok(shownSections(p).includes(section), `${section} is shown (${shownSections(p)})`);
      assert.ok(focusOn(p) === heading, `${name}: on its heading (${focusOn(p)})`);
      const back = section === 'byo-setup' ? p.byId('byoBackLink') : p.q(`section[data-view="${section}"] .backlink`);
      await pressFrom(p, back, 1500);
      // From a provider's step, "‹" goes to the providers first.
      if (section === 'byo-setup' && !shownSections(p).includes('main')) await pressFrom(p, back, 1500);
      assert.ok(shownSections(p).includes('main'), 'back on the lanes');
      const laneControl = control === 'confidentialLaneMore' ? 'confidentialLaneStatus' : control;
      assert.ok(focusOn(p) === `BUTTON#${laneControl}`, `${name}: back on the lane's control (${focusOn(p)})`);
    });
  }

  await test('the lane switch\'s back link and "keep" land on the lane that asked', async () => {
    const byo = Object.assign(clone(byoProviders), { provider_status: Object.assign({}, byoProviders.provider_status, { local: { generate_ready: true, issues: [], selected: false } }), local_override: { enabled: false } });
    for (const leave of ['back link', 'keep']) {
      const p = await boot(env, '/app/thinking/#local-setup', { phase: 'byo_cloud', overrides: {
        'GET /app/thinking/api/providers': byo,
        'GET /app/thinking/api/local/availability': { available: true, reason_code: 'ready' },
        'GET /app/thinking/api/local/bootstrap/status': Object.assign(clone(local.get('/app/thinking/api/local/bootstrap/status') || {}), { install_state: 'installed' }),
      } });
      await pressFrom(p, 'localActivate', 500);
      assert.ok(focusOn(p) === 'H2#switchHeading', `the switch's heading (${focusOn(p)})`);
      await pressFrom(p, leave === 'keep' ? p.byId('switchCancel') : p.q('section[data-view="lane-switch"] .backlink'), 1500);
      assert.ok(focusOn(p) === 'BUTTON#localLaneStatus', `${leave}: the local lane's control (${focusOn(p)})`);
    }
  });

  // ---- a pick from the local model select, and a phone's late blur
  //
  // A phone fires change with the select still focused, then some 865 ms
  // later takes focus to the page (blur and focusout) with no input between.

  const PHONE_BLUR_MS = 865;
  const twoModels = [
    { name: 'local/qwen3.5-4b', label: 'small', min_ram_gb: 8, size_bytes: 1 },
    { name: 'local/other-8b', label: 'larger', min_ram_gb: 16, size_bytes: 2 },
  ];
  // The reads a pick starts again: availability, providers, the install and the runtime.
  const PICK_READS = ['/app/thinking/api/local/availability', '/app/thinking/api/providers', '/app/thinking/api/local/bootstrap/status', '/app/thinking/api/local/runtime'];
  const isPickRead = (call) => call.method === 'GET' && PICK_READS.some((prefix) => call.url === prefix || call.url.startsWith(`${prefix}?`));
  async function modelPage() {
    const p = await boot(env, '/app/thinking/#local-setup', { overrides: {
      'GET /app/thinking/api/local/models': twoModels,
      'GET /app/thinking/api/local/availability': { available: true, reason_code: 'ready' },
      'GET /app/thinking/api/local/bootstrap/status': Object.assign(clone(local.get('/app/thinking/api/local/bootstrap/status') || {}), { install_state: 'installed' }),
    } });
    await run(p, 1000);
    const select = p.byId('localModelSelect');
    assert.ok(select && select.checkVisibility() && select.options.length === 2, 'the model select is shown with both models');
    return p;
  }
  function pickModel(p, select) {
    select.focus();
    select.value = twoModels[1].name;
    p.doc.dispatch(select, { type: 'change' });
  }
  function phoneBlur(p, select) {
    select.blur();
    p.doc.dispatch(select, { type: 'blur' });
    p.doc.dispatch(select, { type: 'focusout' });
  }

  await test("the local model: a phone's late blur after a pick lands back on the same select a task later", async () => {
    const p = await modelPage();
    const select = p.byId('localModelSelect');
    pickModel(p, select);
    await settle();
    assert.ok(p.calls.filter(isPickRead).every((call) => call.settled), 'the reads are in before the blur');
    p.clock.advance(PHONE_BLUR_MS);
    await settle();
    assert.ok(p.doc.activeElement === select, `still on the select before the blur (${focusOn(p)})`);
    phoneBlur(p, select);
    assert.ok(p.doc.activeElement === p.doc.body, 'the blur takes focus to the page');
    p.clock.advance(0);
    await settle();
    assert.ok(p.doc.activeElement === select, `focus is back on the same select (${focusOn(p)})`);
    assert.ok(p.byId('localModelSelect') === select, 'the select is the one picked from');
  });

  await test('the local model: reads that answer after the landing redraw, and focus stays on the same select', async () => {
    const p = await modelPage();
    const select = p.byId('localModelSelect');
    const from = p.calls.length;
    p.holds.push(isPickRead);
    pickModel(p, select);
    await settle();
    p.clock.advance(PHONE_BLUR_MS);
    phoneBlur(p, select);
    p.clock.advance(0);
    await settle();
    assert.ok(p.doc.activeElement === select, `landed before the reads are in (${focusOn(p)})`);
    const out = p.calls.slice(from).filter((call) => isPickRead(call) && !call.settled);
    assert.ok(out.length === PICK_READS.length, `the pick's reads are out (${out.map((c) => c.url).join(' ')})`);
    p.holds.length = 0;
    const answers = journal(env.answers('bundled_local'), {
      'GET /app/thinking/api/local/availability': { available: true, reason_code: 'ready' },
      'GET /app/thinking/api/local/bootstrap/status': Object.assign(clone(local.get('/app/thinking/api/local/bootstrap/status') || {}), { install_state: 'installed' }),
    });
    out.forEach((call) => call.answer(answers(call.url, { method: 'GET' })));
    await settle();
    assert.ok(p.byId('localModelSelect') === select, 'the redraw keeps the select');
    assert.ok(p.doc.activeElement === select, `focus stays on the same select (${focusOn(p)})`);
  });

  await test('the local model: a pick with no late blur leaves focus alone, and the wait leaves nothing behind', async () => {
    const p = await modelPage();
    const select = p.byId('localModelSelect');
    select.focus();
    const before = [p.doc.listenerCount(), select.listenerCount(), p.clock.live()];
    pickModel(p, select);
    await settle();
    p.clock.advance(2000);
    await settle();
    assert.ok(p.doc.activeElement === select, `focus stays on the select (${focusOn(p)})`);
    assert.deepStrictEqual([p.doc.listenerCount(), select.listenerCount(), p.clock.live()], before, 'no listener or timer of the wait is left');
    phoneBlur(p, select);
    p.clock.advance(0);
    await settle();
    assert.ok(p.doc.activeElement === p.doc.body, `a later blur is left alone (${focusOn(p)})`);
  });

  await test("the local model: a pick reads its four once, and the late blur and its landing read nothing", async () => {
    const p = await modelPage();
    const select = p.byId('localModelSelect');
    const from = p.calls.length;
    pickModel(p, select);
    await settle();
    const picked = p.calls.slice(from).filter((call) => call.method === 'GET');
    assert.ok(picked.length === PICK_READS.length && PICK_READS.every((prefix) => picked.filter(isPickRead).some((c) => c.url.split('?')[0] === prefix)),
      `one of each read for the pick (${picked.map((c) => c.url).join(' ')})`);
    assert.ok(picked.some((c) => c.url === `/app/thinking/api/local/availability?model=${encodeURIComponent(twoModels[1].name)}`), 'availability asks after the picked model');
    const afterPick = p.calls.length;
    p.clock.advance(PHONE_BLUR_MS);
    phoneBlur(p, select);
    p.clock.advance(0);
    await settle();
    assert.ok(p.calls.length === afterPick, `nothing more is read (${p.calls.slice(afterPick).map((c) => c.url).join(' ')})`);
  });

  await test('confidential turn-off fallback distinguishes custom local endpoint from bundled local model', async () => {
    const epConf = clone(env.answers('confidential').get('/app/thinking/api/providers'));
    epConf.confidential_fallback = { prior_provider: 'local', prior_local_endpoint_set: true, local_speech_available: true };
    const p = await boot(env, '/app/thinking/#confidential-setup', { phase: 'confidential', overrides: { 'GET /app/thinking/api/providers': epConf } });
    await pressFrom(p, 'confidentialDisable', 200);
    assert.ok(!p.byId('confidentialDisableConfirm').hidden, 'disable confirm opens');
    assert.strictEqual(
      p.byId('confidentialDisableConfirmBody').textContent,
      p.context.window.JournalI18n.render('journal.window.thinking.confidential.off.body.endpoint.local.speech'),
      'custom endpoint fallback body renders',
    );
    assert.strictEqual(
      p.byId('confidentialDisableConfirmBtn').textContent,
      p.context.window.JournalI18n.render('journal.window.thinking.confidential.off.confirm.action.endpoint'),
      'custom endpoint fallback action renders',
    );
  });

  await test('chatgpt unlink confirm scopes body by active lane and sign-in state', async () => {
    const inactiveProviders = clone(localProviders);
    const signedInStatus = { signed_in: true, connected: true, account_email: 'owner@example.com', plan: 'plus', models: [{ id: 'gpt-5', label: 'GPT-5' }] };
    const p = await boot(env, '/app/thinking/#byo-setup', { phase: 'bundled_local', overrides: {
      'GET /app/thinking/api/providers': inactiveProviders,
      'GET /app/thinking/api/chatgpt/status': signedInStatus,
      'GET /app/thinking/api/chatgpt/models': { models: signedInStatus.models },
    } });
    await pressFrom(p, 'chatgptCardManage', 200);
    await pressFrom(p, 'chatgptPanelStartOver', 200);
    assert.ok(!p.byId('chatgptPanelUnlinkConfirm').hidden, 'panel unlink confirm opens');
    assert.strictEqual(p.byId('chatgptPanelTraining').querySelector('a').href, 'https://chatgpt.com/settings/data-controls', 'model step links ChatGPT data controls');
    assert.strictEqual(
      p.byId('chatgptPanelUnlinkBody').textContent,
      p.context.window.JournalI18n.render('journal.window.thinking.chatgpt.unlink.confirm.body.inactive'),
      'inactive chatgpt unlink omits pause-thinking wording',
    );
  });

  await test('lane cards show 2-row resource facts, byo ChatGPT quick-start + visibility reminder, and keyboard gating', async () => {
    const p = await boot(env, '/app/thinking/', {
      phase: 'none',
      overrides: {
        'GET /app/thinking/api/chatgpt/status': { signed_in: false },
        'GET /app/thinking/api/schedule': {
          mode: 'deferred',
          gate: { time_window: { enabled: true, start: '02:00', end: '06:00' }, display_powersave: { enabled: false } },
          unload_when_idle: true,
          pause_on_battery: false,
          host: { os: 'macos', has_battery: true, on_battery: false, display_powersave_supported: true, is_laptop_mac: true },
          status: { allowed_now: false, gate_open: false, no_active_condition: false, in_dark_wake: false, paused_on_battery: false, drain_state: 'deferred' },
          awake_note: 'stay awake note',
        },
        'POST /app/thinking/api/chatgpt/sign-in': { attempt_id: 'att-lane', authorize_url: 'https://auth.openai.com/authorize?x=1' },
        'GET /app/thinking/api/chatgpt/sign-in/att-lane': { state: 'pending' },
      },
    });
    assert.ok(p.byId('localLaneFacts').textContent.includes('journal.window.thinking.lane.fact.local.computer'), 'local lane fact slot present');
    assert.strictEqual(p.context.window.JournalI18n.render('journal.window.thinking.lane.fact.local.computer'), 'uses several GB of memory while active · speech stays local');
    assert.ok(p.byId('confidentialLaneFacts').textContent.includes('journal.window.thinking.lane.fact.confidential.computer'), 'confidential lane fact slot present');
    assert.strictEqual(p.context.window.JournalI18n.render('journal.window.thinking.lane.fact.confidential.computer'), 'no local thinking model');
    assert.ok(p.byId('byoLaneFacts').textContent.includes('journal.window.thinking.lane.fact.byo.computer'), 'byo lane fact slot present');
    assert.ok(!p.byId('localLaneScheduleChip').hidden && p.byId('localLaneScheduleChip').textContent.includes('02:00'), 'local schedule chip renders off-hours window');
    assert.ok(!p.byId('byoLaneChatGptQuickstart').hidden, 'byo lane ChatGPT quick-start visible when signed out');
    assert.ok(p.byId('byoLaneChatGptReminder').textContent.length > 0, 'OpenAI visibility reminder shown beside Continue with ChatGPT');
    assert.strictEqual(p.byId('byoLaneChatGptTraining').querySelector('a').href, 'https://chatgpt.com/settings/data-controls', 'lane quick-start links ChatGPT data controls');
    // Keyboard Enter on nested Continue with ChatGPT must not trigger parent #lane-byo openLane.
    p.doc.dispatch(p.byId('byoLaneChatGptContinue'), { type: 'keydown', key: 'Enter' });
    await settle();
    assert.ok(!p.q('[data-view="main"]').hidden, 'keydown on nested button does not hijack parent card');
    // Clicking Continue with ChatGPT opens byo-setup and launches sign-in.
    await pressFrom(p, 'byoLaneChatGptContinue', 200);
    assert.ok(p.calls.some((c) => c.method === 'POST' && c.url === '/app/thinking/api/chatgpt/sign-in'), 'quick-start launches ChatGPT sign-in');
    assert.strictEqual(p.byId('chatgptCardTraining').querySelector('a').href, 'https://chatgpt.com/settings/data-controls', 'ChatGPT card links its data controls');
  });

  await test('local setup schedule card validates equal times, hides battery on desktop, and saves via PUT /app/settings/api/config', async () => {
    let savedBody = null;
    const schedulePayload = {
      mode: 'deferred',
      gate: { time_window: { enabled: true, start: '02:00', end: '06:00' }, display_powersave: { enabled: false } },
      unload_when_idle: true,
      pause_on_battery: false,
      host: { os: 'windows', has_battery: false, on_battery: false, display_powersave_supported: false, is_laptop_mac: false },
      status: { allowed_now: false, gate_open: false, no_active_condition: false, in_dark_wake: false, paused_on_battery: false, drain_state: 'deferred' },
      awake_note: 'stay awake note',
    };
    const standbyRuntime = Object.assign(clone(local.get('/app/thinking/api/local/runtime') || {}), {
      status: 'standby',
      phase: 'not-desired',
      reason_code: 'deferred-window-closed',
      poll: false,
      can_retry: false,
    });
    const standbyProviders = clone(local.get('/app/thinking/api/providers'));
    standbyProviders.local_runtime = standbyRuntime;
    standbyProviders.provider_status.local = { configured: true, generate_ready: true, issues: [], selected: true };
    const p = await boot(env, '/app/thinking/#local-setup', {
      phase: 'bundled_local',
      overrides: {
        'GET /app/thinking/api/schedule': () => schedulePayload,
        'GET /app/thinking/api/providers': () => standbyProviders,
        'GET /app/thinking/api/local/availability': { available: true, reason_code: 'ready' },
        'GET /app/thinking/api/local/bootstrap/status': { install_state: 'installed' },
        'GET /app/thinking/api/local/runtime': standbyRuntime,
        'PUT /app/settings/api/config': (_u, opts) => {
          savedBody = JSON.parse(opts.body);
          return { ok: true };
        },
      },
    });
    assert.strictEqual(p.byId('localSetupPill').textContent, 'off-hours', 'standby runtime shows calm off-hours pill');
    assert.ok(!p.byId('localSetupPill').classList.contains('bad'), 'standby runtime is not red/bad');
    assert.ok(p.byId('localRuntimeRetry').hidden, 'standby runtime hides retry button');
    assert.ok(!p.byId('localScheduleCard').hidden, 'schedule card visible on local-setup');
    assert.ok(p.byId('localScheduleBatteryRow').hidden, 'battery row hidden when host has_battery is false');
    assert.ok(p.byId('localScheduleDisplayEnabled').disabled, 'display sleep disabled when unsupported on Windows');
    assert.ok(!p.byId('localScheduleAwakeNote').hidden && p.byId('localScheduleAwakeNote').textContent === 'stay awake note', 'awake note visible');

    // Equal start/end disables save and shows warning.
    p.byId('localScheduleWindowEnd').value = '02:00';
    p.doc.dispatch(p.byId('localScheduleWindowEnd'), { type: 'input' });
    assert.ok(!p.byId('localScheduleSameTimeWarning').hidden, 'equal time warning visible');
    assert.ok(p.byId('localScheduleSave').disabled, 'save disabled on equal times');

    // Valid times re-enable save and PUT section: "processing".
    p.byId('localScheduleWindowEnd').value = '05:30';
    p.doc.dispatch(p.byId('localScheduleWindowEnd'), { type: 'input' });
    assert.ok(p.byId('localScheduleSameTimeWarning').hidden, 'warning clears');
    assert.ok(!p.byId('localScheduleSave').disabled, 'save re-enabled');
    await pressFrom(p, 'localScheduleSave', 200);
    assert.ok(savedBody && savedBody.section === 'processing', 'PUT targets processing section');
    assert.strictEqual(savedBody.data.mode, 'deferred');
    assert.strictEqual(savedBody.data.gate.time_window.end, '05:30');
    assert.strictEqual(savedBody.data.unload_when_idle, true);
  });

  await test('a saved deferred schedule remains editable on an own endpoint without a local model', async () => {
    let saved;
    const p = await boot(env, '/app/thinking/#local-setup', {
      phase: 'byo_endpoint',
      overrides: {
        'GET /app/thinking/api/local/availability': { available: false },
        'GET /app/thinking/api/schedule': {
          mode: 'deferred', gate: {time_window: {enabled: false, start: '02:00', end: '06:00'}},
          host: {display_powersave_supported: false},
        },
        'PUT /app/settings/api/config': (_url, options) => {
          saved = JSON.parse(options.body);
          return {ok: true};
        },
      },
    });
    assert.ok(!p.q('[data-view="local-setup"]').hidden);
    assert.ok(!p.byId('localScheduleCard').hidden);
    const window = p.byId('localScheduleWindowEnabled');
    window.checked = true;
    p.doc.dispatch(window, {type: 'change'});
    await pressFrom(p, 'localScheduleSave', 200);
    assert.strictEqual(saved.section, 'processing');
    assert.strictEqual(saved.data.gate.time_window.enabled, true);
  });

  await test('passive pressure recovery banner renders, dismisses per fingerprint, and opens spare-computer guide without local /app/network link', async () => {
    const baseState = clone(env.answers('bundled_local').get('/app/thinking/api/state'));
    baseState.pressure = {
      kind: 'stt_memory_hold',
      fingerprint: 'stt_memory_hold:2026-11-30T19:00:00Z',
      stt_available_gb: '3.2',
      stt_floor_gb: '4',
      unfinished_24h: 0,
    };
    const p = await boot(env, '/app/thinking/', {
      phase: 'bundled_local',
      overrides: { 'GET /app/thinking/api/state': baseState },
    });
    assert.ok(!p.byId('thinkingPressureBanner').hidden, 'stt memory hold banner visible');
    assert.ok(p.byId('thinkingPressureBody').textContent.includes('3.2 GB'), 'banner shows measured available GB');
    // Secondary action opens spare-computer guide.
    await pressFrom(p, 'thinkingPressureSecondary', 200);
    assert.ok(!p.q('[data-view="spare-computer"]').hidden, 'spare-computer guide view opens');
    const spareLinks = Array.from(p.q('[data-view="spare-computer"]').querySelectorAll('a[href]')).map((a) => a.getAttribute('href'));
    assert.ok(spareLinks.includes('/app/backup/'), 'step 1 links to backup');
    assert.ok(!spareLinks.some((h) => h.includes('/app/network')), 'step 3 has no local /app/network link');
    // Return to main and dismiss banner.
    await pressFrom(p, p.q('[data-view="spare-computer"] .backlink'), 200);
    await pressFrom(p, 'thinkingPressureDismiss', 200);
    assert.ok(p.byId('thinkingPressureBanner').hidden, 'dismiss hides pressure banner for same fingerprint');
  });

  await test('local thinking pressure banner selects distinct catalog copy for gpu-allocation-failed vs unfinished-runs', async () => {
    const gpuState = clone(env.answers('bundled_local').get('/app/thinking/api/state'));
    gpuState.pressure = {
      kind: 'local_thinking_pressure',
      cause: 'gpu-allocation-failed',
      fingerprint: 'local_thinking_pressure:gpu-allocation-failed:0',
      stt_available_gb: null,
      stt_floor_gb: null,
      unfinished_24h: 0,
    };
    const gpuPage = await boot(env, '/app/thinking/', {
      phase: 'bundled_local',
      overrides: { 'GET /app/thinking/api/state': gpuState },
    });
    assert.ok(!gpuPage.byId('thinkingPressureBanner').hidden, 'gpu pressure banner visible');
    assert.strictEqual(
      gpuPage.byId('thinkingPressureBody').textContent,
      gpuPage.context.window.JournalI18n.render('journal.window.thinking.pressure.local.body.gpu'),
      'gpu-allocation-failed renders dedicated gpu pressure catalog key',
    );

    const unfinishedState = clone(env.answers('bundled_local').get('/app/thinking/api/state'));
    unfinishedState.pressure = {
      kind: 'local_thinking_pressure',
      cause: 'unfinished-runs',
      fingerprint: 'local_thinking_pressure:unfinished-runs:3',
      stt_available_gb: null,
      stt_floor_gb: null,
      unfinished_24h: 3,
    };
    const unfinishedPage = await boot(env, '/app/thinking/', {
      phase: 'bundled_local',
      overrides: { 'GET /app/thinking/api/state': unfinishedState },
    });
    assert.ok(!unfinishedPage.byId('thinkingPressureBanner').hidden, 'unfinished-runs pressure banner visible');
    assert.strictEqual(
      unfinishedPage.byId('thinkingPressureBody').textContent,
      unfinishedPage.context.window.JournalI18n.render('journal.window.thinking.pressure.local.body'),
      'unfinished-runs renders standard local pressure catalog key',
    );
    assert.notStrictEqual(
      gpuPage.byId('thinkingPressureBody').textContent,
      unfinishedPage.byId('thinkingPressureBody').textContent,
      'gpu-allocation-failed copy differs from unfinished-runs copy',
    );
  });

  await test('confidential turn-off consumes typed local_speech_state across providers, preserves no-speech negative twin, and triggers zero downloads on GET', async () => {
    const casesMatrix = [
      {
        fallback: {
          prior_provider: 'local',
          prior_local_endpoint_set: false,
          local_speech_available: false,
          local_speech_state: 'will_download_on_first_recording',
          local_speech_language_tag: 'te',
          local_speech_language_autonym: 'తెలుగు',
          local_speech_model_bytes: 660678093,
          local_speech_download_bytes: null,
          local_speech_total_bytes_complete: false,
        },
        bodyKey: 'journal.window.thinking.confidential.off.body.dynamic.local',
        clauseKey: 'journal.window.thinking.confidential.off.speech.clause.will.download.model.only',
        clauseArgs: [['language', 'తెలుగు'], ['model_size', '661 MB']],
        confirmKey: 'journal.window.thinking.confidential.off.confirm.action.local',
      },
      {
        fallback: {
          prior_provider: 'anthropic',
          local_speech_available: false,
          local_speech_state: 'will_download_on_first_recording',
          local_speech_language_tag: 'te',
          local_speech_language_autonym: 'తెలుగు',
          local_speech_model_bytes: 660678093,
          local_speech_download_bytes: 739000000,
          local_speech_total_bytes_complete: true,
        },
        bodyKey: 'journal.window.thinking.confidential.off.body.dynamic.key',
        bodyExtra: [['provider', 'Anthropic']],
        clauseKey: 'journal.window.thinking.confidential.off.speech.clause.will.download.total',
        clauseArgs: [['language', 'తెలుగు'], ['total_size', '739 MB']],
        confirmKey: 'journal.window.thinking.confidential.off.confirm.action.provider',
        confirmArgs: [['provider', 'Anthropic']],
      },
      {
        fallback: {
          prior_provider: 'local',
          prior_local_endpoint_set: false,
          local_speech_available: false,
          local_speech_state: 'will_download_on_first_recording',
          local_speech_language_tag: 'hi',
          local_speech_language_autonym: 'हिन्दी',
          local_speech_model_bytes: 660678093,
          local_speech_download_bytes: 0,
          local_speech_total_bytes_complete: true,
        },
        bodyKey: 'journal.window.thinking.confidential.off.body.dynamic.local',
        clauseKey: 'journal.window.thinking.confidential.off.speech.clause.will.use.installed',
        clauseArgs: [['language', 'हिन्दी']],
        confirmKey: 'journal.window.thinking.confidential.off.confirm.action.local',
      },
      {
        fallback: {
          prior_provider: 'local',
          prior_local_endpoint_set: false,
          local_speech_available: false,
          local_speech_state: 'will_download_on_first_recording',
          local_speech_language_tag: 'hi',
          local_speech_language_autonym: 'हिन्दी',
          local_speech_model_bytes: 660678093,
          local_speech_download_bytes: null,
          local_speech_total_bytes_complete: true,
        },
        bodyKey: 'journal.window.thinking.confidential.off.body.dynamic.local',
        clauseKey: 'journal.window.thinking.confidential.off.speech.clause.will.download.model.only',
        clauseArgs: [['language', 'हिन्दी'], ['model_size', '661 MB']],
        confirmKey: 'journal.window.thinking.confidential.off.confirm.action.local',
      },
      {
        fallback: {
          prior_provider: 'chatgpt',
          local_speech_available: true,
          local_speech_usable_now: true,
          local_speech_predecessor_usable: true,
          local_speech_update_status: 'failed',
          local_speech_state: 'ready',
          local_speech_language_tag: 'te',
          local_speech_language_autonym: 'తెలుగు',
        },
        bodyKey: 'journal.window.thinking.confidential.off.body.dynamic.chatgpt',
        clauseKey: 'journal.window.thinking.confidential.off.speech.clause.ready.predecessor.update.failed',
        clauseArgs: [['language', 'తెలుగు']],
        confirmKey: 'journal.window.thinking.confidential.off.confirm.action.provider',
        confirmArgs: [['provider', 'ChatGPT']],
      },
      {
        fallback: {
          prior_provider: 'local',
          prior_local_endpoint_set: true,
          local_speech_available: false,
          local_speech_state: 'metered_hold',
          local_speech_language_tag: 'te',
          local_speech_language_autonym: 'తెలుగు',
        },
        bodyKey: 'journal.window.thinking.confidential.off.body.dynamic.endpoint',
        clauseKey: 'journal.window.thinking.confidential.off.speech.clause.metered',
        clauseArgs: [['language', 'తెలుగు']],
        confirmKey: 'journal.window.thinking.confidential.off.confirm.action.endpoint',
      },
      {
        fallback: {
          prior_provider: null,
          local_speech_available: false,
          local_speech_state: 'low_disk',
          local_speech_language_tag: 'te',
          local_speech_language_autonym: 'తెలుగు',
        },
        bodyKey: 'journal.window.thinking.confidential.off.body.dynamic.pause',
        clauseKey: 'journal.window.thinking.confidential.off.speech.clause.needs.setup',
        clauseArgs: [['language', 'తెలుగు']],
        confirmKey: 'journal.window.thinking.confidential.off.confirm.action.pause',
      },
      {
        fallback: {
          prior_provider: 'local',
          prior_local_endpoint_set: false,
          local_speech_available: false,
          local_speech_state: 'unsupported_for_language',
          local_speech_language_tag: 'zh-Hant',
          local_speech_language_autonym: 'zh-Hant',
        },
        bodyKey: 'journal.window.thinking.confidential.off.body.dynamic.local',
        clauseKey: 'journal.window.thinking.confidential.off.speech.clause.unsupported.language',
        clauseArgs: [['language', 'zh-Hant']],
        confirmKey: 'journal.window.thinking.confidential.off.confirm.action.local',
      },
    ];

    for (const item of casesMatrix) {
      const conf = clone(env.answers('confidential').get('/app/thinking/api/providers'));
      conf.confidential_fallback = item.fallback;
      const p = await boot(env, '/app/thinking/#confidential-setup', { phase: 'confidential', overrides: { 'GET /app/thinking/api/providers': conf } });
      assert.ok(!p.calls.some((c) => String(c.url).includes('speech-packs') && c.method === 'POST'), 'GET providers never triggers speech pack downloads');
      await pressFrom(p, 'confidentialDisable', 200);
      const t = (id, args) => p.context.window.JournalI18n.render(id, args);
      const clause = t(item.clauseKey, item.clauseArgs);
      const expectedBody = t(item.bodyKey, [...(item.bodyExtra || []), ['speech_clause', clause]]);
      assert.strictEqual(p.byId('confidentialDisableConfirmBody').textContent, expectedBody, `body matches for ${item.fallback.local_speech_state}`);
      assert.strictEqual(p.byId('confidentialDisableConfirmBtn').textContent, t(item.confirmKey, item.confirmArgs), 'confirmLabel preserved');
    }

    // Negative twin: when confidential audio is OFF, local_speech_state does NOT append a speech clause
    const noAudioConf = clone(env.answers('confidential').get('/app/thinking/api/providers'));
    noAudioConf.active_lane = { ...(noAudioConf.active_lane || {}), confidential_audio: false };
    noAudioConf.confidential_fallback = {
      prior_provider: 'local',
      prior_local_endpoint_set: false,
      local_speech_available: false,
      local_speech_state: 'metered_hold',
      local_speech_language_tag: 'te',
      local_speech_language_autonym: 'తెలుగు',
    };
    const pNoAudio = await boot(env, '/app/thinking/#confidential-setup', { phase: 'confidential', overrides: { 'GET /app/thinking/api/providers': noAudioConf } });
    await pressFrom(pNoAudio, 'confidentialDisable', 200);
    assert.strictEqual(
      pNoAudio.byId('confidentialDisableConfirmBody').textContent,
      pNoAudio.context.window.JournalI18n.render('journal.window.thinking.confidential.off.body.local.no.speech'),
      'no-speech negative twin ignores local_speech_state when confidential audio is off',
    );
  });

  await test('Note D lane language notes hide for English-only generated output (e.g. Burmese) and show for non-English generated output (zh-Hans, th)', async () => {
    const nullOut = clone(env.answers('confidential').get('/app/thinking/api/state'));
    nullOut.output_language = null;
    const pNull = await boot(env, '/app/thinking/', { phase: 'confidential', overrides: { 'GET /app/thinking/api/state': nullOut } });
    assert.strictEqual(pNull.byId('localLaneLanguages').hidden, true, 'local Note D stays hidden when output_language is null');
    assert.strictEqual(pNull.byId('confidentialLaneLanguages').hidden, true, 'confidential Note D stays hidden when output_language is null');

    for (const outLang of ['zh-Hans', 'th']) {
      const nonEn = clone(env.answers('confidential').get('/app/thinking/api/state'));
      nonEn.output_language = outLang;
      const pNonEn = await boot(env, '/app/thinking/', { phase: 'confidential', overrides: { 'GET /app/thinking/api/state': nonEn } });
      assert.strictEqual(pNonEn.byId('localLaneLanguages').hidden, false, `local Note D shows for output_language=${outLang}`);
      assert.strictEqual(pNonEn.byId('confidentialLaneLanguages').hidden, false, `confidential Note D shows for output_language=${outLang}`);
    }
  });

  await test('selector engine preserves nth-child, last-of-type, direct-child, comma order, attributes, and empty-part guards', async () => {
    const ownerDoc = {
      location: { href: ORIGIN + '/' },
      documentElement: null,
      createElement(tag) { return new Element(ownerDoc, tag); },
    };
    const root = new Element(ownerDoc, 'div');
    ownerDoc.documentElement = root;
    parseInto(
      ownerDoc,
      root,
      '<section id="box"><h1 id="first">A</h1><h2 id="second">B</h2><ul id="list">text0<li class="item" data-k="v1" data-u=plain>one</li>text1<li class="item" data-k=\'v2\'>two</li>text2<li class="other">three</li></ul><div id="outer"><span id="direct"></span><p><span id="grandchild"></span></p></div></section>',
    );
    // Compound :nth-child skips interleaved text nodes.
    const secondItem = root.querySelector('li.item:nth-child(2)');
    assert.ok(secondItem, 'li.item:nth-child(2) matches second element sibling past text nodes');
    assert.strictEqual(secondItem.textContent, 'two');
    assert.strictEqual(root.querySelector('li.item:nth-child(3)'), null, 'third element is .other, not .item');
    // :last-of-type stand-in returns the last match in querySelector.
    const lastItem = root.querySelector('li.item:last-of-type');
    assert.ok(lastItem);
    assert.strictEqual(lastItem.textContent, 'two');
    // Direct child `>` rejects grandchildren while descendant combinator accepts both.
    const directSpans = root.querySelectorAll('#outer > span');
    assert.deepStrictEqual(directSpans.map((el) => el.id), ['direct']);
    assert.strictEqual(root.querySelector('#outer > span').id, 'direct');
    assert.deepStrictEqual(root.querySelectorAll('#outer span').map((el) => el.id), ['direct', 'grandchild']);
    // Comma-separated selectors preserve DFS document order in BOTH querySelector and querySelectorAll.
    assert.strictEqual(root.querySelector('h2, h1').id, 'first', 'querySelector returns h1 before h2 in DFS order');
    assert.deepStrictEqual(root.querySelectorAll('h2, h1').map((el) => el.id), ['first', 'second']);
    // Quoted and unquoted attribute selectors.
    assert.strictEqual(root.querySelector('[data-k="v1"]').textContent, 'one');
    assert.strictEqual(root.querySelector("[data-k='v2']").textContent, 'two');
    assert.strictEqual(root.querySelector('[data-u=plain]').textContent, 'one');
    assert.strictEqual(root.querySelector('[data-u]').textContent, 'one');
    // Empty/unmatched selector parts never match everything (including trailing comma branch).
    const h1 = root.querySelector('#first');
    assert.strictEqual(h1.matches(''), false);
    assert.strictEqual(h1.matches('   '), false);
    assert.strictEqual(h1.matches('.missing, '), false);
    assert.strictEqual(root.querySelector(''), null);
    assert.deepStrictEqual(root.querySelectorAll(''), []);
    assert.deepStrictEqual(root.querySelectorAll('.missing, '), []);
  });

  // ---- BYO quota exhaustion and key/model recheck truthfulness

  function googleFixture({
    activeProvider = 'google',
    activeModel = 'gemini-2.5-flash',
    keyValidation = {
      google: { valid: true, probe_reason_code: 'model_not_found', timestamp: '2099-01-01T12:00:00Z' },
    },
    apiKeys = { google: true, anthropic: false, openai: false },
    byoModels = { google: 'gemini-2.5-flash' },
    brainState = 'ready',
    brainReasonCode = null,
    brainObservedAt = '2099-01-01T12:00:00Z',
    activeLane = 'byo',
  } = {}) {
    const providers = clone(env.answers('byo_cloud').get('/app/thinking/api/providers'));
    providers.active = { provider: activeProvider, model: activeModel };
    providers.active_lane = Object.assign({}, providers.active_lane, { lane: activeLane });
    providers.api_keys = Object.assign({ google: false, anthropic: false, openai: false }, apiKeys);
    providers.byo_models = Object.assign({}, byoModels);
    providers.key_validation = clone(keyValidation);
    providers.brain = Object.assign({}, providers.brain, {
      state: brainState,
      reason_code: brainReasonCode,
      identity: {
        lane: activeLane === 'confidential' ? 'spp' : 'byo-cloud',
        provider: activeProvider,
        model: activeModel,
      },
      evidence: {
        observed_at: brainObservedAt,
        age_seconds: 5,
        age_text: '5s',
      },
    });
    const keys = clone(env.answers('byo_cloud').get('/app/thinking/api/keys'));
    keys.api_keys = clone(providers.api_keys);
    keys.key_validation = clone(keyValidation);
    return { providers, keys };
  }

  async function bootByoModel(overrides, { phase = 'byo_cloud', provider = null } = {}) {
    const p = await boot(env, '/app/thinking/', { phase, overrides });
    await pressFrom(p, p.q('[data-lane="byo"]'), 500);
    if (provider) {
      if (p.byId('byoBackLink') && !p.byId('byoBackLink').hidden && p.byId('byoModelPanel').hidden === false) {
        await pressFrom(p, 'byoBackLink', 200);
      }
      await pressFrom(p, p.q(`[data-byo-provider="${provider}"]`), 500);
    }
    return p;
  }

  await test('a saved key shows the provider terms, and only Google adds the free-key note', async () => {
    const fx = googleFixture({
      apiKeys: { google: true, anthropic: true, openai: false },
      keyValidation: { google: { valid: true }, anthropic: { valid: true } },
      byoModels: { google: 'gemini-2.5-flash', anthropic: 'claude-sonnet-4-5' },
    });
    const p = await bootByoModel({
      'GET /app/thinking/api/providers': fx.providers,
      'GET /app/thinking/api/keys': fx.keys,
    });
    const terms = () => p.byId('byoModelTermsLine').querySelector('a').href;
    assert.strictEqual(p.byId('byoModelPanel').hidden, false);
    assert.strictEqual(terms(), 'https://ai.google.dev/gemini-api/terms');
    assert.strictEqual(p.byId('byoModelFreeKeyNote').hidden, false);
    await pressFrom(p, 'byoBackLink', 200);
    await pressFrom(p, p.q('[data-byo-provider="anthropic"]'), 500);
    assert.strictEqual(terms(), 'https://www.anthropic.com/legal/commercial-terms');
    assert.strictEqual(p.byId('byoModelFreeKeyNote').hidden, true);
  });

  await test('the paste step shows the key hint once', async () => {
    const p = await boot(env, '/app/thinking/#byo-setup', { phase: 'byo_cloud' });
    await pressFrom(p, p.q('[data-byo-provider="google"]'), 200);
    assert.strictEqual(p.byId('byoPastePanel').hidden, false);
    assert.notStrictEqual(p.byId('byoKeyHint').textContent, '');
    assert.strictEqual(p.byId('byoKeyStatus').textContent, '');
  });

  await test('leaving key settings dismisses the clear request for that provider', async () => {
    const p = await boot(env, '/app/thinking/#byo-setup', { phase: 'byo_cloud' });
    await pressFrom(p, p.q('[data-byo-provider="openai"]'), 500);
    await pressFrom(p, 'byoDifferentKey', 500);
    await pressFrom(p, 'byoClearKey', 200);
    const confirm = p.byId('byoClearKeyConfirm');
    assert.ok(!confirm.hidden);
    await pressFrom(p, 'thinkingRunsTab', 200);
    p.window.history.back();
    await settle();
    assert.ok(confirm.hidden);
    await pressFrom(p, 'byoClearKey', 200);
    assert.ok(!confirm.hidden);
    await pressFrom(p, 'byoBackLink', 200);
    assert.ok(confirm.hidden);
    await pressFrom(p, p.q('[data-byo-provider="google"]'), 200);
    assert.strictEqual(p.byId('byoPastePanel').hidden, false);
    assert.ok(confirm.hidden);
    assert.ok(!p.calls.some(c => c.method === 'PUT' && c.url === '/app/thinking/api/keys'));
  });

  await test('clearing the fallback key retires an open switch preview even if refresh fails', async () => {
    const fx = googleFixture({ activeLane: 'confidential', activeProvider: 'local', activeModel: 'private' });
    fx.providers.active_lane = clone(env.answers('confidential').get('/app/thinking/api/providers').active_lane);
    fx.providers.confidential_fallback = { prior_provider: 'google' };
    let cleared = false;
    const p = await boot(env, '/app/thinking/', { phase: 'confidential', overrides: {
      'GET /app/thinking/api/state': { ...clone(env.answers('confidential').get('/app/thinking/api/state')), providers: fx.providers, keys: fx.keys },
      'GET /app/thinking/api/providers': () => {
        if (cleared) throw Object.assign(new Error('refresh failed'), { status: 500 });
        return clone(fx.providers);
      },
      'GET /app/thinking/api/keys': fx.keys,
      'PUT /app/thinking/api/keys': () => { cleared = true; return clone(noKeys); },
    } });
    const confidential = p.q('[data-lane="confidential"]');
    await pressFrom(p, confidential, 500);
    await pressFrom(p, 'confidentialDisable', 200);
    const confirm = p.byId('confidentialDisableConfirm');
    const button = p.byId('confidentialDisableConfirmBtn');
    const pause = p.context.window.JournalI18n.render('journal.window.thinking.confidential.off.confirm.action.pause');
    assert.ok(!confirm.hidden && button.textContent !== pause);
    p.window.history.back();
    await settle();
    await pressFrom(p, p.q('[data-lane="byo"]'), 500);
    if (!p.byId('byoPickPanel').hidden) await pressFrom(p, p.q('[data-byo-provider="google"]'), 200);
    await pressFrom(p, 'byoDifferentKey', 500);
    await pressFrom(p, 'byoClearKey', 500);
    assert.ok(cleared);
    p.window.history.back();
    await settle();
    await pressFrom(p, confidential, 500);
    assert.ok(confirm.hidden);
    await pressFrom(p, 'confidentialDisable', 200);
    assert.strictEqual(button.textContent, pause);
  });

  await test('Gemini guidance belongs only to the model panel being edited', async () => {
    const fx = googleFixture({
      activeProvider: 'anthropic',
      activeModel: 'claude-sonnet-4-5',
      apiKeys: { anthropic: true, google: true },
      keyValidation: { anthropic: { valid: true }, google: { valid: true } },
      byoModels: { google: 'gemini-pro-latest' },
    });
    fx.providers.configuration_guidance = {
      id: 'choose_exact_gemini_model',
      google_model_resolution_targets: ['remembered'],
      action: { label: 'choose model', href: '/app/thinking/#byo-setup' },
    };
    const p = await bootByoModel({
      'GET /app/thinking/api/providers': fx.providers,
      'GET /app/thinking/api/keys': fx.keys,
      'POST /app/thinking/api/validate-model': { valid: true },
      'PUT /app/thinking/api/providers': fx.providers,
    });
    const notice = p.byId('byoConfigurationGuidance');
    for (let round = 0; round < 2; round++) {
      assert.strictEqual(p.byId('byoModelPanel').hidden, false);
      assert.strictEqual(p.byId('byoModelInput').value, fx.providers.active.model);
      assert.ok(notice.hidden && !notice.querySelector('a'));
      await pressFrom(p, 'byoBackLink', 200);
      await pressFrom(p, p.q('[data-byo-provider="google"]'), 200);
      assert.ok(!notice.hidden && notice.querySelector('a'));
      p.press(notice.querySelector('a'));
      await settle();
      await pressFrom(p, 'byoBackLink', 200);
      await pressFrom(p, p.q('[data-byo-provider="anthropic"]'), 200);
    }
    assert.ok(notice.hidden && !notice.querySelector('a'));
    await pressFrom(p, 'byoModelSave', 500);
    const saves = p.calls.filter(c => c.method === 'PUT' && c.url === '/app/thinking/api/providers');
    assert.deepStrictEqual(saves.map(c => JSON.parse(c.body)), [{ lane: 'byo', ...fx.providers.active }]);
  });

  await test('BYO key strip and paste status show quota exhaustion from probe_reason_code with negative twin', async () => {
    const quota = googleFixture({
      keyValidation: {
        google: { valid: true, probe_reason_code: 'provider_quota_exceeded', timestamp: '2099-01-01T12:00:00Z' },
      },
    });
    const p = await bootByoModel({
      'GET /app/thinking/api/providers': quota.providers,
      'GET /app/thinking/api/keys': quota.keys,
    });
    const t = (id, args) => p.context.window.JournalI18n.render(id, args);
    const quotaText = t('journal.window.thinking.keys.reason.quota', [['provider_name', 'Gemini']]);
    assert.strictEqual(p.byId('byoKeyCheckstripText').textContent, quotaText, 'model panel checkstrip reports quota exhaustion');

    await pressFrom(p, 'byoDifferentKey', 500);
    assert.strictEqual(p.byId('byoKeyStatus').textContent, quotaText, 'paste mode status reports quota exhaustion');
    assert.strictEqual(p.byId('byoKeyStatus').getAttribute('data-tone'), 'error', 'paste mode quota status uses error tone');

    for (const timestamp of ['2023-05-02T13:00:00Z', null, 'bad date']) {
      const fixture = googleFixture({ keyValidation: { google: { valid: true, timestamp } } });
      const checked = await bootByoModel({
        'GET /app/thinking/api/providers': fixture.providers,
        'GET /app/thinking/api/keys': fixture.keys,
      });
      const strip = checked.byId('byoKeyCheckstripText').textContent;
      if (Number.isFinite(Date.parse(timestamp))) {
        assert.ok(strip.includes('2023'));
      } else {
        assert.strictEqual(strip, checked.context.window.JournalI18n.render(
          'journal.window.thinking.keys.worked.undated', [['provider_name', 'Gemini']]));
      }
      await pressFrom(checked, 'byoDifferentKey', 500);
      assert.strictEqual(checked.byId('byoKeyStatus').textContent, strip);
    }

    // Negative twin: model_not_found from key probe still renders verified key in both modes.
    const ok = googleFixture({
      keyValidation: {
        google: { valid: true, probe_reason_code: 'model_not_found', timestamp: '2099-01-01T12:00:00Z' },
      },
    });
    const pOk = await bootByoModel({
      'GET /app/thinking/api/providers': ok.providers,
      'GET /app/thinking/api/keys': ok.keys,
    });
    const tOk = (id, args) => pOk.context.window.JournalI18n.render(id, args);
    assert.notStrictEqual(
      pOk.byId('byoKeyCheckstripText').textContent,
      tOk('journal.window.thinking.keys.reason.quota', [['provider_name', 'Gemini']]),
      'model_not_found is not rendered as quota exhaustion',
    );
    await pressFrom(pOk, 'byoDifferentKey', 500);
    assert.strictEqual(pOk.byId('byoKeyStatus').getAttribute('data-tone'), 'ok', 'healthy paste mode keeps ok tone');
  });

  await test('BYO key strip reflects active brain quota exhaustion, preserves it across unverified edits and candidate swaps, and isolates negative twins', async () => {
    const fx = googleFixture({
      activeProvider: 'google',
      activeModel: 'gemini-2.5-pro',
      apiKeys: { google: true, anthropic: true, openai: false },
      byoModels: { google: 'gemini-2.5-pro', anthropic: 'claude-sonnet-4-5' },
      keyValidation: {
        google: { valid: true, probe_reason_code: 'model_not_found', timestamp: '2099-01-01T11:00:00Z' },
        anthropic: { valid: true, probe_reason_code: 'model_not_found', timestamp: '2099-01-01T11:00:00Z' },
      },
      brainState: 'unhealthy',
      brainReasonCode: 'provider_quota_exceeded',
      brainObservedAt: '2099-01-01T12:00:00Z',
    });
    const p = await bootByoModel({
      'GET /app/thinking/api/providers': fx.providers,
      'GET /app/thinking/api/keys': fx.keys,
      'POST /app/thinking/api/validate-keys': {
        success: true,
        key_validation: fx.keys.key_validation,
      },
      'POST /app/thinking/api/validate-model': (_u, opts) => {
        const body = JSON.parse(opts?.body || '{}');
        if (body.model === 'gemini-2.5-flash') return { valid: true, provider: 'google', model: body.model };
        return { valid: false, reason_code: 'provider_quota_exceeded', provider: 'google', model: body.model };
      },
    });
    const t = (id, args) => p.context.window.JournalI18n.render(id, args);
    const geminiQuota = t('journal.window.thinking.keys.reason.quota', [['provider_name', 'Gemini']]);
    assert.strictEqual(p.byId('byoKeyCheckstripText').textContent, geminiQuota, 'active brain quota exhaustion overrides model_not_found key validation');

    // Editing #byoModelInput to an unverified string keeps the quota warning until verified.
    p.byId('byoModelInput').value = 'gemini-2.5-pr';
    p.doc.dispatch(p.byId('byoModelInput'), { type: 'input' });
    await settle();
    assert.strictEqual(p.byId('byoKeyCheckstripText').textContent, geminiQuota, 'unverified edit does not clear active brain quota banner');

    // Validating candidate gemini-2.5-flash clears the strip for gemini-2.5-flash only;
    // reverting to exhausted gemini-2.5-pro or entering paste mode restores the quota banner.
    p.byId('byoModelInput').value = 'gemini-2.5-flash';
    p.doc.dispatch(p.byId('byoModelInput'), { type: 'input' });
    await pressFrom(p, 'byoCheckAgain', 500);
    assert.notStrictEqual(p.byId('byoKeyCheckstripText').textContent, geminiQuota, 'validated candidate model clears strip while selected');

    p.byId('byoModelInput').value = 'gemini-2.5-pro';
    p.doc.dispatch(p.byId('byoModelInput'), { type: 'input' });
    await settle();
    assert.strictEqual(p.byId('byoKeyCheckstripText').textContent, geminiQuota, 'reverting to exhausted active model restores quota banner');

    p.byId('byoModelInput').value = 'gemini-2.5-flash';
    p.doc.dispatch(p.byId('byoModelInput'), { type: 'input' });
    await settle();
    await pressFrom(p, 'byoDifferentKey', 500);
    assert.strictEqual(p.byId('byoKeyStatus').textContent, geminiQuota, 'entering paste mode restores active quota banner instead of leaking candidate verification');
    assert.strictEqual(p.byId('byoKeyStatus').getAttribute('data-tone'), 'error');

    // Negative twin 1: non-active anthropic is unaffected by google brain quota exhaustion.
    await pressFrom(p, 'byoBackLink', 500);
    await pressFrom(p, p.q('[data-byo-provider="anthropic"]'), 500);
    assert.notStrictEqual(
      p.byId('byoKeyCheckstripText').textContent,
      t('journal.window.thinking.keys.reason.quota', [['provider_name', 'Claude']]),
      'non-active provider is unaffected by active google quota exhaustion',
    );

    // Negative twin 2: non-quota brain failure (network_unreachable) does not display quota copy.
    const netFx = googleFixture({
      brainState: 'unhealthy',
      brainReasonCode: 'network_unreachable',
      brainObservedAt: '2099-01-01T12:00:00Z',
    });
    const pNet = await bootByoModel({
      'GET /app/thinking/api/providers': netFx.providers,
      'GET /app/thinking/api/keys': netFx.keys,
    });
    const tNet = (id, args) => pNet.context.window.JournalI18n.render(id, args);
    assert.notStrictEqual(
      pNet.byId('byoKeyCheckstripText').textContent,
      tNet('journal.window.thinking.keys.reason.quota', [['provider_name', 'Gemini']]),
      'network_unreachable brain failure does not render quota copy',
    );
  });

  await test('check again probes the selected model on 404 key probe, surfaces quota refusal across polls, and only refreshes active brain', async () => {
    const activeFx = googleFixture({
      brainState: 'ready',
      brainReasonCode: null,
      brainObservedAt: '2099-01-01T11:00:00Z',
    });
    let providersReads = 0;
    const p = await bootByoModel({
      'GET /app/thinking/api/providers': () => {
        providersReads += 1;
        return clone(activeFx.providers);
      },
      'GET /app/thinking/api/keys': activeFx.keys,
      'POST /app/thinking/api/validate-keys': {
        success: true,
        key_validation: {
          google: { valid: true, probe_reason_code: 'model_not_found', timestamp: '2099-01-01T12:05:00Z' },
        },
      },
      'POST /app/thinking/api/validate-model': {
        valid: false,
        provider: 'google',
        model: 'gemini-2.5-flash',
        reason_code: 'provider_quota_exceeded',
      },
      'POST /app/thinking/api/brain/check': () => {
        activeFx.providers.brain.state = 'checking';
        return { ok: true, brain: clone(activeFx.providers.brain) };
      },
    });
    const readsBefore = providersReads;
    await pressFrom(p, 'byoCheckAgain', 500);
    const modelCalls = p.writes().filter((c) => c.url === '/app/thinking/api/validate-model');
    assert.strictEqual(modelCalls.length, 1, 'check again probes the chosen model');
    assert.deepStrictEqual(JSON.parse(modelCalls[0].body), { provider: 'google', model: 'gemini-2.5-flash' });

    const brainCalls = p.writes().filter((c) => c.url === '/app/thinking/api/brain/check');
    assert.strictEqual(brainCalls.length, 1, 'active model quota refusal refreshes brain state');

    const t = (id, args) => p.context.window.JournalI18n.render(id, args);
    const expectedStrip = t('journal.window.thinking.keys.reason.quota', [['provider_name', 'Gemini']]);
    const expectedStatus = t('journal.window.thinking.keys.model.failed.by.reason.v2', [
      ['provider_name', 'Gemini'],
      ['reason', 'quota'],
      ['model_name', 'gemini-2.5-flash'],
    ]);
    assert.strictEqual(p.byId('byoKeyCheckstripText').textContent, expectedStrip, 'checkstrip shows quota exhaustion');
    assert.strictEqual(p.byId('byoModelStatus').textContent, expectedStatus, 'model status explains quota refusal');
    assert.strictEqual(p.byId('byoModelStatus').getAttribute('data-tone'), 'error');

    // Advance past followBrainCheck poll interval (pollIntervalMs * 2 = 3000ms) and verify survival.
    activeFx.providers.brain.state = 'unhealthy';
    activeFx.providers.brain.reason_code = 'provider_quota_exceeded';
    activeFx.providers.brain.evidence.observed_at = '2099-01-01T12:05:05Z';
    await run(p, 4000);
    assert.ok(providersReads > readsBefore, `follow-up GET api/providers poll ran (${providersReads} > ${readsBefore})`);
    assert.strictEqual(p.byId('byoKeyCheckstripText').textContent, expectedStrip, 'checkstrip remains on quota after poll');
    assert.strictEqual(p.byId('byoModelStatus').textContent, expectedStatus, 'model status survives follow-up poll');

    // Non-active provider: check again probes google model and shows quota, but never calls api/brain/check.
    const nonActiveFx = googleFixture({
      activeProvider: 'anthropic',
      activeModel: 'claude-sonnet-4-5',
      apiKeys: { google: true, anthropic: true, openai: false },
      byoModels: { google: 'gemini-2.5-flash', anthropic: 'claude-sonnet-4-5' },
      keyValidation: {
        google: { valid: true, probe_reason_code: 'model_not_found', timestamp: '2099-01-01T12:00:00Z' },
        anthropic: { valid: true, probe_reason_code: 'model_not_found', timestamp: '2099-01-01T12:00:00Z' },
      },
    });
    const pNon = await bootByoModel({
      'GET /app/thinking/api/providers': nonActiveFx.providers,
      'GET /app/thinking/api/keys': nonActiveFx.keys,
      'POST /app/thinking/api/validate-keys': {
        success: true,
        key_validation: nonActiveFx.keys.key_validation,
      },
      'POST /app/thinking/api/validate-model': {
        valid: false,
        provider: 'google',
        model: 'gemini-2.5-flash',
        reason_code: 'provider_quota_exceeded',
      },
      'POST /app/thinking/api/brain/check': { ok: true },
    }, { provider: 'google' });
    await pressFrom(pNon, 'byoCheckAgain', 500);
    assert.strictEqual(pNon.writes().filter((c) => c.url === '/app/thinking/api/validate-model').length, 1);
    assert.strictEqual(pNon.writes().filter((c) => c.url === '/app/thinking/api/brain/check').length, 0, 'non-active provider never triggers active brain refresh');
    assert.strictEqual(
      pNon.byId('byoKeyCheckstripText').textContent,
      pNon.context.window.JournalI18n.render('journal.window.thinking.keys.reason.quota', [['provider_name', 'Gemini']]),
    );
  });

  await test('check again skips validate-model when validate-keys itself returns provider_quota_exceeded and triggers brain refresh only if active', async () => {
    const activeFx = googleFixture({ brainState: 'ready', brainReasonCode: null });
    const p = await bootByoModel({
      'GET /app/thinking/api/providers': activeFx.providers,
      'GET /app/thinking/api/keys': activeFx.keys,
      'POST /app/thinking/api/validate-keys': {
        success: true,
        key_validation: {
          google: { valid: true, probe_reason_code: 'provider_quota_exceeded', timestamp: '2099-01-01T12:10:00Z' },
        },
      },
      'POST /app/thinking/api/validate-model': { valid: true },
      'POST /app/thinking/api/brain/check': { ok: true, brain: activeFx.providers.brain },
    });
    await pressFrom(p, 'byoCheckAgain', 500);
    assert.strictEqual(p.writes().filter((c) => c.url === '/app/thinking/api/validate-model').length, 0, 'skips redundant model probe when key probe already hit quota');
    assert.strictEqual(p.writes().filter((c) => c.url === '/app/thinking/api/brain/check').length, 1, 'triggers brain check for active provider');
    assert.strictEqual(
      p.byId('byoKeyCheckstripText').textContent,
      p.context.window.JournalI18n.render('journal.window.thinking.keys.reason.quota', [['provider_name', 'Gemini']]),
    );
    assert.strictEqual(p.byId('byoModelStatus').textContent, '', 'does not misattribute unprobed model error');

    // Non-active twin: no brain check.
    const nonActiveFx = googleFixture({
      activeProvider: 'anthropic',
      activeModel: 'claude-sonnet-4-5',
      apiKeys: { google: true, anthropic: true, openai: false },
      byoModels: { google: 'gemini-2.5-flash', anthropic: 'claude-sonnet-4-5' },
      keyValidation: {
        google: { valid: true, probe_reason_code: 'model_not_found', timestamp: '2099-01-01T12:00:00Z' },
        anthropic: { valid: true, probe_reason_code: 'model_not_found', timestamp: '2099-01-01T12:00:00Z' },
      },
    });
    const pNon = await bootByoModel({
      'GET /app/thinking/api/providers': nonActiveFx.providers,
      'GET /app/thinking/api/keys': nonActiveFx.keys,
      'POST /app/thinking/api/validate-keys': {
        success: true,
        key_validation: {
          google: { valid: true, probe_reason_code: 'provider_quota_exceeded', timestamp: '2099-01-01T12:10:00Z' },
          anthropic: { valid: true, probe_reason_code: 'model_not_found', timestamp: '2099-01-01T12:10:00Z' },
        },
      },
      'POST /app/thinking/api/brain/check': { ok: true },
    }, { provider: 'google' });
    await pressFrom(pNon, 'byoCheckAgain', 500);
    assert.strictEqual(pNon.writes().filter((c) => c.url === '/app/thinking/api/brain/check').length, 0);
  });

  await test('quota recovery works across skewed future server clocks, isolates brain supersession, and syncs key_validation on visibilitychange', async () => {
    const T1 = '2099-01-01T12:00:00Z';
    const T2 = '2099-01-01T12:05:00Z';
    const T3 = '2099-01-01T12:10:00Z';
    const fx = googleFixture({
      keyValidation: {
        google: { valid: true, probe_reason_code: 'provider_quota_exceeded', timestamp: T1 },
      },
      brainState: 'unhealthy',
      brainReasonCode: 'provider_quota_exceeded',
      brainObservedAt: T1,
    });
    let currentProviders = clone(fx.providers);
    let providersReads = 0;
    const p = await bootByoModel({
      'GET /app/thinking/api/providers': () => {
        providersReads += 1;
        return clone(currentProviders);
      },
      'GET /app/thinking/api/keys': fx.keys,
      'POST /app/thinking/api/validate-keys': {
        success: true,
        key_validation: {
          google: { valid: true, probe_reason_code: 'model_not_found', timestamp: T1 },
        },
      },
      'POST /app/thinking/api/validate-model': { valid: true, provider: 'google', model: 'gemini-2.5-flash' },
      'POST /app/thinking/api/brain/check': () => ({ ok: true, brain: clone(currentProviders.brain) }),
    });
    const t = (id, args) => p.context.window.JournalI18n.render(id, args);
    const quotaText = t('journal.window.thinking.keys.reason.quota', [['provider_name', 'Gemini']]);
    assert.strictEqual(p.byId('byoKeyCheckstripText').textContent, quotaText);

    // Recheck succeeds while server clock is in 2099 and intermediate poll still reports unhealthy at T1.
    const readsBefore = providersReads;
    await pressFrom(p, 'byoCheckAgain', 500);
    assert.notStrictEqual(p.byId('byoKeyCheckstripText').textContent, quotaText, 'verified model clears quota immediately even with 2099 server clock');
    assert.strictEqual(p.byId('byoModelStatus').textContent, '');
    assert.strictEqual(p.writes().filter((c) => c.url === '/app/thinking/api/brain/check').length, 1);

    await run(p, 3500);
    assert.ok(providersReads > readsBefore, 'intermediate poll at stale T1 ran');
    assert.notStrictEqual(p.byId('byoKeyCheckstripText').textContent, quotaText, 'intermediate stale poll at T1 does not flip strip back to quota');

    // A genuinely newer unhealthy observation at T2 flips the strip back to quota.
    currentProviders.brain.evidence.observed_at = T2;
    await run(p, 3500);
    assert.strictEqual(p.byId('byoKeyCheckstripText').textContent, quotaText, 'newer unhealthy observation at T2 restores quota warning');

    // Isolated Signal 1 brain supersession: keep stale key_validation.probe_reason_code at T1,
    // return brain ready at T3 > T1 without clearing key_validation.
    const isoFx = googleFixture({
      keyValidation: {
        google: { valid: true, probe_reason_code: 'provider_quota_exceeded', timestamp: T1 },
      },
      brainState: 'unhealthy',
      brainReasonCode: 'provider_quota_exceeded',
      brainObservedAt: T1,
    });
    let isoProviders = clone(isoFx.providers);
    const pIso = await bootByoModel({
      'GET /app/thinking/api/providers': () => clone(isoProviders),
      'GET /app/thinking/api/keys': isoFx.keys,
    });
    const tIso = (id, args) => pIso.context.window.JournalI18n.render(id, args);
    const isoQuota = tIso('journal.window.thinking.keys.reason.quota', [['provider_name', 'Gemini']]);
    assert.strictEqual(pIso.byId('byoKeyCheckstripText').textContent, isoQuota);

    isoProviders.brain.state = 'ready';
    isoProviders.brain.reason_code = null;
    isoProviders.brain.evidence.observed_at = T3;
    pIso.hide(true);
    pIso.hide(false);
    await run(pIso, 1500);
    assert.notStrictEqual(pIso.byId('byoKeyCheckstripText').textContent, isoQuota, 'ready brain at T3 > T1 supersedes stale key_validation probe_reason_code');

    // visibilitychange (refreshChatGpt) syncing a newer key_validation with probe_reason_code flips strip to quota.
    isoProviders.brain.state = 'ready';
    isoProviders.brain.evidence.observed_at = T2;
    isoProviders.key_validation = {
      google: { valid: true, probe_reason_code: 'provider_quota_exceeded', timestamp: T3 },
    };
    pIso.hide(true);
    pIso.hide(false);
    await run(pIso, 1500);
    assert.strictEqual(pIso.byId('byoKeyCheckstripText').textContent, isoQuota, 'visibilitychange syncs newer key_validation probe_reason_code from api/providers');
  });

  await test('check again handles model_not_found, provider_key_invalid, key_missing across polls, focus landing, and check_not_started', async () => {
    const T_SERVER = '2099-01-01T12:00:00Z';
    const T_NEWER = '2099-01-01T12:30:00Z';

    // 1. model_not_found keeps key strip verified and reports model absent in #byoModelStatus.
    const fx1 = googleFixture();
    const p1 = await bootByoModel({
      'GET /app/thinking/api/providers': fx1.providers,
      'GET /app/thinking/api/keys': fx1.keys,
      'POST /app/thinking/api/validate-keys': { success: true, key_validation: fx1.keys.key_validation },
      'POST /app/thinking/api/validate-model': { valid: false, provider: 'google', model: 'gemini-2.5-flash', reason_code: 'model_not_found' },
    });
    await pressFrom(p1, 'byoCheckAgain', 500);
    const t1 = (id, args) => p1.context.window.JournalI18n.render(id, args);
    assert.notStrictEqual(p1.byId('byoKeyCheckstripText').textContent, t1('journal.window.thinking.keys.reason.quota', [['provider_name', 'Gemini']]));
    assert.strictEqual(
      p1.byId('byoModelStatus').textContent,
      t1('journal.window.thinking.keys.model.absent', [['provider_name', 'Gemini'], ['model_name', 'gemini-2.5-flash']]),
    );
    assert.strictEqual(p1.byId('byoModelStatus').getAttribute('data-tone'), 'error');

    // 2. provider_key_invalid from validate-model drops to paste mode, focuses #byoKeyInput,
    // survives a poll at the same 2099 server timestamp, and clears when a newer server timestamp arrives.
    const fx2 = googleFixture({
      keyValidation: { google: { valid: true, probe_reason_code: 'model_not_found', timestamp: T_SERVER } },
    });
    let prov2 = clone(fx2.providers);
    const p2 = await bootByoModel({
      'GET /app/thinking/api/providers': () => clone(prov2),
      'GET /app/thinking/api/keys': fx2.keys,
      'POST /app/thinking/api/validate-keys': { success: true, key_validation: fx2.keys.key_validation },
      'POST /app/thinking/api/validate-model': { valid: false, provider: 'google', model: 'gemini-2.5-flash', reason_code: 'provider_key_invalid' },
    });
    await pressFrom(p2, 'byoCheckAgain', 500);
    const t2 = (id, args) => p2.context.window.JournalI18n.render(id, args);
    const rejectedText = t2('journal.window.thinking.keys.failed.by.reason.v2', [['provider_name', 'Gemini'], ['reason', 'rejected']]);
    assert.strictEqual(p2.byId('byoPastePanel').hidden, false, 'drops to paste mode');
    assert.strictEqual(focusOn(p2), 'INPUT#byoKeyInput', 'focus lands on key input when check again hides');
    assert.strictEqual(p2.byId('byoKeyStatus').textContent, rejectedText);
    assert.strictEqual(p2.byId('byoKeyStatus').getAttribute('data-tone'), 'error');

    // Poll with same server timestamp T_SERVER must NOT overwrite back to ok/verified.
    p2.hide(true);
    p2.hide(false);
    await run(p2, 1500);
    assert.strictEqual(p2.byId('byoKeyStatus').textContent, rejectedText, 'same server timestamp poll keeps rejected error');
    assert.strictEqual(p2.byId('byoKeyStatus').getAttribute('data-tone'), 'error');

    // Poll with a newer server timestamp T_NEWER supersedes the local override.
    prov2.key_validation = { google: { valid: true, probe_reason_code: 'model_not_found', timestamp: T_NEWER } };
    p2.hide(true);
    p2.hide(false);
    await run(p2, 1500);
    assert.strictEqual(p2.byId('byoKeyStatus').getAttribute('data-tone'), 'ok', 'newer server timestamp clears local rejection override');

    // 3. key_missing drops to paste mode, survives poll, and updates cleanly if a pasted draft fails check.
    const fx3 = googleFixture({
      keyValidation: { google: { valid: true, probe_reason_code: 'model_not_found', timestamp: T_SERVER } },
    });
    const p3 = await bootByoModel({
      'GET /app/thinking/api/providers': fx3.providers,
      'GET /app/thinking/api/keys': fx3.keys,
      'POST /app/thinking/api/validate-keys': { success: true, key_validation: fx3.keys.key_validation },
      'POST /app/thinking/api/validate-model': { valid: false, provider: 'google', model: 'gemini-2.5-flash', reason_code: 'key_missing' },
      'POST /app/thinking/api/keys/check': { valid: false, reason_code: 'provider_key_invalid' },
    });
    await pressFrom(p3, 'byoCheckAgain', 500);
    const t3 = (id, args) => p3.context.window.JournalI18n.render(id, args);
    const missingText = t3('journal.window.thinking.keys.failed.by.reason.v2', [['provider_name', 'Gemini'], ['reason', 'other']]);
    assert.strictEqual(p3.byId('byoPastePanel').hidden, false);
    assert.strictEqual(p3.byId('byoKeyStatus').textContent, missingText);
    assert.strictEqual(p3.byId('byoKeyStatus').getAttribute('data-tone'), 'error');
    p3.hide(true);
    p3.hide(false);
    await run(p3, 1500);
    assert.strictEqual(p3.byId('byoKeyStatus').textContent, missingText, 'key_missing survives poll');

    p3.byId('byoKeyInput').value = 'bad-draft-key';
    await pressFrom(p3, 'byoSaveKey', 500);
    const rejected3 = t3('journal.window.thinking.keys.failed.by.reason.v2', [['provider_name', 'Gemini'], ['reason', 'rejected']]);
    assert.strictEqual(p3.byId('byoKeyStatus').textContent, rejected3);
    p3.hide(true);
    p3.hide(false);
    await run(p3, 1500);
    assert.strictEqual(p3.byId('byoKeyStatus').textContent, rejected3, 'subsequent poll keeps rejected draft error instead of stale key_missing');

    // 4. HTTP 200 {ok: false, error: 'check_not_started'} stops polling and surfaces visibly on #byoModelStatus.
    const fx4 = googleFixture({
      brainState: 'unhealthy',
      brainReasonCode: 'provider_quota_exceeded',
      brainObservedAt: T_SERVER,
    });
    let reads4 = 0;
    const p4 = await bootByoModel({
      'GET /app/thinking/api/providers': () => {
        reads4 += 1;
        return clone(fx4.providers);
      },
      'GET /app/thinking/api/keys': fx4.keys,
      'POST /app/thinking/api/validate-keys': { success: true, key_validation: fx4.keys.key_validation },
      'POST /app/thinking/api/validate-model': { valid: true, provider: 'google', model: 'gemini-2.5-flash' },
      'POST /app/thinking/api/brain/check': { ok: false, error: 'check_not_started', brain: fx4.providers.brain },
    });
    const readsBefore4 = reads4;
    await pressFrom(p4, 'byoCheckAgain', 500);
    await run(p4, 7000);
    assert.strictEqual(reads4, readsBefore4, 'check_not_started does not spin followBrainCheck poll loop');
    assert.ok(p4.byId('byoModelStatus').textContent.length > 0, 'check_not_started surfaces visible error in #byoModelStatus');
    assert.strictEqual(p4.byId('byoModelStatus').getAttribute('data-tone'), 'error');
    assert.strictEqual(p4.byId('byoModelStatus').textContent.includes('check_not_started'), false, 'raw error code never leaks into copy');
  });

  await test('replacing an exhausted active key refreshes providers before render and surfaces refresh failures', async () => {
    const fx = googleFixture({
      brainState: 'unhealthy',
      brainReasonCode: 'provider_quota_exceeded',
      brainObservedAt: '2099-01-01T12:00:00Z',
    });
    const updatedProviders = clone(fx.providers);
    updatedProviders.brain.state = 'unknown';
    updatedProviders.brain.reason_code = 'brain_config_changed';
    updatedProviders.key_validation = {
      google: { valid: true, probe_reason_code: 'model_not_found', timestamp: '2099-01-01T12:20:00Z' },
    };
    let saved = false;
    const p = await bootByoModel({
      'GET /app/thinking/api/providers': () => clone(saved ? updatedProviders : fx.providers),
      'GET /app/thinking/api/keys': fx.keys,
      'POST /app/thinking/api/keys/check': { valid: true, probe_reason_code: 'model_not_found' },
      'PUT /app/thinking/api/keys': () => {
        saved = true;
        return {
          success: true,
          api_keys: fx.keys.api_keys,
          key_validation: updatedProviders.key_validation,
        };
      },
    });
    await pressFrom(p, 'byoDifferentKey', 500);
    p.byId('byoKeyInput').value = 'new-paid-google-key';
    await pressFrom(p, 'byoSaveKey', 500);
    const t = (id, args) => p.context.window.JournalI18n.render(id, args);
    assert.notStrictEqual(
      p.byId('byoKeyCheckstripText').textContent,
      t('journal.window.thinking.keys.reason.quota', [['provider_name', 'Gemini']]),
      'new active key clears prior key quota exhaustion before showing model panel',
    );

    // Refresh failure (real HTTP 500) after PUT api/keys surfaces visibly instead of swallowing silently.
    let savedFail = false;
    const pFail = await bootByoModel({
      'GET /app/thinking/api/providers': () => {
        if (savedFail) return { error: 'refresh unavailable' };
        return clone(fx.providers);
      },
      'GET /app/thinking/api/keys': fx.keys,
      'POST /app/thinking/api/keys/check': { valid: true, probe_reason_code: 'model_not_found' },
      'PUT /app/thinking/api/keys': () => {
        savedFail = true;
        return {
          success: true,
          api_keys: fx.keys.api_keys,
          key_validation: updatedProviders.key_validation,
        };
      },
    });
    pFail.statuses.push([(call) => savedFail && call.method === 'GET' && call.url.startsWith('/app/thinking/api/providers'), 500]);
    await pressFrom(pFail, 'byoDifferentKey', 500);
    pFail.byId('byoKeyInput').value = 'new-paid-google-key';
    await pressFrom(pFail, 'byoSaveKey', 500);
    assert.strictEqual(pFail.byId('byoModelStatus').getAttribute('data-tone'), 'error', 'refreshProviders HTTP 500 error surfaces visibly');
    assert.strictEqual(pFail.byId('byoModelStatus').textContent, 'refresh unavailable');
  });

  await test('saveByoModel preserves checking across polls, handles quota/rejected key uniformly, and preserves confidential restore receipt', async () => {
    const fx = googleFixture({ brainState: 'ready', brainReasonCode: null });
    const p = await bootByoModel({
      'GET /app/thinking/api/providers': fx.providers,
      'GET /app/thinking/api/keys': fx.keys,
      'POST /app/thinking/api/validate-model': { valid: false, provider: 'google', model: 'gemini-2.5-flash', reason_code: 'provider_quota_exceeded' },
      'POST /app/thinking/api/brain/check': { ok: true, brain: fx.providers.brain },
    });
    const isValidateModel = (call) => call.method === 'POST' && call.url === '/app/thinking/api/validate-model';
    p.holds.push(isValidateModel);
    p.press(p.byId('byoModelSave'));
    await settle();
    const held = p.calls.find((c) => isValidateModel(c) && !c.settled);
    assert.ok(held, 'validate-model is in flight');

    // Poll while validate-model is in flight must preserve checking copy.
    p.hide(true);
    p.hide(false);
    await run(p, 1500);
    const t = (id, args) => p.context.window.JournalI18n.render(id, args);
    assert.strictEqual(
      p.byId('byoModelStatus').textContent,
      t('journal.window.thinking.keys.model.checking', [['model_name', 'gemini-2.5-flash']]),
      'mid-probe poll preserves model checking copy',
    );

    held.answer({ valid: false, provider: 'google', model: 'gemini-2.5-flash', reason_code: 'provider_quota_exceeded' });
    await run(p, 500);
    assert.strictEqual(p.byId('byoKeyCheckstripText').textContent, t('journal.window.thinking.keys.reason.quota', [['provider_name', 'Gemini']]));
    assert.strictEqual(p.writes().filter((c) => c.url === '/app/thinking/api/brain/check').length, 1, 'saveByoModel quota refusal triggers brain refresh on active model');
    p.hide(true);
    p.hide(false);
    await run(p, 1500);
    assert.strictEqual(
      p.byId('byoModelStatus').textContent,
      t('journal.window.thinking.keys.model.failed.by.reason.v2', [
        ['provider_name', 'Gemini'],
        ['reason', 'quota'],
        ['model_name', 'gemini-2.5-flash'],
      ]),
      'saveByoModel quota refusal survives poll',
    );

    // provider_key_invalid during saveByoModel drops to paste mode cleanly.
    const pBad = await bootByoModel({
      'GET /app/thinking/api/providers': fx.providers,
      'GET /app/thinking/api/keys': fx.keys,
      'POST /app/thinking/api/validate-model': { valid: false, provider: 'google', model: 'gemini-2.5-flash', reason_code: 'provider_key_invalid' },
    });
    await pressFrom(pBad, 'byoModelSave', 500);
    assert.strictEqual(pBad.byId('byoPastePanel').hidden, false, 'provider_key_invalid from saveByoModel drops to paste mode');
    assert.strictEqual(pBad.byId('byoKeyStatus').getAttribute('data-tone'), 'error');

    // PUT api/providers HTTP 500 replaces checking status with the save error and survives a poll.
    const pPutFail = await bootByoModel({
      'GET /app/thinking/api/providers': fx.providers,
      'GET /app/thinking/api/keys': fx.keys,
      'POST /app/thinking/api/validate-model': { valid: true, provider: 'google', model: 'gemini-2.5-flash' },
      'PUT /app/thinking/api/providers': { error: 'settings write refused' },
    });
    pPutFail.statuses.push([(call) => call.method === 'PUT' && call.url === '/app/thinking/api/providers', 500]);
    pPutFail.byId('byoModelInput').value = 'gemini-2.5-pro';
    pPutFail.doc.dispatch(pPutFail.byId('byoModelInput'), { type: 'input' });
    await pressFrom(pPutFail, 'byoModelSave', 500);
    const unsure = pPutFail.window.SolWrites.unsettledText('unconfirmed');
    assert.strictEqual(pPutFail.byId('byoModelStatus').textContent, unsure, 'PUT api/providers failure surfaces visibly');
    assert.strictEqual(pPutFail.byId('byoModelStatus').getAttribute('data-tone'), 'error');
    pPutFail.hide(true);
    pPutFail.hide(false);
    await run(pPutFail, 1500);
    assert.strictEqual(pPutFail.byId('byoModelStatus').textContent, unsure, 'PUT api/providers failure does not revert to checking on poll');
    assert.strictEqual(pPutFail.byId('byoModelStatus').getAttribute('data-tone'), 'error');

    // Confidential-active restore clears quota banner and preserves restored receipt across a poll.
    const confFx = googleFixture({
      activeLane: 'confidential',
      activeProvider: 'local',
      activeModel: 'private',
      keyValidation: {
        google: { valid: true, probe_reason_code: 'provider_quota_exceeded', timestamp: '2099-01-01T12:00:00Z' },
      },
      byoModels: { google: 'gemini-pro-latest' },
    });
    confFx.providers.configuration_guidance = {
      id: 'choose_exact_gemini_model',
      heading: 'choose an exact Gemini model',
      google_model_resolution_targets: ['confidential_prior', 'remembered'],
      action: { label: 'choose model', href: '/app/thinking/#byo-setup' },
    };
    const restoredProviders = clone(confFx.providers);
    restoredProviders.byo_models = { google: 'gemini-2.5-flash' };
    restoredProviders.configuration_guidance = null;
    let restored = false;
    const pConf = await bootByoModel({
      'GET /app/thinking/api/providers': () => clone(restored ? restoredProviders : confFx.providers),
      'GET /app/thinking/api/keys': confFx.keys,
      'POST /app/thinking/api/validate-model': { valid: true, provider: 'google', model: 'gemini-2.5-flash' },
      'PUT /app/thinking/api/providers': () => {
        restored = true;
        return clone(restoredProviders);
      },
    });
    const guidanceLink = pConf.byId('byoConfigurationGuidance')?.querySelector('a');
    assert.ok(guidanceLink, 'guidance link present');
    pConf.press(guidanceLink);
    await settle();
    pConf.byId('byoModelInput').value = 'gemini-2.5-flash';
    pConf.doc.dispatch(pConf.byId('byoModelInput'), { type: 'input' });
    await pressFrom(pConf, 'byoModelSave', 500);
    const restore = pConf.calls.find(c => c.method === 'PUT' && c.url === '/app/thinking/api/providers');
    assert.deepStrictEqual(JSON.parse(restore.body), {
      lane: 'byo', provider: 'google', model: 'gemini-2.5-flash',
      google_model_resolution_targets: ['confidential_prior', 'remembered'],
    });
    const tConf = (id, args) => pConf.context.window.JournalI18n.render(id, args);
    const restoredText = tConf('journal.window.thinking.keys.model.restored', [['model_name', 'gemini-2.5-flash']]);
    assert.notStrictEqual(
      pConf.byId('byoKeyCheckstripText').textContent,
      tConf('journal.window.thinking.keys.reason.quota', [['provider_name', 'Gemini']]),
      'restored model clears quota checkstrip',
    );
    assert.strictEqual(pConf.byId('byoModelStatus').textContent, restoredText);
    assert.strictEqual(pConf.byId('byoModelStatus').getAttribute('data-tone'), 'ok');
    pConf.hide(true);
    pConf.hide(false);
    await run(pConf, 1500);
    assert.strictEqual(pConf.byId('byoModelStatus').textContent, restoredText, 'restored receipt survives poll');
  });

  await test('in-flight check again guards provider switches, mode switches, and mid-flight model edits', async () => {
    const dualFx = googleFixture({
      activeProvider: 'google',
      activeModel: 'gemini-2.5-flash',
      apiKeys: { google: true, anthropic: true, openai: false },
      byoModels: { google: 'gemini-2.5-flash', anthropic: 'claude-sonnet-4-5' },
      keyValidation: {
        google: { valid: true, probe_reason_code: 'model_not_found', timestamp: '2099-01-01T12:00:00Z' },
        anthropic: { valid: true, probe_reason_code: 'model_not_found', timestamp: '2099-01-01T12:00:00Z' },
      },
    });

    // 1. Switching from google to anthropic (in model mode) while validate-keys is held and resolves invalid
    // must NOT knock anthropic out of model mode or touch its status.
    const p1 = await bootByoModel({
      'GET /app/thinking/api/providers': dualFx.providers,
      'GET /app/thinking/api/keys': dualFx.keys,
    });
    const isValidateKeys = (call) => call.method === 'POST' && call.url === '/app/thinking/api/validate-keys';
    p1.holds.push(isValidateKeys);
    p1.press(p1.byId('byoCheckAgain'));
    await settle();
    const heldKeys = p1.calls.find((c) => isValidateKeys(c) && !c.settled);
    assert.ok(heldKeys, 'validate-keys is held');
    await pressFrom(p1, 'byoBackLink', 200);
    await pressFrom(p1, p1.q('[data-byo-provider="anthropic"]'), 200);
    assert.strictEqual(p1.byId('byoModelPanel').hidden, false, 'anthropic is in model mode');
    heldKeys.answer({
      success: true,
      key_validation: {
        google: { valid: false, reason_code: 'provider_key_invalid', timestamp: '2099-01-01T12:05:00Z' },
        anthropic: dualFx.keys.key_validation.anthropic,
      },
    });
    await run(p1, 500);
    assert.strictEqual(p1.byId('byoModelPanel').hidden, false, 'late google invalid does not kick anthropic out of model mode');
    assert.strictEqual(p1.byId('byoModelStatus').textContent, '', 'late google invalid does not pollute anthropic status');

    // 2. Switching to anthropic while google validate-model rejects HTTP 500 leaves anthropic status clean.
    const p2 = await bootByoModel({
      'GET /app/thinking/api/providers': dualFx.providers,
      'GET /app/thinking/api/keys': dualFx.keys,
      'POST /app/thinking/api/validate-keys': { success: true, key_validation: dualFx.keys.key_validation },
    });
    const isValidateModel = (call) => call.method === 'POST' && call.url === '/app/thinking/api/validate-model';
    p2.holds.push(isValidateModel);
    p2.press(p2.byId('byoCheckAgain'));
    await settle();
    const heldModel = p2.calls.find((c) => isValidateModel(c) && !c.settled);
    assert.ok(heldModel, 'validate-model is held');
    await pressFrom(p2, 'byoBackLink', 200);
    await pressFrom(p2, p2.q('[data-byo-provider="anthropic"]'), 200);
    heldModel.answer({ error: 'probe failed' }, 500);
    await run(p2, 500);
    assert.strictEqual(p2.byId('byoModelStatus').textContent, '', 'rejected google validate-model never overwrites anthropic status');

    // 3. Clicking #byoDifferentKey (paste) or #byoBackLink (pick) on same provider while in flight does not yank back to model.
    const p3 = await bootByoModel({
      'GET /app/thinking/api/providers': dualFx.providers,
      'GET /app/thinking/api/keys': dualFx.keys,
      'POST /app/thinking/api/validate-model': { valid: true, provider: 'google', model: 'gemini-2.5-flash' },
    });
    p3.holds.push(isValidateKeys);
    p3.press(p3.byId('byoCheckAgain'));
    await settle();
    const heldPaste = p3.calls.find((c) => isValidateKeys(c) && !c.settled);
    await pressFrom(p3, 'byoDifferentKey', 200);
    assert.strictEqual(p3.byId('byoPastePanel').hidden, false);
    heldPaste.answer({ success: true, key_validation: dualFx.keys.key_validation });
    await run(p3, 500);
    assert.strictEqual(p3.byId('byoPastePanel').hidden, false, 'in-flight check does not yank paste mode back to model');
    assert.strictEqual(p3.byId('byoModelPanel').hidden, true);

    // 4. Editing #byoModelInput to model B while validate-keys is in flight and having validate-model reject HTTP 500
    // (or having validate-keys itself reject HTTP 500) still renders the error visibly instead of blanking.
    const p4 = await bootByoModel({
      'GET /app/thinking/api/providers': dualFx.providers,
      'GET /app/thinking/api/keys': dualFx.keys,
      'POST /app/thinking/api/validate-model': { error: 'model check failed' },
    });
    p4.statuses.push([(call) => call.method === 'POST' && call.url === '/app/thinking/api/validate-model', 500]);
    p4.holds.push(isValidateKeys);
    p4.press(p4.byId('byoCheckAgain'));
    await settle();
    const heldEdit = p4.calls.find((c) => isValidateKeys(c) && !c.settled);
    p4.byId('byoModelInput').value = 'gemini-2.5-pro';
    p4.doc.dispatch(p4.byId('byoModelInput'), { type: 'input' });
    heldEdit.answer({ success: true, key_validation: dualFx.keys.key_validation });
    await run(p4, 500);
    assert.strictEqual(p4.byId('byoModelStatus').getAttribute('data-tone'), 'error', 'HTTP 500 on edited model renders visibly');
    assert.strictEqual(p4.byId('byoModelStatus').textContent, 'model check failed');

    const p5 = await bootByoModel({
      'GET /app/thinking/api/providers': dualFx.providers,
      'GET /app/thinking/api/keys': dualFx.keys,
    });
    p5.holds.push(isValidateKeys);
    p5.press(p5.byId('byoCheckAgain'));
    await settle();
    const heldKeyFail = p5.calls.find((c) => isValidateKeys(c) && !c.settled);
    p5.byId('byoModelInput').value = 'gemini-2.5-pro';
    p5.doc.dispatch(p5.byId('byoModelInput'), { type: 'input' });
    heldKeyFail.answer({ error: 'key check unavailable' }, 500);
    await run(p5, 500);
    assert.strictEqual(p5.byId('byoModelStatus').getAttribute('data-tone'), 'error', 'HTTP 500 on validate-keys after model edit renders visibly');
    assert.strictEqual(p5.byId('byoModelStatus').textContent, 'key check unavailable');
  });

  // ---- changes whose reply is lost

  const at = (path) => `/app/thinking/api/${path}`;
  const changeEvent = (p, id, checked) => {
    const el = p.byId(id);
    if (checked !== undefined) el.checked = checked;
    p.doc.dispatch(el, { type: 'change' });
  };
  const typeInto = (p, id, value) => {
    p.byId(id).value = value;
    p.doc.dispatch(p.byId(id), { type: 'input' });
  };
  const shows = (p, id) => { const el = p.byId(id); return Boolean(el) && !el.hidden && !el.closest('[hidden]'); };
  // What the owner reads there.
  const lineOf = (id) => (p) => (shows(p, id) ? p.byId(id).textContent : '');
  const modelUnasked = (p) => p.window.JournalI18n.render('journal.window.thinking.endpoint.model.image.unchecked', [['reason', 'unavailable'], ['model_name', 'lab']]);
  const settingRefused = { status: 400, body: { error: 'that setting stays as it was.', reason_code: 'invalid_config_value' } };
  const readyLocal = clone(localProviders);
  readyLocal.active_lane = Object.assign({}, readyLocal.active_lane, { lane: 'none' });
  readyLocal.provider_status = Object.assign({}, readyLocal.provider_status, { local: { generate_ready: true, issues: [], selected: false } });
  const failedRuntime = Object.assign(clone(local.get(at('local/runtime')) || {}), {
    status: 'failed', phase: 'failed', reason_code: 'launch-budget-exhausted', health_revision: 4, retry_revision: 1, retry_pending: false, can_retry: true, poll: false, desired_fingerprint_sha256: 'print',
  });
  // What the journal says from the press until its supervisor takes the request:
  // the failure is still the last thing that was written down.
  const retryAsked = (from = failedRuntime) => Object.assign(clone(from), { retry_revision: from.retry_revision + 1, retry_pending: true, can_retry: false, poll: true });
  const savedSchedule = {
    mode: 'deferred',
    gate: { time_window: { enabled: true, start: '02:00', end: '06:00' }, display_powersave: { enabled: false } },
    unload_when_idle: true,
    pause_on_battery: false,
    host: { os: 'windows', has_battery: false }, status: {}, awake_note: '',
  };
  const setupStatus = (state, extra = {}) => Object.assign(clone(local.get(at('local/bootstrap/status')) || {}), { install_state: state, attempt_id: null, revision: 3 }, extra);

  // Every change thinking can make. `journal` is what is saved before it, `gets`
  // answers the reads from that, `commit` saves the change, and `done` is what
  // the owner sees once it is saved, or `seen` when that comes long after the
  // press. `line` is where a failure is told, `kept` what they had typed, `asks`
  // a change that isn't sent again without a yes, and `again` one whose saved
  // state could be somebody else's, so that a new press always sends it.
  const changes = {
    'save a key': {
      address: '#byo-setup', phase: 'none', write: `PUT ${at('keys')}`,
      journal: () => ({ keys: clone(noKeys) }),
      gets: { [`GET ${at('keys')}`]: (j) => j.keys, [`POST ${at('keys/check')}`]: () => ({ valid: true }) },
      commit: (j) => { j.keys = clone(validOpenai); },
      reply: (j) => j.keys,
      before: async (p) => { await pressFrom(p, p.q('[data-byo-provider="openai"]'), 500); p.byId('byoKeyInput').value = 'sk-lab'; },
      control: 'byoSaveKey',
      done: (p) => shows(p, 'byoModelPanel') && p.byId('byoKeyInput').value === '',
      line: lineOf('byoKeyStatus'),
      kept: (p) => p.byId('byoKeyInput').value === 'sk-lab' && shows(p, 'byoPastePanel'),
      refusal: settingRefused,
      again: true,
    },
    'clear a key': {
      address: '#byo-setup', phase: 'byo_cloud', write: `PUT ${at('keys')}`,
      journal: () => ({ keys: clone(byoKeys), providers: clone(byoProviders) }),
      gets: { [`GET ${at('keys')}`]: (j) => j.keys, [`GET ${at('providers')}`]: (j) => j.providers },
      commit: (j) => { j.keys = clone(noKeys); j.providers.key_validation = {}; },
      reply: (j) => j.keys,
      before: async (p) => { await pressFrom(p, p.q('[data-byo-provider="openai"]'), 500); await pressFrom(p, 'byoDifferentKey', 500); await pressFrom(p, 'byoClearKey', 200); },
      control: 'byoClearKeyConfirmBtn',
      done: (p) => !shows(p, 'byoClearKeyConfirm') && p.byId('byoClearKey').disabled && shows(p, 'byoPastePanel'),
      line: lineOf('byoKeyStatus'),
      refusal: settingRefused,
    },
    'use a model': {
      address: '#byo-setup', phase: 'byo_cloud', write: `PUT ${at('providers')}`,
      journal: () => ({ providers: clone(byoProviders) }),
      gets: { [`GET ${at('providers')}`]: (j) => j.providers, [`POST ${at('validate-model')}`]: () => ({ valid: true }) },
      commit: (j, body) => {
        j.providers.active = { provider: body.provider, model: body.model };
        j.providers.byo_models = Object.assign({}, j.providers.byo_models, { [body.provider]: body.model });
      },
      reply: (j) => j.providers,
      before: async (p) => { await pressFrom(p, p.q('[data-byo-provider="openai"]'), 500); typeInto(p, 'byoModelInput', 'gpt-lab'); },
      control: 'byoModelSave',
      done: (p) => shownSections(p).includes('main'),
      line: lineOf('byoModelStatus'),
      kept: (p) => p.byId('byoModelInput').value === 'gpt-lab',
      refusal: settingRefused,
    },
    'let a model think': {
      address: '#byo-setup', phase: 'byo_cloud', write: 'PUT /app/settings/api/config',
      journal: () => ({ providers: Object.assign(clone(byoProviders), { byo_thinking_budget: 0 }) }),
      gets: { [`GET ${at('providers')}`]: (j) => j.providers },
      commit: (j, body) => { j.providers.byo_thinking_budget = body.data.byo_thinking_budget; },
      reply: () => ({ ok: true }),
      before: async (p) => { await pressFrom(p, p.q('[data-byo-provider="openai"]'), 500); },
      control: 'byoThinkingToggle',
      press: (p) => changeEvent(p, 'byoThinkingToggle', true),
      done: (p) => p.byId('byoThinkingToggle').checked && p.byId('byoTuningStatus').getAttribute('data-tone') === 'ok',
      unsaved: (p) => !p.byId('byoThinkingToggle').checked,
      line: lineOf('byoTuningStatus'),
      refusal: settingRefused,
    },
    'save the schedule': {
      address: '#local-setup', phase: 'bundled_local', write: 'PUT /app/settings/api/config',
      journal: () => ({ schedule: clone(savedSchedule) }),
      gets: { [`GET ${at('schedule')}`]: (j) => j.schedule, [`GET ${at('local/availability')}`]: () => ({ available: true, reason_code: 'ready' }), [`GET ${at('local/bootstrap/status')}`]: () => setupStatus('installed') },
      commit: (j, body) => { j.schedule = Object.assign({}, j.schedule, body.data); },
      reply: () => ({ ok: true }),
      before: (p) => { typeInto(p, 'localScheduleWindowEnd', '05:30'); },
      control: 'localScheduleSave',
      done: (p) => p.byId('localScheduleStatus').getAttribute('data-tone') === 'ok' && p.byId('localScheduleWindowEnd').value === '05:30',
      line: lineOf('localScheduleStatus'),
      kept: (p) => p.byId('localScheduleWindowEnd').value === '05:30',
      refusal: settingRefused,
    },
    'turn on local': {
      address: '#local-setup', phase: 'bundled_local', write: `PUT ${at('providers')}`,
      journal: () => ({ providers: clone(readyLocal) }),
      gets: { [`GET ${at('providers')}`]: (j) => j.providers, [`GET ${at('local/runtime')}`]: () => Object.assign(clone(failedRuntime), { status: 'ok', phase: 'ready', can_retry: false }), [`GET ${at('local/availability')}`]: () => ({ available: true, reason_code: 'ready' }), [`GET ${at('local/bootstrap/status')}`]: () => setupStatus('installed') },
      commit: (j) => { j.providers.active_lane.lane = 'local'; j.providers.provider_status.local.selected = true; Object.assign(j.providers.local_runtime, { status: 'starting', phase: 'starting', poll: true }); },
      reply: (j) => j.providers,
      control: 'localActivate',
      done: (p) => !shows(p, 'localActivate') && p.byId('localSetupMessage').getAttribute('data-tone') !== 'error',
      line: lineOf('localSetupMessage'),
      refusal: { status: 400, body: { error: 'clear your own endpoint first.', reason_code: 'invalid_operation_for_state' } },
    },
    'turn on confidential processing': {
      address: '#confidential-setup', phase: 'confidential_inactive', write: `POST ${at('confidential/enable')}`,
      journal: () => ({ providers: clone(confOff) }),
      gets: { [`GET ${at('providers')}`]: (j) => j.providers },
      commit: (j) => { j.providers = clone(confStarting); },
      reply: () => ({ operation: { phase: 'waiting', portal_url: 'https://services.example/consent' } }),
      control: 'confidentialEnable',
      done: (p) => shows(p, 'confidentialLaneOperationLink') && !shows(p, 'confidentialEnable') && p.opened.length === 1,
      seen: (p) => shows(p, 'confidentialLaneOperationLink') && !shows(p, 'confidentialEnable') && p.opened.length === 0,
      line: lineOf('confidentialLaneOperation'),
      asks: true,
      refusal: { status: 400, body: { error: 'this computer can\'t check the hardware.', reason_code: 'invalid_operation_for_state' } },
    },
    'turn off confidential processing': {
      address: '#confidential-setup', phase: 'confidential', write: `POST ${at('confidential/disable')}`,
      journal: () => ({ providers: clone(confProviders) }),
      gets: { [`GET ${at('providers')}`]: (j) => j.providers },
      commit: (j) => { j.providers = clone(confOff); j.providers.active_lane.confidential_enabled = false; },
      reply: () => ({ success: true }),
      before: async (p) => { await pressFrom(p, 'confidentialDisable', 200); },
      control: 'confidentialDisableConfirmBtn',
      done: (p) => shownSections(p).includes('main') && !shows(p, 'confidentialDisableConfirm') && shows(p, 'confidentialOffReceipt'),
      line: lineOf('confidentialLaneOperation'),
    },
    'keep audio at home': {
      address: '#confidential-setup', phase: 'confidential', write: 'PUT /app/settings/api/config',
      journal: () => ({ providers: Object.assign(clone(confProviders), { active_lane: Object.assign({}, confProviders.active_lane, { confidential_audio: true, speech_backend: 'confidential' }) }) }),
      gets: { [`GET ${at('providers')}`]: (j) => j.providers },
      commit: (j, body) => { Object.assign(j.providers.active_lane, { confidential_audio: body.data.confidential_audio, speech_backend: body.data.backend }); },
      reply: () => ({ ok: true }),
      control: 'confidentialAudioToggle',
      press: (p) => changeEvent(p, 'confidentialAudioToggle', false),
      done: (p) => !p.byId('confidentialAudioToggle').checked && p.byId('confidentialLaneOperation').getAttribute('data-tone') !== 'error',
      unsaved: (p) => p.byId('confidentialAudioToggle').checked,
      line: lineOf('confidentialLaneOperation'),
      refusal: settingRefused,
    },
    'save an endpoint': {
      address: '#byo-setup', phase: 'byo_endpoint', write: `POST ${at('local/endpoint')}`,
      journal: () => ({ providers: clone(env.answers('byo_endpoint').get(at('providers'))) }),
      gets: { [`GET ${at('providers')}`]: (j) => j.providers, [`PUT ${at('providers')}`]: (j) => j.providers, [`POST ${at('local/endpoint/check')}`]: () => ({ image_check: { status: 'read' } }) },
      commit: (j) => { j.providers.local_override = { enabled: true, endpoint_url: 'http://127.0.0.1:9', served_model_id: 'lab', credential_configured: true }; },
      reply: (j) => ({ success: true, local_endpoint: j.providers.local_override }),
      before: async (p) => {
        await pressFrom(p, 'byoModeEndpoint', 500);
        p.byId('localEndpointUrl').value = ' HTTP://127.0.0.1:9/v1/ ';
        p.byId('localEndpointModel').value = 'lab ';
        p.byId('localEndpointCredential').value = 'secret';
      },
      control: 'localEndpointSave',
      done: (p) => shownSections(p).includes('main') && p.byId('localEndpointCredential').value === '',
      // Its model isn't asked by itself then.
      unlocked: (p) => p.byId('localEndpointStatus').textContent === modelUnasked(p) && p.byId('localEndpointCredential').value === '',
      line: lineOf('localEndpointStatus'),
      kept: (p) => p.byId('localEndpointUrl').value === ' HTTP://127.0.0.1:9/v1/ ' && p.byId('localEndpointModel').value === 'lab ' && p.byId('localEndpointCredential').value === 'secret',
      refusal: settingRefused,
      again: true,
    },
    'clear an endpoint': {
      address: '#byo-setup', phase: 'byo_endpoint', write: `DELETE ${at('local/endpoint')}`,
      journal: () => ({ providers: clone(env.answers('byo_endpoint').get(at('providers'))) }),
      gets: { [`GET ${at('providers')}`]: (j) => j.providers },
      commit: (j) => { j.providers.local_override = { enabled: false, endpoint_url: '', served_model_id: '', credential_configured: false }; },
      reply: (j) => ({ success: true, local_endpoint: j.providers.local_override }),
      before: async (p) => { await pressFrom(p, 'byoModeEndpoint', 500); await pressFrom(p, 'localEndpointClear', 200); },
      control: 'localEndpointClearConfirmBtn',
      done: (p) => !shows(p, 'localEndpointClearConfirm') && p.byId('localEndpointStatus').getAttribute('data-tone') === 'ok',
      line: lineOf('localEndpointStatus'),
      refusal: { status: 400, body: { error: 'turn off confidential processing first.', reason_code: 'invalid_operation_for_state' } },
    },
    'start local setup': {
      address: '#local-setup', phase: 'none', write: `POST ${at('local/bootstrap')}`,
      journal: () => ({ setup: setupStatus('idle') }),
      gets: { ...notInstalled, [`GET ${at('local/bootstrap/status')}`]: (j) => j.setup },
      commit: (j) => { j.setup = setupStatus('downloading', { attempt_id: 'attempt-9', revision: 4 }); },
      reply: (j) => j.setup,
      control: 'localBootstrap',
      done: (p) => shows(p, 'localCancel') && !shows(p, 'localBootstrap') && p.byId('localSetupMessage').getAttribute('data-tone') !== 'error',
      line: lineOf('localSetupMessage'),
      asks: true,
      refusal: { status: 400, body: { error: 'this computer can\'t run it.', reason_code: 'host_ineligible' } },
    },
    'cancel local setup': {
      address: '#local-setup', phase: 'none', write: `POST ${at('local/bootstrap/cancel')}`,
      journal: () => ({ setup: setupStatus('downloading', { attempt_id: 'attempt-9' }) }),
      gets: { ...notInstalled, [`GET ${at('local/bootstrap/status')}`]: (j) => j.setup },
      commit: (j) => { j.setup = setupStatus('idle', { revision: 5 }); },
      reply: (j) => j.setup,
      control: 'localCancel',
      done: (p) => shows(p, 'localBootstrap') && !shows(p, 'localCancel') && p.byId('localSetupMessage').getAttribute('data-tone') !== 'error',
      line: lineOf('localSetupMessage'),
    },
    'retry the local model': {
      address: '#local-setup', phase: 'bundled_local', write: `POST ${at('local/runtime/retry')}`,
      journal: () => ({ runtime: clone(failedRuntime) }),
      gets: {
        [`GET ${at('local/runtime')}`]: (j) => j.runtime,
        [`GET ${at('providers')}`]: (j) => Object.assign(clone(localProviders), { active_lane: Object.assign({}, localProviders.active_lane, { lane: 'local' }), local_runtime: j.runtime }),
        [`GET ${at('local/availability')}`]: () => ({ available: true, reason_code: 'ready' }), [`GET ${at('local/bootstrap/status')}`]: () => setupStatus('installed'),
      },
      commit: (j) => { j.runtime = retryAsked(); },
      reply: (j) => j.runtime,
      control: 'localRuntimeRetry',
      done: (p) => !shows(p, 'localRuntimeRetry') && p.byId('localSetupMessage').getAttribute('data-tone') !== 'error',
      line: lineOf('localSetupMessage'),
    },
    'finish signing in': {
      address: '#byo-setup', phase: 'none', storage: { 'solstone.thinking.chatgptAttempt': ATTEMPT }, write: `POST ${at('chatgpt/sign-in/attempt-1/finish')}`,
      journal: () => ({ attempt: { state: 'pending' }, status: { signed_in: false } }),
      gets: { [`GET ${at('chatgpt/sign-in/attempt-1')}`]: (j) => j.attempt, [`GET ${at('chatgpt/status')}`]: (j) => j.status, [`GET ${at('chatgpt/models')}`]: () => models },
      commit: (j) => { j.attempt = { state: 'signed_in' }; j.status = signedIn; },
      reply: () => ({ reason: 'signed_in' }),
      before: (p) => { p.byId('chatgptRedirectUrl').value = 'http://localhost:1455/auth/callback?code=lab'; },
      control: 'chatgptFinish',
      done: (p) => shows(p, 'chatgptPanel') && p.byId('chatgptRedirectUrl').value === '',
      line: lineOf('chatgptPendingNotice'),
      kept: (p) => shows(p, 'chatgptPending') && p.byId('chatgptRedirectUrl').value === 'http://localhost:1455/auth/callback?code=lab',
      asks: true,
    },
    'sign out': {
      address: '#byo-setup', phase: 'none', write: `POST ${at('chatgpt/sign-out')}`,
      journal: () => ({ status: signedIn }),
      gets: { [`GET ${at('chatgpt/status')}`]: (j) => j.status, [`GET ${at('chatgpt/models')}`]: () => models },
      commit: (j) => { j.status = { signed_in: false }; },
      reply: () => ({ revoked: true }),
      before: async (p) => { await pressFrom(p, 'chatgptCardManage', 1000); },
      control: 'chatgptSignOut',
      done: (p) => shows(p, 'chatgptCardContinue') && !shows(p, 'chatgptPanel') && p.byId('chatgptCardStatus').textContent !== spoken.sign_out_failed,
      line: lineOf('chatgptModelStatus'),
      kept: (p) => p.qa('#chatgptModelChoices input').length === 1,
      refusal: { status: 500, body: { reason_code: 'storage_error' }, says: 'sign_out_failed' },
    },
    'use a ChatGPT model': {
      address: '#byo-setup', phase: 'none', write: `PUT ${at('providers')}`,
      journal: () => ({ providers: clone(env.answers('none').get(at('providers'))) }),
      gets: { [`GET ${at('providers')}`]: (j) => j.providers, [`GET ${at('chatgpt/status')}`]: () => signedIn, [`GET ${at('chatgpt/models')}`]: () => models },
      commit: (j) => { j.providers.active = { provider: 'chatgpt', model: 'gpt-lab' }; j.providers.active_lane = Object.assign({}, j.providers.active_lane, { lane: 'byo' }); },
      reply: (j) => j.providers,
      before: async (p) => { await pressFrom(p, 'chatgptCardManage', 1000); const pick = p.q('#chatgptModelChoices input'); pick.checked = true; p.doc.dispatch(pick, { type: 'change' }); },
      control: 'chatgptUseModel',
      done: (p) => shows(p, 'chatgptPlanRow') && p.byId('chatgptModelStatus').textContent === '',
      line: lineOf('chatgptModelStatus'),
      kept: (p) => p.q('#chatgptModelChoices input').checked,
      refusal: { status: 400, body: { error: 'x', reason_code: 'model_not_found' }, says: 'model_not_found' },
    },
    'start over with ChatGPT': {
      address: '#byo-setup', phase: 'none', write: `POST ${at('chatgpt/sign-out')}`,
      journal: () => ({ status: { signed_in: false, plan_usage_declined: true } }),
      gets: { [`GET ${at('chatgpt/status')}`]: (j) => j.status, [`POST ${at('chatgpt/sign-in')}`]: () => ({ attempt_id: 'attempt-1', authorize_url: 'https://auth.example/authorize' }), [`GET ${at('chatgpt/sign-in/attempt-1')}`]: () => ({ state: 'pending' }) },
      commit: (j) => { j.status = { signed_in: false }; },
      reply: () => ({ revoked: true }),
      press: async (p) => { await pressFrom(p, 'chatgptCardStartOver', 200); p.press(p.byId('chatgptCardUnlinkConfirmBtn')); },
      control: 'chatgptCardUnlinkConfirmBtn',
      done: (p) => shows(p, 'chatgptPending') && p.reserved.filter((w) => w.href !== 'about:blank').length === 1,
      seen: (p) => shows(p, 'chatgptCardContinue') && p.reserved.every((w) => w.href === 'about:blank'),
      line: lineOf('chatgptCardStatus'),
    },
  };

  // The sentences a ChatGPT notice picks from, each saying which it is.
  const spoken = Object.fromEntries(['sign_out_failed', 'sign_in_failed', 'model_not_found', 'save_refused', 'finish_refused', 'poll_failed', 'pending_status', 'revoke_unconfirmed', 'plan_usage_not_granted', 'unfinished', 'saved_unlogged']
    .map((key) => [key, `says ${key}`]));

  // Thinking on a journal that saves what it is told. `mode` is what becomes of
  // the reply to the next change.
  async function lossy(change) {
    const j = change.journal();
    const [method, url] = change.write.split(' ');
    const overrides = {};
    for (const [key, value] of Object.entries(change.gets)) {
      overrides[key] = () => { const answer = typeof value === 'function' ? value(j) : value; return answer === undefined ? undefined : clone(answer); };
    }
    // The first read, and the read after it, hold the same saved state.
    overrides[`GET ${at('state')}`] = () => {
      const first = clone(env.answers(change.phase).get(at('state')));
      if (j.providers) first.providers = clone(j.providers);
      if (j.keys) first.keys = clone(j.keys);
      first.copy = Object.assign({}, first.copy, { byo_setup: Object.assign({}, first.copy?.byo_setup, { chatgpt: spoken, tuning: { saved: 'says saved' } }) });
      return first;
    };
    const t = { mode: 'ok', sent: 0, commits: 0, asked: 0, yes: null, bodies: [] };
    const p = await boot(env, `/app/thinking/${change.address}`, { phase: change.phase, storage: change.storage, overrides });
    p.window.SolQuestion = { ask: async () => { t.asked += 1; t.meanwhile?.(); return t.yes; } };
    t.settled = [];
    const { settled } = p.window.SolWrites;
    p.window.SolWrites.settled = (view, subject) => { t.settled.push(subject); settled(view, subject); };
    // The limit of a change is told by the time of day, which has to pass with the clock.
    const began = Date.now() - p.clock.now();
    t.timed = () => { vm.runInContext('Date', p.context).now = () => began + p.clock.now(); };
    const commit = (body) => { t.commits += 1; change.commit(j, body); };
    p.holds.push((call) => {
      if (call.method !== method || call.url.split('?')[0] !== url) return false;
      t.sent += 1;
      const body = call.body ? JSON.parse(call.body) : {};
      t.bodies.push(call.body || '');
      Promise.resolve().then(() => {
        if (t.mode === 'ok' || t.mode.startsWith('commit')) commit(body);
        if (t.mode === 'ok') call.answer(change.reply(j));
        else if (t.mode === 'commit, then a 500') call.answer({ error: 'boom', reason_code: 'settings_operation_failed' }, 500);
        else if (t.mode === 'commit, then half a reply') call.cut();
        else if (t.mode === 'refused') call.answer(change.refusal.body, change.refusal.status);
        else if (t.mode === 'revoked') call.answer({ error: 'this device was removed.', reason_code: 'pl_revoked' }, 403);
        else if (t.mode === 'twice' || t.mode === 'busy') { if (t.mode === 'twice') commit(body); call.answer({ error: 'busy', reason_code: t.code }, /busy$/.test(t.code) ? 409 : 400); }
        else if (t.mode === 'held') Object.assign(t, { made: () => commit(body), reply: () => call.answer(change.reply(j)), answer: () => { commit(body); call.answer(change.reply(j)); }, refuse: () => call.answer(change.refusal.body, change.refusal.status) });
        else call.fail(new TypeError('Failed to fetch'));
      });
      if (t.mode === 'late') t.land = () => commit(body);
      return true;
    });
    if (change.before) await change.before(p);
    t.press = async (ms = 3000) => {
      if (change.press) await change.press(p);
      else {
        p.byId(change.control).focus();
        p.press(p.byId(change.control));
      }
      await run(p, ms);
    };
    t.free = () => !shows(p, change.control) || p.byId(change.control).getAttribute('aria-busy') === null && !p.byId(change.control).disabled
      && p.byId(change.control).getAttribute('aria-disabled') !== 'true';
    return { p, t, j };
  }

  for (const [name, change] of Object.entries(changes)) {
    for (const mode of ['ok', 'commit, then a 500', 'commit, then half a reply', 'commit, then no answer']) {
      await test(`${name}: ${mode} ends as done, sent once`, async () => {
        const { p, t } = await lossy(change);
        t.mode = mode;
        await t.press();
        assert.ok(t.sent === 1 && t.commits === 1, `sent once (${t.sent}), saved once (${t.commits})`);
        assert.ok(change.done(p), `it shows as done (${change.line(p)})`);
        assert.ok(t.asked === 0, 'nothing is asked');
      });
    }

    await test(`${name}: no answer and nothing saved is said to be unconfirmed, keeps what was typed, and is free to press again`, async () => {
      const { p, t } = await lossy(change);
      t.mode = 'never';
      await t.press();
      const unsure = p.window.SolWrites.unsettledText('unconfirmed');
      assert.strictEqual(t.sent, 1);
      assert.ok(change.line(p).includes(unsure), `the shared sentence, not "${change.line(p)}"`);
      assert.ok(!change.done(p), 'nothing shows as done');
      if (change.kept) assert.ok(change.kept(p), 'what was typed or picked stays');
      if (change.unsaved) assert.ok(change.unsaved(p), 'the control shows what is saved');
      assert.ok(t.free(), 'the control can be used');
      if (change.asks) {
        await t.press();
        assert.ok(t.asked === 1 && t.sent === 1, `nothing goes again without a yes (asked ${t.asked}, sent ${t.sent})`);
        t.yes = true;
      }
      t.mode = 'ok';
      await t.press();
      assert.ok(t.asked === (change.asks ? 2 : 0) && t.sent === 2, `it goes again (asked ${t.asked}, sent ${t.sent})`);
      assert.ok(change.done(p), `and is done (${change.line(p)})`);
    });

    await test(`${name}: one that lands after it was called unconfirmed is found by the next press, which sends nothing`, async () => {
      const { p, t } = await lossy(change);
      t.mode = 'late';
      await t.press();
      assert.ok(!change.done(p), 'not done yet');
      t.land();
      t.mode = 'ok';
      await t.press();
      assert.ok(t.sent === (change.again ? 2 : 1) && t.commits === t.sent && t.asked === 0, `sent once (${t.sent}, asked ${t.asked})`);
      assert.ok(change.done(p), `it shows as done (${change.line(p)})`);
    });

    await test(`${name}: one that lands after it was called unconfirmed is shown without a press, and leaves nothing open`, async () => {
      const { p, t } = await lossy(change);
      t.mode = 'late';
      await t.press();
      assert.ok(p.storageMap.has('solstone.openWrites'), 'it is open');
      p.doc.activeElement.blur?.();
      t.land();
      await run(p, 36000);
      assert.ok((change.seen || change.done)(p), `it shows (${change.line(p)})`);
      assert.ok(!change.line(p).includes(p.window.SolWrites.unsettledText('unconfirmed')), 'nobody is unsure any more');
      assert.ok(t.sent === 1 && !p.storageMap.has('solstone.openWrites'), 'and nothing is open');
    });

    for (const how of ['answer', 'refuse'].filter((one) => one === 'answer' || change.refusal)) {
      await test(`${name}: a reply that comes long after it was given up on is drawn like any other (${how})`, async () => {
        const { p, t } = await lossy(change);
        t.mode = 'held';
        t.timed();
        await t.press(125000);
        assert.ok(change.line(p).includes(p.window.SolWrites.unsettledText('unconfirmed')), `unconfirmed first (${change.line(p)})`);
        t[how]();
        await run(p, 3000);
        assert.ok(!change.line(p).includes(p.window.SolWrites.unsettledText('unconfirmed')), 'nobody is unsure any more');
        if (how === 'answer') assert.ok((change.seen || change.done)(p), `it shows (${change.line(p)})`);
        else {
          const says = change.refusal.says ? spoken[change.refusal.says] : change.refusal.body.error;
          assert.ok(change.line(p).includes(says), `"${says}", not "${change.line(p)}"`);
        }
        assert.ok(t.sent === 1 && t.free(), 'sent once, and free');
      });
    }

    if (change.refusal) {
      await test(`${name}: a refusal is told in the journal's words, and not as unconfirmed`, async () => {
        const { p, t } = await lossy(change);
        t.mode = 'refused';
        await t.press();
        const says = change.refusal.says ? spoken[change.refusal.says] : change.refusal.body.error;
        assert.ok(change.line(p).includes(says), `"${says}", not "${change.line(p)}"`);
        assert.ok(t.sent === 1 && t.free(), 'sent once, and free');
        if (change.kept) assert.ok(change.kept(p), 'what was typed or picked stays');
      });
    }

    await test(`${name}: one that never left says so, keeps what was typed, and is free to press again`, async () => {
      const { p, t } = await lossy(change);
      const { settle: settled } = p.window.SolWrites;
      p.window.SolWrites.settle = async () => ({ state: 'not_sent' });
      await t.press();
      assert.ok(t.sent === 0 && change.line(p).includes(p.window.SolWrites.unsettledText('not_sent')), `the shared sentence, not "${change.line(p)}"`);
      assert.ok(t.free() && !change.done(p), 'nothing shows as done, and the control can be used');
      if (change.kept) assert.ok(change.kept(p), 'what was typed or picked stays');
      p.window.SolWrites.settle = settled;
      await t.press();
      assert.ok(t.sent === 1 && change.done(p), `the next press goes (${change.line(p)})`);
    });

    await test(`${name}: a reply that access was taken away asks the journal whether it was, and claims nothing`, async () => {
      const { p, t } = await lossy(change);
      t.mode = 'revoked';
      await t.press();
      assert.ok(p.reads('/api/shell').length === 1, 'access is checked once');
      assert.ok(t.sent === 1 && !change.done(p), 'nothing shows as done');
      assert.ok(!change.line(p).includes(p.window.SolWrites.unsettledText('unconfirmed')), 'it isn\'t called unconfirmed');
    });
  }

  for (const mode of ['ok', 'never', 'refused']) {
    await test(`a turn-on that was being followed still is after a choice about audio (${mode})`, async () => {
      const audio = changes['keep audio at home'];
      const { p, t } = await lossy(Object.assign({}, audio, { journal: () => {
        const j = audio.journal();
        j.providers.active_lane.confidential_operation = { phase: 'waiting', portal_url: 'https://services.example/consent' };
        return j;
      } }));
      t.mode = mode;
      await t.press(9000);
      const asked = p.reads(at('providers')).length;
      await run(p, 9000);
      assert.ok(t.sent === 1 && p.reads(at('providers')).length > asked + 1, `it is asked for (${p.reads(at('providers')).length - asked})`);
    });
  }

  // ---- what a read shows was there before, or was somebody else's

  const unconfirmed = (p) => p.window.SolWrites.unsettledText('unconfirmed');
  const unsent = (p) => p.window.SolWrites.unsettledText('not_sent');
  const endpointSaved = (p) => p.window.JournalI18n.render('journal.window.thinking.window.state.text.endpoint.saved');
  const endedTurnOn = () => { const next = clone(confOff); next.active_lane.confidential_operation = { phase: 'repair_needed' }; return next; };
  const already = {
    'turn on confidential processing': ['a turn-on that ended elsewhere since the page was drawn', (j) => { j.providers = endedTurnOn(); }],
    'start local setup': ['a setup that failed elsewhere since the page was drawn', (j) => { j.setup = setupStatus('failed', { revision: 9 }); }],
    'save an endpoint': ['the same endpoint, saved elsewhere with a credential since the page was drawn,', (j) => { changes['save an endpoint'].commit(j); }],
    'start over with ChatGPT': ['an account that was forgotten elsewhere since the page was drawn', (j) => { j.status = { signed_in: false }; }],
  };
  for (const [name, [what, elsewhere]] of Object.entries(already)) {
    await test(`${what} isn't told as this press's`, async () => {
      const { p, t, j } = await lossy(changes[name]);
      elsewhere(j);
      t.mode = 'never';
      await t.press();
      assert.ok(t.sent === 1 && changes[name].line(p).includes(unconfirmed(p)), `unconfirmed (${changes[name].line(p)})`);
      assert.ok(p.opened.length === 0 && p.reserved.every((w) => w.href === 'about:blank'), 'and no window opens for it');
    });
  }

  const replaced = Object.assign({}, changes['save a key'], {
    journal: () => ({ keys: clone(validOpenai) }),
    before: async (p) => {
      await pressFrom(p, p.q('[data-byo-provider="openai"]'), 500);
      if (!shows(p, 'byoPastePanel')) await pressFrom(p, 'byoDifferentKey', 500);
      p.byId('byoKeyInput').value = 'sk-new';
    },
  });
  await test('a key put in another\'s place isn\'t told as saved because the one that is there was checked again', async () => {
    const { p, t, j } = await lossy(replaced);
    t.mode = 'never';
    p.holds.unshift((call) => {
      if (call.method === 'PUT' && call.url === at('keys')) j.keys.key_validation.openai.timestamp = '2026-11-14T13:00:00Z';
      return false;
    });
    await t.press();
    assert.ok(t.sent === 1 && replaced.line(p).includes(unconfirmed(p)), `unconfirmed (${replaced.line(p)})`);
    assert.strictEqual(p.byId('byoKeyInput').value, 'sk-new');
    t.mode = 'ok';
    await t.press();
    assert.ok(t.sent === 2 && t.asked === 0 && shows(p, 'byoModelPanel'), 'and goes again when pressed');
  });

  // ---- a press that sent nothing, because the one before it was done

  const swallowed = {
    // Its own line says that it isn't on, and to turn it on again.
    'turn on confidential processing': [(j) => { j.providers = endedTurnOn(); }, (p) => p.context.window.JournalI18n.render('journal.window.thinking.copy.turning.it.on.didn.t.finish')],
    'start local setup': [(j) => { j.setup = setupStatus('failed', { revision: 5, attempt_id: 'attempt-9' }); }, unsent],
  };
  for (const [name, [ended, says]] of Object.entries(swallowed)) {
    await test(`${name}: when the one before it was done and is over, the press says that it sent nothing, and the next one goes`, async () => {
      const { p, t, j } = await lossy(changes[name]);
      t.mode = 'late';
      await t.press();
      ended(j);
      t.mode = 'ok';
      await t.press();
      assert.ok(t.sent === 1 && t.asked === 0 && p.opened.length === 0, `nothing went (${t.sent}, asked ${t.asked})`);
      assert.ok(changes[name].line(p).includes(says(p)), `and it says so (${changes[name].line(p)})`);
      await t.press();
      assert.ok(t.sent === 2 && t.asked === 0 && changes[name].done(p), `the next goes (${t.sent}, ${changes[name].line(p)})`);
    });
  }

  // ---- an owner who has gone on when the reply comes

  await test('a refusal that comes after the owner has gone to another page is told as a notice', async () => {
    const { p, t } = await lossy(changes['save the schedule']);
    t.mode = 'held';
    t.timed();
    await t.press(70000);
    p.byId('localScheduleStatus').textContent = '';
    t.refuse();
    await run(p, 2000);
    assert.deepStrictEqual(p.notices.map((notice) => notice.title), [settingRefused.body.error]);
  });

  for (const [name, change] of Object.entries(changes).filter(([, { refusal }]) => refusal)) {
    await test(`${name}: refused once the owner is on another page, where its line can't be read, is told there`, async () => {
      const { p, t } = await lossy(change);
      t.mode = 'held';
      t.timed();
      await t.press(125000);
      assert.ok(change.line(p).includes(unconfirmed(p)), `unconfirmed first (${change.line(p)})`);
      p.window.history.pushState(null, '', `#runs/${RUN_DAY}`);
      p.window.fire({ type: 'hashchange' });
      await settle();
      assert.ok(shownSections(p).includes('runs') && p.notices.length === 0, 'runs is open, and nothing is told yet');
      t.refuse();
      await run(p, 3000);
      assert.ok(p.notices.length === 1 && p.window.location.hash === `#runs/${RUN_DAY}`, `told once, and the owner stays (${p.notices.length})`);
      if (!change.refusal.says) assert.strictEqual(p.notices[0].title, change.refusal.body.error);
    });
  }

  // What the page says of a key that is saved and works.
  const keyWorks = (p) => {
    const at = p.window.JournalClock.formatInstant(validOpenai.key_validation.openai.timestamp, { year: 'numeric', month: 'short', day: 'numeric' });
    return p.window.JournalI18n.render('journal.window.thinking.keys.worked.date', [['provider_name', 'GPT'], ['checked_at', at]]);
  };
  await test('a key that turns out saved leaves an owner who is typing another where they are', async () => {
    const { p, t } = await lossy(changes['save a key']);
    t.mode = 'held';
    t.timed();
    await t.press(125000);
    p.byId('byoKeyInput').focus();
    p.byId('byoKeyInput').value = 'sk-next';
    t.answer();
    await run(p, 3000);
    assert.ok(shows(p, 'byoPastePanel') && p.byId('byoKeyInput').value === 'sk-next', 'what is typed stays');
    assert.strictEqual(p.byId('byoKeyStatus').textContent, keyWorks(p));
  });

  await test('a model that turns out saved is told to an owner who is typing another', async () => {
    const { p, t } = await lossy(changes['use a model']);
    t.mode = 'held';
    t.timed();
    await t.press(125000);
    p.byId('byoModelInput').focus();
    p.byId('byoModelInput').value = 'gpt-next';
    t.answer();
    await run(p, 3000);
    assert.ok(shows(p, 'byoModelPanel') && p.byId('byoModelInput').value === 'gpt-next', 'what is typed stays');
    assert.deepStrictEqual(p.notices.map((notice) => [notice.title, notice.message]), [['gpt-lab', 'says saved']]);
  });

  // ---- a press that never went

  for (const name of ['turn on confidential processing', 'start local setup', 'save an endpoint']) {
    const change = changes[name];
    const isRead = (call) => call.method === 'GET' && (call.url.startsWith(at('providers')) || call.url.startsWith(at('local/bootstrap/status')));
    await test(`${name}: when what is there can't be read first, nothing is sent and the line says so`, async () => {
      const { p, t } = await lossy(change);
      const quiet = deaf(p, isRead);
      await t.press(12000);
      assert.ok(t.sent === 0 && change.line(p).includes(unsent(p)) && t.free(), `sent ${t.sent}, ${change.line(p)}`);
      quiet.back();
      await t.press();
      assert.ok(t.sent === 1 && t.asked === 0 && change.done(p), `and the next press goes (${change.line(p)})`);
    });

    await test(`${name}: an owner who leaves before it goes is told that it didn't`, async () => {
      const { p, t } = await lossy(change);
      p.holds.unshift(isRead);
      await t.press(500);
      p.leave();
      await settle();
      p.holds.splice(p.holds.indexOf(isRead), 1);
      answerHeld(p, isRead, {});
      await settle();
      assert.strictEqual(t.sent, 0);
      assert.deepStrictEqual(p.notices.map((notice) => notice.title), [unsent(p)]);
    });
  }

  for (const [name, checked] of [['save a key', at('keys/check')], ['use a model', at('validate-model')]]) {
    await test(`${name}: an owner who leaves while it is being checked is told that it wasn't sent`, async () => {
      const { p, t } = await lossy(changes[name]);
      const check = (call) => call.url === checked;
      p.holds.unshift(check);
      await t.press(500);
      p.leave();
      await settle();
      answerHeld(p, check, { valid: true });
      await settle();
      assert.strictEqual(t.sent, 0);
      assert.deepStrictEqual(p.notices.map((notice) => notice.title), [unsent(p)]);
    });
  }

  // ---- a lock

  const addressesRead = (p, since) => p.calls.slice(since).filter((call) => call.method === 'GET').map((call) => call.url.split('?')[0]).sort();
  const sentSince = (p, since) => p.calls.slice(since).filter((call) => call.method !== 'GET').map((call) => `${call.method} ${call.url}`);
  const once = (list) => list.filter((url, i) => list.indexOf(url) === i);
  const settings = ['keys', 'schedule', 'chatgpt/status', 'providers', 'local/bootstrap/status', 'local/runtime', 'local/availability'].map(at);

  for (const [address, prefix] of [['', ''], ['#byo-setup', ''], ['#local-setup', ''], ['#confidential-setup', ''], ['#per-hour', 'pace'], [`#runs/${RUN_DAY}`, `talents/${RUN_DAY}`]]) {
    await test(`a lock with nothing out reads what the page shows once, and leaves it as it was (${address || 'the lanes'})`, async () => {
      const p = await boot(env, `/app/thinking/${address}`, { overrides: { [`GET ${at('schedule')}`]: savedSchedule, [`GET ${at(`talents/${RUN_DAY}`)}`]: runsDay() } });
      await run(p, 1000);
      const drawn = shownSections(p).join();
      const since = p.calls.length;
      p.lock();
      await run(p, 60000);
      assert.deepStrictEqual(addressesRead(p, since), [], 'nothing is asked behind it');
      p.unlock();
      await run(p, 200, 20);
      const read = addressesRead(p, since);
      assert.deepStrictEqual(read, once(read), 'nothing is asked twice');
      const wanted = [...settings, ...(prefix ? [at(prefix)] : [])];
      assert.deepStrictEqual(wanted.filter((url) => !read.includes(url)), [], 'and all of it is asked');
      assert.strictEqual(shownSections(p).join(), drawn);
    });
  }

  await test('after a lock the page shows what was changed elsewhere, and its next change works', async () => {
    const { p, t, j } = await lossy(changes['turn on local']);
    changes['turn on local'].commit(j, { lane: 'local' });
    p.lock();
    p.unlock();
    await run(p, 200, 20);
    assert.ok(changes['turn on local'].done(p), 'what is on by now shows');
    const other = await lossy(changes['save the schedule']);
    other.p.lock();
    other.p.unlock();
    await run(other.p, 200, 20);
    await other.t.press();
    assert.ok(other.t.sent === 1 && other.t.asked === 0 && changes['save the schedule'].done(other.p), changes['save the schedule'].line(other.p));
    assert.strictEqual(t.sent, 0);
  });

  // Where the saved state of a change is read.
  const shownAt = (p, name) => {
    const change = changes[name];
    if (/key/.test(name)) return at('keys');
    if (/schedule/.test(name)) return at('schedule');
    if (/local setup/.test(name)) return at('local/bootstrap/status');
    if (/retry/.test(name)) return at('local/runtime');
    if (/finish signing/.test(name)) return at('chatgpt/sign-in/attempt-1');
    if (/sign out|start over/.test(name)) return at('chatgpt/status');
    return change.gets[`GET ${at('providers')}`] ? at('providers') : '';
  };
  // What can only be told by its reply is not in the journal to be read.
  const replyOnly = ['start signing in', 'save a key again'];

  for (const [name, change] of Object.entries(changes).filter(([one]) => !replyOnly.includes(one))) {
    const seen = change.unlocked || change.seen || change.done;
    for (const behind of [false, true]) {
      await test(`${name}: made before a lock, ${behind ? 'and answered behind it' : 'with no answer yet'}, is shown after it from one read`, async () => {
        const { p, t } = await lossy(change);
        t.mode = 'held';
        await t.press(1500);
        assert.strictEqual(t.sent, 1);
        const line = change.line(p);
        t.made();
        p.lock();
        if (behind) t.reply();
        await run(p, 60000);
        assert.ok(change.line(p) === line && p.notices.length === 0, `nothing is told behind it (${change.line(p)})`);
        const since = p.calls.length;
        p.unlock();
        await run(p, 900, 50);
        const read = addressesRead(p, since);
        // These two look once themselves when they can't be confirmed. What that
        // shows is then drawn from a new read, since the first may be older.
        const looks = ['sign out', 'use a ChatGPT model'].includes(name) ? 2 : 1;
        assert.ok(read.every((url) => read.filter((one) => one === url).length <= looks), `nothing is asked twice (${read.join()})`);
        assert.deepStrictEqual(sentSince(p, since), [], 'and nothing but reads goes by itself');
        assert.ok(read.filter((url) => url === shownAt(p, name)).length === 1, `${shownAt(p, name)} once, not ${read.join()}`);
        assert.ok(seen(p), `it shows as done (${change.line(p)})`);
        assert.ok(!change.line(p).includes(unconfirmed(p)) && t.settled.length === 1, `the question is closed (${t.settled.join()})`);
        assert.ok(t.sent === 1 && t.free() && p.notices.length === 0, `sent once, and free (${t.sent})`);
      });
    }

    await test(`${name}: made only after the unlock, is unconfirmed until the next return`, async () => {
      const { p, t } = await lossy(change);
      t.mode = 'held';
      await t.press(1500);
      p.lock();
      p.unlock();
      await run(p, 900, 50);
      assert.ok(change.line(p).includes(unconfirmed(p)) && t.free(), `unconfirmed, and free (${change.line(p)})`);
      if (change.kept) assert.ok(change.kept(p), 'what was typed or picked stays');
      t.made();
      t.reply();
      await settle();
      assert.ok(change.line(p).includes(unconfirmed(p)) && p.notices.length === 0, 'its late answer tells nothing');
      p.doc.activeElement.blur?.();
      const since = p.calls.length;
      p.lock();
      p.unlock();
      await run(p, 900, 50);
      const read = addressesRead(p, since);
      assert.deepStrictEqual(read, once(read), 'nothing is asked twice');
      assert.deepStrictEqual(sentSince(p, since), [], 'and nothing but reads goes by itself');
      assert.ok(seen(p) && !change.line(p).includes(unconfirmed(p)), `then it shows (${change.line(p)})`);
      assert.ok(t.sent === 1 && t.settled.length === 1, 'sent once, and the question is closed');
    });
  }

  await test('a sign-in that was being started when the page was locked opens nothing afterwards, and can be started again', async () => {
    const starting = Object.assign({}, changes['start over with ChatGPT'], {
      journal: () => ({ status: { signed_in: false } }), before: null, write: `POST ${at('chatgpt/sign-in')}`, commit: () => {}, reply: () => ({ attempt_id: 'attempt-1', authorize_url: 'https://auth.example/authorize' }),
      control: 'chatgptCardContinue', press: (p) => pressFrom(p, 'chatgptCardContinue', 0),
    });
    const { p, t } = await lossy(starting);
    const popup = { closed: false, close() { this.closed = true; } };
    const { reserveBlank } = p.window.solstoneOutside;
    p.window.solstoneOutside.reserveBlank = () => Object.assign(reserveBlank(), { kind: 'popup', popup });
    t.mode = 'held';
    await t.press(1500);
    t.made();
    p.lock();
    t.reply();
    await run(p, 5000);
    p.unlock();
    await run(p, 900, 50);
    assert.ok(popup.closed && p.reserved.every((w) => w.href === 'about:blank') && !shows(p, 'chatgptPending'), 'the address isn\'t used');
    assert.ok(t.free(), 'the button can be used');
    popup.closed = false;
    t.mode = 'ok';
    await t.press();
    assert.ok(starting.done(p) && !popup.closed, 'and starts a new one');
  });

  for (const name of ['turn on confidential processing', 'start local setup', 'save an endpoint', 'save a key', 'start over with ChatGPT']) {
    for (const when of ['behind the lock', 'after the unlock']) {
      await test(`${name}: what is read before it goes comes ${when}, and then it doesn't go`, async () => {
        const change = changes[name];
        const { p, t } = await lossy(change);
        const isRead = (call) => call.method === 'GET' && call.url.split('?')[0] === shownAt(p, name);
        p.holds.unshift(isRead);
        await t.press(500);
        assert.ok(p.calls.some((call) => isRead(call) && !call.settled), 'it is asked for');
        const answer = () => { p.holds.splice(p.holds.indexOf(isRead), 1); answerHeld(p, isRead, clone(change.gets[`GET ${shownAt(p, name)}`]?.(change.journal()) || {})); };
        p.lock();
        if (when === 'behind the lock') answer();
        await run(p, 1000);
        p.unlock();
        await run(p, 50);
        if (when === 'after the unlock') answer();
        await run(p, 3000);
        assert.ok(t.sent === 0 && t.free(), `nothing goes (${t.sent})`);
        assert.ok(change.line(p).includes(unsent(p)) && p.notices.length === 0, `and it says so, once (${change.line(p)}, ${p.notices.length})`);
      });
    }
  }

  await test('a run that was still going at a lock is read once after it, and one that had ended isn\'t', async () => {
    const url = at('run/run-lab-1');
    let run1 = { reason_code: 'talent_run_pending' };
    const p = await boot(env, `/app/thinking/#runs/${RUN_DAY}/entities/run-lab-1`, { overrides: { [`GET ${at(`talents/${RUN_DAY}`)}`]: runsDay(), [`GET ${url}`]: () => clone(run1) } });
    await run(p, 1000);
    const asked = p.reads(url).length;
    assert.ok(asked > 0, 'its page is open');
    run1 = { id: 'run-lab-1', name: 'entities', day: RUN_DAY, events: [] };
    for (const more of [1, 1]) {
      p.lock();
      p.unlock();
      await run(p, 900, 50);
      assert.strictEqual(p.reads(url).length - asked, more);
    }
  });

  // ---- a change made of several requests, with a lock between two of them

  // `held` is the request that is out when the page is locked, and `next` the
  // one that its answer would lead to. `press` is the owner's, `says` what is
  // told of it after the lock, and `again` a press that goes the rest of the way.
  const quotaIsUsed = { valid: false, provider: 'google', model: 'gemini-2.5-flash', reason_code: 'provider_quota_exceeded' };
  const ofLossy = (name, more = {}) => async () => {
    const change = Object.assign({}, changes[name], more);
    const { p, t, j } = await lossy(change);
    // Saved, and then not noted: what follows waits for two reads.
    if (more.unlogged) {
      p.holds.unshift((call) => {
        if (`${call.method} ${call.url}` !== change.write || t.saved) return false;
        t.saved = true;
        change.commit(j, {});
        Promise.resolve().then(() => call.answer({ error: 'saved, and not noted.', reason_code: 'settings_saved_unlogged' }, 500));
        return true;
      });
    }
    return { p, t, j, press: () => t.press(1500), again: () => t.press(3000) };
  };
  const ofKey = (control) => async () => {
    const fx = googleFixture();
    const p = await bootByoModel({
      [`GET ${at('providers')}`]: fx.providers, [`GET ${at('keys')}`]: fx.keys,
      [`POST ${at('validate-keys')}`]: { success: true, key_validation: fx.keys.key_validation },
      [`POST ${at('validate-model')}`]: quotaIsUsed, [`POST ${at('brain/check')}`]: { ok: true, brain: fx.providers.brain },
    });
    return { p, t: {}, press: () => pressFrom(p, control, 1500), again: () => pressFrom(p, control, 3000) };
  };
  const quotaTold = (p) => p.byId('byoModelStatus').textContent === p.window.JournalI18n.render('journal.window.thinking.keys.model.failed.by.reason.v2', [['provider_name', 'Gemini'], ['reason', 'quota'], ['model_name', 'gemini-2.5-flash']]);
  const toCheck = clone(confProviders);
  toCheck.active_lane = Object.assign({}, toCheck.active_lane, { confidential_enabled: true, confidential_provenance_configured: true, confidential_operation: { phase: 'not_verified' }, confidential_attestation: { state: 'stale' } });
  toCheck.brain = Object.assign({}, toCheck.brain, { identity: { lane: 'spp' } });
  const chains = {
    'a key that is checked, then saved': {
      open: ofLossy('save a key'), held: `POST ${at('keys/check')}`, answer: { valid: true }, next: `PUT ${at('keys')}`,
      says: (p) => changes['save a key'].line(p) === unsent(p) && changes['save a key'].kept(p),
    },
    'a model that is tried, then used': {
      open: ofLossy('use a model'), held: `POST ${at('validate-model')}`, answer: { valid: true }, next: `PUT ${at('providers')}`,
      says: (p) => changes['use a model'].line(p) === unsent(p) && changes['use a model'].kept(p),
    },
    'an endpoint that is saved, then switched to': {
      open: ofLossy('save an endpoint', { unlogged: true }), held: `GET ${at('keys')}`, answer: noKeys, next: `PUT ${at('providers')}`,
      says: (p) => changes['save an endpoint'].line(p) === `saved, and not noted.\n${unsent(p)}`,
      again: async (p, { again }) => { typeInto(p, 'localEndpointUrl', 'http://127.0.0.1:9'); typeInto(p, 'localEndpointModel', 'lab'); await again(); },
    },
    'an endpoint that is switched to, then its model checked': {
      open: ofLossy('save an endpoint'), held: `GET ${at('local/availability')}`, answer: {}, next: `POST ${at('local/endpoint/check')}`,
      says: (p) => changes['save an endpoint'].line(p) === modelUnasked(p),
      again: async (p, { again }) => { typeInto(p, 'localEndpointUrl', 'http://127.0.0.1:9'); typeInto(p, 'localEndpointModel', 'lab'); await again(); },
    },
    'a key that is checked again, then its model': {
      open: ofKey('byoCheckAgain'), held: `POST ${at('validate-keys')}`, answer: { success: true, key_validation: googleFixture().keys.key_validation }, next: `POST ${at('validate-model')}`,
      says: (p) => p.byId('byoModelStatus').textContent === unsent(p),
    },
    'a model that is checked again, then what thinks': {
      open: ofKey('byoCheckAgain'), held: `POST ${at('validate-model')}`, answer: quotaIsUsed, next: `POST ${at('brain/check')}`, says: quotaTold,
    },
    'a model that is turned down, then what thinks': {
      open: ofKey('byoModelSave'), held: `POST ${at('validate-model')}`, answer: quotaIsUsed, next: `POST ${at('brain/check')}`, says: quotaTold,
    },
    'a turn-on that is followed, then what thinks': {
      open: async () => {
        const one = await ofLossy('turn on confidential processing')();
        return { ...one, press: async () => { await one.press(); one.j.providers = clone(toCheck); await run(one.p, 3000); } };
      },
      held: `GET ${at('providers')}`, answer: toCheck, next: `POST ${at('brain/check')}`,
      from: ({ j }) => j.providers.active_lane.confidential_operation?.phase === 'not_verified',
      says: (p) => shows(p, 'confidentialRecheck'), again: (p) => pressFrom(p, 'confidentialRecheck', 1000),
    },
    'a ChatGPT account that is forgotten, then signed in to': {
      open: async () => {
        const one = await ofLossy('start over with ChatGPT')();
        return { ...one, press: async () => { await one.press(); one.j.status = { signed_in: false }; } };
      },
      held: `POST ${at('chatgpt/sign-out')}`, answer: { revoked: true }, next: `POST ${at('chatgpt/sign-in')}`,
      says: (p) => changes['start over with ChatGPT'].seen(p) && changes['start over with ChatGPT'].line(p) === '',
      again: (p) => pressFrom(p, 'chatgptCardContinue', 1000),
    },
  };
  for (const [name, chain] of Object.entries(chains)) {
    for (const when of ['no lock', 'behind the lock', 'after the unlock']) {
      await test(`${name}: ${when === 'no lock' ? 'both go with one press' : `with the first answered ${when}, the second takes another press`}`, async () => {
        const one = await chain.open();
        const { p } = one;
        const is = (request) => (call) => `${call.method} ${call.url.split('?')[0]}` === request;
        const went = () => p.calls.filter(is(chain.next)).length;
        const hold = (call) => is(chain.held)(call) && (!chain.from || chain.from(one));
        const before = went();
        p.holds.unshift(hold);
        await one.press();
        assert.ok(p.calls.some((call) => hold(call) && !call.settled) && went() === before, 'the first is out');
        const answer = () => { p.holds.splice(p.holds.indexOf(hold), 1); answerHeld(p, hold, clone(chain.answer)); };
        if (when !== 'no lock') p.lock();
        if (when !== 'after the unlock') answer();
        await run(p, 1000);
        if (when !== 'no lock') p.unlock();
        await run(p, 50);
        if (when === 'after the unlock') answer();
        await run(p, 4000);
        if (when === 'no lock') { assert.strictEqual(went(), before + 1); return; }
        assert.ok(went() === before && p.notices.length === 0, `nothing more goes (${went()}), nor is told elsewhere (${JSON.stringify(p.notices)})`);
        assert.ok(chain.says(p), `it says so (${['byoKeyStatus', 'byoModelStatus', 'localEndpointStatus', 'chatgptCardStatus'].map((id) => p.byId(id).textContent).join('|')})`);
        await (chain.again ? chain.again(p, one) : one.again());
        assert.strictEqual(went(), before + 1);
      });
    }
  }

  for (const [name, reply, where] of [
    ['sign out', { revoked: false, saved_unlogged: true }, 'chatgptCardStatus'],
    ['finish signing in', { reason: 'signed_in', saved_unlogged: true }, 'chatgptModelStatus'],
    ['start over with ChatGPT', { revoked: false, saved_unlogged: true }, 'chatgptPendingNotice'],
  ]) {
    await test(`${name}: saved, and not logged, shows as done and says so`, async () => {
      const change = Object.assign({}, changes[name], { reply: () => reply });
      const { p, t } = await lossy(change);
      await t.press();
      assert.ok(t.sent === 1 && change.done(p), `done with one request (${t.sent})`);
      const says = [reply.revoked === false && spoken.revoke_unconfirmed, spoken.saved_unlogged].filter(Boolean).join(' ');
      assert.strictEqual(p.byId(where).textContent, says);
    });
  }

  // The solstone app opens the sign-in and hands back the address it came to.
  const inTheApp = async () => {
    const { p, t } = await lossy(Object.assign({}, changes['finish signing in'], { storage: undefined, before: null, control: 'chatgptCardContinue',
      gets: { ...changes['finish signing in'].gets, [`POST ${at('chatgpt/sign-in')}`]: () => ({ attempt_id: 'attempt-1', authorize_url: 'https://auth.example/authorize', expected_state: 'lab' }) },
    }));
    const app = {};
    p.window.solstoneOAuthBroker = {
      supportsNativeBroker: () => true, isSameMachineBrowser: () => false, cancelActive: () => {},
      run: ({ start, finish }) => new Promise((resolve, reject) => {
        app.ready = () => start({ redirectUri: 'http://127.0.0.1:9/auth/callback' }).then((attempt) => {
          app.back = (callbackUrl) => finish({ attemptId: attempt.attemptId, callbackUrl }).then(resolve, reject);
        }, reject);
      }),
    };
    const starts = () => p.calls.filter((call) => call.method === 'POST' && call.url === at('chatgpt/sign-in')).length;
    await pressFrom(p, 'chatgptCardContinue', 500);
    return { p, t, app, starts };
  };
  for (const when of ['behind the lock', 'after the unlock']) {
    const over = async (p, answer) => {
      p.lock();
      if (when === 'behind the lock') answer();
      await run(p, 1000);
      p.unlock();
      await run(p, 50);
      if (when === 'after the unlock') answer();
      await run(p, 2000);
    };
    await test(`a sign-in the app is ready for only ${when} isn't started, and the next press starts one`, async () => {
      const { p, app, starts } = await inTheApp();
      await over(p, () => app.ready());
      assert.ok(starts() === 0 && p.byId('chatgptCardStatus').textContent === spoken.sign_in_failed, `${starts()}, ${p.byId('chatgptCardStatus').textContent}`);
      await pressFrom(p, 'chatgptCardContinue', 500);
      app.ready();
      await run(p, 1000);
      assert.ok(starts() === 1 && shows(p, 'chatgptPending'), 'started');
    });

    await test(`an address the app hands back ${when} is held for the owner's press, and never shown`, async () => {
      const { p, t, app } = await inTheApp();
      app.ready();
      await run(p, 1000);
      assert.ok(shows(p, 'chatgptPending'), 'the sign-in is open');
      const back = 'http://127.0.0.1:9/auth/callback?code=lab';
      await over(p, () => app.back(back));
      assert.ok(t.sent === 0 && p.byId('chatgptPendingNotice').textContent === unsent(p), `it isn't sent, and that is said (${t.sent}, ${p.byId('chatgptPendingNotice').textContent})`);
      assert.ok(p.byId('chatgptRedirectUrl').value === '' && ![...p.storageMap.values()].join().includes('code='), 'nor shown or stored');
      await pressFrom(p, 'chatgptFinish', 2000);
      assert.ok(t.sent === 1 && JSON.parse(t.bodies[0]).redirect_url === back && shows(p, 'chatgptPanel'), `the press finishes it (${t.sent})`);
    });
  }

  await test('a lock while a press is under way: the rest of the page is read once that has ended', async () => {
    const { p, t } = await lossy(changes['save an endpoint']);
    const check = (call) => call.url === at('local/endpoint/check');
    p.holds.unshift(check);
    await t.press(3000);
    assert.ok(p.calls.some((call) => check(call) && !call.settled), 'its model is being checked');
    const since = p.calls.length;
    p.lose();
    p.link();
    await run(p, 3000);
    assert.ok(!addressesRead(p, since).includes(at('keys')), 'not yet');
    answerHeld(p, check, { image_check: { status: 'read' } });
    await run(p, 1000, 50);
    const read = addressesRead(p, since);
    assert.ok(read.filter((url) => url === at('keys')).length === 1, `once (${read.join()})`);
  });

  await test('an endpoint saved over a lock, with something else in use, isn\'t put to use by itself, and says so', async () => {
    const save = changes['save an endpoint'];
    const { p, t } = await lossy(Object.assign({}, save, { journal: () => {
      const j = save.journal();
      j.providers.active_lane = { ...j.providers.active_lane, lane: 'local' };
      return j;
    } }));
    t.mode = 'held';
    await t.press(1500);
    t.made();
    p.lock();
    const since = p.calls.length;
    p.unlock();
    await run(p, 900, 50);
    assert.deepStrictEqual(sentSince(p, since), [], 'nothing but reads goes');
    const line = save.line(p);
    assert.ok(line.includes(unsent(p)) && line !== unsent(p) && !line.includes(unconfirmed(p)), `it is saved, and wasn't put to use (${line})`);
    assert.ok(t.sent === 1 && t.free(), 'and the button can be used');
  });

  await test('a lock leaves what is typed, and a question the page was asking', async () => {
    const { p } = await lossy(replaced);
    p.byId('byoKeyInput').value = 'sk-draft';
    p.lock();
    p.unlock();
    await run(p, 900, 50);
    assert.ok(shows(p, 'byoPastePanel') && p.byId('byoKeyInput').value === 'sk-draft', 'the key');
    const schedule = await lossy(changes['save the schedule']);
    typeInto(schedule.p, 'localScheduleWindowEnd', '07:45');
    schedule.p.lock();
    schedule.p.unlock();
    await run(schedule.p, 900, 50);
    assert.strictEqual(schedule.p.byId('localScheduleWindowEnd').value, '07:45');
    const off = await boot(env, '/app/thinking/#confidential-setup', { phase: 'confidential' });
    await pressFrom(off, 'confidentialDisable', 300);
    off.lock();
    off.unlock();
    await run(off, 900, 50);
    assert.ok(shows(off, 'confidentialDisableConfirm'), 'the question');
    off.press(off.byId('confidentialDisableCancelBtn'));
    assert.ok(!shows(off, 'confidentialDisableConfirm'), 'which can be closed');
  });

  // ---- one change after another of the same thing

  // The first one's reply is lost. The second is asked for on the same page,
  // and goes once a read shows the first or the owner has said so.
  const typedKey = async (p) => { if (shows(p, 'byoDifferentKey')) await pressFrom(p, 'byoDifferentKey', 500); p.byId('byoKeyInput').value = 'sk-next'; await pressFrom(p, 'byoSaveKey', 3000); };
  const clearedKey = async (p) => { await pressFrom(p, 'byoClearKey', 200); await pressFrom(p, 'byoClearKeyConfirmBtn', 3000); };
  const typedEndpoint = async (p) => {
    p.byId('localEndpointUrl').value = 'http://127.0.0.1:9';
    p.byId('localEndpointModel').value = 'lab';
    p.byId('localEndpointCredential').value = 'secret';
    await pressFrom(p, 'localEndpointSave', 3000);
  };
  const clearedEndpoint = async (p) => { if (!shows(p, 'localEndpointClearConfirmBtn')) await pressFrom(p, 'localEndpointClear', 200); await pressFrom(p, 'localEndpointClearConfirmBtn', 3000); };
  for (const [first, second, press] of [
    ['save an endpoint', 'clear an endpoint', clearedEndpoint], ['clear an endpoint', 'save an endpoint', typedEndpoint],
    ['clear a key', 'save a key', typedKey], ['replace a key', 'clear a key', clearedKey],
  ]) {
    for (const landed of [true, false]) {
      await test(`${first}, unconfirmed${landed ? ' and made after all' : ''}, and then ${second}: the second goes once, and is the one that shows`, async () => {
        const one = changes[first] || Object.assign({}, changes['clear a key'], {
          commit: changes['save a key'].commit,
          gets: { ...changes['save a key'].gets, ...changes['clear a key'].gets },
          before: async (p) => { await pressFrom(p, p.q('[data-byo-provider="openai"]'), 500); await pressFrom(p, 'byoDifferentKey', 500); },
          press: typedKey,
        });
        const { p, t, j } = await lossy(Object.assign({}, one, { gets: { ...changes[second].gets, ...one.gets } }));
        t.mode = 'late';
        await t.press();
        assert.ok(t.sent === 1 && one.line(p).includes(unconfirmed(p)), `the first is unconfirmed (${one.line(p)})`);
        if (landed) t.land();
        const [method, url] = changes[second].write.split(' ');
        let sent = 0;
        p.holds.unshift((call) => {
          if (call.method !== method || call.url.split('?')[0] !== url) return false;
          sent += 1;
          changes[second].commit(j, JSON.parse(call.body || '{}'));
          Promise.resolve().then(() => call.answer(changes[second].reply(j)));
          return true;
        });
        t.yes = true;
        await press(p);
        // A key that took another's place can't be told from it.
        const proven = landed && first !== 'replace a key';
        assert.ok(sent === 1 && t.sent === 1 && t.asked === (proven ? 0 : 1), `sent once, asked only when the first can't be seen (sent ${sent}, asked ${t.asked})`);
        const kept = JSON.stringify(j.keys || j.providers.local_override);
        assert.ok(!changes[second].line(p).includes(unconfirmed(p)) && !changes[second].line(p).includes(unsent(p)), `it is told as done (${changes[second].line(p)})`);
        assert.ok(kept === JSON.stringify(j.keys || j.providers.local_override) && !p.storageMap.has('solstone.openWrites'), 'and nothing stays open');
      });
    }
  }

  // The provider is asked first, and the owner chooses again before it answers.
  const heldCheck = (p, url) => {
    const held = {};
    p.holds.unshift((call) => {
      if (held.answer || call.url !== url) return false;
      held.answer = (body) => call.answer(body);
      return true;
    });
    return held;
  };
  const savedKey = Object.assign({}, replaced, {
    gets: { ...changes['save a key'].gets, ...changes['clear a key'].gets },
    phase: 'byo_cloud',
    journal: () => Object.assign(changes['clear a key'].journal(), { log: [] }),
    commit: (j, body) => {
      j.log.push(body.value ? 'saved' : 'cleared');
      changes[body.value ? 'save a key' : 'clear a key'].commit(j, body);
    },
  });
  await test('a key that is cleared while a new one is being checked stays cleared, and the owner is told that the new one wasn\'t saved', async () => {
    const { p, t, j } = await lossy(savedKey);
    const check = heldCheck(p, at('keys/check'));
    await t.press(1000);
    await clearedKey(p);
    assert.strictEqual(j.log.join(), 'cleared');
    check.answer({ valid: true });
    await run(p, 5000);
    assert.ok(j.log.join() === 'cleared' && j.keys.api_keys.openai === false, `nothing goes after it (${j.log.join()})`);
    assert.deepStrictEqual(p.notices.map((notice) => notice.message), [unsent(p)]);
    assert.ok(t.free() && p.byId('byoKeyInput').value === '' && replaced.line(p) === '', `the form is as the clear left it (${replaced.line(p)})`);
  });

  const triedModel = Object.assign({}, changes['use a model'], {
    gets: { ...changes['turn on local'].gets, ...changes['clear a key'].gets, ...changes['use a model'].gets },
    journal: () => {
      const j = Object.assign(changes['clear a key'].journal(), changes['use a model'].journal(), { log: [] });
      j.providers.provider_status = Object.assign({}, j.providers.provider_status, { local: clone(readyLocal.provider_status.local) });
      j.providers.local_override = { enabled: false };
      return j;
    },
    commit: (j, body) => {
      j.log.push(body.lane);
      j.providers.active_lane.lane = body.lane;
      if (body.lane === 'local') j.providers.active = { provider: 'local', model: 'lab' };
      else changes['use a model'].commit(j, body);
    },
  });
  const toLocal = async (p) => {
    p.window.history.pushState(null, '', '#local-setup');
    p.window.fire({ type: 'hashchange' });
    await run(p, 1500);
    await pressFrom(p, 'localActivate', 1000);
    if (shows(p, 'switchConfirmPrimary')) await pressFrom(p, 'switchConfirmPrimary', 3000);
  };
  for (const [what, elsewhere, log] of [
    ['local is chosen', toLocal, 'local'],
    ['its key is cleared', async (p, j) => {
      p.holds.unshift((call) => {
        if (call.method !== 'PUT' || call.url !== at('keys')) return false;
        changes['clear a key'].commit(j);
        Promise.resolve().then(() => call.answer(clone(j.keys)));
        return true;
      });
      await pressFrom(p, 'byoDifferentKey', 500);
      await clearedKey(p);
    }, ''],
  ]) {
    await test(`a model that is being tried while ${what} isn't put to use, and the owner is told`, async () => {
      const { p, t, j } = await lossy(triedModel);
      const check = heldCheck(p, at('validate-model'));
      await t.press(1000);
      await elsewhere(p, j);
      assert.strictEqual(j.log.join(), log);
      const drawn = shownSections(p).join();
      check.answer({ valid: true });
      await run(p, 6000);
      assert.ok(j.log.join() === log && t.free(), `nothing goes after it (${j.log.join()})`);
      assert.deepStrictEqual(p.notices.map((notice) => notice.message), [unsent(p)]);
      assert.strictEqual(shownSections(p).join(), drawn);
      assert.ok(!p.byId('byoModelStatus').textContent, `and nothing is said to be under way (${p.byId('byoModelStatus').textContent})`);
    });
  }

  // An endpoint that is saved, and thinking being switched to it.
  const switching = async (more = {}) => {
    const save = changes['save an endpoint'];
    const { p, t, j } = await lossy(Object.assign({}, save, {
      gets: { ...changes['turn on local'].gets, ...save.gets },
      journal: () => Object.assign(changes['turn on local'].journal(), { log: [] }),
      before: async (page) => {
        page.window.history.pushState(null, '', '#byo-setup');
        page.window.fire({ type: 'hashchange' });
        await save.before(page);
      },
    }, more));
    const held = {};
    p.holds.unshift((call) => {
      if (call.method === 'DELETE' && call.url === at('local/endpoint')) {
        changes['clear an endpoint'].commit(j);
        Promise.resolve().then(() => call.answer(changes['clear an endpoint'].reply(j)));
        return true;
      }
      if (call.method !== 'PUT' || call.url.split('?')[0] !== at('providers')) return false;
      const { lane } = JSON.parse(call.body);
      j.log.push(lane);
      j.providers.active_lane.lane = lane;
      j.providers.active = { provider: 'local', model: 'lab' };
      const then = clone(j.providers);
      held.reply = () => call.answer(then);
      held.fail = () => call.answer({ error: 'that setting stays as it was.', reason_code: 'invalid_config_value' }, 400);
      if (lane !== 'byo') Promise.resolve().then(held.reply);
      return true;
    });
    return { p, t, j, held };
  };
  // The form has gone by then, and shows this line when it is opened again.
  const endpointLine = (p) => p.byId('localEndpointStatus').textContent;
  const endpointCleared = (p) => p.window.JournalI18n.render('journal.window.thinking.window.state.text.endpoint.cleared');
  for (const [how, elsewhere, end, says] of [
    ['cleared', (p) => pressFrom(p, 'localEndpointClear', 3000), 'reply', endpointCleared],
    ['cleared', (p) => pressFrom(p, 'localEndpointClear', 3000), 'fail', () => 'that setting stays as it was.'],
    ['cleared on another page', (p, j) => { changes['clear an endpoint'].commit(j); }, 'reply', () => ''],
  ]) {
    await test(`an endpoint that is ${how} while thinking is being switched to it isn't told as saved (${end})`, async () => {
      const { p, t, j, held } = await switching();
      await t.press(2000);
      assert.ok(held.reply && j.providers.local_override.enabled, 'it is saved, and the switch is out');
      await elsewhere(p, j);
      held[end]();
      await run(p, 8000);
      assert.strictEqual(endpointLine(p), says(p));
      assert.ok(t.free() && t.sent === 1, 'and the button can be used');
    });
  }

  await test('an endpoint that is cleared while its model is being checked isn\'t told as saved', async () => {
    const { p, t, held } = await switching();
    await pressFrom(p, 'localEndpointSave', 500);
    held.reply();
    const check = heldCheck(p, at('local/endpoint/check'));
    await run(p, 1000);
    p.byId('localEndpointClearConfirm').hidden = false;
    await pressFrom(p, 'localEndpointClearConfirmBtn', 2000);
    check.answer({ image_check: { status: 'read' } });
    await run(p, 3000);
    assert.strictEqual(endpointLine(p), endpointCleared(p));
    assert.strictEqual(t.sent, 1);
  });

  await test('an endpoint that is cleared before thinking is switched to it isn\'t switched to', async () => {
    const { p, t, j } = await switching();
    const isKeys = (call) => call.method === 'GET' && call.url === at('keys');
    p.holds.unshift((call) => {
      if (call.method !== 'POST' || call.url !== at('local/endpoint')) return false;
      changes['save an endpoint'].commit(j);
      p.holds.unshift(isKeys);
      Promise.resolve().then(() => call.answer({ error: 'saved, and not noted.', reason_code: 'settings_saved_unlogged' }, 500));
      return true;
    });
    await t.press(1000);
    await pressFrom(p, 'localEndpointClear', 2000);
    p.holds.splice(p.holds.indexOf(isKeys), 1);
    answerHeld(p, isKeys, clone(noKeys));
    await run(p, 5000);
    assert.ok(j.log.join() === '' && endpointLine(p) === endpointCleared(p), `${j.log.join()}, ${endpointLine(p)}`);
  });

  await test('an endpoint nobody knows to be cleared isn\'t told as saved when the switch to it shows', async () => {
    const { p, t, j } = await switching();
    p.holds.unshift((call) => {
      if (!['PUT', 'DELETE'].includes(call.method)) return false;
      Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
      return true;
    });
    await t.press(3000);
    await pressFrom(p, 'localEndpointClear', 3000);
    assert.strictEqual(endpointLine(p), unconfirmed(p));
    Object.assign(j.providers, { active: { provider: 'local', model: 'lab' } }).active_lane.lane = 'byo';
    p.doc.activeElement.blur?.();
    await run(p, 36000);
    assert.strictEqual(endpointLine(p), unconfirmed(p));
  });

  await test('an endpoint whose save is answered after local was chosen isn\'t put to use, and the owner is told', async () => {
    const { p, t, j } = await switching();
    t.mode = 'held';
    await t.press(1500);
    await toLocal(p);
    assert.strictEqual(j.log.join(), 'local');
    t.answer();
    await run(p, 5000);
    assert.strictEqual(j.log.join(), 'local');
    assert.deepStrictEqual(p.notices.map((notice) => [notice.title, notice.message]), [[endpointSaved(p), unsent(p)]]);
  });

  for (const [name, change] of Object.entries(changes).filter(([, one]) => one.asks)) {
    await test(`${name}: one that lands while the owner is asked about it isn't sent again, and shows as done`, async () => {
      const { p, t } = await lossy(change);
      t.mode = 'late';
      await t.press();
      assert.ok(change.line(p).includes(unconfirmed(p)), 'unconfirmed first');
      Object.assign(t, { mode: 'ok', yes: true, meanwhile: () => t.land() });
      await t.press();
      assert.ok(t.asked === 1 && t.sent === 1 && t.commits === 1, `asked ${t.asked}, sent ${t.sent}`);
      assert.ok((change.seen || change.done)(p) || change.done(p), `it shows (${change.line(p)})`);
      assert.ok(!change.line(p).includes(unconfirmed(p)) && t.free(), change.line(p));
    });
  }

  await test('a second choice that is turned down, after a first that was saved meanwhile, leaves the first one showing', async () => {
    const { p, t, j } = await lossy(changes['let a model think']);
    j.providers.byo_thinking_budget = 0;
    t.mode = 'held';
    await t.press(500);
    const picks = p.qa('input[name="byoThinkingBudget"]');
    const other = picks[picks.length - 1];
    const answerFirst = t.answer;
    p.byId('byoThinkingBudget').hidden = false;
    other.checked = true;
    p.doc.dispatch(other, { type: 'change' });
    await run(p, 500);
    assert.ok(t.sent === 1, 'the second waits for the first');
    answerFirst();
    await run(p, 500);
    assert.ok(t.sent === 2, 'and then goes');
    t.refuse();
    await run(p, 3000);
    const saved = j.providers.byo_thinking_budget;
    assert.ok(saved > 0 && p.byId('byoThinkingToggle').checked, `the first is what is saved, and shows (${saved})`);
    assert.strictEqual(picks.filter((el) => el.checked).map((el) => Number(el.value)).join(), String(saved));
    assert.ok(changes['let a model think'].line(p).includes(settingRefused.body.error), 'beside why the second one isn\'t');
  });

  // ---- what the owner has gone on to while a change is out

  const reads = (p) => ['byoKeyInput', 'byoModelInput', 'localEndpointUrl', 'localEndpointModel', 'localEndpointCredential'].map((id) => p.byId(id).value);
  for (const [name, panel, typed] of [
    ['save a key', 'byoPastePanel', { byoKeyInput: 'sk-next' }], ['clear a key', 'byoPastePanel', { byoKeyInput: 'sk-next' }],
    ['use a model', 'byoModelPanel', { byoModelInput: 'gpt-next' }],
    ['save an endpoint', 'byoEndpointPanel', { localEndpointUrl: 'http://127.0.0.1:10', localEndpointModel: 'next', localEndpointCredential: 'next secret' }],
    ['clear an endpoint', 'byoEndpointPanel', { localEndpointUrl: 'http://127.0.0.1:10', localEndpointModel: 'next' }],
  ]) {
    await test(`${name}: what the owner types while it is out stays, and so does its form`, async () => {
      const { p, t } = await lossy(changes[name]);
      t.mode = 'held';
      await t.press(500);
      assert.strictEqual(t.sent, 1);
      Object.entries(typed).forEach(([id, value]) => typeInto(p, id, value));
      p.byId(Object.keys(typed)[0]).focus();
      const before = JSON.stringify(reads(p));
      t.answer();
      await run(p, 5000);
      assert.strictEqual(JSON.stringify(reads(p)), before);
      assert.ok(shows(p, panel) && shows(p, Object.keys(typed)[0]), `its form stays (${shownSections(p).join()})`);
      assert.ok(t.free() && !changes[name].line(p).includes(unconfirmed(p)), `and nothing is stuck (${changes[name].line(p)})`);
    });

    await test(`${name}: an owner who went on to another step is left there, with what was typed`, async () => {
      const { p, t } = await lossy(changes[name]);
      t.mode = 'held';
      await t.press(500);
      const next = p.q('[data-byo-provider="anthropic"]');
      await pressFrom(p, 'byoBackLink', 300);
      // Back from the endpoint is the page with the lanes.
      const lanesNow = shownSections(p).includes('main');
      assert.strictEqual(lanesNow, /endpoint/.test(name));
      if (!lanesNow) {
        await pressFrom(p, next, 500);
        typeInto(p, 'byoKeyInput', 'sk-other');
        assert.ok(p.byId('byoSaveKey').getAttribute('aria-busy') === null, 'where nothing is busy');
      }
      const now = () => [shownSections(p).join(), shows(p, 'byoPastePanel'), p.byId('byoKeyInput').value, lanesNow || p.byId('byoProvider').value].join();
      const before = now();
      t.answer();
      await run(p, 5000);
      assert.strictEqual(now(), before);
      if (lanesNow) return;
      const saves = () => p.calls.filter((call) => call.url === at('keys/check')).length;
      const asked = saves();
      await pressFrom(p, 'byoSaveKey', 500);
      assert.ok(saves() === asked + 1, 'and the key typed there can be saved');
    });
  }

  const toProvider = async (p, provider) => {
    await pressFrom(p, 'byoBackLink', 300);
    await pressFrom(p, p.q(`[data-byo-provider="${provider}"]`), 500);
  };
  for (const [how, meanwhile, onLine] of [
    ['types another key', (p) => typeInto(p, 'byoKeyInput', 'sk-next'), true],
    ['empties the field', (p) => typeInto(p, 'byoKeyInput', ''), true],
    ['looks at another provider and comes back', async (p) => { await toProvider(p, 'google'); await toProvider(p, 'openai'); }, true],
    ['goes on to another provider', (p) => toProvider(p, 'google'), false],
  ]) {
    await test(`a key that is saved while the owner ${how} is told`, async () => {
      const { p, t } = await lossy(changes['save a key']);
      t.mode = 'held';
      await t.press(1500);
      await meanwhile(p);
      t.answer();
      await run(p, 5000);
      assert.strictEqual(p.byId('byoKeyStatus').textContent, onLine ? keyWorks(p) : '');
      assert.deepStrictEqual(p.notices.map((notice) => notice.message), onLine ? [] : [keyWorks(p)]);
    });
  }

  for (const [how, meanwhile] of [
    ['types another', (p) => typeInto(p, 'byoModelInput', 'gpt-next')],
    ['goes on to another provider', (p) => toProvider(p, 'google')],
    ['goes back to the lanes', async (p) => { p.window.history.pushState(null, '', '#main'); p.window.fire({ type: 'hashchange' }); await run(p, 500); }],
  ]) {
    await test(`a model that is saved while the owner ${how} is told`, async () => {
      const { p, t } = await lossy(changes['use a model']);
      t.mode = 'held';
      await t.press(1500);
      await meanwhile(p);
      t.answer();
      await run(p, 5000);
      assert.deepStrictEqual(p.notices.map((notice) => [notice.title, notice.message]), [['gpt-lab', 'says saved']]);
    });
  }

  for (const [name, change] of Object.entries(changes).filter(([one]) => !replyOnly.includes(one))) {
    await test(`${name}: one that lands after the owner has left its page isn't called unconfirmed there any more`, async () => {
      const { p, t } = await lossy(change);
      const goTo = async (hash) => { p.window.history.pushState(null, '', hash); p.window.fire({ type: 'hashchange' }); await run(p, 1500); };
      t.mode = 'late';
      await t.press();
      assert.ok(change.line(p).includes(unconfirmed(p)), 'unconfirmed first');
      await goTo(`#runs/${RUN_DAY}`);
      t.land();
      p.doc.activeElement.blur?.();
      await run(p, 40000);
      await goTo(change.address || '#main');
      await run(p, 2000);
      assert.ok(t.settled.length === 1 && !change.line(p).includes(unconfirmed(p)), `${t.settled.length}, ${change.line(p)}`);
    });
  }

  await test('a model that lands after the owner went on to another provider isn\'t called unconfirmed there any more', async () => {
    const { p, t } = await lossy(changes['use a model']);
    t.mode = 'late';
    await t.press();
    await toProvider(p, 'google');
    t.land();
    p.doc.activeElement.blur?.();
    await run(p, 40000);
    await toProvider(p, 'openai');
    assert.ok(t.settled.length === 1 && p.byId('byoModelStatus').textContent === '', p.byId('byoModelStatus').textContent);
  });

  // ---- an endpoint saved after all, while the owner is typing the next one

  for (const [what, provider, says] of [
    ['in use', { provider: 'local', model: 'lab' }, (p) => endpointSaved(p)],
    ['not in use', { provider: 'openai', model: 'gpt-lab' }, (p) => `${endpointSaved(p)}\n${unsent(p)}`],
  ]) {
    await test(`an endpoint that was saved after all, and is ${what}, is told above what the owner types next`, async () => {
      const save = changes['save an endpoint'];
      const { p, t, j } = await lossy(Object.assign({}, save, { journal: () => {
        const own = save.journal();
        own.providers.active = provider;
        own.providers.active_lane = Object.assign({}, own.providers.active_lane, { lane: 'byo' });
        return own;
      } }));
      t.mode = 'held';
      t.timed();
      await t.press(70000);
      assert.ok(save.line(p).includes(unconfirmed(p)), 'unconfirmed first');
      const next = { localEndpointUrl: 'http://127.0.0.1:10', localEndpointModel: 'next', localEndpointCredential: 'next secret' };
      Object.entries(next).forEach(([id, value]) => { p.byId(id).value = value; });
      p.byId('localEndpointUrl').focus();
      const puts = () => p.calls.filter((call) => call.method === 'PUT').length;
      const before = puts();
      t.answer();
      await run(p, 5000);
      assert.strictEqual(save.line(p), says(p));
      assert.strictEqual(JSON.stringify(Object.keys(next).map((id) => p.byId(id).value)), JSON.stringify(Object.values(next)));
      assert.ok(p.doc.activeElement.id === 'localEndpointUrl' && puts() === before && j.providers.active.provider === provider.provider, 'and nothing else is changed');
    });
  }

  // What each card says of itself.
  const pill = (p, lane) => p.byId(`${lane}LanePill`).textContent;
  const lanes = (p) => ['confidential', 'local', 'byo'].map((lane) => pill(p, lane)).join();

  // ---- a read that was out before a change

  // What was asked before the change and is answered after it says nothing
  // about it. `was` is the journal as that read has it.
  const localBefore = Object.assign({}, changes['use a model'], {
    journal: () => {
      const j = changes['use a model'].journal();
      Object.assign(j.providers, { active: { provider: 'local', model: 'bundled' }, active_lane: Object.assign({}, j.providers.active_lane, { lane: 'local' }) });
      return j;
    },
  });
  for (const [name, address, key, change = changes[name]] of [
    ['turn on local', 'providers', 'providers'], ['turn off confidential processing', 'providers', 'providers'], ['use a model', 'providers', 'providers'],
    ['use a model instead of local', 'providers', 'providers', localBefore], ['save an endpoint', 'providers', 'providers'],
    ['save a key', 'keys', 'keys'], ['clear a key', 'keys', 'keys'], ['save the schedule', 'schedule', 'schedule'], ['sign out', 'chatgpt/status', 'status'],
  ]) {
    await test(`${name}: a read from before it that is answered after it is never drawn`, async () => {
      const { p, t, j } = await lossy(change);
      const was = clone(j[key]);
      const isRead = (call) => call.method === 'GET' && call.url.split('?')[0] === at(address);
      p.holds.unshift(isRead);
      p.hide(true);
      await run(p, 1000);
      p.hide(false);
      await run(p, 300, 50);
      p.holds.splice(p.holds.indexOf(isRead), 1);
      const out = p.calls.filter((call) => isRead(call) && !call.settled);
      assert.ok(out.length > 0, 'one is out');
      await t.press();
      assert.ok(t.sent === 1 && change.done(p), `it is done (${change.line(p)})`);
      const drawn = [shownSections(p).join(), lanes(p), ...p.qa('input').map((el) => el.value)].join();
      out.forEach((call) => call.answer(was));
      await run(p, 1500);
      assert.ok(change.done(p), `and still is (${change.line(p)})`);
      assert.strictEqual([shownSections(p).join(), lanes(p), ...p.qa('input').map((el) => el.value)].join(), drawn);
      await run(p, 60000, 1000);
      assert.ok(change.done(p) && t.sent === 1, 'also a minute later');
    });
  }

  // ---- what a change is told from the next by

  const everything = (p, secret) => {
    const { settle: real } = p.window.SolWrites;
    const kept = [];
    p.window.SolWrites.settle = (view, act) => { kept.push(JSON.stringify({ ...act, view: null })); return real(view, act); };
    return () => kept.filter((one) => one.includes(secret));
  };
  for (const [name, secret, change = changes[name]] of [
    ['save a key', 'sk-'], ['save an endpoint', 'secret'], ['finish signing in', 'code='],
  ]) {
    await test(`${name}: the secret in it isn't kept to tell it from the next, and the same press is still the same`, async () => {
      const { p, t } = await lossy(change);
      const kept = everything(p, secret);
      const { settle: watched } = p.window.SolWrites;
      const intents = [];
      p.window.SolWrites.settle = (view, act) => { intents.push(act.intent); return watched(view, act); };
      t.mode = 'never';
      await t.press();
      await t.press();
      assert.ok(t.bodies.every((body) => body.includes(secret)), 'it goes to the journal');
      assert.deepStrictEqual(kept(), []);
      assert.ok(intents.length > 1 && intents[0] === intents[1], 'the same again is the same');
      assert.ok(![...p.storageMap.values()].some((value) => String(value).includes(secret)), 'nor is it stored');
    });
  }

  // ---- a busy journal, which says so before it changes anything

  await test('turn on confidential processing: a journal that says it is set up already and shows it, shows it as done', async () => {
    const change = changes['turn on confidential processing'];
    const { p, t } = await lossy(change);
    t.mode = 'twice';
    t.code = 'invalid_operation_for_state';
    await t.press();
    assert.ok(change.done(p) && t.sent === 1 && t.free(), `it shows as done, sent once, and free (${change.line(p)})`);
  });

  const busyWith = { 'start local setup': 'install_busy', 'turn on confidential processing': 'service_busy', 'sign out': 'busy', 'start over with ChatGPT': 'busy' };
  const canBeBusy = Object.entries(changes).filter(([one, { refusal }]) => refusal && shownAt(null, one)).map(([one]) => one);
  for (const [name, code] of [...canBeBusy, 'start over with ChatGPT', 'turn on confidential processing'].filter((one, i, all) => all.indexOf(one) === i)
    .map((one) => [one, busyWith[one] || 'config_busy']).concat([['turn on confidential processing', 'config_busy']])) {
    await test(`${name}: a journal that says ${code} hasn't begun, and that is all that is told`, async () => {
      const change = changes[name];
      const { p, t } = await lossy(change);
      t.mode = 'busy';
      t.code = code;
      await t.press();
      const says = code === 'install_busy' ? p.window.JournalI18n.render('journal.window.thinking.window.explanation.local.setup.is.already.running.check') : '';
      assert.ok(change.line(p) !== '' && change.line(p).includes(says) && !change.line(p).includes(unconfirmed(p)), `only the reason (${change.line(p)})`);
      assert.ok(t.sent === 1 && t.free(), 'sent once, and free');
      t.mode = 'ok';
      await t.press();
      assert.ok(t.sent === 2 && t.asked === 0 && change.done(p), `the next press goes, and asks nothing (sent ${t.sent}, asked ${t.asked}, ${change.line(p)})`);
    });
  }

  // A turn-on that still runs is stopped before the journal finds itself busy.
  await test('turn off confidential processing: a busy journal may have stopped a turn-on, so it isn\'t told that nothing was done', async () => {
    const change = changes['turn off confidential processing'];
    const { p, t } = await lossy(change);
    t.mode = 'busy';
    t.code = 'config_busy';
    await t.press();
    assert.ok(change.line(p).includes(unconfirmed(p)) && t.sent === 1 && t.free(), change.line(p));
  });

  // Every read from here on gets no answer, until `back`.
  function deaf(p, test = (call) => call.method === 'GET') {
    const cut = (call) => {
      if (!test(call)) return false;
      Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
      return true;
    };
    p.holds.push(cut);
    return { back: () => { p.holds.splice(p.holds.indexOf(cut), 1); } };
  }

  // What says a change is saved without the reads after it.
  // What the page says thinks now: the cards, the line above them and the receipt.
  const says = (p, key, args = []) => p.window.JournalI18n.render(`journal.window.thinking.${key}`, args);
  const offReceipt = (p) => (shows(p, 'confidentialOffReceipt') ? p.byId('confidentialOffReceiptText').textContent : '');
  const nobodyKnows = (p, word = 'copy.checking') => {
    const unknown = says(p, word);
    assert.strictEqual(lanes(p), [says(p, 'status.off'), unknown, unknown].join());
    assert.strictEqual(p.byId('thinkingActiveValue').textContent, unknown);
    assert.strictEqual(offReceipt(p), says(p, 'thinking.response.error.or.detail.confidential.processing.is.not.active'));
    assert.ok(!['local', 'confidential', 'byo'].some((lane) => p.byId(`lane-${lane}`).classList.contains('active')), 'no card is the active one');
    return true;
  };
  // Turned off with one provider to go back to, and `now` that thinks by then.
  const turnOff = (before, now = before) => Object.assign({}, changes['turn off confidential processing'], {
    journal: () => {
      const j = changes['turn off confidential processing'].journal();
      j.providers.confidential_fallback = { prior_provider: before };
      return j;
    },
    commit: (j) => {
      j.providers = Object.assign(clone(confOff), { active: { provider: now, model: 'gpt-lab' } });
      Object.assign(j.providers.active_lane, { lane: now === 'local' ? 'local' : 'byo', confidential_enabled: false });
      j.providers.provider_status = Object.assign({}, j.providers.provider_status, { [now]: Object.assign({}, j.providers.provider_status?.[now], { configured: true }) });
      j.providers.brain = Object.assign({}, j.providers.brain, { state: 'ready', headline: 'thinking is ready' });
    },
  });
  // From the moment it is saved no read is answered, until `link.on` again.
  const unread = (p, t) => {
    const link = { on: false };
    p.holds.unshift((call) => {
      if (link.on || !t.commits || call.method !== 'GET') return false;
      Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
      return true;
    });
    return link;
  };

  await test('turned off, and then no read is answered: no card says it is active, and the page reads on by itself until one says what thinks', async () => {
    const { p, t } = await lossy(turnOff('openai'));
    const link = unread(p, t);
    await t.press(20000);
    assert.ok(t.sent === 1 && t.free() && shownSections(p).includes('main'), 'it is off');
    nobodyKnows(p);
    link.on = true;
    await run(p, 5000);
    assert.ok(pill(p, 'confidential') === says(p, 'status.off') && pill(p, 'byo') === says(p, 'status.active'), `then it is known (${lanes(p)})`);
    assert.strictEqual(offReceipt(p), says(p, 'confidential.off.receipt.key', [['provider', 'OpenAI']]));
    assert.strictEqual(p.byId('thinkingActiveValue').textContent, 'thinking is ready');
    const asked = p.reads(at('providers')).length;
    await run(p, 60000, 1000);
    assert.strictEqual(p.reads(at('providers')).length, asked);
  });

  await test('what thinks after a turn-off is asked for a while and no longer', async () => {
    const { p, t } = await lossy(turnOff('openai'));
    unread(p, t);
    await t.press(20000);
    const asked = p.reads(at('providers')).length;
    await run(p, 300000, 1000);
    const more = p.reads(at('providers')).length - asked;
    assert.ok(more > 5, `it is asked for (${more})`);
    nobodyKnows(p, 'window.state.text.couldn.t.check');
    await run(p, 300000, 1000);
    assert.strictEqual(p.reads(at('providers')).length - asked, more);
  });

  for (const [how, away, back] of [
    ['behind a lock', (p) => p.lock(), (p) => p.unlock()],
    ['while the page is hidden', (p) => p.hide(true), (p) => p.hide(false)],
    ['while the link is lost', (p) => p.lose(), (p) => p.link()],
  ]) {
    await test(`what thinks after a turn-off isn't asked for ${how}`, async () => {
      const { p, t } = await lossy(turnOff('openai'));
      const link = unread(p, t);
      await t.press(20000);
      away(p);
      await run(p, 3500, 500);
      const asked = p.reads(at('providers')).length;
      await run(p, 60000, 1000);
      assert.strictEqual(p.reads(at('providers')).length, asked);
      link.on = true;
      back(p);
      await run(p, 5000, 500);
      assert.ok(p.reads(at('providers')).length > asked && pill(p, 'byo') === says(p, 'status.active'), `then it is (${lanes(p)})`);
    });
  }

  for (const [before, now, receipt, lane] of [
    ['local', 'openai', (p) => says(p, 'confidential.off.receipt.key', [['provider', 'OpenAI']]), 'byo'],
    ['openai', 'local', (p) => says(p, 'confidential.off.receipt.local')],
  ]) {
    await test(`a turn-off says what thinks now (${now}), not what was to (${before})`, async () => {
      const off = turnOff(before, now);
      const { p, t } = await lossy(Object.assign({}, off, { commit: (j) => { off.commit(j); if (now === 'local') j.providers.local_override = {}; } }));
      await t.press();
      assert.strictEqual(offReceipt(p), receipt(p));
      if (lane) assert.strictEqual(pill(p, lane), says(p, 'status.active'));
    });
  }

  await test('a turn-off that is answered once the owner is elsewhere leaves no card active either', async () => {
    const { p, t } = await lossy(turnOff('openai'));
    t.mode = 'held';
    t.timed();
    await t.press(70000);
    assert.ok(changes['turn off confidential processing'].line(p).includes(unconfirmed(p)), 'unconfirmed first');
    await pressFrom(p, p.q('[data-view="confidential-setup"] [data-open-view="main"]'), 500);
    const link = unread(p, t);
    t.answer();
    await settle();
    assert.ok(shownSections(p).includes('main') && lanes(p) === [says(p, 'status.off'), says(p, 'copy.checking'), says(p, 'copy.checking')].join(), `it is off at once (${lanes(p)})`);
    link.on = true;
    await run(p, 5000);
    assert.strictEqual(pill(p, 'byo'), says(p, 'status.active'));
  });

  const known = {
    'clear a key': changes['clear a key'].done,
    'let a model think': changes['let a model think'].done,
    'save the schedule': changes['save the schedule'].done,
    // Whether it runs can't be read, and the line may say that.
    'turn on local': (p) => !shows(p, 'localActivate') && !changes['turn on local'].line(p).includes(p.window.SolWrites.unsettledText('unconfirmed')),
    'turn off confidential processing': (p) => changes['turn off confidential processing'].done(p) && nobodyKnows(p),
    'keep audio at home': changes['keep audio at home'].done,
    'save an endpoint': changes['save an endpoint'].done,
    'clear an endpoint': changes['clear an endpoint'].done,
  };
  for (const [name, done] of Object.entries(known)) {
    await test(`${name}: saved, and then no read is answered, isn't told as a failure`, async () => {
      const { p, t } = await lossy(changes[name]);
      const write = p.holds[p.holds.length - 1];
      const link = { on: true };
      p.holds.splice(0, 0, (call) => {
        if (link.on || call.method !== 'GET') return false;
        Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
        return true;
      });
      p.holds[p.holds.indexOf(write)] = (call) => { const mine = write(call); if (mine) link.on = false; return mine; };
      await t.press(12000);
      assert.ok(t.sent === 1 && t.commits === 1, 'saved');
      assert.ok(done(p), `it shows as done (${changes[name].line(p)})`);
      assert.ok(t.free(), 'the control can be used');
    });
  }

  // The follows of something running in the journal. `moved` changes what the
  // journal says, and `sees` is the page showing it.
  const running = () => {
    const step = { on: false };
    const either = (before, after) => () => clone(step.on ? after : before);
    const turning = confidentialTurningOn(local);
    const early = clone(turning);
    early.active_lane.confidential_operation = { phase: 'early_access' };
    const waiting = awaitingConfirmation(local);
    const confirmed = clone(waiting);
    confirmed.provider_status.local.generate_ready = true;
    const starting = Object.assign(clone(local.get(at('local/runtime')) || {}), { status: 'starting', phase: 'starting', health_revision: 1, retry_revision: 1, poll: true, can_retry: false });
    const failed = Object.assign(clone(starting), { status: 'failed', phase: 'failed', health_revision: 2, poll: false, can_retry: true });
    const localOn = (runtime) => Object.assign(clone(localProviders), { active_lane: Object.assign({}, localProviders.active_lane, { lane: 'local' }), local_runtime: runtime });
    return {
      step,
      'the local setup': { address: '#local-setup', overrides: { ...notInstalled, [`GET ${at('local/bootstrap/status')}`]: either(setupStatus('downloading', { attempt_id: 'attempt-9' }), setupStatus('idle', { revision: 9 })) }, phase: 'none', prefix: at('local/bootstrap/status'), sees: (p) => shows(p, 'localBootstrap') && !shows(p, 'localCancel') },
      'the local model': { address: '#local-setup', overrides: { [`GET ${at('local/runtime')}`]: either(starting, failed), [`GET ${at('providers')}`]: either(localOn(starting), localOn(failed)), [`GET ${at('local/availability')}`]: { available: true, reason_code: 'ready' }, [`GET ${at('local/bootstrap/status')}`]: setupStatus('installed') }, prefix: at('local/runtime'), sees: (p) => shows(p, 'localRuntimeRetry') },
      'the confidential turn-on': { address: '#confidential-setup', overrides: { [`GET ${at('providers')}`]: either(turning, early) }, prefix: at('providers'), sees: (p) => !shows(p, 'confidentialLaneOperationLink') },
      'the local model\'s confirmation': { address: '#main', overrides: { [`GET ${at('providers')}`]: either(waiting, confirmed), [`GET ${at('local/availability')}`]: { available: true, reason_code: 'ready' } }, prefix: at('providers') },
    };
  };
  for (const name of Object.keys(running()).filter((key) => key !== 'step')) {
    await test(`${name} is still followed after a read got no answer`, async () => {
      const all = running();
      const one = all[name];
      const p = await boot(env, `/app/thinking/${one.address}`, { phase: one.phase || 'bundled_local', overrides: one.overrides });
      await run(p, 4000);
      if (one.sees) assert.ok(!one.sees(p), 'it is still running');
      const quiet = deaf(p, (call) => call.method === 'GET' && call.url.startsWith(one.prefix));
      await run(p, 14000);
      quiet.back();
      const asked = p.reads(one.prefix).length;
      all.step.on = true;
      await run(p, 9000);
      assert.ok(p.reads(one.prefix).length > asked, 'the follow goes on');
      if (one.sees) assert.ok(one.sees(p), 'and shows how it ended');
      const couldnt = p.context.window.JournalI18n.render('journal.window.thinking.window.explanation.couldn.t.check.local.setup.check');
      assert.ok(p.byId('localSetupMessage').textContent !== couldnt, 'no line says it couldn\'t check any more');
    });

    for (const [how, away, back] of [['hidden', (p) => p.hide(true), (p) => p.hide(false)], ['without its link', (p) => p.lose(), (p) => p.link()]]) {
      await test(`${name} isn't asked about while the page is ${how}, and is again afterwards`, async () => {
        const one = running()[name];
        const p = await boot(env, `/app/thinking/${one.address}`, { phase: one.phase || 'bundled_local', overrides: one.overrides });
        await run(p, 4000);
        away(p);
        await run(p, 4000);
        const asked = p.reads(one.prefix).length;
        await run(p, 30000);
        assert.ok(p.reads(one.prefix).length === asked, `nothing is asked meanwhile (${p.reads(one.prefix).length - asked})`);
        back(p);
        await run(p, 9000);
        assert.ok(p.reads(one.prefix).length > asked + 1, `the follow goes on (${p.reads(one.prefix).length - asked})`);
      });
    }
  }

  // ---- trying the local model again, and stopping its setup

  // The setup page of a bundled model that is installed and is what thinks.
  // `says.runtime` and `says.setup` are what the journal answers from then on.
  const localSetupPage = async (says, overrides = {}) => {
    says.setup = says.setup || setupStatus('installed');
    const p = await boot(env, '/app/thinking/#local-setup', { phase: 'bundled_local', overrides: {
      [`GET ${at('local/runtime')}`]: () => clone(says.runtime),
      [`GET ${at('providers')}`]: () => Object.assign(clone(localProviders), { active_lane: Object.assign({}, localProviders.active_lane, { lane: 'local' }), local_runtime: clone(says.runtime) }),
      [`GET ${at('local/availability')}`]: { available: true, reason_code: 'ready' },
      [`GET ${at('local/bootstrap/status')}`]: () => clone(says.setup),
      [`POST ${at('local/runtime/retry')}`]: () => { says.runtime = retryAsked(says.runtime); return clone(says.runtime); },
      ...overrides,
    } });
    await run(p, 2000);
    return p;
  };
  const verdict = (p, state) => p.byId('localSetupSub').textContent === p.window.JournalI18n.render({
    retrying: 'journal.window.thinking.copy.trying.local.thinking.again',
    failed: 'journal.window.thinking.copy.local.thinking.couldn.t.start',
    memory: 'journal.window.thinking.copy.local.thinking.ran.out.of.memory',
    starting: 'journal.window.thinking.copy.starting.local.thinking',
  }[state]);
  const retriesOf = (p) => p.calls.filter((call) => call.method === 'POST' && call.url === at('local/runtime/retry'));
  const phase = (from, name, more = {}) => Object.assign(clone(from), { status: 'ok', phase: name, reason_code: name, health_revision: from.health_revision + 1, retry_pending: false, can_retry: false, poll: true }, more);

  await test('one press to try local again is followed until the model runs', async () => {
    const says = { runtime: clone(failedRuntime) };
    const p = await localSetupPage(says);
    assert.ok(verdict(p, 'failed') && shows(p, 'localRuntimeRetry'), 'it failed, and can be tried again');
    await pressFrom(p, 'localRuntimeRetry', 9000);
    assert.ok(verdict(p, 'retrying') && !shows(p, 'localRuntimeRetry'), `it says it is trying, for as long as nobody has taken it (${p.byId('localSetupSub').textContent})`);
    // Its supervisor takes it at last.
    says.runtime = phase(says.runtime, 'observing', { retry_revision: 3 });
    await run(p, 3000);
    assert.ok(!verdict(p, 'retrying') && !verdict(p, 'failed'), 'it has moved on');
    says.runtime = phase(says.runtime, 'starting');
    await run(p, 3000);
    assert.ok(verdict(p, 'starting'), 'it is starting');
    says.runtime = phase(says.runtime, 'ready', { poll: false });
    await run(p, 3000);
    assert.ok(!verdict(p, 'starting') && !shows(p, 'localRuntimeRetry'), 'it runs');
    const asked = p.reads(at('local/runtime')).length;
    await run(p, 9000);
    assert.ok(p.reads(at('local/runtime')).length === asked, 'and nothing more is asked');
    assert.ok(retriesOf(p).length === 1, 'all from one press');
  });

  await test('a model that fails again can be tried again, for what it is now', async () => {
    const says = { runtime: clone(failedRuntime) };
    const p = await localSetupPage(says);
    await pressFrom(p, 'localRuntimeRetry', 3000);
    says.runtime = phase(says.runtime, 'backoff', { retry_revision: 3 });
    await run(p, 3000);
    assert.ok(!shows(p, 'localRuntimeRetry'), 'not while it is still trying');
    says.runtime = Object.assign(clone(failedRuntime), { health_revision: 9, retry_revision: 3 });
    await run(p, 3000);
    assert.ok(verdict(p, 'failed') && shows(p, 'localRuntimeRetry'), 'it failed again, and the button is back');
    await pressFrom(p, 'localRuntimeRetry', 3000);
    assert.ok(verdict(p, 'retrying'), 'the second press is followed too');
    const sent = retriesOf(p).map((call) => JSON.parse(call.body));
    assert.deepStrictEqual(sent.map((body) => [body.health_revision, body.retry_revision]), [[4, 1], [9, 3]], 'each names what it was pressed on');
  });

  await test('a request nothing takes stops being asked about, and the failure stands with no dead button', async () => {
    const says = { runtime: clone(failedRuntime) };
    const p = await localSetupPage(says);
    await pressFrom(p, 'localRuntimeRetry', 6000);
    assert.ok(verdict(p, 'retrying'), 'followed at first');
    says.runtime = Object.assign(clone(says.runtime), { poll: false });
    await run(p, 3000);
    assert.ok(verdict(p, 'failed') && !shows(p, 'localRuntimeRetry'), 'then the failure, without a button the journal would refuse');
    const asked = p.reads(at('local/runtime')).length;
    await run(p, 30000);
    assert.ok(p.reads(at('local/runtime')).length === asked, 'and no more reads');
    // Asking again picks it up from wherever it is by then.
    says.runtime = phase(says.runtime, 'starting', { retry_revision: 3 });
    await pressFrom(p, 'localRefresh', 3000);
    assert.ok(verdict(p, 'starting'), '"check again" does');
  });

  await test('a model out of graphics memory offers a retry only when the journal would take one', async () => {
    const says = { runtime: Object.assign(clone(failedRuntime), { reason_code: 'gpu-allocation-failed' }) };
    const p = await localSetupPage(says);
    assert.ok(verdict(p, 'memory') && shows(p, 'localRuntimeRetry'), 'it can be tried again');
    await pressFrom(p, 'localRuntimeRetry', 3000);
    assert.ok(retriesOf(p).length === 1, 'the press is sent');
    assert.ok(verdict(p, 'retrying') && !shows(p, 'localRuntimeRetry'), 'and followed');
    says.runtime = Object.assign(clone(says.runtime), { poll: false });
    await run(p, 3000);
    assert.ok(verdict(p, 'memory') && !shows(p, 'localRuntimeRetry'), 'no button that does nothing');
  });

  // An install in flight that ends as installed, and what the journal says of
  // the model before and after.
  const installEnding = async () => {
    const says = { runtime: phase(failedRuntime, 'artifact-not-ready', { reason_code: 'install-in-progress', status: 'blocked', poll: false }), setup: setupStatus('verifying', { attempt_id: 'attempt-9' }), installed: false };
    const end = () => { says.installed = true; says.setup = setupStatus('installed', { revision: 6 }); };
    const p = await localSetupPage(says, {
      [`GET ${at('providers')}`]: () => Object.assign(clone(says.installed ? readyLocal : missingProviders), { local_runtime: clone(says.runtime) }),
      [`GET ${at('local/availability')}`]: () => (says.installed ? { available: true, reason_code: 'ready' } : { available: false, reason_code: 'model_missing', reason: 'the model is not installed' }),
      // The record as it is written down, which keeps the attempt it was.
      [`POST ${at('local/bootstrap/cancel')}`]: () => { end(); return Object.assign(clone(says.setup), { attempt_id: 'attempt-9' }); },
    });
    assert.ok(shows(p, 'localCancel') && !shows(p, 'localActivate'), 'it is still being set up');
    return { p, end };
  };
  const showsInstalled = (p) => {
    assert.ok(!shows(p, 'localCancel') && !shows(p, 'localBootstrap'), 'nothing left to cancel or install');
    assert.ok(shows(p, 'localActivate'), 'it can be used');
    assert.ok(p.byId('localSetupMessage').getAttribute('data-tone') !== 'error', 'and nothing is called failed');
  };

  await test('an install that finishes by itself shows the installed model', async () => {
    const { p, end } = await installEnding();
    end();
    await run(p, 4000);
    showsInstalled(p);
  });

  await test('a cancel that comes after the install finished shows the installed model', async () => {
    const { p } = await installEnding();
    const asked = p.reads(at('local/runtime')).length;
    await pressFrom(p, 'localCancel', 4000);
    showsInstalled(p);
    assert.ok(p.reads(at('local/runtime')).length > asked, 'and how it runs is read again');
  });

  await test('a cancel that comes after the install failed leaves only trying again', async () => {
    const says = { runtime: phase(failedRuntime, 'artifact-not-ready', { status: 'blocked', poll: false }), setup: setupStatus('downloading', { attempt_id: 'attempt-9' }) };
    const p = await localSetupPage(says, {
      ...notInstalled,
      [`POST ${at('local/bootstrap/cancel')}`]: () => { says.setup = setupStatus('failed', { revision: 6, error_code: 'install_interrupted' }); return Object.assign(clone(says.setup), { attempt_id: 'attempt-9' }); },
    });
    await pressFrom(p, 'localCancel', 4000);
    assert.ok(!shows(p, 'localCancel') && shows(p, 'localBootstrap'), 'try again, and no cancel');
    assert.ok(p.doc.activeElement === p.byId('localBootstrap'), `focus is on it (${focusOn(p)})`);
    assert.strictEqual(p.byId('localSetupMessage').textContent, '', 'the cancel itself is not called a failure');
  });

  await test('a cancel stops only the install it was pressed on, and the one that took over is followed', async () => {
    const says = { runtime: phase(failedRuntime, 'artifact-not-ready', { status: 'blocked', poll: false }), setup: setupStatus('downloading', { attempt_id: 'attempt-9' }) };
    const p = await localSetupPage(says, {
      ...notInstalled,
      [`POST ${at('local/bootstrap/cancel')}`]: () => { says.setup = setupStatus('downloading', { revision: 8, attempt_id: 'attempt-10' }); return { error: 'those settings couldn\'t be saved.', reason_code: 'settings_operation_failed', detail: 'setup changed.' }; },
    });
    p.statuses.push([(call) => call.method === 'POST' && call.url.startsWith(at('local/bootstrap/cancel')), 500]);
    await pressFrom(p, 'localCancel', 4000);
    const cancels = p.calls.filter((call) => call.method === 'POST' && call.url.startsWith(at('local/bootstrap/cancel')));
    assert.deepStrictEqual(cancels.map((call) => new URL(call.url, ORIGIN).searchParams.get('attempt_id')), ['attempt-9'], 'only the old one is named');
    assert.ok(shows(p, 'localCancel') && !shows(p, 'localBootstrap'), 'the new install is shown');
    says.setup = setupStatus('failed', { revision: 9, error_code: 'install_interrupted' });
    await run(p, 4000);
    assert.ok(!shows(p, 'localCancel') && shows(p, 'localBootstrap'), 'and followed to its end');
  });

  await test('a ChatGPT sign-in isn\'t asked about without a link, and its poll goes on when it is back', async () => {
    const { p } = await lossy(changes['finish signing in']);
    const prefix = at('chatgpt/sign-in/attempt-1');
    await run(p, 3000);
    p.lose();
    await run(p, 5000);
    const asked = p.reads(prefix).length;
    await run(p, 20000);
    assert.ok(p.reads(prefix).length === asked, 'nothing is asked meanwhile');
    p.link();
    await run(p, 5000);
    assert.ok(p.reads(prefix).length >= asked + 2, 'it is asked about again, and again');
  });

  await test('a sign-in finish with no answer isn\'t told as a wrong address', async () => {
    const { p, t } = await lossy(changes['finish signing in']);
    t.mode = 'never';
    await t.press();
    assert.ok(p.byId('chatgptPendingStatus').textContent !== spoken.finish_refused, 'nobody turned the address down');
  });

  await test('a sign-in the page can\'t ask about at load is kept as open, and followed to its end', async () => {
    let attempt = { state: 'pending' };
    const p = makePage(env, '/app/thinking/#byo-setup', { phase: 'none', storage: { 'solstone.thinking.chatgptAttempt': ATTEMPT }, overrides: {
      [`GET ${at('chatgpt/sign-in/attempt-1')}`]: () => attempt, [`GET ${at('chatgpt/status')}`]: () => ({ signed_in: attempt.state === 'signed_in' }), [`GET ${at('chatgpt/models')}`]: models,
    } });
    const quiet = deaf(p, (call) => call.url === at('chatgpt/sign-in/attempt-1'));
    p.loadScripts();
    p.place();
    await p.mount();
    await run(p, 9000);
    assert.ok(shows(p, 'chatgptPending') && !shows(p, 'chatgptCardContinue'), 'the open sign-in shows, not a new one');
    assert.ok(p.storageMap.has('solstone.thinking.chatgptAttempt'), 'and is kept');
    quiet.back();
    attempt = { state: 'signed_in' };
    await run(p, 6000);
    assert.ok(shows(p, 'chatgptPanel'), 'its end shows');
  });

  await test('a sign-in whose start got no answer says it didn\'t start, and the next press asks nothing', async () => {
    const start = Object.assign({}, changes['finish signing in'], {
      storage: undefined, before: null, write: `POST ${at('chatgpt/sign-in')}`, commit: () => {},
      reply: () => ({ attempt_id: 'attempt-1', authorize_url: 'https://auth.example/authorize' }), control: 'chatgptCardContinue',
    });
    const { p, t } = await lossy(start);
    t.mode = 'never';
    await t.press();
    assert.strictEqual(p.byId('chatgptCardStatus').textContent, spoken.sign_in_failed);
    t.mode = 'ok';
    await t.press();
    assert.ok(t.asked === 0 && t.sent === 2 && shows(p, 'chatgptPending'), `started (asked ${t.asked}, sent ${t.sent})`);
  });

  await test('a sign-out only the status shows says that ChatGPT may not know of it', async () => {
    const { p, t } = await lossy(changes['sign out']);
    t.mode = 'commit, then no answer';
    await t.press();
    assert.strictEqual(p.byId('chatgptCardStatus').textContent, spoken.revoke_unconfirmed);
  });

  await test('a typed key goes when the provider turns it down, and stays when the provider couldn\'t be asked', async () => {
    for (const [reason, left] of [['provider_key_invalid', ''], ['validation_unavailable', 'sk-lab'], ['network_unreachable', 'sk-lab']]) {
      const { p, t } = await lossy(Object.assign({}, changes['save a key'], {
        gets: Object.assign({}, changes['save a key'].gets, { [`POST ${at('keys/check')}`]: () => ({ valid: false, reason_code: reason }) }),
      }));
      await t.press();
      assert.ok(t.sent === 0 && p.byId('byoKeyStatus').getAttribute('data-tone') === 'error', `${reason}: said, and not saved`);
      assert.strictEqual(p.byId('byoKeyInput').value, left, reason);
    }
  });

  await test('a key that ends after the owner went to another provider leaves that one alone, and a failure names its own', async () => {
    for (const mode of ['ok', 'never']) {
      const { p, t } = await lossy(changes['save a key']);
      const check = (call) => call.url === at('keys/check');
      p.holds.unshift(check);
      t.mode = mode;
      await t.press(500);
      await pressFrom(p, 'byoBackLink', 200);
      await pressFrom(p, p.q('[data-byo-provider="anthropic"]'), 200);
      p.byId('byoKeyInput').value = 'sk-other';
      answerHeld(p, check, { valid: true });
      await run(p, 3000);
      assert.ok(t.sent === 1, 'the key was sent');
      assert.ok(p.byId('byoKeyInput').value === 'sk-other' && shows(p, 'byoPastePanel') && p.byId('byoKeyStatus').textContent === '', `${mode}: the other provider's page is as it was`);
      const says = mode === 'ok' ? keyWorks(p) : unconfirmed(p);
      assert.ok(p.notices.length === 1 && p.notices[0].title === 'GPT' && p.notices[0].message === says, `one notice, naming the key's provider (${JSON.stringify(p.notices)})`);
    }
  });

  await test('a key failure is gone once the owner has been to another provider and back, like the key it was about', async () => {
    const { p, t } = await lossy(changes['save a key']);
    t.mode = 'held';
    t.timed();
    await t.press(500);
    t.refuse();
    await run(p, 3000);
    assert.strictEqual(p.byId('byoKeyStatus').textContent, settingRefused.body.error);
    for (const provider of ['anthropic', 'openai']) {
      await pressFrom(p, 'byoBackLink', 200);
      await pressFrom(p, p.q(`[data-byo-provider="${provider}"]`), 200);
      assert.ok(shows(p, 'byoPastePanel') && p.byId('byoKeyInput').value === '' && p.byId('byoKeyStatus').textContent === '', `${provider}: a fresh page (${p.byId('byoKeyStatus').textContent})`);
    }
  });

  await test('an owner who has gone to another page is left there when a change is done', async () => {
    for (const name of ['use a model', 'turn off confidential processing', 'turn on local']) {
      const { p, t } = await lossy(changes[name]);
      const [method, url] = changes[name].write.split(' ');
      const write = (call) => call.method === method && call.url === url;
      p.holds.unshift(write);
      await t.press(500);
      p.window.history.pushState(null, '', `#runs/${RUN_DAY}`);
      p.window.fire({ type: 'hashchange' });
      await settle();
      assert.ok(shownSections(p).includes('runs'), `${name}: runs is open (${shownSections(p)})`);
      const saved = changes[name].journal();
      changes[name].commit(saved, { provider: 'openai', model: 'gpt-lab' });
      p.calls.filter((call) => write(call) && !call.settled).forEach((call) => call.answer(changes[name].reply(saved)));
      await run(p, 3000);
      assert.strictEqual(p.window.location.hash, `#runs/${RUN_DAY}`, name);
    }
  });

  await test('an endpoint that was saved but isn\'t in use says both', async () => {
    const { p, t } = await lossy(changes['save an endpoint']);
    p.holds.unshift((call) => {
      if (call.method !== 'PUT') return false;
      Promise.resolve().then(() => call.answer({ error: 'that one can\'t be used.', reason_code: 'invalid_config_value' }, 400));
      return true;
    });
    await t.press();
    const said = p.byId('localEndpointStatus').textContent;
    assert.ok(said.includes(p.context.window.JournalI18n.render('journal.window.thinking.window.state.text.endpoint.saved')) && said.includes('that one can\'t be used.'), said);
    assert.ok(!shownSections(p).includes('main'), 'the form stays');
  });

  await test('the same address saved in another spelling is known by the one the journal keeps', async () => {
    const save = changes['save an endpoint'];
    const kept = { enabled: true, endpoint_url: 'https://Models.Example:443/Team', served_model_id: 'before', credential_configured: true };
    const again = Object.assign({}, save, {
      journal: () => { const j = save.journal(); j.providers.local_override = clone(kept); return j; },
      commit: (j) => { j.providers.local_override.served_model_id = 'lab'; },
      before: async (p) => {
        await pressFrom(p, 'byoModeEndpoint', 500);
        typeInto(p, 'localEndpointUrl', 'https://models.example/Team/v1');
        typeInto(p, 'localEndpointModel', 'lab');
      },
    });
    for (const mode of ['ok', 'commit, then a 500', 'commit, then no answer']) {
      const { p, t, j } = await lossy(again);
      const blocks = () => Boolean(p.window.SolViews.current().ctx.kept.blocks());
      assert.strictEqual(blocks(), true, 'another model is typed');
      // The form stays when its model can't be checked.
      p.holds.unshift((call) => {
        if (call.url !== at('local/endpoint/check')) return false;
        Promise.resolve().then(() => call.answer({ image_check: { status: 'unchecked', reason: 'unavailable' } }));
        return true;
      });
      t.mode = mode;
      await t.press(6000);
      assert.strictEqual(j.providers.local_override.endpoint_url, kept.endpoint_url);
      assert.ok(!save.line(p).includes(p.window.SolWrites.unsettledText('unconfirmed')), `${mode}: the save is confirmed (${save.line(p)})`);
      assert.strictEqual(blocks(), false, `${mode}: nothing is left to save`);
      typeInto(p, 'localEndpointUrl', 'https://models.example/team');
      assert.strictEqual(blocks(), true, `${mode}: another path is another place`);
    }
  });

  await test('a turn-on that ends while runs are open still asks for its check', async () => {
    const { p, t, j } = await lossy(changes['turn on confidential processing']);
    await t.press(3000);
    await pressFrom(p, 'thinkingRunsTab', 500);
    const checks = () => p.writes().filter((call) => call.url === at('brain/check')).length;
    assert.strictEqual(checks(), 0, 'not before it has ended');
    j.providers.active_lane = Object.assign({}, j.providers.active_lane, { confidential_enabled: true, confidential_provenance_configured: true, confidential_operation: { phase: 'not_verified' } });
    await run(p, 9000);
    assert.strictEqual(checks(), 1);
  });

  await test('a saved endpoint is put to use itself, whichever provider is open by then', async () => {
    const { p, t } = await lossy(changes['save an endpoint']);
    const write = (call) => call.method === 'POST' && call.url === at('local/endpoint');
    p.holds.unshift(write);
    await t.press(300);
    await pressFrom(p, 'byoModeKey', 200);
    await pressFrom(p, p.q('[data-byo-provider="anthropic"]'), 200);
    answerHeld(p, write, { local_endpoint: { enabled: true, endpoint_url: 'http://127.0.0.1:9', served_model_id: 'lab' } });
    await run(p, 2000);
    const put = p.writes().find((call) => call.method === 'PUT' && call.url === at('providers'));
    assert.ok(put && JSON.parse(put.body).provider === 'local', `the endpoint is chosen (${put?.body})`);
    assert.ok(p.byId('prov-anthropic').classList.contains('active'), 'the provider the owner opened stays open');
  });

  await test('a new credential for the same endpoint can\'t be told from the old one, so a lost reply is unconfirmed', async () => {
    const { p, t } = await lossy(Object.assign({}, changes['save an endpoint'], {
      journal: () => { const j = changes['save an endpoint'].journal(); changes['save an endpoint'].commit(j); return j; },
    }));
    t.mode = 'commit, then a 500';
    await t.press();
    assert.ok(p.byId('localEndpointStatus').textContent.includes(p.window.SolWrites.unsettledText('unconfirmed')), p.byId('localEndpointStatus').textContent);
    assert.strictEqual(p.byId('localEndpointCredential').value, 'secret');
  });

  await test('what the owner changes in the schedule while it is being saved stays', async () => {
    const { p, t } = await lossy(changes['save the schedule']);
    const write = (call) => call.method === 'PUT' && call.url === '/app/settings/api/config';
    p.holds.unshift(write);
    await t.press(300);
    typeInto(p, 'localScheduleWindowEnd', '07:45');
    answerHeld(p, write, { ok: true });
    await run(p, 2000);
    assert.strictEqual(p.byId('localScheduleWindowEnd').value, '07:45');
  });

  await test('a model list that can\'t be read again keeps the list and the owner\'s pick', async () => {
    // The first load didn't finish, so it is made again once the page is back.
    const p = makePage(env, '/app/thinking/#byo-setup', { phase: 'none', overrides: { [`GET ${at('chatgpt/status')}`]: signedIn, [`GET ${at('chatgpt/models')}`]: models } });
    const unfinished = deaf(p, (call) => call.method === 'GET' && call.url.startsWith(at('local/models')));
    p.loadScripts();
    p.place();
    await p.mount();
    await run(p, 8000);
    await pressFrom(p, 'chatgptCardManage', 1000);
    const pick = p.q('#chatgptModelChoices input');
    pick.checked = true;
    p.doc.dispatch(pick, { type: 'change' });
    unfinished.back();
    const asked = p.reads(at('chatgpt/models')).length;
    const quiet = deaf(p, (call) => call.url === at('chatgpt/models'));
    p.lose();
    p.link();
    await run(p, 9000);
    quiet.back();
    assert.ok(p.reads(at('chatgpt/models')).length > asked, 'the list was asked for again');
    assert.ok(p.qa('#chatgptModelChoices input').length === 1 && p.q('#chatgptModelChoices input').checked, 'both are still there');
  });

  await test('the reads after the first paint that got no answer are made when the page is back', async () => {
    const p = makePage(env, '/app/thinking/', { overrides: { [`GET ${at('schedule')}`]: savedSchedule } });
    const quiet = deaf(p, (call) => call.method === 'GET' && call.url.startsWith(at('local/models')));
    p.loadScripts();
    p.place();
    await p.mount();
    await run(p, 8000);
    assert.ok(p.reads(at('local/availability')).length === 0, 'what follows the model list wasn\'t asked');
    quiet.back();
    p.lose();
    p.link();
    await run(p, 3000);
    assert.ok(p.reads(at('local/availability')).length === 1, 'it is now');
    const asked = p.reads(at('local/models')).length;
    p.hide(true);
    p.hide(false);
    await run(p, 3000);
    assert.ok(p.reads(at('local/models')).length === asked, 'and only once');
  });

  await test('a read after a save that got no answer is made when the page is back', async () => {
    const { p, t } = await lossy(changes['save the schedule']);
    const quiet = deaf(p, (call) => call.method === 'GET' && call.url === at('schedule'));
    await t.press(12000);
    quiet.back();
    const asked = p.reads(at('schedule')).length;
    p.lose();
    p.link();
    await run(p, 3000);
    assert.ok(p.reads(at('schedule')).length === asked + 1, `once (${p.reads(at('schedule')).length - asked})`);
  });

  await test('a day that couldn\'t be read is read when the page is back', async () => {
    const day = runsDay();
    const isDay = (call) => call.method === 'GET' && call.url.startsWith(at('talents/'));
    const p = makePage(env, `/app/thinking/#runs/${RUN_DAY}`, { overrides: { [`GET ${at(`talents/${RUN_DAY}`)}`]: () => clone(day) } });
    const quiet = deaf(p, isDay);
    p.loadScripts();
    p.place();
    await p.mount();
    await run(p, 9000);
    const couldnt = p.context.window.JournalI18n.render('journal.window.thinking.visible.text.couldn.t.load.runs');
    assert.ok(p.byId('thinkingRunsContent').textContent.includes(couldnt), 'it says so');
    quiet.back();
    p.lose();
    p.link();
    await run(p, 2000);
    assert.ok(!p.byId('thinkingRunsContent').textContent.includes(couldnt), 'then the day shows');
  });

  await test('the line that offers to add a device stays when a read of it gets no answer', async () => {
    const withInvite = clone(env.answers('none').get('/app/thinking/api/state'));
    withInvite.copy = Object.assign({}, withInvite.copy, { devices_invite: { text: 'no device yet', link: 'add one' } });
    const p = await boot(env, '/app/thinking/', { overrides: {
      'GET /app/network/api/clients': { clients: [] },
      'GET /app/thinking/api/state': withInvite,
    } });
    await run(p, 1000);
    assert.ok(!p.byId('thinkingDevicesInvite').hidden, 'it shows');
    const quiet = deaf(p, (call) => call.url === '/app/network/api/clients');
    p.lose();
    p.link();
    await run(p, 9000);
    quiet.back();
    assert.ok(!p.byId('thinkingDevicesInvite').hidden, 'and still does');
  });

  await test('a day read again keeps its list until the answer is in, and when there is none', async () => {
    const day = runsDay();
    Object.assign(day.uses[0], { status: 'running', runtime_seconds: null });
    const p = await boot(env, `/app/thinking/#runs/${RUN_DAY}`, { overrides: { [`GET ${at(`talents/${RUN_DAY}`)}`]: () => clone(day) } });
    await run(p, 1000);
    const drawn = p.byId('thinkingRunsContent').textContent;
    const isDay = (call) => call.method === 'GET' && call.url.startsWith(at('talents/'));
    const asked = p.calls.filter(isDay).length;
    const quiet = deaf(p, isDay);
    p.press(p.byId('thinkingSetupTab'));
    await settle();
    p.press(p.byId('thinkingRunsTab'));
    await run(p, 500);
    assert.ok(p.calls.filter(isDay).length > asked, 'the day is read again');
    assert.strictEqual(p.byId('thinkingRunsContent').textContent, drawn, 'the list stays meanwhile');
    await run(p, 8000);
    assert.strictEqual(p.byId('thinkingRunsContent').textContent, drawn, 'and after no answer');
    const couldnt = p.context.window.JournalI18n.render('journal.window.thinking.visible.text.couldn.t.load.runs');
    assert.strictEqual(p.byId('thinkingRunsStatus').textContent, couldnt, 'which is said');
    quiet.back();
    p.press(p.byId('thinkingSetupTab'));
    await settle();
    p.press(p.byId('thinkingRunsTab'));
    await run(p, 1000);
    assert.ok(p.byId('thinkingRunsStatus').textContent !== couldnt, 'until the next answer');
  });

  await test('a day that reads the same when the page is back isn\'t drawn again, and one that changed is', async () => {
    const day = runsDay();
    const p = await boot(env, `/app/thinking/#runs/${RUN_DAY}`, { overrides: { [`GET ${at(`talents/${RUN_DAY}`)}`]: () => clone(day) } });
    await run(p, 1000);
    const list = p.byId('thinkingRunsContent');
    const back = async () => {
      const asked = p.calls.filter((call) => call.url.startsWith(at('talents/'))).length;
      p.lose();
      p.link();
      await run(p, 9000);
      assert.ok(p.calls.filter((call) => call.url.startsWith(at('talents/'))).length > asked, 'the day is read again');
    };
    const drawn = [...list.children];
    await back();
    assert.ok(drawn.length && drawn.every((el, i) => list.children[i] === el), 'the same list stays');
    day.uses.push({ ...day.uses[0], id: 'use-2' });
    await back();
    assert.ok(!drawn.some((el) => [...list.children].includes(el)), 'a new run is shown');
  });

  await test('an availability that answers for a model no longer picked isn\'t shown for the new one', async () => {
    const p = await boot(env, '/app/thinking/#local-setup', { phase: 'none', overrides: notInstalled });
    const select = p.byId('localModelSelect');
    const isAvailability = (call) => call.url.startsWith(at('local/availability'));
    p.holds.push(isAvailability);
    select.value = 'model-a';
    p.doc.dispatch(select, { type: 'change' });
    await settle();
    select.value = 'model-b';
    p.doc.dispatch(select, { type: 'change' });
    await settle();
    const before = p.byId('localNotice').textContent;
    answerHeld(p, (call) => isAvailability(call) && call.url.includes('model-a'), { available: false, reason_code: 'host_ineligible', reason: 'not for this one' });
    await settle();
    assert.strictEqual(p.byId('localNotice').textContent, before);
  });

  await test('a turn-on that answers long after it was called unconfirmed is shown and followed', async () => {
    const change = changes['turn on confidential processing'];
    const { p, t, j } = await lossy(change);
    const write = (call) => call.method === 'POST' && call.url === at('confidential/enable');
    p.holds.unshift(write);
    // The limit is told by the time of day, which has to pass with the clock.
    const began = Date.now() - p.clock.now();
    vm.runInContext('Date', p.context).now = () => began + p.clock.now();
    await t.press(62000);
    assert.ok(change.line(p).includes(p.window.SolWrites.unsettledText('unconfirmed')), 'unconfirmed first');
    change.commit(j);
    answerHeld(p, write, change.reply(j), 202);
    await run(p, 2000);
    assert.ok(shows(p, 'confidentialLaneOperationLink') && !change.line(p).includes(p.window.SolWrites.unsettledText('unconfirmed')), 'its link shows, and the old sentence is gone');
  });

  for (const when of ['before the press', 'by the press']) {
    await test(`a turn-on refused because one is open already shows the open one, and follows it (opened ${when})`, async () => {
      const change = changes['turn on confidential processing'];
      const { p, t, j } = await lossy(change);
      if (when === 'before the press') change.commit(j);
      p.holds.unshift((call) => {
        if (call.method !== 'POST' || call.url !== at('confidential/enable')) return false;
        Promise.resolve().then(() => {
          if (when === 'by the press') change.commit(j);
          call.answer({ error: 'busy', reason_code: 'service_busy' }, 503);
        });
        return true;
      });
      await t.press(1000);
      assert.ok(shows(p, 'confidentialLaneOperationLink') && !shows(p, 'confidentialEnable'), `its link shows (${change.line(p)})`);
      const asked = p.reads(at('providers')).length;
      await run(p, 9000);
      assert.ok(p.reads(at('providers')).length > asked, 'and it is followed');
    });
  }

  await test('a sign-in start whose reply was lost leaves nothing open, here or for a reload', async () => {
    const p = await boot(env, '/app/thinking/#byo-setup', { phase: 'none', overrides: { [`GET ${at('chatgpt/status')}`]: { signed_in: false } } });
    p.holds.push((call) => {
      if (call.method !== 'POST' || call.url !== at('chatgpt/sign-in')) return false;
      Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
      return true;
    });
    await pressFrom(p, 'chatgptCardContinue', 3000);
    assert.ok(p.writes().length === 1, 'it was sent');
    assert.ok(!p.storageMap.has('solstone.openWrites'), 'and nothing is kept of it');
  });

  await test('a check whose reply was lost still shows its result', async () => {
    const providers = clone(local.get(at('providers')));
    providers.brain = Object.assign({}, providers.brain, { state: 'unknown', headline: 'thinking status unknown', action: { label: 'check again', refresh: true } });
    const p = await boot(env, '/app/thinking/', { overrides: { [`GET ${at('providers')}`]: () => clone(providers) } });
    p.holds.push((call) => {
      if (call.url !== at('brain/check')) return false;
      Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
      return true;
    });
    const asked = p.reads(at('providers')).length;
    p.press(p.byId('brainCheckAction'));
    await run(p, 7000);
    assert.ok(p.reads(at('providers')).length > asked, 'the result is looked for');
    assert.ok(p.writes().filter((call) => call.url === at('brain/check')).length === 1, 'and the check isn\'t sent again');
  });

  // ---- where the owner was in it

  // The view opened as the shell opens it where the owner was: with what `save()` said.
  const keptIn = (p) => p.window.SolViews.current().ctx.kept;
  const placeOf = (p) => clone(keptIn(p).save()).state;
  const openAt = async (state, address, options) => {
    const p = makePage(env, address, options);
    p.loadScripts();
    p.place();
    p.window.solPlaces = { arriving: () => state, drew() {} };
    await p.mount();
    await settle();
    delete p.window.solPlaces;
    return p;
  };

  const typeIn = (p, id, value) => {
    p.byId(id).value = value;
    p.doc.dispatch(p.byId(id), { type: 'input' });
  };

  await test('the runs are listed again as they were: only the failed ones, and the groups as they stood', async () => {
    const uses = [];
    for (const [name, count] of [['pulse', 14], ['entities', 13]]) {
      for (let i = 0; i < count; i += 1) uses.push({ id: `${name}-${i}`, name, day: RUN_DAY, status: 'error', failed: i % 2 === 0, start: 1763020800 + i, runtime_seconds: 30, provider: 'google', model: 'gemini' });
    }
    const options = { overrides: { [`GET ${at(`talents/${RUN_DAY}`)}`]: { day: RUN_DAY, facets: [], uses } } };
    const address = `/app/thinking/#runs/${RUN_DAY}`;
    const p = await boot(env, address, options);
    const failed = (page) => page.q('#thinkingRunsContent [data-place-part="failed-only"]');
    const groups = (page) => page.qa('.thinking-runs-group-detail').map((group) => Boolean(group.open));
    const rows = (page) => new Set(page.qa('.thinking-runs-run-control').map((control) => control.dataset.useId)).size;
    const all = rows(p);
    failed(p).checked = true;
    p.doc.dispatch(failed(p), { type: 'change' });
    const [first] = p.qa('.thinking-runs-group-detail');
    first.open = !first.open;
    p.doc.dispatch(first, { type: 'toggle' });
    const [open, shown] = [groups(p), rows(p)];
    assert.ok(shown < all && new Set(open).size === 2, 'something to come back to');
    const again = await openAt(placeOf(p), address, options);
    assert.deepStrictEqual([failed(again).checked, groups(again), rows(again)], [true, open, shown]);
    const fresh = await openAt(null, address, options);
    assert.deepStrictEqual([failed(fresh).checked, rows(fresh)], [false, all], 'a link opens the list as it is');
    const control = again.q('.thinking-runs-run-control');
    assert.strictEqual(control.getAttribute('data-place-part'), `run:${control.dataset.useId}`);
    assert.ok(/^group:/.test(control.closest('[data-place]').getAttribute('data-place')));
  });

  await test('the hours are shown for the same span again', async () => {
    const p = await boot(env, '/app/thinking/#per-hour');
    p.press(p.byId('paceRange-week'));
    const again = await openAt(placeOf(p), '/app/thinking/#per-hour');
    assert.strictEqual(again.byId('paceRange-week').getAttribute('aria-pressed'), 'true');
    assert.strictEqual(placeOf(await openAt(placeOf(p), '/app/thinking/')).range, 'week', 'also when they were not looked at in between');
  });

  await test('leaving asks while something in setup is typed and not saved, and no word of it is kept', async () => {
    const p = await boot(env, '/app/thinking/#byo-setup', { phase: 'byo_cloud' });
    const blocks = () => Boolean(keptIn(p).blocks());
    assert.strictEqual(blocks(), false, 'nothing typed yet');
    await pressFrom(p, p.q('[data-byo-provider="google"]'), 200);
    assert.strictEqual(p.byId('byoPastePanel').hidden, false);
    assert.strictEqual(blocks(), false, 'an open form is no loss');
    typeIn(p, 'byoKeyInput', 'synthetic-key');
    assert.strictEqual(blocks(), true);
    await pressFrom(p, 'thinkingRunsTab', 200);
    assert.deepStrictEqual([p.byId('byoKeyInput').value, blocks()], ['synthetic-key', true], 'also from the runs');
    assert.ok(!JSON.stringify(keptIn(p).save()).includes('synthetic'), 'the key is not in the kept place');
    p.window.SolFocus.setBusy(p.byId('byoSaveKey'), true);
    assert.strictEqual(blocks(), false, 'on its way to the journal');
    p.window.SolFocus.setBusy(p.byId('byoSaveKey'), false);
    typeIn(p, 'byoKeyInput', '  ');
    assert.strictEqual(blocks(), false);
  });

  await test('a model typed and not saved is asked about, and one the view put there is not', async () => {
    const fx = googleFixture({
      apiKeys: { google: true, anthropic: false, openai: false },
      keyValidation: { google: { valid: true } },
      byoModels: { google: 'gemini-2.5-flash' },
    });
    const p = await bootByoModel({ 'GET /app/thinking/api/providers': fx.providers, 'GET /app/thinking/api/keys': fx.keys });
    const blocks = () => Boolean(keptIn(p).blocks());
    assert.strictEqual(p.byId('byoModelInput').value, 'gemini-2.5-flash');
    assert.strictEqual(blocks(), false);
    typeIn(p, 'byoModelInput', 'another-model');
    assert.strictEqual(blocks(), true);
    typeIn(p, 'byoModelInput', 'gemini-2.5-flash');
    assert.strictEqual(blocks(), false, 'as it was saved');
  });

  await test('a schedule chosen and not saved is asked about, and one set back as it was is not', async () => {
    const p = await boot(env, '/app/thinking/#local-setup', { overrides: { [`GET ${at('schedule')}`]: savedSchedule } });
    const blocks = () => Boolean(keptIn(p).blocks());
    const choose = async (id) => {
      p.byId(id).checked = true;
      p.doc.dispatch(p.byId(id), { type: 'change' });
      await settle();
    };
    assert.deepStrictEqual([p.byId('localScheduleDeferred').checked, blocks()], [true, false]);
    await choose('localScheduleRealtime');
    assert.strictEqual(blocks(), true);
    await choose('localScheduleDeferred');
    assert.strictEqual(blocks(), false);
  });

  // ---- what the view says it needs before it opens

  await test('what an address needs is what opening it asks for, told without the page\'s own address', async () => {
    const DAY = at(`talents/${RUN_DAY}`);
    const RUN = `${at('run/use%201')}?presentation=owner`;
    for (const [hash, more] of [
      ['', null], ['#main', null], ['#byo-setup', null], ['#something', null],
      ['#per-hour', at('pace')],
      ['#runs', at(`talents/${TODAY}`)], ['#runs/nothing', at(`talents/${TODAY}`)],
      [`#runs/${RUN_DAY}`, DAY], [`#runs/${RUN_DAY}?facet=at%20work`, `${DAY}?facet=at%20work`], [`#runs/${RUN_DAY}/pulse`, DAY],
      [`#runs/${RUN_DAY}/pulse/use%201`, RUN], ['#runs/run/use%201', RUN],
    ]) {
      const p = await boot(env, `/app/thinking/${hash}`);
      let definition = null;
      const { register } = p.window.SolViews;
      p.window.SolViews.register = (_name, given) => { definition = given; };
      p.loadScripts();
      p.window.SolViews.register = register;
      p.window.history.pushState(null, '', '/app/thinking/#per-hour');
      const named = [];
      await definition.needs({ pathname: '/app/thinking/', search: '', hash }, async (url) => { named.push(url); });
      assert.deepStrictEqual(named, [at('state'), more].filter(Boolean), hash);
      for (const url of named) assert.ok(p.calls.some((call) => call.method === 'GET' && call.url === url), `${hash || 'the page'} asks for ${url}`);
    }
  });

  await test('the services-portal English notice renders only in locales whose catalog carries it', async () => {
    const { shown, omitted } = portalEnglishNoticeLocales();
    for (const [lang, expected] of [[shown[0], true], [omitted[0], false], ['en', false]]) {
      const p = await boot(env, '/app/thinking/', { lang });
      const notices = p.qa('[data-portal-english-notice]');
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

// What atmosphere_dom.js stands its own view on.
module.exports.stage = { Element, boot, run, settle };
