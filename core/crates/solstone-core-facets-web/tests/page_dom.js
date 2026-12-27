// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A stand-in DOM for the pages here, under plain Node: elements from markup,
// simple selectors and bubbling events. No layout and no styles.

class ClassList {
  constructor(element) { this.element = element; this.values = new Set(); }
  setFromString(value) { this.values = new Set(String(value || '').split(/\s+/).filter(Boolean)); }
  sync() { this.element.attributes.class = Array.from(this.values).join(' '); }
  add(...names) { names.forEach((n) => this.values.add(n)); this.sync(); }
  remove(...names) { names.forEach((n) => this.values.delete(n)); this.sync(); }
  toggle(name, force) {
    const present = force === undefined ? !this.values.has(name) : Boolean(force);
    if (present) this.values.add(name); else this.values.delete(name);
    this.sync();
    return present;
  }
  contains(name) { return this.values.has(name); }
}

function selectorMatches(element, selector) {
  const attributes = [...selector.matchAll(/\[([^\]=]+)(?:=["']?([^\]"']*)["']?)?\]/g)];
  const simple = selector.replace(/\[[^\]]+\]/g, '');
  const tag = simple.match(/^[a-zA-Z][\w-]*/);
  const id = simple.match(/#([\w-]+)/);
  const classes = [...simple.matchAll(/\.([\w-]+)/g)];
  if (tag && element.tagName !== tag[0].toUpperCase()) return false;
  if (id && element.getAttribute('id') !== id[1]) return false;
  if (classes.some((m) => !element.classList.contains(m[1]))) return false;
  return attributes.every((m) => element.hasAttribute(m[1]) && (m[2] === undefined || element.getAttribute(m[1]) === m[2]));
}

// `a b` is a `b` inside an `a`. A space in an attribute's value parts nothing.
function matchesPath(element, path) {
  const pieces = path.trim().split(/\s+(?![^[]*\])/);
  if (!selectorMatches(element, pieces.pop())) return false;
  for (let cur = element.parentElement; cur && pieces.length; cur = cur.parentElement) {
    if (selectorMatches(cur, pieces[pieces.length - 1])) pieces.pop();
  }
  return !pieces.length;
}

function matchesSelector(element, selector) {
  return selector.split(',').some((part) => matchesPath(element, part));
}

function queryAll(root, selector) {
  if (selector.includes(',')) {
    // Loops, not closures over `seen`: see the walk below.
    const seen = new Set();
    const out = [];
    for (const part of selector.split(',')) {
      for (const el of queryAll(root, part.trim())) {
        if (!seen.has(el)) { seen.add(el); out.push(el); }
      }
    }
    return out;
  }
  let candidates = [root];
  for (const piece of selector.trim().split(/\s+/)) {
    const next = [];
    for (const candidate of candidates) {
      // A loop, not a closure: a closure over `next` keeps the matches, and
      // through `parentNode` their tree, while the engine compiles it.
      const pending = [candidate];
      while (pending.length) {
        const node = pending.pop();
        if (node !== candidate && matchesSelector(node, piece) && !next.includes(node)) next.push(node);
        const kids = node.children;
        for (let i = kids.length - 1; i >= 0; i -= 1) pending.push(kids[i]);
      }
    }
    candidates = next;
  }
  return candidates;
}

const VOID = new Set(['input', 'br', 'hr', 'img', 'source']);

function parseHtml(html, doc) {
  const frag = new Element('div', doc);
  const stack = [frag];
  const tagRegex = /<(\/)?([a-zA-Z0-9]+)([^>]*)>|([^<]+)/g;
  let match;
  while ((match = tagRegex.exec(html)) !== null) {
    const parent = stack[stack.length - 1];
    if (match[4]) {
      parent._text += match[4];
    } else if (match[1]) {
      if (stack.length > 1) stack.pop();
    } else {
      const elem = new Element(match[2], doc);
      const attrRegex = /([a-zA-Z0-9_\-:]+)(?:=(?:"([^"]*)"|'([^']*)'|([^>\s]+)))?/g;
      let a;
      while ((a = attrRegex.exec(match[3] || '')) !== null) elem.setAttribute(a[1], a[2] ?? a[3] ?? a[4] ?? '');
      parent.appendChild(elem);
      if (!VOID.has(match[2].toLowerCase()) && !/\/\s*$/.test(match[3] || '')) stack.push(elem);
    }
  }
  return frag.children.slice();
}

class Element {
  constructor(tagName, doc) {
    this.tagName = tagName.toUpperCase();
    this.ownerDocument = doc;
    this.attributes = {};
    this.children = [];
    this.parentElement = null;
    this.listeners = {};
    this.classList = new ClassList(this);
    this.style = { removeProperty(name) { delete this[name]; } };
    this._text = '';
    this.currentTime = 0;
  }
  getAttributeNames() { return Object.keys(this.attributes); }
  setSelectionRange(start, end, direction = 'none') {
    this.selectionStart = start;
    this.selectionEnd = end;
    this.selectionDirection = direction;
  }
  get id() { return this.getAttribute('id') || ''; }
  get name() { return this.getAttribute('name') || ''; }
  get defaultValue() { return this.getAttribute('value') ?? ''; }
  get elements() { return Object.fromEntries(this.querySelectorAll('input,textarea,select').map((el) => [el.name, el])); }
  get parentNode() { return this.parentElement; }
  get nextSibling() { return this.nextElementSibling; }
  set id(v) { this.setAttribute('id', v); }
  get className() { return this.getAttribute('class') || ''; }
  set className(v) { this.setAttribute('class', v); }
  get isConnected() {
    for (let cur = this; cur; cur = cur.parentElement) if (cur === this.ownerDocument.documentElement) return true;
    return false;
  }
  showModal() { this.open = true; this.setAttribute('open', ''); }
  close() { this.open = false; this.removeAttribute('open'); this.dispatchEvent({ type: 'close' }); }
  get hidden() { return this.hasAttribute('hidden'); }
  set hidden(v) { if (v) this.setAttribute('hidden', ''); else this.removeAttribute('hidden'); }
  get disabled() { return this.hasAttribute('disabled'); }
  set disabled(v) { if (v) this.setAttribute('disabled', ''); else this.removeAttribute('disabled'); }
  get checked() { return this._checked !== undefined ? this._checked : this.hasAttribute('checked'); }
  set checked(v) { this._checked = Boolean(v); }
  get open() { return this._open !== undefined ? this._open : this.hasAttribute('open'); }
  set open(v) { this._open = Boolean(v); }
  get value() {
    if (this._value !== undefined) return this._value;
    return this.tagName === 'TEXTAREA' ? this.textContent : (this.getAttribute('value') ?? '');
  }
  set value(v) { this._value = String(v); }
  get textContent() { return this._text + this.children.map((c) => c.textContent).join(''); }
  // Replacing content detaches the old children, as in a browser.
  detachChildren() { this.children.forEach((c) => { c.parentElement = null; }); this.children = []; }
  set textContent(v) { this.detachChildren(); this._text = String(v); }
  get innerHTML() { return this._html ?? this.textContent; }
  set innerHTML(v) {
    this._html = String(v);
    this.detachChildren();
    this._text = '';
    parseHtml(String(v), this.ownerDocument).forEach((child) => this.appendChild(child));
  }
  get nextElementSibling() {
    if (!this.parentElement) return null;
    const siblings = this.parentElement.children;
    return siblings[siblings.indexOf(this) + 1] || null;
  }
  setAttribute(name, value) { this.attributes[name] = String(value); if (name === 'class') this.classList.setFromString(value); }
  getAttribute(name) { return Object.prototype.hasOwnProperty.call(this.attributes, name) ? this.attributes[name] : null; }
  hasAttribute(name) { return Object.prototype.hasOwnProperty.call(this.attributes, name); }
  removeAttribute(name) { delete this.attributes[name]; if (name === 'class') this.classList.setFromString(''); }
  get childNodes() { return this.children; }
  // An element is in one place only, so one that is put somewhere leaves where it was.
  appendChild(child) { child.remove?.(); child.parentElement = this; this.children.push(child); return child; }
  insertBefore(child, before) {
    if (!before) return this.appendChild(child);
    child.remove?.();
    child.parentElement = this;
    this.children.splice(this.children.indexOf(before), 0, child);
    return child;
  }
  insertAdjacentHTML(where, html) {
    const added = parseHtml(html, this.ownerDocument);
    if (where === 'beforeend') added.forEach((child) => this.appendChild(child));
    else if (where === 'afterend') { const next = this.nextElementSibling; added.forEach((child) => this.parentElement.insertBefore(child, next)); }
    else if (where === 'afterbegin') { const first = this.children[0]; added.forEach((child) => (first ? this.insertBefore(child, first) : this.appendChild(child))); }
    else throw new Error(`no ${where} here`);
  }
  contains(other) {
    for (let cur = other; cur; cur = cur.parentElement) if (cur === this) return true;
    return false;
  }
  replaceChildren(...children) {
    this.detachChildren();
    this._text = '';
    this.append(...children);
  }
  append(...children) {
    for (const child of children) this.appendChild(typeof child === 'string' ? this.ownerDocument.createTextNode(child) : child);
  }
  remove() {
    if (!this.parentElement) return;
    this.parentElement.children.splice(this.parentElement.children.indexOf(this), 1);
    this.parentElement = null;
  }
  querySelector(sel) { return queryAll(this, sel)[0] || null; }
  querySelectorAll(sel) { return queryAll(this, sel); }
  matches(sel) { return matchesSelector(this, sel); }
  closest(sel) {
    for (let cur = this; cur && cur.matches; cur = cur.parentElement) if (cur.matches(sel)) return cur;
    return null;
  }
  addEventListener(type, fn) { (this.listeners[type] ||= []).push(fn); }
  removeEventListener(type, fn) { this.listeners[type] = (this.listeners[type] || []).filter((l) => l !== fn); }
  dispatchEvent(event) {
    // As in a browser, the path is fixed when dispatch starts: the event
    // still bubbles to the document, and composedPath() still names the
    // tapped element's ancestors, after a handler detaches it.
    const eventPath = [];
    for (let cur = this; cur; cur = cur.parentElement) eventPath.push(cur);
    if (eventPath[eventPath.length - 1] === this.ownerDocument.documentElement) eventPath.push(this.ownerDocument);
    event.target = this;
    event.composedPath = () => eventPath.slice();
    event.preventDefault ||= () => { event.defaultPrevented = true; };
    event.stopPropagation ||= () => { event.cancelBubble = true; };
    for (const node of event.bubbles ? eventPath : [this]) {
      if (event.cancelBubble) break;
      event.currentTarget = node;
      for (const fn of [...(node.listeners[event.type] || [])]) fn.call(node, event);
    }
    return !event.defaultPrevented;
  }
  focus() { this.ownerDocument.activeElement = this; }
  play() { this.playing = true; return Promise.resolve(); }
  pause() { this.playing = false; this.dispatchEvent({ type: 'pause' }); }
  scrollIntoView() {}
}

class Document {
  constructor() {
    this.readyState = 'complete';
    this.documentElement = new Element('html', this);
    this.head = new Element('head', this);
    this.documentElement.appendChild(this.head);
    this.body = new Element('body', this);
    this.documentElement.appendChild(this.body);
    this.activeElement = this.body;
    this.listeners = {};
    this.hidden = false;
  }
  createElement(tag) { return new Element(tag, this); }
  createTextNode(value) {
    const node = new Element('#text', this);
    node.textContent = value;
    return node;
  }
  querySelector(sel) { return this.documentElement.querySelector(sel); }
  querySelectorAll(sel) { return this.documentElement.querySelectorAll(sel); }
  getElementById(id) { return this.querySelector('#' + id); }
  addEventListener(type, fn) { (this.listeners[type] ||= []).push(fn); }
  removeEventListener(type, fn) { this.listeners[type] = (this.listeners[type] || []).filter((l) => l !== fn); }
  dispatchEvent(event) {
    event.currentTarget = this;
    for (const fn of [...(this.listeners[event.type] || [])]) fn.call(this, event);
    return true;
  }
}

module.exports = { Document, Element, parseHtml };
