// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

const A = 'a'.repeat(32);
const B = 'b'.repeat(32);
const C = 'c'.repeat(32);
const appSrc = fs.readFileSync(path.join(__dirname, '../assets/static/app.js'), 'utf8');

function memoryStorage() {
  const values = new Map();
  return {
    getItem(key) { return values.has(key) ? values.get(key) : null; },
    setItem(key, value) { values.set(key, String(value)); },
    removeItem(key) { values.delete(key); },
  };
}

function response(status, body) {
  return { status, ok: status === 200, json: async () => body };
}

function element() {
  const attrs = new Set();
  const el = {
    hasAttribute(name) { return attrs.has(name); },
    setAttribute(name) {
      attrs.add(name);
      (el.observers || []).forEach((observer) => observer());
    },
    removeAttribute(name) {
      attrs.delete(name);
      (el.observers || []).forEach((observer) => observer());
    },
    observers: [],
  };
  return el;
}

class Observe {
  constructor(callback) { this.callback = callback; }
  observe(target) { target.observers.push(this.callback); }
  disconnect() {}
}

function harness(options = {}) {
  const notes = [];
  class Note {
    constructor(title, opts = {}) {
      this.title = title;
      this.body = opts.body || '';
      this.tag = opts.tag;
      this.onclick = null;
      this.onclose = null;
      this.closed = false;
      notes.push(this);
    }
    close() {
      if (this.closed) return;
      this.closed = true;
      if (typeof this.onclose === 'function') this.onclose();
    }
  }
  Note.permission = 'granted';
  Note.requestPermission = () => {
    Note.asked = true;
    return Promise.resolve(Note.permission);
  };
  const state = {
    now: 1000,
    hidden: false,
    permission: options.permission || 'granted',
    host: options.host || null,
    readyStatus: options.readyStatus == null ? 200 : options.readyStatus,
    readyBody: options.readyBody === undefined ? { protocol_version: 1 } : options.readyBody,
    listStatus: options.listStatus == null ? 200 : options.listStatus,
    listBody: options.listBody || { protocol_version: 1, generation: 'g1', revision: 10 },
    listRejects: 0,
    deferList: false,
    scheduleCalls: 0,
    timers: [],
    readyRejects: 0,
  };
  let nextTimer = 1;
  const root = element();
  const location = {
    pathname: options.pathname || '/app/home/',
    assigned: [],
    assign(next) { this.assigned.push(next); },
  };
  const win = {
    solDashboardLock: null,
    focus() { this.focused = true; },
    listeners: {},
    addEventListener(type, fn) { (this.listeners[type] ||= []).push(fn); },
    dispatch(type, event) { (this.listeners[type] || []).forEach((fn) => fn(event)); },
  };
  Object.defineProperty(win, '__solstoneNoticeHost', {
    get() { return state.host; },
    set(value) { state.host = value; },
  });
  const log = [];
  function fetch(url, init) {
    const entry = { url: String(url), init: init || {}, method: (init && init.method) || 'GET' };
    log.push(entry);
    if (entry.url.includes('/app/notifications/ready.json')) {
      if (state.readyRejects > 0) {
        state.readyRejects -= 1;
        return Promise.reject(new Error('offline'));
      }
      return Promise.resolve(response(state.readyStatus, state.readyBody));
    }
    if (entry.url.startsWith('/api/notifications?')) {
      if (state.listRejects > 0) {
        state.listRejects -= 1;
        return Promise.reject(new Error('offline'));
      }
      if (state.deferList) {
        return new Promise((resolve, reject) => {
          entry.resolve = (status, body) => resolve(response(status, body));
          entry.reject = () => reject(new Error('offline'));
        });
      }
      const body = typeof state.listBody === 'function' ? state.listBody() : state.listBody;
      return Promise.resolve(response(state.listStatus, body));
    }
    return new Promise((resolve, reject) => {
      entry.resolve = (status, body) => resolve(response(status, body));
      entry.reject = reject;
      if (init && init.signal) {
        const abort = () => reject(Object.assign(new Error('aborted'), { name: 'AbortError' }));
        if (init.signal.aborted) abort();
        else init.signal.addEventListener('abort', abort);
      }
    });
  }
  const localStorage = options.localStorage || memoryStorage();
  const sessionStorage = options.sessionStorage || memoryStorage();
  const env = {
    tab: options.tab || 'tab-1',
    fetch,
    localStorage,
    sessionStorage,
    now: () => state.now,
    document: {
      get hidden() { return state.hidden; },
      documentElement: root,
    },
    location,
    window: win,
    Notification: Note,
    MutationObserver: Observe,
    AbortController,
    permission: () => state.permission,
    host: () => state.host,
    schedule(fn, ms) {
      state.scheduleCalls += 1;
      const id = nextTimer;
      nextTimer += 1;
      const row = {
        id: id,
        ms: ms,
        fn() {
          const index = state.timers.findIndex((item) => item.id === id);
          if (index >= 0) state.timers.splice(index, 1);
          fn();
        },
      };
      state.timers.push(row);
      return id;
    },
    cancel(id) {
      const index = state.timers.findIndex((row) => row.id === id);
      if (index >= 0) state.timers.splice(index, 1);
    },
  };
  return { env, notes, log, state, location, root, win, Note, localStorage, sessionStorage };
}

function loadCreate() {
  const fetches = [];
  const document = {
    hidden: false,
    documentElement: { hasAttribute() { return false; } },
    addEventListener() {},
    querySelector() { return null; },
    getElementById() { return null; },
    createElement() { return { style: {}, appendChild() {}, removeChild() {} }; },
  };
  const window = {
    document,
    location: { href: 'http://localhost/app/home/', origin: 'http://localhost', pathname: '/app/home/' },
    localStorage: memoryStorage(),
    sessionStorage: memoryStorage(),
    addEventListener() {},
    fetch(...args) { fetches.push(args); return Promise.resolve(response(200, {})); },
    ConveyIcons: { svg() { return ''; } },
    convey: {},
    CONVEY_COPY: {},
  };
  window.window = window;
  const context = journalContext({
    window,
    document,
    URL,
    Map,
    Set,
    Date,
    JSON,
    Promise,
    Object,
    Array,
    String,
    Number,
    Error,
    RegExp,
    Math,
    console,
    setTimeout,
    clearTimeout,
    setInterval,
    clearInterval,
    encodeURIComponent,
    decodeURIComponent,
    AbortController,
    localStorage: window.localStorage,
    sessionStorage: window.sessionStorage,
    navigator: {},
    fetch: window.fetch,
  });
  vm.runInContext(appSrc, context, { filename: 'app.js' });
  return { create: context.window.AppServices.noticeAlerts.create, services: context.window.AppServices, window, fetches, context };
}

const loaded = loadCreate();

function queryOf(url) {
  return new URL(url, 'http://journal.test').searchParams;
}

function changes(log) {
  return log.filter((entry) => entry.url.includes('/api/notifications/changes'));
}

function lists(log) {
  return log.filter((entry) => entry.url.startsWith('/api/notifications?'));
}

function details(log, id) {
  return log.filter((entry) => entry.url === '/api/notifications/' + id);
}

function leaseOf(storage) {
  return JSON.parse(storage.getItem('solstone:notice-alert-leader'));
}

async function flush() {
  for (let i = 0; i < 10; i += 1) await new Promise((resolve) => setImmediate(resolve));
}

async function park(controller) {
  let timer;
  const timeout = new Promise((_, reject) => {
    timer = setTimeout(() => reject(new Error('park timed out')), 1000);
  });
  try {
    await Promise.race([controller.step(), timeout]);
  } finally {
    clearTimeout(timer);
  }
}

function item(id, op, alert) {
  return { id, revision: 11, op, alert };
}

function feed(revision, items, extra = {}) {
  return { protocol_version: 1, generation: 'g1', revision, reset: false, items, ...extra };
}

function detailBody(id, extra = {}) {
  const fields = { title: 'Notice', body: 'Body', read: false, ...extra };
  const generation = Object.prototype.hasOwnProperty.call(fields, 'generation') ? fields.generation : 'g1';
  delete fields.generation;
  return { protocol_version: 1, generation, item: { id, ...fields } };
}

async function shown(h, controller, ids) {
  await park(controller);
  const pending = changes(h.log);
  const entry = pending[pending.length - 1];
  entry.resolve(200, feed(11, ids.map((id) => item(id, 'upsert', true))));
  await flush();
  for (const id of ids) {
    const waiting = details(h.log, id).filter((row) => row.resolve);
    assert.ok(waiting.length, 'detail requested for ' + id);
    waiting[waiting.length - 1].resolve(200, detailBody(id));
  }
  await flush();
}

const tests = [];
function test(name, fn) { tests.push([name, fn]); }

test('parked alert true constructs one and an immediate alert false constructs none', async () => {
  const parked = harness();
  const controller = loaded.create(parked.env);
  await park(controller);
  const entry = changes(parked.log)[0];
  const params = queryOf(entry.url);
  assert.equal(params.get('generation'), 'g1');
  assert.equal(params.get('since'), '10');
  assert.equal(params.get('wait'), '20');
  assert.equal(entry.init.credentials, 'same-origin');
  assert.equal(entry.init.cache, 'no-store');
  assert.ok(parked.log.every((row) => row.method === 'GET'));
  assert.equal(parked.Note.asked, undefined);
  entry.resolve(200, feed(11, [item(A, 'upsert', true)]));
  await flush();
  details(parked.log, A)[0].resolve(200, detailBody(A));
  await flush();
  assert.equal(parked.notes.length, 1);
  assert.equal(parked.notes[0].tag, 'solstone-notice:g1:' + A);

  const immediate = harness();
  const other = loaded.create(immediate.env);
  await park(other);
  changes(immediate.log)[0].resolve(200, feed(11, [item(A, 'upsert', false)]));
  await flush();
  assert.equal(immediate.notes.length, 0);
  assert.equal(details(immediate.log, A).length, 0);
});

test('cursor, reset, and a cancel leave the sibling', async () => {
  const h = harness();
  const controller = loaded.create(h.env);
  await park(controller);
  changes(h.log)[0].resolve(200, feed(11, [item(A, 'upsert', true), item(B, 'upsert', true)]));
  await flush();
  assert.equal(details(h.log, A).length, 1);
  assert.equal(details(h.log, B).length, 1);
  const next = changes(h.log)[1];
  assert.equal(queryOf(next.url).get('since'), '11');
  assert.equal(queryOf(next.url).get('generation'), 'g1');
  next.resolve(200, { protocol_version: 1, generation: 'g2', revision: 4, reset: true, items: [] });
  await flush();
  details(h.log, A)[0].resolve(200, detailBody(A));
  details(h.log, B)[0].resolve(200, detailBody(B));
  await flush();
  assert.equal(h.notes.length, 0);
  const after = changes(h.log)[2];
  assert.equal(queryOf(after.url).get('generation'), 'g2');
  assert.equal(queryOf(after.url).get('since'), '4');
  assert.ok(!changes(h.log).some((row) => queryOf(row.url).get('generation') === 'g1' && changes(h.log).indexOf(row) > 1));
  after.resolve(200, { protocol_version: 1, generation: 'g2', revision: 5, reset: false, items: [item(C, 'upsert', true)] });
  await flush();
  details(h.log, C)[0].resolve(200, detailBody(C, { title: 'Next', generation: 'g2' }));
  await flush();
  assert.equal(h.notes.filter((note) => !note.closed).length, 1);

  const sibling = harness();
  const second = loaded.create(sibling.env);
  await shown(sibling, second, [A, B]);
  const cancel = changes(sibling.log).at(-1);
  cancel.resolve(200, feed(12, [item(A, 'cancel', false), item(C, 'upsert', true)]));
  await flush();
  details(sibling.log, C).at(-1).resolve(200, detailBody(C));
  await flush();
  assert.equal(sibling.notes.find((note) => note.tag.endsWith(A)).closed, true);
  assert.equal(sibling.notes.find((note) => note.tag.endsWith(B)).closed, false);
  assert.equal(sibling.notes.filter((note) => note.tag.endsWith(C) && !note.closed).length, 1);
});

test('a failed detail retries, a 404 does not, and a read detail does not construct', async () => {
  const h = harness();
  const controller = loaded.create(h.env);
  await park(controller);
  changes(h.log)[0].resolve(200, feed(11, [item(A, 'upsert', true), item(B, 'upsert', true), item('zz', 'upsert', true)]));
  await flush();
  assert.equal(details(h.log, 'zz').length, 0);
  details(h.log, A)[0].resolve(500, {});
  details(h.log, B)[0].resolve(200, detailBody(B));
  await flush();
  assert.equal(queryOf(changes(h.log)[1].url).get('since'), '11');
  assert.equal(h.notes.length, 1);
  await controller.step();
  await flush();
  details(h.log, A)[1].resolve(200, detailBody(A, { title: 'Later' }));
  await flush();
  assert.equal(h.notes.length, 2);

  const missed = harness();
  const other = loaded.create(missed.env);
  await park(other);
  changes(missed.log)[0].resolve(200, feed(11, [item(A, 'upsert', true)]));
  await flush();
  details(missed.log, A)[0].resolve(404, {});
  await flush();
  await other.step();
  await flush();
  assert.equal(details(missed.log, A).length, 1);
  assert.equal(missed.notes.length, 0);

  const read = harness();
  const third = loaded.create(read.env);
  await park(third);
  changes(read.log)[0].resolve(200, feed(11, [item(A, 'upsert', true)]));
  await flush();
  details(read.log, A)[0].resolve(200, detailBody(A, { read: true }));
  await flush();
  assert.equal(read.notes.length, 0);
});

test('an alert false survivor closes a read banner and drops only that pending show', async () => {
  const h = harness();
  const controller = loaded.create(h.env);
  await shown(h, controller, [A, B]);
  changes(h.log).at(-1).resolve(200, feed(12, [item(A, 'upsert', false)]));
  await flush();
  const closeDetail = details(h.log, A).at(-1);
  closeDetail.resolve(200, detailBody(A, { read: true }));
  await flush();
  assert.equal(h.notes.find((note) => note.tag.endsWith(A)).closed, true);
  assert.equal(h.notes.find((note) => note.tag.endsWith(B)).closed, false);
  assert.equal(h.notes.length, 2);

  const pending = harness();
  const other = loaded.create(pending.env);
  await park(other);
  changes(pending.log)[0].resolve(200, feed(11, [item(A, 'upsert', true), item(B, 'upsert', true)]));
  await flush();
  changes(pending.log)[1].resolve(200, feed(12, [item(A, 'upsert', false)]));
  await flush();
  details(pending.log, A)[0].resolve(200, detailBody(A, { read: false, title: 'Stale' }));
  details(pending.log, B)[0].resolve(200, detailBody(B));
  await flush();
  assert.equal(pending.notes.length, 1);
  assert.ok(pending.notes[0].tag.endsWith(B));
});

test('a second alert does not reconstruct, and a local card is left alone', async () => {
  const h = harness();
  const controller = loaded.create(h.env);
  await shown(h, controller, [A]);
  const note = h.notes[0];
  note.close();
  changes(h.log).at(-1).resolve(200, feed(12, [item(A, 'upsert', true)]));
  await flush();
  assert.equal(h.notes.length, 1);

  class LocalNote {
    constructor(title, opts) {
      this.title = title;
      this.tag = opts.tag;
      this.closed = false;
      LocalNote.made.push(this);
    }
    close() { this.closed = true; }
  }
  LocalNote.made = [];
  LocalNote.permission = 'granted';
  loaded.context.Notification = LocalNote;
  loaded.window.Notification = LocalNote;
  loaded.services.notifications._render = () => {};
  loaded.services.notifications._startDismissTimer = () => {};
  loaded.services.notifications.show({ app: 'system', title: 'Local', message: 'Card' });
  assert.equal(LocalNote.made.length, 1);
  assert.equal(LocalNote.made[0].tag, 'system-1');
  loaded.window.solDashboardLock = { covered: true };
  loaded.services.notifications.show({ app: 'system', title: 'Hidden', message: 'Card' });
  assert.equal(LocalNote.made.length, 1);
  loaded.window.solDashboardLock = null;
  h.notes[0].close = () => { h.notes[0].journalClosed = true; };
  changes(h.log).at(-1).resolve && changes(h.log).at(-1).resolve(200, feed(13, [item(A, 'cancel', false)]));
  await flush();
  assert.equal(LocalNote.made[0].closed, false);
});

test('click navigates only while uncovered and the generation still matches', async () => {
  const h = harness();
  const controller = loaded.create(h.env);
  await shown(h, controller, [A, B]);
  h.notes[1].onclick();
  assert.deepEqual(h.location.assigned, ['/app/notifications/' + B]);
  assert.equal(h.win.focused, true);
  assert.equal(h.sessionStorage.getItem('solstone:notice-alert-open'), null);
  h.root.setAttribute('data-dashboard-covered');
  h.root.removeAttribute('data-dashboard-covered');
  assert.deepEqual(h.location.assigned, ['/app/notifications/' + B]);
  h.notes[1].close();
  assert.ok(h.log.every((entry) => !/\/(?:view|read)(?:$|\?)/.test(entry.url)));

  const covered = harness();
  const other = loaded.create(covered.env);
  await shown(covered, other, [A]);
  covered.root.setAttribute('data-dashboard-covered');
  covered.notes[0].onclick();
  assert.deepEqual(covered.location.assigned, []);
  covered.root.removeAttribute('data-dashboard-covered');
  assert.deepEqual(covered.location.assigned, ['/app/notifications/' + A]);
  assert.equal(covered.sessionStorage.getItem('solstone:notice-alert-open'), null);
  covered.root.setAttribute('data-dashboard-covered');
  covered.root.removeAttribute('data-dashboard-covered');
  assert.deepEqual(covered.location.assigned, ['/app/notifications/' + A]);

  const moved = harness();
  const third = loaded.create(moved.env);
  await shown(moved, third, [A]);
  moved.root.setAttribute('data-dashboard-covered');
  moved.notes[0].onclick();
  changes(moved.log).at(-1).resolve(200, { protocol_version: 1, generation: 'g2', revision: 8, reset: true, items: [] });
  await flush();
  moved.root.removeAttribute('data-dashboard-covered');
  assert.deepEqual(moved.location.assigned, []);
  moved.notes[0].onclick();
  assert.deepEqual(moved.location.assigned, []);
});

test('eligibility is fixed at accept', async () => {
  const hidden = harness({ pathname: '/app/notifications/' });
  hidden.state.hidden = true;
  const hiddenController = loaded.create(hidden.env);
  await shown(hidden, hiddenController, [A]);
  assert.equal(hidden.notes.length, 1);

  const resume = harness();
  resume.state.hidden = true;
  const resumeController = loaded.create(resume.env);
  await park(resumeController);
  resume.state.hidden = false;
  resume.root.setAttribute('data-dashboard-covered');
  changes(resume.log)[0].resolve(200, feed(11, [item(A, 'upsert', true)]));
  await flush();
  resume.root.removeAttribute('data-dashboard-covered');
  details(resume.log, A)[0].resolve(200, detailBody(A));
  await flush();
  assert.equal(resume.notes.length, 1);
  resume.root.removeAttribute('data-dashboard-covered');
  assert.equal(resume.notes.length, 1);

  for (const pathname of ['/app/home/', '/app/notifications/']) {
    const covered = harness({ pathname });
    covered.root.setAttribute('data-dashboard-covered');
    const controller = loaded.create(covered.env);
    await shown(covered, controller, [A]);
    assert.equal(covered.notes.length, 1, pathname);
  }

  for (const pathname of ['/app/notifications', '/app/notifications/']) {
    const quiet = harness({ pathname });
    const controller = loaded.create(quiet.env);
    await park(controller);
    changes(quiet.log)[0].resolve(200, feed(11, [item(A, 'upsert', true)]));
    await flush();
    const waiting = details(quiet.log, A);
    if (waiting.length) {
      waiting[waiting.length - 1].resolve(200, detailBody(A));
      await flush();
    }
    assert.equal(quiet.notes.length, 0, pathname);
    assert.equal(waiting.length, 0, pathname);
  }
  for (const pathname of ['/app/home', '/app/home/', '/app/network/', '/app/notifications/' + A, '/app/notifications/' + A + '/', '/app/notifications/' + B]) {
    const loud = harness({ pathname });
    const controller = loaded.create(loud.env);
    await shown(loud, controller, [A]);
    assert.equal(loud.notes.length, 1, pathname);
  }

  const cancelled = harness();
  const cancelController = loaded.create(cancelled.env);
  await park(cancelController);
  changes(cancelled.log)[0].resolve(200, feed(11, [item(A, 'upsert', true)]));
  await flush();
  changes(cancelled.log)[1].resolve(200, feed(12, [item(A, 'cancel', false)]));
  await flush();
  details(cancelled.log, A)[0].resolve(200, detailBody(A));
  await flush();
  assert.equal(cancelled.notes.length, 0);
});

test('only a rendered notice suppresses that detail', async () => {
  const failed = harness({ pathname: '/app/notifications/' + A });
  failed.win.__solstoneVisibleNoticeId = () => null;
  const failedController = loaded.create(failed.env);
  await shown(failed, failedController, [A, B]);
  assert.deepEqual(failed.notes.map((note) => note.tag), ['solstone-notice:g1:' + A, 'solstone-notice:g1:' + B]);

  const rendered = harness({ pathname: '/app/notifications/' + A });
  rendered.win.__solstoneVisibleNoticeId = () => A;
  const renderedController = loaded.create(rendered.env);
  await park(renderedController);
  changes(rendered.log)[0].resolve(200, feed(11, [item(A, 'upsert', true), item(B, 'upsert', true)]));
  await flush();
  assert.equal(details(rendered.log, A).length, 0);
  details(rendered.log, B)[0].resolve(200, detailBody(B));
  await flush();
  assert.deepEqual(rendered.notes.map((note) => note.tag), ['solstone-notice:g1:' + B]);

  const back = harness({ pathname: '/app/home/' });
  back.win.__solstoneVisibleNoticeId = () => null;
  const backController = loaded.create(back.env);
  await shown(back, backController, [A]);
  assert.equal(back.notes.length, 1);

  const late = harness({ pathname: '/app/home/' });
  late.win.__solstoneVisibleNoticeId = () => null;
  const lateController = loaded.create(late.env);
  await park(lateController);
  changes(late.log)[0].resolve(200, feed(11, [item(A, 'upsert', true), item(B, 'upsert', true)]));
  await flush();
  late.win.__solstoneVisibleNoticeId = () => A;
  details(late.log, A)[0].resolve(200, detailBody(A));
  details(late.log, B)[0].resolve(200, detailBody(B));
  await flush();
  assert.deepEqual(late.notes.map((note) => note.tag), ['solstone-notice:g1:' + B]);

  const unread = harness({ pathname: '/app/notifications/' + A });
  unread.win.__solstoneVisibleNoticeId = () => { throw new Error('unavailable'); };
  const unreadController = loaded.create(unread.env);
  await shown(unread, unreadController, [A]);
  assert.equal(unread.notes.length, 1);
});

test('a hidden wait refreshes the lease for the next wait', async () => {
  const h = harness();
  h.state.hidden = true;
  const controller = loaded.create(h.env);
  await park(controller);
  assert.equal(leaseOf(h.localStorage).until, 1000 + 45000);
  assert.equal(h.state.scheduleCalls, 0);
  h.state.now = 21000;
  changes(h.log)[0].resolve(200, feed(11, [item(A, 'upsert', true)]));
  await flush();
  details(h.log, A)[0].resolve(200, detailBody(A));
  await flush();
  assert.equal(h.notes.length, 1);
  assert.equal(leaseOf(h.localStorage).until, 21000 + 45000);
  h.state.now = 21000 + 25000;
  changes(h.log)[1].resolve(200, feed(12, [item(C, 'upsert', true)]));
  await flush();
  details(h.log, C)[0].resolve(200, detailBody(C));
  await flush();
  assert.equal(h.notes.filter((note) => note.tag.endsWith(A) && !note.closed).length, 1);
  assert.equal(h.notes.filter((note) => note.tag.endsWith(C) && !note.closed).length, 1);
  changes(h.log).at(-1).resolve(200, feed(13, [item(C, 'cancel', false)]));
  await flush();
  assert.equal(h.notes.find((note) => note.tag.endsWith(C)).closed, true);
  assert.equal(h.notes.find((note) => note.tag.endsWith(A)).closed, false);
  assert.equal(controller ? h.state.scheduleCalls : 0, 0);
});

test('a lapsed body is dropped and the same tab can probe again', async () => {
  const h = harness();
  const controller = loaded.create(h.env);
  await shown(h, controller, [A]);
  const before = changes(h.log).length;
  h.state.now = leaseOf(h.localStorage).until;
  changes(h.log).at(-1).resolve(200, feed(12, [item(C, 'upsert', true)]));
  await flush();
  assert.ok(h.notes.every((note) => note.closed));
  assert.equal(changes(h.log).length, before);
  assert.equal(h.state.timers.length, 1);
  assert.equal(h.state.timers[0].ms, 0);
  h.state.listBody = { protocol_version: 1, generation: 'g1', revision: 20 };
  h.state.timers[0].fn();
  await flush();
  assert.equal(queryOf(changes(h.log).at(-1).url).get('since'), '20');
  changes(h.log).at(-1).resolve(200, feed(21, [item(B, 'upsert', true)]));
  await flush();
  details(h.log, B).at(-1).resolve(200, detailBody(B));
  await flush();
  assert.equal(h.notes.filter((note) => note.tag.endsWith(B) && !note.closed).length, 1);
  assert.equal(h.notes.filter((note) => note.tag.endsWith(C)).length, 0);
});

test('two tabs, pagehide, and a persisted pageshow', async () => {
  const storage = memoryStorage();
  const first = harness({ localStorage: storage, tab: 'tab-1' });
  const second = harness({ localStorage: storage, tab: 'tab-2' });
  const leader = loaded.create(first.env);
  const follower = loaded.create(second.env);
  await park(leader);
  await park(follower);
  assert.equal(changes(second.log).length, 0);
  assert.equal(leaseOf(storage).tab, 'tab-1');
  first.state.hidden = true;
  first.state.now = 21000;
  changes(first.log)[0].resolve(200, feed(11, [item(A, 'upsert', true)]));
  await flush();
  details(first.log, A)[0].resolve(200, detailBody(A));
  await flush();
  assert.equal(first.notes.length, 1);
  assert.equal(second.notes.length, 0);
  assert.equal(changes(second.log).length, 0);

  second.win.dispatch('pagehide', {});
  assert.equal(leaseOf(storage).tab, 'tab-1');
  first.win.dispatch('pagehide', {});
  assert.equal(storage.getItem('solstone:notice-alert-leader'), null);
  assert.equal(first.notes[0].closed, true);
  const afterHide = changes(first.log).length;
  first.state.listBody = { protocol_version: 1, generation: 'g1', revision: 30 };
  first.win.dispatch('pageshow', { persisted: true });
  await flush();
  assert.ok(changes(first.log).length > afterHide);
  assert.equal(queryOf(changes(first.log).at(-1).url).get('since'), '30');
  changes(first.log).at(-1).resolve(200, feed(31, [item(B, 'upsert', true)]));
  await flush();
  details(first.log, B).at(-1).resolve(200, detailBody(B));
  await flush();
  assert.equal(first.notes.filter((note) => note.tag.endsWith(B) && !note.closed).length, 1);

  const shared = memoryStorage();
  const held = harness({ localStorage: shared, tab: 'held' });
  const other = harness({ localStorage: shared, tab: 'other' });
  const heldController = loaded.create(held.env);
  const otherController = loaded.create(other.env);
  await park(heldController);
  held.state.now = leaseOf(shared).until + 1;
  other.state.now = held.state.now;
  await park(otherController);
  assert.equal(changes(other.log).length, 1);
  assert.equal(leaseOf(shared).tab, 'other');
  assert.equal(changes(held.log).length, 1);
});

test('pageshow does not resume a stop or start a second wait', async () => {
  const h = harness();
  const controller = loaded.create(h.env);
  await park(controller);
  h.win.dispatch('pageshow', { persisted: true });
  await flush();
  assert.equal(changes(h.log).length, 1);
  changes(h.log)[0].resolve(401, {});
  await flush();
  const count = h.log.length;
  h.win.dispatch('pageshow', { persisted: true });
  await controller.step();
  await flush();
  assert.equal(h.log.length, count);
  assert.equal(h.location.assigned.length, 0);
});

test('503 keeps the cursor, and 401 stops', async () => {
  const h = harness();
  const controller = loaded.create(h.env);
  await park(controller);
  const held = leaseOf(h.localStorage);
  changes(h.log)[0].resolve(503, {});
  await flush();
  assert.equal(h.notes.length, 0);
  assert.equal(changes(h.log).length, 1);
  assert.equal(h.state.timers.length, 1);
  assert.equal(h.state.timers[0].ms, 2000);
  assert.equal(leaseOf(h.localStorage).tab, held.tab);
  assert.equal(leaseOf(h.localStorage).until, held.until);
  h.state.timers[0].fn();
  await flush();
  assert.equal(queryOf(changes(h.log)[1].url).get('since'), '10');
  changes(h.log)[1].resolve(200, feed(10, []));
  await flush();
  assert.equal(h.notes.length, 0);
  assert.equal(h.state.timers.length, 0);
  changes(h.log)[2].resolve(200, { protocol_version: 2, generation: 'g1', revision: 99, reset: false, items: [item(A, 'upsert', true)] });
  await flush();
  assert.equal(changes(h.log).length, 3);
  assert.equal(h.state.timers.length, 1);
  h.state.timers[0].fn();
  await flush();
  assert.equal(queryOf(changes(h.log)[3].url).get('since'), '10');
  assert.equal(h.notes.length, 0);
  h.state.now += 20000;
  changes(h.log)[3].resolve(200, feed(11, [item(A, 'upsert', true)]));
  await flush();
  details(h.log, A)[0].resolve(200, detailBody(A));
  await flush();
  assert.equal(h.notes.length, 1);

  const denied = harness();
  const other = loaded.create(denied.env);
  await shown(denied, other, [A]);
  changes(denied.log).at(-1).resolve(401, {});
  await flush();
  const count = denied.log.length;
  await other.step();
  await flush();
  assert.equal(denied.log.length, count);
  assert.equal(denied.notes[0].closed, true);
  assert.equal(denied.location.assigned.length, 0);

  const lateAuth = harness();
  const lateController = loaded.create(lateAuth.env);
  await park(lateController);
  lateAuth.state.now = leaseOf(lateAuth.localStorage).until;
  const lateCount = lateAuth.log.length;
  changes(lateAuth.log)[0].resolve(401, {});
  await flush();
  assert.equal(lateAuth.state.timers.length, 0);
  await lateController.step();
  await flush();
  assert.equal(lateAuth.log.length, lateCount);
  assert.equal(changes(lateAuth.log).length, 1);

  const expiredProbe = harness({ readyStatus: 401 });
  const fetchProbe = expiredProbe.env.fetch;
  expiredProbe.env.fetch = (url, init) => {
    if (String(url).includes('/app/notifications/ready.json')) {
      const lease = leaseOf(expiredProbe.localStorage);
      if (lease) expiredProbe.state.now = lease.until;
    }
    return fetchProbe(url, init);
  };
  const expiredController = loaded.create(expiredProbe.env);
  await park(expiredController);
  assert.equal(changes(expiredProbe.log).length, 0);
  assert.equal(expiredProbe.state.timers.length, 0);
  const probeCount = expiredProbe.log.length;
  await expiredController.step();
  await flush();
  assert.equal(expiredProbe.log.length, probeCount);
});

test('quiet gates construct nothing', async () => {
  for (const ready of [null, { protocol_version: 0 }, 'nope']) {
    const h = harness({ readyBody: ready, readyStatus: ready === 'nope' ? 404 : 200 });
    if (ready === 'nope') h.state.readyBody = { protocol_version: 1 };
    const controller = loaded.create(h.env);
    await park(controller);
    assert.equal(changes(h.log).length, 0);
    assert.equal(h.notes.length, 0);
  }
  const badList = harness({ listBody: { protocol_version: 0, generation: 'g1', revision: 10 } });
  await park(loaded.create(badList.env));
  assert.equal(changes(badList.log).length, 0);

  const localThrow = memoryStorage();
  localThrow.setItem = () => { throw new Error('full'); };
  const local = harness({ localStorage: localThrow });
  await park(loaded.create(local.env));
  assert.equal(local.notes.length, 0);
  assert.equal(changes(local.log).length, 0);

  const sessionThrow = memoryStorage();
  sessionThrow.setItem = () => { throw new Error('full'); };
  const session = harness({ sessionStorage: sessionThrow });
  await park(loaded.create(session.env));
  assert.equal(session.notes.length, 0);

  for (const permission of ['default', 'denied']) {
    const locked = harness({ permission: permission });
    await park(loaded.create(locked.env));
    assert.equal(locked.notes.length, 0, permission);
    assert.equal(changes(locked.log).length, 0, permission);
    assert.equal(locked.Note.asked, undefined, permission);
    assert.equal(locked.state.timers.length, 0, permission);
  }
  const host = harness({ host: { v: 1 } });
  await park(loaded.create(host.env));
  assert.equal(changes(host.log).length, 0);
  assert.equal(host.notes.length, 0);

  const later = harness();
  const controller = loaded.create(later.env);
  await shown(later, controller, [A]);
  later.state.permission = 'denied';
  await controller.step();
  assert.equal(later.notes[0].closed, true);
  const count = later.log.length;
  await controller.step();
  assert.equal(later.log.length, count);

  const embedded = harness();
  const embeddedController = loaded.create(embedded.env);
  await shown(embedded, embeddedController, [A]);
  embedded.state.host = { v: 1 };
  await embeddedController.step();
  assert.equal(embedded.notes[0].closed, true);
  assert.equal(embedded.localStorage.getItem('solstone:notice-alert-leader'), null);

  const unreadable = harness();
  unreadable.env.host = () => { throw new Error('unreadable'); };
  await park(loaded.create(unreadable.env));
  assert.equal(changes(unreadable.log).length, 0);
  assert.equal(unreadable.notes.length, 0);
  assert.equal(unreadable.state.timers.length, 0);
  const unreadableCount = unreadable.log.length;
  await loaded.create(unreadable.env).step();
  await flush();
  assert.equal(unreadable.log.length, unreadableCount);

  const midRead = harness();
  const midController = loaded.create(midRead.env);
  await park(midController);
  changes(midRead.log)[0].resolve(200, feed(11, [item(A, 'upsert', true)]));
  await flush();
  midRead.env.host = () => { throw new Error('unreadable'); };
  details(midRead.log, A)[0].resolve(200, detailBody(A));
  await flush();
  assert.equal(midRead.notes.length, 0);
  const midCount = midRead.log.length;
  await midController.step();
  await flush();
  assert.equal(midRead.log.length, midCount);
});

test('a cover or host that appears during detail fetch constructs nothing', async () => {
  const covered = harness();
  const coveredController = loaded.create(covered.env);
  await park(coveredController);
  changes(covered.log)[0].resolve(200, feed(11, [item(A, 'upsert', true)]));
  await flush();
  covered.root.setAttribute('data-dashboard-covered');
  details(covered.log, A)[0].resolve(200, detailBody(A));
  await flush();
  assert.equal(covered.notes.length, 0);

  const hosted = harness();
  const hostedController = loaded.create(hosted.env);
  await park(hostedController);
  changes(hosted.log)[0].resolve(200, feed(11, [item(B, 'upsert', true)]));
  await flush();
  hosted.state.host = { v: 1, visible: false, intent: null, id: null };
  details(hosted.log, B)[0].resolve(200, detailBody(B));
  await flush();
  assert.equal(hosted.notes.length, 0);
});

test('a migrated owner card does not take the old browser path', async () => {
  // The card weekly_heads_up emits on notification/show, paired with one
  // /changes upsert for the same occurrence. The id is the history id; the
  // card key is the episode key. Either arrival order is one interruption.
  const owner = {
    app: 'journal',
    icon: 'bell',
    title: 'space is low',
    message: 'free some up',
    key: 'owner_notice:disk_low',
    action: '/app/health',
  };
  const cleared = {
    app: 'journal',
    icon: 'bell',
    title: 'space is back',
    message: 'there is room again',
    key: 'owner_notice:disk_low',
  };
  class LegacyNote {
    constructor(title, opts) {
      this.title = title;
      this.tag = opts.tag;
      this.closed = false;
      LegacyNote.made.push(this);
    }
    close() { this.closed = true; }
  }
  LegacyNote.made = [];
  LegacyNote.permission = 'granted';
  const previous = loaded.context.Notification;
  loaded.context.Notification = LegacyNote;
  loaded.window.Notification = LegacyNote;
  loaded.services.notifications._render = () => {};
  loaded.services.notifications._startDismissTimer = () => {};
  const messages = () => loaded.services.notifications.getHistory().map((row) => row.message);

  function showCard(card) {
    const before = messages();
    const made = LegacyNote.made.length;
    const id = loaded.services.notifications.show(card);
    assert.equal(id, null);
    assert.equal(LegacyNote.made.length, made);
    assert.deepEqual(messages(), before);
  }

  showCard(owner);
  const first = harness();
  await shown(first, loaded.create(first.env), [A]);
  assert.equal(first.notes.length, 1);
  assert.equal(first.notes[0].title, 'Notice');
  showCard(owner);
  assert.equal(first.notes.length, 1);
  assert.equal(LegacyNote.made.length, 0);

  const second = harness();
  await shown(second, loaded.create(second.env), [B]);
  showCard(owner);
  assert.equal(second.notes.length, 1);
  assert.ok(!messages().includes('free some up'));

  changes(second.log).at(-1).resolve(200, feed(12, [item(B, 'cancel', false)]));
  await flush();
  assert.equal(second.notes[0].closed, true);
  showCard(cleared);
  assert.ok(!messages().includes('there is room again'));
  assert.equal(LegacyNote.made.length, 0);

  loaded.services.notifications.show({ app: 'system', key: 'system-backup', title: 'Local', message: 'keep this' });
  assert.equal(LegacyNote.made.length, 1);
  assert.equal(LegacyNote.made[0].tag.startsWith('system-'), true);
  assert.equal(LegacyNote.made[0].closed, false);
  assert.ok(messages().includes('keep this'));

  loaded.context.Notification = previous;
  loaded.window.Notification = previous;
});

test('a thinking card keeps its action and skips the operating-system banner', () => {
  class LegacyNote {
    constructor(title, opts) {
      this.title = title;
      this.body = opts.body;
      this.tag = opts.tag;
      this.closed = false;
      LegacyNote.made.push(this);
    }
    close() { this.closed = true; }
  }
  LegacyNote.made = [];
  LegacyNote.permission = 'granted';
  const previous = loaded.context.Notification;
  loaded.context.Notification = LegacyNote;
  loaded.window.Notification = LegacyNote;
  const notes = loaded.services.notifications;
  notes._render = () => {};
  notes._startDismissTimer = () => {};
  const before = notes.getHistory().length;
  const activeBefore = notes.count();
  const card = {
    app: 'thinking',
    icon: 'eye',
    title: 'screen descriptions are waiting',
    message: 'your AI provider needs a key',
    key: 'observe.describe:provider_key_missing',
    action: '/app/thinking',
  };
  const id = notes.show(card);
  assert.equal(typeof id, 'number');
  assert.equal(LegacyNote.made.length, 0);
  assert.equal(notes.count(), activeBefore + 1);
  const row = notes.getHistory()[0];
  assert.equal(row.action, '/app/thinking');
  assert.equal(row.app, 'thinking');
  assert.equal(row.key, 'observe.describe:provider_key_missing');
  assert.ok(row.message);
  assert.equal(notes.show(card), id);
  assert.equal(LegacyNote.made.length, 0);
  assert.equal(notes.count(), activeBefore + 1);
  assert.equal(notes.getHistory().length, before + 1);

  notes.show({ app: 'system', key: 'system-unrelated', title: 'Local', message: 'keep this' });
  assert.equal(LegacyNote.made.length, 1);
  assert.equal(LegacyNote.made[0].title, 'Local');
  assert.equal(LegacyNote.made[0].body, 'keep this');
  assert.equal(LegacyNote.made[0].closed, false);

  loaded.context.Notification = previous;
  loaded.window.Notification = previous;
});

test('a persisted reconnect keeps the first snapshot revision', async () => {
  const h = harness();
  const controller = loaded.create(h.env);
  await shown(h, controller, [A, B]);
  assert.equal(h.notes.length, 2);
  h.win.dispatch('pagehide', { persisted: true });
  assert.equal(h.notes.filter((note) => note.closed).length, 0);
  h.state.listBody = {
    protocol_version: 1,
    generation: 'g1',
    revision: 11,
    cursor: 'later-page',
    items: [{ id: C, read: false, revision: 50, state: 'event' }],
  };
  h.win.dispatch('pageshow', { persisted: true });
  await flush();
  const missingA = details(h.log, A).filter((row) => row.resolve);
  const missingB = details(h.log, B).filter((row) => row.resolve);
  assert.ok(missingA.length >= 1);
  assert.ok(missingB.length >= 1);
  assert.equal(h.log.some((entry) => entry.url.includes('later-page')), false);
  missingA.at(-1).resolve(200, detailBody(A, { read: true }));
  missingB.at(-1).resolve(200, detailBody(B, { read: false }));
  await flush();
  const reconnect = changes(h.log).at(-1);
  assert.equal(queryOf(reconnect.url).get('since'), '11');
  assert.equal(queryOf(reconnect.url).get('generation'), 'g1');
  assert.equal(h.notes.find((note) => note.tag.endsWith(A)).closed, true);
  assert.equal(h.notes.find((note) => note.tag.endsWith(B)).closed, false);
  assert.equal(h.notes.length, 2);

  const failed = harness();
  const failedController = loaded.create(failed.env);
  await shown(failed, failedController, [B]);
  failed.win.dispatch('pagehide', { persisted: true });
  failed.state.listBody = { protocol_version: 1, generation: 'g1', revision: 11, items: [] };
  failed.win.dispatch('pageshow', { persisted: true });
  await flush();
  details(failed.log, B).at(-1).resolve(503, {});
  await flush();
  assert.equal(failed.notes[0].closed, false);
  assert.equal(queryOf(changes(failed.log).at(-1).url).get('since'), '11');
});

test('a second unlock does not route the same click', async () => {
  const broken = harness();
  const memory = loaded.create(broken.env);
  await shown(broken, memory, [A]);
  broken.sessionStorage.getItem = () => { throw new Error('blocked'); };
  broken.sessionStorage.setItem = () => { throw new Error('blocked'); };
  broken.sessionStorage.removeItem = () => { throw new Error('blocked'); };
  broken.root.setAttribute('data-dashboard-covered');
  broken.notes[0].onclick();
  assert.deepEqual(broken.location.assigned, []);
  broken.root.removeAttribute('data-dashboard-covered');
  assert.deepEqual(broken.location.assigned, ['/app/notifications/' + A]);
  broken.root.setAttribute('data-dashboard-covered');
  broken.root.removeAttribute('data-dashboard-covered');
  assert.deepEqual(broken.location.assigned, ['/app/notifications/' + A]);

  const box = memoryStorage();
  const sticky = harness({ sessionStorage: box });
  const removeItem = box.removeItem.bind(box);
  box.removeItem = (key) => {
    if (key === 'solstone:notice-alert-open') throw new Error('stuck');
    removeItem(key);
  };
  const stuck = loaded.create(sticky.env);
  await shown(sticky, stuck, [A]);
  sticky.root.setAttribute('data-dashboard-covered');
  sticky.notes[0].onclick();
  sticky.root.removeAttribute('data-dashboard-covered');
  assert.deepEqual(sticky.location.assigned, ['/app/notifications/' + A]);
  assert.equal(JSON.parse(box.getItem('solstone:notice-alert-open')).id, A);
  sticky.root.setAttribute('data-dashboard-covered');
  sticky.root.removeAttribute('data-dashboard-covered');
  assert.deepEqual(sticky.location.assigned, ['/app/notifications/' + A]);

  const bad = harness();
  const badController = loaded.create(bad.env);
  await shown(bad, badController, [A]);
  const waiting = harness();
  const waitingController = loaded.create(waiting.env);
  await shown(waiting, waitingController, [A]);
  waiting.win.dispatch('pagehide', { persisted: true });
  waiting.notes[0].onclick();
  assert.deepEqual(waiting.location.assigned, []);
  waiting.root.setAttribute('data-dashboard-covered');
  waiting.root.removeAttribute('data-dashboard-covered');
  assert.deepEqual(waiting.location.assigned, []);
  assert.equal(JSON.parse(waiting.sessionStorage.getItem('solstone:notice-alert-open')).id, A);

  bad.sessionStorage.setItem('solstone:notice-alert-open', JSON.stringify({ id: 'not-hex', generation: 'g1' }));
  bad.root.setAttribute('data-dashboard-covered');
  bad.root.removeAttribute('data-dashboard-covered');
  assert.deepEqual(bad.location.assigned, []);
  assert.equal(bad.sessionStorage.getItem('solstone:notice-alert-open'), null);
});

test('a stored click settles when the generation is known', async () => {
  const same = harness();
  const sameController = loaded.create(same.env);
  await shown(same, sameController, [A]);
  same.win.dispatch('pagehide', { persisted: true });
  same.notes[0].onclick();
  assert.deepEqual(same.location.assigned, []);
  await flush();
  same.win.dispatch('pageshow', { persisted: true });
  await flush();
  assert.deepEqual(same.location.assigned, ['/app/notifications/' + A]);
  assert.equal(same.sessionStorage.getItem('solstone:notice-alert-open'), null);
  same.root.setAttribute('data-dashboard-covered');
  same.root.removeAttribute('data-dashboard-covered');
  assert.deepEqual(same.location.assigned, ['/app/notifications/' + A]);

  const other = harness();
  const otherController = loaded.create(other.env);
  await shown(other, otherController, [A]);
  other.win.dispatch('pagehide', { persisted: true });
  other.notes[0].onclick();
  await flush();
  other.state.listBody = { protocol_version: 1, generation: 'g2', revision: 4 };
  other.win.dispatch('pageshow', { persisted: true });
  await flush();
  assert.deepEqual(other.location.assigned, []);
  assert.equal(other.sessionStorage.getItem('solstone:notice-alert-open'), null);

  const reset = harness();
  const resetController = loaded.create(reset.env);
  await shown(reset, resetController, [A]);
  reset.root.setAttribute('data-dashboard-covered');
  reset.notes[0].onclick();
  changes(reset.log).at(-1).resolve(200, { protocol_version: 1, generation: 'g2', revision: 4, reset: true, items: [] });
  await flush();
  assert.deepEqual(reset.location.assigned, []);
  assert.equal(reset.sessionStorage.getItem('solstone:notice-alert-open'), null);
});

test('a detail in flight rechecks the lease, permission, and generation', async () => {
  const revoked = harness();
  const revokedController = loaded.create(revoked.env);
  await park(revokedController);
  changes(revoked.log)[0].resolve(200, feed(11, [item(A, 'upsert', true)]));
  await flush();
  revoked.state.permission = 'denied';
  details(revoked.log, A)[0].resolve(200, detailBody(A));
  await flush();
  assert.equal(revoked.notes.length, 0);

  const lapsed = harness();
  const lapsedController = loaded.create(lapsed.env);
  await park(lapsedController);
  changes(lapsed.log)[0].resolve(200, feed(11, [item(A, 'upsert', true)]));
  await flush();
  lapsed.state.now = leaseOf(lapsed.localStorage).until;
  details(lapsed.log, A)[0].resolve(200, detailBody(A));
  await flush();
  assert.equal(lapsed.notes.length, 0);

  const moved = harness();
  const movedController = loaded.create(moved.env);
  await park(movedController);
  changes(moved.log)[0].resolve(200, feed(11, [item(A, 'upsert', true)]));
  await flush();
  changes(moved.log)[1].resolve(200, { protocol_version: 1, generation: 'g2', revision: 5, reset: false, items: [] });
  await flush();
  details(moved.log, A)[0].resolve(200, detailBody(A));
  await flush();
  assert.equal(moved.notes.length, 0);

  const blocked = harness();
  const blockedController = loaded.create(blocked.env);
  await park(blockedController);
  changes(blocked.log)[0].resolve(200, feed(11, [item(A, 'upsert', true)]));
  await flush();
  blocked.env.Notification = function () { throw new Error('blocked'); };
  details(blocked.log, A)[0].resolve(200, detailBody(A));
  await flush();
  assert.equal(blocked.notes.length, 0);
});

test('a transient failure retries once and a follower takes the lease', async () => {
  const offline = harness();
  const offlineController = loaded.create(offline.env);
  await park(offlineController);
  changes(offline.log)[0].reject(new Error('offline'));
  await flush();
  await flush();
  assert.equal(changes(offline.log).length, 1);
  assert.equal(offline.state.timers.length, 1);
  assert.equal(offline.state.timers[0].ms, 2000);
  const offlineLease = leaseOf(offline.localStorage).tab;
  offline.state.timers[0].fn();
  await flush();
  assert.equal(changes(offline.log).length, 2);
  assert.equal(queryOf(changes(offline.log)[1].url).get('since'), '10');
  assert.equal(leaseOf(offline.localStorage).tab, offlineLease);

  const cold = harness();
  cold.state.readyRejects = 1;
  await park(loaded.create(cold.env));
  assert.equal(changes(cold.log).length, 0);
  assert.equal(cold.localStorage.getItem('solstone:notice-alert-leader'), null);
  assert.equal(cold.state.timers.length, 1);
  assert.equal(cold.state.timers[0].ms, 2000);
  cold.state.timers[0].fn();
  await flush();
  assert.equal(changes(cold.log).length, 1);
  assert.equal(queryOf(changes(cold.log)[0].url).get('since'), '10');

  const unsupported = harness({ readyBody: { protocol_version: 0 } });
  await park(loaded.create(unsupported.env));
  assert.equal(changes(unsupported.log).length, 0);
  assert.equal(unsupported.state.timers.length, 0);
  assert.equal(unsupported.state.scheduleCalls, 0);

  const rejected = harness({ readyStatus: 401 });
  const rejectedController = loaded.create(rejected.env);
  await park(rejectedController);
  assert.equal(changes(rejected.log).length, 0);
  assert.equal(rejected.state.timers.length, 0);
  rejected.win.dispatch('pageshow', { persisted: true });
  await rejectedController.step();
  await flush();
  assert.equal(changes(rejected.log).length, 0);

  const storage = memoryStorage();
  const first = harness({ localStorage: storage, tab: 'tab-1' });
  const second = harness({ localStorage: storage, tab: 'tab-2' });
  const leader = loaded.create(first.env);
  const follower = loaded.create(second.env);
  await park(leader);
  await park(follower);
  assert.equal(changes(second.log).length, 0);
  assert.equal(second.state.timers.length, 1);
  assert.equal(second.state.timers[0].ms, leaseOf(storage).until - second.state.now);
  const armed = second.state.timers[0].fn;
  first.win.dispatch('pagehide', {});
  second.win.dispatch('storage', { key: 'solstone:notice-alert-leader' });
  await flush();
  assert.equal(changes(second.log).length, 1);
  assert.equal(leaseOf(storage).tab, 'tab-2');
  assert.equal(queryOf(changes(second.log)[0].url).get('since'), '10');
  armed();
  await flush();
  assert.equal(changes(second.log).length, 1);

  const later = memoryStorage();
  const aging = harness({ localStorage: later, tab: 'aging' });
  const waking = harness({ localStorage: later, tab: 'waking' });
  const agingController = loaded.create(aging.env);
  const wakingController = loaded.create(waking.env);
  await park(agingController);
  await park(wakingController);
  assert.equal(changes(waking.log).length, 0);
  const due = waking.state.timers[0].fn;
  waking.state.now = leaseOf(later).until;
  aging.state.now = waking.state.now;
  due();
  await flush();
  assert.equal(changes(waking.log).length, 1);
  assert.equal(leaseOf(later).tab, 'waking');
  waking.win.dispatch('pagehide', {});
  assert.equal(waking.state.timers.length, 0);
  const quiet = changes(waking.log).length;
  waking.win.dispatch('storage', { key: 'solstone:notice-alert-leader' });
  await flush();
  assert.equal(changes(waking.log).length, quiet);

  const fStore = memoryStorage();
  const fLead = harness({ localStorage: fStore, tab: 'f-lead' });
  const fFollow = harness({ localStorage: fStore, tab: 'f-follow' });
  await park(loaded.create(fLead.env));
  await park(loaded.create(fFollow.env));
  assert.equal(fFollow.state.timers.length, 1);
  const disarmedFn = fFollow.state.timers[0].fn;
  const fBefore = fFollow.log.length;
  fFollow.win.dispatch('pagehide', {});
  assert.equal(fFollow.state.timers.length, 0);
  fFollow.state.now = leaseOf(fStore).until + 1;
  disarmedFn();
  fFollow.win.dispatch('storage', { key: 'solstone:notice-alert-leader' });
  await flush();
  assert.equal(fFollow.log.length, fBefore);

  const stolenStore = memoryStorage();
  const stolen = harness({ localStorage: stolenStore, tab: 'tab-2' });
  const keep = stolenStore.setItem.bind(stolenStore);
  stolenStore.setItem = (key, value) => {
    if (key === 'solstone:notice-alert-leader') {
      const parsed = JSON.parse(value);
      if (parsed.tab === 'tab-2') {
        keep(key, JSON.stringify({ tab: 'tab-1', until: parsed.until }));
        return;
      }
    }
    keep(key, value);
  };
  await park(loaded.create(stolen.env));
  assert.equal(changes(stolen.log).length, 0);
  assert.equal(leaseOf(stolenStore).tab, 'tab-1');
  assert.equal(stolen.state.timers.length, 1);
  assert.equal(stolen.state.timers[0].ms, leaseOf(stolenStore).until - stolen.state.now);
});

test('a changes body that cannot be applied retries once', async () => {
  const badReset = harness();
  const resetController = loaded.create(badReset.env);
  await shown(badReset, resetController, [A]);
  const resetSince = queryOf(changes(badReset.log).at(-1).url).get('since');
  changes(badReset.log).at(-1).resolve(200, { protocol_version: 1, reset: true, items: [item(C, 'upsert', true)] });
  await flush();
  assert.equal(badReset.notes.filter((note) => !note.closed).length, 1);
  assert.equal(changes(badReset.log).length, 2);
  assert.equal(badReset.state.timers.length, 1);
  assert.equal(badReset.state.timers[0].ms, 2000);
  badReset.state.timers[0].fn();
  await flush();
  assert.equal(queryOf(changes(badReset.log).at(-1).url).get('since'), resetSince);

  const badGeneration = harness();
  const generationController = loaded.create(badGeneration.env);
  await park(generationController);
  changes(badGeneration.log)[0].resolve(200, {
    protocol_version: 1,
    generation: 5,
    revision: 11,
    reset: false,
    items: [item(A, 'upsert', true)],
  });
  await flush();
  assert.equal(badGeneration.notes.length, 0);
  assert.equal(changes(badGeneration.log).length, 1);
  assert.equal(badGeneration.state.timers.length, 1);
  badGeneration.state.timers[0].fn();
  await flush();
  assert.equal(queryOf(changes(badGeneration.log)[1].url).get('since'), '10');
  assert.equal(queryOf(changes(badGeneration.log)[1].url).get('generation'), 'g1');
});

test('a grant starts the presenter once', async () => {
  const fresh = loadCreate();
  const urls = [];
  fresh.window.fetch = (url) => {
    urls.push(String(url));
    if (String(url).includes('/app/notifications/ready.json')) {
      return Promise.resolve(response(200, { protocol_version: 1 }));
    }
    if (String(url).startsWith('/api/notifications?')) {
      return Promise.resolve(response(200, { protocol_version: 1, generation: 'g1', revision: 10, items: [] }));
    }
    return new Promise(() => {});
  };
  let permission = 'default';
  let asked = 0;
  class Grant {
    static get permission() { return permission; }
    static requestPermission() {
      asked += 1;
      permission = 'granted';
      return Promise.resolve('granted');
    }
  }
  fresh.context.Notification = Grant;
  fresh.window.Notification = Grant;
  const state = await fresh.services.requestNotificationPermission();
  assert.equal(state, 'granted');
  assert.equal(asked, 1);
  await flush();
  assert.equal(urls.filter((url) => url.includes('ready.json')).length, 1);
  permission = 'granted';
  await fresh.services.requestNotificationPermission();
  fresh.services.noticeAlerts.install();
  await flush();
  assert.equal(asked, 1);
  assert.equal(urls.filter((url) => url.includes('ready.json')).length, 1);

  const overlap = loadCreate();
  const overlapUrls = [];
  overlap.window.fetch = (url) => {
    overlapUrls.push(String(url));
    if (String(url).includes('/app/notifications/ready.json')) {
      return Promise.resolve(response(200, { protocol_version: 1 }));
    }
    if (String(url).startsWith('/api/notifications?')) {
      return Promise.resolve(response(200, { protocol_version: 1, generation: 'g1', revision: 10, items: [] }));
    }
    return new Promise(() => {});
  };
  let overlapPermission = 'default';
  let overlapAsked = 0;
  let finishGrant = null;
  class OverlapGrant {
    static get permission() { return overlapPermission; }
    static requestPermission() {
      overlapAsked += 1;
      return new Promise((resolve) => { finishGrant = resolve; });
    }
  }
  overlap.context.Notification = OverlapGrant;
  overlap.window.Notification = OverlapGrant;
  const firstGrant = overlap.services.requestNotificationPermission();
  const secondGrant = overlap.services.requestNotificationPermission();
  assert.equal(overlapAsked, 1);
  overlapPermission = 'granted';
  finishGrant('granted');
  assert.deepEqual(await Promise.all([firstGrant, secondGrant]), ['granted', 'granted']);
  await flush();
  assert.equal(overlapAsked, 1);
  assert.equal(overlapUrls.filter((url) => url.includes('ready.json')).length, 1);
  await overlap.services.requestNotificationPermission();
  overlap.services.noticeAlerts.install();
  await flush();
  assert.equal(overlapAsked, 1);
  assert.equal(overlapUrls.filter((url) => url.includes('ready.json')).length, 1);

  const denied = loadCreate();
  const deniedUrls = [];
  denied.window.fetch = (url) => {
    deniedUrls.push(String(url));
    return Promise.resolve(response(200, {}));
  };
  class Deny {
    static permission = 'default';
    static requestPermission() {
      this.permission = 'denied';
      return Promise.resolve('denied');
    }
  }
  denied.context.Notification = Deny;
  denied.window.Notification = Deny;
  assert.equal(await denied.services.requestNotificationPermission(), 'denied');
  await flush();
  assert.equal(deniedUrls.length, 0);
});

test('loading app.js without Notification does not fetch', async () => {
  assert.equal(loaded.fetches.length, 0);
  assert.equal(typeof loaded.create, 'function');
});

test('a same-generation reset keeps the unread notice and a stale detail does not post', async () => {
  const h = harness();
  const controller = loaded.create(h.env);
  await shown(h, controller, [A, B]);
  h.root.setAttribute('data-dashboard-covered');
  h.notes.find((note) => note.tag.endsWith(B)).onclick();
  h.state.listBody = feed(19, [{ id: A, read: true, state: 'event' }]);
  changes(h.log).at(-1).resolve(200, feed(18, [], { reset: true }));
  await flush();
  for (const request of details(h.log, B).slice(1)) {
    request.resolve(200, { ...detailBody(B, { state: 'event' }), generation: 'g1', revision: 19 });
  }
  await flush();
  h.root.removeAttribute('data-dashboard-covered');
  await flush();
  assert.equal(h.notes[0].closed, true);
  assert.equal(h.notes[1].closed, false);
  assert.deepEqual(h.location.assigned, ['/app/notifications/' + B]);

  const other = harness();
  const second = loaded.create(other.env);
  await park(second);
  changes(other.log)[0].resolve(200, feed(11, [item(A, 'upsert', true), item(B, 'upsert', true)]));
  await flush();
  details(other.log, A)[0].resolve(200, { ...detailBody(A, { state: 'event' }), generation: 'g2', revision: 1 });
  details(other.log, B)[0].resolve(200, { ...detailBody(B, { state: 'withdrawn' }), generation: 'g1', revision: 12 });
  await flush();
  assert.deepEqual(other.notes.map((note) => note.tag), []);
});

test('a same-generation snapshot stops on rejection and retries a failed list', async () => {
  for (const status of [401, 403, 404]) {
    const denied = harness();
    const deniedController = loaded.create(denied.env);
    await shown(denied, deniedController, [A]);
    denied.root.setAttribute('data-dashboard-covered');
    denied.notes[0].onclick();
    denied.state.listStatus = status;
    const before = changes(denied.log).length;
    changes(denied.log).at(-1).resolve(200, feed(18, [], { reset: true }));
    await flush();
    assert.equal(denied.notes[0].closed, true);
    assert.equal(denied.sessionStorage.getItem('solstone:notice-alert-open'), null);
    assert.deepEqual(denied.location.assigned, []);
    assert.equal(denied.state.timers.length, 0);
    assert.equal(changes(denied.log).length, before);
    denied.root.removeAttribute('data-dashboard-covered');
    await deniedController.step();
    await flush();
    assert.equal(changes(denied.log).length, before);
    assert.deepEqual(denied.location.assigned, []);
  }

  const offline = harness();
  const offlineController = loaded.create(offline.env);
  await shown(offline, offlineController, [A]);
  offline.state.listRejects = 1;
  const offlineBefore = changes(offline.log).length;
  changes(offline.log).at(-1).resolve(200, feed(18, [], { reset: true }));
  await flush();
  assert.equal(offline.notes[0].closed, false);
  assert.equal(changes(offline.log).length, offlineBefore);
  assert.equal(offline.state.timers.length, 1);
  assert.equal(offline.state.timers[0].ms, 2000);
  assert.equal(leaseOf(offline.localStorage).tab, 'tab-1');
  offline.state.listBody = feed(19, [{ id: A, read: true, state: 'event' }]);
  offline.state.timers[0].fn();
  await flush();
  assert.equal(offline.notes[0].closed, true);
  assert.equal(queryOf(changes(offline.log).at(-1).url).get('since'), '19');

  const retry = harness();
  const retryController = loaded.create(retry.env);
  await shown(retry, retryController, [A]);
  retry.state.listStatus = 503;
  const retryBefore = changes(retry.log).length;
  changes(retry.log).at(-1).resolve(200, feed(18, [], { reset: true }));
  await flush();
  assert.equal(retry.notes[0].closed, false);
  assert.equal(changes(retry.log).length, retryBefore);
  assert.equal(retry.state.timers.length, 1);
  assert.equal(retry.state.timers[0].ms, 2000);
  retry.state.listStatus = 200;
  retry.state.listBody = feed(19, [{ id: A, read: true, state: 'event' }]);
  retry.state.timers[0].fn();
  await flush();
  assert.equal(retry.notes[0].closed, true);
  assert.equal(queryOf(changes(retry.log).at(-1).url).get('since'), '19');
  assert.equal(queryOf(changes(retry.log).at(-1).url).get('generation'), 'g1');
});

test('a same-generation snapshot settles before the next wait', async () => {
  const h = harness();
  const controller = loaded.create(h.env);
  await shown(h, controller, [A, B]);
  h.root.setAttribute('data-dashboard-covered');
  h.notes.find((note) => note.tag.endsWith(B)).onclick();
  h.state.deferList = true;
  const before = changes(h.log).length;
  changes(h.log).at(-1).resolve(200, feed(18, [], { reset: true }));
  await flush();
  assert.equal(changes(h.log).length, before);
  lists(h.log).at(-1).resolve(200, feed(12, [{ id: A, read: true, state: 'event' }]));
  await flush();
  assert.equal(changes(h.log).length, before);
  assert.equal(h.notes[0].closed, false);
  assert.equal(h.notes[1].closed, false);
  assert.ok(h.sessionStorage.getItem('solstone:notice-alert-open'));
  assert.equal(h.state.timers.length, 1);
  assert.equal(h.state.timers[0].ms, 2000);
  h.state.deferList = false;
  h.state.listBody = feed(19, [{ id: A, read: true, state: 'event' }]);
  h.state.timers[0].fn();
  await flush();
  for (const request of details(h.log, B).slice(1)) {
    request.resolve(200, detailBody(B, { state: 'event' }));
  }
  await flush();
  assert.equal(h.notes[0].closed, true);
  assert.equal(h.notes[1].closed, false);
  assert.equal(queryOf(changes(h.log).at(-1).url).get('since'), '19');
  assert.equal(queryOf(changes(h.log).at(-1).url).get('generation'), 'g1');
  h.root.removeAttribute('data-dashboard-covered');
  await flush();
  assert.deepEqual(h.location.assigned, ['/app/notifications/' + B]);

  const moved = harness();
  const movedController = loaded.create(moved.env);
  await shown(moved, movedController, [A]);
  moved.root.setAttribute('data-dashboard-covered');
  moved.notes[0].onclick();
  moved.state.deferList = true;
  const movedBefore = changes(moved.log).length;
  changes(moved.log).at(-1).resolve(200, feed(18, [], { reset: true }));
  await flush();
  assert.equal(changes(moved.log).length, movedBefore);
  lists(moved.log).at(-1).resolve(200, { protocol_version: 1, generation: 'g2', revision: 4, items: [] });
  await flush();
  assert.equal(moved.notes[0].closed, true);
  assert.equal(moved.sessionStorage.getItem('solstone:notice-alert-open'), null);
  assert.deepEqual(moved.location.assigned, []);
  assert.equal(queryOf(changes(moved.log).at(-1).url).get('generation'), 'g2');
  assert.equal(queryOf(changes(moved.log).at(-1).url).get('since'), '4');
  moved.root.removeAttribute('data-dashboard-covered');
  await flush();
  assert.deepEqual(moved.location.assigned, []);

  const revoked = harness();
  const revokedController = loaded.create(revoked.env);
  await shown(revoked, revokedController, [A]);
  revoked.root.setAttribute('data-dashboard-covered');
  revoked.notes[0].onclick();
  revoked.state.deferList = true;
  const revokedBefore = changes(revoked.log).length;
  changes(revoked.log).at(-1).resolve(200, feed(18, [], { reset: true }));
  await flush();
  assert.equal(changes(revoked.log).length, revokedBefore);
  revoked.state.permission = 'denied';
  lists(revoked.log).at(-1).resolve(200, feed(19, [{ id: A, read: false, state: 'event' }]));
  await flush();
  assert.equal(revoked.notes[0].closed, true);
  assert.equal(revoked.sessionStorage.getItem('solstone:notice-alert-open'), null);
  assert.equal(changes(revoked.log).length, revokedBefore);
  assert.equal(revoked.state.timers.length, 0);
  revoked.root.removeAttribute('data-dashboard-covered');
  await revokedController.step();
  await flush();
  assert.deepEqual(revoked.location.assigned, []);
  assert.equal(changes(revoked.log).length, revokedBefore);

  const lapsed = harness();
  const lapsedController = loaded.create(lapsed.env);
  await shown(lapsed, lapsedController, [A]);
  lapsed.root.setAttribute('data-dashboard-covered');
  lapsed.notes[0].onclick();
  lapsed.state.deferList = true;
  const lapsedBefore = changes(lapsed.log).length;
  changes(lapsed.log).at(-1).resolve(200, feed(18, [], { reset: true }));
  await flush();
  lapsed.state.now = leaseOf(lapsed.localStorage).until;
  lists(lapsed.log).at(-1).resolve(200, feed(19, [{ id: A, read: true, state: 'event' }]));
  await flush();
  assert.equal(lapsed.notes[0].closed, true);
  assert.equal(changes(lapsed.log).length, lapsedBefore);
  assert.deepEqual(lapsed.location.assigned, []);
  assert.equal(lapsed.state.timers.length, 1);
  assert.equal(lapsed.state.timers[0].ms, 0);
});

test('a thrown snapshot read and an uncover during it do not resume the reset', async () => {
  const lapsed = harness();
  const lapsedController = loaded.create(lapsed.env);
  await shown(lapsed, lapsedController, [A]);
  lapsed.root.setAttribute('data-dashboard-covered');
  lapsed.notes[0].onclick();
  lapsed.state.deferList = true;
  const lapsedBefore = changes(lapsed.log).length;
  changes(lapsed.log).at(-1).resolve(200, feed(18, [], { reset: true }));
  await flush();
  lapsed.state.now = leaseOf(lapsed.localStorage).until;
  lapsed.root.removeAttribute('data-dashboard-covered');
  assert.deepEqual(lapsed.location.assigned, []);
  assert.ok(lapsed.sessionStorage.getItem('solstone:notice-alert-open'));
  lists(lapsed.log).at(-1).reject();
  await flush();
  assert.equal(lapsed.notes[0].closed, true);
  assert.equal(changes(lapsed.log).length, lapsedBefore);
  assert.deepEqual(lapsed.location.assigned, []);
  assert.equal(lapsed.state.timers.length, 1);
  assert.equal(lapsed.state.timers[0].ms, 0);
  lapsed.state.deferList = false;
  lapsed.state.listBody = { protocol_version: 1, generation: 'g1', revision: 25, items: [] };
  lapsed.state.timers[0].fn();
  await flush();
  assert.equal(queryOf(changes(lapsed.log).at(-1).url).get('since'), '25');
  assert.ok(!changes(lapsed.log).some((row) => queryOf(row.url).get('since') === '18'));

  const revoked = harness();
  const revokedController = loaded.create(revoked.env);
  await shown(revoked, revokedController, [A]);
  revoked.root.setAttribute('data-dashboard-covered');
  revoked.notes[0].onclick();
  revoked.state.deferList = true;
  const revokedBefore = changes(revoked.log).length;
  changes(revoked.log).at(-1).resolve(200, feed(18, [], { reset: true }));
  await flush();
  revoked.state.permission = 'denied';
  revoked.root.removeAttribute('data-dashboard-covered');
  await flush();
  assert.deepEqual(revoked.location.assigned, []);
  assert.equal(revoked.sessionStorage.getItem('solstone:notice-alert-open'), null);
  assert.equal(revoked.notes[0].closed, true);
  assert.equal(revoked.state.timers.length, 0);
  lists(revoked.log).at(-1).reject();
  await revokedController.step();
  await flush();
  assert.equal(changes(revoked.log).length, revokedBefore);
  assert.deepEqual(revoked.location.assigned, []);

  const hosted = harness();
  const hostedController = loaded.create(hosted.env);
  await shown(hosted, hostedController, [A]);
  hosted.root.setAttribute('data-dashboard-covered');
  hosted.notes[0].onclick();
  hosted.state.deferList = true;
  const hostedBefore = changes(hosted.log).length;
  changes(hosted.log).at(-1).resolve(200, feed(18, [], { reset: true }));
  await flush();
  hosted.state.host = {};
  hosted.root.removeAttribute('data-dashboard-covered');
  await flush();
  assert.deepEqual(hosted.location.assigned, []);
  assert.equal(hosted.sessionStorage.getItem('solstone:notice-alert-open'), null);
  assert.equal(hosted.notes[0].closed, true);
  lists(hosted.log).at(-1).resolve(200, feed(19, [{ id: A, read: false, state: 'event' }]));
  await hostedController.step();
  await flush();
  assert.equal(changes(hosted.log).length, hostedBefore);
  assert.deepEqual(hosted.location.assigned, []);
});

test('a same-generation reset drops an in-flight show once the snapshot has read it', async () => {
  const h = harness();
  const controller = loaded.create(h.env);
  await park(controller);
  changes(h.log)[0].resolve(200, feed(11, [item(A, 'upsert', true)]));
  await flush();
  const delayed = details(h.log, A).at(-1);
  assert.ok(delayed);
  h.state.listBody = feed(22, [{ id: A, read: true, state: 'event' }]);
  changes(h.log).at(-1).resolve(200, feed(21, [], { reset: true }));
  await flush();
  assert.equal(queryOf(changes(h.log).at(-1).url).get('since'), '22');
  delayed.resolve(200, { ...detailBody(A, { state: 'event' }), revision: 11 });
  await flush();
  assert.deepEqual(h.notes.map((note) => note.tag), []);
});

test('a local test shows one banner from that history item', async () => {
  let noteAsked = 0;
  class LegacyNote {
    constructor(title, opts) {
      this.title = title;
      this.body = opts.body;
      this.tag = opts.tag;
      this.onclick = null;
      LegacyNote.made.push(this);
    }
    close() { this.closed = true; }
  }
  LegacyNote.made = [];
  LegacyNote.permission = 'granted';
  LegacyNote.requestPermission = async () => {
    noteAsked += 1;
    return 'granted';
  };
  const previous = loaded.context.Notification;
  const previousFetch = loaded.window.fetch;
  const previousHasAttr = loaded.window.document.documentElement.hasAttribute;
  let coveredAttr = false;
  loaded.window.document.documentElement.hasAttribute = (name) => name === 'data-dashboard-covered' && coveredAttr;
  loaded.context.Notification = LegacyNote;
  loaded.window.Notification = LegacyNote;
  const assigned = [];
  loaded.window.location.assign = (path) => assigned.push(path);
  const calls = [];
  loaded.window.fetch = async (url, opts) => {
    calls.push({
      url,
      method: opts && opts.method,
      credentials: opts && opts.credentials,
      cache: opts && opts.cache,
    });
    return response(200, {
      protocol_version: 1,
      generation: 'g1',
      item: {
        id: A,
        kind: 'test',
        title: 'solstone',
        body: 'test notification from your journal.',
        state: 'event',
        read: false,
      },
    });
  };
  let asked = 0;
  const ask = loaded.services.requestNotificationPermission;
  loaded.services.requestNotificationPermission = async () => {
    asked += 1;
    return 'granted';
  };
  const delivered = [];
  try {
    await loaded.services.notifications.presentTest({ id: A });
    throw new Error('after');
  } catch (error) {
    assert.equal(error.message, 'after');
  }
  delivered.push(...LegacyNote.made);
  assert.equal(delivered.length, 1);
  assert.equal(delivered[0].title, 'solstone');
  assert.equal(delivered[0].body, 'test notification from your journal.');
  assert.equal(delivered[0].tag, 'solstone-notice-test:' + A);
  assert.deepEqual(calls, [{
    url: '/api/notifications/' + A,
    method: 'GET',
    credentials: 'same-origin',
    cache: 'no-store',
  }]);
  let focused = 0;
  loaded.window.focus = () => { focused += 1; };
  delivered[0].onclick();
  delivered[0].onclick();
  assert.deepEqual(assigned, ['/app/notifications/' + A]);
  assert.equal(focused, 1);
  await loaded.services.notifications.presentTest({ id: A });
  assert.equal(LegacyNote.made.length, 1);
  assert.equal(calls.length, 1);
  assert.equal(asked, 0);
  assert.equal(noteAsked, 0);

  LegacyNote.permission = 'default';
  await loaded.services.notifications.presentTest({ id: B });
  assert.equal(calls.length, 1);
  assert.equal(LegacyNote.made.length, 1);
  assert.equal(asked, 0);
  assert.equal(noteAsked, 0);

  LegacyNote.permission = 'denied';
  await loaded.services.notifications.presentTest({ id: B });
  assert.equal(calls.length, 1);
  assert.equal(LegacyNote.made.length, 1);
  assert.equal(asked, 0);
  assert.equal(noteAsked, 0);

  LegacyNote.permission = 'granted';
  loaded.window.solDashboardLock = { covered: true };
  await loaded.services.notifications.presentTest({ id: B });
  assert.equal(calls.length, 1);
  loaded.window.solDashboardLock = { covered: false };

  coveredAttr = true;
  await loaded.services.notifications.presentTest({ id: B });
  assert.equal(calls.length, 1);
  coveredAttr = false;

  loaded.window.__solstoneNoticeHost = { v: 1, visible: true, intent: null, id: null };
  await loaded.services.notifications.presentTest({ id: B });
  assert.equal(calls.length, 1);
  delete loaded.window.__solstoneNoticeHost;

  const failed = [];
  loaded.window.fetch = async (url) => {
    failed.push(url);
    return response(500, {});
  };
  await loaded.services.notifications.presentTest({ id: C });
  await loaded.services.notifications.presentTest({ id: C });
  assert.deepEqual(failed, ['/api/notifications/' + C]);
  assert.equal(LegacyNote.made.length, 1);

  const D = 'd'.repeat(32);
  loaded.window.fetch = async () => response(200, {
    protocol_version: 1,
    item: { id: D, kind: 'test', title: 'solstone', body: 'test notification from your journal.' },
  });
  await loaded.services.notifications.presentTest({ id: D });
  assert.equal(LegacyNote.made.length, 2);
  const beforeCover = assigned.length;
  loaded.window.solDashboardLock = { covered: true };
  LegacyNote.made[1].onclick();
  assert.equal(assigned.length, beforeCover);
  loaded.window.solDashboardLock = { covered: false };
  LegacyNote.permission = 'default';
  LegacyNote.made[1].onclick();
  assert.equal(assigned.length, beforeCover);
  LegacyNote.permission = 'denied';
  LegacyNote.made[1].onclick();
  assert.equal(assigned.length, beforeCover);
  LegacyNote.permission = 'granted';
  LegacyNote.made[1].onclick();
  LegacyNote.made[1].onclick();
  assert.deepEqual(assigned.slice(beforeCover), ['/app/notifications/' + D]);
  assert.equal(asked, 0);
  assert.equal(noteAsked, 0);

  const E = 'e'.repeat(32);
  loaded.window.fetch = async () => response(200, {
    protocol_version: 2,
    item: { id: E, kind: 'test', title: 'solstone', body: 'test notification from your journal.' },
  });
  await loaded.services.notifications.presentTest({ id: E });
  assert.equal(LegacyNote.made.length, 2);

  const F = 'f'.repeat(32);
  let finishFetch;
  loaded.window.fetch = () => new Promise((resolve) => {
    finishFetch = () => resolve(response(200, {
      protocol_version: 1,
      item: { id: F, kind: 'test', title: 'solstone', body: 'test notification from your journal.' },
    }));
  });
  const pending = loaded.services.notifications.presentTest({ id: F });
  loaded.window.solDashboardLock = { covered: true };
  finishFetch();
  await pending;
  assert.equal(LegacyNote.made.length, 2);
  loaded.window.solDashboardLock = { covered: false };

  const G = '1'.repeat(32);
  let finishHostFetch;
  loaded.window.fetch = () => new Promise((resolve) => {
    finishHostFetch = () => resolve(response(200, {
      protocol_version: 1,
      item: { id: G, kind: 'test', title: 'solstone', body: 'test notification from your journal.' },
    }));
  });
  const pendingHost = loaded.services.notifications.presentTest({ id: G });
  loaded.window.__solstoneNoticeHost = { v: 1, visible: true, intent: null, id: null };
  finishHostFetch();
  await pendingHost;
  assert.equal(LegacyNote.made.length, 2);
  delete loaded.window.__solstoneNoticeHost;

  const other = harness();
  const otherController = loaded.create(other.env);
  await park(otherController);
  changes(other.log)[0].resolve(200, feed(11, [item(A, 'upsert', false)]));
  await flush();
  assert.equal(other.notes.length, 0);

  loaded.services.requestNotificationPermission = ask;
  loaded.context.Notification = previous;
  loaded.window.Notification = previous;
  loaded.window.fetch = previousFetch;
  loaded.window.document.documentElement.hasAttribute = previousHasAttr;
  delete loaded.window.solDashboardLock;
  delete loaded.window.__solstoneNoticeHost;
});

test('probe, lease expiry between waits, ready order, reject-after-lapse, and resolved reconnect close cleanly', async () => {
  // 1. pagehide({ persisted: true }) while probe() list GET is in flight cannot restore cursor.
  const p = harness();
  p.state.deferList = true;
  const pCtrl = loaded.create(p.env);
  void pCtrl.step();
  await flush();
  assert.equal(lists(p.log).length, 1);
  const staleList = lists(p.log)[0];
  p.win.dispatch('pagehide', { persisted: true });
  staleList.resolve(200, { protocol_version: 1, generation: 'g1', revision: 10, items: [] });
  await flush();
  assert.equal(changes(p.log).length, 0);
  p.state.deferList = false;
  p.state.listBody = { protocol_version: 1, generation: 'g1', revision: 15, items: [] };
  p.win.dispatch('pageshow', { persisted: true });
  await flush();
  assert.equal(lists(p.log).length, 2);
  assert.equal(changes(p.log).length, 1);
  assert.equal(queryOf(changes(p.log)[0].url).get('since'), '15');

  // 2. Permission leaving granted during probe() or during a 503 /changes wait halts without starting a wait or arming retry.
  const deniedProbe = harness();
  deniedProbe.state.deferList = true;
  const dpCtrl = loaded.create(deniedProbe.env);
  void dpCtrl.step();
  await flush();
  deniedProbe.state.permission = 'denied';
  lists(deniedProbe.log)[0].resolve(200, { protocol_version: 1, generation: 'g1', revision: 10, items: [] });
  await flush();
  assert.equal(changes(deniedProbe.log).length, 0);
  assert.equal(deniedProbe.state.timers.length, 0);

  const deniedWait = harness();
  const dwCtrl = loaded.create(deniedWait.env);
  await shown(deniedWait, dwCtrl, [A]);
  assert.equal(deniedWait.notes.length, 1);
  deniedWait.state.permission = 'denied';
  changes(deniedWait.log).at(-1).resolve(503, {});
  await flush();
  assert.equal(deniedWait.notes[0].closed, true);
  assert.equal(deniedWait.state.timers.length, 0);
  assert.equal(leaseOf(deniedWait.localStorage), null);

  // 3. Lease expiring while armed on retry closes owned notices and re-probes instead of reusing pre-lapse since.
  const exp = harness();
  const expCtrl = loaded.create(exp.env);
  await shown(exp, expCtrl, [A]);
  assert.equal(exp.notes[0].closed, false);
  changes(exp.log).at(-1).resolve(503, {});
  await flush();
  assert.equal(exp.state.timers.length, 1);
  const retryFn = exp.state.timers[0].fn;
  exp.state.now = leaseOf(exp.localStorage).until + 1;
  exp.state.listBody = { protocol_version: 1, generation: 'g1', revision: 20, items: [] };
  const listsBefore = lists(exp.log).length;
  retryFn();
  await flush();
  assert.equal(exp.notes[0].closed, true);
  assert.equal(lists(exp.log).length, listsBefore + 1);
  assert.equal(queryOf(changes(exp.log).at(-1).url).get('since'), '20');

  // 4. Losing writeLease readback race on persisted pageshow closes persisted handles.
  const loseStore = memoryStorage();
  const loser = harness({ localStorage: loseStore, tab: 'loser' });
  const loserCtrl = loaded.create(loser.env);
  await shown(loser, loserCtrl, [A]);
  loser.win.dispatch('pagehide', { persisted: true });
  assert.equal(loser.notes[0].closed, false);
  const origSet = loseStore.setItem.bind(loseStore);
  loseStore.setItem = (k, v) => {
    if (k === 'solstone:notice-alert-leader') {
      const parsed = JSON.parse(v);
      origSet(k, JSON.stringify({ tab: 'other-tab', until: parsed.until }));
      return;
    }
    origSet(k, v);
  };
  loser.win.dispatch('pageshow', { persisted: true });
  await flush();
  assert.equal(loser.notes[0].closed, true);

  // 5. ready.json 404 or non-v1 never fetches /api/notifications?limit=1 and schedules no retry.
  const notReady = harness({ readyStatus: 404 });
  await park(loaded.create(notReady.env));
  assert.equal(lists(notReady.log).length, 0);
  assert.equal(changes(notReady.log).length, 0);
  assert.equal(notReady.state.timers.length, 0);

  const badVer = harness({ readyBody: { protocol_version: 0 }, listStatus: 503 });
  await park(loaded.create(badVer.env));
  assert.equal(lists(badVer.log).length, 0);
  assert.equal(changes(badVer.log).length, 0);
  assert.equal(badVer.state.timers.length, 0);

  // 6. reconcileSameGeneration 401/403/404 after lease expiry halts and clears stored click.
  const rej = harness();
  const rejCtrl = loaded.create(rej.env);
  await shown(rej, rejCtrl, [A]);
  rej.root.setAttribute('data-dashboard-covered', '');
  rej.notes[0].onclick();
  assert.ok(rej.sessionStorage.getItem('solstone:notice-alert-open'));
  rej.state.deferList = true;
  changes(rej.log).at(-1).resolve(200, feed(12, [], { reset: true }));
  await flush();
  rej.state.now = leaseOf(rej.localStorage).until + 1;
  lists(rej.log).at(-1).resolve(403, {});
  await flush();
  assert.equal(rej.sessionStorage.getItem('solstone:notice-alert-open'), null);
  assert.equal(rej.state.timers.length, 0);

  // 7. releaseLease tolerates throwing localStorage.removeItem during pagehide.
  const rmThrowStore = memoryStorage();
  const rmThrow = harness({ localStorage: rmThrowStore });
  const rmCtrl = loaded.create(rmThrow.env);
  await park(rmCtrl);
  rmThrowStore.removeItem = () => { throw new Error('storage blocked'); };
  assert.doesNotThrow(() => rmThrow.win.dispatch('pagehide', {}));

  // 8. Reconnect closes a resolved notice whose cancel was missed during persisted pagehide.
  const resH = harness();
  const resCtrl = loaded.create(resH.env);
  await shown(resH, resCtrl, [A]);
  resH.win.dispatch('pagehide', { persisted: true });
  resH.state.listBody = {
    protocol_version: 1,
    generation: 'g1',
    revision: 13,
    items: [{ id: A, read: false, state: 'resolved' }],
  };
  resH.win.dispatch('pageshow', { persisted: true });
  await flush();
  assert.equal(resH.notes[0].closed, true);

  // 9. A lease storage event during probe() cannot bypass 503 retry backoff or re-probe an unsupported list.
  const sto503 = harness();
  sto503.state.deferList = true;
  const sto503Ctrl = loaded.create(sto503.env);
  void sto503Ctrl.step();
  await flush();
  sto503.win.dispatch('storage', { key: 'solstone:notice-alert-leader' });
  lists(sto503.log)[0].resolve(200, { protocol_version: 1, generation: 'g1', revision: 10, items: [] });
  await flush();
  assert.equal(changes(sto503.log).length, 1);
  assert.equal(sto503.state.timers.length, 0);
  changes(sto503.log)[0].resolve(503, {});
  await flush();
  assert.equal(changes(sto503.log).length, 1);
  assert.equal(sto503.state.timers.length, 1);
  sto503.state.timers[0].fn();
  await flush();
  assert.equal(changes(sto503.log).length, 2);
  assert.equal(sto503.state.timers.length, 0);

  const stoUnsup = harness();
  stoUnsup.state.deferList = true;
  const stoUnsupCtrl = loaded.create(stoUnsup.env);
  void stoUnsupCtrl.step();
  await flush();
  stoUnsup.win.dispatch('storage', { key: 'solstone:notice-alert-leader' });
  lists(stoUnsup.log)[0].resolve(200, { protocol_version: 2, generation: 'g1', revision: 10, items: [] });
  await flush();
  assert.equal(lists(stoUnsup.log).length, 1);
  assert.equal(changes(stoUnsup.log).length, 0);
  assert.equal(stoUnsup.state.timers.length, 0);

  // 10. A covered persisted pageshow into a new generation discards the mismatched stored click immediately.
  const covGen = harness();
  const covGenCtrl = loaded.create(covGen.env);
  await shown(covGen, covGenCtrl, [A]);
  covGen.root.setAttribute('data-dashboard-covered', '');
  covGen.notes[0].onclick();
  assert.ok(covGen.sessionStorage.getItem('solstone:notice-alert-open'));
  covGen.win.dispatch('pagehide', { persisted: true });
  covGen.state.listBody = { protocol_version: 1, generation: 'g2', revision: 1, items: [] };
  covGen.win.dispatch('pageshow', { persisted: true });
  await flush();
  assert.equal(covGen.notes[0].closed, true);
  assert.equal(covGen.sessionStorage.getItem('solstone:notice-alert-open'), null);
  covGen.root.removeAttribute('data-dashboard-covered');
  await flush();
  assert.deepEqual(covGen.location.assigned, []);
});

(async () => {
  let passed = 0;
  for (const [name, fn] of tests) {
    try {
      await fn();
    } catch (error) {
      console.error('FAIL ' + name);
      console.error(error);
      process.exit(1);
    }
    passed += 1;
  }
  console.log('DOM CASES: ' + passed + ' passed');
})();
