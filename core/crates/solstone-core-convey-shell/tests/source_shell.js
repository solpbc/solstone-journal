// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The shell's own reads, changes, returns and view lifetime, under a source's
// detail view in a test's document. `answer({ url, method, body, init })`
// stands for the journal: it returns `{ status, body }`, or a promise of it.
// Besides that it can return `LOST` for a request nobody answered, and add
// `cut: true` for a reply that ends part-way.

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
  const notices = [];
  const links = new Set();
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
    return new Response(out.body === undefined ? '' : JSON.stringify(out.body), { status });
  }

  const both = {
    AbortController, AbortSignal, Date: Clock, DOMException, Headers, ReadableStream, Response, TextDecoder, URL, WeakMap,
    clearTimeout,
    fetch,
    setTimeout,
  };
  if (!win.addEventListener) Object.assign(both, { addEventListener() {}, removeEventListener() {} });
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
      verify: async () => !lost,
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

  async function flush(turns = 14) {
    for (let i = 0; i < turns; i += 1) await new Promise((resolve) => setImmediate(resolve));
  }

  return {
    LOST,
    flush,
    limits,
    notices,
    questions,
    timers,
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

sourceShell.LOST = LOST;
module.exports = sourceShell;
