// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

'use strict';

// One source's page inside the shell's own api.js, store.js, continuity.js,
// views.js and writes.js, on a simulated clock, over a journal that a case
// writes as `handler(url, method, body)`. `mode` is what becomes of the reply to
// the next changes: the handler has still made them, except in 'never', 'late',
// 'denied', 'unsent' (the phone app's own port stops it), and an answer of the
// case's own with `refuse`, which `hold` keeps
// until the case lets it go. 'hold' keeps the reply the same way, and 'slow'
// the change as well. With `list` the page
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

const json = (status, body, headers) => new Response(JSON.stringify(body === undefined ? {} : body), { status, headers });
// How the phone app's own port stops a change.
const UNSENT = { status: 403, headers: { 'X-SPL-Loopback-Refused': '1' } };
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
    // Turns the shell takes to see that the journal can be asked, on a return.
    verifyTakes: 0,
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
      if (mode === 'unsent') return json(UNSENT.status, {}, UNSENT.headers);
      if (mode === 'denied') return json(403, { error: 'access ended', reason_code: 'pl_revoked' });
      if (mode.refuse) {
        if (mode.hold) await new Promise((resolve) => h.held.push(resolve));
        return json(mode.status, mode.body, mode.headers);
      }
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
    async verify() {
      for (let i = 0; i < h.verifyTakes; i += 1) await new Promise((resolve) => setImmediate(resolve));
      return !linkLost;
    },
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
    // As dashboard-lock.js does it, and what answers it by covering the page.
    lock() {
      win.solDashboardLock = { covered: true };
      win.fire({ type: 'sol-dashboard-lock-engaged' });
      win.fire({ type: 'sol-dashboard-pin-needed' });
      win.SolWrites.lock();
    },
    unlock() {
      win.solDashboardLock.covered = false;
      win.fire({ type: 'sol-dashboard-unlocked' });
    },
    // How often each thing was read since `from`, a number of calls.
    readsSince(from) {
      const counts = {};
      h.calls.slice(from).filter((call) => !h.sent.includes(call)).forEach(({ url, body }) => {
        const what = body ? `${url} ${body.action}` : url;
        counts[what] = (counts[what] || 0) + 1;
      });
      return counts;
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
// change; `kept(h)` checks what the owner typed, and `denied(h)` what is left of
// it once access was refused. `elsewhere(h)` does the same on the journal without
// this page, for a change that only shows by comparing; with `anew` each press is
// a change of its own, unless it `joins` one that still runs. `reopen(h)` opens
// a form that a new page has closed, `back(h)` takes away on the journal what
// `elsewhere` left in the way, and `undone(h)` puts it back as it was at first.
// `refusal` is an answer from before any change, with the
// message it `says`.
module.exports.UNSENT = UNSENT;
function comeBack(h) {
  h.setHidden(true);
  h.setHidden(false);
}
module.exports.lostReplies = async function lostReplies(test, changes) {
  for (const [name, change] of Object.entries(changes)) {
    const { open, press, done, unread = done, after = [], repeatable = false, kept = () => {}, denied = kept, elsewhere, back, undone, anew = false, joins = false, refusal } = change;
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

    await test(`${name}, stopped before it reached the journal: said as not sent, and sent when pressed again`, async () => {
      const h = await open();
      const before = locked(h);
      h.mode = 'unsent';
      press(h);
      await h.settle();
      assert.ok(said(h, 'not_sent'), h.root.textContent);
      assert.ok(!done(h));
      assert.strictEqual(locked(h), before, 'every control works');
      kept(h);
      h.mode = 'ok';
      press(h);
      await h.settle();
      assert.strictEqual(h.questions.length, 0);
      assert.ok(done(h));
      assert.ok(calm(h), h.root.textContent);
      h.dispose();
    });

    if (elsewhere) {
      await test(`${name}, after the same from somewhere else that isn't drawn yet: not taken for this one`, async () => {
        const h = await open();
        elsewhere(h);
        h.mode = 'never';
        press(h);
        await h.advance(8000);
        assert.strictEqual(h.sent.length, 1);
        assert.ok(said(h, 'unconfirmed'), h.root.textContent);
        // The page can show the other one instead.
        if (!done(h)) kept(h);
        h.dispose();
      });

      await test(`${name}, and the page left before it went: nothing is sent, and a notice says so`, async () => {
        const h = await open();
        h.readTakes = 3000;
        press(h);
        await h.advance(1000);
        h.dispose();
        await h.advance(8000);
        assert.strictEqual(h.sent.length, 0);
        assert.deepStrictEqual(h.notices.map((one) => one.title), [h.unsettled('not_sent')]);
      });

      await test(`${name}, pressed on a page that was left before it went, and again on the next one: a notice says the first wasn't saved, and the second goes out`, async () => {
        const h = await open();
        h.readTakes = 3000;
        press(h);
        await h.advance(1000);
        h.dispose();
        h.readTakes = 0;
        h.mount();
        await h.settle();
        if (change.reopen) change.reopen(h);
        press(h);
        await h.advance(8000);
        assert.deepStrictEqual(h.notices.map((one) => one.title), [h.unsettled('not_sent')]);
        assert.strictEqual(h.sent.length, 1);
        assert.strictEqual(h.questions.length, 0);
        assert.ok(done(h), h.root.textContent);
        assert.ok(calm(h), h.root.textContent);
        h.dispose();
      });

      await test(`${name}, with a read before it that never answers: it goes all the same`, async () => {
        const h = await open();
        h.readTakes = 1e9;
        press(h);
        await h.advance(12000);
        assert.strictEqual(h.sent.length, 1);
        h.dispose();
      });

      await test(`${name}, with the read before it missed: nothing else is taken for it`, async () => {
        const h = await open();
        let reads = 0;
        h.readFails = () => { reads += 1; return reads === 1 ? 500 : false; };
        elsewhere(h);
        h.mode = 'never';
        press(h);
        await h.advance(8000);
        assert.strictEqual(h.sent.length, 1);
        assert.ok(said(h, 'unconfirmed'), h.root.textContent);
        h.dispose();
      });

      await test(`${name}, sent again while the one before lands: that one doesn't speak for it`, async () => {
        const h = await open();
        h.mode = 'never';
        press(h);
        await h.advance(8000);
        let reads = 0;
        // The first two are before and after the question.
        h.readFails = () => {
          reads += 1;
          if (reads === 3) elsewhere(h);
          return false;
        };
        h.answers.push(true);
        press(h);
        await h.advance(8000);
        assert.strictEqual(h.sent.length, 2);
        assert.ok(said(h, 'unconfirmed'), h.root.textContent);
        if (done(h) && back) {
          back(h);
          comeBack(h);
          await h.settle();
        }
        if (!done(h)) {
          h.answers.push(null);
          press(h);
          await h.advance(8000);
          assert.strictEqual(h.questions.length, 2);
          assert.strictEqual(h.sent.length, 2);
        }
        h.dispose();
      });
    }

    if (anew) {
      await test(`${name}, pressed again after one that was made after all: a new one goes out`, async () => {
        const h = await open();
        h.mode = 'never';
        press(h);
        await h.advance(8000);
        elsewhere(h);
        h.mode = 'ok';
        press(h);
        await h.settle();
        assert.strictEqual(h.questions.length, 0);
        assert.strictEqual(h.sent.length, 2);
        assert.ok(calm(h), h.root.textContent);
        h.dispose();
      });
    }

    if (joins) {
      await test(`${name}, with the read before it missed: one that is running is shown`, async () => {
        const h = await open();
        let reads = 0;
        h.readFails = () => { reads += 1; return reads === 1 ? 500 : false; };
        h.mode = 'commit-no-answer';
        press(h);
        await h.advance(8000);
        assert.strictEqual(h.sent.length, 1);
        assert.ok(calm(h), h.root.textContent);
        h.dispose();
      });

      await test(`${name}, pressed again while one that was made after all still runs: that one is shown, and no other goes out`, async () => {
        const h = await open();
        h.mode = 'late';
        press(h);
        await h.advance(8000);
        await h.late.shift()();
        h.mode = 'ok';
        press(h);
        await h.settle();
        assert.strictEqual(h.questions.length, 0);
        assert.strictEqual(h.sent.length, 1);
        assert.ok(done(h), h.root.textContent);
        assert.ok(calm(h), h.root.textContent);
        h.dispose();
      });
    }

    if (undone) {
      await test(`${name}, made after all, shown by a read and then undone: the next one asks nothing`, async () => {
        const h = await open();
        h.mode = 'late';
        press(h);
        await h.advance(8000);
        assert.ok(said(h, 'unconfirmed'), h.root.textContent);
        await h.late.shift()();
        comeBack(h);
        await h.settle();
        assert.ok(done(h), h.root.textContent);
        assert.ok(calm(h), h.root.textContent);
        undone(h);
        comeBack(h);
        await h.settle();
        assert.ok(!done(h));
        h.mode = 'ok';
        press(h);
        await h.settle();
        assert.strictEqual(h.questions.length, 0);
        assert.strictEqual(h.sent.length, 2);
        assert.ok(done(h), h.root.textContent);
        h.dispose();
      });
    }

    await test(`${name}, with a read from before it still out: shown as made`, async () => {
      const h = await open();
      h.readTakes = 3000;
      comeBack(h);
      await h.settle();
      h.readTakes = 0;
      press(h);
      await h.advance(8000);
      assert.ok(done(h), h.root.textContent);
      assert.ok(calm(h), h.root.textContent);
      h.dispose();
    });

    if (denied !== kept) {
      await test(`${name}, denied after the page gave up on it: what was typed is gone`, async () => {
        const h = await open();
        h.mode = { refuse: true, hold: true, status: 403, body: { error: 'access ended', reason_code: 'pl_revoked' } };
        press(h);
        await h.advance(400000);
        assert.ok(said(h, 'unconfirmed'), h.root.textContent);
        kept(h);
        h.held.shift()();
        await h.settle();
        denied(h);
        h.dispose();
      });
    }

    const once = (h, from) => {
      const counts = h.readsSince(from);
      assert.ok(Object.keys(counts).length > 0, 'it is read again');
      assert.deepStrictEqual(Object.entries(counts).filter(([, count]) => count !== 1), []);
    };

    for (const answered of [true, false]) {
      await test(`${name}, and a lock before the answer, which ${answered ? 'came behind it' : 'never came'}: nothing is told behind it, then it is read once and shown as made`, async () => {
        for (const verifyTakes of [0, 10]) {
          const h = await open();
          h.verifyTakes = verifyTakes;
          h.mode = 'hold';
          press(h);
          await h.settle();
          const from = h.calls.length;
          const text = h.root.textContent;
          h.lock();
          await h.settle();
          if (answered) h.held.shift()();
          await h.advance(20000);
          assert.strictEqual(h.root.textContent, text);
          assert.strictEqual(h.calls.length, from);
          h.unlock();
          await h.settle();
          once(h, from);
          assert.ok(done(h), h.root.textContent);
          assert.ok(calm(h), h.root.textContent);
          assert.deepStrictEqual(h.notices, []);
          assert.strictEqual(h.sent.length, 1);
          h.dispose();
        }
      });
    }

    await test(`${name}, and a lock before it reached the journal: unconfirmed, its late answer tells nothing, and the next return shows it`, async () => {
      const h = await open();
      const before = locked(h);
      h.verifyTakes = 10;
      h.mode = 'slow';
      press(h);
      await h.settle();
      let from = h.calls.length;
      h.lock();
      await h.settle();
      h.unlock();
      await h.settle();
      once(h, from);
      assert.ok(said(h, 'unconfirmed'), h.root.textContent);
      assert.ok(!done(h));
      assert.strictEqual(locked(h), before, 'every control works');
      const text = h.root.textContent;
      h.held.shift()();
      await h.settle();
      assert.strictEqual(h.root.textContent, text);
      assert.deepStrictEqual(h.notices, []);
      from = h.calls.length;
      h.lock();
      h.unlock();
      await h.settle();
      once(h, from);
      assert.ok(done(h), h.root.textContent);
      assert.ok(calm(h), h.root.textContent);
      assert.strictEqual(h.sent.length, 1);
      h.dispose();
    });

    await test(`${name}, and a lock while it was out, never made: the next press ${repeatable ? 'works' : 'asks first'}`, async () => {
      const h = await open();
      h.mode = 'never';
      press(h);
      await h.settle();
      h.lock();
      h.unlock();
      await h.settle();
      h.mode = 'ok';
      h.answers.push(true);
      press(h);
      await h.settle();
      assert.strictEqual(h.questions.length, 1);
      assert.strictEqual(h.sent.length, 2);
      assert.ok(done(h), h.root.textContent);
      h.dispose();
    });

    await test(`${name}, back in sight before the answer: read once, when it has come`, async () => {
      for (const mode of ['hold', ...(refusal ? [{ refuse: true, hold: true, ...refusal }] : [])]) {
        const h = await open();
        h.mode = mode;
        press(h);
        await h.settle();
        const from = h.calls.length;
        comeBack(h);
        await h.settle();
        assert.strictEqual(h.calls.length, from);
        h.held.shift()();
        await h.settle();
        once(h, from);
        h.dispose();
      }
    });

    await test(`${name}, after a lock with nothing out: read once, and the next press works`, async () => {
      const h = await open();
      const from = h.calls.length;
      const text = h.root.textContent;
      h.lock();
      h.unlock();
      await h.settle();
      once(h, from);
      assert.strictEqual(h.root.textContent, text);
      press(h);
      await h.settle();
      assert.strictEqual(h.questions.length, 0);
      assert.ok(done(h), h.root.textContent);
      h.dispose();
    });

    await test(`${name}, saved after the page gave up on it: shown as made`, async () => {
      const h = await open();
      h.mode = 'slow';
      press(h);
      await h.advance(400000);
      assert.ok(said(h, 'unconfirmed'), h.root.textContent);
      h.held.shift()();
      await h.settle();
      assert.ok(done(h), h.root.textContent);
      assert.ok(calm(h), h.root.textContent);
      h.dispose();
    });

    if (refusal) {
      await test(`${name}, refused after the page gave up on it: the reason takes the doubt's place, and nothing is asked next time`, async () => {
        const h = await open();
        const before = locked(h);
        h.mode = { refuse: true, hold: true, ...refusal };
        press(h);
        await h.advance(400000);
        assert.ok(said(h, 'unconfirmed'), h.root.textContent);
        h.held.shift()();
        await h.settle();
        assert.ok(!said(h, 'unconfirmed'), h.root.textContent);
        assert.ok(h.root.textContent.includes(refusal.says(h)), h.root.textContent);
        assert.deepStrictEqual(h.notices, []);
        assert.strictEqual(locked(h), before);
        kept(h);
        h.mode = 'ok';
        press(h);
        await h.settle();
        assert.strictEqual(h.questions.length, 0);
        assert.ok(done(h));
        h.dispose();
      });
    }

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
      denied(h);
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

// What a lock leaves on a source's page. `leave(h)` types or opens something,
// and `there(h)` is whether it is still so. `elsewhere(h)` changes the journal
// behind the lock, and `current(h)` is whether the page shows that, after
// `close(h)` where something is open.
module.exports.throughLock = async function throughLock(test, screens) {
  for (const [name, screen] of Object.entries(screens)) {
    const { open, leave = () => {}, there = () => true, elsewhere = () => {}, close = null, current = () => true } = screen;
    await test(`a lock over ${name}: it stays, and the page is read once and shows what the journal holds`, async () => {
      const h = await open();
      // A read from before it doesn't answer for the one after it.
      h.readTakes = 9000;
      comeBack(h);
      await h.settle();
      h.readTakes = 0;
      leave(h);
      await h.settle();
      assert.ok(there(h), h.root.textContent);
      h.lock();
      elsewhere(h);
      const from = h.calls.length;
      await h.advance(20000);
      assert.strictEqual(h.calls.length, from);
      assert.ok(there(h), h.root.textContent);
      h.unlock();
      await h.settle();
      const counts = h.readsSince(from);
      assert.ok(Object.keys(counts).length > 0, 'it is read again');
      assert.deepStrictEqual(Object.entries(counts).filter(([, count]) => count !== 1), []);
      assert.ok(there(h), h.root.textContent);
      if (close) {
        close(h);
        await h.settle();
      }
      assert.ok(current(h), h.root.textContent);
      h.dispose();
    });
    if (screen.elsewhere && !screen.leave) {
      await test(`a lock over ${name}, with a read from before it still out: that one doesn't answer for the return`, async () => {
        for (const [loaded, first, second] of [[true, 9000, 0], [true, 3000, 9000], [false, 9000, 0], [false, 3000, 9000]]) {
          const h = await open();
          if (!loaded) h.dispose();
          h.readTakes = first;
          if (loaded) comeBack(h);
          else h.mount();
          await h.settle();
          h.readTakes = second;
          h.lock();
          elsewhere(h);
          h.unlock();
          await h.advance(5000);
          // Only the old one has been answered.
          if (!loaded && second) assert.notStrictEqual(h.win.SolViews.current().state, 'content');
          await h.advance(25000);
          assert.ok(current(h), `${loaded ? 'loaded' : 'still loading'}, ${first}, ${second}: ${h.root.textContent}`);
          assert.strictEqual(h.win.SolViews.current().state, 'content');
          assert.deepStrictEqual(h.errors, []);
          h.dispose();
        }
      });
    }
  }
};

// The address a sign-in came back to, after a lock. `inApp(mode)` answers with a
// page whose app has handed it over, with `mode` for what became of that, and
// `finish` is the same change made by hand. `secret` is a part of the address.
module.exports.addressAfterLock = async function addressAfterLock(test, { inApp, finish, secret }) {
  const doubt = (h) => h.root.textContent.includes(h.unsettled('unconfirmed'));
  const holds = (h) => h.root.textContent.includes(secret)
    || h.root.querySelectorAll('input').some((input) => input.value.includes(secret));

  for (const [when, mode] of [['while it is out', 'slow'], ['once it is in doubt', 'late']]) {
    await test(`an address the app handed over, and a lock ${when}: it isn't drawn, and the sign-in is still watched`, async () => {
      const h = await inApp(mode);
      const sent = h.sent.length;
      assert.strictEqual(doubt(h), mode === 'late');
      assert.strictEqual(holds(h), mode === 'late', 'only a lock takes it away');
      h.lock();
      await h.settle();
      assert.ok(!holds(h), 'nor is it behind the lock');
      h.unlock();
      await h.settle();
      assert.ok(doubt(h), h.root.textContent);
      assert.ok(!holds(h));
      await (mode === 'late' ? h.late : h.held).shift()();
      await h.advance(40000);
      assert.ok(finish.done(h), h.root.textContent);
      assert.strictEqual(h.sent.length, sent);
      h.dispose();
    });
  }

  await test('an address the owner typed, and a lock while it is out: it is still there', async () => {
    const h = await finish.open();
    h.mode = 'slow';
    finish.press(h);
    await h.settle();
    h.lock();
    await h.settle();
    h.unlock();
    await h.settle();
    assert.ok(doubt(h), h.root.textContent);
    finish.kept(h);
    h.dispose();
  });
};

module.exports.lateBeforeDisconnect = async function lateBeforeDisconnect(test, changes, name = 'check now') {
  await test(`a late answer to ${name} cannot clear a newer disconnect notice`, async () => {
    const check = changes[name];
    const h = await check.open();
    h.mode = 'slow';
    check.press(h);
    await h.advance(61000);
    h.mode = 'slow';
    changes.disconnect.press(h);
    await h.advance(61000);
    assert.deepStrictEqual(h.sent.map(c => c.method), ['POST', 'DELETE']);
    assert.ok(h.alerts().includes(h.unsettled('unconfirmed')));
    h.held.shift()();
    await h.settle();
    assert.ok(check.done(h));
    assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
    h.held.shift()();
    await h.settle();
    assert.ok(changes.disconnect.done(h));
    assert.strictEqual(h.alerts(), '');
    assert.strictEqual(h.sent.length, 2);
    h.dispose();
  });
};
