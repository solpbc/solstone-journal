// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The view contract, the read store and the in-page router, on a small
// document with a history, a simulated clock and a server the test answers:
// what a view leaves behind when it goes, what a failed mount takes back,
// which moves stay in the page and which load a new one, who owns each
// history entry, and what a screen reader hears.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');
// The message engine and every part the shell serves, by language.
const partsDir = process.argv[3];
const ORIGIN = 'http://journal.test';

function staticSource(name) {
  return fs.readFileSync(path.join(crateDir, 'assets/static', name), 'utf8');
}

async function flush() {
  for (let i = 0; i < 30; i += 1) {
    await new Promise((resolve) => setImmediate(resolve));
  }
}

function makeClock() {
  let now = 0;
  let sequence = 0;
  const timers = new Map();
  const add = (fn, ms, repeat, args) => {
    sequence += 1;
    const delay = Math.max(0, Number(ms) || 0);
    timers.set(sequence, { at: now + delay, fn, args, every: repeat ? Math.max(1, delay) : 0 });
    return sequence;
  };
  return {
    now: () => now,
    count: () => timers.size,
    setTimeout: (fn, ms, ...args) => add(fn, ms, false, args),
    setInterval: (fn, ms, ...args) => add(fn, ms, true, args),
    clearTimeout: (id) => timers.delete(id),
    clearInterval: (id) => timers.delete(id),
    async advance(ms) {
      const end = now + ms;
      for (;;) {
        await flush();
        let next = null;
        for (const [id, timer] of timers) {
          if (timer.at <= end && (!next || timer.at < next[1].at)) next = [id, timer];
        }
        if (!next) break;
        const [id, timer] = next;
        now = timer.at;
        if (timer.every) timer.at += timer.every;
        else timers.delete(id);
        timer.fn(...(timer.args || []));
      }
      now = end;
      await flush();
    },
  };
}

function abortError() {
  return new DOMException('The operation was aborted.', 'AbortError');
}

// Every call is recorded. A route in `answers` is answered at once; anything
// else waits for the test.
function makeServer() {
  const calls = [];
  // Setting an answer also answers the calls already waiting for it.
  const answers = new (class extends Map {
    set(url, fn) {
      super.set(url, fn);
      if (fn) calls.filter((call) => !call.settled && call.url === url).forEach((call) => setImmediate(() => fn(call)));
      return this;
    }
  })();
  function fetch(input, init = {}) {
    const url = new URL(String(input), ORIGIN + '/');
    return new Promise((resolve, reject) => {
      const call = {
        url: url.pathname + url.search,
        method: String(init.method || 'GET').toUpperCase(),
        cache: init.cache,
        aborted: false,
        settled: false,
        respond(status, text = '', headers = {}) {
          if (call.settled) return;
          call.settled = true;
          resolve(new Response(text, { status, headers }));
        },
        failTransport() {
          if (call.settled) return;
          call.settled = true;
          reject(new TypeError('Failed to fetch'));
        },
      };
      const signal = init.signal;
      if (signal) {
        const onAbort = () => {
          call.aborted = true;
          if (!call.settled) {
            call.settled = true;
            reject(abortError());
          }
        };
        if (signal.aborted) onAbort();
        else signal.addEventListener('abort', onAbort, { once: true });
      }
      calls.push(call);
      const answer = answers.get(call.url) || answers.get(url.pathname);
      if (answer) setImmediate(() => answer(call));
    });
  }
  const json = (body, status = 200) => (call) => call.respond(status, JSON.stringify(body), { 'content-type': 'application/json' });
  const html = (body) => (call) => call.respond(200, body, { 'content-type': 'text/html; charset=utf-8' });
  return {
    fetch, calls, answers, json, html,
    of: (url) => calls.filter((call) => call.url === url),
    pending: (url) => calls.filter((call) => call.url === url && !call.settled),
  };
}

// ---- a small document

class FakeEventTarget {
  constructor() { this.listeners = new Map(); }
  addEventListener(type, fn, options) {
    const capture = typeof options === 'boolean' ? options : !!options?.capture;
    const list = this.listeners.get(type) || [];
    if (list.some((entry) => entry.fn === fn && entry.capture === capture)) return;
    list.push({ fn, capture, once: !!options?.once });
    this.listeners.set(type, list);
  }
  removeEventListener(type, fn, options) {
    const capture = typeof options === 'boolean' ? options : !!options?.capture;
    const list = this.listeners.get(type) || [];
    this.listeners.set(type, list.filter((entry) => !(entry.fn === fn && entry.capture === capture)));
  }
  dispatchEvent(event) {
    event.currentTarget = this;
    (this.listeners.get(event.type) || []).slice().forEach((entry) => {
      if (entry.once) this.removeEventListener(event.type, entry.fn, entry.capture);
      entry.fn.call(this, event);
    });
    return !event.defaultPrevented;
  }
  listenerCount(type) {
    if (type) return (this.listeners.get(type) || []).length;
    let total = 0;
    this.listeners.forEach((list) => { total += list.length; });
    return total;
  }
}

// The properties are the object's own, as the code reads them, and the calls are not.
class Style {
  setProperty(name, value) { this[name] = value; }
  removeProperty(name) { delete this[name]; }
}

class ClassList {
  constructor(element) { this.element = element; }
  get values() { return new Set((this.element.getAttribute('class') || '').split(/\s+/).filter(Boolean)); }
  write(values) {
    if (values.size) this.element.setAttribute('class', [...values].join(' '));
    else this.element.removeAttribute('class');
  }
  add(...names) { const v = this.values; names.forEach((n) => v.add(n)); this.write(v); }
  remove(...names) { const v = this.values; names.forEach((n) => v.delete(n)); this.write(v); }
  toggle(name, force) {
    const v = this.values;
    const on = force === undefined ? !v.has(name) : !!force;
    if (on) v.add(name); else v.delete(name);
    this.write(v);
    return on;
  }
  contains(name) { return this.values.has(name); }
}

const VOID = new Set(['link', 'meta', 'br', 'img', 'input']);

class FakeNode extends FakeEventTarget {
  constructor(document, tagName) {
    super();
    // Not listed, so a failed comparison prints this element and not the whole
    // page around it.
    const unlisted = (value) => ({ value, writable: true, enumerable: false });
    Object.defineProperties(this, {
      ownerDocument: unlisted(document), parent: unlisted(null), classList: unlisted(new ClassList(this)), style: unlisted(new Style())
    });
    this.tagName = tagName ? tagName.toUpperCase() : '#fragment';
    this.attributeMap = new Map();
    this.children = [];
    this.text = '';
    this.disabled = false;
  }
  get attributes() { return Array.from(this.attributeMap, ([name, value]) => ({ name, value })); }
  setAttribute(name, value) {
    this.attributeMap.set(name, String(value));
    this.ownerDocument.mutated?.({ type: 'attributes', target: this, attributeName: name });
  }
  getAttribute(name) { return this.attributeMap.has(name) ? this.attributeMap.get(name) : null; }
  hasAttribute(name) { return this.attributeMap.has(name); }
  removeAttribute(name) {
    if (this.attributeMap.delete(name)) this.ownerDocument.mutated?.({ type: 'attributes', target: this, attributeName: name });
  }
  get id() { return this.getAttribute('id') || ''; }
  set id(value) { this.setAttribute('id', value); }
  get href() { return this.hasAttribute('href') ? new URL(this.getAttribute('href'), this.ownerDocument.location.href).href : ''; }
  get src() { return this.hasAttribute('src') ? new URL(this.getAttribute('src'), ORIGIN).href : ''; }
  get target() { return this.getAttribute('target') || ''; }
  get className() { return this.getAttribute('class') || ''; }
  set className(value) { this.setAttribute('class', value); }
  append(...nodes) { nodes.forEach((node) => this.appendChild(node)); }
  get textContent() { return this.text + this.children.map((child) => child.textContent).join(''); }
  set textContent(value) { this.children = []; this.text = String(value); }
  get parentElement() { return this.parent && this.parent.tagName !== '#fragment' ? this.parent : null; }
  get nextElementSibling() {
    const beside = this.parent?.children || [];
    return beside[beside.indexOf(this) + 1] || null;
  }
  get isConnected() {
    let node = this;
    while (node.parent) node = node.parent;
    return node === this.ownerDocument.root;
  }
  appendChild(child) {
    if (child.tagName === '#fragment') {
      child.children.slice().forEach((node) => this.appendChild(node));
      return child;
    }
    child.remove();
    child.parent = this;
    this.children.push(child);
    this.ownerDocument.mutated?.({ type: 'childList', target: this, addedNodes: [child], removedNodes: [] });
    if (this.isConnected) this.ownerDocument.inserted?.(child);
    return child;
  }
  replaceChildren(...nodes) {
    this.children.slice().forEach((child) => child.remove());
    this.text = '';
    nodes.forEach((node) => this.appendChild(node));
  }
  remove() {
    if (!this.parent) return;
    const active = this.ownerDocument.activeElement;
    const target = this.parent;
    target.children = target.children.filter((child) => child !== this);
    this.parent = null;
    this.ownerDocument.mutated?.({ type: 'childList', target, addedNodes: [], removedNodes: [this] });
    // As in a browser, focus on a node taken out falls to the body.
    if (active && this.walk().includes(active)) this.ownerDocument.activeElement = this.ownerDocument.body;
  }
  contains(other) { return this.walk().includes(other); }
  replaceWith(other) {
    const parent = this.parent;
    const index = parent.children.indexOf(this);
    other.remove();
    parent.children[index] = other;
    other.parent = parent;
    this.parent = null;
    if (parent.isConnected) this.ownerDocument.inserted?.(other);
  }
  cloneNode(deep) {
    const copy = new FakeNode(this.ownerDocument, this.tagName === '#fragment' ? null : this.tagName);
    this.attributeMap.forEach((value, name) => copy.setAttribute(name, value));
    copy.text = this.text;
    if (deep) this.children.forEach((child) => { const c = child.cloneNode(true); c.parent = copy; copy.children.push(c); });
    return copy;
  }
  get content() { return this._content; }
  set innerHTML(html) {
    this.children.slice().forEach((child) => child.remove());
    this.text = '';
    parseInto(this, String(html));
    if (this.isConnected) this.walk().forEach((node) => node !== this && this.ownerDocument.inserted?.(node));
  }
  get innerHTML() { return this.textContent; }
  walk() { return [this, ...this.children.flatMap((child) => child.walk())]; }
  querySelectorAll(selector) { return this.walk().slice(1).filter((node) => matches(node, selector)); }
  querySelector(selector) { return this.querySelectorAll(selector)[0] || null; }
  matches(selector) { return selector.split(',').some((part) => matchesSimple(this, part.trim())); }
  closest(selector) {
    let node = this;
    while (node && node.tagName !== '#fragment') {
      if (matches(node, selector)) return node;
      node = node.parent;
    }
    return null;
  }
  focus() {
    for (let node = this; node; node = node.parent) if (node.inert) return;
    this.ownerDocument.activeElement = this;
  }
  // One a script sends that bubbles, such as a key: the document's capturing
  // listeners hear it first, then this element and what is around it.
  dispatchEvent(event) {
    if (!event.bubbles) return super.dispatchEvent(event);
    let stopped = false;
    event.target = this;
    event.preventDefault = () => { event.defaultPrevented = true; };
    event.stopPropagation = event.stopImmediatePropagation = () => { stopped = true; };
    const { ownerDocument } = this;
    for (const { fn } of (ownerDocument.listeners.get(event.type) || []).filter((entry) => entry.capture)) {
      if (!stopped) fn.call(ownerDocument, event);
    }
    for (let node = this; node && !stopped; node = node.parent) super.dispatchEvent.call(node, event);
    return !event.defaultPrevented;
  }
  // Drawn, as far as this page can tell: connected, and neither it nor an
  // ancestor is hidden or styled out of the layout.
  checkVisibility() {
    if (!this.isConnected) return false;
    for (let node = this; node && node.tagName !== '#fragment'; node = node.parent) {
      if (node.hasAttribute('hidden')) return false;
      if (/display:\s*none/.test(node.getAttribute('style') || '')) return false;
    }
    return true;
  }
  // A click bubbles from the element to the document.
  // The window and the document hear it first where they listen for that. What nobody took
  // is the browser's, in the cases that say what it does (`follows`).
  click() {
    let stopped = false;
    let over = false;
    const event = {
      type: 'click', target: this, button: 0, defaultPrevented: false, preventDefault() { this.defaultPrevented = true; },
      stopPropagation() { stopped = true; }, stopImmediatePropagation() { stopped = true; over = true; }
    };
    const { ownerDocument: document } = this;
    const hears = (node, capture = null) => {
      if (stopped) return;
      event.currentTarget = node;
      for (const entry of (node.listeners.get('click') || []).slice()) {
        if (over) return;
        if (capture !== null && entry.capture !== capture) continue;
        if (entry.once) node.removeEventListener('click', entry.fn, entry.capture);
        entry.fn.call(node, event);
      }
    };
    hears(document.defaultView, true);
    hears(document, true);
    for (let node = this; node; node = node.parent) hears(node);
    hears(document, false);
    hears(document.defaultView, false);
    if (!event.defaultPrevented && this.tagName === 'A' && this.hasAttribute('href')) document.follows?.(this);
    return event;
  }
}

// Markup the tests write: elements with quoted attributes, and text.
function parseInto(root, html) {
  const document = root.ownerDocument;
  const stack = [root];
  const tokens = /<!--[\s\S]*?-->|<\/([a-z0-9]+)\s*>|<([a-z0-9]+)((?:\s+[\w-]+(?:="[^"]*")?)*)\s*\/?>|([^<]+)/gi;
  let match;
  while ((match = tokens.exec(html))) {
    const top = stack[stack.length - 1];
    if (match[0].startsWith('<!--')) continue;
    if (match[1]) {
      while (stack.length > 1 && stack.pop().tagName !== match[1].toUpperCase());
      continue;
    }
    if (match[2]) {
      const element = new FakeNode(document, match[2]);
      const attributes = /([\w-]+)(?:="([^"]*)")?/g;
      let attribute;
      while ((attribute = attributes.exec(match[3] || ''))) element.setAttribute(attribute[1], attribute[2] ?? '');
      element.parent = top;
      top.children.push(element);
      if (match[2].toLowerCase() === 'template') {
        element._content = new FakeNode(document, null);
      }
      if (!VOID.has(match[2].toLowerCase()) && !match[0].endsWith('/>')) stack.push(element);
      continue;
    }
    if (match[4] && match[4].trim()) {
      top.text += match[4];
    }
  }
}

function matchesSimple(node, part) {
  const parsed = /^([a-z0-9]+)?(?:#([\w-]+))?(?:\.([\w-]+))?((?:\[[\w-]+(?:="?[^"\]]*"?)?\])*)$/i.exec(part);
  if (!parsed) return false;
  const [, tag, id, cls, attributes] = parsed;
  if (tag && node.tagName !== tag.toUpperCase()) return false;
  if (id && node.id !== id) return false;
  if (cls && !node.classList.contains(cls)) return false;
  return Array.from(attributes.matchAll(/\[([\w-]+)(?:="?([^"\]]*)"?)?\]/g)).every(([, attribute, value]) => (
    node.hasAttribute(attribute) && (value === undefined || node.getAttribute(attribute) === value)));
}

function matches(node, selector) {
  if (!node.tagName || node.tagName === '#fragment') return false;
  return selector.split(',').some((group) => {
    const parts = group.trim().split(/\s+/);
    if (!matchesSimple(node, parts[parts.length - 1])) return false;
    let ancestor = node.parent;
    for (let i = parts.length - 2; i >= 0; i -= 1) {
      while (ancestor && !(ancestor.tagName !== '#fragment' && matchesSimple(ancestor, parts[i]))) ancestor = ancestor.parent;
      if (!ancestor) return false;
      ancestor = ancestor.parent;
    }
    return true;
  });
}

// ---- the history: entries of this document, and one before it

// `from` is the history of a page that is loaded again, on the entry it stood on.
// What engines do with an entry the browser makes itself, for a hash, measured in each.
// `navigation`: it says what kind of change it was, before anything else is told.
// `empties`: the hash that is there already, pressed again, leaves nothing on its entry.
// `silent`: and no `popstate` comes for that.
// `late`: a changed hash is told a moment after its step, and not with it.
const ENGINES = {
  chromium: { navigation: true },
  firefox: { navigation: true, empties: true },
  'silent firefox': { navigation: true, empties: true, silent: true },
  older: {},
  // Firefox 146, as measured.
  'older firefox': { empties: true, silent: true, late: true },
};
let engineNow = process.env.ENGINE || 'chromium';

function makeHistory(window, location, record, from = null) {
  const engine = ENGINES[engineNow];
  const entries = from ? structuredClone(from.entries) : [{ url: 'http://elsewhere.test/', state: null, other: true }];
  let index = from ? from.index() : 0;
  const changed = new Set();
  // In a browser the kind of change is told before the call that made it returns.
  const tell = (navigationType) => { if (engine.navigation) [...changed].forEach((fn) => fn({ type: 'currententrychange', navigationType })); };
  // One listener after another, and what each of them promised runs before the next.
  const each = async (event) => {
    const now = () => window.listeners.get(event.type) || [];
    for (const entry of now().slice()) {
      if (!now().includes(entry)) continue;
      entry.fn.call(window, event);
      for (let n = 0; n < 30; n += 1) await null;
    }
  };
  // A step in the page, and after it that the hash is another one.
  const step = async (from, state) => {
    const told = { type: 'hashchange', oldURL: from, newURL: location.href };
    const changed = new URL(from).hash !== new URL(location.href).hash;
    if (changed && engine.late) window.setTimeout(() => each(told), 3);
    await each({ type: 'popstate', state });
    if (changed && !engine.late) await each(told);
  };
  const add = (entry) => {
    entries.splice(index + 1);
    entries.push(entry);
    index += 1;
    location.set(entry.url);
    tell('push');
  };
  const history = {
    scrollRestoration: 'auto',
    get length() { return entries.length; },
    get state() { return entries[index].state; },
    pushState(state, _title, url) {
      add({ url: new URL(url, location.href).href, state: structuredClone(state) });
    },
    replaceState(state, _title, url) {
      Object.assign(entries[index], { url: url === undefined ? entries[index].url : new URL(url, location.href).href, state: structuredClone(state) });
      location.set(entries[index].url);
      tell('replace');
    },
    // What the browser does by itself for a hash that is typed or linked to: a new
    // entry with nothing on it, or the one it is on when that hash is there already.
    hash(value) {
      const url = new URL(value, location.href).href;
      const from = entries[index].url;
      const same = url === from;
      if (same) {
        if (engine.empties) entries[index].state = null;
        tell('replace');
      } else {
        add({ url, state: null });
      }
      if (!same || !engine.silent) step(from, null);
    },
    // An address the page puts in this one's place, with a hash: nothing is left on it.
    swap(value) {
      const from = entries[index].url;
      entries[index] = { url: new URL(value, location.href).href, state: null };
      location.set(entries[index].url);
      tell('replace');
      step(from, null);
    },
    // A move to an entry of another document is the browser's: this page goes.
    async go(delta) {
      // No step at all is a reload, as in a browser.
      if (!delta) {
        location.reload();
        return;
      }
      const next = index + delta;
      if (next < 0 || next >= entries.length) return;
      const from = entries[index].url;
      index = next;
      if (entries[index].other) {
        record.left.push(entries[index].url);
        return;
      }
      location.set(entries[index].url);
      tell('traverse');
      await step(from, entries[index].state);
    },
    back() { return history.go(-1); },
    forward() { return history.go(1); },
    entries,
    index: () => index,
  };
  if (engine.navigation) {
    window.navigation = {
      addEventListener(type, fn) { assert.strictEqual(type, 'currententrychange'); changed.add(fn); },
    };
  }
  return history;
}

// ---- one page: the shell scripts under test, with two pilot views

const ENTRY_TABLE = {
  views: {
    home: {
      fragment: '/app/home/workspace',
      scripts: [{ src: '/h/home.js' }],
      styles: [],
      reads: [{ route: '/app/home/', urls: ['/app/home/api/pulse'] }],
      contract: true,
    },
    memories: {
      fragment: '/app/memories/workspace',
      scripts: [{ src: '/t/transcripts.js' }],
      styles: ['/t/date-nav.css'],
      reads: [{ route: '/app/memories/{day}', urls: ['/app/transcripts/api/day/{day}'] }],
      openDay: { route: '/app/memories/', url: '/app/transcripts/api/open-day' },
      contract: true,
    },
    more: {
      fragment: '/app/more/workspace',
      scripts: [{ src: '/m/more.js' }],
      styles: [],
      reads: [],
      contract: true,
    },
    // Its code is inline in its fragment, as the real one's is. Its list
    // state is the address's query and an entity is its hash.
    entities: {
      fragment: '/app/entities/workspace',
      scripts: [],
      styles: [],
      reads: [{ route: '/app/entities/', urls: ['/app/entities/api/state'] }],
      contract: true,
    },
    // Two modes in one fragment, as the real one: the overview, and a day.
    speakers: {
      fragment: '/app/speakers/workspace',
      scripts: [],
      styles: [],
      reads: [{ route: '/app/speakers/', urls: ['/app/speakers/api/state'] }, { route: '/app/speakers/{day}', urls: ['/app/speakers/api/state'] }],
      contract: true,
    },
    // Sources' reads are named by its first-read line; support reads nothing.
    sources: {
      fragment: '/app/sources/workspace',
      scripts: [],
      styles: [],
      reads: [{ route: '/app/sources/', urls: ['/app/network/api/clients', '/app/settings/api/plaud', '/app/settings/api/granola', '/app/settings/api/garmin'] }],
      contract: true,
    },
    support: {
      fragment: '/app/support/workspace',
      scripts: [],
      styles: [],
      reads: [],
      contract: true,
    },
    settings: {
      fragment: '/app/settings/workspace',
      scripts: [],
      styles: [],
      reads: [],
    },
    // Network's code is inline in its fragment, as the real one's is; its
    // first heading isn't its title, so its root asks for arrivals on <main>.
    network: {
      fragment: '/app/network/workspace',
      scripts: [],
      styles: [],
      reads: [{ route: '/app/network/', urls: ['/app/network/api/state', '/app/network/api/clients'] }],
      contract: true,
    },
    // Agents' code is inline in its fragment, as the real one's is.
    agents: {
      fragment: '/app/agents/workspace',
      scripts: [],
      styles: [],
      reads: [{ route: '/app/agents/', urls: ['/app/agents/api/state', '/app/agents/api/memories'] }],
      contract: true,
    },
    health: {
      fragment: '/app/health/workspace',
      scripts: [],
      styles: [],
      reads: [],
    },
    body: {
      fragment: '/app/body/workspace',
      scripts: [{ src: '/b/body.js' }],
      styles: ['/static/date-nav.css'],
      reads: [
        { route: '/app/body/', urls: ['/app/body/api/status'] },
        { route: '/app/body/{day}', urls: ['/app/body/api/day/{day}'] },
      ],
      contract: true,
    },
    // No open-day read. An undated address is today's, and the view says so.
    activities: {
      fragment: '/app/activities/workspace',
      scripts: [{ src: '/a/activities.js' }],
      styles: [],
      reads: [{ route: '/app/activities/{day}', urls: ['/app/activities/api/day/{day}/view'] }],
      contract: true,
    },
    // No open-day read. An undated address is the last day with a location,
    // and the view says so after it has read the index. A week, a month, the
    // place list and a place are their own pages of this view.
    map: {
      fragment: '/app/map/workspace',
      scripts: [{ src: '/a/map.js' }],
      styles: [],
      reads: [
        { route: '/app/map/week/{day}', urls: ['/app/map/api/week/{day}'] },
        { route: '/app/map/{day}', urls: ['/app/map/api/day/{day}'] },
        { route: '/app/map/places', urls: ['/app/map/api/places'] },
        { route: '/app/map/', urls: ['/app/map/api/index'] },
      ],
      contract: true,
    },
    // Its code is inline in its fragment, as the real one's is. Its state is
    // the address's query, so its own links keep the path.
    search: {
      fragment: '/app/search/workspace',
      scripts: [],
      styles: [],
      reads: [],
      contract: true,
    },
  },
};

// Search's script, run inline from its fragment. Held answers live at the
// script's top level, which runs once in the life of the page.
const SEARCH_CODE = `
    window.__searchRuns = (window.__searchRuns || 0) + 1;
    const held = new Map();
    window.SolViews.register('search', {
      needs: async (route, read) => {
        const q = new URLSearchParams(route.search).get('q');
        if (q && held.get(route.entry)?.search !== route.search) await read('/app/search/api/search?q=' + q);
      },
      mount(ctx) {
        const views = window.__views.search;
        views.mounts += 1;
        const path = window.location.pathname;
        let shown = null;
        const entry = () => (window.history.state && window.history.state.solRoute ? window.history.state.solRoute.id : null);
        const show = (restore) => {
          const search = window.location.search;
          shown = search;
          const q = new URLSearchParams(search).get('q') || '';
          const root = document.getElementById('search-root');
          if (!q) { if (root) root.textContent = 'empty'; ctx.ready('content'); return; }
          const id = entry();
          const kept = restore ? held.get(id) : null;
          if (kept && kept.search === search) {
            views.held += 1;
            views.draws.push(kept.answer);
            if (root) root.textContent = kept.answer;
            ctx.ready('content');
            return;
          }
          ctx.read('/app/search/api/search?q=' + q, { fresh: true }).then((answer) => {
            if (window.location.pathname !== path || shown !== search) return;
            held.set(id, { search, answer: answer.q });
            views.draws.push(answer.q);
            const now = document.getElementById('search-root');
            if (now) now.textContent = answer.q;
            ctx.ready('content');
          }, () => ctx.ready('error'));
        };
        ctx.on(document, 'click', (event) => {
          if (event.defaultPrevented || event.button !== 0) return;
          const link = event.target && event.target.closest ? event.target.closest('a[href]') : null;
          if (!link) return;
          const url = new URL(link.href, window.location.href);
          if (url.pathname !== path || window.location.pathname !== path || url.search === window.location.search) return;
          event.preventDefault();
          views.own.push(url.search);
          ctx.history.push(path + url.search);
          show(false);
        });
        ctx.on(window, 'popstate', () => {
          if (window.location.pathname !== path || window.location.search === shown) return;
          views.pops += 1;
          show(true);
        });
        show(true);
        return { dispose() { views.disposes += 1; } };
      }
    });`;

// Entities' script, inline as the real one is: the journal's address for it
// has a slash, and a link to its own path with another query or hash is its
// own entry.
const ENTITIES_CODE = `
    window.SolViews.register('entities', {
      needs: (route, read) => read('/app/entities/api/state'),
      mount(ctx) {
        const views = window.__views.entities;
        views.mounts += 1;
        const here = () => /^\\/app\\/entities(\\/|$)/.test(window.location.pathname);
        if (window.location.pathname === '/app/entities') {
          ctx.history.replace('/app/entities/' + window.location.search + window.location.hash);
        }
        views.addresses.push(window.location.pathname + window.location.search + window.location.hash);
        const show = () => {
          const id = window.location.hash.slice(1);
          views.shown.push(id || 'list');
          const root = document.getElementById('entities-root');
          if (root) root.textContent = id ? 'entity ' + id : 'list';
          ctx.ready('content');
        };
        ctx.read('/app/entities/api/state').then(show, () => ctx.ready('error'));
        ctx.on(document, 'click', (event) => {
          if (event.defaultPrevented || event.button !== 0 || !here()) return;
          const link = event.target && event.target.closest ? event.target.closest('a[href]') : null;
          if (!link) return;
          const url = new URL(link.href, window.location.href);
          if (!/^\\/app\\/entities(\\/|$)/.test(url.pathname)) return;
          if (url.pathname === window.location.pathname && url.search === window.location.search && url.hash === window.location.hash) return;
          event.preventDefault();
          views.own.push(url.search + url.hash);
          ctx.history.push('/app/entities/' + url.search + url.hash);
          show();
        });
        ctx.on(window, 'popstate', () => {
          if (!here()) return;
          views.pops += 1;
          show();
        });
        return { dispose() { views.disposes += 1; } };
      }
    });`;

// Speakers' script, inline as the real one is: a mount draws the overview or
// a day from its own address, and only a day takes another day in place.
const SPEAKERS_CODE = `
    window.SolViews.register('speakers', {
      needs: (route, read) => read('/app/speakers/api/state'),
      mount(ctx) {
        const views = window.__views.speakers;
        views.mounts += 1;
        const day = ctx.route.day;
        views.modes.push(day ? 'day ' + day + ctx.route.hash : 'overview' + ctx.route.hash);
        const root = document.getElementById(day ? 'speakersDayView' : 'speakersOverviewView');
        root.removeAttribute('hidden');
        ctx.read('/app/speakers/api/state').then(() => ctx.ready('content'), () => ctx.ready('error'));
        if (!day) return { dispose() { views.disposes += 1; } };
        return {
          dispose() { views.disposes += 1; },
          update(params) { views.updates.push(params.day); ctx.ready('content'); },
        };
      }
    });`;

// Sources draws its heading itself, into the root it ships; support ships its
// heading. Both inline, with a script that only registers.
const SOURCES_CODE = `
    window.SolViews.register('sources', {
      needs: (route, read) => read('/app/network/api/clients'),
      mount(ctx) {
        const views = window.__views.sources;
        views.mounts += 1;
        const root = document.getElementById('sources-root');
        Promise.all([
          ctx.fetch('/app/network/api/clients', { method: 'GET' }),
          ctx.fetch('/app/settings/api/plaud', { method: 'GET' }),
          ctx.fetch('/app/settings/api/granola', { method: 'GET' }),
          ctx.fetch('/app/settings/api/garmin', { method: 'GET' }),
        ]).then(() => {
          const heading = document.createElement('h1');
          heading.textContent = 'sources';
          root.appendChild(heading);
          ctx.ready('content');
        }, () => ctx.ready('error'));
        return () => { views.disposes += 1; };
      }
    });`;

const SUPPORT_CODE = `
    window.SolViews.register('support', {
      needs: async () => {},
      mount(ctx) {
        const views = window.__views.support;
        views.mounts += 1;
        ctx.ready('content');
        return () => { views.disposes += 1; };
      }
    });`;

// Network reads its state and its devices, shows the page once the state is
// in, and on a #devices arrival that isn't a back lands on the devices
// heading after the router has placed it. ?pair= opens on the first view only.
const NETWORK_CODE = `
    window.SolViews.register('network', {
      needs: (route, read) => read('/app/network/api/state'),
      mount(ctx) {
        const views = window.__views.network;
        views.mounts += 1;
        const arrival = window.solRouter.arrival();
        views.arrivals.push(arrival);
        if (!arrival && new URLSearchParams(location.search).get('pair')) views.pairStarts += 1;
        const content = document.getElementById('link-dashboard-content');
        let shown = false;
        let listed = false;
        const land = () => {
          if (!shown || !listed || location.hash !== '#devices' || arrival === 'pop') return;
          ctx.setTimeout(() => document.getElementById('devices').focus(), 0);
        };
        ctx.read('/app/network/api/state').then(() => { content.removeAttribute('hidden'); shown = true; ctx.ready('content'); land(); }, () => ctx.ready('error'));
        ctx.read('/app/network/api/clients').then(() => { listed = true; land(); });
        return () => { views.disposes += 1; };
      }
    });`;

// Agents reads its state and its memory summary, and opens a memory named by
// a #memories/ hash, on arrival or in place, clearing the hash through the
// view contract as the real one does.
const AGENTS_CODE = `
    window.SolViews.register('agents', {
      needs: (route, read) => Promise.all([read('/app/agents/api/state'), read('/app/agents/api/memories')]),
      mount(ctx) {
        const views = window.__views.agents;
        views.mounts += 1;
        const open = () => {
          const found = /^#memories\\/(\\w+)$/.exec(location.hash);
          if (!found) return;
          views.opened.push(found[1]);
          ctx.history.replace(location.pathname + location.search);
        };
        Promise.all([ctx.read('/app/agents/api/state'), ctx.read('/app/agents/api/memories')])
          .then(() => { ctx.ready('content'); open(); }, () => ctx.ready('error'));
        ctx.on(window, 'hashchange', open);
        return () => { views.disposes += 1; };
      }
    });`;

const FRAGMENTS = {
  '/app/agents/workspace': '<main class="agents" id="agents-root" tabindex="-1"><div id="agents-view"><p>agents</p>'
    + '<a href="/app/settings#trash">open trash</a><a href="/app/settings/?facet=work">a facet</a><a href="/app/entities/">an entity</a>'
    + '<a href="/app/agents/#memories/m2">a memory</a></div></main>'
    + '<script>' + AGENTS_CODE + '</script>',
  '/app/sources/workspace': '<main id="sources-root" class="sources-page" tabindex="-1"></main><a href="/app/support/">support</a><a href="/app/network/">manage devices</a>'
    + '<script>' + SOURCES_CODE + '</script>',
  '/app/support/workspace': '<div class="support-workspace"><section class="support-page"><h1>support</h1>'
    + '<button type="button" id="make-report">make a report</button><a href="/app/sources/">sources</a></section>'
    + '<script>' + SUPPORT_CODE + '</script></div>',
  '/app/network/workspace': '<main id="link-workspace-root" tabindex="-1" data-arrival-focus="main"><div id="link-dashboard-content" hidden>'
    + '<section><h2 id="devices" tabindex="-1">devices</h2></section><a href="/app/sources/">sources</a><a href="/app/settings/">settings</a></div></main>'
    + '<script>' + NETWORK_CODE + '</script>',
  '/app/health/workspace': '<div><h2>health</h2><a href="/app/network/#devices">devices</a></div>',
  '/app/speakers/workspace': '<header><h1>speakers</h1><div data-date-nav></div></header><div id="speakersDayView" hidden><nav><h2 class="spk-segments-header">segments</h2></nav>'
    + '<a href="/app/speakers/#spkNewVoicesSection">look for new voices</a><a href="/app/speakers/20260103">next day</a></div>'
    + '<div id="speakersOverviewView" hidden><section hidden><h2>grid</h2></section><a href="/app/speakers/20260102">a day</a>'
    + '<a href="/app/speakers/20260102#owner-teach">teach</a></div>'
    + '<script>' + SPEAKERS_CODE + '</script>',
  '/app/home/workspace': '<div class="home"><h2>your day</h2><div id="home-root"></div></div><script src="/h/home.js"></script>',
  '/app/memories/workspace': '<link rel="stylesheet" href="/t/date-nav.css"><div class="tr"><h2 data-day-heading>day</h2><div id="tr-root"></div></div><script src="/t/transcripts.js"></script>',
  '/app/more/workspace': '<div class="more"><div id="more-root"></div><a href="/app/memories/">memories</a><a href="/app/home/">home</a><a href="/app/body/">body</a><a href="/app/activities/">activities</a><a href="/app/map/">map</a><a href="/app/settings/">settings</a></div><script src="/m/more.js"></script>',
  '/app/body/workspace': '<link rel="stylesheet" href="/static/date-nav.css"><div class="body-shell"><h1 class="body-title">body</h1><div id="body-root"></div><a class="body-day-cell" href="/app/body/20260102">day</a></div><script src="/b/body.js"></script>',
  '/app/activities/workspace': '<div class="activities"><h1>activities</h1><div id="activities-root"></div><a href="/app/activities/20260103">day</a></div><script src="/a/activities.js"></script>',
  '/app/map/workspace': '<div class="map"><h1>map</h1><div id="map-root"></div><a href="/app/map/20261003">day</a><a href="/app/map/week/20261005">week</a><a href="/app/map/month/202610">month</a><a href="/app/map/places">places</a><a href="/app/map/place/0123456789ab">place</a></div><script src="/a/map.js"></script>',
  '/app/search/workspace': '<section id="journal-search"><h1>search your journal</h1><div id="search-root"></div>'
    + '<a href="/app/search/?q=alpha">alpha</a><a href="/app/search/?q=alpha&offset=20">older</a>'
    + '<a href="/app/memories/20260102?stream=ja1r#090000_300">segment</a><a href="/app/map/20261003">place</a>'
    + '<a href="/app/home/week/20260102">week</a><a href="/app/home/weeks/20261228">calendar</a><a href="/app/entities/#ada">entity</a></section>'
    + '<script>' + SEARCH_CODE + '</script>',
  '/app/entities/workspace': '<section style="display: none"><h2>nothing in this facet yet</h2></section><div id="entities-root"></div>'
    + '<a href="/app/entities/?folder=hidden">hidden</a><a href="/app/entities/#ada">ada</a><a href="/app/search/">search</a>'
    + '<script>' + ENTITIES_CODE + '</script>',
  '/app/settings/workspace': '<div><h2>settings</h2></div>',
};

// Each pilot view adds one of everything the contract takes back, and reads
// through the store. `views` counts mounts, updates and draws.
const VIEW_CODE = {
  '/h/home.js': `
    window.SolViews.register('home', {
      needs: (route, read) => read('/app/home/api/pulse'),
      mount(ctx) {
        window.__views.home.mounts += 1;
        ctx.on(document, 'keydown', () => {});
        ctx.on(window, 'resize', () => {});
        ctx.setInterval(() => {}, 60000);
        ctx.setTimeout(() => {}, 30000);
        ctx.listen('supervisor', () => {});
        ctx.onConnectionState(() => {});
        ctx.observe(new window.FakeObserver());
        ctx.global('homeGlobal', () => {});
        ctx.bodyClass('home-open', true);
        if (window.__views.home.title) ctx.title(window.__views.home.title);
        if (window.__views.home.throwAfterAdding) throw new Error('home failed part-way');
        if (window.__views.home.drawHeading) {
          const heading = document.createElement('h2');
          heading.textContent = 'your week';
          document.querySelector('.home').appendChild(heading);
        }
        ctx.read('/app/home/api/pulse').then((pulse) => {
          window.__views.home.draws.push(pulse);
          document.getElementById('home-root').textContent = String(pulse.n);
          ctx.ready('content');
        }, () => ctx.ready('error'));
        return () => { window.__views.home.disposes += 1; };
      }
    });`,
  // Draws a label as it runs, before the view registers.
  '/t/labels.js': `
    window.__labels = window.JournalI18n.render(window.__labelId);
    window.__labelRuns = (window.__labelRuns || 0) + 1;`,
  '/t/transcripts.js': `
    window.SolViews.register('memories', {
      needs: (route, read) => read('/app/transcripts/api/day/' + route.day),
      mount(ctx) {
        const views = window.__views.memories;
        views.mounts += 1;
        let day = ctx.route.day;
        ctx.on(document, 'keydown', () => {});
        ctx.on(window, 'popstate', () => { views.pops += 1; });
        ctx.setInterval(() => {}, 60000);
        ctx.listen('change', () => {});
        const read = () => {
          const asked = day;
          ctx.read('/app/transcripts/api/day/' + asked).then((answer) => {
            if (asked !== day) return;
            views.draws.push(answer.day);
            document.querySelector('[data-day-heading]').textContent = answer.day;
            ctx.ready(answer.empty ? 'empty' : 'content');
          }, () => ctx.ready('error'));
        };
        window.__openSegment = (key) => ctx.history.push(window.location.pathname + '?stream=a#' + key + '/transcript');
        read();
        return {
          update(params) {
            views.updates.push(params.day);
            day = params.day;
            read();
          },
          dispose() { views.disposes += 1; }
        };
      }
    });`,
  '/m/more.js': `
    window.SolViews.register('more', {
      needs: async () => {},
      mount(ctx) {
        window.__views.more.mounts += 1;
        ctx.on(document, 'keydown', () => {});
        ctx.ready('content');
        return () => { window.__views.more.disposes += 1; };
      }
    });`,
  '/b/body.js': `
    window.SolViews.register('body', {
      needs: (route, read) => read(route.day ? '/app/body/api/day/' + route.day : '/app/body/api/status'),
      mount(ctx) {
        const views = window.__views.body;
        views.mounts += 1;
        let day = ctx.route.day;
        const read = () => {
          const asked = day;
          const url = asked ? '/app/body/api/day/' + asked : '/app/body/api/status';
          ctx.read(url).then((answer) => {
            if (asked !== day) return;
            views.draws.push(asked || 'overview');
            const root = document.getElementById('body-root');
            if (root) root.textContent = asked || 'overview';
            ctx.ready('content');
          }, () => { if (asked === day) ctx.ready('error'); });
        };
        read();
        return {
          update(params) {
            views.updates.push(params.day);
            day = params.day;
            read();
          },
          dispose() { views.disposes += 1; }
        };
      }
    });`,
  '/a/activities.js': `
    window.SolViews.register('activities', {
      needs: (route, read) => read('/app/activities/api/day/' + (route.day || '20260102') + '/view'),
      mount(ctx) {
        const views = window.__views.activities;
        views.mounts += 1;
        // The fixed day stands in for today, so the case does not depend on the clock.
        if (!ctx.route.day) {
          ctx.history.replace('/app/activities/20260102' + window.location.search + window.location.hash);
          ctx.route = window.SolViews.routeOf(window.location);
        }
        let day = ctx.route.day;
        let selected = window.location.hash.indexOf('#work/') === 0 ? 'standup' : null;
        ctx.on(window, 'popstate', () => {
          if (window.location.pathname === '/app/activities/' + day) views.pops += 1;
        });
        window.__activitySelected = () => selected;
        window.__openActivity = () => {
          selected = 'standup';
          ctx.history.push(window.location.pathname + window.location.search + '#work/standup');
        };
        // Registered at mount, after the router's click listener. A click the
        // router has taken is the owner leaving, so the sheet stays.
        ctx.on(document, 'click', (event) => {
          if (!selected || event.defaultPrevented) return;
          selected = null;
          ctx.history.push(window.location.pathname + window.location.search);
        });
        const read = () => {
          const asked = day;
          ctx.read('/app/activities/api/day/' + asked + '/view').then((answer) => {
            if (asked !== day) return;
            views.draws.push(answer.day);
            const root = document.getElementById('activities-root');
            if (root) root.textContent = answer.day;
            ctx.ready('content');
          }, () => { if (asked === day) ctx.ready('error'); });
        };
        read();
        return {
          update(params) {
            views.updates.push(params.day);
            day = params.day;
            read();
          },
          dispose() { views.disposes += 1; }
        };
      }
    });`,
  '/a/map.js': `
    window.SolViews.register('map', {
      needs: async (route, read) => {
        const parts = route.pathname.split('/').filter(Boolean);
        if (parts[2] && !route.day) return;
        const day = route.day || (await read('/app/map/api/index')).coverage?.end;
        if (day) await read('/app/map/api/day/' + day);
      },
      async mount(ctx) {
        const views = window.__views.map;
        views.mounts += 1;
        ctx.onDispose(() => { views.cleanups += 1; });
        if (views.wait) await views.wait;
        const parts = window.location.pathname.split('/').filter(Boolean);
        const digits = (value, n) => new RegExp('^[0-9]{' + n + '}$').test(value || '');
        const monthNumber = parts[3] ? Number(parts[3].slice(4, 6)) : 0;
        const page = (parts[2] === 'week' && digits(parts[3], 8))
          || (parts[2] === 'month' && digits(parts[3], 6) && monthNumber >= 1 && monthNumber <= 12)
          || (parts[2] === 'places' && parts.length === 3)
          || (parts[2] === 'place' && parts.length === 4);
        if (page) {
          views.pages.push(window.location.pathname);
          const root = document.getElementById('map-root');
          if (root) root.textContent = window.location.pathname;
          ctx.ready('content');
          return {
            update(params) {
              views.updates.push(params.day);
              const asked = params.day;
              ctx.read('/app/map/api/day/' + asked).then((answer) => {
                views.draws.push(answer.day);
                const shown = document.getElementById('map-root');
                if (shown) shown.textContent = answer.day;
                ctx.ready('content');
              }, () => ctx.ready('error'));
            },
            dispose() { views.disposes += 1; }
          };
        }
        let day = ctx.route.day;
        if (!day) {
          // The index answers after the owner may already have left. A day
          // written then would replace the page they opened.
          const index = await new Promise((resolve) => {
            let settled = false;
            const done = (value) => { if (!settled) { settled = true; resolve(value); } };
            if (ctx.signal.aborted) { done(null); return; }
            ctx.signal.addEventListener('abort', () => done(null), { once: true });
            ctx.read('/app/map/api/index').then(done, () => done(null));
          });
          const here = window.location.pathname;
          const end = index && index.coverage && index.coverage.end;
          if (!end || ctx.signal.aborted || (here !== '/app/map' && here !== '/app/map/')) {
            return { dispose() { views.disposes += 1; } };
          }
          ctx.history.replace('/app/map/' + end + window.location.search + window.location.hash);
          ctx.route = window.SolViews.routeOf(window.location);
          day = ctx.route.day;
        }
        const read = () => {
          const asked = day;
          ctx.read('/app/map/api/day/' + asked).then((answer) => {
            if (asked !== day) return;
            views.draws.push(answer.day);
            const root = document.getElementById('map-root');
            if (root) root.textContent = answer.day;
            ctx.ready('content');
          }, () => { if (asked === day) ctx.ready('error'); });
        };
        read();
        return {
          update(params) {
            views.updates.push(params.day);
            day = params.day;
            read();
          },
          dispose() { views.disposes += 1; }
        };
      }
    });`,
};

// The two that see to the page's entries, before anything else runs.
function historyScripts() {
  const page = fs.readFileSync(path.join(crateDir, 'assets/static/shell.html'), 'utf8');
  return ['Back can open an address', "Every entry of the page's history"].map((start) => {
    const at = page.indexOf(`<script>\n    // ${start}`);
    assert.ok(at !== -1, `shell.html has the script "${start}"`);
    return page.slice(at + '<script>'.length, page.indexOf('</script>', at));
  });
}

function headScript() {
  const page = fs.readFileSync(path.join(crateDir, 'assets/static/shell.html'), 'utf8');
  return page.match(/<script>\s*\/\/ The journal's front door[\s\S]*?<\/script>/)[0]
    .replace(/^<script>/, '').replace(/<\/script>$/, '')
    .replace('{/*entry-table*/}', JSON.stringify(ENTRY_TABLE));
}

// The page a build serves in one language: the engine and that language's
// first messages, with every other view's part at its address.
const partAddress = (locale, part) => `/static/0123456789abcdef/messages/${locale}/${part}.json`;
const partText = (locale, part) => fs.readFileSync(path.join(partsDir, locale, `${part}.json`), 'utf8');

function startWithParts(window, locale) {
  vm.createContext(window);
  window.document.documentElement.lang = locale;
  for (const file of ['en-US/core.js', `${locale}/core.js`, 'messages.js']) {
    vm.runInContext(fs.readFileSync(path.join(partsDir, file), 'utf8'), window, { filename: file });
  }
  vm.runInContext(staticSource('convey_copy.js'), window, { filename: 'convey_copy.js' });
}

function servePart(page, locale, part) {
  page.server.answers.set(partAddress(locale, part), (call) => call.respond(200, partText(locale, part), { 'content-type': 'application/json' }));
}

function serveParts(page, locale) {
  const table = page.window.__SOL_ENTRY_TABLE__;
  const names = fs.readdirSync(path.join(partsDir, locale)).filter((name) => name.endsWith('.json')).map((name) => name.replace('.json', ''));
  const both = (part) => ['en-US', locale].map((tag) => partAddress(tag, part));
  for (const [name, row] of Object.entries(table.views)) row.messages = names.includes(name) ? both(name) : [];
  // The parts of views this small page has no row for come with the last one.
  table.restMessages = names.filter((name) => !table.views[name]).flatMap(both);
  for (const name of names) for (const tag of ['en-US', locale]) servePart(page, tag, name);
}

// A plain message of one view's part, and its text: one that no other part
// has, if there is one.
function messageOf(locale, part) {
  const arguments_ = JSON.parse(partText('en-US', part)).messages;
  const texts = JSON.parse(partText(locale, part)).text;
  const others = fs.readdirSync(path.join(partsDir, locale))
    .filter((name) => name.endsWith('.json') && name !== `${part}.json`)
    .map((name) => JSON.parse(partText(locale, name.replace('.json', ''))).text);
  const plain = Object.keys(texts).filter((name) => !name.includes('/') && !arguments_[name] && /^[\p{L} ]+$/u.test(texts[name]));
  const id = plain.find((name) => !others.some((text) => Object.hasOwn(text, name))) ?? plain[0];
  return { id, text: texts[id] };
}

// The shell's scripts, in the order the page runs them.
const SHELL_ORDER = Array.from(fs.readFileSync(path.join(crateDir, 'assets/static/shell.html'), 'utf8')
  .matchAll(/<script src="\/static\/([\w-]+\.js)"/g), (match) => match[1]);

// What the dialogs of the shell need of a page, for a case that has the real ones.
function readyForDialogs(window, document) {
  window.whenShellReady = (fn) => fn();
  window.MutationObserver = class { observe() {} disconnect() {} };
  window.requestAnimationFrame = (fn) => window.setTimeout(fn, 16);
  window.getComputedStyle = () => ({ overflowY: 'visible', position: 'static' });
  Object.assign(window.SurfaceState, { loading: () => '<p>loading</p>', empty: () => '<p>empty</p>' });
  const box = document.createElement('div');
  box.innerHTML = '<div id="errorModal" role="dialog" aria-modal="true"><p id="errorMessage"></p><button class="close">close</button></div>';
  const [errorModal] = box.children;
  errorModal.style.display = 'none';
  document.body.appendChild(errorModal);
}

// `early` is what the owner presses before the page's own files are there.
function makePage({ pathname = '/app/home/', transitions = false, hosted = false, partsIn = null, dialogs = [], from = null, early = [], session = [] } = {}) {
  const clock = makeClock();
  const server = makeServer();
  const record = { goneScripts: new Set(), locks: 0, drops: 0, assigned: [], replaced: [], hrefs: [], reloads: [], left: [], announced: [], skipped: 0, transitions: 0 };
  const storage = new Map();
  const writes = [];
  let current = new URL(pathname, ORIGIN);
  const location = {
    get origin() { return ORIGIN; },
    get pathname() { return current.pathname; },
    get search() { return current.search; },
    get hash() { return current.hash; },
    get href() { return current.href; },
    set href(value) { record.assigned.push(new URL(value, current.href).pathname); },
    set(url) { current = new URL(url, current.href); },
    assign(value) { record.hrefs.push(new URL(value, current.href).href); record.assigned.push(new URL(value, current.href).pathname); window.dispatchEvent({ type: 'pageswap', viewTransition: viewTransitionStub(record) }); },
    // A page load like the other, on the entry the browser is on.
    replace(value) { record.replaced.push(new URL(value, current.href).pathname); location.assign(value); },
    reload() { record.reloads.push(current.pathname); window.dispatchEvent({ type: 'pageswap', viewTransition: viewTransitionStub(record) }); },
  };
  const window = new FakeEventTarget();
  const document = new FakeEventTarget();
  document.location = location;
  document.defaultView = window;
  document.title = 'journal';
  document.visibilityState = 'visible';
  document.hidden = false;
  document.readyState = 'complete';
  document.activeElement = null;
  document.root = new FakeNode(document, 'html');
  document.documentElement = document.root;
  document.head = document.root.appendChild(new FakeNode(document, 'head'));
  document.body = document.root.appendChild(new FakeNode(document, 'body'));
  document.inserted = (node) => {
    // An inline script runs when it goes into the page.
    if (node.tagName === 'SCRIPT' && !node.hasAttribute('src') && node.text.trim()) {
      try {
        vm.runInContext(node.text, window, { filename: 'inline' });
      } catch (error) {
        window.__scriptErrors.push(error);
        // As a browser reports it: with no file name.
        window.dispatchEvent({ type: 'error', target: window, error, message: String(error), filename: '' });
      }
    }
    if (node.tagName === 'SCRIPT' && node.hasAttribute('src')) {
      const src = node.getAttribute('src');
      setImmediate(() => {
        if (record.goneScripts.has(src)) {
          // The window's capturing listeners hear it before the element's own.
          window.dispatchEvent({ type: 'error', target: node });
          node.dispatchEvent({ type: 'error' });
          return;
        }
        try {
          vm.runInContext(VIEW_CODE[src] || '', window, { filename: src });
        } catch (error) {
          window.__scriptErrors.push(error);
          // As a browser reports it: to the window, and the script still loads.
          window.dispatchEvent({ type: 'error', target: window, error, message: String(error), filename: ORIGIN + src });
        }
        node.dispatchEvent({ type: 'load' });
      });
    }
    if (node.tagName === 'LINK' && node.getAttribute('rel') === 'stylesheet') {
      setImmediate(() => node.dispatchEvent({ type: 'load' }));
    }
  };
  document.createElement = (tag) => {
    const node = new FakeNode(document, tag);
    if (tag === 'template') node._content = new FakeNode(document, null);
    return node;
  };
  // A template's markup is its content.
  const createElement = document.createElement;
  document.createElement = (tag) => {
    const node = createElement(tag);
    if (tag === 'template') {
      Object.defineProperty(node, 'innerHTML', {
        set(html) { node._content = new FakeNode(document, null); parseInto(node._content, String(html)); },
        get() { return ''; },
      });
    }
    return node;
  };
  document.createTextNode = (text) => { const node = new FakeNode(document, 'span'); node.text = text; return node; };
  document.getElementById = (id) => document.root.walk().find((node) => node.id === id) || null;
  document.querySelector = (selector) => document.root.querySelector(selector);
  document.querySelectorAll = (selector) => document.root.querySelectorAll(selector);
  document.body.innerHTML =
    '<nav id="app-rail"><a href="/app/home/" data-app-name="home">home</a><a href="/app/memories/" data-app-name="memories">memories</a>' +
    '<a href="/app/body/" data-app-name="body">body</a><a href="/app/activities/" data-app-name="activities">activities</a><a href="/app/map/" data-app-name="map">map</a><a href="/app/more/" data-app-name="more">more</a><a href="/app/entities/" data-app-name="entities">entities</a><a href="/app/speakers/" data-app-name="speakers">speakers</a><a href="/app/sources/" data-app-name="sources">sources</a><a href="/app/network/" data-app-name="network">network</a><a href="/app/agents/" data-app-name="agents">agents</a><a href="/app/support/" data-app-name="support">support</a><a href="/app/settings/" data-app-name="settings">settings</a><a href="/app/health/" data-app-name="health">health</a><a href="/app/search/" data-app-name="search">search</a>' +
    '<div id="status-instrument"></div></nav><nav id="app-dock"><a href="/app/body/" data-app-name="body">body</a><a href="/app/activities/" data-app-name="activities">activities</a><a href="/app/map/" data-app-name="map">map</a><a href="/app/more/" data-app-name="more">more</a><a href="/app/home/" data-app-name="home">home</a></nav>' +
    '<div class="visually-hidden" data-notice="standing"><p class="move-notice-text" role="status"></p></div>' +
    '<div id="view-announcer" role="status" aria-live="polite"></div>' +
    '<div id="view-return"></div>' +
    '<main id="main-content" tabindex="-1"><div class="surface-state surface-state--loading" role="status" aria-busy="true"></div></main>';
  if (transitions) {
    document.startViewTransition = (update) => {
      record.transitions += 1;
      const done = Promise.resolve().then(update);
      return { updateCallbackDone: done, ready: done, finished: done, skipTransition() {} };
    };
  }

  const history = makeHistory(window, location, record, from);
  if (from) location.set(history.entries[history.index()].url);
  else history.pushState(null, '', pathname);
  // The event client: listeners and connection handlers, counted.
  const eventListeners = new Map();
  const connectionHandlers = new Set();
  let connected = false;
  let built = false;
  let lost = false;
  const linkHandlers = new Set();
  const appEvents = {
    buildChanged: () => built,
    linkLost: () => lost,
    onLink(fn) {
      linkHandlers.add(fn);
      return () => linkHandlers.delete(fn);
    },
    verify: () => Promise.resolve(!lost),
    openStream: () => page.stream,
    // Whether the journal answers right now. An unanswered question makes the
    // loss known, as websocket.js does.
    checkLink() {
      page.linkChecks += 1;
      if (page.silent) page.setLinkLost(true);
      return Promise.resolve(!lost);
    },
    heartbeatLate: () => page.late,
    want(cancel, options = {}) {
      const entry = { cancel, stopped: !!options.stopped, onReturn: options.onReturn };
      page.wanted.add(entry);
      return () => page.wanted.delete(entry);
    },
    listen(tract, fn) {
      const list = eventListeners.get(tract) || new Set();
      list.add(fn);
      eventListeners.set(tract, list);
      return () => list.delete(fn);
    },
    onConnectionState(fn) {
      connectionHandlers.add(fn);
      fn({ connected });
      return () => connectionHandlers.delete(fn);
    },
  };
  const observers = new Set();
  class FakeObserver {
    constructor() { observers.add(this); }
    observe() {}
    disconnect() { observers.delete(this); }
  }
  // The page's size observers: a test grows the page by calling them.
  const resizers = new Set();
  class FakeResizeObserver {
    constructor(fn) { this.fn = fn; }
    observe() { resizers.add(this); }
    unobserve() { resizers.delete(this); }
    disconnect() { resizers.delete(this); }
  }
  const sessionStorage = {
    getItem: (key) => (storage.has(key) ? storage.get(key) : null),
    setItem: (key, value) => { writes.push(key); storage.set(key, String(value)); },
    removeItem: (key) => storage.delete(key),
  };
  session.forEach(([key, value]) => sessionStorage.setItem(key, value));
  Object.assign(window, {
    window, document, location, history, appEvents, FakeObserver, sessionStorage, ResizeObserver: FakeResizeObserver,
    localStorage: { getItem: () => null, setItem: (key) => writes.push('local:' + key), removeItem() {} },
    fetch: server.fetch,
    setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout,
    setInterval: clock.setInterval, clearInterval: clock.clearInterval,
    scrollY: 0,
    scrollTo(_x, y) { window.scrollY = y; },
    matchMedia: () => ({ matches: false, addEventListener() {} }),
    performance: { mark() {}, getEntriesByType: () => [{ type: from ? 'reload' : 'navigate' }] },
    console: { log() {}, debug() {}, info() {}, warn() {}, error: (...args) => window.__consoleErrors.push(args.map(String).join(' ')) },
    AbortController, AbortSignal, DOMException, Headers, Response, ReadableStream, TextDecoder, TextEncoder, URL, URLSearchParams,
    Promise, JSON, Map, Set, WeakMap, Error, TypeError, Math, Number, String, Object, Array, Date, structuredClone,
    CustomEvent: class { constructor(type, init) { this.type = type; this.detail = init?.detail; } },
    Event: class { constructor(type) { this.type = type; } },
    KeyboardEvent: class { constructor(type, init) { Object.assign(this, { type }, init); } },
    __views: {
      home: { mounts: 0, disposes: 0, draws: [], throwAfterAdding: false },
      memories: { mounts: 0, disposes: 0, updates: [], draws: [], pops: 0 },
      more: { mounts: 0, disposes: 0 },
      body: { mounts: 0, disposes: 0, updates: [], draws: [] },
      activities: { mounts: 0, disposes: 0, updates: [], draws: [], pops: 0 },
      map: { mounts: 0, disposes: 0, cleanups: 0, updates: [], draws: [], pages: [] },
      search: { mounts: 0, disposes: 0, draws: [], own: [], pops: 0, held: 0 },
      entities: { mounts: 0, disposes: 0, shown: [], own: [], pops: 0, addresses: [] },
      speakers: { mounts: 0, disposes: 0, modes: [], updates: [] },
      sources: { mounts: 0, disposes: 0 },
      support: { mounts: 0, disposes: 0 },
      network: { mounts: 0, disposes: 0, arrivals: [], pairStarts: 0 },
      agents: { mounts: 0, disposes: 0, opened: [] },
    },
    __scriptErrors: [],
    __consoleErrors: [],
    solShellData: {
      apps: ['home', 'memories', 'more', 'body', 'activities', 'map', 'search', 'entities', 'speakers', 'sources', 'support', 'network', 'agents', 'settings', 'health'].map((name) => ({
        name, label: name, workspace_url: `/app/${name}/workspace`,
      })),
    },
    SurfaceState: { error: () => '<div class="surface-state surface-state--error" role="alert"><button class="surface-state-retry">try again</button></div>' },
    SolWrites: { lock() { record.locks += 1; }, dropAll() { record.drops += 1; }, standing: () => null },
  });
  if (partsIn) startWithParts(window, partsIn);
  // An app around the page asks how its view stands (dashboard-lock.js).
  let describe = null;
  if (hosted) window.solDashboardHost = { onScreen: true, sending: () => 0, describeView(fn) { describe = fn; } };
  journalContext(window);
  for (const script of historyScripts()) vm.runInContext(script, window, { filename: 'shell.html' });
  vm.runInContext(headScript(), window, { filename: 'shell.html' });
  early.forEach((hash) => history.hash(hash));
  const scripts = ['journal_clock.js', 'date_format.js', 'continuity.js', 'api.js', 'store.js', 'moves.js', 'views.js', 'places.js', 'mount-workspace.js', 'router.js'];
  if (dialogs.length) {
    readyForDialogs(window, document);
    scripts.push(...dialogs);
    scripts.sort((a, b) => SHELL_ORDER.indexOf(a) - SHELL_ORDER.indexOf(b));
  }
  for (const name of scripts) {
    vm.runInContext(staticSource(name), window, { filename: name });
  }
  const view = (name) => window.SolViews.current()?.name === name;
  const page = {
    clock, server, window, document, history, record, writes, observers, location,
    resizers,
    // What the journal does when asked, and what the owner is waiting for.
    silent: false,
    late: false,
    linkChecks: 0,
    wanted: new Set(),
    notice: () => document.getElementById('move-notice'),
    // A link or a call that ends in a page load: held, asked about, then loaded.
    async loads(href, act = () => page.click(href)) {
      const before = record.assigned.length;
      const taken = act();
      assert.ok(taken === true || taken.defaultPrevented, `${href} is held until the journal answers`);
      assert.strictEqual(record.assigned.length, before);
      const asked = page.linkChecks;
      await clock.advance(50);
      assert.ok(page.linkChecks >= asked);
      assert.deepStrictEqual(Array.from(record.assigned).slice(before), [new URL(href, ORIGIN).pathname], `${href} is a page load`);
      assert.ok(record.hrefs.at(-1).endsWith(href));
    },
    pressNotice(label) {
      const button = document.getElementById('move-notice').querySelectorAll('button').find((node) => node.textContent === label);
      assert.ok(button, `the notice offers "${label}": ${document.getElementById('move-notice').textContent}`);
      button.click();
    },
    describeView: () => describe(),
    // The page's clock time, `ms` further on. Its timers run on `clock`.
    later(ms) {
      const at = window.Date;
      window.Date = class extends at { static now() { return at.now() + ms; } };
    },
    // The page grows as a view's later reads draw, and the browser's scroll
    // anchoring moves the scroll by as much.
    grow(by) {
      window.scrollY += by;
      [...resizers].forEach((observer) => observer.fn([]));
    },
    eventCount: () => [...eventListeners.values()].reduce((sum, set) => sum + set.size, 0),
    connectionCount: () => connectionHandlers.size,
    setConnected(next) {
      connected = next;
      connectionHandlers.forEach((fn) => fn({ connected }));
    },
    // The link lost, and back.
    setLinkLost(next) {
      lost = next;
      linkHandlers.forEach((fn) => fn(lost));
    },
    setBuildChanged(next) { built = next; },
    view,
    main: () => document.getElementById('main-content'),
    link: (href) => document.root.walk().find((node) => node.tagName === 'A' && node.getAttribute('href') === href),
    // A click the router doesn't take is a page load, as in a browser.
    click(href) {
      const event = page.link(href).click();
      if (!event.defaultPrevented) record.assigned.push(new URL(href, ORIGIN).pathname);
      return event;
    },
    // Answers every view read and fragment as a plain success.
    answerAll({ pulse = { n: 1 }, fragments = {} } = {}) {
      server.answers.set('/app/home/api/pulse', server.json(pulse));
      server.answers.set('/app/body/api/status', server.json({ coverage: { start: '20260102', end: '20260102' } }));
      server.answers.set('/app/entities/api/state', server.json({}));
      server.answers.set('/app/speakers/api/state', server.json({}));
      server.answers.set('/app/network/api/clients', server.json({ clients: [] }));
      server.answers.set('/app/settings/api/plaud', server.json({ connected: false, syncing: false }));
      server.answers.set('/app/settings/api/granola', server.json({ connected: false, syncing: false }));
      server.answers.set('/app/settings/api/garmin', server.json({ available: true, connected: false, syncing: false }));
      server.answers.set('/app/network/api/state', server.json({ posture: 'direct' }));
      server.answers.set('/app/agents/api/state', server.json({ connections: [] }));
      server.answers.set('/app/agents/api/memories', server.json({ agents: [] }));
      for (const [url, body] of Object.entries({ ...FRAGMENTS, ...fragments })) server.answers.set(url, server.html(body));
      server.answers.set('/api/shell', server.json({ app_names: [] }));
      server.answers.set('/api/streams/labels', server.json({}));
    },
    async boot(name = 'home') {
      const app = window.solShellData.apps.find((candidate) => candidate.name === name);
      try {
        await window.mountWorkspaceFragment(app.workspace_url, { appName: name });
      } finally {
        window.solRouter.start(name);
      }
      await flush();
    },
  };
  return page;
}

function viewTransitionStub(record) {
  return { skipTransition() { record.skipped += 1; } };
}

function dayAnswer(day, extra = {}) {
  return (call) => call.respond(200, JSON.stringify({ day, ...extra }), { 'content-type': 'application/json' });
}

function answerDays(page) {
  for (const day of ['20260101', '20260102', '20260103']) {
    page.server.answers.set(`/app/transcripts/api/day/${day}`, dayAnswer(day));
  }
}

function answerBody(page) {
  for (const day of ['20260102', '20260103']) {
    page.server.answers.set(`/app/body/api/day/${day}`, page.server.json({ day }));
  }
}

function answerActivities(page) {
  for (const day of ['20260102', '20260103']) {
    page.server.answers.set(`/app/activities/api/day/${day}/view`, page.server.json({ day }));
  }
}

function answerMap(page, end = '20261005') {
  page.server.answers.set('/app/map/api/index', page.server.json({
    coverage: { start: '20261001', end },
  }));
  for (const day of ['20261003', '20261005', end]) {
    page.server.answers.set(`/app/map/api/day/${day}`, page.server.json({ day }));
  }
  page.server.answers.set('/app/map/api/week/20261005', page.server.json({ day: '20261005' }));
  page.server.answers.set('/app/map/api/places', page.server.json({ places: [] }));
}

// What the page holds outside a view's own markup.
function footprint(page) {
  return {
    documentListeners: page.document.listenerCount(),
    windowListeners: page.window.listenerCount(),
    timers: page.clock.count(),
    events: page.eventCount(),
    connections: page.connectionCount(),
    observers: page.observers.size,
    bodyClass: page.document.body.getAttribute('class') || '',
    homeGlobal: typeof page.window.homeGlobal,
  };
}

let cases = 0;
const queue = [];
function asyncCase(name, fn, engine = engineNow) {
  queue.push(async () => {
    engineNow = engine;
    try {
      await fn();
      cases += 1;
    } catch (error) {
      error.message = name + ': ' + error.message;
      throw error;
    }
  });
}

// A case about the browser's own entries, in every engine.
function historyCase(name, fn) {
  Object.keys(ENGINES).forEach((engine) => asyncCase(`${name} (${engine})`, () => fn(engine), engine));
}

// ---- the contract

asyncCase('contract: dispose leaves no listener, timer, subscription, observer, global or body class behind', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  const before = footprint(page);
  await page.boot('home');
  const mounted = footprint(page);
  assert.ok(mounted.documentListeners > before.documentListeners && mounted.timers > before.timers, 'home added to the page');
  assert.strictEqual(mounted.bodyClass, 'home-open');
  page.window.SolViews.dispose();
  // The shell's own short waits (the still-working watch, the date code's
  // idle fetch) run out first.
  await page.clock.advance(15000);
  const after = footprint(page);
  // The router listens on the document and window for the page's life; it
  // started with home and doesn't grow. It has heard a back since it loaded.
  const router = { documentListeners: 6, windowListeners: 4, connections: 1 };
  assert.deepStrictEqual(after, {
    ...before,
    documentListeners: before.documentListeners + router.documentListeners,
    windowListeners: before.windowListeners + router.windowListeners,
    connections: before.connections + router.connections,
  });
  assert.strictEqual(page.window.__views.home.disposes, 1, 'the view\'s own dispose ran');
});

asyncCase('contract: a mount that throws part-way takes back what it added, and try again mounts it cleanly', async () => {
  const page = makePage();
  page.answerAll();
  page.window.__views.home.throwAfterAdding = true;
  const before = footprint(page);
  await page.boot('home').catch(() => {});
  await page.clock.advance(15000);
  const failed = footprint(page);
  const router = { documentListeners: 6, windowListeners: 4, connections: 1 };
  assert.deepStrictEqual(failed, {
    ...before,
    documentListeners: before.documentListeners + router.documentListeners,
    windowListeners: before.windowListeners + router.windowListeners,
    connections: before.connections + router.connections,
  }, 'nothing the failed mount added is left');
  assert.ok(page.main().querySelector('.surface-state-retry'), 'the view shows its error state');
  page.window.__views.home.throwAfterAdding = false;
  page.main().querySelector('.surface-state-retry').click();
  await page.clock.advance(100);
  assert.deepStrictEqual(page.record.reloads, [], 'no whole page load');
  assert.strictEqual(page.window.__views.home.mounts, 2);
  assert.ok(page.view('home'));
  assert.strictEqual(footprint(page).bodyClass, 'home-open');
});

asyncCase('contract: a memories day step is an update, not a remount', async () => {
  const page = makePage({ pathname: '/app/memories/20260101' });
  page.answerAll();
  answerDays(page);
  await page.boot('memories');
  assert.deepStrictEqual(page.window.__views.memories.draws, ['20260101']);
  assert.strictEqual(page.window.solRouter.navigate('/app/memories/20260102'), true);
  await page.clock.advance(400);
  const views = page.window.__views.memories;
  assert.strictEqual(views.mounts, 1, 'mounted once');
  assert.deepStrictEqual(views.updates, ['20260102']);
  assert.deepStrictEqual(views.draws, ['20260101', '20260102']);
  assert.strictEqual(page.location.pathname, '/app/memories/20260102');
  assert.strictEqual(page.server.of('/app/memories/workspace').length, 1, 'the fragment is not asked for again');
});

// ---- the router

asyncCase('router: a link between pilot views swaps <main> and keeps the rail, status mark and stream', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260102' }));
  await page.boot('home');
  const rail = page.document.getElementById('app-rail');
  const status = page.document.getElementById('status-instrument');
  const events = page.window.appEvents;
  const event = page.click('/app/memories/');
  assert.ok(event.defaultPrevented, 'the router took the click');
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.location.pathname, '/app/memories/20260102', 'the undated root takes its day');
  assert.ok(page.main().querySelector('.tr'), 'the new view is in <main>');
  assert.ok(!page.main().querySelector('.home'), 'the old one is gone');
  assert.strictEqual(page.document.getElementById('app-rail'), rail, 'the rail stays');
  assert.strictEqual(page.document.getElementById('status-instrument'), status, 'the status mark stays');
  assert.strictEqual(page.window.appEvents, events, 'the live stream stays');
  assert.strictEqual(page.connectionCount(), 1, 'the page keeps its own connection watch; home took its own with it');
  assert.deepStrictEqual(page.record.assigned, [], 'no page load');
  assert.deepStrictEqual(page.record.reloads, []);
});

asyncCase('router: a view that names what it shows keeps its title, and gives it up when it goes', async () => {
  const page = makePage({ pathname: '/app/memories/20260101' });
  page.answerAll();
  answerDays(page);
  await page.boot('memories');
  const plain = (view) => page.window.JournalI18n.render('journal.window.chrome.view.status.document.title', [['view', view], ['fallback_label', view]]);
  const goTo = async (path) => {
    page.window.solRouter.navigate(path);
    await page.clock.advance(400);
  };
  page.window.__views.home.title = 'notes.txt';
  await goTo('/app/home/');
  assert.ok(page.view('home'));
  assert.strictEqual(page.document.title, 'notes.txt', 'the title it set as it was drawn stays');
  await goTo('/app/more/');
  assert.ok(page.view('more'));
  assert.strictEqual(page.document.title, plain('more'), 'the next view has its own');
  page.window.__views.home.title = null;
  await goTo('/app/home/');
  assert.strictEqual(page.document.title, plain('home'));
});

asyncCase('router: to or from another view is a page load, health included', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  await page.loads('/app/settings/');
  await page.loads('/app/health/');
  assert.ok(page.view('home'), 'home stays mounted');

  const other = makePage({ pathname: '/app/settings/' });
  other.answerAll();
  await other.boot('settings');
  assert.strictEqual(other.window.solRouter.isActive(), false, 'a page opened on another view never turns the router on');
  await other.loads('/app/home/');
});

asyncCase('router: home, more and memories stay in the page, and settings does not', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  await page.boot('home');
  const rail = page.document.getElementById('app-rail');
  const status = page.document.getElementById('status-instrument');
  page.window.scrollY = 240;
  page.click('/app/more/');
  await page.clock.advance(400);
  assert.ok(page.view('more'));
  assert.strictEqual(page.window.__views.more.mounts, 1);
  assert.strictEqual(page.document.getElementById('app-rail'), rail, 'the rail stays');
  assert.strictEqual(page.document.getElementById('status-instrument'), status, 'the status mark stays');
  assert.strictEqual(page.window.scrollY, 0, 'a new view starts at the top');
  assert.strictEqual(page.document.activeElement, page.main(), 'more draws its own heading, so focus is on the workspace');
  assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'more');
  assert.deepStrictEqual(page.record.assigned, []);
  assert.deepStrictEqual(page.record.reloads, []);

  // more's own card, not the rail.
  page.main().querySelector('a[href="/app/memories/"]').click();
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.location.pathname, '/app/memories/20260101');
  assert.strictEqual(page.window.__views.more.disposes, 1);
  page.window.scrollY = 80;

  await page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('more'));
  assert.strictEqual(page.window.scrollY, 0, 'more is where it was left');
  await page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  assert.strictEqual(page.window.scrollY, 240, 'home is where it was left');
  await page.history.forward();
  await page.clock.advance(400);
  assert.ok(page.view('more'));
  await page.history.forward();
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.window.scrollY, 80);

  // The dock, still in this page.
  page.document.getElementById('app-dock').querySelector('a[href="/app/more/"]').click();
  await page.clock.advance(400);
  assert.ok(page.view('more'));
  page.document.getElementById('app-dock').querySelector('a[href="/app/home/"]').click();
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  assert.deepStrictEqual(page.record.assigned, []);

  await page.loads('/app/settings/');
  assert.ok(!page.view('settings'));

  const settings = makePage({ pathname: '/app/settings/' });
  settings.answerAll();
  await settings.boot('settings');
  assert.strictEqual(settings.window.solRouter.isActive(), false, 'a page opened on settings never turns the router on');
  await settings.loads('/app/more/');
});

asyncCase('router: leaving the page does not abort a view read', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  const hold = page.window.apiJson('/app/home/api/hold');
  let settled = false;
  hold.then(() => { settled = true; }, () => { settled = true; });
  await flush();
  const call = page.server.pending('/app/home/api/hold')[0];
  assert.ok(call, 'the read is in flight');
  page.window.dispatchEvent({ type: 'pagehide', persisted: true });
  await flush();
  assert.strictEqual(call.aborted, false, 'pagehide leaves a view read in flight');
  assert.strictEqual(settled, false);
  page.window.dispatchEvent({ type: 'pageshow', persisted: true });
  await flush();
  assert.strictEqual(call.aborted, false, 'a restored page still has its read');
  call.respond(200, JSON.stringify({ ok: true }), { 'content-type': 'application/json' });
  await flush();
  assert.strictEqual(settled, true, 'the read can still answer after the page returns');

  const again = makePage();
  again.answerAll();
  await again.boot('home');
  const reading = again.window.apiJson('/app/home/api/hold');
  let readSettled = false;
  reading.then(() => { readSettled = true; }, () => { readSettled = true; });
  await flush();
  const open = again.server.pending('/app/home/api/hold')[0];
  again.click('/app/settings/');
  await flush();
  assert.strictEqual(open.aborted, false, 'a full-load click leaves the read in flight');
  assert.strictEqual(readSettled, false);
  assert.deepStrictEqual(again.record.assigned, ['/app/settings/']);

  const stayed = makePage();
  stayed.answerAll();
  await stayed.boot('home');
  const same = stayed.window.apiJson('/app/home/api/hold');
  same.then(() => {}, () => {});
  await flush();
  const kept = stayed.server.pending('/app/home/api/hold')[0];
  const link = stayed.document.createElement('a');
  link.setAttribute('href', '/app/home/#section');
  stayed.document.body.appendChild(link);
  link.click();
  await flush();
  assert.strictEqual(kept.aborted, false, 'a same-path link keeps the view\'s reads');
  assert.deepStrictEqual(stayed.record.assigned, []);
});

asyncCase('router: a day step on another dated view stays a page load', async () => {
  const page = makePage({ pathname: '/app/settings/' });
  page.answerAll();
  await page.boot('settings');
  await page.loads('/app/settings/20260102', () => page.window.solRouter.navigate('/app/settings/20260102'));
  const pilot = makePage();
  pilot.answerAll();
  await pilot.boot('home');
  await pilot.loads('/app/settings/20260102', () => pilot.window.solRouter.navigate('/app/settings/20260102'));
});

asyncCase('router: body stays in the page with home, memories and more, and a day change is an update', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  answerBody(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260102' }));
  await page.boot('home');
  const rail = page.document.getElementById('app-rail');
  page.window.scrollY = 180;

  page.click('/app/body/');
  await page.clock.advance(400);
  assert.ok(page.view('body'));
  assert.strictEqual(page.location.pathname, '/app/body/');
  assert.strictEqual(page.document.getElementById('app-rail'), rail, 'the rail stays');
  assert.strictEqual(page.window.scrollY, 0, 'a new view starts at the top');
  assert.strictEqual(page.document.activeElement, page.main().querySelector('h1'), 'focus is on the heading body ships');
  assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'body');
  assert.strictEqual(page.window.__views.body.mounts, 1);
  assert.deepStrictEqual(page.window.__views.body.draws, ['overview']);
  assert.deepStrictEqual(page.record.assigned, []);
  assert.strictEqual(page.server.of('/app/body/workspace').length, 1, 'the fragment is fetched once');

  // A heatmap cell is a link in the overview. The day replaces it in place.
  page.click('/app/body/20260102');
  await page.clock.advance(400);
  const views = page.window.__views.body;
  assert.strictEqual(views.mounts, 1, 'overview to a day is not a remount');
  assert.deepStrictEqual(views.updates, ['20260102']);
  assert.deepStrictEqual(views.draws, ['overview', '20260102']);
  assert.strictEqual(page.location.pathname, '/app/body/20260102');
  assert.strictEqual(page.server.of('/app/body/workspace').length, 1, 'a day change does not fetch the fragment');

  // A day step keeps focus where it was and says nothing new.
  const step = page.link('/app/home/');
  step.focus();
  page.window.solRouter.navigate('/app/body/20260103');
  await page.clock.advance(400);
  assert.strictEqual(views.mounts, 1);
  assert.deepStrictEqual(views.updates, ['20260102', '20260103']);
  assert.deepStrictEqual(views.draws, ['overview', '20260102', '20260103']);
  assert.strictEqual(page.document.activeElement, step, 'a day step does not move focus');
  assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'body');

  // Back to the overview remounts, and stays in the page.
  page.click('/app/body/');
  await page.clock.advance(400);
  assert.strictEqual(views.mounts, 2, 'a day back to the overview mounts again');
  assert.ok(page.view('body'));
  assert.strictEqual(page.location.pathname, '/app/body/');
  assert.deepStrictEqual(page.record.assigned, []);

  page.click('/app/memories/');
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.location.pathname, '/app/memories/20260102');
  page.click('/app/body/');
  await page.clock.advance(400);
  assert.ok(page.view('body'));
  assert.strictEqual(page.location.pathname, '/app/body/');

  page.click('/app/more/');
  await page.clock.advance(400);
  assert.ok(page.view('more'));
  page.main().querySelector('a[href="/app/body/"]').click();
  await page.clock.advance(400);
  assert.ok(page.view('body'), 'more\'s card opens body in the page');
  assert.deepStrictEqual(page.record.assigned, []);

  page.document.getElementById('app-dock').querySelector('a[href="/app/home/"]').click();
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  page.document.getElementById('app-dock').querySelector('a[href="/app/body/"]').click();
  await page.clock.advance(400);
  assert.ok(page.view('body'), 'the dock opens body in the page');
  assert.deepStrictEqual(page.record.assigned, []);

  await page.loads('/app/settings/');
  assert.ok(!page.view('settings'));
  await page.loads('/app/health/', () => page.window.solRouter.navigate('/app/health/'));
});

asyncCase('router: back and forward restore body and where the page was', async () => {
  const page = makePage();
  page.answerAll();
  answerBody(page);
  await page.boot('home');
  page.window.scrollY = 220;
  page.click('/app/body/');
  await page.clock.advance(400);
  assert.ok(page.view('body'));
  assert.strictEqual(page.window.scrollY, 0);
  page.window.scrollY = 90;
  page.click('/app/body/20260102');
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/body/20260102');
  page.window.scrollY = 40;
  await page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/body/');
  assert.ok(page.view('body'));
  assert.strictEqual(page.window.scrollY, 90, 'the overview is where it was left');
  await page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  assert.strictEqual(page.window.scrollY, 220, 'home is where it was left');
  await page.history.forward();
  await page.clock.advance(400);
  assert.ok(page.view('body'));
  assert.strictEqual(page.location.pathname, '/app/body/');
  assert.strictEqual(page.window.scrollY, 90);
  await page.history.forward();
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/body/20260102');
  assert.strictEqual(page.window.scrollY, 40);
  assert.deepStrictEqual(page.record.assigned, []);
});

asyncCase('router: activities stays in the page with home, memories, more and body, and a day change is an update', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  answerBody(page);
  answerActivities(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260102' }));
  await page.boot('home');
  const rail = page.document.getElementById('app-rail');
  page.window.scrollY = 180;

  page.click('/app/activities/');
  await page.clock.advance(400);
  assert.ok(page.view('activities'));
  assert.strictEqual(page.location.pathname, '/app/activities/20260102', 'an undated address becomes the fixed day');
  assert.strictEqual(page.document.getElementById('app-rail'), rail, 'the rail stays');
  assert.strictEqual(page.window.scrollY, 0, 'a new view starts at the top');
  assert.strictEqual(page.document.activeElement, page.main().querySelector('h1'), 'focus is on the heading activities ships');
  assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'activities');
  assert.strictEqual(page.window.__views.activities.mounts, 1);
  assert.deepStrictEqual(page.window.__views.activities.draws, ['20260102']);
  assert.deepStrictEqual(page.record.assigned, []);
  assert.strictEqual(page.server.of('/app/activities/workspace').length, 1, 'the fragment is fetched once');

  // The day link is the other day. The undated address already became 20260102.
  page.click('/app/activities/20260103');
  await page.clock.advance(400);
  const views = page.window.__views.activities;
  assert.strictEqual(views.mounts, 1, 'a day change is not a remount');
  assert.deepStrictEqual(views.updates, ['20260103']);
  assert.deepStrictEqual(views.draws, ['20260102', '20260103']);
  assert.strictEqual(page.location.pathname, '/app/activities/20260103');
  assert.strictEqual(page.server.of('/app/activities/workspace').length, 1, 'a day change does not fetch the fragment');

  const step = page.link('/app/home/');
  step.focus();
  page.window.solRouter.navigate('/app/activities/20260102');
  await page.clock.advance(400);
  assert.strictEqual(views.mounts, 1);
  assert.deepStrictEqual(views.updates, ['20260103', '20260102']);
  assert.deepStrictEqual(views.draws, ['20260102', '20260103', '20260102']);
  assert.strictEqual(page.document.activeElement, step, 'a day step does not move focus');
  assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'activities');

  page.click('/app/activities/');
  await page.clock.advance(400);
  assert.strictEqual(views.mounts, 2, 'the undated address mounts again');
  assert.ok(page.view('activities'));
  assert.strictEqual(page.location.pathname, '/app/activities/20260102');
  assert.deepStrictEqual(page.record.assigned, []);

  page.click('/app/memories/');
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.location.pathname, '/app/memories/20260102');
  page.click('/app/activities/');
  await page.clock.advance(400);
  assert.ok(page.view('activities'));

  page.click('/app/more/');
  await page.clock.advance(400);
  assert.ok(page.view('more'));
  page.main().querySelector('a[href="/app/activities/"]').click();
  await page.clock.advance(400);
  assert.ok(page.view('activities'), 'more\'s card opens activities in the page');

  page.click('/app/home/');
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  page.click('/app/activities/');
  await page.clock.advance(400);
  assert.ok(page.view('activities'));

  page.click('/app/body/');
  await page.clock.advance(400);
  assert.ok(page.view('body'));
  page.click('/app/activities/');
  await page.clock.advance(400);
  assert.ok(page.view('activities'), 'body opens activities in the page');

  page.document.getElementById('app-dock').querySelector('a[href="/app/home/"]').click();
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  page.document.getElementById('app-dock').querySelector('a[href="/app/activities/"]').click();
  await page.clock.advance(400);
  assert.ok(page.view('activities'), 'the dock opens activities in the page');
  assert.deepStrictEqual(page.record.assigned, []);

  await page.loads('/app/settings/');
  assert.ok(!page.view('settings'));
  await page.loads('/app/health/', () => page.window.solRouter.navigate('/app/health/'));
});

asyncCase('router: back and forward restore activities and where the page was', async () => {
  const page = makePage();
  page.answerAll();
  answerActivities(page);
  await page.boot('home');
  page.window.scrollY = 220;
  page.click('/app/activities/');
  await page.clock.advance(400);
  assert.ok(page.view('activities'));
  assert.strictEqual(page.location.pathname, '/app/activities/20260102');
  assert.strictEqual(page.window.scrollY, 0);
  page.window.scrollY = 90;
  page.click('/app/activities/20260103');
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/activities/20260103');
  page.window.scrollY = 40;
  await page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/activities/20260102');
  assert.ok(page.view('activities'));
  assert.strictEqual(page.window.scrollY, 90, 'the day is where it was left');
  await page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  assert.strictEqual(page.window.scrollY, 220, 'home is where it was left');
  await page.history.forward();
  await page.clock.advance(400);
  assert.ok(page.view('activities'));
  assert.strictEqual(page.location.pathname, '/app/activities/20260102');
  assert.strictEqual(page.window.scrollY, 90);
  await page.history.forward();
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/activities/20260103');
  assert.strictEqual(page.window.scrollY, 40);
  assert.deepStrictEqual(page.record.assigned, []);
});

asyncCase('router: an undated activities arrival becomes that day, and an own entry stays the view\'s', async () => {
  const page = makePage();
  page.answerAll();
  answerActivities(page);
  await page.boot('home');
  page.click('/app/activities/');
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/activities/20260102');
  assert.strictEqual(page.window.solRouter.held().mountedPath, '/app/activities/20260102');
  const views = page.window.__views.activities;
  assert.strictEqual(views.mounts, 1);
  page.window.__openActivity();
  assert.strictEqual(page.location.hash, '#work/standup');
  assert.strictEqual(page.location.pathname, '/app/activities/20260102');
  await page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(views.mounts, 1, 'back from the view\'s own entry is not a new mount');
  assert.strictEqual(views.pops, 1, 'the view got its own entry');
  assert.strictEqual(page.location.pathname, '/app/activities/20260102');
  assert.strictEqual(page.location.hash, '');
  assert.ok(page.view('activities'));
  await page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  await page.history.forward();
  await page.clock.advance(400);
  assert.ok(page.view('activities'));
  assert.strictEqual(page.location.pathname, '/app/activities/20260102', 'forward lands on the dated address');
});

asyncCase('router: a view cannot write another view\'s address', async () => {
  const page = makePage();
  page.answerAll();
  answerActivities(page);
  await page.boot('home');
  page.click('/app/activities/');
  await page.clock.advance(400);
  const held = page.window.solRouter.held();
  assert.strictEqual(held.mountedPath, '/app/activities/20260102');
  const href = page.location.href;
  const length = page.history.length;
  page.window.solRouter.viewEntry('replace', '/app/home/');
  page.window.solRouter.viewEntry('push', '/app/memories/20260102');
  assert.strictEqual(page.window.solRouter.held().mountedPath, held.mountedPath);
  assert.strictEqual(page.window.solRouter.held().entryId, held.entryId);
  assert.strictEqual(page.location.href, href, 'a foreign address is not written');
  assert.strictEqual(page.history.length, length, 'a foreign push adds no entry');
  page.window.solRouter.viewEntry('replace', '/app/activities/20260103');
  assert.strictEqual(page.location.pathname, '/app/activities/20260103', 'the same view still replaces its own address');
  assert.strictEqual(page.window.solRouter.held().mountedPath, '/app/activities/20260103');
  assert.strictEqual(page.history.length, length, 'a replace does not add an entry');
});

asyncCase('router: a dock link with an activity open adds one entry, and back returns to it', async () => {
  const page = makePage();
  page.answerAll();
  answerActivities(page);
  await page.boot('home');
  page.click('/app/activities/');
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/activities/20260102');
  page.window.__openActivity();
  assert.strictEqual(page.location.hash, '#work/standup');
  assert.strictEqual(page.window.__activitySelected(), 'standup');
  const length = page.history.length;
  const event = page.document.getElementById('app-dock').querySelector('a[href="/app/more/"]').click();
  assert.ok(event.defaultPrevented, 'the router took the dock link');
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/more/');
  assert.strictEqual(page.history.length, length + 1, 'the dock tap adds the one entry the router wrote');
  await page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/activities/20260102');
  assert.strictEqual(page.location.hash, '#work/standup');
  assert.ok(page.view('activities'));
  assert.strictEqual(page.window.__activitySelected(), 'standup', 'back lands on the open activity');
});

asyncCase('router: map stays in the page with home, memories, more, body and activities, and a day change is an update', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  answerBody(page);
  answerActivities(page);
  answerMap(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260102' }));
  await page.boot('home');
  const rail = page.document.getElementById('app-rail');
  page.window.scrollY = 180;

  page.click('/app/map/');
  await page.clock.advance(400);
  assert.ok(page.view('map'));
  assert.strictEqual(page.location.pathname, '/app/map/20261005', 'an undated address becomes the index day');
  assert.strictEqual(page.document.getElementById('app-rail'), rail, 'the rail stays');
  assert.strictEqual(page.window.scrollY, 0, 'a new view starts at the top');
  assert.strictEqual(page.document.activeElement, page.main().querySelector('h1'), 'focus is on the heading the map ships');
  assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'map');
  assert.strictEqual(page.window.__views.map.mounts, 1);
  assert.deepStrictEqual(page.window.__views.map.draws, ['20261005']);
  assert.deepStrictEqual(page.record.assigned, []);
  assert.strictEqual(page.server.of('/app/map/workspace').length, 1, 'the fragment is fetched once');

  page.click('/app/map/20261003');
  await page.clock.advance(400);
  const views = page.window.__views.map;
  assert.strictEqual(views.mounts, 1, 'a day change is not a remount');
  assert.deepStrictEqual(views.updates, ['20261003']);
  assert.deepStrictEqual(views.draws, ['20261005', '20261003']);
  assert.strictEqual(page.location.pathname, '/app/map/20261003');
  assert.strictEqual(page.server.of('/app/map/workspace').length, 1, 'a day change does not fetch the fragment');

  const step = page.link('/app/home/');
  step.focus();
  page.window.solRouter.navigate('/app/map/20261005');
  await page.clock.advance(400);
  assert.strictEqual(views.mounts, 1);
  assert.deepStrictEqual(views.updates, ['20261003', '20261005']);
  assert.strictEqual(page.document.activeElement, step, 'a day step does not move focus');
  assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'map');

  page.click('/app/map/');
  await page.clock.advance(400);
  assert.strictEqual(views.mounts, 2, 'the undated address mounts again');
  assert.ok(page.view('map'));
  assert.strictEqual(page.location.pathname, '/app/map/20261005');
  assert.deepStrictEqual(page.record.assigned, []);

  for (const href of ['/app/memories/', '/app/more/', '/app/home/', '/app/body/', '/app/activities/']) {
    page.click(href);
    await page.clock.advance(400);
    assert.ok(!page.view('map'), href + ' opens in the page');
    assert.deepStrictEqual(page.record.assigned, []);
    page.click('/app/map/');
    await page.clock.advance(400);
    assert.ok(page.view('map'), 'the map opens from ' + href + ' in the page');
    assert.strictEqual(page.location.pathname, '/app/map/20261005');
    assert.deepStrictEqual(page.record.assigned, []);
  }

  page.click('/app/more/');
  await page.clock.advance(400);
  assert.ok(page.view('more'));
  page.main().querySelector('a[href="/app/map/"]').click();
  await page.clock.advance(400);
  assert.ok(page.view('map'), 'more\'s card opens the map in the page');

  page.document.getElementById('app-dock').querySelector('a[href="/app/home/"]').click();
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  page.document.getElementById('app-dock').querySelector('a[href="/app/map/"]').click();
  await page.clock.advance(400);
  assert.ok(page.view('map'), 'the dock opens the map in the page');
  assert.strictEqual(page.server.of('/app/map/workspace').length, 1, 'later visits keep the fragment');
  assert.deepStrictEqual(page.record.assigned, []);

  await page.loads('/app/settings/');
  assert.ok(!page.view('settings'));
  await page.loads('/app/health/', () => page.window.solRouter.navigate('/app/health/'));
});

asyncCase('router: back and forward restore the map and where the page was', async () => {
  const page = makePage();
  page.answerAll();
  answerMap(page);
  await page.boot('home');
  page.window.scrollY = 220;
  page.click('/app/map/');
  await page.clock.advance(400);
  assert.ok(page.view('map'));
  assert.strictEqual(page.location.pathname, '/app/map/20261005');
  assert.strictEqual(page.window.scrollY, 0);
  page.window.scrollY = 90;
  page.click('/app/map/20261003');
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/map/20261003');
  page.window.scrollY = 40;
  await page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/map/20261005');
  assert.ok(page.view('map'));
  assert.strictEqual(page.window.scrollY, 90, 'the day is where it was left');
  await page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  assert.strictEqual(page.window.scrollY, 220, 'home is where it was left');
  await page.history.forward();
  await page.clock.advance(400);
  assert.ok(page.view('map'));
  assert.strictEqual(page.location.pathname, '/app/map/20261005');
  assert.strictEqual(page.window.scrollY, 90);
  await page.history.forward();
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/map/20261003');
  assert.strictEqual(page.window.scrollY, 40);
  assert.deepStrictEqual(page.record.assigned, []);
});

asyncCase('router: an undated map arrival is the index day, and the map\'s other pages stay in the page', async () => {
  const page = makePage();
  page.answerAll();
  answerMap(page, '20261008');
  await page.boot('home');
  const before = page.history.length;
  page.click('/app/map/');
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/map/20261008', 'the day is the one the index names');
  assert.strictEqual(page.history.length, before + 1, 'finding the day replaces the address');
  assert.strictEqual(page.window.solRouter.held().mountedPath, '/app/map/20261008');
  const views = page.window.__views.map;
  assert.strictEqual(views.mounts, 1);
  assert.deepStrictEqual(views.draws, ['20261008']);
  assert.strictEqual(page.server.of('/app/map/workspace').length, 1);

  page.click('/app/map/week/20261005');
  await page.clock.advance(400);
  assert.strictEqual(views.mounts, 2, 'a week is another page of the map');
  assert.deepStrictEqual(views.updates, []);
  assert.strictEqual(page.location.pathname, '/app/map/week/20261005');
  assert.strictEqual(page.main().querySelector('#map-root').textContent, '/app/map/week/20261005');
  assert.strictEqual(page.server.of('/app/map/workspace').length, 1, 'the fragment stays');
  assert.deepStrictEqual(page.record.assigned, []);

  page.click('/app/map/20261003');
  await page.clock.advance(400);
  assert.strictEqual(views.mounts, 2, 'a day from a week is an update');
  assert.deepStrictEqual(views.updates, ['20261003']);
  assert.strictEqual(page.location.pathname, '/app/map/20261003');
  assert.strictEqual(page.main().querySelector('#map-root').textContent, '20261003');

  page.click('/app/map/month/202610');
  await page.clock.advance(400);
  assert.strictEqual(views.mounts, 3);
  assert.strictEqual(page.location.pathname, '/app/map/month/202610');

  page.click('/app/map/places');
  await page.clock.advance(400);
  assert.strictEqual(views.mounts, 4);
  assert.strictEqual(page.location.pathname, '/app/map/places');

  page.click('/app/map/place/0123456789ab');
  await page.clock.advance(400);
  assert.strictEqual(views.mounts, 5);
  assert.strictEqual(page.location.pathname, '/app/map/place/0123456789ab');

  page.click('/app/map/');
  await page.clock.advance(400);
  assert.strictEqual(views.mounts, 6, 'the undated address mounts again');
  assert.strictEqual(page.location.pathname, '/app/map/20261008');
  assert.deepStrictEqual(page.record.assigned, []);
});

function answerSearch(page) {
  page.server.answers.set('/app/search/api/search?q=alpha', page.server.json({ q: 'alpha' }));
  page.server.answers.set('/app/home/api/week/20260102', page.server.json({}));
}

asyncCase('router: search stays in the page with every contract view, and its own links are its entries', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  answerBody(page);
  answerActivities(page);
  answerMap(page);
  answerSearch(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260102' }));
  await page.boot('home');
  const views = page.window.__views.search;

  for (const name of ['home', 'memories', 'more', 'body', 'activities', 'map']) {
    page.click('/app/search/');
    await page.clock.advance(400);
    assert.ok(page.view('search'), `to search from ${name === 'home' ? 'home' : 'the last view'}`);
    assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'search');
    assert.strictEqual(page.document.activeElement, page.main().querySelector('h1'), 'focus is on the heading search ships');
    page.document.getElementById('app-rail').querySelector(`a[data-app-name="${name}"]`).click();
    await page.clock.advance(400);
    assert.ok(page.view(name), `search to ${name}`);
  }
  assert.deepStrictEqual(page.record.assigned, [], 'no page loads');
  assert.strictEqual(page.window.__searchRuns, 1, 'the inline script ran once');

  page.click('/app/search/');
  await page.clock.advance(400);
  const length = page.history.length;
  const mounts = views.mounts;
  const event = page.click('/app/search/?q=alpha');
  await page.clock.advance(400);
  assert.strictEqual(event.defaultPrevented, true, 'search takes its own link');
  assert.strictEqual(page.history.length, length + 1, 'one entry');
  assert.strictEqual(views.mounts, mounts, 'not a remount');
  assert.deepStrictEqual(views.own, ['?q=alpha']);
  assert.strictEqual(page.location.search, '?q=alpha');
  assert.deepStrictEqual(views.draws, ['alpha']);

  page.click('/app/search/?q=alpha&offset=20');
  assert.strictEqual(page.history.length, length + 2, 'a page of results is one entry');
  await page.clock.advance(400);
  page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(views.pops, 1, 'back between two searches is the view\'s');
  assert.strictEqual(views.mounts, mounts);

  // The rail's search on a results page: the view's empty search, not a move.
  page.click('/app/search/');
  await page.clock.advance(400);
  assert.strictEqual(page.location.href, ORIGIN + '/app/search/');
  assert.strictEqual(views.mounts, mounts, 'the empty search is the view\'s entry');
  assert.strictEqual(page.document.getElementById('search-root').textContent, 'empty');
  // The same address again is a fresh mount, as for every view.
  page.click('/app/search/');
  await page.clock.advance(400);
  assert.strictEqual(views.mounts, mounts + 1);

  page.click('/app/search/?q=alpha');
  await page.clock.advance(400);
  page.click('/app/map/20261003');
  await page.clock.advance(400);
  assert.ok(page.view('map'), 'a location result opens the map day in the page');
  page.history.back();
  await page.clock.advance(400);
  page.click('/app/home/week/20260102');
  await page.clock.advance(400);
  assert.ok(page.view('home'), 'a reflection result opens its week in the page');
  page.history.back();
  await page.clock.advance(400);
  page.click('/app/home/weeks/20261228');
  await page.clock.advance(400);
  assert.ok(page.view('home'), 'a calendar link opens Home in the page');
  assert.strictEqual(page.location.pathname, '/app/home/weeks/20261228');
  page.history.back();
  await page.clock.advance(400);
  assert.deepStrictEqual(page.record.assigned, []);
  page.click('/app/entities/#ada');
  await page.clock.advance(400);
  assert.deepStrictEqual(page.record.assigned, [], 'an entity hit opens in the page');
  assert.deepStrictEqual(page.window.__views.entities.shown, ['ada'], 'its entity');
  assert.deepStrictEqual(page.window.__scriptErrors, []);
});

asyncCase('router: a result\'s memories segment, then back, draws the answer search held, with its scroll', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  answerSearch(page);
  await page.boot('home');
  const views = page.window.__views.search;
  page.click('/app/search/');
  await page.clock.advance(400);
  page.click('/app/search/?q=alpha');
  await page.clock.advance(400);
  assert.strictEqual(page.server.of('/app/search/api/search?q=alpha').length, 1);
  page.window.scrollY = 300;

  page.click('/app/memories/20260102?stream=ja1r#090000_300');
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.location.pathname + page.location.search + page.location.hash, '/app/memories/20260102?stream=ja1r#090000_300',
    'the segment address reaches memories whole');
  assert.deepStrictEqual(page.record.assigned, []);

  page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('search'));
  assert.strictEqual(views.mounts, 2, 'search is mounted again');
  assert.strictEqual(page.window.__searchRuns, 1, 'from the script that ran once, so its held answers are still there');
  assert.strictEqual(views.held, 1, 'the held answer is drawn');
  assert.strictEqual(page.server.of('/app/search/api/search?q=alpha').length, 1, 'no search read on back');
  assert.strictEqual(page.document.getElementById('search-root').textContent, 'alpha');
  assert.strictEqual(page.window.scrollY, 300, 'and the scroll comes back');

  // Forward again, then a forward arrival at the same address: a new entry, which reads.
  page.history.forward();
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  page.window.solRouter.navigate('/app/search/?q=alpha');
  await page.clock.advance(400);
  assert.strictEqual(page.server.of('/app/search/api/search?q=alpha').length, 2, 'a forward arrival reads');
  assert.deepStrictEqual(page.window.__scriptErrors, []);
});

asyncCase('router: a mount still waiting publishes nothing, is released once, and does not write over the page opened', async () => {
  const page = makePage();
  page.answerAll();
  answerMap(page);
  let release = null;
  page.window.__views.map.wait = new Promise((resolve) => { release = resolve; });
  await page.boot('home');
  const published = [];
  page.document.addEventListener('workspace:mounted', (event) => {
    published.push(event.detail && event.detail.appName);
  });
  page.click('/app/map/');
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/map/');
  assert.strictEqual(page.window.__views.map.mounts, 1);
  page.click('/app/home/');
  await page.clock.advance(400);
  release();
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  assert.strictEqual(page.location.pathname, '/app/home/', 'the index day is not written over home');
  assert.deepStrictEqual(page.record.assigned, []);
  assert.deepStrictEqual(published, ['home'], 'a map the owner already left is not announced');
  const left = page.window.__views.map;
  assert.strictEqual(left.cleanups, 1, 'the mount still waiting was released once');
  assert.strictEqual(left.disposes, 0, 'its dispose does not run again after the owner has left');
});

asyncCase('router: back and forward between pilot entries restore view and scroll', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  await page.boot('home');
  page.window.scrollY = 300;
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  page.click('/app/memories/');
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.window.scrollY, 0, 'a new view starts at the top');
  page.window.scrollY = 120;
  await page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  assert.strictEqual(page.window.scrollY, 300, 'home is where it was left');
  await page.history.forward();
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.window.scrollY, 120);
  assert.deepStrictEqual(page.record.assigned, []);
});

asyncCase('router: back across a segment entry and a day update lands each step, then home', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  await page.boot('home');
  page.click('/app/memories/');
  await page.clock.advance(400);
  const views = page.window.__views.memories;
  assert.strictEqual(page.location.pathname, '/app/memories/20260101');
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(400);
  page.window.__openSegment('120000_300');
  assert.strictEqual(page.location.search + page.location.hash, '?stream=a#120000_300/transcript');
  // back: the segment entry is the view's own; memories restores it.
  await page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/memories/20260102');
  assert.strictEqual(views.pops, 1, 'the view got its own entry');
  assert.strictEqual(views.mounts, 1, 'no remount for a segment entry');
  // back: day A, another path, the router's: an update.
  await page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/memories/20260101');
  assert.deepStrictEqual(views.updates, ['20260102', '20260101']);
  assert.strictEqual(views.mounts, 1);
  // back: home.
  await page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('home'), 'back from memories reaches home');
  assert.strictEqual(page.window.__views.home.mounts, 2);
  // back once more leaves the page for the entry before it.
  await page.history.back();
  assert.deepStrictEqual(page.record.left, ['http://elsewhere.test/'], 'the browser takes the entry before the page');
  assert.deepStrictEqual(page.record.assigned, []);
});

asyncCase('router: a page that learned a new build loads the destination as a new page', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  page.setBuildChanged(true);
  await page.loads('/app/memories/');
  assert.ok(page.view('home'), 'no new code mounted into this page');
  assert.ok(page.writes.includes('solstone.serverBuildReloadAt'));
  // A view this page's code doesn't know is a page load too.
  const unknown = makePage();
  unknown.answerAll();
  await unknown.boot('home');
  unknown.window.solShellData.apps = unknown.window.solShellData.apps.filter((app) => app.name !== 'memories');
  await unknown.loads('/app/memories/');
});

asyncCase('router: a page that learned a new build loads another day of its view as a new page too', async () => {
  const dated = async () => {
    const page = makePage({ pathname: '/app/memories/20260101' });
    page.answerAll();
    answerDays(page);
    await page.boot('memories');
    return page;
  };
  for (const [open, next] of [[dated, '/app/memories/20260102'], [stagedPage, '/app/body/20260103']]) {
    const page = await open();
    const here = page.location.pathname;
    page.setBuildChanged(true);
    const draft = typeInto(page, 'half a thought');
    const asked = answering(page, null, true);
    page.window.solRouter.navigate(next);
    await page.clock.advance(1000);
    assert.strictEqual(asked.length, 1, next);
    assert.deepStrictEqual([page.location.pathname, page.record.assigned, draft.isConnected], [here, [], true], `${next}: a no keeps the day`);
    page.window.solRouter.navigate(next);
    await page.clock.advance(1000);
    assert.deepStrictEqual(page.record.assigned, [next], 'a yes loads it, once');
    assert.strictEqual(page.server.calls.filter((call) => call.url.includes(`/api/day/${next.slice(-8)}`)).length, 0, 'and this page never asks for its data');
  }
});

asyncCase('router: a fragment naming code from another build loads the whole page, never runs it here', async () => {
  const page = makePage();
  page.answerAll();
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  page.server.answers.set('/app/memories/workspace', page.server.html('<div class="tr"><h2>day</h2></div><script src="/app/memories/static/0123456789abcdef/memories.js"></script>'));
  await page.boot('home');
  page.click('/app/memories/');
  await page.clock.advance(400);
  assert.deepStrictEqual(page.record.assigned, ['/app/memories/20260101'], 'one whole page load of the destination');
  assert.ok(page.view('home'), 'and home is on the page until then');
  assert.strictEqual(page.window.__views.memories.mounts, 0, 'the other build\'s code never ran');
  assert.ok(page.writes.includes('solstone.serverBuildReloadAt'));
});

// ---- a view's messages, with the parts the shell serves

// A page in German with Today open. Transcripts draws one of its own messages.
async function openInGerman(heading = messageOf('de', 'memories').id) {
  const page = makePage({ partsIn: 'de' });
  page.answerAll();
  answerDays(page);
  serveParts(page, 'de');
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  page.server.answers.set('/app/memories/workspace', page.server.html(
    `<div class="tr"><h2>{{${heading}}}</h2><p data-day-heading></p><div id="tr-root"></div></div><script src="/t/transcripts.js"></script>`));
  await page.boot('home');
  return page;
}
const partsAsked = (page) => page.server.calls.filter((call) => call.url.includes('/messages/')).map((call) => call.url);
const headingOf = (page) => page.main().querySelector('h2')?.textContent;
// The view that was open stays, with a line over it that the new one didn't open.
const failedOver = (page) => {
  assert.ok(page.view('home'), 'Today is still there');
  assert.strictEqual(page.window.__views.home.disposes, 0);
  assert.strictEqual(page.window.location.pathname, '/app/home/');
  assert.strictEqual(page.notice()?.getAttribute('data-kind'), 'failed');
};
const pressRetry = async (page) => {
  failedOver(page);
  page.notice().walk().find((node) => node.tagName === 'BUTTON').click();
  await page.clock.advance(10000);
};
const stayed = (page) => {
  assert.deepStrictEqual(page.record.reloads, [], 'the page never reloaded');
  assert.deepStrictEqual(page.record.assigned, [], 'the page never left');
  assert.ok(!page.writes.some((key) => key.startsWith('solstone.')), 'nothing was kept for a later page');
};

asyncCase('messages: a move loads the view\'s own parts, once', async () => {
  const page = await openInGerman();
  const { text } = messageOf('de', 'memories');
  assert.deepStrictEqual(partsAsked(page), [], 'Today asks for none');
  for (const href of ['/app/memories/', '/app/home/', '/app/memories/']) {
    page.click(href);
    await page.clock.advance(1000);
  }
  assert.strictEqual(headingOf(page), text);
  assert.deepStrictEqual(partsAsked(page).sort(), [partAddress('de', 'memories'), partAddress('en-US', 'memories')]);
  stayed(page);
});

for (const [name, answer] of [
  ['can\'t be reached', (call) => call.failTransport()],
  ['is behind a gateway that fails', (call) => call.respond(503)],
  ['is gone', (call) => call.respond(404)],
  ['fails', (call) => call.respond(500)],
  ['is refused by the phone app\'s proxy', (call) => call.respond(403, '', { 'X-SPL-Loopback-Refused': '1' })],
]) {
  asyncCase(`messages: a part that ${name}: the open view and what is typed in it stay, and try again opens the new one in the same page`, async () => {
    const page = await openInGerman();
    const draft = typeInto(page, 'half a thought');
    const asked = answering(page);
    const kept = () => {
      stayed(page);
      assert.ok(page.main().children.includes(draft) && draft.value === 'half a thought');
      assert.strictEqual(page.window.__views.memories.mounts, 0, 'nothing was drawn without its text');
    };
    page.server.answers.set(partAddress('de', 'memories'), answer);
    page.click('/app/memories/');
    await page.clock.advance(10000);
    kept();
    await pressRetry(page);
    kept();
    // The same build has it again.
    servePart(page, 'de', 'memories');
    await pressRetry(page);
    assert.strictEqual(headingOf(page), messageOf('de', 'memories').text);
    assert.strictEqual(page.window.__views.memories.mounts, 1);
    assert.deepStrictEqual(asked, [], 'a move inside the page asks nothing');
    stayed(page);
  });
}

asyncCase('messages: a part that is gone with its build: once the stream names the new build, what is typed is asked about before a page load', async () => {
  const page = await openInGerman();
  const draft = typeInto(page, 'half a thought');
  const asked = answering(page, false, true);
  page.server.answers.set(partAddress('de', 'memories'), (call) => call.respond(404));
  page.click('/app/memories/');
  await page.clock.advance(10000);
  assert.strictEqual(asked.length, 0, 'a missing file alone says nothing of another build');
  page.setBuildChanged(true);
  await pressRetry(page);
  assert.strictEqual(asked.length, 1);
  stayed(page);
  assert.ok(page.main().children.includes(draft) && draft.value === 'half a thought');
  page.click('/app/memories/');
  await page.clock.advance(10000);
  assert.strictEqual(asked.length, 2);
  assert.strictEqual(page.record.assigned.length, 1);
  assert.ok(page.record.assigned[0].startsWith('/app/memories/'));
  assert.strictEqual(page.window.__views.memories.mounts, 0);
});

for (const status of [401, 403]) {
  asyncCase(`messages: a ${status} from the journal leaves for the front door, and isn't taken for a refusal by the phone app`, async () => {
    const page = await openInGerman();
    page.server.answers.set(partAddress('de', 'memories'), (call) => call.respond(status));
    page.click('/app/memories/');
    await page.clock.advance(10000);
    assert.deepStrictEqual(page.record.assigned, ['/']);
    assert.deepStrictEqual(page.record.reloads, []);
    assert.strictEqual(page.record.drops, 1, 'and what is known of changes goes with the access');
    const asked = partsAsked(page).length;
    await page.clock.advance(60000);
    assert.strictEqual(partsAsked(page).length, asked, 'nothing is asked for again');
    assert.strictEqual(partsAsked(page).filter((url) => url === partAddress('de', 'memories')).length, 1);
  });
}

asyncCase('messages: a missing message loads nothing by itself; try again asks for every part and says when one is out of reach', async () => {
  const other = messageOf('de', 'settings');
  const page = await openInGerman(other.id);
  page.click('/app/memories/');
  await page.clock.advance(20000);
  const own = [partAddress('de', 'memories'), partAddress('en-US', 'memories')];
  assert.deepStrictEqual(partsAsked(page).sort(), own, 'only the view\'s own parts were asked for');
  stayed(page);
  // The part that has it can't be reached: that is a failure, not another build.
  page.server.answers.set(partAddress('de', 'settings'), (call) => call.failTransport());
  await pressRetry(page);
  await pressRetry(page);
  assert.strictEqual(page.window.__views.memories.mounts, 0);
  stayed(page);
  servePart(page, 'de', 'settings');
  await pressRetry(page);
  assert.strictEqual(headingOf(page), other.text);
  stayed(page);
});

asyncCase('messages: a message missing as a view\'s own script runs: try again runs that script again, with every part', async () => {
  const other = messageOf('de', 'settings');
  const page = await openInGerman();
  page.window.__labelId = other.id;
  page.server.answers.set('/app/memories/workspace', page.server.html(
    '<div class="tr"><p data-day-heading></p><div id="tr-root"></div></div><script src="/t/labels.js"></script><script src="/t/transcripts.js"></script>'));
  page.click('/app/memories/');
  await page.clock.advance(10000);
  assert.strictEqual(page.window.__views.memories.mounts, 0, 'the view waits for its labels');
  assert.strictEqual(page.window.__labelRuns, undefined);
  assert.strictEqual(partsAsked(page).length, 2, 'only the view\'s own parts were asked for');
  await pressRetry(page);
  assert.strictEqual(page.window.__labels, other.text);
  assert.strictEqual(page.window.__views.memories.mounts, 1);
  // The script is kept from here on, as any view's is.
  page.click('/app/home/');
  await page.clock.advance(1000);
  page.click('/app/memories/');
  await page.clock.advance(1000);
  assert.strictEqual(page.window.__views.memories.mounts, 2);
  assert.strictEqual(page.window.__labelRuns, 1);
  stayed(page);
});

asyncCase('messages: a message missing as an inline script runs: try again runs that script again too', async () => {
  const other = messageOf('de', 'settings');
  const page = await openInGerman();
  page.window.__labelId = other.id;
  page.server.answers.set('/app/memories/workspace', page.server.html(
    `<div class="tr"><p data-day-heading></p><div id="tr-root"></div></div><script>${VIEW_CODE['/t/labels.js']}</script><script src="/t/transcripts.js"></script>`));
  page.click('/app/memories/');
  await page.clock.advance(10000);
  assert.strictEqual(page.window.__views.memories.mounts, 0, 'the view waits for its labels');
  await pressRetry(page);
  assert.strictEqual(page.window.__labels, other.text);
  assert.strictEqual(page.window.__labelRuns, 1);
  assert.strictEqual(page.window.__views.memories.mounts, 1);
  stayed(page);
});

asyncCase('messages: a message no part has never reloads the page, however often it is tried', async () => {
  const page = await openInGerman('journal.window.memories.only.in.a.newer.build');
  page.click('/app/memories/');
  await page.clock.advance(10000);
  await pressRetry(page);
  const asked = partsAsked(page).length;
  for (let i = 0; i < 3; i += 1) await pressRetry(page);
  assert.strictEqual(partsAsked(page).length, asked, 'what is loaded is never asked for again');
  stayed(page);
});

asyncCase('messages: getting a view ready leaves the open view and its draft alone when it fails', async () => {
  const page = await openInGerman();
  const field = page.document.createElement('textarea');
  field.value = 'half a thought';
  page.main().appendChild(field);
  const open = page.window.SolViews.current();
  // The view's own half-minute timer ends during the test.
  const held = () => ({ ...footprint(page), timers: null });
  const before = held();
  const html = `<h2>{{${messageOf('de', 'memories').id}}}</h2>`;
  for (const [answer, reason] of [
    [(call) => call.failTransport(), 'unreachable'], [(call) => call.respond(404), 'stale'],
    [(call) => call.respond(403), 'denied'], [(call) => call.respond(403, '', { 'X-SPL-Loopback-Refused': '1' }), 'refused'],
  ]) {
    page.server.answers.set(partAddress('de', 'memories'), answer);
    const failed = page.window.prepareWorkspace('memories', html).then(() => null, (error) => error);
    await page.clock.advance(10000);
    assert.strictEqual((await failed)?.reason, reason);
  }
  servePart(page, 'de', 'memories');
  assert.strictEqual(await page.window.prepareWorkspace('memories', html), `<h2>${messageOf('de', 'memories').text}</h2>`);
  assert.strictEqual(page.window.SolViews.current(), open);
  assert.strictEqual(page.window.__views.home.disposes, 0);
  assert.ok(page.main().children.includes(field) && field.value === 'half a thought');
  assert.deepStrictEqual(held(), before);
  stayed(page);
});

asyncCase('messages: a page with no view on it yet reloads once for another build or a refusal, then says so', async () => {
  for (const answer of [
    (call) => call.respond(404),
    (call) => call.respond(403, '', { 'X-SPL-Loopback-Refused': '1' }),
  ]) {
    const page = makePage({ partsIn: 'de', pathname: '/app/memories/20260101' });
    page.answerAll();
    answerDays(page);
    serveParts(page, 'de');
    page.server.answers.set(partAddress('de', 'memories'), answer);
    await page.boot('memories');
    assert.deepStrictEqual(page.record.reloads, ['/app/memories/20260101']);
    // The page that loads next meets the same answer.
    await page.window.mountWorkspaceFragment('/app/memories/workspace', { appName: 'memories' }).catch(() => {});
    await flush();
    assert.strictEqual(page.record.reloads.length, 1);
    assert.ok(page.main().querySelector('.surface-state-retry'));
  }
});

// With such an app a refusal is a lost link: a load would be refused as well.
asyncCase('a view or its text refused by the proxy of an app that restores access never reloads the page', async () => {
  const refuse = (call) => call.respond(403, '', { 'X-SPL-Loopback-Refused': '1' });
  for (const [name, path] of [['text', partAddress('de', 'memories')], ['view', '/app/memories/workspace']]) {
    const page = await openInGerman();
    const draft = typeInto(page, 'half a thought');
    page.window.solDashboardHost = { onScreen: true, preparing: false, restoresAccess: true, sending: () => 0, restoreAccess: async () => false, describeView() {} };
    page.server.answers.set(path, refuse);
    page.click('/app/memories/');
    await page.clock.advance(10000);
    assert.ok(page.server.of(path).length > 0, `${name}: it was asked for`);
    assert.deepStrictEqual(page.record.reloads, [], name);
    assert.ok(page.main().children.includes(draft) && draft.value === 'half a thought', name);
    stayed(page);
    if (name === 'text') {
      const failed = page.window.prepareWorkspace('memories', `<h2>{{${messageOf('de', 'memories').id}}}</h2>`).then(() => null, (error) => error);
      await page.clock.advance(10000);
      assert.strictEqual((await failed)?.reason, 'unreachable');
    }
  }
});

// A field of the view on the page, as the view drew it, and what the owner types
// into it.
function fieldOn(page, props = {}) {
  const field = page.document.createElement(props.type === 'textarea' ? 'textarea' : 'input');
  Object.assign(field, { type: 'text', defaultValue: '', value: '' }, props);
  page.main().appendChild(field);
  return field;
}

function typeInto(page, text, field = fieldOn(page, { type: 'textarea' })) {
  page.document.dispatchEvent({ type: 'focusin', target: field });
  page.document.dispatchEvent({ type: 'beforeinput', target: field });
  field.value = text;
  page.document.dispatchEvent({ type: 'input', target: field });
  return field;
}

function answering(page, ...answers) {
  const asked = [];
  page.window.SolQuestion = {
    ask: async (question) => {
      asked.push({ ...question, at: page.location.pathname });
      return answers.shift();
    }
  };
  return asked;
}

asyncCase('move: a view whose code doesn\'t load leaves the page and what is typed on it, and try again opens it here', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  const draft = typeInto(page, 'half a thought');
  const asked = answering(page);
  const home = page.main().children[0];
  page.record.goneScripts.add('/b/body.js');
  page.click('/app/body/');
  await page.clock.advance(1000);
  for (let again = 0; again < 2; again += 1) {
    assert.strictEqual(page.notice().getAttribute('data-kind'), 'failed');
    assert.ok(page.main().children[0] === home && draft.isConnected, 'home is the same page');
    assert.deepStrictEqual([draft.value, page.location.pathname], ['half a thought', '/app/home/']);
    if (!again) {
      page.pressNotice('try again');
      await page.clock.advance(1000);
    }
  }
  assert.deepStrictEqual([page.record.assigned, page.record.reloads, asked], [[], [], []]);
  // The same build serves it after all.
  page.record.goneScripts.delete('/b/body.js');
  page.pressNotice('try again');
  await page.clock.advance(1000);
  assert.ok(page.view('body'));
  assert.deepStrictEqual([page.notice(), page.record.assigned, page.record.reloads, asked], [null, [], [], []]);
});

// A file under this build's own name that the journal doesn't have.
const GONE = '/app/body/static/0123456789abcdef/body.js';
function bodyCodeGone(page) {
  page.window.__SOL_ENTRY_TABLE__.views.body.scripts = [{ src: GONE }];
  page.server.answers.set('/app/body/workspace', page.server.html(`<div class="bd"></div><script src="${GONE}"></script>`));
  page.record.goneScripts.add(GONE);
  page.server.answers.set(GONE, (call) => call.respond(404));
}

asyncCase('move: a file the journal says is gone never reloads a page in use, whoever hears of it', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  bodyCodeGone(page);
  const draft = typeInto(page, 'half a thought');
  page.click('/app/body/');
  await page.clock.advance(1000);
  assert.strictEqual(page.notice().getAttribute('data-kind'), 'failed');
  // Code and styles that open late under the view, too.
  for (const [tag, name] of [['script', 'src'], ['link', 'href']]) {
    const late = page.document.createElement(tag);
    late.setAttribute(name, GONE);
    late[name] = GONE;
    page.window.dispatchEvent({ type: 'error', target: late });
  }
  await page.clock.advance(1000);
  assert.deepStrictEqual([page.record.reloads, page.record.assigned], [[], []]);
  assert.ok(draft.isConnected && draft.value === 'half a thought');

  // Nor one where a view was only drawn.
  const drawn = makePage();
  drawn.answerAll();
  await drawn.boot('home');
  bodyCodeGone(drawn);
  drawn.click('/app/body/');
  await drawn.clock.advance(1000);
  assert.deepStrictEqual([drawn.record.reloads, drawn.record.assigned], [[], []]);
  assert.ok(drawn.view('home'));

  // With nothing drawn and nothing typed, the page loads again, once. A word
  // typed while the journal is asked stops that.
  for (const typed of [false, true]) {
    const first = makePage({ pathname: '/app/body/' });
    // The page has asked for its first view already, so this answers that.
    bodyCodeGone(first);
    first.answerAll();
    bodyCodeGone(first);
    first.server.answers.set(GONE, null);
    await first.boot('body').catch(() => {});
    await first.clock.advance(1000);
    if (typed) typeInto(first, 'half a');
    first.server.pending(GONE).forEach((call) => call.respond(404));
    await first.clock.advance(1000);
    assert.strictEqual(first.record.reloads.length, typed ? 0 : 1, `typed ${typed}`);
  }
});

asyncCase('move: another build asks before it takes what is typed here, and only a yes loads the page', async () => {
  const known = {
    'the stream says so': (page) => page.setBuildChanged(true),
    'the view\'s markup says so': (page) => {
      page.server.answers.set('/app/body/workspace', page.server.html('<div class="bd"></div><script src="/app/body/static/0123456789abcdef/body.js"></script>'));
    },
    'this page doesn\'t know the view': (page) => {
      page.window.solShellData.apps = page.window.solShellData.apps.filter((app) => app.name !== 'body');
    }
  };
  for (const [how, change] of Object.entries(known)) {
    const page = makePage();
    page.answerAll();
    await page.boot('home');
    change(page);
    const draft = typeInto(page, 'half a thought');
    const asked = answering(page, null, true);
    page.click('/app/body/');
    await page.clock.advance(1000);
    assert.strictEqual(asked.length, 1, how);
    assert.ok(page.view('home') && draft.isConnected && draft.value === 'half a thought', `${how}: a no keeps the page`);
    assert.deepStrictEqual([page.location.pathname, page.notice(), page.record.assigned], ['/app/home/', null, []], how);
    page.click('/app/body/');
    await page.clock.advance(1000);
    assert.strictEqual(asked.length, 2, how);
    assert.strictEqual(page.record.assigned.length, 1, `${how}: a yes loads it, once`);
  }
});

asyncCase('move: what would be lost is read from the fields as the page is about to go', async () => {
  const box = (page, checked) => {
    const field = fieldOn(page, { type: 'checkbox', value: 'on', checked: false });
    for (const next of checked) {
      field.checked = next;
      page.document.dispatchEvent({ type: 'input', target: field });
    }
  };
  const held = {
    'a saved name the owner cleared': [true, (page) => typeInto(page, '', fieldOn(page, { value: 'Ada' }))],
    'a draft the view put back, with nothing typed since': [true, (page) => fieldOn(page, { type: 'search', value: 'half a' })],
    'a box ticked without focus': [true, (page) => box(page, [true])],
    'a box ticked and unticked': [false, (page) => box(page, [true, false])],
    'nothing': [false, () => {}],
    'an untouched field': [false, (page) => fieldOn(page, { defaultValue: 'as it came', value: 'as it came' })],
    'typed and cleared': [false, (page) => typeInto(page, '', typeInto(page, 'half a'))],
    'typed, then the view drew itself again': [false, (page) => typeInto(page, 'half a').remove()]
  };
  for (const [what, [asks, hold]] of Object.entries(held)) {
    const page = makePage();
    page.answerAll();
    await page.boot('home');
    hold(page);
    const asked = answering(page, null);
    page.setBuildChanged(true);
    page.click('/app/body/');
    await page.clock.advance(1000);
    assert.deepStrictEqual([asked.length, page.record.assigned.length], asks ? [1, 0] : [0, 1], what);
  }
});

asyncCase('history: a view that is gone writes no address', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  const { ctx } = page.window.SolViews.current();
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(1000);
  page.window.solRouter.navigate('/app/home/');
  await page.clock.advance(1000);
  assert.ok(page.view('home'));
  const { length } = page.history;
  ctx.history.replace('/app/home/?a=1');
  ctx.history.push('/app/home/?a=2');
  assert.strictEqual(page.history.length, length);
  assert.strictEqual(page.location.search, '');
});

asyncCase('move: a search is a draft only while the page\'s address doesn\'t carry it', async () => {
  const search = (page, words) => typeInto(page, words, fieldOn(page, { type: 'search', defaultValue: 'old', value: 'old' }));
  const at = (page, address) => page.window.SolViews.current().ctx.history.replace(address);
  const held = {
    'sent, so the address has it': [false, (page) => { search(page, 'half a thought '); at(page, '/app/home/?view=list&q=half+a+thought'); }],
    'cleared': [false, (page) => { search(page, ''); at(page, '/app/home/'); }],
    'put back from the address by the view': [false, (page) => { at(page, '/app/home/?q=glow'); fieldOn(page, { type: 'search', value: 'glow' }); }],
    'typed on after it was sent': [true, (page) => { search(page, 'half a thought'); at(page, '/app/home/?q=half+a'); }],
    'the same words in a field that isn\'t a search': [true, (page) => { typeInto(page, 'glow'); at(page, '/app/home/?q=glow'); }]
  };
  for (const [what, [asks, hold]] of Object.entries(held)) {
    const page = makePage();
    page.answerAll();
    await page.boot('home');
    hold(page);
    const asked = answering(page, null);
    page.setBuildChanged(true);
    page.click('/app/body/');
    await page.clock.advance(1000);
    assert.deepStrictEqual([asked.length, page.record.assigned.length], asks ? [1, 0] : [0, 1], what);
  }
});

asyncCase('move: on a back, the address that counts is the one the page is drawn at', async () => {
  // The browser has gone to the other entry by the time this is asked.
  for (const [drawnAt, goesTo, asks] of [['/app/body/?q=glow', '/app/home/', 0], ['/app/body/', '/app/home/?q=glow', 1]]) {
    const page = makePage();
    page.answerAll();
    await page.boot('home');
    page.window.SolViews.current().ctx.history.replace(goesTo);
    page.click('/app/body/');
    await page.clock.advance(1000);
    page.window.SolViews.current().ctx.history.replace(drawnAt);
    fieldOn(page, { type: 'search', value: 'glow' });
    const asked = answering(page, null);
    page.setBuildChanged(true);
    page.history.back();
    await page.clock.advance(1000);
    assert.deepStrictEqual([asked.length, page.record.reloads.length], [asks, 1 - asks], drawnAt);
  }
});

asyncCase('move: words typed while the page waits for the journal, or after a yes, are asked about', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  page.setBuildChanged(true);
  const asked = answering(page, true, true);
  // Nothing is typed when the owner presses, and the journal has stopped
  // answering without the page knowing.
  page.silent = true;
  page.click('/app/body/');
  await page.clock.advance(1000);
  const draft = typeInto(page, 'half a');
  assert.deepStrictEqual([asked.length, page.record.assigned], [0, []]);
  // Back, and lost again once the owner has said yes.
  page.window.SolQuestion.ask = ((ask) => (question) => {
    if (!asked.length) {
      page.setLinkLost(true);
      page.silent = true;
    }
    return ask(question);
  })(page.window.SolQuestion.ask);
  page.silent = false;
  page.setLinkLost(false);
  await page.clock.advance(1000);
  assert.deepStrictEqual([asked.length, page.record.assigned], [1, []], 'asked before it goes');
  typeInto(page, 'half a thought', draft);
  page.silent = false;
  page.setLinkLost(false);
  await page.clock.advance(1000);
  assert.strictEqual(asked.length, 2, 'the first yes was for fewer words');
  assert.strictEqual(page.record.assigned.length, 1);
});

asyncCase('move: a back to another build\'s view asks once this page\'s address is back, so no step closes the question', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  page.click('/app/body/');
  await page.clock.advance(1000);
  assert.ok(page.view('body'));
  typeInto(page, 'half a thought');
  // A browser takes a step in its history a moment later, and the question
  // closes on any step (question.js).
  const { go } = page.history;
  page.history.go = (delta) => { page.window.setTimeout(() => go(delta), 20); };
  const asked = [];
  page.window.SolQuestion = {
    ask: () => {
      asked.push(page.location.pathname);
      page.window.addEventListener('popstate', () => asked.push('closed'), { once: true });
      return Promise.resolve(null);
    }
  };
  page.setBuildChanged(true);
  page.history.back();
  await page.clock.advance(3000);
  assert.deepStrictEqual(asked, ['/app/body/']);
  assert.ok(page.view('body'));
  assert.deepStrictEqual([page.location.pathname, page.record.assigned], ['/app/body/', []]);
});

asyncCase('router: a quick second move ends the first one\'s reads, and the second view adopts its own', async () => {
  const page = makePage();
  page.answerAll();
  page.server.answers.delete('/app/home/api/pulse');
  const firstPulse = () => page.server.of('/app/home/api/pulse');
  // The first pulse answers at once; later ones wait for the test.
  page.server.answers.set('/app/home/api/pulse', (call) => { if (firstPulse().length === 1) page.server.json({ n: 1 })(call); });
  await page.boot('home');
  page.click('/app/memories/');
  await flush();
  const dayRead = () => page.server.of('/app/transcripts/api/day/20260101');
  page.click('/app/home/');
  await flush();
  const transcriptsEarly = page.server.calls.filter((call) => call.url.startsWith('/app/transcripts/api/'));
  assert.ok(transcriptsEarly.length > 0, 'the first move started its reads');
  assert.ok(transcriptsEarly.every((call) => call.aborted), 'the first move\'s reads were aborted');
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  assert.strictEqual(page.window.__views.memories.mounts, 0, 'memories never mounted');
  const pulses = page.server.pending('/app/home/api/pulse');
  assert.strictEqual(pulses.length, 1, 'one pulse read for the second move');
  pulses[0].respond(200, JSON.stringify({ n: 2 }), { 'content-type': 'application/json' });
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  assert.deepStrictEqual(page.window.__views.home.draws, [{ n: 1 }, { n: 2 }]);
  assert.strictEqual(page.server.of('/app/home/api/pulse').length, 2, 'home adopted the read its move started');
  assert.strictEqual(dayRead().length <= 1, true);
});

// ---- speakers: two modes in one view, and a day step in the day

asyncCase('speakers: to and from every other contract view in the page; its arrival focus is its title', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  answerBody(page);
  answerActivities(page);
  answerMap(page);
  answerSearch(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  await page.boot('home');
  const others = ['/app/home/', '/app/memories/', '/app/more/', '/app/body/', '/app/activities/', '/app/map/', '/app/search/', '/app/entities/'];
  for (const href of others) {
    page.click('/app/speakers/');
    await page.clock.advance(400);
    assert.ok(page.view('speakers'), `speakers in the page (before ${href})`);
    assert.strictEqual(page.document.activeElement, page.main().querySelector('h1'));
    assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'speakers');
    page.click(href);
    await page.clock.advance(400);
    const name = href.split('/')[2];
    assert.ok(page.view(name), `${name} in the page`);
  }
  assert.deepStrictEqual(page.record.assigned, [], 'no page load either way');
  assert.strictEqual(page.window.__views.speakers.mounts, others.length);
  assert.strictEqual(page.window.__views.speakers.disposes, others.length);
  assert.deepStrictEqual(page.window.__scriptErrors, []);
});

asyncCase('speakers: the overview to a day and back are moves in the page; a day step is the day\'s update; back and forward land on each', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  page.click('/app/speakers/');
  await page.clock.advance(400);
  page.click('/app/speakers/20260102');
  await page.clock.advance(400);
  const views = page.window.__views.speakers;
  assert.deepStrictEqual(views.modes, ['overview', 'day 20260102'], 'the day is mounted in its mode');
  assert.strictEqual(page.document.activeElement, page.main().querySelector('h1'), 'a day arrival focuses it too');
  page.click('/app/speakers/20260103');
  await page.clock.advance(400);
  assert.deepStrictEqual(views.updates, ['20260103'], 'a day step is an update');
  assert.strictEqual(views.mounts, 2, 'not a mount');
  page.click('/app/speakers/#spkNewVoicesSection');
  await page.clock.advance(400);
  assert.strictEqual(views.modes[2], 'overview#spkNewVoicesSection', 'the overview mounts with the hash its link carries');
  assert.strictEqual(page.location.pathname + page.location.hash, '/app/speakers/#spkNewVoicesSection');
  page.click('/app/speakers/20260102#owner-teach');
  await page.clock.advance(400);
  assert.strictEqual(views.modes[3], 'day 20260102#owner-teach', 'the day mounts with owner teach\'s hash');
  page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(views.modes[4], 'overview#spkNewVoicesSection', 'back to the overview remounts it');
  page.history.back();
  await page.clock.advance(400);
  assert.deepStrictEqual(views.updates, ['20260103'], 'a mode change is never an update');
  assert.strictEqual(views.modes[5], 'day 20260103', 'back to the stepped day');
  page.history.back();
  await page.clock.advance(400);
  assert.deepStrictEqual(views.updates, ['20260103', '20260102'], 'back across a step is an update');
  page.history.forward();
  await page.clock.advance(400);
  assert.deepStrictEqual(views.updates, ['20260103', '20260102', '20260103']);
  assert.deepStrictEqual(page.record.assigned, [], 'no page load');
  assert.deepStrictEqual(page.window.__scriptErrors, []);
});

asyncCase('speakers: a back to the overview holds where it was left while the overview draws, until the owner moves it', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  page.click('/app/speakers/');
  await page.clock.advance(400);
  // The window's owner-input listeners with no hold, to compare after one.
  const inputListeners = () => ['wheel', 'touchstart', 'pointerdown', 'keydown'].map((type) => page.window.listenerCount(type)).join(',');
  const noHold = inputListeners();
  page.window.scrollY = 686;
  page.click('/app/speakers/20260102#owner-teach');
  await page.clock.advance(400);
  assert.ok(page.window.scrollY === 0, 'owner teach opens at the top');
  page.history.back();
  await page.clock.advance(400);
  assert.ok(page.window.scrollY === 686, `the overview is where it was left, not ${page.window.scrollY}`);
  page.grow(530);
  assert.ok(page.window.scrollY === 686, `a later draw doesn't carry it on: ${page.window.scrollY}`);
  page.window.dispatchEvent({ type: 'wheel' });
  assert.ok(page.resizers.size === 0, 'the owner scrolling ends the hold');
  assert.ok(inputListeners() === noHold, `and takes back its listeners: ${inputListeners()}, not ${noHold}`);
  page.grow(100);
  assert.ok(page.window.scrollY === 786, 'after that the page is the owner\'s');

  page.history.forward();
  await page.clock.advance(400);
  page.history.back();
  await page.clock.advance(400);
  assert.ok(page.resizers.size === 1, 'a back holds again');
  await page.clock.advance(10000);
  assert.ok(page.resizers.size === 0, 'the hold ends on its own');
  assert.ok(inputListeners() === noHold, `and takes back its listeners: ${inputListeners()}, not ${noHold}`);
  page.history.forward();
  await page.clock.advance(400);
  page.history.back();
  await page.clock.advance(400);
  page.click('/app/home/');
  assert.ok(page.resizers.size === 0, 'the next move ends the hold');
  assert.ok(inputListeners() === noHold, `and takes back its listeners: ${inputListeners()}, not ${noHold}`);
  await page.clock.advance(400);
  assert.deepStrictEqual(page.record.assigned, [], 'no page load');
  assert.deepStrictEqual(page.window.__scriptErrors, []);
});

// ---- entities: a view whose list is its query and whose entity is its hash

asyncCase('entities: to and from every other contract view in the page, its arrival focus on the workspace', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  answerBody(page);
  answerActivities(page);
  answerMap(page);
  answerSearch(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  await page.boot('home');
  const others = ['/app/home/', '/app/memories/', '/app/more/', '/app/body/', '/app/activities/', '/app/map/', '/app/search/'];
  for (const href of others) {
    page.click('/app/entities/');
    await page.clock.advance(400);
    assert.ok(page.view('entities'), `entities in the page (before ${href})`);
    assert.strictEqual(page.document.activeElement, page.main(), 'the hidden empty-state heading is passed over');
    assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'entities');
    page.click(href);
    await page.clock.advance(400);
    const name = href.split('/')[2];
    assert.ok(page.view(name), `${name} in the page`);
  }
  assert.deepStrictEqual(page.record.assigned, [], 'no page load either way');
  assert.strictEqual(page.window.__views.entities.mounts, others.length);
  assert.strictEqual(page.window.__views.entities.disposes, others.length);
  assert.deepStrictEqual(page.window.__scriptErrors, []);
});

asyncCase('entities: home\'s links without the slash open the entity or the list at the journal\'s address', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  page.server.answers.set('/app/home/workspace', page.server.html('<div class="home"><h2>your day</h2><div id="home-root"></div><a href="/app/entities#ada">ada</a><a href="/app/entities">all connections</a></div><script src="/h/home.js"></script>'));
  await page.boot('memories');
  page.click('/app/home/');
  await page.clock.advance(400);
  page.click('/app/entities#ada');
  await page.clock.advance(400);
  assert.ok(page.view('entities'), 'in the page');
  assert.strictEqual(page.location.pathname + page.location.hash, '/app/entities/#ada', 'the address a full load lands on');
  assert.deepStrictEqual(page.window.__views.entities.shown, ['ada'], 'the entity\'s page');
  assert.strictEqual(page.window.solRouter.held().mountedPath, '/app/entities/', 'the router follows the address');
  // The view's own entry on that address stays the view's.
  page.click('/app/entities/?folder=hidden');
  await page.clock.advance(100);
  assert.deepStrictEqual(page.window.__views.entities.own, ['?folder=hidden']);
  assert.strictEqual(page.window.__views.entities.mounts, 1, 'not a fresh mount');
  page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(page.window.__views.entities.pops, 1, 'back to the entity is the view\'s');
  page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('home'), 'and back again leaves for home');
  page.click('/app/entities');
  await page.clock.advance(400);
  assert.strictEqual(page.location.href, `${ORIGIN}/app/entities/`, 'the list, at the journal\'s address');
  assert.deepStrictEqual(page.window.__views.entities.shown.at(-1), 'list');
  assert.deepStrictEqual(page.record.assigned, []);
});

asyncCase('entities: a link to the list on an entity is the view\'s own entry, and the rail\'s entities stays there; the same address is a fresh mount', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  page.click('/app/entities/');
  await page.clock.advance(400);
  page.click('/app/entities/#ada');
  await page.clock.advance(100);
  const length = page.history.entries.length;
  assert.ok(page.link('/app/entities/').click().defaultPrevented, 'the rail\'s is not a page load');
  await page.clock.advance(100);
  assert.deepStrictEqual([page.history.entries.length, page.location.hash], [length, '#ada'], 'and stays');
  const event = ownLink(page, '/app/entities/');
  await page.clock.advance(100);
  assert.ok(event.defaultPrevented, 'not a page load');
  assert.strictEqual(page.history.entries.length, length + 1, 'one entry');
  assert.deepStrictEqual(page.window.__views.entities.own, ['#ada', ''], 'the view\'s own entry, back to its list');
  assert.strictEqual(page.window.__views.entities.mounts, 1);
  page.click('/app/entities/');
  await page.clock.advance(400);
  assert.strictEqual(page.window.__views.entities.mounts, 2, 'the same address again is the router\'s fresh mount');
  assert.deepStrictEqual(page.record.assigned, []);
});

// ---- the store

asyncCase('store: one read in flight per key; a refresh asks of its own', async () => {
  const page = makePage({ pathname: '/app/entities/' });
  const abort = page.window.SolStore.createAbort();
  const scope = page.window.SolStore.scope(abort.signal);
  page.window.apiJson = (url, opts) => page.window.fetch(url, opts).then((r) => r.json());
  const a = scope.read('/app/x/api/state');
  const b = scope.read('/app/x/api/state');
  await flush();
  assert.strictEqual(a, b);
  assert.strictEqual(page.server.of('/app/x/api/state').length, 1);
  scope.read('/app/x/api/state', { fresh: true });
  await flush();
  assert.strictEqual(page.server.of('/app/x/api/state').length, 2);
});

asyncCase('store: an ended mount\'s reads are aborted and never answer', async () => {
  const page = makePage({ pathname: '/app/entities/' });
  const abort = page.window.SolStore.createAbort();
  const scope = page.window.SolStore.scope(abort.signal);
  page.window.apiJson = (url, opts) => page.window.fetch(url, opts).then((r) => r.json(), (e) => { throw e; });
  let answered = false;
  scope.read('/app/x/api/state').then(() => { answered = true; }, () => { answered = true; });
  await flush();
  abort.abort();
  page.server.of('/app/x/api/state')[0].respond(200, '{}', { 'content-type': 'application/json' });
  await flush();
  assert.strictEqual(page.server.of('/app/x/api/state')[0].aborted, true);
  assert.strictEqual(answered, false, 'never drawn, never an error');
  scope.read('/app/x/api/state');
  await flush();
  assert.strictEqual(page.server.of('/app/x/api/state').length, 1, 'nothing more is asked after the end');
});

asyncCase('store: two reads cut off by an ended mount are different promises, and the store exports no shared one', async () => {
  const page = makePage({ pathname: '/app/entities/' });
  const abort = page.window.SolStore.createAbort();
  const scope = page.window.SolStore.scope(abort.signal);
  abort.abort();
  const first = scope.read('/app/x/api/one');
  const second = scope.read('/app/x/api/two');
  let settled = 0;
  first.then(() => { settled += 1; }, () => { settled += 1; });
  second.then(() => { settled += 1; }, () => { settled += 1; });
  await flush();
  assert.notStrictEqual(first, second);
  assert.strictEqual(settled, 0, 'neither answers');
  assert.strictEqual(page.server.of('/app/x/api/one').length, 0, 'nothing is asked');
  assert.strictEqual(page.server.of('/app/x/api/two').length, 0, 'nothing is asked');
  const shared = Object.values(page.window.SolStore).filter((value) => value && typeof value.then === 'function');
  assert.deepStrictEqual(shared, []);
  assert.strictEqual(page.window.SolStore.NEVER, undefined);
  assert.strictEqual(typeof page.window.SolStore.never, 'function');
  const made = page.window.SolStore.never();
  assert.notStrictEqual(made, page.window.SolStore.never());
  let madeSettled = false;
  made.then(() => { madeSettled = true; }, () => { madeSettled = true; });
  await flush();
  assert.strictEqual(madeSettled, false);
});

asyncCase('store: moving between views writes nothing to web storage', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  await page.boot('home');
  const opened = [...page.writes];
  assert.deepStrictEqual(opened, ['solstone:stay'], 'opening the page only names the tab\'s stay');
  for (let i = 0; i < 3; i += 1) {
    page.click('/app/memories/');
    await page.clock.advance(400);
    page.window.solRouter.navigate('/app/memories/20260102');
    await page.clock.advance(400);
    page.click('/app/home/');
    await page.clock.advance(400);
  }
  assert.deepStrictEqual(page.writes, opened);
});

asyncCase('store: a view whose first read failed reads again on the stream\'s connect, once per connect', async () => {
  const page = makePage({ pathname: '/app/memories/20260101' });
  page.answerAll();
  let down = true;
  page.server.answers.set('/app/transcripts/api/day/20260101', (call) => (down ? call.respond(500, '{}', { 'content-type': 'application/json' }) : dayAnswer('20260101')(call)));
  await page.boot('memories');
  await page.clock.advance(5000);
  assert.strictEqual(page.window.SolViews.current().state, 'error');
  const reads = () => page.server.of('/app/transcripts/api/day/20260101').length;
  const first = reads();
  page.setConnected(true);
  await page.clock.advance(5000);
  assert.strictEqual(reads(), first + 1, 'one read on the connect');
  assert.strictEqual(page.window.SolViews.current().state, 'error', 'still down');
  page.setConnected(true);
  await page.clock.advance(5000);
  assert.strictEqual(reads(), first + 1, 'the same connect never reads twice');
  down = false;
  page.setConnected(false);
  page.setConnected(true);
  await page.clock.advance(5000);
  assert.strictEqual(reads(), first + 2, 'the next connect reads again');
  assert.strictEqual(page.window.SolViews.current().state, 'content');
  assert.deepStrictEqual(page.window.__views.memories.draws, ['20260101']);
  // A day step whose read fails leaves the day that is there, and a connect
  // has nothing to put right.
  page.server.answers.set('/app/transcripts/api/day/20260102', (call) => call.respond(500, '{}', { 'content-type': 'application/json' }));
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(5000);
  assert.strictEqual(page.window.SolViews.current().state, 'content');
  assert.strictEqual(page.location.pathname, '/app/memories/20260101');
  assert.strictEqual(page.notice().getAttribute('data-kind'), 'failed');
  const stepped = page.server.of('/app/transcripts/api/day/20260102').length;
  page.server.answers.set('/app/transcripts/api/day/20260102', dayAnswer('20260102'));
  page.setConnected(false);
  page.setConnected(true);
  await page.clock.advance(5000);
  assert.strictEqual(page.server.of('/app/transcripts/api/day/20260102').length, stepped);
  page.pressNotice('try again');
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/memories/20260102');
  assert.strictEqual(page.window.__views.memories.draws.at(-1), '20260102');
  assert.strictEqual(page.notice(), null);
});

asyncCase('return: a view hears one return, and stops hearing when it goes', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  await page.boot('home');
  await page.clock.advance(1000);
  const { ctx } = page.window.SolViews.current();
  let heard = 0;
  ctx.onReturn(() => { heard += 1; });
  page.setLinkLost(true);
  page.setLinkLost(false);
  await page.clock.advance(100);
  assert.strictEqual(heard, 1);
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(1000);
  page.setLinkLost(true);
  page.setLinkLost(false);
  await page.clock.advance(100);
  assert.strictEqual(heard, 1);
});

asyncCase('return: a view that failed is mounted again once, and one that recovered is left alone', async () => {
  const page = makePage({ pathname: '/app/memories/20260101' });
  page.answerAll();
  let down = true;
  page.server.answers.set('/app/transcripts/api/day/20260101', (call) => (down ? call.respond(500, '{}', { 'content-type': 'application/json' }) : dayAnswer('20260101')(call)));
  await page.boot('memories');
  await page.clock.advance(5000);
  const views = page.window.__views.memories;
  assert.strictEqual(page.window.SolViews.current().state, 'error');
  let heard = 0;
  page.window.SolViews.current().ctx.onReturn(() => { heard += 1; });
  // The stream and the page's return both tell of the same link.
  page.setLinkLost(true);
  page.setConnected(false);
  page.setConnected(true);
  page.setLinkLost(false);
  await page.clock.advance(5000);
  assert.strictEqual(views.mounts, 2, 'mounted again, once');
  assert.strictEqual(heard, 0, 'a view that is being mounted again reads nothing itself');
  // It draws what it was asked for by itself, so nothing mounts it again.
  assert.strictEqual(page.window.SolViews.current().state, 'error');
  page.window.SolViews.current().ctx.ready('content');
  down = false;
  page.setConnected(false);
  page.setConnected(true);
  await page.clock.advance(5000);
  assert.strictEqual(views.mounts, 2, 'what it shows stays');
});

// ---- what a screen reader hears

asyncCase('accessibility: focus moves to the new view\'s heading and the view is announced by name', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  await page.boot('home');
  page.click('/app/memories/');
  await page.clock.advance(400);
  const heading = page.main().querySelector('h2');
  assert.strictEqual(page.document.activeElement, heading, 'focus is on the heading');
  assert.strictEqual(heading.getAttribute('tabindex'), '-1');
  assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'memories');
  // A day step keeps focus where it was.
  const step = page.link('/app/home/');
  step.focus();
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(400);
  assert.strictEqual(page.document.activeElement, step);
});

asyncCase('accessibility: a view with no heading drawn yet takes focus on the workspace itself', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  page.server.answers.set('/app/home/workspace', page.server.html('<div class="home"><div id="home-root"></div></div><script src="/h/home.js"></script>'));
  await page.boot('memories');
  page.main().removeAttribute('tabindex');
  page.click('/app/home/');
  await page.clock.advance(400);
  assert.strictEqual(page.document.activeElement, page.main(), 'focus is on the workspace');
  assert.strictEqual(page.main().getAttribute('tabindex'), '-1', 'the workspace can take focus');
  assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'home');
});

// A view can ship a heading inside a part it shows only in one state (entities'
// empty facet). Where the engine can say it isn't drawn, it is passed over.
async function arriveAtHiddenHeading() {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  page.server.answers.set('/app/home/workspace', page.server.html('<section style="display: none"><h2 id="empty-heading">nothing here</h2></section><div class="home"><div id="home-root"></div></div><script src="/h/home.js"></script>'));
  await page.boot('memories');
  page.click('/app/home/');
  await page.clock.advance(400);
  return page;
}

asyncCase('accessibility: a shipped heading that is not drawn is passed over for the workspace', async () => {
  const page = await arriveAtHiddenHeading();
  assert.strictEqual(page.document.activeElement, page.main(), 'focus is on the workspace, not the hidden heading');
  assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'home');
});

asyncCase('accessibility: an engine with layout boxes but no checkVisibility passes over a heading that is not drawn', async () => {
  const proto = FakeNode.prototype;
  const visible = proto.checkVisibility;
  proto.checkVisibility = undefined;
  proto.getClientRects = function () { return visible.call(this) ? [{}] : []; };
  try {
    const page = await arriveAtHiddenHeading();
    assert.strictEqual(page.document.activeElement, page.main(), 'focus is on the workspace');
  } finally {
    proto.checkVisibility = visible;
    delete proto.getClientRects;
  }
});

asyncCase('accessibility: an engine that can say nothing of layout keeps the hidden-attribute rule', async () => {
  const proto = FakeNode.prototype;
  const visible = proto.checkVisibility;
  proto.checkVisibility = undefined;
  try {
    const page = await arriveAtHiddenHeading();
    assert.strictEqual(page.document.activeElement, page.document.getElementById('empty-heading'), 'the shipped heading, as before');
  } finally {
    proto.checkVisibility = visible;
  }
});

asyncCase('accessibility: a heading the view draws itself is passed over for the workspace, so a redraw keeps focus', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  page.server.answers.set('/app/home/workspace', page.server.html('<div class="home"><div id="home-root"></div></div><script src="/h/home.js"></script>'));
  page.window.__views.home.drawHeading = true;
  await page.boot('memories');
  page.click('/app/home/');
  await page.clock.advance(400);
  assert.ok(page.main().querySelector('h2'), 'the view drew a heading');
  assert.strictEqual(page.document.activeElement, page.main(), 'focus is on the workspace');
  // Home draws its section again once a read comes in.
  page.main().querySelector('.home').innerHTML = '<div id="home-root"></div><h2>your week</h2>';
  assert.strictEqual(page.document.activeElement, page.main(), 'focus stays on the workspace, not the page');
});

asyncCase('accessibility: a first view still loading at ten seconds is announced as still working, once', async () => {
  const page = makePage({ pathname: '/app/memories/20260101' });
  page.answerAll();
  await page.boot('memories');
  const announcer = page.document.getElementById('view-announcer');
  await page.clock.advance(9500);
  assert.strictEqual(announcer.textContent, '');
  await page.clock.advance(1000);
  assert.strictEqual(announcer.textContent, 'still working…');
  announcer.textContent = '';
  await page.clock.advance(20000);
  assert.strictEqual(announcer.textContent, '', 'said once');
  page.server.pending('/app/transcripts/api/day/20260101').forEach((call) => dayAnswer('20260101')(call));
  // A view ready before ten seconds is never announced as still working.
  page.click('/app/home/');
  await page.clock.advance(15000);
  assert.strictEqual(announcer.textContent, 'home');
  // A move that is slow says where it is going instead, over the view that stays.
  page.window.solRouter.navigate('/app/memories/20260102');
  page.server.answers.set('/app/transcripts/api/day/20260102', () => {});
  await page.clock.advance(1900);
  assert.strictEqual(page.notice(), null);
  await page.clock.advance(300);
  assert.strictEqual(page.notice().querySelector('p').getAttribute('role'), 'status');
  assert.strictEqual(page.notice().querySelector('p').textContent, 'opening the memories view…');
  await page.clock.advance(15000);
  assert.strictEqual(announcer.textContent, 'home');
  page.pressNotice('cancel');
  assert.strictEqual(page.notice(), null);
  assert.ok(page.view('home'));
});

// ---- moves: the view on the page stays until the next one has what it needs

const DAY = '/app/transcripts/api/day/20260102';

// Home on the page, with a move to memories whose day waits for the test.
async function heldMove() {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  page.server.answers.set(DAY, null);
  await page.boot('home');
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(400);
  return page;
}

function assertHomeStands(page, why) {
  assert.ok(page.view('home'), why);
  assert.strictEqual(page.location.pathname, '/app/home/', why);
  assert.strictEqual(page.window.__views.home.disposes, 0, why);
  assert.strictEqual(page.window.__views.memories.mounts, 0, why);
  assert.deepStrictEqual([page.record.assigned, page.record.reloads], [[], []], why);
}

asyncCase('move: Escape gives up a move whose progress shows, unless something open or being typed in takes it', async () => {
  const escape = (page) => {
    const event = { type: 'keydown', key: 'Escape', preventDefault() { this.defaultPrevented = true; }, stopImmediatePropagation() { this.stopped = true; } };
    page.window.dispatchEvent(event);
    return event;
  };
  const page = await heldMove();
  const out = () => page.window.solMoves.current();
  assert.ok(!escape(page).stopped && out(), 'nothing is shown yet, so the key means what it did');
  await page.clock.advance(2000);
  assert.strictEqual(page.notice().getAttribute('data-kind'), 'progress');
  const add = (tag, attributes) => {
    const node = page.document.createElement(tag);
    Object.entries(attributes).forEach(([name, value]) => node.setAttribute(name, value));
    page.main().appendChild(node);
    return node;
  };
  const dialog = add('div', { 'data-convey-active-dialog': '' });
  assert.ok(!escape(page).stopped && out(), 'an open dialog has it');
  dialog.remove();
  const scope = add('button', { 'aria-haspopup': 'listbox', 'aria-expanded': 'true' });
  assert.ok(!escape(page).stopped && out(), 'an open menu has it');
  scope.setAttribute('aria-expanded', 'false');
  add('input', {}).focus();
  assert.ok(!escape(page).stopped && out(), 'and so does a field');
  scope.focus();
  const taken = escape(page);
  assert.ok(taken.stopped && taken.defaultPrevented, 'one press does one thing');
  assertHomeStands(page);
  assert.deepStrictEqual([out(), page.notice(), page.wanted.size], [null, null, 0]);
  assert.strictEqual(page.document.activeElement, scope, 'focus stays where it was');
  assert.ok(page.server.of(DAY)[0].aborted);
  assert.ok(!escape(page).stopped, 'and the key is anyone\'s again');
});

asyncCase('move: what the view needs is asked for once, and the view draws from those answers', async () => {
  const page = await heldMove();
  assertHomeStands(page);
  page.server.answers.set(DAY, dayAnswer('20260102'));
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.location.pathname, '/app/memories/20260102');
  assert.deepStrictEqual(page.window.__views.memories.draws, ['20260102']);
  assert.strictEqual(page.server.of(DAY).length, 1);
});

asyncCase('move: a link lost while it waits holds it, and its return asks for everything again', async () => {
  const page = await heldMove();
  const [before] = page.server.of(DAY);
  page.setLinkLost(true);
  await page.clock.advance(60000);
  assertHomeStands(page);
  assert.ok(before.aborted, 'an answer that may never come isn\'t waited for');
  assert.strictEqual(page.server.of(DAY).length, 1, 'nothing is asked while the link is lost');
  assert.strictEqual(page.wanted.size, 1, 'the dialog has something to offer');
  assert.strictEqual(page.notice(), null, 'and speaks alone');
  page.server.answers.set(DAY, dayAnswer('20260102'));
  page.setLinkLost(false);
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.server.of(DAY).length, 2);
  assert.strictEqual(page.wanted.size, 0);
});

asyncCase('move: a read without an answer asks about the link first, and holds or fails by what it finds', async () => {
  {
    const page = await heldMove();
    page.silent = true;
    page.server.answers.set(DAY, (call) => call.failTransport());
    await page.clock.advance(20000);
    assertHomeStands(page, 'the link is lost');
    assert.ok(page.window.solMoves.current(), 'the move is held');
    assert.strictEqual(page.notice(), null);
    page.silent = false;
    page.server.answers.set(DAY, dayAnswer('20260102'));
    page.setLinkLost(false);
    await page.clock.advance(400);
    assert.ok(page.view('memories'));
  }
  for (const end of [(call) => call.failTransport(), (call) => call.respond(503, 'no')]) {
    const page = await heldMove();
    page.server.answers.set(DAY, end);
    await page.clock.advance(20000);
    assertHomeStands(page, 'the journal answers, but not this');
    assert.strictEqual(page.window.solMoves.current(), null);
    assert.ok(page.linkChecks > 0);
    assert.strictEqual(page.notice().getAttribute('data-kind'), 'failed');
    assert.strictEqual(page.notice().querySelector('p').textContent, 'couldn\'t open the memories view');
    page.window.solRouter.navigate('/app/more/');
    assert.strictEqual(page.notice(), null, 'the next press takes it away');
  }
});

asyncCase('move: cancelling from the dialog ends it, and its answers change nothing afterwards', async () => {
  const page = await heldMove();
  page.setLinkLost(true);
  [...page.wanted][0].cancel();
  await page.clock.advance(50);
  assert.strictEqual(page.wanted.size, 0);
  assert.ok(page.server.of(DAY)[0].aborted);
  page.server.answers.set(DAY, dayAnswer('20260102'));
  page.setLinkLost(false);
  await page.clock.advance(20000);
  assertHomeStands(page);
  assert.strictEqual(page.server.of(DAY).length, 1);
  assert.strictEqual(page.notice(), null);
});

asyncCase('move: a newer one takes over, and the older one\'s late answer is nobody\'s', async () => {
  const page = await heldMove();
  const [late] = page.server.of(DAY);
  page.click('/app/body/');
  await page.clock.advance(400);
  assert.ok(late.aborted);
  assert.ok(page.view('body'));
  assert.strictEqual(page.wanted.size, 0);
  page.server.answers.set(DAY, dayAnswer('20260102'));
  await page.clock.advance(400);
  assert.ok(page.view('body'));
  assert.strictEqual(page.window.__views.memories.mounts, 0);
});

asyncCase('move: a real lock ends it, and the page\'s own cover does not', async () => {
  const covered = await heldMove();
  covered.window.dispatchEvent({ type: 'sol-dashboard-locked' });
  covered.server.answers.set(DAY, dayAnswer('20260102'));
  await covered.clock.advance(400);
  assert.ok(covered.view('memories'));

  assert.strictEqual(covered.record.locks, 0);

  const locked = await heldMove();
  locked.window.dispatchEvent({ type: 'sol-dashboard-pin-needed' });
  assert.strictEqual(locked.record.locks, 1, 'and what is unanswered is let go');
  locked.server.answers.set(DAY, dayAnswer('20260102'));
  await locked.clock.advance(20000);
  assertHomeStands(locked);
  assert.strictEqual(locked.window.solMoves.current(), null);
  assert.strictEqual(locked.notice(), null);
});

asyncCase('move: once it is on its way to the page that asks for the PIN, a PIN that is needed ends nothing', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  page.window.solDashboardLock = { covered: true, beforeNavigation: async () => 'locked', sameJournal: async () => 'same' };
  page.silent = true;
  page.window.solRouter.navigate('/app/body/');
  await page.clock.advance(6000);
  assert.deepStrictEqual(page.record.assigned, [], 'the journal is asked first');
  page.window.dispatchEvent({ type: 'sol-dashboard-pin-needed' });
  page.silent = false;
  page.setLinkLost(false);
  await page.clock.advance(6000);
  assert.strictEqual(page.window.solMoves.current().pastLock, true, 'it waits behind the lock');
  page.window.solDashboardLock.covered = false;
  page.window.dispatchEvent({ type: 'sol-dashboard-unlocked' });
  await page.clock.advance(6000);
  assert.deepStrictEqual(page.record.assigned, ['/app/body/'], 'the owner lands where they were going');
});

asyncCase('move: what a lock leaves of a notice: that a change wasn\'t saved, and nothing of a move', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  page.window.solMoves.changeStopped();
  assert.strictEqual(page.notice().getAttribute('data-kind'), 'unsaved');
  page.window.dispatchEvent({ type: 'sol-dashboard-pin-needed' });
  assert.strictEqual(page.notice()?.getAttribute('data-kind'), 'unsaved', 'going without a word would look as if it had been saved');
  await page.clock.advance(200);
  page.pressNotice('close');
  page.server.answers.set(DAY, (call) => call.respond(500, '{}', { 'content-type': 'application/json' }));
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(3000);
  assert.strictEqual(page.notice().getAttribute('data-kind'), 'failed');
  page.window.dispatchEvent({ type: 'sol-dashboard-pin-needed' });
  assert.strictEqual(page.notice(), null);
});

asyncCase('a first view that failed and was started again isn\'t called an error by the page around it', async () => {
  const page = makePage({ hosted: true });
  let said = null;
  page.describeView().then((state) => { said = state; });
  const report = page.window.beginViewReady('home');
  await page.clock.advance(0);
  // The shell's boot, still handling the first failure, comes in here.
  page.window.failBeforeView();
  await page.clock.advance(0);
  assert.strictEqual(said, null);
  report('content');
  await page.clock.advance(0);
  assert.strictEqual(said, 'content');
});

asyncCase('move: a lock policy that can\'t be read waits, and a page that is locked loads the address', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  await page.boot('home');
  let answer = 'unread';
  page.window.solDashboardLock = { covered: false, stay: 'here', beforeNavigation: async () => answer, sameJournal: async () => 'same' };
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(12000);
  assertHomeStands(page);
  assert.strictEqual(page.server.of(DAY).length, 0, 'nothing is read before the lock is known');
  answer = 'open';
  await page.clock.advance(6000);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.window.history.state.solRoute.stay, 'here');
  answer = 'locked';
  page.window.solRouter.navigate('/app/body/');
  await page.clock.advance(400);
  assert.deepStrictEqual(page.record.assigned, ['/app/body/']);
  assert.ok(page.view('memories'));
});

asyncCase('move: one that finds another journal goes nowhere: the page that replaces this one is on its way', async () => {
  for (const build of [false, true]) {
    const page = makePage();
    page.answerAll();
    answerDays(page);
    await page.boot('home');
    page.setConnected(true);
    page.setBuildChanged(build);
    let asked = 0;
    const lock = { covered: false, left: false, sameJournal: async () => 'same', beforeNavigation: async () => {
      asked += 1;
      Object.assign(lock, { covered: true, left: true });
      page.window.dispatchEvent({ type: 'sol-dashboard-journal-left' });
      return 'locked';
    } };
    page.window.solDashboardLock = lock;
    page.window.solRouter.navigate('/app/memories/20260102');
    await page.clock.advance(12000);
    assert.deepStrictEqual([asked, page.record.assigned, page.record.replaced, page.record.reloads], [1, [], [], []], `build changed: ${build}`);
    assert.strictEqual(page.window.solMoves.current(), null);
    assert.strictEqual(page.server.of(DAY).length, 0);
    // A press that comes after it, before the new page is there.
    page.window.solRouter.navigate('/app/settings/');
    await page.clock.advance(12000);
    assert.deepStrictEqual([page.record.assigned, page.record.replaced, page.record.reloads], [[], [], []]);
  }
});

asyncCase('move: a held back that finds another journal doesn\'t walk the entries under the new page', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  await page.boot('home');
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(1000);
  assert.ok(page.view('memories'));
  const lock = { covered: false, left: false, sameJournal: async () => 'same', beforeNavigation: async () => {
    Object.assign(lock, { covered: true, left: true });
    page.window.dispatchEvent({ type: 'sol-dashboard-journal-left' });
    return 'locked';
  } };
  page.window.solDashboardLock = lock;
  const walks = [];
  const go = page.window.history.go;
  page.window.history.go = function (by) { walks.push(by); return go.call(this, by); };
  await page.history.back();
  await page.clock.advance(12000);
  assert.deepStrictEqual([lock.left, walks, page.record.assigned, page.record.reloads], [true, [-1], [], []], 'only the owner\'s own back');
});

asyncCase('move: a page load asks whether the journal is there at that moment, and waits for it', async () => {
  for (const [href, before] of [
    ['/app/settings/', () => {}],
    ['/app/memories/20260102', (page) => page.setBuildChanged(true)]
  ]) {
    const page = makePage();
    page.answerAll();
    await page.boot('home');
    page.setConnected(true);
    before(page);
    const checks = page.linkChecks;
    page.silent = true;
    page.window.solRouter.navigate(href);
    await page.clock.advance(20000);
    assert.strictEqual(page.linkChecks, checks + 1, `${href}: a stream that was fine a moment ago is not an answer`);
    assertHomeStands(page, href);
    assert.strictEqual(page.wanted.size, 1);
    page.silent = false;
    page.setLinkLost(false);
    await page.clock.advance(400);
    assert.deepStrictEqual(page.record.assigned, [href]);
  }
});

asyncCase('move: what a view can do without never holds it, and a refusal it draws is no failure', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  const app = page.window.solShellData.apps.find((candidate) => candidate.name === 'more');
  page.window.solRouter.navigate('/app/more/');
  await page.clock.advance(400);
  assert.ok(page.view('more'));
  assert.ok(app);
  // A day that isn't there is one of the view's own states.
  page.server.answers.set('/app/body/workspace', page.server.html('<div class="body-shell"><div id="body-root"></div></div><script>'
    + `window.SolViews.register('body', {
      needs: (route, read) => read('/app/body/api/status', { usable: [404] }),
      mount(ctx) {
        ctx.read('/app/body/api/status').then(() => ctx.ready('content'), (error) => {
          window.__gone = [error.status, error.reasonCode];
          ctx.ready('empty');
        });
      }
    });` + '</script>'));
  page.server.answers.set('/app/body/api/status', page.server.json({ reason_code: 'no_body', error: 'nothing' }, 404));
  page.click('/app/body/');
  await page.clock.advance(400);
  assert.ok(page.view('body'));
  assert.deepStrictEqual(Array.from(page.window.__gone), [404, 'no_body']);
  assert.strictEqual(page.server.of('/app/body/api/status').length, 1);
  // The same status from a proxy, with a page of its own, isn't the journal's.
  const proxied = makePage();
  proxied.answerAll();
  await proxied.boot('home');
  proxied.server.answers.set('/app/body/workspace', page.server.answers.get('/app/body/workspace'));
  proxied.server.answers.set('/app/body/api/status', (call) => call.respond(404, '<p>not here</p>', { 'content-type': 'text/html' }));
  proxied.click('/app/body/');
  await proxied.clock.advance(400);
  assert.ok(proxied.view('home'));
  assert.strictEqual(proxied.notice().getAttribute('data-kind'), 'failed');
});

asyncCase('move: a view from another build that says nothing of its needs opens on its declared first reads', async () => {
  const code = VIEW_CODE['/t/transcripts.js'];
  const silent = code.replace(/^ *needs: .*\n/m, '');
  assert.notStrictEqual(silent, code);
  VIEW_CODE['/t/transcripts.js'] = silent;
  try {
    const page = await heldMove();
    assertHomeStands(page, 'its declared read holds it');
    page.server.answers.set(DAY, dayAnswer('20260102'));
    await page.clock.advance(400);
    assert.ok(page.view('memories'));
    assert.strictEqual(page.server.of(DAY).length, 1);
  } finally {
    VIEW_CODE['/t/transcripts.js'] = code;
  }
});

// Behind the page a tab was opened with is another site, or nothing.
async function firstMove(target = '/app/memories/20260102') {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  page.server.answers.set(DAY, null);
  await page.boot('home');
  assert.strictEqual(page.history.index(), 1);
  page.window.solRouter.navigate(target);
  await page.clock.advance(400);
  return page;
}

asyncCase('move: a back while the first page\'s move is out gives the move up, and never leaves the journal', async () => {
  const page = await firstMove();
  await page.history.back();
  await page.clock.advance(400);
  assert.deepStrictEqual(page.record.left, []);
  assert.strictEqual(page.window.solMoves.current(), null);
  assertHomeStands(page);
  page.server.answers.set(DAY, dayAnswer('20260102'));
  await page.clock.advance(20000);
  assertHomeStands(page, 'a late answer moves nothing');
  // The next move works as the first would have, and one back returns from it.
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.history.length, 3);
  await page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  await page.history.back();
  assert.deepStrictEqual(page.record.left, ['http://elsewhere.test/'], 'the owner can still leave');
});

asyncCase('move: the first page\'s own step comes with focus on what was pressed, which a touch gives none, and takes none from a field', async () => {
  for (const [prior, keeps] of [['nothing', false], ['button', false], ['input', true], ['textarea', true]]) {
    const page = makePage();
    page.answerAll();
    answerDays(page);
    page.server.answers.set(DAY, null);
    await page.boot('home');
    const { document, history } = page.window;
    const add = (tag, name, value) => {
      const node = document.createElement(tag);
      if (name) node.setAttribute(name, value);
      document.body.append(node);
      return node;
    };
    const link = add('a', 'href', '/app/memories/20260102');
    const other = prior === 'nothing' ? document.body : add(prior);
    document.activeElement = other;
    const push = history.pushState;
    const during = [];
    history.pushState = function (...args) {
      during.push(document.activeElement);
      return push.apply(this, args);
    };
    link.click();
    await page.clock.advance(400);
    assert.ok(page.window.solMoves.current(), `${prior}: control: it is on its way`);
    assert.strictEqual(during.length, 1, `${prior}: control: one step of its own`);
    assert.ok(during[0] === (keeps ? other : link), `${prior}: focus as the address changes`);
    // The step is still there for a back to give the move up.
    await page.history.back();
    await page.clock.advance(400);
    assertHomeStands(page, prior);
    assert.deepStrictEqual([page.window.solMoves.current(), page.history.index(), page.record.left], [null, 1, []], prior);
  }
});

asyncCase('move: once the first page\'s move is over, no step of its own is left behind', async () => {
  const ends = {
    'it arrives': [(page) => page.server.answers.set(DAY, dayAnswer('20260102')), 3],
    'cancel': [(page) => page.window.solMoves.current().end('cancelled'), null],
    'it fails': [(page) => page.server.answers.set(DAY, (call) => call.respond(500, '{}', { 'content-type': 'application/json' })), null],
    'another takes over': [(page) => page.window.solRouter.navigate('/app/more/'), 3],
  };
  for (const [why, [end, length]] of Object.entries(ends)) {
    const page = await firstMove();
    end(page);
    await page.clock.advance(3000);
    if (length) {
      assert.strictEqual(page.history.length, length, why);
      assert.strictEqual(page.window.history.state.solRoute.at, 1, why);
      assert.ok(!page.window.history.state.solRoute.spare, why);
      await page.history.back();
      await page.clock.advance(400);
      assert.ok(page.view('home'), why);
    } else {
      assertHomeStands(page, why);
    }
    assert.strictEqual(page.history.index(), 1, why);
    assert.deepStrictEqual(page.record.left, [], why);
  }
});

asyncCase('move: an address the first page replaced meanwhile stays, however its move is given up', async () => {
  const ends = {
    'cancel': (page) => page.window.solMoves.current().end('cancelled'),
    'it fails': (page) => page.server.answers.set(DAY, (call) => call.respond(500, '{}', { 'content-type': 'application/json' })),
    'back': (page) => page.history.back(),
    'a lock': (page) => page.window.dispatchEvent({ type: 'sol-dashboard-pin-needed' }),
  };
  for (const [why, end] of Object.entries(ends)) {
    const page = await firstMove();
    page.window.solRouter.viewEntry('replace', '/app/home/?a=1');
    await end(page);
    await page.clock.advance(3000);
    assert.strictEqual(page.window.solMoves.current(), null, why);
    assert.strictEqual(page.history.index(), 1, why);
    assert.strictEqual(page.location.search, '?a=1', why);
    assert.deepStrictEqual(page.record.left, [], why);
  }
});

asyncCase('move: forward to the step a given-up move left is a step like any other', async () => {
  const page = await firstMove();
  page.window.solMoves.current().end('cancelled');
  await page.clock.advance(400);
  await page.history.forward();
  await page.clock.advance(400);
  assertHomeStands(page);
  const { viewEntry } = page.window.solRouter;
  viewEntry('replace', '/app/home/?a=1');
  assert.deepStrictEqual([page.window.history.state.solRoute.at, page.window.history.state.solRoute.spare], [1, undefined]);
  viewEntry('push', '/app/home/?a=2');
  assert.deepStrictEqual(page.history.entries.slice(1).map((entry) => entry.state.solRoute.at), [0, 1, 2]);
  await page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(page.location.search, '?a=1');
});

for (const [why, end] of Object.entries({
  'cancel': (page) => page.pressNotice('cancel'),
  'a lock': (page) => page.window.dispatchEvent({ type: 'sol-dashboard-pin-needed' }),
})) {
  asyncCase(`move: a page off the view contract gets no spare step, and ${why} leaves it as it was`, async () => {
    const page = makePage({ pathname: '/app/settings/' });
    page.answerAll();
    let locked = 0;
    const { lock } = page.window.SolWrites;
    page.window.SolWrites.lock = () => { locked += 1; lock(); };
    const { length } = page.history;
    page.silent = true;
    page.window.document.dispatchEvent({ type: 'click' });
    const link = page.link('/app/home/').click();
    assert.strictEqual(link.defaultPrevented, true, 'the router holds its links too');
    await page.clock.advance(400);
    assert.ok(page.window.solMoves.current());
    assert.strictEqual(page.history.length, length);
    if (why === 'cancel') page.window.solMoves.current().end('cancelled');
    else end(page);
    assert.strictEqual(page.window.solMoves.current(), null);
    assert.strictEqual(locked, why === 'a lock' ? 1 : 0);
    assert.strictEqual(page.location.pathname, '/app/settings/');
    assert.deepStrictEqual(page.record.assigned, []);
  });
}

asyncCase('move: a lock closes every open change, whatever ending the move does', async () => {
  const page = await firstMove();
  let locked = 0;
  page.window.SolWrites.lock = () => { locked += 1; };
  page.window.history.go = () => { throw new Error('the browser refused'); };
  try { page.window.dispatchEvent({ type: 'sol-dashboard-pin-needed' }); } catch (_) {}
  assert.strictEqual(locked, 1);
});

asyncCase('move: a back off an entry the browser made for a hash only gives up the move, as off any other, and no entry is written over', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  await page.boot('home');
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(1000);
  page.window.solRouter.navigate('/app/home/');
  await page.clock.advance(1000);
  // A link to a hash on the page, and the view that gives the entry its name.
  page.history.hash('#part');
  await page.clock.advance(10);
  page.window.SolViews.current().ctx.history.replace('/app/home/#part');
  page.server.answers.set(DAY, null);
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(400);
  assert.ok(page.window.solMoves.current());
  await page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(page.window.solMoves.current(), null);
  assert.strictEqual(page.location.hash, '#part');
  const addresses = () => page.history.entries.slice(1).map((entry) => new URL(entry.url).pathname + new URL(entry.url).hash);
  assert.deepStrictEqual(addresses(), ['/app/home/', '/app/memories/20260102', '/app/home/', '/app/home/#part']);
  await page.history.back();
  await page.clock.advance(400);
  assert.deepStrictEqual([page.location.hash || '', page.history.index()], ['', 3], 'the next one is the step');
  assert.deepStrictEqual(addresses(), ['/app/home/', '/app/memories/20260102', '/app/home/', '/app/home/#part']);
});

asyncCase('move: what the first page does with its own address while its move is out still steps back in order', async () => {
  const page = await firstMove();
  // As `ctx.history` does it.
  const { viewEntry } = page.window.solRouter;
  viewEntry('replace', '/app/home/?a=1');
  await page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(page.location.search, '?a=1', 'the address is the one on the page');
  assert.strictEqual(page.window.solMoves.current(), null);
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(400);
  viewEntry('push', '/app/home/?a=2');
  page.server.answers.set(DAY, dayAnswer('20260102'));
  await page.clock.advance(20000);
  assert.ok(page.view('memories'));
  assert.deepStrictEqual(page.history.entries.slice(1).map((entry) => [entry.url.replace('http://localhost', ''), entry.state.solRoute.at]).map(([url, at]) => `${at} ${new URL(url, 'http://x').pathname}${new URL(url, 'http://x').search}`),
    ['0 /app/home/?a=1', '1 /app/home/?a=2', '2 /app/memories/20260102']);
});

asyncCase('move: an address the first page replaces while its move is out keeps the spare step spare', async () => {
  const page = await firstMove();
  page.window.solRouter.viewEntry('replace', '/app/home/?a=1');
  page.server.answers.set(DAY, dayAnswer('20260102'));
  await page.clock.advance(20000);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.history.length, 3);
  await page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('home'), 'one back is enough');
});

asyncCase('move: a first move that loads a page puts it where the spare step was', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  page.window.solRouter.navigate('/app/settings/');
  await page.clock.advance(400);
  assert.deepStrictEqual([page.record.replaced, page.record.assigned], [['/app/settings/'], ['/app/settings/']]);
});

asyncCase('move: a back whose view can\'t be read stays, with its address, and try again goes back', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  await page.boot('home');
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(400);
  page.click('/app/body/');
  await page.clock.advance(400);
  const entries = page.history.entries.length;
  page.server.answers.set(DAY, (call) => call.respond(500, '{}', { 'content-type': 'application/json' }));
  await page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('body'));
  assert.strictEqual(page.location.pathname, '/app/body/');
  assert.strictEqual(page.notice().getAttribute('data-kind'), 'failed');
  page.server.answers.set(DAY, dayAnswer('20260102'));
  page.pressNotice('try again');
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.location.pathname, '/app/memories/20260102');
  assert.strictEqual(page.history.entries.length, entries, 'the same step again, not a new entry');
  assert.strictEqual(page.history.index(), entries - 2);
});

// A view that turns to another day by itself, and moves inside its own page.
const STAGED_CODE = `
    window.SolViews.register('body', {
      staged: true,
      needs: (route, read) => read('/app/body/api/day/' + (route.day || '20260102')),
      mount(ctx) {
        const views = window.__views.body;
        const root = document.getElementById('body-root');
        views.mounts += 1;
        window.__bodyCtx = ctx;
        const draw = (answer) => { views.draws.push(answer.day); root.textContent = answer.day; ctx.ready('content'); };
        ctx.read('/app/body/api/day/' + (ctx.route.day || '20260102')).then(draw, () => ctx.ready('error'));
        return {
          async update({ day }, move) {
            const answer = await move.read('/app/body/api/day/' + day);
            if (move.commit()) draw(answer);
          },
          dispose() { views.disposes += 1; }
        };
      }
    });`;

async function stagedPage() {
  const page = makePage();
  page.answerAll();
  answerBody(page);
  page.server.answers.set('/app/body/workspace', page.server.html(`<div class="body-shell"><div id="body-root"></div></div><script>${STAGED_CODE}</script>`));
  await page.boot('home');
  page.window.solRouter.navigate('/app/body/20260102');
  await page.clock.advance(400);
  assert.ok(page.view('body'));
  return page;
}

// `job` as the page's own move, so a test holds each of its turns.
async function ownMove(job, options = {}) {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  page.commits = 0;
  page.ended = page.window.solMoves.run({ to: { place: 'there' }, write() { page.commits += 1; }, ...options }, (move) => job(move, page));
  return page;
}

asyncCase('move: one that ended before a question, or in the turn it was to go, asks nothing and never hangs', async () => {
  for (const [when, act] of [
    ['before, on a page at rest', async (move, page) => { page.setLinkLost(true); page.window.solMoves.current().end('cancelled'); }],
    ['before', async (_move, page) => { page.window.solMoves.current().end('cancelled'); }]
  ]) {
    let asked = 0;
    const page = await ownMove(async (move, own) => {
      await act(move, own);
      await move.attempt(async () => { asked += 1; });
    });
    let ended = null;
    page.ended.then((result) => { ended = result; });
    await page.clock.advance(1000);
    assert.deepStrictEqual([ended, asked, page.commits], ['cancelled', 0, 0], when);
  }
  for (const [what, act, after] of [
    ['a cancel', (page) => page.window.solMoves.current().end('cancelled'), 0],
    ['a loss', (page) => page.setLinkLost(true), 1]
  ]) {
    let asked = 0;
    const page = await ownMove(async (move, own) => {
      const going = move.attempt(async () => { asked += 1; });
      act(own);
      await going;
    });
    await page.clock.advance(1000);
    assert.strictEqual(asked, 0, `${what} in the same turn`);
    page.setLinkLost(false);
    await page.clock.advance(1000);
    assert.strictEqual(asked, after, what);
  }
});

asyncCase('move: giving up ends what the owner was opening, and nothing else', async () => {
  const waiting = (signal) => new Promise((_resolve, reject) => { signal?.addEventListener('abort', () => reject(new Error('ended')), { once: true }); });
  for (const [what, options, given, left] of [
    ['a press', {}, true, false],
    ['a page\'s own', { asked: false }, false, true],
    ['a back', { mode: 'pop' }, false, true]
  ]) {
    const page = await ownMove((move) => move.attempt(waiting), options);
    await page.clock.advance(100);
    assert.strictEqual(page.window.solMoves.giveUp(), given, what);
    assert.strictEqual(!!page.window.solMoves.current(), left, what);
    if (given) assert.strictEqual(await page.ended, 'cancelled');
    assert.strictEqual(page.commits, 0);
  }
  const arrived = await ownMove(async (move) => { move.commit(); await waiting(); });
  await arrived.clock.advance(100);
  assert.strictEqual(arrived.window.solMoves.giveUp(), false, 'one that has arrived stays');
  assert.strictEqual(arrived.commits, 1);
  const rest = await ownMove(async () => {});
  await rest.ended;
  assert.strictEqual(rest.window.solMoves.giveUp(), false, 'with nothing out');
});

asyncCase('move: an answer that comes in spite of a lost link is asked for again, and one after a cancel is nobody\'s', async () => {
  const answers = [];
  let got = null;
  const job = async (move) => {
    got = await move.attempt(() => new Promise((resolve) => { answers.push(resolve); }));
    move.commit();
  };
  const page = await ownMove(job);
  await page.clock.advance(100);
  page.setLinkLost(true);
  answers[0]('from before');
  await page.clock.advance(1000);
  assert.deepStrictEqual([got, page.commits], [null, 0]);
  page.setLinkLost(false);
  await page.clock.advance(1000);
  assert.strictEqual(answers.length, 2);
  answers[1]('from after');
  assert.strictEqual(await page.ended, 'committed');
  assert.deepStrictEqual([got, page.commits], ['from after', 1]);

  got = null;
  answers.length = 0;
  const cancelled = await ownMove(job);
  await cancelled.clock.advance(100);
  cancelled.window.solMoves.current().end('cancelled');
  answers[0]('too late');
  assert.strictEqual(await cancelled.ended, 'cancelled');
  assert.deepStrictEqual([got, cancelled.commits], [null, 0]);
});

asyncCase('move: a page load cancelled while the link is asked about never loads', async () => {
  const page = await ownMove(async (move, own) => {
    own.window.appEvents.checkLink = async () => { own.window.solMoves.current().end('cancelled'); return true; };
    await move.linkReady();
    own.loaded = true;
  });
  assert.strictEqual(await page.ended, 'cancelled');
  assert.strictEqual(page.loaded, undefined);
});

// ---- a page kept past midnight

const PULSE = '/app/home/api/pulse';
const clockAt = (page, iso) => page.window.JournalClock.setNow(() => Date.parse(iso));

// A view of today drawn on the 1st, and out of use when the 2nd comes.
async function keptOvernight(name = 'home', options = {}) {
  const page = makePage({ pathname: `/app/${name}/`, ...options });
  clockAt(page, '2026-01-01T12:00:00Z');
  page.answerAll();
  await page.boot(name);
  page.setLinkLost(true);
  clockAt(page, '2026-01-02T12:00:00Z');
  return page;
}

asyncCase('new day: a page from another day takes this one before it is shown, and keeps the old one until then', async () => {
  const page = await keptOvernight('home', { hosted: true });
  assert.strictEqual(await page.describeView(), 'content', 'out of use it reads nothing');
  const reads = page.server.of(PULSE).length;
  page.server.answers.set(PULSE, null);
  page.setLinkLost(false);
  let state = null;
  page.describeView().then((said) => { state = said; });
  await page.clock.advance(1500);
  assert.strictEqual(page.server.of(PULSE).length, reads + 1, 'read once, though the return and the app both ask');
  assert.strictEqual(state, null, 'the app isn\'t told yesterday is ready');
  let again = null;
  page.describeView().then((said) => { again = said; });
  await page.clock.advance(100);
  assert.strictEqual(again, null, 'nor when it asks once more');
  await page.clock.advance(20000);
  assert.strictEqual(page.notice(), null, 'and a slow one says nothing');
  assert.strictEqual(page.window.__views.home.disposes, 0);
  assert.strictEqual(page.wanted.size, 0, 'nobody pressed anything, so no dialog');
  const entries = page.history.length;
  page.server.answers.set(PULSE, page.server.json({ n: 2 }));
  await page.clock.advance(400);
  assert.deepStrictEqual([state, again], ['content', 'content']);
  assert.strictEqual(page.window.__views.home.draws.at(-1).n, 2);
  assert.strictEqual(page.window.__views.home.mounts, 2);
  assert.strictEqual(page.history.length, entries);
  assert.strictEqual(page.location.pathname, '/app/home/');
  assert.deepStrictEqual(page.record.assigned, []);
  // The same day again is no new one.
  const after = page.server.of(PULSE).length;
  page.setLinkLost(true);
  page.setLinkLost(false);
  assert.strictEqual(await page.describeView(), 'content');
  await page.clock.advance(400);
  assert.strictEqual(page.server.of(PULSE).length, after);
});

asyncCase('new day: one that can\'t be read leaves the old one, says so, and is tried at the next return', async () => {
  const page = await keptOvernight('home', { hosted: true });
  page.server.answers.set(PULSE, (call) => call.respond(500, '{}'));
  page.setLinkLost(false);
  let state = null;
  page.describeView().then((said) => { state = said; });
  await page.clock.advance(20000);
  assert.strictEqual(state, 'content');
  assert.strictEqual(page.window.__views.home.disposes, 0);
  assert.strictEqual(page.notice().getAttribute('data-kind'), 'failed');
  page.answerAll({ pulse: { n: 3 } });
  page.setLinkLost(true);
  page.setLinkLost(false);
  await page.clock.advance(400);
  assert.strictEqual(page.window.__views.home.draws.at(-1).n, 3);
  assert.strictEqual(page.notice(), null);
});

asyncCase('new day: what the owner takes in hand while it is read keeps the old one, until a later return', async () => {
  const page = await keptOvernight();
  page.server.answers.set(PULSE, null);
  page.setLinkLost(false);
  await page.clock.advance(1000);
  assert.ok(page.window.solMoves.current(), 'the new day is being read');
  const draft = typeInto(page, 'half a');
  page.answerAll();
  await page.clock.advance(1000);
  assert.deepStrictEqual([page.window.__views.home.mounts, page.window.__views.home.disposes], [1, 0]);
  assert.ok(draft.isConnected);
  assert.deepStrictEqual([page.window.solMoves.current(), page.notice()], [null, null], 'it ends without a word');
  draft.value = '';
  page.setLinkLost(true);
  page.setLinkLost(false);
  await page.clock.advance(1000);
  assert.strictEqual(page.window.__views.home.mounts, 2);
});

asyncCase('new day: a back pressed while it is read goes back, at once', async () => {
  const page = makePage({ pathname: '/app/body/' });
  clockAt(page, '2026-01-01T12:00:00Z');
  page.answerAll();
  await page.boot('body');
  page.click('/app/home/');
  await page.clock.advance(1000);
  page.setLinkLost(true);
  clockAt(page, '2026-01-02T12:00:00Z');
  page.server.answers.set(PULSE, null);
  page.setLinkLost(false);
  await page.clock.advance(1000);
  assert.ok(page.window.solMoves.current(), 'the new day is being read');
  page.history.back();
  await page.clock.advance(1000);
  assert.strictEqual(page.location.pathname, '/app/body/');
  assert.ok(page.view('body'));
});

asyncCase('new day: a link lost while it is read ends it without a word, and the return starts it again', async () => {
  const page = await keptOvernight('home', { hosted: true });
  page.server.answers.set(PULSE, null);
  page.setLinkLost(false);
  let state = null;
  page.describeView().then((said) => { state = said; });
  await page.clock.advance(400);
  page.setLinkLost(true);
  await page.clock.advance(400);
  assert.strictEqual(state, 'content', 'the app isn\'t left waiting');
  assert.deepStrictEqual([page.notice(), page.wanted.size, page.window.solMoves.current()], [null, 0, null]);
  assert.strictEqual(page.window.__views.home.disposes, 0);
  page.answerAll({ pulse: { n: 4 } });
  page.setLinkLost(false);
  await page.clock.advance(400);
  assert.strictEqual(page.window.__views.home.draws.at(-1).n, 4);
});

asyncCase('new day: a journal that is another build by morning is never loaded without a press', async () => {
  const stale = {
    'the page knows': (page) => page.setBuildChanged(true),
    'its code says so': (page) => {
      page.window.prepareView = () => Promise.reject(Object.assign(new Error('gone'), { reason: 'build' }));
    }
  };
  for (const [how, change] of Object.entries(stale)) {
    const page = await keptOvernight('home', { hosted: true });
    change(page);
    page.setLinkLost(false);
    let state = null;
    page.describeView().then((said) => { state = said; });
    await page.clock.advance(20000);
    assert.strictEqual(state, 'content', how);
    assert.deepStrictEqual([page.record.assigned, page.record.reloads], [[], []], how);
    assert.strictEqual(page.window.__views.home.disposes, 0, how);
    assert.strictEqual(page.notice().getAttribute('data-kind'), 'failed', `${how}: yesterday isn't passed off as today`);
    page.pressNotice('try again');
    await page.clock.advance(1000);
    assert.strictEqual(page.record.assigned.length + page.record.reloads.length, 1, `${how}: the press loads it, once`);
  }
});

asyncCase('new day: behind a real lock nothing is read, loaded or said, and the return after it takes the day', async () => {
  const page = await keptOvernight('home', { hosted: true });
  let answer = 'locked';
  page.window.solDashboardLock = { covered: false, beforeNavigation: async () => answer, sameJournal: async () => 'same' };
  const reads = page.server.of(PULSE).length;
  page.setLinkLost(false);
  assert.strictEqual(await page.describeView(), 'content');
  await page.clock.advance(5000);
  assert.strictEqual(page.server.of(PULSE).length, reads);
  assert.deepStrictEqual([page.record.assigned, page.record.reloads, page.notice()], [[], [], null]);
  assert.strictEqual(page.window.__views.home.disposes, 0);
  answer = 'open';
  page.answerAll({ pulse: { n: 5 } });
  page.setLinkLost(true);
  page.setLinkLost(false);
  await page.clock.advance(400);
  assert.strictEqual(page.window.__views.home.draws.at(-1).n, 5);
});

asyncCase('new day: a day the address names, a view of no day, and anything in hand all stay', async () => {
  const field = (page, props) => {
    const input = page.document.createElement('input');
    Object.assign(input, { defaultValue: '', value: '', defaultChecked: false, checked: false }, props);
    page.main().appendChild(input);
  };
  const inHand = {
    'a form': (page) => page.main().appendChild(page.document.createElement('form')),
    'typed text': (page) => field(page, { value: 'half a' }),
    'a ticked box': (page) => field(page, { checked: true }),
    'a dialog': (page) => {
      const dialog = page.document.createElement('div');
      dialog.setAttribute('data-convey-active-dialog', '');
      page.document.body.appendChild(dialog);
    },
    'a move of the owner\'s': (page) => {
      page.server.answers.set(DAY, null);
      page.window.solRouter.navigate('/app/memories/20260102');
    }
  };
  for (const [what, hold] of Object.entries(inHand)) {
    const page = await keptOvernight();
    hold(page);
    page.setLinkLost(false);
    await page.clock.advance(1000);
    assert.deepStrictEqual([page.window.__views.home.mounts, page.window.__views.home.disposes], [1, 0], what);
  }
  const untouched = await keptOvernight();
  field(untouched, { defaultValue: 'as it came', value: 'as it came' });
  untouched.setLinkLost(false);
  await untouched.clock.advance(1000);
  assert.strictEqual(untouched.window.__views.home.mounts, 2);

  const dated = makePage({ pathname: '/app/activities/20260101' });
  clockAt(dated, '2026-01-01T12:00:00Z');
  dated.answerAll();
  dated.server.answers.set('/app/activities/api/day/20260101', dated.server.json({ day: '20260101' }));
  await dated.boot('activities');
  dated.setLinkLost(true);
  assert.strictEqual(dated.location.pathname, '/app/activities/20260101');
  clockAt(dated, '2026-01-02T12:00:00Z');
  const asked = dated.server.of('/app/activities/api/day/20260101').length;
  dated.setLinkLost(false);
  await dated.clock.advance(1000);
  assert.strictEqual(dated.window.__views.activities.mounts, 1);
  assert.strictEqual(dated.server.of('/app/activities/api/day/20260101').length, asked);

  // Body at its own address does take it. Activities puts its day there.
  for (const [name, mounts] of [['body', 2], ['activities', 1]]) {
    const page = await keptOvernight(name);
    page.setLinkLost(false);
    await page.clock.advance(1000);
    assert.strictEqual(page.window.__views[name].mounts, mounts, name);
  }
  const week = await keptOvernight();
  week.location.set('/app/home/week/20260101');
  week.setLinkLost(false);
  await week.clock.advance(1000);
  assert.strictEqual(week.window.__views.home.mounts, 1);

  const other = await keptOvernight('speakers');
  other.setLinkLost(false);
  await other.clock.advance(1000);
  assert.strictEqual(other.window.__views.speakers.mounts, 1);
});

asyncCase('move: a staged view keeps its day, address and state until the next one is read', async () => {
  const page = await stagedPage();
  const next = '/app/body/api/day/20260103';
  page.server.answers.set(next, null);
  page.window.solRouter.navigate('/app/body/20260103');
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/body/20260102');
  assert.strictEqual(page.window.SolViews.current().state, 'content');
  assert.strictEqual(page.window.__bodyCtx.route.day, '20260102');
  page.server.answers.set(next, page.server.json({ day: '20260103' }));
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/body/20260103');
  assert.strictEqual(page.window.__bodyCtx.route.day, '20260103');
  assert.deepStrictEqual(page.window.__views.body.draws, ['20260102', '20260103']);
  assert.strictEqual(page.window.__views.body.mounts, 1);
  assert.strictEqual(page.server.of(next).length, 1);
});

asyncCase('move: a view\'s own move writes its entry when it draws, and one that fails names what it was', async () => {
  const page = await stagedPage();
  const { move } = page.window.__bodyCtx;
  const url = '/app/body/20260102?range=year';
  const go = (label) => move(url, { label }, async (own) => {
    const answer = await own.read('/app/body/api/year');
    if (own.commit()) page.window.__drawn = answer.n;
  });
  const entries = page.history.entries.length;
  page.server.answers.set('/app/body/api/year', (call) => call.respond(500, '{}', { 'content-type': 'application/json' }));
  assert.strictEqual(await go('2026'), 'failed');
  assert.strictEqual(page.location.search, '');
  await page.clock.advance(200);
  assert.strictEqual(page.notice().querySelector('p').textContent, 'couldn\'t open 2026');
  page.server.answers.set('/app/body/api/year', page.server.json({ n: 7 }));
  page.pressNotice('try again');
  await page.clock.advance(50);
  assert.strictEqual(page.window.__drawn, 7);
  assert.strictEqual(page.location.search, '?range=year');
  assert.strictEqual(page.history.entries.length, entries + 1);
  assert.strictEqual(page.window.__bodyCtx.route.search, '?range=year');
  // One nothing came of is not an entry.
  assert.strictEqual(await move('/app/body/20260102?range=week', {}, async () => {}), 'cancelled');
  assert.strictEqual(page.history.entries.length, entries + 1);
});

// ---- a change the lost link stopped

asyncCase('change: on a known loss nothing is sent, the caller hears not_sent, and the owner is told where they pressed', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  const { window } = page;
  page.setLinkLost(true);
  const change = (send) => send().then(() => null, (error) => window.writeOutcome(error));
  const sends = {
    apiJson: () => window.apiJson('/app/x/api/save', { method: 'POST', body: '{}' }),
    fetch: () => window.fetch('/app/x/api/save', { method: 'DELETE' })
  };
  for (const [why, send] of Object.entries(sends)) {
    // Nobody pressed anything, so there is a line and no dialog.
    assert.strictEqual(await change(send), 'not_sent', why);
    assert.strictEqual(page.wanted.size, 0, why);
    assert.strictEqual(page.notice().getAttribute('data-kind'), 'unsaved', why);
    await page.clock.advance(200);
    page.pressNotice('close');
    page.later(2000);
    // The owner's own press gets the dialog, which says it when it goes.
    page.document.dispatchEvent({ type: 'click', target: page.document.getElementById('app-rail').querySelector('a') });
    assert.strictEqual(await change(send), 'not_sent', why);
    assert.strictEqual(page.wanted.size, 1, why);
    const [entry] = page.wanted;
    assert.strictEqual(entry.stopped, true, why);
    assert.strictEqual(page.notice(), null, why);
    page.wanted.clear();
    entry.onReturn();
    assert.strictEqual(page.notice().getAttribute('data-kind'), 'unsaved', why);
    await page.clock.advance(200);
    page.pressNotice('close');
    page.later(2000);
  }
  assert.strictEqual(page.server.of('/app/x/api/save').length, 0);
  // One that finds its own place again, and the PIN, are sent.
  window.apiJson('/app/x/api/upload', { method: 'POST', body: '{}', resumes: true }).catch(() => {});
  window.fetch('/app/x/api/upload', { method: 'PUT', body: 'x', resumes: true }).catch(() => {});
  window.fetch('/api/dashboard-lock/verify', { method: 'POST', body: '{}' }).catch(() => {});
  await page.clock.advance(50);
  assert.strictEqual(page.server.of('/app/x/api/upload').length, 2);
  assert.strictEqual(page.server.of('/api/dashboard-lock/verify').length, 1);
  assert.strictEqual(page.notice(), null);
  // Nothing that was stopped goes out by itself.
  page.setLinkLost(false);
  await page.clock.advance(60000);
  assert.strictEqual(page.server.of('/app/x/api/save').length, 0);
});

asyncCase('change: a move pressed over a change that just failed to go stays put when the link returns', async () => {
  const page = await heldMove();
  page.window.solMoves.current().end('cancelled');
  page.setLinkLost(true);
  await page.window.apiJson('/app/x/api/save', { method: 'POST', body: '{}' }).catch(() => {});
  page.server.answers.set(DAY, dayAnswer('20260102'));
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(3000);
  page.setLinkLost(false);
  await page.clock.advance(400);
  assertHomeStands(page, 'the edit is still on the screen');
  // Pressed again, it goes.
  page.window.solRouter.navigate('/app/memories/20260102');
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
});

// ---- transitions and prefetch

asyncCase('transition: the swap waits for what the next view needs, and runs once it is here', async () => {
  const page = makePage({ transitions: true });
  page.answerAll();
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  page.server.answers.set('/app/transcripts/api/day/20260101', () => {});
  await page.boot('home');
  page.click('/app/memories/');
  await page.clock.advance(5000);
  assert.ok(page.main().querySelector('.home'), 'the old view stays while the read is out');
  assert.strictEqual(page.record.transitions, 0);
  page.server.pending('/app/transcripts/api/day/20260101').forEach((call) => dayAnswer('20260101')(call));
  await page.clock.advance(50);
  assert.ok(page.main().querySelector('.tr'));
  assert.strictEqual(page.record.transitions, 1);
  assert.deepStrictEqual(page.window.__views.memories.draws, ['20260101']);
});

asyncCase('prefetch: pressing or hovering on a rail entry fetches its code, never its data', async () => {
  const page = makePage();
  page.answerAll();
  page.server.answers.set('/t/transcripts.js', (call) => call.respond(200, ''));
  page.server.answers.set('/t/date-nav.css', (call) => call.respond(200, ''));
  await page.boot('home');
  const before = page.server.calls.length;
  const rail = page.link('/app/memories/');
  page.document.dispatchEvent({ type: 'pointerover', target: rail });
  await page.clock.advance(50);
  assert.strictEqual(page.server.calls.length, before, 'a pass over the rail asks for nothing');
  await page.clock.advance(100);
  const asked = page.server.calls.slice(before).map((call) => call.url);
  assert.deepStrictEqual(asked.sort(), ['/app/memories/workspace', '/t/date-nav.css', '/t/transcripts.js']);
  page.document.dispatchEvent({ type: 'pointerdown', target: rail });
  await page.clock.advance(150);
  assert.strictEqual(page.server.calls.length, before + 3, 'once per view');
  page.document.dispatchEvent({ type: 'pointerdown', target: page.link('/app/settings/') });
  await page.clock.advance(150);
  assert.strictEqual(page.server.calls.length, before + 3, 'another view\'s code is its own page\'s');
  assert.ok(!page.server.calls.some((call) => call.url.includes('/api/') && call.url !== '/api/shell' && call.url !== '/api/streams/labels' && call.url !== '/app/home/api/pulse'));
  assert.ok(page.window.solRouter.held().fragments <= 2, 'one fragment per pilot view at most');
});

asyncCase('prefetch: a page that has learned of a new build fetches nothing ahead, and its press loads the page', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  page.setBuildChanged(true);
  const before = page.server.calls.length;
  const rail = page.link('/app/memories/');
  page.document.dispatchEvent({ type: 'pointerover', target: rail });
  page.document.dispatchEvent({ type: 'pointerdown', target: rail });
  await page.clock.advance(300);
  assert.ok(page.server.calls.length === before, `nothing is asked ahead by the old build's names (${page.server.calls.slice(before).map((c) => c.url)})`);
  page.click('/app/memories/');
  await page.clock.advance(50);
  assert.deepStrictEqual(page.record.assigned, ['/app/memories/'], 'the press loads the page from the new build');
});

// ---- a first arrival, a superseded move and what the store keeps

// Every mount, with the address the page had when it ran.
function recordMounts(page) {
  const seen = [];
  const views = page.window.SolViews;
  const mount = views.mount;
  views.mount = function (name, options) {
    seen.push([name, page.location.pathname]);
    return mount.call(this, name, options);
  };
  return seen;
}

// Each mount ran at an address of its own view.
function assertOwnAddresses(seen) {
  for (const [name, at] of seen) {
    assert.ok(at === `/app/${name}/` || at.startsWith(`/app/${name}/`), `${name} mounted at ${at}`);
  }
}

// A view transition that runs its callback in a later frame, as a browser
// does. `frame()` runs the ones waiting; skipping one runs it at once.
function heldTransitions(page) {
  const waiting = [];
  page.document.startViewTransition = (update) => {
    page.record.transitions += 1;
    let go;
    const gate = new Promise((resolve) => { go = resolve; });
    const done = gate.then(update);
    waiting.push(go);
    return { updateCallbackDone: done, ready: done, finished: done, skipTransition() { page.record.skipped += 1; go(); } };
  };
  return {
    waiting: () => waiting.length,
    frame() { waiting.splice(0).forEach((go) => go()); },
  };
}

// A fragment that waits for the test, answered by `release()`.
function heldFragment(page, url) {
  const calls = [];
  page.server.answers.set(url, (call) => { calls.push(call); });
  return {
    calls,
    release(index = calls.length - 1) { page.server.html(FRAGMENTS[url])(calls[index]); },
    fail(index = calls.length - 1, status = 500) { calls[index].respond(status, 'no'); },
  };
}

asyncCase('first arrival: a press then a click reads the fragment once, and the record keeps only its text', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  const fragment = heldFragment(page, '/app/memories/workspace');
  await page.boot('home');
  const seen = recordMounts(page);
  page.document.dispatchEvent({ type: 'pointerdown', target: page.link('/app/memories/') });
  page.click('/app/memories/');
  await page.clock.advance(100);
  assert.strictEqual(fragment.calls.length, 1, 'the move waits on the press\'s read rather than asking again');
  fragment.release();
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.server.of('/app/memories/workspace').length, 1, 'one fragment read for the arrival');
  assert.deepStrictEqual(seen, [['memories', '/app/memories/20260101']]);
  assert.deepStrictEqual(Array.from(page.window.solRouter.held().records), ['text', 'text'], 'no read or promise is kept once it has answered');
});

asyncCase('first arrival: a move with nothing fetched ahead fetches the view\'s code beside its fragment, once a page, again after a failure', async () => {
  const code = (page) => page.server.calls.filter((call) => call.url === '/t/transcripts.js' || call.url === '/t/date-nav.css').map((call) => call.url);
  const answerCode = (page) => {
    page.server.answers.set('/t/transcripts.js', (call) => call.respond(200, ''));
    page.server.answers.set('/t/date-nav.css', (call) => call.respond(200, ''));
  };
  // A click, no press first: the code is asked for at the move, with the
  // fragment and the first read, before the fragment has answered.
  {
    const page = makePage();
    page.answerAll();
    answerDays(page);
    answerCode(page);
    page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
    const fragment = heldFragment(page, '/app/memories/workspace');
    await page.boot('home');
    page.click('/app/memories/');
    await page.clock.advance(50);
    assert.ok(fragment.calls.length === 1, 'the fragment is asked for');
    assert.ok(page.server.of('/app/transcripts/api/day/20260101').length === 1, 'the first read starts at the move');
    assert.deepStrictEqual(code(page).sort(), ['/t/date-nav.css', '/t/transcripts.js'], 'the code starts with them');
    fragment.release();
    await page.clock.advance(400);
    assert.ok(page.view('memories'), 'the view mounts');
    assert.ok(page.server.of('/app/memories/workspace').length === 1, 'one fragment read');
    // A later arrival: the fragment is kept and the code was fetched; nothing is asked again.
    page.click('/app/home/');
    await page.clock.advance(400);
    page.click('/app/memories/');
    await page.clock.advance(400);
    assert.ok(page.view('memories'), 'back on memories');
    assert.ok(code(page).length === 2, `a later arrival fetches no code (${code(page).join(', ')})`);
  }
  // A press first: its fetch took the fragment and the code; the move adds none.
  {
    const page = makePage();
    page.answerAll();
    answerDays(page);
    answerCode(page);
    page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
    const fragment = heldFragment(page, '/app/memories/workspace');
    await page.boot('home');
    page.document.dispatchEvent({ type: 'pointerdown', target: page.link('/app/memories/') });
    page.click('/app/memories/');
    await page.clock.advance(50);
    assert.ok(code(page).length === 2, `each file once (${code(page).join(', ')})`);
    fragment.release();
    await page.clock.advance(400);
    assert.ok(page.view('memories'), 'the view mounts');
  }
  // A move superseded before its fragment answers runs none of the code it
  // fetched, and a second one fetches nothing more.
  {
    const page = makePage();
    page.answerAll();
    answerDays(page);
    answerCode(page);
    page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
    const fragment = heldFragment(page, '/app/memories/workspace');
    await page.boot('home');
    page.click('/app/memories/');
    await page.clock.advance(50);
    page.click('/app/more/');
    await page.clock.advance(400);
    fragment.release();
    await page.clock.advance(400);
    assert.ok(page.view('more'), 'the newer move\'s view is on the page');
    assert.ok(!page.window.SolViews.registered('memories'), 'the superseded view\'s script never ran');
    const second = heldFragment(page, '/app/memories/workspace');
    page.click('/app/memories/');
    await page.clock.advance(50);
    page.click('/app/home/');
    await page.clock.advance(400);
    second.release();
    await page.clock.advance(400);
    assert.ok(code(page).length === 2, `each file fetched once for the page (${code(page).join(', ')})`);
  }
  // A code fetch that fails: the view still mounts (its script element asks
  // for itself), and the next move without the code fetches it again.
  {
    const page = makePage();
    page.answerAll();
    answerDays(page);
    page.server.answers.set('/t/transcripts.js', (call) => call.respond(503, 'no'));
    page.server.answers.set('/t/date-nav.css', (call) => call.respond(200, ''));
    page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
    const fragment = heldFragment(page, '/app/memories/workspace');
    await page.boot('home');
    page.click('/app/memories/');
    await page.clock.advance(50);
    page.click('/app/home/');
    await page.clock.advance(400);
    fragment.release();
    await page.clock.advance(400);
    assert.ok(page.server.of('/t/transcripts.js').length === 1, 'fetched once, and it failed');
    page.server.answers.set('/t/transcripts.js', (call) => call.respond(200, ''));
    const again = heldFragment(page, '/app/memories/workspace');
    page.click('/app/memories/');
    await page.clock.advance(50);
    assert.ok(page.server.of('/t/transcripts.js').length === 2, 'a failed address is fetched again');
    again.release();
    await page.clock.advance(400);
    assert.ok(page.view('memories'), 'the view mounts');
  }
});

asyncCase('first arrival: a press whose read fails, or never answers usefully, still mounts the view', async () => {
  for (const failure of ['status', 'transport', 'redirect-like']) {
    const page = makePage();
    page.answerAll();
    answerDays(page);
    page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
    const fragment = heldFragment(page, '/app/memories/workspace');
    await page.boot('home');
    page.document.dispatchEvent({ type: 'pointerdown', target: page.link('/app/memories/') });
    page.click('/app/memories/');
    await page.clock.advance(100);
    if (failure === 'status') fragment.fail(0, 500);
    else if (failure === 'transport') fragment.calls[0].failTransport();
    else fragment.fail(0, 404);
    await page.clock.advance(100);
    assert.strictEqual(fragment.calls.length, 2, `${failure}: the move asks for the fragment itself`);
    fragment.release(1);
    await page.clock.advance(400);
    assert.ok(page.view('memories'), `${failure}: mounted`);
    assert.strictEqual(page.window.__views.memories.mounts, 1);
    assert.deepStrictEqual(Array.from(page.window.solRouter.held().records), ['text', 'text'], `${failure}: the failed read left nothing`);
  }
});

asyncCase('first arrival: a press on one view and a click on another reads the clicked view\'s own fragment', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  const body = heldFragment(page, '/app/body/workspace');
  await page.boot('home');
  page.document.dispatchEvent({ type: 'pointerdown', target: page.link('/app/body/') });
  page.click('/app/memories/');
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.server.of('/app/memories/workspace').length, 1);
  // The press's read answers late, and is not kept.
  body.release();
  await page.clock.advance(100);
  assert.strictEqual(page.window.solRouter.held().fragments, 2, 'home and memories only');
  assert.strictEqual(page.window.__views.body.mounts, 0);
});

asyncCase('first arrival: a press\'s read failing late never takes away a fragment a mount kept since', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  const fragment = heldFragment(page, '/app/memories/workspace');
  await page.boot('home');
  // Pressed, then another view opened, so the press's record is dropped.
  page.document.dispatchEvent({ type: 'pointerdown', target: page.link('/app/memories/') });
  page.click('/app/more/');
  await page.clock.advance(400);
  page.click('/app/memories/');
  await page.clock.advance(100);
  fragment.release(1);
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  fragment.fail(0, 500);
  await page.clock.advance(100);
  page.click('/app/home/');
  await page.clock.advance(400);
  page.click('/app/memories/');
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(fragment.calls.length, 2, 'the kept fragment is used again, not asked for');
});

asyncCase('superseded: with view transitions, a move placed after a newer one changes nothing', async () => {
  const page = makePage({ transitions: true });
  page.answerAll();
  answerDays(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  await page.boot('home');
  const frames = heldTransitions(page);
  const seen = recordMounts(page);
  page.click('/app/memories/');
  await page.clock.advance(400);
  assert.strictEqual(frames.waiting(), 1, 'the swap is checked and waits for its frame');
  assert.ok(page.view('home'));
  // The newer move skips the waiting transition, which runs the old swap.
  page.click('/app/body/');
  await page.clock.advance(400);
  frames.frame();
  await page.clock.advance(400);
  assert.ok(page.view('body'));
  assert.strictEqual(page.location.pathname, '/app/body/');
  assert.strictEqual(page.window.__views.memories.mounts, 0, 'the superseded view never mounts');
  assert.strictEqual(page.window.__views.home.disposes, 1, 'home goes once, for the newer view');
  assert.ok(page.record.skipped >= 1);
  assert.deepStrictEqual(seen, [['body', '/app/body/']]);
  assert.ok(page.main().querySelector('.body-shell') && !page.main().querySelector('.tr'));
});

asyncCase('superseded: a view prepared for a move that ended disposes, inserts and mounts nothing', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  await page.boot('home');
  const seen = recordMounts(page);
  const app = page.window.solShellData.apps.find((candidate) => candidate.name === 'memories');
  const controller = new page.window.AbortController();
  const prepared = page.window.prepareView(app, {
    html: FRAGMENTS['/app/memories/workspace'], path: '/app/memories/20260101', signal: controller.signal
  });
  controller.abort();
  await page.clock.advance(400);
  assert.strictEqual(await prepared, null);
  assert.ok(page.view('home'));
  assert.ok(page.main().querySelector('.home'), 'the markup on the page stays');
  assert.strictEqual(page.window.__views.home.disposes, 0);
  assert.deepStrictEqual(seen, []);
});

asyncCase('superseded: a day step made while memories reads its open day keeps its own address', async () => {
  // A newer move that mounts nothing (a day step taken in place) leaves the
  // older move's open-day read running; its answer must not write over the
  // step's address.
  const page = makePage();
  page.answerAll();
  answerDays(page);
  const openDays = [];
  page.server.answers.set('/app/transcripts/api/open-day', (call) => {
    openDays.push(call);
    if (openDays.length === 1) dayAnswer('20260101')(call);
  });
  await page.boot('home');
  page.click('/app/memories/');
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/memories/20260101');
  const seen = recordMounts(page);
  page.click('/app/memories/');
  await page.clock.advance(50);
  assert.strictEqual(openDays.length, 2, 'the undated address reads its day again');
  page.window.solRouter.navigate('/app/memories/20260103');
  await page.clock.advance(50);
  if (!openDays[1].settled) dayAnswer('20260102')(openDays[1]);
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/memories/20260103', 'the late day is not written over the step');
  assert.deepStrictEqual(Array.from(page.window.__views.memories.updates).slice(-1), ['20260103']);
  assert.ok(!page.history.entries.some((entry) => entry.url.includes('/app/memories/20260102')), 'no entry took the late day');
  assert.deepStrictEqual(seen, []);
});

asyncCase('superseded: a back press while memories reads its day gives that move up, and search is as it was', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  answerSearch(page);
  let openDay = null;
  page.server.answers.set('/app/transcripts/api/open-day', (call) => { openDay = call; });
  await page.boot('home');
  page.click('/app/search/');
  await page.clock.advance(400);
  const seen = recordMounts(page);
  const views = page.window.__views.search;
  page.click('/app/memories/');
  await page.clock.advance(50);
  assert.strictEqual(page.location.pathname, '/app/search/', 'search is still the page');
  // It goes on working, so an entry of its own is written.
  page.window.solRouter.viewEntry('push', '/app/search/?q=alpha');
  assert.strictEqual(page.location.search, '?q=alpha');
  await page.history.back();
  await page.clock.advance(50);
  assert.strictEqual(page.window.solMoves.current(), null);
  assert.strictEqual(page.location.pathname + page.location.search, '/app/search/?q=alpha');
  if (!openDay.settled) dayAnswer('20260101')(openDay);
  await page.clock.advance(400);
  assert.ok(page.view('search'));
  assert.strictEqual(page.window.__views.memories.mounts, 0);
  assert.strictEqual(views.disposes, 0);
  assert.ok(!page.history.entries.some((entry) => entry.url.includes('/app/memories/')));
  assert.deepStrictEqual(seen, []);
  // The next back is the view's own again.
  await page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname + page.location.search, '/app/search/');
  assert.ok(page.view('search'));
});

asyncCase('superseded: across quick moves, back presses and open-day reads, every mount runs at its own address', async () => {
  const page = makePage({ transitions: true });
  page.answerAll();
  answerDays(page);
  answerBody(page);
  answerSearch(page);
  const openDays = [];
  page.server.answers.set('/app/transcripts/api/open-day', (call) => { openDays.push(call); });
  await page.boot('home');
  const frames = heldTransitions(page);
  const seen = recordMounts(page);
  const answerOpenDays = () => openDays.filter((call) => !call.settled).forEach((call) => dayAnswer('20260101')(call));
  const steps = [
    () => page.click('/app/memories/'),
    () => page.click('/app/body/'),
    () => frames.frame(),
    () => page.click('/app/search/'),
    () => frames.frame(),
    () => page.click('/app/memories/'),
    () => page.history.back(),
    answerOpenDays,
    () => frames.frame(),
    () => page.click('/app/more/'),
    () => frames.frame(),
    () => page.click('/app/memories/'),
    answerOpenDays,
    () => page.history.back(),
    () => frames.frame(),
    () => page.click('/app/memories/'),
    answerOpenDays,
    () => frames.frame(),
    () => page.history.back(),
    () => page.history.forward(),
    answerOpenDays,
    () => frames.frame(),
  ];
  for (const step of steps) {
    await step();
    await page.clock.advance(120);
  }
  for (let i = 0; i < 4; i += 1) {
    answerOpenDays();
    frames.frame();
    await page.clock.advance(400);
  }
  assert.ok(seen.length >= 3, `views mounted along the way: ${JSON.stringify(seen)}`);
  assertOwnAddresses(seen);
  const now = page.window.SolViews.current();
  assert.ok(now && page.location.pathname.startsWith(`/app/${now.name}/`), 'the view on the page is the address\'s');
  assert.deepStrictEqual(page.record.assigned, []);
});

asyncCase('failed move: an answer that can\'t be used leaves the view, its address and its work, says so, and try again starts over', async () => {
  const open = '/app/transcripts/api/open-day';
  const day = '/app/transcripts/api/day/20260101';
  const fragment = '/app/memories/workspace';
  const json = { 'content-type': 'application/json' };
  const broken = {
    'the day to open can\'t be read': [open, (call) => call.respond(500, 'no')],
    'there is no day to open': [open, (call) => call.respond(200, '{}', json)],
    'the markup can\'t be read': [fragment, (call) => call.respond(500, 'no')],
    'the day answers 500': [day, (call) => call.respond(500, '{}', json)],
    'the day answers 404': [day, (call) => call.respond(404, '{"error":"no such day"}', json)],
    'the day answers with a page': [day, (call) => call.respond(200, '<!doctype html><p>sign in</p>', { 'content-type': 'text/html' })],
    'the day answers with nothing': [day, (call) => call.respond(200, '', json)],
    'the day answers null': [day, (call) => call.respond(200, 'null', json)]
  };
  for (const [why, [address, answer]] of Object.entries(broken)) {
    const page = makePage();
    page.answerAll();
    answerDays(page);
    answerSearch(page);
    page.server.answers.set(open, page.server.json({ day: '20260101' }));
    await page.boot('home');
    page.window.solRouter.navigate('/app/search/?q=alpha');
    await page.clock.advance(400);
    const search = page.window.__views.search;
    const entries = page.history.entries.length;
    const right = page.server.answers.get(address);
    page.server.answers.set(address, answer);
    page.click('/app/memories/');
    await page.clock.advance(15000);
    assert.ok(page.view('search'), why);
    assert.strictEqual(search.disposes, 0, why);
    assert.strictEqual(page.location.pathname + page.location.search, '/app/search/?q=alpha', why);
    assert.strictEqual(page.history.entries.length, entries, why);
    assert.strictEqual(page.window.__views.memories.mounts, 0, why);
    assert.deepStrictEqual([page.record.assigned, page.record.reloads], [[], []], why);
    assert.strictEqual(page.notice().getAttribute('data-kind'), 'failed', why);
    // A connect has nothing to put right: the view that is there is fine.
    page.setConnected(false);
    page.setConnected(true);
    await page.clock.advance(400);
    assert.ok(page.view('search'), why);
    page.server.answers.set(address, right);
    page.pressNotice('try again');
    assert.strictEqual(page.notice(), null, why);
    await page.clock.advance(400);
    assert.ok(page.view('memories'), why);
    assert.strictEqual(page.location.pathname, '/app/memories/20260101', why);
    assert.deepStrictEqual(page.window.__views.memories.draws, ['20260101'], why);
    assert.strictEqual(search.disposes, 1, why);
  }
});

asyncCase('store: the last failure per key is plain fields, never an error object', async () => {
  const page = makePage();
  page.answerAll();
  page.server.answers.set('/app/home/api/broken', (call) => call.respond(500, '{"error":"no"}', { 'content-type': 'application/json' }));
  const controller = page.window.SolStore.createAbort();
  const reads = page.window.SolStore.scope(controller.signal);
  await reads.read('/app/home/api/broken').catch(() => {});
  const cut = page.window.SolStore.createAbort();
  const cutReads = page.window.SolStore.scope(cut.signal);
  cutReads.read('/app/home/api/never');
  await flush();
  cut.abort();
  await flush();
  for (const url of ['/app/home/api/broken', '/app/home/api/never']) {
    const entry = page.window.SolStore.last(url);
    assert.ok(entry && entry.error, url + ' failed');
    assert.deepStrictEqual(Object.keys(entry.error).sort(), ['message', 'name', 'status'], url);
    for (const value of Object.values(entry.error)) {
      assert.ok(value === null || ['string', 'number'].includes(typeof value), url + ': plain fields only');
    }
  }
  assert.strictEqual(page.window.SolStore.last('/app/home/api/broken').error.status, 500);
  assert.strictEqual(page.window.SolStore.last('/app/home/api/never').error.name, 'AbortError');
});

asyncCase('store: an older read that settles last leaves the newer one on record', async () => {
  for (const older of ['answers', 'fails']) {
    const page = makePage({ pathname: '/app/entities/' });
    const reads = page.window.SolStore.scope(page.window.SolStore.createAbort().signal);
    const url = '/app/x/api/state';
    const type = { 'content-type': 'application/json' };
    let own = null;
    reads.read(url, { fresh: true }).then((value) => { own = value; }, (error) => { own = error.status; });
    const second = reads.read(url, { fresh: true });
    await flush();
    const [first, newer] = page.server.of(url);
    newer.respond(200, '{"n":2}', type);
    await second;
    first.respond(older === 'answers' ? 200 : 500, '{"n":1}', type);
    await flush();
    assert.deepStrictEqual(own, older === 'answers' ? { n: 1 } : 500, 'the older caller still gets its own answer');
    const entry = page.window.SolStore.last(url);
    assert.deepStrictEqual(entry.result, { n: 2 }, `the newer answer stays when the older ${older}`);
    assert.strictEqual(entry.error, null);
  }
});

// A host whose fetch doesn't stop on an abort can still answer, or fail, after
// the view has gone. Either way it says nothing about the view that is there now.
asyncCase('store: what lands after its view has gone is not kept, answer or failure', async () => {
  for (const kind of ['read', 'fetch']) {
    for (const ending of ['answers', 'fails']) {
      for (const before of [null, { n: 1 }]) {
        const page = makePage({ pathname: '/app/entities/' });
        const url = '/app/x/api/state';
        const waiting = [];
        const ask = () => new Promise((resolve, reject) => waiting.push({ resolve, reject }));
        page.window.apiJson = ask;
        page.window.fetch = ask;
        const abort = page.window.SolStore.createAbort();
        const scope = page.window.SolStore.scope(abort.signal);
        if (before) {
          const kept = scope.read(url);
          waiting.shift().resolve(before);
          await kept;
        }
        scope[kind](url, kind === 'read' ? { fresh: true } : undefined);
        abort.abort();
        if (ending === 'answers') waiting.shift().resolve({ status: 200 });
        else waiting.shift().reject(new TypeError('Failed to fetch'));
        await flush();
        const label = `${kind} ${ending}, ${before ? 'with an answer' : 'nothing'} on record`;
        assert.deepStrictEqual(page.window.SolStore.last(url)?.result ?? null, before, label);
        assert.strictEqual(page.window.SolStore.last(url)?.error ?? null, null, label);
      }
    }
  }
});

asyncCase('store: a read the view\'s end cut off is still on record as cut off', async () => {
  const page = makePage({ pathname: '/app/entities/' });
  const abort = page.window.SolStore.createAbort();
  const scope = page.window.SolStore.scope(abort.signal);
  scope.read('/app/x/api/read');
  scope.fetch('/app/x/api/fetch');
  await flush();
  abort.abort();
  await flush();
  assert.strictEqual(page.window.SolStore.last('/app/x/api/read').error.name, 'AbortError');
  assert.strictEqual(page.window.SolStore.last('/app/x/api/fetch').error.name, 'AbortError');
});

asyncCase('scripts: a view script that has loaded keeps no listener, so it keeps nothing it was read from', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  await page.boot('home');
  page.click('/app/memories/');
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  const scripts = page.document.head.children.filter((node) => node.tagName === 'SCRIPT' && node.hasAttribute('src'));
  assert.ok(scripts.length >= 2, 'home\'s and memories\' code stay in the head');
  for (const node of scripts) {
    assert.strictEqual(node.listenerCount(), 0, `${node.getAttribute('src')} keeps no listener`);
  }
});

asyncCase('scripts: a view\'s file that arrives broken, cut short or empty is asked for again, past the browser\'s cache', async () => {
  const code = VIEW_CODE['/t/transcripts.js'];
  for (const broken of ['window.half = (function () {', '']) {
    const page = makePage();
    page.answerAll();
    answerDays(page);
    await page.boot('home');
    const askedAgain = () => page.server.of('/t/transcripts.js').filter((call) => call.cache === 'reload').length;
    const draft = page.document.createElement('input');
    page.main().appendChild(draft);
    draft.value = 'half a thought';
    VIEW_CODE['/t/transcripts.js'] = broken;
    try {
      page.window.solRouter.navigate('/app/memories/20260101');
      await page.clock.advance(3000);
      assert.strictEqual(page.notice().getAttribute('data-kind'), 'failed');
      assert.strictEqual(askedAgain(), 0);
      // Still broken: the owner can go on trying.
      page.server.answers.set('/t/transcripts.js', (call) => call.respond(200, broken));
      page.pressNotice('try again');
      await page.clock.advance(3000);
      assert.strictEqual(page.notice().getAttribute('data-kind'), 'failed');
      assert.strictEqual(askedAgain(), 1);
      VIEW_CODE['/t/transcripts.js'] = code;
      page.pressNotice('try again');
      await page.clock.advance(3000);
    } finally {
      VIEW_CODE['/t/transcripts.js'] = code;
    }
    assert.ok(page.view('memories'), 'mended, it opens');
    assert.strictEqual(askedAgain(), 2);
    assert.strictEqual(draft.value, 'half a thought');
    assert.deepStrictEqual([page.record.assigned, page.record.reloads], [[], []]);
    // From here on it is kept, as any view's is.
    page.click('/app/home/');
    await page.clock.advance(1000);
    page.window.solRouter.navigate('/app/memories/20260101');
    await page.clock.advance(1000);
    assert.strictEqual(askedAgain(), 2);
  }
});

asyncCase('scripts: a script past its bound that loads late still counts as run, so try again loads the page', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  // A view off the contract whose script never answers within the bound.
  page.server.answers.set('/app/settings/workspace', page.server.html('<div class="settings"><h2>settings</h2></div><script src="/s/slow.js"></script>'));
  const held = [];
  const inserted = page.document.inserted;
  page.document.inserted = (node) => {
    if (node.tagName === 'SCRIPT' && node.getAttribute('src') === '/s/slow.js') { held.push(node); return; }
    inserted(node);
  };
  const mounting = page.window.mountWorkspaceFragment('/app/settings/workspace', { appName: 'settings' }).catch(() => {});
  await page.clock.advance(61000);
  await mounting;
  // The fragment's own element is reported when the markup goes in; the
  // clone that runs is the last one in.
  const clone = held[held.length - 1];
  assert.ok(clone && clone.hasAttribute('src'), 'the script went into the page');
  const retry = page.main().querySelector('.surface-state-retry');
  assert.ok(retry, 'the error state, with try again');
  // It loads after all: its code ran, and it keeps no listener once it has.
  clone.dispatchEvent({ type: 'load' });
  assert.strictEqual(clone.listenerCount(), 0);
  const asked = page.server.of('/app/settings/workspace').length;
  retry.click();
  await page.clock.advance(100);
  assert.strictEqual(page.record.reloads.length, 1, 'try again loads the page rather than run the script twice');
  assert.strictEqual(page.server.of('/app/settings/workspace').length, asked, 'the fragment is not run again');
});

asyncCase('leaks: a hundred switches and fifty day steps leave the page as the first switch did', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  // The code a move fetches into the cache is answered, as the journal does.
  page.server.answers.set('/t/transcripts.js', (call) => call.respond(200, ''));
  page.server.answers.set('/t/date-nav.css', (call) => call.respond(200, ''));
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
  await page.boot('home');
  const cycle = async () => {
    page.click('/app/memories/');
    await page.clock.advance(400);
    page.window.solRouter.navigate('/app/memories/20260102');
    await page.clock.advance(400);
    page.click('/app/home/');
    await page.clock.advance(400);
  };
  await cycle();
  await page.clock.advance(15000);
  const first = { ...footprint(page), router: page.window.solRouter.held().fragments, head: page.document.head.children.length };
  for (let i = 0; i < 49; i += 1) await cycle();
  await page.clock.advance(15000);
  const last = { ...footprint(page), router: page.window.solRouter.held().fragments, head: page.document.head.children.length };
  assert.deepStrictEqual(last, first);
  assert.ok(page.window.solRouter.held().scrolls <= 50, 'the scroll memory is bounded');
  assert.deepStrictEqual(page.window.__scriptErrors, []);
});

// ---- a press while a move's view transition runs

// A transition in its two phases, as a browser runs it: the callback waits
// for a frame (`frame()`), then the animation runs until `finish()`. A skip
// runs the callback at once and ends the animation.
function phasedTransitions(page) {
  const running = [];
  page.document.startViewTransition = (update) => {
    page.record.transitions += 1;
    let go;
    let end;
    const gate = new Promise((resolve) => { go = resolve; });
    const animated = new Promise((resolve) => { end = resolve; });
    const updateCallbackDone = gate.then(update);
    const finished = Promise.all([updateCallbackDone, animated]).then(() => {});
    const entry = { go, end, skipped: false };
    running.push(entry);
    return {
      updateCallbackDone, ready: updateCallbackDone, finished,
      skipTransition() { page.record.skipped += 1; entry.skipped = true; go(); end(); },
    };
  };
  return {
    running: () => running.length,
    frame() { running.forEach((entry) => entry.go()); },
    finish() { running.splice(0).forEach((entry) => { entry.go(); entry.end(); }); },
  };
}

// A pointer event as the page gets it: the window's capture listeners first,
// then the document's.
function pointer(page, type, target, pointerId = 1) {
  const event = { type, pointerId, target, button: 0, defaultPrevented: false, preventDefault() { this.defaultPrevented = true; } };
  page.window.dispatchEvent(event);
  page.document.dispatchEvent(event);
  return event;
}

// An ordinary tap: down, up, then the click the browser makes of it.
function tap(page, href, pointerId = 1) {
  pointer(page, 'pointerdown', page.link(href), pointerId);
  pointer(page, 'pointerup', page.link(href), pointerId);
  return page.click(href);
}

// The move put focus on the view's heading or its workspace, never the body.
function assertViewFocus(page, label) {
  const active = page.document.activeElement;
  assert.ok(active && active !== page.document.body, `${label}: focus is not on the body`);
  assert.ok(active === page.main() || (/^H[12]$/.test(active.tagName) && page.main().contains(active)), `${label}: focus is on ${active.tagName}`);
}

function answerOpenDay(page) {
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
}

asyncCase('press: a tap animates its move, and the transition runs to its end', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  answerOpenDay(page);
  await page.boot('home');
  const phases = phasedTransitions(page);
  tap(page, '/app/memories/');
  await page.clock.advance(400);
  assert.strictEqual(page.record.transitions, 1, 'one transition for the tap');
  phases.frame();
  await page.clock.advance(400);
  phases.finish();
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.record.skipped, 0, 'nothing cut it short');
  assertViewFocus(page, 'after the tap');
});

asyncCase('press: a press during the transition ends it, so the tap reaches its link', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  answerOpenDay(page);
  await page.boot('home');
  const phases = phasedTransitions(page);
  const root = page.document.documentElement;
  // In the callback's frame: the browser sends the press to the root.
  tap(page, '/app/memories/');
  await page.clock.advance(400);
  assert.strictEqual(phases.running(), 1);
  assert.ok(page.view('home'), 'the move waits for its frame');
  pointer(page, 'pointerdown', root);
  assert.strictEqual(page.record.skipped, 1, 'the press ends the transition');
  await page.clock.advance(400);
  assert.ok(page.view('memories'), 'the view is placed at once');
  pointer(page, 'pointerup', root);
  // In the animation, after the move has focused the view: the press ends
  // it, and the tap's click reaches the link it was on.
  tap(page, '/app/home/', 2);
  await page.clock.advance(400);
  phases.frame();
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  assertViewFocus(page, 'home placed');
  pointer(page, 'pointerdown', root, 3);
  assert.strictEqual(page.record.skipped, 2, 'a press in the animation ends it too');
  pointer(page, 'pointerup', root, 3);
  page.click('/app/more/');
  await page.clock.advance(400);
  phases.finish();
  await page.clock.advance(400);
  assert.ok(page.view('more'));
  assert.strictEqual(page.location.pathname, '/app/more/', 'the page ends at the second link');
  assertViewFocus(page, 'more placed');
  await page.history.back();
  await page.clock.advance(400);
  phases.finish();
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/home/', 'back returns to the first view');
  assert.ok(page.view('home'));
});

asyncCase('press: a move made while a press is down doesn\'t animate, and a press that ends lets moves animate again', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  answerOpenDay(page);
  await page.boot('home');
  const phases = phasedTransitions(page);
  // A finger already down on the dock when the move swaps.
  page.click('/app/memories/');
  pointer(page, 'pointerdown', page.link('/app/map/'));
  await page.clock.advance(400);
  assert.strictEqual(page.record.transitions, 0, 'no transition while the press is down');
  assert.ok(page.view('memories'));
  pointer(page, 'pointerup', page.link('/app/map/'));
  tap(page, '/app/home/', 2);
  await page.clock.advance(400);
  assert.strictEqual(page.record.transitions, 1, 'released, the next move animates');
  phases.finish();
  await page.clock.advance(400);
  // A press that became a scroll ends with a cancel.
  pointer(page, 'pointerdown', page.main(), 3);
  pointer(page, 'pointercancel', page.main(), 3);
  tap(page, '/app/memories/', 4);
  await page.clock.advance(400);
  assert.strictEqual(page.record.transitions, 2, 'a cancelled press is over');
  phases.finish();
  await page.clock.advance(400);
  // A release the page never saw counts for a second, no longer.
  pointer(page, 'pointerdown', page.main(), 5);
  const RealDate = page.window.Date;
  page.window.Date = class extends RealDate { static now() { return RealDate.now() + 1500; } };
  try {
    page.click('/app/home/');
    await page.clock.advance(400);
  } finally {
    page.window.Date = RealDate;
  }
  assert.strictEqual(page.record.transitions, 3, 'a press held past a second no longer stops transitions');
  phases.finish();
  await page.clock.advance(400);
  assert.ok(page.view('home'));
});

asyncCase('press: a scroll put down during the transition ends it and changes nothing else', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  answerOpenDay(page);
  await page.boot('home');
  const phases = phasedTransitions(page);
  tap(page, '/app/memories/');
  await page.clock.advance(400);
  phases.frame();
  await page.clock.advance(50);
  const down = pointer(page, 'pointerdown', page.document.documentElement, 2);
  pointer(page, 'pointercancel', page.document.documentElement, 2);
  assert.strictEqual(page.record.skipped, 1);
  assert.ok(!down.defaultPrevented, 'the press itself is left alone, so the page scrolls');
  await page.clock.advance(400);
  assert.ok(page.view('memories'));
  assert.strictEqual(page.location.pathname, '/app/memories/20260101');
  assertViewFocus(page, 'after the scroll press');
  assert.deepStrictEqual(page.window.__scriptErrors, []);
  assert.deepStrictEqual(page.window.__consoleErrors, []);
});

asyncCase('press: a mousedown on the root during a transition, or for a press that ended one, keeps focus', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  answerOpenDay(page);
  await page.boot('home');
  const phases = phasedTransitions(page);
  const root = page.document.documentElement;
  tap(page, '/app/memories/');
  await page.clock.advance(400);
  phases.frame();
  await page.clock.advance(400);
  assertViewFocus(page, 'placed');
  // An engine that sends the tap's mousedown to the root while the
  // transition runs: the mousedown takes nothing.
  assert.ok(pointer(page, 'mousedown', root).defaultPrevented, 'a mousedown on the root during a transition is held');
  assert.ok(!pointer(page, 'mousedown', page.link('/app/more/')).defaultPrevented, 'a mousedown on a link is the link\'s');
  // One that keeps the root as the tap's target after the press ended it.
  pointer(page, 'pointerdown', root, 2);
  assert.strictEqual(page.record.skipped, 1);
  await page.clock.advance(50);
  assert.ok(pointer(page, 'mousedown', root, 2).defaultPrevented, 'the press\'s own mousedown is held too');
  pointer(page, 'pointerup', root, 2);
  assertViewFocus(page, 'after the lost tap');
  // Outside both, the root's mousedown is the browser's.
  const RealDate = page.window.Date;
  page.window.Date = class extends RealDate { static now() { return RealDate.now() + 1500; } };
  try {
    assert.ok(!pointer(page, 'mousedown', root, 3).defaultPrevented, 'no transition, no hold');
  } finally {
    page.window.Date = RealDate;
  }
});

// ---- sources and support: the management group's first contract views

function bootAllViews(page) {
  page.answerAll();
  answerDays(page);
  answerBody(page);
  answerActivities(page);
  answerMap(page);
  answerSearch(page);
  page.server.answers.set('/app/transcripts/api/open-day', page.server.json({ day: '20260101' }));
}

const CONTRACT_HREFS = ['/app/home/', '/app/memories/', '/app/more/', '/app/body/', '/app/activities/', '/app/map/', '/app/search/', '/app/entities/', '/app/speakers/'];

asyncCase('sources: to and from every other contract view in the page, its declared reads started at the move and taken once, its arrival focus on the workspace', async () => {
  const page = makePage();
  bootAllViews(page);
  await page.boot('home');
  const others = [...CONTRACT_HREFS, '/app/support/'];
  for (const href of others) {
    const before = page.server.of('/app/network/api/clients').length;
    const beforePlaud = page.server.of('/app/settings/api/plaud').length;
    const beforeGranola = page.server.of('/app/settings/api/granola').length;
    const beforeGarmin = page.server.of('/app/settings/api/garmin').length;
    page.click('/app/sources/');
    await page.clock.advance(400);
    assert.ok(page.view('sources'), `sources in the page (before ${href})`);
    assert.strictEqual(page.server.of('/app/network/api/clients').length, before + 1, 'one read of the clients a move');
    assert.strictEqual(page.server.of('/app/settings/api/plaud').length, beforePlaud + 1, 'one read of plaud a move');
    assert.strictEqual(page.server.of('/app/settings/api/granola').length, beforeGranola + 1, 'one read of granola a move');
    assert.strictEqual(page.server.of('/app/settings/api/garmin').length, beforeGarmin + 1, 'one read of garmin a move');
    const active = page.document.activeElement;
    assert.ok(active === page.main(), `focus on the workspace: the heading sources draws is passed over (it is on ${active && active.tagName})`);
    assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'sources');
    page.click(href);
    await page.clock.advance(400);
    const name = href.split('/')[2];
    assert.ok(page.view(name), `${name} in the page`);
  }
  assert.deepStrictEqual(page.record.assigned, [], 'no page load either way');
  assert.strictEqual(page.window.__views.sources.mounts, others.length);
  assert.strictEqual(page.window.__views.sources.disposes, others.length);
  assert.deepStrictEqual(page.window.__scriptErrors, []);
});

asyncCase('support: to and from every other contract view in the page, its arrival focus on the heading it ships', async () => {
  const page = makePage();
  bootAllViews(page);
  await page.boot('home');
  const others = [...CONTRACT_HREFS, '/app/sources/'];
  for (const href of others) {
    page.click('/app/support/');
    await page.clock.advance(400);
    assert.ok(page.view('support'), `support in the page (before ${href})`);
    const active = page.document.activeElement;
    assert.ok(active && active.tagName === 'H1' && page.main().contains(active), `focus on support's heading (it is on ${active && active.tagName})`);
    assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'support');
    page.click(href);
    await page.clock.advance(400);
    const name = href.split('/')[2];
    assert.ok(page.view(name), `${name} in the page`);
  }
  assert.deepStrictEqual(page.record.assigned, [], 'no page load either way');
  assert.strictEqual(page.window.__views.support.mounts, others.length);
  assert.strictEqual(page.window.__views.support.disposes, others.length);
  assert.deepStrictEqual(page.window.__scriptErrors, []);
});

asyncCase('sources and support: between each other, back and forward stay in the page; health from sources and support from settings are page loads', async () => {
  const page = makePage();
  bootAllViews(page);
  await page.boot('home');
  page.click('/app/sources/');
  await page.clock.advance(400);
  page.click('/app/support/');
  await page.clock.advance(400);
  assert.ok(page.view('support'), 'sources → support');
  page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('sources'), 'back to sources');
  page.history.forward();
  await page.clock.advance(400);
  assert.ok(page.view('support'), 'forward to support');
  page.history.back();
  await page.clock.advance(400);
  page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('home'), 'back to home');
  assert.deepStrictEqual(page.record.assigned, [], 'all in the page');
  page.history.forward();
  await page.clock.advance(400);
  assert.ok(page.view('sources'));
  await page.loads('/app/health/');

  const settings = makePage({ pathname: '/app/settings/' });
  settings.answerAll();
  await settings.boot('settings');
  await settings.loads('/app/support/', () => settings.window.solRouter.navigate('/app/support/'));
  assert.deepStrictEqual(settings.window.__scriptErrors, []);
});

// ---- network: the management group's third contract view

asyncCase('network: to and from every other contract view in the page, its two first reads started at the move and taken once, its arrival focus on the workspace', async () => {
  const page = makePage();
  bootAllViews(page);
  await page.boot('home');
  const others = [...CONTRACT_HREFS, '/app/sources/', '/app/support/'];
  for (const href of others) {
    const before = [page.server.of('/app/network/api/state').length, page.server.of('/app/network/api/clients').length];
    page.click('/app/network/');
    await page.clock.advance(400);
    assert.ok(page.view('network'), `network in the page (before ${href})`);
    assert.ok(page.server.of('/app/network/api/state').length === before[0] + 1, 'one read of the state a move');
    assert.ok(page.server.of('/app/network/api/clients').length === before[1] + 1, 'one read of the devices a move');
    const active = page.document.activeElement;
    assert.ok(active === page.main(), `focus on the workspace, never on "devices" (it is on ${active && active.tagName})`);
    assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'network');
    page.click(href);
    await page.clock.advance(400);
    const name = href.split('/')[2];
    assert.ok(page.view(name), `${name} in the page`);
  }
  assert.deepStrictEqual(page.record.assigned, [], 'no page load either way');
  assert.ok(page.window.__views.network.mounts === others.length && page.window.__views.network.disposes === others.length);
  assert.deepStrictEqual(page.window.__scriptErrors, []);
});

asyncCase('network: a #devices arrival lands on the devices heading after the router has placed the view; a back to it keeps the router\'s focus', async () => {
  const page = makePage();
  bootAllViews(page);
  await page.boot('home');
  page.window.solRouter.navigate('/app/network/#devices');
  await page.clock.advance(400);
  assert.ok(page.view('network'), 'network in the page');
  let active = page.document.activeElement;
  assert.ok(active && active.id === 'devices', `focus on the devices heading (it is on ${active && (active.id || active.tagName)})`);
  page.click('/app/sources/');
  await page.clock.advance(400);
  page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('network'), 'back to network');
  active = page.document.activeElement;
  assert.ok(active === page.main(), `a back focuses the workspace and keeps its scroll (it is on ${active && (active.id || active.tagName)})`);
  assert.deepStrictEqual(page.window.__views.network.arrivals, ['push', 'pop']);
  assert.deepStrictEqual(page.record.assigned, [], 'all in the page');
});

asyncCase('network: a back or forward onto a ?pair= entry stays in the page and opens nothing; settings and health stay page loads', async () => {
  const page = makePage({ pathname: '/app/network/' });
  bootAllViews(page);
  page.history.replaceState(page.history.state, '', '/app/network/?pair=phone');
  await page.boot('network');
  assert.ok(page.window.__views.network.pairStarts === 1, 'the first view opens it');
  page.click('/app/sources/');
  await page.clock.advance(400);
  page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('network'), 'back onto ?pair= is in the page');
  page.history.forward();
  await page.clock.advance(400);
  page.history.back();
  await page.clock.advance(400);
  assert.ok(page.window.__views.network.pairStarts === 1, 'no in-page arrival opens it');
  assert.deepStrictEqual(page.record.assigned, [], 'all in the page');
  await page.loads('/app/settings/');
  const health = makePage({ pathname: '/app/health/' });
  health.answerAll();
  await health.boot('health');
  await health.loads('/app/network/#devices', () => health.window.solRouter.navigate('/app/network/#devices'));
  for (const href of ['/app/link/', '/app/devices']) {
    await page.loads(href, () => page.window.solRouter.navigate(href));
  }
  assert.deepStrictEqual(page.window.__scriptErrors, []);
});

// ---- how a view arrived, and a view that asks to be arrived at on <main>

asyncCase('arrival: null on the first view, push for a link, pop for a back or forward, replace for the same address again', async () => {
  const page = makePage();
  bootAllViews(page);
  await page.boot('home');
  assert.ok(page.window.solRouter.arrival() === null, 'the page\'s first view');
  page.click('/app/support/');
  await page.clock.advance(400);
  assert.ok(page.view('support') && page.window.solRouter.arrival() === 'push', 'a link is a push');
  page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('home') && page.window.solRouter.arrival() === 'pop', 'a back is a pop');
  page.history.forward();
  await page.clock.advance(400);
  assert.ok(page.view('support') && page.window.solRouter.arrival() === 'pop', 'a forward is a pop');
  page.click('/app/support/');
  await page.clock.advance(400);
  assert.ok(page.view('support') && page.window.solRouter.arrival() === 'replace', 'the same address again is a replace');
  assert.deepStrictEqual(page.record.assigned, [], 'all in the page');
  assert.deepStrictEqual(page.window.__scriptErrors, []);
});

asyncCase('router: a view clearing its hash after a fragment navigation keeps that entry\'s scroll for a back', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  page.click('/app/more/');
  await page.clock.advance(400);
  assert.ok(page.view('more'));
  // A link to the same path with a hash is the browser's: a new entry with no state, then popstate.
  page.history.hash('#memories/x');
  await page.clock.advance(10);
  // The view reads the hash and clears it from the address through its own replace.
  page.window.solRouter.viewEntry('replace', '/app/more/');
  const id = page.history.state?.solRoute?.id || null;
  assert.ok(id !== null, 'the cleared entry has an id');
  assert.ok(page.window.solRouter.held().entryId === id, 'the router adopts the id it wrote');
  page.window.scrollY = 310;
  page.click('/app/home/');
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  assert.strictEqual(page.window.scrollY, 0, 'a new view starts at the top');
  page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('more'));
  assert.strictEqual(page.window.scrollY, 310, 'the back lands where that entry was left');
  assert.deepStrictEqual(page.record.assigned, [], 'all in the page');
});

asyncCase('router: a replace on an entry that has an id keeps it', async () => {
  const page = makePage();
  page.answerAll();
  await page.boot('home');
  page.click('/app/more/');
  await page.clock.advance(400);
  const before = page.window.solRouter.held().entryId;
  assert.ok(before && page.history.state?.solRoute?.id === before);
  page.window.solRouter.viewEntry('replace', '/app/more/?x=1');
  assert.ok(page.window.solRouter.held().entryId === before, 'the router keeps its id');
  assert.ok(page.history.state?.solRoute?.id === before, 'the entry keeps its id');
  assert.ok(page.history.state?.solRoute?.owner === 'router', 'and its owner');
});

asyncCase('arrival focus: a view whose root says data-arrival-focus="main" lands on the workspace though it ships a heading', async () => {
  const page = makePage();
  bootAllViews(page);
  page.server.answers.set('/app/support/workspace', page.server.html(
    FRAGMENTS['/app/support/workspace'].replace('<div class="support-workspace">', '<div class="support-workspace" data-arrival-focus="main">')));
  await page.boot('home');
  page.click('/app/support/');
  await page.clock.advance(400);
  assert.ok(page.view('support'), 'support in the page');
  const active = page.document.activeElement;
  assert.ok(active === page.main(), `focus on the workspace, not the shipped heading (it is on ${active && active.tagName})`);
  assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'support');
  page.click('/app/home/');
  await page.clock.advance(400);
  const home = page.document.activeElement;
  assert.ok(home && home !== page.document.body, 'the next view is focused as it always is');
  assert.deepStrictEqual(page.window.__scriptErrors, []);
});

// ---- agents: the management group's fourth contract view

asyncCase('agents: to and from every other contract view in the page, its two first reads started at the move and taken once, its arrival focus on the workspace', async () => {
  const page = makePage();
  bootAllViews(page);
  await page.boot('home');
  const others = [...CONTRACT_HREFS, '/app/sources/', '/app/support/', '/app/network/'];
  for (const href of others) {
    const before = [page.server.of('/app/agents/api/state').length, page.server.of('/app/agents/api/memories').length];
    page.click('/app/agents/');
    await page.clock.advance(400);
    assert.ok(page.view('agents'), `agents in the page (before ${href})`);
    assert.ok(page.server.of('/app/agents/api/state').length === before[0] + 1, 'one read of the state a move');
    assert.ok(page.server.of('/app/agents/api/memories').length === before[1] + 1, 'one read of the memory summary a move');
    const active = page.document.activeElement;
    assert.ok(active === page.main(), `focus on the workspace (it is on ${active && active.tagName})`);
    assert.strictEqual(page.document.getElementById('view-announcer').textContent, 'agents');
    page.click(href);
    await page.clock.advance(400);
    const name = href.split('/')[2];
    assert.ok(page.view(name), `${name} in the page`);
  }
  assert.deepStrictEqual(page.record.assigned, [], 'no page load either way');
  assert.ok(page.window.__views.agents.mounts === others.length && page.window.__views.agents.disposes === others.length);
  assert.deepStrictEqual(page.window.__scriptErrors, []);
});

asyncCase('agents: a #memories arrival opens it and clears the hash, keeping the entry\'s id and scroll for a back', async () => {
  const page = makePage();
  bootAllViews(page);
  await page.boot('home');
  page.window.solRouter.navigate('/app/agents/#memories/m1');
  await page.clock.advance(400);
  assert.ok(page.view('agents'), 'agents in the page');
  assert.deepStrictEqual(page.window.__views.agents.opened, ['m1']);
  assert.strictEqual(page.location.hash, '', 'the hash is cleared');
  const route = page.history.state && page.history.state.solRoute;
  assert.ok(route && route.id === page.window.solRouter.held().entryId && route.owner === 'router', 'the entry keeps the router\'s id and owner');
  page.window.scrollY = 260;
  page.click('/app/home/');
  await page.clock.advance(400);
  assert.ok(page.view('home'));
  page.history.back();
  await page.clock.advance(400);
  assert.ok(page.view('agents'), 'back to agents in the page');
  assert.strictEqual(page.window.scrollY, 260, 'at the scroll it was left at');
  assert.deepStrictEqual(page.window.__views.agents.opened, ['m1'], 'the cleared entry opens no memory again');
  assert.deepStrictEqual(page.record.assigned, []);
});

asyncCase('agents: its own #memories link is left to the browser and opens in place; settings\' trash and a facet stay page loads', async () => {
  const page = makePage();
  bootAllViews(page);
  await page.boot('home');
  page.click('/app/agents/');
  await page.clock.advance(400);
  const mounts = page.window.__views.agents.mounts;
  const event = page.link('/app/agents/#memories/m2').click();
  assert.ok(!event.defaultPrevented, 'the router leaves a hash on agents\' own path to the browser');
  // The browser's fragment navigation.
  page.history.hash('#memories/m2');
  page.window.dispatchEvent({ type: 'hashchange' });
  await page.clock.advance(50);
  assert.deepStrictEqual(page.window.__views.agents.opened, ['m2'], 'the memory opens in place');
  assert.ok(page.window.__views.agents.mounts === mounts, 'no new mount');
  assert.ok(page.history.state.solRoute.id === page.window.solRouter.held().entryId, 'the cleared entry is the router\'s');
  for (const href of ['/app/settings#trash', '/app/settings/?facet=work']) {
    await page.loads(href);
  }
  page.click('/app/entities/');
  await page.clock.advance(400);
  assert.ok(page.view('entities'), 'an entity is in the page');
});

asyncCase('ownsSubpaths: popstate between a view and its subpath stays mounted in place and updates mountedPath', async () => {
  const page = makePage({ pathname: '/app/home/' });
  bootAllViews(page);
  page.window.solShellData.apps.push({ name: 'notifications', label: 'notifications', workspace_url: '/app/notifications/workspace' });
  page.window.__SOL_ENTRY_TABLE__.views.notifications = {
    contract: true,
    fragment: '/app/notifications/workspace',
    reads: [],
    scripts: [],
    styles: [],
  };
  page.server.answers.set('/app/notifications/workspace', page.server.html('<!-- view-contract --><main id="notices-root" tabindex="-1"></main>'));
  let mounts = 0;
  let disposes = 0;
  const poppedPaths = [];
  page.window.SolViews.register('notifications', {
    ownsSubpaths: true,
    mount(ctx) {
      mounts += 1;
      ctx.on(page.window, 'popstate', () => { poppedPaths.push(page.location.pathname); });
      ctx.ready('content');
      return () => { disposes += 1; };
    },
  });
  await page.boot('home');
  page.window.solRouter.navigate('/app/notifications/');
  await page.clock.advance(400);
  assert.strictEqual(mounts, 1);
  assert.strictEqual(disposes, 0);
  const detailPath = '/app/notifications/' + 'a'.repeat(32);
  page.window.SolViews.current().ctx.history.push(detailPath);
  assert.strictEqual(page.location.pathname, detailPath);
  assert.strictEqual(page.window.solRouter.held().mountedPath, detailPath);
  page.history.back();
  await page.clock.advance(100);
  assert.strictEqual(page.location.pathname, '/app/notifications/');
  assert.strictEqual(page.window.solRouter.held().mountedPath, '/app/notifications/');
  assert.strictEqual(mounts, 1, 'same-view subpath popstate must not remount');
  assert.strictEqual(disposes, 0, 'same-view subpath popstate must not dispose');
  assert.deepStrictEqual(poppedPaths, ['/app/notifications/']);
  page.history.forward();
  await page.clock.advance(100);
  assert.strictEqual(page.location.pathname, detailPath);
  assert.strictEqual(page.window.solRouter.held().mountedPath, detailPath);
  assert.strictEqual(mounts, 1, 'same-view subpath forward must not remount');
  assert.strictEqual(disposes, 0);
  page.history.back();
  await page.clock.advance(100);
  page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/home/');
  assert.strictEqual(disposes, 1, 'popping out to another view disposes notifications normally');
});

// A view that makes its own moves with `ctx.move`, as search, items and year do:
// what is drawn stays until the next answer is here.
const FINDING_CODE = `
    window.SolViews.register('search', {
      mount(ctx) {
        const views = window.__views.search;
        views.mounts += 1;
        const answers = (address) => '/app/search/api/search' + new URL(address, window.location.href).search;
        const draw = (answer) => {
          views.draws.push(answer.q);
          document.getElementById('search-root').textContent = answer.q;
        };
        const go = (address, mode) => ctx.move(address, { mode, label: 'search' }, async (move) => {
          const answer = await move.read(answers(address), { fresh: true });
          if (move.commit()) draw(answer);
        });
        window.__find = (q) => go('/app/search/?q=' + q, 'push');
        ctx.on(window, 'popstate', () => {
          views.pops += 1;
          go(window.location.pathname + window.location.search, 'pop');
        });
        ctx.on(window, 'hashchange', () => { views.hashes = (views.hashes || 0) + 1; });
        ctx.read(answers(window.location.href)).then((answer) => { draw(answer); ctx.ready('content'); });
        return { dispose() { views.disposes += 1; } };
      }
    });`;

async function finding(first) {
  const page = makePage({ pathname: first === 'search' ? '/app/search/?q=alpha' : '/app/home/' });
  page.answerAll({ fragments: {
    '/app/search/workspace': `<section id="journal-search"><h1>search</h1><div id="search-root"></div></section><script>${FINDING_CODE}</script>`,
  } });
  for (const q of ['alpha', 'beta', 'gamma']) {
    page.server.answers.set(`/app/search/api/search?q=${q}`, page.server.json({ q }));
  }
  await page.boot(first);
  if (first !== 'search') page.window.solRouter.navigate('/app/search/?q=alpha');
  await page.clock.advance(400);
  const drawn = () => page.document.getElementById('search-root')?.textContent;
  assert.strictEqual(drawn(), 'alpha');
  const find = async (q) => {
    page.window.__find(q);
    await page.clock.advance(400);
  };
  // What is drawn and the address, which are never of two different places.
  const at = () => `${drawn()} ${page.location.pathname}${page.location.search}`;
  return { page, views: page.window.__views.search, find, at };
}

asyncCase('own moves: what is started before the view\'s own back is drawn starts from the page, and ends on it', async () => {
  const GAMMA = '/app/search/api/search?q=gamma';
  const starts = { 'another search': (page) => page.window.__find('gamma'), 'a link': (page) => page.window.solRouter.navigate('/app/more/') };
  const ends = {
    'cancel': (page) => page.window.solMoves.current().end('cancelled'),
    'back': (page) => page.history.back(),
    'it fails': (page) => page.server.answers.set(GAMMA, (call) => call.respond(500, '{}', { 'content-type': 'application/json' })),
  };
  for (const [what, start] of Object.entries(starts)) {
    for (const [how, end] of Object.entries(ends)) {
      if (what === 'a link' && how === 'it fails') continue;
      const why = `${what}, ${how}`;
      const { page, find, at } = await finding('search');
      await find('beta');
      page.server.answers.set('/app/search/api/search?q=alpha', null);
      page.server.answers.set(GAMMA, null);
      if (what === 'a link') page.server.answers.set('/app/more/workspace', null);
      page.history.back();
      await page.clock.advance(100);
      start(page);
      await page.clock.advance(100);
      assert.ok(page.window.solMoves.current(), `${why}: it is out`);
      await end(page);
      await page.clock.advance(20000);
      assert.strictEqual(at(), 'beta /app/search/?q=beta', why);
      assert.deepStrictEqual(page.record.left, [], `${why}: the journal stays`);
      assert.strictEqual(page.window.history.state.solRoute.at, 1, why);
      page.server.answers.set('/app/search/api/search?q=alpha', page.server.json({ q: 'alpha' }));
      page.history.back();
      await page.clock.advance(400);
      assert.strictEqual(at(), 'alpha /app/search/?q=alpha', `${why}: the entry before is one step away`);
      assert.deepStrictEqual(page.window.__scriptErrors, []);
    }
  }
  const { page, find, at } = await finding('search');
  await find('beta');
  page.server.answers.set('/app/search/api/search?q=alpha', null);
  page.history.back();
  await page.clock.advance(100);
  await find('gamma');
  assert.strictEqual(at(), 'gamma /app/search/?q=gamma');
  page.history.back();
  await page.clock.advance(400);
  assert.strictEqual(at(), 'beta /app/search/?q=beta', 'an entry that was drawn isn\'t lost');
});

asyncCase('move: backs over a link to a part of the page, given up, end on the page that stayed', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  await page.boot('home');
  // What a browser does with a link to a part of the page: an entry without a state.
  page.history.hash('#part');
  await page.clock.advance(10);
  page.window.solRouter.viewEntry('replace', '/app/home/#part');
  page.window.solRouter.navigate('/app/more/');
  await page.clock.advance(400);
  assert.strictEqual(page.location.pathname, '/app/more/');
  page.server.answers.set('/app/home/workspace', null);
  page.server.answers.set('/app/home/api/pulse', null);
  for (let i = 0; i < 2; i += 1) {
    page.history.back();
    await page.clock.advance(100);
  }
  assert.ok(page.window.solMoves.current());
  page.window.solMoves.current().end('cancelled');
  await page.clock.advance(3000);
  assert.strictEqual(page.location.pathname + page.location.hash, '/app/more/');
  assert.strictEqual(page.history.index(), 3);
});

for (const first of ['search', 'home']) {
  const opened = first === 'search' ? 'the page opened on it' : 'it came after another view';
  asyncCase(`own moves: back goes to the view's last entry, and one that fails leaves both where they were (${opened})`, async () => {
    const { page, views, find, at } = await finding(first);
    await find('beta');
    assert.strictEqual(at(), 'beta /app/search/?q=beta');
    page.history.back();
    await page.clock.advance(400);
    assert.strictEqual(at(), 'alpha /app/search/?q=alpha');
    page.history.forward();
    await page.clock.advance(400);
    assert.strictEqual(at(), 'beta /app/search/?q=beta');
    assert.strictEqual(views.pops, 2);

    page.server.answers.set('/app/search/api/search?q=alpha', (call) => call.respond(500, '{}', { 'content-type': 'application/json' }));
    page.history.back();
    await page.clock.advance(20000);
    assert.strictEqual(at(), 'beta /app/search/?q=beta', 'the address goes back to what is drawn');
    assert.strictEqual(page.notice()?.getAttribute('data-kind'), 'failed');
    assert.strictEqual(views.pops, 3, 'putting the address back is no move of the view\'s');
    assert.strictEqual(views.mounts, 1);
    assert.deepStrictEqual(page.record.assigned, []);
    assert.deepStrictEqual(page.window.__scriptErrors, []);
  });

  asyncCase(`own moves: a back that gives up a held one stays on what is drawn (${opened})`, async () => {
    const { page, views, find, at } = await finding(first);
    await find('beta');
    page.server.answers.set('/app/search/api/search?q=gamma', null);
    await find('gamma');
    assert.strictEqual(at(), 'beta /app/search/?q=beta', 'gamma is still being read');
    const reads = page.server.of('/app/search/api/search?q=alpha').length;
    page.history.back();
    await page.clock.advance(3000);
    assert.strictEqual(at(), 'beta /app/search/?q=beta');
    assert.strictEqual(views.pops, 0, 'the view isn\'t told of a back that only gave up the move');
    assert.strictEqual(page.server.of('/app/search/api/search?q=alpha').length, reads);
    // A browser tells of a changed hash after the back it came with, and by the
    // last one the page's own address is up again.
    page.window.dispatchEvent({ type: 'hashchange' });
    assert.strictEqual(views.hashes, undefined, 'nor of a hash that changed with it');
    page.history.back();
    await page.clock.advance(400);
    assert.strictEqual(at(), 'alpha /app/search/?q=alpha', 'the next one goes back');
    assert.deepStrictEqual(page.window.__scriptErrors, []);
  });
}

asyncCase('own moves: several backs before the first is drawn, given up or failed, leave the page where it was', async () => {
  const failing = (call) => call.respond(500, '{}', { 'content-type': 'application/json' });
  for (const backs of [2, 3]) {
    for (const fails of [false, true]) {
      const { page, find, at } = await finding('home');
      await find('beta');
      await find('gamma');
      const reads = ['/app/search/api/search?q=beta', '/app/search/api/search?q=alpha', '/app/home/api/pulse'];
      reads.forEach((read) => page.server.answers.set(read, null));
      if (fails) page.server.answers.set(reads[backs - 1], failing);
      for (let i = 0; i < backs; i += 1) {
        page.history.back();
        await page.clock.advance(100);
      }
      if (!fails) page.window.solMoves.current().end('cancelled');
      await page.clock.advance(20000);
      const why = `${backs} backs, ${fails ? 'failed' : 'given up'}`;
      assert.strictEqual(at(), 'gamma /app/search/?q=gamma', why);
      page.server.answers.set(reads[0], page.server.json({ q: 'beta' }));
      page.history.back();
      await page.clock.advance(400);
      assert.strictEqual(at(), 'beta /app/search/?q=beta', `${why}: the next one is one step`);
      assert.deepStrictEqual(page.window.__scriptErrors, []);
    }
  }
});

asyncCase('own moves: a view isn\'t told of a back to another view, and stays whole until that one is here', async () => {
  const { page, views, find, at } = await finding('home');
  page.server.answers.set('/app/home/api/pulse', null);
  page.history.back();
  await page.clock.advance(10);
  page.window.dispatchEvent({ type: 'hashchange' });
  await page.clock.advance(3000);
  assert.strictEqual(page.document.getElementById('search-root').textContent, 'alpha');
  assert.deepStrictEqual([views.pops, views.hashes, views.disposes], [0, undefined, 0]);
  page.server.of('/app/home/api/pulse').at(-1).respond(200, '{"n":2}', { 'content-type': 'application/json' });
  await page.clock.advance(400);
  assert.strictEqual(views.disposes, 1);
  assert.ok(page.view('home'));
  assert.strictEqual(page.location.pathname, '/app/home/');

  page.server.answers.set('/app/home/api/pulse', page.server.json({ n: 3 }));
  page.history.forward();
  await page.clock.advance(400);
  assert.strictEqual(at(), 'alpha /app/search/?q=alpha');
  await find('beta');
  page.history.back();
  await page.clock.advance(400);
  page.window.dispatchEvent({ type: 'hashchange' });
  assert.deepStrictEqual([views.pops, views.hashes], [1, 1], 'its own entries and hashes it hears of');
  assert.deepStrictEqual(page.record.assigned, []);
  assert.deepStrictEqual(page.window.__scriptErrors, []);
});

// ---- places: where the owner was, and the way back from a link

// Three views that keep a place, as `ctx.keep` says. What each would keep and
// whether it holds the owner is the test's to set; what it is opened with is on
// record. A row is as far down as its `data-top` says.
const KEEPERS = ['support', 'sources', 'agents'];
const keeperMarkup = (name) => `<div class="keeper"><h1>${name}</h1>`
  + `<article data-place="${name}:a" data-top="100"><button data-place-part="open" id="${name}-a">a</button></article>`
  + `<article data-place="${name}:b" data-top="900"><button data-place-part="open" id="${name}-b">b</button>`
  + '<a href="/app/sources/?item=7">an item</a><a href="/app/agents/?about=3">an agent</a><a href="/app/support/?ticket=9">a ticket</a>'
  + `<a href="/app/${name}/?open=1">itself</a><a href="/app/${name}/">all of them</a><a href="/app/${name}/one">one of them</a><a href="/app/settings/?tab=2">settings</a></article></div>`
  + `<script>window.SolViews.register('${name}', {
      needs: (route) => { const k = window.__kept.${name}; k.needs.push(route.place); return k.wait; },
      mount(ctx) {
        const k = window.__kept.${name};
        k.places.push(ctx.place);
        k.addresses.push(location.pathname + location.search);
        k.ctx = ctx;
        k.draws?.();
        if (k.throws) throw new Error('no view');
        if (!k.keepsNothing) ctx.keep({ restoring: k.restoring, save: (about) => { k.saves += 1; k.told?.push(about); return typeof k.save === 'function' ? k.save(about) : k.save; }, blocks: () => k.blocks });
        ctx.on(window, 'popstate', () => k.heard?.push(location.pathname + location.search));
        ctx.on(window, 'hashchange', () => k.heard?.push('hash'));
        ctx.ready(k.fails ? 'error' : 'content');
        return () => { k.disposes += 1; };
      }
    });</script>`;

async function keeperPage(name = 'support', query = '', options = {}) {
  const page = makePage({ pathname: `/app/${name}/${query}`, ...options });
  const keepers = [...new Set([...KEEPERS, name, ...(options.keepers || [])])];
  page.answerAll({ fragments: Object.fromEntries(keepers.map((name) => [`/app/${name}/workspace`, keeperMarkup(name)])) });
  page.window.__kept = Object.fromEntries(keepers.map((name) => [name, {
    needs: [], places: [], addresses: [], saves: 0, disposes: 0, save: {}, blocks: null, wait: undefined, fails: false
  }]));
  page.kept = page.window.__kept;
  page.returns = [];
  page.window.SolReturn = { render(slot, to) { slot.detour = to; if (slot.id === 'view-return') page.returns.push(to); } };
  page.asked = [];
  if (!options.dialogs?.includes('question.js')) {
    // As question.js: one at a time, and a step in the page ends it with no answer.
    let open = false;
    page.window.SolQuestion = {
      ask: (question) => {
        if (open || question.signal?.aborted) return Promise.resolve(null);
        open = true;
        const at = page.location.href;
        return new Promise((resolve) => {
          const said = Object.assign({ answer: (yes) => done(yes), done: false }, question);
          const done = (yes) => {
            if (said.done) return;
            said.done = true;
            open = false;
            page.window.removeEventListener('popstate', leave);
            page.window.removeEventListener('hashchange', onHash);
            resolve(page.location.href === at ? yes : null);
          };
          const leave = () => done(null);
          const onHash = () => { if (page.location.href !== at) leave(); };
          page.window.addEventListener('popstate', leave);
          page.window.addEventListener('hashchange', onHash);
          question.signal?.addEventListener('abort', leave, { once: true });
          page.asked.push(said);
        });
      }
    };
  }
  page.answer = async (yes) => { page.asked.at(-1).answer(yes); await page.clock.advance(50); };
  page.menu = async (name) => {
    const link = page.document.getElementById('app-rail').querySelector(`a[data-app-name="${name}"]`);
    assert.ok(link.click().defaultPrevented, `the page takes the menu's ${name}`);
    await page.clock.advance(50);
  };
  page.press = async (href) => { page.click(href); await page.clock.advance(50); };
  page.back = async () => { page.history.back(); await page.clock.advance(50); };
  page.address = () => page.location.pathname + page.location.search;
  // The page's own layout: rows stand where they say, and the page scrolls.
  FakeNode.prototype.getBoundingClientRect ??= function rect() {
    const top = Number(this.getAttribute('data-top') || 0) - this.ownerDocument.defaultView.scrollY;
    const height = this.hasAttribute('data-top') && !this.hasAttribute('hidden') ? 80 : 0;
    return { top, height, width: height, bottom: top + height };
  };
  page.window.innerHeight = 600;
  page.window.scrollBy = (_x, y) => { page.window.scrollY += y; };
  page.window.getComputedStyle = () => ({ overflowY: 'visible', position: 'static' });
  page.drawers = new Set();
  page.window.MutationObserver = class {
    constructor(fn) { this.fn = fn; }
    observe() { page.drawers.add(this); }
    disconnect() { page.drawers.delete(this); }
  };
  page.drew = () => [...page.drawers].forEach((observer) => observer.fn([]));
  // What happens before the first view is there: hashes pressed, and what the view itself writes.
  (options.pressed || []).forEach((hash) => page.history.hash(hash));
  if (options.write) page.kept[name].draws = () => page.kept[name].ctx.history[options.write](`/app/${name}/${options.write === 'push' ? '?w=1' : page.location.hash}`);
  page.focusOn = (id) => {
    const node = page.document.getElementById(id);
    node.focus();
    page.document.dispatchEvent({ type: 'focusin', target: node });
    return node;
  };
  await page.boot(name);
  return page;
}
const last = (list) => list.at(-1);

asyncCase('places: a late pane adjustment cannot move the page, and input ends restoration', async () => {
  const page = await keeperPage('support');
  const pane = () => page.document.getElementById('support-b');
  pane().setAttribute('data-place-scroll', 'pane');
  pane().scrollTop = 130;
  page.window.scrollY = 182;
  await page.menu('home');
  const frames = new Set();
  page.window.requestAnimationFrame = (fn) => { frames.add(fn); return fn; };
  page.window.cancelAnimationFrame = (fn) => frames.delete(fn);
  await page.menu('support');
  pane().setAttribute('data-place-scroll', 'pane');
  page.window.scrollY = 0;
  pane().scrollTop = 0;
  for (const frame of [...frames]) { frames.delete(frame); frame(); }
  assert.deepStrictEqual([page.window.scrollY, pane().scrollTop], [182, 130]);
  page.drew();
  assert.ok(frames.size);
  page.window.dispatchEvent({ type: 'wheel' });
  page.window.scrollY = 40;
  for (const frame of [...frames]) frame();
  assert.strictEqual(page.window.scrollY, 40);
});

asyncCase('places: the menu opens a view where it was left, with its address, its scroll and its focus', async () => {
  const page = await keeperPage('support', '?ticket=4');
  const { support } = page.kept;
  // The first view is mounted by the page itself, so nothing is asked ahead of it.
  assert.deepStrictEqual([support.places, support.needs], [[null], []], 'a first arrival has no place');
  support.save = { state: { open: ['b'] }, position: { at: 4, of: 7 } };
  page.window.scrollY = 700;
  page.focusOn('support-b');
  await page.menu('home');
  assert.ok(page.view('home'));
  assert.strictEqual(page.window.scrollY, 0);
  await page.menu('support');
  assert.strictEqual(page.address(), '/app/support/?ticket=4');
  assert.deepStrictEqual([last(support.needs), last(support.places)], [{ open: ['b'] }, { open: ['b'] }]);
  assert.notStrictEqual(last(support.needs), last(support.places), 'each gets its own copy');
  assert.strictEqual(page.window.scrollY, 700);
  assert.strictEqual(page.document.activeElement.id, 'support-b');
  assert.strictEqual(page.returns.filter(Boolean).length, 0, 'the menu makes no way back');
  // The dock is the same menu.
  await page.menu('home');
  page.document.getElementById('app-dock').querySelector('a[data-app-name="more"]').click();
  await page.clock.advance(50);
  assert.ok(page.view('more'));
});

asyncCase('places: a row that has moved is found by its name, one drawn late is waited for, and the owner ends that', async () => {
  const page = await keeperPage();
  page.window.scrollY = 850;
  page.focusOn('support-b');
  await page.menu('home');
  await page.menu('support');
  assert.strictEqual(page.window.scrollY, 850);
  const row = page.main().querySelector('[data-place="support:b"]');
  row.setAttribute('data-top', '1400');
  page.drew();
  assert.strictEqual(page.window.scrollY, 1350, 'the row stands where it did on the screen');
  // Folded away it stands nowhere, and it is found again when it unfolds.
  row.setAttribute('hidden', '');
  row.setAttribute('data-top', '0');
  page.drew();
  assert.strictEqual(page.window.scrollY, 1350);
  row.removeAttribute('hidden');
  row.setAttribute('data-top', '1500');
  page.drew();
  assert.strictEqual(page.window.scrollY, 1450);
  page.window.dispatchEvent({ type: 'wheel' });
  row.setAttribute('data-top', '2000');
  page.drew();
  assert.strictEqual(page.window.scrollY, 1450, 'the owner has the page');
  assert.strictEqual(page.drawers.size, 0);
  // The part is gone, so the row itself takes the focus.
  page.focusOn('support-b');
  await page.menu('home');
  page.kept.support.draws = () => page.document.getElementById('support-b').removeAttribute('data-place-part');
  await page.menu('support');
  assert.strictEqual(page.document.activeElement, page.main().querySelector('[data-place="support:b"]'));
  await page.clock.advance(11000);
  assert.strictEqual(page.window.solPlaces.held().following, false, 'and nothing is followed for good');
  page.window.scrollY = 850;
  await page.menu('home');
  page.window.scrollY = 0;
  page.kept.support.draws = () => page.main().walk().forEach((node) => node.removeAttribute?.('data-place'));
  await page.menu('support');
  assert.strictEqual(page.main().querySelector('[data-place="support:b"]'), null);
  assert.strictEqual(page.window.scrollY, 850, 'with none of its rows left, the page is as far down as it was');
});

asyncCase('places: a pending row read can outlast the usual wait, but the owner still ends it', async () => {
  for (const moved of [false, true]) {
    const page = await keeperPage();
    const { support } = page.kept;
    page.focusOn('support-b');
    await page.menu('home');
    let row, answer;
    support.draws = () => {
      row = page.main().querySelector('[data-place="support:b"]');
      row.removeAttribute('data-place');
    };
    support.restoring = () => new Promise(resolve => { answer = resolve; });
    await page.menu('support');
    assert.strictEqual(support.ctx.placeControl.row, 'support:b');
    await page.clock.advance(11000);
    assert.ok(page.window.solPlaces.held().following);
    if (moved) page.window.dispatchEvent({ type: 'wheel' });
    row.setAttribute('data-place', 'support:b');
    page.drew();
    answer();
    await page.clock.advance(50);
    assert.strictEqual(page.document.activeElement?.id === 'support-b', !moved);
    assert.ok(!page.window.solPlaces.held().following);
  }
});

asyncCase('places: of a control that is drawn for each layout, the one that is shown takes the focus', async () => {
  const page = await keeperPage();
  page.window.SolFocus = { isShown: (node) => node.checkVisibility() };
  page.focusOn('support-b');
  await page.menu('home');
  page.kept.support.draws = () => {
    const row = page.main().querySelector('[data-place="support:b"]');
    const other = page.document.createElement('button');
    other.setAttribute('data-place-part', 'open');
    other.setAttribute('hidden', '');
    row.replaceChildren(other, ...row.children);
  };
  await page.menu('support');
  assert.strictEqual(page.main().querySelectorAll('[data-place="support:b"] [data-place-part="open"]').length, 2);
  assert.strictEqual(page.document.activeElement.id, 'support-b');
});

asyncCase('places: a control the owner could see is in sight again when its row has grown, until the owner scrolls', async () => {
  const page = await keeperPage();
  // How far down the control stands when the view is opened again.
  let top = 950;
  const stand = () => page.document.getElementById('support-b').setAttribute('data-top', String(top));
  page.kept.support.draws = stand;
  let shown = 0;
  FakeNode.prototype.scrollIntoView = function scrollIntoView() {
    shown += 1;
    page.window.scrollY = Number(this.getAttribute('data-top')) - 260;
  };
  try {
    stand();
    page.window.scrollY = 850;
    page.focusOn('support-b');
    await page.menu('home');
    await page.menu('support');
    assert.deepStrictEqual([shown, page.window.scrollY], [0, 850], 'one that is in sight stays where it stood');
    page.focusOn('support-b');
    await page.menu('home');
    top = 2400;
    await page.menu('support');
    assert.strictEqual(page.document.activeElement.id, 'support-b');
    assert.strictEqual(page.window.scrollY, 2140);
    page.drew();
    assert.strictEqual(page.window.scrollY, 2140, 'and stays in sight as the view draws');
    page.window.dispatchEvent({ type: 'wheel' });
    page.window.scrollY = 0;
    page.drew();
    assert.strictEqual(page.window.scrollY, 0, 'the owner has the page');
    // The owner had scrolled away from it.
    page.window.scrollY = 850;
    page.focusOn('support-b');
    shown = 0;
    await page.menu('home');
    await page.menu('support');
    assert.strictEqual(page.document.activeElement.id, 'support-b');
    assert.deepStrictEqual([shown, page.window.scrollY], [0, 850], 'one that was out of sight takes the focus and moves nothing');
  } finally {
    delete FakeNode.prototype.scrollIntoView;
  }
});

asyncCase('places: a control that a new line has pushed behind the dock comes back whole, and one that was half covered stays so', async () => {
  const page = await keeperPage();
  // The dock and the room for the ring take the last 72 of the window's 600.
  page.window.getComputedStyle = () => ({ overflowY: 'visible', position: 'static', scrollPaddingBottom: '72px' });
  let top = 1290;
  const stand = () => page.document.getElementById('support-b').setAttribute('data-top', String(top));
  page.kept.support.draws = stand;
  const shown = [];
  FakeNode.prototype.scrollIntoView = function scrollIntoView({ block }) {
    shown.push(block);
    page.window.scrollY = Number(this.getAttribute('data-top')) + (block === 'center' ? -260 : 80 - 528);
  };
  const visit = async ({ before, after }) => {
    top = before;
    stand();
    page.window.scrollY = 850;
    page.focusOn('support-b');
    shown.length = 0;
    await page.menu('home');
    top = after;
    await page.menu('support');
    assert.strictEqual(page.document.activeElement.id, 'support-b');
    return [shown[0] ?? null, page.window.scrollY];
  };
  try {
    assert.deepStrictEqual(await visit({ before: 1290, after: 1290 }), [null, 850], 'whole, and nothing has changed');
    assert.deepStrictEqual(await visit({ before: 1290, after: 1315 }), ['nearest', 867], 'partly behind the dock');
    assert.deepStrictEqual(await visit({ before: 1290, after: 1390 }), ['nearest', 942], 'all of it behind the dock');
    assert.deepStrictEqual(await visit({ before: 1340, after: 1340 }), [null, 850], 'half covered as the owner left');
    assert.deepStrictEqual(await visit({ before: 870, after: 840 }), ['center', 580], 'partly above the window, where a heading can stay put');
  } finally {
    delete FakeNode.prototype.scrollIntoView;
  }
});

asyncCase('places: a control in a box that scrolls comes back in sight in the box, and the page stays', async () => {
  const page = await keeperPage();
  const at = (top, height) => ({ top, height, width: height, bottom: top + height });
  page.document.getElementById('support-b').setAttribute('data-top', '950');
  page.window.scrollY = 850;
  page.focusOn('support-b');
  await page.menu('home');
  let row;
  page.kept.support.draws = () => {
    row = page.main().querySelector('[data-place="support:b"]');
    Object.defineProperties(row, { scrollTop: { value: 0, writable: true }, scrollHeight: { value: 2000 }, clientHeight: { value: 400 } });
    row.getBoundingClientRect = () => at(900 - page.window.scrollY, 400);
    page.document.getElementById('support-b').getBoundingClientRect = () => at(row.getBoundingClientRect().top + 1500 - row.scrollTop, 80);
    page.window.getComputedStyle = (node) => ({ overflowY: node === row ? 'auto' : 'visible', position: 'static' });
  };
  await page.menu('support');
  assert.strictEqual(page.document.activeElement.id, 'support-b');
  assert.deepStrictEqual([page.window.scrollY, row.scrollTop], [850, 1340]);
});

asyncCase('places: pressing the menu for the view on the page leaves it as it is, and today is always today', async () => {
  const page = await keeperPage();
  const entries = page.history.length;
  page.window.scrollY = 300;
  await page.menu('support');
  assert.deepStrictEqual([page.kept.support.places.length, page.window.scrollY, page.history.length], [1, 300, entries]);
  assert.strictEqual(page.window.solPlaces.forMenu('home'), null);
});

asyncCase('places: more pressed in the bar starts over only while the bar has no room for something', async () => {
  const page = await keeperPage('support', '', { keepers: ['more'] });
  const { more } = page.kept;
  let missing = [];
  let again = 0;
  page.window.solShellChrome = Object.assign(page.window.solShellChrome || {}, { dockAside: () => missing });
  page.window.addEventListener('sol-more-again', () => { again += 1; });
  const bar = async () => {
    assert.ok(page.document.getElementById('app-dock').querySelector('a[data-app-name="more"]').click().defaultPrevented);
    await page.clock.advance(50);
  };
  more.save = { state: { filter: 'map' } };
  await page.menu('more');
  page.window.scrollY = 700;
  // Nothing missing: open already, it is left alone. From elsewhere, it is as it was.
  await bar();
  assert.deepStrictEqual([page.window.scrollY, more.places.length, again], [700, 1, 0]);
  await page.menu('support');
  await bar();
  assert.deepStrictEqual([last(more.places), page.window.scrollY, again], [{ filter: 'map' }, 700, 0]);
  // Something missing: it starts over in place, and the history doesn't grow. The rail never does it.
  missing = ['home', 'entities'];
  const entries = page.history.length;
  await bar();
  await bar();
  assert.deepStrictEqual([again, more.places.length, page.history.length], [2, 2, entries]);
  page.window.scrollY = 700;
  await page.menu('more');
  assert.deepStrictEqual([again, page.window.scrollY], [2, 700], 'the rail leaves it as it is');
  await page.menu('support');
  await page.menu('more');
  assert.deepStrictEqual([last(more.places), page.window.scrollY], [{ filter: 'map' }, 700], 'and opens it as it was');
  await page.menu('support');
  await bar();
  assert.deepStrictEqual([last(more.places), page.window.scrollY], [null, 0], 'the bar opens it at its top');
  await page.back();
  assert.ok(page.view('support'), 'one step back');
  // What a back finds is as ever.
  await page.menu('more');
  page.window.scrollY = 500;
  await page.menu('support');
  await page.back();
  assert.deepStrictEqual([last(more.places), page.window.scrollY], [{ filter: 'map' }, 500], 'back finds it as it was left');
});

asyncCase('a move puts the focus on what a view says comes first, and back puts it where it was', async () => {
  const page = await keeperPage('support', '', { keepers: ['more'] });
  page.kept.more.draws = () => {
    const first = page.document.createElement('a');
    first.setAttribute('id', 'today');
    first.setAttribute('data-arrival-focus', 'first');
    page.main().appendChild(first);
  };
  await page.menu('more');
  assert.strictEqual(page.document.activeElement.id, 'today');
  page.focusOn('more-b');
  await page.menu('support');
  await page.back();
  assert.strictEqual(page.document.activeElement.id, 'more-b');
});

asyncCase('places: a review left unfinished is kept while today is open, and today\'s link to it opens it as it was', async () => {
  const page = await keeperPage('home');
  const { home, support } = page.kept;
  await page.press('/app/home/one');
  home.save = { state: { ticked: ['a'] }, unfinished: true };
  await page.menu('support');
  home.save = { state: { side: 'left' } };
  await page.menu('home');
  assert.deepStrictEqual([page.address(), last(home.places)], ['/app/home/', null], 'today is today');
  assert.strictEqual(page.window.solPlaces.held().views.includes('home'), true);
  // A whole page load would end it, so it asks.
  page.click('/app/settings/?tab=2');
  await page.clock.advance(50);
  assert.strictEqual(page.asked.length, 1);
  await page.answer(false);
  // Today comes and goes without taking its place.
  await page.menu('support');
  await page.menu('home');
  await page.press('/app/home/one');
  assert.deepStrictEqual([page.address(), last(home.places)], ['/app/home/one', { ticked: ['a'] }]);
  assert.strictEqual(page.window.solPlaces.held().views.includes('home'), false, 'it is on the page, so there is no older copy');
  assert.strictEqual(page.asked.length, 1, 'nothing was lost on the way');
  // Finished, it is over: the link opens the list afresh.
  home.save = { state: { ticked: [] } };
  await page.menu('support');
  await page.menu('home');
  await page.press('/app/home/one');
  assert.strictEqual(last(home.places), null);
  assert.ok(support.disposes > 0);
});

asyncCase('places: from More, the link to a review left unfinished opens it as it was, and any other view opens it afresh', async () => {
  for (const from of ['more', 'support']) {
    const page = await keeperPage(from, '', { keepers: ['home'] });
    await page.menu('home');
    const { home } = page.kept;
    await page.press('/app/home/one');
    home.save = { state: { ticked: ['a'] }, unfinished: true };
    await page.menu(from);
    assert.strictEqual(JSON.stringify(page.window.solPlaces.unfinished()), JSON.stringify([{ view: 'home', position: null, href: '/app/home/one' }]), from);
    home.save = { state: { side: 'left' } };
    page.window.solRouter.navigate('/app/home/one');
    await page.clock.advance(50);
    assert.deepStrictEqual([page.address(), last(home.places), page.asked.length], ['/app/home/one', from === 'more' ? { ticked: ['a'] } : null, 0], from);
  }
});

// A link on the page itself, where the menu has one to the same address.
async function pressOnPage(page, href) {
  page.main().querySelector(`a[href="${href}"]`).click();
  await page.clock.advance(50);
}

asyncCase('places: today in the menu opens today from its other pages', async () => {
  const page = await keeperPage('home');
  const { home } = page.kept;
  await page.press('/app/home/one');
  await page.menu('home');
  assert.deepStrictEqual([page.address(), last(home.places), page.asked.length], ['/app/home/', null, 0]);
  const mounts = home.places.length;
  await page.menu('home');
  assert.deepStrictEqual([page.address(), home.places.length], ['/app/home/', mounts], 'and leaves today as it is');
  page.window.history.replaceState(page.window.history.state, '', '/app/home');
  await page.menu('home');
  assert.deepStrictEqual([page.address(), home.places.length], ['/app/home', mounts], 'also without its last slash');
  // Work left unfinished on that page is kept, and today's link to it opens it again.
  await page.press('/app/home/one');
  home.save = { state: { ticked: ['a'] }, unfinished: true };
  await page.menu('home');
  assert.deepStrictEqual([page.address(), last(home.places), page.asked.length], ['/app/home/', null, 0]);
  home.save = { state: { side: 'left' } };
  await page.press('/app/home/one');
  assert.deepStrictEqual([page.address(), last(home.places), page.asked.length], ['/app/home/one', { ticked: ['a'] }, 0]);
  // So does a step back from today.
  home.save = { state: { ticked: ['a', 'b'] }, unfinished: true };
  await page.menu('home');
  home.save = {};
  await page.back();
  assert.deepStrictEqual([page.address(), last(home.places)], ['/app/home/one', { ticked: ['a', 'b'] }]);
  // Today going for another view doesn't take the kept page's place, and only a
  // whole page load would lose it.
  home.save = { state: { ticked: ['a', 'b'] }, unfinished: true };
  await page.menu('home');
  home.save = { state: { side: 'right' } };
  assert.strictEqual(page.window.solPlaces.risk({ whole: true }).key, 'whole');
  await page.menu('support');
  assert.strictEqual(page.window.solPlaces.risk({ whole: true }).key, 'whole');
  await page.menu('home');
  assert.deepStrictEqual([page.address(), last(home.places)], ['/app/home/', null]);
  await page.press('/app/home/one');
  assert.deepStrictEqual([page.address(), last(home.places), page.asked.length], ['/app/home/one', { ticked: ['a', 'b'] }, 0]);
  home.save = { state: { ticked: ['a', 'b'] }, unfinished: true };
  // Any other page of today's would take its place, so that asks.
  page.window.solRouter.navigate('/app/home/two');
  await page.clock.advance(50);
  assert.strictEqual(page.asked.length, 1);
  await page.answer(false);
  assert.strictEqual(page.address(), '/app/home/one');
});

asyncCase('places: a step forward after the page\'s own link back to today opens it as it was left', async () => {
  const page = await keeperPage('home');
  const { home } = page.kept;
  await page.press('/app/home/one');
  home.save = { state: { ticked: ['a'] }, unfinished: true };
  await pressOnPage(page, '/app/home/');
  assert.deepStrictEqual([page.address(), page.asked.length], ['/app/home/', 0]);
  home.save = {};
  page.history.forward();
  await page.clock.advance(50);
  assert.deepStrictEqual([page.address(), last(home.places), page.asked.length], ['/app/home/one', { ticked: ['a'] }, 0]);
});

asyncCase('places: the phone\'s own back goes from today to the page of its own that was opened first, as it was left', async () => {
  const page = await keeperPage('home', 'one');
  const { home } = page.kept;
  home.save = { state: { ticked: ['a'] }, unfinished: true };
  await pressOnPage(page, '/app/home/');
  assert.deepStrictEqual([page.address(), last(home.places), page.asked.length], ['/app/home/', null, 0]);
  home.save = { state: { side: 'right' } };
  assert.strictEqual(page.window.solRouter.back(), true);
  await page.clock.advance(100);
  assert.deepStrictEqual([page.address(), last(home.places), page.asked.length], ['/app/home/one', { ticked: ['a'] }, 0]);
});

asyncCase('places: a second unfinished page given up on the way to today leaves the first as it was', async () => {
  const page = await keeperPage('home');
  const { home } = page.kept;
  await page.press('/app/home/one');
  home.save = { state: { ticked: ['a'] }, unfinished: true };
  await page.menu('support');
  home.save = {};
  // A link from another view opens the page anew, and doesn't touch the kept one.
  page.window.solRouter.navigate('/app/home/one');
  await page.clock.advance(50);
  assert.deepStrictEqual([page.address(), last(home.places)], ['/app/home/one', null]);
  home.save = { state: { ticked: ['b'] }, unfinished: true };
  await pressOnPage(page, '/app/home/');
  assert.deepStrictEqual([page.address(), page.asked.length], ['/app/home/one', 1]);
  await page.answer(true);
  home.save = {};
  assert.strictEqual(page.address(), '/app/home/');
  for (const away of [[], ['sources', 'home'], ['home']]) {
    for (const view of away) await page.menu(view);
    await page.press('/app/home/one');
    assert.deepStrictEqual([page.address(), last(home.places), page.asked.length], ['/app/home/one', { ticked: ['a'] }, 1]);
    home.save = { state: { ticked: ['a'] }, unfinished: true };
    await pressOnPage(page, '/app/home/');
    home.save = {};
  }
});

asyncCase('places: what the owner changes on the way comes back as they left it last, by back and by the return', async () => {
  for (const byReturn of [false, true]) {
    const page = await keeperPage('support');
    const { support, sources } = page.kept;
    support.save = { state: { ticked: ['a'] }, unfinished: true };
    await page.press('/app/sources/?item=7');
    sources.save = {};
    await page.back();
    assert.deepStrictEqual([page.address(), last(support.places)], ['/app/support/', { ticked: ['a'] }]);
    support.save = { state: { ticked: ['b'] }, unfinished: true };
    page.history.forward();
    await page.clock.advance(50);
    assert.strictEqual(page.address(), '/app/sources/?item=7', 'control');
    if (byReturn) {
      last(page.returns).onReturn();
      await page.clock.advance(50);
    } else await page.back();
    assert.deepStrictEqual([page.address(), last(support.places)], ['/app/support/', { ticked: ['b'] }]);
  }
});

asyncCase('places: a link opens what it names, and the first view it was followed from is the way back', async () => {
  const page = await keeperPage();
  const { support, sources, agents } = page.kept;
  support.save = { state: { open: 'b' }, position: { at: 2, of: 5 } };
  sources.save = { state: { was: 'elsewhere' } };
  page.window.scrollY = 700;
  const start = page.history.index();
  await page.press('/app/sources/?item=7');
  assert.deepStrictEqual([page.address(), last(sources.places)], ['/app/sources/?item=7', null]);
  assert.deepStrictEqual(
    [last(page.returns).view, last(page.returns).label, { ...last(page.returns).position }],
    ['support', 'support', { at: 2, of: 5 }]
  );
  await page.press('/app/agents/?about=3');
  assert.strictEqual(last(agents.places), null);
  assert.strictEqual(last(page.returns).view, 'support', 'a link from there keeps the first one');
  last(page.returns).onReturn();
  await page.clock.advance(50);
  assert.deepStrictEqual([page.address(), last(support.places), page.window.scrollY], ['/app/support/', { open: 'b' }, 700]);
  assert.strictEqual(page.history.index(), start, 'nothing is left to step back through');
  assert.strictEqual(last(page.returns), null);
  assert.strictEqual(page.window.solRouter.backState(), 'none');
});

asyncCase('places: a sheet that covers the way back has it in its own head, when its view says it is drawn', async () => {
  const page = await keeperPage();
  const { sources } = page.kept;
  await page.press('/app/sources/?item=7');
  const head = page.document.createElement('div');
  head.setAttribute('data-view-return', '');
  page.main().append(head);
  assert.strictEqual(head.detour, undefined);
  sources.ctx.showReturn();
  assert.deepStrictEqual([head.detour.view, last(page.returns).view], ['support', 'support']);
  const early = sources.ctx;
  head.detour.onReturn();
  await page.clock.advance(50);
  assert.strictEqual(page.address(), '/app/support/');
  assert.strictEqual(last(page.returns), null);
  const drawn = page.returns.length;
  early.showReturn();
  assert.strictEqual(page.returns.length, drawn, 'a view that has gone draws none');
});

asyncCase('places: a menu press ends the shortcut and keeps every place', async () => {
  const page = await keeperPage();
  const { support, sources } = page.kept;
  support.save = { state: 'support was here' };
  await page.press('/app/sources/?item=7');
  sources.save = { state: 'sources was here' };
  await page.menu('home');
  assert.strictEqual(last(page.returns), null);
  assert.strictEqual(page.window.solPlaces.held().origin, null);
  await page.menu('sources');
  assert.deepStrictEqual([page.address(), last(sources.places)], ['/app/sources/?item=7', 'sources was here']);
  await page.menu('support');
  assert.strictEqual(last(support.places), 'support was here');
});

asyncCase('places: a link into a view with unfinished work opens its target, and the work stays for the menu', async () => {
  const page = await keeperPage('sources');
  const { sources, support } = page.kept;
  sources.save = { state: { text: 'half a note' }, unfinished: true, position: { at: 1, of: 3 } };
  await page.menu('support');
  assert.strictEqual(JSON.stringify(page.window.solPlaces.unfinished()), JSON.stringify([{ view: 'sources', position: { at: 1, of: 3 } }]));
  sources.save = {};
  await page.press('/app/sources/?item=7');
  assert.deepStrictEqual([page.address(), last(sources.places)], ['/app/sources/?item=7', null]);
  await page.menu('support');
  await page.menu('sources');
  assert.deepStrictEqual([page.address(), last(sources.places)], ['/app/sources/', { text: 'half a note' }]);
  assert.strictEqual(page.asked.length, 0, 'nothing was lost, so nothing was asked');
  assert.ok(support.disposes > 0);
});

asyncCase('leaving: work that can\'t be kept is asked about once, and a no leaves everything as it was', async () => {
  const page = await keeperPage();
  const { support, sources } = page.kept;
  support.blocks = true;
  const at = [page.history.index(), page.history.length];
  page.click('/app/sources/?item=7');
  await page.clock.advance(50);
  assert.strictEqual(page.asked.length, 1);
  assert.strictEqual(page.asked[0].message, page.window.JournalI18n.render('journal.window.shared.leave.question'));
  await page.answer(false);
  assert.ok(page.view('support'));
  assert.deepStrictEqual([page.history.index(), page.history.length, support.disposes, page.address()], [...at, 0, '/app/support/']);
  page.click('/app/sources/?item=7');
  await page.clock.advance(50);
  await page.answer(true);
  assert.deepStrictEqual([page.asked.length, page.address(), support.disposes, sources.places.length], [2, '/app/sources/?item=7', 1, 1]);
});

asyncCase('leaving: a back is asked about at the address that stays, and a yes is that back', async () => {
  const page = await keeperPage();
  await page.press('/app/sources/?item=7');
  const { sources } = page.kept;
  sources.blocks = { message: 'stop the upload?', action: 'stop' };
  const index = page.history.index();
  await page.back();
  assert.deepStrictEqual([page.asked.length, page.asked[0].message, page.asked[0].action], [1, 'stop the upload?', 'stop']);
  assert.deepStrictEqual([page.address(), page.history.index(), page.view('sources')], ['/app/sources/?item=7', index, true]);
  await page.answer(false);
  assert.ok(page.view('sources'));
  await page.back();
  await page.answer(true);
  assert.deepStrictEqual([page.address(), page.history.index(), page.view('support'), page.asked.length], ['/app/support/', index - 1, true, 2]);
});

asyncCase('leaving: another day of the view on the page is asked about as another view is', async () => {
  const page = await keeperPage();
  answerDays(page);
  page.window.solRouter.navigate('/app/memories/20260101');
  await page.clock.advance(1000);
  const { ctx } = page.window.SolViews.current();
  let chosen = true;
  ctx.keep({ save: () => ({ state: null, unfinished: chosen }) });
  const opened = async (day) => { page.window.solRouter.navigate(`/app/memories/${day}`); await page.clock.advance(1000); };
  await opened('20260102');
  assert.deepStrictEqual([page.asked.length, page.address()], [1, '/app/memories/20260101']);
  await page.answer(false);
  await page.clock.advance(1000);
  assert.strictEqual(page.address(), '/app/memories/20260101');
  await opened('20260102');
  await page.answer(true);
  await page.clock.advance(1000);
  assert.deepStrictEqual([page.asked.length, page.address()], [2, '/app/memories/20260102'], 'a yes asks nothing twice');
  assert.strictEqual(page.window.SolViews.current().ctx, ctx, 'and the view turned in place');
  // Chosen while the day is read.
  chosen = false;
  page.server.answers.delete('/app/transcripts/api/day/20260103');
  await opened('20260103');
  chosen = true;
  page.server.pending('/app/transcripts/api/day/20260103').forEach(dayAnswer('20260103'));
  await page.clock.advance(1000);
  assert.deepStrictEqual([page.asked.length, page.address()], [3, '/app/memories/20260102']);
  await page.answer(false);
  chosen = false;
  answerDays(page);
  await opened('20260103');
  assert.deepStrictEqual([page.asked.length, page.address()], [3, '/app/memories/20260103'], 'with nothing chosen it just turns');
});

asyncCase('leaving: the view stays in use while the next one is read, so its last words are kept and a new hold is asked about', async () => {
  const page = await keeperPage();
  const { support, sources } = page.kept;
  let arrive;
  sources.wait = new Promise((resolve) => { arrive = resolve; });
  support.save = { state: 'first words', unfinished: true };
  page.click('/app/sources/?item=7');
  await page.clock.advance(100);
  assert.ok(page.view('support'));
  support.save = { state: 'first words and more', unfinished: true };
  arrive();
  await page.clock.advance(50);
  assert.ok(page.view('sources'));
  sources.wait = undefined;
  await page.menu('support');
  assert.strictEqual(last(support.places), 'first words and more');

  sources.wait = new Promise((resolve) => { arrive = resolve; });
  const seen = sources.places.length;
  await page.menu('sources');
  support.blocks = true;
  arrive();
  await page.clock.advance(50);
  assert.deepStrictEqual([page.asked.length, page.view('support'), sources.places.length], [1, true, seen], 'asked before the page changes hands');
  await page.answer(false);
  assert.ok(page.view('support'));
  assert.strictEqual(page.address(), '/app/support/');
});

asyncCase('leaving: a page load asks for work on any view, and for work that only the page keeps going', async () => {
  const page = await keeperPage('sources');
  const { sources, support } = page.kept;
  sources.save = { state: 'draft', unfinished: true };
  await page.menu('support');
  page.click('/app/settings/?tab=2');
  await page.clock.advance(50);
  assert.strictEqual(page.asked.length, 1);
  assert.strictEqual(page.asked[0].message, page.window.JournalI18n.render('journal.window.shared.leave.page.question'));
  await page.answer(false);
  assert.deepStrictEqual([page.record.assigned.length, page.view('support')], [0, true]);
  sources.save = {};
  await page.menu('sources');
  await page.menu('support');
  sources.save = { state: 'draft', unfinished: true };
  const release = page.window.solPlaces.holdPage(() => ({ message: 'an upload is running' }));
  await page.menu('sources');
  assert.strictEqual(page.asked.length, 1, 'a move in the page leaves it running');
  await page.menu('support');
  page.click('/app/settings/?tab=2');
  await page.clock.advance(50);
  assert.strictEqual(page.asked.at(-1).message, 'an upload is running');
  await page.answer(false);
  release();
  page.click('/app/settings/?tab=2');
  await page.clock.advance(50);
  assert.strictEqual(page.asked.at(-1).message, page.window.JournalI18n.render('journal.window.shared.leave.page.question'), 'sources still has its draft');
  await page.answer(false);
  sources.save = {};
  await page.menu('sources');
  await page.menu('support');
  await page.loads('/app/settings/?tab=2');
});

asyncCase('one view: a detail keeps its list, and the link to it is the way back with its filters, not the way back to another view', async () => {
  const page = await keeperPage('agents');
  const { sources } = page.kept;
  await page.press('/app/sources/?item=7');
  assert.strictEqual(last(page.returns).view, 'agents');
  sources.save = { state: { filter: 'mic' } };
  const list = page.address();
  await page.press('/app/sources/one');
  assert.deepStrictEqual([page.address(), last(sources.places)], ['/app/sources/one', null]);
  assert.strictEqual(last(page.returns).view, 'agents', 'the way back is still to the first view');
  assert.strictEqual(page.window.solPlaces.held().parent, true);
  await page.back();
  assert.deepStrictEqual([page.address(), last(sources.places)], [list, { filter: 'mic' }]);
  assert.strictEqual(last(page.returns).view, 'agents');
  // A link to the list's own address is the way back to it too.
  await page.press('/app/sources/one');
  const link = page.link('/app/sources/?item=7');
  assert.strictEqual(link.click().defaultPrevented, true);
  await page.clock.advance(50);
  assert.deepStrictEqual([page.address(), last(sources.places)], [list, { filter: 'mic' }]);
  assert.strictEqual(last(page.returns).view, 'agents');
  last(page.returns).onReturn();
  await page.clock.advance(50);
  assert.ok(page.view('agents'));
});

asyncCase('layers: a back closes what is open over the view, and nothing is left of it in the history', async () => {
  const page = await keeperPage();
  await page.press('/app/sources/?item=7');
  const { sources } = page.kept;
  let closed = 0;
  let open = page.window.solRouter.holdBack(() => { closed += 1; });
  assert.strictEqual(page.window.solRouter.backState(), 'layer');
  await page.back();
  assert.deepStrictEqual([closed, page.view('sources'), page.address(), sources.disposes], [1, true, '/app/sources/?item=7', 0]);
  await page.back();
  assert.ok(page.view('support'), 'the next back is the view\'s');
  // Closed by its own button, it takes its step with it.
  await page.press('/app/sources/?item=7');
  open = page.window.solRouter.holdBack(() => { closed += 1; });
  open();
  await page.clock.advance(50);
  assert.strictEqual(closed, 1);
  await page.back();
  assert.ok(page.view('support'));
});

asyncCase('layers: a glance closes only when the view it opened is here, and a back from there has no dead step', async () => {
  const page = await keeperPage();
  const { sources, support } = page.kept;
  let left = 0;
  const opener = page.focusOn('support-b');
  const glance = page.document.createElement('div');
  glance.setAttribute('class', 'sol-glance');
  glance.innerHTML = '<a href="/app/sources/?full=7">open sources</a>';
  page.document.body.appendChild(glance);
  page.window.SolGlance = { current: () => ({ opener, layer: glance, showNotice: (notice) => glance.appendChild(notice) }), leave() { left += 1; } };
  page.window.scrollY = 700;
  const closeWith = page.window.solRouter.holdBack(() => { left += 10; });
  page.server.answers.set('/app/sources/workspace', (call) => call.respond(500));
  await page.press('/app/sources/?full=7');
  assert.deepStrictEqual([left, page.view('support'), page.window.solRouter.backState()], [0, true, 'layer'], 'a failed open leaves the glance up');
  page.server.answers.set('/app/sources/workspace', page.server.html(keeperMarkup('sources')));
  await page.press('/app/sources/?full=7');
  assert.deepStrictEqual([left, page.view('sources'), page.window.solRouter.backState()], [1, true, 'link']);
  closeWith();
  await page.back();
  assert.deepStrictEqual([page.view('support'), page.window.scrollY, page.document.activeElement.id], [true, 700, 'support-b']);
  assert.strictEqual(sources.disposes, 1);
  assert.ok(support.places.length > 1);
});

asyncCase('layers: a back closes a glance with what it was opening, and one with something over it stays on its entry', async () => {
  const page = await keeperPage();
  const { support, sources } = page.kept;
  await page.press('/app/agents/?about=3');
  const at = page.history.index();
  let over = false;
  let closed = 0;
  let release;
  const onBack = () => {
    if (over) { over = false; release = page.window.solRouter.holdBack(onBack); return; }
    closed += 1;
    page.window.solMoves.current()?.end('cancelled');
    release();
  };
  release = page.window.solRouter.holdBack(onBack);
  // What is over it takes the first back.
  over = true;
  await page.back();
  assert.deepStrictEqual([closed, page.window.solRouter.backState(), page.history.index(), page.address()], [0, 'layer', at + 1, '/app/agents/?about=3']);
  sources.wait = new Promise(() => {});
  await page.press('/app/sources/?item=7');
  assert.ok(page.window.solMoves.current(), 'the open is on its way');
  await page.back();
  await page.clock.advance(1500);
  assert.deepStrictEqual([closed, page.window.solMoves.current(), page.history.index(), page.address(), page.view('agents')],
    [1, null, at, '/app/agents/?about=3', true]);
  sources.wait = undefined;

  // Its own close, in either order, takes one step and no more.
  for (const releaseFirst of [true, false]) {
    sources.wait = new Promise(() => {});
    release = page.window.solRouter.holdBack(onBack);
    await page.press('/app/sources/?item=7');
    const move = page.window.solMoves.current();
    if (releaseFirst) release();
    move.end('cancelled');
    if (!releaseFirst) release();
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.history.index(), page.address(), page.view('agents')], [at, '/app/agents/?about=3', true], String(releaseFirst));
  }
  sources.wait = undefined;
  await page.back();
  assert.ok(page.view('support'));
  assert.ok(support.places.length > 1);
});

asyncCase('layers: a back that closes one ends what was being opened from it, also when the layer itself doesn\'t', async () => {
  const page = await keeperPage();
  const { sources } = page.kept;
  await page.press('/app/agents/?about=3');
  let closed = 0;
  page.window.solRouter.holdBack(() => { closed += 1; });
  let arrive;
  sources.wait = new Promise((resolve) => { arrive = resolve; });
  await page.press('/app/sources/?item=7');
  assert.ok(page.window.solMoves.current(), 'the open is on its way');
  await page.back();
  assert.deepStrictEqual([closed, page.window.solMoves.current()], [1, null]);
  arrive();
  sources.wait = undefined;
  await page.clock.advance(1500);
  assert.deepStrictEqual([page.address(), page.view('agents')], ['/app/agents/?about=3', true], 'and it doesn\'t take over late');
});

asyncCase('layers: the real glance and error box, in the shell\'s order: one back closes one of them, and a view hears only its own', async () => {
  const page = await keeperPage('support', '', { dialogs: ['error-handler.js', 'modal_layer.js', 'glance.js'] });
  const { window, document } = page;
  const { sources, support } = page.kept;
  const box = document.getElementById('errorModal');
  const boxOpen = () => box.style.display === 'block';
  // A step of the view's own, which puts focus on the row it came from.
  let pops = 0;
  // Added from inside the page, whose `window` this file's isn't.
  vm.runInContext('(ctx, fn) => ctx.on(window, "popstate", fn)', window)(support.ctx, () => { pops += 1; document.getElementById('support-b').focus(); });
  support.ctx.history.push('/app/support/?open=1');
  const here = '/app/support/?open=1';
  const at = page.history.index();
  const opener = document.getElementById('support-a');
  const glance = () => window.SolGlance.open({
    signal: support.ctx.signal, opener, kind: 'person', title: 'one', load: async () => null, full: { label: 'open it', href: '/app/sources/?full=7' }
  });
  const state = () => [boxOpen(), Boolean(window.SolGlance.current()), pops, page.history.index(), page.address()];

  glance();
  await page.clock.advance(50);
  window.showError('no');
  assert.deepStrictEqual(state(), [true, true, 0, at + 1, here]);
  await page.back();
  assert.deepStrictEqual(state(), [false, true, 0, at + 1, here], 'the box, and the glance under it stays');
  await page.back();
  assert.deepStrictEqual(state(), [false, false, 0, at, here], 'then the glance');
  assert.strictEqual(document.activeElement, opener);

  // The full open is out, and a back gives it up with the glance.
  sources.wait = new Promise(() => {});
  const handle = glance();
  await page.press('/app/sources/?full=7');
  assert.strictEqual(window.solMoves.current().from, handle);
  await page.back();
  await page.clock.advance(1500);
  assert.deepStrictEqual([...state(), window.solMoves.current(), page.view('support')], [false, false, 0, at, here, null, true]);
  assert.strictEqual(document.activeElement, opener);
  sources.wait = undefined;

  // With no glance the back is the view's, and the box is out of its way by then.
  window.showError('no');
  assert.ok(page.main().inert);
  await page.back();
  assert.deepStrictEqual(state(), [false, false, 1, at - 1, '/app/support/']);
  assert.strictEqual(document.activeElement.id, 'support-b');
  assert.deepStrictEqual(window.__scriptErrors, []);
});

asyncCase('layers: a page load leaves the glance to go with the page', async () => {
  const page = await keeperPage();
  let left = 0;
  page.window.SolGlance = { current: () => null, leave() { left += 1; } };
  page.window.solRouter.holdBack(() => {});
  await page.loads('/app/settings/?tab=2');
  assert.strictEqual(left, 0);
  assert.strictEqual(page.record.replaced.length, 1, 'on the glance\'s own entry');
});

asyncCase('a phone\'s Back: it undoes what is open or a link, and never replays the menu', async () => {
  const page = await keeperPage();
  const router = page.window.solRouter;
  assert.deepStrictEqual([router.backState(), router.back()], ['none', false]);
  await page.menu('home');
  await page.menu('sources');
  assert.deepStrictEqual([router.backState(), router.back()], ['none', false], 'the menu is no trail');
  await page.press('/app/agents/?about=3');
  assert.strictEqual(router.backState(), 'link');
  assert.strictEqual(router.back(), true);
  await page.clock.advance(50);
  assert.ok(page.view('sources'));
  assert.deepStrictEqual([router.backState(), router.back()], ['none', false]);
  await page.press('/app/agents/?about=3');
  await page.menu('support');
  assert.strictEqual(router.backState(), 'none', 'a menu press ends the links before it');
  await page.press('/app/agents/?about=3');
  page.window.solDashboardLock = { covered: true };
  assert.deepStrictEqual([router.backState(), router.back()], ['none', false], 'nothing answers from behind the lock');
  page.window.solDashboardLock = null;
  assert.strictEqual(router.backState(), 'link');
});

// A page in an app that takes its own Back.
function backHost(page, types, answer = () => Promise.reject(new Error('gone'))) {
  const words = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../../contracts/journal-web-host/back.json'), 'utf8'));
  const told = [];
  page.window.top = page.window;
  page.window.solstoneBackContract = words;
  page.window.requestAnimationFrame ||= (fn) => page.window.setTimeout(fn, 16);
  // As a browser does: only what was asked for, and only in the page.
  const watching = new Set();
  page.window.MutationObserver = class {
    constructor(fn) { this.fn = fn; }
    observe(_, asked) { this.asked = asked; watching.add(this); }
    disconnect() { watching.delete(this); }
  };
  page.document.mutated = (record) => watching.forEach(({ asked, fn }) => {
    const wanted = record.type === 'childList' ? asked.childList
      : asked.attributes && (!asked.attributeFilter || asked.attributeFilter.includes(record.attributeName));
    if (wanted && asked.subtree && record.target.isConnected) fn([{ addedNodes: [], removedNodes: [], ...record }]);
  });
  page.window.solstoneJournalHost = {
    version: words.version, types: types || [words.state], send: (message) => { told.push({ ...message }); return answer(message); }
  };
  vm.runInContext(staticSource('back_host.js'), page.window, { filename: 'back_host.js' });
  return { words, told, states: () => told.map((message) => message.state) };
}

asyncCase('a phone\'s Back: the app hears what it would undo when that changes, once for each step', async () => {
  const page = await keeperPage();
  const { words, told, states } = backHost(page);
  await page.clock.advance(1);
  assert.deepStrictEqual(told, [{ type: 'back.state', id: 'back:1', version: 1, state: 'none' }]);
  await page.menu('home');
  await page.menu('sources');
  assert.deepStrictEqual(states(), ['none'], 'the menu changes nothing');
  await page.press('/app/agents/?about=3');
  assert.deepStrictEqual(states().slice(1).filter((state) => state !== 'move'), ['link']);
  assert.strictEqual(states().at(-1), page.window[words.read]());
  let closed = 0;
  const close = page.window.solRouter.holdBack(() => { closed += 1; });
  await page.clock.advance(1);
  assert.strictEqual(states().at(-1), 'layer');
  assert.strictEqual(page.window[words.undo](), true);
  await page.clock.advance(50);
  assert.deepStrictEqual([closed, states().at(-1), page.window[words.read]()], [1, 'link', 'link']);
  close();
  // The lock covers the page: an attribute, and no move.
  page.window.solDashboardLock = { covered: true };
  page.document.documentElement.setAttribute('data-dashboard-covered', '');
  await page.clock.advance(1);
  assert.deepStrictEqual([states().at(-1), page.window[words.undo]()], ['none', false]);
  page.window.solDashboardLock = null;
  page.window.dispatchEvent({ type: 'sol-dashboard-unlocked' });
  await page.clock.advance(1);
  assert.strictEqual(states().at(-1), 'link');
  assert.strictEqual(page.window[words.undo](), true);
  await page.clock.advance(50);
  assert.ok(page.view('sources'));
  assert.deepStrictEqual([states().at(-1), page.window[words.undo]()], ['none', false]);
  assert.ok(told.every((message, index) => index === 0 || message.state !== told[index - 1].state), 'never the same twice in a row');
});

asyncCase('a phone\'s Back: a view still on its way is a move, and something open over it wins', async () => {
  const page = await keeperPage();
  const { words, states } = backHost(page);
  await page.clock.advance(1);
  let respond;
  page.server.answers.set('/app/sources/workspace', (call) => { respond = call; });
  await page.press('/app/sources/?item=7');
  await page.clock.advance(1);
  assert.deepStrictEqual([page.view('support'), states().at(-1), page.window[words.read]()], [true, 'move', 'move']);
  const close = page.window.solRouter.holdBack(() => {});
  await page.clock.advance(1);
  assert.strictEqual(states().at(-1), 'layer');
  close();
  await page.clock.advance(50);
  assert.strictEqual(states().at(-1), 'move');
  assert.strictEqual(page.window[words.undo](), true);
  await page.clock.advance(50);
  assert.ok(respond);
  assert.deepStrictEqual([page.view('support'), states().at(-1), page.window[words.undo]()], [true, 'none', false]);
});

asyncCase('a phone\'s Back: a move that fails is over for the app too', async () => {
  const page = await keeperPage();
  const { states } = backHost(page);
  await page.clock.advance(1);
  page.server.answers.set('/app/sources/workspace', (call) => page.window.setTimeout(() => call.respond(500), 20));
  await page.press('/app/sources/?item=7');
  await page.clock.advance(200);
  assert.deepStrictEqual([page.view('support'), states()], [true, ['none', 'move', 'none']]);
});

asyncCase('a phone\'s Back: a dialog is told as it opens and closes, also when it is taken out of the page', async () => {
  const page = await keeperPage('support', '', { dialogs: ['modal_layer.js'] });
  const { window, document } = page;
  const { states } = backHost(page);
  await page.clock.advance(1);
  const settle = async () => { window.ConveyModalLayer.reconcile(); await page.clock.advance(40); };
  const own = () => {
    const around = document.createElement('div');
    around.innerHTML = '<div role="dialog" aria-modal="true"></div>';
    document.body.appendChild(around);
    return around;
  };
  const native = () => {
    const dialog = document.createElement('dialog');
    dialog.setAttribute('open', '');
    document.body.appendChild(dialog);
    return dialog;
  };
  for (const [name, open, close] of [
    ['its frame is taken out', own, (node) => node.remove()],
    ['it is taken out itself', own, (node) => node.children[0].remove()],
    ['a native one is closed', native, (node) => node.removeAttribute('open')],
    ['a native one is taken out', native, (node) => node.remove()]
  ]) {
    const before = states().length;
    const node = open();
    await settle();
    assert.deepStrictEqual(states().slice(before), ['layer'], `${name}: open`);
    close(node);
    // Before the layer has looked again.
    await page.clock.advance(40);
    assert.deepStrictEqual(states().slice(before), ['layer', 'none'], name);
    await settle();
    node.remove();
    await page.clock.advance(40);
    assert.strictEqual(states().length, before + 2, `${name}: once`);
  }
  document.body.appendChild(document.createElement('p')).remove();
  await page.clock.advance(40);
  assert.strictEqual(states().at(-1), 'none');
});

asyncCase('a phone\'s Back: a dialog drawn again, or uncovered by Back, was open all the while', async () => {
  const page = await keeperPage('support', '', { dialogs: ['modal_layer.js'] });
  const { window, document } = page;
  const { words, states } = backHost(page);
  await page.clock.advance(1);
  const ONE = '<div role="dialog" aria-modal="true"></div>';
  const opened = () => {
    const around = document.createElement('div');
    around.innerHTML = ONE;
    document.body.appendChild(around);
    return around;
  };
  // As the layer does: a frame after the page changed.
  const looks = async () => { window.requestAnimationFrame(() => window.ConveyModalLayer.reconcile()); await page.clock.advance(100); };
  const under = opened();
  await looks();
  assert.deepStrictEqual(states(), ['none', 'layer']);
  under.innerHTML = ONE;
  await looks();
  assert.deepStrictEqual(states(), ['none', 'layer'], 'drawn again');
  const over = opened();
  over.children[0].addEventListener('keydown', (event) => { if (event.key === 'Escape') over.remove(); });
  await looks();
  document.activeElement = document.body;
  assert.strictEqual(window[words.undo](), true);
  await looks();
  assert.deepStrictEqual([over.isConnected, under.isConnected, states()], [false, true, ['none', 'layer']], 'the one under it');
  under.remove();
  await looks();
  assert.deepStrictEqual(states(), ['none', 'layer', 'none']);
});

asyncCase('a phone\'s Back: the browser\'s own back out of something without a dialog is told', async () => {
  const page = await keeperPage();
  const { states } = backHost(page);
  await page.clock.advance(1);
  page.window.solRouter.holdBack(() => {});
  await page.clock.advance(1);
  assert.strictEqual(states().at(-1), 'layer');
  page.history.back();
  await page.clock.advance(50);
  assert.strictEqual(states().at(-1), 'none');
});

const outOfSight = (page, hidden) => {
  page.document.hidden = hidden;
  page.document.visibilityState = hidden ? 'hidden' : 'visible';
  page.document.dispatchEvent({ type: 'visibilitychange' });
};

asyncCase('a phone\'s Back: a page that comes back from the cache says its state once, whichever event is first', async () => {
  for (const first of ['pageshow', 'visibilitychange', 'pageshow alone']) {
    const page = await keeperPage();
    const heard = [];
    const { states } = backHost(page, undefined, (message) => { heard.push([message.state, page.document.hidden]); return Promise.resolve(); });
    await page.press('/app/agents/?about=3');
    await page.clock.advance(50);
    const before = states().length;
    assert.strictEqual(states().at(-1), 'link');
    page.window.dispatchEvent({ type: 'pagehide', persisted: true });
    if (first !== 'pageshow alone') outOfSight(page, true);
    await page.clock.advance(50);
    assert.strictEqual(states().length, before, 'going away says nothing');
    if (first !== 'visibilitychange') page.window.dispatchEvent({ type: 'pageshow', persisted: true });
    await page.clock.advance(50);
    if (first !== 'pageshow alone') outOfSight(page, false);
    await page.clock.advance(50);
    if (first === 'visibilitychange') page.window.dispatchEvent({ type: 'pageshow', persisted: true });
    await page.clock.advance(20000);
    assert.deepStrictEqual(heard.slice(before), [['link', false]], first);
  }
});

asyncCase('a phone\'s Back: a page opened out of sight, or hidden by the app\'s own word, says its state once it is seen', async () => {
  for (const own of [false, true]) {
    const page = await keeperPage();
    const show = (hidden) => {
      if (!own) return outOfSight(page, hidden);
      page.window.solDashboardHost = { onScreen: !hidden };
      return page.window.dispatchEvent({ type: 'sol-host-state' });
    };
    show(true);
    const { states } = backHost(page);
    await page.clock.advance(50);
    assert.deepStrictEqual(states(), ['none']);
    show(false);
    await page.clock.advance(50);
    assert.deepStrictEqual(states(), ['none', 'none'], 'opened out of sight');
    show(false);
    await page.clock.advance(50);
    show(true);
    await page.clock.advance(50);
    assert.strictEqual(states().length, 2);
    show(false);
    await page.clock.advance(20000);
    assert.deepStrictEqual(states(), ['none', 'none', 'none'], 'hidden and seen again');
  }
});

asyncCase('a phone\'s Back: what the app refused while hidden arrives once when it is seen, as it is by then', async () => {
  const page = await keeperPage();
  const taken = [];
  const { told, states } = backHost(page, undefined, (message) => {
    if (page.document.hidden) return Promise.reject(new Error('hidden'));
    taken.push(message.state);
    return Promise.resolve();
  });
  await page.press('/app/agents/?about=3');
  await page.clock.advance(50);
  assert.strictEqual(taken.at(-1), 'link');
  taken.length = 0;
  outOfSight(page, true);
  const close = page.window.solRouter.holdBack(() => {});
  await page.clock.advance(1);
  assert.strictEqual(states().at(-1), 'layer');
  const refused = told.length;
  await page.clock.advance(20000);
  assert.deepStrictEqual([told.length, taken], [refused, []], 'a refusal sends nothing');
  outOfSight(page, false);
  await page.clock.advance(20000);
  assert.deepStrictEqual([taken, told.length], [['layer'], refused + 1]);
  // Closed out of sight: the older state isn't said again.
  outOfSight(page, true);
  close();
  await page.clock.advance(50);
  taken.length = 0;
  outOfSight(page, false);
  await page.clock.advance(20000);
  assert.deepStrictEqual(taken, ['link']);
});

asyncCase('a phone\'s Back: a refusal that comes late changes nothing about the newer state', async () => {
  const page = await keeperPage();
  const refuse = [];
  const { told, states } = backHost(page, undefined, (message) => (message.state === 'link'
    ? new Promise((_, reject) => refuse.push(() => reject(new Error('late')))) : Promise.resolve()));
  await page.press('/app/agents/?about=3');
  await page.clock.advance(50);
  page.window.solRouter.holdBack(() => {});
  await page.clock.advance(50);
  assert.deepStrictEqual([states().at(-1), refuse.length], ['layer', 1]);
  const before = told.length;
  refuse[0]();
  await page.clock.advance(20000);
  assert.deepStrictEqual([told.length, states().at(-1)], [before, 'layer']);
});

asyncCase('a phone\'s Back: from a link to something open to a move and back to the link', async () => {
  const page = await keeperPage();
  const { words, states } = backHost(page, undefined, () => Promise.resolve());
  await page.clock.advance(1);
  await page.press('/app/agents/?about=3');
  await page.clock.advance(50);
  const before = states().length;
  assert.strictEqual(states().at(-1), 'link');
  const close = page.window.solRouter.holdBack(() => {});
  await page.clock.advance(1);
  page.server.answers.set('/app/sources/workspace', () => {});
  await page.press('/app/sources/?item=7');
  await page.clock.advance(1);
  close();
  await page.clock.advance(50);
  assert.strictEqual(states().at(-1), 'move');
  assert.strictEqual(page.window[words.undo](), true);
  await page.clock.advance(50);
  assert.deepStrictEqual(states().slice(before), ['layer', 'move', 'link']);
  assert.deepStrictEqual([...new Set(states())].sort(), [...words.states].sort(), 'the contract lists what the page says');
  assert.ok(page.view('agents'));
});

asyncCase('a phone\'s Back: an app that doesn\'t list the message can still ask and read', async () => {
  const page = await keeperPage();
  const { words, told } = backHost(page, ['import.pick']);
  await page.press('/app/agents/?about=3');
  assert.deepStrictEqual([told.length, page.window[words.read](), page.window[words.undo]()], [0, 'link', true]);
});

asyncCase('places: one that fails to draw is kept, and try again draws it', async () => {
  const page = await keeperPage();
  const { support } = page.kept;
  support.save = { state: 'kept' };
  await page.menu('home');
  support.fails = true;
  await page.menu('support');
  assert.strictEqual(last(support.places), 'kept');
  support.save = { state: 'an empty page' };
  await page.menu('home');
  support.fails = false;
  await page.menu('support');
  assert.strictEqual(last(support.places), 'kept', 'what never drew has nothing newer to keep');
});

asyncCase('places: a view that was opened where it was left is asked about its own entries itself', async () => {
  const page = await keeperPage();
  const { sources } = page.kept;
  await page.menu('sources');
  sources.save = { state: 'the old filter' };
  await page.press('/app/agents/?about=3');
  await page.back();
  assert.strictEqual(last(sources.places), 'the old filter');
  // The owner changes it, and then opens something in the view and goes back.
  sources.save = { state: 'the new filter' };
  const mounts = sources.places.length;
  sources.ctx.history.push('/app/sources/?guide=1');
  await page.back();
  assert.deepStrictEqual([page.address(), sources.places.length, sources.disposes], ['/app/sources/', mounts, 1], 'not opened again with what it was left with');
  await page.press('/app/agents/?about=3');
  await page.back();
  assert.strictEqual(last(sources.places), 'the new filter');
});

asyncCase('places: the way back into the view on the page leaves no older copy of its work to ask about', async () => {
  const page = await keeperPage('sources');
  const { sources } = page.kept;
  sources.save = { state: 'a draft', unfinished: true };
  await page.press('/app/agents/?about=3');
  sources.save = {};
  await page.press('/app/sources/?item=7');
  assert.strictEqual(last(sources.places), null, 'a visit, and the draft stays kept');
  last(page.returns).onReturn();
  await page.clock.advance(50);
  assert.strictEqual(last(sources.places), 'a draft');
  assert.deepStrictEqual([...page.window.solPlaces.held().views].includes('sources'), false);
  // The owner finishes it. A whole page load has nothing left to ask about.
  await page.loads('/app/settings/?tab=2');
  assert.strictEqual(page.asked.length, 0);
});

asyncCase('leaving: a view can ask about a step of its own in its own words', async () => {
  const page = await keeperPage();
  const answer = page.kept.support.ctx.confirmLoss({ message: 'drop the chosen file?', action: 'drop it' });
  await page.clock.advance(50);
  assert.deepStrictEqual([page.asked.at(-1).message, page.asked.at(-1).action], ['drop the chosen file?', 'drop it']);
  await page.answer(true);
  assert.strictEqual(await answer, true);
});

// An entry the browser makes itself: a hash typed after the address, or a link to one
// that nothing took. The view gives it its name, as entities does, or doesn't.
async function hashPage({ named = true, ...options } = {}) {
  const page = await keeperPage('support', '', options);
  const { ctx } = page.kept.support;
  page.words = false;
  page.shown = [''];
  const draw = () => { page.shown.push(page.location.hash || ''); };
  // From inside the page, so that a step the router takes itself isn't told, as on a real one.
  vm.runInContext('(ctx, fn) => ctx.on(window, "popstate", fn)', page.window)(ctx, async () => {
    if (page.words && !(await ctx.confirmLoss({ back: true }))) return;
    page.words = false;
    draw();
  });
  page.type = async (hash) => {
    page.history.hash(hash);
    await page.clock.advance(50);
    if (named && !page.words) ctx.history.replace(`/app/support/${hash}`);
  };
  // Words typed there, which the page hears.
  page.draft = () => { page.words = true; page.window.dispatchEvent({ type: 'input' }); };
  page.forward = async () => { page.history.forward(); await page.clock.advance(50); };
  page.stands = () => [page.location.hash || '', page.history.index(), page.asked.length, page.words];
  page.urls = () => page.history.entries.slice(1).map((entry) => new URL(entry.url).hash);
  page.ids = () => page.history.entries.slice(1).map((entry) => entry.state?.solRoute?.id ?? null);
  page.stays = () => page.history.entries.slice(1).map((entry) => entry.state?.solRoute?.stay ?? null);
  page.counts = () => page.history.entries.slice(1).map((entry) => entry.state?.solRoute?.at ?? null);
  return page;
}

for (const named of [true, false]) {
  const how = named ? 'and the view names' : 'and nothing names';

  historyCase(`leaving: no, then back and yes on the same edit, off an entry the browser made ${how}`, async () => {
    const page = await hashPage({ named });
    await page.type('#note');
    const ids = page.ids();
    page.words = true;
    await page.back();
    assert.deepStrictEqual(page.stands(), ['#note', 2, 1, true], 'the browser is on what the page shows while it asks');
    await page.answer(false);
    assert.deepStrictEqual(page.stands(), ['#note', 2, 1, true], 'no stays, with the words');
    assert.deepStrictEqual(page.urls(), ['', '#note'], 'the list keeps its address');
    await page.back();
    assert.deepStrictEqual(page.stands(), ['#note', 2, 2, true], 'the next back asks again');
    await page.answer(true);
    assert.deepStrictEqual(page.stands(), ['', 1, 2, false], 'one yes leaves, to the list');
    assert.deepStrictEqual([page.urls(), page.ids(), page.shown.at(-1)], [['', '#note'], ids, '']);
    await page.forward();
    assert.deepStrictEqual([page.stands(), page.shown.at(-1)], [['#note', 2, 2, false], '#note'], 'and forward is the detail');
    await page.back();
    assert.deepStrictEqual(page.stands(), ['', 1, 2, false]);
    await page.back();
    assert.deepStrictEqual(page.record.left, ['http://elsewhere.test/'], 'one more ordinary back goes on from the list');
    assert.deepStrictEqual(page.record.reloads, []);
  });

  historyCase(`leaving: between two entries the browser made ${how}, both ways, and to a new one`, async (engine) => {
    const page = await hashPage({ named });
    await page.type('#note');
    await page.type('#other');
    const ids = page.ids();
    page.words = true;
    await page.back();
    await page.answer(true);
    assert.deepStrictEqual(page.stands(), ['#note', 2, 1, false]);
    page.words = true;
    await page.forward();
    assert.deepStrictEqual(page.stands(), ['#note', 2, 2, true]);
    await page.answer(false);
    assert.deepStrictEqual([page.stands(), page.urls(), page.ids()], [['#note', 2, 2, true], ['', '#note', '#other'], ids]);
    await page.forward();
    await page.answer(true);
    assert.deepStrictEqual([page.stands(), page.shown.at(-1)], [['#other', 3, 3, false], '#other']);
    await page.back();
    // The hash itself is what would drop the words.
    page.words = true;
    await page.type('#third');
    assert.deepStrictEqual(page.stands(), ['#note', ENGINES[engine].navigation ? 2 : 4, 4, true]);
    await page.answer(false);
    if (ENGINES[engine].navigation) {
      assert.deepStrictEqual([page.stands(), page.urls()], [['#note', 2, 4, true], ['', '#note', '#third']]);
      await page.forward();
      await page.answer(true);
      assert.deepStrictEqual([page.stands(), page.urls()], [['#third', 3, 5, false], ['', '#note', '#third']]);
    } else {
      // As many entries as before: it could be an old one, so the page stands after it.
      assert.deepStrictEqual([page.stands(), page.urls()], [['#note', 4, 4, true], ['', '#note', '#third', '#note']]);
      await page.back();
      await page.answer(true);
      assert.deepStrictEqual(page.stands(), ['#third', 3, 5, false]);
    }
    assert.deepStrictEqual([page.record.left, page.record.reloads], [[], []]);
  });
}

// A browser takes a step after the script that asked for it, in the order they came.
function slowly(page) {
  const { go } = page.history;
  const steps = [];
  let asked = 0;
  page.history.go = (delta) => { steps.push(delta); asked += 1; };
  page.land = async () => { if (steps.length) go(steps.shift()); await page.clock.advance(10); };
  page.landAll = async () => { for (let n = 0; n < 40 && (steps.length || n < 8); n += 1) await page.land(); };
  page.steps = () => asked;
}
const entriesOf = (page) => page.history.entries.slice(1).map((entry) => `${entry.state?.solRoute?.at ?? '-'} ${entry.url.replace(ORIGIN, '')}`);

historyCase('leaving: a hash typed under a held long back takes the place of the page\'s own entry, which stands after it', async () => {
  for (const how of ['given up', 'no', 'yes']) {
    const page = await keeperPage('sources');
    const { support, sources } = page.kept;
    await page.press('/app/support/?ticket=9');
    page.history.hash('#note');
    await page.clock.advance(50);
    let arrive;
    sources.wait = new Promise((resolve) => { arrive = resolve; });
    page.history.go(-2);
    await page.clock.advance(50);
    page.history.hash('#typed');
    await page.clock.advance(50);
    assert.deepStrictEqual([page.view('support'), entriesOf(page)], [true, ['0 /app/sources/', '1 /app/sources/#typed']], how);
    if (how === 'given up') {
      page.window.solMoves.current().end('cancelled');
      // A link from there, and a phone's back returns to it.
      await page.press('/app/agents/?about=3');
      assert.strictEqual(page.window.solRouter.backState(), 'link');
      assert.strictEqual(page.window.solRouter.back(), true);
      await page.clock.advance(50);
      page.history.entries.pop();
    } else {
      // Words typed while the other view was read.
      support.blocks = { key: 'draft' };
      arrive();
      await page.clock.advance(50);
      assert.strictEqual(page.asked.length, 1);
      await page.answer(how === 'yes');
    }
    await page.clock.advance(50);
    if (how !== 'yes') {
      const were = ['0 /app/sources/', '1 /app/sources/#typed', '2 /app/support/?ticket=9#note'];
      assert.deepStrictEqual([page.view('support'), page.history.index(), entriesOf(page)], [true, 3, were], how);
      // Kept, asked about again, and then one step to what was typed.
      support.blocks = { key: 'draft' };
      sources.wait = undefined;
      const asked = page.asked.length;
      await page.back();
      await page.answer(false);
      assert.deepStrictEqual([page.view('support'), page.history.index(), entriesOf(page)], [true, 3, were], how);
      await page.back();
      await page.answer(true);
      assert.strictEqual(page.asked.length, asked + 2);
      support.blocks = null;
    }
    assert.deepStrictEqual([page.view('sources'), page.location.hash, page.history.index()], [true, '#typed', 2], how);
    await page.back();
    assert.deepStrictEqual([page.view('sources'), page.history.index(), page.record.left, page.record.reloads], [true, 1, [], []], how);
    await page.back();
    assert.deepStrictEqual([page.record.left, page.record.reloads], [['http://elsewhere.test/'], []], how);
  }
});

for (const [back, first] of [[1, false], [2, false], [1, true], [2, true]]) {
  historyCase(`leaving: a hash pressed while the browser is on its way back to the page counts, and the page stands after it (${back}, ${first ? 'yes at once' : 'no, then yes'})`, async () => {
    const page = await hashPage({ named: false });
    await page.type('#one');
    await page.type('#two');
    page.words = true;
    slowly(page);
    page.history.go(-back);
    await page.land();
    assert.deepStrictEqual([page.history.index(), page.steps()], [3 - back, 2], 'the way back is asked for');
    // The browser drops a step that has nowhere to go.
    page.history.hash('#pressed');
    await page.landAll();
    const before = ['', '#one'].slice(0, 3 - back);
    assert.deepStrictEqual([page.location.hash, page.words, page.urls()], ['#two', true, [...before, '#pressed', '#two']]);
    assert.strictEqual(page.asked.length, 1, 'one question, for the newest step');
    if (!first) {
      await page.answer(false);
      await page.landAll();
      assert.deepStrictEqual([page.location.hash, page.words, page.history.index()], ['#two', true, 5 - back]);
      page.history.go(-1);
      await page.landAll();
    }
    await page.answer(true);
    await page.landAll();
    assert.deepStrictEqual([page.location.hash, page.words, page.history.index(), page.shown.at(-1)], ['#pressed', false, 4 - back, '#pressed']);
    page.history.go(-1);
    await page.landAll();
    assert.deepStrictEqual([page.history.index(), page.record.left, page.record.reloads], [3 - back, [], []]);
  });
}

historyCase('leaving: steps pressed in one go are put right with one more, not one for each', async () => {
  const page = await hashPage({ named: false });
  for (const hash of ['#one', '#two', '#three', '#four']) await page.type(hash);
  page.history.go(-1);
  await page.clock.advance(50);
  page.words = true;
  slowly(page);
  const before = page.steps();
  page.history.go(-1);
  page.history.go(-1);
  await page.landAll();
  assert.deepStrictEqual([page.location.hash, page.history.index(), page.words, page.asked.length], ['#three', 4, true, 1]);
  assert.ok(page.steps() - before <= 4, `two steps of the owner's and two at most of ours, not ${page.steps() - before}`);
  await page.answer(false);
  await page.landAll();
  assert.deepStrictEqual([page.location.hash, page.history.index(), page.words, page.record.left, page.record.reloads], ['#three', 4, true, [], []]);
});

historyCase('leaving: what a view writes while the browser is on its way back lands on the page\'s entry', async () => {
  for (const kind of ['replace', 'push']) {
    const page = await hashPage({ named: false });
    await page.type('#one');
    await page.type('#two');
    page.words = true;
    slowly(page);
    page.history.go(-2);
    await page.land();
    page.kept.support.ctx.history[kind]('/app/support/?written=1');
    await page.landAll();
    await page.answer(false);
    await page.landAll();
    assert.deepStrictEqual(entriesOf(page), kind === 'replace'
      ? ['0 /app/support/', '1 /app/support/#one', '2 /app/support/?written=1']
      : ['0 /app/support/', '1 /app/support/#one', '2 /app/support/#two', '3 /app/support/?written=1'], kind);
    assert.strictEqual(page.history.index(), kind === 'replace' ? 3 : 4);
  }
});

historyCase('leaving: a way back the browser never takes ends with the page on an entry of its own', async () => {
  const page = await hashPage({ named: false });
  await page.type('#one');
  await page.type('#two');
  page.words = true;
  const { go } = page.history;
  let steps = 0;
  page.history.go = () => { steps += 1; };
  go(-2);
  await page.clock.advance(1100);
  page.history.go = go;
  assert.deepStrictEqual([page.location.hash, page.words, steps, page.asked.length], ['#two', true, 1, 1]);
  assert.deepStrictEqual(entriesOf(page), ['0 /app/support/', '1 /app/support/#two']);
  await page.answer(true);
  assert.deepStrictEqual([page.location.hash, page.history.index(), page.record.left, page.record.reloads], ['', 1, [], []]);
});

historyCase('leaving: the hash that is there, pressed again before the page has its files or as it is loaded again, keeps its number and its stay', async () => {
  for (const reloaded of [false, true]) {
    const before = await hashPage({ early: ['#main-content'] });
    const stay = before.stays()[0];
    assert.ok(stay);
    const page = reloaded
      ? await hashPage({ from: before.history, session: [['solstone:stay', stay]], early: ['#main-content'] })
      : await hashPage({ early: ['#main-content', '#main-content'], session: [['solstone:stay', stay]] });
    assert.deepStrictEqual([page.counts(), page.stays()], [[0, 1], [stay, stay]], String(reloaded));
    page.words = true;
    for (const yes of [false, false, true]) {
      await page.back();
      await page.answer(yes);
      assert.deepStrictEqual([page.history.index(), page.record.left], [yes ? 1 : 2, []], String(reloaded));
    }
    assert.deepStrictEqual([page.asked.length, page.words], [3, false]);
    assert.ok(page.ids()[0] && page.ids()[0] !== page.ids()[1], 'one from before the router was there has an id once it was gone to');
  }
});

historyCase('leaving: a link that is still loading isn\'t given up by the hash that is there already', async (engine) => {
  const page = await keeperPage('sources');
  const { agents } = page.kept;
  await page.press('/app/support/?ticket=9');
  page.history.hash('#note');
  await page.clock.advance(50);
  agents.wait = new Promise(() => {});
  await page.press('/app/agents/?about=3');
  page.history.hash('#note');
  await page.clock.advance(50);
  assert.deepStrictEqual([!!page.window.solMoves.current(), page.history.index()], [true, 3], engine);
});

historyCase('leaving: a hash the page puts in place of the one there is the same step, and Back returns to it', async (engine) => {
  const page = await hashPage({ named: false });
  await page.type('#note');
  page.history.swap('#instead');
  await page.clock.advance(50);
  // A browser that doesn't say what it did can't tell this from a new entry.
  if (ENGINES[engine].navigation) assert.deepStrictEqual([page.urls(), page.counts(), new Set(page.stays()).size], [['', '#instead'], [0, 1], 1]);
  page.words = true;
  await page.back();
  if (!ENGINES[engine].navigation) await page.clock.advance(1100);
  await page.answer(false);
  assert.deepStrictEqual([page.location.hash, page.urls(), page.words], ['#instead', ['', '#instead'], true]);
});

historyCase('leaving: a hash pressed while the view still reads what a back opens takes the place of the page\'s entry too', async () => {
  const page = await keeperPage('support');
  const { ctx } = page.kept.support;
  const reads = [];
  vm.runInContext('(ctx, fn) => ctx.on(window, "popstate", fn)', page.window)(ctx, () => {
    if (!page.reading) return;
    ctx.move(page.location.href, { mode: 'pop', label: 'support' }, () => new Promise((resolve) => reads.push(resolve)));
  });
  for (const hash of ['#one', '#two']) { page.history.hash(hash); await page.clock.advance(50); }
  page.reading = true;
  page.history.go(-1);
  await page.clock.advance(50);
  page.history.hash('#typed');
  await page.clock.advance(50);
  assert.strictEqual(reads.length, 2);
  page.window.solMoves.current().end('cancelled');
  await page.clock.advance(50);
  assert.deepStrictEqual([page.history.index(), entriesOf(page).map((entry) => entry.split('/').at(-1))], [4, ['', '#one', '#typed', '#two']]);
});

historyCase('leaving: a back to an entry from before there were numbers gives up the link that is on its way', async () => {
  const before = await keeperPage('support');
  before.history.hash('#one');
  await before.clock.advance(50);
  before.history.entries.slice(1).forEach((entry, n) => { entry.state = { solRoute: { id: `old-${n}`, owner: 'view' } }; });
  const page = await keeperPage('support', '', { from: before.history });
  page.kept.agents.wait = new Promise(() => {});
  await page.press('/app/agents/?about=3');
  assert.ok(page.window.solMoves.current());
  // Past the spare entry the link began with.
  page.history.go(-2);
  await page.clock.advance(50);
  assert.deepStrictEqual([page.window.solMoves.current(), page.view('support'), page.location.hash], [null, true, '#one']);
  assert.deepStrictEqual([page.history.index(), entriesOf(page).map((entry) => entry.split('/').at(-1))], [2, ['', '#one']]);
});

// A tab that was open when the page began to number them. `old`: as the page before
// wrote them, an id and no number, and nothing on those the browser made. `mixed`:
// some were numbered by a page since, each load from its own nought. `again`: and the
// page was loaded once more on the one it had just numbered. `released`: numbers and no
// run, each counted from wherever that page was opened, so two can be the same.
for (const form of ['old', 'mixed', 'again', 'released']) {
  historyCase(`leaving: entries from before they had numbers are found, one step at a time (${form})`, async () => {
    for (const standsOn of [1, 2, 3, 4]) {
      const before = await hashPage({ named: false });
      for (const hash of ['#one', '#two', '#three']) await before.type(hash);
      before.history.go(standsOn - before.history.index() || -99);
      await before.clock.advance(50);
      before.history.entries.slice(1).forEach((entry, n) => {
        if (form === 'again' ? n === standsOn - 1 : form !== 'released' && n % 2) entry.state = null;
        else if (form === 'old') entry.state = { solRoute: { id: `old-${n}`, owner: 'view' } };
        else if (form === 'released') entry.state = { solRoute: { id: `old-${n}`, owner: 'view', at: n > 2 ? 1 : 0 } };
      });
      const once = form === 'again' && await hashPage({ named: false, from: before.history });
      const page = await hashPage({ named: false, from: (once || before).history });
      let steps = 0;
      const { go } = page.history;
      page.history.go = (delta) => { steps += 1; return go(delta); };
      const hashes = ['', '#one', '#two', '#three'];
      for (let at = standsOn; at > 1; at -= 1) {
        const where = `${standsOn}, ${at}`;
        page.words = true;
        steps = 0;
        await page.back();
        await page.clock.advance(1100);
        await page.answer(false);
        assert.deepStrictEqual([page.location.hash, page.words], [hashes[at - 1], true], `${where}: no stays`);
        assert.ok(steps <= 4, `${where}: ${steps} steps`);
        await page.back();
        await page.clock.advance(1100);
        await page.answer(true);
        await page.clock.advance(1100);
        assert.deepStrictEqual([page.record.left, page.record.reloads], [[], []], `${where}: still here`);
        assert.deepStrictEqual([page.location.hash, page.words], [hashes[at - 2], false], `${where}: one yes, one step`);
        assert.strictEqual(page.history.index(), at - 1, where);
        assert.ok(page.ids()[at - 2] && page.ids()[at - 2] === page.window.solRouter.held().entryId, 'and it has an id from then on');
      }
    }
  });
}

// Pressed while the page is still on its way: the link past the menu, and a hash
// typed. Before the page's own files, and after them while the view reads.
for (const when of ['before the page has its files', 'before the view is there']) {
  historyCase(`leaving: hashes pressed ${when} are steps of their own, and none leaves the journal unasked`, async () => {
    const pressed = ['#main-content', '#second'];
    const early = when.includes('files');
    const page = await hashPage(early ? { early: pressed } : { pressed });
    assert.deepStrictEqual(page.counts(), [0, 1, 2]);
    await page.type('#named');
    const urls = ['', '#main-content', '#second', '#named'];
    assert.deepStrictEqual([page.urls(), page.counts()], [urls, [0, 1, 2, 3]]);
    // Every step back with unfinished words: no stays, one yes goes one step.
    for (let at = 3; at > 0; at -= 1) {
      page.words = true;
      const asked = page.asked.length;
      await page.back();
      await page.answer(false);
      assert.deepStrictEqual(page.stands(), [urls[at], at + 1, asked + 1, true], 'no stays, with the words');
      await page.back();
      await page.answer(true);
      assert.deepStrictEqual([page.stands(), page.shown.at(-1)], [[urls[at - 1], at, asked + 2, false], urls[at - 1]], 'one yes is one step');
      assert.deepStrictEqual([page.urls(), page.counts()], [urls, [0, 1, 2, 3]], 'every entry keeps its address');
    }
    for (let at = 1; at < 4; at += 1) {
      await page.forward();
      assert.deepStrictEqual([page.stands(), page.shown.at(-1)], [[urls[at], at + 1, 6, false], urls[at]]);
    }
    page.history.go(-3);
    await page.clock.advance(50);
    assert.deepStrictEqual([page.stands(), page.record.left], [['', 1, 6, false], []]);
    await page.back();
    assert.deepStrictEqual([page.record.left, page.record.reloads], [['http://elsewhere.test/'], []], 'and then the page before the journal');
  });
}

historyCase('leaving: a page loaded again on an entry past the first knows its steps, also when the view writes first', async () => {
  for (const [write, pressed] of [[null, []], ['replace', []], ['push', []], ['replace', ['#more']], ['push', ['#more']]]) {
    const before = await hashPage();
    await before.type('#note');
    await before.type('#other');
    const page = await hashPage({ from: before.history, write, pressed });
    assert.deepStrictEqual(page.counts(), Array.from({ length: 3 + pressed.length + (write === 'push') }, (_, n) => n), `${write} ${pressed}`);
    const at = page.history.index();
    page.words = true;
    await page.back();
    await page.answer(false);
    assert.deepStrictEqual([page.history.index(), page.words], [at, true], String(write));
    await page.back();
    await page.answer(true);
    assert.deepStrictEqual([page.history.index(), page.asked.length, page.record.left, page.record.reloads], [at - 1, 2, [], []], String(write));
  }
});

// A draft on the entry that was emptied, before the page had its files or later.
for (const [when, answers] of ['early', 'on the first', 'later', 'loaded again'].flatMap((when) => [[when, [false, false, true]], [when, [true]]])) {
  historyCase(`leaving: off an entry whose hash was pressed again a back asks once, a no keeps the draft, and a yes goes one step (${when}, ${answers})`, async () => {
    let page = await hashPage({ named: false, early: when === 'early' ? ['#note', '#note'] : [] });
    if (when !== 'early') {
      if (when !== 'on the first') await page.type('#one');
      await page.type('#note');
      await page.type('#note');
    }
    if (when === 'loaded again') page = await hashPage({ named: false, from: page.history });
    const last = page.history.index();
    const before = page.urls().at(-2);
    const id = page.window.solRouter.held().entryId;
    page.draft();
    for (const yes of answers) {
      const asked = page.asked.length;
      await page.back();
      await page.clock.advance(100);
      assert.strictEqual(page.asked.length, asked + 1);
      await page.answer(yes);
      await page.clock.advance(100);
      assert.deepStrictEqual([page.location.hash, page.history.index(), page.words, page.record.left], [yes ? before : '#note', yes ? last - 1 : last, !yes, []]);
      // The same entry, and its number goes with the others again.
      if (!yes && when !== 'loaded again') assert.deepStrictEqual([page.ids().at(-1), page.counts()], [id, Array.from({ length: last }, (_, n) => n)]);
      if (!yes) assert.strictEqual(page.history.entries.length, last + 1);
    }
    // And from there on as any other: the next back goes one more, or out of the dashboard.
    await page.back();
    await page.clock.advance(100);
    assert.deepStrictEqual([page.history.index(), page.words, page.record.reloads], [last - 2, false, []]);
  });
}

// Two backs at once can go on to an older entry with the page's own address, while the
// page is still on its way back to its own. `released`: a tab from before the update.
// `opened again`: the address was opened once more, and that entry left.
for (const from of ['released', 'opened again']) {
  for (const backs of [2, 3]) {
    historyCase(`leaving: ${backs} backs at once, with an older entry of the same address behind (${from}), never leave with words unasked`, async () => {
      let page = await hashPage({ named: false });
      await page.type('#one');
      if (from === 'opened again') await page.type('#one');
      await page.type('#two');
      if (from === 'released') {
        page.history.entries.slice(1).forEach((entry, n) => { entry.state = { solRoute: { id: `old-${n}`, owner: 'view', at: 0 } }; });
        page = await hashPage({ named: false, from: page.history });
      }
      await page.type('#one');
      slowly(page);
      page.draft();
      for (let n = 0; n < backs; n += 1) page.history.go(-1);
      await page.landAll();
      // Every step from here with words is asked about, until there is none left to take.
      for (const yes of [false, false, true, false, true]) {
        if (!page.words) page.draft();
        if (page.asked.at(-1)?.done !== false) { page.history.go(-1); await page.landAll(); }
        const where = `${yes}, ${page.asked.length}: ${entriesOf(page)} on ${page.history.index()}`;
        assert.deepStrictEqual([page.record.left, page.record.reloads, page.words], [[], [], true], where);
        assert.strictEqual(page.asked.at(-1)?.done, false, `asked: ${where}`);
        await page.answer(yes);
        await page.landAll();
        assert.deepStrictEqual([page.record.left, page.words], [[], !yes], where);
        assert.strictEqual(new Set(page.ids().filter(Boolean)).size, page.ids().filter(Boolean).length, `no two entries are one: ${where}`);
      }
    });
  }
}

// One step of the browser's history list, so nothing is told of the entry in between.
for (const cut of [false, true]) {
  historyCase(`leaving: a jump of two to an older entry of the same address, emptied, isn't the page's own${cut ? ', nor after a hash from there' : ''}`, async () => {
    const page = await hashPage({ named: false });
    await page.type('#one');
    await page.type('#one');
    await page.type('#two');
    await page.type('#one');
    if (!cut) page.draft();
    page.history.go(-2);
    await page.clock.advance(100);
    const where = () => `${entriesOf(page)} on ${page.history.index()}`;
    const apart = () => {
      const ids = page.ids().filter(Boolean);
      assert.strictEqual(new Set(ids).size, ids.length, `no two entries are one: ${where()}`);
    };
    // A question is up. A no keeps the words, what is drawn and its address; a yes loses the words only.
    const answers = async (asked, yes) => {
      assert.deepStrictEqual([page.asked.length, page.asked.at(-1)?.done, page.words], [asked + 1, false, true], `asked once: ${where()}`);
      const shown = [...page.shown];
      await page.answer(yes);
      await page.clock.advance(100);
      assert.deepStrictEqual([page.words, page.record.left, page.record.reloads, page.asked.length], [!yes, [], [], asked + 1], where());
      if (!yes) assert.deepStrictEqual([page.shown, page.location.hash || ''], [shown, shown.at(-1)], `the page stayed: ${where()}`);
      else assert.strictEqual(page.location.hash || '', page.shown.at(-1), where());
      apart();
    };
    apart();
    if (cut) {
      await page.type('#three');
      page.draft();
    } else {
      await answers(0, false);
    }
    let backs = 0;
    for (const yes of [false, true, false, true, false, true]) {
      // The dashboard's first entry: a step back from there is the browser's.
      if (page.history.index() === 1) break;
      if (!page.words) page.draft();
      const asked = page.asked.length;
      await page.back();
      await page.clock.advance(100);
      await answers(asked, yes);
      backs += 1;
    }
    assert.ok(backs >= 4, `${backs} backs: ${where()}`);
    assert.strictEqual(page.words, false);
  });
}

// The page stands on an entry from before the update, with a glance over it.
for (const stays of [false, true]) {
  historyCase(`layers: a jump of two past ${stays ? 'a glance that stays' : 'an open glance'} to an entry from before the update is asked about, and never ends on it`, async () => {
    let page = await hashPage({ named: false });
    await page.type('#one');
    page.history.entries.slice(1).forEach((entry, n) => { entry.state = { solRoute: { id: `old-${n}`, owner: 'view', at: n } }; });
    page = await hashPage({ named: false, from: page.history });
    page.shown = ['#one'];
    const where = () => `${entriesOf(page)} on ${page.history.index()}`;
    const same = (told, yes = false) => {
      assert.deepStrictEqual([page.asked.length, page.words, page.record.left, page.record.reloads], [told, !yes, [], []], where());
      assert.deepStrictEqual([page.urls()[0], page.ids()[0]], ['', 'old-0'], `the older entry is as it was: ${where()}`);
      // The glance's own entry is the page's a second time.
      const ids = page.history.entries.filter((entry) => entry.state && !entry.state.solRoute.spare).map((entry) => entry.state.solRoute.id);
      assert.strictEqual(new Set(ids).size, ids.length, `no two entries are one: ${where()}`);
      assert.strictEqual(page.location.hash || '', page.shown.at(-1), where());
    };
    let closed = 0;
    let over = stays;
    const { solRouter } = page.window;
    const onBack = () => { if (over) { over = false; solRouter.holdBack(onBack); } else closed += 1; };
    page.draft();
    solRouter.holdBack(onBack);
    page.history.go(-2);
    await page.clock.advance(2500);
    if (stays) {
      // Nothing left the page: the glance is still there, on an entry of its own.
      assert.deepStrictEqual([closed, solRouter.backState()], [0, 'layer'], where());
      same(0);
      await page.back();
      await page.clock.advance(2500);
      assert.deepStrictEqual([closed, solRouter.backState()], [1, 'none'], where());
      same(0);
      await page.back();
    }
    assert.strictEqual(closed, 1);
    for (const [told, yes] of [[1, false], [2, false], [3, true]]) {
      if (told > 1) await page.back();
      await page.clock.advance(100);
      assert.strictEqual(page.asked.at(-1)?.done, false, `asked: ${where()}`);
      await page.answer(yes);
      await page.clock.advance(2500);
      same(told, yes);
    }
  });
}

// The entry was never this page's, so nothing of it was kept.
for (const how of ['the same view', 'another view']) for (const by of ['the phone', 'the page']) for (const round of [false, true]) {
  historyCase(`phone back: a link followed from an entry from before the update, of ${how}${round ? ', left and come back to' : ''}, goes back to it, by ${by}`, async () => {
    let page = await hashPage({ named: false });
    if (how === 'the same view') await page.type('#one'); else await page.press('/app/sources/?item=7');
    page.history.entries.slice(1).forEach((entry, n) => { entry.state = { solRoute: { id: `old-${n}`, owner: how === 'the same view' ? 'view' : 'router', at: n } }; });
    const from = page.history;
    page = how === 'the same view' ? await hashPage({ named: false, from }) : await keeperPage('sources', '?item=7', { from });
    const { solRouter } = page.window;
    await page.back();
    await page.clock.advance(300);
    if (round) for (const step of [1, -1]) {
      page.history.go(step);
      await page.clock.advance(300);
    }
    assert.deepStrictEqual([page.address(), page.location.hash || '', solRouter.backState()], ['/app/support/', '', 'none']);
    page.link('/app/sources/?item=7').setAttribute('href', '/app/agents/?about=3');
    await page.press('/app/agents/?about=3');
    await page.clock.advance(300);
    assert.deepStrictEqual([page.address(), solRouter.backState(), last(page.returns)?.view], ['/app/agents/?about=3', 'link', 'support'], entriesOf(page).join());
    if (by === 'the phone') assert.strictEqual(solRouter.back(), true); else last(page.returns).onReturn();
    await page.clock.advance(1500);
    // The same entry, and not one more. The next back goes to what was before it.
    assert.deepStrictEqual([page.address(), page.history.index(), page.history.length, solRouter.backState()], ['/app/support/', 1, 3, 'none'], entriesOf(page).join());
    assert.strictEqual(page.history.entries[1].state.solRoute.id, 'old-0');
    await page.back();
    await page.clock.advance(1500);
    assert.strictEqual(page.history.index(), 0, entriesOf(page).join());
  });
}

// Nobody knows how the owner came to it, so there is no way back to show there, and one
// from the next link leads to it.
for (const same of [false, true]) {
  historyCase(`places: a jump past where the detour began to an entry from before the update${same ? ' of the view on the page' : ''} shows no way back`, async () => {
    let page = same ? await keeperPage('agents') : await keeperPage();
    await page.press('/app/sources/?item=7');
    page.history.entries.slice(1).forEach((entry, n) => { entry.state = { solRoute: { id: `old-${n}`, owner: 'router', at: n } }; });
    page = await keeperPage('sources', '?item=7', { from: page.history });
    await page.press('/app/agents/?about=3');
    await page.clock.advance(300);
    assert.strictEqual(last(page.returns)?.view, 'sources', 'control');
    page.history.go(-2);
    await page.clock.advance(1500);
    const view = same ? 'agents' : 'support';
    assert.deepStrictEqual([page.view(view), page.history.index(), last(page.returns)?.view ?? null], [true, 1, null], entriesOf(page).join());
    page.link('/app/sources/?item=7').setAttribute('href', '/app/sources/?item=8');
    await page.press('/app/sources/?item=8');
    await page.clock.advance(300);
    assert.deepStrictEqual([page.address(), last(page.returns)?.view], ['/app/sources/?item=8', view], entriesOf(page).join());
    last(page.returns).onReturn();
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.view(view), page.history.index(), page.history.entries[1].state.solRoute.id, last(page.returns)?.view ?? null], [true, 1, 'old-0', null], entriesOf(page).join());
  });
}

// A view keeps one unfinished place. A second one is only in the way back to it, so that
// one stays until the owner has gone back or let it go.
const editor = (view) => {
  // It has in hand what it was opened with.
  view.draws = () => { const text = last(view.places); view.save = text ? { state: text, unfinished: true } : {}; };
  view.write = (text) => { view.save = { state: { text }, unfinished: true }; };
  view.text = () => view.save.state?.text ?? null;
};

// Two unfinished texts in support: the first waits for the menu, the second was left by
// its link to an item. The entry before the second is agents, or support without either.
async function twoDrafts({ old = false, before = 'agents', second = 'second' } = {}) {
  let page = await keeperPage(before);
  const at = before === 'support' ? '/app/support/one' : '/app/support/';
  if (before === 'support') await page.press(at); else await page.menu('support');
  if (old) {
    page.history.entries.slice(1).forEach((entry, n) => { entry.state = { solRoute: { id: `old-${n}`, owner: 'router', at: n } }; });
    page = await keeperPage('support', at.slice('/app/support/'.length), { from: page.history });
  }
  page.second = at;
  const { support } = page.kept;
  editor(support);
  await page.menu('agents');
  await page.menu('support');
  support.write('first');
  await page.menu('agents');
  page.history.go(-3);
  await page.clock.advance(1500);
  page.where = () => `${entriesOf(page)} on ${page.history.index()}, asked ${page.asked.length}`;
  assert.deepStrictEqual([page.address(), page.history.index(), support.text(), page.asked.length], [at, 2, null, 0], page.where());
  if (second) support.write(second);
  await page.press('/app/sources/?item=7');
  await page.clock.advance(300);
  assert.deepStrictEqual([page.view('sources'), page.asked.length, last(page.returns)?.view], [true, 0, 'support'], page.where());
  return page;
}

for (const old of [false, true]) for (const before of ['agents', 'support']) for (const by of ['a jump of two', 'two backs, the first still opening']) for (const next of ['a link', 'a step of the view', 'the menu']) {
  historyCase(`places: a second unfinished work stays within reach after ${by} past it to ${before}${old ? ' from before the update' : ''}, then ${next}`, async () => {
    const page = await twoDrafts({ old, before });
    const { support, agents, sources } = page.kept;
    if (by === 'a jump of two') page.history.go(-2); else {
      support.wait = new Promise(() => {});
      page.history.back();
      await page.clock.advance(20);
      support.wait = undefined;
      page.history.back();
    }
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.view(before), page.history.index(), page.asked.length], [true, 1, 0], page.where());
    assert.strictEqual(before === 'support' ? support.text() : null, null, 'neither is on the page');
    if (next === 'the menu') {
      await page.menu(before === 'support' ? 'agents' : 'support');
      assert.strictEqual(page.asked.length, 1, `asked: ${page.where()}`);
      await page.answer(false);
      await page.clock.advance(300);
    } else if (next === 'a link') {
      page.link('/app/sources/?item=7').setAttribute('href', '/app/sources/?item=8');
      await page.press('/app/sources/?item=8');
      await page.clock.advance(300);
      assert.deepStrictEqual([page.address(), page.asked.length], ['/app/sources/?item=8', 0], page.where());
    } else {
      page.kept[before].ctx.history.push(`/app/${before}/?about=5`);
      await page.clock.advance(300);
    }
    const asked = page.asked.length;
    const to = last(page.returns);
    assert.strictEqual(to?.view, 'support', `the way back is there: ${page.where()}`);
    to.onReturn();
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.view('support'), support.text(), page.asked.length], [true, 'second', asked], page.where());
    // The menu lets it go only with a yes, and still opens the first.
    await page.menu('agents');
    assert.strictEqual(page.asked.length, asked + 1, page.where());
    await page.answer(false);
    assert.deepStrictEqual([page.view('support'), support.text()], [true, 'second'], page.where());
    await page.menu('agents');
    await page.answer(true);
    await page.clock.advance(300);
    await page.menu('support');
    await page.clock.advance(300);
    assert.deepStrictEqual([support.text(), page.asked.length, last(page.returns) ?? null], ['first', asked + 2, null], page.where());
  });
}

for (const old of [false, true]) for (const before of ['agents', 'support']) {
  historyCase(`places: back to a second unfinished work, and back again past it to ${before}${old ? ' from before the update' : ''}, asks`, async () => {
    const page = await twoDrafts({ old, before });
    const { support } = page.kept;
    await page.back();
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.address(), support.text(), page.asked.length, last(page.returns) ?? null], [page.second, 'second', 0, null], page.where());
    for (const yes of [false, true]) {
      await page.back();
      await page.clock.advance(100);
      assert.strictEqual(page.asked.at(-1)?.done, false, page.where());
      await page.answer(yes);
      await page.clock.advance(1500);
      if (!yes) assert.deepStrictEqual([page.address(), support.text()], [page.second, 'second'], page.where());
    }
    assert.deepStrictEqual([page.view(before), page.asked.length, last(page.returns) ?? null], [true, 2, null], page.where());
    await page.menu(before === 'support' ? 'agents' : 'support');
    if (before === 'support') await page.menu('support');
    await page.clock.advance(300);
    assert.deepStrictEqual([support.text(), page.asked.length], ['first', 2], page.where());
  });
}

for (const old of [false, true]) {
  historyCase(`places: a second unfinished work is there again on the way forward${old ? ', from an entry from before the update' : ''}`, async () => {
    const page = await twoDrafts({ old });
    const { support } = page.kept;
    page.history.go(-2);
    await page.clock.advance(1500);
    page.history.forward();
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.address(), support.text(), page.asked.length, last(page.returns) ?? null], [page.second, 'second', 0, null], page.where());
    await page.press('/app/sources/?item=7');
    await page.clock.advance(300);
    assert.deepStrictEqual([page.view('sources'), page.asked.length], [true, 0], page.where());
    await page.back();
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.address(), support.text()], [page.second, 'second'], page.where());
  });

  historyCase(`places: a second visit with nothing unfinished keeps no way back${old ? ' on an entry from before the update' : ''}`, async () => {
    const page = await twoDrafts({ old, second: null });
    page.history.go(-2);
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.view('agents'), last(page.returns) ?? null, page.asked.length], [true, null, 0], page.where());
    await page.menu('support');
    assert.deepStrictEqual([page.kept.support.text(), page.asked.length], ['first', 0], page.where());
  });
}

// The one on the page and the one behind the way back are asked about in turn, and
// nothing goes until both have a yes.
for (const last2 of [false, true]) {
  historyCase(`places: a yes for the work on the page and then a ${last2 ? 'yes lets both go' : 'no for the one behind the way back keep both'}`, async () => {
    const page = await twoDrafts({ before: 'support' });
    const { support } = page.kept;
    page.history.go(-2);
    await page.clock.advance(1500);
    support.write('third');
    const at = page.history.index();
    await page.menu('agents');
    assert.strictEqual(page.asked.length, 1, page.where());
    await page.answer(true);
    await page.clock.advance(300);
    assert.deepStrictEqual([page.asked.length, page.asked.at(-1).done], [2, false], page.where());
    await page.answer(last2);
    await page.clock.advance(300);
    if (last2) {
      assert.deepStrictEqual([page.view('agents'), last(page.returns) ?? null], [true, null], page.where());
    } else {
      assert.deepStrictEqual([page.address(), page.history.index(), support.text(), last(page.returns)?.view], ['/app/support/', at, 'third', 'support'], page.where());
      // The yes was for that press only.
      last(page.returns).onReturn();
      await page.clock.advance(100);
      assert.deepStrictEqual([page.asked.length, page.asked.at(-1).done], [3, false], page.where());
      await page.answer(true);
      await page.clock.advance(1500);
      assert.strictEqual(support.text(), 'second', page.where());
      await page.menu('agents');
      await page.answer(true);
      await page.clock.advance(300);
    }
    await page.menu('support');
    assert.strictEqual(support.text(), 'first', page.where());
  });
}

// What the owner let go is gone: no way back has it, and nothing asks about it again.
for (const old of [false, true]) for (const before of ['agents', 'support']) {
  historyCase(`places: a second unfinished work that was let go on the way back to ${before}${old ? ' from before the update' : ''} doesn't come back`, async () => {
    const page = await twoDrafts({ old, before });
    const { support } = page.kept;
    await page.back();
    await page.clock.advance(1500);
    await page.back();
    await page.clock.advance(100);
    await page.answer(true);
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.view(before), page.history.index(), page.asked.length], [true, 1, 1], page.where());
    // The question at a step of unknown length cut off what was further on.
    page.history.go(old ? 1 : 2);
    await page.clock.advance(1500);
    assert.ok(page.view(old ? 'support' : 'sources'), page.where());
    assert.strictEqual(page.window.solPlaces.risk({ intent: 'menu' }), null, page.where());
    last(page.returns)?.onReturn();
    await page.clock.advance(1500);
    assert.deepStrictEqual([support.text(), page.asked.length], [null, 1], page.where());
    await page.menu('agents');
    await page.menu('support');
    assert.deepStrictEqual([support.text(), page.asked.length], ['first', 1], page.where());
  });
}

// Forward to the page its link opened, whose way back is this work.
for (const old of [false, true]) for (const yes of [true, false]) {
  historyCase(`places: forward from a second unfinished work${old ? ' in a tab from before the update' : ''}, a ${yes ? 'yes lets it go' : 'no keeps it'}`, async () => {
    const page = await twoDrafts({ old });
    const { support } = page.kept;
    await page.back();
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.address(), support.text(), page.asked.length], [page.second, 'second', 0], page.where());
    page.history.forward();
    await page.clock.advance(100);
    assert.deepStrictEqual([page.asked.length, page.asked.at(-1)?.done], [1, false], page.where());
    await page.answer(yes);
    await page.clock.advance(1500);
    if (yes) {
      assert.ok(page.view('sources'), page.where());
      assert.strictEqual(page.window.solPlaces.risk({ intent: 'menu' }), null, page.where());
      last(page.returns)?.onReturn();
      await page.clock.advance(1500);
      assert.deepStrictEqual([support.text(), page.asked.length], [null, 1], page.where());
    } else {
      assert.deepStrictEqual([page.address(), support.text()], [page.second, 'second'], page.where());
      // Its link still makes it the way back, and nothing asks.
      await page.press('/app/sources/?item=7');
      await page.clock.advance(300);
      assert.deepStrictEqual([page.view('sources'), page.asked.length, last(page.returns)?.view], [true, 1, 'support'], page.where());
      last(page.returns).onReturn();
      await page.clock.advance(1500);
      assert.deepStrictEqual([support.text(), page.asked.length], ['second', 1], page.where());
      support.save = {};
    }
    await page.menu('agents');
    await page.menu('support');
    assert.deepStrictEqual([support.text(), page.asked.length], ['first', 1], page.where());
  });
}

// In a tab from before the update a no gives the page an entry of its own, after the page its
// link opened. However the work ends there, it isn't the way back of that page any more. What
// the owner keeps is there as they have it now. The first work waits for the menu throughout.
for (const how of ['sent', 'let go', 'written on and let go', 'kept', 'written on and kept']) {
  const keeps = how.endsWith('kept'); const newer = how.startsWith('written on') ? 'second, newer' : 'second';
  historyCase(`places: a second unfinished work that is ${how} after a no, in a tab from before the update, stays ${keeps ? 'as it is now' : 'gone'}`, async () => {
    const page = await twoDrafts({ old: true });
    const { support } = page.kept;
    // Past it to the older entry and forward again: which way the browser went is lost.
    page.history.go(-2);
    await page.clock.advance(1500);
    page.history.forward();
    await page.clock.advance(1500);
    assert.deepStrictEqual([support.text(), page.asked.length], ['second', 0], page.where());
    const entry = page.history.index();
    page.history.forward();
    await page.clock.advance(100);
    await page.answer(false);
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.address(), support.text(), page.asked.length, page.history.index()], [page.second, 'second', 1, entry + 2], page.where());
    if (how === 'sent') support.save = {}; else support.write(newer);
    await page.back();
    await page.clock.advance(1500);
    if (how !== 'sent') {
      assert.strictEqual(page.asked.length, 2, page.where());
      await page.answer(!keeps);
      await page.clock.advance(1500);
    }
    if (keeps) {
      assert.deepStrictEqual([page.view('support'), support.text()], [true, newer], page.where());
      await page.press('/app/sources/?item=7');
      await page.clock.advance(300);
      assert.deepStrictEqual([page.view('sources'), page.asked.length, last(page.returns)?.view], [true, 2, 'support'], page.where());
      last(page.returns).onReturn();
      await page.clock.advance(1500);
      assert.deepStrictEqual([support.text(), page.asked.length], [newer, 2], page.where());
      await page.menu('agents');
      assert.strictEqual(page.asked.length, 3, page.where());
      await page.answer(true);
      await page.clock.advance(1500);
      await page.menu('support');
      assert.deepStrictEqual([support.text(), page.asked.length], ['first', 3], page.where());
      return;
    }
    const asked = page.asked.length;
    assert.deepStrictEqual([page.view('sources'), page.window.solPlaces.risk({ intent: 'menu' })], [true, null], page.where());
    assert.strictEqual(last(page.returns)?.view, 'support', page.where());
    last(page.returns).onReturn();
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.view('support'), support.text() || null, page.asked.length], [true, null, asked], page.where());
    await page.menu('agents');
    await page.menu('support');
    assert.deepStrictEqual([support.text(), page.asked.length], ['first', asked], page.where());
  });
}

// The view goes on to another item by itself after its work was opened again. The way back stays
// where its link was, and has the work only for as long as there is some.
async function reopened({ first = false } = {}) {
  const page = await keeperPage('agents');
  const { support } = page.kept;
  editor(support);
  await page.menu('support');
  support.ctx.history.push('/app/support/#one');
  if (first) {
    await page.menu('agents');
    await page.menu('support');
    support.write('first');
    await page.menu('agents');
    page.history.go(-3);
    await page.clock.advance(1500);
    support.write('second');
  }
  page.item = () => page.location.pathname + page.location.search + page.location.hash;
  page.where = () => `${entriesOf(page)} on ${page.history.index()}, asked ${page.asked.length}`;
  assert.deepStrictEqual([page.item(), page.asked.length], ['/app/support/#one', 0], page.where());
  ownLink(page, '/app/sources/?item=7');
  await page.clock.advance(300);
  assert.deepStrictEqual([page.view('sources'), last(page.returns)?.view, page.asked.length], [true, 'support', 0], page.where());
  return page;
}
const returned = async (page) => {
  assert.deepStrictEqual([page.view('sources'), last(page.returns)?.view, page.window.solPlaces.risk({ intent: 'menu' })], [true, 'support', null], page.where());
  const asked = page.asked.length;
  last(page.returns).onReturn();
  await page.clock.advance(1500);
  assert.deepStrictEqual([page.item(), page.kept.support.text(), page.asked.length], ['/app/support/#one', null, asked], page.where());
};

historyCase('places: the way back leads to the item its link was on, also after a jump over it', async () => {
  const page = await reopened();
  await page.back();
  await page.clock.advance(1500);
  assert.strictEqual(page.item(), '/app/support/#one', page.where());
  await page.back();
  await page.clock.advance(1500);
  assert.strictEqual(page.item(), '/app/support/', page.where());
  page.history.go(2);
  await page.clock.advance(1500);
  assert.strictEqual(page.asked.length, 0, page.where());
  await returned(page);
});

historyCase('places: a second unfinished work let go after the view went on is gone from the way back, which stays', async () => {
  const page = await reopened({ first: true });
  const { support } = page.kept;
  await page.back();
  await page.clock.advance(1500);
  assert.deepStrictEqual([page.item(), support.text()], ['/app/support/#one', 'second'], page.where());
  await page.back();
  await page.clock.advance(1500);
  page.history.go(page.item() === '/app/support/' ? 2 : 1);
  await page.clock.advance(100);
  assert.ok(page.asked.length && !page.asked.at(-1).done, page.where());
  await page.answer(true);
  await page.clock.advance(1500);
  await returned(page);
  await page.menu('agents');
  await page.menu('support');
  assert.strictEqual(support.text(), 'first', page.where());
});

for (const kept of [false, true]) {
  historyCase(`places: a second unfinished work ${kept ? 'written on' : 'sent'} after the view went on is ${kept ? 'as it is now' : 'gone'} on the way back of a page before`, async () => {
    const page = await keeperPage('agents');
    const { support } = page.kept;
    editor(support);
    page.item = () => page.location.pathname + page.location.search + page.location.hash;
    page.where = () => `${entriesOf(page)} on ${page.history.index()}, asked ${page.asked.length}`;
    await page.menu('support');
    await page.menu('agents');
    await page.menu('support');
    support.write('first');
    await page.menu('agents');
    page.history.go(-3);
    await page.clock.advance(1500);
    support.write('second');
    ownLink(page, '/app/sources/?item=7');
    await page.clock.advance(300);
    // The page before has the way back too, and is opened again with it.
    page.history.go(-2);
    await page.clock.advance(1500);
    ownLink(page, '/app/agents/');
    await page.clock.advance(300);
    page.history.go(1);
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.item(), support.text(), page.asked.length], ['/app/support/', 'second', 0], page.where());
    support.ctx.history.push('/app/support/#two');
    await page.clock.advance(300);
    if (kept) support.write('newer');
    else support.save = {};
    ownLink(page, '/app/sources/?item=8');
    await page.clock.advance(300);
    page.history.go(-3);
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.item(), last(page.returns)?.view, page.asked.length], ['/app/agents/', 'support', 0], page.where());
    assert.strictEqual(!!page.window.solPlaces.risk({ intent: 'menu' }), kept, page.where());
    last(page.returns).onReturn();
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.item(), support.text(), page.asked.length], [kept ? '/app/support/#two' : '/app/support/', kept ? 'newer' : null, 0], page.where());
  });
}

// The view's only unfinished work, on an item it was opened again on and then went on from.
async function firstReopened({ fails = false } = {}) {
  const page = await keeperPage('agents');
  const { support } = page.kept;
  editor(support);
  page.item = () => page.location.pathname + page.location.search + page.location.hash;
  page.where = () => `${entriesOf(page)} on ${page.history.index()}, asked ${page.asked.length}`;
  await page.menu('support');
  support.ctx.history.push('/app/support/#one');
  support.write('words');
  ownLink(page, '/app/sources/?item=7');
  await page.clock.advance(300);
  support.fails = fails;
  await page.back();
  await page.clock.advance(1500);
  if (!fails) {
    assert.deepStrictEqual([page.item(), support.text()], ['/app/support/#one', 'words'], page.where());
    support.write('newer words');
  }
  await page.back();
  await page.clock.advance(1500);
  assert.deepStrictEqual([page.item(), page.asked.length], ['/app/support/', 0], page.where());
  support.fails = false;
  return page;
}

for (const fails of [false, true]) {
  historyCase(`places: the way back has the only unfinished work, also after a jump over its item${fails ? ' that failed to open' : ''}`, async () => {
    const page = await firstReopened({ fails });
    page.history.go(2);
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.view('sources'), last(page.returns)?.view, page.asked.length], [true, 'support', 0], page.where());
    last(page.returns).onReturn();
    await page.clock.advance(1500);
    // The view had gone on to the list, and that is where the way back leads, with the words.
    assert.deepStrictEqual([page.item(), page.kept.support.text(), page.asked.length], ['/app/support/', fails ? 'words' : 'newer words', 0], page.where());
  });
}

historyCase('menu: a view that failed to open is opened again with its unfinished work, not loaded afresh', async () => {
  const page = await firstReopened({ fails: true });
  await page.menu('support');
  await page.clock.advance(1500);
  assert.deepStrictEqual([page.item(), page.kept.support.text(), page.asked.length], ['/app/support/#one', 'words', 0], page.where());
});

historyCase('places: a second unfinished work let go by opening the same address again is gone from the way back', async () => {
  const page = await reopened({ first: true });
  const { support } = page.kept;
  await page.back();
  await page.clock.advance(1500);
  await page.back();
  await page.clock.advance(1500);
  if (page.asked.length && !page.asked.at(-1).done) await page.answer(true);
  assert.deepStrictEqual([page.item(), support.text()], ['/app/support/', 'second'], page.where());
  const asked = page.asked.length;
  ownLink(page, '/app/support/');
  await page.clock.advance(300);
  assert.strictEqual(page.asked.length, asked + 1, page.where());
  await page.answer(true);
  await page.clock.advance(1500);
  page.history.go(2);
  await page.clock.advance(1500);
  assert.strictEqual(page.asked.length, asked + 1, page.where());
  await returned(page);
});

// A plain link in the page itself, not the menu's.
function ownLink(page, href, { stays = false } = {}) {
  const link = page.document.createElement('a');
  link.setAttribute('href', href);
  page.document.getElementById('main-content').appendChild(link);
  const event = link.click();
  if (!stays) link.remove();
  return event;
}

// Agents with words, and support opened from there by a link, so the way back is to agents.
// A step lands a moment after it is asked for, and a link nobody took is the browser's, which
// goes by the entry it is on and not by the page.
const WAY = '/app/support/?item=3';
async function wayBack({ old = false } = {}) {
  let page = await keeperPage('sources');
  await page.menu('agents');
  if (old) {
    page.history.entries.slice(1).forEach((entry, n) => { entry.state = { solRoute: { id: `old-${n}`, owner: 'router', at: n } }; });
    page = await keeperPage('agents', '', { from: page.history });
  }
  const { agents, support } = page.kept;
  editor(agents);
  agents.write('words');
  assert.ok(ownLink(page, WAY).defaultPrevented);
  await page.clock.advance(300);
  editor(support);
  const go = page.history.go;
  page.history.go = (delta) => { page.window.setTimeout(() => go(delta), 20); };
  const browser = (href) => {
    const url = new URL(href, page.location.href);
    if (href.includes('#') && url.pathname === page.location.pathname && url.search === page.location.search) page.history.hash(url.hash || '#');
    else page.location.assign(url.href);
  };
  page.document.follows = (link) => browser(link.getAttribute('href'));
  // The browser's hash, as code sets it.
  Object.defineProperty(page.location, 'hash', { get: () => new URL(page.location.href).hash, set: (value) => page.history.hash(value || '#'), configurable: true });
  page.ask = (how, href) => { if (how === 'a link') return ownLink(page, href, { stays: true }); return page.window.solRouter.navigate(href) || browser(href); };
  // A back whose view is still being read, `steps` away.
  page.pending = async (steps, name = steps === -1 ? 'agents' : 'sources') => {
    const kept = page.kept[name];
    let done;
    kept.wait = new Promise((resolve) => { done = resolve; });
    page.history.go(steps);
    await page.clock.advance(100);
    assert.ok(page.window.solMoves.current() && page.view('support'), page.where());
    return () => { kept.wait = undefined; done(); };
  };
  page.whole = () => page.location.pathname + page.location.search + page.location.hash;
  page.where = () => `${entriesOf(page)} on ${page.history.index()}, asked ${page.asked.length}`;
  page.loads = () => page.record.assigned.length + page.record.reloads.length + page.record.left.length;
  assert.deepStrictEqual([page.whole(), page.history.index(), last(page.returns)?.view], [WAY, 3, 'agents'], page.where());
  return page;
}
const settled = (page) => page.clock.advance(1500);

// "Back to" while a back is being read: the one that goes there is that step already, one
// that went past it turns round, and pressed twice it is still one step.
for (const old of [false, true]) for (const [steps, presses] of [[0, 1], [0, 2], [-1, 1], [-1, 2], [-2, 1], [-2, 2]]) {
  historyCase(`away: "back to" pressed ${presses === 1 ? 'once' : 'twice'} ${steps ? `under a back ${steps === -1 ? 'that goes there' : 'that went past it'}` : 'with nothing pending'}${old ? ' in a tab from before the update' : ''} is one step, and loads nothing`, async () => {
    const page = await wayBack({ old });
    const { agents } = page.kept;
    const release = steps ? await page.pending(steps) : () => {};
    const back = last(page.returns);
    for (let n = 0; n < presses; n += 1) back.onReturn();
    release();
    await settled(page);
    assert.deepStrictEqual([page.view('agents'), agents.text(), page.asked.length, page.loads()], [true, 'words', 0, 0], page.where());
    if (!old || steps !== -2) assert.strictEqual(page.history.index(), 2, page.where());
    // The next back is only a back. How far one from before the update went isn't known, so
    // there the way back is a page of its own after the one it was pressed on.
    page.history.back();
    await settled(page);
    assert.deepStrictEqual([page.view(old && steps === -2 ? 'support' : 'sources'), page.loads(), page.asked.length], [true, 0, 0], page.where());
    await page.menu('agents');
    await settled(page);
    assert.strictEqual(agents.text(), 'words', page.where());
  });
}

historyCase('away: "back to" pressed again right after it got there and the page was opened again goes there again', async () => {
  const page = await wayBack();
  const press = async () => { last(page.returns).onReturn(); await page.clock.advance(200); };
  await press();
  assert.deepStrictEqual([page.view('agents'), page.history.index()], [true, 2], page.where());
  page.history.go(1);
  await page.clock.advance(200);
  assert.deepStrictEqual([page.view('support'), page.history.index()], [true, 3], page.where());
  await press();
  assert.deepStrictEqual([page.view('agents'), page.kept.agents.text(), page.history.index(), page.asked.length, page.loads()], [true, 'words', 2, 0, 0], page.where());
});

historyCase('away: "back to" pressed as a back is given up waits until the browser is back', async () => {
  const page = await wayBack();
  await page.pending(-2);
  page.kept.sources.wait = undefined;
  page.window.solRouter.openView('support');
  last(page.returns).onReturn();
  await settled(page);
  assert.deepStrictEqual([page.view('agents'), page.kept.agents.text(), page.history.index(), page.asked.length, page.loads()], [true, 'words', 2, 0, 0], page.where());
});

// A part of the page, by its name alone or its whole address, while the browser is elsewhere.
for (const old of [false, true]) for (const how of ['a link', 'code']) for (const [href, hash] of [['#two', '#two'], [`${WAY}#two`, '#two'], ['#', ''], [`${WAY}#`, '']]) for (const given of [false, true]) {
  historyCase(`away: ${href} by ${how} under a back ${given ? 'that was just given up' : 'that is being read'}${old ? ' in a tab from before the update' : ''} is a part of this page`, async () => {
    const page = await wayBack({ old });
    page.history.hash('#one');
    await settled(page);
    const drawn = page.kept.support.places.length;
    await page.pending(-2, 'agents');
    page.kept.agents.wait = undefined;
    if (given) page.window.solRouter.openView('support');
    page.ask(how, href);
    await settled(page);
    assert.deepStrictEqual([page.whole(), page.history.index(), page.kept.support.places.length, page.asked.length, page.loads()], [WAY + hash, 5, drawn, 0, 0], page.where());
    assert.ok(Number.isInteger(page.window.history.state?.solRoute?.at) && page.window.history.state.solRoute.id, page.where());
    page.history.back();
    await settled(page);
    assert.deepStrictEqual([page.whole(), page.history.index(), page.kept.support.places.length], [`${WAY}#one`, 4, drawn], page.where());
    page.history.go(-2);
    await settled(page);
    assert.deepStrictEqual([page.view('agents'), page.kept.agents.text(), page.asked.length, page.loads()], [true, 'words', 0, 0], page.where());
  });
}

// As "skip to workspace" does: its own handler takes the press, so there is no new address.
for (const steps of [-1, -2]) {
  historyCase(`away: a link that takes the press itself does so once the browser is back from a back of ${-steps}, and the page stays`, async () => {
    const page = await wayBack();
    const release = await page.pending(steps);
    const link = page.document.createElement('a');
    link.setAttribute('href', '#main-content');
    const taken = [];
    link.addEventListener('click', (event) => { event.preventDefault(); taken.push(page.whole()); });
    page.document.getElementById('main-content').appendChild(link);
    const [drawn, entries] = [page.kept.support.places.length, entriesOf(page)];
    link.click();
    assert.deepStrictEqual(taken, [], 'the browser is at another address');
    await settled(page);
    release();
    await settled(page);
    assert.deepStrictEqual([taken, page.whole(), page.history.index(), entriesOf(page)], [[WAY], WAY, 3, entries], page.where());
    assert.deepStrictEqual([page.view('support'), page.kept.support.places.length, page.asked.length, page.loads()], [true, drawn, 0, 0], page.where());
  });
}

// Another query of the view on the page is a page of its own here, and asks first.
for (const how of ['a link', 'code']) for (const yes of [false, true]) {
  historyCase(`away: another query of the view by ${how} under a back asks before the page is loaded, and ${yes ? 'yes loads it' : 'no stays'}`, async () => {
    const page = await wayBack();
    await page.pending(-1);
    page.kept.agents.wait = undefined;
    page.ask(how, '/app/support/?item=5#two');
    await settled(page);
    assert.deepStrictEqual([page.asked.length, page.asked[0]?.done, page.whole(), page.history.index(), page.loads()], [1, false, WAY, 3, 0], page.where());
    await page.answer(yes);
    await settled(page);
    if (yes) {
      assert.deepStrictEqual([Array.from(page.record.hrefs), page.record.reloads.length], [[`${ORIGIN}/app/support/?item=5#two`], 0], page.where());
      return;
    }
    page.history.back();
    await settled(page);
    assert.deepStrictEqual([page.view('agents'), page.kept.agents.text(), page.asked.length, page.loads()], [true, 'words', 1, 0], page.where());
  });
}

historyCase('away: another view by its whole address with a hash opens there, and the back is over', async () => {
  for (const how of ['a link', 'code']) {
    const page = await wayBack();
    await page.pending(-1);
    page.kept.agents.wait = undefined;
    page.ask(how, '/app/sources/?item=9#two');
    await settled(page);
    assert.deepStrictEqual([page.whole(), page.history.index(), page.asked.length, page.loads()], ['/app/sources/?item=9#two', 4, 0, 0], page.where());
    page.history.back();
    await settled(page);
    assert.deepStrictEqual([page.whole(), page.history.index()], [WAY, 3], page.where());
  }
});

historyCase('away: the newest press is the one that counts', async () => {
  let page = await wayBack();
  await page.pending(-1);
  page.kept.agents.wait = undefined;
  page.ask('a link', '#two');
  page.ask('a link', '#three');
  await settled(page);
  assert.deepStrictEqual([page.whole(), page.history.index()], [`${WAY}#three`, 4], page.where());
  for (const newer of ['the menu', 'another view by code', 'another view by code, still being read', 'a press on no link']) {
    page = await wayBack();
    await page.pending(-1);
    page.kept.agents.wait = undefined;
    page.ask('a link', '#two');
    let read = () => {};
    if (newer.endsWith('being read')) page.kept.sources.wait = new Promise((resolve) => { read = resolve; });
    if (newer === 'the menu') await page.menu('sources');
    else if (newer.startsWith('another view by code')) page.window.solRouter.navigate('/app/sources/');
    else page.document.getElementById('main-content').click();
    await settled(page);
    read();
    await settled(page);
    assert.deepStrictEqual([page.address(), page.history.index(), page.loads()], newer === 'a press on no link' ? [WAY, 3, 0] : ['/app/sources/', 4, 0], `${newer}: ${page.where()}`);
    assert.ok(!page.history.entries.some((entry) => entry.url.endsWith('#two')), page.where());
  }
});

// Pressed a moment ago, and by the time the browser is back it is something else.
for (const what of ['is taken away', 'is another person\'s now', 'is hidden', 'can\'t be used', 'is under a dialog', 'is under a glance', 'is covered by the lock', 'is on a page that is going']) {
  historyCase(`away: a link that ${what} by the time the browser is back opens nothing`, async () => {
    const page = await wayBack();
    await page.pending(-1);
    page.kept.agents.wait = undefined;
    page.ask('a link', '#two');
    const link = page.document.getElementById('main-content').walk().filter((node) => node.tagName === 'A').at(-1);
    assert.strictEqual(link.getAttribute('href'), '#two');
    let pressed = 0;
    link.addEventListener('click', () => { pressed += 1; });
    const lock = page.window.solDashboardLock;
    if (what === 'is taken away') link.remove();
    else if (what === 'is another person\'s now') link.setAttribute('href', '#three');
    else if (what === 'is hidden') link.setAttribute('hidden', '');
    else if (what === 'can\'t be used') link.setAttribute('aria-disabled', 'true');
    else if (what === 'is under a dialog') {
      const dialog = page.document.createElement('div');
      dialog.setAttribute('data-convey-active-dialog', '');
      page.document.body.appendChild(dialog);
    } else if (what === 'is under a glance') page.window.solRouter.holdBack(() => {});
    else if (what === 'is covered by the lock') page.window.solDashboardLock = Object.assign(Object.create(lock || null), { covered: true });
    else page.window.solDashboardLock = Object.assign(Object.create(lock || null), { left: true });
    await settled(page);
    assert.deepStrictEqual([pressed, page.location.hash, page.loads()], [0, '', 0], page.where());
  });
}

// A notice is a link with a listener of its own, that asks the router and then the browser.
historyCase('away: a notice that leads to a part of the page goes there once', async () => {
  for (const how of ['a link', 'code']) {
    const page = await wayBack();
    await page.pending(-1);
    page.kept.agents.wait = undefined;
    const href = `${WAY}#two`;
    let asked = 0;
    const card = page.document.createElement(how === 'a link' ? 'a' : 'button');
    if (how === 'a link') card.setAttribute('href', href);
    page.document.body.appendChild(card);
    card.addEventListener('click', (event) => {
      asked += 1;
      event.preventDefault();
      card.remove();
      if (!page.window.solRouter.navigate(href)) page.history.hash('#two');
    });
    card.click();
    await settled(page);
    assert.deepStrictEqual([page.whole(), page.history.index(), asked, page.loads()], [href, 4, 1, 0], `${how}: ${page.where()}`);
  }
});

historyCase('away: a link its view takes itself is heard once, when the browser is back', async () => {
  const page = await wayBack();
  await page.pending(-1);
  page.kept.agents.wait = undefined;
  const at = [];
  page.document.getElementById('main-content').addEventListener('click', (event) => {
    event.preventDefault();
    at.push(page.location.pathname + page.location.search);
  });
  page.ask('a link', '/app/support/?item=5');
  await settled(page);
  assert.deepStrictEqual([at, page.whole(), page.history.index(), page.asked.length, page.loads()], [[WAY], WAY, 3, 0, 0], page.where());
});

historyCase('leaving: a question leaves what is drawn already to finish', async () => {
  const page = await wayBack();
  const { support } = page.kept;
  let rest;
  let move;
  support.ctx.move('/app/support/?item=4', { mode: 'push', label: 'support' }, async (mine) => {
    move = mine;
    mine.commit();
    await new Promise((resolve) => { rest = resolve; });
  });
  await page.clock.advance(50);
  assert.deepStrictEqual([move.committed, page.address()], [true, '/app/support/?item=4'], page.where());
  support.blocks = { message: 'stop the upload?', action: 'stop' };
  page.window.solRouter.navigate('/app/sources/');
  await settled(page);
  assert.deepStrictEqual([page.asked.length, move.signal.aborted, page.view('support')], [1, false, true], page.where());
  await page.answer(false);
  rest();
  await settled(page);
  assert.deepStrictEqual([page.address(), page.loads()], ['/app/support/?item=4', 0], page.where());
});

// A yes is for one step. When the browser doesn't take it, or lands elsewhere, the next asks.
for (const next of [-1, -2]) {
  historyCase(`leaving: a yes whose step never came doesn't count for the next, ${next === -1 ? 'the same one later' : 'a longer one at once'}`, async () => {
    const page = await wayBack();
    const { support } = page.kept;
    support.blocks = { message: 'stop the upload?', action: 'stop' };
    page.history.back();
    await settled(page);
    assert.strictEqual(page.asked.length, 1, page.where());
    const { go } = page.history;
    page.history.go = () => {};
    await page.answer(true);
    page.history.go = go;
    if (next === -1) await settled(page);
    assert.ok(page.view('support'), page.where());
    page.history.go(next);
    await settled(page);
    assert.deepStrictEqual([page.asked.length, page.asked.at(-1).done, page.view('support'), page.loads()], [2, false, true, 0], page.where());
  });
}

// Every run counts from nought, so an entry of an older one can have the number the yes was for.
for (const named of [true, false]) historyCase(`leaving: a yes to the entry before is none to an older run's with the same number${named ? '' : ', where neither has a name'}`, async () => {
  const older = (await keeperPage('agents')).history.entries;
  older[1].state.solRoute.run = 'older';
  const page = await keeperPage('sources', '', { from: { entries: [...older, { url: `${ORIGIN}/app/sources/`, state: null }], index: () => 2 } });
  const at = (n) => page.history.entries[n].state.solRoute.at;
  await page.menu('support');
  const { support } = page.kept;
  support.blocks = { message: 'stop the upload?', action: 'stop' };
  assert.deepStrictEqual([at(1), at(2), page.history.index()], [0, 0, 3]);
  if (!named) [1, 2].forEach((n) => { delete page.history.entries[n].state.solRoute.id; });
  await page.back();
  await settled(page);
  assert.strictEqual(page.asked.length, 1);
  // The yes is that step, and a quick back of the owner's makes it one of two.
  const { go } = page.history;
  page.history.go = (delta) => go(delta - 1);
  await page.answer(true);
  page.history.go = go;
  await settled(page);
  assert.deepStrictEqual([page.asked.length, page.asked.at(-1).done, page.view('support'), page.address(), page.record.assigned.length], [2, false, true, '/app/support/', 0]);
  await page.answer(true);
  await settled(page);
  assert.strictEqual(page.view('support'), false);
});

// The entry the yes was for is gone when the view adds one of its own in its place.
historyCase('leaving: a yes to an entry is none to the one that took its place', async () => {
  const page = await keeperPage('support');
  const { support } = page.kept;
  await page.menu('sources');
  await page.back();
  await settled(page);
  support.blocks = { message: 'stop the upload?', action: 'stop' };
  page.history.forward();
  await settled(page);
  assert.strictEqual(page.asked.length, 1);
  const { go } = page.history;
  page.history.go = () => {};
  await page.answer(true);
  page.history.go = go;
  const number = page.history.entries[2].state.solRoute.at;
  support.ctx.history.push('/app/support/?w=1');
  support.ctx.history.push('/app/support/?w=2');
  assert.strictEqual(page.history.entries[2].state.solRoute.at, number);
  page.history.back();
  await page.clock.advance(20);
  let answer = null;
  support.ctx.confirmLoss({ back: true }).then((yes) => { answer = yes; });
  await settled(page);
  assert.deepStrictEqual([page.asked.length, page.asked.at(-1).done, answer], [2, false, null]);
});

// The page drawn again while its way back shows has that way back on its own entry too, so
// two entries lead to one text. A yes to the menu's question lets it go from both.
historyCase('places: a second unfinished work let go at the menu\'s question is gone from every way back', async () => {
  const page = await keeperPage('agents');
  const { sources } = page.kept;
  editor(sources);
  const where = () => `${entriesOf(page)} on ${page.history.index()}, asked ${page.asked.length}`;
  const go = async (steps) => { page.history.go(steps); await settled(page); };
  await page.menu('sources');
  await page.menu('agents');
  await page.menu('sources');
  sources.write('first');
  await page.menu('agents');
  await go(-3);
  assert.deepStrictEqual([page.view('sources'), sources.text()], [true, null], where());
  sources.write('second');
  ownLink(page, '/app/support/');
  await settled(page);
  await go(-2);
  assert.strictEqual(page.view('agents'), true, where());
  ownLink(page, '/app/agents/');
  await settled(page);
  await go(1);
  assert.deepStrictEqual([page.view('sources'), sources.text(), page.asked.length], [true, 'second', 0], where());
  ownLink(page, '/app/support/');
  await settled(page);
  await page.menu('agents');
  assert.strictEqual(page.asked.length, 1, where());
  await page.answer(true);
  await settled(page);
  assert.strictEqual(page.view('agents'), true, where());
  await go(-3);
  // The way back can still be offered, without the text.
  assert.deepStrictEqual([page.view('agents'), page.window.solPlaces.risk({ intent: 'menu' })], [true, null], where());
  if (last(page.returns)) {
    last(page.returns).onReturn();
    await settled(page);
    assert.deepStrictEqual([page.view('sources'), sources.text()], [true, null], where());
    await page.menu('agents');
    await settled(page);
  }
  await page.menu('sources');
  await settled(page);
  assert.deepStrictEqual([sources.text(), page.asked.length], ['first', 1], where());
});

historyCase('leaving: a page with a hash that failed is opened by the menu with what it keeps', async () => {
  const page = await keeperPage('sources');
  const { sources } = page.kept;
  sources.save = { state: { text: 'words' }, unfinished: true };
  await page.menu('support');
  sources.save = {};
  sources.fails = true;
  page.window.solRouter.navigate('/app/sources/');
  await settled(page);
  page.history.hash('#one');
  await page.clock.advance(50);
  assert.strictEqual(page.window.SolViews.current().state, 'error');
  sources.fails = false;
  await page.menu('sources');
  await settled(page);
  assert.deepStrictEqual([last(sources.places)?.text, page.location.hash, page.record.assigned.length], ['words', '', 0], JSON.stringify([sources.places, page.address(), page.location.hash, page.record.assigned]));
});

// An address without any `#`, asked for on a page that has one: the browser would load the
// page whole, and what the other views keep would go with it.
for (const how of ['the menu', 'a link', 'code']) for (const hash of ['#one', '']) {
  historyCase(`leaving: a page ${hash ? 'with' : 'without'} a hash, and its address without one by ${how}, loses nothing another view holds`, async () => {
    const page = await keeperPage('support');
    page.kept.sources.keepsNothing = true;
    page.kept.support.save = { state: { text: 'words' }, unfinished: true };
    await page.menu('sources');
    if (hash) page.history.hash(hash);
    await page.clock.advance(50);
    const drawn = page.kept.sources.places.length;
    const entries = page.history.entries.length;
    if (how === 'the menu') await page.menu('sources');
    else if (how === 'a link') { assert.ok(ownLink(page, '/app/sources/').defaultPrevented); await page.clock.advance(50); }
    else { assert.strictEqual(page.window.solRouter.navigate('/app/sources/'), true); await page.clock.advance(50); }
    await page.clock.advance(300);
    assert.deepStrictEqual([Array.from(page.record.assigned), page.asked.length], [[], 0], 'nothing loads the page whole, and nothing asks');
    // The menu leaves the part the owner is at. Anything else draws the page.
    const stays = hash && how === 'the menu';
    assert.strictEqual(page.location.pathname + page.location.hash, stays ? '/app/sources/#one' : '/app/sources/');
    assert.strictEqual(page.kept.sources.places.length, drawn + (stays ? 0 : 1));
    if (stays) assert.strictEqual(page.history.entries.length, entries);
    else if (hash) {
      assert.strictEqual(page.history.entries.length, entries + 1, 'an entry of its own');
      await page.back();
      await page.clock.advance(300);
      assert.strictEqual(page.location.pathname + page.location.hash, '/app/sources/#one', 'and back is the part before');
    }
    await page.menu('support');
    assert.strictEqual(last(page.kept.support.places)?.text, 'words');
  });
}

// Another path or query of the view is another place in it, with a hash or not.
historyCase('leaving: the menu on another path of the view on the page opens the view\'s own, with a hash there or not', async () => {
  const page = await keeperPage('support');
  page.kept.sources.keepsNothing = true;
  for (const hash of ['', '#one']) {
    ownLink(page, '/app/sources/one');
    await page.clock.advance(300);
    if (hash) page.history.hash(hash);
    await page.clock.advance(300);
    assert.strictEqual(page.location.pathname + page.location.hash, `/app/sources/one${hash}`);
    await page.menu('sources');
    await page.clock.advance(300);
    assert.strictEqual(page.location.pathname + page.location.hash, '/app/sources/');
  }
  assert.deepStrictEqual(Array.from(page.record.assigned), []);
});

historyCase('leaving: the menu on another query of the view on the page asks before it loads the page whole', async () => {
  const page = await keeperPage('support');
  page.kept.sources.keepsNothing = true;
  page.kept.support.save = { state: { text: 'hidden' }, unfinished: true };
  await page.press('/app/sources/?item=7');
  page.history.hash('#one');
  await page.clock.advance(50);
  await page.menu('sources');
  await page.clock.advance(300);
  assert.deepStrictEqual([page.asked.length, page.asked[0]?.done, page.location.search + page.location.hash], [1, false, '?item=7#one']);
  assert.deepStrictEqual(Array.from(page.record.assigned), []);
});

asyncCase('leaving: a page that isn\'t the router\'s to draw loads at its address without the hash, as ever', async () => {
  const page = makePage({ pathname: '/app/settings/' });
  page.answerAll();
  await page.boot('settings');
  page.history.hash('#one');
  await page.clock.advance(50);
  assert.ok(ownLink(page, '/app/settings/').defaultPrevented);
  await page.clock.advance(300);
  assert.deepStrictEqual(Array.from(page.record.assigned), ['/app/settings/']);
});

historyCase('leaving: a page with a hash that failed is drawn again by the menu', async () => {
  const page = await keeperPage('sources');
  page.kept.sources.keepsNothing = true;
  page.history.hash('#one');
  await page.clock.advance(50);
  page.kept.sources.fails = true;
  await page.press('/app/agents/');
  await page.back();
  await page.clock.advance(300);
  page.kept.sources.fails = false;
  const drawn = page.kept.sources.places.length;
  await page.menu('sources');
  await page.clock.advance(300);
  assert.deepStrictEqual([page.kept.sources.places.length, Array.from(page.record.assigned)], [drawn + 1, []]);
});

historyCase('leaving: a page with a hash and words, and a link to its address without one, asks about those words alone', async () => {
  const page = await keeperPage('support');
  page.kept.support.save = { state: { text: 'hidden' }, unfinished: true };
  await page.menu('sources');
  page.history.hash('#one');
  await page.clock.advance(50);
  page.kept.sources.save = { state: { text: 'words' }, unfinished: true };
  const drawn = page.kept.sources.places.length;
  for (const yes of [false, true]) {
    assert.ok(ownLink(page, '/app/sources/').defaultPrevented);
    await page.clock.advance(50);
    assert.deepStrictEqual([page.asked.length, page.asked.at(-1).done], [yes ? 2 : 1, false]);
    await page.answer(yes);
    await page.clock.advance(300);
    assert.deepStrictEqual([page.location.hash, page.kept.sources.places.length], [yes ? '' : '#one', drawn + (yes ? 1 : 0)]);
  }
  assert.deepStrictEqual(Array.from(page.record.assigned), []);
  page.kept.sources.save = {};
  await page.menu('support');
  assert.deepStrictEqual([last(page.kept.support.places)?.text, page.asked.length], ['hidden', 2]);
});

historyCase('leaving: a hash of the page, an empty one too, stays the browser\'s', async () => {
  const page = await keeperPage('sources');
  page.history.hash('#one');
  await page.clock.advance(50);
  const drawn = page.kept.sources.places.length;
  for (const href of ['#two', '#', '/app/sources/#', '/app/sources/#three']) {
    assert.strictEqual(ownLink(page, href).defaultPrevented, false, href);
    assert.strictEqual(page.window.solRouter.navigate(href), false, href);
  }
  await page.clock.advance(300);
  assert.deepStrictEqual([page.kept.sources.places.length, page.asked.length, page.location.hash], [drawn, 0, '#one']);
});

// The day picked in the calendar is the one that is there, with a detail open on it.
asyncCase('leaving: the day on the page, asked for with a detail open on it, is drawn again and not stepped to', async () => {
  const page = makePage();
  page.answerAll();
  answerDays(page);
  answerActivities(page);
  await page.boot('home');
  page.click('/app/activities/');
  await page.clock.advance(400);
  const views = page.window.__views.activities;
  page.history.hash('#ride');
  await page.clock.advance(50);
  assert.deepStrictEqual([page.location.pathname + page.location.hash, views.mounts], ['/app/activities/20260102#ride', 1]);
  assert.strictEqual(page.window.solRouter.navigate('/app/activities/20260102'), true);
  await page.clock.advance(400);
  assert.deepStrictEqual([page.location.pathname + page.location.hash, views.mounts, views.updates], ['/app/activities/20260102', 2, []]);
  assert.deepStrictEqual(page.record.assigned, []);
});

historyCase('leaving: an address with a query and a hash, asked for without the hash, is drawn again', async () => {
  const page = await keeperPage('support');
  page.kept.support.save = { state: { text: 'hidden' }, unfinished: true };
  await page.press('/app/sources/?item=7');
  page.history.hash('#one');
  await page.clock.advance(50);
  page.kept.sources.keepsNothing = true;
  const drawn = page.kept.sources.places.length;
  assert.strictEqual(page.window.solRouter.navigate('/app/sources/?item=7'), true);
  await page.clock.advance(300);
  assert.deepStrictEqual([page.location.search + page.location.hash, page.kept.sources.places.length, page.asked.length], ['?item=7', drawn + 1, 0]);
  assert.deepStrictEqual(Array.from(page.record.assigned), []);
  await page.menu('support');
  assert.strictEqual(last(page.kept.support.places)?.text, 'hidden');
});

// A back whose view is still being read, and another back that asks: the first one is over.
for (const yes of [true, false]) {
  historyCase(`leaving: a second back asks while the first is still being read, and ${yes ? 'yes' : 'no'} is the answer to it`, async () => {
    const page = await keeperPage('support', 'one');
    await page.press('/app/sources/?item=7');
    await page.clock.advance(300);
    await page.press('/app/support/?ticket=9');
    await page.clock.advance(300);
    const { support, sources } = page.kept;
    support.save = { state: { text: 'words' }, unfinished: true };
    let arrive; sources.wait = new Promise((resolve) => { arrive = resolve; });
    page.history.back();
    await page.clock.advance(100);
    page.history.back();
    await page.clock.advance(100);
    assert.deepStrictEqual([page.asked.length, page.asked.at(-1)?.done], [1, false]);
    const shown = sources.places.length;
    arrive();
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.asked.at(-1).done, sources.places.length, page.address()], [false, shown, '/app/support/?ticket=9'], 'nothing turns under the question');
    await page.answer(yes);
    await page.clock.advance(1500);
    assert.strictEqual(page.address(), yes ? '/app/support/one' : '/app/support/?ticket=9');
    assert.strictEqual(page.asked.length, 1);
  });
}

historyCase('places: the way back to a second unfinished work lets no third one go unasked', async () => {
  const page = await twoDrafts({ before: 'support' });
  const { support } = page.kept;
  page.history.go(-2);
  await page.clock.advance(1500);
  support.write('third');
  const third = () => assert.deepStrictEqual([page.address(), support.text(), last(page.returns)?.view], ['/app/support/', 'third', 'support'], page.where());
  // By a link, by the menu and by the way back itself.
  const ways = [() => page.press('/app/sources/?item=7'), () => page.menu('agents'), () => last(page.returns).onReturn()];
  for (const [n, way] of ways.entries()) {
    await way();
    await page.clock.advance(100);
    assert.deepStrictEqual([page.asked.length, page.asked.at(-1)?.done], [n + 1, false], page.where());
    await page.answer(false);
    await page.clock.advance(300);
    third();
  }
  last(page.returns).onReturn();
  await page.clock.advance(100);
  await page.answer(true);
  await page.clock.advance(1500);
  assert.deepStrictEqual([support.text(), page.asked.length, last(page.returns) ?? null], ['second', 4, null], page.where());
  await page.menu('agents');
  await page.answer(true);
  await page.clock.advance(300);
  await page.menu('support');
  assert.deepStrictEqual([support.text(), page.asked.length], ['first', 5], page.where());
});

// The page left that entry and stands on it again, so what was known of it then is over.
for (const over of ['nothing', 'a glance', 'a glance with a question over it']) {
  historyCase(`layers: on an entry from before the update that was left and come back to, with ${over} open, a back is an ordinary one`, async () => {
    let page = await hashPage({ named: false });
    await page.type('#one');
    page.history.entries.slice(1).forEach((entry, n) => { entry.state = { solRoute: { id: `old-${n}`, owner: 'view', at: n } }; });
    page = await hashPage({ named: false, from: page.history });
    await page.back();
    await page.forward();
    await page.clock.advance(100);
    const where = () => `${entriesOf(page)} on ${page.history.index()}`;
    assert.deepStrictEqual([page.location.hash, page.history.index(), page.ids()], ['#one', 2, ['old-0', 'old-1']], where());
    page.shown = ['#one'];
    page.draft();
    const { solRouter } = page.window;
    let closed = 0;
    let question = over.includes('question');
    const onBack = () => { if (question) { question = false; solRouter.holdBack(onBack); } else closed += 1; };
    if (over !== 'nothing') solRouter.holdBack(onBack);
    if (question) {
      await page.back();
      await page.clock.advance(1500);
      assert.deepStrictEqual([closed, solRouter.backState(), page.asked.length, page.history.index()], [0, 'layer', 0, 3], where());
    }
    if (over !== 'nothing') {
      await page.back();
      await page.clock.advance(1500);
      assert.deepStrictEqual([closed, solRouter.backState(), page.asked.length, page.shown, page.history.index()], [1, 'none', 0, ['#one'], 2], where());
    }
    // No entry more, and the one it stands on is still its own after a no.
    const next = async (told, yes) => {
      await page.back();
      await page.clock.advance(100);
      assert.deepStrictEqual([page.asked.length, page.asked.at(-1)?.done], [told, false], where());
      await page.answer(yes);
      await page.clock.advance(1500);
    };
    await next(1, false);
    const ids = page.ids();
    await next(2, false);
    assert.deepStrictEqual([page.ids(), page.words, page.location.hash], [ids, true, '#one'], where());
    await next(3, true);
    assert.deepStrictEqual([page.words, page.location.hash || '', page.history.index(), page.record.left], [false, '', 1, []], where());
  });
}

// The way there and back again can give the page's entry another number.
for (const held of ['a view that still reads', 'another view']) for (const then of ['given up', 'a no', 'a yes']) {
  historyCase(`leaving: over an entry from before the update and forward again to the page's own, held by ${held}, ${then} leads no further`, async () => {
    const view = held !== 'another view';
    let page = await hashPage({ named: false });
    if (view) await page.type('#one'); else {
      page = await keeperPage('sources');
      await page.press('/app/support/?ticket=9');
    }
    page.history.entries.slice(1).forEach((entry, n) => { entry.state = { solRoute: { id: `old-${n}`, owner: view ? 'view' : 'router', at: n } }; });
    page = await hashPage({ named: false, from: page.history });
    const { ctx } = page.kept.support;
    let reading = false;
    vm.runInContext('(ctx, fn) => ctx.on(window, "popstate", fn)', page.window)(ctx, () => {
      if (reading) ctx.move(page.location.href, { mode: 'pop', label: 'support' }, () => new Promise(() => {}));
    });
    for (const hash of ['#two', '#three', '#four']) await page.type(hash);
    for (let n = 0; n < 2; n += 1) { await page.back(); await page.clock.advance(300); }
    const where = () => `${entriesOf(page)} on ${page.history.index()}, asked ${page.asked.length}`;
    assert.deepStrictEqual([page.location.hash, page.history.index(), page.asked.length], ['#two', 3, 0], where());
    if (view) reading = true; else page.kept.sources.wait = new Promise(() => {});
    page.history.go(-2);
    await page.clock.advance(100);
    assert.ok(page.window.solMoves.current(), 'held');
    if (then !== 'given up') { reading = false; page.draft(); }
    page.history.go(2);
    await page.clock.advance(100);
    if (then === 'given up') page.window.solMoves.current()?.end('cancelled');
    else {
      assert.strictEqual(page.asked.at(-1)?.done, false, where());
      await page.answer(then === 'a yes');
    }
    await page.clock.advance(1500);
    reading = false;
    assert.deepStrictEqual([page.location.hash, page.words, page.view('support'), page.asked.length], ['#two', then === 'a no', true, then === 'given up' ? 0 : 1], where());
    assert.strictEqual(page.history.entries[page.history.index()].state.solRoute.id, page.window.solRouter.held().entryId, `on its own entry: ${where()}`);
  });
}

// The same where the step is the router's, to another view and back.
for (const over of ['nothing', 'a glance', 'a glance with a question over it']) {
  historyCase(`layers: on an entry of another view from before the update that was left and come back to, with ${over} open, a back is an ordinary one`, async () => {
    let page = await keeperPage();
    await page.press('/app/sources/?item=7');
    page.history.entries.slice(1).forEach((entry, n) => { entry.state = { solRoute: { id: `old-${n}`, owner: 'router', at: n } }; });
    page = await keeperPage('sources', '?item=7', { from: page.history });
    const { sources, support } = page.kept;
    const where = () => `${entriesOf(page)} on ${page.history.index()}`;
    const ids = () => page.history.entries.slice(1).map((entry) => entry.state?.solRoute?.id ?? null);
    for (const step of [-1, 1]) {
      page.history.go(step);
      await page.clock.advance(300);
    }
    assert.deepStrictEqual([page.address(), page.view('sources'), page.history.index(), ids()], ['/app/sources/?item=7', true, 2, ['old-0', 'old-1']], where());
    const opened = [sources.places.length, support.places.length];
    sources.blocks = { message: 'stop the upload?', action: 'stop' };
    sources.heard = [];
    const { solRouter } = page.window;
    let closed = 0;
    let question = over.includes('question');
    const onBack = () => { if (question) { question = false; solRouter.holdBack(onBack); } else closed += 1; };
    if (over !== 'nothing') solRouter.holdBack(onBack);
    for (const kept of question ? [true, false] : over === 'nothing' ? [] : [false]) {
      await page.back();
      await page.clock.advance(1500);
      assert.deepStrictEqual([closed, solRouter.backState(), page.asked.length, page.history.index()], kept ? [0, 'layer', 0, 3] : [1, 'none', 0, 2], where());
    }
    assert.deepStrictEqual([sources.heard, sources.places.length, support.places.length, page.view('sources')], [[], ...opened, true], 'nothing but the layer went');
    // How far the back went isn't known, so the first no puts the page on an entry of
    // its own, in the place of the one it had. The second leaves it there.
    let own = null;
    for (const told of [1, 2]) {
      await page.back();
      await page.clock.advance(100);
      assert.strictEqual(page.asked.length, told, where());
      await page.answer(false);
      await page.clock.advance(1500);
      const [before, on, ...more] = ids();
      assert.deepStrictEqual([before, more, page.history.index(), page.address(), page.view('sources')], ['old-0', [], 2, '/app/sources/?item=7', true], where());
      assert.ok(on && on !== 'old-1' && (own === null || on === own), `${own}: ${ids()}`);
      own = on;
    }
    await page.back();
    await page.answer(true);
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.address(), page.history.index(), page.view('support'), page.asked.length], ['/app/support/', 1, true, 3], where());
  });
}

// Only the entry the page takes is known again. With a no it takes none.
for (const how of ['the same view', 'another view']) {
  historyCase(`leaving: a no to a back to an entry from before the update, of ${how}, leaves the page on an entry of its own`, async () => {
    let page = await hashPage({ named: false });
    if (how === 'the same view') await page.type('#one'); else await page.press('/app/sources/?item=7');
    page.history.entries.slice(1).forEach((entry, n) => { entry.state = { solRoute: { id: `old-${n}`, owner: how === 'the same view' ? 'view' : 'router', at: n } }; });
    const from = page.history;
    page = how === 'the same view' ? await hashPage({ named: false, from }) : await keeperPage('sources', '?item=7', { from });
    const ids = () => page.history.entries.slice(1).map((entry) => entry.state?.solRoute?.id ?? null);
    if (how === 'the same view') page.draft(); else page.kept.sources.blocks = { message: 'stop the upload?', action: 'stop' };
    const at = page.location.href;
    await page.back();
    await page.clock.advance(100);
    await page.answer(false);
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.location.href, page.history.index(), ids()[0]], [at, 2, 'old-0'], entriesOf(page).join());
    assert.ok(ids()[1] && ids()[1] !== 'old-1', `an entry of its own: ${ids()}`);
    // From there on the way is known: a glance goes alone, and the next back asks.
    let closed = 0;
    page.window.solRouter.holdBack(() => { closed += 1; });
    await page.back();
    await page.clock.advance(1500);
    assert.deepStrictEqual([closed, page.asked.length, page.location.href, page.history.index()], [1, 1, at, 2], entriesOf(page).join());
    await page.back();
    await page.clock.advance(100);
    assert.strictEqual(page.asked.length, 2, entriesOf(page).join());
  });
}

// Both entries can have the number 0. The view on the page is being opened again.
historyCase('leaving: a back to an entry from before the update only gives up what is still opening', async () => {
  for (const at of [0, 1]) {
    let page = await hashPage({ named: false });
    await page.type('#one');
    page.history.entries.slice(1).forEach((entry, n) => { entry.state = { solRoute: { id: `old-${n}`, owner: 'view', at: n } }; });
    page = await hashPage({ named: false, from: page.history });
    if (at) {
      await page.type('#two');
      page.history.entries[2].state = { solRoute: { id: 'old-1', owner: 'view', at: 1 } };
    }
    const here = page.location.hash;
    page.shown = [here];
    page.kept.support.wait = new Promise(() => {});
    page.link('/app/sources/?item=7').setAttribute('href', `/app/support/${here}`);
    await page.press(`/app/support/${here}`);
    const move = page.window.solMoves.current();
    assert.deepStrictEqual([move?.mode, move?.asked, move?.committed, page.history.entries.at(-1).state.solRoute.at], ['replace', true, false, at], `control ${at}`);
    await page.back();
    await page.clock.advance(1500);
    const where = `${at}: ${entriesOf(page)} on ${page.history.index()}`;
    assert.deepStrictEqual([page.window.solMoves.current(), page.location.hash, page.shown, page.record.left], [null, here, [here], []], where);
    assert.strictEqual(page.ids()[at], `old-${at}`, where);
    await page.back();
    await page.clock.advance(100);
    assert.deepStrictEqual([page.location.hash || '', page.shown.length], [at ? '#one' : '', 2], where);
  }
});

// The numbers a place was kept with say nothing any more after such an entry.
historyCase('places: after a step to an entry from before the update, the way back opens the place and counts no steps', async () => {
  let page = await hashPage({ named: false });
  await page.type('#one');
  page.history.entries.slice(1).forEach((entry, n) => { entry.state = { solRoute: { id: `old-${n}`, owner: 'view', at: n } }; });
  page = await hashPage({ named: false, from: page.history });
  const { sources } = page.kept;
  sources.save = {};
  await page.press('/app/sources/?item=7');
  assert.strictEqual(last(page.returns)?.view, 'support', 'control');
  for (const step of [-1, -1, 1, 1]) {
    page.history.go(step);
    await page.clock.advance(100);
  }
  assert.strictEqual(page.address(), '/app/sources/?item=7', entriesOf(page));
  sources.ctx.history.push('/app/sources/?item=7&more=1');
  await page.clock.advance(50);
  const to = last(page.returns);
  assert.strictEqual(to?.view, 'support', 'there is a way back still');
  to.onReturn();
  await page.clock.advance(1500);
  assert.deepStrictEqual([page.view('support'), page.location.hash], [true, '#one'], `${entriesOf(page)} on ${page.history.index()}`);
});

historyCase('leaving: the hash that is there already, pressed again, is no step and loads nothing', async (engine) => {
  const page = await hashPage({ named: false });
  await page.type('#note');
  const were = [page.ids(), page.counts(), page.stays()];
  page.words = true;
  // A view that isn't told asks nothing, and the words are still there.
  const told = !ENGINES[engine].silent;
  // Without the browser's news either, what was on it is gone until the page writes again.
  const gone = told || ENGINES[engine].navigation ? null : [null];
  for (const yes of [false, true]) {
    await page.type('#note');
    if (told) await page.answer(yes);
    assert.deepStrictEqual([page.stands().slice(0, 2), page.ids(), page.counts(), page.stays()], [['#note', 2], ...were.map((all) => (gone ? all.slice(0, 1).concat(gone) : all))], String(yes));
  }
  assert.deepStrictEqual([page.words, page.asked.length, page.record.reloads], told ? [false, 2, []] : [true, 0, []], 'the yes was for the view');
  page.words = true;
  await page.back();
  await page.answer(true);
  // Firefox 146 with no key or press in between doesn't know its entry any more. It asks,
  // and the yes ends on the same address, one step short.
  if (gone) {
    assert.deepStrictEqual([page.stands(), page.record.left], [['#note', 2, 1, false], []]);
    await page.back();
  }
  assert.deepStrictEqual([page.stands(), page.record.left], [['', 1, told ? 3 : 1, false], []]);
});

// And with a no first: every step is asked about, and the words stay until a yes.
historyCase('leaving: an address opened again under words, and straight back, keeps the words until a yes', async (engine) => {
  const page = await hashPage({ named: false });
  await page.type('#one');
  await page.type('#note');
  page.draft();
  await page.type('#note');
  if (!ENGINES[engine].silent) await page.answer(false);
  for (const yes of [false, false, true]) {
    const asked = page.asked.length;
    await page.back();
    await page.clock.advance(100);
    assert.ok(page.asked.length > asked && !page.asked.at(-1).done, 'asked');
    await page.answer(yes);
    await page.clock.advance(100);
    assert.deepStrictEqual([page.words, page.record.left, page.record.reloads], [!yes, [], []]);
    if (!yes) assert.strictEqual(page.location.hash, '#note');
    const ids = page.ids().filter(Boolean);
    assert.strictEqual(new Set(ids).size, ids.length, 'no two entries are one');
  }
});

// The words were there already when the address was opened again.
for (const heard of ['input', 'keydown', 'pointerdown']) {
  historyCase(`leaving: an address opened again under words is this page's entry still, from the next ${heard} on`, async (engine) => {
    const page = await hashPage({ named: false });
    await page.type('#one');
    await page.type('#note');
    page.words = true;
    await page.type('#note');
    if (!ENGINES[engine].silent) await page.answer(false);
    const asked = page.asked.length;
    page.window.dispatchEvent({ type: heard });
    assert.deepStrictEqual(page.counts(), [0, 1, 2]);
    for (const yes of [false, true]) {
      await page.back();
      await page.clock.advance(100);
      await page.answer(yes);
      await page.clock.advance(100);
    }
    assert.deepStrictEqual([page.stands(), page.urls().length, page.record.left], [['#one', 2, asked + 2, false], 3, []]);
  });
}

historyCase('leaving: a hash the view took out of the address and the owner presses again is a new step', async () => {
  const page = await hashPage({ named: false });
  await page.type('#note');
  page.kept.support.ctx.history.replace('/app/support/');
  await page.type('#note');
  assert.deepStrictEqual([page.urls(), page.counts()], [['', '', '#note'], [0, 1, 2]]);
  assert.strictEqual(new Set(page.ids()).size, 3);
  assert.ok(page.ids().every(Boolean), 'each has an id, so its scroll and its place are found again');
  assert.strictEqual(page.ids().at(-1), page.window.solRouter.held().entryId);
});

historyCase('leaving: a second back pressed while the browser is still on its way to the page that stays changes nothing', async () => {
  const page = await keeperPage('sources');
  const { support } = page.kept;
  await page.press('/app/agents/?about=3');
  await page.press('/app/support/?ticket=9');
  support.blocks = { key: 'draft' };
  const { go } = page.history;
  // A browser takes a step after the script that asked for it.
  const steps = [];
  page.history.go = (delta) => { steps.push(delta); };
  go(-1);
  await page.clock.advance(10);
  go(-1);
  while (steps.length) {
    go(steps.shift());
    await page.clock.advance(10);
  }
  page.history.go = go;
  await page.clock.advance(50);
  assert.deepStrictEqual([page.view('support'), page.address(), page.history.index(), page.asked.length], [true, '/app/support/?ticket=9', 3, 1]);
  await page.answer(false);
  assert.deepStrictEqual(page.history.entries.slice(1).map((entry) => entry.url.replace(ORIGIN, '')),
    ['/app/sources/', '/app/agents/?about=3', '/app/support/?ticket=9']);
});

historyCase('leaving: a yes to a forward off an entry the browser made takes it, to an entry the view made', async () => {
  const page = await hashPage({ named: false });
  await page.type('#note');
  page.kept.support.ctx.history.push('/app/support/?page=2');
  await page.back();
  page.words = true;
  await page.forward();
  await page.answer(false);
  assert.deepStrictEqual(page.stands(), ['#note', 2, 1, true]);
  await page.forward();
  await page.answer(true);
  assert.deepStrictEqual([page.address(), page.stands(), page.urls()], ['/app/support/?page=2', ['', 3, 2, false], ['', '#note', '']]);
});

historyCase('leaving: a long back to another view over entries the browser made, kept or given up, leaves each as it was', async () => {
  for (const how of ['no', 'given up']) {
    const page = await keeperPage('sources');
    const { support, sources } = page.kept;
    await page.press('/app/support/?ticket=9');
    page.history.hash('#note');
    await page.clock.advance(50);
    const entries = () => page.history.entries.slice(1).map((entry) => `${entry.state.solRoute.at} ${entry.url.replace(ORIGIN, '')}`);
    const were = ['0 /app/sources/', '1 /app/support/?ticket=9', '2 /app/support/?ticket=9#note'];
    assert.deepStrictEqual(entries(), were);
    if (how === 'no') support.blocks = { key: 'draft' };
    else sources.wait = new Promise(() => {});
    page.history.go(-2);
    await page.clock.advance(50);
    if (how === 'no') await page.answer(false);
    else page.window.solMoves.current().end('cancelled');
    await page.clock.advance(50);
    assert.deepStrictEqual([page.view('support'), page.history.index(), entries()], [true, 3, were], how);
    // What comes next is counted on from there.
    page.history.hash('#next');
    await page.clock.advance(50);
    assert.deepStrictEqual(entries(), [...were, '3 /app/support/?ticket=9#next'], how);
    support.blocks = null;
    sources.wait = undefined;
    page.history.go(-3);
    await page.clock.advance(50);
    assert.deepStrictEqual([page.view('sources'), page.history.index(), page.record.left, page.record.reloads], [true, 1, [], []], how);
  }
});

historyCase('leaving: a phone\'s back off an entry the browser made undoes the link, and a hash gives up a move without a step', async () => {
  const page = await keeperPage('sources');
  const { agents } = page.kept;
  await page.press('/app/support/?ticket=9');
  page.history.hash('#main-content');
  await page.clock.advance(50);
  agents.wait = new Promise(() => {});
  await page.press('/app/agents/?about=3');
  assert.ok(page.window.solMoves.current(), 'the link is on its way');
  page.history.hash('#second');
  await page.clock.advance(50);
  assert.deepStrictEqual([page.window.solMoves.current(), page.location.hash, page.history.index()], [null, '#second', 4]);
  assert.strictEqual(page.window.solRouter.backState(), 'link');
  assert.strictEqual(page.window.solRouter.back(), true);
  await page.clock.advance(50);
  assert.deepStrictEqual([page.view('sources'), page.history.index()], [true, 1]);
  // The hash a link opened, pressed again, is still what the link opened.
  page.window.solRouter.navigate('/app/support/#note');
  await page.clock.advance(50);
  assert.strictEqual(page.window.solRouter.backState(), 'link');
  page.history.hash('#note');
  await page.clock.advance(50);
  assert.deepStrictEqual([page.window.solRouter.backState(), page.history.index()], ['link', 2]);
});

historyCase('layers: a hash pressed under a glance closes it, or goes back under one that stays, and each entry keeps its address', async () => {
  for (const stays of [false, true]) {
    const page = await keeperPage();
    let closed = 0;
    const onBack = () => { closed += 1; if (stays && closed === 1) page.window.solRouter.holdBack(onBack); };
    page.window.solRouter.holdBack(onBack);
    page.history.hash('#main-content');
    await page.clock.advance(50);
    const entries = () => page.history.entries.slice(1).map((entry) => `${entry.state.solRoute.at} ${new URL(entry.url).hash}`);
    assert.deepStrictEqual([closed, entries()], [1, ['0 ', '1 ', '2 #main-content']]);
    assert.deepStrictEqual([page.window.solRouter.backState(), page.history.index(), page.location.hash || ''],
      stays ? ['layer', 2, ''] : ['none', 3, '#main-content'], String(stays));
    await page.back();
    await page.clock.advance(50);
    assert.deepStrictEqual([closed, page.history.index(), page.location.hash || '', page.view('support')],
      stays ? [2, 1, '', true] : [1, 2, '', true], String(stays));
    assert.deepStrictEqual([entries(), page.record.left, page.record.reloads], [['0 ', '1 ', '2 #main-content'], [], []]);
  }
});

historyCase('journal: every entry says which stay it is of, also one the browser made, and that check comes first', async () => {
  const page = await hashPage({ early: ['#main-content'] });
  const stay = page.window.sessionStorage.getItem('solstone:stay');
  page.window.solDashboardLock = { covered: false, stay };
  await page.type('#mounted');
  page.history.hash('#unnamed');
  await page.clock.advance(50);
  page.window.history.pushState({ other: 1 }, '', '/app/support/?by=hand');
  assert.strictEqual(page.window.history.state.other, 1, 'what else is on it stays');
  assert.ok(stay);
  // With all that was on the one before.
  page.window.history.pushState(page.window.history.state, '', '/app/support/?by=copy');
  assert.deepStrictEqual(page.stays(), [stay, stay, stay, stay, stay, stay]);
  assert.deepStrictEqual(page.counts(), [0, 1, 2, 3, 4, 5]);
  // A page opened there. Answers with what its first scripts did.
  const opened = (state, { type = 'back_forward', left = `x ${stay}` } = {}) => {
    const kept = new Map([...(left ? [['solstone:left', left]] : []), ['solstone:stay', 'theirs']]);
    const did = [];
    const entry = { state };
    const window = {
      history: { get state() { return entry.state; }, pushState() { did.push('push'); }, replaceState(next) { did.push('write'); entry.state = next; } },
      location: { href: `${ORIGIN}/app/support/?q=1`, replace: (to) => did.push(to) },
      stop: () => did.push('stop'), addEventListener: () => did.push('listen'),
    };
    const context = vm.createContext({
      window, location: window.location, document: { documentElement: { style: { setProperty: (_n, value) => did.push(value) } } },
      performance: { getEntriesByType: () => [{ type }] },
      sessionStorage: { getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => { did.push(key); kept.set(key, value); } },
    });
    historyScripts().forEach((script) => vm.runInContext(script, context));
    return [did.filter((what) => what !== 'listen'), kept.get('solstone:stay'), entry.state?.solRoute?.stay ?? null];
  };
  // Another journal answers there now, and Back opens one of them in a new page.
  page.history.entries.slice(1).forEach((entry, n) => {
    assert.deepStrictEqual(opened(entry.state), [['none', 'stop', '/'], 'theirs', stay], `entry ${n}`);
  });
  // One that doesn't say whose it was: from before entries did, or emptied.
  for (const state of [null, { solRoute: { id: 'e', owner: 'view' } }, { other: 1 }]) {
    assert.deepStrictEqual(opened(state), [['none', 'stop', '/'], 'theirs', null], 'come back to');
    assert.deepStrictEqual(opened(state, { left: null }), [['write'], 'theirs', 'theirs'], 'no journal was left in this tab');
    assert.deepStrictEqual(opened(state, { type: 'navigate' }), [['write'], 'theirs', 'theirs'], 'a new page of this journal');
    assert.deepStrictEqual(opened(state, { type: 'reload' }), [['write'], 'theirs', 'theirs'], 'the page there, loaded again');
  }
  assert.deepStrictEqual(opened({ solRoute: { stay: 'theirs', at: 1, run: 'one' } }), [[], 'theirs', 'theirs'], 'this journal\'s own');
});

asyncCase('journal: whether a page\'s address is from before it, by what its entry had and how it was opened', async () => {
  const opened = (state, type, { tab = 'mine', left = null, referrer = '' } = {}) => {
    const kept = new Map([['solstone:stay', tab], ['solstone:left', left]].filter(([, value]) => value));
    const entry = { state };
    const gone = [];
    const window = {
      history: { get state() { return entry.state; }, pushState() {}, replaceState(next) { entry.state = next; } },
      location: { origin: ORIGIN, href: `${ORIGIN}/app/search/?q=words`, replace: (to) => gone.push(to) }, stop() {}, addEventListener() {},
    };
    const context = vm.createContext({
      window, location: window.location, document: { referrer, documentElement: { style: { setProperty() {} } } },
      performance: { getEntriesByType: () => [{ type }] },
      sessionStorage: { getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => kept.set(key, value) },
    });
    historyScripts().forEach((script) => vm.runInContext(script, context));
    return { before: window.solEntry?.fromBefore, gone, stay: kept.get('solstone:stay'), entry: entry.state?.solRoute?.stay };
  };
  const mine = { solRoute: { stay: 'mine', at: 2, run: 'r', id: 'e' } };
  // As 2.0.121 leaves them: numbered or not, with no stay.
  const older = { solRoute: { id: 'e', owner: 'view', at: 2 } };
  for (const type of ['reload', 'back_forward', 'navigate']) {
    assert.deepStrictEqual(opened(mine, type), { before: true, gone: [], stay: 'mine', entry: 'mine' }, type);
    for (const state of [null, older]) {
      assert.deepStrictEqual(opened(state, type), { before: type !== 'navigate', gone: [], stay: 'mine', entry: 'mine' }, `${type} ${!!state}`);
    }
    const other = opened({ solRoute: { stay: 'other', at: 1, run: 'r' } }, type);
    assert.deepStrictEqual([other.gone, other.before, other.stay, other.entry], [['/'], undefined, 'mine', 'other'], type);
  }
  // A link on the page before that loads a whole page is from there too. One on another
  // site, or in another journal, isn't.
  for (const [referrer, before] of [[`${ORIGIN}/`, true], ['https://elsewhere.test/', false], [`${ORIGIN}.elsewhere.test/`, false], ['', false]]) {
    assert.strictEqual(opened(null, 'navigate', { referrer }).before, before, referrer);
  }
  // A tab that comes back without what it kept, in the journal it was in.
  assert.deepStrictEqual(opened(mine, 'back_forward', { tab: null }), { before: true, gone: [], stay: 'mine', entry: 'mine' });
  assert.deepStrictEqual(opened(mine, 'back_forward', { tab: null, left: 'x' }).gone, ['/'], 'one was left in it');
});

historyCase('journal: an address that is loaded again for another journal takes nothing of the old one with it', async () => {
  const page = await hashPage({ early: ['#main-content'] });
  await page.type('#one');
  assert.ok(page.stays().at(-1));
  page.window.solEntry.loadAgain();
  assert.deepStrictEqual([page.record.reloads.length, page.window.history.state], [1, null]);
  // The page is still there for a moment, and what it writes now isn't given the old one's stay.
  page.window.history.replaceState(null, '', page.window.location.href);
  assert.strictEqual(page.window.history.state, null);
});

asyncCase('places: another journal, or the end of the owner\'s access, clears all of it, and none of it is written anywhere', async () => {
  const page = await keeperPage();
  const { support, sources } = page.kept;
  support.save = { state: 'a private word', unfinished: true, position: { at: 1, of: 2 } };
  await page.press('/app/sources/?item=7');
  sources.save = { state: 'another private word', unfinished: true };
  await page.menu('home');
  const outside = JSON.stringify([page.writes, page.history.entries, page.record]) + page.document.root.textContent;
  assert.ok(!/private word/.test(outside), 'only in this page\'s memory');
  assert.deepStrictEqual({ ...page.window.solPlaces.held(), views: [...page.window.solPlaces.held().views].sort().join() }.views, 'sources,support');
  page.window.solPlaces.clear();
  const { views, unfinished, origin, parent } = page.window.solPlaces.held();
  assert.deepStrictEqual([views.length, unfinished.length, origin, parent], [0, 0, null, false]);
  await page.menu('support');
  assert.strictEqual(last(support.places), null);
});

const leftJournal = (page) => page.window.dispatchEvent({ type: 'sol-dashboard-journal-left' });

asyncCase('places: once the journal is left nothing kept is there, nothing more is kept, and no question holds the page', async () => {
  const page = await keeperPage();
  const { support, sources } = page.kept;
  sources.save = { state: 'old journal', unfinished: true };
  await page.menu('sources');
  await page.menu('support');
  support.save = { state: 'old draft', unfinished: true };
  page.window.solPlaces.holdPage(() => true);
  assert.strictEqual(page.window.listenerCount('beforeunload'), 1);
  leftJournal(page);
  assert.strictEqual(page.window.listenerCount('beforeunload'), 0);
  assert.strictEqual(page.window.solPlaces.risk({ whole: true }), null);
  await page.menu('sources');
  await page.menu('support');
  assert.deepStrictEqual([last(sources.places), last(support.places), page.asked.length], [null, null, 0]);
});

asyncCase('leaving: the browser asks only while something is held, and not for a load the owner agreed to', async () => {
  const page = await keeperPage();
  const asks = () => {
    const event = { type: 'beforeunload', defaultPrevented: false, preventDefault() { this.defaultPrevented = true; } };
    page.window.dispatchEvent(event);
    return event.defaultPrevented;
  };
  assert.deepStrictEqual([asks(), page.window.listenerCount('beforeunload')], [false, 0]);
  let held = true;
  const release = page.window.solPlaces.holdPage(() => { if (held === 'broken') throw new Error('no answer'); return held; });
  assert.strictEqual(asks(), true);
  held = false;
  assert.strictEqual(asks(), false);
  held = 'broken';
  assert.strictEqual(asks(), true);
  page.click('/app/settings/?tab=2');
  await page.clock.advance(50);
  assert.strictEqual(page.asked.length, 1);
  await page.answer(true);
  await page.clock.advance(50);
  assert.deepStrictEqual(Array.from(page.record.assigned), ['/app/settings/']);
  assert.deepStrictEqual([asks(), asks()], [false, true], 'the load that was agreed to, and one after it');
  // What was held can be unsaved in the view now, so that is looked at once more.
  release();
  assert.deepStrictEqual([asks(), page.window.listenerCount('beforeunload')], [false, 1]);
  await page.clock.advance(2500);
  assert.strictEqual(page.window.listenerCount('beforeunload'), 0);
});

asyncCase('leaving: the browser asks about unsaved work as the page does, also in a view that was left, and about nothing else', async () => {
  const page = await keeperPage();
  const { support, sources } = page.kept;
  const leaves = () => {
    const event = { type: 'beforeunload', defaultPrevented: false, preventDefault() { this.defaultPrevented = true; } };
    page.window.dispatchEvent(event);
    return [event.defaultPrevented, page.window.listenerCount('beforeunload')];
  };
  const does = (type, more = {}) => page.document.dispatchEvent({ type, target: page.document.getElementById('support-a') || page.document.getElementById('sources-a'), ...more });
  does('keydown', { key: 'Tab' });
  assert.deepStrictEqual(leaves(), [false, 0], 'nothing was done here');
  does('input');
  assert.deepStrictEqual(leaves(), [false, 1], 'a search is nothing to lose');
  support.save = { state: 'a draft', unfinished: true };
  support.told = [];
  assert.deepStrictEqual([leaves(), leaves()], [[true, 1], [true, 1]], 'each time');
  assert.deepStrictEqual(support.told.map((about) => about.whole), [false, false], 'what goes with the page is nothing to ask about');
  support.save = { state: 'a draft', unfinished: false };
  assert.deepStrictEqual(leaves(), [false, 1], 'saved, discarded or as it was');
  support.blocks = () => ({ message: 'a file' });
  assert.strictEqual(leaves()[0], true);
  support.blocks = null;
  // Another view: what waits in the first one goes with the page as well.
  support.save = { state: 'a draft', unfinished: true };
  await page.menu('sources');
  assert.deepStrictEqual([leaves(), page.asked.length], [[true, 1], 0]);
  await page.menu('support');
  support.save = { state: null, unfinished: false };
  assert.deepStrictEqual(leaves(), [false, 1]);
  await page.menu('sources');
  assert.deepStrictEqual(leaves(), [false, 0], 'nothing waits, and nothing was done here');
  // A press can make a change by itself, and the Enter key too. A link only leaves.
  page.document.dispatchEvent({ type: 'click', target: page.document.querySelector('.keeper a') });
  assert.strictEqual(leaves()[1], 0);
  does('keydown', { key: 'Enter' });
  sources.save = { state: 'a pick', unfinished: true };
  assert.deepStrictEqual(leaves(), [true, 1]);
  leftJournal(page);
  assert.deepStrictEqual(leaves(), [false, 0], 'another journal, or signed out');
});

asyncCase('leaving: a load the owner agreed to is asked about once, and one that never came leaves no yes behind', async () => {
  const page = await keeperPage();
  const asks = () => {
    const event = { type: 'beforeunload', defaultPrevented: false, preventDefault() { this.defaultPrevented = true; } };
    page.window.dispatchEvent(event);
    return event.defaultPrevented;
  };
  page.kept.support.save = { state: 'a draft', unfinished: true };
  page.document.dispatchEvent({ type: 'input', target: page.document.getElementById('support-a') });
  await page.press('/app/settings/?tab=2');
  assert.deepStrictEqual([page.asked.length, asks()], [1, true], 'not agreed yet');
  await page.answer(true);
  assert.deepStrictEqual(Array.from(page.record.assigned), ['/app/settings/']);
  assert.deepStrictEqual([asks(), asks()], [false, true]);
  const field = { target: page.document.getElementById('support-a') };
  page.window.solPlaces.loadAgreed();
  await page.clock.advance(1500);
  assert.strictEqual(asks(), true, 'the load never came');
  const link = { target: page.document.querySelector('.keeper a') };
  for (const more of [{ type: 'input' }, { type: 'click' }, { type: 'click', ...link }, { type: 'keydown', key: 'Enter' }, { type: 'keydown', key: 'r', ctrlKey: true }]) {
    page.window.solPlaces.loadAgreed();
    page.document.dispatchEvent({ ...field, ...more });
    assert.strictEqual(asks(), true, `the yes was for what there was before the ${more.type} ${more.key || ''}`);
  }
  page.window.solPlaces.loadAgreed();
  const letGo = page.window.solPlaces.holdPage(() => null);
  assert.strictEqual(asks(), true, 'and before what is held since');
  letGo();
  // Leaving the field and a key that is still down are no new work.
  for (const more of [{ type: 'change' }, { type: 'keydown', key: 'Enter', repeat: true }]) {
    page.window.solPlaces.loadAgreed();
    page.document.dispatchEvent({ ...field, ...more });
    assert.deepStrictEqual([asks(), asks()], [false, true], more.type);
  }
});

asyncCase('leaving: a link the app opens outside is no yes to anything else', async () => {
  const page = await keeperPage();
  const { solPlaces } = page.window;
  const asks = () => {
    const event = { type: 'beforeunload', defaultPrevented: false, preventDefault() { this.defaultPrevented = true; } };
    page.window.dispatchEvent(event);
    return event.defaultPrevented;
  };
  page.kept.support.save = { state: 'a draft', unfinished: true };
  page.document.dispatchEvent({ type: 'input', target: page.document.getElementById('support-a') });
  let within = null;
  solPlaces.handOver(() => { within = asks(); });
  assert.deepStrictEqual([within, asks()], [false, true], 'the browser speaks up within the call');
  solPlaces.handOver(() => {});
  assert.strictEqual(asks(), true, 'the app took the link first, and the browser said nothing');
  assert.throws(() => solPlaces.handOver(() => { throw new Error('no such address'); }), /no such address/);
  assert.strictEqual(asks(), true, 'it never went');
});

asyncCase('leaving: the page listens for the browser only while something can be lost, a change that is out included', async () => {
  const page = await keeperPage();
  const { support } = page.kept;
  const listens = () => page.window.listenerCount('beforeunload');
  const does = (type) => page.document.dispatchEvent({ type, target: page.document.getElementById('support-a') });
  const answered = () => page.window.dispatchEvent({ type: 'sol:change-answered' });
  does('input');
  assert.strictEqual(listens(), 1);
  await page.clock.advance(1500);
  does('input');
  await page.clock.advance(1500);
  assert.strictEqual(listens(), 1, 'still searching');
  await page.clock.advance(1000);
  assert.strictEqual(listens(), 0, 'a search, and nothing after it');
  support.save = { state: 'a draft', unfinished: true };
  does('input');
  await page.clock.advance(60000);
  assert.strictEqual(listens(), 1, 'a draft, however long it waits');
  support.save = { state: 'a draft', unfinished: false };
  answered();
  await page.clock.advance(2500);
  assert.strictEqual(listens(), 0, 'saved');
  // One that goes with the page asks nothing, and can still be refused.
  support.save = (about) => ({ state: 'on its way', unfinished: about.whole });
  does('click');
  await page.clock.advance(60000);
  assert.strictEqual(listens(), 1);
  support.save = { state: 'refused', unfinished: true };
  answered();
  await page.clock.advance(60000);
  assert.strictEqual(listens(), 1);
  support.save = { state: null, unfinished: false };
  does('click');
  await page.clock.advance(2500);
  assert.strictEqual(listens(), 0, 'discarded');
  // A view that says nothing of a change while it is out, and has the words back later.
  support.save = { state: 'refused', unfinished: true };
  answered();
  assert.strictEqual(listens(), 1);
  support.save = { state: null, unfinished: false };
  answered();
  await page.clock.advance(2500);
  assert.strictEqual(listens(), 0, 'the head of an answer, and a body that takes its time');
  support.save = { state: 'refused', unfinished: true };
  page.window.dispatchEvent({ type: 'sol:change-read' });
  assert.strictEqual(listens(), 1);
});

asyncCase('leaving: work that was on its way as its view was left is asked about until the journal has it, and again when it is refused', async () => {
  const page = await keeperPage();
  const { support } = page.kept;
  const asks = () => {
    const event = { type: 'beforeunload', defaultPrevented: false, preventDefault() { this.defaultPrevented = true; } };
    page.window.dispatchEvent(event);
    return [event.defaultPrevented, page.window.listenerCount('beforeunload')];
  };
  const words = {};
  let stands = null;
  page.window.SolWrites.standing = (out) => (out?.length ? (assert.deepStrictEqual([out.length, out[0] === words], [1, true]), stands) : null);
  const draft = { state: 'a draft', unfinished: true };
  const sent = { ...draft, out: [words] };
  for (const [save, went, answer, still] of [[sent, 'going', 'saved', false], [sent, 'going', null, true], [sent, null, null, true], [draft, 'going', 'saved', true]]) {
    stands = went;
    support.save = save;
    page.document.dispatchEvent({ type: 'input', target: page.document.getElementById('support-a') });
    await page.menu('sources');
    await page.clock.advance(2500);
    assert.deepStrictEqual(asks(), [true, 1], 'it can still be refused');
    stands = answer;
    page.window.dispatchEvent({ type: 'sol:change-answered' });
    await page.clock.advance(2500);
    assert.deepStrictEqual(asks(), [still, still ? 1 : 0], JSON.stringify([save, answer]));
    support.save = { state: null, unfinished: false };
    await page.menu('support');
  }
  // Left as saved, and back in the view all the same: nobody has touched the page since.
  support.save = { state: 'on its way', unfinished: false };
  await page.menu('sources');
  support.save = { state: 'refused', unfinished: true };
  await page.menu('support');
  await page.clock.advance(60000);
  assert.deepStrictEqual(asks(), [true, 1]);
});

asyncCase('a view opened again has what stands for its unfinished work, and none on any other arrival', async () => {
  const page = await keeperPage();
  const { support } = page.kept;
  const words = {};
  page.window.SolWrites.standing = (out) => (out?.length ? 'going' : null);
  const given = () => page.window.SolViews.current().ctx;
  assert.strictEqual(given().placeOut, null, 'opened afresh');
  support.save = { state: 'a draft', unfinished: true, out: [words] };
  await page.menu('sources');
  assert.strictEqual(given().placeOut, null, 'another view');
  support.save = { state: 'a draft', unfinished: true };
  await page.menu('support');
  assert.ok(given().name !== 'sources' && given().place === 'a draft' && given().placeOut?.length === 1 && given().placeOut[0] === words, 'back');
  await page.menu('sources');
  await page.menu('support');
  assert.deepStrictEqual([given().place, given().placeOut], ['a draft', null], 'none of it is on its way any more');
  page.window.dispatchEvent({ type: 'sol-dashboard-journal-left' });
  assert.deepStrictEqual([given().place, given().placeOut], [null, null], 'the journal was left');
});

asyncCase('a view opened again reads once what it sent has ended, and again until it could', async () => {
  for (const ending of ['read', 'left', 'journal left']) {
    const page = await keeperPage();
    const { support } = page.kept;
    const [typed, sent] = [null, {}];
    let ended = null;
    page.window.SolWrites.standing = (out) => (out?.length && out.every((one) => one === sent) ? 'going' : null);
    page.window.SolWrites.ended = (out) => new Promise((resolve) => { ended = () => resolve(out.length === 1 && out[0] === sent ? 'saved' : null); });
    support.save = { state: 'a draft', unfinished: true, out: [typed, sent] };
    await page.menu('sources');
    await page.menu('support');
    let reads = 0;
    page.window.SolViews.current().ctx.whenSent(async () => { reads += 1; return reads > 1; });
    await page.clock.advance(20000);
    assert.strictEqual(reads, 0, 'it is still on its way');
    if (ending === 'left') await page.menu('sources');
    if (ending === 'journal left') page.window.dispatchEvent({ type: 'sol-dashboard-journal-left' });
    ended();
    await page.clock.advance(1000);
    assert.strictEqual(reads, ending === 'read' ? 1 : 0, ending);
    await page.clock.advance(20000);
    assert.strictEqual(reads, ending === 'read' ? 2 : 0, `${ending}: until it could be read`);
  }
});

asyncCase('leaving: once the journal is left, nothing the page still does or hears holds it back', async () => {
  const page = await keeperPage();
  page.kept.support.save = { state: 'a draft', unfinished: true };
  const asks = () => {
    const event = { type: 'beforeunload', defaultPrevented: false, preventDefault() { this.defaultPrevented = true; } };
    page.window.dispatchEvent(event);
    return [event.defaultPrevented, page.window.listenerCount('beforeunload')];
  };
  const field = page.document.getElementById('support-a');
  const early = page.window.solPlaces.holdPage(() => true);
  page.document.dispatchEvent({ type: 'input', target: field });
  assert.deepStrictEqual(asks(), [true, 1]);
  leftJournal(page);
  assert.deepStrictEqual(asks(), [false, 0]);
  const late = {
    'a press': () => page.document.dispatchEvent({ type: 'click', target: field }),
    'a key': () => page.document.dispatchEvent({ type: 'keydown', key: 'Enter', target: field }),
    'words': () => page.document.dispatchEvent({ type: 'input', target: field }),
    'an answer': () => page.window.dispatchEvent({ type: 'sol:change-answered' }),
    'a hold from before': early,
    'a new hold': () => page.window.solPlaces.holdPage(() => true)
  };
  for (const [what, comes] of Object.entries(late)) {
    comes();
    assert.deepStrictEqual(asks(), [false, 0], what);
    await page.clock.advance(2500);
    assert.deepStrictEqual([asks(), page.window.solPlaces.risk({ whole: true })], [[false, 0], null], what);
  }
});

asyncCase('leaving: what a view could not draw yet is still the owner\'s, and the browser asks about it', async () => {
  const page = await keeperPage();
  const { support } = page.kept;
  support.save = { state: 'a draft', unfinished: true };
  await page.menu('sources');
  support.fails = true;
  support.save = {};
  await page.menu('support');
  const event = { type: 'beforeunload', defaultPrevented: false, preventDefault() { this.defaultPrevented = true; } };
  page.window.dispatchEvent(event);
  assert.strictEqual(event.defaultPrevented, true);
});

asyncCase('a phone\'s Back: a native dialog is asked to close, and the lock\'s own is no layer', async () => {
  const page = await keeperPage();
  const router = page.window.solRouter;
  const native = (id, own = {}) => {
    const dialog = Object.assign(page.document.createElement('dialog'), { id }, own);
    dialog.setAttribute('open', '');
    page.document.body.appendChild(dialog);
    return dialog;
  };
  native('dashboard-lock-screen');
  assert.strictEqual(router.backState(), 'none');
  let asked = 0;
  const photo = native('photo', { requestClose() { asked += 1; photo.remove(); } });
  assert.deepStrictEqual([router.backState(), router.back(), asked, router.backState()], ['layer', true, 1, 'none']);
  let closed = 0;
  const older = native('older', { close() { closed += 1; older.remove(); } });
  let keep = true;
  older.addEventListener('cancel', (event) => { if (keep) event.defaultPrevented = true; });
  assert.deepStrictEqual([router.back(), closed, router.backState()], [true, 0, 'layer'], 'it said no');
  keep = false;
  assert.deepStrictEqual([router.back(), closed, router.backState()], [true, 1, 'none']);
});

asyncCase('leaving: a view that can\'t say what it holds is asked about, never dropped without a word', async () => {
  const page = await keeperPage();
  const { support } = page.kept;
  const loop = {};
  loop.self = loop;
  const broken = [
    () => { support.save = { state: loop, unfinished: true }; },
    () => { support.save = { state: loop }; },
    () => { Object.defineProperty(support, 'save', { configurable: true, get() { throw new Error('no save'); } }); },
    () => { Object.defineProperty(support, 'save', { configurable: true, writable: true, value: {} }); Object.defineProperty(support, 'blocks', { configurable: true, get() { throw new Error('no blocks'); } }); },
  ];
  for (const [index, breakIt] of broken.entries()) {
    breakIt();
    await page.menu('home');
    assert.strictEqual(page.asked.length, index + 1);
    await page.answer(false);
    assert.ok(page.view('support'));
  }
  await page.menu('home');
  await page.answer(true);
  assert.ok(page.view('home'), 'and a yes still leaves');
});

asyncCase('a phone\'s Back: an open dialog is put away first, and the reconnect box never is', async () => {
  const page = await keeperPage();
  await page.press('/app/sources/?item=7');
  const router = page.window.solRouter;
  const dialog = page.document.createElement('div');
  dialog.setAttribute('data-convey-active-dialog', '');
  page.document.body.appendChild(dialog);
  const keys = [];
  page.document.activeElement = dialog;
  dialog.addEventListener('keydown', (event) => { keys.push(event.key); dialog.remove(); });
  assert.strictEqual(router.backState(), 'layer');
  assert.strictEqual(router.back(), true);
  await page.clock.advance(50);
  assert.deepStrictEqual([keys, page.view('sources'), router.backState()], [['Escape'], true, 'link']);
  dialog.id = 'reconnect-modal';
  page.document.body.appendChild(dialog);
  assert.deepStrictEqual([router.backState(), router.back(), keys.length], ['none', false, 1]);
});

// The browser's own back is a step in the history: it closes whatever boxes are
// open. A phone's Back and Escape close the one on top, and what is under it has
// focus again.
for (const how of ['a phone\'s Back', 'Escape']) {
  for (const under of ['report', 'question about leaving']) {
    asyncCase(`${how}: an error box over a ${under} is closed alone, and the ${under} is as it was`, async () => {
      const page = await keeperPage('support', '', { dialogs: ['error-handler.js', 'modal_layer.js', 'question.js', 'report-error.js'] });
      const { window, document } = page;
      const press = async () => {
        if (how === 'Escape') document.activeElement.dispatchEvent(new window.KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
        else assert.deepStrictEqual([window.solRouter.backState(), window.solRouter.back()], ['layer', true]);
        await page.clock.advance(50);
      };
      page.focusOn('support-b');
      const at = page.history.index();
      if (under === 'report') {
        page.server.answers.set('/app/support/api/context', page.server.json({}));
        window.convey.reportError({ heading: 'no' });
        await page.clock.advance(50);
      } else {
        page.kept.support.blocks = { key: 'send', message: 'it is being sent', action: 'leave' };
        await page.press('/app/sources/?item=7');
      }
      // The observer's part, on the frame after it opened.
      window.ConveyModalLayer.reconcile();
      const below = () => document.querySelector(under === 'report' ? '.report-error-modal' : '.convey-question');
      const errorOpen = () => document.getElementById('errorModal').style.display === 'block';
      const inFocus = below().querySelector('button');
      inFocus.focus();
      document.dispatchEvent({ type: 'focusin', target: inFocus });
      window.showError('no');
      assert.ok(errorOpen() && below().inert);
      await press();
      assert.ok(!errorOpen() && below() && !below().inert, 'only the error');
      assert.strictEqual(document.activeElement, inFocus);
      await press();
      assert.ok(!below(), 'the next one');
      assert.deepStrictEqual([page.view('support'), page.history.index(), document.activeElement.id], [true, at, 'support-b']);
      assert.deepStrictEqual(window.__scriptErrors, []);
    });
  }
}

asyncCase('a phone\'s Back: a view\'s own dialog hears it with nothing in focus', async () => {
  const page = await keeperPage('support', '', { dialogs: ['modal_layer.js'] });
  const { window, document } = page;
  const dialog = document.createElement('div');
  dialog.setAttribute('role', 'dialog');
  dialog.setAttribute('aria-modal', 'true');
  document.body.appendChild(dialog);
  dialog.addEventListener('keydown', (event) => { if (event.key === 'Escape') dialog.remove(); });
  window.ConveyModalLayer.reconcile();
  document.activeElement = document.body;
  assert.strictEqual(window.solRouter.back(), true);
  assert.ok(!dialog.isConnected);
});

asyncCase('a phone\'s Back: the sheet a link opened goes back along the link, and one opened there closes first', async () => {
  const page = await keeperPage();
  const router = page.window.solRouter;
  const sheet = (withReturn) => {
    const node = page.document.createElement('div');
    node.setAttribute('data-convey-active-dialog', '');
    if (withReturn) {
      const slot = page.document.createElement('div');
      slot.setAttribute('data-view-return', '');
      node.appendChild(slot);
    }
    page.main().appendChild(node);
    return node;
  };
  await page.press('/app/agents/?about=3');
  const linked = sheet(true);
  // A question over it, or a glance, is a layer as ever.
  linked.removeAttribute('data-convey-active-dialog');
  const over = sheet(false);
  assert.strictEqual(router.backState(), 'layer');
  over.remove();
  linked.setAttribute('data-convey-active-dialog', '');
  const close = router.holdBack(() => {});
  assert.strictEqual(router.backState(), 'layer');
  close();
  await page.clock.advance(50);
  assert.deepStrictEqual([router.backState(), router.back()], ['link', true]);
  await page.clock.advance(50);
  assert.strictEqual(page.address(), '/app/support/');
  // Another dialog over that sheet, and a sheet the owner opened in the view.
  await page.press('/app/agents/?about=3');
  sheet(true).remove();
  page.kept.agents.ctx.history.push('/app/agents/?about=4');
  const own = sheet(true);
  assert.strictEqual(router.backState(), 'layer');
  own.remove();
  await page.back();
  sheet(false);
  assert.strictEqual(router.backState(), 'layer');
});

historyCase('a phone\'s Back: the page\'s own way back to a list undoes the links to its items, and none from another view', async () => {
  const state = (page) => [page.window.solRouter.backState(), page.history.index(), page.address() + (page.location.hash || '')];
  const undo = async (page) => {
    assert.strictEqual(page.window.solRouter.back(), true);
    await page.clock.advance(50);
  };
  const open = async (page, id) => {
    page.kept.sources.ctx.history.push(`/app/sources/#${id}`, { link: true });
    await page.clock.advance(50);
  };
  const toList = async (page) => {
    page.kept.sources.ctx.history.push('/app/sources/', { back: true });
    await page.clock.advance(50);
  };
  // One item, and then three, each left for the list.
  let page = await keeperPage();
  await page.menu('sources');
  const list = page.history.index();
  for (const id of ['one', 'two', 'three']) {
    await open(page, id);
    assert.strictEqual(state(page)[0], 'link');
    await toList(page);
    assert.deepStrictEqual([state(page)[0], page.window.solRouter.back()], ['none', false], id);
  }
  // The next one is a link again, and Back is at the list it was opened from.
  await open(page, 'four');
  await undo(page);
  assert.deepStrictEqual(state(page), ['none', list + 6, '/app/sources/']);
  // An item opened from an item: the list is still where they both began. A tab on the way counts for nothing.
  await open(page, 'five');
  page.kept.sources.ctx.history.push('/app/sources/?tab=2#five');
  await open(page, 'six');
  await toList(page);
  assert.strictEqual(state(page)[0], 'none');
  // A search in the list, and the address put right in place, change nothing.
  page.kept.sources.ctx.history.push('/app/sources/?q=a');
  page.kept.sources.ctx.history.replace('/app/sources/?q=ab');
  assert.strictEqual(state(page)[0], 'none');
  // The item is reached by a link in another view: Back is at that view, from the list too.
  page = await keeperPage();
  await page.press('/app/sources/?item=7');
  await toList(page);
  assert.strictEqual(state(page)[0], 'link');
  await undo(page);
  assert.deepStrictEqual([page.address(), state(page)[0]], ['/app/support/', 'none']);
  await page.press('/app/sources/?item=7');
  await open(page, 'eight');
  await toList(page);
  await undo(page);
  assert.deepStrictEqual([page.address(), state(page)[0]], ['/app/support/', 'none'], 'past the item in between');
  // Come back to by the browser, the list and the item are what they were.
  page = await keeperPage();
  await page.menu('sources');
  await open(page, 'one');
  await toList(page);
  await open(page, 'two');
  await page.back();
  assert.deepStrictEqual([state(page)[0], page.window.solRouter.back()], ['none', false]);
  await open(page, 'two');
  await page.press('/app/agents/?about=3');
  await page.back();
  assert.strictEqual(state(page)[2], '/app/sources/#two');
  await toList(page);
  assert.strictEqual(state(page)[0], 'none');
  // The list in the item's own place, as after a delete.
  const inPlace = async (page) => {
    page.kept.sources.ctx.history.replace('/app/sources/', { back: true });
    await page.clock.advance(50);
  };
  await open(page, 'three');
  await inPlace(page);
  assert.deepStrictEqual([state(page)[0], page.window.solRouter.back()], ['none', false]);
  await open(page, 'four');
  await undo(page);
  assert.deepStrictEqual([state(page)[0], state(page)[2]], ['none', '/app/sources/']);
  // With no item behind it, that changes nothing: not after the menu, and not after a link from another view.
  page = await keeperPage();
  await page.press('/app/agents/?about=3');
  await page.menu('sources');
  await inPlace(page);
  assert.strictEqual(state(page)[0], 'none');
  page = await keeperPage();
  await page.press('/app/sources/?item=7');
  await inPlace(page);
  await undo(page);
  assert.strictEqual(page.address(), '/app/support/');
});

asyncCase('a phone\'s Back: a second press before the first has settled does nothing more', async () => {
  const page = await keeperPage();
  const { support, sources } = page.kept;
  await page.press('/app/sources/?item=7');
  await page.press('/app/agents/?about=3');
  const router = page.window.solRouter;
  // The browser takes its step after the call has answered.
  const go = page.history.go;
  page.history.go = (steps) => { page.window.setTimeout(() => go(steps), 10); };
  page.history.back = () => page.history.go(-1);
  let closed = 0;
  router.holdBack(() => { closed += 1; });
  assert.deepStrictEqual([router.back(), router.back()], [true, true]);
  await page.clock.advance(100);
  assert.deepStrictEqual([closed, page.view('agents')], [1, true]);

  let arrive;
  sources.wait = new Promise((resolve) => { arrive = resolve; });
  assert.strictEqual(router.back(), true);
  await page.clock.advance(100);
  assert.deepStrictEqual([router.back(), page.view('agents')], [true, true]);
  arrive();
  sources.wait = undefined;
  await page.clock.advance(100);
  assert.ok(page.view('sources'), 'the first one went through');
  assert.strictEqual(router.back(), true);
  await page.clock.advance(100);
  assert.ok(page.view('support'));
  assert.ok(support.places.length > 1);
});

// ---- whose journal a kept place is of

// The lock as `sameJournal` sees it: `says` is the test's to change.
function named(page, says = 'same') {
  const lock = {
    covered: false, left: false, proven: true, says, asks: 0, over: [],
    beforeNavigation: async () => 'open',
    startOver: (path) => lock.over.push(path),
    async sameJournal() {
      lock.asks += 1;
      return typeof lock.says === 'function' ? lock.says() : lock.says;
    }
  };
  page.window.solDashboardLock = lock;
  return lock;
}

const DRAFT = { state: { text: 'half a note' }, unfinished: true };

// Support was left with a draft, on an address that names something.
async function leftDraft() {
  const page = await keeperPage('support', '?ticket=4');
  page.kept.support.save = DRAFT;
  const lock = named(page);
  return { page, lock, support: page.kept.support, seen: () => page.kept.support.places.length };
}

asyncCase('whose journal: until it has said, nothing kept is read or drawn, and then the same one brings all of it back', async () => {
  const ways = {
    'the menu': async (page) => { await page.menu('sources'); return () => page.menu('support'); },
    'the return button': async (page) => { await page.press('/app/sources/?item=7'); return () => last(page.returns).onReturn(); },
    'a back': async (page) => { await page.press('/app/sources/?item=7'); return () => page.history.back(); },
    'a phone\'s back': async (page) => { await page.press('/app/sources/?item=7'); return () => page.window.solRouter.back(); }
  };
  for (const [way, away] of Object.entries(ways)) {
    for (const end of ['same', 'cancel', 'other']) {
      const why = `${way}, ${end}`;
      const { page, lock, support, seen } = await leftDraft();
      const go = await away(page);
      const before = [seen(), support.needs.length];
      lock.says = 'unread';
      const asks = lock.asks;
      go();
      await page.clock.advance(12000);
      assert.ok(lock.asks > asks + 1, `${why}: it is asked again`);
      assert.ok(page.view('sources'), why);
      assert.deepStrictEqual([seen(), support.needs.length], before, why);
      assert.strictEqual(page.notice()?.getAttribute('data-kind'), 'progress', `${why}: and says that it is waiting`);
      if (end === 'other') {
        lock.says = () => {
          Object.assign(lock, { covered: true, left: true });
          leftJournal(page);
          return 'other';
        };
        await page.clock.advance(12000);
        assert.deepStrictEqual([seen(), support.needs.length, page.record.assigned, page.window.solPlaces.held().views.length], [...before, [], 0], why);
        continue;
      }
      if (end === 'cancel') {
        page.pressNotice(page.window.JournalI18n.render('journal.window.shared.question.visible.text.cancel'));
        await page.clock.advance(2000);
        assert.deepStrictEqual([page.address(), seen(), page.asked.length], [way === 'the menu' ? '/app/sources/' : '/app/sources/?item=7', before[0], 0], why);
        lock.says = 'same';
        await page.menu('support');
      } else {
        lock.says = 'same';
        await page.clock.advance(6000);
      }
      assert.deepStrictEqual([page.address(), last(support.places), last(support.needs)], ['/app/support/?ticket=4', DRAFT.state, DRAFT.state], why);
      assert.deepStrictEqual([page.asked.length, page.record.assigned], [0, []], why);
    }
  }
});

asyncCase('whose journal: an address and a link the owner pressed ask nothing, and go as ever', async () => {
  const { page, lock } = await leftDraft();
  lock.says = 'unread';
  await page.press('/app/sources/?item=7');
  await page.menu('agents');
  assert.ok(page.view('agents'), 'never opened before, so there is nothing kept');
  assert.strictEqual(lock.asks, 0);
});

asyncCase('whose journal: it is asked again when the stream broke before the page turns, and after a lost link', async () => {
  for (const how of ['the stream', 'the link']) {
    const { page, lock, support, seen } = await leftDraft();
    await page.menu('sources');
    page.stream = {};
    let done;
    support.wait = new Promise((resolve) => { done = resolve; });
    const [before, asks] = [seen(), lock.asks];
    await page.menu('support');
    assert.deepStrictEqual([support.needs.length, lock.asks], [1, asks + 1], `${how}: once, while the stream lasts`);
    lock.says = 'unread';
    if (how === 'the link') {
      page.setLinkLost(true);
      page.stream = {};
      page.setLinkLost(false);
      await page.clock.advance(100);
      assert.strictEqual(support.needs.length, 1, 'nothing is read again before it has said');
    } else {
      page.stream = {};
    }
    done();
    await page.clock.advance(7000);
    assert.ok(page.view('sources'), how);
    assert.strictEqual(seen(), before, how);
    support.wait = undefined;
    lock.says = 'same';
    await page.clock.advance(7000);
    assert.deepStrictEqual([page.address(), last(support.places)], ['/app/support/?ticket=4', DRAFT.state], how);
  }
});

asyncCase('whose journal: an answer that was out while the stream changed isn\'t one, and it is asked again', async () => {
  // What the page does once the first answer, given by this page's journal, is let go.
  const ways = {
    'a place': (page) => { page.menu('support'); },
    'a page load': (page) => { page.setBuildChanged(true); page.menu('support'); },
    'a view\'s own read': (page, said) => { page.kept.sources.ctx.sameJournal().then((yes) => said.push(yes)); }
  };
  for (const [way, go] of Object.entries(ways)) {
    for (const [now, streams] of [['other', 1], ['same', 1], ['same', 2]]) {
      const why = `${way}, then ${now}, ${streams} new`;
      const { page, lock, support, seen } = await leftDraft();
      support.save = { state: 'a filter' };
      await page.menu('sources');
      page.stream = {};
      const held = [];
      lock.says = () => new Promise((resolve) => held.push(resolve));
      const [before, needs, said] = [seen(), support.needs.length, []];
      go(page, said);
      await page.clock.advance(100);
      for (let n = 0; n < streams; n += 1) {
        assert.strictEqual(held.length, n + 1, why);
        page.stream = {};
        held.at(-1)('same');
        await page.clock.advance(100);
        assert.deepStrictEqual([seen(), support.needs.length, page.record.assigned, said], [before, needs, [], []], why);
      }
      assert.strictEqual(held.length, streams + 1, `${why}: at once`);
      if (now === 'other') {
        Object.assign(lock, { covered: true, left: true });
        leftJournal(page);
      }
      lock.says = now;
      held.at(-1)(now);
      await page.clock.advance(500);
      const went = now === 'same';
      if (way === 'a place') assert.deepStrictEqual([seen(), last(support.places)], went ? [before + 1, 'a filter'] : [before, null], why);
      else if (way === 'a page load') assert.deepStrictEqual([seen(), page.record.assigned], [before, went ? ['/app/support/'] : []], why);
      else assert.deepStrictEqual(said, went ? [true] : [], why);
    }
  }
});

asyncCase('whose journal: a page load in place of the move takes the kept address nowhere before it has said', async () => {
  const loads = {
    'another build': (page) => page.setBuildChanged(true),
    'the PIN': (page, lock) => { lock.beforeNavigation = async () => 'locked'; }
  };
  for (const [how, make] of Object.entries(loads)) {
    const { page, lock, support } = await leftDraft();
    support.save = {};
    await page.menu('sources');
    make(page, lock);
    // It has said so once, and then the stream breaks while the link is asked about.
    let asked = 0;
    lock.says = () => ((asked += 1) === 1 ? 'same' : 'unread');
    await page.menu('support');
    await page.clock.advance(12000);
    assert.deepStrictEqual(JSON.stringify([page.record.assigned, asked > 1, page.asked.length]), JSON.stringify([[], true, 0]), how);
    lock.says = 'same';
    await page.clock.advance(6000);
    assert.deepStrictEqual(page.record.assigned, ['/app/support/'], how);
  }
});

asyncCase('whose journal: when nothing can tell, a new page opens the view plainly, and a draft anywhere is asked about first', async () => {
  for (const [hidden, yes] of [[false, null], [true, false], [true, true]]) {
    const why = `a draft in a third view: ${hidden}, ${yes}`;
    const { page, lock, support, seen } = await leftDraft();
    support.save = { state: 'a filter' };
    await page.menu('agents');
    if (hidden) page.kept.agents.save = DRAFT;
    await page.menu('sources');
    const before = seen();
    lock.says = 'unproved';
    await page.menu('support');
    assert.deepStrictEqual([seen(), page.asked.length], [before, hidden ? 1 : 0], why);
    if (hidden) {
      assert.strictEqual(page.asked[0].message, page.window.JournalI18n.render('journal.window.shared.leave.page.question'));
      assert.deepStrictEqual(lock.over, [], why);
      await page.answer(yes);
    }
    assert.deepStrictEqual(lock.over, yes === false ? [] : ['/app/support/'], why);
    assert.deepStrictEqual([seen(), page.address()], [before, '/app/sources/'], why);
    if (yes === false) assert.deepStrictEqual([...page.window.solPlaces.held().unfinished], ['agents'], 'a no keeps it all');
  }
});

asyncCase('whose journal: a view that failed with what it was opened with isn\'t tried again before it has said', async () => {
  for (const how of ['the stream is back', 'try again']) {
    const { page, lock, support, seen } = await leftDraft();
    await page.menu('sources');
    support.throws = how === 'try again';
    support.fails = true;
    await page.menu('support');
    const before = seen();
    Object.assign(support, { throws: false, fails: false });
    lock.says = 'unread';
    if (how === 'try again') page.main().walk().find((node) => node.tagName === 'BUTTON' && node.classList.contains('surface-state-retry')).click();
    else page.setConnected(true);
    await page.clock.advance(12000);
    assert.strictEqual(seen(), before, how);
    lock.says = 'same';
    await page.clock.advance(6000);
    assert.deepStrictEqual([seen(), last(support.places), page.asked.length], [before + 1, DRAFT.state, 0], how);
  }
});

asyncCase('whose journal: a view\'s own back waits as well, by its move or by asking', async () => {
  const { page, find, at } = await finding('search');
  const lock = named(page);
  await find('beta');
  assert.strictEqual(lock.asks, 0);
  lock.says = 'unread';
  const ALPHA = '/app/search/api/search?q=alpha';
  const reads = page.server.of(ALPHA).length;
  page.history.back();
  await page.clock.advance(12000);
  assert.deepStrictEqual([page.server.of(ALPHA).length, page.document.getElementById('search-root').textContent], [reads, 'beta']);
  lock.says = 'same';
  await page.clock.advance(6000);
  assert.strictEqual(at(), 'alpha /app/search/?q=alpha');

  const { page: other, lock: its, support } = await leftDraft();
  its.says = 'unread';
  const answers = [];
  const ask = () => support.ctx.sameJournal().then((answer) => answers.push(answer));
  const { ctx } = support;
  ask();
  await other.clock.advance(6000);
  assert.deepStrictEqual(answers, []);
  its.says = 'same';
  await other.clock.advance(6000);
  assert.deepStrictEqual(answers, [true]);
  its.says = 'unread';
  ask();
  await other.press('/app/sources/?item=7');
  await other.clock.advance(6000);
  assert.deepStrictEqual([answers, ctx.disposed], [[true, false], true], 'a view that has gone reads nothing');
});

asyncCase('whose journal: "try again" sends nothing while the link is lost, shows the dialog, and ends with a cancel or another view', async () => {
  for (const end of ['the link returns', 'cancel', 'another view']) {
    const { page, lock, support, seen } = await leftDraft();
    await page.menu('sources');
    support.throws = true;
    await page.menu('support');
    const before = seen();
    support.throws = false;
    page.setLinkLost(true);
    const [asks, wanted] = [lock.asks, page.wanted.size];
    const retry = () => page.main().walk().find((node) => node.tagName === 'BUTTON' && node.classList.contains('surface-state-retry'));
    retry().click();
    await page.clock.advance(20000);
    assert.deepStrictEqual([lock.asks, seen(), page.wanted.size], [asks, before, wanted + 1], end);
    if (end === 'cancel') [...page.wanted].at(-1).cancel();
    if (end === 'another view') { page.setLinkLost(false); lock.says = 'unread'; await page.menu('agents'); await page.clock.advance(100); assert.ok(page.view('agents')); }
    await page.clock.advance(50);
    if (end !== 'the link returns') assert.deepStrictEqual([page.wanted.size, seen()], [wanted, before], `${end}: the wait is over`);
    lock.says = 'same';
    page.setLinkLost(false);
    await page.clock.advance(12000);
    if (end === 'another view') assert.deepStrictEqual([page.view('agents'), seen()], [true, before], end);
    // The page reads a failed view again by itself once the link is back.
    else if (end === 'cancel') assert.strictEqual(seen(), before + 1, end);
    else assert.deepStrictEqual([seen(), last(support.places)], [before + 1, DRAFT.state], end);
  }
});

asyncCase('whose journal: what was read while the stream broke is read again before it is drawn, in a view\'s own back and a staged day', async () => {
  const ALPHA = '/app/search/api/search?q=alpha';
  for (const now of ['same', 'unread']) {
    const { page, find, at } = await finding('search');
    const lock = named(page);
    page.stream = {};
    await find('beta');
    page.server.answers.set(ALPHA, null);
    const reads = page.server.of(ALPHA).length;
    page.history.back();
    await page.clock.advance(100);
    assert.strictEqual(page.server.of(ALPHA).length, reads + 1);
    page.stream = {};
    lock.says = 'unread';
    page.server.answers.set(ALPHA, page.server.json({ q: 'another journal' }));
    page.server.of(ALPHA).at(-1).respond(200, '{"q":"another journal"}', { 'content-type': 'application/json' });
    await page.clock.advance(6000);
    assert.strictEqual(page.document.getElementById('search-root').textContent, 'beta', now);
    page.server.answers.set(ALPHA, page.server.json({ q: 'alpha' }));
    lock.says = now;
    await page.clock.advance(6000);
    assert.strictEqual(at(), now === 'same' ? 'alpha /app/search/?q=alpha' : 'beta /app/search/?q=alpha', now);
  }

  const page = await stagedPage();
  const lock = named(page);
  page.stream = {};
  page.window.solRouter.navigate('/app/body/20260103');
  await page.clock.advance(400);
  const first = '/app/body/api/day/20260102';
  page.server.answers.set(first, null);
  const before = page.server.of(first).length;
  page.history.back();
  await page.clock.advance(100);
  page.stream = {};
  lock.says = 'unread';
  page.server.of(first).at(-1).respond(200, '{"day":"20260102"}', { 'content-type': 'application/json' });
  await page.clock.advance(6000);
  const { draws } = page.window.__views.body;
  assert.deepStrictEqual([last(draws), page.server.of(first).length], ['20260103', before + 1], 'not drawn, and not asked for again yet');
  page.server.answers.set(first, page.server.json({ day: '20260102' }));
  lock.says = 'same';
  await page.clock.advance(6000);
  assert.deepStrictEqual([last(draws), page.server.of(first).length], ['20260102', before + 2]);
});

asyncCase('whose journal: a back the view hears for itself waits after a break, and is told once', async () => {
  for (const end of ['proven', 'same', 'cancel', 'another back']) {
    const { page, lock, support } = await leftDraft();
    const { ctx } = support;
    const heard = support.heard = [];
    ctx.history.push('/app/support/?ticket=5');
    ctx.history.push('/app/support/?ticket=6');
    lock.proven = end === 'proven';
    lock.says = 'unread';
    page.history.back();
    if (end === 'proven') {
      await page.clock.advance(50);
      assert.deepStrictEqual([heard, lock.asks], [['/app/support/?ticket=5'], 0], end);
      continue;
    }
    await page.clock.advance(3000);
    assert.deepStrictEqual([heard, lock.asks > 0, page.notice()?.getAttribute('data-kind')], [[], true, 'progress'], end);
    if (end === 'cancel') {
      page.pressNotice(page.window.JournalI18n.render('journal.window.shared.question.visible.text.cancel'));
      await page.clock.advance(100);
    }
    if (end === 'another back') { page.history.back(); await page.clock.advance(100); }
    lock.says = 'same';
    await page.clock.advance(6000);
    const [told, address] = { same: [['/app/support/?ticket=5'], '/app/support/?ticket=5'], cancel: [[], '/app/support/?ticket=6'],
      'another back': [['/app/support/?ticket=4'], '/app/support/?ticket=4'] }[end];
    assert.deepStrictEqual([heard, page.address()], [told, address], end);
  }
});

asyncCase('whose journal: a back given up while the journal is still being asked holds nothing that comes after it', async () => {
  const { page, lock, support } = await leftDraft();
  const heard = support.heard = [];
  support.ctx.history.push('/app/support/?ticket=5');
  lock.proven = false;
  lock.says = () => new Promise(() => {});
  page.history.back();
  await page.clock.advance(3000);
  page.pressNotice(page.window.JournalI18n.render('journal.window.shared.question.visible.text.cancel'));
  await page.clock.advance(100);
  assert.deepStrictEqual([heard, page.address()], [[], '/app/support/?ticket=5']);
  lock.proven = true;
  page.history.back();
  await page.clock.advance(10);
  page.window.dispatchEvent({ type: 'hashchange' });
  await page.clock.advance(100);
  assert.deepStrictEqual([heard, page.address()], [['/app/support/?ticket=4', 'hash'], '/app/support/?ticket=4']);
});

asyncCase('whose journal: a stream that breaks at every read ends the back as failed', async () => {
  const ALPHA = '/app/search/api/search?q=alpha';
  const { page, find, at } = await finding('search');
  named(page);
  page.stream = {};
  await find('beta');
  page.server.answers.set(ALPHA, null);
  const reads = page.server.of(ALPHA).length;
  page.history.back();
  for (let n = 0; n < 6; n += 1) {
    await page.clock.advance(1000);
    page.stream = {};
    page.server.of(ALPHA).slice(reads).forEach((call) => call.respond(200, '{"q":"alpha"}', { 'content-type': 'application/json' }));
  }
  await page.clock.advance(1000);
  assert.deepStrictEqual([page.server.of(ALPHA).length - reads, page.notice()?.getAttribute('data-kind')], [3, 'failed']);
  assert.ok(at().startsWith('beta '));
});

asyncCase('whose journal: when nothing can tell, one yes is asked for each thing held, and nothing unless the owner pressed', async () => {
  // The view on the page holds something of its own, and another has a draft.
  const { page, lock } = await leftDraft();
  await page.menu('sources');
  page.kept.sources.blocks = { message: 'the ticks' };
  lock.says = 'unproved';
  await page.menu('support');
  assert.deepStrictEqual([page.asked.map((one) => one.message), lock.over], [['the ticks'], []]);
  await page.answer(true);
  await page.clock.advance(100);
  assert.deepStrictEqual([page.asked.length, page.asked[1].message, lock.over],
    [2, page.window.JournalI18n.render('journal.window.shared.leave.page.question'), []], 'then the draft in the other view, not the same thing again');
  await page.answer(true);
  await page.clock.advance(100);
  assert.deepStrictEqual([page.asked.length, lock.over], [2, ['/app/support/']]);

  // A failed view that is read again by itself.
  const { page: other, lock: its, support } = await leftDraft();
  await other.menu('sources');
  other.kept.agents.throws = true;
  await other.menu('agents');
  its.says = 'unproved';
  for (const on of [true, false, true]) { other.setConnected(on); await other.clock.advance(6000); }
  assert.deepStrictEqual([other.asked.length, its.over, support.disposes], [0, [], 1]);
  other.main().walk().find((node) => node.tagName === 'BUTTON' && node.classList.contains('surface-state-retry')).click();
  await other.clock.advance(100);
  assert.strictEqual(other.asked.length, 1, 'a press asks');
});

// The page finds out by itself that it can't tell whose it is (dashboard-lock.js),
// also before any view is up, and in one the router never put there.
asyncCase('whose journal: a page that starts over by itself opens the view its address names, or the start page', async () => {
  for (const [pathname, to] of [
    ['/app/home/', '/app/home/'], ['/app/memories/20260102', '/app/memories/'], ['/app/search/?q=words', '/app/search/'],
    ['/app/health/', '/app/health/'], ['/app/no%2Fview/', '/app/no%2Fview/'], ['/', '/app/home/'],
  ]) {
    const page = makePage({ pathname });
    const lock = named(page);
    page.window.solRouter.startOver();
    await page.clock.advance(50);
    assert.deepStrictEqual(lock.over, [to], pathname);
  }
});

asyncCase('whose journal: a page with a draft that can\'t tell whose it is stays, and a press asks and opens that view in a new page', async () => {
  const { page, lock } = await leftDraft();
  await page.menu('sources');
  lock.proven = false;
  lock.doubtful = true;
  page.window.solRouter.startOver();
  await page.clock.advance(50);
  assert.deepStrictEqual([page.asked.length, lock.over], [0, []], 'not by itself');
  await page.menu('agents');
  assert.deepStrictEqual([page.asked.length, lock.over, !!page.view('sources')], [1, [], true]);
  await page.answer(false);
  assert.deepStrictEqual([page.address(), lock.over, !!page.view('sources')], ['/app/sources/', [], true], 'a no keeps all of it');
  await page.menu('agents');
  await page.answer(true);
  assert.deepStrictEqual([page.asked.length, lock.over], [2, ['/app/agents/']], 'one question for each press');
  // So does a link that would load its address whole, words and all.
  const loads = page.record.assigned.length;
  await page.press('/app/sources/?item=7');
  assert.strictEqual(page.asked.length, 3);
  await page.answer(true);
  assert.deepStrictEqual([lock.over.at(-1), page.record.assigned.length], ['/app/sources/', loads]);

  // With nothing unfinished it goes by itself, to the view that is on the page.
  const { page: other, lock: its, support } = await leftDraft();
  support.save = {};
  await other.menu('sources');
  other.window.solRouter.startOver();
  await other.clock.advance(50);
  assert.deepStrictEqual([other.asked.length, its.over], [0, ['/app/sources/']]);
});

// ---- a draft is never dropped without a word

asyncCase('drafts: a page load asks about each thing it would take, and a no at any of them keeps them all', async () => {
  for (const second of [true, false]) {
    const { page } = await leftDraft();
    await page.menu('sources');
    page.kept.sources.blocks = { message: 'the ticks' };
    page.window.solRouter.navigate('/app/settings/?tab=2');
    await page.clock.advance(100);
    assert.deepStrictEqual(page.asked.map((one) => one.message), ['the ticks']);
    await page.answer(true);
    await page.clock.advance(100);
    assert.strictEqual(page.asked.length, 2, 'the draft in support is another thing');
    await page.answer(second);
    await page.clock.advance(500);
    assert.deepStrictEqual([page.asked.length, page.record.assigned], [2, second ? ['/app/settings/'] : []]);
  }
});

asyncCase('drafts: what is begun in a view that failed, or before it is ready, is newer than what it was opened with', async () => {
  const { page, support } = await leftDraft();
  support.save = { state: 'a filter' };
  await page.menu('sources');
  support.fails = true;
  await page.menu('support');
  assert.strictEqual(last(support.places), 'a filter');
  support.save = DRAFT;
  page.window.solRouter.navigate('/app/settings/?tab=2');
  await page.clock.advance(100);
  assert.deepStrictEqual([page.asked.length, page.record.assigned], [1, []], 'a page load asks');
  await page.answer(false);
  await page.menu('agents');
  support.fails = false;
  await page.menu('support');
  assert.deepStrictEqual(last(support.places), DRAFT.state, 'and the menu brings it back');
});

asyncCase('drafts: a failed view that is mounted again has what the owner typed in it, up to the moment it is replaced', async () => {
  for (const [typed, blocks] of [[DRAFT, null], [{ state: 'a filter' }, true]]) {
    const { page, lock, support, seen } = await leftDraft();
    support.save = { state: 'a filter' };
    await page.menu('sources');
    support.fails = true;
    await page.menu('support');
    const before = seen();
    support.fails = false;
    lock.says = 'unread';
    page.setConnected(true);
    await page.clock.advance(3000);
    assert.strictEqual(seen(), before);
    Object.assign(support, { save: typed, blocks });
    lock.says = 'same';
    await page.clock.advance(6000);
    // Work it can't keep, such as a chosen file, holds it there: nobody pressed for this.
    assert.deepStrictEqual([seen(), last(support.places), page.asked.length], blocks ? [before, 'a filter', 0] : [before + 1, DRAFT.state, 0]);
  }
});

asyncCase('drafts: a failed view that can\'t say what it holds is asked about before it is replaced', async () => {
  const { page, support, seen } = await leftDraft();
  support.save = { state: 'a filter' };
  await page.menu('sources');
  support.fails = true;
  await page.menu('support');
  Object.defineProperty(support, 'save', { configurable: true, get() { throw new Error('no save'); } });
  const before = seen();
  support.fails = false;
  page.setConnected(true);
  await page.clock.advance(6000);
  assert.deepStrictEqual([seen(), page.asked.length], [before, 0], 'not by itself');
  await page.menu('agents');
  assert.strictEqual(page.asked.length, 1, 'and a press asks');
  await page.answer(true);
  Object.defineProperty(support, 'save', { value: {}, writable: true });
  await page.menu('support');
  assert.strictEqual(last(support.places), 'a filter', 'the place it was opened with is still its place');
});

asyncCase('drafts: "try again" asks about a page load last, so what began while it waited is asked about too', async () => {
  for (const yes of [true, false]) {
    const { page, lock, support } = await leftDraft();
    support.save = {};
    await page.menu('sources');
    support.throws = true;
    await page.menu('support');
    page.setBuildChanged(true);
    lock.says = 'unread';
    page.main().walk().find((node) => node.tagName === 'BUTTON' && node.classList.contains('surface-state-retry')).click();
    await page.clock.advance(3000);
    assert.strictEqual(page.asked.length, 0);
    page.window.solPlaces.holdPage(() => true);
    lock.says = 'same';
    await page.clock.advance(6000);
    assert.deepStrictEqual([page.asked.length, page.record.reloads.length], [1, 0]);
    await page.answer(yes);
    await page.clock.advance(500);
    assert.deepStrictEqual([page.asked.length, page.record.reloads.length], [1, yes ? 1 : 0]);
    // The browser goes on asking about a page that stays.
    const event = { type: 'beforeunload', defaultPrevented: false, preventDefault() { event.defaultPrevented = true; } };
    page.window.dispatchEvent(event);
    assert.strictEqual(event.defaultPrevented, !yes);
  }
});

asyncCase('drafts: a yes to losing one thing is no yes to the next, on a move as on a page load', async () => {
  for (const second of [true, false]) {
    const { page, support } = await leftDraft();
    await page.menu('agents');
    // One draft of support is waiting, and this visit begins another, with a file.
    await page.press('/app/support/?ticket=9');
    support.save = { state: 'another', unfinished: true };
    support.blocks = { message: 'the file' };
    await page.menu('sources');
    assert.deepStrictEqual(page.asked.map((one) => one.message), ['the file']);
    await page.answer(true);
    assert.deepStrictEqual([page.asked.length, page.address()], [2, '/app/support/?ticket=9'], 'the draft is another thing');
    await page.answer(second);
    await page.clock.advance(500);
    assert.deepStrictEqual([page.asked.length, page.address()], [2, second ? '/app/sources/' : '/app/support/?ticket=9']);
    if (second) assert.deepStrictEqual([...page.window.solPlaces.held().unfinished], ['support'], 'the one that was waiting still is');
  }
});

asyncCase('drafts: an older place of a view never takes the one with the draft away', async () => {
  for (const how of ['the return button', 'a back']) {
    const page = await keeperPage('sources', '?item=1');
    const { sources } = page.kept;
    sources.save = { state: 'the list' };
    await page.press('/app/agents/?about=3');
    await page.press('/app/sources/?item=7');
    sources.save = DRAFT;
    await page.press('/app/support/?ticket=9');
    if (how === 'a back') { await page.back(); await page.back(); await page.back(); } else {
      last(page.returns).onReturn();
      await page.clock.advance(50);
    }
    const asked = page.asked.length;
    if (how === 'a back') {
      // Past the item with the draft and the agent, to the list it began from.
      assert.deepStrictEqual([page.address(), last(sources.places), asked], ['/app/sources/?item=1', 'the list', 0], how);
      assert.deepStrictEqual([...page.window.solPlaces.held().unfinished], [], how);
      sources.save = { state: 'the list' };
      page.history.go(2);
      await page.clock.advance(50);
      assert.deepStrictEqual([page.address(), last(sources.places)], ['/app/sources/?item=7', DRAFT.state], how);
      continue;
    }
    sources.save = { state: 'the list' };
    if (how === 'the return button') {
      assert.deepStrictEqual([page.address(), last(sources.places), asked], ['/app/sources/?item=1', 'the list', 0], how);
      assert.deepStrictEqual([...page.window.solPlaces.held().unfinished], [], 'the view on the page is not its own hint');
      await page.menu('home');
      await page.menu('sources');
      assert.deepStrictEqual([page.address(), last(sources.places)], ['/app/sources/?item=7', DRAFT.state], how);
    }
  }
});

asyncCase('drafts: a second one stays within reach when the list a detail was opened from is opened again', async () => {
  const page = await twoDrafts();
  const { support } = page.kept;
  await page.press('/app/sources/one');
  await page.clock.advance(300);
  assert.deepStrictEqual([page.address(), last(page.returns)?.view, page.asked.length], ['/app/sources/one', 'support', 0], `control: ${page.where()} ${page.address()} ${last(page.returns)?.view}`);
  // How far it is to the list isn't known, so it is opened anew.
  page.window.solPlaces.lost();
  page.link('/app/agents/?about=3').setAttribute('href', '/app/sources/?item=7');
  await page.press('/app/sources/?item=7');
  await page.clock.advance(300);
  assert.deepStrictEqual([page.address(), last(page.returns)?.view, page.asked.length], ['/app/sources/?item=7', 'support', 0], page.where());
  last(page.returns).onReturn();
  await page.clock.advance(1500);
  assert.deepStrictEqual([page.view('support'), support.text(), last(page.returns) ?? null], [true, 'second', null], page.where());
});

// The list has work of its own while an item of the same view has some waiting. Home is
// before the list, and nothing leads back from there by itself.
for (const yes of [true, false]) {
  historyCase(`drafts: a second one, passed by on the way to home, is asked about before the menu lets it go, and a ${yes ? 'yes' : 'no'} is that`, async () => {
    const page = await keeperPage();
    await page.menu('home');
    await page.menu('sources');
    const { sources } = page.kept;
    const list = page.history.index();
    await page.press('/app/agents/?about=3');
    await page.press('/app/sources/?item=7');
    sources.save = DRAFT;
    await page.press('/app/support/?ticket=9');
    last(page.returns).onReturn();
    await page.clock.advance(1500);
    const where = () => `${entriesOf(page)} on ${page.history.index()}, asked ${page.asked.length}`;
    assert.deepStrictEqual([page.address(), page.history.index(), page.asked.length], ['/app/sources/', list, 0], where());
    sources.save = { state: { text: 'second' }, unfinished: true };
    await page.press('/app/agents/?about=3');
    await page.clock.advance(300);
    sources.save = {};
    page.history.go(-2);
    await page.clock.advance(1500);
    assert.deepStrictEqual([page.view('home'), page.history.index(), page.asked.length], [true, list - 1, 0], where());
    assert.strictEqual(last(page.returns)?.view, 'sources', `the way back is there: ${where()}`);
    await page.menu('support');
    assert.strictEqual(page.asked.length, 1, where());
    await page.answer(yes);
    await page.clock.advance(300);
    if (!yes) {
      last(page.returns).onReturn();
      await page.clock.advance(1500);
      assert.deepStrictEqual([page.address(), last(sources.places)], ['/app/sources/', { text: 'second' }], where());
      sources.save = {};
      await page.menu('support');
    }
    assert.deepStrictEqual([page.view('support'), last(page.returns) ?? null], [true, null], where());
    await page.menu('sources');
    assert.deepStrictEqual([page.address(), last(sources.places), page.asked.length], ['/app/sources/?item=7', DRAFT.state, 1], where());
  });
}

asyncCase('drafts: today never takes over the place of unfinished work that is waiting there', async () => {
  const page = await keeperPage();
  const places = page.window.solPlaces;
  const at = (view, extra) => places.turn(Object.assign({ view, mode: 'push', intent: 'menu', entry: `${view}.${Math.random()}`, at: 9 }, extra));
  const kept = { view: 'home', href: '/app/home/', unfinished: true, own: true, rows: [], boxes: [], state: '"ticks"', y: 0 };
  at('support', { left: kept });
  at('home');
  at('support');
  assert.deepStrictEqual([...places.held().unfinished], ['home']);
});

asyncCase('drafts: what a view was opened with and never drew is still asked about, and still opens', async () => {
  for (const how of ['it failed', 'it threw']) {
    const { page, support } = await leftDraft();
    await page.menu('sources');
    Object.assign(support, { fails: true, throws: how === 'it threw', save: {} });
    await page.menu('support');
    assert.deepStrictEqual(last(support.places), DRAFT.state, how);
    // A page load would take it.
    page.window.solRouter.navigate('/app/settings/?tab=2');
    await page.clock.advance(500);
    assert.deepStrictEqual([page.asked.length, page.record.assigned], [1, []], how);
    await page.answer(false);
    // Another view, and back.
    await page.menu('agents');
    Object.assign(support, { throws: false });
    await page.menu('support');
    assert.deepStrictEqual([page.address(), last(support.places)], ['/app/support/?ticket=4', DRAFT.state], how);
    // The menu's own entry, on the view that failed.
    support.fails = false;
    await page.menu('support');
    assert.deepStrictEqual([page.address(), last(support.places), page.asked.length], ['/app/support/?ticket=4', DRAFT.state, 1], how);
  }
});

asyncCase('drafts: once a view has drawn, what it was opened with is over', async () => {
  const { page, support } = await leftDraft();
  await page.menu('sources');
  await page.menu('support');
  assert.deepStrictEqual(last(support.places), DRAFT.state);
  // The owner sends it, and steps to another day, which is still being read.
  support.save = { state: 'a new filter' };
  page.window.SolViews.turn({});
  assert.strictEqual(page.window.SolViews.current().state, null);
  await page.menu('sources');
  assert.deepStrictEqual([...page.window.solPlaces.held().unfinished], []);
  await page.menu('support');
  assert.strictEqual(last(support.places), 'a new filter');
  // A step that fails, and the stream is back: what it holds now goes with it.
  support.save = { state: 'newer still' };
  page.window.SolViews.turn({});
  page.window.SolViews.current().state = 'error';
  page.setConnected(true);
  await page.clock.advance(100);
  assert.strictEqual(last(support.places), 'newer still');
});

asyncCase('drafts: a yes counts on the way, so a changed build asks about the view and then the page, and goes', async () => {
  const { page } = await leftDraft();
  page.setBuildChanged(true);
  page.click('/app/support/one');
  await page.clock.advance(50);
  assert.strictEqual(page.asked.length, 1);
  await page.answer(true);
  await page.clock.advance(500);
  assert.strictEqual(page.asked.length, 2);
  await page.answer(true);
  await page.clock.advance(500);
  assert.deepStrictEqual([page.asked.length, page.record.assigned], [2, ['/app/support/one']]);
});

asyncCase('drafts: a page that would load itself again stays while one is held, and asks when the owner presses', async () => {
  const { page, support } = await leftDraft();
  await page.menu('sources');
  page.kept.agents.throws = true;
  await page.menu('agents');
  page.setBuildChanged(true);
  page.setConnected(true);
  await page.clock.advance(500);
  assert.deepStrictEqual([page.record.reloads.length, page.asked.length], [0, 0]);
  const again = page.main().walk().find((node) => node.tagName === 'BUTTON' && node.classList.contains('surface-state-retry'));
  again.click();
  await page.clock.advance(100);
  assert.deepStrictEqual([page.record.reloads.length, page.asked.length], [0, 1]);
  await page.answer(false);
  again.click();
  await page.clock.advance(100);
  assert.strictEqual(page.asked.length, 2, 'the button still works after a no');
  await page.answer(true);
  await page.clock.advance(100);
  assert.strictEqual(page.record.reloads.length, 1);
  assert.strictEqual(support.disposes, 1);
});

asyncCase('leaving: the way back stays the way back when it is asked about first', async () => {
  const page = await keeperPage();
  await page.press('/app/sources/?item=7');
  await page.press('/app/agents/?about=3');
  page.kept.agents.blocks = true;
  last(page.returns).onReturn();
  await page.clock.advance(50);
  assert.strictEqual(page.asked.length, 1);
  await page.answer(true);
  assert.strictEqual(page.address(), '/app/support/');
  assert.strictEqual(page.window.solRouter.backState(), 'none', 'the links before it are over');
});

asyncCase('places: a view is told when its words would have to outlast a load of the whole page, and never as its place is kept', async () => {
  const page = await keeperPage();
  const { support } = page.kept;
  support.told = [];
  assert.strictEqual(page.window.solPlaces.risk({ whole: true }), null);
  assert.deepStrictEqual(support.told.map((about) => about.whole), [true]);
  support.told = [];
  await page.menu('sources');
  assert.strictEqual(page.address(), '/app/sources/');
  assert.deepStrictEqual([support.told[0]?.whole, support.told.slice(1).filter((about) => about !== undefined && about.whole !== false)], [false, []], 'the move');
  assert.ok(support.told.includes(undefined), 'the place is asked for without it');
});

asyncCase('places: a hundred visits leave one place a view, and nothing followed', async () => {
  const page = await keeperPage();
  await page.menu('sources');
  await page.menu('support');
  await page.clock.advance(11000);
  const before = footprint(page);
  for (let i = 0; i < 50; i += 1) {
    await page.menu('sources');
    await page.menu('support');
  }
  await page.clock.advance(11000);
  assert.deepStrictEqual(footprint(page), before);
  const { views, following } = page.window.solPlaces.held();
  assert.deepStrictEqual([views.length, following, page.drawers.size], [1, false, 0], 'only the one that isn\'t on the page');
});

(async () => {
  for (const run of queue) await run();
  console.log('DOM CASES: ' + cases + ' passed');
})().catch((error) => {
  console.error(error.stack || error);
  process.exitCode = 1;
});
