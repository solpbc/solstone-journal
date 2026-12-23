// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

'use strict';

// One source's page inside the shell's own api.js, store.js, continuity.js,
// views.js and writes.js, on a simulated clock, over a journal that a case
// writes as `handler(url, method, body)`. `mode` is what becomes of the reply to
// the next changes: the handler has still made them, except in 'never', 'late',
// 'denied', and an answer of the case's own with `refuse`. 'hold' keeps the
// reply until the case lets it go, and 'slow' the change as well. With `list` the page
// is opened by the list's script, at `path`; without a `script` it is the list.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

async function flush() {
  for (let i = 0; i < 30; i += 1) await new Promise((resolve) => setImmediate(resolve));
}

function makeClock() {
  let now = 0;
  let sequence = 0;
  const timers = new Map();
  const add = (fn, ms, repeat) => {
    sequence += 1;
    const delay = Math.max(0, Number(ms) || 0);
    timers.set(sequence, { at: now + delay, fn, every: repeat ? Math.max(1, delay) : 0 });
    return sequence;
  };
  return {
    now: () => now,
    setTimeout: (fn, ms, ...args) => add(() => fn(...args), ms, false),
    setInterval: (fn, ms, ...args) => add(() => fn(...args), ms, true),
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
        timer.fn();
      }
      now = end;
      await flush();
    },
  };
}

class Target {
  constructor() { this.listeners = new Map(); }
  addEventListener(type, fn) {
    const list = this.listeners.get(type) || [];
    if (!list.includes(fn)) list.push(fn);
    this.listeners.set(type, list);
  }
  removeEventListener(type, fn) {
    this.listeners.set(type, (this.listeners.get(type) || []).filter((one) => one !== fn));
  }
  fire(event) {
    for (const fn of [...(this.listeners.get(event.type) || [])]) fn.call(this, event);
  }
  dispatchEvent(event) { this.fire(event); return true; }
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
    if (m[3] && !el.className.split(/\s+/).includes(m[3])) return false;
    if (m[4]) {
      if (!el.hasAttribute(m[4])) return false;
      if (m[5] !== undefined && el.getAttribute(m[4]) !== m[5]) return false;
    }
  }
  return any;
}

class Element extends Target {
  constructor(doc, tagName) {
    super();
    this.ownerDocument = doc;
    this.nodeType = 1;
    this.tagName = String(tagName).toUpperCase();
    this.attrs = new Map();
    this.childNodes = [];
    this.parentNode = null;
    this.style = {};
    this.value = '';
    this.checked = false;
    this.disabled = false;
    this.hidden = false;
    this.open = false;
  }
  get children() { return this.childNodes.filter((node) => node.nodeType === 1); }
  get className() { return this.getAttribute('class') || ''; }
  set className(value) { this.setAttribute('class', value); }
  get id() { return this.getAttribute('id') || ''; }
  set id(value) { this.setAttribute('id', value); }
  setAttribute(name, value) { this.attrs.set(name, String(value)); if (name === 'open') this.open = true; }
  getAttribute(name) { return this.attrs.has(name) ? this.attrs.get(name) : null; }
  hasAttribute(name) { return this.attrs.has(name); }
  removeAttribute(name) { this.attrs.delete(name); if (name === 'open') this.open = false; }
  get textContent() { return this.childNodes.map((node) => node.textContent).join(''); }
  set textContent(value) {
    [...this.childNodes].forEach((node) => this.removeChild(node));
    if (String(value ?? '')) this.appendChild(new TextNode(value));
  }
  appendChild(node) {
    if (node.parentNode) node.parentNode.removeChild(node);
    node.parentNode = this;
    this.childNodes.push(node);
    return node;
  }
  removeChild(node) {
    const at = this.childNodes.indexOf(node);
    if (at >= 0) this.childNodes.splice(at, 1);
    node.parentNode = null;
    const doc = this.ownerDocument;
    if (node.nodeType === 1 && node.contains(doc.activeElement)) doc.activeElement = doc.body;
    return node;
  }
  remove() { if (this.parentNode) this.parentNode.removeChild(this); }
  replaceChildren(...nodes) {
    [...this.childNodes].forEach((node) => this.removeChild(node));
    nodes.forEach((node) => this.appendChild(node));
  }
  contains(node) {
    for (let at = node; at; at = at.parentNode) if (at === this) return true;
    return false;
  }
  querySelectorAll(selector) {
    const parts = selector.split(',').map((part) => part.trim());
    const found = [];
    const visit = (el) => el.children.forEach((child) => {
      if (parts.some((part) => simpleMatch(child, part))) found.push(child);
      visit(child);
    });
    visit(this);
    return found;
  }
  querySelector(selector) { return this.querySelectorAll(selector)[0] || null; }
  setSelectionRange(start, end) { this.selectionStart = start; this.selectionEnd = end; }
  reportValidity() { return true; }
  focus() { this.ownerDocument.activeElement = this; }
  click() {
    if (this.disabled) return;
    this.fire({ type: 'click', target: this, currentTarget: this, preventDefault() {} });
  }
}

const json = (status, body) => new Response(JSON.stringify(body === undefined ? {} : body), { status });
const lost = () => Promise.reject(new TypeError('Failed to fetch'));
const lostBody = () => new Response(new ReadableStream({
  start(controller) { controller.error(new TypeError('network error')); },
}), { status: 200 });

module.exports = function makeHarness(manifestDir, handler, detailName, script, opts = {}) {
  const clock = makeClock();
  const page = new URL((opts.origin || 'http://journal.test') + '/app/sources/' + (opts.path ?? detailName));
  const doc = new Target();
  doc.title = '';
  doc.hidden = false;
  doc.visibilityState = 'visible';
  doc.createElement = (tag) => new Element(doc, tag);
  doc.createTextNode = (text) => new TextNode(text);
  doc.documentElement = new Element(doc, 'html');
  doc.body = new Element(doc, 'body');
  doc.documentElement.appendChild(doc.body);
  doc.activeElement = doc.body;
  doc.getElementById = (id) => doc.documentElement.querySelector('#' + id);
  doc.querySelector = (selector) => doc.documentElement.querySelector(selector);
  doc.querySelectorAll = (selector) => doc.documentElement.querySelectorAll(selector);
  const root = doc.createElement('main');
  root.id = 'sources-root';
  doc.body.appendChild(root);

  const h = {
    doc, root, clock,
    mode: 'ok',
    // Requests in order, reads included; `sent` has only the changes, `made`
    // those the journal carried out.
    calls: [], sent: [], made: [],
    late: [], held: [],
    readFails: false,
    // How long a read takes, and how many were ever out at the same time.
    readTakes: 0, reading: 0, atOnce: 0,
    ready: [], opened: [], notices: [], questions: [], answers: [], errors: [],
  };
  let badgeRefreshes = 0;
  let linkLost = false;
  const isPoll = (body) => (opts.polls || []).includes(body?.action);
  const reads = () => h.calls.filter((call) => call.method === 'GET');

  async function fetchFrom(input, init = {}) {
    const url = String(input);
    const method = String(init.method || 'GET').toUpperCase();
    if (url.startsWith('/api/shell')) return json(200, {});
    const body = init.body ? JSON.parse(init.body) : null;
    const call = { url, method, body };
    const gone = init.signal && new Promise((resolve, reject) => {
      if (init.signal.aborted) reject(init.signal.reason);
      init.signal.addEventListener('abort', () => reject(init.signal.reason), { once: true });
    });
    h.calls.push(call);
    const make = async () => {
      const answer = await handler(url, method, body) || {};
      if ((answer.status || 200) < 400) h.made.push(call);
      return answer;
    };
    const answered = async () => {
      await null;
      if (linkLost) return lost();
      if (method === 'GET' || isPoll(body)) {
        const fails = typeof h.readFails === 'function' ? h.readFails(call) : h.readFails;
        if (typeof fails === 'number') return json(fails, {});
        if (fails) return lost();
        const answer = await handler(url, method, body) || {};
        if (h.readTakes) {
          h.atOnce = Math.max(h.atOnce, h.reading += 1);
          await new Promise((resolve) => clock.setTimeout(resolve, h.readTakes));
          h.reading -= 1;
        }
        return json(answer.status || 200, answer.body);
      }
      h.sent.push(call);
      const mode = h.mode;
      if (mode === 'never') return lost();
      if (mode === 'late') { h.late.push(make); return lost(); }
      if (mode === 'denied') return json(403, { error: 'access ended', reason_code: 'pl_revoked' });
      if (mode.refuse) return json(mode.status, mode.body);
      if (mode === 'slow') await new Promise((resolve) => h.held.push(resolve));
      const answer = await make();
      if (mode === 'hold') await new Promise((resolve) => h.held.push(resolve));
      if (mode === 'commit-500') return json(500, { error: 'went wrong' });
      if (mode === 'commit-lost-body') return lostBody();
      if (mode === 'commit-no-answer') return lost();
      if (typeof mode === 'object') return json(mode.status, mode.body);
      return json(answer.status || 200, answer.body);
    };
    return gone ? Promise.race([gone, answered()]) : answered();
  }

  const win = new Target();
  h.win = win;
  win.addEventListener('sol:refresh-shell-badges', () => { badgeRefreshes += 1; });
  win.document = doc;
  win.top = win;
  win.logError = (error, meta) => { h.errors.push(error); console.error('SOURCE_DOM_ERR', meta, error); };
  win.navigator = { userAgent: 'Mozilla/5.0', platform: 'Linux', maxTouchPoints: 0 };
  win.location = {
    href: page.href, pathname: page.pathname, hostname: page.hostname, host: page.host,
    origin: page.origin, protocol: page.protocol, search: page.search, hash: '', reload() {},
  };
  win.CustomEvent = function CustomEvent(type, init) { return { type, detail: init && init.detail }; };
  win.requestAnimationFrame = (fn) => fn();
  win.fetch = fetchFrom;
  const storage = new Map();
  win.sessionStorage = {
    getItem: (key) => storage.get(key) ?? null,
    setItem: (key, value) => storage.set(key, String(value)),
    removeItem: (key) => storage.delete(key),
  };
  const timers = {
    setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout,
    setInterval: clock.setInterval, clearInterval: clock.clearInterval,
  };
  Object.assign(win, timers);
  // The owner's answer to the question before a change is made again.
  win.SolQuestion = {
    ask(question) {
      h.questions.push(question);
      return h.answers.length ? Promise.resolve(h.answers.shift()) : new Promise(() => {});
    },
  };
  const linkFollowers = new Set();
  win.appEvents = {
    buildChanged: () => false,
    linkLost: () => linkLost,
    onLink(fn) { linkFollowers.add(fn); return () => linkFollowers.delete(fn); },
    verify: () => Promise.resolve(!linkLost),
    onConnectionState: () => () => {},
  };
  win.open = (url) => {
    const at = { href: url || 'about:blank' };
    const go = (next) => { at.href = String(next); h.opened.push(at.href); };
    if (url && url !== 'about:blank') h.opened.push(url);
    return {
      closed: false,
      close() { this.closed = true; },
      location: { get href() { return at.href; }, set href(next) { go(next); }, replace: go },
    };
  };
  Object.assign(win, opts.window || {});

  const FakeDate = class extends Date {
    constructor(...args) { super(...(args.length ? args : [FakeDate.now()])); }
    static now() { return Date.parse('2026-12-01T12:00:00Z') + clock.now(); }
  };
  const context = journalContext({
    ...timers,
    window: win, document: doc, location: win.location, navigator: win.navigator,
    CustomEvent: win.CustomEvent, Date: FakeDate, fetch: fetchFrom,
    console: { log() {}, info() {}, warn() {}, error: console.error },
    AbortController, AbortSignal, DOMException, Headers, Response, ReadableStream,
    TextDecoder, TextEncoder, URL, URLSearchParams,
  });
  const run = (file, source) => vm.runInContext(source ?? fs.readFileSync(path.join(manifestDir, 'assets', file), 'utf8'), context, { filename: file });
  // The browser's `globalThis` is the window; the page's scripts look there.
  run('globals', 'Object.defineProperty(globalThis, "globalThis", { value: window, configurable: true, writable: true });');
  for (const name of ['api.js', 'store.js', 'continuity.js', 'views.js', 'writes.js']) run('static/' + name);
  // The shell's own interval, without the rest of app.js.
  const app = fs.readFileSync(path.join(manifestDir, 'assets/static/app.js'), 'utf8');
  const interval = /\n {2}visibleInterval\(fn, ms,[\s\S]*?\n {2}\},\n/.exec(app)[0];
  run('static/app.js', `window.AppServices = {${interval}};`);
  win.AppServices.notifications = { show: (notice) => h.notices.push(notice) };
  (opts.scripts || []).forEach((name) => run('static/' + name));
  run('sources/selective_sync_frame.js');
  if (script) run('sources/' + script);

  if (opts.list) {
    // The list's own script opens the page, as it does in the browser.
    const register = win.SolViews.register;
    win.SolViews.register = (name, view) => { h.view = view; return register(name, view); };
    run('sources/sources.js');
  } else {
    const detail = win.SolSelectiveSync.getDetail(detailName);
    win.SolViews.register('sources', {
      mount(ctx) {
        h.ctx = ctx;
        return detail.mount(ctx, root, win.SolSelectiveSync);
      },
    });
  }
  h.mount = () => win.SolViews.mount('sources', { reportReady: (state) => h.ready.push(state) });
  h.mount();

  return Object.assign(h, {
    t: (key, args) => win.JournalI18n.render(key, args || []),
    unsettled: (state) => win.SolWrites.unsettledText(state),
    alerts: () => root.querySelectorAll('[role="alert"]').filter((el) => !el.hidden).map((el) => el.textContent).join('\n'),
    reads,
    badgeRefreshes: () => badgeRefreshes,
    settle: () => clock.advance(0),
    advance: clock.advance,
    setHidden(hidden) {
      doc.hidden = hidden;
      doc.visibilityState = hidden ? 'hidden' : 'visible';
      doc.fire({ type: 'visibilitychange' });
    },
    setLink(up) {
      linkLost = !up;
      Array.from(linkFollowers).forEach((fn) => fn(linkLost));
    },
    type(selector, value) {
      const input = root.querySelector(selector);
      input.value = value;
      input.fire({ type: 'input', target: input });
      return input;
    },
    dispose: () => win.SolViews.dispose(),
  });
};

// What every change on a source's page has to do when its reply is lost.
// `open()` answers with the page, ready for `press(h)`; `done(h)` is whether it
// shows the change made, and `unread(h)` whether it does so without a read.
// `after` lists the errors the journal can answer with although it made the
// change; `kept(h)` checks what the owner typed.
module.exports.lostReplies = async function lostReplies(test, changes) {
  for (const [name, change] of Object.entries(changes)) {
    const { open, press, done, unread = done, after = [], repeatable = false, kept = () => {} } = change;
    const said = (h, state) => h.root.textContent.includes(h.unsettled(state));
    const calm = (h) => h.alerts() === '' && !said(h, 'unconfirmed') && !said(h, 'not_sent');
    const locked = (h) => h.root.querySelectorAll('button, input, select')
      .filter((el) => el.disabled || el.hasAttribute('disabled') || el.getAttribute('aria-disabled') === 'true').length;

    for (const mode of ['commit-500', 'commit-lost-body', 'commit-no-answer', ...after]) {
      const what = typeof mode === 'string' ? mode : `made and then answered ${JSON.stringify(mode.body)}`;
      await test(`${name}, ${what}: shown as made, and sent once`, async () => {
        const h = await open();
        h.mode = mode;
        press(h);
        await h.settle();
        // An answer is looked up at once.
        if (mode === 'commit-500') assert.ok(done(h), 'the page shows it made at once');
        await h.advance(8000);
        assert.strictEqual(h.made.length, 1);
        assert.strictEqual(h.sent.length, 1);
        assert.ok(done(h), 'the page shows it made');
        assert.ok(calm(h), h.root.textContent);
        h.dispose();
      });
    }

    await test(`${name}, no answer: unconfirmed, sent once, ${repeatable ? 'and sent again at once when pressed' : 'and sent again only on a yes'}`, async () => {
      const h = await open();
      const before = locked(h);
      h.mode = 'never';
      press(h);
      await h.advance(8000);
      assert.strictEqual(h.sent.length, 1);
      assert.ok(said(h, 'unconfirmed'), h.root.textContent);
      assert.ok(!done(h), 'nothing looks made');
      assert.strictEqual(locked(h), before, 'every control works');
      kept(h);
      if (!repeatable) {
        h.answers.push(null);
        press(h);
        await h.settle();
        assert.strictEqual(h.questions.length, 1);
        assert.strictEqual(h.sent.length, 1);
        kept(h);
        h.answers.push(true);
      }
      h.mode = 'ok';
      press(h);
      await h.settle();
      assert.strictEqual(h.sent.length, 2);
      assert.strictEqual(h.questions.length, repeatable ? 0 : 2);
      assert.ok(done(h));
      assert.ok(calm(h), h.root.textContent);
      h.dispose();
    });

    await test(`${name}, made after the check: the next read shows it and takes the doubt away`, async () => {
      const h = await open();
      h.mode = 'late';
      press(h);
      await h.advance(8000);
      assert.ok(said(h, 'unconfirmed'));
      await h.late.shift()();
      h.setHidden(true);
      h.setHidden(false);
      await h.settle();
      assert.ok(done(h));
      assert.ok(calm(h), h.root.textContent);
      h.dispose();
    });

    await test(`${name}, made and then no read: the page stays and shows it made`, async () => {
      const h = await open();
      h.readFails = 500;
      press(h);
      await h.advance(8000);
      assert.ok(unread(h));
      if (unread === done) assert.ok(calm(h), h.root.textContent);
      h.dispose();
    });

    await test(`${name}, with an older read still on its way: that read doesn't undo it`, async () => {
      const h = await open();
      h.readTakes = 12000;
      h.setHidden(true);
      h.setHidden(false);
      await h.settle();
      h.readTakes = 1000;
      press(h);
      await h.advance(12100);
      assert.ok(done(h), h.root.textContent);
      h.dispose();
    });

    await test(`${name}, access refused: told in the journal's words, and nothing looks made`, async () => {
      const h = await open();
      const before = locked(h);
      h.mode = 'denied';
      press(h);
      await h.settle();
      assert.ok(h.root.textContent.includes('access ended'));
      assert.strictEqual(h.made.length, 0);
      assert.ok(!done(h));
      assert.strictEqual(locked(h), before);
      kept(h);
      h.dispose();
    });

    await test(`${name}, pressed again before the answer: sent once`, async () => {
      const h = await open();
      h.mode = 'hold';
      press(h);
      await h.settle();
      if (change.again !== false) press(h);
      await h.settle();
      h.held.splice(0).forEach((answer) => answer());
      await h.settle();
      assert.strictEqual(h.sent.length, 1);
      assert.ok(done(h));
      h.dispose();
    });
  }
};
