// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Search on the view contract, under plain Node: the real fragment, mounted
// through the real view contract and read store, in a stand-in page with a
// form, events, focus, a history and a clock the cases move by hand.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { loadWindowCatalog } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');
const { loadMoves } = require('../../solstone-core-convey-shell/tests/moves_dom.js');
const { addMoves } = require('../../solstone-core-convey-shell/tests/view_moves.js');
const { firstReads } = require('../../solstone-core-convey-shell/tests/view_needs.js');

const ORIGIN = 'http://journal.test';
const VOID_TAGS = new Set(['area', 'base', 'br', 'col', 'embed', 'hr', 'img', 'input', 'link', 'meta', 'source', 'track', 'wbr']);

// ---- a small document

class Target {
  constructor() { this.listeners = new Map(); }
  addEventListener(type, fn, options) {
    const capture = typeof options === 'boolean' ? options : !!options?.capture;
    const list = this.listeners.get(type) || [];
    if (!list.some((l) => l.fn === fn && l.capture === capture)) list.push({ fn, capture });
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
    for (const { fn } of [...(this.listeners.get(event.type) || [])]) fn.call(this, event);
  }
}

class TextNode {
  constructor(text) { this.nodeType = 3; this.data = String(text); this.parentNode = null; }
  get textContent() { return this.data; }
  set textContent(v) { this.data = String(v); }
}

function simpleMatch(el, part) {
  const re = /([a-zA-Z0-9-]+)|#([\w-]+)|\.([\w-]+)|\[([\w-]+)(?:=["']?([^\]"']*)["']?)?\]/g;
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
    this.open = false;
    const self = this;
    this.classList = {
      list: () => (self.getAttribute('class') || '').split(/\s+/).filter(Boolean),
      add(c) { const l = this.list(); if (!l.includes(c)) l.push(c); self.setAttribute('class', l.join(' ')); },
      remove(c) { self.setAttribute('class', this.list().filter((x) => x !== c).join(' ')); },
      contains(c) { return this.list().includes(c); },
      toggle(c, on) { if (on === undefined ? !this.contains(c) : on) this.add(c); else this.remove(c); },
    };
    this.dataset = new Proxy({}, {
      get: (_, key) => self.getAttribute('data-' + String(key).replace(/[A-Z]/g, (c) => '-' + c.toLowerCase())) ?? undefined,
      set: (_, key, v) => { self.setAttribute('data-' + String(key).replace(/[A-Z]/g, (c) => '-' + c.toLowerCase()), v); return true; },
    });
  }
  get children() { return this.childNodes.filter((n) => n.nodeType === 1); }
  get id() { return this.getAttribute('id') || ''; }
  get className() { return this.getAttribute('class') || ''; }
  set className(v) { this.setAttribute('class', v); }
  get type() { return this.getAttribute('type') || ''; }
  set type(v) { this.setAttribute('type', v); }
  get href() {
    const raw = this.getAttribute('href');
    return raw === null ? '' : new URL(raw, this.ownerDocument.location.href).href;
  }
  set href(v) { this.setAttribute('href', v); }
  get target() { return this.getAttribute('target') || ''; }
  get hidden() { return this.hasAttribute('hidden'); }
  set hidden(v) { if (v) this.setAttribute('hidden', ''); else this.removeAttribute('hidden'); }
  setAttribute(k, v) { this.attrs.set(k, String(v)); }
  getAttribute(k) { return this.attrs.has(k) ? this.attrs.get(k) : null; }
  hasAttribute(k) { return this.attrs.has(k); }
  removeAttribute(k) { this.attrs.delete(k); }
  get textContent() { return this.childNodes.map((n) => n.textContent).join(''); }
  set textContent(v) { this.replaceChildren(); if (String(v)) this.append(String(v)); }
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
  adopt(node) {
    if (node.parentNode) node.parentNode.removeChild(node);
    node.parentNode = this;
    return node;
  }
  append(...nodes) {
    for (let node of nodes) {
      if (node === null || node === undefined) continue;
      if (typeof node === 'string') node = new TextNode(node);
      if (node.nodeType === 11) {
        const kids = [...node.childNodes];
        node.childNodes = [];
        kids.forEach((k) => { k.parentNode = this; this.childNodes.push(k); });
        continue;
      }
      this.childNodes.push(this.adopt(node));
    }
  }
  appendChild(node) { this.append(node); return node; }
  removeChild(node) {
    const i = this.childNodes.indexOf(node);
    if (i >= 0) this.childNodes.splice(i, 1);
    node.parentNode = null;
    this.ownerDocument.dropFocusFrom(node);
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
  focus() { if (this.isConnected) this.ownerDocument.activeElement = this; }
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

// A tiny parser for the fragment's own markup and the excerpts' emphasis.
function parseInto(doc, parent, html) {
  const stack = [parent];
  const re = /<!--[\s\S]*?-->|<\/([a-zA-Z0-9]+)\s*>|<([a-zA-Z0-9]+)((?:\s+[^\s=>]+(?:=(?:"[^"]*"|'[^']*'|[^\s>]+))?)*)\s*\/?>|([^<]+)/g;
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
        el.setAttribute(a[1], v.replace(/&quot;/g, '"').replace(/&amp;/g, '&'));
      }
      top.append(el);
      if (!VOID_TAGS.has(m[2].toLowerCase())) stack.push(el);
      continue;
    }
    if (m[4]) top.append(m[4].replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&amp;/g, '&'));
  }
}

function makeDocument(location) {
  const doc = new Target();
  doc.location = location;
  doc.title = 'search - journal';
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
    }, init);
    const path = [];
    for (let at = target; at; at = at.parentNode) path.push(at);
    path.forEach((node) => { if (node.fire) node.fire(event); });
    doc.fire(event);
    return event;
  };
  return doc;
}

class DOMParser {
  constructor(doc) { this.doc = doc; }
  parseFromString(html) {
    const body = this.doc.createElement('body');
    parseInto(this.doc, body, String(html));
    return { body };
  }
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

// ---- one page with search in it

function makePage({ manifestDir, searchHtml, dateFormatSource }, address = '/app/search/', { coarse = false } = {}) {
  let current = new URL(address, ORIGIN);
  const location = {
    get origin() { return ORIGIN; },
    get href() { return current.href; },
    get pathname() { return current.pathname; },
    get search() { return current.search; },
    get hash() { return current.hash; },
    set(url) { current = new URL(url, current.href); },
    assign(url) { loads.push(new URL(url, current.href).href); },
    reload() { loads.push('reload'); },
  };
  const loads = [];
  const doc = makeDocument(location);
  doc.loads = loads;
  const clock = makeClock();
  const calls = [];
  const marks = [];
  const window = new Target();
  const entries = [{ url: current.href, state: { solRoute: { id: 'e0', owner: 'router' } } }];
  let index = 0;
  let serial = 0;
  window.history = {
    get state() { return entries[index].state; },
    get length() { return entries.length; },
    pushState(state, _t, url) {
      entries.splice(index + 1);
      entries.push({ url: new URL(url, current.href).href, state });
      index += 1;
      location.set(entries[index].url);
    },
    replaceState(state, _t, url) {
      entries[index] = { url: url === undefined ? entries[index].url : new URL(url, current.href).href, state };
      location.set(entries[index].url);
    },
    go(delta) {
      const next = index + delta;
      if (next < 0 || next >= entries.length) return;
      index = next;
      location.set(entries[index].url);
      window.fire({ type: 'popstate', state: entries[index].state });
    },
    back() { this.go(-1); },
    forward() { this.go(1); },
  };
  // The router's part of a view's own entry: an entry id of its own.
  window.solRouter = {
    viewEntry(kind, url) {
      if (kind === 'push') {
        serial += 1;
        window.history.pushState({ solRoute: { id: 'v' + serial, owner: 'view' } }, '', url);
      } else {
        window.history.replaceState(window.history.state, '', url);
      }
    },
  };
  window.matchMedia = (query) => ({ matches: coarse && query === '(pointer: coarse)' });
  window.scrollY = 0;
  window.scrollTo = (_x, y) => { window.scrollY = y; };
  window.location = location;
  window.document = doc;
  window.setTimeout = clock.setTimeout;
  window.clearTimeout = clock.clearTimeout;
  window.setInterval = clock.setInterval;
  window.clearInterval = clock.clearInterval;
  window.beginViewReady = (view, detail) => {
    let done = false;
    return (state) => { if (!done) { done = true; marks.push(Object.assign({ view, state }, detail)); } };
  };
  window.apiJson = (url, opts = {}) => new Promise((resolve, reject) => {
    const call = { url, opts, aborted: false, settled: false,
      answer(body) { if (!call.settled) { call.settled = true; resolve(body); } },
      fail(error) { if (!call.settled) { call.settled = true; reject(error); } } };
    if (opts.signal) {
      const onAbort = () => { call.aborted = true; call.fail(abortError()); };
      if (opts.signal.aborted) onAbort();
      else opts.signal.addEventListener('abort', onAbort, { once: true });
    }
    calls.push(call);
  });
  window.logError = (error) => { throw error; };
  window.readOutcome = (error) => error.outcome || 'failed';
  window.writeOutcome = (error) => error.outcome || 'unknown';
  const notices = [];
  const questions = [];
  window.SolQuestion = { ask: async (asked) => { questions.push(asked); return false; } };
  window.AppServices = { notifications: { show: (notice) => notices.push(notice) }, visibleInterval(fn, ms) { const id = clock.setInterval(fn, ms); return () => clock.clearInterval(id); } };
  window.appEvents = { linkLost: () => false, onLink: () => () => {}, buildChanged: () => false };
  const returns = new Set();
  window.solContinuity = { resting: () => false, onReturn(fn) { returns.add(fn); return () => returns.delete(fn); } };

  // The shell around the view: a rail with search and home, and <main>.
  parseInto(doc, doc.body, '<nav id="app-rail"><a href="/app/home/" data-app-name="home">home</a><a href="/app/search/" data-app-name="search">search</a></nav><main id="main-content" tabindex="-1"></main>');
  const main = doc.getElementById('main-content');
  const markup = searchHtml.replace(/<script[\s\S]*?<\/script>/g, '').replace(/<style>[\s\S]*?<\/style>/, '');
  parseInto(doc, main, markup);

  const context = vm.createContext({
    window, document: doc, location, history: window.history,
    DOMParser: function () { return new DOMParser(doc); },
    URL, URLSearchParams, AbortController, DOMException, WeakMap, Map, Set, Promise,
    console, Math, Number, String, Object, Array, Boolean, Date, Intl, JSON, Error,
    setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout,
  });
  context.self = window;
  const shell = path.resolve(manifestDir, '../solstone-core-convey-shell/assets/static');
  loadWindowCatalog(context);
  vm.runInContext(dateFormatSource, context);
  vm.runInContext(fs.readFileSync(path.join(shell, 'store.js'), 'utf8'), context);
  loadMoves(context);
  vm.runInContext(fs.readFileSync(path.join(shell, 'views.js'), 'utf8'), context);
  vm.runInContext(fs.readFileSync(path.join(shell, 'writes.js'), 'utf8'), context);
  // What the router gives a view: held moves.
  let moves = null;
  const { register } = window.SolViews;
  let needs = null;
  window.SolViews.register = (name, view) => {
    needs = view.needs;
    register(name, Object.assign({}, view, {
      mount(ctx) {
        moves = addMoves(Object.create(ctx));
        moves.place = page.place;
        moves.keep = (hooks) => { page.kept = hooks; };
        return view.mount(moves);
      },
    }));
  };
  const before = { calls: calls.length, html: main.textContent };
  vm.runInContext(searchHtml.match(/<script>([\s\S]*?)<\/script>/)[1], context);
  const loadedQuietly = calls.length === before.calls && main.textContent === before.html;

  const ready = [];
  const page = {
    place: null, kept: null,
    needs, window, doc, main, clock, calls, marks, notices, questions, entries, location, ready, loadedQuietly,
    index: () => index,
    cancelMove: () => moves.cancelMove(),
    returned: () => returns.forEach((fn) => fn()),
    root: () => doc.getElementById('journal-search'),
    q: (s) => doc.querySelector(s),
    searches: () => calls.filter((c) => c.url.startsWith('/app/search/api/search?')),
    async mount() {
      page.view = await window.SolViews.mount('search', { reportReady: (s) => ready.push(s) });
      await flush();
      return page.view;
    },
    // Another view takes the page, as the shell's place() does.
    leave(next = '/app/home/') {
      window.history.pushState({ solRoute: { id: 'r' + (++serial), owner: 'router' } }, '', next);
    },
    replaceView() {
      window.SolViews.dispose();
      main.replaceChildren();
      parseInto(doc, main, '<section id="home"><h1>home</h1></section>');
    },
    submit() {
      const form = doc.querySelector('form');
      const event = doc.dispatch(form, { type: 'submit' });
      if (!event.defaultPrevented) doc.loads.push('form');
      return event;
    },
    type(name, value) {
      const field = doc.querySelector(`[name=${name}]`);
      field.value = value;
      doc.dispatch(field, { type: 'input' });
    },
  };
  return page;
}

function flush() {
  return new Promise((resolve) => setImmediate(resolve));
}

async function settle() {
  for (let i = 0; i < 5; i += 1) await flush();
}

function answer(days, extra = {}) {
  return Object.assign({
    total: days.reduce((n, d) => n + d.total, 0),
    total_days: days.length,
    days,
  }, extra);
}

function day(d, hits = 1, total = hits) {
  return {
    day: d,
    total,
    showing: hits,
    results: Array.from({ length: hits }, (_, i) => ({
      path: `${d}/ja1r/0900${i}0_300/audio.jsonl`, stream: 'ja1r', day: d,
      text: `hit <strong>${i}</strong>`, entry_id: `e${i}`, idx: i,
    })),
  };
}

const ALPHA = answer([day('20260403', 2, 9), day('20260402', 1)], { total_days: 25 });
const BETA = answer([day('20260310', 1)]);

module.exports = async function searchContractCases(env) {
  const { test } = env;
  const page = (address, options) => makePage(env, address, options);

  await test('the script only registers: nothing reads or draws at load', async () => {
    const p = page('/app/search/?q=alpha');
    assert.ok(p.loadedQuietly, 'no read and no drawing when the script loads');
    assert.strictEqual(p.window.SolViews.registered('search'), true);
  });

  await test('a mount reads through the store and draws its answer', async () => {
    const p = page('/app/search/?q=alpha&from=&to=');
    await p.mount();
    assert.strictEqual(p.q('[name=q]').value, 'alpha');
    const [call] = p.searches();
    assert.ok(call.url.includes('q=alpha') && call.url.includes('limit=5') && call.url.includes('offset=0'), call.url);
    assert.strictEqual(p.view.ctx.held().reads, 2, 'the search and the index status are the mount\'s');
    assert.strictEqual(p.root().getAttribute('aria-busy'), 'true');
    call.answer(ALPHA);
    await settle();
    assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 2);
    assert.strictEqual(p.root().hasAttribute('aria-busy'), false);
    assert.deepStrictEqual(p.ready, ['content']);
  });

  await test('what it needs to open is the search it then makes, and nothing for one still held', async () => {
    for (const query of ['q=two words&from=2020-01-01&to=2020-01-01&offset=100', 'q=&transactions=true', 'from=2020-01-01', 'q=a&from=2020-01-02&to=2020-01-01']) {
      const p = page('/app/search/?' + query);
      await p.mount();
      assert.deepStrictEqual(await firstReads(p.needs, p.location.href), p.searches().map((call) => call.url), query);
    }
    const p = page('/app/search/?q=alpha');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    assert.strictEqual((await firstReads(p.needs, p.location.href)).length, 1);
    assert.deepStrictEqual(await firstReads(p.needs, p.location.href, { entry: 'e0' }), []);
  });

  await test('an entity the words name is offered above the results, and alone when there are none', async () => {
    const p = page('/app/search/?q=ada');
    await p.mount();
    const entities = [{ id: 'ada reyes', name: 'Ada <b>Reyes', type: 'Person', other_name: null }];
    p.searches()[0].answer(answer([day('20260403', 1)], { entities }));
    await settle();
    const [first, second] = p.q('.search-results').children;
    assert.strictEqual(new URL(first.querySelector('a').href).pathname, '/app/entities/');
    assert.strictEqual(new URL(first.querySelector('a').href).hash, '#ada%20reyes');
    assert.strictEqual(first.querySelector('a').textContent, 'Ada <b>Reyes');
    assert.strictEqual(second.className, 'search-day');
    const alone = page('/app/search/?q=ada&from=2020-01-01&to=2020-01-02');
    await alone.mount();
    alone.searches()[0].answer(answer([], { entities }));
    await settle();
    assert.strictEqual(alone.q('.search-results').querySelectorAll('.search-entity').length, 1);
    assert.deepStrictEqual(alone.ready, ['content']);
  });

  await test('every link out of the answers can be found again on the way back', async () => {
    const p = page('/app/search/?q=ada');
    await p.mount();
    const hit = (more) => Object.assign({ id: more.path, stream: 'ja1r', day: '20260403', text: 'a', entry_id: 'e', idx: 0 }, more);
    p.searches()[0].answer(answer([Object.assign(day('20260403', 1), { results: [
      hit({ path: '20260403/ja1r/090000_300/audio.jsonl' }),
      hit({ path: 'reflections/weekly/20260403.md', week_url: '/app/home/week/20260403' }),
      hit({ path: 'elsewhere', day: '20260401', stream: null }),
    ] })], { entities: [{ id: 'ada', name: 'Ada', type: 'Person', other_name: null }] }));
    await settle();
    const links = p.q('.search-results').querySelectorAll('a').filter((a) => new URL(a.href, p.location.href).pathname !== '/app/search/');
    const named = links.map((a) => {
      const row = a.closest('[data-place]');
      return [row?.getAttribute('data-place') || null, row === a ? '' : a.getAttribute('data-place-part')];
    });
    assert.ok(named.length >= 5, String(named.length));
    for (const [row, part] of named) assert.ok(row && part !== null, JSON.stringify(named));
    assert.strictEqual(new Set(named.map(String)).size, named.length, 'each by a name of its own');
  });

  await test('no transactions matched offers the same words and days again, without the filter', async () => {
    const p = page('/app/search/?q=kiln&from=2026-04-01&to=2026-04-30&transactions=true');
    await p.mount();
    p.searches()[0].answer(answer([]));
    await settle();
    p.doc.dispatch(p.q('.search-status').querySelector('button'), { type: 'click', button: 0 });
    await settle();
    const asked = new URL(p.searches()[1].url, 'https://journal.example').searchParams;
    assert.deepStrictEqual(['q', 'day_from', 'day_to', 'transactions'].map((name) => asked.get(name)), ['kiln', '20260401', '20260430', null]);
    assert.strictEqual(p.q('[name=transactions]').checked, false);
    p.searches()[1].answer(ALPHA);
    await settle();
    assert.strictEqual(p.q('.search-status').querySelector('button'), null);
    // With no words there is nothing else to search for.
    const bare = page('/app/search/?q=&transactions=true');
    await bare.mount();
    bare.searches()[0].answer(answer([]));
    await settle();
    assert.strictEqual(bare.q('.search-status').querySelector('button'), null);
  });

  await test('transactions can be browsed without search words', async () => {
    const p = page('/app/search/');
    await p.mount();
    p.q('[name=transactions]').checked = true;
    p.submit();
    await settle();
    const [call] = p.searches();
    assert.ok(call.url.includes('transactions=true'), call.url);
    assert.strictEqual(p.q('[name=transactions]').checked, true);
    call.answer(ALPHA);
    await settle();
  });

  await test('an empty address reads nothing and is ready at once', async () => {
    const p = page('/app/search/');
    await p.mount();
    assert.strictEqual(p.searches().length, 0);
    assert.deepStrictEqual(p.ready, ['content']);
  });

  await test('dispose mid-search leaves no timer, no read, no busy mark, and draws nothing', async () => {
    const p = page('/app/search/?q=alpha');
    const timersBefore = p.clock.live();
    await p.mount();
    p.clock.advance(3000);
    assert.ok(p.q('.search-status').textContent.startsWith('still searching'), 'the slow read says so');
    const held = p.view.ctx.held();
    assert.strictEqual(held.reads, 2, 'the search and the index status');
    assert.ok(held.timeouts + held.intervals >= 1, 'a progress timer is the mount\'s');
    const call = p.searches()[0];
    const statusText = p.q('.search-status').textContent;
    p.leave();
    p.replaceView();
    assert.strictEqual(call.aborted, true, 'the read is aborted when the view goes');
    assert.strictEqual(p.clock.live(), timersBefore, 'no timer outlives the view');
    const after = p.view.ctx.held();
    assert.strictEqual(after.timeouts + after.intervals + after.reads + after.listeners, 0);
    call.answer(ALPHA);
    await settle();
    p.clock.advance(20000);
    assert.strictEqual(p.doc.querySelectorAll('[aria-busy]').length, 0, 'no busy mark on the next view');
    assert.ok(!p.main.textContent.includes('still searching'), 'no still-searching text on the next view');
    assert.ok(statusText.startsWith('still searching'));
    assert.strictEqual(p.doc.querySelectorAll('.search-day').length, 0, 'nothing drawn');
  });

  await test('while a back to another view waits, search is still the page and draws its answer', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    p.leave('/app/memories/20260403');
    p.searches()[0].answer(ALPHA);
    await settle();
    assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 2);
    assert.strictEqual(p.root().hasAttribute('aria-busy'), false);
  });

  await test('a submit stops the page\'s unanswered first search, and is one in-page entry once it answers', async () => {
    const p = page('/app/search/?q=alpha&from=&to=');
    await p.mount();
    const old = p.searches()[0];
    const length = p.entries.length;
    p.q('[name=q]').focus();
    p.q('[name=q]').value = 'beta';
    const event = p.submit();
    await settle();
    assert.strictEqual(event.defaultPrevented, true, 'no page load');
    assert.strictEqual(p.doc.loads.length, 0);
    assert.strictEqual(old.aborted, true, 'the old read is aborted');
    old.answer(ALPHA);
    const fresh = p.searches()[1];
    assert.ok(fresh.url.includes('q=beta'));
    await settle();
    assert.strictEqual(p.entries.length, length, 'no entry before there is something to show');
    assert.strictEqual(p.root().getAttribute('aria-busy'), 'true');
    fresh.answer(BETA);
    await settle();
    assert.strictEqual(p.entries.length, length + 1, 'one entry');
    assert.strictEqual(p.location.search, '?q=beta&from=&to=', 'the address the form builds');
    const days = p.q('.search-results').querySelectorAll('h2').map((h) => h.textContent);
    assert.strictEqual(days.length, 1, 'only the new answer is drawn');
    assert.strictEqual(p.doc.activeElement, p.q('[name=q]'), 'focus stays in the field');
    assert.deepStrictEqual(p.marks.map((m) => [m.view, m.state, m.update]), [['search', 'content', true]]);
  });

  await test('a search that is given up or gets no answer leaves the last one, its address and what it said', async () => {
    const p = page('/app/search/?q=alpha&from=&to=');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    const said = p.q('.search-status').textContent;
    const length = p.entries.length;
    const stays = (why) => {
      assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 2, why);
      assert.strictEqual(p.q('.search-status').textContent, said, why);
      assert.strictEqual(p.root().hasAttribute('aria-busy'), false, why);
      assert.strictEqual(p.location.search, '?q=alpha&from=&to=', why);
      assert.strictEqual(p.entries.length, length, why);
      assert.strictEqual(p.q('[name=q]').value, 'beta', 'the words typed stay');
    };
    p.q('[name=q]').value = 'beta';
    p.submit();
    await settle();
    assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 2, 'the last answer stays while the next is read');
    assert.notStrictEqual(p.q('.search-status').textContent, said, 'and the page says it is searching');
    p.cancelMove();
    await settle();
    assert.strictEqual(p.searches()[1].aborted, true, 'the journal is not left searching');
    stays('given up');
    p.submit();
    await settle();
    p.searches()[2].fail(Object.assign(new Error('busy'), { outcome: 'transient' }));
    await settle();
    stays('no answer');

    const q = page('/app/search/?q=alpha');
    await q.mount();
    q.q('[name=q]').value = 'beta';
    q.submit();
    await settle();
    q.cancelMove();
    await settle();
    assert.strictEqual(q.searches().length, 3, 'a first search stopped for one that was given up is asked again');
    assert.ok(q.searches()[2].url.includes('q=alpha'));
  });

  await test('words typed since the last search stay through back, and through an answer that comes later', async () => {
    const p = page('/app/search/?q=alpha&from=&to=');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    p.q('[name=q]').value = 'beta';
    p.submit();
    await settle();
    p.type('q', 'beta and more');
    p.searches()[1].answer(BETA);
    await settle();
    assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 1, 'typing does not stop the search that was asked for');
    assert.strictEqual(p.q('[name=q]').value, 'beta and more');
    p.window.history.back();
    await settle();
    assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 2);
    assert.strictEqual(p.q('[name=q]').value, 'beta and more');
  });

  await test('the date options stay as they were left when an answer comes, and follow another search\'s dates', async () => {
    const p = page('/app/search/?q=alpha&from=&to=');
    await p.mount();
    const dates = p.q('#search-date-options');
    assert.ok(!dates.open, 'closed with no dates');
    dates.open = true;
    p.searches()[0].answer(ALPHA);
    await settle();
    assert.ok(dates.open, 'an answer leaves them open');
    const dated = page('/app/search/?q=alpha&from=2026-01-01&to=');
    await dated.mount();
    assert.ok(dated.q('#search-date-options').open, 'open where dates are set');
  });

  await test('results stay when the search the index was updated for gets no answer, and it is asked again on the return', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    const status = () => p.calls.filter((c) => c.url === '/app/search/api/status').at(-1);
    p.searches()[0].answer(ALPHA);
    status().answer({ state: 'behind', pending_changes: 2 });
    await settle();
    p.doc.dispatch(p.q('.search-index-banner').querySelector('button'), { type: 'click', button: 0 });
    await settle();
    p.calls.find((c) => c.url === '/app/health/api/search/update').answer({ status: 'queued' });
    await settle();
    status().answer({ state: 'ready', pending_changes: 0 });
    await settle();
    p.searches()[1].fail(Object.assign(new Error('gone'), { outcome: 'transient' }));
    await settle();
    assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 2);
    assert.strictEqual(p.root().hasAttribute('aria-busy'), false);
    p.returned();
    status().answer({ state: 'ready', pending_changes: 0 });
    await settle();
    assert.strictEqual(p.searches().length, 3);
    p.searches()[2].answer(BETA);
    await settle();
    assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 1);
  });

  await test('submitting the same address again reads again without a new entry', async () => {
    const p = page('/app/search/?q=alpha&from=&to=');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    const length = p.entries.length;
    p.submit();
    await settle();
    assert.strictEqual(p.entries.length, length);
    assert.strictEqual(p.searches().length, 2, 'a fresh read');
  });

  await test('a paging link is one entry; focus moves to the first new heading, never to the page', async () => {
    const p = page('/app/search/?q=alpha&from=&to=');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    const older = p.q('.search-paging').querySelector('a');
    assert.strictEqual(older.textContent, 'older matching days');
    older.focus();
    const length = p.entries.length;
    const event = older.click();
    await settle();
    assert.strictEqual(event.defaultPrevented, true);
    assert.strictEqual(p.doc.loads.length, 0, 'no page load');
    assert.strictEqual(p.doc.activeElement, older, 'focus stays on the link while the next page is read');
    const next = p.searches()[1];
    assert.ok(next.url.includes('offset=20'));
    next.answer(answer([day('20260301', 1)], { total_days: 25 }));
    await settle();
    assert.strictEqual(p.entries.length, length + 1);
    assert.ok(p.location.search.includes('offset=20'), p.location.search);
    const heading = p.q('.search-results').querySelector('h2');
    assert.strictEqual(p.doc.activeElement, heading, 'focus is on the first day heading');
    assert.notStrictEqual(p.doc.activeElement, p.doc.body);
  });

  await test('"more from this day" is one entry for that day', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    const more = p.q('.search-results').querySelectorAll('a').find((a) => a.textContent === 'more from this day');
    more.click();
    await settle();
    assert.ok(p.searches()[1].url.includes('limit=100'), 'a day\'s page');
    p.searches()[1].answer(answer([day('20260403', 9)]));
    await settle();
    assert.strictEqual(p.location.search, '?q=alpha&from=2026-04-03&to=2026-04-03');
  });

  await test('a page with no results keeps focus on <main>', async () => {
    const p = page('/app/search/?q=alpha&offset=40');
    await p.mount();
    p.searches()[0].answer(answer([], { total: 12, total_days: 25 }));
    await settle();
    const back = p.q('.search-paging').querySelectorAll('a').find((a) => a.textContent === 'back to first results');
    back.focus();
    back.click();
    await settle();
    p.searches()[1].answer(answer([]));
    await settle();
    assert.strictEqual(p.doc.activeElement, p.main);
  });

  await test('back and forward between two searches restore the form, the results and the scroll, with no new read', async () => {
    const p = page('/app/search/?q=alpha&from=&to=');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    p.window.scrollY = 640;
    p.q('[name=q]').value = 'beta';
    p.submit();
    await settle();
    p.searches()[1].answer(BETA);
    await settle();
    assert.strictEqual(p.window.scrollY, 0, 'a new search starts at the top');
    p.window.scrollY = 80;
    const reads = p.searches().length;
    p.window.history.back();
    await settle();
    assert.strictEqual(p.q('[name=q]').value, 'alpha', 'the form shows the entry\'s query');
    assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 2, 'the entry\'s results');
    assert.strictEqual(p.window.scrollY, 640, 'the entry\'s scroll');
    assert.strictEqual(p.searches().length, reads, 'restored from what the page already had');
    p.window.history.forward();
    await settle();
    assert.strictEqual(p.q('[name=q]').value, 'beta');
    assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 1);
    assert.strictEqual(p.window.scrollY, 80);
    assert.strictEqual(p.searches().length, reads);
    assert.strictEqual(p.marks.length, 3, 'each restore is marked ready');
  });

  await test('an answer held for a back goes with the journal it came from', async () => {
    const p = page('/app/search/?q=alpha&from=&to=');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    p.q('[name=q]').value = 'beta';
    p.submit();
    await settle();
    p.searches()[1].answer(BETA);
    await settle();
    p.window.fire({ type: 'sol-dashboard-journal-left' });
    p.window.history.back();
    await settle();
    assert.strictEqual(p.searches().length, 3, 'it is asked for again');
    assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 1, 'and not drawn from memory');
  });

  await test('back to unfiltered results checks purchases again before displaying them', async () => {
    const p = page('/app/search/?q=cedar');
    await p.mount();
    const mixed = day('20260403', 2);
    mixed.results[1].path = '20260403/lunchmoney.123/120000_300/transaction_rows.jsonl';
    mixed.results[1].text = 'Cedar Cafe 4.75';
    p.searches()[0].answer(answer([mixed]));
    await settle();
    assert.ok(p.q('.search-results').textContent.includes('4.75'));
    const results=p.q('.search-results');
    assert.ok(results.querySelectorAll('a').some(a=>a.href.endsWith('/app/memories/20260403?stream=lunchmoney.123#120000_300/transcript')));
    assert.strictEqual(results.querySelectorAll('.search-source').length,1,'only the recording can expand in place');
    p.q('[name=q]').value = 'beta';
    p.submit();
    await settle();
    p.searches()[1].answer(BETA);
    await settle();
    p.window.history.back();
    await settle();
    assert.strictEqual(p.searches().length, 3);
    assert.ok(!p.q('.search-results').textContent.includes('4.75'));
    p.searches()[2].answer(answer([]));
    await settle();
    assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 0);
  });

  for (const state of ['absent', 'behind']) {
    await test('transactions without search words rerun when the index was ' + state, async () => {
      const p = page('/app/search/?q=&transactions=true');
      await p.mount();
      const status = () => p.calls.filter(c => c.url === '/app/search/api/status').at(-1);
      if (state === 'behind') p.searches()[0].answer(answer([]));
      status().answer({ state, pending_changes: 2 });
      await settle();
      if (state === 'absent') assert.ok(p.searches()[0].aborted);
      const button = p.q('.search-index-banner').querySelector('button');
      p.doc.dispatch(button, { type: 'click', button: 0 });
      await settle();
      p.calls.find(c => c.url === '/app/health/api/search/update').answer({ status: 'queued' });
      await settle();
      status().answer({ state: 'ready', pending_changes: 0 });
      await settle();
      assert.strictEqual(p.searches().length, 2);
      assert.ok(p.searches()[1].url.includes('transactions=true'));
      p.searches()[1].answer(answer([]));
      await settle();
    });
  }

  await test('back to an entry whose answer is not held reads it again', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    const first = p.searches()[0];
    p.q('[name=q]').value = 'beta';
    p.submit();
    await settle();
    assert.strictEqual(first.aborted, true);
    p.searches()[1].answer(BETA);
    await settle();
    p.window.history.back();
    await settle();
    assert.strictEqual(p.searches().length, 3, 'alpha was never answered, so it is read');
  });

  await test('the rail\'s search on a results page is one entry for the empty search', async () => {
    const p = page('/app/search/?q=alpha');
    const shipped = p.q('.search-status').textContent;
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    const rail = p.q('#app-rail a[data-app-name="search"]');
    rail.focus();
    const length = p.entries.length;
    const event = rail.click();
    await settle();
    assert.strictEqual(event.defaultPrevented, true, 'no page load');
    assert.strictEqual(p.entries.length, length + 1);
    assert.strictEqual(p.location.href, ORIGIN + '/app/search/');
    assert.strictEqual(p.q('[name=q]').value, '');
    assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 0);
    assert.strictEqual(p.q('.search-status').textContent, shipped, 'the status the fragment ships with');
    assert.strictEqual(p.searches().length, 1, 'nothing to read');
    assert.strictEqual(p.doc.activeElement, rail);
  });

  // A phone's tap focuses nothing and blurs what had focus.
  await test('a tap on the rail\'s search on results, with focus nowhere, puts focus on <main>, never the page', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    p.doc.activeElement = p.doc.body;
    p.q('#app-rail a[data-app-name="search"]').click();
    assert.strictEqual(p.location.href, ORIGIN + '/app/search/');
    assert.strictEqual(p.doc.activeElement, p.main);
  });

  await test('a tap on older matching days from <main> moves focus to the first day heading', async () => {
    const p = page('/app/search/?q=alpha&from=&to=');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    p.main.setAttribute('tabindex', '-1');
    p.main.focus();
    p.q('.search-paging').querySelector('a').click();
    assert.strictEqual(p.doc.activeElement, p.main, 'focus waits on <main> while the page reads');
    await settle();
    p.searches()[1].answer(answer([day('20260301', 1)], { total_days: 25 }));
    await settle();
    assert.strictEqual(p.doc.activeElement, p.q('.search-results').querySelector('h2'));
  });

  await test('back between two searches with focus nowhere moves focus to the first day heading', async () => {
    const p = page('/app/search/?q=alpha&from=&to=');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    p.q('[name=q]').value = 'beta';
    p.submit();
    await settle();
    p.searches()[1].answer(BETA);
    await settle();
    p.doc.activeElement = p.doc.body;
    p.window.history.back();
    await settle();
    assert.strictEqual(p.doc.activeElement, p.q('.search-results').querySelector('h2'));
  });

  await test('links search does not take: the same address, another view, a modified click', async () => {
    const p = page('/app/search/');
    await p.mount();
    assert.strictEqual(p.q('#app-rail a[data-app-name="search"]').click().defaultPrevented, false, 'the same address is the router\'s');
    assert.strictEqual(p.q('#app-rail a[data-app-name="home"]').click().defaultPrevented, false, 'another view is the router\'s');
    p.location.set('/app/search/?q=alpha');
    assert.strictEqual(p.q('#app-rail a[data-app-name="search"]').click({ metaKey: true }).defaultPrevented, false);
    assert.strictEqual(p.q('#app-rail a[data-app-name="search"]').click({ defaultPrevented: true }).defaultPrevented, true);
  });

  await test('a result opens its transcripts segment, map day and week through the router', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    p.searches()[0].answer(answer([{ day: '20260403', total: 3, showing: 3, results: [
      { path: '20260403/ja1r/090000_300/audio.jsonl', stream: 'ja1r', day: '20260403', text: 'a' },
      { path: '20260403/location.md', day: '20260403', text: 'b', location_key: 'abc' },
      { path: 'reflections/weekly/20260403.md', week_url: '/app/home/week/20260403', text: 'c' },
    ] }]));
    await settle();
    const hrefs = p.q('.search-results').querySelectorAll('a.search-link').map((a) => a.getAttribute('href'));
    assert.deepStrictEqual(hrefs, ['/app/memories/20260403?stream=ja1r#090000_300', '/app/map/20260403#location=abc', '/app/home/week/20260403']);
    for (const a of p.q('.search-results').querySelectorAll('a')) {
      assert.strictEqual(a.click().defaultPrevented, false, `${a.getAttribute('href')} is left to the router`);
    }
  });

  await test('a social filter counts what it leaves on the page, against the same total', async () => {
    const p = page('/app/search/?q=alpha');
    // Words typed and not searched yet don't keep it from what is on the page.
    p.place = { q: 'alpha rain' };
    await p.mount();
    const post = (i, item_kind) => ({
      path: `20260403/import.bluesky.a/14000${i}_0/social_transcript.md`, stream: 'import.bluesky.a',
      day: '20260403', text: `post ${i}`, entry_id: `s${i}`, idx: i, social_item: { item_kind },
    });
    p.searches()[0].answer(answer([{
      day: '20260403', total: 9, showing: 3, results: [post(0, 'post'), post(1, 'like'), post(2, 'repost')],
    }]));
    await settle();
    const i18n = p.window.JournalI18n;
    const count = (shown) => i18n.render('journal.window.search.count.results.shown.for.day', [
      ['match_quantity', i18n.cardinalQuantity(9)], ['shown_quantity', i18n.cardinalQuantity(shown)],
      ['shown_count', String(shown)], ['match_count', '9'],
    ]);
    const more = () => p.q('.search-day').querySelectorAll('a.search-link').at(-1).getAttribute('href');
    const wholeDay = more();
    for (const [filter, shown] of [['writing', 1], ['reactions', 2], ['all', 3]]) {
      p.q(`[data-social-filter=${filter}]`).click();
      assert.strictEqual(p.q('.search-day').querySelector('p.search-meta').textContent, count(shown), filter);
      assert.strictEqual(new URLSearchParams(more().split('?')[1]).get('show'), filter === 'all' ? null : filter);
    }
    assert.strictEqual(more(), wholeDay);
    assert.ok(p.q('.search-status').querySelector('[data-search-changed]'));
    assert.strictEqual(p.searches().length, 1);
  });

  await test('a social filter keeps a day that holds more than was sent, and says when nothing is left', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    const like = (day, i) => ({
      path: `${day}/import.bluesky.a/14000${i}_0/social_transcript.md`, stream: 'import.bluesky.a',
      day, text: `post ${i}`, entry_id: `${day}${i}`, idx: i, social_item: { item_kind: 'like' },
    });
    p.searches()[0].answer(answer([
      { day: '20260404', total: 9, showing: 2, results: [like('20260404', 0), like('20260404', 1)] },
      { day: '20260403', total: 1, showing: 1, results: [like('20260403', 0)] },
    ]));
    await settle();
    const days = () => p.q('.search-results').querySelectorAll('.search-day');
    const nothing = p.window.JournalI18n.render('journal.window.items.empty.filter');
    assert.strictEqual(days().length, 2);
    p.q('[data-social-filter=writing]').click();
    assert.strictEqual(days().length, 1);
    assert.strictEqual(days()[0].querySelectorAll('.search-result').length, 0);
    assert.strictEqual(days()[0].querySelectorAll('.search-meta').length, 0);
    const link = days()[0].querySelectorAll('a.search-link').at(-1).getAttribute('href');
    assert.match(link, /from=2026-04-04&to=2026-04-04/);
    assert.match(link, /show=writing/);
    assert.ok(!p.q('.search-results').textContent.includes(nothing));

    // The day it opens keeps the choice, and here has none of that kind.
    const all = page(`/app/search/${link.slice(link.indexOf('?'))}`);
    await all.mount();
    all.searches()[0].answer(answer([
      { day: '20260404', total: 2, showing: 2, results: [like('20260404', 0), like('20260404', 1)] },
    ]));
    await settle();
    assert.strictEqual(all.q('[data-social-filter=writing]').getAttribute('aria-pressed'), 'true');
    assert.strictEqual(all.q('.search-results').querySelectorAll('.search-day').length, 0);
    assert.ok(all.q('.search-results').textContent.includes(nothing));
  });

  await test('a note opens the person it is about, and an experience its own place', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    p.searches()[0].answer(answer([{ day: '20260403', total: 2, showing: 2, results: [
      { path: 'facets/work/entities/old_name/observations.jsonl', day: '20260403', text: 'likes tea', agent_label: 'note', agent: 'observation', entity: { id: 'ada/1', name: 'Ada Reyes' } },
      { path: 'facets/work/experiences/20260403.jsonl', day: '20260403', text: 'kiln', agent: 'experience', experience: { id: 'exp 1', facet: 'wo/rk', day: '20260402' } },
    ] }]));
    await settle();
    const hrefs = p.q('.search-results').querySelectorAll('a.search-link').map((a) => a.getAttribute('href'));
    assert.deepStrictEqual(hrefs, ['/app/entities/#ada%2F1', '/app/experiences/20260402#wo%2Frk/exp%201']);
    assert.ok(p.q('.search-result').querySelector('.search-meta').textContent.includes('Ada Reyes'));
  });

  await test('an entry about someone sets out its name, and a day\'s note opens them', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    const lines = ['Ada Reyes (person)', 'Paints with <strong>alpha</strong> &amp; blue'];
    p.searches()[0].answer(answer([{ day: '20260403', total: 2, showing: 2, results: [
      { path: 'facets/work/entities/20260403.jsonl', day: '20260403', text: 'one line', lines, agent_label: 'note', agent: 'entity:detected', entity: { id: 'ada/1', name: 'Ada Reyes' } },
      { path: 'facets/work/entities/20260403.jsonl', day: '20260403', text: 'one line', lines: ['Sam Ito (person)'], agent_label: 'note', agent: 'entity:detected' },
    ] }]));
    await settle();
    const [ada, sam] = p.q('.search-results').querySelectorAll('.search-result');
    assert.deepStrictEqual(ada.querySelector('.search-excerpt').querySelectorAll('p').map((line) => line.textContent), ['Ada Reyes (person)', 'Paints with alpha & blue']);
    assert.strictEqual(ada.querySelector('mark').textContent, 'alpha');
    assert.ok(!ada.querySelector('.search-meta').textContent.includes('Ada Reyes'), 'the name is said once');
    assert.strictEqual(ada.querySelector('a.search-link').getAttribute('href'), '/app/entities/#ada%2F1');
    assert.strictEqual(sam.querySelector('a.search-link'), null);
  });

  await test('an entry read in flight across a move, or a new search, draws nothing', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    const button = () => p.q('.search-results').querySelector('button');
    p.doc.dispatch(button(), { type: 'click', button: 0 });
    const entry = p.calls.find((c) => c.url.startsWith('/app/search/api/entry?'));
    assert.ok(entry, 'the entry read');
    assert.strictEqual(p.view.ctx.held().reads, 2, 'both are the mount\'s');
    const content = p.q('.search-results').querySelector('.search-source');
    assert.strictEqual(content.textContent, 'loading entry…');
    p.q('[name=q]').value = 'beta';
    p.submit();
    await settle();
    p.searches()[1].answer(BETA);
    await settle();
    entry.answer({ content: 'LATE', reindexed_since_search: false });
    await settle();
    assert.ok(!p.main.textContent.includes('LATE'), 'a new search keeps the old entry out');

    const q = page('/app/search/?q=alpha');
    await q.mount();
    q.searches()[0].answer(ALPHA);
    await settle();
    q.doc.dispatch(q.q('.search-results').querySelector('button'), { type: 'click', button: 0 });
    const read = q.calls.find((c) => c.url.startsWith('/app/search/api/entry?'));
    const pre = q.q('.search-results').querySelector('.search-source');
    q.leave('/app/memories/20260403');
    q.replaceView();
    assert.strictEqual(read.aborted, true, 'aborted with the view');
    read.answer({ content: 'LATE' });
    await settle();
    assert.strictEqual(pre.textContent, 'loading entry…', 'nothing drawn after the move');
  });

  await test('an entry read opens, closes and reads once', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    const button = p.q('.search-results').querySelector('button');
    p.doc.dispatch(button, { type: 'click', button: 0 });
    p.calls.find((c) => c.url.startsWith('/app/search/api/entry?')).answer({ content: 'THE ENTRY', reindexed_since_search: false });
    await settle();
    const pre = p.q('.search-results').querySelector('.search-source');
    assert.ok(pre.textContent.includes('THE ENTRY'));
    p.doc.dispatch(button, { type: 'click', button: 0 });
    assert.strictEqual(pre.hidden, true);
    p.doc.dispatch(button, { type: 'click', button: 0 });
    assert.strictEqual(p.calls.filter((c) => c.url.startsWith('/app/search/api/entry?')).length, 1);
  });

  await test('markdown entries render sanitized HTML via AppServices.renderMarkdown while plain JSON stays preformatted', async () => {
    const p = page('/app/search/?q=alpha');
    p.window.AppServices = {
      renderMarkdown(raw) {
        return raw.replace(/^##\s+(.+)$/gm, '<h2>$1</h2>');
      },
    };
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    const button = p.q('.search-results').querySelector('button');
    p.doc.dispatch(button, { type: 'click', button: 0 });
    p.calls.find((c) => c.url.startsWith('/app/search/api/entry?')).answer({
      content: '## Topics\n- item one',
      reindexed_since_search: false,
    });
    await settle();
    const md = p.q('.search-results').querySelector('.search-source-markdown');
    assert.ok(md, 'markdown entry renders into .search-source-markdown');
    assert.ok(md.innerHTML.includes('<h2>Topics</h2>'), 'markdown heading rendered');
  });

  await test('a time in an opened day of places reads on the page clock', async () => {
    const opened = async (path, content) => {
      const p = page('/app/search/?q=alpha');
      await p.mount();
      const found = day('20260403', 1);
      found.results[0].path = path;
      p.searches()[0].answer(answer([found]));
      await settle();
      p.doc.dispatch(p.q('.search-results').querySelector('button'), { type: 'click', button: 0 });
      p.calls.find((c) => c.url.startsWith('/app/search/api/entry?')).answer({ content, reindexed_since_search: false });
      await settle();
      return [p.q('.search-results').querySelector('.search-source').textContent, p.window.JournalFormat.segmentTimeOfDay('214600')];
    };
    const [said, time] = await opened('chronicle/20260403/location.md', 'arrived 21\u000146 at 21:15');
    assert.ok(said.includes(`arrived ${time} at 21:15`), said);
    // Elsewhere the same character was in what is stored, and marks no time.
    const [kept] = await opened('20260403/ja1r/090000_300/audio.jsonl', '9=21\u000146=A');
    assert.ok(kept.includes('9=21\u000146=A'), kept);
  });

  await test('try again reads again and puts focus on the first heading', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    p.searches()[0].fail(Object.assign(new Error('boom'), { reasonCode: 'index_locked' }));
    await settle();
    assert.deepStrictEqual(p.ready, ['error']);
    const retry = p.q('.search-status').querySelector('button');
    retry.focus();
    p.doc.dispatch(retry, { type: 'click', button: 0 });
    assert.strictEqual(p.doc.activeElement, p.main);
    await settle();
    p.searches()[1].answer(ALPHA);
    await settle();
    assert.strictEqual(p.doc.activeElement, p.q('.search-results').querySelector('h2'));
  });

  await test('typing while a search runs stops it', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    p.type('q', 'alph');
    assert.strictEqual(p.searches()[0].aborted, true);
    await settle();
    assert.strictEqual(p.root().hasAttribute('aria-busy'), false);
    assert.notStrictEqual(p.q('.search-status').textContent, 'searching your journal…', 'and no longer says it is searching');
    assert.strictEqual(p.clock.live(), 0);
  });

  await test('a mount that throws part-way takes back what it added', async () => {
    const p = page('/app/search/?q=alpha');
    p.q('#search-date-options').remove();
    const doc = p.doc.listenerCount();
    const win = p.window.listenerCount();
    await assert.rejects(p.window.SolViews.mount('search', {}));
    assert.strictEqual(p.doc.listenerCount(), doc, 'no document listener left');
    assert.strictEqual(p.window.listenerCount(), win, 'no window listener left');
    assert.strictEqual(p.window.SolViews.current(), null);
  });

  await test('on a touch screen a submit lets go of the field, so the keyboard closes', async () => {
    const p = page('/app/search/?q=alpha', { coarse: true });
    await p.mount();
    p.q('[name=q]').focus();
    p.q('[name=q]').value = 'beta';
    p.submit();
    await settle();
    assert.strictEqual(p.doc.activeElement, p.main, 'focus waits on <main>');
    p.searches()[1].answer(BETA);
    await settle();
    assert.strictEqual(p.doc.activeElement, p.main, 'and stays there; the status says what was found');
  });

  await test('held answers outlive the view: back from another view draws at once, a forward arrival reads', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    // A result's transcripts day, as the router moves: its entry, then the swap.
    p.leave('/app/memories/20260403');
    p.replaceView();
    const main = p.main;
    // Back: the router's pop, and search mounted again into fresh markup.
    p.window.history.back();
    await settle();
    main.replaceChildren();
    parseInto(p.doc, main, env.searchHtml.replace(/<script[\s\S]*?<\/script>/g, '').replace(/<style>[\s\S]*?<\/style>/, ''));
    await p.mount();
    assert.strictEqual(p.searches().length, 1, 'no read on back');
    assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 2, 'the held answer is drawn');
    assert.deepStrictEqual(p.ready.slice(-1), ['content'], 'ready at once, so the router can restore the scroll');
    // A forward arrival at the same address is a new entry: it reads.
    p.leave('/app/home/');
    p.replaceView();
    p.leave('/app/search/?q=alpha');
    main.replaceChildren();
    parseInto(p.doc, main, env.searchHtml.replace(/<script[\s\S]*?<\/script>/g, '').replace(/<style>[\s\S]*?<\/style>/, ''));
    await p.mount();
    assert.strictEqual(p.searches().length, 2, 'a forward arrival reads');
  });

  await test('coming back opens the search as it was left, words not searched yet and open entries too', async () => {
    const ids = (d) => Object.assign({}, d, { results: d.results.map((hit) => Object.assign({ id: `${hit.path}:${hit.idx}` }, hit)) });
    const found = answer([ids(day('20260403', 2, 9)), ids(day('20260402', 1))]);
    const p = page('/app/search/?q=alpha');
    await p.mount();
    p.searches()[0].answer(found);
    await settle();
    const buttons = () => p.q('.search-results').querySelectorAll('[data-place-part="entry"]');
    p.doc.dispatch(buttons()[1], { type: 'click', button: 0 });
    const changed = () => p.q('.search-status').querySelector('[data-search-changed]');
    assert.ok(!changed(), 'the words in the box are the ones that were searched');
    p.type('q', 'alpha and beta');
    p.type('from', '2026-04-01');
    // What the shell does with it: a copy through JSON.
    p.place = JSON.parse(JSON.stringify(p.kept.save().state));

    p.leave('/app/home/');
    p.replaceView();
    p.leave('/app/search/?q=alpha');
    p.main.replaceChildren();
    parseInto(p.doc, p.main, env.searchHtml.replace(/<script[\s\S]*?<\/script>/g, '').replace(/<style>[\s\S]*?<\/style>/, ''));
    await p.mount();
    // Left again before its answer came, it still knows what was open.
    assert.deepStrictEqual(JSON.parse(JSON.stringify(p.kept.save().state)), p.place);
    assert.strictEqual(p.searches().length, 2, 'read again, never drawn from what was kept');
    p.searches()[1].answer(found);
    await settle();
    assert.strictEqual(p.q('[name=q]').value, 'alpha and beta');
    assert.strictEqual(p.q('[name=from]').value, '2026-04-01');
    assert.strictEqual(p.location.search, '?q=alpha', 'nothing typed is in the address');
    // The results are for other words than the box has, and the page names them.
    assert.ok(changed().textContent.includes('alpha') && !changed().textContent.includes('alpha and beta'));
    assert.strictEqual(p.searches().length, 2, 'and what was typed was not searched');
    assert.deepStrictEqual(buttons().map((button) => button.getAttribute('aria-expanded')), ['false', 'true', 'false']);
    // Indexed again meanwhile, the same place in a file is another passage.
    p.place = JSON.parse(JSON.stringify(p.kept.save().state));
    p.place.social = 'reactions';
    p.leave('/app/home/');
    p.replaceView();
    p.leave('/app/search/?q=alpha');
    p.main.replaceChildren();
    parseInto(p.doc, p.main, env.searchHtml.replace(/<script[\s\S]*?<\/script>/g, '').replace(/<style>[\s\S]*?<\/style>/, ''));
    await p.mount();
    const again = JSON.parse(JSON.stringify(found));
    again.days.forEach((d) => d.results.forEach((hit) => { hit.entry_id = `${hit.entry_id} read again`; }));
    p.searches()[2].answer(again);
    await settle();
    assert.deepStrictEqual(buttons().map((button) => button.getAttribute('aria-expanded')), ['false', 'false', 'false'], 'every result is there, and none is open');
    // A new search starts clean.
    assert.ok(changed());
    p.submit();
    await settle();
    p.searches()[3].answer(found);
    await settle();
    assert.ok(p.location.search.includes('q=alpha+and+beta') && p.searches()[3].url.includes('q=alpha+and+beta'), p.location.search);
    assert.ok(!changed(), 'the results are for the words in the box again');
    assert.deepStrictEqual(buttons().map((button) => button.getAttribute('aria-expanded')), ['false', 'false', 'false']);
  });

  await test('results under other words than were searched say so until the fields are as they were', async () => {
    const tick = (p, on) => { const box = p.q('[name=transactions]'); box.checked = on; p.doc.dispatch(box, { type: 'change' }); };
    const cases = [
      ['words', '?q=alpha', { q: 'alphabet' }, (p) => p.type('q', 'alphabe'), (p) => p.type('q', 'alpha')],
      ['a date only', '?q=alpha', { q: 'alpha', from: '2026-04-01' }, (p) => p.type('from', '2026-04-02'), (p) => p.type('from', '')],
      ['the box only', '?q=alpha', { q: 'alpha', transactions: true }, (p) => p.type('to', '2026-04-02'), (p) => { p.type('to', ''); tick(p, false); }],
      ['a search with no words', '?transactions=true', { q: 'rent', transactions: true }, (p) => tick(p, false), (p) => { p.type('q', ''); tick(p, true); }],
    ];
    for (const [what, search, place, edit, undo] of cases) {
      const p = page(`/app/search/${search}`);
      p.place = place;
      await p.mount();
      p.searches()[0].answer(ALPHA);
      await settle();
      const note = () => p.q('.search-status').querySelector('[data-search-changed]');
      const said = note();
      assert.ok(said, what);
      assert.strictEqual(said.textContent.includes('alpha'), search.includes('alpha'), what);
      edit(p);
      assert.strictEqual(note(), said, `${what}: still changed, and not said again`);
      undo(p);
      assert.strictEqual(note(), null, `${what}: as it was searched`);
      assert.ok(p.q('.search-status').textContent, `${what}: the count stays`);
      edit(p);
      assert.strictEqual(note(), null, `${what}: typing says nothing`);
      assert.strictEqual(p.searches().length, 1, `${what}: and searches nothing`);
    }
  });

  await test('on a first load the answer is held under the id the router gives the entry after the mount', async () => {
    const p = page('/app/search/?q=alpha');
    p.entries[0].state = null;
    await p.mount();
    p.entries[0].state = { solRoute: { id: 'started', owner: 'router' } };
    p.searches()[0].answer(ALPHA);
    await settle();
    p.window.scrollY = 500;
    p.q('[name=q]').value = 'beta';
    p.submit();
    await settle();
    p.searches()[1].answer(BETA);
    await settle();
    p.window.history.back();
    await settle();
    assert.strictEqual(p.searches().length, 2, 'the first answer was held');
    assert.strictEqual(p.window.scrollY, 500, 'and the first entry\'s scroll');
  });

  await test('a newer journal build under the page leaves search\'s own moves in the page', async () => {
    const p = page('/app/search/?q=alpha&from=&to=');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    p.window.appEvents.buildChanged = () => true;
    p.q('[name=q]').value = 'beta';
    p.submit();
    await settle();
    p.searches()[1].answer(BETA);
    await settle();
    p.window.history.back();
    await settle();
    assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 2);
    assert.deepStrictEqual(p.doc.loads, []);
  });

  await test('a mount placed after the address moved to another view still takes search\'s own links', async () => {
    const p = page('/app/search/');
    p.location.set('/app/home/');
    await p.mount();
    assert.strictEqual(p.searches().length, 0);
    p.location.set('/app/search/');
    parseInto(p.doc, p.doc.body, '<a id="own" href="/app/search/?q=alpha&from=&to=&offset=20">older</a>');
    const event = p.q('#own').click();
    assert.strictEqual(event.defaultPrevented, true, 'search takes its own link, not the browser');
    await settle();
    assert.strictEqual(p.searches().length, 1);
  });

  await test('a pop to another view\'s address is left to the router', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    await settle();
    p.leave('/app/memories/20260403');
    p.window.history.back();
    await settle();
    p.window.history.forward();
    await settle();
    assert.strictEqual(p.searches().length, 1, 'search reads nothing for another view\'s entry');
  });

  await test('absent index status shows calm build banner, posts update, polls until ready, and reruns queued query', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    const statusCall = p.calls.find((c) => c.url === '/app/search/api/status');
    assert.ok(statusCall, 'queries /app/search/api/status non-blockingly on mount');
    statusCall.answer({ state: 'absent', pending_changes: 166, indexed: 0, discovered: 166, retained: 0, retained_prune_guarded: false, edges_failed: false });
    p.searches()[0].fail(Object.assign(new Error('absent'), { reasonCode: 'index_absent' }));
    await settle();

    const banner = p.q('.search-index-banner');
    assert.strictEqual(banner.hidden, false);
    assert.strictEqual(banner.dataset.state, 'absent');
    assert.strictEqual(p.q('.search-status').textContent, '', 'absent status clears searching indicator immediately instead of waiting on 503 retries');
    assert.strictEqual(p.q('.search-status').classList.contains('search-error'), false, 'index_absent does not render red looping error');
    assert.strictEqual(p.q('.search-status').querySelector('button'), null, 'index_absent has no looping try again button');
    assert.ok(banner.textContent.includes('166'));

    const buildBtn = banner.querySelector('button[data-action="build-index"]');
    assert.ok(buildBtn, 'absent banner offers build search index button');
    p.doc.dispatch(buildBtn, { type: 'click', button: 0 });
    await settle();
    assert.strictEqual(banner.dataset.state, 'rebuilding', 'flips calmly to rebuilding immediately');
    const updateCall = p.calls.find((c) => c.url === '/app/health/api/search/update');
    assert.ok(updateCall && updateCall.opts.method === 'POST', 'calls POST /app/health/api/search/update');
    updateCall.answer({ status: 'queued' });
    await settle();

    // Poll reports progress, then ready -> banner hides and queued query re-runs.
    const statusCalls1 = p.calls.filter((c) => c.url === '/app/search/api/status');
    statusCalls1.at(-1).answer({ state: 'rebuilding', pending_changes: 80, indexed: 86, discovered: 166, retained: 0, retained_prune_guarded: false, edges_failed: false });
    await settle();
    assert.ok(banner.textContent.includes('86') && banner.textContent.includes('166'));

    p.clock.advance(3000);
    await settle();
    const statusCalls2 = p.calls.filter((c) => c.url === '/app/search/api/status');
    statusCalls2.at(-1).answer({ state: 'ready', pending_changes: 0, indexed: 166, discovered: 166, retained: 0, retained_prune_guarded: false, edges_failed: false });
    await settle();
    assert.strictEqual(banner.hidden, true, 'banner clears once ready');
    assert.strictEqual(p.searches().length, 2, 're-runs queued query once index becomes ready');
    p.searches()[1].answer(ALPHA);
    await settle();
    assert.strictEqual(p.q('.search-results').querySelectorAll('section').length, 2);
  });

  await test('behind status (with and without pending_changes) shows quiet update banner and rebuilding stops polling on dispose', async () => {
    const p = page('/app/search/');
    const timersBefore = p.clock.live();
    await p.mount();
    const statusCall = p.calls.find((c) => c.url === '/app/search/api/status');
    statusCall.answer({ state: 'behind', pending_changes: 3, indexed: 100, discovered: 103, retained: 0, retained_prune_guarded: false, edges_failed: false });
    await settle();
    const banner = p.q('.search-index-banner');
    assert.strictEqual(banner.hidden, false);
    assert.strictEqual(banner.dataset.state, 'behind');
    assert.ok(banner.textContent.includes('3'));
    const updateBtn = banner.querySelector('button[data-action="update-index"]');
    assert.ok(updateBtn);
    p.doc.dispatch(updateBtn, { type: 'click', button: 0 });
    await settle();
    const updateCall = p.calls.find((c) => c.url === '/app/health/api/search/update');
    assert.ok(updateCall && updateCall.opts.method === 'POST');
    updateCall.answer({ status: 'queued' });
    await settle();

    // Behind with pending_changes === 0 (e.g. retained rows) still shows quiet behind banner.
    p.calls.filter((c) => c.url === '/app/search/api/status').at(-1).answer({
      state: 'behind', pending_changes: 0, indexed: 100, discovered: 100, retained: 5, retained_prune_guarded: false, edges_failed: false,
    });
    await settle();
    assert.strictEqual(banner.hidden, false);
    assert.strictEqual(banner.dataset.state, 'behind');

    // Dispose clears any active poll timer and in-flight status read.
    p.leave();
    p.replaceView();
    assert.strictEqual(p.clock.live(), timersBefore);
    const after = p.view.ctx.held();
    assert.strictEqual(after.timeouts + after.intervals + after.reads + after.listeners, 0);
  });

  await test('failing status and index_unreadable show calm status link without looping retry', async () => {
    const p = page('/app/search/?q=alpha');
    await p.mount();
    p.calls.find((c) => c.url === '/app/search/api/status').answer({
      state: 'failing', pending_changes: 0, indexed: 10, discovered: 10, retained: 0, retained_prune_guarded: false, edges_failed: false,
    });
    await settle();
    const banner = p.q('.search-index-banner');
    assert.strictEqual(banner.hidden, false);
    assert.strictEqual(banner.dataset.state, 'failing');
    assert.ok(banner.querySelector('a[href="/app/health/#integrity"]'), 'failing banner links to /app/health/#integrity');

    p.searches()[0].fail(Object.assign(new Error('corrupt'), { reasonCode: 'index_unreadable' }));
    await settle();
    assert.strictEqual(banner.dataset.state, 'unreadable');
    assert.ok(banner.querySelector('a[href="/app/health/#integrity"]'), 'unreadable banner links to /app/health/#integrity');
    assert.strictEqual(p.q('.search-status').querySelector('button'), null, 'no looping retry on unreadable index');
  });

  await test('absent status clears searching indicator immediately even while initial search is stuck in 503 retry', async () => {
    const p = page('/app/search/?q=backup');
    await p.mount();
    assert.strictEqual(p.q('.search-status').textContent, 'searching your journal…');
    p.calls.find((c) => c.url === '/app/search/api/status').answer({
      state: 'absent', pending_changes: 166, indexed: 0, discovered: 166, retained: 0, retained_prune_guarded: false, edges_failed: false,
    });
    await settle();
    assert.strictEqual(p.searches()[0].aborted, true, 'aborts in-flight search once status confirms index absent');
    assert.strictEqual(p.q('.search-status').textContent, '', 'does not leave searching indicator under absent banner');
    assert.strictEqual(p.q('.search-app').getAttribute('aria-busy'), null);

    // Submitting a new query while absent queues it without firing a doomed 503 request.
    p.q('input[name="q"]').value = 'receipt';
    p.doc.dispatch(p.q('form'), { type: 'submit' });
    await settle();
    assert.strictEqual(p.searches().length, 1, 'does not fire another doomed search while index is absent');
    assert.strictEqual(p.q('.search-status').textContent, '');
  });

  // ----- What an index update's answer, or a rerun's, leaves on the page -----
  const banner = (p) => p.q('.search-index-banner');
  const action = (p) => banner(p).querySelector('button');
  const updates = (p) => p.calls.filter((c) => c.url === '/app/health/api/search/update');
  const statuses = (p) => p.calls.filter((c) => c.url === '/app/search/api/status');
  const press = async (p, button) => {
    p.doc.dispatch(button, { type: 'click', button: 0 });
    await settle();
  };
  const behind = { state: 'behind', pending_changes: 2 };
  const failure = (more) => Object.assign(new Error('synthetic'), more);
  const sections = (p) => p.q('.search-results').querySelectorAll('section').length;
  async function searched(state = behind) {
    const p = page('/app/search/?q=alpha&from=&to=');
    await p.mount();
    p.searches()[0].answer(ALPHA);
    statuses(p).at(-1).answer(state);
    await settle();
    return p;
  }
  async function updating() {
    const p = await searched();
    await press(p, action(p));
    assert.strictEqual(updates(p).length, 1);
    return p;
  }

  await test('an index update answered with an error, or not at all, says what the index shows, and is sent once', async () => {
    for (const lost of [{ outcome: 'unknown' }, { outcome: 'unknown', status: 500, reasonCode: 'search_queue_failed' }]) {
      const made = await updating();
      updates(made)[0].fail(failure(lost));
      await settle();
      statuses(made).at(-1).answer({ state: 'rebuilding', indexed: 1, discovered: 3 });
      await settle();
      statuses(made).at(-1).answer({ state: 'rebuilding', indexed: 1, discovered: 3 });
      await settle();
      assert.strictEqual(banner(made).dataset.state, 'rebuilding');
      assert.ok(!banner(made).textContent.includes(made.window.SolWrites.unsettledText('unconfirmed')));

      const unknown = await updating();
      updates(unknown)[0].fail(failure(lost));
      await settle();
      statuses(unknown).at(-1).answer(behind);
      await settle();
      assert.ok(banner(unknown).textContent.includes(unknown.window.SolWrites.unsettledText('unconfirmed')));
      assert.strictEqual(action(unknown).disabled, false);
      // Pressed again, it asks the index first and then the owner.
      await press(unknown, action(unknown));
      statuses(unknown).at(-1).answer(behind);
      await settle();
      assert.strictEqual(unknown.questions.length, 1);
      assert.strictEqual(updates(unknown).length, 1);
      assert.strictEqual(sections(unknown), 2);
    }
  });

  await test('an index update is pressed once, and its answer leaves a newer search and the words typed alone', async () => {
    const p = await updating();
    await press(p, action(p));
    assert.strictEqual(updates(p).length, 1);
    p.q('[name=q]').value = 'beta';
    p.submit();
    await settle();
    p.searches().at(-1).answer(BETA);
    await settle();
    p.type('q', 'beta and more');
    updates(p)[0].answer({ status: 'queued' });
    await settle();
    statuses(p).at(-1).answer({ state: 'ready', pending_changes: 0 });
    await settle();
    assert.ok(p.searches().at(-1).url.includes('q=beta&'), 'what is searched again is what is on the page');
    p.searches().at(-1).answer(BETA);
    await settle();
    assert.strictEqual(sections(p), 1);
    assert.strictEqual(p.q('[name=q]').value, 'beta and more');

    const gone = await updating();
    gone.leave();
    gone.replaceView();
    const calls = gone.calls.length;
    updates(gone)[0].answer({ status: 'queued' });
    await settle();
    assert.strictEqual(gone.calls.length, calls, 'nothing is read for the view that was left');
    assert.strictEqual(gone.main.textContent, 'home');
  });

  await test('a lock while an index update waits leaves its button usable, whatever the journal answered behind it', async () => {
    for (const answered of [false, true]) {
      const p = await updating();
      p.window.SolWrites.lock();
      if (answered) updates(p)[0].answer({ status: 'queued' });
      await settle();
      p.window.fire({ type: 'sol-dashboard-unlocked' });
      await settle();
      assert.strictEqual(action(p).disabled, false);
      assert.ok(banner(p).textContent.includes(p.window.SolWrites.unsettledText('unconfirmed')));
    }
  });

  // The results are read again once the index is ready.
  async function rerun() {
    const p = await updating();
    const link = p.q('.search-results').querySelector('a');
    link.focus();
    updates(p)[0].answer({ status: 'queued' });
    await settle();
    statuses(p).at(-1).answer({ state: 'ready', pending_changes: 0 });
    await settle();
    assert.strictEqual(p.searches().length, 2);
    return { p, link };
  }

  await test('a search read again takes focus out of the results only when it replaces them', async () => {
    const none = await rerun();
    assert.ok(none.p.doc.activeElement === none.link, 'the results are still there');
    none.p.searches()[1].fail(failure({ outcome: 'transient' }));
    await settle();
    assert.ok(none.p.doc.activeElement === none.link);

    const next = await rerun();
    next.p.searches()[1].answer(BETA);
    await settle();
    assert.ok(next.p.doc.activeElement === next.p.q('.search-results').querySelector('h2'));
  });

  await test('a search read again that the journal turns down says why, and does not pass for the last answer', async () => {
    const { p } = await rerun();
    // The journal gives these with a status that a lost connection has too.
    p.searches()[1].fail(failure({ outcome: 'transient', status: 503, reasonCode: 'index_locked' }));
    await settle();
    assert.strictEqual(sections(p), 2, 'the results stay under it');
    assert.ok(p.q('.search-status').classList.contains('search-error'));
    assert.strictEqual(p.root().hasAttribute('aria-busy'), false);
    // Tried again with no answer, the line and the focus are as they were.
    const retry = p.q('.search-status').querySelector('button');
    retry.focus();
    await press(p, retry);
    assert.ok(p.doc.activeElement === p.main);
    p.searches()[2].fail(failure({ outcome: 'transient' }));
    await settle();
    assert.ok(p.q('.search-status').classList.contains('search-error'));
    assert.ok(p.doc.activeElement === retry);

    for (const [reasonCode, state] of [['index_absent', 'absent'], ['index_unreadable', 'unreadable']]) {
      const away = await rerun();
      away.p.searches()[1].fail(failure({ outcome: 'transient', status: 503, reasonCode }));
      await settle();
      assert.strictEqual(sections(away.p), 0, reasonCode);
      assert.strictEqual(banner(away.p).dataset.state, state);
    }
  });
};
