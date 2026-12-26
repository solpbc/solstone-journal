// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext, loadWindowCatalog } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');
const { addMoves } = require('../../solstone-core-convey-shell/tests/view_moves.js');
const { firstReads } = require('../../solstone-core-convey-shell/tests/view_needs.js');
const { withWrites, writesSource } = require('../../solstone-core-convey-shell/tests/view_writes.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');
const registeredImportItems = process.argv[3] ? JSON.parse(process.argv[3]) : null;

class ClassList {
  constructor(element) {
    this.element = element;
    this.values = new Set();
  }

  setFromString(value) {
    this.values = new Set(String(value || '').split(/\s+/).filter(Boolean));
  }

  sync() {
    if (this.values.size) this.element.attributes.class = Array.from(this.values).join(' ');
    else delete this.element.attributes.class;
  }

  add(...names) {
    names.forEach((name) => this.values.add(name));
    this.sync();
  }

  remove(...names) {
    names.forEach((name) => this.values.delete(name));
    this.sync();
  }

  toggle(name, force) {
    const present = force === undefined ? !this.values.has(name) : Boolean(force);
    if (present) this.values.add(name);
    else this.values.delete(name);
    this.sync();
    return present;
  }

  contains(name) {
    return this.values.has(name);
  }
}

function dataKey(attribute) {
  return attribute.slice(5).replace(/-([a-z])/g, (_, letter) => letter.toUpperCase());
}

function selectorMatches(element, selector) {
  const attributes = [...selector.matchAll(/\[([^\]=]+)(?:=["']?([^\]"']+)["']?)?\]/g)];
  const simple = selector.replace(/\[[^\]]+\]/g, '');
  const tag = simple.match(/^[a-zA-Z][\w-]*/);
  const id = simple.match(/#([\w-]+)/);
  const classes = [...simple.matchAll(/\.([\w-]+)/g)];
  if (tag && element.tagName !== tag[0].toUpperCase()) return false;
  if (id && element.id !== id[1]) return false;
  if (classes.some((match) => !element.classList.contains(match[1]))) return false;
  return attributes.every((match) => {
    if (!element.hasAttribute(match[1])) return false;
    return match[2] === undefined || element.getAttribute(match[1]) === match[2];
  });
}

function matchesSelector(element, selector) {
  return selector.split(',').some((part) => selectorMatches(element, part.trim()));
}

function queryAll(root, selector) {
  if (selector.includes(',')) {
    const parts = selector.split(',').map((s) => s.trim()).filter(Boolean);
    const results = [];
    const seen = new Set();
    for (const part of parts) {
      for (const el of queryAll(root, part)) {
        if (!seen.has(el)) {
          seen.add(el);
          results.push(el);
        }
      }
    }
    return results;
  }
  const pieces = selector.trim().split(/\s+/);
  let candidates = [root];
  for (const piece of pieces) {
    const next = [];
    for (const candidate of candidates) {
      // A loop, not a closure: a closure over `next` keeps the matches, and
      // through `parentNode` their tree, while the engine compiles it.
      const pending = [candidate];
      while (pending.length) {
        const node = pending.pop();
        if (node !== candidate && matchesSelector(node, piece)) next.push(node);
        const kids = node.children;
        for (let i = kids.length - 1; i >= 0; i -= 1) pending.push(kids[i]);
      }
    }
    candidates = next;
  }
  return candidates;
}

function createDatasetProxy(element) {
  return new Proxy({}, {
    get(target, prop) {
      if (typeof prop === 'symbol') return target[prop];
      const attrName = 'data-' + prop.replace(/[A-Z]/g, (letter) => '-' + letter.toLowerCase());
      return element.hasAttribute(attrName) ? element.getAttribute(attrName) : undefined;
    },
    set(target, prop, value) {
      if (typeof prop === 'symbol') {
        target[prop] = value;
        return true;
      }
      const attrName = 'data-' + prop.replace(/[A-Z]/g, (letter) => '-' + letter.toLowerCase());
      element.setAttribute(attrName, String(value));
      return true;
    },
    deleteProperty(target, prop) {
      if (typeof prop === 'symbol') {
        delete target[prop];
        return true;
      }
      const attrName = 'data-' + prop.replace(/[A-Z]/g, (letter) => '-' + letter.toLowerCase());
      element.removeAttribute(attrName);
      return true;
    },
  });
}

function parseMockHtmlForWorkspace(html, doc) {
  const frag = new Element('div', doc);
  const tagRegex = /<(\/)?([a-zA-Z0-9]+)([^>]*)>|([^<]+)/g;
  let match;
  let currentParent = frag;
  const stack = [frag];

  while ((match = tagRegex.exec(html)) !== null) {
    const isClosing = match[1] === '/';
    const tagName = match[2];
    const rawAttrs = match[3];
    const textContent = match[4];

    if (textContent) {
      currentParent._textContent += textContent;
    } else if (isClosing) {
      if (stack.length > 1) {
        stack.pop();
        currentParent = stack[stack.length - 1];
      }
    } else {
      const elem = new Element(tagName, doc);
      if (rawAttrs) {
        const attrRegex = /([a-zA-Z0-9_\-]+)(?:=(?:"([^"]*)"|'([^']*)'|([^>\s]+)))?/g;
        let attrMatch;
        while ((attrMatch = attrRegex.exec(rawAttrs)) !== null) {
          const k = attrMatch[1];
          const v = attrMatch[2] ?? attrMatch[3] ?? attrMatch[4] ?? '';
          elem.setAttribute(k, v);
        }
      }
      currentParent.appendChild(elem);
      if (!['img', 'br', 'hr', 'input', 'source'].includes(tagName.toLowerCase())) {
        stack.push(elem);
        currentParent = elem;
      }
    }
  }
  return frag.children;
}

class Element {
  constructor(tagName, ownerDocument) {
    this.tagName = tagName.toUpperCase();
    this.ownerDocument = ownerDocument;
    this.attributes = {};
    this.children = [];
    this.parentElement = null;
    this.listeners = {};
    this.dataset = createDatasetProxy(this);
    this.classList = new ClassList(this);
    this.style = {};
    this.value = '';
    this._disabled = false;
    this.isContentEditable = false;
    this._textContent = '';
    this.clientHeight = 0;
    this.clientWidth = 0;
    this.currentTime = 0;
  }

  get id() { return this.getAttribute('id') || ''; }
  set id(value) { this.setAttribute('id', value); }
  get href() { return this.getAttribute('href') || ''; }
  set href(value) { this.setAttribute('href', value); }
  get src() { return this.getAttribute('src') || ''; }
  set src(value) { this.setAttribute('src', value); }
  get className() { return this.getAttribute('class') || ''; }
  set className(value) { this.setAttribute('class', value); }
  get hidden() { return this.hasAttribute('hidden'); }
  set hidden(value) { if (value) this.setAttribute('hidden', ''); else this.removeAttribute('hidden'); }
  get disabled() { return this._disabled; }
  set disabled(value) {
    this._disabled = Boolean(value);
    if (this._disabled && this.ownerDocument && this.ownerDocument.activeElement === this) {
      this.ownerDocument.activeElement = this.ownerDocument.body;
    }
  }
  get firstChild() { return this.children[0] || null; }
  get parentNode() { return this.parentElement; }
  play() { this._playing = true; }
  pause() { this._playing = false; }
  load() { this._loadCalls = (this._loadCalls || 0) + 1; }
  getContext() {
    return {
      drawImage() {}, fillRect() {}, strokeRect() {}, fillText() {}, clearRect() {},
      beginPath() {}, moveTo() {}, lineTo() {}, stroke() {}, arc() {}, fill() {},
      roundRect() {}, save() {}, restore() {}, translate() {}, scale() {},
      measureText() { return { width: 10 }; },
    };
  }
  scrollIntoView() {}

  get textContent() {
    if (this.children.length > 0) {
      return this.children.map((c) => c.textContent).join('');
    }
    return this._textContent;
  }
  set textContent(value) {
    this.children = [];
    this._textContent = String(value);
  }

  get innerHTML() {
    return this._innerHTML || this.textContent;
  }

  get outerHTML() {
    const escape = (text) => String(text).replaceAll('&', '&amp;').replaceAll('<', '&lt;')
      .replaceAll('>', '&gt;').replaceAll('"', '&quot;');
    if (this.tagName === '#TEXT') return escape(this.textContent);
    const tag = this.tagName.toLowerCase();
    const attrs = Object.entries(this.attributes).map(([key, value]) => ` ${key}="${escape(value)}"`).join('');
    const content = this.children.length ? this.children.map(child => child.outerHTML).join('') : escape(this.textContent);
    return `<${tag}${attrs}>${content}</${tag}>`;
  }

  set outerHTML(value) {
    if (!this.parentElement) return;
    this.insertAdjacentHTML('beforebegin', value);
    this.remove();
  }

  set innerHTML(value) {
    this._innerHTML = String(value);
    this.children.forEach((child) => { child.parentElement = null; });
    this.children = [];
    this._textContent = '';
    if (value && this.ownerDocument) {
      const parsedChildren = parseMockHtmlForWorkspace(value, this.ownerDocument);
      parsedChildren.forEach((child) => this.appendChild(child));
    }
  }

  setAttribute(name, value) {
    this.attributes[name] = String(value);
    if (name === 'class') this.classList.setFromString(value);
  }

  getAttribute(name) {
    return Object.prototype.hasOwnProperty.call(this.attributes, name) ? this.attributes[name] : null;
  }

  hasAttribute(name) { return Object.prototype.hasOwnProperty.call(this.attributes, name); }

  removeAttribute(name) {
    delete this.attributes[name];
    if (name === 'class') this.classList.setFromString('');
  }

  appendChild(child) {
    child.parentElement = this;
    this.children.push(child);
    return child;
  }

  insertBefore(newNode, referenceNode) {
    newNode.parentElement = this;
    const idx = this.children.indexOf(referenceNode);
    if (idx >= 0) this.children.splice(idx, 0, newNode);
    else this.children.push(newNode);
    return newNode;
  }

  append(...children) {
    children.forEach((child) => {
      if (this.children.includes(child)) child.remove();
      this.appendChild(typeof child === 'string' ? this.ownerDocument.createTextNode(child) : child);
    });
  }

  prepend(child) { this.insertBefore(child, this.children[0]); }
  close() { this.open = false; }
  showModal() { this.open = true; }

  // An element taken out of the page loses the focus in it, for good. Only
  // where a test asks for it (`doc.dropsFocus`).
  dropFocus() {
    const { ownerDocument: doc } = this;
    if (doc?.dropsFocus && doc.activeElement && doc.activeElement !== doc.body && this.contains(doc.activeElement)) doc.activeElement = doc.body;
  }

  replaceChildren(...children) {
    this.children.forEach((child) => { child.dropFocus?.(); child.parentElement = null; });
    this.children = [];
    this._textContent = '';
    this._innerHTML = '';
    this.append(...children);
  }

  insertAdjacentHTML(position, html) {
    if (!html || !this.ownerDocument) return;
    const parsed = parseMockHtmlForWorkspace(html, this.ownerDocument);
    if (position === 'beforeend') {
      parsed.forEach((child) => this.appendChild(child));
    } else if (position === 'afterbegin') {
      for (let i = parsed.length - 1; i >= 0; i--) {
        this.insertBefore(parsed[i], this.children[0]);
      }
    } else if (position === 'afterend') {
      if (this.parentElement) {
        const next = this.parentElement.children[this.parentElement.children.indexOf(this) + 1];
        parsed.forEach((child) => this.parentElement.insertBefore(child, next));
      }
    } else if (position === 'beforebegin') {
      if (this.parentElement) {
        parsed.forEach((child) => this.parentElement.insertBefore(child, this));
      }
    }
  }

  insertAdjacentElement(position, element) {
    if (position === 'afterend' && this.parentElement) {
      const siblings = this.parentElement.children;
      element.remove();
      element.parentElement = this.parentElement;
      siblings.splice(siblings.indexOf(this) + 1, 0, element);
    }
    return element;
  }

  remove() {
    this.dropFocus();
    if (this.parentElement) {
      const idx = this.parentElement.children.indexOf(this);
      if (idx >= 0) this.parentElement.children.splice(idx, 1);
      this.parentElement = null;
    }
  }

  after(node) { this.insertAdjacentElement('afterend', node); }
  before(node) {
    node.remove();
    this.parentElement.insertBefore(node, this);
  }
  get nextElementSibling() {
    const siblings = this.parentElement?.children || [];
    return siblings[siblings.indexOf(this) + 1] || null;
  }
  get lastElementChild() { return this.children[this.children.length - 1] || null; }

  querySelector(selector) { return queryAll(this, selector)[0] || null; }
  querySelectorAll(selector) { return queryAll(this, selector); }
  matches(selector) { return matchesSelector(this, selector); }

  closest(selector) {
    let current = this;
    while (current) {
      if (current.matches(selector)) return current;
      current = current.parentElement;
    }
    return null;
  }

  contains(other) {
    let current = other;
    while (current) {
      if (current === this) return true;
      current = current.parentElement;
    }
    return false;
  }

  addEventListener(type, listener) { (this.listeners[type] ||= []).push(listener); }
  removeEventListener(type, listener) {
    if (this.listeners[type]) {
      this.listeners[type] = this.listeners[type].filter((l) => l !== listener);
    }
  }

  click() { this.dispatchEvent({ type: 'click' }); }

  dispatchEvent(event) {
    event.target ||= this;
    event.currentTarget = this;
    event.stopPropagation ||= () => { event.cancelBubble = true; };
    event.preventDefault ||= () => { event.defaultPrevented = true; };
    for (const listener of [...(this.listeners[event.type] || [])]) listener.call(this, event);
    if (event.bubbles && !event.cancelBubble && this.parentElement) this.parentElement.dispatchEvent(event);
    return !event.defaultPrevented;
  }

  focus() { if (!this._disabled) this.ownerDocument.activeElement = this; }
  blur() { if (this.ownerDocument.activeElement === this) this.ownerDocument.activeElement = this.ownerDocument.body; }
  // In the page when its ancestors reach the document's root.
  get isConnected() {
    let at = this;
    while (at.parentElement) at = at.parentElement;
    return !!this.ownerDocument && at === this.ownerDocument.documentElement;
  }
  // Boxes while it is in the page and nothing above it is hidden.
  getClientRects() {
    if (!this.isConnected) return [];
    for (let at = this; at; at = at.parentElement) {
      if (at.hasAttribute('hidden') || at.style.display === 'none') return [];
    }
    return [{ width: 1, height: 1 }];
  }
  getBoundingClientRect() {
    return { top: 0, left: 0, bottom: this.clientHeight, right: this.clientWidth, width: this.clientWidth, height: this.clientHeight };
  }
}

class Document {
  constructor() {
    this.readyState = 'complete';
    this.documentElement = new Element('html', this);
    this.body = new Element('body', this);
    this.documentElement.appendChild(this.body);
    this.activeElement = this.body;
    this.listeners = {};
  }

  createElement(tagName) { return new Element(tagName, this); }
  createTextNode(value) {
    const node = this.createElement('#text');
    node.textContent = value;
    return node;
  }
  getElementById(id) { return this.querySelector('#' + id); }
  querySelector(selector) {
    if (selector === 'body') return this.body;
    return this.documentElement.querySelector(selector);
  }
  querySelectorAll(selector) { return this.documentElement.querySelectorAll(selector); }
  // Capture listeners run first and can stop the event before the others.
  addEventListener(type, listener, options) {
    const capture = options === true || Boolean(options && options.capture);
    const table = capture ? (this.captureListeners ||= {}) : this.listeners;
    (table[type] ||= []).push(listener);
  }
  removeEventListener(type, listener, options) {
    const capture = options === true || Boolean(options && options.capture);
    const table = capture ? (this.captureListeners ||= {}) : this.listeners;
    if (table[type]) {
      table[type] = table[type].filter((l) => l !== listener);
    }
  }
  dispatchEvent(event) {
    event.target ||= this;
    event.currentTarget = this;
    event.stopPropagation ||= () => { event.cancelBubble = true; };
    event.preventDefault ||= () => { event.defaultPrevented = true; };
    for (const listener of [...((this.captureListeners || {})[event.type] || [])]) listener.call(this, event);
    if (event.cancelBubble) return !event.defaultPrevented;
    for (const listener of [...(this.listeners[event.type] || [])]) listener.call(this, event);
    return !event.defaultPrevented;
  }
  contains(node) {
    return this.documentElement.contains(node);
  }
}

class Location {
  constructor(initialUrl) {
    this._url = new URL(initialUrl);
  }
  get href() { return this._url.href; }
  set href(v) { this._url = new URL(v, this._url.origin); }
  get pathname() { return this._url.pathname; }
  set pathname(v) { this._url.pathname = v; }
  get search() { return this._url.search; }
  set search(v) { this._url.search = v; }
  get hash() { return this._url.hash; }
  set hash(v) { this._url.hash = v; }
  get searchParams() { return this._url.searchParams; }
  get origin() { return this._url.origin; }
  toString() { return this.href; }
}

class History {
  constructor(initialUrl, windowRef) {
    this.stack = [initialUrl];
    this.index = 0;
    this.window = windowRef;
    this.popstateCount = 0;
    this.hashchangeCount = 0;
    this._syncLocation();
  }

  get length() { return this.stack.length; }

  _syncLocation() {
    this.window.location = new Location(this.stack[this.index]);
  }

  pushState(state, title, url) {
    const resolved = url ? new URL(url, this.window.location.origin).href : this.stack[this.index];
    this.stack = this.stack.slice(0, this.index + 1);
    this.stack.push(resolved);
    this.index = this.stack.length - 1;
    this._syncLocation();
  }

  replaceState(state, title, url) {
    const resolved = url ? new URL(url, this.window.location.origin).href : this.stack[this.index];
    this.stack[this.index] = resolved;
    this._syncLocation();
  }

  back() {
    if (this.index > 0) {
      const oldHash = new URL(this.stack[this.index]).hash;
      this.index--;
      const newUrl = this.stack[this.index];
      const newHash = new URL(newUrl).hash;
      this._syncLocation();
      this.popstateCount++;
      this.window.dispatchEvent({ type: 'popstate' });
      if (oldHash !== newHash) {
        setTimeout(() => {
          this.hashchangeCount++;
          this.window.dispatchEvent({ type: 'hashchange' });
        }, 0);
      }
    }
  }

  forward() {
    if (this.index < this.stack.length - 1) {
      const oldHash = new URL(this.stack[this.index]).hash;
      this.index++;
      const newUrl = this.stack[this.index];
      const newHash = new URL(newUrl).hash;
      this._syncLocation();
      this.popstateCount++;
      this.window.dispatchEvent({ type: 'popstate' });
      if (oldHash !== newHash) {
        setTimeout(() => {
          this.hashchangeCount++;
          this.window.dispatchEvent({ type: 'hashchange' });
        }, 0);
      }
    }
  }
}

function loadTranscriptsScript() {
  return fs.readFileSync(path.join(crateDir, 'assets/transcripts/transcripts.js'), 'utf8');
}

// Transcripts is on the view contract: its script registers, and the page
// mounts it. The harness runs the page's read store and view contract.
const viewRuntimeSource = ['store.js', 'views.js', 'focus.js']
  .map((name) => fs.readFileSync(path.join(crateDir, '../solstone-core-convey-shell/assets/static', name), 'utf8'))
  .join('\n');

const scriptSource = loadTranscriptsScript();

// Resolve the page's own copy factory for the table assertions.
// The arguments an erase line takes for a day, kept plain so a test can say which
// day reached the message.
const eraseArgs = (key) => [['when', 'date'], ['erase_day', `day-${key}`]];
const TRASH_COPY = vm.runInContext(
  scriptSource.slice(scriptSource.indexOf('  function transcriptCount('), scriptSource.indexOf('  function plainSegment('))
    + '\ntranscriptTrashCopy()',
  journalContext({ window: { JournalFormat: { eraseArgs }, SolWrites: { unsettledText: (state) => state } } }),
);

function receiptButton(notice, label) {
  const button = (notice?.buttons || []).find((item) => item.label === label);
  assert.ok(button, `the receipt carries ${label}`);
  return button;
}
const dateFormatSource = fs.readFileSync(path.join(crateDir, '../solstone-core-convey-shell/assets/static/date_format.js'), 'utf8');

// The time a segment's key gives, for the tests that don't look at how the
// reader's clock writes it.
const plainClock = (key, { seconds = false } = {}) =>
  `${key.slice(0, 2)}:${key.slice(2, 4)}${seconds ? ':' + key.slice(4, 6) : ''}`;

// A time as the page under test shows it to its reader.
const readerTime = (env, time) => env.window.JournalFormat.segmentTimeOfDay(
  time.replace(/:/g, '').padEnd(6, '0'), { seconds: time.length > 5 });

// The shell's real JournalFormat with a seeded provenance table. Seeded labels
// are synthetic and never contain the stream name they stand for, so a test
// can tell the label from the id it must keep reachable.
// `formatLocale` is the reader's clock, where a test needs one or the other.
function seededJournalFormat(labels, says = {}, formatLocale = undefined) {
  const context = { window: { createViewReady: () => () => {},}, Intl, Date, Math, Number, String, Object, Array, Set, Map, Promise, JSON, console };
  vm.createContext(context);
  loadWindowCatalog(context);
  if (formatLocale) context.window.JournalI18n = { ...context.window.JournalI18n, formatLocale };
  vm.runInContext(dateFormatSource, context);
  const format = context.window.JournalFormat;
  format.installStreamLabels({ status: 'complete', labels, says });
  return format;
}
// The shell's real JournalClock, seeded with a zone, so a date that has to be on
// the journal's clock can be told from one on the device's.
const journalClockSource = fs.readFileSync(path.join(crateDir, '../solstone-core-convey-shell/assets/static/journal_clock.js'), 'utf8');
function seededJournalClock(tz) {
  const context = { window: {}, Intl, Date, Math, Number, String, Object, Array, Set, Map, Promise, JSON, console };
  vm.createContext(context);
  loadWindowCatalog(context);
  vm.runInContext(journalClockSource, context);
  context.window.JournalClock.seed({ tz, label: '' });
  return context.window.JournalClock;
}
const apiSource = fs.readFileSync(path.join(crateDir, '../solstone-core-convey-shell/assets/static/api.js'), 'utf8');
const drawerSource = fs.readFileSync(path.join(crateDir, '../solstone-core-convey-shell/assets/static/drawer.js'), 'utf8');

function createTranscriptsDOM(options = {}) {
  const doc = new Document();

  // The page's key, as workspace.html lays it out: one item per kind, hidden
  // until the day draws that kind.
  const legend = doc.createElement('div');
  legend.id = 'trLegend';
  for (const kind of ['audio', 'screen', 'both', 'glow', 'markdown', 'social', 'browser', 'image', 'sleep', 'workout']) {
    const item = doc.createElement('span');
    item.setAttribute('data-legend-kind', kind);
    item.hidden = true;
    legend.appendChild(item);
  }
  doc.body.appendChild(legend);

  const socialFilter = doc.createElement('div');
  socialFilter.id = 'trSocialFilter';
  socialFilter.hidden = true;
  for (const mode of ['all', 'writing', 'reactions']) {
    const btn = doc.createElement('button');
    btn.type = 'button';
    btn.className = 'tr-social-chip';
    btn.setAttribute('data-social-filter', mode);
    btn.setAttribute('aria-pressed', mode === 'all' ? 'true' : 'false');
    socialFilter.appendChild(btn);
  }
  doc.body.appendChild(socialFilter);

  const latest = doc.createElement('p');
  latest.id = 'trDayLatest';
  latest.hidden = true;
  doc.body.appendChild(latest);

  const waitingSpeech = doc.createElement('p');
  waitingSpeech.id = 'trDayWaitingSpeech';
  waitingSpeech.hidden = true;
  doc.body.appendChild(waitingSpeech);

  const card = doc.createElement('div');
  card.className = 'tr-card';
  doc.body.appendChild(card);

  const timeline = doc.createElement('div');
  timeline.id = 'trTimeline';
  timeline.clientHeight = options.timelineClientHeight !== undefined ? options.timelineClientHeight : 800;
  timeline.clientWidth = 1000;
  doc.body.appendChild(timeline);

  const grid = doc.createElement('div');
  grid.id = 'trGrid';
  timeline.appendChild(grid);

  const labels = doc.createElement('div');
  labels.id = 'trLabels';
  timeline.appendChild(labels);

  const segmentsLane = doc.createElement('div');
  segmentsLane.id = 'trSegments';
  timeline.appendChild(segmentsLane);

  const bodyEventsLane = doc.createElement('div');
  bodyEventsLane.id = 'trBodyEvents';
  timeline.appendChild(bodyEventsLane);

  const selWrap = doc.createElement('div');
  selWrap.id = 'trSelWrap';
  const sel = doc.createElement('div');
  sel.className = 'tr-sel';
  const handleStart = doc.createElement('div');
  handleStart.setAttribute('data-handle', 'start');
  const handleEnd = doc.createElement('div');
  handleEnd.setAttribute('data-handle', 'end');
  sel.appendChild(handleStart);
  sel.appendChild(handleEnd);
  selWrap.appendChild(sel);
  timeline.appendChild(selWrap);

  const zoom = doc.createElement('div');
  zoom.id = 'trZoom';
  zoom.clientHeight = options.zoomClientHeight !== undefined ? options.zoomClientHeight : 800;
  zoom.clientWidth = 1000;
  doc.body.appendChild(zoom);

  const zoomStreams = doc.createElement('div');
  zoomStreams.id = 'trZoomStreams';
  zoom.appendChild(zoomStreams);

  const zoomGrid = doc.createElement('div');
  zoomGrid.id = 'trZoomGrid';
  zoom.appendChild(zoomGrid);

  const zoomLabels = doc.createElement('div');
  zoomLabels.id = 'trZoomLabels';
  zoom.appendChild(zoomLabels);

  const zoomSegments = doc.createElement('div');
  zoomSegments.id = 'trZoomSegments';
  zoom.appendChild(zoomSegments);
  const dayHead = doc.createElement('div');
  dayHead.className = 'tr-day-head';
  doc.body.appendChild(dayHead);

  const segmentPicker = doc.createElement('select');
  segmentPicker.id = 'trSegmentPicker';
  doc.body.appendChild(segmentPicker);

  const titleEl = doc.createElement('div');
  titleEl.className = 'tr-title';
  doc.body.appendChild(titleEl);

  const copyStreamBtn = doc.createElement('button');
  copyStreamBtn.id = 'trCopyStreamBtn';
  copyStreamBtn.setAttribute('aria-label', 'copy stream id');
  doc.body.appendChild(copyStreamBtn);

  const toast = doc.createElement('div');
  toast.id = 'trToast';
  doc.body.appendChild(toast);

  const rangeText = doc.createElement('div');
  rangeText.id = 'trRangeText';
  doc.body.appendChild(rangeText);

  const momentBar = doc.createElement('nav');
  momentBar.id = 'trMomentBar';
  momentBar.className = 'tr-moment-bar';
  momentBar.hidden = true;
  const momentPrev = doc.createElement('button');
  momentPrev.id = 'trMomentPrev';
  momentPrev.className = 'tr-moment-nav-btn';
  const momentPos = doc.createElement('span');
  momentPos.id = 'trMomentPos';
  momentPos.className = 'tr-moment-pos';
  const momentNext = doc.createElement('button');
  momentNext.id = 'trMomentNext';
  momentNext.className = 'tr-moment-nav-btn';
  momentBar.appendChild(momentPrev);
  momentBar.appendChild(momentPos);
  momentBar.appendChild(momentNext);
  doc.body.appendChild(momentBar);

  const tabsContainer = doc.createElement('div');
  tabsContainer.id = 'trTabs';
  doc.body.appendChild(tabsContainer);

  const panel = doc.createElement('div');
  panel.id = 'trPanel';
  panel.innerHTML = '<div class="surface-state surface-state--empty" data-day-invitation="true"></div>';
  doc.body.appendChild(panel);

  const damagedNotice = doc.createElement('div');
  damagedNotice.id = 'trDamagedNotice';
  damagedNotice.className = 'tr-damaged-notice';
  damagedNotice.hidden = true;
  doc.body.appendChild(damagedNotice);

  const warningNotice = doc.createElement('div');
  warningNotice.id = 'trWarningNotice';
  const warningSummary = doc.createElement('div');
  warningSummary.className = 'tr-warning-summary';
  const warningText = doc.createElement('span');
  warningText.id = 'trWarningText';
  const warningCaret = doc.createElement('span');
  warningCaret.id = 'trWarningCaret';
  warningSummary.appendChild(warningText);
  warningSummary.appendChild(warningCaret);
  const warningDetails = doc.createElement('ul');
  warningDetails.id = 'trWarningDetails';
  warningNotice.appendChild(warningSummary);
  warningNotice.appendChild(warningDetails);
  doc.body.appendChild(warningNotice);

  const deleteBtn = doc.createElement('button');
  deleteBtn.id = 'trDeleteBtn';
  doc.body.appendChild(deleteBtn);

  const bodyPanel = doc.createElement('div');
  bodyPanel.id = 'trBodyPanel';
  const bodyPanelTitle = doc.createElement('div');
  bodyPanelTitle.id = 'trBodyPanelTitle';
  const bodyPanelRange = doc.createElement('div');
  bodyPanelRange.id = 'trBodyPanelRange';
  const bodyPanelBody = doc.createElement('div');
  bodyPanelBody.id = 'trBodyPanelBody';
  const bodyPanelClose = doc.createElement('button');
  bodyPanelClose.id = 'trBodyPanelClose';
  bodyPanel.appendChild(bodyPanelTitle);
  bodyPanel.appendChild(bodyPanelRange);
  bodyPanel.appendChild(bodyPanelBody);
  bodyPanel.appendChild(bodyPanelClose);
  doc.body.appendChild(bodyPanel);

  // The delete dialog, as workspace.html lays it out: header, body, and the two footers.
  const deleteSegmentModal = doc.createElement('div');
  deleteSegmentModal.id = 'trDeleteSegmentModal';
  deleteSegmentModal.style.display = 'none';
  const modalPart = (tag, id, parent, hidden = false) => {
    const el = doc.createElement(tag);
    el.id = id;
    if (hidden) el.hidden = true;
    parent.appendChild(el);
    return el;
  };
  const deleteSegmentModalHeader = modalPart('div', 'trDeleteSegmentModalHeader', deleteSegmentModal);
  modalPart('h3', 'trDeleteSegmentModalTitle', deleteSegmentModalHeader);
  modalPart('span', 'trDeleteSegmentModalClose', deleteSegmentModalHeader);
  modalPart('div', 'trDeleteSegmentModalBody', deleteSegmentModal);
  const moveFoot = modalPart('div', 'trDeleteSegmentModalMoveFoot', deleteSegmentModal);
  modalPart('button', 'trDeleteSegmentModalErase', moveFoot);
  modalPart('button', 'trDeleteSegmentModalCancel', moveFoot);
  modalPart('button', 'trDeleteSegmentModalConfirm', moveFoot);
  const eraseFoot = modalPart('div', 'trDeleteSegmentModalEraseFoot', deleteSegmentModal, true);
  modalPart('button', 'trDeleteSegmentModalBack', eraseFoot);
  modalPart('button', 'trDeleteSegmentModalEraseConfirm', eraseFoot);
  doc.body.appendChild(deleteSegmentModal);

  // Select mode, as workspace.html lays it out: the header's select button, and
  // the panel with its strip and list that stands in for the transcript.
  const content = doc.createElement('div');
  content.id = 'trContent';
  card.classList.add('tr-wrap');
  modalPart('section', 'trBrowse', card, true);
  modalPart('div', 'trBrowseNav', content, true);
  modalPart('div', 'trBrowseNearby', content, true);
  doc.body.appendChild(content);
  modalPart('button', 'trSelectBtn', doc.body, true);
  if (options.stretchButton) modalPart('button', 'trStretchBtn', doc.body, true);
  const pickPanel = modalPart('div', 'trPickPanel', doc.body, true);
  const pickBar = modalPart('div', 'trPickBar', pickPanel);
  const pickIdle = modalPart('div', 'trPickIdle', pickBar);
  modalPart('input', 'trPickAll', pickIdle);
  modalPart('span', 'trPickAllLabel', pickIdle);
  modalPart('button', 'trPickDoneIdle', pickIdle);
  const pickSome = modalPart('div', 'trPickSome', pickBar, true);
  modalPart('span', 'trPickCount', pickSome);
  modalPart('button', 'trPickDelete', pickSome);
  modalPart('button', 'trPickDoneSome', pickSome);
  modalPart('div', 'trPickList', pickPanel);

  const initialEmptyIcon = doc.createElement('div');
  initialEmptyIcon.id = 'trInitialEmptyIcon';
  doc.body.appendChild(initialEmptyIcon);

  return doc;
}

class MockStorage {
  constructor() { this.store = {}; }
  getItem(k) { return Object.prototype.hasOwnProperty.call(this.store, k) ? this.store[k] : null; }
  setItem(k, v) { this.store[k] = String(v); }
  removeItem(k) { delete this.store[k]; }
}

async function createEnvironment(
  initialUrl = 'https://journal.example/app/transcripts/20200115?ref=keep',
  initialAudioState = 'analyzed',
  ignoreSegmentAbort = false,
  segments = null,
  options = {}
) {
  const doc = createTranscriptsDOM(options);
  const storage = new MockStorage();
  const notifications = [];
  const intervals = new Map();
  const returns = new Set();
  let nextIntervalId = 1;

  const windowListeners = {};
  const windowObj = { createViewReady: () => () => {}, crypto,
    addEventListener(type, listener) { (windowListeners[type] ||= []).push(listener); },
    removeEventListener(type, listener) {
      if (windowListeners[type]) {
        windowListeners[type] = windowListeners[type].filter((l) => l !== listener);
      }
    },
    dispatchEvent(event) {
      event.target ||= windowObj;
      event.currentTarget = windowObj;
      for (const listener of [...(windowListeners[event.type] || [])]) listener.call(windowObj, event);
      return !event.defaultPrevented;
    },
    solPathContext: () => ({ day: '20200115' }),
    solContinuity: { resting: () => false, onReturn(fn) { returns.add(fn); return () => returns.delete(fn); } },
    appEvents: { linkLost: () => false, onLink: () => () => {} },
    AppServices: {
      escapeHtml: (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;'),
      renderMarkdown: (s) => String(s ?? ''),
      visibleInterval(fn) { const id = nextIntervalId++; intervals.set(id, fn); return () => intervals.delete(id); },
      notifications: {
        show: (notice) => { notifications.push(notice); return notifications.length; },
        dismiss: () => {},
      },
    },
    SurfaceState: {
      serverMessageFrom: (error) => error?.serverMessage || '',
      loading: () => '<div class="surface-state surface-state--loading"></div>',
      empty: (opts = {}) => `<div class="surface-state surface-state--empty"><h2 class="surface-state-heading">${opts.heading || ''}</h2><p class="surface-state-desc">${opts.desc || ''}</p>${opts.action ? `<div class="surface-state-action">${opts.action}</div>` : ''}</div>`,
      error: ({ retry } = {}) => `<div class="surface-state surface-state--error" role="alert">${retry ? '<button class="surface-state-retry"></button>' : ''}</div>`,
    },
    JournalFormat: options.journalFormat || {
      stream: (s) => String(s ?? ''),
      streamSays: () => ({ what: null, imported: false }),
      day: (key) => `DAY-${key}`,
      eraseArgs,
    },
    JournalClock: options.journalClock,
    ApiError: class ApiError extends Error {
      constructor(opts = {}) {
        super(opts.serverMessage || 'ApiError');
        Object.assign(this, opts);
      }
    },
    ConveyIcons: {
      svg: (name) => `<svg data-icon="${name}"></svg>`,
    },
    CONVEY_COPY: {},
    localStorage: storage,
    location: null,
    history: null,
  };

  const history = new History(initialUrl, windowObj);
  windowObj.history = history;

  const segmentGetRequests = [];
  const deletes = [];
  let deleteIdCounter = 0;

  const defaultSegments = [
    { key: '114500_300', stream: 'room', start: '11:45', end: '11:50', types: ['audio'], data_state: { audio: 'analyzed' } },
    { key: '115500_300', stream: 'room', start: '11:55', end: '12:00', types: ['audio'], data_state: { audio: 'analyzed' } },
    { key: '114500_300', stream: 'desk', start: '11:45', end: '11:50', types: ['audio'], data_state: { audio: 'analyzed' } },
  ];
  const daySegments = segments !== null && segments !== undefined ? segments : defaultSegments;

  const dayPayload = {
    audio: options.audioRanges || [{ start: '00:30', end: '23:30', streams: ['room', 'desk'], state: 'analyzed' }],
    screen: options.screenRanges || [],
    segments: daySegments,
  };

  const pendingLocationGets = [];

  const posts = [];
  const originalsAsked = [];
  const requested = [];
  const mockFetch = (url, fetchOpts = {}) => {
    const urlStr = String(url);
    const signal = fetchOpts.signal;
    requested.push(urlStr);

    if (fetchOpts.method === 'POST') {
      const headers = fetchOpts.headers;
      const record = {
        url: urlStr,
        actor: headers && typeof headers.get === 'function' ? headers.get('x-solstone-actor') : null,
        body: fetchOpts.body ? JSON.parse(fetchOpts.body) : null,
      };
      // What the delete dialog asks about originals in the trash is kept apart:
      // it changes nothing. None are there unless a test says so.
      const asks = urlStr.endsWith('/originals');
      (asks ? originalsAsked : posts).push(record);
      const reply = asks ? (options.originals || noOriginals)(record)
        : options.postResponse ? options.postResponse(record) : { status: 200, body: { ok: true, asked: true } };
      return Promise.resolve(reply).then((resolved) => {
        if (resolved === 'unanswered') throw new TypeError('Failed to fetch');
        return { ok: resolved.status < 400, status: resolved.status, json: async () => resolved.body };
      });
    }

    if (urlStr.includes('/import.email/') && urlStr.endsWith('/text') && urlStr.includes('/items/')) {
      return Promise.resolve({ ok: true, status: 200, json: async () => ({ text: 'literal <example> attachment', preview: false, original: true }) });
    }
    if (urlStr === '/app/entities/api/journal') {
      return Promise.resolve({ ok: true, status: 200, json: async () => ({ entities: options.journalPeople || [] }) });
    }

    if (urlStr === '/app/speakers/api/speakers/known') {
      return Promise.resolve({ ok: true, status: 200, json: async () => ({ speakers: options.knownSpeakers || [] }) });
    }

    // A delete moves the segment to the trash unless a test answers otherwise.
    if (fetchOpts.method === 'DELETE') {
      deleteIdCounter++;
      const record = { url: urlStr, body: fetchOpts.body ? JSON.parse(fetchOpts.body) : null };
      deletes.push(record);
      const reply = options.deleteResponse
        ? options.deleteResponse(record)
        : { status: 200, body: { success: true, deleted: urlStr.split('/').pop(), trash: { id: 'trash_' + deleteIdCounter, erase_at: '2020-01-22T09:00:00Z' } } };
      return Promise.resolve(reply).then((resolved) => {
        if (resolved === 'unanswered') throw new TypeError('Failed to fetch');
        return { ok: resolved.status < 400, status: resolved.status, json: async () => resolved.body };
      });
    }

    if (urlStr.startsWith('/app/transcripts/api/location/')) {
      const mode = options.locationMode ?? 'ok';
      if (mode === 'reject') {
        return Promise.reject(new Error('Location fetch rejected'));
      }
      if (mode === 'non_ok') {
        return Promise.resolve({
          ok: false,
          status: 500,
          json: async () => ({ error: 'internal error' }),
        });
      }
      if (mode === 'empty_object') {
        return Promise.resolve({
          ok: true,
          status: 200,
          json: async () => ({}),
        });
      }
      if (mode === 'deferred') {
        let resolveDeferred;
        let rejectDeferred;
        const promise = new Promise((resolve, reject) => {
          resolveDeferred = resolve;
          rejectDeferred = reject;
        });
        pendingLocationGets.push({
          resolve: (segs = (options.locationSegments || [])) => {
            resolveDeferred({
              ok: true,
              status: 200,
              json: async () => ({ segments: segs }),
            });
          },
          reject: (err = new Error('Deferred location rejected')) => {
            rejectDeferred(err);
          },
        });
        return promise;
      }
      return Promise.resolve({
        ok: true,
        status: 200,
        json: async () => ({ segments: options.locationSegments || [] }),
      });
    }

    if (urlStr.includes('/api/browser/compare/') && options.compareAnswer) {
      return options.compareAnswer(signal);
    }
    if (urlStr.includes('/api/browser/window/')) {
      const query = new URL(urlStr, initialUrl).searchParams;
      const picks = JSON.parse(query.get('picks'));
      const items = options.previewAnswer ? options.previewAnswer(picks) : picks.map(([stream, key]) => ({
        stream, key, lines: [{ text: stream }, { text: key }],
      }));
      return Promise.resolve(items).then(value => ({ ok: true, status: 200, json: async () => ({ items: value }) }));
    }
    if (urlStr.includes('/app/transcripts/api/day/') || urlStr.includes('/api/browser/day/')) {
      if (options.dayReject) {
        return Promise.reject(new Error('Day fetch rejected'));
      }
      if (options.dayHold) {
        return options.dayHold.then(() => ({ ok: true, status: 200, json: async () => dayPayload }));
      }
      if (options.dayAnswer) {
        return options.dayAnswer(urlStr, dayPayload, signal);
      }
      return Promise.resolve({
        ok: true,
        status: 200,
        json: async () => dayPayload,
      });
    }

    if (urlStr.includes('/app/transcripts/api/ranges/')) {
      return Promise.resolve({
        ok: true,
        status: 200,
        json: async () => ({ audio: dayPayload.audio, screen: [] }),
      });
    }

    if (urlStr.includes('/app/body/api/window') && options.bodyWindow) {
      return Promise.resolve({
        ok: true,
        status: 200,
        json: async () => options.bodyWindow,
      });
    }

    if (urlStr.includes('/app/transcripts/api/segment/') && urlStr.includes('/body-window')) {
      return Promise.resolve({
        ok: true,
        status: 200,
        json: async () => ({ has_data: false }),
      });
    }

    if (urlStr.includes('/app/transcripts/api/day/') && urlStr.includes('/body-window')) {
      return Promise.resolve({
        ok: true,
        status: 200,
        json: async () => ({ has_data: false }),
      });
    }

    if (urlStr.endsWith('/transactions') && options.transactions) {
      return Promise.resolve({ok:true, status:200, json: options.transactions});
    }
    if (urlStr.includes('/app/transcripts/api/segment/')) {
      let resolveDeferred;
      let rejectDeferred;
      const promise = new Promise((resolve, reject) => {
        resolveDeferred = resolve;
        rejectDeferred = reject;
      });

      const reqRecord = {
        url: urlStr,
        fulfilled: false,
        aborted: false,
        resolve: (audioState = initialAudioState, payloadOverride) => {
          if (!reqRecord.fulfilled && !reqRecord.aborted) {
            reqRecord.fulfilled = true;
            const dataState = payloadOverride && payloadOverride.data_state !== undefined
              ? payloadOverride.data_state
              : { audio: audioState };
            resolveDeferred({
              ok: true,
              status: 200,
              json: async () => ({
                chunks: payloadOverride?.chunks ?? [],
                kind: payloadOverride?.kind,
                segment_key: payloadOverride?.segment_key,
                stream: payloadOverride?.stream,
                day: payloadOverride?.day,
                glow: payloadOverride?.glow,
                transaction: payloadOverride?.transaction,
                parts: payloadOverride?.parts,
                taught_voice: payloadOverride?.taught_voice,
                taught_face: payloadOverride?.taught_face,
                trash: payloadOverride?.trash,
                audio_file: payloadOverride?.audio_file,
                image_files: payloadOverride?.image_files,
                video_files: payloadOverride?.video_files,
                md_files: payloadOverride?.md_files,
                folder_activity: payloadOverride?.folder_activity,
                social_items: payloadOverride?.social_items,
                data_state: dataState,
                item: payloadOverride?.item,
                holds_location: payloadOverride?.holds_location,
                media_sizes: payloadOverride?.media_sizes,
                media_purged: payloadOverride?.media_purged,
                media_removal: payloadOverride?.media_removal,
                location_readings: payloadOverride?.location_readings,
                signals: { events: [] },
                speaker_labels: payloadOverride?.speaker_labels,
                transcripts_copy: payloadOverride?.transcripts_copy ?? {},
                warnings: payloadOverride?.warnings,
                warning_details: payloadOverride?.warning_details,
                damaged_lines: payloadOverride?.damaged_lines,
                processing_reason_code: payloadOverride?.processing_reason_code,
                reason_code: payloadOverride?.reason_code,
                audio_speech: payloadOverride?.audio_speech,
                granola: payloadOverride?.granola,
              }),
            });
          }
        },
        resolveStatus: (status, body = {}) => {
          if (!reqRecord.fulfilled && !reqRecord.aborted) {
            reqRecord.fulfilled = true;
            resolveDeferred({ ok: status < 400, status, json: async () => body });
          }
        },
        reject: (err = new Error('Segment fetch rejected')) => {
          if (!reqRecord.fulfilled && !reqRecord.aborted) {
            reqRecord.fulfilled = true;
            rejectDeferred(err);
          }
        },
      };

      // A completed transport can deliver after selection changes.
      if (signal && !ignoreSegmentAbort) {
        if (signal.aborted) {
          reqRecord.aborted = true;
          const err = new Error('The user aborted a request.');
          err.name = 'AbortError';
          rejectDeferred(err);
        } else {
          signal.addEventListener('abort', () => {
            if (!reqRecord.fulfilled && !reqRecord.aborted) {
              reqRecord.aborted = true;
              const err = new Error('The user aborted a request.');
              err.name = 'AbortError';
              rejectDeferred(err);
            }
          });
        }
      }

      segmentGetRequests.push(reqRecord);
      return promise;
    }

    const answer = options.answers?.[urlStr];
    return Promise.resolve({
      ok: answer !== 'failed',
      status: answer === 'failed' ? 500 : 200,
      json: async () => answer ?? {},
    });
  };

  const resizeObserverCallbacks = [];
  class MockResizeObserver {
    constructor(cb) {
      this.cb = cb;
      resizeObserverCallbacks.push(cb);
    }
    observe() {}
    unobserve() {}
    disconnect() {}
  }

  class MockMutationObserver {
    constructor(cb) { this.cb = cb; }
    observe() {}
    disconnect() {}
  }

  const silentConsole = {
    log: () => {},
    warn: () => {},
    error: () => {},
    info: () => {},
  };

  const sandbox = {
    window: windowObj,
    document: doc,
    history,
    location: windowObj.location,
    fetch: async (...args) => {
      const response = await mockFetch(...args);
      return new Response(JSON.stringify(await response.json()), { status: response.status || 200 });
    },
    URL,
    URLSearchParams,
    TextEncoder,
    TextDecoder,
    AbortController,
    ResizeObserver: MockResizeObserver,
    MutationObserver: MockMutationObserver,
    navigator: options.navigator || {},
    setTimeout,
    clearTimeout,
    setInterval: (callback) => {
      const id = nextIntervalId++;
      intervals.set(id, callback);
      return id;
    },
    clearInterval: (id) => intervals.delete(id),
    requestAnimationFrame: (callback) => setTimeout(callback, 0),
    // No desktop app around this page, so nothing is kept free at its top.
    getComputedStyle: () => ({ scrollPaddingTop: '0px' }),
    crypto,
    Headers,
    Date,
    Math,
    Number,
    String,
    Array,
    Object,
    Set,
    Map,
    WeakMap,
    WeakRef,
    JSON,
    Promise,
    TypeError,
    Error,
    Infinity,
    console: silentConsole,
    encodeURIComponent,
    IntersectionObserver: class {
      constructor(fn) { this.fn = fn; }
      // The browser tells it later, once what is watched is in the page.
      observe(target) {
        const tell = () => this.fn([{ target, isIntersecting: true }]);
        if (options.visibleTiles === 'later') setTimeout(tell, 0);
        else if (options.visibleTiles) tell();
      }
      unobserve() {}
      disconnect() {}
    },
  };

  const solQuestions = [];
  windowObj.SolQuestion = {
    ask: async (opts) => {
      solQuestions.push(opts);
      return typeof options.questionAnswer === 'function'
        ? options.questionAnswer(opts)
        : (options.questionAnswer !== undefined ? options.questionAnswer : true);
    },
  };
  windowObj.logError = (error, details) => {
    if (details?.context === 'view-dispose') throw error;
  };
  windowObj.confirm = () => {
    throw new Error('browser window.confirm must not be called');
  };

  for (const name of ['setTimeout', 'clearTimeout', 'setInterval', 'clearInterval', 'ResizeObserver', 'MutationObserver', 'IntersectionObserver']) {
    if (windowObj[name] === undefined) windowObj[name] = sandbox[name];
  }
  const context = vm.createContext(sandbox);
  loadWindowCatalog(context);
  if (options.formatLocale) windowObj.JournalI18n = { ...windowObj.JournalI18n, formatLocale: options.formatLocale };
  windowObj.JournalFormat.segmentTimeOfDay ??= plainClock;
  windowObj.JournalFormat.clockSpan ??= seededJournalFormat({}).clockSpan;
  vm.runInContext(apiSource, context);
  vm.runInContext(`{ ${shellFunction('reportingEnabled')} ${shellObject('EraseOriginals')} }`, context);
  vm.runInContext(drawerSource, context);
  windowObj.DateNav = { controlLabel: day => day };
  vm.runInContext(viewRuntimeSource, context);
  vm.runInContext(writesSource, context);
  withWrites(windowObj);
  vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets/transcripts/day-browser.js'), 'utf8'), context);
  const needs = {};
  const { register } = windowObj.SolViews;
  // What the shell gives a view that keeps its place, and what the view answers.
  let kept = null;
  windowObj.SolViews.register = (name, view) => {
    needs[name] = view.needs;
    register(name, Object.assign({}, view, {
      mount: ctx => view.mount(Object.assign(ctx, { sameJournal: options.sameJournal || (async () => true), place: options.place || null, keep: (hooks) => {
        kept = hooks;
        ctx.onDispose(() => { kept = null; });
      } })),
    }));
  };
  vm.runInContext(scriptSource, context);
  let mounted = await vm.runInContext("window.SolViews.mount(window.SolViews.routeOf(window.location).view)", context);

  mountedViews.push({
    dispose() {
      windowObj.SolViews.dispose();
      windowObj.SolWrites.dropAll();
    },
  });

  // Flush microtasks for day load
  await new Promise((r) => setTimeout(r, 10));

  const environment = {
    // Through JSON, as the shell keeps it.
    left: () => JSON.parse(JSON.stringify(kept.save())),
    needs,
    doc,
    window: windowObj,
    history,
    notifications,
    intervals,
    returned: () => Promise.all([...returns].map((fn) => fn())),
    segmentGetRequests,
    pendingLocationGets,
    posts,
    originalsAsked,
    deletes,
    solQuestions,
    view: mounted,
    context,
    requested,
    windowListeners,
    resizeObserverCallbacks,
    timelineResizeObserver: resizeObserverCallbacks[0],
    zoomResizeObserver: resizeObserverCallbacks[1],
    flushHashchanges: async () => {
      await new Promise((r) => setTimeout(r, 0));
    },
    releasePendingLocationGets: async (segs) => {
      pendingLocationGets.forEach((req) => req.resolve(segs));
      await new Promise((r) => setTimeout(r, 10));
    },
    releasePendingSegmentGets: async (audioState, payloadOverride) => {
      segmentGetRequests.forEach((req) => req.resolve(audioState, payloadOverride));
      await new Promise((r) => setTimeout(r, 10));
    },
  };
  mounted = null;
  return environment;
}

function getZoomPills(doc) {
  return doc.querySelectorAll('#trZoomSegments .tr-zoom-pill');
}

function getActiveTab(doc) {
  const activeTabBtn = doc.querySelector('#trTabs .tr-tab.active');
  return activeTabBtn ? activeTabBtn.dataset.tab : null;
}

function isDeleteBtnVisible(doc) {
  return doc.querySelector('#trDeleteBtn').classList.contains('visible');
}

// The shell's own objects, for the page to use as they are.
const appSource = fs.readFileSync(path.join(crateDir, '../solstone-core-convey-shell/assets/static/app.js'), 'utf8');
function shellPiece(opening, closing) {
  const start = appSource.indexOf(opening);
  assert.ok(start >= 0, opening);
  return appSource.slice(start, appSource.indexOf(closing, start) + closing.length);
}
const shellObject = (name) => shellPiece(`window.${name} = {`, '\n};\n');
const shellFunction = (name) => shellPiece(`function ${name}(`, '\n}\n');
const noOriginals = () => ({ status: 200, body: { goes: false, stays: false } });

const tests = [];
const mountedViews = [];

test('purchase details stay off the wire until opened, and a late answer cannot cross a selection', async () => {
  const purchase = {
    key: '120000_300', stream: 'lunchmoney.123', start: '12:00', end: '12:05',
    types: ['transaction'], data_state: { transaction: 'analyzed' }, transaction_timing: 'date_only',
  };
  const other = { key: '120500_300', stream: 'room', start: '12:05', end: '12:10',
    types: ['audio'], data_state: { audio: 'analyzed' } };
  const rows = [{payee:'<Cedar>', amount:'4.7500', currency:'usd', time:null}];
  let release;
  const env = await createEnvironment(undefined, 'analyzed', false, [purchase, other], {
    transactions: async () => rowsRead() === 1 ? rows : new Promise(resolve => { release = resolve; }),
  });
  const rowsRead = () => env.requested.filter(url => url.endsWith('/transactions')).length;
  const pill = getZoomPills(env.doc).find(p => p.dataset.stream === purchase.stream);
  assert.ok(pill.title.includes('time unknown') && !pill.title.includes('12:00'),pill.title);
  pill.dispatchEvent({type:'click'});
  await env.releasePendingSegmentGets('pending', {
    transaction: {summary:null, timing:'date_only'}, data_state: {transaction:'pending'},
  });
  assert.equal(env.doc.querySelectorAll('.tr-panel > .surface-state').length,0);
  assert.equal(env.doc.querySelectorAll('.tr-transactions').length,1);
  const poll = [...env.intervals.values()][0]();
  env.segmentGetRequests.at(-1).resolve('analyzed', {
    transaction: {summary: 'A purchase at Cedar.',timing:'date_only'}, data_state: purchase.data_state,
  });
  await poll;
  assert.equal(env.doc.querySelectorAll('.tr-transactions').length,1);
  const pane = env.doc.querySelector('.tr-transactions');
  assert.ok(pane.textContent.includes('A purchase at Cedar.'));
  const details = pane.querySelector('details');
  assert.ok(!details.open);
  assert.equal(rowsRead(),0);
  const toggle = async (open) => {
    details.open = open;
    details.dispatchEvent({type:'toggle'});
    await env.flushHashchanges();
  };
  await toggle(true);
  assert.equal(rowsRead(),1);
  assert.ok(details.textContent.includes('4.7500 USD'), details.textContent);
  assert.ok(details.textContent.includes('time unknown'));
  assert.ok(!details.querySelector('cedar'));
  await toggle(false);
  await toggle(true);
  assert.equal(rowsRead(),2);
  getZoomPills(env.doc).find(p => p.dataset.stream === other.stream).dispatchEvent({type:'click'});
  release(rows);
  await env.releasePendingSegmentGets();
  assert.ok(!details.textContent.includes('4.7500 USD'));
  assert.ok(!env.doc.querySelector('.tr-transactions'));
});

function test(name, fn) {
  tests.push({ name, fn });
}

test('filed entries leave the timed rail and stay reachable by picker and history', async () => {
  const note = {
    key: '021500_300', stream: 'import.text', start: '02:15', end: '02:20',
    types: ['markdown'], data_state: { markdown: 'analyzed' },
    item: { kind: 'notes', source: 'imported' },
  };
  const timed = {
    key: '115000_300', stream: 'room', start: '11:50', end: '11:55',
    types: ['audio'], data_state: { audio: 'analyzed' },
  };
  const env = await createEnvironment(undefined, 'analyzed', false, [note, timed], {
    postResponse: () => ({ status: 200, body: { imports: [] } }),
    journalFormat: seededJournalFormat({ room: 'room' }),
  });
  assert.deepStrictEqual(getZoomPills(env.doc).map(pill => pill.dataset.key), [timed.key]);
  assert.equal(env.doc.querySelectorAll('#trSegments .tr-seg-markdown').length, 0);
  const noteButton = env.doc.querySelector('.tr-day-imports button');
  assert.ok(noteButton);
  const date = env.window.JournalFormat.filedDay('20200115');
  assert.ok(noteButton.textContent.includes(date));
  assert.ok(!noteButton.textContent.includes(note.start));
  const picker = env.doc.getElementById('trSegmentPicker');
  const option = picker.querySelectorAll('option').find(option => option.value.includes(note.key));
  assert.ok(option);
  assert.ok(option.textContent.includes(date));
  assert.ok(!option.textContent.includes(note.start));

  picker.value = option.value;
  picker.dispatchEvent({ type: 'change' });
  const content = {
    item: note.item,
    data_state: { markdown: 'analyzed' },
    chunks: [{ type: 'markdown', time: '11:45:00', markdown: 'this is the note body' }],
  };
  await env.releasePendingSegmentGets('analyzed', content);
  assert.ok(env.window.location.hash.startsWith('#' + note.key + '/transcript'));
  const pane = env.doc.querySelector('#tr-tabpanel-transcript');
  assert.ok(pane.innerHTML.includes('this is the note body'), pane.innerHTML);
  assert.ok(!pane.innerHTML.includes('11:45'), pane.innerHTML);
  assert.equal(env.doc.querySelector('#trTabs').classList.contains('visible'), false);

  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  const deleteMeta = env.doc.querySelector('.tr-delete-segment-meta');
  assert.ok(deleteMeta.textContent.includes(date));
  assert.ok(!deleteMeta.textContent.includes(note.start));
  env.doc.querySelector('#trDeleteSegmentModalCancel').dispatchEvent({ type: 'click' });

  env.history.back();
  await env.flushHashchanges();
  assert.ok(env.doc.querySelector('.tr-day-imports button'));
  env.history.forward();
  await env.flushHashchanges();
  await env.releasePendingSegmentGets('analyzed', content);
  assert.ok(env.doc.querySelector('#tr-tabpanel-transcript').innerHTML.includes('this is the note body'));
});

test('computer activity reads as one line, and an unreadable image is marked in the day strip', async () => {
  const work = {
    key: '115000_300', stream: 'desk', start: '11:50', end: '11:55',
    types: ['desktop_activity', 'image'], data_state: { desktop_activity: 'analyzed', image: 'failed_final' },
  };
  const env = await createEnvironment(undefined, 'analyzed', false, [work], {
    postResponse: () => ({ status: 200, body: { imports: [] } }),
    journalFormat: seededJournalFormat({ desk: 'desk' }),
  });
  assert.ok(env.doc.querySelector('#trSegments .tr-seg-image.tr-seg-failed'));
  const picker = env.doc.getElementById('trSegmentPicker');
  picker.value = picker.querySelectorAll('option').find(option => option.value.includes(work.key)).value;
  picker.dispatchEvent({ type: 'change' });
  const terminal = { kind: 'terminal', exe: 'vim', cwd: '/srv/work/garden <b>', pane_title: 'notes.md' };
  await env.releasePendingSegmentGets('analyzed', {
    data_state: work.data_state,
    chunks: [{ type: 'markdown', time: '11:50:10', markdown: 'raw fields', desktop_activity: terminal }],
  });
  const html = env.doc.querySelector('#tr-tabpanel-transcript').innerHTML;
  const line = html.slice(html.indexOf('tr-entry-text'), html.indexOf('<details'));
  assert.ok(line.includes('vim') && line.includes('garden &lt;b&gt;') && line.includes('notes.md'), html);
  assert.ok(!line.includes('/srv/work') && !line.includes('raw fields'), line);
  assert.ok(html.indexOf('raw fields') > html.indexOf('<details'), 'the rest stays under technical details');
});

test('every registered DashboardImportItem renders cleanly in transcripts and unknown sources fall back without blank labels', async () => {
  assert.ok(
    Array.isArray(registeredImportItems) && registeredImportItems.length > 0,
    'registered DashboardImportItem JSON argument is required'
  );
  const segments = [];
  const streamLabels = {};
  const streamSays = {};
  registeredImportItems.forEach((item, index) => {
    const minute = String(index).padStart(2, '0');
    const stream = item.source === 'imported' ? `import.text` : `import.${item.source}`;
    streamLabels[stream] = `SEEDED-${index}`;
    streamSays[stream] = { what: null, imported: true };
    segments.push({
      key: `08${minute}00_300`,
      stream,
      start: `08:${minute}`,
      end: `08:${minute}`,
      types: ['markdown'],
      data_state: { markdown: 'analyzed' },
      item,
    });
  });
  // Negative twins: unknown and prototype-property item.source must not throw or render blank labels.
  const unknownSegs = [
    {
      key: '095000_300',
      stream: 'import.future_unmapped',
      start: '09:50',
      end: '09:50',
      types: ['markdown'],
      data_state: { markdown: 'analyzed' },
      item: { kind: 'notes', source: 'unmapped_future_source' },
    },
    {
      key: '095500_300',
      stream: 'import.proto_guard',
      start: '09:55',
      end: '09:55',
      types: ['markdown'],
      data_state: { markdown: 'analyzed' },
      item: { kind: 'notes', source: 'toString' },
    },
  ];
  streamLabels['import.future_unmapped'] = 'FUTURE-FALLBACK';
  streamSays['import.future_unmapped'] = { what: null, imported: true };
  streamLabels['import.proto_guard'] = 'PROTO-FALLBACK';
  streamSays['import.proto_guard'] = { what: null, imported: true };

  const env = await createEnvironment(undefined, 'analyzed', false, [...segments, ...unknownSegs], {
    postResponse: () => ({ status: 200, body: { imports: [] } }),
    journalFormat: seededJournalFormat(streamLabels, streamSays),
  });

  const dayButtons = env.doc.querySelectorAll('.tr-day-imports button');
  assert.ok(dayButtons.length > 0, 'date-only imports render in .tr-day-imports');
  for (const btn of dayButtons) {
    const strong = btn.querySelector('strong');
    assert.ok(strong && strong.textContent.trim().length > 0, `blank .tr-day-imports button label: ${btn.innerHTML}`);
  }
  const picker = env.doc.getElementById('trSegmentPicker');
  const options = picker.querySelectorAll('option');

  const seenNoteLabels = new Set();
  for (const seg of segments) {
    const expectedLabel = env.window.JournalFormat.importItem(seg.item);
    assert.ok(expectedLabel && expectedLabel.trim().length > 0, `empty importItem label for ${JSON.stringify(seg.item)}`);
    const opt = options.find((o) => o.value.includes(seg.key));
    assert.ok(opt, `missing picker option for ${seg.key} (${seg.item.source})`);
    assert.ok(opt.textContent.includes(expectedLabel), `picker option missing ${expectedLabel}: ${opt.textContent}`);
    if (seg.item.kind === 'notes') {
      assert.ok(
        dayButtons.some((btn) => btn.querySelector('strong')?.textContent === expectedLabel),
        `missing .tr-day-imports button for ${expectedLabel}`
      );
      seenNoteLabels.add(expectedLabel);
    }
  }
  const registeredNoteCount = registeredImportItems.filter((item) => item.kind === 'notes').length;
  assert.strictEqual(seenNoteLabels.size, registeredNoteCount, 'distinct note sources must render distinct labels');

  // Verify fallback buttons and tab label for unknown/prototype sources.
  assert.ok(
    dayButtons.some((btn) => btn.querySelector('strong')?.textContent === 'FUTURE-FALLBACK'),
    'unknown item.source falls back to stream label in .tr-day-imports'
  );
  assert.ok(
    dayButtons.some((btn) => btn.querySelector('strong')?.textContent === 'PROTO-FALLBACK'),
    'prototype item.source falls back to stream label in .tr-day-imports'
  );

  // Select one of the 6 new importers (day_one) and one unknown-source segment and verify tab/reader rendering.
  const dayOneSeg = segments.find((seg) => seg.item.source === 'day_one');
  assert.ok(dayOneSeg, 'day_one must be in registered items');
  const dayOneOpt = options.find((o) => o.value.includes(dayOneSeg.key));
  picker.value = dayOneOpt.value;
  picker.dispatchEvent({ type: 'change' });
  await env.releasePendingSegmentGets('analyzed', {
    item: dayOneSeg.item,
    data_state: { markdown: 'analyzed', audio: 'analyzed' },
    chunks: [{ type: 'markdown', time: '08:00:00', markdown: 'day one entry' }],
  });
  const dayOneTab = env.doc.querySelector('#tr-tab-transcript');
  assert.strictEqual(dayOneTab.textContent, env.window.JournalFormat.importItem(dayOneSeg.item));

  const unknownOpt = options.find((o) => o.value.includes(unknownSegs[0].key));
  picker.value = unknownOpt.value;
  picker.dispatchEvent({ type: 'change' });
  await env.releasePendingSegmentGets('analyzed', {
    item: unknownSegs[0].item,
    data_state: { markdown: 'analyzed', audio: 'analyzed' },
    chunks: [{ type: 'markdown', time: '09:50:00', markdown: 'unknown source entry' }],
  });
  const fallbackTab = env.doc.querySelector('#tr-tab-transcript');
  assert.ok(
    fallbackTab && fallbackTab.textContent.trim().length > 0,
    'unknown item.source must fall back to non-empty transcript tab label'
  );
});

test('segment picker selects the right stream and follows browser back', async () => {
  const env = await createEnvironment();
  const picker = env.doc.getElementById('trSegmentPicker');
  const pills = getZoomPills(env.doc);
  const baseline = env.history.length;
  for (const pill of [pills[0], pills[2]]) {
    picker.value = JSON.stringify([pill.dataset.stream, pill.dataset.key]);
    picker.dispatchEvent({ type: 'change' });
    await env.releasePendingSegmentGets();
    assert.ok(env.window.location.search.includes('stream=' + pill.dataset.stream));
    assert.ok(env.window.location.hash.includes(pill.dataset.key));
  }
  assert.strictEqual(env.history.length, baseline + 2);
  env.history.back();
  await env.flushHashchanges();
  await env.releasePendingSegmentGets();
  assert.strictEqual(picker.value, JSON.stringify([pills[0].dataset.stream, pills[0].dataset.key]));
});

// 1. Post-load length is the baseline. Click A's pill (first 114500_300), release the segment GET.
// Click B's pill (115500_300), release. Length is baseline+2. back, flush hashchange, release:
// A selected (visible, hash key 114500_300, search contains stream=room). back again, flush hashchange:
// not visible, no aria-selected="true" tab, location is /app/transcripts/20200115?ref=keep with empty hash.
// forward, flush hashchange, release: A selected again.
test('case 1: selection pushes history and navigating back reaches day view', async () => {
  const env = await createEnvironment();
  const baseline = env.history.length;

  const pills = getZoomPills(env.doc);
  assert.strictEqual(pills.length, 3);
  const pillA = pills[0]; // first 114500_300 (room)
  const pillB = pills[1]; // 115500_300 (room)

  pillA.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  assert.strictEqual(env.history.length, baseline + 1);

  pillB.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  assert.strictEqual(env.history.length, baseline + 2);

  env.history.back();
  await env.flushHashchanges();
  await env.releasePendingSegmentGets();
  assert.strictEqual(isDeleteBtnVisible(env.doc), true);
  assert.ok(env.window.location.hash.startsWith('#114500_300'));
  assert.ok(env.window.location.search.includes('stream=room'));

  env.history.back();
  await env.flushHashchanges();
  assert.strictEqual(isDeleteBtnVisible(env.doc), false);
  const selectedTab = env.doc.querySelector('#trTabs .tr-tab[aria-selected="true"]');
  assert.strictEqual(selectedTab, null);
  assert.strictEqual(env.window.location.pathname, '/app/transcripts/20200115');
  assert.strictEqual(env.window.location.search, '?ref=keep');
  assert.strictEqual(env.window.location.hash, '');

  env.history.forward();
  await env.flushHashchanges();
  await env.releasePendingSegmentGets();
  assert.strictEqual(isDeleteBtnVisible(env.doc), true);
  assert.ok(env.window.location.hash.startsWith('#114500_300'));
});

// 2. Click A, release. Click the audio tab. Click B, release. back, flush hashchange while
// the segment GET is still pending (exactly one new segment GET so far), then release.
// Active tab is audio, not transcript.
test('body context counts what a segment holds and never states a value', async () => {
  const bodyWindow = {
    has_data: true,
    from: '2020-01-15T11:45:00-07:00',
    to: '2020-01-15T11:50:00-07:00',
    signals: [
      { label: 'heart rate', count: 3, count_label: '3 readings' },
      { label: 'step count', count: 2, count_label: '2 entries' },
    ],
    events: [],
    sources: { chips: [{ name: 'Apple Health', count: 3, count_label: '3 entries' }] },
    hourly: [],
    // A stale payload's figures must not surface even if a server still sent them.
    heart_rate: { count: 3, label: '60-70 bpm' },
    glucose: { count: 2, range_label: '90-110 mg/dL' },
    steps: { label: '1,234 steps' },
  };
  const env = await createEnvironment(undefined, 'analyzed', false, null, { bodyWindow });
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    chunks: [{ type: 'audio', time: '11:45', text: 'hello', timestamp: 0 }],
  });
  const transcript = env.doc.querySelector('#tr-tabpanel-transcript').innerHTML;
  assert.ok(transcript.includes('heart rate · 3 readings'), transcript);
  assert.ok(transcript.includes('step count · 2 entries'), transcript);
  assert.ok(!/HR |60-70|90-110|1,234 steps/.test(transcript), transcript);
});

// A missing original a trash item holds: the notice above the transcript and
// the purged state each carry the reason and the way to the trash; one that
// isn't in the trash carries neither link nor recover line.
test('a missing original in the trash carries the way to the trash', async () => {
  const removal = (inTrash) => ({ audio: 'AUDIO-REASON', screen: null, audio_in_trash: inTrash, screen_in_trash: false });
  for (const inTrash of [true, false]) {
    const notice = await createEnvironment(undefined, 'analyzed', false);
    getZoomPills(notice.doc)[0].dispatchEvent({ type: 'click' });
    await notice.releasePendingSegmentGets('analyzed', {
      chunks: [{ type: 'audio', time: '11:45', text: 'hello', timestamp: 0 }],
      media_purged: { audio: true, screen: false },
      media_removal: removal(inTrash),
    });
    const transcript = notice.doc.querySelector('#tr-tabpanel-transcript').innerHTML;
    const line = (transcript.match(/<div class="tr-purge-notice"[^>]*>([\s\S]*?)<\/div>/) || [])[1] || '';
    assert.ok(line.startsWith('AUDIO-REASON'), transcript);
    assert.strictEqual(line.includes('href="/app/settings#trash"'), inTrash, line);

    const empty = await createEnvironment(undefined, 'analyzed', false);
    getZoomPills(empty.doc)[0].dispatchEvent({ type: 'click' });
    await empty.releasePendingSegmentGets('purged', {
      chunks: [],
      data_state: { audio: 'purged' },
      media_purged: { audio: true, screen: false },
      media_removal: removal(inTrash),
    });
    const state = empty.doc.querySelector('#tr-tabpanel-transcript').innerHTML;
    assert.ok(/class="surface-state-heading">AUDIO-REASON</.test(state), state);
    assert.strictEqual(/class="surface-state-desc">[^<]+</.test(state), inTrash, state);
    assert.strictEqual(/class="surface-state-action"><a href="\/app\/settings#trash"/.test(state), inTrash, state);
  }
});

// An Apple Health window's page on a day the owner hid: its card says so, has
// no details to open, and keeps the way to the Body page, where unhide is.
const BODY_SEGMENTS = [
  { key: '090000_3600', stream: 'import.apple_health', start: '09:00', end: '10:00', types: ['markdown'], data_state: {} },
];

async function bodyCard(bodyWindow) {
  const env = await createEnvironment(undefined, 'analyzed', false, BODY_SEGMENTS, { bodyWindow });
  const picker = env.doc.getElementById('trSegmentPicker');
  picker.value = JSON.stringify(['import.apple_health', '090000_3600']);
  picker.dispatchEvent({ type: 'change' });
  await env.releasePendingSegmentGets('analyzed', { chunks: [] });
  return env.doc.querySelector('#tr-tabpanel-transcript').innerHTML;
}

test('a body segment on a hidden day says the day is hidden and keeps only the body page link', async () => {
  const card = await bodyCard({ hidden: true, has_data: false, signals: [], events: [], sources: { chips: [] }, hourly: [] });
  assert.ok(card.includes('tr-body-context-card'), card);
  assert.ok(/<p data-copy-key="body-hidden">/.test(card), card);
  assert.ok(!card.includes('data-action="open-body-window"'), card);
  assert.ok(card.includes('href="/app/body/20200115"'), card);
  const open = await bodyCard({ hidden: false, has_data: true, signals: [{ label: 'heart rate', count: 3, count_label: '3 readings' }], events: [], sources: { chips: [] }, hourly: [] });
  assert.ok(!open.includes('data-copy-key="body-hidden"'), open);
  assert.ok(open.includes('data-action="open-body-window"'), open);
});

// A screenshot is its own one-second segment in a device's screenshots stream.
const SHOT_SEGMENTS = [
  { key: '114715_1', stream: 'phone_screenshots', start: '11:47', end: '11:48', types: ['screen'], data_state: { screen: 'analyzed' } },
];

function shotFormat() {
  return {
    stream: (s) => (s === 'phone_screenshots' ? 'your phone · screenshots' : String(s ?? '')),
    streamSays: (s) => (s === 'phone_screenshots' ? { what: 'screenshots', imported: false } : { what: null, imported: false }),
    day: (key) => `DAY-${key}`,
  };
}

function shotChunk(text, markdown = '') {
  return {
    type: 'screen',
    time: '11:47:15',
    timestamp: 0,
    markdown,
    basic: false,
    screenshot: { width: 1179, height: 2556, text },
    source_ref: {
      frame_id: 1,
      filename: 'screenshot_screen.jsonl',
      raw: 'screenshot_screen.png',
      media_kind: 'image',
      monitor: 'screenshot',
      offset: 0,
      analysis: text === 'searchable' ? { primary: 'media', visual_description: 'a boarding pass' } : null,
    },
  };
}

async function shotEnvironment(text, markdown) {
  const env = await createEnvironment(undefined, 'analyzed', false, SHOT_SEGMENTS, { journalFormat: shotFormat() });
  // Keep the rendered text in its own element, so the stand-in DOM can read it.
  env.window.AppServices.renderMarkdown = (source) => `<div class="md">${String(source ?? '')}</div>`;
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    data_state: { screen: text === 'searchable' ? 'analyzed' : 'pending' },
    chunks: [shotChunk(text, markdown)],
    image_files: { 'screenshot_screen.png': '/app/transcripts/api/media/shot.png' },
  });
  return env;
}

test('a screenshot says for itself where its text stands, with no second card or line', async () => {
  for (const [text, state] of [['waiting', 'pending'], ['no_processing', 'pending'], ['unreadable', 'failed_final']]) {
    const env = await createEnvironment(undefined, 'analyzed', false, SHOT_SEGMENTS, { journalFormat: shotFormat() });
    click(getZoomPills(env.doc)[0]);
    await env.releasePendingSegmentGets(state, {
      data_state: { screen: state },
      chunks: [shotChunk(text)],
      image_files: { 'screenshot_screen.png': '/app/transcripts/api/media/shot.png' },
    });
    for (const tab of ['transcript', 'screen']) {
      if (tab !== 'transcript') click(env.doc.querySelector(`#trTabs .tr-tab[data-tab="${tab}"]`));
      await new Promise(resolve => setTimeout(resolve, 10));
      const pane = env.doc.querySelector(`#tr-tabpanel-${tab}`);
      assert.ok(pane.querySelector('.tr-entry-screenshot'), `${text} on ${tab}`);
      assert.equal(pane.querySelector('.surface-state'), null, `${text} on ${tab}`);
      assert.equal(pane.querySelector('[data-role="lost-part"]'), null, `${text} on ${tab}`);
    }
  }
});

test('a screenshot pill names one moment, not a stretch', async () => {
  const env = await createEnvironment(undefined, 'analyzed', false, SHOT_SEGMENTS, { journalFormat: shotFormat() });
  const pill = getZoomPills(env.doc)[0];
  assert.ok(pill.classList.contains('tr-zoom-pill-shot'), pill.className);
  assert.ok(pill.getAttribute('aria-label').includes('11:47'), pill.getAttribute('aria-label'));
  assert.ok(!pill.getAttribute('aria-label').includes('11:48'), pill.getAttribute('aria-label'));
  assert.ok(!pill.title.includes('11:48'), pill.title);
  const option = env.doc.querySelectorAll('#trSegmentPicker option').find((item) => String(item.value).includes('114715_1'));
  assert.ok(option, 'the picker lists the screenshot');
  assert.ok(!option.textContent.includes('11:48'), option.textContent);
});

test('a screenshot opens the frame viewer from a button a keyboard reaches', async () => {
  const env = await shotEnvironment('searchable', '### 11:47:15\n\nGate B14');
  const entry = env.doc.querySelector('#tr-tabpanel-transcript .tr-entry-screenshot');
  assert.ok(entry, env.doc.querySelector('#tr-tabpanel-transcript').innerHTML);
  const opener = entry.querySelector('.tr-entry-shot-open');
  assert.ok(opener, entry.innerHTML);
  assert.strictEqual(opener.tagName, 'BUTTON');
  assert.strictEqual(opener.getAttribute('type'), 'button');
  const image = opener.querySelector('img.tr-entry-shot');
  assert.ok(image, opener.innerHTML);
  assert.ok(image.getAttribute('alt'), 'the image keeps its alt');
  // A screen reader hears the label once: it names the button and is not read again.
  const label = entry.querySelector('.tr-shot-label');
  assert.ok(label.id, 'the label has an id');
  assert.strictEqual(opener.getAttribute('aria-labelledby'), label.id);
  assert.strictEqual(label.getAttribute('aria-hidden'), 'true');
  assert.strictEqual(entry.querySelectorAll('.sr-only').length, 0);
  opener.dispatchEvent({ type: 'click', stopPropagation() {} });
  assert.ok(env.doc.querySelector('.tr-screenshot-modal'), 'the viewer opened');
  assert.strictEqual(env.doc.querySelector('.tr-modal-badge-category'), null);
  assert.strictEqual(env.doc.querySelector('.tr-modal-description').textContent, 'a boarding pass');
});

test('the frame viewer keeps its keys from the page under it', async () => {
  const env = await shotEnvironment('searchable', 'Gate B14');
  const heard = [];
  // A stand-in for a page shortcut such as the day's arrow keys.
  env.doc.addEventListener('keydown', (event) => heard.push(event.key));
  const opener = env.doc.querySelector('#tr-tabpanel-transcript .tr-entry-shot-open');
  opener.focus();
  opener.dispatchEvent({ type: 'click', stopPropagation() {} });
  assert.ok(env.doc.querySelector('.tr-screenshot-modal'), 'the viewer opened');
  env.doc.dispatchEvent({ type: 'keydown', key: 'ArrowLeft' });
  env.doc.dispatchEvent({ type: 'keydown', key: 't' });
  await new Promise((resolve) => setImmediate(resolve));
  assert.deepStrictEqual(heard, []);
  assert.ok(env.doc.querySelector('.tr-screenshot-modal'), 'still open');
  env.doc.dispatchEvent({ type: 'keydown', key: 'Escape' });
  assert.strictEqual(env.doc.querySelector('.tr-screenshot-modal'), null);
  assert.strictEqual(env.doc.activeElement, opener, 'focus returns to the screenshot');
  env.doc.dispatchEvent({ type: 'keydown', key: 'ArrowLeft' });
  assert.deepStrictEqual(heard, ['ArrowLeft']);
});

test("a screenshot's delete states its own reach: the screenshot and what was made from it", async () => {
  const env = await shotEnvironment('searchable', 'Gate B14');
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  const items = env.doc.querySelectorAll('#trDeleteSegmentModalBody .tr-delete-segment-list li');
  // Two parts, where a recording's segment lists four.
  assert.strictEqual(items.length, 2);
  const meta = env.doc.querySelector('#trDeleteSegmentModalBody .tr-delete-segment-meta').textContent;
  assert.ok(meta.includes('11:47'), meta);
  assert.ok(!meta.includes('11:48'), meta);
});

test("a screenshot shows its caption and text without the frame's time and category metadata", async () => {
  const env = await shotEnvironment('searchable', '### 11:47:15\n\n**Category:** media\n\n### Itinerary\nGate B14\n\n**Category:** round trip');
  const desc = env.doc.querySelector('#tr-tabpanel-transcript .tr-entry-screenshot .tr-entry-desc .md').textContent;
  assert.ok(!desc.includes('11:47:15'), desc);
  assert.ok(!desc.includes('**Category:** media'), desc);
  assert.ok(desc.includes('### Itinerary'), desc);
  assert.ok(desc.includes('Gate B14'), desc);
  assert.ok(desc.includes('**Category:** round trip'), desc);
});

test('a screenshot says where its text stands in each state', async () => {
  const waiting = await shotEnvironment('waiting');
  const waitingEntry = waiting.doc.querySelector('#tr-tabpanel-transcript .tr-entry-screenshot');
  assert.ok(waitingEntry.querySelector('.tr-shot-waiting'), waitingEntry.innerHTML);
  assert.strictEqual(waitingEntry.querySelector('.tr-shot-final'), null);

  const unset = await shotEnvironment('no_processing');
  const unsetEntry = unset.doc.querySelector('#tr-tabpanel-transcript .tr-entry-screenshot');
  const link = unsetEntry.querySelector('.tr-shot-final .tr-shot-action a');
  assert.ok(link, unsetEntry.innerHTML);
  // Thinking's own address: a move in the page to it takes the read the page
  // starts for it at the move, which a bare /app/thinking doesn't match.
  assert.strictEqual(link.getAttribute('href'), '/app/thinking/');

  const failed = await shotEnvironment('unreadable');
  const failedEntry = failed.doc.querySelector('#tr-tabpanel-transcript .tr-entry-screenshot');
  const retry = failedEntry.querySelector('.tr-shot-final .tr-analyze-action');
  assert.ok(retry, failedEntry.innerHTML);
  assert.strictEqual(retry.getAttribute('data-modality'), 'screen');
  assert.strictEqual(retry.getAttribute('aria-label'), null, 'try again names itself');
});

// An entry with something in its audio tab.
const HEARD = { chunks: [{ type: 'audio', time: '11:45:00', timestamp: 0, text: 'hello' }] };

test('case 2: back navigation preserves previously active tab', async () => {
  const env = await createEnvironment();
  const pills = getZoomPills(env.doc);

  pills[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', HEARD);

  const audioTabBtn = env.doc.querySelector('#trTabs .tr-tab[data-tab="audio"]');
  assert.ok(audioTabBtn);
  audioTabBtn.dispatchEvent({ type: 'click' });
  assert.strictEqual(getActiveTab(env.doc), 'audio');

  pills[1].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', HEARD);

  const getCountBeforeBack = env.segmentGetRequests.length;
  env.history.back();
  await env.flushHashchanges();

  assert.strictEqual(env.segmentGetRequests.length, getCountBeforeBack + 1);
  await env.releasePendingSegmentGets('analyzed', HEARD);
  assert.strictEqual(getActiveTab(env.doc), 'audio');
});

// 3. Click A, release. Click B, release. Note length. Click B's audio tab. Length unchanged.
// back, flush hashchange, release: A selected.
test('case 3: tab switches replace history and do not add entries', async () => {
  const env = await createEnvironment();
  const pills = getZoomPills(env.doc);

  pills[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', HEARD);
  pills[1].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', HEARD);

  const lengthBeforeTab = env.history.length;
  const audioTabBtn = env.doc.querySelector('#trTabs .tr-tab[data-tab="audio"]');
  assert.ok(audioTabBtn);
  audioTabBtn.dispatchEvent({ type: 'click' });
  assert.strictEqual(env.history.length, lengthBeforeTab);

  env.history.back();
  await env.flushHashchanges();
  await env.releasePendingSegmentGets('analyzed', HEARD);
  assert.ok(env.window.location.hash.startsWith('#114500_300'));
});

// 4. Click the first 114500_300 pill, release. Click that same pill again, release. Length unchanged
// from after the first click. Click the later 114500_300 pill, release. Length grew by 1.
// Search contains stream=desk. back: fragment unchanged, so hashchange count for this back is 0.
// Exactly one new segment GET and its URL contains /room/. Release. Delete button visible and
// search contains stream=room.
test('case 4: same key across different streams disambiguates and fires popstate without hashchange', async () => {
  const env = await createEnvironment();
  const pills = getZoomPills(env.doc);
  const pillA = pills[0]; // 114500_300 room
  const pillTwin = pills[2]; // 114500_300 desk

  pillA.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  const lengthAfterFirst = env.history.length;

  pillA.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  assert.strictEqual(env.history.length, lengthAfterFirst);

  pillTwin.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  assert.strictEqual(env.history.length, lengthAfterFirst + 1);
  assert.ok(env.window.location.search.includes('stream=desk'));

  const hashchangesBeforeBack = env.history.hashchangeCount;
  const getsBeforeBack = env.segmentGetRequests.length;
  env.history.back();
  await env.flushHashchanges();

  assert.strictEqual(env.history.hashchangeCount, hashchangesBeforeBack);
  assert.strictEqual(env.segmentGetRequests.length, getsBeforeBack + 1);
  assert.ok(env.segmentGetRequests[getsBeforeBack].url.includes('/room/'));

  await env.releasePendingSegmentGets();
  assert.strictEqual(isDeleteBtnVisible(env.doc), true);
  assert.ok(env.window.location.search.includes('stream=room'));
});

// A back to another entry reads it only once the journal has said it is still this
// one. Where it is another, nothing of the entry is asked for.
test('case 4b: a back reads its entry once the journal has said who it is', async () => {
  for (const same of [true, false]) {
    let say = null;
    let asked = 0;
    const env = await createEnvironment(undefined, undefined, undefined, undefined, { sameJournal: () => { asked += 1; return new Promise((done) => { say = done; }); } });
    const pills = getZoomPills(env.doc);
    pills[0].dispatchEvent({ type: 'click' });
    await env.releasePendingSegmentGets();
    pills[2].dispatchEvent({ type: 'click' });
    await env.releasePendingSegmentGets();
    assert.strictEqual(asked, 0, 'an entry the owner opens is read at once');
    const before = env.segmentGetRequests.length;
    env.history.back();
    await env.flushHashchanges();
    assert.strictEqual(env.segmentGetRequests.length, before);
    say(same);
    await new Promise((done) => setTimeout(done, 10));
    assert.strictEqual(env.segmentGetRequests.length, before + (same ? 1 : 0));
    if (!same) {
      env.window.dispatchEvent({ type: 'click' });
      env.doc.querySelector('.surface-state-retry').dispatchEvent({ type: 'click' });
      assert.strictEqual(env.segmentGetRequests.length, before, 'a press asks who answers again');
      say(true);
      await new Promise((done) => setTimeout(done, 10));
      assert.strictEqual(env.segmentGetRequests.length, before + 1);
    }
    await env.releasePendingSegmentGets();
  }
});

// The keys of the two entries differ, so the back is told twice.
test('case 4d: one back asks who answers once, and a no is not asked again until the owner presses', async () => {
  for (const same of [true, false]) {
    const asks = [];
    const env = await createEnvironment(undefined, undefined, undefined, undefined, { sameJournal: () => new Promise((done) => { asks.push(done); }) });
    const pills = getZoomPills(env.doc);
    pills[0].dispatchEvent({ type: 'click' });
    await env.releasePendingSegmentGets();
    pills[1].dispatchEvent({ type: 'click' });
    await env.releasePendingSegmentGets();
    const told = env.history.hashchangeCount;
    const before = env.segmentGetRequests.length;
    env.history.back();
    assert.strictEqual(asks.length, 1, 'asked as the back is told');
    await env.flushHashchanges();
    assert.strictEqual(env.history.hashchangeCount, told + 1, 'control: told again for its hash');
    asks[0](same);
    await new Promise((done) => setTimeout(done, 10));
    assert.strictEqual(env.segmentGetRequests.length, before + (same ? 1 : 0));
    if (same) {
      // The entry couldn't be read. Once the link is back it is read again.
      env.segmentGetRequests[before].resolveStatus(500);
      await new Promise((done) => setTimeout(done, 10));
      await env.returned();
      assert.strictEqual(env.segmentGetRequests.length, before + 2);
      assert.strictEqual(asks.length, 1);
    } else {
      env.window.dispatchEvent({ type: 'click' });
      await env.returned();
      await new Promise((done) => setTimeout(done, 10));
      assert.strictEqual(asks.length, 1, 'nothing asks by itself, whatever was pressed before');
      const retry = env.doc.querySelector('.surface-state-retry');
      retry.dispatchEvent({ type: 'click' });
      assert.strictEqual(asks.length, 2, 'a press asks again');
      asks[1](true);
      await new Promise((done) => setTimeout(done, 10));
      assert.strictEqual(env.segmentGetRequests.length, before + 1);
    }
    await env.releasePendingSegmentGets();
  }
});

test('case 4c: a back while the entry it leaves is still loading opens the one before, at its own address', async () => {
  let say = null;
  const env = await createEnvironment(undefined, undefined, undefined, undefined, { sameJournal: () => new Promise((done) => { say = done; }) });
  const pills = getZoomPills(env.doc);
  pills[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  const address = env.window.location.href;
  pills[2].dispatchEvent({ type: 'click' });
  assert.notStrictEqual(env.window.location.href, address, 'control: another entry');
  env.history.back();
  await env.flushHashchanges();
  // The answer for the entry that was left comes before the journal's name.
  await env.releasePendingSegmentGets();
  assert.strictEqual(env.window.location.href, address);
  const before = env.segmentGetRequests.length;
  say(true);
  await new Promise((done) => setTimeout(done, 10));
  assert.strictEqual(env.segmentGetRequests.length, before + 1);
  assert.ok(env.segmentGetRequests[before].url.includes('/room/'));
  await env.releasePendingSegmentGets();
  assert.strictEqual(env.window.location.href, address);
  assert.strictEqual(isDeleteBtnVisible(env.doc), true);
});

// 5. Boot with https://journal.example/app/transcripts/20200115?ref=keep&stream=room#114500_300/audio.
// After the day settles, release the one segment GET. Delete button visible, search contains stream=room,
// hash is #114500_300/audio, active tab audio. history.length still 1.
test('case 5: deep link boot selects segment without adding history entry', async () => {
  const env = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep&stream=room#114500_300/audio'
  );

  await env.releasePendingSegmentGets('analyzed', HEARD);
  assert.strictEqual(isDeleteBtnVisible(env.doc), true);
  assert.ok(env.window.location.search.includes('stream=room'));
  assert.strictEqual(env.window.location.hash, '#114500_300/audio');
  assert.strictEqual(getActiveTab(env.doc), 'audio');
  assert.strictEqual(env.history.length, 1);
});

// 6. Real delete path. Click A, release. Click B, release. Click A again, release. Length is baseline+3.
// Click #trDeleteBtn, then await window.confirmDeleteSegment() (move to the trash).
// back, flush hashchange, release: B selected (key 115500_300).
// back again, flush hashchange: not visible, no selected tab, and the location still has hash
// #114500_300/ and search stream=room (the earlier A entry was not rewritten).
test('case 6: delete flow navigation preserves past entries and leaves unselected on deleted segment', async () => {
  const env = await createEnvironment();
  const baseline = env.history.length;
  const pills = getZoomPills(env.doc);

  pills[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  pills[1].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  pills[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  assert.strictEqual(env.history.length, baseline + 3);

  const deleteBtn = env.doc.querySelector('#trDeleteBtn');
  deleteBtn.dispatchEvent({ type: 'click' });
  await env.window.confirmDeleteSegment();

  env.history.back();
  await env.flushHashchanges();
  await env.releasePendingSegmentGets();
  assert.strictEqual(isDeleteBtnVisible(env.doc), true);
  assert.ok(env.window.location.hash.startsWith('#115500_300'));

  env.history.back();
  await env.flushHashchanges();
  assert.strictEqual(isDeleteBtnVisible(env.doc), false);
  const selectedTab = env.doc.querySelector('#trTabs .tr-tab[aria-selected="true"]');
  assert.strictEqual(selectedTab, null);
  assert.ok(env.window.location.hash.startsWith('#114500_300'));
  assert.ok(env.window.location.search.includes('stream=room'));
});

// 7. Click A, release. Click B, release. Record segment-GET count. back, flush the hashchange macrotask
// BEFORE releasing the segment promise. The new segment-GET count is exactly 1. Hashchange dispatched once
// for this back, and popstate already ran. Then release. Active tab is transcript (the hash tab).
test('case 7: hashchange macrotask does not duplicate in-flight fetch', async () => {
  const env = await createEnvironment();
  const pills = getZoomPills(env.doc);

  pills[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  pills[1].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();

  const getCount = env.segmentGetRequests.length;
  const popstateBefore = env.history.popstateCount;
  const hashchangeBefore = env.history.hashchangeCount;

  env.history.back();
  await env.flushHashchanges(); // Flush hashchange macrotask before releasing promise

  assert.strictEqual(env.history.popstateCount, popstateBefore + 1);
  assert.strictEqual(env.history.hashchangeCount, hashchangeBefore + 1);
  assert.strictEqual(env.segmentGetRequests.length, getCount + 1);

  await env.releasePendingSegmentGets();
  assert.strictEqual(getActiveTab(env.doc), 'transcript');
});

// 8. Click A, release. Note length. Dispatch ] on document with target.tagName BODY
// (not INPUT or TEXTAREA), isContentEditable false, preventDefault. Length grew by 1.
// back, flush hashchange, release: A selected (key 114500_300, stream=room).
test('case 8: bracket keyboard navigation pushes history and restores on back', async () => {
  const env = await createEnvironment();
  const pills = getZoomPills(env.doc);

  pills[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  const lengthBefore = env.history.length;

  env.doc.dispatchEvent({
    type: 'keydown',
    key: ']',
    target: env.doc.body,
    preventDefault: () => {},
  });
  await env.releasePendingSegmentGets();
  assert.strictEqual(env.history.length, lengthBefore + 1);

  env.history.back();
  await env.flushHashchanges();
  await env.releasePendingSegmentGets();
  assert.ok(env.window.location.hash.startsWith('#114500_300'));
  assert.ok(env.window.location.search.includes('stream=room'));
});

// 9. Click A, release. Note length and popstate count. Set the location to B without
// going through history.back or pushState: search ?ref=keep&stream=room, hash #115500_300/transcript,
// href kept absolute. Do not fire popstate. Deliver hashchange via setTimeout(0). Flush that macrotask,
// release the segment GET. B selected (key 115500_300). Length unchanged. Popstate count unchanged.
test('case 9: standalone hashchange selects segment without popstate or stack growth', async () => {
  const env = await createEnvironment();
  const pills = getZoomPills(env.doc);

  pills[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();

  const lengthBefore = env.history.length;
  const popstateBefore = env.history.popstateCount;

  env.window.location.search = '?ref=keep&stream=room';
  env.window.location.hash = '#115500_300/transcript';

  setTimeout(() => {
    env.window.dispatchEvent({ type: 'hashchange' });
  }, 0);

  await env.flushHashchanges();
  await env.releasePendingSegmentGets();

  assert.strictEqual(isDeleteBtnVisible(env.doc), true);
  assert.ok(env.window.location.hash.startsWith('#115500_300'));
  assert.strictEqual(env.history.length, lengthBefore);
  assert.strictEqual(env.history.popstateCount, popstateBefore);
});

test('deleting one stream keeps its same-key sibling selectable', async () => {
  const env = await createEnvironment();
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  await env.window.confirmDeleteSegment();
  const remaining = getZoomPills(env.doc);
  assert.strictEqual(remaining.length, 2);
  remaining[1].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  assert.ok(env.window.location.search.includes('stream=desk'));
  assert.ok(env.segmentGetRequests.at(-1).url.includes('/desk/114500_300'));
});

test('recover on the receipt restores the selected stream alongside its same-key sibling', async () => {
  const env = await createEnvironment(undefined, 'analyzed', false, null, {
    postResponse: (record) => ({ status: 200, body: { done: record.body.ids, failed: [] } }),
  });
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  await env.window.confirmDeleteSegment();
  assert.strictEqual(getZoomPills(env.doc).length, 2);
  const recover = receiptButton(env.notifications.at(-1), TRASH_COPY.buttons.recover);
  await recover.onClick();
  assert.strictEqual(getZoomPills(env.doc).length, 3);
});

test('a Transcripts poll that finds a trashed recording retires its reader and actions', async () => {
  const env = await createEnvironment(undefined, 'analyzing');
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  assert.ok(isDeleteBtnVisible(env.doc));
  const poll = [...env.intervals.values()][0]();
  env.segmentGetRequests.at(-1).resolveStatus(200, { trash: { erase_at: '2020-01-22T09:00:00Z' } });
  await poll;
  assert.strictEqual(env.intervals.size, 0);
  assert.ok(!isDeleteBtnVisible(env.doc));
  assert.strictEqual(env.doc.querySelectorAll('#trTabs .tr-tab').length, 0);
  assert.ok(env.doc.querySelector('#trPanel [data-open-trash]'));
});

test('no-speech analysis finishes polling and renders the terminal segment without navigation', async () => {
  const env = await createEnvironment(undefined, 'analyzing');
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  assert.strictEqual(env.intervals.size, 1);
  assert.ok(env.doc.querySelector('#tr-tabpanel-transcript').innerHTML.includes('tr-analyzing-state'));
  const historyLength = env.history.length;
  const poll = [...env.intervals.values()][0]();
  env.segmentGetRequests.at(-1).resolve('empty');
  await poll;
  assert.strictEqual(env.intervals.size, 0);
  assert.ok(!env.doc.querySelector('#tr-tabpanel-transcript').innerHTML.includes('tr-analyzing-state'));
  assert.strictEqual(getActiveTab(env.doc), 'transcript');
  assert.strictEqual(env.history.length, historyLength);
  assert.strictEqual(isDeleteBtnVisible(env.doc), true);
});

// One of two sound files is finished and the other is still owed.
const halfHeard = (audio, extra = {}) => ({
  data_state: { audio },
  audio_file: '/app/transcripts/api/serve_file/20200115/room/114500_300/mic_audio.flac',
  media_sizes: { audio: 5000000 },
  chunks: [{ type: 'audio', time: '11:45:01', timestamp: 1000, markdown: 'words already here' }],
  ...extra,
});
const openTab = (env, tab) => click(env.doc.querySelector(`#trTabs .tr-tab[data-tab="${tab}"]`));

test('work still owed shows above the finished entries on its own tab, with nothing that reaches the whole recording', async () => {
  for (const [state, button] of [['pending', true], ['failed', true], ['analyzing', false]]) {
    const env = await createEnvironment();
    click(getZoomPills(env.doc)[0]);
    await env.releasePendingSegmentGets(state, halfHeard(state));
    const together = env.doc.querySelector('#tr-tabpanel-transcript');
    assert.ok(together.textContent.includes('words already here'), state);
    assert.equal(together.querySelector('.surface-state'), null, `${state}: the combined tab has no card`);

    openTab(env, 'audio');
    const pane = env.doc.querySelector('#tr-tabpanel-audio');
    assert.equal(pane.querySelectorAll('.surface-state').length, 1, state);
    assert.ok(pane.innerHTML.indexOf('surface-state') < pane.innerHTML.indexOf('tr-unified'), `${state}: above the entries`);
    assert.ok(pane.textContent.includes('words already here'), state);
    assert.equal(pane.querySelectorAll('.tr-analyze-action').length, button ? 1 : 0, state);
    assert.equal(pane.querySelector('.tr-trash-segment-action'), null, state);
    assert.ok(!pane.innerHTML.includes('5.0 MB') && !pane.innerHTML.includes('4.8 MB'), `${state}: no size that covers both files`);
  }
});

test('a finished or lost file beside finished entries adds no card', async () => {
  for (const state of ['analyzed', 'empty', 'failed_final', 'purged']) {
    const env = await createEnvironment();
    click(getZoomPills(env.doc)[0]);
    await env.releasePendingSegmentGets(state, halfHeard(state, { media_removal: { audio: 'removed' } }));
    openTab(env, 'audio');
    const pane = env.doc.querySelector('#tr-tabpanel-audio');
    assert.ok(pane.textContent.includes('words already here'), state);
    assert.equal(pane.querySelector('.surface-state'), null, state);
    assert.equal(pane.querySelector('.tr-trash-segment-action'), null, state);
  }
});

test('a file lost for good beside finished entries is said once, wherever those entries show, and offers nothing', async () => {
  const both = { audio: 'words already here', screen: 'an orchard plan' };
  const shown = pane => [...pane.querySelectorAll('[data-role="lost-part"]')];
  const open = async (data_state, kinds, extra = {}) => {
    const env = await createEnvironment();
    click(getZoomPills(env.doc)[0]);
    await env.releasePendingSegmentGets('lost', halfHeard('', {
      data_state,
      chunks: kinds.map(type => ({ type, time: '11:45:01', timestamp: 1000, markdown: both[type] })),
      ...extra,
    }));
    return env;
  };
  for (const kind of ['audio', 'screen']) {
    const env = await open({ [kind]: 'failed_final' }, [kind]);
    for (const tab of ['transcript', kind]) {
      if (tab !== 'transcript') openTab(env, tab);
      await new Promise(resolve => setTimeout(resolve, 10));
      const pane = env.doc.querySelector(`#tr-tabpanel-${tab}`);
      assert.equal(shown(pane).length, 1, `${kind} on ${tab}`);
      assert.ok(pane.innerHTML.indexOf('lost-part') < pane.innerHTML.indexOf(both[kind]), `${kind} on ${tab}: above the entries`);
      assert.equal(shown(pane)[0].querySelector('a, button'), null, `${kind} on ${tab}`);
      assert.equal(pane.querySelector('.tr-trash-segment-action, .tr-analyze-action'), null, `${kind} on ${tab}`);
      assert.ok(pane.textContent.includes(both[kind]), `${kind} on ${tab}`);
    }
  }
  // Only a lost file, and only beside entries of its own kind.
  for (const state of ['analyzed', 'empty', 'pending', 'analyzing', 'failed', 'purged']) {
    const env = await open({ audio: state }, ['audio']);
    assert.equal(shown(env.doc).length, 0, state);
  }
  const other = await open({ audio: 'failed_final', screen: 'analyzed' }, ['screen']);
  assert.equal(shown(other.doc).length, 0, 'none of the sound was heard');
  const removed = await open({ audio: 'failed_final' }, ['audio'], {
    audio_file: null, media_purged: { audio: true }, media_removal: { audio: 'removed' },
  });
  assert.ok(removed.doc.querySelector('.tr-purge-notice'));
  assert.equal(shown(removed.doc).length, 0, 'the removed notice is the only one');
});

test("a waiting file's own card in the recordings list is the only one", async () => {
  const env = await createEnvironment();
  click(getZoomPills(env.doc)[0]);
  await env.releasePendingSegmentGets('pending', halfHeard('pending', {
    audio_speech: {
      schema_version: 1, primary_source_id: 'mic_audio.wav',
      sources: [samplePendingSource()], retarget_options: sampleRetargetOptions(),
    },
  }));
  openTab(env, 'audio');
  const pane = env.doc.querySelector('#tr-tabpanel-audio');
  assert.equal(pane.querySelectorAll('.tr-speech-wait').length, 1);
  assert.equal(pane.querySelector('.surface-state'), null);
  assert.ok(pane.textContent.includes('words already here'));
});

test('a recording waiting for its language to be offered says so and can still change language', async () => {
  const env = await createEnvironment();
  click(getZoomPills(env.doc)[0]);
  const source = samplePendingSource({
    bound_language: { tag: 'ko', autonym: '한국어', origin: 'journal_follow', correction_revision: 0 },
    wait: { state: 'not_offered_yet', tone: 'calm', lane: 'local', reason_code: null, next_action: 'none' },
  });
  await env.releasePendingSegmentGets('pending', halfHeard('pending', {
    audio_speech: {
      schema_version: 1, primary_source_id: 'mic_audio.wav',
      sources: [source], retarget_options: sampleRetargetOptions(),
    },
  }));
  openTab(env, 'audio');
  const card = env.doc.querySelector('#tr-tabpanel-audio .tr-speech-wait');
  for (const part of ['heading', 'body']) {
    const words = env.window.JournalI18n.render(
      `journal.window.transcripts.speech.wait.not.offered.yet.${part}`, [['language', '한국어']]);
    assert.ok(card.textContent.includes(words), part);
  }
  assert.ok(card.querySelector('[data-action="open-retarget"]'), 'the language can still be changed');
});

test('a day written up without some of its recordings says so, and no other day does', async () => {
  const lines = [];
  for (const waiting_speech of [{ entries: 3, language: '한국어', tag: 'ko' }, undefined]) {
    const env = await createEnvironment(undefined, 'analyzed', false, null, {
      dayAnswer: (_url, payload) => Promise.resolve({
        ok: true, status: 200, json: async () => ({ ...payload, waiting_speech }),
      }),
    });
    lines.push(env.doc.getElementById('trDayWaitingSpeech'));
  }
  assert.equal(lines[0].hidden, false);
  assert.ok(lines[0].textContent.includes('3') && lines[0].textContent.includes('한국어'));
  assert.equal(lines[0].querySelector('span').getAttribute('lang'), 'ko');
  assert.equal(lines[1].hidden, true);
});

test('a recording waiting for its language offers no button to transcribe it now', async () => {
  const env = await createEnvironment();
  click(getZoomPills(env.doc)[0]);
  await env.releasePendingSegmentGets('waiting_for_language', {
    data_state: { audio: 'waiting_for_language' }, chunks: [],
  });
  const card = env.doc.querySelector('.surface-state');
  const words = env.window.JournalI18n.render('journal.window.transcripts.analysis.state.waiting.language');
  assert.ok(card.textContent.includes(words));
  assert.equal(card.querySelector('button'), null);
});

test('trying the rest keeps the words, and sound that was playing goes on when they arrive', async () => {
  const env = await createEnvironment();
  click(getZoomPills(env.doc)[0]);
  await env.releasePendingSegmentGets('analyzing', halfHeard('analyzing'));
  openTab(env, 'audio');
  const pane = () => env.doc.querySelector('#tr-tabpanel-audio');
  const before = pane().querySelector('audio');
  before.paused = false;
  before.currentTime = 42;
  before.playbackRate = 1.5;
  assert.equal(env.intervals.size, 1);

  let poll = [...env.intervals.values()][0]();
  env.segmentGetRequests.at(-1).resolve('analyzing', halfHeard('analyzing'));
  await poll;
  assert.equal(pane().querySelector('audio'), before, 'nothing is redrawn while it works');
  assert.ok(pane().textContent.includes('words already here'));

  // The one player belongs to the last file to finish, not the one playing.
  const heard = halfHeard('analyzed').audio_file;
  const done = halfHeard('analyzed', { audio_file: heard.replace('mic_audio', 'sys_audio') });
  done.chunks.push({ type: 'audio', time: '11:45:09', timestamp: 9000, markdown: 'the rest of them' });
  poll = [...env.intervals.values()][0]();
  env.segmentGetRequests.at(-1).resolve('analyzed', done);
  await poll;
  assert.equal(getActiveTab(env.doc), 'audio');
  assert.ok(pane().textContent.includes('words already here'));
  assert.ok(pane().textContent.includes('the rest of them'));
  assert.equal(pane().querySelector('.surface-state'), null);
  const after = pane().querySelector('audio');
  assert.notEqual(after, before);
  assert.equal(after._playing, true);
  assert.equal(after.src, heard);
  assert.equal(after.dataset.audioUrl, heard);
  assert.equal(after.currentTime, 42);
  assert.equal(after.playbackRate, 1.5);
  // A file whose length isn't known yet goes on from there too.
  after.dispatchEvent({ type: 'loadedmetadata' });
  after.duration = 300;
  after.dispatchEvent({ type: 'durationchange' });
  assert.equal(after.currentTime, 42);
});

test('the reader stays where they were when a recording is redrawn', async () => {
  const frames = (screen) => ({
    data_state: { audio: 'analyzed', screen },
    chunks: [{ type: 'screen', time: '11:45:01', timestamp: 1000, markdown: 'a frame already read' }],
  });
  for (const [tab, before, after] of [
    ['audio', ['analyzing', halfHeard('analyzing')], ['analyzed', halfHeard('analyzed')]],
    ['screen', ['analyzed', frames('analyzing')], ['analyzed', frames('analyzed')]],
  ]) {
    const env = await createEnvironment('https://journal.example/app/memories/20200115?view=list&from=660');
    env.doc.querySelector('.tr-b-row').dispatchEvent({ type: 'click' });
    await env.flushHashchanges();
    const polls = new Set(env.intervals.keys());
    await env.releasePendingSegmentGets(...before);
    openTab(env, tab);
    await settle();
    const words = () => env.doc.querySelector(`#tr-tabpanel-${tab}`)?.textContent.includes('already');
    let at = 77;
    let there = null;
    // A browser can't scroll to entries that aren't there yet.
    Object.defineProperty(env.doc.getElementById('trContent'), 'scrollTop', {
      get: () => at,
      set(value) { at = value; there = words(); },
    });
    const [poll] = [...env.intervals].filter(([id]) => !polls.has(id)).map(([, run]) => run);
    const reading = poll();
    env.segmentGetRequests.at(-1).resolve(...after);
    await reading;
    await settle();
    assert.equal(at, 77, tab);
    assert.ok(there, tab);
  }
});

test('a run that ends with more still owed offers it again', async () => {
  const env = await createEnvironment();
  click(getZoomPills(env.doc)[0]);
  await env.releasePendingSegmentGets('analyzing', halfHeard('analyzing'));
  openTab(env, 'audio');
  const pane = () => env.doc.querySelector('#tr-tabpanel-audio');
  assert.equal(pane().querySelectorAll('.tr-analyze-action').length, 0);
  const poll = [...env.intervals.values()][0]();
  env.segmentGetRequests.at(-1).resolve('pending', halfHeard('pending'));
  await poll;
  assert.equal(pane().querySelectorAll('.tr-analyze-action').length, 1);
  assert.equal(env.intervals.size, 0);
  assert.ok(pane().textContent.includes('words already here'));
});

test('a finished screen is redrawn even where the recordings list shows', async () => {
  const half = (screen) => ({
    data_state: { audio: 'analyzed', screen },
    chunks: [{ type: 'screen', time: '11:45:01', timestamp: 1000, markdown: 'a frame already read' }],
    audio_speech: {
      schema_version: 1, primary_source_id: 'mic_audio.wav',
      sources: [samplePendingSource({ state: 'analyzed', wait: null })], retarget_options: [],
    },
  });
  const env = await createEnvironment();
  click(getZoomPills(env.doc)[0]);
  await env.releasePendingSegmentGets('analyzed', half('analyzing'));
  openTab(env, 'screen');
  await settle();
  const pane = () => env.doc.querySelector('#tr-tabpanel-screen');
  assert.ok(pane().innerHTML.includes('tr-analyzing-state'));
  assert.ok(pane().textContent.includes('a frame already read'));
  const poll = [...env.intervals.values()][0]();
  env.segmentGetRequests.at(-1).resolve('analyzed', half('analyzed'));
  await poll;
  await settle();
  assert.ok(!pane().innerHTML.includes('tr-analyzing-state'));
  assert.ok(pane().textContent.includes('a frame already read'));
});

test('a late same-key response from another stream cannot replace the current segment', async () => {
  const env = await createEnvironment(undefined, 'analyzed', true);
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  const oldRequest = env.segmentGetRequests.at(-1);
  getZoomPills(env.doc)[2].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve();
  await new Promise(resolve => setTimeout(resolve, 10));
  oldRequest.resolve('analyzing');
  await new Promise(resolve => setTimeout(resolve, 10));
  assert.ok(env.window.location.search.includes('stream=desk'));
  assert.strictEqual(env.intervals.size, 0);
  assert.ok(!env.doc.querySelector('#tr-tabpanel-transcript').innerHTML.includes('tr-analyzing-state'));
});

test('source link corpus named segment redirect boots and selects segment', async () => {
  const corpusPath = path.join(__dirname, '../../solstone-core-convey-shell/tests/source_link_corpus.json');
  const corpus = JSON.parse(fs.readFileSync(corpusPath, 'utf8'));
  const namedCase = corpus.segment_cases.find((c) => c.id === 'segment-named-valid');
  assert.ok(namedCase, 'namedCase found in corpus');

  const fullUrl = `https://journal.example${namedCase.location}`;
  const expectedStream = new URL(fullUrl).searchParams.get('stream');
  const env = await createEnvironment(fullUrl);
  await env.releasePendingSegmentGets('analyzed', {
    speaker_labels: { present: true, loaded: true },
    chunks: [
      {
        type: 'audio',
        has_embedding: true,
        speaker_actionable: true,
        markdown: 'hi',
        time: '11:45',
        timestamp: 0,
      },
    ],
  });
  assert.strictEqual(isDeleteBtnVisible(env.doc), true);
  assert.strictEqual(env.doc.querySelector('[data-stream]')?.getAttribute('data-stream'), expectedStream);
});

test('source link direct segment redirect boots and selects direct segment over named segment', async () => {
  const corpusPath = path.join(__dirname, '../../solstone-core-convey-shell/tests/source_link_corpus.json');
  const corpus = JSON.parse(fs.readFileSync(corpusPath, 'utf8'));
  const directCase = corpus.segment_cases.find((c) => c.id === 'segment-direct-valid');
  assert.ok(directCase, 'directCase found in corpus');

  const customSegments = [
    { key: '114500_300', stream: '_default', start: '11:45', end: '11:50', types: ['audio'], data_state: { audio: 'analyzed' } },
    { key: '114500_300', stream: 'room', start: '11:45', end: '11:50', types: ['audio'], data_state: { audio: 'analyzed' } },
  ];
  const fullUrl = `https://journal.example${directCase.location}`;
  const expectedStream = new URL(fullUrl).searchParams.get('stream');
  const env = await createEnvironment(fullUrl, 'analyzed', false, customSegments);
  await env.releasePendingSegmentGets('analyzed', {
    speaker_labels: { present: true, loaded: true },
    chunks: [
      {
        type: 'audio',
        has_embedding: true,
        speaker_actionable: true,
        markdown: 'hi',
        time: '11:45',
        timestamp: 0,
      },
    ],
  });
  assert.strictEqual(isDeleteBtnVisible(env.doc), true);
  assert.strictEqual(env.doc.querySelector('[data-stream]')?.getAttribute('data-stream'), expectedStream);
});

test('capture evidence renders without audio or transcript and remains text', async () => {
  const h = await createEnvironment();
  getZoomPills(h.doc)[0].dispatchEvent({ type: 'click' });
  await h.releasePendingSegmentGets('absent', {
    warnings: 1,
    warning_details: [{ type: 'audio_capture', file: '<img src=x onerror=alert(1)>',
      message: 'audio may be incomplete for this segment. start: test (9)' }],
  });
  const notice = h.doc.querySelector('#trWarningNotice');
  assert.ok(notice.classList.contains('visible'));
  assert.strictEqual(h.doc.querySelector('#trWarningText').textContent, 'audio may be incomplete for this segment.');
  assert.strictEqual(notice.getAttribute('aria-expanded'), 'false');
  const details = h.doc.querySelector('#trWarningDetails');
  assert.ok(details.hidden);
  assert.ok(details.children[0].textContent.includes('start: test (9)'));
  assert.ok(details.children[0].textContent.includes('<img src=x onerror=alert(1)>'));
  assert.strictEqual(details.children[0].children.length, 0);
});

test('completed audio copy shows history without claiming current loss', async () => {
  const h = await createEnvironment();
  getZoomPills(h.doc)[0].dispatchEvent({ type: 'click' });
  await h.releasePendingSegmentGets('analyzed', {
    warnings: 1,
    warning_details: [{ type: 'audio_capture_history', file: 'mic',
      message: 'an earlier audio copy attempt had a problem. the latest copy completed.' }],
  });
  assert.strictEqual(h.doc.querySelector('#trWarningText').textContent, 'an earlier audio copy attempt had a problem.');
  assert.ok(h.doc.querySelector('#trWarningDetails').children[0].textContent.includes('latest copy completed'));
});

test('location section absent when empty, collapsed by default, expanding shows rows, survives events', async () => {
  const locSegments = [
    { key: '100000_60', stream: 'phone', start: '10:00', location_readings: 2 },
    { key: '101500_60', stream: 'phone', start: '10:15', location_readings: 1 },
    { key: '103000_60', stream: 'phone', start: '10:30' },
  ];
  // 1. Section absent when list empty
  const hEmpty = await createEnvironment('https://journal.example/app/transcripts/20200115?ref=keep');
  assert.strictEqual(hEmpty.doc.querySelector('[data-location-section="true"]'), null);

  // 2. Collapsed by default
  const h = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep',
    'analyzed',
    false,
    null,
    { locationSegments: locSegments }
  );
  const section = h.doc.querySelector('[data-location-section="true"]');
  assert.ok(section, 'location section present');
  const toggle = section.querySelector('.tr-location-toggle');
  assert.ok(toggle);
  assert.strictEqual(toggle.getAttribute('aria-expanded'), 'false');
  assert.strictEqual(section.querySelector('.tr-location-rows'), null);

  // 3. Expanding shows rows
  toggle.dispatchEvent({ type: 'click' });
  const expandedToggle = h.doc.querySelector('.tr-location-toggle');
  assert.strictEqual(expandedToggle.getAttribute('aria-expanded'), 'true');
  const rows = h.doc.querySelectorAll('.tr-location-row');
  assert.strictEqual(rows.length, 3);
  assert.strictEqual(rows[0].getAttribute('data-key'), '100000_60');
  assert.strictEqual(rows[0].getAttribute('data-stream'), 'phone');
  assert.strictEqual(rows[0].getAttribute('data-readings'), '2');
  assert.strictEqual(rows[1].getAttribute('data-key'), '101500_60');
  assert.strictEqual(rows[1].getAttribute('data-stream'), 'phone');
  assert.strictEqual(rows[1].getAttribute('data-readings'), '1');
  assert.strictEqual(rows[2].getAttribute('data-key'), '103000_60');
  assert.strictEqual(rows[2].getAttribute('data-stream'), 'phone');
  assert.strictEqual(rows[2].hasAttribute('data-readings'), false);

  // 4. Expansion survives overview indicator click
  const segIndicator = h.doc.querySelector('.tr-seg');
  assert.ok(segIndicator);
  segIndicator.dispatchEvent({ type: 'click' });
  const toggleAfterInd = h.doc.querySelector('.tr-location-toggle');
  assert.ok(toggleAfterInd);
  assert.strictEqual(toggleAfterInd.getAttribute('aria-expanded'), 'true');

  // 5. Expansion survives back to no selection
  h.window.history.pushState(null, '', 'https://journal.example/app/transcripts/20200115');
  h.window.dispatchEvent({ type: 'popstate' });
  await h.flushHashchanges();
  const toggleAfterReset = h.doc.querySelector('.tr-location-toggle');
  assert.ok(toggleAfterReset);
  assert.strictEqual(toggleAfterReset.getAttribute('aria-expanded'), 'true');
});

test('empty timeline plus rows: section present, nothing-found absent, rows are buttons in time order', async () => {
  const locSegments = [
    { key: '090000_60', stream: 'phone', start: '09:00', location_readings: 5 },
    { key: '100000_60', stream: 'phone', start: '10:00', location_readings: 10 },
  ];
  const h = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep',
    'analyzed',
    false,
    [],
    { locationSegments: locSegments }
  );
  const panel = h.doc.querySelector('#trPanel');
  assert.ok(panel.querySelector('[data-location-section="true"]'));
  assert.strictEqual(panel.querySelector('.surface-state--empty'), null);

  const toggle = panel.querySelector('.tr-location-toggle');
  toggle.dispatchEvent({ type: 'click' });
  const rows = panel.querySelectorAll('.tr-location-row');
  assert.strictEqual(rows.length, 2);
  assert.strictEqual(rows[0].tagName, 'BUTTON');
  assert.strictEqual(rows[0].dataset.key, '090000_60');
  assert.strictEqual(rows[0].dataset.stream, 'phone');
  assert.strictEqual(rows[1].dataset.key, '100000_60');

  rows[0].dispatchEvent({ type: 'click' });
  assert.ok(h.window.location.hash.startsWith('#090000_60'));
  assert.ok(h.window.location.search.includes('stream=phone'));
});

test('while the day is read the panel says loading, then shows the invitation', async () => {
  let release;
  const dayHold = new Promise((resolve) => { release = resolve; });
  const h = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep',
    'analyzed',
    false,
    null,
    { dayHold }
  );
  const panel = h.doc.querySelector('#trPanel');
  assert.ok(panel.querySelector('.surface-state--loading'), 'loading while the day is read');
  assert.strictEqual(panel.querySelector('.surface-state--empty'), null, 'no invitation yet');
  release();
  await new Promise((r) => setTimeout(r, 10));
  assert.strictEqual(panel.querySelector('.surface-state--loading'), null);
  assert.ok(panel.querySelector('.surface-state--empty'), 'the invitation once the day has loaded');
});

test('endpoint failure non-OK: day timeline renders, notice present, section absent', async () => {
  const h = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep',
    'analyzed',
    false,
    null,
    { locationMode: 'non_ok' }
  );
  assert.strictEqual(getZoomPills(h.doc).length, 3);
  assert.ok(h.doc.querySelector('[data-location-notice="true"]'));
  assert.strictEqual(h.doc.querySelector('[data-location-section="true"]'), null);
});

test('last location row deleted on empty timeline: section gone, nothing-found present', async () => {
  const locSegments = [
    { key: '100000_60', stream: 'phone', start: '10:00' },
  ];
  const h = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep',
    'analyzed',
    false,
    [],
    { locationSegments: locSegments }
  );
  const toggle = h.doc.querySelector('.tr-location-toggle');
  toggle.dispatchEvent({ type: 'click' });
  h.doc.querySelector('.tr-location-row').dispatchEvent({ type: 'click' });
  await h.releasePendingSegmentGets('absent', {
    chunks: [],
    holds_location: true,
    location_readings: 1,
  });

  h.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  await h.window.confirmDeleteSegment();

  assert.strictEqual(h.doc.querySelector('[data-location-section="true"]'), null);
  const emptyState = h.doc.querySelector('#trPanel .surface-state--empty');
  assert.ok(emptyState, 'nothing-found present');
});

test('an entry that only holds a place says which, and falls back to its kind', async () => {
  const locSegments = [
    { key: '100000_60', stream: 'phone', start: '10:00', place: 'Cedar <Library>' },
    { key: '110000_60', stream: 'phone', start: '11:00' },
  ];
  const h = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep',
    'analyzed',
    false,
    [],
    { locationSegments: locSegments }
  );
  const toggle = h.doc.querySelector('.tr-location-toggle');
  toggle.dispatchEvent({ type: 'click' });
  h.doc.querySelector('.tr-location-row').dispatchEvent({ type: 'click' });

  const payload = { chunks: [], holds_location: true, location_readings: 4, data_state: {} };
  await h.releasePendingSegmentGets('absent', payload);
  assert.strictEqual(h.doc.querySelectorAll('#trTabs .tr-tab').length, 0);
  assert.strictEqual(h.doc.querySelector('.tr-analyzing-state'), null);
  const heading = () => h.doc.querySelector('[data-location-only="true"] .surface-state-heading').innerHTML;
  assert.strictEqual(heading(), 'Cedar &lt;Library&gt;');
  assert.ok(h.doc.querySelector('[data-location-only="true"] a.tr-location-map-link'));

  h.window.selectLocationSegment(locSegments[1]);
  await h.releasePendingSegmentGets('absent', payload);
  assert.strictEqual(heading(), h.window.JournalI18n.render('journal.window.transcripts.kind.location'));
});

test('map links keep the location hour and recording positions in either read order', async () => {
  for (const early of [true, false]) {
    let release;
    const dayHold = new Promise(resolve => { release = resolve; });
    const locationSegments = [{ key: '230000_60', stream: 'phone', start: '23:00' }];
    // 11:00 to 23:00 before the location extends the day to midnight.
    const audioRanges = [{ start: '11:45', end: '12:00', streams: ['room'], state: 'analyzed' }];
    const h = await createEnvironment(
      'https://journal.example/app/transcripts/20200115?stream=phone#230000_60',
      'analyzed', false, null,
      {
        audioRanges, locationSegments, dayHold: early ? dayHold : null, locationMode: early ? 'ok' : 'deferred',
        bodyWindow: { has_data: true, events: [
          { kind: 'sleep', start: '2020-01-15T22:30:00', end: '2020-01-15T23:30:00' },
        ] },
      }
    );
    if (early) {
      release();
      await h.flushHashchanges();
    } else {
      await h.releasePendingLocationGets(locationSegments);
    }
    const zoom = h.doc.getElementById('trZoom');
    assert.ok(zoom.getAttribute('aria-label').includes('22:30'), zoom.getAttribute('aria-label'));
    const mark = h.doc.querySelector('#trSegments .tr-seg');
    const selection = h.doc.getElementById('trSelWrap');
    const hour = parseFloat(selection.style.height);
    const sleep = h.doc.querySelector('.tr-body-event-sleep');
    assert.ok(Math.abs(parseFloat(sleep.style.height) - hour) < 0.01);
    assert.ok(Math.abs(parseFloat(mark.style.top) - 0.75 * hour) < 0.01);
    assert.ok(Math.abs(parseFloat(selection.style.top) - (16 + 11.5 * hour)) < 0.01);
    assert.deepStrictEqual(h.segmentGetRequests.map(r => r.url), ['/app/transcripts/api/segment/20200115/phone/230000_60']);
    assert.strictEqual(h.history.length, 1);
  }
});

test('a failed location read still lets a missing link show its trash receipt', async () => {
  const h = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?stream=phone#090000_60',
    'analyzed', false, null, { locationMode: 'reject' }
  );
  assert.strictEqual(h.segmentGetRequests.length, 1);
  h.segmentGetRequests[0].resolveStatus(200, { trash: { erase_at: '2020-01-22T09:00:00Z' } });
  await h.flushHashchanges();
  assert.ok(h.doc.querySelector('[data-open-trash]'));
  const picker = h.doc.getElementById('trSegmentPicker');
  picker.value = JSON.stringify(['room', '114500_300']);
  picker.dispatchEvent({ type: 'change' });
  await h.releasePendingSegmentGets();
  const beforeBack = h.segmentGetRequests.length;
  h.history.back();
  await h.flushHashchanges();
  assert.strictEqual(h.segmentGetRequests.length, beforeBack + 1);
});

test('deep link with deferred location list opens row on release, history transitions, no active zoom pill', async () => {
  const locSegments = [
    { key: '090000_60', stream: 'phone', start: '09:00' },
  ];
  const h = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep&stream=phone#090000_60/transcript',
    'analyzed',
    false,
    null,
    { locationMode: 'deferred', locationSegments: locSegments }
  );

  // Nothing selected yet
  assert.strictEqual(isDeleteBtnVisible(h.doc), false);

  // Release location list
  await h.releasePendingLocationGets(locSegments);
  await h.releasePendingSegmentGets('absent', {
    chunks: [],
    holds_location: true,
    location_readings: 1,
    data_state: {},
  });
  assert.strictEqual(isDeleteBtnVisible(h.doc), true);
  assert.strictEqual(h.doc.querySelectorAll('.tr-zoom-pill.tr-active').length, 0);
  assert.ok(h.doc.querySelector('[data-location-only="true"] a[href="/app/map/20200115#stream=phone&amp;segment=090000_60"]'), 'location-only detail links back to map');
  assert.ok(/0?8:30/.test(h.doc.getElementById('trZoom').getAttribute('aria-label')), 'detail zoom recenters around deep-linked location time');

  // Select timeline segment from picker (recenters zoom back to 11:45)
  const picker = h.doc.getElementById('trSegmentPicker');
  picker.value = JSON.stringify(['room', '114500_300']);
  picker.dispatchEvent({ type: 'change' });
  await h.releasePendingSegmentGets();
  assert.strictEqual(h.doc.querySelectorAll('.tr-zoom-pill.tr-active').length, 1);

  // Back to location segment
  const beforeBack = h.segmentGetRequests.length;
  h.history.back();
  await h.flushHashchanges();
  assert.strictEqual(h.segmentGetRequests.length, beforeBack + 1);
  await h.releasePendingSegmentGets('absent', {
    chunks: [],
    holds_location: true,
    location_readings: 1,
    data_state: {},
  });
  assert.strictEqual(h.doc.querySelectorAll('.tr-zoom-pill.tr-active').length, 0);

  // Forward to timeline pill
  h.history.forward();
  await h.flushHashchanges();
  await h.releasePendingSegmentGets();
  assert.strictEqual(h.doc.querySelectorAll('.tr-zoom-pill.tr-active').length, 1);

  // Back again
  h.history.back();
  await h.flushHashchanges();
  await h.releasePendingSegmentGets('absent', {
    chunks: [],
    holds_location: true,
    location_readings: 1,
    data_state: {},
  });
  assert.strictEqual(h.doc.querySelectorAll('.tr-zoom-pill.tr-active').length, 0);
});

test('delete dialog li counts: a segment lists what it holds: audio 3, screen-only 3, holds_location 4, location row 1, survives reject', async () => {
  const locSegments = [
    { key: '090000_60', stream: 'phone', start: '09:00' },
  ];
  const h = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep',
    'analyzed',
    false,
    [
      { key: '114500_300', stream: 'room', start: '11:45', end: '11:50', types: ['audio'], data_state: { audio: 'analyzed' } },
      { key: '120000_300', stream: 'room', start: '12:00', end: '12:05', types: ['screen'], data_state: { screen: 'analyzed' } },
    ],
    { locationSegments: locSegments }
  );

  // 1. Audio timeline row: audio, transcript, analysis
  getZoomPills(h.doc)[0].dispatchEvent({ type: 'click' });
  await h.releasePendingSegmentGets('analyzed', { data_state: { audio: 'analyzed' } });
  h.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  assert.strictEqual(h.doc.querySelectorAll('#trDeleteSegmentModalBody .tr-delete-segment-list li').length, 3);
  h.doc.querySelector('#trDeleteSegmentModalClose').dispatchEvent({ type: 'click' });

  // 2. Screen-only timeline row: screen frames, transcript, analysis
  getZoomPills(h.doc)[1].dispatchEvent({ type: 'click' });
  await h.releasePendingSegmentGets('absent', { data_state: { screen: 'analyzed' } });
  h.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  assert.strictEqual(h.doc.querySelectorAll('#trDeleteSegmentModalBody .tr-delete-segment-list li').length, 3);
  h.doc.querySelector('#trDeleteSegmentModalClose').dispatchEvent({ type: 'click' });

  // 3. Timeline row with holds_location: and location
  getZoomPills(h.doc)[0].dispatchEvent({ type: 'click' });
  await h.releasePendingSegmentGets('analyzed', { holds_location: true, data_state: { audio: 'analyzed' } });
  h.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  assert.strictEqual(h.doc.querySelectorAll('#trDeleteSegmentModalBody .tr-delete-segment-list li').length, 4);
  h.doc.querySelector('#trDeleteSegmentModalClose').dispatchEvent({ type: 'click' });

  // 4. Location row: 1 li before resolve and after reject
  h.window.selectLocationSegment(locSegments[0]);
  // Dialog before segment response resolves:
  h.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  assert.strictEqual(h.doc.querySelectorAll('#trDeleteSegmentModalBody .tr-delete-segment-list li').length, 1);
  h.doc.querySelector('#trDeleteSegmentModalClose').dispatchEvent({ type: 'click' });

  // Reject segment fetch:
  h.segmentGetRequests.at(-1).reject(new Error('Segment failed'));
  await new Promise((r) => setTimeout(r, 10));
  h.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  assert.strictEqual(h.doc.querySelectorAll('#trDeleteSegmentModalBody .tr-delete-segment-list li').length, 1);
  h.doc.querySelector('#trDeleteSegmentModalClose').dispatchEvent({ type: 'click' });
});

test('location row duration clamp: does not change zoom aria-label, seg positions, rangeText/meta omit end', async () => {
  const locSegments = [
    { key: '090000_14400', stream: 'phone', start: '09:00', end: '13:00' },
  ];
  const h = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep',
    'analyzed',
    false,
    null,
    { locationSegments: locSegments }
  );

  const zoomAriaBefore = h.doc.querySelector('#trZoom').getAttribute('aria-label');
  const segTopsBefore = [...h.doc.querySelectorAll('.tr-seg')].map((el) => el.style.top);

  const toggle = h.doc.querySelector('.tr-location-toggle');
  toggle.dispatchEvent({ type: 'click' });
  h.doc.querySelector('.tr-location-row').dispatchEvent({ type: 'click' });

  assert.strictEqual(h.doc.querySelector('#trZoom').getAttribute('aria-label'), zoomAriaBefore);
  const segTopsAfter = [...h.doc.querySelectorAll('.tr-seg')].map((el) => el.style.top);
  assert.deepStrictEqual(segTopsAfter, segTopsBefore);

  assert.strictEqual(h.doc.querySelector('#trRangeText').textContent, '09:00');
  assert.ok(!h.doc.querySelector('#trRangeText').textContent.includes('13:00'));

  h.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  const metaText = h.doc.querySelector('.tr-delete-segment-meta').textContent;
  assert.ok(metaText.includes('09:00'));
  assert.ok(!metaText.includes('13:00'));
  h.doc.querySelector('#trDeleteSegmentModalClose').dispatchEvent({ type: 'click' });
});

test('location row same-key different stream: rebuild zoom leaves active pill count 0, select room makes 1', async () => {
  const locSegments = [
    { key: '114500_300', stream: 'phone', start: '11:45' },
  ];
  const h = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep',
    'analyzed',
    false,
    null,
    { locationSegments: locSegments }
  );

  const toggle = h.doc.querySelector('.tr-location-toggle');
  toggle.dispatchEvent({ type: 'click' });
  h.doc.querySelector('.tr-location-row').dispatchEvent({ type: 'click' });
  await h.releasePendingSegmentGets('absent', { holds_location: true, data_state: {} });

  // Rebuild zoom via observer callback
  assert.ok(h.zoomResizeObserver);
  h.zoomResizeObserver();
  assert.strictEqual(h.doc.querySelectorAll('.tr-zoom-pill.tr-active').length, 0);

  // Select room pill
  const roomPill = [...getZoomPills(h.doc)].find((p) => p.dataset.stream === 'room');
  assert.ok(roomPill);
  roomPill.dispatchEvent({ type: 'click' });
  await h.releasePendingSegmentGets();
  const activePills = h.doc.querySelectorAll('.tr-zoom-pill.tr-active');
  assert.strictEqual(activePills.length, 1);
  assert.strictEqual(activePills[0].dataset.stream, 'room');
});

test('deferred location list arriving after timeline segment selected does not displace selection', async () => {
  const locSegments = [
    { key: '090000_60', stream: 'phone', start: '09:00' },
  ];
  const h = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep',
    'analyzed',
    false,
    null,
    { locationMode: 'deferred', locationSegments: locSegments }
  );

  getZoomPills(h.doc)[0].dispatchEvent({ type: 'click' });
  await h.releasePendingSegmentGets();
  assert.ok(h.window.location.hash.startsWith('#114500_300'));

  await h.releasePendingLocationGets(locSegments);
  assert.ok(h.window.location.hash.startsWith('#114500_300'));
  assert.strictEqual(isDeleteBtnVisible(h.doc), true);
  assert.strictEqual(h.doc.querySelector('[data-location-section="true"]'), null);
});

test('2xx empty object and rejected location fetch show notice on timeline day', async () => {
  const hEmpty = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep',
    'analyzed',
    false,
    null,
    { locationMode: 'empty_object' }
  );
  assert.ok(hEmpty.doc.querySelector('[data-location-notice="true"]'));

  const hRej = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep',
    'analyzed',
    false,
    null,
    { locationMode: 'reject' }
  );
  assert.ok(hRej.doc.querySelector('[data-location-notice="true"]'));
});

test('empty timeline plus failed location fetch: notice present, nothing-found absent', async () => {
  const h = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep',
    'analyzed',
    false,
    [],
    { locationMode: 'reject' }
  );
  assert.ok(h.doc.querySelector('[data-location-notice="true"]'));
  assert.strictEqual(h.doc.querySelector('.surface-state--empty'), null);
});

test('retrying a failed day restores the linked location from the usable list', async () => {
  const locSegments = [
    { key: '090000_60', stream: 'phone', start: '09:00' },
  ];
  const options = { dayReject: true, locationSegments: locSegments };
  const h = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?stream=phone#090000_60',
    'analyzed', false, [], options
  );
  assert.ok(h.doc.querySelector('.surface-state--error'));
  assert.ok(h.doc.querySelector('[data-location-section="true"]'));
  assert.strictEqual(h.segmentGetRequests.length, 0);
  options.dayReject = false;
  h.doc.querySelector('.surface-state-retry').dispatchEvent({ type: 'click' });
  await h.flushHashchanges();
  assert.deepStrictEqual(h.segmentGetRequests.map(r => r.url), ['/app/transcripts/api/segment/20200115/phone/090000_60']);
});

test('delete one location row from 3 rows: recover restores its order, a refusal keeps it, erase leaves it off', async () => {
  const locSegments = [
    { key: '090000_60', stream: 'phone', start: '09:00' },
    { key: '090000_60', stream: 'watch', start: '09:00' },
    { key: '100000_60', stream: 'phone', start: '10:00' },
  ];
  let deleteReply = null;
  const h = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?ref=keep',
    'analyzed',
    false,
    null,
    {
      locationSegments: locSegments,
      deleteResponse: (record) => deleteReply ? deleteReply(record) : { status: 200, body: { success: true, deleted: '090000_60', trash: { id: 't-watch', erase_at: '2020-01-22T09:00:00Z' } } },
      postResponse: (record) => ({ status: 200, body: { done: record.body.ids, failed: [] } }),
    }
  );

  const snapshotZoomPills = () =>
    [...h.doc.querySelectorAll('#trZoomSegments .tr-zoom-pill')].map((p) => ({
      key: p.getAttribute('data-key'),
      stream: p.getAttribute('data-stream'),
    }));
  const initialZoomPills = snapshotZoomPills();

  // Expand and select middle row (watch)
  const toggle = h.doc.querySelector('.tr-location-toggle');
  toggle.dispatchEvent({ type: 'click' });
  const rows = h.doc.querySelectorAll('.tr-location-row');
  assert.strictEqual(rows.length, 3);
  rows[1].dispatchEvent({ type: 'click' });

  // Move the watch row to the trash: it leaves at once.
  h.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  await h.window.confirmDeleteSegment();
  assert.ok(h.doc.querySelector('[data-location-section="true"]'));
  const toggleAfterDel = h.doc.querySelector('.tr-location-toggle');
  assert.ok(toggleAfterDel);
  assert.strictEqual(toggleAfterDel.getAttribute('aria-expanded'), 'true');
  const remainingRows = h.doc.querySelectorAll('.tr-location-row');
  assert.strictEqual(remainingRows.length, 2);
  assert.ok([...remainingRows].every((r) => r.dataset.stream !== 'watch'));
  assert.deepStrictEqual(snapshotZoomPills(), initialZoomPills);

  // 1. Recover from the receipt puts it back in its place.
  await receiptButton(h.notifications.at(-1), TRASH_COPY.buttons.recover).onClick();
  assert.deepStrictEqual(h.posts.at(-1).body, { ids: ['t-watch'], page: 'transcripts' });
  const restoredRows = h.doc.querySelectorAll('.tr-location-row');
  assert.strictEqual(restoredRows.length, 3);
  assert.strictEqual(restoredRows[0].dataset.stream, 'phone');
  assert.strictEqual(restoredRows[1].dataset.stream, 'watch');
  assert.strictEqual(restoredRows[2].dataset.stream, 'phone');
  assert.deepStrictEqual(snapshotZoomPills(), initialZoomPills);

  // 2. A refused move changes nothing: the row stays selected, still in the journal.
  deleteReply = () => ({ status: 409, body: { success: false, message: 'refused', reason_code: 'segment_delete_held' } });
  restoredRows[1].dispatchEvent({ type: 'click' });
  h.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  await h.window.confirmDeleteSegment();
  assert.strictEqual(isDeleteBtnVisible(h.doc), true);
  assert.strictEqual(h.deletes.length, 2);

  // 3. Erase now leaves it off, with no recover on the receipt.
  deleteReply = () => ({ status: 200, body: { success: true, deleted: '090000_60', erased: true } });
  h.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  h.doc.getElementById('trDeleteSegmentModalErase').dispatchEvent({ type: 'click' });
  await settle();
  h.doc.getElementById('trDeleteSegmentModalEraseConfirm').dispatchEvent({ type: 'click' });
  await new Promise((r) => setTimeout(r, 10));
  assert.deepStrictEqual(h.deletes.at(-1).body, { erase: true, backups: false });
  const rowsAfterErase = h.doc.querySelectorAll('.tr-location-row');
  assert.strictEqual(rowsAfterErase.length, 2);
  assert.ok([...rowsAfterErase].every((r) => r.dataset.stream !== 'watch'));
  assert.strictEqual(h.notifications.at(-1).buttons.length, 0);
  assert.deepStrictEqual(snapshotZoomPills(), initialZoomPills);
});

test('protected_video markdown chunk rendered in transcript panel and replaced on update', async () => {
  const env = await createEnvironment();
  const pills = getZoomPills(env.doc);
  assert.ok(pills.length > 0, 'zoom pills should be present');

  pills[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    chunks: [
      {
        type: 'markdown',
        markdown: 'PROTECTED_VIDEO_SENTINEL_9f3c',
        time: '09:00:00',
        timestamp: 1,
      },
    ],
  });

  assert.strictEqual(getActiveTab(env.doc), 'transcript');
  const panel = env.doc.querySelector('#tr-tabpanel-transcript');
  assert.ok(panel, 'transcript panel should exist');
  const sentinelEntries = [...panel.querySelectorAll('.tr-entry')].filter((el) =>
    (el.textContent || '').includes('PROTECTED_VIDEO_SENTINEL_9f3c')
  );
  assert.strictEqual(sentinelEntries.length, 1);

  pills[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    chunks: [],
  });

  const remainingEntries = [...env.doc.querySelectorAll('.tr-entry')].filter((el) =>
    (el.textContent || '').includes('PROTECTED_VIDEO_SENTINEL_9f3c')
  );
  assert.strictEqual(remainingEntries.length, 0);
});

test('audio archive placement parts switch audio source and seek relative to part origin', async () => {
  const env = await createEnvironment();
  const pills = getZoomPills(env.doc);
  pills[0].dispatchEvent({ type: 'click' });

  const raw1 = '/app/transcripts/api/serve_file/20200115/room/114500_300/p0000_0123456789abcdef.opus';
  const raw2 = '/app/transcripts/api/serve_file/20200115/room/114500_300/p0001_fedcba9876543210.opus';

  const chunks = [
    {
      type: 'audio',
      time: '11:45:10',
      timestamp: 10000,
      audio_url: raw1,
      audio_origin: 0,
      markdown: 'part 1 line 1',
    },
    {
      type: 'audio',
      time: '11:47:30',
      timestamp: 150000,
      audio_url: raw2,
      audio_origin: 100000,
      markdown: 'part 2 line 1 after gap',
    },
  ];

  await env.releasePendingSegmentGets('analyzed', {
    audio_file: raw1,
    chunks,
  });

  const audioElement = env.doc.querySelector('audio[data-role="segment-audio"]');
  assert.ok(audioElement, 'audio element exists');

  const entries = env.doc.querySelectorAll('.tr-entry-audio');
  assert.strictEqual(entries.length, 2);

  // Click first entry
  entries[0].dispatchEvent({ type: 'click' });
  assert.strictEqual(audioElement.src, raw1);
  assert.strictEqual(audioElement.currentTime, 10);

  // Click second entry (later entry after gap)
  entries[1].dispatchEvent({ type: 'click' });
  assert.strictEqual(audioElement.src, raw2);
  assert.strictEqual(audioElement.currentTime, 50);

  // No placement fixture keeps the old chunks[0] seek
  pills[1].dispatchEvent({ type: 'click' });
  const legacyChunks = [
    {
      type: 'audio',
      time: '11:55:10',
      timestamp: 20000,
      markdown: 'legacy line 1',
    },
    {
      type: 'audio',
      time: '11:55:40',
      timestamp: 50000,
      markdown: 'legacy line 2',
    },
  ];

  const legacyRaw = '/app/transcripts/api/serve_file/20200115/room/115500_300/audio.opus';
  await env.releasePendingSegmentGets('analyzed', {
    audio_file: legacyRaw,
    chunks: legacyChunks,
  });

  const legacyEntries = env.doc.querySelectorAll('.tr-entry-audio');
  assert.strictEqual(legacyEntries.length, 2);

  const legacyAudioElement = env.doc.querySelector('audio[data-role="segment-audio"]');
  legacyEntries[1].dispatchEvent({ type: 'click' });
  assert.strictEqual(legacyAudioElement.currentTime, 30);
});

test('imported turns use the transcript row with literal text and optional times', async () => {
  const env = await createEnvironment(
    'https://journal.example/app/transcripts/20200115?stream=room#114500_300/transcript'
  );
  await env.releasePendingSegmentGets('analyzed', {
    data_state: {},
    chunks: [
      { type: 'transcript', time: '11:45:02', speaker: 'Lena <Guest>', text: 'a < b\nsecond line' },
      { type: 'transcript', time: null, text: 'No time for this turn' },
    ],
  });
  const pane = env.doc.querySelector('#tr-tabpanel-transcript');
  const rows = pane.querySelectorAll('.tr-entry-transcript');
  assert.equal(rows.length, 2);
  assert.match(pane.innerHTML, /11:45:02/);
  assert.match(pane.innerHTML, /<strong>Lena &lt;Guest&gt;:<\/strong> a &lt; b<br>second line/);
  assert.match(pane.innerHTML, /class="tr-entry-time"[^>]*><\/div>/);
  assert.match(pane.innerHTML, /No time for this turn/);
  assert.doesNotMatch(pane.innerHTML, /tr-entry-audio|data-speaker-slot|<audio\b/);
});

const MOMENT_CHUNKS = [
  { type: 'audio', time: '11:45:10', timestamp: 10000, markdown: 'first line' },
  { type: 'audio', time: '11:47:30', timestamp: 150000, markdown: 'second line' },
  { type: 'audio', time: '11:48:00', timestamp: 180000, markdown: 'third line' },
];
const MOMENT_AUDIO = '/app/transcripts/api/serve_file/20200115/room/114500_300/audio.opus';

async function openAtMoment(moment) {
  // Scrolling a line into view does nothing while its pane is hidden, so
  // record whether the pane was showing when each line was scrolled to.
  const scrolled = [];
  const mockScroll = Element.prototype.scrollIntoView;
  Element.prototype.scrollIntoView = function scrollIntoView() {
    let pane = this;
    while (pane && !pane.classList.contains('tr-tab-pane')) pane = pane.parentElement;
    scrolled.push({ clock: MOMENT_CHUNKS[this.dataset.idx]?.time, shown: !!pane && pane.classList.contains('active') });
  };
  try {
    return { ...(await loadAtMoment(moment)), scrolled };
  } finally {
    Element.prototype.scrollIntoView = mockScroll;
  }
}

async function loadAtMoment(moment) {
  const env = await createEnvironment(
    `https://journal.example/app/transcripts/20200115?stream=room#114500_300/transcript${moment}`
  );
  await env.releasePendingSegmentGets('analyzed', { audio_file: MOMENT_AUDIO, chunks: MOMENT_CHUNKS });
  const audio = env.doc.querySelector('audio[data-role="segment-audio"]');
  const entries = env.doc.querySelectorAll('.tr-entry-audio');
  const cued = entries.map((entry) => entry.classList.contains('tr-entry-active'));
  return { env, audio, entries, cued };
}

test('a linked moment cues its line without playing and stays in the address', async () => {
  // The second a line starts on.
  let page = await openAtMoment('/114730');
  assert.deepStrictEqual(page.cued, [false, true, false]);
  assert.strictEqual(page.audio.currentTime, 140);
  assert.ok(!page.audio._playing, 'a link never starts playback');
  assert.deepStrictEqual(page.scrolled, [{ clock: '11:47:30', shown: true }]);
  // Showing the tab rewrites the address, and the moment is still in it.
  assert.strictEqual(page.env.window.location.hash, '#114500_300/transcript/114730');
  assert.strictEqual(page.env.history.length, 1);

  // A second inside a line cues the line being said then.
  page = await openAtMoment('/114759');
  assert.deepStrictEqual(page.cued, [false, true, false]);
  assert.strictEqual(page.audio.currentTime, 140);

  // Before the first line, or not a moment: the recording opens as it always did.
  for (const moment of ['/114500', '/1147', '/11473x', '']) {
    page = await openAtMoment(moment);
    assert.deepStrictEqual(page.cued, [false, false, false], moment);
    assert.strictEqual(page.audio.currentTime, 0, moment);
    assert.ok(!page.audio._playing, moment);
  }

  // Playing from a line still plays.
  page = await openAtMoment('/114730');
  page.entries[2].dispatchEvent({ type: 'click' });
  assert.strictEqual(page.audio.currentTime, 170);
  assert.ok(page.audio._playing);
});

test('coming back to a recording opens what was open in it, its player set where it was and silent', async () => {
  const chunks = Array.from({ length: 12 }, (_, i) => ({ type: 'audio', time: `11:45:${10 + i}`, timestamp: 10000 + i * 1000, markdown: `line ${i}` }));
  const open = async (place) => {
    const env = await createEnvironment('https://journal.example/app/transcripts/20200115?stream=room#114500_300/transcript', 'analyzed', false, null, { place });
    const waiting = env.left();
    await env.releasePendingSegmentGets('analyzed', { audio_file: MOMENT_AUDIO, chunks });
    return { env, waiting, audio: env.doc.querySelector('audio[data-role="segment-audio"]'), more: env.doc.querySelector('.tr-entry-more') };
  };
  const before = await open();
  assert.strictEqual(before.more.getAttribute('aria-expanded'), 'false');
  before.more.dispatchEvent({ type: 'click' });
  before.audio.currentTime = 7.5;
  const { state } = before.env.left();

  const after = await open(state);
  assert.deepStrictEqual(after.waiting.state.entry, state.entry, 'left again before it was drawn, it is still known');
  assert.strictEqual(after.more.getAttribute('aria-expanded'), 'true');
  assert.strictEqual(after.audio.currentTime, 7.5);
  assert.ok(!after.audio._playing);
  const names = after.env.doc.querySelectorAll('.tr-entry-audio').map((entry) => entry.dataset.place);
  assert.strictEqual(new Set(names).size, 12, 'each line is found again by a name of its own');

  // Set back, it doesn't bring its line into view. Moved by the owner, it does.
  const mockScroll = Element.prototype.scrollIntoView;
  let scrolled = 0;
  Element.prototype.scrollIntoView = () => { scrolled += 1; };
  try {
    after.audio.paused = true;
    after.audio.dispatchEvent({ type: 'timeupdate' });
    assert.strictEqual(scrolled, 0);
    after.audio.currentTime = 9.5;
    after.audio.dispatchEvent({ type: 'timeupdate' });
    assert.strictEqual(scrolled, 1);
  } finally {
    Element.prototype.scrollIntoView = mockScroll;
  }

  // A tab the owner chooses is what they are on now.
  const chosen = await open({ ...state, entry: { ...state.entry, tab: 'screen' } });
  assert.notStrictEqual(chosen.env.left().state.entry.tab, 'screen');

  // Another recording opened first ends it.
  state.entry.key = '101500_300';
  const other = await open(state);
  assert.strictEqual(other.audio.currentTime, 0);
});

test('a linked moment survives the duration fix-up, and another moment cues again', async () => {
  const page = await openAtMoment('/114730');
  // A file whose length isn't known yet: the page seeks to its end to learn
  // it, then returns to the cue and not to the start.
  page.audio.dispatchEvent({ type: 'loadedmetadata' });
  assert.strictEqual(page.audio.currentTime, 1e7);
  page.audio.duration = 300;
  page.audio.dispatchEvent({ type: 'durationchange' });
  assert.strictEqual(page.audio.currentTime, 140);

  // Another second of the recording already open.
  page.env.window.location.hash = '#114500_300/transcript/114800';
  setTimeout(() => page.env.window.dispatchEvent({ type: 'hashchange' }), 0);
  await page.env.flushHashchanges();
  await page.env.releasePendingSegmentGets('analyzed', { audio_file: MOMENT_AUDIO, chunks: MOMENT_CHUNKS });
  const entries = page.env.doc.querySelectorAll('.tr-entry-audio');
  assert.deepStrictEqual(
    entries.map((entry) => entry.classList.contains('tr-entry-active')),
    [false, false, true]
  );
  const audio = page.env.doc.querySelector('audio[data-role="segment-audio"]');
  assert.strictEqual(audio.currentTime, 170);
  assert.ok(!audio._playing);
  assert.strictEqual(page.env.window.location.hash, '#114500_300/transcript/114800');
});

test('choosing another recording leaves the linked moment behind, and going back cues it again', async () => {
  const page = await openAtMoment('/114730');
  const { env } = page;
  // The owner picks another recording, then this one again: a plain address.
  const pills = getZoomPills(env.doc);
  pills[1].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { audio_file: MOMENT_AUDIO, chunks: MOMENT_CHUNKS });
  assert.strictEqual(env.window.location.hash, '#115500_300/transcript');
  pills[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { audio_file: MOMENT_AUDIO, chunks: MOMENT_CHUNKS });
  assert.strictEqual(env.window.location.hash, '#114500_300/transcript');
  assert.deepStrictEqual(
    env.doc.querySelectorAll('.tr-entry-audio').map((entry) => entry.classList.contains('tr-entry-active')),
    [false, false, false]
  );

  // Back to the linked address from the other recording: its line is cued again.
  pills[1].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { audio_file: MOMENT_AUDIO, chunks: MOMENT_CHUNKS });
  env.window.location.hash = '#114500_300/transcript/114730';
  setTimeout(() => env.window.dispatchEvent({ type: 'hashchange' }), 0);
  await env.flushHashchanges();
  await env.releasePendingSegmentGets('analyzed', { audio_file: MOMENT_AUDIO, chunks: MOMENT_CHUNKS });
  assert.deepStrictEqual(
    env.doc.querySelectorAll('.tr-entry-audio').map((entry) => entry.classList.contains('tr-entry-active')),
    [false, true, false]
  );
  assert.strictEqual(env.window.location.hash, '#114500_300/transcript/114730');
});

test('back and forward between recordings cue a linked moment each time it is reached', async () => {
  const { env } = await openAtMoment('/114730');
  const go = async (hash) => {
    env.window.location.hash = hash;
    setTimeout(() => env.window.dispatchEvent({ type: 'hashchange' }), 0);
    await env.flushHashchanges();
    await env.releasePendingSegmentGets('analyzed', { audio_file: MOMENT_AUDIO, chunks: MOMENT_CHUNKS });
    return env.doc.querySelectorAll('.tr-entry-audio').map((entry) => entry.classList.contains('tr-entry-active'));
  };
  assert.deepStrictEqual(await go('#115500_300/transcript'), [false, false, false]);
  assert.deepStrictEqual(await go('#114500_300/transcript/114730'), [false, true, false]);
});

test('provenance labels reach every transcripts site and the stream name stays one hover away', async () => {
  const format = seededJournalFormat(
    { room: 'LABEL-A · audio', desk: 'LABEL-B', phone: 'LABEL-C', watch: 'LABEL-D' },
    { room: { what: 'audio', imported: false }, desk: { what: null, imported: false } },
  );
  const copied = [];
  const env = await createEnvironment(undefined, 'analyzed', false, null, {
    journalFormat: format,
    navigator: { clipboard: { writeText: async (text) => { copied.push(text); } } },
    locationSegments: [
      { key: '100000_60', stream: 'phone', start: '10:00' },
      { key: '101500_60', stream: 'watch', start: '10:15' },
    ],
  });

  // Zoom pills: the friendly title keeps time and label and ends with the
  // stream name; the accessible name never carries it. A label that says the
  // type drops it; one that does not keeps it.
  const pills = getZoomPills(env.doc);
  const room = pills.find((pill) => pill.dataset.stream === 'room');
  const desk = pills.find((pill) => pill.dataset.stream === 'desk');
  assert.ok(room.title.includes('LABEL-A · audio') && room.title.endsWith('(room)'), room.title);
  assert.ok(!room.title.includes('min · audio ·'), room.title);
  assert.ok(desk.title.includes('min · audio ·') && desk.title.endsWith('(desk)'), desk.title);
  for (const pill of pills) {
    const aria = pill.getAttribute('aria-label');
    assert.ok(!aria.includes(pill.dataset.stream), aria);
  }
  assert.ok(!room.getAttribute('aria-label').includes(', audio,'), room.getAttribute('aria-label'));
  assert.ok(desk.getAttribute('aria-label').includes(', audio,'), desk.getAttribute('aria-label'));

  // Day grid: the composite title appends the stream names.
  const blocks = env.doc.querySelectorAll('.tr-seg');
  assert.ok(blocks.length > 0);
  for (const block of blocks) {
    assert.ok(block.title.endsWith('(desk, room)'), block.title);
    assert.ok(block.title.includes('LABEL-A · audio') && block.title.includes('LABEL-B'), block.title);
    assert.ok(!block.getAttribute('aria-label').includes('room'), block.getAttribute('aria-label'));
  }

  // Picker options read the label and carry the stream name as their title.
  const options = env.doc.getElementById('trSegmentPicker').children.filter((option) => option.value);
  assert.ok(options.length >= 3);
  for (const option of options) {
    const stream = JSON.parse(option.value)[0];
    assert.strictEqual(option.title, stream);
    assert.ok(!option.textContent.includes(stream), option.textContent);
  }

  // Location rows name the device only when the labels differ, with the
  // stream name on the label's span.
  env.doc.querySelector('.tr-location-toggle').dispatchEvent({ type: 'click' });
  const rows = env.doc.querySelectorAll('.tr-location-row');
  assert.strictEqual(rows.length, 2);
  for (const row of rows) {
    const span = row.querySelector('span');
    assert.ok(span, 'device label span');
    assert.strictEqual(span.getAttribute('title'), row.getAttribute('data-stream'));
    assert.ok(span.textContent.startsWith('LABEL-'));
  }

  // Panel title, its copy button, and the delete dialog identity.
  room.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  const title = env.doc.querySelector('.tr-title');
  assert.strictEqual(title.textContent, 'LABEL-A · audio');
  assert.strictEqual(title.title, 'room');
  env.doc.getElementById('trCopyStreamBtn').dispatchEvent({ type: 'click' });
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepStrictEqual(copied, ['room']);
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  const identity = env.doc.querySelector('.tr-delete-segment-meta strong');
  assert.strictEqual(identity.textContent, 'LABEL-A · audio');
  assert.strictEqual(identity.getAttribute('title'), 'room');
  env.doc.querySelector('#trDeleteSegmentModalClose').dispatchEvent({ type: 'click' });
});

test('location rows from streams with one label name no device', async () => {
  const format = seededJournalFormat({ room: 'LABEL-A', desk: 'LABEL-B', phone: 'LABEL-C', tablet: 'LABEL-C' });
  const env = await createEnvironment(undefined, 'analyzed', false, null, {
    journalFormat: format,
    locationSegments: [
      { key: '100000_60', stream: 'phone', start: '10:00' },
      { key: '101500_60', stream: 'tablet', start: '10:15' },
    ],
  });
  env.doc.querySelector('.tr-location-toggle').dispatchEvent({ type: 'click' });
  for (const row of env.doc.querySelectorAll('.tr-location-row')) {
    assert.strictEqual(row.querySelector('span'), null);
  }
});

test('a copy that fails says so and copies nothing', async () => {
  const format = seededJournalFormat({ room: 'LABEL-A', desk: 'LABEL-B' });
  const env = await createEnvironment(undefined, 'analyzed', false, null, {
    journalFormat: format,
    navigator: { clipboard: { writeText: async () => { throw new Error('denied'); } } },
  });
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  const toast = env.doc.getElementById('trToast');
  const before = toast.textContent;
  env.doc.getElementById('trCopyStreamBtn').dispatchEvent({ type: 'click' });
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.ok(toast.textContent && toast.textContent !== before);
  assert.strictEqual(toast.hidden, false);
});

test('a label that says half of a segment type keeps the type, an import drops it', async () => {
  const format = seededJournalFormat(
    { mac: 'LABEL-M · screen', 'import.oura': 'LABEL-O' },
    { mac: { what: 'screen', imported: false }, 'import.oura': { what: null, imported: true } },
  );
  const env = await createEnvironment(undefined, 'analyzed', false, [
    { key: '114500_300', stream: 'mac', start: '11:45', end: '11:50', types: ['audio', 'screen'], data_state: { audio: 'analyzed' } },
    { key: '115500_300', stream: 'mac', start: '11:55', end: '12:00', types: ['screen'], data_state: { audio: 'analyzed' } },
    { key: '120000_300', stream: 'import.oura', start: '12:00', end: '12:05', types: ['markdown'], data_state: { audio: 'analyzed' } },
  ], { journalFormat: format });
  const pills = getZoomPills(env.doc);
  const both = pills.find((pill) => pill.dataset.key === '114500_300');
  const screenOnly = pills.find((pill) => pill.dataset.key === '115500_300');
  const imported = pills.find((pill) => pill.dataset.key === '120000_300');
  assert.ok(both.title.includes('audio + screen'), both.title);
  assert.ok(both.getAttribute('aria-label').includes('audio and screen'), both.getAttribute('aria-label'));
  assert.ok(!screenOnly.title.includes('min · screen ·'), screenOnly.title);
  assert.ok(!imported.title.includes('min · import ·'), imported.title);
  assert.ok(imported.title.endsWith('(import.oura)'), imported.title);
});

// The delete dialog: one dialog, three buttons, and erase now always gets its own step.
test('delete dialog: a neutral first step with three buttons, and erase now swaps to its own danger step', async () => {
  const env = await createEnvironment();
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { media_sizes: { audio: 2048, screen: 0 } });
  const $ = (id) => env.doc.getElementById(id);
  const text = (selector) => env.doc.querySelector(`#trDeleteSegmentModalBody ${selector}`)?.textContent;
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });

  // First step: the trash, not danger-styled, focus on the reversible act.
  assert.strictEqual($('trDeleteSegmentModal').style.display, 'flex');
  assert.strictEqual($('trDeleteSegmentModalTitle').textContent, TRASH_COPY.move.title);
  assert.strictEqual($('trDeleteSegmentModalHeader').classList.contains('danger'), false);
  assert.ok($('trDeleteSegmentModalBody').classList.contains('trash-dlg-note'));
  assert.strictEqual($('trDeleteSegmentModalMoveFoot').hidden, false);
  assert.strictEqual($('trDeleteSegmentModalEraseFoot').hidden, true);
  assert.strictEqual($('trDeleteSegmentModalErase').textContent, TRASH_COPY.buttons.eraseNow);
  assert.strictEqual($('trDeleteSegmentModalCancel').textContent, TRASH_COPY.buttons.cancel);
  assert.strictEqual($('trDeleteSegmentModalConfirm').textContent, TRASH_COPY.buttons.moveToTrash);
  assert.strictEqual(env.doc.activeElement, $('trDeleteSegmentModalConfirm'));
  assert.strictEqual(text('.tr-delete-reach'), TRASH_COPY.move.reach);
  assert.strictEqual(text('.tr-delete-lead'), TRASH_COPY.move.lead);
  assert.strictEqual(text('.tr-delete-stays'), TRASH_COPY.move.stays);
  assert.ok(text('.tr-delete-segment-size').startsWith(TRASH_COPY.move.size({ size: '' })));
  const dayName = env.doc.querySelectorAll('.tr-delete-segment-meta strong')[1];
  assert.strictEqual(dayName.textContent, 'DAY-20200115'.toLowerCase(), 'the day goes through JournalFormat.day, lowercased');
  assert.ok(!$('trDeleteSegmentModalBody')._innerHTML, 'the dialog body is built from text, never markup');

  // Erase now: the same dialog, its own danger-styled confirm, focus on back.
  $('trDeleteSegmentModalErase').dispatchEvent({ type: 'click' });
  assert.strictEqual($('trDeleteSegmentModalTitle').textContent, TRASH_COPY.erase.title);
  assert.strictEqual($('trDeleteSegmentModalHeader').classList.contains('danger'), true);
  assert.ok($('trDeleteSegmentModalBody').classList.contains('delete-warning'));
  assert.strictEqual($('trDeleteSegmentModalMoveFoot').hidden, true);
  assert.strictEqual($('trDeleteSegmentModalEraseFoot').hidden, false);
  assert.strictEqual($('trDeleteSegmentModalBack').textContent, TRASH_COPY.buttons.back);
  assert.strictEqual($('trDeleteSegmentModalEraseConfirm').textContent, TRASH_COPY.buttons.eraseNow);
  assert.strictEqual(env.doc.activeElement, $('trDeleteSegmentModalBack'));
  assert.strictEqual(text('.tr-delete-reach'), TRASH_COPY.erase.reach);
  assert.strictEqual(text('.tr-delete-lead'), TRASH_COPY.erase.lead);
  assert.strictEqual(text('.tr-delete-stays'), TRASH_COPY.erase.stays);
  assert.strictEqual(env.doc.querySelector('#trDeleteSegmentModalBody .tr-delete-segment-size'), null, 'no size line on the erase step');
  assert.strictEqual(env.doc.querySelectorAll('#trDeleteSegmentModalBody .tr-delete-segment-list li').length, 3, 'an audio segment: audio, transcript, analysis');

  // Back returns to the first step with focus on erase now; nothing was deleted.
  $('trDeleteSegmentModalBack').dispatchEvent({ type: 'click' });
  assert.strictEqual($('trDeleteSegmentModalTitle').textContent, TRASH_COPY.move.title);
  assert.strictEqual(env.doc.activeElement, $('trDeleteSegmentModalErase'));
  assert.strictEqual(env.deletes.length, 0);

  // Escape on the erase step closes the whole dialog.
  $('trDeleteSegmentModalErase').dispatchEvent({ type: 'click' });
  env.doc.dispatchEvent({ type: 'keydown', key: 'Escape', target: env.doc.body, preventDefault() {} });
  assert.strictEqual($('trDeleteSegmentModal').style.display, 'none');

  // So does the close mark, and cancel; neither deletes.
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  $('trDeleteSegmentModalErase').dispatchEvent({ type: 'click' });
  $('trDeleteSegmentModalClose').dispatchEvent({ type: 'click' });
  assert.strictEqual($('trDeleteSegmentModal').style.display, 'none');
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  assert.strictEqual($('trDeleteSegmentModalTitle').textContent, TRASH_COPY.move.title, 'a new delete starts on the first step');
  $('trDeleteSegmentModalCancel').dispatchEvent({ type: 'click' });
  assert.strictEqual($('trDeleteSegmentModal').style.display, 'none');
  assert.strictEqual(env.deletes.length, 0);

  // Move to trash sends no erase; erase now asks for one.
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  $('trDeleteSegmentModalConfirm').dispatchEvent({ type: 'click' });
  await new Promise((r) => setTimeout(r, 10));
  assert.strictEqual(env.deletes.length, 1);
  assert.strictEqual(env.deletes[0].body, null);
  assert.ok(env.deletes[0].url.endsWith('/app/transcripts/api/segment/20200115/room/114500_300'));
});

// The shell's own backups choice, run in the page under test. `state` answers for
// the journal, or throws when it can't be asked.
const BACKUPS = '/app/settings/api/trash/backups';
function withBackups(env, state) {
  const { apiJson } = env.window;
  env.window.apiJson = async (url, ...rest) => (url === BACKUPS ? state() : apiJson(url, ...rest));
  vm.runInContext(shellObject('BackupErase'), env.context);
}
const backupsOn = (setting, paused = false) => () => ({ set_up: true, available: true, paused, setting });

// The delete dialog, opened for one recording, for several and for a stretch of
// time, with what it sent to erase them. `posts` answers any other request.
const DELETE_DIALOGS = {
  one: {
    count: 1,
    async make({ posts, originals, erased = true } = {}) {
      const env = await createEnvironment(undefined, 'analyzed', false, null, {
        ...(posts && { postResponse: posts }),
        originals,
        deleteResponse: () => ({ status: 200, body: { success: true, deleted: '114500_300', erased } }),
      });
      getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
      await env.releasePendingSegmentGets();
      return env;
    },
    async open(env) { click(env.doc.getElementById('trDeleteBtn')); await settle(); },
    sent: (env) => env.deletes,
  },
  several: {
    count: 3,
    async make({ posts, originals } = {}) {
      return createEnvironment(undefined, 'analyzed', false, null, {
        originals,
        postResponse: (record) => (record.url.endsWith('/segments/delete')
          ? { status: 200, body: { done: record.body.segments.map((segment) => ({ segment, trash: { id: segment.key }, erased: true })), failed: [] } }
          : posts ? posts(record) : { status: 200, body: { imports: [] } }),
      });
    },
    async open(env) {
      const $ = (id) => env.doc.getElementById(id);
      if (!$('trContent').classList.contains('tr-picking')) {
        click($('trSelectBtn'));
        $('trPickAll').dispatchEvent({ type: 'change' });
      }
      click($('trPickDelete'));
      await settle();
    },
    sent: (env) => env.posts.filter((post) => post.url.endsWith('/segments/delete')),
  },
  stretch: {
    count: 1,
    async make({ posts, originals } = {}) {
      return memoriesOf({ segments: [recordingAt('091000_300', '09:10', '09:15')] }, '?view=list&from=540', {
        originals,
        postResponse: (record) => {
          if (record.url.endsWith('/stretch/delete')) {
            return { status: 200, body: { success: true, erased: true, stretch: { id: 't0', from: record.body.from, to: record.body.to }, moved: 1, refused: [] } };
          }
          return posts ? posts(record) : { status: 200, body: stretchPlan(record) };
        },
      });
    },
    async open(env) {
      env.press('.tr-b-time');
      click(env.doc.querySelector('.tr-b-dialog .tr-b-stretch'));
      const erase = env.doc.getElementById('trDeleteSegmentModalErase');
      for (let i = 0; i < 100 && erase.disabled; i++) await settle();
    },
    sent: (env) => env.posts.filter((post) => post.url.endsWith('/stretch/delete')),
  },
};
const stretchPlan = (record) => ({ ...record.body, empty: false, kinds: ['audio'], left_out: [], imports: [] });
const dialogOf = (env) => {
  env.doc.dropsFocus = true;
  return {
    body: env.doc.getElementById('trDeleteSegmentModalBody'),
    box: () => env.doc.getElementById('trDeleteSegmentModalBody').querySelector('.backup-erase-choice input'),
    press: async (name) => { click(env.doc.getElementById(`trDeleteSegmentModal${name}`)); await settle(); },
  };
};

test('an erase sends the backups choice the dialog showed, and its receipt says so', async () => {
  for (const [name, dialog] of Object.entries(DELETE_DIALOGS)) {
    for (const [setting, tick, paused] of [[true, true, false], [true, false, false], [false, false, false], [false, true, false], [true, true, true]]) {
      const env = await dialog.make();
      withBackups(env, backupsOn(setting, paused));
      const { box, press } = dialogOf(env);
      await dialog.open(env);
      assert.ok(!box(), `${name}: the first step asks nothing of the backups`);
      await press('Erase');
      assert.strictEqual(box().checked, setting, `${name}: it starts as the setting says`);
      box().checked = tick;
      await press('EraseConfirm');
      const [request, ...more] = dialog.sent(env);
      assert.strictEqual(more.length, 0);
      assert.strictEqual(request.body.erase, true);
      assert.strictEqual(request.body.backups, tick, `${name}: ${setting} then ${tick}`);
      const C = env.window.BackupErase.COPY;
      const many = dialog.count !== 1;
      const clause = !tick ? undefined : paused ? (many ? C.pausedMany : C.pausedOne) : (many ? C.nextMany : C.nextOne);
      assert.strictEqual(env.notifications.at(-1).message || undefined, clause, `${name}: the receipt`);
    }
    // No backup: nothing to choose. Not known: a note, and the next one asks again.
    for (const unread of [false, true]) {
      const env = await dialog.make();
      let known = !unread;
      withBackups(env, () => {
        if (!known) throw new Error('synthetic');
        return unread ? backupsOn(true)() : { set_up: false, available: false };
      });
      const { body, box, press } = dialogOf(env);
      await dialog.open(env);
      await press('Erase');
      assert.ok(!box(), name);
      assert.strictEqual(Boolean(body.querySelector('.backup-erase-unchecked')), unread, name);
      if (unread) {
        await press('Back');
        known = true;
        await press('Erase');
        assert.ok(box().checked && !body.querySelector('.backup-erase-unchecked'), `${name}: read again`);
        known = false;
        env.window.BackupErase.forget();
        await press('Back');
        await press('Erase');
      }
      await press('EraseConfirm');
      assert.strictEqual(dialog.sent(env).at(-1).body.backups, false, name);
    }
  }
});

test('the backups choice is kept while the erase step is drawn again, and forgotten when it is left', async () => {
  for (const [name, dialog] of Object.entries(DELETE_DIALOGS)) {
    const env = await dialog.make();
    withBackups(env, backupsOn(false));
    const { body, box, press } = dialogOf(env);
    for (const leave of ['Back', 'Cancel', 'Close']) {
      await dialog.open(env);
      await press('Erase');
      assert.ok(!box().checked, `${name}: opened again it starts afresh`);
      box().checked = true;
      await press(leave);
      assert.ok(!box(), `${name}: ${leave}`);
      if (leave !== 'Back') continue;
      await press('Erase');
      assert.ok(!box().checked, `${name}: after Back`);
      await press('Cancel');
    }
    // One still being read when the dialog closes is not in the next.
    let answer;
    env.window.BackupErase.forget();
    withBackups(env, () => new Promise((resolve) => { answer = () => resolve(backupsOn(true)()); }));
    await dialog.open(env);
    await press('Erase');
    await press('Cancel');
    answer();
    await settle();
    assert.strictEqual(body.children.length, 0, `${name}: nothing is added to a closed dialog`);
    await dialog.open(env);
    assert.ok(!box(), name);
  }
});

test('words arriving late leave the backups choice, and the focus on it, as they are', async () => {
  for (const name of ['one', 'several']) {
    const dialog = DELETE_DIALOGS[name];
    let answerImports;
    const env = await dialog.make({
      posts: (record) => (record.url === '/app/transcripts/api/segments/imports'
        ? new Promise((resolve) => { answerImports = () => resolve({ status: 200, body: { imports: [] } }); })
        : { status: 200, body: { ok: true } }),
    });
    withBackups(env, backupsOn(false));
    const { box, press } = dialogOf(env);
    await dialog.open(env);
    await press('Erase');
    const shown = box();
    shown.checked = true;
    shown.focus();
    answerImports();
    await settle();
    assert.ok(box() === shown && shown.checked, `${name}: the choice stays`);
    assert.ok(env.doc.activeElement === shown, `${name}: and the focus on it`);
    await press('EraseConfirm');
    assert.strictEqual(dialog.sent(env).at(-1).body.backups, true);
  }
});

// Each dialog with an answer about originals that the test gives: `asked` holds
// every question, in order, and what answers it.
async function heldOriginals(dialog, options = {}) {
  const asked = [];
  const env = await dialog.make({ ...options, originals: (record) => new Promise((resolve) => {
    asked.push({ ...record, answer: async (goes, stays) => { resolve({ status: 200, body: { goes, stays } }); await settle(); },
      fail: async (reply = { status: 500, body: { error: 'synthetic', reason_code: 'originals_unchecked', detail: 'synthetic cause' } }) => { resolve(reply); await settle(); } });
  }) });
  const $ = (name) => env.doc.getElementById(`trDeleteSegmentModal${name}`);
  const says = () => $('Body').querySelector('.erase-originals')?.children.map((line) => line.textContent);
  return { env, asked, $, says, C: env.window.EraseOriginals.COPY, ...dialogOf(env) };
}

test('erase now waits to be told which originals in the trash go and which stay', async () => {
  for (const [name, dialog] of Object.entries(DELETE_DIALOGS)) {
    for (const [goes, stays] of [[false, false], [true, false], [false, true], [true, true]]) {
      const { env, asked, $, says, C, press } = await heldOriginals(dialog);
      await dialog.open(env);
      assert.ok(!$('Confirm').disabled && !$('Erase').disabled, `${name}: the trash can always be chosen`);
      assert.strictEqual(says(), undefined);
      await press('Erase');
      assert.deepStrictEqual(says(), [C.checking], name);
      assert.ok($('EraseConfirm').disabled && !$('Back').disabled && !$('Cancel').disabled, name);
      await env.window.confirmDeleteSegment(true);
      assert.strictEqual(dialog.sent(env).length, 0, `${name}: nothing is erased before the answer`);
      await asked[0].answer(goes, stays);
      assert.deepStrictEqual(says(), [...(goes ? [dialog.count === 1 ? C.goesOne : C.goesMany] : []), ...(stays ? [C.stays] : [])], name);
      assert.ok(!$('EraseConfirm').disabled, name);
      await press('EraseConfirm');
      assert.strictEqual(asked.length, 1, `${name}: asked once`);
      const [request] = dialog.sent(env);
      if (name === 'one') {
        const [{ day, stream, key }] = asked[0].body.segments;
        assert.ok(asked[0].url.endsWith('/segments/originals') && request.url.endsWith(`/${day}/${stream}/${key}`));
      } else if (name === 'several') {
        assert.ok(asked[0].url.endsWith('/segments/originals'));
        assert.deepStrictEqual(asked[0].body.segments, request.body.segments, 'asked of what is sent');
      } else {
        assert.ok(asked[0].url.endsWith('/stretch/originals'));
        assert.deepStrictEqual(asked[0].body, { from: request.body.from, to: request.body.to }, 'asked of what is sent');
      }
    }
  }
});

test('an erase nothing can vouch for stays off, and can be asked again or left', async () => {
  for (const [name, dialog] of Object.entries(DELETE_DIALOGS)) {
    const { env, asked, $, says, C, press } = await heldOriginals(dialog);
    const failed = () => $('Body').querySelector('.erase-originals .surface-state--error');
    await dialog.open(env);
    await press('Erase');
    for (const reply of [undefined, 'unanswered', { status: 200, body: {} }]) {
      await asked.at(-1).fail(reply);
      assert.ok(failed() && $('EraseConfirm').disabled && !$('Back').disabled && !$('Cancel').disabled, `${name}: ${JSON.stringify(reply)}`);
      await env.window.confirmDeleteSegment(true);
      assert.strictEqual(dialog.sent(env).length, 0, name);
      const again = failed().querySelector('.surface-state-retry');
      again.focus();
      const before = asked.length;
      click(again);
      await settle();
      assert.strictEqual(asked.length, before + 1, `${name}: asked again`);
      assert.deepStrictEqual(says(), [C.checking]);
      assert.ok($('Body').contains(env.doc.activeElement), `${name}: focus stays in the dialog`);
    }
    // Coming back to the step asks again; the trash never waits for it.
    await asked.at(-1).fail();
    await press('Back');
    assert.ok(!$('Confirm').disabled, name);
    const before = asked.length;
    await press('Erase');
    assert.strictEqual(asked.length, before + 1, name);
    await asked.at(-1).answer(false, true);
    assert.deepStrictEqual(says(), [C.stays]);
    assert.ok(!$('EraseConfirm').disabled, name);
    await press('EraseConfirm');
    assert.strictEqual(dialog.sent(env).length, 1, name);
  }
});

test('an answer about originals is only for the dialog that asked', async () => {
  for (const [name, dialog] of Object.entries(DELETE_DIALOGS)) {
    const { env, asked, $, says, C, press } = await heldOriginals(dialog);
    for (const leave of ['Cancel', 'Close']) {
      asked.length = 0;
      await dialog.open(env);
      await press('Erase');
      await press(leave);
      await dialog.open(env);
      await press('Erase');
      const [first, second] = asked;
      await first.answer(true, true);
      assert.deepStrictEqual(says(), [C.checking], `${name}: an earlier dialog's answer`);
      assert.ok($('EraseConfirm').disabled, name);
      await second.answer(false, false);
      assert.deepStrictEqual(says(), []);
      assert.ok(!$('EraseConfirm').disabled, name);
      await press('Cancel');
    }
  }
  // New bounds are a new question, whichever answer comes first.
  const { env, asked, $, says, C, press } = await heldOriginals(DELETE_DIALOGS.stretch);
  await DELETE_DIALOGS.stretch.open(env);
  await press('Erase');
  await asked[0].answer(true, false);
  await press('Back');
  const to = env.doc.getElementById('trStretchTo');
  to.value = '2020-01-15T09:45';
  to.dispatchEvent({ type: 'input' });
  for (let i = 0; i < 100 && $('Erase').disabled; i++) await settle();
  await press('Erase');
  assert.deepStrictEqual(says(), [C.checking]);
  assert.strictEqual(asked[1].body.to, '2020-01-15T09:45');
  assert.ok($('EraseConfirm').disabled);
});

test('a question about originals that is dropped, or asked again, gives up the one before', async () => {
  const env = await DELETE_DIALOGS.one.make();
  const out = [];
  const { apiJson } = env.window;
  env.window.apiJson = (url, options) => (String(url).endsWith('/originals')
    ? new Promise((resolve, reject) => { out.push({ resolve, reject, signal: options.signal }); }) : apiJson(url, options));
  let changes = 0;
  const question = env.window.EraseOriginals.ask('/synthetic/originals', {}, 1, () => { changes += 1; });
  question.again();
  assert.deepStrictEqual(out.map(({ signal }) => signal.aborted), [true, false]);
  out[0].resolve({ goes: true, stays: true });
  await settle();
  assert.ok(!question.ready && !question.warns, 'the one before says nothing');
  question.drop();
  assert.ok(out[1].signal.aborted);
  const before = changes;
  out[1].reject(new Error('synthetic'));
  await settle();
  assert.ok(changes === before && !question.failed, 'nor does one that was dropped');
  // Closing the dialog drops its own.
  await DELETE_DIALOGS.one.open(env);
  assert.ok(!out.at(-1).signal.aborted);
  await dialogOf(env).press('Cancel');
  assert.ok(out.at(-1).signal.aborted);
});

test('a ticked backups choice says it covers copies of a damaged original, and is left as it was by the answer', async () => {
  for (const [name, dialog] of Object.entries(DELETE_DIALOGS)) {
    for (const setting of [true, false]) {
      for (const stays of [true, false]) {
        const { env, asked, C, box, press, body } = await heldOriginals(dialog);
        withBackups(env, backupsOn(setting));
        const warning = () => body.querySelector('.backup-erase-choice-warning').textContent;
        const tick = (on) => { box().checked = on; box().dispatchEvent({ type: 'change' }); };
        await dialog.open(env);
        await press('Erase');
        const shown = box();
        tick(!setting);
        shown.focus();
        assert.strictEqual(warning(), '', `${name}: not known yet`);
        let brought = 0;
        body.querySelector('.backup-erase-choice-warning').scrollIntoView = () => { brought += 1; };
        await asked[0].answer(true, stays);
        assert.strictEqual(brought, !setting && stays ? 1 : 0, `${name}: ticked before the answer, it is brought into view with it`);
        assert.ok(box() === shown && shown.checked === !setting && env.doc.activeElement === shown, `${name}: the choice and the focus stay`);
        for (const on of [true, false, true]) {
          tick(on);
          assert.strictEqual(warning(), on && stays ? C.backups : '', `${name}: ticked ${on}, stays ${stays}`);
        }
        assert.strictEqual(brought, stays ? 2 : 0, `${name}: brought into view as it is said`);
        // The answer first, then the choice.
        await press('Back');
        await press('Erase');
        assert.strictEqual(warning(), setting && stays ? C.backups : '', `${name}: drawn again`);
        await press('EraseConfirm');
        assert.strictEqual(dialog.sent(env)[0].body.backups, setting);
      }
    }
  }
});

test('a backups choice ticked by its setting is said with the originals too, until the owner changes it', async () => {
  const brought = [];
  const scrollIntoView = Element.prototype.scrollIntoView;
  Element.prototype.scrollIntoView = function () { brought.push(this.closest('.backup-erase-choice') ? 'the choice' : 'the originals'); };
  try {
    await presetBackupsChoice(brought);
  } finally {
    Element.prototype.scrollIntoView = scrollIntoView;
  }
});

async function presetBackupsChoice(brought) {
  for (const [name, dialog] of Object.entries(DELETE_DIALOGS)) {
    for (const first of ['answer', 'choice']) {
      const { env, asked, $, says, C, box, press, body } = await heldOriginals(dialog);
      let known;
      const waits = new Promise((resolve) => { known = resolve; });
      withBackups(env, async () => { await waits; return backupsOn(true)(); });
      const scroller = body.parentElement;
      const since = () => brought.splice(0);
      await dialog.open(env);
      scroller.scrollTop = 40;
      since();
      await press('Erase');
      assert.strictEqual(scroller.scrollTop, 0, `${name}: the step opens at its top`);
      const steps = { answer: () => asked[0].answer(false, true), choice: async () => { known(); await settle(); } };
      await steps[first]();
      await steps[first === 'answer' ? 'choice' : 'answer']();
      const warning = body.querySelector('.backup-erase-choice-warning');
      assert.deepStrictEqual([...new Set(since())], ['the originals'], `${name}: brought into view where it is read first`);
      assert.deepStrictEqual([says(), warning.textContent], [[C.stays, C.backups], C.backups], `${name}: ${first} first`);
      assert.strictEqual(body.querySelector('.erase-originals').id, 'trDeleteSegmentModalOriginals');
      const tick = (on) => { box().checked = on; box().dispatchEvent({ type: 'change' }); };
      tick(false);
      assert.deepStrictEqual([says(), warning.textContent], [[C.stays], ''], name);
      tick(true);
      assert.deepStrictEqual([says(), warning.textContent, since()], [[C.stays], C.backups, ['the choice']], `${name}: now it is said where they are`);
      await press('Back');
      await press('Erase');
      assert.deepStrictEqual(says(), [C.stays, C.backups], `${name}: a new step starts as the setting says`);
      await press('Back');
      withBackups(env, async () => { throw new Error('unread'); });
      await press('Erase');
      assert.deepStrictEqual([says(), box()], [[C.stays], null], `${name}: without the choice, nothing is said for it`);
      withBackups(env, backupsOn(true));
      await press('Cancel');
      // Nothing to add when nothing stays, or when it can't be told.
      await dialog.open(env);
      await press('Erase');
      await asked.at(-1).answer(true, false);
      assert.deepStrictEqual(says(), [dialog.count === 1 ? C.goesOne : C.goesMany], name);
      await press('Cancel');
      await dialog.open(env);
      await press('Erase');
      await asked.at(-1).fail();
      assert.ok(!$('Body').textContent.includes(C.backups), name);
      assert.ok(!body.querySelector('.erase-originals [role="alert"]'), `${name}: a failure is said once`);
      await press('Cancel');
    }
  }
}

async function deleteFromDialog(options, { erase = false } = {}) {
  const env = await createEnvironment(undefined, 'analyzed', false, null, options);
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  if (erase) {
    env.doc.getElementById('trDeleteSegmentModalErase').dispatchEvent({ type: 'click' });
    await settle();
    env.doc.getElementById('trDeleteSegmentModalEraseConfirm').dispatchEvent({ type: 'click' });
  } else {
    env.doc.getElementById('trDeleteSegmentModalConfirm').dispatchEvent({ type: 'click' });
  }
  await new Promise((r) => setTimeout(r, 10));
  // What the segment's own page says, if the answer left it to be asked.
  await env.releasePendingSegmentGets(undefined, { trash: options.waits });
  return env;
}

function assertReceipt(notice, kind, { settled, buttons = [], date = null }) {
  const copy = TRASH_COPY.receipt[kind];
  const fill = (message) => typeof message === 'function' ? message({ date }) : message;
  assert.ok(notice, `a ${kind} receipt is shown`);
  assert.strictEqual(notice.app, 'memories');
  assert.strictEqual(notice.title, fill(copy.title), kind);
  assert.strictEqual(notice.message, copy.message ? fill(copy.message) : undefined, kind);
  assert.strictEqual(notice.autoDismiss, settled ? 10000 : undefined, `${kind}: only a settled receipt dismisses itself`);
  assert.deepStrictEqual([...notice.buttons].map((button) => button.label), buttons, kind);
}

test('receipt: moved, with recover and open trash, dated on the journal clock', async () => {
  // Noon UTC on the 22nd is already the 23rd on the journal's clock in Auckland.
  const env = await deleteFromDialog({
    journalClock: seededJournalClock('Pacific/Auckland'),
    deleteResponse: () => ({ status: 200, body: { success: true, deleted: '114500_300', trash: { id: 't1', erase_at: '2020-01-22T12:00:00Z' } } }),
  });
  assert.strictEqual(getZoomPills(env.doc).length, 2, 'the row leaves at once');
  const moved = env.notifications.at(-1);
  assertReceipt(moved, 'moved', { settled: true, date: '20200123', buttons: [TRASH_COPY.buttons.recover, TRASH_COPY.buttons.openTrash] });
  receiptButton(moved, TRASH_COPY.buttons.openTrash).onClick();
  assert.strictEqual(env.window.location.pathname + env.window.location.hash, '/app/settings#trash');
});

// The day as the journal lists it, without what `away` names.
const dayWithout = (away) => (url, payload) => otherDayAnswer(url, {
  ...payload, segments: payload.segments.filter((seg) => !away.has(`${seg.stream}/${seg.key}`)),
});
const FIRST = 'room/114500_300';

test('receipt: recover from the receipt, recovered, failed, refused and unanswered', async () => {
  const cases = [
    { reply: (record) => ({ status: 200, body: { done: record.body.ids, failed: [] } }), kind: 'recovered', settled: true },
    { reply: (record) => ({ status: 200, body: { done: [], failed: [{ id: record.body.ids[0], reason: 'synthetic reason' }] } }), kind: 'recoverFailed', buttons: [TRASH_COPY.buttons.openTrash] },
    { reply: () => ({ status: 400, body: { reason_code: 'invalid_config_value' } }), kind: 'recoverFailed', buttons: [TRASH_COPY.buttons.openTrash] },
    // It can answer with an error after it has moved things back.
    { reply: () => ({ status: 500, body: { reason_code: 'trash_act_failed' } }), kind: 'noAnswerRecover' },
    { reply: () => 'unanswered', kind: 'noAnswerRecover' },
    // An earlier press had already brought it back, or this one did.
    { back: true, reply: (record) => ({ status: 200, body: { done: [], failed: [{ id: record.body.ids[0], reason: 'synthetic reason' }] } }), kind: 'recovered', settled: true },
    { back: true, reply: () => ({ status: 500, body: { reason_code: 'trash_act_failed' } }), kind: 'recovered', settled: true },
    { back: true, reply: () => 'unanswered', kind: 'recovered', settled: true },
  ];
  for (const item of cases) {
    const away = new Set();
    const env = await deleteFromDialog({ postResponse: item.reply, dayAnswer: dayWithout(away) });
    if (!item.back) away.add(FIRST);
    await receiptButton(env.notifications.at(-1), TRASH_COPY.buttons.recover).onClick();
    assert.ok(env.posts.at(-1).url.endsWith('/app/settings/api/trash/recover'));
    assert.deepStrictEqual(env.posts.at(-1).body, { ids: ['trash_1'], page: 'transcripts' });
    assertReceipt(env.notifications.at(-1), item.kind, { settled: Boolean(item.settled), buttons: item.buttons || [] });
    assert.strictEqual(getZoomPills(env.doc).length, item.kind === 'recovered' ? 3 : 2, `${item.kind}: the row comes back only when recovered`);
  }
});

test('receipt: every answer to a delete has its own card, and only a change takes the row off', async () => {
  const cases = [
    { erase: true, reply: () => ({ status: 200, body: { success: true, deleted: '114500_300', erased: true } }), kind: 'erased', settled: true, gone: true },
    { erase: true, reply: () => ({ status: 200, body: { success: true, deleted: '114500_300', erased: false, erase_failed: true, trash: { id: 't1', erase_at: '2020-01-22T09:00:00Z' } } }), kind: 'eraseFailed', buttons: [TRASH_COPY.buttons.openTrash], gone: true },
    { erase: false, reply: () => ({ status: 409, body: { success: false, reason_code: 'segment_delete_held' } }), kind: 'moveRefused' },
    { erase: true, reply: () => ({ status: 409, body: { success: false, reason_code: 'segment_delete_held' } }), kind: 'eraseRefused' },
    { erase: false, reply: () => 'unanswered', kind: 'noAnswerMove' },
    { erase: false, reply: () => ({ status: 500, body: { reason_code: 'segment_delete_failed' } }), kind: 'noAnswerMove' },
    { erase: true, reply: () => ({ status: 500, body: { reason_code: 'segment_delete_failed' } }), kind: 'noAnswerErase' },
    // Moved all the same, as the segment's own page then says.
    ...[() => 'unanswered', () => ({ status: 500, body: { reason_code: 'segment_delete_failed' } })].map((reply) => ({
      erase: false, reply, kind: 'moved', settled: true, gone: true, waits: { id: 't1', erase_at: '2020-01-22T09:00:00Z' },
      date: '20200122', buttons: [TRASH_COPY.buttons.recover, TRASH_COPY.buttons.openTrash],
    })),
    { erase: true, reply: () => 'unanswered', kind: 'noAnswerErase' },
    { erase: false, reply: () => ({ status: 200, body: undefined }), kind: 'noAnswerMove' },
  ];
  for (const item of cases) {
    const env = await deleteFromDialog({ deleteResponse: item.reply, waits: item.waits }, { erase: item.erase });
    assert.strictEqual(env.deletes.length, 1);
    assert.deepStrictEqual(env.deletes.at(-1).body, item.erase ? { erase: true, backups: false } : null);
    assertReceipt(env.notifications.at(-1), item.kind, { settled: Boolean(item.settled), date: item.date, buttons: item.buttons || [] });
    assert.strictEqual(getZoomPills(env.doc).length, item.gone ? 2 : 3, `${item.kind}: the row leaves only when the journal changed`);
    if (item.buttons) {
      receiptButton(env.notifications.at(-1), TRASH_COPY.buttons.openTrash).onClick();
      assert.strictEqual(env.window.location.pathname + env.window.location.hash, '/app/settings#trash');
    }
  }
});

// The speaker picker: the owner's answer for who said one line.
const copyContext = journalContext({});
const segmentCopy = Object.fromEntries(
  [...fs.readFileSync(path.join(crateDir, 'src/segment.rs'), 'utf8')
    .matchAll(/\(\s*"(TR_[A-Z_]+)",\s*"((?:[^"\\]|\\.)*)",?\s*\)/g)]
    .map(([, key, id]) => [
      key,
      copyContext.window.JournalI18n.renderEnglish(id.replace(/^!/, ''))
    ]),
);
assert.ok(segmentCopy.TR_SPEAKER_PICKER_GUESS, 'the transcript copy table is read');
const PICKER_PEOPLE = [
  { id: 'romeo', entity_id: 'romeo', name: 'Romeo', type: 'Person', is_principal: false, blocked: false },
  { id: 'juliet', entity_id: 'juliet', name: 'Juliet', type: 'Person', is_principal: true, blocked: false },
  { id: 'tybalt', entity_id: 'tybalt', name: 'Tybalt', type: 'Person', is_principal: false, blocked: true },
  { id: 'verona', entity_id: 'verona', name: 'Verona', type: 'Place', is_principal: false, blocked: false },
];

function pickerLine(sentence, extra = {}) {
  return {
    type: 'audio',
    time: `11:45:0${sentence}`,
    timestamp: Date.UTC(2020, 0, 15, 11, 45, sentence),
    markdown: `line ${sentence}`,
    sentence_id: sentence,
    speaker_source: 'audio',
    has_embedding: true,
    speaker_actionable: true,
    ...extra,
  };
}

const PICKER_SEGMENT = {
  speaker_labels: { present: true, loaded: true, source: 'audio', ambiguous: false, who_spoke_present: true },
  transcripts_copy: segmentCopy,
  chunks: [
    pickerLine(1, { speaker_label: { name: 'Benvolio', entity_id: 'benvolio', confidence_state: 'high', is_owner: false } }),
    pickerLine(2, {
      speaker_actionable: false,
      speaker_label: { name: 'Romeo', entity_id: 'romeo', confidence_state: 'high', is_owner: false },
      owner_line_label: { speaker: 'romeo', set_at: '2020-01-16T10:00:00Z' },
    }),
    pickerLine(5, { speaker_candidate: { name: 'Romeo', entity_id:'romeo', confidence_state:'medium' }, review_revision:'sample-revision' }),
    pickerLine(3, { speaker_voice: { voice_id: 4, entity_id: null, name: null } }),
    pickerLine(4, {
      speaker_actionable: false,
      owner_line_label: { speaker: null, set_at: '2020-01-16T10:00:00Z' },
    }),
  ],
};

async function pickerEnvironment(options = {}) {
  const env = await createEnvironment(undefined, 'analyzed', false, null, {
    journalPeople: PICKER_PEOPLE,
    knownSpeakers: [{ entity_id: 'mercutio', name: 'Mercutio' }],
    ...options,
  });
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', options.segment || PICKER_SEGMENT);
  env.chip = (sentence) => env.doc.querySelector(`[data-action="speaker-picker"][data-sentence-id="${sentence}"]`);
  env.openPicker = async (sentence) => {
    const chip = env.chip(sentence);
    assert.ok(chip, `line ${sentence} offers the picker`);
    chip.dispatchEvent({ type: 'click' });
    await new Promise((r) => setTimeout(r, 10));
    return env.doc.querySelector('.tr-speaker-popover');
  };
  env.options = (popover) => popover.querySelectorAll('.tr-speaker-picker-option').map((o) => o.dataset.speakerOption);
  return env;
}

test('the detached speaker picker leaves with a recording that went to trash', async () => {
  const env = await pickerEnvironment({
    segment: { ...PICKER_SEGMENT, data_state: { audio: 'analyzed', screen: 'analyzing' } },
  });
  assert.ok(await env.openPicker(1));
  const poll = [...env.intervals.values()][0]();
  env.segmentGetRequests.at(-1).resolveStatus(200, { trash: { erase_at: '2020-01-22T09:00:00Z' } });
  await poll;
  assert.ok(!env.doc.querySelector('.tr-speaker-popover'));
  assert.ok(env.doc.querySelector('#trPanel [data-open-trash]'));
});

test('the picker offers me, someone i don\'t know and any person, with no journal guess to go back to', async () => {
  const env = await pickerEnvironment();
  const popover = await env.openPicker(1);
  assert.deepStrictEqual(env.options(popover), ['owner', 'unknown', 'known', 'someone_else']);
  const list = popover.querySelector('.tr-speaker-picker-list');
  assert.strictEqual(list.getAttribute('role'), 'group');
  const handoff = popover.querySelector('[data-speaker-handoff="statement"]');
  assert.strictEqual(handoff.tagName, 'A', 'teaching a voice leaves the page, so it is a link');
  assert.ok(new URL(handoff.getAttribute('href'), 'https://journal.example').pathname === '/app/speakers/');
  const children = list.children;
  assert.strictEqual(children[children.indexOf(handoff) - 1].tagName, 'HR', 'a divider sets it apart');
  assert.strictEqual(popover.querySelector('[data-speaker-option="known"]').dataset.speakerId, 'romeo',
    'every admitted person but the owner, not only voices the journal grouped');
  assert.strictEqual(popover.querySelector('[data-speaker-option="guess"]'), null);
});

test('the picker can be headed by its line\'s time and first words', async () => {
  const env = await pickerEnvironment();
  const popover = await env.openPicker(1);
  const title = popover.querySelector('.tr-speaker-picker-title');
  assert.ok(title.classList.contains('tr-speaker-picker-title--line'));
  assert.ok(title.querySelector('.tr-speaker-picker-title-time').textContent);
  assert.strictEqual(title.querySelector('.tr-speaker-picker-title-words').textContent, 'line 1');
});

test('the picker says the answer fixes this line only and links to the speakers page', async () => {
  const env = await pickerEnvironment();
  const popover = await env.openPicker(1);
  const lineOnly = popover.querySelector('[data-copy-key="TR_SPEAKER_LINE_ONLY"]');
  assert.ok(lineOnly && lineOnly.querySelector('details.drawer'));
  assert.ok(lineOnly.querySelector('[data-copy-key="TR_SPEAKER_LINE_ONLY_BODY"]'));
  const link = lineOnly.querySelector('a[data-copy-key="TR_SPEAKER_LINE_ONLY_LINK"]');
  assert.strictEqual(link.getAttribute('href'), '/app/speakers/');
});

test('a line carrying the owner\'s answer shows it, offers the journal\'s guess back and no voice fix', async () => {
  const env = await pickerEnvironment();
  assert.ok(env.chip(2).querySelector('.tr-speaker-owner-set'), 'the chip marks the owner\'s answer');
  assert.ok(env.chip(4).querySelector('.tr-speaker-owner-set'));
  assert.strictEqual(env.chip(1).querySelector('.tr-speaker-owner-set'), null);
  const popover = await env.openPicker(2);
  assert.deepStrictEqual(env.options(popover), ['owner', 'unknown', 'guess', 'known']);
  assert.strictEqual(popover.querySelector('[data-speaker-handoff]'), null);
  assert.strictEqual(popover.querySelector('.tr-speaker-picker-scope-input'), null);
});

for (const [sentence, option, expected] of [
  [1, 'owner', { kind: 'owner' }],
  [1, 'known', { kind: 'person', id: 'romeo' }],
  [1, 'unknown', { kind: 'unknown' }],
  [2, 'owner', { kind: 'owner' }],
]) {
  test(`choosing ${option} on line ${sentence} posts the answer to the line-label route`, async () => {
    const env = await pickerEnvironment();
    const popover = await env.openPicker(sentence);
    const before = env.segmentGetRequests.length;
    popover.querySelector(`[data-speaker-option="${option}"]`).dispatchEvent({ type: 'click' });
    await new Promise((r) => setTimeout(r, 10));
    assert.strictEqual(env.posts.length, 1);
    assert.strictEqual(env.posts[0].url, '/app/transcripts/api/line-label/20200115/room/114500_300');
    assert.deepStrictEqual(env.posts[0].body, { source: 'audio', sentence_id: sentence, speaker: expected });
    assert.strictEqual(env.segmentGetRequests.length, before + 1, 'the segment is read again to show the answer');
  });
}

test('"back to your journal\'s guess" removes the owner\'s answer through the line-label route', async () => {
  const env = await pickerEnvironment();
  const popover = await env.openPicker(2);
  popover.querySelector('[data-speaker-option="guess"]').dispatchEvent({ type: 'click' });
  await new Promise((r) => setTimeout(r, 10));
  assert.strictEqual(env.posts[0].url, '/app/transcripts/api/line-label/20200115/room/114500_300/remove');
  assert.deepStrictEqual(env.posts[0].body, { source: 'audio', sentence_id: 2 });
});

test('a tentative chip sends the candidate and revision with its line-only answer', async () => {
  const env = await pickerEnvironment();
  const chip = env.chip(5);
  assert.match(chip.textContent, /maybe Romeo/i);
  const popover = await env.openPicker(5);
  popover.querySelector('[data-speaker-option="unknown"]').dispatchEvent({ type: 'click' });
  await new Promise(r => setTimeout(r, 10));
  assert.strictEqual(env.posts.length, 1);
  assert.deepStrictEqual(env.posts[0].body, {source:'audio', sentence_id:5,
    expected_candidate:'romeo', expected_revision:'sample-revision', speaker:{kind:'unknown'}});
});

test('a refused line answer shows its copy key beside the line', async () => {
  const env = await pickerEnvironment({
    postResponse: () => ({ status: 409, body: { error: 'refused', reason_code: 'owner_line_source_unsupported' } }),
  });
  const popover = await env.openPicker(1);
  popover.querySelector('[data-speaker-option="unknown"]').dispatchEvent({ type: 'click' });
  await new Promise((r) => setTimeout(r, 10));
  assert.ok(env.doc.querySelector('.tr-speaker-status[data-copy-key="TR_SPEAKER_LINE_SOURCE"]'));
});

// The journal can save a line's answer and then fail to say so.
for (const [name, reply] of [
  ['an error', { status: 500, body: { reason_code: 'owner_line_unsaved' } }],
  ['no reply', 'unanswered'],
]) {
  test(`a line's answer that ends in ${name} says what the journal shows, and is sent once`, async () => {
    const labelled = { ...PICKER_SEGMENT, chunks: PICKER_SEGMENT.chunks.map((chunk) => (
      chunk.sentence_id === 1 ? { ...chunk, owner_line_label: { speaker: null, set_at: 1 } } : chunk)) };
    const env = await pickerEnvironment({ postResponse: () => reply, questionAnswer: false });
    const pick = async () => {
      (await env.openPicker(1)).querySelector('[data-speaker-option="unknown"]').dispatchEvent({ type: 'click' });
      await new Promise((r) => setTimeout(r, 10));
    };
    const status = () => env.doc.querySelector('.tr-speaker-status-error')?.textContent || '';
    await pick();
    await env.releasePendingSegmentGets('analyzed', PICKER_SEGMENT);
    assert.ok(status().includes(env.window.SolWrites.unsettledText('unconfirmed')));
    // The same again asks the journal first, and then the owner.
    await pick();
    await env.releasePendingSegmentGets('analyzed', PICKER_SEGMENT);
    assert.strictEqual(env.solQuestions.length, 1);
    assert.strictEqual(env.posts.length, 1);
    await pick();
    await env.releasePendingSegmentGets('analyzed', labelled);
    await env.releasePendingSegmentGets('analyzed', labelled);
    assert.strictEqual(status(), '', 'it was made after all');
    assert.strictEqual(env.posts.length, 1);
    assert.strictEqual(env.solQuestions.length, 1);
  });
}

test('"someone else…" hands off to the speakers page with the line\'s context', async () => {
  const env = await pickerEnvironment();
  const popover = await env.openPicker(1);
  popover.querySelector('[data-speaker-handoff="statement"]').dispatchEvent({ type: 'click' });
  const target = new URL(env.window.location.href);
  assert.strictEqual(target.pathname, '/app/speakers/');
  assert.strictEqual(target.searchParams.get('voice_day'), '20200115');
  assert.strictEqual(target.searchParams.get('voice_segment_key'), '114500_300');
  assert.strictEqual(target.searchParams.get('voice_sentence_id'), '1');
});

test('naming a voice defaults to this line first and offers an explicit counted voice-wide confirm', async () => {
  const segmentWithCounts = {
    ...PICKER_SEGMENT,
    chunks: PICKER_SEGMENT.chunks.map((c) => (
      c.sentence_id === 3
        ? { ...c, speaker_voice: { voice_id: 4, entity_id: null, name: null, sentence_count: 19, recording_count: 4 } }
        : c
    )),
  };
  const env = await pickerEnvironment({ segment: segmentWithCounts });
  const popover = await env.openPicker(3);
  assert.strictEqual(popover.querySelector('.tr-speaker-picker-scope-input'), null, 'no pre-checked everywhere checkbox');
  assert.deepStrictEqual(env.options(popover), ['owner', 'unknown', 'known', 'someone_else']);
  popover.querySelector('[data-speaker-option="known"]').dispatchEvent({ type: 'click' });
  await new Promise((r) => setTimeout(r, 10));
  assert.strictEqual(env.posts.length, 1, 'picking a person posts only this line first');
  assert.strictEqual(env.posts[0].url, '/app/transcripts/api/line-label/20200115/room/114500_300');
  await env.releasePendingSegmentGets('analyzed', segmentWithCounts);
  await new Promise((r) => setTimeout(r, 10));
  const offer = env.doc.querySelector('.tr-speaker-offer');
  assert.ok(offer, 'inline voice propagation offer appears after labeling the line');
  assert.ok(offer.querySelector('[data-action="voice-offer-dismiss"]'), 'just this line dismiss is offered');
  offer.querySelector('[data-action="voice-offer-confirm"]').dispatchEvent({ type: 'click' });
  await new Promise((r) => setTimeout(r, 10));
  assert.strictEqual(env.posts.length, 2, 'confirming the offer posts voice-wide identify');
  assert.strictEqual(env.posts[1].url, '/app/speakers/api/voice/identify');
  assert.strictEqual(env.posts[1].body.entity_id, 'romeo');
});

// A phone records its screen at 15 frames a second, so a frame id is not a
// second. The page seeks to the time each frame was recorded at, and falls
// back to the one-frame-a-second reading only for a frame with no time.
function loadFrameCaptureClass(seeks, options = {}) {
  const start = scriptSource.indexOf('class FrameCapture {');
  assert.ok(start >= 0, 'FrameCapture class found');
  let depth = 0;
  let end = start;
  for (let i = scriptSource.indexOf('{', start); i < scriptSource.length; i += 1) {
    if (scriptSource[i] === '{') depth += 1;
    if (scriptSource[i] === '}') depth -= 1;
    if (depth === 0) { end = i + 1; break; }
  }
  const body = {
    children: [],
    appendChild(child) {
      if (child.parentNode && child.parentNode !== body) child.remove();
      if (!body.children.includes(child)) body.children.push(child);
      child.parentNode = body;
      return child;
    },
    removeChild(child) {
      const idx = body.children.indexOf(child);
      if (idx >= 0) body.children.splice(idx, 1);
      if (child.parentNode === body) child.parentNode = null;
      return child;
    },
  };
  if (options.bodyRef) options.bodyRef.body = body;
  const document = {
    body,
    documentElement: body,
    createElement(tag) {
      if (tag === 'canvas') {
        const canvas = { width: 0, height: 0, pixels: null };
        canvas.getContext = () => ({
          drawImage(source) { canvas.pixels = source.pixels; },
        });
        return canvas;
      }
      const listeners = {};
      const callbacks = new Map();
      const attributes = {};
      let callbackId = 0;
      let presentedFrames = 0;
      let currentTime = 0;
      let loadCalls = 0;
      const video = {
        tagName: 'VIDEO',
        videoWidth: 1080, videoHeight: 2400, readyState: 0, seeking: false,
        pixels: null,
        style: {},
        parentNode: null,
        setAttribute(name, value) { attributes[name] = String(value); },
        getAttribute(name) { return Object.prototype.hasOwnProperty.call(attributes, name) ? attributes[name] : null; },
        removeAttribute(name) { delete attributes[name]; },
        hasAttribute(name) { return Object.prototype.hasOwnProperty.call(attributes, name); },
        remove() { if (video.parentNode) video.parentNode.removeChild(video); },
        addEventListener(type, fn) { (listeners[type] ||= []).push(fn); },
        removeEventListener(type, fn) { listeners[type] = (listeners[type] || []).filter((l) => l !== fn); },
        emit(type) { for (const fn of [...(listeners[type] || [])]) fn(); },
        listenerCount() { return Object.values(listeners).reduce((n, values) => n + values.length, 0); },
        callbackCount() { return callbacks.size; },
        loadCount() { return loadCalls; },
        requestVideoFrameCallback(fn) { callbacks.set(++callbackId, fn); return callbackId; },
        cancelVideoFrameCallback(id) { callbacks.delete(id); },
        present(mediaTime = currentTime) {
          video.pixels = `frame at ${mediaTime}`;
          presentedFrames++;
          const pending = [...callbacks.values()]; callbacks.clear();
          for (const fn of pending) fn(0, { presentedFrames, mediaTime });
        },
        metadata() { video.readyState = 1; video.emit('loadedmetadata'); },
        data() { video.readyState = 2; video.emit('loadeddata'); },
        seeked() { video.seeking = false; video.emit('seeked'); },
        get src() { return attributes.src || ''; },
        set src(url) {
          attributes.src = String(url);
          options.onSetSrc?.(video, url, body);
          if (!url || options.manual) return;
          setTimeout(() => { video.metadata(); video.data(); video.present(); }, 0);
        },
        load() { loadCalls += 1; },
        get currentTime() { return currentTime; },
        set currentTime(value) {
          if (options.throwSeek) throw new Error('seek assignment failed');
          const nextTime = options.roundTime ? options.roundTime(value) : value;
          const unchanged = currentTime === nextTime;
          currentTime = nextTime; video.seeking = true; seeks.push(value);
          if (!options.manual) setTimeout(() => {
            // Model the real failure: seeked can precede the new pixels.
            // Browsers without rVFC retain the ordinary seeked fallback.
            if (options.noFrameCallback) video.present();
            video.seeked();
            if (!options.noFrameCallback && !(unchanged && options.suppressUnchangedPresentation)) {
              setTimeout(() => video.present(), 0);
            }
          }, 0);
        },
      };
      if (options.noFrameCallback) delete video.requestVideoFrameCallback;
      options.videos?.push(video);
      return video;
    },
  };
  const context = {
    document,
    // Reproduce the observed WebView boundary: this path retains old pixels
    // even though seeked has fired and the video itself has the new frame.
    createImageBitmap: async () => ({ width: 1080, height: 2400, pixels: 'frame at 0' }),
    MediaError: { MEDIA_ERR_SRC_NOT_SUPPORTED: 4 }, console,
    setTimeout: options.setTimeout || setTimeout,
    clearTimeout: options.clearTimeout || clearTimeout,
  };
  vm.createContext(context);
  return vm.runInContext(`(${scriptSource.slice(start, end)})`, context);
}

test('a screen frame is drawn from the time it was recorded, not its frame number', async () => {
  const seeks = [];
  const FrameCapture = loadFrameCaptureClass(seeks);
  const capture = new FrameCapture();
  capture.noteFrameTime('/screen.mp4', 300, 20);
  await capture.captureFullFrame('/screen.mp4', 300);
  assert.deepStrictEqual(seeks, [20]);
  await capture.captureFullFrame('/screen.mp4', 5);
  assert.deepStrictEqual(seeks, [20, 4], 'a frame with no recorded time keeps the one-a-second reading');
  capture.noteFrameTime('/screen.mp4', 6, null);
  await capture.captureFullFrame('/screen.mp4', 6);
  assert.deepStrictEqual(seeks, [20, 4, 5]);
});

test('leaving a segment forgets its frame times', async () => {
  const seeks = [];
  const FrameCapture = loadFrameCaptureClass(seeks);
  const capture = new FrameCapture();
  capture.noteFrameTime('/screen.mp4', 300, 20);
  capture.clear();
  await capture.captureFullFrame('/screen.mp4', 300);
  assert.deepStrictEqual(seeks, [299]);
});

test('queued thumbnails and full frames snapshot distinct selected pixels', async () => {
  const seeks = [];
  const capture = new (loadFrameCaptureClass(seeks))();
  capture.noteFrameTime('/screen.mp4', 1, 0);
  capture.noteFrameTime('/screen.mp4', 565, 56.4);
  const [first, later, full] = await Promise.all([
    capture.captureThumbnail('/screen.mp4', 1, 120, 68),
    capture.captureThumbnail('/screen.mp4', 565, 120, 68),
    capture.captureFullFrame('/screen.mp4', 565),
  ]);
  assert.strictEqual(first.pixels, 'frame at 0');
  assert.strictEqual(later.pixels, 'frame at 56.4');
  assert.strictEqual(full.pixels, 'frame at 56.4');
  assert.deepStrictEqual([later.width, later.height], [120, 68]);
  assert.deepStrictEqual([full.width, full.height], [1080, 2400]);
  const cached = await capture.captureThumbnail('/screen.mp4', 1, 120, 68);
  assert.strictEqual(cached, first);
  assert.strictEqual(cached.pixels, 'frame at 0', 'later seeks do not alter earlier snapshots');
  assert.deepStrictEqual(seeks, [56.4], 'confirmed positions do not wait for a callback that will not fire');
});

test('rounded seek readback reuses the confirmed request without awaiting another presentation', async () => {
  const seeks = [];
  const videos = [];
  const capture = new (loadFrameCaptureClass(seeks, {
    videos,
    roundTime: value => Math.round(value * 1e6) / 1e6,
    suppressUnchangedPresentation: true,
    setTimeout: (fn, delay) => setTimeout(fn, delay === 30000 ? 100 : delay),
  }))();
  const later = 56.400000000000006;
  capture.noteFrameTime('/screen.mp4', 1, 0);
  capture.noteFrameTime('/screen.mp4', 565, later);
  await capture.captureThumbnail('/screen.mp4', 565, 120, 68);
  assert.strictEqual(videos[0].currentTime, 56.4);
  assert.notStrictEqual(videos[0].currentTime, later);
  assert.strictEqual((await capture.captureFullFrame('/screen.mp4', 565)).pixels, 'frame at 56.4');
  assert.strictEqual((await capture.captureFullFrame('/screen.mp4', 1)).pixels, 'frame at 0');
  assert.strictEqual((await capture.captureFullFrame('/screen.mp4', 565)).pixels, 'frame at 56.4');
  assert.strictEqual((await capture.captureFullFrame('/screen.mp4', 565)).pixels, 'frame at 56.4');
  assert.deepStrictEqual(seeks, [later, 0, later]);
  capture.clear();
});

test('alternating frame selections wait for actual presentation in either event order', async () => {
  for (const frameFirst of [false, true]) {
    const videos = [];
    const capture = new (loadFrameCaptureClass([], { manual: true, videos }))();
    const loaded = capture.loadVideo('/screen.mp4');
    const v = videos[0];
    if (frameFirst) v.present();
    v.metadata(); v.data();
    if (!frameFirst) v.present();
    await loaded;
    capture.noteFrameTime('/screen.mp4', 1, 0);
    capture.noteFrameTime('/screen.mp4', 565, 56.4);
    for (const [frame, time] of [[565, 56.4], [1, 0], [565, 56.4]]) {
      let completed = false;
      const result = capture.captureFullFrame('/screen.mp4', frame).then(value => { completed = true; return value; });
      await new Promise(setImmediate);
      if (frameFirst) v.present(); else v.seeked();
      await new Promise(setImmediate);
      assert.strictEqual(completed, false, 'both readiness boundaries are required');
      if (frameFirst) v.seeked(); else v.present();
      assert.strictEqual((await result).pixels, `frame at ${time}`);
      assert.strictEqual(v.listenerCount(), 0);
      assert.strictEqual(v.callbackCount(), 0);
    }
    assert.strictEqual((await capture.captureFullFrame('/screen.mp4', 565)).pixels, 'frame at 56.4');
    capture.clear();
  }
});

test('initial media and presentation readiness are both required', async () => {
  for (const frameFirst of [false, true]) {
    const videos = [];
    const capture = new (loadFrameCaptureClass([], { manual: true, videos }))();
    let completed = false;
    const loaded = capture.loadVideo('/screen.mp4').then(value => { completed = true; return value; });
    const v = videos[0];
    if (frameFirst) v.present(); else { v.metadata(); v.data(); }
    await new Promise(setImmediate);
    assert.strictEqual(completed, false);
    if (frameFirst) { v.metadata(); v.data(); } else v.present();
    await loaded;
    assert.strictEqual(v.listenerCount(), 0);
    assert.strictEqual(v.callbackCount(), 0);
    capture.clear();
  }
});

test('missing frame-callback support retains bounded current-data seeking', async () => {
  const capture = new (loadFrameCaptureClass([], { noFrameCallback: true }))();
  capture.noteFrameTime('/screen.mp4', 565, 56.4);
  assert.strictEqual((await capture.captureFullFrame('/screen.mp4', 565)).pixels, 'frame at 56.4');
  capture.clear();
});

test('failed or cancelled frame readiness cleans up and never caches a thumbnail', async () => {
  for (const failure of ['timeout', 'error', 'clear', 'assignment']) {
    const videos = [], timers = new Set();
    const options = { manual: true, videos,
      setTimeout(fn) { timers.add(fn); return fn; }, clearTimeout(fn) { timers.delete(fn); } };
    const capture = new (loadFrameCaptureClass([], options))();
    const loaded = capture.loadVideo('/screen.mp4');
    const v = videos[0]; v.metadata(); v.data(); v.present(); await loaded;
    if (failure === 'assignment') options.throwSeek = true;
    capture.noteFrameTime('/screen.mp4', 565, 56.4);
    const pending = capture.captureThumbnail('/screen.mp4', 565, 120, 68);
    const rejected = assert.rejects(pending);
    await new Promise(setImmediate);
    if (failure === 'timeout') for (const fn of [...timers]) fn();
    else if (failure === 'error') v.emit('error');
    else if (failure === 'clear') capture.clear();
    await rejected;
    v.present(); v.seeked();
    assert.strictEqual(v.listenerCount(), 0);
    assert.strictEqual(v.callbackCount(), 0);
    assert.strictEqual(timers.size, 0);
    assert.strictEqual(capture.pendingThumbs.size, 0);
    assert.strictEqual(capture.videos.get('/screen.mp4')?.thumbs.size || 0, 0);
    capture.clear();
  }
});

test('a timed-out decoder cannot supply late pixels to queued or retried selections', async () => {
  const videos = [], timers = new Set();
  const capture = new (loadFrameCaptureClass([], { manual: true, videos,
    setTimeout(fn) { timers.add(fn); return fn; }, clearTimeout(fn) { timers.delete(fn); } }))();
  const loaded = capture.loadVideo('/screen.mp4');
  const old = videos[0]; old.metadata(); old.data(); old.present(); await loaded;
  capture.noteFrameTime('/screen.mp4', 565, 56.4);
  const failed = assert.rejects(capture.captureFullFrame('/screen.mp4', 565), /timed out/);
  const queued = assert.rejects(capture.captureFullFrame('/screen.mp4', 1), /cancelled/);
  await new Promise(setImmediate);
  for (const fn of [...timers]) fn();
  await Promise.all([failed, queued]);
  assert.strictEqual(capture.videos.size, 0);
  let completed = false;
  const retry = capture.captureFullFrame('/screen.mp4', 1).then(value => { completed = true; return value; });
  old.present(56.4); old.seeked();
  await new Promise(setImmediate);
  assert.strictEqual(completed, false, 'old presentation cannot complete a fresh decoder');
  const fresh = videos[1]; fresh.metadata(); fresh.data(); fresh.present();
  assert.strictEqual((await retry).pixels, 'frame at 0');
  assert.strictEqual(old.callbackCount(), 0);
  assert.strictEqual(old.listenerCount(), 0);
  assert.strictEqual(timers.size, 0);
  capture.clear();
});

test('frame selection distinguishes video frames sharing a raw path and still images', () => {
  const start = scriptSource.indexOf('  function findFrameIndex(chunk) {');
  const end = scriptSource.indexOf('\n    // Get video URL', start);
  assert.ok(start >= 0 && end > start);
  const frame = (filename, frame_id, raw) => ({ source_ref: { filename, frame_id, raw } });
  const first = frame('screen.mp4', 1, 'screen.mp4');
  const later = frame('screen.mp4', 565, 'screen.mp4');
  const other = frame('other.mp4', 565, 'other.mp4');
  const still = { source_ref: { raw: 'photo.png' } };
  const context = { allScreenFrames: [first, later, other, still, {}] };
  vm.createContext(context);
  const find = vm.runInContext(`(${scriptSource.slice(start, end)})`, context);
  assert.strictEqual(find(later), 1);
  assert.strictEqual(find(other), 2);
  assert.strictEqual(find(still), 3);
  assert.strictEqual(find(frame('screen.mp4', 99, 'screen.mp4')), -1);
  assert.strictEqual(find(frame('screen.mp4', 565, 'different/screen.mp4')), -1);
  assert.strictEqual(find({ source_ref: { raw: 'screen.mp4' } }), -1);
  assert.strictEqual(find({}), -1);
});

test('full-frame temporary pixels are released after drawing and after a draw failure', async () => {
  for (const fail of [false, true]) {
    const capture = new (loadFrameCaptureClass([]))();
    const frame = { width: 1080, height: 2400, pixels: 'selected frame' };
    capture.captureFullFrame = async () => frame;
    capture._applyOverlays = () => {};
    let drawn;
    const target = {
      classList: { remove() {} },
      getContext: () => ({ drawImage(source) {
        if (fail) throw new Error('destination unavailable');
        drawn = source.pixels;
      } }),
    };
    assert.strictEqual(await capture.drawFull(target, '/screen.mp4', 1), !fail);
    assert.deepStrictEqual([frame.width, frame.height], [0, 0]);
    if (!fail) assert.strictEqual(drawn, 'selected frame');
  }
});

test('FrameCapture attaches decoder videos before setting src and styles them as hidden in-viewport 1x1 boxes', async () => {
  const videos = [];
  const bodyRef = {};
  const attachedAtSrcSet = [];
  const FrameCapture = loadFrameCaptureClass([], {
    videos,
    bodyRef,
    onSetSrc(video, url, body) {
      attachedAtSrcSet.push({
        url,
        inBody: body.children.includes(video),
        parentIsBody: video.parentNode === body,
      });
    },
  });
  const capture = new FrameCapture();
  await capture.loadVideo('/screen.webm');
  assert.strictEqual(videos.length, 1);
  assert.deepStrictEqual(attachedAtSrcSet, [{ url: '/screen.webm', inBody: true, parentIsBody: true }]);
  const video = videos[0];
  assert.strictEqual(bodyRef.body.children.length, 1);
  assert.strictEqual(video.parentNode, bodyRef.body);
  assert.strictEqual(video.getAttribute('aria-hidden'), 'true');
  assert.strictEqual(video.tabIndex, -1);
  assert.strictEqual(video.controls, false);
  assert.strictEqual(video.disablePictureInPicture, true);
  assert.strictEqual(video.disableRemotePlayback, true);
  assert.deepStrictEqual(video.style, {
    position: 'fixed',
    top: '0',
    left: '0',
    width: '1px',
    height: '1px',
    opacity: '0',
    pointerEvents: 'none',
    zIndex: '-1',
  });
  capture.clear();
  assert.strictEqual(bodyRef.body.children.length, 0);
  assert.strictEqual(video.parentNode, null);
  assert.strictEqual(video.hasAttribute('src'), false, 'release removes src attribute rather than setting empty src');
  assert.strictEqual(video.loadCount(), 1);
});

test('FrameCapture detaches decoder videos on failure, in-flight clear, and multi-video clear', async () => {
  for (const failure of ['timeout', 'error', 'assignment', 'in-flight-clear']) {
    const videos = [], timers = new Set(), bodyRef = {};
    const options = {
      manual: true,
      videos,
      bodyRef,
      setTimeout(fn) { timers.add(fn); return fn; },
      clearTimeout(fn) { timers.delete(fn); },
    };
    const capture = new (loadFrameCaptureClass([], options))();
    const loaded = capture.loadVideo('/screen.webm');
    const v = videos[0];
    assert.strictEqual(bodyRef.body.children.length, 1);
    if (failure === 'in-flight-clear') {
      const rejected = assert.rejects(loaded, /cancelled/);
      capture.clear();
      await rejected;
    } else {
      v.metadata(); v.data(); v.present();
      await loaded;
      if (failure === 'assignment') options.throwSeek = true;
      const pending = capture.captureFullFrame('/screen.webm', 2);
      const rejected = assert.rejects(pending);
      await new Promise(setImmediate);
      if (failure === 'timeout') for (const fn of [...timers]) fn();
      else if (failure === 'error') v.emit('error');
      await rejected;
    }
    assert.strictEqual(bodyRef.body.children.length, 0, `${failure}: detached from document.body`);
    assert.strictEqual(v.parentNode, null);
    assert.strictEqual(v.hasAttribute('src'), false, `${failure}: src attribute removed`);
    assert.strictEqual(v.loadCount(), 1);
  }

  // Multi-monitor segment loads multiple videos and detaches all on clear().
  const multiVideos = [], multiBody = {};
  const multi = new (loadFrameCaptureClass([], { videos: multiVideos, bodyRef: multiBody }))();
  await Promise.all([multi.loadVideo('/left.webm'), multi.loadVideo('/right.webm')]);
  assert.strictEqual(multiBody.body.children.length, 2);
  multi.clear();
  assert.strictEqual(multiBody.body.children.length, 0);
  assert.ok(multiVideos.every((v) => v.parentNode === null && !v.hasAttribute('src') && v.loadCount() === 1));
});

test('FrameCapture detaches unsupported videos immediately without re-attaching or double-loading on clear', async () => {
  const videos = [], bodyRef = {};
  const capture = new (loadFrameCaptureClass([], { manual: true, videos, bodyRef }))();
  const pending = capture.loadVideo('/unsupported.webm');
  const v = videos[0];
  assert.strictEqual(bodyRef.body.children.length, 1);
  v.error = { code: 4 };
  v.emit('error');
  const entry = await pending;
  assert.strictEqual(entry.unsupported, true);
  assert.strictEqual(bodyRef.body.children.length, 0, 'unsupported video detached immediately');
  assert.strictEqual(v.parentNode, null);
  assert.strictEqual(v.hasAttribute('src'), false, 'unsupported release removes src attribute');
  assert.strictEqual(v.loadCount(), 1);

  // Repeat lookups hit the cached unsupported entry and attach zero new videos.
  const again = await capture.loadVideo('/unsupported.webm');
  assert.strictEqual(again, entry);
  assert.strictEqual(await capture.captureThumbnail('/unsupported.webm', 1, 120, 68), null);
  assert.strictEqual(await capture.captureFullFrame('/unsupported.webm', 1), null);
  assert.strictEqual(videos.length, 1);
  assert.strictEqual(bodyRef.body.children.length, 0);

  // clear() retires the cached entry without running load() a second time.
  capture.clear();
  assert.strictEqual(v.loadCount(), 1);
  assert.strictEqual(capture.videos.size, 0);
});

test('FrameCapture.dispose rejects late loads without attaching new videos', async () => {
  const videos = [], bodyRef = {};
  const capture = new (loadFrameCaptureClass([], { videos, bodyRef }))();
  await capture.loadVideo('/screen.webm');
  assert.strictEqual(bodyRef.body.children.length, 1);
  capture.dispose();
  assert.strictEqual(bodyRef.body.children.length, 0);
  await assert.rejects(capture.loadVideo('/late.webm'), /cancelled/);
  const canvas = { classList: { remove() {} } };
  assert.strictEqual(await capture.drawFull(canvas, '/late.webm', 1), false);
  assert.strictEqual(await capture.drawThumbnail(canvas, '/late.webm', 1, { width: 120, height: 68 }), false);
  assert.strictEqual(videos.length, 1, 'no new video created after dispose');
  assert.strictEqual(bodyRef.body.children.length, 0);
});

test('disposing a mounted transcripts view detaches active screen decoder videos and closes an open frame modal', async () => {
  const videoSeg = [{
    key: '120000_8',
    stream: 'linux',
    start: '12:00',
    end: '12:00',
    types: ['screen'],
    data_state: { screen: 'analyzed' },
  }];
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, videoSeg, {
    journalFormat: shotFormat(),
  });
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  const screenChunk = {
    type: 'screen',
    time: '12:00:00',
    timestamp: 0,
    markdown: 'Desk',
    basic: false,
    source_ref: {
      frame_id: 1,
      filename: 'center_DP-1_screen.webm',
      raw: 'center_DP-1_screen.webm',
      media_kind: 'video',
      monitor: 'center',
      offset: 0,
    },
  };
  await env.releasePendingSegmentGets('analyzed', {
    data_state: { screen: 'analyzed' },
    chunks: [screenChunk],
    video_files: { 'center_DP-1_screen.webm': '/app/transcripts/api/serve_file/20200115/linux/120000_8/center_DP-1_screen.webm' },
  });
  const screenTab = env.doc.getElementById('tr-tab-screen');
  if (screenTab) screenTab.dispatchEvent({ type: 'click' });
  await new Promise(setImmediate);
  await new Promise(setImmediate);

  const attachedBefore = env.doc.body.querySelectorAll('video');
  assert.ok(attachedBefore.length >= 1, 'at least one decoder <video> is attached in document.body before dispose');
  assert.strictEqual(attachedBefore[0].getAttribute('aria-hidden'), 'true');
  assert.strictEqual(attachedBefore[0].style.position, 'fixed');

  // Resolve initial video load and thumbnail seek so the screen entry renders and can open #trImageModal.
  const v = attachedBefore[0];
  v.videoWidth = 1920;
  v.videoHeight = 1080;
  v.readyState = 2;
  v.seeking = false;
  v.dispatchEvent({ type: 'loadedmetadata' });
  v.dispatchEvent({ type: 'loadeddata' });
  await new Promise(setImmediate);
  await new Promise(setImmediate);
  v.dispatchEvent({ type: 'seeked' });
  await new Promise(setImmediate);
  await new Promise(setImmediate);

  const opener = env.doc.querySelector('#tr-tabpanel-screen .tr-entry-thumb, #tr-tabpanel-screen .tr-group-item');
  assert.ok(opener, 'screen frame opener rendered before dispose');
  opener.dispatchEvent({ type: 'click', stopPropagation() {} });
  assert.ok(env.doc.getElementById('trImageModal'), 'frame modal opened before dispose');

  env.window.SolViews.dispose();
  await new Promise(setImmediate);
  assert.strictEqual(env.doc.body.querySelectorAll('video').length, 0, 'dispose leaves zero <video> elements in document.body');
  assert.strictEqual(env.doc.getElementById('trImageModal'), null, 'dispose closes open #trImageModal');
  assert.strictEqual(v.hasAttribute('src'), false, 'disposed video had src attribute removed');
});

// Every decoder video answers at once, and `seeks` holds the second each was asked for.
function decodeAtOnce(env) {
  const seeks = [];
  const create = env.doc.createElement.bind(env.doc);
  env.doc.createElement = (tag) => {
    const el = create(tag);
    if (tag !== 'video') return el;
    let at = 0;
    Object.assign(el, { videoWidth: 640, videoHeight: 360, readyState: 2, seeking: false });
    Object.defineProperty(el, 'currentTime', {
      get: () => at,
      set(value) {
        at = value;
        seeks.push([el.src, value]);
        setTimeout(() => el.dispatchEvent({ type: 'seeked' }), 0);
      },
    });
    return el;
  };
  return seeks;
}
const screenAt = (key) => ({ key, stream: 'desk', start: `${key.slice(0, 2)}:${key.slice(2, 4)}`, end: `${key.slice(0, 2)}:${key.slice(2, 4)}`,
  types: ['screen'], data_state: { screen: 'analyzed' } });
const videoFrame = (frame_id, offset, more = {}) => ({
  type: 'screen', time: '12:00:00', timestamp: 0, markdown: '', basic: false, ...more,
  source_ref: { frame_id, offset, filename: 'screen.webm', raw: 'screen.webm', analysis: { primary: 'work', visual_description: `seen in frame ${frame_id}` } },
});
const videoOf = (key) => `/media/${key}/screen.webm`;
const videoPayload = (key, chunks, more = {}) => ({ data_state: { screen: 'analyzed' }, chunks, video_files: { 'screen.webm': videoOf(key) }, ...more });

test('the viewer shows a frame of the recording beside this one at its own time', async () => {
  // One frame number, at another second in each recording. The last gives none.
  const offsets = { '110000_300': 0, '120000_300': 4, '130000_300': 9, '140000_300': null };
  const env = await createEnvironment('https://journal.example/app/memories/20200115?stream=desk#120000_300/screen', 'analyzed', false,
    Object.keys(offsets).map(screenAt), { journalFormat: shotFormat() });
  const seeks = decodeAtOnce(env);
  const answer = async () => {
    const request = env.segmentGetRequests.at(-1);
    const key = Object.keys(offsets).find((name) => request.url.endsWith(name));
    request.resolve('analyzed', videoPayload(key, [videoFrame(3, offsets[key])], key === '120000_300' ? { data_state: { screen: 'analyzed', audio: 'analyzing' } } : {}));
    await settle();
    await settle();
  };
  const press = async (key) => {
    seeks.length = 0;
    env.doc.dispatchEvent({ type: 'keydown', key, stopPropagation() {}, preventDefault() {} });
    await answer();
    return seeks.slice();
  };
  await answer();
  env.doc.querySelector('#tr-tabpanel-screen .tr-entry-thumb').dispatchEvent({ type: 'click', stopPropagation() {} });
  await settle();
  const drawn = () => !env.doc.getElementById('trModalCanvas').classList.contains('loading');
  assert.ok(drawn());
  assert.deepStrictEqual(await press('ArrowLeft'), [], 'at zero, a video is there as it opens');
  assert.ok(drawn());
  await press('ArrowRight');
  assert.deepStrictEqual(await press('ArrowRight'), [[videoOf('130000_300'), 9]]);
  assert.deepStrictEqual(await press('ArrowRight'), [[videoOf('140000_300'), 2]], 'a frame with no time keeps the one-a-second reading');

  // The open recording is drawn again under the viewer, which forgets every time.
  const poll = [...env.intervals.values()].map((fn) => fn());
  env.segmentGetRequests.at(-1).resolve('analyzed', videoPayload('120000_300', [videoFrame(3, 4)]));
  await Promise.all(poll);
  await settle();
  assert.deepStrictEqual(await press('ArrowLeft'), [[videoOf('130000_300'), 9]]);
  assert.deepStrictEqual(await press('ArrowLeft'), [], 'this recording was read again, at its own second');
  assert.deepStrictEqual(await press('ArrowLeft'), []);
  assert.ok(drawn());
});

test('a tab drawn before another keeps its own frames and groups', async () => {
  const seg = { key: '120000_300', stream: 'desk', start: '12:00', end: '12:05', types: ['audio', 'screen'], data_state: { audio: 'analyzing', screen: 'analyzed' } };
  const env = await createEnvironment('https://journal.example/app/memories/20200115?stream=desk#120000_300/screen', 'analyzed', false, [seg],
    { journalFormat: shotFormat() });
  const seeks = decodeAtOnce(env);
  const payload = videoPayload(seg.key, [
    { type: 'audio', time: '12:00:01', timestamp: 1000, markdown: 'spoken' },
    videoFrame(1, 0), videoFrame(5, 20), videoFrame(8, 31, { basic: true }), videoFrame(9, 44, { basic: true }),
  ], {
    data_state: seg.data_state,
    audio_speech: { schema_version: 1, primary_source_id: 'mic_audio.wav', sources: [samplePendingSource()], retarget_options: [] },
  });
  await env.releasePendingSegmentGets('analyzed', payload);
  await settle();
  await settle();
  const pane = () => env.doc.querySelector('#tr-tabpanel-screen');
  const opens = async (target) => {
    target.dispatchEvent({ type: 'click', stopPropagation() {} });
    await settle();
    const shown = env.doc.querySelector('#trImageModal .tr-modal-description')?.textContent;
    env.doc.querySelector('.tr-modal-close')?.dispatchEvent({ type: 'click' });
    return shown;
  };
  const both = async (when) => {
    assert.ok((await opens(pane().querySelectorAll('.tr-entry-screen .tr-entry-thumb')[1]))?.includes('seen in frame 5'), when);
    assert.ok((await opens(pane().querySelectorAll('.tr-group-item')[1]))?.includes('seen in frame 9'), when);
  };
  await both('as drawn');
  openTab(env, 'audio');
  openTab(env, 'screen');
  await both('after another tab was drawn');
  seeks.length = 0;
  click(pane().querySelector('.tr-group-header'));
  await settle();
  assert.deepStrictEqual(seeks.map(([, second]) => second).filter((second) => second > 20).slice(0, 2), [31, 44], 'a group opened later reads its own frames');

  // Words that arrive late draw the transcript and audio tabs again.
  openTab(env, 'transcript');
  openTab(env, 'screen');
  const drawn = pane().querySelector('.tr-entry-screen');
  const poll = [...env.intervals.values()].map((fn) => fn());
  await env.releasePendingSegmentGets('analyzed', payload);
  await Promise.all(poll);
  assert.strictEqual(pane().querySelector('.tr-entry-screen'), drawn, 'the screen tab is not drawn again');
  await both('after late words');
});

test('a photo and a screenshot of one entry each open themselves from every tab that shows them', async () => {
  const seg = { key: '114715_1', stream: 'phone_screenshots', start: '11:47', end: '11:48', types: ['screen', 'image'], data_state: { screen: 'analyzed', image: 'analyzed' } };
  const env = await createEnvironment('https://journal.example/app/memories/20200115?stream=phone_screenshots#114715_1/transcript', 'analyzed', false, [seg], { journalFormat: shotFormat() });
  await env.releasePendingSegmentGets('analyzed', {
    data_state: seg.data_state,
    chunks: [shotChunk('searchable'), { type: 'image', time: '11:47:40', timestamp: 25000, markdown: 'a kite', photo: { description: 'a kite', width: 40, height: 30 },
      source_ref: { filename: 'photo_transcript.md', raw: 'photo.jpg', media_kind: 'image' } }],
    image_files: { 'screenshot_screen.png': '/media/shot.png', 'photo.jpg': '/media/photo.jpg' },
  });
  await settle();
  const opens = (tab) => env.doc.querySelectorAll(`#tr-tabpanel-${tab} .tr-entry-shot-open`).map((thumb) => {
    thumb.dispatchEvent({ type: 'click', stopPropagation() {} });
    const src = env.doc.getElementById('trModalImage')?.getAttribute('src');
    env.doc.querySelector('.tr-modal-close')?.dispatchEvent({ type: 'click' });
    return src;
  });
  openTab(env, 'screen');
  await settle();
  openTab(env, 'transcript');
  const both = opens('transcript');
  assert.ok(both.includes('/media/photo.jpg'), both.join());
  openTab(env, 'image');
  assert.deepStrictEqual(opens('image'), ['/media/photo.jpg']);
  openTab(env, 'transcript');
  assert.deepStrictEqual(opens('transcript'), both);
  openTab(env, 'screen');
  assert.deepStrictEqual(opens('screen'), ['/media/shot.png']);
});

// Select mode: several segments of this range chosen and deleted together.
const pickFill = (message, values) => typeof message === 'function' ? message(values) : message;
const pickId = (pill) => JSON.stringify([pill.dataset.stream, pill.dataset.key]);
const pickRows = (doc) => doc.querySelectorAll('#trPickList .trash-row');
const settle = () => new Promise((r) => setTimeout(r, 10));

test('select mode: the list replaces the transcript, a pill toggles its row, select all and done', async () => {
  const env = await createEnvironment();
  const $ = (id) => env.doc.getElementById(id);
  assert.strictEqual($('trSelectBtn').hidden, false, 'the range has a segment, so select shows');
  assert.strictEqual($('trSelectBtn').textContent, TRASH_COPY.select);
  const getsBefore = env.history.length;

  $('trSelectBtn').dispatchEvent({ type: 'click' });
  assert.ok($('trContent').classList.contains('tr-picking'), 'tabs, notice and transcript give way');
  assert.strictEqual($('trPickPanel').hidden, false);
  assert.strictEqual($('trPickIdle').hidden, false, 'nothing chosen: select all and done');
  assert.strictEqual($('trPickSome').hidden, true);
  const pills = getZoomPills(env.doc);
  assert.strictEqual(pickRows(env.doc).length, pills.length, 'one row per segment in the range');
  assert.ok(pickRows(env.doc)[0].querySelector('.removal-time').textContent.length > 0);
  assert.strictEqual(pickRows(env.doc)[0].querySelector('.removal-qual').textContent, pills[0].dataset.stream);

  // A pill toggles its row instead of opening its segment.
  pills[0].dispatchEvent({ type: 'click' });
  assert.strictEqual(env.history.length, getsBefore, 'nothing opened');
  assert.strictEqual(isDeleteBtnVisible(env.doc), false);
  let pill = getZoomPills(env.doc).find((item) => pickId(item) === pickId(pills[0]));
  assert.ok(pill.classList.contains('tr-active') && pill.classList.contains('tr-picked'));
  assert.strictEqual(pickRows(env.doc)[0].querySelector('input').checked, true);
  assert.strictEqual($('trPickSome').hidden, false);
  assert.ok($('trPickCount').textContent.includes('1'));
  pill.dispatchEvent({ type: 'click' });
  pill = getZoomPills(env.doc).find((item) => pickId(item) === pickId(pills[0]));
  assert.ok(!pill.classList.contains('tr-picked'), 'a second press clears it');

  // The row's own checkbox does the same.
  const box = pickRows(env.doc)[1].querySelector('input');
  box.checked = true;
  box.dispatchEvent({ type: 'change' });
  assert.ok($('trPickCount').textContent.includes('1'));

  // Select all takes every segment in the range.
  $('trPickAll').dispatchEvent({ type: 'change' });
  assert.ok($('trPickCount').textContent.includes(String(pills.length)));
  assert.strictEqual(env.doc.activeElement, $('trPickDelete'));

  // done leaves select mode and clears the choice.
  $('trPickDoneSome').dispatchEvent({ type: 'click' });
  assert.ok(!$('trContent').classList.contains('tr-picking'));
  assert.strictEqual($('trPickPanel').hidden, true);
  assert.ok(getZoomPills(env.doc).every((item) => !item.classList.contains('tr-picked')));
  assert.strictEqual(env.doc.activeElement, $('trSelectBtn'));
});

const SEVEN = Array.from({ length: 7 }, (_, index) => {
  const minute = 45 + index * 5;
  const hour = 11 + Math.floor(minute / 60);
  const mm = String(minute % 60).padStart(2, '0');
  const end = minute + 5;
  return {
    key: `${hour}${mm}00_300`, stream: 'room', start: `${hour}:${mm}`,
    end: `${11 + Math.floor(end / 60)}:${String(end % 60).padStart(2, '0')}`,
    types: ['audio'], data_state: { audio: 'analyzed' },
  };
});

test('select mode: the set dialog lists five segments then how many more, and moves each one\'s own', async () => {
  const env = await createEnvironment(undefined, 'analyzed', false, SEVEN);
  const $ = (id) => env.doc.getElementById(id);
  assert.strictEqual(getZoomPills(env.doc).length, 7);
  $('trSelectBtn').dispatchEvent({ type: 'click' });
  $('trPickAll').dispatchEvent({ type: 'change' });
  $('trPickDelete').dispatchEvent({ type: 'click' });
  const C = TRASH_COPY.set;
  assert.strictEqual($('trDeleteSegmentModal').style.display, 'flex');
  assert.strictEqual($('trDeleteSegmentModalTitle').textContent, pickFill(C.moveTitle, { n: 7 }));
  assert.strictEqual(env.doc.activeElement, $('trDeleteSegmentModalConfirm'));
  const shown = env.doc.querySelectorAll('#trDeleteSegmentModalBody .trash-set-list li');
  assert.strictEqual(shown.length, 6);
  assert.ok(shown[5].classList.contains('trash-set-more'));
  assert.strictEqual(shown[5].textContent, pickFill(C.more, { n: 2 }));
  const text = (selector) => env.doc.querySelector(`#trDeleteSegmentModalBody ${selector}`)?.textContent;
  assert.strictEqual(text('.tr-delete-reach'), C.moveReach);
  assert.strictEqual(text('.tr-delete-lead'), C.moveLead);
  assert.strictEqual(text('.tr-delete-stays'), C.moveStays);
  assert.strictEqual(env.doc.querySelectorAll('#trDeleteSegmentModalBody .tr-delete-segment-list li').length, 3, 'audio segments: audio, transcript, analysis');
  assert.strictEqual(env.doc.querySelector('#trDeleteSegmentModalBody .tr-delete-segment-size'), null, 'no size unless every size is known');
  $('trDeleteSegmentModalErase').dispatchEvent({ type: 'click' });
  assert.strictEqual($('trDeleteSegmentModalTitle').textContent, pickFill(C.eraseTitle, { n: 7 }));
  assert.strictEqual(text('.tr-delete-lead'), C.eraseLead);
  assert.strictEqual(text('.tr-delete-stays'), C.eraseStays);
  assert.ok($('trDeleteSegmentModalHeader').classList.contains('danger'));
});

test('moving and recovering a set refreshes the day’s import list', async () => {
  const notes = ['114500', '115000', '021500'].map(key => ({
    key: key + '_300', stream: 'import.text',
    start: key.slice(0, 2) + ':' + key.slice(2, 4),
    end: { '114500': '11:50', '115000': '11:55', '021500': '02:20' }[key],
    types: ['markdown'], data_state: { markdown: 'analyzed' },
    item: { kind: 'notes', source: 'imported' },
  }));
  const env = await createEnvironment(undefined, 'analyzed', false, notes, {
    journalFormat: seededJournalFormat({}),
    postResponse(record) {
      if (record.url.endsWith('/app/transcripts/api/segments/delete')) {
        const done = record.body.segments.map(segment => ({
          segment,
          trash: { id: segment.key, erase_at: '2020-01-22T09:00:00Z' },
        }));
        return { status: 200, body: { done, failed: [] } };
      }
      return { status: 200, body: { done: record.body.ids, failed: [] } };
    },
  });
  const $ = (id) => env.doc.getElementById(id);
  const listed = () => env.doc.querySelectorAll('.tr-day-imports button').length;
  assert.equal(listed(), 3);
  $('trSelectBtn').dispatchEvent({ type: 'click' });
  $('trPickAll').dispatchEvent({ type: 'change' });
  $('trPickDelete').dispatchEvent({ type: 'click' });
  const shown = env.doc.querySelectorAll('#trDeleteSegmentModalBody .trash-set-list li');
  assert.equal(shown.length, 2);
  assert.notEqual(shown[0].textContent, shown[1].textContent);
  $('trDeleteSegmentModalConfirm').dispatchEvent({ type: 'click' });
  await settle();
  const sent = env.posts.find(post => post.url.endsWith('/app/transcripts/api/segments/delete'));
  assert.deepStrictEqual(sent.body.segments.map(segment => segment.key), notes.slice(0, 2).map(note => note.key));
  assert.equal(listed(), 1);
  await receiptButton(env.notifications.at(-1), TRASH_COPY.buttons.recover).onClick();
  assert.equal(listed(), 3);
});

test('select mode: a set that partly moves keeps the refused one chosen with its note, and recover puts the rest back', async () => {
  const env = await createEnvironment(undefined, 'analyzed', false, null, {
    postResponse: (record) => {
      if (record.url.endsWith('/app/transcripts/api/segments/delete')) {
        const [a, b, c] = record.body.segments;
        return { status: 200, body: {
          done: [{ segment: a, trash: { id: 'ta', erase_at: '2020-01-22T09:00:00Z' }, erased: false }, { segment: b, trash: { id: 'tb', erase_at: '2020-01-23T09:00:00Z' }, erased: false }],
          failed: [{ segment: c, key: 'busy', reason: 'synthetic reason' }],
        } };
      }
      return { status: 200, body: { done: record.body.ids, failed: [] } };
    },
  });
  const $ = (id) => env.doc.getElementById(id);
  $('trSelectBtn').dispatchEvent({ type: 'click' });
  $('trPickAll').dispatchEvent({ type: 'change' });
  $('trPickDelete').dispatchEvent({ type: 'click' });
  $('trDeleteSegmentModalConfirm').dispatchEvent({ type: 'click' });
  await settle();
  const sent = env.posts.find((post) => post.url.endsWith('/app/transcripts/api/segments/delete'));
  assert.strictEqual(sent.body.segments.length, 3);
  assert.ok(sent.body.segments.every((seg) => seg.day === '20200115' && seg.stream && seg.key));
  assert.strictEqual(sent.body.erase, undefined, 'move to trash asks for no erase');
  assert.strictEqual(getZoomPills(env.doc).length, 1, 'what moved leaves the detail column');
  assert.ok($('trContent').classList.contains('tr-picking'), 'some refused: select mode stays');
  assert.strictEqual(pickRows(env.doc).length, 1);
  assert.strictEqual(pickRows(env.doc)[0].querySelector('input').checked, true, 'the refused one stays chosen');
  assert.strictEqual(pickRows(env.doc)[0].querySelector('.tr-pick-note').textContent, TRASH_COPY.notes.busy);
  const R = TRASH_COPY.setReceipt;
  const notice = env.notifications.at(-1);
  assert.strictEqual(notice.title, pickFill(R.partMoved.title, { done: 2, n: 3 }));
  assert.strictEqual(notice.message, R.still(1));
  assert.strictEqual(notice.autoDismiss, undefined);
  await receiptButton(notice, TRASH_COPY.buttons.recover).onClick();
  assert.deepStrictEqual(env.posts.at(-1).body, { ids: ['ta', 'tb'], page: 'transcripts' });
  assert.strictEqual(getZoomPills(env.doc).length, 3, 'recover puts them back');
  assert.strictEqual(env.notifications.at(-1).title, pickFill(R.recovered.title, { n: 2 }));
});

test('select mode: a set that all moves leaves select mode; one chosen uses the single dialog', async () => {
  const env = await createEnvironment(undefined, 'analyzed', false, null, {
    postResponse: (record) => ({ status: 200, body: {
      done: record.body.segments.map((segment, index) => ({ segment, trash: { id: `t${index}`, erase_at: '2020-01-22T09:00:00Z' }, erased: true })),
      failed: [],
    } }),
    deleteResponse: () => ({ status: 409, body: { success: false, key: 'source_importing', reason_code: 'segment_delete_held' } }),
  });
  const $ = (id) => env.doc.getElementById(id);
  $('trSelectBtn').dispatchEvent({ type: 'click' });
  const pills = getZoomPills(env.doc);
  pills[0].dispatchEvent({ type: 'click' });
  $('trPickDelete').dispatchEvent({ type: 'click' });
  assert.strictEqual($('trDeleteSegmentModalTitle').textContent, TRASH_COPY.move.title, 'one chosen: the single dialog');
  $('trDeleteSegmentModalConfirm').dispatchEvent({ type: 'click' });
  await settle();
  assert.strictEqual(env.deletes.length, 1);
  assert.ok($('trContent').classList.contains('tr-picking'));
  assert.strictEqual(pickRows(env.doc)[0].querySelector('.tr-pick-note').textContent, TRASH_COPY.notes.sourceImporting);
  assert.strictEqual(env.notifications.at(-1).message, TRASH_COPY.notes.sourceImporting, 'why, and what to do');

  $('trPickAll').dispatchEvent({ type: 'change' });
  $('trPickDelete').dispatchEvent({ type: 'click' });
  $('trDeleteSegmentModalErase').dispatchEvent({ type: 'click' });
  await settle();
  $('trDeleteSegmentModalEraseConfirm').dispatchEvent({ type: 'click' });
  await settle();
  assert.strictEqual(env.posts.at(-1).body.erase, true);
  assert.strictEqual(getZoomPills(env.doc).length, 0);
  assert.ok(!$('trContent').classList.contains('tr-picking'), 'all done: select mode ends');
  const notice = env.notifications.at(-1);
  assert.strictEqual(notice.title, pickFill(TRASH_COPY.setReceipt.erased.title, { n: 3 }));
  assert.strictEqual(notice.autoDismiss, 10000);
});

let completedRun = false;
let runningTest = null;
process.on('beforeExit', () => {
  if (!completedRun) {
    console.error(`FAILED: unfinished asynchronous test: ${runningTest}`);
    process.exitCode = 1;
  }
});


// The view on the contract: a day step and the view going away.

// The router's step for a view that holds its day: the view reads the next one
// and commits, and only then is the address written.
function stepDay(env, day, path = `/app/transcripts/${day}`) {
  env.router ??= addMoves({
    read: (url, options) => env.window.apiJson(url, options),
    history: { push: (url) => env.window.history.pushState(null, '', url) },
  });
  env.cancelMove = env.router.cancelMove;
  return env.router.move(path, { mode: 'push' }, (move) => env.view.handle.update({ day }, move));
}

test('a day step keeps the day on the page until the next is read, then draws only that', async () => {
  let release;
  const env = await createEnvironment(undefined, 'analyzed', false, null, {
    dayAnswer: (url, payload) => (String(url).includes('20200116')
      ? new Promise((resolve) => { release = () => resolve(otherDayAnswer(url, payload)); })
      : otherDayAnswer(url, payload)),
  });
  const old = pillKeys(env.doc);
  assert.ok(old.length > 0);
  const before = env.requested.length;
  const step = stepDay(env, '20200116');
  await settle();
  assert.deepStrictEqual(pillKeys(env.doc), old);
  assert.ok(env.window.location.pathname.endsWith('20200115'));
  release();
  assert.strictEqual(await step, 'committed');
  await settle();
  assert.deepStrictEqual(pillKeys(env.doc), ['room:only_new_day']);
  assert.ok(env.requested.slice(before).every((url) => !url.includes('20200115')), 'nothing is read for the day that was left');
});

test('a day still being read is not drawn once the next one has the page', async () => {
  let late;
  const env = await createEnvironment(undefined, 'analyzed', false, null, {
    dayAnswer: (url, payload) => (String(url).includes('20200116')
      ? otherDayAnswer(url, payload)
      : new Promise((resolve) => { late = () => resolve(otherDayAnswer(url, payload)); })),
  });
  assert.strictEqual(await stepDay(env, '20200116'), 'committed');
  await settle();
  late();
  await settle();
  assert.deepStrictEqual(pillKeys(env.doc), ['room:only_new_day']);
});

test('a day step that is given up, or gets no day, leaves the recording that is open and its address', async () => {
  const next = [];
  const env = await createEnvironment(undefined, 'analyzed', false, null, {
    // As `fetch` does, a read that is given up ends there and then.
    dayAnswer: (url, payload, signal) => (String(url).includes('20200116')
      ? new Promise((resolve, reject) => {
        next.push(resolve);
        signal?.addEventListener('abort', () => reject(signal.reason), { once: true });
      })
      : otherDayAnswer(url, payload)),
  });
  const pill = getZoomPills(env.doc)[0];
  pill.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  const address = env.window.location.href;
  const stays = () => {
    assert.strictEqual(env.window.location.href, address);
    assert.strictEqual(isDeleteBtnVisible(env.doc), true, 'the recording is still open');
    assert.ok(pillKeys(env.doc).length > 1);
  };
  const given = stepDay(env, '20200116');
  await settle();
  env.cancelMove();
  assert.strictEqual(await given, 'cancelled');
  next[0](otherDayAnswer('20200116'));
  await settle();
  stays();
  const failed = stepDay(env, '20200116');
  await settle();
  next[1]({ ok: false, status: 500, json: async () => ({ error: 'no' }) });
  assert.strictEqual(await failed, 'failed');
  stays();
});

test('a day step drops the old day\'s selection and keeps the view mounted', async () => {
  const env = await createEnvironment();
  const pill = getZoomPills(env.doc)[0];
  pill.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  assert.ok(env.window.location.hash.includes(pill.dataset.key));
  const intervalsBefore = env.intervals.size;
  await stepDay(env, '20200116');
  await new Promise((r) => setTimeout(r, 10));
  assert.strictEqual(isDeleteBtnVisible(env.doc), false, 'no segment of the old day stays selected');
  assert.ok(env.intervals.size <= intervalsBefore, 'the old day leaves no timer running');
  assert.strictEqual(env.window.SolViews.current(), env.view, 'the same mounted view');
});

// The receipt stays open. The page's own handlers, and the harness notes of
// the observers it installed, are dropped first: this case is the receipt,
// which is still held. The view has to be gone anyway.
function dropPageHandlers(root) {
  const walk = (node) => {
    if (!node) return;
    if (node.listeners) node.listeners = {};
    (node.children || []).forEach(walk);
  };
  walk(root);
}

function pillKeys(doc) {
  return [...getZoomPills(doc)].map((pill) => `${pill.dataset.stream}:${pill.dataset.key}`);
}

async function viewIsGone(env) {
  vm.runInContext('{ window.__ref = new WeakRef(window.SolViews.current().ctx); }', env.context);
  env.window.SolViews.dispose();
  env.view = null;
  env.timelineResizeObserver = null;
  env.zoomResizeObserver = null;
  env.resizeObserverCallbacks.length = 0;
  dropPageHandlers(env.doc.documentElement);
  env.doc.listeners = {};
  env.segmentGetRequests.length = 0;
  env.pendingLocationGets.length = 0;
  env.intervals.clear();
  Object.keys(env.windowListeners).forEach((type) => { env.windowListeners[type] = []; });
  // A timer queued before dispose can still add a handler on the turn it
  // fires. Let that turn finish, then drop again, before asking if the view
  // is gone.
  await new Promise((resolve) => setTimeout(resolve, 0));
  dropPageHandlers(env.doc.documentElement);
  gc();
  gc();
  return vm.runInContext('window.__ref.deref() === undefined', env.context);
}

test('an open segment notice does not keep a disposed transcripts mount', async () => {
  const env = await createEnvironment(undefined, 'analyzed', false, null, {
    postResponse: (record) => ({ status: 200, body: { done: record.body.ids || [], failed: [] } }),
  });
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  await env.window.confirmDeleteSegment();
  const notice = env.notifications.at(-1);
  assert.strictEqual(notice.title, 'moved to the trash');
  const keys = pillKeys(env.doc);
  assert.strictEqual(await viewIsGone(env), true);
  assert.strictEqual(env.notifications.at(-1), notice, 'the notice is still open');
  await notice.buttons.find((button) => button.label === TRASH_COPY.buttons.recover).onClick();
  assert.deepStrictEqual(pillKeys(env.doc), keys, 'recover does not draw on the view that was left');
  assert.deepStrictEqual(env.posts.at(-1).body, { ids: ['trash_1'], page: 'transcripts' });
  assert.strictEqual(env.notifications.at(-1).title, TRASH_COPY.receipt.recovered.title);
});

test('an open set notice does not keep a disposed transcripts mount', async () => {
  const env = await createEnvironment(undefined, 'analyzed', false, null, {
    postResponse: (record) => {
      if (String(record.url).endsWith('/app/transcripts/api/segments/delete')) {
        return { status: 200, body: {
          done: record.body.segments.map((segment, index) => ({
            segment,
            trash: { id: `set_${index}`, erase_at: '2020-01-22T09:00:00Z' },
            erased: false,
          })),
          failed: [],
        } };
      }
      return { status: 200, body: { done: record.body.ids, failed: [] } };
    },
  });
  const $ = (id) => env.doc.getElementById(id);
  $('trSelectBtn').dispatchEvent({ type: 'click' });
  $('trPickAll').dispatchEvent({ type: 'change' });
  $('trPickDelete').dispatchEvent({ type: 'click' });
  $('trDeleteSegmentModalConfirm').dispatchEvent({ type: 'click' });
  await settle();
  const notice = env.notifications.at(-1);
  assert.strictEqual(notice.title, pickFill(TRASH_COPY.setReceipt.moved.title, { n: 3 }));
  const keys = pillKeys(env.doc);
  assert.strictEqual(keys.length, 0, 'what moved has left');
  assert.strictEqual(await viewIsGone(env), true);
  assert.strictEqual(env.notifications.at(-1), notice, 'the notice is still open');
  await notice.buttons.find((button) => button.label === TRASH_COPY.buttons.recover).onClick();
  assert.deepStrictEqual(pillKeys(env.doc), keys, 'recover does not draw on the view that was left');
  assert.deepStrictEqual(env.posts.at(-1).body, { ids: ['set_0', 'set_1', 'set_2'], page: 'transcripts' });
  assert.strictEqual(env.notifications.at(-1).title, pickFill(TRASH_COPY.setReceipt.recovered.title, { n: 3 }));
});

function otherDayAnswer(url, payload) {
  if (String(url).includes('20200116')) {
    return Promise.resolve({
      ok: true,
      status: 200,
      json: async () => ({
        audio: [{ start: '00:30', end: '23:30', streams: ['room'], state: 'analyzed' }],
        screen: [],
        segments: [{ key: 'only_new_day', stream: 'room', start: '11:45', end: '11:50', types: ['audio'], data_state: { audio: 'analyzed' } }],
      }),
    });
  }
  return Promise.resolve({ ok: true, status: 200, json: async () => payload });
}

test('recover from a segment delete on another transcripts day does not draw there', async () => {
  const env = await createEnvironment(undefined, 'analyzed', false, null, {
    dayAnswer: otherDayAnswer,
    postResponse: (record) => ({ status: 200, body: { done: record.body.ids, failed: [] } }),
  });
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  await env.window.confirmDeleteSegment();
  const notice = env.notifications.at(-1);
  await stepDay(env, '20200116');
  await settle();
  assert.deepStrictEqual(pillKeys(env.doc), ['room:only_new_day']);
  const reads = env.requested.length;
  await notice.buttons.find((button) => button.label === TRASH_COPY.buttons.recover).onClick();
  assert.deepStrictEqual(pillKeys(env.doc), ['room:only_new_day'], 'the day on the page is unchanged');
  assert.deepStrictEqual(env.posts.at(-1).body, { ids: ['trash_1'], page: 'transcripts' });
  assert.ok(env.requested.slice(reads).every((url) => !url.includes('20200115')), 'recover does not read the day that was left');
});

test('recover from a set delete on another transcripts day does not draw there', async () => {
  const env = await createEnvironment(undefined, 'analyzed', false, null, {
    dayAnswer: otherDayAnswer,
    postResponse: (record) => {
      if (String(record.url).endsWith('/app/transcripts/api/segments/delete')) {
        return { status: 200, body: {
          done: record.body.segments.map((segment, index) => ({
            segment,
            trash: { id: `day_${index}`, erase_at: '2020-01-22T09:00:00Z' },
            erased: false,
          })),
          failed: [],
        } };
      }
      return { status: 200, body: { done: record.body.ids, failed: [] } };
    },
  });
  const $ = (id) => env.doc.getElementById(id);
  $('trSelectBtn').dispatchEvent({ type: 'click' });
  $('trPickAll').dispatchEvent({ type: 'change' });
  $('trPickDelete').dispatchEvent({ type: 'click' });
  $('trDeleteSegmentModalConfirm').dispatchEvent({ type: 'click' });
  await settle();
  const notice = env.notifications.at(-1);
  await stepDay(env, '20200116');
  await settle();
  assert.deepStrictEqual(pillKeys(env.doc), ['room:only_new_day']);
  const reads = env.requested.length;
  await notice.buttons.find((button) => button.label === TRASH_COPY.buttons.recover).onClick();
  assert.deepStrictEqual(pillKeys(env.doc), ['room:only_new_day'], 'the day on the page is unchanged');
  assert.deepStrictEqual(env.posts.at(-1).body, { ids: ['day_0', 'day_1', 'day_2'], page: 'transcripts' });
  assert.ok(env.requested.slice(reads).every((url) => !url.includes('20200115')));
});

test('dispose takes back the listeners, timers, observers and globals the view added', async () => {
  const env = await createEnvironment();
  const globals = ['closeDeleteSegmentModal', 'confirmDeleteSegment', 'selectLocationSegment'];
  assert.ok(globals.every((name) => typeof env.window[name] === 'function'));
  const held = env.view.ctx.held();
  assert.ok(held.listeners > 0 && held.observers > 0, 'the view added to the page');
  env.window.SolViews.dispose();
  const after = env.view.ctx.held();
  assert.deepStrictEqual({ ...after }, { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 });
  assert.ok(globals.every((name) => env.window[name] === undefined), 'its globals are gone');
  for (const type of ['popstate', 'hashchange', 'click', 'pagehide', 'resize', 'scroll', 'pointermove', 'pointerup']) {
    assert.strictEqual((env.windowListeners[type] || []).length, 0, `no ${type} listener on the window`);
  }
  assert.strictEqual(env.intervals.size, 0, 'no timer left');
});

// ----- Messages and transcripts -----
// Synthetic segments shaped like the day route's saved conversations.
function conversationSegments() {
  return [
    { key: '100000_300', stream: 'import.text', start: '10:00', end: '10:05', types: ['audio'], data_state: { audio: 'analyzed' },
      item: { kind: 'transcripts', source: 'imported' },
      conversation_items: [{ file: 'conversation_transcript.jsonl', day: '20200115', source: 'imported', content_kind: 'transcripts' }] },
    { key: '100200_300', stream: 'import.text', start: '10:02', end: '10:07', types: ['messages'], data_state: { messages: 'analyzed' },
      item: { kind: 'transcripts', source: 'imported' },
      conversation_items: [{ file: 'conversation_transcript.jsonl', day: '20200115', untimed: true, source: 'imported', content_kind: 'messages' }] },
    { key: '130400_300', stream: 'import.text', start: '13:04', end: '13:09', types: ['conversation'], data_state: { conversation: 'analyzed' },
      item: { kind: 'transcripts', source: 'imported' },
      conversation_items: [{ file: 'conversation_transcript.jsonl', day: '20200115', untimed: true, source: 'imported', conversation_state: 'unresolved', reason_code: 'original_missing' }] },
    { key: '183100_300', stream: 'import.chatgpt', start: '18:31', end: '18:36', types: ['messages'], data_state: { messages: 'analyzed' },
      conversation_items: [{ file: 'conversation_transcript.jsonl', day: '20200115', first_sent_at: '2020-01-16T01:31:05Z', last_sent_at: '2020-01-16T01:44:00Z', source: 'ChatGPT', content_kind: 'messages' }] },
  ];
}

async function conversationEnvironment(url = 'https://journal.example/app/transcripts/20200115', segments = conversationSegments()) {
  return createEnvironment(url, 'analyzed', false, segments, {
    postResponse: () => ({ status: 200, body: { imports: [] } }),
    journalFormat: seededJournalFormat({ 'import.text': 'text label', 'import.chatgpt': 'chat label' }),
    journalClock: seededJournalClock('America/Denver'),
  });
}

function dayRows(doc) {
  return doc.querySelectorAll('.tr-day-imports button').map(button => button.textContent);
}

test('the day switch shows only on days with messages, filters by kind, and lives in the address', async () => {
  const env = await conversationEnvironment();
  const fmt = env.window.JournalFormat;
  const nav = env.doc.querySelector('.tr-show');
  assert.ok(nav && !nav.hidden, 'a day holding messages shows the switch');
  assert.equal(nav.querySelector('[aria-current="page"]').dataset.show, 'everything');
  const date = fmt.filedDay('20200115');
  const rows = dayRows(env.doc);
  assert.equal(rows.length, 4, rows.join(' | '));
  // An item with no send time reads by date, never by the time it was filed.
  assert.ok(rows.some(row => row.includes(fmt.conversationItem({ content_kind: 'messages', source: 'imported' })) && row.includes(date)), rows.join(' | '));
  assert.ok(rows.some(row => row.includes(fmt.conversationItem({ conversation_state: 'unresolved', source: 'imported' }))), rows.join(' | '));
  // A chat with send times reads by them, on the journal's clock.
  assert.ok(rows.some(row => row.includes(fmt.conversationItem({ content_kind: 'messages', source: 'ChatGPT' })) && row.includes(`${env.window.JournalFormat.clockSpan(readerTime(env, '18:31'), readerTime(env, '18:44'))}`)), rows.join(' | '));
  assert.ok(!rows.some(row => row.includes('10:02')), 'an untimed message never shows its filing time');

  nav.querySelector('[data-show="messages"]').dispatchEvent({ type: 'click', preventDefault() {} });
  assert.equal(new URLSearchParams(env.window.location.search).get('show'), 'messages');
  assert.equal(nav.querySelector('[aria-current="page"]').dataset.show, 'messages');
  assert.equal(dayRows(env.doc).length, 2, dayRows(env.doc).join(' | '));
  const leftOut = env.doc.querySelector('.tr-day-left-out');
  assert.ok(leftOut, 'the conversation the journal cannot place is named under a filter');
  const back = leftOut.querySelector('a');
  assert.ok(back && !back.getAttribute('href').includes('show='), back && back.getAttribute('href'));
  const transcriptPill = getZoomPills(env.doc).find(pill => pill.dataset.key === '100000_300');
  assert.ok(transcriptPill.classList.contains('tr-show-dim'), 'left-out blocks stay, drawn faintly');

  nav.querySelector('[data-show="transcripts"]').dispatchEvent({ type: 'click', preventDefault() {} });
  assert.equal(dayRows(env.doc).length, 1);
  assert.ok(!transcriptPill.classList.contains('tr-show-dim'));

  env.history.back();
  await env.flushHashchanges();
  assert.equal(nav.querySelector('[aria-current="page"]').dataset.show, 'messages', 'back undoes the switch');
  back.dispatchEvent({ type: 'click', preventDefault() {} });
  assert.equal(new URLSearchParams(env.window.location.search).get('show'), null);
  assert.equal(dayRows(env.doc).length, 4);
  assert.equal(env.doc.querySelector('.tr-day-left-out'), null);
});

test('the day switch stays away from a day without messages, whatever the address says', async () => {
  const plain = [{ key: '115000_300', stream: 'room', start: '11:50', end: '11:55', types: ['audio'], data_state: { audio: 'analyzed' } }];
  const env = await conversationEnvironment('https://journal.example/app/transcripts/20200115?show=messages', plain);
  assert.ok(env.doc.querySelector('.tr-show').hidden);
  assert.ok(!getZoomPills(env.doc)[0].classList.contains('tr-show-dim'));
});

test('a message reads as who, to whom and when, and an unsent time stays off', async () => {
  const env = await conversationEnvironment();
  const seg = conversationSegments()[1];
  env.doc.querySelectorAll('.tr-day-imports button').find(button => button.textContent.includes(env.window.JournalFormat.filedDay('20200115'))
    && button.textContent.includes(env.window.JournalFormat.conversationItem(seg.conversation_items[0]))).dispatchEvent({ type: 'click' });
  const message = (author, to, text, index) => ({ type: 'transcript', time: null, timestamp: null, speaker: author, text,
    message: { file: 'conversation_transcript.jsonl', turn_id: `conversation_transcript.jsonl#${index}-x`, author, to, blocks: [{ kind: 'paragraph', start: 0, end: Buffer.byteLength(text) }] } });
  await env.releasePendingSegmentGets('analyzed', {
    item: seg.item, conversation_items: seg.conversation_items, data_state: { messages: 'analyzed' },
    chunks: [
      message('Theo Park', ['Everyone'], 'link to the shelf quote is in the shared folder', 0),
      message('Theo Park', ['Mira Alder'], "I think it's 16x20", 1),
    ],
  });
  const pane = env.doc.querySelector('#tr-tabpanel-transcript');
  const entries = pane.querySelectorAll('.tr-msg');
  assert.equal(entries.length, 2, pane.innerHTML);
  assert.equal(entries[0].querySelector('.tr-msg-who b').textContent, 'Theo Park');
  assert.equal(entries[0].querySelector('time'), null, 'no send time from a clock-only source');
  assert.equal(entries[0].querySelector('.tr-msg-to').textContent, env.window.JournalI18n.render('journal.window.transcripts.message.to.everyone'));
  assert.equal(entries[1].querySelector('.tr-msg-to').textContent,
    env.window.JournalI18n.render('journal.window.transcripts.message.to.only', [['recipient', 'Mira Alder']]));
  assert.equal(pane.querySelectorAll('[data-speaker-slot]').length, 0, 'a message carries no voice controls');
  assert.equal(env.doc.querySelector('.tr-title').textContent, env.window.JournalFormat.conversationItem(seg.conversation_items[0]));
  assert.equal(env.doc.querySelector('#trTabs').classList.contains('visible'), false);
  // The delete confirm lists what the segment holds: its messages.
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  const parts = env.doc.querySelectorAll('#trDeleteSegmentModalBody .tr-delete-segment-list li').map(li => li.textContent);
  assert.deepStrictEqual(parts, [TRASH_COPY.parts.messages, TRASH_COPY.parts.analysis]);
});

test('a search opens a long message at its passage, folded behind its word count', async () => {
  const seg = conversationSegments()[3];
  const before = 'é '.repeat(40) + 'earlier words here.';
  const passage = 'The shelves arrive Tuesday.';
  const text = `${before}\n\n> is the bottom deck hot?\n\n${passage}\n\n\`\`\`\ncone 6 hold 15m\n\`\`\``;
  const bytes = (value) => Buffer.byteLength(value);
  const p2 = bytes(`${before}\n\n> is the bottom deck hot?\n\n`);
  const blocks = [
    { kind: 'paragraph', start: 0, end: bytes(before) },
    { kind: 'quote', start: bytes(`${before}\n\n`), end: bytes(`${before}\n\n> is the bottom deck hot?`) },
    { kind: 'paragraph', start: p2, end: p2 + bytes(passage) },
    { kind: 'code', start: p2 + bytes(passage) + 2, end: bytes(text) },
  ];
  const turn = 'conversation_transcript.jsonl#1-abc';
  const url = `https://journal.example/app/transcripts/20200115?stream=import.chatgpt&turn=${encodeURIComponent(turn)}&at=${p2 + 4}#${seg.key}/transcript`;
  const env = await conversationEnvironment(url);
  await env.releasePendingSegmentGets('analyzed', {
    conversation_items: seg.conversation_items, data_state: { messages: 'analyzed' },
    chunks: [
      { type: 'transcript', time: '18:31:05', timestamp: 0, speaker: 'You', text: 'hello',
        message: { file: 'conversation_transcript.jsonl', turn_id: 'conversation_transcript.jsonl#0-a', sent_at: '2020-01-16T01:31:05Z', is_owner: true, role: 'user', blocks: [{ kind: 'paragraph', start: 0, end: 5 }] } },
      { type: 'transcript', time: '18:44:00', timestamp: 0, speaker: 'You', text,
        message: { file: 'conversation_transcript.jsonl', turn_id: turn, sent_at: '2020-01-16T01:44:00Z', is_owner: true, role: 'user', truncated: true, blocks } },
    ],
  });
  const pane = env.doc.querySelector('#tr-tabpanel-transcript');
  const entry = pane.querySelectorAll('.tr-msg').find(el => el.dataset.turnId === turn);
  assert.ok(entry, pane.innerHTML);
  assert.ok(entry.classList.contains('tr-entry-active'));
  assert.equal(entry.querySelector('.tr-msg-who b').textContent, env.window.JournalI18n.render('journal.window.transcripts.message.you'), 'the owner reads as you only from is_owner');
  assert.equal(entry.querySelector('time').textContent, readerTime(env, '18:44'));
  const words = 40 + 3 + 6; // "é" ×40, "earlier words here.", "> is the bottom deck hot?"
  assert.equal(entry.querySelector('.tr-msg-fold span').textContent,
    env.window.JournalI18n.render('journal.window.transcripts.message.words.before', [['words_quantity', words], ['words', String(words)]]));
  assert.ok(entry.querySelector('.tr-msg-passage').textContent.startsWith(passage), entry.querySelector('.tr-msg-passage').textContent);
  assert.ok(entry.querySelector('.tr-msg-earlier').hidden);
  assert.ok(entry.querySelector('.tr-msg-quote'), 'a quote keeps its block');
  assert.ok(!entry.querySelector('.tr-msg-code').textContent.includes('```'), 'fences are delimiters, not contents');
  assert.ok(entry.querySelector('.tr-msg-cut'), 'a source cut says the rest was not kept');
  assert.ok(pane.innerHTML.includes(env.window.JournalI18n.renderHtml('journal.window.transcripts.message.truncated')));
  entry.querySelector('.tr-msg-unfold').dispatchEvent({ type: 'click' });
  assert.ok(!entry.querySelector('.tr-msg-earlier').hidden);
  assert.equal(entry.querySelector('.tr-msg-fold'), null);
});

test('a match without an offset opens the turn and promises no passage', async () => {
  const seg = conversationSegments()[3];
  const turn = 'conversation_transcript.jsonl#0-a';
  const env = await conversationEnvironment(`https://journal.example/app/transcripts/20200115?stream=import.chatgpt&turn=${encodeURIComponent(turn)}#${seg.key}/transcript`);
  await env.releasePendingSegmentGets('analyzed', {
    conversation_items: seg.conversation_items, data_state: { messages: 'analyzed' },
    chunks: [{ type: 'transcript', time: null, timestamp: null, speaker: 'Mira', text: 'one two three',
      message: { file: 'conversation_transcript.jsonl', turn_id: turn, author: 'Mira', blocks: [{ kind: 'paragraph', start: 0, end: 13 }] } }],
  });
  const entry = env.doc.querySelector('#tr-tabpanel-transcript .tr-msg');
  assert.ok(entry.classList.contains('tr-entry-active'));
  assert.equal(entry.querySelector('.tr-msg-fold'), null);
  assert.equal(entry.querySelector('.tr-msg-cut'), null);
});

// Ten messages, the last with a file in the message it answers, opened from an address.
const LINKED_FILE = 'f'.repeat(64);
const linkedTurn = (n) => `conversation_transcript.jsonl#${n}-a`;
async function openLinkedMessage(link, options = {}) {
  const seg = { ...conversationSegments()[3], stream: 'import.email' };
  const text = 'first words here.\n\nthe linked words.';
  const second = text.indexOf('the linked');
  const blocks = [{ kind: 'paragraph', start: 0, end: second - 2 }, { kind: 'paragraph', start: second, end: text.length }];
  const payload = {
    conversation_items: seg.conversation_items, data_state: { messages: 'analyzed', ...options.data_state },
    audio_speech: options.audio_speech, md_files: { notes: 'a pier at dusk' },
    chunks: Array.from({ length: 10 }, (_, n) => ({
      type: 'transcript', time: '18:31:05', timestamp: n, speaker: 'Mira', text,
      message: { file: 'conversation_transcript.jsonl', turn_id: linkedTurn(n), author: 'Mira', blocks, sent_at: options.sentAt?.[n],
        ...(n === 9 ? { reply_to: { author: 'Ada', text: 'see the plan', attachments: [{ name: 'plan.png', item_ref: LINKED_FILE }] } } : {}) },
    })),
  };
  // Bringing a line into view does nothing while its pane is hidden.
  const scrolled = [];
  const mockScroll = Element.prototype.scrollIntoView;
  Element.prototype.scrollIntoView = function scrollIntoView() {
    scrolled.push({ el: this, shown: Boolean(this.closest('.tr-tab-pane')?.classList.contains('active') && !this.closest('.tr-msg').hidden) });
    this.ownerDocument.getElementById('trContent').scrollTop = 777;
  };
  const restore = () => { Element.prototype.scrollIntoView = mockScroll; };
  try {
    const env = await createEnvironment(`https://journal.example/app/memories/20200115?view=list&from=1080&stream=import.email&${link}#${seg.key}/${options.place?.entry.tab || 'transcript'}${options.moment || ''}`, 'analyzed', false, [seg, recordingAt('184500_300', '18:45', '18:50')], {
      place: options.place, journalFormat: seededJournalFormat({ 'import.email': 'mail label' }), journalClock: seededJournalClock('America/Denver'),
    });
    env.reader = env.doc.getElementById('trContent');
    const focused = env.doc.activeElement;
    await env.releasePendingSegmentGets('analyzed', payload);
    await settle();
    const all = (what) => env.doc.querySelectorAll(`#tr-tabpanel-transcript ${what}`);
    return { env, payload, scrolled, restore, focused, all, last: () => all('.tr-msg').at(-1), more: () => all('.tr-entry-more')[0] };
  } catch (error) {
    restore();
    throw error;
  }
}

test('a search link brings a message the list holds back into view, once its pane shows', async () => {
  const at = `turn=${encodeURIComponent(linkedTurn(9))}&at=${'first words here.\n\n'.length + 4}`;
  const page = await openLinkedMessage(at);
  try {
    assert.strictEqual(page.more().getAttribute('aria-expanded'), 'true');
    assert.ok(!page.last().hidden);
    assert.ok(page.last().classList.contains('tr-entry-active'));
    assert.deepStrictEqual(page.scrolled.map(({ el, shown }) => [el === page.last().querySelector('.tr-msg-passage'), shown]), [[true, true]]);
    assert.ok(page.last().querySelector('.tr-msg-earlier').hidden, 'the words before the passage stay folded');
    assert.strictEqual(page.env.reader.scrollTop, 777, 'nothing moves the reader after it');
    assert.strictEqual(page.env.doc.activeElement, page.focused, 'focus stays where it was');
    assert.ok(page.env.window.location.search.endsWith(at), 'the address keeps the message');

    // Another tab and back is where the owner is now.
    page.env.doc.querySelectorAll('#trTabs .tr-tab').forEach((tab) => click(tab));
    openTab(page.env, 'transcript');
    assert.strictEqual(page.scrolled.length, 1);

    // So is another entry, and this one again from the list.
    const drawn = async (key) => {
      await page.env.releasePendingSegmentGets('analyzed', key === '183100_300' ? page.payload : undefined);
      await settle();
    };
    for (const key of ['184500_300', '183100_300']) {
      click(memoryRows(page.env).find((row) => row.dataset.row.includes(key)));
      await drawn(key);
    }
    assert.strictEqual(page.more().getAttribute('aria-expanded'), 'false');
    assert.strictEqual(page.scrolled.length, 1);
    assert.strictEqual(page.env.reader.scrollTop, 0);

    // The browser's own Back to the address follows it again.
    for (const key of ['184500_300', '183100_300']) {
      page.env.history.back();
      await page.env.flushHashchanges();
      await drawn(key);
    }
    assert.ok(!page.last().hidden);
    assert.strictEqual(page.scrolled.length, 2);
    assert.ok(page.scrolled[1].shown);
  } finally {
    page.restore();
  }
});

test('a moment in the address is what it opens at, whatever message it names', async () => {
  const page = await openLinkedMessage(`turn=${encodeURIComponent(linkedTurn(9))}`, { moment: '/183105', sentAt: { 1: '2020-01-16T01:31:05Z' } });
  page.restore();
  assert.ok(page.all('.tr-msg')[1].classList.contains('tr-entry-active'), 'the message sent then is found');
  assert.ok(page.scrolled.every(({ el }) => !page.last().contains(el)));
  assert.strictEqual(page.more().getAttribute('aria-expanded'), 'false');
});

test('a link to a post far down opens its file, in view', async () => {
  const id = 'e'.repeat(64);
  const seg = { key: '101600_300', stream: 'import.facebook', start: '10:16', end: '10:21', types: ['markdown'], data_state: { markdown: 'analyzed' } };
  const scrolled = [];
  const mockScroll = Element.prototype.scrollIntoView;
  Element.prototype.scrollIntoView = function scrollIntoView() { scrolled.push(this); };
  try {
    const env = await createEnvironment(`https://journal.example/app/memories/20200115?stream=import.facebook&item=${id}#${seg.key}/transcript`, 'analyzed', false, [seg]);
    await env.releasePendingSegmentGets('analyzed', {
      data_state: seg.data_state,
      chunks: Array.from({ length: 10 }, (_, n) => ({
        type: 'markdown', time: '10:16:00', timestamp: n, markdown: `post ${n}`, source_ref: { filename: 'social_transcript.md' },
        attachments: n === 9 ? [{ name: 'picture', mime: 'image/jpeg', state: 'ready', kind: 'photos', item_ref: id, attachment_id: id }] : [],
      })),
    });
    await settle();
    const file = env.doc.querySelector('#tr-tabpanel-transcript .tr-msg-doc-link');
    assert.ok(!file.closest('.tr-entry').hidden);
    assert.strictEqual(file.getAttribute('aria-expanded'), 'true');
    assert.strictEqual(scrolled.length, 1);
    assert.strictEqual(scrolled[0], file);
  } finally {
    Element.prototype.scrollIntoView = mockScroll;
  }
});

test('a link to a file in a quoted message opens the quote and the file, in view', async () => {
  const page = await openLinkedMessage(`item=${LINKED_FILE}`);
  try {
    const file = page.last().querySelector('.tr-msg-doc-link');
    assert.ok(!page.last().hidden);
    assert.strictEqual(page.last().querySelector('.tr-msg-reply').open, true);
    assert.strictEqual(file.getAttribute('aria-expanded'), 'true');
    assert.deepStrictEqual(page.scrolled.map(({ el, shown }) => [el === file, shown]), [[true, true]]);
  } finally {
    page.restore();
  }
});

test('coming back to a linked message moves nothing, and a list closed again stays closed', async () => {
  const link = `turn=${encodeURIComponent(linkedTurn(9))}`;
  const first = await openLinkedMessage(link);
  first.restore();
  const { state } = first.env.left();
  assert.strictEqual(state.entry.all, true);
  for (const all of [true, false]) {
    const back = await openLinkedMessage(link, { place: { ...state, entry: { ...state.entry, all } } });
    back.restore();
    assert.strictEqual(back.scrolled.length, 0);
    assert.strictEqual(back.more().getAttribute('aria-expanded'), String(all));
    assert.strictEqual(back.last().hidden, !all);
    assert.ok(back.last().classList.contains('tr-entry-active'));
  }

  // Left on a tab with no list to close, the message is still to be found.
  openTab(first.env, 'md-notes');
  const elsewhere = first.env.left().state;
  assert.deepStrictEqual([elsewhere.entry.tab, elsewhere.entry.all], ['md-notes', false]);
  const back = await openLinkedMessage(link, { place: elsewhere });
  try {
    assert.strictEqual(back.all('.tr-msg').length, 0);
    openTab(back.env, 'transcript');
    assert.ok(!back.last().hidden);
    assert.deepStrictEqual(back.scrolled.map(({ shown }) => shown), [true]);
  } finally {
    back.restore();
  }
});

for (const closed of [false, true]) test(`a linked message drawn again ${closed ? 'stays behind a list the owner closed' : 'stays in view'}`, async () => {
  const page = await openLinkedMessage(`turn=${encodeURIComponent(linkedTurn(9))}`, {
    data_state: { audio: 'analyzing' },
    audio_speech: { schema_version: 1, primary_source_id: 'mic_audio.wav', sources: [samplePendingSource()], retarget_options: [] },
  });
  try {
    if (closed) click(page.more());
    // In its pane while words are on their way, then with every pane once there are none.
    const panel = () => page.env.doc.getElementById('tr-tabpanel-transcript');
    for (const [audio, audio_speech] of [['analyzing', page.payload.audio_speech], ['analyzed', undefined]]) {
      const drawn = page.last();
      const pane = panel();
      const poll = [...page.env.intervals.values()].map((fn) => fn());
      await page.env.releasePendingSegmentGets('analyzed', { ...page.payload, audio_speech, data_state: { messages: 'analyzed', audio } });
      await Promise.all(poll);
      await settle();
      assert.notStrictEqual(page.last(), drawn, `drawn again, ${audio}`);
      assert.strictEqual(panel() === pane, audio === 'analyzing', `the pane itself, ${audio}`);
      assert.strictEqual(page.last().hidden, closed, audio);
      assert.ok(page.last().classList.contains('tr-entry-active'));
    }
    assert.strictEqual(page.scrolled.length, 1);
  } finally {
    page.restore();
  }
});

test('a conversation the journal cannot place says so, with one reason per code', async () => {
  for (const [code, id] of [
    ['original_missing', 'journal.window.transcripts.conversation.reason.original.missing'],
    ['insufficient_evidence', 'journal.window.transcripts.conversation.reason.insufficient.evidence'],
    ['origin_unknown', 'journal.window.transcripts.conversation.reason.origin.unknown'],
  ]) {
    const segs = conversationSegments();
    segs[2].conversation_items[0].reason_code = code;
    const env = await conversationEnvironment(`https://journal.example/app/transcripts/20200115?stream=import.text#${segs[2].key}/transcript`, segs);
    await env.releasePendingSegmentGets('analyzed', {
      item: segs[2].item, conversation_items: segs[2].conversation_items, data_state: { conversation: 'analyzed' },
      chunks: [{ type: 'transcript', time: null, timestamp: null, speaker: 'Mira', text: 'are we still on for saturday' }],
    });
    const pane = env.doc.querySelector('#tr-tabpanel-transcript');
    assert.ok(pane.innerHTML.includes(env.window.JournalI18n.renderHtml('journal.window.transcripts.conversation.unresolved')), pane.innerHTML);
    assert.ok(pane.innerHTML.includes(env.window.JournalI18n.renderHtml(id)), code);
    for (const other of ['original.missing', 'insufficient.evidence', 'origin.unknown'].map(key => `journal.window.transcripts.conversation.reason.${key}`).filter(key => key !== id)) {
      assert.ok(!pane.innerHTML.includes(env.window.JournalI18n.renderHtml(other)), `${code} shows only its own reason`);
    }
    assert.ok(pane.innerHTML.includes('are we still on for saturday'));
    assert.equal(pane.querySelectorAll('.tr-msg').length, 0, 'an unplaced conversation is not read as messages');
  }
});

test('also at this time links timed overlapping items, and never an item with no send time', async () => {
  const segs = conversationSegments();
  segs[3] = { ...segs[3], key: '100100_300', start: '10:01', end: '10:06',
    conversation_items: [{ ...segs[3].conversation_items[0], first_sent_at: '2020-01-15T17:01:00Z', last_sent_at: '2020-01-15T17:03:00Z' }] };
  const env = await conversationEnvironment(`https://journal.example/app/transcripts/20200115?stream=import.text#${segs[0].key}/transcript`, segs);
  await env.releasePendingSegmentGets('analyzed', {
    item: segs[0].item, conversation_items: segs[0].conversation_items, data_state: { audio: 'analyzed' },
    chunks: [{ type: 'transcript', time: '00:00:02.000', timestamp: null, speaker: 'Mira Alder', text: 'Morning.' }],
  });
  const also = env.doc.querySelector('#tr-tabpanel-transcript .tr-also');
  assert.ok(also, env.doc.querySelector('#tr-tabpanel-transcript').innerHTML);
  const links = also.querySelectorAll('a');
  assert.deepStrictEqual(links.map(link => link.dataset.alsoKey), ['100100_300'], 'the untimed sidebar has no time to overlap');
  assert.ok(links[0].textContent.includes(`${env.window.JournalFormat.clockSpan(readerTime(env, '10:01'), readerTime(env, '10:03'))}`), links[0].textContent);
  assert.ok(env.doc.querySelector('#tr-tabpanel-transcript').innerHTML.includes(`>${readerTime(env, '00:00:02')}<`), 'a cue clock shows seconds');
});

for (const linkedFile of ['sent', 'answered']) test(`a selected email opens its ${linkedFile} attachment from search and returns to the exchange`, async () => {
  const linkedId = (linkedFile === 'answered' ? 'c' : 'a').repeat(64);
  const emailSeg = {
    key: '101600_300',
    stream: 'import.email',
    start: '10:16',
    end: '10:21',
    types: ['transcript'],
    data_state: { messages: 'analyzed' },
    conversation_items: [{
      file: 'conversation_transcript.jsonl',
      day: '20200115',
      first_sent_at: '2020-01-15T17:16:00Z',
      last_sent_at: '2020-01-15T17:16:00Z',
      source: 'email',
      content_kind: 'messages',
      turn_count: 1,
    }],
  };
  const body = "Yes, the afternoon works.\n\nMaybe this line was quoted.";
  const p1End = Buffer.byteLength('Yes, the afternoon works.');
  const qStart = Buffer.byteLength('Yes, the afternoon works.\n\n');
  const qEnd = Buffer.byteLength(body);
  const env = await conversationEnvironment(
    `https://journal.example/app/transcripts/20200115?stream=import.email&item=${linkedId}&ref=keep#101600_300/transcript`,
    [emailSeg]
  );
  await env.releasePendingSegmentGets('analyzed', {
    conversation_items: emailSeg.conversation_items,
    data_state: { messages: 'analyzed' },
    chunks: [{
      type: 'transcript',
      time: '10:16:00',
      timestamp: 0,
      speaker: 'You',
      text: body,
      message: {
        file: 'conversation_transcript.jsonl',
        turn_id: 'conversation_transcript.jsonl#0-e1',
        sent_at: '2020-01-15T17:16:00Z',
        is_owner: true,
        to: ['Casey'],
        cc: ['Lee'],
        subject: 'Thursday meeting',
        blocks: [
          { kind: 'paragraph', start: 0, end: p1End },
          { kind: 'possible_quote', start: qStart, end: qEnd },
        ],
        forwarded: [{
          from: 'Jordan',
          subject: 'Room schedule',
          text: 'Room seven is free at two.',
          truncated: true,
          cut_chars: 420,
          blocks: [{ kind: 'paragraph', start: 0, end: Buffer.byteLength('Room seven is free at two.') }],
        }],
        reply_to: {
          author: 'Casey',
          sent_at: '2020-01-14T23:20:00Z',
          text: 'Could we meet on Thursday afternoon?',
          truncated: true,
          cut_chars: 1200,
          blocks: [{ kind: 'paragraph', start: 0, end: Buffer.byteLength('Could we meet on Thursday afternoon?') }],
          attachments: [{ name: 'floorplan.png', inline: true, item_ref: 'c'.repeat(64) }],
        },
        attachments: [
          { name: 'agenda.pdf', item_ref: 'a'.repeat(64), mailbox_reference: { account: 'owner@example.test', gm_thrid: '2748' } },
          { name: 'site-photo.jpg', state: 'ambiguous', attachment_id: 'b'.repeat(64) },
          { name: 'scan.pdf', state: 'reader_unavailable', attachment_id: 'd'.repeat(64) },
        ],
      },
    }],
  });
  assert.strictEqual(
    env.doc.querySelector('.tr-title').textContent,
    env.window.JournalFormat.conversationItem(emailSeg.conversation_items[0]),
  );
  assert.ok(
    env.doc.querySelector('.tr-title').textContent.includes(
      env.window.JournalI18n.render('journal.window.shared.import.item.kind.message'),
    ),
    'single-turn email uses singular message label',
  );
  const pane = env.doc.querySelector('#tr-tabpanel-transcript');
  const entry = pane.querySelector('.tr-msg');
  assert.ok(entry, pane.innerHTML);
  assert.strictEqual(
    entry.querySelector('.tr-msg-to').textContent,
    env.window.JournalI18n.render('journal.window.transcripts.message.to.cc', [['recipients', 'Casey'], ['cc', 'Lee']]),
  );
  assert.strictEqual(entry.querySelector('.tr-msg-subject').textContent, 'Thursday meeting');
  const pq = entry.querySelector('.tr-msg-possible-quote');
  assert.ok(pq, 'uncertain span renders as a folded possible_quote disclosure');
  assert.strictEqual(pq.querySelector('summary').textContent, env.window.JournalI18n.render('journal.window.transcripts.message.possible.quote'));
  assert.ok(pq.textContent.includes('Maybe this line was quoted.'));
  const fwd = entry.querySelector('.tr-msg-forwarded');
  assert.ok(fwd, 'forwarded block renders beside owner comment');
  assert.ok(fwd.textContent.includes('Room seven is free at two.'));
  assert.ok(fwd.querySelector('.tr-msg-cut'), 'truncated forwarded block shows cut count');
  const reply = entry.querySelector('.tr-msg-reply');
  assert.ok(reply, 'reply_to renders inside a collapsed disclosure');
  assert.strictEqual(reply.open === true, linkedFile === 'answered', 'a search link into the quoted message opens its fold');
  assert.ok(reply.querySelector('summary').textContent.includes('Casey'));
  assert.ok(reply.textContent.includes('Could we meet on Thursday afternoon?'));
  assert.ok(reply.querySelector('.tr-msg-cut'), 'truncated reply_to shows cut count');
  const docLinks = entry.querySelectorAll('.tr-msg-doc-link');
  assert.strictEqual(docLinks.length, 2, 'the sent and answered files each have their own link');
  const fileButton = docLinks.find(button => button.dataset.itemRef === linkedId);
  assert.ok(entry.querySelectorAll('a').some(link => link.getAttribute('href') === 'https://mail.google.com/mail/?authuser=owner%40example.test#all/abc'));
  assert.ok(entry.textContent.includes('agenda.pdf'));
  assert.ok(entry.textContent.includes('site-photo.jpg'));
  await new Promise(resolve => setImmediate(resolve));
  const opened = fileButton.closest('li').querySelector('.tr-msg-item');
  assert.strictEqual(fileButton.getAttribute('aria-expanded'), 'true');
  assert.strictEqual(fileButton.textContent, env.window.JournalI18n.render('journal.window.sources.selective.action.hide'));
  assert.strictEqual(opened.querySelector('pre').textContent, 'literal <example> attachment');
  assert.ok(opened.querySelector('a').href.endsWith('/original'));
  assert.strictEqual(opened.querySelector('a').textContent, env.window.JournalI18n.render('journal.window.sources.email.file.action.download'));
  const historyLength = env.history.length;
  const close = linkedFile === 'answered' ? fileButton : opened.querySelector('button');
  close.dispatchEvent({ type: 'click' });
  assert.strictEqual(fileButton.getAttribute('aria-expanded'), 'false');
  assert.strictEqual(fileButton.textContent, env.window.JournalI18n.render('journal.window.transcripts.show.label'));
  assert.strictEqual(env.doc.activeElement, fileButton);
  assert.strictEqual(env.history.length, historyLength);
  assert.strictEqual(env.window.location.search, '?stream=import.email&ref=keep');
  assert.strictEqual(env.window.location.hash, '#101600_300/transcript');
  assert.strictEqual(entry.querySelector('.tr-msg-item'), null);
  const deferredPdf = entry.querySelectorAll('li').find(row => row.textContent.includes('scan.pdf'));
  assert.ok(deferredPdf.textContent.includes(env.window.JournalI18n.renderHtml('journal.window.sources.email.file.state.reader.unavailable')));
  assert.strictEqual(deferredPdf.querySelector('button'), null);
  const importButton = entry.querySelector('.tr-msg-import');
  assert.strictEqual(importButton.textContent, env.window.JournalI18n.render('journal.window.sources.email.file.action.bring.in'));
  importButton.dispatchEvent({ type: 'click' });
  await new Promise(resolve => setImmediate(resolve));
  const imported = env.posts.find(record => record.url === '/app/sources/api/email/attachment');
  assert.deepStrictEqual(imported.body, { day: '20200115', segment: '101600_300', item_id: 'b'.repeat(64) });
  assert.ok(!env.requested.some(url => url.startsWith('https://mail.google.com/')));
  // Single-turn email delete confirm names singular message, and never adds file-import text.
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  const parts = env.doc.querySelectorAll('#trDeleteSegmentModalBody .tr-delete-segment-list li').map(li => li.textContent);
  assert.deepStrictEqual(parts, [TRASH_COPY.parts.message, TRASH_COPY.parts.analysis]);
  assert.strictEqual(env.doc.querySelectorAll('#trDeleteSegmentModalBody .tr-delete-import').length, 0);
});

test('a Facebook post lists its pictures, opens the read one, and offers no email retry', async () => {
  const id = 'a'.repeat(64);
  const seg = {
    key: '101600_300', stream: 'import.facebook', start: '10:16', end: '10:21',
    types: ['markdown'], data_state: { markdown: 'analyzed' },
  };
  const env = await conversationEnvironment(
    `https://journal.example/app/transcripts/20200115?stream=import.facebook&item=${id}#101600_300/transcript`,
    [seg]
  );
  const picture = (name, more) => ({ name, mime: 'image/jpeg', sender: 'Ada Example', post: 0, ...more });
  await env.releasePendingSegmentGets('analyzed', {
    data_state: { markdown: 'analyzed' },
    chunks: [{
      type: 'markdown', time: '10:16:00', timestamp: 0, markdown: 'Three ferries.',
      source_ref: { filename: 'social_transcript.md' },
      attachments: [
        picture('Ada Example · post · 10:16', { state: 'ready', kind: 'photos', item_ref: id, attachment_id: id }),
        picture('second', { state: 'pending', wait: 'blocked', thinking_off: true, attachment_id: 'b'.repeat(64) }),
        picture('third', { state: 'failed', attachment_id: 'c'.repeat(64) }),
      ],
    }],
  });
  await new Promise(resolve => setImmediate(resolve));
  const pane = env.doc.querySelector('#tr-tabpanel-transcript');
  const rows = pane.querySelectorAll('.tr-msg-attachments li');
  assert.strictEqual(rows.length, 3, pane.innerHTML);
  const open = pane.querySelector('.tr-msg-doc-link');
  assert.strictEqual(open.dataset.itemUrl, `/app/transcripts/api/segment/20200115/import.facebook/101600_300/items/${id}`);
  assert.strictEqual(open.getAttribute('aria-expanded'), 'true', 'a search link opens its picture');
  assert.ok(rows[1].textContent.includes(env.window.JournalI18n.renderHtml('journal.window.sources.email.file.state.pending.thinking')));
  assert.ok(rows[2].textContent.includes(env.window.JournalI18n.renderHtml('journal.window.sources.email.file.state.failed')));
  assert.strictEqual(pane.querySelector('.tr-msg-import'), null);
});

test('a chat message opens its own picture in the chat it came from, and offers no email retry', async () => {
  const id = 'a'.repeat(64);
  const stream = 'import.facebook_messenger.0123456789ab';
  const seg = {
    key: '101600_300', stream, start: '10:16', end: '10:21',
    types: ['transcript'], data_state: { transcript: 'analyzed' },
  };
  const env = await conversationEnvironment(
    `https://journal.example/app/transcripts/20200115?stream=${stream}&item=${id}#101600_300/transcript`,
    [seg]
  );
  const said = (n, attachment) => ({
    type: 'transcript', time: '10:16:00', timestamp: n, speaker: 'Sam', text: `line ${n}`,
    message: {
      file: 'conversation_transcript.jsonl', turn_id: `t${n}`, author: 'Sam', is_owner: false,
      blocks: [{ type: 'text', text: `line ${n}` }],
      attachments: [{ name: 'Sam · 10:16', mime: 'image/jpeg', sender: 'Sam', ...attachment }],
    },
  });
  await env.releasePendingSegmentGets('analyzed', {
    data_state: { transcript: 'analyzed' },
    chunks: [
      said(1, { state: 'ready', kind: 'photos', item_ref: id, attachment_id: id }),
      said(2, { state: 'failed', attachment_id: 'c'.repeat(64) }),
    ],
  });
  await new Promise(resolve => setImmediate(resolve));
  const pane = env.doc.querySelector('#tr-tabpanel-transcript');
  assert.strictEqual(pane.querySelectorAll('.tr-msg-attachments li').length, 2, pane.innerHTML);
  const open = pane.querySelector('.tr-msg-doc-link');
  assert.strictEqual(open.dataset.itemUrl, `/app/transcripts/api/segment/20200115/${stream}/101600_300/items/${id}`);
  assert.strictEqual(open.getAttribute('aria-expanded'), 'true', 'a search link opens its picture');
  assert.strictEqual(pane.querySelector('.tr-msg-import'), null);
});

// Devices on the detail rail, the key above the rails, and today kept live.

const DEVICE_LABELS = {
  room: 'LABEL-A · audio', desk: 'LABEL-B', phone: 'LABEL-C', watch: 'LABEL-D', 'import.audio': 'LABEL-E',
};
const deviceFormat = () => seededJournalFormat(DEVICE_LABELS, { 'import.audio': { what: 'audio', imported: true } });
const streamHeads = (doc) => doc.querySelectorAll('#trZoomStreams .tr-zoom-stream');
const shownKinds = (doc) => doc.querySelectorAll('#trLegend [data-legend-kind]')
  .filter((item) => !item.hidden).map((item) => item.dataset.legendKind);
const audioAt = (stream, key, start, end, types = ['audio']) => (
  { key, stream, start, end, types, data_state: Object.fromEntries(types.map((type) => [type, 'analyzed'])) }
);

// The journal's clock with 2020-01-15 12:30 as its now, so the harness day is today.
function clockAt(day = 15) {
  const clock = seededJournalClock('UTC');
  clock.setNow(() => Date.UTC(2020, 0, day, 12, 30));
  return clock;
}

const TODAY_SEGMENTS = [
  audioAt('room', '120000_300', '12:00', '12:05'),
  audioAt('desk', '121000_300', '12:10', '12:15', ['audio', 'screen']),
  // An import dated later today is not a device capturing.
  audioAt('import.audio', '124000_300', '12:40', '12:45'),
];

test('the detail rail heads each stream column with its device, and the stream name stays on hover', async () => {
  const format = deviceFormat();
  const env = await createEnvironment(undefined, 'analyzed', false, null, { journalFormat: format });
  const heads = streamHeads(env.doc);
  assert.deepStrictEqual(heads.map((head) => head.dataset.streamHead), ['desk', 'room']);
  for (const head of heads) {
    const label = format.stream(head.dataset.streamHead);
    assert.strictEqual(head.textContent, label);
    assert.ok(head.title.includes(label) && head.title.includes(head.dataset.streamHead), head.title);
  }
  assert.notStrictEqual(heads[0].style.left, heads[1].style.left, 'each heading sits over its own column');
  assert.strictEqual(env.doc.querySelector('.tr-card').getAttribute('data-zoom-streams'), '2');
});

test('one stream is headed across the rail, four streams get four headings', async () => {
  const format = deviceFormat();
  const one = await createEnvironment(undefined, 'analyzed', false, [audioAt('room', '114500_300', '11:45', '11:50')], { journalFormat: format });
  const oneHead = streamHeads(one.doc);
  assert.deepStrictEqual(oneHead.map((head) => head.dataset.streamHead), ['room']);
  assert.strictEqual(oneHead[0].style.left, undefined, 'a lone heading spans the rail');
  assert.strictEqual(one.doc.querySelector('.tr-card').getAttribute('data-zoom-streams'), '1');

  const four = await createEnvironment(undefined, 'analyzed', false,
    ['room', 'desk', 'phone', 'watch'].map((stream) => audioAt(stream, '114500_300', '11:45', '11:50')),
    { journalFormat: format });
  assert.deepStrictEqual(streamHeads(four.doc).map((head) => head.dataset.streamHead), ['desk', 'phone', 'room', 'watch']);
  assert.strictEqual(four.doc.querySelector('.tr-card').getAttribute('data-zoom-streams'), '4');
});

test('the key shows only the kinds the day draws, on either rail', async () => {
  const plain = await createEnvironment(undefined, 'analyzed', false, null, { journalFormat: deviceFormat() });
  assert.deepStrictEqual(shownKinds(plain.doc), ['audio']);

  const mixed = await createEnvironment(undefined, 'analyzed', false, [
    audioAt('desk', '114500_300', '11:45', '11:50', ['audio', 'screen']),
    audioAt('phone', '115000_300', '11:50', '11:55', ['browser']),
    audioAt('phone', '115500_0', '11:55', '11:55', ['image']),
    audioAt('watch', '120000_300', '12:00', '12:05', ['markdown']),
  ], { journalFormat: deviceFormat() });
  assert.deepStrictEqual(shownKinds(mixed.doc), ['audio', 'both', 'markdown', 'browser', 'image']);
});

test('on today the latest line names the device with the newest capture, and keeps its stream on hover', async () => {
  const format = deviceFormat();
  const afternoon = audioAt('desk', '151000_300', '15:10', '15:15');
  const env = await createEnvironment(undefined, 'analyzed', false, [...TODAY_SEGMENTS, afternoon], { journalFormat: format, journalClock: clockAt() });
  const line = env.doc.getElementById('trDayLatest');
  assert.strictEqual(line.hidden, false);
  assert.strictEqual(line.title, 'desk');
  assert.strictEqual(line.textContent, env.context.window.JournalI18n.render('journal.window.transcripts.day.latest', [
    ['device', format.stream('desk')], ['time', readerTime(env, '15:15')],
  ]));
});

test('the latest line says nothing on another day, or on a today with nothing captured', async () => {
  const past = await createEnvironment(undefined, 'analyzed', false, TODAY_SEGMENTS, { journalFormat: deviceFormat(), journalClock: clockAt(16) });
  assert.strictEqual(past.doc.getElementById('trDayLatest').hidden, true);
  const quiet = await createEnvironment(undefined, 'analyzed', false, [TODAY_SEGMENTS[2]], { journalFormat: deviceFormat(), journalClock: clockAt() });
  assert.strictEqual(quiet.doc.getElementById('trDayLatest').hidden, true);
});

test('on a short rail no hour label runs into the one at the end of the day', async () => {
  for (const timelineClientHeight of [220, 420, 800]) {
    const env = await createEnvironment(undefined, 'analyzed', false, null, {
      timelineClientHeight, audioRanges: [{ start: '09:00', end: '23:00', streams: ['room'], state: 'analyzed' }],
    });
    const tops = env.doc.getElementById('trLabels').children.map((label) => parseFloat(label.style.top));
    const end = tops.pop();
    // The last label stands above its line; the others are centred on theirs.
    const lineOfText = 18;
    assert.ok(tops.length > 2);
    assert.ok(tops.every((top) => top + lineOfText / 2 < end - lineOfText), `${timelineClientHeight}: ${tops} then ${end}`);
  }
});

async function liveToday(options = {}) {
  const live = { audio: [{ start: '00:30', end: '23:30', streams: ['room', 'desk'], state: 'analyzed' }], screen: [], segments: [...TODAY_SEGMENTS] };
  const env = await createEnvironment(undefined, 'analyzed', false, TODAY_SEGMENTS, {
    journalFormat: deviceFormat(),
    journalClock: clockAt(),
    dayAnswer: () => Promise.resolve({ ok: true, status: 200, json: async () => JSON.parse(JSON.stringify(live)) }),
    ...options,
  });
  const tick = async () => {
    for (const callback of env.intervals.values()) callback();
    await new Promise((resolve) => setTimeout(resolve, 10));
  };
  const dayReads = () => env.requested.filter((url) => url === '/app/transcripts/api/day/20200115').length;
  return { env, live, tick, dayReads };
}

test('on today a tick reads the day again and draws what arrived, keeping the range, the open segment and the focus', async () => {
  const { env, live, tick, dayReads } = await liveToday();
  const pill = (stream) => getZoomPills(env.doc).find((item) => item.dataset.stream === stream);
  pill('room').dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets();
  pill('desk').focus();
  const selWrap = env.doc.getElementById('trSelWrap');
  const before = { top: selWrap.style.top, height: selWrap.style.height, gets: env.segmentGetRequests.length, history: env.history.length, reads: dayReads() };

  live.segments.push(audioAt('phone', '122000_300', '12:20', '12:25', ['screen']));
  live.screen.push({ start: '12:20', end: '12:25', streams: ['phone'], state: 'analyzed' });
  await tick();

  assert.strictEqual(dayReads(), before.reads + 1);
  assert.ok(pill('phone'), 'what arrived is on the detail rail');
  assert.ok(streamHeads(env.doc).some((head) => head.dataset.streamHead === 'phone'));
  assert.ok(shownKinds(env.doc).includes('screen'));
  assert.strictEqual(env.doc.getElementById('trDayLatest').title, 'phone');
  assert.ok(pill('room').classList.contains('tr-active'), 'the open segment stays open');
  assert.strictEqual(env.segmentGetRequests.length, before.gets, 'the open segment is not read again');
  assert.strictEqual(env.history.length, before.history);
  assert.strictEqual(selWrap.style.top, before.top);
  assert.strictEqual(selWrap.style.height, before.height);
  assert.strictEqual(env.doc.activeElement.dataset.stream, 'desk', 'the focus stays on the block it was on');
  assert.notStrictEqual(env.doc.activeElement, env.doc.body);
});

test('after a back the journal did not answer for, a tick asks and reads nothing, whatever the owner presses', async () => {
  const asks = [];
  const { env, tick, dayReads } = await liveToday({ sameJournal: () => new Promise((done) => { asks.push(done); }) });
  const pills = getZoomPills(env.doc);
  for (const pill of [pills[0], pills[1]]) {
    pill.dispatchEvent({ type: 'click' });
    await env.releasePendingSegmentGets();
  }
  await tick();
  const before = dayReads();
  assert.ok(before > 1, 'control: a tick reads the day');
  env.history.back();
  await env.flushHashchanges();
  asks[0](false);
  await new Promise((done) => setTimeout(done, 10));
  env.window.dispatchEvent({ type: 'click' });
  await tick();
  assert.strictEqual(asks.length, 1);
  assert.strictEqual(dayReads(), before);
});

test('a tick on an unchanged today redraws nothing, and a hidden page does not read', async () => {
  const { env, tick, dayReads } = await liveToday();
  const pills = getZoomPills(env.doc);
  const reads = dayReads();
  await tick();
  assert.strictEqual(dayReads(), reads + 1);
  assert.ok(getZoomPills(env.doc).every((pill, idx) => pill === pills[idx]), 'the same day keeps its blocks');

  env.doc.hidden = true;
  await tick();
  assert.strictEqual(dayReads(), reads + 1, 'a hidden page is not read again');
});

test('browser uses one overview and batches only preview reads, including identical keys on different devices', async () => {
  const segments = Array.from({ length: 53 }, (_, i) => ({
    stream: 'source' + i, key: '090000_300', start: '09:00', end: '09:05', types: ['audio'],
    timing: 'span', start_sec: 32400, end_sec: 32700,
  }));
  segments.push({ ...segments[0], stream: 'untimed', timing: 'date_only', start_sec: null, end_sec: null });
  segments.push({ ...segments[0], stream: 'point', timing: 'moment', start_sec: 36000, end_sec: 36000 });
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=previews&from=540&span=60',
    'analyzed', false, segments, { visibleTiles: true });
  const list = () => env.doc.querySelectorAll('.tr-b-card');
  assert.strictEqual(list().length, 53);
  assert.strictEqual(env.doc.querySelectorAll('.tr-b-untimed .tr-b-row').length, 1);
  assert.strictEqual(env.requested.filter(s => s.includes('/api/browser/day/')).length, 1);
  assert.ok(!env.requested.some(s => s.includes('/api/day/') || s.includes('/api/location/')));
  const requests = () => env.requested.filter(s => s.includes('/api/browser/window/'));
  for (let i = 0; i < 100 && requests().length < 3; i++) await new Promise(r => setTimeout(r, 10));
  const batches = requests().map(u => JSON.parse(new URL(u, env.window.location.href).searchParams.get('picks')));
  // 53 window cards + 1 untimed row + 1 right-pane overview hour-10 clue (visibleTiles marks overview slots intersecting).
  assert.deepStrictEqual(batches.map(a => a.length), [24, 24, 7]);
  assert.strictEqual(new Set(batches.flat().map(([s]) => s)).size, 55);
  assert.strictEqual(env.segmentGetRequests.length, 0);
  env.doc.querySelectorAll('.tr-b-lines button')[1].dispatchEvent({ type: 'click' });
  assert.strictEqual(requests().length, 3);
  list()[52].dispatchEvent({ type: 'click' });
  assert.strictEqual(new URL(env.window.location.href).searchParams.get('stream'), 'source52');
  assert.strictEqual(env.segmentGetRequests.length, 1);
  env.doc.querySelectorAll('#trBrowse .tr-b-arrow')[1].dispatchEvent({ type: 'click' });
  assert.strictEqual(list().length, 1);
  assert.strictEqual(env.window.location.hash, '');
  assert.ok(env.doc.getElementById('trBrowseNav').hidden);
  assert.ok(!env.doc.getElementById('trDeleteBtn').classList.contains('visible'));
  await env.releasePendingSegmentGets('analyzed');
  assert.strictEqual(getActiveTab(env.doc), null);
});

test('each dashboard route reads only its own inventory, including a location-only day', async () => {
  const classic = await createEnvironment('https://journal.example/app/transcripts/20200115?view=list');
  assert.ok(classic.requested.some(s => s.includes('/api/day/')));
  assert.ok(!classic.requested.some(s => s.includes('/api/browser/')));
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=list', 'analyzed', false,
    [{ stream: 'phone', key: '092500_0', start: '09:25', end: '09:25', types: [], timing: 'moment', location_only: true, location_readings: 8 }]);
  assert.strictEqual(env.requested.filter(s => s.includes('/api/browser/day/')).length, 1);
  assert.ok(!env.requested.some(s => s.includes('/api/day/') || s.includes('/api/location/')));
  assert.strictEqual(new URL(env.window.location.href).searchParams.get('view'), 'list');
  assert.ok(env.doc.querySelector('.tr-b-row').textContent.includes(env.window.JournalI18n.render('journal.window.transcripts.kind.location')));
  assert.strictEqual(env.doc.querySelector('.tr-b-map-link').href, '/app/map/20200115#stream=phone&segment=092500_0');
  env.doc.querySelector('.tr-b-row').dispatchEvent({ type: 'click' });
  assert.strictEqual(new URL(env.window.location.href).searchParams.get('stream'), 'phone');
  assert.ok(env.doc.querySelector('.tr-b-position').textContent.includes('1'));
  assert.ok(env.doc.querySelectorAll('.tr-b-steps button').every(b => b.disabled));
  env.doc.querySelector('.tr-b-back').dispatchEvent({ type: 'click' });
  assert.strictEqual(env.window.location.pathname, '/app/memories/20200115');
});

test('Memories offers the trash on a failed recording, even after reopening that same recording while loading', async () => {
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=list&from=660');
  const open = () => env.doc.querySelector('.tr-b-row').dispatchEvent({ type: 'click' });
  open();
  await env.flushHashchanges();
  open();
  await env.flushHashchanges();
  assert.strictEqual(env.segmentGetRequests.length, 2);
  env.segmentGetRequests.at(-1).resolve('failed_final', {
    chunks: [], data_state: { audio: 'failed_final' }, processing_reason_code: { audio: 'corrupt_input' }
  });
  await new Promise(r => setTimeout(r, 15));
  assert.ok(env.doc.querySelector('#trPanel a[href="/app/health/#backup"]'));
  assert.ok(env.doc.querySelector('#trPanel .tr-trash-segment-action'));
  env.doc.getElementById('trDeleteBtn').dispatchEvent({ type: 'click' });
  assert.notStrictEqual(env.doc.getElementById('trDeleteSegmentModal').style.display, 'none');
});

test('browser steps an unaligned window, and ignores delayed previews on either outcome', async () => {
  for (const fail of [false, true]) {
    let finish;
    const env = await createEnvironment('https://journal.example/app/memories/20200115?view=list&from=690',
      'analyzed', false, null, {
        visibleTiles: true,
        previewAnswer: picks => new Promise((resolve, reject) => {
          finish = () => fail ? reject(new Error('late failure')) : resolve(picks.map(([stream, key]) => ({
            stream, key, lines: [{ text: 'old cue' }],
          })));
        })
      });
    for (let i = 0; i < 100 && !finish; i++) await new Promise(r => setTimeout(r, 10));
    assert.ok(finish);
    env.doc.querySelector('#trBrowse .tr-b-arrow').dispatchEvent({ type: 'click' });
    assert.strictEqual(new URL(env.window.location.href).searchParams.get('from'), '630');
    finish();
    await new Promise(r => setTimeout(r, 15));
    assert.ok(env.doc.querySelector('.tr-b-blank'));
    assert.ok(env.doc.querySelector('.tr-b-failed').hidden);
    assert.ok(!env.doc.querySelector('#trBrowse').textContent.includes('old cue'));
    env.history.back();
    await env.flushHashchanges();
    assert.strictEqual(new URL(env.window.location.href).searchParams.get('from'), '690');
    assert.strictEqual(env.doc.querySelectorAll('.tr-b-row').length, 3);
  }
});

test('browser keeps a 90 minute range through a round trip to previews', async () => {
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=list&from=630&span=90');
  for (const i of [1, 0]) {
    env.doc.querySelectorAll('.tr-b-views button')[i].dispatchEvent({ type: 'click' });
    await env.flushHashchanges();
  }
  const query = new URL(env.window.location.href).searchParams;
  assert.strictEqual(query.get('from'), '630');
  assert.strictEqual(query.get('span'), '90');
});

test('previews and a comparison that had no answer are asked for again on return, where they stand', async () => {
  let lost = true;
  const segments = ['a', 'b'].map((stream) => ({
    stream, key: '090000_300', start: '09:00', end: '09:05', types: ['audio'], timing: 'span', start_sec: 32400, end_sec: 32700,
  }));
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=list&from=540&span=60', 'analyzed', false, segments, {
    visibleTiles: true,
    previewAnswer: (picks) => (lost ? null : picks.map(([stream, key]) => ({ stream, key, lines: [{ text: `cue ${stream}` }] }))),
    compareAnswer: async () => ({ ok: !lost, status: lost ? 500 : 200, json: async () => ({ days: [] }) }),
  });
  const failed = () => env.doc.querySelector('.tr-b-failed');
  const until = async (done) => { for (let i = 0; i < 100 && !done(); i += 1) await new Promise((r) => setTimeout(r, 10)); assert.ok(done()); };
  await until(() => !failed().hidden);
  const rows = env.doc.querySelectorAll('.tr-b-row');
  const dayReads = () => env.requested.filter((url) => url.includes('/api/browser/day/')).length;
  await env.returned();
  await until(() => !failed().hidden);
  const compared = () => env.requested.filter((url) => url.includes('/api/browser/compare/')).length;
  env.doc.querySelector('.tr-b-week').dispatchEvent({ type: 'click' });
  await new Promise((r) => setTimeout(r, 10));
  assert.strictEqual(compared(), 1);
  lost = false;
  await env.returned();
  assert.strictEqual(compared(), 2);
  await until(() => env.doc.querySelector('#trBrowse').textContent.includes('cue b'));
  assert.ok(failed().hidden);
  assert.strictEqual(env.doc.querySelectorAll('.tr-b-row')[0], rows[0], 'the list is the one that was there');
  assert.strictEqual(dayReads(), 1);
  const previews = env.requested.filter((url) => url.includes('/api/browser/window/')).length;
  await env.returned();
  await new Promise((r) => setTimeout(r, 80));
  assert.strictEqual(env.requested.filter((url) => url.includes('/api/browser/window/')).length, previews, 'nothing is left to ask');
});

test('a segment that had no answer is read again on return, and on a press', async () => {
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115?stream=room#091500_300', 'analyzed', false, [
    { stream: 'room', key: '091500_300', start: '09:15', end: '09:20', types: ['audio'] },
  ]);
  const panel = () => env.doc.getElementById('trPanel');
  const retry = () => panel().querySelector('.surface-state-retry');
  const settle = () => new Promise((r) => setTimeout(r, 10));
  assert.strictEqual(env.segmentGetRequests.length, 1);
  for (const again of [() => env.returned(), async () => retry().dispatchEvent({ type: 'click' })]) {
    const asked = env.segmentGetRequests.length;
    env.segmentGetRequests.at(-1).resolveStatus(500);
    await settle();
    assert.ok(retry());
    again();
    await settle();
    assert.strictEqual(env.segmentGetRequests.length, asked + 1);
    assert.strictEqual(retry(), null);
  }
  await env.releasePendingSegmentGets('analyzed');
  const asked = env.segmentGetRequests.length;
  await env.returned();
  assert.strictEqual(env.segmentGetRequests.length, asked, 'one that opened is left alone');
});

test('what each view needs to open is the day it then asks for', async () => {
  for (const view of ['transcripts', 'memories']) {
    const address = `https://journal.example/app/${view}/20200115?ref=keep#091500_300`;
    const env = await createEnvironment(address);
    const [asked, ...more] = await firstReads(env.needs[view], address);
    assert.deepStrictEqual(more, []);
    assert.ok(env.requested.includes(asked), asked);
  }
});

test('changing view while the original day body is arriving discards both outcomes', async () => {
  for (const fail of [true, false]) {
    let finish;
    const morning = { stream: 'room', key: '091500_300', start: '09:15', end: '09:20', types: ['audio'] };
    const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, [morning], {
      dayAnswer: (url, payload) => Promise.resolve({ ok: true, status: 200,
        json: () => url.includes('/browser/') ? Promise.resolve(payload) : new Promise((resolve, reject) => {
          finish = () => fail ? reject(new Error('old body')) : resolve({ ...payload, segments: [] });
        }) }),
    });
    assert.ok(finish);
    env.window.SolViews.dispose();
    env.window.history.replaceState({}, '', '/app/memories/20200115?view=list');
    await env.window.SolViews.mount('memories');
    await env.flushHashchanges();
    const before = env.doc.querySelectorAll('.tr-b-row').length;
    assert.ok(before > 0);
    finish();
    await env.flushHashchanges();
    assert.strictEqual(env.doc.querySelectorAll('.tr-b-row').length, before);
  }
});

test('history closes and cancels a delayed comparison before painting another interval', async () => {
  let finish;
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=list&from=660', 'analyzed', false, null, {
    compareAnswer: () => new Promise(resolve => {
      finish = () => resolve({ ok: true, status: 200, json: async () => ({
        days: [{ day: '20200114', count: 1, cues: [{ text: 'previous comparison' }] }]
      }) });
    }),
  });
  env.doc.querySelector('#trBrowse .tr-b-arrow').dispatchEvent({ type: 'click' });
  env.doc.querySelector('.tr-b-week').dispatchEvent({ type: 'click' });
  const dialog = env.doc.querySelector('.tr-b-dialog');
  assert.ok(dialog.open);
  env.history.back();
  await env.flushHashchanges();
  finish();
  await env.flushHashchanges();
  assert.ok(!dialog.open);
  assert.ok(!dialog.textContent.includes('previous comparison'));
});

test('a clocked Glow frame opens the second card on its own tab', async () => {
  const seg = { key: '111500_30', stream: 'phone_glow', start: '11:15', end: '11:16', kind: 'glow',
    types: ['glow'], data_state: { glow: 'analyzed' } };
  const env = await createEnvironment('https://journal.example/app/memories/20261210?view=list&from=660&stream=phone_glow#111500_30/frames/111505',
    'analyzed', false, [seg]);
  await env.releasePendingSegmentGets('analyzed', {
    ...seg, segment_key: seg.key, day: '20261210', parts: { camera_frames: true },
    glow: {
      id: 'g-frames', opened_at: '2026-12-10T11:15:00.000-07:00', duration_ms: 30000,
      items: [1000, 5000].map(at_ms => ({ modality: 'frame', lens: 'rear', at_ms,
        description: 'view', image_url: '/f.gframe', state: 'analyzed' })),
    },
  });
  const pane = env.doc.querySelector('#tr-tabpanel-frames');
  assert.ok(pane.classList.contains('active'));
  const cards = pane.querySelectorAll('.tr-glow-frame-card');
  assert.ok(!cards[0].classList.contains('tr-entry-active'));
  assert.ok(cards[1].classList.contains('tr-entry-active'));
});

test('seeking a minute keeps an unaligned interval and clears unrelated details', async () => {
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=list&from=645&span=90',
    'analyzed', false, [{ stream: 'desk', key: '110000_300', start: '11:00', end: '11:05', types: ['screen'] }]);
  env.doc.querySelector('.tr-b-row').dispatchEvent({ type: 'click' });
  const slider = env.doc.querySelector('.tr-b-slider');
  slider.value = '671';
  slider.dispatchEvent({ type: 'change' });
  const url = new URL(env.window.location.href);
  assert.strictEqual(url.searchParams.get('from'), '645');
  assert.strictEqual(url.searchParams.get('minute'), '671');
  assert.strictEqual(url.hash, '');
  assert.ok(env.doc.getElementById('trBrowseNav').hidden);
});

test('a clock tap commits without a native change and leaves later choices alone', async () => {
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=list&from=840&span=60');
  const frames = [];
  env.window.requestAnimationFrame = callback => frames.push(callback);
  const slider = env.doc.querySelector('.tr-b-slider');
  slider.value = '322';
  slider.dispatchEvent({ type: 'input' });
  slider.dispatchEvent({ type: 'touchcancel' });
  assert.strictEqual(slider.value, '840');
  slider.value = '322';
  slider.dispatchEvent({ type: 'input' });
  slider.dispatchEvent({ type: 'touchend' });
  frames.shift()();
  const minute = () => new URL(env.window.location.href).searchParams.get('minute');
  assert.strictEqual(minute(), '322');
  const next = env.doc.querySelector('.tr-b-slider');
  next.value = '541';
  next.dispatchEvent({ type: 'input' });
  next.dispatchEvent({ type: 'touchend' });
  next.dispatchEvent({ type: 'change' });
  const current = env.doc.querySelector('.tr-b-slider');
  frames.shift()();
  assert.strictEqual(minute(), '541');
  assert.ok(current === env.doc.querySelector('.tr-b-slider'));
});

test('a date-only selection does not offer an empty interval or a clock', async () => {
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=list&source=notes',
    'analyzed', false, [{ stream: 'notes', key: '120000_0', timing: 'date_only', types: ['markdown'] }]);
  assert.ok(env.doc.querySelector('.tr-b-untimed .tr-b-row'));
  assert.ok(!env.doc.querySelector('.tr-b-clock'));
  assert.ok(!env.doc.querySelector('.tr-b-blank'));
  assert.ok(!env.doc.querySelector('.tr-b-week'));
});

test('the final minute of a custom interval stays within the day', async () => {
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=list&from=0&span=105');
  const slider = env.doc.querySelector('.tr-b-slider');
  slider.value = '1439';
  slider.dispatchEvent({ type: 'change' });
  const q = new URL(env.window.location.href).searchParams;
  assert.strictEqual(q.get('from'), '1335');
  assert.strictEqual(q.get('minute'), '1439');
  env.doc.querySelector('.tr-b-week').dispatchEvent({ type: 'click' });
  assert.ok(env.requested.some(s => s.includes('from_min=1335&to_min=1440')));
});

test('a clocked written preview reveals the right message within a shared minute', async () => {
  const seg = conversationSegments()[3];
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=previews&from=1080',
    'analyzed', false, [seg], { journalClock: seededJournalClock('America/Denver'),
      journalFormat: seededJournalFormat({ 'import.chatgpt': 'chat label' }),
      visibleTiles: true, previewAnswer: () => [{ ...seg, lines: ['05', '35'].map(s =>
        ({ text: 'turn ' + s, tab: 'transcript', clock: '1831' + s })) }] });
  for (let i = 0; i < 100 && !env.doc.querySelector('.tr-b-lines button'); i++) await new Promise(r => setTimeout(r, 10));
  env.doc.querySelectorAll('.tr-b-lines button')[1].dispatchEvent({ type: 'click' });
  env.doc.querySelector('.tr-b-card').dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    conversation_items: seg.conversation_items, data_state: { messages: 'analyzed' },
    chunks: ['05', '35'].map(s => ({ type: 'transcript', time: '18:31:' + s, timestamp: 0, text: 'turn ' + s,
      message: { file: 'conversation_transcript.jsonl', turn_id: 'turn' + s, sent_at: '2020-01-16T01:31:' + s + 'Z',
        is_owner: true, role: 'user', blocks: [{ kind: 'paragraph', start: 0, end: 7 }] } })),
  });
  const entries = env.doc.querySelectorAll('.tr-msg');
  assert.strictEqual(entries.length, 2);
  assert.ok(!entries[0].classList.contains('tr-entry-active'));
  assert.ok(entries[1].classList.contains('tr-entry-active'));
});

test('Memories marks a folder line only where contents are missing, and never a place or a meeting title', async () => {
  const folder = content_count => ({ folder_id: 'f', folder_name: 'House', file_count: 2, content_count,
    details_only_count: 2 - content_count, activity_only: content_count === 0, kinds: [], facet: null });
  const cases = [
    { stream: 'none', folder: folder(0), cue: ['metadata', 'folder_activity'], card: true, row: true },
    { stream: 'some', folder: folder(1), cue: ['metadata', 'folder_activity'], card: true, row: false },
    { stream: 'came', folder: folder(1), cue: ['recorded', 'folder_activity'], card: false, row: false },
    { stream: 'place', cue: ['metadata', 'location'], card: false, row: false },
    { stream: 'meeting', cue: ['metadata', 'audio'], card: false, row: false },
  ];
  const segments = cases.map((item, i) => ({ stream: item.stream, key: `090${i}00_60`, start: `09:0${i}`, end: `09:0${i + 1}`,
    types: ['audio'], timing: 'span', start_sec: 32400 + 60 * i, end_sec: 32460 + 60 * i, folder: item.folder }));
  for (const [view, style] of [['previews', 'card'], ['list', 'row']]) {
    const env = await createEnvironment(`https://journal.example/app/memories/20200115?view=${view}&from=540&span=60`,
      'analyzed', false, segments, { visibleTiles: true, previewAnswer: picks => picks.map(([stream, key]) => {
        const [provenance, modality] = cases.find(item => item.stream === stream).cue;
        return { stream, key, preview_state: 'ready', lines: [{ text: 'cue ' + stream, provenance, modality }] };
      }) });
    const entries = () => Array.from(env.doc.querySelectorAll('.tr-b-' + style));
    for (let i = 0; i < 100 && !entries().every(el => el.textContent.includes('cue ')); i++) await new Promise(r => setTimeout(r, 10));
    assert.strictEqual(entries().length, cases.length);
    const marked = Object.fromEntries(entries().map(el =>
      [cases.find(item => el.textContent.includes('cue ' + item.stream)).stream, !!el.querySelector('.tr-b-by')]));
    assert.deepStrictEqual({ view, marked }, { view, marked: Object.fromEntries(cases.map(item => [item.stream, item[style]])) });
  }
});

test('the day browser keeps photo groups scoped to visible members on the same stream', async () => {
  const frames = ['114500_0', '114600_0'].map((key, i) => ({
    stream: 'import.image', key, start: '11:4' + (5 + i), end: '11:4' + (5 + i),
    types: ['image'], timing: 'moment', start_sec: 42300 + 60 * i, end_sec: 42300 + 60 * i,
    visual: { kind: 'photo', thumb_url: '/app/transcripts/api/browser/thumb/' + key },
  }));
  const live = {
    segments: [...frames, { ...frames[0], stream: 'photos' }],
    photo_groups: [{ stream: 'import.image', members: [...frames, { key: '114700_0' }] }],
  };
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=previews&from=660',
    'analyzed', false, null, { journalClock: clockAt(), dayAnswer: () => Promise.resolve({ ok: true, status: 200,
      json: async () => JSON.parse(JSON.stringify(live)) }) });
  assert.strictEqual(env.doc.querySelectorAll('.tr-b-sheet').length, 1);
  assert.strictEqual(env.doc.querySelectorAll('.tr-b-sheet img').length, 2);
  env.doc.querySelector('.tr-b-card').dispatchEvent({ type: 'click' });
  await env.flushHashchanges();
  const film = () => env.doc.querySelectorAll('.tr-b-film .tr-b-thumb');
  assert.strictEqual(film().length, 2);
  assert.strictEqual(film()[0].getAttribute('aria-current'), 'true');
  film()[1].dispatchEvent({ type: 'click' });
  await env.flushHashchanges();
  assert.strictEqual(film()[1].getAttribute('aria-current'), 'true');
  env.doc.querySelectorAll('.tr-b-views button')[2].dispatchEvent({ type: 'click' });
  assert.strictEqual(env.doc.querySelectorAll('.tr-b-hour').length, 24);
  assert.strictEqual(film().length, 2);
  const refresh = async () => {
    for (const callback of env.intervals.values()) callback();
    await new Promise(r => setTimeout(r, 20));
  };
  live.photo_groups = [];
  await refresh();
  assert.strictEqual(film().length, 0);
  assert.ok(env.doc.getElementById('trMomentBar').hidden);
  live.photo_groups = [{ stream: 'import.image', members: frames }];
  await refresh();
  assert.strictEqual(film().length, 2);
  assert.ok(!env.doc.getElementById('trMomentBar').hidden);
  assert.ok(env.doc.getElementById('trMomentNext').disabled);
  env.doc.querySelector('.tr-b-back').dispatchEvent({ type: 'click' });
  assert.strictEqual(film().length, 0);
});

test('an hour beside the list is brought into view when the keyboard reaches it, not when it is pressed', async () => {
  const env = await memoriesOf({ segments: [recordingAt('091000_300', '09:10', '09:15')] }, '?view=list&from=540');
  const beside = env.doc.querySelector('.tr-b-aside');
  const hours = beside.querySelectorAll('.tr-b-hour');
  assert.strictEqual(hours.length, 24);
  assert.strictEqual(beside.tabIndex, -1, 'the hours are the stops, not what holds them');
  const brought = [];
  const scrollIntoView = Element.prototype.scrollIntoView;
  Element.prototype.scrollIntoView = function (how) { brought.push([this.dataset.hour, how.block, how.inline]); };
  try {
    for (const byKey of [false, true]) {
      hours[19].matches = (selector) => selector === ':focus-visible' && byKey;
      hours[19].dispatchEvent({ type: 'focusin', bubbles: true });
      assert.deepStrictEqual(brought.map(([hour, ...how]) => [Number(hour), ...how]), byKey ? [[19, 'nearest', 'nearest']] : []);
    }
  } finally {
    Element.prototype.scrollIntoView = scrollIntoView;
  }
});

test('the row the keyboard is on stays whole in the list as the rows are filled in', async () => {
  // How it stands in a list from 100 to 220 before the words arrive, and whether the keyboard put focus there.
  for (const [what, top, bottom, byKey, stays] of [
    ['whole', 150, 210, true, true],
    ['cut at the end, by the owner scrolling on', 190, 250, true, false],
    ['cut at the start', 80, 140, true, false],
    ['pressed', 150, 210, false, false],
  ]) {
    let answer;
    const live = { segments: [recordingAt('091000_300', '09:10', '09:15'), recordingAt('094000_300', '09:40', '09:45')] };
    const env = await memoriesOf(live, '?view=list&from=540', {
      visibleTiles: true,
      previewAnswer: (picks) => new Promise((done) => {
        answer = () => done(picks.map(([stream, key]) => ({ stream, key, lines: [{ text: 'words ' + key }] })));
      }),
    });
    for (let i = 0; i < 100 && !answer; i++) await new Promise((r) => setTimeout(r, 10));
    const list = env.doc.querySelector('.tr-b-scroll');
    const row = memoryRows(env)[1];
    list.clientHeight = 120;
    list.getBoundingClientRect = () => ({ top: 100, bottom: 220 });
    row.getBoundingClientRect = () => ({ top, bottom });
    const matches = row.matches;
    row.matches = function (selector) { return (byKey || !selector.includes(':focus-visible')) && matches.call(this, selector); };
    row.focus();
    const brought = [];
    const scrollIntoView = Element.prototype.scrollIntoView;
    Element.prototype.scrollIntoView = function (how) { brought.push([this === row, this.textContent.includes('words 094000_300'), how.block]); };
    try {
      answer();
      for (let i = 0; i < 100 && !row.textContent.includes('words'); i++) await new Promise((r) => setTimeout(r, 10));
      await settle();
    } finally {
      Element.prototype.scrollIntoView = scrollIntoView;
    }
    assert.ok(row.textContent.includes('words 094000_300'), 'control: the row was filled in');
    assert.deepStrictEqual(brought, stays ? [[true, true, 'nearest']] : [], what);
  }
});

test('a row the keyboard reaches is brought into view, and a redraw that gives focus back moves nothing', async () => {
  const live = { segments: [recordingAt('091000_300', '09:10', '09:15'), recordingAt('094000_300', '09:40', '09:45')] };
  const env = await memoriesOf(live, '?view=list&from=540', { journalClock: clockAt() });
  const brought = [];
  const { focus, scrollIntoView } = Element.prototype;
  Element.prototype.focus = function (how) {
    focus.call(this, how);
    this.dispatchEvent({ type: 'focusin', bubbles: true });
  };
  Element.prototype.scrollIntoView = function (how) { brought.push([this.dataset.row, how.block]); };
  try {
    const row = memoryRows(env)[1];
    const id = row.dataset.row;
    row.focus();
    assert.deepStrictEqual(brought, [[id, 'nearest']]);
    live.segments.push(recordingAt('095000_300', '09:50', '09:55'));
    await env.tick();
    assert.notStrictEqual(memoryRows(env)[1], row, 'control: the list was drawn again');
    assert.strictEqual(env.doc.activeElement, memoryRows(env)[1]);
    assert.strictEqual(brought.length, 1);
    memoryRows(env)[0].focus();
    assert.strictEqual(brought.length, 2, 'the next one the keyboard reaches is brought into view again');
  } finally {
    Object.assign(Element.prototype, { focus, scrollIntoView });
  }
});

test('a surviving audio recording drops the previously visible photo and its pending read', async () => {
  const live = { segments: [{ stream: 'photos', key: '114500_300', start: '11:45', end: '11:50',
    types: ['audio', 'image'], visual: { kind: 'photo', thumb_url: '/app/transcripts/api/browser/thumb/test' } }] };
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=list&from=660',
    'analyzed', false, null, { journalClock: clockAt(),
      dayAnswer: () => Promise.resolve({ ok: true, status: 200, json: async () => JSON.parse(JSON.stringify(live)) }) });
  env.doc.querySelector('.tr-b-row').dispatchEvent({ type: 'click' });
  await env.flushHashchanges();
  const old = env.segmentGetRequests[0];
  live.segments[0].types = ['audio'];
  delete live.segments[0].visual;
  for (const callback of env.intervals.values()) callback();
  await new Promise(r => setTimeout(r, 20));
  assert.strictEqual(env.segmentGetRequests.length, 2);
  assert.ok(!env.doc.querySelector('.tr-b-photo'));
  old.resolve('analyzed', { chunks: [{ type: 'audio', time: '11:45:00', text: 'obsolete detail' }] });
  await env.flushHashchanges();
  assert.ok(!env.doc.getElementById('trPanel').textContent.includes('obsolete detail'));
});

test('history restores the source for recordings sharing a fragment', async () => {
  const env = await createEnvironment('https://journal.example/app/memories/20200115?source=room&from=660',
    'analyzed', false, ['room', 'desk'].map(stream => ({
      stream, key: '114500_300', start: '11:45', end: '11:50', types: ['audio'],
    })));
  const rows = () => env.doc.querySelectorAll('#trBrowse .tr-b-row').length;
  env.doc.querySelector('#trBrowse .tr-b-row').dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed');
  env.doc.querySelector('#trBrowseNearby .tr-b-row').dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed');
  assert.strictEqual(rows(), 2);
  env.history.back();
  await env.flushHashchanges();
  await env.releasePendingSegmentGets('analyzed');
  assert.strictEqual(rows(), 1);
  assert.strictEqual(new URL(env.window.location.href).searchParams.get('stream'), 'room');
  env.history.forward();
  await env.flushHashchanges();
  assert.strictEqual(rows(), 2);
  assert.strictEqual(new URL(env.window.location.href).searchParams.get('stream'), 'desk');
});

test('closing body context retires the request, including an already arriving response', async () => {
  const pending = [];
  let overview = true;
  const bodyWindow = {
    then(resolve) {
      if (!overview) return pending.push(resolve);
      overview = false;
      resolve({ has_data: true, events: [{
        kind: 'sleep', label: 'sleep', start: '2020-01-15T22:30:00', end: '2020-01-15T23:30:00',
      }] });
    },
  };
  const env = await createEnvironment('https://journal.example/app/memories/20200115?from=1320',
    'analyzed', false, null, { bodyWindow });
  const visible = () => env.doc.getElementById('trBodyPanel').classList.contains('visible');
  for (let n = 0; n < 2; n++) {
    env.doc.querySelector('.tr-b-row').dispatchEvent({ type: 'click' });
    await env.flushHashchanges();
    assert.ok(visible());
  }
  const body = env.doc.getElementById('trBodyPanelBody');
  const loading = body.innerHTML;
  pending[0]({ has_data: false });
  await env.flushHashchanges();
  assert.strictEqual(body.innerHTML, loading);
  env.doc.getElementById('trBodyPanelClose').dispatchEvent({ type: 'click' });
  pending[1]({ has_data: false });
  await env.flushHashchanges();
  assert.ok(!visible());
});

test('the body panel takes focus once, as it opens, and gives it back to what was pressed', async () => {
  const pending = [];
  let overview = true;
  const bodyWindow = {
    then(resolve, reject) {
      if (!overview) return pending.push({ resolve, reject });
      overview = false;
      resolve({ has_data: true, events: ['22:10', '22:40'].map(at => ({
        kind: 'workout', label: `walk ${at}`, start: `2020-01-15T${at}:00`, end: `2020-01-15T${at}:30`,
      })) });
    },
  };
  const env = await createEnvironment('https://journal.example/app/memories/20200115?from=1320',
    'analyzed', false, null, { bodyWindow });
  const panel = env.doc.getElementById('trBodyPanel');
  const close = env.doc.getElementById('trBodyPanelClose');
  const [first, second] = env.doc.querySelectorAll('.tr-b-row');
  assert.ok(second, 'both walks are listed');
  const answers = [
    read => read.resolve({ has_data: true, events: [] }),
    read => read.resolve({ has_data: false }),
    read => read.reject(new Error('unavailable')),
  ];
  for (const answer of answers) {
    // A tap that leaves focus on the page.
    env.doc.activeElement = env.doc.body;
    first.dispatchEvent({ type: 'click' });
    assert.ok(!panel.inert && env.doc.activeElement === close, 'focus is on close before the answer');
    // The owner moves on before the answer is in.
    await env.flushHashchanges();
    second.focus();
    answer(pending.pop());
    await env.flushHashchanges();
    assert.ok(env.doc.activeElement === second, 'an answer leaves focus alone');
    // Another press while it is open opens again, from there.
    env.doc.activeElement = env.doc.body;
    second.dispatchEvent({ type: 'click' });
    assert.ok(env.doc.activeElement === close, 'a second press puts focus on close again');
    await env.flushHashchanges();
    close.dispatchEvent({ type: 'click' });
    assert.ok(panel.inert && env.doc.activeElement === second, 'focus returns to the last press');
    answer(pending.pop());
    await env.flushHashchanges();
    assert.ok(panel.inert && env.doc.activeElement === second, 'closed before the answer, it stays closed');
  }
  // The keyboard goes on to something else on the page.
  second.matches = selector => selector === ':focus-visible';
  const looks = {
    'focus arrives': () => env.doc.dispatchEvent({ type: 'focusin', target: second }),
    'the panel has slid in': () => panel.dispatchEvent({ type: 'transitionend' }),
    'the window has changed': async () => {
      env.window.dispatchEvent({ type: 'resize' });
      await new Promise(done => setTimeout(done, 200));
    },
  };
  for (const [when, look] of Object.entries(looks)) {
    first.dispatchEvent({ type: 'click' });
    await env.flushHashchanges();
    second.focus();
    env.doc.elementFromPoint = () => second;
    await look();
    await env.flushHashchanges();
    assert.ok(!panel.inert, `${when}: beside something it leaves in sight, the panel stays`);
    env.doc.elementFromPoint = () => close;
    await look();
    await env.flushHashchanges();
    assert.ok(panel.inert, `${when}: over something it covers, the panel closes`);
    assert.ok(env.doc.activeElement === second, `${when}: focus stays where the owner moved it`);
  }
});

test('a missing link gives its result in the day list, including a trash receipt', async () => {
  for (const status of [200, 404]) {
    const env = await createEnvironment('https://journal.example/app/memories/20200115?stream=phone#090000_60');
    env.segmentGetRequests[0].resolveStatus(status, status === 200 ? { trash: { erase_at: '2020-01-22T09:00:00Z' } } : {});
    await env.flushHashchanges();
    assert.ok(env.doc.querySelector('#trBrowse .tr-b-notice'));
    assert.strictEqual(!!env.doc.querySelector('#trBrowse [data-open-trash]'), status === 200);
    env.doc.querySelector('.tr-b-notice .tr-b-arrow').dispatchEvent({ type: 'click' });
    assert.ok(!env.doc.querySelector('.tr-b-notice'));
    assert.strictEqual(env.window.location.hash, '');
  }
});

test('a failed receipt lookup offers a retry instead of claiming the entry is absent', async () => {
  const env = await createEnvironment('https://journal.example/app/memories/20200115?stream=phone#090000_60');
  const notice = () => env.doc.querySelector('.tr-b-notice');
  const pending = notice().textContent;
  env.segmentGetRequests[0].resolveStatus(500, {});
  await env.flushHashchanges();
  assert.notStrictEqual(notice().textContent, pending);
  notice().querySelector('[role="status"] button').dispatchEvent({ type: 'click' });
  assert.strictEqual(notice().textContent, pending);
  env.segmentGetRequests[1].resolveStatus(404, {});
  await env.flushHashchanges();
  assert.ok(!notice().querySelector('[role="status"] button'));
  assert.ok(notice().textContent.includes(env.window.JournalI18n.render('journal.window.transcripts.browse.entry.absent')));
});

test('a trash receipt on first read or a later poll replaces the entry and clears its actions', async () => {
  for (const poll of [false, true]) {
    const segment = { key: '111500_30', stream: 'phone_glow', start: '11:15', end: '11:16',
      kind: 'glow', types: ['glow'], data_state: { glow: 'pending' } };
    const env = await createEnvironment('https://journal.example/app/memories/20261210?from=660',
      'pending', false, [segment], { audioRanges: [] });
    env.doc.querySelector('.tr-b-row').dispatchEvent({ type: 'click' });
    if (poll) {
      await env.releasePendingSegmentGets('pending', {
        ...segment, segment_key: segment.key, day: '20261210', parts: { typed_words: true },
        glow: { id: 'waiting', opened_at: '2026-12-10T11:15:00.000-07:00', duration_ms: 30000, items: [] },
      });
      assert.strictEqual(env.intervals.size, 1);
      for (const callback of env.intervals.values()) callback();
    }
    await env.releasePendingSegmentGets('analyzed', { trash: { erase_at: '2026-12-17T09:00:00Z' } });
    assert.ok(env.doc.querySelector('#trBrowse [data-open-trash]'));
    assert.ok(!env.doc.querySelector('#trBrowse .tr-b-row'));
    assert.ok(env.doc.getElementById('trBrowseNav').hidden);
    assert.ok(!isDeleteBtnVisible(env.doc));
    assert.strictEqual(env.intervals.size, 0);
  }
});

async function pendingNeighbour() {
  const other = { stream: 'photos', key: '114800_300', start: '11:48', end: '11:53', types: ['audio', 'image'] };
  const live = { segments: [SHOT_SEGMENTS[0], other] };
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=list&from=660',
    'analyzed', false, null, { journalClock: clockAt(), journalFormat: shotFormat(),
      dayAnswer: () => Promise.resolve({ ok: true, status: 200, json: async () => JSON.parse(JSON.stringify(live)) }) });
  env.doc.querySelector('.tr-b-row').dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    data_state: { screen: 'analyzed' }, chunks: [shotChunk('searchable', 'frame')],
    image_files: { 'screenshot_screen.png': '/app/transcripts/api/media/shot.png' },
  });
  env.doc.querySelector('.tr-entry-shot-open').dispatchEvent({ type: 'click', stopPropagation() {} });
  assert.ok(env.doc.getElementById('trImageModal'));
  env.doc.dispatchEvent({ type: 'keydown', key: 'ArrowRight', stopPropagation() {}, preventDefault() {} });
  await env.flushHashchanges();
  const pending = env.segmentGetRequests.at(-1);
  assert.ok(pending.url.includes(other.key), pending.url);
  return { env, pending, other };
}

test('back dismisses the viewer and cancels a neighbouring image', async () => {
  const { env, pending } = await pendingNeighbour();
  env.history.back();
  await env.flushHashchanges();
  assert.ok(pending.aborted);
  assert.ok(!env.doc.getElementById('trImageModal'));
  assert.ok(env.doc.getElementById('trBrowseNav').hidden);
});

test('today refresh retires a neighbouring image even when the original selection survives', async () => {
  const { env, pending, other } = await pendingNeighbour();
  other.types = ['audio'];
  for (const callback of env.intervals.values()) callback();
  await env.flushHashchanges();
  assert.ok(pending.aborted);
  assert.ok(!env.doc.getElementById('trImageModal'));
});

test('an old analysis poll cannot draw private media over a replacement with the same identity', async () => {
  const live = { segments: [{ stream: 'photos', key: '114500_300', start: '11:45', end: '11:50',
    types: ['audio', 'image'], data_state: { audio: 'analyzed', image: 'analyzing' } }] };
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=list&from=660',
    'analyzed', true, null, { journalClock: clockAt(),
      dayAnswer: () => Promise.resolve({ ok: true, status: 200, json: async () => JSON.parse(JSON.stringify(live)) }) });
  env.doc.querySelector('.tr-b-row').dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { data_state: live.segments[0].data_state });
  assert.strictEqual(env.intervals.size, 2);
  const [refresh, poll] = [...env.intervals.values()];
  poll();
  await env.flushHashchanges();
  const pending = env.segmentGetRequests.at(-1);
  live.segments[0].types = ['audio'];
  live.segments[0].data_state = { audio: 'analyzed' };
  refresh();
  await env.flushHashchanges();
  assert.strictEqual(env.segmentGetRequests.length, 3);
  env.segmentGetRequests.at(-1).resolve('analyzed', { chunks: [{ type: 'audio', time: '11:45:00', timestamp: 0, text: 'new voice' }] });
  await env.flushHashchanges();
  const current = env.doc.querySelector('.tr-entry-audio');
  assert.ok(current, env.doc.getElementById('trPanel').textContent.slice(0, 260));
  pending.resolve('analyzed', { data_state: { image: 'analyzed' }, chunks: [{ type: 'image', time: '11:45:00', markdown: 'old picture' }] });
  await env.flushHashchanges();
  assert.strictEqual(env.doc.querySelector('.tr-entry-audio'), current);
  assert.ok(!env.doc.getElementById('trPanel').textContent.includes('old picture'));
});

test('today refresh keeps a selected entry across arrivals and clears it on removal', async () => {
  const live = { segments: [{ stream: 'room', key: '114500_300', start: '11:45', end: '11:50', types: ['audio'] }] };
  const env = await createEnvironment('https://journal.example/app/memories/20200115?view=list&from=660',
    'analyzed', false, null, { journalClock: clockAt(),
      dayAnswer: () => Promise.resolve({ ok: true, status: 200, json: async () => JSON.parse(JSON.stringify(live)) }) });
  const tick = async () => {
    for (const callback of env.intervals.values()) callback();
    await new Promise(r => setTimeout(r, 10));
  };
  env.doc.querySelector('.tr-b-row').dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed');
  live.segments.push({ ...live.segments[0], stream: 'desk' });
  await tick();
  assert.strictEqual(env.doc.querySelectorAll('#trBrowse .tr-b-row').length, 2);
  assert.ok(env.window.location.hash);
  live.segments.shift();
  await tick();
  assert.ok(!env.window.location.hash);
  assert.ok(env.doc.getElementById('trBrowseNav').hidden);
});

async function run() {
  for (const t of tests) {
    runningTest = t.name;
    try {
      await t.fn();
      // End each page so deferred reads and changes do not wait for their deadlines.
      for (const views of mountedViews) views.dispose();
      mountedViews.length = 0;
    } catch (err) {
      console.error(`FAILED: ${t.name}`);
      console.error(err);
      process.exit(1);
    }
  }
  completedRun = true;
  console.log(`DOM CASES: ${tests.length} passed`);
}

run();

// A segment from an import: the dialog reads what its delete takes of the
// import, and says it after the reach.
const IMPORT_SEGS = [
  { key: '114500_300', stream: 'import.image', start: '11:45', end: '11:50', types: ['audio'], data_state: { audio: 'analyzed' } },
  { key: '115500_300', stream: 'import.audio', start: '11:55', end: '12:00', types: ['audio'], data_state: { audio: 'analyzed' } },
];

function importEnv(imports) {
  return createEnvironment(undefined, 'analyzed', false, IMPORT_SEGS, {
    postResponse: (record) => {
      if (String(record.url).endsWith('/app/transcripts/api/segments/imports')) {
        return imports === null ? { status: 500, body: {} } : { status: 200, body: { imports: imports(record.body.segments) } };
      }
      return { status: 200, body: { done: [], failed: [] } };
    },
  });
}

test('delete dialog: an import\'s last segment says its file and history row go, and erase says what waits goes too', async () => {
  const env = await importEnv(() => [{ id: '20200115_090000', source: 'image', label: 'IMG_0412.HEIC', originals: 1, kept: 1, takes: true, waiting: 2 }]);
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {});
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  await settle();
  const C = TRASH_COPY.imports;
  const lines = () => env.doc.querySelectorAll('#trDeleteSegmentModalBody .tr-delete-import').map((line) => line.textContent);
  assert.deepStrictEqual(lines(), [pickFill(C.importGoes.label, { label: 'IMG_0412.HEIC' })]);
  const sent = env.posts.find((post) => String(post.url).endsWith('/app/transcripts/api/segments/imports'));
  assert.deepStrictEqual(sent.body.segments, [{ day: '20200115', stream: 'import.image', key: '114500_300' }]);
  env.doc.getElementById('trDeleteSegmentModalErase').dispatchEvent({ type: 'click' });
  assert.deepStrictEqual(lines(), [
    pickFill(C.importErased.label, { label: 'IMG_0412.HEIC' }),
    pickFill(C.waitingErased.many, { w: 2 }),
  ]);
});

test('delete dialog: a segment that isn\'t its import\'s last says the file stays and links to the import', async () => {
  const env = await importEnv(() => [{ id: '20200115_100000', source: 'audio', label: 'standup.m4a', originals: 1, kept: 1, takes: false, waiting: 0 }]);
  getZoomPills(env.doc).find((pill) => pill.dataset.key === '115500_300').dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {});
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  await settle();
  const line = env.doc.querySelector('#trDeleteSegmentModalBody .tr-delete-import');
  assert.ok(line.textContent.startsWith(pickFill(TRASH_COPY.imports.importStays.label, { label: 'standup.m4a' })));
  const link = line.querySelector('a');
  assert.strictEqual(link.textContent, TRASH_COPY.imports.openImport);
  assert.strictEqual(link.href, '/app/import/20200115_100000');
});

test('delete dialog: with no answer about the import, an import segment says the conditional form', async () => {
  const env = await importEnv(null);
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {});
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  await settle();
  const line = env.doc.querySelector('#trDeleteSegmentModalBody .tr-delete-import');
  assert.strictEqual(line.textContent, TRASH_COPY.imports.importMaybe.move);
});

test('select mode: the set dialog names the import it takes and the file another leaves', async () => {
  const env = await importEnv(() => [
    { id: '20200115_090000', source: 'image', label: 'IMG_0412.HEIC', originals: 1, kept: 1, takes: true, waiting: 1 },
    { id: '20200115_100000', source: 'audio', label: 'standup.m4a', originals: 1, kept: 1, takes: false, waiting: 0 },
  ]);
  const $ = (id) => env.doc.getElementById(id);
  $('trSelectBtn').dispatchEvent({ type: 'click' });
  $('trPickAll').dispatchEvent({ type: 'change' });
  $('trPickDelete').dispatchEvent({ type: 'click' });
  await settle();
  const C = TRASH_COPY.imports;
  const lines = () => env.doc.querySelectorAll('#trDeleteSegmentModalBody .tr-delete-import').map((line) => line.textContent);
  assert.deepStrictEqual(lines(), [
    pickFill(C.setTakes.label, { label: 'IMG_0412.HEIC' }),
    pickFill(C.setStays.label, { label: 'standup.m4a' }),
  ]);
  $('trDeleteSegmentModalErase').dispatchEvent({ type: 'click' });
  assert.deepStrictEqual(lines(), [
    pickFill(C.setErases.label, { label: 'IMG_0412.HEIC' }),
    C.setWaiting.oneOne,
    pickFill(C.setStays.label, { label: 'standup.m4a' }),
  ]);
});

test('delete dialog: a photo\'s segment lists its photo, not audio or screen, and shows its start alone', async () => {
  const env = await createEnvironment(undefined, 'analyzed', false, [
    { key: '114500_1', stream: 'import.image', start: '11:45', end: '11:45', types: ['image'], data_state: { audio: 'analyzed' } },
  ], { postResponse: () => ({ status: 200, body: { imports: [] } }) });
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {});
  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click' });
  const listed = env.doc.querySelectorAll('#trDeleteSegmentModalBody .tr-delete-segment-list li').map((li) => li.textContent);
  assert.deepStrictEqual(listed, [TRASH_COPY.parts.photo, TRASH_COPY.parts.analysis]);
  const time = env.doc.querySelectorAll('.tr-delete-segment-meta strong')[2];
  assert.strictEqual(time.textContent, '11:45');
});

// A pick from the segment picker, and a phone's late blur as its menu closes:
// change with the picker still focused, then some 865 ms later focus goes to
// the page (blur and focusout) with no input between.
const PHONE_BLUR_MS = 865;

// The view's timers set from here on wait on a clock the case moves; one set
// before stays on the host's.
function clockTimers(env) {
  let now = 0;
  let serial = 0;
  const timers = new Map();
  const hostClear = env.window.clearTimeout;
  env.window.setTimeout = (fn, ms = 0, ...args) => { serial += 1; timers.set(`clock-${serial}`, { at: now + ms, fn, args }); return `clock-${serial}`; };
  env.window.clearTimeout = (id) => { if (timers.has(id)) timers.delete(id); else hostClear(id); };
  return {
    advance(ms) {
      const end = now + ms;
      for (;;) {
        const due = [...timers.entries()].filter(([, t]) => t.at <= end).sort((a, b) => a[1].at - b[1].at)[0];
        if (!due) break;
        timers.delete(due[0]);
        now = due[1].at;
        due[1].fn(...due[1].args);
      }
      now = end;
    },
    live: () => timers.size,
  };
}

async function pickerPick() {
  const env = await createEnvironment();
  const picker = env.doc.getElementById('trSegmentPicker');
  const clock = clockTimers(env);
  const pill = getZoomPills(env.doc)[2];
  const pick = () => {
    picker.focus();
    picker.value = JSON.stringify([pill.dataset.stream, pill.dataset.key]);
    picker.dispatchEvent({ type: 'change', bubbles: true });
  };
  const phoneBlur = () => {
    picker.blur();
    picker.dispatchEvent({ type: 'blur' });
    // focusout reaches the document too, as in a browser (this model's
    // bubbling stops at the root element).
    const out = { type: 'focusout', bubbles: true };
    picker.dispatchEvent(out);
    env.doc.dispatchEvent(out);
  };
  const flush = () => new Promise((r) => setTimeout(r, 10));
  const dayReads = () => env.requested.filter((url) => url.includes('/api/day/20200115') && !url.includes('/body-window')).length;
  return { env, picker, clock, pill, pick, phoneBlur, flush, dayReads };
}

test("segment picker: a phone's late blur after a pick lands back on the same select a task later", async () => {
  const { env, picker, clock, pick, phoneBlur, flush } = await pickerPick();
  pick();
  await env.releasePendingSegmentGets();
  clock.advance(PHONE_BLUR_MS);
  await flush();
  assert.ok(env.doc.activeElement === picker, 'still on the picker before the blur');
  phoneBlur();
  assert.ok(env.doc.activeElement === env.doc.body, 'the blur takes focus to the page');
  clock.advance(0);
  await flush();
  assert.ok(env.doc.activeElement === picker, 'focus is back on the same picker');
  assert.ok(env.doc.getElementById('trSegmentPicker') === picker, 'the picker is the one picked from');
});

test('segment picker: the segment read answers after the landing, and focus stays on the same select through its draw', async () => {
  const { env, picker, clock, pill, pick, phoneBlur, flush, dayReads } = await pickerPick();
  const baseline = env.history.length;
  const days = dayReads();
  pick();
  await flush();
  assert.ok(env.segmentGetRequests.some((req) => !req.fulfilled), 'the segment read is out');
  clock.advance(PHONE_BLUR_MS);
  phoneBlur();
  clock.advance(0);
  await flush();
  assert.ok(env.doc.activeElement === picker, 'landed before the read is in');
  await env.releasePendingSegmentGets();
  clock.advance(0);
  await flush();
  assert.ok(env.doc.getElementById('trSegmentPicker') === picker, 'the draw keeps the picker');
  assert.ok(env.doc.activeElement === picker, 'focus stays on the same picker');
  // The pick's entry is the view's own: the view stays mounted.
  assert.strictEqual(env.history.length, baseline + 1, 'the pick writes one entry');
  assert.ok(env.window.location.hash.includes(pill.dataset.key), 'at the picked segment');
  assert.strictEqual(dayReads(), days, 'the day is not read again');
});

test('segment picker: a pick with no late blur leaves focus alone, and the wait leaves nothing behind', async () => {
  const { env, picker, clock, pick, phoneBlur, flush } = await pickerPick();
  picker.focus();
  const added = () => [
    Object.values(env.doc.captureListeners || {}).reduce((n, list) => n + list.length, 0),
    (picker.listeners.focusout || []).length,
    clock.live(),
  ];
  const before = added();
  pick();
  await env.releasePendingSegmentGets();
  clock.advance(2000);
  await flush();
  assert.ok(env.doc.activeElement === picker, 'focus stays on the picker');
  assert.deepStrictEqual(added(), before, 'no listener or timer of the wait is left');
  phoneBlur();
  clock.advance(0);
  await flush();
  assert.ok(env.doc.activeElement === env.doc.body, 'a later blur is left alone');
});

test('segment picker: one segment read per pick, and none from the late blur or its landing', async () => {
  const { env, clock, pick, phoneBlur, flush } = await pickerPick();
  const reads = env.requested.length;
  const segments = env.segmentGetRequests.length;
  pick();
  await env.releasePendingSegmentGets();
  assert.strictEqual(env.segmentGetRequests.length, segments + 1, 'one segment read for the pick');
  const picked = env.requested.slice(reads);
  assert.ok(picked.length === 2 && picked.filter((url) => url.includes('/api/segment/')).length === 1
    && picked.filter((url) => url.startsWith('/app/body/api/window?')).length === 1, `the segment and its body window (${picked.join(' ')})`);
  const afterPick = env.requested.length;
  clock.advance(PHONE_BLUR_MS);
  phoneBlur();
  clock.advance(0);
  await flush();
  assert.strictEqual(env.requested.length, afterPick, `nothing more is read (${env.requested.slice(reads).join(' ')})`);
});

test('imported photo: renders picture, separates owner caption from description, and opens lightbox', async () => {
  const env = await createEnvironment(
    'https://journal.example/app/transcripts/20200115',
    'analyzed',
    false,
    [
      {
        key: '113000_0',
        stream: 'import.image',
        start: '11:30',
        end: '11:30',
        types: ['image'],
        data_state: { image: 'analyzed' },
      },
    ],
  );
  assert.ok(env.doc.querySelector('#trSegments .tr-seg-image'), 'day rail carries the photo indicator');
  const pills = getZoomPills(env.doc);
  assert.strictEqual(pills.length, 1, 'zoom rail shows the 0-duration photo segment at exact range start');
  assert.ok(pills[0].classList.contains('tr-zoom-pill-photo'), 'zoom pill marks the photo segment');

  pills[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    data_state: { image: 'analyzed' },
    image_files: { 'original.jpg': '/app/transcripts/api/media/20200115/import.image/113000_0/original.jpg' },
    media_sizes: { image: 12345 },
    chunks: [
      {
        type: 'image',
        time: '11:30:00',
        markdown: 'A sunlit harbor with red boats.',
        source_ref: { raw: 'original.jpg' },
        photo: {
          width: 1200,
          height: 1600,
          caption: 'Morning walk before the ferry',
          description: 'A sunlit harbor with red boats.',
          description_state: 'described',
          time_source: 'capture',
          original_filename: 'IMG_0412.jpg',
          is_screenshot: false,
        },
      },
    ],
  });

  const entry = env.doc.querySelector('#trPanel .tr-entry-photo');
  assert.ok(entry, 'photo entry renders inside the transcript panel');
  assert.ok(!env.doc.getElementById('trTabs').classList.contains('visible'), 'standalone photo hides redundant photos tab');
  const openBtn = entry.querySelector('button.tr-entry-shot-open');
  assert.ok(openBtn, 'photo is wrapped in a keyboard-activatable button');
  const img = openBtn.querySelector('img.tr-entry-shot');
  assert.ok(img, 'photo renders an img element');
  assert.strictEqual(img.getAttribute('src'), '/app/transcripts/api/media/20200115/import.image/113000_0/original.jpg');
  assert.strictEqual(img.getAttribute('width'), '1200');
  assert.strictEqual(img.getAttribute('height'), '1600');

  const captionPart = entry.querySelector('[data-photo-part="caption"]');
  const descPart = entry.querySelector('[data-photo-part="description"]');
  assert.ok(captionPart && descPart, 'caption and generated description are distinct blocks');
  assert.ok(captionPart.textContent.includes('Morning walk before the ferry'));
  assert.ok(!captionPart.textContent.includes('sunlit harbor'));
  assert.ok(descPart.textContent.includes('sunlit harbor'));
  assert.strictEqual(entry.querySelector('[data-time-source="upload_fallback"]'), null);

  openBtn.dispatchEvent({ type: 'click', bubbles: true });
  const modalImg = env.doc.querySelector('#trModalImage');
  assert.ok(modalImg, 'clicking the photo opens the lightbox');
  assert.strictEqual(modalImg.getAttribute('src'), '/app/transcripts/api/media/20200115/import.image/113000_0/original.jpg');
  assert.ok(env.doc.querySelector('.tr-modal-photo-caption')?.textContent.includes('Morning walk before the ferry'));
  assert.ok(env.doc.querySelector('.tr-modal-photo-desc')?.textContent.includes('sunlit harbor'));
});

test('imported photo: marks upload-time fallback and missing thinking while still showing the picture', async () => {
  const env = await createEnvironment(
    'https://journal.example/app/transcripts/20200115',
    'analyzed',
    false,
    [
      {
        key: '114500_0',
        stream: 'import.image',
        start: '11:45',
        end: '11:45',
        types: ['image'],
        data_state: { image: 'analyzed' },
      },
    ],
  );
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    data_state: { image: 'analyzed' },
    image_files: { 'original.png': '/app/transcripts/api/media/20200115/import.image/114500_0/original.png' },
    chunks: [
      {
        type: 'image',
        time: '11:45:00',
        markdown: '',
        source_ref: { raw: 'original.png' },
        photo: {
          width: 640,
          height: 480,
          caption: null,
          description: null,
          description_state: 'no_processing',
          time_source: 'upload_fallback',
          original_filename: 'clip.png',
          is_screenshot: false,
        },
      },
    ],
  });

  const entry = env.doc.querySelector('#trPanel .tr-entry-photo');
  assert.ok(entry?.querySelector('img.tr-entry-shot'), 'picture renders even without description');
  assert.ok(entry.querySelector('[data-time-source="upload_fallback"]'), 'upload-time fallback is indicated');
  const noProc = entry.querySelector('[data-photo-state="no_processing"]');
  assert.ok(noProc, 'missing thinking state is rendered');
  assert.ok(noProc.querySelector('a[href="/app/thinking/"]'), 'links to thinking setup');
});

test('imported photo: past day with only a morning photo recenters range onto the photo', async () => {
  const env = await createEnvironment(
    'https://journal.example/app/transcripts/20200115',
    'analyzed',
    false,
    [
      {
        key: '083000_0',
        stream: 'import.image',
        start: '08:30',
        end: '08:30',
        types: ['image'],
        data_state: { image: 'analyzed' },
      },
    ],
  );
  const pills = getZoomPills(env.doc);
  assert.strictEqual(pills.length, 1, 'sparse past day recenters onto its morning photo pill');
  assert.ok(pills[0].classList.contains('tr-zoom-pill-photo'));
});

test('imported photo: burst photos in the same minute split horizontally instead of stacking', async () => {
  const env = await createEnvironment(
    'https://journal.example/app/transcripts/20200115',
    'analyzed',
    false,
    [
      { key: '083000_0', stream: 'import.image', start: '08:30', end: '08:30', types: ['image'], data_state: { image: 'analyzed' } },
      { key: '083001_0', stream: 'import.image', start: '08:30', end: '08:30', types: ['image'], data_state: { image: 'analyzed' } },
      { key: '083002_0', stream: 'import.image', start: '08:30', end: '08:30', types: ['image'], data_state: { image: 'analyzed' } },
    ],
  );
  const pills = getZoomPills(env.doc);
  assert.strictEqual(pills.length, 3, 'all three burst photos render in the zoom rail');
  const lefts = pills.map(pill => pill.style.left);
  assert.strictEqual(new Set(lefts).size, 3, 'each burst photo receives its own horizontal sub-column: ' + lefts.join(', '));
});

test('torn JSONL banner preserves valid turns, gates set-aside to allowlisted leaves, confirms via SolQuestion, and reloads fresh', async () => {
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false);
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    chunks: [
      { type: 'audio', time: '11:45:01', timestamp: 1, markdown: 'kept valid turn one' },
      { type: 'audio', time: '11:45:03', timestamp: 3, markdown: 'kept valid turn two' },
    ],
    damaged_lines: [
      {
        type: 'audio',
        file: 'chronicle/20200115/room/114500_300/audio.jsonl',
        valid: 3,
        damaged: 1,
        truncated_tail: true,
        interior: 0,
      },
      {
        type: 'transcript',
        file: 'chronicle/20200115/room/114500_300/conversation_transcript.jsonl',
        valid: 2,
        damaged: 1,
        truncated_tail: false,
        interior: 1,
      },
    ],
  });

  const banner = env.doc.getElementById('trDamagedNotice');
  assert.strictEqual(banner.hidden, false);
  assert.ok(banner.classList.contains('visible'));
  assert.ok(env.doc.querySelector('#trPanel').innerHTML.includes('kept valid turn one'), 'valid turns stay visible below banner');
  const detailsItems = banner.querySelectorAll('.tr-damaged-list li');
  assert.strictEqual(detailsItems.length, 2, 'technical details list both damaged files');
  assert.ok(detailsItems[0].textContent.includes('chronicle/20200115/room/114500_300/audio.jsonl'));
  assert.ok(!banner.textContent.includes('/Users/') && !banner.textContent.includes('/home/'));

  const setAsideBtn = banner.querySelector('button[data-action="set-aside-damaged"]');
  assert.ok(setAsideBtn, 'eligible audio.jsonl exposes set-aside action');
  setAsideBtn.dispatchEvent({ type: 'click' });
  await new Promise(r => setTimeout(r, 10));

  assert.strictEqual(env.solQuestions.length, 1, 'uses SolQuestion in-page confirm dialog');
  const post = env.posts.find(p => p.url === '/app/health/api/integrity/set-aside-lines');
  assert.ok(post, 'posts to /app/health/api/integrity/set-aside-lines');
  assert.deepStrictEqual(
    post.body,
    {
      paths: [
        'chronicle/20200115/room/114500_300/audio.jsonl',
        'chronicle/20200115/room/114500_300/conversation_transcript.jsonl',
      ],
    },
    'allowlisted transcript leaves including conversation_transcript.jsonl are sent'
  );

  // Reloading fresh clears the banner when damaged_lines is empty.
  assert.strictEqual(env.segmentGetRequests.length, 2, 'fetches segment fresh after set-aside');
  env.segmentGetRequests[1].resolve('analyzed', {
    chunks: [{ type: 'audio', time: '11:45:01', timestamp: 1, markdown: 'kept valid turn one' }],
    damaged_lines: [],
  });
  await new Promise(r => setTimeout(r, 10));
  assert.strictEqual(banner.hidden, true);
  assert.strictEqual(banner.classList.contains('visible'), false);
});

test('torn JSONL banner sends per-display and per-source transcripts and leaves set-aside lines out', async () => {
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false);
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  const segment = 'chronicle/20200115/room/114500_300';
  const sent = ['114500_300_audio.jsonl', 'center_DP-3_screen.jsonl', 'mic_audio.jsonl'];
  await env.releasePendingSegmentGets('analyzed', {
    chunks: [{ type: 'audio', time: '11:45:01', timestamp: 1, text: 'a turn' }],
    damaged_lines: [...sent, 'browser_pages.wedged-1700000000-lines.jsonl'].map(leaf => (
      { type: 'audio', file: `${segment}/${leaf}`, valid: 2, damaged: 1, truncated_tail: false, interior: 1 }
    )),
  });
  const banner = env.doc.getElementById('trDamagedNotice');
  banner.querySelector('button[data-action="set-aside-damaged"]').dispatchEvent({ type: 'click' });
  await new Promise(r => setTimeout(r, 10));
  const post = env.posts.find(p => p.url === '/app/health/api/integrity/set-aside-lines');
  assert.deepStrictEqual(post.body, { paths: sent.map(leaf => `${segment}/${leaf}`) });
});

test('torn JSONL banner sends imported_audio.jsonl and excludes non-allowlisted leaves', async () => {
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false);
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    chunks: [{ type: 'audio', time: '11:45:01', timestamp: 1, text: 'imported audio turn' }],
    damaged_lines: [
      { type: 'audio', file: 'chronicle/20200115/room/114500_300/imported_audio.jsonl', valid: 2, damaged: 1, truncated_tail: false, interior: 1 },
      { type: 'audio', file: 'chronicle/20200115/room/114500_300/events.jsonl', valid: 1, damaged: 1, truncated_tail: false, interior: 1 },
    ],
  });
  const banner = env.doc.getElementById('trDamagedNotice');
  const setAsideBtn = banner.querySelector('button[data-action="set-aside-damaged"]');
  assert.ok(setAsideBtn, 'imported_audio.jsonl exposes set-aside action');
  setAsideBtn.dispatchEvent({ type: 'click' });
  await new Promise(r => setTimeout(r, 10));
  const post = env.posts.find(p => p.url === '/app/health/api/integrity/set-aside-lines');
  assert.deepStrictEqual(
    post.body,
    { paths: ['chronicle/20200115/room/114500_300/imported_audio.jsonl'] },
    'only allowlisted imported_audio.jsonl is sent; events.jsonl is excluded'
  );
});

test('torn JSONL banner hides set-aside button when every damaged leaf is outside the backend allowlist', async () => {
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false);
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    chunks: [{ type: 'transcript', time: '11:45:01', timestamp: 1, text: 'imported turn' }],
    damaged_lines: [
      { type: 'audio', file: 'chronicle/20200115/room/114500_300/events.jsonl', valid: 4, damaged: 1, truncated_tail: true, interior: 0 },
      { type: 'image', file: 'chronicle/20200115/room/114500_300/photo_01.jsonl', valid: 1, damaged: 1, truncated_tail: false, interior: 1 },
      { type: 'audio', file: 'chronicle/20200115/room/114500_300/mic_audio.wedged-1700000000-lines.jsonl', valid: 1, damaged: 1, truncated_tail: false, interior: 1 },
    ],
  });

  const banner = env.doc.getElementById('trDamagedNotice');
  assert.strictEqual(banner.hidden, false);
  assert.strictEqual(banner.querySelector('button[data-action="set-aside-damaged"]'), null, 'no dead HTTP 400 button for unsupported leaves');
  assert.strictEqual(banner.querySelectorAll('.tr-damaged-list li').length, 3);
});

test('timeline pills, day rail, and detail view render honest modality-aware processing_reason_code states without pending or looping retry', async () => {
  const segs = [
    { key: '111000_60', stream: 'room', start: '11:10', end: '11:11', types: ['audio'], data_state: { audio: 'empty' }, processing_reason_code: { audio: 'no_decodable_audio' } },
    { key: '111500_60', stream: 'room', start: '11:15', end: '11:16', types: ['audio'], data_state: { audio: 'empty' }, processing_reason_code: { audio: 'no_speech' } },
    { key: '112000_60', stream: 'room', start: '11:20', end: '11:21', types: ['screen'], data_state: { screen: 'empty' }, processing_reason_code: { screen: 'no_decodable_frames' } },
    { key: '112500_60', stream: 'room', start: '11:25', end: '11:26', types: ['audio'], data_state: { audio: 'failed_final' }, processing_reason_code: { audio: 'corrupt_input' } },
    { key: '113000_60', stream: 'room', start: '11:30', end: '11:31', types: ['screen'], data_state: { screen: 'failed_final' }, processing_reason_code: { screen: 'corrupt_input' } },
    { key: '113500_60', stream: 'room', start: '11:35', end: '11:36', types: ['audio'], data_state: { audio: 'failed' }, processing_reason_code: { audio: 'analysis_failed' } },
    { key: '114000_60', stream: 'room', start: '11:40', end: '11:41', types: ['audio'], data_state: { audio: 'purged' } },
  ];
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, segs, {
    audioRanges: [{ start: '11:25', end: '11:26', streams: ['room'], state: 'pending' }],
    screenRanges: [{ start: '11:20', end: '11:21', streams: ['room'], state: 'pending' }],
  });

  const pills = getZoomPills(env.doc);
  assert.strictEqual(pills.length, 7);
  for (const pill of pills) {
    assert.strictEqual(pill.classList.contains('tr-zoom-pill-pending'), false, 'settled or failed pills never get pending class: ' + pill.dataset.key);
    assert.ok(!pill.title.includes('· pending'), 'settled or failed pills never say pending: ' + pill.title);
  }
  const dayBlocks = env.doc.querySelectorAll('#trSegments .tr-seg');
  for (const block of dayBlocks) {
    assert.strictEqual(block.classList.contains('tr-seg-pending'), false, 'day rail derives honest state from overlapping segments');
    assert.ok(!block.title.includes('· pending'), 'day rail never labels failed_final or empty as pending: ' + block.title);
  }

  // 1. empty + no_decodable_audio -> trash action, zero retry button
  pills[0].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve('empty', {
    chunks: [],
    data_state: { audio: 'empty' },
    processing_reason_code: { audio: 'no_decodable_audio' },
  });
  await new Promise(r => setTimeout(r, 10));
  assert.strictEqual(env.doc.querySelector('#trPanel .tr-analyze-action'), null, 'no retry button on no_decodable_audio');
  assert.ok(env.doc.querySelector('#trPanel .tr-trash-segment-action'), 'offers move segment to trash on no_decodable_audio');

  // 2. empty + no_speech -> calm, zero retry and zero trash button
  pills[1].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve('empty', {
    chunks: [],
    data_state: { audio: 'empty' },
    processing_reason_code: { audio: 'no_speech' },
  });
  await new Promise(r => setTimeout(r, 10));
  assert.strictEqual(env.doc.querySelector('#trPanel .tr-analyze-action'), null);
  assert.strictEqual(env.doc.querySelector('#trPanel .tr-trash-segment-action'), null);

  // 3. screen empty + no_decodable_frames -> trash action, zero retry, never claims no speech
  pills[2].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve('empty', {
    chunks: [],
    data_state: { screen: 'empty' },
    processing_reason_code: { screen: 'no_decodable_frames' },
  });
  await new Promise(r => setTimeout(r, 10));
  assert.strictEqual(env.doc.querySelector('#trPanel .tr-analyze-action'), null);
  assert.ok(env.doc.querySelector('#trPanel .tr-trash-segment-action'));
  assert.ok(!env.doc.querySelector('#trPanel').innerHTML.toLowerCase().includes('no speech'));

  // 4. audio failed_final + corrupt_input -> NO retry, offers trash + open backup
  pills[3].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve('failed_final', {
    chunks: [],
    data_state: { audio: 'failed_final' },
    processing_reason_code: { audio: 'corrupt_input' },
  });
  await new Promise(r => setTimeout(r, 10));
  assert.strictEqual(env.doc.querySelector('#trPanel .tr-analyze-action'), null, 'no looping retry on failed_final');
  const trashAction = env.doc.querySelector('#trPanel .tr-trash-segment-action');
  assert.ok(trashAction, 'offers move segment to trash on failed_final');
  assert.ok(env.doc.querySelector('#trPanel a[href="/app/health/#backup"]'), 'links open backup on failed_final');
  env.doc.getElementById('trPanel').dispatchEvent({ type: 'click', target: trashAction, preventDefault: () => {} });
  assert.strictEqual(env.doc.getElementById('trDeleteSegmentModal').style.display, 'flex', 'clicking trash button opens existing segment delete modal');
  env.doc.getElementById('trDeleteSegmentModal').style.display = 'none';

  // 5. screen failed_final + corrupt_input -> NO retry, screen-specific explanation
  pills[4].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve('failed_final', {
    chunks: [],
    data_state: { screen: 'failed_final' },
    processing_reason_code: { screen: 'corrupt_input' },
  });
  await new Promise(r => setTimeout(r, 10));
  assert.strictEqual(env.doc.querySelector('#trPanel .tr-analyze-action'), null);
  assert.ok(env.doc.querySelector('#trPanel .tr-trash-segment-action'));

  // 6. retryable audio failed -> retains try again reprocess control
  pills[5].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve('failed', {
    chunks: [],
    data_state: { audio: 'failed' },
    processing_reason_code: { audio: 'analysis_failed' },
  });
  await new Promise(r => setTimeout(r, 10));
  assert.ok(env.doc.querySelector('#trPanel .tr-analyze-action'), 'retryable transient failure retains reprocess button');
});

test('unrecorded missing original adds distinct warning class while recorded removal stays quiet', async () => {
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false);
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    chunks: [{ type: 'audio', time: '11:45:01', timestamp: 1, text: 'transcript remains' }],
    media_purged: { audio: true, screen: false },
    media_removal: {
      audio: 'MISSING-UNRECORDED-REASON',
      screen: null,
      audio_in_trash: false,
      screen_in_trash: false,
      audio_missing_unrecorded: true,
    },
  });
  const html = env.doc.querySelector('#tr-tabpanel-transcript').innerHTML;
  assert.ok(html.includes('tr-purge-notice--unrecorded') && html.includes('data-missing-unrecorded="true"'), html);
  assert.ok(html.includes('MISSING-UNRECORDED-REASON'), html);
});

test('library photo: shows device label, pending slot, 512 px lightbox cap class, and library-stays trash line', async () => {
  const env = await createEnvironment(
    'https://journal.example/app/transcripts/20200115',
    'analyzed',
    false,
    [
      {
        key: '141200_0',
        stream: 'photos',
        start: '14:12',
        end: '14:12',
        types: ['image'],
        data_state: { image: 'analyzed' },
      },
    ],
  );
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    data_state: { image: 'analyzed' },
    image_files: { 'original.jpg': '/app/transcripts/api/media/20200115/photos/141200_0/original.jpg' },
    chunks: [
      {
        type: 'image',
        time: '14:12:00',
        markdown: '',
        source_ref: { raw: 'original.jpg' },
        photo: {
          width: 512,
          height: 384,
          caption: null,
          description: null,
          description_state: 'pending',
          time_source: 'library_metadata',
          is_screenshot: false,
          source_kind: 'photos',
          device_name: 'Test Phone',
          library_copy: true,
        },
      },
    ],
  });

  const entry = env.doc.querySelector('#trPanel .tr-entry-photo');
  assert.ok(entry, 'library photo renders in transcript panel');
  const label = entry.querySelector('.tr-shot-label');
  assert.ok(label && label.textContent.includes('Test Phone'), 'library photo label includes device name');
  const pending = entry.querySelector('[data-photo-state="pending"]');
  assert.ok(pending && pending.textContent.trim().length > 0, 'pending library photo renders pending description slot');

  entry.querySelector('button.tr-entry-shot-open').dispatchEvent({ type: 'click', bubbles: true });
  const modalImg = env.doc.querySelector('#trModalImage');
  assert.ok(modalImg && modalImg.classList.contains('tr-modal-img-cap-512'), '512 px library copy carries lightbox cap class');
  const modalBadge = env.doc.querySelector('.tr-modal-badge');
  assert.ok(modalBadge && modalBadge.textContent.includes('Test Phone'), 'lightbox header carries library photo label');
  env.doc.querySelector('.tr-modal-close').dispatchEvent({ type: 'click', bubbles: true });

  const trashBtn = env.doc.querySelector('#trDeleteBtn');
  assert.ok(trashBtn && trashBtn.classList.contains('visible'), 'library photo segment offers single-photo delete');
  trashBtn.dispatchEvent({ type: 'click', bubbles: true });
  const libraryLine = env.doc.querySelector('#trDeleteSegmentModalBody .tr-delete-photo-library');
  assert.ok(libraryLine && libraryLine.textContent.trim().length > 0, 'delete dialog includes library-stays boundary line');
});

test('folder segments render chronological activity, inline cards, hide tab strip when activity-only, and carry folder delete reassurance', async () => {
  const env = await createEnvironment(
    'https://journal.example/app/transcripts/20200115',
    'analyzed',
    false,
    [
      {
        key: '104000_300',
        stream: 'laptop_folder_0123456789ab',
        start: '10:40',
        end: '10:45',
        types: ['folder_activity'],
        data_state: { folder_activity: 'analyzed' },
        folder: {
          folder_id: 'dl-1',
          folder_name: 'Downloads',
          file_count: 1,
          content_count: 0,
          details_only_count: 1,
          activity_only: true,
          kinds: [],
          facet: { name: 'work', title: 'Work', color: '#2E6F9E', icon: null, emoji: null },
        },
      },
      {
        key: '110000_300',
        stream: 'laptop_folder_0123456789ab',
        start: '11:00',
        end: '11:05',
        types: ['audio'],
        data_state: { audio: 'analyzed' },
        folder: {
          folder_id: 'dl-1',
          folder_name: 'Downloads',
          file_count: 2,
          content_count: 1,
          details_only_count: 1,
          activity_only: false,
          kinds: ['documents'],
          facet: null,
        },
      },
    ],
    { journalClock: seededJournalClock('America/Denver') },
  );
  const pills = getZoomPills(env.doc);
  assert.strictEqual(pills.length, 2);
  assert.ok(pills[0].classList.contains('tr-zoom-pill-folder'));

  // 1. Activity-only folder segment hides tab bar and omits analysis in delete dialog.
  pills[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    data_state: { folder_activity: 'analyzed' },
    md_files: { screen_text: '## 00:00 · Folder: Downloads\n- Added installer\\.dmg\n' },
    folder_activity: {
      folder_id: 'dl-1',
      folder_name: 'Downloads',
      activity_only: true,
      facet: { name: 'work', title: 'Work', color: '#2E6F9E', icon: null, emoji: null },
      file_count: 1,
      content_count: 0,
      details_only_count: 1,
      kinds: [],
      events: [
        {
          key: 'ev1',
          event: 'added',
          verb: 'added',
          path: 'installer.dmg',
          previous_path: null,
          at: '2020-01-15T10:42:17+05:45',
          offset_ms: 137000,
          size: 58000000,
          origin_domain: 'mozilla.org',
          details_only: true,
          kind: null,
          landed_file: null,
        },
      ],
      inline_cards: [],
    },
  });
  assert.ok(!env.doc.querySelector('#trTabs').classList.contains('visible'), 'activity-only folder hides tab strip');
  assert.ok(env.doc.querySelector('#trPanel .tr-folder-activity-card'), 'renders folder activity card');
  assert.ok(env.doc.querySelector('#trPanel .tr-folder-ev-details'), 'renders details-only pill');
  const eventTimes = () => Array.from(env.doc.querySelectorAll('#trPanel .tr-folder-ev-time')).map(el => el.textContent);
  assert.deepStrictEqual(eventTimes(), ['10:42:17'], 'an event reads on the clock its segment is keyed on');
  assert.strictEqual(env.doc.querySelectorAll('#trPanel .tr-folder-inline-card').length, 0);

  env.doc.querySelector('#trDeleteBtn').dispatchEvent({ type: 'click', bubbles: true });
  const actParts = Array.from(env.doc.querySelectorAll('#trDeleteSegmentModalBody .tr-delete-segment-list li'));
  assert.strictEqual(actParts.length, 1, 'activity-only folder delete lists folder activity only (no analysis)');
  assert.ok(env.doc.querySelector('#trDeleteSegmentModalBody .tr-delete-folder-stays'), 'delete dialog shows folder stays reassurance');
  env.doc.querySelector('#trDeleteSegmentModalCancel').dispatchEvent({ type: 'click', bubbles: true });

  // 2. Content-bearing folder segment renders inline revision card directly below activity card.
  pills[1].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    data_state: { audio: 'analyzed' },
    md_files: { screen_text: '## 00:00 · Folder: Downloads\n- Changed report\\.pdf\n' },
    folder_activity: {
      folder_id: 'dl-1',
      folder_name: 'Downloads',
      activity_only: false,
      facet: null,
      file_count: 2,
      content_count: 1,
      details_only_count: 1,
      kinds: ['documents'],
      events: [
        {
          key: 'ev2',
          event: 'changed',
          verb: 'revised',
          path: 'report.pdf',
          previous_path: null,
          at: '2020-01-15T11:01:00Z',
          offset_ms: 60000,
          size: 420000,
          origin_domain: null,
          details_only: false,
          kind: 'documents',
          landed_file: 'document_transcript.md',
        },
        {
          key: 'ev3',
          event: 'renamed',
          verb: 'renamed',
          path: 'notes/new.txt',
          previous_path: 'notes/old.txt',
          at: '2020-01-15T11:02:00Z',
          offset_ms: 120000,
          size: 120,
          origin_domain: null,
          details_only: true,
          kind: null,
          landed_file: null,
        },
      ],
      inline_cards: [
        {
          kind: 'documents',
          path: 'report.pdf',
          file_type: 'pdf',
          at: '2020-01-15T11:01:00Z',
          is_revision: true,
          markdown: '# report.pdf\n\nUpdated body.',
        },
      ],
    },
  });
  assert.deepStrictEqual(eventTimes(), ['11:01:00', '11:02:00']);
  assert.strictEqual(env.doc.querySelectorAll('#trPanel .tr-folder-inline-card').length, 1);
  assert.ok(env.doc.querySelector('#trPanel .tr-folder-pill.is-revision'), 'renders revision badge');
});

function sampleRetargetOptions() {
  return [
    { tag: 'en-US', autonym: 'English', tier: 'baseline', offer_state: 'baseline', model_bytes: 0, incremental_bytes: 0, total_bytes_complete: true },
    { tag: 'de', autonym: 'Deutsch', tier: 'baseline', offer_state: 'baseline', model_bytes: 0, incremental_bytes: 0, total_bytes_complete: true },
    { tag: 'es-419', autonym: 'español (Latinoamérica)', tier: 'baseline', offer_state: 'baseline', model_bytes: 0, incremental_bytes: 0, total_bytes_complete: true },
    { tag: 'fr', autonym: 'français', tier: 'baseline', offer_state: 'baseline', model_bytes: 0, incremental_bytes: 0, total_bytes_complete: true },
    { tag: 'it', autonym: 'italiano', tier: 'baseline', offer_state: 'baseline', model_bytes: 0, incremental_bytes: 0, total_bytes_complete: true },
    { tag: 'te', autonym: 'తెలుగు', tier: 'local_pilot', offer_state: 'pilot_enrolled', model_bytes: 660678093, incremental_bytes: null, total_bytes_complete: false },
  ];
}

function samplePendingSource(overrides = {}) {
  return {
    source_id: 'mic_audio.wav',
    unit_id: 'u1',
    audio_file: '/app/transcripts/api/serve_file/20200115/room/114500_300/mic_audio.wav',
    original_available: true,
    in_trash: false,
    state: 'pending',
    cas_revision: 'v1:u1:0:aaaa',
    bound_language: { tag: 'te', autonym: 'తెలుగు', origin: 'explicit_setting', correction_revision: 0 },
    wait: {
      state: 'offline_retrying',
      tone: 'calm',
      lane: 'local',
      model_bytes: 660678093,
      bytes_received: 148000000,
      bytes_total: null,
      total_bytes_complete: false,
      resumable_bytes: 148000000,
      reason_code: 'offline',
      next_action: 'wait_automatic',
    },
    retarget_allowed: true,
    published_provenance: null,
    ...overrides,
  };
}

test('zero-chunk audio player renders on normal segment open and Audio tab, plus legacy negative twins and zero-chunk analyzed fold', async () => {
  const segs = [
    { key: '114500_300', stream: 'room', start: '11:45', end: '11:50', types: ['audio'], data_state: {} },
    { key: '115500_300', stream: 'room', start: '11:55', end: '12:00', types: ['audio'], data_state: { audio: 'pending' } },
  ];
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'pending', false, segs);
  const pills = getZoomPills(env.doc);

  // 1. holds_location: true + empty data_state + pending audio_speech mounts Audio tab and playable <audio> above wait card
  pills[0].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve('pending', {
    chunks: [],
    data_state: {},
    holds_location: true,
    audio_speech: {
      schema_version: 1,
      primary_source_id: 'mic_audio.wav',
      default_language: { tag: 'en-US', autonym: 'English' },
      sources: [samplePendingSource()],
      retarget_options: sampleRetargetOptions(),
    },
  });
  await new Promise((r) => setTimeout(r, 15));

  const trPane = env.doc.querySelector('#tr-tabpanel-transcript');
  assert.ok(trPane.querySelector('audio[data-role="segment-audio"]'), 'transcript tab renders playable <audio> with zero chunks');
  assert.ok(trPane.querySelector('.tr-speech-wait'), 'transcript tab renders inline waiting card');

  const audioTabBtn = env.doc.querySelector('#trTabs .tr-tab[data-tab="audio"]');
  assert.ok(audioTabBtn, 'Audio tab mounts from audio_speech even when data_state.audio is absent');
  audioTabBtn.dispatchEvent({ type: 'click' });
  const auPane = env.doc.querySelector('#tr-tabpanel-audio');
  assert.ok(auPane.querySelector('audio[data-role="segment-audio"]'), 'audio tab renders playable <audio> with zero chunks');
  assert.ok(auPane.querySelector('.tr-speech-wait'), 'audio tab renders inline waiting card');

  // 2. Legacy zero-chunk segment with audio_file mounts player without optional speech UI
  pills[1].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve('pending', {
    chunks: [],
    data_state: { audio: 'pending' },
    audio_file: '/app/transcripts/api/serve_file/20200115/room/115500_300/audio.wav',
  });
  await new Promise((r) => setTimeout(r, 15));
  const legacyPane = env.doc.querySelector('#tr-tabpanel-transcript');
  assert.ok(legacyPane.querySelector('audio[data-role="segment-audio"]'), 'legacy zero-chunk pending segment mounts playable audio');
  assert.strictEqual(legacyPane.querySelector('.tr-speech-source'), null, 'no optional speech UI when audio_speech absent');

  // 3. Negative twins: purged, failed_final, no_decodable_audio, granola render ZERO <audio>
  for (const neg of [
    { data_state: { audio: 'purged' }, media_removal: { audio: 'removed' } },
    { data_state: { audio: 'failed_final' }, processing_reason_code: { audio: 'corrupt_input' } },
    { data_state: { audio: 'empty' }, processing_reason_code: { audio: 'no_decodable_audio' } },
    { data_state: { audio: 'analyzed' }, granola: { title: 'Note', notes: 'hi' } },
  ]) {
    pills[0].dispatchEvent({ type: 'click' });
    env.segmentGetRequests.at(-1).resolve('empty', {
      chunks: [],
      audio_file: '/app/transcripts/api/serve_file/20200115/room/114500_300/raw.wav',
      ...neg,
    });
    await new Promise((r) => setTimeout(r, 15));
    assert.strictEqual(env.doc.querySelector('#trPanel audio[data-role="segment-audio"]'), null, 'negative twin renders zero audio');
  }

  // 4. Zero-chunk analyzed-only audio_speech (e.g. silent Telugu) renders player + empty state + collapsed provenance
  pills[0].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve('empty', {
    chunks: [],
    data_state: { audio: 'empty' },
    processing_reason_code: { audio: 'no_speech' },
    audio_speech: {
      schema_version: 1,
      primary_source_id: 'mic_audio.wav',
      sources: [samplePendingSource({
        state: 'analyzed',
        wait: null,
        retarget_allowed: false,
        published_provenance: { spoken_tag: 'te', spoken_autonym: 'తెలుగు', timing_precision: 'token_starts' },
      })],
      retarget_options: sampleRetargetOptions(),
    },
  });
  await new Promise((r) => setTimeout(r, 15));
  const silentPane = env.doc.querySelector('#tr-tabpanel-transcript');
  assert.ok(silentPane.querySelector('audio[data-role="segment-audio"]'), 'zero-chunk analyzed source keeps playable audio');
  assert.ok(silentPane.querySelector('.surface-state--empty'), 'renders no_speech empty state');
  const prov = silentPane.querySelector('details[data-role="speech-provenance"]');
  assert.ok(prov && !prov.hasAttribute('open'), 'collapsed provenance renders for zero-chunk analyzed source');
});

test('same-source playback and focus survive retarget drawer, Escape, cancel, 200 OK, 409 revision_mismatch, and pending->analyzed refresh without reparenting', async () => {
  let postMode = 'ok';
  let holdPost = null;
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'pending', false, undefined, {
    postResponse: (record) => {
      if (holdPost) {
        return new Promise((resolve) => { holdPost.resolve = resolve; });
      }
      if (postMode === 'revision_mismatch') {
        return { status: 409, body: { reason_code: 'revision_mismatch', error: 'Changed' } };
      }
      return {
        status: 200,
        body: {
          status: 'retargeted',
          idempotent_replay: postMode === 'replay',
          source_id: record.body.source_id,
          cas_revision: 'v1:u1:1:aaaa',
          bound_language: { tag: record.body.language, autonym: 'English', origin: 'owner_correction', correction_revision: 1 },
        },
      };
    },
  });

  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  const initialAudioSpeech = {
    schema_version: 1,
    primary_source_id: 'mic_audio.wav',
    default_language: { tag: 'en-US', autonym: 'English' },
    sources: [samplePendingSource()],
    retarget_options: sampleRetargetOptions(),
  };
  env.segmentGetRequests.at(-1).resolve('pending', { chunks: [], data_state: { audio: 'pending' }, audio_speech: initialAudioSpeech });
  await new Promise((r) => setTimeout(r, 15));

  const pane = env.doc.querySelector('#tr-tabpanel-transcript');
  const origAudio = pane.querySelector('audio[data-role="segment-audio"]');
  const origParent = origAudio.parentElement;
  origAudio.currentTime = 4;
  origAudio.play();
  assert.strictEqual(origAudio._playing, true);

  // Open drawer -> focus on active pane's select
  pane.querySelector('[data-action="open-retarget"]').dispatchEvent({ type: 'click' });
  const select = pane.querySelector('[data-role="retarget-lang"]');
  assert.strictEqual(env.doc.activeElement, select, 'open moves focus to retarget language select');
  assert.strictEqual(pane.querySelector('audio[data-role="segment-audio"]'), origAudio);
  assert.strictEqual(origAudio.currentTime, 4);
  assert.strictEqual(origAudio._playing, true);

  // Change draft select -> strict identity kept, size note updates
  select.value = 'te';
  select.dispatchEvent({ type: 'change', target: select });
  assert.strictEqual(env.doc.activeElement, select, 'focus stays on exact select node');
  assert.strictEqual(pane.querySelector('[data-role="retarget-lang"]'), select);
  assert.strictEqual(pane.querySelector('[data-role="retarget-size-note"]').hidden, false, 'local pilot size note shown');

  // Escape closes drawer and returns focus to trigger
  pane.querySelector('[data-role="retarget-drawer"]').dispatchEvent({ type: 'keydown', key: 'Escape' });
  assert.strictEqual(env.doc.activeElement, pane.querySelector('[data-action="open-retarget"]'), 'Escape returns focus to trigger');
  assert.strictEqual(pane.querySelector('audio[data-role="segment-audio"]'), origAudio);
  assert.strictEqual(origAudio._playing, true);

  // Reopen & cancel button returns focus to trigger
  pane.querySelector('[data-action="open-retarget"]').dispatchEvent({ type: 'click' });
  pane.querySelector('[data-action="cancel-retarget"]').dispatchEvent({ type: 'click' });
  assert.strictEqual(env.doc.activeElement, pane.querySelector('[data-action="open-retarget"]'), 'cancel returns focus to trigger');

  // Reopen & submit with in-flight busy check (aria-disabled/aria-busy, NOT .disabled = true) + duplicate suppression
  pane.querySelector('[data-action="open-retarget"]').dispatchEvent({ type: 'click' });
  const select2 = pane.querySelector('[data-role="retarget-lang"]');
  select2.value = 'en-US';
  select2.dispatchEvent({ type: 'change', target: select2 });
  const submitBtn = pane.querySelector('[data-action="submit-retarget"]');
  holdPost = {};
  submitBtn.dispatchEvent({ type: 'click' });
  submitBtn.dispatchEvent({ type: 'click' }); // duplicate click ignored
  assert.strictEqual(env.posts.length, 1, 'duplicate click sends zero second POST');
  assert.strictEqual(submitBtn.disabled, false, 'uses aria-disabled instead of disabled so focus never drops');
  assert.strictEqual(submitBtn.getAttribute('aria-disabled'), 'true');
  assert.strictEqual(submitBtn.getAttribute('aria-busy'), 'true');
  assert.deepStrictEqual(env.posts[0].body, {
    modality: 'audio',
    intent: 'retarget_pending_language',
    source_id: 'mic_audio.wav',
    language: 'en-US',
    expected_revision: 'v1:u1:0:aaaa',
  });

  // Resolve 200 OK + follow-up in-place GET -> audio untouched, receipt & focus preserved!
  holdPost.resolve({
    status: 200,
    body: {
      status: 'retargeted',
      idempotent_replay: false,
      source_id: 'mic_audio.wav',
      cas_revision: 'v1:u1:1:aaaa',
      bound_language: { tag: 'en-US', autonym: 'English', origin: 'owner_correction', correction_revision: 1 },
    },
  });
  holdPost = null;
  await new Promise((r) => setTimeout(r, 15));
  env.segmentGetRequests.at(-1).resolve('pending', {
    chunks: [],
    data_state: { audio: 'pending' },
    audio_speech: {
      ...initialAudioSpeech,
      sources: [samplePendingSource({
        cas_revision: 'v1:u1:1:aaaa',
        bound_language: { tag: 'en-US', autonym: 'English', origin: 'owner_correction', correction_revision: 1 },
      })],
    },
  });
  await new Promise((r) => setTimeout(r, 15));
  assert.strictEqual(pane.querySelector('audio[data-role="segment-audio"]'), origAudio, 'audio identity survives 200 + refresh');
  assert.strictEqual(origAudio.parentElement, origParent, 'zero reparenting on 200 + refresh');
  assert.strictEqual(origAudio.currentTime, 4);
  assert.strictEqual(origAudio._playing, true);
  const statusAfterOk = pane.querySelector('[data-role="retarget-status"]');
  assert.strictEqual(env.doc.activeElement, statusAfterOk, 'focus lands on status receipt after 200 + refresh');
  assert.strictEqual(statusAfterOk.textContent, env.window.JournalI18n.render('journal.window.transcripts.speech.retarget.saved', [['language', 'English']]));

  // 409 revision_mismatch -> refresh succeeds -> audio survives, cas_revision updates, receipt & focus preserved
  postMode = 'revision_mismatch';
  pane.querySelector('[data-action="open-retarget"]').dispatchEvent({ type: 'click' });
  pane.querySelector('[data-action="submit-retarget"]').dispatchEvent({ type: 'click' });
  await new Promise((r) => setTimeout(r, 15));
  env.segmentGetRequests.at(-1).resolve('pending', {
    chunks: [],
    data_state: { audio: 'pending' },
    audio_speech: {
      ...initialAudioSpeech,
      sources: [samplePendingSource({ cas_revision: 'v1:u1:2:bbbb' })],
    },
  });
  await new Promise((r) => setTimeout(r, 15));
  assert.strictEqual(pane.querySelector('audio[data-role="segment-audio"]'), origAudio);
  assert.strictEqual(origAudio.currentTime, 4);
  assert.strictEqual(origAudio._playing, true);
  assert.strictEqual(env.doc.activeElement, pane.querySelector('[data-role="retarget-status"]'));
  assert.strictEqual(
    pane.querySelector('[data-role="retarget-status"]').textContent,
    env.window.JournalI18n.render('journal.window.transcripts.speech.retarget.error.changed'),
  );

  // Pending -> analyzed transition via 409 already_analyzed keeps exact stationary <audio> in same parent!
  postMode = 'already_analyzed';
  const origPost = env.posts.length;
  // Override via failed refresh check next; first test pending -> analyzed transition via 200 refresh returning analyzed chunks
  postMode = 'ok';
  pane.querySelector('[data-action="open-retarget"]').dispatchEvent({ type: 'click' });
  pane.querySelector('[data-action="submit-retarget"]').dispatchEvent({ type: 'click' });
  await new Promise((r) => setTimeout(r, 15));
  env.segmentGetRequests.at(-1).resolve('analyzed', {
    chunks: [{
      type: 'audio',
      time: '11:45:04',
      timestamp: 4000,
      audio_url: '/app/transcripts/api/serve_file/20200115/room/114500_300/mic_audio.wav',
      audio_origin: 0,
      text: 'నష్టం',
    }],
    data_state: { audio: 'analyzed' },
    audio_speech: {
      ...initialAudioSpeech,
      sources: [samplePendingSource({
        state: 'analyzed',
        wait: null,
        retarget_allowed: false,
        published_provenance: { spoken_tag: 'te', spoken_autonym: 'తెలుగు', timing_precision: 'token_starts' },
      })],
    },
  });
  await new Promise((r) => setTimeout(r, 15));
  assert.strictEqual(pane.querySelector('audio[data-role="segment-audio"]'), origAudio, 'exact <audio> survives pending->analyzed');
  assert.strictEqual(origAudio.parentElement, origParent, 'zero reparenting across pending->analyzed');
  assert.strictEqual(origAudio.currentTime, 4);
  assert.strictEqual(origAudio._playing, true);
  assert.strictEqual(pane.querySelector('[data-action="open-retarget"]'), null, 'no retarget button once analyzed');
  origAudio.dispatchEvent({ type: 'timeupdate' });
  assert.ok(pane.querySelector('.tr-entry-audio').classList.contains('tr-entry-active'), 'promoted stationary audio drives timeupdate highlight');
  assert.ok(env.posts.length > origPost);
});

test('playing audio stops cleanly when source disappears, moves to Trash/purged, changes URL, switches tab/segment, or disposes', async () => {
  let postReply = { status: 409, body: { reason_code: 'raw_media_not_available' } };
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'pending', false, undefined, {
    postResponse: () => postReply,
  });
  const pills = getZoomPills(env.doc);
  pills[0].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve('pending', {
    chunks: [],
    data_state: { audio: 'pending' },
    audio_speech: { schema_version: 1, primary_source_id: 'mic_audio.wav', sources: [samplePendingSource()], retarget_options: sampleRetargetOptions() },
  });
  await new Promise((r) => setTimeout(r, 15));

  const pane = env.doc.querySelector('#tr-tabpanel-transcript');
  const audio1 = pane.querySelector('audio[data-role="segment-audio"]');
  audio1.currentTime = 4;
  audio1.play();

  // 1. 409 raw_media_not_available -> refresh flips to in_trash: true -> pauses & removes audio, renders Trash link
  pane.querySelector('[data-action="open-retarget"]').dispatchEvent({ type: 'click' });
  pane.querySelector('[data-action="submit-retarget"]').dispatchEvent({ type: 'click' });
  await new Promise((r) => setTimeout(r, 15));
  env.segmentGetRequests.at(-1).resolve('purged', {
    chunks: [],
    data_state: { audio: 'purged' },
    audio_speech: {
      schema_version: 1,
      primary_source_id: 'mic_audio.wav',
      sources: [samplePendingSource({ original_available: false, in_trash: true, retarget_allowed: false, audio_file: null })],
      retarget_options: sampleRetargetOptions(),
    },
  });
  await new Promise((r) => setTimeout(r, 15));
  assert.strictEqual(audio1._playing, false, 'Trash transition pauses pre-removal audio');
  assert.strictEqual(audio1.currentTime, 0, 'Trash transition resets playhead');
  assert.strictEqual(pane.querySelector('audio[data-role="segment-audio"]'), null);
  assert.ok(pane.querySelector('a[href="/app/settings#trash"]'), 'Trash card links to Trash');
  assert.strictEqual(pane.querySelector('[data-action="open-retarget"]'), null);

  // 2. Switching segment pauses active audio
  pills[1].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve('pending', {
    chunks: [],
    data_state: { audio: 'pending' },
    audio_speech: { schema_version: 1, primary_source_id: 'mic_audio.wav', sources: [samplePendingSource()], retarget_options: sampleRetargetOptions() },
  });
  await new Promise((r) => setTimeout(r, 15));
  const audio2 = env.doc.querySelector('#tr-tabpanel-transcript audio[data-role="segment-audio"]');
  audio2.currentTime = 5;
  audio2.play();

  // Switching tab away from active pane pauses previous pane audio
  env.doc.querySelector('#trTabs .tr-tab[data-tab="audio"]').dispatchEvent({ type: 'click' });
  assert.strictEqual(audio2._playing, false, 'switching tabs pauses deactivated pane audio');

  // Disposing view pauses active audio
  const audio3 = env.doc.querySelector('#tr-tabpanel-audio audio[data-role="segment-audio"]');
  audio3.currentTime = 6;
  audio3.play();
  env.window.SolViews.dispose();
  assert.strictEqual(audio3._playing, false, 'disposing view pauses active audio');
});

test('multi-source independence, statement seek, timeupdate isolation, wait states, and dark baseline zero optional fetches', async () => {
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false);
  const pills = getZoomPills(env.doc);
  pills[0].dispatchEvent({ type: 'click' });
  const loopbackUrl = '/app/transcripts/api/serve_file/20200115/room/114500_300/loopback_audio.wav';
  env.segmentGetRequests.at(-1).resolve('analyzed', {
    chunks: [
      { type: 'audio', time: '11:45:02', timestamp: 2000, audio_url: loopbackUrl, audio_origin: 0, text: 'hello' },
      { type: 'audio', time: '11:45:28', timestamp: 28090, audio_url: loopbackUrl, audio_origin: 0, text: 'నష్టం' },
    ],
    data_state: { audio: 'analyzed' },
    audio_speech: {
      schema_version: 1,
      primary_source_id: 'mic_audio.wav',
      sources: [
        samplePendingSource(),
        {
          source_id: 'loopback_audio.wav',
          unit_id: 'u2',
          audio_file: loopbackUrl,
          original_available: true,
          in_trash: false,
          state: 'analyzed',
          cas_revision: 'v1:u2:0:bbbb',
          bound_language: { tag: 'te', autonym: 'తెలుగు', origin: 'journal_follow', correction_revision: 0 },
          wait: null,
          retarget_allowed: false,
          published_provenance: { spoken_tag: 'te', spoken_autonym: 'తెలుగు', timing_precision: 'token_starts' },
        },
      ],
      retarget_options: sampleRetargetOptions(),
    },
  });
  await new Promise((r) => setTimeout(r, 15));

  const pane = env.doc.querySelector('#tr-tabpanel-transcript');
  const players = pane.querySelectorAll('audio[data-role="segment-audio"]');
  assert.strictEqual(players.length, 2, 'both physical sources mount independent players');
  const micAudio = players.find((a) => a.dataset.sourceId === 'mic_audio.wav');
  const loopbackAudio = players.find((a) => a.dataset.sourceId === 'loopback_audio.wav');
  micAudio.currentTime = 3;
  micAudio.play();

  // Clicking statement seeks ONLY loopback_audio.wav and sets .tr-entry-active
  const entries = pane.querySelectorAll('.tr-entry-audio');
  entries[1].dispatchEvent({ type: 'click' });
  assert.strictEqual(loopbackAudio.currentTime, 28.09);
  assert.strictEqual(micAudio.currentTime, 3, 'pending mic audio playhead untouched by loopback seek');
  assert.ok(entries[1].classList.contains('tr-entry-active'), 'clicked statement highlighted immediately');

  // timeupdate on pending mic audio does NOT disturb analyzed statement highlight
  micAudio.currentTime = 1;
  micAudio.dispatchEvent({ type: 'timeupdate' });
  assert.ok(entries[1].classList.contains('tr-entry-active'), 'pending source timeupdate does not steal statement highlight');

  // Only 1 retarget trigger (for mic_audio.wav), zero for analyzed loopback_audio.wav
  const triggers = pane.querySelectorAll('[data-action="open-retarget"]');
  assert.strictEqual(triggers.length, 1);
  assert.strictEqual(triggers[0].dataset.sourceId, 'mic_audio.wav');

  // Collapsed provenance fold renders తెలుగు with lang="te" and token_starts honesty
  const prov = pane.querySelector('details[data-role="speech-provenance"]');
  assert.ok(prov && !prov.hasAttribute('open'));
  assert.ok(prov.querySelector('span[lang="te"]'));
  assert.strictEqual(
    prov.querySelector('[data-role="provenance-timing"]').textContent,
    env.window.JournalI18n.render('journal.window.transcripts.speech.provenance.timing.token.starts'),
  );

  // Dark baseline segment makes zero optional /reprocess calls and mounts zero .tr-speech-* nodes
  const fetchesBefore = env.requested.length;
  pills[1].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve('analyzed', {
    chunks: [{ type: 'audio', time: '11:55:01', timestamp: 1000, text: 'plain english' }],
    data_state: { audio: 'analyzed' },
    audio_file: '/app/transcripts/api/serve_file/20200115/room/115500_300/audio.opus',
  });
  await new Promise((r) => setTimeout(r, 15));
  assert.strictEqual(env.doc.querySelector('#trPanel .tr-speech-source'), null);
  assert.strictEqual(env.doc.querySelector('#trPanel .tr-speech-provenance'), null);
  assert.ok(!env.requested.slice(fetchesBefore).some((u) => u.includes('/reprocess') || u.includes('speech-packs')));
});

test('hindi warm zero-byte retarget note and indic-only provenance script note honor profile and baseline guards', async () => {
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false);
  const pills = getZoomPills(env.doc);

  // 1. Warm zero-byte Hindi option renders zero-extra note; baseline hides size note; null incremental falls back to model-only
  pills[0].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve('pending', {
    chunks: [],
    data_state: { audio: 'pending' },
    audio_speech: {
      schema_version: 1,
      primary_source_id: 'mic_audio.wav',
      journal_default_language: { tag: 'te', autonym: 'తెలుగు' },
      sources: [samplePendingSource({
        bound_language: { tag: 'te', autonym: 'తెలుగు', origin: 'explicit_setting', correction_revision: 0 },
      })],
      retarget_options: [
        { tag: 'en-US', autonym: 'English', tier: 'baseline', offer_state: 'baseline', model_bytes: 0, incremental_bytes: 0, total_bytes_complete: true },
        { tag: 'te', autonym: 'తెలుగు', tier: 'local_pilot', offer_state: 'pilot_enrolled', model_bytes: 660678093, incremental_bytes: null, total_bytes_complete: true },
        { tag: 'hi', autonym: 'हिन्दी', tier: 'local_pilot', offer_state: 'pilot_enrolled', model_bytes: 660678093, incremental_bytes: 0, total_bytes_complete: true },
      ],
    },
  });
  await new Promise((r) => setTimeout(r, 15));

  const pane = env.doc.querySelector('#tr-tabpanel-transcript');
  pane.querySelector('[data-action="open-retarget"]').dispatchEvent({ type: 'click' });
  const select = pane.querySelector('[data-role="retarget-lang"]');
  const sizeNote = pane.querySelector('[data-role="retarget-size-note"]');

  // Select te (incremental_bytes: null) -> model-only fallback (never falsely zero-extra)
  select.value = 'te';
  select.dispatchEvent({ type: 'change', target: select });
  assert.strictEqual(sizeNote.hidden, false);
  assert.strictEqual(
    sizeNote.textContent,
    env.window.JournalI18n.render('journal.window.transcripts.speech.retarget.size.note.model.only', [['language', 'తెలుగు'], ['model_size', '661 MB']]),
  );

  // Switch to warm Hindi (incremental_bytes: 0, total_bytes_complete: true) -> zero-extra note
  select.value = 'hi';
  select.dispatchEvent({ type: 'change', target: select });
  assert.strictEqual(sizeNote.hidden, false);
  assert.ok(sizeNote.querySelector('span[lang="hi"]'), 'zero-extra note wraps Hindi autonym with lang="hi"');
  assert.strictEqual(
    sizeNote.textContent,
    env.window.JournalI18n.render('journal.window.transcripts.speech.retarget.size.note.zero.extra', [['language', 'हिन्दी']]),
  );

  // Switch to baseline English (model_bytes: 0) -> size note stays hidden
  select.value = 'en-US';
  select.dispatchEvent({ type: 'change', target: select });
  assert.strictEqual(sizeNote.hidden, true);

  // 2. Analyzed IndicConformer Hindi recording shows Devanagari script note inside collapsed provenance fold
  const hiUrl = '/app/transcripts/api/serve_file/20200115/room/115500_300/hindi.wav';
  pills[1].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve('analyzed', {
    chunks: [
      { type: 'audio', time: '11:55:00', timestamp: 500, audio_url: hiUrl, audio_origin: 0, text: 'हमारे क्षेत्र में बहुत से पक्षी हैं' },
      { type: 'audio', time: '11:55:37', timestamp: 37905, audio_url: hiUrl, audio_origin: 0, text: 'आज हम मोबाइल से डिलेवरी करवा सकते हैं' },
    ],
    data_state: { audio: 'analyzed' },
    audio_file: hiUrl,
    audio_speech: {
      schema_version: 1,
      primary_source_id: 'hindi.wav',
      sources: [{
        source_id: 'hindi.wav',
        unit_id: 'u-hi-1',
        audio_file: hiUrl,
        original_available: true,
        in_trash: false,
        state: 'analyzed',
        cas_revision: 'v1:u-hi-1:0:cccc',
        bound_language: { tag: 'hi', autonym: 'हिन्दी', origin: 'explicit_setting', correction_revision: 0 },
        wait: null,
        retarget_allowed: false,
        published_provenance: {
          spoken_tag: 'hi',
          spoken_autonym: 'हिन्दी',
          timing_precision: 'token_starts',
          profile_id: 'indic-600m-ext2-r1-hi',
        },
      }],
      retarget_options: [],
    },
  });
  await new Promise((r) => setTimeout(r, 15));

  const hiPane = env.doc.querySelector('#tr-tabpanel-transcript');
  const hiProv = hiPane.querySelector('details[data-role="speech-provenance"]');
  assert.ok(hiProv && !hiProv.hasAttribute('open'), 'Hindi provenance starts collapsed');
  const scriptNote = hiProv.querySelector('[data-role="provenance-script-note"]');
  assert.ok(scriptNote, 'IndicConformer Hindi provenance renders script note');
  assert.ok(scriptNote.querySelector('span[lang="hi"]'), 'script note wraps Hindi autonym with lang="hi"');
  assert.strictEqual(
    scriptNote.textContent,
    env.window.JournalI18n.render('journal.window.transcripts.speech.provenance.hindi.script.note', [['language', 'हिन्दी']]),
  );

  // Clicking second Hindi statement seeks audio to turn-4 offset (37.905s)
  const hiAudio = hiPane.querySelector('audio[data-role="segment-audio"]');
  const hiEntries = hiPane.querySelectorAll('.tr-entry-audio');
  hiEntries[1].dispatchEvent({ type: 'click' });
  assert.strictEqual(hiAudio.currentTime, 37.905);

  // 3. Negative twin: pre-pilot Parakeet recording with spoken_tag: 'hi' must NOT show Devanagari script note
  const legacyUrl = '/app/transcripts/api/serve_file/20200115/desk/114500_300/legacy.wav';
  pills[2].dispatchEvent({ type: 'click' });
  env.segmentGetRequests.at(-1).resolve('analyzed', {
    chunks: [{ type: 'audio', time: '11:45:00', timestamp: 0, audio_url: legacyUrl, audio_origin: 0, text: 'legacy baseline output' }],
    data_state: { audio: 'analyzed' },
    audio_file: legacyUrl,
    audio_speech: {
      schema_version: 1,
      primary_source_id: 'legacy.wav',
      sources: [{
        source_id: 'legacy.wav',
        unit_id: 'u-hi-legacy',
        audio_file: legacyUrl,
        original_available: true,
        in_trash: false,
        state: 'analyzed',
        cas_revision: 'v1:u-hi-legacy:0:dddd',
        bound_language: { tag: 'hi', autonym: 'हिन्दी', origin: 'journal_follow', correction_revision: 0 },
        wait: null,
        retarget_allowed: false,
        published_provenance: {
          spoken_tag: 'hi',
          spoken_autonym: 'हिन्दी',
          timing_precision: 'word_bounds',
          profile_id: 'parakeet-tdt-0.6b-v3',
        },
      }],
      retarget_options: [],
    },
  });
  await new Promise((r) => setTimeout(r, 15));

  const legacyPane = env.doc.querySelector('#tr-tabpanel-transcript');
  const legacyProv = legacyPane.querySelector('details[data-role="speech-provenance"]');
  assert.ok(legacyProv, 'provenance renders for legacy Parakeet recording');
  assert.strictEqual(legacyProv.querySelector('[data-role="provenance-script-note"]'), null, 'Parakeet recording must never show Devanagari script note');
});

test('Mandarin, Thai, and Burmese provenance folds preserve script lang, seek, hosted_unavailable, and zero Hindi script note leakage', async () => {
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false);
  const pills = getZoomPills(env.doc);
  const pilots = [
    { idx: 0, tag: 'zh-Hans', autonym: '中文（简体）', profileId: 'x-asr-zh-en-ext2-r1-zh-hans', file: 'zh.wav', text: '我们八点四十在 API review 会议见', seekMs: 14200, seekSec: 14.2 },
    { idx: 1, tag: 'th', autonym: 'ไทย', profileId: 'pathumma-0.6b-ext2-r1-th', file: 'th.wav', text: 'พรุ่งนี้เรานัดประชุมเรื่องนี้ที่ห้องแอร์ตอนเก้าโมง', seekMs: 21500, seekSec: 21.5 },
    { idx: 2, tag: 'my', autonym: 'မြန်မာ', profileId: 'nara-sar-ext2-r1-my', file: 'my.wav', text: 'မန္တလေးတက္ကသိုလ်မှာ တွေ့ကြမယ်လို့ ပြောထားတယ်', seekMs: 18400, seekSec: 18.4 },
  ];

  for (const p of pilots) {
    const audioUrl = `/app/transcripts/api/serve_file/20200115/field/${p.file}`;
    pills[p.idx].dispatchEvent({ type: 'click' });
    env.segmentGetRequests.at(-1).resolve('analyzed', {
      chunks: [
        { type: 'audio', time: '12:00:00', timestamp: 0, audio_url: audioUrl, audio_origin: 0, text: p.text },
        { type: 'audio', time: '12:00:18', timestamp: p.seekMs, audio_url: audioUrl, audio_origin: 0, text: p.text },
      ],
      data_state: { audio: 'analyzed' },
      audio_file: audioUrl,
      audio_speech: {
        schema_version: 1,
        primary_source_id: p.file,
        sources: [{
          source_id: p.file,
          unit_id: `u-${p.tag}`,
          audio_file: audioUrl,
          original_available: true,
          in_trash: false,
          state: 'analyzed',
          cas_revision: `v1:u-${p.tag}:0:eeee`,
          bound_language: { tag: p.tag, autonym: p.autonym, origin: 'explicit_setting', correction_revision: 0 },
          wait: null,
          retarget_allowed: false,
          published_provenance: {
            spoken_tag: p.tag,
            spoken_autonym: p.autonym,
            timing_precision: 'token_starts',
            profile_id: p.profileId,
          },
        }],
        retarget_options: [],
      },
    });
    await new Promise((r) => setTimeout(r, 15));

    const pane = env.doc.querySelector('#tr-tabpanel-transcript');
    const prov = pane.querySelector('details[data-role="speech-provenance"]');
    assert.ok(prov && !prov.hasAttribute('open'), `${p.tag} provenance starts collapsed`);
    assert.ok(prov.querySelector(`span[lang="${p.tag}"]`), `${p.tag} provenance wraps autonym with lang="${p.tag}"`);
    assert.strictEqual(
      prov.querySelector('[data-role="provenance-timing"]').textContent,
      env.window.JournalI18n.render('journal.window.transcripts.speech.provenance.timing.token.starts'),
    );
    assert.strictEqual(
      prov.querySelector('[data-role="provenance-script-note"]'),
      null,
      `${p.tag} must never leak Hindi Devanagari script note`,
    );
    const audio = pane.querySelector('audio[data-role="segment-audio"]');
    const entries = pane.querySelectorAll('.tr-entry-audio');
    entries[1].dispatchEvent({ type: 'click' });
    assert.strictEqual(audio.currentTime, p.seekSec);
  }

  // Burmese hosted_unavailable waiting card uses hosted.unavailable.body.can.local
  const envWait = await createEnvironment('https://journal.example/app/transcripts/20200115', 'pending', false);
  const waitPills = getZoomPills(envWait.doc);
  const myWaitUrl = '/app/transcripts/api/serve_file/20200115/field/my_wait.wav';
  waitPills[0].dispatchEvent({ type: 'click' });
  envWait.segmentGetRequests.at(-1).resolve('pending', {
    chunks: [],
    data_state: { audio: 'pending' },
    audio_file: myWaitUrl,
    audio_speech: {
      schema_version: 1,
      primary_source_id: 'my_wait.wav',
      active_lane: 'confidential',
      journal_default_language: { tag: 'my', autonym: 'မြန်မာ' },
      sources: [{
        source_id: 'my_wait.wav',
        unit_id: 'u-my-wait',
        audio_file: myWaitUrl,
        original_available: true,
        in_trash: false,
        state: 'waiting',
        cas_revision: 'v1:u-my-wait:0:ffff',
        bound_language: { tag: 'my', autonym: 'မြန်မာ', origin: 'explicit_setting', correction_revision: 0 },
        wait: {
          state: 'hosted_unavailable',
          reason: 'hosted_language_unavailable',
          next_action: 'open_thinking',
        },
        retarget_allowed: true,
        published_provenance: null,
      }],
      retarget_options: [],
    },
  });
  await new Promise((r) => setTimeout(r, 15));
  const waitPane = envWait.doc.querySelector('#tr-tabpanel-transcript');
  assert.strictEqual(
    waitPane.querySelector('[data-role="wait-body"]').textContent,
    envWait.window.JournalI18n.render('journal.window.transcripts.speech.wait.hosted.unavailable.body.can.local', [['language', 'မြန်မာ']]),
  );
});

function photoMomentSeg(key, start = '08:30', extra = {}) {
  return {
    key,
    stream: 'import.image',
    start,
    end: start,
    types: ['image'],
    data_state: { image: 'analyzed' },
    ...extra,
  };
}

function renderMomentPos(env, current, total) {
  return env.window.JournalI18n.render('journal.window.transcripts.moment.nav.position', [
    ['current', String(current)],
    ['total', String(total)],
  ]);
}

function renderStackCount(env, kind, count) {
  return env.window.JournalI18n.render(`journal.window.transcripts.moment.stack.${kind}`, [
    ['count_quantity', env.window.JournalI18n.cardinalQuantity(count)],
    ['count', String(count)],
  ]);
}

function dragZoomWindow(env, deltaY) {
  const sel = env.doc.querySelector('#trSelWrap .tr-sel');
  sel.dispatchEvent({ type: 'pointerdown', clientY: 100, target: sel, preventDefault() {}, stopPropagation() {} });
  (env.windowListeners.pointermove || []).slice().forEach((fn) => fn({ clientY: 100 + deltaY, preventDefault() {} }));
  (env.windowListeners.pointerup || []).slice().forEach((fn) => fn({}));
}

test('moment stack: out-of-order 3-photo burst stays split in ascending key order and steps via #trMomentBar', async () => {
  const env = await createEnvironment(
    'https://journal.example/app/transcripts/20200115',
    'analyzed',
    false,
    [
      photoMomentSeg('083002_0', '08:30'),
      photoMomentSeg('083000_0', '08:30'),
      photoMomentSeg('083001_0', '08:30'),
    ],
  );
  const pills = getZoomPills(env.doc);
  assert.strictEqual(pills.length, 3, '3-photo burst remains 3 individual pills');
  assert.deepStrictEqual(pills.map((p) => p.dataset.key), ['083000_0', '083001_0', '083002_0'], 'split pills render in ascending key order');
  assert.ok(pills.every((p) => !p.classList.contains('tr-zoom-pill-stack')));

  const bar = env.doc.getElementById('trMomentBar');
  const prev = env.doc.getElementById('trMomentPrev');
  const next = env.doc.getElementById('trMomentNext');
  const pos = env.doc.getElementById('trMomentPos');
  assert.strictEqual(bar.hidden, true, 'stepper hidden before selection');

  pills[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.strictEqual(bar.hidden, false, 'stepper appears for 3-photo burst');
  assert.strictEqual(pos.textContent, renderMomentPos(env, 1, 3));
  assert.strictEqual(prev.disabled, true);
  assert.strictEqual(next.disabled, false);

  next.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.ok(env.window.location.hash.startsWith('#083001_0/'));
  assert.strictEqual(pos.textContent, renderMomentPos(env, 2, 3));

  next.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.ok(env.window.location.hash.startsWith('#083002_0/'));
  assert.strictEqual(pos.textContent, renderMomentPos(env, 3, 3));
  assert.strictEqual(next.disabled, true);

  // 2-item burst: stepping 1 of 2 -> 2 of 2 -> 1 of 2 must enable the opposite
  // button before calling focus() so real browsers never drop focus to body.
  const env2 = await createEnvironment(
    'https://journal.example/app/transcripts/20200115',
    'analyzed',
    false,
    [photoMomentSeg('083000_0', '08:30'), photoMomentSeg('083001_0', '08:30')],
  );
  const prev2 = env2.doc.getElementById('trMomentPrev');
  const next2 = env2.doc.getElementById('trMomentNext');
  getZoomPills(env2.doc)[0].dispatchEvent({ type: 'click' });
  await env2.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.strictEqual(prev2.disabled, true);
  next2.focus();
  next2.dispatchEvent({ type: 'click' });
  await env2.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.strictEqual(next2.disabled, true);
  assert.strictEqual(prev2.disabled, false);
  assert.strictEqual(env2.doc.activeElement, prev2, '2-item step 1->2 transfers focus to newly enabled prev');
  prev2.dispatchEvent({ type: 'click' });
  await env2.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.strictEqual(prev2.disabled, true);
  assert.strictEqual(next2.disabled, false);
  assert.strictEqual(env2.doc.activeElement, next2, '2-item step 2->1 transfers focus to newly enabled next');
});

test('moment stack: 14 and 250 same-minute imports collapse with positive width, multi-stream multi-minute geometry, and bottom-edge clamp', async () => {
  // 14 same-minute imported photos
  const fourteen = Array.from({ length: 14 }, (_, i) => photoMomentSeg(`0830${String(i).padStart(2, '0')}_0`, '08:30'));
  const env14 = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, fourteen);
  const pills14 = getZoomPills(env14.doc);
  assert.strictEqual(pills14.length, 1, '14 same-minute photos collapse into 1 stack pill');
  assert.ok(pills14[0].classList.contains('tr-zoom-pill-stack'));
  assert.strictEqual(pills14[0].querySelector('.tr-zoom-pill-count').textContent, '14');
  assert.ok(parseFloat(pills14[0].style.height) >= 24, 'stack pill height clears 24px');

  // 250 same-minute imported photos (stress case where old subWidth - gap <= 0%)
  const twoFifty = Array.from({ length: 250 }, (_, i) => photoMomentSeg(`0830${String(i).padStart(3, '0')}_0`, '08:30'));
  const env250 = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, twoFifty);
  const pills250 = getZoomPills(env250.doc);
  assert.strictEqual(pills250.length, 1, '250 same-minute photos collapse into 1 stack pill');
  assert.strictEqual(pills250[0].querySelector('.tr-zoom-pill-count').textContent, '250');
  assert.ok(!pills250[0].style.width || parseFloat(pills250[0].style.width) > 0, 'single-column stack uses full column width');

  // Multi-stream (colCount = 2) with out-of-order multi-minute burst (08:30 + 08:31)
  const multi = [
    { key: '082500_300', stream: 'room', start: '08:25', end: '08:30', types: ['audio'], data_state: { audio: 'analyzed' } },
    photoMomentSeg('083101_0', '08:31'),
    photoMomentSeg('083002_0', '08:30'),
    photoMomentSeg('083000_0', '08:30'),
    photoMomentSeg('083100_0', '08:31'),
  ];
  const envMulti = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, multi);
  const stackMulti = getZoomPills(envMulti.doc).find((p) => p.classList.contains('tr-zoom-pill-stack'));
  assert.ok(stackMulti, 'multi-minute overlapping cluster collapses into one stack pill');
  assert.strictEqual(stackMulti.dataset.key, '083000_0', 'lowest key is anchor');
  assert.strictEqual(parseFloat(stackMulti.style.width), 49.5, 'multi-stream stack spans full stream column minus 0.5% gap');
  assert.ok(parseFloat(stackMulti.style.height) > 24, 'multi-minute stack spans vertically beyond 24px');
  assert.ok(stackMulti.title.includes('08:30 \u2013 08:31'), 'tooltip carries start-to-end minute span');
  assert.ok(stackMulti.getAttribute('aria-label').includes('08:30 \u2013 08:31'), 'aria-label carries start-to-end minute span');

  // Bottom-edge clamp on short mobile rail (clientHeight = 388 -> zoomHeight = 342, RAIL_BOTTOM = 12 -> max 350)
  // Default range for 00:30..23:30 day is 11:30..12:30, so 12:29 sits at range.end - 1.
  const bottomEdge = [
    { key: '113200_300', stream: 'room', start: '11:32', end: '11:37', types: ['audio'], data_state: { audio: 'analyzed' } },
    ...Array.from({ length: 5 }, (_, i) => photoMomentSeg(`12290${i}_0`, '12:29')),
  ];
  const envShort = await createEnvironment(
    'https://journal.example/app/transcripts/20200115',
    'analyzed',
    false,
    bottomEdge,
    { zoomClientHeight: 388 },
  );
  const shortStack = getZoomPills(envShort.doc).find((p) => p.classList.contains('tr-zoom-pill-stack'));
  assert.ok(shortStack, 'bottom-edge stack renders');
  const bottomPx = parseFloat(shortStack.style.top) + parseFloat(shortStack.style.height);
  assert.ok(bottomPx <= 350, `bottom-edge stack (${bottomPx}px) stays within mobile clip bounds (<= 350px)`);
});

test('moment stack: stepping preserves active state across data.item clones and live ticks, hands off focus before disable, skips reload on re-click, and blocks arrow leak', async () => {
  const initialSegs = Array.from({ length: 4 }, (_, i) => photoMomentSeg(`12150${i}_0`, '12:15', {
    item: { kind: 'photos', source: 'imported' },
  }));
  const live = {
    audio: [{ start: '00:30', end: '23:30', streams: ['room'], state: 'analyzed' }],
    screen: [],
    segments: JSON.parse(JSON.stringify(initialSegs)),
  };
  const env = await createEnvironment(
    'https://journal.example/app/transcripts/20200115',
    'analyzed',
    false,
    initialSegs,
    {
      journalFormat: seededJournalFormat({ 'import.image': 'imported · images' }, { 'import.image': { what: null, imported: true } }),
      journalClock: clockAt(),
      dayAnswer: () => Promise.resolve({ ok: true, status: 200, json: async () => JSON.parse(JSON.stringify(live)) }),
    },
  );
  const bar = env.doc.getElementById('trMomentBar');
  const prev = env.doc.getElementById('trMomentPrev');
  const next = env.doc.getElementById('trMomentNext');
  const pos = env.doc.getElementById('trMomentPos');
  const picker = env.doc.getElementById('trSegmentPicker');

  // Click stack -> opens member 0
  let stack = getZoomPills(env.doc)[0];
  stack.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    data_state: { image: 'analyzed' },
    item: { kind: 'photos', source: 'imported' },
  });
  assert.strictEqual(bar.hidden, false);
  assert.strictEqual(pos.textContent, renderMomentPos(env, 1, 4));
  assert.strictEqual(prev.disabled, true);
  assert.strictEqual(next.disabled, false);
  assert.ok(stack.classList.contains('tr-active'));
  assert.strictEqual(picker.value, JSON.stringify(['import.image', '121500_0']));

  // ArrowLeft at 1 of 4 dispatched on enabled next button must still preventDefault (blocking date-nav)
  next.focus();
  const leftAtStart = { type: 'keydown', key: 'ArrowLeft', bubbles: true, defaultPrevented: false, preventDefault() { this.defaultPrevented = true; } };
  next.dispatchEvent(leftAtStart);
  assert.strictEqual(leftAtStart.defaultPrevented, true, 'ArrowLeft at 1 of N prevents document date-nav');
  assert.strictEqual(pos.textContent, renderMomentPos(env, 1, 4));

  // ArrowRight steps to member 1, returning data.item (which clones selectedSegment)
  const rightStep = { type: 'keydown', key: 'ArrowRight', bubbles: true, defaultPrevented: false, preventDefault() { this.defaultPrevented = true; } };
  next.dispatchEvent(rightStep);
  assert.strictEqual(rightStep.defaultPrevented, true);
  await env.releasePendingSegmentGets('analyzed', {
    data_state: { image: 'analyzed' },
    item: { kind: 'photos', source: 'imported' },
  });
  assert.ok(env.window.location.hash.startsWith('#121501_0/'));
  assert.strictEqual(picker.value, JSON.stringify(['import.image', '121501_0']));
  assert.strictEqual(pos.textContent, renderMomentPos(env, 2, 4));
  assert.ok(getZoomPills(env.doc)[0].classList.contains('tr-active'), 'stack stays active for member k > 0');

  // Clicking stack again while member 1 (cloned via data.item) is open must NOT reset to 0 or re-fetch
  const getsBeforeReclick = env.segmentGetRequests.length;
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  assert.strictEqual(env.segmentGetRequests.length, getsBeforeReclick, 're-clicking active stack does not re-fetch');
  assert.strictEqual(pos.textContent, renderMomentPos(env, 2, 4));

  // Live today tick updates member 1's data_state (replacing its object in allSegments)
  live.segments[1].data_state = { image: 'pending' };
  for (const cb of env.intervals.values()) cb();
  await settle();
  stack = getZoomPills(env.doc)[0];
  assert.ok(stack.classList.contains('tr-active'), 'rebuilt stack pill retains .tr-active after live tick');
  assert.strictEqual(bar.hidden, false, 'stepper stays visible after live tick');
  assert.strictEqual(pos.textContent, renderMomentPos(env, 2, 4));

  // Step forward to 4 of 4 with focus on next -> focus must hand off to prev before next disables
  next.focus();
  next.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.strictEqual(pos.textContent, renderMomentPos(env, 3, 4));
  next.focus();
  next.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.strictEqual(pos.textContent, renderMomentPos(env, 4, 4));
  assert.strictEqual(next.disabled, true);
  assert.strictEqual(env.doc.activeElement, prev, 'focus hands off to prev before next disables');

  // ArrowRight at N of N on focused prev button still prevents document date-nav
  const rightAtEnd = { type: 'keydown', key: 'ArrowRight', bubbles: true, defaultPrevented: false, preventDefault() { this.defaultPrevented = true; } };
  prev.dispatchEvent(rightAtEnd);
  assert.strictEqual(rightAtEnd.defaultPrevented, true, 'ArrowRight at N of N prevents document date-nav');

  // Step back to 1 of 4 with focus on prev -> focus hands off to next before prev disables
  prev.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  prev.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  prev.focus();
  prev.dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.strictEqual(pos.textContent, renderMomentPos(env, 1, 4));
  assert.strictEqual(prev.disabled, true);
  assert.strictEqual(env.doc.activeElement, next, 'focus hands off to next before prev disables');
});

test('moment stack: classifies screenshot streams, pure triaged-screenshot import.image, photo stacks, and mixed stacks', async () => {
  // 1. Pure screenshot stream
  const shotStreamSegs = Array.from({ length: 4 }, (_, i) => ({
    key: `08300${i}_0`,
    stream: 'phone_screenshots',
    start: '08:30',
    end: '08:30',
    types: ['screen'],
    data_state: { screen: 'analyzed' },
  }));
  const envShots = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, shotStreamSegs, {
    journalFormat: {
      stream: (s) => (s === 'phone_screenshots' ? 'your phone · screenshots' : String(s ?? '')),
      streamSays: (s) => (s === 'phone_screenshots' ? { what: 'screenshots', imported: false } : { what: null, imported: false }),
    },
  });
  const shotPill = getZoomPills(envShots.doc)[0];
  assert.ok(shotPill.classList.contains('tr-zoom-pill-screen') && shotPill.classList.contains('tr-zoom-pill-shot'));
  assert.ok(shotPill.getAttribute('aria-label').includes(renderStackCount(envShots, 'screenshots', 4)));

  // 2. Pure triaged-screenshot import.image (must NOT fall back to grey .tr-zoom-pill-image via pillKind)
  const triagedShotSegs = Array.from({ length: 4 }, (_, i) => photoMomentSeg(`08300${i}_0`, '08:30', {
    item: { kind: 'screen_text', source: 'imported' },
  }));
  const envTriaged = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, triagedShotSegs, {
    journalFormat: seededJournalFormat({ 'import.image': 'imported · images' }, { 'import.image': { what: null, imported: true } }),
  });
  const triagedPill = getZoomPills(envTriaged.doc)[0];
  assert.ok(triagedPill.classList.contains('tr-zoom-pill-screen') && triagedPill.classList.contains('tr-zoom-pill-shot'), 'pure triaged-screenshot import.image uses screen+shot styling');
  assert.ok(!triagedPill.classList.contains('tr-zoom-pill-image'));
  assert.ok(triagedPill.getAttribute('aria-label').includes(renderStackCount(envTriaged, 'screenshots', 4)));

  // 3. Pure photo stack
  const photoSegs = Array.from({ length: 4 }, (_, i) => photoMomentSeg(`08300${i}_0`, '08:30'));
  const envPhotos = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, photoSegs);
  const photoPill = getZoomPills(envPhotos.doc)[0];
  assert.ok(photoPill.classList.contains('tr-zoom-pill-image') && photoPill.classList.contains('tr-zoom-pill-photo'));
  assert.ok(photoPill.getAttribute('aria-label').includes(renderStackCount(envPhotos, 'photos', 4)));

  // 4. Mixed import.image stack (photos + triaged screenshot)
  const mixedSegs = [
    photoMomentSeg('083000_0', '08:30'),
    photoMomentSeg('083001_0', '08:30', { item: { kind: 'screen_text', source: 'imported' } }),
    photoMomentSeg('083002_0', '08:30'),
    photoMomentSeg('083003_0', '08:30'),
  ];
  const envMixed = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, mixedSegs, {
    journalFormat: seededJournalFormat({ 'import.image': 'imported · images' }, { 'import.image': { what: null, imported: true } }),
  });
  const mixedPill = getZoomPills(envMixed.doc)[0];
  assert.ok(mixedPill.classList.contains('tr-zoom-pill-image') && mixedPill.classList.contains('tr-zoom-pill-photo'));
  assert.ok(mixedPill.getAttribute('aria-label').includes(renderStackCount(envMixed, 'items', 4)));
});

test('moment stack: aggregate timeline state priority on non-first members and negative twin for partial empty/purged', async () => {
  const mk = (overrides) => Array.from({ length: 14 }, (_, i) => photoMomentSeg(
    `0830${String(i).padStart(2, '0')}_0`,
    '08:30',
    overrides[i] || {},
  ));

  // analyzing beats failed_final (both on non-first members)
  const envAn = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, mk({
    2: { data_state: { image: 'failed_final' } },
    5: { data_state: { image: 'analyzing' } },
  }));
  const anPill = getZoomPills(envAn.doc)[0];
  assert.ok(anPill.classList.contains('tr-zoom-pill-analyzing'));
  const anLabel = envAn.window.JournalI18n.render('journal.window.transcripts.analysis.state.analyzing');
  assert.ok(anPill.title.includes(anLabel) && anPill.getAttribute('aria-label').includes(anLabel));

  // failed_final beats pending
  const envFail = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, mk({
    2: { data_state: { image: 'pending' } },
    3: { data_state: { image: 'failed_final' } },
  }));
  const failPill = getZoomPills(envFail.doc)[0];
  assert.ok(failPill.classList.contains('tr-zoom-pill-failed'));
  const failLabel = envFail.window.JournalI18n.render('journal.window.transcripts.analysis.state.failed.other');
  assert.ok(failPill.title.includes(failLabel) && failPill.getAttribute('aria-label').includes(failLabel));

  // pending beats awaiting
  const envPend = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, mk({
    2: { think: 'awaiting' },
    4: { data_state: { image: 'pending' } },
  }));
  assert.ok(getZoomPills(envPend.doc)[0].classList.contains('tr-zoom-pill-pending'));

  // 13 analyzed + 1 awaiting -> awaiting
  const envAwait = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, mk({
    7: { think: 'awaiting' },
  }));
  const awaitPill = getZoomPills(envAwait.doc)[0];
  assert.ok(awaitPill.classList.contains('tr-zoom-pill-awaiting'));
  const awaitLabel = envAwait.window.JournalI18n.render('journal.window.transcripts.awaiting.thinking.label.label.awaiting.thinking');
  assert.ok(awaitPill.title.includes(awaitLabel) && awaitPill.getAttribute('aria-label').includes(awaitLabel));

  // Negative twin: 13 analyzed + 1 empty (and separately + 1 purged) stay normal analyzed
  const envMixEmpty = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, mk({
    6: { data_state: { image: 'empty' } },
  }));
  const mixEmptyPill = getZoomPills(envMixEmpty.doc)[0];
  assert.ok(!mixEmptyPill.classList.contains('tr-zoom-pill-empty') && !mixEmptyPill.classList.contains('tr-zoom-pill-purged'));

  const envMixPurged = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, mk({
    6: { data_state: { image: 'purged' } },
  }));
  const mixPurgedPill = getZoomPills(envMixPurged.doc)[0];
  assert.ok(!mixPurgedPill.classList.contains('tr-zoom-pill-empty') && !mixPurgedPill.classList.contains('tr-zoom-pill-purged'));

  // All empty -> empty; all empty/purged -> purged
  const allEmpty = Array.from({ length: 4 }, (_, i) => photoMomentSeg(`08300${i}_0`, '08:30', { data_state: { image: 'empty' } }));
  const envAllEmpty = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, allEmpty);
  assert.ok(getZoomPills(envAllEmpty.doc)[0].classList.contains('tr-zoom-pill-empty'));

  const allEmptyPurged = [
    photoMomentSeg('083000_0', '08:30', { data_state: { image: 'empty' } }),
    photoMomentSeg('083001_0', '08:30', { data_state: { image: 'purged' } }),
    photoMomentSeg('083002_0', '08:30', { data_state: { image: 'empty' } }),
    photoMomentSeg('083003_0', '08:30', { data_state: { image: 'purged' } }),
  ];
  const envAllPurged = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, allEmptyPurged);
  assert.ok(getZoomPills(envAllPurged.doc)[0].classList.contains('tr-zoom-pill-purged'));
});

test('moment stack: select mode hides #trMomentBar, restores rail focus on Space/Enter, handles partial state and partial refusal notes', async () => {
  const segs = Array.from({ length: 6 }, (_, i) => photoMomentSeg(`08300${i}_0`, '08:30'));
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, segs, {
    postResponse: (record) => {
      if (record.url.endsWith('/app/transcripts/api/segments/delete')) {
        const done = [];
        const failed = [];
        for (const segment of record.body.segments) {
          if (segment.key === '083000_0' || segment.key === '083001_0') {
            done.push({ segment, trash: { id: 'trash_' + segment.key, erase_at: '2020-01-22T09:00:00Z' }, erased: false });
          } else {
            failed.push({ segment, key: 'busy', reason: 'synthetic busy' });
          }
        }
        return { status: 200, body: { done, failed } };
      }
      return { status: 200, body: { done: record.body?.ids || [], failed: [] } };
    },
  });
  const $ = (id) => env.doc.getElementById(id);

  // Open member 0 -> stepper visible, no aria-pressed in normal mode
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.strictEqual($('trMomentBar').hidden, false);
  assert.strictEqual(getZoomPills(env.doc)[0].getAttribute('aria-pressed'), null);

  // Enter select mode -> stepper hidden
  $('trSelectBtn').dispatchEvent({ type: 'click' });
  assert.strictEqual($('trMomentBar').hidden, true, 'entering select mode hides #trMomentBar');
  let stack = getZoomPills(env.doc)[0];
  assert.strictEqual(stack.getAttribute('aria-pressed'), 'false');

  // Keyboard Space toggles all 6 on and restores focus onto rebuilt stack pill
  stack.focus();
  stack.dispatchEvent({ type: 'keydown', key: ' ', preventDefault() {} });
  stack = getZoomPills(env.doc)[0];
  assert.strictEqual(env.doc.activeElement, stack, 'Space toggle keeps focus on rebuilt stack pill');
  assert.ok(stack.classList.contains('tr-active') && stack.classList.contains('tr-picked'));
  assert.ok(!stack.classList.contains('tr-picked-partial'));
  assert.strictEqual(stack.getAttribute('aria-pressed'), 'true');
  assert.strictEqual($('trMomentBar').hidden, true);

  // Uncheck one row in #trPickList -> checkbox keeps focus, stack becomes .tr-picked-partial (mixed)
  const firstBox = pickRows(env.doc)[0].querySelector('input');
  firstBox.focus();
  firstBox.checked = false;
  firstBox.dispatchEvent({ type: 'change' });
  assert.strictEqual(env.doc.activeElement, firstBox, 'checkbox change does not steal focus onto rail');
  stack = getZoomPills(env.doc)[0];
  assert.ok(stack.classList.contains('tr-picked-partial'));
  assert.ok(!stack.classList.contains('tr-active') && !stack.classList.contains('tr-picked'));
  assert.strictEqual(stack.getAttribute('aria-pressed'), 'mixed');

  // Re-activate partial stack -> picks remaining members
  stack.dispatchEvent({ type: 'click' });
  stack = getZoomPills(env.doc)[0];
  assert.strictEqual(stack.getAttribute('aria-pressed'), 'true');

  // Clicking fully picked stack clears all 6
  stack.dispatchEvent({ type: 'click' });
  stack = getZoomPills(env.doc)[0];
  assert.strictEqual(stack.getAttribute('aria-pressed'), 'false');

  // Re-pick all 6 and exit select mode before deletion -> #trMomentBar restores, aria-pressed removed
  stack.dispatchEvent({ type: 'click' });
  $('trPickDoneSome').dispatchEvent({ type: 'click' });
  assert.strictEqual($('trMomentBar').hidden, false, 'exiting select mode restores #trMomentBar when open photo remains');
  assert.strictEqual(getZoomPills(env.doc)[0].getAttribute('aria-pressed'), null, 'normal-mode stack pill omits aria-pressed');

  // Partial bulk-delete refusal: re-enter select mode, pick all 6, delete -> 0 & 1 delete (including open 0), 2..5 refused
  $('trSelectBtn').dispatchEvent({ type: 'click' });
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  $('trPickDelete').dispatchEvent({ type: 'click' });
  $('trDeleteSegmentModalConfirm').dispatchEvent({ type: 'click' });
  await settle();
  assert.ok($('trContent').classList.contains('tr-picking'), 'partial refusal stays in select mode');
  stack = getZoomPills(env.doc)[0];
  assert.strictEqual(stack.querySelector('.tr-zoom-pill-count').textContent, '4', '4 refused items remain in stack');
  assert.strictEqual(stack.getAttribute('aria-pressed'), 'true');
  assert.strictEqual(env.doc.querySelectorAll('#trPickList .tr-pick-note').length, 4, 'all 4 refused rows carry refusal note');

  // Uncheck 1 refused row (makes stack partial), then click stack pill to re-pick it -> other 3 refused rows keep their notes
  const row0Box = pickRows(env.doc)[0].querySelector('input');
  row0Box.checked = false;
  row0Box.dispatchEvent({ type: 'change' });
  assert.strictEqual(getZoomPills(env.doc)[0].getAttribute('aria-pressed'), 'mixed');
  assert.strictEqual(env.doc.querySelectorAll('#trPickList .tr-pick-note').length, 3);
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  assert.strictEqual(getZoomPills(env.doc)[0].getAttribute('aria-pressed'), 'true');
  assert.strictEqual(env.doc.querySelectorAll('#trPickList .tr-pick-note').length, 3, 'batch re-pick preserves refusal notes on already-picked refused rows');

  // Exit select mode -> previously open member 0 was deleted, so #trMomentBar stays hidden
  $('trPickDoneSome').dispatchEvent({ type: 'click' });
  assert.strictEqual($('trMomentBar').hidden, true, 'exiting select mode keeps #trMomentBar hidden after open member deleted');
});

test('moment stack: delete uncollapses 4->3, sibling delete shifts index 2/4->1/3 with focus handoff, and recover re-collapses 3->4', async () => {
  const segs = Array.from({ length: 4 }, (_, i) => photoMomentSeg(`08300${i}_0`, '08:30'));
  // Case A: delete open member 0 from 4-stack -> uncollapses to 3 pills & hides #trMomentBar
  const envA = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, segs);
  getZoomPills(envA.doc)[0].dispatchEvent({ type: 'click' });
  await envA.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  envA.doc.getElementById('trDeleteBtn').dispatchEvent({ type: 'click' });
  envA.doc.getElementById('trDeleteSegmentModalConfirm').dispatchEvent({ type: 'click' });
  await settle();
  assert.strictEqual(getZoomPills(envA.doc).length, 3, 'deleting open member uncollapses 4->3');
  assert.ok(getZoomPills(envA.doc).every((p) => !p.classList.contains('tr-zoom-pill-stack')));
  assert.strictEqual(envA.doc.getElementById('trMomentBar').hidden, true);

  // Case B: open member 1 (2 of 4), delete member 0 in select mode -> uncollapses 4->3, shifts to 1 of 3, recover restores 2 of 4
  const envB = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, segs, {
    postResponse: ({ url, body }) => (url.endsWith('/app/settings/api/trash/recover')
      ? { status: 200, body: { done: body.ids } }
      : { status: 200, body: { ok: true } }),
  });
  const $ = (id) => envB.doc.getElementById(id);
  getZoomPills(envB.doc)[0].dispatchEvent({ type: 'click' });
  await envB.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  $('trMomentNext').dispatchEvent({ type: 'click' });
  await envB.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.strictEqual($('trMomentPos').textContent, renderMomentPos(envB, 2, 4));

  // Delete member 0 via select mode while member 1 remains open
  $('trSelectBtn').dispatchEvent({ type: 'click' });
  const box0 = pickRows(envB.doc)[0].querySelector('input');
  box0.checked = true;
  box0.dispatchEvent({ type: 'change' });
  $('trPickDelete').dispatchEvent({ type: 'click' });
  $('trDeleteSegmentModalConfirm').dispatchEvent({ type: 'click' });
  await settle();
  const pillsAfterDel = getZoomPills(envB.doc);
  assert.strictEqual(pillsAfterDel.length, 3, 'deleting sibling uncollapses 4->3');
  assert.ok(pillsAfterDel[0].dataset.key === '083001_0' && pillsAfterDel[0].classList.contains('tr-active'), 'open sibling retains .tr-active');
  assert.strictEqual($('trMomentBar').hidden, false);
  assert.strictEqual($('trMomentPos').textContent, renderMomentPos(envB, 1, 3), 'position shifts 2 of 4 -> 1 of 3');
  assert.strictEqual($('trMomentPrev').disabled, true);

  // Recover member 0 from toast receipt -> re-collapses 3->4, preserves .tr-active, restores 2 of 4
  await receiptButton(envB.notifications.at(-1), TRASH_COPY.buttons.recover).onClick();
  await settle();
  const pillsAfterRec = getZoomPills(envB.doc);
  assert.strictEqual(pillsAfterRec.length, 1, 'recovering sibling re-collapses 3->4');
  assert.ok(pillsAfterRec[0].classList.contains('tr-zoom-pill-stack') && pillsAfterRec[0].classList.contains('tr-active'));
  assert.strictEqual($('trMomentPos').textContent, renderMomentPos(envB, 2, 4), 'position restores 2 of 4');
  assert.strictEqual($('trMomentPrev').disabled, false);
});

test('moment stack: boundary consistency, empty range, zero-duration range.end recenter, zoomHeight=0, folder/date-only exclusion, show-dim, and focus survival', async () => {
  // 1. Singleton photo hides #trMomentBar
  const envSingle = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, [photoMomentSeg('083000_0', '08:30')]);
  getZoomPills(envSingle.doc)[0].dispatchEvent({ type: 'click' });
  await envSingle.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.strictEqual(envSingle.doc.getElementById('trMomentBar').hidden, true);

  // 2. Date-only import.image items (4+) never cluster or open #trMomentBar
  const dateOnlySegs = Array.from({ length: 4 }, (_, i) => photoMomentSeg(`00000${i}_0`, '00:00', {
    item: { kind: 'documents', source: 'imported' },
  }));
  const envDateOnly = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, dateOnlySegs, {
    journalFormat: seededJournalFormat({ 'import.image': 'imported · images' }, { 'import.image': { what: null, imported: true } }),
  });
  const pickerDO = envDateOnly.doc.getElementById('trSegmentPicker');
  pickerDO.value = JSON.stringify(['import.image', '000000_0']);
  pickerDO.dispatchEvent({ type: 'change' });
  await envDateOnly.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.strictEqual(envDateOnly.doc.getElementById('trMomentBar').hidden, true, 'date-only imports never show #trMomentBar');

  // 3. Folder segments with types: ['image', 'folder_activity'] never collapse into a moment stack
  const folderImageSegs = Array.from({ length: 4 }, (_, i) => ({
    key: `08300${i}_0`,
    stream: 'laptop_folder_0123456789ab',
    start: '08:30',
    end: '08:30',
    types: ['image', 'folder_activity'],
    data_state: { folder_activity: 'analyzed', image: 'analyzed' },
    folder: { folder_id: 'f1', folder_name: 'Pictures', file_count: 1, content_count: 1, details_only_count: 0, activity_only: false, kinds: ['photos'], facet: null },
  }));
  const envFolder = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, folderImageSegs);
  assert.ok(getZoomPills(envFolder.doc).every((p) => !p.classList.contains('tr-zoom-pill-stack')), 'folder segments never collapse into moment stack');

  // 4. zoomClientHeight = 0 (zoomPpm <= 0) keeps distinct minutes separate
  const distinctMinSegs = [
    photoMomentSeg('083000_0', '08:30'),
    photoMomentSeg('083100_0', '08:31'),
    photoMomentSeg('083200_0', '08:32'),
    photoMomentSeg('083300_0', '08:33'),
  ];
  const envZeroH = await createEnvironment(
    'https://journal.example/app/transcripts/20200115',
    'analyzed',
    false,
    distinctMinSegs,
    { zoomClientHeight: 0 },
  );
  assert.strictEqual(getZoomPills(envZeroH.doc).length, 4, 'zoomPpm <= 0 does not collapse distinct minutes');

  // 5. Range-boundary straddling cluster (11:29 x3 + 11:30 x2 with default range 11:30-12:30)
  //    stays consistent on drag to empty hour and back, and stepping to a zero-duration moment at range.end recenters the rail
  const straddleSegs = [
    photoMomentSeg('112900_0', '11:29'),
    photoMomentSeg('112901_0', '11:29'),
    photoMomentSeg('112902_0', '11:29'),
    photoMomentSeg('113000_0', '11:30'),
    photoMomentSeg('113001_0', '11:30'),
    { key: '140000_300', stream: 'room', start: '14:00', end: '14:05', types: ['audio'], data_state: { audio: 'analyzed' } },
  ];
  const envStraddle = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, straddleSegs);
  // Default range is 11:30-12:30 (11:29 is just outside range.start, 11:30 is inside)
  const p1130 = getZoomPills(envStraddle.doc).find((p) => p.dataset.key === '113000_0');
  assert.ok(p1130, '11:30 photo is visible in default 11:30-12:30 window');
  p1130.dispatchEvent({ type: 'click' });
  await envStraddle.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.strictEqual(envStraddle.doc.getElementById('trMomentPos').textContent, renderMomentPos(envStraddle, 4, 5), 'straddling cluster reports consistent 4 of 5 in range');

  // Drag range down to an empty hour (timed.length === 0)
  dragZoomWindow(envStraddle, 160);
  assert.strictEqual(getZoomPills(envStraddle.doc).length, 0, 'dragged onto empty hour');
  assert.strictEqual(envStraddle.doc.getElementById('trMomentBar').hidden, false);
  assert.strictEqual(envStraddle.doc.getElementById('trMomentPos').textContent, renderMomentPos(envStraddle, 4, 5), 'empty range keeps identical 4 of 5 cluster');

  // Step prev -> selects 112902_0 and recenters zoom rail onto it
  envStraddle.doc.getElementById('trMomentPrev').dispatchEvent({ type: 'click' });
  await envStraddle.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.ok(envStraddle.window.location.hash.startsWith('#112902_0/'));
  const recenteredStack = getZoomPills(envStraddle.doc).find((p) => p.classList.contains('tr-zoom-pill-stack'));
  assert.ok(recenteredStack && recenteredStack.classList.contains('tr-active'), 'stepping recenters rail onto full 5-photo stack');

  // Zero-duration moment sitting exactly at range.end (12:30 when default range is 11:30-12:30) recenters on step
  const edgeSegs = [
    photoMomentSeg('122900_0', '12:29'),
    photoMomentSeg('123000_0', '12:30'),
  ];
  const envEdge = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, edgeSegs);
  assert.ok(!getZoomPills(envEdge.doc).some((p) => p.dataset.key === '123000_0'), '12:30 sits outside half-open [11:30, 12:30)');
  getZoomPills(envEdge.doc).find((p) => p.dataset.key === '122900_0').dispatchEvent({ type: 'click' });
  await envEdge.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  envEdge.doc.getElementById('trMomentNext').dispatchEvent({ type: 'click' });
  await envEdge.releasePendingSegmentGets('analyzed', { data_state: { image: 'analyzed' } });
  assert.ok(getZoomPills(envEdge.doc).some((p) => p.dataset.key === '123000_0'), 'stepping to zero-duration moment at range.end recenters into visible zoom rail');

  // 6. ?show=messages keeps .tr-show-dim on stack pills across post-load rebuilds
  const showSegs = [
    { key: '114000_0', stream: 'import.email', start: '11:40', end: '11:40', types: ['markdown'], data_state: { markdown: 'analyzed' }, conversation_items: [{ content_kind: 'messages', source: 'email' }] },
    ...Array.from({ length: 4 }, (_, i) => photoMomentSeg(`12000${i}_0`, '12:00')),
  ];
  const envShow = await createEnvironment('https://journal.example/app/transcripts/20200115?show=messages', 'analyzed', false, showSegs, {
    journalFormat: seededJournalFormat({ 'import.email': 'email', 'import.image': 'imported · images' }, { 'import.email': { what: null, imported: true }, 'import.image': { what: null, imported: true } }),
  });
  let showStack = getZoomPills(envShow.doc).find((p) => p.classList.contains('tr-zoom-pill-stack'));
  assert.ok(showStack && showStack.classList.contains('tr-show-dim'), 'stack pill dimmed under ?show=messages');
  // Trigger a rebuild via zoomResizeObserver
  envShow.zoomResizeObserver([{ contentRect: { width: 200, height: 800 } }]);
  showStack = getZoomPills(envShow.doc).find((p) => p.classList.contains('tr-zoom-pill-stack'));
  assert.ok(showStack && showStack.classList.contains('tr-show-dim'), 'stack pill stays dimmed after post-load rebuild');

  // 7. restoreRailFocus survives 3->4 collapse (non-first focused) and 5->4 / 4->3 removing members[0]
  const focusLive = {
    audio: [{ start: '00:30', end: '23:30', streams: ['room'], state: 'analyzed' }],
    screen: [],
    segments: [
      photoMomentSeg('121500_0', '12:15'),
      photoMomentSeg('121501_0', '12:15'),
      photoMomentSeg('121502_0', '12:15'),
    ],
  };
  const envFocus = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, focusLive.segments, {
    journalClock: clockAt(),
    journalFormat: seededJournalFormat({ 'import.image': 'imported · images' }, { 'import.image': { what: null, imported: true } }),
    dayAnswer: () => Promise.resolve({ ok: true, status: 200, json: async () => JSON.parse(JSON.stringify(focusLive)) }),
  });
  // Focus non-first member (121502_0), then live tick adds 4th -> collapses 3->4
  getZoomPills(envFocus.doc)[2].focus();
  focusLive.segments.push(photoMomentSeg('121503_0', '12:15'));
  for (const cb of envFocus.intervals.values()) cb();
  await settle();
  const collapsedPill = getZoomPills(envFocus.doc)[0];
  assert.ok(collapsedPill.classList.contains('tr-zoom-pill-stack'));
  assert.strictEqual(envFocus.doc.activeElement, collapsedPill, 'focus transfers from non-first burst pill to collapsed stack');

  // Add 5th, then remove members[0] (5->4 shrink) -> focus stays on stack pill
  focusLive.segments.push(photoMomentSeg('121504_0', '12:15'));
  for (const cb of envFocus.intervals.values()) cb();
  await settle();
  focusLive.segments.shift(); // removes 121500_0
  for (const cb of envFocus.intervals.values()) cb();
  await settle();
  const shrunkPill = getZoomPills(envFocus.doc)[0];
  assert.strictEqual(shrunkPill.dataset.key, '121501_0');
  assert.strictEqual(envFocus.doc.activeElement, shrunkPill, 'focus survives 5->4 shrink removing members[0]');

  // Remove new members[0] (4->3 uncollapse) -> focus lands on remaining member pill
  focusLive.segments.shift(); // removes 121501_0
  for (const cb of envFocus.intervals.values()) cb();
  await settle();
  const uncollapsed = getZoomPills(envFocus.doc);
  assert.strictEqual(uncollapsed.length, 3);
  assert.strictEqual(envFocus.doc.activeElement, uncollapsed[0], 'focus survives 4->3 uncollapse removing members[0]');
});

test('moment stack: lightbox traverses out-of-order same-minute photos in ascending key order matching #trMomentBar', async () => {
  const segs = [
    photoMomentSeg('083002_0', '08:30'),
    photoMomentSeg('083000_0', '08:30'),
    photoMomentSeg('083001_0', '08:30'),
    photoMomentSeg('083003_0', '08:30'),
  ];
  const env = await createEnvironment('https://journal.example/app/transcripts/20200115', 'analyzed', false, segs);
  const photoPayload = (key) => ({
    data_state: { image: 'analyzed' },
    image_files: { 'original.jpg': `/app/transcripts/api/media/20200115/import.image/${key}/original.jpg` },
    chunks: [{
      type: 'image',
      time: '08:30:00',
      markdown: `desc ${key}`,
      source_ref: { raw: 'original.jpg' },
      photo: { width: 800, height: 600, description: `desc ${key}`, description_state: 'described', is_screenshot: false },
    }],
  });

  // Open stack -> selects 083000_0
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', photoPayload('083000_0'));

  // Open lightbox and step next twice -> must visit 083000_0 -> 083001_0 -> 083002_0
  env.doc.querySelector('#trPanel button.tr-entry-shot-open').dispatchEvent({ type: 'click', bubbles: true });
  assert.strictEqual(env.doc.querySelector('#trModalImage').getAttribute('src'), '/app/transcripts/api/media/20200115/import.image/083000_0/original.jpg');

  const stepLightbox = async (expectedKey) => {
    env.doc.dispatchEvent({ type: 'keydown', key: 'ArrowRight' });
    await settle();
    const pending = env.segmentGetRequests.filter((r) => !r.fulfilled && !r.aborted);
    for (const req of pending) {
      const m = req.url.match(/\/([^/]+)$/);
      req.resolve('analyzed', photoPayload(m ? m[1] : expectedKey));
    }
    await settle();
    assert.strictEqual(env.doc.querySelector('#trModalImage').getAttribute('src'), `/app/transcripts/api/media/20200115/import.image/${expectedKey}/original.jpg`);
  };
  await stepLightbox('083001_0');
  await stepLightbox('083002_0');
});

test('moment stack: workspace.html places #trMomentBar between .tr-header and #trTabs and preserves contrast, shadow composition, and 44px targets', async () => {
  const html = fs.readFileSync(path.join(crateDir, 'assets/transcripts/workspace.html'), 'utf8');
  const contentIdx = html.indexOf('<div class="tr-content" id="trContent">');
  const headerIdx = html.indexOf('<div class="tr-header">', contentIdx);
  const barIdx = html.indexOf('<nav id="trMomentBar"', contentIdx);
  const tabsIdx = html.indexOf('<div class="tr-tabs" id="trTabs">', contentIdx);
  assert.ok(contentIdx > 0 && headerIdx > contentIdx && barIdx > headerIdx && tabsIdx > barIdx, '#trMomentBar sits in #trContent between .tr-header and #trTabs');
  assert.ok(html.includes('.tr-picking > .tr-moment-bar'), 'select mode hides #trMomentBar via CSS');
  assert.ok(/\.tr-zoom-pill-stack\s*\{[^}]*--tr-kind-mix:\s*36%/.test(html), 'stack pill overrides --tr-kind-mix to 36% for dark-mode screenshot contrast');
  assert.ok(/\.tr-zoom-pill-stack\.tr-zoom-pill-awaiting\.tr-active/.test(html), 'stack pill composes shadows with awaiting + active');
  assert.ok(/@media\s*\(prefers-reduced-motion:\s*reduce\)[\s\S]*\.tr-zoom-pill-stack\.tr-zoom-pill-analyzing/.test(html), 'analyzing stack pulse respects prefers-reduced-motion');
  assert.ok(/@container\s*\(max-width:/.test(html), 'narrow multi-stream stack pills compact via container queries');
  assert.ok(/\.tr-moment-nav-btn\s*\{[^}]*min-height:\s*44px[^}]*min-width:\s*44px/.test(html), 'stepper buttons enforce 44x44 minimum targets');
});

test('Bluesky social cards render safely outside renderMarkdown, enforce exact-CID and https rules, and suppress duplicate raw markdown', async () => {
  const bskyStream = 'import.bluesky.' + 'a'.repeat(64);
  const segs = [
    {
      key: '120000_0',
      stream: bskyStream,
      start: '12:00',
      end: '12:00',
      types: ['markdown'],
      data_state: { markdown: 'analyzed' },
      social_item: { item_kind: 'quote', account_handle: 'alice.bsky.social' },
    },
  ];
  const env = await createEnvironment('https://journal.example/app/transcripts/20261209', 'analyzed', false, segs, {
    journalFormat: seededJournalFormat({ [bskyStream]: 'Bluesky' }, { [bskyStream]: { what: null, imported: false } }),
  });
  const i18n = env.window.JournalI18n;

  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    data_state: { markdown: 'analyzed' },
    chunks: [
      { type: 'markdown', time: '12:00:00', markdown: 'DUPLICATE_RAW_MARKDOWN_SHOULD_NOT_SHOW' },
    ],
    social_items: [
      {
        item_kind: 'quote',
        uri: 'at://did:plc:alice/app.bsky.feed.post/1',
        cid: 'bafy1',
        source_url: 'https://bsky.app/profile/did:plc:alice/post/1',
        account: { did: 'did:plc:alice', handle: null },
        author: { did: 'did:plc:alice', handle: null },
        published_at: '2026-12-09T07:00:00Z',
        local_ref: { day: '20261209', stream: bskyStream, key: '000000_1' },
        edited_at: '2026-12-10T01:00:00Z',
        upstream_state: 'removed_upstream',
        text: '<img src=x onerror=alert(1)> hello quote',
        content_warnings: [{ val: 'spoiler' }],
        target: {
          uri: 'at://did:plc:bob/app.bsky.feed.post/2',
          cid: 'bafy-old',
          state: 'local_newer',
          text_preview: 'NEWER_TEXT_MUST_NOT_SPOOF_OLD_VERSION',
          local_ref: { day: '20261208', stream: 'import.bluesky.' + 'b'.repeat(64), key: '090000_0' },
          source_url: 'https://bsky.app/profile/did:plc:bob/post/2',
        },
        attachments: [
          { kind: 'image', state: 'ready', serve_url: '/app/settings/api/bluesky/media/deadbeef', alt: 'sunset over ridge' },
          { kind: 'caption', state: 'ready', lang: 'en', caption: 'WEBVTT\n00:00.000 --> 00:02.000\nhello world' },
          { kind: 'link_card', state: 'ready', title: 'Bad link', url: 'javascript:alert(1)' },
          { kind: 'link_card', state: 'ready', title: 'Good link', url: 'https://example.org/post' },
        ],
        thread_turns: [
          { uri: 'at://did:plc:alice/app.bsky.feed.post/0', day: '20261208', published_at: '2026-12-08T23:55:00Z', author: { did: 'did:plc:alice', handle: 'alice.bsky.social' }, text: 'yesterday root', local_ref: { day: '20261208', stream: 'import.bluesky.' + 'c'.repeat(64), key: '235500_0' }, is_current: false },
          { uri: 'at://did:plc:alice/app.bsky.feed.post/1', day: '20261209', published_at: '2026-12-09T12:00:00Z', author: { did: 'did:plc:alice', handle: null }, text: 'today follow-up', local_ref: { day: '20261209', stream: bskyStream, key: '120000_0' }, is_current: true },
        ],
      },
    ],
  });

  const panel = env.doc.getElementById('trPanel');
  const card = panel.querySelector('.tr-social-card');
  assert.ok(card, 'social card rendered');
  assert.ok(card.textContent.includes('00:00'), 'the saved midnight stays on its original journal day');
  assert.ok(card.textContent.includes('UTC'), 'an edit without a stored day coordinate names its zone');
  assert.ok(!getZoomPills(env.doc)[0].getAttribute('aria-label').includes('import'), 'synced writing has the same source name in the accessible rail');

  assert.strictEqual(panel.textContent.includes('DUPLICATE_RAW_MARKDOWN_SHOULD_NOT_SHOW'), false, 'raw social_transcript.md suppressed');
  // An account with no name shows neither its code nor @null
  assert.strictEqual(card.textContent.includes('did:'), false);
  assert.strictEqual(card.textContent.includes('@null'), false);
  // Content warning starts hidden and toggles open
  const body = card.querySelector('.tr-social-body');
  assert.strictEqual(body.hidden, true, 'CW body starts folded');
  assert.ok(card.querySelector('.tr-social-cw-label').textContent.includes('spoiler'));
  card.querySelector('.tr-social-cw-toggle').dispatchEvent({ type: 'click' });
  assert.strictEqual(body.hidden, false, 'CW body unfolds on click');
  // Exact-CID: local_newer shows open current post and never spoofs newer preview text
  assert.ok(card.textContent.includes(i18n.render('journal.window.transcripts.social.target.newer')));
  assert.ok(card.textContent.includes(i18n.render('journal.window.transcripts.social.open.current')));
  assert.strictEqual(card.textContent.includes('NEWER_TEXT_MUST_NOT_SPOOF_OLD_VERSION'), false);
  // Attachments: image preview + alt text + caption VTT + https-only link cards
  const img = card.querySelector('.tr-social-img');
  assert.ok(img && img.src === '/app/settings/api/bluesky/media/deadbeef');
  assert.ok(card.textContent.includes('sunset over ridge'));
  assert.ok(card.querySelector('.tr-social-caption').textContent.includes('WEBVTT'));
  const hrefs = card.querySelectorAll('a').map(a => a.href);
  assert.ok(hrefs.includes('https://example.org/post'));
  assert.ok(!hrefs.some(h => String(h).startsWith('javascript:')), 'javascript: links rejected');
  // Thread across midnight rendered
  assert.ok(card.querySelector('.tr-social-thread').textContent.includes('yesterday root'));
  // Upstream removed note rendered
  assert.ok(card.textContent.includes(i18n.render('journal.window.transcripts.social.removed.upstream')));
});

test('Bluesky day-view filter separates writing vs reactions and Trash modals show social-stays note without file-import copy', async () => {
  const postStream = 'import.bluesky.' + '1'.repeat(64);
  const likeStream = 'import.bluesky.' + '2'.repeat(64);
  const segs = [
    { key: '120000_0', stream: postStream, start: '12:00', end: '12:00', types: ['markdown'], data_state: { markdown: 'analyzed' }, social_item: { item_kind: 'post' } },
    { key: '120500_0', stream: likeStream, start: '12:05', end: '12:05', types: ['markdown'], data_state: { markdown: 'analyzed' }, social_item: { item_kind: 'like' } },
  ];
  const env = await createEnvironment('https://journal.example/app/transcripts/20261209', 'analyzed', false, segs, {
    journalFormat: seededJournalFormat(
      { [postStream]: 'Bluesky', [likeStream]: 'Bluesky' },
      { [postStream]: { what: null, imported: false }, [likeStream]: { what: null, imported: false } },
    ),
  });
  const i18n = env.window.JournalI18n;
  assert.ok(shownKinds(env.doc).includes('social'), 'the legend names the connected source');
  assert.ok(!shownKinds(env.doc).includes('markdown'), 'a social-only day has no file import in its legend');
  const bar = env.doc.getElementById('trSocialFilter');
  assert.strictEqual(bar.hidden, false, 'social filter bar shows when day has Bluesky segments');
  assert.strictEqual(getZoomPills(env.doc).length, 2, 'all mode shows both writing and reaction');

  // Switch to writing only -> hides the like
  bar.querySelector('[data-social-filter="writing"]').dispatchEvent({ type: 'click' });
  assert.deepStrictEqual(getZoomPills(env.doc).map(p => p.dataset.key), ['120000_0']);

  // Switch to reactions -> shows only the like
  bar.querySelector('[data-social-filter="reactions"]').dispatchEvent({ type: 'click' });
  assert.deepStrictEqual(getZoomPills(env.doc).map(p => p.dataset.key), ['120500_0']);

  // Back to all -> open single Trash modal and check both move and erase steps
  bar.querySelector('[data-social-filter="all"]').dispatchEvent({ type: 'click' });
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { data_state: { markdown: 'analyzed' }, social_items: [{ item_kind: 'post', account: { did: 'did:plc:1', handle: 'a.bsky.social' }, text: 'hi' }] });
  env.doc.getElementById('trDeleteBtn').dispatchEvent({ type: 'click' });
  const modalBody = env.doc.getElementById('trDeleteSegmentModalBody');
  const expectedNote = i18n.render('journal.window.transcripts.social.trash.note');
  assert.ok(modalBody.textContent.includes(expectedNote), 'single move modal shows social trash note');
  assert.strictEqual(modalBody.querySelector('.tr-delete-import'), null, 'Bluesky segment does not show file-upload import line');
  env.doc.getElementById('trDeleteSegmentModalErase').dispatchEvent({ type: 'click' });
  assert.ok(modalBody.textContent.includes(expectedNote), 'single erase modal shows social trash note');
  env.doc.getElementById('trDeleteSegmentModalCancel').dispatchEvent({ type: 'click' });
});

test('glow rails, legend visibility twin, header, tabs, typing-only hide, cross-segment tab routing, and civil glowItemClock', async () => {
  // 1. Negative twin: day without glow keeps [data-legend-kind="glow"] hidden.
  const noGlowEnv = await createEnvironment('https://journal.example/app/transcripts/20261210', 'analyzed', false, [
    { key: '114500_300', stream: 'room', start: '11:45', end: '11:50', types: ['audio'], data_state: { audio: 'analyzed' } },
  ]);
  assert.ok(!shownKinds(noGlowEnv.doc).includes('glow'), 'non-glow day keeps glow legend hidden');

  // 2. Day with voice+frame glow, typing-only glow, and ordinary audio segment.
  const segs = [
    { key: '110000_60', stream: 'room', start: '11:00', end: '11:01', types: ['audio'], data_state: { audio: 'analyzed' } },
    { key: '111500_45', stream: 'phone_glow', start: '11:15', end: '11:16', kind: 'glow', types: ['glow'], data_state: { glow: 'analyzed' } },
    { key: '112000_20', stream: 'mac_glow', start: '11:20', end: '11:21', kind: 'glow', types: ['glow'], data_state: { glow: 'analyzed' } },
  ];
  const env = await createEnvironment('https://journal.example/app/transcripts/20261210', 'analyzed', false, segs, {
    audioRanges: [{ start: '11:00', end: '11:01', streams: ['room'], state: 'analyzed' }],
    journalFormat: seededJournalFormat(
      { room: 'Room Mic', phone_glow: 'Pocket Phone · glow', mac_glow: 'Desk Mac' },
      { room: { what: 'audio', imported: false }, phone_glow: { what: null, imported: false }, mac_glow: { what: null, imported: false } },
    ),
  });
  const i18n = env.window.JournalI18n;
  const glowLabel = i18n.render('journal.window.transcripts.glow.label');

  // Legend unhides glow; day rail places glow in col 0; zoom rail renders .tr-zoom-pill-glow (never mislabeled screen).
  assert.ok(shownKinds(env.doc).includes('glow'), 'glow day unhides glow legend item');
  const dayGlowBlocks = env.doc.getElementById('trSegments').querySelectorAll('.tr-seg-glow');
  assert.strictEqual(dayGlowBlocks.length, 2);
  assert.ok(dayGlowBlocks.every((el) => el.classList.contains('tr-seg-col-0')));

  const zoomPills = getZoomPills(env.doc);
  const glowPill = zoomPills.find((p) => p.dataset.key === '111500_45');
  assert.ok(glowPill && glowPill.classList.contains('tr-zoom-pill-glow'));
  assert.ok(!glowPill.title.toLowerCase().includes('screen'), `glow pill must never fall through to screen: ${glowPill.title}`);
  assert.ok(glowPill.title.includes(glowLabel), `glow pill title names glow: ${glowPill.title}`);

  // Open ordinary audio segment first, then switch to glow -> tab must NOT carry 'transcript' across segments!
  zoomPills.find((p) => p.dataset.key === '110000_60').dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { chunks: [{ type: 'audio', time: '11:00:00', text: 'hi' }] });
  assert.ok(env.window.location.hash.endsWith('/transcript'));

  glowPill.dispatchEvent({ type: 'click' });
  assert.ok(env.window.location.hash.endsWith('/glow'), `switching to glow sets default glow hash: ${env.window.location.hash}`);
  await env.releasePendingSegmentGets('analyzed', {
    segment_key: '111500_45',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'analyzed' },
    parts: { audio: true, camera_frames: true, typed_words: true },
    taught_voice: false,
    taught_face: false,
    glow: {
      id: 'g-1',
      opened_at: '2026-12-10T23:59:58.5+09:00',
      duration_ms: 10000,
      items: [
        { modality: 'voice', owner: true, at_ms: 4000, text: 'midnight wrap', audio_url: '/a.gwav', seek_ms: 0, state: 'analyzed' },
        { modality: 'frame', lens: 'rear', at_ms: 5000, description: 'street lamp', image_url: '/f.gframe', state: 'analyzed' },
      ],
    },
  });

  // Header strips trailing " · glow", keeps raw stream in title.
  const titleEl = env.doc.querySelector('.tr-title');
  assert.strictEqual(titleEl.textContent, i18n.render('journal.window.transcripts.glow.heading', [['device', 'Pocket Phone']]));
  assert.strictEqual(titleEl.title, 'phone_glow');

  // Civil opened_at 23:59:58.5 + 4000ms -> 00:00:02 regardless of timezone.
  const times = env.doc.getElementById('trPanel').querySelectorAll('.tr-entry-time').map((el) => el.textContent);
  assert.strictEqual(times[0], readerTime(env, '00:00:02'));
  assert.strictEqual(times[1], readerTime(env, '00:00:03'));

  // Voice + frame glow shows 3 tabs: glow, audio, frames.
  const tabs = env.doc.getElementById('trTabs');
  assert.ok(tabs.classList.contains('visible'));
  assert.deepStrictEqual(tabs.querySelectorAll('.tr-tab').map((b) => b.dataset.tab), ['glow', 'audio', 'frames']);

  // Switching to typing-only glow hides #trTabs and drops role=tabpanel / aria-labelledby on pane.
  getZoomPills(env.doc).find((p) => p.dataset.key === '112000_20').dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    segment_key: '112000_20',
    kind: 'glow',
    stream: 'mac_glow',
    day: '20261210',
    data_state: { glow: 'analyzed' },
    parts: { audio: false, camera_frames: false, typed_words: true },
    taught_voice: false,
    taught_face: false,
    glow: {
      id: 'g-2',
      opened_at: '2026-12-10T11:20:00.000-07:00',
      duration_ms: 5000,
      items: [{ modality: 'typed', owner: true, at_ms: 5000, text: 'quiet thought' }],
    },
  });
  assert.strictEqual(tabs.classList.contains('visible'), false, 'typing-only glow hides tab bar');
  const typingPane = env.doc.getElementById('trPanel').querySelector('.tr-tab-pane');
  assert.strictEqual(typingPane.getAttribute('role'), null);
  assert.strictEqual(typingPane.getAttribute('aria-labelledby'), null);

  // Switching back to ordinary audio segment defaults to transcript (not glow).
  getZoomPills(env.doc).find((p) => p.dataset.key === '110000_60').dispatchEvent({ type: 'click' });
  assert.ok(env.window.location.hash.endsWith('/transcript'));
});

test('glow unified timeline renders non-editable owner chip, typed block, inline frames, single/mixed bursts with summaries & expired tiles, live-media pending states, and empty state', async () => {
  const segs = [
    { key: '111500_60', stream: 'phone_glow', start: '11:15', end: '11:16', kind: 'glow', types: ['glow'], data_state: { glow: 'analyzed' } },
    { key: '112000_10', stream: 'phone_glow', start: '11:20', end: '11:21', kind: 'glow', types: ['glow'], data_state: { glow: 'empty' } },
  ];
  const env = await createEnvironment('https://journal.example/app/transcripts/20261210', 'analyzed', false, segs, {
    audioRanges: [],
    journalFormat: seededJournalFormat({ phone_glow: 'iPhone' }, { phone_glow: { what: null, imported: false } }),
  });
  const i18n = env.window.JournalI18n;

  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    segment_key: '111500_60',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'failed' },
    parts: { audio: true, camera_frames: true, typed_words: true },
    taught_voice: false,
    taught_face: false,
    glow: {
      id: 'g-timeline',
      opened_at: '2026-12-10T11:15:00.000-07:00',
      duration_ms: 60000,
      items: [
        // 1. Analyzed spoken line
        { modality: 'voice', owner: true, at_ms: 0, text: 'Liz, hello garden', audio_url: '/clip1.gwav', seek_ms: 0, state: 'analyzed', possible_names: [{ at: 3, name: 'Lis Rivera' }] },
        // 2. Pending voice clip WITH live audio_url stays playable
        { modality: 'voice', owner: true, at_ms: 2000, audio_url: '/clip1.gwav', seek_ms: 2000, state: 'pending' },
        // 3. Inline run of 2 frames (<=3 stays inline; second has failed analysis + live image_url -> still viewable!)
        { modality: 'frame', lens: 'rear', at_ms: 3000, description: 'oak tree', image_url: '/f1.gframe', state: 'analyzed' },
        { modality: 'frame', lens: 'front', at_ms: 4000, image_url: '/f2.gframe', state: 'failed' },
        // 4. Typed block
        { modality: 'typed', owner: true, at_ms: 5000, text: 'line one\nline two' },
        // 5. Mixed burst of 5 frames (>=4 collapses), including an expired frame (image_url: null) preserving its description
        { modality: 'frame', lens: 'rear', at_ms: 6000, description: 'porch steps', image_url: '/b1.gframe', state: 'analyzed' },
        { modality: 'frame', lens: 'front', at_ms: 7000, description: 'smiling face', image_url: '/b2.gframe', state: 'analyzed' },
        { modality: 'frame', lens: 'rear', at_ms: 8000, description: 'expired description kept', image_url: null, state: 'analyzed' },
        { modality: 'frame', lens: 'rear', at_ms: 9000, description: 'cedar deck', image_url: '/b4.gframe', state: 'analyzed' },
        { modality: 'frame', lens: 'rear', at_ms: 10000, description: 'garden gate', image_url: '/b5.gframe', state: 'analyzed' },
        // 6. Typed separator then single-lens 4-frame burst with all-pending descriptions -> honest pending summary inline
        { modality: 'typed', owner: true, at_ms: 11000, text: 'divider' },
        { modality: 'frame', lens: 'rear', at_ms: 12000, image_url: '/p1.gframe', state: 'pending' },
        { modality: 'frame', lens: 'rear', at_ms: 13000, image_url: '/p2.gframe', state: 'pending' },
        { modality: 'frame', lens: 'rear', at_ms: 14000, image_url: '/p3.gframe', state: 'pending' },
        { modality: 'frame', lens: 'rear', at_ms: 15000, image_url: '/p4.gframe', state: 'pending' },
      ],
    },
  });

  const panel = env.doc.getElementById('trPanel');
  const voiceEntries = panel.querySelectorAll('.tr-entry-glow-voice');
  assert.strictEqual(voiceEntries.length, 2);
  // Non-editable .tr-glow-you chip, zero speaker-picker buttons.
  assert.strictEqual(voiceEntries[0].querySelector('.tr-glow-you').textContent, i18n.render('journal.window.transcripts.glow.speaker.you'));
  assert.strictEqual(voiceEntries[0].querySelectorAll('button').length, 0);
  // A possible name follows the words it may refer to; the words stay as said.
  const spokenHtml = voiceEntries[0].querySelector('.tr-glow-voice-text').innerHTML;
  assert.ok(spokenHtml.startsWith('Liz <span class="tr-possible-name">'), spokenHtml);
  assert.ok(spokenHtml.includes('Lis Rivera') && spokenHtml.endsWith('</span>, hello garden'), spokenHtml);
  assert.ok(voiceEntries[1].classList.contains('tr-glow-playable'), 'pending voice with live audio_url stays playable');
  assert.ok(voiceEntries[1].textContent.includes(i18n.render('journal.window.transcripts.glow.voice.pending')));

  // Inline frames (2 inline, second has live image button even with failed state)
  const inlineFrames = panel.querySelectorAll('.tr-entry-glow-frame');
  assert.strictEqual(inlineFrames.length, 2);
  assert.ok(inlineFrames[1].querySelector('button.tr-entry-shot-open'), 'failed frame with live image_url stays clickable');
  assert.ok(inlineFrames[1].textContent.includes(i18n.render('journal.window.transcripts.glow.frame.failed')));

  // Typed block preserves text + micro-heading
  const typedBlocks = panel.querySelectorAll('.tr-entry-glow-typed');
  assert.strictEqual(typedBlocks.length, 2);
  assert.strictEqual(typedBlocks[0].querySelector('.tr-glow-typed-label').textContent, i18n.render('journal.window.transcripts.glow.typed.label'));
  assert.strictEqual(typedBlocks[0].querySelector('.tr-glow-typed-text').textContent, 'line one\nline two');

  // Two collapsed bursts: mixed-lens 5-frame burst + single-lens 4-frame pending burst
  const bursts = panel.querySelectorAll('.tr-glow-burst');
  assert.strictEqual(bursts.length, 2);
  assert.strictEqual(
    bursts[0].querySelector('.tr-group-count').textContent,
    i18n.render('journal.window.transcripts.glow.frame.group.both', [['frames_quantity', i18n.cardinalQuantity(5)], ['frames', '5']]),
  );
  assert.strictEqual(bursts[0].querySelector('.tr-glow-burst-summary').textContent, 'porch steps');
  const expiredTiles = bursts[0].querySelectorAll('.tr-glow-burst-text-tile');
  assert.strictEqual(expiredTiles.length, 1);
  assert.ok(expiredTiles[0].textContent.includes('expired description kept'));
  assert.strictEqual(expiredTiles[0].querySelectorAll('img').length, 0, 'expired burst tile renders zero broken <img>');

  assert.strictEqual(
    bursts[1].querySelector('.tr-group-count').textContent,
    i18n.render('journal.window.transcripts.glow.frame.group', [
      ['frames_quantity', i18n.cardinalQuantity(4)],
      ['frames', '4'],
      ['lens', i18n.render('journal.window.transcripts.glow.frame.rear')],
    ]),
  );
  assert.strictEqual(bursts[1].querySelector('.tr-glow-burst-summary').textContent, i18n.render('journal.window.transcripts.glow.frame.pending'));

  // Empty items segment renders SurfaceState.empty cleanly.
  getZoomPills(env.doc)[1].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('empty', {
    segment_key: '112000_10',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'empty' },
    parts: { audio: false, camera_frames: false, typed_words: false },
    taught_voice: false,
    taught_face: false,
    glow: { id: 'g-empty', opened_at: '2026-12-10T11:20:00.000-07:00', duration_ms: 1000, items: [] },
  });
  assert.ok(panel.querySelector('.surface-state--empty'), 'empty glow items render empty state');
});

test('glow multi-clip audio cancels stale loadedmetadata seek races, handles rejected play(), and renders per-clip players on audio tab', async () => {
  const segs = [
    { key: '111500_90', stream: 'phone_glow', start: '11:15', end: '11:17', kind: 'glow', types: ['glow'], data_state: { glow: 'analyzed' } },
  ];
  const env = await createEnvironment('https://journal.example/app/transcripts/20261210', 'analyzed', false, segs, {
    audioRanges: [],
    journalFormat: seededJournalFormat({ phone_glow: 'iPhone' }, { phone_glow: { what: null, imported: false } }),
  });
  const i18n = env.window.JournalI18n;

  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    segment_key: '111500_90',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'analyzed' },
    parts: { audio: true, camera_frames: false, typed_words: false },
    taught_voice: false,
    taught_face: false,
    glow: {
      id: 'g-audio',
      opened_at: '2026-12-10T11:15:00.000-07:00',
      duration_ms: 90000,
      items: [
        { modality: 'voice', owner: true, at_ms: 3000, text: 'clip one line', audio_url: '/clip-1.gwav', seek_ms: 3000, state: 'failed', continues: '/missing.gwav' },
        { modality: 'voice', owner: true, at_ms: 72500, text: 'clip two line', audio_url: '/clip-2.gwav', seek_ms: 2500, state: 'pending' },
      ],
    },
  });

  const panel = env.doc.getElementById('trPanel');
  const audioEl = panel.querySelector('audio');
  assert.ok(audioEl);
  let playCalls = 0;
  audioEl.readyState = 0;
  audioEl.currentTime = 0;
  audioEl.load = () => { audioEl.readyState = 0; };
  audioEl.play = () => { playCalls += 1; return Promise.reject(new Error('autoplay blocked')); };

  const checkLegacy = pane => {
    const rows = pane.querySelectorAll('.tr-entry-glow-voice');
    for (const [i, word] of ['clip one line', 'clip two line'].entries()) {
      assert.strictEqual(rows[i].querySelector('.tr-glow-voice-text').textContent, word);
      assert.ok(rows[i].querySelector('.tr-glow-state-note'));
    }
  };
  checkLegacy(panel);
  audioEl.dispatchEvent({ type: 'ended' });
  assert.strictEqual(audioEl.src, '/clip-1.gwav', 'no automatic jump across missing audio');
  // Rapid click line A -> line B before loadedmetadata fires: stale seek A must be cancelled!
  const entries = panel.querySelectorAll('.tr-entry-glow-voice');
  entries[0].dispatchEvent({ type: 'click' });
  entries[1].dispatchEvent({ type: 'click' });
  assert.strictEqual(audioEl.src, '/clip-2.gwav');
  audioEl.readyState = 1;
  audioEl.dispatchEvent({ type: 'loadedmetadata' });
  await new Promise(setImmediate);
  assert.strictEqual(audioEl.currentTime, 2.5, 'only the latest seek applies when loadedmetadata resolves');
  assert.strictEqual(playCalls, 1, 'superseded click never fires play()');

  // Switching tabs while loadedmetadata is pending must NOT trigger ghost playback when loadedmetadata arrives!
  audioEl.readyState = 0;
  entries[0].dispatchEvent({ type: 'click' });
  const audioTab = env.doc.getElementById('trTabs').querySelector('[data-tab="audio"]');
  audioTab.dispatchEvent({ type: 'click' });
  audioEl.readyState = 1;
  audioEl.dispatchEvent({ type: 'loadedmetadata' });
  await new Promise(setImmediate);
  assert.strictEqual(playCalls, 1, 'late loadedmetadata on inactive tab never starts ghost playback');

  // Audio tab renders one player per distinct clip with audio.clip.at labels.
  const audioPane = panel.querySelector('#tr-tabpanel-audio');
  const players = audioPane.querySelectorAll('.tr-audio-player');
  checkLegacy(audioPane);
  const second = players[1].querySelector('audio');
  let jumps = 0;
  second.readyState = 1;
  second.play = () => { jumps += 1; return Promise.resolve(); };
  players[0].querySelector('audio').dispatchEvent({ type: 'ended' });
  assert.strictEqual(jumps, 0);
  assert.strictEqual(players.length, 2);
  assert.strictEqual(
    players[0].querySelector('.tr-audio-player-label').textContent,
    i18n.render('journal.window.transcripts.glow.audio.clip.at', [['time', readerTime(env, '11:15:00')]]),
  );
  assert.strictEqual(
    players[1].querySelector('.tr-audio-player-label').textContent,
    i18n.render('journal.window.transcripts.glow.audio.clip.at', [['time', readerTime(env, '11:16:10')]]),
  );
});

test('glow duration splits play the exact successor from its start on either tab', async () => {
  const stream = 'phone_glow';
  const key = '111500_200';
  const env = await createEnvironment('https://journal.example/app/transcripts/20261210', 'analyzed', false,
    [{ key, stream, start: '11:15', end: '11:19', kind: 'glow', types: ['glow'], data_state: { glow: 'analyzed' } }],
    { audioRanges: [], journalFormat: seededJournalFormat({ phone_glow: 'iPhone' }, { phone_glow: { what: null, imported: false } }) });
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    segment_key: key, kind: 'glow', stream, day: '20261210', data_state: { glow: 'analyzed' },
    parts: { audio: true, camera_frames: false, typed_words: false },
    glow: { id: 'continuous', opened_at: '2026-12-10T11:15:00.000-07:00', duration_ms: 200000, items: [
      { modality: 'voice', owner: true, at_ms: 0, text: 'first', audio_url: '/first.gwav', seek_ms: 0, state: 'analyzed', continues: '/next.gwav' },
      { modality: 'voice', owner: true, at_ms: 180500, text: 'marker', audio_url: '/next.gwav', seek_ms: 0, state: 'analyzed' },
    ] },
  });
  const timeline = env.doc.getElementById('trPanel').querySelector('audio');
  let plays = 0;
  const record = player => {
    player.readyState = 1;
    player.currentTime = 15;
    player.play = () => { plays += 1; return Promise.resolve(); };
  };
  record(timeline);
  timeline.load = () => {};
  timeline.dispatchEvent({ type: 'ended' });
  timeline.dispatchEvent({ type: 'loadedmetadata' });
  assert.strictEqual(timeline.src, '/next.gwav');
  assert.strictEqual(timeline.currentTime, 0);
  assert.strictEqual(plays, 1);
  env.doc.getElementById('trTabs').querySelector('[data-tab="audio"]').dispatchEvent({ type: 'click' });
  const players = env.doc.getElementById('trPanel').querySelector('#tr-tabpanel-audio').querySelectorAll('audio');
  record(players[1]);
  players[0].dispatchEvent({ type: 'ended' });
  assert.strictEqual(players[1].currentTime, 0);
  assert.strictEqual(plays, 2);
});

test('glow lightbox pre-populates on direct #key/frames deep-link and never crosses into adjacent screen segments', async () => {
  const segs = [
    { key: '110000_60', stream: 'desk', start: '11:00', end: '11:01', types: ['screen'], data_state: { screen: 'analyzed' } },
    { key: '111500_30', stream: 'phone_glow', start: '11:15', end: '11:16', kind: 'glow', types: ['glow'], data_state: { glow: 'analyzed' } },
    { key: '113000_60', stream: 'desk', start: '11:30', end: '11:31', types: ['screen'], data_state: { screen: 'analyzed' } },
  ];
  const env = await createEnvironment('https://journal.example/app/transcripts/20261210?stream=phone_glow#111500_30/frames', 'analyzed', false, segs, {
    audioRanges: [],
    screenRanges: [{ start: '11:00', end: '11:31', streams: ['desk'], state: 'analyzed' }],
    journalFormat: seededJournalFormat({ phone_glow: 'iPhone', desk: 'Mac' }, { phone_glow: { what: null, imported: false }, desk: { what: 'screen', imported: false } }),
  });
  const i18n = env.window.JournalI18n;

  await env.releasePendingSegmentGets('analyzed', {
    segment_key: '111500_30',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'analyzed' },
    parts: { audio: false, camera_frames: true, typed_words: false },
    taught_voice: false,
    taught_face: false,
    glow: {
      id: 'g-frames',
      opened_at: '2026-12-10T11:15:00.000-07:00',
      duration_ms: 30000,
      items: [
        { modality: 'frame', lens: 'rear', at_ms: 1000, description: 'first view', image_url: '/f1.gframe', state: 'analyzed' },
        { modality: 'frame', lens: 'front', at_ms: 5000, description: 'second view', image_url: '/f2.gframe', state: 'analyzed' },
      ],
    },
  });

  const framesPane = env.doc.getElementById('trPanel').querySelector('#tr-tabpanel-frames');
  assert.ok(framesPane && framesPane.classList.contains('active'), 'direct deep-link activates frames tab');
  const cards = framesPane.querySelectorAll('.tr-glow-frame-card-btn');
  assert.strictEqual(cards.length, 2);

  // Open lightbox from frames tab (allScreenFrames must already be populated before activateTab!).
  cards[0].dispatchEvent({ type: 'click' });
  const modal = env.doc.getElementById('trImageModal');
  assert.ok(modal, 'lightbox opens directly from #key/frames deep-link');
  assert.strictEqual(modal.getAttribute('aria-label'), i18n.render('journal.window.transcripts.glow.frame.viewer.label'));
  assert.ok(modal.textContent.includes(i18n.render('journal.window.transcripts.glow.frame.rear')));
  assert.ok(modal.textContent.includes('11:15:01'));
  assert.ok(modal.textContent.includes('first view'));

  const requestsBeforeStep = env.requested.length;
  // ArrowLeft at first frame must NOT fetch or cross into prior screen segment.
  env.doc.dispatchEvent({ type: 'keydown', key: 'ArrowLeft' });
  await new Promise(setImmediate);
  assert.strictEqual(env.requested.length, requestsBeforeStep, 'ArrowLeft at glow start never fetches neighbor');
  assert.ok(modal.textContent.includes('first view'));

  // ArrowRight steps to frame 2, then second ArrowRight must NOT fetch or cross into next screen segment.
  env.doc.dispatchEvent({ type: 'keydown', key: 'ArrowRight' });
  await new Promise(setImmediate);
  assert.ok(modal.textContent.includes('second view'));
  assert.ok(modal.textContent.includes(i18n.render('journal.window.transcripts.glow.frame.front')));
  assert.ok(modal.textContent.includes('11:15:05'));

  env.doc.dispatchEvent({ type: 'keydown', key: 'ArrowRight' });
  await new Promise(setImmediate);
  assert.strictEqual(env.requested.length, requestsBeforeStep, 'ArrowRight at glow end never fetches neighbor');
  assert.ok(modal.textContent.includes('second view'));

  env.doc.dispatchEvent({ type: 'keydown', key: 'Escape' });
  assert.strictEqual(env.doc.getElementById('trImageModal'), null, 'Escape closes lightbox');
});

test('pending glow polling updates pane without interrupting audio, preserves burst expansion, applies real data_state transitions, and preserves failed_final', async () => {
  const segs = [
    { key: '111500_30', stream: 'phone_glow', start: '11:15', end: '11:16', kind: 'glow', types: ['glow'], data_state: { glow: 'pending' } },
  ];
  const env = await createEnvironment('https://journal.example/app/transcripts/20261210', 'pending', false, segs, {
    audioRanges: [],
    journalFormat: seededJournalFormat({ phone_glow: 'iPhone' }, { phone_glow: { what: null, imported: false } }),
  });
  const i18n = env.window.JournalI18n;

  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  const makeItems = (voiceEntries, fState) => [
    ...voiceEntries,
    { modality: 'frame', lens: 'rear', at_ms: 5000, image_url: '/f1.gframe', state: fState, description: fState === 'analyzed' ? 'done 1' : undefined },
    { modality: 'frame', lens: 'rear', at_ms: 6000, image_url: '/f2.gframe', state: fState, description: fState === 'analyzed' ? 'done 2' : undefined },
    { modality: 'frame', lens: 'rear', at_ms: 7000, image_url: '/f3.gframe', state: fState, description: fState === 'analyzed' ? 'done 3' : undefined },
    { modality: 'frame', lens: 'rear', at_ms: 8000, image_url: '/f4.gframe', state: fState, description: fState === 'analyzed' ? 'done 4' : undefined },
  ];
  await env.releasePendingSegmentGets('pending', {
    segment_key: '111500_30',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'pending' },
    parts: { audio: true, camera_frames: true, typed_words: false },
    taught_voice: false,
    taught_face: false,
    glow: {
      id: 'g-poll',
      opened_at: '2026-12-10T11:15:00.000-07:00',
      duration_ms: 30000,
      items: makeItems([{ modality: 'voice', owner: true, at_ms: 0, audio_url: '/clip.gwav', seek_ms: 0, state: 'pending' }], 'pending'),
    },
  });

  const panel = env.doc.getElementById('trPanel');
  const originalAudio = panel.querySelector('audio');
  originalAudio.paused = false;
  // Expand the burst before polling fires.
  panel.querySelector('.tr-glow-burst-header').dispatchEvent({ type: 'click' });
  assert.ok(panel.querySelector('.tr-glow-burst').classList.contains('expanded'));

  // Poll 1: preceding pending voice clip expands into TWO analyzed utterances (shifting array index!),
  //         frames still pending, server sends real data_state: { glow: "analyzing" }.
  assert.strictEqual(env.intervals.size, 1, 'pending glow starts poller');
  const [pollFn] = [...env.intervals.values()];
  const poll1 = pollFn();
  await env.releasePendingSegmentGets('analyzing', {
    segment_key: '111500_30',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'analyzing' },
    parts: { audio: true, camera_frames: true, typed_words: false },
    taught_voice: false,
    taught_face: false,
    glow: {
      id: 'g-poll',
      opened_at: '2026-12-10T11:15:00.000-07:00',
      duration_ms: 30000,
      items: makeItems([
        { modality: 'voice', owner: true, at_ms: 0, text: 'fresh words', audio_url: '/clip.gwav', seek_ms: 0, state: 'analyzed' },
        { modality: 'voice', owner: true, at_ms: 2000, text: 'second utterance', audio_url: '/clip.gwav', seek_ms: 2000, state: 'analyzed' },
      ], 'pending'),
    },
  });
  await poll1;
  assert.strictEqual(panel.querySelector('audio'), originalAudio, 'audio element survives in-place item update');
  assert.strictEqual(originalAudio.paused, false, 'playing audio is not stopped by poll');
  assert.ok(panel.textContent.includes('fresh words'));
  assert.ok(panel.textContent.includes('second utterance'));
  assert.ok(panel.querySelector('.tr-glow-burst').classList.contains('expanded'), 'burst expansion survives index shift when earlier clip expands');
  assert.ok(getZoomPills(env.doc)[0].classList.contains('tr-zoom-pill-analyzing'), 'rail transitions from pending to analyzing mid-poll');
  assert.strictEqual(getZoomPills(env.doc)[0].classList.contains('tr-zoom-pill-pending'), false);
  assert.strictEqual(env.intervals.size, 1, 'poller stays active while analyzing');

  // Poll 2: all items settled -> poller stops and rail updates from analyzing to analyzed.
  const poll2 = pollFn();
  await env.releasePendingSegmentGets('analyzed', {
    segment_key: '111500_30',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'analyzed' },
    parts: { audio: true, camera_frames: true, typed_words: false },
    taught_voice: false,
    taught_face: false,
    glow: {
      id: 'g-poll',
      opened_at: '2026-12-10T11:15:00.000-07:00',
      duration_ms: 30000,
      items: makeItems([
        { modality: 'voice', owner: true, at_ms: 0, text: 'fresh words', audio_url: '/clip.gwav', seek_ms: 0, state: 'analyzed' },
        { modality: 'voice', owner: true, at_ms: 2000, text: 'second utterance', audio_url: '/clip.gwav', seek_ms: 2000, state: 'analyzed' },
      ], 'analyzed'),
    },
  });
  await poll2;
  assert.strictEqual(env.intervals.size, 0, 'poller stops once glow settles to analyzed');
  assert.strictEqual(getZoomPills(env.doc)[0].classList.contains('tr-zoom-pill-pending'), false, 'rail clears pending state once settled');
  assert.strictEqual(getZoomPills(env.doc)[0].classList.contains('tr-zoom-pill-analyzing'), false, 'rail clears analyzing state once settled');
  assert.strictEqual(panel.querySelector('audio'), originalAudio, 'audio element still uninterrupted on settle');

  // Pending -> failed_final with processing_reason_code: { glow: 'corrupt_input' } delivered only on
  // the poll preserves failed_final (never downgraded to retryable failed) and stops poller.
  const envFinal = await createEnvironment('https://journal.example/app/transcripts/20261210', 'pending', false, [
    { key: '111500_30', stream: 'phone_glow', start: '11:15', end: '11:16', kind: 'glow', types: ['glow'], data_state: { glow: 'pending' } },
  ], {
    audioRanges: [],
    journalFormat: seededJournalFormat({ phone_glow: 'iPhone' }, { phone_glow: { what: null, imported: false } }),
  });
  getZoomPills(envFinal.doc)[0].dispatchEvent({ type: 'click' });
  await envFinal.releasePendingSegmentGets('pending', {
    segment_key: '111500_30',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'pending' },
    parts: { audio: true, camera_frames: false, typed_words: false },
    taught_voice: false,
    taught_face: false,
    glow: { id: 'g-final', opened_at: '2026-12-10T11:15:00.000-07:00', duration_ms: 30000, items: [{ modality: 'voice', owner: true, at_ms: 0, audio_url: '/c.gwav', seek_ms: 0, state: 'pending' }] },
  });
  assert.strictEqual(envFinal.intervals.size, 1);
  const [pollFinal] = [...envFinal.intervals.values()];
  const pFinal = pollFinal();
  await envFinal.releasePendingSegmentGets('failed_final', {
    segment_key: '111500_30',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'failed_final' },
    processing_reason_code: { glow: 'corrupt_input' },
    parts: { audio: true, camera_frames: false, typed_words: false },
    taught_voice: false,
    taught_face: false,
    glow: { id: 'g-final', opened_at: '2026-12-10T11:15:00.000-07:00', duration_ms: 30000, items: [{ modality: 'voice', owner: true, at_ms: 0, audio_url: '/c.gwav', seek_ms: 0, state: 'failed' }] },
  });
  await pFinal;
  assert.strictEqual(envFinal.intervals.size, 0, 'poller stops on failed_final');
  const finalPill = getZoomPills(envFinal.doc)[0];
  const expectedFailedFinalLabel = i18n.render('journal.window.transcripts.analysis.state.failed.final');
  assert.ok(finalPill.classList.contains('tr-zoom-pill-failed'), 'failed_final renders failed rail pill');
  assert.ok(finalPill.title.includes(expectedFailedFinalLabel), `failed_final title preserves failed.final copy: ${finalPill.title}`);
  assert.ok(finalPill.getAttribute('aria-label').includes(expectedFailedFinalLabel), `failed_final aria-label preserves failed.final copy: ${finalPill.getAttribute('aria-label')}`);

  // Pending -> terminal failed with failed items stops polling immediately.
  const envFailed = await createEnvironment('https://journal.example/app/transcripts/20261210', 'pending', false, [
    { key: '111500_30', stream: 'phone_glow', start: '11:15', end: '11:16', kind: 'glow', types: ['glow'], data_state: { glow: 'pending' } },
  ], {
    audioRanges: [],
    journalFormat: seededJournalFormat({ phone_glow: 'iPhone' }, { phone_glow: { what: null, imported: false } }),
  });
  getZoomPills(envFailed.doc)[0].dispatchEvent({ type: 'click' });
  await envFailed.releasePendingSegmentGets('pending', {
    segment_key: '111500_30',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'pending' },
    parts: { audio: true, camera_frames: false, typed_words: false },
    taught_voice: false,
    taught_face: false,
    glow: { id: 'g-failed', opened_at: '2026-12-10T11:15:00.000-07:00', duration_ms: 30000, items: [{ modality: 'voice', owner: true, at_ms: 0, audio_url: '/c.gwav', seek_ms: 0, state: 'pending' }] },
  });
  assert.strictEqual(envFailed.intervals.size, 1);
  const [pollFailed] = [...envFailed.intervals.values()];
  const pFailed = pollFailed();
  await envFailed.releasePendingSegmentGets('failed', {
    segment_key: '111500_30',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'failed' },
    parts: { audio: true, camera_frames: false, typed_words: false },
    taught_voice: false,
    taught_face: false,
    glow: { id: 'g-failed', opened_at: '2026-12-10T11:15:00.000-07:00', duration_ms: 30000, items: [{ modality: 'voice', owner: true, at_ms: 0, audio_url: '/c.gwav', seek_ms: 0, state: 'failed' }] },
  });
  await pFailed;
  assert.strictEqual(envFailed.intervals.size, 0, 'poller stops immediately when glow settles to failed with failed items');
  assert.ok(getZoomPills(envFailed.doc)[0].classList.contains('tr-zoom-pill-failed'));

  // 404 during pending glow poll also stops the poller cleanly.
  const env404 = await createEnvironment('https://journal.example/app/transcripts/20261210', 'pending', false, [
    { key: '111500_30', stream: 'phone_glow', start: '11:15', end: '11:16', kind: 'glow', types: ['glow'], data_state: { glow: 'pending' } },
  ], {
    audioRanges: [],
    journalFormat: seededJournalFormat({ phone_glow: 'iPhone' }, { phone_glow: { what: null, imported: false } }),
  });
  getZoomPills(env404.doc)[0].dispatchEvent({ type: 'click' });
  await env404.releasePendingSegmentGets('pending', {
    segment_key: '111500_30',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'pending' },
    parts: { audio: true, camera_frames: false, typed_words: false },
    taught_voice: false,
    taught_face: false,
    glow: { id: 'g-404', opened_at: '2026-12-10T11:15:00.000-07:00', duration_ms: 30000, items: [{ modality: 'voice', owner: true, at_ms: 0, audio_url: '/c.gwav', seek_ms: 0, state: 'pending' }] },
  });
  assert.strictEqual(env404.intervals.size, 1);
  const [poll404] = [...env404.intervals.values()];
  const p404 = poll404();
  env404.segmentGetRequests.filter((r) => !r.fulfilled && !r.aborted).pop().resolveStatus(404, { error: 'gone' });
  await p404;
  assert.strictEqual(env404.intervals.size, 0, '404 during pending glow poll stops poller');
});

test('glow delete and erase modals handle single open glow, omitted learning note, Select-mode async fetch, failure retry, and import-fetch races', async () => {
  const segs = [
    { key: '111500_30', stream: 'phone_glow', start: '11:15', end: '11:16', kind: 'glow', types: ['glow'], data_state: { glow: 'analyzed' } },
    { key: '112000_30', stream: 'phone_glow', start: '11:20', end: '11:21', kind: 'glow', types: ['glow'], data_state: { glow: 'analyzed' } },
    { key: '113000_60', stream: 'room', start: '11:30', end: '11:31', types: ['audio'], data_state: { audio: 'analyzed' } },
  ];
  const env = await createEnvironment('https://journal.example/app/transcripts/20261210', 'analyzed', false, segs, {
    audioRanges: [{ start: '11:30', end: '11:31', streams: ['room'], state: 'analyzed' }],
    journalFormat: seededJournalFormat({ phone_glow: 'iPhone', room: 'Room Mic' }, { phone_glow: { what: null, imported: false }, room: { what: 'audio', imported: false } }),
  });
  const i18n = env.window.JournalI18n;
  const $ = (id) => env.doc.getElementById(id);

  // 1. Single open glow with taught_voice + taught_face -> dynamic parts + move/erase learning notes.
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    segment_key: '111500_30',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'analyzed' },
    parts: { audio: true, camera_frames: true, typed_words: true },
    taught_voice: true,
    taught_face: true,
    glow: { id: 'g-1', opened_at: '2026-12-10T11:15:00.000-07:00', duration_ms: 30000, items: [{ modality: 'typed', owner: true, at_ms: 0, text: 'hi' }] },
  });
  $('trDeleteBtn').dispatchEvent({ type: 'click' });
  assert.strictEqual($('trDeleteSegmentModalTitle').textContent, i18n.render('journal.window.transcripts.glow.delete.title'));
  assert.ok($('trDeleteSegmentModalBody').textContent.includes(i18n.render('journal.window.transcripts.glow.heading', [['device', 'iPhone']])));
  const partTexts = $('trDeleteSegmentModalBody').querySelectorAll('.tr-delete-segment-list li').map((li) => li.textContent);
  assert.ok(partTexts.includes(TRASH_COPY.parts.audio));
  assert.ok(partTexts.includes(TRASH_COPY.parts.cameraFrames));
  assert.ok(partTexts.includes(TRASH_COPY.parts.typedWords));
  assert.ok(partTexts.includes(TRASH_COPY.parts.analysis));
  assert.ok(!partTexts.includes(TRASH_COPY.parts.screen), 'glow delete never lists screen frames');
  assert.strictEqual(
    $('trDeleteSegmentModalBody').querySelector('.tr-delete-glow-learning').textContent,
    i18n.render('journal.window.transcripts.glow.delete.learning.note.both'),
  );
  $('trDeleteSegmentModalErase').dispatchEvent({ type: 'click' });
  assert.strictEqual($('trDeleteSegmentModalTitle').textContent, i18n.render('journal.window.transcripts.glow.delete.erase.title'));
  assert.strictEqual(
    $('trDeleteSegmentModalBody').querySelector('.tr-delete-glow-learning').textContent,
    i18n.render('journal.window.transcripts.glow.delete.erase.learning.note.both'),
  );
  $('trDeleteSegmentModalCancel').dispatchEvent({ type: 'click' });

  // 2. Single open glow with taught_voice: false && taught_face: false omits learning note completely.
  getZoomPills(env.doc)[1].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', {
    segment_key: '112000_30',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'analyzed' },
    parts: { audio: false, camera_frames: false, typed_words: true, tapped_notes: false },
    taught_voice: false,
    taught_face: false,
    glow: { id: 'g-2', opened_at: '2026-12-10T11:20:00.000-07:00', duration_ms: 30000, items: [{ modality: 'typed', owner: true, at_ms: 0, text: 'typed only' }] },
  });
  $('trDeleteBtn').dispatchEvent({ type: 'click' });
  const typedOnlyParts = $('trDeleteSegmentModalBody').querySelectorAll('.tr-delete-segment-list li').map((li) => li.textContent);
  assert.ok(typedOnlyParts.includes(TRASH_COPY.parts.typedWords));
  assert.ok(!typedOnlyParts.includes(TRASH_COPY.parts.tappedNotes));
  assert.strictEqual($('trDeleteSegmentModalBody').querySelector('.tr-delete-glow-learning'), null, 'learning note omitted when neither taught');
  $('trDeleteSegmentModalCancel').dispatchEvent({ type: 'click' });

  // 2b. Watch glow rendering (tapped micro-label, class reuse, data-glow-modality) and
  //     tap-only vs mixed watch delete modal parts & learning note.
  const watchSegs = [
    { key: '120000_1', stream: 'watch_glow_stream', start: '12:00', end: '12:01', kind: 'glow', types: ['glow'], data_state: { glow: 'analyzed' } },
    { key: '121000_30', stream: 'watch_glow_stream', start: '12:10', end: '12:11', kind: 'glow', types: ['glow'], data_state: { glow: 'analyzed' } },
  ];
  const watchEnv = await createEnvironment('https://journal.example/app/transcripts/20261210', 'analyzed', false, watchSegs, {
    journalFormat: seededJournalFormat(
      { watch_glow_stream: 'your watch · glow' },
      { watch_glow_stream: { what: 'glow', imported: false } },
    ),
  });
  const w$ = (id) => watchEnv.doc.getElementById(id);
  getZoomPills(watchEnv.doc)[0].dispatchEvent({ type: 'click' });
  await watchEnv.releasePendingSegmentGets('analyzed', {
    segment_key: '120000_1',
    kind: 'glow',
    stream: 'watch_glow_stream',
    day: '20261210',
    data_state: { glow: 'analyzed' },
    parts: { audio: false, camera_frames: false, typed_words: false, tapped_notes: true },
    taught_voice: false,
    taught_face: false,
    glow: {
      id: 'g-watch-tap',
      opened_at: '2026-12-10T12:00:00.000-07:00',
      duration_ms: 0,
      items: [{
        modality: 'tapped',
        owner: true,
        at_ms: 0,
        text: "i'm with Maya",
        category: 'moment',
        parts: ['moment', 'i_m_with'],
        word: { kind: 'person', value: 'Maya' },
      }],
    },
  });
  const tappedRows = w$('trPanel').querySelectorAll('.tr-entry-glow-tapped');
  assert.strictEqual(tappedRows.length, 1);
  assert.ok(tappedRows[0].className.includes('tr-entry-glow-typed'), 'reuses typed glow CSS block styling');
  assert.strictEqual(tappedRows[0].getAttribute('data-glow-modality'), 'tapped');
  assert.strictEqual(
    tappedRows[0].querySelector('.tr-glow-typed-label').textContent,
    i18n.render('journal.window.transcripts.glow.tapped.label'),
  );
  assert.strictEqual(tappedRows[0].querySelector('.tr-glow-typed-text').textContent, "i'm with Maya");
  w$('trDeleteBtn').dispatchEvent({ type: 'click' });
  assert.ok(
    w$('trDeleteSegmentModalBody').textContent.includes(
      i18n.render('journal.window.transcripts.glow.heading', [['device', 'your watch']]),
    ),
  );
  const watchTapParts = w$('trDeleteSegmentModalBody').querySelectorAll('.tr-delete-segment-list li').map((li) => li.textContent);
  assert.ok(watchTapParts.includes(TRASH_COPY.parts.tappedNotes));
  assert.ok(!watchTapParts.includes(TRASH_COPY.parts.audio));
  assert.ok(!watchTapParts.includes(TRASH_COPY.parts.cameraFrames));
  assert.ok(!watchTapParts.includes(TRASH_COPY.parts.typedWords));
  assert.strictEqual(w$('trDeleteSegmentModalBody').querySelector('.tr-delete-glow-learning'), null);
  w$('trDeleteSegmentModalCancel').dispatchEvent({ type: 'click' });

  getZoomPills(watchEnv.doc)[1].dispatchEvent({ type: 'click' });
  await watchEnv.releasePendingSegmentGets('analyzed', {
    segment_key: '121000_30',
    kind: 'glow',
    stream: 'watch_glow_stream',
    day: '20261210',
    data_state: { glow: 'analyzed' },
    parts: { audio: true, camera_frames: false, typed_words: false, tapped_notes: true },
    taught_voice: true,
    taught_face: false,
    glow: {
      id: 'g-watch-mixed',
      opened_at: '2026-12-10T12:10:00.000-07:00',
      duration_ms: 15000,
      items: [
        { modality: 'voice', owner: true, at_ms: 0, text: 'headed out', audio_url: '/a.gwav', seek_ms: 0, state: 'analyzed' },
        { modality: 'tapped', owner: true, at_ms: 3000, text: 'i feel calm', category: 'feel', parts: ['feel', 'calm'] },
      ],
    },
  });
  w$('trDeleteBtn').dispatchEvent({ type: 'click' });
  const watchMixedParts = w$('trDeleteSegmentModalBody').querySelectorAll('.tr-delete-segment-list li').map((li) => li.textContent);
  assert.ok(watchMixedParts.includes(TRASH_COPY.parts.audio));
  assert.ok(watchMixedParts.includes(TRASH_COPY.parts.tappedNotes));
  assert.ok(!watchMixedParts.includes(TRASH_COPY.parts.typedWords));
  assert.strictEqual(
    w$('trDeleteSegmentModalBody').querySelector('.tr-delete-glow-learning').textContent,
    i18n.render('journal.window.transcripts.glow.delete.learning.note.voice'),
  );
  w$('trDeleteSegmentModalCancel').dispatchEvent({ type: 'click' });

  // 3. Select-mode multi-select containing an UNSELECTED glow (key 111500_30) + audio segment (113000_60):
  //    blocks all 3 action buttons while loading, survives concurrent readDialogImports re-render, focuses Cancel, and handles failure + retry!
  let resolveImportsPost;
  const raceEnv = await createEnvironment('https://journal.example/app/transcripts/20261210', 'analyzed', false, segs, {
    audioRanges: [{ start: '11:30', end: '11:31', streams: ['room'], state: 'analyzed' }],
    journalFormat: seededJournalFormat({ phone_glow: 'iPhone', room: 'Room Mic' }, { phone_glow: { what: null, imported: false }, room: { what: 'audio', imported: false } }),
    postResponse: (record) => {
      if (record.url === '/app/transcripts/api/segments/imports') {
        return new Promise((resolve) => { resolveImportsPost = resolve; });
      }
      return { status: 200, body: { ok: true } };
    },
  });
  const r$ = (id) => raceEnv.doc.getElementById(id);
  r$('trSelectBtn').dispatchEvent({ type: 'click' });
  const pickRows = r$('trPickList').querySelectorAll('label.trash-row');
  assert.ok(pickRows[0].textContent.includes(i18n.render('journal.window.transcripts.glow.heading', [['device', 'iPhone']])));
  const box0 = pickRows[0].querySelector('input');
  box0.checked = true;
  box0.dispatchEvent({ type: 'change' });
  const box2 = pickRows[2].querySelector('input');
  box2.checked = true;
  box2.dispatchEvent({ type: 'change' });
  r$('trPickDelete').dispatchEvent({ type: 'click' });

  // Async glow fetch is now in flight -> all 3 destructive buttons disabled, focus on Cancel.
  assert.strictEqual(r$('trDeleteSegmentModalConfirm').disabled, true);
  assert.strictEqual(r$('trDeleteSegmentModalErase').disabled, true);
  assert.strictEqual(r$('trDeleteSegmentModalEraseConfirm').disabled, true);
  assert.strictEqual(raceEnv.doc.activeElement, r$('trDeleteSegmentModalCancel'), 'focus lands on Cancel while confirm is disabled');
  assert.ok(r$('trDeleteSegmentModalBody').querySelector('.tr-delete-glow-status'));

  // Resolve concurrent readDialogImports while glow fetch is STILL in flight -> loading status & disabled buttons MUST survive re-render!
  resolveImportsPost({ status: 200, body: { imports: [] } });
  await new Promise(setImmediate);
  await new Promise(setImmediate);
  assert.strictEqual(r$('trDeleteSegmentModalConfirm').disabled, true, 'imports re-render must not re-enable confirm while glow detail is loading');
  assert.strictEqual(r$('trDeleteSegmentModalErase').disabled, true);
  assert.strictEqual(r$('trDeleteSegmentModalEraseConfirm').disabled, true);
  assert.ok(r$('trDeleteSegmentModalBody').querySelector('.tr-delete-glow-status'));

  // Fail the in-flight glow detail fetch -> stays fail-closed with retry button.
  const failedReq = raceEnv.segmentGetRequests.filter((r) => !r.fulfilled && !r.aborted).pop();
  failedReq.resolveStatus(500, { error: 'boom' });
  await new Promise(setImmediate);
  await new Promise(setImmediate);
  assert.strictEqual(r$('trDeleteSegmentModalConfirm').disabled, true, 'failed glow detail fetch stays fail-closed');
  assert.strictEqual(r$('trDeleteSegmentModalErase').disabled, true);
  assert.strictEqual(r$('trDeleteSegmentModalEraseConfirm').disabled, true);
  const retryBtn = r$('trDeleteSegmentModalBody').querySelector('.tr-delete-glow-retry');
  assert.ok(retryBtn, 'failed fetch renders retry control');

  // Click retry and resolve with taught_voice: true -> unlocks buttons and renders voice learning note!
  retryBtn.dispatchEvent({ type: 'click' });
  const retryReq = raceEnv.segmentGetRequests.filter((r) => !r.fulfilled && !r.aborted).pop();
  retryReq.resolve('analyzed', {
    segment_key: '111500_30',
    kind: 'glow',
    stream: 'phone_glow',
    day: '20261210',
    data_state: { glow: 'analyzed' },
    parts: { audio: true, camera_frames: false, typed_words: true },
    taught_voice: true,
    taught_face: false,
    glow: { id: 'g-1', opened_at: '2026-12-10T11:15:00.000-07:00', duration_ms: 30000, items: [{ modality: 'voice', owner: true, at_ms: 0, text: 'hi', audio_url: '/a.gwav', seek_ms: 0, state: 'analyzed' }] },
  });
  await new Promise(setImmediate);
  await new Promise(setImmediate);
  assert.strictEqual(r$('trDeleteSegmentModalConfirm').disabled, false);
  assert.strictEqual(r$('trDeleteSegmentModalErase').disabled, false);
  assert.strictEqual(r$('trDeleteSegmentModalEraseConfirm').disabled, false);
  assert.strictEqual(
    r$('trDeleteSegmentModalBody').querySelector('.tr-delete-glow-learning').textContent,
    i18n.render('journal.window.transcripts.glow.delete.learning.note.voice'),
  );
  r$('trDeleteSegmentModalErase').dispatchEvent({ type: 'click' });
  assert.strictEqual(
    r$('trDeleteSegmentModalBody').querySelector('.tr-delete-glow-learning').textContent,
    i18n.render('journal.window.transcripts.glow.delete.erase.learning.note.voice'),
  );
  r$('trDeleteSegmentModalCancel').dispatchEvent({ type: 'click' });
});

// ----- A change's answer that is late, lost, or given twice -----

// Replies that wait until the test gives them.
function heldReplies(only = () => true) {
  const held = [];
  return {
    held,
    hold: (record) => (only(record.url)
      ? new Promise((resolve) => { held.push({ record, answer: async (reply) => { resolve(reply); await settle(); } }); })
      : { status: 200, body: { imports: [], ok: true } }),
  };
}

const click = (el) => el.dispatchEvent({ type: 'click', bubbles: true });
const pillOf = (env, stream, key) => getZoomPills(env.doc).find((pill) => pill.dataset.stream === stream && pill.dataset.key === key);
const pressDialog = async (env, erase = false) => {
  const $ = (id) => env.doc.getElementById(id);
  if (erase) {
    click($('trDeleteSegmentModalErase'));
    await settle();
  }
  click($(erase ? 'trDeleteSegmentModalEraseConfirm' : 'trDeleteSegmentModalConfirm'));
};
// A lock covers the view and leaves it mounted; the unlock is told first.
const lockPage = (env) => env.window.SolWrites.lock();
const unlockPage = async (env) => {
  env.window.dispatchEvent({ type: 'sol-dashboard-unlocked' });
  await settle();
};

const labelledSegment = { ...PICKER_SEGMENT, chunks: PICKER_SEGMENT.chunks.map((chunk) => (
  chunk.sentence_id === 1 ? { ...chunk, owner_line_label: { speaker: null, set_at: 1 } } : chunk)) };
const analysisIn = (state) => ({ data_state: { screen: state }, chunks: [] });
const damagedIn = (lines) => ({
  chunks: [{ type: 'audio', time: '11:45:01', timestamp: 1, markdown: 'a turn that stays' }],
  damaged_lines: lines,
});
const DAMAGED = damagedIn([{ type: 'audio', file: 'chronicle/20200115/room/114500_300/audio.jsonl', valid: 3, damaged: 1, truncated_tail: true, interior: 0 }]);
const voicedSegment = { ...PICKER_SEGMENT, chunks: PICKER_SEGMENT.chunks.map((chunk) => (chunk.sentence_id === 3
  ? { ...chunk, speaker_voice: { voice_id: 4, entity_id: null, name: null, sentence_count: 19, recording_count: 4 } } : chunk)) };
const pictureSegment = {
  data_state: { messages: 'analyzed' },
  chunks: [{
    type: 'transcript', time: '11:45:00', timestamp: 0, speaker: 'You', text: 'Three ferries.',
    message: {
      file: 'conversation_transcript.jsonl', turn_id: 'conversation_transcript.jsonl#0-e1',
      sent_at: '2020-01-15T17:16:00Z', is_owner: true, to: ['Casey'], subject: 'ferries',
      blocks: [{ kind: 'paragraph', start: 0, end: 14 }],
      attachments: [{ name: 'site-photo.jpg', state: 'ambiguous', attachment_id: 'b'.repeat(64) }],
    },
  }],
};
const spokenIn = (source) => ({
  chunks: [], data_state: { audio: 'pending' },
  audio_speech: {
    schema_version: 1, primary_source_id: 'mic_audio.wav', sources: [samplePendingSource(source)], retarget_options: sampleRetargetOptions(),
  },
});

// Each change made in an open recording: what the journal shows before and once
// it's made, how it is pressed, its control, where it says what went wrong, and
// an answer that only comes before anything changed.
const RECORDING_WRITES = [
  {
    name: "a line's answer", route: '/line-label/', before: PICKER_SEGMENT, after: labelledSegment,
    press: async (env) => {
      click(env.doc.querySelector('[data-action="speaker-picker"][data-sentence-id="1"]'));
      await settle();
      click(env.doc.querySelector('.tr-speaker-popover [data-speaker-option="unknown"]'));
    },
    control: (env) => env.doc.querySelector('[data-action="speaker-picker"][data-sentence-id="1"]'),
    error: '.tr-speaker-status-error',
    refusal: { status: 409, body: { error: 'refused', reason_code: 'owner_line_source_unsupported' } },
  },
  {
    name: 'an analysis', route: '/reprocess', before: analysisIn('failed'), after: analysisIn('analyzing'),
    press: async (env) => click(env.doc.querySelector('#trPanel .tr-analyze-action')),
    control: (env) => env.doc.querySelector('#trPanel .tr-analyze-action'),
    error: '.tr-analyze-error',
    refusal: { status: 400, body: { error: 'refused', reason_code: 'invalid_request_value' } },
  },
  {
    name: 'setting damaged lines aside', route: '/set-aside-lines', before: DAMAGED, after: damagedIn([]),
    press: async (env) => click(env.doc.querySelector('[data-action="set-aside-damaged"]')),
    control: (env) => env.doc.querySelector('[data-action="set-aside-damaged"]'),
    error: '.tr-damaged-error',
    refusal: { status: 400, body: { error: 'refused', reason_code: 'invalid_request_value' } },
  },
  {
    // The journal shows nothing of these two but their own answer.
    name: 'an attachment', route: '/email/attachment', before: pictureSegment,
    press: async (env) => click(env.doc.querySelector('.tr-msg-import')),
    control: (env) => env.doc.querySelector('.tr-msg-import'),
    error: '.tr-msg-import-error',
  },
  {
    name: "a voice's name", route: '/voice/identify', before: voicedSegment,
    ready: async (env) => {
      click(env.doc.querySelector('[data-action="speaker-picker"][data-sentence-id="3"]'));
      await settle();
      click(env.doc.querySelector('.tr-speaker-popover [data-speaker-option="known"]'));
      await settle();
      await env.releasePendingSegmentGets('analyzed', voicedSegment);
    },
    press: async (env) => click(env.doc.querySelector('[data-action="voice-offer-confirm"]')),
    control: (env) => env.doc.querySelector('[data-action="voice-offer-confirm"]'),
    error: '.tr-speaker-status-error',
    refusal: { status: 409, body: { error: 'refused', reason_code: 'speaker_voice_changed' } },
  },
  {
    name: 'a language', route: '/reprocess', before: spokenIn({}),
    after: spokenIn({ cas_revision: 'v1:u1:1:aaaa', bound_language: { tag: 'de', autonym: 'Deutsch', origin: 'owner_correction', correction_revision: 1 } }),
    press: async (env) => {
      const pane = env.doc.querySelector('#tr-tabpanel-transcript');
      if (!pane.querySelector('[data-role="retarget-lang"]')) click(pane.querySelector('[data-action="open-retarget"]'));
      const select = pane.querySelector('[data-role="retarget-lang"]');
      select.value = 'de';
      select.dispatchEvent({ type: 'change', target: select });
      click(pane.querySelector('[data-action="submit-retarget"]'));
    },
    control: (env) => env.doc.querySelector('#tr-tabpanel-transcript [data-action="submit-retarget"]'),
    said: (env) => env.doc.querySelector('#tr-tabpanel-transcript [data-role="retarget-status"]')?.textContent || '',
    refusal: { status: 409, body: { error: 'refused', reason_code: 'already_analyzed' } },
  },
];

async function recordingWith(write) {
  const { held, hold } = heldReplies((url) => url.includes(write.route));
  const env = await createEnvironment(undefined, 'analyzed', false, null, {
    journalPeople: PICKER_PEOPLE, knownSpeakers: [], postResponse: hold,
  });
  env.held = held;
  env.shows = async (payload) => {
    // A read's answer can lead to the next one.
    for (let i = 0; i < 3; i += 1) await env.releasePendingSegmentGets('analyzed', payload);
  };
  env.open = async (index, payload) => {
    click(getZoomPills(env.doc)[index]);
    await env.shows(payload);
  };
  env.said = () => (write.said ? write.said(env) : env.doc.querySelector(write.error)?.textContent || '');
  await env.open(0, write.before);
  await write.ready?.(env);
  env.press = async () => {
    await write.press(env);
    await settle();
  };
  await env.press();
  assert.strictEqual(held.length, 1, `${write.name} is sent`);
  return env;
}
const idle = (control) => Boolean(control) && !control.disabled && control.getAttribute('aria-busy') !== 'true';

test('a change in a recording whose answer is lost, or an error, says what the journal shows', async () => {
  for (const write of RECORDING_WRITES) {
    for (const reply of ['unanswered', { status: 500, body: { error: 'no', reason_code: 'synthetic_failure' } }]) {
      const why = `${write.name}, ${reply.status || reply}`;
      if (write.after) {
        const made = await recordingWith(write);
        const unconfirmed = made.window.SolWrites.unsettledText('unconfirmed');
        await made.held[0].answer(reply);
        await made.shows(write.after);
        assert.ok(!made.said().includes(unconfirmed), `${why}: it was made`);
        assert.strictEqual(made.notifications.length, 0, why);
        assert.strictEqual(made.held.length, 1, why);
      }
      const unknown = await recordingWith(write);
      await unknown.held[0].answer(reply);
      await unknown.shows(write.before);
      assert.notStrictEqual(unknown.said(), '', `${why}: the owner is told`);
      assert.ok(idle(write.control(unknown) || unknown.doc.querySelector('[data-action="speaker-picker"]')), `${why}: it can be pressed again`);
      assert.strictEqual(unknown.held.length, 1, `${why}: nothing is sent again by itself`);
    }
  }
});

test('a change in a recording is sent once however often it is pressed, and a refusal is said beside it', async () => {
  for (const write of RECORDING_WRITES) {
    const env = await recordingWith(write);
    await env.press();
    assert.strictEqual(env.held.length, 1, `${write.name}: a second press waits for the first`);
    if (!write.refusal) continue;
    await env.held[0].answer(write.refusal);
    await env.shows(write.before);
    assert.notStrictEqual(env.said(), '', write.name);
    assert.ok(!env.said().includes(env.window.SolWrites.unsettledText('unconfirmed')), `${write.name}: a refusal isn't a doubt`);
    assert.strictEqual(env.notifications.length, 0, write.name);
  }
});

test('an answer that comes when another recording is open is told over it, and draws nothing there', async () => {
  for (const write of RECORDING_WRITES) {
    const env = await recordingWith(write);
    await env.open(1, { chunks: [] });
    const before = env.doc.querySelector('#trPanel').innerHTML;
    await env.held[0].answer({ status: 500, body: { error: 'no', reason_code: 'synthetic_failure' } });
    await env.shows(write.before);
    assert.strictEqual(env.doc.querySelector('#trPanel').innerHTML, before, write.name);
    assert.strictEqual(env.notifications.length, 1, `${write.name}: the owner is told all the same`);
  }
});

test('an answer that comes when its recording has been opened again is not written where nobody sees it', async () => {
  for (const write of RECORDING_WRITES) {
    const env = await recordingWith(write);
    await env.open(1, { chunks: [] });
    await env.open(0, write.before);
    assert.strictEqual(env.said(), '', write.name);
    await env.held[0].answer({ status: 500, body: { error: 'no', reason_code: 'synthetic_failure' } });
    await env.shows(write.before);
    const said = env.notifications.length + (env.said() ? 1 : 0);
    assert.strictEqual(said, 1, `${write.name}: said once, in the recording or over it`);
  }
  // Made after all: the button that is there now says so.
  const analysis = RECORDING_WRITES[1];
  const env = await recordingWith(analysis);
  await env.open(1, { chunks: [] });
  await env.open(0, analysis.before);
  await env.held[0].answer({ status: 200, body: analysisIn('analyzing') });
  assert.ok(!analysis.control(env), 'the analysis is under way');
});

test('a lock while a change waits leaves its control usable, whatever the journal said meanwhile', async () => {
  for (const write of RECORDING_WRITES) {
    for (const answered of [false, true]) {
      const env = await recordingWith(write);
      lockPage(env);
      if (answered) await env.held[0].answer({ status: 200, body: { ok: true } });
      await unlockPage(env);
      assert.ok(idle(write.control(env) || env.doc.querySelector('[data-action="speaker-picker"]')), `${write.name}: free again`);
      assert.notStrictEqual(env.said(), '', `${write.name}: not known to be saved`);
    }
  }
});

test('lines set aside in a recording that then can\'t be read again leave it as it is, and say so', async () => {
  const write = RECORDING_WRITES[2];
  const env = await recordingWith(write);
  await env.held[0].answer({ status: 200, body: { ok: true } });
  const reads = env.segmentGetRequests.length;
  env.segmentGetRequests.at(-1).resolveStatus(500, { error: 'no' });
  await settle();
  assert.ok(env.doc.querySelector('#trPanel').innerHTML.includes('a turn that stays'));
  assert.strictEqual(env.segmentGetRequests.length, reads, 'it is not opened anew');
  assert.ok(idle(write.control(env)));
  assert.ok(env.said() && !env.said().includes(env.window.JournalI18n.render('journal.window.transcripts.damaged.set.aside.failed')));
});

// Each delete: how it is asked for on the first day, and the answer that says it
// was made.
const madeSet = (record) => ({ status: 200, body: {
  done: record.body.segments.map((segment, index) => ({ segment, trash: { id: `s${index}`, erase_at: '2020-01-22T09:00:00Z' }, erased: false })),
  failed: [],
} });
const madeStretch = (record, more = {}) => ({ status: 200, body: {
  success: true, erase_at: '2020-01-22T09:00:00Z', refused: [], stretch: { id: 'st1', from: record.body.from, to: record.body.to }, ...more,
} });
const madeOne = () => ({ status: 200, body: { success: true, trash: { id: 't1', erase_at: '2020-01-22T09:00:00Z' } } });
const pickRowsAt = (env, indexes) => indexes.forEach((index) => {
  const box = pickRows(env.doc)[index].querySelector('input');
  box.checked = !box.checked;
  box.dispatchEvent({ type: 'change' });
});
const DELETES = [
  {
    name: 'one segment', made: madeOne, title: () => TRASH_COPY.receipt.moved.title, left: 2,
    ask: async (env) => {
      click(getZoomPills(env.doc)[0]);
      await env.releasePendingSegmentGets();
      click(env.doc.getElementById('trDeleteBtn'));
    },
  },
  {
    name: 'one that was picked', made: madeOne, title: () => TRASH_COPY.receipt.moved.title, left: 2,
    ask: async (env) => {
      click(env.doc.getElementById('trSelectBtn'));
      pickRowsAt(env, [0]);
      click(env.doc.getElementById('trPickDelete'));
    },
  },
  {
    name: 'a set', made: madeSet, title: () => pickFill(TRASH_COPY.setReceipt.moved.title, { n: 2 }), left: 1,
    ask: async (env) => {
      click(env.doc.getElementById('trSelectBtn'));
      pickRowsAt(env, [0, 1]);
      click(env.doc.getElementById('trPickDelete'));
    },
  },
  {
    name: 'a stretch', made: madeStretch,
    title: (env) => stretchTitle(env, 'move'),
    ask: async (env) => {
      click(env.doc.getElementById('trStretchBtn'));
      await settle();
    },
  },
];
// What a stretch's receipt is headed by, whatever its bounds are written as.
function stretchTitle(env, act) {
  const [before, after] = env.window.JournalI18n.render(`journal.window.transcripts.stretch.receipt.${act}.range`, [['date_range', '@']]).split('@');
  return { startsWith: before, endsWith: after };
}
function assertTitle(notice, title, why) {
  assert.ok(notice, why);
  if (typeof title === 'string') assert.strictEqual(notice.title, title, why);
  else assert.ok(notice.title.startsWith(title.startsWith) && notice.title.endsWith(title.endsWith), `${why}: ${notice.title}`);
}

// Another view opens: the reads of this one end, and what it holds goes.
function leaveView(env) {
  env.window.beginViewGeneration();
  env.window.SolViews.dispose();
}

async function deletePage(options = {}) {
  const { held, hold } = heldReplies((url) => /delete$|\/api\/segment\//.test(url));
  const env = await createEnvironment(undefined, 'analyzed', false, options.segments || null, {
    dayAnswer: otherDayAnswer,
    stretchButton: true,
    ...options,
    deleteResponse: hold,
    postResponse: (record) => {
      if (record.url.endsWith('/stretch/preview')) {
        return { status: 200, body: { ...record.body, empty: false, kinds: ['audio'], left_out: [], imports: [] } };
      }
      return options.postResponse && !/delete$/.test(record.url) ? options.postResponse(record) : hold(record);
    },
  });
  env.held = held;
  env.ask = async (kind, erase = false) => {
    await kind.ask(env);
    await pressDialog(env, erase);
    await settle();
  };
  return env;
}

test('a delete answered after a day step is told, and leaves the new day, its picks and focus alone', async () => {
  for (const kind of DELETES) {
    for (const picking of [false, true]) {
      const env = await deletePage();
      const $ = (id) => env.doc.getElementById(id);
      await env.ask(kind);
      assert.strictEqual(env.held.length, 1, kind.name);
      await stepDay(env, '20200116');
      await settle();
      if (picking) {
        click($('trSelectBtn'));
        pickRowsAt(env, [0]);
      } else {
        click(getZoomPills(env.doc)[0]);
        await env.releasePendingSegmentGets();
      }
      const focus = env.doc.getElementById('trSegmentPicker');
      focus.focus();
      const page = () => ({
        address: env.window.location.href, entries: env.history.length, pills: pillKeys(env.doc),
        open: isDeleteBtnVisible(env.doc), picking: $('trContent').classList.contains('tr-picking'),
        picked: pickRows(env.doc).map((row) => row.querySelector('input').checked),
        notes: env.doc.querySelectorAll('#trPickList .tr-pick-note').length,
      });
      const before = page();
      const told = env.notifications.length;
      await env.held[0].answer(kind.made(env.held[0].record));
      const why = `${kind.name}, ${picking ? 'picking' : 'reading'} on the new day`;
      assert.deepStrictEqual(page(), before, why);
      assert.ok(env.doc.activeElement === focus, why);
      assert.strictEqual(env.notifications.length, told + 1, why);
      assertTitle(env.notifications.at(-1), kind.title(env), why);
    }
  }
});

test('a delete answered after the view has gone is told, and leaves the next view\'s address alone', async () => {
  for (const kind of DELETES) {
    const env = await deletePage();
    await env.ask(kind);
    leaveView(env);
    env.history.pushState({}, '', '/app/search/?q=ferry');
    const entries = env.history.length;
    const pills = pillKeys(env.doc);
    await env.held[0].answer(kind.made(env.held[0].record));
    assert.strictEqual(env.window.location.pathname + env.window.location.search, '/app/search/?q=ferry', kind.name);
    assert.strictEqual(env.history.length, entries, kind.name);
    assert.deepStrictEqual(pillKeys(env.doc), pills, kind.name);
    assertTitle(env.notifications.at(-1), kind.title(env), kind.name);
  }
});

test('a segment\'s own page is asked about its delete after the view has gone too', async () => {
  const env = await deletePage();
  await env.ask(DELETES[0]);
  await env.held[0].answer('unanswered');
  const read = env.segmentGetRequests.at(-1);
  leaveView(env);
  await settle();
  assert.strictEqual(read.aborted, false);
  read.resolve('analyzed', { trash: { id: 't1', erase_at: '2020-01-22T09:00:00Z' } });
  await settle();
  assertReceipt(env.notifications.at(-1), 'moved', { settled: true, date: '20200122', buttons: [TRASH_COPY.buttons.recover, TRASH_COPY.buttons.openTrash] });
});

test('what is picked or opened while a delete waits stays when it is answered', async () => {
  for (const failed of [false, true]) {
    const env = await deletePage({ segments: SEVEN });
    const $ = (id) => env.doc.getElementById(id);
    await env.ask(DELETES[2]);
    pickRowsAt(env, [4]);
    $('trSegmentPicker').focus();
    const [first, second] = env.held[0].record.body.segments;
    await env.held[0].answer(failed
      ? { status: 200, body: { done: [{ segment: first, trash: { id: 's0', erase_at: '2020-01-22T09:00:00Z' } }], failed: [{ segment: second, key: 'busy' }] } }
      : madeSet(env.held[0].record));
    const chosen = pickRows(env.doc).map((row) => row.querySelector('input').checked);
    assert.deepStrictEqual(chosen, failed ? [true, false, false, true, false, false] : [false, false, true, false, false]);
    assert.strictEqual(env.doc.querySelectorAll('#trPickList .tr-pick-note').length, failed ? 1 : 0);
    assert.ok($('trContent').classList.contains('tr-picking'));
    assert.ok(env.doc.activeElement === $('trSegmentPicker'));
  }

  const env = await deletePage({ locationSegments: [{ key: '090000_60', stream: 'phone', start: '09:00' }, { key: '100000_60', stream: 'phone', start: '10:00' }] });
  click(env.doc.querySelector('.tr-location-toggle'));
  click(env.doc.querySelectorAll('.tr-location-row')[0]);
  await env.releasePendingSegmentGets();
  click(env.doc.getElementById('trDeleteBtn'));
  await pressDialog(env);
  await settle();
  click(getZoomPills(env.doc)[0]);
  await env.releasePendingSegmentGets();
  const address = env.window.location.href;
  await env.held[0].answer(madeOne());
  assert.strictEqual(isDeleteBtnVisible(env.doc), true, 'the recording opened since stays open');
  assert.strictEqual(env.window.location.href, address);
});

test('two sets, and two stretches, that wait at once each get their own answer, and the same one is sent once', async () => {
  const env = await deletePage({ segments: SEVEN });
  await env.ask(DELETES[2]);
  pickRowsAt(env, [0, 1, 2, 3]);
  click(env.doc.getElementById('trPickDelete'));
  await pressDialog(env);
  await settle();
  assert.strictEqual(env.held.length, 2);
  const told = env.notifications.length;
  await env.held[0].answer(madeSet(env.held[0].record));
  await env.held[1].answer(madeSet(env.held[1].record));
  assert.strictEqual(env.notifications.length, told + 2);
  assert.strictEqual(getZoomPills(env.doc).length, 3);

  const days = await deletePage();
  await days.ask(DELETES[3]);
  await days.ask(DELETES[3]);
  assert.strictEqual(days.held.length, 1, 'the same stretch is one act');
  await stepDay(days, '20200116');
  await settle();
  await days.ask(DELETES[3]);
  assert.strictEqual(days.held.length, 2);
  const before = days.notifications.length;
  await days.held[0].answer(madeStretch(days.held[0].record));
  await days.held[1].answer(madeStretch(days.held[1].record));
  assert.ok(days.notifications.length >= before + 2);
  const headed = new Set(days.notifications.map((notice) => notice.title));
  assert.strictEqual(headed.size, 2, 'each names its own time');

  // Pressed twice: one act, for the others too.
  for (const kind of DELETES.slice(0, 3)) {
    const twice = await deletePage();
    await twice.ask(kind);
    if (kind === DELETES[0]) click(twice.doc.getElementById('trDeleteBtn'));
    else click(twice.doc.getElementById('trPickDelete'));
    await pressDialog(twice);
    await settle();
    assert.strictEqual(twice.held.length, 1, kind.name);
    await twice.held[0].answer(kind === DELETES[2] ? madeSet(twice.held[0].record) : madeOne());
    assert.strictEqual(twice.notifications.length, 1, `${kind.name}: told once`);
  }
});

test('a day drawn from an address with no filter shows everything, whatever the day before showed', async () => {
  const env = await conversationEnvironment();
  const shown = () => env.doc.querySelector('.tr-show [aria-current="page"]').dataset.show;
  env.doc.querySelector('.tr-show [data-show="messages"]').dispatchEvent({ type: 'click', preventDefault() {} });
  assert.strictEqual(shown(), 'messages');
  await stepDay(env, '20200116');
  await settle();
  assert.strictEqual(new URLSearchParams(env.window.location.search).get('show'), null);
  assert.strictEqual(shown(), 'everything');
});

test('receipt: every answer to a set and to a stretch has its own card', async () => {
  const R = TRASH_COPY.setReceipt;
  const error = { status: 500, body: { reason_code: 'synthetic_failure' } };
  for (const [erase, reply, kind] of [
    [false, 'unanswered', 'noAnswerMove'], [false, error, 'noAnswerMove'],
    [true, 'unanswered', 'noAnswerErase'], [true, error, 'noAnswerErase'],
    [false, { status: 400, body: { reason_code: 'invalid_request_value' } }, 'moveRefused'],
    [true, { status: 400, body: { reason_code: 'invalid_request_value' } }, 'eraseRefused'],
  ]) {
    for (const which of [DELETES[2], DELETES[3]]) {
      const env = await deletePage();
      await env.ask(which, erase);
      await env.held[0].answer(reply);
      const why = `${which.name}: ${kind}`;
      assert.strictEqual(env.notifications.length, 1, why);
      assert.strictEqual(env.notifications[0].autoDismiss, undefined, why);
      assert.strictEqual(getZoomPills(env.doc).length, 3, why);
      const card = which === DELETES[3] ? TRASH_COPY.receipt[kind] : R[kind] || R[erase ? 'noneErased' : 'noneMoved'];
      assert.strictEqual(env.notifications[0].title, card.title, why);
      assert.strictEqual(env.held.length, 1, `${why}: sent once`);
    }
  }
  const render = (env, key) => env.window.JournalI18n.render(key);
  for (const [erase, reply, check] of [
    [false, (record) => madeStretch(record, { refused: [{ key: 'busy' }] }), (env, notice) => {
      assertTitle(notice, stretchTitle(env, 'move'), 'part moved');
      assert.strictEqual(notice.message, render(env, 'journal.window.transcripts.stretch.copy.message.some.of.it.couldn.t.be'));
    }],
    [true, (record) => madeStretch(record, { erased: true }), (env, notice) => assertTitle(notice, stretchTitle(env, 'erase'), 'erased')],
    // `erased` is about what could be moved: with some or all of it refused, the rest is still there.
    [true, (record) => madeStretch(record, { erased: true, moved: 2, refused: [{ reason: 'other' }] }), (env, notice) => {
      assertTitle(notice, stretchTitle(env, 'erase'), 'part erased');
      assert.strictEqual(notice.message, render(env, 'journal.window.transcripts.stretch.copy.message.some.of.it.couldn.t.be'));
      assert.ok(!notice.autoDismiss);
    }],
    [true, (record) => madeStretch(record, { erased: true, moved: 0, refused: [{ reason: 'other' }, { reason: 'other' }] }), (env, notice) => {
      assert.strictEqual(notice.title, render(env, 'journal.window.transcripts.stretch.copy.title.nothing.was.moved'));
      assert.strictEqual(notice.message, TRASH_COPY.receipt.eraseRefused.message);
    }],
    [false, (record) => madeStretch(record, { moved: 0, refused: [{ reason: 'other' }] }), (_env, notice) => {
      assert.strictEqual(notice.title, TRASH_COPY.receipt.moveRefused.title);
      assert.strictEqual(notice.message, TRASH_COPY.receipt.moveRefused.message);
    }],
    [true, (record) => madeStretch(record, { erased: false }), (_env, notice) => assert.strictEqual(notice.title, TRASH_COPY.receipt.eraseFailed.title)],
    [false, () => ({ status: 409, body: { reason_code: 'stretch_empty' } }), (env, notice) => (
      assert.strictEqual(notice.title, render(env, 'journal.window.transcripts.stretch.copy.title.nothing.was.moved')))],
  ]) {
    const env = await deletePage();
    await env.ask(DELETES[3], erase);
    await env.held[0].answer(reply(env.held[0].record));
    assert.strictEqual(env.notifications.length, 1);
    check(env, env.notifications[0]);
  }
});

test('a recover answered with "not in the trash" says it is back when the day lists it', async () => {
  const away = new Set();
  const notThere = (record) => ({ status: 200, body: { done: [], failed: record.body.ids.map((id) => ({ id, reason: 'synthetic reason' })) } });
  // A set of which one had come back before.
  const env = await deletePage({ dayAnswer: dayWithout(away), postResponse: (record) => ({ status: 200, body: {
    done: [record.body.ids[0]], failed: [{ id: record.body.ids[1], reason: 'synthetic reason' }],
  } }) });
  await env.ask(DELETES[2]);
  await env.held[0].answer(madeSet(env.held[0].record));
  const receipt = env.notifications.at(-1);
  await receiptButton(receipt, TRASH_COPY.buttons.recover).onClick();
  assert.strictEqual(env.notifications.at(-1).title, pickFill(TRASH_COPY.setReceipt.recovered.title, { n: 2 }));
  assert.strictEqual(getZoomPills(env.doc).length, 3);

  // From another view, where only the receipt is left.
  for (const back of [true, false]) {
    const gone = await deletePage({ dayAnswer: dayWithout(back ? new Set() : new Set([FIRST])), segments: [
      { key: '114500_300', stream: 'room', start: '11:45', end: '11:50', types: ['audio'], data_state: { audio: 'analyzed' } },
      { key: '115500_300', stream: 'room', start: '11:55', end: '12:00', types: ['audio'], data_state: { audio: 'analyzed' } },
    ].slice(back ? 0 : 1), postResponse: notThere });
    await gone.ask(DELETES[0]);
    await gone.held[0].answer(madeOne());
    if (!back) gone.window.apiJson = ((read) => (url, options) => (String(url).includes('/api/day/') ? Promise.resolve({ segments: [] }) : read(url, options)))(gone.window.apiJson);
    leaveView(gone);
    await receiptButton(gone.notifications.at(-1), TRASH_COPY.buttons.recover).onClick();
    assert.strictEqual(gone.notifications.at(-1).title, TRASH_COPY.receipt[back ? 'recovered' : 'recoverFailed'].title);
  }
});

test('a stretch the trash no longer has is not said to be still there', async () => {
  for (const listed of [true, false]) {
    const env = await deletePage({ postResponse: (record) => ({ status: 200, body: { done: [], failed: record.body.ids.map((id) => ({ id, reason: 'synthetic reason' })) } }) });
    await env.ask(DELETES[3]);
    await env.held[0].answer(madeStretch(env.held[0].record));
    const read = env.window.apiJson;
    env.window.apiJson = (url, options) => (url === '/app/settings/api/trash'
      ? Promise.resolve({ items: listed ? [{ id: 'st1' }] : [], stopped: [] }) : read(url, options));
    await receiptButton(env.notifications.at(-1), TRASH_COPY.buttons.recover).onClick();
    const notice = env.notifications.at(-1);
    const still = TRASH_COPY.receipt.recoverFailed;
    if (listed) assert.strictEqual(notice.message, still.message);
    else assert.strictEqual(notice.message, TRASH_COPY.receipt.noAnswerRecover.message);
  }
});

test('a delete or a recover the journal answered behind a lock is told once, at the unlock, as not known', async () => {
  for (const [kind, answered] of DELETES.flatMap((one) => [[one, false], [one, true]])) {
    const env = await deletePage();
    await env.ask(kind);
    lockPage(env);
    if (answered) await env.held[0].answer(madeOne());
    assert.strictEqual(env.notifications.length, 0, 'nothing is told behind the lock');
    await unlockPage(env);
    assert.strictEqual(env.notifications.length, 1, `${kind.name}: told once`);
    assert.ok(!env.notifications[0].buttons?.length, `${kind.name}: nothing to recover yet`);
    assert.strictEqual(getZoomPills(env.doc).length, 3, kind.name);
    await env.ask(kind);
    assert.strictEqual(env.doc.getElementById('trDeleteSegmentModal').style.display, 'none', `${kind.name}: it can be asked for again`);
  }

  // The answer can say that nothing came back.
  const away = new Set();
  let answer;
  const env = await deletePage({ dayAnswer: dayWithout(away), postResponse: () => new Promise((resolve) => { answer = resolve; }) });
  await env.ask(DELETES[0]);
  await env.held[0].answer(madeOne());
  away.add(FIRST);
  const pressed = receiptButton(env.notifications.at(-1), TRASH_COPY.buttons.recover).onClick();
  await settle();
  lockPage(env);
  answer({ status: 200, body: { done: [], failed: [{ id: 't1', reason: 'synthetic reason' }] } });
  await settle();
  await unlockPage(env);
  await pressed;
  assertReceipt(env.notifications.at(-1), 'noAnswerRecover', { settled: false });
  assert.strictEqual(getZoomPills(env.doc).length, 2);
});

// ----- What an entry opens on -----
const MEMORIES = 'https://journal.example/app/memories/20200115';
const tabNames = (doc) => doc.querySelectorAll('#trTabs .tr-tab').map((tab) => tab.dataset.tab);

const PHOTO_SEGMENT = {
  key: '114500_0', stream: 'camera', start: '11:45', end: '11:45', timing: 'moment', start_sec: 42300, end_sec: 42300,
  types: ['image'], data_state: { image: 'analyzed' },
  visual: { kind: 'photo', thumb_url: '/app/transcripts/api/browser/thumb/20200115/camera/114500_0/a.jpg' },
};
const PHOTO_PAYLOAD = {
  data_state: { image: 'analyzed' },
  md_files: { notes: 'a pier at dusk', blank: '  \n' },
  image_files: { 'a.jpg': '/app/transcripts/api/media/a.jpg' },
  chunks: [{ type: 'image', time: '11:45:00', markdown: 'a pier', source_ref: { raw: 'a.jpg' }, photo: { description: 'a pier', description_state: 'described' } }],
};

test('a photo opens on its photos from the list and from the strip', async () => {
  for (const tile of ['.tr-b-row', '.tr-b-thumb']) {
    const env = await createEnvironment(MEMORIES + '?view=list&from=660', 'analyzed', false, [PHOTO_SEGMENT]);
    env.doc.querySelector('#trBrowse ' + tile).dispatchEvent({ type: 'click' });
    await env.releasePendingSegmentGets('analyzed', PHOTO_PAYLOAD);
    assert.strictEqual(getActiveTab(env.doc), 'image', tile);
    assert.ok(env.doc.querySelector('#tr-tabpanel-image .tr-entry-photo'), tile);
    assert.deepStrictEqual(tabNames(env.doc), ['image', 'md-notes'], 'only what the photo has');
    // The same address again finds the entry open, and doesn't read it twice.
    const reads = env.segmentGetRequests.length;
    env.window.location.hash = '#114500_0';
    await env.flushHashchanges();
    assert.strictEqual(env.segmentGetRequests.length, reads, tile);
    assert.strictEqual(getActiveTab(env.doc), 'image');
  }
});

test("the tabs of what the journal wrote are in the reader's language", async () => {
  const env = await createEnvironment(MEMORIES + '?view=list&from=660', 'analyzed', false, [PHOTO_SEGMENT]);
  const { JournalI18n } = env.window;
  env.window.JournalI18n = { ...JournalI18n, render: (...args) => `translated ${JournalI18n.render(...args)}` };
  env.doc.querySelector('#trBrowse .tr-b-row').dispatchEvent({ type: 'click' });
  const wrote = Object.fromEntries(['activity', 'documents', 'notes', 'objects', 'screen_text', 'sense', 'topics'].map((stem) => [stem, 'words']));
  await env.releasePendingSegmentGets('analyzed', { ...PHOTO_PAYLOAD, md_files: wrote });
  const labels = env.doc.querySelectorAll('#trTabs .tr-tab').filter((tab) => tab.dataset.tab.startsWith('md-')).map((tab) => tab.textContent);
  assert.deepStrictEqual(labels, ['translated activity', 'translated documents', 'notes', 'translated objects',
    'translated screen text', 'translated segment analysis', 'translated topics'], 'only one the page has no name for keeps its own');
});

test('after a back, no small picture is asked for before the journal has said who it is', async () => {
  const asks = [];
  const env = await createEnvironment(MEMORIES + '?view=list&from=660', 'analyzed', false, [PHOTO_SEGMENT],
    { visibleTiles: 'later', sameJournal: () => new Promise((done) => { asks.push(done); }) });
  await new Promise((done) => setTimeout(done, 10));
  const pictures = () => env.doc.querySelectorAll('#trBrowse .tr-b-photo');
  const asked = () => pictures().filter((picture) => picture.src).length;
  assert.ok(asked() > 0, 'control: a day the owner opens shows them at once');
  env.doc.querySelector('#trBrowse .tr-b-row').dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', PHOTO_PAYLOAD);
  env.history.back();
  await env.flushHashchanges();
  await new Promise((done) => setTimeout(done, 10));
  assert.strictEqual(asks.length, 1);
  assert.ok(pictures().length > 0);
  assert.strictEqual(asked(), 0);
  asks[0](true);
  await new Promise((done) => setTimeout(done, 10));
  assert.strictEqual(asked(), pictures().length);
});

test('a tab shows when it holds something, is still arriving or failed, and an entry always has one', async () => {
  const speech = { type: 'audio', time: '11:45:00', timestamp: 0, text: 'hello' };
  const screen = { type: 'screen', time: '11:45:00', timestamp: 0, markdown: 'a window' };
  for (const [payload, tabs] of [
    [{ data_state: { audio: 'analyzed', screen: 'analyzed' }, chunks: [screen] }, ['transcript', 'screen']],
    [{ data_state: { audio: 'empty', screen: 'analyzed' }, chunks: [screen] }, ['transcript', 'screen']],
    [{ data_state: { audio: 'analyzing', screen: 'failed' }, chunks: [] }, ['transcript', 'audio', 'screen']],
    [{ data_state: { audio: 'pending', screen: 'analyzed' }, chunks: [screen] }, ['transcript', 'audio', 'screen']],
    [{ data_state: { audio: 'analyzed', image: 'failed_final' }, chunks: [speech] }, ['transcript', 'audio', 'image']],
    [{ data_state: { audio: 'analyzed' }, chunks: [], audio_file: '/a.wav' }, ['transcript', 'audio']],
    [{ data_state: { audio: 'analyzed', screen: 'analyzed' }, chunks: [] }, ['transcript']],
  ]) {
    const env = await createEnvironment();
    getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
    await env.releasePendingSegmentGets('analyzed', payload);
    assert.deepStrictEqual(tabNames(env.doc), tabs, JSON.stringify(payload));
    assert.strictEqual(getActiveTab(env.doc), tabs[0]);
    assert.ok(env.doc.getElementById('trTabs').classList.contains('visible'));
  }
});

// ----- A terminal entry -----
function terminalChunk(time, content, { about = '**Category:** tmux\n\nSession north, window build', after = '' } = {}) {
  const saved = { session: 'north', window: { id: '@1', index: 0, name: 'build' }, windows: [{ id: '@1' }],
    panes: [].concat(content).map((text, index) => ({ id: '%' + index, index, content: text })) };
  return {
    type: 'screen', time, timestamp: 0, basic: false,
    markdown: `### ${time}\n\n${about}\n\n**Tmux:**\n\n\`\`\`json\n${JSON.stringify(saved, null, 2)}\n\`\`\`\n${after}`,
    source_ref: { frame_id: 1, filename: 'tmux_north_screen.jsonl', analysis: { primary: 'tmux' } },
  };
}

async function openTerminal(chunks) {
  const env = await createEnvironment(undefined, 'analyzed', false,
    [{ key: '114500_300', stream: 'north', start: '11:45', end: '11:50', types: ['screen'], data_state: { screen: 'analyzed' } }]);
  getZoomPills(env.doc)[0].dispatchEvent({ type: 'click' });
  await env.releasePendingSegmentGets('analyzed', { data_state: { screen: 'analyzed' }, chunks });
  return { env, pane: env.doc.querySelector('#tr-tabpanel-transcript') };
}

test('a terminal entry opens on its text, with how it was recorded in one closed fold at the end', async () => {
  const { pane } = await openTerminal([
    terminalChunk('11:45:01', ['\u001b[1;32m$ make kites\u001b[0m\r\n\u001b]0;north\u0007```json\n\n', '  \n\n']),
    terminalChunk('11:46:02', '\u001b[2J\n'),
    terminalChunk('11:47:03', '9 kites made', { after: '\npart of this is missing' }),
  ]);
  const texts = pane.querySelectorAll('.tr-entry');
  assert.strictEqual(texts.length, 2, 'a moment with no text takes no row');
  assert.deepStrictEqual(texts[0].querySelectorAll('pre').map((pre) => pre.textContent), ['$ make kites\n```json']);
  assert.deepStrictEqual(texts[1].querySelectorAll('pre').map((pre) => pre.textContent), ['9 kites made']);
  const [shown, details] = pane.innerHTML.split('<details');
  assert.ok(shown.includes('part of this is missing'), 'a note about the saved text stays with it');
  assert.ok(!shown.includes('Category') && !shown.includes('Session north'), shown);

  const folds = pane.querySelectorAll('details');
  assert.strictEqual(folds.length, 1, 'one fold for the whole entry');
  assert.ok(!folds[0].hasAttribute('open'));
  assert.ok(details.includes('Session north, window build'));
  assert.strictEqual(folds[0].querySelectorAll('pre').length, 3, 'every moment keeps its raw data');
  assert.strictEqual(pane.innerHTML.split('Session north, window build').length, 2, 'what each moment repeats is said once');
  assert.strictEqual(pane.querySelector('.tr-terminal-empty'), null);
});

test('a terminal entry with no text says so and keeps its fold', async () => {
  const { env, pane } = await openTerminal([terminalChunk('11:45:01', ['', '\u001b[K'])]);
  assert.strictEqual(pane.querySelectorAll('.tr-entry').length, 0);
  assert.strictEqual(pane.querySelector('.tr-terminal-empty').textContent,
    env.window.JournalI18n.render('journal.window.transcripts.terminal.empty'));
  assert.strictEqual(pane.querySelectorAll('details').length, 1);
});

// ----- The reader's own clock -----
// The space before AM and PM is a narrow one in some browsers' locale data.
const plainSpaces = (text) => String(text).replace(/[\u00a0\u202f]/g, ' ');

test('both views say times on the reader\'s clock, and keep 24-hour ones in addresses and fields', async () => {
  const seg = { key: '191500_300', stream: 'room', start: '19:15', end: '19:20', timing: 'span', start_sec: 69300, end_sec: 69600,
    types: ['audio'], data_state: { audio: 'analyzed' } };
  const payload = { chunks: [
    { type: 'audio', time: '19:15:04', timestamp: 0, text: 'first' },
    { type: 'audio', time: '19:16:05', timestamp: 61000, text: 'second' },
  ] };
  for (const [formatLocale, said] of [
    ['en-US', { row: '7:15 PM', span: '7:00–8:00 PM', tile: '7:00 PM', entry: '7:16:05 PM', ticks: ['12a', '4a', '8a', '12p', '4p', '8p', '12a'], rail: '7p', range: '7:15–7:20 PM' }],
    ['en-GB', { row: '19:15', span: '19:00–20:00', tile: '19:00', entry: '19:16:05', ticks: ['00', '04', '08', '12', '16', '20', '24'], rail: '19:00', range: '19:15–19:20' }],
  ]) {
    const options = { formatLocale, journalFormat: seededJournalFormat({ room: 'room' }, {}, formatLocale) };
    const env = await createEnvironment(MEMORIES + '?view=list&from=1140&minute=1150', 'analyzed', false, [seg], options);
    const text = (selector) => plainSpaces(env.doc.querySelector(selector).textContent);
    assert.strictEqual(text('.tr-b-row time'), said.row);
    // The label shares its button with an icon, which hides it from textContent here.
    assert.ok(plainSpaces(env.doc.querySelector('.tr-b-time')._textContent).startsWith(said.span));
    assert.deepStrictEqual(env.doc.querySelectorAll('.tr-b-coverage .tr-b-bar span').map((tick) => tick.textContent), said.ticks);
    assert.strictEqual(plainSpaces(env.doc.querySelector('.tr-b-slider').getAttribute('aria-valuetext')).slice(-5), said.row.replace('15', '10').slice(-5));
    env.doc.querySelector('.tr-b-time').dispatchEvent({ type: 'click' });
    assert.strictEqual(env.doc.getElementById('trBrowseTime').value, '19:10', 'the time field takes a 24-hour value');
    env.doc.querySelectorAll('.tr-b-views button')[2].dispatchEvent({ type: 'click' });
    assert.strictEqual(plainSpaces(env.doc.querySelectorAll('#trBrowse .tr-b-hour')[19].querySelector('time').textContent), said.tile);

    // A link names a moment in 24-hour digits, whatever the entry shows.
    const linked = await createEnvironment(MEMORIES + '?view=list&from=1140&stream=room#191500_300/transcript/191605', 'analyzed', false, [seg], options);
    await linked.releasePendingSegmentGets('analyzed', payload);
    const entries = linked.doc.querySelectorAll('#tr-tabpanel-transcript .tr-entry-audio');
    assert.strictEqual(plainSpaces(entries[1].querySelector('.tr-entry-time').textContent), said.entry);
    assert.strictEqual(entries[1].querySelector('.tr-entry-time').getAttribute('data-clock'), '19:16:05');
    assert.ok(plainSpaces(entries[1].getAttribute('aria-label')).includes(said.entry));
    assert.ok(entries[1].classList.contains('tr-entry-active'));
    assert.ok(!entries[0].classList.contains('tr-entry-active'));
    assert.ok(linked.window.location.hash.startsWith('#191500_300/transcript/191605'), linked.window.location.hash);

    const classic = await createEnvironment(undefined, 'analyzed', false, [seg], options);
    const rail = classic.doc.getElementById('trLabels').children.map((label) => label.textContent);
    assert.ok(rail.includes(said.rail), rail.join());
    const picker = classic.doc.getElementById('trSegmentPicker');
    picker.value = picker.querySelectorAll('option').find((option) => option.value.includes(seg.key)).value;
    picker.dispatchEvent({ type: 'change' });
    const pill = getZoomPills(classic.doc)[0];
    assert.ok(plainSpaces(pill.getAttribute('aria-label')).includes(said.range), pill.getAttribute('aria-label'));
    assert.ok(plainSpaces(pill.title).includes(said.range), pill.title);
    assert.ok(classic.window.location.hash.startsWith('#191500_300'));
  }
});

// ----- Sources, hours and places in memories -----
const spanAt = (stream, hhmm, minutes, extra = {}) => {
  const start = Number(hhmm.slice(0, 2)) * 60 + Number(hhmm.slice(2));
  const clock = (m) => `${String(Math.floor(m / 60)).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}`;
  return { stream, key: `${hhmm}00_${minutes * 60}`, start: clock(start), end: clock(start + minutes), timing: 'span',
    start_sec: start * 60, end_sec: (start + minutes) * 60, types: ['audio'], ...extra };
};
const likeAt = (id, hhmm, account_handle) => spanAt('import.bluesky.' + id, hhmm, 1,
  { types: ['markdown'], social_item: { item_kind: 'like', ...(account_handle ? { account_handle } : {}) } });
const pickedSource = (env, index) => {
  env.doc.querySelector('#trBrowse .tr-b-sources').dispatchEvent({ type: 'click' });
  env.doc.querySelectorAll('.tr-b-dialog .tr-b-option')[index].dispatchEvent({ type: 'click' });
};
const choices = (env) => {
  env.doc.querySelector('#trBrowse .tr-b-sources').dispatchEvent({ type: 'click' });
  return env.doc.querySelectorAll('.tr-b-dialog .tr-b-option')
    .map((option) => [option.querySelector('.tr-b-name').textContent, option.querySelector('.tr-b-count').textContent]);
};

test('picking a source goes to its entry nearest the time in view', async () => {
  const segments = [spanAt('desk', '1105', 5), spanAt('room', '0310', 5), spanAt('room', '0930', 5), spanAt('room', '1610', 5)];
  const env = await createEnvironment(MEMORIES + '?view=list&from=660&minute=665', 'analyzed', false, segments);
  const at = () => new URL(env.window.location.href).searchParams;
  pickedSource(env, 1);
  assert.strictEqual(at().get('source'), 'room');
  assert.strictEqual(at().get('minute'), '570');
  assert.deepStrictEqual(env.doc.querySelectorAll('#trBrowse .tr-b-scroll .tr-b-row').map((row) => JSON.parse(row.dataset.row)), [[ 'room', '093000_300' ]]);
  // One already in view keeps the view where it was.
  pickedSource(env, 0);
  const before = at().get('minute');
  pickedSource(env, 1);
  assert.strictEqual(at().get('minute'), before);
});

test('a source with nothing on the day says so', async () => {
  const render = (env, id) => env.window.JournalI18n.render('journal.window.transcripts.browse.' + id);
  for (const view of ['list', 'hours']) {
    const env = await createEnvironment(MEMORIES + `?view=${view}&from=660&source=phone`, 'analyzed', false, [spanAt('desk', '1105', 5)]);
    assert.ok(env.doc.querySelector('.tr-b-blank').textContent.includes(render(env, 'absent')), view);
    env.doc.querySelectorAll('.tr-b-blank button').at(-1).dispatchEvent({ type: 'click' });
    assert.strictEqual(env.doc.querySelector('.tr-b-blank'), null, view);
  }
});

test('sources with one label are told apart by account, and are one source without it', async () => {
  const journalFormat = seededJournalFormat({ desk: 'desk' }, {});
  const env = await createEnvironment(MEMORIES + '?view=list&from=540', 'analyzed', false,
    [likeAt('aaa', '0905', 'kite.example'), likeAt('bbb', '0915', 'boat.example'), likeAt('ccc', '1405', 'kite.example')], { journalFormat });
  const listed = choices(env);
  assert.strictEqual(listed.length, 3, 'all, and one for each account');
  assert.ok(listed[1][0].includes('kite.example') && listed[1][1] === '2', listed.join(';'));
  assert.ok(listed[2][0].includes('boat.example') && listed[2][1] === '1', listed.join(';'));
  pickedSource(env, 2);
  assert.strictEqual(env.doc.querySelectorAll('#trBrowse .tr-b-scroll .tr-b-row').length, 1);
  assert.strictEqual(env.doc.querySelector('.tr-b-week'), null, 'the week is compared one stream at a time');

  const unnamed = await createEnvironment(MEMORIES + '?view=list&from=540&source=import.bluesky.bbb', 'analyzed', false,
    [likeAt('aaa', '0905'), likeAt('bbb', '0915')], { journalFormat });
  assert.strictEqual(unnamed.doc.querySelectorAll('#trBrowse .tr-b-scroll .tr-b-row').length, 2, 'an address naming one of them shows the source');
  assert.deepStrictEqual(choices(unnamed).map((choice) => choice[1]), ['2', '2']);

  const alone = await createEnvironment(MEMORIES + '?view=list&from=540', 'analyzed', false,
    [likeAt('aaa', '0905', 'kite.example')], { journalFormat });
  assert.ok(!choices(alone)[1][0].includes('kite.example'), 'an account is named only to tell it apart');

  const devices = await createEnvironment(MEMORIES + '?view=list&from=540', 'analyzed', false,
    [spanAt('phone-a', '0905', 5), spanAt('phone-b', '0915', 5)], { journalFormat: seededJournalFormat({ 'phone-a': 'phone', 'phone-b': 'phone' }, {}) });
  assert.deepStrictEqual(choices(devices).map((choice) => choice[1]), ['2', '2']);
  pickedSource(devices, 1);
  assert.strictEqual(devices.doc.querySelectorAll('#trBrowse .tr-b-scroll .tr-b-row').length, 2);
});

test('an entry counts once, in the hour it starts, and shows in every hour it runs into', async () => {
  // The last one began the day before, so it starts here at midnight.
  const segments = [spanAt('desk', '0950', 135), spanAt('desk', '1010', 5), spanAt('room', '1105', 5), spanAt('room', '0000', 70)];
  const env = await createEnvironment(MEMORIES + '?view=hours&from=660', 'analyzed', false, segments);
  const tiles = env.doc.querySelectorAll('#trBrowse .tr-b-hour');
  const counts = tiles.map((tile) => Number(tile.querySelector('.tr-b-count').textContent));
  assert.strictEqual(counts.reduce((sum, count) => sum + count, 0), segments.length);
  assert.deepStrictEqual([counts[0], counts[1], counts[9], counts[10], counts[11]], [1, 0, 1, 1, 1]);
  assert.strictEqual(env.doc.querySelector('.tr-b-sources .tr-b-count').textContent,
    env.window.JournalI18n.render('journal.window.transcripts.browse.entries.count', [['quantity', 4], ['count', '4']]));
  tiles[11].dispatchEvent({ type: 'click' });
  assert.strictEqual(env.doc.querySelectorAll('#trBrowse .tr-b-scroll .tr-b-row').length, 2, 'the one still running shows here too');
});

test('a location entry has its place before its hour is opened, and only its kind when it has no name', async () => {
  const at = (hhmm, place) => ({ ...spanAt('phone', hhmm, 0), timing: 'moment', types: [], location_only: true, location_readings: 2, ...(place ? { place } : {}) });
  const env = await createEnvironment(MEMORIES + '?view=hours&from=540', 'analyzed', false, [at('0905', 'North Pier'), at('1005')]);
  const location = env.window.JournalI18n.render('journal.window.transcripts.kind.location');
  const hint = (hour) => env.doc.querySelectorAll('#trBrowse .tr-b-hour')[hour].querySelector('.tr-b-hint').textContent;
  assert.strictEqual(hint(9), 'North Pier');
  assert.strictEqual(hint(10), location);
  const words = (hour) => {
    env.doc.querySelectorAll('#trBrowse .tr-b-hour')[hour].dispatchEvent({ type: 'click' });
    const text = env.doc.querySelector('#trBrowse .tr-b-row .tr-b-words').textContent;
    env.doc.querySelectorAll('.tr-b-views button')[2].dispatchEvent({ type: 'click' });
    return text;
  };
  assert.strictEqual(words(9), 'North Pier');
  assert.strictEqual(words(10), location);

  const classic = await createEnvironment(undefined, 'analyzed', false, null, { locationSegments: [at('0905', 'North Pier'), at('1005')] });
  classic.doc.querySelector('.tr-location-toggle').dispatchEvent({ type: 'click' });
  const rows = classic.doc.querySelectorAll('.tr-location-row').map((row) => row.textContent);
  assert.ok(rows[0].endsWith('North Pier') && rows[1].endsWith(location), rows.join(';'));
});

// ----- Deleting, today and an empty journal in Memories -----
const memoryRows = (env) => env.doc.querySelectorAll('#trBrowse .tr-b-scroll .tr-b-row');
const placeOf = (env) => new URL(env.window.location.href).searchParams;
const recordingAt = (key, start, end, more = {}) => ({ stream: 'room', key, start, end, types: ['audio'], data_state: { audio: 'analyzed' }, ...more });
const PLACE = { stream: 'phone', key: '092500_0', start: '09:25', end: '09:25', types: [], timing: 'moment', location_only: true, location_readings: 8 };
const clockAtTime = (hour, minute) => {
  const clock = seededJournalClock('UTC');
  clock.setNow(() => Date.UTC(2020, 0, 15, hour, minute));
  return clock;
};
// A day that answers with whatever `live` holds when it is read.
async function memoriesOf(live, query = '', options = {}) {
  const env = await createEnvironment(MEMORIES + query, 'analyzed', false, null, {
    dayAnswer: () => Promise.resolve({ ok: true, status: 200, json: async () => JSON.parse(JSON.stringify(live)) }),
    ...options,
  });
  env.tick = async () => {
    for (const callback of [...env.intervals.values()]) callback();
    await settle();
  };
  env.press = (selector) => click(env.doc.querySelector('#trBrowse ' + selector));
  env.closeDialog = () => {
    const dialog = env.doc.querySelector('.tr-b-dialog');
    dialog.close();
    dialog.dispatchEvent({ type: 'close' });
  };
  return env;
}

test('Memories deletes the open entry, and Back does not lead to it', async () => {
  const other = recordingAt('094000_300', '09:40', '09:45');
  for (const seg of [recordingAt('091000_300', '09:10', '09:15'), PLACE]) {
    const live = { segments: [seg, other] };
    const env = await memoriesOf(live, '?view=list&from=540');
    click(memoryRows(env)[0]);
    await env.releasePendingSegmentGets('analyzed');
    assert.ok(env.window.location.hash.includes(seg.key));
    assert.ok(isDeleteBtnVisible(env.doc));
    click(env.doc.getElementById('trDeleteBtn'));
    live.segments = [other];
    await pressDialog(env);
    await settle();
    assert.deepStrictEqual(env.deletes.map((d) => d.url), [`/app/transcripts/api/segment/20200115/${seg.stream}/${seg.key}`]);
    assert.strictEqual(memoryRows(env).length, 1, seg.key);
    assert.ok(!env.window.location.hash);
    assert.ok(env.doc.getElementById('trBrowseNav').hidden);
    env.history.back();
    await env.flushHashchanges();
    assert.ok(!env.window.location.hash, 'the entry is not the address before this one');
  }
});

test('closing an entry in Memories gives up what a link in it was opening', async () => {
  const env = await memoriesOf({ segments: [recordingAt('091000_300', '09:10', '09:15')] }, '?view=list&from=540');
  click(memoryRows(env)[0]);
  await env.releasePendingSegmentGets('analyzed');
  assert.ok(env.window.location.hash.includes('091000_300'));
  let given = 0;
  env.window.solMoves = { current: () => null, giveUp: () => { given += 1; }, forgetFailed() {} };
  click(env.doc.querySelector('#trBrowseNav .tr-b-back'));
  await settle();
  assert.strictEqual(given, 1);
  assert.ok(!env.window.location.hash);
});

test('opening the next entry in Memories gives up what a link in the last one was opening', async () => {
  const env = await memoriesOf({ segments: [recordingAt('091000_300', '09:10', '09:15'), recordingAt('094000_300', '09:40', '09:45')] }, '?view=list&from=540');
  click(memoryRows(env)[0]);
  await env.releasePendingSegmentGets('analyzed');
  const seen = [];
  const forgot = [];
  env.window.solMoves = { current: () => null, giveUp: (from) => seen.push(`${from} ${env.window.location.hash}`), forgetFailed: (from) => forgot.push(from) };
  click(env.doc.querySelectorAll('#trBrowseNav .tr-b-arrow').at(-1));
  await settle();
  assert.strictEqual(seen.length, 1);
  assert.ok(seen[0].startsWith('entry ') && seen[0].includes('091000_300'), 'only what was asked for in the entry');
  assert.ok(env.window.location.hash.includes('094000_300'));
  assert.deepStrictEqual(forgot, ['entry']);
});

test('a back out of an entry in Memories leads to its row, and leaves focus outside of it alone', async () => {
  for (const outside of [false, true]) {
    const env = await memoriesOf({ segments: [recordingAt('091000_300', '09:10', '09:15'), recordingAt('094000_300', '09:40', '09:45')] }, '?view=list&from=540');
    const row = memoryRows(env)[1];
    const id = row.dataset.row;
    row.focus();
    click(row);
    await env.releasePendingSegmentGets('analyzed');
    assert.ok(env.window.location.hash.includes('094000_300'));
    const away = env.doc.createElement('button');
    env.doc.body.appendChild(away);
    if (outside) away.focus();
    else assert.ok(env.doc.getElementById('trContent').contains(env.doc.activeElement), 'control: focus is in the entry');
    const brought = [];
    const scrollIntoView = Element.prototype.scrollIntoView;
    Element.prototype.scrollIntoView = function () { brought.push(this.dataset.row); };
    try {
      env.history.back();
      await settle();
    } finally {
      Element.prototype.scrollIntoView = scrollIntoView;
    }
    assert.deepStrictEqual(brought, outside ? [] : [id], 'the row that gets focus is in view');
    assert.ok(!env.window.location.hash, 'the day');
    if (outside) assert.strictEqual(env.doc.activeElement, away);
    else assert.strictEqual(env.doc.activeElement.dataset.row, id);
  }
});

test('an entry Memories could not delete stays listed and open', async () => {
  for (const reply of [{ status: 400, body: { error: 'no', reason_code: 'synthetic_failure' } }, 'unanswered']) {
    const env = await memoriesOf({ segments: [recordingAt('091000_300', '09:10', '09:15')] }, '?view=list&from=540', { deleteResponse: () => reply });
    click(memoryRows(env)[0]);
    await env.releasePendingSegmentGets('analyzed');
    click(env.doc.getElementById('trDeleteBtn'));
    await pressDialog(env);
    await settle();
    assert.strictEqual(memoryRows(env).length, 1);
    assert.ok(env.window.location.hash.includes('091000_300'));
  }
});

// Entries outside the hours the old rails would show, one with no time and one
// body row.
const pickDay = () => ({
  audio: [{ start: '20:00', end: '21:00', streams: ['room'], state: 'analyzed' }], screen: [],
  segments: [
    recordingAt('091000_300', '09:10', '09:15'), PLACE,
    recordingAt('094000_300', '09:40', '09:45', { stream: 'desk' }),
    recordingAt('100500_300', '10:05', '10:10'),
    { key: '120000_300', stream: 'lunchmoney.1', start: '12:00', end: '12:05', timing: 'date_only', types: ['transaction'], data_state: { transaction: 'analyzed' } },
  ],
});
const PICK_BODY = { bodyWindow: { has_data: true, events: [{ kind: 'sleep', start: '2020-01-15T09:00:00', end: '2020-01-15T09:30:00' }] } };
const chosenRows = (env) => memoryRows(env).filter((row) => row.getAttribute('aria-checked') === 'true');

test('choosing in Memories takes what is listed and nothing else', async () => {
  const live = pickDay();
  const env = await memoriesOf(live, '?view=list&from=540', { ...PICK_BODY, postResponse: (record) => madeSet(record) });
  env.press('.tr-b-select');
  const boxes = memoryRows(env).filter((row) => row.getAttribute('role') === 'checkbox');
  assert.strictEqual(boxes.length, 3);
  assert.ok(memoryRows(env).filter((row) => !boxes.includes(row)).every((row) => row.disabled), 'a body row holds nothing to choose');
  assert.ok(!env.doc.querySelector('.tr-b-untimed'));
  env.press('.tr-b-all');
  assert.strictEqual(chosenRows(env).length, 3);
  env.press('.tr-b-remove');
  live.segments = live.segments.slice(3);
  const parts = env.doc.querySelector('.tr-delete-segment-list').textContent;
  assert.ok(parts.includes(TRASH_COPY.parts.location), parts);
  assert.ok(!parts.includes(TRASH_COPY.parts.screen), parts);
  await pressDialog(env);
  await settle();
  assert.ok(env.doc.activeElement === env.doc.querySelector('.tr-b-time'), 'nothing is left to select, so focus goes to the time');
  const sent = env.posts.filter((post) => post.url.endsWith('/segments/delete'));
  assert.deepStrictEqual(sent.map((post) => post.body.segments.map((seg) => seg.key)), [['091000_300', '092500_0', '094000_300']]);
  assert.strictEqual(memoryRows(env).filter((row) => row.dataset.start === undefined || !row.disabled).filter((row) => row.getAttribute('role') === 'checkbox').length, 0);
});

test('one chosen entry is one delete, and what could not be deleted stays chosen and says why', async () => {
  const one = await memoriesOf(pickDay(), '?view=list&from=540');
  one.press('.tr-b-select');
  click(memoryRows(one)[0]);
  one.press('.tr-b-remove');
  await pressDialog(one);
  await settle();
  assert.strictEqual(one.deletes.length, 1);
  assert.ok(!one.posts.some((post) => post.url.endsWith('/segments/delete')));

  const live = pickDay();
  const env = await memoriesOf(live, '?view=list&from=540', { postResponse: (record) => {
    const [first, second] = record.body.segments;
    return { status: 200, body: { done: [{ segment: first, trash: { id: 's0', erase_at: '2020-01-22T09:00:00Z' } }], failed: [{ segment: second, key: 'busy' }] } };
  } });
  env.press('.tr-b-select');
  click(memoryRows(env)[0]);
  click(memoryRows(env)[2]);
  env.press('.tr-b-remove');
  live.segments.shift();
  await pressDialog(env);
  await settle();
  assert.strictEqual(chosenRows(env).length, 1);
  assert.strictEqual(chosenRows(env)[0].querySelector('.tr-b-note').textContent, TRASH_COPY.notes.busy);
});

test('one entry picked from the list says its location goes too, opened or not', async () => {
  const live = { segments: [
    recordingAt('091000_300', '09:10', '09:15', { holds_location: true }),
    recordingAt('094000_300', '09:40', '09:45'), PLACE,
  ] };
  const row = (env, key) => memoryRows(env).find((item) => item.dataset.row?.includes(key));
  const goes = async (env) => {
    const listed = () => env.doc.querySelectorAll('.tr-delete-segment-list li').map((li) => li.textContent);
    const move = listed();
    click(env.doc.getElementById('trDeleteSegmentModalErase'));
    await settle();
    assert.deepStrictEqual(listed(), move, 'erasing names the same');
    click(env.doc.getElementById('trDeleteSegmentModalClose'));
    return move;
  };
  const picked = async (...keys) => {
    const env = await memoriesOf(live, '?view=list&from=540');
    env.press('.tr-b-select');
    keys.forEach((key) => click(row(env, key)));
    env.press('.tr-b-remove');
    return goes(env);
  };
  const { location } = TRASH_COPY.parts;
  const unopened = await picked('091000_300');
  assert.ok(unopened.includes(location), unopened.join());
  assert.ok(unopened.includes(TRASH_COPY.parts.audio), unopened.join());
  assert.ok((await picked('091000_300', '094000_300')).includes(location));
  assert.ok(!(await picked('094000_300')).includes(location));
  assert.deepStrictEqual(await picked('092500_0'), [location]);

  const env = await memoriesOf(live, '?view=list&from=540');
  click(row(env, '091000_300'));
  await env.releasePendingSegmentGets('analyzed', { data_state: { audio: 'analyzed' }, holds_location: true });
  click(env.doc.getElementById('trDeleteBtn'));
  assert.deepStrictEqual(await goes(env), unopened);
  env.press('.tr-b-select');
  click(row(env, '094000_300'));
  env.press('.tr-b-remove');
  assert.ok(!(await goes(env)).includes(location), 'what another entry holds is not this one\'s');
});

test('entries being chosen are chosen again on the way back, and one deleted meanwhile is not', async () => {
  const env = await memoriesOf(pickDay(), '?view=list&from=540', PICK_BODY);
  assert.strictEqual(env.left().unfinished, false);
  env.press('.tr-b-select');
  env.press('.tr-b-all');
  const left = env.left();
  assert.strictEqual(left.unfinished, true);
  assert.strictEqual(left.state.picks.length, 3);

  const live = pickDay();
  live.segments.shift();
  const back = await memoriesOf(live, '?view=list&from=540', { ...PICK_BODY, place: left.state });
  assert.strictEqual(chosenRows(back).length, 2);
  assert.ok(back.doc.querySelector('.tr-b-remove'));
  back.press('.tr-b-done');
  assert.strictEqual(back.left().state.picks, null);
  assert.strictEqual(back.left().unfinished, false);
});

test('an entry that is no longer listed is no longer chosen', async () => {
  for (const leave of [
    (env) => env.press('.tr-b-arrow'),
    (env) => { env.press('.tr-b-sources'); click(env.doc.querySelectorAll('.tr-b-dialog .tr-b-option').find((row) => row.textContent.includes('desk'))); },
  ]) {
    const env = await memoriesOf(pickDay(), '?view=list&from=540');
    env.press('.tr-b-select');
    click(memoryRows(env)[0]);
    assert.strictEqual(chosenRows(env).length, 1);
    leave(env);
    await settle();
    assert.strictEqual(chosenRows(env).length, 0);
    assert.ok(!env.doc.querySelector('.tr-b-remove'));
  }
  const back = await memoriesOf(pickDay(), '?view=list&from=540');
  back.press('.tr-b-arrow');
  back.history.back();
  await back.flushHashchanges();
  back.press('.tr-b-select');
  click(memoryRows(back)[0]);
  back.history.forward?.();
  back.history.back();
  await back.flushHashchanges();
  assert.strictEqual(chosenRows(back).length, 0);
});

test('a day of undated entries can still be chosen from', async () => {
  const env = await memoriesOf({ segments: pickDay().segments.slice(4) }, '?view=list');
  env.press('.tr-b-select');
  env.press('.tr-b-all');
  assert.strictEqual(chosenRows(env).length, 1);
  env.press('.tr-b-remove');
  const parts = env.doc.querySelector('.tr-delete-segment-list').textContent;
  for (const absent of ['audio', 'screen', 'transcript']) assert.ok(!parts.includes(TRASH_COPY.parts[absent]), parts);
  assert.ok(parts.includes(env.window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.imported.content')), parts);
});

test('Back with the delete dialog open closes it and deletes nothing', async () => {
  const env = await memoriesOf(pickDay(), '?view=list&from=600');
  env.press('.tr-b-arrow');
  env.press('.tr-b-select');
  env.press('.tr-b-all');
  assert.ok(chosenRows(env).length > 1);
  env.press('.tr-b-remove');
  const dialog = env.doc.getElementById('trDeleteSegmentModal');
  assert.notStrictEqual(dialog.style.display, 'none');
  env.history.back();
  await env.flushHashchanges();
  assert.strictEqual(dialog.style.display, 'none');
  await pressDialog(env);
  await settle();
  assert.strictEqual(env.deletes.length, 0);
  assert.ok(!env.posts.some((post) => post.url.endsWith('/segments/delete')));
});

test('an empty window met while choosing leads to other entries without opening one', async () => {
  const env = await memoriesOf(pickDay(), '?view=list&from=540');
  env.press('.tr-b-select');
  env.press('.tr-b-arrow');
  assert.ok(env.doc.querySelector('.tr-b-blank button'));
  env.press('.tr-b-blank button');
  assert.strictEqual(env.window.location.hash, '');
  assert.strictEqual(memoryRows(env).filter((row) => row.getAttribute('role') === 'checkbox').length, 3);
});

test('a stretch leaves the open entry open unless it took it, and takes its address when it did', async () => {
  const [first, second] = [recordingAt('091000_300', '09:10', '09:15'), recordingAt('094000_300', '09:40', '09:45')];
  for (const [left, open] of [[[first], true], [[second], false]]) {
    const live = { segments: [first, second] };
    const env = await memoriesOf(live, '?view=list&from=540', {
      postResponse: (record) => ({ status: 200, body: record.url.endsWith('/preview')
        ? { ...record.body, empty: false, kinds: ['audio'], left_out: [], imports: [] }
        : { success: true, stretch: { id: 't0', from: record.body.from, to: record.body.to }, moved: 1, refused: [], erase_at: '2020-01-22T09:00:00Z' } }),
    });
    click(memoryRows(env)[0]);
    await env.releasePendingSegmentGets('analyzed');
    env.press('.tr-b-time');
    click(env.doc.querySelector('.tr-b-dialog .tr-b-stretch'));
    const confirm = env.doc.getElementById('trDeleteSegmentModalConfirm');
    for (let i = 0; i < 100 && (confirm.disabled || !env.posts.length); i++) await settle();
    live.segments = left;
    confirm.focus();
    await pressDialog(env);
    await settle();
    await settle();
    assert.ok(env.posts.some((post) => post.url.endsWith('/stretch/delete')));
    assert.strictEqual(memoryRows(env).length, 1);
    assert.strictEqual(env.window.location.hash.includes(first.key), open);
    assert.ok(env.doc.activeElement === env.doc.querySelector('.tr-b-time'));
  }
});

test('a stretch an import held some of says so, and when to delete it again', async () => {
  for (const moved of [1, 0]) {
    const env = await memoriesOf({ segments: [recordingAt('091000_300', '09:10', '09:15')] }, '?view=list&from=540', {
      postResponse: (record) => ({ status: 200, body: record.url.endsWith('/preview')
        ? { ...record.body, empty: false, kinds: ['audio'], left_out: [], imports: [] }
        : { success: true, stretch: { id: 't0', from: record.body.from, to: record.body.to }, moved, erase_at: '2020-01-22T09:00:00Z',
          refused: [{ day: '20200115', stream: 'import.day_one', key: '092000_300', reason: 'source_importing' }] } }),
    });
    env.press('.tr-b-time');
    click(env.doc.querySelector('.tr-b-dialog .tr-b-stretch'));
    const confirm = env.doc.getElementById('trDeleteSegmentModalConfirm');
    for (let i = 0; i < 100 && (confirm.disabled || !env.posts.length); i++) await settle();
    await pressDialog(env);
    await settle();
    await settle();
    const words = moved ? env.window.JournalI18n.render('journal.window.transcripts.stretch.copy.waits.rest') : TRASH_COPY.notes.sourceImporting;
    assert.strictEqual(env.notifications.at(-1).message, words);
  }
});

test('a stretch says a segment stays in the trash only on the steps that leave one there', async () => {
  const label = (key) => `journal.window.transcripts.consent.${key}`;
  const taken = { id: '20200115_090000', label: 'talk.m4a', kept: 1, originals: 1, takes: true, waiting: 1 };
  for (const [after, imports] of [[false, [taken]], [true, [taken]], [true, []]]) {
    const env = await memoriesOf(pickDay(), '?view=list&from=540', {
      postResponse: (record) => ({ status: 200, body: record.url.endsWith('/originals') ? { goes: false, stays: false }
        : { ...record.body, empty: false, kinds: ['audio'], left_out: [], imports, in_trash: true, in_trash_after_erase: after } }),
    });
    const { body, press } = dialogOf(env);
    const says = (key) => body.textContent.includes(env.window.JournalI18n.render(label(key)));
    const kept = () => says('stretch.copy.in.trash.any.other.segments.from.then.that');
    const goes = () => says('trash.copy.oneone.other.segment.from.that.import.in');
    await DELETE_DIALOGS.stretch.open(env);
    assert.deepStrictEqual([kept(), goes()], [true, false], 'moving the stretch leaves it');
    await press('Erase');
    assert.deepStrictEqual([kept(), goes()], [after, imports.length > 0], 'erasing an import erases what needs it');
    await press('Back');
    assert.ok(kept());
  }
});

test('a backups choice made for one entry is not carried into a stretch', async () => {
  const env = await DELETE_DIALOGS.stretch.make();
  withBackups(env, backupsOn(false));
  const { box, press } = dialogOf(env);
  click(memoryRows(env)[0]);
  await env.releasePendingSegmentGets('analyzed');
  click(env.doc.getElementById('trDeleteBtn'));
  await press('Erase');
  box().checked = true;
  await press('Cancel');
  await DELETE_DIALOGS.stretch.open(env);
  await press('Erase');
  assert.ok(box(), 'the stretch asks for itself');
  assert.ok(!box().checked);
  await press('EraseConfirm');
  assert.strictEqual(DELETE_DIALOGS.stretch.sent(env).at(-1).body.backups, false);
});

test('the time window opens a stretch over itself, and one that ends at midnight ends the next day', async () => {
  for (const [from, start, end] of [[540, '2020-01-15T09:00', '2020-01-15T10:00'], [1380, '2020-01-15T23:00', '2020-01-16T00:00']]) {
    const env = await memoriesOf(pickDay(), `?view=list&from=${from}`, {
      postResponse: (record) => ({ status: 200, body: { ...record.body, empty: false, kinds: ['audio'], left_out: [], imports: [] } }),
    });
    env.press('.tr-b-time');
    click(env.doc.querySelector('.tr-b-dialog .tr-b-stretch'));
    const plan = () => env.posts.find((post) => post.url.endsWith('/stretch/preview'));
    for (let i = 0; i < 100 && !plan(); i++) await settle();
    assert.ok(!env.doc.querySelector('.tr-b-dialog').open);
    const { body } = plan();
    assert.deepStrictEqual([body.from, body.to], [start, end]);
  }
});

test('a read that began before a delete does not list the entry again, and a recovered one is listed', async () => {
  const seg = recordingAt('121000_300', '12:10', '12:15');
  const other = recordingAt('122000_300', '12:20', '12:25');
  const live = { segments: [seg, other] };
  let slow = null;
  const env = await memoriesOf(live, '?view=list', {
    journalClock: clockAt(),
    dayAnswer: () => {
      const answer = { ok: true, status: 200, json: async () => body };
      const body = JSON.parse(JSON.stringify(live));
      if (slow !== 'hold') return Promise.resolve(answer);
      return new Promise((resolve) => { slow = () => resolve(answer); });
    },
    postResponse: (record) => ({ status: 200, body: { done: record.body.ids, failed: [] } }),
  });
  click(memoryRows(env)[0]);
  await env.releasePendingSegmentGets('analyzed');
  slow = 'hold';
  await env.tick();
  const early = slow;
  assert.strictEqual(typeof early, 'function');
  slow = null;
  click(env.doc.getElementById('trDeleteBtn'));
  live.segments = [other];
  await pressDialog(env);
  await settle();
  assert.strictEqual(memoryRows(env).length, 1);
  early();
  await settle();
  assert.strictEqual(memoryRows(env).length, 1);
  live.segments = [seg, other];
  const recover = env.notifications.at(-1).buttons?.[0] || env.notifications.at(-1);
  await (recover.onClick || recover.action)?.();
  await settle();
  assert.strictEqual(memoryRows(env).length, 2);
});

test('today opens at the current hour, and now moves without drawing the list again', async () => {
  for (const [hour, minute] of [[15, 5], [15, 55]]) {
    const env = await memoriesOf({ segments: [recordingAt('150100_60', '15:01', '15:02')] }, '', { journalClock: clockAtTime(hour, minute) });
    assert.strictEqual(placeOf(env).get('from'), '900');
    assert.strictEqual(placeOf(env).get('view'), 'list');
  }
  let now = 1;
  const clock = seededJournalClock('UTC');
  clock.setNow(() => Date.UTC(2020, 0, 15, 15, now));
  const env = await memoriesOf({ segments: [recordingAt('150100_60', '15:02', '15:03'), recordingAt('153000_60', '15:30', '15:31')] }, '', { journalClock: clock });
  const rows = memoryRows(env);
  const order = () => env.doc.querySelector('.tr-b-list').children.map((el) => el.dataset.start || (el.matches('.tr-b-now') ? 'now' : 'gap')).join(' ');
  assert.strictEqual(order(), 'now 902 gap 930');
  now = 10;
  await env.tick();
  assert.strictEqual(order(), '902 gap now 930');
  now = 40;
  await env.tick();
  assert.strictEqual(order(), '902 gap 930 now');
  assert.ok(memoryRows(env).every((row, i) => row === rows[i]));
  const past = await memoriesOf(pickDay(), '?view=list&from=540');
  assert.ok(!past.doc.querySelector('.tr-b-now') && !past.doc.querySelector('.tr-b-nowline'));
});

test('what changes on today waits for the owner to finish, unless it is what they have open', async () => {
  const shot = { ...SHOT_SEGMENTS[0] };
  const late = recordingAt('115000_60', '11:50', '11:51');
  const open = async () => {
    const live = { segments: [shot] };
    const env = await memoriesOf(live, '?view=list&from=660', { journalClock: clockAt(), journalFormat: shotFormat() });
    click(memoryRows(env)[0]);
    await env.releasePendingSegmentGets('analyzed', {
      data_state: { screen: 'analyzed' }, chunks: [shotChunk('searchable', 'frame')],
      image_files: { 'screenshot_screen.png': '/app/transcripts/api/media/shot.png' },
    });
    env.doc.querySelector('.tr-entry-shot-open').dispatchEvent({ type: 'click', stopPropagation() {} });
    assert.ok(env.doc.getElementById('trImageModal'));
    return { env, live };
  };
  const { env, live } = await open();
  live.segments = [shot, late];
  await env.tick();
  assert.ok(env.doc.getElementById('trImageModal'));
  assert.strictEqual(memoryRows(env).length, 1);
  click(env.doc.querySelector('.tr-modal-close'));
  await settle();
  assert.strictEqual(memoryRows(env).length, 2);
  for (const change of [[late], [{ ...shot, data_state: { screen: 'failed' } }, late]]) {
    const it = await open();
    it.live.segments = change;
    await it.env.tick();
    assert.ok(!it.env.doc.getElementById('trImageModal'));
    assert.strictEqual(memoryRows(it.env).length, change.length);
  }
  const busy = { segments: [late] };
  const dialog = await memoriesOf(busy, '?view=list&from=660', { journalClock: clockAt() });
  dialog.press('.tr-b-time');
  busy.segments = [late, recordingAt('115500_60', '11:55', '11:56')];
  await dialog.tick();
  assert.ok(dialog.doc.querySelector('.tr-b-dialog').open);
  assert.strictEqual(memoryRows(dialog).length, 1);
  dialog.closeDialog();
  await settle();
  assert.strictEqual(memoryRows(dialog).length, 2);
});

test('choosing does not hold the day, and a picture that is gone never waits', async () => {
  const early = recordingAt('110500_60', '11:05', '11:06');
  const shot = { ...SHOT_SEGMENTS[0], visual: { kind: 'screenshot', thumb_url: '/app/transcripts/api/browser/thumb/20200115/shots/115000_60' } };
  const live = { segments: [early] };
  const env = await memoriesOf(live, '?view=list&from=660', { journalClock: clockAt() });
  env.press('.tr-b-select');
  click(memoryRows(env)[0]);
  live.segments = [early, recordingAt('115500_60', '11:55', '11:56')];
  await env.tick();
  assert.strictEqual(memoryRows(env).length, 2);
  assert.strictEqual(chosenRows(env).length, 1);
  const pictured = { segments: [early, shot] };
  const held = await memoriesOf(pictured, '?view=list&from=660', { journalClock: clockAt(), journalFormat: shotFormat() });
  held.press('.tr-b-time');
  const { visual, ...plain } = shot;
  pictured.segments = [early, plain];
  assert.ok(visual && held.doc.querySelector('#trBrowse img'));
  await held.tick();
  assert.ok(!held.doc.querySelector('#trBrowse img'));
});

test('a change that waited on one day is not drawn on the next', async () => {
  const live = { segments: [recordingAt('115000_60', '11:50', '11:51')] };
  const env = await memoriesOf(live, '?view=list&from=660', { journalClock: clockAt() });
  env.press('.tr-b-time');
  live.segments = [...live.segments, recordingAt('115500_60', '11:55', '11:56')];
  await env.tick();
  const reads = env.requested.length;
  live.segments = [recordingAt('110000_60', '11:00', '11:01')];
  await stepDay(env, '20200114', '/app/memories/20200114?view=list&from=660');
  await settle();
  env.press('.tr-b-time');
  env.closeDialog();
  await settle();
  assert.ok(env.requested.slice(reads).filter((url) => url.includes('/api/browser/day/')).every((url) => url.includes('20200114')));
  assert.strictEqual(memoryRows(env).length, 1);
});

const shownView = (env) => ['list', 'previews', 'hours'][env.doc.querySelectorAll('.tr-b-views button').findIndex((view) => view.getAttribute('aria-pressed') === 'true')];

test('a past day opens on its hours, and an address that says more is followed', async () => {
  for (const [query, view] of [['', 'hours'], ['?from=540', 'list'], ['?view=list', 'list'], ['?view=previews', 'previews'],
    ['?stream=room#094000_300', 'list']]) {
    const env = await memoriesOf({ segments: [recordingAt('091000_300', '09:10', '09:15'), recordingAt('094000_300', '09:40', '09:45')] }, query);
    assert.strictEqual(shownView(env), view, query);
  }
  const gone = await memoriesOf({ segments: [recordingAt('091000_300', '09:10', '09:15')] }, '?stream=room#164000_300');
  assert.strictEqual(placeOf(gone).get('from'), '960', 'a link to an entry that is gone opens its hour');
});

test('an empty journal says how to begin, and only when it is known to be empty', async () => {
  const [newest, body, start] = ['/app/transcripts/api/open-day?view=memories', '/app/body/api/index', '/app/home/api/first-minutes'];
  const empty = { [newest]: { day: '20200115' }, [body]: { coverage: null, months: {} }, [start]: { devices_known: true, devices: [] } };
  for (const [answers, invite, link] of [
    [empty, true, true],
    [{ ...empty, [start]: { devices_known: true, devices: [{ id: 'synthetic' }] } }, true, false],
    [{ ...empty, [start]: { devices_known: false, devices: [] } }, false],
    [{ ...empty, [newest]: { day: '20200110' } }, false],
    [{ ...empty, [body]: { coverage: { start: '20190101', end: '20190201' } } }, false],
    [{ ...empty, [newest]: 'failed' }, false], [{ ...empty, [body]: 'failed' }, false], [{ ...empty, [start]: 'failed' }, false],
  ]) {
    const env = await memoriesOf({ segments: [] }, '', { journalClock: clockAt(), answers });
    await settle();
    assert.strictEqual(Boolean(env.doc.querySelector('.tr-b-start')), invite, JSON.stringify(answers));
    assert.strictEqual(Boolean(env.doc.querySelector('.tr-b-start a')), Boolean(link), JSON.stringify(answers));
    assert.strictEqual(Boolean(env.doc.querySelector('.tr-b-hours')), !invite);
  }
});

test('the day counts what the reader can step through', async () => {
  const env = await memoriesOf(pickDay(), '?view=list&from=540', PICK_BODY);
  click(memoryRows(env).find((row) => !row.textContent.includes(env.window.JournalI18n.render('journal.window.transcripts.browse.body'))));
  await env.releasePendingSegmentGets('analyzed');
  const total = env.window.JournalFormat.number?.(5) || '5';
  assert.ok(env.doc.querySelector('#trBrowse .tr-b-sources').textContent.includes(total));
  assert.ok(env.doc.querySelector('.tr-b-position').textContent.includes(total));
});
