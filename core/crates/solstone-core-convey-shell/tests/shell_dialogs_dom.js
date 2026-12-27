// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The shell's two dialogs, the report review and the error box, under plain
// Node: the real modal layer, error handler, report flow and diagnostic
// console, with the error box and the console taken from the real shell page,
// in a stand-in page with capture and bubble, focus events, inert, the
// browser's focus fixup and a frame queue the cases flush by hand. With the
// shell's notices loaded too (the real app.js), a fake clock and the pointer,
// the cases also check that a notice's countdown waits under a dialog.
// Every compare is of plain values, ids or tag names: never an element.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

const crateDir = path.resolve(__dirname, '..');
const staticDir = path.join(crateDir, 'assets', 'static');
const VOID_TAGS = new Set(['br', 'hr', 'img', 'input', 'link', 'meta']);

// ---- a small document

class Target {
  constructor() { this.listeners = new Map(); }
  addEventListener(type, fn, options) {
    const capture = typeof options === 'boolean' ? options : !!options?.capture;
    if (options?.signal?.aborted) return;
    options?.signal?.addEventListener('abort', () => this.removeEventListener(type, fn, capture), { once: true });
    const list = this.listeners.get(type) || [];
    if (!list.some((l) => l.fn === fn && l.capture === capture)) list.push({ fn, capture, once: !!options?.once });
    this.listeners.set(type, list);
  }
  removeEventListener(type, fn, options) {
    const capture = typeof options === 'boolean' ? options : !!options?.capture;
    const list = this.listeners.get(type) || [];
    this.listeners.set(type, list.filter((l) => !(l.fn === fn && l.capture === capture)));
  }
  // One phase's listeners on this node; false once propagation is stopped.
  invoke(event, capture) {
    event.currentTarget = this;
    for (const entry of [...(this.listeners.get(event.type) || [])]) {
      if (entry.capture !== capture) continue;
      if (entry.once) this.removeEventListener(event.type, entry.fn, entry.capture);
      entry.fn.call(this, event);
      if (event.immediateStopped) break;
    }
    if (!capture) {
      const handler = this['on' + event.type];
      if (typeof handler === 'function') handler.call(this, event);
    }
    return !event.stopped;
  }
}

class TextNode {
  constructor(text) { this.nodeType = 3; this.data = String(text); this.parentNode = null; }
  get textContent() { return this.data; }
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
    const parts = one.trim().split(/\s+/);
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
    this.style = {};
    const self = this;
    this.classList = {
      list: () => (self.getAttribute('class') || '').split(/\s+/).filter(Boolean),
      add(...cs) { const l = this.list(); cs.forEach((c) => { if (!l.includes(c)) l.push(c); }); self.setAttribute('class', l.join(' ')); },
      remove(...cs) { self.setAttribute('class', this.list().filter((x) => !cs.includes(x)).join(' ')); },
      contains(c) { return this.list().includes(c); },
      toggle(c, on) { const want = on === undefined ? !this.contains(c) : !!on; if (want) this.add(c); else this.remove(c); return want; },
    };
    const doc2 = doc;
    this.style = new Proxy({
      setProperty(key, value) { self.style[key] = value; },
      removeProperty(key) { delete this[key]; },
      getPropertyValue(key) { return this[key] || ''; },
    }, {
      set(target, key, value) {
        // The short form takes back all it stands for.
        if (key === 'animation') ['animationPlayState', 'animationDuration'].forEach((long) => { delete target[long]; });
        target[key] = String(value);
        doc2.mutated(self, 'attributes', 'style');
        return true;
      },
    });
  }
  get dataset() {
    const self = this;
    const attr = (k) => 'data-' + String(k).replace(/[A-Z]/g, (c) => '-' + c.toLowerCase());
    return new Proxy({}, {
      get(_t, k) { return typeof k === 'string' ? (self.getAttribute(attr(k)) ?? undefined) : undefined; },
      set(_t, k, v) { self.setAttribute(attr(k), v); return true; },
    });
  }
  get children() { return this.childNodes.filter((n) => n.nodeType === 1); }
  get parentElement() { return this.parentNode && this.parentNode.nodeType === 1 ? this.parentNode : null; }
  get nextElementSibling() {
    const siblings = this.parentNode ? this.parentNode.children : [];
    return siblings[siblings.indexOf(this) + 1] || null;
  }
  get id() { return this.getAttribute('id') || ''; }
  // Each button in a row of its own, as at the largest type.
  get offsetHeight() { return (this.classList.contains('notification-card') && this.ownerDocument?.tallOf?.(this)) || 48 * Math.max(1, this.querySelectorAll('button').length); }
  // Nothing is laid out here, so nothing is seen anywhere, unless a case says where it is.
  getClientRects() { return []; }
  set id(v) { this.setAttribute('id', v); }
  get className() { return this.getAttribute('class') || ''; }
  set className(v) { this.setAttribute('class', v); }
  get tabIndex() { return Number(this.getAttribute('tabindex') ?? -1); }
  set tabIndex(v) { this.setAttribute('tabindex', v); }
  get type() { return this.getAttribute('type') || ''; }
  set type(v) { this.setAttribute('type', v); }
  get href() { return this.getAttribute('href') || ''; }
  set href(v) { this.setAttribute('href', v); }
  get target() { return this.getAttribute('target') || ''; }
  set target(v) { this.setAttribute('target', v); }
  get rel() { return this.getAttribute('rel') || ''; }
  set rel(v) { this.setAttribute('rel', v); }
  get maxLength() { return Number(this.getAttribute('maxlength') || -1); }
  set maxLength(v) { this.setAttribute('maxlength', String(v)); }
  get hidden() { return this.hasAttribute('hidden'); }
  set hidden(v) { if (v) this.setAttribute('hidden', ''); else this.removeAttribute('hidden'); }
  get inert() { return this.hasAttribute('inert'); }
  set inert(v) { if (v) this.setAttribute('inert', ''); else this.removeAttribute('inert'); }
  setAttribute(k, v) { this.attrs.set(k, String(v)); this.ownerDocument.mutated(this, 'attributes', k); }
  getAttribute(k) { return this.attrs.has(k) ? this.attrs.get(k) : null; }
  hasAttribute(k) { return this.attrs.has(k); }
  removeAttribute(k) { this.attrs.delete(k); this.ownerDocument.mutated(this, 'attributes', k); }
  get textContent() { return this.childNodes.map((n) => n.textContent).join(''); }
  set textContent(v) {
    if (this.getAttribute('role') === 'status' && v) (this.announced ??= []).push(String(v));
    this.replaceChildren(); if (String(v ?? '')) this.append(String(v)); }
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
  matches(selector) {
    if (selector === ':hover') return Boolean(this.ownerDocument.hovered && this.contains(this.ownerDocument.hovered));
    if (selector === ':focus-within') return this.contains(this.ownerDocument.activeElement);
    if (selector === ':focus-visible') return this === this.ownerDocument.activeElement && !this.ownerDocument.pressed;
    return matches(this, selector);
  }
  closest(selector) {
    for (let at = this; at && at.nodeType === 1; at = at.parentNode) if (matches(at, selector)) return at;
    return null;
  }
  // Shown: connected, and no ancestor hidden or not displayed.
  shown() {
    if (!this.isConnected) return false;
    for (let at = this; at && at.nodeType === 1; at = at.parentNode) {
      if (at.hasAttribute('hidden') || this.ownerDocument.displayOf(at) === 'none') return false;
    }
    return true;
  }
  inInert() {
    for (let at = this; at && at.nodeType === 1; at = at.parentNode) if (at.hasAttribute('inert')) return true;
    return false;
  }
  adopt(node) {
    if (node.parentNode) node.parentNode.removeChild(node);
    node.parentNode = this;
    return node;
  }
  append(...nodes) {
    for (let node of nodes) {
      if (node === null || node === undefined) continue;
      if (typeof node === 'string') node = new TextNode(node);
      this.childNodes.push(this.adopt(node));
    }
    this.ownerDocument.mutated(this, 'childList');
  }
  appendChild(node) { this.append(node); return node; }
  after(node) {
    const home = this.parentNode;
    home.adopt(node);
    home.childNodes.splice(home.childNodes.indexOf(this) + 1, 0, node);
    home.ownerDocument.mutated(home, 'childList');
  }
  insertBefore(node, before) {
    if (!before) return this.appendChild(node);
    this.adopt(node);
    this.childNodes.splice(this.childNodes.indexOf(before), 0, node);
    this.ownerDocument.mutated(this, 'childList');
    return node;
  }
  removeChild(node) {
    const i = this.childNodes.indexOf(node);
    if (i >= 0) this.childNodes.splice(i, 1);
    node.parentNode = null;
    this.ownerDocument.mutated(this, 'childList');
    return node;
  }
  remove() { if (this.parentNode) this.parentNode.removeChild(this); }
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
  // As a browser: an element that isn't shown, is turned off or is inert
  // refuses focus, and a move of focus fires focusin. Focus also brings the
  // element into view, unless it is told not to.
  focus(options) {
    if (!this.shown() || this.disabled || this.inInert()) return;
    const doc = this.ownerDocument;
    if (!options?.preventScroll) doc.broughtIntoView = this;
    doc.focusedWith = options;
    if (doc.focused === this) return;
    const was = doc.focused;
    doc.focused = this;
    if (was && was !== doc.body && was.isConnected) doc.dispatch(was, { type: 'focusout', bubbles: true, relatedTarget: this });
    doc.dispatch(this, { type: 'focusin', bubbles: true, relatedTarget: was && was !== doc.body ? was : null });
  }
  // No layout, so everything is nowhere until a case says where.
  getBoundingClientRect() { return { top: 0, bottom: 0, left: 0, right: 0, width: 0, height: 0 }; }
  // A pointer press, as in Chromium: it focuses the nearest focusable
  // ancestor, or else the page, then clicks.
  click() {
    const doc = this.ownerDocument;
    const focusable = this.closest('button, a, textarea, input, select, [tabindex]');
    if (focusable) focusable.focus();
    else doc.focused = doc.body;
    return doc.dispatch(this, { type: 'click', bubbles: true, button: 0 });
  }
}

const ENTITIES = { '&times;': '×', '&nbsp;': ' ' };
function decode(text) {
  return text.replace(/&[a-z]+;/g, (e) => ENTITIES[e] || e)
    .replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&amp;/g, '&');
}

function parseInto(doc, parent, html) {
  const stack = [parent];
  const re = /<!--[\s\S]*?-->|<\/([a-zA-Z0-9]+)\s*>|<([a-zA-Z][a-zA-Z0-9-]*)((?:\s+[^\s=>]+(?:=(?:"[^"]*"|'[^']*'|[^\s>]+))?)*)\s*\/?>|([^<]+)/g;
  let m;
  while ((m = re.exec(html))) {
    const top = stack[stack.length - 1];
    if (m[0].startsWith('<!--')) continue;
    if (m[1]) {
      const tag = m[1].toUpperCase();
      while (stack.length > 1 && stack.pop().tagName !== tag) { /* close */ }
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

// The shell page's own markup for a part, by its opening tag.
function shellPart(open, close) {
  const html = fs.readFileSync(path.join(staticDir, 'shell.html'), 'utf8');
  const start = html.indexOf(open);
  assert.ok(start >= 0, `shell.html has ${open}`);
  const end = html.indexOf(close, start);
  return html.slice(start, end + close.length);
}

function makePage(options = {}) {
  const win = new Target();
  const doc = new Target();
  const frames = [];
  const observers = [];
  doc.readyState = 'complete';
  // As in a browser, observers hear a change at the next microtask: after
  // the task or frame callback that made it, not inside it.
  // Each observer hears only what it asked for: its target, or below it with
  // subtree; child lists, or attributes through its filter.
  doc.mutated = (node, kind, name) => observers.forEach((o) => {
    if (!o.on || !node) return;
    if (o.asked.some(([target, opts]) => (node === target || (opts.subtree && target.contains(node)))
      && (kind === 'childList' ? opts.childList : opts.attributes && (!opts.attributeFilter || opts.attributeFilter.includes(name))))) o.pending = true;
  });
  const deliver = () => {
    for (let i = 0; i < 10; i += 1) {
      const due = observers.filter((o) => o.on && o.pending);
      if (!due.length) return;
      due.forEach((o) => { o.pending = false; o.callback([]); });
    }
  };
  doc.createElement = (tag) => new Element(doc, tag);
  doc.elementFromPoint = () => null;
  doc.documentElement = new Element(doc, 'html');
  doc.body = new Element(doc, 'body');
  doc.documentElement.append(doc.body);
  // The page's own stylesheet, as far as these cases need it: a .modal is
  // not displayed until its inline style shows it.
  doc.displayOf = (el) => {
    if (el.style.display) return el.style.display;
    if (el.classList.contains('convey-question')) return 'flex';
    if (el.classList.contains('reconnect-modal')) return el.hidden ? 'none' : 'flex';
    if (el.classList.contains('modal')) return 'none';
    return 'block';
  };
  // The browser's focus fixup: focus on something taken out, hidden or
  // made inert reads as the page itself.
  doc.focused = doc.body;
  Object.defineProperty(doc, 'activeElement', {
    get() {
      const f = doc.focused;
      if (!f || f === doc.body || !f.shown() || f.inInert() || f.disabled) return doc.body;
      return f;
    },
  });
  doc.getElementById = (id) => doc.documentElement.querySelector('#' + id);
  doc.querySelector = (s) => doc.documentElement.querySelector(s);
  doc.querySelectorAll = (s) => doc.documentElement.querySelectorAll(s);
  // Capture from the window down, the target, then bubble back up.
  doc.dispatch = (target, init) => {
    const event = Object.assign({
      target,
      bubbles: false,
      defaultPrevented: false,
      stopped: false,
      immediateStopped: false,
      preventDefault() { this.defaultPrevented = true; },
      stopPropagation() { this.stopped = true; },
      stopImmediatePropagation() { this.stopped = true; this.immediateStopped = true; },
    }, init);
    const chain = [];
    for (let at = target; at; at = at.parentNode) chain.push(at);
    if (target !== doc && target !== win) chain.push(doc);
    chain.push(win);
    const down = chain.slice().reverse();
    for (const node of down.slice(0, -1)) if (!node.invoke(event, true)) return event;
    if (!target.invoke(event, true)) return event;
    if (!target.invoke(event, false)) return event;
    if (!event.bubbles) return event;
    for (const node of chain.slice(1)) if (!node.invoke(event, false)) return event;
    return event;
  };
  doc.dispatchEvent = (event) => { doc.dispatch(doc, event); return !event.defaultPrevented; };
  win.dispatchEvent = (event) => { doc.dispatch(win, event); return !event.defaultPrevented; };
  win.document = doc;
  win.window = win;
  win.requestAnimationFrame = (fn) => { frames.push(fn); return frames.length; };
  win.getComputedStyle = (el) => ({
    display: doc.displayOf(el),
    position: el.classList.contains('modal') ? 'fixed' : 'static',
  });
  win.whenShellReady = (fn) => fn({});
  win.sessionStorage = { getItem() { return null; }, setItem() {}, removeItem() {} };
  win.location = { pathname: '/app/support/', href: 'http://journal.test/app/support/', origin: 'http://journal.test' };
  win.CustomEvent = class CustomEvent { constructor(type, init = {}) { this.type = type; this.detail = init.detail; } };
  win.fetch = async (url) => {
    assert.ok(String(url) === '/app/support/api/context', `unexpected fetch ${url}`);
    return { ok: true, json: async () => ({ version: '2.0.0', os: 'linux', os_version: '6', about: '' }) };
  };
  win.console = { error() {}, debug() {}, warn() {}, log() {} };

  // The page: the rail, a workspace with its controls, a notice, the console
  // and the error box from the shell page, in the shell page's order.
  doc.body.innerHTML = [
    '<nav id="app-rail"><a id="rail-home" href="/app/home/">home</a></nav>',
    '<main id="main-content" class="workspace" tabindex="-1">',
    '<h1 id="support-title" tabindex="-1">support</h1>',
    '<button id="make-report" type="button">make a report</button>',
    '<button id="unpair" type="button">unpair</button>',
    '<button id="view-open" type="button">open</button>',
    '<div id="view-dialog" class="modal" role="dialog" aria-modal="true">',
    '<button id="view-first" type="button">first</button>',
    '<button id="view-save" type="button">save</button>',
    '</div>',
    options.notices ? [
      '<div id="confirm-dialog" class="modal" role="dialog" aria-modal="true">',
      '<button id="confirm-yes" type="button">delete</button>',
      '</div>',
    ].join('') : '',
    '</main>',
    shellPart('<aside id="diagnostic-console"', '</aside>'),
    shellPart('<div class="visually-hidden" data-notice="standing"', '</div>'),
    '<div class="notification-center" id="notification-center">',
    '<button id="recover" type="button">recover</button>',
    '</div>',
    shellPart('<div id="errorModal"', '</div>\n</div>'),
  ].join('');

  // A clock the cases move by hand, for the notices' countdowns.
  const clock = { now: 0, next: 1, timers: new Map() };
  const later = (fn, ms, every) => {
    const id = clock.next++;
    clock.timers.set(id, { fn, at: clock.now + Math.max(0, Number(ms) || 0), every: every ? Math.max(1, Number(ms) || 0) : 0 });
    return id;
  };
  const cancel = (id) => { clock.timers.delete(id); };
  const timing = options.notices
    ? { setTimeout: (fn, ms) => later(fn, ms, false), clearTimeout: cancel, setInterval: (fn, ms) => later(fn, ms, true), clearInterval: cancel }
    : { setTimeout, clearTimeout, setInterval, clearInterval };
  win.localStorage = { getItem() { return null; }, setItem() {}, removeItem() {} };
  win.navigator = { userAgent: 'node' };

  const context = journalContext({
    window: win,
    document: doc,
    Element,
    AbortController,
    MutationObserver: class {
      constructor(callback) { this.callback = () => callback([]); this.on = false; this.asked = []; observers.push(this); }
      observe(target, options) { this.on = true; this.asked.push([target, options || {}]); }
      disconnect() { this.on = false; this.asked = []; }
    },
    requestAnimationFrame: win.requestAnimationFrame,
    getComputedStyle: win.getComputedStyle,
    CustomEvent: win.CustomEvent,
    Event: class { constructor(type) { this.type = type; } },
    URLSearchParams,
    URL,
    TextEncoder,
    TextDecoder,
    ...timing,
    navigator: win.navigator,
    fetch: win.fetch,
    console: win.console,
  });
  context.globalThis = context;
  // Its time of day goes by the same clock, so a press is as old as the case says.
  if (options.notices) {
    const start = Date.now();
    vm.runInContext('Date', context).now = () => start + clock.now;
  }
  // The notices are in the boot file, the layer in the rest that loads after.
  const files = options.notices ? ['convey_icons.js', 'app.js'] : [];
  files.push('modal_layer.js', 'question.js', 'error-handler.js', 'report-error.js');
  if (options.glance) {
    Object.assign(win, timing, {
      appEvents: { linkLost: () => false, onLink: () => () => {}, want: () => () => {}, checkLink: async () => true, heartbeatLate: () => false },
      solContinuity: { onReturn: () => () => {}, resting: () => false },
      SolWrites: { lock() {} },
      readOutcome: () => 'failed',
    }, options.glance);
    files.push('store.js', 'moves.js', 'glance.js', 'return.js', 'date_format.js', 'memory_preview.js', 'person_preview.js', 'activity_preview.js');
  }
  if (options.console) files.push('diagnostic-console.js');
  // The router is there before the layer, and hears a back first.
  if (options.glance?.routerHears) win.addEventListener('popstate', options.glance.routerHears);
  for (const file of files) {
    vm.runInContext(fs.readFileSync(path.join(staticDir, file), 'utf8'), context, { filename: file });
  }
  // The real page reconciles on the frame after a change; so does this one,
  // when a case calls frame().
  const frame = () => {
    deliver();
    for (let i = 0; i < 5 && frames.length; i += 1) frames.splice(0).forEach((fn) => { fn(); deliver(); });
  };
  frame();
  const page = {
    win,
    doc,
    frame,
    run: source => vm.runInContext(source, context),
    el: (id) => doc.getElementById(id),
    focusId() {
      const a = doc.activeElement;
      return a === doc.body ? 'BODY' : (a.id || a.tagName);
    },
    key(key) {
      const target = doc.activeElement;
      return doc.dispatch(target, { type: 'keydown', key, bubbles: true });
    },
    back() { doc.dispatch(win, { type: 'popstate' }); },
    async openReport(context = { source: 'support-page', heading: 'couldn\'t load this section' }) {
      win.convey.reportError(context);
      await settle();
      return doc.querySelector('.report-error-modal');
    },
    // The address a press on the review's send opens. Nothing is sent from here.
    handOff(modal) {
      const opened = [];
      win.solstoneOutside = { openDelayed(url) { opened.push(url); return true; } };
      modal.querySelector('[data-report-send]').click();
      assert.strictEqual(opened.length, 1, 'opened once');
      return new URL(opened[0]);
    },
    errorOpen() { return page.el('errorModal').style.display === 'block'; },
    // Move the clock, running what falls due, in order.
    tick(ms) {
      deliver();
      const end = clock.now + ms;
      for (;;) {
        let due = null;
        clock.timers.forEach((t, id) => { if (t.at <= end && (!due || t.at < due.t.at)) due = { id, t }; });
        if (!due) break;
        clock.now = due.t.at;
        if (due.t.every) due.t.at += due.t.every;
        else clock.timers.delete(due.id);
        due.t.fn();
        deliver();
      }
      clock.now = end;
    },
    observers: () => observers.length,
    notices: () => win.AppServices.notifications,
    card: (id) => doc.querySelector(`.notification-card[data-id="${id}"]`),
    // The pointer: over an element, or off it. mouseenter and mouseleave
    // don't bubble.
    hover(el) {
      const was = doc.hovered;
      doc.hovered = el;
      if (was && !(el && was.contains(el))) doc.dispatch(was, { type: 'mouseleave', bubbles: false });
      if (el) doc.dispatch(el, { type: 'mouseenter', bubbles: false });
    },
    showDialog(id) { page.el(id).style.display = 'block'; },
    hideDialog(id) { page.el(id).style.display = 'none'; },
  };
  return page;
}

const settle = () => new Promise((resolve) => setImmediate(resolve));

let cases = 0;
const failed = [];
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    failed.push(`${name}: ${error.message}`);
  }
}

function focusIs(page, id, what) {
  const at = page.focusId();
  assert.ok(at === id, `${what}: focus on ${at}, expected ${id}`);
}

// The real live stream (websocket.js) on a page, with its connections and probes
// answered by hand.
function liveStream(p) {
  const sources = [];
  const probeResolvers = [];
  class FakeEventSource {
    constructor(url) {
      this.url = url;
      this.readyState = 0;
      this.closed = false;
      this.listeners = {};
      sources.push(this);
    }
    addEventListener(type, fn) { (this.listeners[type] ||= []).push(fn); }
    close() { this.closed = true; this.readyState = 2; }
    open() { this.readyState = 1; this.onopen?.({}); }
    send(type, data) {
      const ev = { type, data: JSON.stringify(data) };
      (this.listeners[type] || []).forEach((fn) => fn(ev));
    }
    error(closed) { this.readyState = closed ? 2 : 0; this.onerror?.({ type: 'error' }); }
  }
  const baseFetch = p.win.fetch;
  p.win.isGatewayFailure = (response) => [502, 503, 504].includes(response?.status);
  p.win.fetch = (url, opts) => {
    if (String(url) === '/api/system/about') {
      return new Promise((resolve, reject) => {
        probeResolvers.push({ resolve, reject });
      });
    }
    return baseFetch(url, opts);
  };
  p.win.EventSource = FakeEventSource;
  p.win.isGatewayFailure = (response) => [502, 503, 504].includes(response?.status);
  p.run('Object.assign(window, { EventSource: window.EventSource, fetch: window.fetch, setTimeout, clearTimeout, setInterval, clearInterval }); globalThis.EventSource = window.EventSource; globalThis.fetch = window.fetch;');
  p.run(fs.readFileSync(path.join(staticDir, 'websocket.js'), 'utf8'));
  return { sources, probeResolvers };
}

async function main() {

  await test('questions render text safely, start on cancel, trap focus, and answer only once', async () => {
    const p = makePage();
    p.el('unpair').focus();
    const answer = p.win.SolQuestion.ask({ message: '<img src=x onerror=alert(1)>', action: 'unpair' });
    const dialog = p.doc.querySelector('.convey-question');
    const cancel = dialog.querySelector('[data-question-cancel]');
    const accept = dialog.querySelector('[data-question-accept]');
    assert.ok(dialog.querySelector('img') === null, 'the message is text, never HTML');
    assert.strictEqual(dialog.getAttribute('aria-labelledby'), dialog.querySelector('h2').id, 'the question is named');
    assert.ok(p.doc.activeElement === cancel, 'the safe choice takes focus');
    assert.ok(p.el('main-content').inert, 'the background is inert from the first interaction');
    accept.focus();
    p.key('Tab');
    assert.ok(p.doc.activeElement === cancel, 'Tab wraps inside the question');
    assert.strictEqual(await p.win.SolQuestion.ask({message: 'second', action: 'act'}), null, 'a second press cannot replace the pending question');
    accept.click();
    accept.click();
    assert.strictEqual(await answer, true, 'accepted once');
    assert.ok(p.doc.querySelector('.convey-question') === null && !p.el('main-content').inert, 'closed and inert released');
    focusIs(p, 'unpair', 'answer returns to the opener');
  });

  for (const how of ['cancel', 'Escape', 'backdrop']) {
    await test(`a question cancelled by ${how} settles without acting`, async () => {
      const p = makePage();
      p.el('unpair').focus();
      let moves = 0;
      const answer = p.win.SolQuestion.ask({message: 'remove?', action: 'remove', onMove: () => { moves += 1; }});
      const dialog = p.doc.querySelector('.convey-question');
      if (how === 'cancel') dialog.querySelector('[data-question-cancel]').click();
      else if (how === 'Escape') p.key('Escape');
      else dialog.click();
      assert.deepStrictEqual([await answer, moves], [null, 0]);
      focusIs(p, 'unpair', 'cancel returns to the opener');
    });
  }

  await test('rename starts with its name, accepts form submission, and allows an empty answer', async () => {
    for (const value of ['new name', '']) {
      const p = makePage();
      const answer = p.win.SolQuestion.ask({message: 'name this key', action: 'save name', value: 'current name'});
      const input = p.doc.querySelector('.convey-question input');
      assert.strictEqual(input.value, 'current name');
      assert.ok(p.doc.activeElement === input, 'the field takes focus');
      input.value = value;
      p.doc.dispatch(input.closest('form'), {type: 'submit', bubbles: true});
      assert.strictEqual(await answer, value);
    }
  });

  await test('an error over a question takes one Escape, leaving the question pending and focused', async () => {
    const p = makePage();
    const answer = p.win.SolQuestion.ask({message: 'remove?', action: 'remove'});
    const dialog = p.doc.querySelector('.convey-question');
    p.win.showError('x');
    p.frame();
    p.key('Escape');
    assert.ok(!p.errorOpen() && dialog.isConnected, 'only the error closed');
    assert.ok(dialog.contains(p.doc.activeElement), 'focus returns inside the question');
    p.key('Escape');
    assert.strictEqual(await answer, null, 'the next Escape cancels the question');
  });

  for (const how of ['abort', 'popstate', 'hashchange', 'pagehide']) {
    await test(`a pending question closed by ${how} releases everything and leaves arrival focus alone`, async () => {
      const p = makePage();
      p.el('unpair').focus();
      const controller = new AbortController();
      const before = [...p.win.listeners.values()].reduce((n, list) => n + list.length, 0);
      let moves = 0;
      const answer = p.win.SolQuestion.ask({message: 'remove?', action: 'remove', signal: controller.signal, onMove: () => { moves += 1; }});
      const oldAccept = p.doc.querySelector('[data-question-accept]');
      let returned = 0;
      p.el('unpair').addEventListener('focusin', () => { returned += 1; });
      if (how === 'abort') controller.abort();
      if (how === 'hashchange') p.win.location.href += '#other';
      if (how !== 'abort') p.doc.dispatch(p.win, {type: how});
      p.el('support-title').focus();
      p.frame();
      oldAccept.click();
      assert.deepStrictEqual([await answer, moves], [null, 1], 'no answer, and the view hears why');
      assert.ok(p.doc.querySelector('.convey-question') === null && !p.el('main-content').inert);
      focusIs(p, 'support-title', 'arrival focus');
      assert.strictEqual(returned, 0, 'the opener was never focused during the move');
      assert.strictEqual([...p.win.listeners.values()].reduce((n, list) => n + list.length, 0), before, 'no question listeners remain');
    });
  }
  await test('a hash told late, with the address as it was when the question came, leaves the question open', async () => {
    const p = makePage();
    const answer = p.win.SolQuestion.ask({message: 'leave?', action: 'leave'});
    p.doc.dispatch(p.win, {type: 'hashchange'});
    p.frame();
    assert.ok(p.doc.querySelector('.convey-question'), 'still there');
    p.doc.querySelector('[data-question-accept]').click();
    assert.strictEqual(await answer, true, 'and it can be answered');
  });
  // ---- the report review

  for (const [how, close] of [
    ['cancel', (p, modal) => modal.querySelector('.report-error-actions button').click()],
    ['Escape', (p) => p.key('Escape')],
    ['a click on its backdrop', (p, modal) => modal.click()],
  ]) {
    await test(`the review closed by ${how} gives focus back to what opened it`, async () => {
      const p = makePage();
      p.el('make-report').focus();
      const modal = await p.openReport();
      p.frame();
      focusIs(p, 'report-error-recent', 'open');
      assert.ok(p.el('main-content').hasAttribute('inert'), 'the page is inert while it is open');
      assert.ok(modal.hasAttribute('data-convey-active-dialog'), 'the review is the active dialog');
      close(p, modal);
      assert.ok(!p.doc.querySelector('.report-error-modal'), 'the review is gone');
      focusIs(p, 'make-report', 'closed');
      assert.ok(!p.el('main-content').hasAttribute('inert'), 'the page is not inert after');
      p.frame();
      focusIs(p, 'make-report', 'after the next frame');
    });
  }

  await test('a review with no recent lines says so, and focus goes to its send button', async () => {
    const p = makePage();
    p.el('make-report').focus();
    const modal = await p.openReport({ source: 'support-page' });
    p.frame();
    assert.ok(!modal.querySelector('#report-error-recent'), 'no empty box');
    assert.ok(modal.querySelector('.report-error-none'), 'it says there are none');
    assert.ok(p.doc.activeElement === modal.querySelector('[data-report-send]'), 'focus is on send');
    p.key('Escape');
    focusIs(p, 'make-report', 'closed');
  });

  await test('a review started from support leaves out the view it was started from', async () => {
    const p = makePage();
    const rows = async (app) => {
      const modal = await p.openReport({ app, route: `/app/${app}/`, heading: 'a problem' });
      const review = modal.querySelector('.report-error-review').textContent;
      const sent = new URLSearchParams(p.handOff(modal).hash.slice(1));
      if (p.doc.querySelector('.report-error-modal')) p.key('Escape');
      return [review.includes(`/app/${app}/`), sent.get('app'), sent.get('route')];
    };
    assert.deepStrictEqual(await rows('support'), [false, 'support', null]);
    assert.deepStrictEqual(await rows('backup'), [true, 'backup', '/app/backup/']);
  });

  await test('a review whose versions cannot be read still opens, with the error', async () => {
    const p = makePage();
    p.run('fetch = async () => ({ ok: false, status: 500 })');
    const modal = await p.openReport({ app: 'backup', apiError: { reasonCode: 'timeout', message: 'said by the tool' } });
    assert.ok(modal.querySelector('#report-error-recent').value === 'said by the tool', 'the error is there');
    assert.ok(modal.querySelector('.report-error-review dd').textContent === '\u2014', 'its versions are left open');
    const sent = p.handOff(modal);
    assert.ok(sent.origin === 'https://support.solstone.app' && sent.hash.includes('recent=said+by+the+tool'), sent.hash);
  });

  await test('a review opens with the press, about what was on the page then, and its versions follow', async () => {
    const p = makePage();
    const answers = [];
    p.win.fetch = () => new Promise((resolve) => { answers.push((about) => resolve({ ok: true, json: async () => ({ version: '2', os: 'linux', os_version: '6', about }) })); });
    p.run('fetch = window.fetch');
    const versions = () => p.doc.querySelector('.report-error-review dd').textContent;
    p.win.convey.reportError({ app: 'backup', route: '/app/backup/', heading: 'one' });
    const first = p.doc.querySelector('.report-error-modal');
    assert.ok(first, 'there at once');
    p.win.location.pathname = '/app/health/';
    p.key('Escape');
    answers[0]('late');
    await settle();
    assert.ok(!p.doc.querySelector('.report-error-modal'), 'a late answer opens nothing');
    p.win.convey.reportError({ heading: 'two' });
    p.win.convey.reportError({ heading: 'three' });
    answers[1]('of the one before');
    await settle();
    assert.strictEqual(versions(), '\u2014');
    answers[2]('journal 2');
    await settle();
    assert.strictEqual(versions(), 'journal 2');
    const sent = new URLSearchParams(p.handOff(p.doc.querySelector('.report-error-modal')).hash.slice(1));
    assert.deepStrictEqual(['app', 'route', 'about', 'recent'].map((name) => sent.get(name)), ['journal', '/app/health/', 'journal 2', 'three']);
  });

  const type = (p, words) => {
    const box = p.el('report-error-recent');
    box.value = words;
    p.doc.dispatch(box, { type: 'input', bubbles: true });
  };
  const LEAVES = {
    Escape: (p) => p.key('Escape'),
    'a press beside it': (p, modal) => modal.click(),
    'a back': (p) => p.back(),
    'another view': (p) => { p.win.location.pathname = '/app/home/'; p.doc.dispatch(p.doc, { type: 'workspace:mounted' }); },
  };
  for (const [how, leave] of Object.entries(LEAVES)) {
    await test(`what was changed in a review is in it again after ${how}, for that problem only`, async () => {
      const p = makePage();
      const about = { app: 'backup', route: '/app/backup/', heading: 'no copy yet' };
      for (const words of ['no copy yet, since monday', '']) {
        p.win.location.pathname = '/app/backup/';
        const modal = await p.openReport(about);
        type(p, words);
        leave(p, modal);
        assert.ok(!p.doc.querySelector('.report-error-modal'), 'closed');
        await p.openReport({ ...about, heading: 'another problem' });
        assert.strictEqual(p.el('report-error-recent').value, 'another problem');
        p.key('Escape');
        const again = await p.openReport(about);
        assert.strictEqual(p.el('report-error-recent').value, words, 'an emptied one stays empty');
        assert.strictEqual(new URLSearchParams(p.handOff(again).hash.slice(1)).get('recent'), words || null);
        assert.strictEqual(p.el('report-error-recent').value, words, 'handed over, and still here if the owner turns back');
        p.key('Escape');
        await p.openReport(about);
        assert.strictEqual(p.el('report-error-recent').value, words, 'and after that');
        p.key('Escape');
      }
    });
  }

  await test('cancel drops what was changed in a review, and so does another journal', async () => {
    for (const end of ['cancel', 'journal']) {
      const p = makePage();
      const modal = await p.openReport();
      const box = p.el('report-error-recent');
      type(p, 'my words');
      if (end === 'cancel') modal.querySelector('[data-report-cancel]').click();
      else p.win.dispatchEvent({ type: 'sol-dashboard-journal-left' });
      assert.ok(!p.doc.querySelector('.report-error-modal'), end);
      if (end === 'journal') assert.strictEqual(box.value, '', 'nothing is left in the page that went');
      await p.openReport();
      assert.strictEqual(p.el('report-error-recent').value, 'couldn\'t load this section', end);
    }
  });

  await test('the words in a review are in no address until its send is pressed, and a view drawn again leaves it open', async () => {
    const p = makePage();
    const modal = await p.openReport();
    type(p, 'only when i say so');
    p.doc.dispatch(p.doc, { type: 'workspace:mounted' });
    assert.ok(p.doc.querySelector('.report-error-modal') === modal, 'the same view');
    assert.ok(![...p.doc.querySelectorAll('a')].some((link) => /say|report=/.test(link.getAttribute('href') || '')), 'no link has them');
    assert.ok(p.handOff(modal).hash.includes('recent=only+when+i+say+so'));
  });

  await test('the review closed when what opened it is gone puts focus on <main>', async () => {
    const p = makePage();
    p.el('make-report').focus();
    const modal = await p.openReport();
    p.frame();
    p.el('make-report').remove();
    modal.querySelector('.report-error-actions button').click();
    focusIs(p, 'main-content', 'closed');
  });

  await test('the review opened from a notice gives focus back to the notice, which still works', async () => {
    const p = makePage();
    let recovered = 0;
    p.el('recover').addEventListener('click', () => { recovered += 1; });
    p.el('recover').focus();
    await p.openReport();
    p.frame();
    assert.ok(p.el('notification-center').hasAttribute('inert'), 'the notice is inert under the review');
    p.key('Escape');
    focusIs(p, 'recover', 'closed');
    p.el('recover').click();
    assert.ok(recovered === 1, 'recover still takes a press');
  });

  // ---- the error box

  await test('the error box is a named modal dialog that takes focus and keeps the page inert', async () => {
    const p = makePage();
    const box = p.el('errorModal');
    assert.ok(box.getAttribute('role') === 'dialog' && box.getAttribute('aria-modal') === 'true', 'modal dialog markup');
    assert.ok(box.getAttribute('aria-labelledby') === 'errorMessage', 'named by its message');
    p.el('unpair').focus();
    p.win.showError("couldn't unpair that device.");
    assert.ok(p.doc.activeElement.classList.contains('close'), 'focus on its close button');
    p.frame();
    assert.ok(p.el('main-content').hasAttribute('inert'), 'the page is inert while it is open');
    p.el('unpair').focus();
    p.frame();
    assert.ok(p.doc.activeElement.classList.contains('close'), 'focus stays in the box');
  });

  for (const [how, close] of [
    ['its close button', (p) => p.el('errorModal').querySelector('.close').click()],
    ['Escape', (p) => p.key('Escape')],
    ['a click on its backdrop', (p) => p.el('errorModal').click()],
  ]) {
    await test(`the error box closed by ${how} gives focus back to where it was`, async () => {
      const p = makePage();
      p.el('unpair').focus();
      p.win.showError("couldn't unpair that device.");
      p.frame();
      close(p);
      assert.ok(!p.errorOpen(), 'the box is closed');
      focusIs(p, 'unpair', 'closed');
      p.frame();
      focusIs(p, 'unpair', 'after the next frame');
    });
  }

  await test('the error box closed when what had focus is gone puts focus on <main>', async () => {
    const p = makePage();
    p.el('unpair').focus();
    p.win.showError('x');
    p.frame();
    p.el('unpair').remove();
    p.el('errorModal').querySelector('.close').click();
    focusIs(p, 'main-content', 'closed');
  });

  await test('a second showError replaces the text and keeps focus in the box', async () => {
    const p = makePage();
    p.el('unpair').focus();
    p.win.showError('first');
    p.frame();
    p.win.showError('second');
    p.frame();
    assert.ok(p.el('errorMessage').textContent === 'second', 'the text is replaced');
    assert.ok(p.doc.activeElement.classList.contains('close'), 'focus stays on its close button');
    p.key('Escape');
    focusIs(p, 'unpair', 'one close returns');
  });

  await test('Escape cancels a question that a press on its words left out of focus, and not one under an error', async () => {
    const p = makePage();
    p.el('unpair').focus();
    const answer = p.win.SolQuestion.ask({message: 'remove?', action: 'remove'});
    p.win.showError('x');
    p.frame();
    p.doc.focused = p.doc.body;
    p.key('Escape');
    assert.ok(!p.errorOpen() && p.doc.querySelector('.convey-question'), 'only the error closed');
    p.doc.focused = p.doc.body;
    p.key('Escape');
    assert.ok(!p.doc.querySelector('.convey-question'), 'the question is gone');
    assert.strictEqual(await answer, null);
  });

  // ---- one over the other

  await test('the error over the review closes back into the review, where focus was', async () => {
    const p = makePage();
    p.el('make-report').focus();
    const modal = await p.openReport();
    p.frame();
    modal.querySelector('.report-error-actions button').focus();
    p.win.showError('x');
    assert.ok(p.doc.activeElement.classList.contains('close'), 'the error takes focus at once');
    p.frame();
    assert.ok(p.el('errorModal').hasAttribute('data-convey-active-dialog'), 'the error is on top');
    assert.ok(modal.hasAttribute('inert'), 'the review is inert under it');
    p.key('Escape');
    assert.ok(p.doc.querySelector('.report-error-modal'), 'one Escape leaves the review open');
    assert.ok(p.doc.activeElement.textContent === 'cancel', 'focus is back on cancel in the review');
    assert.ok(!modal.hasAttribute('inert'), 'the review is live again');
    p.frame();
    assert.ok(p.doc.activeElement.textContent === 'cancel', 'and stays there after the frame');
    p.key('Escape');
    focusIs(p, 'make-report', 'the second Escape closes the review');
  });

  await test('the review over the error closes back into the error', async () => {
    const p = makePage();
    p.el('unpair').focus();
    p.win.showError('x');
    p.frame();
    const modal = await p.openReport();
    focusIs(p, 'report-error-recent', 'the review takes focus at once');
    p.frame();
    focusIs(p, 'report-error-recent', 'and keeps it');
    assert.ok(modal.hasAttribute('data-convey-active-dialog'), 'the review is on top');
    p.key('Escape');
    assert.ok(!p.doc.querySelector('.report-error-modal'), 'Escape closes the review on top');
    assert.ok(p.errorOpen(), 'the error box under it is still open');
    assert.ok(p.doc.activeElement.classList.contains('close'), 'focus back on its close button');
    p.el('errorModal').querySelector('.close').click();
    focusIs(p, 'unpair', 'then back to where it was');
  });

  // ---- a back with either open

  await test('a back closes the review, and focus goes to <main> for the move, not to the opener', async () => {
    const p = makePage();
    p.el('make-report').focus();
    await p.openReport();
    p.frame();
    let openerFocused = 0;
    p.el('make-report').addEventListener('focusin', () => { openerFocused += 1; });
    p.back();
    assert.ok(!p.doc.querySelector('.report-error-modal'), 'the review is gone');
    focusIs(p, 'main-content', 'after the back');
    p.frame();
    focusIs(p, 'main-content', 'after the frame');
    assert.ok(openerFocused === 0, 'the opener never took focus');
  });

  await test('a back closes the error box, and focus goes to <main> for the move', async () => {
    const p = makePage();
    p.el('unpair').focus();
    p.win.showError('x');
    p.frame();
    p.back();
    assert.ok(!p.errorOpen(), 'the box is closed');
    focusIs(p, 'main-content', 'after the back');
  });

  for (const box of ['error box', 'report']) {
    await test(`a back closes the ${box} before the view hears of it, so the view's own focus stays`, async () => {
      const p = makePage();
      const row = p.el('unpair');
      p.win.addEventListener('popstate', () => row.focus());
      p.el('make-report').focus();
      if (box === 'report') await p.openReport();
      else p.win.showError('x');
      p.frame();
      assert.ok(p.el('main-content').inert, 'the view can\'t take focus under it');
      p.back();
      assert.ok(!p.errorOpen() && !p.doc.querySelector('.report-error-modal'), 'it is closed');
      p.frame();
      focusIs(p, 'unpair', 'where the view put it');
    });
  }

  // ---- a view's own dialog is as it was

  await test("a view's single dialog: its own focus move and its opener's return are unchanged", async () => {
    const p = makePage();
    const dialog = p.el('view-dialog');
    p.el('view-open').focus();
    dialog.style.display = 'block';
    p.el('view-save').focus();
    focusIs(p, 'view-save', 'the view moved focus into its dialog before the frame');
    p.frame();
    focusIs(p, 'view-save', 'the layer keeps it there');
    p.el('view-first').focus();
    p.el('view-save').focus();
    dialog.style.display = 'none';
    p.frame();
    focusIs(p, 'view-open', 'closing returns to its opener');
    dialog.style.display = 'block';
    p.frame();
    focusIs(p, 'view-first', 'opened afresh, it starts at its first control');
  });

  await test("the error over a view's dialog closes back to the control that had focus in it", async () => {
    const p = makePage();
    const dialog = p.el('view-dialog');
    p.el('view-open').focus();
    dialog.style.display = 'block';
    p.frame();
    p.el('view-save').focus();
    p.win.showError('x');
    p.frame();
    assert.ok(p.el('errorModal').hasAttribute('data-convey-active-dialog'), 'the error is on top');
    p.key('Escape');
    assert.ok(dialog.style.display === 'block', "one Escape leaves the view's dialog open");
    focusIs(p, 'view-save', "back on save in the view's dialog");
  });

  // ---- the diagnostic console, the review's opener

  for (const [how, close] of [
    ['cancel', (p, modal) => modal.querySelector('.report-error-actions button').click()],
    ['Escape', (p) => p.key('Escape')],
    ['a click on its backdrop', (p, modal) => modal.click()],
  ]) {
    await test(`a review sent from the console, closed by ${how}, comes back to the console's send`, async () => {
      const p = makePage({ console: true });
      const api = p.win.convey.diagnosticConsole;
      api.push({ severity: 'error', source: 'js', summary: 'something on this page didn\'t work.', detail: { message: 'x' } });
      api.open();
      const root = p.el('diagnostic-console');
      assert.ok(root.classList.contains('visible'), 'the console is open');
      const send = root.querySelector('[data-diagnostic-send]');
      assert.ok(send, 'the entry has its send button');
      send.click();
      await settle();
      const modal = p.doc.querySelector('.report-error-modal');
      assert.ok(modal, 'the review opened');
      p.frame();
      assert.ok(root.hasAttribute('inert'), 'the console is inert under the review');
      modal.querySelector('#report-error-recent').click();
      assert.ok(root.classList.contains('visible'), 'a click inside the review leaves the console open');
      close(p, modal);
      assert.ok(!p.doc.querySelector('.report-error-modal'), 'the review is gone');
      assert.ok(root.classList.contains('visible'), 'the console is still open');
      const at = p.doc.activeElement;
      assert.ok(at.hasAttribute && at.hasAttribute('data-diagnostic-send'), `focus back on send, not ${at.id || at.tagName}`);
    });
  }

  // ---- a notice's countdown waits while a dialog is open

  const LIFE = 10000;
  const receipt = (p, extra = {}) => p.notices().show(Object.assign({
    app: 'entities', icon: 'trash-2', title: 'deleted', message: 'one entity',
    autoDismiss: LIFE, buttons: [{ label: 'recover', onClick() {} }],
  }, extra));
  const up = (p, id) => p.notices()._stack.some((n) => n.id === id);
  const barPaused = (p, id) => {
    const bar = p.card(id) && p.card(id).querySelector('.notification-countdown');
    return Boolean(bar && bar.style.animationPlayState === 'paused');
  };
  // A view's dialog as a view opens one: shown, then its first control focused.
  const openView = (p) => { p.showDialog('view-dialog'); p.el('view-first').focus(); };

  await test("a receipt up when a view's dialog opens waits under it, drawn paused, and starts when it closes", async () => {
    const p = makePage({ notices: true });
    const id = receipt(p);
    p.tick(2000);
    openView(p);
    p.frame();
    p.tick(LIFE * 2);
    assert.ok(up(p, id), 'still up after twice its life under the dialog');
    assert.ok(barPaused(p, id), 'its bar is drawn paused');
    p.hideDialog('view-dialog');
    p.frame();
    p.tick(LIFE - 100);
    assert.ok(up(p, id), 'it starts again with its whole life');
    p.tick(200);
    assert.ok(!up(p, id), 'then it goes');
  });

  await test('under two stacked dialogs it starts only when the last one closes', async () => {
    const p = makePage({ notices: true });
    const id = receipt(p);
    openView(p);
    p.frame();
    await p.openReport();
    p.frame();
    p.tick(LIFE * 2);
    p.key('Escape');
    assert.ok(!p.doc.querySelector('.report-error-modal'), 'the review is closed');
    p.frame();
    p.tick(LIFE * 2);
    assert.ok(up(p, id), "still waiting: the view's dialog is open");
    p.hideDialog('view-dialog');
    p.frame();
    p.tick(LIFE + 100);
    assert.ok(!up(p, id), 'started when the last one closed, then gone');
  });

  for (const [when, open] of [
    ["before the layer's frame (a dialog that focuses itself)", (p) => { openView(p); }],
    ["at the layer's frame (the layer moves focus in)", (p) => { p.showDialog('view-dialog'); p.frame(); }],
  ]) {
    await test(`a focused receipt that a dialog's opening sends focusout ${when} waits`, async () => {
      const p = makePage({ notices: true });
      const id = receipt(p);
      p.card(id).focus();
      p.tick(LIFE * 2);
      assert.ok(up(p, id), 'focus pauses it, as today');
      open(p);
      assert.ok(!p.card(id).matches(':focus-within'), 'the opening took focus out of the card');
      p.frame();
      p.tick(LIFE * 2);
      assert.ok(up(p, id), 'still up under the dialog');
      assert.ok(barPaused(p, id), 'drawn paused');
      p.hideDialog('view-dialog');
      p.frame();
      assert.ok(p.card(id).matches(':focus-within'), 'the close gives focus back to the card');
      p.tick(LIFE * 2);
      assert.ok(up(p, id), 'paused while focus is in it, as today');
      p.el('make-report').focus();
      p.tick(LIFE + 100);
      assert.ok(!up(p, id), 'its focusout starts it');
    });
  }

  await test("a hovered receipt that a dialog's opening sends mouseleave waits, and starts on close", async () => {
    const p = makePage({ notices: true });
    const id = receipt(p);
    p.hover(p.card(id));
    p.tick(LIFE * 2);
    assert.ok(up(p, id), 'the pointer pauses it, as today');
    openView(p);
    p.frame();
    p.hover(null); // the scrim lands under the pointer
    p.tick(LIFE * 2);
    assert.ok(up(p, id), 'still up under the dialog');
    p.hideDialog('view-dialog');
    p.frame();
    p.tick(LIFE + 100);
    assert.ok(!up(p, id), 'it started when the dialog closed');
  });

  await test('a receipt with the pointer back on it when the dialog closes stays paused until the pointer leaves', async () => {
    const p = makePage({ notices: true });
    const id = receipt(p);
    p.hover(p.card(id));
    openView(p);
    p.frame();
    p.hover(null);
    p.tick(LIFE * 2);
    p.doc.hovered = p.card(id); // the pointer is over it as the scrim goes
    p.hideDialog('view-dialog');
    p.frame();
    p.tick(LIFE * 2);
    assert.ok(up(p, id), 'paused while the pointer is on it');
    p.hover(null);
    p.tick(LIFE + 100);
    assert.ok(!up(p, id), 'its mouseleave starts it');
  });

  await test('a receipt with focus given back into it when the review closes stays paused until focus leaves', async () => {
    const p = makePage({ notices: true });
    const id = receipt(p);
    const recover = p.card(id).querySelector('.notification-action');
    recover.focus();
    await p.openReport();
    p.frame();
    p.tick(LIFE * 2);
    p.key('Escape');
    p.frame();
    assert.ok(p.doc.activeElement === recover, 'focus is back on recover');
    p.tick(LIFE * 2);
    assert.ok(up(p, id), 'paused while focus is in it');
    p.el('make-report').focus();
    p.tick(LIFE + 100);
    assert.ok(!up(p, id), 'its focusout starts it');
  });

  await test('a receipt that arrives while a dialog is open waits, and starts when it closes', async () => {
    const p = makePage({ notices: true });
    openView(p);
    p.frame();
    const id = receipt(p);
    p.tick(LIFE * 2);
    assert.ok(up(p, id), 'still up');
    assert.ok(barPaused(p, id), 'drawn paused');
    p.hideDialog('view-dialog');
    p.frame();
    p.tick(LIFE - 100);
    assert.ok(up(p, id), 'with its whole life');
    p.tick(200);
    assert.ok(!up(p, id), 'then gone');
  });

  await test("a receipt shown after its confirm hides, before the layer's frame, starts at the frame with its whole life", async () => {
    const p = makePage({ notices: true });
    p.showDialog('confirm-dialog');
    p.el('confirm-yes').focus();
    p.frame();
    p.hideDialog('confirm-dialog');
    const id = receipt(p);
    p.frame();
    p.tick(LIFE - 100);
    assert.ok(up(p, id), 'not cut short');
    p.tick(200);
    assert.ok(!up(p, id), 'and not left waiting');
  });

  await test("a receipt shown after its confirm hides, over a view's dialog still open, waits for that one", async () => {
    const p = makePage({ notices: true });
    openView(p);
    p.frame();
    p.showDialog('confirm-dialog');
    p.el('confirm-yes').focus();
    p.frame();
    p.hideDialog('confirm-dialog');
    const id = receipt(p);
    p.frame();
    p.tick(LIFE * 2);
    assert.ok(up(p, id), "waiting: the view's dialog is still open");
    p.hideDialog('view-dialog');
    p.frame();
    p.tick(LIFE + 100);
    assert.ok(!up(p, id), 'started when it closed');
  });

  await test('a receipt updated by its key while it waits keeps waiting, and starts on close', async () => {
    const p = makePage({ notices: true });
    openView(p);
    p.frame();
    const id = receipt(p, { key: 'delete-1' });
    p.tick(3000);
    assert.ok(receipt(p, { key: 'delete-1', message: 'two entities' }) === id, 'the same notice, updated');
    p.tick(LIFE * 2);
    assert.ok(up(p, id), 'still waiting');
    p.hideDialog('view-dialog');
    p.frame();
    p.tick(LIFE + 100);
    assert.ok(!up(p, id), 'started on close');
  });

  await test("other changes to <body>'s classes neither hold nor restart a countdown", async () => {
    const p = makePage({ notices: true });
    const id = receipt(p);
    p.tick(5000);
    p.doc.body.classList.add('presenting');
    p.doc.body.classList.remove('presenting');
    p.tick(5100);
    assert.ok(!up(p, id), 'gone on time: not held, not restarted');
    openView(p);
    p.frame();
    const held = receipt(p);
    p.doc.body.classList.add('presenting');
    p.doc.body.classList.remove('presenting');
    p.tick(LIFE * 2);
    assert.ok(up(p, held), 'still waiting under the dialog');
  });

  await test('the notices watch <body> with one observer for the life of the page', async () => {
    const p = makePage({ notices: true });
    const before = p.observers();
    for (let i = 0; i < 5; i += 1) {
      const id = receipt(p);
      openView(p);
      p.frame();
      p.hideDialog('view-dialog');
      p.frame();
      p.notices().dismiss(id);
    }
    assert.ok(p.observers() === before + 1, `observers ${before} → ${p.observers()}, expected one more`);
  });

  // Nothing else moves.

  await test('with no dialog, a receipt goes at the end of its life', async () => {
    const p = makePage({ notices: true });
    const id = receipt(p);
    p.tick(LIFE - 100);
    assert.ok(up(p, id), 'up before');
    p.tick(200);
    assert.ok(!up(p, id), 'gone after');
  });

  await test('with no dialog, hover and focus pause it and their end starts its whole life again', async () => {
    const p = makePage({ notices: true });
    const id = receipt(p);
    p.tick(5000);
    p.hover(p.card(id));
    p.tick(LIFE * 2);
    p.hover(null);
    p.tick(LIFE - 100);
    assert.ok(up(p, id), 'a whole life after the pointer left');
    p.card(id).focus();
    p.tick(LIFE * 2);
    p.el('make-report').focus();
    p.tick(LIFE - 100);
    assert.ok(up(p, id), 'a whole life after focus left');
    p.tick(200);
    assert.ok(!up(p, id), 'then gone');
  });

  await test('only a notice that asks for it shows its whole message', async () => {
    const p = makePage({ notices: true });
    const whole = (options) => p.card(p.notices().show({ title: 'saved', message: 'why', ...options }))
      .classList.contains('notification-card--whole');
    assert.ok(whole({ whole: true }), 'asked for');
    assert.ok(!whole({}), 'not asked for');
  });

  await test('a notice dismissed while a dialog is open is gone, with no timer left behind', async () => {
    const p = makePage({ notices: true });
    const id = receipt(p);
    openView(p);
    p.frame();
    p.notices().dismiss(id);
    assert.ok(!up(p, id), 'gone');
    p.hideDialog('view-dialog');
    p.frame();
    assert.ok(Object.keys(p.notices()._dismissTimers).length === 0, 'no timer');
    assert.ok(p.notices().count() === 0, 'nothing came back');
  });

  await test('what a notice says next has all of its time, and its own', async () => {
    for (const [what, again] of [
      ['another receipt', (p, id, did) => receipt(p, { key: 'k', title: 'restored', autoDismiss: 8000, buttons: [{ label: 'undo', onClick: () => did.push('second') }] })],
      ['update()', (p, id, did) => p.notices().update(id, { title: 'restored', buttons: [{ label: 'undo', onClick: () => did.push('second') }] })],
    ]) {
      const p = makePage({ notices: true });
      const did = [];
      const id = receipt(p, { key: 'k', title: 'removed', autoDismiss: 8000, buttons: [{ label: 'undo', onClick: () => did.push('first') }] });
      p.tick(7000);
      again(p, id, did);
      assert.ok(!barPaused(p, id), `${what}: its time runs`);
      p.tick(7900);
      assert.ok(up(p, id) && p.card(id).querySelector('.notification-title').textContent === 'restored', `${what}: not gone with the first`);
      p.card(id).querySelector('.notification-action').onclick({ preventDefault() {}, stopPropagation() {} });
      assert.deepStrictEqual(did, ['second'], what);
      const next = receipt(p, { key: 'k', title: 'removed', autoDismiss: 8000 });
      p.tick(7000);
      again(p, next, did);
      p.tick(8100);
      assert.ok(!up(p, next), `${what}: and gone after its own time`);
    }
  });

  await test('one that is said again without a time stays, and one that gets a time goes', async () => {
    const p = makePage({ notices: true });
    const id = receipt(p, { key: 'k' });
    p.tick(LIFE - 1000);
    p.notices().show({ app: 'entities', title: "couldn't delete", key: 'k' });
    p.tick(LIFE * 2);
    assert.ok(up(p, id) && !p.card(id).querySelector('.notification-countdown'), 'a failure stays, with no time shown');
    receipt(p, { key: 'k' });
    assert.ok(p.card(id).querySelector('.notification-countdown') && !barPaused(p, id), 'its time shows, and runs');
    p.tick(5000);
    p.hover(p.card(id));
    p.tick(LIFE * 2);
    assert.ok(up(p, id), 'the pointer stops it, as on any other');
    p.hover(null);
    p.tick(LIFE - 100);
    assert.ok(up(p, id), 'then all of it again');
    p.tick(200);
    assert.ok(!up(p, id), 'then gone');
  });

  await test('the time of what comes during a press runs once the pointer is off it', async () => {
    for (const how of ['pointer', 'finger']) for (const key of ['the same', 'another']) for (const first of [LIFE, 0]) for (const ends of ['on x', 'beside it']) {
      const name = `${how}, ${key}, ${first ? 'timed' : 'one that stays'}, ${ends}`;
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      if (how === 'finger') p.win.matchMedia = (query) => ({ matches: query === '(hover: none)' });
      p.doc.pressed = true;
      const old = receipt(p, { title: 'first', key: 'k', autoDismiss: first });
      p.tick(500);
      const on = p.card(old).querySelector('.notification-close');
      const by = (type, at = on) => p.doc.dispatch(at, { type, pointerType: how === 'finger' ? 'touch' : 'mouse', button: 0, bubbles: true });
      if (how === 'pointer') p.hover(p.card(old));
      by('pointerdown');
      const id = receipt(p, { title: 'second', key: key === 'another' ? 'l' : 'k' });
      p.tick(1500);
      if (ends === 'on x') {
        by('pointerup');
        on.click();
      } else {
        if (how === 'pointer') p.hover(null);
        // Held on, away from it: the card still says the old, so the new has no time yet.
        if (key === 'the same') p.tick(5000);
        by('pointerup', p.doc.body);
      }
      // A finger that has gone can leave the browser saying it is still there.
      if (how === 'finger') p.doc.hovered = on;
      p.tick(1000);
      const card = p.card(id);
      assert.ok(card && card.querySelector('.notification-title').textContent === 'second', `${name}: the new one is there`);
      if (how === 'pointer' && ends === 'on x') {
        // It has come under the pointer, which stops it until it leaves.
        p.hover(card);
        p.tick(LIFE * 2);
        assert.ok(up(p, id), `${name}: the pointer is on it`);
        p.hover(null);
      }
      p.tick(LIFE - 3000);
      assert.ok(up(p, id), `${name}: it has its time`);
      p.tick(3100);
      assert.ok(!up(p, id), `${name}: and goes by itself`);
    }
  });

  await test('one that is closed while they are out of sight isn\'t seen going', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const [a, b] = ['a', 'b'].map((title) => receipt(p, { title, autoDismiss: 0 }));
    p.tick(500);
    openView(p);
    p.frame();
    p.notices().dismiss(b);
    assert.strictEqual(page.center.querySelectorAll('.notification-card--dismissing').length, 0);
    assert.ok(p.notices()._card(a));
  });

  await test('a waiting receipt whose autoDismiss a key update cleared does not start on close', async () => {
    const p = makePage({ notices: true });
    openView(p);
    p.frame();
    const id = receipt(p, { key: 'k3' });
    p.notices().show({ app: 'entities', title: 'deleting', key: 'k3' });
    p.hideDialog('view-dialog');
    p.frame();
    p.tick(LIFE * 2);
    assert.ok(up(p, id), 'it stays, as a notice with no autoDismiss does');
  });

  await test('real websocket reconnect modal takes top focus over error box and report dialog, takes Escape for itself, keeps focus on try now, and restores on reconnect', async () => {
    const p = makePage({ notices: true });
    const { sources, probeResolvers } = liveStream(p);

    // Connect initially, then open both the error box and the report-error dialog underneath.
    sources[0].open();
    sources[0].send('continuity', { state: 'connected' });
    p.win.showError('something failed');
    const reportModal = await p.openReport();
    p.frame();
    assert.ok(reportModal.hasAttribute('data-convey-active-dialog'), 'report dialog starts on top');

    // Drop the SSE link, fail the first probes, then press something, so modal opens in waiting state with try now enabled.
    sources[0].error(true);
    while (probeResolvers.length) probeResolvers.shift().reject(new TypeError('offline'));
    await settle();
    p.tick(2000);
    while (probeResolvers.length) probeResolvers.shift().reject(new TypeError('offline'));
    await settle();
    p.tick(3000);
    p.frame();
    assert.strictEqual(p.el('reconnect-modal'), null, 'nothing opens by itself');
    let givenUp = 0;
    const press = () => {
      p.win.appEvents.want(() => { givenUp += 1; });
      p.tick(400);
      p.frame();
      return p.el('reconnect-modal');
    };

    let reconnect = press();
    assert.ok(reconnect, 'websocket.js mounted #reconnect-modal for the press');
    assert.ok(reconnect.hasAttribute('data-convey-active-dialog'), 'reconnect modal becomes active top dialog');
    assert.ok(!reportModal.hasAttribute('data-convey-active-dialog'), 'report dialog yields active marker');
    assert.strictEqual(reportModal.inert, true, 'underlying report dialog is inert');
    assert.strictEqual(p.el('errorModal').inert, true, 'underlying error box is inert');
    assert.strictEqual(p.el('app-rail').inert, true, 'rail is inert');
    assert.strictEqual(p.el('main-content').inert, true, 'workspace is inert');

    assert.strictEqual(p.doc.activeElement, reconnect.querySelector('.reconnect-modal-try-now'), 'focus moves to try now control');

    // Escape gives up the press, and must NOT dismiss the report dialog or the error box underneath.
    p.key('Escape');
    p.frame();
    assert.strictEqual(p.el('reconnect-modal'), null, 'Escape closes the reconnect modal');
    assert.strictEqual(givenUp, 1);
    assert.ok(p.doc.querySelector('.report-error-modal'), 'Escape does not close underlying report dialog');
    assert.strictEqual(p.errorOpen(), true, 'Escape does not close underlying error box');

    assert.ok(reportModal.hasAttribute('data-convey-active-dialog'), 'report dialog is on top again');

    // Clicking try now disables the button and moves focus onto the modal container rather than dropping to BODY.
    reconnect = press();
    const tryBtn = reconnect.querySelector('.reconnect-modal-try-now');
    assert.ok(!tryBtn.disabled, 'try now button enabled while waiting');
    tryBtn.click();
    assert.strictEqual(tryBtn.disabled, true, 'try now disables while probing');
    assert.strictEqual(p.doc.activeElement, reconnect, 'focus stays on reconnect modal instead of dropping to body');

    // Probe succeeds and stream reconnects -> reconnect modal closes and report dialog regains focus cleanly.
    probeResolvers.shift().resolve({ ok: true, status: 200 });
    await settle();
    const nextStream = sources[sources.length - 1];
    nextStream.open();
    nextStream.send('continuity', { state: 'connected' });
    p.frame();

    assert.strictEqual(p.el('reconnect-modal'), null, 'reconnect modal removed on reconnect');
    assert.ok(reportModal.hasAttribute('data-convey-active-dialog'), 'report dialog regains top dialog');
    assert.strictEqual(reportModal.inert, false, 'report dialog is interactive again');
  });

  // Loses the stream, with something pressed, until the reconnect layer is up, and brings it back.
  async function loseStream(p, { sources, probeResolvers }) {
    sources.at(-1).error(true);
    for (const ms of [2000, 3100]) {
      while (probeResolvers.length) probeResolvers.shift().reject(new TypeError('offline'));
      await settle();
      p.tick(ms);
    }
    p.win.appEvents.want(() => {});
    p.tick(400);
    p.frame();
    assert.ok(p.el('reconnect-modal').hasAttribute('data-convey-active-dialog'), 'control: the reconnect layer is up');
  }
  async function returnStream(p, { sources, probeResolvers }, later = 0) {
    p.el('reconnect-modal').querySelector('.reconnect-modal-try-now').click();
    // The dialog goes as soon as this is answered.
    if (later) p.tick(later);
    probeResolvers.shift().resolve({ ok: true, status: 200 });
    await settle();
    sources.at(-1).open();
    sources.at(-1).send('continuity', { state: 'connected' });
    p.frame();
    assert.strictEqual(p.el('reconnect-modal'), null, 'control: the reconnect layer is gone');
  }

  await test('what is drawn over a page that can\'t reach the journal asks for no file', () => {
    const css = fs.readFileSync(path.join(staticDir, 'app.css'), 'utf8').replace(/\/\*[\s\S]*?\*\//g, '');
    const rules = css.match(/[^{}]*\.(?:reconnect-|move-notice)[^{}]*\{[^{}]*\}/g);
    assert.ok(rules.length > 30, 'positive control: the rules are found');
    assert.deepStrictEqual(rules.filter((rule) => /url\(|--font-display|Comfortaa/.test(rule)), []);
  });

  await test('the reconnect layer gives focus back without moving the page to it', async () => {
    const p = makePage({ notices: true });
    const stream = liveStream(p);
    stream.sources[0].open();
    stream.sources[0].send('continuity', { state: 'connected' });
    p.el('unpair').focus();
    p.doc.broughtIntoView = null; // the reader has scrolled away from it since
    await loseStream(p, stream);
    await returnStream(p, stream);
    focusIs(p, 'unpair', 'after the reconnect');
    assert.ok(p.doc.broughtIntoView !== p.el('unpair'), 'the page stays where the reader left it');
  });

  await test('any other dialog still brings its opener into view, one the reconnect layer covered included', async () => {
    const p = makePage({ notices: true });
    const stream = liveStream(p);
    stream.sources[0].open();
    stream.sources[0].send('continuity', { state: 'connected' });
    p.el('unpair').focus();
    p.win.showError('x');
    p.frame();
    p.doc.broughtIntoView = null;
    await loseStream(p, stream);
    await returnStream(p, stream);
    assert.ok(p.doc.activeElement.classList.contains('close'), 'focus is back in the error box');
    p.key('Escape');
    focusIs(p, 'unpair', 'after the error box');
    assert.ok(p.doc.broughtIntoView === p.el('unpair'), 'and it is in view');
  });

  await test('Escape with a question stacked above report-error closes only the question, not the report dialog', async () => {
    const p = makePage({ notices: true });
    const held = () => p.doc.body.classList.contains('has-managed-dialog');
    assert.ok(!held());
    const reportModal = await p.openReport();
    p.frame();
    assert.ok(held());
    const pending = p.win.SolQuestion.ask({ message: 'confirm?', action: 'yes' });
    p.frame();
    assert.ok(held());
    const question = p.doc.querySelector('.convey-question');
    assert.ok(question && question.hasAttribute('data-convey-active-dialog'), 'question is active top dialog');

    // report-error registered a document-capture keydown handler before SolQuestion's bubble handler;
    // its active-dialog guard must keep reportModal open while SolQuestion handles Escape.
    p.key('Escape');
    p.frame();
    assert.strictEqual(await pending, null, 'question cancelled by Escape');
    assert.ok(p.doc.querySelector('.report-error-modal'), 'underlying report dialog stayed open');
    assert.ok(reportModal.hasAttribute('data-convey-active-dialog'), 'report dialog regains active marker');
    assert.ok(held(), 'the page is still held under the report');
    p.key('Escape');
    p.frame();
    assert.ok(!held(), 'the last dialog released the page');
  });

  // ---- a glance (glance.js) and the way back to a task (return.js)

  // A page with a glance's own scripts, the opener in focus, and what is asked of
  // it by name. `given` answers `load` by hand unless the case brings its own.
  function glancePage(host = {}) {
    const p = makePage({ notices: true, glance: host });
    p.el('unpair').focus();
    p.layer = () => p.doc.querySelector('.sol-glance');
    p.part = (name) => p.layer()?.querySelector(`.sol-glance-${name}`) || null;
    p.node = (text) => { const node = p.doc.createElement('p'); node.textContent = text; return node; };
    p.glance = (options = {}) => {
      const asked = [];
      const handle = p.win.SolGlance.open({
        kind: 'person',
        title: 'Mia Torres',
        source: 'meeting',
        empty: 'nothing here',
        load: ({ signal }) => new Promise((resolve, reject) => asked.push({ signal, resolve, reject })),
        ...options,
      });
      return { asked, handle };
    };
    return p;
  }
  // How a handle has ended so far, or null while it is open.
  async function ended(handle) {
    return Promise.race([handle.closed, settle().then(() => null)]);
  }

  await test('a glance opens on close, holds the page still, and shows what was read', async () => {
    const p = glancePage();
    const { asked, handle } = p.glance({ full: { label: 'open it', href: '/app/entities/#mia' } });
    assert.ok(p.doc.activeElement === p.part('close'), 'close has focus before anything is read');
    assert.ok(p.el('main-content').inert, 'the task is inert');
    assert.strictEqual(p.layer().getAttribute('aria-labelledby'), p.part('title').id);
    assert.strictEqual(p.part('title').textContent, 'Mia Torres');
    assert.strictEqual(p.part('source').textContent, 'meeting');
    assert.ok(p.part('body').querySelector('.surface-state--loading'));
    assert.strictEqual(p.part('full').getAttribute('href'), '/app/entities/#mia');
    const node = p.node('met in march');
    asked[0].resolve(node);
    await settle();
    assert.ok(node.parentNode === p.part('body') && p.part('body').children.length === 1, 'the node itself is there, alone');
    const said = p.part('card').children.at(-1);
    assert.deepStrictEqual([said.getAttribute('role'), said.textContent], ['status', 'Mia Torres'], 'its arrival is said');
    assert.ok(p.doc.activeElement === p.part('close'), 'focus did not move');
    assert.strictEqual(await ended(handle), null);
  });

  await test('cancel is right after close and right before the full link, ahead of the content, and the title is repeated last', async () => {
    const p = glancePage();
    const { asked } = p.glance({ full: { label: 'open it', href: '/app/entities/#mia' } });
    asked[0].resolve(p.node('met in march'));
    await settle();
    // With one, a screen reader on an iPhone swipes past the notice (glance.js).
    assert.strictEqual(p.part('full').getAttribute('tabindex'), null);
    const named = p.layer().querySelectorAll('h2, p').filter((node) => node.textContent === 'Mia Torres');
    assert.deepStrictEqual(named.map((node) => node.getAttribute('role')), [null, 'status']);
    const order = p.part('card').children;
    assert.deepStrictEqual(order, [p.part('head'), p.part('foot'), p.part('body'), named[1]], 'close, the foot, the content, and the title again after all of it');
    assert.deepStrictEqual(p.part('foot').children, [p.part('told'), p.part('full')], 'cancel, then the link');
  });

  for (const how of ['close', 'Escape', 'backdrop', 'code']) {
    for (const state of ['loading', 'failed', 'empty', 'ready']) {
      await test(`a glance that is ${state} goes by ${how}, once, back to its opener`, async () => {
        const p = glancePage();
        const heard = [];
        p.doc.addEventListener('keydown', (event) => heard.push(event.key));
        p.doc.addEventListener('click', () => heard.push('click'));
        const { asked, handle } = p.glance();
        if (state === 'failed') asked[0].reject(new Error('no'));
        if (state === 'empty') asked[0].resolve(null);
        if (state === 'ready') asked[0].resolve(p.node('x'));
        await settle();
        const layer = p.layer();
        if (how === 'close') p.part('close').click();
        if (how === 'Escape') p.key('Escape');
        if (how === 'code') handle.close();
        if (how === 'backdrop') {
          p.doc.dispatch(layer, { type: 'pointerdown', bubbles: true });
          layer.click();
        }
        assert.strictEqual(await ended(handle), 'closed');
        assert.ok(p.layer() === null && layer.children.length === 0, 'gone, and emptied');
        assert.ok(!p.el('main-content').inert && p.win.SolGlance.current() === null);
        focusIs(p, 'unpair', how);
        assert.deepStrictEqual(heard, [], 'the view underneath heard none of it');
      });
    }
  }

  await test('text let go outside the card, or a press on its words, leaves a glance open', async () => {
    const p = glancePage();
    const { asked, handle } = p.glance();
    const node = p.node('a passage');
    asked[0].resolve(node);
    await settle();
    p.doc.dispatch(node, { type: 'pointerdown', bubbles: true });
    p.doc.dispatch(p.layer(), { type: 'click', bubbles: true });
    assert.strictEqual(await ended(handle), null, 'a selection that ends on the backdrop');
    const heard = [];
    p.doc.addEventListener('click', (event) => heard.push(event.target.tagName));
    node.click();
    assert.ok(p.layer().contains(p.doc.activeElement), 'focus stays in the glance');
    p.part('body').append(p.doc.createElement('button'));
    p.part('body').querySelector('button').click();
    assert.deepStrictEqual(heard, ['BUTTON'], 'only a control in it reaches the page');
  });

  await test('keys pressed with focus on nothing go to the glance, not the view', async () => {
    const p = glancePage();
    const heard = [];
    p.doc.addEventListener('keydown', (event) => heard.push(event.key));
    const { handle } = p.glance();
    p.doc.focused = p.doc.body;
    p.key(']');
    assert.strictEqual(await ended(handle), null);
    p.key('Escape');
    assert.strictEqual(await ended(handle), 'closed');
    assert.deepStrictEqual(heard, []);
    p.key(']');
    assert.deepStrictEqual(heard, [']'], 'and the view has them again after');
  });

  await test('a failed read says so and tries the read again, with focus kept inside', async () => {
    const p = glancePage();
    const { asked } = p.glance();
    asked[0].reject(new Error('the journal said no'));
    await settle();
    assert.ok(p.part('body').querySelector('.surface-state--error'));
    const heard = [];
    p.doc.addEventListener('click', () => heard.push('click'));
    const retry = p.part('body').querySelector('.surface-state-retry');
    const scrolled = [];
    retry.scrollIntoView = ({ block }) => scrolled.push(block);
    retry.focus();
    assert.deepStrictEqual(scrolled, ['center'], 'keyboard focus clears the sticky ends of the card');
    retry.click();
    assert.strictEqual(asked.length, 2, 'the read runs again');
    assert.ok(asked[0].signal.aborted && !asked[1].signal.aborted, 'as an attempt of its own');
    assert.ok(p.doc.activeElement === p.part('close'));
    assert.deepStrictEqual(heard, []);
    asked[1].resolve(p.node('here'));
    await settle();
    assert.strictEqual(p.part('body').textContent, 'here');
  });

  await test('an answer from an attempt that is over draws nothing', async () => {
    for (const how of ['close', 'lock', 'another']) {
      const p = glancePage();
      const { asked, handle } = p.glance();
      const body = p.part('body');
      if (how === 'close') handle.close();
      if (how === 'lock') p.win.dispatchEvent({ type: 'sol-dashboard-pin-needed' });
      if (how === 'another') p.glance({ title: 'the next' });
      asked[0].resolve({ node: p.node('late'), title: 'late' });
      await settle();
      assert.ok(!body.textContent.includes('late'), `${how}: not in the one that ended`);
      assert.ok(!(p.layer()?.textContent || '').includes('late'), `${how}: nor in what is there now`);
    }
  });

  await test('a glance is named from the start and takes the words that come with the answer', async () => {
    const p = glancePage();
    const { asked } = p.glance({ title: undefined, source: undefined });
    assert.strictEqual(p.part('title').textContent, 'person', 'its kind names it until then');
    assert.ok(p.part('kind').hidden && p.part('source').hidden && p.part('full').hidden);
    asked[0].resolve({ node: p.node('x'), title: 'standup', source: 'laptop', full: { label: 'open it', href: '/app/memories/20260309' } });
    await settle();
    assert.strictEqual(p.part('title').textContent, 'standup');
    assert.strictEqual(p.part('kind').textContent, 'person');
    assert.ok(!p.part('kind').hidden && !p.part('source').hidden && !p.part('full').hidden);
    assert.strictEqual(p.part('full').getAttribute('href'), '/app/memories/20260309');
  });

  await test('the opener is found again in a list that was drawn again, and the view has focus if it is gone', async () => {
    const p = glancePage();
    const { handle } = p.glance({ opener: () => p.el('make-report') });
    assert.ok(p.win.SolGlance.current().opener === p.el('make-report'), 'as an element, for the place that is saved');
    handle.close();
    focusIs(p, 'make-report', 'the one there now');
    const gone = p.el('unpair');
    const second = p.glance({ opener: gone });
    gone.remove();
    second.handle.close();
    focusIs(p, 'main-content', 'no opener left');
  });

  await test('one opened from a glance takes its place, and closing it goes back to the task', async () => {
    let holds = 0;
    let releases = 0;
    const p = glancePage({ solRouter: { holdBack: () => { holds += 1; return () => { releases += 1; }; } } });
    const first = p.glance();
    const second = p.glance({ title: 'the next', opener: p.part('close') });
    assert.strictEqual(await ended(first.handle), 'left');
    assert.strictEqual(p.doc.querySelectorAll('.sol-glance').length, 1);
    assert.ok(p.doc.activeElement === p.part('close'));
    assert.deepStrictEqual([holds, releases], [1, 0], 'one step for Back between them');
    second.handle.close();
    focusIs(p, 'unpair', 'the task');
    assert.deepStrictEqual([holds, releases], [1, 1]);
  });

  await test('a glance over the view\'s own dialog goes back to the control in it', async () => {
    const p = glancePage();
    p.showDialog('view-dialog');
    p.frame();
    p.el('view-save').focus();
    const { handle } = p.glance();
    assert.ok(p.el('main-content').inert);
    handle.close();
    p.frame();
    assert.ok(p.el('view-dialog').hasAttribute('data-convey-active-dialog'), 'the dialog is still open');
    focusIs(p, 'view-save', 'its control');
  });

  for (const over of ['question', 'error box', 'report']) {
    await test(`Back closes the ${over} over a glance, and the next one the glance`, async () => {
      let back = null;
      let holds = 0;
      const p = glancePage({
        solRouter: { tookBack: () => true, holdBack: (fn) => { holds += 1; back = fn; return () => { back = null; }; } },
        routerHears: () => { const fn = back; back = null; fn?.(); }
      });
      const { handle } = p.glance();
      const answer = over === 'question' ? p.win.SolQuestion.ask({ message: 'leave?', action: 'leave' }) : null;
      if (over === 'error box') p.win.showError('no');
      if (over === 'report') await p.openReport();
      p.frame();
      const open = () => !p.layer().hasAttribute('data-convey-active-dialog');
      assert.ok(open(), 'it is on top');
      p.back();
      if (answer) assert.strictEqual(await answer, null);
      p.frame();
      assert.ok(!open() && !p.errorOpen() && !p.doc.querySelector('.report-error-modal'), 'it is gone');
      assert.strictEqual(await ended(handle), null, 'the glance is still there');
      assert.strictEqual(holds, 2, 'and has the next Back');
      p.back();
      assert.strictEqual(await ended(handle), 'closed');
      focusIs(p, 'unpair', 'the opener');
      assert.strictEqual(back, null);
    });
  }

  await test('a glance and its late answer are gone once the journal or the access is another', async () => {
    const p = glancePage();
    const { asked, handle } = p.glance();
    const layer = p.layer();
    p.win.dispatchEvent({ type: 'sol-dashboard-journal-left' });
    assert.ok(p.layer() === null && asked[0].signal.aborted);
    assert.strictEqual(await ended(handle), 'locked');
    asked[0].resolve(p.node('late'));
    await settle();
    assert.ok(!layer.textContent.includes('late'));
    p.doc.focused = p.doc.body;
    p.win.dispatchEvent({ type: 'sol-dashboard-unlocked' });
    focusIs(p, 'BODY', 'the task it was opened from is over too');
  });

  await test('a lock empties a glance at once, and the short cover of a move doesn\'t', async () => {
    const p = glancePage();
    const { asked, handle } = p.glance();
    const player = p.doc.createElement('audio');
    let paused = 0;
    player.pause = () => { paused += 1; };
    asked[0].resolve(player);
    await settle();
    p.win.dispatchEvent({ type: 'sol-dashboard-locked' });
    p.win.dispatchEvent({ type: 'sol-dashboard-unlocked' });
    assert.strictEqual(await ended(handle), null);
    assert.ok(player.parentNode === p.part('body') && paused === 0, 'the player was left alone');
    p.win.dispatchEvent({ type: 'sol-dashboard-locked' });
    p.win.dispatchEvent({ type: 'sol-dashboard-pin-needed' });
    assert.ok(p.layer() === null && !player.isConnected && paused === 1, 'gone in the same turn, and quiet');
    assert.strictEqual(await ended(handle), 'locked');
    p.doc.focused = p.doc.body;
    p.win.dispatchEvent({ type: 'sol-dashboard-unlocked' });
    focusIs(p, 'unpair', 'after the unlock');
    assert.ok(p.layer() === null, 'and it doesn\'t come back');
  });

  await test('Tab goes through a player\'s own controls, and wraps at the page\'s', async () => {
    const p = glancePage();
    const { asked } = p.glance();
    const player = p.doc.createElement('audio');
    player.setAttribute('controls', '');
    player.pause = () => {};
    asked[0].resolve(player);
    await settle();
    assert.ok(!p.key('Tab').defaultPrevented, 'from close, on to the player');
    player.focus();
    assert.ok(p.doc.activeElement === player);
    assert.ok(!p.key('Tab').defaultPrevented, 'the player has the next stop');
    player.remove();
    p.part('close').focus();
    assert.ok(p.key('Tab').defaultPrevented, 'with none, focus wraps');
  });

  await test('a glance goes with its view, or a move inside it, and never takes the move\'s focus', async () => {
    const p = glancePage();
    const view = new AbortController();
    const { handle } = p.glance({ signal: view.signal });
    view.abort();
    assert.strictEqual(await ended(handle), 'left');
    p.tick(0);
    focusIs(p, 'BODY', 'the next view places focus');
    const late = p.glance({ signal: view.signal });
    assert.ok(p.layer() === null, 'none opens for a view that has gone');
    assert.strictEqual(await ended(late.handle), 'left');

    p.el('unpair').focus();
    const inside = p.glance({ signal: new AbortController().signal });
    p.doc.dispatch(p.win, { type: 'hashchange' });
    assert.strictEqual(await ended(inside.handle), 'left');
    p.tick(0);
    focusIs(p, 'main-content', 'nothing else placed it');
  });

  await test('a full open leaves the glance until it commits, and closing gives that open up', async () => {
    const p = glancePage();
    const go = (job) => p.win.solMoves.run({ to: { view: 'entities' } }, job);
    const { handle } = p.glance();
    let move;
    let ends;
    const failing = go((held) => { move = held; return new Promise((_, reject) => { ends = reject; }); });
    await settle();
    p.tick(2000);
    const notice = p.el('move-notice');
    assert.ok(p.part('foot').contains(notice), 'how it is going is said by the link that started it');
    ends(new Error('no'));
    assert.strictEqual(await failing, 'failed');
    assert.strictEqual(await ended(handle), null, 'one that failed leaves the glance');
    assert.ok(p.part('foot').contains(p.el('move-notice')));
    p.tick(200);
    const closes = p.layer().querySelectorAll('[data-notice-close]');
    assert.strictEqual(closes.length, 1, 'the notice\'s own close is marked, for the stylesheet to leave out here');

    const again = go((held) => {
      move = held;
      return new Promise((_, reject) => held.signal.addEventListener('abort', () => reject(held.signal.reason)));
    });
    await settle();
    handle.close();
    assert.ok(move.signal.aborted && !move.committed, 'the open is given up');
    assert.strictEqual(await again, 'cancelled');
    assert.ok(!p.el('move-notice'), 'and nothing is left of it');
    focusIs(p, 'unpair', 'the opener');

    const other = p.glance();
    const committed = go(async (held) => { held.commit(); p.win.SolGlance.leave(); });
    assert.strictEqual(await committed, 'committed');
    assert.strictEqual(await ended(other.handle), 'left');
  });

  await test('a move from before the glance goes on without it, and its notice moves in and out', async () => {
    const p = glancePage();
    let move;
    p.win.solMoves.run({ to: { view: 'today' } }, (held) => { move = held; return new Promise(() => {}); });
    await settle();
    p.tick(2000);
    assert.ok(p.el('move-notice').parentNode === p.doc.body);
    const { handle } = p.glance();
    assert.ok(p.layer().contains(p.el('move-notice')), 'its cancel can still be pressed');
    handle.close();
    assert.ok(p.el('move-notice').parentNode === p.doc.body && !move.signal.aborted);
  });

  await test('that a move from before the glance failed is still said after it closes', async () => {
    for (const when of ['before', 'under it']) {
      const p = glancePage();
      let fail;
      const run = p.win.solMoves.run({ to: { view: 'today' }, again() {} }, () => new Promise((_, reject) => { fail = reject; }));
      await settle();
      const early = when === 'before';
      if (early) { fail(new Error('no')); await run; }
      const { handle } = p.glance();
      if (!early) { fail(new Error('no')); await run; }
      assert.ok(p.part('foot').contains(p.el('move-notice')), when);
      handle.close();
      assert.ok(p.el('move-notice')?.parentNode === p.doc.body, `${when}: with its try again`);
    }
  });

  await test('what a full open that failed said goes with its glance', async () => {
    const p = glancePage();
    const { handle } = p.glance();
    await p.win.solMoves.run({ to: { view: 'entities' } }, async () => { throw new Error('no'); });
    p.tick(200);
    p.part('foot').querySelector('button').focus();
    handle.close();
    assert.ok(!p.el('move-notice'));
    focusIs(p, 'unpair', 'the opener');
  });

  await test('closing a glance leaves a move the owner didn\'t ask for', async () => {
    const p = glancePage();
    const { handle } = p.glance();
    let move;
    p.win.solMoves.run({ to: { place: 'today' }, asked: false }, (held) => { move = held; return new Promise(() => {}); });
    await settle();
    handle.close();
    assert.ok(!move.signal.aborted);
  });

  await test('that a change wasn\'t saved is still said after a glance closes or is locked', async () => {
    for (const how of ['close', 'lock']) {
      const p = glancePage();
      const { handle } = p.glance();
      p.win.solMoves.changeStopped();
      assert.ok(p.layer().contains(p.el('move-notice')));
      if (how === 'close') handle.close();
      else p.win.dispatchEvent({ type: 'sol-dashboard-pin-needed' });
      assert.strictEqual(p.el('move-notice')?.getAttribute('data-kind'), 'unsaved', how);
      assert.ok(p.el('move-notice').parentNode === p.doc.body);
    }
  });

  // A sheet a view draws over itself, with a link in it that has focus.
  function sheetOver(p, ...parts) {
    const sheet = p.doc.createElement('div');
    sheet.setAttribute('role', 'dialog');
    sheet.setAttribute('aria-modal', 'true');
    sheet.setAttribute('tabindex', '-1');
    const draw = () => {
      sheet.replaceChildren(...parts);
      const link = p.doc.createElement('a');
      link.setAttribute('href', '/app/memories/20260309');
      sheet.append(link);
      return link;
    };
    const link = draw();
    p.el('main-content').append(sheet);
    p.win.ConveyModalLayer.reconcile();
    link.focus();
    return { sheet, link, draw };
  }

  await test('a slow open from a sheet says so in the sheet, through a redraw, and its cancel ends it', async () => {
    const p = glancePage();
    const { sheet, draw } = sheetOver(p);
    let move;
    const run = p.win.solMoves.run({ to: { view: 'memories' } }, (held) => {
      move = held;
      return new Promise((_, reject) => held.signal.addEventListener('abort', () => reject(held.signal.reason)));
    });
    await settle();
    p.tick(2000);
    assert.ok(p.el('move-notice').parentNode === sheet, 'in the sheet, as the page under it is inert');
    draw();
    assert.ok(!p.el('move-notice'), 'control: the redraw took it away');
    p.win.ConveyModalLayer.reconcile();
    assert.ok(p.el('move-notice').parentNode === sheet, 'back in the sheet');
    p.tick(200);
    p.el('move-notice').querySelector('button').click();
    assert.strictEqual(await run, 'cancelled');
    assert.ok(move.signal.aborted && !p.el('move-notice'));
  });

  await test('a failed open from a sheet says so in the sheet, and its close gives focus back to the link', async () => {
    const p = glancePage();
    const { sheet, link } = sheetOver(p);
    let again = 0;
    await p.win.solMoves.run({ to: { view: 'memories' }, again() { again += 1; } }, async () => { throw new Error('no'); });
    p.tick(200);
    const buttons = p.el('move-notice').querySelectorAll('button');
    assert.ok(p.el('move-notice').parentNode === sheet && buttons.length === 2, 'try again and close');
    buttons[1].focus();
    buttons[1].click();
    assert.ok(!p.el('move-notice') && p.doc.activeElement === link && again === 0);
  });

  await test('an open that fails while its cancel has focus leaves focus on close, and the notice says how tall it is', async () => {
    const p = glancePage();
    const { sheet, link } = sheetOver(p);
    p.frame();
    const height = () => p.doc.documentElement.style.getPropertyValue('--move-notice-height');
    let fail;
    let again = 0;
    const run = p.win.solMoves.run({ to: { view: 'memories' }, again() { again += 1; } }, () => new Promise((_, reject) => { fail = reject; }));
    await settle();
    p.tick(2200);
    const cancel = p.el('move-notice').querySelector('button');
    assert.strictEqual(height(), '48px', 'the sheet can keep clear of it');
    cancel.focus();
    assert.ok(p.doc.activeElement === cancel, 'cancel has focus as it fails');
    fail(new Error('no'));
    await run;
    assert.ok(p.doc.activeElement === p.el('move-notice'), 'a press before close is there does nothing');
    p.tick(200);
    const buttons = p.el('move-notice').querySelectorAll('button');
    assert.ok(buttons.length === 2 && p.doc.activeElement === buttons[1], 'on close, which means what cancel did');
    assert.strictEqual(height(), '96px', 'and of a taller one');
    buttons[1].click();
    assert.ok(!p.el('move-notice') && p.doc.activeElement === link && again === 0);
    assert.ok(sheet.contains(link) && !height(), 'nothing is kept clear once it has gone');
  });

  await test('a notice comes early for who goes through the page in order: after its views, or after a layer\'s own head', async () => {
    const make = (p, home, ...marks) => marks.map((mark) => {
      const node = p.doc.createElement('div');
      if (mark) node.setAttribute('data-notice-after', '');
      home.append(node);
      return node;
    });
    const fail = (p) => p.win.solMoves.run({ to: { view: 'today' } }, async () => { throw new Error('no'); });
    const next = (node) => {
      const all = node.parentNode.children.filter((other) => other.getAttribute('data-notice') !== 'standing');
      return all[all.indexOf(node) + 1];
    };
    {
      const p = glancePage();
      const [views, rest] = make(p, p.doc.body, true, false);
      await fail(p);
      const notice = p.el('move-notice');
      assert.ok(next(views) === notice && next(notice) === rest);
      const [head, body] = make(p, p.doc.createElement('div'), true, false);
      const { sheet } = sheetOver(p, head, body);
      assert.ok(next(head) === notice && next(notice) === body, 'it goes along into a sheet that opens');
      sheet.remove();
      p.win.ConveyModalLayer.reconcile();
      assert.ok(next(views) === notice, 'and back');
    }
    {
      // A mark further in belongs to something else.
      const p = glancePage();
      const [inner] = make(p, p.doc.createElement('div'), false);
      make(p, inner, true);
      const { sheet } = sheetOver(p, inner);
      await fail(p);
      assert.ok(sheet.children.at(-1) === p.el('move-notice'), 'at the end of a sheet with no head of its own');
    }
  });

  await test('focus that moves by itself at a touch in a sheet isn\'t where the owner went', async () => {
    const p = glancePage();
    const { sheet, link } = sheetOver(p);
    const [close, field] = ['button', 'input'].map((tag) => p.doc.createElement(tag));
    sheet.append(close, field);
    // As in Safari: neither a link nor a button gets focus, the sheet around it does.
    const tap = (node) => {
      p.doc.dispatch(node, { type: 'mousedown', bubbles: true });
      sheet.focus();
      p.doc.dispatch(node, { type: 'click', bubbles: true, detail: 1 });
    };
    const open = async () => {
      p.tick(2000);
      close.focus();
      tap(link);
      p.win.solMoves.run({ to: { view: 'memories' } }, ({ signal }) => new Promise((_, reject) => signal.addEventListener('abort', () => reject(signal.reason))));
      await settle();
    };
    const cancelled = async (node, why) => {
      tap(p.el('move-notice').querySelector('button'));
      await settle();
      assert.strictEqual(p.el('move-notice'), null);
      assert.ok(p.doc.activeElement === node, why);
    };
    await open();
    p.tick(2200);
    assert.ok(p.doc.activeElement === sheet, 'control: the touch put it on the sheet');
    await cancelled(link, 'back on the link');
    // VoiceOver goes on to the sheet's first button at once.
    await open();
    p.tick(50);
    close.focus();
    p.tick(2150);
    await cancelled(link, 'back on the link, though a screen reader stood on close');
    // Where the owner goes themselves is where they are.
    await open();
    p.tick(50);
    p.key('ArrowDown');
    close.focus();
    p.tick(2150);
    await cancelled(close, 'by a key');
    await open();
    p.tick(1000);
    close.focus();
    p.tick(1200);
    await cancelled(close, 'later on, with a screen reader');
    await open();
    p.tick(50);
    field.focus();
    p.tick(2150);
    await cancelled(field, 'in a field');
  });

  await test('in a glance, cancel leads back to the pressed link past its close, slow or after try again, and to where the owner went in it', async () => {
    const p = glancePage();
    const { asked } = p.glance({ full: { label: 'open it', href: '/app/entities/#mia' } });
    const shown = p.node('met in march');
    const [play, field] = ['button', 'input'].map((tag) => p.doc.createElement(tag));
    shown.append(play, field);
    asked[0].resolve(shown);
    await settle();
    const [link, close, card] = ['full', 'close', 'card'].map(p.part);
    // As in Safari: a touch gives neither a link nor a button focus, what holds it gets it.
    const tap = (node) => {
      p.doc.dispatch(node, { type: 'mousedown', bubbles: true });
      card.focus();
      p.doc.dispatch(node, { type: 'click', bubbles: true, detail: 1 });
    };
    let fail;
    const go = () => p.win.solMoves.run({ to: { view: 'entities' }, again: go }, ({ signal }) => new Promise((_, reject) => {
      fail = () => reject(new Error('no'));
      signal.addEventListener('abort', () => reject(signal.reason));
    }));
    const open = async () => {
      p.tick(2000);
      tap(link);
      go();
      await settle();
    };
    const button = () => p.el('move-notice').querySelector('button');
    const cancelled = async (node, why) => {
      tap(button());
      await settle();
      assert.strictEqual(p.el('move-notice'), null, why);
      assert.ok(p.doc.activeElement === node, why);
    };
    // A screen reader gives a button focus as it comes past, long after the press, with no key.
    await open();
    p.tick(1000);
    close.focus();
    p.tick(1200);
    await cancelled(link, 'past close before the notice');
    await open();
    p.tick(2200);
    close.focus();
    await cancelled(link, 'past close beside it');
    await open();
    fail();
    await settle();
    p.tick(1000);
    close.focus();
    tap(button());
    await settle();
    p.tick(2200);
    close.focus();
    await cancelled(link, 'after a failed open and try again');
    // Anything else in it is where the owner is.
    for (const [node, name] of [[play, 'a player'], [field, 'a field']]) {
      await open();
      p.tick(1000);
      node.focus();
      close.focus();
      p.tick(1200);
      await cancelled(node, `gone to ${name}, then past close`);
    }
  });

  await test('what Tab comes past on the way to cancel isn\'t where the owner went, unless they typed there', async () => {
    for (const where of ['page', 'sheet']) for (const when of ['before the notice', 'beside it']) {
      const p = glancePage();
      const home = where === 'sheet' ? sheetOver(p).sheet : p.el('main-content');
      const [link, card, field, box] = ['a', 'a', 'input', 'input'].map((tag) => p.doc.createElement(tag));
      [link, card].forEach((node) => node.setAttribute('href', '/app/memories/20260309'));
      home.append(link, card, field, box);
      const why = `${where}, ${when}`;
      const open = async () => {
        link.focus();
        p.key('Enter');
        p.doc.dispatch(link, { type: 'click', bubbles: true, detail: 0 });
        p.win.solMoves.run({ to: { view: 'memories' } }, ({ signal }) => new Promise((_, reject) => signal.addEventListener('abort', () => reject(signal.reason))));
        await settle();
        p.tick(when === 'beside it' ? 2200 : 700);
      };
      // Focus comes while the key is down.
      const tab = (node) => {
        p.key('Tab');
        node.focus();
        p.doc.dispatch(node, { type: 'keyup', key: 'Tab', bubbles: true });
      };
      const cancel = async () => {
        if (when !== 'beside it') p.tick(1500);
        const button = p.el('move-notice').querySelector('button');
        tab(button);
        p.key('Enter');
        p.doc.dispatch(button, { type: 'click', bubbles: true, detail: 0 });
        await settle();
        assert.strictEqual(p.el('move-notice'), null);
        return p.doc.activeElement;
      };
      const at = (node) => ['link', 'card', 'field', 'box'][[link, card, field, box].indexOf(node)];
      await open();
      tab(card);
      tab(field);
      assert.strictEqual(at(await cancel()), 'link', `${why}: past others`);
      await open();
      tab(field);
      p.doc.dispatch(field, { type: 'input', bubbles: true });
      tab(card);
      assert.strictEqual(at(await cancel()), 'field', `${why}: past others, after typing in a field`);
      await open();
      tab(card);
      box.focus();
      assert.strictEqual(at(await cancel()), 'box', `${why}: gone there without Tab`);
      await open();
      if (when !== 'beside it') p.tick(1500);
      p.key('Escape');
      await settle();
      if (where === 'page') assert.deepStrictEqual([p.el('move-notice'), at(p.doc.activeElement)], [null, 'link'], `${why}: Escape from the link`);
    }
  });

  // A touch: the press alone, with focus left where it was.
  const touch = (p, node) => p.doc.dispatch(node, { type: 'click', bubbles: true, detail: 1 });
  for (const prior of ['nothing', 'another control']) {
    await test(`an answer by touch gives focus back to the link the open came from: focus was on ${prior}`, async () => {
      const p = glancePage();
      const make = (text) => { const link = p.doc.createElement('a'); link.setAttribute('href', `/app/${text}/`); link.textContent = text; p.el('main-content').append(link); return link; };
      const [first, second, unrelated] = ['memories', 'entities', 'other'].map(make);
      const before = prior === 'nothing' ? p.doc.body : p.el('unpair');
      const stand = () => {
        if (before === p.doc.body) p.doc.focused = before;
        else before.focus();
        assert.ok(p.doc.activeElement === before, 'control: focus is where the case says');
      };
      let fail;
      const go = () => p.win.solMoves.run({ to: { view: 'memories' }, again: go }, ({ signal }) => new Promise((_, reject) => { fail = reject; signal.addEventListener('abort', () => reject(signal.reason)); }));
      const press = async (label) => {
        const button = p.el('move-notice').querySelectorAll('button').find((one) => one.textContent === label);
        assert.ok(!p.el('move-notice').contains(p.doc.activeElement), 'control: the button never has focus');
        touch(p, button);
        await settle();
      };
      for (const link of [first, second]) {
        const open = async () => { stand(); touch(p, link); go(); await settle(); };
        const is = (why) => {
          assert.ok(p.doc.activeElement === link, `${link.textContent}: ${why}, not ${p.doc.activeElement.textContent}`);
          assert.strictEqual(p.doc.focusedWith.focusVisible, false, `${link.textContent}: ${why}: no ring after a touch`);
        };
        await open();
        p.tick(2200);
        await press('cancel');
        is('cancel');
        await open();
        // Something else is touched before the notice is there. The open is still this link's.
        touch(p, unrelated);
        p.tick(2200);
        await press('cancel');
        is('cancel after another press');
        await open();
        touch(p, unrelated);
        fail(new Error('no'));
        await settle();
        p.tick(200);
        await press('try again');
        is('try again');
        fail(new Error('no'));
        await settle();
        p.tick(200);
        await press('close');
        is('close, after a second try');
        assert.ok(!p.el('move-notice'));
      }
      // Where the owner has moved focus since is where they are, whenever that was.
      const stays = (why) => assert.ok(p.doc.activeElement === unrelated, `${why}: focus stays, not on ${p.doc.activeElement.textContent}`);
      const start = async () => { stand(); touch(p, first); go(); await settle(); };
      const failed = async () => { fail(new Error('no')); await settle(); p.tick(600); };
      await start();
      p.tick(600);
      unrelated.focus();
      p.tick(1600);
      await press('cancel');
      stays('moved before the notice, cancel');
      await start();
      p.tick(2200);
      unrelated.focus();
      await press('cancel');
      stays('moved beside it, cancel');
      await start();
      await failed();
      unrelated.focus();
      await press('close');
      stays('moved beside a failed one, close');
      await start();
      await failed();
      unrelated.focus();
      await press('try again');
      stays('try again');
      p.tick(2200);
      await press('cancel');
      stays('and its cancel');
      // A field that has focus all along, and a touch on the link that takes none of it.
      const field = p.doc.createElement('input');
      p.el('main-content').append(field);
      for (const when of ['before the notice', 'beside it']) {
        field.focus();
        touch(p, first);
        go();
        await settle();
        if (when === 'beside it') p.tick(2200);
        p.doc.dispatch(field, { type: 'input', bubbles: true });
        if (when !== 'beside it') p.tick(2200);
        await press('cancel');
        assert.ok(p.doc.activeElement === field, `typed on ${when}: the next key goes to the field, not to ${p.doc.activeElement.textContent}`);
        assert.ok(!('focusVisible' in (p.doc.focusedWith || {})), 'a field shows its ring as ever');
      }
      // By keyboard, from there into the notice and back.
      await start();
      p.tick(2200);
      unrelated.focus();
      const cancel = p.el('move-notice').querySelector('button');
      cancel.focus();
      p.doc.dispatch(cancel, { type: 'click', bubbles: true, detail: 0 });
      await settle();
      stays('cancel by keyboard');
      assert.ok(!('focusVisible' in p.doc.focusedWith), 'a key leaves the ring as it is');
    });
  }

  await test('a notice that comes while focus is elsewhere leaves it there', async () => {
    const p = glancePage();
    const { link } = sheetOver(p);
    await p.win.solMoves.run({ to: { view: 'memories' }, again() {} }, async () => { throw new Error('no'); });
    assert.ok(p.el('move-notice') && p.doc.activeElement === link);
  });

  await test('a notice goes into a dialog that opens over it, with focus, and out again as it closes', async () => {
    const p = glancePage();
    p.win.solMoves.run({ to: { view: 'today' } }, () => new Promise(() => {}));
    await settle();
    p.tick(2000);
    const notice = p.el('move-notice');
    assert.ok(notice.parentNode === p.doc.body);
    const { sheet } = sheetOver(p);
    assert.ok(notice.parentNode === sheet);
    p.tick(200);
    const cancel = notice.querySelector('button');
    cancel.focus();
    p.glance();
    assert.ok(p.layer().contains(notice), 'a glance over the sheet has it');
    p.win.SolGlance.current().close();
    assert.ok(notice.parentNode === sheet, 'and the sheet again');
    sheet.remove();
    p.win.ConveyModalLayer.reconcile();
    assert.ok(notice.parentNode === p.doc.body, 'and the page');
  });

  await test('a notice isn\'t put into the dialog for a lost connection, which goes by itself', async () => {
    const p = glancePage();
    const lost = p.doc.createElement('div');
    lost.id = 'reconnect-modal';
    lost.setAttribute('role', 'dialog');
    lost.setAttribute('aria-modal', 'true');
    p.doc.body.append(lost);
    p.win.ConveyModalLayer.reconcile();
    assert.ok(lost.hasAttribute('data-convey-active-dialog'), 'control: it is on top');
    p.win.solMoves.changeStopped();
    assert.ok(!lost.contains(p.el('move-notice')));
  });

  await test('a marked link opens a glance on a plain press only, and is found again in a list drawn anew', async () => {
    const p = glancePage();
    const ends = new AbortController();
    const root = p.doc.createElement('div');
    p.el('main-content').append(root);
    const link = (look, href, place, part) => {
      const row = p.doc.createElement('div');
      if (place) row.setAttribute('data-place', place);
      const a = p.doc.createElement('a');
      a.setAttribute('data-look', look);
      a.setAttribute('href', href);
      if (part) a.setAttribute('data-place-part', part);
      row.append(a);
      return row;
    };
    const draw = () => root.replaceChildren(
      link('person', '/p#a', 'one', 'who'), link('person', '/p#a', 'two', 'who'), link('person', '/p#b', 'two', 'other'),
      link('person', '/p#c'), link('person', '/p#d'), link('moment', '/m#a', 'two', 'who'));
    const links = () => root.querySelectorAll('a[data-look]');
    draw();
    const asked = [];
    const { looks } = p.win.SolGlance;
    Object.keys(looks).forEach((name) => delete looks[name]);
    p.win.SolGlance.listen(root, { signal: ends.signal });
    const press = (node, init) => p.doc.dispatch(node, Object.assign({ type: 'click', bubbles: true, button: 0 }, init));
    assert.ok(!press(links()[0]).defaultPrevented, 'a plain link until its look is loaded');
    looks.person = (options) => { asked.push(options); };

    for (const at of [1, 4]) {
      const pressed = links()[at];
      assert.ok(press(pressed).defaultPrevented, 'the router leaves it');
      const { link: given, href, opener, signal } = asked.pop();
      assert.ok(given === pressed && href === pressed.getAttribute('href') && signal === ends.signal);
      assert.ok(opener() === pressed);
      draw();
      assert.ok(opener() === links()[at], `${at}: the one in its place now`);
      links()[at].closest('div').remove();
      assert.ok(!opener(), `${at}: none, once it is gone`);
      draw();
    }
    for (const init of [{ metaKey: true }, { ctrlKey: true }, { shiftKey: true }, { altKey: true }, { button: 1 }]) {
      assert.ok(!press(links()[0], init).defaultPrevented, JSON.stringify(init));
    }
    assert.ok(!press(links()[5]).defaultPrevented, 'one look says nothing of another');
    const odd = links()[0];
    odd.setAttribute('data-look', 'constructor');
    assert.ok(!press(odd).defaultPrevented);
    draw();
    ends.abort();
    assert.ok(!press(links()[0]).defaultPrevented, 'over with the view');
    assert.strictEqual(asked.length, 0);
  });

  await test('a redrawn link is found by its place and its address, and never another of several', () => {
    const p = glancePage();
    const root = p.el('main-content');
    // Rows of links to people, as [address, name of its part, part on a wrapper].
    const draw = (rows) => root.replaceChildren(...rows.map((links, i) => {
      const row = p.doc.createElement('div');
      row.setAttribute('data-place', `row-${i}`);
      links.forEach(([href, part, wrapped]) => {
        const a = p.doc.createElement('a');
        a.setAttribute('data-look', 'person');
        a.setAttribute('href', href);
        const marked = wrapped ? p.doc.createElement('span') : a;
        if (part) marked.setAttribute('data-place-part', part);
        if (wrapped) marked.append(a);
        row.append(marked);
      });
      return row;
    }));
    let opener;
    p.win.SolGlance.looks.person = (options) => { opener = options.opener; };
    p.win.SolGlance.listen(root, { signal: new AbortController().signal });
    const after = (before, at, now) => {
      draw(before);
      const links = () => root.querySelectorAll('a[data-look]');
      p.doc.dispatch(links()[at], { type: 'click', bubbles: true, button: 0 });
      draw(now);
      return links().indexOf(opener());
    };
    const two = [[['/p#a'], ['/p#b']]];
    assert.strictEqual(after(two, 1, two), 1, 'the second of two with no part');
    assert.strictEqual(after(two, 1, [[['/p#a'], ['/p#c']]]), -1, 'gone, and nobody in its place');
    const wrapped = [[['/p#a', 'one', true], ['/p#b', 'two', true]]];
    assert.strictEqual(after(wrapped, 1, wrapped), 1, 'a part on what holds the link');
    assert.strictEqual(after(wrapped, 1, [[['/p#a', 'one', true], ['/p#b?v=2', 'two', true]]]), 1, 'the one in its part, at a new address');
    assert.strictEqual(after([[['/p#a']], [['/p#a']]], 1, [[['/p#a']], [['/p#a']]]), 1, 'the same person in another row');
  });

  await test('a notice comes into view with its words in it, and answering one from the page leaves focus in the glance', async () => {
    const seen = [];
    Element.prototype.scrollIntoView = function scrolled() { seen.push(this.textContent); };
    try {
      const p = glancePage();
      p.win.solMoves.run({ to: { view: 'today' } }, () => new Promise(() => {}));
      p.tick(5000);
      p.glance();
      const cancel = p.el('move-notice').querySelector('button');
      cancel.focus();
      cancel.click();
      assert.ok(!p.el('move-notice'));
      assert.ok(p.doc.activeElement === p.part('close'), 'the page under it can\'t take focus');
      seen.length = 0;
      p.win.solMoves.run({ to: { view: 'today' } }, () => new Promise(() => {}));
      p.tick(5000);
      const notice = p.el('move-notice').textContent;
      assert.deepStrictEqual(seen, [p.part('foot').textContent, notice], 'with the link under it, and the notice last');
    } finally {
      delete Element.prototype.scrollIntoView;
    }
  });

  await test('in a sheet, a notice doesn\'t cover the link that has focus, and moves nothing else', async () => {
    // How far the link is above the foot, and how far it has to be scrolled as the notice
    // gets its place, 13 px high, and then its words and its button, 57 px.
    for (const [what, room, moved, where, lines = [200]] of [
      ['just clear of the foot', 0, [13, 44], 'link'],
      ['half behind it before', -10, [23, 44], 'link'],
      ['wrapped, with a short last line that alone would be covered', 40, [17], 'link', [200, 30]],
      ['a little above it', 6, [7, 44], 'link'],
      ['with room for the notice', 57, [], 'link'],
      ['scrolled away, behind the foot', -30, [], 'link'],
      ['touched, which gives it no focus', 0, [], 'sheet'],
      ['the same link on the page', 0, [], 'page'],
      // The notice pushes the link under it down, so the link's row comes along.
      ['a link in a glance', 0, ['foot', 'notice'], 'glance'],
      // A dialog of any other kind scrolls to the notice at its end.
      ['with room, in a dialog', 57, ['notice'], 'dialog']
    ]) {
      const p = glancePage();
      const { sheet, link: inSheet } = sheetOver(p);
      let link = inSheet;
      if (where !== 'dialog') sheet.setAttribute('data-notice-end', '');
      if (where === 'sheet') {
        sheet.focus();
        p.doc.dispatch(link, { type: 'click', bubbles: true, detail: 1 });
        assert.ok(p.doc.activeElement === sheet, 'control: pressed, and focus stays on the sheet');
      }
      if (where === 'glance') {
        sheet.remove();
        p.win.ConveyModalLayer.reconcile();
        p.glance({ full: { label: 'open it', href: '/app/entities/#mia' } });
        link = p.part('full');
        link.focus();
      }
      if (where === 'page') {
        p.el('main-content').append(link);
        sheet.remove();
        p.win.ConveyModalLayer.reconcile();
        link.focus();
      }
      const over = () => p.doc.querySelector('.move-notice');
      const foot = () => 600 - (over() ? (over().querySelector('button') ? 57 : 13) : 0);
      const scrolled = [];
      const bottom = () => 600 - room - scrolled.reduce((sum, by) => sum + (Number(by) || 0), 0);
      link.getClientRects = () => lines.map((right, at) => {
        const top = bottom() - 20 * (lines.length - at);
        return { left: 0, right, top, bottom: top + 20 };
      });
      link.scrollIntoView = ({ block }) => { assert.strictEqual(block, 'nearest'); scrolled.push(bottom() - foot()); };
      Element.prototype.scrollIntoView = function other() { scrolled.push(this === over() ? 'notice' : this.matches('.sol-glance-foot') ? 'foot' : this.tagName); };
      p.doc.elementFromPoint = (x, y) => (y < foot() && link.getClientRects().some((line) => x < line.right && y >= line.top && y < line.bottom) ? link : p.doc.body);
      try {
        p.win.solMoves.run({ to: { view: 'memories' } }, () => new Promise(() => {}));
        await settle();
        p.tick(5000);
      } finally {
        delete Element.prototype.scrollIntoView;
      }
      assert.strictEqual(foot(), 543, `control: ${what}: the notice has its room`);
      assert.deepStrictEqual(scrolled, moved, what);
    }
  });

  // What a screen reader says of notices as the clock runs: words that come into a live
  // region it could reach a look before. One that came with its words in it, or was moved
  // with them, is one it may miss or say twice, and is told apart.
  function listener(p) {
    const said = [];
    let known = new Map();
    const look = () => {
      const now = new Map();
      p.doc.querySelectorAll('[data-notice] [role="status"], [data-notice] [role="alert"]').forEach((region) => {
        if (region.inInert()) return;
        const text = region.textContent;
        const was = known.get(region);
        const at = region.closest('[data-notice]').parentNode;
        const there = was && was.at === at;
        now.set(region, { at, text });
        if (!there && text) said.push(`with it: ${text}`);
        else if (there && text && text !== was.text) said.push(text);
      });
      known = now;
    };
    return (ms) => {
      said.length = 0;
      look();
      for (let gone = 0; gone < ms; gone += 10) { p.tick(10); look(); }
      return [...said];
    };
  }
  // The notice that waits, and every line of a notice that somebody going through meets.
  const resting = (p) => p.doc.querySelector('[data-notice="standing"]');
  const lines = (p) => p.doc.querySelectorAll('.move-notice-text').map((line) => line.textContent).filter(Boolean);
  const OPENING = 'opening the today view…';
  const NOT_OPENED = 'couldn\'t open the today view';

  for (const where of ['page', 'glance', 'question']) {
    await test(`a slow open and a failed one are each announced once: ${where}`, async () => {
      const p = glancePage();
      if (where === 'glance') { p.glance(); p.frame(); }
      if (where === 'question') { p.win.SolQuestion.ask({ message: 'sure?', action: 'yes' }); p.frame(); }
      const hear = listener(p);
      const ends = [];
      const go = () => p.win.solMoves.run({ to: { view: 'today' }, again: go }, ({ signal }) => new Promise((_, reject) => {
        ends.push(reject);
        signal.addEventListener('abort', () => reject(signal.reason));
      }));
      const press = (label) => p.el('move-notice').querySelectorAll('button').find((button) => button.textContent === label).click();
      const over = p.doc.querySelector('[data-convey-active-dialog]') || p.doc.body;
      go();
      await settle();
      const role = () => p.el('move-notice').querySelector('.move-notice-text').getAttribute('role');
      const stands = resting(p);
      const rests = () => over.contains(stands) && !stands.id && stands.className === 'visually-hidden' && !stands.textContent && stands.children.length === 1 && stands.children[0].getAttribute('role') === 'status';
      assert.ok(rests(), 'it stands in the layer that is open before, empty');
      assert.deepStrictEqual([hear(3000), role()], [[OPENING], 'status']);
      assert.ok(p.el('move-notice') === stands && over.contains(stands));
      assert.deepStrictEqual([hear(5000), role(), lines(p)], [[], 'status', [OPENING]], 'and keeps its words, once, for a reader that is still speaking');
      assert.deepStrictEqual(stands.children.map((part) => part.textContent), [OPENING, 'cancel'], 'right before cancel');
      ends.at(-1)(new Error('no'));
      await settle();
      assert.ok(role() === 'alert' && rests() && p.el('move-notice') !== stands, 'what failed is a notice of its own');
      assert.deepStrictEqual([hear(8000), lines(p)], [[NOT_OPENED], [NOT_OPENED]]);
      press('try again');
      await settle();
      assert.deepStrictEqual([p.el('move-notice'), hear(8000)], [null, [OPENING]], 'a second try says it again');
      press('cancel');
      await settle();
      assert.deepStrictEqual([p.el('move-notice'), rests(), hear(8000)], [null, true, []], 'cancel leaves nothing to say');
      go();
      await settle();
      ends.at(-1)(new Error('no'));
      await settle();
      assert.deepStrictEqual(hear(8000), [NOT_OPENED], 'one that fails at once');
      press('close');
      assert.deepStrictEqual([p.el('move-notice'), hear(8000)], [null, []]);
    });
  }

  await test('the notice of a slow open goes along into a sheet or a glance as it opens, and is announced once', async () => {
    const p = glancePage();
    const hear = listener(p);
    const stands = resting(p);
    const go = () => p.win.solMoves.run({ to: { view: 'today' } }, ({ signal }) => new Promise((_, reject) => signal.addEventListener('abort', () => reject(signal.reason))));
    const cancel = async () => { p.el('move-notice').querySelector('button').click(); await settle(); };
    const said = async (why) => { go(); await settle(); assert.deepStrictEqual([hear(4000), lines(p)], [[OPENING], [OPENING]], why); };
    const quiet = (home, why) => {
      p.frame();
      assert.ok(home.contains(stands) && !stands.inInert(), why);
      assert.deepStrictEqual([hear(4000), lines(p)], [[], p.el('move-notice') ? [OPENING] : []], `${why}: nothing again`);
    };
    const { sheet, draw } = sheetOver(p);
    quiet(sheet, 'at rest, in a sheet');
    await said('in the sheet');
    draw();
    quiet(sheet, 'a redraw that took it out');
    p.glance();
    quiet(p.layer(), 'a glance over the sheet');
    p.win.SolGlance.current().close();
    quiet(sheet, 'the glance closed');
    await cancel();
    p.glance();
    quiet(p.layer(), 'at rest, in a glance');
    await said('in the glance');
    await cancel();
    p.win.SolGlance.current().close();
    sheet.remove();
    quiet(p.doc.body, 'at rest, on the page');
    await said('on the page');
  });

  // The panel beside a list, as Activities has it: the last thing in a wide page, and a
  // sheet in a narrow one. It is drawn again around a notice in it.
  function beside(p) {
    const panel = p.doc.createElement('aside');
    panel.setAttribute('tabindex', '-1');
    panel.setAttribute('data-notice-end', '');
    const draw = (head) => {
      const notices = panel.children.filter((node) => node.hasAttribute('data-notice'));
      const at = panel.contains(p.doc.activeElement) && p.doc.activeElement.getAttribute('data-place-part');
      panel.children.filter((node) => !notices.includes(node)).forEach((node) => node.remove());
      // Each open has a look to the same address before it.
      const all = ['/app/memories/20260309', '/app/today/'].flatMap((href) => ['look', 'source'].map((kind) => {
        const link = p.doc.createElement('a');
        link.setAttribute('href', href);
        if (kind === 'look') link.setAttribute('data-look', 'moment');
        link.setAttribute('data-place-part', `${kind}:${href}`);
        return link;
      }));
      panel.append(...(head ? [head] : []), ...notices, ...all);
      if (at) all.find((link) => link.getAttribute('data-place-part') === at).focus();
      return all.filter((link) => !link.hasAttribute('data-look'));
    };
    const width = (narrow) => {
      let head = null;
      if (narrow) {
        panel.setAttribute('role', 'dialog');
        panel.setAttribute('aria-modal', 'true');
        head = p.doc.createElement('div');
        head.setAttribute('data-notice-after', '');
      } else ['role', 'aria-modal'].forEach((name) => panel.removeAttribute(name));
      const links = draw(head);
      p.frame();
      return links;
    };
    const card = p.doc.createElement('button');
    p.el('main-content').append(card, panel);
    const views = p.doc.createElement('a');
    views.setAttribute('href', '/app/today/');
    const dock = p.doc.createElement('nav');
    dock.setAttribute('data-notice-after', '');
    dock.append(views);
    p.doc.body.append(dock, resting(p), p.el('errorModal'));
    card.focus();
    const links = draw();
    p.frame();
    const kids = () => p.doc.body.children;
    const ends = [];
    const press = async (link, keys = true) => {
      if (keys) { link.focus(); p.key('Enter'); }
      p.doc.dispatch(link, { type: 'click', bubbles: true, detail: keys ? 0 : 1 });
      const go = () => p.win.solMoves.run({ to: { view: 'today' }, again: go }, ({ signal }) => new Promise((yes, no) => {
        ends.push({ yes, no });
        signal.addEventListener('abort', () => no(signal.reason));
      }));
      go();
      await settle();
    };
    const answer = async (label, keys = true) => {
      const button = p.el('move-notice').querySelectorAll('button').find((node) => node.textContent === label);
      if (keys) { button.focus(); p.key('Enter'); }
      p.doc.dispatch(button, { type: 'click', bubbles: true, detail: keys ? 0 : 1 });
      await settle();
    };
    return {
      panel, card, links, views, width, draw, press, answer,
      last: (node) => kids().at(-1) === node,
      early: (node) => kids()[kids().indexOf(dock) + 1] === node,
      fail: async () => { ends.at(-1).no(new Error('no')); await settle(); },
      come: async () => { ends.at(-1).yes(); await settle(); },
    };
  }

  await test('a slow open from the panel at the end of a page is told after it, every other one early', async () => {
    for (const which of [0, 1]) for (const keys of [true, false]) {
      const p = glancePage();
      const hear = listener(p);
      const b = beside(p);
      const stands = resting(p);
      const why = `link ${which + 1}, ${keys ? 'by key' : 'by pointer'}`;
      const link = b.links[which];
      assert.ok(b.early(stands), `${why}: at rest`);
      await b.press(link, keys);
      assert.ok(b.last(stands) && !stands.id && lines(p).length === 0, `${why}: there at once, still empty`);
      assert.deepStrictEqual([hear(4000), lines(p), b.last(p.el('move-notice')), p.el('move-notice') === stands], [[OPENING], [OPENING], true, true], why);
      await b.answer('cancel', keys);
      assert.ok(p.doc.activeElement === link && b.early(stands) && !stands.id, `${why}: cancel`);
      if (keys) {
        await b.press(link);
        hear(4000);
        p.key('Escape');
        await settle();
        assert.ok(p.doc.activeElement === link && b.early(stands) && !p.el('move-notice'), `${why}: Escape`);
      }
      await b.press(link, keys);
      hear(500);
      await b.fail();
      assert.deepStrictEqual([hear(4000), lines(p), b.last(p.el('move-notice'))], [[NOT_OPENED], [NOT_OPENED], true], `${why}: failed`);
      assert.ok(b.early(stands), `${why}: the other one is at rest`);
      await b.answer('try again', keys);
      assert.deepStrictEqual([hear(4000), lines(p), b.last(stands), stands.id], [[OPENING], [OPENING], true, 'move-notice'], `${why}: tried again`);
      await b.press(b.views, keys);
      assert.ok(b.early(stands) && !stands.id, `${why}: then one from the menu`);
      assert.deepStrictEqual([hear(4000), lines(p), b.early(p.el('move-notice'))], [[OPENING], [OPENING], true], `${why}: which is told early`);
      await b.answer('cancel', keys);
      await b.press(link, keys);
      assert.ok(b.last(stands));
      hear(300);
      await b.come();
      assert.deepStrictEqual([hear(8000), lines(p), b.early(stands), p.el('move-notice')], [[], [], true, null], `${why}: one that comes at once says nothing`);
    }
  });

  await test('a window that gets narrow and wide again keeps the notice, its words said once, and focus', async () => {
    for (const which of [0, 1]) for (const on of ['the link', 'cancel']) for (const from of ['wide', 'narrow']) for (const kind of ['slow', 'failed']) {
      const p = glancePage();
      const hear = listener(p);
      const b = beside(p);
      const why = `open ${which + 1}, focus on ${on}, from ${from}, ${kind}`;
      let links = from === 'narrow' ? b.width(true) : b.links;
      const at = (narrow) => {
        const node = p.el('move-notice');
        assert.ok(narrow ? node.parentNode === b.panel : b.last(node), `${why}: ${narrow ? 'in the sheet' : 'at the end of the page'}`);
        assert.ok(!node.inInert() && node.querySelectorAll('button').length > 0, `${why}: it can be pressed`);
        assert.ok(p.doc.activeElement === (on === 'cancel' ? node.querySelectorAll('button').at(-1) : links[which]), `${why}: focus stays, ${narrow ? 'narrow' : 'wide'}`);
      };
      await b.press(links[which]);
      if (kind === 'failed') await b.fail();
      assert.strictEqual(hear(4000).length, 1, why);
      if (on === 'cancel') p.el('move-notice').querySelectorAll('button').at(-1).focus();
      at(from === 'narrow');
      for (const narrow of [from === 'wide', from !== 'wide', from === 'wide', from !== 'wide']) {
        links = b.width(narrow);
        at(narrow);
        assert.deepStrictEqual([hear(4000), lines(p).length], [[], 1], `${why}: nothing again`);
      }
      if (kind === 'failed') {
        await b.answer('try again');
        assert.ok(p.doc.activeElement === links[which], `${why}: tried again from the same one`);
        assert.strictEqual(hear(4000).length, 1, why);
      }
      await b.answer('cancel');
      assert.ok(p.doc.activeElement === links[which] && !p.el('move-notice'), `${why}: and back to it, not to the look beside it`);
    }
  });

  await test('what is said of a link that failed goes with the part of a view it was pressed in, and only then', async () => {
    const kind = (p) => p.el('move-notice')?.dataset.kind || null;
    const open = () => {
      const p = glancePage();
      const b = beside(p);
      b.panel.setAttribute('data-asked-from', 'item');
      // A screen reader presses without focus.
      const pressCard = () => p.doc.dispatch(b.card, { type: 'click', bubbles: true, detail: 1 });
      const failed = async (link) => { await b.press(link); await b.fail(); p.tick(300); };
      return { p, b, pressCard, failed };
    };
    for (const redrawn of [false, true]) {
      const { p, b, pressCard, failed } = open();
      await failed(b.links[1]);
      if (redrawn) b.draw();
      assert.strictEqual(p.win.solMoves.giveUp(), false, 'nothing is out');
      p.win.solMoves.forgetFailed('entry');
      assert.strictEqual(kind(p), 'failed', 'it is not what goes');
      p.el('move-notice').querySelectorAll('button')[0].focus();
      p.tick(2000);
      pressCard();
      p.win.solMoves.forgetFailed('item');
      assert.ok(!p.el('move-notice') && p.doc.activeElement === b.card, `focus was on try again${redrawn ? ', the link drawn anew' : ''}`);
    }
    {
      const { p, b, failed } = open();
      await failed(b.links[1]);
      b.links[0].focus();
      p.win.solMoves.forgetFailed('item');
      assert.ok(!p.el('move-notice') && p.doc.activeElement === b.links[0], 'focus was elsewhere and stays');
      await failed(b.views);
      p.win.solMoves.forgetFailed('item');
      assert.strictEqual(kind(p), 'failed', 'one from the menu can still be tried again');
      await p.win.solMoves.run({ mode: 'pop', to: { view: 'today' } }, async () => { throw new Error('no'); });
      p.tick(300);
      p.win.solMoves.forgetFailed('item');
      assert.strictEqual(kind(p), 'failed', 'and so can a Back');
      p.win.solMoves.changeStopped();
      p.tick(300);
      p.win.solMoves.forgetFailed('item');
      assert.strictEqual(kind(p), 'unsaved', 'a change that was not saved is still said');
    }
    // Tried again, it is still from where it was first, wherever focus has gone since.
    for (const keys of [true, false]) {
      const again = async (p, b, beside) => {
        p.tick(2000);
        beside.focus();
        await b.answer('try again', keys);
        assert.strictEqual(kind(p), null, 'it is on its way again');
        await b.fail();
        p.tick(2000);
        assert.strictEqual(kind(p), 'failed');
      };
      const why = keys ? 'by key' : 'by pointer';
      const one = open();
      await one.failed(one.b.links[1]);
      await again(one.p, one.b, one.b.card);
      one.p.win.solMoves.forgetFailed('item');
      assert.strictEqual(kind(one.p), null, `${why}: the item's own goes with it, tried again from beside it`);
      const other = open();
      await other.failed(other.b.views);
      await again(other.p, other.b, other.b.links[0]);
      other.p.win.solMoves.forgetFailed('item');
      assert.strictEqual(kind(other.p), 'failed', `${why}: the menu's stays, tried again from in the item`);
      const under = open();
      await under.failed(under.b.links[1]);
      const { handle } = under.p.glance();
      under.p.tick(2000);
      await under.b.answer('try again', keys);
      await under.b.fail();
      under.p.tick(2000);
      handle.close();
      await settle();
      assert.strictEqual(kind(under.p), 'failed', `${why}: the page's stays as the glance over it closes`);
      under.p.win.solMoves.forgetFailed('item');
      assert.strictEqual(kind(under.p), null, `${why}: and goes with the item`);
      for (const [mine, end] of [[true, null], [false, 'failed']]) {
        const { p, b } = open();
        const click = (node) => { node.focus(); p.doc.dispatch(node, { type: 'click', bubbles: true, detail: keys ? 0 : 1 }); };
        let tried = null;
        const run = () => p.win.solMoves.run({ to: { view: 'today' }, again: () => { tried = asks(); } }, async () => { throw new Error('no'); });
        const asks = async () => {
          const answer = p.win.SolQuestion.ask({ message: 'leave?', action: 'leave' });
          p.tick(5000);
          click(p.doc.querySelector('[data-question-accept]'));
          assert.strictEqual(await answer, true, 'control: the answer is yes');
          p.frame();
          await run();
        };
        click(mine ? b.links[1] : b.views);
        await run();
        p.tick(2000);
        (mine ? b.card : b.links[0]).focus();
        await b.answer('try again', keys);
        await tried;
        p.tick(2000);
        assert.strictEqual(kind(p), 'failed');
        p.win.solMoves.forgetFailed('item');
        assert.strictEqual(kind(p), end, `${why}: ${mine ? "the item's own goes" : "the menu's stays"}, tried again with a question on the way`);
      }
      // What came of the press before it is no business of a Back, or of a later question.
      for (const pressed of ['try again', 'close']) for (const then of ['a Back', 'a question']) {
        const { p, b } = open();
        const click = (node) => { node.focus(); p.doc.dispatch(node, { type: 'click', bubbles: true, detail: keys ? 0 : 1 }); };
        const run = (more) => p.win.solMoves.run({ to: { view: 'today' }, ...more }, async () => { throw new Error('no'); });
        click(b.links[1]);
        await run({ again() {} });
        p.tick(2000);
        await b.answer(pressed, keys);
        if (then === 'a question') {
          p.tick(2000);
          const answer = p.win.SolQuestion.ask({ message: 'leave?', action: 'leave' });
          click(p.doc.querySelector('[data-question-accept]'));
          assert.strictEqual(await answer, true, 'control: the answer is yes');
          p.frame();
        }
        await run(then === 'a Back' ? { mode: 'pop' } : {});
        p.tick(2000);
        p.win.solMoves.forgetFailed('item');
        assert.strictEqual(kind(p), 'failed', `${why}: ${then} after ${pressed} is not the item's`);
      }
      const inside = open();
      const over = inside.p.glance().handle;
      await inside.failed(inside.b.links[1]);
      inside.p.tick(2000);
      await inside.b.answer('try again', keys);
      await inside.b.fail();
      inside.p.tick(2000);
      assert.strictEqual(kind(inside.p), 'failed');
      over.close();
      await settle();
      assert.strictEqual(kind(inside.p), null, `${why}: one asked from a glance goes with it, also tried again`);
    }
    {
      const { p, b, pressCard } = open();
      await b.press(b.links[1]);
      p.tick(4000);
      p.el('move-notice').querySelectorAll('button')[0].focus();
      pressCard();
      assert.strictEqual(p.win.solMoves.giveUp('entry'), false, 'what was asked for somewhere else goes on');
      assert.strictEqual(p.win.solMoves.giveUp('item'), true);
      assert.ok(!p.el('move-notice') && p.doc.activeElement === b.card, 'focus was on cancel');
    }
  });

  await test('cancel never leads to another action when the one pressed is gone or can\'t be told', async () => {
    for (const how of ['gone', 'twice']) {
      const p = glancePage();
      const b = beside(p);
      await b.press(b.links[1]);
      p.tick(2200);
      const cancel = p.el('move-notice').querySelector('button');
      cancel.focus();
      const [, open] = b.draw();
      if (how === 'gone') open.remove();
      else {
        const copy = p.doc.createElement('a');
        ['href', 'data-place-part'].forEach((name) => copy.setAttribute(name, open.getAttribute(name)));
        b.panel.append(copy);
      }
      await b.answer('cancel');
      assert.ok(p.doc.activeElement === b.panel, how);
    }
  });

  await test('a sheet that is closed while its open is slow leaves the notice early in the page', async () => {
    const p = glancePage();
    const hear = listener(p);
    const b = beside(p);
    const [link] = b.width(true);
    await b.press(link);
    assert.deepStrictEqual(hear(4000), [OPENING]);
    b.panel.hidden = true;
    b.width(false);
    assert.ok(b.early(p.el('move-notice')));
    assert.deepStrictEqual([hear(4000), lines(p)], [[], [OPENING]]);
  });

  await test('a notice has nothing to press before its words are there', async () => {
    const p = glancePage();
    const move = () => p.win.solMoves.current();
    p.win.solMoves.run({ to: { view: 'today' } }, ({ signal }) => new Promise((_, reject) => signal.addEventListener('abort', () => reject(signal.reason))));
    await settle();
    p.tick(2100);
    assert.deepStrictEqual([p.el('move-notice').textContent, p.el('move-notice').querySelectorAll('button').length], ['', 0]);
    p.key('Escape');
    assert.ok(move(), 'Escape means what it did');
    p.tick(100);
    assert.strictEqual(p.el('move-notice').querySelectorAll('button').length, 1);
    p.key('Escape');
    assert.deepStrictEqual([move(), p.el('move-notice')], [null, null], 'now it cancels');
  });

  await test('a notice that goes before its words is never announced', async () => {
    for (const how of ['cancel', 'the view came', 'a newer open', 'failed', 'the PIN']) {
      const p = glancePage();
      const hear = listener(p);
      let move;
      let fail;
      const go = () => p.win.solMoves.run({ to: { view: 'today' } }, (held) => { move = held; return new Promise((_, reject) => { fail = reject; }); });
      go();
      await settle();
      assert.deepStrictEqual(hear(2100), [], how);
      assert.ok(p.el('move-notice'), `control: ${how}, the notice is there and has no words yet`);
      if (how === 'cancel') p.win.solMoves.current().end('cancelled');
      if (how === 'the view came') move.commit();
      if (how === 'a newer open') { go(); await settle(); }
      if (how === 'failed') { fail(new Error('no')); await settle(); }
      if (how === 'the PIN') p.win.dispatchEvent({ type: 'sol-dashboard-pin-needed' });
      assert.deepStrictEqual(hear(1900), how === 'failed' ? [NOT_OPENED] : [], how);
    }
  });

  await test('a notice that moves with a glance is announced once, and never from the page under it', async () => {
    const failed = async (p) => { await p.win.solMoves.run({ to: { view: 'today' } }, async () => { throw new Error('no'); }); };
    {
      const p = glancePage();
      const hear = listener(p);
      await failed(p);
      assert.deepStrictEqual(hear(100), []);
      const { handle } = p.glance();
      assert.deepStrictEqual(hear(100), [], 'its wait starts again where it is now');
      handle.close();
      assert.deepStrictEqual(hear(100), []);
      assert.deepStrictEqual(hear(8000), [NOT_OPENED]);
    }
    {
      const p = glancePage();
      const hear = listener(p);
      await failed(p);
      assert.deepStrictEqual(hear(4000), [NOT_OPENED]);
      const { handle } = p.glance();
      assert.deepStrictEqual(hear(4000), [], 'opening one');
      handle.close();
      assert.deepStrictEqual(hear(4000), [], 'closing it');
      assert.ok(p.el('move-notice').textContent.includes(NOT_OPENED), 'control: it still stands');
    }
  });

  await test('a notice covered by the reconnect layer shows its words, and is announced once that has gone', async () => {
    const p = glancePage();
    const stream = liveStream(p);
    stream.sources[0].open();
    stream.sources[0].send('continuity', { state: 'connected' });
    const hear = listener(p);
    await loseStream(p, stream);
    p.win.solMoves.changeStopped();
    p.tick(0);
    p.frame();
    assert.ok(p.el('move-notice').inInert(), 'control: it is under the layer');
    assert.deepStrictEqual(hear(1000), []);
    const words = p.el('move-notice').querySelector('.move-notice-text').textContent;
    assert.ok(words, 'shown meanwhile');
    await returnStream(p, stream);
    assert.deepStrictEqual(hear(8000), [words]);
  });

  await test('a slow open is put to a screen reader once for a press, also when the link is lost and comes back', async () => {
    const p = glancePage();
    const stream = liveStream(p);
    stream.sources[0].open();
    stream.sources[0].send('continuity', { state: 'connected' });
    const hear = listener(p);
    let fail;
    const go = () => p.win.solMoves.run({ to: { view: 'today' }, again: go }, ({ signal }) => new Promise((_, reject) => {
      fail = reject;
      signal.addEventListener('abort', () => reject(signal.reason));
    }));
    const shown = () => p.el('move-notice')?.querySelector('.move-notice-text').textContent;
    go();
    await settle();
    assert.deepStrictEqual(hear(3000), [OPENING]);
    for (const time of ['once', 'twice']) {
      await loseStream(p, stream);
      assert.strictEqual(p.el('move-notice'), null, `control: ${time}, the reconnect layer speaks for the lost link`);
      await returnStream(p, stream);
      assert.deepStrictEqual([hear(4000), shown()], [[], OPENING], `lost ${time}: it stands again and isn't put to one again`);
      assert.strictEqual(p.el('move-notice').querySelectorAll('button').length, 1, 'with its cancel');
    }
    fail(new Error('no'));
    await settle();
    assert.deepStrictEqual(hear(4000), [NOT_OPENED], 'that it failed is said');
    p.el('move-notice').querySelectorAll('button').find((button) => button.textContent === 'try again').click();
    await settle();
    assert.deepStrictEqual(hear(4000), [OPENING], 'a new press is said anew');
  });

  await test('an open that gets slow while the link is lost is put to a screen reader once it is back', async () => {
    const p = glancePage();
    const stream = liveStream(p);
    stream.sources[0].open();
    stream.sources[0].send('continuity', { state: 'connected' });
    const hear = listener(p);
    await loseStream(p, stream);
    p.win.solMoves.run({ to: { view: 'today' } }, ({ signal }) => new Promise((_, reject) => signal.addEventListener('abort', () => reject(signal.reason))));
    await settle();
    assert.deepStrictEqual([hear(2500), p.el('move-notice')], [[], null], 'control: nothing while it is lost');
    await returnStream(p, stream);
    assert.deepStrictEqual(hear(4000), [OPENING]);
  });

  // An open from a link in the page, in any part of it, with what happens on the way.
  function opens(p, touched) {
    const ends = [];
    const links = (...all) => all.map((given) => {
      const link = p.doc.createElement('a');
      Object.entries({ href: '/app/memories/', ...given }).forEach(([name, value]) => (name === 'text' ? link.textContent = value : link.setAttribute(name, value)));
      return link;
    });
    const press = (node) => {
      if (!touched) { node.focus(); p.key('Enter'); } else if (node.tagName === 'A') p.doc.focused = p.doc.body;
      p.doc.dispatch(node, { type: 'click', bubbles: true, detail: touched ? 1 : 0 });
    };
    const go = () => p.win.solMoves.run({ to: { view: 'memories' }, again: go }, ({ signal }) => new Promise((_, reject) => {
      ends.push(() => reject(new Error('no')));
      signal.addEventListener('abort', () => reject(signal.reason));
    }));
    const ask = async () => {
      const answer = p.win.SolQuestion.ask({ message: 'leave?', action: 'leave' });
      press(p.doc.querySelector('[data-question-accept]'));
      assert.strictEqual(await answer, true, 'control: the answer is yes');
      p.frame();
    };
    const button = (label) => p.el('move-notice').querySelectorAll('button').find((node) => node.textContent === label);
    const answer = async (label) => { press(button(label)); await settle(); };
    return { links, press, go, ask, answer, fail: async () => { ends.at(-1)(); await settle(); } };
  }

  for (const touched of [false, true]) {
    const by = touched ? 'touch' : 'key';
    await test(`after a question that was answered, the notice leads back to the link it was about: by ${by}`, async () => {
      for (const questions of [1, 2]) for (const how of ['cancel', 'close', 'try again', 'an edit']) {
        const p = glancePage();
        const why = `${questions}, ${how}`;
        const { links, press, go, ask, answer, fail } = opens(p, touched);
        const [link] = links({ text: 'memories' });
        const field = p.doc.createElement('input');
        p.el('main-content').append(link, field);
        press(link);
        for (let n = 0; n < questions; n += 1) await ask();
        assert.ok(!p.doc.querySelector('.convey-question'), 'control: the question is gone');
        go();
        await settle();
        if (how === 'an edit') { p.tick(600); field.focus(); p.doc.dispatch(field, { type: 'input', bubbles: true }); }
        p.tick(2200);
        if (['close', 'try again'].includes(how)) { await fail(); p.tick(600); }
        await answer(how === 'an edit' ? 'cancel' : how);
        assert.ok(p.doc.activeElement === (how === 'an edit' ? field : link), `${why}: focus on ${p.doc.activeElement.tagName}`);
        if (how !== 'try again') continue;
        p.tick(2200);
        await answer('cancel');
        assert.ok(p.doc.activeElement === link, `${why}: and again after the second try`);
      }
    });

    await test(`a link that is drawn again meanwhile is found only if it is certain which it was: by ${by}`, async () => {
      const same = { text: 'monday', 'data-place-part': 'open' };
      const look = { text: 'monday', 'data-look': 'day' };
      for (const when of ['before the notice', 'beside it']) for (const [what, others, found] of [
        ['a look shares the address', [look], true],
        ['another action shares it', [{ text: 'edit monday', 'data-place-part': 'open' }], true],
        ['two alike', [same], false],
        ['it is gone', null, false]
      ]) {
        const p = glancePage();
        const why = `${when}, ${what}`;
        const { links, press, go, answer } = opens(p, touched);
        const [link] = links(same);
        const list = p.doc.createElement('div');
        const [menu] = links(same);
        const rail = p.doc.createElement('nav');
        rail.setAttribute('id', 'app-rail');
        rail.append(menu);
        p.doc.body.append(rail);
        p.el('main-content').append(list);
        list.append(link);
        press(link);
        go();
        await settle();
        const redraw = () => { const all = others ? links(same, ...others) : []; list.replaceChildren(...all); return all[0]; };
        let now;
        if (when === 'before the notice') { p.tick(600); now = redraw(); p.tick(1600); } else { p.tick(2200); now = redraw(); }
        const stood = p.doc.activeElement;
        await answer('cancel');
        const at = p.doc.activeElement;
        if (found) assert.ok(at === now, `${why}: on ${at.textContent || at.tagName}`);
        else assert.ok(at === (touched ? stood : p.el('main-content')), `${why}: ${touched ? 'left where it was' : 'on the page itself'}, not on ${at.tagName}`);
      }
    });

    await test(`a view that draws the link again and puts focus on it itself is followed: by ${by}`, async () => {
      const p = glancePage();
      const { links, press, go, answer } = opens(p, touched);
      const alike = () => links({ text: 'open' }, { text: 'open' });
      const list = p.doc.createElement('div');
      p.el('main-content').append(list);
      let now = alike();
      list.append(...now);
      press(now[1]);
      go();
      await settle();
      p.tick(300);
      now = alike();
      list.replaceChildren(...now);
      now[1].focus();
      p.tick(2000);
      await answer('cancel');
      assert.ok(p.doc.activeElement === now[1], 'the second of two alike, which only the view can tell');
    });

    await test(`a menu that is drawn again keeps its link whatever it counts, and one that is hidden by now gets no focus: by ${by}`, async () => {
      for (const [what, count, hidden] of [['the same', '', false], ['another count', ' 3 to review', false], ['hidden', null, true], ['another count, hidden', ' 3 to review', true]]) {
        const p = glancePage();
        const { links, press, go, answer } = opens(p, touched);
        const rail = p.doc.createElement('nav');
        rail.setAttribute('id', 'app-rail');
        const menu = (counted) => links({ text: `memories${counted}`, 'data-app-name': 'memories' }, { text: 'entities', 'data-app-name': 'entities', href: '/app/entities/' });
        rail.append(...menu(' 1 to review'));
        p.doc.body.append(rail);
        const [other] = links({ text: 'memories' });
        p.el('main-content').append(other);
        press(rail.children[0]);
        go();
        await settle();
        p.tick(2200);
        if (count !== null) rail.replaceChildren(...menu(count));
        rail.hidden = hidden;
        await answer('cancel');
        if (hidden) assert.ok(p.doc.activeElement === (touched ? p.doc.body : p.el('main-content')), `${what}: on ${p.doc.activeElement.tagName}`);
        else assert.ok(p.doc.activeElement === rail.children[0], `${what}: on ${p.doc.activeElement.textContent}`);
        assert.ok(p.doc.activeElement !== other, `${what}: nor on one elsewhere with its address`);
      }
    });
  }

  await test('a panel that is hidden by now gets no focus: it goes to where it was as the notice came, or where the view put it since', async () => {
    for (const again of [false, true]) for (const [what, touched] of [['a touch, with focus on the row', true], ['a key, and the panel closed by a press', false], ['a key, and nothing had focus since', null]]) {
      const p = glancePage();
      const why = `${what}, ${again ? 'drawn again' : 'as it was'}`;
      const { panel, card, links, draw, press, answer, fail } = beside(p);
      await press(links[0], !touched);
      p.tick(2200);
      if (touched) assert.ok(p.doc.activeElement === card, `control: ${why}: focus is still on the row`);
      await fail();
      p.tick(600);
      if (again) draw();
      if (touched === false) {
        // As Activities closes it: a press on its close, and focus on the row at once.
        const close = p.doc.createElement('button');
        panel.append(close);
        ['mousedown', 'click'].forEach((type) => p.doc.dispatch(close, { type, bubbles: true, detail: 1 }));
        panel.hidden = true;
        card.focus();
        // The notice is back by the page's edge, and Tab comes past others on the way to it.
        const past = p.doc.createElement('button');
        p.el('main-content').append(past);
        p.key('Tab');
        past.focus();
        p.doc.dispatch(past, { type: 'keyup', key: 'Tab', bubbles: true });
      }
      panel.hidden = true;
      await answer('close');
      const wanted = touched === null ? p.el('main-content') : card;
      assert.ok(p.doc.activeElement === wanted, `${why}: on ${p.doc.activeElement.tagName}`);
    }
  });

  await test('focus that the reconnect dialog takes along is not where the owner went: after a touch cancel leads to the link', async () => {
    for (const where of ['page', 'sheet']) {
      const p = glancePage();
      const stream = liveStream(p);
      stream.sources[0].open();
      stream.sources[0].send('continuity', { state: 'connected' });
      const { links, press, go, answer } = opens(p, true);
      const heading = p.doc.createElement('button');
      let link;
      if (where === 'sheet') ({ link } = sheetOver(p, heading));
      else { [link] = links({ text: 'memories' }); p.el('main-content').append(heading, link); }
      heading.focus();
      p.doc.dispatch(link, { type: 'click', bubbles: true, detail: 1 });
      go();
      await settle();
      p.tick(2200);
      for (const time of ['once', 'twice']) {
        await loseStream(p, stream);
        // Long after the press on it, as when the link comes back by itself.
        await returnStream(p, stream, 600);
        p.tick(600);
        assert.ok(p.doc.activeElement !== link, `control: ${where}, ${time}: focus isn't on the link`);
      }
      await answer('cancel');
      assert.ok(p.doc.activeElement === link, `${where}: on ${p.doc.activeElement.tagName}`);
    }
  });

  await test('the way back is one button, kept as it changes, and calls the latest answer', () => {
    const p = glancePage();
    const slot = p.doc.createElement('div');
    p.doc.body.append(slot);
    const calls = [];
    const draw = (position, name = 'first') => p.win.SolReturn.render(slot, { view: 'curation', label: 'suggestions', position, onReturn: () => calls.push(name) });
    draw({ at: 4, of: 7 });
    const button = slot.querySelector('button');
    const count = button.querySelector('.sol-return-position');
    assert.ok(button.textContent.includes('suggestions'));
    assert.ok(!count.hidden && count.textContent.includes('4') && count.textContent.includes('7'));
    button.focus();
    draw({ at: 5, of: 7 }, 'second');
    assert.ok(slot.querySelector('button') === button && p.doc.activeElement === button, 'the same button, still in focus');
    assert.ok(count.textContent.includes('5'));
    button.click();
    assert.deepStrictEqual(calls, ['second']);
    for (const wrong of [null, undefined, { at: 8, of: 7 }, { at: 0, of: 7 }, { at: 4 }, { at: '4', of: '7' }]) {
      draw(wrong);
      assert.ok(count.hidden && !count.textContent, JSON.stringify(wrong));
    }
    p.win.SolReturn.render(slot, null);
    assert.strictEqual(slot.children.length, 0);
    p.win.SolReturn.render(slot, null);
  });

  // ---- an entry in Memories, in a glance (memory_preview.js)

  const MEMORY = '/app/memories/20260309';
  const said = (time, text, more = {}) => ({ type: 'audio', time, timestamp: Date.UTC(2026, 2, 9, ...time.split(':').map(Number)), markdown: text, ...more });
  // `answers` is by address. One that is an Error is a read that failed.
  async function memoryPage(href, answers) {
    const p = glancePage();
    const asked = [];
    p.win.location = { href: 'http://journal.test/app/curation/' };
    p.win.SolStore = Object.assign({}, p.win.SolStore, {
      scope: () => ({ read: async (url) => {
        asked.push(url);
        if (!(url in answers) || answers[url] instanceof Error) throw answers[url] || Object.assign(new Error('gone'), { status: 404 });
        return answers[url];
      } }),
    });
    const handle = p.win.SolMemoryPreview.open({ href });
    await settle();
    const lines = p.layer().querySelectorAll('.sol-memory-line');
    return {
      p, asked, handle, lines,
      here: lines.filter((line) => line.getAttribute('aria-current') === 'true').map((line) => line.querySelector('.sol-memory-text').textContent),
      full: p.part('full').getAttribute('href'),
      audio: p.layer().querySelector('audio'),
    };
  }

  await test('a recording is shown around the second its link names, its player waiting there', async () => {
    const chunks = Array.from({ length: 12 }, (_, i) => said(`09:00:${String(10 + i * 4).padStart(2, '0')}`, `line ${i}`));
    const href = `${MEMORY}?stream=desk#090000_300/audio/090030`;
    const seen = await memoryPage(href, { '/app/transcripts/api/segment/20260309/desk/090000_300': { chunks, audio_file: '/audio.flac' } });
    assert.deepStrictEqual(seen.here, ['line 5'], 'the line being said then');
    assert.strictEqual(seen.lines.length, 6);
    assert.strictEqual(seen.full, href, 'the way to all of it is the link it was given');
    assert.strictEqual(seen.audio.currentTime || 0, 0);
    // The stand-in has no `play`, so a player that started by itself would throw.
    seen.p.doc.dispatch(seen.audio, { type: 'loadedmetadata' });
    assert.strictEqual(seen.audio.currentTime, 20);

    // With no second named, it is how the recording starts.
    const start = await memoryPage(`${MEMORY}?stream=desk#090000_300`, { '/app/transcripts/api/segment/20260309/desk/090000_300': { chunks } });
    assert.deepStrictEqual(start.here, []);
    assert.strictEqual(start.lines[0].querySelector('.sol-memory-text').textContent, 'line 0');
    assert.strictEqual(start.audio, null);
  });

  await test('a message is shown from its passage, and a name the journal guesses says so', async () => {
    const text = 'first part\n\nsecond part';
    const turn = (id, author) => ({ type: 'transcript', time: null, text, message: { turn_id: id, author, blocks: [{ start: 0, end: 10 }, { start: 12, end: 23 }] } });
    const seen = await memoryPage(`${MEMORY}?stream=import.claude&turn=b&at=14#101500_300/transcript`, {
      '/app/transcripts/api/segment/20260309/import.claude/101500_300': { chunks: [turn('a', 'Ana'), turn('b', 'Ben')] },
    });
    assert.strictEqual(seen.here.length, 1);
    assert.ok(seen.here[0].includes('second part') && !seen.here[0].includes('first part'));

    const names = [{ confidence_state: 'high', name: 'Mia' }, { confidence_state: 'medium', name: 'Mia' }, { confidence_state: 'unknown', name: 'Mia' }];
    const spoken = await memoryPage(`${MEMORY}?stream=desk#090000_300`, {
      '/app/transcripts/api/segment/20260309/desk/090000_300': { chunks: names.map((label) => said('09:00:10', 'hello', { speaker_label: label })) },
    });
    const who = spoken.lines.map((line) => line.querySelector('b')?.textContent || '');
    assert.strictEqual(who[0], 'Mia');
    assert.ok(who[1].includes('Mia') && who[1] !== 'Mia', 'a likely name is not stated as known');
    assert.strictEqual(who[2], '');
  });

  await test('a passage is found in any writing, and in a long message', async () => {
    const show = async (text, find) => {
      const at = Buffer.byteLength(text.slice(0, text.indexOf(find)));
      const ends = text.split('\n\n').reduce((all, part) => { const start = all.length ? all[all.length - 1].end + 2 : 0; return all.concat({ start, end: start + Buffer.byteLength(part) }); }, []);
      const seen = await memoryPage(`${MEMORY}?stream=import.claude&turn=b&at=${at}#101500_300/transcript`, {
        '/app/transcripts/api/segment/20260309/import.claude/101500_300': { chunks: [{ type: 'transcript', time: null, text, message: { turn_id: 'b', blocks: ends } }] },
      });
      return seen.here[0];
    };
    assert.strictEqual(await show('Résumé — ça va 👋\n\nsecond part here', 'second'), '…\n\nsecond part here');
    assert.strictEqual(await show('これは最初の段落です。\n\n次の段落です。', '次の'), '…\n\n次の段落です。');
    const long = 'première ligne ici. '.repeat(400);
    assert.ok((await show(`${long}the needle is here. ${long}`, 'needle')).includes('needle'));
    const dense = '長い文章'.repeat(3000);
    const seen = await show(`${dense}ここです${dense}`, 'ここです');
    assert.ok(seen.includes('ここです') && seen.length < 2000 && !seen.includes('\uFFFD'), 'cut in writing without spaces, between letters');
  });

  await test('a second in one tab is a line of that tab, and a message that is gone is not another one', async () => {
    const address = '/app/transcripts/api/segment/20260309/desk/090000_300';
    const frame = (time) => ({ type: 'screen', time, timestamp: 0, markdown: `### ${time}\n\n**an editor** with [a file](x)` });
    const chunks = [said('09:00:10', 'spoken'), frame('09:00:12'), frame('09:00:20'), said('09:00:30', 'later')];
    const seen = await memoryPage(`${MEMORY}?stream=desk#090000_300/audio/090020`, { [address]: { chunks } });
    assert.deepStrictEqual(seen.here, ['spoken']);
    const screen = await memoryPage(`${MEMORY}?stream=desk#090000_300/screen/090020`, { [address]: { chunks } });
    assert.deepStrictEqual(screen.here, ['an editor with a file'], 'its marks and its own time are off');
    const lost = await memoryPage(`${MEMORY}?stream=desk&turn=x&at=3#090000_300/transcript`, { [address]: { chunks: [said('09:00:10', 'another')] } });
    assert.strictEqual(lost.lines.length, 0);
    assert.ok(!lost.p.part('body').textContent.includes('another'));
  });

  await test('an entry that is gone says so, also to a screen reader, and leads to its day', async () => {
    const gone = await memoryPage(`${MEMORY}?stream=desk#090000_300`, {});
    const why = gone.p.part('body').textContent.trim();
    assert.ok(why && why !== gone.p.part('title').textContent);
    assert.deepStrictEqual(gone.p.part('card').children.at(-1).announced, [why]);
    assert.strictEqual(gone.full, MEMORY);
  });

  await test('a glow, whose words are kept another way, shows them', async () => {
    const picks = encodeURIComponent(JSON.stringify([['glow.phone', '090000_300']]));
    const seen = await memoryPage(`${MEMORY}?stream=glow.phone#090000_300`, {
      '/app/transcripts/api/segment/20260309/glow.phone/090000_300': { kind: 'glow', chunks: [] },
      [`/app/transcripts/api/browser/window/20260309?mode=picks&picks=${picks}`]: { items: [{ lines: [{ text: 'a thought', clock: '09:00:04' }] }] },
    });
    assert.deepStrictEqual(seen.lines.map((line) => line.querySelector('.sol-memory-text').textContent), ['a thought']);
  });

  await test('a link marked for a look opens one, a press for a new tab does not, and focus finds it redrawn', async () => {
    const p = glancePage();
    p.win.location = { href: 'http://journal.test/app/curation/' };
    p.win.SolStore = Object.assign({}, p.win.SolStore, { scope: () => ({ read: () => new Promise(() => {}) }) });
    const root = p.doc.createElement('div');
    p.el('main-content').append(root);
    const draw = () => {
      root.replaceChildren(...['one', 'two'].map((id) => {
        const row = p.doc.createElement('article');
        row.setAttribute('data-place', id);
        row.innerHTML = `<a data-look="moment" data-place-part="evidence" href="${MEMORY}?stream=desk#0${id === 'one' ? 8 : 9}0000_300">${id}</a>`;
        return row;
      }));
      return root.querySelectorAll('a')[1];
    };
    const ends = new AbortController();
    p.win.SolGlance.listen(root, { signal: ends.signal });
    const press = (link, keys = {}) => { const event = { type: 'click', bubbles: true, button: 0, ...keys }; p.doc.dispatch(link, event); return event; };
    let link = draw();
    press(link, { metaKey: true });
    press(link, { button: 1 });
    assert.strictEqual(p.layer(), null);
    press(link);
    assert.strictEqual(p.part('full').getAttribute('href'), `${MEMORY}?stream=desk#090000_300`);
    link = draw();
    p.key('Escape');
    await settle();
    assert.ok(p.doc.activeElement === link, 'the same link, in the list as it is now');
  });

  // ---- a person, in a glance (person_preview.js)

  await test('a late reply moves focus to close only when it removes the focused link', async () => {
    for (const scenario of ['gone', 'renamed', 'moved']) {
      const p = glancePage();
      const href = '/app/entities/#mia';
      p.win.location = { href: 'http://journal.test/app/curation/' };
      let reply;
      const pending = new Promise((resolve, reject) => {
        reply = () => scenario === 'renamed'
          ? resolve({ entity: { name: 'Mia Torres' } })
          : reject(Object.assign(new Error('gone'), { status: 404 }));
      });
      p.win.SolStore = { ...p.win.SolStore, scope: () => ({ read: () => pending }) };
      p.win.SolPersonPreview.open({ href, name: 'Mia' });
      const link = p.part('full');
      assert.ok(!link.hidden);
      link.focus();
      assert.ok(p.doc.activeElement === link);
      if (scenario === 'moved') p.part('card').focus();
      reply();
      await settle();
      if (scenario === 'renamed') {
        assert.strictEqual(p.part('title').textContent, 'Mia Torres');
        assert.ok(!link.hidden && p.doc.activeElement === link);
        assert.strictEqual(link.getAttribute('href'), href);
      } else {
        assert.ok(link.hidden);
        assert.ok(p.doc.activeElement === p.part(scenario === 'moved' ? 'card' : 'close'), scenario);
      }
      p.part('close').click();
      focusIs(p, 'unpair', 'closed');
    }
  });

  await test('a person is shown as the journal has them written down, and only read', async () => {
    const p = glancePage();
    const asked = [];
    let answer;
    p.win.location = { href: 'http://journal.test/app/curation/' };
    p.win.SolStore = Object.assign({}, p.win.SolStore, { scope: () => ({ read: async (url) => {
      asked.push(url);
      if (answer instanceof Error) throw answer;
      return { entity: answer };
    } }) });
    const root = p.doc.createElement('div');
    root.innerHTML = '<a data-look="person" data-look-name="Jordan Vance" href="/app/entities/#jordan%20vance">about</a>';
    p.el('main-content').append(root);
    p.win.SolGlance.listen(root, { signal: new AbortController().signal });
    const show = async (entity) => {
      answer = entity;
      p.doc.dispatch(root.querySelector('a'), { type: 'click', bubbles: true, button: 0 });
      const named = p.part('title').textContent;
      await settle();
      const seen = { named, title: p.part('title').textContent, kind: p.part('kind').textContent, full: !p.part('full').hidden && p.part('full').getAttribute('href'), lines: p.layer().querySelectorAll('.sol-person li').map((line) => line.textContent), body: p.part('body') };
      return seen;
    };
    const close = () => p.key('Escape');

    const facets = [{ name: 'work', title: 'Work', description: 'leads the <b>design</b> team' }, { name: 'home', title: 'Home' }];
    const whole = await show({ id: 'jordan vance', name: 'Jordan V.', type: 'Person', aka: ['JV', 'Jo'], total_observation_count: 3, last_active_day: '20260310', facets });
    assert.deepStrictEqual(asked, ['/app/entities/api/journal/entity/jordan%20vance']);
    assert.deepStrictEqual([whole.named, whole.title, whole.kind.toLowerCase(), whole.full], ['Jordan Vance', 'Jordan V.', 'person', '/app/entities/#jordan%20vance']);
    assert.strictEqual(whole.lines.length, 5);
    assert.strictEqual(whole.lines[0], 'leads the <b>design</b> team', 'as words, never as markup');
    close();

    const bare = await show({ id: 'jordan vance', name: 'Jordan Vance', type: 'Person' });
    assert.deepStrictEqual([bare.lines, Boolean(bare.full)], [[], true]);
    assert.ok(bare.body.textContent.includes('Jordan Vance'), 'it says there is nothing written down');
    close();

    root.querySelector('a').removeAttribute('data-look-name');
    assert.strictEqual((await show(answer)).named, 'about', 'with no name given, the words of the link');
    root.querySelector('a').setAttribute('data-look-name', 'Jordan Vance');
    close();

    const gone = await show(Object.assign(new Error('gone'), { status: 404 }));
    assert.strictEqual(gone.full, false, 'a name that was merged or deleted has no page to go to');
    assert.ok(gone.body.textContent.includes('Jordan Vance'));
    close();

    const failed = await show(Object.assign(new Error('busy'), { status: 503 }));
    assert.ok(failed.body.querySelector('.surface-state-retry') && failed.full);
  });

  await test('an entry that is gone offers its day, and a read that fails can be tried again', async () => {
    const gone = await memoryPage(`${MEMORY}?stream=desk#090000_300`, {});
    assert.strictEqual(gone.full, MEMORY);
    assert.ok(gone.p.part('body').textContent.length > 0);

    const address = '/app/transcripts/api/segment/20260309/desk/090000_300';
    const answers = { [address]: Object.assign(new Error('busy'), { status: 503 }) };
    const failing = await memoryPage(`${MEMORY}?stream=desk#090000_300`, answers);
    assert.strictEqual(failing.full, `${MEMORY}?stream=desk#090000_300`, 'nothing says it is gone');
    answers[address] = { chunks: [said('09:00:10', 'hello')] };
    failing.p.doc.dispatch(failing.p.part('body').querySelector('.surface-state-retry'), { type: 'click', bubbles: true });
    await settle();
    assert.strictEqual(failing.p.layer().querySelectorAll('.sol-memory-line').length, 1);

    // A link that names no device finds the one that has the entry.
    const old = await memoryPage(`${MEMORY}#090000_300`, { '/app/transcripts/api/day/20260309': { segments: [{ key: '090000_300', stream: 'desk' }] }, ...answers });
    assert.deepStrictEqual(old.asked, ['/app/transcripts/api/day/20260309', address]);
    assert.strictEqual(old.lines.length, 1);
  });

  // ---- an activity or an experience, in a glance (activity_preview.js)

  const PLACES = {
    activity: ['/app/activities/20260309?facet=work#work/stand%20up', '/app/activities/api/day/20260309/record/stand%20up?facet=work'],
    experience: ['/app/experiences/20260309#work/stand%20up', '/app/activities/api/day/20260309/experience/stand%20up?facet=work'],
  };
  // `answer` is what the journal says, or the status of a read that failed.
  async function recordPage(what, answer, stream = '') {
    const p = glancePage();
    const [place, address] = PLACES[what];
    const href = place + stream;
    const page = { p, asked: [], answer, href, address };
    p.win.location = { href: 'http://journal.test/app/experiences/' };
    p.win.SolStore = Object.assign({}, p.win.SolStore, {
      scope: () => ({ read: async (url) => {
        page.asked.push(url);
        if (typeof page.answer === 'number') throw Object.assign(new Error('no'), { status: page.answer });
        return page.answer;
      } }),
    });
    page.handle = p.win.SolActivityPreview.open({ href });
    await settle();
    page.body = () => p.part('body').textContent;
    page.full = () => p.part('full').getAttribute('href');
    return page;
  }

  await test('an activity or experience is read as the journal has it, and its link goes to all of it', async () => {
    const activity = await recordPage('activity', { record: { title: 'Stand-up', description: 'We met.', details: 'the plan <b>as written</b>', segments: ['093000_300', '100000_300'] } });
    const experience = await recordPage('experience', { experience: {
      title: 'Stand-up', summary: 'We met.', started_at: '2026-03-09T09:30:00', ended_at: '2026-03-09T10:05:00',
      moments: [{ summary: 'the plan', started_at: '2026-03-09T09:30:00' }, { summary: '' }],
    } });
    for (const seen of [activity, experience]) {
      assert.deepStrictEqual(seen.asked, [seen.address]);
      assert.strictEqual(seen.p.part('title').textContent, 'Stand-up');
      assert.ok(seen.body().includes('We met.') && seen.body().includes('the plan'));
      assert.strictEqual(seen.full(), seen.href);
    }
    assert.strictEqual(activity.p.part('source').textContent, experience.p.part('source').textContent, 'the same time is written the same way');
    assert.ok(activity.body().includes('<b>as written</b>'), 'its words are shown, as in Activities, and never read as markup');
    assert.strictEqual(experience.p.layer().querySelectorAll('.sol-memory-line').length, 1, 'a moment with no words is not a row');

    // As the journal writes one up: its first sentence is the title and the description too.
    const written = await recordPage('activity', { record: { title: 'We met.', description: 'We met.', story: { body: 'We met. Then lunch.' }, segments: [] } });
    assert.strictEqual(written.body(), 'We met. Then lunch.');
  });

  await test('a link that names a stream shows only the activity in that one', async () => {
    // Which stream it is in is the journal's to tell, and empty when it can't: the
    // record leaves out the name of the default one too.
    for (const [stream, meant, same] of [['desk', '/desk', true], ['desk', '', true], ['_default', '/_default', true], ['_default', '', true], ['', '/_default', false], ['', '', true], ['phone', '/desk', false], ['', '/desk', false], ['desk', '/_default', false]]) {
      const record = { title: 'Edited since', description: 'We met.', segments: [], ...(stream && stream !== '_default' ? { stream } : {}) };
      const page = await recordPage('activity', { record, effective_stream: stream }, meant);
      const label = `${stream || 'none'} for ${meant || 'any'}`;
      assert.deepStrictEqual(page.asked, [page.address], label);
      assert.strictEqual(page.p.part('title').textContent === 'Edited since', same, label);
      assert.strictEqual(page.body().includes('We met.'), same, label);
      assert.strictEqual(page.full(), same ? page.href : '/app/activities/20260309?facet=work', label);
    }
  });

  await test('one with nothing written, gone, or that can not be read says which', async () => {
    const bare = { activity: { record: { title: 'Stand-up', segments: [] } }, experience: { experience: { title: 'Stand-up', summary: '', moments: [] } } };
    for (const what of Object.keys(PLACES)) {
      const empty = await recordPage(what, bare[what]);
      const gone = await recordPage(what, 404);
      const failed = await recordPage(what, 503);
      const said = [empty, gone, failed].map((page) => page.body());
      assert.ok(said.every((text) => text.trim()) && new Set(said).size === 3, what);
      assert.strictEqual(empty.full(), empty.href);
      assert.strictEqual(gone.full(), { activity: '/app/activities/20260309?facet=work', experience: '/app/experiences/20260309' }[what]);
      assert.strictEqual(failed.full(), failed.href, 'nothing says it is gone');
      assert.deepStrictEqual(gone.p.part('card').children.at(-1).announced, [gone.body()]);
      failed.answer = bare[what];
      failed.p.doc.dispatch(failed.p.part('body').querySelector('.surface-state-retry'), { type: 'click', bubbles: true });
      await settle();
      assert.strictEqual(failed.p.part('title').textContent, 'Stand-up');
    }
  });

  // ---- where a notice stands

  // This DOM has no layout, so the case says where things are: a dock, and what else is
  // pinned, each from its top to the bottom of the window, how tall each notice is, and how
  // far the page goes on.
  function layout(p, { high = 860, tall = 130 } = {}) {
    const { win, doc } = p;
    const pins = [];
    // `tall`: what a notice takes by itself. `talls`: by its title, where they differ. `asked`:
    // how often the page was asked what is at a point.
    const page = { high, tall, talls: {}, pins, across: [12, 424], long: 2000, asked: 0 };
    doc.tallOf = (card) => parseFloat(card.style.height) || page.talls[card.querySelector('.notification-title')?.textContent] || page.tall;
    const root = doc.documentElement;
    const values = {};
    root.style = { setProperty: (name, value) => { values[name] = value; } };
    page.px = (name) => parseInt(values[name] || '0', 10);
    win.innerWidth = 436;
    Object.defineProperty(win, 'innerHeight', { get: () => page.high, configurable: true });
    // Where an element is on the page. It moves as the page scrolls, unless it is pinned.
    page.put = (el, top, height = 44, left = 20, right = left + 60) => {
      el.getBoundingClientRect = () => ({ top: top - page.scroller.scrollTop, bottom: top + height - page.scroller.scrollTop, height, left, right });
      el.moved = 0;
      el.scrollIntoView = ({ block }) => {
        assert.strictEqual(block, 'nearest');
        el.moved += 1;
        const at = el.getBoundingClientRect();
        const { scrollHeight, clientHeight } = page.scroller;
        const by = Math.max(0, at.bottom - (page.high - page.px('--notice-clear')));
        page.scroller.scrollTop = Math.min(scrollHeight - clientHeight, page.scroller.scrollTop + by);
      };
      return el;
    };
    let scrolled = 0;
    page.scroller = {
      get scrollTop() { return scrolled; },
      set scrollTop(to) { scrolled = Math.max(0, Math.min(to, this.scrollHeight - this.clientHeight)); },
      get scrollHeight() { return Math.max(page.high, page.long + page.px('--notice-room')); },
      get clientHeight() { return page.high; },
    };
    Object.defineProperty(doc, 'scrollingElement', { get: () => page.scroller, configurable: true });
    page.pin = (top, style = { position: 'fixed' }, inside = null) => {
      const el = doc.createElement('div');
      (inside || doc.body).appendChild(el);
      pins.push({ el, top, style });
      el.getBoundingClientRect = () => {
        const one = pins.find((each) => each.el === el) || { top: 0, bottom: 0 };
        const bottom = one.bottom ?? page.high;
        return { top: one.top, bottom, height: bottom - one.top, left: one.left ?? 0, right: one.right ?? win.innerWidth };
      };
      return el;
    };
    const center = p.el('notification-center');
    const styleOf = win.getComputedStyle;
    win.getComputedStyle = (el) => ({
      getPropertyValue: (name) => (el === root && name === '--app-dock-safe-bottom' ? `${page.own || 0}px` : ''),
      ...styleOf(el),
      bottom: el === center ? `${page.px('--notice-foot') + 8}px` : 'auto',
      overflowY: 'visible',
      ...(pins.find((one) => one.el === el) || {}).style,
    });
    // `changing`: a view transition runs, and the browser finds the page itself everywhere.
    doc.elementsFromPoint = (x, y) => {
      page.asked += 1;
      if (y < 0) return [];
      if (page.changing) return [root];
      const under = y < page.ends ? p.el('main-content') : root;
      const at = pins.filter((one) => y >= one.top && y < (one.bottom ?? page.high) && x >= (one.left ?? 0) && x < (one.right ?? Infinity)).sort((one, other) => (one.el.contains(other.el) ? 1 : -1));
      return [...at.map((one) => one.el), under];
    };
    // Below the end of a short view there is only the page itself, in a window with no dock.
    page.ends = Infinity;
    doc.body.getBoundingClientRect = () => ({ top: -page.scroller.scrollTop, left: 0, width: win.innerWidth });
    const cardsIn = (leaving) => Array.from(center.querySelectorAll('.notification-card')).filter((card) => card.classList.contains('notification-card--dismissing') === leaving);
    const height = (cards) => cards.reduce((sum, card) => sum + card.offsetHeight + 8, 0);
    // The ones that stay take what app.js lets them. One that is leaving has its place beside them.
    center.getBoundingClientRect = () => {
      const bottom = page.high - Math.max(page.px('--notice-foot'), page.own || 0) - 8;
      const stay = Math.min(height(cardsIn(false)) - 8, page.px('--notice-most') || Infinity);
      const all = Math.max(0, stay + (stay > 0 ? 8 : 0) + height(cardsIn(true)) - 8);
      return { top: bottom - all, bottom, height: all, left: page.across[0], right: page.across[1] };
    };
    // Where app.js measures them: as wide as they are, and as high as the window.
    const made = doc.createElement;
    doc.createElement = (tag) => {
      const el = made(tag);
      el.getBoundingClientRect = () => (el.classList.contains('notification-center--sizes')
        ? { top: 0, bottom: page.flat ? 0 : page.high, height: page.flat ? 0 : page.high, left: page.across[0], right: page.across[1] }
        : Element.prototype.getBoundingClientRect.call(el));
      return el;
    };
    page.center = center;
    page.root = root;
    page.away = () => center.classList.contains('notification-center--away');
    // One that nothing moves: what it stands in doesn't scroll, or is at its end.
    page.stick = (el, top, height = 44) => {
      page.put(el, top, height);
      el.getBoundingClientRect = () => ({ top, bottom: top + height, height, left: 20, right: 80 });
      el.scrollIntoView = () => { el.moved += 1; };
      return el;
    };
    page.button = (...at) => page.put(p.el('main-content').appendChild(doc.createElement('button')), ...at);
    // A key that leaves the focus on `to`, or a press that does.
    page.key = (to) => {
      doc.pressed = false;
      doc.dispatch(doc.activeElement || doc.body, { type: 'keydown', key: 'Tab', bubbles: true });
      to?.focus();
      p.frame();
    };
    page.press = (to) => { doc.pressed = true; to.focus(); p.tick(500); };
    return page;
  }

  await test('a notice stands over the dock and what is pinned above it, and follows as that changes', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const id = receipt(p, { autoDismiss: 0 });
    assert.strictEqual(page.px('--notice-foot'), 66, 'over the dock');
    assert.strictEqual(page.px('--notice-room'), 66 + 8 + 130 + 8, "the page's end is clear of the dock and the notice");
    const bar = page.pin(740, { position: 'sticky', bottom: '66px' });
    page.pins.at(-1).bottom = 794;
    p.tick(500);
    assert.strictEqual(page.px('--notice-foot'), 120, 'over a save bar that came with an edit');
    page.pins.splice(page.pins.findIndex((one) => one.el === bar), 1);
    page.pin(740, { position: 'sticky' });
    page.pins.at(-1).bottom = 794;
    p.tick(500);
    assert.strictEqual(page.px('--notice-foot'), 66, 'a heading that sticks to the top and passes there moves nothing');
    p.notices().dismiss(id);
    assert.strictEqual(page.px('--notice-room'), 0, 'the room goes with the notice');
  });

  await test('beside the rail a notice stands at the foot, not on top of the entries in the rail', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    p.win.innerWidth = 768;
    page.across = [124, 756];
    const rail = page.pin(0);
    rail.id = 'app-rail';
    page.pins.at(-1).right = 112;
    for (let top = 0; top < page.high; top += 60) {
      page.pin(top, {}, rail);
      Object.assign(page.pins.at(-1), { bottom: top + 60, right: 112 });
    }
    const id = receipt(p, { autoDismiss: 0 });
    assert.ok(p.card(id) && !page.away());
    assert.strictEqual(page.px('--notice-foot'), 0);
  });

  await test('on a view that ends far above the foot of a wide window a notice shows, and comes to rest', async () => {
    for (const [high, ends] of [[860, 720], [860, 640], [860, 90], [1300, 900], [1300, 300]]) for (const dialog of [false, true]) {
      const name = `${ends} of ${high}${dialog ? ', after a dialog' : ''}`;
      const p = makePage({ notices: true });
      const page = layout(p, { high });
      p.win.innerWidth = 1280;
      page.across = [876, 1256];
      page.long = ends;
      if (!dialog) page.ends = ends;
      const id = receipt(p);
      if (dialog) {
        openView(p);
        p.frame();
        page.ends = ends;
        p.tick(2000);
        p.hideDialog('view-dialog');
        p.frame();
      }
      p.tick(600);
      assert.ok(p.card(id) && !page.away() && page.px('--notice-foot') === 0, `${name}: there, at the foot`);
      const asked = page.asked;
      p.tick(4000);
      assert.ok(page.asked - asked < 800, `${name}: ${page.asked - asked} points in 4 s`);
      p.tick(LIFE);
      assert.ok(!up(p, id), `${name}: its time runs`);
    }
  });

  await test('what changed under a view transition is seen right after it, with nothing pinned', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    p.win.innerWidth = 1280;
    page.across = [876, 1256];
    receipt(p, { autoDismiss: 0 });
    p.tick(1000);
    openView(p);
    p.frame();
    p.tick(500);
    // Opening something in full takes its dialog away while the view changes.
    page.changing = true;
    p.hideDialog('view-dialog');
    p.frame();
    p.tick(1000);
    page.changing = false;
    p.tick(450);
    assert.ok(!page.away() && !page.center.classList.contains('notification-center--waits'), 'they are back');
    page.changing = true;
    const field = page.stick(p.el('main-content').appendChild(p.doc.createElement('textarea')), 760, 60);
    field.getBoundingClientRect = () => ({ top: 760, bottom: 820, height: 60, left: 900, right: 1200 });
    page.key(field);
    p.tick(1000);
    page.changing = false;
    p.tick(450);
    assert.ok(page.away(), 'never over a field that got the focus meanwhile');
  });

  await test('a lock in the last moments of a notice keeps it, with all of its time', async () => {
    // Its time ends between two looks, which come every 400 ms, and none is left after the lock.
    const time = LIFE - 100;
    for (const left of [250, 20]) {
      const p = makePage({ notices: true });
      layout(p).pin(794);
      const id = receipt(p, { autoDismiss: time });
      p.tick(time - left);
      assert.ok(up(p, id), 'it is there until its time ends');
      const { documentElement } = p.doc;
      documentElement.setAttribute('data-dashboard-covered', '');
      p.tick(5000);
      assert.ok(up(p, id), `${left} ms before its end: nobody saw it go`);
      documentElement.removeAttribute('data-dashboard-covered');
      p.tick(time - 100);
      assert.ok(up(p, id), 'unlocked, it has all of its time');
      p.tick(1000);
      assert.ok(!up(p, id));
    }
  });

  // The lock's screen: nothing under it has a height, and the browser goes to the page's top.
  const cover = (p, page) => {
    const { getBoundingClientRect } = page.center;
    const was = page.scroller.scrollTop;
    page.root.setAttribute('data-dashboard-covered', '');
    page.flat = true;
    page.center.getBoundingClientRect = () => ({ top: 0, bottom: 0, height: 0, left: 0, right: 0 });
    page.scroller.scrollTop = 0;
    return () => {
      page.root.removeAttribute('data-dashboard-covered');
      page.flat = false;
      page.center.getBoundingClientRect = getBoundingClientRect;
      page.scroller.scrollTop = was;
    };
  };

  await test("behind the lock's screen the page keeps its room and a notice its time", async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    page.long = 2000;
    const id = receipt(p);
    p.tick(1000);
    page.scroller.scrollTop = 1e6;
    const [was, room] = [page.scroller.scrollTop, page.px('--notice-room')];
    assert.ok(room > 0 && was === 2000 + room - page.high);
    const uncover = cover(p, page);
    p.tick(LIFE * 2);
    assert.ok(up(p, id) && page.px('--notice-room') === room, 'nothing changes behind it');
    uncover();
    assert.strictEqual(page.scroller.scrollTop, was, 'the owner is where they were');
    p.tick(500);
    assert.ok(p.card(id) && !page.away(), 'and the notice is there');
    p.tick(LIFE + 500);
    assert.ok(!up(p, id), 'with its time');
  });

  await test("behind the lock's screen the owner's place is kept with the notice gone, too", async () => {
    for (const gone of ['before the lock', 'behind it']) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      page.long = 2000;
      const panel = page.pin(100);
      Object.assign(page.pins.at(-1), { bottom: 780 });
      panel.className = 'notice-room';
      Object.assign(panel, { scrollTop: 0, scrollHeight: 900, clientHeight: 400, checkVisibility: () => !page.flat });
      const rooms = () => [page.px('--notice-room'), parseFloat(panel.style.getPropertyValue('--notice-over')) || 0];
      const id = receipt(p, { autoDismiss: 0 });
      p.tick(1000);
      const had = rooms();
      assert.ok(had[0] > 0 && had[1] > 0);
      page.scroller.scrollTop = 1e6;
      const was = page.scroller.scrollTop;
      panel.scrollHeight += had[1];
      const end = panel.scrollTop = panel.scrollHeight - panel.clientHeight;
      if (gone === 'before the lock') p.notices().dismiss(id);
      p.tick(1000);
      const uncover = cover(p, page);
      panel.scrollTop = 0;
      if (gone === 'behind it') p.notices().dismiss(id);
      p.tick(5000);
      assert.deepStrictEqual(rooms(), had, `gone ${gone}: nothing changes behind it`);
      uncover();
      panel.scrollTop = end;
      p.tick(1000);
      assert.deepStrictEqual([page.scroller.scrollTop, ...rooms()], [was, ...had], `gone ${gone}: the owner is where they were`);
      page.scroller.scrollTop = 0;
      panel.scrollTop = 0;
      p.tick(1000);
      assert.deepStrictEqual([...rooms(), p.notices()._footWatch], [0, 0, null], `gone ${gone}: and the room goes once they scroll back`);
    }
  });

  await test('with no notice left, no element of a view is held', async () => {
    for (const how of ['its time', 'dismiss', 'dismissAll']) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      page.key(page.button(300));
      const id = receipt(p, how === 'its time' ? {} : { autoDismiss: 0 });
      p.tick(1000);
      assert.ok(p.notices()._field, 'it looks at what the owner is in');
      if (how === 'its time') p.tick(LIFE + 500);
      else p.notices()[how](id);
      assert.deepStrictEqual([up(p, id), p.notices()._field], [false, null], how);
    }
  });

  await test('one that comes back after a dialog comes as soon as the others', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const [a, , c] = ['a', 'b', 'c'].map((title) => receipt(p, { title, autoDismiss: 0 }));
    p.tick(1000);
    openView(p);
    p.frame();
    p.notices().dismiss(c);
    p.tick(1000);
    p.hideDialog('view-dialog');
    p.frame();
    p.tick(600);
    assert.ok(p.card(a) && !page.away());
    page.key(page.stick(p.el('main-content').appendChild(p.doc.createElement('button')), 100));
    p.notices()._stack.map((n) => n.id).forEach((id) => {
      const x = p.card(id).querySelector('.notification-close');
      p.doc.dispatch(x, { type: 'pointerdown', bubbles: true, pointerType: 'mouse' });
      p.doc.dispatch(x, { type: 'pointerup', bubbles: true, pointerType: 'mouse' });
      x.click();
      p.tick(1000);
    });
    assert.ok(!p.notices()._stack.length && p.notices()._field === null, 'and with none left, no element of a view is held');
  });

  await test('in a sheet too tall to stand over, a notice stays above the part that holds its save', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    const sheet = page.pin(200);
    page.pin(790, {}, sheet);
    receipt(p, { autoDismiss: 0 });
    assert.strictEqual(page.px('--notice-foot'), 70);
  });

  await test('a notice waits under a dialog, out of sight, and the focus can come back into it', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const id = receipt(p);
    const recover = p.card(id).querySelector('.notification-action');
    recover.focus();
    const kept = () => [page.px('--notice-foot'), page.px('--notice-room')];
    const before = kept();
    assert.ok(before[1] > 130);
    openView(p);
    p.frame();
    const bar = page.pin(500);
    p.tick(500);
    assert.deepStrictEqual(kept(), before, "the page stays where it is, whatever the dialog has at its own foot");
    bar.remove();
    page.pins.pop();
    const later = receipt(p, { title: 'another' });
    assert.ok(page.center.classList.contains('notification-center--waits') && !page.center.hasAttribute('hidden'));
    assert.ok(!p.card(later), 'one that comes meanwhile is drawn, and read out, once it can be seen');
    p.tick(LIFE * 2);
    p.hideDialog('view-dialog');
    p.frame();
    p.tick(500);
    assert.ok(!page.center.classList.contains('notification-center--waits'));
    assert.strictEqual(p.card(id).querySelector('.notification-action'), recover, 'it was not drawn anew');
    assert.ok(p.card(later) && up(p, id) && up(p, later), 'both are there, with their time ahead of them');
    openView(p);
    p.frame();
    for (const each of [id, later]) p.win.AppServices.notifications.dismiss(each);
    p.tick(1000);
    assert.strictEqual(page.px('--notice-room'), 0, 'and none is kept for one that is gone');
  });

  await test('while a keyboard leaves no room, a notice waits, and its time does not run', async () => {
    const p = makePage({ notices: true });
    const page = layout(p, { high: 320 });
    const dock = page.pin(254);
    const field = p.doc.createElement('textarea');
    p.el('main-content').appendChild(field);
    page.put(field, 40);
    field.focus();
    const at = page.pins.find((one) => one.el === dock);
    page.high = 150; at.top = 84;
    const id = receipt(p);
    assert.ok(page.away() && !p.card(id), 'it is not there');
    p.tick(LIFE * 2);
    page.high = 320; at.top = 254;
    p.tick(1000);
    assert.ok(!page.away() && p.card(id), 'the keyboard closed');
    p.tick(LIFE + 500);
    assert.ok(!up(p, id), 'then it has its time');
  });

  await test('a small screen shows one notice at a time, a phone two, and the next follows', async () => {
    for (const [high, many] of [[568, 1], [860, 2]]) {
      const p = makePage({ notices: true });
      const page = layout(p, { high });
      page.pin(high - 66);
      const ids = ['one', 'two', 'three'].map((title) => receipt(p, { title, autoDismiss: 0 }));
      const drawn = () => ids.filter((id) => p.card(id) && !p.card(id).classList.contains('notification-card--dismissing'));
      p.tick(500);
      assert.deepStrictEqual(drawn(), ids.slice(-many), `${high}`);
      p.notices().dismiss(ids[2]);
      p.tick(500);
      assert.deepStrictEqual(drawn(), ids.slice(0, 2).slice(-many), `${high}, after one is closed`);
    }
  });

  await test('a notice that newer ones hide keeps its time until it is back', async () => {
    const p = makePage({ notices: true });
    layout(p).pin(794);
    const first = receipt(p, { title: 'first' });
    p.tick(LIFE - 1000);
    const others = ['second', 'third'].map((title) => receipt(p, { title, autoDismiss: 0 }));
    p.tick(LIFE * 2);
    assert.ok(up(p, first) && !p.card(first), 'hidden, and still there');
    p.notices().dismiss(others[1]);
    p.tick(500);
    assert.ok(p.card(first));
    p.tick(LIFE - 1000);
    assert.ok(up(p, first), 'its time started again');
    p.tick(1000);
    assert.deepStrictEqual([up(p, first), up(p, others[0])], [false, true], 'and then it runs out');
  });

  await test('a notice the owner is in stays, never more than two, and has its time afterwards', async () => {
    for (const [how, enter, leave] of [
      ['focus', (p, id) => p.card(id).querySelector('.notification-action').focus(), (p) => p.el('main-content').querySelector('button').focus()],
      ['pointer', (p, id) => p.hover(p.card(id)), (p) => p.hover(null)],
    ]) for (const high of [860, 568]) {
      const p = makePage({ notices: true });
      layout(p, { high }).pin(high - 66);
      p.el('main-content').appendChild(p.doc.createElement('button'));
      const first = receipt(p, { title: 'first' });
      enter(p, first);
      const card = p.card(first);
      const others = ['second', 'third'].map((title) => receipt(p, { title, autoDismiss: 0 }));
      const drawn = () => [first, ...others].filter((id) => p.card(id) && !p.card(id).classList.contains('notification-card--dismissing'));
      p.tick(LIFE * 2);
      assert.ok(p.card(first) === card, `${how}, ${high}: the same one stays`);
      // Under the pointer nothing changes any more once there are two.
      const beside = high === 568 ? [] : [others[how === 'focus' ? 1 : 0]];
      assert.deepStrictEqual(drawn(), [first, ...beside], `${how}, ${high}: with one more where there is room`);
      leave(p);
      p.tick(1000);
      assert.ok(up(p, first), `${how}, ${high}: still there`);
      assert.deepStrictEqual(drawn(), high === 860 ? others : others.slice(1), `${how}, ${high}: then it makes room`);
      others.slice().reverse().slice(0, high === 860 ? 1 : 2).forEach((id) => p.notices().dismiss(id));
      p.tick(500);
      assert.ok(p.card(first), `${how}, ${high}: back`);
      p.tick(LIFE + 500);
      assert.ok(!up(p, first), `${how}, ${high}: and its time runs out`);
    }
  });

  // The notices that are drawn, from the top of the stack to the foot.
  const stack = (p) => Array.from(p.doc.querySelectorAll('.notification-card'))
    .filter((card) => !card.classList.contains('notification-card--dismissing')).map((card) => Number(card.getAttribute('data-id')));

  await test('a notice with the focus and one under the pointer both stay, and newer ones wait their turn', async () => {
    const p = makePage({ notices: true });
    layout(p).pin(794);
    p.el('main-content').appendChild(p.doc.createElement('button'));
    const [a, b] = ['a', 'b'].map((title) => receipt(p, { title, autoDismiss: 0 }));
    const cards = [p.card(a), p.card(b)];
    cards[0].querySelector('.notification-action').focus();
    p.hover(cards[1]);
    const [c, d] = ['c', 'd'].map((title) => receipt(p, { title }));
    p.tick(LIFE * 3);
    assert.deepStrictEqual(stack(p), [a, b], 'never three');
    assert.deepStrictEqual([p.card(a), p.card(b)], cards, 'and neither was drawn anew');
    assert.ok(up(p, c) && up(p, d), 'one that waits keeps its time');
    p.hover(null);
    p.tick(500);
    assert.deepStrictEqual(stack(p), [a, d], 'the pointer has gone: the newest beside the one with the focus');
    p.el('main-content').querySelector('button').focus();
    p.tick(500);
    assert.deepStrictEqual(stack(p), [c, d], 'then the newest two, in the order they came');
    p.notices().dismiss(d);
    p.tick(500);
    assert.deepStrictEqual(stack(p), [b, c], 'and the one before comes back above');
  });

  await test('where only one fits, the one the owner is in stays alone', async () => {
    for (const high of [568, 390]) for (const how of ['focus', 'pointer']) {
      const p = makePage({ notices: true });
      layout(p, { high }).pin(high - 66);
      p.el('main-content').appendChild(p.doc.createElement('button'));
      const a = receipt(p, { title: 'a', autoDismiss: 0 });
      if (how === 'focus') p.card(a).querySelector('.notification-action').focus();
      else p.hover(p.card(a));
      const b = receipt(p, { title: 'b', autoDismiss: 0 });
      p.tick(1000);
      assert.deepStrictEqual(stack(p), [a], `${high}, ${how}`);
      p.hover(null);
      p.el('main-content').querySelector('button').focus();
      p.tick(500);
      assert.deepStrictEqual(stack(p), [b], `${high}, ${how}, afterwards`);
    }
  });

  await test('in a window that gets low, the notice with the focus stays before the one under the pointer', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const [a, b] = ['a', 'b'].map((title) => receipt(p, { title, autoDismiss: 0 }));
    p.card(a).querySelector('.notification-action').focus();
    p.hover(p.card(b));
    page.pins[0].top = 334;
    page.high = 400;
    p.tick(1000);
    assert.deepStrictEqual(stack(p), [a]);
  });

  await test('nothing moves a notice from under the pointer: a newer one comes above it, and none below it goes', async () => {
    const p = makePage({ notices: true });
    layout(p).pin(794);
    const a = receipt(p, { title: 'a', autoDismiss: 0 });
    p.hover(p.card(a));
    const b = receipt(p, { title: 'b' });
    p.tick(500);
    assert.deepStrictEqual(stack(p), [b, a], 'above, so that this one stays where it is');
    p.hover(p.card(b));
    p.hover(p.card(a));
    p.tick(LIFE * 3);
    assert.deepStrictEqual(stack(p), [b, a], 'the other has its time again for as long');
    p.hover(null);
    p.tick(LIFE + 500);
    assert.deepStrictEqual(stack(p), [a], 'and then goes');

    // The upper one of two, with neither replaced.
    const c = receipt(p, { title: 'c', autoDismiss: 0 });
    p.tick(500);
    assert.deepStrictEqual(stack(p), [a, c]);
    p.hover(p.card(a));
    const d = receipt(p, { title: 'd', autoDismiss: 0 });
    p.tick(1000);
    assert.deepStrictEqual(stack(p), [a, c]);
    p.hover(null);
    p.tick(500);
    assert.deepStrictEqual(stack(p), [c, d]);
  });

  await test('the button that closes a notice says which one, and closes only that one, on a card that links somewhere too', async () => {
    const opened = [];
    const p = makePage({ notices: true });
    p.win.solRouter = { navigate: (to) => { opened.push(to); return true; } };
    layout(p).pin(794);
    const plain = p.notices().show({ app: 'import', title: 'one file is in', dismissible: true, autoDismiss: 0 });
    const linked = p.notices().show({ app: 'import', title: 'one file is not', action: '/app/import/', dismissible: true, autoDismiss: 0 });
    const close = (id) => p.card(id).querySelector('.notification-close');
    const named = (el) => el.getAttribute('aria-labelledby').split(' ')
      .map((id) => { const one = p.doc.getElementById(id); return one === el ? one.getAttribute('aria-label') : one.textContent; });
    const word = p.win.JournalI18n.render('journal.window.chrome.console.action.close');
    assert.ok(word && word !== '×');
    assert.deepStrictEqual(named(close(plain)), [word, 'one file is in']);
    assert.deepStrictEqual(named(close(linked)), [word, 'one file is not']);
    p.notices().update(linked, { title: 'two files are not' });
    assert.deepStrictEqual(named(close(linked)), [word, 'two files are not'], 'it follows the title');
    assert.strictEqual(p.card(linked).tagName, 'A');
    const press = p.doc.dispatch(close(linked), { type: 'click', bubbles: true });
    p.tick(500);
    assert.deepStrictEqual([up(p, linked), up(p, plain)], [false, true]);
    assert.deepStrictEqual(opened, [], 'and what the card links to stays shut');
    assert.ok(press.defaultPrevented, 'the browser doesn\'t follow the link either');
  });

  await test('a key that moves the focus under a notice brings the control clear of it, and nothing else does', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const [above, under, beside] = [page.button(100), page.button(620), page.button(620, 44, 5000)];
    page.key(under);
    assert.strictEqual(under.moved, 0, 'no notice, nothing to do');
    page.key(above);
    const id = receipt(p, { autoDismiss: 0 });
    page.press(under);
    assert.strictEqual(under.moved, 0, 'a press has it where the owner pressed');
    page.key(above);
    page.key(beside);
    assert.deepStrictEqual([above.moved, beside.moved], [0, 0], 'neither is under it');
    page.key(under);
    assert.deepStrictEqual([under.moved, under.getBoundingClientRect().bottom <= page.center.getBoundingClientRect().top], [1, true]);
    page.scroller.scrollTop = 0;
    p.tick(1000);
    assert.deepStrictEqual([under.moved, page.away()], [1, false], 'the owner can scroll it back there');
    page.key();
    assert.strictEqual(under.moved, 1, 'a key that leaves the focus there');
    p.notices().dismiss(id);
    p.tick(500);
    page.key(above);
    page.key(under);
    assert.strictEqual(under.moved, 1, 'and with no notice again, nothing');
  });

  await test('a notice that comes over what the keyboard is in scrolls that clear of it, or waits', async () => {
    for (const long of [2000, 760]) for (const what of ['button', 'textarea']) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      page.long = long;
      // A page that fits the window goes on as well, for as much as the notice covers.
      const el = page.put(p.el('main-content').appendChild(p.doc.createElement(what)), 700);
      page.key(el);
      const id = receipt(p, { autoDismiss: 0 });
      const clear = () => el.getBoundingClientRect().bottom <= page.center.getBoundingClientRect().top;
      assert.ok(p.card(id) && !page.away() && clear(), `${long}, ${what}`);
      receipt(p, { title: 'another', autoDismiss: 0 });
      assert.ok(clear() && el.moved === 2, `${long}, ${what}: and when there are two`);
    }
    // In a panel that scrolls by itself, or doesn't.
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const el = page.stick(page.button(700), 700);
    page.key(el);
    const id = receipt(p);
    assert.ok(page.away() && !p.card(id) && el.moved === 1);
    p.tick(LIFE * 2);
    assert.strictEqual(el.moved, 1, 'tried once');
    assert.strictEqual(page.px('--notice-room'), 0);
    page.key(page.button(100));
    p.tick(1000);
    assert.ok(!page.away() && p.card(id) && up(p, id), 'it comes once the owner has gone on, with its time');
    // The view itself has the focus after a link, and is under every notice.
    const main = page.put(p.el('main-content'), 0, 2000, 0, 436);
    main.setAttribute('tabindex', '-1');
    page.key(main);
    p.tick(1000);
    assert.deepStrictEqual([main.moved, page.away()], [0, false]);
  });

  await test('the room for a notice goes only once that moves nothing', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const end = () => page.scroller.scrollHeight - page.scroller.clientHeight;
    let id = receipt(p, { autoDismiss: 0 });
    const room = page.px('--notice-room');
    p.notices().dismiss(id);
    assert.strictEqual(page.px('--notice-room'), 0, 'at the top it goes with the notice');
    id = receipt(p, { autoDismiss: 0 });
    page.scroller.scrollTop = end();
    p.notices().dismiss(id);
    p.tick(2000);
    assert.strictEqual(page.px('--notice-room'), room, 'the owner is at its end');
    page.scroller.scrollTop = end() - room;
    p.tick(500);
    assert.strictEqual(page.px('--notice-room'), 0, 'scrolled back');
    page.scroller.scrollTop = 0;
    id = receipt(p, { autoDismiss: 0 });
    page.scroller.scrollTop = end();
    p.notices().dismiss(id);
    page.scroller.scrollTop = 0;
    p.tick(500);
    assert.strictEqual(page.px('--notice-room'), 0, 'another view starts at its top');
    assert.strictEqual(p.notices()._footWatch, null, 'and nothing looks any more');
    // A page that fits the window, with or without the room.
    page.long = 400;
    id = receipt(p, { autoDismiss: 0 });
    assert.strictEqual(page.px('--notice-room'), room);
    p.notices().dismiss(id);
    assert.strictEqual(page.px('--notice-room'), 0, 'a short page');
  });

  await test('a panel that scrolls by itself gets as much room as the notices cover of it', async () => {
    const LONG = { scrollTop: 0, scrollHeight: 900, clientHeight: 400 };
    for (const [what, top, wide, across, covered] of [
      ['a tall one', 100, 436, undefined, true],
      ['a low one, which they stand above', 700, 436, undefined, false],
      ['one beside them', 100, 700, [876, 1256], false],
    ]) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      if (across) Object.assign(page, { across }) && Object.assign(p.win, { innerWidth: 1280 });
      const panel = page.pin(top);
      Object.assign(page.pins.at(-1), { bottom: 780, right: wide });
      panel.className = 'notice-room';
      Object.assign(panel, LONG);
      const over = () => parseFloat(panel.style.getPropertyValue('--notice-over')) || 0;
      const id = receipt(p, { autoDismiss: 0 });
      p.tick(500);
      const box = page.center.getBoundingClientRect();
      assert.ok(p.card(id) && !page.away() && (box.top < 780 && box.bottom > top && box.left < wide) === covered, `${what}: where they stand`);
      assert.strictEqual(over(), covered ? 780 - box.top + 8 : 0, what);
      if (!covered) continue;
      const room = over();
      panel.scrollHeight += room;
      panel.scrollTop = panel.scrollHeight - panel.clientHeight;
      p.notices().dismiss(id);
      p.tick(2000);
      assert.deepStrictEqual([over(), page.px('--notice-room')], [room, 0], 'the owner is at its end, and the page goes on without them');
      panel.scrollTop -= room;
      p.tick(500);
      assert.deepStrictEqual([over(), p.notices()._footWatch], [0, null], 'scrolled back, and nothing looks any more');
    }
  });

  await test('a panel that grows under a notice gets its room at the next look', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const panel = page.pin(20);
    const box = page.pins.at(-1);
    Object.assign(box, { bottom: 506, right: 436 });
    panel.className = 'notice-room';
    Object.assign(panel, { scrollTop: 0, scrollHeight: 900, clientHeight: 400 });
    receipt(p, { autoDismiss: 0 });
    p.tick(1300);
    const over = () => parseFloat(panel.style.getPropertyValue('--notice-over')) || 0;
    assert.strictEqual(over(), 0);
    box.bottom = 780;
    p.tick(400);
    assert.strictEqual(over(), 780 - page.center.getBoundingClientRect().top + 8);
  });

  await test('while the pointer or a finger is on a notice, nothing that comes or goes moves it', async () => {
    for (const how of ['pointer', 'finger']) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      if (how === 'finger') p.win.matchMedia = (query) => ({ matches: query === '(hover: none)' });
      const [a, b] = ['a', 'b'].map((title) => receipt(p, { title, autoDismiss: 0 }));
      const on = (el) => { if (how === 'pointer') p.hover(el); else p.doc.dispatch(el, { type: 'pointerdown', pointerType: 'touch', bubbles: true }); };
      const off = () => { if (how === 'pointer') p.hover(null); else p.doc.dispatch(p.doc.body, { type: 'pointerup', pointerType: 'touch', bubbles: true }); };
      p.tick(500);
      const foot = page.px('--notice-foot');
      on(p.card(a));
      const bar = page.pin(740);
      page.pins.at(-1).bottom = 794;
      p.tick(1000);
      assert.strictEqual(page.px('--notice-foot'), foot, `${how}: something is pinned beside it`);
      const below = p.card(b);
      p.notices().dismiss(b);
      const c = receipt(p, { title: 'c', autoDismiss: 0 });
      p.tick(2000);
      assert.ok(below.isConnected && below.style.pointerEvents === 'none', `${how}: the one below has gone, and its place is kept`);
      assert.deepStrictEqual(stack(p), [c, a], `${how}: a newer one comes above`);
      off();
      p.tick(1000);
      assert.ok(!below.isConnected && page.px('--notice-foot') > foot, `${how}: then it all moves up`);
      bar.remove();
    }
  });

  await test('a pointer that came after a finger counts again', async () => {
    const p = makePage({ notices: true });
    layout(p).pin(794);
    const [a, b] = ['a', 'b'].map((title) => receipt(p, { title, autoDismiss: 0 }));
    const by = (type, pointerType) => p.doc.dispatch(p.card(a), { type, pointerType, bubbles: true });
    p.doc.hovered = p.card(a);
    by('pointerdown', 'touch');
    by('pointerup', 'touch');
    p.tick(500);
    const c = receipt(p, { title: 'c', autoDismiss: 0 });
    p.tick(500);
    assert.deepStrictEqual(stack(p), [b, c], 'the finger has gone');
    p.notices().dismiss(c);
    p.tick(500);
    p.doc.hovered = p.card(a);
    by('pointermove', 'mouse');
    receipt(p, { title: 'd', autoDismiss: 0 });
    p.tick(500);
    assert.deepStrictEqual(stack(p), [a, b], 'the pointer is there');
  });

  await test('a notice closed with a key passes the focus on, to the next one or back to where the owner was', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const from = page.button(100);
    const [a, b] = ['a', 'b'].map((title) => receipt(p, { title, autoDismiss: 0 }));
    const close = (id) => p.card(id).querySelector('.notification-close');
    page.key(from);
    page.key(close(b));
    p.doc.dispatch(close(b), { type: 'click', bubbles: true });
    assert.ok(p.doc.activeElement === close(a), 'the next one');
    p.doc.dispatch(close(a), { type: 'click', bubbles: true });
    assert.ok(p.doc.activeElement === from, 'back');
    // A press leaves it alone, or a phone would open its keyboard again.
    const c = receipt(p, { title: 'c', autoDismiss: 0 });
    page.press(close(c));
    p.doc.dispatch(close(c), { type: 'click', bubbles: true });
    assert.ok(p.doc.activeElement !== from);
    // Where the owner was has gone meanwhile.
    const d = receipt(p, { title: 'd', autoDismiss: 0 });
    p.el('main-content').setAttribute('tabindex', '-1');
    page.key(from);
    page.key(close(d));
    from.remove();
    p.doc.dispatch(close(d), { type: 'click', bubbles: true });
    assert.ok(p.doc.activeElement === p.el('main-content'));
  });

  await test('one that had to wait is drawn after the others can be seen again, not in the same moment', async () => {
    const p = makePage({ notices: true });
    const page = layout(p, { high: 320 });
    page.pin(254);
    const field = page.put(p.el('main-content').appendChild(p.doc.createElement('textarea')), 20);
    field.focus();
    const at = page.pins[0];
    page.high = 150; at.top = 84;
    const id = receipt(p, { autoDismiss: 0 });
    page.high = 320; at.top = 254;
    const later = receipt(p, { title: 'later', autoDismiss: 0 });
    assert.ok(!page.away() && !p.card(id) && !p.card(later), 'the region is back, and empty');
    p.tick(500);
    assert.ok(p.card(later));
  });

  await test('a notice the focus will come back to stays under a dialog, whatever comes', async () => {
    const p = makePage({ notices: true });
    layout(p, { high: 568 }).pin(502);
    const a = receipt(p, { title: 'a', autoDismiss: 0 });
    const button = p.card(a).querySelector('.notification-action');
    button.focus();
    openView(p);
    p.frame();
    receipt(p, { title: 'b', autoDismiss: 0 });
    p.tick(1000);
    assert.ok(p.card(a) && button.isConnected && !p.card(a).classList.contains('notification-card--dismissing'));
  });

  await test('a finger leaves no pointer behind, so a newer notice takes its place', async () => {
    const p = makePage({ notices: true });
    layout(p).pin(794);
    p.win.matchMedia = (query) => ({ matches: query === '(hover: none)' });
    const [a, b] = ['a', 'b'].map((title) => receipt(p, { title, autoDismiss: 0 }));
    p.doc.hovered = p.card(a);
    const c = receipt(p, { title: 'c', autoDismiss: 0 });
    p.tick(500);
    assert.deepStrictEqual(stack(p), [b, c]);
  });

  await test('a notice stands over what is pinned clear of a device\'s own bar', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(760, { position: 'fixed' });
    page.pins[0].bottom = 806;
    receipt(p);
    p.tick(500);
    assert.strictEqual(page.px('--notice-foot'), 100);
  });

  await test('a keyboard that only shrinks or moves what can be seen makes a notice wait, and only while typing', async () => {
    for (const [seen, waits] of [[{ offsetTop: 0, height: 400 }, true], [{ offsetTop: 340, height: 400 }, true], [{ offsetTop: 0, height: 740 }, false]]) {
      for (const typing of [true, false]) {
        const p = makePage({ notices: true });
        const page = layout(p, { high: 740, tall: 270 });
        page.pin(674);
        p.win.visualViewport = seen;
        const field = p.doc.createElement('textarea');
        p.el('main-content').appendChild(field);
        page.put(field, 40);
        if (typing) field.focus();
        const id = receipt(p, { autoDismiss: 0 });
        p.tick(1000);
        assert.strictEqual(page.away(), waits && typing, `${JSON.stringify(seen)}, ${typing ? '' : 'not '}typing`);
        assert.ok(up(p, id));
      }
    }
  });

  await test('in a window that gets low, the older notice makes room, and comes back', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const ids = ['one', 'two'].map((title) => receipt(p, { title, autoDismiss: 0 }));
    const drawn = () => ids.filter((id) => p.card(id) && !p.card(id).classList.contains('notification-card--dismissing'));
    p.tick(500);
    assert.deepStrictEqual(drawn(), ids);
    page.pins[0].top = 334;
    page.high = 400;
    p.tick(1000);
    assert.deepStrictEqual(drawn(), ids.slice(-1));
    page.pins[0].top = 794;
    page.high = 860;
    p.tick(1000);
    assert.deepStrictEqual(drawn(), ids);
  });

  await test('a save bar that rises with the page\'s end is never under a notice', async () => {
    // Its lower edge, above the dock: where it starts, halfway into the room, and at the end of it.
    for (const [up, foot] of [[0, 120], [40, 160], [62, 182], [90, 210], [130, 250], [136, 256], [170, 66]]) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      page.pin(740 - up, { position: 'sticky', bottom: '66px' });
      page.pins[1].bottom = 794 - up;
      receipt(p, { autoDismiss: 0 });
      p.tick(500);
      assert.strictEqual(page.px('--notice-foot'), foot, `${up} px up`);
    }
  });

  await test('a control above a save bar is brought clear of the notice and the bar in one step, and one who types isn\'t moved that far', async () => {
    for (const tag of ['button', 'textarea']) {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    // It sticks above the dock, and rises with the page's own end.
    page.pin(740, { position: 'sticky', bottom: '66px' });
    const risen = () => Math.max(0, page.scroller.scrollTop - (page.long - page.high));
    Object.defineProperty(page.pins[1], 'top', { get: () => 740 - risen() });
    Object.defineProperty(page.pins[1], 'bottom', { get: () => 794 - risen() });
    page.scroller.scrollTop = page.long - page.high;
    const el = page.put(p.el('main-content').appendChild(p.doc.createElement(tag)), page.long - 220, 90);
    page.key(el);
    const id = receipt(p, { autoDismiss: 0 });
    const there = page.scroller.scrollTop;
    if (tag === 'textarea') {
      p.tick(3000);
      assert.strictEqual(`${page.scroller.scrollTop} ${page.away()}`, `${page.long - page.high} true`);
      continue;
    }
    assert.ok(there > page.long - page.high, 'the page moved');
    const [bar, box, at] = [page.pins[1], page.center.getBoundingClientRect(), el.getBoundingClientRect()];
    assert.ok(at.bottom <= box.top && (bar.bottom <= box.top || bar.top >= box.bottom), `the field to ${at.bottom}, the bar ${bar.top}-${bar.bottom}, the notice ${box.top}-${box.bottom}`);
    p.tick(3000);
    assert.strictEqual(page.scroller.scrollTop, there, 'and it stays there');
    assert.ok(up(p, id) && !page.away());
    }
  });

  await test('only the page\'s end can free the last control of a pane, and nobody who types is taken there', async () => {
    for (const tag of ['button', 'textarea']) {
      const p = makePage({ notices: true });
      const page = layout(p);
      // The pane fills the window, with a save bar, and rises whole with the page's end.
      const from = page.long - page.high;
      const risen = () => Math.max(0, page.scroller.scrollTop - from);
      page.pin(0, { position: 'sticky', bottom: '0px' });
      Object.defineProperty(page.pins[0], 'top', { get: () => 784 - risen() });
      Object.defineProperty(page.pins[0], 'bottom', { get: () => 860 - risen() });
      page.scroller.scrollTop = from;
      const el = page.put(p.el('main-content').appendChild(p.doc.createElement(tag)), page.long - 184, 90);
      el.scrollIntoView = () => {};
      page.key(el);
      const id = receipt(p, { autoDismiss: 0 });
      p.tick(3000);
      if (tag === 'button') {
        assert.ok(up(p, id) && !page.away() && page.scroller.scrollTop > from);
        assert.ok(el.getBoundingClientRect().bottom <= page.center.getBoundingClientRect().top);
      } else {
        assert.deepStrictEqual([page.scroller.scrollTop, page.away()], [from, true], 'it waits, and the page is where it was');
        page.key(page.button(from + 40));
        p.tick(1000);
        assert.ok(up(p, id) && !page.away(), 'and comes afterwards');
      }
    }
  });

  await test('a save bar that comes into sight as the page moves is counted at once', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    const from = 100;
    page.scroller.scrollTop = from;
    // Below the window until the page has moved, as in a pane that begins further down.
    page.pin(0, { position: 'sticky', bottom: '0px' });
    Object.defineProperty(page.pins[0], 'top', { get: () => Math.max(784, 884 - (page.scroller.scrollTop - from)) });
    Object.defineProperty(page.pins[0], 'bottom', { get: () => page.pins[0].top + 76 });
    const el = page.put(p.el('main-content').appendChild(p.doc.createElement('textarea')), from + 740, 108);
    page.key(el);
    const id = receipt(p, { autoDismiss: 0 });
    p.tick(1000);
    assert.ok(up(p, id) && !page.away());
    const [box, at] = [page.center.getBoundingClientRect(), el.getBoundingClientRect()];
    assert.ok(box.bottom <= page.pins[0].top && at.bottom <= box.top, `the field to ${at.bottom}, the notice ${box.top}-${box.bottom}, the bar from ${page.pins[0].top}`);
    assert.ok(box.top - at.bottom <= 8 + 1, 'and no further than it has to');
  });

  await test('the room counts a device\'s own bar', async () => {
    for (const [own, pinned] of [[34, 0], [34, 66], [0, 0]]) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.own = own;
      if (pinned) page.pin(page.high - pinned);
      receipt(p, { autoDismiss: 0 });
      p.tick(500);
      const foot = Math.max(own, pinned);
      assert.deepStrictEqual([page.px('--notice-room'), page.px('--notice-clear')], [foot + 130 + 16, foot + 130 + 16], `${own}, ${pinned}`);
      // One who types just above them isn't covered: they stand above that bar.
      const field = page.stick(p.el('main-content').appendChild(p.doc.createElement('textarea')), page.high - foot - 138 - 50, 60);
      page.key(field);
      p.tick(1000);
      assert.ok(page.away(), `${own}, ${pinned}: 10 px of it would be under them`);
    }
  });

  await test('a bar that stands halfway up two notices is stood above, not behind them', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    page.pin(640);
    page.pins[1].bottom = 694;
    receipt(p, { autoDismiss: 0 });
    receipt(p, { title: 'another', autoDismiss: 0 });
    p.tick(500);
    assert.ok(page.center.getBoundingClientRect().bottom <= 640, `the notices end at ${page.center.getBoundingClientRect().bottom}`);
  });

  await test('wherever a bar stands, the notices come to rest, and the page with them', async () => {
    let seen = 0;
    // One page for each, and the bar goes up it as the page scrolls.
    for (const [high, each, count] of [[320, 134, 1], [568, 155, 2], [568, 300, 1], [720, 155, 2], [860, 155, 2], [1000, 300, 2]]) {
      const p = makePage({ notices: true });
      const page = layout(p, { high });
      page.tall = each;
      page.pin(high - 66);
      page.pin(high - 142, { position: 'sticky', bottom: '66px' });
      for (let n = 0; n < count; n += 1) receipt(p, { title: `${n}`, autoDismiss: 0 });
      const state = () => JSON.stringify([page.px('--notice-foot'), page.px('--notice-room'), stack(p), page.away()]);
      for (let up = 0; up <= 330; up += 30) {
        Object.assign(page.pins[1], { top: high - 142 - up, bottom: high - 66 - up });
        p.tick(1600);
        const all = new Set();
        for (let n = 0; n < 4; n += 1) { all.add(state()); p.tick(400); }
        const what = `${count} of ${each} px in ${high} px, the bar ${up} px up`;
        assert.strictEqual(all.size, 1, `${what}: ${[...all].join(' and ')}`);
        const [bar, box] = [page.pins[1], page.center.getBoundingClientRect()];
        assert.ok(page.away() || bar.top >= box.bottom || bar.bottom <= box.top, `${what}: it is covered`);
        seen += 1;
      }
    }
    assert.strictEqual(seen, 72);
  });

  await test('the page goes on for the notices, and for what stays below them, not for a bar that rises with it', async () => {
    for (const style of [{ position: 'sticky', bottom: '66px' }, { position: 'fixed' }]) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      page.pin(740, style);
      page.pins[1].bottom = 794;
      receipt(p, { autoDismiss: 0 });
      p.tick(1000);
      assert.deepStrictEqual([page.px('--notice-foot'), page.px('--notice-room')], [120, (style.position === 'fixed' ? 120 : 66) + 130 + 16], style.position);
      assert.strictEqual(page.px('--notice-clear'), 120 + 130 + 16, `${style.position}: what is scrolled into view stops above the bar and them`);
    }
  });

  await test('a control the owner comes back to is brought clear again', async () => {
    for (const between of ['nothing', 'a press', 'a notice']) for (const what of ['textarea', 'button']) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      const el = page.put(p.el('main-content').appendChild(p.doc.createElement(what)), 700);
      page.key(el);
      const id = receipt(p, { autoDismiss: 0 });
      p.tick(1000);
      if (between === 'a press') page.press(page.button(100));
      else if (between === 'a notice') page.key(p.card(id).querySelector('.notification-close'));
      else { p.doc.body.focus(); p.tick(500); }
      page.scroller.scrollTop = 0;
      p.tick(1000);
      page.key(el);
      p.tick(1000);
      assert.ok(!page.away() && el.getBoundingClientRect().bottom <= page.center.getBoundingClientRect().top, `${what}, ${between} between`);
    }
  });

  await test('after two notices, one alone moves nothing it doesn\'t reach', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.tall = 155;
    page.pin(794);
    const ids = ['a', 'b'].map((title) => receipt(p, { title, autoDismiss: 0 }));
    p.tick(1000);
    assert.strictEqual(ids.length, 2);
    p.notices().dismissAll();
    p.tick(1000);
    const el = page.button(520);
    page.key(el);
    receipt(p, { autoDismiss: 0 });
    p.tick(1000);
    assert.deepStrictEqual([el.moved, page.scroller.scrollTop], [0, 0]);
  });

  await test('once there are fewer of them, they no longer stand clear of a bar they don\'t reach', async () => {
    const p = makePage({ notices: true });
    const page = layout(p, { high: 1000 });
    page.tall = 130;
    page.pin(934);
    page.pin(680, { position: 'sticky', bottom: '66px' });
    page.pins[1].bottom = 734;
    const [a] = ['a', 'b'].map((title) => receipt(p, { title, autoDismiss: 0 }));
    p.tick(1000);
    assert.strictEqual(page.px('--notice-foot'), 320, 'two of them reach it');
    p.notices().dismiss(a);
    p.tick(1500);
    assert.strictEqual(page.px('--notice-foot'), 66, 'one doesn\'t');
  });

  await test('the page goes on for a save bar in a pinned sheet too, as that never rises', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    const sheet = page.pin(100);
    page.pin(794, { position: 'sticky', bottom: '0px' }, sheet);
    receipt(p, { autoDismiss: 0 });
    p.tick(1000);
    assert.deepStrictEqual([page.px('--notice-foot'), page.px('--notice-room')], [66, 66 + 130 + 16]);
  });

  await test('a field in a pane with a save bar is brought clear by the pane alone', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(740, { position: 'sticky', bottom: '0px' });
    const pane = p.el('main-content').appendChild(p.doc.createElement('div'));
    pane.scrollTop = 0;
    const el = page.stick(page.button(0), 560, 108);
    pane.appendChild(el);
    el.getBoundingClientRect = () => ({ top: 560 - pane.scrollTop, bottom: 668 - pane.scrollTop, height: 108, left: 20, right: 80 });
    el.scrollIntoView = () => { pane.scrollTop += Math.max(0, el.getBoundingClientRect().bottom - (page.high - page.px('--notice-clear'))); };
    page.key(el);
    const id = receipt(p, { autoDismiss: 0 });
    p.tick(2000);
    assert.ok(up(p, id) && !page.away());
    assert.strictEqual(page.scroller.scrollTop, 0, 'the page stays');
    assert.ok(el.getBoundingClientRect().bottom <= page.center.getBoundingClientRect().top);
    p.notices().dismiss(id);
    p.tick(1000);
    assert.strictEqual(page.px('--notice-clear'), 0);
  });

  await test('the page is taken to its end for a control only when that is near and the control stays in view', async () => {
    // A bar rises with the page's end, and the control with it, but only from that end on: it is in a pane that sticks.
    for (const [far, tall, shows] of [[60, 44, true], [600, 44, false], [60, 560, false]]) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      page.pin(740, { position: 'sticky', bottom: '66px' });
      const from = page.long - page.high;
      const risen = () => Math.max(0, page.scroller.scrollTop - from);
      Object.defineProperty(page.pins[1], 'top', { get: () => 740 - risen() });
      Object.defineProperty(page.pins[1], 'bottom', { get: () => 794 - risen() });
      page.scroller.scrollTop = from - far;
      const el = page.stick(page.button(0), 730 - tall, tall);
      el.getBoundingClientRect = () => ({ top: 730 - tall - risen(), bottom: 730 - risen(), height: tall, left: 20, right: 80 });
      page.key(el);
      const id = receipt(p, { autoDismiss: 0 });
      p.tick(2000);
      assert.deepStrictEqual([up(p, id) && !page.away(), page.scroller.scrollTop === from - far], [shows, !shows], `${far} px from the end, ${tall} px tall`);
      const [box, at] = [page.center.getBoundingClientRect(), el.getBoundingClientRect()];
      if (shows) assert.ok(at.bottom <= box.top && at.top >= 0, `the control ${at.top}-${at.bottom}, the notice from ${box.top}`);
    }
  });

  await test('a control taller than the window has its words to itself, a list doesn\'t hold the notices back', async () => {
    for (const [what, shows] of [['a link', false], ['a list of links', true], ['a list that scrolls', true]]) {
      const p = makePage({ notices: true });
      const page = layout(p, { high: 568 });
      page.pin(502);
      const el = page.put(p.el('main-content').appendChild(p.doc.createElement(what === 'a link' ? 'a' : 'div')), 40, 700);
      if (what === 'a link') el.setAttribute('href', '/app/map/');
      else el.setAttribute('tabindex', '0');
      if (what === 'a list of links') el.appendChild(p.doc.createElement('button'));
      if (what === 'a list that scrolls') {
        Object.assign(el, { scrollHeight: 2000, clientHeight: 700 });
        const styleOf = p.win.getComputedStyle;
        p.win.getComputedStyle = (one) => ({ ...styleOf(one), ...(one === el ? { overflowY: 'auto' } : {}) });
      }
      page.key(el);
      const id = receipt(p, { autoDismiss: 0 });
      p.tick(1500);
      assert.strictEqual(Boolean(p.card(id)) && !page.away(), shows, what);
      assert.strictEqual(page.scroller.scrollTop, 0, what);
    }
  });

  await test('no key reaches one that is leaving, however long its place is kept', async () => {
    for (const how of ['a key', 'the code']) for (const action of [undefined, '/app/import/']) {
      const p = makePage({ notices: true });
      const opened = [];
      p.win.solRouter = { navigate: (to) => { opened.push(to); return true; } };
      const page = layout(p);
      page.pin(794);
      const [upper, lower] = ['a', 'b'].map((title) => receipt(p, { title, autoDismiss: LIFE, action }));
      p.tick(500);
      p.hover(p.card(upper));
      const card = p.card(lower);
      const inside = Array.from(card.querySelectorAll('button'));
      const close = card.querySelector('.notification-close');
      if (how === 'a key') { page.key(close); close.click(); } else p.notices().dismiss(lower);
      const reach = () => inside.filter((el) => { p.doc.body.focus(); el.focus(); return p.doc.activeElement === el; }).length + Number(card.hasAttribute('href') || card.hasAttribute('tabindex'));
      assert.ok(card.isConnected && inside.length, `${how}: it is still there`);
      assert.strictEqual(card.contains(p.doc.activeElement), false, `${how}: the focus has gone on`);
      assert.strictEqual(reach(), 0, `${how}: at once`);
      p.doc.dispatch(card, { type: 'click', bubbles: true });
      p.tick(3000);
      assert.ok(card.isConnected, `${how}: its place is kept`);
      p.notices().update(lower, { title: 'changed' });
      assert.strictEqual(reach(), 0, `${how}: and later`);
      assert.deepStrictEqual(opened, []);
    }
  });

  await test('a finger\'s click finds the notice it went down on, however late it comes', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const [first, second] = ['a', 'b'].map((title) => receipt(p, { title, autoDismiss: 0 }));
    p.tick(500);
    const by = (type) => p.doc.dispatch(p.card(first).querySelector('.notification-close'), { type, pointerType: 'touch', bubbles: true });
    const state = () => JSON.stringify([stack(p), page.px('--notice-foot')]);
    by('pointerdown');
    const was = state();
    receipt(p, { title: 'c', autoDismiss: 0 });
    page.pins[0].top = 740;
    p.tick(1700);
    by('pointerup');
    p.tick(300);
    assert.strictEqual(state(), was, 'nothing moves before the click has come');
    p.card(first).querySelector('.notification-close').click();
    p.tick(1500);
    assert.ok(!up(p, first) && up(p, second), 'the one under the finger is closed');
    assert.notStrictEqual(state(), was, 'and then they all move');
    // A finger that is down again holds them again.
    const next = p.card(second).querySelector('.notification-close');
    p.doc.dispatch(next, { type: 'pointerdown', pointerType: 'touch', bubbles: true });
    p.doc.dispatch(next, { type: 'pointerup', pointerType: 'touch', bubbles: true });
    p.tick(200);
    p.doc.dispatch(next, { type: 'pointerdown', pointerType: 'touch', bubbles: true });
    const held = state();
    page.pins[0].top = 794;
    p.tick(1500);
    assert.strictEqual(state(), held);
  });

  await test('one that leaves stays under the pointer for a moment, whatever ends sooner in it', async () => {
    const p = makePage({ notices: true });
    layout(p).pin(794);
    const id = receipt(p, { autoDismiss: 0 });
    p.tick(500);
    const card = p.card(id);
    const close = card.querySelector('.notification-close');
    close.click();
    [close, card].forEach((el) => p.doc.dispatch(el, { type: 'transitionend', bubbles: true }));
    p.tick(200);
    assert.ok(card.isConnected && card.style.pointerEvents !== 'none', 'the second press of a double click lands on it');
    p.tick(100);
    assert.ok(!card.isConnected);
  });

  await test('one that is wanted back while it leaves goes first, then comes back whole', async () => {
    const p = makePage({ notices: true });
    layout(p).pin(794);
    const first = receipt(p, { title: 'a', autoDismiss: 0, action: '/app/import/' });
    receipt(p, { title: 'b', autoDismiss: 0 });
    p.tick(500);
    const newest = receipt(p, { title: 'c', autoDismiss: 0 });
    const card = p.card(first);
    assert.ok(card.classList.contains('notification-card--dismissing') && !card.hasAttribute('href'));
    p.notices().dismiss(newest);
    assert.ok(p.card(first) === card && !card.hasAttribute('href') && !card.onclick, 'nothing opens it as it goes');
    p.tick(1500);
    const again = p.card(first);
    assert.ok(again && again !== card && !again.classList.contains('notification-card--dismissing'));
    assert.strictEqual(again.getAttribute('href') || again.href, '/app/import/');
    assert.ok(again.querySelector('.notification-close').parentNode && !Array.from(again.children).some((part) => part.inert));
  });

  await test('one that leaves gives up its place at once unless the pointer is on one above it', async () => {
    for (const on of ['the older', 'the newer', 'neither']) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      const [a, b] = ['a', 'b'].map((title) => receipt(p, { title, autoDismiss: 0 }));
      p.tick(500);
      const [stays, goes] = on === 'the newer' ? [b, a] : [a, b];
      const card = p.card(goes);
      if (on !== 'neither') p.hover(p.card(stays));
      p.notices().dismiss(goes);
      assert.ok(card.style.height && page.px('--notice-leaving') > 0, `${on}: the other keeps its height`);
      p.tick(300);
      const kept = on === 'the older';
      assert.strictEqual(card.isConnected, kept, `the pointer on ${on}`);
      assert.strictEqual(page.px('--notice-leaving') > 0, kept, `the pointer on ${on}`);
      p.hover(null);
      p.tick(800);
      assert.deepStrictEqual([card.isConnected, page.px('--notice-leaving')], [false, 0]);
    }
  });

  await test('where nothing brings the control clear, the page is where it was, and the notice waits', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    // The panel it is in scrolls to its end, and that isn't enough. The page is a long way
    // from its own end, or near it.
    for (const [long, start] of [[2000, 0], [2000, 1100], [2000, 700]]) {
      const panel = p.el('main-content').appendChild(p.doc.createElement('div'));
      panel.scrollTop = 30;
      page.long = long;
      page.scroller.scrollTop = start;
      const el = page.stick(panel.appendChild(p.doc.createElement('button')), 700);
      el.scrollIntoView = () => { page.scroller.scrollTop += 5; panel.scrollTop += 40; };
      page.key(el);
      const id = receipt(p, { autoDismiss: 0 });
      p.tick(2000);
      assert.ok(page.away(), `from ${start}`);
      assert.deepStrictEqual([page.scroller.scrollTop, panel.scrollTop], [start, 30], `from ${start}`);
      p.notices().dismiss(id);
      p.tick(500);
    }
  });

  await test('notices that something pinned pushes over the control in use wait, and move nothing', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const el = page.button(600);
    page.key(el);
    receipt(p, { autoDismiss: 0 });
    p.tick(1000);
    assert.strictEqual(el.moved, 0);
    page.pin(730);
    page.pins[1].bottom = 786;
    p.tick(500);
    assert.strictEqual(`${el.moved} ${page.away()}`, '0 true');
    page.pins.pop();
    p.tick(500);
    assert.strictEqual(`${el.moved} ${page.away()}`, '0 false', 'they are back once it is gone');
  });

  // A field above a save bar near the page's end, in a pane or not, and what an owner does there.
  const above = (p, page, { tag = 'textarea', top = 220 } = {}) => {
    page.pin(794);
    page.pin(740, { position: 'sticky', bottom: '66px' });
    const risen = () => Math.max(0, page.scroller.scrollTop - (page.long - page.high));
    Object.defineProperty(page.pins[1], 'top', { get: () => page.high - 120 - risen() });
    Object.defineProperty(page.pins[1], 'bottom', { get: () => page.high - 66 - risen() });
    Object.defineProperty(page.pins[0], 'top', { get: () => page.high - 66 });
    return page.put(p.el('main-content').appendChild(p.doc.createElement(tag)), page.long - top, 90);
  };

  await test('whatever an owner scrolls, the page stays where they put it, and a field in use is never covered', async () => {
    for (const high of [480, 667]) for (const many of [1, 2]) for (const step of [100]) {
      const p = makePage({ notices: true });
      const page = layout(p, { high });
      page.tall = 155;
      const el = above(p, page);
      page.scroller.scrollTop = page.long - high;
      page.key(el);
      for (let n = 0; n < many; n += 1) receipt(p, { title: `n${n}`, autoDismiss: 0 });
      p.tick(1000);
      const end = page.scroller.scrollHeight - page.scroller.clientHeight;
      const from = page.scroller.scrollTop;
      const ways = [];
      for (let y = from; y < end; y += step) ways.push(y);
      for (let y = end; y > end - 600; y -= step) ways.push(y);
      for (const y of ways) {
        page.scroller.scrollTop = Math.min(y, page.scroller.scrollHeight - page.scroller.clientHeight);
        const put = page.scroller.scrollTop;
        p.tick(900);
        const what = `${many} in ${high}, scrolled to ${put}`;
        assert.strictEqual(page.scroller.scrollTop, put, `${what}: it was moved`);
        const [box, at] = [page.center.getBoundingClientRect(), el.getBoundingClientRect()];
        assert.ok(page.away() || at.bottom <= box.top || at.top >= box.bottom, `${what}: covered`);
      }
    }
  });

  await test('a notice that ends up waiting leaves the page where it was, whatever its height turns out to be', async () => {
    let waited = 0;
    let came = 0;
    for (const high of [480, 640, 860]) for (const each of [155, 230]) for (const many of [2]) for (let top = 100; top < 420; top += 80) {
      const p = makePage({ notices: true });
      const page = layout(p, { high });
      page.tall = each;
      const el = above(p, page, { top });
      page.scroller.scrollTop = page.long - high;
      page.key(el);
      for (let n = 0; n < many; n += 1) {
        const put = page.scroller.scrollTop;
        receipt(p, { title: `n${n}`, autoDismiss: 0 });
        const what = `${n + 1} of ${each} px in ${high}, the field ${top} px up`;
        const first = page.scroller.scrollTop;
        // One that makes way for it has faded by then.
        p.tick(300);
        assert.strictEqual(page.scroller.scrollTop, first, `${what}: moved after it came`);
        if (page.away()) {
          waited += 1;
          assert.strictEqual(page.scroller.scrollTop, put, `${what}: the page is elsewhere`);
        } else {
          came += 1;
          const [box, at] = [page.center.getBoundingClientRect(), el.getBoundingClientRect()];
          assert.ok(at.bottom <= box.top || at.top >= box.bottom, `${what}: covered`);
        }
        const then = page.scroller.scrollTop;
        p.tick(900);
        assert.strictEqual(page.scroller.scrollTop, then, `${what}: moved later`);
      }
    }
    assert.ok(waited > 5 && came > 5, `both happen: ${waited}, ${came}`);
  });

  await test('where only one fits beside the field in use the newest is there, and nothing comes and goes', async () => {
    let one = 0;
    for (const high of [640, 720, 860]) for (let top = 140; top < 460; top += 80) {
      const p = makePage({ notices: true });
      const page = layout(p, { high });
      page.tall = 155;
      const el = above(p, page, { top });
      page.scroller.scrollTop = page.long - high;
      page.key(el);
      const ids = [];
      for (const title of ['a', 'b']) {
        ids.push(receipt(p, { title, autoDismiss: 0 }));
        p.tick(1000);
      }
      const now = () => `${page.away()} ${Array.from(page.center.querySelectorAll('.notification-card')).map((card) => card.getAttribute('data-id'))} ${page.scroller.scrollTop}`;
      const was = now();
      for (let n = 0; n < 40; n += 1) {
        p.tick(100);
        assert.strictEqual(now(), was, `the field ${top} px up in ${high}, after ${n * 100} ms`);
      }
      if (page.away() || p.card(ids[0])) continue;
      one += 1;
      assert.ok(p.card(ids[1]), 'the newest');
      page.key(page.button(0));
      page.scroller.scrollTop = 0;
      p.tick(1000);
      assert.strictEqual(Boolean(p.card(ids[0])), high >= 720, 'the other one is back once the focus is elsewhere and two fit');
    }
    assert.ok(one > 1, `it happens: ${one}`);
  });

  await test('beside a save bar halfway up the newest is there if it fits, and nothing comes and goes', async () => {
    let one = 0;
    for (const high of [720, 860]) for (const many of [2, 3]) for (let up = 0; up < 420; up += 60) {
      const p = makePage({ notices: true });
      const page = layout(p, { high });
      page.tall = 155;
      above(p, page);
      page.pins[0].top = high - 66;
      page.scroller.scrollTop = page.long - high;
      const ids = [];
      for (let n = 0; n < many; n += 1) ids.push(receipt(p, { title: `n${n}`, autoDismiss: 0 }));
      page.scroller.scrollTop = page.long - high + up;
      p.tick(1500);
      const now = () => `${page.away()} ${Array.from(page.center.querySelectorAll('.notification-card')).map((card) => card.getAttribute('data-id'))} ${page.px('--notice-foot')}`;
      const was = now();
      const what = `${many} in ${high}, the bar ${page.scroller.scrollTop - page.long + high} px up`;
      for (let n = 0; n < 30; n += 1) {
        p.tick(100);
        assert.strictEqual(now(), was, `${what}, after ${n * 100} ms`);
      }
      const bar = page.pins[1];
      const fits = Math.max(high - 66 - bar.bottom, bar.top) >= 155 + 16;
      assert.ok(!fits || (p.card(ids.at(-1)) && !page.away()), `${what}: the newest isn't there`);
      if (!p.card(ids.at(-2))) one += 1;
    }
    assert.ok(one > 1, `it happens: ${one}`);
  });

  await test('two small notices never cover the field in use, whatever the page passes through on the way', async () => {
    const p = makePage({ notices: true });
    const page = layout(p, { high: 720 });
    page.tall = 60;
    const el = above(p, page, { top: 280 });
    page.scroller.scrollTop = page.long - 720;
    page.key(el);
    for (let n = 0; n < 2; n += 1) receipt(p, { title: `n${n}`, autoDismiss: 0 });
    // The one that makes way has faded by then.
    for (const ms of [300, 900]) {
      p.tick(ms);
      const [box, at] = [page.center.getBoundingClientRect(), el.getBoundingClientRect()];
      assert.ok(page.away() || at.bottom <= box.top, `${at.bottom} under ${box.top}`);
    }
  });

  await test('of three that come at once the last is as high as itself, not as those that make way for it', async () => {
    const p = makePage({ notices: true });
    const page = layout(p, { high: 440 });
    page.tall = 155;
    above(p, page);
    page.scroller.scrollTop = page.long - 440;
    const ids = [0, 1, 2].map((n) => receipt(p, { title: `n${n}`, autoDismiss: 0 }));
    page.scroller.scrollTop = page.long - 440 + 220;
    p.tick(1500);
    assert.ok(up(p, ids.at(-1)) && !page.away());
    assert.strictEqual(page.px('--notice-foot'), 66, 'below the bar, which it does not reach');
  });

  await test('one that stays by itself stands at the foot again, under a bar that only two of them reach', async () => {
    for (const first of ['the field', 'the notices']) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.tall = 155;
      above(p, page);
      page.scroller.scrollTop = page.long - 860;
      const el = page.stick(p.el('main-content').appendChild(p.doc.createElement('textarea')), 420, 60);
      if (first === 'the field') page.key(el);
      const ids = [0, 1].map((n) => receipt(p, { title: `n${n}`, autoDismiss: 0 }));
      page.scroller.scrollTop = page.long - 860 + 172;
      if (first === 'the notices') {
        p.tick(1000);
        assert.ok(ids.every((id) => p.card(id)) && page.px('--notice-foot') === 292, 'both are there, above the bar');
        page.key(el);
      }
      p.tick(1500);
      for (let n = 0; n < 20; n += 1) {
        assert.ok(up(p, ids[1]) && p.card(ids[1]) && !p.card(ids[0]) && !page.away(), `${first} first, after ${n * 100} ms`);
        assert.strictEqual(page.px('--notice-foot'), 66, `${first} first, after ${n * 100} ms`);
        p.tick(100);
      }
    }
  });

  await test('a key in a field that takes it under a notice hides that, until the field is clear', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const el = page.put(p.el('main-content').appendChild(p.doc.createElement('textarea')), 300, 90);
    page.key(el);
    const id = receipt(p, { autoDismiss: 0 });
    p.tick(1000);
    assert.ok(up(p, id) && !page.away());
    // The browser takes the page along with the caret, or the field gets longer. Only a
    // frame passes, and nothing else on the page changes in it.
    p.notices()._dialogWatch.disconnect();
    page.put(el, 640, 90);
    page.key(el);
    assert.strictEqual(`${el.moved} ${page.away()}`, '0 true', 'in the next frame, and nothing is moved');
    page.put(el, 300, 90);
    p.tick(500);
    assert.ok(!page.away(), 'back once it is clear');
  });

  await test('a pane that grows as the page scrolls hears of the scroll at once', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    // As long as the page's scroll adds to the pane, nothing the page does brings it clear.
    let grown = 0;
    p.win.addEventListener('scroll', () => { grown = page.scroller.scrollTop; });
    const el = page.put(p.el('main-content').appendChild(p.doc.createElement('textarea')), 640, 90);
    el.getBoundingClientRect = () => { const top = 640 - page.scroller.scrollTop + grown; return { top, bottom: top + 90, height: 90, left: 20, right: 80 }; };
    page.key(el);
    receipt(p, { autoDismiss: 0 });
    assert.strictEqual(`${page.scroller.scrollTop} ${grown} ${page.away()}`, '0 0 true', 'known in the same step, and all is where it was');
  });

  await test('a pane is scrolled for a field in it when the page can\'t, but never past its own top', async () => {
    for (const [paneTop, waits] of [[100, false], [560, true]]) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.long = page.high;
      page.pin(794);
      const pane = p.el('main-content').appendChild(p.doc.createElement('div'));
      Object.assign(pane, { scrollTop: 0, scrollHeight: 1400, clientHeight: 700 });
      pane.getBoundingClientRect = () => ({ top: paneTop, bottom: 860, height: 860 - paneTop, left: 0, right: 436 });
      const styleOf = p.win.getComputedStyle;
      p.win.getComputedStyle = (el) => ({ ...styleOf(el), ...(el === pane ? { overflowY: 'auto' } : {}), getPropertyValue: styleOf(el).getPropertyValue });
      const el = pane.appendChild(p.doc.createElement('textarea'));
      el.getBoundingClientRect = () => { const top = 640 - pane.scrollTop - page.scroller.scrollTop; return { top, bottom: top + 90, height: 90, left: 20, right: 80 }; };
      // A browser that counts the room a moment late finds it in view.
      el.scrollIntoView = () => {};
      page.scroller.scrollTop = 0;
      Object.defineProperty(page.scroller, 'scrollTop', { get: () => 0, set: () => {} });
      page.key(el);
      receipt(p, { autoDismiss: 0 });
      assert.strictEqual(`${page.away()} ${pane.scrollTop > 0}`, `${waits} ${!waits}`, `from ${paneTop}`);
      if (!waits) assert.ok(el.getBoundingClientRect().bottom <= page.center.getBoundingClientRect().top);
    }
  });

  await test('a small notice comes after tall ones have gone, beside a field that leaves it room', async () => {
    const p = makePage({ notices: true });
    const page = layout(p, { high: 568, tall: 420 });
    page.pin(502);
    const el = page.put(p.el('main-content').appendChild(p.doc.createElement('textarea')), 20, 90);
    page.key(el);
    const tall = receipt(p, { autoDismiss: 0 });
    p.tick(1000);
    p.notices().dismiss(tall);
    p.tick(1000);
    page.tall = 130;
    const id = receipt(p, { autoDismiss: 0 });
    p.tick(1000);
    assert.ok(up(p, id) && !page.away());
  });

  await test('a notice squeezed to nothing waits', async () => {
    const p = makePage({ notices: true });
    const page = layout(p, { high: 320 });
    page.pin(254);
    const id = receipt(p, { autoDismiss: 0 });
    assert.ok(up(p, id) && !page.away());
    page.pin(90, { position: 'sticky', bottom: '0px' });
    page.pins[1].bottom = 200;
    page.pins.push({ ...page.pins[1], el: page.pins[1].el, top: 90, bottom: 254 });
    p.tick(500);
    assert.ok(page.away());
  });

  await test('in a tall pinned panel only what is at the foot is stood over', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    const panel = page.pin(100);
    page.pin(600, {}, panel);
    page.pins[1].bottom = 660;
    page.pin(790, {}, panel);
    receipt(p, { autoDismiss: 0 });
    p.tick(500);
    assert.strictEqual(page.px('--notice-foot'), 70);
  });

  await test('a panel that is closed keeps no room', async () => {
    for (const by of ['visibilityProperty', 'opacityProperty']) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      const panel = page.pin(100);
      page.pins.at(-1).bottom = 780;
      panel.className = 'notice-room';
      Object.assign(panel, { scrollTop: 400, scrollHeight: 900, clientHeight: 500, checkVisibility: (asked = {}) => panel.open || !asked[by] });
      const over = () => parseFloat(panel.style.getPropertyValue('--notice-over')) > 0;
      // As the notice comes, and as it goes.
      for (const [came, went] of [[true, true], [false, false], [true, false]]) {
        panel.open = came;
        const id = receipt(p, { autoDismiss: 0 });
        assert.ok(over(), 'they stand over it');
        panel.open = went;
        p.notices().dismiss(id);
        p.tick(1000);
        assert.strictEqual(over(), went);
        if (went) assert.ok(p.notices()._footWatch);
        panel.open = true;
        p.tick(5000);
        assert.strictEqual(over(), went, 'opened again, it is as it was closed');
      }
      assert.strictEqual(p.notices()._footWatch, null);
    }
  });

  await test('a panel that slides in from the side under a notice gets its room at the next look', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const panel = page.pin(100);
    page.pins.pop();
    panel.className = 'notice-room';
    Object.assign(panel, { scrollTop: 0, scrollHeight: 900, clientHeight: 500 });
    let by = 500;
    panel.getBoundingClientRect = () => ({ top: 100, bottom: 780, height: 680, width: 400, left: 20 + by, right: 420 + by });
    const over = () => parseFloat(panel.style.getPropertyValue('--notice-over')) || 0;
    receipt(p, { autoDismiss: 0 });
    // Its close button has the focus from the start, and the look for that finds it still outside.
    page.key(page.button(120));
    p.tick(1000);
    assert.strictEqual(over(), 0, 'closed, it is beside the window');
    by = 0;
    p.tick(400);
    assert.ok(over() > 0, 'open, its last line can be scrolled clear of them');
    by = 500;
    p.tick(400);
    assert.strictEqual(over(), 0, 'and closed again it has none');
  });

  await test('after a dialog or a phone\'s keyboard, the control in use is brought clear of the notice that waited', async () => {
    for (const how of ['dialog', 'keyboard']) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      const el = how === 'dialog' ? page.button(740) : page.put(p.el('main-content').appendChild(p.doc.createElement('textarea')), 740);
      p.win.visualViewport = { offsetTop: 0, height: 860 };
      page.key(el);
      let close = () => { p.win.visualViewport = { offsetTop: 0, height: 860 }; };
      if (how === 'dialog') {
        openView(p);
        close = () => { p.hideDialog('view-dialog'); el.focus(); };
      } else p.win.visualViewport = { offsetTop: 0, height: 400 };
      p.frame();
      const id = receipt(p, { autoDismiss: 0 });
      p.tick(1000);
      assert.ok(!p.card(id) || page.away() || page.center.classList.contains('notification-center--waits'), `${how}: it waits`);
      close();
      p.frame();
      p.tick(1500);
      assert.ok(up(p, id) && !page.away(), `${how}: it shows`);
      assert.ok(el.moved > 0 && el.getBoundingClientRect().bottom <= page.center.getBoundingClientRect().top, `${how}: and the control is clear of it`);
    }
  });

  await test('a notice that is leaving moves nothing for the control above it', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    // Just above two notices: 794 - 8 - 268.
    const el = page.button(466);
    page.key(el);
    ['a', 'b', 'c'].forEach((title) => { receipt(p, { title, autoDismiss: 0 }); });
    p.tick(1000);
    assert.strictEqual(el.moved, 0);
  });

  await test('what the owner scrolled under a notice stays there when another one goes', async () => {
    const p = makePage({ notices: true });
    const page = layout(p, { tall: 270 });
    page.pin(794);
    const el = page.button(480);
    page.key(el);
    const [a] = ['a', 'b'].map((title) => receipt(p, { title, autoDismiss: 0 }));
    p.tick(1000);
    assert.ok(el.moved > 0, 'they grew over it');
    const { moved } = el;
    page.scroller.scrollTop = 0;
    page.put(el, 700);
    el.moved = moved;
    p.tick(1000);
    p.notices().dismiss(a);
    page.tall = 130;
    p.tick(1500);
    assert.strictEqual(el.moved, moved);
    assert.ok(!page.away());
  });

  await test('what the owner put under a notice stays there when a newer one comes, or one goes in the same moment', async () => {
    for (const then of ['comes', 'comes at once', 'goes']) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      const el = page.button(400);
      page.key(el);
      const ids = (then === 'goes' ? ['a', 'b'] : ['a']).map((title) => receipt(p, { title, autoDismiss: 0 }));
      p.tick(1000);
      page.put(el, 700);
      if (then === 'goes') p.notices().dismiss(ids[0]);
      else {
        if (then === 'comes') p.tick(500);
        receipt(p, { title: 'b', autoDismiss: 0 });
      }
      p.tick(1500);
      assert.strictEqual(el.moved, 0, `one ${then}`);
      assert.ok(!page.away(), `one ${then}: they show`);
    }
  });

  await test('a control that a view moved under the notices behind a dialog is brought clear after it', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const el = page.button(400);
    page.key(el);
    receipt(p, { autoDismiss: 0 });
    p.tick(1000);
    openView(p);
    p.frame();
    page.put(el, 700);
    p.hideDialog('view-dialog');
    el.focus();
    p.frame();
    p.tick(1500);
    assert.ok(el.moved > 0 && !page.away());
  });

  await test('from a control nothing can free, the next one at the page\'s end is brought clear', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const stuck = page.stick(page.button(700), 700);
    page.key(stuck);
    const id = receipt(p, { autoDismiss: 0 });
    p.tick(1000);
    assert.ok(page.away(), 'it waits');
    page.scroller.scrollTop = page.long - page.high;
    const last = page.button(page.long - 110);
    page.key(last);
    p.tick(1500);
    assert.ok(last.moved > 0 && !page.away() && up(p, id));
  });

  await test('one that says something new is the newest again, with its count, its action and all of its time', async () => {
    for (const high of [860, 568]) for (const work of ['same', 'other']) for (const finger of [false, true]) {
      const p = makePage({ notices: true });
      const page = layout(p, { high });
      page.pin(high - 66);
      const what = `${high}, ${work} work, ${finger ? 'a finger scrolls' : 'nothing touches'}`;
      const did = [];
      const say = (title, extra = {}) => receipt(p, { title, autoDismiss: 0, buttons: [{ label: title, onClick: () => did.push(title) }], ...extra });
      const a = say('a', { key: 'k', work_key: 'one', autoDismiss: LIFE });
      p.tick(1000);
      const [b, c] = [say('b'), say('c')];
      p.tick(LIFE * 2);
      const shown = () => Array.from(page.center.querySelectorAll('.notification-card')).map((card) => Number(card.getAttribute('data-id')));
      const two = high === 860;
      assert.deepStrictEqual(shown(), two ? [b, c] : [c], what);
      const by = (type, extra = {}) => p.doc.dispatch(p.card(c), { type, pointerType: 'touch', bubbles: true, ...extra });
      if (finger) { by('pointerdown'); by('pointercancel'); }
      assert.strictEqual(say('a again', { key: 'k', work_key: work === 'same' ? 'one' : 'two', autoDismiss: LIFE }), a, what);
      p.tick(2000);
      if (finger) {
        assert.deepStrictEqual(shown(), two ? [b, c] : [c], `${what}: none moves under the finger`);
        by('touchend', { touches: [] });
        p.tick(1000);
      }
      assert.deepStrictEqual(shown(), two ? [c, a] : [a], `${what}: the last to speak is at the foot`);
      assert.strictEqual(p.card(a).querySelector('.notification-title').textContent, 'a again', what);
      assert.strictEqual(p.card(a).querySelector('.notification-badge')?.textContent || '', work === 'same' ? '' : p.notices()._countBadge(2), `${what}: its count`);
      p.tick(LIFE - 3000);
      assert.ok(p.card(a), `${what}: it has all of its time`);
      p.card(a).querySelector('.notification-action').click();
      assert.deepStrictEqual(did, ['a again'], `${what}: its action`);
      p.tick(1000);
      assert.deepStrictEqual(shown(), two ? [b, c] : [c], `${what}: then the others`);
    }
  });

  await test('what a press does is what the notice said as it began', async () => {
    for (const pointerType of ['mouse', 'touch', 'space bar']) {
      const p = makePage({ notices: true });
      layout(p).pin(794);
      const did = [];
      const say = (label, extra) => receipt(p, { key: 'k', autoDismiss: 0, buttons: [{ label, onClick: () => did.push(label) }], ...extra });
      const id = say('recover');
      p.tick(500);
      const press = p.card(id).querySelector('.notification-action');
      const at = (el, type) => {
        if (pointerType !== 'space bar') p.doc.dispatch(el, { type, pointerType, button: 0, bubbles: true });
        else { if (type === 'pointerdown') el.focus(); p.doc.dispatch(p.doc.activeElement, { type: type === 'pointerdown' ? 'keydown' : 'keyup', key: ' ', bubbles: true }); }
      };
      const by = (type) => at(press, type);
      by('pointerdown');
      say('delete', { title: 'another' });
      p.tick(1000);
      assert.strictEqual(press.textContent, 'recover', pointerType);
      by('pointerup');
      if (press.isConnected) press.click();
      assert.deepStrictEqual(did, ['recover'], pointerType);
      // One that wasn't pressed to its end says it afterwards.
      const next = say('recover');
      p.tick(500);
      const other = p.card(next).querySelector('.notification-action');
      at(other, 'pointerdown');
      say('delete');
      at(p.doc.body, 'pointerup');
      p.tick(1000);
      assert.strictEqual(p.card(next).querySelector('.notification-action').textContent, 'delete', pointerType);
    }
  });

  await test('a button that is there again keeps the focus, and does what was said last', async () => {
    const p = makePage({ notices: true });
    layout(p).pin(794);
    const did = [];
    const say = (what) => receipt(p, { key: 'k', autoDismiss: 0, title: what, buttons: [{ label: 'retry', onClick: () => did.push(what) }] });
    const id = say('first');
    p.tick(500);
    const press = p.card(id).querySelector('.notification-action');
    press.focus();
    say('second');
    p.tick(500);
    assert.strictEqual(p.doc.activeElement, press);
    press.click();
    assert.deepStrictEqual(did, ['second']);
  });

  await test('a press whose end the page never hears of doesn\'t hold a notice for ever', async () => {
    for (const how of ['another button', 'let go outside']) {
      const p = makePage({ notices: true });
      layout(p).pin(794);
      const id = receipt(p);
      p.tick(500);
      p.doc.dispatch(p.card(id), { type: 'pointerdown', pointerType: 'mouse', button: how === 'another button' ? 2 : 0, bubbles: true });
      p.tick(1000);
      if (how !== 'another button') p.doc.dispatch(p.doc.body, { type: 'pointermove', pointerType: 'mouse', buttons: 0, bubbles: true });
      p.tick(LIFE * 2);
      assert.ok(!up(p, id), how);
    }
  });

  await test('each notice is judged by its own height, beside a field that leaves room for one of them', async () => {
    // A tall one is there or waits, and small ones come: they show, and the tall one doesn't.
    for (const first of ['before', 'after']) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.talls = { tall: 300, small: 100 };
      page.pin(794);
      const field = page.stick(p.el('main-content').appendChild(p.doc.createElement('textarea')), 560, 60);
      if (first === 'before') { receipt(p, { title: 'tall', autoDismiss: 0 }); p.tick(500); page.key(field); } else { page.key(field); receipt(p, { title: 'tall', autoDismiss: 0 }); }
      p.tick(1000);
      assert.ok(page.away(), `${first}: the tall one waits`);
      const small = receipt(p, { title: 'small', autoDismiss: 0 });
      assert.ok(!page.away() && !page.center.querySelector('.notification-card--dismissing'), `${first}: the tall one isn't seen as it goes`);
      p.tick(1000);
      assert.ok(!page.away() && p.card(small), `${first}: the small one shows`);
      assert.strictEqual(page.center.querySelectorAll('.notification-card').length, 1, `${first}: by itself`);
      assert.ok(page.center.getBoundingClientRect().top >= 620, `${first}: clear of the field`);
      // A tall one that comes then doesn't take the small one's place.
      receipt(p, { title: 'tall', autoDismiss: 0 });
      p.tick(1000);
      assert.ok(!page.away() && p.card(small), `${first}: and stays`);
    }
  });

  await test('while a view changes nothing pinned is seen, and all stays where it was', async () => {
    for (const scrolled of [0, 300]) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      page.long = 2000;
      page.scroller.scrollTop = scrolled;
      const a = receipt(p, { title: 'a', autoDismiss: 0 });
      p.tick(500);
      page.changing = true;
      const b = receipt(p, { title: 'b', autoDismiss: 0 });
      p.tick(100);
      assert.ok(p.card(a) && !p.card(b) && page.px('--notice-foot') === 66, 'never on the dock');
      page.changing = false;
      p.tick(400);
      assert.ok(p.card(b) && page.px('--notice-foot') === 66, 'then it comes');
      page.changing = true;
      p.notices().dismiss(b);
      assert.ok(p.notices()._card(a) && !p.notices()._card(b), 'one of two that is closed goes at any time');
      page.changing = false;
      p.tick(500);
    }
    // The first one of all has no place to go by either.
    const q = makePage({ notices: true });
    const other = layout(q);
    other.pin(794);
    other.changing = true;
    const c = receipt(q, { autoDismiss: 0 });
    assert.ok(!q.card(c));
    other.changing = false;
    q.tick(500);
    assert.ok(q.card(c) && other.px('--notice-foot') === 66);
    other.changing = true;
    q.notices().dismiss(c);
    q.tick(300);
    assert.ok(!q.card(c), 'one that is closed goes at any time');
  });

  await test('as long as nothing changes, a look asks the page little', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    for (const title of ['a', 'b']) receipt(p, { title, autoDismiss: 0 });
    p.tick(2000);
    page.asked = 0;
    p.tick(4000);
    assert.ok(page.asked < 900, `asked ${page.asked} times in 4 s`);
    const field = page.stick(p.el('main-content').appendChild(p.doc.createElement('textarea')), 300, 60);
    page.key(field);
    p.tick(1000);
    page.asked = 0;
    for (let n = 0; n < 40; n += 1) {
      p.doc.dispatch(field, { type: 'keydown', key: 'x', bubbles: true });
      p.frame();
      p.tick(100);
    }
    assert.ok(page.asked < 900, `asked ${page.asked} times in 4 s of typing`);
    // And it still finds what comes in between its points before long.
    page.pin(700, { position: 'fixed' });
    Object.assign(page.pins.at(-1), { bottom: 712, left: 100, right: 160 });
    p.tick(4000);
    assert.ok(page.center.getBoundingClientRect().bottom <= 700);
  });

  await test('a notice is measured where nobody meets it', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const seen = [];
    const append = Element.prototype.appendChild;
    Element.prototype.appendChild = function appendChild(el) {
      const out = append.call(this, el);
      if (this.classList.contains('notification-center--sizes')) seen.push([this.inert, this.getAttribute('aria-hidden'), page.center.contains(this), el.querySelectorAll('[id]').length]);
      return out;
    };
    try { receipt(p, { autoDismiss: 0 }); } finally { Element.prototype.appendChild = append; }
    assert.deepStrictEqual(seen, [[true, 'true', false, 0]]);
    assert.strictEqual(p.doc.querySelector('.notification-center--sizes').children.length, 0, 'and it is gone at once');
  });

  await test('in a very low window a notice shows as long as nobody types', async () => {
    const p = makePage({ notices: true });
    const page = layout(p, { high: 180 });
    page.pin(114);
    page.tall = 96;
    const id = receipt(p);
    p.tick(500);
    assert.ok(p.card(id) && !page.away());
    p.tick(LIFE);
    assert.ok(!up(p, id));
  });

  await test('what is pressed on a notice does what it said then, and what it says since comes after it', async () => {
    for (const [what, find] of [['x', '.notification-close'], ['a button', '.notification-action'], ['the link', '.notification-title']]) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      const went = [];
      p.win.solRouter = { navigate: (to) => { went.push(to); return true; } };
      const did = [];
      const say = (title, to, work) => receipt(p, {
        title, message: `about ${title}`, action: to, key: 'k', work_key: work, autoDismiss: LIFE,
        buttons: [{ label: 'recover', onClick: (n) => did.push([title, n.title, n.message, n.action, n.count]) }],
      });
      const id = say('first', '/app/activities/20260520#a/1', 'one');
      p.tick(500);
      const card = p.card(id);
      const on = card.querySelector(find);
      const by = (type) => p.doc.dispatch(on, { type, pointerType: 'mouse', button: 0, bubbles: true });
      by('pointerdown');
      say('second', '/app/activities/20260521#b/2', 'two');
      p.tick(1500);
      assert.strictEqual(card.getAttribute('href') || card.href, '/app/activities/20260520#a/1', `${what}: the address under the pointer`);
      by('pointerup');
      on.click();
      const title = () => card.querySelector('.notification-title')?.textContent;
      if (what === 'the link') {
        assert.deepStrictEqual(went, ['/app/activities/20260520#a/1'], what);
        p.tick(1000);
        assert.ok(up(p, id) && p.card(id) === card && title() === 'second', `${what}: then it says the new`);
      } else {
        assert.deepStrictEqual([went, did], [[], what === 'x' ? [] : [['first', 'first', 'about first', '/app/activities/20260520#a/1', 1]]], what);
        assert.ok(up(p, id), `${what}: the new failure is still there`);
        assert.ok(card.classList.contains('notification-card--dismissing') && title() === 'first', `${what}: the old one leaves as it was`);
        p.tick(120);
        assert.ok(title() === 'first', `${what}: to the end`);
        p.tick(880);
        assert.ok(p.card(id) && p.card(id) !== card, `${what}: and the new one comes`);
        assert.strictEqual(p.card(id).querySelector('.notification-title').textContent, 'second');
        assert.strictEqual(p.card(id).querySelector('.notification-badge').textContent, p.notices()._countBadge(2));
        p.tick(LIFE - 1500);
        assert.ok(up(p, id), `${what}: with all of its time`);
        p.card(id).querySelector('.notification-action').click();
        assert.deepStrictEqual(did.at(-1), ['second', 'second', 'about second', '/app/activities/20260521#b/2', 2]);
        p.tick(1000);
        assert.ok(!up(p, id), `${what}: closed once it was seen`);
      }
    }
  });

  await test('what comes under one edge of them only is stood above at the next look', async () => {
    for (const edge of ['left', 'right']) {
      const p = makePage({ notices: true });
      const page = layout(p);
      page.pin(794);
      receipt(p, { autoDismiss: 0 });
      p.tick(2000);
      const [from, to] = page.across;
      page.pin(720);
      Object.assign(page.pins.at(-1), { bottom: 780 }, edge === 'left' ? { left: 0, right: from + 26 } : { left: to - 26, right: 2000 });
      p.tick(500);
      assert.strictEqual(page.px('--notice-foot'), page.high - 720, edge);
    }
  });

  await test('a notice that says more is as tall as that at once', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.talls = { short: 100, long: 300 };
    page.pin(794);
    const field = page.stick(p.el('main-content').appendChild(p.doc.createElement('textarea')), 560, 60);
    page.key(field);
    const id = receipt(p, { title: 'short', key: 'k', autoDismiss: 0 });
    p.tick(500);
    assert.ok(p.card(id) && !page.away());
    receipt(p, { title: 'long', key: 'k', autoDismiss: 0 });
    assert.ok(page.away(), 'never over the field');
    // It takes seven tenths of the height at most.
    page.talls.long = 900;
    page.key(page.button(0));
    p.tick(1000);
    assert.deepStrictEqual([page.away(), page.center.getBoundingClientRect().height], [false, Math.floor(794 * 0.7)]);
    // In a wider window, or another font, it is lower again.
    page.talls.long = 120;
    p.win.innerWidth = 900;
    page.key(field);
    p.tick(1000);
    assert.ok(!page.away() && page.px('--notice-room') === 66 + 8 + 120 + 8);
  });

  await test('one that makes way for what somebody types in is gone at once', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const field = page.stick(p.el('main-content').appendChild(p.doc.createElement('textarea')), 400, 60);
    page.key(field);
    const [a, b] = ['a', 'b'].map((title) => receipt(p, { title, autoDismiss: 0 }));
    p.tick(1000);
    assert.ok(p.card(a) && p.card(b));
    // It grows as they type, under the upper one.
    page.stick(field, 400, 150);
    p.doc.dispatch(field, { type: 'keydown', key: 'Enter', bubbles: true });
    p.frame();
    assert.deepStrictEqual([stack(p), page.center.querySelectorAll('.notification-card').length, page.away()], [[b], 1, false]);
  });

  await test('a small one that comes while a tall one waits moves the page for it', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.talls = { tall: 900, small: 100 };
    page.pin(794);
    // Too tall to stand above the tall one, not above the small one.
    const field = page.put(p.el('main-content').appendChild(p.doc.createElement('textarea')), 500, 300);
    page.key(field);
    receipt(p, { title: 'tall', autoDismiss: 0 });
    p.tick(1000);
    assert.ok(page.away() && page.scroller.scrollTop === 0, 'the tall one waits');
    const small = receipt(p, { title: 'small', autoDismiss: 0 });
    p.tick(500);
    assert.ok(p.card(small) && !page.away() && field.getBoundingClientRect().bottom <= page.center.getBoundingClientRect().top);
  });

  await test('the notice that has the focus isn\'t taken for a control under the notices', async () => {
    const p = makePage({ notices: true });
    const page = layout(p);
    page.pin(794);
    const id = receipt(p, { autoDismiss: 0 });
    p.tick(500);
    const press = p.card(id).querySelector('.notification-action');
    press.getBoundingClientRect = () => ({ top: 730, bottom: 774, height: 44, left: 300, right: 360 });
    page.key(press);
    p.tick(1000);
    assert.ok(!page.away() && p.doc.activeElement === press);
  });

  await test('where a window is too low for a button and a notice, the notice waits', async () => {
    const p = makePage({ notices: true });
    const page = layout(p, { high: 200, tall: 112 });
    page.pin(134);
    const el = page.button(100);
    page.key(el);
    const id = receipt(p, { autoDismiss: 0 });
    p.tick(1000);
    assert.ok(page.away());
    page.key(page.put(p.el('main-content').appendChild(p.doc.createElement('button')), -40, 20));
    p.tick(1000);
    assert.ok(!page.away() && p.card(id));
  });

  await test('the day of one that is gone is asked for as its link asks, with the facet it was in', async () => {
    for (const [link, day] of [
      ['activities/20260309?facet=work#work/standup/desk', 'activities/20260309?facet=work'],
      ['activities/20260309?facet=home#work/standup/desk', 'activities/20260309?facet=work'],
      ['activities/20260309?facet=side%20work#side%20work/standup', 'activities/20260309?facet=side%20work'],
      ['activities/20260309#work/standup', 'activities/20260309'],
      ['activities/20260309?facet=#work/standup', 'activities/20260309'],
      ['experiences/20260309#work/standup', 'experiences/20260309'],
      ['experiences/20260309?facet=home#work/standup', 'experiences/20260309?facet=work'],
    ]) {
      const p = glancePage();
      p.win.location = { href: 'http://journal.test/app/experiences/?facet=garden' };
      const read = async () => { throw Object.assign(new Error('no'), { status: 404 }); };
      p.win.SolStore = Object.assign({}, p.win.SolStore, { scope: () => ({ read }) });
      p.win.SolActivityPreview.open({ href: `/app/${link}` });
      await settle();
      assert.strictEqual(p.part('full').getAttribute('href'), `/app/${day}`, link);
    }
  });

  if (failed.length) {
    failed.forEach((line) => console.error(`FAIL ${line}`));
    console.error(`DOM CASES: ${cases} passed, ${failed.length} failed`);
    process.exit(1);
  }
  console.log(`DOM CASES: ${cases} passed`);
}

main().catch((error) => {
  console.error(error && error.stack ? error.stack.split('\n').slice(0, 6).join('\n') : String(error));
  process.exit(1);
});
