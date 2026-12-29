// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const { journalContext } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');

const reviewSource = fs.readFileSync(
  path.join(crateDir, 'assets/takeout_photos_review.js'),
  'utf8',
);

const VALID_REVIEW_ID = 'a'.repeat(64);
const OTHER_REVIEW_ID = '0123456789abcdef'.repeat(4);

// Minimal pure-DOM element model (no innerHTML support — verifies textContent-only writes).
function createElement(tagName, ownerDocument) {
  const attrs = new Map();
  const listeners = new Map();
  const node = {
    nodeType: 1,
    tagName: String(tagName).toUpperCase(),
    ownerDocument,
    className: '',
    children: [],
    parentNode: null,
    disabled: false,
    checked: false,
    hidden: false,
    _text: '',
    get textContent() {
      if (this.children.length === 0) return this._text;
      return this.children.map((c) => c.textContent).join('');
    },
    set textContent(value) {
      this.children = [];
      this._text = String(value ?? '');
    },
    get innerHTML() {
      throw new Error('takeout_photos_review.js must never read innerHTML');
    },
    set innerHTML(_value) {
      throw new Error('takeout_photos_review.js must never write innerHTML');
    },
    setAttribute(name, value) {
      const k = String(name);
      const v = String(value);
      attrs.set(k, v);
      if (k === 'disabled') this.disabled = true;
      if (k === 'checked') this.checked = true;
      if (k === 'class') this.className = v;
    },
    getAttribute(name) {
      const k = String(name);
      if (k === 'class') return this.className || null;
      return attrs.has(k) ? attrs.get(k) : null;
    },
    hasAttribute(name) {
      return attrs.has(String(name));
    },
    removeAttribute(name) {
      const k = String(name);
      attrs.delete(k);
      if (k === 'disabled') this.disabled = false;
      if (k === 'checked') this.checked = false;
    },
    appendChild(child) {
      child.parentNode = this;
      this.children.push(child);
      return child;
    },
    replaceChildren(...items) {
      if (walk(this, (node) => node === ownerDocument.activeElement).length) {
        ownerDocument.activeElement = ownerDocument.body;
      }
      this.children = [];
      this._text = '';
      for (const item of items) this.appendChild(item);
    },
    addEventListener(type, fn) {
      const list = listeners.get(type) || [];
      list.push(fn);
      listeners.set(type, list);
    },
    removeEventListener(type, fn) {
      const list = listeners.get(type) || [];
      listeners.set(type, list.filter((f) => f !== fn));
    },
    dispatchEvent(ev) {
      const event = Object.assign({ defaultPrevented: false, preventDefault() { this.defaultPrevented = true; } }, ev);
      const list = listeners.get(event.type) || [];
      for (const fn of list) fn(event);
      return !event.defaultPrevented;
    },
    focus() {
      if (!this.disabled) ownerDocument.activeElement = this;
    },
    click() {
      if (this.disabled) return;
      this.dispatchEvent({ type: 'click' });
    },
  };
  return node;
}

function walk(root, pred, out = []) {
  if (!root) return out;
  if (pred(root)) out.push(root);
  for (const child of root.children || []) walk(child, pred, out);
  return out;
}

function byAttr(root, attr, value) {
  return walk(root, (n) => (value === undefined ? n.hasAttribute(attr) : n.getAttribute(attr) === value));
}

function byTag(root, tag) {
  const upper = tag.toUpperCase();
  return walk(root, (n) => n.tagName === upper);
}

function jsonResponse(status, body) {
  return new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } });
}
// The status arrives and the body behind it doesn't.
const cutResponse = () => new Response(new ReadableStream({ start(c) { c.error(new TypeError('network error')); } }), { status: 200 });
const noAnswer = () => { throw new TypeError('Failed to fetch'); };

let pinRanOut = false;

function makeHarness(fetchImpl) {
  const calls = [];
  const timers = new Map();
  let nextTimerId = 1;
  const heard = new Map();
  const listen = (type, fn) => heard.set(type, [...(heard.get(type) || []), fn]);
  const fire = (type, listeners = heard) => (listeners.get(type) || []).forEach((fn) => fn({ type }));
  const doc = {
    documentElement: { lang: 'en-US' },
    hidden: false,
    addEventListener: listen,
    createElement(tag) {
      return createElement(tag, doc);
    },
  };
  doc.body = createElement('body', doc);
  doc.activeElement = doc.body;
  const root = createElement('section', doc);
  root.contains = (target) => walk(root, (node) => node === target).length > 0;
  root.querySelector = (selector) => {
    if (selector === '[data-tp-action="back"]') return byAttr(root, 'data-tp-action', 'back')[0] || null;
    if (selector === 'summary' || selector === 'details') return byTag(root, selector)[0] || null;
    assert.strictEqual(selector, 'input[name="takeout-photos-range"]:checked');
    return byTag(root, 'input').find((el) => el.checked) || null;
  };
  // The shell's own short waits pass at once; its limits come when a case says so.
  const limits = new Set();
  let ahead = 0;
  const soon = (fn, ms) => {
    if (ms <= 5000) return setImmediate(fn);
    limits.add(fn);
    return fn;
  };
  const notices = [];
  const ctx = {
    view: 'import',
    disposed: false,
    _disposeFns: [],
    onDispose(fn) {
      this._disposeFns.push(fn);
    },
    dispose() {
      this.disposed = true;
      for (const fn of this._disposeFns) fn();
    },
    onReturn(fn) {
      const stop = context.window.solContinuity.onReturn(fn);
      this._disposeFns.push(stop);
      return stop;
    },
    read: (url, options) => context.window.apiJson(url, options),
    fetch(url, init) {
      calls.push({
        url,
        method: (init && init.method) || 'GET',
        body: init && init.body ? JSON.parse(init.body) : null,
      });
      return fetchImpl(url, { method: 'GET', ...init }, calls.length);
    },
    setTimeout: soon,
    clearTimeout: (id) => limits.delete(id) || clearImmediate(id),
    visibleInterval(fn, ms) {
      const id = nextTimerId++;
      const start = () => timers.set(id, { fn, ms });
      const pause = () => timers.delete(id);
      const stopReturn = context.window.solContinuity.onReturn(() => { start(); return fn(); }, { onRest: pause });
      if (!context.window.solContinuity.resting()) start();
      const stop = () => { stopReturn(); pause(); };
      this._disposeFns.push(stop);
      return stop;
    },
  };
  const context = journalContext({
    document: doc,
    console,
    URL,
    Intl,
    Date: class extends Date { static now() { return Date.now() + ahead; } },
    AppServices: { notifications: { show(notice) { notices.push(notice); } } },
    setTimeout: soon,
    clearTimeout: ctx.clearTimeout,
    URLSearchParams, AbortController, AbortSignal, DOMException, Headers, Response, performance,
    crypto: require('node:crypto').webcrypto,
    location: { pathname: '/app/import/', href: 'http://localhost/app/import/', origin: 'http://localhost' },
    sessionStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    addEventListener: listen,
    fetch: (url, init) => ctx.fetch(url, init),
    appEvents: { linkLost: () => false, onLink: () => () => {}, verify: async () => true },
    solRouter: { moves: [], navigate(url) { this.moves.push(url); return true; } },
    SolQuestion: { asked: 0, yes: null, async ask() { this.asked += 1; return this.yes; } },
    logError(error) { throw error; },
  });
  for (const name of ['api.js', 'store.js', 'continuity.js', 'writes.js']) {
    vm.runInContext(fs.readFileSync(path.join(crateDir, '../solstone-core-convey-shell/assets/static', name), 'utf8'), context, { filename: name });
  }
  const shellHears = new Map(heard);
  vm.runInContext(reviewSource, context);
  const api = context.window.TakeoutPhotosReview;
  const i18n = context.window.JournalI18n;
  assert.ok(api, 'TakeoutPhotosReview attaches to window');

  async function flush() {
    for (let i = 0; i < 40; i += 1) {
      await new Promise((resolve) => setImmediate(resolve));
    }
  }

  return {
    api,
    window: context.window,
    i18n,
    doc,
    root,
    ctx,
    calls,
    timers,
    notices,
    flush,
    // As the shell does it. "lock now" is told twice. When the PIN's time runs
    // out the page hears only that a PIN is needed; its own scripts rest anyway.
    async lock() {
      context.window.solDashboardLock = { covered: true };
      fire('sol-dashboard-pin-needed');
      fire('sol-dashboard-lock-engaged', pinRanOut ? shellHears : heard);
      context.window.SolWrites.lock();
      await flush();
    },
    async unlock() {
      context.window.solDashboardLock.covered = false;
      fire('sol-dashboard-unlocked');
      await flush();
    },
    // Another tab for a while.
    async away(hidden) {
      doc.hidden = hidden;
      fire('visibilitychange');
      await flush();
    },
    async passLimit() {
      ahead += 61000;
      for (const fn of [...limits]) if (limits.delete(fn)) fn();
      await flush();
    },
    async fireNextTimer() {
      const next = timers.entries().next();
      assert.ok(!next.done, 'expected a scheduled timer');
      const [, entry] = next.value;
      entry.fn();
      await flush();
    },
  };
}

function sampleSelectionReady(overrides = {}) {
  return Object.assign({
    kind: 'selection_ready',
    review_id: VALID_REVIEW_ID,
    run_id: 'run-1',
    device_name: 'Desk Mac',
    selected_range: 'all',
    range_options: [
      { id: 'all', selected_photos: 120, earliest_date: '2019-04-12' },
      { id: '1y', selected_photos: 42, earliest_date: '2025-12-15' },
      { id: '6m', selected_photos: 18, earliest_date: '2026-06-20' },
      { id: '30d', selected_photos: 0, earliest_date: null },
    ],
    selected_count: 120,
    days_count: 34,
    scanned_total: 410,
    earliest_date: '2019-04-12',
    latest_date: '2026-11-01',
    locally_collapsed_copies: 6,
    unsupported_format_items: 2,
    unreadable_items: 1,
    has_tgz: true,
    thinking_not_set_up: true,
    can_confirm: true,
    left_out: {
      total: 290,
      outside_range: 0,
      locally_collapsed_copies: 6,
      near_duplicates: 14,
      busy_moments: 8,
      shared_photos: 5,
      screenshots: 20,
      rejected: 11,
      undated: 3,
      ambiguous: 4,
      uncertain: 7,
      videos: 19,
      noise: 9,
      unsupported_format: 2,
      unreadable: 1,
      unreadable_sidecars: 12,
      future_bucket: 5,
    },
  }, overrides);
}

(async () => {
  let cases = 0;

  // 1. Bare / malformed review_id: zero bare active-scan fallback, zero network calls.
  {
    const h = makeHarness(async () => {
      throw new Error('must not fetch without valid 64-hex review_id');
    });
    h.api.mount(h.root, { hash: 'takeout-photos', ctx: h.ctx });
    await h.flush();
    assert.strictEqual(h.root.getAttribute('data-tp-view'), 'idle');
    assert.strictEqual(h.calls.length, 0);

    for (const bad of ['takeout-photos/abc', `takeout-photos/${'A'.repeat(64)}`, 'takeout-photos/../secret']) {
      h.api.mount(h.root, { hash: bad, ctx: h.ctx });
      await h.flush();
      assert.strictEqual(h.root.getAttribute('data-tp-view'), 'stale_link', `bad hash ${bad} renders stale_link`);
      assert.strictEqual(h.calls.length, 0);
    }
    cases += 1;
  }

  // 2. Date-range chooser flow: all -> 30d (0 photos, confirm disabled) -> 1y (rotated run_id) -> confirm.
  {
    const h = makeHarness(async (url, init) => {
      if (!init || init.method === 'GET') {
        assert.strictEqual(url, `/app/import/api/takeout-photos/review?review_id=${VALID_REVIEW_ID}`);
        return jsonResponse(200, sampleSelectionReady());
      }
      const body = JSON.parse(init.body);
      if (body.action === 'select_range' && body.range === '30d') {
        assert.strictEqual(body.run_id, 'run-1');
        return jsonResponse(200, sampleSelectionReady({
          run_id: 'run-2',
          selected_range: '30d',
          selected_count: 0,
          days_count: 0,
          earliest_date: null,
          latest_date: null,
          can_confirm: false,
          left_out: { total: 410, outside_range: 120 },
        }));
      }
      if (body.action === 'select_range' && body.range === '1y') {
        assert.strictEqual(body.run_id, 'run-2');
        return jsonResponse(200, sampleSelectionReady({
          run_id: 'run-3',
          selected_range: '1y',
          selected_count: 42,
          days_count: 15,
          earliest_date: '2025-12-15',
          latest_date: '2026-11-01',
          can_confirm: true,
          left_out: { total: 368, outside_range: 78 },
        }));
      }
      if (body.action === 'confirm_import') {
        assert.strictEqual(body.run_id, 'run-3', 'must confirm with latest rotated run_id');
        return jsonResponse(200, {
          kind: 'confirmed',
          review_id: VALID_REVIEW_ID,
          device_name: 'Desk Mac',
          import_id: '20261211_140000',
        });
      }
      throw new Error(`unexpected POST: ${JSON.stringify(body)}`);
    });

    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    assert.strictEqual(h.root.getAttribute('data-tp-view'), 'selection_ready');
    assert.strictEqual(byAttr(h.root, 'data-tp-range').length, 4);
    assert.strictEqual(byAttr(h.root, 'data-tp-unit').length, 4);
    assert.ok(!/[$€£]/.test(h.root.textContent), 'processing units never display money');
    assert.strictEqual(byAttr(h.root, 'data-tp-tgz').length, 1);

    // Select 30d -> empty range disables confirm and stays in selection_ready.
    const row30d = byAttr(h.root, 'data-tp-range', '30d')[0];
    byTag(row30d, 'input')[0].dispatchEvent({ type: 'change' });
    await h.flush();
    assert.strictEqual(h.root.getAttribute('data-tp-view'), 'selection_ready');
    assert.strictEqual(byAttr(h.root, 'data-tp-empty-range').length, 1);
    assert.strictEqual(byAttr(h.root, 'data-tp-units').length, 0);
    const confirmEmpty = byAttr(h.root, 'data-tp-action', 'confirm')[0];
    assert.strictEqual(confirmEmpty.disabled, true, 'zero-in-range disables confirm');

    // Select 1y -> non-empty re-enables confirm with rotated run_id.
    const row1y = byAttr(h.root, 'data-tp-range', '1y')[0];
    byTag(row1y, 'input')[0].dispatchEvent({ type: 'change' });
    await h.flush();
    assert.strictEqual(byAttr(h.root, 'data-tp-empty-range').length, 0);
    assert.strictEqual(byAttr(h.root, 'data-tp-units').length, 1);
    const confirmReady = byAttr(h.root, 'data-tp-action', 'confirm')[0];
    assert.strictEqual(confirmReady.disabled, false);

    // Confirm uses run-3 and transitions to confirmed.
    confirmReady.click();
    await h.flush();
    assert.strictEqual(h.root.getAttribute('data-tp-view'), 'confirmed');
    const viewLink = byAttr(h.root, 'data-tp-action', 'view-import')[0];
    assert.strictEqual(viewLink.getAttribute('href'), '/app/import/20261211_140000');
    cases += 1;
  }

  // 3. In-flight busy lock disables radios + confirm + cancel until response settles.
  {
    let resolvePost;
    const h = makeHarness(async (_url, init) => {
      if (!init || init.method === 'GET') return jsonResponse(200, sampleSelectionReady());
      return new Promise((resolve) => { resolvePost = resolve; });
    });
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();

    const row6m = byAttr(h.root, 'data-tp-range', '6m')[0];
    const radio6m = byTag(row6m, 'input')[0];
    radio6m.focus();
    radio6m.dispatchEvent({ type: 'change' });
    // Immediately after dispatching POST: busy must disable all radios, confirm, cancel.
    assert.strictEqual(byAttr(h.root, 'data-tp-action', 'confirm')[0].disabled, true);
    assert.strictEqual(byAttr(h.root, 'data-tp-action', 'cancel')[0].disabled, true);
    for (const radio of byTag(h.root, 'input')) {
      assert.strictEqual(radio.disabled, true, 'radios disabled while POST in flight');
    }
    // Second click while busy does not send another request.
    byAttr(h.root, 'data-tp-action', 'confirm')[0].click();
    assert.strictEqual(h.calls.length, 2);

    resolvePost(jsonResponse(200, sampleSelectionReady({ run_id: 'run-2', selected_range: '6m', selected_count: 18 })));
    await h.flush();
    assert.strictEqual(byAttr(h.root, 'data-tp-action', 'confirm')[0].disabled, false);
    assert.ok(h.doc.activeElement === byTag(byAttr(h.root, 'data-tp-range', '6m')[0], 'input')[0]);

    const radio1y = byTag(byAttr(h.root, 'data-tp-range', '1y')[0], 'input')[0];
    radio1y.focus();
    radio1y.dispatchEvent({ type: 'change' });
    const elsewhere = h.doc.createElement('button');
    elsewhere.focus();
    resolvePost(jsonResponse(200, sampleSelectionReady({ run_id: 'run-3', selected_range: '1y' })));
    await h.flush();
    assert.ok(h.doc.activeElement === elsewhere, 'leave focus where the owner moved it');

    for (const selector of ['[data-tp-action="back"]', 'summary']) {
      const radio = byTag(byAttr(h.root, 'data-tp-range', '6m')[0], 'input')[0];
      radio.focus();
      radio.dispatchEvent({ type: 'change' });
      h.root.querySelector(selector).focus();
      h.root.querySelector('details').open = true;
      resolvePost(jsonResponse(503, { error: 'busy' }));
      await h.flush();
      assert.ok(h.doc.activeElement === h.root.querySelector(selector));
      assert.strictEqual(h.root.querySelector('details').open, true);
    }
    cases += 1;
  }

  // 4. Non-409 POST error re-enables controls, keeps range, shows inline alert.
  {
    const h = makeHarness(async (_url, init) => {
      if (!init || init.method === 'GET') return jsonResponse(200, sampleSelectionReady());
      return jsonResponse(503, { error: 'busy' });
    });
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    byTag(byAttr(h.root, 'data-tp-range', '1y')[0], 'input')[0].dispatchEvent({ type: 'change' });
    await h.flush();
    assert.strictEqual(h.root.getAttribute('data-tp-view'), 'selection_ready');
    assert.strictEqual(byAttr(h.root, 'data-tp-notice', 'error').length, 1);
    assert.strictEqual(byAttr(h.root, 'data-tp-action', 'confirm')[0].disabled, false);
    cases += 1;
  }

  // 5. 409 stale refresh: (a) rotated selection_ready shows stale notice; (b) desktop cancel -> idle -> stale_link.
  {
    let getCount = 0;
    const h = makeHarness(async (_url, init) => {
      if (!init || init.method === 'GET') {
        getCount += 1;
        return jsonResponse(200, sampleSelectionReady({ run_id: getCount === 1 ? 'run-1' : 'run-99', selected_count: getCount === 1 ? 120 : 55 }));
      }
      return jsonResponse(409, { error: 'stale_run_id' });
    });
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    byAttr(h.root, 'data-tp-action', 'confirm')[0].click();
    await h.flush();
    assert.strictEqual(getCount, 2, '409 triggers auto-re-GET');
    assert.strictEqual(h.root.getAttribute('data-tp-view'), 'selection_ready');
    assert.strictEqual(byAttr(h.root, 'data-tp-notice', 'stale').length, 1);

    // Subcase 5b: desktop cancelled -> 409 -> GET returns idle -> stale_link (never silently adopts another scan).
    let getCountB = 0;
    const h2 = makeHarness(async (_url, init) => {
      if (!init || init.method === 'GET') {
        getCountB += 1;
        return jsonResponse(200, getCountB === 1 ? sampleSelectionReady() : { kind: 'idle' });
      }
      return jsonResponse(409, { error: 'stale' });
    });
    h2.api.mount(h2.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h2.ctx });
    await h2.flush();
    byAttr(h2.root, 'data-tp-action', 'confirm')[0].click();
    await h2.flush();
    assert.strictEqual(h2.root.getAttribute('data-tp-view'), 'stale_link');
    cases += 1;
  }

  // 6. Refresh on confirmed (import_id null -> bounded polling -> import_id arrives -> onOpenImport).
  {
    let polls = 0;
    let openedId = null;
    const h = makeHarness(async () => {
      polls += 1;
      return jsonResponse(200, {
        kind: 'confirmed',
        review_id: VALID_REVIEW_ID,
        device_name: 'Desk Mac',
        import_id: polls >= 2 ? '20261211_153000' : null,
      });
    });
    h.api.mount(h.root, {
      hash: `takeout-photos/${VALID_REVIEW_ID}`,
      ctx: h.ctx,
      onOpenImport: (id) => { openedId = id; },
    });
    await h.flush();
    assert.strictEqual(h.root.getAttribute('data-tp-view'), 'confirmed');
    assert.strictEqual(byAttr(h.root, 'data-tp-waiting-claim').length, 1);
    assert.strictEqual(byAttr(h.root, 'data-tp-action', 'view-import').length, 0);
    assert.strictEqual(h.timers.size, 1, 'schedules poll while import_id is null');

    await h.fireNextTimer();
    assert.strictEqual(polls, 2);
    assert.strictEqual(byAttr(h.root, 'data-tp-waiting-claim').length, 0);
    assert.strictEqual(h.timers.size, 0, 'stops polling once import_id is present');
    const viewBtn = byAttr(h.root, 'data-tp-action', 'view-import')[0];
    viewBtn.click();
    assert.strictEqual(openedId, '20261211_153000');
    cases += 1;
  }

  // 7. Resuming: (a) 1 pinned option hides chooser + shows remaining work; (b) lost-ack remaining_count=0 uses finish heading & button.
  {
    const h = makeHarness(async () => jsonResponse(200, sampleSelectionReady({
      resuming: true,
      selected_range: '1y',
      range_options: [{ id: '1y', selected_photos: 50, earliest_date: '2025-12-15' }],
      selected_count: 50,
      remaining_count: 14,
      days_count: 6,
      received_count: 30,
      matched_on_receipt: 4,
      suppressed_at_receipt: 1,
      left_out_at_receipt: 1,
      can_confirm: true,
    })));
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    assert.strictEqual(byAttr(h.root, 'data-tp-range-chooser').length, 0, 'single pinned option hides chooser');
    assert.strictEqual(byAttr(h.root, 'data-tp-pinned-range', '1y').length, 1);
    assert.strictEqual(byAttr(h.root, 'data-tp-recap').length, 4);
    assert.strictEqual(byAttr(h.root, 'data-tp-units').length, 1);
    assert.strictEqual(
      byAttr(h.root, 'data-tp-unit', 'photos')[0].textContent,
      h.i18n.render('journal.window.import.takeoutphotos.units.photos', [['quantity', 14], ['display', '14']]),
      'resuming units use remaining_count, not total selected_count',
    );

    // Lost-ack resume: remaining_count=0, can_confirm=true.
    const h2 = makeHarness(async () => jsonResponse(200, sampleSelectionReady({
      resuming: true,
      selected_range: 'all',
      range_options: [{ id: 'all', selected_photos: 50, earliest_date: '2020-01-01' }],
      selected_count: 50,
      remaining_count: 0,
      days_count: 0,
      received_count: 50,
      can_confirm: true,
    })));
    h2.api.mount(h2.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h2.ctx });
    await h2.flush();
    assert.strictEqual(byAttr(h2.root, 'data-tp-lost-ack').length, 1);
    assert.strictEqual(byAttr(h2.root, 'data-tp-units').length, 0);
    assert.strictEqual(
      byTag(h2.root, 'h2')[0].textContent,
      h2.i18n.render('journal.window.import.takeoutphotos.heading.finish'),
    );
    const finishBtn = byAttr(h2.root, 'data-tp-action', 'confirm')[0];
    assert.strictEqual(finishBtn.disabled, false, 'lost-ack finish button stays enabled');
    assert.strictEqual(
      finishBtn.textContent,
      h2.i18n.render('journal.window.import.takeoutphotos.action.finish'),
    );
    cases += 1;
  }

  // 8. can_cancel default true + explicit false + cancel_run -> cancelled.
  {
    const h = makeHarness(async (_url, init) => {
      if (!init || init.method === 'GET') {
        const payload = sampleSelectionReady();
        delete payload.can_cancel;
        return jsonResponse(200, payload);
      }
      const body = JSON.parse(init.body);
      assert.strictEqual(body.action, 'cancel_run');
      return jsonResponse(200, { kind: 'cancelled', received_count: 3, matched_on_receipt: 1 });
    });
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    const cancelBtn = byAttr(h.root, 'data-tp-action', 'cancel')[0];
    assert.ok(cancelBtn, 'omitted can_cancel defaults to true');
    cancelBtn.click();
    await h.flush();
    assert.strictEqual(h.root.getAttribute('data-tp-view'), 'cancelled');
    assert.strictEqual(byAttr(h.root, 'data-tp-recap').length, 2);

    const hNoCancel = makeHarness(async () => jsonResponse(200, sampleSelectionReady({ can_cancel: false })));
    hNoCancel.api.mount(hNoCancel.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: hNoCancel.ctx });
    await hNoCancel.flush();
    assert.strictEqual(byAttr(hNoCancel.root, 'data-tp-action', 'cancel').length, 0);
    cases += 1;
  }

  // 9. left_out buckets: includes outside_range/ambiguous/uncertain/videos/noise + unknown catch-all, excludes unreadable_sidecars.
  {
    const h = makeHarness(async () => jsonResponse(200, sampleSelectionReady({
      left_out: {
        total: 80,
        outside_range: 10,
        ambiguous: 4,
        uncertain: 7,
        videos: 19,
        noise: 9,
        screenshots: 0,
        unreadable_sidecars: 12,
        some_new_reason: 5,
      },
    })));
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    const rowKeys = byAttr(h.root, 'data-tp-leftout-key').map((n) => n.getAttribute('data-tp-leftout-key'));
    assert.deepStrictEqual(rowKeys, ['outside_range', 'ambiguous', 'uncertain', 'videos', 'noise', 'other']);
    cases += 1;
  }

  // 10. Older journal (404 / 501) renders unavailable (distinct from idle and stale_link).
  {
    for (const status of [404, 501]) {
      const h = makeHarness(async () => jsonResponse(status, {}));
      h.api.mount(h.root, { hash: `takeout-photos/${OTHER_REVIEW_ID}`, ctx: h.ctx });
      await h.flush();
      assert.strictEqual(h.root.getAttribute('data-tp-view'), 'unavailable', `HTTP ${status} renders unavailable`);
    }
    cases += 1;
  }

  // 11. XSS protection: untrusted device_name renders strictly as textContent (zero child tags).
  {
    const hostile = '<img src=x onerror=alert(1)> & "Office"';
    const h = makeHarness(async () => jsonResponse(200, sampleSelectionReady({ device_name: hostile })));
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    const devNode = byAttr(h.root, 'data-tp-device')[0];
    assert.ok(devNode.textContent.includes(hostile), 'literal hostile device name preserved as text');
    assert.strictEqual(byTag(h.root, 'img').length, 0, 'zero injected HTML elements');
    cases += 1;
  }

  // 12. View disposal mid-flight causes zero DOM writes and clears scheduled timers.
  {
    let resolveGet;
    const h = makeHarness(async () => new Promise((resolve) => { resolveGet = resolve; }));
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    assert.strictEqual(h.root.getAttribute('data-tp-view'), 'loading');
    h.ctx.dispose();
    resolveGet(jsonResponse(200, sampleSelectionReady()));
    await h.flush();
    assert.strictEqual(h.root.getAttribute('data-tp-view'), 'loading', 'disposed view never writes DOM after settle');
    assert.strictEqual(h.timers.size, 0);
    cases += 1;
  }

  // 13. Expired 410 Gone renders stale_link; confirmed poll seeing idle keeps confirmed and stops polling.
  {
    const hGet410 = makeHarness(async () => jsonResponse(410, { error: 'expired' }));
    hGet410.api.mount(hGet410.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: hGet410.ctx });
    await hGet410.flush();
    assert.strictEqual(hGet410.root.getAttribute('data-tp-view'), 'stale_link', 'GET 410 renders stale_link');

    const hPost410 = makeHarness(async (_url, init) => {
      if (!init || init.method === 'GET') return jsonResponse(200, sampleSelectionReady());
      return jsonResponse(410, { error: 'expired' });
    });
    hPost410.api.mount(hPost410.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: hPost410.ctx });
    await hPost410.flush();
    byAttr(hPost410.root, 'data-tp-action', 'confirm')[0].click();
    await hPost410.flush();
    assert.strictEqual(hPost410.root.getAttribute('data-tp-view'), 'stale_link', 'POST 410 renders stale_link');

    let pollStep = 0;
    const hFastFinish = makeHarness(async () => {
      pollStep += 1;
      if (pollStep === 1) {
        return jsonResponse(200, {
          kind: 'confirmed',
          review_id: VALID_REVIEW_ID,
          device_name: 'Desk Mac',
          import_id: null,
        });
      }
      return jsonResponse(200, { kind: 'idle' });
    });
    hFastFinish.api.mount(hFastFinish.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: hFastFinish.ctx });
    await hFastFinish.flush();
    assert.strictEqual(hFastFinish.root.getAttribute('data-tp-view'), 'confirmed');
    assert.strictEqual(byAttr(hFastFinish.root, 'data-tp-waiting-claim').length, 1);
    await hFastFinish.fireNextTimer();
    assert.strictEqual(hFastFinish.root.getAttribute('data-tp-view'), 'confirmed', 'fast-finishing run keeps confirmed view');
    assert.strictEqual(byAttr(hFastFinish.root, 'data-tp-waiting-claim').length, 0, 'waiting-claim note clears once polling stops');
    assert.strictEqual(hFastFinish.timers.size, 0, 'polling stops on idle after confirmed');
    cases += 1;
  }

  // 14. A change whose reply is lost is drawn as the journal has it, and sent once.
  const changes = [
    { press: (h) => byAttr(h.root, 'data-tp-action', 'confirm')[0].click(), after: { kind: 'confirmed', review_id: VALID_REVIEW_ID, import_id: '20261211_140000' }, view: 'confirmed' },
    { press: (h) => byAttr(h.root, 'data-tp-action', 'cancel')[0].click(), after: { kind: 'cancelled', review_id: VALID_REVIEW_ID }, view: 'cancelled' },
    {
      press: (h) => byTag(byAttr(h.root, 'data-tp-range', '1y')[0], 'input')[0].dispatchEvent({ type: 'change' }),
      after: sampleSelectionReady({ run_id: 'run-2', selected_range: '1y', selected_count: 42 }), view: 'selection_ready',
    },
  ];
  const lostReplies = { 'a 500': () => jsonResponse(500, { error: 'boom' }), 'a cut body': cutResponse, 'no answer': noAnswer };
  for (const { press, after, view } of changes) {
    for (const [name, reply] of Object.entries(lostReplies)) {
      let kept = sampleSelectionReady();
      const h = makeHarness(async (_url, init) => {
        if (init.method === 'GET') return jsonResponse(200, kept);
        kept = after;
        return reply();
      });
      h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
      await h.flush();
      press(h);
      await h.flush();
      assert.strictEqual(h.root.getAttribute('data-tp-view'), view, `${view} after ${name}`);
      assert.strictEqual(byAttr(h.root, 'data-tp-notice', 'error').length, 0, `${view} after ${name}: no error`);
      if (view === 'selection_ready') assert.strictEqual(byTag(byAttr(h.root, 'data-tp-range', '1y')[0], 'input')[0].checked, true);
      assert.strictEqual(h.calls.filter((c) => c.method === 'POST').length, 1);
      cases += 1;
    }
  }

  // 15. One that never landed says so, leaves the review usable, and asks before it goes again.
  {
    const h = makeHarness(async (_url, init) => (init?.method === 'POST' ? noAnswer() : jsonResponse(200, sampleSelectionReady())));
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    byAttr(h.root, 'data-tp-action', 'confirm')[0].click();
    await h.flush();
    assert.strictEqual(byAttr(h.root, 'data-tp-notice', 'error')[0].textContent, h.window.SolWrites.unsettledText('unconfirmed'));
    assert.strictEqual(byAttr(h.root, 'data-tp-action', 'confirm')[0].disabled, false);
    byAttr(h.root, 'data-tp-action', 'confirm')[0].click();
    await h.flush();
    assert.strictEqual(h.window.SolQuestion.asked, 1);
    assert.strictEqual(h.calls.filter((c) => c.method === 'POST').length, 1);
    cases += 1;
  }

  const confirm = (h) => byAttr(h.root, 'data-tp-action', 'confirm')[0].click();
  const errorSaid = (h) => byAttr(h.root, 'data-tp-notice', 'error')[0]?.textContent || '';
  const confirmed = (extra) => ({ kind: 'confirmed', review_id: VALID_REVIEW_ID, import_id: '20261211_140000', ...extra });

  // An answer that comes after the owner was told that nobody knows.
  for (const [status, body] of [[200, confirmed()], [400, { error: 'x' }]]) {
    let answer;
    const h = makeHarness(async (_url, init) => (init.method === 'POST'
      ? new Promise((resolve) => { answer = () => resolve(jsonResponse(status, body)); })
      : jsonResponse(200, sampleSelectionReady())));
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    confirm(h);
    await h.passLimit();
    const doubt = h.window.SolWrites.unsettledText('unconfirmed');
    assert.strictEqual(errorSaid(h), doubt);
    answer();
    await h.flush();
    assert.strictEqual(h.root.getAttribute('data-tp-view'), status === 200 ? 'confirmed' : 'selection_ready');
    assert.strictEqual(errorSaid(h), status === 200 ? '' : h.i18n.render('journal.window.import.takeoutphotos.updateerror'));
    assert.strictEqual(h.timers.size, 0, 'and nothing is looked for any more');
    cases += 1;
  }

  // One that lands with nobody to say so is found, and followed like any other.
  {
    let kept = () => jsonResponse(200, sampleSelectionReady());
    const h = makeHarness(async (_url, init) => (init.method === 'POST' ? noAnswer() : kept()));
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    confirm(h);
    await h.flush();
    const doubt = errorSaid(h);
    assert.ok(doubt !== '');
    kept = noAnswer;
    await h.fireNextTimer();
    kept = () => jsonResponse(200, sampleSelectionReady());
    await h.fireNextTimer();
    assert.strictEqual(errorSaid(h), doubt, 'it stays said while no read shows it');
    // Another press that isn't sent leaves the first one open.
    h.window.appEvents.linkLost = () => true;
    byTag(byAttr(h.root, 'data-tp-range', '1y')[0], 'input')[0].dispatchEvent({ type: 'change' });
    await h.flush();
    assert.strictEqual(errorSaid(h), h.window.SolWrites.unsettledText('not_sent'));
    h.window.appEvents.linkLost = () => false;
    kept = () => jsonResponse(200, confirmed({ import_id: null }));
    await h.fireNextTimer();
    assert.strictEqual(h.root.getAttribute('data-tp-view'), 'confirmed');
    kept = () => jsonResponse(200, confirmed());
    await h.fireNextTimer();
    assert.strictEqual(byAttr(h.root, 'data-tp-action', 'view-import').length, 1);
    assert.strictEqual(h.timers.size, 0);
    assert.strictEqual(h.calls.filter((c) => c.method === 'POST').length, 1);
    cases += 1;
  }

  // Leaving the review ends the looking.
  {
    const h = makeHarness(async (_url, init) => (init.method === 'POST' ? noAnswer() : jsonResponse(200, sampleSelectionReady())));
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    confirm(h);
    await h.flush();
    assert.strictEqual(h.timers.size, 1);
    h.api.unmount();
    assert.strictEqual(h.timers.size, 0);
    cases += 1;
  }

  // An owner who has gone back to the sources is still told what wasn't done.
  for (const [reply, text] of [[noAnswer, (h) => h.window.SolWrites.unsettledText('unconfirmed')],
    [() => jsonResponse(400, { error: 'x' }), (h) => h.i18n.render('journal.window.import.takeoutphotos.updateerror')],
    [() => jsonResponse(200, confirmed()), () => undefined]]) {
    let answer;
    const h = makeHarness(async (_url, init) => {
      if (init.method === 'POST') await new Promise((resolve) => { answer = resolve; });
      return init.method === 'POST' ? reply() : jsonResponse(200, sampleSelectionReady());
    });
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    confirm(h);
    h.api.unmount();
    answer();
    await h.flush();
    assert.strictEqual(h.notices[0]?.title, text(h));
    assert.strictEqual(h.timers.size, 0);
    cases += 1;
  }

  // Back, where the page gave no way of its own, is a move the router makes.
  {
    const h = makeHarness(async () => jsonResponse(410, { error: 'expired' }));
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    byAttr(h.root, 'data-tp-action', 'back-btn')[0].click();
    assert.strictEqual(h.window.solRouter.moves.join(), '/app/import/');
    cases += 1;
  }

  // 16. Reads that got no answer never end the wait for the import's id.
  {
    let reply = () => jsonResponse(200, { kind: 'confirmed', review_id: VALID_REVIEW_ID, import_id: null });
    const h = makeHarness(async () => reply());
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    reply = () => jsonResponse(504, { error: 'gateway' });
    for (let i = 0; i < 70; i += 1) await h.fireNextTimer();
    assert.strictEqual(byAttr(h.root, 'data-tp-waiting-claim').length, 1);
    reply = () => jsonResponse(200, { kind: 'confirmed', review_id: VALID_REVIEW_ID, import_id: '20261211_153000' });
    await h.fireNextTimer();
    assert.strictEqual(byAttr(h.root, 'data-tp-action', 'view-import').length, 1);
    assert.strictEqual(h.timers.size, 0);
    cases += 1;
  }

  // 17. A lock, over every press the review has: "lock now", and a PIN whose
  // time ran out.
  const presses = [
    ['confirm', (h) => byAttr(h.root, 'data-tp-action', 'confirm')[0].click(), { kind: 'confirmed', import_id: '20261211_153000' }, 'confirmed'],
    ['cancel', (h) => byAttr(h.root, 'data-tp-action', 'cancel')[0].click(), { kind: 'cancelled' }, 'cancelled'],
    ['range', (h) => {
      const radio = byTag(h.root, 'input').find((input) => input.getAttribute('value') === '1y');
      radio.checked = true;
      radio.dispatchEvent({ type: 'change' });
    }, sampleSelectionReady({ run_id: 'run-2', selected_range: '1y', selected_count: 42 }), 'selection_ready'],
  ];
  // A journal whose answer to a press waits until the case lets it go.
  const heldJournal = async () => {
    const j = { now: sampleSelectionReady(), answer: null };
    j.h = makeHarness((url, init) => (init.method === 'GET' ? Promise.resolve(typeof j.now === 'number' ? jsonResponse(j.now, {}) : jsonResponse(200, j.now))
      : new Promise((resolve, reject) => {
        j.answer = (status, body) => resolve(jsonResponse(status, body));
        j.lose = () => reject(new TypeError('Failed to fetch'));
      })));
    j.reads = () => j.h.calls.filter((call) => call.method === 'GET').length;
    j.sent = () => j.h.calls.filter((call) => call.method === 'POST').length;
    j.error = () => byAttr(j.h.root, 'data-tp-notice', 'error').map((node) => node.textContent).join();
    j.view = () => j.h.root.getAttribute('data-tp-view');
    j.range = () => byAttr(j.h.root, 'data-tp-range').find((row) => row.className.includes('is-selected'))?.getAttribute('data-tp-range');
    j.h.api.mount(j.h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: j.h.ctx });
    await j.h.flush();
    return j;
  };
  for (pinRanOut of [false, true]) for (const [name, press, made, view] of presses) {
    const drawn = (j) => j.view() === view && (name !== 'range' || j.range() === '1y');
    // Nothing out: one read, and the next press works.
    {
      const j = await heldJournal();
      byTag(j.h.root, 'details')[0].open = true;
      await j.h.lock();
      j.now = sampleSelectionReady({ selected_count: 121 });
      const before = j.reads();
      await j.h.unlock();
      assert.strictEqual(j.reads() - before, 1, `${name}: one read after the unlock`);
      assert.ok(byAttr(j.h.root, 'data-tp-summary')[0].textContent.includes('121'), `${name}: the review is current`);
      assert.strictEqual(byTag(j.h.root, 'details')[0].open, true, `${name}: what was open still is`);
      press(j.h);
      await j.h.flush();
      j.answer(200, made);
      await j.h.flush();
      assert.ok(drawn(j), `${name}: the next press works`);
      cases += 1;
    }
    // Made, and the answer is lost behind the lock or comes there.
    for (const answered of [false, true]) {
      const j = await heldJournal();
      press(j.h);
      await j.h.flush();
      await j.h.lock();
      j.now = made;
      if (answered) j.answer(200, made);
      await j.h.flush();
      assert.strictEqual(j.view(), 'selection_ready', `${name}: nothing is drawn behind the lock`);
      const before = j.reads();
      await j.h.unlock();
      assert.strictEqual(j.reads() - before, 1, `${name}: one read after the unlock`);
      assert.ok(drawn(j), `${name}: shown as done`);
      assert.strictEqual(j.error(), '');
      assert.strictEqual(j.sent(), 1, `${name}: sent once`);
      cases += 1;
    }
    // It lands after the unlock.
    {
      const j = await heldJournal();
      press(j.h);
      await j.h.flush();
      await j.h.lock();
      await j.h.unlock();
      const unconfirmed = j.h.window.SolWrites.unsettledText('unconfirmed');
      assert.strictEqual(j.error(), unconfirmed, `${name}: nobody knows yet`);
      assert.strictEqual(byAttr(j.h.root, 'data-tp-action', 'cancel')[0].disabled, false, `${name}: the controls are free`);
      j.now = made;
      j.answer(200, made);
      await j.h.flush();
      assert.strictEqual(j.error(), unconfirmed, `${name}: the late answer tells nothing`);
      await j.h.away(true);
      const before = j.reads();
      await j.h.away(false);
      assert.strictEqual(j.reads() - before, 1, `${name}: one read on the next return`);
      assert.ok(drawn(j), `${name}: the next return shows it`);
      assert.strictEqual(j.error(), '');
      assert.strictEqual(j.h.timers.size, 0, `${name}: nothing is looked for any more`);
      assert.strictEqual(j.sent(), 1);
      cases += 1;
    }
    // A return with the press still out waits for it, and leaves what it said.
    {
      const j = await heldJournal();
      press(j.h);
      await j.h.flush();
      await j.h.away(true);
      const before = j.reads();
      await j.h.away(false);
      assert.strictEqual(j.reads(), before, `${name}: no read under a press`);
      j.answer(400, { error: 'invalid' });
      await j.h.flush();
      assert.strictEqual(j.reads() - before, 1, `${name}: the owed read is made once`);
      assert.ok(j.error() !== '', `${name}: the refusal stays`);
      cases += 1;
    }
    // The browser sent it twice, and the second copy's conflict is the answer.
    {
      const j = await heldJournal();
      press(j.h);
      await j.h.flush();
      j.now = made;
      j.answer(409, { error: 'conflict' });
      await j.h.flush();
      assert.ok(drawn(j), `${name}: done by the first copy`);
      assert.strictEqual(byAttr(j.h.root, 'data-tp-notice').length, 0, `${name}: and no word of a review that changed`);
      cases += 1;
    }
  }
  // One that waits for its import's id is polled, and read once after a lock.
  for (pinRanOut of [true, false]) {
    const j = await heldJournal();
    j.now = { kind: 'confirmed', review_id: VALID_REVIEW_ID, import_id: null };
    presses[0][1](j.h);
    await j.h.flush();
    j.answer(200, j.now);
    await j.h.flush();
    assert.strictEqual(byAttr(j.h.root, 'data-tp-waiting-claim').length, 1);
    await j.h.lock();
    j.now = { ...j.now, import_id: '20261211_153000' };
    const before = j.reads();
    await j.h.unlock();
    assert.strictEqual(j.reads() - before, 1);
    assert.strictEqual(byAttr(j.h.root, 'data-tp-action', 'view-import').length, 1);
    cases += 1;
  }

  // One nobody could confirm: a refusal that comes late is told, also when the
  // page has looked by itself meanwhile.
  for (const looks of [0, 1]) for (const [name, press] of presses) {
    const j = await heldJournal();
    press(j.h);
    await j.h.flush();
    await j.h.passLimit();
    const unconfirmed = j.h.window.SolWrites.unsettledText('unconfirmed');
    assert.strictEqual(j.error(), unconfirmed, `${name}: nobody knows`);
    for (let i = 0; i < looks; i += 1) await j.h.fireNextTimer();
    assert.strictEqual(j.error(), unconfirmed);
    j.answer(400, { error: 'invalid' });
    await j.h.flush();
    assert.ok(j.error() !== '' && j.error() !== unconfirmed, `${name}: refused after ${looks} looks`);
    assert.strictEqual(j.h.timers.size, 0, `${name}: and not looked for any more`);
    cases += 1;
  }
  // Another choice after one nobody could confirm. It is made, or the journal's
  // review tells what the first one did.
  for (const [first, pressFirst, made, firstView] of presses) for (const [second, pressSecond, next, nextView] of presses) {
    if (first === second) continue;
    for (const landed of [false, true]) {
      const j = await heldJournal();
      pressFirst(j.h);
      await j.h.flush();
      j.lose();
      await j.h.flush();
      assert.strictEqual(j.error(), j.h.window.SolWrites.unsettledText('unconfirmed'));
      if (landed) j.now = made;
      j.h.window.SolQuestion.yes = true;
      const before = j.sent();
      pressSecond(j.h);
      await j.h.flush();
      assert.strictEqual(j.sent() - before, 1, `${second} after ${first}: it goes`);
      j.answer(landed ? 409 : 200, landed ? { error: 'conflict' } : next);
      await j.h.flush();
      const [told, view] = landed ? [first, firstView] : [second, nextView];
      assert.ok(j.view() === view && (told !== 'range' || j.range() === '1y'), `${second} after ${first}, ${landed ? 'which landed' : 'which did not land'}`);
      assert.strictEqual(j.error(), '');
      cases += 1;
    }
  }
  // One nobody could confirm, and a review that went on another way.
  for (const [now, view] of [
    [{ kind: 'cancelled', review_id: VALID_REVIEW_ID }, 'cancelled'],
    [{ kind: 'idle' }, 'stale_link'],
    [sampleSelectionReady({ run_id: 'run-9', selected_count: 7 }), 'selection_ready'],
    [410, 'stale_link'],
    [404, 'unavailable'],
  ]) {
    const j = await heldJournal();
    presses[0][1](j.h);
    await j.h.flush();
    await j.h.passLimit();
    await j.h.fireNextTimer();
    assert.strictEqual(j.h.timers.size, 1, 'the run still waits, so the page looks on');
    j.now = now;
    await j.h.fireNextTimer();
    assert.strictEqual(j.view(), view);
    if (view === 'selection_ready') assert.ok(byAttr(j.h.root, 'data-tp-action', 'confirm')[0].textContent.includes('7'));
    assert.strictEqual(j.error(), '');
    assert.strictEqual(j.h.timers.size, 0, `${view}: that press can't land any more`);
    j.answer(409, { error: 'conflict' });
    await j.h.flush();
    assert.deepStrictEqual([j.view(), j.error(), j.sent()], [view, '', 1]);
    cases += 1;
  }

  // 18. A first read that fails after a return still ends the loading.
  {
    let fail = null;
    const h = makeHarness(() => new Promise((_, reject) => { fail = () => reject(new TypeError('Failed to fetch')); }));
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    await h.away(true);
    await h.away(false);
    fail();
    await h.flush();
    assert.strictEqual(h.root.getAttribute('data-tp-view'), 'load_error');
    cases += 1;
  }

  // 19. Marathi dates and counts use the digits in our messages, not the browser's own.
  {
    const h = makeHarness(async () => jsonResponse(200, sampleSelectionReady()));
    h.window.JournalI18n = { ...h.i18n, locale: 'mr', formatLocale: 'mr-u-nu-latn' };
    h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
    await h.flush();
    assert.match(h.root.textContent, /एप्रि 2019/);
    assert.doesNotMatch(h.root.textContent, /[०-९]/);
    cases += 1;
  }

  // 20. Burmese dates and counts use the digits in our messages, including with a fallback list.
  {
    for (const formatLocale of ['my-u-nu-latn', ['my-u-nu-latn', 'en-GB']]) {
      const h = makeHarness(async () => jsonResponse(200, sampleSelectionReady()));
      h.window.JournalI18n = { ...h.i18n, locale: 'my', formatLocale };
      h.api.mount(h.root, { hash: `takeout-photos/${VALID_REVIEW_ID}`, ctx: h.ctx });
      await h.flush();
      assert.match(h.root.textContent, /2019/);
      assert.doesNotMatch(h.root.textContent, /2019-04/);
      assert.doesNotMatch(h.root.textContent, /[\u1040-\u1049]/);
    }
    cases += 1;
  }

  console.log(`DOM CASES: ${cases} passed`);
})().catch((err) => {
  console.error(err);
  process.exit(1);
});
