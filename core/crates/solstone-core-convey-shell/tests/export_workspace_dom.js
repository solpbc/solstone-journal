// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

const hostJs = fs.readFileSync(path.join(__dirname, '../assets/static/journal-web-host.js'), 'utf8');
const exportJs = fs.readFileSync(path.join(__dirname, '../assets/export/export.js'), 'utf8');

function matches(node, sel) {
  if (sel.startsWith('#')) return node.attrs.id === sel.slice(1);
  if (sel.startsWith('.')) return node.className.split(/\s+/).includes(sel.slice(1));
  if (sel.startsWith('[')) {
    const eq = sel.match(/^\[([^\]]+)="([^"]*)"\]$/);
    if (eq) return node.attrs[eq[1]] === eq[2];
    const has = sel.match(/^\[([^\]]+)\]$/);
    return Boolean(has && Object.prototype.hasOwnProperty.call(node.attrs, has[1]));
  }
  return node.tagName === sel.toUpperCase();
}

function walk(node, out) {
  node.children.forEach((child) => {
    out.push(child);
    walk(child, out);
  });
  return out;
}

function makeNode(tag) {
  const node = {
    tagName: String(tag).toUpperCase(),
    className: '',
    children: [],
    attrs: {},
    listeners: {},
    style: {},
    text: '',
    parent: null,
    checked: false,
    value: '',
  };
  Object.defineProperty(node, 'textContent', {
    get() {
      return node.text + node.children.map((c) => c.textContent).join('');
    },
    set(v) {
      node.text = v == null ? '' : String(v);
      node.children.forEach((c) => { c.parent = null; });
      node.children = [];
    },
  });
  node.setAttribute = (k, v) => { node.attrs[k] = String(v); };
  node.removeAttribute = (k) => { delete node.attrs[k]; };
  node.getAttribute = (k) => (Object.prototype.hasOwnProperty.call(node.attrs, k) ? node.attrs[k] : null);
  node.hasAttribute = (k) => Object.prototype.hasOwnProperty.call(node.attrs, k);
  node.appendChild = (child) => {
    if (child.parent) child.parent.children = child.parent.children.filter((c) => c !== child);
    child.parent = node;
    node.children.push(child);
    return child;
  };
  node.addEventListener = (type, fn) => { (node.listeners[type] = node.listeners[type] || []).push(fn); };
  node.fire = (type, ev) => (node.listeners[type] || []).forEach((fn) => fn(ev || { preventDefault() {} }));
  node.click = () => node.fire('click');
  node.focus = () => {};
  node.querySelectorAll = (sel) => walk(node, []).filter((c) => matches(c, sel));
  node.querySelector = (sel) => node.querySelectorAll(sel)[0] || null;
  return node;
}

function createHarness(opts) {
  const root = opts.root || makeNode('main');
  root.setAttribute('id', 'export-root');
  const winListeners = {};
  const timers = [];
  // The shell's own short waits pass at once; its limits only when asked for.
  const limits = [];
  const soon = (fn, ms) => {
    if (ms <= (opts.hurry || 5000)) return setImmediate(fn);
    if (ms > 31000) limits.push(fn);
    return null;
  };
  const notices = [];
  const link = { lost: false, listeners: [] };
  const heard = {};
  const doc = {
    activeElement: null,
    hidden: false,
    addEventListener(type, fn) { (heard[type] = heard[type] || []).push(fn); },
    createElement: (tag) => makeNode(tag),
    getElementById: (id) => (id === 'export-root' ? root : null),
  };
  const clipboardWrites = [];
  let registeredView = null;
  const sandbox = journalContext({
    document: doc,
    navigator: {
      clipboard: {
        writeText(text) {
          clipboardWrites.push(text);
          return Promise.resolve();
        },
      },
    },
    setTimeout: soon,
    clearTimeout: (id) => clearImmediate(id),
    fetch: (url, init) => opts.fetch(url, init),
    location: { pathname: '/app/export/', href: 'http://localhost/app/export/', origin: 'http://localhost' },
    sessionStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    URL, URLSearchParams, AbortController, AbortSignal, DOMException, Headers, Response, performance,
    crypto: require('node:crypto').webcrypto,
    appEvents: { linkLost: () => link.lost, onLink(fn) { link.listeners.push(fn); return () => {}; }, verify: async () => true },
    SolQuestion: { asked: 0, yes: null, async ask() { this.asked += 1; return this.yes; } },
    SurfaceState: { error: () => '<p class="surface-error"></p>' },
    AppServices: { notifications: { show: (notice) => { notices.push(notice.title); return 1; } } },
    logError(error) { throw error; },
    addEventListener(type, fn) {
      (winListeners[type] = winListeners[type] || []).push(fn);
    },
    removeEventListener(type, fn) {
      winListeners[type] = (winListeners[type] || []).filter((f) => f !== fn);
    },
    SolViews: {
      register(name, view) {
        if (name === 'export') registeredView = view;
      },
    },
  });
  sandbox.window = sandbox;
  sandbox.top = sandbox;
  if (opts.clock) {
    for (const name of ['journal_clock.js', 'date_format.js']) {
      vm.runInContext(fs.readFileSync(path.join(__dirname, '../assets/static', name), 'utf8'), sandbox, { filename: name });
    }
    sandbox.JournalClock.seed({ tz: opts.clock.tz, label: 'Journal' });
    sandbox.JournalClock.setNow(() => Date.parse(opts.clock.now));
  }
  for (const name of ['api.js', 'store.js', 'continuity.js', 'writes.js']) {
    vm.runInContext(fs.readFileSync(path.join(__dirname, '../assets/static', name), 'utf8'), sandbox, { filename: name });
  }
  vm.runInContext(hostJs, sandbox, { filename: 'journal-web-host.js' });
  const shellHears = { ...winListeners };
  if (opts.olderPairedHost) {
    sandbox.solstoneJournalHost = { version: 2, types: ['import.pick'], send() {} };
  }
  if (opts.nativeHost) {
    sandbox.solstoneJournalHost = opts.nativeHost;
  }
  vm.runInContext(exportJs, sandbox, { filename: 'export.js' });
  assert.ok(registeredView, 'export view registered');

  const disposers = [];
  const { solContinuity } = sandbox;
  const reads = sandbox.SolStore.scope(sandbox.SolStore.createAbort().signal);
  const fire = (type, listeners = winListeners) => (listeners[type] || []).forEach((fn) => fn({ type }));
  let readyState = null;
  const ctx = {
    view: 'export',
    disposed: false,
    read: reads.read,
    setTimeout: soon,
    clearTimeout: (id) => clearImmediate(id),
    visibleInterval(fn, ms) {
      const timer = { id: timers.length + 1, fn, ms, cleared: false };
      timers.push(timer);
      const stopReturn = solContinuity.onReturn(fn);
      const stop = () => { timer.cleared = true; stopReturn(); };
      disposers.push(stop);
      return stop;
    },
    onReturn(fn) {
      const stop = solContinuity.onReturn(fn);
      disposers.push(stop);
      return stop;
    },
    now: () => opts.nowMs || Date.parse('2026-11-26T17:15:00Z'),
    ready(kind) { readyState = kind; },
    on(target, type, fn) {
      target.addEventListener(type, fn);
      disposers.push(() => target.removeEventListener(type, fn));
    },
    onDispose(fn) { disposers.push(fn); },
    place: opts.place ?? null,
    keep(hooks) { ctx.kept = hooks; },
  };
  registeredView.mount(ctx);

  return {
    root,
    sandbox,
    kept: () => JSON.parse(JSON.stringify(ctx.kept.save())),
    view: registeredView,
    clipboardWrites,
    timers,
    link,
    notices,
    // A minute later on the page's clock.
    async passLimit() {
      vm.runInContext('{ const at = Date.now() + 61000; Date.now = () => at; }', sandbox);
      limits.splice(0).forEach((fn) => fn());
      await flush();
    },
    poll: () => timers.find((timer) => !timer.cleared),
    // The link goes and comes back.
    comeBack() {
      for (const lost of [true, false]) {
        link.lost = lost;
        link.listeners.forEach((fn) => fn(lost));
      }
    },
    // As the shell does it. "lock now" is told twice. When the PIN's time runs
    // out the page hears only that a PIN is needed; its own scripts rest anyway.
    async lock() {
      sandbox.solDashboardLock = { covered: true };
      fire('sol-dashboard-pin-needed');
      fire('sol-dashboard-lock-engaged', pinRanOut ? shellHears : winListeners);
      sandbox.SolWrites.lock();
      await flush();
    },
    async unlock() {
      sandbox.solDashboardLock.covered = false;
      fire('sol-dashboard-unlocked');
      await flush();
    },
    // Another tab, and back.
    async away() {
      for (const hidden of [true, false]) {
        doc.hidden = hidden;
        heard.visibilitychange.forEach((fn) => fn());
        await flush();
      }
    },
    getReady: () => readyState,
    emitNative(detail) {
      const evName = sandbox.solstoneExportContract.event;
      (winListeners[evName] || []).forEach((fn) => fn({ detail }));
    },
    dispose() {
      ctx.disposed = true;
      disposers.forEach((fn) => fn());
      sandbox.beginViewGeneration();
    },
  };
}

async function flush() {
  for (let i = 0; i < 60; i += 1) await new Promise((resolve) => setImmediate(resolve));
}

function jsonResp(status, body) {
  return Promise.resolve(new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } }));
}
// The status arrives and the body behind it doesn't.
const cutResp = () => Promise.resolve(new Response(new ReadableStream({ start(c) { c.error(new TypeError('network error')); } }), { status: 200 }));
const noAnswer = () => Promise.reject(new TypeError('Failed to fetch'));

function sampleEstimate(overrides) {
  return Object.assign({
    status: 'ready',
    is_estimate: true,
    measured_at: '2026-11-26T17:15:00Z',
    days_counted: 642,
    progress: { segments_scanned: 10, segments_total: 10, full_bytes_so_far: 298400000000, light_bytes_so_far: 18600000000 },
    breakdown: {
      full_bytes: 298400000000,
      full_files: 108400,
      light_bytes: 18600000000,
      light_files: 6259,
      processed_media_omitted: { bytes: 279800000000, files: 4812 },
      unprocessed_or_failed_media: { bytes: 1400000000, files: 19 },
      kept_non_media: { bytes: 17200000000, files: 6240 },
      already_offloaded: { days: 0, files: 0, bytes: 0, degraded: false },
      measurement_degraded: false,
    },
    journal_disk_free_bytes: 412000000000,
    journal_disk_total_bytes: 1000000000000,
    full_required_bytes: 313320000000,
    light_required_bytes: 19673741824,
    full_fits: true,
    light_fits: true,
    backup: { state: 'healthy' },
    journal_host_os: 'macos',
    cli_command_full: 'solstone journal archive export --out /Volumes/MyDrive/solstone-journal.zip',
  }, overrides || {});
}

// Which message each element shows, whatever its words are.
function trackMessages(h) {
  const catalog = h.sandbox.JournalI18n;
  const shown = new Map();
  h.sandbox.JournalI18n = Object.assign({}, catalog, {
    render(id, args) {
      const text = catalog.render(id, args);
      shown.set(text, Object.assign({ id: id.replace('journal.window.export.', '') }, Object.fromEntries(args || [])));
      return text;
    },
  });
  return (node) => (node ? shown.get(node.textContent) : undefined);
}

let passed = 0;

let pinRanOut = false;
// Once for "lock now", and once for a PIN whose time ran out.
async function runLocked(name, fn) {
  for (pinRanOut of [false, true]) await run(pinRanOut ? `${name} (the PIN's time ran out)` : name, fn);
  pinRanOut = false;
}

async function run(name, fn) {
  try {
    await fn();
    passed += 1;
  } catch (error) {
    error.message = `${name}: ${error.message}`;
    throw error;
  }
}

(async () => {
  // 1. Measuring -> ready -> mode switch + 4-population breakdown
  await run('measuring and mode switch', async () => {
    let est = sampleEstimate({
      status: 'measuring',
      breakdown: null,
      progress: { segments_scanned: 5, segments_total: 10, full_bytes_so_far: 142800000000, light_bytes_so_far: 9100000000 },
    });
    const h = createHarness({
      fetch: (url) => url.includes('/estimate') ? jsonResp(200, est) : jsonResp(200, { status: 'idle', other_requester_busy: false, active_job: null, ready: null }),
    });
    const messageIn = trackMessages(h);
    await flush();
    assert.strictEqual(h.getReady(), 'content');
    // A first count has no size to give: not the part it has reached, and no
    // space to set aside for it.
    assert.strictEqual(messageIn(h.root.querySelector('.export-fresh-row')).id, 'measuring.initial');
    for (const size of h.root.querySelectorAll('.export-choice-right')) {
      assert.strictEqual(messageIn(size).id, 'breakdown.counting');
    }
    assert.ok(!/142\.8|9\.1/.test(h.root.textContent), 'a part of the count is never shown');
    assert.strictEqual(h.root.querySelector('.export-hint'), null);
    assert.ok(!h.root.querySelector('#exportPrepareBtn').hasAttribute('disabled'));

    est = sampleEstimate();
    h.timers[0].fn();
    await flush();
    assert.ok(!h.root.querySelector('#exportPrepareBtn').hasAttribute('disabled'));
    assert.ok(h.root.querySelector('#exportPrepareBtn').textContent.includes('prepare full copy'));

    const lightRadio = h.root.querySelector('[value="without_processed_media"]');
    lightRadio.checked = true;
    lightRadio.fire('change');
    assert.ok(h.root.querySelector('#exportPrepareBtn').textContent.includes('prepare copy without processed media'));
    assert.ok(h.root.querySelector('[data-export-fold="breakdown"]').hasAttribute('open'));
    h.dispose();
  });

  await run('the last finished size stays, with its date, while a new count runs', async () => {
    const savedAt = '2026-11-23T20:05:00Z';
    const saved = { measured_at: savedAt, days_counted: 1, breakdown: Object.assign({}, sampleEstimate().breakdown, { full_bytes: 291000000000, full_files: 7 }) };
    const counting = { status: 'measuring', journal_disk_free_bytes: 1000 };
    // What the journal sends after a restart, and what it sends when it counts again.
    for (const estimate of [
      sampleEstimate(Object.assign({}, counting, { measured_at: null, breakdown: null, full_fits: null, light_fits: null, saved_size: saved })),
      sampleEstimate(Object.assign({}, counting, saved, { full_fits: false, light_fits: false })),
    ]) {
      let est = estimate;
      const h = createHarness({
        fetch: (url) => url.includes('/estimate') ? jsonResp(200, est) : jsonResp(200, { status: 'idle', other_requester_busy: false, active_job: null, ready: null }),
        clock: { tz: 'America/Denver', now: '2026-11-26T17:15:00Z' },
      });
      const messageIn = trackMessages(h);
      const fresh = () => messageIn(h.root.querySelector('.export-fresh-row').children[0]);
      const day = (iso) => h.sandbox.JournalFormat.timestamp(new Date(iso));
      const fullSize = () => h.root.querySelector('[data-export-mode="full"]').querySelector('.export-choice-right').children[0].textContent;
      await flush();
      assert.strictEqual(fresh().id, 'sized.counting.again');
      assert.strictEqual(fresh().measured_at, day(savedAt));
      assert.ok(fresh().days.startsWith('1 ') && fresh().files.startsWith('7 '), 'what that count covered');
      const lastSize = fullSize();
      assert.ok(lastSize.includes('291'), lastSize);
      const hint = messageIn(h.root.querySelector('.export-hint'));
      assert.strictEqual(hint.id, 'browser.hint');
      assert.strictEqual(hint.size, lastSize);
      // An old size gives no verdict on space, and holds nothing back.
      assert.strictEqual(h.root.querySelector('[data-export-space]'), null);
      assert.ok(!h.root.querySelector('#exportPrepareBtn').hasAttribute('disabled'));

      est = sampleEstimate();
      h.timers[0].fn();
      await flush();
      assert.strictEqual(fresh().id, 'sized.on.date');
      assert.strictEqual(fresh().measured_at, day('2026-11-26T17:15:00Z'));
      assert.notStrictEqual(fullSize(), lastSize);

      const finished = fullSize();
      est = sampleEstimate({ status: 'measuring' });
      h.root.querySelector('#exportRecheckBtn').click();
      assert.strictEqual(fresh().id, 'sized.counting.again', 'asked again, it is no longer current');
      assert.strictEqual(fullSize(), finished);
      h.dispose();
    }
  });

  // 2. What Export says of the offloaded days, before and after the copy is made
  await run('offload disclosures', async () => {
    const off = { days: 42, files: 100, bytes: 118400000000, degraded: false };
    for (const [backupState, form] of [
      ['healthy', 'healthy'],
      ['not_configured', 'unconfirmed'],
      ['paused', 'paused'],
      ['unreachable', 'unreachable'],
      ['unconfirmed', 'unconfirmed'],
      // One this page doesn't know, and a copy made before it was sent.
      ['something_new', null],
      [undefined, null],
    ]) {
      const est = sampleEstimate({
        backup: { state: backupState, elsewhere: ['20261103'], unknown: ['20261105', '20261106', '20261107', '20261108'] },
        breakdown: Object.assign({}, sampleEstimate().breakdown, { already_offloaded: off }),
      });
      const ready = { export_id: 'exp_off', mode: 'full', filename: 'x.zip', size_bytes: 1000, sha256: 'ab', etag: '"ab"',
        created_at: '2026-11-26T17:14:00Z', contents_changed_since: false, days_count: 1, files_count: 1,
        backup: est.backup, offloaded_days: off.days, offloaded_bytes: off.bytes, backup_state: backupState,
        download_path: '/d', legacy_download_path: '/l' };
      for (const status of ['idle', 'ready']) {
        const h = createHarness({
          fetch: (url) => url.includes('/estimate') ? jsonResp(200, est)
            : jsonResp(200, { status, other_requester_busy: false, active_job: null, ready: status === 'ready' ? ready : null }),
        });
        const messageIn = trackMessages(h);
        await flush();
        const said = h.root.querySelectorAll('p').map(messageIn).filter((message) => message?.id.startsWith('offload.'));
        assert.deepStrictEqual(said.map((message) => message.id), form ? [`offload.${form}.body`] : [], `${backupState}, ${status}`);
        if (form) {
          const storage = h.root.querySelectorAll('p').map(messageIn)
            .filter(m => m?.id.startsWith('journal.window.backup.offload.storage.'));
          assert.deepStrictEqual(storage.map(m => m.id), [
            'journal.window.backup.offload.storage.elsewhere',
            'journal.window.backup.offload.storage.unknown.days',
          ]);
          assert.strictEqual(storage[0].dates, '2026-11-03');
          assert.strictEqual(storage[1].days, '4');
        }
        if (status === 'idle') {
          assert.strictEqual(Boolean(h.root.querySelector(`[data-export-notice="offload-${form}"]`)), Boolean(form), backupState);
        }
        h.dispose();
      }
    }
    const h = createHarness({
      fetch: (url) => url.includes('/estimate')
        ? jsonResp(200, sampleEstimate({ breakdown: Object.assign({}, sampleEstimate().breakdown, { already_offloaded: { days: 0, files: 0, bytes: 0, degraded: true } }) }))
        : jsonResp(200, { status: 'idle', other_requester_busy: false, active_job: null, ready: null }),
    });
    await flush();
    assert.ok(h.root.querySelector('[data-export-notice="offload-degraded"]'));
    h.dispose();
  });

  // 3. Disk space preflight: tight (macOS admin terminal vs Linux terminal) & switch-to-light + both-tight
  await run('disk space preflight', async () => {
    const tightMac = sampleEstimate({ journal_disk_free_bytes: 84200000000, full_fits: false, light_fits: true, journal_host_os: 'macos' });
    const h = createHarness({
      fetch: (url) => url.includes('/estimate') ? jsonResp(200, tightMac) : jsonResp(200, { status: 'idle', other_requester_busy: false, active_job: null, ready: null }),
    });
    await flush();
    assert.ok(h.root.querySelector('[data-export-space="full-tight"]'));
    assert.ok(h.root.textContent.includes('admin terminal'));
    assert.ok(h.root.querySelector('#exportPrepareBtn').hasAttribute('disabled'));
    h.root.querySelector('#exportSwitchLightBtn').click();
    assert.ok(!h.root.querySelector('#exportPrepareBtn').hasAttribute('disabled'));
    h.dispose();

    const bothLinux = sampleEstimate({ journal_disk_free_bytes: 6100000000, full_fits: false, light_fits: false, journal_host_os: 'linux' });
    const h2 = createHarness({
      fetch: (url) => url.includes('/estimate') ? jsonResp(200, bothLinux) : jsonResp(200, { status: 'idle', other_requester_busy: false, active_job: null, ready: null }),
    });
    await flush();
    assert.ok(h2.root.querySelector('[data-export-space="both-tight"]'));
    assert.ok(h2.root.textContent.includes("terminal on your journal's computer"));
    assert.ok(h2.root.querySelector('#exportPrepareBtn').hasAttribute('disabled'));
    h2.dispose();
  });

  // A copy from an earlier day says which day, on the journal's own clock: it
  // was still the 26th in Denver when this one was made, whatever the browser's zone.
  await run('ready copy says its day once that day is past', async () => {
    const lede = async (nowIso) => {
      const ready = { export_id: 'exp_day', mode: 'full', filename: 'x.zip', size_bytes: 1000, sha256: 'ab', etag: '"ab"',
        created_at: '2026-11-27T03:14:00Z', contents_changed_since: false, days_count: 1, files_count: 1, download_path: '/d', legacy_download_path: '/l' };
      const h = createHarness({
        fetch: (url) => url.includes('/estimate') ? jsonResp(200, sampleEstimate())
          : jsonResp(200, { status: 'ready', other_requester_busy: false, active_job: null, ready }),
        clock: { tz: 'America/Denver', now: nowIso },
      });
      await flush();
      const text = h.root.querySelectorAll('.export-lede').map((node) => node.textContent).find((line) => line.includes(' · '));
      h.dispose();
      return text;
    };
    const sameDay = await lede('2026-11-27T05:00:00Z');
    assert.ok(/8:14/.test(sameDay) && !/26/.test(sameDay), sameDay);
    const nextDay = await lede('2026-11-27T20:00:00Z');
    assert.ok(/8:14/.test(nextDay) && /\b26\b/.test(nextDay), nextDay);
  });

  // 4. Prepare -> cancel + ready card in browser + inline discard + 409 conflict
  await run('ready browser download and discard', async () => {
    let state = {
      status: 'ready',
      other_requester_busy: false,
      active_job: null,
      ready: {
        export_id: 'exp_abc',
        mode: 'full',
        filename: 'solstone-journal-2026-11-26.zip',
        size_bytes: 296100000000,
        sha256: 'deadbeef'.repeat(8),
        etag: '"' + 'deadbeef'.repeat(8) + '"',
        created_at: '2026-11-26T17:14:00Z',
        contents_changed_since: true,
        days_count: 642,
        files_count: 108400,
        download_path: '/app/export/api/ready/exp_abc/download',
        legacy_download_path: '/app/import/api/journal-archive/export?id=exp_abc',
      },
    };
    let deleteStatus = 409;
    const h = createHarness({
      fetch: (url, init) => {
        if (init && init.method === 'DELETE') {
          if (deleteStatus === 200) state = { status: 'idle', other_requester_busy: false, active_job: null, ready: null };
          return jsonResp(deleteStatus, deleteStatus === 409 ? { code: 'active_download_in_progress' } : {});
        }
        return url.includes('/estimate') ? jsonResp(200, sampleEstimate()) : jsonResp(200, state);
      },
    });
    await flush();
    assert.ok(h.root.querySelector('[data-export-changed="1"]'));
    const dl = h.root.querySelector('#exportPrimaryDownloadLink');
    assert.strictEqual(dl.getAttribute('href'), '/app/export/api/ready/exp_abc/download');
    let kept = 0;
    dl.fire('click', { preventDefault() { kept += 1; } });
    await flush();
    assert.strictEqual(kept, 1, 'the journal is asked first, then the browser follows the link');
    assert.ok(h.root.querySelector('[data-export-browser-started="1"]'));
    assert.ok(h.root.textContent.includes('download started'));

    h.root.querySelector('#exportCopyShaBtn').click();
    assert.strictEqual(h.clipboardWrites[0], 'deadbeef'.repeat(8));

    h.root.querySelector('#exportDiscardOpenBtn').click();
    assert.ok(h.root.querySelector('#exportDiscardConfirm'));
    h.root.querySelector('#exportDiscardConfirmBtn').click();
    await flush();
    assert.ok(h.root.textContent.includes('download is currently in progress'));

    deleteStatus = 200;
    h.root.querySelector('#exportDiscardOpenBtn').click();
    h.root.querySelector('#exportDiscardConfirmBtn').click();
    await flush();
    await flush();
    assert.ok(h.root.querySelector('[data-export-discarded="1"]'));
    h.dispose();
  });

  // 5. Older paired host uses legacy ?id= download path
  await run('older paired host fallback', async () => {
    const state = {
      status: 'ready',
      other_requester_busy: false,
      active_job: null,
      ready: {
        export_id: 'exp_old',
        mode: 'full',
        filename: 'solstone-journal-2026-11-26.zip',
        size_bytes: 1024,
        sha256: 'a'.repeat(64),
        etag: '"' + 'a'.repeat(64) + '"',
        created_at: '2026-11-26T17:14:00Z',
        download_path: '/app/export/api/ready/exp_old/download',
        legacy_download_path: '/app/import/api/journal-archive/export?id=exp_old',
      },
    };
    const h = createHarness({
      olderPairedHost: true,
      fetch: (url) => url.includes('/estimate') ? jsonResp(200, sampleEstimate()) : jsonResp(200, state),
    });
    await flush();
    const dl = h.root.querySelector('#exportPrimaryDownloadLink');
    assert.strictEqual(dl.getAttribute('href'), '/app/import/api/journal-archive/export?id=exp_old');
    dl.fire('click', { preventDefault() { assert.fail('an older app follows only the press itself'); } });
    h.dispose();
  });

  // 6. Native v2 host lifecycle: device space preflight, start, transferring, paused(relay), saved + reveal, handed_off, native errors
  await run('native v2 host lifecycle', async () => {
    const sent = [];
    const nativeHost = {
      version: 2,
      types: ['export.start', 'export.status', 'export.pause', 'export.resume', 'export.cancel', 'export.reveal', 'export.device_space'],
      send(msg) {
        sent.push(msg);
        if (msg.type === 'export.device_space') {
          return { free_bytes: 48200000000, platform: 'ios' };
        }
        return { phase: 'idle' };
      },
    };
    const readyObj = {
      export_id: 'exp_nat',
      mode: 'full',
      filename: 'solstone-journal-2026-11-26.zip',
      size_bytes: 296100000000,
      sha256: 'b'.repeat(64),
      etag: '"' + 'b'.repeat(64) + '"',
      created_at: '2026-11-26T17:14:00Z',
      download_path: '/app/export/api/ready/exp_nat/download',
      legacy_download_path: '/app/import/api/journal-archive/export?id=exp_nat',
    };
    let state = { status: 'idle', other_requester_busy: false, active_job: null, ready: null };
    const h = createHarness({
      nativeHost,
      fetch: (url) => url.includes('/estimate') ? jsonResp(200, sampleEstimate()) : jsonResp(200, state),
    });
    await flush();
    assert.ok(h.root.querySelector('[data-export-device-space="tight"]'), 'mobile space warning rendered');

    state = { status: 'ready', other_requester_busy: false, active_job: null, ready: readyObj };
    const h2 = createHarness({
      nativeHost,
      fetch: (url) => url.includes('/estimate') ? jsonResp(200, sampleEstimate()) : jsonResp(200, state),
    });
    await flush();
    const saveBtn = h2.root.querySelector('#exportPrimarySaveBtn');
    assert.ok(saveBtn && saveBtn.textContent.includes('save copy…'));
    saveBtn.click();
    const startMsg = sent.find((m) => m.type === 'export.start');
    assert.ok(startMsg && startMsg.export_id === 'exp_nat' && startMsg.sha256 === 'b'.repeat(64));

    h2.emitNative({
      phase: 'transferring',
      export_id: 'exp_nat',
      platform: 'macos',
      bytes_written: 142800000000,
      total_bytes: 296100000000,
      rate_bytes_per_sec: 38400000,
      transport: 'local',
      destination_display: '/Volumes/Backup/solstone-journal-2026-11-26.zip',
    });
    assert.ok(h2.root.textContent.includes('saving to this mac'));
    assert.ok(h2.root.textContent.includes('over local network'));

    h2.emitNative({
      phase: 'paused',
      export_id: 'exp_nat',
      platform: 'macos',
      bytes_written: 142800000000,
      total_bytes: 296100000000,
      pause_reason: 'relay_switched',
    });
    assert.ok(h2.root.textContent.includes('transfer paused'));
    assert.ok(h2.root.textContent.includes('switched to relay'));

    h2.emitNative({
      phase: 'saved',
      export_id: 'exp_nat',
      platform: 'macos',
      bytes_written: 296100000000,
      total_bytes: 296100000000,
      destination_display: '/Volumes/Backup/solstone-journal-2026-11-26.zip',
      can_reveal: true,
    });
    assert.ok(h2.root.querySelector('[data-export-native-state="saved"]'));
    assert.ok(h2.root.textContent.includes('show in Finder'));
    assert.ok(h2.root.querySelector('[data-export-cleanup-prompt="1"]'));

    h2.emitNative({
      phase: 'handed_off',
      export_id: 'exp_nat',
      platform: 'ios_host',
    });
    assert.ok(h2.root.querySelector('[data-export-native-state="handed_off"]'));
    assert.ok(h2.root.textContent.includes('copy handed to Files'));

    h2.emitNative({
      phase: 'handed_off',
      export_id: 'exp_nat',
      platform: 'android',
      destination_display: 'solstone-journal-2026-11-26.zip',
    });
    assert.ok(h2.root.querySelector('[data-export-native-state="handed_off"]'));
    assert.ok(h2.root.textContent.includes('copy handed to the location you chose'));
    assert.ok(h2.root.textContent.includes('check that location to confirm it finished saving'));
    assert.ok(h2.root.textContent.includes('solstone-journal-2026-11-26.zip'));
    assert.ok(!h2.root.textContent.includes('Files app'), 'Android handoff must not tell owner to check Files app');

    h2.emitNative({
      phase: 'error',
      export_id: 'exp_nat',
      platform: 'macos',
      error_code: 'checksum_mismatch',
    });
    assert.ok(h2.root.querySelector('[data-export-error="checksum_mismatch"]'));
    h.dispose();
    h2.dispose();
  });

  // 7. Stale saved / handed_off receipt for copy A must not hide ready copy B or target B on discard
  await run('stale native receipt does not hide newer ready copy or discard wrong export', async () => {
    const deleteCalls = [];
    const nativeHost = {
      version: 2,
      types: ['export.start', 'export.status', 'export.pause', 'export.resume', 'export.cancel', 'export.reveal', 'export.device_space'],
      send() {
        return { phase: 'idle' };
      },
    };
    const readyA = {
      export_id: 'exp_copy_a',
      mode: 'full',
      filename: 'solstone-journal-a.zip',
      size_bytes: 1024,
      sha256: 'a'.repeat(64),
      etag: '"' + 'a'.repeat(64) + '"',
      created_at: '2026-11-26T17:10:00Z',
      download_path: '/app/export/api/ready/exp_copy_a/download',
      legacy_download_path: '/app/import/api/journal-archive/export?id=exp_copy_a',
    };
    const readyB = {
      export_id: 'exp_copy_b',
      mode: 'full',
      filename: 'solstone-journal-b.zip',
      size_bytes: 2048,
      sha256: 'b'.repeat(64),
      etag: '"' + 'b'.repeat(64) + '"',
      created_at: '2026-11-26T17:14:00Z',
      download_path: '/app/export/api/ready/exp_copy_b/download',
      legacy_download_path: '/app/import/api/journal-archive/export?id=exp_copy_b',
    };
    let state = { status: 'ready', other_requester_busy: false, active_job: null, ready: readyB };
    const h = createHarness({
      nativeHost,
      fetch: (url, init) => {
        if (init && init.method === 'DELETE') {
          deleteCalls.push(url);
          return jsonResp(200, {});
        }
        return url.includes('/estimate') ? jsonResp(200, sampleEstimate()) : jsonResp(200, state);
      },
    });
    await flush();

    // Stale 'saved' receipt for copy A while copy B is ready -> must show ready card for B, not A's saved screen.
    h.emitNative({
      phase: 'saved',
      export_id: 'exp_copy_a',
      platform: 'macos',
      bytes_written: 1024,
      total_bytes: 1024,
      destination_display: '/tmp/solstone-journal-a.zip',
      can_reveal: true,
    });
    assert.ok(!h.root.querySelector('[data-export-native-state="saved"]'), 'stale saved A must not hide ready B');
    assert.ok(!h.root.querySelector('[data-export-cleanup-prompt="1"]'), 'stale saved A must not offer cleanup targeting B');
    const saveBtn = h.root.querySelector('#exportPrimarySaveBtn');
    assert.ok(saveBtn, 'ready copy B remains saveable');

    // Stale 'handed_off' receipt for copy A while copy B is ready -> same invariant.
    h.emitNative({
      phase: 'handed_off',
      export_id: 'exp_copy_a',
      platform: 'android',
      destination_display: 'solstone-journal-a.zip',
    });
    assert.ok(!h.root.querySelector('[data-export-native-state="handed_off"]'), 'stale handed_off A must not hide ready B');
    assert.ok(h.root.querySelector('#exportPrimarySaveBtn'), 'ready copy B remains saveable after stale handed_off A');

    // Matching saved receipt for copy A when A is ready, then server rotates to B before user clicks Discard ->
    // clicking the bound discard button from A's screen must NOT send DELETE targeting B.
    state = { status: 'ready', other_requester_busy: false, active_job: null, ready: readyA };
    const h2 = createHarness({
      nativeHost,
      fetch: (url, init) => {
        if (init && init.method === 'DELETE') {
          deleteCalls.push(url);
          return jsonResp(200, {});
        }
        return url.includes('/estimate') ? jsonResp(200, sampleEstimate()) : jsonResp(200, state);
      },
    });
    await flush();
    h2.emitNative({
      phase: 'saved',
      export_id: 'exp_copy_a',
      platform: 'macos',
      bytes_written: 1024,
      total_bytes: 1024,
      destination_display: '/tmp/solstone-journal-a.zip',
      can_reveal: true,
    });
    const staleDiscardBtn = h2.root.querySelector('[data-export-focus="cleanup-discard"]');
    assert.ok(staleDiscardBtn, 'matching saved A offers cleanup discard');
    // Poll rotates ready from A to B while user still holds reference to A's button.
    state = { status: 'ready', other_requester_busy: false, active_job: null, ready: readyB };
    const pollTimer = h2.timers.find((t) => !t.cleared);
    assert.ok(pollTimer, 'ready poll timer scheduled');
    pollTimer.fn();
    await flush();
    await flush();
    // Clicking stale button from A's render must refuse because current ready is now B.
    staleDiscardBtn.click();
    await flush();
    assert.strictEqual(deleteCalls.length, 0, 'bound discard button for A must never DELETE copy B');
    h.dispose();
    h2.dispose();
  });

  // 8. Server terminal errors: source_changed, expired, erased_invalidated
  await run('server error cards', async () => {
    for (const [status, code, snippet] of [
      ['failed', 'source_changed', 'your journal changed while packing'],
      ['expired', 'export_expired', 'prepared copy expired'],
      ['erased_invalidated', 'export_invalidated_by_erasure', 'trash erasure'],
    ]) {
      const state = { status, other_requester_busy: false, active_job: { error_code: code }, ready: null };
      const h = createHarness({
        fetch: (url) => url.includes('/estimate') ? jsonResp(200, sampleEstimate()) : jsonResp(200, state),
      });
      await flush();
      assert.ok(h.root.querySelector(`[data-export-error="${code}"]`), code);
      assert.ok(h.root.textContent.includes(snippet), h.root.textContent);
      h.dispose();
    }
  });

  // 9. Distinct staging volume labels free space as temporary space, not journal drive
  await run('staging volume label reflects staging_volume_same_as_journal', async () => {
    const idle = { status: 'idle', other_requester_busy: false, active_job: null, ready: null };
    const distinctEst = sampleEstimate({
      staging_volume_same_as_journal: false,
      journal_disk_free_bytes: 268431360,
      journal_disk_total_bytes: 268435456,
    });
    const hDistinct = createHarness({
      fetch: (url) => url.includes('/estimate') ? jsonResp(200, distinctEst) : jsonResp(200, idle),
    });
    await flush();
    assert.ok(
      hDistinct.root.textContent.includes("journal's temporary drive:"),
      `expected temporary drive label when distinct volume; got: ${hDistinct.root.textContent}`
    );
    assert.ok(
      !hDistinct.root.textContent.includes('journal drive:'),
      'must not claim distinct staging volume free space is on journal drive'
    );
    hDistinct.dispose();

    const sameEst = sampleEstimate({ staging_volume_same_as_journal: true });
    const hSame = createHarness({
      fetch: (url) => url.includes('/estimate') ? jsonResp(200, sameEst) : jsonResp(200, idle),
    });
    await flush();
    assert.ok(
      hSame.root.textContent.includes('journal drive:'),
      `expected journal drive label when same volume; got: ${hSame.root.textContent}`
    );
    assert.ok(
      !hSame.root.textContent.includes("journal's temporary drive:"),
      'same-volume staging must label journal drive, not temporary drive'
    );
    hSame.dispose();
  });

  // 10. export_copy_unconfirmed distinguishes unconfirmed validator from checksum failure,
  //     refreshes current copy without retrying stale metadata, and allows a fresh save.
  await run('export_copy_unconfirmed refreshes current copy without retrying stale metadata', async () => {
    const sent = [];
    const nativeHost = {
      version: 2,
      types: ['export.start', 'export.status', 'export.pause', 'export.resume', 'export.cancel', 'export.reveal', 'export.device_space'],
      send(msg) {
        sent.push(msg);
        return { phase: 'idle' };
      },
    };
    const staleReady = {
      export_id: 'exp_stale_1',
      mode: 'full',
      filename: 'solstone-journal-old.zip',
      size_bytes: 16777216,
      sha256: '1'.repeat(64),
      etag: '"' + '1'.repeat(64) + '"',
      created_at: '2026-11-26T17:10:00Z',
      download_path: '/app/export/api/ready/exp_stale_1/download',
      legacy_download_path: '/app/import/api/journal-archive/export?id=exp_stale_1',
    };
    const freshReady = {
      export_id: 'exp_fresh_2',
      mode: 'full',
      filename: 'solstone-journal-new.zip',
      size_bytes: 16780000,
      sha256: '2'.repeat(64),
      etag: '"' + '2'.repeat(64) + '"',
      created_at: '2026-11-26T17:20:00Z',
      download_path: '/app/export/api/ready/exp_fresh_2/download',
      legacy_download_path: '/app/import/api/journal-archive/export?id=exp_fresh_2',
    };

    let stateFetches = 0;
    let currentState = { status: 'ready', other_requester_busy: false, active_job: null, ready: staleReady };
    const h = createHarness({
      nativeHost,
      fetch: (url) => {
        if (url.includes('/estimate')) return jsonResp(200, sampleEstimate());
        stateFetches += 1;
        return jsonResp(200, currentState);
      },
    });
    await flush();

    // Emit export_copy_unconfirmed from native host for staleReady.
    h.emitNative({
      phase: 'error',
      export_id: 'exp_stale_1',
      platform: 'macos',
      error_code: 'export_copy_unconfirmed',
    });

    const errBand = h.root.querySelector('[data-export-error="export_copy_unconfirmed"]');
    assert.ok(errBand, 'export_copy_unconfirmed error card rendered');
    assert.ok(errBand.textContent.includes("couldn't confirm this prepared copy"), errBand.textContent);
    assert.ok(!errBand.textContent.includes('failed verification'), 'must not use checksum mismatch copy');
    assert.ok(!errBand.textContent.includes('24 hours'), 'must not use expiry copy');
    assert.ok(!errBand.textContent.includes('packing'), 'must not use source_changed packing copy');

    // Stale Save Copy button must be disabled and must not send export.start with stale metadata.
    const staleSaveBtn = h.root.querySelector('#exportPrimarySaveBtn');
    assert.ok(staleSaveBtn && staleSaveBtn.hasAttribute('disabled'), 'save button disabled while copy is unconfirmed');
    staleSaveBtn.click();
    assert.strictEqual(sent.filter((m) => m.type === 'export.start').length, 0, 'disabled save must not retry stale metadata');

    // Server now serves freshReady; clicking check current copy refreshes state without auto-retrying stale metadata.
    currentState = { status: 'ready', other_requester_busy: false, active_job: null, ready: freshReady };
    const beforeRefreshFetches = stateFetches;
    const refreshBtn = h.root.querySelector('#exportRefreshCopyBtn');
    assert.ok(refreshBtn && refreshBtn.textContent.includes('check current copy'), 'recovery action offers check current copy');
    refreshBtn.click();
    await flush();
    await flush();

    assert.strictEqual(stateFetches, beforeRefreshFetches + 1, 'recovery action refreshed /api/state');
    assert.strictEqual(sent.filter((m) => m.type === 'export.start').length, 0, 'refresh must not auto-start with stale metadata');
    assert.ok(!h.root.querySelector('[data-export-error="export_copy_unconfirmed"]'), 'unconfirmed error cleared after refresh');

    // Fresh Save Copy button is now enabled and sends freshReady metadata.
    const freshSaveBtn = h.root.querySelector('#exportPrimarySaveBtn');
    assert.ok(freshSaveBtn && !freshSaveBtn.hasAttribute('disabled'), 'fresh save button enabled after refresh');
    freshSaveBtn.click();
    const starts = sent.filter((m) => m.type === 'export.start');
    assert.strictEqual(starts.length, 1);
    assert.strictEqual(starts[0].export_id, 'exp_fresh_2');
    assert.strictEqual(starts[0].etag, freshReady.etag);
    assert.strictEqual(starts[0].sha256, freshReady.sha256);

    // Also confirm when refresh finds the copy gone (idle), workspace returns cleanly to choose & size.
    h.emitNative({
      phase: 'error',
      export_id: 'exp_fresh_2',
      platform: 'ios',
      error_code: 'export_copy_unconfirmed',
    });
    currentState = { status: 'idle', other_requester_busy: false, active_job: null, ready: null };
    h.root.querySelector('#exportRefreshCopyBtn').click();
    await flush();
    await flush();
    assert.ok(!h.root.querySelector('[data-export-error="export_copy_unconfirmed"]'));
    assert.ok(h.root.querySelector('#exportPrepareBtn'), 'returns to prepare view when current copy is gone');
    h.dispose();
  });

  // 11. Explicit current-copy check stays authoritative over late ordinary polls,
  //     and an unsuccessful check remains retryable without older polls clearing the warning.
  await run('explicit current-copy check supersedes late polls and failed checks stay retryable', async () => {
    const sent = [];
    const nativeHost = {
      version: 2,
      types: ['export.start', 'export.status', 'export.pause', 'export.resume', 'export.cancel', 'export.reveal', 'export.device_space'],
      send(msg) {
        sent.push(msg);
        return { phase: 'idle' };
      },
    };
    const copyA = {
      export_id: 'exp_copy_a',
      mode: 'full',
      filename: 'solstone-journal-a.zip',
      size_bytes: 16777216,
      sha256: 'a'.repeat(64),
      etag: '"' + 'a'.repeat(64) + '"',
      created_at: '2026-11-26T17:10:00Z',
      download_path: '/app/export/api/ready/exp_copy_a/download',
      legacy_download_path: '/app/import/api/journal-archive/export?id=exp_copy_a',
    };
    const copyB = {
      export_id: 'exp_copy_b',
      mode: 'full',
      filename: 'solstone-journal-b.zip',
      size_bytes: 16781312,
      sha256: 'b'.repeat(64),
      etag: '"' + 'b'.repeat(64) + '"',
      created_at: '2026-11-26T17:12:00Z',
      download_path: '/app/export/api/ready/exp_copy_b/download',
      legacy_download_path: '/app/import/api/journal-archive/export?id=exp_copy_b',
    };
    const copyC = {
      export_id: 'exp_copy_c',
      mode: 'full',
      filename: 'solstone-journal-c.zip',
      size_bytes: 16785408,
      sha256: 'c'.repeat(64),
      etag: '"' + 'c'.repeat(64) + '"',
      created_at: '2026-11-26T17:14:00Z',
      download_path: '/app/export/api/ready/exp_copy_c/download',
      legacy_download_path: '/app/import/api/journal-archive/export?id=exp_copy_c',
    };

    const stateResponders = [
      () => jsonResp(200, { status: 'ready', other_requester_busy: false, active_job: null, ready: copyA }),
    ];
    let heldPollResolve = null;
    const h = createHarness({
      nativeHost,
      fetch: (url) => {
        if (url.includes('/estimate')) return jsonResp(200, sampleEstimate());
        const next = stateResponders.shift();
        assert.ok(next, `unexpected /state fetch for ${url}`);
        return next();
      },
    });
    await flush();
    await flush();

    // Emit export_copy_unconfirmed for copy A.
    h.emitNative({
      phase: 'error',
      export_id: 'exp_copy_a',
      platform: 'macos',
      error_code: 'export_copy_unconfirmed',
    });
    assert.ok(h.root.querySelector('[data-export-error="export_copy_unconfirmed"]'));
    assert.ok(h.root.querySelector('#exportPrimarySaveBtn').hasAttribute('disabled'));

    // Queue a held ordinary 15s poll for stale A, then click explicit check which returns B first.
    stateResponders.push(
      () => new Promise((resolve) => {
        heldPollResolve = () => resolve(jsonResp(200, { status: 'ready', other_requester_busy: false, active_job: null, ready: copyA }));
      }),
      () => jsonResp(200, { status: 'ready', other_requester_busy: false, active_job: null, ready: copyB }),
    );

    const activeReadyTimer = [...h.timers].reverse().find((t) => !t.cleared && t.ms === 15000);
    assert.ok(activeReadyTimer, 'ready state scheduled a 15s poll timer');
    activeReadyTimer.fn();
    assert.ok(heldPollResolve, 'ordinary poll request is in-flight for A');

    // Owner clicks check current copy -> resolves with B first.
    h.root.querySelector('#exportRefreshCopyBtn').click();
    await flush();
    await flush();
    assert.ok(!h.root.querySelector('[data-export-error="export_copy_unconfirmed"]'), 'warning cleared after authoritative B');

    // Now deliver the older in-flight poll response for stale A!
    heldPollResolve();
    heldPollResolve = null;
    await flush();
    await flush();

    // Clicking Save must send ONLY copy B's metadata (never stale A).
    const saveB = h.root.querySelector('#exportPrimarySaveBtn');
    assert.ok(saveB && !saveB.hasAttribute('disabled'), 'Save enabled for B after late stale A poll');
    saveB.click();
    const startsAfterB = sent.filter((m) => m.type === 'export.start');
    assert.strictEqual(startsAfterB.length, 1);
    assert.strictEqual(startsAfterB[0].export_id, copyB.export_id);
    assert.strictEqual(startsAfterB[0].sha256, copyB.sha256);
    assert.strictEqual(startsAfterB[0].etag, copyB.etag);
    assert.strictEqual(startsAfterB[0].download_path, copyB.download_path);

    // Part 2: unsuccessful check (HTTP 503) stays retryable AND supersedes any older in-flight poll
    // so an older poll cannot sneak in and clear the warning.
    h.emitNative({
      phase: 'error',
      export_id: 'exp_copy_b',
      platform: 'ios',
      error_code: 'export_copy_unconfirmed',
    });
    let heldOlderForC = null;
    stateResponders.push(
      () => new Promise((resolve) => {
        heldOlderForC = () => resolve(jsonResp(200, { status: 'ready', other_requester_busy: false, active_job: null, ready: copyA }));
      }),
      // A read asks again before it gives up.
      ...Array.from({ length: 3 }, () => () => jsonResp(503, { code: 'unavailable' })),
      () => jsonResp(200, { status: 'ready', other_requester_busy: false, active_job: null, ready: copyC }),
    );
    const secondTimer = [...h.timers].reverse().find((t) => !t.cleared && t.ms === 15000);
    assert.ok(secondTimer, 'second ready poll timer scheduled');
    secondTimer.fn();
    assert.ok(heldOlderForC, 'older poll in-flight before failed check');

    // Authoritative check returns 503.
    h.root.querySelector('#exportRefreshCopyBtn').click();
    await flush();
    await flush();
    assert.ok(h.root.querySelector('[data-export-error="export_copy_unconfirmed"]'), 'warning remains after 503');
    assert.ok(h.root.querySelector('#exportPrimarySaveBtn').hasAttribute('disabled'), 'Save stays disabled after 503');
    const retryBtn = h.root.querySelector('#exportRefreshCopyBtn');
    assert.ok(retryBtn && !retryBtn.hasAttribute('disabled'), 'check current copy stays retryable after 503');

    // Deliver the older pre-check poll response (copy A): must be ignored, must NOT clear warning!
    heldOlderForC();
    await flush();
    await flush();
    assert.ok(h.root.querySelector('[data-export-error="export_copy_unconfirmed"]'), 'superseded poll must not clear warning');
    assert.ok(h.root.querySelector('#exportPrimarySaveBtn').hasAttribute('disabled'), 'Save still disabled after superseded poll');

    // Retry succeeds with copy C; Save sends ONLY copy C.
    h.root.querySelector('#exportRefreshCopyBtn').click();
    await flush();
    await flush();
    assert.ok(!h.root.querySelector('[data-export-error="export_copy_unconfirmed"]'), 'warning cleared after retry succeeds');
    const saveC = h.root.querySelector('#exportPrimarySaveBtn');
    assert.ok(saveC && !saveC.hasAttribute('disabled'));
    saveC.click();
    const startsAfterC = sent.filter((m) => m.type === 'export.start');
    assert.strictEqual(startsAfterC.length, 2);
    assert.strictEqual(startsAfterC[1].export_id, copyC.export_id);
    assert.strictEqual(startsAfterC[1].sha256, copyC.sha256);
    assert.strictEqual(startsAfterC[1].etag, copyC.etag);
    assert.strictEqual(startsAfterC[1].download_path, copyC.download_path);
    h.dispose();
  });

  // ---- changes whose reply is lost

  const idle = { status: 'idle', other_requester_busy: false, active_job: null, ready: null };
  const copyOf = (mode, id) => ({
    export_id: id, mode, filename: `${id}.zip`, size_bytes: 1000, sha256: 'ab', etag: '"ab"',
    created_at: '2026-11-26T17:14:00Z', days_count: 1, files_count: 1, download_path: `/d/${id}`, legacy_download_path: `/l/${id}`,
  });
  const readyState = (mode, id) => ({ ...idle, status: 'ready', ready: copyOf(mode, id) });
  const preparing = (mode, id) => ({ ...idle, status: 'preparing', active_job: { job_id: id, mode, phase: 'scanning' } });

  // A journal that keeps one copy, as the real one does: a start in another
  // mode deletes the copy that is ready.
  function exportJournal(state = idle) {
    const j = { state, estimate: sampleEstimate(), mode: 'ok', sent: [], commits: 0, deleted: [], reads: 0, dead: false };
    j.fetch = (url, init) => {
      const path = new URL(url, 'http://localhost').pathname;
      const method = init?.method || 'GET';
      if (method === 'GET') {
        j.reads += 1;
        if (j.dead) return noAnswer();
        return jsonResp(200, path.endsWith('/estimate') ? j.estimate : j.state);
      }
      j.sent.push(`${method} ${path}`);
      if (j.mode === 'never') return noAnswer();
      if (j.mode === 'denied') return jsonResp(403, { reason_code: 'pl_revoked' });
      if (typeof j.mode === 'object') return jsonResp(j.mode.status, { code: j.mode.code });
      j.commits += 1;
      let answer = {};
      if (path.endsWith('/refresh')) j.estimate = answer = { ...j.estimate, status: 'measuring' };
      else if (path.endsWith('/jobs')) {
        const { mode } = JSON.parse(init.body);
        if (j.state.ready) j.deleted.push(j.state.ready.export_id);
        j.state = preparing(mode, 'job-1');
        answer = { status: 'preparing', job_id: 'job-1', mode };
      } else if (path.endsWith('/cancel')) j.state = { ...idle, status: 'cancelled' };
      else if (method === 'DELETE') j.state = idle;
      if (j.mode === 'commit-lost') return noAnswer();
      if (j.mode === 'commit-cut') return cutResp();
      if (j.mode.startsWith('commit-')) return jsonResp(Number(j.mode.slice(7)), { error: 'boom' });
      return jsonResp(202, answer);
    };
    return j;
  }
  async function open(j, options = {}) {
    const h = createHarness({ fetch: j.fetch, ...options });
    h.notice = () => h.root.querySelector('[data-export-unsettled]')?.textContent || '';
    h.press = async (id) => { h.root.querySelector(id).click(); await flush(); };
    h.unsettled = (state = 'unconfirmed') => h.sandbox.SolWrites.unsettledText(state);
    await flush();
    return h;
  }
  const failed = (h) => Boolean(h.root.querySelector('[data-export-error]'));

  const copyButton = '#exportCopyShaBtn';
  const archive = (id, sha) => {
    const state = readyState('full', id);
    state.ready.sha256 = sha.repeat(64);
    return state;
  };
  const checkCopy = (h, key) => assert.strictEqual(h.root.querySelector(copyButton).textContent,
    h.sandbox.JournalI18n.render('journal.window.export.ready.checksum.' + key));

  await run('a copied checksum belongs to both the ready archive and its digest', async () => {
    const j = exportJournal(archive('exp_a', 'a'));
    const h = await open(j);
    for (const next of [archive('exp_b', 'b'), archive('exp_c', 'b'), archive('exp_c', 'c')]) {
      await h.press(copyButton);
      checkCopy(h, 'copied');
      j.state.ready.expires_in_seconds = 90;
      await h.poll().fn();
      checkCopy(h, 'copied');
      j.state = next;
      await h.poll().fn();
      checkCopy(h, 'copy');
    }
    assert.deepStrictEqual(h.clipboardWrites, ['a', 'b', 'b'].map(c => c.repeat(64)));
    h.dispose();
  });

  await run('a failed retry clears the visible confirmation while the next archive loads', async () => {
    const j = exportJournal(archive('exp_a', 'a'));
    j.estimate.status = 'measuring';
    const h = await open(j);
    await h.press(copyButton);
    checkCopy(h, 'copied');
    let release;
    j.state = archive('exp_b', 'b');
    h.sandbox.fetch = (url, init) => url.includes('/estimate')
      ? new Promise(resolve => { release = () => resolve(jsonResp(200, j.estimate)); })
      : j.fetch(url, init);
    const poll = h.poll().fn();
    await flush();
    assert.ok(release);
    checkCopy(h, 'copied');
    h.sandbox.navigator.clipboard.writeText = text => {
      h.clipboardWrites.push(text);
      return Promise.reject(new Error('denied'));
    };
    await h.press(copyButton);
    assert.deepStrictEqual(h.clipboardWrites, ['a'.repeat(64), 'a'.repeat(64)]);
    checkCopy(h, 'copy');
    release();
    await poll;
    assert.strictEqual(h.root.querySelector('#exportPrimaryDownloadLink').getAttribute('href'), '/d/exp_b');
    checkCopy(h, 'copy');
    h.dispose();
  });

  for (const change of ['switch', 'remount', 'retry']) {
    await run(`a late clipboard success cannot redraw after a ${change}`, async () => {
      const j = exportJournal(archive('exp_a', 'a'));
      let h = await open(j);
      let finish;
      h.sandbox.navigator.clipboard.writeText = text => {
        assert.strictEqual(text, j.state.ready.sha256);
        return new Promise(resolve => { finish = resolve; });
      };
      await h.press(copyButton);
      assert.ok(finish);
      if (change === 'switch') {
        j.state = archive('exp_b', 'b');
        await h.poll().fn();
      } else if (change === 'remount') {
        h.dispose();
        h = await open(j, { root: h.root });
      } else {
        h.sandbox.navigator.clipboard.writeText = () => Promise.reject(new Error('denied'));
        await h.press(copyButton);
      }
      const current = h.root.querySelector(copyButton);
      finish();
      await flush();
      checkCopy(h, 'copy');
      assert.ok(h.root.querySelector(copyButton) === current, 'no late redraw');
      h.dispose();
    });
  }

  await run('a pending copy survives an expiry refresh but a failed retry clears success', async () => {
    const j = exportJournal(archive('exp_a', 'a'));
    const h = await open(j);
    let finish;
    h.sandbox.navigator.clipboard.writeText = () => new Promise(resolve => { finish = resolve; });
    await h.press(copyButton);
    j.state.ready.expires_in_seconds = 60;
    await h.poll().fn();
    checkCopy(h, 'copy');
    finish();
    await flush();
    checkCopy(h, 'copied');
    h.sandbox.navigator.clipboard.writeText = () => Promise.reject(new Error('denied'));
    await h.press(copyButton);
    checkCopy(h, 'copy');
    h.dispose();
  });

  for (const mode of ['commit-500', 'commit-503', 'commit-cut', 'commit-lost']) {
    await run(`a start, ${mode}: shown under way, sent once`, async () => {
      const j = exportJournal();
      const h = await open(j);
      j.mode = mode;
      await h.press('#exportPrepareBtn');
      assert.deepStrictEqual([j.sent.length, j.commits], [1, 1]);
      assert.ok(h.root.querySelector('#exportCancelPrepBtn') && !failed(h) && h.notice() === '');
      assert.strictEqual(h.poll().ms, 1000, 'and followed');
      h.dispose();
    });

    await run(`a cancel, ${mode}: shown cancelled, sent once`, async () => {
      const j = exportJournal(preparing('full', 'job-1'));
      const h = await open(j);
      j.mode = mode;
      await h.press('#exportCancelPrepBtn');
      assert.deepStrictEqual([j.sent.length, j.commits], [1, 1]);
      assert.ok(h.root.querySelector('#exportPrepareBtn') && h.notice() === '');
      h.dispose();
    });

    await run(`a discard, ${mode}: the usual receipt, sent once`, async () => {
      const j = exportJournal(readyState('full', 'exp_1'));
      const h = await open(j);
      j.mode = mode;
      await h.press('#exportDiscardOpenBtn');
      await h.press('#exportDiscardConfirmBtn');
      assert.deepStrictEqual([j.sent.length, j.commits], [1, 1]);
      assert.ok(h.root.querySelector('[data-export-discarded="1"]') && h.notice() === '');
      h.dispose();
    });

    await run(`a new count, ${mode}: shown under way`, async () => {
      const j = exportJournal();
      const h = await open(j);
      j.mode = mode;
      await h.press('#exportRecheckBtn');
      assert.deepStrictEqual([j.sent.length, j.commits, h.poll().ms, h.notice()], [1, 1, 1000, '']);
      h.dispose();
    });
  }

  await run('a start that never landed says so, claims no failure, and asks before it goes again', async () => {
    const j = exportJournal();
    const h = await open(j);
    j.mode = 'never';
    await h.press('#exportPrepareBtn');
    assert.ok(h.notice() === h.unsettled() && !failed(h));
    assert.ok(!h.root.querySelector('#exportPrepareBtn').hasAttribute('disabled'), 'it works at once');
    await h.press('#exportPrepareBtn');
    assert.deepStrictEqual([h.sandbox.SolQuestion.asked, j.sent.length], [1, 1]);
    h.sandbox.SolQuestion.yes = true;
    j.mode = 'ok';
    await h.press('#exportPrepareBtn');
    assert.deepStrictEqual([j.sent.length, j.commits], [2, 1]);
    h.dispose();
  });

  await run('a copy that finished unseen is shown, not deleted by a start in the other mode', async () => {
    const j = exportJournal();
    const h = await open(j);
    j.mode = 'never';
    await h.press('#exportPrepareBtn');
    // It had landed after all, and its copy is ready.
    j.state = readyState('full', 'exp_1');
    j.mode = 'ok';
    const light = h.root.querySelector('[value="without_processed_media"]');
    light.fire('change');
    await h.press('#exportPrepareBtn');
    assert.deepStrictEqual([j.deleted, j.sent.length], [[], 1]);
    assert.ok(h.root.querySelector('#exportPrimaryDownloadLink'), 'the finished copy');
    h.dispose();
  });

  await run("a start whose journal can't be read is not sent", async () => {
    const j = exportJournal();
    const h = await open(j);
    j.dead = true;
    await h.press('#exportPrepareBtn');
    assert.deepStrictEqual([j.sent.length, h.notice()], [0, h.unsettled('not_sent')]);
    assert.ok(!h.root.querySelector('#exportPrepareBtn').hasAttribute('disabled'));
    h.dispose();
  });

  await run("a start the journal refuses gives the journal's reason; one refused access claims nothing", async () => {
    const j = exportJournal();
    const h = await open(j);
    j.mode = { status: 409, code: 'insufficient_journal_space' };
    await h.press('#exportPrepareBtn');
    assert.ok(h.root.querySelector('[data-export-error="insufficient_journal_space"]') && h.notice() === '');
    j.mode = { status: 500, code: 'prepare_failed' };
    await h.press('#exportPrepareBtn');
    assert.ok(h.root.querySelector('[data-export-error="prepare_failed"]'));
    assert.strictEqual(h.sandbox.SolQuestion.asked, 0, 'a refused start leaves nothing to ask about');
    j.mode = 'denied';
    await h.press('#exportPrepareBtn');
    assert.ok(!failed(h) && !h.root.querySelector('#exportPrepareBtn').hasAttribute('disabled'));
    assert.ok(h.notice() !== '' && h.notice() !== h.unsettled(), 'refused, and said so');
    h.dispose();
  });

  await run('a double press on a start sends one', async () => {
    const j = exportJournal();
    const h = await open(j);
    const button = h.root.querySelector('#exportPrepareBtn');
    button.click();
    button.click();
    await flush();
    assert.deepStrictEqual([j.sent.length, h.notice()], [1, '']);
    h.dispose();
  });

  await run('a change that was made stays shown when the read after it fails', async () => {
    const j = exportJournal();
    const h = await open(j);
    const fetch = j.fetch;
    // Everything after the change itself goes unanswered.
    const thenDead = (press) => { h.sandbox.fetch = (url, init) => fetch(url, init).finally(() => { if (init?.method) j.dead = true; }); return press(); };
    await thenDead(() => h.press('#exportPrepareBtn'));
    assert.ok(h.root.querySelector('#exportCancelPrepBtn') && !failed(h));
    assert.strictEqual(h.poll().ms, 1000);
    h.dispose();
  });

  await run('a cancel or a discard that never landed says so, and its button works again', async () => {
    const j = exportJournal(preparing('full', 'job-1'));
    const h = await open(j);
    j.mode = 'never';
    await h.press('#exportCancelPrepBtn');
    assert.ok(h.notice() === h.unsettled() && !h.root.querySelector('#exportCancelPrepBtn').hasAttribute('disabled'));
    j.state = readyState('full', 'exp_1');
    h.poll().fn();
    await flush();
    assert.strictEqual(h.notice(), '', 'gone once the state moves on');
    await h.press('#exportDiscardOpenBtn');
    await h.press('#exportDiscardConfirmBtn');
    assert.ok(h.notice() === h.unsettled() && h.root.querySelector('#exportDiscardConfirmBtn'), 'the question stays');
    assert.ok(!h.root.querySelector('[data-export-discarded="1"]'));
    h.dispose();
  });

  await run('a cancelled copy that takes a moment to stop is waited for', async () => {
    const j = exportJournal(preparing('full', 'job-1'));
    const h = await open(j);
    const fetch = j.fetch;
    let reads = 0;
    h.sandbox.fetch = (url, init) => (!init?.method && j.commits && ++reads < 3 ? jsonResp(200, preparing('full', 'job-1')) : fetch(url, init));
    j.mode = 'commit-lost';
    await h.press('#exportCancelPrepBtn');
    assert.ok(h.root.querySelector('#exportPrepareBtn') && h.notice() === '');
    h.dispose();
  });

  await run('a new count that never landed goes back to the sizes there were', async () => {
    const j = exportJournal();
    const h = await open(j);
    j.mode = 'never';
    await h.press('#exportRecheckBtn');
    assert.ok(h.root.querySelector('#exportRecheckBtn') && h.notice() === h.unsettled());
    h.dispose();
  });

  await run('a count refused after the journal restarted leaves the size it saved, with its date', async () => {
    const j = exportJournal();
    const h = await open(j);
    const messageIn = trackMessages(h);
    const { measured_at, days_counted, breakdown } = j.estimate;
    j.estimate = { ...j.estimate, status: 'measuring', measured_at: null, breakdown: null, saved_size: { measured_at, days_counted, breakdown } };
    j.mode = 'denied';
    await h.press('#exportRecheckBtn');
    assert.strictEqual(messageIn(h.root.querySelector('.export-fresh-row').children[0]).id, 'sized.counting.again');
    h.dispose();
  });

  await run('a first load that gets nothing is an error, not a count under way', async () => {
    const j = exportJournal();
    j.dead = true;
    const h = await open(j);
    assert.strictEqual(h.getReady(), 'error');
    assert.ok(!h.root.querySelector('#exportPrepareBtn') && h.root.innerHTML.includes('surface-error'));
    h.dispose();
    // One of the two is enough to draw, and the other is asked for again.
    const half = exportJournal();
    const fetch = half.fetch;
    let lost = true;
    half.fetch = (url, init) => (lost && url.includes('/estimate') ? noAnswer() : fetch(url, init));
    const h2 = await open(half);
    assert.strictEqual(h2.getReady(), 'content');
    assert.ok(!h2.root.querySelector('.export-prog-track'), 'nothing is said to be measured');
    const says = h2.sandbox.JournalI18n.render('journal.window.shared.app.window.explanation.couldn.t.load.this.section');
    assert.ok(h2.root.textContent.includes(says));
    lost = false;
    h2.poll().fn();
    await flush();
    assert.ok(h2.root.querySelector('#exportRecheckBtn') && !h2.root.textContent.includes(says));
    h2.dispose();
  });

  await run('what the view says it needs is what mounting asks for', async () => {
    for (const [state, wanted] of [
      [idle, ['/app/export/api/state', '/app/export/api/estimate']],
      [preparing('full', 'job-1'), ['/app/export/api/state']],
      [readyState('full', 'exp_1'), ['/app/export/api/state']],
    ]) {
      const j = exportJournal(state);
      const read = [];
      const h = await open(j, { fetch: (url, init) => { read.push(url); return j.fetch(url, init); } });
      const asked = [];
      await h.view.needs({ pathname: '/app/export/', search: '', hash: '', day: null }, async (url) => { asked.push(url); return url.endsWith('/state') ? state : j.estimate; });
      assert.deepStrictEqual(asked, wanted);
      asked.forEach((url) => assert.ok(read.includes(url), url));
      h.dispose();
    }
  });

  const jobFailed = (id) => ({ ...idle, status: 'failed', active_job: { job_id: id, mode: 'full', error_code: 'source_changed' } });
  const again = (h) => h.root.querySelectorAll('button').find((button) => button.attrs['data-export-focus'] === 'err-retry');
  const selectLight = (h) => h.root.querySelector('[value="without_processed_media"]').fire('change');
  // Holds the answer to the next change until it is given.
  function heldChange(h, j) {
    const fetch = j.fetch;
    let give;
    h.sandbox.fetch = (url, init) => (init?.method && init.method !== 'GET' && !give
      ? new Promise((resolve) => {
        give = (answer, code) => {
          if (answer?.status) resolve(jsonResp(answer.status, answer.body));
          else {
            const made = fetch(url, init);
            resolve(answer === 'lost' ? noAnswer() : answer === 'twice' ? jsonResp(409, { code }) : made);
          }
        };
      })
      : fetch(url, init));
    return (answer, code) => { give(answer, code); return flush(); };
  }

  for (const found of [readyState('full', 'exp_full'), preparing('full', 'job-9')]) {
    await run(`a copy ${found.status} by the time the owner says yes is shown, not replaced`, async () => {
      const j = exportJournal();
      const h = await open(j);
      j.mode = 'never';
      await h.press('#exportPrepareBtn');
      j.mode = 'ok';
      selectLight(h);
      h.sandbox.SolQuestion.ask = async () => { j.state = found; return true; };
      await h.press('#exportPrepareBtn');
      assert.deepStrictEqual([j.sent.length, j.deleted], [1, []]);
      assert.ok(h.root.querySelector(found.ready ? '#exportPrimaryDownloadLink' : '#exportCancelPrepBtn') && h.notice() === '');
      h.dispose();
    });
  }

  await run("a start isn't sent when the journal can't be read after the question", async () => {
    const j = exportJournal();
    const h = await open(j);
    j.mode = 'never';
    await h.press('#exportPrepareBtn');
    j.mode = 'ok';
    selectLight(h);
    const fetch = j.fetch;
    let reads = 0;
    h.sandbox.SolQuestion.ask = async () => {
      h.sandbox.fetch = (url, init) => (init?.method ? fetch(url, init) : (reads += 1) > 1 ? noAnswer() : fetch(url, init));
      return true;
    };
    await h.press('#exportPrepareBtn');
    assert.deepStrictEqual([j.sent.length, h.notice()], [1, h.unsettled('not_sent')]);
    h.dispose();
  });

  for (const seen of [true, false]) {
    await run(`a start that landed and failed, ${seen ? 'and was shown so' : 'unseen'}: prepare again starts one`, async () => {
      const j = exportJournal();
      const h = await open(j);
      j.mode = 'never';
      await h.press('#exportPrepareBtn');
      j.mode = 'ok';
      j.state = jobFailed('job-9');
      if (seen) {
        h.comeBack();
        await flush();
        assert.ok(failed(h));
        again(h).click();
        await flush();
      } else {
        await h.press('#exportPrepareBtn');
      }
      assert.deepStrictEqual([j.sent.length, h.sandbox.SolQuestion.asked], [2, 0]);
      assert.ok(h.root.querySelector('#exportCancelPrepBtn') && !failed(h));
      h.dispose();
    });
  }

  await run("a job that failed before a start doesn't speak for it", async () => {
    const j = exportJournal();
    const h = await open(j);
    j.state = jobFailed('job-9');
    j.mode = 'never';
    await h.press('#exportPrepareBtn');
    assert.strictEqual(h.notice(), h.unsettled());
    h.dispose();
  });

  await run('a start nobody confirmed is followed, and shown once it is there', async () => {
    const j = exportJournal();
    const h = await open(j);
    j.mode = 'never';
    await h.press('#exportPrepareBtn');
    assert.ok(h.poll(), 'the state is read again');
    j.state = preparing('full', 'job-9');
    h.poll().fn();
    await flush();
    assert.ok(h.root.querySelector('#exportCancelPrepBtn') && h.notice() === '');
    j.state = idle;
    h.poll().fn();
    await flush();
    j.mode = 'ok';
    await h.press('#exportPrepareBtn');
    assert.deepStrictEqual([j.sent.length, h.sandbox.SolQuestion.asked], [2, 0], 'nothing is left to ask about');
    h.dispose();
  });

  await run('leaving while the journal is read before a start: not sent, and said so', async () => {
    const j = exportJournal();
    const h = await open(j);
    h.root.querySelector('#exportPrepareBtn').click();
    h.dispose();
    await flush();
    assert.deepStrictEqual([j.sent, h.notices], [[], [h.unsettled('not_sent')]]);
  });

  await run('a start answered late is drawn as one answered in time', async () => {
    const j = exportJournal();
    const h = await open(j);
    let answer = heldChange(h, j);
    await h.press('#exportPrepareBtn');
    await h.passLimit();
    assert.strictEqual(h.notice(), h.unsettled());
    await answer({ status: 409, body: { code: 'insufficient_journal_space' } });
    assert.ok(h.root.querySelector('[data-export-error="insufficient_journal_space"]') && h.notice() === '');
    h.sandbox.fetch = j.fetch;
    answer = heldChange(h, j);
    await h.press('#exportPrepareBtn');
    await h.passLimit();
    assert.strictEqual(h.notice(), h.unsettled());
    await answer();
    assert.ok(h.root.querySelector('#exportCancelPrepBtn') && h.notice() === '' && !failed(h));
    h.dispose();
  });

  await run('a cancel, a discard or a count answered late clears what was said', async () => {
    const j = exportJournal(preparing('full', 'job-1'));
    const h = await open(j);
    let answer = heldChange(h, j);
    await h.press('#exportCancelPrepBtn');
    await h.passLimit();
    assert.strictEqual(h.notice(), h.unsettled());
    // Taken, and the job takes a moment to stop.
    await answer({ status: 202, body: {} });
    assert.strictEqual(h.notice(), '');
    j.state = readyState('full', 'exp_1');
    h.sandbox.fetch = j.fetch;
    h.poll().fn();
    await flush();
    answer = heldChange(h, j);
    await h.press('#exportDiscardOpenBtn');
    await h.press('#exportDiscardConfirmBtn');
    await h.passLimit();
    assert.strictEqual(h.notice(), h.unsettled());
    await answer();
    assert.ok(h.root.querySelector('[data-export-discarded="1"]') && h.notice() === '');
    h.sandbox.fetch = j.fetch;
    answer = heldChange(h, j);
    await h.press('#exportRecheckBtn');
    await h.passLimit();
    assert.strictEqual(h.notice(), h.unsettled());
    await answer();
    assert.deepStrictEqual([h.notice(), h.poll().ms], ['', 1000]);
    h.dispose();
  });

  await run('a copy that expired is not called discarded', async () => {
    const j = exportJournal(readyState('full', 'exp_1'));
    const h = await open(j);
    j.mode = 'never';
    j.state = { ...idle, status: 'expired', error_code: 'export_expired' };
    await h.press('#exportDiscardOpenBtn');
    await h.press('#exportDiscardConfirmBtn');
    assert.ok(!h.root.querySelector('[data-export-discarded="1"]') && failed(h));
    h.dispose();
  });

  await run("a count is new only against the one there when it was asked for, and a later press counts again", async () => {
    const j = exportJournal();
    const h = await open(j);
    // Counted since this page drew it.
    j.estimate = sampleEstimate({ measured_at: '2026-11-26T18:00:00Z' });
    j.mode = 'never';
    await h.press('#exportRecheckBtn');
    assert.strictEqual(h.notice(), h.unsettled());
    // It had landed, and is done.
    j.estimate = sampleEstimate({ measured_at: '2026-11-26T19:00:00Z' });
    j.mode = 'ok';
    await h.press('#exportRecheckBtn');
    assert.deepStrictEqual([j.sent.length, h.notice(), h.poll().ms], [2, '', 1000]);
    h.dispose();
  });

  await run('a page at rest is read once when it is back in use', async () => {
    const j = exportJournal();
    const h = await open(j);
    assert.ok(!h.poll(), 'nothing under way, nothing polled');
    const reads = j.reads;
    j.state = readyState('full', 'exp_1');
    h.comeBack();
    await flush();
    assert.strictEqual(j.reads, reads + 2);
    assert.ok(h.root.querySelector('#exportPrimaryDownloadLink'), 'a copy made elsewhere is shown');
    h.comeBack();
    await flush();
    assert.strictEqual(j.reads, reads + 4, 'a poll and the view share their read');
    h.dispose();
  });

  await run('a second press on save starts no second save', async () => {
    const sent = [];
    const nativeHost = { version: 2, types: ['export.start', 'export.status'], send(msg) { sent.push(msg.type); return undefined; } };
    const h = await open(exportJournal(readyState('full', 'exp_1')), { nativeHost });
    const save = h.root.querySelector('#exportPrimarySaveBtn');
    save.click();
    save.click();
    assert.strictEqual(sent.filter((type) => type === 'export.start').length, 1);
    assert.ok(h.root.querySelector('#exportPrimarySaveBtn').hasAttribute('disabled'));
    h.emitNative({ phase: 'cancelled', export_id: 'exp_1' });
    assert.ok(!h.root.querySelector('#exportPrimarySaveBtn').hasAttribute('disabled'), 'the app has said how it stands');
    h.dispose();
  });

  // ---- a lock, and a return with a change out

  const CHANGES = {
    'a start': { from: () => idle, press: (h) => h.press('#exportPrepareBtn'),
      done: (h) => Boolean(h.root.querySelector('#exportCancelPrepBtn')) && !failed(h) },
    'a cancel': { from: () => preparing('full', 'job-1'), press: (h) => h.press('#exportCancelPrepBtn'),
      done: (h) => Boolean(h.root.querySelector('#exportPrepareBtn')) },
    'a discard': { from: () => readyState('full', 'exp_1'), press: async (h) => {
      await h.press('#exportDiscardOpenBtn');
      await h.press('#exportDiscardConfirmBtn');
    }, done: (h) => Boolean(h.root.querySelector('[data-export-discarded="1"]')) },
    'a new count': { from: () => idle, press: (h) => h.press('#exportRecheckBtn'), done: (h) => h.poll()?.ms === 1000 },
  };
  // One press with its answer still to come, and how often the page was read.
  const pressed = async (change) => {
    const j = exportJournal(change.from());
    const h = await open(j);
    const answer = heldChange(h, j);
    await change.press(h);
    assert.strictEqual(j.sent.length, 0, 'the change is out');
    const seen = { state: 0, estimate: 0 };
    const fetch = h.sandbox.fetch;
    h.sandbox.fetch = (url, init) => {
      if ((init?.method || 'GET') === 'GET') seen[url.endsWith('/estimate') ? 'estimate' : 'state'] += 1;
      return fetch(url, init);
    };
    return { j, h, answer, seen, counts: () => [seen.state, seen.estimate].join() };
  };

  for (const [name, change] of Object.entries(CHANGES)) {
    for (const answered of [false, true]) {
      await runLocked(`a lock: ${name}, made behind it, ${answered ? 'answered there' : 'its answer lost'}`, async () => {
        const { j, h, answer, counts } = await pressed(change);
        await h.lock();
        const drawn = h.root.textContent;
        await answer(answered ? undefined : 'lost');
        assert.ok(counts() === '0,0' && h.root.textContent === drawn, 'nothing is read or drawn behind the lock');
        await h.unlock();
        assert.ok(change.done(h) && h.notice() === '', 'shown as done');
        assert.strictEqual(counts(), '1,1', 'one read');
        assert.strictEqual(j.sent.length, 1, 'sent once');
        h.dispose();
      });
    }

    await runLocked(`a lock: ${name}, made only after it`, async () => {
      const { j, h, answer, seen, counts } = await pressed(change);
      await h.lock();
      await h.unlock();
      assert.strictEqual(h.notice(), h.unsettled());
      assert.strictEqual(counts(), '1,1', 'one read');
      await answer();
      assert.strictEqual(h.notice(), h.unsettled(), 'the late answer tells nothing');
      Object.assign(seen, { state: 0, estimate: 0 });
      await h.away();
      assert.ok(change.done(h) && h.notice() === '', 'the next return shows it');
      assert.strictEqual(counts(), '1,1', 'one read');
      assert.strictEqual(j.sent.length, 1);
      h.dispose();
    });

    await run(`another tab while ${name} is out: the page is read when it has ended`, async () => {
      const { h, answer, seen, counts } = await pressed(change);
      await h.away();
      assert.strictEqual(counts(), '0,0', 'not under the change');
      await answer();
      assert.ok(change.done(h), 'done');
      assert.ok(seen.state === 1 && seen.estimate <= 1, counts());
      h.dispose();
    });
  }

  await runLocked('a lock with nothing out: one read, and the choice and the question stay', async () => {
    const j = exportJournal(readyState('full', 'exp_1'));
    const h = await open(j);
    await h.press('#exportDiscardOpenBtn');
    const { reads } = j;
    await h.lock();
    assert.strictEqual(j.reads, reads);
    await h.unlock();
    assert.strictEqual(j.reads, reads + 2, 'the state and the sizes, once each');
    await h.press('#exportDiscardConfirmBtn');
    assert.ok(h.root.querySelector('[data-export-discarded="1"]'));
    h.dispose();
  });

  await runLocked('a start whose first read crosses a lock is not sent, from behind it or after it', async () => {
    for (const answered of ['behind it', 'after it']) {
      const j = exportJournal();
      const h = await open(j);
      let go = null;
      h.sandbox.fetch = (url, init) => new Promise((resolve) => { go = () => resolve(j.fetch(url, init)); });
      await h.press('#exportPrepareBtn');
      await h.lock();
      h.sandbox.fetch = j.fetch;
      if (answered === 'behind it') go();
      await flush();
      await h.unlock();
      go();
      await flush();
      assert.strictEqual(j.sent.length, 0, answered);
      assert.ok(!h.root.querySelector('#exportPrepareBtn').hasAttribute('disabled'));
      assert.strictEqual(h.notice(), h.unsettled('not_sent'), answered);
      h.dispose();
    }
  });

  await run('a discard answered late, or refused, leaves the question about the next copy open', async () => {
    for (const code of [null, 'active_download_in_progress']) {
      const j = exportJournal(readyState('full', 'exp_1'));
      const h = await open(j);
      const answer = heldChange(h, j);
      await h.press('#exportDiscardOpenBtn');
      await h.press('#exportDiscardConfirmBtn');
      // Another copy was made meanwhile, from another window.
      j.state = readyState('full', 'exp_2');
      h.poll().fn();
      await flush();
      await h.press('#exportDiscardOpenBtn');
      assert.ok(h.root.querySelector('#exportDiscardConfirmBtn'));
      await answer(code ? { status: 409, body: { code } } : { status: 200, body: {} });
      assert.ok(h.root.querySelector('#exportDiscardConfirmBtn'), 'its question stays');
      assert.ok(!h.root.textContent.includes(h.sandbox.JournalI18n.render('journal.window.export.ready.discard.active')));
      assert.ok(!h.root.querySelector('[data-export-discarded="1"]'));
      h.dispose();
    }
  });

  await run('a copy made after a cancelled one can be cancelled too', async () => {
    const j = exportJournal(preparing('full', 'job-1'));
    const h = await open(j);
    const answer = heldChange(h, j);
    await h.press('#exportCancelPrepBtn');
    assert.ok(h.root.querySelector('#exportCancelPrepBtn').hasAttribute('disabled'));
    j.state = preparing('full', 'job-2');
    await answer({ status: 202, body: {} });
    assert.ok(!h.root.querySelector('#exportCancelPrepBtn').hasAttribute('disabled'));
    assert.strictEqual(h.notice(), '');
    h.dispose();
  });

  await run("a copy that another requester's start replaced isn't told as discarded", async () => {
    const j = exportJournal(readyState('full', 'exp_1'));
    const h = await open(j);
    j.state = { ...idle, other_requester_busy: true };
    j.mode = { status: 404, code: 'export_not_found' };
    await h.press('#exportDiscardOpenBtn');
    await h.press('#exportDiscardConfirmBtn');
    assert.deepStrictEqual(j.sent, ['DELETE /app/export/api/ready/exp_1']);
    assert.ok(!h.root.querySelector('[data-export-discarded="1"]') && !h.root.querySelector('#exportDiscardConfirmBtn'));
    assert.ok(h.root.textContent.includes(h.sandbox.JournalI18n.render('journal.window.export.busy.other')));
    h.dispose();
  });

  await run('a copy discarded while the next one got ready is not told when that one goes', async () => {
    const j = exportJournal(readyState('full', 'exp_1'));
    const h = await open(j);
    const answer = heldChange(h, j);
    await h.press('#exportDiscardOpenBtn');
    await h.press('#exportDiscardConfirmBtn');
    j.state = readyState('full', 'exp_2');
    h.poll().fn();
    await flush();
    await answer({ status: 200, body: {} });
    assert.ok(h.root.querySelector('#exportDiscardOpenBtn'), 'the next one shows');
    j.state = { ...idle, other_requester_busy: true };
    h.poll().fn();
    await flush();
    assert.ok(!h.root.querySelector('#exportDiscardOpenBtn') && !h.root.querySelector('[data-export-discarded="1"]'));
    h.dispose();
  });

  await run('a start found under way is shown though the next read fails', async () => {
    const j = exportJournal();
    j.mode = 'commit-lost';
    let looks = 0;
    const h = await open(j, { fetch: (url, init) => (j.sent.length && url.endsWith('/state') && (looks += 1) > 1 ? noAnswer() : j.fetch(url, init)) });
    await h.press('#exportPrepareBtn');
    await flush();
    assert.ok(looks > 1 && j.sent.length === 1);
    assert.ok(h.root.querySelector('#exportCancelPrepBtn') && h.notice() === '');
    assert.strictEqual(h.poll().ms, 1000, 'and followed');
    h.dispose();
  });

  await run('discard after retry needs a fresh reply about the unfinished save', async () => {
    for (const answered of [false, true]) {
      const prior = { phase: 'error', error_code: 'dest_write_failed', export_id: 'exp_1' };
      const sent = [];
      const nativeHost = {
        version: 2, types: ['export.start', 'export.status', 'export.cancel'],
        send(msg) {
          if (msg.type === 'export.cancel') sent.push(msg.export_id);
          if (msg.type === 'export.start') {
            sent.push('retry');
            return answered ? Promise.resolve(prior) : new Promise(() => {});
          }
        },
      };
      const h = await open(exportJournal(readyState('full', 'exp_1')), { nativeHost });
      h.emitNative(prior);
      await h.press('[data-export-focus="err-choose-another"]');
      assert.deepStrictEqual(sent, ['retry']);
      if (answered) assert.ok(h.root.querySelector('[data-export-focus="err-choose-another"]'));
      await h.press('#exportDiscardOpenBtn');
      await h.press('#exportDiscardConfirmBtn');
      assert.ok(h.root.querySelector('[data-export-discarded="1"]'));
      assert.deepStrictEqual(sent, answered ? ['retry', 'exp_1'] : ['retry']);
      h.dispose();
    }
  });

  await run('only a confirmed discard ends an unfinished native save of that copy', async () => {
    for (const [phase, id, refused, expected] of [
      ['saved', 'exp_1', false, []],
      ['idle', 'exp_1', false, []],
      ['handed_off', 'exp_1', false, []],
      ['error', undefined, false, []],
      ['error', 'exp_2', false, []],
      ['error', 'exp_1', true, []],
      ['paused', 'exp_1', false, ['exp_1']],
      ['error', 'exp_1', false, ['exp_1']],
    ]) {
      const sent = [];
      const nativeHost = {
        version: 2, types: ['export.start', 'export.status', 'export.cancel'],
        send(msg) { if (msg.type === 'export.cancel') sent.push(msg.export_id); },
      };
      const j = exportJournal(readyState('full', 'exp_1'));
      const h = await open(j, { nativeHost });
      h.emitNative({ phase: 'error', error_code: 'dest_write_failed', export_id: 'exp_1' });
      const answer = heldChange(h, j);
      await h.press('#exportDiscardOpenBtn');
      await h.press('#exportDiscardConfirmBtn');
      assert.deepStrictEqual(sent, []);
      h.emitNative({ phase, export_id: id });
      if (refused) j.mode = { status: 409, code: 'active_download_in_progress' };
      await answer();
      assert.deepStrictEqual(sent, expected, phase);
      h.dispose();
    }
  });

  await run('an unreadable journal cannot confirm discard, a later read can', async () => {
    const sent = [];
    const nativeHost = {
      version: 2, types: ['export.start', 'export.status', 'export.cancel'],
      send(msg) { if (msg.type === 'export.cancel') sent.push(msg.export_id); },
    };
    const j = exportJournal(readyState('full', 'exp_1'));
    const h = await open(j, { nativeHost });
    h.emitNative({ phase: 'error', error_code: 'dest_write_failed', export_id: 'exp_1' });
    j.mode = 'never';
    await h.press('#exportDiscardOpenBtn');
    j.state = { ...idle, status: 'unavailable' };
    await h.press('#exportDiscardConfirmBtn');
    assert.deepStrictEqual(sent, []);
    j.state = idle;
    h.comeBack();
    await flush();
    assert.deepStrictEqual(sent, ['exp_1']);
    h.dispose();
  });

  await run('a discard refused for a download says so in the saved and the handed-off view too', async () => {
    for (const [phase, press] of [['saved', 'cleanup-discard'], ['handed_off', 'handed-discard']]) {
      const j = exportJournal(readyState('full', 'exp_1'));
      const h = await open(j, { nativeHost: { version: 2, types: ['export.start', 'export.status'], send() {} } });
      h.emitNative({ phase, export_id: 'exp_1' });
      await flush();
      const says = h.sandbox.JournalI18n.render('journal.window.export.ready.discard.active');
      assert.ok(!h.root.textContent.includes(says));
      j.mode = { status: 409, code: 'active_download_in_progress' };
      h.root.querySelectorAll('button').find((button) => button.attrs['data-export-focus'] === press).click();
      await flush();
      assert.ok(j.sent.length === 1 && h.root.textContent.includes(says), phase);
      h.dispose();
    }
  });

  await run("the browser's second copy of a start or a discard, refused for the first's sake, is no failure", async () => {
    for (const [name, code] of [['a start', 'export_busy'], ['a discard', 'export_not_found']]) {
      const { j, h, answer } = await pressed(CHANGES[name]);
      await answer('twice', code);
      assert.ok(CHANGES[name].done(h) && h.notice() === '', name);
      assert.strictEqual(j.commits, 1);
      if (name === 'a start') {
        // Nor once that copy has gone.
        j.state = idle;
        h.poll().fn();
        await flush();
        assert.ok(h.root.querySelector('#exportPrepareBtn') && !failed(h));
      }
      h.dispose();
    }
  });

  await run('what is said of a start goes once the page shows something else', async () => {
    const j = exportJournal();
    j.mode = 'never';
    const h = await open(j);
    await h.press('#exportPrepareBtn');
    assert.strictEqual(h.notice(), h.unsettled());
    // The other kind of copy, made from another window.
    j.state = readyState('without_processed_media', 'exp_9');
    h.poll().fn();
    await flush();
    assert.ok(h.root.querySelector('#exportDiscardOpenBtn'));
    assert.strictEqual(h.notice(), '');
    h.dispose();
  });

  await run('a start looked for while its owner leaves is found all the same', async () => {
    const j = exportJournal();
    const h = await open(j);
    j.mode = 'commit-lost';
    let look;
    h.sandbox.fetch = (url, init) => (j.sent.length && !look ? new Promise((resolve, reject) => {
      look = () => resolve(j.fetch(url, init));
      init?.signal?.addEventListener('abort', () => reject(init.signal.reason));
    }) : j.fetch(url, init));
    await h.press('#exportPrepareBtn');
    assert.ok(look);
    h.sandbox.beginViewGeneration();
    await flush();
    look();
    await flush();
    assert.ok(h.root.querySelector('#exportCancelPrepBtn') && h.notice() === '');
    h.dispose();
  });

  await run('a start whose own look comes back after its owner was told is not sent', async () => {
    const j = exportJournal();
    const h = await open(j);
    let look;
    h.sandbox.fetch = (url, init) => (url.endsWith('/state') && !look ? new Promise((resolve) => { look = () => resolve(j.fetch(url, init)); }) : j.fetch(url, init));
    await h.press('#exportPrepareBtn');
    assert.ok(look);
    await h.passLimit();
    assert.strictEqual(h.notice(), h.unsettled('not_sent'));
    look();
    await flush();
    assert.strictEqual(j.sent.length, 0);
    h.dispose();
  });

  // The error is where the answer puts it: with the job, beside it, or in a
  // refused start. The card shows it, and an open one stays open.
  const said = "read chronicle/20260101/a.flac: Permission denied (os error 13)";
  const card = (h) => {
    const band = h.root.querySelector('[data-export-error]');
    return band && {
      band,
      code: band.getAttribute('data-export-error'),
      said: band.querySelector('.export-error-said')?.textContent,
      fold: band.querySelector('details'),
      help: band.querySelector('[data-export-focus="get-help"]') || band.querySelector('[data-solstone-outside]'),
    };
  };
  await run('an error the journal gave can be opened', async () => {
    const job = { job_id: 'job-1', mode: 'full' };
    for (const [state, code, helped] of [
      [{ status: 'failed', active_job: { ...job, error_code: 'prepare_failed', error_detail: said } }, 'prepare_failed', true],
      [{ status: 'failed', active_job: { ...job, error_code: 'source_changed', error_detail: said } }, 'source_changed', false],
      [{ status: 'unavailable', error_code: 'export_staging_unavailable', error_detail: said }, 'export_staging_unavailable', true],
    ]) {
      const h = await open(exportJournal({ ...idle, ...state }));
      const shown = card(h);
      assert.deepStrictEqual([shown.code, shown.said, Boolean(shown.help)], [code, said, helped]);
      shown.fold.setAttribute('open', '');
      shown.fold.fire('toggle');
      await h.poll()?.fn();
      await flush();
      assert.ok(card(h).fold.hasAttribute('open'), 'read again, it stays open');
      h.dispose();
    }
    // One saved by an older version, or with nothing to say.
    const bare = await open(exportJournal({ ...idle, status: 'failed', active_job: { ...job, error_code: 'prepare_failed' } }));
    assert.ok(card(bare).fold.textContent.includes(bare.sandbox.JournalI18n.render('journal.window.backup.status.no.message')));
    bare.dispose();
    const changed = await open(exportJournal({ ...idle, status: 'failed', active_job: { ...job, error_code: 'source_changed' } }));
    assert.strictEqual(card(changed).fold, null, 'our words are the whole cause');
    changed.dispose();
  });

  await run('a refused start keeps its error, and one that waits its turn is no failure', async () => {
    const j = exportJournal();
    const h = await open(j);
    const reported = [];
    h.sandbox.convey = { reportError: (report) => reported.push(report) };
    const refuse = async (code, detail) => {
      h.sandbox.fetch = (url, init) => (init?.method === 'POST' ? jsonResp(409, { code, detail }) : j.fetch(url, init));
      await h.press('#exportPrepareBtn');
      return card(h);
    };
    assert.strictEqual((await refuse('prepare_failed', said)).said, said);
    card(h).help.click();
    assert.strictEqual(reported[0].apiError.reasonCode, 'prepare_failed');
    assert.strictEqual(reported[0].apiError.message, said);
    for (const code of ['export_busy', 'active_download_in_progress']) {
      const shown = await refuse(code, 'another one is running');
      assert.ok(shown.band.className.includes('is-calm') && !shown.fold && !shown.help, code);
    }
    h.dispose();
  });

  await run('a download the journal cannot serve says so on the page', async () => {
    for (const code of ['export_missing', 'export_read_failed']) {
      const j = exportJournal(readyState('full', 'exp_a'));
      const h = await open(j);
      h.sandbox.fetch = (url, init) => (url.includes('/d/') ? jsonResp(410, { code, detail: said }) : j.fetch(url, init));
      await h.press('#exportPrimaryDownloadLink');
      const shown = card(h);
      assert.deepStrictEqual([shown.code, shown.said, Boolean(shown.help)], [code, said, true]);
      assert.ok(!h.root.querySelector('[data-export-browser-started="1"]'), 'nothing was started');
      shown.band.querySelector('[data-export-focus="err-new"]').click();
      await flush();
      assert.ok(j.sent.some((sent) => sent.startsWith('DELETE ')), 'the broken copy goes');
      assert.ok(!card(h) && h.root.querySelector('#exportPrepareBtn'), 'and a new one can be prepared');
      h.dispose();
    }
    // Another copy took its place, from another window.
    {
      const j = exportJournal(readyState('full', 'exp_a'));
      const h = await open(j);
      h.sandbox.fetch = (url, init) => {
        if (!url.includes('/d/')) return j.fetch(url, init);
        j.state = readyState('full', 'exp_b');
        return jsonResp(404, { code: 'export_not_found' });
      };
      await h.press('#exportPrimaryDownloadLink');
      card(h).band.querySelector('[data-export-focus="err-new"]').click();
      await flush();
      assert.ok(!j.sent.some((sent) => sent.startsWith('DELETE ')), 'the good copy stays');
      assert.ok(!card(h) && h.root.querySelector('#exportPrimaryDownloadLink'), 'only the message goes');
      h.dispose();
    }
    // No answer to the question is no reason to hold the browser back.
    const j = exportJournal(readyState('full', 'exp_a'));
    const h = await open(j);
    h.sandbox.fetch = (url, init) => (url.includes('/d/') ? noAnswer() : j.fetch(url, init));
    await h.press('#exportPrimaryDownloadLink');
    assert.ok(!card(h) && h.root.querySelector('[data-export-browser-started="1"]'));
    h.dispose();
    // Nor is one that never comes.
    const slow = exportJournal(readyState('full', 'exp_a'));
    const waiting = await open(slow, { hurry: 10000 });
    let asked = 0;
    waiting.sandbox.fetch = (url, init) => (url.includes('/d/')
      ? new Promise((_, reject) => { asked += 1; init.signal.addEventListener('abort', () => reject(init.signal.reason)); })
      : slow.fetch(url, init));
    await waiting.press('#exportPrimaryDownloadLink');
    assert.ok(asked === 1 && !card(waiting) && waiting.root.querySelector('[data-export-browser-started="1"]'));
    waiting.dispose();
  });

  await run('a return opens the copy that was chosen and what was open, never a discard', async () => {
    const j = exportJournal();
    const h = await open(j);
    const lighter = 'without_processed_media';
    const radio = (page, mode) => page.root.querySelector(`[data-export-focus="mode:${mode}"]`);
    assert.strictEqual(radio(h, 'full').checked, true);
    radio(h, lighter).fire('change');
    const fold = h.root.querySelectorAll('[data-export-fold]').find((node) => !node.hasAttribute('open'));
    const name = fold.getAttribute('data-export-fold');
    fold.setAttribute('open', '');
    fold.fire('toggle');
    const left = h.kept();
    assert.deepStrictEqual(left, { state: { mode: lighter, folds: { [name]: true } } });
    h.dispose();

    const again = await open(j, { place: left.state });
    assert.ok(radio(again, lighter).checked && !radio(again, 'full').checked);
    assert.ok(again.root.querySelector(`[data-export-fold="${name}"]`).hasAttribute('open'));
    assert.deepStrictEqual(j.sent, []);
    const parts = again.root.querySelectorAll('[data-place-part]').map((node) => node.getAttribute('data-place-part'));
    assert.ok(parts.includes(`mode:${lighter}`) && parts.includes('prepare') && new Set(parts).size === parts.length);
    again.dispose();

    const ready = exportJournal(readyState('full', 'exp_a'));
    const asked = await open(ready);
    const question = (page) => page.root.querySelector('#exportDiscardConfirm');
    asked.root.querySelector('[data-export-focus="discard-open"]').click();
    assert.ok(question(asked), 'the question is open');
    const place = asked.kept().state;
    asked.dispose();
    const back = await open(ready, { place });
    assert.ok(back.root.querySelector('[data-export-focus="discard-open"]') && !question(back));
    assert.deepStrictEqual(ready.sent, []);
    back.dispose();
    const odd = await open(exportJournal(), { place: { mode: 'all' } });
    assert.strictEqual(radio(odd, 'full').checked, true);
    odd.dispose();
  });

  console.log(`DOM CASES: ${passed} passed`);
})().catch((err) => {
  console.error(err);
  process.exit(1);
});
