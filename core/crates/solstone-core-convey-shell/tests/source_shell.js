// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The shell's own reads, changes, returns and view lifetime, under a source's
// detail view in a test's document. `answer({ url, method, body, init })`
// stands for the journal: it returns `{ status, body }`, or a promise of it.
// Besides that it can return `LOST` for a request nobody answered, and add
// `cut: true` for a reply that ends part-way.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const SHELL = ['api.js', 'store.js', 'continuity.js', 'views.js', 'writes.js'];
const LOST = Symbol('no answer');
const CLOSE_BRACE = '\n  },\n';

// The page's own `visibleInterval`, taken from the shell script that has it.
function visibleIntervalOf(source) {
  const from = source.indexOf('\n  visibleInterval(fn, ms');
  const to = source.indexOf(CLOSE_BRACE, from);
  if (from < 0 || to < 0) throw new Error('visibleInterval not found in app.js');
  return `{${source.slice(from, to)}\n  }}`;
}

function sourceShell(manifestDir, { context, window: win, document: doc, answer, extras = {} }) {
  const read = (name) => fs.readFileSync(path.join(manifestDir, 'assets/static', name), 'utf8');
  const timers = new Map(); // the view's own, polls included
  const limits = new Map(); // how long a change may stay open
  const questions = [];
  const endings = []; // how each change ended, as the shell told the view
  const notices = [];
  const links = new Set();
  const heard = new Map(); // who listens on the window, by event
  let nextId = 1;
  let lost = false;
  let reply = null;
  let ahead = 0;
  class Clock extends Date {
    constructor(...args) { super(...(args.length ? args : [Clock.now()])); }
    static now() { return Date.now() + ahead; }
  }

  Object.defineProperty(doc, 'hidden', { configurable: true, get: () => doc.visibilityState === 'hidden' });

  function setTimeout(fn, ms) {
    const id = nextId++;
    const { stack } = new Error();
    if (/\bwaitFor \(api\.js/.test(stack)) setImmediate(fn);
    else if (/\blater \(writes\.js/.test(stack)) limits.set(id, { fn, ms });
    else if (!/\(api\.js/.test(stack)) timers.set(id, { fn, ms });
    return id;
  }
  function clearTimeout(id) {
    timers.delete(id);
    limits.delete(id);
  }
  // It stays until it is cleared: a test that takes it out and runs it finds
  // it there again.
  function setInterval(fn, ms) {
    const id = nextId++;
    const entry = {
      ms,
      fn: () => {
        timers.set(id, entry);
        return fn();
      },
    };
    timers.set(id, entry);
    return id;
  }

  async function fetch(url, init = {}) {
    const method = String(init.method || 'GET').toUpperCase();
    const body = init.body ? JSON.parse(init.body) : null;
    const out = await answer({ url: String(url), method, body, init });
    if (init.signal && init.signal.aborted) throw init.signal.reason;
    if (out === LOST) throw new Error('no answer');
    const status = out.status || 200;
    if (out.cut) {
      return new Response(new ReadableStream({
        pull(controller) { controller.error(new Error('cut off')); },
      }), { status });
    }
    return new Response(out.body === undefined ? '' : JSON.stringify(out.body), { status, headers: out.headers });
  }

  const both = {
    AbortController, AbortSignal, Date: Clock, DOMException, Headers, ReadableStream, Response, TextDecoder, URL, WeakMap,
    clearTimeout,
    fetch,
    setTimeout,
  };
  const { addEventListener: listen, removeEventListener: unlisten } = win;
  both.addEventListener = (type, fn) => {
    heard.set(type, (heard.get(type) || new Set()).add(fn));
    if (listen) listen.call(win, type, fn);
  };
  both.removeEventListener = (type, fn) => {
    heard.get(type)?.delete(fn);
    if (unlisten) unlisten.call(win, type, fn);
  };
  const tell = (type) => Array.from(heard.get(type) || []).forEach((fn) => fn({ type }));
  Object.assign(context, both);
  Object.assign(win, both, {
    AppServices: vm.runInContext(`(${visibleIntervalOf(read('app.js'))})`, context),
    SolQuestion: {
      ask: async (question) => {
        questions.push(question);
        return reply;
      },
    },
    appEvents: {
      buildChanged: () => false,
      linkLost: () => lost,
      onLink(fn) {
        links.add(fn);
        return () => links.delete(fn);
      },
      // It asks the journal.
      async verify() {
        await flush(2);
        return !lost;
      },
    },
    clearInterval: clearTimeout,
    location: Object.assign(win.location || {}, {
      href: 'http://journal.test' + ((win.location && win.location.pathname) || '/app/sources/'),
      origin: 'http://journal.test',
    }),
    setInterval,
  });
  win.AppServices.notifications = { show: (notice) => notices.push(notice) };
  SHELL.forEach((name) => vm.runInContext(read(name), context, { filename: name }));
  const { settle } = win.SolWrites;
  win.SolWrites.settle = async (...args) => {
    const result = await settle(...args);
    endings.push(result.state);
    return result;
  };

  async function flush(turns = 14) {
    for (let i = 0; i < turns; i += 1) await new Promise((resolve) => setImmediate(resolve));
  }

  return {
    LOST,
    endings,
    flush,
    limits,
    notices,
    questions,
    timers,
    unsettled: (state) => win.SolWrites.unsettledText(state),
    // What the owner says to the next questions.
    say(value) { reply = value; },
    link(up) {
      lost = !up;
      links.forEach((fn) => fn(lost));
      return flush();
    },
    show(visible) {
      doc.visibilityState = visible ? 'visible' : 'hidden';
      doc.fire({ type: 'visibilitychange' });
      return flush();
    },
    // As dashboard-lock.js and moves.js do it: the view stays behind the cover.
    lock() {
      win.solDashboardLock = { covered: true };
      tell('sol-dashboard-lock-engaged');
      tell('sol-dashboard-pin-needed');
      win.SolWrites.lock();
      return flush();
    },
    unlock() {
      win.solDashboardLock = { covered: false };
      tell('sol-dashboard-unlocked');
      return flush(40);
    },
    // Runs what is armed now, once.
    async tick(map = timers) {
      for (const [id, entry] of [...map]) {
        if (!map.delete(id)) continue;
        entry.fn();
      }
      await flush();
    },
    // Lets time go by for the changes that have no answer yet.
    async wait(ms) {
      ahead += ms;
      await this.tick(limits);
    },
    // Mounts a detail view in a real view context. Draws at once, as the page does.
    mount(slug, root, ready, matched) {
      const mounted = {};
      win.SolViews.register('sources', {
        mount(ctx) {
          mounted.ctx = Object.assign(ctx, extras);
          mounted.handle = win.SolSelectiveSync.getDetail(slug).mount(ctx, root, win.SolSelectiveSync, matched);
          return mounted.handle;
        },
      });
      win.SolViews.mount('sources', { reportReady: ready });
      return mounted;
    },
    dispose: () => win.SolViews.dispose(),
  };
}

// The cases of a lock that every change of a page has. `open(change)` answers
// with the page `h` and its journal `j`, `unsure(h)` is whether the page says
// that a change couldn't be confirmed, and `status` the address of what it
// shows. The journal's `fate` is 'held' for a change it makes and answers at
// `answer()`, and 'slow' for one it makes only then, or never gets, with
// `turnAway()`. In `idle`, `move(j)` is
// something new at the journal while nothing is out, and `shows(h)` whether the
// page has it. `ask(h)` opens a change's dialog, and `fill(h)` leaves its draft.
sourceShell.lockCases = async function lockCases(test, changes, { open, unsure, status, idle }) {
  const reads = (h) => h.requests.filter((one) => one.method === 'GET' && one.url.split('?')[0] === status).length;
  const waiting = (h) => h.root.querySelectorAll('button').filter((button) => button.disabled).length;
  for (const [state, { change, move, shows }] of Object.entries(idle)) {
    await test(`locked with nothing out, ${state}: one read makes the page current, and its next action works`, async () => {
      const { h, j } = await open(change);
      const polls = h.shell.timers.size;
      await h.shell.lock();
      assert.strictEqual(h.shell.timers.size, 0, 'no poll behind the lock');
      move(j);
      const before = reads(h);
      await h.shell.unlock();
      assert.strictEqual(reads(h) - before, 1, 'one new read');
      assert.ok(shows(h), h.root.textContent.slice(0, 400));
      assert.strictEqual(h.shell.timers.size, polls, 'its poll goes on');
      j.readFails = LOST;
      await h.shell.show(false);
      await h.shell.show(true);
      assert.strictEqual(h.shell.timers.size, polls, 'also after a read that failed');
      j.readFails = null;
      await change.press(h);
      assert.ok(change.made(h, j));
      h.shell.dispose();
    });
  }

  for (const [name, change] of Object.entries(changes)) {
    if (change.fill || change.ask) {
      await test(`${name}: locked with its ${change.fill ? 'draft' : 'dialog'} open: it is still there, and works`, async () => {
        const { h, j } = await open(change);
        await (change.fill || change.ask)(h);
        const confirm = h.root.querySelector('[data-modal-confirm]');
        const before = reads(h);
        await h.shell.lock();
        await h.shell.unlock();
        assert.strictEqual(reads(h) - before, 1, 'one new read');
        if (change.ask) {
          assert.ok(Boolean(confirm) && h.root.querySelector('[data-modal-confirm]') === confirm);
          confirm.click();
          await h.shell.flush();
        } else {
          assert.ok(change.kept(h));
          await change.press(h);
        }
        assert.ok(change.made(h, j), h.root.textContent.slice(0, 400));
        assert.deepStrictEqual([j.sent.length, j.made], [1, 1]);
        h.shell.dispose();
      });
    }

    await test(`${name}: a return while it is out is read for once, when it has been answered`, async () => {
      const { h, j } = await open(change);
      j.fate = 'held';
      await change.press(h);
      const before = reads(h);
      await h.shell.show(false);
      await h.shell.show(true);
      assert.strictEqual(reads(h), before, 'not while it is out');
      j.answer();
      await h.shell.flush();
      assert.strictEqual(reads(h) - before, 1, 'one new read');
      assert.ok(change.made(h, j));
      h.shell.dispose();
    });

    for (const behind of [true, false]) {
      await test(`${name}: locked while it is out, made, and answered ${behind ? 'behind the lock' : 'after the unlock'}: one read shows it`, async () => {
        const { h, j } = await open(change);
        j.fate = 'held';
        await change.press(h);
        await h.shell.lock();
        const before = reads(h);
        const drawn = h.root.textContent;
        if (behind) j.answer();
        await h.shell.flush();
        assert.strictEqual(h.root.textContent, drawn, 'nothing is told behind the lock');
        assert.strictEqual(reads(h), before, 'nothing is read behind the lock');
        await h.shell.unlock();
        assert.strictEqual(reads(h) - before, 1, 'one new read');
        if (!behind) j.answer();
        await h.shell.flush();
        assert.ok(change.made(h, j), h.root.textContent.slice(0, 400));
        assert.ok(!unsure(h));
        assert.deepStrictEqual([j.sent.length, j.made, h.shell.notices.length], [1, 1, 0]);
        h.shell.dispose();
      });
    }

    await test(`${name}: locked while it is out, and made only after the unlock: said to be in doubt, until the next return shows it`, async () => {
      const { h, j } = await open(change);
      j.fate = 'slow';
      await change.press(h);
      await h.shell.lock();
      const before = reads(h);
      await h.shell.unlock();
      assert.ok(unsure(h), h.root.textContent.slice(0, 400));
      assert.strictEqual(reads(h) - before, 1, 'one new read');
      if (change.kept) assert.ok(change.kept(h), 'the work stays');
      assert.strictEqual(waiting(h), 0, 'every control works');
      j.answer();
      await h.shell.flush();
      assert.ok(unsure(h), 'its late answer tells nothing');
      const again = reads(h);
      await h.shell.lock();
      await h.shell.unlock();
      assert.strictEqual(reads(h) - again, 1, 'one new read');
      assert.ok(change.made(h, j), h.root.textContent.slice(0, 400));
      assert.ok(!unsure(h));
      assert.deepStrictEqual([j.sent.length, j.made, h.shell.notices.length], [1, 1, 0]);
      h.shell.dispose();
    });

    await test(`${name}: locked while it is out, and still out at the next press: that asks first, and goes once the journal never got the first`, async () => {
      const { h, j } = await open(change);
      j.fate = 'slow';
      await change.press(h);
      await h.shell.lock();
      await h.shell.unlock();
      j.fate = null;
      h.shell.say(true);
      await change.press(h);
      assert.deepStrictEqual([h.shell.questions.length, j.sent.length, j.made], [1, 1, 0], 'nothing passes the one that is out');
      j.turnAway();
      await h.shell.flush();
      assert.deepStrictEqual([h.shell.questions.length, j.sent.length, j.made], [1, 2, 1]);
      assert.ok(change.made(h, j));
      assert.ok(!unsure(h));
      h.shell.dispose();
    });

    await test(`${name}: locked while it is out, and out for good: the next press sends nothing and says so, and one after it has ended works`, async () => {
      const { h, j } = await open(change);
      j.fate = 'slow';
      await change.press(h);
      await h.shell.lock();
      await h.shell.unlock();
      j.fate = null;
      h.shell.say(true);
      await change.press(h);
      await h.shell.wait(31000);
      assert.deepStrictEqual([j.sent.length, j.made], [1, 0], 'nothing goes');
      assert.ok(h.root.textContent.includes(h.shell.unsettled('not_sent')), h.root.textContent.slice(0, 400));
      if (change.kept) assert.ok(change.kept(h), 'the work stays');
      assert.strictEqual(waiting(h), 0, 'every control works');
      j.turnAway();
      await h.shell.flush();
      assert.deepStrictEqual([j.sent.length, j.made], [1, 0], 'nor by itself');
      await change.press(h);
      assert.deepStrictEqual([h.shell.questions.length, j.sent.length, j.made], [1, 2, 1]);
      assert.ok(change.made(h, j));
      h.shell.dispose();
    });
  }
};

sourceShell.LOST = LOST;
// By the phone's own proxy, so it never reached the journal.
sourceShell.TURNED_AWAY = { status: 403, headers: { 'X-SPL-Loopback-Refused': '1' } };
module.exports = sourceShell;
