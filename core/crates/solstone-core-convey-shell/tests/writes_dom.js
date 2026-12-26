// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// What a view may say about a change it sent, over a journal that can save it
// and then lose the reply, answer with an error, or finish late. The journal
// here keeps its own count of what was committed: that, not the page, is what
// says a change happened once. The page is the shell's own api.js, store.js
// and views.js, on a simulated clock.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');
const ORIGIN = 'http://journal.test';
const ITEM = '/app/things/api/one';

async function flush() {
  for (let i = 0; i < 25; i += 1) await new Promise((resolve) => setImmediate(resolve));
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
    // Time that passes with the page too busy for its timers.
    skip(ms) { now += ms; },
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
        now = Math.max(now, timer.at);
        if (timer.every) timer.at += timer.every;
        else timers.delete(id);
        timer.fn();
      }
      now = end;
      await flush();
    },
  };
}

// A journal holding one value. `commits` is every change it made, in order.
function makeJournal() {
  const journal = {
    value: 'old',
    commits: [],
    reads: 0,
    accessReads: 0,
    writes: 0,
    up: true,
    // What happens to the next change: see `answer`.
    next: 'ok',
    readStatus: 200,
    waiting: [],
  };
  const commit = (value) => {
    journal.value = value;
    journal.commits.push(value);
  };
  const json = (status, body) => new Response(JSON.stringify(body), { status });
  const lostBody = () => new Response(new ReadableStream({
    start(controller) { controller.error(new TypeError('network error')); },
  }), { status: 200 });

  function answer(mode, value, resolve, reject) {
    if (mode === 'ok') { commit(value); resolve(json(200, { value })); return; }
    if (mode === 'commit-500') { commit(value); resolve(json(500, { error: 'went wrong' })); return; }
    if (mode === 'commit-lost-body') { commit(value); resolve(lostBody()); return; }
    if (mode === 'commit-no-answer') { commit(value); reject(new TypeError('Failed to fetch')); return; }
    if (mode === 'no-answer') { reject(new TypeError('Failed to fetch')); return; }
    // The phone app gave the request up: the page is told no more than that.
    if (mode === 'cancelled') { reject(new DOMException('Fetch is aborted', 'AbortError')); return; }
    if (mode === 'late-lost') { journal.waiting.push(() => commit(value)); reject(new TypeError('Failed to fetch')); return; }
    if (mode === 'late-500') { journal.waiting.push(() => commit(value)); resolve(json(500, {})); return; }
    if (mode === 'refuse') { resolve(json(409, { error: 'no', reason_code: 'taken' })); return; }
    if (mode === 'proxy-refused') {
      resolve(new Response('', { status: 403, headers: { 'X-SPL-Loopback-Refused': '1' } }));
      return;
    }
    if (mode === '401' || mode === '403') { resolve(json(Number(mode), {})); return; }
    if (mode === 'hold') { journal.waiting.push((then) => answer(then, value, resolve, reject)); return; }
    if (mode === 'commit-hold') {
      commit(value);
      journal.waiting.push((then) => answer(then, value, resolve, reject));
      return;
    }
    throw new Error(`unknown mode ${mode}`);
  }

  journal.fetch = (url, init = {}) => new Promise((resolve, reject) => {
    if (String(init.method || 'GET').toUpperCase() === 'GET') {
      if (String(url).includes('/api/shell')) {
        journal.accessReads += 1;
        if (journal.accessHeld) return;
        resolve(json(200, {}));
        return;
      }
      journal.reads += 1;
      if (!journal.up) { reject(new TypeError('Failed to fetch')); return; }
      resolve(json(journal.readStatus, { value: journal.value }));
      return;
    }
    journal.writes += 1;
    answer(journal.next, JSON.parse(init.body).value, resolve, reject);
  });
  return journal;
}

// `after` is the page before a reload: the same tab, journal and time.
async function makePage(after = null) {
  const clock = after?.clock || makeClock();
  const journal = after?.journal || makeJournal();
  const storage = after?.storage || new Map();
  const questions = [];
  const answers = [];
  let sayYes = null;
  const linkFollowers = new Set();
  const documentFollowers = new Set();
  const listeners = new Map();
  const say = (type) => Array.from(listeners.get(type) || []).forEach((fn) => fn({ type }));
  const host = { onScreen: true, sending: () => 0, restoreAccess: async () => false };
  const notices = [];
  const stopped = [];
  let lost = false;
  const location = { origin: ORIGIN, pathname: '/app/things/', search: '', hash: '', reload() {} };
  Object.defineProperty(location, 'href', { get: () => ORIGIN + location.pathname, set() {} });
  const FakeDate = class extends Date {};
  FakeDate.now = () => 1_800_000_000_000 + clock.now();
  const document = {
    title: '', hidden: false, body: null,
    addEventListener(type, fn) { if (type === 'visibilitychange') documentFollowers.add(fn); },
    removeEventListener() {},
    querySelector: () => null, querySelectorAll: () => [], getElementById: () => null,
  };
  const timers = {
    setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout,
    setInterval: clock.setInterval, clearInterval: clock.clearInterval,
  };
  const window = {
    ...timers,
    location, document,
    fetch: journal.fetch,
    addEventListener(type, fn) { listeners.set(type, [...(listeners.get(type) || []), fn]); },
    removeEventListener() {}, dispatchEvent() {},
    solDashboardHost: host,
    solDashboardLock: { covered: false, pinNeeded: false },
    sessionStorage: {
      getItem: (key) => storage.get(key) ?? null,
      setItem: (key, value) => storage.set(key, value),
      removeItem: (key) => storage.delete(key),
    },
    // The owner's answer to the question before a change is made again.
    SolQuestion: {
      ask({ signal }) {
        questions.push(signal);
        return answers.length ? Promise.resolve(answers.shift()) : new Promise((answer) => { sayYes = () => answer(true); });
      },
    },
    appEvents: {
      buildChanged: () => false,
      linkLost: () => lost,
      onLink(fn) {
        linkFollowers.add(fn);
        return () => linkFollowers.delete(fn);
      },
      verify: () => Promise.resolve(journal.up),
      // What the live stream says of itself is not what is asked here.
      onConnectionState() { throw new Error('the live stream is not the link'); },
    },
    AppServices: { notifications: { show: (notice) => notices.push(notice) } },
    // The shell says so when a change is turned away (moves.js).
    solMoves: { changeStopped: () => stopped.push(clock.now()) },
  };
  const context = journalContext({
    ...timers,
    window, document, fetch: journal.fetch, Date: FakeDate,
    console: { log() {}, warn() {}, error() {} },
    AbortController, AbortSignal, DOMException, Response, ReadableStream, TextDecoder, TextEncoder, URL, URLSearchParams,
  });
  for (const name of ['api.js', 'store.js', 'continuity.js', 'views.js', 'writes.js']) {
    vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets/static', name), 'utf8'), context, { filename: name });
  }
  let ctx = null;
  window.SolViews.register('things', { mount(mounted) { ctx = mounted; } });
  await window.SolViews.mount('things');
  // Adding, as against setting: made twice, it is there twice.
  const things = async () => { await ctx.read(ITEM, { fresh: true, noAuthRedirect: true }); return journal.commits.length; };

  return {
    clock, journal, window, notices, stopped, storage, questions, answers,
    get ctx() { return ctx; },
    leave: () => window.SolViews.dispose(),
    sayYes: () => sayYes(),
    // As dashboard-lock.js and moves.js do it.
    lock() {
      window.solDashboardLock.covered = window.solDashboardLock.pinNeeded = true;
      say('sol-dashboard-pin-needed');
      window.SolWrites.lock();
    },
    unlock() {
      window.solDashboardLock.covered = window.solDashboardLock.pinNeeded = false;
      say('sol-dashboard-unlocked');
    },
    leaveJournal: () => say('sol-dashboard-journal-left'),
    comeBack: () => window.SolViews.mount('things'),
    // One press of "add".
    add(what, options = {}) {
      const had = journal.commits.length;
      return this.press(what, {
        repeatable: false, kind: 'add', check: things, shown: (count) => count > had, ...options,
      });
    },
    setLink(connected) {
      journal.up = connected;
      lost = !connected;
      Array.from(linkFollowers).forEach((fn) => fn(lost));
    },
    setHidden(hidden) {
      document.hidden = hidden;
      Array.from(documentFollowers).forEach((fn) => fn());
    },
    // The phone app has the page off screen, which its browser doesn't know.
    setOffScreen(off) {
      host.onScreen = !off;
      say('sol-host-state');
    },
    // One press of a control that sets the value.
    press(value, options = {}) {
      const promise = window.SolWrites.settle(ctx, {
        subject: 'one',
        intent: value,
        refused: ['taken'],
        repeatable: true,
        send: () => ctx.read(ITEM, { method: 'PUT', body: JSON.stringify({ value }), noAuthRedirect: true }),
        check: async () => (await ctx.read(ITEM, { fresh: true, noAuthRedirect: true })).value === value,
        ...options,
      });
      const seen = { state: null, told: promise };
      promise.then((result) => { seen.state = result.state; seen.result = result; });
      return seen;
    },
  };
}

const cases = [];
const test = (name, fn) => cases.push([name, fn]);

async function collected() {
  for (let i = 0; i < 5; i += 1) {
    await new Promise((resolve) => setTimeout(resolve, 0));
    global.gc();
  }
}

test('a readable success is saved, without a second read', async () => {
  const page = await makePage();
  const press = page.press('new');
  await flush();
  assert.strictEqual(press.state, 'saved');
  assert.deepStrictEqual({ ...press.result.value }, { value: 'new' });
  assert.strictEqual(page.journal.reads, 0);
});

for (const mode of ['commit-500', 'commit-lost-body', 'commit-no-answer']) {
  test(`${mode}: the saved state says it was saved, and it is sent once`, async () => {
    const page = await makePage();
    page.journal.next = mode;
    const press = page.press('new');
    await page.clock.advance(5000);
    assert.strictEqual(press.state, 'saved');
    assert.deepStrictEqual(page.journal.commits, ['new']);
    assert.strictEqual(page.journal.reads, 1);
  });
}

test('no answer and nothing to show for it is unconfirmed, never a failure and never sent again', async () => {
  const page = await makePage();
  page.journal.next = 'no-answer';
  const press = page.press('new');
  await page.clock.advance(120000);
  assert.strictEqual(press.state, 'unconfirmed');
  assert.deepStrictEqual(page.journal.commits, []);
  assert.strictEqual(page.journal.reads, 1);
});

test('a change that lands after the read is unconfirmed, not refused', async () => {
  const page = await makePage();
  page.journal.next = 'late-500';
  const press = page.press('new');
  await flush();
  assert.strictEqual(press.state, 'unconfirmed');
  page.journal.waiting.shift()();
  await page.clock.advance(120000);
  assert.strictEqual(press.state, 'unconfirmed');
  assert.deepStrictEqual(page.journal.commits, ['new']);
});

test('a second press of the same thing sends nothing, before the reply or while it is being checked', async () => {
  const page = await makePage();
  page.journal.next = 'commit-hold';
  const first = page.press('new');
  const second = page.press('new');
  await flush();
  page.setLink(false);
  page.journal.waiting.shift()('no-answer');
  await flush();
  const third = page.press('new');
  await flush();
  assert.deepStrictEqual(page.journal.commits, ['new']);
  page.setLink(true);
  await page.clock.advance(5000);
  assert.deepStrictEqual([first.state, second.state, third.state], ['saved', 'saved', 'saved']);
  assert.deepStrictEqual(page.journal.commits, ['new']);
});

// A press that has to read something before its change can go.
function pressAfterRead(page, value, options = {}) {
  const read = {};
  read.answered = new Promise((resolve, reject) => { read.answer = resolve; read.fail = reject; });
  const sent = [];
  const press = page.press(value, {
    first: () => read.answered,
    send: (known) => {
      sent.push(known);
      return page.ctx.read(ITEM, { method: 'PUT', body: JSON.stringify({ value }), noAuthRedirect: true });
    },
    ...options,
  });
  return { press, read, sent };
}

test('a change waits for what it has to know first, and is given it', async () => {
  const page = await makePage();
  const { press, read, sent } = pressAfterRead(page, 'new');
  await flush();
  assert.deepStrictEqual([page.journal.writes, press.state], [0, null]);
  read.answer('what was there');
  await flush();
  assert.deepStrictEqual([sent, press.state, page.journal.commits], [['what was there'], 'saved', ['new']]);
});

test('nothing goes any more once the read before it was cut off, however short that was', async () => {
  const cuts = {
    'a lock that is over': (page) => { page.lock(); page.unlock(); },
    'a lock': (page) => page.lock(),
    'a lost link that is back': (page) => { page.setLink(false); page.setLink(true); },
    'the view goes': (page) => page.leave(),
    'half a minute without an answer': (page) => page.clock.advance(30000),
  };
  for (const [name, cut] of Object.entries(cuts)) {
    for (const add of [false, true]) {
      const page = await makePage();
      const { press, read, sent } = pressAfterRead(page, 'new', add ? { repeatable: false, kind: 'add' } : {});
      await flush();
      await cut(page);
      read.answer('late');
      await flush();
      await page.clock.advance(120000);
      if (name === 'a lock') { page.unlock(); await flush(); }
      assert.deepStrictEqual([sent, page.journal.writes], [[], 0], name);
      assert.strictEqual(press.state, name === 'the view goes' ? 'dropped' : 'not_sent', name);
      assert.strictEqual(page.storage.size, 0, `${name}: nothing is left open`);
      if (name === 'the view goes') continue;
      const again = page.press('new', add ? { repeatable: false, kind: 'add' } : {});
      await flush();
      assert.deepStrictEqual([again.state, page.questions.length, page.journal.commits], ['saved', 0, ['new']], `${name}: the next press just goes`);
    }
  }
});

test('a change the page starts by itself asks nothing and tells nothing', async () => {
  for (const unasked of [true, false]) {
    const page = await makePage();
    page.journal.next = 'no-answer';
    page.add('one', { unasked });
    await flush();
    await page.clock.advance(120000);
    const again = page.add('two', { unasked });
    await flush();
    assert.deepStrictEqual([page.questions.length, page.journal.writes, again.state],
      unasked ? [0, 1, 'not_sent'] : [1, 1, null], `unasked ${unasked}`);

    // Lost after its view has gone, and behind a lock.
    for (const lock of [false, true]) {
      const gone = await makePage();
      gone.journal.next = 'hold';
      gone.add('one', { unasked });
      await flush();
      gone.leave();
      if (lock) gone.lock();
      gone.journal.waiting.shift()('no-answer');
      await flush();
      if (lock) gone.unlock();
      await flush();
      assert.strictEqual(gone.notices.length, unasked ? 0 : 1, `unasked ${unasked}, lock ${lock}`);
    }
  }
});

test('a lock that is found out only as a change wants to go ends it before it counts as sent', async () => {
  const page = await makePage();
  let found = false;
  const lock = page.window.solDashboardLock;
  const was = Object.getOwnPropertyDescriptor(lock, 'pinNeeded');
  Object.defineProperty(lock, 'pinNeeded', { configurable: true, get() {
    if (!found) {
      found = true;
      page.lock();
    }
    return true;
  }, set() {} });
  const press = page.add('one');
  await flush();
  Object.defineProperty(lock, 'pinNeeded', was);
  page.unlock();
  await flush();
  assert.deepStrictEqual([found, page.journal.writes, press.state], [true, 0, 'not_sent']);
  page.add('two');
  await flush();
  assert.deepStrictEqual([page.questions.length, page.journal.writes], [0, 1], 'nothing is left in doubt');
});

test('a change the page starts by itself tells nothing either when it never went', async () => {
  for (const unasked of [true, false]) {
    const reading = await makePage();
    reading.add('new', { unasked, first: () => new Promise(() => {}) });
    await flush();
    reading.leave();
    await flush();
    assert.deepStrictEqual([reading.journal.writes, reading.notices.length], [0, unasked ? 0 : 1], `reading, unasked ${unasked}`);

    const waiting = await makePage();
    waiting.journal.next = 'hold';
    waiting.add('old', { unasked: true });
    await flush();
    waiting.add('new', { unasked });
    await flush();
    waiting.leave();
    await flush();
    assert.deepStrictEqual([waiting.journal.writes, waiting.notices.length], [1, unasked ? 0 : 1], `waiting, unasked ${unasked}`);
  }
});

test('the owner\'s yes counts only once the change goes: until then the earlier one stays in doubt', async () => {
  for (const cut of ['link', 'time', 'read', 'view', 'lock found on the way out']) {
    const page = await makePage();
    page.journal.next = 'no-answer';
    page.add('one');
    await flush();
    await page.clock.advance(120000);
    page.answers.push(true);
    let fail;
    let read;
    const press = page.add('one', { first: () => new Promise((resolve, reject) => { read = resolve; fail = reject; }) });
    await flush();
    assert.strictEqual(page.questions.length, 1, cut);
    if (cut === 'link') { page.setLink(false); page.setLink(true); }
    if (cut === 'time') await page.clock.advance(30000);
    if (cut === 'read') fail(new Error('no'));
    if (cut === 'view') { page.leave(); await page.comeBack(); }
    if (cut === 'lock found on the way out') {
      const lock = page.window.solDashboardLock;
      let found = false;
      Object.defineProperty(lock, 'pinNeeded', { configurable: true, set() {}, get() {
        if (!found) { found = true; page.lock(); }
        return true;
      } });
      read('there');
      await flush();
      assert.strictEqual(found, true);
      Object.defineProperty(lock, 'pinNeeded', { configurable: true, writable: true, value: false });
      page.unlock();
    }
    await flush();
    assert.deepStrictEqual([page.journal.writes, press.state], [1, cut === 'view' ? 'dropped' : cut.startsWith('lock') ? 'unconfirmed' : 'not_sent'], cut);
    page.answers.push(false);
    page.add('one');
    await flush();
    assert.deepStrictEqual([page.questions.length, page.journal.writes], [2, 1], `${cut}: the next press asks again`);
  }
});

test('the read before a change is told when the owner has just said to go on after one in doubt', async () => {
  const page = await makePage();
  const told = [];
  const first = async (end, more) => { told.push(more.asked); };
  page.journal.next = 'no-answer';
  page.add('one', { first });
  await flush();
  await page.clock.advance(120000);
  page.answers.push(false);
  page.add('two', { first });
  await flush();
  assert.deepStrictEqual([page.questions.length, told], [1, [false]], 'turned down');
  page.answers.push(true);
  page.add('two', { first });
  await flush();
  assert.deepStrictEqual([page.questions.length, told], [2, [false, true]]);
  page.add('three', { first, subject: 'another' });
  await flush();
  assert.deepStrictEqual(told, [false, true, false], 'said of one press only');
});

test('the read before a change can settle it, and when it fails nothing was sent', async () => {
  const denied = await makePage();
  denied.journal.readStatus = 403;
  const cases = {
    'it finds it done': [(end) => { end({ state: 'saved', value: 'as it is' }); }, 'saved'],
    'it fails': [() => { throw new Error('no'); }, 'not_sent'],
    'access was refused': [() => denied.ctx.read(ITEM, { fresh: true, noAuthRedirect: true }), 'denied', denied],
  };
  for (const [name, [first, state, own]] of Object.entries(cases)) {
    const page = own || await makePage();
    const press = page.press('new', { first });
    await flush();
    assert.deepStrictEqual([press.state, page.journal.writes], [state, 0], name);
  }
});

test('behind the PIN no change leaves the page, by any way, and nothing asks for the link', async () => {
  const page = await makePage();
  const way = {
    'a view\'s write': () => page.ctx.write('/app/things/api/add', { body: '{"value":"new"}' }),
    apiJson: () => page.window.apiJson(ITEM, { method: 'PUT', body: '{"value":"new"}' }),
    fetch: () => page.window.fetch(ITEM, { method: 'DELETE', body: '{"value":"new"}' }),
  };
  const outcome = (send) => send().then(() => 'sent', (error) => page.window.writeOutcome(error));
  page.lock();
  for (const [name, send] of Object.entries(way)) assert.strictEqual(await outcome(send), 'not_sent', name);
  assert.deepStrictEqual([page.journal.writes, page.stopped], [0, []]);
  // Only entering the PIN goes. The settings that change it are changes like any other.
  for (const leaf of ['set', 'change', 'disable', 'timeout', 'verify/more', '']) {
    assert.strictEqual(await outcome(() => page.window.fetch(`/api/dashboard-lock/${leaf}`, { method: 'POST', body: '{"value":"pin"}' })), 'not_sent', leaf);
  }
  assert.strictEqual(page.journal.writes, 0);
  // Unlocking goes, and so does what is left of an upload.
  assert.strictEqual(await outcome(() => page.window.fetch('/api/dashboard-lock/verify', { method: 'POST', body: '{"value":"pin"}' })), 'sent');
  assert.strictEqual(await outcome(() => page.window.apiJson(ITEM, { method: 'PUT', body: '{"value":"piece"}', resumes: true })), 'sent');
  page.unlock();
  for (const [name, send] of Object.entries(way)) assert.strictEqual(await outcome(send), 'sent', name);
});

test('a view hears nothing from the live stream while the page rests', async () => {
  const page = await makePage();
  const stream = [];
  page.window.appEvents.listen = (tract, options, fn) => { stream.push(fn || options); return () => {}; };
  const heard = [];
  page.ctx.listen('things', (message) => heard.push(message));
  page.ctx.listen('things', { correlationKey: 'id' }, (message) => heard.push(message));
  const say = (message) => stream.forEach((fn) => fn(message));
  const rests = [
    [() => page.lock(), () => page.unlock()],
    [() => page.setHidden(true), () => page.setHidden(false)],
    [() => page.setOffScreen(true), () => page.setOffScreen(false)],
  ];
  for (const [rest, back] of rests) {
    heard.length = 0;
    rest();
    say('resting');
    back();
    await flush();
    say('in use');
    assert.deepStrictEqual(heard, ['in use', 'in use']);
  }
});

// A setting saved by the page itself, from wherever the owner is.
function savedByPage(page, value, options = {}) {
  const { SolWrites, apiJson } = page.window;
  const seen = { state: null };
  SolWrites.settle(SolWrites.page(), {
    subject: 'one', intent: value, repeatable: true, kind: 'setting',
    send: () => apiJson(ITEM, { method: 'PUT', body: JSON.stringify({ value }), scope: 'shell' }),
    ...options,
  }).then((result) => { seen.state = result.state; });
  return seen;
}

test('a save by the page waits for the one before it, also when the owner has moved on', async () => {
  const page = await makePage();
  page.window.location.pathname = '/app/settings/';
  page.journal.next = 'hold';
  const first = savedByPage(page, 'first');
  await flush();
  page.window.location.pathname = '/app/home/';
  page.journal.next = 'ok';
  const second = savedByPage(page, 'first and more');
  await flush();
  assert.deepStrictEqual([page.journal.writes, second.state], [1, null]);
  page.journal.waiting.shift()('ok');
  await flush();
  assert.deepStrictEqual([page.journal.commits, second.state], [['first', 'first and more'], 'saved']);
  assert.notStrictEqual(first.state, 'not_sent');
});

test('an open save by the page is asked about after a reload, whichever page used it first', async () => {
  const page = await makePage();
  page.window.location.pathname = '/app/sources/';
  savedByPage(page, 'x', { subject: 'other', kind: 'source' });
  await flush();
  page.window.location.pathname = '/app/settings/';
  page.journal.next = 'no-answer';
  savedByPage(page, 'lost');
  await flush();
  const reloaded = await makePage(page);
  reloaded.window.location.pathname = '/app/settings/';
  reloaded.journal.next = 'ok';
  savedByPage(reloaded, 'new');
  await flush();
  assert.deepStrictEqual([reloaded.questions.length, reloaded.journal.writes], [1, 2]);
});

test('words are saved, on their way or neither as the change that has them is, whatever else goes to the same subject', async () => {
  const page = await makePage();
  const { SolWrites, apiJson } = page.window;
  const sent = async (subject, answer, options = {}) => {
    const words = {};
    page.journal.next = answer;
    void SolWrites.settle(page.ctx, {
      subject, intent: `${subject} ${answer}`, repeatable: true, kind: subject, carries: words,
      send: () => apiJson(ITEM, { method: 'PUT', body: '{"value":"new"}', scope: 'shell' }), ...options,
    });
    await flush();
    return words;
  };
  const answer = async (how) => { page.journal.waiting.shift()(how); await flush(); };
  const refused = await sent('refused', 'refuse', { refused: ['no'] });
  const lost = await sent('lost', 'drop');
  const first = await sent('first', 'hold');
  const second = await sent('second', 'hold', { refused: ['no'] });
  // A newer change to the same subject only waits its turn.
  const newer = await sent('first', 'hold', { intent: 'newer' });
  for (const [what, words] of Object.entries({ 'none': [], 'nothing said': null, 'never sent': [{}], refused: [refused], lost: [lost], 'one of them refused': [first, refused], 'one of them waits': [first, newer] })) {
    assert.strictEqual(SolWrites.standing(words), null, what);
  }
  assert.deepStrictEqual([SolWrites.standing([first]), SolWrites.standing([first, second])], ['going', 'going']);
  const ends = {};
  for (const [name, words] of Object.entries({ first: [first], both: [first, second], newer: [newer] })) void SolWrites.ended(words).then((state) => { ends[name] = state; });
  await answer('ok');
  assert.deepStrictEqual([SolWrites.standing([first]), SolWrites.standing([first, second]), ends], ['saved', 'going', { first: 'saved' }]);
  assert.strictEqual(SolWrites.standing([newer]), 'going', 'its turn has come');
  await answer('refuse');
  assert.deepStrictEqual([SolWrites.standing([first, second]), ends.both], [null, null]);
  await answer('ok');
  assert.deepStrictEqual([SolWrites.standing([first, newer]), ends.newer], ['saved', 'saved']);
});

test('words of a view that has gone are saved by the answer that comes after, and one that never went never is', async () => {
  const page = await makePage();
  const { SolWrites, apiJson } = page.window;
  const [older, newer] = [{}, {}];
  page.journal.next = 'hold';
  for (const [carries, intent] of [[older, 'older'], [newer, 'newer']]) {
    void SolWrites.settle(page.ctx, {
      subject: 'words', intent, repeatable: true, kind: 'words', carries,
      send: () => apiJson(ITEM, { method: 'PUT', body: '{"value":"new"}', scope: 'shell' }),
    });
  }
  await flush();
  page.leave();
  await flush();
  assert.deepStrictEqual([SolWrites.standing([older]), SolWrites.standing([newer])], ['going', null]);
  let ended;
  void SolWrites.ended([older]).then((state) => { ended = state; });
  await flush();
  assert.strictEqual(ended, undefined, 'it has no answer yet');
  page.journal.waiting.shift()('ok');
  await flush();
  assert.deepStrictEqual([ended, SolWrites.standing([older]), SolWrites.standing([newer]), page.journal.writes], ['saved', 'saved', null, 1]);
});

for (const [how, given, listed] of [['one', (carries) => carries, (out) => out && [out]], ['a list', (carries) => [carries], (out) => out]]) {
test(`words count as gone only for the same thing, and until the journal is drawn again, given as ${how}`, async () => {
  const page = await makePage();
  const { SolWrites } = page.window;
  const sent = SolWrites.sentWords();
  const carries = {};
  page.journal.next = 'hold';
  page.press('kitchen', { carries });
  sent.went('name of one', 'kitchen', given(carries));
  await flush();
  const going = () => SolWrites.standing(listed(sent.out('name of one', 'kitchen')));
  assert.deepStrictEqual([going(), sent.out('name of one', 'kitchens'), sent.out('name of two', 'kitchen')], ['going', null, null]);
  sent.drawn();
  assert.strictEqual(going(), 'going', 'a read while it is out says nothing of it');
  page.journal.waiting.splice(0).forEach((end) => end('ok'));
  await flush();
  assert.strictEqual(going(), 'saved', 'the journal has it, and the field still shows what was there before');
  sent.drawn('name of two');
  assert.strictEqual(going(), 'saved');
  sent.drawn('name of one');
  assert.strictEqual(sent.out('name of one', 'kitchen'), null, 'typed again after that, they went with nothing');
});
}

// A press whose view went before it had an answer, and the same one made again as the
// owner is back. `intent` is what the field holds by then.
async function takenUp(how, { intent = 'typed', before = () => {}, ...options } = {}) {
  const page = await makePage();
  const carries = {};
  page.journal.next = 'hold';
  page.press('typed', { carries });
  await flush();
  page.leave();
  if (how) page.journal.waiting.shift()(how);
  await flush();
  await page.comeBack();
  page.journal.next = 'ok';
  before(page);
  const { SolWrites } = page.window;
  const back = page.press(intent, { carries: SolWrites.takeUp([carries])[0], ...options });
  await flush();
  return { page, back, carries, SolWrites };
}

for (const intent of ['typed', 'typed otherwise']) {
  test(`a press taken up again waits for its change and never sends, with ${intent === 'typed' ? 'the same' : 'another'} intent`, async () => {
    for (const [answer, state] of [['ok', 'saved'], ['refuse', 'refused'], ['commit-500', intent === 'typed' ? 'saved' : 'unconfirmed']]) {
      const { page, back } = await takenUp(null, { intent });
      assert.deepStrictEqual([back.state, page.journal.writes], [null, 1], `${answer}: it is on its way`);
      page.journal.waiting.shift()(answer);
      await page.clock.advance(6000);
      assert.deepStrictEqual([back.state, page.journal.writes], [state, 1], answer);
      assert.deepStrictEqual(page.notices, [], `${answer}: the view tells it`);
    }
  });
}

test('a press taken up again whose change has ended says how, and never sends', async () => {
  for (const [answer, state, reads] of [['ok', 'saved', 1], ['refuse', 'not_sent', 0], ['no-answer', 'unconfirmed', 0]]) {
    const { page, back } = await takenUp(answer);
    assert.deepStrictEqual([back.state, page.journal.writes, page.journal.reads], [state, 1, reads], answer);
  }
  // Nothing went for it, as for a second change that was still to go.
  const page = await makePage();
  const back = page.press('typed', { carries: page.window.SolWrites.takeUp([null])[0] });
  await flush();
  assert.deepStrictEqual([back.state, page.journal.writes], ['not_sent', 0]);
});

test('a press taken up again is told within the limits of any other', async () => {
  const { page, back } = await takenUp(null);
  await page.clock.advance(59000);
  assert.strictEqual(back.state, null);
  await page.clock.advance(2000);
  assert.deepStrictEqual([back.state, page.journal.writes], ['unconfirmed', 1]);
  // It was saved, and the read that would show it never comes.
  const slow = await takenUp('ok', { check: () => new Promise(() => {}) });
  assert.strictEqual(slow.back.state, null);
  await slow.page.clock.advance(31000);
  assert.deepStrictEqual([slow.back.state, slow.page.journal.writes], ['saved', 1]);
});

test('a newer press comes before one taken up again, and what is pressed after it is a press like any other', async () => {
  let newer;
  const first = await takenUp(null, { before: (page) => { newer = page.press('newer'); } });
  assert.strictEqual(first.back.state, 'dropped');
  first.page.journal.waiting.shift()('ok');
  await flush();
  assert.deepStrictEqual([newer.state, first.page.journal.commits], ['saved', ['typed', 'newer']]);

  const { page, back } = await takenUp(null);
  const same = page.press('typed', { carries: {} });
  await flush();
  assert.strictEqual(page.journal.writes, 1, 'the same one joins it');
  const other = page.press('other');
  await flush();
  assert.strictEqual(page.journal.writes, 1, 'another has its turn');
  page.journal.waiting.shift()('ok');
  await flush();
  assert.deepStrictEqual([back.state, same.state, other.state, page.journal.commits], ['dropped', 'dropped', 'saved', ['typed', 'other']]);
});

test('other words count as able to land while they are out, once they are saved, and not when they were refused', async () => {
  for (const [how, before, after] of [['ok', true, true], ['refuse', true, false]]) {
    const page = await makePage();
    const sent = page.window.SolWrites.sentWords();
    const carries = {};
    page.journal.next = 'hold';
    page.press('kitchen', { carries });
    sent.went('name of one', 'kitchen', carries);
    await flush();
    const others = (words) => sent.others('name of one', words);
    assert.deepStrictEqual([others('hall'), others('kitchen'), sent.others('name of two', 'hall')], [before, false, false], how);
    page.journal.waiting.shift()(how);
    await flush();
    assert.strictEqual(others('hall'), after, how);
    sent.drawn('name of one');
    assert.strictEqual(others('hall'), false, `${how}: the journal's text is drawn since`);
  }
});

test('a change that can still land counts after a newer one of the same words, or one that never went', async () => {
  for (const [how, after] of [['ok', true], ['refuse', false], ['never', true], ['no-answer', true]]) {
    const page = await makePage();
    const sent = page.window.SolWrites.sentWords();
    const others = () => sent.others('name', 'hall');
    page.journal.next = 'hold';
    const first = {};
    page.press('kitchen', { carries: first });
    sent.went('name', 'kitchen', first);
    await flush();
    const again = {};
    const second = page.press('hall', { carries: again });
    sent.went('name', 'hall', again);
    assert.deepStrictEqual([sent.out('name', 'hall') === again, sent.out('name', 'kitchen'), others()], [true, null, true], `${how}: both are out`);
    await page.clock.advance(35000);
    assert.deepStrictEqual([second.state, page.journal.writes, others()], ['not_sent', 1, true], `${how}: the second never went`);
    if (how === 'never') await page.clock.advance(35000);
    else page.journal.waiting.shift()(how);
    await flush();
    assert.strictEqual(others(), after, how);
    sent.drawn('name');
    assert.strictEqual(others(), ['never', 'no-answer'].includes(how), `${how}: the journal's text is drawn since`);
    // One that is saved leaves nothing of those before it.
    page.journal.next = 'ok';
    const third = {};
    sent.went('name', 'hall', third);
    page.press('hall, saved', { carries: third });
    await page.clock.advance(35000);
    await flush();
    // Behind one that nobody has an answer of, it doesn't go.
    assert.deepStrictEqual([page.window.SolWrites.standing([third]), others()], ['never', 'no-answer'].includes(how) ? [null, true] : ['saved', false], `${how}: the next one`);
  }
});

test('what a view has sent is known on its next visit, and to nobody once the journal is left', async () => {
  const page = await makePage();
  const { sentWords } = page.window.SolWrites;
  page.journal.next = 'hold';
  const carries = {};
  page.press('kitchen', { carries });
  sentWords('here').went('name', 'kitchen', carries);
  await flush();
  assert.deepStrictEqual([sentWords('here').others('name', 'hall'), sentWords('there').others('name', 'hall'), sentWords().others('name', 'hall')], [true, false, false]);
  const had = sentWords('here');
  page.leaveJournal();
  assert.deepStrictEqual([had.others('name', 'hall'), sentWords('here').others('name', 'hall')], [false, false]);
});

test('what stands for the words keeps nothing of the change', async () => {
  for (const how of ['ok', 'refuse', 'never', 'behind another']) {
    const page = await makePage();
    const carries = {};
    if (how !== 'ok' && how !== 'refuse') page.journal.next = 'hold';
    else page.journal.next = how;
    if (how === 'behind another') {
      page.press('first');
      await flush();
    }
    const kept = (() => {
      const secret = { body: 'the words and what they were sent with' };
      const send = () => { void secret; return page.ctx.read('/api/thing', { method: 'PUT', body: '{"value":"typed"}' }); };
      const check = () => { void secret; return false; };
      page.press('typed', { send, check, carries });
      return [send, check, secret].map((one) => new WeakRef(one));
    })();
    await flush();
    page.leave();
    page.journal.waiting.splice(0).forEach((end) => end('ok'));
    await flush();
    await collected();
    assert.deepStrictEqual(kept.map((one) => one.deref() === undefined), [true, true, true], how);
    assert.strictEqual(page.window.SolWrites.standing([carries]), { ok: 'saved', refuse: null, never: 'saved', 'behind another': null }[how], how);
  }
});

test('after a lock, a save by the page is told of with the page it was made on', async () => {
  const page = await makePage();
  page.window.location.pathname = '/app/sources/';
  savedByPage(page, 'x', { subject: 'other', kind: 'source' });
  await flush();
  page.window.location.pathname = '/app/settings/';
  page.journal.next = 'hold';
  savedByPage(page, 'first');
  await flush();
  // A newer one takes over, so nobody waits for the first any more.
  savedByPage(page, 'newer');
  await flush();
  page.lock();
  page.journal.waiting.shift()('no-answer');
  await flush();
  page.unlock();
  await flush();
  assert.deepStrictEqual(page.notices.map((notice) => notice.action), ['/app/settings/']);
});

test('a change that went out isn\'t given up when the wait before it would have been over', async () => {
  for (const wait of ['a read', 'an older change']) {
    const page = await makePage();
    let press;
    if (wait === 'a read') {
      const held = pressAfterRead(page, 'new');
      await flush();
      page.journal.next = 'commit-hold';
      held.read.answer();
      ({ press } = held);
    } else {
      page.journal.next = 'hold';
      page.press('old');
      await flush();
      press = page.press('new');
      await flush();
      page.journal.next = 'commit-hold';
      page.journal.waiting.shift()('ok');
    }
    await flush();
    const writes = page.journal.writes;
    await page.clock.advance(29900);
    // The saved state doesn't answer either, so only the reply can tell.
    page.journal.readStatus = 500;
    await page.clock.advance(10000);
    assert.notStrictEqual(press.state, 'not_sent', wait);
    assert.strictEqual(page.journal.writes, writes, wait);
    assert.strictEqual(page.journal.commits.at(-1), 'new', wait);
  }
});

test('a change pressed while the link is known lost is never sent, then or later', async () => {
  const page = await makePage();
  page.setLink(false);
  const press = page.press('new');
  await flush();
  assert.strictEqual(press.state, 'not_sent');
  assert.strictEqual(page.stopped.length, 1, 'the owner is told once');
  page.setLink(true);
  await page.clock.advance(120000);
  assert.strictEqual(page.journal.writes, 0);
  // It left no question behind: the next press just goes.
  const again = page.press('new');
  await flush();
  assert.strictEqual(again.state, 'saved');
  assert.strictEqual(page.questions.length, 0);
  assert.deepStrictEqual(page.journal.commits, ['new']);
});

test('while the link is known lost nothing is asked; the return asks once', async () => {
  const page = await makePage();
  page.journal.next = 'commit-no-answer';
  const press = page.press('new');
  page.setLink(false);
  await page.clock.advance(20000);
  assert.strictEqual(page.journal.writes, 1);
  assert.strictEqual(page.journal.reads, 0);
  assert.strictEqual(press.state, null);
  page.setLink(true);
  await page.clock.advance(1000);
  assert.strictEqual(press.state, 'saved');
  assert.strictEqual(page.journal.reads, 1);
});

test('the question ends at its limit even if the link never returns', async () => {
  const page = await makePage();
  page.journal.next = 'no-answer';
  const press = page.press('new');
  page.setLink(false);
  await page.clock.advance(59000);
  assert.strictEqual(press.state, null);
  await page.clock.advance(2000);
  assert.strictEqual(press.state, 'unconfirmed');
  page.setLink(true);
  await page.clock.advance(60000);
  assert.strictEqual(page.journal.reads, 0);
});

test('a reply that never comes is not waited on for good: the saved state answers', async () => {
  const page = await makePage();
  page.journal.next = 'commit-hold';
  const press = page.press('new');
  await page.clock.advance(29000);
  assert.strictEqual(press.state, null);
  await page.clock.advance(2000);
  assert.strictEqual(press.state, 'saved');
  assert.deepStrictEqual(page.journal.commits, ['new']);
});

test('a slow reply still counts while the read shows nothing yet', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  const press = page.press('new');
  await page.clock.advance(35000);
  assert.strictEqual(press.state, null);
  page.journal.waiting.shift()('ok');
  await flush();
  assert.strictEqual(press.state, 'saved');
});

test('only an answer the caller lists is a refusal', async () => {
  const page = await makePage();
  page.journal.next = 'refuse';
  const listed = page.press('new');
  await flush();
  assert.strictEqual(listed.state, 'refused');
  assert.strictEqual(listed.result.error.reasonCode, 'taken');
  assert.strictEqual(page.journal.reads, 0);
  const unlisted = page.press('new', { refused: [] });
  await page.clock.advance(5000);
  assert.strictEqual(unlisted.state, 'unconfirmed');
});

for (const mode of ['401', '403']) {
  test(`${mode} on the change is a denial, and only whether access has ended is read`, async () => {
    const page = await makePage();
    page.journal.next = mode;
    const press = page.press('new');
    await page.clock.advance(5000);
    assert.strictEqual(press.state, 'denied');
    assert.strictEqual(page.journal.reads, 0);
    assert.strictEqual(page.journal.accessReads, 1);
  });
}

test('a read the journal answers with an error is not asked again', async () => {
  const page = await makePage();
  page.journal.next = 'no-answer';
  page.journal.readStatus = 500;
  const press = page.press('new');
  await page.clock.advance(20000);
  assert.strictEqual(press.state, 'unconfirmed');
  assert.strictEqual(page.journal.reads, 1);
});

test('access that ended before the read outranks an unknown reply', async () => {
  const page = await makePage();
  page.journal.next = 'commit-500';
  page.journal.readStatus = 403;
  const press = page.press('new');
  await page.clock.advance(5000);
  assert.strictEqual(press.state, 'denied');
});

// An older change still on its way, then a newer one to the same thing.
async function overlapped() {
  const page = await makePage();
  page.journal.next = 'hold';
  const older = page.press('first');
  await flush();
  page.journal.next = 'ok';
  const newer = page.press('second');
  await flush();
  assert.strictEqual(older.state, 'dropped', 'the older one draws nothing more');
  assert.strictEqual(newer.state, null);
  assert.deepStrictEqual(page.journal.commits, [], 'the newer one waits');
  return { page, newer, answerOlder: page.journal.waiting.shift() };
}

for (const answer of ['ok', 'refuse']) {
  test(`a newer edit goes once the older is answered (${answer}), and lands last`, async () => {
    const { page, newer, answerOlder } = await overlapped();
    answerOlder(answer);
    await flush();
    assert.strictEqual(newer.state, 'saved');
    assert.strictEqual(page.journal.value, 'second');
  });
}

for (const answer of ['no-answer', 'commit-500', 'commit-lost-body']) {
  test(`a newer edit is not sent when the older ends unknown (${answer})`, async () => {
    const { page, newer, answerOlder } = await overlapped();
    answerOlder(answer);
    await page.clock.advance(120000);
    assert.strictEqual(newer.state, 'not_sent');
    assert.ok(!page.journal.commits.includes('second'));
  });
}

test('a newer edit behind an older one that never answers is not sent, and doesn\'t wait for good', async () => {
  const { page, newer, answerOlder } = await overlapped();
  await page.clock.advance(31000);
  assert.strictEqual(newer.state, 'not_sent');
  answerOlder('ok');
  await page.clock.advance(120000);
  assert.deepStrictEqual(page.journal.commits, ['first']);
});

test('a newer edit still waiting when the link goes is not sent on the return', async () => {
  const { page, newer, answerOlder } = await overlapped();
  page.setLink(false);
  await flush();
  assert.strictEqual(newer.state, 'not_sent');
  page.setLink(true);
  answerOlder('ok');
  await page.clock.advance(120000);
  assert.deepStrictEqual(page.journal.commits, ['first']);
});

test('a denial of the older change is the newer one\'s answer too', async () => {
  const { page, newer, answerOlder } = await overlapped();
  answerOlder('403');
  await flush();
  assert.strictEqual(newer.state, 'denied');
  assert.deepStrictEqual(page.journal.commits, []);
});

// Everything that can end a press in the same turn as the press.
const ENDINGS = {
  'a lock': (page) => { page.lock(); page.unlock(); },
  'ended access': (page) => page.window.SolWrites.dropAll(),
  leaving: (page) => page.leave(),
  'another intent': (page) => page.add('other'),
};
for (const [name, end] of [['a lock', ENDINGS['a lock']], ['ended access', ENDINGS['ended access']], ['leaving', ENDINGS.leaving]]) {
  test(`${name} never sends a change that was waiting`, async () => {
    const { page, newer, answerOlder } = await overlapped();
    end(page);
    answerOlder('ok');
    await page.clock.advance(120000);
    assert.strictEqual(newer.state, name === 'a lock' ? 'not_sent' : 'dropped');
    assert.deepStrictEqual(page.journal.commits, ['first']);
  });
}

// The first change can still be out when its question ends at the limit. The
// same change pressed again must not follow it: for some, twice is two.
for (const [mode, state] of [['ok', 'saved'], ['no-answer', 'unconfirmed'], ['refuse', 'refused']]) {
  test(`pressed again while the first send is still out, answered ${mode}: ${state}, and sent once`, async () => {
    const page = await makePage();
    let sends = 0;
    const send = () => { sends += 1; return page.ctx.read(ITEM, { method: 'PUT', body: '{"value":"new"}', noAuthRedirect: true }); };
    page.journal.next = 'hold';
    const first = page.press('new', { send });
    await page.clock.advance(61000);
    assert.strictEqual(first.state, 'unconfirmed');
    const again = page.press('new', { send });
    await flush();
    page.journal.waiting.shift()(mode);
    await page.clock.advance(61000);
    assert.strictEqual(again.state, state);
    assert.strictEqual(sends, 1);
    assert(page.journal.commits.length <= 1);
  });
}

test('once the first send has ended without proof, the owner\'s next press is a new one', async () => {
  const page = await makePage();
  page.journal.next = 'no-answer';
  page.press('new');
  await page.clock.advance(5000);
  page.journal.next = 'ok';
  const again = page.press('new');
  await flush();
  assert.strictEqual(again.state, 'saved');
  assert.deepStrictEqual(page.journal.commits, ['new']);
});

test('only a change with no proof has a sentence of its own', async () => {
  const page = await makePage();
  const text = page.window.SolWrites.unsettledText;
  const [unconfirmed, unsent] = [text('unconfirmed'), text('not_sent')];
  assert(unconfirmed && unsent && unconfirmed !== unsent);
  ['saved', 'refused', 'denied', 'dropped'].forEach((state) => assert.strictEqual(text(state), ''));
});

test('a page that isn\'t a view asks its questions the same way', async () => {
  const page = await makePage();
  const whole = page.window.SolWrites.page();
  assert.strictEqual(page.window.SolWrites.page(), whole);
  page.journal.next = 'commit-no-answer';
  let state = null;
  page.window.SolWrites.settle(whole, {
    subject: 'one',
    intent: 'new',
    repeatable: true,
    send: () => page.window.apiJson(ITEM, { method: 'PUT', body: '{"value":"new"}', noAuthRedirect: true }),
    check: async () => (await page.window.apiJson(ITEM, { noAuthRedirect: true })).value === 'new',
  }).then((result) => { state = result.state; });
  page.setLink(false);
  await page.clock.advance(5000);
  assert.strictEqual(state, null);
  page.setLink(true);
  await page.clock.advance(1000);
  assert.strictEqual(state, 'saved');
  assert.deepStrictEqual(page.journal.commits, ['new']);
});

test('a change made for the whole page still finds out, after the view it was made in has gone', async () => {
  const page = await makePage();
  const whole = page.window.SolWrites.page();
  const got = [];
  whole.read(ITEM, { fresh: true }).then(() => got.push('whole page'));
  page.window.apiJson(ITEM, { fresh: true }).then(() => got.push('view'));
  page.window.beginViewGeneration();
  await page.clock.advance(1000);
  assert.deepStrictEqual(got, ['whole page'], 'a view\'s own read goes with it, and never answers');
});

test('time spent hidden doesn\'t count, and the return looks before anything is said', async () => {
  const page = await makePage();
  page.journal.next = 'commit-hold';
  const press = page.press('new');
  await page.clock.advance(10000);
  page.setHidden(true);
  await page.clock.advance(3600000);
  assert.strictEqual(press.state, null);
  assert.strictEqual(page.journal.reads, 0);
  page.setHidden(false);
  await page.clock.advance(25000);
  assert.strictEqual(press.state, 'saved');
  assert.deepStrictEqual(page.journal.commits, ['new']);
});

test('a change whose time was up as the page went off screen looks on the return before anything is said', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  const press = page.press('new');
  await page.clock.advance(59000);
  page.clock.skip(2000);
  page.setOffScreen(true);
  await page.clock.advance(1000);
  assert.strictEqual(press.state, null);
  page.journal.value = 'new';
  page.setOffScreen(false);
  await page.clock.advance(1000);
  assert.strictEqual(press.state, 'saved');
});

test('off screen, the time a change has left isn\'t asked about again and again', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  page.press('new');
  await page.clock.advance(59990);
  page.setOffScreen(true);
  let timers = 0;
  const { setTimeout } = page.window;
  page.window.setTimeout = (...args) => { timers += 1; return setTimeout(...args); };
  await page.clock.advance(10000);
  assert.ok(timers <= 10, `${timers} timers in ten seconds`);
});

test('time its app has the page off screen doesn\'t count either', async () => {
  const page = await makePage();
  page.journal.next = 'commit-hold';
  const press = page.press('new');
  await page.clock.advance(10000);
  page.setOffScreen(true);
  await page.clock.advance(300000);
  assert.strictEqual(press.state, null);
  assert.strictEqual(page.journal.reads, 0, 'nothing is read off screen');
  page.setOffScreen(false);
  await page.clock.advance(25000);
  assert.strictEqual(press.state, 'saved');
  assert.strictEqual(page.journal.writes, 1);

  const lost = await makePage();
  lost.journal.next = 'hold';
  const open = lost.press('new');
  await lost.clock.advance(20000);
  lost.setOffScreen(true);
  await lost.clock.advance(600000);
  lost.setOffScreen(false);
  await lost.clock.advance(39000);
  assert.strictEqual(open.state, null);
  await lost.clock.advance(2000);
  assert.strictEqual(open.state, 'unconfirmed');
});

for (const made of [true, false]) {
  test(`a change the app cancelled in the background, ${made ? 'made' : 'not seen to be made'}: sent once, and never said not to be sent`, async () => {
    const page = await makePage();
    page.journal.next = made ? 'commit-hold' : 'hold';
    const press = page.add('one');
    await page.clock.advance(100);
    page.setHidden(true);
    page.setLink(false);
    await page.clock.advance(5000);
    page.journal.waiting.shift()('cancelled');
    await page.clock.advance(600000);
    assert.strictEqual(press.state, null);
    assert.strictEqual(page.journal.reads, 0);
    page.setLink(true);
    page.setHidden(false);
    await page.clock.advance(1000);
    assert.strictEqual(press.state, made ? 'saved' : 'unconfirmed');
    assert.strictEqual(page.journal.writes, 1);
    // The same again is the owner's to say, not the page's.
    if (made) return;
    page.add('one');
    await page.clock.advance(1000);
    assert.strictEqual(page.questions.length, 1);
    assert.strictEqual(page.journal.writes, 1);
  });
}

test('a change the app cancelled, with nothing to read, is unconfirmed', async () => {
  const page = await makePage();
  page.journal.next = 'cancelled';
  const press = page.add('one', { check: undefined, shown: undefined });
  await page.clock.advance(1000);
  assert.strictEqual(press.state, 'unconfirmed');
  assert.strictEqual(page.journal.writes, 1);
});

test('hidden or not, the question still ends once its time on screen is used up', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  const press = page.press('new');
  await page.clock.advance(20000);
  page.setHidden(true);
  await page.clock.advance(600000);
  page.setHidden(false);
  await page.clock.advance(39000);
  assert.strictEqual(press.state, null);
  await page.clock.advance(2000);
  assert.strictEqual(press.state, 'unconfirmed');
});

test('the limit looks once more, so a change that landed late is not called unconfirmed', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  const press = page.press('new');
  await page.clock.advance(45000);
  page.journal.value = 'new';
  await page.clock.advance(16000);
  assert.strictEqual(press.state, 'saved');
});

test('an unconfirmed change pressed again is looked for first, and not sent if it is there', async () => {
  const page = await makePage();
  page.journal.next = 'late-500';
  const press = page.press('new');
  await flush();
  assert.strictEqual(press.state, 'unconfirmed');
  page.journal.waiting.shift()();
  page.journal.next = 'ok';
  const again = page.press('new');
  await flush();
  assert.strictEqual(again.state, 'saved');
  assert.deepStrictEqual(page.journal.commits, ['new']);
});

test('adding again after an unconfirmed add finds the first, by the first\'s own measure', async () => {
  const page = await makePage();
  page.journal.next = 'late-500';
  const first = page.add('new');
  await flush();
  assert.strictEqual(first.state, 'unconfirmed');
  page.journal.waiting.shift()();
  page.journal.next = 'ok';
  const again = page.add('new');
  await flush();
  assert.strictEqual(again.state, 'saved');
  assert.deepStrictEqual(page.journal.commits, ['new']);
  // Asked for once more after that, it is a second one.
  page.add('new');
  await flush();
  assert.deepStrictEqual(page.journal.commits, ['new', 'new']);
});

for (const readable of [true, false]) {
  const options = readable ? {} : { check: undefined, shown: undefined };
  const how = readable ? 'a read that doesn\'t show it' : 'nothing to read';

  for (const lost of ['late-lost', 'late-500']) {
    test(`with ${how}, an add that got ${lost} is never sent again without a yes`, async () => {
      const page = await makePage();
      page.journal.next = lost;
      page.add('new', options);
      await flush();
      page.journal.next = 'ok';
      // However long ago it was.
      await page.clock.advance(3600000);
      const again = page.add('new', options);
      await flush();
      assert.strictEqual(page.questions.length, 1);
      assert.strictEqual(again.state, null);
      assert.strictEqual(page.journal.writes, 1);
      page.leave();
      await flush();
      assert.strictEqual(page.questions[0].aborted, true);
      assert.strictEqual(page.journal.writes, 1);
    });

    test(`with ${how}, an add that got ${lost}: a no sends nothing, a yes sends one`, async () => {
      const page = await makePage();
      page.journal.next = lost;
      page.add('new', options);
      await flush();
      page.journal.next = 'ok';
      page.answers.push(null, true);
      const no = page.add('new', options);
      await flush();
      assert.strictEqual(no.state, 'unconfirmed');
      assert.strictEqual(page.journal.writes, 1);
      const yes = page.add('new', options);
      await flush();
      assert.strictEqual(yes.state, 'saved');
      assert.strictEqual(page.journal.writes, 2);
      assert.strictEqual(page.questions.length, 2);
    });

    test(`with ${how}, leaving and coming back doesn't lose an add that got ${lost}`, async () => {
      const page = await makePage();
      page.journal.next = lost;
      page.add('new', options);
      await flush();
      page.leave();
      await page.comeBack();
      page.journal.next = 'ok';
      page.add('new', options);
      await flush();
      assert.strictEqual(page.questions.length, 1);
      assert.strictEqual(page.journal.writes, 1);
    });
  }

  test(`with ${how}, an add still unanswered past the limit is joined, here and after coming back`, async () => {
    const page = await makePage();
    page.journal.next = 'hold';
    const first = page.add('new', options);
    await page.clock.advance(61000);
    assert.strictEqual(first.state, 'unconfirmed');
    page.journal.next = 'ok';
    await page.clock.advance(600000);
    const again = page.add('new', options);
    await page.clock.advance(61000);
    assert.strictEqual(again.state, 'unconfirmed');
    page.leave();
    await page.comeBack();
    const back = page.add('new', options);
    await flush();
    assert.strictEqual(page.journal.writes, 1);
    assert.strictEqual(page.questions.length, 0);
    page.journal.waiting.shift()('ok');
    await flush();
    assert.strictEqual(back.state, 'saved');
    assert.deepStrictEqual(page.journal.commits, ['new']);
  });

  test(`with ${how}, an add saved after "unconfirmed" answers the next press`, async () => {
    const page = await makePage();
    page.journal.next = 'hold';
    page.add('new', options);
    await page.clock.advance(61000);
    page.journal.waiting.shift()('ok');
    await flush();
    page.journal.next = 'ok';
    const again = page.add('new', options);
    await flush();
    assert.strictEqual(again.state, 'saved');
    assert.deepStrictEqual(page.journal.commits, ['new']);
  });
}

test('one that lands while the question is open isn\'t sent again by a yes', async () => {
  const page = await makePage();
  page.journal.next = 'late-lost';
  page.add('new');
  await flush();
  page.journal.next = 'ok';
  let say;
  page.window.SolQuestion.ask = () => new Promise((resolve) => { say = resolve; });
  const again = page.add('new');
  await flush();
  page.journal.waiting.shift()();
  say(true);
  await flush();
  assert.strictEqual(again.state, 'saved');
  assert.deepStrictEqual(page.journal.commits, ['new']);
});

test('the view is told when the answer comes after "unconfirmed"', async () => {
  const page = await makePage();
  const told = [];
  page.journal.next = 'hold';
  page.add('new', { late: (result) => told.push(result.state) });
  await page.clock.advance(61000);
  assert.deepStrictEqual(told, []);
  page.journal.waiting.shift()('ok');
  await flush();
  assert.deepStrictEqual(told, ['saved']);
  // So the next press is for another.
  page.journal.next = 'ok';
  page.add('new', { late: (result) => told.push(result.state) });
  await flush();
  assert.deepStrictEqual(page.journal.commits, ['new', 'new']);
});

for (const away of [false, true]) {
  test(`one found done long after${away ? ', in a later visit,' : ''} is told as the earlier one, and only the press after that sends`, async () => {
    const page = await makePage();
    page.journal.next = 'late-lost';
    page.add('new');
    await flush();
    page.journal.waiting.shift()();
    if (away) page.leave();
    await page.clock.advance(3600000);
    if (away) await page.comeBack();
    page.journal.next = 'ok';
    const start = page.add('new');
    await flush();
    assert.strictEqual(start.state, 'saved');
    assert.strictEqual(start.result.earlier, true);
    assert.strictEqual(page.questions.length, 0);
    assert.strictEqual(page.journal.writes, 1);
    const next = page.add('new');
    await flush();
    assert.strictEqual(next.state, 'saved');
    assert.strictEqual(next.result.earlier, undefined);
    assert.strictEqual(page.journal.writes, 2);
  });
}

test('one saved after "unconfirmed" and a later visit still isn\'t sent again', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  page.add('new', { check: undefined, shown: undefined });
  await page.clock.advance(61000);
  page.journal.waiting.shift()('ok');
  await flush();
  page.leave();
  await page.comeBack();
  page.journal.next = 'ok';
  const again = page.add('new', { check: undefined, shown: undefined });
  await flush();
  assert.strictEqual(again.result.earlier, true);
  assert.strictEqual(page.journal.writes, 1);
});

for (const [name, end] of Object.entries(ENDINGS)) {
  test(`${name} in the same turn as a press that has to look first: nothing is sent or stored for it`, async () => {
    const page = await makePage();
    page.journal.next = 'no-answer';
    page.add('new');
    await flush();
    page.journal.next = 'ok';
    page.answers.push(true, true);
    const again = page.add('new');
    end(page);
    await flush();
    // Asked about the earlier one, which may have been made.
    assert.strictEqual(again.state, name === 'a lock' ? 'unconfirmed' : 'dropped');
    assert.deepStrictEqual(page.journal.commits, name === 'another intent' ? ['other'] : []);
    // The earlier one may still land, so its kind is kept for a reload.
    if (name === 'a lock' || name === 'ended access') assert.strictEqual(page.storage.size, name === 'a lock' ? 1 : 0);
  });

  test(`${name} in the same turn as a first press: it was sent, once, and nothing after it is lost`, async () => {
    const page = await makePage();
    page.journal.next = 'ok';
    const press = page.add('new');
    assert.strictEqual(page.journal.writes, 1);
    end(page);
    await flush();
    assert.strictEqual(press.state, name === 'a lock' ? 'unconfirmed' : 'dropped');
    assert.deepStrictEqual(page.journal.commits, name === 'another intent' ? ['new', 'other'] : ['new']);
    // Told it couldn't be confirmed, the owner may press for the same again.
    assert.strictEqual(page.storage.size, name === 'a lock' ? 1 : 0);
  });
}

for (const [name, end] of Object.entries(ENDINGS).filter(([name]) => name !== 'another intent')) {
  test(`${name} in the same turn as a value sent once more after a lost one: it isn't sent`, async () => {
    const page = await makePage();
    page.journal.next = 'no-answer';
    page.press('new');
    await flush();
    page.journal.next = 'ok';
    page.press('new');
    await flush();
    assert.strictEqual(page.journal.writes, 2);
    const third = page.press('new');
    end(page);
    await flush();
    assert.strictEqual(third.state, name === 'a lock' ? 'unconfirmed' : 'dropped');
    assert.strictEqual(page.journal.writes, 2);
  });
}

test('a press ended after the owner\'s yes, before its last look is back, sends nothing', async () => {
  const page = await makePage();
  page.journal.next = 'no-answer';
  page.add('new');
  await flush();
  page.journal.next = 'ok';
  let say;
  page.window.SolQuestion.ask = () => new Promise((resolve) => { say = resolve; });
  page.add('new');
  await flush();
  say(true);
  page.lock();
  await flush();
  assert.strictEqual(page.journal.writes, 1);
  assert.match(storedIn(page), UNREADABLE, 'the first one is still open');
});

for (const bad of ['5', '{"a":1}', 'null', '"things add"', '[1,null,{}]', 'not json']) {
  test(`stored ${bad} is taken as nothing`, async () => {
    const page = await makePage({ storage: new Map([['solstone.openWrites', bad]]) });
    page.journal.next = 'ok';
    const press = page.add('new');
    await flush();
    assert.strictEqual(press.state, 'saved');
    assert.strictEqual(page.questions.length, 0);
  });
}

// All that is ever stored: a number for the view and the kind of change.
const UNREADABLE = /^\["[0-9a-z]{1,7}"\]$/;
const storedIn = (page) => Array.from(page.storage.values()).join();

test('a reload keeps only where one is open and of what kind', async () => {
  const page = await makePage();
  page.journal.next = 'no-answer';
  page.add('private words', { subject: 'add:private-id' });
  await flush();
  assert.match(storedIn(page), UNREADABLE);
});

test('after a reload each change of that kind asks once, and one answer speaks only for its own', async () => {
  const before = await makePage();
  before.journal.next = 'late-lost';
  before.add('first');
  await flush();
  const page = await makePage(before);
  page.journal.next = 'ok';
  page.answers.push(true);
  page.add('second', { subject: 'two' });
  await flush();
  assert.strictEqual(page.questions.length, 1);
  assert.deepStrictEqual(page.journal.commits, ['second']);
  page.add('second', { subject: 'two' });
  await flush();
  assert.strictEqual(page.questions.length, 1, 'answered for already');
  page.add('first');
  await flush();
  assert.strictEqual(page.questions.length, 2, 'the open one still has its guard');
  const later = await makePage(page);
  later.add('first');
  await flush();
  assert.strictEqual(later.questions.length, 1, 'and keeps it over another reload');
});

test('after a reload another kind of change, or setting a value, asks nothing', async () => {
  const before = await makePage();
  before.journal.next = 'no-answer';
  before.add('new');
  await flush();
  const page = await makePage(before);
  page.journal.next = 'ok';
  page.press('new');
  page.add('gone', { subject: 'three', kind: 'remove' });
  await flush();
  assert.strictEqual(page.questions.length, 0);
  assert.strictEqual(page.journal.writes, 3);
});

test('after a reload with a value open, each setting asks once and then no more', async () => {
  const before = await makePage();
  before.journal.next = 'late-lost';
  before.press('private words', { subject: 'private-id' });
  await flush();
  assert.match(storedIn(before), UNREADABLE);
  const page = await makePage(before);
  page.journal.next = 'ok';
  page.answers.push(true, true);
  page.press('one', { subject: 'colour' });
  await flush();
  assert.strictEqual(page.questions.length, 1);
  assert.deepStrictEqual(page.journal.commits, ['one']);
  page.press('two', { subject: 'colour' });
  await flush();
  page.press('three', { subject: 'colour' });
  await flush();
  assert.strictEqual(page.questions.length, 1, 'later edits of it ask nothing');
  assert.deepStrictEqual(page.journal.commits, ['one', 'two', 'three']);
  page.press('big', { subject: 'size' });
  await flush();
  assert.strictEqual(page.questions.length, 2, 'the open one may be this');
  assert.strictEqual(page.storage.size, 1);
});

test('after a reload a value with its own kind asks once, and no other setting does', async () => {
  const before = await makePage();
  before.journal.next = 'no-answer';
  before.press('red', { subject: 'colour', kind: 'colour' });
  await flush();
  const page = await makePage(before);
  page.journal.next = 'ok';
  page.press('big', { subject: 'size', kind: 'size' });
  await flush();
  assert.strictEqual(page.questions.length, 0);
  assert.strictEqual(page.storage.size, 1);
  page.answers.push(false);
  page.press('blue', { subject: 'colour', kind: 'colour' });
  await flush();
  assert.strictEqual(page.questions.length, 1);
  assert.strictEqual(page.storage.size, 1, 'a no leaves it open');
  page.answers.push(true);
  page.press('blue', { subject: 'colour', kind: 'colour' });
  await flush();
  assert.strictEqual(page.questions.length, 2);
  assert.strictEqual(page.storage.size, 0, 'a yes settles it');
  const later = await makePage(page);
  later.press('green', { subject: 'colour', kind: 'colour' });
  await flush();
  assert.strictEqual(later.questions.length, 0);
});

test('a page loaded behind the lock still asks about a change of the kind that is open, and of no other', async () => {
  for (const reply of ['no-answer', 'late-lost']) {
    const page = await makePage();
    page.journal.next = reply;
    page.add('private words', { subject: 'add:private-id' });
    await flush();
    const kept = storedIn(page);
    assert.match(kept, UNREADABLE);
    page.lock();
    assert.strictEqual(storedIn(page), kept, reply);
    // The reload, and one more behind the same lock.
    let later = await makePage(page);
    later.lock();
    later = await makePage(later);
    later.journal.next = 'ok';
    later.answers.push(false, true);
    later.add('private words', { subject: 'add:private-id' });
    await flush();
    assert.deepStrictEqual([later.questions.length, later.journal.writes], [1, 1], 'a no sends nothing');
    later.add('private words', { subject: 'add:private-id' });
    later.press('green', { subject: 'colour', kind: 'colour' });
    await flush();
    assert.deepStrictEqual([later.questions.length, later.journal.writes], [2, 3], 'one question for the add, none for the colour');
  }
  // With nothing open a lock leaves nothing.
  const none = await makePage();
  none.add('new');
  await flush();
  none.lock();
  assert.strictEqual(none.storage.size, 0);
});

test('a settled change leaves nothing for a reload', async () => {
  const page = await makePage();
  page.journal.next = 'ok';
  page.add('new');
  await flush();
  page.press('other');
  await flush();
  assert.strictEqual(page.storage.size, 0);
});

for (const [name, press] of [['add', 'add'], ['value', 'press']]) {
  test(`a lock wipes what the changes were, and the same ${name} still asks`, async () => {
    const page = await makePage();
    let kept = 0;
    page.journal.next = 'late-lost';
    page[press]('new', { shown: () => { kept += 1; return false; } });
    await flush();
    assert.strictEqual(page.storage.size, 1);
    page.lock();
    assert.match(storedIn(page), UNREADABLE, 'that one is open, and nothing of it');
    kept = 0;
    page.unlock();
    assert.strictEqual(page.storage.size, 1, 'in use again, a reload would keep it');
    page.journal.next = 'ok';
    page[press]('new');
    await flush();
    assert.strictEqual(page.questions.length, 1);
    assert.strictEqual(page.journal.writes, 1);
    assert.strictEqual(kept, 0, 'nothing of the first is left to ask');
    assert.strictEqual(page.storage.size, 1);
  });

  test(`a lock stores no more than before while it lasts, and one ${name} answered behind it may be asked about again`, async () => {
    const page = await makePage();
    page.journal.next = 'hold';
    page[press]('new');
    await flush();
    page.lock();
    page.journal.waiting.shift()('ok');
    await flush();
    assert.match(storedIn(page), UNREADABLE);
    page.unlock();
    page.journal.next = 'ok';
    page.answers.push(true);
    page[press]('other');
    await flush();
    assert.strictEqual(page.questions.length, press === 'add' ? 1 : 0);
    assert.strictEqual(page.journal.writes, 2);
    // Told that the add couldn't be confirmed, the owner is asked after a reload too.
    assert.strictEqual(page.storage.size, press === 'add' ? 1 : 0);
  });

  test(`with two out behind a lock, one ${name} answered stores nothing of the other`, async () => {
    const page = await makePage();
    page.journal.next = 'hold';
    page[press]('new', { subject: 'one' });
    page[press]('new', { subject: 'two' });
    await flush();
    page.lock();
    page.journal.waiting.shift()('ok');
    await flush();
    assert.match(storedIn(page), UNREADABLE);
  });

  test(`a reply lost behind a lock leaves the ${name} open`, async () => {
    const page = await makePage();
    page.journal.next = 'hold';
    page[press]('new');
    await flush();
    page.lock();
    page.journal.waiting.shift()('no-answer');
    await flush();
    assert.match(storedIn(page), UNREADABLE);
    page.unlock();
    page[press]('other');
    await flush();
    assert.strictEqual(page.questions.length, 1);
    assert.strictEqual(page.journal.writes, 1);
  });

  test(`when access has ended nothing is kept of a lost ${name}, here or for a reload`, async () => {
    const before = await makePage();
    before.journal.next = 'no-answer';
    before[press]('new');
    await flush();
    const page = await makePage(before);
    page.journal.next = 'no-answer';
    page.press('other', { subject: 'other', kind: 'other' });
    await flush();
    page.lock();
    page.window.SolWrites.dropAll();
    assert.strictEqual(page.storage.size, 0);
    page.journal.next = 'ok';
    page[press]('new');
    page.press('again', { subject: 'other', kind: 'other' });
    await flush();
    assert.strictEqual(page.questions.length, 0);
    assert.strictEqual(page.storage.size, 0);
  });
}

test('a yes settles the older one, so the press after that asks nothing', async () => {
  const page = await makePage();
  page.journal.next = 'no-answer';
  page.add('new');
  await flush();
  page.journal.next = 'ok';
  page.answers.push(true);
  page.add('new');
  await flush();
  page.add('new');
  await flush();
  assert.strictEqual(page.questions.length, 1);
  assert.deepStrictEqual(page.journal.commits, ['new', 'new']);
});

test('a change that isn\'t setting a value has to say its kind, and every change its intent', async () => {
  const page = await makePage();
  assert.throws(() => page.add('new', { kind: undefined }), /no kind/);
  assert.throws(() => page.press(undefined), /no intent/);
});

test('once the view has shown an unconfirmed add, the next press adds another', async () => {
  const page = await makePage();
  page.journal.next = 'late-500';
  page.add('new');
  await flush();
  page.journal.waiting.shift()();
  page.window.SolWrites.settled(page.ctx, 'one');
  page.journal.next = 'ok';
  page.add('new');
  await flush();
  assert.deepStrictEqual(page.journal.commits, ['new', 'new']);
});

test('a refusal that comes after "unconfirmed" is said in a notice', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  page.press('new');
  await page.clock.advance(61000);
  page.journal.waiting.shift()('refuse');
  await flush();
  assert.strictEqual(page.notices.length, 1);
});

test('an unconfirmed change pressed again on a lost link is still unconfirmed, and not sent', async () => {
  const page = await makePage();
  page.journal.next = 'no-answer';
  page.press('new');
  await page.clock.advance(1000);
  page.setLink(false);
  page.journal.next = 'ok';
  const reads = page.journal.reads;
  const again = page.press('new');
  await flush();
  assert.strictEqual(again.state, 'unconfirmed');
  assert.strictEqual(page.journal.reads, reads, 'nothing is asked on a link known to be lost');
  assert.deepStrictEqual(page.journal.commits, []);
  page.setLink(true);
  await flush();
  const third = page.press('new');
  await flush();
  assert.strictEqual(third.state, 'saved');
  assert.deepStrictEqual(page.journal.commits, ['new']);
});

test('a different value after a lost one asks first, because the lost one could still undo it', async () => {
  const page = await makePage();
  page.journal.next = 'late-lost';
  page.press('new');
  await flush();
  page.journal.next = 'ok';
  const other = page.press('other');
  await flush();
  assert.strictEqual(page.questions.length, 1);
  assert.strictEqual(page.journal.writes, 1);
  assert.strictEqual(other.state, null);
});

test('it asks even after the first value was sent again and saved', async () => {
  const page = await makePage();
  page.journal.next = 'late-lost';
  page.press('new');
  await flush();
  page.journal.next = 'ok';
  const again = page.press('new');
  await flush();
  assert.strictEqual(again.state, 'saved');
  assert.strictEqual(page.questions.length, 0);
  page.press('other');
  await flush();
  assert.strictEqual(page.questions.length, 1);
  assert.deepStrictEqual(page.journal.commits, ['new']);
});

for (const [said, state, writes] of [[true, 'saved', 2], [null, 'not_sent', 1]]) {
  test(`told ${said ? 'to go on' : 'no'}, a different value is ${state}`, async () => {
    const page = await makePage();
    page.journal.next = 'no-answer';
    page.press('new');
    await flush();
    page.journal.next = 'ok';
    page.answers.push(said);
    const other = page.press('other');
    await flush();
    assert.strictEqual(other.state, state);
    assert.strictEqual(page.journal.writes, writes);
  });
}

test('it asks also when the second sending of the first value was refused', async () => {
  const page = await makePage();
  page.journal.next = 'late-lost';
  page.press('new');
  await flush();
  page.journal.next = 'refuse';
  const again = page.press('new');
  await flush();
  assert.strictEqual(again.state, 'refused');
  page.journal.next = 'ok';
  page.press('other');
  await flush();
  assert.strictEqual(page.questions.length, 1);
  assert.strictEqual(page.journal.writes, 2);
});

test('a question that can\'t be asked sends nothing and leaves nothing waiting', async () => {
  const page = await makePage();
  page.journal.next = 'no-answer';
  page.add('new');
  await flush();
  page.window.SolQuestion.ask = () => { throw new Error('no dialog'); };
  const again = page.add('new');
  await flush();
  assert.strictEqual(again.state, 'not_sent');
  assert.strictEqual(page.journal.writes, 1);
});

test('a lost value that is there after all lets the next one go without a question', async () => {
  const page = await makePage();
  const shownAs = (value) => ({
    check: async () => (await page.ctx.read(ITEM, { fresh: true, noAuthRedirect: true })).value,
    shown: (stored) => stored === value,
  });
  page.journal.next = 'late-lost';
  page.press('new', shownAs('new'));
  await flush();
  page.journal.waiting.shift()();
  page.journal.next = 'ok';
  const back = page.press('old', shownAs('old'));
  await flush();
  assert.strictEqual(back.state, 'saved');
  assert.strictEqual(page.questions.length, 0);
  assert.deepStrictEqual(page.journal.commits, ['new', 'old']);
});

test('with nothing to read, a lost reply is unconfirmed at once', async () => {
  const page = await makePage();
  page.journal.next = 'commit-no-answer';
  const press = page.press('new', { check: undefined });
  await flush();
  assert.strictEqual(press.state, 'unconfirmed');
});

test('a refusal the view is there to show is not also a notice', async () => {
  const page = await makePage();
  page.journal.next = 'refuse';
  const press = page.press('new');
  await flush();
  assert.strictEqual(press.state, 'refused');
  assert.strictEqual(page.notices.length, 0);
});

test('the notice about a change whose view is gone leads to the place the view named for it', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  page.press('new', { where: '/app/things/#here' });
  await flush();
  page.leave();
  page.journal.waiting.shift()('refuse');
  await flush();
  assert.deepStrictEqual(page.notices.map((notice) => notice.action), ['/app/things/#here']);
});

for (const [mode, count] of [['refuse', 1], ['ok', 0], ['no-answer', 1], ['late-500', 1]]) {
  test(`answered ${mode} after the owner left: ${count ? 'said in a notice that leads back' : 'nothing is said'}`, async () => {
    const page = await makePage();
    page.journal.next = 'hold';
    page.press('new');
    await flush();
    page.leave();
    page.journal.waiting.shift()(mode);
    await flush();
    assert.strictEqual(page.notices.length, count);
    if (!count) return;
    assert.strictEqual(page.notices[0].action, '/app/things/');
    assert.strictEqual(page.notices[0].title, mode === 'refuse' ? 'no' : page.window.SolWrites.unsettledText('unconfirmed'));
  });
}

test('one still waiting its turn when the owner leaves is said to be unsent', async () => {
  const { page } = await overlapped();
  page.leave();
  await flush();
  assert.strictEqual(page.notices.length, 1);
  assert.strictEqual(page.notices[0].title, page.window.SolWrites.unsettledText('not_sent'));
});

test('a lock says nothing, then or later', async () => {
  const { page, answerOlder } = await overlapped();
  page.lock();
  answerOlder('no-answer');
  await flush();
  assert.strictEqual(page.notices.length, 0);
});

test('one the owner was already told about isn\'t said again when its answer goes missing', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  page.press('new');
  await page.clock.advance(61000);
  page.journal.waiting.shift()('no-answer');
  await flush();
  assert.strictEqual(page.notices.length, 0);
});

test('after not_sent the same press asks about the lost older one, then goes, once', async () => {
  const { page, newer, answerOlder } = await overlapped();
  answerOlder('no-answer');
  await flush();
  assert.strictEqual(newer.state, 'not_sent');
  page.answers.push(true);
  const again = page.press('second');
  await flush();
  assert.strictEqual(page.questions.length, 1);
  assert.strictEqual(again.state, 'saved');
  assert.deepStrictEqual(page.journal.commits, ['second']);
});

test('leaving sends nothing more and draws nothing; the change already out still lands', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  const press = page.press('new');
  await flush();
  page.leave();
  await flush();
  assert.strictEqual(press.state, 'dropped');
  page.journal.waiting.shift()('ok');
  await page.clock.advance(120000);
  assert.deepStrictEqual(page.journal.commits, ['new']);
  assert.strictEqual(page.journal.reads, 0);
  const after = page.press('again');
  await flush();
  assert.strictEqual(after.state, 'dropped');
  assert.deepStrictEqual(page.journal.commits, ['new']);
});

test('told in the view the owner came back to, the late answer is given there', async () => {
  const page = await makePage();
  const heard = [];
  page.journal.next = 'hold';
  page.press('new', { late: () => heard.push('gone') });
  await flush();
  page.leave();
  await page.comeBack();
  const again = page.press('new', { check: undefined, late: (answer) => heard.push(answer.state) });
  await page.clock.advance(61000);
  assert.strictEqual(again.state, 'unconfirmed');
  page.journal.waiting.shift()('ok');
  await flush();
  assert.deepStrictEqual(heard, ['saved']);
});

test('a lost change doesn\'t keep the view it was made in', async () => {
  const page = await makePage();
  const heard = [];
  page.journal.next = 'hold';
  page.press('new', { check: undefined, late: () => heard.push('gone') });
  await page.clock.advance(61000);
  page.leave();
  await page.comeBack();
  page.press('new', { check: undefined, late: () => heard.push('gone too') });
  await page.clock.advance(61000);
  page.leave();
  page.journal.waiting.shift()('ok');
  await flush();
  assert.deepStrictEqual(heard, []);
});

test('one the phone app\'s own proxy turned away never left, and is not_sent', async () => {
  const page = await makePage();
  page.journal.next = 'proxy-refused';
  const press = page.press('new');
  await page.clock.advance(5000);
  assert.strictEqual(press.state, 'not_sent');
  assert.strictEqual(page.journal.reads, 0);
});

for (const cut of ['the link was lost', 'the page was hidden']) {
  for (const made of [true, false]) {
    test(`turned away after ${cut} while it was on its way, and ${made ? 'made' : 'not seen to be made'}: that isn't proof it never left`, async () => {
      const page = await makePage();
      page.journal.next = made ? 'commit-hold' : 'hold';
      const press = page.add('one');
      await page.clock.advance(100);
      const away = (on) => (cut === 'the link was lost' ? page.setLink(!on) : page.setHidden(on));
      away(true);
      page.journal.waiting.shift()('proxy-refused');
      await page.clock.advance(1000);
      away(false);
      await page.clock.advance(1000);
      assert.strictEqual(press.state, made ? 'saved' : 'unconfirmed');
      assert.strictEqual(page.journal.writes, 1);
    });
  }
}

test('a listed refusal after a cut can be the answer to a second copy: only a read says what is so', async () => {
  for (const made of [true, false]) {
    const page = await makePage();
    page.journal.next = made ? 'commit-hold' : 'hold';
    const press = page.add('one', { refused: ['taken'] });
    await page.clock.advance(100);
    page.setLink(false);
    page.journal.waiting.shift()('refuse');
    await page.clock.advance(1000);
    page.setLink(true);
    await page.clock.advance(1000);
    assert.strictEqual(press.state, made ? 'saved' : 'unconfirmed');
    assert.strictEqual(page.journal.writes, 1);
  }
  const page = await makePage();
  page.journal.next = 'refuse';
  const press = page.add('one', { refused: ['taken'] });
  await flush();
  assert.strictEqual(press.state, 'refused');
});

test('a page hidden on the way, as by the tab a sign-in opens, leaves the journal\'s refusal a refusal, and not one of the phone\'s proxy', async () => {
  for (const [answer, options, state] of [
    ['refuse', { refused: ['taken'] }, 'refused'],
    ['proxy-refused', { refused: [403] }, 'unconfirmed']
  ]) {
    const page = await makePage();
    page.journal.next = 'hold';
    const press = page.add('one', options);
    await page.clock.advance(100);
    page.setHidden(true);
    page.journal.waiting.shift()(answer);
    await page.clock.advance(1000);
    page.setHidden(false);
    await page.clock.advance(1000);
    assert.strictEqual(press.state, state, answer);
    assert.strictEqual(page.journal.writes, 1);
  }
});

test('a cut before the press says nothing about it: turned away, it is not_sent', async () => {
  const page = await makePage();
  page.press('old');
  await flush();
  page.setLink(false);
  page.setHidden(true);
  page.setHidden(false);
  page.setLink(true);
  await page.clock.advance(1000);
  page.journal.next = 'proxy-refused';
  const press = page.press('new');
  await flush();
  assert.strictEqual(press.state, 'not_sent');
});

test('one turned away after its view went is told as a notice', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  page.press('new');
  await flush();
  page.leave();
  page.journal.waiting.shift()('proxy-refused');
  await flush();
  assert.deepStrictEqual(page.notices.map((notice) => notice.title), [page.window.SolWrites.unsettledText('not_sent')]);
  assert.strictEqual(page.journal.writes, 1);
});

// The view is still there after a lock, and so is the control that waits. It
// gets an answer, once the page is back.
for (const [name, press] of [['add', 'add'], ['value', 'press']]) {
  test(`a lock ends an open ${name}, says nothing behind the lock, and can't confirm it at the unlock`, async () => {
    const page = await makePage();
    page.journal.next = 'hold';
    const open = page[press]('new');
    await flush();
    page.lock();
    await page.clock.advance(120000);
    assert.strictEqual(open.state, null);
    assert.strictEqual(page.ctx.held().timeouts, 0);
    page.unlock();
    await flush();
    assert.strictEqual(open.state, 'unconfirmed');
    assert.strictEqual(page.journal.writes, 1);
  });

  test(`the next ${name} after that asks, as a late answer from before the lock doesn't say what it was`, async () => {
    for (const late of ['no-answer', 'ok']) {
      const page = await makePage();
      page.journal.next = 'hold';
      const open = page[press]('new');
      await flush();
      page.lock();
      page.unlock();
      await flush();
      page.journal.waiting.shift()(late);
      await flush();
      assert.strictEqual(open.state, 'unconfirmed');
      assert.strictEqual(page.notices.length, 0, 'nothing more is said of it');
      page.journal.next = 'ok';
      page.answers.push(true);
      const next = page[press]('new');
      await flush();
      // A value may be set again, once nothing older can still land after it.
      assert.strictEqual(page.questions.length, late === 'ok' && press === 'press' ? 0 : 1, late);
      assert.strictEqual(next.state, 'saved');
      assert.strictEqual(page.journal.writes, 2);
    }
  });

  test(`an ${name} answered behind the lock can't be confirmed at the unlock: the answer may have said it did only part`, async () => {
    const page = await makePage();
    page.journal.next = 'hold';
    const open = page[press]('new');
    await flush();
    page.lock();
    page.journal.waiting.shift()('ok');
    await flush();
    assert.strictEqual(open.state, null);
    page.unlock();
    await flush();
    assert.strictEqual(open.state, 'unconfirmed');
    assert.strictEqual(open.result.value, undefined, 'the answer itself is gone');
    assert.strictEqual(page.notices.length, 0, 'the view says it');
    page.journal.next = 'ok';
    page[press]('other');
    await flush();
    // Made twice, it would be there twice. A value may be set again.
    assert.strictEqual(page.questions.length, press === 'add' ? 1 : 0);
    assert.strictEqual(page.journal.writes, press === 'add' ? 1 : 2);
  });
}

// Still on its way when the owner says to go on with another one, and when that is.
async function overtaking({ press = 'press', first = ['old one'], ask = true } = {}) {
  const page = await makePage();
  page.journal.next = 'hold';
  for (const [what, options] of first.map((one) => [].concat(one))) page[press](what, options);
  await flush();
  page.lock();
  await flush();
  page.unlock();
  await flush();
  page.journal.next = 'ok';
  if (ask) page.answers.push(true);
  const next = page[press]('newer');
  await flush();
  return {
    page, next,
    ends: async (how) => { page.journal.waiting.splice(0).forEach((end) => end(how)); await flush(); },
    is: (state, writes, commits, what) => assert.deepStrictEqual([next.state, page.journal.writes, page.journal.commits], [state, writes, commits], what),
  };
}

for (const [press, how, state, commits] of [
  ['press', 'ok', 'saved', ['old one', 'newer']],
  ['press', 'refuse', 'saved', ['newer']],
  ['press', 'no-answer', 'not_sent', []],
  ['press', 'commit-500', 'not_sent', ['old one']],
  ['add', 'ok', 'unconfirmed', ['old one']],
  ['add', 'refuse', 'saved', ['newer']],
  ['add', 'no-answer', 'not_sent', []],
]) {
  test(`a yes to a ${press === 'add' ? 'thing added' : 'value'} waits for one from before a lock that is still on its way, answered ${how}`, async () => {
    const { page, next, ends, is } = await overtaking({ press });
    assert.strictEqual(page.questions.length, 1);
    await page.clock.advance(20000);
    is(null, 1, [], 'nothing goes while it is on its way');
    await ends(how);
    const sent = state === 'saved' ? 2 : 1;
    is(state, sent, commits);
    await page.clock.advance(120000);
    is(state, sent, commits, 'nor later, by itself');
    if (state === 'saved') return;
    // Pressed again, it is known to be over. Only what may be there is asked about.
    page.answers.push(true);
    const again = page[press]('newer');
    await flush();
    assert.deepStrictEqual([again.state, page.questions.length, page.journal.writes], ['saved', 2, 2]);
    assert.strictEqual(page.journal.commits.at(-1), 'newer');
    assert.strictEqual(next.state, state);
  });

  test(`a ${press === 'add' ? 'thing added' : 'value'} before a lock, answered ${how} while the question is up`, async () => {
    const { page, ends, is } = await overtaking({ press, ask: false });
    is(null, 1, []);
    assert.strictEqual(page.questions.length, 1);
    await ends(how);
    is(null, 1, how === 'ok' || how.startsWith('commit') ? ['old one'] : [], 'only the owner sends it');
    page.sayYes();
    await flush();
    is(state, state === 'saved' ? 2 : 1, commits);
  });
}

test('one from before a lock that never ends: after half a minute the next isn\'t sent, and nothing goes when it lands', async () => {
  const { page, ends, is } = await overtaking();
  await page.clock.advance(29000);
  is(null, 1, []);
  await page.clock.advance(1500);
  is('not_sent', 1, []);
  // Again, and the same: the control is free in between.
  page.answers.push(true);
  const again = page.press('newer');
  await page.clock.advance(31000);
  assert.deepStrictEqual([again.state, page.questions.length], ['not_sent', 2]);
  await ends('ok');
  await page.clock.advance(120000);
  is('not_sent', 1, ['old one']);
  const last = page.press('newer');
  await flush();
  assert.deepStrictEqual([last.state, page.questions.length, page.journal.commits], ['saved', 2, ['old one', 'newer']]);
});

for (const [what, stop, state] of [
  ['another lock', async (page) => { page.lock(); await flush(); page.unlock(); }, 'not_sent'],
  ['a lost link', (page) => page.setLink(false), 'not_sent'],
  ['leaving', (page) => page.leave(), 'dropped'],
]) {
  test(`${what} during that wait ends it, and nothing goes when the first lands`, async () => {
    const { page, ends, is } = await overtaking();
    await stop(page);
    await flush();
    is(state, 1, []);
    if (what === 'leaving') assert.deepStrictEqual(page.notices.map((one) => one.title), [page.window.SolWrites.unsettledText('not_sent')]);
    if (what === 'a lost link') page.setLink(true);
    await ends('ok');
    await page.clock.advance(120000);
    is(state, 1, ['old one']);
  });
}

test('one from before two locks is waited for too, and so is each of several', async () => {
  const { page, next, ends, is } = await overtaking({ first: ['old one', ['another', { subject: 'two' }]], ask: false });
  page.lock();
  await flush();
  page.unlock();
  await flush();
  assert.notStrictEqual(next.state, 'saved');
  page.answers.push(true);
  const again = page.press('newest');
  await flush();
  assert.strictEqual(page.journal.writes, 2);
  page.journal.waiting.shift()('ok');
  await flush();
  assert.deepStrictEqual([again.state, page.journal.writes], [null, 2], 'the other is still on its way');
  await ends('ok');
  assert.deepStrictEqual([again.state, page.journal.commits], ['saved', ['old one', 'another', 'newest']]);
});

for (const press of ['press', 'add']) {
  for (const status of ['401', '403']) {
    test(`one from before a lock that isn't allowed any more, ${status}: the next ${press} isn't sent while access is looked up`, async () => {
      for (const answered of ['after the yes', 'while the question is up']) {
        const { page, ends, is } = await overtaking({ press, ask: answered === 'after the yes' });
        page.journal.accessHeld = true;
        await ends(status);
        if (answered !== 'after the yes') page.sayYes();
        await flush();
        is('not_sent', 1, [], answered);
        assert.strictEqual(page.journal.accessReads, 1, 'access is looked up');
        await page.clock.advance(120000);
        is('not_sent', 1, [], answered);
      }
    });
  }
}

test('once it has gone behind the first, the time it waited for that is over', async () => {
  const { page, next, ends } = await overtaking();
  await page.clock.advance(25000);
  page.journal.next = 'hold';
  await ends('ok');
  assert.strictEqual(page.journal.writes, 2);
  await page.clock.advance(10000);
  assert.strictEqual(next.state, null, 'it was sent');
  await ends('ok');
  assert.deepStrictEqual([next.state, page.journal.commits], ['saved', ['old one', 'newer']]);
});

test('one from before a lock is waited for also when another kind of change was lost since', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  page.press('on, old', { subject: 'two', kind: 'on' });
  await flush();
  page.lock();
  page.unlock();
  await flush();
  page.journal.next = 'no-answer';
  page.press('off', { kind: 'off' });
  await page.clock.advance(40000);
  page.journal.next = 'ok';
  page.answers.push(true);
  const next = page.press('on, newer', { kind: 'on' });
  await flush();
  assert.deepStrictEqual([next.state, page.journal.writes, page.journal.commits], [null, 2, []]);
  page.journal.waiting.splice(0).forEach((end) => end('ok'));
  await flush();
  assert.deepStrictEqual([next.state, page.journal.commits], ['saved', ['on, old', 'on, newer']]);
});

test('a change that ends while it waits is let go of, though the one before it never ends', async () => {
  for (const ends of ['a lock', 'half a minute', 'a lost link']) {
    const { page } = await overtaking({ ask: false });
    page.answers.push(true);
    // Another text, so that the first press here ends and only this one waits.
    const kept = (() => {
      const send = () => page.ctx.read('/api/thing', { method: 'PUT', body: '{"value":"newest"}' });
      page.press('newest', { send });
      return new WeakRef(send);
    })();
    await flush();
    assert.strictEqual(page.journal.writes, 1);
    if (ends === 'a lock') page.lock();
    else if (ends === 'a lost link') page.setLink(false);
    else await page.clock.advance(31000);
    await flush();
    await collected();
    assert.strictEqual(kept.deref(), undefined, ends);
    assert.strictEqual(page.journal.waiting.length, 1, 'the first is still out');
  }
});

for (const [how, state, commits] of [
  ['ok', 'saved', ['on', 'off']],
  ['refuse', 'saved', ['off']],
  ['no-answer', 'not_sent', []],
  ['401', 'not_sent', []],
  [null, 'not_sent', []],
]) {
  test(`off after a lock, with on still on its way, ${how ? `answered ${how}` : 'which never ends'}: it waits, and isn't asked about`, async () => {
    for (const repeatable of [true, false]) {
      const page = await makePage();
      page.journal.next = 'hold';
      page.press('on', { kind: 'on', repeatable });
      await flush();
      page.lock();
      page.unlock();
      await flush();
      page.journal.next = 'ok';
      const off = page.press('off', { kind: 'off', repeatable });
      await page.clock.advance(20000);
      assert.deepStrictEqual([off.state, page.questions.length, page.journal.writes, page.journal.commits], [null, 0, 1, []]);
      if (how) page.journal.waiting.splice(0).forEach((end) => end(how));
      else await page.clock.advance(11000);
      await flush();
      assert.deepStrictEqual([off.state, page.questions.length, page.journal.commits], [state, 0, commits]);
      page.journal.waiting.splice(0).forEach((end) => end('ok'));
      await page.clock.advance(120000);
      assert.strictEqual(page.journal.writes, state === 'saved' ? 2 : 1, 'nothing goes later by itself');
      // The next press goes, once the first is over.
      if (state === 'saved') continue;
      const again = page.press('off', { kind: 'off', repeatable });
      await flush();
      assert.deepStrictEqual([again.state, page.journal.commits.at(-1)], ['saved', 'off']);
    }
  });
}

for (const [what, stop, state] of [
  ['another lock', async (page) => { page.lock(); await flush(); page.unlock(); }, 'not_sent'],
  ['leaving', (page) => page.leave(), 'dropped'],
  ['a lost link', (page) => page.setLink(false), 'not_sent'],
  ['the end of access', (page) => page.window.SolWrites.dropAll(), 'dropped'],
  ['another journal at this address', (page) => page.window.SolWrites.otherJournal(), 'not_sent'],
]) {
  test(`${what} ends off while it waits for on, and nothing goes when that lands`, async () => {
    const page = await makePage();
    page.journal.next = 'hold';
    page.press('on', { kind: 'on' });
    await flush();
    page.lock();
    page.unlock();
    await flush();
    page.journal.next = 'ok';
    const off = page.press('off', { kind: 'off' });
    await flush();
    assert.strictEqual(off.state, null);
    await stop(page);
    await flush();
    assert.strictEqual(off.state, state);
    if (what === 'a lost link') page.setLink(true);
    page.journal.waiting.splice(0).forEach((end) => end('ok'));
    await page.clock.advance(120000);
    assert.deepStrictEqual([page.journal.writes, page.journal.commits], [1, ['on']]);
  });
}

test('off that ended while it waited for on is not asked about afterwards', async () => {
  const page = await makePage();
  page.journal.next = 'no-answer';
  page.press('off', { subject: 'two', kind: 'off' });
  await page.clock.advance(40000);
  page.journal.next = 'hold';
  page.press('on', { kind: 'on' });
  await flush();
  page.lock();
  page.unlock();
  await flush();
  page.journal.next = 'ok';
  page.answers.push(true);
  const off = page.press('off', { kind: 'off' });
  await page.clock.advance(31000);
  assert.deepStrictEqual([off.state, page.questions.length], ['not_sent', 0]);
  page.journal.waiting.splice(0).forEach((end) => end('ok'));
  await page.clock.advance(120000);
  assert.deepStrictEqual([page.questions.length, page.journal.commits], [0, ['on']]);
});

test('a change that ended while it waited reads no saved state for one lost before it', async () => {
  const stops = [(page) => page.lock(), (page) => page.setLink(false), (page) => page.clock.advance(31000)];
  for (const stop of stops) {
    const page = await makePage();
    page.journal.next = 'hold';
    page.press('on, old', { subject: 'two', kind: 'on' });
    await flush();
    page.lock();
    page.unlock();
    await flush();
    page.journal.next = 'no-answer';
    page.press('off', { kind: 'off' });
    await page.clock.advance(40000);
    page.journal.next = 'ok';
    page.answers.push(true);
    const next = page.press('on, newer', { kind: 'on' });
    await flush();
    const reads = page.journal.reads;
    await stop(page);
    await flush();
    assert.deepStrictEqual([page.journal.writes, page.journal.reads], [2, reads]);
    // Behind a lock nobody is told yet.
    assert.strictEqual(next.state, stop === stops[0] ? null : 'not_sent');
  }
});

test('off waits for an old on, and the newer on for off, so the newest is what stays', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  page.press('on, old', { kind: 'on' });
  await flush();
  page.lock();
  page.unlock();
  await flush();
  page.journal.next = 'commit-no-answer';
  const off = page.press('off', { kind: 'off' });
  await page.clock.advance(10000);
  assert.deepStrictEqual([off.state, page.journal.writes], [null, 1]);
  page.journal.waiting.splice(0).forEach((end) => end('ok'));
  await page.clock.advance(40000);
  assert.deepStrictEqual(page.journal.commits, ['on, old', 'off']);
  page.journal.next = 'ok';
  page.answers.push(true);
  const newer = page.press('on, newer', { kind: 'on' });
  await flush();
  assert.deepStrictEqual([newer.state, page.journal.commits.at(-1)], ['saved', 'on, newer']);
});

test('a change whose link or page went with the yes is let go of, and reads nothing more', async () => {
  for (const ends of ['a link lost while the question is up', 'a lock with the yes', 'a lock in the wait']) {
    const { page } = await overtaking({ ask: false });
    const during = ends === 'a lock in the wait';
    let answer;
    page.answers.push(during ? true : new Promise((give) => { answer = give; }));
    const kept = (() => {
      const send = () => page.ctx.read('/api/thing', { method: 'PUT', body: '{"value":"newest"}' });
      page.press('newest', { send });
      return new WeakRef(send);
    })();
    await flush();
    if (ends === 'a link lost while the question is up') page.setLink(false);
    answer?.(true);
    if (ends !== 'a link lost while the question is up') page.lock();
    await flush();
    const reads = page.journal.reads;
    await collected();
    assert.strictEqual(kept.deref(), undefined, ends);
    page.journal.waiting.splice(0).forEach((end) => end('ok'));
    await page.clock.advance(120000);
    assert.deepStrictEqual([page.journal.writes, page.journal.reads], [1, reads], ends);
  }
});

test('nothing of the subject is stored over a lock, and the next page knows no number of it', async () => {
  const stored = [];
  for (const subject of ['the first words', 'other words']) {
    const page = await makePage();
    page.journal.next = 'hold';
    page.press('on', { subject, kind: 'on' });
    await flush();
    page.lock();
    stored.push(JSON.stringify([...page.storage]));
    page.unlock();
    await flush();
    stored.push(JSON.stringify([...page.storage]));
  }
  // The view and the kind are the same, so what is stored is too.
  assert.deepStrictEqual(stored.slice(0, 2), stored.slice(2));
  assert.ok(stored.every((one) => !/words/.test(one)));
});

test('one of another kind may still be on its way', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  for (const kind of ['colour', 'size']) page.press(`old ${kind}`, { subject: kind, kind });
  await flush();
  page.lock();
  page.unlock();
  await flush();
  page.journal.next = 'ok';
  page.answers.push(true);
  const next = page.press('newer', { subject: 'colour', kind: 'colour' });
  await flush();
  assert.strictEqual(next.state, null);
  page.journal.waiting.shift()('ok');
  await flush();
  assert.deepStrictEqual([next.state, page.journal.commits], ['saved', ['old colour', 'newer']]);
});

test('only one of the same kind is waited for', async () => {
  for (const [kind, waits] of [['colour', true], ['size', false], [undefined, false]]) {
    const page = await makePage();
    page.journal.next = 'hold';
    page.press('old one', { subject: 'colour of a', kind: 'colour' });
    await flush();
    page.lock();
    page.unlock();
    await flush();
    page.journal.next = 'ok';
    page.answers.push(true);
    const next = page.press('newer', { subject: 'of b', kind });
    await flush();
    assert.deepStrictEqual([next.state, page.questions.length], waits ? [null, 1] : ['saved', 0], `${kind}`);
  }
});

for (const [mode, state] of [['ok', 'unconfirmed'], ['refuse', 'unconfirmed'], ['no-answer', 'unconfirmed'], ['proxy-refused', 'not_sent']]) {
  test(`answered ${mode} behind the lock with its view still there: the view says it, and no notice does`, async () => {
    const page = await makePage();
    page.journal.next = 'hold';
    const open = page.add('new');
    await flush();
    page.lock();
    page.journal.waiting.shift()(mode);
    await flush();
    page.unlock();
    await flush();
    assert.strictEqual(open.state, state);
    assert.strictEqual(page.notices.length, 0);
  });
}

for (const [mode, text] of [['refuse', 'not_sent'], ['no-answer', 'unconfirmed'], ['proxy-refused', 'not_sent'], ['ok', null]]) {
  for (const when of ['behind the lock', 'after the unlock']) {
    test(`left, then a lock, then answered ${mode} ${when}: ${text ? 'said in a notice, once, in the shell\'s words' : 'nothing is said'}`, async () => {
      const page = await makePage();
      page.journal.next = 'hold';
      page.add('new');
      await flush();
      page.leave();
      page.lock();
      if (when === 'after the unlock') page.unlock();
      page.journal.waiting.shift()(mode);
      await flush();
      if (when === 'behind the lock') {
        assert.strictEqual(page.notices.length, 0, 'nothing is said behind the lock');
        page.unlock();
        await flush();
      }
      page.lock();
      page.unlock();
      await flush();
      assert.deepStrictEqual(page.notices.map(({ title, action }) => [title, action]),
        text ? [[page.window.SolWrites.unsettledText(text), '/app/things/']] : []);
    });
  }
}

test('answered behind the lock, and nothing to read it from: it can\'t be confirmed, and the next one asks', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  const open = page.add('new', { check: undefined, shown: undefined });
  await flush();
  page.lock();
  page.journal.waiting.shift()('ok');
  await flush();
  page.unlock();
  await flush();
  assert.strictEqual(open.state, 'unconfirmed');
  page.add('new', { check: undefined, shown: undefined });
  await flush();
  assert.strictEqual(page.questions.length, 1);
  assert.strictEqual(page.journal.writes, 1);
});

test('refused behind the lock: the next one doesn\'t ask', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  const open = page.add('new');
  await flush();
  page.lock();
  page.journal.waiting.shift()('refuse');
  await flush();
  page.unlock();
  await flush();
  assert.strictEqual(open.state, 'unconfirmed', 'the reason is gone');
  page.journal.next = 'ok';
  page.add('new');
  await flush();
  assert.strictEqual(page.questions.length, 0);
  assert.strictEqual(page.journal.writes, 2);
});

test('one that was waiting for an older one wasn\'t sent, and one asking about the same one from before can\'t be confirmed', async () => {
  const { page, newer } = await overlapped();
  page.lock();
  page.unlock();
  await flush();
  assert.strictEqual(newer.state, 'not_sent');

  const other = await makePage();
  other.journal.next = 'no-answer';
  other.add('new');
  await flush();
  const asking = other.add('new');
  await flush();
  assert.strictEqual(other.questions.length, 1);
  other.lock();
  assert.ok(other.questions[0].aborted, 'the question goes with the lock');
  other.unlock();
  await flush();
  assert.strictEqual(asking.state, 'unconfirmed', 'the first may have been made');
  assert.strictEqual(other.journal.writes, 1);

  const different = await makePage();
  different.journal.next = 'no-answer';
  different.add('new');
  await flush();
  const second = different.add('another');
  await flush();
  different.lock();
  different.unlock();
  await flush();
  assert.strictEqual(second.state, 'not_sent', 'this one was never sent');
  assert.strictEqual(different.journal.writes, 1);
});

test('a press that gets here behind the lock is never sent, and is told so at the unlock', async () => {
  const page = await makePage();
  page.lock();
  const press = page.press('new');
  await page.clock.advance(120000);
  assert.strictEqual(press.state, null);
  page.unlock();
  await flush();
  assert.strictEqual(press.state, 'not_sent');
  assert.strictEqual(page.journal.writes, 0);
  page.press('new');
  await flush();
  assert.deepStrictEqual(page.journal.commits, ['new']);
});

test('one the phone app\'s proxy turned away behind the lock wasn\'t sent', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  const open = page.add('new');
  await flush();
  page.lock();
  page.journal.waiting.shift()('proxy-refused');
  await flush();
  page.unlock();
  await flush();
  assert.strictEqual(open.state, 'not_sent');
  page.journal.next = 'ok';
  page.add('new');
  await flush();
  assert.strictEqual(page.questions.length, 0);
  assert.deepStrictEqual(page.journal.commits, ['new']);
});

test('the view reads again after the unlock with its control already free', async () => {
  const page = await makePage();
  let busy = false;
  const reads = [];
  page.ctx.onReturn(() => { reads.push(busy ? 'busy' : 'free'); });
  page.journal.next = 'hold';
  busy = true;
  const open = page.press('new', { late: () => reads.push('late') });
  open.told.then(() => { busy = false; });
  await flush();
  page.lock();
  await page.clock.advance(5000);
  assert.deepStrictEqual(reads, []);
  page.unlock();
  await flush();
  assert.deepStrictEqual(reads, ['free']);
  // Its reply from before the lock, last of all, draws and says nothing.
  page.journal.waiting.shift()('ok');
  await flush();
  assert.strictEqual(open.state, 'unconfirmed');
  assert.deepStrictEqual([reads, page.notices], [['free'], []]);
  page.journal.next = 'ok';
  const next = page.press('other');
  await flush();
  assert.strictEqual(next.state, 'saved');
  assert.deepStrictEqual(page.journal.commits, ['new', 'other']);
});

test('told before the lock that it couldn\'t be confirmed, and saved after all: the same add asks', async () => {
  for (const when of ['before', 'behind', 'after']) {
    const page = await makePage();
    page.journal.next = 'hold';
    const open = page.add('new');
    await page.clock.advance(61000);
    assert.strictEqual(open.state, 'unconfirmed');
    const answer = async () => { page.journal.waiting.shift()('ok'); await flush(); };
    if (when === 'before') await answer();
    page.lock();
    if (when === 'behind') await answer();
    page.unlock();
    if (when === 'after') await answer();
    page.add('new');
    await flush();
    assert.strictEqual(page.questions.length, 1, when);
    assert.deepStrictEqual(page.journal.commits, ['new'], when);
  }
});

test('a value sent twice: the second one\'s answer behind the lock doesn\'t speak for the first', async () => {
  const page = await makePage();
  page.journal.next = 'no-answer';
  page.press('new');
  await flush();
  page.journal.next = 'hold';
  page.press('new');
  await flush();
  assert.strictEqual(page.journal.writes, 2);
  page.lock();
  page.journal.waiting.shift()('ok');
  await flush();
  // A read of the view's own that was out ends behind the lock.
  page.window.SolWrites.settled(page.ctx, 'one');
  assert.match(storedIn(page), UNREADABLE, 'only that one is open');
  page.unlock();
  page.press('other');
  await flush();
  assert.strictEqual(page.questions.length, 1);
});

test('a lock leaves nothing of what a lost change was, nor what the view wanted to hear', async () => {
  const page = await makePage();
  page.journal.next = 'no-answer';
  const kept = (() => {
    const [intent, shown, late] = [{ words: 'new' }, () => false, () => {}];
    page.press(intent, { shown, late });
    return [intent, shown, late].map((one) => new WeakRef(one));
  })();
  await flush();
  await collected();
  assert.ok(kept.every((one) => one.deref()), 'positive control: it is held until then');
  page.lock();
  await flush();
  await collected();
  assert.deepStrictEqual(kept.map((one) => one.deref()), [undefined, undefined, undefined]);
});

test('the owner\'s yes to one add doesn\'t outlive a lock', async () => {
  const before = await makePage();
  before.journal.next = 'no-answer';
  before.add('old');
  await flush();
  const page = await makePage(before);
  page.answers.push(true);
  page.journal.next = 'hold';
  page.add('new');
  await flush();
  assert.strictEqual(page.questions.length, 1);
  const writes = page.journal.writes;
  page.lock();
  page.unlock();
  page.add('new');
  await flush();
  assert.strictEqual(page.questions.length, 2);
  assert.strictEqual(page.journal.writes, writes);
});

test('another journal at this address: controls are freed, and nothing is kept of what was open', async () => {
  for (const locked of [false, true]) {
    const page = await makePage();
    page.journal.next = 'hold';
    const open = page.add('new');
    await flush();
    if (locked) page.lock();
    page.window.SolWrites.otherJournal();
    await flush();
    assert.strictEqual(open.state, locked ? null : 'unconfirmed');
    assert.strictEqual(page.storage.size, 0);
    if (locked) page.unlock();
    await flush();
    assert.strictEqual(open.state, 'unconfirmed');
    page.journal.waiting.shift()('ok');
    page.journal.next = 'ok';
    page.add('new');
    await flush();
    assert.strictEqual(page.questions.length, 0, 'the guard was for the other one');
    assert.strictEqual(page.storage.size, 0);
  }
});

test('an unlock is told once, and a cover that wasn\'t a lock changes nothing', async () => {
  const page = await makePage();
  page.journal.next = 'hold';
  const open = page.press('new');
  await flush();
  page.unlock();
  await flush();
  assert.strictEqual(open.state, null);
  page.journal.waiting.shift()('ok');
  await flush();
  assert.strictEqual(open.state, 'saved');
  assert.strictEqual(open.result.value !== undefined, true);
});

for (const [name, end] of [['leaves', (page) => page.leave()], ['loses access', (page) => page.window.SolWrites.dropAll()]]) {
  test(`a page that ${name} behind the lock is told nothing`, async () => {
    const page = await makePage();
    page.journal.next = 'hold';
    const open = page.press('new');
    await flush();
    page.lock();
    end(page);
    page.unlock();
    await flush();
    assert.strictEqual(open.state, 'dropped');
    assert.strictEqual(page.notices.length, 0);
  });
}

test('a settled change leaves no timer behind', async () => {
  const page = await makePage();
  page.press('new');
  await flush();
  assert.strictEqual(page.ctx.held().timeouts, 0);
});

(async () => {
  for (const [name, fn] of cases) {
    try {
      await fn();
    } catch (error) {
      error.message = `${name}: ${error.message}`;
      throw error;
    }
  }
  console.log(`DOM CASES: ${cases.length} passed`);
})().catch((error) => {
  console.error(error);
  process.exit(1);
});
