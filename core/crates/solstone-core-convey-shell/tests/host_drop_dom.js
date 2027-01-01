// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

'use strict';

const assert = require('node:assert');
const path = require('node:path');
const {
  flush,
  makeLocks,
  makeAppEvents,
  jsonResponse,
  createWindow,
  createRunner,
} = require('./notice_dom_harness');

const staticDir = path.resolve(__dirname, '../assets/static');
const hostJsPath = path.join(staticDir, 'journal-web-host.js');
const lockJsPath = path.join(staticDir, 'dashboard-lock.js');
const appJsPath = path.join(staticDir, 'app.js');

function bootProtectedOnly(opts = {}) {
  const winListeners = new Map();
  const nodes = new Map();
  let fakeNow = opts.now ?? 1_000_000;
  const FakeDate = class extends Date {
    constructor(...args) { super(...(args.length ? args : [fakeNow])); }
    static now() { return fakeNow; }
  };
  const makeEl = (id) => {
    const attrs = new Map();
    const el = {
      id,
      hidden: false,
      disabled: false,
      value: '',
      textContent: '',
      dataset: {},
      style: { setProperty() {} },
      elements: [],
      open: false,
      childNodes: [],
      isConnected: true,
      setAttribute(k, v) { attrs.set(k, String(v)); },
      getAttribute(k) { return attrs.has(k) ? attrs.get(k) : null; },
      hasAttribute(k) { return attrs.has(k); },
      removeAttribute(k) { attrs.delete(k); },
      toggleAttribute(k, on) { if (on) attrs.set(k, ''); else attrs.delete(k); },
      contains(n) { return n === this; },
      replaceChildren() {},
      appendChild(n) { return n; },
      append() {},
      remove() {},
      close() { this.open = false; },
      showModal() { this.open = true; },
      addEventListener() {},
      removeEventListener() {},
      querySelector() { return null; },
      querySelectorAll() { return []; },
      focus() {},
    };
    nodes.set(id, el);
    return el;
  };
  const rootEl = makeEl('root');
  if (opts.initiallyCovered !== false) rootEl.setAttribute('data-dashboard-covered', '');
  const screen = makeEl('dashboard-lock-screen');
  for (const suffix of ['pin', 'form', 'error', 'prompt', 'switched', 'heading', 'words', 'import', 'offline', 'retry', 'mark', 'now']) {
    makeEl(`dashboard-lock-${suffix}`);
  }
  const doc = {
    documentElement: rootEl,
    body: makeEl('body'),
    hidden: false,
    visibilityState: 'visible',
    title: 'solstone',
    activeElement: null,
    getElementById(id) {
      if (!nodes.has(id) && typeof id === 'string' && id.startsWith('dashboard-lock-')) {
        return makeEl(id);
      }
      return nodes.get(id) || null;
    },
    querySelector() { return null; },
    querySelectorAll() { return []; },
    addEventListener() {},
    removeEventListener() {},
    createElement(tag) { return makeEl(`el-${tag}-${nodes.size}`); },
  };
  const policyPayload = opts.policy || { enabled: true, journal_id: 'j1', revision: 'r1', timeout_seconds: 300 };
  const stored = new Map(Object.entries(opts.storage || {}));
  const env = createWindow({
    fetch: async () => jsonResponse(200, policyPayload),
    locks: makeLocks(),
    pathname: '/app/home/',
    extra: {
      document: doc,
      Date: FakeDate,
      localStorage: {
        getItem: (k) => (stored.has(k) ? stored.get(k) : null),
        setItem: (k, v) => { stored.set(k, String(v)); },
        removeItem: (k) => { stored.delete(k); },
      },
      sessionStorage: {
        getItem: (k) => (stored.has(k) ? stored.get(k) : null),
        setItem: (k, v) => { stored.set(k, String(v)); },
        removeItem: (k) => { stored.delete(k); },
      },
      setTimeout: (fn, ms, ...args) => {
        if (opts.freezeTimers) return 0;
        const h = setTimeout(fn, ms, ...args);
        if (h && typeof h.unref === 'function') h.unref();
        return h;
      },
      clearTimeout,
      setInterval: (fn, ms) => {
        if (opts.freezeTimers) return 0;
        const h = setInterval(fn, ms);
        if (h && typeof h.unref === 'function') h.unref();
        return h;
      },
      clearInterval,
      addEventListener(type, fn) {
        if (!winListeners.has(type)) winListeners.set(type, []);
        winListeners.get(type).push(fn);
      },
      removeEventListener(type, fn) {
        const list = winListeners.get(type);
        if (!list) return;
        const idx = list.indexOf(fn);
        if (idx >= 0) list.splice(idx, 1);
      },
      dispatchEvent(ev) {
        const event = typeof ev === 'string' ? { type: ev } : ev;
        for (const fn of (winListeners.get(event.type) || []).slice()) {
          fn(event);
          if (event._stoppedImmediate) break;
        }
        return true;
      },
    },
  });
  env.runFile(hostJsPath);
  env.runFile(lockJsPath);
  return {
    env,
    screen,
    rootEl,
    advance(ms) { fakeNow += ms; },
  };
}

function bootShell(opts = {}) {
  const sent = [];
  const routed = [];
  const host = opts.host === null ? null : {
    version: 2,
    types: ['import.pick'],
    async send(msg) {
      sent.push(msg);
      if (opts.onSend) return opts.onSend(msg);
      return { type: 'import.reply', id: msg.id, outcome: 'queued', items: [] };
    },
    ...(opts.host || {}),
  };

  const env = createWindow({
    fetch: async () => jsonResponse(404, {}),
    locks: makeLocks(),
    pathname: opts.pathname || '/app/home/',
    extra: {
      ConveyIcons: { svg: (name) => `<svg data-icon="${name}"></svg>` },
      appEvents: makeAppEvents({ initialConnected: true }),
      setTimeout: (fn, ms, ...args) => {
        const handle = setTimeout(fn, ms, ...args);
        if (handle && typeof handle.unref === 'function') handle.unref();
        return handle;
      },
      clearTimeout,
      setInterval: (fn, ms) => {
        const handle = setInterval(fn, ms);
        if (handle && typeof handle.unref === 'function') handle.unref();
        return handle;
      },
      clearInterval,
      solRouter: {
        navigate(target) {
          routed.push(target);
          return true;
        },
      },
      solDashboardLock: opts.solDashboardLock || { covered: false },
      ...(host ? { solstoneJournalHost: host } : {}),
      ...(opts.extra || {}),
    },
  });

  // Wire a minimal #notification-center so AppServices.notifications renders cards cleanly.
  const center = env.document.createElement('div');
  center.setAttribute('id', 'notification-center');
  center.className = 'notification-center';
  env.document.body.appendChild(center);

  // notice_dom_harness exposes getElementById only on elements in document; make sure
  // dynamic elements added in tests (like #handoffStatus or [data-modal-kind="add"])
  // are visible via getElementById / querySelector.
  if (opts.coveredAttr) {
    env.document.documentElement.setAttribute('data-dashboard-covered', '1');
  }

  // Honor stopImmediatePropagation() on window listeners just like a real browser EventTarget.
  const winListeners = new Map();
  env.window.addEventListener = (type, fn) => {
    if (!winListeners.has(type)) winListeners.set(type, []);
    winListeners.get(type).push(fn);
  };
  env.window.removeEventListener = (type, fn) => {
    const list = winListeners.get(type);
    if (!list) return;
    const idx = list.indexOf(fn);
    if (idx >= 0) list.splice(idx, 1);
  };
  env.window.dispatchEvent = (ev) => {
    const event = typeof ev === 'string' ? { type: ev } : ev;
    for (const fn of (winListeners.get(event.type) || []).slice()) {
      fn(event);
      if (event._stoppedImmediate) break;
    }
    return true;
  };

  env.runFile(hostJsPath);
  env.runFile(appJsPath);

  function dispatchDrop(token) {
    let prevented = false;
    let stopped = false;
    const event = {
      type: env.window.solstoneImportContract.drop,
      detail: token === undefined ? {} : { token },
      get defaultPrevented() { return prevented; },
      get _stoppedImmediate() { return stopped; },
      preventDefault() { prevented = true; },
      stopImmediatePropagation() { stopped = true; },
    };
    env.window.dispatchEvent(event);
    return { prevented, stopped };
  }

  function dispatchStatus(detail) {
    env.window.dispatchEvent({
      type: env.window.solstoneImportContract.event,
      detail,
    });
  }

  function stack() {
    return env.window.AppServices.notifications._stack.slice();
  }

  return { ...env, sent, routed, center, dispatchDrop, dispatchStatus, stack };
}

async function main() {
  const runner = createRunner('DOM CASES');

  await runner.test('single file dropped on a non-import view tracks waiting, uploading, and delivered with navigation', async () => {
    const env = bootShell({
      onSend: (msg) => ({
        type: 'import.reply',
        id: msg.id,
        outcome: 'queued',
        items: [{ item: 'item-1', name: 'trip.pdf' }],
      }),
    });

    const { prevented } = env.dispatchDrop('tok-1');
    assert.strictEqual(prevented, true, 'shell must prevent native microtask fallback');
    await flush();

    assert.strictEqual(env.sent.length, 1);
    assert.strictEqual(env.sent[0].type, 'import.pick');
    assert.strictEqual(env.sent[0].area, 'quick');
    assert.strictEqual(env.sent[0].multiple, true);
    assert.strictEqual(env.sent[0].drop, 'tok-1');

    let cards = env.stack();
    assert.strictEqual(cards.length, 1);
    assert.strictEqual(cards[0].key, 'host-drop-item:item-1');
    assert.strictEqual(cards[0].action, '/app/import/');
    assert.strictEqual(cards[0].autoDismiss, null);
    assert.strictEqual(cards[0].whole, true);
    assert.ok(cards[0].title.includes('trip.pdf'));

    env.dispatchStatus({ item: 'item-1', state: 'uploading', device_noun: 'ipad' });
    cards = env.stack();
    assert.strictEqual(cards.length, 1);
    assert.strictEqual(cards[0].icon, 'refresh-cw');
    assert.strictEqual(cards[0].autoDismiss, null);

    env.dispatchStatus({ item: 'item-1', state: 'delivered', import_id: '20261231_140500' });
    cards = env.stack();
    assert.strictEqual(cards.length, 1);
    assert.strictEqual(cards[0].icon, 'circle-check');
    assert.strictEqual(cards[0].action, '/app/import/20261231_140500');
    assert.ok(cards[0].autoDismiss > 0, 'delivered receipt may auto-dismiss');
    assert.strictEqual(cards[0].buttons.length, 1);
    cards[0].buttons[0].onClick();
    assert.deepStrictEqual(env.routed, ['/app/import/20261231_140500']);
  });

  await runner.test('item requiring review stays persistent and routes to the import preview', async () => {
    const env = bootShell({
      onSend: (msg) => ({
        type: 'import.reply',
        id: msg.id,
        outcome: 'queued',
        items: [{ item: 'item-review', name: 'export.zip' }],
      }),
    });

    env.dispatchDrop('tok-review');
    await flush();

    env.dispatchStatus({
      item: 'item-review',
      state: 'attention',
      review_required: true,
      import_id: '20261231_150000',
    });

    const cards = env.stack();
    assert.strictEqual(cards.length, 1);
    assert.strictEqual(cards[0].autoDismiss, null, 'review notice must not auto-dismiss');
    assert.strictEqual(cards[0].action, '/app/import/20261231_150000');
    assert.ok(cards[0].message.includes('export.zip'));
    cards[0].buttons[0].onClick();
    assert.deepStrictEqual(env.routed, ['/app/import/20261231_150000']);
  });

  await runner.test('item failing during transfer stays persistent with reason and recovery hint', async () => {
    const env = bootShell({
      onSend: (msg) => ({
        type: 'import.reply',
        id: msg.id,
        outcome: 'queued',
        items: [{ item: 'item-fail', name: 'video.mov' }],
      }),
    });

    env.dispatchDrop('tok-fail');
    await flush();

    env.dispatchStatus({
      item: 'item-fail',
      state: 'attention',
      reason: 'disk full',
      retryable: false,
    });

    const cards = env.stack();
    assert.strictEqual(cards.length, 1);
    assert.strictEqual(cards[0].icon, 'triangle-alert');
    assert.strictEqual(cards[0].autoDismiss, null);
    assert.ok(cards[0].title.includes('video.mov'));
    assert.ok(cards[0].message.includes('disk full'));
  });

  await runner.test('refused single file shows file name and reason without a duplicate generic card', async () => {
    const env = bootShell({
      onSend: (msg) => ({
        type: 'import.reply',
        id: msg.id,
        outcome: 'refused',
        items: [],
        refused: [{ name: 'huge.mov', reason: 'over 4 GiB' }],
      }),
    });

    env.dispatchDrop('tok-big');
    await flush();

    const cards = env.stack();
    assert.strictEqual(cards.length, 1, 'must not duplicate a generic refusal card when refused[] already names the file');
    assert.strictEqual(cards[0].icon, 'triangle-alert');
    assert.strictEqual(cards[0].autoDismiss, null);
    assert.strictEqual(cards[0].whole, true);
    assert.strictEqual(cards[0].title, 'huge.mov');
    assert.strictEqual(cards[0].message, 'over 4 GiB');
  });

  await runner.test('multi-file drop groups accepted items into one batch card and refused items into one bounded card on top', async () => {
    const refused = Array.from({ length: 8 }, (_, idx) => ({
      name: `extra-${idx + 1}.txt`,
      reason: 'limit reached',
    }));
    const env = bootShell({
      onSend: (msg) => ({
        type: 'import.reply',
        id: msg.id,
        outcome: 'queued',
        items: [
          { item: 'b-1', name: 'one.txt' },
          { item: 'b-2', name: 'two.txt' },
          { item: 'b-3', name: 'three.txt' },
        ],
        refused,
      }),
    });

    env.dispatchDrop('tok-batch');
    await flush();

    let cards = env.stack();
    assert.strictEqual(cards.length, 2, 'one batch card for accepted items plus one bounded card for refused items');
    const batchCard = cards.find((c) => c.key && c.key.startsWith('host-drop-batch:'));
    const refusedCard = cards.find((c) => !c.key);
    assert.ok(batchCard, 'batch card present');
    assert.ok(refusedCard, 'refused card present');
    assert.ok(refusedCard.at > batchCard.at, 'refusal card must be newer so small viewports surface it first');
    assert.strictEqual(refusedCard.autoDismiss, null);
    assert.strictEqual(refusedCard.whole, true);
    assert.ok(refusedCard.message.includes('extra-1.txt'));
    assert.ok(refusedCard.message.includes('extra-6.txt'));
    assert.ok(!refusedCard.message.includes('extra-7.txt'), 'bounded at 6 lines plus overflow count');
    assert.ok(refusedCard.message.includes('2'), 'overflow count included');

    // One item in the batch fails while the others deliver: failure gets its own persistent card,
    // and the batch completes cleanly for the delivered items.
    env.dispatchStatus({ item: 'b-1', state: 'delivered', import_id: '20261231_160000' });
    env.dispatchStatus({ item: 'b-2', state: 'attention', reason: 'unreadable', retryable: true });
    env.dispatchStatus({ item: 'b-3', state: 'delivered', import_id: '20261231_160001' });

    cards = env.stack();
    const failCard = cards.find((c) => c.key === 'host-drop-item:b-2');
    assert.ok(failCard, 'failed batch item gets its own persistent card');
    assert.strictEqual(failCard.autoDismiss, null);
    const doneBatch = cards.find((c) => c.key && c.key.startsWith('host-drop-batch:'));
    assert.ok(doneBatch, 'delivered items finish the batch card');
    assert.strictEqual(doneBatch.icon, 'circle-check');
    assert.ok(doneBatch.autoDismiss > 0);
  });

  await runner.test('busy reply and rejected send both show a persistent alert card', async () => {
    const busyEnv = bootShell({
      onSend: (msg) => ({ type: 'import.reply', id: msg.id, outcome: 'busy' }),
    });
    busyEnv.dispatchDrop('tok-busy');
    await flush();
    assert.strictEqual(busyEnv.stack().length, 1);
    assert.strictEqual(busyEnv.stack()[0].icon, 'triangle-alert');
    assert.strictEqual(busyEnv.stack()[0].autoDismiss, null);

    const errEnv = bootShell({
      onSend: () => Promise.reject(new Error('host unavailable')),
    });
    errEnv.dispatchDrop('tok-err');
    await flush();
    assert.strictEqual(errEnv.stack().length, 1);
    assert.strictEqual(errEnv.stack()[0].autoDismiss, null);
    assert.ok(errEnv.stack()[0].message.includes('host unavailable'));
  });

  await runner.test('yields to import view and add-tile modal, and blocks behind Dashboard Lock', async () => {
    // 1. Import view active (#handoffStatus present): do not preventDefault or send.
    const importEnv = bootShell();
    const tray = importEnv.document.createElement('section');
    tray.setAttribute('id', 'handoffStatus');
    importEnv.document.body.appendChild(tray);
    const rImport = importEnv.dispatchDrop('tok-import');
    await flush();
    assert.strictEqual(rImport.prevented, false);
    assert.strictEqual(importEnv.sent.length, 0);

    // 2. Add-tile modal open ([data-modal-kind="add"] present): do not preventDefault or send.
    const tileEnv = bootShell();
    const modal = tileEnv.document.createElement('div');
    modal.setAttribute('data-modal-kind', 'add');
    tileEnv.document.body.appendChild(modal);
    const rTile = tileEnv.dispatchDrop('tok-tile');
    await flush();
    assert.strictEqual(rTile.prevented, false);
    assert.strictEqual(tileEnv.sent.length, 0);

    // 3. Dashboard Lock active: MUST preventDefault AND stopImmediatePropagation so
    // neither native fallback nor later workspace listeners (import / tiles) can run.
    const lockEnv = bootShell({ coveredAttr: true, solDashboardLock: { covered: true } });
    let siblingRan = 0;
    lockEnv.window.addEventListener(lockEnv.window.solstoneImportContract.drop, () => { siblingRan += 1; });
    const rLock = lockEnv.dispatchDrop('tok-locked');
    await flush();
    assert.strictEqual(rLock.prevented, true, 'must cancel drop behind Dashboard Lock');
    assert.strictEqual(rLock.stopped, true, 'must stop immediate propagation behind Dashboard Lock');
    assert.strictEqual(siblingRan, 0, 'later workspace drop listeners must not run while locked');
    assert.strictEqual(lockEnv.sent.length, 0, 'must not call host.send behind Dashboard Lock');
    assert.strictEqual(lockEnv.stack().length, 0);
  });

  await runner.test('cold protected boot (dashboard-lock.js without app.js) cancels host drops before PIN unlock', async () => {
    const { env, rootEl } = bootProtectedOnly();
    let prevented = false;
    let stopped = false;
    let fallbackRan = 0;
    env.window.addEventListener(env.window.solstoneImportContract.drop, () => { fallbackRan += 1; });
    env.window.dispatchEvent({
      type: env.window.solstoneImportContract.drop,
      detail: { token: 'tok-cold-locked' },
      get defaultPrevented() { return prevented; },
      get _stoppedImmediate() { return stopped; },
      preventDefault() { prevented = true; },
      stopImmediatePropagation() { stopped = true; },
    });
    assert.strictEqual(prevented, true, 'dashboard-lock.js must preventDefault on cold protected boot');
    assert.strictEqual(stopped, true, 'dashboard-lock.js must stopImmediatePropagation while covered');
    assert.strictEqual(fallbackRan, 0, 'later drop listeners must not run while covered');

    // Positive twin: once uncovered, dashboard-lock.js lets host drops proceed.
    rootEl.removeAttribute('data-dashboard-covered');
    prevented = false;
    stopped = false;
    env.window.dispatchEvent({
      type: env.window.solstoneImportContract.drop,
      detail: { token: 'tok-cold-unlocked' },
      get defaultPrevented() { return prevented; },
      get _stoppedImmediate() { return stopped; },
      preventDefault() { prevented = true; },
      stopImmediatePropagation() { stopped = true; },
    });
    assert.strictEqual(prevented, false);
    assert.strictEqual(stopped, false);
    assert.strictEqual(fallbackRan, 1);
  });

  await runner.test('cleared review card inside an active multi-file batch is dismissed and never orphans', async () => {
    const env = bootShell({
      onSend: (msg) => ({
        type: 'import.reply',
        id: msg.id,
        outcome: 'queued',
        items: [
          { item: 'r-1', name: 'export.zip' },
          { item: 'r-2', name: 'clip.mov' },
        ],
      }),
    });

    env.dispatchDrop('tok-review-batch');
    await flush();

    // Item 1 needs review while item 2 is still uploading -> opens dedicated review card.
    env.dispatchStatus({ item: 'r-1', state: 'attention', review_required: true, import_id: '20261231_170000' });
    env.dispatchStatus({ item: 'r-2', state: 'uploading' });
    assert.ok(env.stack().some((c) => c.key === 'host-drop-item:r-1'), 'review card opens for item needing review');

    // Item 1 is confirmed and delivered while item 2 is still uploading -> review card MUST dismiss.
    env.dispatchStatus({ item: 'r-1', state: 'delivered', import_id: '20261231_170000' });
    assert.strictEqual(
      env.stack().some((c) => c.key === 'host-drop-item:r-1'),
      false,
      'cleared review card must be dismissed when item leaves attention'
    );

    // Item 2 delivers -> only the delivered batch receipt remains.
    env.dispatchStatus({ item: 'r-2', state: 'delivered', import_id: '20261231_170001' });
    const cards = env.stack();
    assert.strictEqual(cards.length, 1);
    assert.ok(cards[0].key.startsWith('host-drop-batch:'));
    assert.strictEqual(cards[0].icon, 'circle-check');
  });

  await runner.test('ignores untracked status events and dismisses in-flight cards once import view mounts or item goes gone', async () => {
    const env = bootShell({
      onSend: (msg) => ({
        type: 'import.reply',
        id: msg.id,
        outcome: 'queued',
        items: [{ item: 'owned-1', name: 'notes.md' }],
      }),
    });

    // Status for an untracked item (e.g. picked from /app/import/) creates no card.
    env.dispatchStatus({ item: 'other-99', state: 'uploading', name: 'elsewhere.pdf' });
    assert.strictEqual(env.stack().length, 0);

    env.dispatchDrop('tok-owned');
    await flush();
    assert.strictEqual(env.stack().length, 1);

    // Navigating to /app/import/ mounts #handoffStatus; next status dismisses shell card.
    const tray = env.document.createElement('section');
    tray.setAttribute('id', 'handoffStatus');
    env.document.body.appendChild(tray);
    env.dispatchStatus({ item: 'owned-1', state: 'uploading' });
    assert.strictEqual(env.stack().length, 0, 'in-flight shell card dismisses once import view takes over');

    // Separate drop ending in gone also cleans up its card.
    env.document.body.removeChild(tray);
    const env2 = bootShell({
      onSend: (msg) => ({
        type: 'import.reply',
        id: msg.id,
        outcome: 'queued',
        items: [{ item: 'gone-1', name: 'temp.txt' }],
      }),
    });
    env2.dispatchDrop('tok-gone');
    await flush();
    assert.strictEqual(env2.stack().length, 1);
    env2.dispatchStatus({ item: 'gone-1', state: 'gone' });
    assert.strictEqual(env2.stack().length, 0);
  });

  await runner.test('expired PIN grant before timer firing re-covers dashboard and cancels host drop', async () => {
    const start = 1_000_000;
    const { env, rootEl, advance } = bootProtectedOnly({
      now: start,
      initiallyCovered: false,
      freezeTimers: true,
      policy: { enabled: true, journal_id: 'j1', revision: 'r1', timeout_seconds: 60 },
      storage: {
        'solstone:dashboard-grant:j1': JSON.stringify({
          revision: 'r1',
          activity: start,
          leaving: null,
        }),
      },
    });
    await flush();
    assert.strictEqual(rootEl.hasAttribute('data-dashboard-covered'), false, 'valid grant starts unlocked');

    advance(65_000);
    assert.strictEqual(rootEl.hasAttribute('data-dashboard-covered'), false, 'still visually uncovered before assess()');

    let prevented = false;
    let stopped = false;
    let fallbackRan = 0;
    env.window.addEventListener(env.window.solstoneImportContract.drop, () => { fallbackRan += 1; });
    env.window.dispatchEvent({
      type: env.window.solstoneImportContract.drop,
      detail: { token: 'tok-expired-grant' },
      get defaultPrevented() { return prevented; },
      get _stoppedImmediate() { return stopped; },
      preventDefault() { prevented = true; },
      stopImmediatePropagation() { stopped = true; },
    });
    assert.strictEqual(rootEl.hasAttribute('data-dashboard-covered'), true, 'drop must trigger assess() and re-cover expired lock');
    assert.strictEqual(prevented, true, 'drop after lock expiry must be cancelled');
    assert.strictEqual(stopped, true, 'drop after lock expiry must stop immediate propagation');
    assert.strictEqual(fallbackRan, 0, 'later listeners must not run after expired lock re-covers');
  });

  await runner.test('hidden #importListView on /app/import/<id> does not suppress shell drops or hide sibling failures', async () => {
    const env = bootShell({
      pathname: '/app/import/20261231_180000',
      onSend: (msg) => ({
        type: 'import.reply',
        id: msg.id,
        outcome: 'queued',
        items: [{ item: 'detail-1', name: 'attached.pdf' }],
      }),
    });

    const listView = env.document.createElement('div');
    listView.setAttribute('id', 'importListView');
    listView.style.display = 'none';
    const tray = env.document.createElement('section');
    tray.setAttribute('id', 'handoffStatus');
    listView.appendChild(tray);
    env.document.body.appendChild(listView);

    let siblingDropCalls = 0;
    env.window.addEventListener(env.window.solstoneImportContract.drop, () => { siblingDropCalls += 1; });

    const res = env.dispatchDrop('tok-detail');
    await flush();
    assert.strictEqual(res.prevented, true, 'shell owns drop when #importListView is hidden');
    assert.strictEqual(res.stopped, true, 'shell stops propagation so hidden import view cannot double-send token');
    assert.strictEqual(siblingDropCalls, 0);
    assert.strictEqual(env.sent.length, 1);
    assert.strictEqual(env.stack().length, 1, 'shell shows card when #handoffStatus is hidden');

    env.dispatchStatus({ item: 'detail-1', state: 'attention', reason: 'corrupt archive', retryable: false });
    assert.strictEqual(env.stack().length, 1, 'failure card stays visible instead of being swallowed by hidden tray');
    assert.ok(env.stack()[0].message.includes('corrupt archive'));
  });

  await runner.test('host without array types fails closed and ignores host drops', async () => {
    const env = bootShell({ host: { version: 2, types: undefined } });
    const res = env.dispatchDrop('tok-no-types');
    await flush();
    assert.strictEqual(res.prevented, false);
    assert.strictEqual(env.sent.length, 0);
    assert.strictEqual(env.stack().length, 0);
  });

  runner.finish();
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
