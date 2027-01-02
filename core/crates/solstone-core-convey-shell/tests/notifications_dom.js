// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

'use strict';

const assert = require('node:assert');
const path = require('node:path');
const {
  flush,
  deferred,
  makeStorage,
  makeAppEvents,
  jsonResponse,
  createWindow,
  createRunner,
} = require('./notice_dom_harness');

const conveyDir = path.resolve(__dirname, '..');
const staticDir = path.join(conveyDir, 'assets', 'static');
const noticesJsPath = path.join(conveyDir, 'assets', 'notifications', 'notifications.js');
const noticeContextPath = path.join(staticDir, 'notice_context.js');
const statusPanePath = path.join(staticDir, 'status_pane.js');
const writesJsPath = path.join(staticDir, 'writes.js');
const weekJsPath = path.resolve(conveyDir, '../solstone-core-home-web/assets/week.js');

const ID1 = '11111111111111111111111111111111';
const ID2 = '22222222222222222222222222222222';
const ID3 = '33333333333333333333333333333333';
const INTENT1 = 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa';

function makeItem(id, overrides = {}) {
  return {
    id,
    kind: 'backup',
    state: 'event',
    title: `Notice ${id.slice(0, 4)}`,
    body: `Body for ${id.slice(0, 4)}`,
    created_at: '2026-04-05T12:00:00Z',
    read: false,
    revision: 1,
    attention_revision: 1,
    target: '/app/backup/',
    ...overrides,
  };
}

function makeCtx(win, opts = {}) {
  const cleanups = [];
  const globals = [];
  const readyStates = [];
  const appEvents = opts.appEvents || makeAppEvents();
  const ctx = {
    disposed: false,
    fetch: opts.fetch || win.fetch,
    history: opts.history || {
      pushed: [], replaced: [], told: null,
      push(p, options) { this.pushed.push(p); this.told = options; },
      replace(p, options) { this.replaced.push(p); this.told = options; }
    },
    storage: opts.storage,
    ready(state) { readyStates.push(state); },
    on(target, type, fn, o) {
      target.addEventListener(type, fn, o);
      cleanups.push(() => target.removeEventListener(type, fn, o));
    },
    listen(tract, fn) {
      const off = appEvents.listen(tract, fn);
      cleanups.push(off);
      return off;
    },
    onConnectionState(fn) {
      const off = appEvents.onConnectionState(fn);
      cleanups.push(off);
      return off;
    },
    observe(obs) {
      cleanups.push(() => obs.disconnect());
    },
    onReturn(fn) { ctx.back = fn; return () => {}; },
    place: opts.place || null,
    keep(hooks) { ctx.kept = hooks; },
    setTimeout: (fn, ms) => (win.setTimeout ? win.setTimeout(fn, ms) : setTimeout(fn, ms).unref()),
    clearTimeout: (id) => (win.clearTimeout ? win.clearTimeout(id) : clearTimeout(id)),
    global(name, value) {
      const had = Object.prototype.hasOwnProperty.call(win, name);
      const prev = win[name];
      win[name] = value;
      globals.push(() => {
        if (had) win[name] = prev;
        else delete win[name];
      });
    },
    onDispose(fn) { cleanups.push(fn); },
    dispose() {
      if (ctx.disposed) return;
      ctx.disposed = true;
      while (cleanups.length) { try { cleanups.pop()(); } catch (_) {} }
      while (globals.length) { try { globals.pop()(); } catch (_) {} }
    },
    readyStates,
    appEvents,
  };
  return ctx;
}

// What a view asks of the shell about locks: whether the PIN was needed since.
function addVisits(win) {
  let locks = 0;
  win.addEventListener('sol-dashboard-pin-needed', () => { locks += 1; });
  win.solContinuity = { visit() { const now = locks; return () => now === locks; } };
}

function lock(env) {
  env.window.solDashboardLock.covered = true;
  env.window.dispatchEvent('sol-dashboard-pin-needed');
}

function unlock(env) {
  env.window.solDashboardLock.covered = false;
  env.window.dispatchEvent('sol-dashboard-unlocked');
  env.ctx.back();
}

function mountNotifications(opts = {}) {
  const calls = [];
  const fetchImpl = async (url, init = {}) => {
    calls.push({ url: String(url), method: init.method || 'GET', body: init.body ? JSON.parse(init.body) : null });
    return opts.fetch(String(url), init);
  };
  const appEvents = opts.appEvents || makeAppEvents();
  const env = createWindow({
    pathname: opts.pathname || '/app/notifications/',
    search: opts.search || '',
    hash: opts.hash || '',
    fetch: fetchImpl,
    blockStorage: Boolean(opts.blockStorage),
    sessionStorage: opts.sessionStorage,
    extra: {
      appEvents,
      solRouter: { arrival: () => opts.arrival || 'push' },
      solDashboardLock: { covered: Boolean(opts.coveredLock) },
      AppServices: {
        escapeHtml(v) {
          return String(v ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
        },
        renderMarkdown(t) { return String(t ?? ''); },
      },
      ...(opts.extra || {}),
    },
  });
  addVisits(env.window);
  const root = env.document.createElement('main');
  root.id = 'notices-root';
  root.clientWidth = opts.clientWidth ?? 1024;
  env.document.body.appendChild(root);
  if (opts.coveredAttr) env.document.documentElement.setAttribute('data-dashboard-covered', '1');
  env.runFile(noticeContextPath);
  const ctx = makeCtx(env.window, { fetch: fetchImpl, appEvents, history: opts.history, storage: opts.storage, place: opts.place });
  if (opts.loadWeek) {
    // What the week's own changes use of the shell.
    Object.assign(env.window.solContinuity, { resting: () => false, onReturn: () => () => {} });
    env.window.SolStore = { createAbort: () => new AbortController() };
    Object.assign(appEvents, { linkLost: () => false, onLink: () => () => {} });
    env.runFile(writesJsPath);
    env.runFile(weekJsPath);
    ctx.read = ctx.write = (url, init) => fetchImpl(url, init).then((answer) => answer.json());
    ctx.view = 'notifications';
  }
  let registered = null;
  env.window.SolViews = { register(_name, def) { registered = def; } };
  env.runFile(path.join(staticDir, 'journal_clock.js'));
  if (opts.clock) env.window.JournalClock.seed(opts.clock);
  env.runFile(noticesJsPath);
  if (opts.host) env.window.__solstoneNoticeHost = opts.host;
  registered.mount(ctx);
  return { ...env, root, calls, ctx, appEvents, registered };
}

async function main() {
  const runner = createRunner('DOM CASES');

  await runner.test('notice_context boot attaches zero MutationObserver when idle, activates across SPA setIntent (including blocked storage), disconnects on settle, and holds 5xx retries until lifecycle recovery', async () => {
    const viewPosts = [];
    let viewMode = 'fail503';
    const env = createWindow({
      pathname: '/app/notifications/' + ID1,
      blockStorage: true,
      fetch: async (url, init) => {
        if (String(url).endsWith('/view')) {
          viewPosts.push({ url: String(url), body: JSON.parse(init.body) });
          if (viewMode === 'fail503') return jsonResponse(503, {});
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, item: makeItem(ID1, { read: true }) });
        }
        return jsonResponse(404, {});
      },
    });
    env.runFile(noticeContextPath);
    await flush();
    assert.strictEqual(env.document.activeObservers(), 0, 'zero observers attached when no intent stored');
    assert.strictEqual(env.document.totalObserversCreated(), 0, 'zero observers created when idle');

    // A separate SolNotice.create(...) instance (like notifications.js) sets an intent under blocked storage.
    const producer = env.window.SolNotice.create({
      document: env.document,
      location: env.window.location,
      fetch: env.window.fetch,
      global: env.window,
    });
    producer.setIntent({
      id: ID1,
      intent: INTENT1,
      target: '/app/backup/',
      generation: 'g1',
      revision: 1,
      attention_revision: 1,
    });
    await flush();
    assert.strictEqual(env.document.activeObservers(), 1, 'intent immediately arms boot observer');

    // Navigate SPA to /app/backup/ and mount ready DOM -> /view fails 503 -> observer disconnects to stop retry storms!
    env.window.location.pathname = '/app/backup/';
    env.document.body.innerHTML = '<div data-backup-root><div data-backup-loading hidden></div></div>';
    env.document.dispatchEvent('workspace:mounted');
    await flush();
    assert.strictEqual(viewPosts.length, 1);
    assert.strictEqual(env.document.activeObservers(), 0, '5xx /view disconnects observer to prevent mutation storm');

    // Further DOM mutations during 5xx retry hold do NOT retry /view.
    const extra = env.document.createElement('span');
    env.document.body.appendChild(extra);
    await flush();
    assert.strictEqual(viewPosts.length, 1, 'mutations do not storm /view during retry hold');

    // Lifecycle online recovery retries with the exact same operation_id, succeeds, clears intent, and leaves zero observers.
    viewMode = 'ok';
    env.window.dispatchEvent('online');
    await flush();
    assert.strictEqual(viewPosts.length, 2);
    assert.strictEqual(viewPosts[1].body.operation_id, viewPosts[0].body.operation_id, 'reuses pending operation_id');
    assert.strictEqual(producer.intent(), null, 'intent cleared after 200');
    assert.strictEqual(env.document.activeObservers(), 0, 'observer disconnected after settle');
  });

  await runner.test('destination ready while hidden, covered, or embedded-not-visible posts /view once when revealed (no heldReady latch)', async () => {
    const posts = [];
    const env = createWindow({
      pathname: '/app/backup/',
      fetch: async (url, init) => {
        if (String(url).endsWith('/view')) {
          posts.push(JSON.parse(init.body));
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, item: makeItem(ID1, { read: true }) });
        }
        return jsonResponse(404, {});
      },
      extra: {
        solDashboardLock: { covered: true },
        __solstoneNoticeHost: { visible: false },
      },
    });
    env.document.hidden = true;
    env.document.body.innerHTML = '<div data-backup-root><div data-backup-loading hidden></div></div>';
    env.window.sessionStorage.setItem('solstone:notice-intent', JSON.stringify({
      id: ID1, intent: INTENT1, operation_id: INTENT1, target: '/app/backup/', generation: 'g1', revision: 1, attention_revision: 1,
    }));
    env.runFile(noticeContextPath);
    await flush();
    assert.strictEqual(posts.length, 0, 'held while hidden, covered, and host not visible');

    // Reveal step-by-step: unhide -> still covered; unlock -> still host.visible=false; host visible -> posts /view ONCE!
    env.document.hidden = false;
    env.document.dispatchEvent('visibilitychange');
    await flush();
    assert.strictEqual(posts.length, 0, 'still held while covered');

    env.window.solDashboardLock.covered = false;
    env.window.dispatchEvent('sol-dashboard-unlocked');
    await flush();
    assert.strictEqual(posts.length, 0, 'still held while host visible=false');

    env.window.__solstoneNoticeHost = { visible: true };
    env.window.dispatchEvent('solstone:notice-host');
    await flush();
    assert.strictEqual(posts.length, 1, 'posts /view once all visibility conditions clear');
    assert.strictEqual(env.document.activeObservers(), 0, 'observer disconnected after /view');
  });

  await runner.test('status_pane door count does not fetch while closed, registers one onConnectionState handler, updates on open/SSE/reconnect, discards stale responses, and keeps zero/unknown digit-free', async () => {
    const noticeCalls = [];
    const staleGate = deferred();
    let callIdx = 0;
    const appEvents = makeAppEvents({ initialConnected: true });
    let mountCb = null;
    const env = createWindow({
      fetch: async (url) => {
        const u = String(url);
        if (u === '/api/notifications?limit=1') {
          const mine = ++callIdx;
          noticeCalls.push(mine);
          if (mine === 1) {
            await staleGate.promise;
            return jsonResponse(200, { unread_total: 9 });
          }
          if (mine === 2) return jsonResponse(200, { unread_total: 0 });
          return jsonResponse(503, {});
        }
        if (u === '/api/system/status') return jsonResponse(200, { capture: { status: 'active', clients: [] }, version: { current: '1.0' } });
        if (u === '/api/shell/badges') return jsonResponse(200, { home: { issues: 0, severity: null }, curation: 0, import: 0 });
        return jsonResponse(200, {});
      },
      extra: {
        appEvents,
        whenShellReady(fn) { fn(); },
        bindWorkspaceMount(fn) { mountCb = fn; fn(); },
        setInterval() { return 0; },
        clearInterval() {},
        setTimeout() { return 0; },
        clearTimeout() {},
        requestAnimationFrame() { return 0; },
        AppServices: { escapeHtml: (s) => String(s ?? ''), sameOriginPath: (p) => p, notifications: { getHistory: () => [], _getRelativeTime: () => '', _resolveIcon: () => '' }, quietNotifs: { getAll: () => [] } },
      },
    });
    env.document.body.innerHTML = '<div id="status-pane" hidden><span id="notice-history-count"></span></div>';
    env.runFile(statusPanePath);
    await flush();
    assert.strictEqual(appEvents.connectionListenerCount(), 1, 'status_pane registers exactly one onConnectionState handler');
    assert.strictEqual(noticeCalls.length, 0, 'no /api/notifications fetch while status pane closed');

    appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    appEvents.setConnected(false);
    appEvents.setConnected(true);
    await flush();
    assert.strictEqual(noticeCalls.length, 0, 'still zero fetches while pane closed');

    // Open Health workspace -> fetch #1 starts (held), then SSE emits -> fetch #2 resolves with 0 (digit-free), then stale #1 (9) arrives and is discarded!
    const host = env.document.createElement('section');
    host.id = 'healthSystemDetails';
    env.document.body.appendChild(host);
    mountCb();
    await flush(4);
    assert.strictEqual(noticeCalls.length, 1);

    appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    const slot = env.document.getElementById('notice-history-count');
    assert.ok(slot.textContent.length > 0 && !/\d/.test(slot.textContent), `zero unread is digit-free: ${slot.textContent}`);

    staleGate.resolve();
    await flush();
    assert.ok(!/\d/.test(slot.textContent), `stale unread_total=9 discarded: ${slot.textContent}`);

    // Reconnect while open fetches #3 (503) -> unknown copy is also digit-free.
    appEvents.setConnected(false);
    appEvents.setConnected(true);
    await flush();
    assert.strictEqual(noticeCalls.length, 3);
    assert.ok(slot.textContent.length > 0 && !/\d/.test(slot.textContent), `unknown state is digit-free: ${slot.textContent}`);
  });

  await runner.test('notice groups and times follow the journal over New Year', async () => {
    const clock = { tz: 'America/Denver', now_ms: Date.parse('2027-01-01T01:00Z') };
    const items = [makeItem(ID1, { created_at: '2026-12-31T21:00Z' }), makeItem(ID2, { created_at: '2027-01-01T00:30Z' })];
    const env = mountNotifications({ clock, fetch: async () => jsonResponse(200, {
      protocol_version: 1, generation: 'g1', revision: 1, unread_total: 2, total: 2, items,
    }) });
    await flush();
    const html = env.root.textContent;
    assert.ok(html.includes(env.window.JournalI18n.render('journal.window.notifications.group.today')), html);
    assert.ok(!html.includes(env.window.JournalI18n.render('journal.window.notifications.group.yesterday')), html);
    assert.ok(html.includes('2026') && !html.includes('Jan 1, 2027'), html);
    env.ctx.dispose();
  });

  await runner.test('storage adapter is instantiated once per mount using pageWin and preserves pending writes under blocked storage', async () => {
    let probes = 0;
    const baseStore = makeStorage();
    const countedStore = {
      getItem: (k) => baseStore.getItem(k),
      setItem: (k, v) => { if (k === 'solstone:notice-probe') probes += 1; baseStore.setItem(k, v); },
      removeItem: (k) => baseStore.removeItem(k),
    };
    let readAttempt = 0;
    const opIds = [];
    const env = mountNotifications({
      sessionStorage: countedStore,
      fetch: async (url, init) => {
        if (url.startsWith('/api/notifications?')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, total: 1, items: [makeItem(ID1)] });
        }
        if (url === `/api/notifications/${ID1}/read`) {
          opIds.push(JSON.parse(init.body).operation_id);
          readAttempt += 1;
          if (readAttempt === 1) throw new Error('no answer');
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, unread_total: 0, item: makeItem(ID1, { read: true, attention_revision: 2 }) });
        }
        if (url === `/api/notifications/${ID1}`) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, item: makeItem(ID1) });
        return jsonResponse(404, {});
      },
    });
    await flush();
    // Open notice and click Mark read twice (first gets no answer and isn't seen to be kept, second succeeds with same operation_id).
    env.root.querySelector(`.notices-row[data-id="${ID1}"]`).click();
    await flush();
    env.root.querySelector('[data-action="read"]').click();
    await flush();
    assert.strictEqual(env.root.querySelector('[data-notice-write="unconfirmed"]') !== null, true, 'says it can\'t tell');
    env.root.querySelector('[data-action="read"]').click();
    await flush();
    assert.strictEqual(opIds.length, 2);
    assert.strictEqual(opIds[0], opIds[1], 'reused operation_id from persistent mount adapter');
    assert.strictEqual(probes, 2, 'only one probe for notice_context boot + one probe for notifications mount');

    // Under blocked sessionStorage, in-memory fallback adapter ALSO preserves pending operation_id across retries!
    const blockedOpIds = [];
    let blockedAttempt = 0;
    const blocked = mountNotifications({
      blockStorage: true,
      fetch: async (url, init) => {
        if (url.startsWith('/api/notifications?')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, total: 1, items: [makeItem(ID1)] });
        }
        if (url === `/api/notifications/${ID1}/read`) {
          blockedOpIds.push(JSON.parse(init.body).operation_id);
          blockedAttempt += 1;
          if (blockedAttempt === 1) return jsonResponse(503, {});
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, unread_total: 0, item: makeItem(ID1, { read: true, attention_revision: 2 }) });
        }
        if (url === `/api/notifications/${ID1}`) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, item: makeItem(ID1) });
        return jsonResponse(404, {});
      },
    });
    await flush();
    blocked.root.querySelector(`.notices-row[data-id="${ID1}"]`).click();
    await flush();
    blocked.root.querySelector('[data-action="read"]').click();
    await flush();
    assert.ok(blocked.root.querySelector('[data-notice-write="unconfirmed"]'), 'a 503 doesn\'t tell either');
    blocked.root.querySelector('[data-action="read"]').click();
    await flush();
    assert.strictEqual(blockedOpIds[0], blockedOpIds[1], 'blocked storage keeps pending write in single mount adapter');
  });

  await runner.test('seedColdHistory seeds /app/notifications/ on cold push arrival and does not mutate history on pop arrival', async () => {
    const pushHist = { pushed: [], replaced: [], push(p) { this.pushed.push(p); }, replace(p) { this.replaced.push(p); } };
    mountNotifications({
      pathname: `/app/notifications/${ID1}`,
      arrival: 'push',
      history: pushHist,
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, total: 1, items: [makeItem(ID1)] });
        if (url === `/api/notifications/${ID1}`) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, item: makeItem(ID1) });
        return jsonResponse(404, {});
      },
    });
    await flush();
    assert.deepStrictEqual(pushHist.replaced, ['/app/notifications/']);
    assert.deepStrictEqual(pushHist.pushed, [`/app/notifications/${ID1}`]);

    const popHist = { pushed: [], replaced: [], push(p) { this.pushed.push(p); }, replace(p) { this.replaced.push(p); } };
    mountNotifications({
      pathname: `/app/notifications/${ID1}`,
      arrival: 'pop',
      history: popHist,
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, total: 1, items: [makeItem(ID1)] });
        if (url === `/api/notifications/${ID1}`) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, item: makeItem(ID1) });
        return jsonResponse(404, {});
      },
    });
    await flush();
    assert.deepStrictEqual(popHist.replaced, [], 'pop arrival does not replace history');
    assert.deepStrictEqual(popHist.pushed, [], 'pop arrival does not wipe Forward history');
  });

  await runner.test('markShown and undoShown suppress pure self-echo SSE, detect mid-batch foreign writes (including revision gaps), show busy state, stop on unmount, evict 404s, and render batch errors visibly on narrow viewports', async () => {
    // 1. Pure self-echo batch across 2 pages -> ZERO extra GETs, page 2 preserved, busy disabled/aria-busy during run!
    const gate1 = deferred();
    const listGets = [];
    let rev = 10;
    let env;
    env = mountNotifications({
      clientWidth: 480,
      fetch: async (url, init) => {
        if (url.startsWith('/api/notifications?')) {
          listGets.push(url);
          if (url.includes('cursor=p2')) {
            return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: rev, unread_total: 2, total: 2, cursor: null, items: [makeItem(ID2)] });
          }
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: rev, unread_total: 2, total: 2, cursor: 'p2', items: [makeItem(ID1)] });
        }
        if (url === `/api/notifications/${ID1}/read`) {
          await gate1.promise;
          rev = 11;
          env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: 11 });
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 11, unread_total: 1, item: makeItem(ID1, { read: true, attention_revision: 2 }) });
        }
        if (url === `/api/notifications/${ID2}/read`) {
          rev = 12;
          env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: 12 });
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 12, unread_total: 0, item: makeItem(ID2, { read: true, attention_revision: 2 }) });
        }
        return jsonResponse(404, {});
      },
    });
    await flush();
    env.root.querySelector('[data-action="more"]').click();
    await flush();
    assert.strictEqual(listGets.length, 2);
    assert.strictEqual(env.root.querySelectorAll('.notices-row').length, 2);

    const markBtn = env.root.querySelector('[data-action="mark-shown"]');
    markBtn.click();
    await flush(4);
    const busyBtn = env.root.querySelector('[data-action="mark-shown"]');
    assert.strictEqual(busyBtn.disabled, true, 'mark-shown disabled while busy');
    assert.strictEqual(busyBtn.getAttribute('aria-busy'), 'true', 'mark-shown sets aria-busy while running');

    gate1.resolve();
    await flush();
    assert.strictEqual(listGets.length, 2, 'zero extra GETs on pure self-echo SSE during batch');
    assert.strictEqual(env.root.querySelectorAll('.notices-row').length, 2, 'page 2 row kept intact');

    // 2. Mid-batch foreign write (rev 11 own, rev 12 remote, rev 13 own -> gap detected even without rev 12 SSE!) triggers ONE multi-page refresh!
    const foreignGets = [];
    let fRev = 10;
    let fEnv;
    fEnv = mountNotifications({
      clientWidth: 480,
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) {
          foreignGets.push(url);
          if (url.includes('cursor=p2')) {
            return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: fRev, unread_total: 0, total: 3, cursor: null, items: [makeItem(ID2, { read: fRev >= 13 }), makeItem(ID3)] });
          }
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: fRev, unread_total: 1, total: 3, cursor: 'p2', items: [makeItem(ID1, { read: fRev >= 11 })] });
        }
        if (url === `/api/notifications/${ID1}/read`) {
          fRev = 11;
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 11, unread_total: 1, item: makeItem(ID1, { read: true, attention_revision: 2 }) });
        }
        if (url === `/api/notifications/${ID2}/read`) {
          // Foreign write committed at rev 12 in between!
          fRev = 13;
          fEnv.appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: 13 });
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 13, unread_total: 1, item: makeItem(ID2, { read: true, attention_revision: 2 }) });
        }
        return jsonResponse(404, {});
      },
    });
    await flush();
    fEnv.root.querySelector('[data-action="more"]').click();
    await flush();
    assert.strictEqual(foreignGets.length, 2);
    fEnv.root.querySelector('[data-action="mark-shown"]').click();
    await flush();
    assert.strictEqual(foreignGets.length, 4, 'revision gap triggered 2-page refresh');

    // 3. Batch 404 eviction + network error visible in .notices-list on narrow viewport (openId === null) + unmount stops loop!
    const stopGate = deferred();
    const stopPosts = [];
    let errListReads = 0;
    const errEnv = mountNotifications({
      clientWidth: 480,
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) {
          errListReads += 1;
          if (errListReads > 1) return jsonResponse(503, {});
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 2, total: 2, items: [makeItem(ID1), makeItem(ID2)] });
        }
        if (url === `/api/notifications/${ID1}/read`) return jsonResponse(404, {});
        if (url === `/api/notifications/${ID2}/read`) throw new Error('offline');
        return jsonResponse(404, {});
      },
    });
    await flush();
    errEnv.root.querySelector('[data-action="mark-shown"]').click();
    await flush();
    const listPane = errEnv.root.querySelector('.notices-list');
    assert.strictEqual(listPane.hidden, false);
    assert.strictEqual(listPane.querySelector(`.notices-row[data-id="${ID1}"]`), null, 'batch 404 evicted deleted row without waiting on list refresh');
    assert.ok(listPane.querySelector(`.notices-row[data-id="${ID2}"]`), 'failed non-404 row stays in list');
    const batchErr = listPane.querySelector('[data-notice-batch="unconfirmed"]');
    assert.ok(batchErr && batchErr.getAttribute('role') === 'status', 'the batch\'s uncertainty is visible inside list pane on narrow viewport');

    // Unmount mid-batch stops before second item POST.
    const unmountEnv = mountNotifications({
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 2, total: 2, items: [makeItem(ID1), makeItem(ID2)] });
        }
        if (url.endsWith('/read')) {
          stopPosts.push(url);
          await stopGate.promise;
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, unread_total: 1, item: makeItem(ID1, { read: true, attention_revision: 2 }) });
        }
        return jsonResponse(404, {});
      },
    });
    await flush();
    unmountEnv.root.querySelector('[data-action="mark-shown"]').click();
    await flush(4);
    unmountEnv.ctx.dispose();
    stopGate.resolve();
    await flush();
    assert.strictEqual(stopPosts.length, 1, 'unmount mid-batch aborts remaining items');
  });

  await runner.test('multi-page refresh preserves prior pages and sets stale on page-2 failure or mid-walk generation flip, and filter switch resets pagesLoaded', async () => {
    let page2Mode = 'ok';
    const urls = [];
    const env = mountNotifications({
      fetch: async (url) => {
        urls.push(url);
        if (url.includes('unread=1')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 5, unread_total: 1, total: 1, cursor: null, items: [makeItem(ID1)] });
        }
        if (url.includes('cursor=p2')) {
          if (page2Mode === 'fail') return jsonResponse(503, {});
          if (page2Mode === 'flip') return jsonResponse(200, { protocol_version: 1, generation: 'g2', revision: 1, unread_total: 0, total: 0, items: [] });
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 5, unread_total: 2, total: 2, cursor: null, items: [makeItem(ID2)] });
        }
        return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 5, unread_total: 2, total: 2, cursor: 'p2', items: [makeItem(ID1)] });
      },
    });
    await flush();
    env.root.querySelector('[data-action="more"]').click();
    await flush();
    assert.strictEqual(env.root.querySelectorAll('.notices-row').length, 2);

    // Page 2 failure during SSE refresh -> preserves both prior rows and sets stale!
    page2Mode = 'fail';
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: 6 });
    await flush();
    assert.strictEqual(env.root.querySelectorAll('.notices-row').length, 2, 'prior 2 pages preserved on page-2 503');
    assert.ok(env.root.querySelector('[data-notice-stale="true"]'), 'stale banner shown');

    // Generation flip mid-walk -> preserves prior rows and sets stale!
    page2Mode = 'flip';
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: 7 });
    await flush();
    assert.strictEqual(env.root.querySelectorAll('.notices-row').length, 2, 'prior 2 pages preserved on generation flip');
    assert.ok(env.root.querySelector('[data-notice-stale="true"]'));

    // Switching filter resets pagesLoaded to 1 (next SSE fetches only 1 page).
    urls.length = 0;
    env.root.querySelector('[data-action="filter"]').click();
    await flush();
    assert.strictEqual(urls.length, 1);
    urls.length = 0;
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: 8 });
    await flush();
    assert.strictEqual(urls.length, 1, 'filter reset pagesLoaded back to 1');
  });

  // Three pages of notices, newest first, of which some are read.
  const queue = (read = []) => {
    const all = Array.from({ length: 6 }, (_, i) => makeItem(String(i + 1).repeat(32), {
      created_at: `2026-04-05T12:0${6 - i}:00Z`, read: read.includes(i + 1),
    }));
    const journal = { all, urls: [] };
    journal.fetch = async (url, init = {}) => {
      const page = { protocol_version: 1, generation: 'g1', revision: 5, unread_total: all.filter((row) => !row.read).length };
      const id = (url.match(/^\/api\/notifications\/([0-9a-f]{32})/) || [])[1];
      const row = journal.all.find((held) => held.id === id);
      if ((init.method || 'GET') !== 'GET') {
        if (url.endsWith('/view')) row.read = true;
        return jsonResponse(200, { ...page, item: { ...row } });
      }
      journal.urls.push(url);
      if (id) return row ? jsonResponse(200, { ...page, item: { ...row } }) : jsonResponse(404, {});
      const asked = new URL(url, 'http://journal').searchParams;
      const rows = journal.all.filter((held) => !asked.get('unread') || !held.read);
      const from = Number(asked.get('cursor') || 0);
      return jsonResponse(200, {
        ...page, total: rows.length, cursor: from + 2 < rows.length ? String(from + 2) : null, items: rows.slice(from, from + 2).map((held) => ({ ...held })),
      });
    };
    return journal;
  };
  const rowIds = (env) => env.root.querySelectorAll('.notices-row').map((row) => row.getAttribute('data-id')[0]).join('');

  await runner.test('coming back finds the unread list with the pages that were loaded, and one marked unread left so', async () => {
    const journal = queue([2]);
    const env = mountNotifications({ fetch: journal.fetch });
    await flush();
    env.root.querySelector('[data-action="filter"]').click();
    await flush();
    env.root.querySelector('[data-action="more"]').click();
    await flush();
    assert.strictEqual(rowIds(env), '1345');
    const place = JSON.parse(JSON.stringify(env.ctx.kept.save().state));
    assert.ok(!JSON.stringify(place).includes('Notice'), 'nothing a notice says is kept');
    env.ctx.dispose();
    // Another came meanwhile, and one was read somewhere else.
    journal.all.unshift(makeItem('9'.repeat(32), { created_at: '2026-04-05T12:09:00Z' }));
    journal.all.find((row) => row.id[0] === '3').read = true;
    journal.urls.length = 0;
    const again = mountNotifications({ fetch: journal.fetch, place });
    assert.deepStrictEqual(JSON.parse(JSON.stringify(again.ctx.kept.save().state)), place, 'left again before it was read, it is still known');
    await flush();
    assert.strictEqual(rowIds(again), '9145');
    assert.strictEqual(journal.urls.length, 2, 'the two pages, and no other list first');
    const first = [];
    await again.registered.needs({ pathname: '/app/notifications/', place }, async (url) => { first.push(url); });
    assert.deepStrictEqual(first, [journal.urls[0]]);
  });

  await runner.test('coming back while the journal starts its list over shows that list, and never waits for good', async () => {
    const journal = queue();
    const env = mountNotifications({ fetch: journal.fetch });
    await flush();
    env.root.querySelector('[data-action="more"]').click();
    await flush();
    assert.strictEqual(rowIds(env), '1234', 'control: two pages');
    const place = JSON.parse(JSON.stringify(env.ctx.kept.save().state));
    env.ctx.dispose();
    // The second page is of a newer list than the first.
    const again = mountNotifications({
      place,
      fetch: async (url, init) => {
        const answer = await journal.fetch(url, init);
        return url.includes('cursor=') ? jsonResponse(200, { ...(await answer.json()), generation: 'g2' }) : answer;
      },
    });
    await flush();
    assert.strictEqual(rowIds(again), '12');
    assert.strictEqual(again.root.querySelector('[data-notice-state="loading"]'), null);
  });

  await runner.test('closing a notice puts the focus on its row, or on the next one when it has gone', async () => {
    for (const [unread, focused] of [[false, '2'], [true, '3']]) {
      const journal = queue();
      const env = mountNotifications({ fetch: journal.fetch, clientWidth: 390 });
      const on = () => env.document.activeElement?.getAttribute('data-id')?.[0];
      await flush();
      if (unread) env.root.querySelector('[data-action="filter"]').click();
      await flush();
      env.root.querySelector('[data-action="more"]').click();
      await flush();
      env.root.querySelector(`.notices-row[data-id="${'2'.repeat(32)}"]`).click();
      await flush();
      assert.strictEqual(env.root.querySelector('.notices-message').getAttribute('data-id')[0], '2');
      assert.strictEqual(journal.all[1].read, true, 'control: opening it read it');
      const back = env.root.querySelector('[data-action="back"]');
      back.focus();
      env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
      await flush();
      const again = env.root.querySelector('[data-action="back"]');
      assert.notStrictEqual(again, back);
      assert.ok(env.document.activeElement === again, 'Back stays focused');
      again.click();
      await flush();
      assert.strictEqual(env.ctx.history.told?.back, true, 'a phone\'s Back has no link left here');
      assert.strictEqual(on(), focused);
    }
  });

  // A journal that keeps notices. `mode` is what becomes of the next change's
  // reply, and `down` answers no read.
  function noticeJournal(rows, mode = 'ok') {
    const journal = {
      rows: rows.map((row) => ({ ...row })), revision: 1, mode, down: false, posts: [], seen: new Set(),
      async fetch(url, init = {}) {
        const page = () => ({ protocol_version: 1, generation: 'g1', revision: journal.revision, unread_total: journal.rows.filter((row) => !row.read).length });
        const method = init.method || 'GET';
        const id = (url.match(/^\/api\/notifications\/([0-9a-f]{32})/) || [])[1];
        const row = journal.rows.find((held) => held.id === id);
        if (method === 'GET') {
          if (journal.down) throw new Error('no answer');
          if (!id) return jsonResponse(200, { ...page(), total: journal.rows.length, items: journal.rows.map((held) => ({ ...held })) });
          return row ? jsonResponse(200, { ...page(), item: { ...row } }) : jsonResponse(404, {});
        }
        const body = JSON.parse(init.body);
        journal.posts.push({ id, op: method === 'DELETE' ? 'delete' : url.split('/').pop(), operation: body.operation_id });
        const how = url.endsWith('/view') ? 'ok' : journal.mode;
        if (row && how !== 'never' && !journal.seen.has(body.operation_id)) {
          journal.seen.add(body.operation_id);
          journal.revision += 1;
          if (method === 'DELETE') journal.rows = journal.rows.filter((held) => held !== row);
          else if (!url.endsWith('/view')) Object.assign(row, { read: body.read, attention_revision: row.attention_revision + 1 });
        }
        if (how === 'kept500') return jsonResponse(500, {});
        if (how !== 'ok') throw new Error('no answer');
        return jsonResponse(200, method === 'DELETE' ? page() : { ...page(), item: { ...row } });
      },
    };
    return journal;
  }
  const openFirst = async (journal, opts = {}) => {
    const env = mountNotifications({ fetch: (url, init) => journal.fetch(url, init), ...opts });
    await flush();
    env.root.querySelector(`.notices-row[data-id="${ID1}"]`).click();
    await flush();
    return env;
  };
  const press = async (env, action) => {
    env.root.querySelector(`[data-action="${action}"]`).click();
    await flush();
  };
  const manual = (journal) => journal.posts.filter((post) => post.op !== 'view');

  await runner.test('a refresh keeps only the same action on the same notice', async () => {
    const journal = noticeJournal([makeItem(ID1, { read: true }), makeItem(ID2, { target: '/app/thinking' })]);
    const env = await openFirst(journal);
    const action = (name) => env.root.querySelector(`[data-action="${name}"]`);
    const refresh = async () => {
      env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: ++journal.revision });
      await flush();
    };
    const link = action('open');
    link.focus();
    await refresh();
    assert.notStrictEqual(action('open'), link);
    assert.ok(env.document.activeElement === action('open'), 'follow the replacement link');
    journal.rows[0].target = '/app/thinking';
    await refresh();
    assert.strictEqual(action('open').getAttribute('href'), '/app/thinking');
    assert.ok(env.document.activeElement === env.root.querySelector('.notices-message'), 'the destination changed');
    action('read').focus();
    journal.rows[0].read = false;
    await refresh();
    assert.ok(env.document.activeElement === env.root.querySelector('.notices-message'), 'the read action reversed');
    const outside = env.document.createElement('button');
    env.document.body.appendChild(outside);
    outside.focus();
    await refresh();
    assert.ok(env.document.activeElement === outside);
    action('open').focus();
    env.root.querySelector(`.notices-row[data-id="${ID2}"]`).click();
    await flush();
    assert.strictEqual(env.root.querySelector('.notices-message').getAttribute('data-id'), ID2);
    assert.ok(env.document.activeElement === env.root.querySelector('.notices-message'));
    assert.strictEqual(manual(journal).length, 0);
  });

  for (const mode of ['kept500', 'lost']) {
    await runner.test(`a read change the journal kept and answered ${mode} is shown as kept`, async () => {
      const journal = noticeJournal([makeItem(ID1)], mode);
      const env = await openFirst(journal);
      await press(env, 'read');
      assert.ok(!env.root.querySelector('[data-notice-write]'));
      assert.strictEqual(env.root.querySelector(`.notices-row[data-id="${ID1}"]`).getAttribute('data-unread'), 'false');
      assert.strictEqual(manual(journal).length, 1);
    });

    await runner.test(`a notice removed and answered ${mode} is gone from the page`, async () => {
      const journal = noticeJournal([makeItem(ID1), makeItem(ID2)], mode);
      const env = await openFirst(journal);
      env.window.location.pathname = `/app/notifications/${ID1}`;
      await press(env, 'remove-ask');
      await press(env, 'remove');
      assert.ok(!env.root.querySelector('[data-notice-write]'));
      assert.ok(!env.root.querySelector(`.notices-row[data-id="${ID1}"]`));
      assert.ok(env.root.querySelector(`.notices-row[data-id="${ID2}"]`));
      assert.deepStrictEqual([env.ctx.history.replaced.at(-1), env.ctx.history.told?.back], ['/app/notifications/', true],
        'the list takes the place of the notice');
      assert.strictEqual(manual(journal).length, 1);
    });
  }

  await runner.test('a change that isn\'t there says it can\'t tell, the next press repeats the same operation, and a read that shows it takes the line away', async () => {
    const journal = noticeJournal([makeItem(ID1)], 'never');
    const env = await openFirst(journal);
    await press(env, 'read');
    assert.ok(env.root.querySelector('[data-notice-write="unconfirmed"]'));
    Object.assign(journal.rows[0], { read: true, attention_revision: 2 });
    journal.revision += 1;
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: journal.revision });
    await flush();
    assert.ok(!env.root.querySelector('[data-notice-write]'), 'it landed late');
    assert.ok(!env.root.querySelector('[data-notice-remote]'), 'and isn\'t put down to another device');

    const other = noticeJournal([makeItem(ID1)], 'never');
    const again = await openFirst(other);
    await press(again, 'read');
    other.mode = 'ok';
    await press(again, 'read');
    const [first, second] = manual(other);
    assert.strictEqual(first.operation, second.operation);
    assert.ok(!again.root.querySelector('[data-notice-write]'));
  });

  await runner.test('marking several stops at the first that gets no answer, says so, and leaves the control free', async () => {
    const journal = noticeJournal([makeItem(ID1), makeItem(ID2), makeItem(ID3)], 'never');
    const env = mountNotifications({ fetch: (url, init) => journal.fetch(url, init) });
    await flush();
    await press(env, 'mark-shown');
    assert.strictEqual(manual(journal).length, 1);
    assert.ok(env.root.querySelector('[data-notice-batch="unconfirmed"]'));
    assert.strictEqual(env.root.querySelector('[data-action="mark-shown"]').getAttribute('aria-busy'), null);

    const kept = noticeJournal([makeItem(ID1)], 'lost');
    const seen = mountNotifications({ fetch: (url, init) => kept.fetch(url, init) });
    await flush();
    await press(seen, 'mark-shown');
    assert.ok(!seen.root.querySelector('[data-notice-batch]'), 'the list shows it was kept');
  });

  await runner.test('an undo cut short keeps an undo for what is left', async () => {
    const journal = noticeJournal([makeItem(ID1), makeItem(ID2)]);
    const env = mountNotifications({ fetch: (url, init) => journal.fetch(url, init) });
    await flush();
    await press(env, 'mark-shown');
    assert.strictEqual(env.root.querySelector('[data-notice-undo]').getAttribute('data-undo-count'), '2');
    journal.mode = 'never';
    await press(env, 'undo');
    assert.strictEqual(env.root.querySelector('[data-notice-undo]').getAttribute('data-undo-count'), '2');
    journal.mode = 'ok';
    await press(env, 'undo');
    assert.ok(!env.root.querySelector('[data-notice-undo]'));
    assert.ok(journal.rows.every((row) => !row.read));
  });

  await runner.test('a change that is never answered frees the control after a while', async () => {
    const journal = noticeJournal([makeItem(ID1), makeItem(ID2)]);
    let never = false;
    const timers = [];
    const env = mountNotifications({
      fetch: (url, init) => (never && init && init.method === 'POST' ? new Promise(() => {}) : journal.fetch(url, init)),
      extra: { setTimeout: (fn) => { timers.push(fn); return timers.length; }, clearTimeout: (id) => { timers[id - 1] = null; } },
    });
    await flush();
    never = true;
    await press(env, 'mark-shown');
    assert.strictEqual(env.root.querySelector('[data-action="mark-shown"]').getAttribute('aria-busy'), 'true');
    timers.forEach((fn) => fn && fn());
    await flush();
    assert.strictEqual(env.root.querySelector('[data-action="mark-shown"]').getAttribute('aria-busy'), null);
    assert.ok(env.root.querySelector('[data-notice-batch="unconfirmed"]'));
  });

  await runner.test('a missed refresh keeps the open notice, and coming back reads again', async () => {
    const journal = noticeJournal([makeItem(ID1)]);
    const env = await openFirst(journal);
    journal.down = true;
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: 9 });
    await flush();
    assert.ok(env.root.querySelector(`.notices-message[data-id="${ID1}"]`), 'still open');
    assert.ok(!env.root.querySelector('[data-notice-state="failed"]'));
    assert.ok(env.root.querySelector('[data-notice-stale="true"]'));
    journal.down = false;
    env.ctx.back();
    await flush();
    assert.ok(!env.root.querySelector('[data-notice-stale="true"]'));
  });

  await runner.test('a notice opened behind a lock, hidden or off the app\'s screen is marked seen once it is shown, never before', async () => {
    const away = {
      'behind a lock': [(env) => lock(env), (env) => unlock(env)],
      hidden: [(env) => { env.document.hidden = true; }, (env) => { env.document.hidden = false; env.document.dispatchEvent('visibilitychange'); env.ctx.back(); }],
      'off the screen': [(env) => { env.window.solDashboardHost = { onScreen: false }; }, (env) => {
        env.window.solDashboardHost.onScreen = true; env.window.dispatchEvent('sol-host-state'); env.ctx.back(); }],
    };
    for (const [name, [leave, back]] of Object.entries(away)) {
      const journal = noticeJournal([makeItem(ID1)]);
      const env = mountNotifications({ fetch: journal.fetch, pathname: `/app/notifications/${ID1}` });
      const marks = () => env.calls.filter((call) => call.url.endsWith('/view')).length;
      leave(env);
      await flush();
      assert.ok(env.root.querySelector(`.notices-message[data-id="${ID1}"]`), `control: ${name}, it is drawn`);
      for (const type of ['sol-host-state', 'solstone:notice-host', 'resize']) env.window.dispatchEvent(type);
      await flush();
      assert.strictEqual(marks(), 0, name);
      back(env);
      await flush();
      assert.strictEqual(marks(), 1, `${name}: once it is shown`);
      back(env);
      await flush();
      assert.strictEqual(marks(), 1, `${name}: and only once`);
    }
  });

  await runner.test('a back to a notice reads it and marks it seen once the journal has said who it is, and not when it is another', async () => {
    for (const same of [true, false]) {
      const journal = noticeJournal([makeItem(ID1), makeItem(ID2)]);
      const env = mountNotifications({ fetch: journal.fetch });
      await flush();
      let say = null;
      env.ctx.sameJournal = () => new Promise((done) => { say = done; });
      const before = env.calls.length;
      env.window.location.pathname = `/app/notifications/${ID1}`;
      env.window.dispatchEvent('popstate');
      await flush();
      assert.ok(say, 'it asks who answers');
      assert.strictEqual(env.calls.length, before);
      say(same);
      await flush();
      const marks = env.calls.slice(before).filter((call) => call.url.endsWith('/view')).length;
      assert.strictEqual(marks, same ? 1 : 0);
      if (!same) assert.strictEqual(env.calls.length, before);
    }
  });

  await runner.test('a lock and an unlock read the list and the open notice once, and the next change works', async () => {
    const journal = noticeJournal([makeItem(ID1), makeItem(ID2)]);
    const env = await openFirst(journal);
    env.window.solDashboardLock.covered = true;
    env.window.SolWrites?.lock();
    journal.rows = journal.rows.filter((row) => row.id === ID1);
    journal.revision += 1;
    const before = env.calls.length;
    env.window.solDashboardLock.covered = false;
    env.ctx.back();
    await flush();
    const reads = env.calls.slice(before).filter((call) => call.method === 'GET').map((call) => call.url.split('?')[0]);
    assert.deepStrictEqual(reads.sort(), ['/api/notifications', `/api/notifications/${ID1}`]);
    assert.ok(!env.root.querySelector(`.notices-row[data-id="${ID2}"]`), 'the page shows what the journal holds');
    assert.ok(env.root.querySelector(`.notices-message[data-id="${ID1}"]`), 'the notice is still open');
    await press(env, 'read');
    assert.strictEqual(manual(journal).length, 1);
    assert.ok(journal.rows[0].read);
  });

  for (const lands of ['before the lock', 'only after the unlock']) {
    await runner.test(`a change out at a lock, made ${lands}: sent once, and the return shows what the journal holds`, async () => {
      const journal = noticeJournal([makeItem(ID1)]);
      let fail;
      const env = await openFirst({
        fetch: (url, init) => (init?.method === 'POST' && url.endsWith('/read')
          ? new Promise((_, reject) => { journal.posts.push({ id: ID1, op: 'read' }); fail = () => reject(new Error('no answer')); })
          : journal.fetch(url, init)),
      });
      await press(env, 'read');
      const land = () => {
        Object.assign(journal.rows[0], { read: true, attention_revision: 2 });
        journal.revision += 1;
      };
      env.window.solDashboardLock.covered = true;
      if (lands === 'before the lock') land();
      fail();
      await flush();
      env.window.solDashboardLock.covered = false;
      env.ctx.back();
      await flush();
      if (lands === 'only after the unlock') {
        assert.ok(env.root.querySelector('[data-notice-write="unconfirmed"]'));
        land();
        env.ctx.back();
        await flush();
      }
      assert.ok(!env.root.querySelector('[data-notice-write]'));
      assert.strictEqual(env.root.querySelector(`.notices-row[data-id="${ID1}"]`).getAttribute('data-unread'), 'false');
      assert.strictEqual(manual(journal).length, 1);
    });
  }

  await runner.test('marking several, the first answer lost: the page says the rest did not go, and a second press marks them', async () => {
    const journal = noticeJournal([makeItem(ID1), makeItem(ID2)]);
    let lose = true;
    const env = mountNotifications({
      fetch: async (url, init) => {
        const answer = await journal.fetch(url, init);
        if (!lose || init?.method !== 'POST') return answer;
        lose = false;
        throw new Error('no answer');
      },
    });
    const note = () => env.root.querySelector('[data-notice-batch]')?.getAttribute('data-notice-batch') || '';
    await flush();
    env.root.querySelector('[data-action="mark-shown"]').click();
    await flush();
    assert.deepStrictEqual(journal.rows.map((row) => row.read), [true, false]);
    assert.strictEqual(note(), 'unsent');
    env.root.querySelector('[data-action="mark-shown"]').click();
    await flush();
    assert.deepStrictEqual(journal.rows.map((row) => row.read), [true, true]);
    assert.strictEqual(note(), '');
    assert.deepStrictEqual(manual(journal).map((post) => post.id), [ID1, ID2], 'each was sent once');
  });

  await runner.test('what a stopped batch left is no longer said to be unsent once it was read elsewhere', async () => {
    const journal = noticeJournal([makeItem(ID1), makeItem(ID2)], 'lost');
    const env = mountNotifications({ fetch: (url, init) => journal.fetch(url, init) });
    await flush();
    await press(env, 'mark-shown');
    assert.ok(env.root.querySelector('[data-notice-batch="unsent"]'));
    Object.assign(journal.rows[1], { read: true, attention_revision: 2 });
    journal.revision += 1;
    env.ctx.back();
    await flush();
    assert.ok(!env.root.querySelector('[data-notice-batch]'));
  });

  await runner.test('coming back while several are being marked reads once they are done', async () => {
    const journal = noticeJournal([makeItem(ID1), makeItem(ID2)]);
    const env = mountNotifications({ fetch: (url, init) => journal.fetch(url, init) });
    await flush();
    const gets = () => env.calls.filter((call) => call.method === 'GET').length;
    const before = gets();
    env.root.querySelector('[data-action="mark-shown"]').click();
    env.ctx.back();
    assert.strictEqual(gets(), before);
    await flush();
    assert.strictEqual(gets(), before + 1);
    assert.ok(journal.rows.every((row) => row.read));
  });

  // What the page itself says when a notice can't: `said` holds its notices.
  const withPage = (said) => ({
    extra: {
      AppServices: {
        escapeHtml: (value) => String(value ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'),
        renderMarkdown: (value) => String(value ?? ''),
        notifications: { show: (shown) => said.push(shown) },
      },
    },
  });
  const words = (env, id) => env.window.JournalI18n.render(id);
  const UNCONFIRMED = 'journal.window.shared.write.unconfirmed';
  const NOT_SENT = 'journal.window.shared.write.not.sent';
  const REJECTED = 'journal.window.notifications.rejected';
  const noteOf = (env, kind) => env.root.querySelector(`[data-notice-${kind}]`)?.getAttribute(`data-notice-${kind}`) || '';
  const rowOf = (env, id) => env.root.querySelector(`.notices-row[data-id="${id}"]`);
  const readsOf = (env, from) => env.calls.slice(from).filter((call) => call.method === 'GET').map((call) => call.url.split('?')[0]).sort();
  // Holds the reply to the changes `test` names; `give()` lets the oldest go.
  const holding = (journal, test) => {
    const waiting = [];
    const fetch = async (url, init) => {
      if (init?.method !== 'GET' && !url.endsWith('/view') && test(url, init)) await new Promise((resolve) => waiting.push(resolve));
      return journal.fetch(url, init);
    };
    return { fetch, waiting, give: async () => { waiting.shift()(); await flush(); } };
  };

  // As the journal does with a change that starts from what no longer stands.
  const strict = (journal) => ({
    fetch: async (url, init) => {
      const body = init?.body && JSON.parse(init.body);
      const row = journal.rows.find((held) => url.includes(held.id));
      if (row && body && !url.endsWith('/view') && !journal.seen.has(body.operation_id) && body.attention_revision !== row.attention_revision) return jsonResponse(409, {});
      return journal.fetch(url, init);
    },
  });

  await runner.test('a read change answered 200 with its body lost is told by what the journal holds', async () => {
    for (const kept of [true, false]) {
      const journal = noticeJournal([makeItem(ID1)], kept ? 'ok' : 'never');
      const env = await openFirst({
        fetch: async (url, init) => {
          const answer = await journal.fetch(url, init).catch(() => jsonResponse(200, {}));
          return url.endsWith('/read') ? { ...answer, json: async () => { throw new TypeError('cut off'); } } : answer;
        },
      });
      await press(env, 'read');
      assert.strictEqual(noteOf(env, 'write'), kept ? '' : 'unconfirmed');
      assert.strictEqual(rowOf(env, ID1).getAttribute('data-unread'), kept ? 'false' : 'true');
      assert.strictEqual(manual(journal).length, 1);
      const several = noticeJournal([makeItem(ID1), makeItem(ID2)], kept ? 'ok' : 'never');
      const list = mountNotifications({
        fetch: async (url, init) => {
          const answer = await several.fetch(url, init).catch(() => jsonResponse(200, {}));
          return url.endsWith('/read') ? { ...answer, json: async () => { throw new TypeError('cut off'); } } : answer;
        },
      });
      await flush();
      await press(list, 'mark-shown');
      assert.strictEqual(noteOf(list, 'batch'), kept ? '' : 'unconfirmed');
      assert.strictEqual(manual(several).length, 2);
    }
  });

  await runner.test('a change whose reply is lost after another notice was opened, or changed, is told by its own name and never on the other', async () => {
    for (const [first, then] of [['read', null], ['remove', null], ['remove', 'read']]) {
      const said = [];
      const journal = noticeJournal([makeItem(ID1), makeItem(ID2)], 'never');
      const hold = holding(journal, (url) => url.includes(ID1));
      const env = await openFirst(hold, withPage(said));
      if (first === 'remove') await press(env, 'remove-ask');
      await press(env, first);
      rowOf(env, ID2).click();
      await flush();
      if (then) {
        journal.mode = 'ok';
        await press(env, then);
        assert.strictEqual(rowOf(env, ID2).getAttribute('data-unread'), 'false', 'the other change is drawn');
        journal.mode = 'never';
      }
      await hold.give();
      assert.strictEqual(noteOf(env, 'write'), '', 'nothing is said on the other notice');
      assert.deepStrictEqual(said.map((shown) => [shown.title, shown.message]), [[words(env, UNCONFIRMED), makeItem(ID1).title]]);
      assert.strictEqual(said[0].action, `/app/notifications/${ID1}`);
      rowOf(env, ID1).click();
      await flush();
      assert.strictEqual(noteOf(env, 'write'), 'unconfirmed', 'it is still said beside its own');
      journal.mode = 'ok';
      if (first === 'remove') await press(env, 'remove-ask');
      await press(env, first);
      await hold.give();
      const sent = manual(journal).filter((post) => post.id === ID1);
      assert.strictEqual(sent.length, 2);
      assert.strictEqual(sent[0].operation, sent[1].operation, 'the next press repeats the same operation');
      assert.strictEqual(noteOf(env, 'write'), '');
    }
  });

  await runner.test('a change kept after another notice was opened is drawn on its own row, and nothing is said', async () => {
    const said = [];
    const journal = noticeJournal([makeItem(ID1), makeItem(ID2)]);
    const hold = holding(journal, (url) => url.includes(ID1));
    const env = await openFirst(hold, withPage(said));
    await press(env, 'read');
    rowOf(env, ID2).click();
    await flush();
    await press(env, 'read');
    await hold.give();
    assert.strictEqual(rowOf(env, ID1).getAttribute('data-unread'), 'false');
    assert.strictEqual(noteOf(env, 'write'), '');
    assert.strictEqual(said.length, 0);
  });

  await runner.test('a change refused as a conflict after another notice was opened is told, unless the journal holds what was asked for', async () => {
    for (const [stands, told] of [['unread', REJECTED], ['read', null], ['gone', null], ['no answer', UNCONFIRMED]]) {
      const said = [];
      const journal = noticeJournal([makeItem(ID1), makeItem(ID2)]);
      const hold = holding({ fetch: (url, init) => (url === `/api/notifications/${ID1}/read` ? jsonResponse(409, {}) : journal.fetch(url, init)) }, (url) => url.includes(ID1));
      const env = await openFirst(hold, withPage(said));
      await press(env, 'read');
      rowOf(env, ID2).click();
      await flush();
      await press(env, 'remove-ask');
      if (stands === 'read') Object.assign(journal.rows[0], { read: true, attention_revision: 2 });
      if (stands === 'gone') journal.rows.shift();
      journal.revision += 1;
      journal.down = stands === 'no answer';
      const from = env.calls.length;
      await hold.give();
      assert.strictEqual(readsOf(env, from).filter((url) => url === '/api/notifications').length, 1, 'the list is read once');
      assert.deepStrictEqual(said.map((shown) => [shown.title, shown.message]), told ? [[words(env, told), makeItem(ID1).title]] : [], stands);
      const unread = rowOf(env, ID1)?.getAttribute('data-unread');
      assert.strictEqual(unread, stands === 'gone' ? undefined : String(stands !== 'read'), stands);
      assert.strictEqual(noteOf(env, 'write'), '');
      assert.ok(env.root.querySelector('[data-notice-confirm="remove"]'), 'the question on the open notice stays');
    }
  });

  await runner.test('one of several refused as a conflict is in doubt until a read says what stands', async () => {
    for (const [stands, ends] of [['unread', 'rejected'], ['read', ''], ['gone', '']]) {
      const journal = noticeJournal([makeItem(ID1), makeItem(ID2)]);
      let refused = true;
      const env = mountNotifications({
        fetch: (url, init) => (refused && url === `/api/notifications/${ID1}/read` ? jsonResponse(409, {}) : journal.fetch(url, init)),
      });
      await flush();
      journal.down = true;
      await press(env, 'mark-shown');
      assert.strictEqual(noteOf(env, 'batch'), 'unconfirmed', 'no read has answered');
      if (stands === 'read') Object.assign(journal.rows[0], { read: true, attention_revision: 2 });
      if (stands === 'gone') journal.rows.shift();
      journal.down = false;
      env.ctx.back();
      await flush();
      assert.strictEqual(noteOf(env, 'batch'), ends, stands);
      if (stands !== 'unread') continue;
      refused = false;
      await press(env, 'mark-shown');
      assert.strictEqual(noteOf(env, 'batch'), '');
      assert.ok(journal.rows[0].read, 'the next press is a change of its own');
    }
  });

  await runner.test('one of several refused as a conflict, and read by its own address only: the next press starts from what that says', async () => {
    const journal = noticeJournal([makeItem(ID1), makeItem(ID2)]);
    let down = false;
    const asked = strict(journal);
    const env = await openFirst({
      fetch: (url, init) => (down && url.startsWith('/api/notifications?') ? Promise.reject(new Error('no answer')) : asked.fetch(url, init)),
    });
    journal.rows[0].attention_revision = 3;
    down = true;
    await press(env, 'mark-shown');
    assert.strictEqual(noteOf(env, 'batch'), 'unconfirmed');
    await press(env, 'read');
    assert.ok(journal.rows[0].read);
    assert.strictEqual(noteOf(env, 'write'), '');
  });

  await runner.test('several marked again after a doubt repeat the same operation, and what the journal answers is drawn', async () => {
    const journal = noticeJournal([makeItem(ID1), makeItem(ID2)], 'kept500');
    const env = mountNotifications(strict(journal));
    await flush();
    journal.down = true;
    await press(env, 'mark-shown');
    assert.strictEqual(noteOf(env, 'batch'), 'unconfirmed');
    assert.strictEqual(rowOf(env, ID1).getAttribute('data-unread'), 'true');
    journal.mode = 'ok';
    await press(env, 'mark-shown');
    const operations = manual(journal).filter((post) => post.id === ID1).map((post) => post.operation);
    assert.ok(operations.length === 2 && operations[0] === operations[1]);
    assert.strictEqual(noteOf(env, 'batch'), '');
    assert.strictEqual(rowOf(env, ID1).getAttribute('data-unread'), 'false');
    await press(env, 'undo');
    assert.ok(journal.rows.every((row) => !row.read), 'and it can be undone');
  });

  await runner.test('several marked with no answer: the page says what is unconfirmed and that the rest did not go', async () => {
    const journal = noticeJournal([makeItem(ID1), makeItem(ID2), makeItem(ID3)], 'never');
    const env = mountNotifications({ fetch: (url, init) => journal.fetch(url, init) });
    await flush();
    await press(env, 'mark-shown');
    assert.strictEqual(manual(journal).length, 1);
    const said = env.root.querySelectorAll('[data-notice-batch]').map((node) => node.getAttribute('data-notice-batch'));
    assert.deepStrictEqual(said, ['unconfirmed', 'unsent']);
  });

  await runner.test('a row in doubt that cannot be asked about does not keep the next one from it', async () => {
    const journal = noticeJournal([makeItem(ID1), makeItem(ID2)], 'kept500');
    let down = true;
    const env = mountNotifications({
      fetch: async (url, init) => {
        if (init?.method === 'GET' && (down || url.endsWith(ID1))) throw new Error('no answer');
        const answer = await journal.fetch(url, init);
        if (!url.includes('unread=1')) return answer;
        const body = await answer.json();
        return jsonResponse(200, { ...body, items: body.items.filter((row) => !row.read) });
      },
    });
    down = false;
    await flush();
    env.ctx.back();
    await flush();
    await press(env, 'filter');
    down = true;
    await press(env, 'mark-shown');
    down = false;
    const from = env.calls.length;
    env.ctx.back();
    await flush();
    assert.deepStrictEqual(readsOf(env, from), ['/api/notifications', `/api/notifications/${ID1}`, `/api/notifications/${ID2}`]);
    assert.strictEqual(noteOf(env, 'batch'), 'unconfirmed');
  });

  await runner.test('beside its notice a doubt is still said after another one was opened, a refusal is not', async () => {
    for (const [status, still] of [[500, 'unconfirmed'], [403, '']]) {
      const journal = noticeJournal([makeItem(ID1), makeItem(ID2)], 'never');
      const env = await openFirst({
        fetch: (url, init) => (url === `/api/notifications/${ID1}/read` ? jsonResponse(status, {}) : journal.fetch(url, init)),
      });
      await press(env, 'read');
      assert.strictEqual(noteOf(env, 'write'), status === 500 ? 'unconfirmed' : 'rejected');
      rowOf(env, ID2).click();
      await flush();
      assert.strictEqual(noteOf(env, 'write'), '');
      rowOf(env, ID1).click();
      await flush();
      assert.strictEqual(noteOf(env, 'write'), still);
    }
  });

  await runner.test('behind a lock nothing is told in the page; the unlock tells it, also once the view has gone', async () => {
    for (const left of ['never', 'before the reply', 'after it']) {
      const said = [];
      const journal = noticeJournal([makeItem(ID1), makeItem(ID2)], 'never');
      const hold = holding(journal, (url) => url.includes(ID1));
      const env = await openFirst(hold, withPage(said));
      await press(env, 'read');
      rowOf(env, ID2).click();
      await flush();
      if (left === 'before the reply') env.ctx.dispose();
      env.window.solDashboardLock.covered = true;
      await hold.give();
      if (left === 'after it') env.ctx.dispose();
      assert.strictEqual(said.length, 0);
      env.window.solDashboardLock.covered = false;
      env.window.dispatchEvent('sol-dashboard-unlocked');
      assert.deepStrictEqual(said.map((shown) => [shown.title, shown.message]), [[words(env, UNCONFIRMED), makeItem(ID1).title]], left);
    }
  });

  await runner.test('a change that never left the page is told as not sent, and not as in doubt', async () => {
    const lost = new Error('stopped');
    const page = withPage([]);
    page.extra.writeOutcome = (error) => (error === lost ? 'not_sent' : 'unknown');
    for (const [actions, kind] of [[['read'], 'write'], [['remove-ask', 'remove'], 'write'], [['mark-shown'], 'batch'], [['mark-shown', 'undo'], 'batch']]) {
      const journal = noticeJournal([makeItem(ID1), makeItem(ID2)]);
      let stopped = false;
      let tried = 0;
      const env = await openFirst({
        fetch: async (url, init) => {
          if (!stopped || init.method === 'GET') return journal.fetch(url, init);
          tried += 1;
          throw lost;
        },
      }, page);
      for (const action of actions) {
        stopped = action === actions[actions.length - 1];
        await press(env, action);
      }
      assert.strictEqual(noteOf(env, kind), 'unsent', actions.join());
      assert.strictEqual(tried, 1, 'the rest are not tried');
      stopped = false;
      await press(env, actions[actions.length - 1]);
      assert.strictEqual(noteOf(env, kind), '', actions.join());
    }
    // One that was sent before stays in doubt.
    const journal = noticeJournal([makeItem(ID1)], 'never');
    let stopped = false;
    const env = await openFirst({
      fetch: async (url, init) => {
        if (stopped && init.method !== 'GET') throw lost;
        return journal.fetch(url, init);
      },
    }, page);
    await press(env, 'read');
    stopped = true;
    await press(env, 'read');
    assert.strictEqual(noteOf(env, 'write'), 'unconfirmed');
    await press(env, 'mark-shown');
    assert.strictEqual(noteOf(env, 'batch'), 'unsent');
  });

  await runner.test('a lost reply says nothing about another notice once the list shows the change', async () => {
    const said = [];
    const journal = noticeJournal([makeItem(ID1), makeItem(ID2)], 'lost');
    let give;
    let cut = false;
    const env = await openFirst({
      fetch: async (url, init) => {
        if (cut && init.method === 'GET' && url.endsWith(ID1)) throw new Error('no answer');
        const answer = journal.fetch(url, init);
        if (url.endsWith('/read')) await new Promise((resolve) => { give = resolve; });
        return answer;
      },
    }, withPage(said));
    env.root.querySelector('[data-action="read"]').click();
    await flush();
    rowOf(env, ID2).click();
    await flush();
    env.ctx.back();
    await flush();
    assert.strictEqual(rowOf(env, ID1).getAttribute('data-unread'), 'false');
    cut = true;
    give();
    await flush();
    assert.strictEqual(said.length, 0);
  });

  await runner.test('leaving the view while a change is out says how it ended, unless it was kept', async () => {
    const leave = async (mode, { during = 'send', rows = 1, status = 0 } = {}) => {
      const said = [];
      const journal = noticeJournal([makeItem(ID1), makeItem(ID2)], mode);
      const hold = holding(journal, () => true);
      let reading = false;
      const env = await openFirst({
        fetch: async (url, init) => {
          // A read of a view that has gone is never answered.
          if (reading && init.method === 'GET') return new Promise(() => {});
          const answer = hold.fetch(url, init);
          return status && init.method !== 'GET' && !url.endsWith('/view') ? answer.then(() => jsonResponse(status, {})) : answer;
        },
      }, withPage(said));
      await press(env, 'remove-ask');
      await press(env, 'remove');
      reading = true;
      if (during === 'send') env.ctx.dispose();
      await hold.give();
      if (during === 'check') {
        assert.strictEqual(said.length, 0);
        env.ctx.dispose();
        await flush();
      }
      return said.map((shown) => [shown.title, shown.message]);
    };
    const probe = mountNotifications({ fetch: async () => jsonResponse(503, {}) });
    const name = makeItem(ID1).title;
    const unconfirmed = [[words(probe, UNCONFIRMED), name]];
    assert.deepStrictEqual(await leave('never'), unconfirmed);
    assert.deepStrictEqual(await leave('kept500'), unconfirmed);
    assert.deepStrictEqual(await leave('never', { during: 'check' }), unconfirmed, 'also while the journal is being asked');
    assert.deepStrictEqual(await leave('ok', { status: 409 }), unconfirmed);
    assert.deepStrictEqual(await leave('ok', { status: 403 }), [[words(probe, REJECTED), name]]);
    assert.deepStrictEqual(await leave('ok'), []);
  });

  await runner.test('leaving the view while several are being marked, or undone, says what is unconfirmed and that the rest did not go', async () => {
    for (const action of ['mark-shown', 'undo']) {
      for (const [mode, left, expected] of [['never', 1, [UNCONFIRMED, NOT_SENT]], ['ok', 1, [NOT_SENT]], ['never', 2, [UNCONFIRMED]], ['ok', 2, []],
        [403, 2, [REJECTED]], [409, 2, [UNCONFIRMED]]]) {
        const said = [];
        const journal = noticeJournal([makeItem(ID1), makeItem(ID2)]);
        let held = false;
        const hold = holding({
          fetch: (url, init) => (journal.mode > 0 && init?.method !== 'GET' ? jsonResponse(journal.mode, {}) : journal.fetch(url, init)),
        }, () => held);
        let sent = 0;
        const env = mountNotifications({
          fetch: (url, init) => { if (init?.method !== 'GET') sent += 1; return hold.fetch(url, init); },
          ...withPage(said),
        });
        await flush();
        if (action === 'undo') await press(env, 'mark-shown');
        held = true;
        const before = sent;
        await press(env, action);
        if (left === 2) await hold.give();
        journal.mode = mode;
        env.ctx.dispose();
        await hold.give();
        assert.deepStrictEqual(said.map((shown) => shown.title), expected.map((id) => words(env, id)), `${action} ${mode} ${left}`);
        assert.strictEqual(sent - before, left, 'nothing more is sent');
      }
    }
  });

  await runner.test('several being marked, or undone, stop at a lock, also at one that is over by then: the rest is told as not sent and goes at the next press', async () => {
    for (const action of ['mark-shown', 'undo']) {
      for (const over of [false, true]) {
        const ids = [ID1, ID2, ID3];
        const journal = noticeJournal(ids.map((id) => makeItem(id)));
        let held = false;
        const hold = holding(journal, () => held);
        const env = mountNotifications({ fetch: (url, init) => hold.fetch(url, init), ...withPage([]) });
        await flush();
        if (action === 'undo') await press(env, 'mark-shown');
        const before = manual(journal).length;
        const name = `${action}, the lock ${over ? 'is over first' : 'stays'}`;
        held = true;
        await press(env, action);
        assert.strictEqual(hold.waiting.length, 1, name);
        lock(env);
        if (over) unlock(env);
        held = false;
        await hold.give();
        await flush();
        assert.strictEqual(manual(journal).length - before, 1, `${name}: nothing more goes out`);
        if (!over) unlock(env);
        await flush();
        assert.strictEqual(manual(journal).length - before, 1, `${name}: nor by itself afterwards`);
        assert.ok(env.root.querySelector('[data-notice-batch="unsent"]'), `${name}: the rest is told as not sent`);
        await press(env, action);
        assert.strictEqual(manual(journal).length - before, 3, `${name}: the next press sends the rest`);
        assert.ok(journal.rows.every((row) => row.read === (action === 'mark-shown')), name);
        assert.ok(!env.root.querySelector('[data-notice-batch]'), `${name}: and nothing is left to say`);
      }
    }
  });

  await runner.test('a doubt about several outlives a list that leaves the row out, until its own address says it was read or is gone', async () => {
    const newer = Array.from({ length: 25 }, (_, i) => makeItem((i + 16).toString(16).padStart(32, 'e'), { created_at: '2026-04-06T12:00:00Z' }));
    for (const ends of ['read', 'gone']) {
      const journal = noticeJournal([makeItem(ID1)], 'never');
      let full = false;
      const env = mountNotifications({
        fetch: (url, init) => (full && url.startsWith('/api/notifications?')
          ? jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 40, unread_total: 26, total: 26, items: newer, next_cursor: 'c1' })
          : journal.fetch(url, init)),
      });
      await flush();
      await press(env, 'mark-shown');
      assert.strictEqual(noteOf(env, 'batch'), 'unconfirmed');
      full = true;
      journal.revision = 40;
      env.ctx.back();
      await flush();
      assert.ok(!rowOf(env, ID1));
      assert.strictEqual(noteOf(env, 'batch'), 'unconfirmed', 'a row that is not there proves nothing');
      if (ends === 'read') Object.assign(journal.rows[0], { read: true, attention_revision: 2 });
      else journal.rows = [];
      env.ctx.back();
      await flush();
      assert.strictEqual(noteOf(env, 'batch'), '');
      assert.ok(!rowOf(env, ID1), 'asking about it doesn\'t draw it');
    }
  });

  const filteredFetch = (journal) => async (url, init) => {
    const answer = await journal.fetch(url, init);
    if (!url.includes('unread=1')) return answer;
    const body = await answer.json();
    const items = body.items.filter((row) => !row.read && row.kind !== 'test');
    return jsonResponse(200, { ...body, items, total: items.length });
  };

  await runner.test('switching to unread drops a read selection without marking anything', async () => {
    for (const remaining of [[], [makeItem(ID2, { kind: 'windows_offline', state: 'resolved', settled: false })]]) {
      const journal = noticeJournal([makeItem(ID1, { read: true, state: 'resolved', settled: true }), ...remaining], 'ok');
      const env = await openFirst(journal, { fetch: filteredFetch(journal) });
      assert.ok(env.root.querySelector('.notices-message'));
      const start = env.calls.length;
      await press(env, 'filter');
      assert.ok(env.calls.slice(start).some((call) => call.url.includes('unread=1')));
      assert.ok(env.calls.slice(start).every((call) => call.method === 'GET'));
      assert.strictEqual(env.ctx.history.pushed.at(-1), '/app/notifications/');
      assert.strictEqual(env.root.querySelector('.notices-message'), null);
      assert.deepStrictEqual(env.root.querySelectorAll('.notices-row').map((row) => row.getAttribute('data-id')),
        remaining.map((row) => row.id));
      assert.strictEqual(Boolean(env.root.querySelector('[data-action="mark-shown"]')), remaining.length > 0);
    }
  });

  await runner.test('selecting unread again keeps the notice being read', async () => {
    const journal = noticeJournal([makeItem(ID1)], 'ok');
    const env = mountNotifications({ fetch: filteredFetch(journal) });
    await flush();
    await press(env, 'filter');
    rowOf(env, ID1).click();
    await flush();
    await press(env, 'read');
    assert.ok(journal.rows[0].read);
    await press(env, 'filter');
    assert.ok(env.root.querySelector('.notices-message'));
    assert.ok(rowOf(env, ID1));
  });

  await runner.test('several marked under "unread", the reply lost: a row the filter leaves out is asked about', async () => {
    const journal = noticeJournal([makeItem(ID1)], 'lost');
    const env = mountNotifications({
      fetch: async (url, init) => {
        const answer = await journal.fetch(url, init);
        if (!url.includes('unread=1')) return answer;
        const body = await answer.json();
        return jsonResponse(200, { ...body, items: body.items.filter((row) => !row.read) });
      },
    });
    await flush();
    await press(env, 'filter');
    await press(env, 'mark-shown');
    assert.ok(journal.rows[0].read);
    assert.ok(!rowOf(env, ID1));
    assert.strictEqual(noteOf(env, 'batch'), '');
  });

  await runner.test('an unconfirmed removal is no longer in doubt once the notice is gone', async () => {
    const week = { day: '20260405', title: 'Week of April 5', intro: 'Summary', cells: [], legend: [], rows: [] };
    for (const kind of [{}, { kind: 'weekly', target: '/app/home/week/20260405' }]) {
      const journal = noticeJournal([makeItem(ID1, kind), makeItem(ID2)], 'never');
      const env = await openFirst({
        fetch: (url, init) => (url.startsWith('/app/home/api/week/') ? jsonResponse(200, week) : journal.fetch(url, init)),
      }, { loadWeek: true });
      await press(env, 'remove-ask');
      await press(env, 'remove');
      env.ctx.back();
      await flush();
      assert.strictEqual(noteOf(env, 'write'), 'unconfirmed', 'it is still there');
      journal.rows = journal.rows.filter((row) => row.id !== ID1);
      journal.revision += 1;
      env.ctx.back();
      await flush();
      assert.strictEqual(noteOf(env, 'write'), '');
      assert.ok(!rowOf(env, ID1));
    }
  });

  await runner.test('a lost link that comes back is one read of the list and the open notice; a stream that dropped alone is one too', async () => {
    const both = ['/api/notifications', `/api/notifications/${ID1}`];
    const down = { connected: false, state: 'disconnected' };
    const opening = { connected: false, state: 'connecting' };
    const up = { connected: true, state: 'connected' };
    for (const [name, steps, reads] of [
      ['the return, then the stream', [down, 'back', opening, up], both],
      ['both in one turn', [down, [up, 'back']], both],
      ['the stream alone', [down, up], both],
      ['the stream alone, opening again', [opening, up], both],
      ['down again after the return', [down, 'back', opening, down, up], [...both, ...both].sort()],
    ]) {
      const appEvents = makeAppEvents();
      let tell;
      appEvents.onConnectionState = (fn) => { tell = fn; fn(up); return () => {}; };
      const journal = noticeJournal([makeItem(ID1), makeItem(ID2)]);
      const env = await openFirst(journal, { appEvents });
      const from = env.calls.length;
      for (const step of steps) {
        [].concat(step).forEach((one) => (one === 'back' ? env.ctx.back() : tell(one)));
        await flush();
      }
      assert.deepStrictEqual(readsOf(env, from), reads, name);
    }
  });

  await runner.test('a different change of the same notice waits for the one before it, and starts from what that left', async () => {
    for (const mode of ['ok', 'lost', 'never']) {
      const said = [];
      const journal = noticeJournal([makeItem(ID1), makeItem(ID2)], mode);
      const hold = holding(strict(journal), (url) => url.includes(ID1));
      const env = await openFirst(hold, withPage(said));
      await press(env, 'read');
      await press(env, 'remove-ask');
      await press(env, 'remove');
      assert.strictEqual(hold.waiting.length, 1, 'only the first is out');
      await hold.give();
      assert.strictEqual(hold.waiting.length, 1, 'now the second is');
      assert.strictEqual(rowOf(env, ID1).getAttribute('data-unread'), mode === 'never' ? 'true' : 'false');
      journal.mode = 'ok';
      await hold.give();
      assert.ok(!rowOf(env, ID1), mode);
      assert.strictEqual(noteOf(env, 'write'), '');
      assert.strictEqual(said.length, 0);
    }
  });

  await runner.test('a change that waits for the one before it is not sent once the view has gone or is locked, and that is told', async () => {
    for (const away of ['left', 'locked', 'locked and opened again']) {
      const said = [];
      const journal = noticeJournal([makeItem(ID1), makeItem(ID2)], 'never');
      const hold = holding(journal, (url) => url.includes(ID1));
      const env = await openFirst(hold, withPage(said));
      await press(env, 'read');
      await press(env, 'remove-ask');
      await press(env, 'remove');
      if (away === 'left') env.ctx.dispose();
      else if (away === 'locked') env.window.solDashboardLock.covered = true;
      else {
        lock(env);
        unlock(env);
      }
      await hold.give();
      assert.strictEqual(hold.waiting.length, 0, away);
      assert.strictEqual(manual(journal).length, 1);
      const name = makeItem(ID1).title;
      assert.deepStrictEqual(said.map((shown) => [shown.title, shown.message]), away === 'left' ? [[words(env, UNCONFIRMED), name], [words(env, NOT_SENT), name]] : []);
      if (away !== 'left') assert.strictEqual(noteOf(env, 'write'), 'unsent');
    }
  });

  await runner.test('a change refused as a conflict while its notice is open is told, unless the notice shows what was asked for', async () => {
    for (const [stands, note] of [['unread', 'rejected'], ['read', ''], ['gone', '']]) {
      const said = [];
      const journal = noticeJournal([makeItem(ID1), makeItem(ID2)]);
      const env = await openFirst(strict(journal), withPage(said));
      if (stands === 'gone') journal.rows.shift();
      else Object.assign(journal.rows[0], { read: stands === 'read', attention_revision: 3 });
      journal.revision += 1;
      await press(env, 'read');
      assert.strictEqual(noteOf(env, 'write'), note, stands);
      assert.strictEqual(said.length, 0);
      if (stands !== 'unread') continue;
      await press(env, 'read');
      assert.strictEqual(noteOf(env, 'write'), '');
      assert.ok(journal.rows[0].read, 'the next press starts from what stands');
    }
  });

  await runner.test('a second press of a change that is still out sends nothing more', async () => {
    for (const [ask, action] of [[null, 'read'], ['remove-ask', 'remove']]) {
      const journal = noticeJournal([makeItem(ID1), makeItem(ID2)]);
      const hold = holding(journal, (url) => url.includes(ID1));
      const env = await openFirst(hold);
      if (ask) await press(env, ask);
      await press(env, action);
      await press(env, action);
      assert.strictEqual(hold.waiting.length, 1);
      await hold.give();
      assert.strictEqual(rowOf(env, ID1)?.getAttribute('data-unread'), action === 'read' ? 'false' : undefined);
      rowOf(env, ID2).click();
      await flush();
      await press(env, 'read');
      assert.strictEqual(rowOf(env, ID2).getAttribute('data-unread'), 'false', 'the next change works');
    }
  });

  await runner.test('404 in write() and loadDetail() evicts zombie rows; loadDetail 404 renders missing without Retry while 503 keeps Retry; 403 write surfaces rejected', async () => {
    let detailStatus = 404;
    let readStatus = 403;
    const env = mountNotifications({
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 2, total: 2, items: [makeItem(ID1), makeItem(ID2)] });
        }
        if (url === `/api/notifications/${ID1}/read`) return jsonResponse(readStatus, {});
        if (url === `/api/notifications/${ID2}`) return jsonResponse(detailStatus, {});
        return jsonResponse(404, {});
      },
    });
    await flush();
    env.root.querySelector(`.notices-row[data-id="${ID1}"]`).click();
    await flush();
    env.root.querySelector('[data-action="read"]').click();
    await flush();
    assert.ok(env.root.querySelector('[data-notice-write="rejected"]'), '403 surfaces rejected');

    // 404 on manual read evicts ID1 zombie row and closes detail.
    readStatus = 404;
    env.root.querySelector('[data-action="read"]').click();
    await flush();
    assert.strictEqual(env.root.querySelector(`.notices-row[data-id="${ID1}"]`), null, '404 write evicted zombie row');

    // loadDetail 404 on cold direct open evicts zombie row and shows missing state WITHOUT Retry button.
    const missEnv = mountNotifications({
      pathname: `/app/notifications/${ID2}`,
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, total: 1, items: [makeItem(ID2)] });
        if (url === `/api/notifications/${ID2}`) return jsonResponse(404, {});
        return jsonResponse(404, {});
      },
    });
    await flush();
    assert.ok(missEnv.root.querySelector('[data-notice-state="missing"]'));
    assert.strictEqual(missEnv.root.querySelector('[data-action="retry-detail"]'), null, '404 detail renders no broken Retry');
    assert.strictEqual(missEnv.root.querySelector(`.notices-row[data-id="${ID2}"]`), null, '404 detail evicted zombie row');

    // loadDetail 503 renders failed state WITH Retry button.
    const failEnv = mountNotifications({
      pathname: `/app/notifications/${ID2}`,
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, total: 1, items: [makeItem(ID2)] });
        if (url === `/api/notifications/${ID2}`) return jsonResponse(503, {});
        return jsonResponse(404, {});
      },
    });
    await flush();
    assert.ok(failEnv.root.querySelector('[data-notice-state="failed"]'));
    assert.ok(failEnv.root.querySelector('[data-action="retry-detail"]'), '503 detail keeps Retry button');
  });

  await runner.test('embedded week renders h2.week-title (zero duplicate h1, preserved across leave-out), escapes CSS selectors, standalone week keeps h1, and __solstoneVisibleNoticeId uses ctx.global', async () => {
    const weirdKey = 'mem"quote\\slash';
    const weekModel = {
      day: '20260405',
      title: 'Week of April 5',
      intro: 'Summary',
      cells: [],
      legend: [],
      rows: [{ key: weirdKey, day_label: 'Sun', text: 'A moment', menu_href: '/app/home/', left_out: false }],
    };
    const leftOutModel = {
      ...weekModel,
      rows: [{ ...weekModel.rows[0], left_out: true }],
    };
    const env = mountNotifications({
      loadWeek: true,
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) {
          return jsonResponse(200, {
            protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, total: 1,
            items: [makeItem(ID1, { kind: 'weekly', target: '/app/home/week/20260405' })],
          });
        }
        if (url === '/app/home/api/week/20260405') return jsonResponse(200, weekModel);
        if (url === '/app/home/api/week/20260405/leave-out') return jsonResponse(200, leftOutModel);
        if (url.endsWith('/view')) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, unread_total: 0, item: makeItem(ID1, { kind: 'weekly', target: '/app/home/week/20260405', read: true }) });
        return jsonResponse(404, {});
      },
    });
    await flush();
    env.root.querySelector(`.notices-row[data-id="${ID1}"]`).click();
    await flush();

    assert.strictEqual(env.root.querySelectorAll('h1').length, 1, 'embedded week creates zero duplicate h1');
    const embeddedTitle = env.root.querySelector('.week-title');
    assert.strictEqual(embeddedTitle && embeddedTitle.tagName, 'H2', 'embedded week uses h2.week-title');

    // Leave-out with special-char data-memory-key escapes selector safely AND preserves h2.week-title!
    env.root.querySelector('[data-action="leave-out"]').click();
    await flush();
    assert.strictEqual(env.root.querySelectorAll('h1').length, 1, 'h2.week-title preserved after leave-out re-render');
    assert.strictEqual(env.root.querySelector('.week-title').tagName, 'H2');
    assert.ok(env.root.querySelector('[data-action="undo"]'), 'escaped selector re-rendered undo button');

    // Standalone renderWeekPage preserves h1.week-title.
    const standalone = env.document.createElement('div');
    env.document.body.appendChild(standalone);
    env.window.renderWeekPage(standalone, weekModel);
    assert.strictEqual(standalone.querySelector('.week-title').tagName, 'H1');

    // __solstoneVisibleNoticeId registered via ctx.global and cleaned up on dispose.
    assert.strictEqual(typeof env.window.__solstoneVisibleNoticeId, 'function');
    assert.strictEqual(env.window.__solstoneVisibleNoticeId(), ID1);
    env.ctx.dispose();
    assert.strictEqual('__solstoneVisibleNoticeId' in env.window, false, 'ctx.global cleaned up __solstoneVisibleNoticeId on dispose');
  });

  await runner.test('cold /app/notifications/<id> parallel load handles detail-first, list-first, initial list 503, and host-opened single fetch', async () => {
    // (a) loadDetail + /view beats loadList (rev 11 vs list rev 10): merges remaining rows without rewinding revision/unreadTotal or setting remoteNote.
    const listGateA = deferred();
    const envA = mountNotifications({
      pathname: `/app/notifications/${ID1}`,
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) {
          await listGateA.promise;
          return jsonResponse(200, {
            protocol_version: 1, generation: 'g1', revision: 10, unread_total: 2, total: 2,
            items: [makeItem(ID1, { read: false, attention_revision: 1 }), makeItem(ID2, { read: false })],
          });
        }
        if (url === `/api/notifications/${ID1}`) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 10, unread_total: 2, item: makeItem(ID1, { read: false, attention_revision: 1 }) });
        }
        if (url === `/api/notifications/${ID1}/view`) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 11, unread_total: 1, item: makeItem(ID1, { read: true, attention_revision: 2 }) });
        }
        return jsonResponse(404, {});
      },
    });
    await flush();
    assert.strictEqual(envA.root.querySelector('.notices-live').getAttribute('data-unread-total'), '1', 'detail + /view settled unread_total to 1');
    listGateA.resolve();
    await flush();
    assert.strictEqual(envA.root.querySelectorAll('.notices-row').length, 2, 'merged remaining rows from list');
    assert.strictEqual(envA.root.querySelector(`.notices-row[data-id="${ID1}"]`).getAttribute('data-unread'), 'false', 'kept newer read=true for ID1');
    assert.strictEqual(envA.root.querySelector('.notices-live').getAttribute('data-unread-total'), '1', 'did not rewind unreadTotal back to 2');
    assert.strictEqual(envA.root.querySelector('[data-notice-remote]'), null, 'no false remote sync banner');

    // (b) loadList (rev 6) beats loadDetail (rev 5, unchanged item): still focuses and posts /view!
    const detailGateB = deferred();
    const viewCallsB = [];
    const envB = mountNotifications({
      pathname: `/app/notifications/${ID1}`,
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 6, unread_total: 1, total: 1, items: [makeItem(ID1, { revision: 1, attention_revision: 1 })] });
        }
        if (url === `/api/notifications/${ID1}`) {
          await detailGateB.promise;
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 5, unread_total: 1, item: makeItem(ID1, { revision: 1, attention_revision: 1 }) });
        }
        if (url === `/api/notifications/${ID1}/view`) {
          viewCallsB.push(url);
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 7, unread_total: 0, item: makeItem(ID1, { read: true, attention_revision: 2 }) });
        }
        return jsonResponse(404, {});
      },
    });
    await flush();
    detailGateB.resolve();
    await flush();
    assert.strictEqual(viewCallsB.length, 1, 'reverse-order parallel load still posts /view');
    assert.strictEqual(envB.document.activeElement, envB.root.querySelector('.notices-message'), 'reverse-order parallel load still focuses message');

    // (c) initial loadList 503 while loadDetail succeeds shows offline list error (NOT stale).
    const envC = mountNotifications({
      pathname: `/app/notifications/${ID1}`,
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) return jsonResponse(503, {});
        if (url === `/api/notifications/${ID1}`) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, item: makeItem(ID1) });
        if (url.endsWith('/view')) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, item: makeItem(ID1, { read: true }) });
        return jsonResponse(404, {});
      },
    });
    await flush();
    assert.ok(envC.root.querySelector('[data-notice-state="offline"]'), 'initial list failure shows offline error state');
    assert.strictEqual(envC.root.querySelector('[data-notice-stale]'), null, 'not misclassified as stale');

    // (d) pre-existing __solstoneNoticeHost { id, intent, visible: true } issues only ONE GET /api/notifications/<id>.
    const envD = mountNotifications({
      pathname: `/app/notifications/${ID1}`,
      host: { id: ID1, intent: INTENT1, visible: true },
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, total: 1, items: [makeItem(ID1)] });
        if (url === `/api/notifications/${ID1}`) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, item: makeItem(ID1) });
        if (url.endsWith('/view')) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, item: makeItem(ID1, { read: true }) });
        return jsonResponse(404, {});
      },
    });
    await flush();
    const detailGetsD = envD.calls.filter((c) => c.method === 'GET' && c.url === `/api/notifications/${ID1}`);
    assert.strictEqual(detailGetsD.length, 1, 'host-opened cold notice fetches detail exactly once');

    // (e) Off-page cold /app/notifications/<ID2> where loadList (rev 6, omitting ID2) beats loadDetail(ID2) (rev 5):
    // performs one bounded retry at rev 6 instead of deadlocking on Loading, focuses, and posts /view!
    const detailGateE = deferred();
    let detailCallsE = 0;
    const viewCallsE = [];
    const envE = mountNotifications({
      pathname: `/app/notifications/${ID2}`,
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 6, unread_total: 2, total: 2, items: [makeItem(ID1)] });
        }
        if (url === `/api/notifications/${ID2}`) {
          detailCallsE += 1;
          if (detailCallsE === 1) {
            await detailGateE.promise;
            return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 5, unread_total: 2, item: makeItem(ID2) });
          }
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 6, unread_total: 2, item: makeItem(ID2) });
        }
        if (url === `/api/notifications/${ID2}/view`) {
          viewCallsE.push(url);
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 7, unread_total: 1, item: makeItem(ID2, { read: true, attention_revision: 2 }) });
        }
        return jsonResponse(404, {});
      },
    });
    await flush();
    detailGateE.resolve();
    await flush();
    assert.strictEqual(detailCallsE, 2, 'off-page dropped detail triggers bounded retry');
    assert.ok(envE.root.querySelector(`.notices-message[data-id="${ID2}"]`), 'off-page detail rendered after retry (no Loading deadlock)');
    assert.strictEqual(viewCallsE.length, 1, 'off-page detail posted /view after retry');

    // If bounded retry STILL yields stale rev < listRevision for off-page ID2, fails closed to failed state with Retry (never stuck on Loading).
    const detailGateF = deferred();
    const envF = mountNotifications({
      pathname: `/app/notifications/${ID2}`,
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 6, unread_total: 2, total: 2, items: [makeItem(ID1)] });
        }
        if (url === `/api/notifications/${ID2}`) {
          await detailGateF.promise;
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 5, unread_total: 2, item: makeItem(ID2) });
        }
        return jsonResponse(404, {});
      },
    });
    await flush();
    detailGateF.resolve();
    await flush();
    assert.ok(envF.root.querySelector('[data-notice-state="failed"]'), 'exhausted bounded retry fails closed to failed state');
    assert.ok(envF.root.querySelector('[data-action="retry-detail"]'), 'failed state offers Retry button');
  });

  await runner.test('SolNotice.parseTarget/onTarget/ready cover every supported destination and undoShown restores read=false without self-echo storm', async () => {
    const env = createWindow();
    env.runFile(noticeContextPath);
    const { parseTarget, onTarget } = env.window.SolNotice;
    const plain = (v) => (v == null ? v : { ...v });
    assert.deepStrictEqual(plain(parseTarget('/app/home/week/20260405')), { kind: 'week', day: '20260405', path: '/app/home/week/20260405' });
    assert.deepStrictEqual(plain(parseTarget('/app/settings#storage')), { kind: 'storage', path: '/app/settings', hash: 'storage' });
    assert.deepStrictEqual(plain(parseTarget('/app/health#registeredClientsCard')), { kind: 'health', path: '/app/health', hash: 'registeredClientsCard' });
    assert.deepStrictEqual(plain(parseTarget('/app/backup/')), { kind: 'backup', path: '/app/backup' });
    assert.deepStrictEqual(plain(parseTarget('/app/home/')), { kind: 'home', path: '/app/home' });
    assert.deepStrictEqual(plain(parseTarget('/app/thinking')), { kind: 'thinking', path: '/app/thinking' });
    assert.deepStrictEqual(plain(parseTarget(`/app/network?highlight=${INTENT1}`)), { kind: 'network', path: '/app/network', highlight: INTENT1 });
    assert.deepStrictEqual(plain(parseTarget(`/app/agents?highlight=${INTENT1}`)), { kind: 'agents', path: '/app/agents', highlight: INTENT1 });
    assert.strictEqual(parseTarget('https://example.com/evil'), null);
    assert.strictEqual(parseTarget('//example.com/evil'), null);
    assert.strictEqual(onTarget({ pathname: '/app/settings/', hash: '#storage', search: '' }, parseTarget('/app/settings#storage')), true);
    assert.strictEqual(onTarget({ pathname: '/app/agents', hash: '', search: `?highlight=${INTENT1}` }, parseTarget(`/app/agents?highlight=${INTENT1}`)), true);

    // undoShown reverses markShown with read:false and suppresses self-echoed SSE.
    let listGets = 0;
    let rev = 10;
    const undoPayloads = [];
    let uEnv;
    uEnv = mountNotifications({
      fetch: async (url, init) => {
        if (url.startsWith('/api/notifications?')) {
          listGets += 1;
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: rev, unread_total: 1, total: 1, items: [makeItem(ID1)] });
        }
        if (url === `/api/notifications/${ID1}/read`) {
          const body = JSON.parse(init.body);
          undoPayloads.push(body);
          rev += 1;
          uEnv.appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: rev });
          return jsonResponse(200, {
            protocol_version: 1, generation: 'g1', revision: rev, unread_total: body.read ? 0 : 1,
            item: makeItem(ID1, { read: body.read, attention_revision: body.attention_revision + 1 }),
          });
        }
        return jsonResponse(404, {});
      },
    });
    await flush();
    uEnv.root.querySelector('[data-action="mark-shown"]').click();
    await flush();
    assert.ok(uEnv.root.querySelector('[data-action="undo"]'));
    uEnv.root.querySelector('[data-action="undo"]').click();
    await flush();
    assert.strictEqual(undoPayloads.length, 2);
    assert.strictEqual(undoPayloads[0].read, true);
    assert.strictEqual(undoPayloads[1].read, false);
    assert.strictEqual(listGets, 1, 'undoShown suppresses self-echoed SSE with zero extra GETs');
    assert.strictEqual(uEnv.root.querySelector(`.notices-row[data-id="${ID1}"]`).getAttribute('data-unread'), 'true');
  });

  await runner.test('cold /app/notifications/<id> preserves auto-view and focus when onConnection or onChanged supersedes an in-flight detail load, clears after settle, and honors mark-unread and leave', async () => {
    // (a) Real embedded-host race: off-page cold load (`items: []` so mount `ready`'s focusNow cannot mask
    // detailNeedsFocus), WebSocket starts disconnected, host flips visible while detail load #1 is in flight,
    // then WebSocket finishes connecting and fires onConnection({ connected: true }) superseding ticket #1.
    const detailGate1 = deferred();
    const detailGate2 = deferred();
    let detailGate3 = null;
    let detailCalls = 0;
    const viewCalls = [];
    const appEvents = makeAppEvents({ initialConnected: false });
    const env = mountNotifications({
      pathname: `/app/notifications/${ID1}`,
      appEvents,
      host: { v: 1, visible: false, intent: null, id: null },
      fetch: async (url, init) => {
        if (url.startsWith('/api/notifications?')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, total: 1, items: [] });
        }
        if (url === `/api/notifications/${ID1}`) {
          const call = ++detailCalls;
          if (call === 1) await detailGate1.promise;
          else if (call === 2) await detailGate2.promise;
          else if (detailGate3) await detailGate3.promise;
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, item: makeItem(ID1) });
        }
        if (url === `/api/notifications/${ID1}/view`) {
          viewCalls.push(url);
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, unread_total: 0, item: makeItem(ID1, { read: true, attention_revision: 2 }) });
        }
        if (url === `/api/notifications/${ID1}/read`) {
          const body = JSON.parse(init.body);
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 3, unread_total: body.read ? 0 : 1, item: makeItem(ID1, { read: body.read, attention_revision: 3 }) });
        }
        return jsonResponse(404, {});
      },
    });
    await flush();
    // Host reports uncovered/visible while detail load #1 is still in flight.
    env.window.__solstoneNoticeHost = { v: 1, visible: true, intent: null, id: null };
    env.window.dispatchEvent('solstone:notice-host');
    await flush();
    // WebSocket finishes initial connect -> onConnection({ connected: true }) fires loadDetail(..., { focus: false, view: false }).
    appEvents.setConnected(true);
    await flush();
    assert.strictEqual(detailCalls, 2, 'initial WebSocket connect issued catchup detail load');
    // Resolve ticket #1 first and flush independently before ticket #2 settles (proves #1 is discarded and #2 carries view+focus).
    detailGate1.resolve();
    await flush();
    assert.strictEqual(viewCalls.length, 0, 'superseded ticket #1 does not post /view');
    assert.strictEqual(env.root.querySelector('.notices-message'), null, 'off-page message not rendered before ticket #2 settles');
    detailGate2.resolve();
    await flush();
    assert.strictEqual(viewCalls.length, 1, 'superseded cold detail load still posts /view once');
    assert.strictEqual(env.document.activeElement, env.root.querySelector('.notices-message'), 'superseded cold detail load still focuses message');

    // Post-settle clears: a subsequent background onChanged refresh stays `refreshing = true`,
    // keeps `__solstoneVisibleNoticeId() === ID1` while in flight, and does not steal focus back to `.notices-message`.
    const readBtn = env.root.querySelector('[data-action="read"]');
    readBtn.focus();
    assert.strictEqual(env.document.activeElement, readBtn, 'focus moved onto read toggle before background refresh');
    detailGate3 = deferred();
    appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: 2 });
    await flush();
    assert.strictEqual(detailCalls, 3, 'background onChanged started detail refresh');
    assert.strictEqual(env.window.__solstoneVisibleNoticeId(), ID1, 'background refresh keeps visible notice id live instead of dropping to loading');
    detailGate3.resolve();
    detailGate3 = null;
    await flush();
    const refreshed = env.root.querySelector('[data-action="read"]');
    assert.notStrictEqual(refreshed, readBtn);
    assert.ok(env.document.activeElement === refreshed, 'background refresh keeps focus on the live toggle');

    // Marking unread sets skipAutoViewId so a subsequent onChanged refresh does NOT auto-view again.
    refreshed.click();
    await flush();
    assert.deepStrictEqual(env.calls.filter((call) => call.url === `/api/notifications/${ID1}/read`).map((call) => call.body.read), [false]);
    appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: 4 });
    await flush();
    assert.strictEqual(viewCalls.length, 1, 'mark-unread suppresses auto-view across later onChanged refresh');

    // (b) Live SSE onChanged arriving while initial off-page loadDetail(..., { view: true }) is in flight also preserves /view and focus.
    const sseGate1 = deferred();
    const sseGate2 = deferred();
    let sseDetailCalls = 0;
    const sseViewCalls = [];
    const sseEvents = makeAppEvents({ initialConnected: true });
    const envSse = mountNotifications({
      pathname: `/app/notifications/${ID1}`,
      appEvents: sseEvents,
      host: { v: 1, visible: true, intent: null, id: null },
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, total: 1, items: [] });
        }
        if (url === `/api/notifications/${ID1}`) {
          const call = ++sseDetailCalls;
          if (call === 1) await sseGate1.promise;
          else if (call === 2) await sseGate2.promise;
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, item: makeItem(ID1) });
        }
        if (url === `/api/notifications/${ID1}/view`) {
          sseViewCalls.push(url);
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, unread_total: 0, item: makeItem(ID1, { read: true, attention_revision: 2 }) });
        }
        return jsonResponse(404, {});
      },
    });
    await flush();
    sseEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: 1 });
    await flush();
    assert.strictEqual(sseDetailCalls, 2, 'onChanged superseded in-flight detail load');
    sseGate1.resolve();
    await flush();
    assert.strictEqual(sseViewCalls.length, 0, 'superseded SSE ticket #1 does not post /view');
    sseGate2.resolve();
    await flush();
    assert.strictEqual(sseViewCalls.length, 1, 'SSE-superseded cold detail load still posts /view');
    assert.strictEqual(envSse.document.activeElement, envSse.root.querySelector('.notices-message'), 'SSE-superseded cold detail load still focuses message');

    // (c) Leaving back to list before in-flight loadDetail finishes clears pending view/focus so ID1 is never viewed.
    const leaveGate = deferred();
    const leaveViewCalls = [];
    const leaveEvents = makeAppEvents({ initialConnected: false });
    const envLeave = mountNotifications({
      pathname: `/app/notifications/${ID1}`,
      clientWidth: 390,
      appEvents: leaveEvents,
      host: { v: 1, visible: true, intent: null, id: null },
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, total: 1, items: [makeItem(ID1)] });
        }
        if (url === `/api/notifications/${ID1}`) {
          await leaveGate.promise;
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, item: makeItem(ID1) });
        }
        if (url === `/api/notifications/${ID1}/view`) {
          leaveViewCalls.push(url);
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, unread_total: 0, item: makeItem(ID1, { read: true }) });
        }
        return jsonResponse(404, {});
      },
    });
    await flush();
    envLeave.root.querySelector('[data-action="back"]').click();
    await flush();
    leaveEvents.setConnected(true);
    leaveGate.resolve();
    await flush();
    assert.strictEqual(leaveViewCalls.length, 0, 'leaving before detail settles never posts /view');
  });

  await runner.test('empty notifications state renders full-width single column without reserved split detail pane', async () => {
    const envEmpty = mountNotifications({
      clientWidth: 1138,
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 0, total: 0, items: [] });
        }
        return jsonResponse(404, {});
      },
    });
    await flush();
    const split = envEmpty.root.querySelector('.notices-split');
    assert.ok(split && split.classList.contains('notices-split--single'), 'empty wide list applies notices-split--single');
    assert.ok(envEmpty.root.querySelector('.notices-detail')?.hasAttribute('hidden'), 'empty wide list hides detail pane');
  });

  await runner.test('security_update and ingest_rejected show localized category labels and Device Detail CTA', async () => {
    const devTarget = '/app/network/devices/aaaa111122223333';
    const items = [
      makeItem(ID1, {
        kind: 'security_update',
        title: 'a security update is ready for the solstone app on "studio"',
        body: 'version 2.0.38 is missing a security fix.',
        target: devTarget,
      }),
      makeItem(ID2, {
        kind: 'ingest_rejected',
        title: 'uploads turned away',
        body: 'your journal could not accept uploads.',
        target: devTarget,
      }),
    ];
    const env = mountNotifications({
      pathname: `/app/notifications/${ID1}`,
      fetch: async (url) => {
        if (url.startsWith('/api/notifications?')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 2, total: 2, items });
        }
        if (url === `/api/notifications/${ID1}`) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 2, item: items[0] });
        }
        return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 2, item: items[0] });
      },
    });
    await flush();
    const kinds = Array.from(env.root.querySelectorAll('.notices-row .notices-kind')).map((el) => el.textContent);
    assert.deepStrictEqual(kinds, ['security', 'device'], 'security_update maps to security and ingest_rejected maps to device');
    const openLink = env.root.querySelector('[data-action="open"]');
    assert.ok(openLink, 'detail renders open link for /app/network/devices/{cid_short}');
    assert.strictEqual(openLink.getAttribute('href'), devTarget);
    assert.strictEqual(openLink.textContent, 'inspect this device');
  });

  await runner.test('a notice whose cause is gone drops its old text and can\'t be marked unread', async () => {
    const items = [
      makeItem(ID1, { kind: 'security_update', state: 'resolved', settled: true, read: true, resolved_at: '2026-04-06T12:00:00Z', body: 'install the fix' }),
      makeItem(ID2, { kind: 'security_update', state: 'active', body: 'install the other fix' }),
    ];
    const open = async (id) => {
      const env = mountNotifications({
        pathname: `/app/notifications/${id}`,
        fetch: async (url) => {
          const envelope = { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1 };
          if (url.startsWith('/api/notifications?')) return jsonResponse(200, { ...envelope, total: 2, items });
          return jsonResponse(200, { ...envelope, item: items.find((item) => url.includes(item.id)) || items[0] });
        },
      });
      await flush();
      return env.root;
    };
    const original = 'Update for <b>device</b>';
    items[0].title = original;
    const gone = await open(ID1);
    const heading = root => root.querySelector('.notices-message h2').textContent;
    const rowTitle = root => root.querySelector('.notices-row[data-id="' + ID1 + '"] .notices-title').textContent;
    assert.ok(heading(gone) && heading(gone) !== original);
    assert.strictEqual(rowTitle(gone), heading(gone));
    assert.ok(gone.querySelector('.notices-message').textContent.includes(original));
    assert.strictEqual(gone.querySelector('.notices-message b'), null);
    items[0].state = 'withdrawn';
    const withdrawn = await open(ID1);
    assert.notStrictEqual(heading(withdrawn), heading(gone));
    assert.strictEqual(rowTitle(withdrawn), heading(withdrawn));
    assert.ok(withdrawn.querySelector('.notices-message').textContent.includes(original));
    items[0].title = 'a security update is ready for the solstone app on "studio "2""';
    const named = await open(ID1);
    assert.ok(heading(named).includes('studio "2"'), 'a device notice says which device');
    assert.strictEqual(rowTitle(named), heading(named));
    items[0].state = 'resolved';
    const namedGone = await open(ID1);
    assert.ok(heading(namedGone).includes('studio "2"'));
    assert.notStrictEqual(heading(namedGone), heading(named));
    items[0].kind = 'backup';
    items[0].title = 'Earlier backup';
    assert.strictEqual(heading(await open(ID1)), items[0].title);
    assert.ok(!gone.textContent.includes('install the fix'));
    assert.ok(gone.querySelector('.notices-message .notices-body').textContent.includes('2026'));
    const rowBody = (root, id) => root.querySelector('.notices-row[data-id="' + id + '"] .notices-body').textContent;
    assert.strictEqual(rowBody(gone, ID1), gone.querySelector('.notices-message .notices-body').textContent, 'a settled notice is whole in the list');
    assert.strictEqual(gone.querySelector('[data-action="read"]'), null);
    items[1].body = 'install the other fix '.repeat(8);
    const long = rowBody(await open(ID2), ID2);
    assert.ok(long.endsWith('\u2026') && items[1].body.startsWith(long.slice(0, -1)), 'a longer notice shows that there is more');
    const holds = await open(ID2);
    assert.strictEqual(heading(holds), items[1].title);
    assert.ok(holds.querySelector('.notices-message .notices-body').textContent.includes('install the other fix'));
    assert.ok(holds.querySelector('[data-action="read"]'));
  });

  await runner.test('only a notice read somewhere else says the list came from another device', async () => {
    const changed = async (after) => {
      let revision = 1;
      const env = mountNotifications({
        fetch: async () => jsonResponse(200, {
          protocol_version: 1, generation: 'g1', revision, unread_total: 2 - revision, total: 1,
          items: [makeItem(ID1, revision === 1 ? { read: false, settled: false } : { read: true, revision, ...after })],
        }),
      });
      await flush();
      revision = 2;
      env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision });
      await flush();
      assert.strictEqual(env.root.querySelector('.notices-row').getAttribute('data-unread'), 'false');
      return env.root.querySelector('[data-notice-remote]');
    };
    assert.strictEqual(await changed({ settled: true, state: 'resolved' }), null);
    assert.ok(await changed({ settled: false }));
  });

  await runner.test('the page reports itself ready from the read that drew it', async () => {
    const answer = (items) => jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: items.length, total: items.length, items });
    const overtaken = {
      'a change on the live stream': (env) => env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: 1 }),
      'the live stream opening': (env) => env.appEvents.setConnected(true),
    };
    for (const [name, overtake] of Object.entries(overtaken)) {
      for (const [last, state] of [[answer([]), 'empty'], [answer([makeItem(ID1)]), 'content'], [jsonResponse(503, {}), 'error']]) {
        const reads = [];
        const env = mountNotifications({
          appEvents: makeAppEvents({ initialConnected: false }),
          fetch: () => { const read = deferred(); reads.push(read); return read.promise; },
        });
        await flush();
        overtake(env);
        await flush();
        assert.strictEqual(reads.length, 2, `${name} starts a second read`);
        reads[0].resolve(answer([]));
        await flush();
        assert.ok(env.root.querySelector('[data-notice-state="loading"]'), 'the overtaken read draws nothing');
        assert.deepStrictEqual(env.ctx.readyStates, [], `${name}: nothing is drawn, so nothing is ready`);
        reads[1].resolve(last);
        await flush();
        assert.deepStrictEqual(env.ctx.readyStates, [state], name);
        if (state === 'error') env.root.querySelector('[data-action="retry"]').click();
        else env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: 2 });
        await flush();
        reads[2].resolve(answer([makeItem(ID1)]));
        await flush();
        // Only a page that failed has something to add: that it is there after all.
        assert.deepStrictEqual(env.ctx.readyStates, state === 'error' ? ['error', 'content'] : [state], name);
      }
    }
  });

  await runner.test('what the view says it needs is what opening it asks for', async () => {
    for (const [pathname, reads] of [['/app/notifications/', 1], ['/app/notifications/' + ID1, 2]]) {
      const env = mountNotifications({
        pathname,
        fetch: async (url) => (url.includes(ID1)
          ? jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, item: makeItem(ID1) })
          : jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, total: 1, items: [makeItem(ID1)] })),
      });
      const opened = env.calls.filter((call) => call.method === 'GET').map((call) => call.url).slice(0, reads);
      const named = [];
      await env.registered.needs({ pathname }, async (url) => { named.push(url); });
      assert.deepStrictEqual(named.sort(), opened.sort());
      assert.strictEqual(named.length, reads);
      await flush();
    }
  });

  await runner.test('one notice and the number of notices are worded apart', async () => {
    const asked = [];
    const env = mountNotifications({
      fetch: async () => jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 2, total: 2, items: [makeItem(ID1), makeItem(ID2)] }),
      extra: { JournalI18n: { render(id, args) { asked.push([id, args]); return id; }, formatDate: () => null, formatClock: () => null, dateInSentence: (text) => text } },
    });
    await flush();
    const ids = asked.map(([id]) => id);
    assert.ok(ids.includes('journal.window.notifications.notice.unread'), 'a row names the state of one notice');
    assert.ok(asked.some(([id, args]) => id === 'journal.window.notifications.unread.count' && args[0][1] === 2), 'the spoken line counts them');
    assert.strictEqual(env.root.querySelector('.notices-live').textContent, 'journal.window.notifications.unread.count');
  });

  runner.finish();
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
