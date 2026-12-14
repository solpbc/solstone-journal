// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

'use strict';

const assert = require('node:assert');
const path = require('node:path');
const {
  flush,
  deferred,
  makeLocks,
  makeAppEvents,
  jsonResponse,
  rawResponse,
  createWindow,
  createRunner,
} = require('./notice_dom_harness');

const staticDir = path.resolve(__dirname, '../assets/static');
const appJsPath = path.join(staticDir, 'app.js');
const noticeContextPath = path.join(staticDir, 'notice_context.js');

const ID1 = '11111111111111111111111111111111';
const ID2 = '22222222222222222222222222222222';
const ID3 = '33333333333333333333333333333333';

function makeNotificationClass() {
  const created = [];
  class FakeNotification {
    constructor(title, opts = {}) {
      this.title = title;
      this.body = opts.body || '';
      this.tag = opts.tag || '';
      this.closed = false;
      this.onclick = null;
      this.onclose = null;
      created.push(this);
    }
    close() { this.closed = true; }
  }
  FakeNotification.permission = 'granted';
  FakeNotification.requestPermission = async () => FakeNotification.permission;
  FakeNotification.created = created;
  return FakeNotification;
}

function bootApp(opts = {}) {
  const calls = [];
  const fetchImpl = async (url, init) => {
    calls.push({ url: String(url), init: init || {} });
    if (opts.fetch) return opts.fetch(String(url), init || {});
    if (String(url) === '/app/notifications/ready.json') return jsonResponse(200, { protocol_version: 1 });
    if (String(url) === '/api/notifications?limit=1') {
      return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 0, unread_total: 0, total: 0, items: [] });
    }
    return jsonResponse(404, {});
  };
  const Notification = opts.Notification || makeNotificationClass();
  const appEvents = 'appEvents' in opts ? opts.appEvents : makeAppEvents({ initialConnected: opts.initialConnected !== false });
  const locks = 'locks' in opts ? opts.locks : makeLocks();
  const routed = [];
  const solRouter = 'solRouter' in opts ? opts.solRouter : {
    navigate(p) { routed.push(p); return true; },
  };
  const env = createWindow({
    fetch: fetchImpl,
    locks,
    pathname: opts.pathname || '/app/home/',
    blockStorage: Boolean(opts.blockStorage),
    extra: {
      ConveyIcons: { svg: (name) => `<svg data-icon="${name}"></svg>` },
      Notification,
      appEvents,
      solRouter,
      solDashboardLock: opts.solDashboardLock || { covered: false },
      ...(opts.extra || {}),
    },
  });
  if (opts.loadNoticeContext !== false) env.runFile(noticeContextPath);
  if (opts.coveredAttr) env.document.documentElement.setAttribute('data-dashboard-covered', '1');
  if (opts.hidden) env.document.hidden = true;
  if (opts.autoInstall === false) {
    const savedPerm = Notification.permission;
    Notification.permission = 'default';
    env.runFile(appJsPath);
    Notification.permission = savedPerm;
  } else {
    env.runFile(appJsPath);
  }
  return { ...env, calls, Notification, appEvents, locks, routed };
}

function noticeDetail(id, overrides = {}) {
  return {
    protocol_version: 1,
    generation: overrides.generation || 'g1',
    revision: overrides.revision ?? 1,
    item: {
      id,
      kind: overrides.kind || 'weekly',
      state: overrides.state || 'event',
      title: overrides.title ?? 'Weekly ready',
      body: overrides.body ?? 'Take a look.',
      read: overrides.read ?? false,
      revision: 1,
      attention_revision: 1,
      ...overrides.item,
    },
  };
}

async function main() {
  const runner = createRunner('DOM CASES');

  await runner.test('SSE changed triggers wait=0&live=1 (including fresh revision 0), reconnect uses wait=0 without live=1, never wait=20, and initial connected state does not double-fetch', async () => {
    const seen = [];
    let changeCalls = 0;
    const gate = deferred();
    const env = bootApp({
      fetch: async (url) => {
        seen.push(url);
        if (url === '/app/notifications/ready.json') return jsonResponse(200, { protocol_version: 1 });
        if (url === '/api/notifications?limit=1') {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 0, unread_total: 0, total: 0, items: [] });
        }
        if (url.startsWith('/api/notifications/changes')) {
          changeCalls += 1;
          if (changeCalls === 1) {
            return jsonResponse(200, {
              protocol_version: 1, generation: 'g1', revision: 1, reset: false,
              items: [{ op: 'upsert', id: ID1, alert: true }],
            });
          }
          if (changeCalls === 2) {
            await gate.promise;
            return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, reset: false, items: [] });
          }
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, reset: false, items: [] });
        }
        if (url === `/api/notifications/${ID1}`) return jsonResponse(200, noticeDetail(ID1));
        return jsonResponse(404, {});
      },
    });
    await flush();
    assert.deepStrictEqual(seen, ['/app/notifications/ready.json', '/api/notifications?limit=1']);

    // Live SSE on fresh journal (since=0) sends wait=0&live=1 and pops alert.
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: 1 });
    await flush();
    assert.strictEqual(seen[2], '/api/notifications/changes?generation=g1&since=0&wait=0&live=1');
    assert.strictEqual(env.Notification.created.length, 1);
    assert.strictEqual(env.Notification.created[0].title, 'Weekly ready');

    // Reconnect triggers catch-up (wait=0, no live=1); live SSE arriving during catch-up queues live=1 that another catch-up cannot downgrade.
    env.appEvents.setConnected(false);
    env.appEvents.setConnected(true);
    await flush(4);
    assert.strictEqual(seen[4], '/api/notifications/changes?generation=g1&since=1&wait=0');
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed', generation: 'g1', revision: 2 });
    env.appEvents.setConnected(false);
    env.appEvents.setConnected(true);
    gate.resolve();
    await flush();
    assert.strictEqual(seen[5], '/api/notifications/changes?generation=g1&since=1&wait=0&live=1');
    assert.ok(seen.every((u) => !u.includes('wait=20')), 'no wait=20 long-poll ever issued');
  });

  await runner.test('item.alert dedupes per (generation, id) before and after construction, alert=false closes read/resolved/withdrawn/404 without popping, cancel closes named only, transient detail errors retry on recovery', async () => {
    let id1Calls = 0;
    let id3Calls = 0;
    const env = bootApp({
      fetch: async (url) => {
        if (url === '/app/notifications/ready.json') return jsonResponse(200, { protocol_version: 1 });
        if (url === '/api/notifications?limit=1') {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 0, total: 0, items: [] });
        }
        if (url.startsWith('/api/notifications/changes')) {
          if (url.includes('since=1')) {
            return jsonResponse(200, {
              protocol_version: 1, generation: 'g1', revision: 2, reset: false,
              items: [
                { op: 'upsert', id: ID1, alert: true },
                { op: 'upsert', id: ID1, alert: true },
                { op: 'upsert', id: ID2, alert: false },
                { op: 'upsert', id: ID3, alert: true },
              ],
            });
          }
          if (url.includes('since=2') && !url.includes('live=1')) {
            return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, reset: false, items: [] });
          }
          if (url.includes('since=2') && url.includes('live=1')) {
            return jsonResponse(200, {
              protocol_version: 1, generation: 'g1', revision: 3, reset: false,
              items: [{ op: 'upsert', id: ID3, alert: true }],
            });
          }
          if (url.includes('since=3') && url.includes('live=1')) {
            return jsonResponse(200, {
              protocol_version: 1, generation: 'g1', revision: 4, reset: false,
              items: [{ op: 'cancel', id: ID3 }, { op: 'upsert', id: ID1, alert: false }],
            });
          }
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 4, reset: false, items: [] });
        }
        if (url === `/api/notifications/${ID1}`) {
          id1Calls += 1;
          if (id1Calls === 1) return jsonResponse(503, {});
          if (id1Calls === 2) return jsonResponse(200, noticeDetail(ID1, { title: 'Retried 1' }));
          if (id1Calls === 3) return jsonResponse(503, {});
          return jsonResponse(200, noticeDetail(ID1, { state: 'resolved' }));
        }
        if (url === `/api/notifications/${ID3}`) {
          id3Calls += 1;
          return jsonResponse(200, noticeDetail(ID3, { title: 'Live 3' }));
        }
        return jsonResponse(404, {});
      },
    });
    await flush();

    // Batch with duplicate ID1 upserts fetches ID1 once (503 -> queued), never fetches alert:false ID2, constructs Live 3.
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    assert.strictEqual(id1Calls, 1, 'duplicate in-batch ID1 upserts fetch detail once');
    assert.ok(!env.calls.some((c) => c.url === `/api/notifications/${ID2}`), 'alert:false ID2 never fetched');
    assert.strictEqual(env.Notification.created.length, 1);
    assert.strictEqual(env.Notification.created[0].title, 'Live 3');

    // Online recovery retries failed ID1 show detail and constructs Retried 1.
    env.window.dispatchEvent('online');
    await flush();
    assert.strictEqual(env.Notification.created.length, 2);
    assert.strictEqual(env.Notification.created[1].title, 'Retried 1');

    // Repeat alert:true for already-constructed ID3 in same generation is deduped (zero extra detail fetch or Notification).
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    assert.strictEqual(id3Calls, 1, 'already-constructed ID3 is not re-fetched');
    assert.strictEqual(env.Notification.created.length, 2, 'already-constructed ID3 is not re-presented');

    // Cancel closes Live 3 only; ID1 alert:false hits 503 on close detail, then online recovery closes Retried 1.
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    assert.strictEqual(env.Notification.created[0].closed, true, 'cancel closed Live 3');
    assert.strictEqual(env.Notification.created[1].closed, false, 'ID1 close detail failed transiently');
    env.window.dispatchEvent('online');
    await flush();
    assert.strictEqual(env.Notification.created[1].closed, true, 'ID1 close detail retried on recovery and closed banner');
  });

  await runner.test('navigator.locks enforces single-tab leadership, aborts queued waiter cleanly on pagehide, hands off on pagehide, reconciles on persisted pageshow, and falls back when locks absent or SecurityError', async () => {
    const unhandled = [];
    const onRejection = (err) => unhandled.push(err);
    process.on('unhandledRejection', onRejection);
    try {
      const sharedLocks = makeLocks();
      let listRev = 5;
      let id1Read = false;
      const makeTab = () => bootApp({
        locks: sharedLocks,
        fetch: async (url) => {
          if (url === '/app/notifications/ready.json') return jsonResponse(200, { protocol_version: 1 });
          if (url === '/api/notifications?limit=1') {
            return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: listRev, unread_total: 1, total: 1, items: [] });
          }
          if (url.startsWith('/api/notifications/changes')) {
            return jsonResponse(200, {
              protocol_version: 1, generation: 'g1', revision: 6, reset: false,
              items: [{ op: 'upsert', id: ID1, alert: true }],
            });
          }
          if (url === `/api/notifications/${ID1}`) return jsonResponse(200, noticeDetail(ID1, { read: id1Read }));
          return jsonResponse(404, {});
        },
      });

      const tab1 = makeTab();
      const tab2 = makeTab();
      const tab3 = makeTab();
      await flush();
      assert.ok(tab1.calls.length > 0, 'tab1 acquired leadership');
      assert.strictEqual(tab2.calls.length, 0, 'tab2 waiting behind tab1');
      assert.strictEqual(tab3.calls.length, 0, 'tab3 waiting behind tab2');

      // Queued non-leader tab2 hides -> lock wait aborts cleanly with zero unhandled rejections.
      tab2.window.dispatchEvent({ type: 'pagehide', persisted: false });
      await flush();
      assert.strictEqual(unhandled.length, 0, 'no unhandled AbortError rejection');

      // Tab1 pops a banner, then enters bfcache (persisted pagehide) -> keeps banner, hands lock to tab3.
      tab1.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
      await flush();
      assert.strictEqual(tab1.Notification.created.length, 1);
      tab1.window.dispatchEvent({ type: 'pagehide', persisted: true });
      await flush();
      assert.strictEqual(tab1.Notification.created[0].closed, false, 'persisted pagehide keeps banner');
      assert.ok(tab3.calls.length > 0, 'tab3 took leadership after tab1 pagehide');

      // While tab1 was away, ID1 was read; tab3 closes, tab1 resumes via persisted pageshow and reconciles off-page detail.
      id1Read = true;
      listRev = 7;
      tab3.window.dispatchEvent({ type: 'pagehide', persisted: false });
      tab1.window.dispatchEvent({ type: 'pageshow', persisted: true });
      await flush();
      assert.strictEqual(tab1.Notification.created[0].closed, true, 'persisted pageshow reconciled and closed read banner');

      // Fallback when navigator.locks is absent or rejects with SecurityError.
      const noLockTab = bootApp({ locks: null });
      const errLockTab = bootApp({ locks: makeLocks({ mode: 'reject' }) });
      await flush();
      assert.ok(noLockTab.calls.some((c) => c.url === '/api/notifications?limit=1'));
      assert.ok(errLockTab.calls.some((c) => c.url === '/api/notifications?limit=1'));
      assert.strictEqual(unhandled.length, 0);
    } finally {
      process.off('unhandledRejection', onRejection);
    }
  });

  await runner.test('blocked localStorage and sessionStorage still install presenter and route deferred clicks via memory fallback', async () => {
    const env = bootApp({
      blockStorage: true,
      fetch: async (url) => {
        if (url === '/app/notifications/ready.json') return jsonResponse(200, { protocol_version: 1 });
        if (url === '/api/notifications?limit=1') {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 1, total: 1, items: [] });
        }
        if (url.startsWith('/api/notifications/changes')) {
          return jsonResponse(200, {
            protocol_version: 1, generation: 'g1', revision: 2, reset: false,
            items: [{ op: 'upsert', id: ID1, alert: true }],
          });
        }
        if (url === `/api/notifications/${ID1}`) return jsonResponse(200, noticeDetail(ID1));
        return jsonResponse(404, {});
      },
    });
    await flush();
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    assert.strictEqual(env.Notification.created.length, 1);

    // Engage lock cover, click banner -> deferred in memory despite throwing sessionStorage -> unlock navigates once.
    env.document.documentElement.setAttribute('data-dashboard-covered', '1');
    env.Notification.created[0].onclick();
    assert.deepStrictEqual(env.routed, []);
    env.document.documentElement.removeAttribute('data-dashboard-covered');
    env.window.dispatchEvent('sol-dashboard-unlocked');
    env.window.dispatchEvent('sol-dashboard-unlocked');
    assert.deepStrictEqual(env.routed, [`/app/notifications/${ID1}`]);
  });

  await runner.test('transient 401/403/5xx/non-JSON/network errors recover cleanly; 404 or non-v1 ready.json stops permanently', async () => {
    const responses = [
      () => jsonResponse(401, {}),
      () => jsonResponse(403, {}),
      () => jsonResponse(503, {}),
      () => rawResponse(200, '<html>login</html>'),
      () => { throw new Error('offline'); },
      () => jsonResponse(200, { protocol_version: 1 }),
    ];
    let readyIdx = 0;
    let changesFailed = false;
    const env = bootApp({
      fetch: async (url) => {
        if (url === '/app/notifications/ready.json') return responses[Math.min(readyIdx++, responses.length - 1)]();
        if (url === '/api/notifications?limit=1') {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, unread_total: 0, total: 0, items: [] });
        }
        if (url.startsWith('/api/notifications/changes')) {
          if (!changesFailed) { changesFailed = true; return jsonResponse(502, {}); }
          return jsonResponse(200, {
            protocol_version: 1, generation: 'g1', revision: 2, reset: false,
            items: [{ op: 'upsert', id: ID1, alert: true }],
          });
        }
        if (url === `/api/notifications/${ID1}`) return jsonResponse(200, noticeDetail(ID1));
        return jsonResponse(404, {});
      },
    });
    await flush(); // 401
    env.window.dispatchEvent('online'); await flush(); // 403
    env.window.dispatchEvent('sol-dashboard-unlocked'); await flush(); // 503
    env.document.hidden = false; env.document.dispatchEvent('visibilitychange'); await flush(); // non-JSON
    env.appEvents.setConnected(false); env.appEvents.setConnected(true); await flush(); // network throw
    env.window.dispatchEvent('online'); await flush(); // 200 ready + list cursor
    assert.ok(env.calls.some((c) => c.url === '/api/notifications?limit=1'), 'recovered through all 5 transient faults');

    // Transient 502 on /changes recovers on next live event.
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' }); await flush();
    assert.strictEqual(env.Notification.created.length, 0);
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' }); await flush();
    assert.strictEqual(env.Notification.created.length, 1);

    // 404 or protocol_version !== 1 on ready.json stops permanently without retry.
    const env404 = bootApp({ fetch: async () => jsonResponse(404, {}) });
    await flush();
    const count404 = env404.calls.length;
    env404.window.dispatchEvent('online');
    env404.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    assert.strictEqual(env404.calls.length, count404);

    const envV2 = bootApp({ fetch: async () => jsonResponse(200, { protocol_version: 2 }) });
    await flush();
    const countV2 = envV2.calls.length;
    envV2.window.dispatchEvent('online');
    await flush();
    assert.strictEqual(envV2.calls.length, countV2);
  });

  await runner.test('Dashboard Lock suppresses OS Notification across all 3 paths (live presenter, notifications.show without SolNotice, presentTest) while background unlocked tab still alerts', async () => {
    // 1. Live presenter: covered at accept via data-dashboard-covered -> suppressed (zero Notification, zero coveredAtAccept bypass).
    const coveredEnv = bootApp({
      coveredAttr: true,
      fetch: async (url) => {
        if (url === '/app/notifications/ready.json') return jsonResponse(200, { protocol_version: 1 });
        if (url === '/api/notifications?limit=1') return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, items: [] });
        if (url.startsWith('/api/notifications/changes')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, reset: false, items: [{ op: 'upsert', id: ID1, alert: true }] });
        }
        if (url === `/api/notifications/${ID1}`) return jsonResponse(200, noticeDetail(ID1));
        return jsonResponse(404, {});
      },
    });
    await flush();
    coveredEnv.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    assert.strictEqual(coveredEnv.Notification.created.length, 0, 'covered at accept suppresses live alert');

    // 2. Live presenter: cover engages mid-flight during detail fetch via solDashboardLock.covered -> suppressed.
    const detailGate = deferred();
    const midFlightEnv = bootApp({
      fetch: async (url) => {
        if (url === '/app/notifications/ready.json') return jsonResponse(200, { protocol_version: 1 });
        if (url === '/api/notifications?limit=1') return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, items: [] });
        if (url.startsWith('/api/notifications/changes')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, reset: false, items: [{ op: 'upsert', id: ID1, alert: true }] });
        }
        if (url === `/api/notifications/${ID1}`) { await detailGate.promise; return jsonResponse(200, noticeDetail(ID1)); }
        return jsonResponse(404, {});
      },
    });
    await flush();
    midFlightEnv.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush(4);
    midFlightEnv.window.solDashboardLock.covered = true;
    detailGate.resolve();
    await flush();
    assert.strictEqual(midFlightEnv.Notification.created.length, 0, 'mid-flight lock suppresses live alert');

    // 3. Background unlocked tab (document.hidden && !covered) still shows live alert.
    const hiddenEnv = bootApp({
      hidden: true,
      fetch: async (url) => {
        if (url === '/app/notifications/ready.json') return jsonResponse(200, { protocol_version: 1 });
        if (url === '/api/notifications?limit=1') return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, items: [] });
        if (url.startsWith('/api/notifications/changes')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, reset: false, items: [{ op: 'upsert', id: ID1, alert: true }] });
        }
        if (url === `/api/notifications/${ID1}`) return jsonResponse(200, noticeDetail(ID1));
        return jsonResponse(404, {});
      },
    });
    await flush();
    hiddenEnv.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    assert.strictEqual(hiddenEnv.Notification.created.length, 1, 'hidden unlocked tab shows live alert');

    // 4. AppServices.notifications.show (with window.SolNotice === undefined) suppresses when data-dashboard-covered OR solDashboardLock.covered.
    const showEnv = bootApp({ loadNoticeContext: false, autoInstall: false, coveredAttr: true });
    showEnv.window.AppServices.notifications.show({ app: 'backup', title: 'Secret', message: 'Plaintext' });
    assert.strictEqual(showEnv.Notification.created.length, 0, 'notifications.show suppresses under data-dashboard-covered without SolNotice');
    showEnv.document.documentElement.removeAttribute('data-dashboard-covered');
    showEnv.window.solDashboardLock.covered = true;
    showEnv.window.AppServices.notifications.show({ app: 'backup', title: 'Secret2', message: 'Plaintext2' });
    assert.strictEqual(showEnv.Notification.created.length, 0, 'notifications.show suppresses under solDashboardLock.covered');
    showEnv.window.solDashboardLock.covered = false;
    showEnv.window.AppServices.notifications.show({ app: 'backup', title: 'Allowed', message: 'Unlocked' });
    assert.strictEqual(showEnv.Notification.created.length, 1);

    // 5. AppServices.notifications.presentTest suppresses upfront and mid-flight when covered.
    const testGate = deferred();
    const testEnv = bootApp({
      autoInstall: false,
      fetch: async (url) => {
        if (url === `/api/notifications/${ID1}`) {
          await testGate.promise;
          return jsonResponse(200, noticeDetail(ID1, { kind: 'test', title: 'Test', body: 'Body' }));
        }
        return jsonResponse(404, {});
      },
    });
    const p = testEnv.window.AppServices.notifications.presentTest({ id: ID1 });
    await flush(2);
    testEnv.document.documentElement.setAttribute('data-dashboard-covered', '1');
    testGate.resolve();
    await p;
    assert.strictEqual(testEnv.Notification.created.length, 0, 'presentTest suppresses when covered mid-flight');
  });

  await runner.test('clicks route via solRouter.navigate with location.assign fallback, and deferred clicks clear on generation mismatch', async () => {
    // Live click with router returning false falls back to location.assign.
    let routerResult = true;
    const routed = [];
    const env = bootApp({
      solRouter: { navigate(p) { routed.push(p); return routerResult; } },
      fetch: async (url) => {
        if (url === '/app/notifications/ready.json') return jsonResponse(200, { protocol_version: 1 });
        if (url === '/api/notifications?limit=1') return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, items: [] });
        if (url.startsWith('/api/notifications/changes')) {
          if (url.includes('since=1')) {
            return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, reset: false, items: [{ op: 'upsert', id: ID1, alert: true }] });
          }
          if (url.includes('since=2')) {
            return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 3, reset: false, items: [{ op: 'upsert', id: ID2, alert: true }] });
          }
          if (url.includes('generation=g2')) {
            return jsonResponse(200, { protocol_version: 1, generation: 'g2', revision: 2, reset: false, items: [{ op: 'upsert', id: ID2, alert: true }] });
          }
          return jsonResponse(200, { protocol_version: 1, generation: 'g2', revision: 1, reset: true, items: [] });
        }
        if (url === `/api/notifications/${ID1}`) return jsonResponse(200, noticeDetail(ID1));
        if (url === `/api/notifications/${ID2}`) return jsonResponse(200, noticeDetail(ID2, { generation: env.calls.some((c) => c.url.includes('generation=g2')) ? 'g2' : 'g1' }));
        if (url === `/api/notifications/${ID3}`) return jsonResponse(200, noticeDetail(ID3, { kind: 'test' }));
        return jsonResponse(404, {});
      },
    });
    await flush();
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    routerResult = false;
    env.Notification.created[0].onclick();
    assert.deepStrictEqual(routed, [`/app/notifications/${ID1}`]);
    assert.deepStrictEqual(env.window.location.assigned, [`/app/notifications/${ID1}`]);

    // presentTest click uses solRouter.navigate when it returns true (no location.assign).
    routerResult = true;
    await env.window.AppServices.notifications.presentTest({ id: ID3 });
    env.Notification.created[1].onclick();
    assert.deepStrictEqual(routed, [`/app/notifications/${ID1}`, `/app/notifications/${ID3}`]);
    assert.strictEqual(env.window.location.assigned.length, 1);

    // Deferred click stored under g1 clears without navigating when generation resets to g2, owned g1 banner closes, and dedupe clears for g2.
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    env.document.documentElement.setAttribute('data-dashboard-covered', '1');
    env.Notification.created[2].onclick();
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' }); // reset -> g2
    await flush();
    assert.strictEqual(env.Notification.created[2].closed, true, 'g1 -> g2 reset closed owned g1 banner');
    env.document.documentElement.removeAttribute('data-dashboard-covered');
    env.window.dispatchEvent('sol-dashboard-unlocked');
    assert.strictEqual(routed.length, 2, 'stale g1 deferred click cleared on g2 reset');
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' }); // g2 alert for ID2
    await flush();
    assert.strictEqual(env.Notification.created.length, 4, 'g1 -> g2 reset cleared constructed dedupe so ID2 can present under g2');
  });

  await runner.test('different-generation reset invalidates scope; same-generation reset reconciles owned banners without rewinding cursor and retries transient snapshot failures', async () => {
    let stage = 0;
    let listReads = 0;
    const seenUrls = [];
    const env = bootApp({
      fetch: async (url) => {
        seenUrls.push(url);
        if (url === '/app/notifications/ready.json') return jsonResponse(200, { protocol_version: 1 });
        if (url === '/api/notifications?limit=1') {
          listReads += 1;
          if (listReads === 1) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, items: [] });
          if (listReads === 2) return jsonResponse(503, {}); // transient snapshot failure
          if (listReads === 3) return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 4, items: [] }); // behind floor 5
          return jsonResponse(200, {
            protocol_version: 1, generation: 'g1', revision: 6,
            items: [{ id: ID1, read: true, state: 'event', revision: 1, attention_revision: 2 }],
          });
        }
        if (url.startsWith('/api/notifications/changes')) {
          stage += 1;
          if (stage === 1) {
            return jsonResponse(200, {
              protocol_version: 1, generation: 'g1', revision: 2, reset: false,
              items: [{ op: 'upsert', id: ID1, alert: true }, { op: 'upsert', id: ID2, alert: true }],
            });
          }
          if (stage === 2) {
            return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 5, reset: true, items: [] });
          }
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 6, reset: false, items: [] });
        }
        if (url === `/api/notifications/${ID1}`) return jsonResponse(200, noticeDetail(ID1, { title: 'One' }));
        if (url === `/api/notifications/${ID2}`) {
          if (listReads >= 4) return jsonResponse(404, {});
          return jsonResponse(200, noticeDetail(ID2, { title: 'Two' }));
        }
        return jsonResponse(404, {});
      },
    });
    await flush();
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    assert.strictEqual(env.Notification.created.length, 2);

    // Same-generation reset -> rev 5 -> listRead #2 hits 503 -> retained in snapshotDue.
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    assert.strictEqual(env.Notification.created[0].closed, false);

    // Recovery #1 -> listRead #3 returns rev 4 (< floor 5) -> rejected without rewinding cursor!
    env.window.dispatchEvent('online');
    await flush();
    assert.strictEqual(env.Notification.created[0].closed, false);

    // Recovery #2 -> listRead #4 returns rev 6 -> closes ID1 (on-page read:true) and ID2 (off-page 404), then calls changes with since=6!
    env.window.dispatchEvent('online');
    await flush();
    assert.strictEqual(env.Notification.created[0].closed, true, 'ID1 closed from on-page read:true');
    assert.strictEqual(env.Notification.created[1].closed, true, 'ID2 closed from off-page 404');
    assert.ok(seenUrls.some((u) => u.includes('since=6&wait=0')), 'cursor never rewound below floor 5');
  });

  await runner.test('revoked permission halts controller and re-granting via requestNotificationPermission re-installs cleanly', async () => {
    const env = bootApp({
      fetch: async (url) => {
        if (url === '/app/notifications/ready.json') return jsonResponse(200, { protocol_version: 1 });
        if (url === '/api/notifications?limit=1') return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, items: [] });
        if (url.startsWith('/api/notifications/changes')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, reset: false, items: [{ op: 'upsert', id: ID1, alert: true }] });
        }
        if (url === `/api/notifications/${ID1}`) return jsonResponse(200, noticeDetail(ID1));
        return jsonResponse(404, {});
      },
    });
    await flush();
    env.Notification.permission = 'denied';
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    assert.strictEqual(env.Notification.created.length, 0);

    env.Notification.permission = 'granted';
    await env.window.AppServices.requestNotificationPermission();
    await flush();
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    assert.strictEqual(env.Notification.created.length, 1, 're-installed after permission re-grant');
  });

  await runner.test('embedded host halts presenter; notifications list or matching visible notice suppresses OS alert while another open notice still alerts', async () => {
    const embeddedEnv = bootApp({ extra: { __solstoneNoticeHost: { visible: true } } });
    await flush();
    assert.strictEqual(embeddedEnv.calls.length, 0, 'embedded host does not install presenter');

    let visibleId = ID1;
    let stage = 0;
    const env = bootApp({
      pathname: `/app/notifications/${ID1}`,
      extra: { __solstoneVisibleNoticeId: () => visibleId },
      fetch: async (url) => {
        if (url === '/app/notifications/ready.json') return jsonResponse(200, { protocol_version: 1 });
        if (url === '/api/notifications?limit=1') return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, items: [] });
        if (url.startsWith('/api/notifications/changes')) {
          stage += 1;
          if (stage === 1) {
            return jsonResponse(200, {
              protocol_version: 1, generation: 'g1', revision: 2, reset: false,
              items: [{ op: 'upsert', id: ID1, alert: true }, { op: 'upsert', id: ID2, alert: true }],
            });
          }
          return jsonResponse(200, {
            protocol_version: 1, generation: 'g1', revision: 3, reset: false,
            items: [{ op: 'upsert', id: ID3, alert: true }],
          });
        }
        if (url === `/api/notifications/${ID2}`) return jsonResponse(200, noticeDetail(ID2, { title: 'Other' }));
        if (url === `/api/notifications/${ID3}`) return jsonResponse(200, noticeDetail(ID3, { title: 'List suppressed' }));
        return jsonResponse(404, {});
      },
    });
    await flush();
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    assert.strictEqual(env.Notification.created.length, 1);
    assert.strictEqual(env.Notification.created[0].title, 'Other', 'matching open ID1 suppressed; other ID2 alerted');

    // On /app/notifications list, new alerts are suppressed — including when navigating onto /app/notifications/ mid-flight during detail fetch!
    env.window.location.pathname = '/app/notifications/';
    visibleId = null;
    env.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    assert.strictEqual(env.Notification.created.length, 1, 'notifications list suppresses OS alert');

    const navGate = deferred();
    const navEnv = bootApp({
      pathname: '/app/home/',
      fetch: async (url) => {
        if (url === '/app/notifications/ready.json') return jsonResponse(200, { protocol_version: 1 });
        if (url === '/api/notifications?limit=1') return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 1, items: [] });
        if (url.startsWith('/api/notifications/changes')) {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, reset: false, items: [{ op: 'upsert', id: ID1, alert: true }] });
        }
        if (url === `/api/notifications/${ID1}`) { await navGate.promise; return jsonResponse(200, noticeDetail(ID1)); }
        return jsonResponse(404, {});
      },
    });
    await flush();
    navEnv.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush(4);
    navEnv.window.location.pathname = '/app/notifications/';
    navGate.resolve();
    await flush();
    assert.strictEqual(navEnv.Notification.created.length, 0, 'navigating onto /app/notifications/ mid-flight suppresses alert');

    // Off-page handle detail 503 during reconciliation queues retry close that succeeds on online recovery!
    let reconcileDetailCount = 0;
    let reconcileStage = 0;
    const recEnv = bootApp({
      fetch: async (url) => {
        if (url === '/app/notifications/ready.json') return jsonResponse(200, { protocol_version: 1 });
        if (url === '/api/notifications?limit=1') {
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: reconcileStage === 0 ? 1 : 5, items: [] });
        }
        if (url.startsWith('/api/notifications/changes')) {
          reconcileStage += 1;
          if (reconcileStage === 1) {
            return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 2, reset: false, items: [{ op: 'upsert', id: ID1, alert: true }] });
          }
          if (reconcileStage === 2) {
            return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 5, reset: true, items: [] });
          }
          return jsonResponse(200, { protocol_version: 1, generation: 'g1', revision: 5, reset: false, items: [] });
        }
        if (url === `/api/notifications/${ID1}`) {
          reconcileDetailCount += 1;
          if (reconcileDetailCount === 1) return jsonResponse(200, noticeDetail(ID1, { title: 'Stale off-page' }));
          if (reconcileDetailCount === 2) return jsonResponse(503, {});
          return jsonResponse(200, noticeDetail(ID1, { read: true }));
        }
        return jsonResponse(404, {});
      },
    });
    await flush();
    recEnv.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' });
    await flush();
    assert.strictEqual(recEnv.Notification.created.length, 1);
    recEnv.appEvents.emit('notifications', { tract: 'notifications', event: 'changed' }); // reset -> off-page detail hits 503
    await flush();
    assert.strictEqual(recEnv.Notification.created[0].closed, false, 'banner still open after 503 off-page check');
    recEnv.window.dispatchEvent('online');
    await flush();
    assert.strictEqual(recEnv.Notification.created[0].closed, true, 'online recovery retried off-page close check and closed banner');
  });

  runner.finish();
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
